//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/comparison.h, third_party/libc++/src/include/__vector/erase.h, third_party/libc++/src/include/__vector/layout.h, third_party/libc++/src/include/__vector/swap.h, third_party/libc++/src/include/__vector/vector.h, third_party/libc++/src/include/__vector/vector_bool.h

use crate::imports::__libcpp_verbose_abort;
use crate::include::v8_maybe;
use crate::include::v8_maybe::{Dtor, NewWithZone, OpAssign};
use crate::include::v8_platform::Task;
use crate::lib::iterator;
use crate::lib::absl::memory::memory;
use crate::lib::absl::types::internal::span::Data;
use crate::lib::algorithm::{
    Add, Advance, CallWithFirstCopyableAny, CallWithLhs, CopyN, CopyTrivialImpl, Inc, Rewrap, UnwrapIterImplFalse,
    UnwrapRange, __copy, __copy_4, __copy_impl, __copy_n, __copy_n_3, __copy_n_4, __equal_to, __unwrap_iter_impl,
    equal, equal_2, equal_wrap_iter, fill_n, move_, move_backward, move_backward_ptr, move_backward_ptr_2,
    move_backward_ptr_3, move_ptr, move_ptr_2, move_unique_ptr, remove,
};
use crate::lib::array::array;
use crate::lib::compare::{CmpUnspecifiedParam, le_2};
use crate::lib::format::Sub;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{
    PushBack, Rbegin, Rbegin_3, Rend, Rend_3, __wrap_iter, distance, distance_2, distance_3, distance_4,
    eq_wrap_iter_ptr, eq_wrap_iter_wrap_iter, move_iterator, next, reverse_iterator, sub_wrap_iter,
    sub_wrap_iter_ptr_wrap_iter,
};
use crate::lib::list::{DeleteNode, ListElementOfImplCorpusType, __list_imp, list};
use crate::lib::map::MapI32I32Allocator;
use crate::lib::memory::{
    AllocatorElementOfImplCorpusTypeTupleElementOfImplCorpusType, AllocatorI32Tuple, AllocatorU8Pair, ConstructAt,
    ConstructAtClassType, ConstructAtI32Pair, Destroy, NewWith3Values, NewWithIsolateAndState,
    UninitializedAllocatorCopyImpl, UninitializedAllocatorCopyImplString, UniquePtrArray_2, __allocate_at_least_mut,
    __allocate_at_least_mut_allocator, __allocation_result, __temp_value, __uninitialized_allocator_copy,
    __uninitialized_allocator_copy_allocator, __uninitialized_allocator_copy_allocator_2,
    __uninitialized_allocator_copy_allocator_4, __uninitialized_allocator_copy_allocator_5,
    __uninitialized_allocator_copy_allocator_6, __uninitialized_allocator_copy_allocator_8,
    __uninitialized_allocator_copy_allocator_wrap_iter, __uninitialized_allocator_copy_string_pair, allocator,
    allocator_traits, default_delete, shared_ptr, unique_ptr, weak_ptr,
};
use crate::lib::optional::optional;
use crate::lib::queue::{Empty, Front, PopBack};
use crate::lib::set::SetI32Allocator;
use crate::lib::span::span;
use crate::lib::split_buffer::{
    SplitBufferConstructTransaction, SplitBufferUsize, __split_buffer, __split_buffer_2, __split_buffer_size_layout,
    __split_buffer_size_layout_2,
};
use crate::lib::stdexcept::{__throw_length_error, __throw_length_error_2, __throw_out_of_range, __throw_out_of_range_2};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::tuple::{
    TupleArray, TupleI32I32U8, TupleI32I32U8Allocator, TupleListList, TupleStringBasicStringFlagsU16,
    TupleStringBasicStringFlagsU8, TupleTuple, tuple, tuple_13, tuple_1_3, tuple_1_4, tuple_1_5, tuple_4,
};
use crate::lib::type_traits::false_type;
use crate::lib::utility::{
    NewWithN, PairFn, PairI32Vector, PairU8SpanU8, __exception_guard_noexceptions, __exchange_ptr, __exchange_usize,
    __make_exception_guard, pair, swap_mut,
};
use crate::src::base::address_region::AddressRegion;
use crate::src::base::flags::Flags;
use crate::src::base::growing_circular_queue::{Allocate, Deallocate};
use crate::src::base::logging::{EqWithLhs, NeWithValue};
use crate::src::base::platform::platform::SharedLibraryAddress;
use crate::src::base::platform::platform_linux::MemoryRegion;
use crate::src::base::small_map::Inc_2;
use crate::src::base::small_vector::{Distance, SmallVector};
use crate::src::base::thread_id::ThreadId;
use crate::src::base::unique_array::UniqueArray;
use crate::src::common::globals::{HeapObjectReferenceType, WasmCodePointer};
use crate::src::heap::memory_pool::Ctor;
use crate::src::maglev::maglev_known_node_aspects::{Begin, End};
use crate::test_::unittests::parser::scanner_streams_unittest::ChunkSourceChunk;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetPolicy;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::raw_hash_set_iterator;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::NewWithDynamicImportData;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_mutation_helpers::{
    Erase, Insert, Resize, Size,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{Deref, InsertWithPosition};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Environment, TestEventListener, TestProperty};
use std::ptr;
use std::marker::PhantomData;
#[cfg(feature = "benchmarks")]
use crate::third_party::google_benchmark_chrome::src::include::benchmark::benchmark_api::Benchmark;
#[cfg(feature = "benchmarks")]
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::BenchmarkReporterRun;
#[cfg(feature = "benchmarks")]
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::{BigO, Statistics};
#[cfg(feature = "benchmarks")]
use crate::third_party::google_benchmark_chrome::src::include::benchmark::sysinfo::CacheInfo;
#[cfg(feature = "benchmarks")]
use crate::third_party::google_benchmark_chrome::src::src::benchmark_api_internal::BenchmarkInstance;
#[cfg(feature = "benchmarks")]
use crate::third_party::google_benchmark_chrome::src::src::benchmark_runner::BenchmarkRunner;
#[cfg(feature = "builtins")]
use crate::src::builtins::torque_runtime::{Block, Handler};
#[cfg(feature = "cctest")]
use crate::test_::cctest::cctest::{ApiTestFuzzer, RegisterThreadedTest};
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_api_interceptors::DefineNamedOwnICInterceptorConfig;
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_api_stack_traces::{DynamicScriptCompiledEvent, PersistentScriptData};
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_disasm_regex_helper::SymbolVectorElem;
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_lockers::JoinableThread;
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_trace_event::MockTraceObject;
#[cfg(feature = "debug_helper")]
use crate::tools::debug_helper::debug_helper;
#[cfg(feature = "debug_helper")]
use crate::tools::debug_helper::debug_helper_internal::{ObjectProperty, StructProperty};
#[cfg(feature = "debug_helper")]
use crate::tools::debug_helper::get_object_properties::TypedObject;
#[cfg(feature = "redline")]
use crate::experimental::redline::base::json_parser::JsonValue;
#[cfg(feature = "redline")]
use crate::experimental::redline::commands::roundtrip_command::FileResult;
#[cfg(feature = "redline")]
use crate::experimental::redline::commands::selftest_selection::FakeComponent;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::builder::{BuilderSlot, MemberSlot};
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::component::Component;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::environment::{
    ArgSpec, BuiltinFunction, BuiltinGlobal, BuiltinType, DiscoveredApi, DiscoveredMember, DiscoveredSignatureEntry,
    EnumList, NativeFunction, OptionKey, OptionsBag,
};
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::program::Program;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::selection::ParamSpec;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::tunable::Tunable;
#[cfg(feature = "redline")]
use crate::experimental::redline::corpus::corpus::RarityStateEntry;
#[cfg(feature = "redline")]
use crate::experimental::redline::engine::amplifier;
#[cfg(feature = "redline")]
use crate::experimental::redline::engine::amplifier::AmplifyStrategyInfo;
#[cfg(feature = "redline")]
use crate::experimental::redline::engine::fuzzer::{TargetFlagEntry, Worker};
#[cfg(feature = "redline")]
use crate::experimental::redline::engine::stages::CaptureTrigger;
#[cfg(feature = "redline")]
use crate::experimental::redline::exec::coverage::{CoverageMapRegion, WatchRun};
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::scope;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::arena::{ArenaDestructor, ArenaSegment};
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::{Expression, Statement, SwitchCase, TemplateElement, VariableDeclarator};
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::parser::ParserFunctionState;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::scope::{AnnexBFunction, PendingReference};
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::api_generators::{ApiGenerator, HostObject, Param};
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::codegen::BooleanMethodCallCandidate;
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::generator::{GenContext, Generator};
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::generators::{GenReturnOverrideAccessor, GenReturnOverrideReceiver};
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::members::ClassMemberPlanMember;
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::shapes_generators::ShapesGenerator;
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::values_generators::ViewInfo;
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::wasm_module::{WasmBuilderGlobal, WasmSignature};
#[cfg(feature = "redline")]
use crate::experimental::redline::minimizer::minimizer::{ExpressionSimplifierSlot, Reducer};
#[cfg(feature = "redline")]
use crate::experimental::redline::mutators::explore::{ExploreArg, ExploreProbe};
#[cfg(feature = "redline")]
use crate::experimental::redline::mutators::mutator::Mutator;
#[cfg(feature = "redline")]
use crate::experimental::redline::mutators::probing::Hit;
#[cfg(feature = "redline")]
use crate::lib::memory::ProgramPtr;
#[cfg(feature = "shell")]
use crate::lib::map::MapIteratorModule;
#[cfg(feature = "shell")]
use crate::lib::memory::AllocatorStringGlobal;
#[cfg(feature = "shell")]
use crate::lib::third_party::partition_alloc::src::partition_alloc::internal_allocator_forward::InternalAllocator;
#[cfg(feature = "shell")]
use crate::lib::third_party::partition_alloc::src::partition_alloc::scheduler_loop_quarantine::{
    QuarantineSlot, quarantine_target,
};
#[cfg(feature = "shell")]
use crate::lib::tuple::TuplePromise;
#[cfg(feature = "shell")]
use crate::src::d8::async_hooks_wrapper::AsyncHooksWrap;
#[cfg(feature = "shell")]
use crate::src::d8::d8::{BundlePart, Counter, ExecutionItem, Realm, SerializationData};
#[cfg(feature = "testing")]
use crate::lib::filesystem::path;
#[cfg(feature = "testing")]
use crate::lib::memory::{AllocatorTraitsSetupGlobalTask, AllocatorWasmValue};
#[cfg(feature = "testing")]
use crate::lib::split_buffer::SplitBufferSizeLayoutSetupGlobalTask;
#[cfg(feature = "testing")]
use crate::lib::variant::UnionWasmValuePrintSymbol;
#[cfg(feature = "testing")]
use crate::test_::common::copies::lib::vector::cmp;
#[cfg(feature = "testing")]
use crate::test_::common::wasm::fuzzer_common::PrintSymbol;
#[cfg(feature = "testing")]
use crate::test_::common::wasm::wasm_run_utils::WasmFunctionCompiler;
#[cfg(feature = "testing")]
use crate::test_::inspector::isolate_data::SetupGlobalTask;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::ExpectationBase;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{TestInfo, TestSuite};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MatcherString;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::EditType;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    InstantiationInfo, ParamGenerator, ParameterizedTestSuiteInfoBase, ParameterizedTestSuiteInfoTestInfo,
    TestParamInfo,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::src::gtest_internal::TraceInfo;
#[cfg(feature = "testing")]
use crate::tools::wasm::module_inspector::InstructionStatisticsEntry;
#[cfg(feature = "tests")]
use crate::test_::common::collector::CollectorChunk;
#[cfg(feature = "torque_base")]
use crate::lib::map::JsonObject;
#[cfg(feature = "torque_base")]
use crate::lib::memory::{UniquePtrLocalLabel, UniquePtrLocalValue};
#[cfg(feature = "torque_base")]
use crate::src::torque::{cfg, utils};
#[cfg(feature = "torque_base")]
use crate::src::torque::ast::{
    Annotation, AstNode, BitFieldDeclaration, ClassFieldExpression, ConditionalAnnotation, Declaration,
    EnumDescription, EnumDescriptionEntry, GenericParameter, Identifier, LabelAndTypes, NameAndExpression,
    NameAndTypeExpression, StructFieldExpression, TryHandler, TypeExpression, TypeswitchCase,
};
#[cfg(feature = "torque_base")]
use crate::src::torque::cpp_builder::{FunctionParameter, TemplateParameter};
#[cfg(feature = "torque_base")]
use crate::src::torque::declarable::{
    Builtin, Declarable, ExternMacro, GenericCallable, GenericType, Macro, Method, Namespace, RuntimeFunction,
    TorqueMacro, TypeAlias, TypeConstraint,
};
#[cfg(feature = "torque_base")]
use crate::src::torque::earley_parser::{Item, MatchedInput, ParseResult, Rule, Symbol};
#[cfg(feature = "torque_base")]
use crate::src::torque::global_context::KytheInlineMetadata;
#[cfg(feature = "torque_base")]
use crate::src::torque::implementation_visitor::{Binding, LocalLabel};
#[cfg(feature = "torque_base")]
use crate::src::torque::instance_type_generator::InstanceTypeTree;
#[cfg(feature = "torque_base")]
use crate::src::torque::instructions::{DefinitionLocation, Instruction};
#[cfg(feature = "torque_base")]
use crate::src::torque::ls::json;
#[cfg(feature = "torque_base")]
use crate::src::torque::source_positions::{LineAndColumn, SourceId, SourcePosition};
#[cfg(feature = "torque_base")]
use crate::src::torque::torque_parser::EnumEntry;
#[cfg(feature = "torque_base")]
use crate::src::torque::types::{
    AggregateType, BitField, BitFieldStructType, BuiltinPointerType, ClassType, Field, LabelDeclaration,
    ObjectSlotKind, Signature, Type, TypeChecker, VisitResult,
};
#[cfg(feature = "torque_base")]
use crate::src::torque::utils::{Back, TorqueMessage};
#[cfg(feature = "unittests")]
use crate::experimental::fuzztests::modules_fuzztest::{
    DefaultExportKind, DriverActionKind, DriverActionSpec, EdgeKind, EdgeSpec, ModuleGraphSpec, OpKind,
    SourceModuleSpec, StmtSpec, SyntheticModuleKind, ThenExportSpec, ThenSettleKind, WrapperKind,
};
#[cfg(feature = "unittests")]
use crate::lib::absl::flags::parse::UnrecognizedFlag;
#[cfg(feature = "unittests")]
use crate::lib::json::value::Value;
#[cfg(feature = "unittests")]
use crate::lib::map::MapValueString;
#[cfg(feature = "unittests")]
use crate::lib::memory::{
    AllocatorCopyableAnyList, AllocatorCopyableAnyTuple, AllocatorElementOfImplCorpusTypeTupleCopyableAny,
    AllocatorElementOfImplCorpusTypeTupleVariant, AllocatorElementOfImplCorpusTypeVariantI32,
    AllocatorElementOfImplCorpusTypeVariantU32, AllocatorFlag, AllocatorGenericKind, AllocatorI32DictionaryEntry,
    AllocatorI8, AllocatorStringTuple, AllocatorTestInfo, AllocatorTuple, AllocatorU16DictionaryEntry,
    AllocatorU8DictionaryEntry, AllocatorVariant, ConstructAtValue_2, ConstructCopy,
    __uninitialized_allocator_copy_dictionary_entry,
};
#[cfg(feature = "unittests")]
use crate::lib::optional::OptionalASTNode;
#[cfg(feature = "unittests")]
use crate::lib::tuple::{
    TupleCopyableAnyTupleCopyableAny, TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2, TupleElementOfImplCorpusTypeVariantList, TupleFlagVariant,
    TupleI8Variant, TupleSimd128ArraySimd128, TupleU8ListTupleU8, TupleU8ListU8, TupleWasmOpcodeBoolSimd128,
    TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeWasmOpcodeSimd128,
};
#[cfg(feature = "unittests")]
use crate::lib::utility::PairU8SpanTestObject;
#[cfg(feature = "unittests")]
use crate::lib::variant::{
    CopyAssignmentArrayType, CopyAssignmentElementOfImplCorpusType, CopyAssignmentElementOfImplCorpusTypeTuple,
    CopyConstructorStringTuple, TraitsString, VariantCopyableAny, VariantElementOfImplCorpusType, VariantI8TupleU16,
    VariantI8TupleU8, VariantNumType, VariantVariant,
};
#[cfg(feature = "unittests")]
use crate::test_::common::assembler_tester::TestingAssemblerBuffer;
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::logging_unittest::TestClass1;
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::utils::random_number_generator_unittest::RandomNumberGeneratorTest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::common::ptr_compr_cage_unittest::IsolateAllocatingThread;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::js_operator_unittest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::backend::instruction_sequence_unittest::{BlockCompletion, LoopData};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::backend::turboshaft_instruction_selector_unittest::{
    TurboshaftInstructionSelectorAddSub128Test, TurboshaftInstructionSelectorBranchIfOverflowTest,
    TurboshaftInstructionSelectorChangeInt32ToInt64Test, TurboshaftInstructionSelectorChangeUint32ToUint64Test,
    TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test, TurboshaftInstructionSelectorMemoryAccessTest,
    TurboshaftInstructionSelectorSIMDArchShuffleTest, TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
    TurboshaftInstructionSelectorSIMDSwizzleConstantTest, TurboshaftInstructionSelectorTestWithParam,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::common_operator_unittest::{CommonSharedOperatorTest, SharedOperator};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::js_operator_unittest::JSSharedOperatorTest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::machine_operator_unittest::{MachineLoadOperatorTest, MachineStoreOperatorTest};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::regalloc::register_allocator_unittest::{ParameterType, SlotConstraintTest};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::simplified_operator_unittest::{
    PureOperator, SimplifiedElementAccessOperatorTest, SimplifiedPureOperatorTest,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::loop_unrolling_analyzer_unittest::{
    BoundedLoop, BoundedPartialLoop, LoopUnrollingAnalyzerPartialUnrollTest, LoopUnrollingAnalyzerSmallLoopTest,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::x64::turboshaft_instruction_selector_x64_unittest::{
    AddOrSub128, ArchShuffle, BinaryOperation, LoadWithToInt64Extension, MachInst2, MemoryAccess, OverflowBinopOp,
    ShuffleWithZeroInput, SwizzleConstants,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::tuple::{
    TupleBoolBool, TupleCopyableAny, TupleCopyableAnyCopyableAny, TupleElementOfImplCorpusTypeCopyableAny,
    TupleElementOfImplCorpusTypeTuple, TupleElementOfImplCorpusTypeU8, TupleElementOfImplCorpusTypeVariant,
    TupleElementOfImplCorpusTypeVariantVariant, TupleF64, TupleI32Set, TupleI32TestCaseData, TupleI32VectorI32,
    TupleI8, TupleMachineRepresentationMachineRepresentation, TupleMachineRepresentationMachineType, TupleModule,
    TupleModuleGraphSpec, TupleParameterType, TupleStr, TupleStringBasicStringCopyableAny, TupleStringBasicStringI8,
    TupleStringBasicStringString, TupleU8ElementOfImplCorpusType, TupleU8Tuple, TupleValueTypeSharedFlagSharedFlagTag,
    TupleVariant, TupleWasmOpcode,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::HasSubstrMatcher;
#[cfg(feature = "unittests")]
use crate::test_::unittests::execution::microtask_queue_unittest::{MicrotaskQueueTest, MicrotaskQueueTestConfig};
#[cfg(feature = "unittests")]
use crate::test_::unittests::flags::flag_definitions_unittest::{ExperimentalFlagImplicationTest, FlagAndName};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::concurrent_allocation_unittest::{
    ConcurrentAllocationThread, LargeObjectConcurrentAllocationThread,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::{free_list_unittest, heap_page_unittest, member_unittest, sweeper_unittest};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::allocation_unittest::TestAllocationSamplerAllocation;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::EphemeronKey;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::global_handles_unittest::TracedReferenceWrapper;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::global_safepoint_unittest::InfiniteLooperThread;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::heap_unittest::{GenerationLimit, OldLimit, YoungLimit};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::inner_pointer_resolution_unittest::ObjectRequest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::safepoint_unittest::{ParkedThread, RunningThread};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::shared_heap_unittest::{
    SharedFixedArrayAllocationThread, SharedLargeOldSpaceAllocationThread, SharedMapSpaceAllocationThread,
    SharedOldSpaceAllocationThread, SharedTrustedLargeObjectSpaceAllocationThread, SharedTrustedSpaceAllocationThread,
    TrustedToSharedTrustedPointerOnClient,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::strong_root_allocator_unittest::StrongRootAllocatorTestVectorOfStructNotRetainedTestTestBodyWrapped;
#[cfg(feature = "unittests")]
use crate::test_::unittests::interpreter::bytecode_generator_unittest::{BytecodeGeneratorTest, GoldenCase};
#[cfg(feature = "unittests")]
use crate::test_::unittests::interpreter::bytecode_register_optimizer_unittest::RegisterTransfer;
#[cfg(feature = "unittests")]
use crate::test_::unittests::interpreter::source_positions_unittest::{SourcePositionTest, TestCaseData};
#[cfg(feature = "unittests")]
use crate::test_::unittests::libsampler::signals_and_mutexes_unittest::MutexTestThread;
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
use crate::test_::unittests::utils::identity_map_unittest::IdentityMapOnClientThread;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::type_canonicalization_fuzztest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::function_body_decoder_unittest::{
    FunctionBodyDecoderTestAtomicInvalidPacked, FunctionBodyDecoderTestOnBothMemoryTypes,
    FunctionBodyDecoderTestTable64,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::liftoff_inspection_unittest::DebugSideTableEntry;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::memory_protection_unittest::ParameterizedMemoryProtectionTestWithSignalHandling;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{FuzzBinopOp, FuzzExtMulPairwiseTree};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::trap_handler_native_unittest::{TrapHandlerStyle, TrapHandlerTest};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{
    ArrayType, FieldType, FunctionType, NumType, RecursionGroup, RefType, StructType, SubType, ValType,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::wasm_breakpoints_unittest::{BreakHandlerBreakPoint, BreakpointValues};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::wasm_usecounters::{CompileType, WasmUseCounterTest};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::{
    LastEdgeAndCounter, RegexpDFAEdge, RegexpDFAState, StateTransition,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::io::FilePathAndData;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::FuzzTestFuzzerImplInput;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    InstantiationInfoFunctionBodyDecoderTestAtomicInvalid, InstantiationInfoFunctionBodyDecoderTestAtomicRMWInvalid,
    ParameterizedTestSuiteInfoTestInfoFunctionBodyDecoderTestAtomicInvalid,
    ParameterizedTestSuiteInfoTestInfoFunctionBodyDecoderTestAtomicRMWInvalid,
};
#[cfg(feature = "unittests")]
use crate::third_party::inspector_protocol::crdtp::cbor_test::{
    EncodeDecodeBinaryTestErrorCasesTestTestBodyTestCase, EncodeDecodeInt32TestDecodeErrorCasesTestTestBodyTestCase,
    EncodeDecodeString16TestErrorCasesTestTestBodyTestCase, EncodeDecodeString8TestErrorCasesTestTestBodyTestCase,
};
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::parse::{Frame, Splice};
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::prefilter::Prefilter;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::prefilter_tree::PrefilterTreeEntry;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::prog::ProgInst;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::re2::RE2;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::regexp::{Regexp, RuneRange};
#[cfg(feature = "v8")]
use crate::gen_::include::inspector::Debugger::SearchMatch;
#[cfg(feature = "v8")]
use crate::gen_::include::inspector::Schema::Domain;
#[cfg(feature = "v8")]
use crate::gen_::src::inspector::protocol::{Debugger, Protocol, Runtime, Schema};
#[cfg(feature = "v8")]
use crate::gen_::src::inspector::protocol::Debugger::{
    BreakLocation, CallFrame, DebugSymbols, Location, LocationRange, ResolvedBreakpoint, Scope, ScriptPosition,
};
#[cfg(feature = "v8")]
use crate::gen_::src::inspector::protocol::HeapProfiler::{
    CollectGarbageCallback, SamplingHeapProfileNode, SamplingHeapProfileSample,
};
#[cfg(feature = "v8")]
use crate::gen_::src::inspector::protocol::Profiler::{
    CoverageRange, FunctionCoverage, PositionTickInfo, ProfileNode, ScriptCoverage,
};
#[cfg(feature = "v8")]
use crate::gen_::src::inspector::protocol::Protocol::{ContainerState, DictionaryValue};
#[cfg(feature = "v8")]
use crate::gen_::src::inspector::protocol::Runtime::{
    CallArgument, EntryPreview, InternalPropertyDescriptor, PrivatePropertyDescriptor, PropertyDescriptor,
    PropertyPreview, RemoteObject,
};
#[cfg(feature = "v8")]
use crate::include::{v8_isolate, v8_object, v8_primitive, v8_value};
#[cfg(feature = "v8")]
use crate::include::cppgc::custom_space::{CustomSpaceBase, CustomSpaceIndex};
#[cfg(feature = "v8")]
use crate::include::cppgc::heap_statistics::{ObjectStatsEntry, PageStatistics, SpaceStatistics};
#[cfg(feature = "v8")]
use crate::include::cppgc::internal::pointer_policies::WeakPersistentPolicy;
#[cfg(feature = "v8")]
use crate::include::cppgc::persistent::{BasicPersistent, GetPersistentRegion};
#[cfg(feature = "v8")]
use crate::include::libplatform::v8_tracing::TraceBufferChunk;
#[cfg(feature = "v8")]
use crate::include::v8_array_buffer::{ArrayBuffer, BackingStore};
#[cfg(feature = "v8")]
use crate::include::v8_callbacks::line_info_t;
#[cfg(feature = "v8")]
use crate::include::v8_container::Array;
#[cfg(feature = "v8")]
use crate::include::v8_context::Context;
#[cfg(feature = "v8")]
use crate::include::v8_inspector::{V8InspectorSessionInspectable, V8StackFrame, V8StackTraceId, V8URLBreakpoint};
#[cfg(feature = "v8")]
use crate::include::v8_local_handle::{Local, LocalUnchecked};
#[cfg(feature = "v8")]
use crate::include::v8_message::Message;
#[cfg(feature = "v8")]
use crate::include::v8_metrics::{
    GarbageCollectionFullMainThreadIncrementalMark, GarbageCollectionFullMainThreadIncrementalSweep,
};
#[cfg(feature = "v8")]
use crate::include::v8_persistent_handle::Global;
#[cfg(feature = "v8")]
use crate::include::v8_primitive::String;
#[cfg(feature = "v8")]
use crate::include::v8_profiler::{
    AllocationProfileAllocation, AllocationProfileNode, AllocationProfileSample, CpuProfileDeoptFrame,
    CpuProfileDeoptInfo, CpuProfileNode, EmbedderGraph, EmbedderGraphNode, HeapStatsUpdate, LineTick,
};
#[cfg(feature = "v8")]
use crate::include::v8_script::{FlexibleExternalSourceStreamChunk, Module};
#[cfg(feature = "v8")]
use crate::include::v8_snapshot::StartupData;
#[cfg(feature = "v8")]
use crate::include::v8_unwinder::MemoryRange;
#[cfg(feature = "v8")]
use crate::include::v8_wasm::{CompiledWasmModule, WasmModuleObject};
#[cfg(feature = "v8")]
use crate::lib::map::{MapConstIteratorOrderedStats, MapConstIteratorPhaseStats};
#[cfg(feature = "v8")]
use crate::lib::memory::{
    AllocatorAccessorPairHandle, AllocatorFnPair, AllocatorObject, AllocatorSharedFunctionInfoHandle,
    AllocatorStringHandle, UniquePtrPersistentNode, __uninitialized_allocator_copy_string_allocator,
    __uninitialized_allocator_copy_u8, __uninitialized_allocator_copy_vector,
};
#[cfg(feature = "v8")]
use crate::lib::regex::{__state, csub_match, ssub_match};
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::measunit::MeasureUnit;
#[cfg(feature = "v8")]
use crate::lib::thread::thread;
#[cfg(feature = "v8")]
use crate::lib::unordered_map::UnorderedMapMap;
#[cfg(feature = "v8")]
use crate::lib::utility::{PairString16, PairTaskRunner, PairU8SpanDomainDispatcher};
#[cfg(feature = "v8")]
use crate::lib::variant::VariantStatsCounterUpdate;
#[cfg(feature = "v8")]
use crate::src::api::api::FastIterateArrayEntry;
#[cfg(feature = "v8")]
use crate::src::ast::{ast, scopes};
#[cfg(feature = "v8")]
use crate::src::ast::ast::{ClassLiteralProperty, FunctionLiteral, Literal, ObjectLiteralProperty, VariableProxy};
#[cfg(feature = "v8")]
use crate::src::ast::variables::Variable;
#[cfg(feature = "v8")]
use crate::src::base::discriminated_union::DiscriminatedUnionExternalReferenceKind;
#[cfg(feature = "v8")]
use crate::src::base::hashmap_entry::TemplateHashMapEntryMap;
#[cfg(feature = "v8")]
use crate::src::base::small_vector::CallTargetVector;
#[cfg(feature = "v8")]
use crate::src::base::strong_alias::JSDispatchHandle;
#[cfg(feature = "v8")]
use crate::src::base::vector::ConstVector;
#[cfg(feature = "v8")]
use crate::src::baseline::baseline_batch_compiler::BaselineCompilerTask;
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
use crate::src::codegen::source_position::SourcePositionInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::turbofan_types;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction::MoveOperands;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction_selector_impl::CaseInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::code_assembler::CodeAssemblerExceptionHandlerLabel;
#[cfg(feature = "v8")]
use crate::src::compiler::compilation_dependencies::CompilationDependency;
#[cfg(feature = "v8")]
use crate::src::compiler::node::{Edge, Node};
#[cfg(feature = "v8")]
use crate::src::compiler::raw_machine_assembler::MakeReschedulableLoopHeader;
#[cfg(feature = "v8")]
use crate::src::compiler::schedule::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::OpIndex;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::turbolev_graph_builder::GeneratorSplitEdge;
#[cfg(feature = "v8")]
use crate::src::compiler::zone_stats::StatsScope;
#[cfg(feature = "v8")]
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::LazyCompileDispatcherJob;
#[cfg(feature = "v8")]
use crate::src::copies::lib::vector::VectorBool;
#[cfg(feature = "v8")]
use crate::src::debug::{debug, interface_types};
#[cfg(feature = "v8")]
use crate::src::debug::debug_coverage::{CoverageBlock, CoverageFunction, CoverageScript, SharedFunctionInfoAndCount};
#[cfg(feature = "v8")]
use crate::src::debug::debug_evaluate::ContextChainElement;
#[cfg(feature = "v8")]
use crate::src::debug::debug_interface::{Script, WasmScriptDebugSymbols};
#[cfg(feature = "v8")]
use crate::src::deoptimizer::deoptimizer::ValueToMaterialize;
#[cfg(feature = "v8")]
use crate::src::deoptimizer::translated_state::{ObjectPosition, TranslatedFrameIterator};
#[cfg(feature = "v8")]
use crate::src::diagnostics::gdb_jit::MaglevVariableInfo;
#[cfg(feature = "v8")]
use crate::src::diagnostics::objects_printer::StackTraceDebugDetails;
#[cfg(feature = "v8")]
use crate::src::execution::isolate::Isolate;
#[cfg(feature = "v8")]
use crate::src::execution::local_isolate::LocalIsolate;
#[cfg(feature = "v8")]
use crate::src::execution::microtask_queue::MicrotaskQueue;
#[cfg(feature = "v8")]
use crate::src::handles::global_handles::{GlobalHandlesNode, PendingPhantomCallback};
#[cfg(feature = "v8")]
use crate::src::handles::handles::{DirectHandle, DirectHandleUnchecked, Handle};
#[cfg(feature = "v8")]
use crate::src::handles::traced_handles::TracedNodeBlock;
#[cfg(feature = "v8")]
use crate::src::heap::allocation_observer::AllocationObserverCounter;
#[cfg(feature = "v8")]
use crate::src::heap::base::worklist::WorklistLocal;
#[cfg(feature = "v8")]
use crate::src::heap::concurrent_marking::TaskState;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_page;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::free_list::FreeListBlock;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_base::MoveListener;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_page::BasePage;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_space::{BaseSpace, NormalPageSpace};
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::page_memory::PageMemoryRegion;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::prefinalizer_handler::PreFinalizer;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::stats_collector::StatsCollectorAllocationObserver;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::sweeper::{SweepingOnMutatorThreadObserver, SweepingState, SweptPageState};
#[cfg(feature = "v8")]
use crate::src::heap::gc_callbacks::{GCCallbacksCallbackData, GCCallbacksInSafepointCallbackData};
#[cfg(feature = "v8")]
use crate::src::heap::heap::{HeapObjectAllocationTracker, StrongRootAllocatorUsize};
#[cfg(feature = "v8")]
use crate::src::heap::large_page::LargePage;
#[cfg(feature = "v8")]
use crate::src::heap::mark_compact::{Evacuator, MigrationObserver, ParallelItem, UpdatingItem};
#[cfg(feature = "v8")]
use crate::src::heap::marking_worklist::ContextWorklistPair;
#[cfg(feature = "v8")]
use crate::src::heap::memory_pool::{PooledPage, PooledVirtualMemory};
#[cfg(feature = "v8")]
use crate::src::heap::minor_mark_sweep::MarkingItem;
#[cfg(feature = "v8")]
use crate::src::heap::mutable_page::MutablePage;
#[cfg(feature = "v8")]
use crate::src::heap::normal_page::NormalPage;
#[cfg(feature = "v8")]
use crate::src::heap::object_stats::ObjectStatsObjectData;
#[cfg(feature = "v8")]
use crate::src::heap::parallel_work_item::ParallelWorkItem;
#[cfg(feature = "v8")]
use crate::src::heap::read_only_spaces::{ExternalPointerRegistryEntry, ReadOnlyPage, TrustedPointerRegistryEntry};
#[cfg(feature = "v8")]
use crate::src::heap::safepoint::PerClientSafepointData;
#[cfg(feature = "v8")]
use crate::src::heap::scavenger::{PinnedObjectEntry, Scavenger};
#[cfg(feature = "v8")]
use crate::src::heap::slot_set::{SlotType, TypedSlot};
#[cfg(feature = "v8")]
use crate::src::heap::sweeper::{ConcurrentMajorSweeper, ConcurrentMinorSweeper};
#[cfg(feature = "v8")]
use crate::src::ic::ic_stats::ICInfo;
#[cfg(feature = "v8")]
use crate::src::inspector::string_16::String16;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger_agent_impl::DisassemblyChunk;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger_script::V8DebuggerScript;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_heap_profiler_agent_impl::HeapSnapshotTask;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_profiler_agent_impl::ProfileDescriptor;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_stack_trace_impl::{AsyncStackTrace, StackFrame};
#[cfg(feature = "v8")]
use crate::src::inspector::value_mirror::{EntryMirror, InternalPropertyMirror, PrivatePropertyMirror, PropertyMirror};
#[cfg(feature = "v8")]
use crate::src::interpreter::bytecode_generator::Accessors;
#[cfg(feature = "v8")]
use crate::src::json::json_parser::JsonContinuation;
#[cfg(feature = "v8")]
use crate::src::libplatform::default_foreground_task_runner::DelayedEntry;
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
use crate::src::maglev::maglev_graph_builder::{MaglevGraphBuilder, MaglevSubGraphBuilder};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{EagerDeoptInfo, LazyDeoptInfo, NodeBase, ValueNode, VirtualObject};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_pre_regalloc_codegen_processors::LoopUsedNodes;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_range::Range;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_reducer::SubgraphBaseVariable;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_regalloc::SpillSlotInfo;
#[cfg(feature = "v8")]
use crate::src::objects::{backing_store, contexts, property_descriptor, script};
#[cfg(feature = "v8")]
use crate::src::objects::abstract_code::AbstractCode;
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
use crate::src::objects::fixed_array::WeakArrayList;
#[cfg(feature = "v8")]
use crate::src::objects::heap_object::HeapObject;
#[cfg(feature = "v8")]
use crate::src::objects::instruction_stream::InstructionStream;
#[cfg(feature = "v8")]
use crate::src::objects::intl_objects::NumberFormatSpan;
#[cfg(feature = "v8")]
use crate::src::objects::js_array_buffer::JSTypedArray;
#[cfg(feature = "v8")]
use crate::src::objects::js_date_time_format::{PatternData, PatternItem, PatternMap};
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
use crate::src::objects::name::Name;
#[cfg(feature = "v8")]
use crate::src::objects::objects::Object;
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
use crate::src::objects::string_forwarding_table::BlockVector;
#[cfg(feature = "v8")]
use crate::src::objects::struct_::AccessorPair;
#[cfg(feature = "v8")]
use crate::src::objects::swiss_name_dictionary::RehashEntry;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject};
#[cfg(feature = "v8")]
use crate::src::objects::tagged_impl::TaggedImpl;
#[cfg(feature = "v8")]
use crate::src::objects::templates::FunctionTemplateInfo;
#[cfg(feature = "v8")]
use crate::src::objects::trusted_object::ExposedTrustedObject;
#[cfg(feature = "v8")]
use crate::src::objects::union::UnionCppGCManagedBase;
#[cfg(feature = "v8")]
use crate::src::parsing::parser::Parser;
#[cfg(feature = "v8")]
use crate::src::parsing::parser_base::DeclarationParsingResultDeclaration;
#[cfg(feature = "v8")]
use crate::src::parsing::preparser::PreParser;
#[cfg(feature = "v8")]
use crate::src::parsing::scanner_character_streams::{ChunkedStreamChunk, Utf8ExternalStreamingStreamChunk};
#[cfg(feature = "v8")]
use crate::src::profiler::profile_generator;
#[cfg(feature = "v8")]
use crate::src::profiler::allocation_tracker::{AllocationTraceNode, AllocationTrackerFunctionInfo};
#[cfg(feature = "v8")]
use crate::src::profiler::heap_snapshot_generator::{
    EmbedderGraphImplEdge, EntryInfo, EntrySourceLocation, HeapGraphEdge, HeapSnapshot, SourceScopeInfo,
    SourceScopeUse, TimeInterval,
};
#[cfg(feature = "v8")]
use crate::src::profiler::profile_generator::{CodeEntry, CodeEntryAndPosition, CpuProfile, Position, SourcePositionTuple};
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_bytecode_peephole::{BytecodeArgument, BytecodeArgumentCheck, BytecodeArgumentMapping};
#[cfg(feature = "v8")]
use crate::src::runtime::runtime_object::PrivateMember;
#[cfg(feature = "v8")]
use crate::src::sandbox::cppheap_pointer_table::CppHeapPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::external_pointer_table::{ExternalPointerTableEntry, SegmentsIteratorStream};
#[cfg(feature = "v8")]
use crate::src::sandbox::js_dispatch_table::JSDispatchEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::segmented_table::SegmentedTableSegment;
#[cfg(feature = "v8")]
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::snapshot::deserializer::UnresolvedForwardRef;
#[cfg(feature = "v8")]
use crate::src::snapshot::embedded::embedded_data::{BuiltinLookupEntry, LayoutDescription};
#[cfg(feature = "v8")]
use crate::src::snapshot::embedded::embedded_file_writer_interface::LabelInfo;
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
use crate::src::utils::allocation::VirtualMemory;
#[cfg(feature = "v8")]
use crate::src::wasm::{string_builder_multiline, wasm_debug, wasm_objects};
#[cfg(feature = "v8")]
use crate::src::wasm::baseline::liftoff_compiler::DebugSideTableBuilderEntryBuilder;
#[cfg(feature = "v8")]
use crate::src::wasm::baseline::liftoff_varstate::LiftoffVarState;
#[cfg(feature = "v8")]
use crate::src::wasm::compilation_environment::CompilationEventCallback;
#[cfg(feature = "v8")]
use crate::src::wasm::function_compiler::{WasmCompilationResult, WasmCompilationUnit};
#[cfg(feature = "v8")]
use crate::src::wasm::inlining_tree::InliningTree;
#[cfg(feature = "v8")]
use crate::src::wasm::module_compiler::{AsyncCompileJob, BigUnit, NonblockingPriorityUnit, QueueImpl};
#[cfg(feature = "v8")]
use crate::src::wasm::module_decoder::CustomSectionOffset;
#[cfg(feature = "v8")]
use crate::src::wasm::stacks::StackMemory;
#[cfg(feature = "v8")]
use crate::src::wasm::streaming_decoder::SectionBuffer;
#[cfg(feature = "v8")]
use crate::src::wasm::string_builder_multiline::MultiLineStringBuilderLine;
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
    NameMap, TypeDefinition, WasmDataSegment, WasmElemSegment, WasmExport, WasmFunction, WasmGlobal, WasmImport,
    WasmMemory, WasmStringRefLiteral, WasmTable, WasmTag, WireBytesRef,
};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_module_builder::WasmFunctionBuilder;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_objects::WasmTagObject;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_serialization::DeserializationUnit;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_tracing::{GlobalTraceEntry, MemoryTraceEntry};
#[cfg(feature = "v8")]
use crate::src::wasm::well_known_imports::WellKnownImport;
#[cfg(feature = "v8")]
use crate::src::zone::zone::Zone;
#[cfg(feature = "v8")]
use crate::third_party::inspector_protocol::crdtp::cbor::EnvelopeEncoder;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_internal::StrongRootAllocator;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::algorithm::{
    __copy_5, __copy_6, __copy_7, __copy_n_ptr_2, __copy_n_ptr_3, __copy_n_ptr_4, __copy_n_string, __copy_string,
    move_backward_ptr_ptr,
};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::compare::strong_ordering;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{
    AllocatorDestroyRangeReverse, ConstructAtJumpTablePatcher, NewWithArg, __uninitialized_allocator_copy_allocator_3,
    __uninitialized_allocator_copy_allocator_7, __uninitialized_allocator_copy_list,
};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tuple::{TupleList, tuple_2};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::utility::{Cmp, __exception_guard_exceptions};
#[cfg(not(feature = "libv8.so"))]
use crate::opaque::UntracedMemberTag;
#[cfg(not(feature = "libv8.so"))]
use crate::src::torque::declarable;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::experimental::redline::core_::builder;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::experimental::redline::core_::builder::{KnownKey, PrivateName};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_data;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::cross_thread_persistent::BasicCrossThreadPersistent;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::internal::pointer_policies::{
    NoWriteBarrierPolicy, StrongCrossThreadPersistentPolicy, StrongPersistentPolicy, WeakCrossThreadPersistentPolicy,
};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::liveness_broker::LivenessBroker;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::member::BasicMember;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_array_buffer::SharedArrayBuffer;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_debug::{ScriptIdAndContext, StackTraceScriptData};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_function::Function;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_isolate::UseCounterFeature;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_metrics::{RecorderContextId, WasmModuleCompiled, WasmModuleDecoded, WasmModuleInstantiated};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_promise::Promise;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_script::{CachedData, ConsumeCodeCacheTask};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_traced_handle::TracedReference;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::lib::variant::{
    CopyConstructorElementOfImplCorpusType, TraitsElementOfImplCorpusType, UnionElementOfImplCorpusTypeI32,
    UnionElementOfImplCorpusTypeU32, UnionFlag, UnionGenericKind, UnionI8, VariantI8I32, __traits, variant, variant_2,
    variant_3,
};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::strong_alias::{ByteSize, SharedFlag};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::source_position_table::PositionTableEntry;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::common::simd128::Simd128;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::backend::instruction::{AllocatedOperand, ConstantOperand, InstructionOperand, LocationOperand};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::code_assembler::CodeAssemblerLabel;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::feedback_source::FeedbackSource;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::operator::Operator;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::persistent_map::PersistentMapI32;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::simplified_operator::ElementAccess;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::graph;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::types::{Float32Type, Float64Type, Word32Type, Word64Type};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::copies::lib::tuple::TupleBool;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::debug::debug_interface::ScopeIteratorScopeType;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::flags::flags_impl::Flag;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::fixed_array::FixedArray;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::heap_number::HeapNumber;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::js_array::JSArray;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::property_details::PropertyDetails;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::parsing::token::TokenValue;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::profiler::heap_snapshot_generator::HeapEntry;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::regexp::{regexp_flags, regexp_nodes};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::runtime::runtime::FunctionId;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::sandbox::segmented_table::SegmentedTableBaseSegmentBase;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::tasks::cancelable_task::TryAbortResult;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::utils::boxed_float::Float32;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::utils::utils::FeedbackSlot;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::value_type::{GenericKind, Nullability};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::wasm_code_coverage::WasmCodeRange;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::wasm_module::{AddressType, ElementType, WasmElemSegmentStatus};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::wasm_objects::WasmExportedFunction;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::wasm_opcodes::WasmOpcode;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::wasm_value::WasmValue;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::zone::zone_allocator::{RecyclingZoneAllocator, ZoneIntAllocator};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::zone::zone_segment::Segment;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::test_::unittests::api::deserialize_unittest::{DeserializeThread, MergeThread};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    Matcher, MatcherDescriberInterface, MatcherUseCounterFeature, PolymorphicMatcher,
};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::inspector_protocol::crdtp::error_support::ErrorSupportSegment;

#[inline]
pub unsafe fn eq<_Tp: Copy>(__x: *const vector<_Tp, allocator<_Tp>>, __y: *const vector<_Tp, allocator<_Tp>>) -> bool {
    let sz = vector::size(__x);
    sz == vector::size(__y) && equal_wrap_iter(vector::begin(__x), vector::end(__x), vector::begin(__y))
}

#[inline]
pub unsafe fn eq_2<_Tp: Copy>(__x: *const vector<_Tp, allocator<_Tp>>, __y: *const vector<_Tp, allocator<_Tp>>) -> bool
where
    __equal_to: CallWithLhs<_Tp, _Tp, bool, _Tp, _Tp>,
{
    let sz = vector::size(__x);
    sz == vector::size(__y)
        && equal::<
            _,
            _,
            *const _Tp,
            *const _Tp,
            __unwrap_iter_impl<__wrap_iter<*const _Tp>>,
            __unwrap_iter_impl<__wrap_iter<*const _Tp>>,
        >(vector::begin(__x), vector::end(__x), vector::begin(__y))
}

#[inline]
pub unsafe fn eq_3<_Tp: Copy>(__x: *const vector<_Tp, allocator<_Tp>>, __y: *const vector<_Tp, allocator<_Tp>>) -> bool
where
    __equal_to: CallWithLhs<*const _Tp, *const _Tp, bool, _Tp, _Tp>,
{
    let sz = vector::size(__x);
    sz == vector::size(__y)
        && equal_2::<_, *const _Tp, __unwrap_iter_impl<__wrap_iter<*const _Tp>>>(
            vector::begin(__x),
            vector::end(__x),
            vector::begin(__y),
        )
}

impl<_Tp: Copy> EqWithLhs<_Tp, allocator<_Tp>> for *const vector<_Tp, allocator<_Tp>> {
    #[inline(always)]
    unsafe fn eq(__x: Self, __y: Self) -> bool { eq::<_Tp>(__x, __y) }
}

#[cfg(feature = "testing")]
rt::forward!(*const vector<u16, allocator<u16>> as Cmp<u16, allocator<u16>>: cmp(__x: Self, __y: Self) -> strong_ordering = cmp);

#[inline]
pub unsafe fn erase<T: Copy>(__c: *mut vector<*mut T, allocator<*mut T>>, __v: *const *mut T) -> usize {
    let old_size = vector::size(__c);
    vector::erase_wrap_iter(
        __c,
        __wrap_iter::from_ptr(remove(vector::begin_mut(__c), vector::end_mut(__c), __v)),
        __wrap_iter::from_ptr(vector::end_mut(__c)),
    );
    old_size.wrapping_sub(vector::size(__c))
}

pub trait RemoveIfBuiltinFunction<T>: Sized {
    unsafe fn remove_if(__first: Self, __last: Self, __pred: impl Fn(T) -> bool + Copy) -> Self;
}

pub trait RemoveIf<T>: Sized {
    unsafe fn remove_if(__first: Self, __last: Self, __pred: impl Fn(T) -> bool + Copy) -> Self;
}

#[inline]
pub unsafe fn erase_if_2<_Tp: Copy, T: Copy>(
    __c: *mut vector<_Tp, allocator<_Tp>>,
    __pred: impl Fn(T) -> bool + Copy,
) -> usize
where
    __wrap_iter<*mut _Tp>: RemoveIfBuiltinFunction<T>,
{
    let old_size = vector::size(__c);
    vector::erase_wrap_iter(
        __c,
        __wrap_iter::from_ptr(<__wrap_iter<*mut _Tp> as RemoveIfBuiltinFunction<T>>::remove_if(
            vector::begin_mut(__c),
            vector::end_mut(__c),
            __pred,
        )),
        __wrap_iter::from_ptr(vector::end_mut(__c)),
    );
    old_size.wrapping_sub(vector::size(__c))
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn erase_if<_Tp: Copy, T: Copy>(
    __c: *mut vector<_Tp, allocator<_Tp>>,
    __pred: impl Fn(T) -> bool + Copy,
) -> usize
where
    _Tp: Dtor<(), (), (), 0, 0, 0> + OpAssign<*mut _Tp, (), (), ()>,
    __wrap_iter<*mut _Tp>: RemoveIf<T>,
{
    let old_size = vector::size(__c);
    vector::<_Tp, allocator<_Tp>>::erase_wrap_iter_ptr___wrap_iter(
        __c,
        __wrap_iter::from_ptr(<__wrap_iter<*mut _Tp> as RemoveIf<T>>::remove_if(
            vector::begin_mut(__c),
            vector::end_mut(__c),
            __pred,
        )),
        __wrap_iter::from_ptr(vector::end_mut(__c)),
    );
    old_size.wrapping_sub(vector::size(__c))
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
pub struct __vector_layout<_Tp, _Allocator> {
    pub __begin: *mut _Tp,
    pub __size: usize,
    pub __capacity: usize,
    pub _of: PhantomData<_Allocator>,
}

#[cfg(feature = "v8")]
pub type VectorLayoutRehashEntry = __vector_layout<RehashEntry<LocalIsolate>, allocator<RehashEntry<LocalIsolate>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutRehashEntry_2 = __vector_layout<RehashEntry<Isolate>, allocator<RehashEntry<Isolate>>>;

#[cfg(feature = "unittests")]
pub type VectorLayoutGCedBasicCrossThreadPersistentStrongCrossThreadPersistentPolicy = __vector_layout<
    BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>,
    allocator<BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutGCedBasicCrossThreadPersistentWeakCrossThreadPersistentPolicy = __vector_layout<
    BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>,
    allocator<BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutGCedBasicMember = __vector_layout<
    BasicMember<member_unittest::GCed, UntracedMemberTag, NoWriteBarrierPolicy>,
    allocator<BasicMember<member_unittest::GCed, UntracedMemberTag, NoWriteBarrierPolicy>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutGCedBasicPersistentGCedStrongPersistentPolicy = __vector_layout<
    BasicPersistent<GCed, StrongPersistentPolicy>,
    allocator<BasicPersistent<GCed, StrongPersistentPolicy>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutGCedBasicPersistentGCedWeakPersistentPolicy = __vector_layout<
    BasicPersistent<GCed, WeakPersistentPolicy>,
    allocator<BasicPersistent<GCed, WeakPersistentPolicy>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutGCedBasicPersistent131072 = __vector_layout<
    BasicPersistent<heap_page_unittest::GCed<131072>, StrongPersistentPolicy>,
    allocator<BasicPersistent<heap_page_unittest::GCed<131072>, StrongPersistentPolicy>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutGCedBasicPersistent240 = __vector_layout<
    BasicPersistent<sweeper_unittest::GCed<240>, StrongPersistentPolicy>,
    allocator<BasicPersistent<sweeper_unittest::GCed<240>, StrongPersistentPolicy>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutGCedBasicPersistent8 = __vector_layout<
    BasicPersistent<heap_page_unittest::GCed<8>, StrongPersistentPolicy>,
    allocator<BasicPersistent<heap_page_unittest::GCed<8>, StrongPersistentPolicy>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutEphemeronKey = __vector_layout<
    BasicPersistent<EphemeronKey, StrongPersistentPolicy>,
    allocator<BasicPersistent<EphemeronKey, StrongPersistentPolicy>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutMicrotaskQueue = __vector_layout<
    BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>,
    allocator<BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutStringDictionaryEntry =
    __vector_layout<DictionaryEntry<string>, allocator<DictionaryEntry<string>>>;

#[cfg(feature = "unittests")]
pub type VectorLayoutI32DictionaryEntry =
    __vector_layout<DictionaryEntry<vector<i32, allocator<i32>>>, AllocatorI32DictionaryEntry>;

#[cfg(feature = "unittests")]
pub type VectorLayoutU8DictionaryEntry =
    __vector_layout<DictionaryEntry<vector<u8, allocator<u8>>>, AllocatorU8DictionaryEntry>;

#[cfg(feature = "unittests")]
pub type VectorLayoutU16DictionaryEntry =
    __vector_layout<DictionaryEntry<vector<u16, allocator<u16>>>, AllocatorU16DictionaryEntry>;

#[cfg(feature = "v8")]
pub type VectorLayoutWorklistLocal =
    __vector_layout<WorklistLocal<TaggedHeapObject, 64>, allocator<WorklistLocal<TaggedHeapObject, 64>>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_2<_Tp, _Allocator> {
    pub __begin: *mut _Tp,
    pub __size: usize,
    pub __capacity: usize,
    pub __alloc: _Allocator,
}

#[cfg(feature = "shell")]
pub type VectorLayoutQuarantineSlot = __vector_layout<
    QuarantineSlot<{ quarantine_target::MIRACLE_OBJECTS }>,
    InternalAllocator<QuarantineSlot<{ quarantine_target::MIRACLE_OBJECTS }>>,
>;

#[cfg(feature = "shell")]
pub type VectorLayoutQuarantineSlot_2 = __vector_layout<
    QuarantineSlot<{ quarantine_target::SANITIZED_OBJECTS }>,
    InternalAllocator<QuarantineSlot<{ quarantine_target::SANITIZED_OBJECTS }>>,
>;

pub type VectorLayoutF64Array = __vector_layout<array<f64, 8>, allocator<array<f64, 8>>>;

pub type VectorLayoutF32_16 = __vector_layout<array<f32, 16>, allocator<array<f32, 16>>>;

pub type VectorLayoutF32_8 = __vector_layout<array<f32, 8>, allocator<array<f32, 8>>>;

pub type VectorLayoutI32Array = __vector_layout<array<i32, 4>, allocator<array<i32, 4>>>;

pub type VectorLayoutI16 = __vector_layout<array<i16, 16>, allocator<array<i16, 16>>>;

pub type VectorLayoutI8Array16 = __vector_layout<array<i8, 16>, allocator<array<i8, 16>>>;

pub type VectorLayoutI8Array32 = __vector_layout<array<i8, 32>, allocator<array<i8, 32>>>;

pub type VectorLayoutU8Array16 = __vector_layout<array<u8, 16>, allocator<array<u8, 16>>>;

pub type VectorLayoutU8Array32 = __vector_layout<array<u8, 32>, allocator<array<u8, 32>>>;

pub type VectorLayoutUsizeArray12 = __vector_layout<array<usize, 12>, allocator<array<usize, 12>>>;

pub type VectorLayoutUsizeArray4 = __vector_layout<array<usize, 4>, allocator<array<usize, 4>>>;

pub type VectorLayoutUsizeArray8 = __vector_layout<array<usize, 8>, allocator<array<usize, 8>>>;

pub type VectorLayoutU16Array = __vector_layout<array<u16, 16>, allocator<array<u16, 16>>>;

#[cfg(feature = "unittests")]
pub type VectorLayoutSimd128_2 = __vector_layout<array<Simd128, 2>, allocator<array<Simd128, 2>>>;

#[cfg(feature = "unittests")]
pub type VectorLayoutSimd128_3 = __vector_layout<array<Simd128, 3>, allocator<array<Simd128, 3>>>;

#[cfg(feature = "unittests")]
pub type VectorLayoutSimd128_4 = __vector_layout<array<Simd128, 4>, allocator<array<Simd128, 4>>>;

#[cfg(feature = "unittests")]
pub type VectorLayoutCopyableAnyList =
    __vector_layout<list<CopyableAny, allocator<CopyableAny>>, allocator<list<CopyableAny, allocator<CopyableAny>>>>;

pub type VectorLayoutElementOfImplCorpusTypeList = __vector_layout<
    list<ElementOfImplCorpusType, allocator<usize>>,
    allocator<list<ElementOfImplCorpusType, allocator<usize>>>,
>;

pub type VectorLayoutI32List = __vector_layout<list<i32, allocator<i32>>, allocator<list<i32, allocator<i32>>>>;

#[cfg(feature = "unittests")]
pub type VectorLayoutI8ListTuple =
    __vector_layout<list<TupleI8, allocator<TupleI8>>, allocator<list<TupleI8, allocator<TupleI8>>>>;

#[cfg(feature = "unittests")]
pub type VectorLayoutElementOfImplCorpusTypeList_2 = __vector_layout<
    list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>,
    allocator<list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutU8ListTuple = __vector_layout<
    list<TupleU8ListU8, allocator<TupleU8ListU8>>,
    allocator<list<TupleU8ListU8, allocator<TupleU8ListU8>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutStringTuple = __vector_layout<
    list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>,
    allocator<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutI8ListVariant = __vector_layout<
    list<TupleI8Variant, allocator<TupleI8Variant>>,
    allocator<list<TupleI8Variant, allocator<TupleI8Variant>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutElementOfImplCorpusTypeVariantList = __vector_layout<
    list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
    allocator<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutVariantTuple = __vector_layout<
    list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>,
    allocator<list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutElementOfImplCorpusTypeVariantVariant = __vector_layout<
    list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
    allocator<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutU8List = __vector_layout<
    list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>,
    allocator<list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutTupleList = __vector_layout<
    list<VariantVariant, allocator<VariantVariant>>,
    allocator<list<VariantVariant, allocator<VariantVariant>>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorLayoutTypePtr = __vector_layout<optional<*const Type>, allocator<optional<*const Type>>>;

pub type VectorLayoutI32Optional = __vector_layout<optional<i32>, allocator<optional<i32>>>;

pub type VectorLayoutI8Pair = __vector_layout<pair<i8, i8>, allocator<pair<i8, i8>>>;

pub type VectorLayoutStrPairStr = __vector_layout<pair<*const i8, *const i8>, allocator<pair<*const i8, *const i8>>>;

pub type VectorLayoutStrPairI32 = __vector_layout<pair<*const i8, i32>, allocator<pair<*const i8, i32>>>;

#[cfg(feature = "redline")]
pub type VectorLayoutBuiltinGlobal = __vector_layout<
    pair<*const BuiltinGlobal, *const BuiltinFunction>,
    allocator<pair<*const BuiltinGlobal, *const BuiltinFunction>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutUseCounterFeature =
    __vector_layout<pair<UseCounterFeature, i32>, allocator<pair<UseCounterFeature, i32>>>;

pub type VectorLayoutVoid =
    __vector_layout<pair<*const rt::c_void, *const rt::c_void>, allocator<pair<*const rt::c_void, *const rt::c_void>>>;

#[cfg(feature = "unittests")]
pub type VectorLayoutHeapObjectHeader =
    __vector_layout<pair<*mut HeapObjectHeader, bool>, allocator<pair<*mut HeapObjectHeader, bool>>>;

pub type VectorLayoutF64Pair = __vector_layout<pair<f64, usize>, allocator<pair<f64, usize>>>;

pub type VectorLayoutI32PairI32 = __vector_layout<pair<i32, i32>, allocator<pair<i32, i32>>>;

pub type VectorLayoutI32PairUsize = __vector_layout<pair<i32, usize>, allocator<pair<i32, usize>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutI32PairLabel = __vector_layout<pair<i32, *mut Label>, allocator<pair<i32, *mut Label>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutI32PairValueNode =
    __vector_layout<pair<i32, *mut ValueNode>, allocator<pair<i32, *mut ValueNode>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutI32PairString16 = __vector_layout<pair<i32, String16>, allocator<pair<i32, String16>>>;

pub type VectorLayoutIsizePair = __vector_layout<pair<isize, isize>, allocator<pair<isize, isize>>>;

#[cfg(feature = "redline")]
pub type VectorLayoutBuilderSlot =
    __vector_layout<pair<BuilderSlot, *mut Statement>, allocator<pair<BuilderSlot, *mut Statement>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutNativeModulePair =
    __vector_layout<pair<shared_ptr<NativeModule>, bool>, allocator<pair<shared_ptr<NativeModule>, bool>>>;

pub type VectorLayoutU8Pair = __vector_layout<pair<span<u8, *const u8>, rt::MemberFn>, AllocatorU8Pair>;

#[cfg(feature = "unittests")]
pub type VectorLayoutStringPairValue = __vector_layout<pair<string, Value>, allocator<pair<string, Value>>>;

pub type VectorLayoutStringPairF64 = __vector_layout<pair<string, f64>, allocator<pair<string, f64>>>;

#[cfg(feature = "unittests")]
pub type VectorLayoutStringPairRegexp =
    __vector_layout<pair<string, *mut Regexp>, allocator<pair<string, *mut Regexp>>>;

#[cfg(feature = "redline")]
pub type VectorLayoutStringPairJsonValue = __vector_layout<pair<string, JsonValue>, allocator<pair<string, JsonValue>>>;

pub type VectorLayoutStringPairString = __vector_layout<pair<string, string>, allocator<pair<string, string>>>;

pub type VectorLayoutStringPairUsize = __vector_layout<pair<string, usize>, allocator<pair<string, usize>>>;

#[cfg(feature = "shell")]
pub type VectorLayoutStringPairCounter =
    __vector_layout<pair<string, *mut Counter>, allocator<pair<string, *mut Counter>>>;

#[cfg(feature = "unittests")]
pub type VectorLayoutStringPairByteSize = __vector_layout<pair<string, ByteSize>, allocator<pair<string, ByteSize>>>;

#[cfg(feature = "torque_base")]
pub type VectorLayoutStringPairJsonValue_2 =
    __vector_layout<pair<string, json::JsonValue>, allocator<pair<string, json::JsonValue>>>;

pub type VectorLayoutStringViewBool = __vector_layout<pair<string_view, bool>, allocator<pair<string_view, bool>>>;

pub type VectorLayoutStringViewI32 = __vector_layout<pair<string_view, i32>, allocator<pair<string_view, i32>>>;

#[cfg(feature = "redline")]
pub type VectorLayoutStringViewExpression =
    __vector_layout<pair<string_view, *mut Expression>, allocator<pair<string_view, *mut Expression>>>;

pub type VectorLayoutStringViewStringView =
    __vector_layout<pair<string_view, string_view>, allocator<pair<string_view, string_view>>>;

#[cfg(feature = "unittests")]
pub type VectorLayoutStringHasSubstrMatcher = __vector_layout<
    pair<PolymorphicMatcher<HasSubstrMatcher>, LineAndColumn>,
    allocator<pair<PolymorphicMatcher<HasSubstrMatcher>, LineAndColumn>>,
>;

pub type VectorLayoutU32PairF64 = __vector_layout<pair<u32, f64>, allocator<pair<u32, f64>>>;

pub type VectorLayoutU32PairI32 = __vector_layout<pair<u32, i32>, allocator<pair<u32, i32>>>;

pub type VectorLayoutU32PairString = __vector_layout<pair<u32, string>, allocator<pair<u32, string>>>;

pub type VectorLayoutU32PairU8 = __vector_layout<pair<u32, u8>, allocator<pair<u32, u8>>>;

pub type VectorLayoutU32PairU32 = __vector_layout<pair<u32, u32>, allocator<pair<u32, u32>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutU32PairCallTargetVector =
    __vector_layout<pair<u32, CallTargetVector>, allocator<pair<u32, CallTargetVector>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutU32PairUnresolvedForwardRef =
    __vector_layout<pair<u32, UnresolvedForwardRef<Isolate>>, allocator<pair<u32, UnresolvedForwardRef<Isolate>>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutU32PairUnresolvedForwardRef_2 = __vector_layout<
    pair<u32, UnresolvedForwardRef<LocalIsolate>>,
    allocator<pair<u32, UnresolvedForwardRef<LocalIsolate>>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutU32PairWellKnownImport =
    __vector_layout<pair<u32, WellKnownImport>, allocator<pair<u32, WellKnownImport>>>;

pub type VectorLayoutUsizePairStr = __vector_layout<pair<usize, *const i8>, allocator<pair<usize, *const i8>>>;

pub type VectorLayoutUsizePairI32 = __vector_layout<pair<usize, i32>, allocator<pair<usize, i32>>>;

pub type VectorLayoutUsizePairU32 = __vector_layout<pair<usize, u32>, allocator<pair<usize, u32>>>;

pub type VectorLayoutUsizePairUsize = __vector_layout<pair<usize, usize>, allocator<pair<usize, usize>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutUsizePairNormalPage =
    __vector_layout<pair<usize, *mut NormalPage>, allocator<pair<usize, *mut NormalPage>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutContextPair =
    __vector_layout<pair<Global<Context>, *const i8>, allocator<pair<Global<Context>, *const i8>>>;

#[cfg(feature = "shell")]
pub type VectorLayoutStringPairGlobal = __vector_layout<pair<Global<String>, Global<Module>>, AllocatorStringGlobal>;

#[cfg(feature = "v8")]
pub type VectorLayoutJSDispatchHandle =
    __vector_layout<pair<JSDispatchHandle, u16>, allocator<pair<JSDispatchHandle, u16>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutGlobalHandlesNode = __vector_layout<
    pair<*mut GlobalHandlesNode, PendingPhantomCallback>,
    allocator<pair<*mut GlobalHandlesNode, PendingPhantomCallback>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutAccessorPairHandle =
    __vector_layout<pair<Handle<AccessorPair>, Handle<NativeContext>>, AllocatorAccessorPairHandle>;

#[cfg(feature = "v8")]
pub type VectorLayoutObjectPair = __vector_layout<pair<Handle<Object>, Handle<Object>>, AllocatorObject>;

#[cfg(feature = "v8")]
pub type VectorLayoutSharedFunctionInfoPair =
    __vector_layout<pair<Handle<SharedFunctionInfo>, Handle<AbstractCode>>, AllocatorSharedFunctionInfoHandle>;

#[cfg(feature = "v8")]
pub type VectorLayoutStringPairHandle =
    __vector_layout<pair<Handle<crate::src::objects::string::String>, Handle<Object>>, AllocatorStringHandle>;

#[cfg(feature = "v8")]
pub type VectorLayoutLiteralClassLiteralProperty = __vector_layout<
    pair<*mut Literal, *mut Accessors<ClassLiteralProperty>>,
    allocator<pair<*mut Literal, *mut Accessors<ClassLiteralProperty>>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutLiteralObjectLiteralProperty = __vector_layout<
    pair<*mut Literal, *mut Accessors<ObjectLiteralProperty>>,
    allocator<pair<*mut Literal, *mut Accessors<ObjectLiteralProperty>>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutParallelWorkItem =
    __vector_layout<pair<ParallelWorkItem, *mut MutablePage>, allocator<pair<ParallelWorkItem, *mut MutablePage>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutVariable =
    __vector_layout<pair<*mut Variable, *mut Variable>, allocator<pair<*mut Variable, *mut Variable>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutVariableProxy =
    __vector_layout<pair<*mut VariableProxy, i32>, allocator<pair<*mut VariableProxy, i32>>>;

#[cfg(feature = "unittests")]
pub type VectorLayoutLocationOperand =
    __vector_layout<pair<LocationOperand, LocationOperand>, allocator<pair<LocationOperand, LocationOperand>>>;

#[cfg(feature = "torque_base")]
pub type VectorLayoutGenericCallable =
    __vector_layout<pair<*mut GenericCallable, string>, allocator<pair<*mut GenericCallable, string>>>;

#[cfg(feature = "torque_base")]
pub type VectorLayoutSourcePosition =
    __vector_layout<pair<SourcePosition, SourcePosition>, allocator<pair<SourcePosition, SourcePosition>>>;

#[cfg(feature = "torque_base")]
pub type VectorLayoutTorqueMacro =
    __vector_layout<pair<*mut TorqueMacro, SourceId>, allocator<pair<*mut TorqueMacro, SourceId>>>;

#[cfg(feature = "testing")]
pub type VectorLayoutWasmValuePair = __vector_layout<pair<WasmValue, WasmValue>, allocator<pair<WasmValue, WasmValue>>>;

#[cfg(feature = "unittests")]
pub type VectorLayoutFn = __vector_layout<
    pair<Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>, *const rt::c_void>,
    allocator<pair<Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>, *const rt::c_void>>,
>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type VectorLayoutFn_2 = __vector_layout<
    pair<Option<unsafe fn(*mut v8_isolate::Isolate, *mut EmbedderGraph, *mut rt::c_void)>, *mut rt::c_void>,
    AllocatorFnPair,
>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type VectorLayoutFn_3 = __vector_layout<
    pair<Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void>,
    allocator<pair<Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void>>,
>;

#[cfg(feature = "testing")]
pub type VectorLayoutExpectationBase =
    __vector_layout<shared_ptr<ExpectationBase>, allocator<shared_ptr<ExpectationBase>>>;

#[cfg(feature = "unittests")]
pub type VectorLayoutTestInfo = __vector_layout<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<RandomNumberGeneratorTest, i32>>,
    allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<RandomNumberGeneratorTest, i32>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutTestInfo_2 = __vector_layout<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<BytecodeVerifierForbiddenRuntimeFunctionTest, FunctionId>>,
    allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<BytecodeVerifierForbiddenRuntimeFunctionTest, FunctionId>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutTestInfo_3 = __vector_layout<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<ExperimentalFlagImplicationTest, FlagAndName>>,
    allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<ExperimentalFlagImplicationTest, FlagAndName>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutTestInfo_4 = __vector_layout<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<MicrotaskQueueTest, MicrotaskQueueTestConfig>>,
    allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<MicrotaskQueueTest, MicrotaskQueueTestConfig>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutTestInfo_5 = __vector_layout<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<SlotConstraintTest, TupleParameterType>>,
    allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<SlotConstraintTest, TupleParameterType>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutTestInfo_6 = __vector_layout<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<CommonSharedOperatorTest, SharedOperator>>,
    allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<CommonSharedOperatorTest, SharedOperator>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutTestInfo_7 = __vector_layout<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<JSSharedOperatorTest, js_operator_unittest::SharedOperator>>,
    allocator<
        shared_ptr<ParameterizedTestSuiteInfoTestInfo<JSSharedOperatorTest, js_operator_unittest::SharedOperator>>,
    >,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutTestInfo_8 = __vector_layout<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<MachineLoadOperatorTest, TupleMachineRepresentationMachineType>>,
    allocator<
        shared_ptr<ParameterizedTestSuiteInfoTestInfo<MachineLoadOperatorTest, TupleMachineRepresentationMachineType>>,
    >,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutTestInfo_9 = __vector_layout<
    shared_ptr<
        ParameterizedTestSuiteInfoTestInfo<MachineStoreOperatorTest, TupleMachineRepresentationMachineRepresentation>,
    >,
    allocator<
        shared_ptr<
            ParameterizedTestSuiteInfoTestInfo<
                MachineStoreOperatorTest,
                TupleMachineRepresentationMachineRepresentation,
            >,
        >,
    >,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutTestInfo_10 = __vector_layout<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<SimplifiedElementAccessOperatorTest, ElementAccess>>,
    allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<SimplifiedElementAccessOperatorTest, ElementAccess>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutTestInfo_11 = __vector_layout<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<SimplifiedPureOperatorTest, PureOperator>>,
    allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<SimplifiedPureOperatorTest, PureOperator>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutTestInfo_12 = __vector_layout<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>>,
    allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutTestInfo_13 = __vector_layout<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<LoopUnrollingAnalyzerPartialUnrollTest, BoundedPartialLoop>>,
    allocator<
        shared_ptr<ParameterizedTestSuiteInfoTestInfo<LoopUnrollingAnalyzerPartialUnrollTest, BoundedPartialLoop>>,
    >,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutTestInfo_14 = __vector_layout<
    shared_ptr<
        ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorTestWithParam<MachineType>, MachineType>,
    >,
    AllocatorTestInfo,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutTestInfo_15 = __vector_layout<
    shared_ptr<
        ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorChangeUint32ToUint64Test, BinaryOperation>,
    >,
    allocator<
        shared_ptr<
            ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorChangeUint32ToUint64Test, BinaryOperation>,
        >,
    >,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutTestInfo_16 = __vector_layout<
    shared_ptr<
        ParameterizedTestSuiteInfoTestInfo<
            TurboshaftInstructionSelectorChangeInt32ToInt64Test,
            LoadWithToInt64Extension,
        >,
    >,
    allocator<
        shared_ptr<
            ParameterizedTestSuiteInfoTestInfo<
                TurboshaftInstructionSelectorChangeInt32ToInt64Test,
                LoadWithToInt64Extension,
            >,
        >,
    >,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutTestInfo_17 = __vector_layout<
    shared_ptr<
        ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test, MachInst2>,
    >,
    allocator<
        shared_ptr<
            ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test, MachInst2>,
        >,
    >,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutTestInfo_18 = __vector_layout<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess>>,
    allocator<
        shared_ptr<ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess>>,
    >,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutTestInfo_19 = __vector_layout<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128>>,
    allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutTestInfo_20 = __vector_layout<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle>>,
    allocator<
        shared_ptr<ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle>>,
    >,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutTestInfo_21 = __vector_layout<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorBranchIfOverflowTest, OverflowBinopOp>>,
    allocator<
        shared_ptr<
            ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorBranchIfOverflowTest, OverflowBinopOp>,
        >,
    >,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutTestInfo_22 = __vector_layout<
    shared_ptr<
        ParameterizedTestSuiteInfoTestInfo<
            TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
            ShuffleWithZeroInput,
        >,
    >,
    allocator<
        shared_ptr<
            ParameterizedTestSuiteInfoTestInfo<
                TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
                ShuffleWithZeroInput,
            >,
        >,
    >,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutTestInfo_23 = __vector_layout<
    shared_ptr<
        ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorSIMDSwizzleConstantTest, SwizzleConstants>,
    >,
    allocator<
        shared_ptr<
            ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorSIMDSwizzleConstantTest, SwizzleConstants>,
        >,
    >,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutTestInfo_24 = __vector_layout<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<BytecodeGeneratorTest, path>>,
    allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<BytecodeGeneratorTest, path>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutTestInfo_25 = __vector_layout<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<SourcePositionTest, TupleI32TestCaseData>>,
    allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<SourcePositionTest, TupleI32TestCaseData>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutTestInfo_26 = __vector_layout<
    shared_ptr<ParameterizedTestSuiteInfoTestInfoFunctionBodyDecoderTestAtomicInvalid>,
    allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfoFunctionBodyDecoderTestAtomicInvalid>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutTestInfo_27 = __vector_layout<
    shared_ptr<
        ParameterizedTestSuiteInfoTestInfo<
            FunctionBodyDecoderTestAtomicInvalidPacked,
            TupleValueTypeSharedFlagSharedFlagTag,
        >,
    >,
    allocator<
        shared_ptr<
            ParameterizedTestSuiteInfoTestInfo<
                FunctionBodyDecoderTestAtomicInvalidPacked,
                TupleValueTypeSharedFlagSharedFlagTag,
            >,
        >,
    >,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutTestInfo_28 = __vector_layout<
    shared_ptr<ParameterizedTestSuiteInfoTestInfoFunctionBodyDecoderTestAtomicRMWInvalid>,
    allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfoFunctionBodyDecoderTestAtomicRMWInvalid>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutTestInfo_29 = __vector_layout<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>>,
    allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutTestInfo_30 = __vector_layout<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<FunctionBodyDecoderTestTable64, AddressType>>,
    allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<FunctionBodyDecoderTestTable64, AddressType>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutTestInfo_31 = __vector_layout<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<ParameterizedMemoryProtectionTestWithSignalHandling, TupleBoolBool>>,
    allocator<
        shared_ptr<
            ParameterizedTestSuiteInfoTestInfo<ParameterizedMemoryProtectionTestWithSignalHandling, TupleBoolBool>,
        >,
    >,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutTestInfo_32 = __vector_layout<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<TrapHandlerTest, TrapHandlerStyle>>,
    allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<TrapHandlerTest, TrapHandlerStyle>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutTestInfo_33 = __vector_layout<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<WasmUseCounterTest, CompileType>>,
    allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<WasmUseCounterTest, CompileType>>>,
>;

#[cfg(feature = "shell")]
pub type VectorLayoutAsyncHooksWrap =
    __vector_layout<shared_ptr<AsyncHooksWrap>, allocator<shared_ptr<AsyncHooksWrap>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutBackingStore = __vector_layout<shared_ptr<BackingStore>, allocator<shared_ptr<BackingStore>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutValueGlobal =
    __vector_layout<shared_ptr<Global<v8_value::Value>>, allocator<shared_ptr<Global<v8_value::Value>>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutBackingStore_2 =
    __vector_layout<shared_ptr<backing_store::BackingStore>, allocator<shared_ptr<backing_store::BackingStore>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutNativeModuleSharedPtr =
    __vector_layout<shared_ptr<NativeModule>, allocator<shared_ptr<NativeModule>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutSectionBuffer = __vector_layout<shared_ptr<SectionBuffer>, allocator<shared_ptr<SectionBuffer>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutAsyncStackTrace =
    __vector_layout<shared_ptr<AsyncStackTrace>, allocator<shared_ptr<AsyncStackTrace>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutStackFrame = __vector_layout<shared_ptr<StackFrame>, allocator<shared_ptr<StackFrame>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutV8DebuggerScriptSharedPtr =
    __vector_layout<shared_ptr<V8DebuggerScript>, allocator<shared_ptr<V8DebuggerScript>>>;

pub type VectorLayoutI8Span = __vector_layout<span<i8, *const i8>, allocator<span<i8, *const i8>>>;

pub type VectorLayoutStrTuple =
    __vector_layout<tuple<*const i8, usize, usize>, allocator<tuple<*const i8, usize, usize>>>;

#[cfg(feature = "unittests")]
pub type VectorLayoutCopyableAnyTuple =
    __vector_layout<tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>, AllocatorCopyableAnyTuple>;

#[cfg(feature = "unittests")]
pub type VectorLayoutCopyableAnyTupleTuple = __vector_layout<
    tuple<CopyableAny, CopyableAny, CopyableAny>,
    allocator<tuple<CopyableAny, CopyableAny, CopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutElementOfImplCorpusTypeTupleCopyableAny = __vector_layout<
    tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
    allocator<tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutElementOfImplCorpusTypeTupleCopyableAny_2 = __vector_layout<
    tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>,
    AllocatorElementOfImplCorpusTypeTupleCopyableAny,
>;

pub type VectorLayoutElementOfImplCorpusTypeTupleElementOfImplCorpusType = __vector_layout<
    tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
    AllocatorElementOfImplCorpusTypeTupleElementOfImplCorpusType,
>;

pub type VectorLayoutElementOfImplCorpusTypeTupleU8 = __vector_layout<
    tuple_13<ElementOfImplCorpusType, u8, bool>,
    allocator<tuple_13<ElementOfImplCorpusType, u8, bool>>,
>;

pub type VectorLayoutElementOfImplCorpusTypeTupleElementOfImplCorpusType_2 = __vector_layout<
    tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
    allocator<tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutASTNode =
    __vector_layout<tuple<ASTNode, CopyableAny, CopyableAny>, allocator<tuple<ASTNode, CopyableAny, CopyableAny>>>;

pub type VectorLayoutI32TupleTuple = __vector_layout<tuple<i32, i32, tuple_1_3>, allocator<tuple<i32, i32, tuple_1_3>>>;

pub type VectorLayoutI32TupleArray = __vector_layout<TupleArray<array<i32, 4>>, allocator<TupleArray<array<i32, 4>>>>;

#[cfg(feature = "unittests")]
pub type VectorLayoutCopyableAnyListTuple =
    __vector_layout<TupleList<list<CopyableAny, allocator<CopyableAny>>>, AllocatorCopyableAnyList>;

pub type VectorLayoutI32TupleList = __vector_layout<TupleListList<list<i32, allocator<i32>>>, AllocatorI32Tuple>;

#[cfg(feature = "unittests")]
pub type VectorLayoutStringTupleTuple = __vector_layout<
    TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
    AllocatorStringTuple,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutElementOfImplCorpusTypeVariantList_2 = __vector_layout<
    TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>,
    AllocatorElementOfImplCorpusTypeTupleVariant,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutTupleVariant = __vector_layout<
    TupleList<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>,
    AllocatorTuple,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutVariantList =
    __vector_layout<TupleList<list<VariantVariant, allocator<VariantVariant>>>, AllocatorVariant>;

#[cfg(feature = "unittests")]
pub type VectorLayoutCopyableAnyTupleTuple_2 =
    __vector_layout<TupleTuple<TupleCopyableAny>, allocator<TupleTuple<TupleCopyableAny>>>;

pub type VectorLayoutElementOfImplCorpusTypeTuple =
    __vector_layout<TupleTuple<tuple_1_4>, allocator<TupleTuple<tuple_1_4>>>;

pub type VectorLayoutU32Tuple = __vector_layout<tuple<u32, u32, u32>, allocator<tuple<u32, u32, u32>>>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type VectorLayoutFlagPtr = __vector_layout<tuple_2<*mut Flag, *mut Flag>, allocator<tuple_2<*mut Flag, *mut Flag>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutHeapObjectTagged =
    __vector_layout<tuple<TaggedHeapObject, SlotType, usize>, allocator<tuple<TaggedHeapObject, SlotType, usize>>>;

#[cfg(feature = "unittests")]
pub type VectorLayoutWasmOpcode =
    __vector_layout<tuple<WasmOpcode, Float32, Float32>, allocator<tuple<WasmOpcode, Float32, Float32>>>;

#[cfg(feature = "cctest")]
pub type VectorLayoutMockTraceObject = __vector_layout<
    unique_ptr<MockTraceObject, default_delete<MockTraceObject>>,
    allocator<unique_ptr<MockTraceObject, default_delete<MockTraceObject>>>,
>;

#[cfg(feature = "cctest")]
pub type VectorLayoutApiTestFuzzer = __vector_layout<
    unique_ptr<ApiTestFuzzer, default_delete<ApiTestFuzzer>>,
    allocator<unique_ptr<ApiTestFuzzer, default_delete<ApiTestFuzzer>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutMutexTestThread = __vector_layout<
    unique_ptr<MutexTestThread, default_delete<MutexTestThread>>,
    allocator<unique_ptr<MutexTestThread, default_delete<MutexTestThread>>>,
>;

#[cfg(feature = "benchmarks")]
pub type VectorLayoutBenchmark = __vector_layout<
    unique_ptr<Benchmark, default_delete<Benchmark>>,
    allocator<unique_ptr<Benchmark, default_delete<Benchmark>>>,
>;

pub type VectorLayoutI8UniquePtr =
    __vector_layout<UniquePtrArray_2<[i8; 0], *mut i8>, allocator<UniquePtrArray_2<[i8; 0], *mut i8>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutCustomSpaceBase = __vector_layout<
    unique_ptr<CustomSpaceBase, default_delete<CustomSpaceBase>>,
    allocator<unique_ptr<CustomSpaceBase, default_delete<CustomSpaceBase>>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutBaseSpace = __vector_layout<
    unique_ptr<BaseSpace, default_delete<BaseSpace>>,
    allocator<unique_ptr<BaseSpace, default_delete<BaseSpace>>>,
>;

#[cfg(feature = "redline")]
pub type VectorLayoutGenerator = __vector_layout<
    unique_ptr<Generator, default_delete<Generator>>,
    allocator<unique_ptr<Generator, default_delete<Generator>>>,
>;

#[cfg(feature = "redline")]
pub type VectorLayoutMutator = __vector_layout<
    unique_ptr<Mutator, default_delete<Mutator>>,
    allocator<unique_ptr<Mutator, default_delete<Mutator>>>,
>;

#[cfg(feature = "redline")]
pub type VectorLayoutReducer = __vector_layout<
    unique_ptr<Reducer, default_delete<Reducer>>,
    allocator<unique_ptr<Reducer, default_delete<Reducer>>>,
>;

#[cfg(feature = "redline")]
pub type VectorLayoutWorker =
    __vector_layout<unique_ptr<Worker, default_delete<Worker>>, allocator<unique_ptr<Worker, default_delete<Worker>>>>;

pub type VectorLayoutU8UniquePtr =
    __vector_layout<UniquePtrArray_2<[u8; 0], *mut u8>, allocator<UniquePtrArray_2<[u8; 0], *mut u8>>>;

pub type VectorLayoutU32UniquePtr =
    __vector_layout<unique_ptr<u32, default_delete<u32>>, allocator<unique_ptr<u32, default_delete<u32>>>>;

#[cfg(feature = "unittests")]
pub type VectorLayoutDeserializeThread = __vector_layout<
    unique_ptr<DeserializeThread, default_delete<DeserializeThread>>,
    allocator<unique_ptr<DeserializeThread, default_delete<DeserializeThread>>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutEmbedderGraphNode = __vector_layout<
    unique_ptr<EmbedderGraphNode, default_delete<EmbedderGraphNode>>,
    allocator<unique_ptr<EmbedderGraphNode, default_delete<EmbedderGraphNode>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutMergeThread = __vector_layout<
    unique_ptr<MergeThread, default_delete<MergeThread>>,
    allocator<unique_ptr<MergeThread, default_delete<MergeThread>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutCachedData = __vector_layout<
    unique_ptr<CachedData, default_delete<CachedData>>,
    allocator<unique_ptr<CachedData, default_delete<CachedData>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutConsumeCodeCacheTask = __vector_layout<
    unique_ptr<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>,
    allocator<unique_ptr<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>>,
>;

#[cfg(feature = "shell")]
pub type VectorLayoutSerializationData = __vector_layout<
    unique_ptr<SerializationData, default_delete<SerializationData>>,
    allocator<unique_ptr<SerializationData, default_delete<SerializationData>>>,
>;

pub type VectorLayoutTask =
    __vector_layout<unique_ptr<Task, default_delete<Task>>, allocator<unique_ptr<Task, default_delete<Task>>>>;

#[cfg(feature = "unittests")]
pub type VectorLayoutConcurrentAllocationThread = __vector_layout<
    unique_ptr<ConcurrentAllocationThread, default_delete<ConcurrentAllocationThread>>,
    allocator<unique_ptr<ConcurrentAllocationThread, default_delete<ConcurrentAllocationThread>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutIdentityMapOnClientThread = __vector_layout<
    unique_ptr<IdentityMapOnClientThread, default_delete<IdentityMapOnClientThread>>,
    allocator<unique_ptr<IdentityMapOnClientThread, default_delete<IdentityMapOnClientThread>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutInfiniteLooperThread = __vector_layout<
    unique_ptr<InfiniteLooperThread, default_delete<InfiniteLooperThread>>,
    allocator<unique_ptr<InfiniteLooperThread, default_delete<InfiniteLooperThread>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutLargeObjectConcurrentAllocationThread = __vector_layout<
    unique_ptr<LargeObjectConcurrentAllocationThread, default_delete<LargeObjectConcurrentAllocationThread>>,
    allocator<unique_ptr<LargeObjectConcurrentAllocationThread, default_delete<LargeObjectConcurrentAllocationThread>>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutParallelItem = __vector_layout<
    unique_ptr<ParallelItem, default_delete<ParallelItem>>,
    allocator<unique_ptr<ParallelItem, default_delete<ParallelItem>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutSharedFixedArrayAllocationThread = __vector_layout<
    unique_ptr<SharedFixedArrayAllocationThread, default_delete<SharedFixedArrayAllocationThread>>,
    allocator<unique_ptr<SharedFixedArrayAllocationThread, default_delete<SharedFixedArrayAllocationThread>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutSharedLargeOldSpaceAllocationThread = __vector_layout<
    unique_ptr<SharedLargeOldSpaceAllocationThread, default_delete<SharedLargeOldSpaceAllocationThread>>,
    allocator<unique_ptr<SharedLargeOldSpaceAllocationThread, default_delete<SharedLargeOldSpaceAllocationThread>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutSharedMapSpaceAllocationThread = __vector_layout<
    unique_ptr<SharedMapSpaceAllocationThread, default_delete<SharedMapSpaceAllocationThread>>,
    allocator<unique_ptr<SharedMapSpaceAllocationThread, default_delete<SharedMapSpaceAllocationThread>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutSharedOldSpaceAllocationThread = __vector_layout<
    unique_ptr<SharedOldSpaceAllocationThread, default_delete<SharedOldSpaceAllocationThread>>,
    allocator<unique_ptr<SharedOldSpaceAllocationThread, default_delete<SharedOldSpaceAllocationThread>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutSharedTrustedLargeObjectSpaceAllocationThread = __vector_layout<
    unique_ptr<
        SharedTrustedLargeObjectSpaceAllocationThread,
        default_delete<SharedTrustedLargeObjectSpaceAllocationThread>,
    >,
    allocator<
        unique_ptr<
            SharedTrustedLargeObjectSpaceAllocationThread,
            default_delete<SharedTrustedLargeObjectSpaceAllocationThread>,
        >,
    >,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutSharedTrustedSpaceAllocationThread = __vector_layout<
    unique_ptr<SharedTrustedSpaceAllocationThread, default_delete<SharedTrustedSpaceAllocationThread>>,
    allocator<unique_ptr<SharedTrustedSpaceAllocationThread, default_delete<SharedTrustedSpaceAllocationThread>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutTrustedToSharedTrustedPointerOnClient = __vector_layout<
    unique_ptr<TrustedToSharedTrustedPointerOnClient, default_delete<TrustedToSharedTrustedPointerOnClient>>,
    allocator<unique_ptr<TrustedToSharedTrustedPointerOnClient, default_delete<TrustedToSharedTrustedPointerOnClient>>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutTaskState = __vector_layout<
    unique_ptr<TaskState, default_delete<TaskState>>,
    allocator<unique_ptr<TaskState, default_delete<TaskState>>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutCpuProfile = __vector_layout<
    unique_ptr<CpuProfile, default_delete<CpuProfile>>,
    allocator<unique_ptr<CpuProfile, default_delete<CpuProfile>>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutEvacuator = __vector_layout<
    unique_ptr<Evacuator, default_delete<Evacuator>>,
    allocator<unique_ptr<Evacuator, default_delete<Evacuator>>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutHeapSnapshot = __vector_layout<
    unique_ptr<HeapSnapshot, default_delete<HeapSnapshot>>,
    allocator<unique_ptr<HeapSnapshot, default_delete<HeapSnapshot>>>,
>;

#[cfg(feature = "testing")]
pub type VectorLayoutSetupGlobalTask = __vector_layout<
    unique_ptr<SetupGlobalTask, default_delete<SetupGlobalTask>>,
    allocator<unique_ptr<SetupGlobalTask, default_delete<SetupGlobalTask>>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutScavenger = __vector_layout<
    unique_ptr<Scavenger, default_delete<Scavenger>>,
    allocator<unique_ptr<Scavenger, default_delete<Scavenger>>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutBlockVector = __vector_layout<
    unique_ptr<BlockVector, default_delete<BlockVector>>,
    allocator<unique_ptr<BlockVector, default_delete<BlockVector>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutTestingAssemblerBuffer = __vector_layout<
    unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>,
    allocator<unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutTurbofanCompilationJob = __vector_layout<
    unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>,
    allocator<unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutUpdatingItem = __vector_layout<
    unique_ptr<UpdatingItem, default_delete<UpdatingItem>>,
    allocator<unique_ptr<UpdatingItem, default_delete<UpdatingItem>>>,
>;

#[cfg(feature = "builtins")]
pub type VectorLayoutCodeAssemblerLabel = __vector_layout<
    unique_ptr<CodeAssemblerLabel, default_delete<CodeAssemblerLabel>>,
    allocator<unique_ptr<CodeAssemblerLabel, default_delete<CodeAssemblerLabel>>>,
>;

#[cfg(feature = "debug_helper")]
pub type VectorLayoutObjectProperty = __vector_layout<
    unique_ptr<ObjectProperty, default_delete<ObjectProperty>>,
    allocator<unique_ptr<ObjectProperty, default_delete<ObjectProperty>>>,
>;

#[cfg(feature = "debug_helper")]
pub type VectorLayoutStructProperty = __vector_layout<
    unique_ptr<StructProperty, default_delete<StructProperty>>,
    allocator<unique_ptr<StructProperty, default_delete<StructProperty>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutIsolateAllocatingThread = __vector_layout<
    unique_ptr<IsolateAllocatingThread, default_delete<IsolateAllocatingThread>>,
    allocator<unique_ptr<IsolateAllocatingThread, default_delete<IsolateAllocatingThread>>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorLayoutInstanceTypeTree = __vector_layout<
    unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>,
    allocator<unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorLayoutAggregateType = __vector_layout<
    unique_ptr<AggregateType, default_delete<AggregateType>>,
    allocator<unique_ptr<AggregateType, default_delete<AggregateType>>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorLayoutAstNode = __vector_layout<
    unique_ptr<AstNode, default_delete<AstNode>>,
    allocator<unique_ptr<AstNode, default_delete<AstNode>>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorLayoutBitFieldStructType = __vector_layout<
    unique_ptr<BitFieldStructType, default_delete<BitFieldStructType>>,
    allocator<unique_ptr<BitFieldStructType, default_delete<BitFieldStructType>>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorLayoutDeclarable = __vector_layout<
    unique_ptr<Declarable, default_delete<Declarable>>,
    allocator<unique_ptr<Declarable, default_delete<Declarable>>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorLayoutNamespace = __vector_layout<
    unique_ptr<Namespace, default_delete<Namespace>>,
    allocator<unique_ptr<Namespace, default_delete<Namespace>>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorLayoutRule =
    __vector_layout<unique_ptr<Rule, default_delete<Rule>>, allocator<unique_ptr<Rule, default_delete<Rule>>>>;

#[cfg(feature = "torque_base")]
pub type VectorLayoutSymbol =
    __vector_layout<unique_ptr<Symbol, default_delete<Symbol>>, allocator<unique_ptr<Symbol, default_delete<Symbol>>>>;

#[cfg(feature = "torque_base")]
pub type VectorLayoutTypeUniquePtr =
    __vector_layout<unique_ptr<Type, default_delete<Type>>, allocator<unique_ptr<Type, default_delete<Type>>>>;

#[cfg(feature = "builtins")]
pub type VectorLayoutBlock =
    __vector_layout<unique_ptr<Block, default_delete<Block>>, allocator<unique_ptr<Block, default_delete<Block>>>>;

#[cfg(feature = "builtins")]
pub type VectorLayoutHandler = __vector_layout<
    unique_ptr<Handler, default_delete<Handler>>,
    allocator<unique_ptr<Handler, default_delete<Handler>>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutQueueImpl = __vector_layout<
    unique_ptr<QueueImpl, default_delete<QueueImpl>>,
    allocator<unique_ptr<QueueImpl, default_delete<QueueImpl>>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutAsyncCompileJob = __vector_layout<
    unique_ptr<AsyncCompileJob, default_delete<AsyncCompileJob>>,
    allocator<unique_ptr<AsyncCompileJob, default_delete<AsyncCompileJob>>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutCompilationEventCallback = __vector_layout<
    unique_ptr<CompilationEventCallback, default_delete<CompilationEventCallback>>,
    allocator<unique_ptr<CompilationEventCallback, default_delete<CompilationEventCallback>>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutStackMemory = __vector_layout<
    unique_ptr<StackMemory, default_delete<StackMemory>>,
    allocator<unique_ptr<StackMemory, default_delete<StackMemory>>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutWasmCode = __vector_layout<
    unique_ptr<WasmCode, default_delete<WasmCode>>,
    allocator<unique_ptr<WasmCode, default_delete<WasmCode>>>,
>;

#[cfg(feature = "testing")]
pub type VectorLayoutWasmFunctionCompiler = __vector_layout<
    unique_ptr<WasmFunctionCompiler, default_delete<WasmFunctionCompiler>>,
    allocator<unique_ptr<WasmFunctionCompiler, default_delete<WasmFunctionCompiler>>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutWorkerThread = __vector_layout<
    unique_ptr<DefaultWorkerThreadsTaskRunnerWorkerThread, default_delete<DefaultWorkerThreadsTaskRunnerWorkerThread>>,
    allocator<
        unique_ptr<
            DefaultWorkerThreadsTaskRunnerWorkerThread,
            default_delete<DefaultWorkerThreadsTaskRunnerWorkerThread>,
        >,
    >,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutTraceBufferChunk = __vector_layout<
    unique_ptr<TraceBufferChunk, default_delete<TraceBufferChunk>>,
    allocator<unique_ptr<TraceBufferChunk, default_delete<TraceBufferChunk>>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutV8DebuggerScriptUniquePtr = __vector_layout<
    unique_ptr<V8DebuggerScript, default_delete<V8DebuggerScript>>,
    allocator<unique_ptr<V8DebuggerScript, default_delete<V8DebuggerScript>>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutV8InspectorSessionInspectable = __vector_layout<
    unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>,
    allocator<unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutSearchMatch = __vector_layout<
    unique_ptr<SearchMatch, default_delete<SearchMatch>>,
    allocator<unique_ptr<SearchMatch, default_delete<SearchMatch>>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutBreakLocation = __vector_layout<
    unique_ptr<BreakLocation, default_delete<BreakLocation>>,
    allocator<unique_ptr<BreakLocation, default_delete<BreakLocation>>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutCallFrame = __vector_layout<
    unique_ptr<CallFrame, default_delete<CallFrame>>,
    allocator<unique_ptr<CallFrame, default_delete<CallFrame>>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutDebugSymbols = __vector_layout<
    unique_ptr<DebugSymbols, default_delete<DebugSymbols>>,
    allocator<unique_ptr<DebugSymbols, default_delete<DebugSymbols>>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutLocation = __vector_layout<
    unique_ptr<Location, default_delete<Location>>,
    allocator<unique_ptr<Location, default_delete<Location>>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutLocationRange = __vector_layout<
    unique_ptr<LocationRange, default_delete<LocationRange>>,
    allocator<unique_ptr<LocationRange, default_delete<LocationRange>>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutResolvedBreakpoint = __vector_layout<
    unique_ptr<ResolvedBreakpoint, default_delete<ResolvedBreakpoint>>,
    allocator<unique_ptr<ResolvedBreakpoint, default_delete<ResolvedBreakpoint>>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutScope =
    __vector_layout<unique_ptr<Scope, default_delete<Scope>>, allocator<unique_ptr<Scope, default_delete<Scope>>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutScriptPosition = __vector_layout<
    unique_ptr<ScriptPosition, default_delete<ScriptPosition>>,
    allocator<unique_ptr<ScriptPosition, default_delete<ScriptPosition>>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutSearchMatch_2 = __vector_layout<
    unique_ptr<Debugger::SearchMatch, default_delete<Debugger::SearchMatch>>,
    allocator<unique_ptr<Debugger::SearchMatch, default_delete<Debugger::SearchMatch>>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutCollectGarbageCallback = __vector_layout<
    unique_ptr<CollectGarbageCallback, default_delete<CollectGarbageCallback>>,
    allocator<unique_ptr<CollectGarbageCallback, default_delete<CollectGarbageCallback>>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutSamplingHeapProfileNode = __vector_layout<
    unique_ptr<SamplingHeapProfileNode, default_delete<SamplingHeapProfileNode>>,
    allocator<unique_ptr<SamplingHeapProfileNode, default_delete<SamplingHeapProfileNode>>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutSamplingHeapProfileSample = __vector_layout<
    unique_ptr<SamplingHeapProfileSample, default_delete<SamplingHeapProfileSample>>,
    allocator<unique_ptr<SamplingHeapProfileSample, default_delete<SamplingHeapProfileSample>>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutCoverageRange = __vector_layout<
    unique_ptr<CoverageRange, default_delete<CoverageRange>>,
    allocator<unique_ptr<CoverageRange, default_delete<CoverageRange>>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutFunctionCoverage = __vector_layout<
    unique_ptr<FunctionCoverage, default_delete<FunctionCoverage>>,
    allocator<unique_ptr<FunctionCoverage, default_delete<FunctionCoverage>>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutPositionTickInfo = __vector_layout<
    unique_ptr<PositionTickInfo, default_delete<PositionTickInfo>>,
    allocator<unique_ptr<PositionTickInfo, default_delete<PositionTickInfo>>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutProfileNode = __vector_layout<
    unique_ptr<ProfileNode, default_delete<ProfileNode>>,
    allocator<unique_ptr<ProfileNode, default_delete<ProfileNode>>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutScriptCoverage = __vector_layout<
    unique_ptr<ScriptCoverage, default_delete<ScriptCoverage>>,
    allocator<unique_ptr<ScriptCoverage, default_delete<ScriptCoverage>>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutCallArgument = __vector_layout<
    unique_ptr<CallArgument, default_delete<CallArgument>>,
    allocator<unique_ptr<CallArgument, default_delete<CallArgument>>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutCallFrame_2 = __vector_layout<
    unique_ptr<Runtime::CallFrame, default_delete<Runtime::CallFrame>>,
    allocator<unique_ptr<Runtime::CallFrame, default_delete<Runtime::CallFrame>>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutEntryPreview = __vector_layout<
    unique_ptr<EntryPreview, default_delete<EntryPreview>>,
    allocator<unique_ptr<EntryPreview, default_delete<EntryPreview>>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutInternalPropertyDescriptor = __vector_layout<
    unique_ptr<InternalPropertyDescriptor, default_delete<InternalPropertyDescriptor>>,
    allocator<unique_ptr<InternalPropertyDescriptor, default_delete<InternalPropertyDescriptor>>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutPrivatePropertyDescriptor = __vector_layout<
    unique_ptr<PrivatePropertyDescriptor, default_delete<PrivatePropertyDescriptor>>,
    allocator<unique_ptr<PrivatePropertyDescriptor, default_delete<PrivatePropertyDescriptor>>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutPropertyDescriptor = __vector_layout<
    unique_ptr<PropertyDescriptor, default_delete<PropertyDescriptor>>,
    allocator<unique_ptr<PropertyDescriptor, default_delete<PropertyDescriptor>>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutPropertyPreview = __vector_layout<
    unique_ptr<PropertyPreview, default_delete<PropertyPreview>>,
    allocator<unique_ptr<PropertyPreview, default_delete<PropertyPreview>>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutRemoteObject = __vector_layout<
    unique_ptr<RemoteObject, default_delete<RemoteObject>>,
    allocator<unique_ptr<RemoteObject, default_delete<RemoteObject>>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutDomain =
    __vector_layout<unique_ptr<Domain, default_delete<Domain>>, allocator<unique_ptr<Domain, default_delete<Domain>>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutDomain_2 = __vector_layout<
    unique_ptr<Schema::Domain, default_delete<Schema::Domain>>,
    allocator<unique_ptr<Schema::Domain, default_delete<Schema::Domain>>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutValueUniquePtr = __vector_layout<
    unique_ptr<Protocol::Value, default_delete<Protocol::Value>>,
    allocator<unique_ptr<Protocol::Value, default_delete<Protocol::Value>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutI8Variant =
    __vector_layout<variant_2<__traits<i8, ElementOfImplCorpusType>, UnionI8>, AllocatorI8>;

#[cfg(feature = "unittests")]
pub type VectorLayoutCopyableAnyVariant = __vector_layout<
    variant<TraitsString, CopyConstructorStringTuple>,
    allocator<variant<TraitsString, CopyConstructorStringTuple>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutElementOfImplCorpusTypeVariantElementOfImplCorpusType = __vector_layout<
    variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
    allocator<variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutElementOfImplCorpusTypeVariantI32 = __vector_layout<
    variant_2<__traits<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
    AllocatorElementOfImplCorpusTypeVariantI32,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutElementOfImplCorpusTypeVariantU32 = __vector_layout<
    variant_2<__traits<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
    AllocatorElementOfImplCorpusTypeVariantU32,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutElementOfImplCorpusTypeVariant = __vector_layout<
    variant_3<8, CopyAssignmentElementOfImplCorpusType>,
    allocator<variant_3<8, CopyAssignmentElementOfImplCorpusType>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutElementOfImplCorpusTypeVariantVariant_2 = __vector_layout<
    variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
    allocator<variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutFlagVariant =
    __vector_layout<variant_2<__traits<regexp_flags::Flag, regexp_flags::Flag>, UnionFlag>, AllocatorFlag>;

#[cfg(feature = "unittests")]
pub type VectorLayoutGenericKind =
    __vector_layout<variant_2<__traits<GenericKind, u32>, UnionGenericKind>, AllocatorGenericKind>;

#[cfg(feature = "testing")]
pub type VectorLayoutWasmValueVariant =
    __vector_layout<variant_2<__traits<WasmValue, PrintSymbol>, UnionWasmValuePrintSymbol>, AllocatorWasmValue>;

#[cfg(feature = "unittests")]
pub type VectorLayoutFunctionType =
    __vector_layout<variant_3<8, CopyAssignmentArrayType>, allocator<variant_3<8, CopyAssignmentArrayType>>>;

#[cfg(feature = "unittests")]
pub type VectorLayoutValueVector =
    __vector_layout<vector<Value, allocator<Value>>, allocator<vector<Value, allocator<Value>>>>;

#[cfg(feature = "unittests")]
pub type VectorLayoutLastEdgeAndCounter = __vector_layout<
    vector<LastEdgeAndCounter, allocator<LastEdgeAndCounter>>,
    allocator<vector<LastEdgeAndCounter, allocator<LastEdgeAndCounter>>>,
>;

pub type VectorLayoutF64Vector = __vector_layout<vector<f64, allocator<f64>>, allocator<vector<f64, allocator<f64>>>>;

#[cfg(feature = "unittests")]
pub type VectorLayoutRegexpDFAEdge = __vector_layout<
    vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>,
    allocator<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>,
>;

pub type VectorLayoutI32Vector = __vector_layout<vector<i32, allocator<i32>>, allocator<vector<i32, allocator<i32>>>>;

pub type VectorLayoutIsizeVector =
    __vector_layout<vector<isize, allocator<isize>>, allocator<vector<isize, allocator<isize>>>>;

#[cfg(feature = "redline")]
pub type VectorLayoutExpression = __vector_layout<
    vector<*mut Expression, allocator<*mut Expression>>,
    allocator<vector<*mut Expression, allocator<*mut Expression>>>,
>;

#[cfg(feature = "redline")]
pub type VectorLayoutStatementPtr = __vector_layout<
    *mut vector<*mut Statement, allocator<*mut Statement>>,
    allocator<*mut vector<*mut Statement, allocator<*mut Statement>>>,
>;

#[cfg(feature = "redline")]
pub type VectorLayoutStatement = __vector_layout<
    vector<*mut Statement, allocator<*mut Statement>>,
    allocator<vector<*mut Statement, allocator<*mut Statement>>>,
>;

pub type VectorLayoutStringVector =
    __vector_layout<vector<string, allocator<string>>, allocator<vector<string, allocator<string>>>>;

#[cfg(feature = "testing")]
pub type VectorLayoutEditType =
    __vector_layout<vector<EditType, allocator<EditType>>, allocator<vector<EditType, allocator<EditType>>>>;

pub type VectorLayoutU8Vector = __vector_layout<vector<u8, allocator<u8>>, allocator<vector<u8, allocator<u8>>>>;

pub type VectorLayoutUsizeVector =
    __vector_layout<vector<usize, allocator<usize>>, allocator<vector<usize, allocator<usize>>>>;

pub type VectorLayoutU16Vector = __vector_layout<vector<u16, allocator<u16>>, allocator<vector<u16, allocator<u16>>>>;

#[cfg(feature = "unittests")]
pub type VectorLayoutDriverActionSpec = __vector_layout<
    vector<DriverActionSpec, allocator<DriverActionSpec>>,
    allocator<vector<DriverActionSpec, allocator<DriverActionSpec>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutEdgeSpec =
    __vector_layout<vector<EdgeSpec, allocator<EdgeSpec>>, allocator<vector<EdgeSpec, allocator<EdgeSpec>>>>;

#[cfg(feature = "unittests")]
pub type VectorLayoutSourceModuleSpec = __vector_layout<
    vector<SourceModuleSpec, allocator<SourceModuleSpec>>,
    allocator<vector<SourceModuleSpec, allocator<SourceModuleSpec>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutStmtSpec =
    __vector_layout<vector<StmtSpec, allocator<StmtSpec>>, allocator<vector<StmtSpec, allocator<StmtSpec>>>>;

#[cfg(feature = "unittests")]
pub type VectorLayoutSyntheticModuleKind = __vector_layout<
    vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>,
    allocator<vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutPart = __vector_layout<vector<Part, allocator<Part>>, allocator<vector<Part, allocator<Part>>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutNodeVector =
    __vector_layout<vector<*mut Node, allocator<*mut Node>>, allocator<vector<*mut Node, allocator<*mut Node>>>>;

#[cfg(feature = "torque_base")]
pub type VectorLayoutDeclaration = __vector_layout<
    vector<*mut Declaration, allocator<*mut Declaration>>,
    allocator<vector<*mut Declaration, allocator<*mut Declaration>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutFuzzBinopOp = __vector_layout<
    vector<FuzzBinopOp, allocator<FuzzBinopOp>>,
    allocator<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutValueType =
    __vector_layout<vector<ValueType, allocator<ValueType>>, allocator<vector<ValueType, allocator<ValueType>>>>;

#[cfg(feature = "unittests")]
pub type VectorLayoutFieldType =
    __vector_layout<vector<FieldType, allocator<FieldType>>, allocator<vector<FieldType, allocator<FieldType>>>>;

#[cfg(feature = "unittests")]
pub type VectorLayoutModuleVector = __vector_layout<
    vector<type_canonicalization_fuzztest::Module, allocator<type_canonicalization_fuzztest::Module>>,
    allocator<vector<type_canonicalization_fuzztest::Module, allocator<type_canonicalization_fuzztest::Module>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutRecursionGroup = __vector_layout<
    vector<RecursionGroup, allocator<RecursionGroup>>,
    allocator<vector<RecursionGroup, allocator<RecursionGroup>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutSubType =
    __vector_layout<vector<SubType, allocator<SubType>>, allocator<vector<SubType, allocator<SubType>>>>;

#[cfg(feature = "unittests")]
pub type VectorLayoutValType =
    __vector_layout<vector<ValType, allocator<ValType>>, allocator<vector<ValType, allocator<ValType>>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutNativeModuleWeakPtr = __vector_layout<weak_ptr<NativeModule>, allocator<weak_ptr<NativeModule>>>;

#[cfg(feature = "unittests")]
pub type VectorLayoutI32Matcher = __vector_layout<Matcher<*const i32, i32>, allocator<Matcher<*const i32, i32>>>;

#[cfg(feature = "unittests")]
pub type VectorLayoutU8Matcher = __vector_layout<Matcher<*const u8, u8>, allocator<Matcher<*const u8, u8>>>;

#[cfg(feature = "unittests")]
pub type VectorLayoutU32Matcher = __vector_layout<Matcher<*const u32, u32>, allocator<Matcher<*const u32, u32>>>;

#[cfg(feature = "unittests")]
pub type VectorLayoutU16Matcher = __vector_layout<Matcher<*const u16, u16>, allocator<Matcher<*const u16, u16>>>;

#[cfg(feature = "unittests")]
pub type VectorLayoutTryAbortResult = __vector_layout<
    Matcher<*const TryAbortResult, TryAbortResult>,
    allocator<Matcher<*const TryAbortResult, TryAbortResult>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutBasicBlock = __vector_layout<
    Matcher<*const *mut BasicBlock, *mut BasicBlock>,
    allocator<Matcher<*const *mut BasicBlock, *mut BasicBlock>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutNodeMatcher = __vector_layout<Matcher<*mut Node>, allocator<Matcher<*mut Node>>>;

#[cfg(feature = "unittests")]
pub type VectorLayoutNodeMatcher_2 =
    __vector_layout<Matcher<*const *mut Node, *mut Node>, allocator<Matcher<*const *mut Node, *mut Node>>>;

#[cfg(feature = "unittests")]
pub type VectorLayoutInstantiationInfo = __vector_layout<
    InstantiationInfo<RandomNumberGeneratorTest, i32>,
    allocator<InstantiationInfo<RandomNumberGeneratorTest, i32>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutInstantiationInfo_2 = __vector_layout<
    InstantiationInfo<BytecodeVerifierForbiddenRuntimeFunctionTest, FunctionId>,
    allocator<InstantiationInfo<BytecodeVerifierForbiddenRuntimeFunctionTest, FunctionId>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutInstantiationInfo_3 = __vector_layout<
    InstantiationInfo<ExperimentalFlagImplicationTest, FlagAndName>,
    allocator<InstantiationInfo<ExperimentalFlagImplicationTest, FlagAndName>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutInstantiationInfo_4 = __vector_layout<
    InstantiationInfo<MicrotaskQueueTest, MicrotaskQueueTestConfig>,
    allocator<InstantiationInfo<MicrotaskQueueTest, MicrotaskQueueTestConfig>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutInstantiationInfo_5 = __vector_layout<
    InstantiationInfo<SlotConstraintTest, TupleParameterType>,
    allocator<InstantiationInfo<SlotConstraintTest, TupleParameterType>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutInstantiationInfo_6 = __vector_layout<
    InstantiationInfo<CommonSharedOperatorTest, SharedOperator>,
    allocator<InstantiationInfo<CommonSharedOperatorTest, SharedOperator>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutInstantiationInfo_7 = __vector_layout<
    InstantiationInfo<JSSharedOperatorTest, js_operator_unittest::SharedOperator>,
    allocator<InstantiationInfo<JSSharedOperatorTest, js_operator_unittest::SharedOperator>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutInstantiationInfo_8 = __vector_layout<
    InstantiationInfo<MachineLoadOperatorTest, TupleMachineRepresentationMachineType>,
    allocator<InstantiationInfo<MachineLoadOperatorTest, TupleMachineRepresentationMachineType>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutInstantiationInfo_9 = __vector_layout<
    InstantiationInfo<MachineStoreOperatorTest, TupleMachineRepresentationMachineRepresentation>,
    allocator<InstantiationInfo<MachineStoreOperatorTest, TupleMachineRepresentationMachineRepresentation>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutInstantiationInfo_10 = __vector_layout<
    InstantiationInfo<SimplifiedElementAccessOperatorTest, ElementAccess>,
    allocator<InstantiationInfo<SimplifiedElementAccessOperatorTest, ElementAccess>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutInstantiationInfo_11 = __vector_layout<
    InstantiationInfo<SimplifiedPureOperatorTest, PureOperator>,
    allocator<InstantiationInfo<SimplifiedPureOperatorTest, PureOperator>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutInstantiationInfo_12 = __vector_layout<
    InstantiationInfo<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>,
    allocator<InstantiationInfo<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutInstantiationInfo_13 = __vector_layout<
    InstantiationInfo<LoopUnrollingAnalyzerPartialUnrollTest, BoundedPartialLoop>,
    allocator<InstantiationInfo<LoopUnrollingAnalyzerPartialUnrollTest, BoundedPartialLoop>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutInstantiationInfo_14 = __vector_layout<
    InstantiationInfo<TurboshaftInstructionSelectorTestWithParam<MachineType>, MachineType>,
    allocator<InstantiationInfo<TurboshaftInstructionSelectorTestWithParam<MachineType>, MachineType>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutInstantiationInfo_15 = __vector_layout<
    InstantiationInfo<TurboshaftInstructionSelectorChangeUint32ToUint64Test, BinaryOperation>,
    allocator<InstantiationInfo<TurboshaftInstructionSelectorChangeUint32ToUint64Test, BinaryOperation>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutInstantiationInfo_16 = __vector_layout<
    InstantiationInfo<TurboshaftInstructionSelectorChangeInt32ToInt64Test, LoadWithToInt64Extension>,
    allocator<InstantiationInfo<TurboshaftInstructionSelectorChangeInt32ToInt64Test, LoadWithToInt64Extension>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutInstantiationInfo_17 = __vector_layout<
    InstantiationInfo<TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test, MachInst2>,
    allocator<InstantiationInfo<TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test, MachInst2>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutInstantiationInfo_18 = __vector_layout<
    InstantiationInfo<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess>,
    allocator<InstantiationInfo<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutInstantiationInfo_19 = __vector_layout<
    InstantiationInfo<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128>,
    allocator<InstantiationInfo<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutInstantiationInfo_20 = __vector_layout<
    InstantiationInfo<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle>,
    allocator<InstantiationInfo<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutInstantiationInfo_21 = __vector_layout<
    InstantiationInfo<TurboshaftInstructionSelectorBranchIfOverflowTest, OverflowBinopOp>,
    allocator<InstantiationInfo<TurboshaftInstructionSelectorBranchIfOverflowTest, OverflowBinopOp>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutInstantiationInfo_22 = __vector_layout<
    InstantiationInfo<TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest, ShuffleWithZeroInput>,
    allocator<InstantiationInfo<TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest, ShuffleWithZeroInput>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutInstantiationInfo_23 = __vector_layout<
    InstantiationInfo<TurboshaftInstructionSelectorSIMDSwizzleConstantTest, SwizzleConstants>,
    allocator<InstantiationInfo<TurboshaftInstructionSelectorSIMDSwizzleConstantTest, SwizzleConstants>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutInstantiationInfo_24 = __vector_layout<
    InstantiationInfo<BytecodeGeneratorTest, path>,
    allocator<InstantiationInfo<BytecodeGeneratorTest, path>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutInstantiationInfo_25 = __vector_layout<
    InstantiationInfo<SourcePositionTest, TupleI32TestCaseData>,
    allocator<InstantiationInfo<SourcePositionTest, TupleI32TestCaseData>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutInstantiationInfo_26 = __vector_layout<
    InstantiationInfo<FunctionBodyDecoderTestAtomicInvalidPacked, TupleValueTypeSharedFlagSharedFlagTag>,
    allocator<InstantiationInfo<FunctionBodyDecoderTestAtomicInvalidPacked, TupleValueTypeSharedFlagSharedFlagTag>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutInstantiationInfo_27 = __vector_layout<
    InstantiationInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>,
    allocator<InstantiationInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutInstantiationInfo_28 = __vector_layout<
    InstantiationInfo<FunctionBodyDecoderTestTable64, AddressType>,
    allocator<InstantiationInfo<FunctionBodyDecoderTestTable64, AddressType>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutInstantiationInfo_29 = __vector_layout<
    InstantiationInfo<ParameterizedMemoryProtectionTestWithSignalHandling, TupleBoolBool>,
    allocator<InstantiationInfo<ParameterizedMemoryProtectionTestWithSignalHandling, TupleBoolBool>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutInstantiationInfo_30 = __vector_layout<
    InstantiationInfo<TrapHandlerTest, TrapHandlerStyle>,
    allocator<InstantiationInfo<TrapHandlerTest, TrapHandlerStyle>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutInstantiationInfo_31 = __vector_layout<
    InstantiationInfo<WasmUseCounterTest, CompileType>,
    allocator<InstantiationInfo<WasmUseCounterTest, CompileType>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutArrayBuffer = __vector_layout<Global<ArrayBuffer>, allocator<Global<ArrayBuffer>>>;

#[cfg(feature = "testing")]
pub type VectorLayoutContextGlobal = __vector_layout<Global<Context>, allocator<Global<Context>>>;

#[cfg(feature = "unittests")]
pub type VectorLayoutFunction = __vector_layout<Global<Function>, allocator<Global<Function>>>;

#[cfg(feature = "unittests")]
pub type VectorLayoutModuleGlobal = __vector_layout<Global<Module>, allocator<Global<Module>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutObjectGlobal = __vector_layout<Global<v8_object::Object>, allocator<Global<v8_object::Object>>>;

#[cfg(feature = "shell")]
pub type VectorLayoutSharedArrayBuffer =
    __vector_layout<Global<SharedArrayBuffer>, allocator<Global<SharedArrayBuffer>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutStringGlobal = __vector_layout<Global<String>, allocator<Global<String>>>;

#[cfg(feature = "shell")]
pub type VectorLayoutWasmModuleObjectGlobal =
    __vector_layout<Global<WasmModuleObject>, allocator<Global<WasmModuleObject>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutScriptGlobal = __vector_layout<Global<Script>, allocator<Global<Script>>>;

#[cfg(feature = "unittests")]
pub type VectorLayoutStringLocal = __vector_layout<Local<String>, allocator<Local<String>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutValueLocal = __vector_layout<Local<v8_value::Value>, allocator<Local<v8_value::Value>>>;

#[cfg(feature = "unittests")]
pub type VectorLayoutObjectTracedReference =
    __vector_layout<TracedReference<v8_object::Object>, allocator<TracedReference<v8_object::Object>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutOpIndex = __vector_layout<SmallVector<OpIndex, 2>, allocator<SmallVector<OpIndex, 2>>>;

pub type VectorLayoutI8UniqueArray = __vector_layout<UniqueArray<i8>, allocator<UniqueArray<i8>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutI8Vector = __vector_layout<ConstVector<i8>, allocator<ConstVector<i8>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutChunkedStreamChunk = __vector_layout<ChunkedStreamChunk<u8>, allocator<ChunkedStreamChunk<u8>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutChunkedStreamChunk_2 =
    __vector_layout<ChunkedStreamChunk<u16>, allocator<ChunkedStreamChunk<u16>>>;

#[cfg(feature = "tests")]
pub type VectorLayoutCollectorChunk = __vector_layout<CollectorChunk<i8>, allocator<CollectorChunk<i8>>>;

#[cfg(feature = "unittests")]
pub type VectorLayoutCollectorChunk_2 = __vector_layout<CollectorChunk<i32>, allocator<CollectorChunk<i32>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutUnresolvedForwardRef =
    __vector_layout<UnresolvedForwardRef<Isolate>, allocator<UnresolvedForwardRef<Isolate>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutUnresolvedForwardRef_2 =
    __vector_layout<UnresolvedForwardRef<LocalIsolate>, allocator<UnresolvedForwardRef<LocalIsolate>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutAccessorInfo =
    __vector_layout<DirectHandleUnchecked<AccessorInfo>, allocator<DirectHandleUnchecked<AccessorInfo>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutAccessorPairDirectHandleUnchecked =
    __vector_layout<DirectHandleUnchecked<AccessorPair>, allocator<DirectHandleUnchecked<AccessorPair>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutBigInt = __vector_layout<DirectHandleUnchecked<BigInt>, allocator<DirectHandleUnchecked<BigInt>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutExposedTrustedObject = __vector_layout<
    DirectHandleUnchecked<ExposedTrustedObject>,
    allocator<DirectHandleUnchecked<ExposedTrustedObject>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutFeedbackCell =
    __vector_layout<DirectHandleUnchecked<FeedbackCell>, allocator<DirectHandleUnchecked<FeedbackCell>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutFeedbackVector =
    __vector_layout<DirectHandleUnchecked<FeedbackVector>, allocator<DirectHandleUnchecked<FeedbackVector>>>;

#[cfg(feature = "cctest")]
pub type VectorLayoutFixedArrayDirectHandleUnchecked =
    __vector_layout<DirectHandleUnchecked<FixedArray>, allocator<DirectHandleUnchecked<FixedArray>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutFunctionTemplateInfo = __vector_layout<
    DirectHandleUnchecked<FunctionTemplateInfo>,
    allocator<DirectHandleUnchecked<FunctionTemplateInfo>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutHeapNumberDirectHandleUnchecked =
    __vector_layout<DirectHandleUnchecked<HeapNumber>, allocator<DirectHandleUnchecked<HeapNumber>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutHeapObjectDirectHandleUnchecked =
    __vector_layout<DirectHandleUnchecked<HeapObject>, allocator<DirectHandleUnchecked<HeapObject>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutInstructionStream =
    __vector_layout<DirectHandleUnchecked<InstructionStream>, allocator<DirectHandleUnchecked<InstructionStream>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutInterceptorInfo =
    __vector_layout<DirectHandleUnchecked<InterceptorInfo>, allocator<DirectHandleUnchecked<InterceptorInfo>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutInternalizedString =
    __vector_layout<DirectHandleUnchecked<InternalizedString>, allocator<DirectHandleUnchecked<InternalizedString>>>;

#[cfg(feature = "testing")]
pub type VectorLayoutJSFunctionDirectHandleUnchecked =
    __vector_layout<DirectHandleUnchecked<JSFunction>, allocator<DirectHandleUnchecked<JSFunction>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutJSMessageObject =
    __vector_layout<DirectHandleUnchecked<JSMessageObject>, allocator<DirectHandleUnchecked<JSMessageObject>>>;

#[cfg(feature = "unittests")]
pub type VectorLayoutJSObjectDirectHandleUnchecked =
    __vector_layout<DirectHandleUnchecked<JSObject>, allocator<DirectHandleUnchecked<JSObject>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutJSPromise =
    __vector_layout<DirectHandleUnchecked<JSPromise>, allocator<DirectHandleUnchecked<JSPromise>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutJSReceiver =
    __vector_layout<DirectHandleUnchecked<JSReceiver>, allocator<DirectHandleUnchecked<JSReceiver>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutMapDirectHandleUnchecked =
    __vector_layout<DirectHandleUnchecked<Map>, allocator<DirectHandleUnchecked<Map>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutObjectDirectHandleUnchecked =
    __vector_layout<DirectHandleUnchecked<Object>, allocator<DirectHandleUnchecked<Object>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutScriptDirectHandleUnchecked =
    __vector_layout<DirectHandleUnchecked<script::Script>, allocator<DirectHandleUnchecked<script::Script>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutSourceTextModule =
    __vector_layout<DirectHandleUnchecked<SourceTextModule>, allocator<DirectHandleUnchecked<SourceTextModule>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutStringDirectHandleUnchecked = __vector_layout<
    DirectHandleUnchecked<crate::src::objects::string::String>,
    allocator<DirectHandleUnchecked<crate::src::objects::string::String>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutWasmModuleObjectDirectHandleUnchecked = __vector_layout<
    DirectHandleUnchecked<wasm_objects::WasmModuleObject>,
    allocator<DirectHandleUnchecked<wasm_objects::WasmModuleObject>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutWasmTagObject =
    __vector_layout<DirectHandleUnchecked<WasmTagObject>, allocator<DirectHandleUnchecked<WasmTagObject>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutBytecodeArray = __vector_layout<Handle<BytecodeArray>, allocator<Handle<BytecodeArray>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutCode = __vector_layout<Handle<Code>, allocator<Handle<Code>>>;

#[cfg(feature = "unittests")]
pub type VectorLayoutFixedArrayHandle = __vector_layout<Handle<FixedArray>, allocator<Handle<FixedArray>>>;

#[cfg(feature = "unittests")]
pub type VectorLayoutHeapNumberHandle = __vector_layout<Handle<HeapNumber>, allocator<Handle<HeapNumber>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutHeapObjectHandle = __vector_layout<Handle<HeapObject>, allocator<Handle<HeapObject>>>;

#[cfg(feature = "unittests")]
pub type VectorLayoutJSArray = __vector_layout<Handle<JSArray>, allocator<Handle<JSArray>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutJSFunctionHandle = __vector_layout<Handle<JSFunction>, allocator<Handle<JSFunction>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutJSObjectHandle = __vector_layout<Handle<JSObject>, allocator<Handle<JSObject>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutJSTypedArray = __vector_layout<Handle<JSTypedArray>, allocator<Handle<JSTypedArray>>>;

#[cfg(feature = "unittests")]
pub type VectorLayoutMapHandle = __vector_layout<Handle<Map>, allocator<Handle<Map>>>;

#[cfg(feature = "tests")]
pub type VectorLayoutNameHandle = __vector_layout<Handle<Name>, allocator<Handle<Name>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutNativeContext = __vector_layout<Handle<NativeContext>, allocator<Handle<NativeContext>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutObjectHandle = __vector_layout<Handle<Object>, allocator<Handle<Object>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutPrototypeInfo = __vector_layout<Handle<PrototypeInfo>, allocator<Handle<PrototypeInfo>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutScopeInfo = __vector_layout<Handle<ScopeInfo>, allocator<Handle<ScopeInfo>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutScriptHandle = __vector_layout<Handle<script::Script>, allocator<Handle<script::Script>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutSharedFunctionInfoHandle =
    __vector_layout<Handle<SharedFunctionInfo>, allocator<Handle<SharedFunctionInfo>>>;

#[cfg(feature = "unittests")]
pub type VectorLayoutStringHandle = __vector_layout<
    Handle<crate::src::objects::string::String>,
    allocator<Handle<crate::src::objects::string::String>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutJSObjectUnion =
    __vector_layout<Handle<UnionCppGCManagedBase>, allocator<Handle<UnionCppGCManagedBase>>>;

#[cfg(feature = "unittests")]
pub type VectorLayoutWasmExportedFunction =
    __vector_layout<Handle<WasmExportedFunction>, allocator<Handle<WasmExportedFunction>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutJsonContinuation = __vector_layout<JsonContinuation<u8>, allocator<JsonContinuation<u8>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutJsonContinuation_2 = __vector_layout<JsonContinuation<u16>, allocator<JsonContinuation<u16>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutArray = __vector_layout<LocalUnchecked<Array>, allocator<LocalUnchecked<Array>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutContextLocalUnchecked =
    __vector_layout<LocalUnchecked<Context>, allocator<LocalUnchecked<Context>>>;

#[cfg(feature = "unittests")]
pub type VectorLayoutFixedArrayLocalUnchecked =
    __vector_layout<LocalUnchecked<v8_data::FixedArray>, allocator<LocalUnchecked<v8_data::FixedArray>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutMessage = __vector_layout<LocalUnchecked<Message>, allocator<LocalUnchecked<Message>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutModuleLocalUnchecked = __vector_layout<LocalUnchecked<Module>, allocator<LocalUnchecked<Module>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutNameLocalUnchecked =
    __vector_layout<LocalUnchecked<v8_primitive::Name>, allocator<LocalUnchecked<v8_primitive::Name>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutObjectLocalUnchecked =
    __vector_layout<LocalUnchecked<v8_object::Object>, allocator<LocalUnchecked<v8_object::Object>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutValueLocalUnchecked =
    __vector_layout<LocalUnchecked<v8_value::Value>, allocator<LocalUnchecked<v8_value::Value>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutDeclarationParsingResultDeclaration = __vector_layout<
    DeclarationParsingResultDeclaration<Parser, *mut ast::Expression>,
    allocator<DeclarationParsingResultDeclaration<Parser, *mut ast::Expression>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutDeclarationParsingResultDeclaration_2 = __vector_layout<
    DeclarationParsingResultDeclaration<PreParser>,
    allocator<DeclarationParsingResultDeclaration<PreParser>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutSegmentedTableSegment = __vector_layout<
    SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>,
    allocator<SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutSegmentedTableSegment_2 = __vector_layout<
    SegmentedTableSegment<ExternalPointerTableEntry, 536870912>,
    allocator<SegmentedTableSegment<ExternalPointerTableEntry, 536870912>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutSegmentedTableSegment_3 = __vector_layout<
    SegmentedTableSegment<JSDispatchEntry, 536870912>,
    allocator<SegmentedTableSegment<JSDispatchEntry, 536870912>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutSegmentedTableSegment_4 = __vector_layout<
    SegmentedTableSegment<TrustedPointerTableEntry, 67108864>,
    allocator<SegmentedTableSegment<TrustedPointerTableEntry, 67108864>>,
>;

#[cfg(feature = "v8")]
pub type VectorLayoutContextTagged = __vector_layout<Tagged<contexts::Context>, allocator<Tagged<contexts::Context>>>;

#[cfg(feature = "unittests")]
pub type VectorLayoutFixedArrayTagged = __vector_layout<Tagged<FixedArray>, allocator<Tagged<FixedArray>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutSharedFunctionInfoTagged =
    __vector_layout<Tagged<SharedFunctionInfo>, allocator<Tagged<SharedFunctionInfo>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutWeakArrayList = __vector_layout<Tagged<WeakArrayList>, allocator<Tagged<WeakArrayList>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutTaggedImpl = __vector_layout<
    TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>,
    allocator<TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLayoutI32PersistentMap = __vector_layout<PersistentMapI32<i32>, allocator<PersistentMapI32<i32>>>;

#[cfg(feature = "unittests")]
pub type VectorLayoutStackEntry =
    __vector_layout<IteratorStackEntry<i32, i32>, allocator<IteratorStackEntry<i32, i32>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutStackEntry_2 =
    __vector_layout<IteratorStackEntry<*mut ValueNode, Range>, allocator<IteratorStackEntry<*mut ValueNode, Range>>>;

#[cfg(feature = "v8")]
pub type VectorLayoutSubgraphBaseVariable = __vector_layout<
    *mut SubgraphBaseVariable<MaglevSubGraphBuilder, MaglevGraphBuilder>,
    allocator<*mut SubgraphBaseVariable<MaglevSubGraphBuilder, MaglevGraphBuilder>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorLayoutLocalLabel = __vector_layout<*mut Binding<LocalLabel>, allocator<*mut Binding<LocalLabel>>>;

impl<_Tp: Copy> __vector_layout<_Tp, allocator<_Tp>> {
    /// Cannot be defaulted, since `_LIBCPP_COMPRESSED_PAIR` isn't an aggregate before C++14.
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin: ptr::null_mut(), __size: 0, __capacity: 0, _of: PhantomData } }

    #[inline]
    pub unsafe fn with_allocator(__a: allocator<_Tp>) -> Self {
        Self { __begin: ptr::null_mut(), __size: 0, __capacity: 0, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn __begin_ptr(this: *const Self) -> *const _Tp { (*this).__begin }

    /// Returns a built-in pointer to the beginning of the buffer.
    #[inline]
    pub unsafe fn __data_mut(this: *mut Self) -> *mut _Tp { (*this).__begin }

    #[inline]
    pub unsafe fn __data(this: *const Self) -> *const _Tp { (*this).__begin }

    /// Tells how many elements are there now that weren't, or with a negative number how many are gone.
    #[inline]
    pub unsafe fn __change_size(this: *mut Self, __more: isize) {
        (*this).__size = (*this).__size.wrapping_add(__more as usize);
    }

    #[inline]
    pub unsafe fn new_move(__other: *mut Self) -> Self {
        Self {
            __begin: __exchange_ptr(&raw mut (*__other).__begin, &mut ptr::null_mut::<rt::c_void>()),
            __size: __exchange_usize(&raw mut (*__other).__size, 0),
            __capacity: __exchange_usize(&raw mut (*__other).__capacity, 0),
            _of: PhantomData,
        }
    }

    /// Returns how many elements can be added before a reallocation occurs.
    #[inline]
    pub unsafe fn __remaining_capacity(this: *const Self) -> usize { (*this).__capacity.wrapping_sub((*this).__size) }

    #[inline]
    pub unsafe fn __reset_without_allocator(this: *mut Self) {
        (*this).__begin = ptr::null_mut();
        (*this).__size = 0;
        (*this).__capacity = 0;
    }

    #[inline]
    pub unsafe fn __swap(this: *mut Self, __other: *mut Self) {
        swap_mut(&raw mut (*this).__begin, &raw mut (*__other).__begin);
        swap_mut(&raw mut (*this).__size, &raw mut (*__other).__size);
        swap_mut(&raw mut (*this).__capacity, &raw mut (*__other).__capacity);
    }

    #[inline]
    pub unsafe fn __move_assign_without_allocator(this: *mut Self, __other: *mut Self) {
        (*this).__begin = (*__other).__begin;
        (*this).__size = (*__other).__size;
        (*this).__capacity = (*__other).__capacity;
        Self::__reset_without_allocator(__other);
    }

    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer<_Tp>) {
        __split_buffer_size_layout::__relocate(
            __buffer as *mut __split_buffer_size_layout<__split_buffer<_Tp>, _Tp>,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn __relocate_split_buffer_2(this: *mut Self, __buffer: *mut __split_buffer<_Tp>)
    where
        _Tp: Dtor<(), (), (), 0, 0, 0> + Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__relocate_ptr_2(
            __buffer as *mut __split_buffer_size_layout<__split_buffer<_Tp>, _Tp>,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn __relocate_split_buffer(this: *mut Self, __buffer: *mut __split_buffer<_Tp>)
    where
        _Tp: Dtor<(), (), (), 0, 0, 0> + NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__relocate_ptr(
            __buffer as *mut __split_buffer_size_layout<__split_buffer<_Tp>, _Tp>,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn __relocate_split_buffer_4(this: *mut Self, __buffer: *mut __split_buffer<_Tp>)
    where
        _Tp: Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()> + Dtor<(), (), (), 0, 0, 0>,
    {
        __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__relocate_ptr_5(
            __buffer as *mut __split_buffer_size_layout<__split_buffer<_Tp>, _Tp>,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }

    #[inline]
    pub unsafe fn __relocate_split_buffer_7(this: *mut Self, __buffer: *mut __split_buffer<_Tp>)
    where
        _Tp: Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__relocate_ptr_8(
            __buffer as *mut __split_buffer_size_layout<__split_buffer<_Tp>, _Tp>,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn __relocate_split_buffer_3(this: *mut Self, __buffer: *mut __split_buffer<_Tp>)
    where
        _Tp: Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()> + Dtor<(), (), (), 0, 0, 0>,
    {
        __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__relocate_ptr_4(
            __buffer as *mut __split_buffer_size_layout<__split_buffer<_Tp>, _Tp>,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }

    #[inline]
    pub unsafe fn __relocate_split_buffer_5(this: *mut Self, __buffer: *mut __split_buffer<_Tp>) {
        __split_buffer_size_layout::__relocate_ptr_7(
            __buffer as *mut __split_buffer_size_layout<__split_buffer<_Tp>, _Tp>,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn __relocate_split_buffer_9<const N: usize>(this: *mut Self, __buffer: *mut __split_buffer<_Tp>)
    where
        _Tp: Ctor<*mut _Tp, N, (), (), (), (), (), (), (), (), (), ()> + Dtor<(), (), (), 0, 0, 0>,
    {
        __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__relocate_ptr_9::<N>(
            __buffer as *mut __split_buffer_size_layout<__split_buffer<_Tp>, _Tp>,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __relocate_split_buffer_8(this: *mut Self, __buffer: *mut __split_buffer<_Tp>)
    where
        __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<_Tp>, *mut _Tp>>: rt::Destroy,
        _Tp: Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()> + Dtor<(), (), (), 0, 0, 0>,
    {
        __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__relocate_ptr_6(
            __buffer as *mut __split_buffer_size_layout<__split_buffer<_Tp>, _Tp>,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __relocate_split_buffer_6(this: *mut Self, __buffer: *mut __split_buffer<_Tp>)
    where
        __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<_Tp>, *mut _Tp>>: rt::Destroy,
        _Tp: NewWithZone<*mut _Tp, (), false, (), (), false> + Dtor<(), (), (), 0, 0, 0>,
    {
        __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__relocate_ptr_3(
            __buffer as *mut __split_buffer_size_layout<__split_buffer<_Tp>, _Tp>,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn __relocate_with_pivot_split_buffer_ref_3(
        this: *mut Self,
        __buffer: *mut __split_buffer<_Tp>,
        __pivot: *mut _Tp,
    ) -> *mut _Tp
    where
        _Tp: Dtor<(), (), (), 0, 0, 0> + Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        let result = __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__relocate_with_pivot_ptr_2(
            __buffer as *mut __split_buffer_size_layout<__split_buffer<_Tp>, _Tp>,
            __pivot,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
        result
    }

    #[inline]
    pub unsafe fn __relocate_with_pivot(
        this: *mut Self,
        __buffer: *mut __split_buffer<_Tp>,
        __pivot: *mut _Tp,
    ) -> *mut _Tp {
        let result = __split_buffer_size_layout::__relocate_with_pivot(
            __buffer as *mut __split_buffer_size_layout<__split_buffer<_Tp>, _Tp>,
            __pivot,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
        result
    }

    #[inline]
    pub unsafe fn __relocate_with_pivot_split_buffer_ref(
        this: *mut Self,
        __buffer: *mut __split_buffer<_Tp>,
        __pivot: *mut _Tp,
    ) -> *mut _Tp {
        let result: *mut _Tp = __split_buffer_size_layout::__relocate_with_pivot(
            __buffer as *mut __split_buffer_size_layout<__split_buffer<_Tp>, _Tp>,
            __pivot,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
        result
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn __relocate_with_pivot_split_buffer_ref_2(
        this: *mut Self,
        __buffer: *mut __split_buffer<_Tp>,
        __pivot: *mut _Tp,
    ) -> *mut _Tp
    where
        _Tp: Dtor<(), (), (), 0, 0, 0> + NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        let result = __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__relocate_with_pivot_ptr(
            __buffer as *mut __split_buffer_size_layout<__split_buffer<_Tp>, _Tp>,
            __pivot,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
        result
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __relocate_with_pivot_split_buffer_ref_4(
        this: *mut Self,
        __buffer: *mut __split_buffer<_Tp>,
        __pivot: *mut _Tp,
    ) -> *mut _Tp
    where
        __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<_Tp>, *mut _Tp>>: rt::Destroy,
        _Tp: NewWithZone<*mut _Tp, (), false, (), (), false> + Dtor<(), (), (), 0, 0, 0>,
    {
        let result: *mut _Tp = __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__relocate_with_pivot_ptr_3(
            __buffer as *mut __split_buffer_size_layout<__split_buffer<_Tp>, _Tp>,
            __pivot,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
        result
    }

    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size == 0 }

    #[inline]
    pub unsafe fn __end_ptr(this: *const Self) -> *const _Tp { (*this).__begin.add((*this).__size) }
}

impl<_Tp: Copy, _Allocator: Copy> __vector_layout<_Tp, _Allocator> {
    #[inline]
    pub unsafe fn with_value(__a: _Allocator) -> Self {
        Self { __begin: ptr::null_mut(), __size: 0, __capacity: 0, _of: PhantomData }
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Returns a reference to the stored allocator.
    #[inline]
    pub unsafe fn __alloc_mut(this: *mut Self) -> *mut _Allocator { &raw mut (*this).__begin as *mut _Allocator }

    #[inline]
    pub unsafe fn __alloc(this: *const Self) -> *const _Allocator { &raw const (*this).__begin as *const _Allocator }

    #[cfg(not(feature = "libv8.so"))]
    /// Returns a pointer to the beginning of the buffer.
    ///
    /// `__begin_ptr()` is not called `data()` because `vector::data()` returns `T*`, but `__begin_`
    /// is allowed to be a fancy pointer.
    #[inline]
    pub unsafe fn __begin_ptr_mut(this: *mut Self) -> *mut _Tp { (*this).__begin }

    #[cfg(not(feature = "libv8.so"))]
    /// Sets the member pointing to the first element in the vector to `__new_begin`, the member used
    /// to obtain the vector's bound to the equivalent of `__new_size`, and the member that represents
    /// the vector's capacity to the equivalent to `__new_capacity`.
    #[inline]
    pub unsafe fn __set_layout(this: *mut Self, __new_begin: *mut _Tp, __new_size: usize, __new_capacity: usize) {
        (*this).__begin = __new_begin;
        (*this).__size = __new_size;
        (*this).__capacity = __new_capacity;
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Sets the member used to obtain the vector's bound to the equivalent of `__ptr`.
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut _Tp) {
        (*this).__size = rt::ptr_diff(__ptr, (*this).__begin) as usize;
    }

    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size }

    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity }

    #[inline]
    pub unsafe fn __end_ptr_mut(this: *mut Self) -> *mut _Tp { (*this).__begin.add((*this).__size) }
}

impl<_Tp: Copy, _Allocator: Copy> __vector_layout_2<_Tp, _Allocator> {
    #[inline]
    pub unsafe fn new(__a: _Allocator) -> Self {
        Self { __begin: ptr::null_mut(), __size: 0, __capacity: 0, __alloc: __a }
    }

    #[inline]
    pub unsafe fn __alloc_mut(this: *mut Self) -> *mut _Allocator { &raw mut (*this).__alloc }

    #[inline]
    pub unsafe fn __alloc(this: *const Self) -> *const _Allocator { &raw const (*this).__alloc }

    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut _Tp { (*this).__begin }

    #[inline]
    pub unsafe fn __change_size(this: *mut Self, __more: isize) {
        (*this).__size = (*this).__size.wrapping_add(__more as usize);
    }

    #[inline]
    pub unsafe fn __set_layout(this: *mut Self, __new_begin: *mut _Tp, __new_size: usize, __new_capacity: usize) {
        (*this).__begin = __new_begin;
        (*this).__size = __new_size;
        (*this).__capacity = __new_capacity;
    }

    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut _Tp) {
        (*this).__size = rt::ptr_diff(__ptr, (*this).__begin) as usize;
    }

    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_2<_Tp, _Allocator>) {
        __split_buffer_size_layout_2::__relocate(
            __buffer as *mut __split_buffer_size_layout_2<_Tp, _Allocator>,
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
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut _Tp { (*this).__begin.add((*this).__size) }
}

impl<T: Copy> __vector_layout<list<T, allocator<T>>, allocator<list<T, allocator<T>>>> {
    #[inline]
    pub unsafe fn __relocate_list_2(this: *mut Self, __buffer: *mut __split_buffer<list<T, allocator<T>>>)
    where
        __list_imp<T, allocator<T>>: DeleteNode<T>,
    {
        __split_buffer_size_layout::<__split_buffer<list<T, allocator<T>>>, list<T, allocator<T>>>::__relocate_list_2(
            __buffer as *mut __split_buffer_size_layout<__split_buffer<list<T, allocator<T>>>, list<T, allocator<T>>>,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }

    #[inline]
    pub unsafe fn __relocate_list(this: *mut Self, __buffer: *mut __split_buffer<list<T, allocator<T>>>) {
        __split_buffer_size_layout::__relocate_list(
            __buffer as *mut __split_buffer_size_layout<__split_buffer<list<T, allocator<T>>>, list<T, allocator<T>>>,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }
}

impl<T: Copy, U: Copy> __vector_layout<pair<T, U>, allocator<pair<T, U>>> {
    #[inline]
    pub unsafe fn __relocate_pair(this: *mut Self, __buffer: *mut __split_buffer<pair<T, U>>)
    where
        T: NewWithZone<*mut T, (), false, (), (), false> + Dtor<(), (), (), 0, 0, 0>,
        U: NewWithZone<*mut U, (), false, (), (), false> + Dtor<(), (), (), 0, 0, 0>,
    {
        __split_buffer_size_layout::<__split_buffer<pair<T, U>>, pair<T, U>>::__relocate_pair(
            __buffer as *mut __split_buffer_size_layout<__split_buffer<pair<T, U>>, pair<T, U>>,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }
}

impl __vector_layout<usize, allocator<usize>> {
    #[inline]
    pub unsafe fn __relocate_usize(this: *mut Self, __buffer: *mut SplitBufferUsize) {
        __split_buffer_size_layout::__relocate(
            __buffer as *mut __split_buffer_size_layout<SplitBufferUsize, usize>,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }
}

impl<_Tp: Copy> RelocateWithPivotU16<__split_buffer<_Tp>, _Tp> for __vector_layout<_Tp, allocator<_Tp>> {
    #[inline(always)]
    unsafe fn __relocate_with_pivot(
        this: *mut Self,
        __buffer: *mut __split_buffer<_Tp>,
        __pivot: *mut _Tp,
    ) -> *mut _Tp {
        __vector_layout::<_Tp, allocator<_Tp>>::__relocate_with_pivot(this, __buffer, __pivot)
    }
}

impl<T: Copy> RelocateWithPivot<*const T> for __vector_layout<*const T, allocator<*const T>> {
    #[inline(always)]
    unsafe fn __relocate_with_pivot(
        this: *mut Self,
        __buffer: *mut __split_buffer<*const T>,
        __pivot: *mut *const T,
    ) -> *mut *const T {
        __vector_layout::<*const T, allocator<*const T>>::__relocate_with_pivot_split_buffer_ref(
            this, __buffer, __pivot,
        )
    }
}

rt::forward!(__vector_layout<string, allocator<string>> as RelocateWithPivot<string>: __relocate_with_pivot(this: *mut Self, __buffer: *mut __split_buffer<string>, __pivot: *mut string) -> *mut string = Self::__relocate_with_pivot_split_buffer_ref);

impl<T: Copy> RelocateWithPivot<*mut T> for __vector_layout<*mut T, allocator<*mut T>> {
    #[inline(always)]
    unsafe fn __relocate_with_pivot(
        this: *mut Self,
        __buffer: *mut __split_buffer<*mut T>,
        __pivot: *mut *mut T,
    ) -> *mut *mut T {
        __vector_layout::<*mut T, allocator<*mut T>>::__relocate_with_pivot_split_buffer_ref(this, __buffer, __pivot)
    }
}

#[cfg(feature = "redline")]
rt::forward!(__vector_layout<usize, allocator<usize>> as RelocateWithPivotU16<SplitBufferUsize, usize>: __relocate_with_pivot(this: *mut Self, __buffer: *mut SplitBufferUsize, __pivot: *mut usize) -> *mut usize = Self::__relocate_with_pivot_usize);
#[cfg(feature = "torque_base")]
rt::forward!(__vector_layout<Field, allocator<Field>> as RelocateWithPivot<Field>: __relocate_with_pivot(this: *mut Self, __buffer: *mut __split_buffer<Field>, __pivot: *mut Field) -> *mut Field = Self::__relocate_with_pivot_split_buffer_ref_4);
#[cfg(feature = "torque_base")]
rt::forward!(__vector_layout<TypeChecker, allocator<TypeChecker>> as RelocateWithPivot<TypeChecker>: __relocate_with_pivot(this: *mut Self, __buffer: *mut __split_buffer<TypeChecker>, __pivot: *mut TypeChecker) -> *mut TypeChecker = Self::__relocate_with_pivot_split_buffer_ref_4);
#[cfg(feature = "torque_base")]
rt::forward!(__vector_layout<Instruction, allocator<Instruction>> as RelocateWithPivot<Instruction>: __relocate_with_pivot(this: *mut Self, __buffer: *mut __split_buffer<Instruction>, __pivot: *mut Instruction) -> *mut Instruction = Self::__relocate_with_pivot_instruction);

#[inline]
pub unsafe fn swap<_Tp: Copy>(__x: *mut vector<_Tp, allocator<_Tp>>, __y: *mut vector<_Tp, allocator<_Tp>>) {
    vector::swap(__x, __y);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector<_Tp, _Allocator> {
    pub __layout: __vector_layout<_Tp, _Allocator>,
    pub _of: PhantomData<_Allocator>,
}

#[cfg(feature = "v8")]
pub type VectorRehashEntry = vector<RehashEntry<LocalIsolate>, allocator<RehashEntry<LocalIsolate>>>;

#[cfg(feature = "v8")]
pub type VectorRehashEntry_2 = vector<RehashEntry<Isolate>, allocator<RehashEntry<Isolate>>>;

#[cfg(feature = "torque_base")]
pub type TypeVector = vector<*const Type, allocator<*const Type>>;

#[cfg(feature = "v8")]
pub type SpaceStates = vector<SweepingState, allocator<SweepingState>>;

#[cfg(feature = "unittests")]
pub type VectorGCedBasicCrossThreadPersistentStrongCrossThreadPersistentPolicy = vector<
    BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>,
    allocator<BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>>,
>;

#[cfg(feature = "unittests")]
pub type VectorGCedBasicCrossThreadPersistentWeakCrossThreadPersistentPolicy = vector<
    BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>,
    allocator<BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>>,
>;

#[cfg(feature = "unittests")]
pub type VectorGCedBasicMember = vector<
    BasicMember<member_unittest::GCed, UntracedMemberTag, NoWriteBarrierPolicy>,
    allocator<BasicMember<member_unittest::GCed, UntracedMemberTag, NoWriteBarrierPolicy>>,
>;

#[cfg(feature = "unittests")]
pub type VectorGCedBasicPersistentGCedStrongPersistentPolicy =
    vector<BasicPersistent<GCed, StrongPersistentPolicy>, allocator<BasicPersistent<GCed, StrongPersistentPolicy>>>;

#[cfg(feature = "unittests")]
pub type VectorGCedBasicPersistentGCedWeakPersistentPolicy =
    vector<BasicPersistent<GCed, WeakPersistentPolicy>, allocator<BasicPersistent<GCed, WeakPersistentPolicy>>>;

#[cfg(feature = "unittests")]
pub type VectorGCedBasicPersistent131072 = vector<
    BasicPersistent<heap_page_unittest::GCed<131072>, StrongPersistentPolicy>,
    allocator<BasicPersistent<heap_page_unittest::GCed<131072>, StrongPersistentPolicy>>,
>;

#[cfg(feature = "unittests")]
pub type VectorGCedBasicPersistent240 = vector<
    BasicPersistent<sweeper_unittest::GCed<240>, StrongPersistentPolicy>,
    allocator<BasicPersistent<sweeper_unittest::GCed<240>, StrongPersistentPolicy>>,
>;

#[cfg(feature = "unittests")]
pub type VectorGCedBasicPersistent8 = vector<
    BasicPersistent<heap_page_unittest::GCed<8>, StrongPersistentPolicy>,
    allocator<BasicPersistent<heap_page_unittest::GCed<8>, StrongPersistentPolicy>>,
>;

#[cfg(feature = "unittests")]
pub type VectorEphemeronKey = vector<
    BasicPersistent<EphemeronKey, StrongPersistentPolicy>,
    allocator<BasicPersistent<EphemeronKey, StrongPersistentPolicy>>,
>;

#[cfg(feature = "v8")]
pub type VectorMicrotaskQueue = vector<
    BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>,
    allocator<BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>>,
>;

#[cfg(feature = "unittests")]
pub type VectorStringDictionaryEntry = vector<DictionaryEntry<string>, allocator<DictionaryEntry<string>>>;

#[cfg(feature = "unittests")]
pub type VectorI32DictionaryEntry = vector<DictionaryEntry<vector<i32, allocator<i32>>>, AllocatorI32DictionaryEntry>;

#[cfg(feature = "unittests")]
pub type VectorU8DictionaryEntry = vector<DictionaryEntry<vector<u8, allocator<u8>>>, AllocatorU8DictionaryEntry>;

#[cfg(feature = "unittests")]
pub type VectorU16DictionaryEntry = vector<DictionaryEntry<vector<u16, allocator<u16>>>, AllocatorU16DictionaryEntry>;

#[cfg(feature = "v8")]
pub type VectorWorklistLocal =
    vector<WorklistLocal<TaggedHeapObject, 64>, allocator<WorklistLocal<TaggedHeapObject, 64>>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_2<_Tp, _Allocator> {
    pub __layout: __vector_layout_2<_Tp, _Allocator>,
}

#[cfg(feature = "shell")]
pub type VectorQuarantineSlot = vector<
    QuarantineSlot<{ quarantine_target::MIRACLE_OBJECTS }>,
    InternalAllocator<QuarantineSlot<{ quarantine_target::MIRACLE_OBJECTS }>>,
>;

#[cfg(feature = "shell")]
pub type VectorQuarantineSlot_2 = vector<
    QuarantineSlot<{ quarantine_target::SANITIZED_OBJECTS }>,
    InternalAllocator<QuarantineSlot<{ quarantine_target::SANITIZED_OBJECTS }>>,
>;

pub type VectorF64Array = vector<array<f64, 8>, allocator<array<f64, 8>>>;

pub type VectorF32_16 = vector<array<f32, 16>, allocator<array<f32, 16>>>;

pub type VectorF32_8 = vector<array<f32, 8>, allocator<array<f32, 8>>>;

pub type VectorI32Array = vector<array<i32, 4>, allocator<array<i32, 4>>>;

pub type VectorI16 = vector<array<i16, 16>, allocator<array<i16, 16>>>;

pub type VectorI8Array16 = vector<array<i8, 16>, allocator<array<i8, 16>>>;

pub type VectorI8Array32 = vector<array<i8, 32>, allocator<array<i8, 32>>>;

pub type VectorU8Array16 = vector<array<u8, 16>, allocator<array<u8, 16>>>;

pub type VectorU8Array32 = vector<array<u8, 32>, allocator<array<u8, 32>>>;

pub type VectorUsizeArray12 = vector<array<usize, 12>, allocator<array<usize, 12>>>;

pub type VectorUsizeArray4 = vector<array<usize, 4>, allocator<array<usize, 4>>>;

pub type VectorUsizeArray8 = vector<array<usize, 8>, allocator<array<usize, 8>>>;

pub type VectorU16Array = vector<array<u16, 16>, allocator<array<u16, 16>>>;

#[cfg(feature = "unittests")]
pub type VectorSimd128_2 = vector<array<Simd128, 2>, allocator<array<Simd128, 2>>>;

#[cfg(feature = "unittests")]
pub type VectorSimd128_3 = vector<array<Simd128, 3>, allocator<array<Simd128, 3>>>;

#[cfg(feature = "unittests")]
pub type VectorSimd128_4 = vector<array<Simd128, 4>, allocator<array<Simd128, 4>>>;

#[cfg(feature = "unittests")]
pub type VectorCopyableAnyList =
    vector<list<CopyableAny, allocator<CopyableAny>>, allocator<list<CopyableAny, allocator<CopyableAny>>>>;

pub type VectorElementOfImplCorpusTypeList =
    vector<list<ElementOfImplCorpusType, allocator<usize>>, allocator<list<ElementOfImplCorpusType, allocator<usize>>>>;

pub type VectorI32List = vector<list<i32, allocator<i32>>, allocator<list<i32, allocator<i32>>>>;

#[cfg(feature = "unittests")]
pub type VectorI8ListTuple = vector<list<TupleI8, allocator<TupleI8>>, allocator<list<TupleI8, allocator<TupleI8>>>>;

#[cfg(feature = "unittests")]
pub type VectorElementOfImplCorpusTypeList_2 = vector<
    list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>,
    allocator<list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorU8ListTuple =
    vector<list<TupleU8ListU8, allocator<TupleU8ListU8>>, allocator<list<TupleU8ListU8, allocator<TupleU8ListU8>>>>;

#[cfg(feature = "unittests")]
pub type VectorStringTuple = vector<
    list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>,
    allocator<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorI8ListVariant =
    vector<list<TupleI8Variant, allocator<TupleI8Variant>>, allocator<list<TupleI8Variant, allocator<TupleI8Variant>>>>;

#[cfg(feature = "unittests")]
pub type VectorElementOfImplCorpusTypeVariantList = vector<
    list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
    allocator<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorVariantTuple = vector<
    list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>,
    allocator<list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorElementOfImplCorpusTypeVariantVariant = vector<
    list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
    allocator<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorU8List = vector<
    list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>,
    allocator<list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorTupleList =
    vector<list<VariantVariant, allocator<VariantVariant>>, allocator<list<VariantVariant, allocator<VariantVariant>>>>;

#[cfg(feature = "torque_base")]
pub type VectorTypePtr = vector<optional<*const Type>, allocator<optional<*const Type>>>;

pub type VectorI32Optional = vector<optional<i32>, allocator<optional<i32>>>;

pub type VectorI8Pair = vector<pair<i8, i8>, allocator<pair<i8, i8>>>;

pub type VectorStrPairStr = vector<pair<*const i8, *const i8>, allocator<pair<*const i8, *const i8>>>;

pub type VectorStrPairI32 = vector<pair<*const i8, i32>, allocator<pair<*const i8, i32>>>;

#[cfg(feature = "redline")]
pub type VectorBuiltinGlobal = vector<
    pair<*const BuiltinGlobal, *const BuiltinFunction>,
    allocator<pair<*const BuiltinGlobal, *const BuiltinFunction>>,
>;

#[cfg(feature = "unittests")]
pub type VectorUseCounterFeature = vector<pair<UseCounterFeature, i32>, allocator<pair<UseCounterFeature, i32>>>;

pub type VectorVoid =
    vector<pair<*const rt::c_void, *const rt::c_void>, allocator<pair<*const rt::c_void, *const rt::c_void>>>;

#[cfg(feature = "unittests")]
pub type VectorHeapObjectHeader =
    vector<pair<*mut HeapObjectHeader, bool>, allocator<pair<*mut HeapObjectHeader, bool>>>;

pub type VectorF64Pair = vector<pair<f64, usize>, allocator<pair<f64, usize>>>;

pub type VectorI32PairI32 = vector<pair<i32, i32>, allocator<pair<i32, i32>>>;

pub type VectorI32PairUsize = vector<pair<i32, usize>, allocator<pair<i32, usize>>>;

#[cfg(feature = "v8")]
pub type VectorI32PairLabel = vector<pair<i32, *mut Label>, allocator<pair<i32, *mut Label>>>;

#[cfg(feature = "v8")]
pub type VectorI32PairValueNode = vector<pair<i32, *mut ValueNode>, allocator<pair<i32, *mut ValueNode>>>;

#[cfg(feature = "v8")]
pub type VectorI32PairString16 = vector<pair<i32, String16>, allocator<pair<i32, String16>>>;

pub type VectorIsizePair = vector<pair<isize, isize>, allocator<pair<isize, isize>>>;

#[cfg(feature = "redline")]
pub type VectorBuilderSlot = vector<pair<BuilderSlot, *mut Statement>, allocator<pair<BuilderSlot, *mut Statement>>>;

#[cfg(feature = "v8")]
pub type VectorNativeModulePair =
    vector<pair<shared_ptr<NativeModule>, bool>, allocator<pair<shared_ptr<NativeModule>, bool>>>;

pub type VectorU8Pair = vector<pair<span<u8, *const u8>, rt::MemberFn>, AllocatorU8Pair>;

#[cfg(feature = "unittests")]
pub type VectorStringPairValue = vector<pair<string, Value>, allocator<pair<string, Value>>>;

pub type VectorStringPairF64 = vector<pair<string, f64>, allocator<pair<string, f64>>>;

#[cfg(feature = "unittests")]
pub type VectorStringPairRegexp = vector<pair<string, *mut Regexp>, allocator<pair<string, *mut Regexp>>>;

#[cfg(feature = "redline")]
pub type VectorStringPairJsonValue = vector<pair<string, JsonValue>, allocator<pair<string, JsonValue>>>;

pub type VectorStringPairString = vector<pair<string, string>, allocator<pair<string, string>>>;

pub type VectorStringPairUsize = vector<pair<string, usize>, allocator<pair<string, usize>>>;

#[cfg(feature = "shell")]
pub type VectorStringPairCounter = vector<pair<string, *mut Counter>, allocator<pair<string, *mut Counter>>>;

#[cfg(feature = "unittests")]
pub type VectorStringPairByteSize = vector<pair<string, ByteSize>, allocator<pair<string, ByteSize>>>;

#[cfg(feature = "torque_base")]
pub type VectorStringPairJsonValue_2 = vector<pair<string, json::JsonValue>, allocator<pair<string, json::JsonValue>>>;

pub type VectorStringViewBool = vector<pair<string_view, bool>, allocator<pair<string_view, bool>>>;

pub type VectorStringViewI32 = vector<pair<string_view, i32>, allocator<pair<string_view, i32>>>;

#[cfg(feature = "redline")]
pub type VectorStringViewExpression =
    vector<pair<string_view, *mut Expression>, allocator<pair<string_view, *mut Expression>>>;

pub type VectorStringViewStringView = vector<pair<string_view, string_view>, allocator<pair<string_view, string_view>>>;

#[cfg(feature = "unittests")]
pub type VectorStringHasSubstrMatcher = vector<
    pair<PolymorphicMatcher<HasSubstrMatcher>, LineAndColumn>,
    allocator<pair<PolymorphicMatcher<HasSubstrMatcher>, LineAndColumn>>,
>;

pub type VectorU32PairF64 = vector<pair<u32, f64>, allocator<pair<u32, f64>>>;

pub type VectorU32PairI32 = vector<pair<u32, i32>, allocator<pair<u32, i32>>>;

pub type VectorU32PairString = vector<pair<u32, string>, allocator<pair<u32, string>>>;

pub type VectorU32PairU8 = vector<pair<u32, u8>, allocator<pair<u32, u8>>>;

pub type VectorU32PairU32 = vector<pair<u32, u32>, allocator<pair<u32, u32>>>;

#[cfg(feature = "v8")]
pub type VectorU32PairCallTargetVector = vector<pair<u32, CallTargetVector>, allocator<pair<u32, CallTargetVector>>>;

#[cfg(feature = "v8")]
pub type VectorU32PairUnresolvedForwardRef =
    vector<pair<u32, UnresolvedForwardRef<Isolate>>, allocator<pair<u32, UnresolvedForwardRef<Isolate>>>>;

#[cfg(feature = "v8")]
pub type VectorU32PairUnresolvedForwardRef_2 =
    vector<pair<u32, UnresolvedForwardRef<LocalIsolate>>, allocator<pair<u32, UnresolvedForwardRef<LocalIsolate>>>>;

#[cfg(feature = "v8")]
pub type VectorU32PairWellKnownImport = vector<pair<u32, WellKnownImport>, allocator<pair<u32, WellKnownImport>>>;

pub type VectorUsizePairStr = vector<pair<usize, *const i8>, allocator<pair<usize, *const i8>>>;

pub type VectorUsizePairI32 = vector<pair<usize, i32>, allocator<pair<usize, i32>>>;

pub type VectorUsizePairU32 = vector<pair<usize, u32>, allocator<pair<usize, u32>>>;

pub type VectorUsizePairUsize = vector<pair<usize, usize>, allocator<pair<usize, usize>>>;

#[cfg(feature = "v8")]
pub type VectorUsizePairNormalPage = vector<pair<usize, *mut NormalPage>, allocator<pair<usize, *mut NormalPage>>>;

#[cfg(feature = "v8")]
pub type VectorContextPair = vector<pair<Global<Context>, *const i8>, allocator<pair<Global<Context>, *const i8>>>;

#[cfg(feature = "shell")]
pub type VectorStringPairGlobal = vector<pair<Global<String>, Global<Module>>, AllocatorStringGlobal>;

#[cfg(feature = "v8")]
pub type VectorJSDispatchHandle = vector<pair<JSDispatchHandle, u16>, allocator<pair<JSDispatchHandle, u16>>>;

#[cfg(feature = "v8")]
pub type VectorGlobalHandlesNode = vector<
    pair<*mut GlobalHandlesNode, PendingPhantomCallback>,
    allocator<pair<*mut GlobalHandlesNode, PendingPhantomCallback>>,
>;

#[cfg(feature = "v8")]
pub type VectorAccessorPairHandle =
    vector<pair<Handle<AccessorPair>, Handle<NativeContext>>, AllocatorAccessorPairHandle>;

#[cfg(feature = "v8")]
pub type VectorObjectPair = vector<pair<Handle<Object>, Handle<Object>>, AllocatorObject>;

#[cfg(feature = "v8")]
pub type VectorSharedFunctionInfoPair =
    vector<pair<Handle<SharedFunctionInfo>, Handle<AbstractCode>>, AllocatorSharedFunctionInfoHandle>;

#[cfg(feature = "v8")]
pub type VectorStringPairHandle =
    vector<pair<Handle<crate::src::objects::string::String>, Handle<Object>>, AllocatorStringHandle>;

#[cfg(feature = "v8")]
pub type VectorLiteralClassLiteralProperty = vector<
    pair<*mut Literal, *mut Accessors<ClassLiteralProperty>>,
    allocator<pair<*mut Literal, *mut Accessors<ClassLiteralProperty>>>,
>;

#[cfg(feature = "v8")]
pub type VectorLiteralObjectLiteralProperty = vector<
    pair<*mut Literal, *mut Accessors<ObjectLiteralProperty>>,
    allocator<pair<*mut Literal, *mut Accessors<ObjectLiteralProperty>>>,
>;

#[cfg(feature = "v8")]
pub type VectorParallelWorkItem =
    vector<pair<ParallelWorkItem, *mut MutablePage>, allocator<pair<ParallelWorkItem, *mut MutablePage>>>;

#[cfg(feature = "v8")]
pub type VectorVariable = vector<pair<*mut Variable, *mut Variable>, allocator<pair<*mut Variable, *mut Variable>>>;

#[cfg(feature = "v8")]
pub type VectorVariableProxy = vector<pair<*mut VariableProxy, i32>, allocator<pair<*mut VariableProxy, i32>>>;

#[cfg(feature = "unittests")]
pub type VectorLocationOperand =
    vector<pair<LocationOperand, LocationOperand>, allocator<pair<LocationOperand, LocationOperand>>>;

#[cfg(feature = "torque_base")]
pub type VectorGenericCallable =
    vector<pair<*mut GenericCallable, string>, allocator<pair<*mut GenericCallable, string>>>;

#[cfg(feature = "torque_base")]
pub type VectorSourcePosition =
    vector<pair<SourcePosition, SourcePosition>, allocator<pair<SourcePosition, SourcePosition>>>;

#[cfg(feature = "torque_base")]
pub type VectorTorqueMacro = vector<pair<*mut TorqueMacro, SourceId>, allocator<pair<*mut TorqueMacro, SourceId>>>;

#[cfg(feature = "testing")]
pub type VectorWasmValuePair = vector<pair<WasmValue, WasmValue>, allocator<pair<WasmValue, WasmValue>>>;

#[cfg(feature = "unittests")]
pub type VectorFn = vector<
    pair<Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>, *const rt::c_void>,
    allocator<pair<Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>, *const rt::c_void>>,
>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type VectorFn_2 = vector<
    pair<Option<unsafe fn(*mut v8_isolate::Isolate, *mut EmbedderGraph, *mut rt::c_void)>, *mut rt::c_void>,
    AllocatorFnPair,
>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type VectorFn_3 = vector<
    pair<Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void>,
    allocator<pair<Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void>>,
>;

#[cfg(feature = "testing")]
pub type VectorExpectationBase = vector<shared_ptr<ExpectationBase>, allocator<shared_ptr<ExpectationBase>>>;

#[cfg(feature = "unittests")]
pub type VectorTestInfo = vector<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<RandomNumberGeneratorTest, i32>>,
    allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<RandomNumberGeneratorTest, i32>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorTestInfo_2 = vector<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<BytecodeVerifierForbiddenRuntimeFunctionTest, FunctionId>>,
    allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<BytecodeVerifierForbiddenRuntimeFunctionTest, FunctionId>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorTestInfo_3 = vector<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<ExperimentalFlagImplicationTest, FlagAndName>>,
    allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<ExperimentalFlagImplicationTest, FlagAndName>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorTestInfo_4 = vector<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<MicrotaskQueueTest, MicrotaskQueueTestConfig>>,
    allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<MicrotaskQueueTest, MicrotaskQueueTestConfig>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorTestInfo_5 = vector<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<SlotConstraintTest, TupleParameterType>>,
    allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<SlotConstraintTest, TupleParameterType>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorTestInfo_6 = vector<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<CommonSharedOperatorTest, SharedOperator>>,
    allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<CommonSharedOperatorTest, SharedOperator>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorTestInfo_7 = vector<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<JSSharedOperatorTest, js_operator_unittest::SharedOperator>>,
    allocator<
        shared_ptr<ParameterizedTestSuiteInfoTestInfo<JSSharedOperatorTest, js_operator_unittest::SharedOperator>>,
    >,
>;

#[cfg(feature = "unittests")]
pub type VectorTestInfo_8 = vector<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<MachineLoadOperatorTest, TupleMachineRepresentationMachineType>>,
    allocator<
        shared_ptr<ParameterizedTestSuiteInfoTestInfo<MachineLoadOperatorTest, TupleMachineRepresentationMachineType>>,
    >,
>;

#[cfg(feature = "unittests")]
pub type VectorTestInfo_9 = vector<
    shared_ptr<
        ParameterizedTestSuiteInfoTestInfo<MachineStoreOperatorTest, TupleMachineRepresentationMachineRepresentation>,
    >,
    allocator<
        shared_ptr<
            ParameterizedTestSuiteInfoTestInfo<
                MachineStoreOperatorTest,
                TupleMachineRepresentationMachineRepresentation,
            >,
        >,
    >,
>;

#[cfg(feature = "unittests")]
pub type VectorTestInfo_10 = vector<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<SimplifiedElementAccessOperatorTest, ElementAccess>>,
    allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<SimplifiedElementAccessOperatorTest, ElementAccess>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorTestInfo_11 = vector<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<SimplifiedPureOperatorTest, PureOperator>>,
    allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<SimplifiedPureOperatorTest, PureOperator>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorTestInfo_12 = vector<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>>,
    allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorTestInfo_13 = vector<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<LoopUnrollingAnalyzerPartialUnrollTest, BoundedPartialLoop>>,
    allocator<
        shared_ptr<ParameterizedTestSuiteInfoTestInfo<LoopUnrollingAnalyzerPartialUnrollTest, BoundedPartialLoop>>,
    >,
>;

#[cfg(feature = "unittests")]
pub type VectorTestInfo_14 = vector<
    shared_ptr<
        ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorTestWithParam<MachineType>, MachineType>,
    >,
    AllocatorTestInfo,
>;

#[cfg(feature = "unittests")]
pub type VectorTestInfo_15 = vector<
    shared_ptr<
        ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorChangeUint32ToUint64Test, BinaryOperation>,
    >,
    allocator<
        shared_ptr<
            ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorChangeUint32ToUint64Test, BinaryOperation>,
        >,
    >,
>;

#[cfg(feature = "unittests")]
pub type VectorTestInfo_16 = vector<
    shared_ptr<
        ParameterizedTestSuiteInfoTestInfo<
            TurboshaftInstructionSelectorChangeInt32ToInt64Test,
            LoadWithToInt64Extension,
        >,
    >,
    allocator<
        shared_ptr<
            ParameterizedTestSuiteInfoTestInfo<
                TurboshaftInstructionSelectorChangeInt32ToInt64Test,
                LoadWithToInt64Extension,
            >,
        >,
    >,
>;

#[cfg(feature = "unittests")]
pub type VectorTestInfo_17 = vector<
    shared_ptr<
        ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test, MachInst2>,
    >,
    allocator<
        shared_ptr<
            ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test, MachInst2>,
        >,
    >,
>;

#[cfg(feature = "unittests")]
pub type VectorTestInfo_18 = vector<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess>>,
    allocator<
        shared_ptr<ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess>>,
    >,
>;

#[cfg(feature = "unittests")]
pub type VectorTestInfo_19 = vector<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128>>,
    allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorTestInfo_20 = vector<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle>>,
    allocator<
        shared_ptr<ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle>>,
    >,
>;

#[cfg(feature = "unittests")]
pub type VectorTestInfo_21 = vector<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorBranchIfOverflowTest, OverflowBinopOp>>,
    allocator<
        shared_ptr<
            ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorBranchIfOverflowTest, OverflowBinopOp>,
        >,
    >,
>;

#[cfg(feature = "unittests")]
pub type VectorTestInfo_22 = vector<
    shared_ptr<
        ParameterizedTestSuiteInfoTestInfo<
            TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
            ShuffleWithZeroInput,
        >,
    >,
    allocator<
        shared_ptr<
            ParameterizedTestSuiteInfoTestInfo<
                TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
                ShuffleWithZeroInput,
            >,
        >,
    >,
>;

#[cfg(feature = "unittests")]
pub type VectorTestInfo_23 = vector<
    shared_ptr<
        ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorSIMDSwizzleConstantTest, SwizzleConstants>,
    >,
    allocator<
        shared_ptr<
            ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorSIMDSwizzleConstantTest, SwizzleConstants>,
        >,
    >,
>;

#[cfg(feature = "unittests")]
pub type VectorTestInfo_24 = vector<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<BytecodeGeneratorTest, path>>,
    allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<BytecodeGeneratorTest, path>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorTestInfo_25 = vector<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<SourcePositionTest, TupleI32TestCaseData>>,
    allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<SourcePositionTest, TupleI32TestCaseData>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorTestInfo_26 = vector<
    shared_ptr<ParameterizedTestSuiteInfoTestInfoFunctionBodyDecoderTestAtomicInvalid>,
    allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfoFunctionBodyDecoderTestAtomicInvalid>>,
>;

#[cfg(feature = "unittests")]
pub type VectorTestInfo_27 = vector<
    shared_ptr<
        ParameterizedTestSuiteInfoTestInfo<
            FunctionBodyDecoderTestAtomicInvalidPacked,
            TupleValueTypeSharedFlagSharedFlagTag,
        >,
    >,
    allocator<
        shared_ptr<
            ParameterizedTestSuiteInfoTestInfo<
                FunctionBodyDecoderTestAtomicInvalidPacked,
                TupleValueTypeSharedFlagSharedFlagTag,
            >,
        >,
    >,
>;

#[cfg(feature = "unittests")]
pub type VectorTestInfo_28 = vector<
    shared_ptr<ParameterizedTestSuiteInfoTestInfoFunctionBodyDecoderTestAtomicRMWInvalid>,
    allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfoFunctionBodyDecoderTestAtomicRMWInvalid>>,
>;

#[cfg(feature = "unittests")]
pub type VectorTestInfo_29 = vector<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>>,
    allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorTestInfo_30 = vector<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<FunctionBodyDecoderTestTable64, AddressType>>,
    allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<FunctionBodyDecoderTestTable64, AddressType>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorTestInfo_31 = vector<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<ParameterizedMemoryProtectionTestWithSignalHandling, TupleBoolBool>>,
    allocator<
        shared_ptr<
            ParameterizedTestSuiteInfoTestInfo<ParameterizedMemoryProtectionTestWithSignalHandling, TupleBoolBool>,
        >,
    >,
>;

#[cfg(feature = "unittests")]
pub type VectorTestInfo_32 = vector<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<TrapHandlerTest, TrapHandlerStyle>>,
    allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<TrapHandlerTest, TrapHandlerStyle>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorTestInfo_33 = vector<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<WasmUseCounterTest, CompileType>>,
    allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<WasmUseCounterTest, CompileType>>>,
>;

#[cfg(feature = "shell")]
pub type VectorAsyncHooksWrap = vector<shared_ptr<AsyncHooksWrap>, allocator<shared_ptr<AsyncHooksWrap>>>;

#[cfg(feature = "v8")]
pub type VectorBackingStore = vector<shared_ptr<BackingStore>, allocator<shared_ptr<BackingStore>>>;

#[cfg(feature = "v8")]
pub type VectorValueGlobal =
    vector<shared_ptr<Global<v8_value::Value>>, allocator<shared_ptr<Global<v8_value::Value>>>>;

#[cfg(feature = "v8")]
pub type VectorBackingStore_2 =
    vector<shared_ptr<backing_store::BackingStore>, allocator<shared_ptr<backing_store::BackingStore>>>;

#[cfg(feature = "v8")]
pub type VectorNativeModuleSharedPtr = vector<shared_ptr<NativeModule>, allocator<shared_ptr<NativeModule>>>;

#[cfg(feature = "v8")]
pub type VectorSectionBuffer = vector<shared_ptr<SectionBuffer>, allocator<shared_ptr<SectionBuffer>>>;

#[cfg(feature = "v8")]
pub type VectorAsyncStackTrace = vector<shared_ptr<AsyncStackTrace>, allocator<shared_ptr<AsyncStackTrace>>>;

#[cfg(feature = "v8")]
pub type VectorStackFrame = vector<shared_ptr<StackFrame>, allocator<shared_ptr<StackFrame>>>;

#[cfg(feature = "v8")]
pub type VectorV8DebuggerScriptSharedPtr =
    vector<shared_ptr<V8DebuggerScript>, allocator<shared_ptr<V8DebuggerScript>>>;

pub type VectorI8Span = vector<span<i8, *const i8>, allocator<span<i8, *const i8>>>;

pub type VectorStrTuple = vector<tuple<*const i8, usize, usize>, allocator<tuple<*const i8, usize, usize>>>;

#[cfg(feature = "unittests")]
pub type VectorCopyableAnyTuple =
    vector<tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>, AllocatorCopyableAnyTuple>;

#[cfg(feature = "unittests")]
pub type VectorCopyableAnyTupleTuple =
    vector<tuple<CopyableAny, CopyableAny, CopyableAny>, allocator<tuple<CopyableAny, CopyableAny, CopyableAny>>>;

#[cfg(feature = "unittests")]
pub type VectorElementOfImplCorpusTypeTupleCopyableAny = vector<
    tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
    allocator<tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type VectorElementOfImplCorpusTypeTupleCopyableAny_2 = vector<
    tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>,
    AllocatorElementOfImplCorpusTypeTupleCopyableAny,
>;

pub type VectorElementOfImplCorpusTypeTupleElementOfImplCorpusType = vector<
    tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
    AllocatorElementOfImplCorpusTypeTupleElementOfImplCorpusType,
>;

pub type VectorElementOfImplCorpusTypeTupleU8 =
    vector<tuple_13<ElementOfImplCorpusType, u8, bool>, allocator<tuple_13<ElementOfImplCorpusType, u8, bool>>>;

pub type VectorElementOfImplCorpusTypeTupleElementOfImplCorpusType_2 = vector<
    tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
    allocator<tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>,
>;

#[cfg(feature = "unittests")]
pub type VectorASTNode =
    vector<tuple<ASTNode, CopyableAny, CopyableAny>, allocator<tuple<ASTNode, CopyableAny, CopyableAny>>>;

pub type VectorI32TupleTuple = vector<tuple<i32, i32, tuple_1_3>, allocator<tuple<i32, i32, tuple_1_3>>>;

pub type VectorI32TupleArray = vector<TupleArray<array<i32, 4>>, allocator<TupleArray<array<i32, 4>>>>;

#[cfg(feature = "unittests")]
pub type VectorCopyableAnyListTuple =
    vector<TupleList<list<CopyableAny, allocator<CopyableAny>>>, AllocatorCopyableAnyList>;

pub type VectorI32TupleList = vector<TupleListList<list<i32, allocator<i32>>>, AllocatorI32Tuple>;

#[cfg(feature = "unittests")]
pub type VectorStringTupleTuple = vector<
    TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
    AllocatorStringTuple,
>;

#[cfg(feature = "unittests")]
pub type VectorElementOfImplCorpusTypeVariantList_2 = vector<
    TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>,
    AllocatorElementOfImplCorpusTypeTupleVariant,
>;

#[cfg(feature = "unittests")]
pub type VectorTupleVariant = vector<
    TupleList<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>,
    AllocatorTuple,
>;

#[cfg(feature = "unittests")]
pub type VectorVariantList = vector<TupleList<list<VariantVariant, allocator<VariantVariant>>>, AllocatorVariant>;

#[cfg(feature = "unittests")]
pub type VectorCopyableAnyTupleTuple_2 = vector<TupleTuple<TupleCopyableAny>, allocator<TupleTuple<TupleCopyableAny>>>;

pub type VectorElementOfImplCorpusTypeTuple = vector<TupleTuple<tuple_1_4>, allocator<TupleTuple<tuple_1_4>>>;

pub type VectorU32Tuple = vector<tuple<u32, u32, u32>, allocator<tuple<u32, u32, u32>>>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type VectorFlagPtr = vector<tuple_2<*mut Flag, *mut Flag>, allocator<tuple_2<*mut Flag, *mut Flag>>>;

#[cfg(feature = "v8")]
pub type VectorHeapObjectTagged =
    vector<tuple<TaggedHeapObject, SlotType, usize>, allocator<tuple<TaggedHeapObject, SlotType, usize>>>;

#[cfg(feature = "unittests")]
pub type VectorWasmOpcode = vector<tuple<WasmOpcode, Float32, Float32>, allocator<tuple<WasmOpcode, Float32, Float32>>>;

#[cfg(feature = "cctest")]
pub type VectorMockTraceObject = vector<
    unique_ptr<MockTraceObject, default_delete<MockTraceObject>>,
    allocator<unique_ptr<MockTraceObject, default_delete<MockTraceObject>>>,
>;

#[cfg(feature = "cctest")]
pub type VectorApiTestFuzzer = vector<
    unique_ptr<ApiTestFuzzer, default_delete<ApiTestFuzzer>>,
    allocator<unique_ptr<ApiTestFuzzer, default_delete<ApiTestFuzzer>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorMutexTestThread = vector<
    unique_ptr<MutexTestThread, default_delete<MutexTestThread>>,
    allocator<unique_ptr<MutexTestThread, default_delete<MutexTestThread>>>,
>;

#[cfg(feature = "benchmarks")]
pub type VectorBenchmark = vector<
    unique_ptr<Benchmark, default_delete<Benchmark>>,
    allocator<unique_ptr<Benchmark, default_delete<Benchmark>>>,
>;

pub type VectorI8UniquePtr = vector<UniquePtrArray_2<[i8; 0], *mut i8>, allocator<UniquePtrArray_2<[i8; 0], *mut i8>>>;

#[cfg(feature = "v8")]
pub type VectorCustomSpaceBase = vector<
    unique_ptr<CustomSpaceBase, default_delete<CustomSpaceBase>>,
    allocator<unique_ptr<CustomSpaceBase, default_delete<CustomSpaceBase>>>,
>;

#[cfg(feature = "v8")]
pub type VectorBaseSpace = vector<
    unique_ptr<BaseSpace, default_delete<BaseSpace>>,
    allocator<unique_ptr<BaseSpace, default_delete<BaseSpace>>>,
>;

#[cfg(feature = "redline")]
pub type VectorGenerator = vector<
    unique_ptr<Generator, default_delete<Generator>>,
    allocator<unique_ptr<Generator, default_delete<Generator>>>,
>;

#[cfg(feature = "redline")]
pub type VectorMutator =
    vector<unique_ptr<Mutator, default_delete<Mutator>>, allocator<unique_ptr<Mutator, default_delete<Mutator>>>>;

#[cfg(feature = "redline")]
pub type VectorReducer =
    vector<unique_ptr<Reducer, default_delete<Reducer>>, allocator<unique_ptr<Reducer, default_delete<Reducer>>>>;

#[cfg(feature = "redline")]
pub type VectorWorker =
    vector<unique_ptr<Worker, default_delete<Worker>>, allocator<unique_ptr<Worker, default_delete<Worker>>>>;

pub type VectorU8UniquePtr = vector<UniquePtrArray_2<[u8; 0], *mut u8>, allocator<UniquePtrArray_2<[u8; 0], *mut u8>>>;

pub type VectorU32UniquePtr =
    vector<unique_ptr<u32, default_delete<u32>>, allocator<unique_ptr<u32, default_delete<u32>>>>;

#[cfg(feature = "unittests")]
pub type VectorDeserializeThread = vector<
    unique_ptr<DeserializeThread, default_delete<DeserializeThread>>,
    allocator<unique_ptr<DeserializeThread, default_delete<DeserializeThread>>>,
>;

#[cfg(feature = "v8")]
pub type VectorEmbedderGraphNode = vector<
    unique_ptr<EmbedderGraphNode, default_delete<EmbedderGraphNode>>,
    allocator<unique_ptr<EmbedderGraphNode, default_delete<EmbedderGraphNode>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorMergeThread = vector<
    unique_ptr<MergeThread, default_delete<MergeThread>>,
    allocator<unique_ptr<MergeThread, default_delete<MergeThread>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorCachedData = vector<
    unique_ptr<CachedData, default_delete<CachedData>>,
    allocator<unique_ptr<CachedData, default_delete<CachedData>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConsumeCodeCacheTask = vector<
    unique_ptr<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>,
    allocator<unique_ptr<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>>,
>;

#[cfg(feature = "shell")]
pub type VectorSerializationData = vector<
    unique_ptr<SerializationData, default_delete<SerializationData>>,
    allocator<unique_ptr<SerializationData, default_delete<SerializationData>>>,
>;

pub type VectorTask = vector<unique_ptr<Task, default_delete<Task>>, allocator<unique_ptr<Task, default_delete<Task>>>>;

#[cfg(feature = "unittests")]
pub type VectorConcurrentAllocationThread = vector<
    unique_ptr<ConcurrentAllocationThread, default_delete<ConcurrentAllocationThread>>,
    allocator<unique_ptr<ConcurrentAllocationThread, default_delete<ConcurrentAllocationThread>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorIdentityMapOnClientThread = vector<
    unique_ptr<IdentityMapOnClientThread, default_delete<IdentityMapOnClientThread>>,
    allocator<unique_ptr<IdentityMapOnClientThread, default_delete<IdentityMapOnClientThread>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorInfiniteLooperThread = vector<
    unique_ptr<InfiniteLooperThread, default_delete<InfiniteLooperThread>>,
    allocator<unique_ptr<InfiniteLooperThread, default_delete<InfiniteLooperThread>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorLargeObjectConcurrentAllocationThread = vector<
    unique_ptr<LargeObjectConcurrentAllocationThread, default_delete<LargeObjectConcurrentAllocationThread>>,
    allocator<unique_ptr<LargeObjectConcurrentAllocationThread, default_delete<LargeObjectConcurrentAllocationThread>>>,
>;

#[cfg(feature = "v8")]
pub type VectorParallelItem = vector<
    unique_ptr<ParallelItem, default_delete<ParallelItem>>,
    allocator<unique_ptr<ParallelItem, default_delete<ParallelItem>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorSharedFixedArrayAllocationThread = vector<
    unique_ptr<SharedFixedArrayAllocationThread, default_delete<SharedFixedArrayAllocationThread>>,
    allocator<unique_ptr<SharedFixedArrayAllocationThread, default_delete<SharedFixedArrayAllocationThread>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorSharedLargeOldSpaceAllocationThread = vector<
    unique_ptr<SharedLargeOldSpaceAllocationThread, default_delete<SharedLargeOldSpaceAllocationThread>>,
    allocator<unique_ptr<SharedLargeOldSpaceAllocationThread, default_delete<SharedLargeOldSpaceAllocationThread>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorSharedMapSpaceAllocationThread = vector<
    unique_ptr<SharedMapSpaceAllocationThread, default_delete<SharedMapSpaceAllocationThread>>,
    allocator<unique_ptr<SharedMapSpaceAllocationThread, default_delete<SharedMapSpaceAllocationThread>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorSharedOldSpaceAllocationThread = vector<
    unique_ptr<SharedOldSpaceAllocationThread, default_delete<SharedOldSpaceAllocationThread>>,
    allocator<unique_ptr<SharedOldSpaceAllocationThread, default_delete<SharedOldSpaceAllocationThread>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorSharedTrustedLargeObjectSpaceAllocationThread = vector<
    unique_ptr<
        SharedTrustedLargeObjectSpaceAllocationThread,
        default_delete<SharedTrustedLargeObjectSpaceAllocationThread>,
    >,
    allocator<
        unique_ptr<
            SharedTrustedLargeObjectSpaceAllocationThread,
            default_delete<SharedTrustedLargeObjectSpaceAllocationThread>,
        >,
    >,
>;

#[cfg(feature = "unittests")]
pub type VectorSharedTrustedSpaceAllocationThread = vector<
    unique_ptr<SharedTrustedSpaceAllocationThread, default_delete<SharedTrustedSpaceAllocationThread>>,
    allocator<unique_ptr<SharedTrustedSpaceAllocationThread, default_delete<SharedTrustedSpaceAllocationThread>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorTrustedToSharedTrustedPointerOnClient = vector<
    unique_ptr<TrustedToSharedTrustedPointerOnClient, default_delete<TrustedToSharedTrustedPointerOnClient>>,
    allocator<unique_ptr<TrustedToSharedTrustedPointerOnClient, default_delete<TrustedToSharedTrustedPointerOnClient>>>,
>;

#[cfg(feature = "v8")]
pub type VectorTaskState = vector<
    unique_ptr<TaskState, default_delete<TaskState>>,
    allocator<unique_ptr<TaskState, default_delete<TaskState>>>,
>;

#[cfg(feature = "v8")]
pub type VectorCpuProfile = vector<
    unique_ptr<CpuProfile, default_delete<CpuProfile>>,
    allocator<unique_ptr<CpuProfile, default_delete<CpuProfile>>>,
>;

#[cfg(feature = "v8")]
pub type VectorEvacuator = vector<
    unique_ptr<Evacuator, default_delete<Evacuator>>,
    allocator<unique_ptr<Evacuator, default_delete<Evacuator>>>,
>;

#[cfg(feature = "v8")]
pub type VectorHeapSnapshot = vector<
    unique_ptr<HeapSnapshot, default_delete<HeapSnapshot>>,
    allocator<unique_ptr<HeapSnapshot, default_delete<HeapSnapshot>>>,
>;

#[cfg(feature = "testing")]
pub type VectorSetupGlobalTask = vector<
    unique_ptr<SetupGlobalTask, default_delete<SetupGlobalTask>>,
    allocator<unique_ptr<SetupGlobalTask, default_delete<SetupGlobalTask>>>,
>;

#[cfg(feature = "v8")]
pub type VectorScavenger = vector<
    unique_ptr<Scavenger, default_delete<Scavenger>>,
    allocator<unique_ptr<Scavenger, default_delete<Scavenger>>>,
>;

#[cfg(feature = "v8")]
pub type VectorBlockVector = vector<
    unique_ptr<BlockVector, default_delete<BlockVector>>,
    allocator<unique_ptr<BlockVector, default_delete<BlockVector>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorTestingAssemblerBuffer = vector<
    unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>,
    allocator<unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>>,
>;

#[cfg(feature = "v8")]
pub type VectorTurbofanCompilationJob = vector<
    unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>,
    allocator<unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>>,
>;

#[cfg(feature = "v8")]
pub type VectorUpdatingItem = vector<
    unique_ptr<UpdatingItem, default_delete<UpdatingItem>>,
    allocator<unique_ptr<UpdatingItem, default_delete<UpdatingItem>>>,
>;

#[cfg(feature = "builtins")]
pub type VectorCodeAssemblerLabel = vector<
    unique_ptr<CodeAssemblerLabel, default_delete<CodeAssemblerLabel>>,
    allocator<unique_ptr<CodeAssemblerLabel, default_delete<CodeAssemblerLabel>>>,
>;

#[cfg(feature = "debug_helper")]
pub type VectorObjectProperty = vector<
    unique_ptr<ObjectProperty, default_delete<ObjectProperty>>,
    allocator<unique_ptr<ObjectProperty, default_delete<ObjectProperty>>>,
>;

#[cfg(feature = "debug_helper")]
pub type VectorStructProperty = vector<
    unique_ptr<StructProperty, default_delete<StructProperty>>,
    allocator<unique_ptr<StructProperty, default_delete<StructProperty>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorIsolateAllocatingThread = vector<
    unique_ptr<IsolateAllocatingThread, default_delete<IsolateAllocatingThread>>,
    allocator<unique_ptr<IsolateAllocatingThread, default_delete<IsolateAllocatingThread>>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorInstanceTypeTree = vector<
    unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>,
    allocator<unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorAggregateType = vector<
    unique_ptr<AggregateType, default_delete<AggregateType>>,
    allocator<unique_ptr<AggregateType, default_delete<AggregateType>>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorAstNode =
    vector<unique_ptr<AstNode, default_delete<AstNode>>, allocator<unique_ptr<AstNode, default_delete<AstNode>>>>;

#[cfg(feature = "torque_base")]
pub type VectorBitFieldStructType = vector<
    unique_ptr<BitFieldStructType, default_delete<BitFieldStructType>>,
    allocator<unique_ptr<BitFieldStructType, default_delete<BitFieldStructType>>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorDeclarable = vector<
    unique_ptr<Declarable, default_delete<Declarable>>,
    allocator<unique_ptr<Declarable, default_delete<Declarable>>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorNamespace = vector<
    unique_ptr<Namespace, default_delete<Namespace>>,
    allocator<unique_ptr<Namespace, default_delete<Namespace>>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorRule = vector<unique_ptr<Rule, default_delete<Rule>>, allocator<unique_ptr<Rule, default_delete<Rule>>>>;

#[cfg(feature = "torque_base")]
pub type VectorSymbol =
    vector<unique_ptr<Symbol, default_delete<Symbol>>, allocator<unique_ptr<Symbol, default_delete<Symbol>>>>;

#[cfg(feature = "torque_base")]
pub type VectorTypeUniquePtr =
    vector<unique_ptr<Type, default_delete<Type>>, allocator<unique_ptr<Type, default_delete<Type>>>>;

#[cfg(feature = "builtins")]
pub type VectorBlock =
    vector<unique_ptr<Block, default_delete<Block>>, allocator<unique_ptr<Block, default_delete<Block>>>>;

#[cfg(feature = "builtins")]
pub type VectorHandler =
    vector<unique_ptr<Handler, default_delete<Handler>>, allocator<unique_ptr<Handler, default_delete<Handler>>>>;

#[cfg(feature = "v8")]
pub type VectorQueueImpl = vector<
    unique_ptr<QueueImpl, default_delete<QueueImpl>>,
    allocator<unique_ptr<QueueImpl, default_delete<QueueImpl>>>,
>;

#[cfg(feature = "v8")]
pub type VectorAsyncCompileJob = vector<
    unique_ptr<AsyncCompileJob, default_delete<AsyncCompileJob>>,
    allocator<unique_ptr<AsyncCompileJob, default_delete<AsyncCompileJob>>>,
>;

#[cfg(feature = "v8")]
pub type VectorCompilationEventCallback = vector<
    unique_ptr<CompilationEventCallback, default_delete<CompilationEventCallback>>,
    allocator<unique_ptr<CompilationEventCallback, default_delete<CompilationEventCallback>>>,
>;

#[cfg(feature = "v8")]
pub type VectorStackMemory = vector<
    unique_ptr<StackMemory, default_delete<StackMemory>>,
    allocator<unique_ptr<StackMemory, default_delete<StackMemory>>>,
>;

#[cfg(feature = "v8")]
pub type VectorWasmCode =
    vector<unique_ptr<WasmCode, default_delete<WasmCode>>, allocator<unique_ptr<WasmCode, default_delete<WasmCode>>>>;

#[cfg(feature = "testing")]
pub type VectorWasmFunctionCompiler = vector<
    unique_ptr<WasmFunctionCompiler, default_delete<WasmFunctionCompiler>>,
    allocator<unique_ptr<WasmFunctionCompiler, default_delete<WasmFunctionCompiler>>>,
>;

#[cfg(feature = "v8")]
pub type VectorWorkerThread = vector<
    unique_ptr<DefaultWorkerThreadsTaskRunnerWorkerThread, default_delete<DefaultWorkerThreadsTaskRunnerWorkerThread>>,
    allocator<
        unique_ptr<
            DefaultWorkerThreadsTaskRunnerWorkerThread,
            default_delete<DefaultWorkerThreadsTaskRunnerWorkerThread>,
        >,
    >,
>;

#[cfg(feature = "v8")]
pub type VectorTraceBufferChunk = vector<
    unique_ptr<TraceBufferChunk, default_delete<TraceBufferChunk>>,
    allocator<unique_ptr<TraceBufferChunk, default_delete<TraceBufferChunk>>>,
>;

#[cfg(feature = "v8")]
pub type VectorV8DebuggerScriptUniquePtr = vector<
    unique_ptr<V8DebuggerScript, default_delete<V8DebuggerScript>>,
    allocator<unique_ptr<V8DebuggerScript, default_delete<V8DebuggerScript>>>,
>;

#[cfg(feature = "v8")]
pub type VectorV8InspectorSessionInspectable = vector<
    unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>,
    allocator<unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>>,
>;

#[cfg(feature = "v8")]
pub type VectorSearchMatch = vector<
    unique_ptr<SearchMatch, default_delete<SearchMatch>>,
    allocator<unique_ptr<SearchMatch, default_delete<SearchMatch>>>,
>;

#[cfg(feature = "v8")]
pub type VectorBreakLocation = vector<
    unique_ptr<BreakLocation, default_delete<BreakLocation>>,
    allocator<unique_ptr<BreakLocation, default_delete<BreakLocation>>>,
>;

#[cfg(feature = "v8")]
pub type VectorCallFrame = vector<
    unique_ptr<CallFrame, default_delete<CallFrame>>,
    allocator<unique_ptr<CallFrame, default_delete<CallFrame>>>,
>;

#[cfg(feature = "v8")]
pub type VectorDebugSymbols = vector<
    unique_ptr<DebugSymbols, default_delete<DebugSymbols>>,
    allocator<unique_ptr<DebugSymbols, default_delete<DebugSymbols>>>,
>;

#[cfg(feature = "v8")]
pub type VectorLocation =
    vector<unique_ptr<Location, default_delete<Location>>, allocator<unique_ptr<Location, default_delete<Location>>>>;

#[cfg(feature = "v8")]
pub type VectorLocationRange = vector<
    unique_ptr<LocationRange, default_delete<LocationRange>>,
    allocator<unique_ptr<LocationRange, default_delete<LocationRange>>>,
>;

#[cfg(feature = "v8")]
pub type VectorResolvedBreakpoint = vector<
    unique_ptr<ResolvedBreakpoint, default_delete<ResolvedBreakpoint>>,
    allocator<unique_ptr<ResolvedBreakpoint, default_delete<ResolvedBreakpoint>>>,
>;

#[cfg(feature = "v8")]
pub type VectorScope =
    vector<unique_ptr<Scope, default_delete<Scope>>, allocator<unique_ptr<Scope, default_delete<Scope>>>>;

#[cfg(feature = "v8")]
pub type VectorScriptPosition = vector<
    unique_ptr<ScriptPosition, default_delete<ScriptPosition>>,
    allocator<unique_ptr<ScriptPosition, default_delete<ScriptPosition>>>,
>;

#[cfg(feature = "v8")]
pub type VectorSearchMatch_2 = vector<
    unique_ptr<Debugger::SearchMatch, default_delete<Debugger::SearchMatch>>,
    allocator<unique_ptr<Debugger::SearchMatch, default_delete<Debugger::SearchMatch>>>,
>;

#[cfg(feature = "v8")]
pub type VectorCollectGarbageCallback = vector<
    unique_ptr<CollectGarbageCallback, default_delete<CollectGarbageCallback>>,
    allocator<unique_ptr<CollectGarbageCallback, default_delete<CollectGarbageCallback>>>,
>;

#[cfg(feature = "v8")]
pub type VectorSamplingHeapProfileNode = vector<
    unique_ptr<SamplingHeapProfileNode, default_delete<SamplingHeapProfileNode>>,
    allocator<unique_ptr<SamplingHeapProfileNode, default_delete<SamplingHeapProfileNode>>>,
>;

#[cfg(feature = "v8")]
pub type VectorSamplingHeapProfileSample = vector<
    unique_ptr<SamplingHeapProfileSample, default_delete<SamplingHeapProfileSample>>,
    allocator<unique_ptr<SamplingHeapProfileSample, default_delete<SamplingHeapProfileSample>>>,
>;

#[cfg(feature = "v8")]
pub type VectorCoverageRange = vector<
    unique_ptr<CoverageRange, default_delete<CoverageRange>>,
    allocator<unique_ptr<CoverageRange, default_delete<CoverageRange>>>,
>;

#[cfg(feature = "v8")]
pub type VectorFunctionCoverage = vector<
    unique_ptr<FunctionCoverage, default_delete<FunctionCoverage>>,
    allocator<unique_ptr<FunctionCoverage, default_delete<FunctionCoverage>>>,
>;

#[cfg(feature = "v8")]
pub type VectorPositionTickInfo = vector<
    unique_ptr<PositionTickInfo, default_delete<PositionTickInfo>>,
    allocator<unique_ptr<PositionTickInfo, default_delete<PositionTickInfo>>>,
>;

#[cfg(feature = "v8")]
pub type VectorProfileNode = vector<
    unique_ptr<ProfileNode, default_delete<ProfileNode>>,
    allocator<unique_ptr<ProfileNode, default_delete<ProfileNode>>>,
>;

#[cfg(feature = "v8")]
pub type VectorScriptCoverage = vector<
    unique_ptr<ScriptCoverage, default_delete<ScriptCoverage>>,
    allocator<unique_ptr<ScriptCoverage, default_delete<ScriptCoverage>>>,
>;

#[cfg(feature = "v8")]
pub type VectorCallArgument = vector<
    unique_ptr<CallArgument, default_delete<CallArgument>>,
    allocator<unique_ptr<CallArgument, default_delete<CallArgument>>>,
>;

#[cfg(feature = "v8")]
pub type VectorCallFrame_2 = vector<
    unique_ptr<Runtime::CallFrame, default_delete<Runtime::CallFrame>>,
    allocator<unique_ptr<Runtime::CallFrame, default_delete<Runtime::CallFrame>>>,
>;

#[cfg(feature = "v8")]
pub type VectorEntryPreview = vector<
    unique_ptr<EntryPreview, default_delete<EntryPreview>>,
    allocator<unique_ptr<EntryPreview, default_delete<EntryPreview>>>,
>;

#[cfg(feature = "v8")]
pub type VectorInternalPropertyDescriptor = vector<
    unique_ptr<InternalPropertyDescriptor, default_delete<InternalPropertyDescriptor>>,
    allocator<unique_ptr<InternalPropertyDescriptor, default_delete<InternalPropertyDescriptor>>>,
>;

#[cfg(feature = "v8")]
pub type VectorPrivatePropertyDescriptor = vector<
    unique_ptr<PrivatePropertyDescriptor, default_delete<PrivatePropertyDescriptor>>,
    allocator<unique_ptr<PrivatePropertyDescriptor, default_delete<PrivatePropertyDescriptor>>>,
>;

#[cfg(feature = "v8")]
pub type VectorPropertyDescriptor = vector<
    unique_ptr<PropertyDescriptor, default_delete<PropertyDescriptor>>,
    allocator<unique_ptr<PropertyDescriptor, default_delete<PropertyDescriptor>>>,
>;

#[cfg(feature = "v8")]
pub type VectorPropertyPreview = vector<
    unique_ptr<PropertyPreview, default_delete<PropertyPreview>>,
    allocator<unique_ptr<PropertyPreview, default_delete<PropertyPreview>>>,
>;

#[cfg(feature = "v8")]
pub type VectorRemoteObject = vector<
    unique_ptr<RemoteObject, default_delete<RemoteObject>>,
    allocator<unique_ptr<RemoteObject, default_delete<RemoteObject>>>,
>;

#[cfg(feature = "v8")]
pub type VectorDomain =
    vector<unique_ptr<Domain, default_delete<Domain>>, allocator<unique_ptr<Domain, default_delete<Domain>>>>;

#[cfg(feature = "v8")]
pub type VectorDomain_2 = vector<
    unique_ptr<Schema::Domain, default_delete<Schema::Domain>>,
    allocator<unique_ptr<Schema::Domain, default_delete<Schema::Domain>>>,
>;

#[cfg(feature = "v8")]
pub type VectorValueUniquePtr = vector<
    unique_ptr<Protocol::Value, default_delete<Protocol::Value>>,
    allocator<unique_ptr<Protocol::Value, default_delete<Protocol::Value>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorI8Variant = vector<variant_2<__traits<i8, ElementOfImplCorpusType>, UnionI8>, AllocatorI8>;

#[cfg(feature = "unittests")]
pub type VectorCopyableAnyVariant = vector<
    variant<TraitsString, CopyConstructorStringTuple>,
    allocator<variant<TraitsString, CopyConstructorStringTuple>>,
>;

#[cfg(feature = "unittests")]
pub type VectorElementOfImplCorpusTypeVariantElementOfImplCorpusType = vector<
    variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
    allocator<variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>>,
>;

#[cfg(feature = "unittests")]
pub type VectorElementOfImplCorpusTypeVariantI32 = vector<
    variant_2<__traits<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
    AllocatorElementOfImplCorpusTypeVariantI32,
>;

#[cfg(feature = "unittests")]
pub type VectorElementOfImplCorpusTypeVariantU32 = vector<
    variant_2<__traits<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
    AllocatorElementOfImplCorpusTypeVariantU32,
>;

#[cfg(feature = "unittests")]
pub type VectorElementOfImplCorpusTypeVariant = vector<
    variant_3<8, CopyAssignmentElementOfImplCorpusType>,
    allocator<variant_3<8, CopyAssignmentElementOfImplCorpusType>>,
>;

#[cfg(feature = "unittests")]
pub type VectorElementOfImplCorpusTypeVariantVariant_2 = vector<
    variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
    allocator<variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>>,
>;

#[cfg(feature = "unittests")]
pub type VectorFlagVariant =
    vector<variant_2<__traits<regexp_flags::Flag, regexp_flags::Flag>, UnionFlag>, AllocatorFlag>;

#[cfg(feature = "unittests")]
pub type VectorGenericKind = vector<variant_2<__traits<GenericKind, u32>, UnionGenericKind>, AllocatorGenericKind>;

#[cfg(feature = "testing")]
pub type VectorWasmValueVariant =
    vector<variant_2<__traits<WasmValue, PrintSymbol>, UnionWasmValuePrintSymbol>, AllocatorWasmValue>;

#[cfg(feature = "unittests")]
pub type VectorFunctionType =
    vector<variant_3<8, CopyAssignmentArrayType>, allocator<variant_3<8, CopyAssignmentArrayType>>>;

#[cfg(feature = "unittests")]
pub type VectorValueVector = vector<vector<Value, allocator<Value>>, allocator<vector<Value, allocator<Value>>>>;

#[cfg(feature = "unittests")]
pub type VectorLastEdgeAndCounter = vector<
    vector<LastEdgeAndCounter, allocator<LastEdgeAndCounter>>,
    allocator<vector<LastEdgeAndCounter, allocator<LastEdgeAndCounter>>>,
>;

pub type VectorF64Vector = vector<vector<f64, allocator<f64>>, allocator<vector<f64, allocator<f64>>>>;

#[cfg(feature = "unittests")]
pub type VectorRegexpDFAEdge =
    vector<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>, allocator<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>>;

pub type VectorI32Vector = vector<vector<i32, allocator<i32>>, allocator<vector<i32, allocator<i32>>>>;

pub type VectorIsizeVector = vector<vector<isize, allocator<isize>>, allocator<vector<isize, allocator<isize>>>>;

#[cfg(feature = "redline")]
pub type VectorExpression = vector<
    vector<*mut Expression, allocator<*mut Expression>>,
    allocator<vector<*mut Expression, allocator<*mut Expression>>>,
>;

#[cfg(feature = "redline")]
pub type VectorStatementPtr = vector<
    *mut vector<*mut Statement, allocator<*mut Statement>>,
    allocator<*mut vector<*mut Statement, allocator<*mut Statement>>>,
>;

#[cfg(feature = "redline")]
pub type VectorStatement = vector<
    vector<*mut Statement, allocator<*mut Statement>>,
    allocator<vector<*mut Statement, allocator<*mut Statement>>>,
>;

pub type VectorStringVector = vector<vector<string, allocator<string>>, allocator<vector<string, allocator<string>>>>;

#[cfg(feature = "testing")]
pub type VectorEditType =
    vector<vector<EditType, allocator<EditType>>, allocator<vector<EditType, allocator<EditType>>>>;

pub type VectorU8Vector = vector<vector<u8, allocator<u8>>, allocator<vector<u8, allocator<u8>>>>;

pub type VectorUsizeVector = vector<vector<usize, allocator<usize>>, allocator<vector<usize, allocator<usize>>>>;

pub type VectorU16Vector = vector<vector<u16, allocator<u16>>, allocator<vector<u16, allocator<u16>>>>;

#[cfg(feature = "unittests")]
pub type VectorDriverActionSpec = vector<
    vector<DriverActionSpec, allocator<DriverActionSpec>>,
    allocator<vector<DriverActionSpec, allocator<DriverActionSpec>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorEdgeSpec =
    vector<vector<EdgeSpec, allocator<EdgeSpec>>, allocator<vector<EdgeSpec, allocator<EdgeSpec>>>>;

#[cfg(feature = "unittests")]
pub type VectorSourceModuleSpec = vector<
    vector<SourceModuleSpec, allocator<SourceModuleSpec>>,
    allocator<vector<SourceModuleSpec, allocator<SourceModuleSpec>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorStmtSpec =
    vector<vector<StmtSpec, allocator<StmtSpec>>, allocator<vector<StmtSpec, allocator<StmtSpec>>>>;

#[cfg(feature = "unittests")]
pub type VectorSyntheticModuleKind = vector<
    vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>,
    allocator<vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>>,
>;

#[cfg(feature = "v8")]
pub type VectorPart = vector<vector<Part, allocator<Part>>, allocator<vector<Part, allocator<Part>>>>;

#[cfg(feature = "v8")]
pub type VectorNodeVector =
    vector<vector<*mut Node, allocator<*mut Node>>, allocator<vector<*mut Node, allocator<*mut Node>>>>;

#[cfg(feature = "torque_base")]
pub type VectorDeclaration = vector<
    vector<*mut Declaration, allocator<*mut Declaration>>,
    allocator<vector<*mut Declaration, allocator<*mut Declaration>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorFuzzBinopOp =
    vector<vector<FuzzBinopOp, allocator<FuzzBinopOp>>, allocator<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>>;

#[cfg(feature = "v8")]
pub type VectorValueType =
    vector<vector<ValueType, allocator<ValueType>>, allocator<vector<ValueType, allocator<ValueType>>>>;

#[cfg(feature = "unittests")]
pub type VectorFieldType =
    vector<vector<FieldType, allocator<FieldType>>, allocator<vector<FieldType, allocator<FieldType>>>>;

#[cfg(feature = "unittests")]
pub type VectorModuleVector = vector<
    vector<type_canonicalization_fuzztest::Module, allocator<type_canonicalization_fuzztest::Module>>,
    allocator<vector<type_canonicalization_fuzztest::Module, allocator<type_canonicalization_fuzztest::Module>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorRecursionGroup = vector<
    vector<RecursionGroup, allocator<RecursionGroup>>,
    allocator<vector<RecursionGroup, allocator<RecursionGroup>>>,
>;

#[cfg(feature = "unittests")]
pub type VectorSubType = vector<vector<SubType, allocator<SubType>>, allocator<vector<SubType, allocator<SubType>>>>;

#[cfg(feature = "unittests")]
pub type VectorValType = vector<vector<ValType, allocator<ValType>>, allocator<vector<ValType, allocator<ValType>>>>;

#[cfg(feature = "v8")]
pub type VectorNativeModuleWeakPtr = vector<weak_ptr<NativeModule>, allocator<weak_ptr<NativeModule>>>;

#[cfg(feature = "unittests")]
pub type VectorI32Matcher = vector<Matcher<*const i32, i32>, allocator<Matcher<*const i32, i32>>>;

#[cfg(feature = "unittests")]
pub type VectorU8Matcher = vector<Matcher<*const u8, u8>, allocator<Matcher<*const u8, u8>>>;

#[cfg(feature = "unittests")]
pub type VectorU32Matcher = vector<Matcher<*const u32, u32>, allocator<Matcher<*const u32, u32>>>;

#[cfg(feature = "unittests")]
pub type VectorU16Matcher = vector<Matcher<*const u16, u16>, allocator<Matcher<*const u16, u16>>>;

#[cfg(feature = "unittests")]
pub type VectorTryAbortResult =
    vector<Matcher<*const TryAbortResult, TryAbortResult>, allocator<Matcher<*const TryAbortResult, TryAbortResult>>>;

#[cfg(feature = "unittests")]
pub type VectorBasicBlock = vector<
    Matcher<*const *mut BasicBlock, *mut BasicBlock>,
    allocator<Matcher<*const *mut BasicBlock, *mut BasicBlock>>,
>;

#[cfg(feature = "unittests")]
pub type VectorNodeMatcher = vector<Matcher<*mut Node>, allocator<Matcher<*mut Node>>>;

#[cfg(feature = "unittests")]
pub type VectorNodeMatcher_2 =
    vector<Matcher<*const *mut Node, *mut Node>, allocator<Matcher<*const *mut Node, *mut Node>>>;

#[cfg(feature = "unittests")]
pub type VectorInstantiationInfo = vector<
    InstantiationInfo<RandomNumberGeneratorTest, i32>,
    allocator<InstantiationInfo<RandomNumberGeneratorTest, i32>>,
>;

#[cfg(feature = "unittests")]
pub type VectorInstantiationInfo_2 = vector<
    InstantiationInfo<BytecodeVerifierForbiddenRuntimeFunctionTest, FunctionId>,
    allocator<InstantiationInfo<BytecodeVerifierForbiddenRuntimeFunctionTest, FunctionId>>,
>;

#[cfg(feature = "unittests")]
pub type VectorInstantiationInfo_3 = vector<
    InstantiationInfo<ExperimentalFlagImplicationTest, FlagAndName>,
    allocator<InstantiationInfo<ExperimentalFlagImplicationTest, FlagAndName>>,
>;

#[cfg(feature = "unittests")]
pub type VectorInstantiationInfo_4 = vector<
    InstantiationInfo<MicrotaskQueueTest, MicrotaskQueueTestConfig>,
    allocator<InstantiationInfo<MicrotaskQueueTest, MicrotaskQueueTestConfig>>,
>;

#[cfg(feature = "unittests")]
pub type VectorInstantiationInfo_5 = vector<
    InstantiationInfo<SlotConstraintTest, TupleParameterType>,
    allocator<InstantiationInfo<SlotConstraintTest, TupleParameterType>>,
>;

#[cfg(feature = "unittests")]
pub type VectorInstantiationInfo_6 = vector<
    InstantiationInfo<CommonSharedOperatorTest, SharedOperator>,
    allocator<InstantiationInfo<CommonSharedOperatorTest, SharedOperator>>,
>;

#[cfg(feature = "unittests")]
pub type VectorInstantiationInfo_7 = vector<
    InstantiationInfo<JSSharedOperatorTest, js_operator_unittest::SharedOperator>,
    allocator<InstantiationInfo<JSSharedOperatorTest, js_operator_unittest::SharedOperator>>,
>;

#[cfg(feature = "unittests")]
pub type VectorInstantiationInfo_8 = vector<
    InstantiationInfo<MachineLoadOperatorTest, TupleMachineRepresentationMachineType>,
    allocator<InstantiationInfo<MachineLoadOperatorTest, TupleMachineRepresentationMachineType>>,
>;

#[cfg(feature = "unittests")]
pub type VectorInstantiationInfo_9 = vector<
    InstantiationInfo<MachineStoreOperatorTest, TupleMachineRepresentationMachineRepresentation>,
    allocator<InstantiationInfo<MachineStoreOperatorTest, TupleMachineRepresentationMachineRepresentation>>,
>;

#[cfg(feature = "unittests")]
pub type VectorInstantiationInfo_10 = vector<
    InstantiationInfo<SimplifiedElementAccessOperatorTest, ElementAccess>,
    allocator<InstantiationInfo<SimplifiedElementAccessOperatorTest, ElementAccess>>,
>;

#[cfg(feature = "unittests")]
pub type VectorInstantiationInfo_11 = vector<
    InstantiationInfo<SimplifiedPureOperatorTest, PureOperator>,
    allocator<InstantiationInfo<SimplifiedPureOperatorTest, PureOperator>>,
>;

#[cfg(feature = "unittests")]
pub type VectorInstantiationInfo_12 = vector<
    InstantiationInfo<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>,
    allocator<InstantiationInfo<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>>,
>;

#[cfg(feature = "unittests")]
pub type VectorInstantiationInfo_13 = vector<
    InstantiationInfo<LoopUnrollingAnalyzerPartialUnrollTest, BoundedPartialLoop>,
    allocator<InstantiationInfo<LoopUnrollingAnalyzerPartialUnrollTest, BoundedPartialLoop>>,
>;

#[cfg(feature = "unittests")]
pub type VectorInstantiationInfo_14 = vector<
    InstantiationInfo<TurboshaftInstructionSelectorTestWithParam<MachineType>, MachineType>,
    allocator<InstantiationInfo<TurboshaftInstructionSelectorTestWithParam<MachineType>, MachineType>>,
>;

#[cfg(feature = "unittests")]
pub type VectorInstantiationInfo_15 = vector<
    InstantiationInfo<TurboshaftInstructionSelectorChangeUint32ToUint64Test, BinaryOperation>,
    allocator<InstantiationInfo<TurboshaftInstructionSelectorChangeUint32ToUint64Test, BinaryOperation>>,
>;

#[cfg(feature = "unittests")]
pub type VectorInstantiationInfo_16 = vector<
    InstantiationInfo<TurboshaftInstructionSelectorChangeInt32ToInt64Test, LoadWithToInt64Extension>,
    allocator<InstantiationInfo<TurboshaftInstructionSelectorChangeInt32ToInt64Test, LoadWithToInt64Extension>>,
>;

#[cfg(feature = "unittests")]
pub type VectorInstantiationInfo_17 = vector<
    InstantiationInfo<TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test, MachInst2>,
    allocator<InstantiationInfo<TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test, MachInst2>>,
>;

#[cfg(feature = "unittests")]
pub type VectorInstantiationInfo_18 = vector<
    InstantiationInfo<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess>,
    allocator<InstantiationInfo<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess>>,
>;

#[cfg(feature = "unittests")]
pub type VectorInstantiationInfo_19 = vector<
    InstantiationInfo<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128>,
    allocator<InstantiationInfo<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128>>,
>;

#[cfg(feature = "unittests")]
pub type VectorInstantiationInfo_20 = vector<
    InstantiationInfo<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle>,
    allocator<InstantiationInfo<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle>>,
>;

#[cfg(feature = "unittests")]
pub type VectorInstantiationInfo_21 = vector<
    InstantiationInfo<TurboshaftInstructionSelectorBranchIfOverflowTest, OverflowBinopOp>,
    allocator<InstantiationInfo<TurboshaftInstructionSelectorBranchIfOverflowTest, OverflowBinopOp>>,
>;

#[cfg(feature = "unittests")]
pub type VectorInstantiationInfo_22 = vector<
    InstantiationInfo<TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest, ShuffleWithZeroInput>,
    allocator<InstantiationInfo<TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest, ShuffleWithZeroInput>>,
>;

#[cfg(feature = "unittests")]
pub type VectorInstantiationInfo_23 = vector<
    InstantiationInfo<TurboshaftInstructionSelectorSIMDSwizzleConstantTest, SwizzleConstants>,
    allocator<InstantiationInfo<TurboshaftInstructionSelectorSIMDSwizzleConstantTest, SwizzleConstants>>,
>;

#[cfg(feature = "unittests")]
pub type VectorInstantiationInfo_24 =
    vector<InstantiationInfo<BytecodeGeneratorTest, path>, allocator<InstantiationInfo<BytecodeGeneratorTest, path>>>;

#[cfg(feature = "unittests")]
pub type VectorInstantiationInfo_25 = vector<
    InstantiationInfo<SourcePositionTest, TupleI32TestCaseData>,
    allocator<InstantiationInfo<SourcePositionTest, TupleI32TestCaseData>>,
>;

#[cfg(feature = "unittests")]
pub type VectorInstantiationInfo_26 = vector<
    InstantiationInfo<FunctionBodyDecoderTestAtomicInvalidPacked, TupleValueTypeSharedFlagSharedFlagTag>,
    allocator<InstantiationInfo<FunctionBodyDecoderTestAtomicInvalidPacked, TupleValueTypeSharedFlagSharedFlagTag>>,
>;

#[cfg(feature = "unittests")]
pub type VectorInstantiationInfo_27 = vector<
    InstantiationInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>,
    allocator<InstantiationInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>>,
>;

#[cfg(feature = "unittests")]
pub type VectorInstantiationInfo_28 = vector<
    InstantiationInfo<FunctionBodyDecoderTestTable64, AddressType>,
    allocator<InstantiationInfo<FunctionBodyDecoderTestTable64, AddressType>>,
>;

#[cfg(feature = "unittests")]
pub type VectorInstantiationInfo_29 = vector<
    InstantiationInfo<ParameterizedMemoryProtectionTestWithSignalHandling, TupleBoolBool>,
    allocator<InstantiationInfo<ParameterizedMemoryProtectionTestWithSignalHandling, TupleBoolBool>>,
>;

#[cfg(feature = "unittests")]
pub type VectorInstantiationInfo_30 = vector<
    InstantiationInfo<TrapHandlerTest, TrapHandlerStyle>,
    allocator<InstantiationInfo<TrapHandlerTest, TrapHandlerStyle>>,
>;

#[cfg(feature = "unittests")]
pub type VectorInstantiationInfo_31 = vector<
    InstantiationInfo<WasmUseCounterTest, CompileType>,
    allocator<InstantiationInfo<WasmUseCounterTest, CompileType>>,
>;

#[cfg(feature = "v8")]
pub type VectorArrayBuffer = vector<Global<ArrayBuffer>, allocator<Global<ArrayBuffer>>>;

#[cfg(feature = "testing")]
pub type VectorContextGlobal = vector<Global<Context>, allocator<Global<Context>>>;

#[cfg(feature = "unittests")]
pub type VectorFunction = vector<Global<Function>, allocator<Global<Function>>>;

#[cfg(feature = "unittests")]
pub type VectorModuleGlobal = vector<Global<Module>, allocator<Global<Module>>>;

#[cfg(feature = "v8")]
pub type VectorObjectGlobal = vector<Global<v8_object::Object>, allocator<Global<v8_object::Object>>>;

#[cfg(feature = "shell")]
pub type VectorSharedArrayBuffer = vector<Global<SharedArrayBuffer>, allocator<Global<SharedArrayBuffer>>>;

#[cfg(feature = "v8")]
pub type VectorStringGlobal = vector<Global<String>, allocator<Global<String>>>;

#[cfg(feature = "shell")]
pub type VectorWasmModuleObjectGlobal = vector<Global<WasmModuleObject>, allocator<Global<WasmModuleObject>>>;

#[cfg(feature = "v8")]
pub type VectorScriptGlobal = vector<Global<Script>, allocator<Global<Script>>>;

#[cfg(feature = "unittests")]
pub type VectorStringLocal = vector<Local<String>, allocator<Local<String>>>;

#[cfg(feature = "v8")]
pub type VectorValueLocal = vector<Local<v8_value::Value>, allocator<Local<v8_value::Value>>>;

#[cfg(feature = "unittests")]
pub type VectorObjectTracedReference =
    vector<TracedReference<v8_object::Object>, allocator<TracedReference<v8_object::Object>>>;

#[cfg(feature = "v8")]
pub type VectorOpIndex = vector<SmallVector<OpIndex, 2>, allocator<SmallVector<OpIndex, 2>>>;

pub type VectorI8UniqueArray = vector<UniqueArray<i8>, allocator<UniqueArray<i8>>>;

#[cfg(feature = "v8")]
pub type VectorI8Vector = vector<ConstVector<i8>, allocator<ConstVector<i8>>>;

#[cfg(feature = "v8")]
pub type VectorChunkedStreamChunk = vector<ChunkedStreamChunk<u8>, allocator<ChunkedStreamChunk<u8>>>;

#[cfg(feature = "v8")]
pub type VectorChunkedStreamChunk_2 = vector<ChunkedStreamChunk<u16>, allocator<ChunkedStreamChunk<u16>>>;

#[cfg(feature = "v8")]
pub type ProfileStackTrace = vector<CodeEntryAndPosition, allocator<CodeEntryAndPosition>>;

#[cfg(feature = "tests")]
pub type VectorCollectorChunk = vector<CollectorChunk<i8>, allocator<CollectorChunk<i8>>>;

#[cfg(feature = "unittests")]
pub type VectorCollectorChunk_2 = vector<CollectorChunk<i32>, allocator<CollectorChunk<i32>>>;

#[cfg(feature = "v8")]
pub type DeferredFinalizationJobDataList = vector<DeferredFinalizationJobData, allocator<DeferredFinalizationJobData>>;

#[cfg(feature = "v8")]
pub type VectorUnresolvedForwardRef = vector<UnresolvedForwardRef<Isolate>, allocator<UnresolvedForwardRef<Isolate>>>;

#[cfg(feature = "v8")]
pub type VectorUnresolvedForwardRef_2 =
    vector<UnresolvedForwardRef<LocalIsolate>, allocator<UnresolvedForwardRef<LocalIsolate>>>;

#[cfg(feature = "v8")]
pub type VectorAccessorInfo =
    vector<DirectHandleUnchecked<AccessorInfo>, allocator<DirectHandleUnchecked<AccessorInfo>>>;

#[cfg(feature = "v8")]
pub type VectorAccessorPairDirectHandleUnchecked =
    vector<DirectHandleUnchecked<AccessorPair>, allocator<DirectHandleUnchecked<AccessorPair>>>;

#[cfg(feature = "v8")]
pub type VectorBigInt = vector<DirectHandleUnchecked<BigInt>, allocator<DirectHandleUnchecked<BigInt>>>;

#[cfg(feature = "v8")]
pub type VectorExposedTrustedObject =
    vector<DirectHandleUnchecked<ExposedTrustedObject>, allocator<DirectHandleUnchecked<ExposedTrustedObject>>>;

#[cfg(feature = "v8")]
pub type VectorFeedbackCell =
    vector<DirectHandleUnchecked<FeedbackCell>, allocator<DirectHandleUnchecked<FeedbackCell>>>;

#[cfg(feature = "v8")]
pub type VectorFeedbackVector =
    vector<DirectHandleUnchecked<FeedbackVector>, allocator<DirectHandleUnchecked<FeedbackVector>>>;

#[cfg(feature = "cctest")]
pub type VectorFixedArrayDirectHandleUnchecked =
    vector<DirectHandleUnchecked<FixedArray>, allocator<DirectHandleUnchecked<FixedArray>>>;

#[cfg(feature = "v8")]
pub type VectorFunctionTemplateInfo =
    vector<DirectHandleUnchecked<FunctionTemplateInfo>, allocator<DirectHandleUnchecked<FunctionTemplateInfo>>>;

#[cfg(feature = "unittests")]
pub type VectorHeapNumberDirectHandleUnchecked =
    vector<DirectHandleUnchecked<HeapNumber>, allocator<DirectHandleUnchecked<HeapNumber>>>;

#[cfg(feature = "v8")]
pub type VectorHeapObjectDirectHandleUnchecked =
    vector<DirectHandleUnchecked<HeapObject>, allocator<DirectHandleUnchecked<HeapObject>>>;

#[cfg(feature = "v8")]
pub type VectorInstructionStream =
    vector<DirectHandleUnchecked<InstructionStream>, allocator<DirectHandleUnchecked<InstructionStream>>>;

#[cfg(feature = "v8")]
pub type VectorInterceptorInfo =
    vector<DirectHandleUnchecked<InterceptorInfo>, allocator<DirectHandleUnchecked<InterceptorInfo>>>;

#[cfg(feature = "v8")]
pub type VectorInternalizedString =
    vector<DirectHandleUnchecked<InternalizedString>, allocator<DirectHandleUnchecked<InternalizedString>>>;

#[cfg(feature = "testing")]
pub type VectorJSFunctionDirectHandleUnchecked =
    vector<DirectHandleUnchecked<JSFunction>, allocator<DirectHandleUnchecked<JSFunction>>>;

#[cfg(feature = "v8")]
pub type VectorJSMessageObject =
    vector<DirectHandleUnchecked<JSMessageObject>, allocator<DirectHandleUnchecked<JSMessageObject>>>;

#[cfg(feature = "unittests")]
pub type VectorJSObjectDirectHandleUnchecked =
    vector<DirectHandleUnchecked<JSObject>, allocator<DirectHandleUnchecked<JSObject>>>;

#[cfg(feature = "v8")]
pub type VectorJSPromise = vector<DirectHandleUnchecked<JSPromise>, allocator<DirectHandleUnchecked<JSPromise>>>;

#[cfg(feature = "v8")]
pub type VectorJSReceiver = vector<DirectHandleUnchecked<JSReceiver>, allocator<DirectHandleUnchecked<JSReceiver>>>;

#[cfg(feature = "v8")]
pub type VectorMapDirectHandleUnchecked = vector<DirectHandleUnchecked<Map>, allocator<DirectHandleUnchecked<Map>>>;

#[cfg(feature = "v8")]
pub type VectorObjectDirectHandleUnchecked =
    vector<DirectHandleUnchecked<Object>, allocator<DirectHandleUnchecked<Object>>>;

#[cfg(feature = "v8")]
pub type VectorScriptDirectHandleUnchecked =
    vector<DirectHandleUnchecked<script::Script>, allocator<DirectHandleUnchecked<script::Script>>>;

#[cfg(feature = "v8")]
pub type VectorSourceTextModule =
    vector<DirectHandleUnchecked<SourceTextModule>, allocator<DirectHandleUnchecked<SourceTextModule>>>;

#[cfg(feature = "v8")]
pub type VectorStringDirectHandleUnchecked = vector<
    DirectHandleUnchecked<crate::src::objects::string::String>,
    allocator<DirectHandleUnchecked<crate::src::objects::string::String>>,
>;

#[cfg(feature = "v8")]
pub type VectorWasmModuleObjectDirectHandleUnchecked = vector<
    DirectHandleUnchecked<wasm_objects::WasmModuleObject>,
    allocator<DirectHandleUnchecked<wasm_objects::WasmModuleObject>>,
>;

#[cfg(feature = "v8")]
pub type VectorWasmTagObject =
    vector<DirectHandleUnchecked<WasmTagObject>, allocator<DirectHandleUnchecked<WasmTagObject>>>;

#[cfg(feature = "v8")]
pub type FinalizeUnoptimizedCompilationDataList =
    vector<FinalizeUnoptimizedCompilationData, allocator<FinalizeUnoptimizedCompilationData>>;

#[cfg(feature = "v8")]
pub type VectorBytecodeArray = vector<Handle<BytecodeArray>, allocator<Handle<BytecodeArray>>>;

#[cfg(feature = "v8")]
pub type VectorCode = vector<Handle<Code>, allocator<Handle<Code>>>;

#[cfg(feature = "unittests")]
pub type VectorFixedArrayHandle = vector<Handle<FixedArray>, allocator<Handle<FixedArray>>>;

#[cfg(feature = "unittests")]
pub type VectorHeapNumberHandle = vector<Handle<HeapNumber>, allocator<Handle<HeapNumber>>>;

#[cfg(feature = "v8")]
pub type VectorHeapObjectHandle = vector<Handle<HeapObject>, allocator<Handle<HeapObject>>>;

#[cfg(feature = "unittests")]
pub type VectorJSArray = vector<Handle<JSArray>, allocator<Handle<JSArray>>>;

#[cfg(feature = "v8")]
pub type VectorJSFunctionHandle = vector<Handle<JSFunction>, allocator<Handle<JSFunction>>>;

#[cfg(feature = "v8")]
pub type VectorJSObjectHandle = vector<Handle<JSObject>, allocator<Handle<JSObject>>>;

#[cfg(feature = "v8")]
pub type VectorJSTypedArray = vector<Handle<JSTypedArray>, allocator<Handle<JSTypedArray>>>;

#[cfg(feature = "unittests")]
pub type VectorMapHandle = vector<Handle<Map>, allocator<Handle<Map>>>;

#[cfg(feature = "tests")]
pub type VectorNameHandle = vector<Handle<Name>, allocator<Handle<Name>>>;

#[cfg(feature = "v8")]
pub type VectorNativeContext = vector<Handle<NativeContext>, allocator<Handle<NativeContext>>>;

#[cfg(feature = "v8")]
pub type VectorObjectHandle = vector<Handle<Object>, allocator<Handle<Object>>>;

#[cfg(feature = "v8")]
pub type VectorPrototypeInfo = vector<Handle<PrototypeInfo>, allocator<Handle<PrototypeInfo>>>;

#[cfg(feature = "v8")]
pub type VectorScopeInfo = vector<Handle<ScopeInfo>, allocator<Handle<ScopeInfo>>>;

#[cfg(feature = "v8")]
pub type VectorScriptHandle = vector<Handle<script::Script>, allocator<Handle<script::Script>>>;

#[cfg(feature = "v8")]
pub type VectorSharedFunctionInfoHandle = vector<Handle<SharedFunctionInfo>, allocator<Handle<SharedFunctionInfo>>>;

#[cfg(feature = "unittests")]
pub type VectorStringHandle =
    vector<Handle<crate::src::objects::string::String>, allocator<Handle<crate::src::objects::string::String>>>;

#[cfg(feature = "v8")]
pub type VectorJSObjectUnion = vector<Handle<UnionCppGCManagedBase>, allocator<Handle<UnionCppGCManagedBase>>>;

#[cfg(feature = "unittests")]
pub type VectorWasmExportedFunction = vector<Handle<WasmExportedFunction>, allocator<Handle<WasmExportedFunction>>>;

#[cfg(feature = "v8")]
pub type VectorJsonContinuation = vector<JsonContinuation<u8>, allocator<JsonContinuation<u8>>>;

#[cfg(feature = "v8")]
pub type VectorJsonContinuation_2 = vector<JsonContinuation<u16>, allocator<JsonContinuation<u16>>>;

#[cfg(feature = "v8")]
pub type VectorArray = vector<LocalUnchecked<Array>, allocator<LocalUnchecked<Array>>>;

#[cfg(feature = "v8")]
pub type VectorContextLocalUnchecked = vector<LocalUnchecked<Context>, allocator<LocalUnchecked<Context>>>;

#[cfg(feature = "unittests")]
pub type VectorFixedArrayLocalUnchecked =
    vector<LocalUnchecked<v8_data::FixedArray>, allocator<LocalUnchecked<v8_data::FixedArray>>>;

#[cfg(feature = "v8")]
pub type VectorMessage = vector<LocalUnchecked<Message>, allocator<LocalUnchecked<Message>>>;

#[cfg(feature = "v8")]
pub type VectorModuleLocalUnchecked = vector<LocalUnchecked<Module>, allocator<LocalUnchecked<Module>>>;

#[cfg(feature = "v8")]
pub type VectorNameLocalUnchecked =
    vector<LocalUnchecked<v8_primitive::Name>, allocator<LocalUnchecked<v8_primitive::Name>>>;

#[cfg(feature = "v8")]
pub type VectorObjectLocalUnchecked =
    vector<LocalUnchecked<v8_object::Object>, allocator<LocalUnchecked<v8_object::Object>>>;

#[cfg(feature = "v8")]
pub type VectorValueLocalUnchecked =
    vector<LocalUnchecked<v8_value::Value>, allocator<LocalUnchecked<v8_value::Value>>>;

#[cfg(feature = "v8")]
pub type VectorDeclarationParsingResultDeclaration = vector<
    DeclarationParsingResultDeclaration<Parser, *mut ast::Expression>,
    allocator<DeclarationParsingResultDeclaration<Parser, *mut ast::Expression>>,
>;

#[cfg(feature = "v8")]
pub type VectorDeclarationParsingResultDeclaration_2 =
    vector<DeclarationParsingResultDeclaration<PreParser>, allocator<DeclarationParsingResultDeclaration<PreParser>>>;

#[cfg(feature = "v8")]
pub type PinnedObjects = vector<PinnedObjectEntry, allocator<PinnedObjectEntry>>;

#[cfg(feature = "v8")]
pub type VectorSegmentedTableSegment = vector<
    SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>,
    allocator<SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>>,
>;

#[cfg(feature = "v8")]
pub type VectorSegmentedTableSegment_2 = vector<
    SegmentedTableSegment<ExternalPointerTableEntry, 536870912>,
    allocator<SegmentedTableSegment<ExternalPointerTableEntry, 536870912>>,
>;

#[cfg(feature = "v8")]
pub type VectorSegmentedTableSegment_3 = vector<
    SegmentedTableSegment<JSDispatchEntry, 536870912>,
    allocator<SegmentedTableSegment<JSDispatchEntry, 536870912>>,
>;

#[cfg(feature = "v8")]
pub type VectorSegmentedTableSegment_4 = vector<
    SegmentedTableSegment<TrustedPointerTableEntry, 67108864>,
    allocator<SegmentedTableSegment<TrustedPointerTableEntry, 67108864>>,
>;

#[cfg(feature = "v8")]
pub type VectorContextTagged = vector<Tagged<contexts::Context>, allocator<Tagged<contexts::Context>>>;

#[cfg(feature = "unittests")]
pub type VectorFixedArrayTagged = vector<Tagged<FixedArray>, allocator<Tagged<FixedArray>>>;

#[cfg(feature = "v8")]
pub type VectorSharedFunctionInfoTagged = vector<Tagged<SharedFunctionInfo>, allocator<Tagged<SharedFunctionInfo>>>;

#[cfg(feature = "v8")]
pub type VectorWeakArrayList = vector<Tagged<WeakArrayList>, allocator<Tagged<WeakArrayList>>>;

#[cfg(feature = "v8")]
pub type VectorTaggedImpl = vector<
    TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>,
    allocator<TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>>,
>;

#[cfg(feature = "unittests")]
pub type VectorI32PersistentMap = vector<PersistentMapI32<i32>, allocator<PersistentMapI32<i32>>>;

#[cfg(feature = "unittests")]
pub type VectorStackEntry = vector<IteratorStackEntry<i32, i32>, allocator<IteratorStackEntry<i32, i32>>>;

#[cfg(feature = "v8")]
pub type VectorStackEntry_2 =
    vector<IteratorStackEntry<*mut ValueNode, Range>, allocator<IteratorStackEntry<*mut ValueNode, Range>>>;

#[cfg(feature = "v8")]
pub type VectorSubgraphBaseVariable = vector<
    *mut SubgraphBaseVariable<MaglevSubGraphBuilder, MaglevGraphBuilder>,
    allocator<*mut SubgraphBaseVariable<MaglevSubGraphBuilder, MaglevGraphBuilder>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorLocalLabel = vector<*mut Binding<LocalLabel>, allocator<*mut Binding<LocalLabel>>>;

#[cfg(feature = "torque_base")]
pub type GenericParameters = vector<GenericParameter, allocator<GenericParameter>>;

#[cfg(feature = "torque_base")]
pub type NameVector = vector<*mut Identifier, allocator<*mut Identifier>>;

#[cfg(feature = "torque_base")]
pub type LabelAndTypesVector = vector<LabelAndTypes, allocator<LabelAndTypes>>;

#[cfg(feature = "torque_base")]
pub type LabelDeclarationVector = vector<LabelDeclaration, allocator<LabelDeclaration>>;

#[cfg(feature = "torque_base")]
pub type JsonArray = vector<json::JsonValue, allocator<json::JsonValue>>;

#[cfg(feature = "v8")]
pub type GlobalTrace = vector<GlobalTraceEntry, allocator<GlobalTraceEntry>>;

#[cfg(feature = "v8")]
pub type MemoryTrace = vector<MemoryTraceEntry, allocator<MemoryTraceEntry>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_destroy_vector<_Tp, _Allocator, T> {
    pub __vec: *mut T,
    pub _of: PhantomData<(_Tp, _Allocator)>,
}

impl<_Tp: Copy, _Allocator: Copy, T: Copy> vector_destroy_vector<_Tp, _Allocator, T> {
    #[inline]
    pub unsafe fn new(__vec: *mut T) -> Self { Self { __vec, _of: PhantomData } }
}

impl<_Tp: Copy> vector_destroy_vector<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>> {
    #[inline]
    pub unsafe fn call_4(this: *mut Self) {
        if !__vector_layout::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout).is_null() {
            vector::clear((*this).__vec);
            allocator_traits::deallocate(
                __vector_layout::__alloc_mut(&raw mut (*(*this).__vec).__layout),
                __vector_layout::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout),
                vector::capacity((*this).__vec),
            );
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn call_5(this: *mut Self)
    where
        _Tp: Dtor<(), (), (), 0, 0, 0>,
    {
        if !__vector_layout::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout).is_null() {
            vector::<_Tp, allocator<_Tp>>::clear_2((*this).__vec);
            allocator_traits::deallocate(
                __vector_layout::__alloc_mut(&raw mut (*(*this).__vec).__layout),
                __vector_layout::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout),
                vector::capacity((*this).__vec),
            );
        }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout).is_null() {
            vector::clear((*this).__vec);
            allocator_traits::<allocator<_Tp>>::deallocate_allocator(
                __vector_layout::__alloc_mut(&raw mut (*(*this).__vec).__layout),
                __vector_layout::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout),
                vector::capacity((*this).__vec),
            );
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn call_2(this: *mut Self)
    where
        _Tp: Dtor<(), (), (), 0, 0, 0>,
    {
        if !__vector_layout::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout).is_null() {
            vector::<_Tp, allocator<_Tp>>::clear_5((*this).__vec);
            allocator_traits::<allocator<_Tp>>::deallocate_allocator(
                __vector_layout::__alloc_mut(&raw mut (*(*this).__vec).__layout),
                __vector_layout::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout),
                vector::capacity((*this).__vec),
            );
        }
    }
}

impl<_Tp: Copy, _Allocator: Copy> vector_destroy_vector<_Tp, _Allocator, vector_2<_Tp, _Allocator>> {
    #[inline]
    pub unsafe fn call(this: *mut Self)
    where
        _Allocator: Deallocate<_Tp>,
    {
        if !__vector_layout_2::__begin_ptr(&raw mut (*(*this).__vec).__layout).is_null() {
            vector_2::clear((*this).__vec);
            allocator_traits::<_Allocator>::deallocate::<_Tp>(
                __vector_layout_2::__alloc_mut(&raw mut (*(*this).__vec).__layout),
                __vector_layout_2::__begin_ptr(&raw mut (*(*this).__vec).__layout),
                vector_2::capacity((*this).__vec),
            );
        }
    }
}

impl<T: Copy>
    vector_destroy_vector<
        list<T, allocator<T>>,
        allocator<list<T, allocator<T>>>,
        vector<list<T, allocator<T>>, allocator<list<T, allocator<T>>>>,
    >
{
    #[inline]
    pub unsafe fn call_3(this: *mut Self) {
        if !__vector_layout::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout).is_null() {
            vector::<list<T, allocator<T>>, allocator<list<T, allocator<T>>>>::clear_3((*this).__vec);
            allocator_traits::deallocate(
                __vector_layout::__alloc_mut(&raw mut (*(*this).__vec).__layout),
                __vector_layout::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout),
                vector::capacity((*this).__vec),
            );
        }
    }
}

impl<T: Copy, U: Copy>
    vector_destroy_vector<pair<T, U>, allocator<pair<T, U>>, vector<pair<T, U>, allocator<pair<T, U>>>>
{
    #[inline]
    pub unsafe fn call_7(this: *mut Self)
    where
        U: Dtor<(), (), (), 0, 0, 0>,
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        if !__vector_layout::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout).is_null() {
            vector::<pair<T, U>, allocator<pair<T, U>>>::clear_4((*this).__vec);
            allocator_traits::deallocate(
                __vector_layout::__alloc_mut(&raw mut (*(*this).__vec).__layout),
                __vector_layout::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout),
                vector::capacity((*this).__vec),
            );
        }
    }

    #[inline]
    pub unsafe fn call_6(this: *mut Self)
    where
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        if !__vector_layout::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout).is_null() {
            vector::<pair<T, U>, allocator<pair<T, U>>>::clear_3((*this).__vec);
            allocator_traits::deallocate(
                __vector_layout::__alloc_mut(&raw mut (*(*this).__vec).__layout),
                __vector_layout::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout),
                vector::capacity((*this).__vec),
            );
        }
    }
}

impl<T: Copy>
    vector_destroy_vector<
        pair<string, T>,
        allocator<pair<string, T>>,
        vector<pair<string, T>, allocator<pair<string, T>>>,
    >
{
    #[inline]
    pub unsafe fn call_3(this: *mut Self)
    where
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        if !__vector_layout::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout).is_null() {
            vector::<pair<string, T>, allocator<pair<string, T>>>::clear_6((*this).__vec);
            allocator_traits::<allocator<pair<string, T>>>::deallocate_allocator(
                __vector_layout::__alloc_mut(&raw mut (*(*this).__vec).__layout),
                __vector_layout::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout),
                vector::capacity((*this).__vec),
            );
        }
    }
}

impl<T: Copy, U: Copy, V: Copy>
    vector_destroy_vector<tuple<T, U, V>, allocator<tuple<T, U, V>>, vector<tuple<T, U, V>, allocator<tuple<T, U, V>>>>
{
    #[inline]
    pub unsafe fn call_3(this: *mut Self)
    where
        V: Dtor<(), (), (), 0, 0, 0>,
        U: Dtor<(), (), (), 0, 0, 0>,
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        if !__vector_layout::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout).is_null() {
            vector::<tuple<T, U, V>, allocator<tuple<T, U, V>>>::clear_3((*this).__vec);
            allocator_traits::deallocate(
                __vector_layout::__alloc_mut(&raw mut (*(*this).__vec).__layout),
                __vector_layout::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout),
                vector::capacity((*this).__vec),
            );
        }
    }
}

impl<T: Copy>
    vector_destroy_vector<
        tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
        allocator<tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>>,
        vector<
            tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
            allocator<tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn call_6(this: *mut Self) {
        if !__vector_layout::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout).is_null() {
            vector::<
                tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
                allocator<tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>>,
            >::clear_4((*this).__vec);
            allocator_traits::deallocate(
                __vector_layout::__alloc_mut(&raw mut (*(*this).__vec).__layout),
                __vector_layout::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout),
                vector::capacity((*this).__vec),
            );
        }
    }
}

impl<T: Copy>
    vector_destroy_vector<
        unique_ptr<T, default_delete<T>>,
        allocator<unique_ptr<T, default_delete<T>>>,
        vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>,
    >
{
    #[inline]
    pub unsafe fn call_3(this: *mut Self)
    where
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        if !__vector_layout::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout).is_null() {
            vector::<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>::clear_3(
                (*this).__vec,
            );
            allocator_traits::deallocate(
                __vector_layout::__alloc_mut(&raw mut (*(*this).__vec).__layout),
                __vector_layout::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout),
                vector::capacity((*this).__vec),
            );
        }
    }

    #[inline]
    pub unsafe fn call_7(this: *mut Self) {
        if !__vector_layout::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout).is_null() {
            vector::<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>::clear_6(
                (*this).__vec,
            );
            allocator_traits::deallocate(
                __vector_layout::__alloc_mut(&raw mut (*(*this).__vec).__layout),
                __vector_layout::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout),
                vector::capacity((*this).__vec),
            );
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_8(this: *mut Self)
    where
        T: Destroy,
    {
        if !__vector_layout::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout).is_null() {
            vector::<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>::clear_7(
                (*this).__vec,
            );
            allocator_traits::deallocate(
                __vector_layout::__alloc_mut(&raw mut (*(*this).__vec).__layout),
                __vector_layout::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout),
                vector::capacity((*this).__vec),
            );
        }
    }

    #[inline]
    pub unsafe fn call_6(this: *mut Self)
    where
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        if !__vector_layout::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout).is_null() {
            vector::<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>::clear_4(
                (*this).__vec,
            );
            allocator_traits::<allocator<unique_ptr<T, default_delete<T>>>>::deallocate_allocator(
                __vector_layout::__alloc_mut(&raw mut (*(*this).__vec).__layout),
                __vector_layout::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout),
                vector::capacity((*this).__vec),
            );
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy>
    vector_destroy_vector<
        vector<T, allocator<T>>,
        allocator<vector<T, allocator<T>>>,
        vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
    >
{
    #[inline]
    pub unsafe fn call_3(this: *mut Self)
    where
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        if !__vector_layout::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout).is_null() {
            vector::<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>::clear_3((*this).__vec);
            allocator_traits::deallocate(
                __vector_layout::__alloc_mut(&raw mut (*(*this).__vec).__layout),
                __vector_layout::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout),
                vector::capacity((*this).__vec),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorConstructTransaction<_Tp, _Allocator, T> {
    pub __v: *mut T,
    pub __pos: *mut _Tp,
    pub __new_end: *const _Tp,
    pub _of: PhantomData<_Allocator>,
}

impl<_Tp: Copy, _Allocator: Copy> VectorConstructTransaction<_Tp, _Allocator, vector<_Tp, _Allocator>> {
    #[inline]
    pub unsafe fn new(__v: *mut vector<_Tp, _Allocator>, __n: usize) -> Self {
        let mut this = Self {
            __v,
            __pos: __vector_layout::__end_ptr_mut(&raw mut (*__v).__layout),
            __new_end: ptr::null(),
            _of: PhantomData,
        };
        this.__new_end = this.__pos.add(__n);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        __vector_layout::__set_bound_using_pointer(&raw mut (*(*this).__v).__layout, (*this).__pos);
    }
}

impl<_Tp: Copy, _Allocator: Copy> VectorConstructTransaction<_Tp, _Allocator, vector_2<_Tp, _Allocator>> {
    #[inline]
    pub unsafe fn new(__v: *mut vector_2<_Tp, _Allocator>, __n: usize) -> Self {
        let mut this = Self {
            __v,
            __pos: __vector_layout_2::__end_ptr(&raw mut (*__v).__layout),
            __new_end: ptr::null(),
            _of: PhantomData,
        };
        this.__new_end = this.__pos.add(__n);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        __vector_layout_2::__set_bound_using_pointer(&raw mut (*(*this).__v).__layout, (*this).__pos);
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusType) {
        VectorConstructTransactionElementOfImplCorpusType::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionStringPairString {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringPairString) {
        VectorConstructTransactionStringPairString::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionStringAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringAllocator) {
        VectorConstructTransactionStringAllocator::destroy(this)
    }
}

impl<_Tp: Copy> vector<_Tp, allocator<_Tp>> {
    ///
    /// [vector.cons], construct/copy/destroy
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout: __vector_layout::new(), _of: PhantomData } }

    #[inline]
    pub unsafe fn with_allocator(__a: allocator<_Tp>) -> Self {
        Self { __layout: __vector_layout::with_value(__a), _of: PhantomData }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn with_n(__n: usize) -> Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        allocator_traits<allocator<_Tp>>: memory::Construct<allocator<_Tp>, _Tp>,
    {
        let mut this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        let mut guard = rt::room::<
            __exception_guard_noexceptions<vector_destroy_vector<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>>,
        >();
        __make_exception_guard(
            &raw mut guard,
            vector_destroy_vector::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::new(&raw mut this),
        );
        if __n > 0 {
            Self::__vallocate(&raw mut this, __n);
            Self::__construct_at_end(&raw mut this, __n);
        }
        __exception_guard_noexceptions::__complete(&raw mut guard);
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn with_n_and_value_2(__n: usize, __x: *const _Tp) -> Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    {
        let mut this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        let mut guard = rt::room::<
            __exception_guard_noexceptions<vector_destroy_vector<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>>,
        >();
        __make_exception_guard(
            &raw mut guard,
            vector_destroy_vector::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::new(&raw mut this),
        );
        if __n > 0 {
            Self::__vallocate(&raw mut this, __n);
            Self::__construct_at_end_with_value(&raw mut this, __n, __x);
        }
        __exception_guard_noexceptions::__complete(&raw mut guard);
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn with_first_first_3<_ForwardIterator: Copy, T: Copy>(
        __first: _ForwardIterator,
        __last: _ForwardIterator,
    ) -> Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _ForwardIterator: NeWithValue<T> + Inc_2 + UnwrapRange<_ForwardIterator>,
        *mut allocator<_Tp>: UninitializedAllocatorCopyImpl<_ForwardIterator, _Tp, *mut _Tp>,
    {
        let mut this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        let n = distance_4::<_, T>(__first, __last) as usize;
        Self::__init_with_size::<_ForwardIterator, _ForwardIterator>(&raw mut this, __first, __last, n);
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn with_first_first<_ForwardIterator: Copy, T: Copy>(
        __first: _ForwardIterator,
        __last: _ForwardIterator,
    ) -> Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _ForwardIterator: Distance + UnwrapRange<T>,
        T: UnwrapRange<T> + CopyTrivialImpl<_Tp>,
        __unwrap_iter_impl<T>: Rewrap<T, T>,
    {
        let mut this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        let n = <_ForwardIterator as Distance>::distance(__first, __last) as usize;
        Self::__init_with_size_2::<_ForwardIterator, T>(&raw mut this, __first, __last, n);
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn with_first_first_2<_ForwardIterator: Copy, T: Copy>(
        __first: _ForwardIterator,
        __last: _ForwardIterator,
    ) -> Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _ForwardIterator: Distance + UnwrapRange<T>,
        *mut allocator<_Tp>: UninitializedAllocatorCopyImpl<T, _Tp, *mut _Tp>,
    {
        let mut this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        let n = <_ForwardIterator as Distance>::distance(__first, __last) as usize;
        Self::__init_with_size::<_ForwardIterator, T>(&raw mut this, __first, __last, n);
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn with_first_first_2_raw_hash_set_iterators(
        __first: raw_hash_set_iterator<FlatHashSetPolicy<_Tp>, _Tp>,
        __last: raw_hash_set_iterator<FlatHashSetPolicy<_Tp>, _Tp>,
    ) -> Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    {
        let mut this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        let n = distance_3(__first, __last) as usize;
        Self::__init_with_size(&raw mut this, __first, __last, n);
        this
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with_first_first_ptr<const N: usize>(__first: *const _Tp, __last: *const _Tp) -> Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    {
        let mut this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        let n = distance(__first, __last) as usize;
        Self::__init_with_size_ptr::<N>(&raw mut this, __first, __last, n);
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        _Tp: Dtor<(), (), (), 0, 0, 0>,
    {
        vector_destroy_vector::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::call_5(
            &mut vector_destroy_vector::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::new(this),
        );
    }

    #[inline]
    pub unsafe fn destroy_3(this: *mut Self) {
        vector_destroy_vector::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::call(&mut vector_destroy_vector::<
            _Tp,
            allocator<_Tp>,
            vector<_Tp, allocator<_Tp>>,
        >::new(this));
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn destroy_4(this: *mut Self)
    where
        _Tp: Dtor<(), (), (), 0, 0, 0>,
    {
        vector_destroy_vector::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::call_2(
            &mut vector_destroy_vector::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::new(this),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn new_copy(__x: *const Self) -> Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    {
        let mut this = Self {
            __layout: __vector_layout::with_allocator(allocator_traits::select_on_container_copy_construction(
                *__vector_layout::__alloc(&raw const (*__x).__layout),
            )),
            _of: PhantomData,
        };
        Self::__init_with_size_2(
            &raw mut this,
            __vector_layout::__begin_ptr(&raw const (*__x).__layout),
            __vector_layout::__end_ptr(&raw const (*__x).__layout),
            Self::size(__x),
        );
        this
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn new_copy_2(__x: *const Self) -> Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        __exception_guard_exceptions<vector_destroy_vector<_Tp, allocator<_Tp>, Self>>: rt::Destroy,
    {
        let mut this = Self {
            __layout: __vector_layout::with_allocator(allocator_traits::select_on_container_copy_construction(
                *__vector_layout::__alloc(&raw const (*__x).__layout),
            )),
            _of: PhantomData,
        };
        Self::__init_with_size_3::<*const _Tp>(
            &raw mut this,
            __vector_layout::__begin_ptr(&raw const (*__x).__layout),
            __vector_layout::__end_ptr(&raw const (*__x).__layout),
            Self::size(__x),
        );
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn new_copy_vector(__x: *const Self) -> Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _Tp: NewWithZone<*const _Tp, (), false, (), (), false>,
    {
        let mut this = Self {
            __layout: __vector_layout::with_allocator(allocator_traits::select_on_container_copy_construction(
                *__vector_layout::__alloc(&raw const (*__x).__layout),
            )),
            _of: PhantomData,
        };
        Self::__init_with_size(
            &raw mut this,
            __vector_layout::__begin_ptr(&raw const (*__x).__layout),
            __vector_layout::__end_ptr(&raw const (*__x).__layout),
            Self::size(__x),
        );
        this
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new_copy_vector_4(__x: *const Self) -> Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _Tp: Ctor<*const _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        let mut this = Self {
            __layout: __vector_layout::with_allocator(allocator_traits::select_on_container_copy_construction(
                *__vector_layout::__alloc(&raw const (*__x).__layout),
            )),
            _of: PhantomData,
        };
        Self::__init_with_size_ptr_4(
            &raw mut this,
            __vector_layout::__begin_ptr(&raw const (*__x).__layout),
            __vector_layout::__end_ptr(&raw const (*__x).__layout),
            Self::size(__x),
        );
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn new_copy_vector_2<const N: usize>(__x: *const Self) -> Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    {
        let mut this = Self {
            __layout: __vector_layout::with_allocator(allocator_traits::select_on_container_copy_construction(
                *__vector_layout::__alloc(&raw const (*__x).__layout),
            )),
            _of: PhantomData,
        };
        Self::__init_with_size_ptr::<N>(
            &raw mut this,
            __vector_layout::__begin_ptr(&raw const (*__x).__layout),
            __vector_layout::__end_ptr(&raw const (*__x).__layout),
            Self::size(__x),
        );
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn new_copy_vector_6(__x: *const Self) -> Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    {
        let mut this = Self {
            __layout: __vector_layout::with_allocator(allocator_traits::select_on_container_copy_construction(
                *__vector_layout::__alloc(&raw const (*__x).__layout),
            )),
            _of: PhantomData,
        };
        Self::__init_with_size_ptr_3(
            &raw mut this,
            __vector_layout::__begin_ptr(&raw const (*__x).__layout),
            __vector_layout::__end_ptr(&raw const (*__x).__layout),
            Self::size(__x),
        );
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn new_copy_vector_3(__x: *const Self) -> Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    {
        let mut this = Self {
            __layout: __vector_layout::with_allocator(allocator_traits::select_on_container_copy_construction(
                *__vector_layout::__alloc(&raw const (*__x).__layout),
            )),
            _of: PhantomData,
        };
        Self::__init_with_size_ptr_2(
            &raw mut this,
            __vector_layout::__begin_ptr(&raw const (*__x).__layout),
            __vector_layout::__end_ptr(&raw const (*__x).__layout),
            Self::size(__x),
        );
        this
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn new_copy_3(__x: *const Self) -> Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<_Tp>, *mut _Tp>>: rt::Destroy,
        __exception_guard_exceptions<vector_destroy_vector<_Tp, allocator<_Tp>, Self>>: rt::Destroy,
        _Tp: NewWithZone<*const _Tp, (), false, (), (), false>,
    {
        let mut this = Self {
            __layout: __vector_layout::with_allocator(allocator_traits::select_on_container_copy_construction(
                *__vector_layout::__alloc(&raw const (*__x).__layout),
            )),
            _of: PhantomData,
        };
        Self::__init_with_size_4::<*const _Tp>(
            &raw mut this,
            __vector_layout::__begin_ptr(&raw const (*__x).__layout),
            __vector_layout::__end_ptr(&raw const (*__x).__layout),
            Self::size(__x),
        );
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn from_initializer_list_initializer_list(__il: initializer_list<_Tp>) -> Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _Tp: NewWithZone<*const _Tp, (), false, (), (), false>,
    {
        let mut this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        Self::__init_with_size(&raw mut this, __il.begin(), __il.end(), __il.size());
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn from_initializer_list(__il: initializer_list<_Tp>) -> Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    {
        let mut this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        Self::__init_with_size_2(&raw mut this, __il.begin(), __il.end(), __il.size());
        this
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn from_initializer_list_ptr(__il: initializer_list<_Tp>) -> Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        __exception_guard_exceptions<vector_destroy_vector<_Tp, allocator<_Tp>, Self>>: rt::Destroy,
    {
        let mut this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        Self::__init_with_size_3::<*const _Tp>(&raw mut this, __il.begin(), __il.end(), __il.size());
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn from_initializer_list_initializer_list_3(__il: initializer_list<_Tp>) -> Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    {
        let mut this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        Self::__init_with_size_ptr_2(&raw mut this, __il.begin(), __il.end(), __il.size());
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn from_initializer_list_initializer_list_4(__il: initializer_list<_Tp>) -> Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    {
        let mut this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        Self::__init_with_size_ptr_3(&raw mut this, __il.begin(), __il.end(), __il.size());
        this
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn from_initializer_list_initializer_list_2(__il: initializer_list<_Tp>) -> Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<_Tp>, *mut _Tp>>: rt::Destroy,
        __exception_guard_exceptions<vector_destroy_vector<_Tp, allocator<_Tp>, Self>>: rt::Destroy,
        _Tp: NewWithZone<*const _Tp, (), false, (), (), false>,
    {
        let mut this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        Self::__init_with_size_4::<*const _Tp>(&raw mut this, __il.begin(), __il.end(), __il.size());
        this
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn assign_initializer_list_initializer_list(this: *mut Self, __il: initializer_list<_Tp>) -> *mut Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    {
        Self::assign_first_ptr(this, __il.begin(), __il.end());
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn assign_initializer_list(this: *mut Self, __il: initializer_list<_Tp>) -> *mut Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    {
        Self::assign_first(this, __il.begin(), __il.end());
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn assign_initializer_list_initializer_list_2(this: *mut Self, __il: initializer_list<_Tp>) -> *mut Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _Tp: OpAssign<*const _Tp, (), (), ()>
            + Dtor<(), (), (), 0, 0, 0>
            + NewWithZone<*const _Tp, (), false, (), (), false>,
    {
        Self::assign_first_ptr_2(this, __il.begin(), __il.end());
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn assign_move_move(this: *mut Self, __x: *mut Self) -> *mut Self
    where
        _Tp: Dtor<(), (), (), 0, 0, 0>,
    {
        Self::__move_assign_ref(this, __x, rt::zeroed!(false_type));
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, __x: *mut Self) -> *mut Self {
        Self::__move_assign(this, __x, rt::zeroed!(false_type));
        this
    }

    #[inline]
    pub unsafe fn assign_move_move_2(this: *mut Self, __x: *mut Self) -> *mut Self {
        Self::__move_assign_ref_2(this, __x, rt::zeroed!(false_type));
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn assign_move_vector(this: *mut Self, __x: *mut Self) -> *mut Self
    where
        _Tp: Dtor<(), (), (), 0, 0, 0>,
    {
        Self::__move_assign_vector(this, __x, rt::zeroed!(false_type));
        this
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn assign_first_ptr(this: *mut Self, __first: *const _Tp, __last: *const _Tp)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    {
        Self::__assign_with_size_ptr(this, __first, __last, distance(__first, __last));
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn assign_first<_ForwardIterator: Copy, T: Copy>(
        this: *mut Self,
        __first: _ForwardIterator,
        __last: _ForwardIterator,
    ) where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _ForwardIterator: CopyN<*mut _Tp> + UnwrapRange<T> + Distance,
        T: CopyTrivialImpl<_Tp> + UnwrapRange<T>,
        __unwrap_iter_impl<_ForwardIterator>: Rewrap<_ForwardIterator, T>,
        __unwrap_iter_impl<T>: Rewrap<T, T>,
    {
        Self::__assign_with_size::<_ForwardIterator, T>(
            this,
            __first,
            __last,
            <_ForwardIterator as Distance>::distance(__first, __last),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn assign_first_ptr_2(this: *mut Self, __first: *const _Tp, __last: *const _Tp)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _Tp: OpAssign<*const _Tp, (), (), ()>
            + Dtor<(), (), (), 0, 0, 0>
            + NewWithZone<*const _Tp, (), false, (), (), false>,
    {
        Self::__assign_with_size_ptr_2(this, __first, __last, distance(__first, __last));
    }

    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn assign_first_ptr_3<const N: usize>(this: *mut Self, __first: *const _Tp, __last: *const _Tp)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    {
        Self::__assign_with_size_ptr_3::<N>(this, __first, __last, distance(__first, __last));
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn assign_first_ptr_4(this: *mut Self, __first: *const _Tp, __last: *const _Tp)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _Tp: OpAssign<*const _Tp, (), (), ()>,
    {
        Self::__assign_with_size_ptr_4(this, __first, __last, distance(__first, __last));
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn assign_first_ptr_5(this: *mut Self, __first: *const _Tp, __last: *const _Tp)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<_Tp>, *mut _Tp>>: rt::Destroy,
        _Tp: OpAssign<*const _Tp, (), (), ()>
            + NewWithZone<*const _Tp, (), false, (), (), false>
            + Dtor<(), (), (), 0, 0, 0>,
    {
        Self::__assign_with_size_ptr_5(this, __first, __last, distance(__first, __last));
    }

    ///
    /// Iterators
    #[inline]
    pub unsafe fn begin_mut(this: *mut Self) -> __wrap_iter<*mut _Tp> {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption::<*mut _Tp>(__vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)),
        )
    }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> __wrap_iter<*const _Tp> {
        Self::__make_iter_value(
            this,
            Self::__add_alignment_assumption::<*const _Tp>(__vector_layout::__begin_ptr(&raw const (*this).__layout)),
        )
    }

    #[inline]
    pub unsafe fn end_mut(this: *mut Self) -> __wrap_iter<*mut _Tp> {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption::<*mut _Tp>(__vector_layout::__end_ptr_mut(&raw mut (*this).__layout)),
        )
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> __wrap_iter<*const _Tp> {
        Self::__make_iter_value(
            this,
            Self::__add_alignment_assumption::<*const _Tp>(__vector_layout::__end_ptr(&raw const (*this).__layout)),
        )
    }

    #[inline]
    pub unsafe fn rbegin_mut(this: *mut Self) -> reverse_iterator<__wrap_iter<*mut _Tp>> {
        reverse_iterator::<__wrap_iter<*mut _Tp>>::new(Self::end_mut(this))
    }

    #[inline]
    pub unsafe fn rbegin(this: *const Self) -> reverse_iterator<__wrap_iter<*const _Tp>> {
        reverse_iterator::<__wrap_iter<*const _Tp>>::new(Self::end(this))
    }

    #[inline]
    pub unsafe fn rend_mut(this: *mut Self) -> reverse_iterator<__wrap_iter<*mut _Tp>> {
        reverse_iterator::<__wrap_iter<*mut _Tp>>::new(Self::begin_mut(this))
    }

    #[inline]
    pub unsafe fn rend(this: *const Self) -> reverse_iterator<__wrap_iter<*const _Tp>> {
        reverse_iterator::<__wrap_iter<*const _Tp>>::new(Self::begin(this))
    }

    #[inline]
    pub unsafe fn cbegin(this: *const Self) -> __wrap_iter<*const _Tp> { Self::begin(this) }

    #[inline]
    pub unsafe fn cend(this: *const Self) -> __wrap_iter<*const _Tp> { Self::end(this) }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __vector_layout::__empty(&raw const (*this).__layout) }

    #[inline]
    pub unsafe fn index(this: *const Self, __n: usize) -> *const _Tp {
        rt::check!(
            __n < Self::size(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"vector.h:420: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __vector_layout::__begin_ptr(&raw const (*this).__layout).add(__n)
    }

    #[inline]
    pub unsafe fn at_mut(this: *mut Self, __n: usize) -> *mut _Tp {
        if __n >= Self::size(this) {
            Self::__throw_out_of_range();
        }
        __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout).add(__n)
    }

    #[inline]
    pub unsafe fn at_mut_usize(this: *mut Self, __n: usize) -> *mut _Tp {
        if __n >= Self::size(this) {
            Self::__throw_out_of_range_2();
        }
        __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout).add(__n)
    }

    #[inline]
    pub unsafe fn at_usize(this: *const Self, __n: usize) -> *const _Tp {
        if __n >= Self::size(this) {
            Self::__throw_out_of_range_2();
        }
        __vector_layout::__begin_ptr(&raw const (*this).__layout).add(__n)
    }

    #[inline]
    pub unsafe fn at(this: *const Self, __n: usize) -> *const _Tp {
        if __n >= Self::size(this) {
            Self::__throw_out_of_range();
        }
        __vector_layout::__begin_ptr(&raw const (*this).__layout).add(__n)
    }

    #[inline]
    pub unsafe fn front_mut(this: *mut Self) -> *mut _Tp {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"vector.h:435: libc++ Hardening assertion !empty() failed: front() called on an empty vector\n"
                    .as_ptr()
            )
        );
        __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)
    }

    #[inline]
    pub unsafe fn front(this: *const Self) -> *const _Tp {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"vector.h:439: libc++ Hardening assertion !empty() failed: front() called on an empty vector\n"
                    .as_ptr()
            )
        );
        __vector_layout::__begin_ptr(&raw const (*this).__layout)
    }

    #[inline]
    pub unsafe fn back_mut(this: *mut Self) -> *mut _Tp {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end_mut(this).index(-1)
    }

    #[inline]
    pub unsafe fn back(this: *const Self) -> *const _Tp {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"vector.h:447: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).index(-1)
    }

    ///
    /// [vector.data], data access
    #[inline]
    pub unsafe fn data_mut(this: *mut Self) -> *mut _Tp { __vector_layout::__data_mut(&raw mut (*this).__layout) }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const _Tp { __vector_layout::__data(&raw const (*this).__layout) }

    ///
    /// [vector.modifiers], modifiers
    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn push_back_copy_2(this: *mut Self, __x: *const _Tp)
    where
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: Dtor<(), (), (), 0, 0, 0>
            + Ctor<*const _Tp, 0, (), (), (), (), (), (), (), (), (), ()>
            + Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        Self::emplace_back_with_arg_3::<*const _Tp>(this, __x);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn push_back_copy_3(this: *mut Self, __x: *const _Tp)
    where
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: Dtor<(), (), (), 0, 0, 0>
            + NewWithZone<*const _Tp, (), false, (), (), false>
            + NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        Self::emplace_back_with_arg_4::<*const _Tp>(this, __x);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn push_back_copy(this: *mut Self, __x: _Tp)
    where
        __split_buffer<_Tp>: rt::Destroy,
    {
        Self::emplace_back_with_arg_2(this, __x);
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn push_back_copy_4(this: *mut Self, __x: _Tp)
    where
        __split_buffer<_Tp>: rt::Destroy,
    {
        Self::emplace_back_with_arg_11(this, __x);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn push_back_copy_5(this: *mut Self, __x: *const _Tp)
    where
        __split_buffer<_Tp>: rt::Destroy,
    {
        Self::emplace_back_with_arg_8(this, __x);
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn push_back_copy_8(this: *mut Self, __x: *const _Tp)
    where
        __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<_Tp>, *mut _Tp>>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: NewWithZone<*const _Tp, (), false, (), (), false>
            + NewWithZone<*mut _Tp, (), false, (), (), false>
            + Dtor<(), (), (), 0, 0, 0>,
    {
        Self::emplace_back_with_arg_12::<*const _Tp>(this, __x);
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn push_back_copy_6(this: *mut Self, __x: *const _Tp)
    where
        __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<_Tp>, *mut _Tp>>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: Ctor<*const _Tp, 0, (), (), (), (), (), (), (), (), (), ()>
            + Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>
            + Dtor<(), (), (), 0, 0, 0>,
    {
        Self::emplace_back_with_arg_13::<*const _Tp>(this, __x);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: _Tp)
    where
        __split_buffer<_Tp>: rt::Destroy,
    {
        Self::emplace_back_with_arg_2(this, __x);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn push_back_move_3(this: *mut Self, __x: *mut _Tp)
    where
        __split_buffer<_Tp>: rt::Destroy,
    {
        Self::emplace_back_4(this, __x);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn push_back_move_2(this: *mut Self, __x: *mut _Tp)
    where
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: Dtor<(), (), (), 0, 0, 0> + Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        Self::emplace_back_with_arg_3::<*mut _Tp>(this, __x);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn push_back_move_5(this: *mut Self, __x: *mut _Tp)
    where
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: Dtor<(), (), (), 0, 0, 0> + NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        Self::emplace_back_with_arg_4::<*mut _Tp>(this, __x);
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn push_back_move_6(this: *mut Self, __x: _Tp)
    where
        __split_buffer<_Tp>: rt::Destroy,
    {
        Self::emplace_back_with_arg_11(this, __x);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn push_back_move(this: *mut Self, __x: *mut _Tp)
    where
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        Self::emplace_back_with_arg::<*mut _Tp>(this, __x);
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn push_back_move_4(this: *mut Self, __x: *mut _Tp)
    where
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        Self::emplace_back_with_arg_10::<*mut _Tp>(this, __x);
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn push_back_move_9(this: *mut Self, __x: *mut _Tp)
    where
        __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<_Tp>, *mut _Tp>>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()> + Dtor<(), (), (), 0, 0, 0>,
    {
        Self::emplace_back_with_arg_13::<*mut _Tp>(this, __x);
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn push_back_move_7(this: *mut Self, __x: *mut _Tp)
    where
        __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<_Tp>, *mut _Tp>>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: NewWithZone<*mut _Tp, (), false, (), (), false> + Dtor<(), (), (), 0, 0, 0>,
    {
        Self::emplace_back_with_arg_12::<*mut _Tp>(this, __x);
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn push_back_move_8(this: *mut Self, __x: *mut _Tp)
    where
        __split_buffer<_Tp>: rt::Destroy,
    {
        Self::emplace_back_7(this, __x);
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_ptr(this: *mut Self, __args: *mut _Tp)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    {
        rt::scoped!(VectorConstructTransaction<_Tp, allocator<_Tp>, Self>, tx = VectorConstructTransaction::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::new(this, 1));
        allocator_traits::construct_with_arg_allocator(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            tx.__pos,
            *__args,
        );
        tx.__pos = tx.__pos.add(1);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_2(this: *mut Self, __args: *const _Tp)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    {
        rt::scoped!(VectorConstructTransaction<_Tp, allocator<_Tp>, Self>, tx = VectorConstructTransaction::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::new(this, 1));
        allocator_traits::<allocator<_Tp>>::construct_with_arg_ref(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            tx.__pos,
            *__args,
        );
        tx.__pos = tx.__pos.add(1);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_move_2(this: *mut Self, __args: *mut _Tp)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    {
        rt::scoped!(VectorConstructTransaction<_Tp, allocator<_Tp>, Self>, tx = VectorConstructTransaction::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::new(this, 1));
        allocator_traits::<allocator<_Tp>>::construct_with_arg_ref(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            tx.__pos,
            *__args,
        );
        tx.__pos = tx.__pos.add(1);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_move(this: *mut Self, __args: *mut _Tp)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    {
        rt::scoped!(VectorConstructTransaction<_Tp, allocator<_Tp>, Self>, tx = VectorConstructTransaction::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::new(this, 1));
        allocator_traits::<allocator<_Tp>>::construct_with_arg_ref_2(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            tx.__pos,
            __args,
        );
        tx.__pos = tx.__pos.add(1);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity(this: *mut Self, __args: *mut _Tp)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _Tp: NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        rt::scoped!(VectorConstructTransaction<_Tp, allocator<_Tp>, Self>, tx = VectorConstructTransaction::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::new(this, 1));
        allocator_traits::construct_with_arg::<_, _, (), false, (), (), false>(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            tx.__pos,
            __args,
        );
        tx.__pos = tx.__pos.add(1);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_move_3(this: *mut Self, __args: *mut _Tp)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _Tp: Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        rt::scoped!(VectorConstructTransaction<_Tp, allocator<_Tp>, Self>, tx = VectorConstructTransaction::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::new(this, 1));
        allocator_traits::<allocator<_Tp>>::construct_with_arg_ref_3::<_, _, _, 0>(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            tx.__pos,
            __args,
        );
        tx.__pos = tx.__pos.add(1);
    }

    #[inline]
    pub unsafe fn pop_back(this: *mut Self) {
        rt::check!(!Self::empty(this), __libcpp_verbose_abort(c"%s".as_ptr(), c"vector.h:504: libc++ Hardening assertion !empty() failed: vector::pop_back called on an empty vector\n".as_ptr()));
        __vector_layout::__change_size(&raw mut (*this).__layout, -1);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn pop_back_2(this: *mut Self)
    where
        _Tp: Dtor<(), (), (), 0, 0, 0>,
    {
        rt::check!(!Self::empty(this), __libcpp_verbose_abort(c"%s".as_ptr(), c"vector.h:504: libc++ Hardening assertion !empty() failed: vector::pop_back called on an empty vector\n".as_ptr()));
        allocator_traits::<allocator<_Tp>>::destroy::<_Tp, (), (), 0>(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1),
        );
        __vector_layout::__change_size(&raw mut (*this).__layout, -1);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn insert_copy(
        this: *mut Self,
        __position: __wrap_iter<*const _Tp>,
        __x: *const _Tp,
    ) -> __wrap_iter<*mut _Tp>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
    {
        Self::emplace::<__split_buffer<_Tp>>(this, __position, __x)
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn insert_ptr(
        this: *mut Self,
        __position: __wrap_iter<*const _Tp>,
        __x: *mut _Tp,
    ) -> __wrap_iter<*mut _Tp>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
    {
        Self::emplace_ptr(this, __position, __x)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn insert(this: *mut Self, __position: __wrap_iter<*const _Tp>, __x: *mut _Tp) -> __wrap_iter<*mut _Tp>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
    {
        Self::emplace_move(this, __position, __x)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn insert_wrap_iter_3<const N: usize>(
        this: *mut Self,
        __position: __wrap_iter<*const _Tp>,
        __x: *mut _Tp,
    ) -> __wrap_iter<*mut _Tp>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: OpAssign<*mut _Tp, (), (), ()>,
    {
        Self::emplace_wrap_iter_2::<N>(this, __position, __x)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn insert_wrap_iter(
        this: *mut Self,
        __position: __wrap_iter<*const _Tp>,
        __x: *mut _Tp,
    ) -> __wrap_iter<*mut _Tp>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        __temp_value<_Tp>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
        _Tp: OpAssign<*mut _Tp, (), (), ()>
            + Dtor<(), (), (), 0, 0, 0>
            + NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        Self::emplace_wrap_iter(this, __position, __x)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn insert_wrap_iter_2(
        this: *mut Self,
        __position: __wrap_iter<*const _Tp>,
        __x: *mut _Tp,
    ) -> __wrap_iter<*mut _Tp>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        __temp_value<_Tp>: rt::Destroy,
        _Tp: OpAssign<*mut _Tp, (), (), ()>
            + Dtor<(), (), (), 0, 0, 0>
            + Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        Self::emplace_wrap_iter_3(this, __position, __x)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn insert_copy_with_last_wrap_iter_2<_ForwardIterator: Copy>(
        this: *mut Self,
        __position: __wrap_iter<*const _Tp>,
        __first: _ForwardIterator,
        __last: _ForwardIterator,
    ) -> __wrap_iter<*mut _Tp>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy + ConstructAtEndWithSizeI8<_ForwardIterator>,
        *mut _ForwardIterator: Advance,
        _ForwardIterator: UnwrapRange<*mut i8> + Distance,
        *mut allocator<_Tp>: UninitializedAllocatorCopyImpl<*mut i8, _Tp, *mut _Tp>,
        Self: InsertAssignNUnchecked<_ForwardIterator, _Tp>,
    {
        Self::__insert_with_size_wrap_iter::<_ForwardIterator>(
            this,
            __position,
            __first,
            __last,
            <_ForwardIterator as Distance>::distance(__first, __last),
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn insert_copy_with_last_wrap_iter(
        this: *mut Self,
        __position: __wrap_iter<*const _Tp>,
        __first: *const _Tp,
        __last: *const _Tp,
    ) -> __wrap_iter<*mut _Tp>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
    {
        Self::__insert_with_size(this, __position, __first, __last, distance(__first, __last))
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn insert_copy_with_last(
        this: *mut Self,
        __position: __wrap_iter<*const _Tp>,
        __first: __wrap_iter<*mut _Tp>,
        __last: __wrap_iter<*mut _Tp>,
    ) -> __wrap_iter<*mut _Tp>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
    {
        Self::__insert_with_size(this, __position, __first, __last, distance_2(__first, __last))
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn insert_copy_with_last_ptr_2(
        this: *mut Self,
        __position: __wrap_iter<*const _Tp>,
        __first: __wrap_iter<*const _Tp>,
        __last: __wrap_iter<*const _Tp>,
    ) -> __wrap_iter<*mut _Tp>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: OpAssign<*mut _Tp, (), (), ()>
            + OpAssign<*const _Tp, (), (), ()>
            + Dtor<(), (), (), 0, 0, 0>
            + NewWithZone<*const _Tp, (), false, (), (), false>
            + NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        Self::__insert_with_size_2(this, __position, __first, __last, distance_2(__first, __last))
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn insert_copy_with_last_2(
        this: *mut Self,
        __position: __wrap_iter<*const _Tp>,
        __first: __wrap_iter<*const _Tp>,
        __last: __wrap_iter<*const _Tp>,
    ) -> __wrap_iter<*mut _Tp>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
    {
        Self::__insert_with_size(this, __position, __first, __last, distance_2(__first, __last))
    }

    #[inline]
    pub unsafe fn insert_copy_with_last_ptr<_ForwardIterator: Copy, T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        __position: __wrap_iter<*const _Tp>,
        __first: _ForwardIterator,
        __last: _ForwardIterator,
    ) -> __wrap_iter<*mut _Tp>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        *mut _ForwardIterator: Advance,
        _ForwardIterator: UnwrapRange<T> + Add + Deref<*mut _Tp, 0> + Inc + Sub<V>,
        *mut allocator<_Tp>: UninitializedAllocatorCopyImplString<T, _Tp, *mut _Tp>,
        Self: MoveRange<_Tp>,
        __copy_impl: CallWithFirstCopyableAny<T, _Tp, *mut _Tp>,
        U: Rewrap<_ForwardIterator, T>,
        _Tp: NewWithZone<*const _Tp, (), false, (), (), false>,
        __vector_layout<_Tp, allocator<_Tp>>: RelocateWithPivot<_Tp>,
    {
        Self::__insert_with_size_ptr::<_ForwardIterator, T, U>(
            this,
            __position,
            __first,
            __last,
            distance_2::<_, V>(__first, __last),
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn insert_copy_with_last_wrap_iter_4(
        this: *mut Self,
        __position: __wrap_iter<*const _Tp>,
        __first: move_iterator<__wrap_iter<*mut _Tp>>,
        __last: move_iterator<__wrap_iter<*mut _Tp>>,
    ) -> __wrap_iter<*mut _Tp>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>
            + OpAssign<*mut _Tp, (), (), ()>
            + Dtor<(), (), (), 0, 0, 0>,
    {
        Self::__insert_with_size_move_iterator(this, __position, __first, __last, distance(__first, __last))
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn insert_copy_with_last_wrap_iter_3(
        this: *mut Self,
        __position: __wrap_iter<*const _Tp>,
        __first: move_iterator<__wrap_iter<*mut _Tp>>,
        __last: move_iterator<__wrap_iter<*mut _Tp>>,
    ) -> __wrap_iter<*mut _Tp>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: NewWithZone<*mut _Tp, (), false, (), (), false>
            + OpAssign<*mut _Tp, (), (), ()>
            + Dtor<(), (), (), 0, 0, 0>,
    {
        Self::__insert_with_size_move_iterator_2(this, __position, __first, __last, distance(__first, __last))
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn clear_2(this: *mut Self)
    where
        _Tp: Dtor<(), (), (), 0, 0, 0>,
    {
        Self::__base_destruct_at_end::<()>(this, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout));
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn clear_5(this: *mut Self)
    where
        _Tp: Dtor<(), (), (), 0, 0, 0>,
    {
        Self::__base_destruct_at_end_ptr_2(this, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout));
    }

    #[cfg(not(feature = "libv8.so"))]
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
        let allocation = __allocate_at_least_mut(__vector_layout::__alloc_mut(&raw mut (*this).__layout), __n);
        __vector_layout::__set_layout(&raw mut (*this).__layout, allocation.ptr, 0, allocation.count);
    }

    #[inline]
    pub unsafe fn __vallocate_2(this: *mut Self, __n: usize) {
        if __n > Self::max_size(this) {
            Self::__throw_length_error_2();
        }
        let allocation: __allocation_result<*mut _Tp> =
            __allocate_at_least_mut_allocator::<_Tp>(__vector_layout::__alloc_mut(&raw mut (*this).__layout), __n);
        __vector_layout::__set_layout(&raw mut (*this).__layout, allocation.ptr, 0, allocation.count);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn __init_with_size<_InputIterator: Copy, T: Copy>(
        this: *mut Self,
        __first: _InputIterator,
        __last: _InputIterator,
        __n: usize,
    ) where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _InputIterator: UnwrapRange<T>,
        *mut allocator<_Tp>: UninitializedAllocatorCopyImpl<T, _Tp, *mut _Tp>,
    {
        let mut guard = rt::room::<
            __exception_guard_noexceptions<vector_destroy_vector<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>>,
        >();
        __make_exception_guard(
            &raw mut guard,
            vector_destroy_vector::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::new(this),
        );
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_first_2::<_InputIterator, T>(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::__complete(&raw mut guard);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __init_with_size_2<_InputIterator: Copy, T: Copy>(
        this: *mut Self,
        __first: _InputIterator,
        __last: _InputIterator,
        __n: usize,
    ) where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _InputIterator: UnwrapRange<T>,
        T: UnwrapRange<T> + CopyTrivialImpl<_Tp>,
        __unwrap_iter_impl<T>: Rewrap<T, T>,
    {
        let mut guard = rt::room::<
            __exception_guard_noexceptions<vector_destroy_vector<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>>,
        >();
        __make_exception_guard(
            &raw mut guard,
            vector_destroy_vector::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::new(this),
        );
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_first::<_InputIterator, T>(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::__complete(&raw mut guard);
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __init_with_size_3<_InputIterator: Copy>(
        this: *mut Self,
        __first: _InputIterator,
        __last: _InputIterator,
        __n: usize,
    ) where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        __exception_guard_exceptions<vector_destroy_vector<_Tp, allocator<_Tp>, Self>>: rt::Destroy,
        _InputIterator: UnwrapRange<*const _Tp>,
    {
        let mut guard = rt::room::<
            __exception_guard_exceptions<vector_destroy_vector<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>>,
        >();
        __make_exception_guard::<vector_destroy_vector<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>, _>(
            &raw mut guard,
            vector_destroy_vector::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::new(this),
        );
        let _guard = rt::guard(&raw mut guard);
        if __n > 0 {
            Self::__vallocate_2(this, __n);
            Self::__construct_at_end_first_5::<_InputIterator, *const _Tp>(this, __first, __last, __n);
        }
        __exception_guard_exceptions::__complete(&raw mut guard);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __init_with_size_ptr_4(this: *mut Self, __first: *const _Tp, __last: *const _Tp, __n: usize)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _Tp: Ctor<*const _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        let mut guard = rt::room::<
            __exception_guard_noexceptions<vector_destroy_vector<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>>,
        >();
        __make_exception_guard(
            &raw mut guard,
            vector_destroy_vector::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::new(this),
        );
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_first_ptr_2(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::__complete(&raw mut guard);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __init_with_size_ptr<const N: usize>(
        this: *mut Self,
        __first: *const _Tp,
        __last: *const _Tp,
        __n: usize,
    ) where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    {
        let mut guard = rt::room::<
            __exception_guard_noexceptions<vector_destroy_vector<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>>,
        >();
        __make_exception_guard(
            &raw mut guard,
            vector_destroy_vector::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::new(this),
        );
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_first_6::<_, N>(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::__complete(&raw mut guard);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __init_with_size_ptr_3(this: *mut Self, __first: *const _Tp, __last: *const _Tp, __n: usize)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    {
        let mut guard = rt::room::<
            __exception_guard_noexceptions<vector_destroy_vector<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>>,
        >();
        __make_exception_guard(
            &raw mut guard,
            vector_destroy_vector::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::new(this),
        );
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_first_4(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::__complete(&raw mut guard);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __init_with_size_ptr_2(this: *mut Self, __first: *const _Tp, __last: *const _Tp, __n: usize)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    {
        let mut guard = rt::room::<
            __exception_guard_noexceptions<vector_destroy_vector<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>>,
        >();
        __make_exception_guard(
            &raw mut guard,
            vector_destroy_vector::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::new(this),
        );
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_first_ptr(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::__complete(&raw mut guard);
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __init_with_size_4<_InputIterator: Copy>(
        this: *mut Self,
        __first: _InputIterator,
        __last: _InputIterator,
        __n: usize,
    ) where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<_Tp>, *mut _Tp>>: rt::Destroy,
        __exception_guard_exceptions<vector_destroy_vector<_Tp, allocator<_Tp>, Self>>: rt::Destroy,
        _InputIterator: UnwrapRange<*const _Tp>,
        _Tp: NewWithZone<*const _Tp, (), false, (), (), false>,
    {
        let mut guard = rt::room::<
            __exception_guard_exceptions<vector_destroy_vector<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>>,
        >();
        __make_exception_guard::<vector_destroy_vector<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>, _>(
            &raw mut guard,
            vector_destroy_vector::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::new(this),
        );
        let _guard = rt::guard(&raw mut guard);
        if __n > 0 {
            Self::__vallocate_2(this, __n);
            Self::__construct_at_end_first_3::<_, *const _Tp>(this, __first, __last, __n);
        }
        __exception_guard_exceptions::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __insert_assign_n_unchecked<T: Copy>(
        this: *mut Self,
        mut __first: *const T,
        __n: isize,
        mut __position: *mut _Tp,
    ) where
        __temp_value<_Tp>: Construct<_Tp, T, *const T>,
    {
        let end_position = __position.offset(__n);
        while __position != end_position {
            {
                rt::local!(
                    __temp_value<_Tp>,
                    tmp = <__temp_value<_Tp> as Construct<_Tp, T, *const T>>::construct(
                        __vector_layout::__alloc_mut(&raw mut (*this).__layout),
                        *__first
                    )
                );
                *__position = *__temp_value::get(tmp);
            }
            __position = __position.add(1);
            __first = __first.add(1);
        }
    }

    #[inline]
    pub unsafe fn __insert_assign_n_unchecked_2<_Iterator: Copy, T: Copy, U: Copy>(
        this: *mut Self,
        __first: _Iterator,
        __n: isize,
        __position: *mut _Tp,
    ) where
        _Iterator: UnwrapRange<T> + Add,
        __copy_impl: CallWithFirstCopyableAny<T, _Tp, *mut _Tp>,
        U: Rewrap<_Iterator, T>,
    {
        __copy_n_3::<_, _, T, U>(__first, __n, __position);
    }

    #[inline]
    pub unsafe fn __insert_assign_n_unchecked_3<_Iterator: Copy>(
        this: *mut Self,
        __first: _Iterator,
        __n: isize,
        __position: *mut _Tp,
    ) where
        _Iterator: CopyN<*mut _Tp>,
    {
        <_Iterator as CopyN<*mut _Tp>>::__copy_n(__first, __n, __position);
    }

    #[inline]
    pub unsafe fn __insert_assign_n_unchecked_4<_Iterator: Copy, T: Copy, U: Copy>(
        this: *mut Self,
        __first: _Iterator,
        __n: isize,
        __position: *mut _Tp,
    ) where
        _Iterator: UnwrapRange<T> + Add,
        __copy_impl: CallWithFirstCopyableAny<T, _Tp, *mut _Tp>,
        U: Rewrap<_Iterator, T>,
    {
        __copy_n_4::<_, _, T, U>(__first, __n, __position);
    }

    #[inline]
    pub unsafe fn __make_iter(this: *mut Self, __p: *mut _Tp) -> __wrap_iter<*mut _Tp> { __wrap_iter::with_value(__p) }

    #[inline]
    pub unsafe fn __make_iter_value(this: *const Self, __p: *const _Tp) -> __wrap_iter<*const _Tp> {
        __wrap_iter::with_value(__p)
    }

    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut _Tp) {
        Self::__base_destruct_at_end_ptr(this, __new_last);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn __destruct_at_end_ptr(this: *mut Self, __new_last: *mut _Tp)
    where
        _Tp: Dtor<(), (), (), 0, 0, 0>,
    {
        Self::__base_destruct_at_end::<()>(this, __new_last);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn __destruct_at_end_ptr_2(this: *mut Self, __new_last: *mut _Tp)
    where
        _Tp: Dtor<(), (), (), 0, 0, 0>,
    {
        Self::__base_destruct_at_end_ptr_2(this, __new_last);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn __base_destruct_at_end<T: Copy>(this: *mut Self, __new_last: *mut _Tp)
    where
        _Tp: Dtor<T, (), (), 0, 0, 0>,
    {
        let mut soon_to_be_end = __vector_layout::__end_ptr_mut(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<_Tp>>::destroy::<_, T, T, 0>(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        __vector_layout::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn __base_destruct_at_end_ptr_2(this: *mut Self, __new_last: *mut _Tp)
    where
        _Tp: Dtor<(), (), (), 0, 0, 0>,
    {
        let mut soon_to_be_end: *mut _Tp = __vector_layout::__end_ptr_mut(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<_Tp>>::destroy::<_, (), (), 0>(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        __vector_layout::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
    }

    #[inline]
    pub unsafe fn __move_assign_alloc(this: *mut Self, __c: *mut Self) {
        Self::__move_assign_alloc_with_true_type(this, __c, rt::zeroed!(false_type));
    }

    #[inline]
    pub unsafe fn __throw_length_error_2() -> ! {
        {
            __throw_length_error(c"vector".as_ptr());
            return rt::nothing();
        }
    }

    #[inline]
    pub unsafe fn __throw_out_of_range() -> ! { __throw_out_of_range_2(c"vector".as_ptr()) }

    #[inline]
    pub unsafe fn __throw_out_of_range_2() -> ! {
        {
            __throw_out_of_range(c"vector".as_ptr());
            return rt::nothing();
        }
    }

    #[inline]
    pub unsafe fn __move_assign_alloc_with_true_type(this: *mut Self, __c: *mut Self, p2: false_type) {}

    #[inline]
    pub unsafe fn __add_alignment_assumption<_Ptr: Copy>(__p: _Ptr) -> _Ptr { __p }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn __vdeallocate_2(this: *mut Self)
    where
        _Tp: Dtor<(), (), (), 0, 0, 0>,
    {
        if !__vector_layout::__begin_ptr_mut(&raw mut (*this).__layout).is_null() {
            Self::clear_2(this);
            allocator_traits::deallocate(
                __vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout),
                Self::capacity(this),
            );
            __vector_layout::__reset_without_allocator(&raw mut (*this).__layout);
        }
    }

    #[inline]
    pub unsafe fn __vdeallocate(this: *mut Self) {
        if !__vector_layout::__begin_ptr_mut(&raw mut (*this).__layout).is_null() {
            Self::clear(this);
            allocator_traits::deallocate(
                __vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout),
                Self::capacity(this),
            );
            __vector_layout::__reset_without_allocator(&raw mut (*this).__layout);
        }
    }

    #[inline]
    pub unsafe fn __vdeallocate_3(this: *mut Self) {
        if !__vector_layout::__begin_ptr_mut(&raw mut (*this).__layout).is_null() {
            Self::clear(this);
            allocator_traits::<allocator<_Tp>>::deallocate_allocator(
                __vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout),
                Self::capacity(this),
            );
            __vector_layout::__reset_without_allocator(&raw mut (*this).__layout);
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn __vdeallocate_4(this: *mut Self)
    where
        _Tp: Dtor<(), (), (), 0, 0, 0>,
    {
        if !__vector_layout::__begin_ptr_mut(&raw mut (*this).__layout).is_null() {
            Self::clear_5(this);
            allocator_traits::<allocator<_Tp>>::deallocate_allocator(
                __vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout),
                Self::capacity(this),
            );
            __vector_layout::__reset_without_allocator(&raw mut (*this).__layout);
        }
    }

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
    pub unsafe fn __recommend_2(this: *const Self, __new_size: usize) -> usize {
        let ms: usize = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error_2();
        }
        let cap: usize = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        (2 * cap).max(__new_size)
    }

    ///  Default constructs __n objects starting at __layout_.__end_ptr()
    ///  throws if construction throws
    ///  Precondition:  __n > 0
    ///  Precondition:  size() + __n <= capacity()
    ///  Postcondition:  size() == size() + __n
    #[inline]
    pub unsafe fn __construct_at_end_usize(this: *mut Self, __n: usize)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _Tp: v8_maybe::New,
    {
        rt::scoped!(VectorConstructTransaction<_Tp, allocator<_Tp>, Self>, tx = VectorConstructTransaction::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::new(this, __n));
        let new_end = tx.__new_end;
        let mut pos = tx.__pos;
        while pos as *const _Tp != new_end {
            allocator_traits::<allocator<_Tp>>::construct_allocator_3(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                pos,
            );
            pos = pos.add(1);
            tx.__pos = pos;
        }
    }

    ///  Copy constructs __n objects starting at __layout_.__end_ptr() from __x
    ///  throws if construction throws
    ///  Precondition:  __n > 0
    ///  Precondition:  size() + __n <= capacity()
    ///  Postcondition:  size() == old size() + __n
    ///  Postcondition:  [i] == __x for all i in [size() - __n, __n)
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __construct_at_end_with_value_2(this: *mut Self, __n: usize, __x: *const _Tp)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    {
        rt::scoped!(VectorConstructTransaction<_Tp, allocator<_Tp>, Self>, tx = VectorConstructTransaction::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::new(this, __n));
        let new_end = tx.__new_end;
        let mut pos = tx.__pos;
        while pos as *const _Tp != new_end {
            allocator_traits::<allocator<_Tp>>::construct_with_arg_ref_4(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                pos,
                __x,
            );
            pos = pos.add(1);
            tx.__pos = pos;
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __construct_at_end_with_value(this: *mut Self, __n: usize, __x: *const _Tp)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    {
        rt::scoped!(VectorConstructTransaction<_Tp, allocator<_Tp>, Self>, tx = VectorConstructTransaction::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::new(this, __n));
        let new_end = tx.__new_end;
        let mut pos = tx.__pos;
        while pos as *const _Tp != new_end {
            allocator_traits::<allocator<_Tp>>::construct_with_arg_ref(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                pos,
                *__x,
            );
            pos = pos.add(1);
            tx.__pos = pos;
        }
    }

    #[inline]
    pub unsafe fn __construct_at_end_first_2<_InputIterator: Copy, T: Copy>(
        this: *mut Self,
        __first: _InputIterator,
        __last: _InputIterator,
        __n: usize,
    ) where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _InputIterator: UnwrapRange<T>,
        *mut allocator<_Tp>: UninitializedAllocatorCopyImpl<T, _Tp, *mut _Tp>,
    {
        rt::scoped!(VectorConstructTransaction<_Tp, allocator<_Tp>, Self>, tx = VectorConstructTransaction::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::new(this, __n));
        tx.__pos = __uninitialized_allocator_copy_allocator::<_, _, T>(
            __vector_layout::__alloc_mut(&raw mut (*this).__layout),
            __first,
            __last,
            tx.__pos,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __construct_at_end_first<_InputIterator: Copy, T: Copy>(
        this: *mut Self,
        __first: _InputIterator,
        __last: _InputIterator,
        __n: usize,
    ) where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _InputIterator: UnwrapRange<T>,
        T: UnwrapRange<T> + CopyTrivialImpl<_Tp>,
        __unwrap_iter_impl<T>: Rewrap<T, T>,
    {
        rt::scoped!(VectorConstructTransaction<_Tp, allocator<_Tp>, Self>, tx = VectorConstructTransaction::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::new(this, __n));
        tx.__pos = __uninitialized_allocator_copy::<_, _, T>(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            __first,
            __last,
            tx.__pos,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __construct_at_end_first_ptr(this: *mut Self, __first: *const _Tp, __last: *const _Tp, __n: usize)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    {
        rt::scoped!(VectorConstructTransaction<_Tp, allocator<_Tp>, Self>, tx = VectorConstructTransaction::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::new(this, __n));
        tx.__pos = __uninitialized_allocator_copy_allocator_6(
            __vector_layout::__alloc_mut(&raw mut (*this).__layout),
            __first,
            __last,
            tx.__pos,
        );
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __construct_at_end_first_5<_InputIterator: Copy, T: Copy>(
        this: *mut Self,
        __first: _InputIterator,
        __last: _InputIterator,
        __n: usize,
    ) where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _InputIterator: UnwrapRange<T>,
        T: UnwrapRange<T> + CopyTrivialImpl<_Tp>,
        __unwrap_iter_impl<T>: Rewrap<T, T>,
    {
        rt::scoped!(VectorConstructTransaction<_Tp, allocator<_Tp>, Self>, tx = VectorConstructTransaction::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::new(this, __n));
        tx.__pos = __uninitialized_allocator_copy_allocator_3::<_, _, T>(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            __first,
            __last,
            tx.__pos,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __construct_at_end_first_ptr_2(this: *mut Self, __first: *const _Tp, __last: *const _Tp, __n: usize)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _Tp: Ctor<*const _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        rt::scoped!(VectorConstructTransaction<_Tp, allocator<_Tp>, Self>, tx = VectorConstructTransaction::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::new(this, __n));
        tx.__pos = __uninitialized_allocator_copy_allocator_7(
            __vector_layout::__alloc_mut(&raw mut (*this).__layout),
            __first,
            __last,
            tx.__pos,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __construct_at_end_first_6<_InputIterator: Copy, const N: usize>(
        this: *mut Self,
        __first: _InputIterator,
        __last: _InputIterator,
        __n: usize,
    ) where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _InputIterator: UnwrapRange<*const _Tp>,
    {
        rt::scoped!(VectorConstructTransaction<_Tp, allocator<_Tp>, Self>, tx = VectorConstructTransaction::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::new(this, __n));
        tx.__pos = __uninitialized_allocator_copy_allocator_4::<_, _, N>(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            __first,
            __last,
            tx.__pos,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __construct_at_end_first_4<_InputIterator: Copy>(
        this: *mut Self,
        __first: _InputIterator,
        __last: _InputIterator,
        __n: usize,
    ) where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _InputIterator: UnwrapRange<*const _Tp>,
    {
        rt::scoped!(VectorConstructTransaction<_Tp, allocator<_Tp>, Self>, tx = VectorConstructTransaction::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::new(this, __n));
        tx.__pos = __uninitialized_allocator_copy_allocator_2(
            __vector_layout::__alloc_mut(&raw mut (*this).__layout),
            __first,
            __last,
            tx.__pos,
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_first_3<_InputIterator: Copy, T: Copy>(
        this: *mut Self,
        __first: _InputIterator,
        __last: _InputIterator,
        __n: usize,
    ) where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _InputIterator: UnwrapRange<T>,
        *mut allocator<_Tp>: UninitializedAllocatorCopyImplString<T, _Tp, *mut _Tp>,
    {
        rt::scoped!(VectorConstructTransaction<_Tp, allocator<_Tp>, Self>, tx = VectorConstructTransaction::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::new(this, __n));
        tx.__pos = __uninitialized_allocator_copy_allocator_5::<_, _, T>(
            __vector_layout::__alloc_mut(&raw mut (*this).__layout),
            __first,
            __last,
            tx.__pos,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __construct_at_end_first_ptr_wrap_iter(
        this: *mut Self,
        __first: move_iterator<__wrap_iter<*mut _Tp>>,
        __last: move_iterator<__wrap_iter<*mut _Tp>>,
        __n: usize,
    ) where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _Tp: Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        rt::scoped!(VectorConstructTransaction<_Tp, allocator<_Tp>, Self>, tx = VectorConstructTransaction::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::new(this, __n));
        tx.__pos = __uninitialized_allocator_copy_allocator_wrap_iter(
            __vector_layout::__alloc_mut(&raw mut (*this).__layout),
            __first,
            __last,
            tx.__pos,
        );
    }

    #[inline]
    pub unsafe fn new_move(__x: *mut Self) -> Self {
        Self { __layout: __vector_layout::new_move(&raw mut (*__x).__layout), _of: PhantomData }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn __move_assign_ref(this: *mut Self, __c: *mut Self, p2: false_type)
    where
        _Tp: Dtor<(), (), (), 0, 0, 0>,
    {
        Self::__vdeallocate_2(this);
        Self::__move_assign_alloc(this, __c); // this can throw
        __vector_layout::__move_assign_without_allocator(&raw mut (*this).__layout, &raw mut (*__c).__layout);
    }

    #[inline]
    pub unsafe fn __move_assign(this: *mut Self, __c: *mut Self, p2: false_type) {
        Self::__vdeallocate(this);
        Self::__move_assign_alloc(this, __c); // this can throw
        __vector_layout::__move_assign_without_allocator(&raw mut (*this).__layout, &raw mut (*__c).__layout);
    }

    #[inline]
    pub unsafe fn __move_assign_ref_2(this: *mut Self, __c: *mut Self, p2: false_type) {
        Self::__vdeallocate_3(this);
        Self::__move_assign_alloc(this, __c); // this can throw
        __vector_layout::__move_assign_without_allocator(&raw mut (*this).__layout, &raw mut (*__c).__layout);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn __move_assign_vector(this: *mut Self, __c: *mut Self, p2: false_type)
    where
        _Tp: Dtor<(), (), (), 0, 0, 0>,
    {
        Self::__vdeallocate_4(this);
        Self::__move_assign_alloc(this, __c); // this can throw
        __vector_layout::__move_assign_without_allocator(&raw mut (*this).__layout, &raw mut (*__c).__layout);
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn assign_value_2(this: *mut Self, __x: *const Self) -> *mut Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    {
        if this as *const Self != __x {
            Self::assign_first_ptr(
                this,
                __vector_layout::__begin_ptr(&raw const (*__x).__layout),
                __vector_layout::__end_ptr(&raw const (*__x).__layout),
            );
        }
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn assign_value(this: *mut Self, __x: *const Self) -> *mut Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    {
        if this as *const Self != __x {
            Self::assign_first(
                this,
                __vector_layout::__begin_ptr(&raw const (*__x).__layout),
                __vector_layout::__end_ptr(&raw const (*__x).__layout),
            );
        }
        this
    }

    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn assign_value_vector_2<const N: usize>(this: *mut Self, __x: *const Self) -> *mut Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    {
        if this as *const Self != __x {
            Self::assign_first_ptr_3::<N>(
                this,
                __vector_layout::__begin_ptr(&raw const (*__x).__layout),
                __vector_layout::__end_ptr(&raw const (*__x).__layout),
            );
        }
        this
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn assign_value_vector(this: *mut Self, __x: *const Self) -> *mut Self
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<_Tp>, *mut _Tp>>: rt::Destroy,
        _Tp: OpAssign<*const _Tp, (), (), ()>
            + NewWithZone<*const _Tp, (), false, (), (), false>
            + Dtor<(), (), (), 0, 0, 0>,
    {
        if this as *const Self != __x {
            Self::assign_first_ptr_5(
                this,
                __vector_layout::__begin_ptr(&raw const (*__x).__layout),
                __vector_layout::__end_ptr(&raw const (*__x).__layout),
            );
        }
        this
    }

    // The `_Iterator` in `*_with_size` functions can be input-only only if called from `*_range` (since C++23).
    // Otherwise, `_Iterator` is a forward iterator.

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __assign_with_size_ptr(this: *mut Self, __first: *const _Tp, __last: *const _Tp, __n: isize)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    {
        let new_size = __n as usize;
        if new_size <= Self::capacity(this) {
            let size: usize = Self::size(this);
            if new_size > size {
                let mid =
                    __copy_n_ptr_2(__first, size as isize, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout))
                        .__in;
                Self::__construct_at_end_first_5(this, mid, __last, new_size.wrapping_sub(size));
            } else {
                let m = __copy_5(__first, __last, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)).__out;
                Self::__destruct_at_end(this, m);
            }
        } else {
            Self::__vdeallocate_3(this);
            Self::__vallocate_2(this, Self::__recommend_2(this, new_size));
            Self::__construct_at_end_first_5(this, __first, __last, new_size);
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __assign_with_size<_Iterator: Copy, T: Copy>(
        this: *mut Self,
        __first: _Iterator,
        __last: _Iterator,
        __n: isize,
    ) where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _Iterator: CopyN<*mut _Tp> + UnwrapRange<T>,
        T: CopyTrivialImpl<_Tp> + UnwrapRange<T>,
        __unwrap_iter_impl<_Iterator>: Rewrap<_Iterator, T>,
        __unwrap_iter_impl<T>: Rewrap<T, T>,
    {
        let new_size = __n as usize;
        if new_size <= Self::capacity(this) {
            let size = Self::size(this);
            if new_size > size {
                let mid = <_Iterator as CopyN<*mut _Tp>>::__copy_n(
                    __first,
                    size as isize,
                    __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout),
                )
                .__in;
                Self::__construct_at_end_first::<_Iterator, T>(this, mid, __last, new_size.wrapping_sub(size));
            } else {
                let m = __copy::<_, _, T>(__first, __last, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout))
                    .__out;
                Self::__destruct_at_end(this, m);
            }
        } else {
            Self::__vdeallocate(this);
            Self::__vallocate(this, Self::__recommend(this, new_size));
            Self::__construct_at_end_first::<_Iterator, T>(this, __first, __last, new_size);
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn __assign_with_size_ptr_2(this: *mut Self, __first: *const _Tp, __last: *const _Tp, __n: isize)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _Tp: OpAssign<*const _Tp, (), (), ()>
            + Dtor<(), (), (), 0, 0, 0>
            + NewWithZone<*const _Tp, (), false, (), (), false>,
    {
        let new_size = __n as usize;
        if new_size <= Self::capacity(this) {
            let size = Self::size(this);
            if new_size > size {
                let mid =
                    __copy_n(__first, size as isize, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)).__in;
                Self::__construct_at_end_first_2(this, mid, __last, new_size.wrapping_sub(size));
            } else {
                let m = __copy_4::<_, _, _, __unwrap_iter_impl<*const _Tp>>(
                    __first,
                    __last,
                    __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout),
                )
                .__out;
                Self::__destruct_at_end_ptr(this, m);
            }
        } else {
            Self::__vdeallocate_2(this);
            Self::__vallocate(this, Self::__recommend(this, new_size));
            Self::__construct_at_end_first_2(this, __first, __last, new_size);
        }
    }

    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn __assign_with_size_ptr_3<const N: usize>(
        this: *mut Self,
        __first: *const _Tp,
        __last: *const _Tp,
        __n: isize,
    ) where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    {
        let new_size = __n as usize;
        if new_size <= Self::capacity(this) {
            let size = Self::size(this);
            if new_size > size {
                let mid = __copy_n_ptr_3::<_, N>(
                    __first,
                    size as isize,
                    __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout),
                )
                .__in;
                Self::__construct_at_end_first_6::<_, N>(this, mid, __last, new_size.wrapping_sub(size));
            } else {
                let m =
                    __copy_6::<_, _, N>(__first, __last, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout))
                        .__out;
                Self::__destruct_at_end(this, m);
            }
        } else {
            Self::__vdeallocate(this);
            Self::__vallocate(this, Self::__recommend(this, new_size));
            Self::__construct_at_end_first_6::<_, N>(this, __first, __last, new_size);
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __assign_with_size_ptr_4(this: *mut Self, __first: *const _Tp, __last: *const _Tp, __n: isize)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _Tp: OpAssign<*const _Tp, (), (), ()>,
    {
        let new_size = __n as usize;
        if new_size <= Self::capacity(this) {
            let size = Self::size(this);
            if new_size > size {
                let mid =
                    __copy_n(__first, size as isize, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)).__in;
                Self::__construct_at_end_first_4(this, mid, __last, new_size.wrapping_sub(size));
            } else {
                let m = __copy_4::<_, _, _, __unwrap_iter_impl<*const _Tp>>(
                    __first,
                    __last,
                    __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout),
                )
                .__out;
                Self::__destruct_at_end(this, m);
            }
        } else {
            Self::__vdeallocate(this);
            Self::__vallocate(this, Self::__recommend(this, new_size));
            Self::__construct_at_end_first_4(this, __first, __last, new_size);
        }
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __assign_with_size_ptr_5(this: *mut Self, __first: *const _Tp, __last: *const _Tp, __n: isize)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<_Tp>, *mut _Tp>>: rt::Destroy,
        _Tp: OpAssign<*const _Tp, (), (), ()>
            + NewWithZone<*const _Tp, (), false, (), (), false>
            + Dtor<(), (), (), 0, 0, 0>,
    {
        let new_size = __n as usize;
        if new_size <= Self::capacity(this) {
            let size: usize = Self::size(this);
            if new_size > size {
                let mid =
                    __copy_n_ptr_4(__first, size as isize, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout))
                        .__in;
                Self::__construct_at_end_first_3(this, mid, __last, new_size.wrapping_sub(size));
            } else {
                let m = __copy_7::<_, _, _, __unwrap_iter_impl<*const _Tp>>(
                    __first,
                    __last,
                    __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout),
                )
                .__out;
                Self::__destruct_at_end_ptr_2(this, m);
            }
        } else {
            Self::__vdeallocate_4(this);
            Self::__vallocate_2(this, Self::__recommend_2(this, new_size));
            Self::__construct_at_end_first_3(this, __first, __last, new_size);
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn assign_usize(this: *mut Self, __n: usize, __u: *const _Tp)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    {
        if __n <= Self::capacity(this) {
            let s = Self::size(this);
            fill_n(__vector_layout::__begin_ptr_mut(&raw mut (*this).__layout), __n.min(s), __u);
            if __n > s {
                Self::__construct_at_end_with_value(this, __n.wrapping_sub(s), __u);
            } else {
                Self::__destruct_at_end(this, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout).add(__n));
            }
        } else {
            Self::__vdeallocate(this);
            Self::__vallocate(this, Self::__recommend(this, __n));
            Self::__construct_at_end_with_value(this, __n, __u);
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn reserve(this: *mut Self, __n: usize)
    where
        __split_buffer<_Tp>: rt::Destroy,
    {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__throw_length_error();
            }
            rt::scoped!(
                __split_buffer<_Tp>,
                v = __split_buffer::new(
                    __n,
                    Self::size(this),
                    *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
                )
            );
            __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn reserve_3(this: *mut Self, __n: usize)
    where
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: Dtor<(), (), (), 0, 0, 0> + Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__throw_length_error();
            }
            rt::scoped!(
                __split_buffer<_Tp>,
                v = __split_buffer::new(
                    __n,
                    Self::size(this),
                    *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
                )
            );
            __vector_layout::<_Tp, allocator<_Tp>>::__relocate_split_buffer_2(&raw mut (*this).__layout, &raw mut v);
        }
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn reserve_4(this: *mut Self, __n: usize)
    where
        __split_buffer<_Tp>: rt::Destroy,
    {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__throw_length_error_2();
            }
            rt::scoped!(
                __split_buffer<_Tp>,
                v = __split_buffer::new_2(
                    __n,
                    Self::size(this),
                    *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
                )
            );
            __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn reserve_2(this: *mut Self, __n: usize)
    where
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: Dtor<(), (), (), 0, 0, 0> + NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__throw_length_error();
            }
            rt::scoped!(
                __split_buffer<_Tp>,
                v = __split_buffer::new(
                    __n,
                    Self::size(this),
                    *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
                )
            );
            __vector_layout::<_Tp, allocator<_Tp>>::__relocate_split_buffer(&raw mut (*this).__layout, &raw mut v);
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn reserve_5(this: *mut Self, __n: usize)
    where
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()> + Dtor<(), (), (), 0, 0, 0>,
    {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__throw_length_error();
            }
            rt::scoped!(
                __split_buffer<_Tp>,
                v = __split_buffer::new(
                    __n,
                    Self::size(this),
                    *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
                )
            );
            __vector_layout::<_Tp, allocator<_Tp>>::__relocate_split_buffer_4(&raw mut (*this).__layout, &raw mut v);
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn reserve_6(this: *mut Self, __n: usize)
    where
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()> + Dtor<(), (), (), 0, 0, 0>,
    {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__throw_length_error();
            }
            rt::scoped!(
                __split_buffer<_Tp>,
                v = __split_buffer::new(
                    __n,
                    Self::size(this),
                    *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
                )
            );
            __vector_layout::<_Tp, allocator<_Tp>>::__relocate_split_buffer_3(&raw mut (*this).__layout, &raw mut v);
        }
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn reserve_7(this: *mut Self, __n: usize)
    where
        __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<_Tp>, *mut _Tp>>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()> + Dtor<(), (), (), 0, 0, 0>,
    {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__throw_length_error_2();
            }
            rt::scoped!(
                __split_buffer<_Tp>,
                v = __split_buffer::new_2(
                    __n,
                    Self::size(this),
                    *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
                )
            );
            __vector_layout::<_Tp, allocator<_Tp>>::__relocate_split_buffer_8(&raw mut (*this).__layout, &raw mut v);
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn shrink_to_fit(this: *mut Self)
    where
        __split_buffer<_Tp>: rt::Destroy,
    {
        if Self::capacity(this) > Self::size(this) {
            rt::scoped!(
                __split_buffer<_Tp>,
                v = __split_buffer::new(
                    Self::size(this),
                    Self::size(this),
                    *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
                )
            );
            // The Standard mandates shrink_to_fit() does not increase the capacity.
            // With equal capacity keep the existing buffer. This avoids extra work
            // due to swapping the elements.
            if __split_buffer_size_layout::capacity(&raw const v.base) < Self::capacity(this) {
                __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
            }
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_with_arg_2(this: *mut Self, __args: _Tp) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::<allocator<_Tp>>::construct_with_arg_ref::<_Tp, _>(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path(this: *mut Self, __args: *mut _Tp) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::<allocator<_Tp>>::construct_with_arg_ref_2(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_with_arg_7<T: Copy>(this: *mut Self, __args: T) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: Dtor<(), (), (), 0, 0, 0>
            + Ctor<T, 0, (), (), (), (), (), (), (), (), (), ()>
            + Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::<allocator<_Tp>>::construct_with_arg_ref_3::<_, _, _, 0>(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::<_Tp, allocator<_Tp>>::__relocate_split_buffer_2(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_with_arg_4<T: Copy>(this: *mut Self, __args: T) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: Dtor<(), (), (), 0, 0, 0>
            + NewWithZone<T, (), false, (), (), false>
            + NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::construct_with_arg::<_, _, (), false, (), (), false>(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::<_Tp, allocator<_Tp>>::__relocate_split_buffer(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[cfg(feature = "torque_base")]
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_with_arg_5(this: *mut Self, __args: _Tp) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::new_2(
                Self::__recommend_2(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut _Tp = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::construct_with_arg_allocator(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_3(this: *mut Self) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: v8_maybe::New + Dtor<(), (), (), 0, 0, 0> + NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::<allocator<_Tp>>::construct(*__vector_layout::__alloc_mut(&raw mut (*this).__layout), end);
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::<_Tp, allocator<_Tp>>::__relocate_split_buffer(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_4(this: *mut Self) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator_traits<allocator<_Tp>>: memory::Construct<allocator<_Tp>, _Tp>,
        _Tp: Dtor<(), (), (), 0, 0, 0> + Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        <allocator_traits<allocator<_Tp>> as memory::Construct<allocator<_Tp>, _Tp>>::construct(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::<_Tp, allocator<_Tp>>::__relocate_split_buffer_2(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_with_arg<T: Copy>(this: *mut Self, __args: *mut T) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: NewWithZone<T, (), false, (), (), false>
            + Dtor<(), (), (), 0, 0, 0>
            + NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::construct_with_arg::<_, _, (), false, (), (), false>(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::<_Tp, allocator<_Tp>>::__relocate_split_buffer(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[cfg(feature = "unittests")]
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_with_arg_13(this: *mut Self, __args: *const _Tp) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: ConstructCopy
            + ConstructAtValue_2<*const _Tp, *mut _Tp>
            + Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>
            + Dtor<(), (), (), 0, 0, 0>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::<allocator<_Tp>>::construct_with_arg_allocator_9::<*const _Tp, *const _Tp>(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::<_Tp, allocator<_Tp>>::__relocate_split_buffer_4(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_2(this: *mut Self) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator_traits<allocator<_Tp>>: memory::Construct<allocator<_Tp>, _Tp>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        <allocator_traits<allocator<_Tp>> as memory::Construct<allocator<_Tp>, _Tp>>::construct(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_ref_ref_ref<T: Copy, U: Copy>(
        this: *mut Self,
        __args: *mut T,
        __args_2: *mut U,
    ) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        *mut _Tp: ConstructAt<T, U, *mut T, *mut U>,
        _Tp: Dtor<(), (), (), 0, 0, 0> + NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::<allocator<_Tp>>::construct_with_2_args::<_Tp, *mut T, *mut U, allocator<_Tp>, T, U>(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            *__args,
            *__args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::<_Tp, allocator<_Tp>>::__relocate_split_buffer(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_with_3_args_2<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        __args: T,
        __args_2: U,
        __args_3: V,
    ) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: NewWith3Values<T, U, V, (), ()>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::<allocator<_Tp>>::construct_with_3_args_ref::<_, _, T, _, _, (), ()>(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
            __args_2,
            __args_3,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_with_arg_8(this: *mut Self, __args: *const _Tp) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::<allocator<_Tp>>::construct_with_arg_ref_4(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_with_2_args<_Args0: Copy, _Args1: Copy, T: Copy, U: Copy>(
        this: *mut Self,
        __args: T,
        __args_2: U,
    ) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        *mut _Tp: ConstructAt<T, U, _Args0, _Args1>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::<allocator<_Tp>>::construct_with_2_args::<_Tp, _Args0, _Args1, allocator<_Tp>, T, U>(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
            __args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_with_arg_3<T: Copy>(this: *mut Self, __args: T) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: NewWithZone<T, (), false, (), (), false>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::construct_with_arg::<_, _, (), false, (), (), false>(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[cfg(feature = "torque_base")]
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_with_arg_9<T: Copy>(this: *mut Self, __args: T) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: NewWithZone<T, (), false, (), (), false>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::new_2(
                Self::__recommend_2(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut _Tp = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::construct_with_arg_allocator_2(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_with_arg_6<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        __args: *mut *mut T,
    ) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: NewWithDynamicImportData<*mut T, U, V, W>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::<allocator<_Tp>>::construct_with_arg_allocator_8::<T, U, V, W>(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_ref_2(this: *mut Self, __args: *mut _Tp) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: NewWithZone<_Tp, (), false, (), (), false>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::construct_with_arg::<_, _, (), false, (), (), false>(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_with_3_args<
        _Args0: Copy,
        _Args1: Copy,
        _Args2: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
    >(
        this: *mut Self,
        __args: T,
        __args_2: U,
        __args_3: V,
    ) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        *mut _Tp: ConstructAtI32Pair<T, U, V, _Args0, _Args1, _Args2, (), 0>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::<allocator<_Tp>>::construct_with_3_args::<_, _Args0, _Args1, _Args2, _, _, _, _, (), 0>(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
            __args_2,
            __args_3,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_7(this: *mut Self, __args: *mut _Tp) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()> + Dtor<(), (), (), 0, 0, 0>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::<allocator<_Tp>>::construct_move_allocator(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::<_Tp, allocator<_Tp>>::__relocate_split_buffer_3(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_8<_Args0: Copy, _Args2: Copy, T: Copy>(
        this: *mut Self,
        __args: _Args0,
        __args_2: *mut T,
        __args_3: _Args2,
    ) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        *mut _Tp: ConstructAtClassType<_Args0, *mut T, _Args2, _Args0, *mut T, _Args2>,
        _Tp: Dtor<(), (), (), 0, 0, 0> + NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::construct_with_3_args_allocator::<_, _Args0, *mut T, _Args2, _, _, _>(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
            __args_2,
            __args_3,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::<_Tp, allocator<_Tp>>::__relocate_split_buffer(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_ref_3<_Args1: Copy, _Args2: Copy, T: Copy, U: Copy>(
        this: *mut Self,
        __args: *mut T,
        __args_2: *mut U,
        __args_3: *mut _Args2,
    ) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        *mut _Tp: ConstructAtClassType<T, U, *mut _Args2, *mut T, _Args1, _Args2>,
        _Tp: Dtor<(), (), (), 0, 0, 0> + NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::construct_with_3_args_allocator::<_, *mut T, _Args1, _Args2, _, _, _>(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            *__args,
            *__args_2,
            __args_3,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::<_Tp, allocator<_Tp>>::__relocate_split_buffer(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_ref<
        _Args0: Copy,
        _Args1: Copy,
        _Args3: Copy,
        _Args4: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
    >(
        this: *mut Self,
        __args: T,
        __args_2: U,
        __args_3: V,
        __args_4: W,
        __args_5: X,
    ) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator_traits<allocator<_Tp>>:
            ConstructRelativeDateTimeFormatter<_Tp, T, U, V, W, X, _Args0, _Args1, *mut V, _Args3, _Args4>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        <allocator_traits<allocator<_Tp>> as ConstructRelativeDateTimeFormatter<
            _Tp,
            T,
            U,
            V,
            W,
            X,
            _Args0,
            _Args1,
            *mut V,
            _Args3,
            _Args4,
        >>::construct(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
            __args_2,
            __args_3,
            __args_4,
            __args_5,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_ref_ref<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        __args: T,
        __args_2: U,
        __args_3: V,
        __args_4: W,
    ) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: NewWithIsolateAndState<T, U, V, W>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::<allocator<_Tp>>::construct_with_4_args::<_, _, T, _, _, _>(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
            __args_2,
            __args_3,
            __args_4,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[cfg(feature = "torque_base")]
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_with_arg_12<T: Copy>(this: *mut Self, __args: T) -> *mut _Tp
    where
        __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<_Tp>, *mut _Tp>>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: Ctor<T, 0, (), (), (), (), (), (), (), (), (), ()>
            + Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>
            + Dtor<(), (), (), 0, 0, 0>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::new_2(
                Self::__recommend_2(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut _Tp = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::construct_with_arg_allocator_4(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::<_Tp, allocator<_Tp>>::__relocate_split_buffer_8(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[cfg(feature = "torque_base")]
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_with_arg_10<T: Copy>(this: *mut Self, __args: T) -> *mut _Tp
    where
        __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<_Tp>, *mut _Tp>>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: NewWithZone<T, (), false, (), (), false>
            + NewWithZone<*mut _Tp, (), false, (), (), false>
            + Dtor<(), (), (), 0, 0, 0>,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::new_2(
                Self::__recommend_2(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut _Tp = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::construct_with_arg_allocator_2(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::<_Tp, allocator<_Tp>>::__relocate_split_buffer_6(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[cfg(feature = "torque_base")]
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_5(this: *mut Self, __args: *mut _Tp) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
    {
        rt::scoped!(
            __split_buffer<_Tp>,
            v = __split_buffer::new_2(
                Self::__recommend_2(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut _Tp = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::<allocator<_Tp>>::construct_move_ref(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_back_with_arg_2(this: *mut Self, __args: _Tp) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<_Tp>>::construct_with_arg_ref::<_Tp, _>(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_with_arg_2(this, __args);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_back_4(this: *mut Self, __args: *mut _Tp) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<_Tp>>::construct_with_arg_ref_2(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path(this, __args);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_back_with_arg_3<T: Copy>(this: *mut Self, __args: T) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: Dtor<(), (), (), 0, 0, 0>
            + Ctor<T, 0, (), (), (), (), (), (), (), (), (), ()>
            + Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<_Tp>>::construct_with_arg_ref_3::<_, _, _, 0>(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_with_arg_7::<T>(this, __args);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_back_with_arg_4<T: Copy>(this: *mut Self, __args: T) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: Dtor<(), (), (), 0, 0, 0>
            + NewWithZone<T, (), false, (), (), false>
            + NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::construct_with_arg::<_, _, (), false, (), (), false>(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_with_arg_4::<T>(this, __args);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn emplace_back_with_arg_11(this: *mut Self, __args: _Tp) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::construct_with_arg_allocator(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_with_arg_5(this, __args);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_back_2(this: *mut Self) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: v8_maybe::New + Dtor<(), (), (), 0, 0, 0> + NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<_Tp>>::construct(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_3(this);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_back_3(this: *mut Self) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator_traits<allocator<_Tp>>: memory::Construct<allocator<_Tp>, _Tp>,
        _Tp: Dtor<(), (), (), 0, 0, 0> + Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        if Self::size(this) != Self::capacity(this) {
            <allocator_traits<allocator<_Tp>> as memory::Construct<allocator<_Tp>, _Tp>>::construct(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_4(this);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_with_arg_6<_Args0: Copy, T: Copy>(this: *mut Self, __args: *mut T) -> *mut _Tp
    where
        _Tp: NewWithZone<T, (), false, (), (), false>,
        Self: EmplaceBackSlowPath<T, _Tp, _Args0>,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::construct_with_arg::<_, _, (), false, (), (), false>(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                *__args,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            <Self as EmplaceBackSlowPath<T, _Tp, _Args0>>::__emplace_back_slow_path(this, __args);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn emplace_back_with_arg_9(this: *mut Self, __args: *const _Tp) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: ConstructCopy
            + ConstructAtValue_2<*const _Tp, *mut _Tp>
            + Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>
            + Dtor<(), (), (), 0, 0, 0>,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<_Tp>>::construct_with_arg_allocator_9::<*const _Tp, *const _Tp>(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_with_arg_13(this, __args);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_back(this: *mut Self) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        allocator_traits<allocator<_Tp>>: memory::Construct<allocator<_Tp>, _Tp>,
    {
        if Self::size(this) != Self::capacity(this) {
            <allocator_traits<allocator<_Tp>> as memory::Construct<allocator<_Tp>, _Tp>>::construct(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_2(this);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_with_2_args_2<_Args0: Copy, _Args1: Copy, T: Copy, U: Copy>(
        this: *mut Self,
        __args: *mut T,
        __args_2: *mut U,
    ) -> *mut _Tp
    where
        *mut _Tp: ConstructAt<T, U, _Args0, _Args1>,
        Self: EmplaceBackSlowPathIsolate<T, U, _Tp, _Args0, _Args1>,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<_Tp>>::construct_with_2_args::<_Tp, _Args0, _Args1, allocator<_Tp>, T, U>(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                *__args,
                *__args_2,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            <Self as EmplaceBackSlowPathIsolate<T, U, _Tp, _Args0, _Args1>>::__emplace_back_slow_path(
                this, __args, __args_2,
            );
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_back_with_3_args<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        __args: T,
        __args_2: U,
        __args_3: V,
    ) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: NewWith3Values<T, U, V, (), ()>,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<_Tp>>::construct_with_3_args_ref::<_, _, T, _, _, (), ()>(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
                __args_2,
                __args_3,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_with_3_args_2::<T, U, V>(this, __args, __args_2, __args_3);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_back_with_arg_8(this: *mut Self, __args: *const _Tp) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<_Tp>>::construct_with_arg_ref_4(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_with_arg_8(this, __args);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_back_with_2_args<_Args0: Copy, _Args1: Copy, T: Copy, U: Copy>(
        this: *mut Self,
        __args: T,
        __args_2: U,
    ) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        *mut _Tp: ConstructAt<T, U, _Args0, _Args1>,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<_Tp>>::construct_with_2_args::<_Tp, _Args0, _Args1, allocator<_Tp>, T, U>(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
                __args_2,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_with_2_args::<_Args0, _Args1, T, U>(this, __args, __args_2);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_with_2_args_3<_Args0: Copy, _Args1: Copy, T: Copy, U: Copy>(
        this: *mut Self,
        __args: *mut T,
        __args_2: U,
    ) -> *mut _Tp
    where
        *mut _Tp: ConstructAt<T, U, _Args0, _Args1>,
        Self: EmplaceBackSlowPathTaskRunner<T, U, _Tp, _Args0, _Args1>,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<_Tp>>::construct_with_2_args::<_Tp, _Args0, _Args1, allocator<_Tp>, T, U>(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                *__args,
                __args_2,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            <Self as EmplaceBackSlowPathTaskRunner<T, U, _Tp, _Args0, _Args1>>::__emplace_back_slow_path(
                this, __args, __args_2,
            );
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_back_with_arg<T: Copy>(this: *mut Self, __args: T) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: NewWithZone<T, (), false, (), (), false>,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::construct_with_arg::<_, _, (), false, (), (), false>(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_with_arg_3::<T>(this, __args);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn emplace_back_with_arg_10<T: Copy>(this: *mut Self, __args: T) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: NewWithZone<T, (), false, (), (), false>,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::construct_with_arg_allocator_2::<_Tp, _>(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_with_arg_9::<T>(this, __args);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_back_with_arg_5<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        __args: *mut *mut T,
    ) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: NewWithDynamicImportData<*mut T, U, V, W>,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<_Tp>>::construct_with_arg_allocator_8::<T, U, V, W>(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                *__args,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_with_arg_6::<T, U, V, W>(this, __args);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_with_3_args_2<_Args0: Copy, _Args1: Copy, _Args2: Copy, T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        __args: T,
        __args_2: U,
        __args_3: V,
    ) -> *mut _Tp
    where
        *mut _Tp: ConstructAtI32Pair<T, U, V, _Args0, _Args1, _Args2, (), 0>,
        Self: EmplaceBackSlowPathHeapObject<T, U, V, _Tp, _Args0, _Args1, _Args2>,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<_Tp>>::construct_with_3_args::<_, _Args0, _Args1, _Args2, _, _, _, _, (), 0>(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
                __args_2,
                __args_3,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            <Self as EmplaceBackSlowPathHeapObject<T, U, V, _Tp, _Args0, _Args1, _Args2>>::__emplace_back_slow_path(
                this, __args, __args_2, __args_3,
            );
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_ref<
        _Args0: Copy,
        _Args1: Copy,
        _Args3: Copy,
        _Args4: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
    >(
        this: *mut Self,
        __args: T,
        __args_2: U,
        __args_3: V,
        __args_4: W,
        __args_5: X,
    ) -> *mut _Tp
    where
        allocator_traits<allocator<_Tp>>:
            ConstructRelativeDateTimeFormatter<_Tp, T, U, V, W, X, _Args0, _Args1, *mut Y, _Args3, _Args4>,
        Self: EmplaceBackSlowPathString<T, U, V, W, X, _Tp, _Args0, _Args1, *mut Y, _Args3, _Args4>,
    {
        if Self::size(this) != Self::capacity(this) {
            <allocator_traits<allocator<_Tp>> as ConstructRelativeDateTimeFormatter<
                _Tp,
                T,
                U,
                V,
                W,
                X,
                _Args0,
                _Args1,
                *mut Y,
                _Args3,
                _Args4,
            >>::construct(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
                __args_2,
                __args_3,
                __args_4,
                __args_5,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            <Self as EmplaceBackSlowPathString<T, U, V, W, X, _Tp, _Args0, _Args1, *mut Y, _Args3, _Args4>>::__emplace_back_slow_path(this, __args, __args_2, __args_3, __args_4, __args_5);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_back_6(this: *mut Self, __args: *mut _Tp) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()> + Dtor<(), (), (), 0, 0, 0>,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<_Tp>>::construct_move_allocator(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_7(this, __args);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn emplace_back_8<_Args0: Copy, _Args2: Copy, T: Copy>(
        this: *mut Self,
        __args: _Args0,
        __args_2: *mut T,
        __args_3: _Args2,
    ) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        *mut _Tp: ConstructAtClassType<_Args0, *mut T, _Args2, _Args0, *mut T, _Args2>,
        _Tp: Dtor<(), (), (), 0, 0, 0> + NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::construct_with_3_args_allocator::<_, _Args0, *mut T, _Args2, _, _, _>(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
                __args_2,
                __args_3,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_8::<_Args0, _Args2, T>(this, __args, __args_2, __args_3);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_back_ref_2<_Args1: Copy, _Args2: Copy, T: Copy, U: Copy>(
        this: *mut Self,
        __args: *mut T,
        __args_2: *mut U,
        __args_3: *mut _Args2,
    ) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        *mut _Tp: ConstructAtClassType<T, U, *mut _Args2, *mut T, _Args1, _Args2>,
        _Tp: Dtor<(), (), (), 0, 0, 0> + NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::construct_with_3_args_allocator::<_, *mut T, _Args1, _Args2, _, _, _>(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                *__args,
                *__args_2,
                __args_3,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_ref_3::<_Args1, _Args2, T, U>(this, __args, __args_2, __args_3);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_back_ref_ref<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        __args: T,
        __args_2: U,
        __args_3: V,
        __args_4: W,
    ) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: NewWithIsolateAndState<T, U, V, W>,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<_Tp>>::construct_with_4_args::<_, _, T, _, _, _>(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
                __args_2,
                __args_3,
                __args_4,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_ref_ref::<T, U, V, W>(this, __args, __args_2, __args_3, __args_4);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn emplace_back_with_arg_13<T: Copy>(this: *mut Self, __args: T) -> *mut _Tp
    where
        __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<_Tp>, *mut _Tp>>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: Ctor<T, 0, (), (), (), (), (), (), (), (), (), ()>
            + Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>
            + Dtor<(), (), (), 0, 0, 0>,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::construct_with_arg_allocator_4::<_Tp, _>(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_with_arg_12::<T>(this, __args);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn emplace_back_with_arg_12<T: Copy>(this: *mut Self, __args: T) -> *mut _Tp
    where
        __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<_Tp>, *mut _Tp>>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: NewWithZone<T, (), false, (), (), false>
            + NewWithZone<*mut _Tp, (), false, (), (), false>
            + Dtor<(), (), (), 0, 0, 0>,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::construct_with_arg_allocator_2::<_Tp, _>(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_with_arg_10::<T>(this, __args);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn emplace_back_7(this: *mut Self, __args: *mut _Tp) -> *mut _Tp
    where
        __split_buffer<_Tp>: rt::Destroy,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<_Tp>>::construct_move_ref(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_5(this, __args);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn erase_ptr(this: *mut Self, __position: __wrap_iter<*const _Tp>) -> __wrap_iter<*mut _Tp> {
        rt::check!(!eq_wrap_iter_ptr(__position, Self::end_mut(this)), __libcpp_verbose_abort(c"%s".as_ptr(), c"vector.h:1104: libc++ Hardening assertion __position != end() failed: vector::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let ps = sub_wrap_iter(__position, Self::cbegin(this));
        let p = __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout).offset(ps);
        Self::__destruct_at_end(this, move_(p.add(1), __vector_layout::__end_ptr_mut(&raw mut (*this).__layout), p));
        Self::__make_iter(this, p)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn erase(this: *mut Self, __position: __wrap_iter<*const _Tp>) -> __wrap_iter<*mut _Tp>
    where
        _Tp: Dtor<(), (), (), 0, 0, 0> + OpAssign<*mut _Tp, (), (), ()>,
    {
        rt::check!(!eq_wrap_iter_ptr(__position, Self::end_mut(this)), __libcpp_verbose_abort(c"%s".as_ptr(), c"vector.h:1104: libc++ Hardening assertion __position != end() failed: vector::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let ps = sub_wrap_iter(__position, Self::cbegin(this));
        let p = __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout).offset(ps);
        Self::__destruct_at_end_ptr(
            this,
            move_ptr(p.add(1), __vector_layout::__end_ptr_mut(&raw mut (*this).__layout), p),
        );
        Self::__make_iter(this, p)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn erase_wrap_iter_ptr___wrap_iter(
        this: *mut Self,
        __first: __wrap_iter<*const _Tp>,
        __last: __wrap_iter<*const _Tp>,
    ) -> __wrap_iter<*mut _Tp>
    where
        _Tp: Dtor<(), (), (), 0, 0, 0> + OpAssign<*mut _Tp, (), (), ()>,
    {
        rt::check!(le_2(iterator::cmp(__first, __last), CmpUnspecifiedParam { _empty: 0 }), __libcpp_verbose_abort(c"%s".as_ptr(), c"vector.h:1114: libc++ Hardening assertion __first <= __last failed: vector::erase(first, last) called with invalid range\n".as_ptr()));
        let p = __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter(__first, Self::begin_mut(this)));
        if !eq_wrap_iter_wrap_iter(__first, __last) {
            Self::__destruct_at_end_ptr(
                this,
                move_ptr(
                    p.offset(sub_wrap_iter(__last, __first)),
                    __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                    p,
                ),
            );
        }
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn erase_wrap_iter(
        this: *mut Self,
        __first: __wrap_iter<*const _Tp>,
        __last: __wrap_iter<*const _Tp>,
    ) -> __wrap_iter<*mut _Tp> {
        rt::check!(le_2(iterator::cmp(__first, __last), CmpUnspecifiedParam { _empty: 0 }), __libcpp_verbose_abort(c"%s".as_ptr(), c"vector.h:1114: libc++ Hardening assertion __first <= __last failed: vector::erase(first, last) called with invalid range\n".as_ptr()));
        let p = __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter(__first, Self::begin_mut(this)));
        if !eq_wrap_iter_wrap_iter(__first, __last) {
            Self::__destruct_at_end(
                this,
                move_(
                    p.offset(sub_wrap_iter(__last, __first)),
                    __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                    p,
                ),
            );
        }
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn erase_wrap_iter_ptr___wrap_iter_2<const N: usize>(
        this: *mut Self,
        __first: __wrap_iter<*const _Tp>,
        __last: __wrap_iter<*const _Tp>,
    ) -> __wrap_iter<*mut _Tp> {
        rt::check!(le_2(iterator::cmp(__first, __last), CmpUnspecifiedParam { _empty: 0 }), __libcpp_verbose_abort(c"%s".as_ptr(), c"vector.h:1114: libc++ Hardening assertion __first <= __last failed: vector::erase(first, last) called with invalid range\n".as_ptr()));
        let p = __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter(__first, Self::begin_mut(this)));
        if !eq_wrap_iter_wrap_iter(__first, __last) {
            Self::__destruct_at_end(
                this,
                move_ptr_2::<_, N>(
                    p.offset(sub_wrap_iter(__last, __first)),
                    __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                    p,
                ),
            );
        }
        Self::__make_iter(this, p)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __move_range_4(this: *mut Self, __from_s: *mut _Tp, __from_e: *mut _Tp, __to: *mut _Tp)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _Tp: OpAssign<*mut _Tp, (), (), ()> + Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        let old_last = __vector_layout::__end_ptr_mut(&raw mut (*this).__layout);
        let n: isize = rt::ptr_diff(old_last, __to);
        {
            let mut i = __from_s.offset(n);
            rt::scoped!(VectorConstructTransaction<_Tp, allocator<_Tp>, Self>, tx = VectorConstructTransaction::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::new(this, rt::ptr_diff(__from_e, i) as usize));
            let mut pos = tx.__pos;
            while i < __from_e {
                allocator_traits::<allocator<_Tp>>::construct_with_arg_ref_3::<_, _, _, 0>(
                    *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                    pos,
                    i,
                );
                i = i.add(1);
                pos = pos.add(1);
                tx.__pos = pos;
            }
        }
        move_backward_ptr(__from_s, __from_s.offset(n), old_last);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __move_range(this: *mut Self, __from_s: *mut _Tp, __from_e: *mut _Tp, __to: *mut _Tp)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    {
        let old_last = __vector_layout::__end_ptr_mut(&raw mut (*this).__layout);
        let n: isize = rt::ptr_diff(old_last, __to);
        {
            let mut i = __from_s.offset(n);
            rt::scoped!(VectorConstructTransaction<_Tp, allocator<_Tp>, Self>, tx = VectorConstructTransaction::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::new(this, rt::ptr_diff(__from_e, i) as usize));
            let mut pos = tx.__pos;
            while i < __from_e {
                allocator_traits::<allocator<_Tp>>::construct_with_arg_ref(
                    *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                    pos,
                    *i,
                );
                i = i.add(1);
                pos = pos.add(1);
                tx.__pos = pos;
            }
        }
        move_backward(__from_s, __from_s.offset(n), old_last);
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __move_range_ptr(this: *mut Self, __from_s: *mut _Tp, __from_e: *mut _Tp, __to: *mut _Tp)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    {
        let old_last: *mut _Tp = __vector_layout::__end_ptr_mut(&raw mut (*this).__layout);
        let n: isize = rt::ptr_diff(old_last, __to);
        {
            let mut i = __from_s.offset(n);
            rt::scoped!(VectorConstructTransaction<_Tp, allocator<_Tp>, Self>, tx = VectorConstructTransaction::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::new(this, rt::ptr_diff(__from_e, i) as usize));
            let mut pos = tx.__pos;
            while i < __from_e {
                allocator_traits::construct_with_arg_allocator(
                    *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                    pos,
                    *i,
                );
                i = i.add(1);
                pos = pos.add(1);
                tx.__pos = pos;
            }
        }
        move_backward_ptr_ptr(__from_s, __from_s.offset(n), old_last);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __move_range_2(this: *mut Self, __from_s: *mut _Tp, __from_e: *mut _Tp, __to: *mut _Tp)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _Tp: OpAssign<*mut _Tp, (), (), ()> + NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        let old_last = __vector_layout::__end_ptr_mut(&raw mut (*this).__layout);
        let n: isize = rt::ptr_diff(old_last, __to);
        {
            let mut i = __from_s.offset(n);
            rt::scoped!(VectorConstructTransaction<_Tp, allocator<_Tp>, Self>, tx = VectorConstructTransaction::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::new(this, rt::ptr_diff(__from_e, i) as usize));
            let mut pos = tx.__pos;
            while i < __from_e {
                allocator_traits::construct_with_arg::<_, _, (), false, (), (), false>(
                    *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                    pos,
                    i,
                );
                i = i.add(1);
                pos = pos.add(1);
                tx.__pos = pos;
            }
        }
        move_backward_ptr(__from_s, __from_s.offset(n), old_last);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __move_range_6<const N: usize>(
        this: *mut Self,
        __from_s: *mut _Tp,
        __from_e: *mut _Tp,
        __to: *mut _Tp,
    ) where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    {
        let old_last = __vector_layout::__end_ptr_mut(&raw mut (*this).__layout);
        let n: isize = rt::ptr_diff(old_last, __to);
        {
            let mut i = __from_s.offset(n);
            rt::scoped!(VectorConstructTransaction<_Tp, allocator<_Tp>, Self>, tx = VectorConstructTransaction::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::new(this, rt::ptr_diff(__from_e, i) as usize));
            let mut pos = tx.__pos;
            while i < __from_e {
                allocator_traits::<allocator<_Tp>>::construct_with_arg_ref_2(
                    *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                    pos,
                    i,
                );
                i = i.add(1);
                pos = pos.add(1);
                tx.__pos = pos;
            }
        }
        move_backward_ptr_3::<_, N>(__from_s, __from_s.offset(n), old_last);
    }

    #[inline]
    pub unsafe fn __move_range_3(this: *mut Self, __from_s: *mut _Tp, __from_e: *mut _Tp, __to: *mut _Tp)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _Tp: NewWithZone<*mut _Tp, (), false, (), (), false> + OpAssign<*mut _Tp, (), (), ()>,
    {
        let old_last: *mut _Tp = __vector_layout::__end_ptr_mut(&raw mut (*this).__layout);
        let n: isize = rt::ptr_diff(old_last, __to);
        {
            let mut i = __from_s.offset(n);
            rt::scoped!(VectorConstructTransaction<_Tp, allocator<_Tp>, Self>, tx = VectorConstructTransaction::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::new(this, rt::ptr_diff(__from_e, i) as usize));
            let mut pos = tx.__pos;
            while i < __from_e {
                allocator_traits::construct_with_arg_allocator_2(
                    *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                    pos,
                    i,
                );
                i = i.add(1);
                pos = pos.add(1);
                tx.__pos = pos;
            }
        }
        move_backward_ptr_2(__from_s, __from_s.offset(n), old_last);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __move_range_5(this: *mut Self, __from_s: *mut _Tp, __from_e: *mut _Tp, __to: *mut _Tp)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    {
        let old_last = __vector_layout::__end_ptr_mut(&raw mut (*this).__layout);
        let n: isize = rt::ptr_diff(old_last, __to);
        {
            let mut i = __from_s.offset(n);
            rt::scoped!(VectorConstructTransaction<_Tp, allocator<_Tp>, Self>, tx = VectorConstructTransaction::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::new(this, rt::ptr_diff(__from_e, i) as usize));
            let mut pos = tx.__pos;
            while i < __from_e {
                allocator_traits::<allocator<_Tp>>::construct_with_arg_ref_2(
                    *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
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

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn emplace_ptr(
        this: *mut Self,
        __position: __wrap_iter<*const _Tp>,
        __args: *mut _Tp,
    ) -> __wrap_iter<*mut _Tp>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
    {
        let mut p: *mut _Tp = __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter(__position, Self::begin_mut(this)));
        if Self::size(this) != Self::capacity(this) {
            let end: *mut _Tp = __vector_layout::__end_ptr_mut(&raw mut (*this).__layout);
            if p == end {
                Self::__emplace_back_assume_capacity_ptr(this, __args);
            } else {
                rt::local!(tmp, __temp_value<_Tp>);
                __temp_value::construct_ptr(tmp, __vector_layout::__alloc_mut(&raw mut (*this).__layout), *__args);
                Self::__move_range_ptr(this, p, end, p.add(1));
                *p = *__temp_value::get(tmp);
            }
        } else {
            rt::scoped!(
                __split_buffer<_Tp>,
                v = __split_buffer::new_2(
                    Self::__recommend_2(this, Self::size(this).wrapping_add(1)),
                    rt::ptr_diff(p, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)) as usize,
                    *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
                )
            );
            __split_buffer::emplace_back_ptr(&raw mut v, __args);
            p = __vector_layout::__relocate_with_pivot_split_buffer_ref(&raw mut (*this).__layout, &raw mut v, p);
        }
        Self::__make_iter(this, p)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace<T: Copy>(
        this: *mut Self,
        __position: __wrap_iter<*const _Tp>,
        __args: *const _Tp,
    ) -> __wrap_iter<*mut _Tp>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        T: rt::Destroy + New<_Tp> + EmplaceBack<_Tp, *const _Tp>,
        __vector_layout<_Tp, allocator<_Tp>>: RelocateWithPivotU16<T, _Tp>,
    {
        let mut p = __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter(__position, Self::begin_mut(this)));
        if Self::size(this) != Self::capacity(this) {
            let end = __vector_layout::__end_ptr_mut(&raw mut (*this).__layout);
            if p == end {
                Self::__emplace_back_assume_capacity_2(this, __args);
            } else {
                rt::local!(
                    tmp = __temp_value::<_Tp>::construct(
                        __vector_layout::__alloc_mut(&raw mut (*this).__layout),
                        *__args
                    )
                );
                Self::__move_range(this, p, end, p.add(1));
                *p = *__temp_value::get(tmp);
            }
        } else {
            rt::scoped!(
                T,
                v = <T as New<_Tp>>::new(
                    Self::__recommend(this, Self::size(this).wrapping_add(1)),
                    rt::ptr_diff(p, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)) as usize,
                    *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
                )
            );
            <T as EmplaceBack<_Tp, *const _Tp>>::emplace_back(&raw mut v, __args);
            p = <__vector_layout<_Tp, allocator<_Tp>> as RelocateWithPivotU16<T, _Tp>>::__relocate_with_pivot(
                &raw mut (*this).__layout,
                &raw mut v,
                p,
            );
        }
        Self::__make_iter(this, p)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_move(
        this: *mut Self,
        __position: __wrap_iter<*const _Tp>,
        __args: *mut _Tp,
    ) -> __wrap_iter<*mut _Tp>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
    {
        let mut p = __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter(__position, Self::begin_mut(this)));
        if Self::size(this) != Self::capacity(this) {
            let end = __vector_layout::__end_ptr_mut(&raw mut (*this).__layout);
            if p == end {
                Self::__emplace_back_assume_capacity_move_2(this, __args);
            } else {
                rt::local!(
                    tmp = __temp_value::<_Tp>::construct(
                        __vector_layout::__alloc_mut(&raw mut (*this).__layout),
                        *__args
                    )
                );
                Self::__move_range(this, p, end, p.add(1));
                *p = *__temp_value::get(tmp);
            }
        } else {
            rt::scoped!(
                __split_buffer<_Tp>,
                v = __split_buffer::new(
                    Self::__recommend(this, Self::size(this).wrapping_add(1)),
                    rt::ptr_diff(p, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)) as usize,
                    *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
                )
            );
            __split_buffer::emplace_back_move(&raw mut v, __args);
            p = __vector_layout::__relocate_with_pivot(&raw mut (*this).__layout, &raw mut v, p);
        }
        Self::__make_iter(this, p)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_wrap_iter_2<const N: usize>(
        this: *mut Self,
        __position: __wrap_iter<*const _Tp>,
        __args: *mut _Tp,
    ) -> __wrap_iter<*mut _Tp>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: OpAssign<*mut _Tp, (), (), ()>,
    {
        let mut p = __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter(__position, Self::begin_mut(this)));
        if Self::size(this) != Self::capacity(this) {
            let end = __vector_layout::__end_ptr_mut(&raw mut (*this).__layout);
            if p == end {
                Self::__emplace_back_assume_capacity_move(this, __args);
            } else {
                rt::local!(
                    tmp = __temp_value::<_Tp>::construct_allocator_2(
                        __vector_layout::__alloc_mut(&raw mut (*this).__layout),
                        __args
                    )
                );
                Self::__move_range_6::<N>(this, p, end, p.add(1));
                <_Tp as OpAssign<*mut _Tp, (), (), ()>>::op_assign(p, __temp_value::get(tmp));
            }
        } else {
            rt::scoped!(
                __split_buffer<_Tp>,
                v = __split_buffer::new(
                    Self::__recommend(this, Self::size(this).wrapping_add(1)),
                    rt::ptr_diff(p, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)) as usize,
                    *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
                )
            );
            __split_buffer::emplace_back_move_2::<N>(&raw mut v, __args);
            p = __vector_layout::__relocate_with_pivot(&raw mut (*this).__layout, &raw mut v, p);
        }
        Self::__make_iter(this, p)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn emplace_wrap_iter(
        this: *mut Self,
        __position: __wrap_iter<*const _Tp>,
        __args: *mut _Tp,
    ) -> __wrap_iter<*mut _Tp>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        __temp_value<_Tp>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
        _Tp: OpAssign<*mut _Tp, (), (), ()>
            + Dtor<(), (), (), 0, 0, 0>
            + NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        let mut p = __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter(__position, Self::begin_mut(this)));
        if Self::size(this) != Self::capacity(this) {
            let end = __vector_layout::__end_ptr_mut(&raw mut (*this).__layout);
            if p == end {
                Self::__emplace_back_assume_capacity(this, __args);
            } else {
                rt::object!(
                    tmp = __temp_value::<_Tp>::construct_allocator(
                        __vector_layout::__alloc_mut(&raw mut (*this).__layout),
                        __args
                    )
                );
                Self::__move_range_2(this, p, end, p.add(1));
                <_Tp as OpAssign<*mut _Tp, (), (), ()>>::op_assign(p, __temp_value::get(tmp));
            }
        } else {
            rt::scoped!(
                __split_buffer<_Tp>,
                v = __split_buffer::new(
                    Self::__recommend(this, Self::size(this).wrapping_add(1)),
                    rt::ptr_diff(p, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)) as usize,
                    *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
                )
            );
            __split_buffer::<_Tp>::emplace_back(&raw mut v, __args);
            p = __vector_layout::<_Tp, allocator<_Tp>>::__relocate_with_pivot_split_buffer_ref_2(
                &raw mut (*this).__layout,
                &raw mut v,
                p,
            );
        }
        Self::__make_iter(this, p)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_wrap_iter_3(
        this: *mut Self,
        __position: __wrap_iter<*const _Tp>,
        __args: *mut _Tp,
    ) -> __wrap_iter<*mut _Tp>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        __temp_value<_Tp>: rt::Destroy,
        _Tp: OpAssign<*mut _Tp, (), (), ()>
            + Dtor<(), (), (), 0, 0, 0>
            + Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        let mut p = __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter(__position, Self::begin_mut(this)));
        if Self::size(this) != Self::capacity(this) {
            let end = __vector_layout::__end_ptr_mut(&raw mut (*this).__layout);
            if p == end {
                Self::__emplace_back_assume_capacity_move_3(this, __args);
            } else {
                rt::object!(
                    tmp = __temp_value::<_Tp>::construct_allocator_3(
                        __vector_layout::__alloc_mut(&raw mut (*this).__layout),
                        __args
                    )
                );
                Self::__move_range_4(this, p, end, p.add(1));
                <_Tp as OpAssign<*mut _Tp, (), (), ()>>::op_assign(p, __temp_value::get(tmp));
            }
        } else {
            rt::scoped!(
                __split_buffer<_Tp>,
                v = __split_buffer::new(
                    Self::__recommend(this, Self::size(this).wrapping_add(1)),
                    rt::ptr_diff(p, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)) as usize,
                    *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
                )
            );
            __split_buffer::<_Tp>::emplace_back_move_3(&raw mut v, __args);
            p = __vector_layout::<_Tp, allocator<_Tp>>::__relocate_with_pivot_split_buffer_ref_3(
                &raw mut (*this).__layout,
                &raw mut v,
                p,
            );
        }
        Self::__make_iter(this, p)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __insert_with_size_wrap_iter<_Iterator: Copy>(
        this: *mut Self,
        __position: __wrap_iter<*const _Tp>,
        __first: _Iterator,
        __last: _Iterator,
        __n: isize,
    ) -> __wrap_iter<*mut _Tp>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy + ConstructAtEndWithSizeI8<_Iterator>,
        *mut _Iterator: Advance,
        _Iterator: UnwrapRange<*mut i8>,
        *mut allocator<_Tp>: UninitializedAllocatorCopyImpl<*mut i8, _Tp, *mut _Tp>,
        Self: InsertAssignNUnchecked<_Iterator, _Tp>,
    {
        let mut p = __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter(__position, Self::begin_mut(this)));
        if __n > 0 {
            if __n <= __vector_layout::__remaining_capacity(&raw const (*this).__layout) as isize {
                let end = __vector_layout::__end_ptr_mut(&raw mut (*this).__layout);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = next(__first, dx);
                    Self::__construct_at_end_first_2::<_Iterator, *mut i8>(
                        this,
                        m,
                        __last,
                        __n.wrapping_sub(dx) as usize,
                    );
                    if dx > 0 {
                        Self::__move_range(this, p, old_last, p.offset(__n));
                        <Self as InsertAssignNUnchecked<_Iterator, _Tp>>::__insert_assign_n_unchecked(
                            this, __first, dx, p,
                        );
                    }
                } else {
                    Self::__move_range(this, p, old_last, p.offset(__n));
                    <Self as InsertAssignNUnchecked<_Iterator, _Tp>>::__insert_assign_n_unchecked(
                        this, __first, __n, p,
                    );
                }
            } else {
                rt::scoped!(
                    __split_buffer<_Tp>,
                    v = __split_buffer::new(
                        Self::__recommend(this, Self::size(this).wrapping_add(__n as usize)),
                        rt::ptr_diff(p, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)) as usize,
                        *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
                    )
                );
                <__split_buffer<_Tp> as ConstructAtEndWithSizeI8<_Iterator>>::__construct_at_end_with_size(
                    &raw mut v,
                    __first,
                    __n as usize,
                );
                p = __vector_layout::__relocate_with_pivot(&raw mut (*this).__layout, &raw mut v, p);
            }
        }
        Self::__make_iter(this, p)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __insert_with_size<_Iterator: Copy, T: Copy>(
        this: *mut Self,
        __position: __wrap_iter<*const _Tp>,
        __first: _Iterator,
        __last: _Iterator,
        __n: isize,
    ) -> __wrap_iter<*mut _Tp>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy + ConstructAtEndWithSize<_Iterator>,
        *mut _Iterator: Advance,
        _Iterator: UnwrapRange<T> + CopyN<*mut _Tp>,
        T: UnwrapRange<T> + CopyTrivialImpl<_Tp>,
        __unwrap_iter_impl<T>: Rewrap<T, T>,
    {
        let mut p = __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter(__position, Self::begin_mut(this)));
        if __n > 0 {
            if __n <= __vector_layout::__remaining_capacity(&raw const (*this).__layout) as isize {
                let end = __vector_layout::__end_ptr_mut(&raw mut (*this).__layout);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = next(__first, dx);
                    Self::__construct_at_end_first::<_Iterator, T>(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__move_range(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_3::<_Iterator>(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_3::<_Iterator>(this, __first, __n, p);
                }
            } else {
                rt::scoped!(
                    __split_buffer<_Tp>,
                    v = __split_buffer::new(
                        Self::__recommend(this, Self::size(this).wrapping_add(__n as usize)),
                        rt::ptr_diff(p, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)) as usize,
                        *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
                    )
                );
                <__split_buffer<_Tp> as ConstructAtEndWithSize<_Iterator>>::__construct_at_end_with_size(
                    &raw mut v,
                    __first,
                    __n as usize,
                );
                p = __vector_layout::__relocate_with_pivot(&raw mut (*this).__layout, &raw mut v, p);
            }
        }
        Self::__make_iter(this, p)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __insert_with_size_2(
        this: *mut Self,
        __position: __wrap_iter<*const _Tp>,
        __first: __wrap_iter<*const _Tp>,
        __last: __wrap_iter<*const _Tp>,
        __n: isize,
    ) -> __wrap_iter<*mut _Tp>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: OpAssign<*mut _Tp, (), (), ()>
            + OpAssign<*const _Tp, (), (), ()>
            + Dtor<(), (), (), 0, 0, 0>
            + NewWithZone<*const _Tp, (), false, (), (), false>
            + NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        let mut p = __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter(__position, Self::begin_mut(this)));
        if __n > 0 {
            if __n <= __vector_layout::__remaining_capacity(&raw const (*this).__layout) as isize {
                let end = __vector_layout::__end_ptr_mut(&raw mut (*this).__layout);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = next(__first, dx);
                    Self::__construct_at_end_first_2(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__move_range_2(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_2::<_, _, __unwrap_iter_impl<__wrap_iter<*const _Tp>>>(
                            this, __first, dx, p,
                        );
                    }
                } else {
                    Self::__move_range_2(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_2::<_, _, __unwrap_iter_impl<__wrap_iter<*const _Tp>>>(
                        this, __first, __n, p,
                    );
                }
            } else {
                rt::scoped!(
                    __split_buffer<_Tp>,
                    v = __split_buffer::new(
                        Self::__recommend(this, Self::size(this).wrapping_add(__n as usize)),
                        rt::ptr_diff(p, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)) as usize,
                        *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<_Tp>::__construct_at_end_with_size_wrap_iter_4(&raw mut v, __first, __n as usize);
                p = __vector_layout::<_Tp, allocator<_Tp>>::__relocate_with_pivot_split_buffer_ref_2(
                    &raw mut (*this).__layout,
                    &raw mut v,
                    p,
                );
            }
        }
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn __insert_with_size_ptr<_Iterator: Copy, T: Copy, U: Copy>(
        this: *mut Self,
        __position: __wrap_iter<*const _Tp>,
        __first: _Iterator,
        __last: _Iterator,
        __n: isize,
    ) -> __wrap_iter<*mut _Tp>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        *mut _Iterator: Advance,
        _Iterator: UnwrapRange<T> + Add + Deref<*mut _Tp, 0> + Inc,
        *mut allocator<_Tp>: UninitializedAllocatorCopyImplString<T, _Tp, *mut _Tp>,
        Self: MoveRange<_Tp>,
        __copy_impl: CallWithFirstCopyableAny<T, _Tp, *mut _Tp>,
        U: Rewrap<_Iterator, T>,
        _Tp: NewWithZone<*const _Tp, (), false, (), (), false>,
        __vector_layout<_Tp, allocator<_Tp>>: RelocateWithPivot<_Tp>,
    {
        let mut p: *mut _Tp = __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter(__position, Self::begin_mut(this)));
        if __n > 0 {
            if __n <= __vector_layout::__remaining_capacity(&raw const (*this).__layout) as isize {
                let end: *mut _Tp = __vector_layout::__end_ptr_mut(&raw mut (*this).__layout);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m: _Iterator = next(__first, dx);
                    Self::__construct_at_end_first_3::<_Iterator, T>(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        <Self as MoveRange<_Tp>>::__move_range(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_4::<_Iterator, T, U>(this, __first, dx, p);
                    }
                } else {
                    <Self as MoveRange<_Tp>>::__move_range(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_4::<_Iterator, T, U>(this, __first, __n, p);
                }
            } else {
                rt::scoped!(
                    __split_buffer<_Tp>,
                    v = __split_buffer::new_2(
                        Self::__recommend_2(this, Self::size(this).wrapping_add(__n as usize)),
                        rt::ptr_diff(p, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)) as usize,
                        *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<_Tp>::__construct_at_end_with_size_2::<_Iterator>(&raw mut v, __first, __n as usize);
                p = <__vector_layout<_Tp, allocator<_Tp>> as RelocateWithPivot<_Tp>>::__relocate_with_pivot(
                    &raw mut (*this).__layout,
                    &raw mut v,
                    p,
                );
            }
        }
        Self::__make_iter(this, p)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __insert_with_size_move_iterator(
        this: *mut Self,
        __position: __wrap_iter<*const _Tp>,
        __first: move_iterator<__wrap_iter<*mut _Tp>>,
        __last: move_iterator<__wrap_iter<*mut _Tp>>,
        __n: isize,
    ) -> __wrap_iter<*mut _Tp>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>
            + OpAssign<*mut _Tp, (), (), ()>
            + Dtor<(), (), (), 0, 0, 0>,
    {
        let mut p = __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter(__position, Self::begin_mut(this)));
        if __n > 0 {
            if __n <= __vector_layout::__remaining_capacity(&raw const (*this).__layout) as isize {
                let end = __vector_layout::__end_ptr_mut(&raw mut (*this).__layout);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = next(__first, dx);
                    Self::__construct_at_end_first_ptr_wrap_iter(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__move_range_4(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_2::<
                            _,
                            _,
                            UnwrapIterImplFalse<move_iterator<__wrap_iter<*mut _Tp>>>,
                        >(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range_4(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_2::<
                        _,
                        _,
                        UnwrapIterImplFalse<move_iterator<__wrap_iter<*mut _Tp>>>,
                    >(this, __first, __n, p);
                }
            } else {
                rt::scoped!(
                    __split_buffer<_Tp>,
                    v = __split_buffer::new(
                        Self::__recommend(this, Self::size(this).wrapping_add(__n as usize)),
                        rt::ptr_diff(p, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)) as usize,
                        *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<_Tp>::__construct_at_end_with_size_move_iterator_2::<__wrap_iter<*mut _Tp>>(
                    &raw mut v,
                    __first,
                    __n as usize,
                );
                p = __vector_layout::<_Tp, allocator<_Tp>>::__relocate_with_pivot_split_buffer_ref_3(
                    &raw mut (*this).__layout,
                    &raw mut v,
                    p,
                );
            }
        }
        Self::__make_iter(this, p)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __insert_with_size_move_iterator_2(
        this: *mut Self,
        __position: __wrap_iter<*const _Tp>,
        __first: move_iterator<__wrap_iter<*mut _Tp>>,
        __last: move_iterator<__wrap_iter<*mut _Tp>>,
        __n: isize,
    ) -> __wrap_iter<*mut _Tp>
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        _Tp: NewWithZone<*mut _Tp, (), false, (), (), false>
            + OpAssign<*mut _Tp, (), (), ()>
            + Dtor<(), (), (), 0, 0, 0>,
    {
        let mut p = __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter(__position, Self::begin_mut(this)));
        if __n > 0 {
            if __n <= __vector_layout::__remaining_capacity(&raw const (*this).__layout) as isize {
                let end = __vector_layout::__end_ptr_mut(&raw mut (*this).__layout);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = next(__first, dx);
                    Self::__construct_at_end_first_2(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__move_range_2(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_2::<
                            _,
                            _,
                            UnwrapIterImplFalse<move_iterator<__wrap_iter<*mut _Tp>>>,
                        >(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range_2(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_2::<
                        _,
                        _,
                        UnwrapIterImplFalse<move_iterator<__wrap_iter<*mut _Tp>>>,
                    >(this, __first, __n, p);
                }
            } else {
                rt::scoped!(
                    __split_buffer<_Tp>,
                    v = __split_buffer::new(
                        Self::__recommend(this, Self::size(this).wrapping_add(__n as usize)),
                        rt::ptr_diff(p, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)) as usize,
                        *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<_Tp>::__construct_at_end_with_size_move_iterator::<__wrap_iter<*mut _Tp>>(
                    &raw mut v,
                    __first,
                    __n as usize,
                );
                p = __vector_layout::<_Tp, allocator<_Tp>>::__relocate_with_pivot_split_buffer_ref_2(
                    &raw mut (*this).__layout,
                    &raw mut v,
                    p,
                );
            }
        }
        Self::__make_iter(this, p)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn resize(this: *mut Self, __new_size: usize)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        allocator_traits<allocator<_Tp>>: memory::Construct<allocator<_Tp>, _Tp>,
    {
        let current_size = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__construct_at_end(this, __new_size.wrapping_sub(current_size));
            } else {
                rt::scoped!(
                    __split_buffer<_Tp>,
                    v = __split_buffer::new(
                        Self::__recommend(this, __new_size),
                        current_size,
                        *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<_Tp>::__construct_at_end(&raw mut v, __new_size.wrapping_sub(current_size));
                __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end(this, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout).add(__new_size));
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn resize_usize(this: *mut Self, __new_size: usize)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
        allocator_traits<allocator<_Tp>>: memory::Construct<allocator<_Tp>, _Tp>,
        _Tp: Dtor<(), (), (), 0, 0, 0> + NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        let current_size = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__construct_at_end(this, __new_size.wrapping_sub(current_size));
            } else {
                rt::scoped!(
                    __split_buffer<_Tp>,
                    v = __split_buffer::new(
                        Self::__recommend(this, __new_size),
                        current_size,
                        *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<_Tp>::__construct_at_end(&raw mut v, __new_size.wrapping_sub(current_size));
                __vector_layout::<_Tp, allocator<_Tp>>::__relocate_split_buffer(&raw mut (*this).__layout, &raw mut v);
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end_ptr(
                this,
                __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout).add(__new_size),
            );
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn resize_with_value(this: *mut Self, __new_size: usize, __x: *const _Tp)
    where
        VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
        __split_buffer<_Tp>: rt::Destroy,
    {
        let current_size = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__construct_at_end_with_value(this, __new_size.wrapping_sub(current_size), __x);
            } else {
                rt::scoped!(
                    __split_buffer<_Tp>,
                    v = __split_buffer::new(
                        Self::__recommend(this, __new_size),
                        current_size,
                        *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::__construct_at_end_with_value(&raw mut v, __new_size.wrapping_sub(current_size), __x);
                __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end(this, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout).add(__new_size));
        }
    }

    #[inline]
    pub unsafe fn swap(this: *mut Self, __x: *mut Self) {
        rt::check!(crate::lib::memory::eq(*__vector_layout::__alloc_mut(&raw mut (*this).__layout), *__vector_layout::__alloc_mut(&raw mut (*__x).__layout)), __libcpp_verbose_abort(c"%s".as_ptr(), c"vector.h:1312: libc++ Hardening assertion __alloc_traits::propagate_on_container_swap::value || __layout_.__alloc() == __x.__layout_.__alloc() failed: vector::swap: Either propagate_on_container_swap must be true or the allocators must compare equal\n".as_ptr()));
        __vector_layout::__swap(&raw mut (*this).__layout, &raw mut (*__x).__layout);
    }
}

impl<_Tp: Copy, _Allocator: Copy> vector<_Tp, _Allocator> {
    #[inline]
    pub unsafe fn with_n_and_value(__n: usize, __a: _Allocator) -> Self
    where
        VectorConstructTransaction<_Tp, _Allocator, Self>: rt::Destroy,
        Self: Vallocate,
        allocator_traits<_Allocator>: memory::Construct<_Allocator, _Tp>,
    {
        let mut this = Self { __layout: __vector_layout::with_value(__a), _of: PhantomData };
        let mut guard = rt::room::<
            __exception_guard_noexceptions<vector_destroy_vector<_Tp, _Allocator, vector<_Tp, _Allocator>>>,
        >();
        __make_exception_guard(
            &raw mut guard,
            vector_destroy_vector::<_Tp, _Allocator, vector<_Tp, _Allocator>>::new(&raw mut this),
        );
        if __n > 0 {
            <Self as Vallocate>::__vallocate(&raw mut this, __n);
            Self::__construct_at_end(&raw mut this, __n);
        }
        __exception_guard_noexceptions::__complete(&raw mut guard);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        vector_destroy_vector<_Tp, _Allocator, Self>: Call,
    {
        <vector_destroy_vector<_Tp, _Allocator, Self> as Call>::call(&mut vector_destroy_vector::<
            _Tp,
            _Allocator,
            vector<_Tp, _Allocator>,
        >::new(this));
    }

    #[cfg(not(feature = "libv8.so"))]
    ///
    /// [vector.capacity], capacity
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __vector_layout::__size(&raw const (*this).__layout) }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { __vector_layout::__capacity(&raw const (*this).__layout) }

    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits::<_Allocator>::max_size::<_, _Tp>(*__vector_layout::__alloc(&raw const (*this).__layout))
            .min(isize::MAX as usize)
    }

    ///
    /// element access
    #[inline]
    pub unsafe fn index_mut(this: *mut Self, __n: usize) -> *mut _Tp {
        rt::check!(
            __n < Self::size(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"vector.h:415: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout).add(__n)
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__base_destruct_at_end_ptr(this, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout));
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_ptr(this: *mut Self, __new_last: *mut _Tp) {
        let soon_to_be_end = __new_last;
        __vector_layout::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
    }

    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __throw_length_error_2(c"vector".as_ptr()) }

    #[inline]
    pub unsafe fn __construct_at_end(this: *mut Self, __n: usize)
    where
        VectorConstructTransaction<_Tp, _Allocator, Self>: rt::Destroy,
        allocator_traits<_Allocator>: memory::Construct<_Allocator, _Tp>,
    {
        rt::scoped!(VectorConstructTransaction<_Tp, _Allocator, Self>, tx = VectorConstructTransaction::<_Tp, _Allocator, vector<_Tp, _Allocator>>::new(this, __n));
        let new_end = tx.__new_end;
        let mut pos = tx.__pos;
        while pos as *const _Tp != new_end {
            <allocator_traits<_Allocator> as memory::Construct<_Allocator, _Tp>>::construct(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                pos,
            );
            pos = pos.add(1);
            tx.__pos = pos;
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<_Allocator: Copy> vector_2<i32, _Allocator> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with_n(__n: usize, __a: _Allocator) -> Self
    where
        VectorConstructTransaction<i32, _Allocator, Self>: rt::Destroy,
        _Allocator: Allocate<i32>,
    {
        let mut this = Self { __layout: __vector_layout_2::new(__a) };
        let mut guard = rt::room::<
            __exception_guard_noexceptions<vector_destroy_vector<i32, _Allocator, vector_2<i32, _Allocator>>>,
        >();
        __make_exception_guard(
            &raw mut guard,
            vector_destroy_vector::<i32, _Allocator, vector_2<i32, _Allocator>>::new(&raw mut this),
        );
        if __n > 0 {
            Self::__vallocate(&raw mut this, __n);
            Self::__construct_at_end(&raw mut this, __n);
        }
        __exception_guard_noexceptions::__complete(&raw mut guard);
        this
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: *const i32)
    where
        __split_buffer_2<i32, _Allocator>: rt::Destroy,
        _Allocator: Allocate<i32>,
    {
        Self::emplace_back(this, __x);
    }

    #[cfg(feature = "unittests")]
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path(this: *mut Self, __args: *const i32) -> *mut i32
    where
        __split_buffer_2<i32, _Allocator>: rt::Destroy,
        _Allocator: Allocate<i32>,
    {
        rt::scoped!(__split_buffer_2<i32, _Allocator>, v = __split_buffer_2::<i32, _Allocator>::new(Self::__recommend(this, Self::size(this).wrapping_add(1)), Self::size(this), *__vector_layout_2::__alloc_mut(&raw mut (*this).__layout)));
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_2::end(&raw mut v.base);
        allocator_traits::<_Allocator>::construct_with_arg_ref(
            __vector_layout_2::__alloc_mut(&raw mut (*this).__layout),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_2::__set_sentinel(&raw mut v.base, end);
        __vector_layout_2::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn emplace_back(this: *mut Self, __args: *const i32) -> *mut i32
    where
        __split_buffer_2<i32, _Allocator>: rt::Destroy,
        _Allocator: Allocate<i32>,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<_Allocator>::construct_with_arg_ref(
                __vector_layout_2::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout_2::__end_ptr(&raw mut (*this).__layout),
                *__args,
            );
            __vector_layout_2::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path(this, __args);
        }
        __vector_layout_2::__end_ptr(&raw mut (*this).__layout).sub(1)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> vector<RehashEntry<T>, allocator<RehashEntry<T>>> {
    #[inline]
    pub unsafe fn with_n_and_value_rehash_entry(__n: usize, __x: *const RehashEntry<T>) -> Self
    where
        VectorConstructTransaction<RehashEntry<T>, allocator<RehashEntry<T>>, Self>: rt::Destroy,
    {
        let mut this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        let mut guard = rt::room::<
            __exception_guard_noexceptions<
                vector_destroy_vector<
                    RehashEntry<T>,
                    allocator<RehashEntry<T>>,
                    vector<RehashEntry<T>, allocator<RehashEntry<T>>>,
                >,
            >,
        >();
        __make_exception_guard(
            &raw mut guard,
            vector_destroy_vector::<
                RehashEntry<T>,
                allocator<RehashEntry<T>>,
                vector<RehashEntry<T>, allocator<RehashEntry<T>>>,
            >::new(&raw mut this),
        );
        if __n > 0 {
            Self::__vallocate(&raw mut this, __n);
            Self::__construct_at_end_with_value_2(&raw mut this, __n, __x);
        }
        __exception_guard_noexceptions::__complete(&raw mut guard);
        this
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn with_n_and_value_vector(__n: usize, __x: *const vector<T, allocator<T>>) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        VectorConstructTransaction<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>, Self>: rt::Destroy,
    {
        let mut this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        let mut guard = rt::room::<
            __exception_guard_noexceptions<
                vector_destroy_vector<
                    vector<T, allocator<T>>,
                    allocator<vector<T, allocator<T>>>,
                    vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                >,
            >,
        >();
        __make_exception_guard(
            &raw mut guard,
            vector_destroy_vector::<
                vector<T, allocator<T>>,
                allocator<vector<T, allocator<T>>>,
                vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
            >::new(&raw mut this),
        );
        if __n > 0 {
            Self::__vallocate(&raw mut this, __n);
            Self::__construct_at_end_with_value_vector(&raw mut this, __n, __x);
        }
        __exception_guard_noexceptions::__complete(&raw mut guard);
        this
    }

    #[inline]
    pub unsafe fn destroy_5(this: *mut Self)
    where
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        vector_destroy_vector::<
            vector<T, allocator<T>>,
            allocator<vector<T, allocator<T>>>,
            vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
        >::call_3(&mut vector_destroy_vector::<
            vector<T, allocator<T>>,
            allocator<vector<T, allocator<T>>>,
            vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
        >::new(this));
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn new_copy_vector_vector(__x: *const Self) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        VectorConstructTransaction<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>, Self>: rt::Destroy,
    {
        let mut this = Self {
            __layout: __vector_layout::with_allocator(allocator_traits::select_on_container_copy_construction(
                *__vector_layout::__alloc(&raw const (*__x).__layout),
            )),
            _of: PhantomData,
        };
        Self::__init_with_size_vector(
            &raw mut this,
            __vector_layout::__begin_ptr(&raw const (*__x).__layout),
            __vector_layout::__end_ptr(&raw const (*__x).__layout),
            Self::size(__x),
        );
        this
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn from_initializer_list_vector(__il: initializer_list<vector<T, allocator<T>>>) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        VectorConstructTransaction<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>, Self>: rt::Destroy,
    {
        let mut this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        Self::__init_with_size_vector(&raw mut this, __il.begin(), __il.end(), __il.size());
        this
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn push_back_copy_vector(this: *mut Self, __x: *const vector<T, allocator<T>>)
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        __split_buffer<vector<T, allocator<T>>>: rt::Destroy,
    {
        Self::emplace_back_vector(this, __x);
    }

    #[inline]
    pub unsafe fn clear_3(this: *mut Self)
    where
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        Self::__base_destruct_at_end_vector(this, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout));
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __init_with_size_vector(
        this: *mut Self,
        __first: *const vector<T, allocator<T>>,
        __last: *const vector<T, allocator<T>>,
        __n: usize,
    ) where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        VectorConstructTransaction<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>, Self>: rt::Destroy,
    {
        let mut guard = rt::room::<
            __exception_guard_noexceptions<
                vector_destroy_vector<
                    vector<T, allocator<T>>,
                    allocator<vector<T, allocator<T>>>,
                    vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                >,
            >,
        >();
        __make_exception_guard(
            &raw mut guard,
            vector_destroy_vector::<
                vector<T, allocator<T>>,
                allocator<vector<T, allocator<T>>>,
                vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
            >::new(this),
        );
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_first_vector(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_vector(this: *mut Self, __new_last: *mut vector<T, allocator<T>>)
    where
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        let mut soon_to_be_end = __vector_layout::__end_ptr_mut(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<vector<T, allocator<T>>>>::destroy_vector(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        __vector_layout::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __construct_at_end_with_value_vector(this: *mut Self, __n: usize, __x: *const vector<T, allocator<T>>)
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        VectorConstructTransaction<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>, Self>: rt::Destroy,
    {
        rt::scoped!(
            VectorConstructTransaction<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>, Self>,
            tx = VectorConstructTransaction::<
                vector<T, allocator<T>>,
                allocator<vector<T, allocator<T>>>,
                vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
            >::new(this, __n)
        );
        let new_end = tx.__new_end;
        let mut pos = tx.__pos;
        while pos as *const vector<T, allocator<T>> != new_end {
            allocator_traits::construct_vector(*__vector_layout::__alloc_mut(&raw mut (*this).__layout), pos, __x);
            pos = pos.add(1);
            tx.__pos = pos;
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __construct_at_end_first_vector(
        this: *mut Self,
        __first: *const vector<T, allocator<T>>,
        __last: *const vector<T, allocator<T>>,
        __n: usize,
    ) where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        VectorConstructTransaction<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>, Self>: rt::Destroy,
    {
        rt::scoped!(
            VectorConstructTransaction<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>, Self>,
            tx = VectorConstructTransaction::<
                vector<T, allocator<T>>,
                allocator<vector<T, allocator<T>>>,
                vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
            >::new(this, __n)
        );
        tx.__pos = __uninitialized_allocator_copy_vector(
            __vector_layout::__alloc_mut(&raw mut (*this).__layout),
            __first,
            __last,
            tx.__pos,
        );
    }

    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_6<_Args0: Copy, _Args1: Copy>(
        this: *mut Self,
        __args: *mut _Args1,
        __args_2: *mut _Args1,
    ) -> *mut vector<T, allocator<T>>
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        __split_buffer<vector<T, allocator<T>>>: rt::Destroy,
        _Args1: Distance + UnwrapRange<*const T>,
    {
        rt::scoped!(
            __split_buffer<vector<T, allocator<T>>>,
            v = __split_buffer::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::<allocator<vector<T, allocator<T>>>>::construct_with_2_args::<
            vector<T, allocator<T>>,
            _Args0,
            _Args1,
            allocator<vector<T, allocator<T>>>,
            _Args1,
            _Args1,
        >(*__vector_layout::__alloc_mut(&raw mut (*this).__layout), end, *__args, *__args_2);
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_vector(
        this: *mut Self,
        __args: *const vector<T, allocator<T>>,
    ) -> *mut vector<T, allocator<T>>
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        __split_buffer<vector<T, allocator<T>>>: rt::Destroy,
    {
        rt::scoped!(
            __split_buffer<vector<T, allocator<T>>>,
            v = __split_buffer::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::construct_vector(*__vector_layout::__alloc_mut(&raw mut (*this).__layout), end, __args);
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_back_vector(
        this: *mut Self,
        __args: *const vector<T, allocator<T>>,
    ) -> *mut vector<T, allocator<T>>
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        __split_buffer<vector<T, allocator<T>>>: rt::Destroy,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::construct_vector(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_vector(this, __args);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> vector<DictionaryEntry<T>, allocator<DictionaryEntry<T>>> {
    #[inline]
    pub unsafe fn with_first_first_2_raw_hash_set_iterators_2(
        __first: raw_hash_set_iterator<FlatHashSetPolicy<DictionaryEntry<T>>, DictionaryEntry<T>>,
        __last: raw_hash_set_iterator<FlatHashSetPolicy<DictionaryEntry<T>>, DictionaryEntry<T>>,
    ) -> Self
    where
        VectorConstructTransaction<DictionaryEntry<T>, allocator<DictionaryEntry<T>>, Self>: rt::Destroy,
        DictionaryEntry<T>: NewWithZone<*const DictionaryEntry<T>, (), false, (), (), false>,
    {
        let mut this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        let n = distance_3(__first, __last) as usize;
        Self::__init_with_size_raw_hash_set_iterator(&raw mut this, __first, __last, n);
        this
    }

    #[inline]
    pub unsafe fn __init_with_size_raw_hash_set_iterator(
        this: *mut Self,
        __first: raw_hash_set_iterator<FlatHashSetPolicy<DictionaryEntry<T>>, DictionaryEntry<T>>,
        __last: raw_hash_set_iterator<FlatHashSetPolicy<DictionaryEntry<T>>, DictionaryEntry<T>>,
        __n: usize,
    ) where
        VectorConstructTransaction<DictionaryEntry<T>, allocator<DictionaryEntry<T>>, Self>: rt::Destroy,
        DictionaryEntry<T>: NewWithZone<*const DictionaryEntry<T>, (), false, (), (), false>,
    {
        let mut guard = rt::room::<
            __exception_guard_noexceptions<
                vector_destroy_vector<
                    DictionaryEntry<T>,
                    allocator<DictionaryEntry<T>>,
                    vector<DictionaryEntry<T>, allocator<DictionaryEntry<T>>>,
                >,
            >,
        >();
        __make_exception_guard(
            &raw mut guard,
            vector_destroy_vector::<
                DictionaryEntry<T>,
                allocator<DictionaryEntry<T>>,
                vector<DictionaryEntry<T>, allocator<DictionaryEntry<T>>>,
            >::new(this),
        );
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_first_raw_hash_set_iterator(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __construct_at_end_first_raw_hash_set_iterator(
        this: *mut Self,
        __first: raw_hash_set_iterator<FlatHashSetPolicy<DictionaryEntry<T>>, DictionaryEntry<T>>,
        __last: raw_hash_set_iterator<FlatHashSetPolicy<DictionaryEntry<T>>, DictionaryEntry<T>>,
        __n: usize,
    ) where
        VectorConstructTransaction<DictionaryEntry<T>, allocator<DictionaryEntry<T>>, Self>: rt::Destroy,
        DictionaryEntry<T>: NewWithZone<*const DictionaryEntry<T>, (), false, (), (), false>,
    {
        rt::scoped!(
            VectorConstructTransaction<DictionaryEntry<T>, allocator<DictionaryEntry<T>>, Self>,
            tx = VectorConstructTransaction::<
                DictionaryEntry<T>,
                allocator<DictionaryEntry<T>>,
                vector<DictionaryEntry<T>, allocator<DictionaryEntry<T>>>,
            >::new(this, __n)
        );
        tx.__pos = __uninitialized_allocator_copy_dictionary_entry::<T>(
            __vector_layout::__alloc_mut(&raw mut (*this).__layout),
            __first,
            __last,
            tx.__pos,
        );
    }
}

impl vector<string, allocator<string>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn with_first_first_4<_ForwardIterator: Copy>(
        __first: _ForwardIterator,
        __last: _ForwardIterator,
    ) -> Self
    where
        _ForwardIterator: Distance + UnwrapRange<*const string_view>,
    {
        let mut this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        let n = <_ForwardIterator as Distance>::distance(__first, __last) as usize;
        Self::__init_with_size_5(&raw mut this, __first, __last, n);
        this
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __init_with_size_5<_InputIterator: Copy>(
        this: *mut Self,
        __first: _InputIterator,
        __last: _InputIterator,
        __n: usize,
    ) where
        _InputIterator: UnwrapRange<*const string_view>,
    {
        let mut guard = rt::room!(__exception_guard_noexceptions<VectorDestroyVectorString>);
        __make_exception_guard(&raw mut guard, VectorDestroyVectorString::new(this));
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_first_7(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::__complete(&raw mut guard);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __construct_at_end_first_7<_InputIterator: Copy>(
        this: *mut Self,
        __first: _InputIterator,
        __last: _InputIterator,
        __n: usize,
    ) where
        _InputIterator: UnwrapRange<*const string_view>,
    {
        rt::scoped!(
            VectorConstructTransactionStringAllocator,
            tx = VectorConstructTransactionStringAllocator::new(this, __n)
        );
        tx.__pos = __uninitialized_allocator_copy_string_allocator(
            __vector_layout::__alloc_mut(&raw mut (*this).__layout),
            __first,
            __last,
            tx.__pos,
        );
    }

    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_with_arg_11(this: *mut Self, __args: *mut *mut i8) -> *mut string {
        rt::scoped!(
            __split_buffer<string>,
            v = __split_buffer::new(
                Self::__recommend(this, vector::<string, allocator<string>>::size_string(this).wrapping_add(1)),
                vector::<string, allocator<string>>::size_string(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::construct_with_arg_string_string_2(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_move<_Args0: Copy, _Args1: Copy>(
        this: *mut Self,
        __args: *mut _Args0,
        __args_2: *mut usize,
    ) -> *mut string
    where
        *mut string: ConstructAt<_Args0, usize, _Args0, _Args1>,
    {
        rt::scoped!(
            __split_buffer<string>,
            v = __split_buffer::new(
                Self::__recommend(this, vector::<string, allocator<string>>::size_string(this).wrapping_add(1)),
                vector::<string, allocator<string>>::size_string(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::<allocator<string>>::construct_with_2_args::<
            string,
            _Args0,
            _Args1,
            allocator<string>,
            _Args0,
            usize,
        >(*__vector_layout::__alloc_mut(&raw mut (*this).__layout), end, *__args, *__args_2);
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[cfg(feature = "redline")]
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_i8_array<const N: usize>(
        this: *mut Self,
        __args: *const [i8; N],
    ) -> *mut string {
        rt::scoped!(
            __split_buffer<string>,
            v = __split_buffer::new(
                Self::__recommend(this, vector::<string, allocator<string>>::size_string(this).wrapping_add(1)),
                vector::<string, allocator<string>>::size_string(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::<allocator<string>>::construct_i8_array(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_with_arg_string<T: Copy>(this: *mut Self, __args: T) -> *mut string
    where
        string: NewWithZone<T, (), false, (), (), false>,
    {
        rt::scoped!(
            __split_buffer<string>,
            v = __split_buffer::new(
                Self::__recommend(this, vector::<string, allocator<string>>::size_string(this).wrapping_add(1)),
                vector::<string, allocator<string>>::size_string(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::<allocator<string>>::construct_with_arg::<string, T, (), false, (), (), false>(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[cfg(feature = "redline")]
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_with_arg_14(this: *mut Self, __args: *mut string_view) -> *mut string {
        rt::scoped!(
            __split_buffer<string>,
            v = __split_buffer::new(
                Self::__recommend(this, vector::<string, allocator<string>>::size_string(this).wrapping_add(1)),
                vector::<string, allocator<string>>::size_string(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::construct_with_arg_string_allocator_ref(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_back_with_arg_14(this: *mut Self, __args: *mut *mut i8) -> *mut string {
        if vector::<string, allocator<string>>::size_string(this) != Self::capacity(this) {
            allocator_traits::construct_with_arg_string_string_2(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                *__args,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_with_arg_11(this, __args);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_back_move<_Args0: Copy, _Args1: Copy>(
        this: *mut Self,
        __args: *mut _Args0,
        __args_2: *mut usize,
    ) -> *mut string
    where
        *mut string: ConstructAt<_Args0, usize, _Args0, _Args1>,
    {
        if vector::<string, allocator<string>>::size_string(this) != Self::capacity(this) {
            allocator_traits::<allocator<string>>::construct_with_2_args::<
                string,
                _Args0,
                _Args1,
                allocator<string>,
                _Args0,
                usize,
            >(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                *__args,
                *__args_2,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_move::<_Args0, _Args1>(this, __args, __args_2);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn emplace_back_i8_array<const N: usize>(this: *mut Self, __args: *const [i8; N]) -> *mut string {
        if vector::<string, allocator<string>>::size_string(this) != Self::capacity(this) {
            allocator_traits::<allocator<string>>::construct_i8_array(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_i8_array(this, __args);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_back_with_arg_string<T: Copy>(this: *mut Self, __args: T) -> *mut string
    where
        string: NewWithZone<T, (), false, (), (), false>,
    {
        if vector::<string, allocator<string>>::size_string(this) != Self::capacity(this) {
            allocator_traits::<allocator<string>>::construct_with_arg::<string, T, (), false, (), (), false>(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_with_arg_string::<T>(this, __args);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn emplace_back_with_arg_7(this: *mut Self, __args: *mut string_view) -> *mut string {
        if vector::<string, allocator<string>>::size_string(this) != Self::capacity(this) {
            allocator_traits::construct_with_arg_string_allocator_ref(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                *__args,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_with_arg_14(this, __args);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

impl vector<u8, allocator<u8>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with_first_first_4<_ForwardIterator: Copy>(
        __first: _ForwardIterator,
        __last: _ForwardIterator,
    ) -> Self
    where
        _ForwardIterator: Distance + UnwrapRange<*const i8>,
    {
        let mut this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        let n = <_ForwardIterator as Distance>::distance(__first, __last) as usize;
        Self::__init_with_size_5(&raw mut this, __first, __last, n);
        this
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __init_with_size_5<_InputIterator: Copy>(
        this: *mut Self,
        __first: _InputIterator,
        __last: _InputIterator,
        __n: usize,
    ) where
        _InputIterator: UnwrapRange<*const i8>,
    {
        let mut guard = rt::room!(__exception_guard_noexceptions<VectorDestroyVectorJsType>);
        __make_exception_guard(&raw mut guard, VectorDestroyVectorJsType::new(this));
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_first_7(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __insert_assign_n_unchecked_wrap_iter<T: Copy>(
        this: *mut Self,
        mut __first: __wrap_iter<*const T>,
        __n: isize,
        mut __position: *mut u8,
    ) where
        __temp_value<u8>: Construct<u8, T, *const T>,
    {
        let end_position = __position.offset(__n);
        while __position != end_position {
            {
                rt::local!(
                    __temp_value<u8>,
                    tmp = <__temp_value<u8> as Construct<u8, T, *const T>>::construct(
                        __vector_layout::__alloc_mut(&raw mut (*this).__layout),
                        *__first.deref()
                    )
                );
                *__position = *__temp_value::get(tmp);
            }
            __position = __position.add(1);
            __wrap_iter::<*const T>::inc(&raw mut __first);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __construct_at_end_first_7<_InputIterator: Copy>(
        this: *mut Self,
        __first: _InputIterator,
        __last: _InputIterator,
        __n: usize,
    ) where
        _InputIterator: UnwrapRange<*const i8>,
    {
        rt::scoped!(VectorConstructTransactionJsType, tx = VectorConstructTransactionJsType::new(this, __n));
        tx.__pos = __uninitialized_allocator_copy_u8(
            __vector_layout::__alloc_mut(&raw mut (*this).__layout),
            __first,
            __last,
            tx.__pos,
        );
    }
}

impl<_Tp: Copy, _Allocator: Copy> vector_2<_Tp, _Allocator> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        _Allocator: Deallocate<_Tp>,
    {
        vector_destroy_vector::<_Tp, _Allocator, vector_2<_Tp, _Allocator>>::call(&mut vector_destroy_vector::<
            _Tp,
            _Allocator,
            vector_2<_Tp, _Allocator>,
        >::new(this));
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter<*mut _Tp> {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption(__vector_layout_2::__begin_ptr(&raw mut (*this).__layout)),
        )
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter<*mut _Tp> {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption(__vector_layout_2::__end_ptr(&raw mut (*this).__layout)),
        )
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __vector_layout_2::__size(&raw const (*this).__layout) }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { __vector_layout_2::__capacity(&raw const (*this).__layout) }

    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits::<_Allocator>::max_size::<_, _Tp>(__vector_layout_2::__alloc(&raw const (*this).__layout))
            .min(isize::MAX as usize)
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__base_destruct_at_end(this, __vector_layout_2::__begin_ptr(&raw mut (*this).__layout));
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn __vallocate(this: *mut Self, __n: usize)
    where
        _Allocator: Allocate<_Tp>,
    {
        if __n > Self::max_size(this) {
            Self::__throw_length_error();
        }
        let allocation =
            __allocate_at_least_mut::<_, _Tp>(__vector_layout_2::__alloc_mut(&raw mut (*this).__layout), __n);
        __vector_layout_2::__set_layout(&raw mut (*this).__layout, allocation.ptr, 0, allocation.count);
    }

    #[inline]
    pub unsafe fn __make_iter(this: *mut Self, __p: *mut _Tp) -> __wrap_iter<*mut _Tp> { __wrap_iter::with_value(__p) }

    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut _Tp) {
        let soon_to_be_end = __new_last;
        __vector_layout_2::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
    }

    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __throw_length_error_2(c"vector".as_ptr()) }

    #[inline]
    pub unsafe fn __add_alignment_assumption(__p: *mut _Tp) -> *mut _Tp { __p }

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

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __construct_at_end(this: *mut Self, __n: usize)
    where
        VectorConstructTransaction<_Tp, _Allocator, Self>: rt::Destroy,
        allocator_traits<_Allocator>: memory::Construct<*mut _Allocator, _Tp>,
    {
        rt::scoped!(VectorConstructTransaction<_Tp, _Allocator, Self>, tx = VectorConstructTransaction::<_Tp, _Allocator, vector_2<_Tp, _Allocator>>::new(this, __n));
        let new_end = tx.__new_end;
        let mut pos = tx.__pos;
        while pos as *const _Tp != new_end {
            <allocator_traits<_Allocator> as memory::Construct<*mut _Allocator, _Tp>>::construct(
                __vector_layout_2::__alloc_mut(&raw mut (*this).__layout),
                pos,
            );
            pos = pos.add(1);
            tx.__pos = pos;
        }
    }
}

impl<T: Copy> vector<list<T, allocator<T>>, allocator<list<T, allocator<T>>>> {
    #[inline]
    pub unsafe fn destroy_5(this: *mut Self) {
        vector_destroy_vector::<
            list<T, allocator<T>>,
            allocator<list<T, allocator<T>>>,
            vector<list<T, allocator<T>>, allocator<list<T, allocator<T>>>>,
        >::call_3(&mut vector_destroy_vector::<
            list<T, allocator<T>>,
            allocator<list<T, allocator<T>>>,
            vector<list<T, allocator<T>>, allocator<list<T, allocator<T>>>>,
        >::new(this));
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new_copy_list(__x: *const Self) -> Self
    where
        VectorConstructTransaction<list<T, allocator<T>>, allocator<list<T, allocator<T>>>, Self>: rt::Destroy,
        list<T, allocator<T>>: Ctor<*const list<T, allocator<T>>, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        let mut this = Self {
            __layout: __vector_layout::with_allocator(allocator_traits::select_on_container_copy_construction(
                *__vector_layout::__alloc(&raw const (*__x).__layout),
            )),
            _of: PhantomData,
        };
        Self::__init_with_size_list(
            &raw mut this,
            __vector_layout::__begin_ptr(&raw const (*__x).__layout),
            __vector_layout::__end_ptr(&raw const (*__x).__layout),
            Self::size(__x),
        );
        this
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn push_back_list_2(this: *mut Self, __x: *mut list<T, allocator<T>>)
    where
        __split_buffer<list<T, allocator<T>>>: rt::Destroy,
        __list_imp<T, allocator<T>>: DeleteNode<T>,
    {
        Self::emplace_back_list_2(this, __x);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn push_back_list(this: *mut Self, __x: *mut list<T, allocator<T>>)
    where
        __split_buffer<list<T, allocator<T>>>: rt::Destroy,
    {
        Self::emplace_back_list(this, __x);
    }

    #[inline]
    pub unsafe fn clear_3(this: *mut Self) {
        Self::__base_destruct_at_end_list(this, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout));
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __init_with_size_list(
        this: *mut Self,
        __first: *const list<T, allocator<T>>,
        __last: *const list<T, allocator<T>>,
        __n: usize,
    ) where
        VectorConstructTransaction<list<T, allocator<T>>, allocator<list<T, allocator<T>>>, Self>: rt::Destroy,
        list<T, allocator<T>>: Ctor<*const list<T, allocator<T>>, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        let mut guard = rt::room::<
            __exception_guard_noexceptions<
                vector_destroy_vector<
                    list<T, allocator<T>>,
                    allocator<list<T, allocator<T>>>,
                    vector<list<T, allocator<T>>, allocator<list<T, allocator<T>>>>,
                >,
            >,
        >();
        __make_exception_guard(
            &raw mut guard,
            vector_destroy_vector::<
                list<T, allocator<T>>,
                allocator<list<T, allocator<T>>>,
                vector<list<T, allocator<T>>, allocator<list<T, allocator<T>>>>,
            >::new(this),
        );
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_first_list(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_list(this: *mut Self, __new_last: *mut list<T, allocator<T>>) {
        let mut soon_to_be_end = __vector_layout::__end_ptr_mut(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::destroy_list(*__vector_layout::__alloc_mut(&raw mut (*this).__layout), soon_to_be_end);
        }
        __vector_layout::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __construct_at_end_first_list(
        this: *mut Self,
        __first: *const list<T, allocator<T>>,
        __last: *const list<T, allocator<T>>,
        __n: usize,
    ) where
        VectorConstructTransaction<list<T, allocator<T>>, allocator<list<T, allocator<T>>>, Self>: rt::Destroy,
        list<T, allocator<T>>: Ctor<*const list<T, allocator<T>>, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        rt::scoped!(
            VectorConstructTransaction<list<T, allocator<T>>, allocator<list<T, allocator<T>>>, Self>,
            tx = VectorConstructTransaction::<
                list<T, allocator<T>>,
                allocator<list<T, allocator<T>>>,
                vector<list<T, allocator<T>>, allocator<list<T, allocator<T>>>>,
            >::new(this, __n)
        );
        tx.__pos = __uninitialized_allocator_copy_list::<T>(
            __vector_layout::__alloc_mut(&raw mut (*this).__layout),
            __first,
            __last,
            tx.__pos,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn reserve_9(this: *mut Self, __n: usize)
    where
        __split_buffer<list<T, allocator<T>>>: rt::Destroy,
        __list_imp<T, allocator<T>>: DeleteNode<T>,
    {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__throw_length_error();
            }
            rt::scoped!(
                __split_buffer<list<T, allocator<T>>>,
                v = __split_buffer::new(
                    __n,
                    Self::size(this),
                    *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
                )
            );
            __vector_layout::<list<T, allocator<T>>, allocator<list<T, allocator<T>>>>::__relocate_list_2(
                &raw mut (*this).__layout,
                &raw mut v,
            );
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn reserve_8(this: *mut Self, __n: usize)
    where
        __split_buffer<list<T, allocator<T>>>: rt::Destroy,
    {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__throw_length_error();
            }
            rt::scoped!(
                __split_buffer<list<T, allocator<T>>>,
                v = __split_buffer::new(
                    __n,
                    Self::size(this),
                    *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
                )
            );
            __vector_layout::__relocate_list(&raw mut (*this).__layout, &raw mut v);
        }
    }

    #[cfg(feature = "unittests")]
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_list_2(
        this: *mut Self,
        __args: *mut list<T, allocator<T>>,
    ) -> *mut list<T, allocator<T>>
    where
        __split_buffer<list<T, allocator<T>>>: rt::Destroy,
        __list_imp<T, allocator<T>>: DeleteNode<T>,
    {
        rt::scoped!(
            __split_buffer<list<T, allocator<T>>>,
            v = __split_buffer::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::<allocator<list<T, allocator<T>>>>::construct_with_arg_list::<*mut list<T, allocator<T>>>(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::<list<T, allocator<T>>, allocator<list<T, allocator<T>>>>::__relocate_list_2(
            &raw mut (*this).__layout,
            &raw mut v,
        );
        end
    }

    #[cfg(feature = "unittests")]
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_list(
        this: *mut Self,
        __args: *mut list<T, allocator<T>>,
    ) -> *mut list<T, allocator<T>>
    where
        __split_buffer<list<T, allocator<T>>>: rt::Destroy,
    {
        rt::scoped!(
            __split_buffer<list<T, allocator<T>>>,
            v = __split_buffer::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::<allocator<list<T, allocator<T>>>>::construct_with_arg_list::<*mut list<T, allocator<T>>>(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate_list(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn emplace_back_list_2(this: *mut Self, __args: *mut list<T, allocator<T>>) -> *mut list<T, allocator<T>>
    where
        __split_buffer<list<T, allocator<T>>>: rt::Destroy,
        __list_imp<T, allocator<T>>: DeleteNode<T>,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<list<T, allocator<T>>>>::construct_with_arg_list::<*mut list<T, allocator<T>>>(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_list_2(this, __args);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn emplace_back_list(this: *mut Self, __args: *mut list<T, allocator<T>>) -> *mut list<T, allocator<T>>
    where
        __split_buffer<list<T, allocator<T>>>: rt::Destroy,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<list<T, allocator<T>>>>::construct_with_arg_list::<*mut list<T, allocator<T>>>(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_list(this, __args);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

impl<T: Copy, U: Copy> vector<pair<T, U>, allocator<pair<T, U>>> {
    #[inline]
    pub unsafe fn destroy_6(this: *mut Self)
    where
        U: Dtor<(), (), (), 0, 0, 0>,
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        vector_destroy_vector::<pair<T, U>, allocator<pair<T, U>>, vector<pair<T, U>, allocator<pair<T, U>>>>::call_7(&mut vector_destroy_vector::<pair<T, U>, allocator<pair<T, U>>, vector<pair<T, U>, allocator<pair<T, U>>>>::new(this));
    }

    #[inline]
    pub unsafe fn destroy_5(this: *mut Self)
    where
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        vector_destroy_vector::<pair<T, U>, allocator<pair<T, U>>, vector<pair<T, U>, allocator<pair<T, U>>>>::call_6(&mut vector_destroy_vector::<pair<T, U>, allocator<pair<T, U>>, vector<pair<T, U>, allocator<pair<T, U>>>>::new(this));
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn assign_first_pair(this: *mut Self, __first: *const pair<T, U>, __last: *const pair<T, U>)
    where
        VectorConstructTransaction<pair<T, U>, allocator<pair<T, U>>, Self>: rt::Destroy,
    {
        Self::__assign_with_size_pair(this, __first, __last, distance(__first, __last));
    }

    #[inline]
    pub unsafe fn clear_4(this: *mut Self)
    where
        U: Dtor<(), (), (), 0, 0, 0>,
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        Self::__base_destruct_at_end_pair(this, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout));
    }

    #[inline]
    pub unsafe fn clear_3(this: *mut Self)
    where
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        Self::__base_destruct_at_end_pair_2(this, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout));
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_pair(this: *mut Self, __new_last: *mut pair<T, U>)
    where
        U: Dtor<(), (), (), 0, 0, 0>,
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        let mut soon_to_be_end = __vector_layout::__end_ptr_mut(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::destroy_pair(*__vector_layout::__alloc_mut(&raw mut (*this).__layout), soon_to_be_end);
        }
        __vector_layout::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_pair_2(this: *mut Self, __new_last: *mut pair<T, U>)
    where
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        let mut soon_to_be_end = __vector_layout::__end_ptr_mut(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::destroy_pair_2(*__vector_layout::__alloc_mut(&raw mut (*this).__layout), soon_to_be_end);
        }
        __vector_layout::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn assign_value_pair(this: *mut Self, __x: *const Self) -> *mut Self
    where
        VectorConstructTransaction<pair<T, U>, allocator<pair<T, U>>, Self>: rt::Destroy,
    {
        if this as *const Self != __x {
            Self::assign_first_pair(
                this,
                __vector_layout::__begin_ptr(&raw const (*__x).__layout),
                __vector_layout::__end_ptr(&raw const (*__x).__layout),
            );
        }
        this
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __assign_with_size_pair(
        this: *mut Self,
        __first: *const pair<T, U>,
        __last: *const pair<T, U>,
        __n: isize,
    ) where
        VectorConstructTransaction<pair<T, U>, allocator<pair<T, U>>, Self>: rt::Destroy,
    {
        let new_size = __n as usize;
        if new_size <= Self::capacity(this) {
            let size = Self::size(this);
            if new_size > size {
                let mid =
                    __copy_n(__first, size as isize, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)).__in;
                Self::__construct_at_end_first_ptr(this, mid, __last, new_size.wrapping_sub(size));
            } else {
                let m = __copy_4::<_, _, _, __unwrap_iter_impl<*const pair<T, U>>>(
                    __first,
                    __last,
                    __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout),
                )
                .__out;
                Self::__destruct_at_end(this, m);
            }
        } else {
            Self::__vdeallocate(this);
            Self::__vallocate(this, Self::__recommend(this, new_size));
            Self::__construct_at_end_first_ptr(this, __first, __last, new_size);
        }
    }

    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_ref_ref_2<_Args1: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        __args: *mut V,
        __args_2: *mut W,
    ) -> *mut pair<T, U>
    where
        __split_buffer<pair<T, U>>: rt::Destroy,
        *mut pair<T, U>: ConstructAt<V, *mut W, *mut V, _Args1>,
    {
        rt::scoped!(
            __split_buffer<pair<T, U>>,
            v = __split_buffer::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::<allocator<pair<T, U>>>::construct_with_2_args::<
            pair<T, U>,
            *mut V,
            _Args1,
            allocator<pair<T, U>>,
            V,
            *mut W,
        >(*__vector_layout::__alloc_mut(&raw mut (*this).__layout), end, *__args, __args_2);
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn erase_pair(
        this: *mut Self,
        __position: __wrap_iter<*const pair<T, U>>,
    ) -> __wrap_iter<*mut pair<T, U>> {
        rt::check!(!eq_wrap_iter_ptr(__position, Self::end_mut(this)), __libcpp_verbose_abort(c"%s".as_ptr(), c"vector.h:1104: libc++ Hardening assertion __position != end() failed: vector::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let ps = sub_wrap_iter(__position, Self::cbegin(this));
        let p = __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout).offset(ps);
        Self::__destruct_at_end(this, move_ptr(p.add(1), __vector_layout::__end_ptr_mut(&raw mut (*this).__layout), p));
        Self::__make_iter(this, p)
    }
}

impl<T: Copy> vector<pair<string, T>, allocator<pair<string, T>>> {
    #[inline]
    pub unsafe fn destroy_7(this: *mut Self)
    where
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        vector_destroy_vector::<
            pair<string, T>,
            allocator<pair<string, T>>,
            vector<pair<string, T>, allocator<pair<string, T>>>,
        >::call_3(&mut vector_destroy_vector::<
            pair<string, T>,
            allocator<pair<string, T>>,
            vector<pair<string, T>, allocator<pair<string, T>>>,
        >::new(this));
    }

    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn new_copy_string_pair(__x: *const Self) -> Self
    where
        VectorConstructTransaction<pair<string, T>, allocator<pair<string, T>>, Self>: rt::Destroy,
        T: NewWithZone<*const T, (), false, (), (), false>,
    {
        let mut this = Self {
            __layout: __vector_layout::with_allocator(allocator_traits::select_on_container_copy_construction(
                *__vector_layout::__alloc(&raw const (*__x).__layout),
            )),
            _of: PhantomData,
        };
        Self::__init_with_size_string_ptr(
            &raw mut this,
            __vector_layout::__begin_ptr(&raw const (*__x).__layout),
            __vector_layout::__end_ptr(&raw const (*__x).__layout),
            Self::size(__x),
        );
        this
    }

    #[inline]
    pub unsafe fn assign_move_string(this: *mut Self, __x: *mut Self) -> *mut Self
    where
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        Self::__move_assign_string(this, __x, rt::zeroed!(false_type));
        this
    }

    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn assign_first_string_pair(
        this: *mut Self,
        __first: *const pair<string, T>,
        __last: *const pair<string, T>,
    ) where
        VectorConstructTransaction<pair<string, T>, allocator<pair<string, T>>, Self>: rt::Destroy,
        T: OpAssign<*const T, (), (), ()> + NewWithZone<*const T, (), false, (), (), false> + Dtor<(), (), (), 0, 0, 0>,
    {
        Self::__assign_with_size_string_pair(this, __first, __last, distance(__first, __last));
    }

    #[inline]
    pub unsafe fn clear_6(this: *mut Self)
    where
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        Self::__base_destruct_at_end_string_pair_ptr(this, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout));
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __init_with_size_string_ptr(
        this: *mut Self,
        __first: *const pair<string, T>,
        __last: *const pair<string, T>,
        __n: usize,
    ) where
        VectorConstructTransaction<pair<string, T>, allocator<pair<string, T>>, Self>: rt::Destroy,
        T: NewWithZone<*const T, (), false, (), (), false>,
    {
        let mut guard = rt::room::<
            __exception_guard_noexceptions<
                vector_destroy_vector<
                    pair<string, T>,
                    allocator<pair<string, T>>,
                    vector<pair<string, T>, allocator<pair<string, T>>>,
                >,
            >,
        >();
        __make_exception_guard(
            &raw mut guard,
            vector_destroy_vector::<
                pair<string, T>,
                allocator<pair<string, T>>,
                vector<pair<string, T>, allocator<pair<string, T>>>,
            >::new(this),
        );
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_first_string_ptr(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __destruct_at_end_string(this: *mut Self, __new_last: *mut pair<string, T>)
    where
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        Self::__base_destruct_at_end_pair(this, __new_last);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_string_pair_ptr(this: *mut Self, __new_last: *mut pair<string, T>)
    where
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        let mut soon_to_be_end: *mut pair<string, T> = __vector_layout::__end_ptr_mut(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<pair<string, T>>>::destroy_pair::<string, T>(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        __vector_layout::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
    }

    #[inline]
    pub unsafe fn __vdeallocate_5(this: *mut Self)
    where
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        if !__vector_layout::__begin_ptr_mut(&raw mut (*this).__layout).is_null() {
            Self::clear_4(this);
            allocator_traits::deallocate(
                __vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout),
                Self::capacity(this),
            );
            __vector_layout::__reset_without_allocator(&raw mut (*this).__layout);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __construct_at_end_first_string_ptr(
        this: *mut Self,
        __first: *const pair<string, T>,
        __last: *const pair<string, T>,
        __n: usize,
    ) where
        VectorConstructTransaction<pair<string, T>, allocator<pair<string, T>>, Self>: rt::Destroy,
        T: NewWithZone<*const T, (), false, (), (), false>,
    {
        rt::scoped!(
            VectorConstructTransaction<pair<string, T>, allocator<pair<string, T>>, Self>,
            tx = VectorConstructTransaction::<
                pair<string, T>,
                allocator<pair<string, T>>,
                vector<pair<string, T>, allocator<pair<string, T>>>,
            >::new(this, __n)
        );
        tx.__pos = __uninitialized_allocator_copy_string_pair(
            __vector_layout::__alloc_mut(&raw mut (*this).__layout),
            __first,
            __last,
            tx.__pos,
        );
    }

    #[inline]
    pub unsafe fn __move_assign_string(this: *mut Self, __c: *mut Self, p2: false_type)
    where
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        Self::__vdeallocate_5(this);
        Self::__move_assign_alloc(this, __c); // this can throw
        __vector_layout::__move_assign_without_allocator(&raw mut (*this).__layout, &raw mut (*__c).__layout);
    }

    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn assign_value_string_pair(this: *mut Self, __x: *const Self) -> *mut Self
    where
        VectorConstructTransaction<pair<string, T>, allocator<pair<string, T>>, Self>: rt::Destroy,
        T: OpAssign<*const T, (), (), ()> + NewWithZone<*const T, (), false, (), (), false> + Dtor<(), (), (), 0, 0, 0>,
    {
        if this as *const Self != __x {
            Self::assign_first_string_pair(
                this,
                __vector_layout::__begin_ptr(&raw const (*__x).__layout),
                __vector_layout::__end_ptr(&raw const (*__x).__layout),
            );
        }
        this
    }

    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn __assign_with_size_string_pair(
        this: *mut Self,
        __first: *const pair<string, T>,
        __last: *const pair<string, T>,
        __n: isize,
    ) where
        VectorConstructTransaction<pair<string, T>, allocator<pair<string, T>>, Self>: rt::Destroy,
        T: OpAssign<*const T, (), (), ()> + NewWithZone<*const T, (), false, (), (), false> + Dtor<(), (), (), 0, 0, 0>,
    {
        let new_size = __n as usize;
        if new_size <= Self::capacity(this) {
            let size = Self::size(this);
            if new_size > size {
                let mid = __copy_n_string(
                    __first,
                    size as isize,
                    __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout),
                )
                .__in;
                Self::__construct_at_end_first_string_ptr(this, mid, __last, new_size.wrapping_sub(size));
            } else {
                let m =
                    __copy_string(__first, __last, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)).__out;
                Self::__destruct_at_end_string(this, m);
            }
        } else {
            Self::__vdeallocate_5(this);
            Self::__vallocate(this, Self::__recommend(this, new_size));
            Self::__construct_at_end_first_string_ptr(this, __first, __last, new_size);
        }
    }
}

impl<T: Copy, U: Copy, V: Copy> vector<tuple<T, U, V>, allocator<tuple<T, U, V>>> {
    #[inline]
    pub unsafe fn destroy_5(this: *mut Self)
    where
        V: Dtor<(), (), (), 0, 0, 0>,
        U: Dtor<(), (), (), 0, 0, 0>,
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        vector_destroy_vector::<
            tuple<T, U, V>,
            allocator<tuple<T, U, V>>,
            vector<tuple<T, U, V>, allocator<tuple<T, U, V>>>,
        >::call_3(&mut vector_destroy_vector::<
            tuple<T, U, V>,
            allocator<tuple<T, U, V>>,
            vector<tuple<T, U, V>, allocator<tuple<T, U, V>>>,
        >::new(this));
    }

    #[inline]
    pub unsafe fn clear_3(this: *mut Self)
    where
        V: Dtor<(), (), (), 0, 0, 0>,
        U: Dtor<(), (), (), 0, 0, 0>,
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        Self::__base_destruct_at_end_tuple(this, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout));
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_tuple(this: *mut Self, __new_last: *mut tuple<T, U, V>)
    where
        V: Dtor<(), (), (), 0, 0, 0>,
        U: Dtor<(), (), (), 0, 0, 0>,
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        let mut soon_to_be_end = __vector_layout::__end_ptr_mut(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<tuple<T, U, V>>>::destroy_tuple(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        __vector_layout::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
    }
}

impl<T: Copy>
    vector<
        tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
        allocator<tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>>,
    >
{
    #[inline]
    pub unsafe fn destroy_6(this: *mut Self) {
        vector_destroy_vector::<
            tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
            allocator<tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>>,
            vector<
                tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
                allocator<tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>>,
            >,
        >::call_6(&mut vector_destroy_vector::<
            tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
            allocator<tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>>,
            vector<
                tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
                allocator<tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>>,
            >,
        >::new(this));
    }

    #[inline]
    pub unsafe fn clear_4(this: *mut Self) {
        Self::__base_destruct_at_end_string_tuple(this, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout));
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_string_tuple(
        this: *mut Self,
        __new_last: *mut tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
    ) {
        let mut soon_to_be_end = __vector_layout::__end_ptr_mut(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::destroy_string_tuple(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        __vector_layout::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
    }
}

impl<T: Copy> vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>> {
    #[inline]
    pub unsafe fn destroy_5(this: *mut Self)
    where
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        vector_destroy_vector::<
            unique_ptr<T, default_delete<T>>,
            allocator<unique_ptr<T, default_delete<T>>>,
            vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>,
        >::call_3(&mut vector_destroy_vector::<
            unique_ptr<T, default_delete<T>>,
            allocator<unique_ptr<T, default_delete<T>>>,
            vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>,
        >::new(this));
    }

    #[inline]
    pub unsafe fn destroy_8(this: *mut Self) {
        vector_destroy_vector::<
            unique_ptr<T, default_delete<T>>,
            allocator<unique_ptr<T, default_delete<T>>>,
            vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>,
        >::call_7(&mut vector_destroy_vector::<
            unique_ptr<T, default_delete<T>>,
            allocator<unique_ptr<T, default_delete<T>>>,
            vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>,
        >::new(this));
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn destroy_7(this: *mut Self)
    where
        T: Destroy,
    {
        vector_destroy_vector::<
            unique_ptr<T, default_delete<T>>,
            allocator<unique_ptr<T, default_delete<T>>>,
            vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>,
        >::call_8(&mut vector_destroy_vector::<
            unique_ptr<T, default_delete<T>>,
            allocator<unique_ptr<T, default_delete<T>>>,
            vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>,
        >::new(this));
    }

    #[inline]
    pub unsafe fn destroy_6(this: *mut Self)
    where
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        vector_destroy_vector::<
            unique_ptr<T, default_delete<T>>,
            allocator<unique_ptr<T, default_delete<T>>>,
            vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>,
        >::call_6(&mut vector_destroy_vector::<
            unique_ptr<T, default_delete<T>>,
            allocator<unique_ptr<T, default_delete<T>>>,
            vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>,
        >::new(this));
    }

    #[inline]
    pub unsafe fn clear_3(this: *mut Self)
    where
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        Self::__base_destruct_at_end_unique_ptr(this, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout));
    }

    #[inline]
    pub unsafe fn clear_6(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_2(this, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout));
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn clear_7(this: *mut Self)
    where
        T: Destroy,
    {
        Self::__base_destruct_at_end_unique_ptr_4(this, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout));
    }

    #[inline]
    pub unsafe fn clear_4(this: *mut Self)
    where
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        Self::__base_destruct_at_end_unique_ptr_3(this, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr(this: *mut Self, __new_last: *mut unique_ptr<T, default_delete<T>>)
    where
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        Self::__base_destruct_at_end_unique_ptr(this, __new_last);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr(this: *mut Self, __new_last: *mut unique_ptr<T, default_delete<T>>)
    where
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        let mut soon_to_be_end = __vector_layout::__end_ptr_mut(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr<T, default_delete<T>>>>::destroy_unique_ptr(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        __vector_layout::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_2(
        this: *mut Self,
        __new_last: *mut unique_ptr<T, default_delete<T>>,
    ) {
        let mut soon_to_be_end = __vector_layout::__end_ptr_mut(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::destroy_unique_ptr_3(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        __vector_layout::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_4(
        this: *mut Self,
        __new_last: *mut unique_ptr<T, default_delete<T>>,
    ) where
        T: Destroy,
    {
        let mut soon_to_be_end = __vector_layout::__end_ptr_mut(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr<T, default_delete<T>>>>::destroy_unique_ptr_2(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        __vector_layout::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_3(
        this: *mut Self,
        __new_last: *mut unique_ptr<T, default_delete<T>>,
    ) where
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        let mut soon_to_be_end: *mut unique_ptr<T, default_delete<T>> =
            __vector_layout::__end_ptr_mut(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr<T, default_delete<T>>>>::destroy_unique_ptr(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        __vector_layout::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
    }

    #[inline]
    pub unsafe fn erase_unique_ptr(
        this: *mut Self,
        __position: __wrap_iter<*const unique_ptr<T, default_delete<T>>>,
    ) -> __wrap_iter<*mut unique_ptr<T, default_delete<T>>>
    where
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        rt::check!(!eq_wrap_iter_ptr(__position, Self::end_mut(this)), __libcpp_verbose_abort(c"%s".as_ptr(), c"vector.h:1104: libc++ Hardening assertion __position != end() failed: vector::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let ps = sub_wrap_iter(__position, Self::cbegin(this));
        let p = __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout).offset(ps);
        Self::__destruct_at_end_unique_ptr(
            this,
            move_unique_ptr(p.add(1), __vector_layout::__end_ptr_mut(&raw mut (*this).__layout), p),
        );
        Self::__make_iter(this, p)
    }
}

impl<T: Copy, U: Copy> vector<shared_ptr<T, U>, allocator<shared_ptr<T, U>>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn new_copy_vector_5(__x: *const Self) -> Self
    where
        VectorConstructTransaction<shared_ptr<T, U>, allocator<shared_ptr<T, U>>, Self>: rt::Destroy,
    {
        let mut this = Self {
            __layout: __vector_layout::with_allocator(allocator_traits::select_on_container_copy_construction(
                *__vector_layout::__alloc(&raw const (*__x).__layout),
            )),
            _of: PhantomData,
        };
        Self::__init_with_size_ptr_5(
            &raw mut this,
            __vector_layout::__begin_ptr(&raw const (*__x).__layout),
            __vector_layout::__end_ptr(&raw const (*__x).__layout),
            Self::size(__x),
        );
        this
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn push_back_copy_7(this: *mut Self, __x: *const shared_ptr<T, U>)
    where
        __split_buffer<shared_ptr<T, U>>: rt::Destroy,
    {
        Self::emplace_back_with_arg_7(this, __x);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __init_with_size_ptr_5(
        this: *mut Self,
        __first: *const shared_ptr<T, U>,
        __last: *const shared_ptr<T, U>,
        __n: usize,
    ) where
        VectorConstructTransaction<shared_ptr<T, U>, allocator<shared_ptr<T, U>>, Self>: rt::Destroy,
    {
        let mut guard = rt::room::<
            __exception_guard_noexceptions<
                vector_destroy_vector<
                    shared_ptr<T, U>,
                    allocator<shared_ptr<T, U>>,
                    vector<shared_ptr<T, U>, allocator<shared_ptr<T, U>>>,
                >,
            >,
        >();
        __make_exception_guard(
            &raw mut guard,
            vector_destroy_vector::<
                shared_ptr<T, U>,
                allocator<shared_ptr<T, U>>,
                vector<shared_ptr<T, U>, allocator<shared_ptr<T, U>>>,
            >::new(this),
        );
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_first_ptr_3(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::__complete(&raw mut guard);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __construct_at_end_first_ptr_3(
        this: *mut Self,
        __first: *const shared_ptr<T, U>,
        __last: *const shared_ptr<T, U>,
        __n: usize,
    ) where
        VectorConstructTransaction<shared_ptr<T, U>, allocator<shared_ptr<T, U>>, Self>: rt::Destroy,
    {
        rt::scoped!(
            VectorConstructTransaction<shared_ptr<T, U>, allocator<shared_ptr<T, U>>, Self>,
            tx = VectorConstructTransaction::<
                shared_ptr<T, U>,
                allocator<shared_ptr<T, U>>,
                vector<shared_ptr<T, U>, allocator<shared_ptr<T, U>>>,
            >::new(this, __n)
        );
        tx.__pos = __uninitialized_allocator_copy_allocator_8(
            __vector_layout::__alloc_mut(&raw mut (*this).__layout),
            __first,
            __last,
            tx.__pos,
        );
    }

    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_with_arg_11(
        this: *mut Self,
        __args: *const shared_ptr<T, U>,
    ) -> *mut shared_ptr<T, U>
    where
        __split_buffer<shared_ptr<T, U>>: rt::Destroy,
    {
        rt::scoped!(
            __split_buffer<shared_ptr<T, U>>,
            v = __split_buffer::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::construct_with_arg(*__vector_layout::__alloc_mut(&raw mut (*this).__layout), end, *__args);
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_back_with_arg_7(this: *mut Self, __args: *const shared_ptr<T, U>) -> *mut shared_ptr<T, U>
    where
        __split_buffer<shared_ptr<T, U>>: rt::Destroy,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::construct_with_arg(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                *__args,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_with_arg_11(this, __args);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> vector<pair<string_view, T>, allocator<pair<string_view, T>>> {
    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn assign_initializer_list_string_view(
        this: *mut Self,
        __il: initializer_list<pair<string_view, T>>,
    ) -> *mut Self
    where
        VectorConstructTransaction<pair<string_view, T>, allocator<pair<string_view, T>>, Self>: rt::Destroy,
    {
        Self::assign_first_ptr_4(this, __il.begin(), __il.end());
        this
    }
}

impl vector<usize, allocator<usize>> {
    #[inline]
    pub unsafe fn push_back_copy_usize_2(this: *mut Self, __x: usize) { Self::emplace_back_with_arg_usize(this, __x); }

    #[inline]
    pub unsafe fn reserve_usize(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__throw_length_error();
            }
            rt::scoped!(
                SplitBufferUsize,
                v = SplitBufferUsize::new_2(
                    __n,
                    Self::size(this),
                    *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
                )
            );
            __vector_layout::__relocate_usize(&raw mut (*this).__layout, &raw mut v);
        }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> vector<BasicPersistent<T, U>, allocator<BasicPersistent<T, U>>> {
    #[inline]
    pub unsafe fn push_back_basic_persistent(this: *mut Self, __x: *mut BasicPersistent<T, U>)
    where
        __split_buffer<BasicPersistent<T, U>>: rt::Destroy,
        U: GetPersistentRegion,
    {
        Self::emplace_back_basic_persistent(this, __x);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_basic_persistent(
        this: *mut Self,
        __args: *mut BasicPersistent<T, U>,
    ) -> *mut BasicPersistent<T, U>
    where
        __split_buffer<BasicPersistent<T, U>>: rt::Destroy,
        U: GetPersistentRegion,
    {
        rt::scoped!(
            __split_buffer<BasicPersistent<T, U>>,
            v = __split_buffer::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::construct_with_arg_allocator_4(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate_split_buffer_4(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_basic_persistent(
        this: *mut Self,
        __args: *mut BasicPersistent<T, U>,
    ) -> *mut BasicPersistent<T, U>
    where
        __split_buffer<BasicPersistent<T, U>>: rt::Destroy,
        U: GetPersistentRegion,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::construct_with_arg_allocator_4(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_basic_persistent(this, __args);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

impl vector<MemoryRegion, allocator<MemoryRegion>> {
    #[inline]
    pub unsafe fn push_back_memory_region(this: *mut Self, __x: *mut MemoryRegion) {
        Self::emplace_back_memory_region(this, __x);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_memory_region(
        this: *mut Self,
        __args: *mut MemoryRegion,
    ) -> *mut MemoryRegion {
        rt::scoped!(
            __split_buffer<MemoryRegion>,
            v = __split_buffer::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::<allocator<MemoryRegion>>::construct_move_ref(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_memory_region(this: *mut Self, __args: *mut MemoryRegion) -> *mut MemoryRegion {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<MemoryRegion>>::construct_move_ref(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_memory_region(this, __args);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

impl rt::Destroy for VectorStringPairString {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStringPairString) { VectorStringPairString::destroy_7(this) }
}

impl rt::Destroy for vector<string, allocator<string>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<string, allocator<string>>) { vector::destroy_4(this) }
}

impl rt::Destroy for vector<usize, allocator<usize>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<usize, allocator<usize>>) { vector::destroy_3(this) }
}

impl rt::Destroy for vector<SharedLibraryAddress, allocator<SharedLibraryAddress>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<SharedLibraryAddress, allocator<SharedLibraryAddress>>) {
        vector::destroy_2(this)
    }
}

impl<_Tp: Copy> v8_maybe::New for vector<_Tp, allocator<_Tp>> {
    #[inline(always)]
    unsafe fn new() -> Self { vector::<_Tp, allocator<_Tp>>::new() }
}

#[cfg(not(feature = "libv8.so"))]
impl<_Tp: Copy> NewWithN<usize> for vector<_Tp, allocator<_Tp>>
where
    VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    allocator_traits<allocator<_Tp>>: memory::Construct<allocator<_Tp>, _Tp>,
{
    #[inline(always)]
    unsafe fn new(__n: usize) -> Self { vector::<_Tp, allocator<_Tp>>::with_n(__n) }
}

pub trait Vallocate: Sized {
    unsafe fn __vallocate(this: *mut Self, __n: usize);
}

pub type VectorDestroyVectorChunkSourceChunk = vector_destroy_vector<
    ChunkSourceChunk,
    allocator<ChunkSourceChunk>,
    vector<ChunkSourceChunk, allocator<ChunkSourceChunk>>,
>;

#[cfg(feature = "cctest")]
pub type VectorDestroyVectorDefineNamedOwnICInterceptorConfig = vector_destroy_vector<
    DefineNamedOwnICInterceptorConfig,
    allocator<DefineNamedOwnICInterceptorConfig>,
    vector<DefineNamedOwnICInterceptorConfig, allocator<DefineNamedOwnICInterceptorConfig>>,
>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorGenReturnOverrideAccessor = vector_destroy_vector<
    GenReturnOverrideAccessor,
    allocator<GenReturnOverrideAccessor>,
    vector<GenReturnOverrideAccessor, allocator<GenReturnOverrideAccessor>>,
>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorBooleanMethodCallCandidate = vector_destroy_vector<
    BooleanMethodCallCandidate,
    allocator<BooleanMethodCallCandidate>,
    vector<BooleanMethodCallCandidate, allocator<BooleanMethodCallCandidate>>,
>;

#[cfg(feature = "cctest")]
pub type VectorDestroyVectorDynamicScriptCompiledEvent = vector_destroy_vector<
    DynamicScriptCompiledEvent,
    allocator<DynamicScriptCompiledEvent>,
    vector<DynamicScriptCompiledEvent, allocator<DynamicScriptCompiledEvent>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorRehashEntry =
    vector_destroy_vector<RehashEntry<LocalIsolate>, allocator<RehashEntry<LocalIsolate>>, VectorRehashEntry>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorFastIterateArrayEntry = vector_destroy_vector<
    FastIterateArrayEntry,
    allocator<FastIterateArrayEntry>,
    vector<FastIterateArrayEntry, allocator<FastIterateArrayEntry>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorRehashEntry_2 =
    vector_destroy_vector<RehashEntry<Isolate>, allocator<RehashEntry<Isolate>>, VectorRehashEntry_2>;

#[cfg(feature = "shell")]
pub type VectorDestroyVectorExecutionItem =
    vector_destroy_vector<ExecutionItem, allocator<ExecutionItem>, vector<ExecutionItem, allocator<ExecutionItem>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorGenerationLimit = vector_destroy_vector<
    GenerationLimit,
    allocator<GenerationLimit>,
    vector<GenerationLimit, allocator<GenerationLimit>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorValueAllocator =
    vector_destroy_vector<Value, allocator<Value>, vector<Value, allocator<Value>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorLastEdgeAndCounterAllocator = vector_destroy_vector<
    LastEdgeAndCounter,
    allocator<LastEdgeAndCounter>,
    vector<LastEdgeAndCounter, allocator<LastEdgeAndCounter>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorLoopHeader = vector_destroy_vector<
    MakeReschedulableLoopHeader,
    allocator<MakeReschedulableLoopHeader>,
    vector<MakeReschedulableLoopHeader, allocator<MakeReschedulableLoopHeader>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorOldLimit =
    vector_destroy_vector<OldLimit, allocator<OldLimit>, vector<OldLimit, allocator<OldLimit>>>;

#[cfg(feature = "cctest")]
pub type VectorDestroyVectorPersistentScriptData = vector_destroy_vector<
    PersistentScriptData,
    allocator<PersistentScriptData>,
    vector<PersistentScriptData, allocator<PersistentScriptData>>,
>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorGenReturnOverrideReceiver = vector_destroy_vector<
    GenReturnOverrideReceiver,
    allocator<GenReturnOverrideReceiver>,
    vector<GenReturnOverrideReceiver, allocator<GenReturnOverrideReceiver>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorTestCase = vector_destroy_vector<
    EncodeDecodeInt32TestDecodeErrorCasesTestTestBodyTestCase,
    allocator<EncodeDecodeInt32TestDecodeErrorCasesTestTestBodyTestCase>,
    vector<
        EncodeDecodeInt32TestDecodeErrorCasesTestTestBodyTestCase,
        allocator<EncodeDecodeInt32TestDecodeErrorCasesTestTestBodyTestCase>,
    >,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorTestCase_2 = vector_destroy_vector<
    EncodeDecodeString8TestErrorCasesTestTestBodyTestCase,
    allocator<EncodeDecodeString8TestErrorCasesTestTestBodyTestCase>,
    vector<
        EncodeDecodeString8TestErrorCasesTestTestBodyTestCase,
        allocator<EncodeDecodeString8TestErrorCasesTestTestBodyTestCase>,
    >,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorTestCase_4 = vector_destroy_vector<
    EncodeDecodeBinaryTestErrorCasesTestTestBodyTestCase,
    allocator<EncodeDecodeBinaryTestErrorCasesTestTestBodyTestCase>,
    vector<
        EncodeDecodeBinaryTestErrorCasesTestTestBodyTestCase,
        allocator<EncodeDecodeBinaryTestErrorCasesTestTestBodyTestCase>,
    >,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorTestCase_3 = vector_destroy_vector<
    EncodeDecodeString16TestErrorCasesTestTestBodyTestCase,
    allocator<EncodeDecodeString16TestErrorCasesTestTestBodyTestCase>,
    vector<
        EncodeDecodeString16TestErrorCasesTestTestBodyTestCase,
        allocator<EncodeDecodeString16TestErrorCasesTestTestBodyTestCase>,
    >,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorTestBodyWrapped = vector_destroy_vector<
    StrongRootAllocatorTestVectorOfStructNotRetainedTestTestBodyWrapped,
    StrongRootAllocator<StrongRootAllocatorTestVectorOfStructNotRetainedTestTestBodyWrapped>,
    vector<
        StrongRootAllocatorTestVectorOfStructNotRetainedTestTestBodyWrapped,
        StrongRootAllocator<StrongRootAllocatorTestVectorOfStructNotRetainedTestTestBodyWrapped>,
    >,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorYoungLimit =
    vector_destroy_vector<YoungLimit, allocator<YoungLimit>, vector<YoungLimit, allocator<YoungLimit>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorStackTraceDebugDetails = vector_destroy_vector<
    StackTraceDebugDetails,
    allocator<StackTraceDebugDetails>,
    vector<StackTraceDebugDetails, allocator<StackTraceDebugDetails>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorUnrecognizedFlag = vector_destroy_vector<
    UnrecognizedFlag,
    allocator<UnrecognizedFlag>,
    vector<UnrecognizedFlag, allocator<UnrecognizedFlag>>,
>;

#[cfg(feature = "benchmarks")]
pub type VectorDestroyVectorBenchmarkReporterRun = vector_destroy_vector<
    BenchmarkReporterRun,
    allocator<BenchmarkReporterRun>,
    vector<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>,
>;

#[cfg(feature = "benchmarks")]
pub type VectorDestroyVectorBigO = vector_destroy_vector<BigO, allocator<BigO>, vector<BigO, allocator<BigO>>>;

#[cfg(feature = "benchmarks")]
pub type VectorDestroyVectorCacheInfo =
    vector_destroy_vector<CacheInfo, allocator<CacheInfo>, vector<CacheInfo, allocator<CacheInfo>>>;

#[cfg(feature = "benchmarks")]
pub type VectorDestroyVectorBenchmarkInstance = vector_destroy_vector<
    BenchmarkInstance,
    allocator<BenchmarkInstance>,
    vector<BenchmarkInstance, allocator<BenchmarkInstance>>,
>;

#[cfg(feature = "benchmarks")]
pub type VectorDestroyVectorBenchmarkRunner = vector_destroy_vector<
    BenchmarkRunner,
    allocator<BenchmarkRunner>,
    vector<BenchmarkRunner, allocator<BenchmarkRunner>>,
>;

#[cfg(feature = "benchmarks")]
pub type VectorDestroyVectorStatistics =
    vector_destroy_vector<Statistics, allocator<Statistics>, vector<Statistics, allocator<Statistics>>>;

pub type VectorDestroyVectorI8Ptr =
    vector_destroy_vector<*mut i8, allocator<*mut i8>, vector<*mut i8, allocator<*mut i8>>>;

pub type VectorDestroyVectorI8 = vector_destroy_vector<i8, allocator<i8>, vector<i8, allocator<i8>>>;

pub type VectorDestroyVectorU16 = vector_destroy_vector<u16, allocator<u16>, vector<u16, allocator<u16>>>;

#[cfg(feature = "cctest")]
pub type VectorDestroyVectorRegisterThreadedTest = vector_destroy_vector<
    *const RegisterThreadedTest,
    allocator<*const RegisterThreadedTest>,
    vector<*const RegisterThreadedTest, allocator<*const RegisterThreadedTest>>,
>;

pub type VectorDestroyVectorStrAllocator =
    vector_destroy_vector<*const i8, allocator<*const i8>, vector<*const i8, allocator<*const i8>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorHeapObjectHeaderAllocator = vector_destroy_vector<
    *const HeapObjectHeader,
    allocator<*const HeapObjectHeader>,
    vector<*const HeapObjectHeader, allocator<*const HeapObjectHeader>>,
>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorViewInfoPtr = vector_destroy_vector<
    *const ViewInfo,
    allocator<*const ViewInfo>,
    vector<*const ViewInfo, allocator<*const ViewInfo>>,
>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorBuiltinGlobalAllocator = vector_destroy_vector<
    *const BuiltinGlobal,
    allocator<*const BuiltinGlobal>,
    vector<*const BuiltinGlobal, allocator<*const BuiltinGlobal>>,
>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorComponent = vector_destroy_vector<
    *const Component,
    allocator<*const Component>,
    vector<*const Component, allocator<*const Component>>,
>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorKnownKeyPtr = vector_destroy_vector<
    *const KnownKey,
    allocator<*const KnownKey>,
    vector<*const KnownKey, allocator<*const KnownKey>>,
>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorPrivateNamePtr = vector_destroy_vector<
    *const PrivateName,
    allocator<*const PrivateName>,
    vector<*const PrivateName, allocator<*const PrivateName>>,
>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorProgram =
    vector_destroy_vector<*const Program, allocator<*const Program>, vector<*const Program, allocator<*const Program>>>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorTunable =
    vector_destroy_vector<*const Tunable, allocator<*const Tunable>, vector<*const Tunable, allocator<*const Tunable>>>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorVariableAllocator = vector_destroy_vector<
    *const builder::Variable,
    allocator<*const builder::Variable>,
    vector<*const builder::Variable, allocator<*const builder::Variable>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorJsonObject = vector_destroy_vector<
    *const JsonObject,
    allocator<*const JsonObject>,
    vector<*const JsonObject, allocator<*const JsonObject>>,
>;

pub type VectorDestroyVectorStringPtr =
    vector_destroy_vector<*const string, allocator<*const string>, vector<*const string, allocator<*const string>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorMatcherDescriberInterface = vector_destroy_vector<
    *const MatcherDescriberInterface,
    allocator<*const MatcherDescriberInterface>,
    vector<*const MatcherDescriberInterface, allocator<*const MatcherDescriberInterface>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorTestInfoPtr = vector_destroy_vector<
    *const TestInfo,
    allocator<*const TestInfo>,
    vector<*const TestInfo, allocator<*const TestInfo>>,
>;

#[cfg(feature = "testing")]
pub type VectorDestroyVectorExpectationBasePtr = vector_destroy_vector<
    *const ExpectationBase,
    allocator<*const ExpectationBase>,
    vector<*const ExpectationBase, allocator<*const ExpectationBase>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorCpuProfileNode = vector_destroy_vector<
    *const CpuProfileNode,
    allocator<*const CpuProfileNode>,
    vector<*const CpuProfileNode, allocator<*const CpuProfileNode>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorMapUnion = vector_destroy_vector<
    *const TemplateHashMapEntryMap,
    allocator<*const TemplateHashMapEntryMap>,
    vector<*const TemplateHashMapEntryMap, allocator<*const TemplateHashMapEntryMap>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorSnapshotSourceScopeDataPtr = vector_destroy_vector<
    *const SnapshotSourceScopeData,
    allocator<*const SnapshotSourceScopeData>,
    vector<*const SnapshotSourceScopeData, allocator<*const SnapshotSourceScopeData>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorHeapGraphEdge = vector_destroy_vector<
    *const HeapGraphEdge,
    allocator<*const HeapGraphEdge>,
    vector<*const HeapGraphEdge, allocator<*const HeapGraphEdge>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorProfileNodePtr = vector_destroy_vector<
    *const profile_generator::ProfileNode,
    allocator<*const profile_generator::ProfileNode>,
    vector<*const profile_generator::ProfileNode, allocator<*const profile_generator::ProfileNode>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorCompilationDependency = vector_destroy_vector<
    *const CompilationDependency,
    allocator<*const CompilationDependency>,
    vector<*const CompilationDependency, allocator<*const CompilationDependency>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorOperator = vector_destroy_vector<
    *const Operator,
    allocator<*const Operator>,
    vector<*const Operator, allocator<*const Operator>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorNodeBase = vector_destroy_vector<
    *const NodeBase,
    allocator<*const NodeBase>,
    vector<*const NodeBase, allocator<*const NodeBase>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorVirtualObject = vector_destroy_vector<
    *const VirtualObject,
    allocator<*const VirtualObject>,
    vector<*const VirtualObject, allocator<*const VirtualObject>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorAggregateTypePtr = vector_destroy_vector<
    *const AggregateType,
    allocator<*const AggregateType>,
    vector<*const AggregateType, allocator<*const AggregateType>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorBuiltinPointerType = vector_destroy_vector<
    *const BuiltinPointerType,
    allocator<*const BuiltinPointerType>,
    vector<*const BuiltinPointerType, allocator<*const BuiltinPointerType>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorClassType = vector_destroy_vector<
    *const ClassType,
    allocator<*const ClassType>,
    vector<*const ClassType, allocator<*const ClassType>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorExternMacro = vector_destroy_vector<
    *const ExternMacro,
    allocator<*const ExternMacro>,
    vector<*const ExternMacro, allocator<*const ExternMacro>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorItemPtr =
    vector_destroy_vector<*const Item, allocator<*const Item>, vector<*const Item, allocator<*const Item>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorSubTypePtr =
    vector_destroy_vector<*const SubType, allocator<*const SubType>, vector<*const SubType, allocator<*const SubType>>>;

pub type VectorDestroyVectorVoidAllocator = vector_destroy_vector<
    *const rt::c_void,
    allocator<*const rt::c_void>,
    vector<*const rt::c_void, allocator<*const rt::c_void>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorCustomSpaceIndex = vector_destroy_vector<
    CustomSpaceIndex,
    allocator<CustomSpaceIndex>,
    vector<CustomSpaceIndex, allocator<CustomSpaceIndex>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorObjectStatsEntry = vector_destroy_vector<
    ObjectStatsEntry,
    allocator<ObjectStatsEntry>,
    vector<ObjectStatsEntry, allocator<ObjectStatsEntry>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorPageStatistics =
    vector_destroy_vector<PageStatistics, allocator<PageStatistics>, vector<PageStatistics, allocator<PageStatistics>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorSpaceStatistics = vector_destroy_vector<
    SpaceStatistics,
    allocator<SpaceStatistics>,
    vector<SpaceStatistics, allocator<SpaceStatistics>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorBlockAllocator = vector_destroy_vector<
    free_list_unittest::Block,
    allocator<free_list_unittest::Block>,
    vector<free_list_unittest::Block, allocator<free_list_unittest::Block>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorSweptPageState =
    vector_destroy_vector<SweptPageState, allocator<SweptPageState>, vector<SweptPageState, allocator<SweptPageState>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorTestAllocationSamplerAllocation = vector_destroy_vector<
    TestAllocationSamplerAllocation,
    allocator<TestAllocationSamplerAllocation>,
    vector<TestAllocationSamplerAllocation, allocator<TestAllocationSamplerAllocation>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorBasePage =
    vector_destroy_vector<*mut BasePage, allocator<*mut BasePage>, vector<*mut BasePage, allocator<*mut BasePage>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorGCedBasicCrossThreadPersistentStrongCrossThreadPersistentPolicy = vector_destroy_vector<
    BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>,
    allocator<BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>>,
    VectorGCedBasicCrossThreadPersistentStrongCrossThreadPersistentPolicy,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorGCedBasicCrossThreadPersistentWeakCrossThreadPersistentPolicy = vector_destroy_vector<
    BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>,
    allocator<BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>>,
    VectorGCedBasicCrossThreadPersistentWeakCrossThreadPersistentPolicy,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorGCedBasicMember = vector_destroy_vector<
    BasicMember<member_unittest::GCed, UntracedMemberTag, NoWriteBarrierPolicy>,
    allocator<BasicMember<member_unittest::GCed, UntracedMemberTag, NoWriteBarrierPolicy>>,
    VectorGCedBasicMember,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorGCedBasicPersistentGCedStrongPersistentPolicy = vector_destroy_vector<
    BasicPersistent<GCed, StrongPersistentPolicy>,
    allocator<BasicPersistent<GCed, StrongPersistentPolicy>>,
    VectorGCedBasicPersistentGCedStrongPersistentPolicy,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorGCedBasicPersistentGCedWeakPersistentPolicy = vector_destroy_vector<
    BasicPersistent<GCed, WeakPersistentPolicy>,
    allocator<BasicPersistent<GCed, WeakPersistentPolicy>>,
    VectorGCedBasicPersistentGCedWeakPersistentPolicy,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorGCedBasicPersistent131072 = vector_destroy_vector<
    BasicPersistent<heap_page_unittest::GCed<131072>, StrongPersistentPolicy>,
    allocator<BasicPersistent<heap_page_unittest::GCed<131072>, StrongPersistentPolicy>>,
    VectorGCedBasicPersistent131072,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorGCedBasicPersistent240 = vector_destroy_vector<
    BasicPersistent<sweeper_unittest::GCed<240>, StrongPersistentPolicy>,
    allocator<BasicPersistent<sweeper_unittest::GCed<240>, StrongPersistentPolicy>>,
    VectorGCedBasicPersistent240,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorGCedBasicPersistent8 = vector_destroy_vector<
    BasicPersistent<heap_page_unittest::GCed<8>, StrongPersistentPolicy>,
    allocator<BasicPersistent<heap_page_unittest::GCed<8>, StrongPersistentPolicy>>,
    VectorGCedBasicPersistent8,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorEphemeronKey = vector_destroy_vector<
    BasicPersistent<EphemeronKey, StrongPersistentPolicy>,
    allocator<BasicPersistent<EphemeronKey, StrongPersistentPolicy>>,
    VectorEphemeronKey,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorMicrotaskQueue = vector_destroy_vector<
    BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>,
    allocator<BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>>,
    VectorMicrotaskQueue,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorFreeListBlock =
    vector_destroy_vector<FreeListBlock, allocator<FreeListBlock>, vector<FreeListBlock, allocator<FreeListBlock>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorHeapObjectHeaderAllocator_2 = vector_destroy_vector<
    *mut HeapObjectHeader,
    allocator<*mut HeapObjectHeader>,
    vector<*mut HeapObjectHeader, allocator<*mut HeapObjectHeader>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorMoveListener = vector_destroy_vector<
    *mut MoveListener,
    allocator<*mut MoveListener>,
    vector<*mut MoveListener, allocator<*mut MoveListener>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorNormalPage = vector_destroy_vector<
    *mut heap_page::NormalPage,
    allocator<*mut heap_page::NormalPage>,
    vector<*mut heap_page::NormalPage, allocator<*mut heap_page::NormalPage>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorNormalPageSpace = vector_destroy_vector<
    *mut NormalPageSpace,
    allocator<*mut NormalPageSpace>,
    vector<*mut NormalPageSpace, allocator<*mut NormalPageSpace>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorPageMemoryRegion = vector_destroy_vector<
    *mut PageMemoryRegion,
    allocator<*mut PageMemoryRegion>,
    vector<*mut PageMemoryRegion, allocator<*mut PageMemoryRegion>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorPreFinalizer =
    vector_destroy_vector<PreFinalizer, allocator<PreFinalizer>, vector<PreFinalizer, allocator<PreFinalizer>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorAllocationObserver = vector_destroy_vector<
    *mut StatsCollectorAllocationObserver,
    allocator<*mut StatsCollectorAllocationObserver>,
    vector<*mut StatsCollectorAllocationObserver, allocator<*mut StatsCollectorAllocationObserver>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorSweepingOnMutatorThreadObserver = vector_destroy_vector<
    *mut SweepingOnMutatorThreadObserver,
    allocator<*mut SweepingOnMutatorThreadObserver>,
    vector<*mut SweepingOnMutatorThreadObserver, allocator<*mut SweepingOnMutatorThreadObserver>>,
>;

pub type VectorDestroyVectorF64Allocator = vector_destroy_vector<f64, allocator<f64>, vector<f64, allocator<f64>>>;

pub type VectorDestroyVectorF32Allocator = vector_destroy_vector<f32, allocator<f32>, vector<f32, allocator<f32>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorCopyableAnyAllocator =
    vector_destroy_vector<CopyableAny, allocator<CopyableAny>, vector<CopyableAny, allocator<CopyableAny>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorStringDictionaryEntry =
    vector_destroy_vector<DictionaryEntry<string>, allocator<DictionaryEntry<string>>, VectorStringDictionaryEntry>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorI32VectorDictionaryEntry = vector_destroy_vector<
    DictionaryEntry<vector<i32, allocator<i32>>>,
    AllocatorI32DictionaryEntry,
    VectorI32DictionaryEntry,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorU8DictionaryEntry = vector_destroy_vector<
    DictionaryEntry<vector<u8, allocator<u8>>>,
    AllocatorU8DictionaryEntry,
    VectorU8DictionaryEntry,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorU16DictionaryEntry = vector_destroy_vector<
    DictionaryEntry<vector<u16, allocator<u16>>>,
    AllocatorU16DictionaryEntry,
    VectorU16DictionaryEntry,
>;

pub type VectorDestroyVectorElementOfImplCorpusType =
    vector_destroy_vector<usize, allocator<usize>, vector<usize, allocator<usize>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorFilePathAndData = vector_destroy_vector<
    FilePathAndData,
    allocator<FilePathAndData>,
    vector<FilePathAndData, allocator<FilePathAndData>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorFuzzTestFuzzerImplInput = vector_destroy_vector<
    FuzzTestFuzzerImplInput,
    allocator<FuzzTestFuzzerImplInput>,
    vector<FuzzTestFuzzerImplInput, allocator<FuzzTestFuzzerImplInput>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorRegexpDFAEdgeAllocator =
    vector_destroy_vector<RegexpDFAEdge, allocator<RegexpDFAEdge>, vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorRegexpDFAState =
    vector_destroy_vector<RegexpDFAState, allocator<RegexpDFAState>, vector<RegexpDFAState, allocator<RegexpDFAState>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorStateTransition = vector_destroy_vector<
    StateTransition,
    allocator<StateTransition>,
    vector<StateTransition, allocator<StateTransition>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorASTNodePtr =
    vector_destroy_vector<*mut ASTNode, allocator<*mut ASTNode>, vector<*mut ASTNode, allocator<*mut ASTNode>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorASTNodeAllocator =
    vector_destroy_vector<ASTNode, allocator<ASTNode>, vector<ASTNode, allocator<ASTNode>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorIRObject =
    vector_destroy_vector<IRObject, allocator<IRObject>, vector<IRObject, allocator<IRObject>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorWorklistLocal = vector_destroy_vector<
    WorklistLocal<TaggedHeapObject, 64>,
    allocator<WorklistLocal<TaggedHeapObject, 64>>,
    VectorWorklistLocal,
>;

pub type VectorDestroyVectorLocale =
    vector_destroy_vector<Locale, allocator<Locale>, vector<Locale, allocator<Locale>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorMeasureUnit =
    vector_destroy_vector<MeasureUnit, allocator<MeasureUnit>, vector<MeasureUnit, allocator<MeasureUnit>>>;

pub type VectorDestroyVectorUnicodeString =
    vector_destroy_vector<UnicodeString, allocator<UnicodeString>, vector<UnicodeString, allocator<UnicodeString>>>;

pub type VectorDestroyVectorI32Allocator = vector_destroy_vector<i32, allocator<i32>, vector<i32, allocator<i32>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorI32RecyclingZoneAllocator =
    vector_destroy_vector<i32, RecyclingZoneAllocator<i32>, vector_2<i32, RecyclingZoneAllocator<i32>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorZoneIntAllocator =
    vector_destroy_vector<i32, ZoneIntAllocator, vector_2<i32, ZoneIntAllocator>>;

pub type VectorDestroyVectorIsizeAllocator =
    vector_destroy_vector<isize, allocator<isize>, vector<isize, allocator<isize>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorFrame = vector_destroy_vector<Frame, allocator<Frame>, vector<Frame, allocator<Frame>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorPrefilter =
    vector_destroy_vector<*mut Prefilter, allocator<*mut Prefilter>, vector<*mut Prefilter, allocator<*mut Prefilter>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorPrefilterTreeEntry = vector_destroy_vector<
    PrefilterTreeEntry,
    allocator<PrefilterTreeEntry>,
    vector<PrefilterTreeEntry, allocator<PrefilterTreeEntry>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorProgInst =
    vector_destroy_vector<ProgInst, allocator<ProgInst>, vector<ProgInst, allocator<ProgInst>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorRE2 =
    vector_destroy_vector<*mut RE2, allocator<*mut RE2>, vector<*mut RE2, allocator<*mut RE2>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorRegexp =
    vector_destroy_vector<*mut Regexp, allocator<*mut Regexp>, vector<*mut Regexp, allocator<*mut Regexp>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorRuneRange =
    vector_destroy_vector<RuneRange, allocator<RuneRange>, vector<RuneRange, allocator<RuneRange>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorSplice =
    vector_destroy_vector<Splice, allocator<Splice>, vector<Splice, allocator<Splice>>>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorExpressionSimplifierSlot = vector_destroy_vector<
    ExpressionSimplifierSlot,
    allocator<ExpressionSimplifierSlot>,
    vector<ExpressionSimplifierSlot, allocator<ExpressionSimplifierSlot>>,
>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorFakeComponent = vector_destroy_vector<
    *mut FakeComponent,
    allocator<*mut FakeComponent>,
    vector<*mut FakeComponent, allocator<*mut FakeComponent>>,
>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorFileResult =
    vector_destroy_vector<FileResult, allocator<FileResult>, vector<FileResult, allocator<FileResult>>>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorHit = vector_destroy_vector<Hit, allocator<Hit>, vector<Hit, allocator<Hit>>>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorHostObject =
    vector_destroy_vector<HostObject, allocator<HostObject>, vector<HostObject, allocator<HostObject>>>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorParam = vector_destroy_vector<Param, allocator<Param>, vector<Param, allocator<Param>>>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorRarityStateEntry = vector_destroy_vector<
    RarityStateEntry,
    allocator<RarityStateEntry>,
    vector<RarityStateEntry, allocator<RarityStateEntry>>,
>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorRuleAllocator = vector_destroy_vector<
    amplifier::Rule,
    allocator<amplifier::Rule>,
    vector<amplifier::Rule, allocator<amplifier::Rule>>,
>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorViewInfoAllocator =
    vector_destroy_vector<ViewInfo, allocator<ViewInfo>, vector<ViewInfo, allocator<ViewInfo>>>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorWasmBuilderGlobal = vector_destroy_vector<
    WasmBuilderGlobal,
    allocator<WasmBuilderGlobal>,
    vector<WasmBuilderGlobal, allocator<WasmBuilderGlobal>>,
>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorAmplifyStrategyInfo = vector_destroy_vector<
    AmplifyStrategyInfo,
    allocator<AmplifyStrategyInfo>,
    vector<AmplifyStrategyInfo, allocator<AmplifyStrategyInfo>>,
>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorApiGenerator =
    vector_destroy_vector<ApiGenerator, allocator<ApiGenerator>, vector<ApiGenerator, allocator<ApiGenerator>>>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorArgSpec =
    vector_destroy_vector<ArgSpec, allocator<ArgSpec>, vector<ArgSpec, allocator<ArgSpec>>>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorMemberSlot =
    vector_destroy_vector<MemberSlot, allocator<MemberSlot>, vector<MemberSlot, allocator<MemberSlot>>>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorBuilderSlotAllocator =
    vector_destroy_vector<BuilderSlot, allocator<BuilderSlot>, vector<BuilderSlot, allocator<BuilderSlot>>>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorBuiltinFunction = vector_destroy_vector<
    BuiltinFunction,
    allocator<BuiltinFunction>,
    vector<BuiltinFunction, allocator<BuiltinFunction>>,
>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorBuiltinGlobal =
    vector_destroy_vector<BuiltinGlobal, allocator<BuiltinGlobal>, vector<BuiltinGlobal, allocator<BuiltinGlobal>>>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorBuiltinType =
    vector_destroy_vector<BuiltinType, allocator<BuiltinType>, vector<BuiltinType, allocator<BuiltinType>>>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorCaptureTrigger =
    vector_destroy_vector<CaptureTrigger, allocator<CaptureTrigger>, vector<CaptureTrigger, allocator<CaptureTrigger>>>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorClassMemberPlanMember = vector_destroy_vector<
    ClassMemberPlanMember,
    allocator<ClassMemberPlanMember>,
    vector<ClassMemberPlanMember, allocator<ClassMemberPlanMember>>,
>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorCoverageMapRegion = vector_destroy_vector<
    CoverageMapRegion,
    allocator<CoverageMapRegion>,
    vector<CoverageMapRegion, allocator<CoverageMapRegion>>,
>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorWatchRun =
    vector_destroy_vector<WatchRun, allocator<WatchRun>, vector<WatchRun, allocator<WatchRun>>>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorDiscoveredApi =
    vector_destroy_vector<DiscoveredApi, allocator<DiscoveredApi>, vector<DiscoveredApi, allocator<DiscoveredApi>>>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorDiscoveredMember = vector_destroy_vector<
    DiscoveredMember,
    allocator<DiscoveredMember>,
    vector<DiscoveredMember, allocator<DiscoveredMember>>,
>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorEnumList =
    vector_destroy_vector<EnumList, allocator<EnumList>, vector<EnumList, allocator<EnumList>>>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorDiscoveredSignatureEntry = vector_destroy_vector<
    DiscoveredSignatureEntry,
    allocator<DiscoveredSignatureEntry>,
    vector<DiscoveredSignatureEntry, allocator<DiscoveredSignatureEntry>>,
>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorExploreArg =
    vector_destroy_vector<ExploreArg, allocator<ExploreArg>, vector<ExploreArg, allocator<ExploreArg>>>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorExploreProbe =
    vector_destroy_vector<ExploreProbe, allocator<ExploreProbe>, vector<ExploreProbe, allocator<ExploreProbe>>>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorTargetFlagEntry = vector_destroy_vector<
    TargetFlagEntry,
    allocator<TargetFlagEntry>,
    vector<TargetFlagEntry, allocator<TargetFlagEntry>>,
>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorGenContext =
    vector_destroy_vector<GenContext, allocator<GenContext>, vector<GenContext, allocator<GenContext>>>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorGeneratorPtr =
    vector_destroy_vector<*mut Generator, allocator<*mut Generator>, vector<*mut Generator, allocator<*mut Generator>>>;

pub type VectorDestroyVectorJsType = vector_destroy_vector<u8, allocator<u8>, vector<u8, allocator<u8>>>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorJsonValue =
    vector_destroy_vector<JsonValue, allocator<JsonValue>, vector<JsonValue, allocator<JsonValue>>>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorKnownKeyAllocator =
    vector_destroy_vector<KnownKey, allocator<KnownKey>, vector<KnownKey, allocator<KnownKey>>>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorMutatorPtr =
    vector_destroy_vector<*mut Mutator, allocator<*mut Mutator>, vector<*mut Mutator, allocator<*mut Mutator>>>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorNativeFunction =
    vector_destroy_vector<NativeFunction, allocator<NativeFunction>, vector<NativeFunction, allocator<NativeFunction>>>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorOptionKey =
    vector_destroy_vector<OptionKey, allocator<OptionKey>, vector<OptionKey, allocator<OptionKey>>>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorOptionsBag =
    vector_destroy_vector<OptionsBag, allocator<OptionsBag>, vector<OptionsBag, allocator<OptionsBag>>>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorParamSpec =
    vector_destroy_vector<ParamSpec, allocator<ParamSpec>, vector<ParamSpec, allocator<ParamSpec>>>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorPrivateNameAllocator =
    vector_destroy_vector<PrivateName, allocator<PrivateName>, vector<PrivateName, allocator<PrivateName>>>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorReducerPtr =
    vector_destroy_vector<*mut Reducer, allocator<*mut Reducer>, vector<*mut Reducer, allocator<*mut Reducer>>>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorShapesGenerator = vector_destroy_vector<
    ShapesGenerator,
    allocator<ShapesGenerator>,
    vector<ShapesGenerator, allocator<ShapesGenerator>>,
>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorVariable = vector_destroy_vector<
    builder::Variable,
    allocator<builder::Variable>,
    vector<builder::Variable, allocator<builder::Variable>>,
>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorWasmSignature =
    vector_destroy_vector<WasmSignature, allocator<WasmSignature>, vector<WasmSignature, allocator<WasmSignature>>>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorArenaDestructor = vector_destroy_vector<
    ArenaDestructor,
    allocator<ArenaDestructor>,
    vector<ArenaDestructor, allocator<ArenaDestructor>>,
>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorArenaSegment =
    vector_destroy_vector<ArenaSegment, allocator<ArenaSegment>, vector<ArenaSegment, allocator<ArenaSegment>>>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorBinding = vector_destroy_vector<
    *mut scope::Binding,
    allocator<*mut scope::Binding>,
    vector<*mut scope::Binding, allocator<*mut scope::Binding>>,
>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorExpressionAllocator = vector_destroy_vector<
    *mut Expression,
    allocator<*mut Expression>,
    vector<*mut Expression, allocator<*mut Expression>>,
>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorIdentifier = vector_destroy_vector<
    *mut crate::experimental::redline::fast::ast::Identifier,
    allocator<*mut crate::experimental::redline::fast::ast::Identifier>,
    vector<
        *mut crate::experimental::redline::fast::ast::Identifier,
        allocator<*mut crate::experimental::redline::fast::ast::Identifier>,
    >,
>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorNodeAllocator = vector_destroy_vector<
    *mut crate::experimental::redline::fast::ast::Node,
    allocator<*mut crate::experimental::redline::fast::ast::Node>,
    vector<
        *mut crate::experimental::redline::fast::ast::Node,
        allocator<*mut crate::experimental::redline::fast::ast::Node>,
    >,
>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorFunctionState = vector_destroy_vector<
    ParserFunctionState,
    allocator<ParserFunctionState>,
    vector<ParserFunctionState, allocator<ParserFunctionState>>,
>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorScopePtr = vector_destroy_vector<
    *mut scope::Scope,
    allocator<*mut scope::Scope>,
    vector<*mut scope::Scope, allocator<*mut scope::Scope>>,
>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorAnnexBFunction =
    vector_destroy_vector<AnnexBFunction, allocator<AnnexBFunction>, vector<AnnexBFunction, allocator<AnnexBFunction>>>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorPendingReference = vector_destroy_vector<
    PendingReference,
    allocator<PendingReference>,
    vector<PendingReference, allocator<PendingReference>>,
>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorStatement =
    vector_destroy_vector<*mut Statement, allocator<*mut Statement>, vector<*mut Statement, allocator<*mut Statement>>>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorSwitchCase = vector_destroy_vector<
    *mut SwitchCase,
    allocator<*mut SwitchCase>,
    vector<*mut SwitchCase, allocator<*mut SwitchCase>>,
>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorTemplateElement = vector_destroy_vector<
    *mut TemplateElement,
    allocator<*mut TemplateElement>,
    vector<*mut TemplateElement, allocator<*mut TemplateElement>>,
>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorVariableDeclarator = vector_destroy_vector<
    *mut VariableDeclarator,
    allocator<*mut VariableDeclarator>,
    vector<*mut VariableDeclarator, allocator<*mut VariableDeclarator>>,
>;

pub type VectorDestroyVectorI16Allocator = vector_destroy_vector<i16, allocator<i16>, vector<i16, allocator<i16>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorStringMapConstIteratorOrderedStats = vector_destroy_vector<
    MapConstIteratorOrderedStats,
    allocator<MapConstIteratorOrderedStats>,
    vector<MapConstIteratorOrderedStats, allocator<MapConstIteratorOrderedStats>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorStringMapConstIteratorPhaseStats = vector_destroy_vector<
    MapConstIteratorPhaseStats,
    allocator<MapConstIteratorPhaseStats>,
    vector<MapConstIteratorPhaseStats, allocator<MapConstIteratorPhaseStats>>,
>;

#[cfg(feature = "shell")]
pub type VectorDestroyVectorStringMapIterator = vector_destroy_vector<
    MapIteratorModule,
    allocator<MapIteratorModule>,
    vector<MapIteratorModule, allocator<MapIteratorModule>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorI8State =
    vector_destroy_vector<__state, allocator<__state>, vector<__state, allocator<__state>>>;

pub type VectorDestroyVectorF64Array = vector_destroy_vector<array<f64, 8>, allocator<array<f64, 8>>, VectorF64Array>;

pub type VectorDestroyVectorF32Array16 = vector_destroy_vector<array<f32, 16>, allocator<array<f32, 16>>, VectorF32_16>;

pub type VectorDestroyVectorF32Array8 = vector_destroy_vector<array<f32, 8>, allocator<array<f32, 8>>, VectorF32_8>;

pub type VectorDestroyVectorI32ArrayAllocator =
    vector_destroy_vector<array<i32, 4>, allocator<array<i32, 4>>, VectorI32Array>;

pub type VectorDestroyVectorI16Array = vector_destroy_vector<array<i16, 16>, allocator<array<i16, 16>>, VectorI16>;

pub type VectorDestroyVectorI8Array = vector_destroy_vector<array<i8, 32>, allocator<array<i8, 32>>, VectorI8Array32>;

pub type VectorDestroyVectorU8Array16 = vector_destroy_vector<array<u8, 16>, allocator<array<u8, 16>>, VectorU8Array16>;

pub type VectorDestroyVectorU8Array32 = vector_destroy_vector<array<u8, 32>, allocator<array<u8, 32>>, VectorU8Array32>;

pub type VectorDestroyVectorUsizeArray12 =
    vector_destroy_vector<array<usize, 12>, allocator<array<usize, 12>>, VectorUsizeArray12>;

pub type VectorDestroyVectorUsizeArray4 =
    vector_destroy_vector<array<usize, 4>, allocator<array<usize, 4>>, VectorUsizeArray4>;

pub type VectorDestroyVectorUsizeArray8 =
    vector_destroy_vector<array<usize, 8>, allocator<array<usize, 8>>, VectorUsizeArray8>;

pub type VectorDestroyVectorU16Array = vector_destroy_vector<array<u16, 16>, allocator<array<u16, 16>>, VectorU16Array>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorSimd128Allocator2 =
    vector_destroy_vector<array<Simd128, 2>, allocator<array<Simd128, 2>>, VectorSimd128_2>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorSimd128Allocator3 =
    vector_destroy_vector<array<Simd128, 3>, allocator<array<Simd128, 3>>, VectorSimd128_3>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorSimd128Allocator4 =
    vector_destroy_vector<array<Simd128, 4>, allocator<array<Simd128, 4>>, VectorSimd128_4>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorCsubMatch =
    vector_destroy_vector<csub_match, allocator<csub_match>, vector<csub_match, allocator<csub_match>>>;

#[cfg(feature = "testing")]
pub type VectorDestroyVectorPath = vector_destroy_vector<path, allocator<path>, vector<path, allocator<path>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorCopyableAnyListAllocator = vector_destroy_vector<
    list<CopyableAny, allocator<CopyableAny>>,
    allocator<list<CopyableAny, allocator<CopyableAny>>>,
    VectorCopyableAnyList,
>;

pub type VectorDestroyVectorElementOfImplCorpusTypeAllocatorList = vector_destroy_vector<
    list<ElementOfImplCorpusType, allocator<usize>>,
    allocator<list<ElementOfImplCorpusType, allocator<usize>>>,
    VectorElementOfImplCorpusTypeList,
>;

pub type VectorDestroyVectorI32ListAllocator =
    vector_destroy_vector<list<i32, allocator<i32>>, allocator<list<i32, allocator<i32>>>, VectorI32List>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorI8ListTuple = vector_destroy_vector<
    list<TupleI8, allocator<TupleI8>>,
    allocator<list<TupleI8, allocator<TupleI8>>>,
    VectorI8ListTuple,
>;

pub type VectorDestroyVectorElementOfImplCorpusTypeListElementOfImplCorpusType = vector_destroy_vector<
    ListElementOfImplCorpusType,
    allocator<ListElementOfImplCorpusType>,
    vector<ListElementOfImplCorpusType, allocator<ListElementOfImplCorpusType>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorElementOfImplCorpusTypeListU8 = vector_destroy_vector<
    list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>,
    allocator<list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>>,
    VectorElementOfImplCorpusTypeList_2,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorU8ListTuple = vector_destroy_vector<
    list<TupleU8ListU8, allocator<TupleU8ListU8>>,
    allocator<list<TupleU8ListU8, allocator<TupleU8ListU8>>>,
    VectorU8ListTuple,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorStringList = vector_destroy_vector<
    list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>,
    allocator<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
    VectorStringTuple,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorI8ListVariant = vector_destroy_vector<
    list<TupleI8Variant, allocator<TupleI8Variant>>,
    allocator<list<TupleI8Variant, allocator<TupleI8Variant>>>,
    VectorI8ListVariant,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorElementOfImplCorpusTypeVariantList = vector_destroy_vector<
    list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
    allocator<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>,
    VectorElementOfImplCorpusTypeVariantList,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorTupleListList = vector_destroy_vector<
    list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>,
    allocator<list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>>,
    VectorVariantTuple,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorTupleListVariant = vector_destroy_vector<
    list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
    allocator<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>,
    VectorElementOfImplCorpusTypeVariantVariant,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorU8ListAllocator = vector_destroy_vector<
    list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>,
    allocator<list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>>,
    VectorU8List,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorVariantListList = vector_destroy_vector<
    list<VariantVariant, allocator<VariantVariant>>,
    allocator<list<VariantVariant, allocator<VariantVariant>>>,
    VectorTupleList,
>;

pub type VectorDestroyVectorI32Map = vector_destroy_vector<
    MapI32I32Allocator,
    allocator<MapI32I32Allocator>,
    vector<MapI32I32Allocator, allocator<MapI32I32Allocator>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorStringMap =
    vector_destroy_vector<MapValueString, allocator<MapValueString>, vector<MapValueString, allocator<MapValueString>>>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorTypePtr =
    vector_destroy_vector<optional<*const Type>, allocator<optional<*const Type>>, VectorTypePtr>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorASTNodeOptional = vector_destroy_vector<
    OptionalASTNode,
    allocator<OptionalASTNode>,
    vector<OptionalASTNode, allocator<OptionalASTNode>>,
>;

pub type VectorDestroyVectorI32Optional =
    vector_destroy_vector<optional<i32>, allocator<optional<i32>>, VectorI32Optional>;

pub type VectorDestroyVectorI8Pair = vector_destroy_vector<pair<i8, i8>, allocator<pair<i8, i8>>, VectorI8Pair>;

pub type VectorDestroyVectorStrPairStr =
    vector_destroy_vector<pair<*const i8, *const i8>, allocator<pair<*const i8, *const i8>>, VectorStrPairStr>;

pub type VectorDestroyVectorStrPairI32 =
    vector_destroy_vector<pair<*const i8, i32>, allocator<pair<*const i8, i32>>, VectorStrPairI32>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorBuiltinGlobalPair = vector_destroy_vector<
    pair<*const BuiltinGlobal, *const BuiltinFunction>,
    allocator<pair<*const BuiltinGlobal, *const BuiltinFunction>>,
    VectorBuiltinGlobal,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorUseCounterFeatureAllocator = vector_destroy_vector<
    pair<UseCounterFeature, i32>,
    allocator<pair<UseCounterFeature, i32>>,
    VectorUseCounterFeature,
>;

pub type VectorDestroyVectorVoidPair = vector_destroy_vector<
    pair<*const rt::c_void, *const rt::c_void>,
    allocator<pair<*const rt::c_void, *const rt::c_void>>,
    VectorVoid,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorHeapObjectHeaderPair = vector_destroy_vector<
    pair<*mut HeapObjectHeader, bool>,
    allocator<pair<*mut HeapObjectHeader, bool>>,
    VectorHeapObjectHeader,
>;

pub type VectorDestroyVectorF64Pair =
    vector_destroy_vector<pair<f64, usize>, allocator<pair<f64, usize>>, VectorF64Pair>;

pub type VectorDestroyVectorI32PairI32 =
    vector_destroy_vector<pair<i32, i32>, allocator<pair<i32, i32>>, VectorI32PairI32>;

pub type VectorDestroyVectorI32PairUsize =
    vector_destroy_vector<pair<i32, usize>, allocator<pair<i32, usize>>, VectorI32PairUsize>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorI32PairLabel =
    vector_destroy_vector<pair<i32, *mut Label>, allocator<pair<i32, *mut Label>>, VectorI32PairLabel>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorI32PairValueNode =
    vector_destroy_vector<pair<i32, *mut ValueNode>, allocator<pair<i32, *mut ValueNode>>, VectorI32PairValueNode>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorI32PairString16 =
    vector_destroy_vector<pair<i32, String16>, allocator<pair<i32, String16>>, VectorI32PairString16>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorBuilderSlotPair = vector_destroy_vector<
    pair<BuilderSlot, *mut Statement>,
    allocator<pair<BuilderSlot, *mut Statement>>,
    VectorBuilderSlot,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorTaskRunner =
    vector_destroy_vector<PairTaskRunner, allocator<PairTaskRunner>, vector<PairTaskRunner, allocator<PairTaskRunner>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorNativeModulePair = vector_destroy_vector<
    pair<shared_ptr<NativeModule>, bool>,
    allocator<pair<shared_ptr<NativeModule>, bool>>,
    VectorNativeModulePair,
>;

pub type VectorDestroyVectorU8PairU8 =
    vector_destroy_vector<PairU8SpanU8, allocator<PairU8SpanU8>, vector<PairU8SpanU8, allocator<PairU8SpanU8>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorU8PairTestObject = vector_destroy_vector<
    PairU8SpanTestObject,
    allocator<PairU8SpanTestObject>,
    vector<PairU8SpanTestObject, allocator<PairU8SpanTestObject>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorU8PairDomainDispatcher = vector_destroy_vector<
    PairU8SpanDomainDispatcher,
    allocator<PairU8SpanDomainDispatcher>,
    vector<PairU8SpanDomainDispatcher, allocator<PairU8SpanDomainDispatcher>>,
>;

pub type VectorDestroyVectorU8PairMember =
    vector_destroy_vector<pair<span<u8, *const u8>, rt::MemberFn>, AllocatorU8Pair, VectorU8Pair>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorStringPairPairValue =
    vector_destroy_vector<pair<string, Value>, allocator<pair<string, Value>>, VectorStringPairValue>;

pub type VectorDestroyVectorStringPairPairF64 =
    vector_destroy_vector<pair<string, f64>, allocator<pair<string, f64>>, VectorStringPairF64>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorStringPairPairRegexp =
    vector_destroy_vector<pair<string, *mut Regexp>, allocator<pair<string, *mut Regexp>>, VectorStringPairRegexp>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorStringPairPairJsonValue =
    vector_destroy_vector<pair<string, JsonValue>, allocator<pair<string, JsonValue>>, VectorStringPairJsonValue>;

pub type VectorDestroyVectorStringPairPairString =
    vector_destroy_vector<pair<string, string>, allocator<pair<string, string>>, VectorStringPairString>;

pub type VectorDestroyVectorStringPairPairUsize =
    vector_destroy_vector<pair<string, usize>, allocator<pair<string, usize>>, VectorStringPairUsize>;

#[cfg(feature = "shell")]
pub type VectorDestroyVectorStringPairPairCounter =
    vector_destroy_vector<pair<string, *mut Counter>, allocator<pair<string, *mut Counter>>, VectorStringPairCounter>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorStringPairPairByteSize =
    vector_destroy_vector<pair<string, ByteSize>, allocator<pair<string, ByteSize>>, VectorStringPairByteSize>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorStringPairPairJsonValue_2 = vector_destroy_vector<
    pair<string, json::JsonValue>,
    allocator<pair<string, json::JsonValue>>,
    VectorStringPairJsonValue_2,
>;

pub type VectorDestroyVectorStringViewPairBool =
    vector_destroy_vector<pair<string_view, bool>, allocator<pair<string_view, bool>>, VectorStringViewBool>;

pub type VectorDestroyVectorStringViewPairI32 =
    vector_destroy_vector<pair<string_view, i32>, allocator<pair<string_view, i32>>, VectorStringViewI32>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorStringViewPairExpression = vector_destroy_vector<
    pair<string_view, *mut Expression>,
    allocator<pair<string_view, *mut Expression>>,
    VectorStringViewExpression,
>;

pub type VectorDestroyVectorStringViewPairStringView = vector_destroy_vector<
    pair<string_view, string_view>,
    allocator<pair<string_view, string_view>>,
    VectorStringViewStringView,
>;

pub type VectorDestroyVectorI32VectorPair =
    vector_destroy_vector<PairI32Vector, allocator<PairI32Vector>, vector<PairI32Vector, allocator<PairI32Vector>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorStringPairHasSubstrMatcher = vector_destroy_vector<
    pair<PolymorphicMatcher<HasSubstrMatcher>, LineAndColumn>,
    allocator<pair<PolymorphicMatcher<HasSubstrMatcher>, LineAndColumn>>,
    VectorStringHasSubstrMatcher,
>;

pub type VectorDestroyVectorU32PairF64 =
    vector_destroy_vector<pair<u32, f64>, allocator<pair<u32, f64>>, VectorU32PairF64>;

pub type VectorDestroyVectorU32PairI32 =
    vector_destroy_vector<pair<u32, i32>, allocator<pair<u32, i32>>, VectorU32PairI32>;

pub type VectorDestroyVectorU32PairString =
    vector_destroy_vector<pair<u32, string>, allocator<pair<u32, string>>, VectorU32PairString>;

pub type VectorDestroyVectorU32PairU8 = vector_destroy_vector<pair<u32, u8>, allocator<pair<u32, u8>>, VectorU32PairU8>;

pub type VectorDestroyVectorU32PairU32 =
    vector_destroy_vector<pair<u32, u32>, allocator<pair<u32, u32>>, VectorU32PairU32>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorU32PairCallTargetVector = vector_destroy_vector<
    pair<u32, CallTargetVector>,
    allocator<pair<u32, CallTargetVector>>,
    VectorU32PairCallTargetVector,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorU32PairUnresolvedForwardRef = vector_destroy_vector<
    pair<u32, UnresolvedForwardRef<Isolate>>,
    allocator<pair<u32, UnresolvedForwardRef<Isolate>>>,
    VectorU32PairUnresolvedForwardRef,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorU32PairUnresolvedForwardRef_2 = vector_destroy_vector<
    pair<u32, UnresolvedForwardRef<LocalIsolate>>,
    allocator<pair<u32, UnresolvedForwardRef<LocalIsolate>>>,
    VectorU32PairUnresolvedForwardRef_2,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorU32PairWellKnownImport = vector_destroy_vector<
    pair<u32, WellKnownImport>,
    allocator<pair<u32, WellKnownImport>>,
    VectorU32PairWellKnownImport,
>;

pub type VectorDestroyVectorFnPair =
    vector_destroy_vector<PairFn, allocator<PairFn>, vector<PairFn, allocator<PairFn>>>;

pub type VectorDestroyVectorUsizePairStr =
    vector_destroy_vector<pair<usize, *const i8>, allocator<pair<usize, *const i8>>, VectorUsizePairStr>;

pub type VectorDestroyVectorUsizePairI32 =
    vector_destroy_vector<pair<usize, i32>, allocator<pair<usize, i32>>, VectorUsizePairI32>;

pub type VectorDestroyVectorUsizePairU32 =
    vector_destroy_vector<pair<usize, u32>, allocator<pair<usize, u32>>, VectorUsizePairU32>;

pub type VectorDestroyVectorUsizePairUsize =
    vector_destroy_vector<pair<usize, usize>, allocator<pair<usize, usize>>, VectorUsizePairUsize>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorUsizePairNormalPage = vector_destroy_vector<
    pair<usize, *mut NormalPage>,
    allocator<pair<usize, *mut NormalPage>>,
    VectorUsizePairNormalPage,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorContextPair = vector_destroy_vector<
    pair<Global<Context>, *const i8>,
    allocator<pair<Global<Context>, *const i8>>,
    VectorContextPair,
>;

#[cfg(feature = "shell")]
pub type VectorDestroyVectorStringPairGlobal =
    vector_destroy_vector<pair<Global<String>, Global<Module>>, AllocatorStringGlobal, VectorStringPairGlobal>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorJSDispatchHandlePair =
    vector_destroy_vector<pair<JSDispatchHandle, u16>, allocator<pair<JSDispatchHandle, u16>>, VectorJSDispatchHandle>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorGlobalHandlesNodePair = vector_destroy_vector<
    pair<*mut GlobalHandlesNode, PendingPhantomCallback>,
    allocator<pair<*mut GlobalHandlesNode, PendingPhantomCallback>>,
    VectorGlobalHandlesNode,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorAccessorPairHandle = vector_destroy_vector<
    pair<Handle<AccessorPair>, Handle<NativeContext>>,
    AllocatorAccessorPairHandle,
    VectorAccessorPairHandle,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorObjectPair =
    vector_destroy_vector<pair<Handle<Object>, Handle<Object>>, AllocatorObject, VectorObjectPair>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorSharedFunctionInfoPair = vector_destroy_vector<
    pair<Handle<SharedFunctionInfo>, Handle<AbstractCode>>,
    AllocatorSharedFunctionInfoHandle,
    VectorSharedFunctionInfoPair,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorStringPairHandle = vector_destroy_vector<
    pair<Handle<crate::src::objects::string::String>, Handle<Object>>,
    AllocatorStringHandle,
    VectorStringPairHandle,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorLiteralClassLiteralProperty = vector_destroy_vector<
    pair<*mut Literal, *mut Accessors<ClassLiteralProperty>>,
    allocator<pair<*mut Literal, *mut Accessors<ClassLiteralProperty>>>,
    VectorLiteralClassLiteralProperty,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorLiteralObjectLiteralProperty = vector_destroy_vector<
    pair<*mut Literal, *mut Accessors<ObjectLiteralProperty>>,
    allocator<pair<*mut Literal, *mut Accessors<ObjectLiteralProperty>>>,
    VectorLiteralObjectLiteralProperty,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorParallelWorkItem = vector_destroy_vector<
    pair<ParallelWorkItem, *mut MutablePage>,
    allocator<pair<ParallelWorkItem, *mut MutablePage>>,
    VectorParallelWorkItem,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorVariablePair = vector_destroy_vector<
    pair<*mut Variable, *mut Variable>,
    allocator<pair<*mut Variable, *mut Variable>>,
    VectorVariable,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorVariableProxy =
    vector_destroy_vector<pair<*mut VariableProxy, i32>, allocator<pair<*mut VariableProxy, i32>>, VectorVariableProxy>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorLocationOperand = vector_destroy_vector<
    pair<LocationOperand, LocationOperand>,
    allocator<pair<LocationOperand, LocationOperand>>,
    VectorLocationOperand,
>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorGenericCallablePair = vector_destroy_vector<
    pair<*mut GenericCallable, string>,
    allocator<pair<*mut GenericCallable, string>>,
    VectorGenericCallable,
>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorSourcePositionPair = vector_destroy_vector<
    pair<SourcePosition, SourcePosition>,
    allocator<pair<SourcePosition, SourcePosition>>,
    VectorSourcePosition,
>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorTorqueMacro = vector_destroy_vector<
    pair<*mut TorqueMacro, SourceId>,
    allocator<pair<*mut TorqueMacro, SourceId>>,
    VectorTorqueMacro,
>;

#[cfg(feature = "testing")]
pub type VectorDestroyVectorWasmValuePair =
    vector_destroy_vector<pair<WasmValue, WasmValue>, allocator<pair<WasmValue, WasmValue>>, VectorWasmValuePair>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorString16Pair =
    vector_destroy_vector<PairString16, allocator<PairString16>, vector<PairString16, allocator<PairString16>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorFnPair_2 = vector_destroy_vector<
    pair<Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>, *const rt::c_void>,
    allocator<pair<Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>, *const rt::c_void>>,
    VectorFn,
>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type VectorDestroyVectorFnPair_3 = vector_destroy_vector<
    pair<Option<unsafe fn(*mut v8_isolate::Isolate, *mut EmbedderGraph, *mut rt::c_void)>, *mut rt::c_void>,
    AllocatorFnPair,
    VectorFn_2,
>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type VectorDestroyVectorFnPair_4 = vector_destroy_vector<
    pair<Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void>,
    allocator<pair<Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void>>,
    VectorFn_3,
>;

pub type VectorDestroyVectorI32SetAllocator = vector_destroy_vector<
    SetI32Allocator,
    allocator<SetI32Allocator>,
    vector<SetI32Allocator, allocator<SetI32Allocator>>,
>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorProgramPtr =
    vector_destroy_vector<ProgramPtr, allocator<ProgramPtr>, vector<ProgramPtr, allocator<ProgramPtr>>>;

#[cfg(feature = "testing")]
pub type VectorDestroyVectorExpectationBaseSharedPtr =
    vector_destroy_vector<shared_ptr<ExpectationBase>, allocator<shared_ptr<ExpectationBase>>, VectorExpectationBase>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorTestInfoSharedPtr = vector_destroy_vector<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<RandomNumberGeneratorTest, i32>>,
    allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<RandomNumberGeneratorTest, i32>>>,
    VectorTestInfo,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorTestInfoSharedPtr_2 = vector_destroy_vector<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<BytecodeVerifierForbiddenRuntimeFunctionTest, FunctionId>>,
    allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<BytecodeVerifierForbiddenRuntimeFunctionTest, FunctionId>>>,
    VectorTestInfo_2,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorTestInfoSharedPtr_3 = vector_destroy_vector<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<ExperimentalFlagImplicationTest, FlagAndName>>,
    allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<ExperimentalFlagImplicationTest, FlagAndName>>>,
    VectorTestInfo_3,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorTestInfoSharedPtr_4 = vector_destroy_vector<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<MicrotaskQueueTest, MicrotaskQueueTestConfig>>,
    allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<MicrotaskQueueTest, MicrotaskQueueTestConfig>>>,
    VectorTestInfo_4,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorTestInfoSharedPtr_5 = vector_destroy_vector<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<SlotConstraintTest, TupleParameterType>>,
    allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<SlotConstraintTest, TupleParameterType>>>,
    VectorTestInfo_5,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorTestInfoSharedPtr_6 = vector_destroy_vector<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<CommonSharedOperatorTest, SharedOperator>>,
    allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<CommonSharedOperatorTest, SharedOperator>>>,
    VectorTestInfo_6,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorTestInfoSharedPtr_7 = vector_destroy_vector<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<JSSharedOperatorTest, js_operator_unittest::SharedOperator>>,
    allocator<
        shared_ptr<ParameterizedTestSuiteInfoTestInfo<JSSharedOperatorTest, js_operator_unittest::SharedOperator>>,
    >,
    VectorTestInfo_7,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorTestInfoSharedPtr_8 = vector_destroy_vector<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<MachineLoadOperatorTest, TupleMachineRepresentationMachineType>>,
    allocator<
        shared_ptr<ParameterizedTestSuiteInfoTestInfo<MachineLoadOperatorTest, TupleMachineRepresentationMachineType>>,
    >,
    VectorTestInfo_8,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorTestInfoSharedPtr_9 = vector_destroy_vector<
    shared_ptr<
        ParameterizedTestSuiteInfoTestInfo<MachineStoreOperatorTest, TupleMachineRepresentationMachineRepresentation>,
    >,
    allocator<
        shared_ptr<
            ParameterizedTestSuiteInfoTestInfo<
                MachineStoreOperatorTest,
                TupleMachineRepresentationMachineRepresentation,
            >,
        >,
    >,
    VectorTestInfo_9,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorTestInfoSharedPtr_10 = vector_destroy_vector<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<SimplifiedElementAccessOperatorTest, ElementAccess>>,
    allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<SimplifiedElementAccessOperatorTest, ElementAccess>>>,
    VectorTestInfo_10,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorTestInfoSharedPtr_11 = vector_destroy_vector<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<SimplifiedPureOperatorTest, PureOperator>>,
    allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<SimplifiedPureOperatorTest, PureOperator>>>,
    VectorTestInfo_11,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorTestInfoSharedPtr_12 = vector_destroy_vector<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>>,
    allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>>>,
    VectorTestInfo_12,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorTestInfoSharedPtr_13 = vector_destroy_vector<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<LoopUnrollingAnalyzerPartialUnrollTest, BoundedPartialLoop>>,
    allocator<
        shared_ptr<ParameterizedTestSuiteInfoTestInfo<LoopUnrollingAnalyzerPartialUnrollTest, BoundedPartialLoop>>,
    >,
    VectorTestInfo_13,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorTestInfoSharedPtr_14 = vector_destroy_vector<
    shared_ptr<
        ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorTestWithParam<MachineType>, MachineType>,
    >,
    AllocatorTestInfo,
    VectorTestInfo_14,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorTestInfoSharedPtr_15 = vector_destroy_vector<
    shared_ptr<
        ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorChangeUint32ToUint64Test, BinaryOperation>,
    >,
    allocator<
        shared_ptr<
            ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorChangeUint32ToUint64Test, BinaryOperation>,
        >,
    >,
    VectorTestInfo_15,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorTestInfoSharedPtr_16 = vector_destroy_vector<
    shared_ptr<
        ParameterizedTestSuiteInfoTestInfo<
            TurboshaftInstructionSelectorChangeInt32ToInt64Test,
            LoadWithToInt64Extension,
        >,
    >,
    allocator<
        shared_ptr<
            ParameterizedTestSuiteInfoTestInfo<
                TurboshaftInstructionSelectorChangeInt32ToInt64Test,
                LoadWithToInt64Extension,
            >,
        >,
    >,
    VectorTestInfo_16,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorTestInfoSharedPtr_17 = vector_destroy_vector<
    shared_ptr<
        ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test, MachInst2>,
    >,
    allocator<
        shared_ptr<
            ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test, MachInst2>,
        >,
    >,
    VectorTestInfo_17,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorTestInfoSharedPtr_18 = vector_destroy_vector<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess>>,
    allocator<
        shared_ptr<ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess>>,
    >,
    VectorTestInfo_18,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorTestInfoSharedPtr_19 = vector_destroy_vector<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128>>,
    allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128>>>,
    VectorTestInfo_19,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorTestInfoSharedPtr_20 = vector_destroy_vector<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle>>,
    allocator<
        shared_ptr<ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle>>,
    >,
    VectorTestInfo_20,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorTestInfoSharedPtr_21 = vector_destroy_vector<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorBranchIfOverflowTest, OverflowBinopOp>>,
    allocator<
        shared_ptr<
            ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorBranchIfOverflowTest, OverflowBinopOp>,
        >,
    >,
    VectorTestInfo_21,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorTestInfoSharedPtr_22 = vector_destroy_vector<
    shared_ptr<
        ParameterizedTestSuiteInfoTestInfo<
            TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
            ShuffleWithZeroInput,
        >,
    >,
    allocator<
        shared_ptr<
            ParameterizedTestSuiteInfoTestInfo<
                TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
                ShuffleWithZeroInput,
            >,
        >,
    >,
    VectorTestInfo_22,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorTestInfoSharedPtr_23 = vector_destroy_vector<
    shared_ptr<
        ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorSIMDSwizzleConstantTest, SwizzleConstants>,
    >,
    allocator<
        shared_ptr<
            ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorSIMDSwizzleConstantTest, SwizzleConstants>,
        >,
    >,
    VectorTestInfo_23,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorTestInfoSharedPtr_24 = vector_destroy_vector<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<BytecodeGeneratorTest, path>>,
    allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<BytecodeGeneratorTest, path>>>,
    VectorTestInfo_24,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorTestInfoSharedPtr_25 = vector_destroy_vector<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<SourcePositionTest, TupleI32TestCaseData>>,
    allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<SourcePositionTest, TupleI32TestCaseData>>>,
    VectorTestInfo_25,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorTestInfoSharedPtr_26 = vector_destroy_vector<
    shared_ptr<ParameterizedTestSuiteInfoTestInfoFunctionBodyDecoderTestAtomicInvalid>,
    allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfoFunctionBodyDecoderTestAtomicInvalid>>,
    VectorTestInfo_26,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorTestInfoSharedPtr_27 = vector_destroy_vector<
    shared_ptr<
        ParameterizedTestSuiteInfoTestInfo<
            FunctionBodyDecoderTestAtomicInvalidPacked,
            TupleValueTypeSharedFlagSharedFlagTag,
        >,
    >,
    allocator<
        shared_ptr<
            ParameterizedTestSuiteInfoTestInfo<
                FunctionBodyDecoderTestAtomicInvalidPacked,
                TupleValueTypeSharedFlagSharedFlagTag,
            >,
        >,
    >,
    VectorTestInfo_27,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorTestInfoSharedPtr_28 = vector_destroy_vector<
    shared_ptr<ParameterizedTestSuiteInfoTestInfoFunctionBodyDecoderTestAtomicRMWInvalid>,
    allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfoFunctionBodyDecoderTestAtomicRMWInvalid>>,
    VectorTestInfo_28,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorTestInfoSharedPtr_29 = vector_destroy_vector<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>>,
    allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>>>,
    VectorTestInfo_29,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorTestInfoSharedPtr_30 = vector_destroy_vector<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<FunctionBodyDecoderTestTable64, AddressType>>,
    allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<FunctionBodyDecoderTestTable64, AddressType>>>,
    VectorTestInfo_30,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorTestInfoSharedPtr_31 = vector_destroy_vector<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<ParameterizedMemoryProtectionTestWithSignalHandling, TupleBoolBool>>,
    allocator<
        shared_ptr<
            ParameterizedTestSuiteInfoTestInfo<ParameterizedMemoryProtectionTestWithSignalHandling, TupleBoolBool>,
        >,
    >,
    VectorTestInfo_31,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorTestInfoSharedPtr_32 = vector_destroy_vector<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<TrapHandlerTest, TrapHandlerStyle>>,
    allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<TrapHandlerTest, TrapHandlerStyle>>>,
    VectorTestInfo_32,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorTestInfoSharedPtr_33 = vector_destroy_vector<
    shared_ptr<ParameterizedTestSuiteInfoTestInfo<WasmUseCounterTest, CompileType>>,
    allocator<shared_ptr<ParameterizedTestSuiteInfoTestInfo<WasmUseCounterTest, CompileType>>>,
    VectorTestInfo_33,
>;

#[cfg(feature = "shell")]
pub type VectorDestroyVectorAsyncHooksWrap =
    vector_destroy_vector<shared_ptr<AsyncHooksWrap>, allocator<shared_ptr<AsyncHooksWrap>>, VectorAsyncHooksWrap>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorBackingStore =
    vector_destroy_vector<shared_ptr<BackingStore>, allocator<shared_ptr<BackingStore>>, VectorBackingStore>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorValueGlobal = vector_destroy_vector<
    shared_ptr<Global<v8_value::Value>>,
    allocator<shared_ptr<Global<v8_value::Value>>>,
    VectorValueGlobal,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorBackingStore_2 = vector_destroy_vector<
    shared_ptr<backing_store::BackingStore>,
    allocator<shared_ptr<backing_store::BackingStore>>,
    VectorBackingStore_2,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorNativeModuleSharedPtr =
    vector_destroy_vector<shared_ptr<NativeModule>, allocator<shared_ptr<NativeModule>>, VectorNativeModuleSharedPtr>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorSectionBuffer =
    vector_destroy_vector<shared_ptr<SectionBuffer>, allocator<shared_ptr<SectionBuffer>>, VectorSectionBuffer>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorAsyncStackTrace =
    vector_destroy_vector<shared_ptr<AsyncStackTrace>, allocator<shared_ptr<AsyncStackTrace>>, VectorAsyncStackTrace>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorStackFrame =
    vector_destroy_vector<shared_ptr<StackFrame>, allocator<shared_ptr<StackFrame>>, VectorStackFrame>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorV8DebuggerScriptSharedPtr = vector_destroy_vector<
    shared_ptr<V8DebuggerScript>,
    allocator<shared_ptr<V8DebuggerScript>>,
    VectorV8DebuggerScriptSharedPtr,
>;

pub type VectorDestroyVectorI8Span =
    vector_destroy_vector<span<i8, *const i8>, allocator<span<i8, *const i8>>, VectorI8Span>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorSsubMatch =
    vector_destroy_vector<ssub_match, allocator<ssub_match>, vector<ssub_match, allocator<ssub_match>>>;

pub type VectorDestroyVectorString =
    vector_destroy_vector<string, allocator<string>, vector<string, allocator<string>>>;

pub type VectorDestroyVectorStringViewAllocator =
    vector_destroy_vector<string_view, allocator<string_view>, vector<string_view, allocator<string_view>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorThread =
    vector_destroy_vector<thread, allocator<thread>, vector<thread, allocator<thread>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorBoolTuple =
    vector_destroy_vector<TupleBool, allocator<TupleBool>, vector<TupleBool, allocator<TupleBool>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorI8TupleTuple =
    vector_destroy_vector<TupleI8, allocator<TupleI8>, vector<TupleI8, allocator<TupleI8>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorStrTupleI32 =
    vector_destroy_vector<TupleStr, allocator<TupleStr>, vector<TupleStr, allocator<TupleStr>>>;

pub type VectorDestroyVectorStrTupleUsize =
    vector_destroy_vector<tuple<*const i8, usize, usize>, allocator<tuple<*const i8, usize, usize>>, VectorStrTuple>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorF64Tuple =
    vector_destroy_vector<TupleF64, allocator<TupleF64>, vector<TupleF64, allocator<TupleF64>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorCopyableAnyTupleAllocatorCopyableAny = vector_destroy_vector<
    tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
    AllocatorCopyableAnyTuple,
    VectorCopyableAnyTuple,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorCopyableAnyTupleAllocatorCopyableAnyTuple = vector_destroy_vector<
    tuple<CopyableAny, CopyableAny, CopyableAny>,
    allocator<tuple<CopyableAny, CopyableAny, CopyableAny>>,
    VectorCopyableAnyTupleTuple,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorCopyableAnyTupleAllocatorCopyableAnyTuple_2 = vector_destroy_vector<
    TupleCopyableAnyCopyableAny,
    allocator<TupleCopyableAnyCopyableAny>,
    vector<TupleCopyableAnyCopyableAny, allocator<TupleCopyableAnyCopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorCopyableAnyTupleAllocator = vector_destroy_vector<
    TupleCopyableAny,
    allocator<TupleCopyableAny>,
    vector<TupleCopyableAny, allocator<TupleCopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeTupleCopyableAny =
    vector_destroy_vector<
        tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
        allocator<tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>>,
        VectorElementOfImplCorpusTypeTupleCopyableAny,
    >;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeCopyableAny =
    vector_destroy_vector<
        TupleElementOfImplCorpusTypeCopyableAny,
        allocator<TupleElementOfImplCorpusTypeCopyableAny>,
        vector<TupleElementOfImplCorpusTypeCopyableAny, allocator<TupleElementOfImplCorpusTypeCopyableAny>>,
    >;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorElementOfImplCorpusTypeAllocatorTupleCopyableAny = vector_destroy_vector<
    tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>,
    AllocatorElementOfImplCorpusTypeTupleCopyableAny,
    VectorElementOfImplCorpusTypeTupleCopyableAny_2,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeElementOfImplCorpusType =
    vector_destroy_vector<
        TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
        allocator<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>,
        vector<
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
            allocator<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>,
        >,
    >;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorElementOfImplCorpusTypeAllocatorTupleCopyableAnyTuple = vector_destroy_vector<
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
    allocator<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>,
    vector<
        TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
        allocator<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>,
    >,
>;

pub type VectorDestroyVectorElementOfImplCorpusTypeAllocatorTupleU8ElementOfImplCorpusType = vector_destroy_vector<
    tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
    AllocatorElementOfImplCorpusTypeTupleElementOfImplCorpusType,
    VectorElementOfImplCorpusTypeTupleElementOfImplCorpusType,
>;

pub type VectorDestroyVectorElementOfImplCorpusTypeAllocatorTupleU8U8 = vector_destroy_vector<
    tuple_13<ElementOfImplCorpusType, u8, bool>,
    allocator<tuple_13<ElementOfImplCorpusType, u8, bool>>,
    VectorElementOfImplCorpusTypeTupleU8,
>;

pub type VectorDestroyVectorElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeTupleElementOfImplCorpusType =
    vector_destroy_vector<
        tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
        allocator<tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>,
        VectorElementOfImplCorpusTypeTupleElementOfImplCorpusType_2,
    >;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorElementOfImplCorpusTypeAllocatorTupleBool = vector_destroy_vector<
    TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
    allocator<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
    vector<
        TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
        allocator<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
    >,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeU8 = vector_destroy_vector<
    TupleElementOfImplCorpusTypeU8,
    allocator<TupleElementOfImplCorpusTypeU8>,
    vector<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>,
>;

pub type VectorDestroyVectorElementOfImplCorpusTypeAllocatorTuple =
    vector_destroy_vector<tuple_1_4, allocator<tuple_1_4>, vector<tuple_1_4, allocator<tuple_1_4>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorASTNodeTuple = vector_destroy_vector<
    tuple<ASTNode, CopyableAny, CopyableAny>,
    allocator<tuple<ASTNode, CopyableAny, CopyableAny>>,
    VectorASTNode,
>;

pub type VectorDestroyVectorI32TupleI32 =
    vector_destroy_vector<tuple<i32, i32, tuple_1_3>, allocator<tuple<i32, i32, tuple_1_3>>, VectorI32TupleTuple>;

pub type VectorDestroyVectorI32TupleI32Tuple = vector_destroy_vector<
    TupleI32I32U8Allocator,
    allocator<TupleI32I32U8Allocator>,
    vector<TupleI32I32U8Allocator, allocator<TupleI32I32U8Allocator>>,
>;

pub type VectorDestroyVectorI32TupleU8 =
    vector_destroy_vector<TupleI32I32U8, allocator<TupleI32I32U8>, vector<TupleI32I32U8, allocator<TupleI32I32U8>>>;

pub type VectorDestroyVectorI32Tuple =
    vector_destroy_vector<tuple_1_3, allocator<tuple_1_3>, vector<tuple_1_3, allocator<tuple_1_3>>>;

pub type VectorDestroyVectorI32ArrayTuple =
    vector_destroy_vector<TupleArray<array<i32, 4>>, allocator<TupleArray<array<i32, 4>>>, VectorI32TupleArray>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorSimd128Tuple = vector_destroy_vector<
    TupleSimd128ArraySimd128,
    allocator<TupleSimd128ArraySimd128>,
    vector<TupleSimd128ArraySimd128, allocator<TupleSimd128ArraySimd128>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorCopyableAnyListTuple = vector_destroy_vector<
    TupleList<list<CopyableAny, allocator<CopyableAny>>>,
    AllocatorCopyableAnyList,
    VectorCopyableAnyListTuple,
>;

pub type VectorDestroyVectorI32ListTuple =
    vector_destroy_vector<TupleListList<list<i32, allocator<i32>>>, AllocatorI32Tuple, VectorI32TupleList>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorU8TupleList = vector_destroy_vector<
    TupleU8ListTupleU8,
    allocator<TupleU8ListTupleU8>,
    vector<TupleU8ListTupleU8, allocator<TupleU8ListTupleU8>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorStringTupleList = vector_destroy_vector<
    TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
    AllocatorStringTuple,
    VectorStringTupleTuple,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorElementOfImplCorpusTypeVariantList_2 = vector_destroy_vector<
    TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>,
    AllocatorElementOfImplCorpusTypeTupleVariant,
    VectorElementOfImplCorpusTypeVariantList_2,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorList =
    vector_destroy_vector<TupleVariant, allocator<TupleVariant>, vector<TupleVariant, allocator<TupleVariant>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorVariantVariant = vector_destroy_vector<
    TupleList<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>,
    AllocatorTuple,
    VectorTupleVariant,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorU8TupleAllocator =
    vector_destroy_vector<TupleU8ListU8, allocator<TupleU8ListU8>, vector<TupleU8ListU8, allocator<TupleU8ListU8>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorTupleTupleList = vector_destroy_vector<
    TupleList<list<VariantVariant, allocator<VariantVariant>>>,
    AllocatorVariant,
    VectorVariantList,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorI32SetTuple =
    vector_destroy_vector<TupleI32Set, allocator<TupleI32Set>, vector<TupleI32Set, allocator<TupleI32Set>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorStringTupleAllocatorI8 = vector_destroy_vector<
    TupleStringBasicStringCopyableAny,
    allocator<TupleStringBasicStringCopyableAny>,
    vector<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorStringTupleAllocatorString = vector_destroy_vector<
    TupleStringBasicStringString,
    allocator<TupleStringBasicStringString>,
    vector<TupleStringBasicStringString, allocator<TupleStringBasicStringString>>,
>;

pub type VectorDestroyVectorStringTupleAllocatorU8 = vector_destroy_vector<
    TupleStringBasicStringFlagsU8,
    allocator<TupleStringBasicStringFlagsU8>,
    vector<TupleStringBasicStringFlagsU8, allocator<TupleStringBasicStringFlagsU8>>,
>;

pub type VectorDestroyVectorStringTupleAllocatorU16 = vector_destroy_vector<
    TupleStringBasicStringFlagsU16,
    allocator<TupleStringBasicStringFlagsU16>,
    vector<TupleStringBasicStringFlagsU16, allocator<TupleStringBasicStringFlagsU16>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorStringTupleAllocatorI8Allocator = vector_destroy_vector<
    TupleStringBasicStringI8,
    allocator<TupleStringBasicStringI8>,
    vector<TupleStringBasicStringI8, allocator<TupleStringBasicStringI8>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorCopyableAnyTupleTuple = vector_destroy_vector<
    TupleCopyableAnyTupleCopyableAny,
    allocator<TupleCopyableAnyTupleCopyableAny>,
    vector<TupleCopyableAnyTupleCopyableAny, allocator<TupleCopyableAnyTupleCopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorCopyableAnyTupleTupleTuple = vector_destroy_vector<
    TupleTuple<TupleCopyableAny>,
    allocator<TupleTuple<TupleCopyableAny>>,
    VectorCopyableAnyTupleTuple_2,
>;

pub type VectorDestroyVectorElementOfImplCorpusTypeTupleTuple =
    vector_destroy_vector<TupleTuple<tuple_1_4>, allocator<TupleTuple<tuple_1_4>>, VectorElementOfImplCorpusTypeTuple>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorTupleTupleList_2 =
    vector_destroy_vector<TupleU8Tuple, allocator<TupleU8Tuple>, vector<TupleU8Tuple, allocator<TupleU8Tuple>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorTupleTupleVariant = vector_destroy_vector<
    TupleElementOfImplCorpusTypeTuple,
    allocator<TupleElementOfImplCorpusTypeTuple>,
    vector<TupleElementOfImplCorpusTypeTuple, allocator<TupleElementOfImplCorpusTypeTuple>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorI8TupleVariant =
    vector_destroy_vector<TupleI8Variant, allocator<TupleI8Variant>, vector<TupleI8Variant, allocator<TupleI8Variant>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorElementOfImplCorpusTypeTupleVariant = vector_destroy_vector<
    crate::lib::tuple::TupleElementOfImplCorpusTypeVariant,
    allocator<crate::lib::tuple::TupleElementOfImplCorpusTypeVariant>,
    vector<
        crate::lib::tuple::TupleElementOfImplCorpusTypeVariant,
        allocator<crate::lib::tuple::TupleElementOfImplCorpusTypeVariant>,
    >,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorElementOfImplCorpusTypeVariantAllocator = vector_destroy_vector<
    TupleElementOfImplCorpusTypeVariant,
    allocator<TupleElementOfImplCorpusTypeVariant>,
    vector<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorVariantListTuple = vector_destroy_vector<
    TupleElementOfImplCorpusTypeVariantList,
    allocator<TupleElementOfImplCorpusTypeVariantList>,
    vector<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorElementOfImplCorpusTypeVariantVariant = vector_destroy_vector<
    TupleElementOfImplCorpusTypeVariantVariant,
    allocator<TupleElementOfImplCorpusTypeVariantVariant>,
    vector<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorFlagTupleVariant = vector_destroy_vector<
    TupleFlagVariant,
    allocator<TupleFlagVariant>,
    vector<TupleFlagVariant, allocator<TupleFlagVariant>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorI32VectorTuple = vector_destroy_vector<
    TupleI32VectorI32,
    allocator<TupleI32VectorI32>,
    vector<TupleI32VectorI32, allocator<TupleI32VectorI32>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorModuleTuple =
    vector_destroy_vector<TupleModule, allocator<TupleModule>, vector<TupleModule, allocator<TupleModule>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorU8Tuple = vector_destroy_vector<
    TupleU8ElementOfImplCorpusType,
    allocator<TupleU8ElementOfImplCorpusType>,
    vector<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>,
>;

pub type VectorDestroyVectorU32Tuple =
    vector_destroy_vector<tuple<u32, u32, u32>, allocator<tuple<u32, u32, u32>>, VectorU32Tuple>;

pub type VectorDestroyVectorU32TupleTuple =
    vector_destroy_vector<tuple_1_5, allocator<tuple_1_5>, vector<tuple_1_5, allocator<tuple_1_5>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorModuleGraphSpecTuple = vector_destroy_vector<
    TupleModuleGraphSpec,
    allocator<TupleModuleGraphSpec>,
    vector<TupleModuleGraphSpec, allocator<TupleModuleGraphSpec>>,
>;

#[cfg(feature = "shell")]
pub type VectorDestroyVectorPromise =
    vector_destroy_vector<TuplePromise, allocator<TuplePromise>, vector<TuplePromise, allocator<TuplePromise>>>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type VectorDestroyVectorFlagTuplePtr =
    vector_destroy_vector<tuple_2<*mut Flag, *mut Flag>, allocator<tuple_2<*mut Flag, *mut Flag>>, VectorFlagPtr>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorHeapObjectTuple = vector_destroy_vector<
    tuple<TaggedHeapObject, SlotType, usize>,
    allocator<tuple<TaggedHeapObject, SlotType, usize>>,
    VectorHeapObjectTagged,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorWasmOpcodeSimd128 = vector_destroy_vector<
    TupleWasmOpcodeBoolSimd128,
    allocator<TupleWasmOpcodeBoolSimd128>,
    vector<TupleWasmOpcodeBoolSimd128, allocator<TupleWasmOpcodeBoolSimd128>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorWasmOpcodeFloat32 = vector_destroy_vector<
    tuple<WasmOpcode, Float32, Float32>,
    allocator<tuple<WasmOpcode, Float32, Float32>>,
    VectorWasmOpcode,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorWasmOpcode = vector_destroy_vector<
    TupleWasmOpcode,
    allocator<TupleWasmOpcode>,
    vector<TupleWasmOpcode, allocator<TupleWasmOpcode>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorWasmOpcodeFuzzBinopOp = vector_destroy_vector<
    TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
    allocator<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
    vector<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, allocator<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorWasmOpcodeU8 = vector_destroy_vector<
    TupleWasmOpcodeSimd128Simd128,
    allocator<TupleWasmOpcodeSimd128Simd128>,
    vector<TupleWasmOpcodeSimd128Simd128, allocator<TupleWasmOpcodeSimd128Simd128>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorWasmOpcodeI32 = vector_destroy_vector<
    TupleWasmOpcodeWasmOpcodeSimd128,
    allocator<TupleWasmOpcodeWasmOpcodeSimd128>,
    vector<TupleWasmOpcodeWasmOpcodeSimd128, allocator<TupleWasmOpcodeWasmOpcodeSimd128>>,
>;

#[cfg(feature = "cctest")]
pub type VectorDestroyVectorMockTraceObject = vector_destroy_vector<
    unique_ptr<MockTraceObject, default_delete<MockTraceObject>>,
    allocator<unique_ptr<MockTraceObject, default_delete<MockTraceObject>>>,
    VectorMockTraceObject,
>;

#[cfg(feature = "cctest")]
pub type VectorDestroyVectorApiTestFuzzer = vector_destroy_vector<
    unique_ptr<ApiTestFuzzer, default_delete<ApiTestFuzzer>>,
    allocator<unique_ptr<ApiTestFuzzer, default_delete<ApiTestFuzzer>>>,
    VectorApiTestFuzzer,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorMutexTestThread = vector_destroy_vector<
    unique_ptr<MutexTestThread, default_delete<MutexTestThread>>,
    allocator<unique_ptr<MutexTestThread, default_delete<MutexTestThread>>>,
    VectorMutexTestThread,
>;

#[cfg(feature = "benchmarks")]
pub type VectorDestroyVectorBenchmark = vector_destroy_vector<
    unique_ptr<Benchmark, default_delete<Benchmark>>,
    allocator<unique_ptr<Benchmark, default_delete<Benchmark>>>,
    VectorBenchmark,
>;

pub type VectorDestroyVectorI8UniquePtr = vector_destroy_vector<
    UniquePtrArray_2<[i8; 0], *mut i8>,
    allocator<UniquePtrArray_2<[i8; 0], *mut i8>>,
    VectorI8UniquePtr,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorCustomSpaceBase = vector_destroy_vector<
    unique_ptr<CustomSpaceBase, default_delete<CustomSpaceBase>>,
    allocator<unique_ptr<CustomSpaceBase, default_delete<CustomSpaceBase>>>,
    VectorCustomSpaceBase,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorBaseSpace = vector_destroy_vector<
    unique_ptr<BaseSpace, default_delete<BaseSpace>>,
    allocator<unique_ptr<BaseSpace, default_delete<BaseSpace>>>,
    VectorBaseSpace,
>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorGeneratorUniquePtr = vector_destroy_vector<
    unique_ptr<Generator, default_delete<Generator>>,
    allocator<unique_ptr<Generator, default_delete<Generator>>>,
    VectorGenerator,
>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorMutatorUniquePtr = vector_destroy_vector<
    unique_ptr<Mutator, default_delete<Mutator>>,
    allocator<unique_ptr<Mutator, default_delete<Mutator>>>,
    VectorMutator,
>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorReducerUniquePtr = vector_destroy_vector<
    unique_ptr<Reducer, default_delete<Reducer>>,
    allocator<unique_ptr<Reducer, default_delete<Reducer>>>,
    VectorReducer,
>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorWorker = vector_destroy_vector<
    unique_ptr<Worker, default_delete<Worker>>,
    allocator<unique_ptr<Worker, default_delete<Worker>>>,
    VectorWorker,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorPersistentNode = vector_destroy_vector<
    UniquePtrPersistentNode,
    allocator<UniquePtrPersistentNode>,
    vector<UniquePtrPersistentNode, allocator<UniquePtrPersistentNode>>,
>;

pub type VectorDestroyVectorU8UniquePtr = vector_destroy_vector<
    UniquePtrArray_2<[u8; 0], *mut u8>,
    allocator<UniquePtrArray_2<[u8; 0], *mut u8>>,
    VectorU8UniquePtr,
>;

pub type VectorDestroyVectorU32UniquePtr = vector_destroy_vector<
    unique_ptr<u32, default_delete<u32>>,
    allocator<unique_ptr<u32, default_delete<u32>>>,
    VectorU32UniquePtr,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorDeserializeThread = vector_destroy_vector<
    unique_ptr<DeserializeThread, default_delete<DeserializeThread>>,
    allocator<unique_ptr<DeserializeThread, default_delete<DeserializeThread>>>,
    VectorDeserializeThread,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorEmbedderGraphNode = vector_destroy_vector<
    unique_ptr<EmbedderGraphNode, default_delete<EmbedderGraphNode>>,
    allocator<unique_ptr<EmbedderGraphNode, default_delete<EmbedderGraphNode>>>,
    VectorEmbedderGraphNode,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorMergeThread = vector_destroy_vector<
    unique_ptr<MergeThread, default_delete<MergeThread>>,
    allocator<unique_ptr<MergeThread, default_delete<MergeThread>>>,
    VectorMergeThread,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorCachedData = vector_destroy_vector<
    unique_ptr<CachedData, default_delete<CachedData>>,
    allocator<unique_ptr<CachedData, default_delete<CachedData>>>,
    VectorCachedData,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorConsumeCodeCacheTask = vector_destroy_vector<
    unique_ptr<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>,
    allocator<unique_ptr<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>>,
    VectorConsumeCodeCacheTask,
>;

#[cfg(feature = "shell")]
pub type VectorDestroyVectorSerializationData = vector_destroy_vector<
    unique_ptr<SerializationData, default_delete<SerializationData>>,
    allocator<unique_ptr<SerializationData, default_delete<SerializationData>>>,
    VectorSerializationData,
>;

pub type VectorDestroyVectorTask = vector_destroy_vector<
    unique_ptr<Task, default_delete<Task>>,
    allocator<unique_ptr<Task, default_delete<Task>>>,
    VectorTask,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorConcurrentAllocationThread = vector_destroy_vector<
    unique_ptr<ConcurrentAllocationThread, default_delete<ConcurrentAllocationThread>>,
    allocator<unique_ptr<ConcurrentAllocationThread, default_delete<ConcurrentAllocationThread>>>,
    VectorConcurrentAllocationThread,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorIdentityMapOnClientThread = vector_destroy_vector<
    unique_ptr<IdentityMapOnClientThread, default_delete<IdentityMapOnClientThread>>,
    allocator<unique_ptr<IdentityMapOnClientThread, default_delete<IdentityMapOnClientThread>>>,
    VectorIdentityMapOnClientThread,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorInfiniteLooperThread = vector_destroy_vector<
    unique_ptr<InfiniteLooperThread, default_delete<InfiniteLooperThread>>,
    allocator<unique_ptr<InfiniteLooperThread, default_delete<InfiniteLooperThread>>>,
    VectorInfiniteLooperThread,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorLargeObjectConcurrentAllocationThread = vector_destroy_vector<
    unique_ptr<LargeObjectConcurrentAllocationThread, default_delete<LargeObjectConcurrentAllocationThread>>,
    allocator<unique_ptr<LargeObjectConcurrentAllocationThread, default_delete<LargeObjectConcurrentAllocationThread>>>,
    VectorLargeObjectConcurrentAllocationThread,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorParallelItemUniquePtr = vector_destroy_vector<
    unique_ptr<ParallelItem, default_delete<ParallelItem>>,
    allocator<unique_ptr<ParallelItem, default_delete<ParallelItem>>>,
    VectorParallelItem,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorSharedFixedArrayAllocationThread = vector_destroy_vector<
    unique_ptr<SharedFixedArrayAllocationThread, default_delete<SharedFixedArrayAllocationThread>>,
    allocator<unique_ptr<SharedFixedArrayAllocationThread, default_delete<SharedFixedArrayAllocationThread>>>,
    VectorSharedFixedArrayAllocationThread,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorSharedLargeOldSpaceAllocationThread = vector_destroy_vector<
    unique_ptr<SharedLargeOldSpaceAllocationThread, default_delete<SharedLargeOldSpaceAllocationThread>>,
    allocator<unique_ptr<SharedLargeOldSpaceAllocationThread, default_delete<SharedLargeOldSpaceAllocationThread>>>,
    VectorSharedLargeOldSpaceAllocationThread,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorSharedMapSpaceAllocationThread = vector_destroy_vector<
    unique_ptr<SharedMapSpaceAllocationThread, default_delete<SharedMapSpaceAllocationThread>>,
    allocator<unique_ptr<SharedMapSpaceAllocationThread, default_delete<SharedMapSpaceAllocationThread>>>,
    VectorSharedMapSpaceAllocationThread,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorSharedOldSpaceAllocationThread = vector_destroy_vector<
    unique_ptr<SharedOldSpaceAllocationThread, default_delete<SharedOldSpaceAllocationThread>>,
    allocator<unique_ptr<SharedOldSpaceAllocationThread, default_delete<SharedOldSpaceAllocationThread>>>,
    VectorSharedOldSpaceAllocationThread,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorSharedTrustedLargeObjectSpaceAllocationThread = vector_destroy_vector<
    unique_ptr<
        SharedTrustedLargeObjectSpaceAllocationThread,
        default_delete<SharedTrustedLargeObjectSpaceAllocationThread>,
    >,
    allocator<
        unique_ptr<
            SharedTrustedLargeObjectSpaceAllocationThread,
            default_delete<SharedTrustedLargeObjectSpaceAllocationThread>,
        >,
    >,
    VectorSharedTrustedLargeObjectSpaceAllocationThread,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorSharedTrustedSpaceAllocationThread = vector_destroy_vector<
    unique_ptr<SharedTrustedSpaceAllocationThread, default_delete<SharedTrustedSpaceAllocationThread>>,
    allocator<unique_ptr<SharedTrustedSpaceAllocationThread, default_delete<SharedTrustedSpaceAllocationThread>>>,
    VectorSharedTrustedSpaceAllocationThread,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorTrustedToSharedTrustedPointerOnClient = vector_destroy_vector<
    unique_ptr<TrustedToSharedTrustedPointerOnClient, default_delete<TrustedToSharedTrustedPointerOnClient>>,
    allocator<unique_ptr<TrustedToSharedTrustedPointerOnClient, default_delete<TrustedToSharedTrustedPointerOnClient>>>,
    VectorTrustedToSharedTrustedPointerOnClient,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorTaskState = vector_destroy_vector<
    unique_ptr<TaskState, default_delete<TaskState>>,
    allocator<unique_ptr<TaskState, default_delete<TaskState>>>,
    VectorTaskState,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorCpuProfile = vector_destroy_vector<
    unique_ptr<CpuProfile, default_delete<CpuProfile>>,
    allocator<unique_ptr<CpuProfile, default_delete<CpuProfile>>>,
    VectorCpuProfile,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorEvacuator = vector_destroy_vector<
    unique_ptr<Evacuator, default_delete<Evacuator>>,
    allocator<unique_ptr<Evacuator, default_delete<Evacuator>>>,
    VectorEvacuator,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorHeapSnapshot = vector_destroy_vector<
    unique_ptr<HeapSnapshot, default_delete<HeapSnapshot>>,
    allocator<unique_ptr<HeapSnapshot, default_delete<HeapSnapshot>>>,
    VectorHeapSnapshot,
>;

#[cfg(feature = "testing")]
pub type VectorDestroyVectorSetupGlobalTask = vector_destroy_vector<
    unique_ptr<SetupGlobalTask, default_delete<SetupGlobalTask>>,
    allocator<unique_ptr<SetupGlobalTask, default_delete<SetupGlobalTask>>>,
    VectorSetupGlobalTask,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorScavenger = vector_destroy_vector<
    unique_ptr<Scavenger, default_delete<Scavenger>>,
    allocator<unique_ptr<Scavenger, default_delete<Scavenger>>>,
    VectorScavenger,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorBlockVector = vector_destroy_vector<
    unique_ptr<BlockVector, default_delete<BlockVector>>,
    allocator<unique_ptr<BlockVector, default_delete<BlockVector>>>,
    VectorBlockVector,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorTestingAssemblerBuffer = vector_destroy_vector<
    unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>,
    allocator<unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>>,
    VectorTestingAssemblerBuffer,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorTurbofanCompilationJob = vector_destroy_vector<
    unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>,
    allocator<unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>>,
    VectorTurbofanCompilationJob,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorUpdatingItem = vector_destroy_vector<
    unique_ptr<UpdatingItem, default_delete<UpdatingItem>>,
    allocator<unique_ptr<UpdatingItem, default_delete<UpdatingItem>>>,
    VectorUpdatingItem,
>;

#[cfg(feature = "builtins")]
pub type VectorDestroyVectorCodeAssemblerLabelUniquePtr = vector_destroy_vector<
    unique_ptr<CodeAssemblerLabel, default_delete<CodeAssemblerLabel>>,
    allocator<unique_ptr<CodeAssemblerLabel, default_delete<CodeAssemblerLabel>>>,
    VectorCodeAssemblerLabel,
>;

#[cfg(feature = "debug_helper")]
pub type VectorDestroyVectorObjectPropertyUniquePtr = vector_destroy_vector<
    unique_ptr<ObjectProperty, default_delete<ObjectProperty>>,
    allocator<unique_ptr<ObjectProperty, default_delete<ObjectProperty>>>,
    VectorObjectProperty,
>;

#[cfg(feature = "debug_helper")]
pub type VectorDestroyVectorStructPropertyUniquePtr = vector_destroy_vector<
    unique_ptr<StructProperty, default_delete<StructProperty>>,
    allocator<unique_ptr<StructProperty, default_delete<StructProperty>>>,
    VectorStructProperty,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorIsolateAllocatingThread = vector_destroy_vector<
    unique_ptr<IsolateAllocatingThread, default_delete<IsolateAllocatingThread>>,
    allocator<unique_ptr<IsolateAllocatingThread, default_delete<IsolateAllocatingThread>>>,
    VectorIsolateAllocatingThread,
>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorInstanceTypeTree = vector_destroy_vector<
    unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>,
    allocator<unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
    VectorInstanceTypeTree,
>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorAggregateTypeUniquePtr = vector_destroy_vector<
    unique_ptr<AggregateType, default_delete<AggregateType>>,
    allocator<unique_ptr<AggregateType, default_delete<AggregateType>>>,
    VectorAggregateType,
>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorAstNode = vector_destroy_vector<
    unique_ptr<AstNode, default_delete<AstNode>>,
    allocator<unique_ptr<AstNode, default_delete<AstNode>>>,
    VectorAstNode,
>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorLocalLabelUniquePtr = vector_destroy_vector<
    UniquePtrLocalLabel,
    allocator<UniquePtrLocalLabel>,
    vector<UniquePtrLocalLabel, allocator<UniquePtrLocalLabel>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorLocalValue = vector_destroy_vector<
    UniquePtrLocalValue,
    allocator<UniquePtrLocalValue>,
    vector<UniquePtrLocalValue, allocator<UniquePtrLocalValue>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorBitFieldStructType = vector_destroy_vector<
    unique_ptr<BitFieldStructType, default_delete<BitFieldStructType>>,
    allocator<unique_ptr<BitFieldStructType, default_delete<BitFieldStructType>>>,
    VectorBitFieldStructType,
>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorDeclarableUniquePtr = vector_destroy_vector<
    unique_ptr<Declarable, default_delete<Declarable>>,
    allocator<unique_ptr<Declarable, default_delete<Declarable>>>,
    VectorDeclarable,
>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorNamespaceUniquePtr = vector_destroy_vector<
    unique_ptr<Namespace, default_delete<Namespace>>,
    allocator<unique_ptr<Namespace, default_delete<Namespace>>>,
    VectorNamespace,
>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorRuleUniquePtr = vector_destroy_vector<
    unique_ptr<Rule, default_delete<Rule>>,
    allocator<unique_ptr<Rule, default_delete<Rule>>>,
    VectorRule,
>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorSymbolUniquePtr = vector_destroy_vector<
    unique_ptr<Symbol, default_delete<Symbol>>,
    allocator<unique_ptr<Symbol, default_delete<Symbol>>>,
    VectorSymbol,
>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorTypeUniquePtr = vector_destroy_vector<
    unique_ptr<Type, default_delete<Type>>,
    allocator<unique_ptr<Type, default_delete<Type>>>,
    VectorTypeUniquePtr,
>;

#[cfg(feature = "builtins")]
pub type VectorDestroyVectorBlockUniquePtr = vector_destroy_vector<
    unique_ptr<Block, default_delete<Block>>,
    allocator<unique_ptr<Block, default_delete<Block>>>,
    VectorBlock,
>;

#[cfg(feature = "builtins")]
pub type VectorDestroyVectorHandler = vector_destroy_vector<
    unique_ptr<Handler, default_delete<Handler>>,
    allocator<unique_ptr<Handler, default_delete<Handler>>>,
    VectorHandler,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorQueueImpl = vector_destroy_vector<
    unique_ptr<QueueImpl, default_delete<QueueImpl>>,
    allocator<unique_ptr<QueueImpl, default_delete<QueueImpl>>>,
    VectorQueueImpl,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorAsyncCompileJob = vector_destroy_vector<
    unique_ptr<AsyncCompileJob, default_delete<AsyncCompileJob>>,
    allocator<unique_ptr<AsyncCompileJob, default_delete<AsyncCompileJob>>>,
    VectorAsyncCompileJob,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorCompilationEventCallback = vector_destroy_vector<
    unique_ptr<CompilationEventCallback, default_delete<CompilationEventCallback>>,
    allocator<unique_ptr<CompilationEventCallback, default_delete<CompilationEventCallback>>>,
    VectorCompilationEventCallback,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorStackMemory = vector_destroy_vector<
    unique_ptr<StackMemory, default_delete<StackMemory>>,
    allocator<unique_ptr<StackMemory, default_delete<StackMemory>>>,
    VectorStackMemory,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorWasmCodeUniquePtr = vector_destroy_vector<
    unique_ptr<WasmCode, default_delete<WasmCode>>,
    allocator<unique_ptr<WasmCode, default_delete<WasmCode>>>,
    VectorWasmCode,
>;

#[cfg(feature = "tests")]
pub type VectorDestroyVectorWasmFunctionCompiler = vector_destroy_vector<
    unique_ptr<WasmFunctionCompiler, default_delete<WasmFunctionCompiler>>,
    allocator<unique_ptr<WasmFunctionCompiler, default_delete<WasmFunctionCompiler>>>,
    VectorWasmFunctionCompiler,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorWorkerThreadUniquePtr = vector_destroy_vector<
    unique_ptr<DefaultWorkerThreadsTaskRunnerWorkerThread, default_delete<DefaultWorkerThreadsTaskRunnerWorkerThread>>,
    allocator<
        unique_ptr<
            DefaultWorkerThreadsTaskRunnerWorkerThread,
            default_delete<DefaultWorkerThreadsTaskRunnerWorkerThread>,
        >,
    >,
    VectorWorkerThread,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorTraceBufferChunk = vector_destroy_vector<
    unique_ptr<TraceBufferChunk, default_delete<TraceBufferChunk>>,
    allocator<unique_ptr<TraceBufferChunk, default_delete<TraceBufferChunk>>>,
    VectorTraceBufferChunk,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorV8DebuggerScriptUniquePtr = vector_destroy_vector<
    unique_ptr<V8DebuggerScript, default_delete<V8DebuggerScript>>,
    allocator<unique_ptr<V8DebuggerScript, default_delete<V8DebuggerScript>>>,
    VectorV8DebuggerScriptUniquePtr,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorV8InspectorSessionInspectable = vector_destroy_vector<
    unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>,
    allocator<unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>>,
    VectorV8InspectorSessionInspectable,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorSearchMatch = vector_destroy_vector<
    unique_ptr<SearchMatch, default_delete<SearchMatch>>,
    allocator<unique_ptr<SearchMatch, default_delete<SearchMatch>>>,
    VectorSearchMatch,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorBreakLocationUniquePtr = vector_destroy_vector<
    unique_ptr<BreakLocation, default_delete<BreakLocation>>,
    allocator<unique_ptr<BreakLocation, default_delete<BreakLocation>>>,
    VectorBreakLocation,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorCallFrame = vector_destroy_vector<
    unique_ptr<CallFrame, default_delete<CallFrame>>,
    allocator<unique_ptr<CallFrame, default_delete<CallFrame>>>,
    VectorCallFrame,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorDebugSymbolsUniquePtr = vector_destroy_vector<
    unique_ptr<DebugSymbols, default_delete<DebugSymbols>>,
    allocator<unique_ptr<DebugSymbols, default_delete<DebugSymbols>>>,
    VectorDebugSymbols,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorLocationUniquePtr = vector_destroy_vector<
    unique_ptr<Location, default_delete<Location>>,
    allocator<unique_ptr<Location, default_delete<Location>>>,
    VectorLocation,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorLocationRange = vector_destroy_vector<
    unique_ptr<LocationRange, default_delete<LocationRange>>,
    allocator<unique_ptr<LocationRange, default_delete<LocationRange>>>,
    VectorLocationRange,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorResolvedBreakpoint = vector_destroy_vector<
    unique_ptr<ResolvedBreakpoint, default_delete<ResolvedBreakpoint>>,
    allocator<unique_ptr<ResolvedBreakpoint, default_delete<ResolvedBreakpoint>>>,
    VectorResolvedBreakpoint,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorScopeUniquePtr = vector_destroy_vector<
    unique_ptr<Scope, default_delete<Scope>>,
    allocator<unique_ptr<Scope, default_delete<Scope>>>,
    VectorScope,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorScriptPosition = vector_destroy_vector<
    unique_ptr<ScriptPosition, default_delete<ScriptPosition>>,
    allocator<unique_ptr<ScriptPosition, default_delete<ScriptPosition>>>,
    VectorScriptPosition,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorSearchMatch_2 = vector_destroy_vector<
    unique_ptr<Debugger::SearchMatch, default_delete<Debugger::SearchMatch>>,
    allocator<unique_ptr<Debugger::SearchMatch, default_delete<Debugger::SearchMatch>>>,
    VectorSearchMatch_2,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorCollectGarbageCallback = vector_destroy_vector<
    unique_ptr<CollectGarbageCallback, default_delete<CollectGarbageCallback>>,
    allocator<unique_ptr<CollectGarbageCallback, default_delete<CollectGarbageCallback>>>,
    VectorCollectGarbageCallback,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorSamplingHeapProfileNode = vector_destroy_vector<
    unique_ptr<SamplingHeapProfileNode, default_delete<SamplingHeapProfileNode>>,
    allocator<unique_ptr<SamplingHeapProfileNode, default_delete<SamplingHeapProfileNode>>>,
    VectorSamplingHeapProfileNode,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorSamplingHeapProfileSample = vector_destroy_vector<
    unique_ptr<SamplingHeapProfileSample, default_delete<SamplingHeapProfileSample>>,
    allocator<unique_ptr<SamplingHeapProfileSample, default_delete<SamplingHeapProfileSample>>>,
    VectorSamplingHeapProfileSample,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorCoverageRange = vector_destroy_vector<
    unique_ptr<CoverageRange, default_delete<CoverageRange>>,
    allocator<unique_ptr<CoverageRange, default_delete<CoverageRange>>>,
    VectorCoverageRange,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorFunctionCoverage = vector_destroy_vector<
    unique_ptr<FunctionCoverage, default_delete<FunctionCoverage>>,
    allocator<unique_ptr<FunctionCoverage, default_delete<FunctionCoverage>>>,
    VectorFunctionCoverage,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorPositionTickInfo = vector_destroy_vector<
    unique_ptr<PositionTickInfo, default_delete<PositionTickInfo>>,
    allocator<unique_ptr<PositionTickInfo, default_delete<PositionTickInfo>>>,
    VectorPositionTickInfo,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorProfileNodeUniquePtr = vector_destroy_vector<
    unique_ptr<ProfileNode, default_delete<ProfileNode>>,
    allocator<unique_ptr<ProfileNode, default_delete<ProfileNode>>>,
    VectorProfileNode,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorScriptCoverage = vector_destroy_vector<
    unique_ptr<ScriptCoverage, default_delete<ScriptCoverage>>,
    allocator<unique_ptr<ScriptCoverage, default_delete<ScriptCoverage>>>,
    VectorScriptCoverage,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorCallArgument = vector_destroy_vector<
    unique_ptr<CallArgument, default_delete<CallArgument>>,
    allocator<unique_ptr<CallArgument, default_delete<CallArgument>>>,
    VectorCallArgument,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorCallFrame_2 = vector_destroy_vector<
    unique_ptr<Runtime::CallFrame, default_delete<Runtime::CallFrame>>,
    allocator<unique_ptr<Runtime::CallFrame, default_delete<Runtime::CallFrame>>>,
    VectorCallFrame_2,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorEntryPreview = vector_destroy_vector<
    unique_ptr<EntryPreview, default_delete<EntryPreview>>,
    allocator<unique_ptr<EntryPreview, default_delete<EntryPreview>>>,
    VectorEntryPreview,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorInternalPropertyDescriptor = vector_destroy_vector<
    unique_ptr<InternalPropertyDescriptor, default_delete<InternalPropertyDescriptor>>,
    allocator<unique_ptr<InternalPropertyDescriptor, default_delete<InternalPropertyDescriptor>>>,
    VectorInternalPropertyDescriptor,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorPrivatePropertyDescriptor = vector_destroy_vector<
    unique_ptr<PrivatePropertyDescriptor, default_delete<PrivatePropertyDescriptor>>,
    allocator<unique_ptr<PrivatePropertyDescriptor, default_delete<PrivatePropertyDescriptor>>>,
    VectorPrivatePropertyDescriptor,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorPropertyDescriptorUniquePtr = vector_destroy_vector<
    unique_ptr<PropertyDescriptor, default_delete<PropertyDescriptor>>,
    allocator<unique_ptr<PropertyDescriptor, default_delete<PropertyDescriptor>>>,
    VectorPropertyDescriptor,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorPropertyPreview = vector_destroy_vector<
    unique_ptr<PropertyPreview, default_delete<PropertyPreview>>,
    allocator<unique_ptr<PropertyPreview, default_delete<PropertyPreview>>>,
    VectorPropertyPreview,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorRemoteObject = vector_destroy_vector<
    unique_ptr<RemoteObject, default_delete<RemoteObject>>,
    allocator<unique_ptr<RemoteObject, default_delete<RemoteObject>>>,
    VectorRemoteObject,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorDomain = vector_destroy_vector<
    unique_ptr<Domain, default_delete<Domain>>,
    allocator<unique_ptr<Domain, default_delete<Domain>>>,
    VectorDomain,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorDomain_2 = vector_destroy_vector<
    unique_ptr<Schema::Domain, default_delete<Schema::Domain>>,
    allocator<unique_ptr<Schema::Domain, default_delete<Schema::Domain>>>,
    VectorDomain_2,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorValueUniquePtr = vector_destroy_vector<
    unique_ptr<Protocol::Value, default_delete<Protocol::Value>>,
    allocator<unique_ptr<Protocol::Value, default_delete<Protocol::Value>>>,
    VectorValueUniquePtr,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorHeapObjectUnorderedMap = vector_destroy_vector<
    UnorderedMapMap,
    allocator<UnorderedMapMap>,
    vector<UnorderedMapMap, allocator<UnorderedMapMap>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorI8Variant =
    vector_destroy_vector<variant_2<__traits<i8, ElementOfImplCorpusType>, UnionI8>, AllocatorI8, VectorI8Variant>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorCopyableAnyVariant = vector_destroy_vector<
    VariantCopyableAny,
    allocator<VariantCopyableAny>,
    vector<VariantCopyableAny, allocator<VariantCopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorCopyableAnyVariantList = vector_destroy_vector<
    variant<TraitsString, CopyConstructorStringTuple>,
    allocator<variant<TraitsString, CopyConstructorStringTuple>>,
    VectorCopyableAnyVariant,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorElementOfImplCorpusTypeAllocatorVariantElementOfImplCorpusType = vector_destroy_vector<
    variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
    allocator<variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>>,
    VectorElementOfImplCorpusTypeVariantElementOfImplCorpusType,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorElementOfImplCorpusTypeAllocatorVariantI32 = vector_destroy_vector<
    variant_2<__traits<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
    AllocatorElementOfImplCorpusTypeVariantI32,
    VectorElementOfImplCorpusTypeVariantI32,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorElementOfImplCorpusTypeAllocatorVariantI8U8 = vector_destroy_vector<
    VariantI8TupleU8,
    allocator<VariantI8TupleU8>,
    vector<VariantI8TupleU8, allocator<VariantI8TupleU8>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorElementOfImplCorpusTypeAllocatorVariantI8U16 = vector_destroy_vector<
    VariantI8TupleU16,
    allocator<VariantI8TupleU16>,
    vector<VariantI8TupleU16, allocator<VariantI8TupleU16>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorElementOfImplCorpusTypeAllocatorVariantU32 = vector_destroy_vector<
    variant_2<__traits<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
    AllocatorElementOfImplCorpusTypeVariantU32,
    VectorElementOfImplCorpusTypeVariantU32,
>;

#[cfg(feature = "fuzzers")]
pub type VectorDestroyVectorI32Variant =
    vector_destroy_vector<VariantI8I32, allocator<VariantI8I32>, vector<VariantI8I32, allocator<VariantI8I32>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorElementOfImplCorpusTypeVariant = vector_destroy_vector<
    variant_3<8, CopyAssignmentElementOfImplCorpusType>,
    allocator<variant_3<8, CopyAssignmentElementOfImplCorpusType>>,
    VectorElementOfImplCorpusTypeVariant,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorTupleVariantElementOfImplCorpusType = vector_destroy_vector<
    VariantElementOfImplCorpusType,
    allocator<VariantElementOfImplCorpusType>,
    vector<VariantElementOfImplCorpusType, allocator<VariantElementOfImplCorpusType>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorTupleVariantList =
    vector_destroy_vector<VariantVariant, allocator<VariantVariant>, vector<VariantVariant, allocator<VariantVariant>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorElementOfImplCorpusTypeVariantVariant_2 = vector_destroy_vector<
    variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
    allocator<variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>>,
    VectorElementOfImplCorpusTypeVariantVariant_2,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorHistogramUpdate = vector_destroy_vector<
    VariantStatsCounterUpdate,
    allocator<VariantStatsCounterUpdate>,
    vector<VariantStatsCounterUpdate, allocator<VariantStatsCounterUpdate>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorFlagVariant = vector_destroy_vector<
    variant_2<__traits<regexp_flags::Flag, regexp_flags::Flag>, UnionFlag>,
    AllocatorFlag,
    VectorFlagVariant,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorGenericKind = vector_destroy_vector<
    variant_2<__traits<GenericKind, u32>, UnionGenericKind>,
    AllocatorGenericKind,
    VectorGenericKind,
>;

#[cfg(feature = "testing")]
pub type VectorDestroyVectorWasmValueVariant = vector_destroy_vector<
    variant_2<__traits<WasmValue, PrintSymbol>, UnionWasmValuePrintSymbol>,
    AllocatorWasmValue,
    VectorWasmValueVariant,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorFunctionTypeVariant = vector_destroy_vector<
    variant_3<8, CopyAssignmentArrayType>,
    allocator<variant_3<8, CopyAssignmentArrayType>>,
    VectorFunctionType,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorNumTypeVariant =
    vector_destroy_vector<VariantNumType, allocator<VariantNumType>, vector<VariantNumType, allocator<VariantNumType>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorValueVector = vector_destroy_vector<
    vector<Value, allocator<Value>>,
    allocator<vector<Value, allocator<Value>>>,
    VectorValueVector,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorLastEdgeAndCounterVector = vector_destroy_vector<
    vector<LastEdgeAndCounter, allocator<LastEdgeAndCounter>>,
    allocator<vector<LastEdgeAndCounter, allocator<LastEdgeAndCounter>>>,
    VectorLastEdgeAndCounter,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorBoolVector =
    vector_destroy_vector<VectorBool, allocator<VectorBool>, vector<VectorBool, allocator<VectorBool>>>;

pub type VectorDestroyVectorF64Vector =
    vector_destroy_vector<vector<f64, allocator<f64>>, allocator<vector<f64, allocator<f64>>>, VectorF64Vector>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorRegexpDFAEdgeVector = vector_destroy_vector<
    vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>,
    allocator<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>,
    VectorRegexpDFAEdge,
>;

pub type VectorDestroyVectorI32VectorAllocator =
    vector_destroy_vector<vector<i32, allocator<i32>>, allocator<vector<i32, allocator<i32>>>, VectorI32Vector>;

pub type VectorDestroyVectorIsizeVector = vector_destroy_vector<
    vector<isize, allocator<isize>>,
    allocator<vector<isize, allocator<isize>>>,
    VectorIsizeVector,
>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorExpressionVector = vector_destroy_vector<
    vector<*mut Expression, allocator<*mut Expression>>,
    allocator<vector<*mut Expression, allocator<*mut Expression>>>,
    VectorExpression,
>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorStatementPtr = vector_destroy_vector<
    *mut vector<*mut Statement, allocator<*mut Statement>>,
    allocator<*mut vector<*mut Statement, allocator<*mut Statement>>>,
    VectorStatementPtr,
>;

#[cfg(feature = "redline")]
pub type VectorDestroyVectorStatementAllocator = vector_destroy_vector<
    vector<*mut Statement, allocator<*mut Statement>>,
    allocator<vector<*mut Statement, allocator<*mut Statement>>>,
    VectorStatement,
>;

pub type VectorDestroyVectorStringVector = vector_destroy_vector<
    vector<string, allocator<string>>,
    allocator<vector<string, allocator<string>>>,
    VectorStringVector,
>;

#[cfg(feature = "testing")]
pub type VectorDestroyVectorEditTypeVector = vector_destroy_vector<
    vector<EditType, allocator<EditType>>,
    allocator<vector<EditType, allocator<EditType>>>,
    VectorEditType,
>;

pub type VectorDestroyVectorU8Vector =
    vector_destroy_vector<vector<u8, allocator<u8>>, allocator<vector<u8, allocator<u8>>>, VectorU8Vector>;

pub type VectorDestroyVectorUsizeVector = vector_destroy_vector<
    vector<usize, allocator<usize>>,
    allocator<vector<usize, allocator<usize>>>,
    VectorUsizeVector,
>;

pub type VectorDestroyVectorU16Vector =
    vector_destroy_vector<vector<u16, allocator<u16>>, allocator<vector<u16, allocator<u16>>>, VectorU16Vector>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorDriverActionSpecVector = vector_destroy_vector<
    vector<DriverActionSpec, allocator<DriverActionSpec>>,
    allocator<vector<DriverActionSpec, allocator<DriverActionSpec>>>,
    VectorDriverActionSpec,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorEdgeSpecVector = vector_destroy_vector<
    vector<EdgeSpec, allocator<EdgeSpec>>,
    allocator<vector<EdgeSpec, allocator<EdgeSpec>>>,
    VectorEdgeSpec,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorSourceModuleSpecVector = vector_destroy_vector<
    vector<SourceModuleSpec, allocator<SourceModuleSpec>>,
    allocator<vector<SourceModuleSpec, allocator<SourceModuleSpec>>>,
    VectorSourceModuleSpec,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorStmtSpecVector = vector_destroy_vector<
    vector<StmtSpec, allocator<StmtSpec>>,
    allocator<vector<StmtSpec, allocator<StmtSpec>>>,
    VectorStmtSpec,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorSyntheticModuleKindVector = vector_destroy_vector<
    vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>,
    allocator<vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>>,
    VectorSyntheticModuleKind,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorPartVector =
    vector_destroy_vector<vector<Part, allocator<Part>>, allocator<vector<Part, allocator<Part>>>, VectorPart>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorNodeVector = vector_destroy_vector<
    vector<*mut Node, allocator<*mut Node>>,
    allocator<vector<*mut Node, allocator<*mut Node>>>,
    VectorNodeVector,
>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorDeclarationVector = vector_destroy_vector<
    vector<*mut Declaration, allocator<*mut Declaration>>,
    allocator<vector<*mut Declaration, allocator<*mut Declaration>>>,
    VectorDeclaration,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorFuzzBinopOpVector = vector_destroy_vector<
    vector<FuzzBinopOp, allocator<FuzzBinopOp>>,
    allocator<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
    VectorFuzzBinopOp,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorValueTypeVector = vector_destroy_vector<
    vector<ValueType, allocator<ValueType>>,
    allocator<vector<ValueType, allocator<ValueType>>>,
    VectorValueType,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorFieldTypeVector = vector_destroy_vector<
    vector<FieldType, allocator<FieldType>>,
    allocator<vector<FieldType, allocator<FieldType>>>,
    VectorFieldType,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorModuleVector = vector_destroy_vector<
    vector<type_canonicalization_fuzztest::Module, allocator<type_canonicalization_fuzztest::Module>>,
    allocator<vector<type_canonicalization_fuzztest::Module, allocator<type_canonicalization_fuzztest::Module>>>,
    VectorModuleVector,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorRecursionGroupVector = vector_destroy_vector<
    vector<RecursionGroup, allocator<RecursionGroup>>,
    allocator<vector<RecursionGroup, allocator<RecursionGroup>>>,
    VectorRecursionGroup,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorSubTypeVector = vector_destroy_vector<
    vector<SubType, allocator<SubType>>,
    allocator<vector<SubType, allocator<SubType>>>,
    VectorSubType,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorValTypeVector = vector_destroy_vector<
    vector<ValType, allocator<ValType>>,
    allocator<vector<ValType, allocator<ValType>>>,
    VectorValType,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorNativeModuleWeakPtr =
    vector_destroy_vector<weak_ptr<NativeModule>, allocator<weak_ptr<NativeModule>>, VectorNativeModuleWeakPtr>;

pub type VectorDestroyVectorEnvironment = vector_destroy_vector<
    *mut Environment,
    allocator<*mut Environment>,
    vector<*mut Environment, allocator<*mut Environment>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorI32Matcher =
    vector_destroy_vector<Matcher<*const i32, i32>, allocator<Matcher<*const i32, i32>>, VectorI32Matcher>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorUseCounterFeatureMatcher = vector_destroy_vector<
    MatcherUseCounterFeature,
    allocator<MatcherUseCounterFeature>,
    vector<MatcherUseCounterFeature, allocator<MatcherUseCounterFeature>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorStringMatcher =
    vector_destroy_vector<MatcherString, allocator<MatcherString>, vector<MatcherString, allocator<MatcherString>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorU8Matcher =
    vector_destroy_vector<Matcher<*const u8, u8>, allocator<Matcher<*const u8, u8>>, VectorU8Matcher>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorU32Matcher =
    vector_destroy_vector<Matcher<*const u32, u32>, allocator<Matcher<*const u32, u32>>, VectorU32Matcher>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorU16Matcher =
    vector_destroy_vector<Matcher<*const u16, u16>, allocator<Matcher<*const u16, u16>>, VectorU16Matcher>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorTryAbortResult = vector_destroy_vector<
    Matcher<*const TryAbortResult, TryAbortResult>,
    allocator<Matcher<*const TryAbortResult, TryAbortResult>>,
    VectorTryAbortResult,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorBasicBlockMatcher = vector_destroy_vector<
    Matcher<*const *mut BasicBlock, *mut BasicBlock>,
    allocator<Matcher<*const *mut BasicBlock, *mut BasicBlock>>,
    VectorBasicBlock,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorNodeMatcher =
    vector_destroy_vector<Matcher<*mut Node>, allocator<Matcher<*mut Node>>, VectorNodeMatcher>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorNodeMatcher_2 = vector_destroy_vector<
    Matcher<*const *mut Node, *mut Node>,
    allocator<Matcher<*const *mut Node, *mut Node>>,
    VectorNodeMatcher_2,
>;

pub type VectorDestroyVectorTestEventListener = vector_destroy_vector<
    *mut TestEventListener,
    allocator<*mut TestEventListener>,
    vector<*mut TestEventListener, allocator<*mut TestEventListener>>,
>;

#[cfg(feature = "testing")]
pub type VectorDestroyVectorTestInfoPtr_2 =
    vector_destroy_vector<*mut TestInfo, allocator<*mut TestInfo>, vector<*mut TestInfo, allocator<*mut TestInfo>>>;

#[cfg(feature = "testing")]
pub type VectorDestroyVectorTestPartResult =
    vector_destroy_vector<TestPartResult, allocator<TestPartResult>, vector<TestPartResult, allocator<TestPartResult>>>;

pub type VectorDestroyVectorTestProperty =
    vector_destroy_vector<TestProperty, allocator<TestProperty>, vector<TestProperty, allocator<TestProperty>>>;

#[cfg(feature = "testing")]
pub type VectorDestroyVectorTestSuite =
    vector_destroy_vector<*mut TestSuite, allocator<*mut TestSuite>, vector<*mut TestSuite, allocator<*mut TestSuite>>>;

#[cfg(feature = "testing")]
pub type VectorDestroyVectorExpectationBasePtr_2 = vector_destroy_vector<
    *mut ExpectationBase,
    allocator<*mut ExpectationBase>,
    vector<*mut ExpectationBase, allocator<*mut ExpectationBase>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorInstantiationInfo = vector_destroy_vector<
    InstantiationInfo<RandomNumberGeneratorTest, i32>,
    allocator<InstantiationInfo<RandomNumberGeneratorTest, i32>>,
    VectorInstantiationInfo,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorInstantiationInfo_2 = vector_destroy_vector<
    InstantiationInfo<BytecodeVerifierForbiddenRuntimeFunctionTest, FunctionId>,
    allocator<InstantiationInfo<BytecodeVerifierForbiddenRuntimeFunctionTest, FunctionId>>,
    VectorInstantiationInfo_2,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorInstantiationInfo_3 = vector_destroy_vector<
    InstantiationInfo<ExperimentalFlagImplicationTest, FlagAndName>,
    allocator<InstantiationInfo<ExperimentalFlagImplicationTest, FlagAndName>>,
    VectorInstantiationInfo_3,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorInstantiationInfo_4 = vector_destroy_vector<
    InstantiationInfo<MicrotaskQueueTest, MicrotaskQueueTestConfig>,
    allocator<InstantiationInfo<MicrotaskQueueTest, MicrotaskQueueTestConfig>>,
    VectorInstantiationInfo_4,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorInstantiationInfo_5 = vector_destroy_vector<
    InstantiationInfo<SlotConstraintTest, TupleParameterType>,
    allocator<InstantiationInfo<SlotConstraintTest, TupleParameterType>>,
    VectorInstantiationInfo_5,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorInstantiationInfo_6 = vector_destroy_vector<
    InstantiationInfo<CommonSharedOperatorTest, SharedOperator>,
    allocator<InstantiationInfo<CommonSharedOperatorTest, SharedOperator>>,
    VectorInstantiationInfo_6,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorInstantiationInfo_7 = vector_destroy_vector<
    InstantiationInfo<JSSharedOperatorTest, js_operator_unittest::SharedOperator>,
    allocator<InstantiationInfo<JSSharedOperatorTest, js_operator_unittest::SharedOperator>>,
    VectorInstantiationInfo_7,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorInstantiationInfo_8 = vector_destroy_vector<
    InstantiationInfo<MachineLoadOperatorTest, TupleMachineRepresentationMachineType>,
    allocator<InstantiationInfo<MachineLoadOperatorTest, TupleMachineRepresentationMachineType>>,
    VectorInstantiationInfo_8,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorInstantiationInfo_9 = vector_destroy_vector<
    InstantiationInfo<MachineStoreOperatorTest, TupleMachineRepresentationMachineRepresentation>,
    allocator<InstantiationInfo<MachineStoreOperatorTest, TupleMachineRepresentationMachineRepresentation>>,
    VectorInstantiationInfo_9,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorInstantiationInfo_10 = vector_destroy_vector<
    InstantiationInfo<SimplifiedElementAccessOperatorTest, ElementAccess>,
    allocator<InstantiationInfo<SimplifiedElementAccessOperatorTest, ElementAccess>>,
    VectorInstantiationInfo_10,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorInstantiationInfo_11 = vector_destroy_vector<
    InstantiationInfo<SimplifiedPureOperatorTest, PureOperator>,
    allocator<InstantiationInfo<SimplifiedPureOperatorTest, PureOperator>>,
    VectorInstantiationInfo_11,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorInstantiationInfo_12 = vector_destroy_vector<
    InstantiationInfo<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>,
    allocator<InstantiationInfo<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>>,
    VectorInstantiationInfo_12,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorInstantiationInfo_13 = vector_destroy_vector<
    InstantiationInfo<LoopUnrollingAnalyzerPartialUnrollTest, BoundedPartialLoop>,
    allocator<InstantiationInfo<LoopUnrollingAnalyzerPartialUnrollTest, BoundedPartialLoop>>,
    VectorInstantiationInfo_13,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorInstantiationInfo_14 = vector_destroy_vector<
    InstantiationInfo<TurboshaftInstructionSelectorTestWithParam<MachineType>, MachineType>,
    allocator<InstantiationInfo<TurboshaftInstructionSelectorTestWithParam<MachineType>, MachineType>>,
    VectorInstantiationInfo_14,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorInstantiationInfo_15 = vector_destroy_vector<
    InstantiationInfo<TurboshaftInstructionSelectorChangeUint32ToUint64Test, BinaryOperation>,
    allocator<InstantiationInfo<TurboshaftInstructionSelectorChangeUint32ToUint64Test, BinaryOperation>>,
    VectorInstantiationInfo_15,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorInstantiationInfo_16 = vector_destroy_vector<
    InstantiationInfo<TurboshaftInstructionSelectorChangeInt32ToInt64Test, LoadWithToInt64Extension>,
    allocator<InstantiationInfo<TurboshaftInstructionSelectorChangeInt32ToInt64Test, LoadWithToInt64Extension>>,
    VectorInstantiationInfo_16,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorInstantiationInfo_17 = vector_destroy_vector<
    InstantiationInfo<TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test, MachInst2>,
    allocator<InstantiationInfo<TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test, MachInst2>>,
    VectorInstantiationInfo_17,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorInstantiationInfo_18 = vector_destroy_vector<
    InstantiationInfo<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess>,
    allocator<InstantiationInfo<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess>>,
    VectorInstantiationInfo_18,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorInstantiationInfo_19 = vector_destroy_vector<
    InstantiationInfo<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128>,
    allocator<InstantiationInfo<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128>>,
    VectorInstantiationInfo_19,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorInstantiationInfo_20 = vector_destroy_vector<
    InstantiationInfo<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle>,
    allocator<InstantiationInfo<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle>>,
    VectorInstantiationInfo_20,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorInstantiationInfo_21 = vector_destroy_vector<
    InstantiationInfo<TurboshaftInstructionSelectorBranchIfOverflowTest, OverflowBinopOp>,
    allocator<InstantiationInfo<TurboshaftInstructionSelectorBranchIfOverflowTest, OverflowBinopOp>>,
    VectorInstantiationInfo_21,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorInstantiationInfo_22 = vector_destroy_vector<
    InstantiationInfo<TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest, ShuffleWithZeroInput>,
    allocator<InstantiationInfo<TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest, ShuffleWithZeroInput>>,
    VectorInstantiationInfo_22,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorInstantiationInfo_23 = vector_destroy_vector<
    InstantiationInfo<TurboshaftInstructionSelectorSIMDSwizzleConstantTest, SwizzleConstants>,
    allocator<InstantiationInfo<TurboshaftInstructionSelectorSIMDSwizzleConstantTest, SwizzleConstants>>,
    VectorInstantiationInfo_23,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorInstantiationInfo_24 = vector_destroy_vector<
    InstantiationInfo<BytecodeGeneratorTest, path>,
    allocator<InstantiationInfo<BytecodeGeneratorTest, path>>,
    VectorInstantiationInfo_24,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorInstantiationInfo_25 = vector_destroy_vector<
    InstantiationInfo<SourcePositionTest, TupleI32TestCaseData>,
    allocator<InstantiationInfo<SourcePositionTest, TupleI32TestCaseData>>,
    VectorInstantiationInfo_25,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorInstantiationInfo_26 = vector_destroy_vector<
    InstantiationInfoFunctionBodyDecoderTestAtomicInvalid,
    allocator<InstantiationInfoFunctionBodyDecoderTestAtomicInvalid>,
    vector<
        InstantiationInfoFunctionBodyDecoderTestAtomicInvalid,
        allocator<InstantiationInfoFunctionBodyDecoderTestAtomicInvalid>,
    >,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorInstantiationInfo_27 = vector_destroy_vector<
    InstantiationInfo<FunctionBodyDecoderTestAtomicInvalidPacked, TupleValueTypeSharedFlagSharedFlagTag>,
    allocator<InstantiationInfo<FunctionBodyDecoderTestAtomicInvalidPacked, TupleValueTypeSharedFlagSharedFlagTag>>,
    VectorInstantiationInfo_26,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorInstantiationInfo_28 = vector_destroy_vector<
    InstantiationInfoFunctionBodyDecoderTestAtomicRMWInvalid,
    allocator<InstantiationInfoFunctionBodyDecoderTestAtomicRMWInvalid>,
    vector<
        InstantiationInfoFunctionBodyDecoderTestAtomicRMWInvalid,
        allocator<InstantiationInfoFunctionBodyDecoderTestAtomicRMWInvalid>,
    >,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorInstantiationInfo_29 = vector_destroy_vector<
    InstantiationInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>,
    allocator<InstantiationInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>>,
    VectorInstantiationInfo_27,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorInstantiationInfo_30 = vector_destroy_vector<
    InstantiationInfo<FunctionBodyDecoderTestTable64, AddressType>,
    allocator<InstantiationInfo<FunctionBodyDecoderTestTable64, AddressType>>,
    VectorInstantiationInfo_28,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorInstantiationInfo_31 = vector_destroy_vector<
    InstantiationInfo<ParameterizedMemoryProtectionTestWithSignalHandling, TupleBoolBool>,
    allocator<InstantiationInfo<ParameterizedMemoryProtectionTestWithSignalHandling, TupleBoolBool>>,
    VectorInstantiationInfo_29,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorInstantiationInfo_32 = vector_destroy_vector<
    InstantiationInfo<TrapHandlerTest, TrapHandlerStyle>,
    allocator<InstantiationInfo<TrapHandlerTest, TrapHandlerStyle>>,
    VectorInstantiationInfo_30,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorInstantiationInfo_33 = vector_destroy_vector<
    InstantiationInfo<WasmUseCounterTest, CompileType>,
    allocator<InstantiationInfo<WasmUseCounterTest, CompileType>>,
    VectorInstantiationInfo_31,
>;

#[cfg(feature = "testing")]
pub type VectorDestroyVectorParameterizedTestSuiteInfoBase = vector_destroy_vector<
    *mut ParameterizedTestSuiteInfoBase,
    allocator<*mut ParameterizedTestSuiteInfoBase>,
    vector<*mut ParameterizedTestSuiteInfoBase, allocator<*mut ParameterizedTestSuiteInfoBase>>,
>;

#[cfg(feature = "testing")]
pub type VectorDestroyVectorTraceInfo =
    vector_destroy_vector<TraceInfo, allocator<TraceInfo>, vector<TraceInfo, allocator<TraceInfo>>>;

#[cfg(feature = "testing")]
pub type VectorDestroyVectorEditTypeAllocator =
    vector_destroy_vector<EditType, allocator<EditType>, vector<EditType, allocator<EditType>>>;

pub type VectorDestroyVectorU32Allocator = vector_destroy_vector<u32, allocator<u32>, vector<u32, allocator<u32>>>;

pub type VectorDestroyVectorUsizePtr =
    vector_destroy_vector<*mut usize, allocator<*mut usize>, vector<*mut usize, allocator<*mut usize>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorUsizeStrongRootAllocator =
    vector_destroy_vector<usize, StrongRootAllocatorUsize, vector_2<usize, StrongRootAllocatorUsize>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorDefaultExportKind = vector_destroy_vector<
    DefaultExportKind,
    allocator<DefaultExportKind>,
    vector<DefaultExportKind, allocator<DefaultExportKind>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorDriverActionKind = vector_destroy_vector<
    DriverActionKind,
    allocator<DriverActionKind>,
    vector<DriverActionKind, allocator<DriverActionKind>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorDriverActionSpecAllocator = vector_destroy_vector<
    DriverActionSpec,
    allocator<DriverActionSpec>,
    vector<DriverActionSpec, allocator<DriverActionSpec>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorEdgeKind =
    vector_destroy_vector<EdgeKind, allocator<EdgeKind>, vector<EdgeKind, allocator<EdgeKind>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorEdgeSpecAllocator =
    vector_destroy_vector<EdgeSpec, allocator<EdgeSpec>, vector<EdgeSpec, allocator<EdgeSpec>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorModuleGraphSpecAllocator = vector_destroy_vector<
    ModuleGraphSpec,
    allocator<ModuleGraphSpec>,
    vector<ModuleGraphSpec, allocator<ModuleGraphSpec>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorOpKind =
    vector_destroy_vector<OpKind, allocator<OpKind>, vector<OpKind, allocator<OpKind>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorSourceModuleSpecAllocator = vector_destroy_vector<
    SourceModuleSpec,
    allocator<SourceModuleSpec>,
    vector<SourceModuleSpec, allocator<SourceModuleSpec>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorStmtSpecAllocator =
    vector_destroy_vector<StmtSpec, allocator<StmtSpec>, vector<StmtSpec, allocator<StmtSpec>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorSyntheticModuleKindAllocator = vector_destroy_vector<
    SyntheticModuleKind,
    allocator<SyntheticModuleKind>,
    vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorThenExportSpec =
    vector_destroy_vector<ThenExportSpec, allocator<ThenExportSpec>, vector<ThenExportSpec, allocator<ThenExportSpec>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorThenSettleKind =
    vector_destroy_vector<ThenSettleKind, allocator<ThenSettleKind>, vector<ThenSettleKind, allocator<ThenSettleKind>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorWrapperKind =
    vector_destroy_vector<WrapperKind, allocator<WrapperKind>, vector<WrapperKind, allocator<WrapperKind>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorAllocationProfileAllocation = vector_destroy_vector<
    AllocationProfileAllocation,
    allocator<AllocationProfileAllocation>,
    vector<AllocationProfileAllocation, allocator<AllocationProfileAllocation>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorAllocationProfileNode = vector_destroy_vector<
    *mut AllocationProfileNode,
    allocator<*mut AllocationProfileNode>,
    vector<*mut AllocationProfileNode, allocator<*mut AllocationProfileNode>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorAllocationProfileSample = vector_destroy_vector<
    AllocationProfileSample,
    allocator<AllocationProfileSample>,
    vector<AllocationProfileSample, allocator<AllocationProfileSample>>,
>;

#[cfg(feature = "shell")]
pub type VectorDestroyVectorBundlePart =
    vector_destroy_vector<BundlePart, allocator<BundlePart>, vector<BundlePart, allocator<BundlePart>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorCompiledWasmModule = vector_destroy_vector<
    CompiledWasmModule,
    allocator<CompiledWasmModule>,
    vector<CompiledWasmModule, allocator<CompiledWasmModule>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorCpuProfileDeoptFrame = vector_destroy_vector<
    CpuProfileDeoptFrame,
    allocator<CpuProfileDeoptFrame>,
    vector<CpuProfileDeoptFrame, allocator<CpuProfileDeoptFrame>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorCpuProfileDeoptInfo = vector_destroy_vector<
    CpuProfileDeoptInfo,
    allocator<CpuProfileDeoptInfo>,
    vector<CpuProfileDeoptInfo, allocator<CpuProfileDeoptInfo>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorLineTick =
    vector_destroy_vector<LineTick, allocator<LineTick>, vector<LineTick, allocator<LineTick>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorArrayBuffer =
    vector_destroy_vector<Global<ArrayBuffer>, allocator<Global<ArrayBuffer>>, VectorArrayBuffer>;

#[cfg(feature = "testing")]
pub type VectorDestroyVectorContextGlobal =
    vector_destroy_vector<Global<Context>, allocator<Global<Context>>, VectorContextGlobal>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorFunction =
    vector_destroy_vector<Global<Function>, allocator<Global<Function>>, VectorFunction>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorModuleGlobal =
    vector_destroy_vector<Global<Module>, allocator<Global<Module>>, VectorModuleGlobal>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorObjectGlobal =
    vector_destroy_vector<Global<v8_object::Object>, allocator<Global<v8_object::Object>>, VectorObjectGlobal>;

#[cfg(feature = "shell")]
pub type VectorDestroyVectorSharedArrayBuffer =
    vector_destroy_vector<Global<SharedArrayBuffer>, allocator<Global<SharedArrayBuffer>>, VectorSharedArrayBuffer>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorStringGlobal =
    vector_destroy_vector<Global<String>, allocator<Global<String>>, VectorStringGlobal>;

#[cfg(feature = "shell")]
pub type VectorDestroyVectorWasmModuleObjectGlobal =
    vector_destroy_vector<Global<WasmModuleObject>, allocator<Global<WasmModuleObject>>, VectorWasmModuleObjectGlobal>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorScriptGlobal =
    vector_destroy_vector<Global<Script>, allocator<Global<Script>>, VectorScriptGlobal>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorHeapStatsUpdate = vector_destroy_vector<
    HeapStatsUpdate,
    allocator<HeapStatsUpdate>,
    vector<HeapStatsUpdate, allocator<HeapStatsUpdate>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorIsolate = vector_destroy_vector<
    *mut v8_isolate::Isolate,
    allocator<*mut v8_isolate::Isolate>,
    vector<*mut v8_isolate::Isolate, allocator<*mut v8_isolate::Isolate>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorLineInfoT =
    vector_destroy_vector<line_info_t, allocator<line_info_t>, vector<line_info_t, allocator<line_info_t>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorStringLocal =
    vector_destroy_vector<Local<String>, allocator<Local<String>>, VectorStringLocal>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorValueLocal =
    vector_destroy_vector<Local<v8_value::Value>, allocator<Local<v8_value::Value>>, VectorValueLocal>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorMemoryRange =
    vector_destroy_vector<MemoryRange, allocator<MemoryRange>, vector<MemoryRange, allocator<MemoryRange>>>;

#[cfg(feature = "shell")]
pub type VectorDestroyVectorRealm = vector_destroy_vector<Realm, allocator<Realm>, vector<Realm, allocator<Realm>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorFlexibleExternalSourceStreamChunk = vector_destroy_vector<
    FlexibleExternalSourceStreamChunk,
    allocator<FlexibleExternalSourceStreamChunk>,
    vector<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>,
>;

#[cfg(feature = "cctest")]
pub type VectorDestroyVectorScriptData = vector_destroy_vector<
    StackTraceScriptData,
    allocator<StackTraceScriptData>,
    vector<StackTraceScriptData, allocator<StackTraceScriptData>>,
>;

#[cfg(feature = "cctest")]
pub type VectorDestroyVectorScriptIdAndContext = vector_destroy_vector<
    ScriptIdAndContext,
    allocator<ScriptIdAndContext>,
    vector<ScriptIdAndContext, allocator<ScriptIdAndContext>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorStartupData =
    vector_destroy_vector<StartupData, allocator<StartupData>, vector<StartupData, allocator<StartupData>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorObjectTracedReference = vector_destroy_vector<
    TracedReference<v8_object::Object>,
    allocator<TracedReference<v8_object::Object>>,
    VectorObjectTracedReference,
>;

pub type VectorDestroyVectorAddressRegion =
    vector_destroy_vector<AddressRegion, allocator<AddressRegion>, vector<AddressRegion, allocator<AddressRegion>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorExternalReferenceKind = vector_destroy_vector<
    DiscriminatedUnionExternalReferenceKind,
    allocator<DiscriminatedUnionExternalReferenceKind>,
    vector<DiscriminatedUnionExternalReferenceKind, allocator<DiscriminatedUnionExternalReferenceKind>>,
>;

pub type VectorDestroyVectorFlags = vector_destroy_vector<
    Flags<i32, i32, i32>,
    allocator<Flags<i32, i32, i32>>,
    vector<Flags<i32, i32, i32>, allocator<Flags<i32, i32, i32>>>,
>;

pub type VectorDestroyVectorMemoryRegion =
    vector_destroy_vector<MemoryRegion, allocator<MemoryRegion>, vector<MemoryRegion, allocator<MemoryRegion>>>;

pub type VectorDestroyVectorSharedLibraryAddress = vector_destroy_vector<
    SharedLibraryAddress,
    allocator<SharedLibraryAddress>,
    vector<SharedLibraryAddress, allocator<SharedLibraryAddress>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorOpIndex =
    vector_destroy_vector<SmallVector<OpIndex, 2>, allocator<SmallVector<OpIndex, 2>>, VectorOpIndex>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorJSDispatchHandleAllocator = vector_destroy_vector<
    JSDispatchHandle,
    allocator<JSDispatchHandle>,
    vector<JSDispatchHandle, allocator<JSDispatchHandle>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorSharedFlag =
    vector_destroy_vector<SharedFlag, allocator<SharedFlag>, vector<SharedFlag, allocator<SharedFlag>>>;

pub type VectorDestroyVectorThreadId =
    vector_destroy_vector<ThreadId, allocator<ThreadId>, vector<ThreadId, allocator<ThreadId>>>;

pub type VectorDestroyVectorI8UniqueArray =
    vector_destroy_vector<UniqueArray<i8>, allocator<UniqueArray<i8>>, VectorI8UniqueArray>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorI8Vector =
    vector_destroy_vector<ConstVector<i8>, allocator<ConstVector<i8>>, VectorI8Vector>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorTestClass1 =
    vector_destroy_vector<TestClass1, allocator<TestClass1>, vector<TestClass1, allocator<TestClass1>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorBreakLocationAllocator = vector_destroy_vector<
    interface_types::BreakLocation,
    allocator<interface_types::BreakLocation>,
    vector<interface_types::BreakLocation, allocator<interface_types::BreakLocation>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorLocationAllocator = vector_destroy_vector<
    interface_types::Location,
    allocator<interface_types::Location>,
    vector<interface_types::Location, allocator<interface_types::Location>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorScopeType = vector_destroy_vector<
    ScopeIteratorScopeType,
    allocator<ScopeIteratorScopeType>,
    vector<ScopeIteratorScopeType, allocator<ScopeIteratorScopeType>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorDebugSymbolsAllocator = vector_destroy_vector<
    WasmScriptDebugSymbols,
    allocator<WasmScriptDebugSymbols>,
    vector<WasmScriptDebugSymbols, allocator<WasmScriptDebugSymbols>>,
>;

#[cfg(feature = "debug_helper")]
pub type VectorDestroyVectorObjectPropertyPtr = vector_destroy_vector<
    *mut debug_helper::ObjectProperty,
    allocator<*mut debug_helper::ObjectProperty>,
    vector<*mut debug_helper::ObjectProperty, allocator<*mut debug_helper::ObjectProperty>>,
>;

#[cfg(feature = "debug_helper")]
pub type VectorDestroyVectorStructPropertyPtr = vector_destroy_vector<
    *mut debug_helper::StructProperty,
    allocator<*mut debug_helper::StructProperty>,
    vector<*mut debug_helper::StructProperty, allocator<*mut debug_helper::StructProperty>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorObjectRequest =
    vector_destroy_vector<ObjectRequest, allocator<ObjectRequest>, vector<ObjectRequest, allocator<ObjectRequest>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorParallelItemPtr = vector_destroy_vector<
    *mut ParallelItem,
    allocator<*mut ParallelItem>,
    vector<*mut ParallelItem, allocator<*mut ParallelItem>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorPartAllocator = vector_destroy_vector<Part, allocator<Part>, vector<Part, allocator<Part>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorPatternData =
    vector_destroy_vector<PatternData, allocator<PatternData>, vector<PatternData, allocator<PatternData>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorPatternItem =
    vector_destroy_vector<PatternItem, allocator<PatternItem>, vector<PatternItem, allocator<PatternItem>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorPatternMap =
    vector_destroy_vector<PatternMap, allocator<PatternMap>, vector<PatternMap, allocator<PatternMap>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorSharedFunctionInfoAndCount = vector_destroy_vector<
    SharedFunctionInfoAndCount,
    allocator<SharedFunctionInfoAndCount>,
    vector<SharedFunctionInfoAndCount, allocator<SharedFunctionInfoAndCount>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorSnapshotScopeId = vector_destroy_vector<
    SnapshotScopeId,
    allocator<SnapshotScopeId>,
    vector<SnapshotScopeId, allocator<SnapshotScopeId>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorSnapshotSourceScopeDataPtr_2 = vector_destroy_vector<
    *mut SnapshotSourceScopeData,
    allocator<*mut SnapshotSourceScopeData>,
    vector<*mut SnapshotSourceScopeData, allocator<*mut SnapshotSourceScopeData>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorSnapshotSourceScopeDataAllocator = vector_destroy_vector<
    SnapshotSourceScopeData,
    allocator<SnapshotSourceScopeData>,
    vector<SnapshotSourceScopeData, allocator<SnapshotSourceScopeData>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorTracedReferenceWrapper = vector_destroy_vector<
    *mut TracedReferenceWrapper,
    allocator<*mut TracedReferenceWrapper>,
    vector<*mut TracedReferenceWrapper, allocator<*mut TracedReferenceWrapper>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorVariableDefinition = vector_destroy_vector<
    VariableDefinition,
    allocator<VariableDefinition>,
    vector<VariableDefinition, allocator<VariableDefinition>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorAllocationObserverCounter = vector_destroy_vector<
    AllocationObserverCounter,
    allocator<AllocationObserverCounter>,
    vector<AllocationObserverCounter, allocator<AllocationObserverCounter>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorAllocationTraceNode = vector_destroy_vector<
    *mut AllocationTraceNode,
    allocator<*mut AllocationTraceNode>,
    vector<*mut AllocationTraceNode, allocator<*mut AllocationTraceNode>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorFunctionInfo = vector_destroy_vector<
    *mut AllocationTrackerFunctionInfo,
    allocator<*mut AllocationTrackerFunctionInfo>,
    vector<*mut AllocationTrackerFunctionInfo, allocator<*mut AllocationTrackerFunctionInfo>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorNewCompiledDataForCachedSfi = vector_destroy_vector<
    NewCompiledDataForCachedSfi,
    allocator<NewCompiledDataForCachedSfi>,
    vector<NewCompiledDataForCachedSfi, allocator<NewCompiledDataForCachedSfi>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorBreakLocationAllocator_2 = vector_destroy_vector<
    debug::BreakLocation,
    allocator<debug::BreakLocation>,
    vector<debug::BreakLocation, allocator<debug::BreakLocation>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorBuiltinDensitySlot = vector_destroy_vector<
    BuiltinDensitySlot,
    allocator<BuiltinDensitySlot>,
    vector<BuiltinDensitySlot, allocator<BuiltinDensitySlot>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorChunkedStreamChunk =
    vector_destroy_vector<ChunkedStreamChunk<u8>, allocator<ChunkedStreamChunk<u8>>, VectorChunkedStreamChunk>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorChunkedStreamChunk_2 =
    vector_destroy_vector<ChunkedStreamChunk<u16>, allocator<ChunkedStreamChunk<u16>>, VectorChunkedStreamChunk_2>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorCluster =
    vector_destroy_vector<*mut Cluster, allocator<*mut Cluster>, vector<*mut Cluster, allocator<*mut Cluster>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorCodeCommentEntry = vector_destroy_vector<
    CodeCommentEntry,
    allocator<CodeCommentEntry>,
    vector<CodeCommentEntry, allocator<CodeCommentEntry>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorCodeEntry =
    vector_destroy_vector<*mut CodeEntry, allocator<*mut CodeEntry>, vector<*mut CodeEntry, allocator<*mut CodeEntry>>>;

#[cfg(feature = "tests")]
pub type VectorDestroyVectorCollectorChunk =
    vector_destroy_vector<CollectorChunk<i8>, allocator<CollectorChunk<i8>>, VectorCollectorChunk>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorCollectorChunk_2 =
    vector_destroy_vector<CollectorChunk<i32>, allocator<CollectorChunk<i32>>, VectorCollectorChunk_2>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorContextWorklistPair = vector_destroy_vector<
    ContextWorklistPair,
    allocator<ContextWorklistPair>,
    vector<ContextWorklistPair, allocator<ContextWorklistPair>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorCoverageBlock =
    vector_destroy_vector<CoverageBlock, allocator<CoverageBlock>, vector<CoverageBlock, allocator<CoverageBlock>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorCoverageFunction = vector_destroy_vector<
    CoverageFunction,
    allocator<CoverageFunction>,
    vector<CoverageFunction, allocator<CoverageFunction>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorCoverageScript =
    vector_destroy_vector<CoverageScript, allocator<CoverageScript>, vector<CoverageScript, allocator<CoverageScript>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorContextChainElement = vector_destroy_vector<
    ContextChainElement,
    allocator<ContextChainElement>,
    vector<ContextChainElement, allocator<ContextChainElement>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorDeoptimizationLiteral = vector_destroy_vector<
    DeoptimizationLiteral,
    allocator<DeoptimizationLiteral>,
    vector<DeoptimizationLiteral, allocator<DeoptimizationLiteral>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorValueToMaterialize = vector_destroy_vector<
    ValueToMaterialize,
    allocator<ValueToMaterialize>,
    vector<ValueToMaterialize, allocator<ValueToMaterialize>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorUnresolvedForwardRef = vector_destroy_vector<
    UnresolvedForwardRef<Isolate>,
    allocator<UnresolvedForwardRef<Isolate>>,
    VectorUnresolvedForwardRef,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorUnresolvedForwardRef_2 = vector_destroy_vector<
    UnresolvedForwardRef<LocalIsolate>,
    allocator<UnresolvedForwardRef<LocalIsolate>>,
    VectorUnresolvedForwardRef_2,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorAccessorInfo = vector_destroy_vector<
    DirectHandleUnchecked<AccessorInfo>,
    allocator<DirectHandleUnchecked<AccessorInfo>>,
    VectorAccessorInfo,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorAccessorPairDirectHandleUnchecked = vector_destroy_vector<
    DirectHandleUnchecked<AccessorPair>,
    allocator<DirectHandleUnchecked<AccessorPair>>,
    VectorAccessorPairDirectHandleUnchecked,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorBigInt =
    vector_destroy_vector<DirectHandleUnchecked<BigInt>, allocator<DirectHandleUnchecked<BigInt>>, VectorBigInt>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorExposedTrustedObject = vector_destroy_vector<
    DirectHandleUnchecked<ExposedTrustedObject>,
    allocator<DirectHandleUnchecked<ExposedTrustedObject>>,
    VectorExposedTrustedObject,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorFeedbackCell = vector_destroy_vector<
    DirectHandleUnchecked<FeedbackCell>,
    allocator<DirectHandleUnchecked<FeedbackCell>>,
    VectorFeedbackCell,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorFeedbackVector = vector_destroy_vector<
    DirectHandleUnchecked<FeedbackVector>,
    allocator<DirectHandleUnchecked<FeedbackVector>>,
    VectorFeedbackVector,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorFunctionTemplateInfo = vector_destroy_vector<
    DirectHandleUnchecked<FunctionTemplateInfo>,
    allocator<DirectHandleUnchecked<FunctionTemplateInfo>>,
    VectorFunctionTemplateInfo,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorHeapNumberDirectHandleUnchecked = vector_destroy_vector<
    DirectHandleUnchecked<HeapNumber>,
    allocator<DirectHandleUnchecked<HeapNumber>>,
    VectorHeapNumberDirectHandleUnchecked,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorHeapObjectDirectHandleUnchecked = vector_destroy_vector<
    DirectHandleUnchecked<HeapObject>,
    allocator<DirectHandleUnchecked<HeapObject>>,
    VectorHeapObjectDirectHandleUnchecked,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorInstructionStream = vector_destroy_vector<
    DirectHandleUnchecked<InstructionStream>,
    allocator<DirectHandleUnchecked<InstructionStream>>,
    VectorInstructionStream,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorInterceptorInfo = vector_destroy_vector<
    DirectHandleUnchecked<InterceptorInfo>,
    allocator<DirectHandleUnchecked<InterceptorInfo>>,
    VectorInterceptorInfo,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorInternalizedString = vector_destroy_vector<
    DirectHandleUnchecked<InternalizedString>,
    allocator<DirectHandleUnchecked<InternalizedString>>,
    VectorInternalizedString,
>;

#[cfg(feature = "tests")]
pub type VectorDestroyVectorJSFunctionDirectHandleUnchecked = vector_destroy_vector<
    DirectHandleUnchecked<JSFunction>,
    allocator<DirectHandleUnchecked<JSFunction>>,
    VectorJSFunctionDirectHandleUnchecked,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorJSMessageObject = vector_destroy_vector<
    DirectHandleUnchecked<JSMessageObject>,
    allocator<DirectHandleUnchecked<JSMessageObject>>,
    VectorJSMessageObject,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorJSObjectDirectHandleUnchecked = vector_destroy_vector<
    DirectHandleUnchecked<JSObject>,
    allocator<DirectHandleUnchecked<JSObject>>,
    VectorJSObjectDirectHandleUnchecked,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorJSPromise = vector_destroy_vector<
    DirectHandleUnchecked<JSPromise>,
    allocator<DirectHandleUnchecked<JSPromise>>,
    VectorJSPromise,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorJSReceiver = vector_destroy_vector<
    DirectHandleUnchecked<JSReceiver>,
    allocator<DirectHandleUnchecked<JSReceiver>>,
    VectorJSReceiver,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorMapDirectHandleUnchecked = vector_destroy_vector<
    DirectHandleUnchecked<Map>,
    allocator<DirectHandleUnchecked<Map>>,
    VectorMapDirectHandleUnchecked,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorObjectDirectHandleUnchecked = vector_destroy_vector<
    DirectHandleUnchecked<Object>,
    allocator<DirectHandleUnchecked<Object>>,
    VectorObjectDirectHandleUnchecked,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorScriptDirectHandleUnchecked = vector_destroy_vector<
    DirectHandleUnchecked<script::Script>,
    allocator<DirectHandleUnchecked<script::Script>>,
    VectorScriptDirectHandleUnchecked,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorSourceTextModule = vector_destroy_vector<
    DirectHandleUnchecked<SourceTextModule>,
    allocator<DirectHandleUnchecked<SourceTextModule>>,
    VectorSourceTextModule,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorStringDirectHandleUnchecked = vector_destroy_vector<
    DirectHandleUnchecked<crate::src::objects::string::String>,
    allocator<DirectHandleUnchecked<crate::src::objects::string::String>>,
    VectorStringDirectHandleUnchecked,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorWasmModuleObjectDirectHandleUnchecked = vector_destroy_vector<
    DirectHandleUnchecked<wasm_objects::WasmModuleObject>,
    allocator<DirectHandleUnchecked<wasm_objects::WasmModuleObject>>,
    VectorWasmModuleObjectDirectHandleUnchecked,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorWasmTagObject = vector_destroy_vector<
    DirectHandleUnchecked<WasmTagObject>,
    allocator<DirectHandleUnchecked<WasmTagObject>>,
    VectorWasmTagObject,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorElementsKind =
    vector_destroy_vector<ElementsKind, allocator<ElementsKind>, vector<ElementsKind, allocator<ElementsKind>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorBuiltinLookupEntry = vector_destroy_vector<
    BuiltinLookupEntry,
    allocator<BuiltinLookupEntry>,
    vector<BuiltinLookupEntry, allocator<BuiltinLookupEntry>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorLayoutDescription = vector_destroy_vector<
    LayoutDescription,
    allocator<LayoutDescription>,
    vector<LayoutDescription, allocator<LayoutDescription>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorEmbedderGraphImplEdge = vector_destroy_vector<
    EmbedderGraphImplEdge,
    allocator<EmbedderGraphImplEdge>,
    vector<EmbedderGraphImplEdge, allocator<EmbedderGraphImplEdge>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorEntrySourceLocation = vector_destroy_vector<
    EntrySourceLocation,
    allocator<EntrySourceLocation>,
    vector<EntrySourceLocation, allocator<EntrySourceLocation>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorExternalPointerSlot = vector_destroy_vector<
    ExternalPointerSlot,
    allocator<ExternalPointerSlot>,
    vector<ExternalPointerSlot, allocator<ExternalPointerSlot>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorFeedbackSlot =
    vector_destroy_vector<FeedbackSlot, allocator<FeedbackSlot>, vector<FeedbackSlot, allocator<FeedbackSlot>>>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type VectorDestroyVectorFlagPtr =
    vector_destroy_vector<*mut Flag, allocator<*mut Flag>, vector<*mut Flag, allocator<*mut Flag>>>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type VectorDestroyVectorFlag = vector_destroy_vector<Flag, allocator<Flag>, vector<Flag, allocator<Flag>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorFlagAndName =
    vector_destroy_vector<FlagAndName, allocator<FlagAndName>, vector<FlagAndName, allocator<FlagAndName>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorFloat32 =
    vector_destroy_vector<Float32, allocator<Float32>, vector<Float32, allocator<Float32>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorFunctionLiteral = vector_destroy_vector<
    *mut FunctionLiteral,
    allocator<*mut FunctionLiteral>,
    vector<*mut FunctionLiteral, allocator<*mut FunctionLiteral>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorCallbackData = vector_destroy_vector<
    GCCallbacksCallbackData,
    allocator<GCCallbacksCallbackData>,
    vector<GCCallbacksCallbackData, allocator<GCCallbacksCallbackData>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorCallbackData_2 = vector_destroy_vector<
    GCCallbacksInSafepointCallbackData,
    allocator<GCCallbacksInSafepointCallbackData>,
    vector<GCCallbacksInSafepointCallbackData, allocator<GCCallbacksInSafepointCallbackData>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorGlobalHandlesNodeAllocator = vector_destroy_vector<
    *mut GlobalHandlesNode,
    allocator<*mut GlobalHandlesNode>,
    vector<*mut GlobalHandlesNode, allocator<*mut GlobalHandlesNode>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorPendingPhantomCallback = vector_destroy_vector<
    PendingPhantomCallback,
    allocator<PendingPhantomCallback>,
    vector<PendingPhantomCallback, allocator<PendingPhantomCallback>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorBytecodeArray =
    vector_destroy_vector<Handle<BytecodeArray>, allocator<Handle<BytecodeArray>>, VectorBytecodeArray>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorCode = vector_destroy_vector<Handle<Code>, allocator<Handle<Code>>, VectorCode>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorFixedArrayHandle =
    vector_destroy_vector<Handle<FixedArray>, allocator<Handle<FixedArray>>, VectorFixedArrayHandle>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorHeapNumberHandle =
    vector_destroy_vector<Handle<HeapNumber>, allocator<Handle<HeapNumber>>, VectorHeapNumberHandle>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorHeapObjectHandle =
    vector_destroy_vector<Handle<HeapObject>, allocator<Handle<HeapObject>>, VectorHeapObjectHandle>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorJSArray = vector_destroy_vector<Handle<JSArray>, allocator<Handle<JSArray>>, VectorJSArray>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorJSFunctionHandle =
    vector_destroy_vector<Handle<JSFunction>, allocator<Handle<JSFunction>>, VectorJSFunctionHandle>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorJSObjectHandle =
    vector_destroy_vector<Handle<JSObject>, allocator<Handle<JSObject>>, VectorJSObjectHandle>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorJSTypedArray =
    vector_destroy_vector<Handle<JSTypedArray>, allocator<Handle<JSTypedArray>>, VectorJSTypedArray>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorMapHandle = vector_destroy_vector<Handle<Map>, allocator<Handle<Map>>, VectorMapHandle>;

#[cfg(feature = "tests")]
pub type VectorDestroyVectorNameHandle = vector_destroy_vector<Handle<Name>, allocator<Handle<Name>>, VectorNameHandle>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorNativeContext =
    vector_destroy_vector<Handle<NativeContext>, allocator<Handle<NativeContext>>, VectorNativeContext>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorObjectHandle =
    vector_destroy_vector<Handle<Object>, allocator<Handle<Object>>, VectorObjectHandle>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorPrototypeInfo =
    vector_destroy_vector<Handle<PrototypeInfo>, allocator<Handle<PrototypeInfo>>, VectorPrototypeInfo>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorScopeInfo =
    vector_destroy_vector<Handle<ScopeInfo>, allocator<Handle<ScopeInfo>>, VectorScopeInfo>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorScriptHandle =
    vector_destroy_vector<Handle<script::Script>, allocator<Handle<script::Script>>, VectorScriptHandle>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorSharedFunctionInfoHandle = vector_destroy_vector<
    Handle<SharedFunctionInfo>,
    allocator<Handle<SharedFunctionInfo>>,
    VectorSharedFunctionInfoHandle,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorStringHandle = vector_destroy_vector<
    Handle<crate::src::objects::string::String>,
    allocator<Handle<crate::src::objects::string::String>>,
    VectorStringHandle,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorJSObjectUnion =
    vector_destroy_vector<Handle<UnionCppGCManagedBase>, allocator<Handle<UnionCppGCManagedBase>>, VectorJSObjectUnion>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorWasmExportedFunction = vector_destroy_vector<
    Handle<WasmExportedFunction>,
    allocator<Handle<WasmExportedFunction>>,
    VectorWasmExportedFunction,
>;

#[cfg(feature = "tests")]
pub type VectorDestroyVectorHeapEntry =
    vector_destroy_vector<*mut HeapEntry, allocator<*mut HeapEntry>, vector<*mut HeapEntry, allocator<*mut HeapEntry>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorHeapGraphEdge_2 = vector_destroy_vector<
    *mut HeapGraphEdge,
    allocator<*mut HeapGraphEdge>,
    vector<*mut HeapGraphEdge, allocator<*mut HeapGraphEdge>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorHeapObjectAllocationTracker = vector_destroy_vector<
    *mut HeapObjectAllocationTracker,
    allocator<*mut HeapObjectAllocationTracker>,
    vector<*mut HeapObjectAllocationTracker, allocator<*mut HeapObjectAllocationTracker>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorEntryInfo =
    vector_destroy_vector<EntryInfo, allocator<EntryInfo>, vector<EntryInfo, allocator<EntryInfo>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorTimeInterval =
    vector_destroy_vector<TimeInterval, allocator<TimeInterval>, vector<TimeInterval, allocator<TimeInterval>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorICInfo =
    vector_destroy_vector<ICInfo, allocator<ICInfo>, vector<ICInfo, allocator<ICInfo>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorIsCompiledScope = vector_destroy_vector<
    IsCompiledScope,
    allocator<IsCompiledScope>,
    vector<IsCompiledScope, allocator<IsCompiledScope>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorIsolate_2 =
    vector_destroy_vector<*mut Isolate, allocator<*mut Isolate>, vector<*mut Isolate, allocator<*mut Isolate>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorJsonContinuation =
    vector_destroy_vector<JsonContinuation<u8>, allocator<JsonContinuation<u8>>, VectorJsonContinuation>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorJsonContinuation_2 =
    vector_destroy_vector<JsonContinuation<u16>, allocator<JsonContinuation<u16>>, VectorJsonContinuation_2>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorJumpInfo =
    vector_destroy_vector<JumpInfo, allocator<JumpInfo>, vector<JumpInfo, allocator<JumpInfo>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorJumpTableInfoEntry = vector_destroy_vector<
    JumpTableInfoEntry,
    allocator<JumpTableInfoEntry>,
    vector<JumpTableInfoEntry, allocator<JumpTableInfoEntry>>,
>;

#[cfg(feature = "mksnapshot")]
pub type VectorDestroyVectorLabelInfo =
    vector_destroy_vector<LabelInfo, allocator<LabelInfo>, vector<LabelInfo, allocator<LabelInfo>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorLargePage =
    vector_destroy_vector<*mut LargePage, allocator<*mut LargePage>, vector<*mut LargePage, allocator<*mut LargePage>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorLazyCompileDispatcherJob = vector_destroy_vector<
    *mut LazyCompileDispatcherJob,
    allocator<*mut LazyCompileDispatcherJob>,
    vector<*mut LazyCompileDispatcherJob, allocator<*mut LazyCompileDispatcherJob>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorArray =
    vector_destroy_vector<LocalUnchecked<Array>, allocator<LocalUnchecked<Array>>, VectorArray>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorContextLocalUnchecked =
    vector_destroy_vector<LocalUnchecked<Context>, allocator<LocalUnchecked<Context>>, VectorContextLocalUnchecked>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorFixedArrayLocalUnchecked = vector_destroy_vector<
    LocalUnchecked<v8_data::FixedArray>,
    allocator<LocalUnchecked<v8_data::FixedArray>>,
    VectorFixedArrayLocalUnchecked,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorMessage =
    vector_destroy_vector<LocalUnchecked<Message>, allocator<LocalUnchecked<Message>>, VectorMessage>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorModuleLocalUnchecked =
    vector_destroy_vector<LocalUnchecked<Module>, allocator<LocalUnchecked<Module>>, VectorModuleLocalUnchecked>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorNameLocalUnchecked = vector_destroy_vector<
    LocalUnchecked<v8_primitive::Name>,
    allocator<LocalUnchecked<v8_primitive::Name>>,
    VectorNameLocalUnchecked,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorObjectLocalUnchecked = vector_destroy_vector<
    LocalUnchecked<v8_object::Object>,
    allocator<LocalUnchecked<v8_object::Object>>,
    VectorObjectLocalUnchecked,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorValueLocalUnchecked = vector_destroy_vector<
    LocalUnchecked<v8_value::Value>,
    allocator<LocalUnchecked<v8_value::Value>>,
    VectorValueLocalUnchecked,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorLogEventListener = vector_destroy_vector<
    *mut LogEventListener,
    allocator<*mut LogEventListener>,
    vector<*mut LogEventListener, allocator<*mut LogEventListener>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorMachineRepresentation = vector_destroy_vector<
    MachineRepresentation,
    allocator<MachineRepresentation>,
    vector<MachineRepresentation, allocator<MachineRepresentation>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorMachineType =
    vector_destroy_vector<MachineType, allocator<MachineType>, vector<MachineType, allocator<MachineType>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorPooledVirtualMemory = vector_destroy_vector<
    PooledVirtualMemory,
    allocator<PooledVirtualMemory>,
    vector<PooledVirtualMemory, allocator<PooledVirtualMemory>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorMicrotaskQueueTestConfig = vector_destroy_vector<
    MicrotaskQueueTestConfig,
    allocator<MicrotaskQueueTestConfig>,
    vector<MicrotaskQueueTestConfig, allocator<MicrotaskQueueTestConfig>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorMigrationObserver = vector_destroy_vector<
    *mut MigrationObserver,
    allocator<*mut MigrationObserver>,
    vector<*mut MigrationObserver, allocator<*mut MigrationObserver>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorMutablePage = vector_destroy_vector<
    *mut MutablePage,
    allocator<*mut MutablePage>,
    vector<*mut MutablePage, allocator<*mut MutablePage>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorNormalPage_2 = vector_destroy_vector<
    *mut NormalPage,
    allocator<*mut NormalPage>,
    vector<*mut NormalPage, allocator<*mut NormalPage>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorNumberFormatSpan = vector_destroy_vector<
    NumberFormatSpan,
    allocator<NumberFormatSpan>,
    vector<NumberFormatSpan, allocator<NumberFormatSpan>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorObjectData = vector_destroy_vector<
    ObjectStatsObjectData,
    allocator<ObjectStatsObjectData>,
    vector<ObjectStatsObjectData, allocator<ObjectStatsObjectData>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorInlinedFunctionHolder = vector_destroy_vector<
    InlinedFunctionHolder,
    allocator<InlinedFunctionHolder>,
    vector<InlinedFunctionHolder, allocator<InlinedFunctionHolder>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorParkedThread = vector_destroy_vector<
    *mut ParkedThread,
    allocator<*mut ParkedThread>,
    vector<*mut ParkedThread, allocator<*mut ParkedThread>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorDeclarationParsingResultDeclaration = vector_destroy_vector<
    DeclarationParsingResultDeclaration<Parser, *mut ast::Expression>,
    allocator<DeclarationParsingResultDeclaration<Parser, *mut ast::Expression>>,
    VectorDeclarationParsingResultDeclaration,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorDeclarationParsingResultDeclaration_2 = vector_destroy_vector<
    DeclarationParsingResultDeclaration<PreParser>,
    allocator<DeclarationParsingResultDeclaration<PreParser>>,
    VectorDeclarationParsingResultDeclaration_2,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorPerClientSafepointData = vector_destroy_vector<
    PerClientSafepointData,
    allocator<PerClientSafepointData>,
    vector<PerClientSafepointData, allocator<PerClientSafepointData>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorPooledPage =
    vector_destroy_vector<PooledPage, allocator<PooledPage>, vector<PooledPage, allocator<PooledPage>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorPosition =
    vector_destroy_vector<Position, allocator<Position>, vector<Position, allocator<Position>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorPositionTableEntry = vector_destroy_vector<
    PositionTableEntry,
    allocator<PositionTableEntry>,
    vector<PositionTableEntry, allocator<PositionTableEntry>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorPrivateMember =
    vector_destroy_vector<PrivateMember, allocator<PrivateMember>, vector<PrivateMember, allocator<PrivateMember>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorProfileNodePtr_2 = vector_destroy_vector<
    *mut profile_generator::ProfileNode,
    allocator<*mut profile_generator::ProfileNode>,
    vector<*mut profile_generator::ProfileNode, allocator<*mut profile_generator::ProfileNode>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorPropertyDescriptorAllocator = vector_destroy_vector<
    property_descriptor::PropertyDescriptor,
    allocator<property_descriptor::PropertyDescriptor>,
    vector<property_descriptor::PropertyDescriptor, allocator<property_descriptor::PropertyDescriptor>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorPropertyDetails = vector_destroy_vector<
    PropertyDetails,
    allocator<PropertyDetails>,
    vector<PropertyDetails, allocator<PropertyDetails>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorExternalPointerRegistryEntry = vector_destroy_vector<
    ExternalPointerRegistryEntry,
    allocator<ExternalPointerRegistryEntry>,
    vector<ExternalPointerRegistryEntry, allocator<ExternalPointerRegistryEntry>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorTrustedPointerRegistryEntry = vector_destroy_vector<
    TrustedPointerRegistryEntry,
    allocator<TrustedPointerRegistryEntry>,
    vector<TrustedPointerRegistryEntry, allocator<TrustedPointerRegistryEntry>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorReadOnlyPage = vector_destroy_vector<
    *mut ReadOnlyPage,
    allocator<*mut ReadOnlyPage>,
    vector<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>>,
>;

#[cfg(feature = "cctest")]
pub type VectorDestroyVectorSymbolVectorElem = vector_destroy_vector<
    SymbolVectorElem,
    allocator<SymbolVectorElem>,
    vector<SymbolVectorElem, allocator<SymbolVectorElem>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorRegister =
    vector_destroy_vector<Register, allocator<Register>, vector<Register, allocator<Register>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorRunningThread = vector_destroy_vector<
    *mut RunningThread,
    allocator<*mut RunningThread>,
    vector<*mut RunningThread, allocator<*mut RunningThread>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorFunctionId =
    vector_destroy_vector<FunctionId, allocator<FunctionId>, vector<FunctionId, allocator<FunctionId>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorScopePtr_2 = vector_destroy_vector<
    *mut scopes::Scope,
    allocator<*mut scopes::Scope>,
    vector<*mut scopes::Scope, allocator<*mut scopes::Scope>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorSegment =
    vector_destroy_vector<*mut Segment, allocator<*mut Segment>, vector<*mut Segment, allocator<*mut Segment>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorSegmentedTableSegment = vector_destroy_vector<
    SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>,
    allocator<SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>>,
    VectorSegmentedTableSegment,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorSegmentedTableSegment_2 = vector_destroy_vector<
    SegmentedTableSegment<ExternalPointerTableEntry, 536870912>,
    allocator<SegmentedTableSegment<ExternalPointerTableEntry, 536870912>>,
    VectorSegmentedTableSegment_2,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorSegmentedTableSegment_3 = vector_destroy_vector<
    SegmentedTableSegment<JSDispatchEntry, 536870912>,
    allocator<SegmentedTableSegment<JSDispatchEntry, 536870912>>,
    VectorSegmentedTableSegment_3,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorSegmentedTableSegment_4 = vector_destroy_vector<
    SegmentedTableSegment<TrustedPointerTableEntry, 67108864>,
    allocator<SegmentedTableSegment<TrustedPointerTableEntry, 67108864>>,
    VectorSegmentedTableSegment_4,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorSegmentBase = vector_destroy_vector<
    SegmentedTableBaseSegmentBase,
    allocator<SegmentedTableBaseSegmentBase>,
    vector<SegmentedTableBaseSegmentBase, allocator<SegmentedTableBaseSegmentBase>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorSegmentsIteratorStream = vector_destroy_vector<
    SegmentsIteratorStream,
    allocator<SegmentsIteratorStream>,
    vector<SegmentsIteratorStream, allocator<SegmentsIteratorStream>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorSerializeEmbedderFieldsCallback = vector_destroy_vector<
    SerializeEmbedderFieldsCallback,
    allocator<SerializeEmbedderFieldsCallback>,
    vector<SerializeEmbedderFieldsCallback, allocator<SerializeEmbedderFieldsCallback>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorBackrefLocation = vector_destroy_vector<
    BackrefLocation,
    allocator<BackrefLocation>,
    vector<BackrefLocation, allocator<BackrefLocation>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorSimd128 =
    vector_destroy_vector<Simd128, allocator<Simd128>, vector<Simd128, allocator<Simd128>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorSerializableContext = vector_destroy_vector<
    SerializableContext,
    allocator<SerializableContext>,
    vector<SerializableContext, allocator<SerializableContext>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorSnapshotData = vector_destroy_vector<
    *mut SnapshotData,
    allocator<*mut SnapshotData>,
    vector<*mut SnapshotData, allocator<*mut SnapshotData>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorSourcePositionInfo = vector_destroy_vector<
    SourcePositionInfo,
    allocator<SourcePositionInfo>,
    vector<SourcePositionInfo, allocator<SourcePositionInfo>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorSourcePositionTuple = vector_destroy_vector<
    SourcePositionTuple,
    allocator<SourcePositionTuple>,
    vector<SourcePositionTuple, allocator<SourcePositionTuple>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorSourceScopeInfo = vector_destroy_vector<
    SourceScopeInfo,
    allocator<SourceScopeInfo>,
    vector<SourceScopeInfo, allocator<SourceScopeInfo>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorSourceScopeUse =
    vector_destroy_vector<SourceScopeUse, allocator<SourceScopeUse>, vector<SourceScopeUse, allocator<SourceScopeUse>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorConcurrentMajorSweeper = vector_destroy_vector<
    ConcurrentMajorSweeper,
    allocator<ConcurrentMajorSweeper>,
    vector<ConcurrentMajorSweeper, allocator<ConcurrentMajorSweeper>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorConcurrentMinorSweeper = vector_destroy_vector<
    ConcurrentMinorSweeper,
    allocator<ConcurrentMinorSweeper>,
    vector<ConcurrentMinorSweeper, allocator<ConcurrentMinorSweeper>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorContextTagged =
    vector_destroy_vector<Tagged<contexts::Context>, allocator<Tagged<contexts::Context>>, VectorContextTagged>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorFixedArrayTagged =
    vector_destroy_vector<Tagged<FixedArray>, allocator<Tagged<FixedArray>>, VectorFixedArrayTagged>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorHeapObjectTagged = vector_destroy_vector<
    TaggedHeapObject,
    allocator<TaggedHeapObject>,
    vector<TaggedHeapObject, allocator<TaggedHeapObject>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorObjectTagged =
    vector_destroy_vector<TaggedObject, allocator<TaggedObject>, vector<TaggedObject, allocator<TaggedObject>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorSharedFunctionInfoTagged = vector_destroy_vector<
    Tagged<SharedFunctionInfo>,
    allocator<Tagged<SharedFunctionInfo>>,
    VectorSharedFunctionInfoTagged,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorWeakArrayList =
    vector_destroy_vector<Tagged<WeakArrayList>, allocator<Tagged<WeakArrayList>>, VectorWeakArrayList>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorTaggedImpl = vector_destroy_vector<
    TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>,
    allocator<TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>>,
    VectorTaggedImpl,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorTokenValue =
    vector_destroy_vector<TokenValue, allocator<TokenValue>, vector<TokenValue, allocator<TokenValue>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorTracedNodeBlock = vector_destroy_vector<
    *mut TracedNodeBlock,
    allocator<*mut TracedNodeBlock>,
    vector<*mut TracedNodeBlock, allocator<*mut TracedNodeBlock>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorTranslatedFrameIterator = vector_destroy_vector<
    TranslatedFrameIterator,
    allocator<TranslatedFrameIterator>,
    vector<TranslatedFrameIterator, allocator<TranslatedFrameIterator>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorObjectPosition =
    vector_destroy_vector<ObjectPosition, allocator<ObjectPosition>, vector<ObjectPosition, allocator<ObjectPosition>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorTrustedPointerTableEntry = vector_destroy_vector<
    *mut TrustedPointerTableEntry,
    allocator<*mut TrustedPointerTableEntry>,
    vector<*mut TrustedPointerTableEntry, allocator<*mut TrustedPointerTableEntry>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorTypedSlot =
    vector_destroy_vector<TypedSlot, allocator<TypedSlot>, vector<TypedSlot, allocator<TypedSlot>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorUtf8ExternalStreamingStreamChunk = vector_destroy_vector<
    Utf8ExternalStreamingStreamChunk,
    allocator<Utf8ExternalStreamingStreamChunk>,
    vector<Utf8ExternalStreamingStreamChunk, allocator<Utf8ExternalStreamingStreamChunk>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorVariableAllocator_2 =
    vector_destroy_vector<*mut Variable, allocator<*mut Variable>, vector<*mut Variable, allocator<*mut Variable>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorVirtualMemory =
    vector_destroy_vector<VirtualMemory, allocator<VirtualMemory>, vector<VirtualMemory, allocator<VirtualMemory>>>;

pub type VectorDestroyVectorWasmCodePointer = vector_destroy_vector<
    WasmCodePointer,
    allocator<WasmCodePointer>,
    vector<WasmCodePointer, allocator<WasmCodePointer>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorXMMRegister =
    vector_destroy_vector<XMMRegister, allocator<XMMRegister>, vector<XMMRegister, allocator<XMMRegister>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorMarkingItem =
    vector_destroy_vector<MarkingItem, allocator<MarkingItem>, vector<MarkingItem, allocator<MarkingItem>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorZone =
    vector_destroy_vector<*mut Zone, allocator<*mut Zone>, vector<*mut Zone, allocator<*mut Zone>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorBaselineCompilerTask = vector_destroy_vector<
    BaselineCompilerTask,
    allocator<BaselineCompilerTask>,
    vector<BaselineCompilerTask, allocator<BaselineCompilerTask>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorParameterType =
    vector_destroy_vector<ParameterType, allocator<ParameterType>, vector<ParameterType, allocator<ParameterType>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorAllocatedOperand = vector_destroy_vector<
    AllocatedOperand,
    allocator<AllocatedOperand>,
    vector<AllocatedOperand, allocator<AllocatedOperand>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorBasicBlockAllocator = vector_destroy_vector<
    *mut BasicBlock,
    allocator<*mut BasicBlock>,
    vector<*mut BasicBlock, allocator<*mut BasicBlock>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorCaseInfo =
    vector_destroy_vector<CaseInfo, allocator<CaseInfo>, vector<CaseInfo, allocator<CaseInfo>>>;

#[cfg(feature = "builtins")]
pub type VectorDestroyVectorCodeAssemblerLabelPtr = vector_destroy_vector<
    *mut CodeAssemblerLabel,
    allocator<*mut CodeAssemblerLabel>,
    vector<*mut CodeAssemblerLabel, allocator<*mut CodeAssemblerLabel>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorCodeAssemblerExceptionHandlerLabel = vector_destroy_vector<
    *mut CodeAssemblerExceptionHandlerLabel,
    allocator<*mut CodeAssemblerExceptionHandlerLabel>,
    vector<*mut CodeAssemblerExceptionHandlerLabel, allocator<*mut CodeAssemblerExceptionHandlerLabel>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorConstantOperand = vector_destroy_vector<
    ConstantOperand,
    allocator<ConstantOperand>,
    vector<ConstantOperand, allocator<ConstantOperand>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorEdge = vector_destroy_vector<Edge, allocator<Edge>, vector<Edge, allocator<Edge>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorElementAccess =
    vector_destroy_vector<ElementAccess, allocator<ElementAccess>, vector<ElementAccess, allocator<ElementAccess>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorFeedbackSource =
    vector_destroy_vector<FeedbackSource, allocator<FeedbackSource>, vector<FeedbackSource, allocator<FeedbackSource>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorInstructionOperand = vector_destroy_vector<
    InstructionOperand,
    allocator<InstructionOperand>,
    vector<InstructionOperand, allocator<InstructionOperand>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorBlockCompletion = vector_destroy_vector<
    BlockCompletion,
    allocator<BlockCompletion>,
    vector<BlockCompletion, allocator<BlockCompletion>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorLoopData =
    vector_destroy_vector<LoopData, allocator<LoopData>, vector<LoopData, allocator<LoopData>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorMoveOperands = vector_destroy_vector<
    *mut MoveOperands,
    allocator<*mut MoveOperands>,
    vector<*mut MoveOperands, allocator<*mut MoveOperands>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorNodeAllocator_2 =
    vector_destroy_vector<*mut Node, allocator<*mut Node>, vector<*mut Node, allocator<*mut Node>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorI32PersistentMap =
    vector_destroy_vector<PersistentMapI32<i32>, allocator<PersistentMapI32<i32>>, VectorI32PersistentMap>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorTypeAllocator = vector_destroy_vector<
    turbofan_types::Type,
    allocator<turbofan_types::Type>,
    vector<turbofan_types::Type, allocator<turbofan_types::Type>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorWriteBarrierKind = vector_destroy_vector<
    WriteBarrierKind,
    allocator<WriteBarrierKind>,
    vector<WriteBarrierKind, allocator<WriteBarrierKind>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorStatsScope = vector_destroy_vector<
    *mut StatsScope,
    allocator<*mut StatsScope>,
    vector<*mut StatsScope, allocator<*mut StatsScope>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorSharedOperator =
    vector_destroy_vector<SharedOperator, allocator<SharedOperator>, vector<SharedOperator, allocator<SharedOperator>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorSharedOperator_2 = vector_destroy_vector<
    js_operator_unittest::SharedOperator,
    allocator<js_operator_unittest::SharedOperator>,
    vector<js_operator_unittest::SharedOperator, allocator<js_operator_unittest::SharedOperator>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorPureOperator =
    vector_destroy_vector<PureOperator, allocator<PureOperator>, vector<PureOperator, allocator<PureOperator>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorBinaryOperation = vector_destroy_vector<
    BinaryOperation,
    allocator<BinaryOperation>,
    vector<BinaryOperation, allocator<BinaryOperation>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorLoadWithToInt64Extension = vector_destroy_vector<
    LoadWithToInt64Extension,
    allocator<LoadWithToInt64Extension>,
    vector<LoadWithToInt64Extension, allocator<LoadWithToInt64Extension>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorMachInst2 =
    vector_destroy_vector<MachInst2, allocator<MachInst2>, vector<MachInst2, allocator<MachInst2>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorMemoryAccess =
    vector_destroy_vector<MemoryAccess, allocator<MemoryAccess>, vector<MemoryAccess, allocator<MemoryAccess>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorAddOrSub128 =
    vector_destroy_vector<AddOrSub128, allocator<AddOrSub128>, vector<AddOrSub128, allocator<AddOrSub128>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorArchShuffle =
    vector_destroy_vector<ArchShuffle, allocator<ArchShuffle>, vector<ArchShuffle, allocator<ArchShuffle>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorBlockPtr = vector_destroy_vector<
    *mut graph::Block,
    allocator<*mut graph::Block>,
    vector<*mut graph::Block, allocator<*mut graph::Block>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorBoundedLoop =
    vector_destroy_vector<BoundedLoop, allocator<BoundedLoop>, vector<BoundedLoop, allocator<BoundedLoop>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorBoundedPartialLoop = vector_destroy_vector<
    BoundedPartialLoop,
    allocator<BoundedPartialLoop>,
    vector<BoundedPartialLoop, allocator<BoundedPartialLoop>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorFloat32Type =
    vector_destroy_vector<Float32Type, allocator<Float32Type>, vector<Float32Type, allocator<Float32Type>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorFloat64Type =
    vector_destroy_vector<Float64Type, allocator<Float64Type>, vector<Float64Type, allocator<Float64Type>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorGeneratorSplitEdge = vector_destroy_vector<
    GeneratorSplitEdge,
    allocator<GeneratorSplitEdge>,
    vector<GeneratorSplitEdge, allocator<GeneratorSplitEdge>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorOverflowBinopOp = vector_destroy_vector<
    OverflowBinopOp,
    allocator<OverflowBinopOp>,
    vector<OverflowBinopOp, allocator<OverflowBinopOp>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorShuffleWithZeroInput = vector_destroy_vector<
    ShuffleWithZeroInput,
    allocator<ShuffleWithZeroInput>,
    vector<ShuffleWithZeroInput, allocator<ShuffleWithZeroInput>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorSwizzleConstants = vector_destroy_vector<
    SwizzleConstants,
    allocator<SwizzleConstants>,
    vector<SwizzleConstants, allocator<SwizzleConstants>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorWord32Type =
    vector_destroy_vector<Word32Type, allocator<Word32Type>, vector<Word32Type, allocator<Word32Type>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorWord64Type =
    vector_destroy_vector<Word64Type, allocator<Word64Type>, vector<Word64Type, allocator<Word64Type>>>;

#[cfg(feature = "debug_helper")]
pub type VectorDestroyVectorTypedObject =
    vector_destroy_vector<TypedObject, allocator<TypedObject>, vector<TypedObject, allocator<TypedObject>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorRegisterTransfer = vector_destroy_vector<
    RegisterTransfer,
    allocator<RegisterTransfer>,
    vector<RegisterTransfer, allocator<RegisterTransfer>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorGoldenCase =
    vector_destroy_vector<GoldenCase, allocator<GoldenCase>, vector<GoldenCase, allocator<GoldenCase>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorTestCaseData =
    vector_destroy_vector<TestCaseData, allocator<TestCaseData>, vector<TestCaseData, allocator<TestCaseData>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorBasicBlockAllocator_2 = vector_destroy_vector<
    *mut maglev_basic_block::BasicBlock,
    allocator<*mut maglev_basic_block::BasicBlock>,
    vector<*mut maglev_basic_block::BasicBlock, allocator<*mut maglev_basic_block::BasicBlock>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorDeferredCodeInfo = vector_destroy_vector<
    *mut DeferredCodeInfo,
    allocator<*mut DeferredCodeInfo>,
    vector<*mut DeferredCodeInfo, allocator<*mut DeferredCodeInfo>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorEagerDeoptInfo = vector_destroy_vector<
    *mut EagerDeoptInfo,
    allocator<*mut EagerDeoptInfo>,
    vector<*mut EagerDeoptInfo, allocator<*mut EagerDeoptInfo>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorStackEntry =
    vector_destroy_vector<IteratorStackEntry<i32, i32>, allocator<IteratorStackEntry<i32, i32>>, VectorStackEntry>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorStackEntry_2 = vector_destroy_vector<
    IteratorStackEntry<*mut ValueNode, Range>,
    allocator<IteratorStackEntry<*mut ValueNode, Range>>,
    VectorStackEntry_2,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorLazyDeoptInfo = vector_destroy_vector<
    *mut LazyDeoptInfo,
    allocator<*mut LazyDeoptInfo>,
    vector<*mut LazyDeoptInfo, allocator<*mut LazyDeoptInfo>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorLoopUsedNodes =
    vector_destroy_vector<LoopUsedNodes, allocator<LoopUsedNodes>, vector<LoopUsedNodes, allocator<LoopUsedNodes>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorMaglevVariableInfo = vector_destroy_vector<
    MaglevVariableInfo,
    allocator<MaglevVariableInfo>,
    vector<MaglevVariableInfo, allocator<MaglevVariableInfo>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorNodeAllocator_3 = vector_destroy_vector<
    *mut maglev_ir::Node,
    allocator<*mut maglev_ir::Node>,
    vector<*mut maglev_ir::Node, allocator<*mut maglev_ir::Node>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorNodeBase_2 =
    vector_destroy_vector<*mut NodeBase, allocator<*mut NodeBase>, vector<*mut NodeBase, allocator<*mut NodeBase>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorSpillSlotInfo =
    vector_destroy_vector<SpillSlotInfo, allocator<SpillSlotInfo>, vector<SpillSlotInfo, allocator<SpillSlotInfo>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorSubgraphBaseVariable = vector_destroy_vector<
    *mut SubgraphBaseVariable<MaglevSubGraphBuilder, MaglevGraphBuilder>,
    allocator<*mut SubgraphBaseVariable<MaglevSubGraphBuilder, MaglevGraphBuilder>>,
    VectorSubgraphBaseVariable,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorVirtualObject_2 = vector_destroy_vector<
    *mut VirtualObject,
    allocator<*mut VirtualObject>,
    vector<*mut VirtualObject, allocator<*mut VirtualObject>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorBytecodeArgument = vector_destroy_vector<
    BytecodeArgument,
    allocator<BytecodeArgument>,
    vector<BytecodeArgument, allocator<BytecodeArgument>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorBytecodeArgumentCheck = vector_destroy_vector<
    BytecodeArgumentCheck,
    allocator<BytecodeArgumentCheck>,
    vector<BytecodeArgumentCheck, allocator<BytecodeArgumentCheck>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorBytecodeArgumentMapping = vector_destroy_vector<
    BytecodeArgumentMapping,
    allocator<BytecodeArgumentMapping>,
    vector<BytecodeArgumentMapping, allocator<BytecodeArgumentMapping>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorNodeAllocator_4 = vector_destroy_vector<
    *mut regexp_nodes::Node,
    allocator<*mut regexp_nodes::Node>,
    vector<*mut regexp_nodes::Node, allocator<*mut regexp_nodes::Node>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorInternalFieldData = vector_destroy_vector<
    *mut InternalFieldData,
    allocator<*mut InternalFieldData>,
    vector<*mut InternalFieldData, allocator<*mut InternalFieldData>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorOneByteResource = vector_destroy_vector<
    *mut OneByteResource,
    allocator<*mut OneByteResource>,
    vector<*mut OneByteResource, allocator<*mut OneByteResource>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorTwoByteResource = vector_destroy_vector<
    *mut TwoByteResource,
    allocator<*mut TwoByteResource>,
    vector<*mut TwoByteResource, allocator<*mut TwoByteResource>>,
>;

#[cfg(feature = "cctest")]
pub type VectorDestroyVectorJoinableThread = vector_destroy_vector<
    *mut JoinableThread,
    allocator<*mut JoinableThread>,
    vector<*mut JoinableThread, allocator<*mut JoinableThread>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorAnnotation =
    vector_destroy_vector<Annotation, allocator<Annotation>, vector<Annotation, allocator<Annotation>>>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorLocalLabelPtr =
    vector_destroy_vector<*mut Binding<LocalLabel>, allocator<*mut Binding<LocalLabel>>, VectorLocalLabel>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorBitField =
    vector_destroy_vector<BitField, allocator<BitField>, vector<BitField, allocator<BitField>>>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorBitFieldDeclaration = vector_destroy_vector<
    BitFieldDeclaration,
    allocator<BitFieldDeclaration>,
    vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorBlockPtr_2 = vector_destroy_vector<
    *mut cfg::Block,
    allocator<*mut cfg::Block>,
    vector<*mut cfg::Block, allocator<*mut cfg::Block>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorBuiltin =
    vector_destroy_vector<*mut Builtin, allocator<*mut Builtin>, vector<*mut Builtin, allocator<*mut Builtin>>>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorClassFieldExpression = vector_destroy_vector<
    ClassFieldExpression,
    allocator<ClassFieldExpression>,
    vector<ClassFieldExpression, allocator<ClassFieldExpression>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorConditionalAnnotation = vector_destroy_vector<
    ConditionalAnnotation,
    allocator<ConditionalAnnotation>,
    vector<ConditionalAnnotation, allocator<ConditionalAnnotation>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorDeclarablePtr = vector_destroy_vector<
    *mut Declarable,
    allocator<*mut Declarable>,
    vector<*mut Declarable, allocator<*mut Declarable>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorDeclarationAllocator = vector_destroy_vector<
    *mut Declaration,
    allocator<*mut Declaration>,
    vector<*mut Declaration, allocator<*mut Declaration>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorDefinitionLocation = vector_destroy_vector<
    DefinitionLocation,
    allocator<DefinitionLocation>,
    vector<DefinitionLocation, allocator<DefinitionLocation>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorEnumDescription = vector_destroy_vector<
    EnumDescription,
    allocator<EnumDescription>,
    vector<EnumDescription, allocator<EnumDescription>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorEnumDescriptionEntry = vector_destroy_vector<
    EnumDescriptionEntry,
    allocator<EnumDescriptionEntry>,
    vector<EnumDescriptionEntry, allocator<EnumDescriptionEntry>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorEnumEntry =
    vector_destroy_vector<EnumEntry, allocator<EnumEntry>, vector<EnumEntry, allocator<EnumEntry>>>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorExpressionAllocator_2 = vector_destroy_vector<
    *mut crate::src::torque::ast::Expression,
    allocator<*mut crate::src::torque::ast::Expression>,
    vector<*mut crate::src::torque::ast::Expression, allocator<*mut crate::src::torque::ast::Expression>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorField = vector_destroy_vector<Field, allocator<Field>, vector<Field, allocator<Field>>>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorGenericCallableAllocator = vector_destroy_vector<
    *mut GenericCallable,
    allocator<*mut GenericCallable>,
    vector<*mut GenericCallable, allocator<*mut GenericCallable>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorGenericType = vector_destroy_vector<
    *mut GenericType,
    allocator<*mut GenericType>,
    vector<*mut GenericType, allocator<*mut GenericType>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorKytheInlineMetadata = vector_destroy_vector<
    KytheInlineMetadata,
    allocator<KytheInlineMetadata>,
    vector<KytheInlineMetadata, allocator<KytheInlineMetadata>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorInstruction =
    vector_destroy_vector<Instruction, allocator<Instruction>, vector<Instruction, allocator<Instruction>>>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorItemAllocator = vector_destroy_vector<Item, allocator<Item>, vector<Item, allocator<Item>>>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorMacro =
    vector_destroy_vector<*mut Macro, allocator<*mut Macro>, vector<*mut Macro, allocator<*mut Macro>>>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorMatchedInput =
    vector_destroy_vector<MatchedInput, allocator<MatchedInput>, vector<MatchedInput, allocator<MatchedInput>>>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorMethod =
    vector_destroy_vector<*mut Method, allocator<*mut Method>, vector<*mut Method, allocator<*mut Method>>>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorNameAndExpression = vector_destroy_vector<
    NameAndExpression,
    allocator<NameAndExpression>,
    vector<NameAndExpression, allocator<NameAndExpression>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorNameAndTypeExpression = vector_destroy_vector<
    NameAndTypeExpression,
    allocator<NameAndTypeExpression>,
    vector<NameAndTypeExpression, allocator<NameAndTypeExpression>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorNamespacePtr =
    vector_destroy_vector<*mut Namespace, allocator<*mut Namespace>, vector<*mut Namespace, allocator<*mut Namespace>>>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorObjectSlotKind =
    vector_destroy_vector<ObjectSlotKind, allocator<ObjectSlotKind>, vector<ObjectSlotKind, allocator<ObjectSlotKind>>>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorParseResult =
    vector_destroy_vector<ParseResult, allocator<ParseResult>, vector<ParseResult, allocator<ParseResult>>>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorRuntimeFunction = vector_destroy_vector<
    *mut RuntimeFunction,
    allocator<*mut RuntimeFunction>,
    vector<*mut RuntimeFunction, allocator<*mut RuntimeFunction>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorSignature =
    vector_destroy_vector<Signature, allocator<Signature>, vector<Signature, allocator<Signature>>>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorSourceId =
    vector_destroy_vector<SourceId, allocator<SourceId>, vector<SourceId, allocator<SourceId>>>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorSourcePositionAllocator =
    vector_destroy_vector<SourcePosition, allocator<SourcePosition>, vector<SourcePosition, allocator<SourcePosition>>>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorStatement_2 = vector_destroy_vector<
    *mut crate::src::torque::ast::Statement,
    allocator<*mut crate::src::torque::ast::Statement>,
    vector<*mut crate::src::torque::ast::Statement, allocator<*mut crate::src::torque::ast::Statement>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorStructFieldExpression = vector_destroy_vector<
    StructFieldExpression,
    allocator<StructFieldExpression>,
    vector<StructFieldExpression, allocator<StructFieldExpression>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorSymbolPtr =
    vector_destroy_vector<*mut Symbol, allocator<*mut Symbol>, vector<*mut Symbol, allocator<*mut Symbol>>>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorTorqueMessage =
    vector_destroy_vector<TorqueMessage, allocator<TorqueMessage>, vector<TorqueMessage, allocator<TorqueMessage>>>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorTryHandler = vector_destroy_vector<
    *mut TryHandler,
    allocator<*mut TryHandler>,
    vector<*mut TryHandler, allocator<*mut TryHandler>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorTypeAlias =
    vector_destroy_vector<*mut TypeAlias, allocator<*mut TypeAlias>, vector<*mut TypeAlias, allocator<*mut TypeAlias>>>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorTypeChecker =
    vector_destroy_vector<TypeChecker, allocator<TypeChecker>, vector<TypeChecker, allocator<TypeChecker>>>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorTypeConstraint =
    vector_destroy_vector<TypeConstraint, allocator<TypeConstraint>, vector<TypeConstraint, allocator<TypeConstraint>>>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorTypeExpression = vector_destroy_vector<
    *mut TypeExpression,
    allocator<*mut TypeExpression>,
    vector<*mut TypeExpression, allocator<*mut TypeExpression>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorTypeswitchCase =
    vector_destroy_vector<TypeswitchCase, allocator<TypeswitchCase>, vector<TypeswitchCase, allocator<TypeswitchCase>>>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorValuePtr = vector_destroy_vector<
    *mut declarable::Value,
    allocator<*mut declarable::Value>,
    vector<*mut declarable::Value, allocator<*mut declarable::Value>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorVisitResult =
    vector_destroy_vector<VisitResult, allocator<VisitResult>, vector<VisitResult, allocator<VisitResult>>>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorFunctionParameter = vector_destroy_vector<
    FunctionParameter,
    allocator<FunctionParameter>,
    vector<FunctionParameter, allocator<FunctionParameter>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorDestroyVectorTemplateParameter = vector_destroy_vector<
    TemplateParameter,
    allocator<TemplateParameter>,
    vector<TemplateParameter, allocator<TemplateParameter>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorBreakPoint = vector_destroy_vector<
    BreakHandlerBreakPoint,
    allocator<BreakHandlerBreakPoint>,
    vector<BreakHandlerBreakPoint, allocator<BreakHandlerBreakPoint>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorBreakpointValues = vector_destroy_vector<
    BreakpointValues,
    allocator<BreakpointValues>,
    vector<BreakpointValues, allocator<BreakpointValues>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorBigUnit =
    vector_destroy_vector<BigUnit, allocator<BigUnit>, vector<BigUnit, allocator<BigUnit>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorNonblockingPriorityUnit = vector_destroy_vector<
    NonblockingPriorityUnit,
    allocator<NonblockingPriorityUnit>,
    vector<NonblockingPriorityUnit, allocator<NonblockingPriorityUnit>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorEntryBuilder = vector_destroy_vector<
    DebugSideTableBuilderEntryBuilder,
    allocator<DebugSideTableBuilderEntryBuilder>,
    vector<DebugSideTableBuilderEntryBuilder, allocator<DebugSideTableBuilderEntryBuilder>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorDebugSideTableEntry = vector_destroy_vector<
    DebugSideTableEntry,
    allocator<DebugSideTableEntry>,
    vector<DebugSideTableEntry, allocator<DebugSideTableEntry>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorWeakScriptHandle = vector_destroy_vector<
    WeakScriptHandle,
    allocator<WeakScriptHandle>,
    vector<WeakScriptHandle, allocator<WeakScriptHandle>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorNameMap =
    vector_destroy_vector<NameMap, allocator<NameMap>, vector<NameMap, allocator<NameMap>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorAddressType =
    vector_destroy_vector<AddressType, allocator<AddressType>, vector<AddressType, allocator<AddressType>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorCanonicalTypeIndex = vector_destroy_vector<
    CanonicalTypeIndex,
    allocator<CanonicalTypeIndex>,
    vector<CanonicalTypeIndex, allocator<CanonicalTypeIndex>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorCompileType =
    vector_destroy_vector<CompileType, allocator<CompileType>, vector<CompileType, allocator<CompileType>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorCustomSectionOffset = vector_destroy_vector<
    CustomSectionOffset,
    allocator<CustomSectionOffset>,
    vector<CustomSectionOffset, allocator<CustomSectionOffset>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorCachedDebuggingCode = vector_destroy_vector<
    CachedDebuggingCode,
    allocator<CachedDebuggingCode>,
    vector<CachedDebuggingCode, allocator<CachedDebuggingCode>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorDebugSideTableEntry_2 = vector_destroy_vector<
    wasm_debug::DebugSideTableEntry,
    allocator<wasm_debug::DebugSideTableEntry>,
    vector<wasm_debug::DebugSideTableEntry, allocator<wasm_debug::DebugSideTableEntry>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorEntryValue =
    vector_destroy_vector<EntryValue, allocator<EntryValue>, vector<EntryValue, allocator<EntryValue>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorDeserializationUnit = vector_destroy_vector<
    DeserializationUnit,
    allocator<DeserializationUnit>,
    vector<DeserializationUnit, allocator<DeserializationUnit>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorFuzzBinopOpAllocator =
    vector_destroy_vector<FuzzBinopOp, allocator<FuzzBinopOp>, vector<FuzzBinopOp, allocator<FuzzBinopOp>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorFuzzExtMulPairwiseTree = vector_destroy_vector<
    FuzzExtMulPairwiseTree,
    allocator<FuzzExtMulPairwiseTree>,
    vector<FuzzExtMulPairwiseTree, allocator<FuzzExtMulPairwiseTree>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorInliningTree = vector_destroy_vector<
    *mut InliningTree,
    allocator<*mut InliningTree>,
    vector<*mut InliningTree, allocator<*mut InliningTree>>,
>;

#[cfg(feature = "testing")]
pub type VectorDestroyVectorInstructionStatisticsEntry = vector_destroy_vector<
    InstructionStatisticsEntry,
    allocator<InstructionStatisticsEntry>,
    vector<InstructionStatisticsEntry, allocator<InstructionStatisticsEntry>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorLabelInfo_2 = vector_destroy_vector<
    string_builder_multiline::LabelInfo,
    allocator<string_builder_multiline::LabelInfo>,
    vector<string_builder_multiline::LabelInfo, allocator<string_builder_multiline::LabelInfo>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorLiftoffVarState = vector_destroy_vector<
    LiftoffVarState,
    allocator<LiftoffVarState>,
    vector<LiftoffVarState, allocator<LiftoffVarState>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorModuleTypeIndex = vector_destroy_vector<
    ModuleTypeIndex,
    allocator<ModuleTypeIndex>,
    vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorMultiLineStringBuilderLine = vector_destroy_vector<
    MultiLineStringBuilderLine,
    allocator<MultiLineStringBuilderLine>,
    vector<MultiLineStringBuilderLine, allocator<MultiLineStringBuilderLine>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorCodeSpaceData =
    vector_destroy_vector<CodeSpaceData, allocator<CodeSpaceData>, vector<CodeSpaceData, allocator<CodeSpaceData>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorNullability =
    vector_destroy_vector<Nullability, allocator<Nullability>, vector<Nullability, allocator<Nullability>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorRecGroup = vector_destroy_vector<
    OffsetsProviderRecGroup,
    allocator<OffsetsProviderRecGroup>,
    vector<OffsetsProviderRecGroup, allocator<OffsetsProviderRecGroup>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorRefTypeKind =
    vector_destroy_vector<RefTypeKind, allocator<RefTypeKind>, vector<RefTypeKind, allocator<RefTypeKind>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorTrapHandlerStyle = vector_destroy_vector<
    TrapHandlerStyle,
    allocator<TrapHandlerStyle>,
    vector<TrapHandlerStyle, allocator<TrapHandlerStyle>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorTypeDefinition =
    vector_destroy_vector<TypeDefinition, allocator<TypeDefinition>, vector<TypeDefinition, allocator<TypeDefinition>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorUnpublishedWasmCode = vector_destroy_vector<
    UnpublishedWasmCode,
    allocator<UnpublishedWasmCode>,
    vector<UnpublishedWasmCode, allocator<UnpublishedWasmCode>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorValueTypeAllocator =
    vector_destroy_vector<ValueType, allocator<ValueType>, vector<ValueType, allocator<ValueType>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorWasmCodePtr =
    vector_destroy_vector<*mut WasmCode, allocator<*mut WasmCode>, vector<*mut WasmCode, allocator<*mut WasmCode>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorWasmCodeRange =
    vector_destroy_vector<WasmCodeRange, allocator<WasmCodeRange>, vector<WasmCodeRange, allocator<WasmCodeRange>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorWasmCompilationResult = vector_destroy_vector<
    WasmCompilationResult,
    allocator<WasmCompilationResult>,
    vector<WasmCompilationResult, allocator<WasmCompilationResult>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorWasmCompilationUnit = vector_destroy_vector<
    WasmCompilationUnit,
    allocator<WasmCompilationUnit>,
    vector<WasmCompilationUnit, allocator<WasmCompilationUnit>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorWasmDataSegment = vector_destroy_vector<
    WasmDataSegment,
    allocator<WasmDataSegment>,
    vector<WasmDataSegment, allocator<WasmDataSegment>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorWasmElemSegment = vector_destroy_vector<
    WasmElemSegment,
    allocator<WasmElemSegment>,
    vector<WasmElemSegment, allocator<WasmElemSegment>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorWasmExport =
    vector_destroy_vector<WasmExport, allocator<WasmExport>, vector<WasmExport, allocator<WasmExport>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorWasmFunction =
    vector_destroy_vector<WasmFunction, allocator<WasmFunction>, vector<WasmFunction, allocator<WasmFunction>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorWasmFunctionBuilder = vector_destroy_vector<
    *mut WasmFunctionBuilder,
    allocator<*mut WasmFunctionBuilder>,
    vector<*mut WasmFunctionBuilder, allocator<*mut WasmFunctionBuilder>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorWasmGlobal =
    vector_destroy_vector<WasmGlobal, allocator<WasmGlobal>, vector<WasmGlobal, allocator<WasmGlobal>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorWasmImport =
    vector_destroy_vector<WasmImport, allocator<WasmImport>, vector<WasmImport, allocator<WasmImport>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorWasmInitExpr =
    vector_destroy_vector<WasmInitExpr, allocator<WasmInitExpr>, vector<WasmInitExpr, allocator<WasmInitExpr>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorWasmMemory =
    vector_destroy_vector<WasmMemory, allocator<WasmMemory>, vector<WasmMemory, allocator<WasmMemory>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorWasmStringRefLiteral = vector_destroy_vector<
    WasmStringRefLiteral,
    allocator<WasmStringRefLiteral>,
    vector<WasmStringRefLiteral, allocator<WasmStringRefLiteral>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorWasmTable =
    vector_destroy_vector<WasmTable, allocator<WasmTable>, vector<WasmTable, allocator<WasmTable>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorWasmTag =
    vector_destroy_vector<WasmTag, allocator<WasmTag>, vector<WasmTag, allocator<WasmTag>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorWasmValueAllocator =
    vector_destroy_vector<WasmValue, allocator<WasmValue>, vector<WasmValue, allocator<WasmValue>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorWellKnownImport = vector_destroy_vector<
    WellKnownImport,
    allocator<WellKnownImport>,
    vector<WellKnownImport, allocator<WellKnownImport>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorWireBytesRef =
    vector_destroy_vector<WireBytesRef, allocator<WireBytesRef>, vector<WireBytesRef, allocator<WireBytesRef>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorArrayType =
    vector_destroy_vector<ArrayType, allocator<ArrayType>, vector<ArrayType, allocator<ArrayType>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorFieldTypeAllocator =
    vector_destroy_vector<FieldType, allocator<FieldType>, vector<FieldType, allocator<FieldType>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorFunctionTypeAllocator =
    vector_destroy_vector<FunctionType, allocator<FunctionType>, vector<FunctionType, allocator<FunctionType>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorModule = vector_destroy_vector<
    type_canonicalization_fuzztest::Module,
    allocator<type_canonicalization_fuzztest::Module>,
    vector<type_canonicalization_fuzztest::Module, allocator<type_canonicalization_fuzztest::Module>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorNumTypeAllocator =
    vector_destroy_vector<NumType, allocator<NumType>, vector<NumType, allocator<NumType>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorRecursionGroupAllocator =
    vector_destroy_vector<RecursionGroup, allocator<RecursionGroup>, vector<RecursionGroup, allocator<RecursionGroup>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorRefType =
    vector_destroy_vector<RefType, allocator<RefType>, vector<RefType, allocator<RefType>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorStructType =
    vector_destroy_vector<StructType, allocator<StructType>, vector<StructType, allocator<StructType>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorSubTypeAllocator =
    vector_destroy_vector<SubType, allocator<SubType>, vector<SubType, allocator<SubType>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorValTypeAllocator =
    vector_destroy_vector<ValType, allocator<ValType>, vector<ValType, allocator<ValType>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorGarbageCollectionFullMainThreadIncrementalMark = vector_destroy_vector<
    GarbageCollectionFullMainThreadIncrementalMark,
    allocator<GarbageCollectionFullMainThreadIncrementalMark>,
    vector<GarbageCollectionFullMainThreadIncrementalMark, allocator<GarbageCollectionFullMainThreadIncrementalMark>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorGarbageCollectionFullMainThreadIncrementalSweep = vector_destroy_vector<
    GarbageCollectionFullMainThreadIncrementalSweep,
    allocator<GarbageCollectionFullMainThreadIncrementalSweep>,
    vector<GarbageCollectionFullMainThreadIncrementalSweep, allocator<GarbageCollectionFullMainThreadIncrementalSweep>>,
>;

#[cfg(feature = "cctest")]
pub type VectorDestroyVectorContextId = vector_destroy_vector<
    RecorderContextId,
    allocator<RecorderContextId>,
    vector<RecorderContextId, allocator<RecorderContextId>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorWasmModuleCompiled = vector_destroy_vector<
    WasmModuleCompiled,
    allocator<WasmModuleCompiled>,
    vector<WasmModuleCompiled, allocator<WasmModuleCompiled>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorWasmModuleDecoded = vector_destroy_vector<
    WasmModuleDecoded,
    allocator<WasmModuleDecoded>,
    vector<WasmModuleDecoded, allocator<WasmModuleDecoded>>,
>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorWasmModuleInstantiated = vector_destroy_vector<
    WasmModuleInstantiated,
    allocator<WasmModuleInstantiated>,
    vector<WasmModuleInstantiated, allocator<WasmModuleInstantiated>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorDelayedEntry =
    vector_destroy_vector<DelayedEntry, allocator<DelayedEntry>, vector<DelayedEntry, allocator<DelayedEntry>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorWorkerThreadPtr = vector_destroy_vector<
    *mut DefaultWorkerThreadsTaskRunnerWorkerThread,
    allocator<*mut DefaultWorkerThreadsTaskRunnerWorkerThread>,
    vector<*mut DefaultWorkerThreadsTaskRunnerWorkerThread, allocator<*mut DefaultWorkerThreadsTaskRunnerWorkerThread>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorSampler =
    vector_destroy_vector<*mut Sampler, allocator<*mut Sampler>, vector<*mut Sampler, allocator<*mut Sampler>>>;

#[cfg(feature = "unittests")]
pub type VectorDestroyVectorErrorSupportSegment = vector_destroy_vector<
    ErrorSupportSegment,
    allocator<ErrorSupportSegment>,
    vector<ErrorSupportSegment, allocator<ErrorSupportSegment>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorEnvelopeEncoder = vector_destroy_vector<
    EnvelopeEncoder,
    allocator<EnvelopeEncoder>,
    vector<EnvelopeEncoder, allocator<EnvelopeEncoder>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorEntryMirror =
    vector_destroy_vector<EntryMirror, allocator<EntryMirror>, vector<EntryMirror, allocator<EntryMirror>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorDisassemblyChunk = vector_destroy_vector<
    DisassemblyChunk,
    allocator<DisassemblyChunk>,
    vector<DisassemblyChunk, allocator<DisassemblyChunk>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorInternalPropertyMirror = vector_destroy_vector<
    InternalPropertyMirror,
    allocator<InternalPropertyMirror>,
    vector<InternalPropertyMirror, allocator<InternalPropertyMirror>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorPrivatePropertyMirror = vector_destroy_vector<
    PrivatePropertyMirror,
    allocator<PrivatePropertyMirror>,
    vector<PrivatePropertyMirror, allocator<PrivatePropertyMirror>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorPropertyMirror =
    vector_destroy_vector<PropertyMirror, allocator<PropertyMirror>, vector<PropertyMirror, allocator<PropertyMirror>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorString16Allocator =
    vector_destroy_vector<String16, allocator<String16>, vector<String16, allocator<String16>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorHeapSnapshotTask = vector_destroy_vector<
    *mut HeapSnapshotTask,
    allocator<*mut HeapSnapshotTask>,
    vector<*mut HeapSnapshotTask, allocator<*mut HeapSnapshotTask>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorProfileDescriptor = vector_destroy_vector<
    ProfileDescriptor,
    allocator<ProfileDescriptor>,
    vector<ProfileDescriptor, allocator<ProfileDescriptor>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorV8StackFrame =
    vector_destroy_vector<V8StackFrame, allocator<V8StackFrame>, vector<V8StackFrame, allocator<V8StackFrame>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorV8StackTraceId =
    vector_destroy_vector<V8StackTraceId, allocator<V8StackTraceId>, vector<V8StackTraceId, allocator<V8StackTraceId>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorV8URLBreakpoint = vector_destroy_vector<
    V8URLBreakpoint,
    allocator<V8URLBreakpoint>,
    vector<V8URLBreakpoint, allocator<V8URLBreakpoint>>,
>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorContainerState =
    vector_destroy_vector<ContainerState, allocator<ContainerState>, vector<ContainerState, allocator<ContainerState>>>;

#[cfg(feature = "v8")]
pub type VectorDestroyVectorDictionaryValue = vector_destroy_vector<
    *mut DictionaryValue,
    allocator<*mut DictionaryValue>,
    vector<*mut DictionaryValue, allocator<*mut DictionaryValue>>,
>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type VectorDestroyVectorFnAllocator = vector_destroy_vector<
    Option<unsafe fn(*mut v8_isolate::Isolate)>,
    allocator<Option<unsafe fn(*mut v8_isolate::Isolate)>>,
    vector<Option<unsafe fn(*mut v8_isolate::Isolate)>, allocator<Option<unsafe fn(*mut v8_isolate::Isolate)>>>,
>;

pub type VectorDestroyVectorVoidAllocator_2 = vector_destroy_vector<
    *mut rt::c_void,
    allocator<*mut rt::c_void>,
    vector<*mut rt::c_void, allocator<*mut rt::c_void>>,
>;

impl<_Tp: Copy> Call for vector_destroy_vector<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>> {
    #[inline(always)]
    unsafe fn call(this: *mut Self) {
        vector_destroy_vector::<_Tp, allocator<_Tp>, vector<_Tp, allocator<_Tp>>>::call_4(this)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(VectorDestroyVectorTestBodyWrapped as Call: call(this: *mut Self) = Self::call);

pub trait Call: Sized {
    unsafe fn call(this: *mut Self);
}

impl<_Tp: Copy, _Allocator: Copy> Dtor<(), (), (), 0, 0, 0> for vector<_Tp, _Allocator>
where
    vector_destroy_vector<_Tp, _Allocator, Self>: Call,
{
    #[inline(always)]
    unsafe fn dtor(this: *mut Self) { vector::<_Tp, _Allocator>::destroy(this) }
}

#[cfg(feature = "unittests")]
rt::forward!(vector<ASTNode, allocator<ASTNode>> as NewWithZone<initializer_list<ASTNode>, (), false, (), (), false>: new(__il: initializer_list<ASTNode>) -> Self = Self::from_initializer_list_ast_node);

impl<_Tp: Copy> OpAssign<*mut vector<_Tp, allocator<_Tp>>, (), (), ()> for vector<_Tp, allocator<_Tp>> {
    #[inline(always)]
    unsafe fn op_assign(this: *mut Self, __x: *mut Self) -> *mut Self {
        vector::<_Tp, allocator<_Tp>>::assign_move(this, __x)
    }
}

impl<_Tp: Copy> Begin<*mut vector<_Tp, allocator<_Tp>>, __wrap_iter<*mut _Tp>> for vector<_Tp, allocator<_Tp>> {
    #[inline(always)]
    unsafe fn begin(this: *mut Self) -> __wrap_iter<*mut _Tp> { vector::<_Tp, allocator<_Tp>>::begin_mut(this) }
}

impl<_Tp: Copy> Begin<*const vector<_Tp, allocator<_Tp>>, __wrap_iter<*const _Tp>> for vector<_Tp, allocator<_Tp>> {
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> __wrap_iter<*const _Tp> { vector::<_Tp, allocator<_Tp>>::begin(this) }
}

impl<_Tp: Copy> End<*mut vector<_Tp, allocator<_Tp>>, __wrap_iter<*mut _Tp>> for vector<_Tp, allocator<_Tp>> {
    #[inline(always)]
    unsafe fn end(this: *mut Self) -> __wrap_iter<*mut _Tp> { vector::<_Tp, allocator<_Tp>>::end_mut(this) }
}

impl<_Tp: Copy> End<*const vector<_Tp, allocator<_Tp>>, __wrap_iter<*const _Tp>> for vector<_Tp, allocator<_Tp>> {
    #[inline(always)]
    unsafe fn end(this: *const Self) -> __wrap_iter<*const _Tp> { vector::<_Tp, allocator<_Tp>>::end(this) }
}

impl<_Tp: Copy> Rbegin_3<__wrap_iter<*mut _Tp>> for vector<_Tp, allocator<_Tp>> {
    #[inline(always)]
    unsafe fn rbegin(this: *mut Self) -> reverse_iterator<__wrap_iter<*mut _Tp>> {
        vector::<_Tp, allocator<_Tp>>::rbegin_mut(this)
    }
}

impl<_Tp: Copy> Rbegin<__wrap_iter<*const _Tp>> for vector<_Tp, allocator<_Tp>> {
    #[inline(always)]
    unsafe fn rbegin(this: *const Self) -> reverse_iterator<__wrap_iter<*const _Tp>> {
        vector::<_Tp, allocator<_Tp>>::rbegin(this)
    }
}

impl<_Tp: Copy> Rend_3<__wrap_iter<*mut _Tp>> for vector<_Tp, allocator<_Tp>> {
    #[inline(always)]
    unsafe fn rend(this: *mut Self) -> reverse_iterator<__wrap_iter<*mut _Tp>> {
        vector::<_Tp, allocator<_Tp>>::rend_mut(this)
    }
}

impl<_Tp: Copy> Rend<__wrap_iter<*const _Tp>> for vector<_Tp, allocator<_Tp>> {
    #[inline(always)]
    unsafe fn rend(this: *const Self) -> reverse_iterator<__wrap_iter<*const _Tp>> {
        vector::<_Tp, allocator<_Tp>>::rend(this)
    }
}

impl<_Tp: Copy, _Allocator: Copy> Size for vector<_Tp, _Allocator> {
    #[inline(always)]
    unsafe fn size(this: *const Self) -> usize { vector::<_Tp, _Allocator>::size(this) }
}

impl<_Tp: Copy> Empty for vector<_Tp, allocator<_Tp>> {
    #[inline(always)]
    unsafe fn empty(this: *const Self) -> bool { vector::<_Tp, allocator<_Tp>>::empty(this) }
}

impl<_Tp: Copy> Front<_Tp> for vector<_Tp, allocator<_Tp>> {
    #[inline(always)]
    unsafe fn front(this: *const Self) -> *const _Tp { vector::<_Tp, allocator<_Tp>>::front(this) }
}

#[cfg(feature = "torque_base")]
rt::forward!(TypeVector as Back<*const Type>: back(this: *mut Self) -> *mut *const Type = Self::back_mut_type);
#[cfg(feature = "torque_base")]
rt::forward!(vector<DefinitionLocation, allocator<DefinitionLocation>> as Back<DefinitionLocation>: back(this: *mut Self) -> *mut DefinitionLocation = Self::back_mut_definition_location);

impl<_Tp: Copy> Data<*mut vector<_Tp, allocator<_Tp>>, *mut _Tp> for vector<_Tp, allocator<_Tp>> {
    #[inline(always)]
    unsafe fn data(this: *mut Self) -> *mut _Tp { vector::<_Tp, allocator<_Tp>>::data_mut(this) }
}

impl<_Tp: Copy> Data<*const vector<_Tp, allocator<_Tp>>, *const _Tp> for vector<_Tp, allocator<_Tp>> {
    #[inline(always)]
    unsafe fn data(this: *const Self) -> *const _Tp { vector::<_Tp, allocator<_Tp>>::data(this) }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<_Tp: Copy> PushBack<_Tp, 0> for vector<_Tp, allocator<_Tp>>
where
    __split_buffer<_Tp>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn push_back(this: *mut Self, __x: _Tp) { vector::<_Tp, allocator<_Tp>>::push_back(this, __x) }
}

impl<_Tp: Copy> PopBack for vector<_Tp, allocator<_Tp>> {
    #[inline(always)]
    unsafe fn pop_back(this: *mut Self) { vector::<_Tp, allocator<_Tp>>::pop_back(this) }
}

#[cfg(feature = "unittests")]
rt::forward!(vector<SourceModuleSpec, allocator<SourceModuleSpec>> as InsertWithPosition<SourceModuleSpec>: insert(this: *mut Self, __position: __wrap_iter<*const SourceModuleSpec>, __x: *mut SourceModuleSpec) -> __wrap_iter<*mut SourceModuleSpec> = Self::insert_wrap_iter);
#[cfg(feature = "unittests")]
rt::forward!(vector<type_canonicalization_fuzztest::Module, allocator<type_canonicalization_fuzztest::Module>> as InsertWithPosition<type_canonicalization_fuzztest::Module>: insert(this: *mut Self, __position: __wrap_iter<*const type_canonicalization_fuzztest::Module>, __x: *mut type_canonicalization_fuzztest::Module) -> __wrap_iter<*mut type_canonicalization_fuzztest::Module> = Self::insert_wrap_iter);
#[cfg(feature = "unittests")]
rt::forward!(vector<RecursionGroup, allocator<RecursionGroup>> as InsertWithPosition<RecursionGroup>: insert(this: *mut Self, __position: __wrap_iter<*const RecursionGroup>, __x: *mut RecursionGroup) -> __wrap_iter<*mut RecursionGroup> = Self::insert_wrap_iter);
#[cfg(feature = "v8")]
rt::forward!(vector<CachedDebuggingCode, allocator<CachedDebuggingCode>> as InsertWithPosition<CachedDebuggingCode>: insert(this: *mut Self, __position: __wrap_iter<*const CachedDebuggingCode>, __x: *mut CachedDebuggingCode) -> __wrap_iter<*mut CachedDebuggingCode> = Self::insert_wrap_iter_2);
#[cfg(feature = "unittests")]
rt::forward!(vector<SubType, allocator<SubType>> as InsertWithPosition<SubType>: insert(this: *mut Self, __position: __wrap_iter<*const SubType>, __x: *mut SubType) -> __wrap_iter<*mut SubType> = Self::insert_wrap_iter_2);

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<_Tp: Copy> Insert<_Tp, __wrap_iter<*const _Tp>> for vector<_Tp, allocator<_Tp>>
where
    VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    __split_buffer<_Tp>: rt::Destroy,
    SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn insert(
        this: *mut Self,
        __position: __wrap_iter<*const _Tp>,
        __first: __wrap_iter<*const _Tp>,
        __last: __wrap_iter<*const _Tp>,
    ) -> __wrap_iter<*mut _Tp> {
        vector::<_Tp, allocator<_Tp>>::insert_copy_with_last_2(this, __position, __first, __last)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<_Tp: Copy> Vallocate for vector<_Tp, allocator<_Tp>> {
    #[inline(always)]
    unsafe fn __vallocate(this: *mut Self, __n: usize) { vector::<_Tp, allocator<_Tp>>::__vallocate(this, __n) }
}

#[cfg(feature = "unittests")]
rt::forward!(vector<StrongRootAllocatorTestVectorOfStructNotRetainedTestTestBodyWrapped, StrongRootAllocator<StrongRootAllocatorTestVectorOfStructNotRetainedTestTestBodyWrapped>> as Vallocate: __vallocate(this: *mut Self, __n: usize) = Self::__vallocate);

pub trait Construct<_Tp, T, _Args0>: Sized {
    unsafe fn construct(this: *mut Self, __alloc: *mut allocator<_Tp>, __args: T);
}

#[cfg(feature = "v8")]
rt::forward!(vector<u16, allocator<u16>> as InsertAssignNUnchecked<*mut i8, u16>: __insert_assign_n_unchecked(this: *mut Self, __first: *mut i8, __n: isize, __position: *mut u16) = Self::__insert_assign_n_unchecked_i8);
#[cfg(feature = "v8")]
rt::forward!(vector<u8, allocator<u8>> as InsertAssignNUnchecked<__wrap_iter<*mut i8>, u8>: __insert_assign_n_unchecked(this: *mut Self, __first: __wrap_iter<*mut i8>, __n: isize, __position: *mut u8) = Self::__insert_assign_n_unchecked_i8_wrap_iter);

#[cfg(feature = "cctest")]
pub type VectorConstructTransactionDefineNamedOwnICInterceptorConfig = VectorConstructTransaction<
    DefineNamedOwnICInterceptorConfig,
    allocator<DefineNamedOwnICInterceptorConfig>,
    vector<DefineNamedOwnICInterceptorConfig, allocator<DefineNamedOwnICInterceptorConfig>>,
>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionRehashEntry =
    VectorConstructTransaction<RehashEntry<LocalIsolate>, allocator<RehashEntry<LocalIsolate>>, VectorRehashEntry>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionRehashEntry_2 =
    VectorConstructTransaction<RehashEntry<Isolate>, allocator<RehashEntry<Isolate>>, VectorRehashEntry_2>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionGenerationLimit = VectorConstructTransaction<
    GenerationLimit,
    allocator<GenerationLimit>,
    vector<GenerationLimit, allocator<GenerationLimit>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionValueAllocator =
    VectorConstructTransaction<Value, allocator<Value>, vector<Value, allocator<Value>>>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionLastEdgeAndCounterAllocator = VectorConstructTransaction<
    LastEdgeAndCounter,
    allocator<LastEdgeAndCounter>,
    vector<LastEdgeAndCounter, allocator<LastEdgeAndCounter>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionOldLimit =
    VectorConstructTransaction<OldLimit, allocator<OldLimit>, vector<OldLimit, allocator<OldLimit>>>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionTestCase_3 = VectorConstructTransaction<
    EncodeDecodeInt32TestDecodeErrorCasesTestTestBodyTestCase,
    allocator<EncodeDecodeInt32TestDecodeErrorCasesTestTestBodyTestCase>,
    vector<
        EncodeDecodeInt32TestDecodeErrorCasesTestTestBodyTestCase,
        allocator<EncodeDecodeInt32TestDecodeErrorCasesTestTestBodyTestCase>,
    >,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionTestCase = VectorConstructTransaction<
    EncodeDecodeString8TestErrorCasesTestTestBodyTestCase,
    allocator<EncodeDecodeString8TestErrorCasesTestTestBodyTestCase>,
    vector<
        EncodeDecodeString8TestErrorCasesTestTestBodyTestCase,
        allocator<EncodeDecodeString8TestErrorCasesTestTestBodyTestCase>,
    >,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionTestCase_4 = VectorConstructTransaction<
    EncodeDecodeBinaryTestErrorCasesTestTestBodyTestCase,
    allocator<EncodeDecodeBinaryTestErrorCasesTestTestBodyTestCase>,
    vector<
        EncodeDecodeBinaryTestErrorCasesTestTestBodyTestCase,
        allocator<EncodeDecodeBinaryTestErrorCasesTestTestBodyTestCase>,
    >,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionTestCase_2 = VectorConstructTransaction<
    EncodeDecodeString16TestErrorCasesTestTestBodyTestCase,
    allocator<EncodeDecodeString16TestErrorCasesTestTestBodyTestCase>,
    vector<
        EncodeDecodeString16TestErrorCasesTestTestBodyTestCase,
        allocator<EncodeDecodeString16TestErrorCasesTestTestBodyTestCase>,
    >,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionTestBodyWrapped = VectorConstructTransaction<
    StrongRootAllocatorTestVectorOfStructNotRetainedTestTestBodyWrapped,
    StrongRootAllocator<StrongRootAllocatorTestVectorOfStructNotRetainedTestTestBodyWrapped>,
    vector<
        StrongRootAllocatorTestVectorOfStructNotRetainedTestTestBodyWrapped,
        StrongRootAllocator<StrongRootAllocatorTestVectorOfStructNotRetainedTestTestBodyWrapped>,
    >,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionYoungLimit =
    VectorConstructTransaction<YoungLimit, allocator<YoungLimit>, vector<YoungLimit, allocator<YoungLimit>>>;

#[cfg(feature = "benchmarks")]
pub type VectorConstructTransactionBenchmarkReporterRun = VectorConstructTransaction<
    BenchmarkReporterRun,
    allocator<BenchmarkReporterRun>,
    vector<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>,
>;

#[cfg(feature = "benchmarks")]
pub type VectorConstructTransactionBigO =
    VectorConstructTransaction<BigO, allocator<BigO>, vector<BigO, allocator<BigO>>>;

pub type VectorConstructTransactionI8Ptr =
    VectorConstructTransaction<*mut i8, allocator<*mut i8>, vector<*mut i8, allocator<*mut i8>>>;

pub type VectorConstructTransactionI8 = VectorConstructTransaction<i8, allocator<i8>, vector<i8, allocator<i8>>>;

pub type VectorConstructTransactionU16 = VectorConstructTransaction<u16, allocator<u16>, vector<u16, allocator<u16>>>;

pub type VectorConstructTransactionStrAllocator =
    VectorConstructTransaction<*const i8, allocator<*const i8>, vector<*const i8, allocator<*const i8>>>;

#[cfg(feature = "redline")]
pub type VectorConstructTransactionComponent = VectorConstructTransaction<
    *const Component,
    allocator<*const Component>,
    vector<*const Component, allocator<*const Component>>,
>;

#[cfg(feature = "redline")]
pub type VectorConstructTransactionTunable = VectorConstructTransaction<
    *const Tunable,
    allocator<*const Tunable>,
    vector<*const Tunable, allocator<*const Tunable>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorConstructTransactionJsonObject = VectorConstructTransaction<
    *const JsonObject,
    allocator<*const JsonObject>,
    vector<*const JsonObject, allocator<*const JsonObject>>,
>;

#[cfg(feature = "testing")]
pub type VectorConstructTransactionExpectationBase = VectorConstructTransaction<
    *const ExpectationBase,
    allocator<*const ExpectationBase>,
    vector<*const ExpectationBase, allocator<*const ExpectationBase>>,
>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionCompilationDependency = VectorConstructTransaction<
    *const CompilationDependency,
    allocator<*const CompilationDependency>,
    vector<*const CompilationDependency, allocator<*const CompilationDependency>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionCustomSpaceIndex = VectorConstructTransaction<
    CustomSpaceIndex,
    allocator<CustomSpaceIndex>,
    vector<CustomSpaceIndex, allocator<CustomSpaceIndex>>,
>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionObjectStatsEntry = VectorConstructTransaction<
    ObjectStatsEntry,
    allocator<ObjectStatsEntry>,
    vector<ObjectStatsEntry, allocator<ObjectStatsEntry>>,
>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionBasePage = VectorConstructTransaction<
    *mut BasePage,
    allocator<*mut BasePage>,
    vector<*mut BasePage, allocator<*mut BasePage>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionGCedBasicCrossThreadPersistentStrongCrossThreadPersistentPolicy =
    VectorConstructTransaction<
        BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>,
        allocator<BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>>,
        VectorGCedBasicCrossThreadPersistentStrongCrossThreadPersistentPolicy,
    >;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionGCedBasicCrossThreadPersistentWeakCrossThreadPersistentPolicy =
    VectorConstructTransaction<
        BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>,
        allocator<BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>>,
        VectorGCedBasicCrossThreadPersistentWeakCrossThreadPersistentPolicy,
    >;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionGCedBasicPersistentGCedStrongPersistentPolicy = VectorConstructTransaction<
    BasicPersistent<GCed, StrongPersistentPolicy>,
    allocator<BasicPersistent<GCed, StrongPersistentPolicy>>,
    VectorGCedBasicPersistentGCedStrongPersistentPolicy,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionGCedBasicPersistentGCedWeakPersistentPolicy = VectorConstructTransaction<
    BasicPersistent<GCed, WeakPersistentPolicy>,
    allocator<BasicPersistent<GCed, WeakPersistentPolicy>>,
    VectorGCedBasicPersistentGCedWeakPersistentPolicy,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionGCedBasicPersistent131072 = VectorConstructTransaction<
    BasicPersistent<heap_page_unittest::GCed<131072>, StrongPersistentPolicy>,
    allocator<BasicPersistent<heap_page_unittest::GCed<131072>, StrongPersistentPolicy>>,
    VectorGCedBasicPersistent131072,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionGCedBasicPersistent8 = VectorConstructTransaction<
    BasicPersistent<heap_page_unittest::GCed<8>, StrongPersistentPolicy>,
    allocator<BasicPersistent<heap_page_unittest::GCed<8>, StrongPersistentPolicy>>,
    VectorGCedBasicPersistent8,
>;

pub type VectorConstructTransactionF64Allocator =
    VectorConstructTransaction<f64, allocator<f64>, vector<f64, allocator<f64>>>;

pub type VectorConstructTransactionF32Allocator =
    VectorConstructTransaction<f32, allocator<f32>, vector<f32, allocator<f32>>>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionCopyableAnyAllocator =
    VectorConstructTransaction<CopyableAny, allocator<CopyableAny>, vector<CopyableAny, allocator<CopyableAny>>>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionStringDictionaryEntry = VectorConstructTransaction<
    DictionaryEntry<string>,
    allocator<DictionaryEntry<string>>,
    VectorStringDictionaryEntry,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionI32VectorDictionaryEntry = VectorConstructTransaction<
    DictionaryEntry<vector<i32, allocator<i32>>>,
    AllocatorI32DictionaryEntry,
    VectorI32DictionaryEntry,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionU8DictionaryEntry = VectorConstructTransaction<
    DictionaryEntry<vector<u8, allocator<u8>>>,
    AllocatorU8DictionaryEntry,
    VectorU8DictionaryEntry,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionU16DictionaryEntry = VectorConstructTransaction<
    DictionaryEntry<vector<u16, allocator<u16>>>,
    AllocatorU16DictionaryEntry,
    VectorU16DictionaryEntry,
>;

pub type VectorConstructTransactionElementOfImplCorpusType =
    VectorConstructTransaction<usize, allocator<usize>, vector<usize, allocator<usize>>>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionRegexpDFAEdgeAllocator = VectorConstructTransaction<
    RegexpDFAEdge,
    allocator<RegexpDFAEdge>,
    vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionRegexpDFAState = VectorConstructTransaction<
    RegexpDFAState,
    allocator<RegexpDFAState>,
    vector<RegexpDFAState, allocator<RegexpDFAState>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionStateTransition = VectorConstructTransaction<
    StateTransition,
    allocator<StateTransition>,
    vector<StateTransition, allocator<StateTransition>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionASTNodeAllocator =
    VectorConstructTransaction<ASTNode, allocator<ASTNode>, vector<ASTNode, allocator<ASTNode>>>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionIRObject =
    VectorConstructTransaction<IRObject, allocator<IRObject>, vector<IRObject, allocator<IRObject>>>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionMeasureUnit =
    VectorConstructTransaction<MeasureUnit, allocator<MeasureUnit>, vector<MeasureUnit, allocator<MeasureUnit>>>;

pub type VectorConstructTransactionUnicodeString = VectorConstructTransaction<
    UnicodeString,
    allocator<UnicodeString>,
    vector<UnicodeString, allocator<UnicodeString>>,
>;

pub type VectorConstructTransactionI32Allocator =
    VectorConstructTransaction<i32, allocator<i32>, vector<i32, allocator<i32>>>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionI32RecyclingZoneAllocator =
    VectorConstructTransaction<i32, RecyclingZoneAllocator<i32>, vector_2<i32, RecyclingZoneAllocator<i32>>>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionZoneIntAllocator =
    VectorConstructTransaction<i32, ZoneIntAllocator, vector_2<i32, ZoneIntAllocator>>;

pub type VectorConstructTransactionIsizeAllocator =
    VectorConstructTransaction<isize, allocator<isize>, vector<isize, allocator<isize>>>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionPrefilter = VectorConstructTransaction<
    *mut Prefilter,
    allocator<*mut Prefilter>,
    vector<*mut Prefilter, allocator<*mut Prefilter>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionPrefilterTreeEntry = VectorConstructTransaction<
    PrefilterTreeEntry,
    allocator<PrefilterTreeEntry>,
    vector<PrefilterTreeEntry, allocator<PrefilterTreeEntry>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionRegexp =
    VectorConstructTransaction<*mut Regexp, allocator<*mut Regexp>, vector<*mut Regexp, allocator<*mut Regexp>>>;

#[cfg(feature = "redline")]
pub type VectorConstructTransactionFakeComponent = VectorConstructTransaction<
    *mut FakeComponent,
    allocator<*mut FakeComponent>,
    vector<*mut FakeComponent, allocator<*mut FakeComponent>>,
>;

#[cfg(feature = "redline")]
pub type VectorConstructTransactionFileResult =
    VectorConstructTransaction<FileResult, allocator<FileResult>, vector<FileResult, allocator<FileResult>>>;

#[cfg(feature = "redline")]
pub type VectorConstructTransactionParam =
    VectorConstructTransaction<Param, allocator<Param>, vector<Param, allocator<Param>>>;

#[cfg(feature = "redline")]
pub type VectorConstructTransactionRule = VectorConstructTransaction<
    amplifier::Rule,
    allocator<amplifier::Rule>,
    vector<amplifier::Rule, allocator<amplifier::Rule>>,
>;

#[cfg(feature = "redline")]
pub type VectorConstructTransactionAmplifyStrategyInfo = VectorConstructTransaction<
    AmplifyStrategyInfo,
    allocator<AmplifyStrategyInfo>,
    vector<AmplifyStrategyInfo, allocator<AmplifyStrategyInfo>>,
>;

#[cfg(feature = "redline")]
pub type VectorConstructTransactionApiGenerator =
    VectorConstructTransaction<ApiGenerator, allocator<ApiGenerator>, vector<ApiGenerator, allocator<ApiGenerator>>>;

#[cfg(feature = "redline")]
pub type VectorConstructTransactionArgSpec =
    VectorConstructTransaction<ArgSpec, allocator<ArgSpec>, vector<ArgSpec, allocator<ArgSpec>>>;

#[cfg(feature = "redline")]
pub type VectorConstructTransactionBuiltinFunction = VectorConstructTransaction<
    BuiltinFunction,
    allocator<BuiltinFunction>,
    vector<BuiltinFunction, allocator<BuiltinFunction>>,
>;

#[cfg(feature = "redline")]
pub type VectorConstructTransactionBuiltinGlobal = VectorConstructTransaction<
    BuiltinGlobal,
    allocator<BuiltinGlobal>,
    vector<BuiltinGlobal, allocator<BuiltinGlobal>>,
>;

#[cfg(feature = "redline")]
pub type VectorConstructTransactionBuiltinType =
    VectorConstructTransaction<BuiltinType, allocator<BuiltinType>, vector<BuiltinType, allocator<BuiltinType>>>;

#[cfg(feature = "redline")]
pub type VectorConstructTransactionCaptureTrigger = VectorConstructTransaction<
    CaptureTrigger,
    allocator<CaptureTrigger>,
    vector<CaptureTrigger, allocator<CaptureTrigger>>,
>;

#[cfg(feature = "redline")]
pub type VectorConstructTransactionGenerator = VectorConstructTransaction<
    *mut Generator,
    allocator<*mut Generator>,
    vector<*mut Generator, allocator<*mut Generator>>,
>;

pub type VectorConstructTransactionJsType = VectorConstructTransaction<u8, allocator<u8>, vector<u8, allocator<u8>>>;

#[cfg(feature = "redline")]
pub type VectorConstructTransactionJsonValue =
    VectorConstructTransaction<JsonValue, allocator<JsonValue>, vector<JsonValue, allocator<JsonValue>>>;

#[cfg(feature = "redline")]
pub type VectorConstructTransactionKnownKey =
    VectorConstructTransaction<KnownKey, allocator<KnownKey>, vector<KnownKey, allocator<KnownKey>>>;

#[cfg(feature = "redline")]
pub type VectorConstructTransactionMutator =
    VectorConstructTransaction<*mut Mutator, allocator<*mut Mutator>, vector<*mut Mutator, allocator<*mut Mutator>>>;

#[cfg(feature = "redline")]
pub type VectorConstructTransactionNativeFunction = VectorConstructTransaction<
    NativeFunction,
    allocator<NativeFunction>,
    vector<NativeFunction, allocator<NativeFunction>>,
>;

#[cfg(feature = "redline")]
pub type VectorConstructTransactionOptionKey =
    VectorConstructTransaction<OptionKey, allocator<OptionKey>, vector<OptionKey, allocator<OptionKey>>>;

#[cfg(feature = "redline")]
pub type VectorConstructTransactionParamSpec =
    VectorConstructTransaction<ParamSpec, allocator<ParamSpec>, vector<ParamSpec, allocator<ParamSpec>>>;

#[cfg(feature = "redline")]
pub type VectorConstructTransactionPrivateName =
    VectorConstructTransaction<PrivateName, allocator<PrivateName>, vector<PrivateName, allocator<PrivateName>>>;

#[cfg(feature = "redline")]
pub type VectorConstructTransactionShapesGenerator = VectorConstructTransaction<
    ShapesGenerator,
    allocator<ShapesGenerator>,
    vector<ShapesGenerator, allocator<ShapesGenerator>>,
>;

#[cfg(feature = "redline")]
pub type VectorConstructTransactionVariable = VectorConstructTransaction<
    builder::Variable,
    allocator<builder::Variable>,
    vector<builder::Variable, allocator<builder::Variable>>,
>;

#[cfg(feature = "redline")]
pub type VectorConstructTransactionBinding = VectorConstructTransaction<
    *mut scope::Binding,
    allocator<*mut scope::Binding>,
    vector<*mut scope::Binding, allocator<*mut scope::Binding>>,
>;

#[cfg(feature = "redline")]
pub type VectorConstructTransactionExpression = VectorConstructTransaction<
    *mut Expression,
    allocator<*mut Expression>,
    vector<*mut Expression, allocator<*mut Expression>>,
>;

#[cfg(feature = "redline")]
pub type VectorConstructTransactionNodeAllocator = VectorConstructTransaction<
    *mut crate::experimental::redline::fast::ast::Node,
    allocator<*mut crate::experimental::redline::fast::ast::Node>,
    vector<
        *mut crate::experimental::redline::fast::ast::Node,
        allocator<*mut crate::experimental::redline::fast::ast::Node>,
    >,
>;

#[cfg(feature = "redline")]
pub type VectorConstructTransactionScope = VectorConstructTransaction<
    *mut scope::Scope,
    allocator<*mut scope::Scope>,
    vector<*mut scope::Scope, allocator<*mut scope::Scope>>,
>;

#[cfg(feature = "redline")]
pub type VectorConstructTransactionStatement = VectorConstructTransaction<
    *mut Statement,
    allocator<*mut Statement>,
    vector<*mut Statement, allocator<*mut Statement>>,
>;

#[cfg(feature = "redline")]
pub type VectorConstructTransactionSwitchCase = VectorConstructTransaction<
    *mut SwitchCase,
    allocator<*mut SwitchCase>,
    vector<*mut SwitchCase, allocator<*mut SwitchCase>>,
>;

#[cfg(feature = "redline")]
pub type VectorConstructTransactionTemplateElement = VectorConstructTransaction<
    *mut TemplateElement,
    allocator<*mut TemplateElement>,
    vector<*mut TemplateElement, allocator<*mut TemplateElement>>,
>;

#[cfg(feature = "redline")]
pub type VectorConstructTransactionVariableDeclarator = VectorConstructTransaction<
    *mut VariableDeclarator,
    allocator<*mut VariableDeclarator>,
    vector<*mut VariableDeclarator, allocator<*mut VariableDeclarator>>,
>;

pub type VectorConstructTransactionI16Allocator =
    VectorConstructTransaction<i16, allocator<i16>, vector<i16, allocator<i16>>>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionStringValueTypeOrderedStats = VectorConstructTransaction<
    MapConstIteratorOrderedStats,
    allocator<MapConstIteratorOrderedStats>,
    vector<MapConstIteratorOrderedStats, allocator<MapConstIteratorOrderedStats>>,
>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionStringValueTypePhaseStats = VectorConstructTransaction<
    MapConstIteratorPhaseStats,
    allocator<MapConstIteratorPhaseStats>,
    vector<MapConstIteratorPhaseStats, allocator<MapConstIteratorPhaseStats>>,
>;

pub type VectorConstructTransactionF64Array =
    VectorConstructTransaction<array<f64, 8>, allocator<array<f64, 8>>, VectorF64Array>;

pub type VectorConstructTransactionF32Array16 =
    VectorConstructTransaction<array<f32, 16>, allocator<array<f32, 16>>, VectorF32_16>;

pub type VectorConstructTransactionF32Array8 =
    VectorConstructTransaction<array<f32, 8>, allocator<array<f32, 8>>, VectorF32_8>;

pub type VectorConstructTransactionI32ArrayAllocator =
    VectorConstructTransaction<array<i32, 4>, allocator<array<i32, 4>>, VectorI32Array>;

pub type VectorConstructTransactionI16Array =
    VectorConstructTransaction<array<i16, 16>, allocator<array<i16, 16>>, VectorI16>;

pub type VectorConstructTransactionI8Array =
    VectorConstructTransaction<array<i8, 32>, allocator<array<i8, 32>>, VectorI8Array32>;

pub type VectorConstructTransactionU8Array16 =
    VectorConstructTransaction<array<u8, 16>, allocator<array<u8, 16>>, VectorU8Array16>;

pub type VectorConstructTransactionU8Array32 =
    VectorConstructTransaction<array<u8, 32>, allocator<array<u8, 32>>, VectorU8Array32>;

pub type VectorConstructTransactionUsizeArray12 =
    VectorConstructTransaction<array<usize, 12>, allocator<array<usize, 12>>, VectorUsizeArray12>;

pub type VectorConstructTransactionUsizeArray4 =
    VectorConstructTransaction<array<usize, 4>, allocator<array<usize, 4>>, VectorUsizeArray4>;

pub type VectorConstructTransactionUsizeArray8 =
    VectorConstructTransaction<array<usize, 8>, allocator<array<usize, 8>>, VectorUsizeArray8>;

pub type VectorConstructTransactionU16Array =
    VectorConstructTransaction<array<u16, 16>, allocator<array<u16, 16>>, VectorU16Array>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionCsubMatch =
    VectorConstructTransaction<csub_match, allocator<csub_match>, vector<csub_match, allocator<csub_match>>>;

#[cfg(feature = "testing")]
pub type VectorConstructTransactionPath =
    VectorConstructTransaction<path, allocator<path>, vector<path, allocator<path>>>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionCopyableAnyListAllocator = VectorConstructTransaction<
    list<CopyableAny, allocator<CopyableAny>>,
    allocator<list<CopyableAny, allocator<CopyableAny>>>,
    VectorCopyableAnyList,
>;

pub type VectorConstructTransactionElementOfImplCorpusTypeAllocatorList = VectorConstructTransaction<
    list<ElementOfImplCorpusType, allocator<usize>>,
    allocator<list<ElementOfImplCorpusType, allocator<usize>>>,
    VectorElementOfImplCorpusTypeList,
>;

pub type VectorConstructTransactionI32ListAllocator =
    VectorConstructTransaction<list<i32, allocator<i32>>, allocator<list<i32, allocator<i32>>>, VectorI32List>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionI8ListTuple = VectorConstructTransaction<
    list<TupleI8, allocator<TupleI8>>,
    allocator<list<TupleI8, allocator<TupleI8>>>,
    VectorI8ListTuple,
>;

pub type VectorConstructTransactionElementOfImplCorpusTypeListElementOfImplCorpusType = VectorConstructTransaction<
    ListElementOfImplCorpusType,
    allocator<ListElementOfImplCorpusType>,
    vector<ListElementOfImplCorpusType, allocator<ListElementOfImplCorpusType>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionElementOfImplCorpusTypeListU8 = VectorConstructTransaction<
    list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>,
    allocator<list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>>,
    VectorElementOfImplCorpusTypeList_2,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionU8ListTuple = VectorConstructTransaction<
    list<TupleU8ListU8, allocator<TupleU8ListU8>>,
    allocator<list<TupleU8ListU8, allocator<TupleU8ListU8>>>,
    VectorU8ListTuple,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionStringTupleAllocator = VectorConstructTransaction<
    list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>,
    allocator<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
    VectorStringTuple,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionI8ListVariant = VectorConstructTransaction<
    list<TupleI8Variant, allocator<TupleI8Variant>>,
    allocator<list<TupleI8Variant, allocator<TupleI8Variant>>>,
    VectorI8ListVariant,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionElementOfImplCorpusTypeVariantList = VectorConstructTransaction<
    list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
    allocator<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>,
    VectorElementOfImplCorpusTypeVariantList,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionTupleListList = VectorConstructTransaction<
    list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>,
    allocator<list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>>,
    VectorVariantTuple,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionTupleListVariant = VectorConstructTransaction<
    list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
    allocator<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>,
    VectorElementOfImplCorpusTypeVariantVariant,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionU8ListAllocator = VectorConstructTransaction<
    list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>,
    allocator<list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>>,
    VectorU8List,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionVariantListList = VectorConstructTransaction<
    list<VariantVariant, allocator<VariantVariant>>,
    allocator<list<VariantVariant, allocator<VariantVariant>>>,
    VectorTupleList,
>;

pub type VectorConstructTransactionI32Map = VectorConstructTransaction<
    MapI32I32Allocator,
    allocator<MapI32I32Allocator>,
    vector<MapI32I32Allocator, allocator<MapI32I32Allocator>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorConstructTransactionTypePtr =
    VectorConstructTransaction<optional<*const Type>, allocator<optional<*const Type>>, VectorTypePtr>;

pub type VectorConstructTransactionI32Optional =
    VectorConstructTransaction<optional<i32>, allocator<optional<i32>>, VectorI32Optional>;

pub type VectorConstructTransactionStrPairStr =
    VectorConstructTransaction<pair<*const i8, *const i8>, allocator<pair<*const i8, *const i8>>, VectorStrPairStr>;

pub type VectorConstructTransactionStrPairI32 =
    VectorConstructTransaction<pair<*const i8, i32>, allocator<pair<*const i8, i32>>, VectorStrPairI32>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionUseCounterFeature = VectorConstructTransaction<
    pair<UseCounterFeature, i32>,
    allocator<pair<UseCounterFeature, i32>>,
    VectorUseCounterFeature,
>;

pub type VectorConstructTransactionF64Pair =
    VectorConstructTransaction<pair<f64, usize>, allocator<pair<f64, usize>>, VectorF64Pair>;

pub type VectorConstructTransactionI32Pair =
    VectorConstructTransaction<pair<i32, i32>, allocator<pair<i32, i32>>, VectorI32PairI32>;

pub type VectorConstructTransactionU8PairU8 =
    VectorConstructTransaction<PairU8SpanU8, allocator<PairU8SpanU8>, vector<PairU8SpanU8, allocator<PairU8SpanU8>>>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionU8PairDomainDispatcher = VectorConstructTransaction<
    PairU8SpanDomainDispatcher,
    allocator<PairU8SpanDomainDispatcher>,
    vector<PairU8SpanDomainDispatcher, allocator<PairU8SpanDomainDispatcher>>,
>;

pub type VectorConstructTransactionU8PairMember =
    VectorConstructTransaction<pair<span<u8, *const u8>, rt::MemberFn>, AllocatorU8Pair, VectorU8Pair>;

#[cfg(feature = "redline")]
pub type VectorConstructTransactionStringPairJsonValue =
    VectorConstructTransaction<pair<string, JsonValue>, allocator<pair<string, JsonValue>>, VectorStringPairJsonValue>;

pub type VectorConstructTransactionStringPairString =
    VectorConstructTransaction<pair<string, string>, allocator<pair<string, string>>, VectorStringPairString>;

pub type VectorConstructTransactionStringPairUsize =
    VectorConstructTransaction<pair<string, usize>, allocator<pair<string, usize>>, VectorStringPairUsize>;

#[cfg(feature = "shell")]
pub type VectorConstructTransactionStringPairCounter = VectorConstructTransaction<
    pair<string, *mut Counter>,
    allocator<pair<string, *mut Counter>>,
    VectorStringPairCounter,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionStringPairByteSize =
    VectorConstructTransaction<pair<string, ByteSize>, allocator<pair<string, ByteSize>>, VectorStringPairByteSize>;

pub type VectorConstructTransactionStringViewPairI32 =
    VectorConstructTransaction<pair<string_view, i32>, allocator<pair<string_view, i32>>, VectorStringViewI32>;

pub type VectorConstructTransactionStringViewPairStringView = VectorConstructTransaction<
    pair<string_view, string_view>,
    allocator<pair<string_view, string_view>>,
    VectorStringViewStringView,
>;

pub type VectorConstructTransactionI32VectorPair = VectorConstructTransaction<
    PairI32Vector,
    allocator<PairI32Vector>,
    vector<PairI32Vector, allocator<PairI32Vector>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionStringHasSubstrMatcher = VectorConstructTransaction<
    pair<PolymorphicMatcher<HasSubstrMatcher>, LineAndColumn>,
    allocator<pair<PolymorphicMatcher<HasSubstrMatcher>, LineAndColumn>>,
    VectorStringHasSubstrMatcher,
>;

pub type VectorConstructTransactionU32PairF64 =
    VectorConstructTransaction<pair<u32, f64>, allocator<pair<u32, f64>>, VectorU32PairF64>;

pub type VectorConstructTransactionU32PairI32 =
    VectorConstructTransaction<pair<u32, i32>, allocator<pair<u32, i32>>, VectorU32PairI32>;

pub type VectorConstructTransactionU32PairU32 =
    VectorConstructTransaction<pair<u32, u32>, allocator<pair<u32, u32>>, VectorU32PairU32>;

pub type VectorConstructTransactionUsizePair =
    VectorConstructTransaction<pair<usize, *const i8>, allocator<pair<usize, *const i8>>, VectorUsizePairStr>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionStringHandle = VectorConstructTransaction<
    pair<Handle<crate::src::objects::string::String>, Handle<Object>>,
    AllocatorStringHandle,
    VectorStringPairHandle,
>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionVariableProxy = VectorConstructTransaction<
    pair<*mut VariableProxy, i32>,
    allocator<pair<*mut VariableProxy, i32>>,
    VectorVariableProxy,
>;

#[cfg(feature = "torque_base")]
pub type VectorConstructTransactionGenericCallable = VectorConstructTransaction<
    pair<*mut GenericCallable, string>,
    allocator<pair<*mut GenericCallable, string>>,
    VectorGenericCallable,
>;

#[cfg(feature = "testing")]
pub type VectorConstructTransactionWasmValuePair =
    VectorConstructTransaction<pair<WasmValue, WasmValue>, allocator<pair<WasmValue, WasmValue>>, VectorWasmValuePair>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type VectorConstructTransactionFnPair = VectorConstructTransaction<
    pair<Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void>,
    allocator<pair<Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void>>,
    VectorFn_3,
>;

#[cfg(feature = "redline")]
pub type VectorConstructTransactionProgramPtr =
    VectorConstructTransaction<ProgramPtr, allocator<ProgramPtr>, vector<ProgramPtr, allocator<ProgramPtr>>>;

#[cfg(feature = "shell")]
pub type VectorConstructTransactionBackingStore =
    VectorConstructTransaction<shared_ptr<BackingStore>, allocator<shared_ptr<BackingStore>>, VectorBackingStore>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionValueGlobal = VectorConstructTransaction<
    shared_ptr<Global<v8_value::Value>>,
    allocator<shared_ptr<Global<v8_value::Value>>>,
    VectorValueGlobal,
>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionStackFrame =
    VectorConstructTransaction<shared_ptr<StackFrame>, allocator<shared_ptr<StackFrame>>, VectorStackFrame>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionSsubMatch =
    VectorConstructTransaction<ssub_match, allocator<ssub_match>, vector<ssub_match, allocator<ssub_match>>>;

pub type VectorConstructTransactionStringAllocator =
    VectorConstructTransaction<string, allocator<string>, vector<string, allocator<string>>>;

pub type VectorConstructTransactionStringViewAllocator =
    VectorConstructTransaction<string_view, allocator<string_view>, vector<string_view, allocator<string_view>>>;

#[cfg(feature = "benchmarks")]
pub type VectorConstructTransactionThread =
    VectorConstructTransaction<thread, allocator<thread>, vector<thread, allocator<thread>>>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionBoolTuple =
    VectorConstructTransaction<TupleBool, allocator<TupleBool>, vector<TupleBool, allocator<TupleBool>>>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionI8TupleTuple =
    VectorConstructTransaction<TupleI8, allocator<TupleI8>, vector<TupleI8, allocator<TupleI8>>>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionStrTupleI32 =
    VectorConstructTransaction<TupleStr, allocator<TupleStr>, vector<TupleStr, allocator<TupleStr>>>;

pub type VectorConstructTransactionStrTupleUsize = VectorConstructTransaction<
    tuple<*const i8, usize, usize>,
    allocator<tuple<*const i8, usize, usize>>,
    VectorStrTuple,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionF64Tuple =
    VectorConstructTransaction<TupleF64, allocator<TupleF64>, vector<TupleF64, allocator<TupleF64>>>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionCopyableAnyTupleAllocatorCopyableAny = VectorConstructTransaction<
    tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
    AllocatorCopyableAnyTuple,
    VectorCopyableAnyTuple,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionCopyableAnyTupleAllocatorCopyableAnyTuple = VectorConstructTransaction<
    tuple<CopyableAny, CopyableAny, CopyableAny>,
    allocator<tuple<CopyableAny, CopyableAny, CopyableAny>>,
    VectorCopyableAnyTupleTuple,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionCopyableAnyTupleAllocatorCopyableAnyTuple_2 = VectorConstructTransaction<
    TupleCopyableAnyCopyableAny,
    allocator<TupleCopyableAnyCopyableAny>,
    vector<TupleCopyableAnyCopyableAny, allocator<TupleCopyableAnyCopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionCopyableAnyTupleAllocator = VectorConstructTransaction<
    TupleCopyableAny,
    allocator<TupleCopyableAny>,
    vector<TupleCopyableAny, allocator<TupleCopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeTupleCopyableAny =
    VectorConstructTransaction<
        tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
        allocator<tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>>,
        VectorElementOfImplCorpusTypeTupleCopyableAny,
    >;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeCopyableAny =
    VectorConstructTransaction<
        TupleElementOfImplCorpusTypeCopyableAny,
        allocator<TupleElementOfImplCorpusTypeCopyableAny>,
        vector<TupleElementOfImplCorpusTypeCopyableAny, allocator<TupleElementOfImplCorpusTypeCopyableAny>>,
    >;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleCopyableAny = VectorConstructTransaction<
    tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>,
    AllocatorElementOfImplCorpusTypeTupleCopyableAny,
    VectorElementOfImplCorpusTypeTupleCopyableAny_2,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeElementOfImplCorpusType =
    VectorConstructTransaction<
        TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
        allocator<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>,
        vector<
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
            allocator<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>,
        >,
    >;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleCopyableAnyTuple = VectorConstructTransaction<
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
    allocator<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>,
    vector<
        TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
        allocator<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>,
    >,
>;

pub type VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleU8ElementOfImplCorpusType =
    VectorConstructTransaction<
        tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
        AllocatorElementOfImplCorpusTypeTupleElementOfImplCorpusType,
        VectorElementOfImplCorpusTypeTupleElementOfImplCorpusType,
    >;

pub type VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleU8U8 = VectorConstructTransaction<
    tuple_13<ElementOfImplCorpusType, u8, bool>,
    allocator<tuple_13<ElementOfImplCorpusType, u8, bool>>,
    VectorElementOfImplCorpusTypeTupleU8,
>;

pub type VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeTupleElementOfImplCorpusType =
    VectorConstructTransaction<
        tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
        allocator<tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>,
        VectorElementOfImplCorpusTypeTupleElementOfImplCorpusType_2,
    >;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleBool = VectorConstructTransaction<
    TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
    allocator<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
    vector<
        TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
        allocator<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
    >,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeU8 =
    VectorConstructTransaction<
        TupleElementOfImplCorpusTypeU8,
        allocator<TupleElementOfImplCorpusTypeU8>,
        vector<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>,
    >;

pub type VectorConstructTransactionElementOfImplCorpusTypeAllocatorTuple =
    VectorConstructTransaction<tuple_1_4, allocator<tuple_1_4>, vector<tuple_1_4, allocator<tuple_1_4>>>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionASTNodeTuple = VectorConstructTransaction<
    tuple<ASTNode, CopyableAny, CopyableAny>,
    allocator<tuple<ASTNode, CopyableAny, CopyableAny>>,
    VectorASTNode,
>;

pub type VectorConstructTransactionI32TupleI32 =
    VectorConstructTransaction<tuple<i32, i32, tuple_1_3>, allocator<tuple<i32, i32, tuple_1_3>>, VectorI32TupleTuple>;

pub type VectorConstructTransactionI32TupleI32Tuple = VectorConstructTransaction<
    TupleI32I32U8Allocator,
    allocator<TupleI32I32U8Allocator>,
    vector<TupleI32I32U8Allocator, allocator<TupleI32I32U8Allocator>>,
>;

pub type VectorConstructTransactionI32TupleU8 = VectorConstructTransaction<
    TupleI32I32U8,
    allocator<TupleI32I32U8>,
    vector<TupleI32I32U8, allocator<TupleI32I32U8>>,
>;

pub type VectorConstructTransactionI32Tuple =
    VectorConstructTransaction<tuple_1_3, allocator<tuple_1_3>, vector<tuple_1_3, allocator<tuple_1_3>>>;

pub type VectorConstructTransactionI32ArrayTuple =
    VectorConstructTransaction<TupleArray<array<i32, 4>>, allocator<TupleArray<array<i32, 4>>>, VectorI32TupleArray>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionCopyableAnyListTuple = VectorConstructTransaction<
    TupleList<list<CopyableAny, allocator<CopyableAny>>>,
    AllocatorCopyableAnyList,
    VectorCopyableAnyListTuple,
>;

pub type VectorConstructTransactionI32ListTuple =
    VectorConstructTransaction<TupleListList<list<i32, allocator<i32>>>, AllocatorI32Tuple, VectorI32TupleList>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionU8TupleList = VectorConstructTransaction<
    TupleU8ListTupleU8,
    allocator<TupleU8ListTupleU8>,
    vector<TupleU8ListTupleU8, allocator<TupleU8ListTupleU8>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionStringTupleTuple = VectorConstructTransaction<
    TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
    AllocatorStringTuple,
    VectorStringTupleTuple,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionElementOfImplCorpusTypeVariantList_2 = VectorConstructTransaction<
    TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>,
    AllocatorElementOfImplCorpusTypeTupleVariant,
    VectorElementOfImplCorpusTypeVariantList_2,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionList =
    VectorConstructTransaction<TupleVariant, allocator<TupleVariant>, vector<TupleVariant, allocator<TupleVariant>>>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionVariantVariant = VectorConstructTransaction<
    TupleList<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>,
    AllocatorTuple,
    VectorTupleVariant,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionU8TupleAllocator = VectorConstructTransaction<
    TupleU8ListU8,
    allocator<TupleU8ListU8>,
    vector<TupleU8ListU8, allocator<TupleU8ListU8>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionTupleTupleList = VectorConstructTransaction<
    TupleList<list<VariantVariant, allocator<VariantVariant>>>,
    AllocatorVariant,
    VectorVariantList,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionStringTupleCopyableAny = VectorConstructTransaction<
    TupleStringBasicStringCopyableAny,
    allocator<TupleStringBasicStringCopyableAny>,
    vector<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionStringTupleStringBasicString = VectorConstructTransaction<
    TupleStringBasicStringString,
    allocator<TupleStringBasicStringString>,
    vector<TupleStringBasicStringString, allocator<TupleStringBasicStringString>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionStringTupleStringTuple = VectorConstructTransaction<
    TupleStringBasicStringI8,
    allocator<TupleStringBasicStringI8>,
    vector<TupleStringBasicStringI8, allocator<TupleStringBasicStringI8>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionCopyableAnyTupleTuple = VectorConstructTransaction<
    TupleCopyableAnyTupleCopyableAny,
    allocator<TupleCopyableAnyTupleCopyableAny>,
    vector<TupleCopyableAnyTupleCopyableAny, allocator<TupleCopyableAnyTupleCopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionCopyableAnyTupleTupleTuple = VectorConstructTransaction<
    TupleTuple<TupleCopyableAny>,
    allocator<TupleTuple<TupleCopyableAny>>,
    VectorCopyableAnyTupleTuple_2,
>;

pub type VectorConstructTransactionElementOfImplCorpusTypeTupleTuple = VectorConstructTransaction<
    TupleTuple<tuple_1_4>,
    allocator<TupleTuple<tuple_1_4>>,
    VectorElementOfImplCorpusTypeTuple,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionTupleTupleList_2 =
    VectorConstructTransaction<TupleU8Tuple, allocator<TupleU8Tuple>, vector<TupleU8Tuple, allocator<TupleU8Tuple>>>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionTupleTupleVariant = VectorConstructTransaction<
    TupleElementOfImplCorpusTypeTuple,
    allocator<TupleElementOfImplCorpusTypeTuple>,
    vector<TupleElementOfImplCorpusTypeTuple, allocator<TupleElementOfImplCorpusTypeTuple>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionI8TupleVariant = VectorConstructTransaction<
    TupleI8Variant,
    allocator<TupleI8Variant>,
    vector<TupleI8Variant, allocator<TupleI8Variant>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionElementOfImplCorpusTypeTupleVariant = VectorConstructTransaction<
    crate::lib::tuple::TupleElementOfImplCorpusTypeVariant,
    allocator<crate::lib::tuple::TupleElementOfImplCorpusTypeVariant>,
    vector<
        crate::lib::tuple::TupleElementOfImplCorpusTypeVariant,
        allocator<crate::lib::tuple::TupleElementOfImplCorpusTypeVariant>,
    >,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionElementOfImplCorpusTypeVariantAllocator = VectorConstructTransaction<
    TupleElementOfImplCorpusTypeVariant,
    allocator<TupleElementOfImplCorpusTypeVariant>,
    vector<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionVariantListTuple = VectorConstructTransaction<
    TupleElementOfImplCorpusTypeVariantList,
    allocator<TupleElementOfImplCorpusTypeVariantList>,
    vector<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionElementOfImplCorpusTypeVariantVariant = VectorConstructTransaction<
    TupleElementOfImplCorpusTypeVariantVariant,
    allocator<TupleElementOfImplCorpusTypeVariantVariant>,
    vector<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionFlagTuple = VectorConstructTransaction<
    TupleFlagVariant,
    allocator<TupleFlagVariant>,
    vector<TupleFlagVariant, allocator<TupleFlagVariant>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionI32VectorTuple = VectorConstructTransaction<
    TupleI32VectorI32,
    allocator<TupleI32VectorI32>,
    vector<TupleI32VectorI32, allocator<TupleI32VectorI32>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionU8Tuple = VectorConstructTransaction<
    TupleU8ElementOfImplCorpusType,
    allocator<TupleU8ElementOfImplCorpusType>,
    vector<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>,
>;

pub type VectorConstructTransactionU32Tuple =
    VectorConstructTransaction<tuple_1_5, allocator<tuple_1_5>, vector<tuple_1_5, allocator<tuple_1_5>>>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionMutexTestThread = VectorConstructTransaction<
    unique_ptr<MutexTestThread, default_delete<MutexTestThread>>,
    allocator<unique_ptr<MutexTestThread, default_delete<MutexTestThread>>>,
    VectorMutexTestThread,
>;

pub type VectorConstructTransactionTask = VectorConstructTransaction<
    unique_ptr<Task, default_delete<Task>>,
    allocator<unique_ptr<Task, default_delete<Task>>>,
    VectorTask,
>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionTraceBufferChunk = VectorConstructTransaction<
    unique_ptr<TraceBufferChunk, default_delete<TraceBufferChunk>>,
    allocator<unique_ptr<TraceBufferChunk, default_delete<TraceBufferChunk>>>,
    VectorTraceBufferChunk,
>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionV8InspectorSessionInspectable = VectorConstructTransaction<
    unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>,
    allocator<unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>>,
    VectorV8InspectorSessionInspectable,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionI8Variant =
    VectorConstructTransaction<variant_2<__traits<i8, ElementOfImplCorpusType>, UnionI8>, AllocatorI8, VectorI8Variant>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionCopyableAnyVariant = VectorConstructTransaction<
    VariantCopyableAny,
    allocator<VariantCopyableAny>,
    vector<VariantCopyableAny, allocator<VariantCopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionCopyableAnyVariantList = VectorConstructTransaction<
    variant<TraitsString, CopyConstructorStringTuple>,
    allocator<variant<TraitsString, CopyConstructorStringTuple>>,
    VectorCopyableAnyVariant,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionElementOfImplCorpusTypeAllocatorVariantElementOfImplCorpusType =
    VectorConstructTransaction<
        variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
        allocator<variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>>,
        VectorElementOfImplCorpusTypeVariantElementOfImplCorpusType,
    >;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionElementOfImplCorpusTypeAllocatorVariantI32 = VectorConstructTransaction<
    variant_2<__traits<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
    AllocatorElementOfImplCorpusTypeVariantI32,
    VectorElementOfImplCorpusTypeVariantI32,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionElementOfImplCorpusTypeAllocatorVariantI8U8 = VectorConstructTransaction<
    VariantI8TupleU8,
    allocator<VariantI8TupleU8>,
    vector<VariantI8TupleU8, allocator<VariantI8TupleU8>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionElementOfImplCorpusTypeAllocatorVariantI8U16 = VectorConstructTransaction<
    VariantI8TupleU16,
    allocator<VariantI8TupleU16>,
    vector<VariantI8TupleU16, allocator<VariantI8TupleU16>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionElementOfImplCorpusTypeAllocatorVariantU32 = VectorConstructTransaction<
    variant_2<__traits<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
    AllocatorElementOfImplCorpusTypeVariantU32,
    VectorElementOfImplCorpusTypeVariantU32,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionElementOfImplCorpusTypeVariant = VectorConstructTransaction<
    variant_3<8, CopyAssignmentElementOfImplCorpusType>,
    allocator<variant_3<8, CopyAssignmentElementOfImplCorpusType>>,
    VectorElementOfImplCorpusTypeVariant,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionTupleVariantElementOfImplCorpusType = VectorConstructTransaction<
    VariantElementOfImplCorpusType,
    allocator<VariantElementOfImplCorpusType>,
    vector<VariantElementOfImplCorpusType, allocator<VariantElementOfImplCorpusType>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionTupleVariantList = VectorConstructTransaction<
    VariantVariant,
    allocator<VariantVariant>,
    vector<VariantVariant, allocator<VariantVariant>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionElementOfImplCorpusTypeVariantVariant_2 = VectorConstructTransaction<
    variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
    allocator<variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>>,
    VectorElementOfImplCorpusTypeVariantVariant_2,
>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionHistogramUpdate = VectorConstructTransaction<
    VariantStatsCounterUpdate,
    allocator<VariantStatsCounterUpdate>,
    vector<VariantStatsCounterUpdate, allocator<VariantStatsCounterUpdate>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionFlagAllocator = VectorConstructTransaction<
    variant_2<__traits<regexp_flags::Flag, regexp_flags::Flag>, UnionFlag>,
    AllocatorFlag,
    VectorFlagVariant,
>;

#[cfg(feature = "testing")]
pub type VectorConstructTransactionWasmValueVariant = VectorConstructTransaction<
    variant_2<__traits<WasmValue, PrintSymbol>, UnionWasmValuePrintSymbol>,
    AllocatorWasmValue,
    VectorWasmValueVariant,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionLastEdgeAndCounterVector = VectorConstructTransaction<
    vector<LastEdgeAndCounter, allocator<LastEdgeAndCounter>>,
    allocator<vector<LastEdgeAndCounter, allocator<LastEdgeAndCounter>>>,
    VectorLastEdgeAndCounter,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionBoolVector =
    VectorConstructTransaction<VectorBool, allocator<VectorBool>, vector<VectorBool, allocator<VectorBool>>>;

pub type VectorConstructTransactionF64Vector =
    VectorConstructTransaction<vector<f64, allocator<f64>>, allocator<vector<f64, allocator<f64>>>, VectorF64Vector>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionRegexpDFAEdgeVector = VectorConstructTransaction<
    vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>,
    allocator<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>,
    VectorRegexpDFAEdge,
>;

pub type VectorConstructTransactionI32VectorAllocator =
    VectorConstructTransaction<vector<i32, allocator<i32>>, allocator<vector<i32, allocator<i32>>>, VectorI32Vector>;

pub type VectorConstructTransactionIsizeVector = VectorConstructTransaction<
    vector<isize, allocator<isize>>,
    allocator<vector<isize, allocator<isize>>>,
    VectorIsizeVector,
>;

pub type VectorConstructTransactionStringVector = VectorConstructTransaction<
    vector<string, allocator<string>>,
    allocator<vector<string, allocator<string>>>,
    VectorStringVector,
>;

#[cfg(feature = "testing")]
pub type VectorConstructTransactionEditTypeVector = VectorConstructTransaction<
    vector<EditType, allocator<EditType>>,
    allocator<vector<EditType, allocator<EditType>>>,
    VectorEditType,
>;

pub type VectorConstructTransactionU8Vector =
    VectorConstructTransaction<vector<u8, allocator<u8>>, allocator<vector<u8, allocator<u8>>>, VectorU8Vector>;

pub type VectorConstructTransactionU16Vector =
    VectorConstructTransaction<vector<u16, allocator<u16>>, allocator<vector<u16, allocator<u16>>>, VectorU16Vector>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionNodeVector = VectorConstructTransaction<
    vector<*mut Node, allocator<*mut Node>>,
    allocator<vector<*mut Node, allocator<*mut Node>>>,
    VectorNodeVector,
>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionValueTypeVector = VectorConstructTransaction<
    vector<ValueType, allocator<ValueType>>,
    allocator<vector<ValueType, allocator<ValueType>>>,
    VectorValueType,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionNodeMatcher =
    VectorConstructTransaction<Matcher<*mut Node>, allocator<Matcher<*mut Node>>, VectorNodeMatcher>;

#[cfg(feature = "testing")]
pub type VectorConstructTransactionTestSuite = VectorConstructTransaction<
    *mut TestSuite,
    allocator<*mut TestSuite>,
    vector<*mut TestSuite, allocator<*mut TestSuite>>,
>;

#[cfg(feature = "testing")]
pub type VectorConstructTransactionExpectationBase_2 = VectorConstructTransaction<
    *mut ExpectationBase,
    allocator<*mut ExpectationBase>,
    vector<*mut ExpectationBase, allocator<*mut ExpectationBase>>,
>;

#[cfg(feature = "testing")]
pub type VectorConstructTransactionEditTypeAllocator =
    VectorConstructTransaction<EditType, allocator<EditType>, vector<EditType, allocator<EditType>>>;

pub type VectorConstructTransactionU32Allocator =
    VectorConstructTransaction<u32, allocator<u32>, vector<u32, allocator<u32>>>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionUsizeStrongRootAllocator =
    VectorConstructTransaction<usize, StrongRootAllocatorUsize, vector_2<usize, StrongRootAllocatorUsize>>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionDefaultExportKind = VectorConstructTransaction<
    DefaultExportKind,
    allocator<DefaultExportKind>,
    vector<DefaultExportKind, allocator<DefaultExportKind>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionDriverActionKind = VectorConstructTransaction<
    DriverActionKind,
    allocator<DriverActionKind>,
    vector<DriverActionKind, allocator<DriverActionKind>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionDriverActionSpec = VectorConstructTransaction<
    DriverActionSpec,
    allocator<DriverActionSpec>,
    vector<DriverActionSpec, allocator<DriverActionSpec>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionEdgeKind =
    VectorConstructTransaction<EdgeKind, allocator<EdgeKind>, vector<EdgeKind, allocator<EdgeKind>>>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionEdgeSpec =
    VectorConstructTransaction<EdgeSpec, allocator<EdgeSpec>, vector<EdgeSpec, allocator<EdgeSpec>>>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionOpKind =
    VectorConstructTransaction<OpKind, allocator<OpKind>, vector<OpKind, allocator<OpKind>>>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionSourceModuleSpec = VectorConstructTransaction<
    SourceModuleSpec,
    allocator<SourceModuleSpec>,
    vector<SourceModuleSpec, allocator<SourceModuleSpec>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionStmtSpec =
    VectorConstructTransaction<StmtSpec, allocator<StmtSpec>, vector<StmtSpec, allocator<StmtSpec>>>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionSyntheticModuleKind = VectorConstructTransaction<
    SyntheticModuleKind,
    allocator<SyntheticModuleKind>,
    vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionThenSettleKind = VectorConstructTransaction<
    ThenSettleKind,
    allocator<ThenSettleKind>,
    vector<ThenSettleKind, allocator<ThenSettleKind>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionWrapperKind =
    VectorConstructTransaction<WrapperKind, allocator<WrapperKind>, vector<WrapperKind, allocator<WrapperKind>>>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionAllocationProfileAllocation = VectorConstructTransaction<
    AllocationProfileAllocation,
    allocator<AllocationProfileAllocation>,
    vector<AllocationProfileAllocation, allocator<AllocationProfileAllocation>>,
>;

#[cfg(feature = "cctest")]
pub type VectorConstructTransactionAllocationProfileNode = VectorConstructTransaction<
    *mut AllocationProfileNode,
    allocator<*mut AllocationProfileNode>,
    vector<*mut AllocationProfileNode, allocator<*mut AllocationProfileNode>>,
>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionAllocationProfileSample = VectorConstructTransaction<
    AllocationProfileSample,
    allocator<AllocationProfileSample>,
    vector<AllocationProfileSample, allocator<AllocationProfileSample>>,
>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionCpuProfileDeoptFrame = VectorConstructTransaction<
    CpuProfileDeoptFrame,
    allocator<CpuProfileDeoptFrame>,
    vector<CpuProfileDeoptFrame, allocator<CpuProfileDeoptFrame>>,
>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionLineTick =
    VectorConstructTransaction<LineTick, allocator<LineTick>, vector<LineTick, allocator<LineTick>>>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionFunction =
    VectorConstructTransaction<Global<Function>, allocator<Global<Function>>, VectorFunction>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionStringLocal =
    VectorConstructTransaction<Local<String>, allocator<Local<String>>, VectorStringLocal>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionMemoryRange =
    VectorConstructTransaction<MemoryRange, allocator<MemoryRange>, vector<MemoryRange, allocator<MemoryRange>>>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionFlexibleExternalSourceStreamChunk = VectorConstructTransaction<
    FlexibleExternalSourceStreamChunk,
    allocator<FlexibleExternalSourceStreamChunk>,
    vector<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>,
>;

#[cfg(feature = "cctest")]
pub type VectorConstructTransactionScriptData = VectorConstructTransaction<
    StackTraceScriptData,
    allocator<StackTraceScriptData>,
    vector<StackTraceScriptData, allocator<StackTraceScriptData>>,
>;

#[cfg(feature = "cctest")]
pub type VectorConstructTransactionScriptIdAndContext = VectorConstructTransaction<
    ScriptIdAndContext,
    allocator<ScriptIdAndContext>,
    vector<ScriptIdAndContext, allocator<ScriptIdAndContext>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionObjectTracedReference = VectorConstructTransaction<
    TracedReference<v8_object::Object>,
    allocator<TracedReference<v8_object::Object>>,
    VectorObjectTracedReference,
>;

pub type VectorConstructTransactionAddressRegion = VectorConstructTransaction<
    AddressRegion,
    allocator<AddressRegion>,
    vector<AddressRegion, allocator<AddressRegion>>,
>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionExternalReferenceKind = VectorConstructTransaction<
    DiscriminatedUnionExternalReferenceKind,
    allocator<DiscriminatedUnionExternalReferenceKind>,
    vector<DiscriminatedUnionExternalReferenceKind, allocator<DiscriminatedUnionExternalReferenceKind>>,
>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionOpIndex =
    VectorConstructTransaction<SmallVector<OpIndex, 2>, allocator<SmallVector<OpIndex, 2>>, VectorOpIndex>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionJSDispatchHandle = VectorConstructTransaction<
    JSDispatchHandle,
    allocator<JSDispatchHandle>,
    vector<JSDispatchHandle, allocator<JSDispatchHandle>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionSharedFlag =
    VectorConstructTransaction<SharedFlag, allocator<SharedFlag>, vector<SharedFlag, allocator<SharedFlag>>>;

pub type VectorConstructTransactionThreadId =
    VectorConstructTransaction<ThreadId, allocator<ThreadId>, vector<ThreadId, allocator<ThreadId>>>;

pub type VectorConstructTransactionI8UniqueArray =
    VectorConstructTransaction<UniqueArray<i8>, allocator<UniqueArray<i8>>, VectorI8UniqueArray>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionTestClass1 =
    VectorConstructTransaction<TestClass1, allocator<TestClass1>, vector<TestClass1, allocator<TestClass1>>>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionScopeType = VectorConstructTransaction<
    ScopeIteratorScopeType,
    allocator<ScopeIteratorScopeType>,
    vector<ScopeIteratorScopeType, allocator<ScopeIteratorScopeType>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionObjectRequest = VectorConstructTransaction<
    ObjectRequest,
    allocator<ObjectRequest>,
    vector<ObjectRequest, allocator<ObjectRequest>>,
>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionPatternItem =
    VectorConstructTransaction<PatternItem, allocator<PatternItem>, vector<PatternItem, allocator<PatternItem>>>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionPatternMap =
    VectorConstructTransaction<PatternMap, allocator<PatternMap>, vector<PatternMap, allocator<PatternMap>>>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionSnapshotScopeId = VectorConstructTransaction<
    SnapshotScopeId,
    allocator<SnapshotScopeId>,
    vector<SnapshotScopeId, allocator<SnapshotScopeId>>,
>;

#[cfg(feature = "cctest")]
pub type VectorConstructTransactionCodeEntry = VectorConstructTransaction<
    *mut CodeEntry,
    allocator<*mut CodeEntry>,
    vector<*mut CodeEntry, allocator<*mut CodeEntry>>,
>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionCoverageBlock = VectorConstructTransaction<
    CoverageBlock,
    allocator<CoverageBlock>,
    vector<CoverageBlock, allocator<CoverageBlock>>,
>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionDeoptimizationLiteral = VectorConstructTransaction<
    DeoptimizationLiteral,
    allocator<DeoptimizationLiteral>,
    vector<DeoptimizationLiteral, allocator<DeoptimizationLiteral>>,
>;

#[cfg(feature = "tests")]
pub type VectorConstructTransactionJSFunction = VectorConstructTransaction<
    DirectHandleUnchecked<JSFunction>,
    allocator<DirectHandleUnchecked<JSFunction>>,
    VectorJSFunctionDirectHandleUnchecked,
>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionJSMessageObject = VectorConstructTransaction<
    DirectHandleUnchecked<JSMessageObject>,
    allocator<DirectHandleUnchecked<JSMessageObject>>,
    VectorJSMessageObject,
>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionObjectDirectHandleUnchecked = VectorConstructTransaction<
    DirectHandleUnchecked<Object>,
    allocator<DirectHandleUnchecked<Object>>,
    VectorObjectDirectHandleUnchecked,
>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionSourceTextModule = VectorConstructTransaction<
    DirectHandleUnchecked<SourceTextModule>,
    allocator<DirectHandleUnchecked<SourceTextModule>>,
    VectorSourceTextModule,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionStringDirectHandleUnchecked = VectorConstructTransaction<
    DirectHandleUnchecked<crate::src::objects::string::String>,
    allocator<DirectHandleUnchecked<crate::src::objects::string::String>>,
    VectorStringDirectHandleUnchecked,
>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionWasmTagObject = VectorConstructTransaction<
    DirectHandleUnchecked<WasmTagObject>,
    allocator<DirectHandleUnchecked<WasmTagObject>>,
    VectorWasmTagObject,
>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionBuiltinLookupEntry = VectorConstructTransaction<
    BuiltinLookupEntry,
    allocator<BuiltinLookupEntry>,
    vector<BuiltinLookupEntry, allocator<BuiltinLookupEntry>>,
>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionLayoutDescription = VectorConstructTransaction<
    LayoutDescription,
    allocator<LayoutDescription>,
    vector<LayoutDescription, allocator<LayoutDescription>>,
>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type VectorConstructTransactionFlag =
    VectorConstructTransaction<Flag, allocator<Flag>, vector<Flag, allocator<Flag>>>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionFlagAndName =
    VectorConstructTransaction<FlagAndName, allocator<FlagAndName>, vector<FlagAndName, allocator<FlagAndName>>>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionFunctionLiteral = VectorConstructTransaction<
    *mut FunctionLiteral,
    allocator<*mut FunctionLiteral>,
    vector<*mut FunctionLiteral, allocator<*mut FunctionLiteral>>,
>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionGlobalHandlesNode = VectorConstructTransaction<
    *mut GlobalHandlesNode,
    allocator<*mut GlobalHandlesNode>,
    vector<*mut GlobalHandlesNode, allocator<*mut GlobalHandlesNode>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionFixedArrayHandle =
    VectorConstructTransaction<Handle<FixedArray>, allocator<Handle<FixedArray>>, VectorFixedArrayHandle>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionJSArray =
    VectorConstructTransaction<Handle<JSArray>, allocator<Handle<JSArray>>, VectorJSArray>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionObjectHandle =
    VectorConstructTransaction<Handle<Object>, allocator<Handle<Object>>, VectorObjectHandle>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionHeapEntry = VectorConstructTransaction<
    *mut HeapEntry,
    allocator<*mut HeapEntry>,
    vector<*mut HeapEntry, allocator<*mut HeapEntry>>,
>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionHeapGraphEdge = VectorConstructTransaction<
    *mut HeapGraphEdge,
    allocator<*mut HeapGraphEdge>,
    vector<*mut HeapGraphEdge, allocator<*mut HeapGraphEdge>>,
>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionICInfo =
    VectorConstructTransaction<ICInfo, allocator<ICInfo>, vector<ICInfo, allocator<ICInfo>>>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionFixedArrayLocalUnchecked = VectorConstructTransaction<
    LocalUnchecked<v8_data::FixedArray>,
    allocator<LocalUnchecked<v8_data::FixedArray>>,
    VectorFixedArrayLocalUnchecked,
>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionMessage =
    VectorConstructTransaction<LocalUnchecked<Message>, allocator<LocalUnchecked<Message>>, VectorMessage>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionModuleLocalUnchecked =
    VectorConstructTransaction<LocalUnchecked<Module>, allocator<LocalUnchecked<Module>>, VectorModuleLocalUnchecked>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionValueLocalUnchecked = VectorConstructTransaction<
    LocalUnchecked<v8_value::Value>,
    allocator<LocalUnchecked<v8_value::Value>>,
    VectorValueLocalUnchecked,
>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionMachineRepresentation = VectorConstructTransaction<
    MachineRepresentation,
    allocator<MachineRepresentation>,
    vector<MachineRepresentation, allocator<MachineRepresentation>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionMachineType =
    VectorConstructTransaction<MachineType, allocator<MachineType>, vector<MachineType, allocator<MachineType>>>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionPooledVirtualMemory = VectorConstructTransaction<
    PooledVirtualMemory,
    allocator<PooledVirtualMemory>,
    vector<PooledVirtualMemory, allocator<PooledVirtualMemory>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionMicrotaskQueueTestConfig = VectorConstructTransaction<
    MicrotaskQueueTestConfig,
    allocator<MicrotaskQueueTestConfig>,
    vector<MicrotaskQueueTestConfig, allocator<MicrotaskQueueTestConfig>>,
>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionMutablePage = VectorConstructTransaction<
    *mut MutablePage,
    allocator<*mut MutablePage>,
    vector<*mut MutablePage, allocator<*mut MutablePage>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionNumberFormatSpan = VectorConstructTransaction<
    NumberFormatSpan,
    allocator<NumberFormatSpan>,
    vector<NumberFormatSpan, allocator<NumberFormatSpan>>,
>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionPooledPage =
    VectorConstructTransaction<PooledPage, allocator<PooledPage>, vector<PooledPage, allocator<PooledPage>>>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionPositionTableEntry = VectorConstructTransaction<
    PositionTableEntry,
    allocator<PositionTableEntry>,
    vector<PositionTableEntry, allocator<PositionTableEntry>>,
>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionPropertyDescriptor = VectorConstructTransaction<
    property_descriptor::PropertyDescriptor,
    allocator<property_descriptor::PropertyDescriptor>,
    vector<property_descriptor::PropertyDescriptor, allocator<property_descriptor::PropertyDescriptor>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionPropertyDetails = VectorConstructTransaction<
    PropertyDetails,
    allocator<PropertyDetails>,
    vector<PropertyDetails, allocator<PropertyDetails>>,
>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionReadOnlyPage = VectorConstructTransaction<
    *mut ReadOnlyPage,
    allocator<*mut ReadOnlyPage>,
    vector<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionFunctionId =
    VectorConstructTransaction<FunctionId, allocator<FunctionId>, vector<FunctionId, allocator<FunctionId>>>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionSerializeEmbedderFieldsCallback = VectorConstructTransaction<
    SerializeEmbedderFieldsCallback,
    allocator<SerializeEmbedderFieldsCallback>,
    vector<SerializeEmbedderFieldsCallback, allocator<SerializeEmbedderFieldsCallback>>,
>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionContext =
    VectorConstructTransaction<Tagged<contexts::Context>, allocator<Tagged<contexts::Context>>, VectorContextTagged>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionHeapObject = VectorConstructTransaction<
    TaggedHeapObject,
    allocator<TaggedHeapObject>,
    vector<TaggedHeapObject, allocator<TaggedHeapObject>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionObjectTagged =
    VectorConstructTransaction<TaggedObject, allocator<TaggedObject>, vector<TaggedObject, allocator<TaggedObject>>>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionTaggedImpl = VectorConstructTransaction<
    TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>,
    allocator<TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>>,
    VectorTaggedImpl,
>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionTracedNodeBlock = VectorConstructTransaction<
    *mut TracedNodeBlock,
    allocator<*mut TracedNodeBlock>,
    vector<*mut TracedNodeBlock, allocator<*mut TracedNodeBlock>>,
>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionTranslatedFrameIterator = VectorConstructTransaction<
    TranslatedFrameIterator,
    allocator<TranslatedFrameIterator>,
    vector<TranslatedFrameIterator, allocator<TranslatedFrameIterator>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionParameterType = VectorConstructTransaction<
    ParameterType,
    allocator<ParameterType>,
    vector<ParameterType, allocator<ParameterType>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionAllocatedOperand = VectorConstructTransaction<
    AllocatedOperand,
    allocator<AllocatedOperand>,
    vector<AllocatedOperand, allocator<AllocatedOperand>>,
>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionCaseInfo =
    VectorConstructTransaction<CaseInfo, allocator<CaseInfo>, vector<CaseInfo, allocator<CaseInfo>>>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionConstantOperand = VectorConstructTransaction<
    ConstantOperand,
    allocator<ConstantOperand>,
    vector<ConstantOperand, allocator<ConstantOperand>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionElementAccess = VectorConstructTransaction<
    ElementAccess,
    allocator<ElementAccess>,
    vector<ElementAccess, allocator<ElementAccess>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionInstructionOperand = VectorConstructTransaction<
    InstructionOperand,
    allocator<InstructionOperand>,
    vector<InstructionOperand, allocator<InstructionOperand>>,
>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionNodeAllocator_2 =
    VectorConstructTransaction<*mut Node, allocator<*mut Node>, vector<*mut Node, allocator<*mut Node>>>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionTypeAllocator = VectorConstructTransaction<
    turbofan_types::Type,
    allocator<turbofan_types::Type>,
    vector<turbofan_types::Type, allocator<turbofan_types::Type>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionWriteBarrierKind = VectorConstructTransaction<
    WriteBarrierKind,
    allocator<WriteBarrierKind>,
    vector<WriteBarrierKind, allocator<WriteBarrierKind>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionSharedOperator = VectorConstructTransaction<
    SharedOperator,
    allocator<SharedOperator>,
    vector<SharedOperator, allocator<SharedOperator>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionSharedOperator_2 = VectorConstructTransaction<
    js_operator_unittest::SharedOperator,
    allocator<js_operator_unittest::SharedOperator>,
    vector<js_operator_unittest::SharedOperator, allocator<js_operator_unittest::SharedOperator>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionPureOperator =
    VectorConstructTransaction<PureOperator, allocator<PureOperator>, vector<PureOperator, allocator<PureOperator>>>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionBinaryOperation = VectorConstructTransaction<
    BinaryOperation,
    allocator<BinaryOperation>,
    vector<BinaryOperation, allocator<BinaryOperation>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionLoadWithToInt64Extension = VectorConstructTransaction<
    LoadWithToInt64Extension,
    allocator<LoadWithToInt64Extension>,
    vector<LoadWithToInt64Extension, allocator<LoadWithToInt64Extension>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionMachInst2 =
    VectorConstructTransaction<MachInst2, allocator<MachInst2>, vector<MachInst2, allocator<MachInst2>>>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionMemoryAccess =
    VectorConstructTransaction<MemoryAccess, allocator<MemoryAccess>, vector<MemoryAccess, allocator<MemoryAccess>>>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionAddOrSub128 =
    VectorConstructTransaction<AddOrSub128, allocator<AddOrSub128>, vector<AddOrSub128, allocator<AddOrSub128>>>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionArchShuffle =
    VectorConstructTransaction<ArchShuffle, allocator<ArchShuffle>, vector<ArchShuffle, allocator<ArchShuffle>>>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionBoundedLoop =
    VectorConstructTransaction<BoundedLoop, allocator<BoundedLoop>, vector<BoundedLoop, allocator<BoundedLoop>>>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionBoundedPartialLoop = VectorConstructTransaction<
    BoundedPartialLoop,
    allocator<BoundedPartialLoop>,
    vector<BoundedPartialLoop, allocator<BoundedPartialLoop>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionFloat32Type =
    VectorConstructTransaction<Float32Type, allocator<Float32Type>, vector<Float32Type, allocator<Float32Type>>>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionFloat64Type =
    VectorConstructTransaction<Float64Type, allocator<Float64Type>, vector<Float64Type, allocator<Float64Type>>>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionOverflowBinopOp = VectorConstructTransaction<
    OverflowBinopOp,
    allocator<OverflowBinopOp>,
    vector<OverflowBinopOp, allocator<OverflowBinopOp>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionShuffleWithZeroInput = VectorConstructTransaction<
    ShuffleWithZeroInput,
    allocator<ShuffleWithZeroInput>,
    vector<ShuffleWithZeroInput, allocator<ShuffleWithZeroInput>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionSwizzleConstants = VectorConstructTransaction<
    SwizzleConstants,
    allocator<SwizzleConstants>,
    vector<SwizzleConstants, allocator<SwizzleConstants>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionWord32Type =
    VectorConstructTransaction<Word32Type, allocator<Word32Type>, vector<Word32Type, allocator<Word32Type>>>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionWord64Type =
    VectorConstructTransaction<Word64Type, allocator<Word64Type>, vector<Word64Type, allocator<Word64Type>>>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionTestCaseData =
    VectorConstructTransaction<TestCaseData, allocator<TestCaseData>, vector<TestCaseData, allocator<TestCaseData>>>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionBasicBlock = VectorConstructTransaction<
    *mut maglev_basic_block::BasicBlock,
    allocator<*mut maglev_basic_block::BasicBlock>,
    vector<*mut maglev_basic_block::BasicBlock, allocator<*mut maglev_basic_block::BasicBlock>>,
>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionSubgraphBaseVariable = VectorConstructTransaction<
    *mut SubgraphBaseVariable<MaglevSubGraphBuilder, MaglevGraphBuilder>,
    allocator<*mut SubgraphBaseVariable<MaglevSubGraphBuilder, MaglevGraphBuilder>>,
    VectorSubgraphBaseVariable,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionNodeAllocator_3 = VectorConstructTransaction<
    *mut regexp_nodes::Node,
    allocator<*mut regexp_nodes::Node>,
    vector<*mut regexp_nodes::Node, allocator<*mut regexp_nodes::Node>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorConstructTransactionLocalLabel =
    VectorConstructTransaction<*mut Binding<LocalLabel>, allocator<*mut Binding<LocalLabel>>, VectorLocalLabel>;

#[cfg(feature = "torque_base")]
pub type VectorConstructTransactionBlock = VectorConstructTransaction<
    *mut cfg::Block,
    allocator<*mut cfg::Block>,
    vector<*mut cfg::Block, allocator<*mut cfg::Block>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorConstructTransactionClassFieldExpression = VectorConstructTransaction<
    ClassFieldExpression,
    allocator<ClassFieldExpression>,
    vector<ClassFieldExpression, allocator<ClassFieldExpression>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorConstructTransactionConditionalAnnotation = VectorConstructTransaction<
    ConditionalAnnotation,
    allocator<ConditionalAnnotation>,
    vector<ConditionalAnnotation, allocator<ConditionalAnnotation>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorConstructTransactionDeclarable = VectorConstructTransaction<
    *mut Declarable,
    allocator<*mut Declarable>,
    vector<*mut Declarable, allocator<*mut Declarable>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorConstructTransactionDeclaration = VectorConstructTransaction<
    *mut Declaration,
    allocator<*mut Declaration>,
    vector<*mut Declaration, allocator<*mut Declaration>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorConstructTransactionDefinitionLocation = VectorConstructTransaction<
    DefinitionLocation,
    allocator<DefinitionLocation>,
    vector<DefinitionLocation, allocator<DefinitionLocation>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorConstructTransactionExpression_2 = VectorConstructTransaction<
    *mut crate::src::torque::ast::Expression,
    allocator<*mut crate::src::torque::ast::Expression>,
    vector<*mut crate::src::torque::ast::Expression, allocator<*mut crate::src::torque::ast::Expression>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorConstructTransactionField =
    VectorConstructTransaction<Field, allocator<Field>, vector<Field, allocator<Field>>>;

#[cfg(feature = "torque_base")]
pub type VectorConstructTransactionInstruction =
    VectorConstructTransaction<Instruction, allocator<Instruction>, vector<Instruction, allocator<Instruction>>>;

#[cfg(feature = "torque_base")]
pub type VectorConstructTransactionSourceId =
    VectorConstructTransaction<SourceId, allocator<SourceId>, vector<SourceId, allocator<SourceId>>>;

#[cfg(feature = "torque_base")]
pub type VectorConstructTransactionSourcePosition = VectorConstructTransaction<
    SourcePosition,
    allocator<SourcePosition>,
    vector<SourcePosition, allocator<SourcePosition>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorConstructTransactionStatement_2 = VectorConstructTransaction<
    *mut crate::src::torque::ast::Statement,
    allocator<*mut crate::src::torque::ast::Statement>,
    vector<*mut crate::src::torque::ast::Statement, allocator<*mut crate::src::torque::ast::Statement>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorConstructTransactionSymbol =
    VectorConstructTransaction<*mut Symbol, allocator<*mut Symbol>, vector<*mut Symbol, allocator<*mut Symbol>>>;

#[cfg(feature = "torque_base")]
pub type VectorConstructTransactionTypeChecker =
    VectorConstructTransaction<TypeChecker, allocator<TypeChecker>, vector<TypeChecker, allocator<TypeChecker>>>;

#[cfg(feature = "torque_base")]
pub type VectorConstructTransactionTypeExpression = VectorConstructTransaction<
    *mut TypeExpression,
    allocator<*mut TypeExpression>,
    vector<*mut TypeExpression, allocator<*mut TypeExpression>>,
>;

#[cfg(feature = "torque_base")]
pub type VectorConstructTransactionVisitResult =
    VectorConstructTransaction<VisitResult, allocator<VisitResult>, vector<VisitResult, allocator<VisitResult>>>;

#[cfg(feature = "torque_base")]
pub type VectorConstructTransactionTemplateParameter = VectorConstructTransaction<
    TemplateParameter,
    allocator<TemplateParameter>,
    vector<TemplateParameter, allocator<TemplateParameter>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionBreakPoint = VectorConstructTransaction<
    BreakHandlerBreakPoint,
    allocator<BreakHandlerBreakPoint>,
    vector<BreakHandlerBreakPoint, allocator<BreakHandlerBreakPoint>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionBreakpointValues = VectorConstructTransaction<
    BreakpointValues,
    allocator<BreakpointValues>,
    vector<BreakpointValues, allocator<BreakpointValues>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionDebugSideTableEntry = VectorConstructTransaction<
    DebugSideTableEntry,
    allocator<DebugSideTableEntry>,
    vector<DebugSideTableEntry, allocator<DebugSideTableEntry>>,
>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionNameMap =
    VectorConstructTransaction<NameMap, allocator<NameMap>, vector<NameMap, allocator<NameMap>>>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionAddressType =
    VectorConstructTransaction<AddressType, allocator<AddressType>, vector<AddressType, allocator<AddressType>>>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionCanonicalTypeIndex = VectorConstructTransaction<
    CanonicalTypeIndex,
    allocator<CanonicalTypeIndex>,
    vector<CanonicalTypeIndex, allocator<CanonicalTypeIndex>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionCompileType =
    VectorConstructTransaction<CompileType, allocator<CompileType>, vector<CompileType, allocator<CompileType>>>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionCachedDebuggingCode = VectorConstructTransaction<
    CachedDebuggingCode,
    allocator<CachedDebuggingCode>,
    vector<CachedDebuggingCode, allocator<CachedDebuggingCode>>,
>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionEntryValue =
    VectorConstructTransaction<EntryValue, allocator<EntryValue>, vector<EntryValue, allocator<EntryValue>>>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionDeserializationUnit = VectorConstructTransaction<
    DeserializationUnit,
    allocator<DeserializationUnit>,
    vector<DeserializationUnit, allocator<DeserializationUnit>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionFuzzBinopOp =
    VectorConstructTransaction<FuzzBinopOp, allocator<FuzzBinopOp>, vector<FuzzBinopOp, allocator<FuzzBinopOp>>>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionFuzzExtMulPairwiseTree = VectorConstructTransaction<
    FuzzExtMulPairwiseTree,
    allocator<FuzzExtMulPairwiseTree>,
    vector<FuzzExtMulPairwiseTree, allocator<FuzzExtMulPairwiseTree>>,
>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionLiftoffVarState = VectorConstructTransaction<
    LiftoffVarState,
    allocator<LiftoffVarState>,
    vector<LiftoffVarState, allocator<LiftoffVarState>>,
>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionModuleTypeIndex = VectorConstructTransaction<
    ModuleTypeIndex,
    allocator<ModuleTypeIndex>,
    vector<ModuleTypeIndex, allocator<ModuleTypeIndex>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionNullability =
    VectorConstructTransaction<Nullability, allocator<Nullability>, vector<Nullability, allocator<Nullability>>>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionRefTypeKind =
    VectorConstructTransaction<RefTypeKind, allocator<RefTypeKind>, vector<RefTypeKind, allocator<RefTypeKind>>>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionTrapHandlerStyle = VectorConstructTransaction<
    TrapHandlerStyle,
    allocator<TrapHandlerStyle>,
    vector<TrapHandlerStyle, allocator<TrapHandlerStyle>>,
>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionTypeDefinition = VectorConstructTransaction<
    TypeDefinition,
    allocator<TypeDefinition>,
    vector<TypeDefinition, allocator<TypeDefinition>>,
>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionUnpublishedWasmCode = VectorConstructTransaction<
    UnpublishedWasmCode,
    allocator<UnpublishedWasmCode>,
    vector<UnpublishedWasmCode, allocator<UnpublishedWasmCode>>,
>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionValueTypeAllocator =
    VectorConstructTransaction<ValueType, allocator<ValueType>, vector<ValueType, allocator<ValueType>>>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionWasmCode = VectorConstructTransaction<
    *mut WasmCode,
    allocator<*mut WasmCode>,
    vector<*mut WasmCode, allocator<*mut WasmCode>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionWasmCodeRange = VectorConstructTransaction<
    WasmCodeRange,
    allocator<WasmCodeRange>,
    vector<WasmCodeRange, allocator<WasmCodeRange>>,
>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionWasmCompilationUnit = VectorConstructTransaction<
    WasmCompilationUnit,
    allocator<WasmCompilationUnit>,
    vector<WasmCompilationUnit, allocator<WasmCompilationUnit>>,
>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionWasmExport =
    VectorConstructTransaction<WasmExport, allocator<WasmExport>, vector<WasmExport, allocator<WasmExport>>>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionWasmFunction =
    VectorConstructTransaction<WasmFunction, allocator<WasmFunction>, vector<WasmFunction, allocator<WasmFunction>>>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionWasmMemory =
    VectorConstructTransaction<WasmMemory, allocator<WasmMemory>, vector<WasmMemory, allocator<WasmMemory>>>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionWasmValueAllocator =
    VectorConstructTransaction<WasmValue, allocator<WasmValue>, vector<WasmValue, allocator<WasmValue>>>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionWellKnownImport = VectorConstructTransaction<
    WellKnownImport,
    allocator<WellKnownImport>,
    vector<WellKnownImport, allocator<WellKnownImport>>,
>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionWireBytesRef =
    VectorConstructTransaction<WireBytesRef, allocator<WireBytesRef>, vector<WireBytesRef, allocator<WireBytesRef>>>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionFieldType =
    VectorConstructTransaction<FieldType, allocator<FieldType>, vector<FieldType, allocator<FieldType>>>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionModuleAllocator = VectorConstructTransaction<
    type_canonicalization_fuzztest::Module,
    allocator<type_canonicalization_fuzztest::Module>,
    vector<type_canonicalization_fuzztest::Module, allocator<type_canonicalization_fuzztest::Module>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionRecursionGroup = VectorConstructTransaction<
    RecursionGroup,
    allocator<RecursionGroup>,
    vector<RecursionGroup, allocator<RecursionGroup>>,
>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionSubType =
    VectorConstructTransaction<SubType, allocator<SubType>, vector<SubType, allocator<SubType>>>;

#[cfg(feature = "unittests")]
pub type VectorConstructTransactionValType =
    VectorConstructTransaction<ValType, allocator<ValType>, vector<ValType, allocator<ValType>>>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionDisassemblyChunk = VectorConstructTransaction<
    DisassemblyChunk,
    allocator<DisassemblyChunk>,
    vector<DisassemblyChunk, allocator<DisassemblyChunk>>,
>;

#[cfg(feature = "v8")]
pub type VectorConstructTransactionString16 =
    VectorConstructTransaction<String16, allocator<String16>, vector<String16, allocator<String16>>>;

#[cfg(feature = "testing")]
pub type VectorConstructTransactionV8URLBreakpoint = VectorConstructTransaction<
    V8URLBreakpoint,
    allocator<V8URLBreakpoint>,
    vector<V8URLBreakpoint, allocator<V8URLBreakpoint>>,
>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type VectorConstructTransactionFnAllocator = VectorConstructTransaction<
    Option<unsafe fn(*mut v8_isolate::Isolate)>,
    allocator<Option<unsafe fn(*mut v8_isolate::Isolate)>>,
    vector<Option<unsafe fn(*mut v8_isolate::Isolate)>, allocator<Option<unsafe fn(*mut v8_isolate::Isolate)>>>,
>;

pub type VectorConstructTransactionVoid = VectorConstructTransaction<
    *mut rt::c_void,
    allocator<*mut rt::c_void>,
    vector<*mut rt::c_void, allocator<*mut rt::c_void>>,
>;

impl<_Tp: Copy> NewWithZone<*mut vector<_Tp, allocator<_Tp>>, (), false, (), (), false>
    for vector<_Tp, allocator<_Tp>>
{
    #[inline(always)]
    unsafe fn new(__x: *mut Self) -> Self { vector::<_Tp, allocator<_Tp>>::new_move(__x) }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<_Tp: Copy> OpAssign<*const vector<_Tp, allocator<_Tp>>, (), (), ()> for vector<_Tp, allocator<_Tp>>
where
    VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn op_assign(this: *mut Self, __x: *const Self) -> *mut Self {
        vector::<_Tp, allocator<_Tp>>::assign_value(this, __x)
    }
}

pub trait ConstructRelativeDateTimeFormatter<_Tp, T, U, V, W, X, _Args0, _Args1, _Args2, _Args3, _Args4>:
    Sized
{
    unsafe fn construct(
        p1: allocator<_Tp>,
        __p: *mut _Tp,
        __args: T,
        __args_2: U,
        __args_3: V,
        __args_4: W,
        __args_5: X,
    );
}

impl vector<i32, allocator<i32>> {
    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_with_arg_11(this: *mut Self, __args: u32) -> *mut i32 {
        rt::scoped!(
            __split_buffer<i32>,
            v = __split_buffer::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::construct_with_arg_i32(*__vector_layout::__alloc_mut(&raw mut (*this).__layout), end, __args);
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_back_with_arg_7(this: *mut Self, __args: u32) -> *mut i32 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::construct_with_arg_i32(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_with_arg_11(this, __args);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

#[cfg(feature = "testing")]
impl VectorSetupGlobalTask {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_ptr<T: Copy>(
        this: *mut Self,
        __args: *mut *mut T,
    ) -> *mut unique_ptr<SetupGlobalTask, default_delete<SetupGlobalTask>> {
        rt::scoped!(
            __split_buffer<unique_ptr<SetupGlobalTask, default_delete<SetupGlobalTask>>>,
            v = __split_buffer::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutSetupGlobalTask::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutSetupGlobalTask::end(&raw mut v.base);
        AllocatorTraitsSetupGlobalTask::construct_ptr_move(
            *VectorLayoutSetupGlobalTask::__alloc_mut(&raw mut (*this).__layout),
            end,
            *__args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutSetupGlobalTask::__set_sentinel(&raw mut v.base, end);
        VectorLayoutSetupGlobalTask::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_ptr<T: Copy>(
        this: *mut Self,
        __args: *mut *mut T,
    ) -> *mut unique_ptr<SetupGlobalTask, default_delete<SetupGlobalTask>> {
        if Self::size(this) != Self::capacity(this) {
            AllocatorTraitsSetupGlobalTask::construct_ptr_move(
                *VectorLayoutSetupGlobalTask::__alloc_mut(&raw mut (*this).__layout),
                VectorLayoutSetupGlobalTask::__end_ptr_mut(&raw mut (*this).__layout),
                *__args,
            );
            VectorLayoutSetupGlobalTask::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_ptr(this, __args);
        }
        VectorLayoutSetupGlobalTask::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl vector<VariantI8I32, allocator<VariantI8I32>> {
    #[cfg(feature = "fuzzers")]
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_with_arg_11<_Args0: Copy, T: Copy, U: Copy, const N: usize>(
        this: *mut Self,
        __args: *mut T,
    ) -> *mut VariantI8I32
    where
        VariantI8I32: NewWithArg<T, _Args0, U, N>,
    {
        rt::scoped!(
            __split_buffer<VariantI8I32>,
            v = __split_buffer::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::construct_with_arg_i32_variant::<_Args0, _, U, N>(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[cfg(feature = "fuzzers")]
    #[inline]
    pub unsafe fn emplace_back_with_arg_7<_Args0: Copy, T: Copy, U: Copy, const N: usize>(
        this: *mut Self,
        __args: *mut T,
    ) -> *mut VariantI8I32
    where
        VariantI8I32: NewWithArg<T, _Args0, U, N>,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::construct_with_arg_i32_variant::<_Args0, _, U, N>(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                *__args,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_with_arg_11::<_Args0, _, U, N>(this, __args);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

#[cfg(feature = "testing")]
impl<T: Copy, U: Copy> vector<InstantiationInfo<T, U>, allocator<InstantiationInfo<T, U>>> {
    #[cfg(feature = "unittests")]
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_string_basic_string_fn(
        this: *mut Self,
        __args: *mut string,
        __args_2: *mut Option<unsafe fn(*mut ParamGenerator<U>)>,
        __args_3: *mut Option<unsafe fn(*mut string, *const TestParamInfo<U>)>,
        __args_4: *mut *const i8,
        __args_5: *mut i32,
    ) -> *mut InstantiationInfo<T, U>
    where
        __split_buffer<InstantiationInfo<T, U>>: rt::Destroy,
    {
        rt::scoped!(
            __split_buffer<InstantiationInfo<T, U>>,
            v = __split_buffer::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::construct_ref_ref::<string, _, _, _, _, Option<unsafe fn(*mut ParamGenerator<U>)>>(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
            __args_2,
            __args_3,
            __args_4,
            __args_5,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate_split_buffer(&raw mut (*this).__layout, &raw mut v);
        end
    }
}

impl vector<u32, allocator<u32>> {
    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_with_arg_u32(this: *mut Self, __args: u32) -> *mut u32 {
        rt::scoped!(
            __split_buffer<u32>,
            v = __split_buffer::new(
                Self::__recommend(this, vector::<u32, allocator<u32>>::size_u32(this).wrapping_add(1)),
                vector::<u32, allocator<u32>>::size_u32(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::<allocator<u32>>::construct_with_arg_ref(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_back_with_arg_u32(this: *mut Self, __args: u32) -> *mut u32 {
        if vector::<u32, allocator<u32>>::size_u32(this) != Self::capacity(this) {
            allocator_traits::<allocator<u32>>::construct_with_arg_ref(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_with_arg_u32(this, __args);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

impl vector<usize, allocator<usize>> {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_with_arg_usize(this: *mut Self, __args: usize) -> *mut usize {
        rt::scoped!(
            SplitBufferUsize,
            v = SplitBufferUsize::new_2(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::<allocator<usize>>::construct_with_arg_ref(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate_usize(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_with_arg_usize(this: *mut Self, __args: usize) -> *mut usize {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<usize>>::construct_with_arg_ref(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_with_arg_usize(this, __args);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> vector<Global<T>, allocator<Global<T>>> {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_with_2_args_2<_Args1: Copy, U: Copy>(
        this: *mut Self,
        __args: *mut *mut v8_isolate::Isolate,
        __args_2: *mut Local<T>,
    ) -> *mut Global<T>
    where
        __split_buffer<Global<T>>: rt::Destroy,
    {
        rt::scoped!(
            __split_buffer<Global<T>>,
            v = __split_buffer::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::<allocator<Global<T>>>::construct_with_2_args::<
            Global<T>,
            *mut U,
            _Args1,
            allocator<Global<T>>,
            *mut v8_isolate::Isolate,
            Local<T>,
        >(*__vector_layout::__alloc_mut(&raw mut (*this).__layout), end, *__args, *__args_2);
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate_split_buffer_3(&raw mut (*this).__layout, &raw mut v);
        end
    }
}

#[cfg(feature = "v8")]
impl vector<DiscriminatedUnionExternalReferenceKind, allocator<DiscriminatedUnionExternalReferenceKind>> {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_6<_Args0: Copy, const N: usize>(
        this: *mut Self,
        __args: _Args0,
    ) -> *mut DiscriminatedUnionExternalReferenceKind {
        rt::scoped!(
            __split_buffer<DiscriminatedUnionExternalReferenceKind>,
            v = __split_buffer::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::construct_move_external_reference_kind::<_, N>(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_5<_Args0: Copy, const N: usize>(
        this: *mut Self,
        __args: _Args0,
    ) -> *mut DiscriminatedUnionExternalReferenceKind {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::construct_move_external_reference_kind::<_, N>(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_6::<_, N>(this, __args);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> vector<ChunkedStreamChunk<T>, allocator<ChunkedStreamChunk<T>>> {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_usize(
        this: *mut Self,
        __args: *mut *const T,
        __args_2: *mut usize,
        __args_3: *mut usize,
    ) -> *mut ChunkedStreamChunk<T>
    where
        __split_buffer<ChunkedStreamChunk<T>>: rt::Destroy,
    {
        rt::scoped!(
            __split_buffer<ChunkedStreamChunk<T>>,
            v = __split_buffer::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::<allocator<ChunkedStreamChunk<T>>>::construct_with_3_args_ref(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            *__args,
            *__args_2,
            *__args_3,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate_split_buffer(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_usize(
        this: *mut Self,
        __args: *mut *const T,
        __args_2: *mut usize,
        __args_3: *mut usize,
    ) -> *mut ChunkedStreamChunk<T>
    where
        __split_buffer<ChunkedStreamChunk<T>>: rt::Destroy,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<ChunkedStreamChunk<T>>>::construct_with_3_args_ref(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                *__args,
                *__args_2,
                *__args_3,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_usize(this, __args, __args_2, __args_3);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

#[cfg(feature = "v8")]
impl vector<*mut WasmCode, allocator<*mut WasmCode>> {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_with_arg_wasm_code(
        this: *mut Self,
        __args: *mut WasmCode,
    ) -> *mut *mut WasmCode {
        rt::scoped!(
            __split_buffer<*mut WasmCode>,
            v = __split_buffer::new(
                Self::__recommend(
                    this,
                    vector::<*mut WasmCode, allocator<*mut WasmCode>>::size_wasm_code(this).wrapping_add(1)
                ),
                vector::<*mut WasmCode, allocator<*mut WasmCode>>::size_wasm_code(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::<allocator<*mut WasmCode>>::construct_with_arg_ref(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_with_arg_wasm_code(this: *mut Self, __args: *mut WasmCode) -> *mut *mut WasmCode {
        if vector::<*mut WasmCode, allocator<*mut WasmCode>>::size_wasm_code(this) != Self::capacity(this) {
            allocator_traits::<allocator<*mut WasmCode>>::construct_with_arg_ref(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_with_arg_wasm_code(this, __args);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl vector<WasmElemSegment, allocator<WasmElemSegment>> {
    #[cfg(feature = "unittests")]
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_wasm_elem_segment_status<_Args2: Copy, T: Copy>(
        this: *mut Self,
        __args: WasmElemSegmentStatus,
        __args_2: SharedFlag,
        __args_3: T,
        __args_4: ElementType,
        __args_5: i32,
        __args_6: i32,
    ) -> *mut WasmElemSegment
    where
        *mut WasmElemSegment: ConstructAtJumpTablePatcher<
                WasmElemSegmentStatus,
                SharedFlag,
                T,
                ElementType,
                i32,
                i32,
                SharedFlag,
                _Args2,
                ElementType,
                i32,
            >,
    {
        rt::scoped!(
            __split_buffer<WasmElemSegment>,
            v = __split_buffer::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::<allocator<WasmElemSegment>>::construct_2::<
            WasmElemSegment,
            WasmElemSegmentStatus,
            SharedFlag,
            _Args2,
            ElementType,
            i32,
            i32,
            SharedFlag,
            T,
            ElementType,
            i32,
        >(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
            __args_2,
            __args_3,
            __args_4,
            __args_5,
            __args_6,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn emplace_back_wasm_elem_segment_status<_Args2: Copy, T: Copy>(
        this: *mut Self,
        __args: WasmElemSegmentStatus,
        __args_2: SharedFlag,
        __args_3: T,
        __args_4: ElementType,
        __args_5: i32,
        __args_6: i32,
    ) -> *mut WasmElemSegment
    where
        *mut WasmElemSegment: ConstructAtJumpTablePatcher<
                WasmElemSegmentStatus,
                SharedFlag,
                T,
                ElementType,
                i32,
                i32,
                SharedFlag,
                _Args2,
                ElementType,
                i32,
            >,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<WasmElemSegment>>::construct_2::<
                WasmElemSegment,
                WasmElemSegmentStatus,
                SharedFlag,
                _Args2,
                ElementType,
                i32,
                i32,
                SharedFlag,
                T,
                ElementType,
                i32,
            >(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
                __args_2,
                __args_3,
                __args_4,
                __args_5,
                __args_6,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_wasm_elem_segment_status::<_Args2, _>(
                this, __args, __args_2, __args_3, __args_4, __args_5, __args_6,
            );
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

#[cfg(feature = "v8")]
impl vector<String16, allocator<String16>> {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_i8_array<const N: usize>(
        this: *mut Self,
        __args: *const [i8; N],
    ) -> *mut String16 {
        rt::scoped!(
            __split_buffer<String16>,
            v = __split_buffer::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::<allocator<String16>>::construct_i8_array(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate_split_buffer(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_i8_array<const N: usize>(this: *mut Self, __args: *const [i8; N]) -> *mut String16 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<String16>>::construct_i8_array(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_i8_array(this, __args);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(vector<free_list_unittest::Block, allocator<free_list_unittest::Block>> as EmplaceBackSlowPath<usize, free_list_unittest::Block, usize>: __emplace_back_slow_path(this: *mut Self, __args: *mut usize) -> *mut free_list_unittest::Block = Self::__emplace_back_slow_path_with_arg::<usize>);

#[cfg(feature = "v8")]
impl<T: Copy> EmplaceBackSlowPath<Handle<script::Script>, CoverageScript, T>
    for vector<CoverageScript, allocator<CoverageScript>>
{
    #[inline(always)]
    unsafe fn __emplace_back_slow_path(this: *mut Self, __args: *mut Handle<script::Script>) -> *mut CoverageScript {
        vector::<CoverageScript, allocator<CoverageScript>>::__emplace_back_slow_path_with_arg::<Handle<script::Script>>(
            this, __args,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(vector<Frame, allocator<Frame>> as EmplaceBackSlowPathIsolate<*mut *mut Regexp, i32, Frame, *mut *mut *mut Regexp, *mut i32>: __emplace_back_slow_path(this: *mut Self, __args: *mut *mut *mut Regexp, __args_2: *mut i32) -> *mut Frame = Self::__emplace_back_slow_path_ref_ref_ref::<*mut *mut Regexp, i32>);
#[cfg(feature = "v8")]
rt::forward!(vector<WeakScriptHandle, allocator<WeakScriptHandle>> as EmplaceBackSlowPathIsolate<DirectHandle<script::Script>, *mut Isolate, WeakScriptHandle, *mut DirectHandle<script::Script>, *mut *mut Isolate>: __emplace_back_slow_path(this: *mut Self, __args: *mut DirectHandle<script::Script>, __args_2: *mut *mut Isolate) -> *mut WeakScriptHandle = Self::__emplace_back_slow_path_ref_ref_ref::<DirectHandle<script::Script>, *mut Isolate>);
#[cfg(feature = "v8")]
rt::forward!(vector<String16, allocator<String16>> as EmplaceBackSlowPathIsolate<*const i8, usize, String16, *mut *const i8, *mut usize>: __emplace_back_slow_path(this: *mut Self, __args: *mut *const i8, __args_2: *mut usize) -> *mut String16 = Self::__emplace_back_slow_path_ref_ref_ref::<*const i8, usize>);

#[cfg(feature = "v8")]
impl<V: Copy, W: Copy, T: Copy, U: Copy, _Args1: Copy>
    EmplaceBackSlowPathTaskRunner<V, *mut W, pair<T, U>, *mut V, _Args1> for vector<pair<T, U>, allocator<pair<T, U>>>
where
    __split_buffer<pair<T, U>>: rt::Destroy,
    *mut pair<T, U>: ConstructAt<V, *mut W, *mut V, _Args1>,
{
    #[inline(always)]
    unsafe fn __emplace_back_slow_path(this: *mut Self, __args: *mut V, __args_2: *mut W) -> *mut pair<T, U> {
        vector::<pair<T, U>, allocator<pair<T, U>>>::__emplace_back_slow_path_ref_ref_2::<_Args1, V, W>(
            this, __args, __args_2,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> EmplaceBackSlowPath<shared_ptr<T>, shared_ptr<T>, *mut shared_ptr<T>>
    for vector<shared_ptr<T>, allocator<shared_ptr<T>>>
where
    __split_buffer<shared_ptr<T>>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn __emplace_back_slow_path(this: *mut Self, __args: *mut shared_ptr<T>) -> *mut shared_ptr<T> {
        vector::<shared_ptr<T>, allocator<shared_ptr<T>>>::__emplace_back_slow_path_ref_2(this, __args)
    }
}

#[cfg(feature = "v8")]
rt::forward!(VectorNativeModuleWeakPtr as EmplaceBackSlowPath<weak_ptr<NativeModule>, weak_ptr<NativeModule>, *mut weak_ptr<NativeModule>>: __emplace_back_slow_path(this: *mut Self, __args: *mut weak_ptr<NativeModule>) -> *mut weak_ptr<NativeModule> = Self::__emplace_back_slow_path_ref_2);
#[cfg(feature = "shell")]
rt::forward!(vector<TuplePromise, allocator<TuplePromise>> as EmplaceBackSlowPathHeapObject<*mut Global<Promise>, *mut Global<Message>, *mut Global<v8_value::Value>, TuplePromise, Global<Promise>, Global<Message>, Global<v8_value::Value>>: __emplace_back_slow_path(this: *mut Self, __args: *mut Global<Promise>, __args_2: *mut Global<Message>, __args_3: *mut Global<v8_value::Value>) -> *mut TuplePromise = Self::__emplace_back_slow_path_promise);
#[cfg(feature = "v8")]
rt::forward!(VectorHeapObjectTagged as EmplaceBackSlowPathHeapObject<TaggedHeapObject, SlotType, usize, tuple<TaggedHeapObject, SlotType, usize>, *mut TaggedHeapObject, *mut SlotType, *mut usize>: __emplace_back_slow_path(this: *mut Self, __args: TaggedHeapObject, __args_2: SlotType, __args_3: usize) -> *mut tuple<TaggedHeapObject, SlotType, usize> = Self::__emplace_back_slow_path_with_3_args::<*mut TaggedHeapObject, *mut SlotType, *mut usize, TaggedHeapObject, SlotType, usize>);

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy> EmplaceBackSlowPathHeapObject<i32, T, U, V, W, X, Y>
    for vector<V, allocator<V>>
where
    __split_buffer<V>: rt::Destroy,
    *mut V: ConstructAtI32Pair<i32, T, U, W, X, Y, (), 0>,
{
    #[inline(always)]
    unsafe fn __emplace_back_slow_path(this: *mut Self, __args: i32, __args_2: T, __args_3: U) -> *mut V {
        vector::<V, allocator<V>>::__emplace_back_slow_path_with_3_args::<W, X, Y, i32, T, U>(
            this, __args, __args_2, __args_3,
        )
    }
}

#[cfg(feature = "v8")]
rt::forward!(vector<CoverageBlock, allocator<CoverageBlock>> as EmplaceBackSlowPathHeapObject<u32, u32, u32, CoverageBlock, u32, u32, *const u32>: __emplace_back_slow_path(this: *mut Self, __args: u32, __args_2: u32, __args_3: u32) -> *mut CoverageBlock = Self::__emplace_back_slow_path_with_3_args::<u32, u32, *const u32, u32, u32, u32>);

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<_Args1: Copy, T: Copy, _Args0: Copy>
    EmplaceBackSlowPathIsolate<_Args1, _Args1, vector<T, allocator<T>>, _Args0, _Args1>
    for vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>
where
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    __split_buffer<vector<T, allocator<T>>>: rt::Destroy,
    _Args1: Distance + UnwrapRange<*const T>,
{
    #[inline(always)]
    unsafe fn __emplace_back_slow_path(
        this: *mut Self,
        __args: *mut _Args1,
        __args_2: *mut _Args1,
    ) -> *mut vector<T, allocator<T>> {
        vector::<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>::__emplace_back_slow_path_6::<
            _Args0,
            _Args1,
        >(this, __args, __args_2)
    }
}

#[cfg(feature = "unittests")]
impl<U: Copy, T: Copy>
    EmplaceBackSlowPathString<
        *mut string,
        *mut Option<unsafe fn(*mut ParamGenerator<U>)>,
        *mut Option<unsafe fn(*mut string, *const TestParamInfo<U>)>,
        *mut *const i8,
        *mut i32,
        InstantiationInfo<T, U>,
        string,
        *mut Option<unsafe fn(*mut ParamGenerator<U>)>,
        *mut Option<unsafe fn(*mut string, *const TestParamInfo<U>)>,
        *mut *const i8,
        *mut i32,
    > for vector<InstantiationInfo<T, U>, allocator<InstantiationInfo<T, U>>>
where
    __split_buffer<InstantiationInfo<T, U>>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn __emplace_back_slow_path(
        this: *mut Self,
        __args: *mut string,
        __args_2: *mut Option<unsafe fn(*mut ParamGenerator<U>)>,
        __args_3: *mut Option<unsafe fn(*mut string, *const TestParamInfo<U>)>,
        __args_4: *mut *const i8,
        __args_5: *mut i32,
    ) -> *mut InstantiationInfo<T, U> {
        vector::<InstantiationInfo<T, U>, allocator<InstantiationInfo<T, U>>>::__emplace_back_slow_path_string_basic_string_fn(this, __args, __args_2, __args_3, __args_4, __args_5)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, _Args1: Copy>
    EmplaceBackSlowPathIsolate<*mut v8_isolate::Isolate, Local<T>, Global<T>, *mut U, _Args1>
    for vector<Global<T>, allocator<Global<T>>>
where
    __split_buffer<Global<T>>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn __emplace_back_slow_path(
        this: *mut Self,
        __args: *mut *mut v8_isolate::Isolate,
        __args_2: *mut Local<T>,
    ) -> *mut Global<T> {
        vector::<Global<T>, allocator<Global<T>>>::__emplace_back_slow_path_with_2_args_2::<_Args1, U>(
            this, __args, __args_2,
        )
    }
}

#[cfg(feature = "shell")]
rt::forward!(vector<Realm, allocator<Realm>> as EmplaceBackSlowPathTaskRunner<*mut v8_isolate::Isolate, *const Global<Context>, Realm, *mut *mut v8_isolate::Isolate, *const Global<Context>>: __emplace_back_slow_path(this: *mut Self, __args: *mut *mut v8_isolate::Isolate, __args_2: *const Global<Context>) -> *mut Realm = Self::__emplace_back_slow_path_isolate_ref_context_global);
#[cfg(feature = "shell")]
rt::forward!(vector<Realm, allocator<Realm>> as EmplaceBackSlowPathIsolate<*mut v8_isolate::Isolate, Local<Context>, Realm, *mut *mut v8_isolate::Isolate, *mut Local<Context>>: __emplace_back_slow_path(this: *mut Self, __args: *mut *mut v8_isolate::Isolate, __args_2: *mut Local<Context>) -> *mut Realm = Self::__emplace_back_slow_path_isolate_ref_context_local);
#[cfg(feature = "v8")]
rt::forward!(vector<EntrySourceLocation, allocator<EntrySourceLocation>> as EmplaceBackSlowPathString<i32, i32, i32, i32, i32, EntrySourceLocation, i32, i32, *mut i32, *mut i32, *mut i32>: __emplace_back_slow_path(this: *mut Self, __args: i32, __args_2: i32, __args_3: i32, __args_4: i32, __args_5: i32) -> *mut EntrySourceLocation = Self::__emplace_back_slow_path_ref::<i32, i32, *mut i32, *mut i32, i32, i32, i32, i32, i32>);

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>
    EmplaceBackSlowPathString<T, U, V, W, X, Y, *mut T, *mut U, *mut V, Z, X> for vector<Y, allocator<Y>>
where
    __split_buffer<Y>: rt::Destroy,
    allocator_traits<allocator<Y>>: ConstructRelativeDateTimeFormatter<Y, T, U, V, W, X, *mut T, *mut U, *mut V, Z, X>,
{
    #[inline(always)]
    unsafe fn __emplace_back_slow_path(
        this: *mut Self,
        __args: T,
        __args_2: U,
        __args_3: V,
        __args_4: W,
        __args_5: X,
    ) -> *mut Y {
        vector::<Y, allocator<Y>>::__emplace_back_slow_path_ref::<*mut T, *mut U, Z, X, T, U, V, W, X>(
            this, __args, __args_2, __args_3, __args_4, __args_5,
        )
    }
}

#[cfg(feature = "cctest")]
rt::forward!(vector<SymbolVectorElem, allocator<SymbolVectorElem>> as EmplaceBackSlowPathTaskRunner<bool, *const string, SymbolVectorElem, bool, *const string>: __emplace_back_slow_path(this: *mut Self, __args: *mut bool, __args_2: *const string) -> *mut SymbolVectorElem = Self::__emplace_back_slow_path_bool);

pub trait EmplaceBackSlowPath<T, _Tp, _Args0>: Sized {
    unsafe fn __emplace_back_slow_path(this: *mut Self, __args: *mut T) -> *mut _Tp;
}

pub trait EmplaceBackSlowPathIsolate<T, U, _Tp, _Args0, _Args1>: Sized {
    unsafe fn __emplace_back_slow_path(this: *mut Self, __args: *mut T, __args_2: *mut U) -> *mut _Tp;
}

pub trait EmplaceBackSlowPathTaskRunner<T, U, _Tp, _Args0, _Args1>: Sized {
    unsafe fn __emplace_back_slow_path(this: *mut Self, __args: *mut T, __args_2: U) -> *mut _Tp;
}

pub trait EmplaceBackSlowPathHeapObject<T, U, V, _Tp, _Args0, _Args1, _Args2>: Sized {
    unsafe fn __emplace_back_slow_path(this: *mut Self, __args: T, __args_2: U, __args_3: V) -> *mut _Tp;
}

pub trait EmplaceBackSlowPathString<T, U, V, W, X, _Tp, _Args0, _Args1, _Args2, _Args3, _Args4>: Sized {
    unsafe fn __emplace_back_slow_path(
        this: *mut Self,
        __args: T,
        __args_2: U,
        __args_3: V,
        __args_4: W,
        __args_5: X,
    ) -> *mut _Tp;
}

impl<_Tp: Copy> Erase<_Tp> for vector<_Tp, allocator<_Tp>> {
    #[inline(always)]
    unsafe fn erase(
        this: *mut Self,
        __first: __wrap_iter<*const _Tp>,
        __last: __wrap_iter<*const _Tp>,
    ) -> __wrap_iter<*mut _Tp> {
        vector::<_Tp, allocator<_Tp>>::erase_wrap_iter(this, __first, __last)
    }
}

rt::forward!(vector<string, allocator<string>> as MoveRange<string>: __move_range(this: *mut Self, __from_s: *mut string, __from_e: *mut string, __to: *mut string) = Self::__move_range_3);
#[cfg(feature = "torque_base")]
rt::forward!(vector<Field, allocator<Field>> as MoveRange<Field>: __move_range(this: *mut Self, __from_s: *mut Field, __from_e: *mut Field, __to: *mut Field) = Self::__move_range_3);
#[cfg(feature = "torque_base")]
rt::forward!(vector<TypeChecker, allocator<TypeChecker>> as MoveRange<TypeChecker>: __move_range(this: *mut Self, __from_s: *mut TypeChecker, __from_e: *mut TypeChecker, __to: *mut TypeChecker) = Self::__move_range_3);
#[cfg(feature = "torque_base")]
rt::forward!(vector<Instruction, allocator<Instruction>> as MoveRange<Instruction>: __move_range(this: *mut Self, __from_s: *mut Instruction, __from_e: *mut Instruction, __to: *mut Instruction) = Self::__move_range_instruction);

pub trait New<_Tp>: Sized {
    unsafe fn new(__cap: usize, __start: usize, __a: allocator<_Tp>) -> Self;
}

pub trait EmplaceBack<_Tp, _Args0>: Sized {
    unsafe fn emplace_back(this: *mut Self, __args: _Args0);
}

pub trait RelocateWithPivotU16<T, _Tp>: Sized {
    unsafe fn __relocate_with_pivot(this: *mut Self, __buffer: *mut T, __pivot: *mut _Tp) -> *mut _Tp;
}

pub trait ConstructAtEndWithSizeI8<_Iterator>: Sized {
    unsafe fn __construct_at_end_with_size(this: *mut Self, __first: _Iterator, __n: usize);
}

pub trait ConstructAtEndWithSize<_Iterator>: Sized {
    unsafe fn __construct_at_end_with_size(this: *mut Self, __first: _Iterator, __n: usize);
}

pub trait RelocateWithPivot<_Tp>: Sized {
    unsafe fn __relocate_with_pivot(this: *mut Self, __buffer: *mut __split_buffer<_Tp>, __pivot: *mut _Tp)
    -> *mut _Tp;
}

pub trait InsertAssignNUnchecked<_Iterator, _Tp>: Sized {
    unsafe fn __insert_assign_n_unchecked(this: *mut Self, __first: _Iterator, __n: isize, __position: *mut _Tp);
}

pub trait MoveRange<_Tp>: Sized {
    unsafe fn __move_range(this: *mut Self, __from_s: *mut _Tp, __from_e: *mut _Tp, __to: *mut _Tp);
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<_Tp: Copy> Resize for vector<_Tp, allocator<_Tp>>
where
    VectorConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    SplitBufferConstructTransaction<_Tp, allocator<_Tp>, __split_buffer<_Tp>>: rt::Destroy,
    __split_buffer<_Tp>: rt::Destroy,
    allocator_traits<allocator<_Tp>>: memory::Construct<allocator<_Tp>, _Tp>,
{
    #[inline(always)]
    unsafe fn resize(this: *mut Self, __new_size: usize) { vector::<_Tp, allocator<_Tp>>::resize(this, __new_size) }
}

#[cfg(feature = "torque_base")]
rt::forward!(TypeVector as utils::Resize: resize(this: *mut Self, __new_size: usize) = Self::resize_type);
#[cfg(feature = "torque_base")]
rt::forward!(vector<DefinitionLocation, allocator<DefinitionLocation>> as utils::Resize: resize(this: *mut Self, __new_size: usize) = Self::resize_definition_location);
#[cfg(feature = "v8")]
rt::forward!(VectorBool as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(VectorBool as Size: size(this: *const Self) -> usize = Self::size);
#[cfg(feature = "v8")]
rt::forward!(VectorBool as v8_maybe::New: new() -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(VectorBool as NewWithZone<*mut VectorBool, (), false, (), (), false>: new(__v: *mut Self) -> Self = Self::new_move);

#[cfg(feature = "libv8.so")]
#[path = "../embed/lib/vector.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
