//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/default_three_way_comparator.h, third_party/libc++/src/include/__utility/element_count.h, third_party/libc++/src/include/__utility/empty.h, third_party/libc++/src/include/__utility/exception_guard.h, third_party/libc++/src/include/__utility/exchange.h, third_party/libc++/src/include/__utility/in_place.h, third_party/libc++/src/include/__utility/integer_sequence.h, third_party/libc++/src/include/__utility/is_pointer_in_range.h, third_party/libc++/src/include/__utility/lazy_synth_three_way_comparator.h, third_party/libc++/src/include/__utility/no_destroy.h, third_party/libc++/src/include/__utility/pair.h, third_party/libc++/src/include/__utility/piecewise_construct.h, third_party/libc++/src/include/__utility/priority_tag.h, third_party/libc++/src/include/__utility/private_constructor_tag.h, third_party/libc++/src/include/__utility/scope_guard.h, third_party/libc++/src/include/__utility/swap.h, third_party/libc++/src/include/__utility/try_key_extraction.h, third_party/libc++/src/include/__utility/unreachable.h

use crate::imports::__libcpp_verbose_abort;
use crate::include::v8_maybe;
use crate::include::v8_maybe::{Construct_3, Destroy, NewWithZone};
use crate::include::v8_platform::{IdleTask, Task, TaskRunner, TraceStateObserver};
use crate::lib::{algorithm, compare, functional, memory, tree};
use crate::lib::algorithm::{EqWithX, LessVoid, Swap};
use crate::lib::array::array;
use crate::lib::compare::{
    Closure, CmpUnspecifiedParam, SYNTH_THREE_WAY_STATIC, cmp_2, eq_strong_ordering_2, gt_strong_ordering,
    gt_strong_ordering_2, lt_strong_ordering, lt_strong_ordering_2, strong_ordering, weak_ordering,
};
use crate::lib::deque::__deque_iterator;
use crate::lib::functional::{HashPtr, LtWithA, equal_to, less};
use crate::lib::hash_table::{
    HashTableEmplaceUniqueClosure, HashTableEmplaceUniqueClosureTuple, HashTableEmplaceUniqueClosure_2,
    __hash_const_iterator, __hash_iterator, __hash_node, __hash_node_destructor, __hash_table,
};
use crate::lib::iterator::{__wrap_iter, istreambuf_iterator, move_iterator, reverse_iterator};
use crate::lib::list::list;
use crate::lib::map::{MapUsizeString, __map_value_compare};
use crate::lib::memory::{
    AllocatorDestroyRangeReverse, ConstructAt, ConstructAtSimd128ReplaceLaneOp, ConstructWithP, ConstructWithPc,
    Construct_2, NewWith3T, NewWithU1, UninitializedMoveClosure, UninitializedValueConstructNClosure, UniquePtrArray_2,
    UniquePtrI32VectorDefaultDelete, __is_valid_range, allocator, default_delete, shared_ptr, unique_ptr, unique_ptr_2,
    weak_ptr,
};
use crate::lib::optional::{optional, optional_2};
use crate::lib::set::set;
use crate::lib::span::span;
use crate::lib::string::{
    CharTraitsI8, InitWithSentinelClosure, InitWithSizeClosure, InitWithSizeClosureI8, cmp_str, string,
};
use crate::lib::string_view::string_view;
use crate::lib::tree::{
    CallTopLevelLiveRange, Greater, Greater_2, Greater_3, Less, Less_2, Less_3, TreeEmplaceUniqueClosureStringPair,
    TreeEmplaceUniqueClosureStringPair_2, TreeInsertRangeUniqueClosure, TreeInsertRangeUniqueClosure_2,
    TreeNodeBoolU32, TreeNodeBoolUsizeValueType, TreeNodeI32I32ValueType, TreeNodeI32String, TreeNodeI32StringView,
    TreeNodeI32U32, TreeNodeI32UnorderedSet, TreeNodeI32Vector, TreeNodeI8UniqueArray, TreeNodeStringBasicStringI32,
    TreeNodeStringBasicStringU32, TreeNodeStringConst, TreeNodeStringMapUsize, TreeNodeTimeTicks, TreeNodeU32F64,
    TreeNodeU32I32, TreeNodeU32PairU8, TreeNodeU32U32, TreeNodeU32UsizeValueType, TreeNodeU8, TreeNodeU8Ptr,
    TreeNodeUsizeI32, TreeNodeUsizeString, TreeNodeUsizeUsize, TreeNodeWasmCodePointer, __tree, __tree_const_iterator,
    __tree_iterator, __tree_node, __tree_node_2,
};
use crate::lib::tuple::{
    TupleArray, TupleListList, get_mut_tuple_ref_2, get_mut_tuple_ref_3, tuple, tuple_0, tuple_1, tuple_13, tuple_1_2,
    tuple_1_3, tuple_4,
};
use crate::lib::unordered_map::{__hash_map_iterator, __unordered_map_equal, __unordered_map_hasher, unordered_map};
use crate::lib::unordered_set::UnorderedSetI32EqualTo;
use crate::lib::vector::{VectorI8UniqueArray, VectorU32PairU8, vector, vector_destroy_vector};
use crate::opaque::{
    HashValueTypeI32VectorI32, HashValueTypeI8, HashValueTypeU32, HashValueTypeUsizeU32, HashValueTypeUsizeUsize,
    ValueTypeSyncPointState, ValueTypeUsize, __hash_value_type, __value_type,
};
use crate::src::base::{lazy_instance, unique_array};
use crate::src::base::address_region::{AddressRegion, StartAddressLess};
use crate::src::base::hashing::hash;
use crate::src::base::platform::time::TimeTicks;
use crate::src::base::region_allocator::{AddressEndOrder, RegionAllocatorRegion, SizeAddressOrder};
use crate::src::base::small_map::{SmallMapMap, select_equal_key_equal_key};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::synchronization_point_support::SyncPointState;
use crate::src::common::globals::{HeapObjectReferenceType, InlineCacheState, WasmCodePointer};
use crate::src::handles::handles;
use crate::src::handles::handles::{DirectHandleUnchecked, Handle};
use crate::src::heap::memory_pool::ConstructMove;
use crate::src::maglev::maglev_kna_map::KnaMapIterator;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetPolicy;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetIteratorHash, raw_hash_set_iterator,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::NewWithP;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
#[cfg(feature = "benchmarks")]
use crate::lib::tree::{TreeNodeCounter, TreeNodeCounterStat, TreeNodePerFamilyRunReports};
#[cfg(feature = "benchmarks")]
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::{Counter, CounterFlags};
#[cfg(feature = "benchmarks")]
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::PerFamilyRunReports;
#[cfg(feature = "benchmarks")]
use crate::third_party::google_benchmark_chrome::src::src::statistics::CounterStat;
#[cfg(feature = "cctest")]
use crate::lib::tree::{TreeNodeCcTest, TreeNodeCodeEventEntry, TreeNodeSymbolInfo};
#[cfg(feature = "cctest")]
use crate::test_::cctest::cctest::CcTest;
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_disasm_regex_helper::SymbolInfo;
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_sampler_api::CodeEventEntry;
#[cfg(feature = "mksnapshot")]
use crate::opaque::ValueTypeRootIndex;
#[cfg(feature = "redline")]
use crate::experimental::redline::base::json_parser::JsonValue;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::builder::{BindingInfo, BuilderSlot};
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::environment::ArgSpec;
#[cfg(feature = "redline")]
use crate::experimental::redline::engine::fuzzer::SignatureInfo;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::Statement;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::scope::Binding;
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::generators::GenIntlOpsEnum;
#[cfg(feature = "redline")]
use crate::experimental::redline::mutators::probing::Hit;
#[cfg(feature = "redline")]
use crate::lib::tree::TreeNodeSignatureInfo;
#[cfg(feature = "redline")]
use crate::opaque::ValueTypeHit;
#[cfg(feature = "shell")]
use crate::lib::hash_table::HashNodeCounter;
#[cfg(feature = "shell")]
use crate::opaque::{ValueTypeCachedData, ValueTypeContext, ValueTypeFunction, ValueTypeModuleString, ValueTypeObject};
#[cfg(feature = "shell")]
use crate::src::d8::d8::{DynamicImportData, ModuleType, SerializationData, Worker};
#[cfg(feature = "testing")]
use crate::lib::tree::{TreeNodeContext, TreeNodeI32Map, TreeNodeMockObjectState, TreeNodeTypeParameterizedTestSuiteInfo};
#[cfg(feature = "testing")]
use crate::lib::variant::UnionWasmValuePrintSymbol;
#[cfg(feature = "testing")]
use crate::lib::vector::VectorContextGlobal;
#[cfg(feature = "testing")]
use crate::opaque::ValueTypeModuleU16;
#[cfg(feature = "testing")]
use crate::test_::common::wasm::fuzzer_common::PrintSymbol;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    Expectation, ExpectationLess, UntypedFunctionMockerBase,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googlemock::src::gmock_spec_builders::MockObjectState;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::PolymorphicMatcher;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::TypeParameterizedTestSuiteInfo;
#[cfg(feature = "torque_base")]
use crate::lib::map::{JsonObject, MapSourcePosition};
#[cfg(feature = "torque_base")]
use crate::lib::set::{SetItem, SetSourceId};
#[cfg(feature = "torque_base")]
use crate::lib::tree::{
    TreeNodeAggregateType, TreeNodeBitFieldStructDeclaration, TreeNodeClassType, TreeNodeJsonObject, TreeNodeJsonValue,
    TreeNodeLocalValue, TreeNodePerFileStreams, TreeNodePublishDiagnosticsNotification, TreeNodeSourceIdSet,
    TreeNodeSourceIdString, TreeNodeSourceIdTorqueMacro, TreeNodeSourcePosition, TreeNodeSourcePositionPair,
    TreeNodeStringBasicStringDefinitionLocation, TreeNodeStringBasicStringExternMacro, TreeNodeStringMapSourcePosition,
    TreeNodeSymbolString, TreeNodeVisitResult,
};
#[cfg(feature = "torque_base")]
use crate::lib::vector::{GenericParameters, LabelDeclarationVector, NameVector, TypeVector, VectorSourcePosition};
#[cfg(feature = "torque_base")]
use crate::opaque::{
    HashValueTypeDeclarable, ValueTypeDeclarable, ValueTypeExternMacro, ValueTypeInstanceTypeTreeInstanceTypeTree,
};
#[cfg(feature = "torque_base")]
use crate::src::torque::{cfg, implementation_visitor};
#[cfg(feature = "torque_base")]
use crate::src::torque::ast::{BitFieldStructDeclaration, GenericParameter, Identifier};
#[cfg(feature = "torque_base")]
use crate::src::torque::copies::lib::utility;
#[cfg(feature = "torque_base")]
use crate::src::torque::declarable::{Declarable, ExternMacro, GenericCallable, Macro, TorqueMacro};
#[cfg(feature = "torque_base")]
use crate::src::torque::earley_parser::{Item, Symbol};
#[cfg(feature = "torque_base")]
use crate::src::torque::global_context::{CppInclude, PerFileStreams};
#[cfg(feature = "torque_base")]
use crate::src::torque::implementation_visitor::LocalValue;
#[cfg(feature = "torque_base")]
use crate::src::torque::instance_type_generator::{CompareUnconstrainedTypes, InstanceTypeTree};
#[cfg(feature = "torque_base")]
use crate::src::torque::instructions::DefinitionLocation;
#[cfg(feature = "torque_base")]
use crate::src::torque::ls::json;
#[cfg(feature = "torque_base")]
use crate::src::torque::ls::message::PublishDiagnosticsNotification;
#[cfg(feature = "torque_base")]
use crate::src::torque::source_positions::{LineAndColumn, SourceId, SourcePosition};
#[cfg(feature = "torque_base")]
use crate::src::torque::types::{
    AggregateType, BuiltinPointerType, ClassType, LabelDeclaration, Type, TypeLess, UnionType, VisitResult,
};
#[cfg(feature = "torque_base")]
use crate::third_party::abseil_cpp::absl::container::node_hash_set::NodeHashSetPolicy;
#[cfg(feature = "unittests")]
use crate::experimental::fuzztests::modules_fuzztest::ExportSnapshot;
#[cfg(feature = "unittests")]
use crate::imports::dispose_33;
#[cfg(feature = "unittests")]
use crate::lib::absl::base::fast_type_id::FastTypeIdType;
#[cfg(feature = "unittests")]
use crate::lib::json::value;
#[cfg(feature = "unittests")]
use crate::lib::tree::{
    TreeNodeBlock, TreeNodeCanonicalTypeIndex, TreeNodeCapturedOperation, TreeNodeConstant, TreeNodeExportSnapshot,
    TreeNodeI32MachineRepresentation, TreeNodeI32UseCounterFeature, TreeNodeInterpreterStateKey,
    TreeNodeMachineRepresentation, TreeNodeMutablePage, TreeNodeValue,
};
#[cfg(feature = "unittests")]
use crate::lib::tuple::{TupleElementOfImplCorpusTypeVariantList, TupleI8Variant, TupleU8ListU8};
#[cfg(feature = "unittests")]
use crate::lib::variant::{
    CopyAssignmentElementOfImplCorpusType, CopyAssignmentElementOfImplCorpusTypeTuple, CopyConstructorStringTuple,
    TraitsString, VariantVariant,
};
#[cfg(feature = "unittests")]
use crate::opaque::{
    HashValueTypeCrashKeyStoreEntry, ValueTypeAllocatedOperand, ValueTypeConstantOperand, ValueTypeGcHistogram,
};
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceBranchEliminationReducerGraphVisitor;
#[cfg(feature = "unittests")]
use crate::src::maglev::maglev_kna_map::KnaMap_2;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::gap_resolver_unittest::InterpreterStateKey;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::reducer_test::CapturedOperation;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::snapshot_table_unittest::{
    SnapshotTableTestKeyDataTestTestBodyData, TestBodyKeyData,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::tuple::{
    TupleElementOfImplCorpusTypeU8, TupleElementOfImplCorpusTypeVariant, TupleElementOfImplCorpusTypeVariantVariant,
    TupleI8, TupleStringBasicStringCopyableAny, TupleU8ElementOfImplCorpusType,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::utility::{eq_interpreter_state_key, eq_u32, eq_variable_allocation_info};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::HasSubstrMatcher;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::gc_tracer_unittest::GcHistogram;
#[cfg(feature = "unittests")]
use crate::test_::unittests::interpreter::source_position_matcher::PositionTableEntryComparer;
#[cfg(feature = "unittests")]
use crate::test_::unittests::test_utils::CrashKeyStoreEntry;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::streaming_compilation_unittest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::run_wasm_simd_unittest::ShuffleKey;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatformMockJobHandle;
#[cfg(feature = "unittests")]
use crate::test_::unittests::zone::zone_vector_unittest::{CopyAssignable, MoveAssignable, NotAssignable};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::any::{CopyableAny, MoveOnlyAny};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::RegexpDFAEdge;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;
#[cfg(feature = "unittests")]
use crate::third_party::inspector_protocol::crdtp::find_by_first_test::TestObject;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::prefilter::LengthThenLex;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::regexp::RuneRange;
#[cfg(feature = "v8")]
use crate::gen_::src::inspector::protocol::Protocol;
#[cfg(feature = "v8")]
use crate::gen_::src::inspector::protocol::Debugger::Location;
#[cfg(feature = "v8")]
use crate::gen_::src::inspector::protocol::Protocol::DictionaryValue;
#[cfg(feature = "v8")]
use crate::include::cppgc::internal::pointer_policies::WeakPersistentPolicy;
#[cfg(feature = "v8")]
use crate::include::cppgc::persistent::BasicPersistent;
#[cfg(feature = "v8")]
use crate::include::v8_context::Context;
#[cfg(feature = "v8")]
use crate::include::v8_inspector::{V8InspectorSessionInspectable, V8StackTraceId};
#[cfg(feature = "v8")]
use crate::include::v8_local_handle::Local;
#[cfg(feature = "v8")]
use crate::include::v8_persistent_handle::Global;
#[cfg(feature = "v8")]
use crate::include::v8_profiler::EmbedderGraph;
#[cfg(feature = "v8")]
use crate::include::v8_value::Value;
#[cfg(feature = "v8")]
use crate::lib::hash_table::HashNodeCpuProfiler;
#[cfg(feature = "v8")]
use crate::lib::map::MapOpIndex;
#[cfg(feature = "v8")]
use crate::lib::optional::{OptionalMoveBaseNativeModule, OptionalVariable};
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::calendar::Calendar;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::dtptngen::DateTimePatternGenerator;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::measunit::MeasureUnit;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::smpdtfmt::SimpleDateFormat;
#[cfg(feature = "v8")]
use crate::lib::tree::{
    TreeIteratorI32ZoneList, TreeIteratorTree, TreeNodeAllocatedOperand, TreeNodeAssessment,
    TreeNodeAstNodeSourceRanges, TreeNodeBasicBlock, TreeNodeBlockAssessments, TreeNodeBoundsCheckInfo,
    TreeNodeBreakpointInfo, TreeNodeBytecodeGraphBuilderEnvironment, TreeNodeCaseClause,
    TreeNodeChooseOneOfTwoPredecessorStatesDummy, TreeNodeCodeEntryMapInfo, TreeNodeCompilationPriority,
    TreeNodeComputeStateFromManyPredecessorsVote, TreeNodeContextScopeInfo, TreeNodeDelayedAssessments,
    TreeNodeFieldInfo, TreeNodeFieldInfo_2, TreeNodeFieldOrElementValue, TreeNodeFloat64Constant,
    TreeNodeHeadAndTailIsolate, TreeNodeHeadAndTailVoid, TreeNodeHeapConstantHeapObjectRef, TreeNodeHeapConstantUsize,
    TreeNodeHoleyFloat64Constant, TreeNodeI32InstructionOperand, TreeNodeI32TopLevelLiveRange,
    TreeNodeInductionVariable, TreeNodeInt32Constant, TreeNodeIntPtrConstant, TreeNodeJitAllocation, TreeNodeJitPage,
    TreeNodeJumpInfo, TreeNodeMeasureUnit, TreeNodeMigrateMovesDummy, TreeNodeMovableLabel, TreeNodeNameMap,
    TreeNodeNodeBasicBlock, TreeNodeNodeCodeAssemblerVariableImpl, TreeNodeNodeObservation, TreeNodeNodeUse,
    TreeNodeNodeVariable, TreeNodeNodeVector, TreeNodeOpIndex, TreeNodeOrderedStats, TreeNodeOsrScopeState,
    TreeNodePageMemoryRegion, TreeNodePerContextData, TreeNodePhaseStats, TreeNodePhiMapValue, TreeNodeRange,
    TreeNodeRangeStack, TreeNodeRootConstant, TreeNodeSmiConstant, TreeNodeSourceTextModuleDescriptorEntry,
    TreeNodeSourceTextModuleDescriptorEntry_2, TreeNodeStackSegment, TreeNodeTaggedIndexConstant,
    TreeNodeTrustedConstant, TreeNodeU32PairCallTargetVector, TreeNodeU32Smi, TreeNodeUint32Constant,
    TreeNodeUsePosition, TreeNodeUsizeMoveKey, TreeNodeUsizeOpIndex, TreeNodeUsizeZone, TreeNodeV8InspectorSessionImpl,
    TreeNodeWasmCode, TreeNodeWasmCompileControls, TreeNodeWireBytesRef,
};
#[cfg(feature = "v8")]
use crate::lib::tuple::TupleScript;
#[cfg(feature = "v8")]
use crate::lib::unordered_map::UnorderedMapInspectedContext;
#[cfg(feature = "v8")]
use crate::lib::unordered_set::UnorderedSetHeapObject;
#[cfg(feature = "v8")]
use crate::lib::vector::{PinnedObjects, ProfileStackTrace, SpaceStates, VectorU32PairCallTargetVector};
#[cfg(feature = "v8")]
use crate::opaque::{
    HashValueTypeAsyncCompileJob, HashValueTypeBytecodeSequenceNode, HashValueTypeDebugSideTable, HashValueTypeFlag,
    HashValueTypeGeneratorSplitEdge, HashValueTypeHeapObject, HashValueTypeI32UnorderedMap,
    HashValueTypeI32VectorString16, HashValueTypeIsolateInfo, HashValueTypeNativeModuleInfo, HashValueTypeNodeBase,
    HashValueTypePageMemoryRegion, HashValueTypeSampler, HashValueTypeSamplingHeapProfilerSample,
    HashValueTypeTypedSlots, HashValueTypeV8ConsoleMessageStorage, HashValueTypeValue, HashValueTypeWasmCode,
    HashValueTypeWeakScriptHandle, ValueTypeAllocationNode, ValueTypeCalendar, ValueTypeDateTimePatternGenerator,
    ValueTypeDisassemblyCollectorImpl, ValueTypeI32, ValueTypeI32Vector, ValueTypeLocation, ValueTypeNativeModule,
    ValueTypeNode, ValueTypeOpIndex, ValueTypeProtocolPromiseHandler, ValueTypeSimpleDateFormat, ValueTypeWasmCode,
};
#[cfg(feature = "v8")]
use crate::src::api::api;
#[cfg(feature = "v8")]
use crate::src::ast::variables;
#[cfg(feature = "v8")]
use crate::src::ast::ast::{CaseClause, VariableProxy};
#[cfg(feature = "v8")]
use crate::src::ast::ast_source_ranges::AstNodeSourceRanges;
#[cfg(feature = "v8")]
use crate::src::ast::ast_value_factory::AstRawString;
#[cfg(feature = "v8")]
use crate::src::ast::modules::{
    AstModuleRequest, AstRawStringComparer, ModuleRequestComparer, SourceTextModuleDescriptorEntry,
};
#[cfg(feature = "v8")]
use crate::src::ast::scopes::Scope;
#[cfg(feature = "v8")]
use crate::src::base::doubly_threaded_list::DoublyThreadedList;
#[cfg(feature = "v8")]
use crate::src::base::threaded_list::{ThreadedListBase, ThreadedListTraits};
#[cfg(feature = "v8")]
use crate::src::base::vector::{ConstVector, Vector};
#[cfg(feature = "v8")]
use crate::src::builtins::builtins::Builtin;
#[cfg(feature = "v8")]
use crate::src::codegen::assembler::JumpInfo;
#[cfg(feature = "v8")]
use crate::src::codegen::compiler::TurbofanCompilationJob;
#[cfg(feature = "v8")]
use crate::src::codegen::label::Label;
#[cfg(feature = "v8")]
use crate::src::codegen::machine_type::MachineType;
#[cfg(feature = "v8")]
use crate::src::codegen::signature::FunctionSig;
#[cfg(feature = "v8")]
use crate::src::codegen::tnode::TNode;
#[cfg(feature = "v8")]
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
#[cfg(feature = "v8")]
use crate::src::common::code_memory_access::{JitAllocation, JitPage};
#[cfg(feature = "v8")]
use crate::src::common::message_template::MessageTemplate;
#[cfg(feature = "v8")]
use crate::src::compiler::schedule;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::code_generator_impl::DeoptimizationExit;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction::{AllocatedOperand, InstructionOperand, ParallelMove, RpoNumber};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::move_optimizer::{MigrateMovesDummy, MoveKey};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::register_allocator::{
    ChooseOneOfTwoPredecessorStatesDummy, ComputeStateFromManyPredecessorsVote, DelayedInsertionMapCompare, LiveRange,
    PhiMapValue, TopLevelLiveRange, TopLevelLiveRangeComparator, UsePosition,
};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::register_allocator_verifier::{
    Assessment, BlockAssessments, DelayedAssessments, OperandAsKeyLess, PendingAssessment,
};
#[cfg(feature = "v8")]
use crate::src::compiler::bytecode_graph_builder::BytecodeGraphBuilderEnvironment;
#[cfg(feature = "v8")]
use crate::src::compiler::code_assembler::{CodeAssemblerVariableImpl, ImplComparator};
#[cfg(feature = "v8")]
use crate::src::compiler::compilation_dependencies::CompilationDependency;
#[cfg(feature = "v8")]
use crate::src::compiler::csa_load_elimination::CsaLoadEliminationFieldInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::escape_analysis::Variable;
#[cfg(feature = "v8")]
use crate::src::compiler::heap_refs::{HeapObjectRef, MapRef};
#[cfg(feature = "v8")]
use crate::src::compiler::js_inlining_heuristic::{CandidateCompare, JSInliningHeuristicCandidate};
#[cfg(feature = "v8")]
use crate::src::compiler::load_elimination::LoadEliminationFieldInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::loop_variable_optimizer::InductionVariable;
#[cfg(feature = "v8")]
use crate::src::compiler::node::Node;
#[cfg(feature = "v8")]
use crate::src::compiler::node_observer::NodeObservation;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, EmitProjectionReducer, GraphEmitter, ReducerBase, ScopedVar, StackBottom, Var,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::branch_elimination_reducer::KnownCondition;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::graph::Block;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::{Any, BlockIndex, Float64, OpIndex, V, Word32, Word64};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{
    KeyData, LateLoadEliminationReducer, MapMaskAndOr, OffsetListTraits,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::layered_hash_map::LayeredHashMapEntry;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::loop_finder::BlockCmp;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::{Operation, Simd128ShuffleOp, StoreOp, VariableData};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::snapshot_table::{
    Key, MaybeSnapshot, NoKeyData, SnapshotTableEntry, SnapshotTableKey, SnapshotTableKeyOpIndex,
    SnapshotTableKeyStoreObservability, SnapshotTableSnapshot, SnapshotTableSnapshotData,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::store_store_elimination_reducer::{MaybeRedundantStoresKeyData, StoreObservability};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::ElidedStringPart;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::turbolev_graph_builder::GeneratorSplitEdge;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_code_coverage_reducer::WasmCodeCoverageReducer;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_revec_reducer::{PackNode, StoreInfoCompare, StoreLoadInfo};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::DemandedBytes;
#[cfg(feature = "v8")]
use crate::src::compiler::wasm_load_elimination::FieldOrElementValue;
#[cfg(feature = "v8")]
use crate::src::copies::base::small_vector::INLINE_SIZE_8;
#[cfg(feature = "v8")]
use crate::src::copies::lib::tuple::TupleValueNode;
#[cfg(feature = "v8")]
use crate::src::copies::lib::utility::{
    __exchange_u32, cmp_i32, eq_i32, eq_isize_i8, eq_node_const_field_info, eq_node_const_map_ref, eq_op_index,
    eq_shared_function_info,
};
#[cfg(feature = "v8")]
use crate::src::diagnostics::compilation_statistics::{OrderedStats, PhaseStats};
#[cfg(feature = "v8")]
use crate::src::execution::futex_emulation::HeadAndTail;
#[cfg(feature = "v8")]
use crate::src::execution::microtask_queue::MicrotaskQueue;
#[cfg(feature = "v8")]
use crate::src::flags::flags_impl;
#[cfg(feature = "v8")]
use crate::src::heap::base_page;
#[cfg(feature = "v8")]
use crate::src::heap::allocation_observer::AllocationObserver;
#[cfg(feature = "v8")]
use crate::src::heap::base::stack::StackSegment;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_page::BasePage;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::marking_worklists::WeakCallbackItem;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::page_memory::PageMemoryRegion;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::sweeper::SweepingState;
#[cfg(feature = "v8")]
use crate::src::heap::memory_chunk::MemoryChunk;
#[cfg(feature = "v8")]
use crate::src::heap::memory_pool::{PooledPage, PooledVirtualMemory};
#[cfg(feature = "v8")]
use crate::src::heap::mutable_page::{HashMutablePage, MutablePage};
#[cfg(feature = "v8")]
use crate::src::heap::normal_page::NormalPage;
#[cfg(feature = "v8")]
use crate::src::heap::parallel_work_item::ParallelWorkItem;
#[cfg(feature = "v8")]
use crate::src::heap::scavenger::PinnedObjectEntry;
#[cfg(feature = "v8")]
use crate::src::heap::slot_set::TypedSlots;
#[cfg(feature = "v8")]
use crate::src::inspector::injected_script::ProtocolPromiseHandler;
#[cfg(feature = "v8")]
use crate::src::inspector::string_16::String16;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_console_message::{
    V8ConsoleMessage, V8ConsoleMessageStorage, V8ConsoleMessageStoragePerContextData,
};
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger_agent_impl::{BreakpointInfo, DisassemblyCollectorImpl};
#[cfg(feature = "v8")]
use crate::src::inspector::v8_inspector_session_impl::V8InspectorSessionImpl;
#[cfg(feature = "v8")]
use crate::src::interpreter::bytecode_register;
#[cfg(feature = "v8")]
use crate::src::interpreter::bytecode_generator::SlotKind;
#[cfg(feature = "v8")]
use crate::src::libplatform::default_foreground_task_runner::DefaultForegroundTaskRunnerNestability;
#[cfg(feature = "v8")]
use crate::src::libsampler::sampler::Sampler;
#[cfg(feature = "v8")]
use crate::src::logging::metrics::DelayedEventBase;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_basic_block::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_code_generator::GapMoveTargets;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_compilation_unit::ContextScopeInfo;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_builder::{MaglevGraphBuilder, MaglevSubGraphBuilder, OsrScopeState};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{
    Abort, AllocateElementsArray, AllocationBlock, ArgumentsElements, ArgumentsLength, AssertInt32, AssertPeeled,
    AssertRangeFloat64, AssertRangeInt32, AssumeMap, AssumeType, BigIntBinaryOperation, BigIntCompare, BigIntNegate,
    BranchIfFloat64Compare, BranchIfFloat64IsHole, BranchIfFloat64IsUndefinedOrHole, BranchIfFloat64ToBooleanTrue,
    BranchIfHoleyFloat64ToBooleanTrue, BranchIfInt32BitwiseAndNonZero, BranchIfInt32Compare,
    BranchIfInt32ToBooleanTrue, BranchIfIntPtrToBooleanTrue, BranchIfJSReceiver, BranchIfReferenceEqual,
    BranchIfRootConstant, BranchIfSmi, BranchIfToBooleanTrue, BranchIfTypedArrayBounds, BranchIfUint32Compare,
    BranchIfUndefinedOrNull, BranchIfUndetectable, BuiltinStringFromCharCode,
    BuiltinStringPrototypeCharCodeOrCodePointAt, CallBuiltin, CallForwardVarargs, CallKnownApiFunction,
    CallKnownBuiltin, CallKnownJSFunction, CallRuntime, CallSelf, CallWithArrayLike, CallWithSpread,
    ChangeFloat64ToHoleyFloat64, ChangeInt32ToFloat64, ChangeInt32ToHoleyFloat64, ChangeIntPtrToFloat64,
    ChangeUint32ToFloat64, ChangeUint32ToHoleyFloat64, CheckCacheIndicesNotCleared, CheckConstructResult,
    CheckDerivedConstructResult, CheckDetectableCallable, CheckDynamicValue, CheckFloat64IsSmi, CheckFloat64SameValue,
    CheckHeapObject, CheckHoleyFloat64IsSmi, CheckHoleyFloat64NotHoleOrUndefined, CheckHomomorphicMap,
    CheckInstanceType, CheckInt32Condition, CheckInt32IsSmi, CheckIntPtrIsSmi, CheckJSDataViewBounds,
    CheckJSReceiverOrNullOrUndefined, CheckMaglevType, CheckMaps, CheckMapsWithAlreadyLoadedMap,
    CheckMapsWithMigration, CheckMapsWithMigrationAndDeopt, CheckNotHole, CheckNotUndefined, CheckNumber, CheckSmi,
    CheckString, CheckStringOrOddball, CheckStringOrStringWrapper, CheckSymbol, CheckTypedArrayBounds,
    CheckTypedArrayValid, CheckUint32IsSmi, CheckValue, CheckValueEqualsInt32, CheckValueEqualsString,
    CheckedFloat64ToInt32, CheckedFloat64ToSmiSizedInt32, CheckedFloat64ToUint32, CheckedHoleyFloat64ToFloat64,
    CheckedHoleyFloat64ToInt32, CheckedHoleyFloat64ToSmiSizedInt32, CheckedHoleyFloat64ToUint32, CheckedInt32ToUint32,
    CheckedIntPtrToInt32, CheckedIntPtrToUint32, CheckedInternalizedString, CheckedNumberOrOddballToFloat64,
    CheckedNumberOrOddballToHoleyFloat64, CheckedNumberOrOddballToUint8Clamped, CheckedNumberToFloat64,
    CheckedNumberToInt32, CheckedObjectToIndex, CheckedSmiDecrement, CheckedSmiIncrement, CheckedSmiSizedInt32,
    CheckedSmiTagFloat64, CheckedSmiTagHoleyFloat64, CheckedSmiTagInt32, CheckedSmiTagIntPtr, CheckedSmiTagUint32,
    CheckedSmiUntag, CheckedUint32ToInt32, CheckpointedJump, ConsStringMap, ConstantGapMove, ConstructForwardVarargs,
    ConstructWithSpread, ConvertHoleToUndefined, ConvertReceiver, CreateArrayLiteral, CreateClosure,
    CreateFastArrayElements, CreateFunctionContext, CreateObjectLiteral, CreateRegExpLiteral,
    CreateShallowArrayLiteral, CreateShallowObjectLiteral, Dead, DeadValue, DebugBreak, DefineKeyedOwnGeneric,
    DefineNamedOwnGeneric, DeleteProperty, Deopt, DeoptFrame, EnsureWritableFastElements, ExtendPropertiesBackingStore,
    FastCreateClosure, Float64Abs, Float64Add, Float64Compare, Float64Constant, Float64CountLeadingZeros,
    Float64Divide, Float64Exponentiate, Float64Ieee754Binary, Float64Ieee754Unary, Float64Max, Float64Min,
    Float64Modulus, Float64Multiply, Float64Negate, Float64Round, Float64RoundToFloat32, Float64SameValue,
    Float64SpeculateSafeAdd, Float64Sqrt, Float64Subtract, Float64ToBoolean, Float64ToSilencedFloat64, Float64ToString,
    Float64ToTagged, Float64ToUint8Clamped, ForInNext, ForInPrepare, FulfillPromise, FunctionEntryStackCheck, GapMove,
    GeneratorRestoreRegister, GeneratorStore, GenericAdd, GenericBitwiseAnd, GenericBitwiseNot, GenericBitwiseOr,
    GenericBitwiseXor, GenericDecrement, GenericDivide, GenericEqual, GenericExponentiate, GenericGreaterThan,
    GenericGreaterThanOrEqual, GenericIncrement, GenericLessThan, GenericLessThanOrEqual, GenericModulus,
    GenericMultiply, GenericNegate, GenericShiftLeft, GenericShiftRight, GenericShiftRightLogical, GenericStrictEqual,
    GenericSubtract, GetContinuationPreservedEmbedderData, GetIterator, GetKeyedGeneric, GetSecondReturnedValue,
    GetTemplateObject, HandleNoHeapWritesInterrupt, HasInPrototypeChain, HeapConstant, HoleyFloat64Constant,
    HoleyFloat64IsUndefinedOrHole, HoleyFloat64ToTagged, Identity, InitialValue, InlinedAllocation,
    Int32AbsWithOverflow, Int32Add, Int32AddWithOverflow, Int32BitwiseAnd, Int32BitwiseNot, Int32BitwiseOr,
    Int32BitwiseXor, Int32Compare, Int32Constant, Int32CountLeadingZeros, Int32Decrement, Int32DecrementWithOverflow,
    Int32Divide, Int32DivideWithOverflow, Int32Increment, Int32IncrementWithOverflow, Int32ModulusWithOverflow,
    Int32Multiply, Int32MultiplyOverflownBits, Int32MultiplyWithOverflow, Int32NegateWithOverflow, Int32ShiftLeft,
    Int32ShiftRight, Int32ShiftRightLogical, Int32Subtract, Int32SubtractWithOverflow, Int32ToBoolean, Int32ToNumber,
    Int32ToString, Int32ToUint8Clamped, IntPtrConstant, IntPtrToBoolean, IntPtrToNumber, Jump, JumpLoop,
    LoadContextSlot, LoadContextSlotNoCells, LoadDataViewByteLength, LoadDataViewDataPointer, LoadDictionaryField,
    LoadDoubleConstantTypedArrayElement, LoadDoubleDataViewElement, LoadDoubleTypedArrayElement, LoadEnumCacheLength,
    LoadFixedArrayElement, LoadFixedDoubleArrayElement, LoadFloat64, LoadGlobal, LoadHoleyFixedDoubleArrayElement,
    LoadInt32, LoadInt32DataViewElement, LoadNamedFromSuperGeneric, LoadNamedGeneric,
    LoadSignedIntConstantTypedArrayElement, LoadSignedIntTypedArrayElement, LoadTaggedField,
    LoadTaggedFieldByFieldIndex, LoadTypedArrayLength, LoadUint32DataViewElement,
    LoadUnsignedIntConstantTypedArrayElement, LoadUnsignedIntTypedArrayElement, LogicalNot, MajorGCForCompilerTesting,
    MapPrototypeGet, MapPrototypeGetInt32Key, MaybeGrowFastElements, MigrateMapIfNeeded, NewConsString, NodeBase,
    NumberToString, ObjectIsArray, Phi, ProcessWasmArgument, PropertyKey, ReduceInterruptBudgetForLoop,
    ReduceInterruptBudgetForReturn, RegisterInput, RestLength, Retain, Return, ReturnedValue, RootConstant,
    SetContinuationPreservedEmbedderData, SetKeyedGeneric, SetNamedGeneric, SetPendingMessage, SetPrototypeHas,
    SmiConstant, SmiToString, StoreContextSlotWithWriteBarrier, StoreDoubleConstantTypedArrayElement,
    StoreDoubleDataViewElement, StoreDoubleTypedArrayElement, StoreFixedArrayElementNoWriteBarrier,
    StoreFixedArrayElementWithWriteBarrier, StoreFixedDoubleArrayElement, StoreFixedDoubleArrayHole,
    StoreFixedHoleyDoubleArrayElement, StoreFloat64, StoreFloat64ContextCell, StoreGlobal, StoreInArrayLiteralGeneric,
    StoreInt32, StoreInt32ContextCell, StoreInt32DataViewElement, StoreIntConstantTypedArrayElement,
    StoreIntTypedArrayElement, StoreMap, StoreSmiContextCell, StoreTaggedFieldNoWriteBarrier,
    StoreTaggedFieldWithWriteBarrier, StoreTrustedPointerFieldWithWriteBarrier, StringAt, StringConcat, StringEqual,
    StringIndexOf, StringLength, StringLocaleCompareIntl, StringSlice, StringSubstring, Switch,
    TaggedCountLeadingZeros, TaggedEqual, TaggedIndexConstant, TaggedNotEqual, TestInstanceOf, TestTypeOf,
    TestUndetectable, Throw, ThrowIfNotCallable, ThrowIfNotSuperConstructor, ThrowReferenceErrorIfTdzHole,
    ThrowSuperAlreadyCalledIfNotTdzHole, ThrowSuperNotCalledIfTdzHole, ToBoolean, ToBooleanLogicalNot, ToName,
    ToNumberOrNumeric, ToObject, ToString, TransitionAndStoreArrayElement, TransitionElementsKind,
    TransitionElementsKindOrCheckMap, Trap, TruncateCheckedNumberAsSafeIntToInt32,
    TruncateCheckedNumberOrOddballToInt32, TruncateFloat64AsSafeIntToInt32, TruncateFloat64ToInt32,
    TruncateHoleyFloat64AsSafeIntToInt32, TruncateHoleyFloat64ToInt32, TruncateUint32ToInt32,
    TruncateUnsafeNumberAsSafeIntToInt32, TruncateUnsafeNumberOrOddballToInt32, TrustedConstant, TurbofanStaticAssert,
    Uint32Constant, Uint32ToNumber, Uint32ToUint8Clamped, UnsafeFloat64ToHoleyFloat64, UnsafeFloat64ToInt32,
    UnsafeHoleyFloat64ToFloat64, UnsafeHoleyFloat64ToInt32, UnsafeInt32ToUint32, UnsafeNumberOrOddballToFloat64,
    UnsafeNumberOrOddballToHoleyFloat64, UnsafeNumberToFloat64, UnsafeSmiTagFloat64, UnsafeSmiTagHoleyFloat64,
    UnsafeSmiTagInt32, UnsafeSmiTagIntPtr, UnsafeSmiTagUint32, UnsafeSmiUntag, UnwrapStringWrapper,
    UpdateJSArrayLength, ValueNode, VirtualObject, WeakMapPrototypeGet,
};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_kna_map::KnaMap;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_post_hoc_optimizations_processors::BoundsCheckInfo;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_pre_regalloc_codegen_processors::LiveRangeAndNextUseProcessorNodeUse;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_range::Range;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_range_analysis::LessEqualConstraint;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_reducer::SubgraphBaseVariable;
#[cfg(feature = "v8")]
use crate::src::maglev::turbolev_escape_analysis::{CandidateStatus, ObjectField};
#[cfg(feature = "v8")]
use crate::src::objects::abstract_code::AbstractCode;
#[cfg(feature = "v8")]
use crate::src::objects::backing_store::BackingStore;
#[cfg(feature = "v8")]
use crate::src::objects::bigint::BigInt;
#[cfg(feature = "v8")]
use crate::src::objects::elements_kind::ElementsKind;
#[cfg(feature = "v8")]
use crate::src::objects::heap_number::HeapNumber;
#[cfg(feature = "v8")]
use crate::src::objects::heap_object::HeapObject;
#[cfg(feature = "v8")]
use crate::src::objects::instance_type::InstanceType;
#[cfg(feature = "v8")]
use crate::src::objects::js_generator::JSGeneratorObject;
#[cfg(feature = "v8")]
use crate::src::objects::map::Map;
#[cfg(feature = "v8")]
use crate::src::objects::module::{InState2, ModuleStatus};
#[cfg(feature = "v8")]
use crate::src::objects::objects::Object;
#[cfg(feature = "v8")]
use crate::src::objects::oddball::Boolean;
#[cfg(feature = "v8")]
use crate::src::objects::shared_function_info::SharedFunctionInfo;
#[cfg(feature = "v8")]
use crate::src::objects::smi::Smi;
#[cfg(feature = "v8")]
use crate::src::objects::source_text_module::{AsyncEvaluationOrdinalCompare, SourceTextModule};
#[cfg(feature = "v8")]
use crate::src::objects::string::{InternalizedString, String};
#[cfg(feature = "v8")]
use crate::src::objects::struct_::AccessorPair;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedSmi, TaggedUnion};
#[cfg(feature = "v8")]
use crate::src::objects::tagged_impl::TaggedImpl;
#[cfg(feature = "v8")]
use crate::src::objects::union::{JSAny, MaybeObject, Number};
#[cfg(feature = "v8")]
use crate::src::parsing::import_attributes::ImportAttributesKeyComparer;
#[cfg(feature = "v8")]
use crate::src::profiler::allocation_tracker::{AllocationTrackerScriptData, RangeStack};
#[cfg(feature = "v8")]
use crate::src::profiler::heap_snapshot_generator::HeapSnapshot;
#[cfg(feature = "v8")]
use crate::src::profiler::profile_generator::{CodeEntry, CodeEntryAndPosition, CodeEntryMapInfo, CpuProfile};
#[cfg(feature = "v8")]
use crate::src::profiler::sampling_heap_profiler::{AllocationNode, SamplingHeapProfilerSample};
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_ast::{Capture, CharacterClassStringLess, Tree};
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_bytecode_peephole::BytecodeSequenceNode;
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_bytecodes::Bytecode;
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_flags::Flag;
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_parser::CaptureNameLess;
#[cfg(feature = "v8")]
use crate::src::roots::roots::RootIndex;
#[cfg(feature = "v8")]
use crate::src::runtime::runtime_test_wasm::WasmCompileControls;
#[cfg(feature = "v8")]
use crate::src::sandbox::cppheap_pointer_table::CppHeapPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::external_pointer_table::ExternalPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::js_dispatch_table::JSDispatchEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::segmented_table::{FreelistHead, SegmentedTableSegment};
#[cfg(feature = "v8")]
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::wasm::baseline::liftoff_compiler::MovableLabel;
#[cfg(feature = "v8")]
use crate::src::wasm::canonical_types::{CanonicalGroup, CanonicalSingletonGroup};
#[cfg(feature = "v8")]
use crate::src::wasm::compilation_environment::CompilationEventCallback;
#[cfg(feature = "v8")]
use crate::src::wasm::decoder::{FullValidationTag, NoValidationTag};
#[cfg(feature = "v8")]
use crate::src::wasm::function_body_decoder_impl::DecodedLocalEntry;
#[cfg(feature = "v8")]
use crate::src::wasm::module_compiler::AsyncCompileJob;
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::ValueType;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_manager::{NativeModule, UnpublishedWasmCode, WasmCode};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_pointer_table::WasmCodePointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_debug::DebugSideTable;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_deopt_data::LiftoffFrameDescriptionForDeopt;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_engine::{IsolateInfo, LogCodesTask, NativeModuleCacheKey, NativeModuleInfo, WeakScriptHandle};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_module::{CompilationPriority, NameMap, WasmModuleSignatureStorage, WireBytesRef};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_objects::WasmFuncRef;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_serialization::DeserializationUnit;
#[cfg(feature = "v8")]
use crate::src::wasm::well_known_imports::WellKnownImport;
#[cfg(feature = "v8")]
use crate::src::zone::zone::{Zone, ZoneObject};
#[cfg(feature = "v8")]
use crate::src::zone::zone_compact_set::ZoneCompactSet;
#[cfg(feature = "v8")]
use crate::src::zone::zone_containers::{NodeVector, ZoneVector};
#[cfg(feature = "v8")]
use crate::src::zone::zone_list::ZoneList;
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapPolicyTypedSlots;
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::MapSlotTypeTypedSlots;
#[cfg(feature = "v8")]
use crate::third_party::inspector_protocol::crdtp::dispatch::{DomainDispatcher, WeakPtr};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::map::MapU32I32Allocator;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{ConstructWithNaFn, ConstructWithNaString};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tree::{
    Deref, GetDeleter, Greater_4, Less_4, Release, TreeEmplaceUniqueClosure_3, TreeEmplaceUniqueClosure_4,
    __tree_node_destructor,
};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tuple::{TupleList, get_mut_0_5, get_mut_1_5, tuple_2};
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::bounded_page_allocator::BoundedPageAllocator;
#[cfg(not(feature = "libv8.so"))]
use crate::src::common::globals::VariableAllocationInfo;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::EqWithXU32;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::{v8_isolate, v8_object};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_function::Function;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_isolate::UseCounterFeature;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_script::{CachedData, Module, ScriptType};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::lib::bit_reference::__bit_iterator;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::lib::variant::{
    CopyConstructorElementOfImplCorpusType, TraitsElementOfImplCorpusType, UnionElementOfImplCorpusTypeI32,
    UnionElementOfImplCorpusTypeU32, UnionFlag, UnionGenericKind, UnionI8, __traits_2, variant, variant_2, variant_3,
};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::strong_alias::ByteSize;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::machine_type::MachineRepresentation;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::source_position_table::PositionTableEntry;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::backend::instruction::{CompareOperandModuloType, Constant, ConstantOperand};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::code_assembler::CodeAssemblerCheckedNode;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::copies::lib::vector::VectorBool;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::execution::isolate::Isolate;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::maglev::maglev_graph::Graph;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::profiler::heap_snapshot_generator::HeapEntry;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::regexp::regexp_nodes;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::utils::allocation::VirtualMemory;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::value_type::{CanonicalTypeIndex, GenericKind};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::wasm_opcodes::WasmOpcode;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::wasm_value::WasmValue;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __default_three_way_comparator<_LHS> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<_LHS>,
}

impl __default_three_way_comparator<u16> {
    #[inline]
    pub unsafe fn call(__lhs: u16, __rhs: u16) -> i32 {
        if __lhs < __rhs {
            return -1;
        }
        if __lhs > __rhs {
            return 1;
        }
        0
    }
}

impl CallWithLhs<u16, u16> for __default_three_way_comparator<u16> {
    #[inline(always)]
    unsafe fn call(__lhs: u16, __rhs: u16) -> i32 { __default_three_way_comparator::<u16>::call(__lhs, __rhs) }
}

#[cfg(feature = "v8")]
rt::forward!(__default_three_way_comparator<f64> as CallWithLhs<f64, f64>: call(__lhs: f64, __rhs: f64) -> i32 = __default_three_way_comparator::<f64>::call);
#[cfg(feature = "unittests")]
rt::forward!(__default_three_way_comparator<f32> as CallWithLhs<f32, f32>: call(__lhs: f32, __rhs: f32) -> i32 = __default_three_way_comparator::<f32>::call);
#[cfg(feature = "v8")]
rt::forward!(__default_three_way_comparator<i32> as CallWithLhs<i32, i32>: call(__lhs: i32, __rhs: i32) -> i32 = __default_three_way_comparator::<i32>::call);
#[cfg(feature = "unittests")]
rt::forward!(__default_three_way_comparator<i64> as CallWithLhs<i64, i64>: call(__lhs: i64, __rhs: i64) -> i32 = __default_three_way_comparator::<i64>::call);
#[cfg(feature = "v8")]
rt::forward!(__default_three_way_comparator<isize> as CallWithLhs<isize, isize>: call(__lhs: isize, __rhs: isize) -> i32 = __default_three_way_comparator::<isize>::call);
#[cfg(feature = "unittests")]
rt::forward!(__default_three_way_comparator<i16> as CallWithLhs<i16, i16>: call(__lhs: i16, __rhs: i16) -> i32 = __default_three_way_comparator::<i16>::call);
#[cfg(feature = "unittests")]
rt::forward!(__default_three_way_comparator<i8> as CallWithLhs<i8, i8>: call(__lhs: i8, __rhs: i8) -> i32 = __default_three_way_comparator::<i8>::call);
#[cfg(feature = "v8")]
rt::forward!(__default_three_way_comparator<u8> as CallWithLhs<u8, u8>: call(__lhs: u8, __rhs: u8) -> i32 = __default_three_way_comparator::<u8>::call);
#[cfg(feature = "v8")]
rt::forward!(__default_three_way_comparator<u32> as CallWithLhs<u32, u32>: call(__lhs: u32, __rhs: u32) -> i32 = __default_three_way_comparator::<u32>::call);
#[cfg(feature = "unittests")]
rt::forward!(__default_three_way_comparator<u64> as CallWithLhs<u64, u64>: call(__lhs: u64, __rhs: u64) -> i32 = __default_three_way_comparator::<u64>::call);
#[cfg(feature = "v8")]
rt::forward!(__default_three_way_comparator<usize> as CallWithLhs<usize, usize>: call(__lhs: usize, __rhs: usize) -> i32 = __default_three_way_comparator::<usize>::call);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __default_three_way_comparator_2<_LHS, _RHS> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(_LHS, _RHS)>,
}

#[cfg(feature = "v8")]
pub type DefaultThreeWayComparatorI32 = __default_three_way_comparator_2<pair<i32, String16>, pair<i32, String16>>;

pub type DefaultThreeWayComparatorIsize = __default_three_way_comparator_2<pair<isize, isize>, pair<isize, isize>>;

#[cfg(feature = "shell")]
pub type DefaultThreeWayComparatorStringModuleType =
    __default_three_way_comparator_2<pair<string, ModuleType>, pair<string, ModuleType>>;

#[cfg(feature = "shell")]
pub type DefaultThreeWayComparatorStringScriptType =
    __default_three_way_comparator_2<pair<string, ScriptType>, pair<string, ScriptType>>;

pub type DefaultThreeWayComparatorUsize = __default_three_way_comparator_2<pair<usize, usize>, pair<usize, usize>>;

#[cfg(feature = "v8")]
pub type DefaultThreeWayComparatorNode =
    __default_three_way_comparator_2<pair<*mut Node, usize>, pair<*mut Node, usize>>;

#[cfg(feature = "torque_base")]
pub type DefaultThreeWayComparatorTorqueMacro =
    __default_three_way_comparator_2<pair<*mut TorqueMacro, SourceId>, pair<*mut TorqueMacro, SourceId>>;

#[cfg(feature = "v8")]
pub type DefaultThreeWayComparatorSlotKind =
    __default_three_way_comparator_2<tuple<SlotKind, i32, *const rt::c_void>, tuple<SlotKind, i32, *const rt::c_void>>;

pub type DefaultThreeWayComparatorU16 =
    __default_three_way_comparator_2<vector<u16, allocator<u16>>, vector<u16, allocator<u16>>>;

impl<const N: usize> __default_three_way_comparator_2<[i8; N], string> {
    #[inline]
    pub unsafe fn call_i8(__lhs: *const [i8; N], __rhs: *const string) -> i32 {
        let res: strong_ordering = compare::cmp(CmpUnspecifiedParam { _empty: 0 }, cmp_str(__rhs, __lhs as *const i8));
        if lt_strong_ordering(res, CmpUnspecifiedParam { _empty: 0 }) {
            return -1;
        }
        if gt_strong_ordering(res, CmpUnspecifiedParam { _empty: 0 }) {
            return 1;
        }
        0
    }

    #[inline]
    pub unsafe fn call(__lhs: *const [i8; N], __rhs: *const string) -> i32 {
        let res = cmp_2(CmpUnspecifiedParam { _empty: 0 }, cmp_str(__rhs, __lhs as *const i8));
        if lt_strong_ordering_2(res, CmpUnspecifiedParam { _empty: 0 }) {
            return -1;
        }
        if gt_strong_ordering_2(res, CmpUnspecifiedParam { _empty: 0 }) {
            return 1;
        }
        0
    }
}

impl __default_three_way_comparator_2<string, string> {
    #[inline]
    pub unsafe fn call(__lhs: *const string, __rhs: *const string) -> i32 {
        let res = crate::lib::string::cmp(__lhs, __rhs);
        if lt_strong_ordering_2(res, CmpUnspecifiedParam { _empty: 0 }) {
            return -1;
        }
        if gt_strong_ordering_2(res, CmpUnspecifiedParam { _empty: 0 }) {
            return 1;
        }
        0
    }
}

impl<_LHS: Copy> __default_three_way_comparator_2<_LHS, _LHS> {
    #[inline]
    pub unsafe fn call_2<T: Copy, U: Copy, V: Copy, W: Copy>(__lhs: T, __rhs: T) -> i32
    where
        T: algorithm::Cmp<U, V, W>,
        U: Lt + Gt,
    {
        let res = <T as algorithm::Cmp<U, V, W>>::cmp(__lhs, __rhs);
        if <U as Lt>::lt(res, CmpUnspecifiedParam { _empty: 0 }) {
            return -1;
        }
        if <U as Gt>::gt(res, CmpUnspecifiedParam { _empty: 0 }) {
            return 1;
        }
        0
    }

    #[inline]
    pub unsafe fn call_3<T: Copy, U: Copy, V: Copy>(__lhs: T, __rhs: T) -> i32
    where
        T: Cmp<U, V>,
    {
        let res = <T as Cmp<U, V>>::cmp(__lhs, __rhs);
        if lt_strong_ordering_2(res, CmpUnspecifiedParam { _empty: 0 }) {
            return -1;
        }
        if gt_strong_ordering_2(res, CmpUnspecifiedParam { _empty: 0 }) {
            return 1;
        }
        0
    }
}

impl __default_three_way_comparator_2<string_view, string> {
    #[inline]
    pub unsafe fn call(__lhs: string_view, __rhs: *const string) -> i32 {
        let res = crate::lib::string_view::cmp::<i8, CharTraitsI8>(__lhs, string::to_string_view(__rhs));
        if lt_strong_ordering_2(res, CmpUnspecifiedParam { _empty: 0 }) {
            return -1;
        }
        if gt_strong_ordering_2(res, CmpUnspecifiedParam { _empty: 0 }) {
            return 1;
        }
        0
    }
}

pub trait Lt: Sized {
    unsafe fn lt(__v: Self, p2: CmpUnspecifiedParam) -> bool;
}

pub trait Gt: Sized {
    unsafe fn gt(__v: Self, p2: CmpUnspecifiedParam) -> bool;
}

pub trait Cmp<_Tp, _Up>: Sized {
    unsafe fn cmp(__x: Self, __y: Self) -> strong_ordering;
}

impl<const N: usize> CallWithLhs<*const [i8; N], *const string> for __default_three_way_comparator_2<[i8; N], string> {
    #[inline(always)]
    unsafe fn call(__lhs: *const [i8; N], __rhs: *const string) -> i32 {
        __default_three_way_comparator_2::<[i8; N], string>::call(__lhs, __rhs)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__default_three_way_comparator_2<*const i8, string> as CallWithLhs<*const i8, *const string>: call(__lhs: *const i8, __rhs: *const string) -> i32 = __default_three_way_comparator_2::<*const i8, string>::call);

impl CallWithLhs<*const string, *const string> for __default_three_way_comparator_2<string, string> {
    #[inline(always)]
    unsafe fn call(__lhs: *const string, __rhs: *const string) -> i32 {
        __default_three_way_comparator_2::<string, string>::call(__lhs, __rhs)
    }
}

impl CallWithLhs<string_view, *const string> for __default_three_way_comparator_2<string_view, string> {
    #[inline(always)]
    unsafe fn call(__lhs: string_view, __rhs: *const string) -> i32 {
        __default_three_way_comparator_2::<string_view, string>::call(__lhs, __rhs)
    }
}

#[cfg(feature = "v8")]
rt::forward!(DefaultThreeWayComparatorSlotKind as CallWithLhs<*const tuple<SlotKind, i32, *const rt::c_void>, *const tuple<SlotKind, i32, *const rt::c_void>>: call(__lhs: *const tuple<SlotKind, i32, *const rt::c_void>, __rhs: *const tuple<SlotKind, i32, *const rt::c_void>) -> i32 = Self::call);

/// Type used to encode that a function takes an integer that represents a number
/// of elements as opposed to a number of bytes.
pub type __element_count = usize;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __empty {
    pub _empty: u8,
}

// __exception_guard is a helper class for writing code with the strong exception guarantee.
//
// When writing code that can throw an exception, one can store rollback instructions in an
// exception guard so that if an exception is thrown at any point during the lifetime of the
// exception guard, it will be rolled back automatically. When the exception guard is done, one
// must mark it as being complete so it isn't rolled back when the exception guard is destroyed.
//
// Exception guards are not default constructible, they can't be copied or assigned to, but
// they can be moved around for convenience.
//
// __exception_guard is a no-op in -fno-exceptions mode to produce better code-gen. This means
// that we don't provide the strong exception guarantees. However, Clang doesn't generate cleanup
// code with exceptions disabled, so even if we wanted to provide the strong exception guarantees
// we couldn't. This is also only relevant for constructs with a stack of
// -fexceptions > -fno-exceptions > -fexceptions code, since the exception can't be caught where
// exceptions are disabled. While -fexceptions > -fno-exceptions is quite common
// (e.g. libc++.dylib > -fno-exceptions), having another layer with exceptions enabled seems a lot
// less common, especially one that tries to catch an exception through -fno-exceptions code.
//
// __exception_guard can help greatly simplify code that would normally be cluttered by
// `#if _LIBCPP_HAS_EXCEPTIONS`. For example:
//
//    template <class Iterator, class Size, class OutputIterator>
//    Iterator uninitialized_copy_n(Iterator iter, Size n, OutputIterator out) {
//        typedef typename iterator_traits<Iterator>::value_type value_type;
//        __exception_guard guard([start=out, &out] {
//            std::destroy(start, out);
//        });
//
//        for (; n > 0; ++iter, ++out, --n) {
//            ::new ((void*)std::addressof(*out)) value_type(*iter);
//        }
//        guard.__complete();
//        return out;
//    }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_exceptions<_Rollback> {
    pub __rollback: _Rollback,
    pub __completed: bool,
}

pub type ExceptionGuardExceptionsInitWithSizeClosure =
    __exception_guard_exceptions<InitWithSizeClosure<i8, CharTraitsI8, __wrap_iter<*mut i8>>>;

#[cfg(feature = "torque_base")]
pub type ExceptionGuardExceptionsDestroyVector =
    __exception_guard_exceptions<vector_destroy_vector<*const Type, allocator<*const Type>, TypeVector>>;

#[cfg(feature = "torque_base")]
pub type ExceptionGuardExceptionsDestroyVector_2 = __exception_guard_exceptions<
    vector_destroy_vector<GenericParameter, allocator<GenericParameter>, GenericParameters>,
>;

#[cfg(feature = "torque_base")]
pub type ExceptionGuardExceptionsDestroyVector_3 =
    __exception_guard_exceptions<vector_destroy_vector<*mut Identifier, allocator<*mut Identifier>, NameVector>>;

#[cfg(feature = "torque_base")]
pub type ExceptionGuardExceptionsDestroyVector_4 = __exception_guard_exceptions<
    vector_destroy_vector<LabelDeclaration, allocator<LabelDeclaration>, LabelDeclarationVector>,
>;

impl<_Rollback: Copy> __exception_guard_exceptions<_Rollback> {
    #[inline]
    pub unsafe fn new(__rollback: _Rollback) -> Self { Self { __rollback, __completed: false } }

    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed = true; }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        _Rollback: Call,
    {
        if !(*this).__completed {
            <_Rollback as Call>::call(&raw const (*this).__rollback);
        }
    }
}

impl<T: Copy>
    __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<pair<string, T>>, *mut pair<string, T>>>
{
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        if !(*this).__completed {
            AllocatorDestroyRangeReverse::<allocator<pair<string, T>>, *mut pair<string, T>>::call_2(
                &raw const (*this).__rollback,
            );
        }
    }
}

impl<T: Copy> __exception_guard_exceptions<vector_destroy_vector<T, allocator<T>, vector<T, allocator<T>>>> {
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self) {
        if !(*this).__completed {
            vector_destroy_vector::<T, allocator<T>, vector<T, allocator<T>>>::call(&raw mut (*this).__rollback);
        }
    }

    #[inline]
    pub unsafe fn destroy_3(this: *mut Self)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        if !(*this).__completed {
            vector_destroy_vector::<T, allocator<T>, vector<T, allocator<T>>>::call_2(&raw mut (*this).__rollback);
        }
    }
}

impl rt::Destroy for __exception_guard_exceptions<InitWithSentinelClosure<istreambuf_iterator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<InitWithSentinelClosure<istreambuf_iterator>>) {
        __exception_guard_exceptions::<InitWithSentinelClosure<istreambuf_iterator>>::destroy(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<InitWithSizeClosureI8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<InitWithSizeClosureI8>) {
        __exception_guard_exceptions::<InitWithSizeClosureI8>::destroy(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<InitWithSizeClosure<i8, CharTraitsI8, *mut i8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<InitWithSizeClosure<i8, CharTraitsI8, *mut i8>>) {
        __exception_guard_exceptions::<InitWithSizeClosure<i8, CharTraitsI8, *mut i8>>::destroy(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<InitWithSizeClosure<i8, CharTraitsI8, *const i8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<InitWithSizeClosure<i8, CharTraitsI8, *const i8>>) {
        __exception_guard_exceptions::<InitWithSizeClosure<i8, CharTraitsI8, *const i8>>::destroy(this)
    }
}

impl rt::Destroy for ExceptionGuardExceptionsInitWithSizeClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExceptionGuardExceptionsInitWithSizeClosure) {
        ExceptionGuardExceptionsInitWithSizeClosure::destroy(this)
    }
}

impl<_Rollback: Copy> NewCopyConstructClosure<_Rollback> for __exception_guard_exceptions<_Rollback> {
    #[inline(always)]
    unsafe fn new(__rollback: _Rollback) -> Self { __exception_guard_exceptions::<_Rollback>::new(__rollback) }
}

pub trait Call: Sized {
    unsafe fn call(this: *const Self);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions<_Rollback> {
    pub __completed: bool,
    pub _of: std::marker::PhantomData<_Rollback>,
}

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedValueConstructNClosure = __exception_guard_noexceptions<
    UninitializedValueConstructNClosure<
        LayeredHashMapEntry<KnownCondition<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>,
    >,
>;

#[cfg(feature = "unittests")]
pub type ExceptionGuardNoexceptionsUninitializedValueConstructNClosure_2 = __exception_guard_noexceptions<
    UninitializedValueConstructNClosure<
        LayeredHashMapEntry<
            KnownCondition<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>>,
        >,
    >,
>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedValueConstructNClosure_3 = __exception_guard_noexceptions<
    UninitializedValueConstructNClosure<ThreadedListBase<LessEqualConstraint, ThreadedListTraits<LessEqualConstraint>>>,
>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure =
    __exception_guard_noexceptions<UninitializedMoveClosure<V<Map>, *mut V<Map>>>;

#[cfg(feature = "unittests")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_2 = __exception_guard_noexceptions<
    UninitializedMoveClosure<DirectHandleUnchecked<HeapNumber>, *mut DirectHandleUnchecked<HeapNumber>>,
>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_3 = __exception_guard_noexceptions<
    UninitializedMoveClosure<DecodedLocalEntry<FullValidationTag>, *mut DecodedLocalEntry<FullValidationTag>>,
>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_4 =
    __exception_guard_noexceptions<UninitializedMoveClosure<V<Any>, *mut V<Any>>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_5 =
    __exception_guard_noexceptions<UninitializedMoveClosure<Handle<Object>, *mut Handle<Object>>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_6 =
    __exception_guard_noexceptions<UninitializedMoveClosure<V<Boolean>, *mut V<Boolean>>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_7 =
    __exception_guard_noexceptions<UninitializedMoveClosure<V<Word32>, *mut V<Word32>>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_8 = __exception_guard_noexceptions<
    UninitializedMoveClosure<DirectHandleUnchecked<JSAny>, *mut DirectHandleUnchecked<JSAny>>,
>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_9 = __exception_guard_noexceptions<
    UninitializedMoveClosure<DirectHandleUnchecked<Object>, *mut DirectHandleUnchecked<Object>>,
>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_10 = __exception_guard_noexceptions<
    UninitializedMoveClosure<DecodedLocalEntry<NoValidationTag>, *mut DecodedLocalEntry<NoValidationTag>>,
>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_11 =
    __exception_guard_noexceptions<UninitializedMoveClosure<Tagged<Map>, *mut Tagged<Map>>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_12 =
    __exception_guard_noexceptions<UninitializedMoveClosure<V<HeapObject>, *mut V<HeapObject>>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_13 =
    __exception_guard_noexceptions<UninitializedMoveClosure<V<Number>, *mut V<Number>>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_14 = __exception_guard_noexceptions<
    UninitializedMoveClosure<DirectHandleUnchecked<JSGeneratorObject>, *mut DirectHandleUnchecked<JSGeneratorObject>>,
>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_15 =
    __exception_guard_noexceptions<UninitializedMoveClosure<V<String>, *mut V<String>>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_16 =
    __exception_guard_noexceptions<UninitializedMoveClosure<V<Float64>, *mut V<Float64>>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_17 =
    __exception_guard_noexceptions<UninitializedMoveClosure<ConstVector<u8>, *mut ConstVector<u8>>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_18 = __exception_guard_noexceptions<
    UninitializedMoveClosure<SnapshotTableSnapshot<ValueType>, *mut SnapshotTableSnapshot<ValueType>>,
>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_19 =
    __exception_guard_noexceptions<UninitializedMoveClosure<V<WasmFuncRef>, *mut V<WasmFuncRef>>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_20 = __exception_guard_noexceptions<
    UninitializedMoveClosure<DirectHandleUnchecked<Map>, *mut DirectHandleUnchecked<Map>>,
>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_21 =
    __exception_guard_noexceptions<UninitializedMoveClosure<V<InternalizedString>, *mut V<InternalizedString>>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_22 =
    __exception_guard_noexceptions<UninitializedMoveClosure<V<Word64>, *mut V<Word64>>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_23 =
    __exception_guard_noexceptions<UninitializedMoveClosure<Handle<Map>, *mut Handle<Map>>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_24 =
    __exception_guard_noexceptions<UninitializedMoveClosure<Tagged<String>, *mut Tagged<String>>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_25 =
    __exception_guard_noexceptions<UninitializedMoveClosure<V<BigInt>, *mut V<BigInt>>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_26 =
    __exception_guard_noexceptions<UninitializedMoveClosure<Tagged<String>, *const Tagged<String>>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_27 = __exception_guard_noexceptions<
    UninitializedMoveClosure<DirectHandleUnchecked<String>, *mut DirectHandleUnchecked<String>>,
>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_28 =
    __exception_guard_noexceptions<UninitializedMoveClosure<V<Smi>, *mut V<Smi>>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsUninitializedMoveClosure_29 =
    __exception_guard_noexceptions<UninitializedMoveClosure<V<Object>, *mut V<Object>>>;

pub type ExceptionGuardNoexceptionsInitWithSizeClosure =
    __exception_guard_noexceptions<InitWithSizeClosure<i8, CharTraitsI8, __wrap_iter<*const u8>>>;

pub type ExceptionGuardNoexceptionsInitWithSizeClosure_2 =
    __exception_guard_noexceptions<InitWithSizeClosure<i8, CharTraitsI8, __wrap_iter<*mut u8>>>;

pub type ExceptionGuardNoexceptionsInitWithSizeClosure_3 =
    __exception_guard_noexceptions<InitWithSizeClosure<i8, CharTraitsI8, __wrap_iter<*const i8>>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsDestroyVector =
    __exception_guard_noexceptions<vector_destroy_vector<SweepingState, allocator<SweepingState>, SpaceStates>>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsDestroyVector_2 = __exception_guard_noexceptions<
    vector_destroy_vector<CodeEntryAndPosition, allocator<CodeEntryAndPosition>, ProfileStackTrace>,
>;

#[cfg(feature = "v8")]
pub type ExceptionGuardNoexceptionsDestroyVector_3 = __exception_guard_noexceptions<
    vector_destroy_vector<PinnedObjectEntry, allocator<PinnedObjectEntry>, PinnedObjects>,
>;

impl<_Rollback: Copy> __exception_guard_noexceptions<_Rollback> {
    #[inline]
    pub unsafe fn new(p1: _Rollback) -> Self { Self { __completed: false, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed = true; }
}

impl<_Rollback: Copy> NewCopyConstructClosure<_Rollback> for __exception_guard_noexceptions<_Rollback> {
    #[inline(always)]
    unsafe fn new(p1: _Rollback) -> Self { __exception_guard_noexceptions::<_Rollback>::new(p1) }
}

pub trait NewCopyConstructClosure<_Rollback>: Sized {
    unsafe fn new(p1: _Rollback) -> Self;
}

#[inline]
pub unsafe fn __make_exception_guard<T: Copy, _Rollback: Copy>(ret: *mut T, __rollback: _Rollback)
where
    T: NewCopyConstructClosure<_Rollback>,
{
    *ret = <T as NewCopyConstructClosure<_Rollback>>::new(__rollback);
}

pub trait AssignMove: Sized {
    unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self;
}

#[inline(always)]
pub unsafe fn __exchange_ptr<T: Copy>(__obj: *mut *mut T, __new_value: *mut *mut rt::c_void) -> *mut T {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<T>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_ptr_2<T: Copy>(__obj: *mut *const T, __new_value: *mut *mut rt::c_void) -> *const T {
    let old_value = *__obj;
    *__obj = std::ptr::null::<T>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange<_T1: Copy>(__obj: *mut _T1, __new_value: _T1) -> _T1 {
    let old_value = *__obj;
    *__obj = __new_value;
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_isize(__obj: *mut isize, __new_value: i32) -> isize {
    let old_value = *__obj;
    *__obj = __new_value as isize;
    old_value
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn __exchange_move<_T1: Copy>(ret: *mut _T1, __obj: *mut _T1, __new_value: *mut _T1)
where
    _T1: rt::Destroy + ConstructMove<*mut _T1, 0, (), (), (), (), (), (), (), (), (), ()> + AssignMove,
{
    <_T1 as ConstructMove<*mut _T1, 0, (), (), (), (), (), (), (), (), (), ()>>::construct_move(ret, __obj);
    let _old_value = rt::guard(ret);
    <_T1 as AssignMove>::assign_move(__obj, __new_value);
    core::mem::forget(_old_value);
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn __exchange_vector<T: Copy>(
    ret: *mut vector<T, allocator<T>>,
    __obj: *mut vector<T, allocator<T>>,
    __new_value: *mut vector<T, allocator<T>>,
) where
    vector<T, allocator<T>>: rt::Destroy,
{
    *ret = vector::<T, allocator<T>>::new_move(__obj);
    let _old_value = rt::guard(ret);
    vector::<T, allocator<T>>::assign_move(__obj, __new_value);
    core::mem::forget(_old_value);
}

#[inline(always)]
pub unsafe fn __exchange_usize(__obj: *mut usize, __new_value: i32) -> usize {
    let old_value = *__obj;
    *__obj = __new_value as usize;
    old_value
}

impl<T: Copy> Exchange<*mut *mut rt::c_void, *mut T, *mut rt::c_void> for *mut *mut T {
    #[inline(always)]
    unsafe fn __exchange(__obj: Self, __new_value: *mut *mut rt::c_void) -> *mut T {
        __exchange_ptr::<T>(__obj, __new_value)
    }
}

impl<T: Copy> Exchange<*mut *mut rt::c_void, *const T, *mut rt::c_void> for *mut *const T {
    #[inline(always)]
    unsafe fn __exchange(__obj: Self, __new_value: *mut *mut rt::c_void) -> *const T {
        __exchange_ptr_2::<T>(__obj, __new_value)
    }
}

rt::forward!(*mut isize as Exchange<i32, isize, i32>: __exchange(__obj: Self, __new_value: i32) -> isize = __exchange_isize);
#[cfg(feature = "v8")]
rt::forward!(*mut u32 as Exchange<i32, u32, i32>: __exchange(__obj: Self, __new_value: i32) -> u32 = __exchange_u32);

impl Exchange<i32, usize, i32> for *mut usize {
    #[inline(always)]
    unsafe fn __exchange(__obj: Self, __new_value: i32) -> usize { __exchange_usize(__obj, __new_value) }
}

pub trait Exchange<T, _T1, _T2>: Sized {
    unsafe fn __exchange(__obj: Self, __new_value: T) -> _T1;
}

#[inline]
pub unsafe fn exchange<_T1: Copy, T: Copy, _T2: Copy>(__obj: *mut _T1, __new_value: T) -> _T1
where
    *mut _T1: Exchange<T, _T1, _T2>,
{
    <*mut _T1 as Exchange<T, _T1, _T2>>::__exchange(__obj, __new_value)
}

#[inline]
pub unsafe fn exchange_2<_T1: Copy>(__obj: *mut _T1, __new_value: _T1) -> _T1 { __exchange::<_T1>(__obj, __new_value) }

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn exchange_move<_T1: Copy>(ret: *mut _T1, __obj: *mut _T1, __new_value: *mut _T1)
where
    _T1: rt::Destroy + ConstructMove<*mut _T1, 0, (), (), (), (), (), (), (), (), (), ()> + AssignMove,
{
    __exchange_move::<_T1>(ret, __obj, __new_value);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn exchange_vector<T: Copy>(
    ret: *mut vector<T, allocator<T>>,
    __obj: *mut vector<T, allocator<T>>,
    __new_value: *mut vector<T, allocator<T>>,
) where
    vector<T, allocator<T>>: rt::Destroy,
{
    __exchange_vector::<T>(ret, __obj, __new_value);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_t {
    pub _empty: u8,
}

pub const IN_PLACE: in_place_t = in_place_t { _empty: 0 };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_type_t<_Tp> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<_Tp>,
}

#[cfg(feature = "unittests")]
pub type InPlaceTypeTCopyableAnyTuple = in_place_type_t<tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>>;

#[cfg(feature = "unittests")]
pub type InPlaceTypeTElementOfImplCorpusTypeTupleCopyableAny =
    in_place_type_t<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>>;

pub type InPlaceTypeTElementOfImplCorpusTypeTupleElementOfImplCorpusType =
    in_place_type_t<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>;

#[cfg(feature = "unittests")]
pub type InPlaceTypeTCopyableAnyList = in_place_type_t<TupleList<list<CopyableAny, allocator<CopyableAny>>>>;

pub type InPlaceTypeTI32 = in_place_type_t<TupleListList<list<i32, allocator<i32>>>>;

#[cfg(feature = "unittests")]
pub type InPlaceTypeTString =
    in_place_type_t<TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>>;

#[cfg(feature = "unittests")]
pub type InPlaceTypeTElementOfImplCorpusTypeTupleVariant = in_place_type_t<
    TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>,
>;

#[cfg(feature = "unittests")]
pub type InPlaceTypeTTuple = in_place_type_t<
    TupleList<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>,
>;

#[cfg(feature = "unittests")]
pub type InPlaceTypeTVariant = in_place_type_t<TupleList<list<VariantVariant, allocator<VariantVariant>>>>;

#[cfg(feature = "unittests")]
pub type InPlaceTypeTI8 = in_place_type_t<variant_2<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>>;

#[cfg(feature = "unittests")]
pub type InPlaceTypeTElementOfImplCorpusTypeVariantI32 =
    in_place_type_t<variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>>;

#[cfg(feature = "unittests")]
pub type InPlaceTypeTElementOfImplCorpusTypeVariantU32 =
    in_place_type_t<variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>>;

#[cfg(feature = "unittests")]
pub type InPlaceTypeTFlag = in_place_type_t<variant_2<__traits_2<Flag, Flag>, UnionFlag>>;

#[cfg(feature = "unittests")]
pub type InPlaceTypeTGenericKind = in_place_type_t<variant_2<__traits_2<GenericKind, u32>, UnionGenericKind>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct in_place_index_t<const IDX: usize> {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __integer_sequence_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __integer_sequence_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __integer_sequence {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct integer_sequence_19<_Tp> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<_Tp>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct integer_sequence_10<_Tp> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<_Tp>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct integer_sequence_9<_Tp> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<_Tp>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct integer_sequence_7<_Tp> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<_Tp>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct integer_sequence_5<_Tp> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<_Tp>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct integer_sequence_4<_Tp> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<_Tp>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct integer_sequence<_Tp> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<_Tp>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct integer_sequence_2<_Tp> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<_Tp>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct integer_sequence_0<_Tp> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<_Tp>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct integer_sequence_1 {
    pub _empty: u8,
}

#[inline]
pub unsafe fn __is_pointer_in_range<_Tp: Copy>(__begin: *const _Tp, __end: *const _Tp, __ptr: *const _Tp) -> bool {
    rt::check!(__is_valid_range::<_Tp>(__begin, __end), __libcpp_verbose_abort(c"%s".as_ptr(), c"is_pointer_in_range.h:38: libc++ Hardening assertion std::__is_valid_range(__begin, __end) failed: [__begin, __end) is not a valid range\n".as_ptr()));
    !rt::zeroed!(LessVoid).call::<_Tp>(__ptr, __begin) && rt::zeroed!(LessVoid).call::<_Tp>(__ptr, __end)
}

#[inline]
pub unsafe fn __is_pointer_in_range_str<_Up: Copy>(__begin: *const i8, __end: *const i8, __ptr: *const _Up) -> bool {
    __begin <= __ptr as *const i8 && (__ptr as *const i8) < __end
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result<_Comparator, _LHS> {
    pub __comp: *const _Comparator,
    pub __lhs: *const _LHS,
    pub __rhs: *const _LHS,
}

impl<_Comparator: Copy, _LHS: Copy> __lazy_compare_result<_Comparator, _LHS> {
    #[inline]
    pub unsafe fn new(__comp: *const _Comparator, __lhs: *const _LHS, __rhs: *const _LHS) -> Self {
        Self { __comp, __lhs, __rhs }
    }
}

impl<T: Copy> __lazy_compare_result<less<*const T>, *const T> {
    #[inline]
    pub unsafe fn __less_2(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_2(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl<T: Copy> __lazy_compare_result<less<*mut T>, *mut T> {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl<T: Copy> __lazy_compare_result<functional::LessVoid, *mut T> {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_ptr::<T>(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_ptr::<T>(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl<T: Copy> __lazy_compare_result<functional::LessVoid, *const T> {
    #[inline]
    pub unsafe fn __less_4(this: *const Self) -> bool {
        let result = (*(*this).__comp).call::<T>(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __less_5(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp).call::<T>(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_4(this: *const Self) -> bool {
        let result = (*(*this).__comp).call::<T>(*(*this).__rhs, *(*this).__lhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_5(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp).call::<T>(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl<_LHS: Copy> __lazy_compare_result<functional::LessVoid, _LHS> {
    #[inline]
    pub unsafe fn __less_3(this: *const Self) -> bool
    where
        _LHS: LtWithA,
    {
        let result = (*(*this).__comp).call_3::<_LHS>(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __less_2(this: *const Self) -> bool
    where
        _LHS: functional::Lt,
    {
        let result = (*(*this).__comp).call_2::<_LHS>((*this).__lhs, (*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_3(this: *const Self) -> bool
    where
        _LHS: LtWithA,
    {
        let result = (*(*this).__comp).call_3::<_LHS>(*(*this).__rhs, *(*this).__lhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_2(this: *const Self) -> bool
    where
        _LHS: functional::Lt,
    {
        let result = (*(*this).__comp).call_2::<_LHS>((*this).__rhs, (*this).__lhs);
        result
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize> __lazy_compare_result<functional::LessVoid, SegmentedTableSegment<T, N>> {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_segmented_table_segment::<T, N>(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_segmented_table_segment::<T, N>(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl __lazy_compare_result<AddressEndOrder, *mut RegionAllocatorRegion> {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl __lazy_compare_result<SizeAddressOrder, *mut RegionAllocatorRegion> {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl<_Comparator: Copy, T: Copy> __lazy_compare_result<_Comparator, *const T> {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool
    where
        _Comparator: CallWithLhsAndLhs<T>,
    {
        let result = <_Comparator as CallWithLhsAndLhs<T>>::call((*this).__comp, *(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool
    where
        _Comparator: CallWithLhsAndLhs<T>,
    {
        let result = <_Comparator as CallWithLhsAndLhs<T>>::call((*this).__comp, *(*this).__rhs, *(*this).__lhs);
        result
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, const N: i32> __lazy_compare_result<CaptureNameLess<T, N>, *mut Capture> {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

pub trait CallWithLhsAndLhs<T>: Sized {
    unsafe fn call(this: *const Self, lhs: *const T, rhs: *const T) -> bool;
}

#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<TopLevelLiveRangeComparator, *mut TopLevelLiveRange> as Less: __less(this: *const Self) -> bool = __lazy_compare_result::<TopLevelLiveRangeComparator, *mut TopLevelLiveRange>::__less);
#[cfg(feature = "unittests")]
rt::forward!(__lazy_compare_result<LengthThenLex, string> as Less: __less(this: *const Self) -> bool = __lazy_compare_result::<LengthThenLex, string>::__less);

impl<T: Copy> Less for __lazy_compare_result<less<*const T>, *const T> {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool { __lazy_compare_result::<less<*const T>, *const T>::__less_2(this) }
}

impl<T: Copy> Less for __lazy_compare_result<less<*mut T>, *mut T> {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool { __lazy_compare_result::<less<*mut T>, *mut T>::__less(this) }
}

#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<less<NativeModuleCacheKey>, NativeModuleCacheKey> as Less: __less(this: *const Self) -> bool = __lazy_compare_result::<less<NativeModuleCacheKey>, NativeModuleCacheKey>::__less);

impl<T: Copy> Less_2 for __lazy_compare_result<functional::LessVoid, *mut T> {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool { __lazy_compare_result::<functional::LessVoid, *mut T>::__less(this) }
}

#[cfg(feature = "torque_base")]
rt::forward!(__lazy_compare_result<functional::LessVoid, Option<unsafe fn(*mut *const i8) -> bool>> as Less_3: __less(this: *const Self) -> bool = __lazy_compare_result::<functional::LessVoid, Option<unsafe fn(*mut *const i8) -> bool>>::__less);

impl<T: Copy> Less_2 for __lazy_compare_result<functional::LessVoid, *const T> {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, *const T>::__less_4(this)
    }
}

impl<T: Copy> Less_3 for __lazy_compare_result<functional::LessVoid, *const T> {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, *const T>::__less_5(this)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(__lazy_compare_result<functional::LessVoid, UseCounterFeature> as Less_2: __less(this: *const Self) -> bool = __lazy_compare_result::<functional::LessVoid, UseCounterFeature>::__less);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<functional::LessVoid, Builtin> as Less_2: __less(this: *const Self) -> bool = Self::__less_3);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<functional::LessVoid, RootIndex> as Less_2: __less(this: *const Self) -> bool = Self::__less_3);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<functional::LessVoid, ElementsKind> as Less_2: __less(this: *const Self) -> bool = __lazy_compare_result::<functional::LessVoid, ElementsKind>::__less);
#[cfg(feature = "unittests")]
rt::forward!(__lazy_compare_result<functional::LessVoid, MachineRepresentation> as Less_2: __less(this: *const Self) -> bool = __lazy_compare_result::<functional::LessVoid, MachineRepresentation>::__less);

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize> Less_2 for __lazy_compare_result<functional::LessVoid, SegmentedTableSegment<T, N>> {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, SegmentedTableSegment<T, N>>::__less(this)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<functional::LessVoid, Tagged<AccessorPair>> as Less_2: __less(this: *const Self) -> bool = __lazy_compare_result::<functional::LessVoid, Tagged<AccessorPair>>::__less);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<functional::LessVoid, TaggedSmi> as Less_2: __less(this: *const Self) -> bool = __lazy_compare_result::<functional::LessVoid, TaggedSmi>::__less);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<functional::LessVoid, MoveKey> as Less_2: __less(this: *const Self) -> bool = Self::__less_2);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<functional::LessVoid, NativeModuleCacheKey> as Less_2: __less(this: *const Self) -> bool = Self::__less_2);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<functional::LessVoid, String16> as Less_2: __less(this: *const Self) -> bool = Self::__less_2);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<functional::LessVoid, HeapObjectRef> as Less_2: __less(this: *const Self) -> bool = __lazy_compare_result::<functional::LessVoid, HeapObjectRef>::__less);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<functional::LessVoid, MapRef> as Less_2: __less(this: *const Self) -> bool = __lazy_compare_result::<functional::LessVoid, MapRef>::__less);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<functional::LessVoid, RpoNumber> as Less_2: __less(this: *const Self) -> bool = __lazy_compare_result::<functional::LessVoid, RpoNumber>::__less);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<functional::LessVoid, Variable> as Less_2: __less(this: *const Self) -> bool = __lazy_compare_result::<functional::LessVoid, Variable>::__less);
#[cfg(feature = "unittests")]
rt::forward!(__lazy_compare_result<functional::LessVoid, InterpreterStateKey> as Less_2: __less(this: *const Self) -> bool = __lazy_compare_result::<functional::LessVoid, InterpreterStateKey>::__less);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<functional::LessVoid, OpIndex> as Less_2: __less(this: *const Self) -> bool = __lazy_compare_result::<functional::LessVoid, OpIndex>::__less);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<functional::LessVoid, PropertyKey> as Less_2: __less(this: *const Self) -> bool = __lazy_compare_result::<functional::LessVoid, PropertyKey>::__less);
#[cfg(feature = "torque_base")]
rt::forward!(__lazy_compare_result<functional::LessVoid, CppInclude> as Less_3: __less(this: *const Self) -> bool = __lazy_compare_result::<functional::LessVoid, CppInclude>::__less);
#[cfg(feature = "torque_base")]
rt::forward!(__lazy_compare_result<functional::LessVoid, DefinitionLocation> as Less_3: __less(this: *const Self) -> bool = __lazy_compare_result::<functional::LessVoid, DefinitionLocation>::__less);
#[cfg(feature = "torque_base")]
rt::forward!(__lazy_compare_result<functional::LessVoid, SourceId> as Less_3: __less(this: *const Self) -> bool = __lazy_compare_result::<functional::LessVoid, SourceId>::__less);
#[cfg(feature = "testing")]
rt::forward!(__lazy_compare_result<functional::LessVoid, WasmOpcode> as Less_2: __less(this: *const Self) -> bool = __lazy_compare_result::<functional::LessVoid, WasmOpcode>::__less);
#[cfg(feature = "unittests")]
rt::forward!(__lazy_compare_result<functional::LessVoid, ShuffleKey> as Less_2: __less(this: *const Self) -> bool = __lazy_compare_result::<functional::LessVoid, ShuffleKey>::__less);
#[cfg(feature = "testing")]
rt::forward!(__lazy_compare_result<ExpectationLess, Expectation> as Less: __less(this: *const Self) -> bool = __lazy_compare_result::<ExpectationLess, Expectation>::__less);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<StartAddressLess, AddressRegion> as Less: __less(this: *const Self) -> bool = __lazy_compare_result::<StartAddressLess, AddressRegion>::__less);
rt::forward!(__lazy_compare_result<AddressEndOrder, *mut RegionAllocatorRegion> as Less: __less(this: *const Self) -> bool = __lazy_compare_result::<AddressEndOrder, *mut RegionAllocatorRegion>::__less);
rt::forward!(__lazy_compare_result<SizeAddressOrder, *mut RegionAllocatorRegion> as Less: __less(this: *const Self) -> bool = __lazy_compare_result::<SizeAddressOrder, *mut RegionAllocatorRegion>::__less);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<ImportAttributesKeyComparer, *const AstRawString> as Less: __less(this: *const Self) -> bool = Self::__less);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<AstRawStringComparer, *const AstRawString> as Less: __less(this: *const Self) -> bool = Self::__less);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<ModuleRequestComparer, *const AstModuleRequest> as Less: __less(this: *const Self) -> bool = Self::__less);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<AsyncEvaluationOrdinalCompare, Handle<SourceTextModule>> as Less: __less(this: *const Self) -> bool = __lazy_compare_result::<AsyncEvaluationOrdinalCompare, Handle<SourceTextModule>>::__less);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<ImplComparator, *mut CodeAssemblerVariableImpl> as Less: __less(this: *const Self) -> bool = __lazy_compare_result::<ImplComparator, *mut CodeAssemblerVariableImpl>::__less);
#[cfg(feature = "unittests")]
rt::forward!(__lazy_compare_result<CompareOperandModuloType, InstructionOperand> as Less: __less(this: *const Self) -> bool = __lazy_compare_result::<CompareOperandModuloType, InstructionOperand>::__less);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<DelayedInsertionMapCompare, pair<*mut ParallelMove, InstructionOperand>> as Less: __less(this: *const Self) -> bool = __lazy_compare_result::<DelayedInsertionMapCompare, pair<*mut ParallelMove, InstructionOperand>>::__less);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<CandidateCompare, JSInliningHeuristicCandidate> as Less: __less(this: *const Self) -> bool = __lazy_compare_result::<CandidateCompare, JSInliningHeuristicCandidate>::__less);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<OperandAsKeyLess, InstructionOperand> as Less: __less(this: *const Self) -> bool = __lazy_compare_result::<OperandAsKeyLess, InstructionOperand>::__less);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<BlockCmp, *const Block> as Less: __less(this: *const Self) -> bool = __lazy_compare_result::<BlockCmp, *const Block>::__less_block_cmp);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<StoreInfoCompare, StoreLoadInfo<StoreOp>> as Less: __less(this: *const Self) -> bool = __lazy_compare_result::<StoreInfoCompare, StoreLoadInfo<StoreOp>>::__less);
#[cfg(feature = "unittests")]
rt::forward!(__lazy_compare_result<PositionTableEntryComparer, PositionTableEntry> as Less: __less(this: *const Self) -> bool = __lazy_compare_result::<PositionTableEntryComparer, PositionTableEntry>::__less);

#[cfg(feature = "v8")]
impl<T: Copy, const N: i32> Less for __lazy_compare_result<CaptureNameLess<T, N>, *mut Capture> {
    #[inline(always)]
    unsafe fn __less(this: *const Self) -> bool {
        __lazy_compare_result::<CaptureNameLess<T, N>, *mut Capture>::__less(this)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<CharacterClassStringLess, ConstVector<u32>> as Less: __less(this: *const Self) -> bool = __lazy_compare_result::<CharacterClassStringLess, ConstVector<u32>>::__less);
#[cfg(feature = "torque_base")]
rt::forward!(__lazy_compare_result<CompareUnconstrainedTypes, *mut InstanceTypeTree> as Less_4: __less(this: *const Self) -> bool = __lazy_compare_result::<CompareUnconstrainedTypes, *mut InstanceTypeTree>::__less);
#[cfg(feature = "torque_base")]
rt::forward!(__lazy_compare_result<TypeLess, *const Type> as Less_4: __less(this: *const Self) -> bool = __lazy_compare_result::<TypeLess, *const Type>::__less_type_less);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<TopLevelLiveRangeComparator, *mut TopLevelLiveRange> as Greater: __greater(this: *const Self) -> bool = __lazy_compare_result::<TopLevelLiveRangeComparator, *mut TopLevelLiveRange>::__greater);
#[cfg(feature = "unittests")]
rt::forward!(__lazy_compare_result<LengthThenLex, string> as Greater: __greater(this: *const Self) -> bool = __lazy_compare_result::<LengthThenLex, string>::__greater);

impl<T: Copy> Greater for __lazy_compare_result<less<*const T>, *const T> {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool {
        __lazy_compare_result::<less<*const T>, *const T>::__greater_2(this)
    }
}

impl<T: Copy> Greater for __lazy_compare_result<less<*mut T>, *mut T> {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool { __lazy_compare_result::<less<*mut T>, *mut T>::__greater(this) }
}

#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<less<NativeModuleCacheKey>, NativeModuleCacheKey> as Greater: __greater(this: *const Self) -> bool = __lazy_compare_result::<less<NativeModuleCacheKey>, NativeModuleCacheKey>::__greater);

impl<T: Copy> Greater_2 for __lazy_compare_result<functional::LessVoid, *mut T> {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, *mut T>::__greater(this)
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(__lazy_compare_result<functional::LessVoid, Option<unsafe fn(*mut *const i8) -> bool>> as Greater_3: __greater(this: *const Self) -> bool = __lazy_compare_result::<functional::LessVoid, Option<unsafe fn(*mut *const i8) -> bool>>::__greater);

impl<T: Copy> Greater_2 for __lazy_compare_result<functional::LessVoid, *const T> {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, *const T>::__greater_4(this)
    }
}

impl<T: Copy> Greater_3 for __lazy_compare_result<functional::LessVoid, *const T> {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, *const T>::__greater_5(this)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(__lazy_compare_result<functional::LessVoid, UseCounterFeature> as Greater_2: __greater(this: *const Self) -> bool = __lazy_compare_result::<functional::LessVoid, UseCounterFeature>::__greater);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<functional::LessVoid, Builtin> as Greater_2: __greater(this: *const Self) -> bool = Self::__greater_3);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<functional::LessVoid, RootIndex> as Greater_2: __greater(this: *const Self) -> bool = Self::__greater_3);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<functional::LessVoid, ElementsKind> as Greater_2: __greater(this: *const Self) -> bool = __lazy_compare_result::<functional::LessVoid, ElementsKind>::__greater);
#[cfg(feature = "unittests")]
rt::forward!(__lazy_compare_result<functional::LessVoid, MachineRepresentation> as Greater_2: __greater(this: *const Self) -> bool = __lazy_compare_result::<functional::LessVoid, MachineRepresentation>::__greater);

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize> Greater_2 for __lazy_compare_result<functional::LessVoid, SegmentedTableSegment<T, N>> {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool {
        __lazy_compare_result::<functional::LessVoid, SegmentedTableSegment<T, N>>::__greater(this)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<functional::LessVoid, Tagged<AccessorPair>> as Greater_2: __greater(this: *const Self) -> bool = __lazy_compare_result::<functional::LessVoid, Tagged<AccessorPair>>::__greater);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<functional::LessVoid, TaggedSmi> as Greater_2: __greater(this: *const Self) -> bool = __lazy_compare_result::<functional::LessVoid, TaggedSmi>::__greater);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<functional::LessVoid, MoveKey> as Greater_2: __greater(this: *const Self) -> bool = Self::__greater_2);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<functional::LessVoid, NativeModuleCacheKey> as Greater_2: __greater(this: *const Self) -> bool = Self::__greater_2);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<functional::LessVoid, String16> as Greater_2: __greater(this: *const Self) -> bool = Self::__greater_2);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<functional::LessVoid, HeapObjectRef> as Greater_2: __greater(this: *const Self) -> bool = __lazy_compare_result::<functional::LessVoid, HeapObjectRef>::__greater);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<functional::LessVoid, MapRef> as Greater_2: __greater(this: *const Self) -> bool = __lazy_compare_result::<functional::LessVoid, MapRef>::__greater);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<functional::LessVoid, RpoNumber> as Greater_2: __greater(this: *const Self) -> bool = __lazy_compare_result::<functional::LessVoid, RpoNumber>::__greater);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<functional::LessVoid, Variable> as Greater_2: __greater(this: *const Self) -> bool = __lazy_compare_result::<functional::LessVoid, Variable>::__greater);
#[cfg(feature = "unittests")]
rt::forward!(__lazy_compare_result<functional::LessVoid, InterpreterStateKey> as Greater_2: __greater(this: *const Self) -> bool = __lazy_compare_result::<functional::LessVoid, InterpreterStateKey>::__greater);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<functional::LessVoid, OpIndex> as Greater_2: __greater(this: *const Self) -> bool = __lazy_compare_result::<functional::LessVoid, OpIndex>::__greater);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<functional::LessVoid, PropertyKey> as Greater_2: __greater(this: *const Self) -> bool = __lazy_compare_result::<functional::LessVoid, PropertyKey>::__greater);
#[cfg(feature = "torque_base")]
rt::forward!(__lazy_compare_result<functional::LessVoid, CppInclude> as Greater_3: __greater(this: *const Self) -> bool = __lazy_compare_result::<functional::LessVoid, CppInclude>::__greater);
#[cfg(feature = "torque_base")]
rt::forward!(__lazy_compare_result<functional::LessVoid, DefinitionLocation> as Greater_3: __greater(this: *const Self) -> bool = __lazy_compare_result::<functional::LessVoid, DefinitionLocation>::__greater);
#[cfg(feature = "torque_base")]
rt::forward!(__lazy_compare_result<functional::LessVoid, SourceId> as Greater_3: __greater(this: *const Self) -> bool = __lazy_compare_result::<functional::LessVoid, SourceId>::__greater);
#[cfg(feature = "testing")]
rt::forward!(__lazy_compare_result<functional::LessVoid, WasmOpcode> as Greater_2: __greater(this: *const Self) -> bool = __lazy_compare_result::<functional::LessVoid, WasmOpcode>::__greater);
#[cfg(feature = "unittests")]
rt::forward!(__lazy_compare_result<functional::LessVoid, ShuffleKey> as Greater_2: __greater(this: *const Self) -> bool = __lazy_compare_result::<functional::LessVoid, ShuffleKey>::__greater);
#[cfg(feature = "testing")]
rt::forward!(__lazy_compare_result<ExpectationLess, Expectation> as Greater: __greater(this: *const Self) -> bool = __lazy_compare_result::<ExpectationLess, Expectation>::__greater);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<StartAddressLess, AddressRegion> as Greater: __greater(this: *const Self) -> bool = __lazy_compare_result::<StartAddressLess, AddressRegion>::__greater);
rt::forward!(__lazy_compare_result<AddressEndOrder, *mut RegionAllocatorRegion> as Greater: __greater(this: *const Self) -> bool = __lazy_compare_result::<AddressEndOrder, *mut RegionAllocatorRegion>::__greater);
rt::forward!(__lazy_compare_result<SizeAddressOrder, *mut RegionAllocatorRegion> as Greater: __greater(this: *const Self) -> bool = __lazy_compare_result::<SizeAddressOrder, *mut RegionAllocatorRegion>::__greater);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<ImportAttributesKeyComparer, *const AstRawString> as Greater: __greater(this: *const Self) -> bool = Self::__greater);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<AstRawStringComparer, *const AstRawString> as Greater: __greater(this: *const Self) -> bool = Self::__greater);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<ModuleRequestComparer, *const AstModuleRequest> as Greater: __greater(this: *const Self) -> bool = Self::__greater);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<AsyncEvaluationOrdinalCompare, Handle<SourceTextModule>> as Greater: __greater(this: *const Self) -> bool = __lazy_compare_result::<AsyncEvaluationOrdinalCompare, Handle<SourceTextModule>>::__greater);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<ImplComparator, *mut CodeAssemblerVariableImpl> as Greater: __greater(this: *const Self) -> bool = __lazy_compare_result::<ImplComparator, *mut CodeAssemblerVariableImpl>::__greater);
#[cfg(feature = "unittests")]
rt::forward!(__lazy_compare_result<CompareOperandModuloType, InstructionOperand> as Greater: __greater(this: *const Self) -> bool = __lazy_compare_result::<CompareOperandModuloType, InstructionOperand>::__greater);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<DelayedInsertionMapCompare, pair<*mut ParallelMove, InstructionOperand>> as Greater: __greater(this: *const Self) -> bool = __lazy_compare_result::<DelayedInsertionMapCompare, pair<*mut ParallelMove, InstructionOperand>>::__greater);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<CandidateCompare, JSInliningHeuristicCandidate> as Greater: __greater(this: *const Self) -> bool = __lazy_compare_result::<CandidateCompare, JSInliningHeuristicCandidate>::__greater);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<OperandAsKeyLess, InstructionOperand> as Greater: __greater(this: *const Self) -> bool = __lazy_compare_result::<OperandAsKeyLess, InstructionOperand>::__greater);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<BlockCmp, *const Block> as Greater: __greater(this: *const Self) -> bool = __lazy_compare_result::<BlockCmp, *const Block>::__greater_block_cmp);
#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<StoreInfoCompare, StoreLoadInfo<StoreOp>> as Greater: __greater(this: *const Self) -> bool = __lazy_compare_result::<StoreInfoCompare, StoreLoadInfo<StoreOp>>::__greater);
#[cfg(feature = "unittests")]
rt::forward!(__lazy_compare_result<PositionTableEntryComparer, PositionTableEntry> as Greater: __greater(this: *const Self) -> bool = __lazy_compare_result::<PositionTableEntryComparer, PositionTableEntry>::__greater);

#[cfg(feature = "v8")]
impl<T: Copy, const N: i32> Greater for __lazy_compare_result<CaptureNameLess<T, N>, *mut Capture> {
    #[inline(always)]
    unsafe fn __greater(this: *const Self) -> bool {
        __lazy_compare_result::<CaptureNameLess<T, N>, *mut Capture>::__greater(this)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__lazy_compare_result<CharacterClassStringLess, ConstVector<u32>> as Greater: __greater(this: *const Self) -> bool = __lazy_compare_result::<CharacterClassStringLess, ConstVector<u32>>::__greater);
#[cfg(feature = "torque_base")]
rt::forward!(__lazy_compare_result<CompareUnconstrainedTypes, *mut InstanceTypeTree> as Greater_4: __greater(this: *const Self) -> bool = __lazy_compare_result::<CompareUnconstrainedTypes, *mut InstanceTypeTree>::__greater);
#[cfg(feature = "torque_base")]
rt::forward!(__lazy_compare_result<TypeLess, *const Type> as Greater_4: __greater(this: *const Self) -> bool = __lazy_compare_result::<TypeLess, *const Type>::__greater_type_less);

/// This class provides three way comparison between _LHS and _RHS as efficiently as possible. This can be specialized if
/// a comparator only compares part of the object, potentially allowing an efficient three way comparison between the
/// subobjects. The specialization should use the __lazy_synth_three_way_comparator for the subobjects to achieve this.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_2<_Comparator, _LHS> {
    pub __comp: *const _Comparator,
    pub _of: std::marker::PhantomData<_LHS>,
}

impl<_Comparator: Copy, _LHS: Copy> __lazy_synth_three_way_comparator_2<_Comparator, _LHS> {
    #[inline]
    pub unsafe fn new(__comp: *const _Comparator) -> Self { Self { __comp, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const _LHS,
        __rhs: *const _LHS,
    ) -> __lazy_compare_result<_Comparator, _LHS> {
        __lazy_compare_result::<_Comparator, _LHS>::new((*this).__comp, __lhs, __rhs)
    }
}

impl<_Comparator: Copy, _LHS: Copy> tree::New<_Comparator> for __lazy_synth_three_way_comparator_2<_Comparator, _LHS> {
    #[inline(always)]
    unsafe fn new(__comp: *const _Comparator) -> Self {
        __lazy_synth_three_way_comparator_2::<_Comparator, _LHS>::new(__comp)
    }
}

impl<_LHS: Copy, _Comparator: Copy> CallTopLevelLiveRange<_LHS, _LHS, _Comparator, _LHS>
    for __lazy_synth_three_way_comparator_2<_Comparator, _LHS>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        __lhs: *const _LHS,
        __rhs: *const _LHS,
    ) -> __lazy_compare_result<_Comparator, _LHS> {
        __lazy_synth_three_way_comparator_2::<_Comparator, _LHS>::call(this, __lhs, __rhs)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __eager_compare_result {
    pub __res: i32,
}

impl __eager_compare_result {
    #[inline]
    pub unsafe fn new(__res: i32) -> Self { Self { __res } }

    #[inline]
    pub unsafe fn new_2(__res: i32) -> Self { Self { __res } }

    #[inline]
    pub unsafe fn __less_2(self) -> bool { self.__res < 0 }

    #[inline]
    pub unsafe fn __less(self) -> bool { self.__res < 0 }

    #[inline]
    pub unsafe fn __greater(self) -> bool { self.__res > 0 }

    #[inline]
    pub unsafe fn __greater_2(self) -> bool { self.__res > 0 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator<_Comparator, _LHS, _RHS> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(_Comparator, _LHS, _RHS)>,
}

#[cfg(feature = "shell")]
pub type LazySynthThreeWayComparatorStringString = __lazy_synth_three_way_comparator<
    less<pair<string, ModuleType>>,
    pair<string, ModuleType>,
    pair<string, ModuleType>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI32 =
    __lazy_synth_three_way_comparator<functional::LessVoid, pair<i32, String16>, pair<i32, String16>>;

pub type LazySynthThreeWayComparatorIsize =
    __lazy_synth_three_way_comparator<functional::LessVoid, pair<isize, isize>, pair<isize, isize>>;

#[cfg(feature = "shell")]
pub type LazySynthThreeWayComparatorStringVoidModuleType =
    __lazy_synth_three_way_comparator<functional::LessVoid, pair<string, ModuleType>, pair<string, ModuleType>>;

#[cfg(feature = "shell")]
pub type LazySynthThreeWayComparatorStringVoidScriptType =
    __lazy_synth_three_way_comparator<functional::LessVoid, pair<string, ScriptType>, pair<string, ScriptType>>;

pub type LazySynthThreeWayComparatorUsize =
    __lazy_synth_three_way_comparator<functional::LessVoid, pair<usize, usize>, pair<usize, usize>>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNode =
    __lazy_synth_three_way_comparator<functional::LessVoid, pair<*mut Node, usize>, pair<*mut Node, usize>>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorTorqueMacro = __lazy_synth_three_way_comparator<
    functional::LessVoid,
    pair<*mut TorqueMacro, SourceId>,
    pair<*mut TorqueMacro, SourceId>,
>;

#[cfg(feature = "shell")]
pub type LazySynthThreeWayComparatorWorker =
    __lazy_synth_three_way_comparator<functional::LessVoid, shared_ptr<Worker>, shared_ptr<Worker>>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNativeModule =
    __lazy_synth_three_way_comparator<functional::LessVoid, shared_ptr<NativeModule>, shared_ptr<NativeModule>>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorSlotKind = __lazy_synth_three_way_comparator<
    functional::LessVoid,
    tuple<SlotKind, i32, *const rt::c_void>,
    tuple<SlotKind, i32, *const rt::c_void>,
>;

pub type LazySynthThreeWayComparatorU16 =
    __lazy_synth_three_way_comparator<functional::LessVoid, vector<u16, allocator<u16>>, vector<u16, allocator<u16>>>;

impl<_Comparator: Copy, _LHS: Copy, _RHS: Copy> __lazy_synth_three_way_comparator<_Comparator, _LHS, _RHS> {
    /// This lifetimebound annotation is technically incorrect, but other specializations actually capture the lifetime of
    /// the comparator.
    #[inline]
    pub unsafe fn new(p1: _Comparator) -> Self { Self { _empty: 0, _of: std::marker::PhantomData } }

    /// Same comment as above.
    #[inline]
    pub unsafe fn call<T: Copy, U: Copy, V: Copy>(__lhs: T, __rhs: U) -> __eager_compare_result
    where
        V: CallWithLhs<T, U>,
    {
        __eager_compare_result::new_2(<V as CallWithLhs<T, U>>::call(__lhs, __rhs))
    }
}

impl<_Comparator: Copy, _LHS: Copy> __lazy_synth_three_way_comparator<_Comparator, _LHS, _LHS> {
    #[inline]
    pub unsafe fn call_3<T: Copy, U: Copy, V: Copy, W: Copy>(__lhs: T, __rhs: T) -> __eager_compare_result
    where
        T: algorithm::Cmp<U, V, W>,
        U: Lt + Gt,
    {
        __eager_compare_result::new_2(__default_three_way_comparator_2::<_LHS, _LHS>::call_2::<T, U, V, W>(
            __lhs, __rhs,
        ))
    }

    #[inline]
    pub unsafe fn call_2<T: Copy, U: Copy, V: Copy>(__lhs: T, __rhs: T) -> __eager_compare_result
    where
        T: Cmp<U, V>,
    {
        __eager_compare_result::new_2(__default_three_way_comparator_2::<_LHS, _LHS>::call_3::<T, U, V>(__lhs, __rhs))
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<_Comparator: Copy> __lazy_synth_three_way_comparator<_Comparator, string, string> {
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn call_string(__lhs: *const string, __rhs: *const string) -> __eager_compare_result {
        __eager_compare_result::new(__default_three_way_comparator_2::<string, string>::call_string(__lhs, __rhs))
    }
}

impl<const N: usize> __lazy_synth_three_way_comparator<functional::LessVoid, [i8; N], string> {
    #[inline]
    pub unsafe fn call_i8(__lhs: *const [i8; N], __rhs: *const string) -> __eager_compare_result {
        __eager_compare_result::new(__default_three_way_comparator_2::<[i8; N], string>::call_i8(__lhs, __rhs))
    }
}

pub trait CallWithLhs<T, U>: Sized {
    unsafe fn call(__lhs: T, __rhs: U) -> i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_tag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair<_T1, _T2> {
    pub first: _T1,
    pub second: _T2,
}

impl<_T1: Copy, _T2: Copy> pair<_T1, _T2> {
    #[inline]
    pub unsafe fn destroy<T: Copy, const N: u32>(this: *mut Self)
    where
        _T2: Destroy<T, (), (), 0, 0, N>,
    {
        <_T2 as Destroy<T, (), (), 0, 0, N>>::destroy(&raw mut (*this).second);
    }

    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        _T1: Destroy<(), (), (), 0, 0, 0>,
    {
        <_T1 as Destroy<(), (), (), 0, 0, 0>>::destroy(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn destroy_3(this: *mut Self)
    where
        _T2: Destroy<(), (), (), 0, 0, 0>,
        _T1: Destroy<(), (), (), 0, 0, 0>,
    {
        <_T2 as Destroy<(), (), (), 0, 0, 0>>::destroy(&raw mut (*this).second);
        <_T1 as Destroy<(), (), (), 0, 0, 0>>::destroy(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn new_copy_pair_2(other: *const Self) -> Self
    where
        _T1: NewWithZone<*const _T1, (), false, (), (), false>,
    {
        Self {
            first: <_T1 as NewWithZone<*const _T1, (), false, (), (), false>>::new(&raw const (*other).first),
            second: (*other).second,
        }
    }

    #[inline]
    pub unsafe fn new_copy_pair(other: *const Self) -> Self
    where
        _T2: NewWithZone<*const _T2, (), false, (), (), false>,
    {
        Self {
            first: (*other).first,
            second: <_T2 as NewWithZone<*const _T2, (), false, (), (), false>>::new(&raw const (*other).second),
        }
    }

    #[inline]
    pub unsafe fn new_move_pair_move<T: Copy, const N: bool, U: Copy, V: Copy, const M: bool>(other: *mut Self) -> Self
    where
        _T2: NewWithZone<*mut _T2, T, N, U, V, M>,
    {
        Self {
            first: (*other).first,
            second: <_T2 as NewWithZone<*mut _T2, T, N, U, V, M>>::new(&raw mut (*other).second),
        }
    }

    #[inline]
    pub unsafe fn construct_move<const N: usize>(this: *mut Self, other: *mut Self)
    where
        _T2: ConstructMove<*mut _T2, N, (), (), (), (), (), (), (), (), (), ()>,
    {
        (*this).first = (*other).first;
        <_T2 as ConstructMove<*mut _T2, N, (), (), (), (), (), (), (), (), (), ()>>::construct_move(
            &raw mut (*this).second,
            &raw mut (*other).second,
        );
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self
    where
        _T1: NewWithZone<*mut _T1, (), false, (), (), false>,
    {
        Self {
            first: <_T1 as NewWithZone<*mut _T1, (), false, (), (), false>>::new(&raw mut (*other).first),
            second: (*other).second,
        }
    }

    #[inline]
    pub unsafe fn new_move_pair_move_2(other: *mut Self) -> Self
    where
        _T1: NewWithZone<*mut _T1, (), false, (), (), false>,
        _T2: NewWithZone<*mut _T2, (), false, (), (), false>,
    {
        Self {
            first: <_T1 as NewWithZone<*mut _T1, (), false, (), (), false>>::new(&raw mut (*other).first),
            second: <_T2 as NewWithZone<*mut _T2, (), false, (), (), false>>::new(&raw mut (*other).second),
        }
    }

    #[inline]
    pub unsafe fn new() -> Self
    where
        _T1: v8_maybe::New,
        _T2: v8_maybe::New,
    {
        Self { first: <_T1 as v8_maybe::New>::new(), second: <_T2 as v8_maybe::New>::new() }
    }

    #[inline]
    pub unsafe fn with_t1(__t1: _T1, __t2: _T2) -> Self { Self { first: __t1, second: __t2 } }

    #[inline]
    pub unsafe fn with_t1_2(__t1: _T1, __t2: *const _T2) -> Self { Self { first: __t1, second: *__t2 } }

    #[inline]
    pub unsafe fn construct_with_u1<T: Copy, const N: usize>(this: *mut Self, __u1: _T1, __u2: T)
    where
        _T2: ConstructMove<T, N, (), (), (), (), (), (), (), (), (), ()>,
    {
        (*this).first = __u1;
        <_T2 as ConstructMove<T, N, (), (), (), (), (), (), (), (), (), ()>>::construct_move(
            &raw mut (*this).second,
            __u2,
        );
    }

    #[inline]
    pub unsafe fn with_u1(__u1: _T1, __u2: _T2) -> Self { Self { first: __u1, second: __u2 } }

    #[inline]
    pub unsafe fn with_u1_2(__u1: _T1, __u2: *mut _T2) -> Self { Self { first: __u1, second: *__u2 } }

    #[inline]
    pub unsafe fn with_u1_4<T: Copy, U: Copy, const N: bool, V: Copy, W: Copy>(__u1: _T1, __u2: T) -> Self
    where
        _T2: NewWithZone<T, U, N, V, W, N>,
    {
        Self { first: __u1, second: <_T2 as NewWithZone<T, U, N, V, W, N>>::new(__u2) }
    }

    #[inline]
    pub unsafe fn with_u1_ref_ref_3<T: Copy, U: Copy>(__u1: _T1, __u2: T) -> Self
    where
        _T2: NewWithP<T, U, (), ()>,
    {
        Self { first: __u1, second: <_T2 as NewWithP<T, U, (), ()>>::new(__u2) }
    }

    #[inline]
    pub unsafe fn with_u1_5<T: Copy>(__u1: T, __u2: *mut _T2) -> Self
    where
        _T1: NewWithZone<T, (), false, (), (), false>,
    {
        Self { first: <_T1 as NewWithZone<T, (), false, (), (), false>>::new(__u1), second: *__u2 }
    }

    #[inline]
    pub unsafe fn with_u1_move_3<T: Copy>(__u1: T, __u2: *mut _T2) -> Self
    where
        _T1: NewWithZone<T, (), false, (), (), false>,
        _T2: NewWithZone<*mut _T2, (), false, (), (), false>,
    {
        Self {
            first: <_T1 as NewWithZone<T, (), false, (), (), false>>::new(__u1),
            second: <_T2 as NewWithZone<*mut _T2, (), false, (), (), false>>::new(__u2),
        }
    }

    #[inline]
    pub unsafe fn with_u1_ref_2(__u1: *mut _T1, __u2: *mut _T2) -> Self
    where
        _T1: NewWithZone<*const _T1, (), false, (), (), false>,
    {
        Self { first: <_T1 as NewWithZone<*const _T1, (), false, (), (), false>>::new(__u1), second: *__u2 }
    }

    #[inline]
    pub unsafe fn with_u1_ref_move(__u1: *mut _T1, __u2: *mut _T2) -> Self
    where
        _T1: NewWithZone<*const _T1, (), false, (), (), false>,
        _T2: NewWithZone<*mut _T2, (), false, (), (), false>,
    {
        Self {
            first: <_T1 as NewWithZone<*const _T1, (), false, (), (), false>>::new(__u1),
            second: <_T2 as NewWithZone<*mut _T2, (), false, (), (), false>>::new(__u2),
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn construct_with_u1_2(this: *mut Self, __u1: *const _T1, __u2: *mut _T2)
    where
        _T1: NewWithZone<*const _T1, (), false, (), (), false>,
        _T2: ConstructMove<*mut _T2, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        (*this).first = <_T1 as NewWithZone<*const _T1, (), false, (), (), false>>::new(__u1);
        <_T2 as ConstructMove<*mut _T2, 0, (), (), (), (), (), (), (), (), (), ()>>::construct_move(
            &raw mut (*this).second,
            __u2,
        );
    }

    #[inline]
    pub unsafe fn with_u1_ref_ref_2(__u1: _T1, __u2: *mut _T2) -> Self
    where
        _T2: NewWithZone<*const _T2, (), false, (), (), false>,
    {
        Self { first: __u1, second: <_T2 as NewWithZone<*const _T2, (), false, (), (), false>>::new(__u2) }
    }

    #[inline]
    pub unsafe fn with_u1_8(__u1: *const _T1, __u2: _T2) -> Self { Self { first: *__u1, second: __u2 } }

    #[inline]
    pub unsafe fn construct_with_u1_ref<const N: usize>(this: *mut Self, __u1: _T1, __u2: *mut _T2)
    where
        _T2: ConstructMove<*const _T2, N, (), (), (), (), (), (), (), (), (), ()>,
    {
        (*this).first = __u1;
        <_T2 as ConstructMove<*const _T2, N, (), (), (), (), (), (), (), (), (), ()>>::construct_move(
            &raw mut (*this).second,
            __u2,
        );
    }

    #[inline]
    pub unsafe fn with_u1_ref_ref(__u1: *mut _T1, __u2: *mut _T2) -> Self
    where
        _T1: NewWithZone<*const _T1, (), false, (), (), false>,
        _T2: NewWithZone<*const _T2, (), false, (), (), false>,
    {
        Self {
            first: <_T1 as NewWithZone<*const _T1, (), false, (), (), false>>::new(__u1),
            second: <_T2 as NewWithZone<*const _T2, (), false, (), (), false>>::new(__u2),
        }
    }

    #[inline]
    pub unsafe fn construct_with_u1_move(this: *mut Self, __u1: *mut _T1, __u2: *mut _T2)
    where
        _T1: ConstructMove<*mut _T1, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        <_T1 as ConstructMove<*mut _T1, 0, (), (), (), (), (), (), (), (), (), ()>>::construct_move(
            &raw mut (*this).first,
            __u1,
        );
        (*this).second = *__u2;
    }

    #[inline]
    pub unsafe fn construct_with_u1_move_2<T: Copy>(this: *mut Self, __u1: *mut _T1, __u2: T)
    where
        _T1: ConstructMove<*mut _T1, 0, (), (), (), (), (), (), (), (), (), ()>,
        _T2: NewWithZone<T, (), false, (), (), false>,
    {
        <_T1 as ConstructMove<*mut _T1, 0, (), (), (), (), (), (), (), (), (), ()>>::construct_move(
            &raw mut (*this).first,
            __u1,
        );
        (*this).second = <_T2 as NewWithZone<T, (), false, (), (), false>>::new(__u2);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn with_u1_move_2<T: Copy, U: Copy>(__u1: T, __u2: _T2) -> Self
    where
        _T1: api::New<T, U>,
    {
        Self { first: <_T1 as api::New<T, U>>::new(__u1), second: __u2 }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn with_u1_ref<T: Copy, U: Copy>(__u1: _T1, __u2: T) -> Self
    where
        _T2: api::New<T, U>,
    {
        Self { first: __u1, second: <_T2 as api::New<T, U>>::new(__u2) }
    }

    #[inline]
    pub unsafe fn from_pair_copy_2(__p: Self) -> Self { Self { first: __p.first, second: __p.second } }

    #[inline]
    pub unsafe fn from_pair_copy_3(__p: *const Self) -> Self { Self { first: (*__p).first, second: (*__p).second } }

    #[inline]
    pub unsafe fn from_pair_3(__p: Self) -> Self { Self { first: __p.first, second: __p.second } }

    #[inline]
    pub unsafe fn from_pair_6(__p: *mut Self) -> Self
    where
        _T2: NewWithZone<*mut _T2, (), false, (), (), false>,
    {
        Self {
            first: (*__p).first,
            second: <_T2 as NewWithZone<*mut _T2, (), false, (), (), false>>::new(&raw mut (*__p).second),
        }
    }

    #[inline]
    pub unsafe fn from_pair_5(__p: *mut Self) -> Self { Self { first: (*__p).first, second: (*__p).second } }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn from_pair_2<_U1: Copy, _U2: Copy, T: Copy>(__p: pair<_U1, _U2>) -> Self
    where
        _T1: api::New<_U1, T>,
        _T2: api::New<_U2, String>,
    {
        Self {
            first: <_T1 as api::New<_U1, T>>::new(__p.first),
            second: <_T2 as api::New<_U2, String>>::new(__p.second),
        }
    }

    #[inline]
    pub unsafe fn with_pc<T: Copy, _Args10: Copy>(
        __pc: piecewise_construct_t,
        mut __first_args: T,
        __second_args: tuple_0,
    ) -> Self
    where
        Self: NewPiecewiseConstructT<T, _Args10>,
    {
        <Self as NewPiecewiseConstructT<T, _Args10>>::new(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_pc_piecewise_construct_t<T: Copy, U: Copy, _Args10: Copy, _Args20: Copy>(
        __pc: piecewise_construct_t,
        mut __first_args: T,
        mut __second_args: U,
    ) -> Self
    where
        Self: NewPiecewiseConstructTI32<T, U, _Args10, _Args20>,
    {
        <Self as NewPiecewiseConstructTI32<T, U, _Args10, _Args20>>::new(
            __pc,
            &raw mut __first_args,
            &raw mut __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence_0),
        )
    }

    #[inline]
    pub unsafe fn construct_with_pc<T: Copy, _Args10: Copy>(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: T,
        __second_args: tuple_0,
    ) where
        Self: ConstructWithPiecewiseConstructT<T, _Args10>,
    {
        <Self as ConstructWithPiecewiseConstructT<T, _Args10>>::construct(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        );
    }

    #[inline]
    pub unsafe fn with_pc_tuple_4<T: Copy>(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1<*const _T1>,
        __second_args: tuple_0,
    ) -> Self
    where
        _T2: unique_array::New<T>,
    {
        Self::with_piecewise_construct_t_tuple_5::<T>(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn construct_with_pc_tuple<const N: usize>(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1<*const _T1>,
        __second_args: tuple_0,
    ) where
        _T2: Construct_2<N>,
    {
        Self::construct_with_piecewise_construct_t_tuple::<N>(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        );
    }

    #[inline]
    pub unsafe fn with_pc_piecewise_construct_t_move_2<T: Copy, _Args10: Copy>(
        __pc: piecewise_construct_t,
        mut __first_args: T,
        mut __second_args: tuple_1_2<*mut _T2>,
    ) -> Self
    where
        _T1: NewWithZone<_Args10, (), false, (), (), false>,
        *mut T: Get<_Args10>,
    {
        Self::with_piecewise_construct_t_0_move_2::<T, _Args10>(
            __pc,
            &raw mut __first_args,
            &raw mut __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence_0),
        )
    }

    #[inline]
    pub unsafe fn with_pc_tuple_3<T: Copy, _Args10: Copy>(
        __pc: piecewise_construct_t,
        mut __first_args: T,
        __second_args: tuple_0,
    ) -> Self
    where
        _T1: NewWithZone<_Args10, (), false, (), (), false>,
        *mut T: Get<_Args10>,
        _T2: v8_maybe::New,
    {
        Self::with_piecewise_construct_t_tuple_4::<T, _Args10>(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn with_pc_2<T: Copy, U: Copy>(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1_2<*mut _T1>,
        mut __second_args: tuple_2<*mut T, *mut U>,
    ) -> Self
    where
        Self: NewPiecewiseConstructTString<_T1, T, U, *mut _T1, *mut T, *mut U>,
    {
        <Self as NewPiecewiseConstructTString<_T1, T, U, *mut _T1, *mut T, *mut U>>::new(
            __pc,
            &raw mut __first_args,
            &raw mut __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence_2),
        )
    }

    #[inline]
    pub unsafe fn with_pc_piecewise_construct_t_move<T: Copy>(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1<*const _T1>,
        mut __second_args: tuple_1_2<*mut T>,
    ) -> Self
    where
        _T2: NewWithN<T>,
    {
        Self::with_piecewise_construct_t_0_move::<T>(
            __pc,
            &raw mut __first_args,
            &raw mut __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence_0),
        )
    }

    #[inline]
    pub unsafe fn with_pc_move_2(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1_2<*mut _T1>,
        __second_args: tuple_0,
    ) -> Self {
        Self::with_piecewise_construct_t_move_2(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, __p: *mut Self) -> *mut Self {
        (*this).first = (*__p).first;
        (*this).second = (*__p).second;
        this
    }

    #[inline]
    pub unsafe fn assign_move_pair_move_2(this: *mut Self, __p: *mut Self) -> *mut Self
    where
        _T2: v8_maybe::AssignMove<*mut _T2, (), (), ()>,
    {
        (*this).first = (*__p).first;
        <_T2 as v8_maybe::AssignMove<*mut _T2, (), (), ()>>::assign_move(
            &raw mut (*this).second,
            &raw mut (*__p).second,
        );
        this
    }

    #[inline]
    pub unsafe fn swap(this: *mut Self, __p: *mut Self) {
        swap_mut::<_T1>(&raw mut (*this).first, &raw mut (*__p).first);
        swap_mut::<_T2>(&raw mut (*this).second, &raw mut (*__p).second);
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1<*const _T1>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self
    where
        _T2: v8_maybe::New,
    {
        Self { first: *get_mut_tuple_ref_2::<_T1>(__first_args), second: <_T2 as v8_maybe::New>::new() }
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_tuple_2(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1_2<*mut _T1>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self
    where
        _T2: v8_maybe::New,
    {
        Self { first: *get_mut_tuple_ref_3::<_T1>(__first_args), second: <_T2 as v8_maybe::New>::new() }
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_0(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1<*const _T1>,
        __second_args: *mut tuple_1_2<*mut _T2>,
        p4: __integer_sequence_0,
        p5: __integer_sequence_0,
    ) -> Self {
        Self { first: *get_mut_tuple_ref_2::<_T1>(__first_args), second: *get_mut_tuple_ref_3::<_T2>(__second_args) }
    }

    #[inline]
    pub unsafe fn construct_with_piecewise_construct_t(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1<*const _T1>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) where
        _T2: lazy_instance::Construct,
    {
        (*this).first = *get_mut_tuple_ref_2::<_T1>(__first_args);
        <_T2 as lazy_instance::Construct>::construct(&raw mut (*this).second);
    }

    #[inline]
    pub unsafe fn construct_with_piecewise_construct_t_move(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1_2<*mut _T1>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) where
        _T2: lazy_instance::Construct,
    {
        (*this).first = *get_mut_tuple_ref_3::<_T1>(__first_args);
        <_T2 as lazy_instance::Construct>::construct(&raw mut (*this).second);
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_tuple_5<T: Copy>(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1<*const _T1>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self
    where
        _T2: unique_array::New<T>,
    {
        Self { first: *get_mut_tuple_ref_2::<_T1>(__first_args), second: <_T2 as unique_array::New<T>>::new() }
    }

    #[inline]
    pub unsafe fn construct_with_piecewise_construct_t_tuple<const N: usize>(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1<*const _T1>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) where
        _T2: Construct_2<N>,
    {
        (*this).first = *get_mut_tuple_ref_2::<_T1>(__first_args);
        (*this).second = rt::zeroed::<_T2>();
        <_T2 as Construct_2<N>>::construct(&raw mut (*this).second);
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_0_move_2<T: Copy, _Args10: Copy>(
        p1: piecewise_construct_t,
        __first_args: *mut T,
        __second_args: *mut tuple_1_2<*mut _T2>,
        p4: __integer_sequence_0,
        p5: __integer_sequence_0,
    ) -> Self
    where
        _T1: NewWithZone<_Args10, (), false, (), (), false>,
        *mut T: Get<_Args10>,
    {
        Self {
            first: <_T1 as NewWithZone<_Args10, (), false, (), (), false>>::new(<*mut T as Get<_Args10>>::get(
                __first_args,
            )),
            second: *get_mut_tuple_ref_3::<_T2>(__second_args),
        }
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_tuple_4<T: Copy, _Args10: Copy>(
        p1: piecewise_construct_t,
        __first_args: *mut T,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self
    where
        _T1: NewWithZone<_Args10, (), false, (), (), false>,
        *mut T: Get<_Args10>,
        _T2: v8_maybe::New,
    {
        Self {
            first: <_T1 as NewWithZone<_Args10, (), false, (), (), false>>::new(<*mut T as Get<_Args10>>::get(
                __first_args,
            )),
            second: <_T2 as v8_maybe::New>::new(),
        }
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_0_move<T: Copy>(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1<*const _T1>,
        __second_args: *mut tuple_1_2<*mut T>,
        p4: __integer_sequence_0,
        p5: __integer_sequence_0,
    ) -> Self
    where
        _T2: NewWithN<T>,
    {
        Self {
            first: *get_mut_tuple_ref_2::<_T1>(__first_args),
            second: <_T2 as NewWithN<T>>::new(*get_mut_tuple_ref_3::<T>(__second_args)),
        }
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_move_2(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1_2<*mut _T1>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: *get_mut_tuple_ref_3::<_T1>(__first_args), second: rt::zeroed::<_T2>() }
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_0_2(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1<*const _T1>,
        __second_args: *mut tuple_1<*const _T2>,
        p4: __integer_sequence_0,
        p5: __integer_sequence_0,
    ) -> Self {
        Self { first: *get_mut_tuple_ref_2::<_T1>(__first_args), second: *get_mut_tuple_ref_2::<_T2>(__second_args) }
    }
}

#[cfg(feature = "unittests")]
pub type PairFastTypeIdType = pair<
    *mut map_slot_type<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairI32MapSlotType =
    pair<*mut map_slot_type<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>>, bool>;

#[cfg(feature = "v8")]
pub type PairI32MapSlotType_2 = pair<*mut map_slot_type<i32, GapMoveTargets<Register>>, bool>;

#[cfg(feature = "v8")]
pub type PairI32MapSlotType_3 = pair<*mut map_slot_type<i32, GapMoveTargets<XMMRegister>>, bool>;

#[cfg(feature = "v8")]
pub type PairOpIndexPair = pair<*mut map_slot_type<pair<OpIndex, i32>, SnapshotTableKeyStoreObservability>, bool>;

#[cfg(not(feature = "libv8.so"))]
pub type PairStringMapSlotType = pair<*mut map_slot_type<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>>, bool>;

#[cfg(feature = "v8")]
pub type PairU32MapSlotType = pair<*mut map_slot_type<u32, SnapshotTableSnapshot<*mut ValueNode>>, bool>;

#[cfg(feature = "v8")]
pub type PairUsizeMapSlotType = pair<*mut map_slot_type<usize, Handle<HeapNumber>>, bool>;

#[cfg(feature = "v8")]
pub type PairHeapObject = pair<*mut map_slot_type<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>, bool>;

#[cfg(feature = "v8")]
pub type PairOpIndexMapSlotType = pair<*mut map_slot_type<OpIndex, ZoneVector<OpIndex>>, bool>;

#[cfg(feature = "v8")]
pub type PairOpIndexMapSlotType_2 = pair<*mut map_slot_type<OpIndex, SnapshotTableKey<bool, NoKeyData>>, bool>;

#[cfg(feature = "v8")]
pub type PairOpIndexMapSlotType_3 = pair<*mut map_slot_type<OpIndex, SnapshotTableKey<MapMaskAndOr, NoKeyData>>, bool>;

#[cfg(feature = "v8")]
pub type PairOpIndexMapSlotType_4 = pair<*mut map_slot_type<OpIndex, SnapshotTableKey<ValueType, NoKeyData>>, bool>;

#[cfg(feature = "v8")]
pub type PairBasicBlockMapSlotType =
    pair<*mut map_slot_type<*mut BasicBlock, MaybeSnapshot<*mut ValueNode, ObjectField>>, bool>;

#[cfg(feature = "v8")]
pub type PairDeoptFrame = pair<*mut map_slot_type<*mut DeoptFrame, pair<bytecode_register::Register, i32>>, bool>;

#[cfg(feature = "v8")]
pub type PairNodeBase =
    pair<*mut map_slot_type<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>, bool>;

#[cfg(feature = "v8")]
pub type PairPhi = pair<*mut map_slot_type<*mut Phi, SnapshotTableKey<*mut ValueNode, NoKeyData>>, bool>;

#[cfg(feature = "v8")]
pub type PairRawHashSetIteratorBool =
    pair<RawHashSetIteratorHash<FlatHashMapPolicyTypedSlots, HashMutablePage, MapSlotTypeTypedSlots>, bool>;

#[cfg(feature = "v8")]
pub type PairRawHashSetIteratorBool_2 =
    pair<raw_hash_set_iterator<FlatHashSetPolicy<*const HeapObjectHeader>, *const HeapObjectHeader>, bool>;

#[cfg(feature = "redline")]
pub type PairRawHashSetIteratorBool_3 =
    pair<raw_hash_set_iterator<FlatHashSetPolicy<*const Binding>, *const Binding>, bool>;

#[cfg(feature = "redline")]
pub type PairRawHashSetIteratorBool_4 =
    pair<raw_hash_set_iterator<FlatHashSetPolicy<*const ast::Node>, *const ast::Node>, bool>;

#[cfg(feature = "v8")]
pub type PairRawHashSetIteratorBool_5 =
    pair<raw_hash_set_iterator<FlatHashSetPolicy<*const AstRawString>, *const AstRawString>, bool>;

#[cfg(feature = "v8")]
pub type PairRawHashSetIteratorBool_6 =
    pair<raw_hash_set_iterator<FlatHashSetPolicy<*const PackNode>, *const PackNode>, bool>;

#[cfg(feature = "v8")]
pub type PairRawHashSetIteratorBool_7 =
    pair<raw_hash_set_iterator<FlatHashSetPolicy<*mut HeapObjectHeader>, *mut HeapObjectHeader>, bool>;

pub type PairRawHashSetIteratorBool_8 = pair<raw_hash_set_iterator<FlatHashSetPolicy<i32>, i32>, bool>;

#[cfg(feature = "redline")]
pub type PairRawHashSetIteratorBool_9 =
    pair<raw_hash_set_iterator<FlatHashSetPolicy<*mut Binding>, *mut Binding>, bool>;

pub type PairRawHashSetIteratorBool_10 = pair<raw_hash_set_iterator<FlatHashSetPolicy<string>, string>, bool>;

pub type PairRawHashSetIteratorBool_11 = pair<raw_hash_set_iterator<FlatHashSetPolicy<string_view>, string_view>, bool>;

pub type PairRawHashSetIteratorRawHashSetIterator =
    pair<raw_hash_set_iterator<FlatHashSetPolicy<u8>, u8>, raw_hash_set_iterator<FlatHashSetPolicy<u8>, u8>>;

pub type PairRawHashSetIteratorBool_12 = pair<raw_hash_set_iterator<FlatHashSetPolicy<u8>, u8>, bool>;

pub type PairRawHashSetIteratorRawHashSetIterator_2 =
    pair<raw_hash_set_iterator<FlatHashSetPolicy<u32>, u32>, raw_hash_set_iterator<FlatHashSetPolicy<u32>, u32>>;

pub type PairRawHashSetIteratorBool_13 = pair<raw_hash_set_iterator<FlatHashSetPolicy<u32>, u32>, bool>;

pub type PairRawHashSetIteratorRawHashSetIterator_3 =
    pair<raw_hash_set_iterator<FlatHashSetPolicy<u16>, u16>, raw_hash_set_iterator<FlatHashSetPolicy<u16>, u16>>;

pub type PairRawHashSetIteratorBool_14 = pair<raw_hash_set_iterator<FlatHashSetPolicy<u16>, u16>, bool>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type PairRawHashSetIteratorBool_15 =
    pair<raw_hash_set_iterator<FlatHashSetPolicy<*mut Isolate>, *mut Isolate>, bool>;

#[cfg(feature = "v8")]
pub type PairRawHashSetIteratorBool_16 =
    pair<raw_hash_set_iterator<FlatHashSetPolicy<*mut NormalPage>, *mut NormalPage>, bool>;

#[cfg(feature = "v8")]
pub type PairRawHashSetIteratorBool_17 =
    pair<raw_hash_set_iterator<FlatHashSetPolicy<*mut VirtualObject>, *mut VirtualObject>, bool>;

#[cfg(feature = "torque_base")]
pub type PairRawHashSetIteratorBool_18 = pair<RawHashSetIteratorHash<NodeHashSetPolicy, hash<Item>, *mut Item>, bool>;

pub type PairF64Const = pair<f64, unique_ptr<Task, default_delete<Task>>>;

#[cfg(feature = "unittests")]
pub type PairI32VectorDictionaryEntryI32 =
    pair<*const DictionaryEntry<vector<i32, allocator<i32>>>, *const DictionaryEntry<vector<i32, allocator<i32>>>>;

#[cfg(feature = "unittests")]
pub type PairU8VectorDictionaryEntryU8 =
    pair<*const DictionaryEntry<vector<u8, allocator<u8>>>, *const DictionaryEntry<vector<u8, allocator<u8>>>>;

#[cfg(feature = "unittests")]
pub type PairU16DictionaryEntryU16 =
    pair<*const DictionaryEntry<vector<u16, allocator<u16>>>, *const DictionaryEntry<vector<u16, allocator<u16>>>>;

#[cfg(feature = "v8")]
pub type PairI32ConstI32UnorderedMap =
    pair<i32, unique_ptr<UnorderedMapInspectedContext, default_delete<UnorderedMapInspectedContext>>>;

impl<_T1: Copy, T: Copy> pair<_T1, unique_ptr<T, default_delete<T>>> {
    #[inline]
    pub unsafe fn destroy_4(this: *mut Self)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        unique_ptr::<T, default_delete<T>>::destroy_2::<()>(&raw mut (*this).second);
    }

    #[inline]
    pub unsafe fn destroy_6(this: *mut Self)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
        _T1: Destroy<(), (), (), 0, 0, 0>,
    {
        unique_ptr::<T, default_delete<T>>::destroy_2::<()>(&raw mut (*this).second);
        <_T1 as Destroy<(), (), (), 0, 0, 0>>::destroy(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn with_pc_tuple<U: Copy, _Args10: Copy>(
        __pc: piecewise_construct_t,
        mut __first_args: U,
        __second_args: tuple_0,
    ) -> Self
    where
        _T1: NewWithZone<_Args10, (), false, (), (), false>,
        *mut U: Get<_Args10>,
    {
        Self::with_piecewise_construct_t_tuple::<U, _Args10>(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_tuple<U: Copy, _Args10: Copy>(
        p1: piecewise_construct_t,
        __first_args: *mut U,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self
    where
        _T1: NewWithZone<_Args10, (), false, (), (), false>,
        *mut U: Get<_Args10>,
    {
        Self {
            first: <_T1 as NewWithZone<_Args10, (), false, (), (), false>>::new(<*mut U as Get<_Args10>>::get(
                __first_args,
            )),
            second: unique_ptr::<T, default_delete<T>>::new(),
        }
    }
}

#[cfg(feature = "torque_base")]
pub type PairI32ConstInstanceTypeTree = pair<i32, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>;

#[cfg(feature = "v8")]
pub type PairI32ConstV8ConsoleMessageStorage =
    pair<i32, unique_ptr<V8ConsoleMessageStorage, default_delete<V8ConsoleMessageStorage>>>;

#[cfg(feature = "unittests")]
pub type PairI32ConstASTNode = pair<i32, vector<*mut ASTNode, allocator<*mut ASTNode>>>;

pub type PairI32ConstI32Vector = pair<i32, vector<i32, allocator<i32>>>;

impl<_T1: Copy, T: Copy> pair<_T1, vector<T, allocator<T>>> {
    #[inline]
    pub unsafe fn destroy_6(this: *mut Self)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        vector::<T, allocator<T>>::destroy_2(&raw mut (*this).second);
    }
}

#[cfg(feature = "v8")]
pub type PairI32ConstSampler = pair<i32, vector<*mut Sampler, allocator<*mut Sampler>>>;

#[cfg(feature = "v8")]
pub type PairIsizeConst = pair<isize, unique_ptr<ProtocolPromiseHandler, default_delete<ProtocolPromiseHandler>>>;

pub type PairF64Array = pair<*const array<f64, 8>, *const array<f64, 8>>;

pub type PairF32Array = pair<*const array<f32, 16>, *const array<f32, 16>>;

pub type PairF32Array_2 = pair<*const array<f32, 8>, *const array<f32, 8>>;

pub type PairI32ArrayPtr = pair<*const array<i32, 4>, *const array<i32, 4>>;

pub type PairI16Array = pair<*const array<i16, 16>, *const array<i16, 16>>;

pub type PairI8Array = pair<*const array<i8, 32>, *const array<i8, 32>>;

pub type PairU8Array = pair<*const array<u8, 16>, *const array<u8, 16>>;

pub type PairU8Array_2 = pair<*const array<u8, 32>, *const array<u8, 32>>;

pub type PairUsizeArray = pair<*const array<usize, 12>, *const array<usize, 12>>;

pub type PairUsizeArray_2 = pair<*const array<usize, 4>, *const array<usize, 4>>;

pub type PairUsizeArray_3 = pair<*const array<usize, 8>, *const array<usize, 8>>;

pub type PairU16PtrArray = pair<*const array<u16, 16>, *const array<u16, 16>>;

#[cfg(feature = "unittests")]
pub type PairCopyableAnyListPtr =
    pair<*const list<CopyableAny, allocator<CopyableAny>>, *const list<CopyableAny, allocator<CopyableAny>>>;

pub type PairElementOfImplCorpusTypeList = pair<
    *const list<ElementOfImplCorpusType, allocator<usize>>,
    *const list<ElementOfImplCorpusType, allocator<usize>>,
>;

pub type PairI32ListPtr = pair<*const list<i32, allocator<i32>>, *const list<i32, allocator<i32>>>;

#[cfg(feature = "unittests")]
pub type PairI8Tuple = pair<*const list<TupleI8, allocator<TupleI8>>, *const list<TupleI8, allocator<TupleI8>>>;

#[cfg(feature = "unittests")]
pub type PairElementOfImplCorpusTypeTupleList = pair<
    *const list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>,
    *const list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>,
>;

#[cfg(feature = "unittests")]
pub type PairU8TupleTuple =
    pair<*const list<TupleU8ListU8, allocator<TupleU8ListU8>>, *const list<TupleU8ListU8, allocator<TupleU8ListU8>>>;

#[cfg(feature = "unittests")]
pub type PairStringTuplePtr = pair<
    *const list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>,
    *const list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type PairI8VariantTuple = pair<
    *const list<TupleI8Variant, allocator<TupleI8Variant>>,
    *const list<TupleI8Variant, allocator<TupleI8Variant>>,
>;

#[cfg(feature = "unittests")]
pub type PairElementOfImplCorpusTypeTupleVariant = pair<
    *const list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
    *const list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
>;

#[cfg(feature = "unittests")]
pub type PairTupleListTuple = pair<
    *const list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>,
    *const list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>,
>;

#[cfg(feature = "unittests")]
pub type PairTupleVariant = pair<
    *const list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
    *const list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
>;

#[cfg(feature = "unittests")]
pub type PairU8TuplePtr = pair<
    *const list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>,
    *const list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>,
>;

#[cfg(feature = "unittests")]
pub type PairVariantList = pair<
    *const list<VariantVariant, allocator<VariantVariant>>,
    *const list<VariantVariant, allocator<VariantVariant>>,
>;

pub type PairStrPair = pair<*const pair<*const i8, *const i8>, *const pair<*const i8, *const i8>>;

pub type PairStrPair_2 = pair<*const pair<*const i8, i32>, *const pair<*const i8, i32>>;

#[cfg(feature = "unittests")]
pub type PairUseCounterFeaturePair = pair<*const pair<UseCounterFeature, i32>, *const pair<UseCounterFeature, i32>>;

pub type PairF64Pair = pair<*const pair<f64, usize>, *const pair<f64, usize>>;

pub type PairI32Pair = pair<*const pair<i32, i32>, *const pair<i32, i32>>;

pub type PairU8SpanPair =
    pair<*const pair<span<u8, *const u8>, rt::MemberFn>, *const pair<span<u8, *const u8>, rt::MemberFn>>;

#[cfg(feature = "redline")]
pub type PairStringPairPtr = pair<*const pair<string, JsonValue>, *const pair<string, JsonValue>>;

pub type PairStringPairPtr_2 = pair<*const pair<string, string>, *const pair<string, string>>;

pub type PairStringPairPtr_3 = pair<*const pair<string, usize>, *const pair<string, usize>>;

#[cfg(feature = "shell")]
pub type PairStringPairConstModule = pair<pair<string, ModuleType>, Global<Module>>;

#[cfg(feature = "shell")]
impl<T: Copy> pair<pair<string, ModuleType>, Global<T>> {
    #[inline]
    pub unsafe fn destroy_4(this: *mut Self) {
        Global::<T>::destroy(&raw mut (*this).second);
        pair::<string, ModuleType>::destroy_2(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn construct_with_u1_string_pair(
        this: *mut Self,
        __u1: *mut pair<string, ModuleType>,
        __u2: *mut Global<T>,
    ) {
        (*this).first = pair::<string, ModuleType>::new_move(__u1);
        Global::<T>::construct_move(&raw mut (*this).second, __u2);
    }

    #[inline]
    pub unsafe fn construct_from_pair(this: *mut Self, __p: *mut Self) {
        (*this).first = pair::<string, ModuleType>::new_move(&raw mut (*__p).first);
        Global::<T>::construct_move(&raw mut (*this).second, &raw mut (*__p).second);
    }
}

#[cfg(feature = "shell")]
pub type PairStringPairConstObject = pair<pair<string, ModuleType>, Global<v8_object::Object>>;

#[cfg(feature = "shell")]
pub type PairStringPairConstCachedData =
    pair<pair<string, ScriptType>, unique_ptr<CachedData, default_delete<CachedData>>>;

#[cfg(feature = "unittests")]
pub type PairStringPairPtr_4 = pair<*const pair<string, ByteSize>, *const pair<string, ByteSize>>;

pub type PairStringViewPair = pair<*const pair<string_view, i32>, *const pair<string_view, i32>>;

pub type PairStringViewPair_2 = pair<*const pair<string_view, string_view>, *const pair<string_view, string_view>>;

#[cfg(feature = "unittests")]
pub type PairStringHasSubstrMatcher = pair<
    *const pair<PolymorphicMatcher<HasSubstrMatcher>, LineAndColumn>,
    *const pair<PolymorphicMatcher<HasSubstrMatcher>, LineAndColumn>,
>;

pub type PairU32Pair = pair<*const pair<u32, f64>, *const pair<u32, f64>>;

pub type PairU32Pair_2 = pair<*const pair<u32, i32>, *const pair<u32, i32>>;

pub type PairU32Pair_3 = pair<*const pair<u32, u32>, *const pair<u32, u32>>;

pub type PairUsizePair = pair<*const pair<usize, *const i8>, *const pair<usize, *const i8>>;

#[cfg(feature = "v8")]
pub type PairStringHandle =
    pair<*const pair<Handle<String>, Handle<Object>>, *const pair<Handle<String>, Handle<Object>>>;

#[cfg(feature = "torque_base")]
pub type PairGenericCallable =
    pair<*const pair<*mut GenericCallable, string>, *const pair<*mut GenericCallable, string>>;

#[cfg(feature = "testing")]
pub type PairWasmValuePair = pair<*const pair<WasmValue, WasmValue>, *const pair<WasmValue, WasmValue>>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type PairFnPair = pair<
    *const pair<Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void>,
    *const pair<Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void>,
>;

#[cfg(feature = "v8")]
pub type PairValue = pair<*const shared_ptr<Global<Value>>, *const shared_ptr<Global<Value>>>;

#[cfg(feature = "shell")]
pub type PairWorkerConst = pair<shared_ptr<Worker>, pair<Global<Context>, Global<Function>>>;

#[cfg(feature = "unittests")]
impl pair<string, value::Value> {
    #[inline]
    pub unsafe fn destroy_4(this: *mut Self) {
        dispose_33(&raw mut (*this).second);
        string::destroy(&raw mut (*this).first);
    }
}

#[cfg(feature = "unittests")]
pub type PairStringBasicStringMoveOnlyAny = pair<string, unique_ptr<MoveOnlyAny, default_delete<MoveOnlyAny>>>;

#[cfg(feature = "v8")]
pub type PairStringBasicStringCalendar = pair<string, unique_ptr<Calendar, default_delete<Calendar>>>;

#[cfg(feature = "v8")]
pub type PairStringBasicStringDateTimePatternGenerator =
    pair<string, unique_ptr<DateTimePatternGenerator, default_delete<DateTimePatternGenerator>>>;

#[cfg(feature = "v8")]
pub type PairStringBasicStringSimpleDateFormat =
    pair<string, unique_ptr<SimpleDateFormat, default_delete<SimpleDateFormat>>>;

pub type PairStringBasicStringSyncPointState = pair<string, unique_ptr<SyncPointState, default_delete<SyncPointState>>>;

#[cfg(feature = "unittests")]
pub type PairStringBasicStringCrashKeyStoreEntry =
    pair<string, unique_ptr<CrashKeyStoreEntry, default_delete<CrashKeyStoreEntry>>>;

#[cfg(feature = "unittests")]
pub type PairStringBasicStringGcHistogram = pair<string, unique_ptr<GcHistogram, default_delete<GcHistogram>>>;

#[cfg(feature = "torque_base")]
pub type PairStringBasicStringExternMacro = pair<string, vector<*const ExternMacro, allocator<*const ExternMacro>>>;

impl<T: Copy> pair<string, vector<T, allocator<T>>> {
    #[inline]
    pub unsafe fn destroy_4(this: *mut Self) {
        vector::<T, allocator<T>>::destroy_3(&raw mut (*this).second);
        string::destroy(&raw mut (*this).first);
    }
}

#[cfg(feature = "redline")]
pub type PairStringBasicStringHit = pair<string, vector<Hit, allocator<Hit>>>;

#[cfg(feature = "v8")]
pub type PairStringBasicStringFlag = pair<string, vector<*mut flags_impl::Flag, allocator<*mut flags_impl::Flag>>>;

#[cfg(feature = "torque_base")]
pub type PairStringBasicStringDeclarable = pair<string, vector<*mut Declarable, allocator<*mut Declarable>>>;

pub type PairStrTuple = pair<*const tuple<*const i8, usize, usize>, *const tuple<*const i8, usize, usize>>;

#[cfg(feature = "unittests")]
pub type PairCopyableAnyTuple = pair<
    *const tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
    *const tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type PairCopyableAnyTuple_2 =
    pair<*const tuple<CopyableAny, CopyableAny, CopyableAny>, *const tuple<CopyableAny, CopyableAny, CopyableAny>>;

#[cfg(feature = "unittests")]
pub type PairElementOfImplCorpusTypeTuplePtr = pair<
    *const tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
    *const tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type PairElementOfImplCorpusTypeTuplePtr_2 = pair<
    *const tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>,
    *const tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>,
>;

pub type PairElementOfImplCorpusTypeTuplePtr_3 = pair<
    *const tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
    *const tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
>;

pub type PairElementOfImplCorpusTypeTuplePtr_4 =
    pair<*const tuple_13<ElementOfImplCorpusType, u8, bool>, *const tuple_13<ElementOfImplCorpusType, u8, bool>>;

pub type PairElementOfImplCorpusTypeTuplePtr_5 = pair<
    *const tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
    *const tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
>;

#[cfg(feature = "unittests")]
pub type PairASTNode =
    pair<*const tuple<ASTNode, CopyableAny, CopyableAny>, *const tuple<ASTNode, CopyableAny, CopyableAny>>;

pub type PairI32Tuple = pair<*const tuple<i32, i32, tuple_1_3>, *const tuple<i32, i32, tuple_1_3>>;

pub type PairI32ArrayTuple = pair<*const TupleArray<array<i32, 4>>, *const TupleArray<array<i32, 4>>>;

#[cfg(feature = "unittests")]
pub type PairCopyableAnyListTuple = pair<
    *const TupleList<list<CopyableAny, allocator<CopyableAny>>>,
    *const TupleList<list<CopyableAny, allocator<CopyableAny>>>,
>;

pub type PairI32ListTuple =
    pair<*const TupleListList<list<i32, allocator<i32>>>, *const TupleListList<list<i32, allocator<i32>>>>;

#[cfg(feature = "unittests")]
pub type PairStringTupleTuple = pair<
    *const TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
    *const TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
>;

#[cfg(feature = "unittests")]
pub type PairElementOfImplCorpusTypeTupleVariant_2 = pair<
    *const TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>,
    *const TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>,
>;

#[cfg(feature = "unittests")]
pub type PairVariantVariant = pair<
    *const TupleList<
        list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
    >,
    *const TupleList<
        list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
    >,
>;

#[cfg(feature = "unittests")]
pub type PairTupleListList = pair<
    *const TupleList<list<VariantVariant, allocator<VariantVariant>>>,
    *const TupleList<list<VariantVariant, allocator<VariantVariant>>>,
>;

#[cfg(feature = "v8")]
pub type PairSlotKindConst = pair<tuple<SlotKind, i32, *const rt::c_void>, i32>;

#[cfg(feature = "unittests")]
pub type PairI8VariantPtr = pair<
    *const variant_2<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>,
    *const variant_2<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>,
>;

#[cfg(feature = "unittests")]
pub type PairCopyableAnyVariant = pair<
    *const variant<TraitsString, CopyConstructorStringTuple>,
    *const variant<TraitsString, CopyConstructorStringTuple>,
>;

#[cfg(feature = "unittests")]
pub type PairElementOfImplCorpusTypeVariant = pair<
    *const variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
    *const variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
>;

#[cfg(feature = "unittests")]
pub type PairElementOfImplCorpusTypeVariant_2 = pair<
    *const variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
    *const variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
>;

#[cfg(feature = "unittests")]
pub type PairElementOfImplCorpusTypeVariant_3 = pair<
    *const variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
    *const variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
>;

#[cfg(feature = "unittests")]
pub type PairElementOfImplCorpusTypeTupleVariant_3 = pair<
    *const variant_3<8, CopyAssignmentElementOfImplCorpusType>,
    *const variant_3<8, CopyAssignmentElementOfImplCorpusType>,
>;

#[cfg(feature = "unittests")]
pub type PairElementOfImplCorpusTypeTupleVariant_4 = pair<
    *const variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
    *const variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
>;

#[cfg(feature = "unittests")]
pub type PairFlag =
    pair<*const variant_2<__traits_2<Flag, Flag>, UnionFlag>, *const variant_2<__traits_2<Flag, Flag>, UnionFlag>>;

#[cfg(feature = "testing")]
pub type PairWasmValueVariant = pair<
    *const variant_2<__traits_2<WasmValue, PrintSymbol>, UnionWasmValuePrintSymbol>,
    *const variant_2<__traits_2<WasmValue, PrintSymbol>, UnionWasmValuePrintSymbol>,
>;

#[cfg(feature = "torque_base")]
impl<_T2: Copy> pair<TypeVector, _T2> {
    #[inline]
    pub unsafe fn destroy_5(this: *mut Self) { TypeVector::destroy_3(&raw mut (*this).first); }
}

#[cfg(feature = "unittests")]
pub type PairRegexpDFAEdge = pair<
    *const vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>,
    *const vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>,
>;

pub type PairI32VectorPtr = pair<*const vector<i32, allocator<i32>>, *const vector<i32, allocator<i32>>>;

pub type PairStringVector = pair<*const vector<string, allocator<string>>, *const vector<string, allocator<string>>>;

pub type PairU8VectorPtr = pair<*const vector<u8, allocator<u8>>, *const vector<u8, allocator<u8>>>;

pub type PairU16PtrVector = pair<*const vector<u16, allocator<u16>>, *const vector<u16, allocator<u16>>>;

#[cfg(feature = "testing")]
pub type PairU16Const = pair<vector<u16, allocator<u16>>, Global<Module>>;

#[cfg(feature = "v8")]
pub type PairValueType =
    pair<*const vector<ValueType, allocator<ValueType>>, *const vector<ValueType, allocator<ValueType>>>;

#[cfg(feature = "mksnapshot")]
pub type PairU32ConstRootIndex = pair<u32, list<RootIndex, allocator<RootIndex>>>;

pub type PairU32ConstU32 = pair<u32, vector<u32, allocator<u32>>>;

pub type PairU32ConstUsize = pair<u32, vector<usize, allocator<usize>>>;

pub type PairUsizeConstI8 = pair<usize, UniquePtrArray_2<[i8; 0], *mut i8>>;

#[cfg(feature = "v8")]
pub type PairUsizeConstAllocationNode = pair<usize, unique_ptr<AllocationNode, default_delete<AllocationNode>>>;

#[cfg(feature = "v8")]
pub type PairUsizeConstWasmCode = pair<usize, unique_ptr<WasmCode, default_delete<WasmCode>>>;

pub type PairUsizeConstUsize = pair<usize, vector<usize, allocator<usize>>>;

#[cfg(feature = "unittests")]
pub type PairMachineRepresentationConstAllocatedOperand =
    pair<MachineRepresentation, vector<AllocatedOperand, allocator<AllocatedOperand>>>;

#[cfg(feature = "unittests")]
pub type PairMachineRepresentationConstConstantOperand =
    pair<MachineRepresentation, vector<ConstantOperand, allocator<ConstantOperand>>>;

#[cfg(feature = "v8")]
impl pair<BlockIndex, OptionalVariable> {
    #[inline]
    pub unsafe fn destroy_4(this: *mut Self) { OptionalVariable::destroy_2(&raw mut (*this).second); }
}

#[cfg(feature = "v8")]
pub type PairOpIndexConst = pair<OpIndex, SmallMapMap<select_equal_key_equal_key<MapOpIndex>, OpIndex>>;

#[cfg(feature = "v8")]
pub type PairStringV = pair<V<String>, pair<ElidedStringPart, ElidedStringPart>>;

#[cfg(feature = "v8")]
pub type PairBasicBlockConstNodeBase = pair<*const BasicBlock, vector<*const NodeBase, allocator<*const NodeBase>>>;

#[cfg(feature = "v8")]
pub type PairBasicBlockConstGeneratorSplitEdge =
    pair<*const BasicBlock, vector<GeneratorSplitEdge, allocator<GeneratorSplitEdge>>>;

#[cfg(feature = "v8")]
pub type PairBytecodeConst = pair<Bytecode, unique_ptr<BytecodeSequenceNode, default_delete<BytecodeSequenceNode>>>;

impl<_T1: Copy, T: Copy> pair<_T1, set<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>> {
    #[inline]
    pub unsafe fn destroy_4(this: *mut Self) {
        set::<T, less<T>, allocator<T>, __tree<T, less<T>, allocator<T>>>::destroy_6(&raw mut (*this).second);
    }
}

#[cfg(feature = "torque_base")]
impl<T: Copy> pair<SourceId, vector<T, allocator<T>>> {
    #[inline]
    pub unsafe fn destroy_4(this: *mut Self) { vector::<T, allocator<T>>::destroy_3(&raw mut (*this).second); }
}

#[cfg(feature = "torque_base")]
pub type PairSourceIdConst = pair<SourceId, vector<*mut Declarable, allocator<*mut Declarable>>>;

#[cfg(feature = "v8")]
pub type PairNativeModuleCacheKeyConst =
    pair<NativeModuleCacheKey, optional_2<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule>>;

#[cfg(feature = "v8")]
pub type PairWasmCodeConst = pair<*const WasmCode, unique_ptr<DebugSideTable, default_delete<DebugSideTable>>>;

#[cfg(feature = "v8")]
pub type PairString16ConstDisassemblyCollectorImpl =
    pair<String16, unique_ptr<DisassemblyCollectorImpl, default_delete<DisassemblyCollectorImpl>>>;

#[cfg(feature = "v8")]
pub type PairString16ConstLocation = pair<String16, unique_ptr<Location, default_delete<Location>>>;

#[cfg(feature = "v8")]
pub type PairString16ConstValue = pair<String16, unique_ptr<Protocol::Value, default_delete<Protocol::Value>>>;

#[cfg(feature = "v8")]
pub type PairString16ConstI32 = pair<String16, vector<i32, allocator<i32>>>;

#[cfg(feature = "v8")]
pub type PairMicrotaskQueue = pair<
    *mut BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>,
    *mut BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>,
>;

#[cfg(feature = "v8")]
pub type PairPageMemoryRegionConst =
    pair<*mut PageMemoryRegion, unique_ptr<PageMemoryRegion, default_delete<PageMemoryRegion>>>;

#[cfg(feature = "unittests")]
pub type PairI32VectorDictionaryEntryBool = pair<*mut DictionaryEntry<vector<i32, allocator<i32>>>, bool>;

#[cfg(feature = "unittests")]
pub type PairI32VectorDictionaryEntryI32_2 =
    pair<*mut DictionaryEntry<vector<i32, allocator<i32>>>, *mut DictionaryEntry<vector<i32, allocator<i32>>>>;

#[cfg(feature = "unittests")]
pub type PairU8VectorDictionaryEntryBool = pair<*mut DictionaryEntry<vector<u8, allocator<u8>>>, bool>;

#[cfg(feature = "unittests")]
pub type PairU8VectorDictionaryEntryU8_2 =
    pair<*mut DictionaryEntry<vector<u8, allocator<u8>>>, *mut DictionaryEntry<vector<u8, allocator<u8>>>>;

#[cfg(feature = "unittests")]
pub type PairU16DictionaryEntryBool = pair<*mut DictionaryEntry<vector<u16, allocator<u16>>>, bool>;

#[cfg(feature = "unittests")]
pub type PairU16DictionaryEntryU16_2 =
    pair<*mut DictionaryEntry<vector<u16, allocator<u16>>>, *mut DictionaryEntry<vector<u16, allocator<u16>>>>;

#[cfg(feature = "unittests")]
pub type PairI32 = pair<i32, KnaMap_2<i32, i32, 4, 5>>;

#[cfg(feature = "unittests")]
pub type PairBoolVector = pair<__bit_iterator<VectorBool, true>, __bit_iterator<VectorBool, true>>;

#[cfg(feature = "v8")]
pub type PairDefaultForegroundTaskRunnerNestabilityPair = pair<
    __deque_iterator<
        PairDefaultForegroundTaskRunnerNestability,
        *mut PairDefaultForegroundTaskRunnerNestability,
        *mut *mut PairDefaultForegroundTaskRunnerNestability,
    >,
    __deque_iterator<
        PairDefaultForegroundTaskRunnerNestability,
        *mut PairDefaultForegroundTaskRunnerNestability,
        *mut *mut PairDefaultForegroundTaskRunnerNestability,
    >,
>;

pub type PairStringDequeIterator = pair<
    __deque_iterator<string, *mut string, *mut *mut string>,
    __deque_iterator<string, *mut string, *mut *mut string>,
>;

#[cfg(feature = "v8")]
pub type PairTurbofanCompilationJobPtrBool = pair<
    __deque_iterator<
        *mut TurbofanCompilationJob,
        *mut *mut TurbofanCompilationJob,
        *mut *mut *mut TurbofanCompilationJob,
    >,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairTurbofanCompilationJobPtrTurbofanCompilationJob = pair<
    __deque_iterator<
        *mut TurbofanCompilationJob,
        *mut *mut TurbofanCompilationJob,
        *mut *mut *mut TurbofanCompilationJob,
    >,
    __deque_iterator<
        *mut TurbofanCompilationJob,
        *mut *mut TurbofanCompilationJob,
        *mut *mut *mut TurbofanCompilationJob,
    >,
>;

#[cfg(feature = "v8")]
pub type PairDeoptimizationExit = pair<
    __deque_iterator<*mut DeoptimizationExit, *mut *mut DeoptimizationExit, *mut *mut *mut DeoptimizationExit>,
    bool,
>;

pub type PairStrHashNodeHashConstIterator = pair<__hash_const_iterator<*mut __hash_node<*const i8, *const i8>>, bool>;

#[cfg(feature = "redline")]
pub type PairIdentifierHashConstIterator =
    pair<__hash_const_iterator<*mut __hash_node<*const ast::Identifier, *const ast::Identifier>>, bool>;

#[cfg(feature = "unittests")]
pub type PairHeapEntryHashConstIterator =
    pair<__hash_const_iterator<*mut __hash_node<*const HeapEntry, *const HeapEntry>>, bool>;

#[cfg(feature = "v8")]
pub type PairMemoryChunkHashConstIterator =
    pair<__hash_const_iterator<*mut __hash_node<*const MemoryChunk, *const MemoryChunk>>, bool>;

#[cfg(feature = "v8")]
pub type PairZoneHashConstIterator = pair<__hash_const_iterator<*mut __hash_node<*const Zone, *const Zone>>, bool>;

#[cfg(feature = "v8")]
pub type PairCompilationDependencyHashConstIteratorBool =
    pair<__hash_const_iterator<*mut __hash_node<*const CompilationDependency, *const CompilationDependency>>, bool>;

#[cfg(feature = "v8")]
pub type PairCompilationDependencyHashConstIteratorCompilationDependency = pair<
    __hash_const_iterator<*mut __hash_node<*const CompilationDependency, *const CompilationDependency>>,
    __hash_const_iterator<*mut __hash_node<*const CompilationDependency, *const CompilationDependency>>,
>;

#[cfg(feature = "v8")]
pub type PairOperationHashConstIterator =
    pair<__hash_const_iterator<*mut __hash_node<*const Operation, *const Operation>>, bool>;

#[cfg(feature = "v8")]
pub type PairBasicBlockHashNodeHashConstIterator =
    pair<__hash_const_iterator<*mut __hash_node<*const BasicBlock, *const BasicBlock>>, bool>;

#[cfg(feature = "v8")]
pub type PairDeoptFrameHashConstIterator =
    pair<__hash_const_iterator<*mut __hash_node<*const DeoptFrame, *const DeoptFrame>>, bool>;

#[cfg(feature = "v8")]
pub type PairVirtualObjectHashConstIterator =
    pair<__hash_const_iterator<*mut __hash_node<*const VirtualObject, *const VirtualObject>>, bool>;

#[cfg(feature = "torque_base")]
pub type PairClassTypeHashConstIterator =
    pair<__hash_const_iterator<*mut __hash_node<*const ClassType, *const ClassType>>, bool>;

#[cfg(feature = "torque_base")]
pub type PairMacroHashConstIterator = pair<__hash_const_iterator<*mut __hash_node<*const Macro, *const Macro>>, bool>;

pub type PairI32PtrHashConstIterator = pair<__hash_const_iterator<*mut __hash_node<*mut i32, *mut i32>>, bool>;

pub type PairI32HashNodeHashConstIterator = pair<__hash_const_iterator<*mut __hash_node<i32, i32>>, bool>;

pub type PairIsizeHashNodeHashConstIterator = pair<__hash_const_iterator<*mut __hash_node<isize, isize>>, bool>;

#[cfg(feature = "redline")]
pub type PairStatementHashConstIterator =
    pair<__hash_const_iterator<*mut __hash_node<*mut Statement, *mut Statement>>, bool>;

pub type PairStringHashNodeHashConstIterator = pair<__hash_const_iterator<*mut __hash_node<string, string>>, bool>;

pub type PairU32HashNodeHashConstIterator = pair<__hash_const_iterator<*mut __hash_node<u32, u32>>, bool>;

pub type PairUsizeHashNodeHashConstIteratorBool = pair<__hash_const_iterator<*mut __hash_node<usize, usize>>, bool>;

pub type PairUsizeHashNodeHashConstIteratorUsize =
    pair<__hash_const_iterator<*mut __hash_node<usize, usize>>, __hash_const_iterator<*mut __hash_node<usize, usize>>>;

#[cfg(feature = "shell")]
pub type PairDynamicImportDataHashConstIterator =
    pair<__hash_const_iterator<*mut __hash_node<*mut DynamicImportData, *mut DynamicImportData>>, bool>;

pub type PairTraceStateObserverHashConstIterator =
    pair<__hash_const_iterator<*mut __hash_node<*mut TraceStateObserver, *mut TraceStateObserver>>, bool>;

#[cfg(feature = "v8")]
pub type PairAllocationObserverHashConstIterator =
    pair<__hash_const_iterator<*mut __hash_node<*mut AllocationObserver, *mut AllocationObserver>>, bool>;

#[cfg(feature = "v8")]
pub type PairCodeEntryHashConstIterator =
    pair<__hash_const_iterator<*mut __hash_node<*mut CodeEntry, *mut CodeEntry>>, bool>;

pub type PairInlineCacheStateHashConstIterator =
    pair<__hash_const_iterator<*mut __hash_node<InlineCacheState, InlineCacheState>>, bool>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type PairIsolateHashConstIterator = pair<__hash_const_iterator<*mut __hash_node<*mut Isolate, *mut Isolate>>, bool>;

#[cfg(feature = "v8")]
pub type PairHeapObjectHashConstIterator =
    pair<__hash_const_iterator<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>, bool>;

#[cfg(feature = "v8")]
pub type PairObjectHashConstIterator = pair<__hash_const_iterator<*mut __hash_node<TaggedObject, TaggedObject>>, bool>;

#[cfg(feature = "v8")]
pub type PairNodeHashNodeHashConstIterator = pair<__hash_const_iterator<*mut __hash_node<*mut Node, *mut Node>>, bool>;

#[cfg(feature = "v8")]
pub type PairOpIndexHashNodeHashConstIterator = pair<__hash_const_iterator<*mut __hash_node<OpIndex, OpIndex>>, bool>;

#[cfg(feature = "v8")]
pub type PairInlinedAllocationHashConstIterator =
    pair<__hash_const_iterator<*mut __hash_node<*mut InlinedAllocation, *mut InlinedAllocation>>, bool>;

#[cfg(feature = "torque_base")]
pub type PairBlockHashConstIterator =
    pair<__hash_const_iterator<*mut __hash_node<*mut cfg::Block, *mut cfg::Block>>, bool>;

#[cfg(feature = "torque_base")]
pub type PairBuiltinPointerTypeHashConstIterator =
    pair<__hash_const_iterator<*mut __hash_node<BuiltinPointerType, BuiltinPointerType>>, bool>;

#[cfg(feature = "torque_base")]
pub type PairUnionTypeHashConstIterator = pair<__hash_const_iterator<*mut __hash_node<UnionType, UnionType>>, bool>;

#[cfg(feature = "unittests")]
pub type PairMockJobHandleHashConstIterator_2 =
    pair<__hash_const_iterator<*mut __hash_node<*mut MockPlatformMockJobHandle, *mut MockPlatformMockJobHandle>>, bool>;

#[cfg(feature = "unittests")]
pub type PairMockJobHandleHashConstIterator = pair<
    __hash_const_iterator<
        *mut __hash_node<
            *mut streaming_compilation_unittest::MockPlatformMockJobHandle,
            *mut streaming_compilation_unittest::MockPlatformMockJobHandle,
        >,
    >,
    bool,
>;

#[cfg(feature = "unittests")]
pub type PairCanonicalTypeIndexHashConstIterator =
    pair<__hash_const_iterator<*mut __hash_node<CanonicalTypeIndex, CanonicalTypeIndex>>, bool>;

#[cfg(feature = "v8")]
pub type PairNativeModuleHashConstIterator =
    pair<__hash_const_iterator<*mut __hash_node<*mut NativeModule, *mut NativeModule>>, bool>;

#[cfg(feature = "v8")]
pub type PairCanonicalGroupHashConstIterator =
    pair<__hash_const_iterator<*mut __hash_node<CanonicalGroup, CanonicalGroup>>, bool>;

#[cfg(feature = "v8")]
pub type PairCanonicalSingletonGroupHashConstIterator =
    pair<__hash_const_iterator<*mut __hash_node<CanonicalSingletonGroup, CanonicalSingletonGroup>>, bool>;

#[cfg(feature = "v8")]
pub type PairWasmCodeHashNodeHashConstIterator =
    pair<__hash_const_iterator<*mut __hash_node<*mut WasmCode, *mut WasmCode>>, bool>;

#[cfg(feature = "v8")]
pub type PairWeakPtrHashConstIterator = pair<__hash_const_iterator<*mut __hash_node<*mut WeakPtr, *mut WeakPtr>>, bool>;

#[cfg(feature = "v8")]
pub type PairString16HashNodeHashConstIterator =
    pair<__hash_const_iterator<*mut __hash_node<String16, String16>>, bool>;

pub type PairVoidHashNodeHashConstIterator =
    pair<__hash_const_iterator<*mut __hash_node<*mut rt::c_void, *mut rt::c_void>>, bool>;

pub type PairStrHashNodeHashIterator = pair<__hash_iterator<*mut __hash_node<*const i8, *const i8>>, bool>;

#[cfg(feature = "redline")]
pub type PairIdentifierHashIterator =
    pair<__hash_iterator<*mut __hash_node<*const ast::Identifier, *const ast::Identifier>>, bool>;

#[cfg(feature = "unittests")]
pub type PairHeapEntryHashIterator = pair<__hash_iterator<*mut __hash_node<*const HeapEntry, *const HeapEntry>>, bool>;

#[cfg(feature = "v8")]
pub type PairMemoryChunkHashIterator =
    pair<__hash_iterator<*mut __hash_node<*const MemoryChunk, *const MemoryChunk>>, bool>;

#[cfg(feature = "v8")]
pub type PairZoneHashIterator = pair<__hash_iterator<*mut __hash_node<*const Zone, *const Zone>>, bool>;

#[cfg(feature = "v8")]
pub type PairCompilationDependencyHashIterator =
    pair<__hash_iterator<*mut __hash_node<*const CompilationDependency, *const CompilationDependency>>, bool>;

#[cfg(feature = "v8")]
pub type PairOperationHashIterator = pair<__hash_iterator<*mut __hash_node<*const Operation, *const Operation>>, bool>;

#[cfg(feature = "v8")]
pub type PairBasicBlockHashNodeHashIterator =
    pair<__hash_iterator<*mut __hash_node<*const BasicBlock, *const BasicBlock>>, bool>;

#[cfg(feature = "v8")]
pub type PairDeoptFrameHashIterator =
    pair<__hash_iterator<*mut __hash_node<*const DeoptFrame, *const DeoptFrame>>, bool>;

#[cfg(feature = "v8")]
pub type PairVirtualObjectHashIterator =
    pair<__hash_iterator<*mut __hash_node<*const VirtualObject, *const VirtualObject>>, bool>;

#[cfg(feature = "torque_base")]
pub type PairClassTypeHashIterator = pair<__hash_iterator<*mut __hash_node<*const ClassType, *const ClassType>>, bool>;

#[cfg(feature = "torque_base")]
pub type PairMacroHashIterator = pair<__hash_iterator<*mut __hash_node<*const Macro, *const Macro>>, bool>;

pub type PairI32PtrHashIterator = pair<__hash_iterator<*mut __hash_node<*mut i32, *mut i32>>, bool>;

pub type PairI32HashNodeHashIterator = pair<__hash_iterator<*mut __hash_node<i32, i32>>, bool>;

pub type PairIsizeHashNodeHashIterator = pair<__hash_iterator<*mut __hash_node<isize, isize>>, bool>;

#[cfg(feature = "redline")]
pub type PairStatementHashIterator = pair<__hash_iterator<*mut __hash_node<*mut Statement, *mut Statement>>, bool>;

#[cfg(feature = "v8")]
pub type PairBasicBlockHashValueType =
    pair<__hash_iterator<*mut __hash_node<HashValueTypeNodeBase, PairBasicBlockConstNodeBase>>, bool>;

#[cfg(feature = "v8")]
pub type PairBasicBlockHashValueType_2 = pair<
    __hash_iterator<*mut __hash_node<HashValueTypeGeneratorSplitEdge, PairBasicBlockConstGeneratorSplitEdge>>,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairWasmCodeHashValueType =
    pair<__hash_iterator<*mut __hash_node<HashValueTypeDebugSideTable, PairWasmCodeConst>>, bool>;

#[cfg(feature = "v8")]
pub type PairPageMemoryRegionHashIterator =
    pair<__hash_iterator<*mut __hash_node<HashValueTypePageMemoryRegion, PairPageMemoryRegionConst>>, bool>;

#[cfg(feature = "v8")]
pub type PairI32HashValueType =
    pair<__hash_iterator<*mut __hash_node<HashValueTypeI32UnorderedMap, PairI32ConstI32UnorderedMap>>, bool>;

#[cfg(feature = "v8")]
pub type PairI32HashValueType_2 = pair<
    __hash_iterator<*mut __hash_node<HashValueTypeV8ConsoleMessageStorage, PairI32ConstV8ConsoleMessageStorage>>,
    bool,
>;

pub type PairI32HashValueType_3 =
    pair<__hash_iterator<*mut __hash_node<HashValueTypeI32VectorI32, PairI32ConstI32Vector>>, bool>;

#[cfg(feature = "v8")]
pub type PairI32HashValueType_4 =
    pair<__hash_iterator<*mut __hash_node<HashValueTypeSampler, PairI32ConstSampler>>, bool>;

#[cfg(feature = "unittests")]
pub type PairStringHashValueType = pair<
    __hash_iterator<*mut __hash_node<HashValueTypeCrashKeyStoreEntry, PairStringBasicStringCrashKeyStoreEntry>>,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairStringHashValueType_2 =
    pair<__hash_iterator<*mut __hash_node<HashValueTypeFlag, PairStringBasicStringFlag>>, bool>;

#[cfg(feature = "torque_base")]
pub type PairStringHashValueType_3 =
    pair<__hash_iterator<*mut __hash_node<HashValueTypeDeclarable, PairStringBasicStringDeclarable>>, bool>;

pub type PairU32HashValueType = pair<__hash_iterator<*mut __hash_node<HashValueTypeU32, PairU32ConstU32>>, bool>;

pub type PairU32HashValueType_2 =
    pair<__hash_iterator<*mut __hash_node<HashValueTypeUsizeU32, PairU32ConstUsize>>, bool>;

pub type PairUsizeHashValueType = pair<__hash_iterator<*mut __hash_node<HashValueTypeI8, PairUsizeConstI8>>, bool>;

pub type PairUsizeHashValueType_2 =
    pair<__hash_iterator<*mut __hash_node<HashValueTypeUsizeUsize, PairUsizeConstUsize>>, bool>;

#[cfg(feature = "v8")]
pub type PairBasePageHashIterator =
    pair<__hash_iterator<*mut __hash_node<HashValueTypeHeapObject, PairBasePageConst>>, bool>;

#[cfg(feature = "v8")]
pub type PairIsolateHashIteratorHashValueType =
    pair<__hash_iterator<*mut __hash_node<HashValueTypeIsolateInfo, PairIsolateConstIsolateInfo>>, bool>;

#[cfg(feature = "v8")]
pub type PairMutablePageHashValueType =
    pair<__hash_iterator<*mut __hash_node<HashValueTypeTypedSlots, PairMutablePage>>, bool>;

#[cfg(feature = "v8")]
pub type PairSamplingHeapProfilerSampleHashIterator = pair<
    __hash_iterator<*mut __hash_node<HashValueTypeSamplingHeapProfilerSample, PairSamplingHeapProfilerSampleConst>>,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairBytecodeHashValueType =
    pair<__hash_iterator<*mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>>, bool>;

#[cfg(feature = "v8")]
pub type PairAsyncCompileJobHashValueType =
    pair<__hash_iterator<*mut __hash_node<HashValueTypeAsyncCompileJob, PairAsyncCompileJobConst>>, bool>;

#[cfg(feature = "v8")]
pub type PairNativeModuleHashIteratorHashValueType =
    pair<__hash_iterator<*mut __hash_node<HashValueTypeNativeModuleInfo, PairNativeModulePtr>>, bool>;

#[cfg(feature = "v8")]
pub type PairNativeModuleHashIteratorHashValueType_2 =
    pair<__hash_iterator<*mut __hash_node<HashValueTypeWeakScriptHandle, PairNativeModuleConstWeakScriptHandle>>, bool>;

#[cfg(feature = "v8")]
pub type PairNativeModuleHashIteratorHashValueType_3 =
    pair<__hash_iterator<*mut __hash_node<HashValueTypeWasmCode, PairNativeModuleConstWasmCode>>, bool>;

#[cfg(feature = "v8")]
pub type PairString16HashValueType =
    pair<__hash_iterator<*mut __hash_node<HashValueTypeValue, PairString16ConstValue>>, bool>;

#[cfg(feature = "v8")]
pub type PairString16HashValueType_2 =
    pair<__hash_iterator<*mut __hash_node<HashValueTypeI32VectorString16, PairString16ConstI32>>, bool>;

pub type PairStringHashNodeHashIterator = pair<__hash_iterator<*mut __hash_node<string, string>>, bool>;

pub type PairU32HashNodeHashIterator = pair<__hash_iterator<*mut __hash_node<u32, u32>>, bool>;

pub type PairUsizeHashNodeHashIterator = pair<__hash_iterator<*mut __hash_node<usize, usize>>, bool>;

#[cfg(feature = "shell")]
pub type PairDynamicImportDataHashIterator =
    pair<__hash_iterator<*mut __hash_node<*mut DynamicImportData, *mut DynamicImportData>>, bool>;

pub type PairTraceStateObserverHashIterator =
    pair<__hash_iterator<*mut __hash_node<*mut TraceStateObserver, *mut TraceStateObserver>>, bool>;

#[cfg(feature = "v8")]
pub type PairAllocationObserverHashIterator =
    pair<__hash_iterator<*mut __hash_node<*mut AllocationObserver, *mut AllocationObserver>>, bool>;

#[cfg(feature = "v8")]
pub type PairCodeEntryHashIterator = pair<__hash_iterator<*mut __hash_node<*mut CodeEntry, *mut CodeEntry>>, bool>;

pub type PairInlineCacheStateHashIterator =
    pair<__hash_iterator<*mut __hash_node<InlineCacheState, InlineCacheState>>, bool>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type PairIsolateHashIteratorHashNode = pair<__hash_iterator<*mut __hash_node<*mut Isolate, *mut Isolate>>, bool>;

#[cfg(feature = "v8")]
pub type PairHeapObjectHashIterator = pair<__hash_iterator<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>, bool>;

#[cfg(feature = "v8")]
pub type PairObjectHashIterator = pair<__hash_iterator<*mut __hash_node<TaggedObject, TaggedObject>>, bool>;

#[cfg(feature = "v8")]
pub type PairNodeHashNodeHashIterator = pair<__hash_iterator<*mut __hash_node<*mut Node, *mut Node>>, bool>;

#[cfg(feature = "v8")]
pub type PairOpIndexHashNodeHashIterator = pair<__hash_iterator<*mut __hash_node<OpIndex, OpIndex>>, bool>;

#[cfg(feature = "v8")]
pub type PairInlinedAllocationHashIterator =
    pair<__hash_iterator<*mut __hash_node<*mut InlinedAllocation, *mut InlinedAllocation>>, bool>;

#[cfg(feature = "torque_base")]
pub type PairBlockHashIterator = pair<__hash_iterator<*mut __hash_node<*mut cfg::Block, *mut cfg::Block>>, bool>;

#[cfg(feature = "torque_base")]
pub type PairBuiltinPointerTypeHashIterator =
    pair<__hash_iterator<*mut __hash_node<BuiltinPointerType, BuiltinPointerType>>, bool>;

#[cfg(feature = "torque_base")]
pub type PairUnionTypeHashIterator = pair<__hash_iterator<*mut __hash_node<UnionType, UnionType>>, bool>;

#[cfg(feature = "unittests")]
pub type PairMockJobHandleHashIterator_2 =
    pair<__hash_iterator<*mut __hash_node<*mut MockPlatformMockJobHandle, *mut MockPlatformMockJobHandle>>, bool>;

#[cfg(feature = "unittests")]
pub type PairMockJobHandleHashIterator = pair<
    __hash_iterator<
        *mut __hash_node<
            *mut streaming_compilation_unittest::MockPlatformMockJobHandle,
            *mut streaming_compilation_unittest::MockPlatformMockJobHandle,
        >,
    >,
    bool,
>;

#[cfg(feature = "unittests")]
pub type PairCanonicalTypeIndexHashIterator =
    pair<__hash_iterator<*mut __hash_node<CanonicalTypeIndex, CanonicalTypeIndex>>, bool>;

#[cfg(feature = "v8")]
pub type PairNativeModuleHashIteratorHashNode =
    pair<__hash_iterator<*mut __hash_node<*mut NativeModule, *mut NativeModule>>, bool>;

#[cfg(feature = "v8")]
pub type PairCanonicalGroupHashIterator = pair<__hash_iterator<*mut __hash_node<CanonicalGroup, CanonicalGroup>>, bool>;

#[cfg(feature = "v8")]
pub type PairCanonicalSingletonGroupHashIterator =
    pair<__hash_iterator<*mut __hash_node<CanonicalSingletonGroup, CanonicalSingletonGroup>>, bool>;

#[cfg(feature = "v8")]
pub type PairWasmCodeHashNodeHashIterator = pair<__hash_iterator<*mut __hash_node<*mut WasmCode, *mut WasmCode>>, bool>;

#[cfg(feature = "v8")]
pub type PairWeakPtrHashIterator = pair<__hash_iterator<*mut __hash_node<*mut WeakPtr, *mut WeakPtr>>, bool>;

#[cfg(feature = "v8")]
pub type PairString16HashNodeHashIterator = pair<__hash_iterator<*mut __hash_node<String16, String16>>, bool>;

pub type PairVoidHashNodeHashIterator = pair<__hash_iterator<*mut __hash_node<*mut rt::c_void, *mut rt::c_void>>, bool>;

#[cfg(feature = "v8")]
pub type PairWasmCodeHashValueTypeHashMapIterator =
    pair<__hash_map_iterator<__hash_iterator<*mut __hash_node<HashValueTypeDebugSideTable, PairWasmCodeConst>>>, bool>;

#[cfg(feature = "v8")]
pub type PairPageMemoryRegionHashMapIterator = pair<
    __hash_map_iterator<__hash_iterator<*mut __hash_node<HashValueTypePageMemoryRegion, PairPageMemoryRegionConst>>>,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairI32HashValueTypeHashMapIterator = pair<
    __hash_map_iterator<__hash_iterator<*mut __hash_node<HashValueTypeI32UnorderedMap, PairI32ConstI32UnorderedMap>>>,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairI32HashValueTypeHashMapIterator_2 = pair<
    __hash_map_iterator<
        __hash_iterator<*mut __hash_node<HashValueTypeV8ConsoleMessageStorage, PairI32ConstV8ConsoleMessageStorage>>,
    >,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairI32HashValueTypeHashMapIterator_3 =
    pair<__hash_map_iterator<__hash_iterator<*mut __hash_node<HashValueTypeSampler, PairI32ConstSampler>>>, bool>;

#[cfg(feature = "unittests")]
pub type PairStringHashValueTypeHashMapIteratorBool = pair<
    __hash_map_iterator<
        __hash_iterator<*mut __hash_node<HashValueTypeCrashKeyStoreEntry, PairStringBasicStringCrashKeyStoreEntry>>,
    >,
    bool,
>;

#[cfg(feature = "shell")]
pub type PairStringHashValueTypeHashMapIteratorString = pair<
    __hash_map_iterator<__hash_iterator<*mut HashNodeCounter>>,
    __hash_map_iterator<__hash_iterator<*mut HashNodeCounter>>,
>;

pub type PairU32HashValueTypeHashMapIterator =
    pair<__hash_map_iterator<__hash_iterator<*mut __hash_node<HashValueTypeU32, PairU32ConstU32>>>, bool>;

pub type PairUsizeHashValueTypeHashMapIterator =
    pair<__hash_map_iterator<__hash_iterator<*mut __hash_node<HashValueTypeI8, PairUsizeConstI8>>>, bool>;

#[cfg(feature = "v8")]
pub type PairBasePageHashMapIterator =
    pair<__hash_map_iterator<__hash_iterator<*mut __hash_node<HashValueTypeHeapObject, PairBasePageConst>>>, bool>;

#[cfg(feature = "v8")]
pub type PairIsolateHashMapIteratorBool = pair<
    __hash_map_iterator<__hash_iterator<*mut __hash_node<HashValueTypeIsolateInfo, PairIsolateConstIsolateInfo>>>,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairIsolateHashMapIteratorIsolate = pair<
    __hash_map_iterator<__hash_iterator<*mut HashNodeCpuProfiler>>,
    __hash_map_iterator<__hash_iterator<*mut HashNodeCpuProfiler>>,
>;

#[cfg(feature = "v8")]
pub type PairSamplingHeapProfilerSampleHashMapIterator = pair<
    __hash_map_iterator<
        __hash_iterator<*mut __hash_node<HashValueTypeSamplingHeapProfilerSample, PairSamplingHeapProfilerSampleConst>>,
    >,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairNativeModuleHashMapIterator = pair<
    __hash_map_iterator<__hash_iterator<*mut __hash_node<HashValueTypeNativeModuleInfo, PairNativeModulePtr>>>,
    bool,
>;

pub type PairU16TreeConstIterator = pair<__tree_const_iterator<u16, *mut __tree_node_2<u16>>, bool>;

#[cfg(feature = "unittests")]
pub type PairCopyAssignableTreeConstIterator = pair<
    __tree_const_iterator<*const CopyAssignable, *mut __tree_node<*const CopyAssignable, *const CopyAssignable>>,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairMemoryChunkTreeConstIterator =
    pair<__tree_const_iterator<*const MemoryChunk, *mut __tree_node<*const MemoryChunk, *const MemoryChunk>>, bool>;

#[cfg(feature = "unittests")]
pub type PairMoveAssignableTreeConstIterator = pair<
    __tree_const_iterator<*const MoveAssignable, *mut __tree_node<*const MoveAssignable, *const MoveAssignable>>,
    bool,
>;

#[cfg(feature = "unittests")]
pub type PairNotAssignableTreeConstIterator = pair<
    __tree_const_iterator<*const NotAssignable, *mut __tree_node<*const NotAssignable, *const NotAssignable>>,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairAstModuleRequestTreeConstIterator = pair<
    __tree_const_iterator<*const AstModuleRequest, *mut __tree_node<*const AstModuleRequest, *const AstModuleRequest>>,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairBlockTreeConstIterator =
    pair<__tree_const_iterator<*const Block, *mut __tree_node<*const Block, *const Block>>, bool>;

#[cfg(feature = "torque_base")]
pub type PairItemTreeConstIterator =
    pair<__tree_const_iterator<*const Item, *mut __tree_node<*const Item, *const Item>>, bool>;

#[cfg(feature = "torque_base")]
pub type PairTypeTreeConstIterator =
    pair<__tree_const_iterator<*const Type, *mut __tree_node<*const Type, *const Type>>, bool>;

#[cfg(feature = "unittests")]
pub type PairBasePageTreeConstIterator =
    pair<__tree_const_iterator<*mut BasePage, *mut __tree_node<*mut BasePage, *mut BasePage>>, bool>;

#[cfg(feature = "v8")]
pub type PairHeapObjectHeaderTreeConstIterator = pair<
    __tree_const_iterator<*mut HeapObjectHeader, *mut __tree_node<*mut HeapObjectHeader, *mut HeapObjectHeader>>,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairWeakCallbackItemTreeConstIterator =
    pair<__tree_const_iterator<WeakCallbackItem, *mut __tree_node<WeakCallbackItem, WeakCallbackItem>>, bool>;

pub type PairF64TreeConstIterator = pair<__tree_const_iterator<f64, *mut __tree_node<f64, f64>>, bool>;

pub type PairF32TreeConstIterator = pair<__tree_const_iterator<f32, *mut __tree_node_2<f32>>, bool>;

pub type PairI32TreeConstIteratorBool = pair<__tree_const_iterator<i32, *mut __tree_node_2<i32>>, bool>;

pub type PairI32TreeConstIteratorI32 =
    pair<__tree_const_iterator<i32, *mut __tree_node_2<i32>>, __tree_const_iterator<i32, *mut __tree_node_2<i32>>>;

pub type PairI64TreeConstIterator = pair<__tree_const_iterator<i64, *mut __tree_node<i64, i64>>, bool>;

pub type PairIsizeTreeConstIterator = pair<__tree_const_iterator<isize, *mut __tree_node<isize, isize>>, bool>;

#[cfg(feature = "unittests")]
pub type PairRuneRangeTreeConstIterator = pair<__tree_const_iterator<RuneRange, *mut __tree_node_2<RuneRange>>, bool>;

pub type PairI16TreeConstIterator = pair<__tree_const_iterator<i16, *mut __tree_node_2<i16>>, bool>;

pub type PairI8TreeConstIterator = pair<__tree_const_iterator<i8, *mut __tree_node_2<i8>>, bool>;

#[cfg(feature = "unittests")]
pub type PairAstRawStringTreeConstIterator = pair<
    __tree_const_iterator<
        __value_type<*const AstRawString, *mut SourceTextModuleDescriptorEntry>,
        *mut TreeNodeSourceTextModuleDescriptorEntry_2,
    >,
    __tree_const_iterator<
        __value_type<*const AstRawString, *mut SourceTextModuleDescriptorEntry>,
        *mut TreeNodeSourceTextModuleDescriptorEntry_2,
    >,
>;

#[cfg(feature = "torque_base")]
pub type PairTorqueMacroTreeConstIterator =
    pair<__tree_const_iterator<pair<*mut TorqueMacro, SourceId>, *mut TreeNodeSourceIdTorqueMacro>, bool>;

pub type PairStringTreeConstIterator = pair<__tree_const_iterator<string, *mut __tree_node<string, string>>, bool>;

#[cfg(feature = "v8")]
pub type PairValueNodeTupleTreeConstIterator =
    pair<__tree_const_iterator<TupleValueNode, *mut __tree_node<TupleValueNode, TupleValueNode>>, bool>;

#[cfg(feature = "testing")]
pub type PairExpectationTreeConstIterator =
    pair<__tree_const_iterator<Expectation, *mut __tree_node<Expectation, Expectation>>, bool>;

#[cfg(feature = "testing")]
pub type PairUntypedFunctionMockerBaseTreeConstIterator = pair<
    __tree_const_iterator<
        *mut UntypedFunctionMockerBase,
        *mut __tree_node<*mut UntypedFunctionMockerBase, *mut UntypedFunctionMockerBase>,
    >,
    bool,
>;

pub type PairU8TreeConstIterator = pair<__tree_const_iterator<u8, *mut __tree_node_2<u8>>, bool>;

pub type PairU32TreeConstIterator = pair<__tree_const_iterator<u32, *mut __tree_node_2<u32>>, bool>;

pub type PairU64TreeConstIterator = pair<__tree_const_iterator<u64, *mut __tree_node<u64, u64>>, bool>;

pub type PairUsizeTreeConstIterator = pair<__tree_const_iterator<usize, *mut __tree_node<usize, usize>>, bool>;

pub type PairRegionAllocatorRegionTreeConstIterator = pair<
    __tree_const_iterator<
        *mut RegionAllocatorRegion,
        *mut __tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>,
    >,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairElementsKindTreeConstIterator =
    pair<__tree_const_iterator<ElementsKind, *mut __tree_node_2<ElementsKind>>, bool>;

#[cfg(feature = "unittests")]
pub type PairNormalPageTreeConstIterator =
    pair<__tree_const_iterator<*mut NormalPage, *mut __tree_node<*mut NormalPage, *mut NormalPage>>, bool>;

#[cfg(feature = "unittests")]
pub type PairSmiTreeConstIterator =
    pair<__tree_const_iterator<TaggedSmi, *mut __tree_node<TaggedSmi, TaggedSmi>>, bool>;

#[cfg(feature = "v8")]
pub type PairVariablePtrTreeConstIterator = pair<
    __tree_const_iterator<
        *mut variables::Variable,
        *mut __tree_node<*mut variables::Variable, *mut variables::Variable>,
    >,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairCodeAssemblerVariableImplTreeConstIterator = pair<
    __tree_const_iterator<
        *mut CodeAssemblerVariableImpl,
        *mut __tree_node<*mut CodeAssemblerVariableImpl, *mut CodeAssemblerVariableImpl>,
    >,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairInstructionOperandTreeConstIterator =
    pair<__tree_const_iterator<InstructionOperand, *mut __tree_node<InstructionOperand, InstructionOperand>>, bool>;

#[cfg(feature = "v8")]
pub type PairJSInliningHeuristicCandidateTreeConstIterator = pair<
    __tree_const_iterator<
        JSInliningHeuristicCandidate,
        *mut __tree_node<JSInliningHeuristicCandidate, JSInliningHeuristicCandidate>,
    >,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairNodeTreeConstIterator =
    pair<__tree_const_iterator<*mut Node, *mut __tree_node<*mut Node, *mut Node>>, bool>;

#[cfg(feature = "v8")]
pub type PairRpoNumberTreeConstIterator = pair<__tree_const_iterator<RpoNumber, *mut __tree_node_2<RpoNumber>>, bool>;

#[cfg(feature = "v8")]
pub type PairOpIndexTreeConstIterator = pair<__tree_const_iterator<OpIndex, *mut __tree_node_2<OpIndex>>, bool>;

#[cfg(feature = "v8")]
pub type PairBasicBlockTreeConstIterator =
    pair<__tree_const_iterator<*mut BasicBlock, *mut __tree_node<*mut BasicBlock, *mut BasicBlock>>, bool>;

#[cfg(feature = "v8")]
pub type PairInlinedAllocationTreeConstIterator = pair<
    __tree_const_iterator<*mut InlinedAllocation, *mut __tree_node<*mut InlinedAllocation, *mut InlinedAllocation>>,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairPropertyKeyTreeConstIterator =
    pair<__tree_const_iterator<PropertyKey, *mut __tree_node<PropertyKey, PropertyKey>>, bool>;

#[cfg(feature = "v8")]
pub type PairValueNodeTreeConstIterator =
    pair<__tree_const_iterator<*mut ValueNode, *mut __tree_node<*mut ValueNode, *mut ValueNode>>, bool>;

#[cfg(feature = "unittests")]
pub type PairNodeTreeConstIterator_2 = pair<
    __tree_const_iterator<*mut regexp_nodes::Node, *mut __tree_node<*mut regexp_nodes::Node, *mut regexp_nodes::Node>>,
    bool,
>;

#[cfg(feature = "torque_base")]
pub type PairCppIncludeTreeConstIterator =
    pair<__tree_const_iterator<CppInclude, *mut __tree_node<CppInclude, CppInclude>>, bool>;

#[cfg(feature = "torque_base")]
pub type PairSourceIdTreeConstIterator = pair<__tree_const_iterator<SourceId, *mut __tree_node_2<SourceId>>, bool>;

pub type PairVoidTreeConstIterator =
    pair<__tree_const_iterator<*mut rt::c_void, *mut __tree_node<*mut rt::c_void, *mut rt::c_void>>, bool>;

pub type PairU16TreeIterator = pair<__tree_iterator<u16, *mut __tree_node_2<u16>>, bool>;

#[cfg(feature = "unittests")]
pub type PairCopyAssignableTreeIterator =
    pair<__tree_iterator<*const CopyAssignable, *mut __tree_node<*const CopyAssignable, *const CopyAssignable>>, bool>;

#[cfg(feature = "v8")]
pub type PairMemoryChunkTreeIterator =
    pair<__tree_iterator<*const MemoryChunk, *mut __tree_node<*const MemoryChunk, *const MemoryChunk>>, bool>;

#[cfg(feature = "unittests")]
pub type PairMoveAssignableTreeIterator =
    pair<__tree_iterator<*const MoveAssignable, *mut __tree_node<*const MoveAssignable, *const MoveAssignable>>, bool>;

#[cfg(feature = "unittests")]
pub type PairNotAssignableTreeIterator =
    pair<__tree_iterator<*const NotAssignable, *mut __tree_node<*const NotAssignable, *const NotAssignable>>, bool>;

#[cfg(feature = "v8")]
pub type PairAstModuleRequestTreeIterator = pair<
    __tree_iterator<*const AstModuleRequest, *mut __tree_node<*const AstModuleRequest, *const AstModuleRequest>>,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairBlockTreeIterator =
    pair<__tree_iterator<*const Block, *mut __tree_node<*const Block, *const Block>>, bool>;

#[cfg(feature = "torque_base")]
pub type PairItemTreeIterator = pair<__tree_iterator<*const Item, *mut __tree_node<*const Item, *const Item>>, bool>;

#[cfg(feature = "torque_base")]
pub type PairTypeTreeIterator = pair<__tree_iterator<*const Type, *mut __tree_node<*const Type, *const Type>>, bool>;

#[cfg(feature = "unittests")]
pub type PairBasePageTreeIterator =
    pair<__tree_iterator<*mut BasePage, *mut __tree_node<*mut BasePage, *mut BasePage>>, bool>;

#[cfg(feature = "v8")]
pub type PairHeapObjectHeaderTreeIterator =
    pair<__tree_iterator<*mut HeapObjectHeader, *mut __tree_node<*mut HeapObjectHeader, *mut HeapObjectHeader>>, bool>;

#[cfg(feature = "v8")]
pub type PairWeakCallbackItemTreeIterator =
    pair<__tree_iterator<WeakCallbackItem, *mut __tree_node<WeakCallbackItem, WeakCallbackItem>>, bool>;

pub type PairF64TreeIterator = pair<__tree_iterator<f64, *mut __tree_node<f64, f64>>, bool>;

pub type PairF32TreeIterator = pair<__tree_iterator<f32, *mut __tree_node_2<f32>>, bool>;

pub type PairI32TreeIterator = pair<__tree_iterator<i32, *mut __tree_node_2<i32>>, bool>;

pub type PairI64TreeIterator = pair<__tree_iterator<i64, *mut __tree_node<i64, i64>>, bool>;

pub type PairIsizeTreeIterator = pair<__tree_iterator<isize, *mut __tree_node<isize, isize>>, bool>;

#[cfg(feature = "unittests")]
pub type PairRuneRangeTreeIterator = pair<__tree_iterator<RuneRange, *mut __tree_node_2<RuneRange>>, bool>;

pub type PairI16TreeIterator = pair<__tree_iterator<i16, *mut __tree_node_2<i16>>, bool>;

pub type PairI8TreeIterator = pair<__tree_iterator<i8, *mut __tree_node_2<i8>>, bool>;

pub type PairStringValueTypeStringBasicString =
    pair<__tree_iterator<__value_type<string, string>, *mut TreeNodeStringConst>, bool>;

#[cfg(feature = "v8")]
pub type PairStringValueTypeMeasureUnit =
    pair<__tree_iterator<__value_type<string, MeasureUnit>, *mut TreeNodeMeasureUnit>, bool>;

#[cfg(feature = "v8")]
pub type PairStrValueType =
    pair<__tree_iterator<__value_type<*const u8, *mut PageMemoryRegion>, *mut TreeNodePageMemoryRegion>, bool>;

#[cfg(feature = "v8")]
pub type PairAstRawStringTreeIterator = pair<
    __tree_iterator<
        __value_type<*const AstRawString, *const SourceTextModuleDescriptorEntry>,
        *mut TreeNodeSourceTextModuleDescriptorEntry,
    >,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairAstRawStringTreeIterator_2 = pair<
    __tree_iterator<
        __value_type<*const AstRawString, *mut SourceTextModuleDescriptorEntry>,
        *mut TreeNodeSourceTextModuleDescriptorEntry_2,
    >,
    bool,
>;

#[cfg(feature = "torque_base")]
pub type PairExternMacro =
    pair<__tree_iterator<__value_type<*const ExternMacro, string>, *mut TreeNodeStringBasicStringExternMacro>, bool>;

pub type PairVoidPtr = pair<__tree_iterator<__value_type<*mut *const rt::c_void, *mut u8>, *mut TreeNodeU8Ptr>, bool>;

#[cfg(feature = "cctest")]
pub type PairVoidValueTypeCodeEventEntry =
    pair<__tree_iterator<__value_type<*const rt::c_void, CodeEventEntry>, *mut TreeNodeCodeEventEntry>, bool>;

#[cfg(feature = "testing")]
pub type PairVoidValueTypeMockObjectState =
    pair<__tree_iterator<__value_type<*const rt::c_void, MockObjectState>, *mut TreeNodeMockObjectState>, bool>;

pub type PairF64ValueType = pair<__tree_iterator<__value_type<f64, u32>, *mut TreeNodeU32F64>, bool>;

#[cfg(feature = "v8")]
pub type PairI32ValueTypeOsrScopeState =
    pair<__tree_iterator<__value_type<i32, OsrScopeState>, *mut TreeNodeOsrScopeState>, bool>;

#[cfg(feature = "benchmarks")]
pub type PairI32ValueTypePerFamilyRunReports =
    pair<__tree_iterator<__value_type<i32, PerFamilyRunReports>, *mut TreeNodePerFamilyRunReports>, bool>;

#[cfg(feature = "v8")]
pub type PairI32ValueTypeStackSegment =
    pair<__tree_iterator<__value_type<i32, StackSegment>, *mut TreeNodeStackSegment>, bool>;

pub type PairI32ValueTypeI32 = pair<__tree_iterator<__value_type<i32, i32>, *mut TreeNodeI32I32ValueType>, bool>;

pub type PairI32ValueTypeString =
    pair<__tree_iterator<__value_type<i32, string>, *mut TreeNodeStringBasicStringI32>, bool>;

pub type PairI32ValueTypeI32UnorderedSet =
    pair<__tree_iterator<__value_type<i32, UnorderedSetI32EqualTo>, *mut TreeNodeI32UnorderedSet>, bool>;

#[cfg(feature = "testing")]
pub type PairI32ValueTypeContext =
    pair<__tree_iterator<__value_type<i32, VectorContextGlobal>, *mut TreeNodeContext>, bool>;

pub type PairI32ValueTypeU32 = pair<__tree_iterator<__value_type<i32, u32>, *mut TreeNodeU32I32>, bool>;

pub type PairI32ValueTypeUsize = pair<__tree_iterator<__value_type<i32, usize>, *mut TreeNodeUsizeI32>, bool>;

#[cfg(feature = "v8")]
pub type PairI32ValueTypeCaseClause =
    pair<__tree_iterator<__value_type<i32, *mut CaseClause>, *mut TreeNodeCaseClause>, bool>;

#[cfg(feature = "v8")]
pub type PairI32ValueTypeJumpInfo = pair<__tree_iterator<__value_type<i32, JumpInfo>, *mut TreeNodeJumpInfo>, bool>;

#[cfg(feature = "unittests")]
pub type PairI32ValueTypeMutablePage =
    pair<__tree_iterator<__value_type<i32, *mut MutablePage>, *mut TreeNodeMutablePage>, bool>;

#[cfg(feature = "v8")]
pub type PairI32ValueTypeBasicBlock =
    pair<__tree_iterator<__value_type<i32, *mut schedule::BasicBlock>, *mut TreeNodeBasicBlock>, bool>;

#[cfg(feature = "v8")]
pub type PairI32ValueTypeBytecodeGraphBuilderEnvironment = pair<
    __tree_iterator<
        __value_type<i32, *mut BytecodeGraphBuilderEnvironment>,
        *mut TreeNodeBytecodeGraphBuilderEnvironment,
    >,
    bool,
>;

#[cfg(feature = "unittests")]
pub type PairI32ValueTypeConstant = pair<__tree_iterator<__value_type<i32, Constant>, *mut TreeNodeConstant>, bool>;

#[cfg(feature = "v8")]
pub type PairI32ValueTypeInductionVariable =
    pair<__tree_iterator<__value_type<i32, *mut InductionVariable>, *mut TreeNodeInductionVariable>, bool>;

#[cfg(feature = "v8")]
pub type PairI32ValueTypePhiMapValue =
    pair<__tree_iterator<__value_type<i32, *mut PhiMapValue>, *mut TreeNodePhiMapValue>, bool>;

#[cfg(feature = "unittests")]
pub type PairI32ValueTypeBlock = pair<__tree_iterator<__value_type<i32, *mut Block>, *mut TreeNodeBlock>, bool>;

#[cfg(feature = "v8")]
pub type PairI32ValueTypeContextScopeInfo =
    pair<__tree_iterator<__value_type<i32, ContextScopeInfo>, *mut TreeNodeContextScopeInfo>, bool>;

#[cfg(feature = "v8")]
pub type PairI32ValueTypeInt32Constant =
    pair<__tree_iterator<__value_type<i32, *mut Int32Constant>, *mut TreeNodeInt32Constant>, bool>;

#[cfg(feature = "v8")]
pub type PairI32ValueTypeSmiConstant =
    pair<__tree_iterator<__value_type<i32, *mut SmiConstant>, *mut TreeNodeSmiConstant>, bool>;

#[cfg(feature = "v8")]
pub type PairI32ValueTypeTaggedIndexConstant =
    pair<__tree_iterator<__value_type<i32, *mut TaggedIndexConstant>, *mut TreeNodeTaggedIndexConstant>, bool>;

#[cfg(feature = "v8")]
pub type PairI32ValueTypePerContextData =
    pair<__tree_iterator<__value_type<i32, V8ConsoleMessageStoragePerContextData>, *mut TreeNodePerContextData>, bool>;

#[cfg(feature = "v8")]
pub type PairI32ValueTypeV8InspectorSessionImpl =
    pair<__tree_iterator<__value_type<i32, *mut V8InspectorSessionImpl>, *mut TreeNodeV8InspectorSessionImpl>, bool>;

#[cfg(feature = "v8")]
pub type PairIsizeValueTypeProtocolPromiseHandler = pair<
    __tree_iterator<ValueTypeProtocolPromiseHandler, *mut __tree_node<ValueTypeProtocolPromiseHandler, PairIsizeConst>>,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairIsizeValueTypeIntPtrConstant =
    pair<__tree_iterator<__value_type<isize, *mut IntPtrConstant>, *mut TreeNodeIntPtrConstant>, bool>;

#[cfg(feature = "shell")]
pub type PairStringPairValueTypeModule = pair<
    __tree_iterator<ValueTypeModuleString, *mut __tree_node<ValueTypeModuleString, PairStringPairConstModule>>,
    bool,
>;

#[cfg(feature = "shell")]
pub type PairStringPairValueTypeObject =
    pair<__tree_iterator<ValueTypeObject, *mut __tree_node<ValueTypeObject, PairStringPairConstObject>>, bool>;

#[cfg(feature = "shell")]
pub type PairStringPairValueTypeCachedData = pair<
    __tree_iterator<ValueTypeCachedData, *mut __tree_node<ValueTypeCachedData, PairStringPairConstCachedData>>,
    bool,
>;

#[cfg(feature = "shell")]
pub type PairWorkerValueType =
    pair<__tree_iterator<ValueTypeContext, *mut __tree_node<ValueTypeContext, PairWorkerConst>>, bool>;

#[cfg(feature = "cctest")]
pub type PairStringValueTypeCcTest =
    pair<__tree_iterator<__value_type<string, *mut CcTest>, *mut TreeNodeCcTest>, bool>;

#[cfg(feature = "benchmarks")]
pub type PairStringValueTypeCounterStat =
    pair<__tree_iterator<__value_type<string, CounterStat>, *mut TreeNodeCounterStat>, bool>;

#[cfg(feature = "unittests")]
pub type PairStringValueTypeValue = pair<__tree_iterator<__value_type<string, value::Value>, *mut TreeNodeValue>, bool>;

#[cfg(feature = "benchmarks")]
pub type PairStringValueTypeCounter = pair<__tree_iterator<__value_type<string, Counter>, *mut TreeNodeCounter>, bool>;

#[cfg(feature = "torque_base")]
pub type PairStringValueTypeJsonObject =
    pair<__tree_iterator<__value_type<string, *const JsonObject>, *mut TreeNodeJsonObject>, bool>;

#[cfg(feature = "torque_base")]
pub type PairStringValueTypeAggregateType =
    pair<__tree_iterator<__value_type<string, *const AggregateType>, *mut TreeNodeAggregateType>, bool>;

#[cfg(feature = "torque_base")]
pub type PairStringValueTypeClassType =
    pair<__tree_iterator<__value_type<string, *const ClassType>, *mut TreeNodeClassType>, bool>;

pub type PairStringValueTypeI32 = pair<__tree_iterator<__value_type<string, i32>, *mut TreeNodeI32String>, bool>;

pub type PairStringValueTypeStringMapUsize =
    pair<__tree_iterator<__value_type<string, MapUsizeString>, *mut TreeNodeStringMapUsize>, bool>;

#[cfg(feature = "torque_base")]
pub type PairStringValueTypeStringMapSourcePosition =
    pair<__tree_iterator<__value_type<string, MapSourcePosition>, *mut TreeNodeStringMapSourcePosition>, bool>;

#[cfg(feature = "v8")]
pub type PairStringValueTypeCalendar =
    pair<__tree_iterator<ValueTypeCalendar, *mut __tree_node<ValueTypeCalendar, PairStringBasicStringCalendar>>, bool>;

#[cfg(feature = "v8")]
pub type PairStringValueTypeDateTimePatternGenerator = pair<
    __tree_iterator<
        ValueTypeDateTimePatternGenerator,
        *mut __tree_node<ValueTypeDateTimePatternGenerator, PairStringBasicStringDateTimePatternGenerator>,
    >,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairStringValueTypeSimpleDateFormat = pair<
    __tree_iterator<
        ValueTypeSimpleDateFormat,
        *mut __tree_node<ValueTypeSimpleDateFormat, PairStringBasicStringSimpleDateFormat>,
    >,
    bool,
>;

pub type PairStringValueTypeI32Vector =
    pair<__tree_iterator<__value_type<string, UniquePtrI32VectorDefaultDelete>, *mut TreeNodeI32Vector>, bool>;

pub type PairStringValueTypeSyncPointState = pair<
    __tree_iterator<
        ValueTypeSyncPointState,
        *mut __tree_node<ValueTypeSyncPointState, PairStringBasicStringSyncPointState>,
    >,
    bool,
>;

#[cfg(feature = "unittests")]
pub type PairStringValueTypeGcHistogram = pair<
    __tree_iterator<ValueTypeGcHistogram, *mut __tree_node<ValueTypeGcHistogram, PairStringBasicStringGcHistogram>>,
    bool,
>;

#[cfg(feature = "torque_base")]
pub type PairStringValueTypeExternMacro = pair<
    __tree_iterator<ValueTypeExternMacro, *mut __tree_node<ValueTypeExternMacro, PairStringBasicStringExternMacro>>,
    bool,
>;

#[cfg(feature = "redline")]
pub type PairStringValueTypeHit =
    pair<__tree_iterator<ValueTypeHit, *mut __tree_node<ValueTypeHit, PairStringBasicStringHit>>, bool>;

#[cfg(feature = "testing")]
pub type PairStringValueTypeTypeParameterizedTestSuiteInfo = pair<
    __tree_iterator<__value_type<string, TypeParameterizedTestSuiteInfo>, *mut TreeNodeTypeParameterizedTestSuiteInfo>,
    bool,
>;

pub type PairStringValueTypeUsize = pair<__tree_iterator<__value_type<string, usize>, *mut TreeNodeUsizeString>, bool>;

#[cfg(feature = "unittests")]
pub type PairStringValueTypeExportSnapshot =
    pair<__tree_iterator<__value_type<string, ExportSnapshot>, *mut TreeNodeExportSnapshot>, bool>;

pub type PairStringValueTypeTimeTicks =
    pair<__tree_iterator<__value_type<string, TimeTicks>, *mut TreeNodeTimeTicks>, bool>;

#[cfg(feature = "v8")]
pub type PairStringValueTypeOrderedStats =
    pair<__tree_iterator<__value_type<string, OrderedStats>, *mut TreeNodeOrderedStats>, bool>;

#[cfg(feature = "v8")]
pub type PairStringValueTypePhaseStats =
    pair<__tree_iterator<__value_type<string, PhaseStats>, *mut TreeNodePhaseStats>, bool>;

#[cfg(feature = "cctest")]
pub type PairStringValueTypeSymbolInfo =
    pair<__tree_iterator<__value_type<string, SymbolInfo>, *mut TreeNodeSymbolInfo>, bool>;

#[cfg(feature = "unittests")]
pub type PairStringValueTypeCapturedOperation =
    pair<__tree_iterator<__value_type<string, CapturedOperation>, *mut TreeNodeCapturedOperation>, bool>;

#[cfg(feature = "torque_base")]
pub type PairStringValueTypeBitFieldStructDeclaration = pair<
    __tree_iterator<__value_type<string, *mut BitFieldStructDeclaration>, *mut TreeNodeBitFieldStructDeclaration>,
    bool,
>;

#[cfg(feature = "torque_base")]
pub type PairStringValueTypeLocalValue =
    pair<__tree_iterator<__value_type<string, LocalValue>, *mut TreeNodeLocalValue>, bool>;

#[cfg(feature = "torque_base")]
pub type PairStringValueTypeSourceId =
    pair<__tree_iterator<__value_type<string, SourceId>, *mut TreeNodeSourceIdString>, bool>;

#[cfg(feature = "torque_base")]
pub type PairStringValueTypeSourcePosition =
    pair<__tree_iterator<__value_type<string, SourcePosition>, *mut TreeNodeSourcePosition>, bool>;

#[cfg(feature = "torque_base")]
pub type PairStringValueTypeSymbol =
    pair<__tree_iterator<__value_type<string, Symbol>, *mut TreeNodeSymbolString>, bool>;

#[cfg(feature = "torque_base")]
pub type PairStringValueTypeVisitResult =
    pair<__tree_iterator<__value_type<string, VisitResult>, *mut TreeNodeVisitResult>, bool>;

#[cfg(feature = "torque_base")]
pub type PairStringValueTypeJsonValue =
    pair<__tree_iterator<__value_type<string, json::JsonValue>, *mut TreeNodeJsonValue>, bool>;

#[cfg(feature = "unittests")]
pub type PairStringValueTypeCanonicalTypeIndex =
    pair<__tree_iterator<__value_type<string, CanonicalTypeIndex>, *mut TreeNodeCanonicalTypeIndex>, bool>;

pub type PairStringViewValueType =
    pair<__tree_iterator<__value_type<string_view, i32>, *mut TreeNodeI32StringView>, bool>;

#[cfg(feature = "v8")]
pub type PairSlotKindValueType =
    pair<__tree_iterator<ValueTypeI32, *mut __tree_node<ValueTypeI32, PairSlotKindConst>>, bool>;

#[cfg(feature = "testing")]
pub type PairU16ValueType =
    pair<__tree_iterator<ValueTypeModuleU16, *mut __tree_node<ValueTypeModuleU16, PairU16Const>>, bool>;

pub type PairU8ValueType = pair<__tree_iterator<__value_type<u8, u8>, *mut TreeNodeU8>, bool>;

pub type PairU32ValueTypeBool = pair<__tree_iterator<__value_type<u32, bool>, *mut TreeNodeBoolU32>, bool>;

pub type PairU32ValueTypeI32 = pair<__tree_iterator<__value_type<u32, i32>, *mut TreeNodeI32U32>, bool>;

#[cfg(feature = "mksnapshot")]
pub type PairU32ValueTypeRootIndex =
    pair<__tree_iterator<ValueTypeRootIndex, *mut __tree_node<ValueTypeRootIndex, PairU32ConstRootIndex>>, bool>;

pub type PairU32ValueTypeString =
    pair<__tree_iterator<__value_type<u32, string>, *mut TreeNodeStringBasicStringU32>, bool>;

pub type PairU32ValueTypeU32PairU8 =
    pair<__tree_iterator<__value_type<u32, VectorU32PairU8>, *mut TreeNodeU32PairU8>, bool>;

#[cfg(feature = "v8")]
pub type PairU32ValueTypeU32PairCallTargetVector =
    pair<__tree_iterator<__value_type<u32, VectorU32PairCallTargetVector>, *mut TreeNodeU32PairCallTargetVector>, bool>;

pub type PairU32ValueTypeI8 =
    pair<__tree_iterator<__value_type<u32, VectorI8UniqueArray>, *mut TreeNodeI8UniqueArray>, bool>;

pub type PairU32ValueTypeU32 = pair<__tree_iterator<__value_type<u32, u32>, *mut TreeNodeU32U32>, bool>;

#[cfg(feature = "v8")]
pub type PairU32ValueTypeNodeObservation =
    pair<__tree_iterator<__value_type<u32, *mut NodeObservation>, *mut TreeNodeNodeObservation>, bool>;

#[cfg(feature = "v8")]
pub type PairU32ValueTypeUint32Constant =
    pair<__tree_iterator<__value_type<u32, *mut Uint32Constant>, *mut TreeNodeUint32Constant>, bool>;

#[cfg(feature = "v8")]
pub type PairU32ValueTypeMovableLabel =
    pair<__tree_iterator<__value_type<u32, MovableLabel>, *mut TreeNodeMovableLabel>, bool>;

#[cfg(feature = "v8")]
pub type PairU32ValueTypeNameMap = pair<__tree_iterator<__value_type<u32, NameMap>, *mut TreeNodeNameMap>, bool>;

#[cfg(feature = "v8")]
pub type PairU32ValueTypeCompilationPriority =
    pair<__tree_iterator<__value_type<u32, CompilationPriority>, *mut TreeNodeCompilationPriority>, bool>;

#[cfg(feature = "v8")]
pub type PairU32ValueTypeWireBytesRef =
    pair<__tree_iterator<__value_type<u32, WireBytesRef>, *mut TreeNodeWireBytesRef>, bool>;

pub type PairUsizeValueTypeBool =
    pair<__tree_iterator<__value_type<usize, bool>, *mut TreeNodeBoolUsizeValueType>, bool>;

#[cfg(feature = "redline")]
pub type PairUsizeValueTypeSignatureInfo =
    pair<__tree_iterator<__value_type<usize, SignatureInfo>, *mut TreeNodeSignatureInfo>, bool>;

#[cfg(feature = "v8")]
pub type PairUsizeValueTypeAllocationNode = pair<
    __tree_iterator<ValueTypeAllocationNode, *mut __tree_node<ValueTypeAllocationNode, PairUsizeConstAllocationNode>>,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairUsizeValueTypeWasmCodeUniquePtr =
    pair<__tree_iterator<ValueTypeWasmCode, *mut __tree_node<ValueTypeWasmCode, PairUsizeConstWasmCode>>, bool>;

pub type PairUsizeValueTypeUsizeVector =
    pair<__tree_iterator<ValueTypeUsize, *mut __tree_node<ValueTypeUsize, PairUsizeConstUsize>>, bool>;

pub type PairUsizeValueTypeU32 = pair<__tree_iterator<__value_type<usize, u32>, *mut TreeNodeU32UsizeValueType>, bool>;

pub type PairUsizeValueTypeUsize = pair<__tree_iterator<__value_type<usize, usize>, *mut TreeNodeUsizeUsize>, bool>;

#[cfg(feature = "v8")]
pub type PairUsizeValueTypeRangeStack =
    pair<__tree_iterator<__value_type<usize, RangeStack>, *mut TreeNodeRangeStack>, bool>;

#[cfg(feature = "v8")]
pub type PairUsizeValueTypeUsizeValueType = pair<
    __tree_iterator<__value_type<usize, CodeEntryMapInfo>, *mut TreeNodeCodeEntryMapInfo>,
    __tree_iterator<__value_type<usize, CodeEntryMapInfo>, *mut TreeNodeCodeEntryMapInfo>,
>;

#[cfg(feature = "v8")]
pub type PairUsizeValueTypeJitAllocation =
    pair<__tree_iterator<__value_type<usize, JitAllocation>, *mut TreeNodeJitAllocation>, bool>;

#[cfg(feature = "v8")]
pub type PairUsizeValueTypeJitPage =
    pair<__tree_iterator<__value_type<usize, *mut JitPage>, *mut TreeNodeJitPage>, bool>;

pub type PairUsizeValueTypeWasmCodePointer =
    pair<__tree_iterator<__value_type<usize, WasmCodePointer>, *mut TreeNodeWasmCodePointer>, bool>;

#[cfg(feature = "v8")]
pub type PairUsizeValueTypeFloat64Constant =
    pair<__tree_iterator<__value_type<usize, *mut Float64Constant>, *mut TreeNodeFloat64Constant>, bool>;

#[cfg(feature = "v8")]
pub type PairUsizeValueTypeHeapConstant =
    pair<__tree_iterator<__value_type<usize, *mut HeapConstant>, *mut TreeNodeHeapConstantUsize>, bool>;

#[cfg(feature = "v8")]
pub type PairUsizeValueTypeHoleyFloat64Constant =
    pair<__tree_iterator<__value_type<usize, *mut HoleyFloat64Constant>, *mut TreeNodeHoleyFloat64Constant>, bool>;

#[cfg(feature = "v8")]
pub type PairUsizeValueTypeWasmCodePtr =
    pair<__tree_iterator<__value_type<usize, *mut WasmCode>, *mut TreeNodeWasmCode>, bool>;

#[cfg(feature = "shell")]
pub type PairIsolateTreeIteratorFunction =
    pair<__tree_iterator<ValueTypeFunction, *mut __tree_node<ValueTypeFunction, PairIsolateConstFunction>>, bool>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type PairIsolateTreeIteratorWasmCompileControls = pair<
    __tree_iterator<__value_type<*mut v8_isolate::Isolate, WasmCompileControls>, *mut TreeNodeWasmCompileControls>,
    bool,
>;

#[cfg(feature = "unittests")]
pub type PairUseCounterFeatureValueType =
    pair<__tree_iterator<__value_type<UseCounterFeature, i32>, *mut TreeNodeI32UseCounterFeature>, bool>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type PairIsolateTreeIteratorHeadAndTail =
    pair<__tree_iterator<__value_type<*mut Isolate, HeadAndTail>, *mut TreeNodeHeadAndTailIsolate>, bool>;

#[cfg(feature = "v8")]
pub type PairLabelValueType =
    pair<__tree_iterator<ValueTypeI32Vector, *mut __tree_node<ValueTypeI32Vector, PairLabelConst>>, bool>;

#[cfg(feature = "unittests")]
pub type PairMachineRepresentationValueTypeI32 =
    pair<__tree_iterator<__value_type<MachineRepresentation, i32>, *mut TreeNodeI32MachineRepresentation>, bool>;

#[cfg(feature = "unittests")]
pub type PairMachineRepresentationValueTypeAllocatedOperand = pair<
    __tree_iterator<
        ValueTypeAllocatedOperand,
        *mut __tree_node<ValueTypeAllocatedOperand, PairMachineRepresentationConstAllocatedOperand>,
    >,
    bool,
>;

#[cfg(feature = "unittests")]
pub type PairMachineRepresentationValueTypeConstantOperand = pair<
    __tree_iterator<
        ValueTypeConstantOperand,
        *mut __tree_node<ValueTypeConstantOperand, PairMachineRepresentationConstConstantOperand>,
    >,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairRootIndex =
    pair<__tree_iterator<__value_type<RootIndex, *mut RootConstant>, *mut TreeNodeRootConstant>, bool>;

#[cfg(feature = "v8")]
pub type PairSmiValueType = pair<__tree_iterator<__value_type<TaggedSmi, u32>, *mut TreeNodeU32Smi>, bool>;

#[cfg(feature = "v8")]
pub type PairZone = pair<__tree_iterator<__value_type<*mut Zone, usize>, *mut TreeNodeUsizeZone>, bool>;

#[cfg(feature = "v8")]
pub type PairZoneObject = pair<
    __tree_iterator<__value_type<*mut ZoneObject, *mut AstNodeSourceRanges>, *mut TreeNodeAstNodeSourceRanges>,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairMoveKeyMigrateMovesDummy =
    pair<__tree_iterator<__value_type<MoveKey, MigrateMovesDummy>, *mut TreeNodeMigrateMovesDummy>, bool>;

#[cfg(feature = "v8")]
pub type PairMoveKeyUsize = pair<__tree_iterator<__value_type<MoveKey, usize>, *mut TreeNodeUsizeMoveKey>, bool>;

#[cfg(feature = "v8")]
pub type PairBasicBlockValueType =
    pair<__tree_iterator<__value_type<*mut schedule::BasicBlock, *mut Node>, *mut TreeNodeNodeBasicBlock>, bool>;

#[cfg(feature = "v8")]
pub type PairCodeAssemblerVariableImplValueTypeVector =
    pair<__tree_iterator<ValueTypeNode, *mut __tree_node<ValueTypeNode, PairCodeAssemblerVariableImplConst>>, bool>;

#[cfg(feature = "v8")]
pub type PairCodeAssemblerVariableImplValueType = pair<
    __tree_iterator<
        __value_type<*mut CodeAssemblerVariableImpl, *mut Node>,
        *mut TreeNodeNodeCodeAssemblerVariableImpl,
    >,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairHeapObjectRefHeapConstant =
    pair<__tree_iterator<__value_type<HeapObjectRef, *mut HeapConstant>, *mut TreeNodeHeapConstantHeapObjectRef>, bool>;

#[cfg(feature = "v8")]
pub type PairHeapObjectRefTrustedConstant =
    pair<__tree_iterator<__value_type<HeapObjectRef, *mut TrustedConstant>, *mut TreeNodeTrustedConstant>, bool>;

#[cfg(feature = "v8")]
pub type PairInstructionOperandPtr =
    pair<__tree_iterator<__value_type<*mut InstructionOperand, *mut UsePosition>, *mut TreeNodeUsePosition>, bool>;

#[cfg(feature = "v8")]
pub type PairInstructionOperandValueTypeI32 =
    pair<__tree_iterator<__value_type<InstructionOperand, i32>, *mut TreeNodeI32InstructionOperand>, bool>;

#[cfg(feature = "unittests")]
pub type PairInstructionOperandValueTypeMachineRepresentation = pair<
    __tree_iterator<__value_type<InstructionOperand, MachineRepresentation>, *mut TreeNodeMachineRepresentation>,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairInstructionOperandValueTypeAssessment =
    pair<__tree_iterator<__value_type<InstructionOperand, *mut Assessment>, *mut TreeNodeAssessment>, bool>;

#[cfg(feature = "v8")]
pub type PairNodeValueTypeNodeVector =
    pair<__tree_iterator<__value_type<*mut Node, NodeVector>, *mut TreeNodeNodeVector>, bool>;

#[cfg(feature = "v8")]
pub type PairNodeValueTypeFieldInfo =
    pair<__tree_iterator<__value_type<*mut Node, CsaLoadEliminationFieldInfo>, *mut TreeNodeFieldInfo>, bool>;

#[cfg(feature = "v8")]
pub type PairNodeValueTypeFieldInfo_2 =
    pair<__tree_iterator<__value_type<*mut Node, LoadEliminationFieldInfo>, *mut TreeNodeFieldInfo_2>, bool>;

#[cfg(feature = "v8")]
pub type PairNodeValueTypeFieldOrElementValue =
    pair<__tree_iterator<__value_type<*mut Node, FieldOrElementValue>, *mut TreeNodeFieldOrElementValue>, bool>;

#[cfg(feature = "v8")]
pub type PairRpoNumberValueTypeBlockAssessments =
    pair<__tree_iterator<__value_type<RpoNumber, *mut BlockAssessments>, *mut TreeNodeBlockAssessments>, bool>;

#[cfg(feature = "v8")]
pub type PairRpoNumberValueTypeDelayedAssessments =
    pair<__tree_iterator<__value_type<RpoNumber, *mut DelayedAssessments>, *mut TreeNodeDelayedAssessments>, bool>;

#[cfg(feature = "v8")]
pub type PairTopLevelLiveRangeChooseOneOfTwoPredecessorStatesDummy = pair<
    __tree_iterator<
        __value_type<*mut TopLevelLiveRange, ChooseOneOfTwoPredecessorStatesDummy>,
        *mut TreeNodeChooseOneOfTwoPredecessorStatesDummy,
    >,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairTopLevelLiveRangeComputeStateFromManyPredecessorsVote = pair<
    __tree_iterator<
        __value_type<*mut TopLevelLiveRange, ComputeStateFromManyPredecessorsVote>,
        *mut TreeNodeComputeStateFromManyPredecessorsVote,
    >,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairTopLevelLiveRangeI32 =
    pair<__tree_iterator<__value_type<*mut TopLevelLiveRange, i32>, *mut TreeNodeI32TopLevelLiveRange>, bool>;

#[cfg(feature = "v8")]
pub type PairTopLevelLiveRangeAllocatedOperand = pair<
    __tree_iterator<__value_type<*mut TopLevelLiveRange, *mut AllocatedOperand>, *mut TreeNodeAllocatedOperand>,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairVariableValueType =
    pair<__tree_iterator<__value_type<Variable, *mut Node>, *mut TreeNodeNodeVariable>, bool>;

#[cfg(feature = "unittests")]
pub type PairInterpreterStateKey = pair<
    __tree_iterator<__value_type<InterpreterStateKey, InterpreterStateKey>, *mut TreeNodeInterpreterStateKey>,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairOpIndexValueTypeUsize =
    pair<__tree_iterator<__value_type<OpIndex, usize>, *mut TreeNodeUsizeOpIndex>, bool>;

#[cfg(feature = "v8")]
pub type PairOpIndexValueTypeOpIndexMap =
    pair<__tree_iterator<ValueTypeOpIndex, *mut __tree_node<ValueTypeOpIndex, PairOpIndexConst>>, bool>;

#[cfg(feature = "v8")]
pub type PairOpIndexValueTypeOpIndex =
    pair<__tree_iterator<__value_type<OpIndex, OpIndex>, *mut TreeNodeOpIndex>, bool>;

#[cfg(feature = "v8")]
pub type PairValueNodeValueTypeBoundsCheckInfo =
    pair<__tree_iterator<__value_type<*mut ValueNode, BoundsCheckInfo>, *mut TreeNodeBoundsCheckInfo>, bool>;

#[cfg(feature = "v8")]
pub type PairValueNodeValueTypeNodeUse = pair<
    __tree_iterator<__value_type<*mut ValueNode, LiveRangeAndNextUseProcessorNodeUse>, *mut TreeNodeNodeUse>,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairValueNodeValueTypeRange =
    pair<__tree_iterator<__value_type<*mut ValueNode, Range>, *mut TreeNodeRange>, bool>;

#[cfg(feature = "torque_base")]
pub type PairInstanceTypeTreeValueType = pair<
    __tree_iterator<
        ValueTypeInstanceTypeTreeInstanceTypeTree,
        *mut __tree_node<ValueTypeInstanceTypeTreeInstanceTypeTree, PairInstanceTypeTree>,
    >,
    bool,
>;

#[cfg(feature = "torque_base")]
pub type PairDefinitionLocation = pair<
    __tree_iterator<__value_type<DefinitionLocation, string>, *mut TreeNodeStringBasicStringDefinitionLocation>,
    bool,
>;

#[cfg(feature = "torque_base")]
pub type PairSourceIdValueTypeSourceId =
    pair<__tree_iterator<__value_type<SourceId, SetSourceId>, *mut TreeNodeSourceIdSet>, bool>;

#[cfg(feature = "torque_base")]
pub type PairSourceIdValueTypeSourcePosition =
    pair<__tree_iterator<__value_type<SourceId, VectorSourcePosition>, *mut TreeNodeSourcePositionPair>, bool>;

#[cfg(feature = "torque_base")]
pub type PairSourceIdValueTypeDeclarable =
    pair<__tree_iterator<ValueTypeDeclarable, *mut __tree_node<ValueTypeDeclarable, PairSourceIdConst>>, bool>;

#[cfg(feature = "torque_base")]
pub type PairSourceIdValueTypePerFileStreams =
    pair<__tree_iterator<__value_type<SourceId, PerFileStreams>, *mut TreeNodePerFileStreams>, bool>;

#[cfg(feature = "torque_base")]
pub type PairSourceIdValueTypePublishDiagnosticsNotification = pair<
    __tree_iterator<
        __value_type<SourceId, PublishDiagnosticsNotification>,
        *mut TreeNodePublishDiagnosticsNotification,
    >,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairNativeModuleCacheKeyValueType = pair<
    __tree_iterator<ValueTypeNativeModule, *mut __tree_node<ValueTypeNativeModule, PairNativeModuleCacheKeyConst>>,
    bool,
>;

#[cfg(feature = "testing")]
pub type PairWasmOpcode =
    pair<__tree_iterator<__value_type<WasmOpcode, MapU32I32Allocator>, *mut TreeNodeI32Map>, bool>;

#[cfg(feature = "v8")]
pub type PairString16ValueTypeDisassemblyCollectorImpl = pair<
    __tree_iterator<
        ValueTypeDisassemblyCollectorImpl,
        *mut __tree_node<ValueTypeDisassemblyCollectorImpl, PairString16ConstDisassemblyCollectorImpl>,
    >,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairString16ValueTypeLocation =
    pair<__tree_iterator<ValueTypeLocation, *mut __tree_node<ValueTypeLocation, PairString16ConstLocation>>, bool>;

#[cfg(feature = "v8")]
pub type PairString16ValueTypeBreakpointInfo =
    pair<__tree_iterator<__value_type<String16, BreakpointInfo>, *mut TreeNodeBreakpointInfo>, bool>;

#[cfg(feature = "v8")]
pub type PairVoidValueTypeHeadAndTail =
    pair<__tree_iterator<__value_type<*mut rt::c_void, HeadAndTail>, *mut TreeNodeHeadAndTailVoid>, bool>;

#[cfg(feature = "torque_base")]
pub type PairTorqueMacroTreeIterator =
    pair<__tree_iterator<pair<*mut TorqueMacro, SourceId>, *mut TreeNodeSourceIdTorqueMacro>, bool>;

pub type PairStringTreeIterator = pair<__tree_iterator<string, *mut __tree_node<string, string>>, bool>;

#[cfg(feature = "v8")]
pub type PairValueNodeTupleTreeIterator =
    pair<__tree_iterator<TupleValueNode, *mut __tree_node<TupleValueNode, TupleValueNode>>, bool>;

#[cfg(feature = "testing")]
pub type PairExpectationTreeIterator =
    pair<__tree_iterator<Expectation, *mut __tree_node<Expectation, Expectation>>, bool>;

#[cfg(feature = "testing")]
pub type PairUntypedFunctionMockerBaseTreeIterator = pair<
    __tree_iterator<
        *mut UntypedFunctionMockerBase,
        *mut __tree_node<*mut UntypedFunctionMockerBase, *mut UntypedFunctionMockerBase>,
    >,
    bool,
>;

pub type PairU8TreeIterator = pair<__tree_iterator<u8, *mut __tree_node_2<u8>>, bool>;

pub type PairU32TreeIterator = pair<__tree_iterator<u32, *mut __tree_node_2<u32>>, bool>;

pub type PairU64TreeIterator = pair<__tree_iterator<u64, *mut __tree_node<u64, u64>>, bool>;

pub type PairUsizeTreeIterator = pair<__tree_iterator<usize, *mut __tree_node<usize, usize>>, bool>;

pub type PairAddressRegion = pair<__tree_iterator<AddressRegion, *mut __tree_node<AddressRegion, AddressRegion>>, bool>;

pub type PairRegionAllocatorRegionTreeIterator = pair<
    __tree_iterator<
        *mut RegionAllocatorRegion,
        *mut __tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>,
    >,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairElementsKindTreeIterator = pair<__tree_iterator<ElementsKind, *mut __tree_node_2<ElementsKind>>, bool>;

#[cfg(feature = "unittests")]
pub type PairNormalPageTreeIterator =
    pair<__tree_iterator<*mut NormalPage, *mut __tree_node<*mut NormalPage, *mut NormalPage>>, bool>;

#[cfg(feature = "unittests")]
pub type PairSmiTreeIterator = pair<__tree_iterator<TaggedSmi, *mut __tree_node<TaggedSmi, TaggedSmi>>, bool>;

#[cfg(feature = "v8")]
pub type PairVariablePtrTreeIterator = pair<
    __tree_iterator<*mut variables::Variable, *mut __tree_node<*mut variables::Variable, *mut variables::Variable>>,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairCodeAssemblerVariableImplTreeIterator = pair<
    __tree_iterator<
        *mut CodeAssemblerVariableImpl,
        *mut __tree_node<*mut CodeAssemblerVariableImpl, *mut CodeAssemblerVariableImpl>,
    >,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairInstructionOperandTreeIterator =
    pair<__tree_iterator<InstructionOperand, *mut __tree_node<InstructionOperand, InstructionOperand>>, bool>;

#[cfg(feature = "v8")]
pub type PairJSInliningHeuristicCandidateTreeIterator = pair<
    __tree_iterator<
        JSInliningHeuristicCandidate,
        *mut __tree_node<JSInliningHeuristicCandidate, JSInliningHeuristicCandidate>,
    >,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairLiveRange = pair<
    __tree_iterator<*mut LiveRange, *mut __tree_node<*mut LiveRange, *mut LiveRange>>,
    __tree_iterator<*mut LiveRange, *mut __tree_node<*mut LiveRange, *mut LiveRange>>,
>;

#[cfg(feature = "v8")]
pub type PairNodeTreeIterator = pair<__tree_iterator<*mut Node, *mut __tree_node<*mut Node, *mut Node>>, bool>;

#[cfg(feature = "v8")]
pub type PairRpoNumberTreeIterator = pair<__tree_iterator<RpoNumber, *mut __tree_node_2<RpoNumber>>, bool>;

#[cfg(feature = "v8")]
pub type PairOpIndexTreeIterator = pair<__tree_iterator<OpIndex, *mut __tree_node_2<OpIndex>>, bool>;

#[cfg(feature = "v8")]
pub type PairBasicBlockTreeIterator =
    pair<__tree_iterator<*mut BasicBlock, *mut __tree_node<*mut BasicBlock, *mut BasicBlock>>, bool>;

#[cfg(feature = "v8")]
pub type PairInlinedAllocationTreeIterator = pair<
    __tree_iterator<*mut InlinedAllocation, *mut __tree_node<*mut InlinedAllocation, *mut InlinedAllocation>>,
    bool,
>;

#[cfg(feature = "v8")]
pub type PairPropertyKeyTreeIterator =
    pair<__tree_iterator<PropertyKey, *mut __tree_node<PropertyKey, PropertyKey>>, bool>;

#[cfg(feature = "v8")]
pub type PairValueNodeTreeIterator =
    pair<__tree_iterator<*mut ValueNode, *mut __tree_node<*mut ValueNode, *mut ValueNode>>, bool>;

#[cfg(feature = "unittests")]
pub type PairNodeTreeIterator_2 = pair<
    __tree_iterator<*mut regexp_nodes::Node, *mut __tree_node<*mut regexp_nodes::Node, *mut regexp_nodes::Node>>,
    bool,
>;

#[cfg(feature = "torque_base")]
pub type PairCppIncludeTreeIterator = pair<__tree_iterator<CppInclude, *mut __tree_node<CppInclude, CppInclude>>, bool>;

#[cfg(feature = "torque_base")]
pub type PairSourceIdTreeIterator = pair<__tree_iterator<SourceId, *mut __tree_node_2<SourceId>>, bool>;

#[cfg(feature = "v8")]
pub type PairString16TreeIterator = pair<__tree_iterator<String16, *mut __tree_node<String16, String16>>, bool>;

pub type PairVoidTreeIterator =
    pair<__tree_iterator<*mut rt::c_void, *mut __tree_node<*mut rt::c_void, *mut rt::c_void>>, bool>;

#[cfg(feature = "redline")]
pub type PairBuilderSlotWrapIter =
    pair<__wrap_iter<*mut pair<BuilderSlot, *mut Statement>>, __wrap_iter<*mut pair<BuilderSlot, *mut Statement>>>;

pub type PairUsizePairWrapIter = pair<__wrap_iter<*mut pair<usize, i32>>, __wrap_iter<*mut pair<usize, i32>>>;

#[cfg(feature = "v8")]
pub type PairPooledVirtualMemory =
    pair<move_iterator<__wrap_iter<*mut PooledVirtualMemory>>, move_iterator<__wrap_iter<*mut PooledVirtualMemory>>>;

#[cfg(feature = "v8")]
pub type PairPooledPage =
    pair<move_iterator<__wrap_iter<*mut PooledPage>>, move_iterator<__wrap_iter<*mut PooledPage>>>;

#[cfg(feature = "v8")]
pub type PairDeserializationUnitPtr =
    pair<move_iterator<__wrap_iter<*mut DeserializationUnit>>, move_iterator<__wrap_iter<*mut DeserializationUnit>>>;

#[cfg(feature = "v8")]
pub type PairUnpublishedWasmCode =
    pair<move_iterator<__wrap_iter<*mut UnpublishedWasmCode>>, move_iterator<__wrap_iter<*mut UnpublishedWasmCode>>>;

#[cfg(feature = "torque_base")]
pub type PairUsizePairPtr = pair<*mut *mut pair<pair<usize, *mut Symbol>, SetItem>, bool>;

#[cfg(feature = "v8")]
pub type PairPendingAssessment =
    pair<*mut *mut pair<*const PendingAssessment, i32>, *mut *mut pair<*const PendingAssessment, i32>>;

pub type PairI32Pair_2 = pair<*mut pair<i32, usize>, *mut pair<i32, usize>>;

#[cfg(feature = "v8")]
pub type PairI32Pair_3 = pair<*mut pair<i32, *mut maglev_ir::Node>, *mut pair<i32, *mut maglev_ir::Node>>;

#[cfg(feature = "v8")]
pub type PairI32PairPtr = pair<*mut *mut pair<i32, V8StackTraceId>, *mut *mut pair<i32, V8StackTraceId>>;

#[cfg(feature = "redline")]
pub type PairBuilderSlot = pair<*mut pair<BuilderSlot, *mut Statement>, *mut pair<BuilderSlot, *mut Statement>>;

#[cfg(feature = "v8")]
pub type PairValueNodePair = pair<*mut pair<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>, bool>;

pub type PairUsizePair_2 = pair<*mut pair<usize, i32>, *mut pair<usize, i32>>;

pub type PairUsizePairPtr_2 = pair<*mut *mut pair<usize, usize>, *mut *mut pair<usize, usize>>;

#[cfg(feature = "v8")]
pub type PairInstanceType = pair<pair<InstanceType, InstanceType>, pair<u32, u32>>;

#[cfg(feature = "v8")]
pub type PairInstanceTypePtr = pair<*mut pair<InstanceType, MapRef>, *mut pair<InstanceType, MapRef>>;

#[cfg(feature = "v8")]
pub type PairStringTagged = pair<*mut *mut pair<Tagged<String>, i32>, *mut *mut pair<Tagged<String>, i32>>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type PairFnPair_2 = pair<
    *mut pair<Option<unsafe fn(*mut v8_isolate::Isolate, *mut EmbedderGraph, *mut rt::c_void)>, *mut rt::c_void>,
    *mut pair<Option<unsafe fn(*mut v8_isolate::Isolate, *mut EmbedderGraph, *mut rt::c_void)>, *mut rt::c_void>,
>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type PairFnPtr = pair<
    *mut *mut pair<Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void>,
    *mut *mut pair<Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void>,
>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type PairFnPair_3 = pair<
    *mut pair<Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void>,
    *mut pair<Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void>,
>;

pub type PairStringPtr = pair<reverse_iterator<__wrap_iter<*mut string>>, reverse_iterator<__wrap_iter<*mut string>>>;

#[cfg(feature = "v8")]
pub type PairI32PairReverseIterator = pair<
    reverse_iterator<*mut pair<i32, *mut maglev_ir::Node>>,
    reverse_iterator<*mut pair<i32, *mut maglev_ir::Node>>,
>;

#[cfg(feature = "redline")]
pub type PairBuilderSlotReverseIterator = pair<
    reverse_iterator<*mut pair<BuilderSlot, *mut Statement>>,
    reverse_iterator<*mut pair<BuilderSlot, *mut Statement>>,
>;

pub type PairUsizePairReverseIterator =
    pair<reverse_iterator<*mut pair<usize, i32>>, reverse_iterator<*mut pair<usize, i32>>>;

#[cfg(feature = "v8")]
pub type PairTaskRunner = pair<shared_ptr<TaskRunner>, unique_ptr<LogCodesTask, default_delete<LogCodesTask>>>;

pub type PairU8SpanU8 = pair<span<u8, *const u8>, span<u8, *const u8>>;

#[cfg(feature = "unittests")]
pub type PairU8SpanTestObject = pair<span<u8, *const u8>, unique_ptr<TestObject, default_delete<TestObject>>>;

#[cfg(feature = "v8")]
pub type PairU8SpanDomainDispatcher =
    pair<span<u8, *const u8>, unique_ptr<DomainDispatcher, default_delete<DomainDispatcher>>>;

pub type PairIdleTask = pair<
    *mut *mut unique_ptr<IdleTask, default_delete<IdleTask>>,
    *mut *mut unique_ptr<IdleTask, default_delete<IdleTask>>,
>;

#[cfg(feature = "shell")]
pub type PairSerializationData = pair<
    *mut unique_ptr<SerializationData, default_delete<SerializationData>>,
    *mut unique_ptr<SerializationData, default_delete<SerializationData>>,
>;

pub type PairTaskPtr =
    pair<*mut *mut unique_ptr<Task, default_delete<Task>>, *mut *mut unique_ptr<Task, default_delete<Task>>>;

pub type PairTaskUniquePtr =
    pair<*mut unique_ptr<Task, default_delete<Task>>, *mut unique_ptr<Task, default_delete<Task>>>;

pub type PairTask = pair<unique_ptr<Task, default_delete<Task>>, TimeTicks>;

#[cfg(feature = "v8")]
pub type PairBackingStore = pair<unique_ptr<BackingStore, default_delete<BackingStore>>, optional<MessageTemplate>>;

impl<T: Copy, _T2: Copy> pair<unique_ptr<T, default_delete<T>>, _T2> {
    #[inline]
    pub unsafe fn destroy_5(this: *mut Self)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        unique_ptr::<T, default_delete<T>>::destroy_2::<()>(&raw mut (*this).first);
    }
}

#[cfg(feature = "v8")]
pub type PairCpuProfile = pair<
    *mut unique_ptr<CpuProfile, default_delete<CpuProfile>>,
    *mut unique_ptr<CpuProfile, default_delete<CpuProfile>>,
>;

#[cfg(feature = "v8")]
pub type PairHeapSnapshot = pair<
    *mut unique_ptr<HeapSnapshot, default_delete<HeapSnapshot>>,
    *mut unique_ptr<HeapSnapshot, default_delete<HeapSnapshot>>,
>;

#[cfg(feature = "v8")]
pub type PairTurbofanCompilationJobUniquePtr = pair<
    *mut *mut unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>,
    *mut *mut unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>,
>;

#[cfg(feature = "unittests")]
pub type PairMaglevCompilationInfo =
    pair<unique_ptr<MaglevCompilationInfo, default_delete<MaglevCompilationInfo>>, *mut Graph>;

#[cfg(feature = "v8")]
pub type PairDelayedEventBase = pair<
    *mut *mut unique_ptr<DelayedEventBase, default_delete<DelayedEventBase>>,
    *mut *mut unique_ptr<DelayedEventBase, default_delete<DelayedEventBase>>,
>;

#[cfg(feature = "v8")]
pub type PairCompilationEventCallback = pair<
    *mut unique_ptr<CompilationEventCallback, default_delete<CompilationEventCallback>>,
    *mut unique_ptr<CompilationEventCallback, default_delete<CompilationEventCallback>>,
>;

#[cfg(feature = "v8")]
pub type PairWasmCodePtr = pair<*mut unique_ptr<WasmCode, default_delete<WasmCode>>, bool>;

#[cfg(feature = "v8")]
pub type PairV8ConsoleMessage = pair<
    *mut *mut unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>,
    *mut *mut unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>,
>;

#[cfg(feature = "v8")]
pub type PairV8InspectorSessionInspectable = pair<
    *mut unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>,
    *mut unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>,
>;

pub type PairI32Vector = pair<vector<i32, allocator<i32>>, vector<i32, allocator<i32>>>;

#[cfg(feature = "redline")]
pub type PairArgSpec =
    pair<*mut *mut vector<ArgSpec, allocator<ArgSpec>>, *mut *mut vector<ArgSpec, allocator<ArgSpec>>>;

pub type PairI8Vector = pair<vector<i8, allocator<i8>>, vector<i32, allocator<i32>>>;

pub type PairUsizeVector = pair<*mut vector<usize, allocator<usize>>, bool>;

#[cfg(feature = "v8")]
pub type PairDeserializationUnitVector = pair<
    *mut *mut vector<DeserializationUnit, allocator<DeserializationUnit>>,
    *mut *mut vector<DeserializationUnit, allocator<DeserializationUnit>>,
>;

#[cfg(feature = "v8")]
pub type PairWasmCodeVector =
    pair<vector<*mut WasmCode, allocator<*mut WasmCode>>, vector<WellKnownImport, allocator<WellKnownImport>>>;

#[cfg(not(feature = "libv8.so"))]
pub type PairFn = pair<Option<unsafe fn(*mut rt::c_void, usize, usize) -> usize>, *mut rt::c_void>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type PairFn_2 =
    pair<Option<unsafe fn(*mut v8_isolate::Isolate, *const Local<Value>, u16, *mut rt::c_void) -> u8>, *mut rt::c_void>;

#[cfg(feature = "shell")]
pub type PairIsolateConstFunction = pair<*mut v8_isolate::Isolate, pair<Global<Function>, Global<Context>>>;

#[cfg(feature = "v8")]
pub type PairBasePageConst =
    pair<*mut base_page::BasePage, unique_ptr<UnorderedSetHeapObject, default_delete<UnorderedSetHeapObject>>>;

#[cfg(feature = "v8")]
pub type PairSourceTextModule = pair<
    *mut *mut Handle<
        InState2<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }, { ModuleStatus::Evaluated as i32 }>,
    >,
    *mut *mut Handle<
        InState2<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }, { ModuleStatus::Evaluated as i32 }>,
    >,
>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type PairIsolatePtrPooledVirtualMemory =
    pair<*mut Isolate, vector<PooledVirtualMemory, allocator<PooledVirtualMemory>>>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type PairIsolatePtrPooledPage = pair<*mut Isolate, vector<PooledPage, allocator<PooledPage>>>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type PairIsolateConstIsolateInfo = pair<*mut Isolate, unique_ptr<IsolateInfo, default_delete<IsolateInfo>>>;

#[cfg(feature = "v8")]
pub type PairLabelConst = pair<*mut Label, vector<i32, allocator<i32>>>;

#[cfg(feature = "v8")]
pub type PairMutablePage = pair<*mut MutablePage, unique_ptr<TypedSlots, default_delete<TypedSlots>>>;

#[cfg(feature = "v8")]
pub type PairSamplingHeapProfilerSampleConst = pair<
    *mut SamplingHeapProfilerSample,
    unique_ptr<SamplingHeapProfilerSample, default_delete<SamplingHeapProfilerSample>>,
>;

#[cfg(feature = "v8")]
pub type PairSegmentedTableSegment =
    pair<SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>, FreelistHead<CppHeapPointerTableEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type PairSegmentedTableSegment_2 = pair<
    SegmentedTableSegment<ExternalPointerTableEntry, 536870912>,
    FreelistHead<ExternalPointerTableEntry, 536870912>,
>;

#[cfg(feature = "v8")]
pub type PairSegmentedTableSegment_3 =
    pair<SegmentedTableSegment<JSDispatchEntry, 536870912>, FreelistHead<JSDispatchEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type PairSegmentedTableSegment_4 =
    pair<SegmentedTableSegment<TrustedPointerTableEntry, 67108864>, FreelistHead<TrustedPointerTableEntry, 67108864>>;

#[cfg(feature = "v8")]
pub type PairSegmentedTableSegment_5 = pair<
    SegmentedTableSegment<WasmCodePointerTableEntry, 134217728>,
    FreelistHead<WasmCodePointerTableEntry, 134217728>,
>;

#[cfg(feature = "builtins")]
pub type PairObject = pair<TNode<Object>, CodeAssemblerCheckedNode<Object, true>>;

#[cfg(feature = "v8")]
pub type PairMaybeObject = pair<
    TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
>;

#[cfg(feature = "unittests")]
pub type PairVirtualMemory =
    pair<VirtualMemory, unique_ptr<BoundedPageAllocator, default_delete<BoundedPageAllocator>>>;

#[cfg(feature = "v8")]
pub type PairCodeAssemblerVariableImplConst =
    pair<*mut CodeAssemblerVariableImpl, vector<*mut Node, allocator<*mut Node>>>;

#[cfg(feature = "unittests")]
pub type PairSnapshotData = pair<
    *mut *mut SnapshotTableSnapshotData<bool, TestBodyKeyData>,
    *mut *mut SnapshotTableSnapshotData<bool, TestBodyKeyData>,
>;

#[cfg(feature = "unittests")]
pub type PairSnapshotData_2 = pair<
    *mut *mut SnapshotTableSnapshotData<i32, SnapshotTableTestKeyDataTestTestBodyData>,
    *mut *mut SnapshotTableSnapshotData<i32, SnapshotTableTestKeyDataTestTestBodyData>,
>;

#[cfg(feature = "v8")]
pub type PairSnapshotData_3 =
    pair<*mut *mut SnapshotTableSnapshotData<OpIndex, KeyData>, *mut *mut SnapshotTableSnapshotData<OpIndex, KeyData>>;

#[cfg(feature = "v8")]
pub type PairSnapshotData_4 = pair<
    *mut *mut SnapshotTableSnapshotData<OpIndex, VariableData>,
    *mut *mut SnapshotTableSnapshotData<OpIndex, VariableData>,
>;

#[cfg(feature = "v8")]
pub type PairSnapshotData_5 = pair<
    *mut *mut SnapshotTableSnapshotData<OpIndex, wasm_load_elimination_reducer::KeyData>,
    *mut *mut SnapshotTableSnapshotData<OpIndex, wasm_load_elimination_reducer::KeyData>,
>;

#[cfg(feature = "v8")]
pub type PairSnapshotData_6 = pair<
    *mut *mut SnapshotTableSnapshotData<StoreObservability, MaybeRedundantStoresKeyData>,
    *mut *mut SnapshotTableSnapshotData<StoreObservability, MaybeRedundantStoresKeyData>,
>;

#[cfg(feature = "v8")]
pub type PairSnapshotData_7 = pair<
    *mut *mut SnapshotTableSnapshotData<*mut ValueNode, ObjectField>,
    *mut *mut SnapshotTableSnapshotData<*mut ValueNode, ObjectField>,
>;

#[cfg(feature = "unittests")]
pub type PairBoolSnapshotTableEntry =
    pair<*mut *mut SnapshotTableEntry<bool, TestBodyKeyData>, *mut *mut SnapshotTableEntry<bool, TestBodyKeyData>>;

#[cfg(feature = "unittests")]
pub type PairI32SnapshotTableEntry = pair<
    *mut *mut SnapshotTableEntry<i32, SnapshotTableTestKeyDataTestTestBodyData>,
    *mut *mut SnapshotTableEntry<i32, SnapshotTableTestKeyDataTestTestBodyData>,
>;

#[cfg(feature = "v8")]
pub type PairOpIndexSnapshotTableEntry =
    pair<*mut *mut SnapshotTableEntry<OpIndex, KeyData>, *mut *mut SnapshotTableEntry<OpIndex, KeyData>>;

#[cfg(feature = "v8")]
pub type PairOpIndexSnapshotTableEntry_2 =
    pair<*mut *mut SnapshotTableEntry<OpIndex, VariableData>, *mut *mut SnapshotTableEntry<OpIndex, VariableData>>;

#[cfg(feature = "v8")]
pub type PairOpIndexSnapshotTableEntry_3 = pair<
    *mut *mut SnapshotTableEntry<OpIndex, wasm_load_elimination_reducer::KeyData>,
    *mut *mut SnapshotTableEntry<OpIndex, wasm_load_elimination_reducer::KeyData>,
>;

#[cfg(feature = "v8")]
pub type PairStoreObservability = pair<
    *mut *mut SnapshotTableEntry<StoreObservability, MaybeRedundantStoresKeyData>,
    *mut *mut SnapshotTableEntry<StoreObservability, MaybeRedundantStoresKeyData>,
>;

#[cfg(feature = "v8")]
pub type PairValueNodeSnapshotTableEntry = pair<
    *mut *mut SnapshotTableEntry<*mut ValueNode, ObjectField>,
    *mut *mut SnapshotTableEntry<*mut ValueNode, ObjectField>,
>;

#[cfg(feature = "v8")]
pub type PairBasicBlock = pair<*mut BasicBlock, *mut ZoneVector<pair<*mut Phi, Key>>>;

pub type PairKnaMapIterator = pair<KnaMapIterator<i32, i32, 4>, bool>;

#[cfg(feature = "v8")]
pub type PairKnaMapIterator_2 = pair<KnaMapIterator<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>, bool>;

#[cfg(feature = "v8")]
pub type PairPropertyKey = pair<PropertyKey, KnaMap<*mut ValueNode, *mut ValueNode, 8, 9>>;

#[cfg(feature = "v8")]
pub type PairSubgraphBaseVariable = pair<
    *const *mut SubgraphBaseVariable<MaglevSubGraphBuilder, MaglevGraphBuilder>,
    *const *mut SubgraphBaseVariable<MaglevSubGraphBuilder, MaglevGraphBuilder>,
>;

#[cfg(feature = "torque_base")]
pub type PairInstanceTypeTree =
    pair<*mut InstanceTypeTree, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>;

#[cfg(feature = "v8")]
pub type PairAsyncCompileJobConst =
    pair<*mut AsyncCompileJob, unique_ptr<AsyncCompileJob, default_delete<AsyncCompileJob>>>;

#[cfg(feature = "v8")]
pub type PairNativeModulePtr = pair<*mut NativeModule, unique_ptr<NativeModuleInfo, default_delete<NativeModuleInfo>>>;

#[cfg(feature = "v8")]
pub type PairNativeModuleConstWeakScriptHandle =
    pair<*mut NativeModule, vector<WeakScriptHandle, allocator<WeakScriptHandle>>>;

#[cfg(feature = "v8")]
pub type PairNativeModuleConstWasmCode = pair<*mut NativeModule, vector<*mut WasmCode, allocator<*mut WasmCode>>>;

#[cfg(feature = "v8")]
pub type PairWasmCode =
    pair<*mut WasmCode, unique_ptr<LiftoffFrameDescriptionForDeopt, default_delete<LiftoffFrameDescriptionForDeopt>>>;

#[cfg(feature = "v8")]
pub type PairDefaultForegroundTaskRunnerNestability =
    pair<DefaultForegroundTaskRunnerNestability, unique_ptr<Task, default_delete<Task>>>;

#[cfg(feature = "v8")]
pub type PairString16 = pair<String16, unique_ptr<DictionaryValue, default_delete<DictionaryValue>>>;

impl<_T1: Copy, _T2: Copy, T: Copy, const N: u32> Destroy<T, (), (), 0, 0, N> for pair<_T1, _T2>
where
    _T2: Destroy<T, (), (), 0, 0, N>,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { pair::<_T1, _T2>::destroy::<T, N>(this) }
}

impl<_T2: Copy> pair<string, _T2> {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self
    where
        _T2: NewWithZone<*const _T2, (), false, (), (), false>,
    {
        Self {
            first: string::new_copy(&raw const (*other).first),
            second: <_T2 as NewWithZone<*const _T2, (), false, (), (), false>>::new(&raw const (*other).second),
        }
    }

    #[inline]
    pub unsafe fn new_move_string_pair_2(other: *mut Self) -> Self {
        Self { first: string::new_copy(&raw const (*other).first), second: (*other).second }
    }

    #[inline]
    pub unsafe fn new_move_string_pair(other: *mut Self) -> Self
    where
        _T2: NewWithZone<*mut _T2, (), false, (), (), false>,
    {
        Self {
            first: string::new_copy(&raw const (*other).first),
            second: <_T2 as NewWithZone<*mut _T2, (), false, (), (), false>>::new(&raw mut (*other).second),
        }
    }

    #[inline]
    pub unsafe fn with_t1_string(__t1: *const string, __t2: *const _T2) -> Self {
        Self { first: string::new_copy(__t1), second: *__t2 }
    }

    #[inline]
    pub unsafe fn with_u1_move(__u1: *const i8, __u2: *mut _T2) -> Self {
        Self { first: string::with_s(__u1, rt::zeroed!(allocator<i8>)), second: *__u2 }
    }

    #[inline]
    pub unsafe fn with_u1_i8_array_ref<const N: usize>(__u1: *const [i8; N], __u2: *mut _T2) -> Self {
        Self { first: string::with_s(__u1 as *const i8, rt::zeroed!(allocator<i8>)), second: *__u2 }
    }

    #[inline]
    pub unsafe fn from_pair_string(__p: *mut Self) -> Self
    where
        _T2: NewWithZone<*mut _T2, (), false, (), (), false>,
    {
        Self {
            first: string::new_move(&raw mut (*__p).first),
            second: <_T2 as NewWithZone<*mut _T2, (), false, (), (), false>>::new(&raw mut (*__p).second),
        }
    }

    #[inline]
    pub unsafe fn from_pair_string_2(__p: *mut Self) -> Self {
        Self { first: string::new_move(&raw mut (*__p).first), second: (*__p).second }
    }

    #[inline]
    pub unsafe fn construct_with_pc_string_tuple(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1<*const string>,
        __second_args: tuple_0,
    ) where
        _T2: lazy_instance::Construct,
    {
        Self::construct_with_piecewise_construct_t_string_tuple(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        );
    }

    #[inline]
    pub unsafe fn with_pc_tuple_5<T: Copy, _Args10: Copy>(
        __pc: piecewise_construct_t,
        mut __first_args: T,
        __second_args: tuple_0,
    ) -> Self
    where
        string: NewWithZone<_Args10, (), false, (), (), false>,
        *mut T: Get<_Args10>,
        _T2: v8_maybe::New,
    {
        Self::with_piecewise_construct_t_tuple_6::<T, _Args10>(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn construct_with_pc_string_tuple_2(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1<*const string>,
        __second_args: tuple_0,
    ) where
        _T2: Construct,
    {
        Self::construct_with_piecewise_construct_t_string_tuple_2(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        );
    }

    #[inline]
    pub unsafe fn assign_string(this: *mut Self, __p: *const Self) -> *mut Self
    where
        _T2: v8_maybe::AssignMove<*const _T2, (), (), ()>,
    {
        string::assign_str_str_2(&raw mut (*this).first, &raw const (*__p).first);
        <_T2 as v8_maybe::AssignMove<*const _T2, (), (), ()>>::assign_move(
            &raw mut (*this).second,
            &raw const (*__p).second,
        );
        this
    }

    #[inline]
    pub unsafe fn construct_with_piecewise_construct_t_string_tuple(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1<*const string>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) where
        _T2: lazy_instance::Construct,
    {
        (*this).first = string::new_copy(get_mut_tuple_ref_2::<string>(__first_args));
        <_T2 as lazy_instance::Construct>::construct(&raw mut (*this).second);
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_tuple_6<T: Copy, _Args10: Copy>(
        p1: piecewise_construct_t,
        __first_args: *mut T,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self
    where
        string: NewWithZone<_Args10, (), false, (), (), false>,
        *mut T: Get<_Args10>,
        _T2: v8_maybe::New,
    {
        Self {
            first: <string as NewWithZone<_Args10, (), false, (), (), false>>::new(<*mut T as Get<_Args10>>::get(
                __first_args,
            )),
            second: <_T2 as v8_maybe::New>::new(),
        }
    }

    #[inline]
    pub unsafe fn construct_with_piecewise_construct_t_string_tuple_2(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1<*const string>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) where
        _T2: Construct,
    {
        (*this).first = string::new_copy(get_mut_tuple_ref_2::<string>(__first_args));
        (*this).second = rt::zeroed::<_T2>();
        <_T2 as Construct>::construct(&raw mut (*this).second);
    }
}

impl pair<string, string> {
    #[inline]
    pub unsafe fn new_copy_string(other: *const Self) -> Self {
        Self {
            first: string::new_copy(&raw const (*other).first),
            second: string::new_copy(&raw const (*other).second),
        }
    }

    #[inline]
    pub unsafe fn with_u1_i8_array_i8<const N: usize, const M: usize>(
        __u1: *const [i8; N],
        __u2: *const [i8; M],
    ) -> Self {
        Self {
            first: string::with_s(__u1 as *const i8, rt::zeroed!(allocator<i8>)),
            second: string::with_s(__u2 as *const i8, rt::zeroed!(allocator<i8>)),
        }
    }

    #[inline]
    pub unsafe fn with_u1_i8_array_i8_2<const N: usize, const M: usize>(
        __u1: *const [i8; N],
        __u2: *const [i8; M],
    ) -> Self {
        Self {
            first: string::with_s(__u1 as *const i8, rt::zeroed!(allocator<i8>)),
            second: string::with_s(__u2 as *const i8, rt::zeroed!(allocator<i8>)),
        }
    }

    #[inline]
    pub unsafe fn with_u1_i8_array_str<const N: usize>(__u1: *const [i8; N], __u2: *mut *const i8) -> Self {
        Self {
            first: string::with_s(__u1 as *const i8, rt::zeroed!(allocator<i8>)),
            second: string::with_s(*__u2, rt::zeroed!(allocator<i8>)),
        }
    }

    #[inline]
    pub unsafe fn with_u1_string_i8<T: Copy, const N: usize>(__u1: T, __u2: *const [i8; N]) -> Self
    where
        string: NewWithZone<T, (), false, (), (), false>,
    {
        Self {
            first: <string as NewWithZone<T, (), false, (), (), false>>::new(__u1),
            second: string::with_s(__u2 as *const i8, rt::zeroed!(allocator<i8>)),
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> pair<Global<T>, Global<U>> {
    #[cfg(feature = "shell")]
    #[inline]
    pub unsafe fn construct_move_global_pair_move(this: *mut Self, other: *mut Self) {
        Global::<T>::construct_move(&raw mut (*this).first, &raw mut (*other).first);
        Global::<U>::construct_move(&raw mut (*this).second, &raw mut (*other).second);
    }

    #[cfg(feature = "shell")]
    #[inline]
    pub unsafe fn construct_with_u1_global(this: *mut Self, __u1: *mut Global<T>, __u2: *mut Global<U>) {
        Global::<T>::construct_move(&raw mut (*this).first, __u1);
        Global::<U>::construct_move(&raw mut (*this).second, __u2);
    }
}

impl<T: Copy> pair<*const T, *const i8> {
    #[inline]
    pub unsafe fn new_check_pair_construction() -> Self {
        Self { first: std::ptr::null::<T>(), second: std::ptr::null::<i8>() }
    }
}

impl pair<usize, usize> {
    #[inline]
    pub unsafe fn new_check_pair_construction() -> Self { Self { first: 0, second: 0 } }
}

impl<T: Copy> pair<*mut T, usize> {
    #[inline]
    pub unsafe fn new_ptr() -> Self { Self { first: std::ptr::null_mut::<T>(), second: 0 } }
}

impl<_T1: Copy> pair<_T1, usize> {
    #[inline]
    pub unsafe fn with_u1_i32(__u1: _T1, __u2: i32) -> Self { Self { first: __u1, second: __u2 as usize } }

    #[inline]
    pub unsafe fn with_pc_tuple(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1<*const _T1>,
        __second_args: tuple_0,
    ) -> Self {
        Self::with_piecewise_construct_t_tuple(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_tuple(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1<*const _T1>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: *get_mut_tuple_ref_2::<_T1>(__first_args), second: 0 }
    }
}

impl<T: Copy, _T2: Copy> pair<*const T, _T2> {
    #[inline]
    pub unsafe fn with_u1_move<U: Copy>(__u1: *const U, __u2: _T2) -> Self {
        Self { first: __u1 as *const T, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_7<U: Copy>(__u1: *mut T, __u2: U) -> Self
    where
        _T2: NewWithZone<U, (), false, (), (), false>,
    {
        Self { first: __u1, second: <_T2 as NewWithZone<U, (), false, (), (), false>>::new(__u2) }
    }
}

impl<_T1: Copy, T: Copy> pair<_T1, *mut T> {
    #[inline]
    pub unsafe fn with_u1_ref_mutrtcvoid(__u1: _T1, __u2: *mut *mut rt::c_void) -> Self {
        Self { first: __u1, second: std::ptr::null_mut::<T>() }
    }

    #[inline]
    pub unsafe fn with_pc_tuple(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1<*const _T1>,
        __second_args: tuple_0,
    ) -> Self {
        Self::with_piecewise_construct_t_tuple(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_pc_tuple_2(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1_2<*mut _T1>,
        __second_args: tuple_0,
    ) -> Self {
        Self::with_piecewise_construct_t_tuple_3(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_pc_tuple_6<U: Copy, _Args10: Copy>(
        __pc: piecewise_construct_t,
        mut __first_args: U,
        __second_args: tuple_0,
    ) -> Self
    where
        _T1: NewWithZone<_Args10, (), false, (), (), false>,
        *mut U: Get<_Args10>,
    {
        Self::with_piecewise_construct_t_tuple_7::<U, _Args10>(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn assign_move_pair_move(this: *mut Self, __p: *mut Self) -> *mut Self
    where
        _T1: v8_maybe::AssignMove<*mut _T1, (), (), ()>,
    {
        <_T1 as v8_maybe::AssignMove<*mut _T1, (), (), ()>>::assign_move(&raw mut (*this).first, &raw mut (*__p).first);
        (*this).second = (*__p).second;
        this
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_tuple(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1<*const _T1>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: *get_mut_tuple_ref_2::<_T1>(__first_args), second: std::ptr::null_mut::<T>() }
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_tuple_3(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1_2<*mut _T1>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: *get_mut_tuple_ref_3::<_T1>(__first_args), second: std::ptr::null_mut::<T>() }
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_tuple_7<U: Copy, _Args10: Copy>(
        p1: piecewise_construct_t,
        __first_args: *mut U,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self
    where
        _T1: NewWithZone<_Args10, (), false, (), (), false>,
        *mut U: Get<_Args10>,
    {
        Self {
            first: <_T1 as NewWithZone<_Args10, (), false, (), (), false>>::new(<*mut U as Get<_Args10>>::get(
                __first_args,
            )),
            second: std::ptr::null_mut::<T>(),
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl pair<*const i8, Handle<Object>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with_u1_i8_array_handle<const N: usize, T: Copy>(__u1: *const [i8; N], __u2: Handle<T>) -> Self {
        Self { first: __u1 as *const i8, second: Handle::<Object>::from_handle::<T>(__u2) }
    }
}

impl<T: Copy, U: Copy> pair<*const T, *mut U> {
    #[inline]
    pub unsafe fn with_u1_ptr(__u1: *mut T, __u2: *mut U) -> Self { Self { first: __u1, second: __u2 } }
}

impl<_T2: Copy> pair<u32, _T2> {
    #[inline]
    pub unsafe fn with_u1_i32_i32(__u1: i32, __u2: _T2) -> Self { Self { first: __u1 as u32, second: __u2 } }
}

#[cfg(feature = "v8")]
impl pair<ConstVector<u32>, *mut Tree> {
    #[inline]
    pub unsafe fn with_u1_u32_vector(__u1: Vector<u32>, __u2: *mut Tree) -> Self {
        Self { first: __u1.to_u32_vector(), second: __u2 }
    }
}

impl<_T1: Copy> pair<_T1, u32> {
    #[inline]
    pub unsafe fn with_u1_3(__u1: _T1, __u2: i32) -> Self { Self { first: __u1, second: __u2 as u32 } }

    #[inline]
    pub unsafe fn from_pair_copy(__p: pair<_T1, i32>) -> Self { Self { first: __p.first, second: __p.second as u32 } }

    #[inline]
    pub unsafe fn with_pc_tuple(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1<*const _T1>,
        __second_args: tuple_0,
    ) -> Self {
        Self::with_piecewise_construct_t_tuple(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_pc_tuple_2(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1_2<*mut _T1>,
        __second_args: tuple_0,
    ) -> Self {
        Self::with_piecewise_construct_t_tuple_3(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_tuple(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1<*const _T1>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: *get_mut_tuple_ref_2::<_T1>(__first_args), second: 0 }
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_tuple_3(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1_2<*mut _T1>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: *get_mut_tuple_ref_3::<_T1>(__first_args), second: 0 }
    }
}

#[cfg(feature = "v8")]
impl pair<*const Operation, DemandedBytes> {
    #[inline]
    pub unsafe fn with_u1_demanded_bytes(__u1: *const Simd128ShuffleOp, __u2: DemandedBytes) -> Self {
        Self { first: &raw const (*__u1).base.base.base, second: __u2 }
    }
}

#[cfg(feature = "v8")]
impl<_T1: Copy> pair<_T1, OpIndex> {
    #[inline]
    pub unsafe fn with_u1_any(__u1: _T1, __u2: V<Any>) -> Self { Self { first: __u1, second: __u2.base } }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl pair<string, Handle<Object>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with_u1_string_basic_string<T: Copy>(__u1: *mut string, __u2: *mut Handle<T>) -> Self {
        Self { first: string::new_move(__u1), second: Handle::<Object>::from_handle::<T>(*__u2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl pair<string_view, i32> {
    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn with_u1_i8_array_gen_intl_ops_enum<const N: usize>(
        __u1: *const [i8; N],
        __u2: GenIntlOpsEnum,
    ) -> Self {
        Self { first: string_view::from_s(__u1 as *const i8), second: __u2 as i32 }
    }
}

impl pair<string_view, string_view> {
    #[inline]
    pub unsafe fn with_u1_i8_array_i8<const N: usize, const M: usize>(
        __u1: *const [i8; N],
        __u2: *const [i8; M],
    ) -> Self {
        Self { first: string_view::from_s(__u1 as *const i8), second: string_view::from_s(__u2 as *const i8) }
    }
}

impl<_T2: Copy> pair<usize, _T2> {
    #[inline]
    pub unsafe fn with_u1_i32_i32(__u1: i32, __u2: _T2) -> Self { Self { first: __u1 as usize, second: __u2 } }
}

impl<_T1: Copy> pair<_T1, *const i8> {
    #[inline]
    pub unsafe fn with_u1_i8<const N: usize>(__u1: _T1, __u2: *const [i8; N]) -> Self {
        Self { first: __u1, second: __u2 as *const i8 }
    }
}

#[cfg(feature = "v8")]
impl pair<ParallelWorkItem, *mut MutablePage> {
    #[inline]
    pub unsafe fn with_u1_parallel_work_item<T: Copy>(__u1: ParallelWorkItem, __u2: *mut T) -> Self {
        Self { first: __u1, second: __u2 as *mut MutablePage }
    }
}

#[cfg(feature = "v8")]
impl pair<*mut ZoneObject, *mut AstNodeSourceRanges> {
    #[inline]
    pub unsafe fn with_u1_ptr_ref<T: Copy, U: Copy>(__u1: *mut T, __u2: *mut U) -> Self {
        Self { first: __u1 as *mut ZoneObject, second: __u2 as *mut AstNodeSourceRanges }
    }
}

#[cfg(feature = "v8")]
impl<_T2: Copy> pair<OpIndex, _T2> {
    #[inline]
    pub unsafe fn with_u1_7<T: Copy>(__u1: V<T>, __u2: _T2) -> Self { Self { first: __u1.base, second: __u2 } }
}

impl<_T1: Copy> pair<_T1, _T1> {
    #[inline]
    pub unsafe fn with_u1_6(__u1: *mut _T1, __u2: *mut _T1) -> Self { Self { first: *__u1, second: *__u2 } }

    #[inline]
    pub unsafe fn from_pair_4<_U1: Copy>(__p: pair<_U1, _U1>) -> Self
    where
        _T1: New<_U1>,
    {
        Self { first: <_T1 as New<_U1>>::new(__p.first), second: <_T1 as New<_U1>>::new(__p.second) }
    }
}

#[cfg(feature = "v8")]
impl pair<V<Word64>, V<Word64>> {
    #[inline]
    pub unsafe fn with_u1_word64<T: Copy, U: Copy>(
        __u1: *mut ScopedVar<Word64, T>,
        __u2: *mut ScopedVar<Word64, T>,
    ) -> Self {
        Self {
            first: Var::<Word64, T>::to_word64_v::<
                EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >(__u1 as *const Var<Word64, T>),
            second: Var::<Word64, T>::to_word64_v::<
                EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >(__u2 as *const Var<Word64, T>),
        }
    }
}

#[cfg(feature = "v8")]
impl pair<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>> {
    #[inline]
    pub unsafe fn with_u1_abort(__u1: *mut Abort, __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_allocate_elements_array(
        __u1: *mut AllocateElementsArray,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_allocation_block(
        __u1: *mut AllocationBlock,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_arguments_elements(
        __u1: *mut ArgumentsElements,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_arguments_length(
        __u1: *mut ArgumentsLength,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_assert_int32(
        __u1: *mut AssertInt32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_assert_peeled(
        __u1: *mut AssertPeeled,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_assert_range_float64(
        __u1: *mut AssertRangeFloat64,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_assert_range_int32(
        __u1: *mut AssertRangeInt32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_assume_map(
        __u1: *mut AssumeMap,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_assume_type(
        __u1: *mut AssumeType,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_bigint_binary_operation(
        __u1: *mut BigIntBinaryOperation,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_bigint_compare(
        __u1: *mut BigIntCompare,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_bigint_negate(
        __u1: *mut BigIntNegate,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_branch_if_float64_compare(
        __u1: *mut BranchIfFloat64Compare,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_branch_if_float64_is_hole(
        __u1: *mut BranchIfFloat64IsHole,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_branch_if_float64_is_undefined_or_hole(
        __u1: *mut BranchIfFloat64IsUndefinedOrHole,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_branch_if_float64_to_boolean_true(
        __u1: *mut BranchIfFloat64ToBooleanTrue,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_branch_if_holey_float64_to_boolean_true(
        __u1: *mut BranchIfHoleyFloat64ToBooleanTrue,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_branch_if_int32_bitwise_and_non_zero(
        __u1: *mut BranchIfInt32BitwiseAndNonZero,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_branch_if_int32_compare(
        __u1: *mut BranchIfInt32Compare,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_branch_if_int32_to_boolean_true(
        __u1: *mut BranchIfInt32ToBooleanTrue,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_branch_if_int_ptr_to_boolean_true(
        __u1: *mut BranchIfIntPtrToBooleanTrue,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_branch_if_js_receiver(
        __u1: *mut BranchIfJSReceiver,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_branch_if_reference_equal(
        __u1: *mut BranchIfReferenceEqual,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_branch_if_root_constant(
        __u1: *mut BranchIfRootConstant,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_branch_if_smi(
        __u1: *mut BranchIfSmi,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_branch_if_to_boolean_true(
        __u1: *mut BranchIfToBooleanTrue,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_branch_if_typed_array_bounds(
        __u1: *mut BranchIfTypedArrayBounds,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_branch_if_uint32_compare(
        __u1: *mut BranchIfUint32Compare,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_branch_if_undefined_or_null(
        __u1: *mut BranchIfUndefinedOrNull,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_branch_if_undetectable(
        __u1: *mut BranchIfUndetectable,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_builtin_string_from_char_code(
        __u1: *mut BuiltinStringFromCharCode,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_builtin_string_prototype_char_code_or_code_point_at(
        __u1: *mut BuiltinStringPrototypeCharCodeOrCodePointAt,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_call(
        __u1: *mut maglev_ir::Call,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_call_builtin(
        __u1: *mut CallBuiltin,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_call_forward_varargs(
        __u1: *mut CallForwardVarargs,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_call_known_api_function(
        __u1: *mut CallKnownApiFunction,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_call_known_builtin(
        __u1: *mut CallKnownBuiltin,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_call_known_js_function(
        __u1: *mut CallKnownJSFunction,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_call_runtime(
        __u1: *mut CallRuntime,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_call_self(
        __u1: *mut CallSelf,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_call_with_array_like(
        __u1: *mut CallWithArrayLike,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_call_with_spread(
        __u1: *mut CallWithSpread,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_change_float64_to_holey_float64(
        __u1: *mut ChangeFloat64ToHoleyFloat64,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_change_int32_to_float64(
        __u1: *mut ChangeInt32ToFloat64,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_change_int32_to_holey_float64(
        __u1: *mut ChangeInt32ToHoleyFloat64,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_change_int_ptr_to_float64(
        __u1: *mut ChangeIntPtrToFloat64,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_change_uint32_to_float64(
        __u1: *mut ChangeUint32ToFloat64,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_change_uint32_to_holey_float64(
        __u1: *mut ChangeUint32ToHoleyFloat64,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_cache_indices_not_cleared(
        __u1: *mut CheckCacheIndicesNotCleared,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_construct_result(
        __u1: *mut CheckConstructResult,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_derived_construct_result(
        __u1: *mut CheckDerivedConstructResult,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_detectable_callable(
        __u1: *mut CheckDetectableCallable,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_dynamic_value(
        __u1: *mut CheckDynamicValue,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_float64_is_smi(
        __u1: *mut CheckFloat64IsSmi,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_float64_same_value(
        __u1: *mut CheckFloat64SameValue,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_heap_object(
        __u1: *mut CheckHeapObject,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_holey_float64_is_smi(
        __u1: *mut CheckHoleyFloat64IsSmi,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_holey_float64_not_hole_or_undefined(
        __u1: *mut CheckHoleyFloat64NotHoleOrUndefined,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_homomorphic_map(
        __u1: *mut CheckHomomorphicMap,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_instance_type(
        __u1: *mut CheckInstanceType,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_int32_condition(
        __u1: *mut CheckInt32Condition,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_int32_is_smi(
        __u1: *mut CheckInt32IsSmi,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_int_ptr_is_smi(
        __u1: *mut CheckIntPtrIsSmi,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_js_data_view_bounds(
        __u1: *mut CheckJSDataViewBounds,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_js_receiver_or_null_or_undefined(
        __u1: *mut CheckJSReceiverOrNullOrUndefined,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_maglev_type(
        __u1: *mut CheckMaglevType,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_maps(
        __u1: *mut CheckMaps,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_maps_with_already_loaded_map(
        __u1: *mut CheckMapsWithAlreadyLoadedMap,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_maps_with_migration(
        __u1: *mut CheckMapsWithMigration,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_maps_with_migration_and_deopt(
        __u1: *mut CheckMapsWithMigrationAndDeopt,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_not_hole(
        __u1: *mut CheckNotHole,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_not_undefined(
        __u1: *mut CheckNotUndefined,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_number(
        __u1: *mut CheckNumber,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_smi(
        __u1: *mut CheckSmi,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_string(
        __u1: *mut CheckString,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_string_or_oddball(
        __u1: *mut CheckStringOrOddball,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_string_or_string_wrapper(
        __u1: *mut CheckStringOrStringWrapper,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_symbol(
        __u1: *mut CheckSymbol,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_typed_array_bounds(
        __u1: *mut CheckTypedArrayBounds,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_typed_array_valid(
        __u1: *mut CheckTypedArrayValid,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_uint32_is_smi(
        __u1: *mut CheckUint32IsSmi,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_value(
        __u1: *mut CheckValue,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_value_equals_int32(
        __u1: *mut CheckValueEqualsInt32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_check_value_equals_string(
        __u1: *mut CheckValueEqualsString,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_checked_float64_to_int32(
        __u1: *mut CheckedFloat64ToInt32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_checked_float64_to_smi_sized_int32(
        __u1: *mut CheckedFloat64ToSmiSizedInt32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_checked_float64_to_uint32(
        __u1: *mut CheckedFloat64ToUint32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_checked_holey_float64_to_float64(
        __u1: *mut CheckedHoleyFloat64ToFloat64,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_checked_holey_float64_to_int32(
        __u1: *mut CheckedHoleyFloat64ToInt32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_checked_holey_float64_to_smi_sized_int32(
        __u1: *mut CheckedHoleyFloat64ToSmiSizedInt32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_checked_holey_float64_to_uint32(
        __u1: *mut CheckedHoleyFloat64ToUint32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_checked_int32_to_uint32(
        __u1: *mut CheckedInt32ToUint32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_checked_int_ptr_to_int32(
        __u1: *mut CheckedIntPtrToInt32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_checked_int_ptr_to_uint32(
        __u1: *mut CheckedIntPtrToUint32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_checked_internalized_string(
        __u1: *mut CheckedInternalizedString,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_checked_number_or_oddball_to_float64(
        __u1: *mut CheckedNumberOrOddballToFloat64,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_checked_number_or_oddball_to_holey_float64(
        __u1: *mut CheckedNumberOrOddballToHoleyFloat64,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_checked_number_or_oddball_to_uint8_clamped(
        __u1: *mut CheckedNumberOrOddballToUint8Clamped,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_checked_number_to_float64(
        __u1: *mut CheckedNumberToFloat64,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_checked_number_to_int32(
        __u1: *mut CheckedNumberToInt32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_checked_object_to_index(
        __u1: *mut CheckedObjectToIndex,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_checked_smi_decrement(
        __u1: *mut CheckedSmiDecrement,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_checked_smi_increment(
        __u1: *mut CheckedSmiIncrement,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_checked_smi_sized_int32(
        __u1: *mut CheckedSmiSizedInt32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_checked_smi_tag_float64(
        __u1: *mut CheckedSmiTagFloat64,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_checked_smi_tag_holey_float64(
        __u1: *mut CheckedSmiTagHoleyFloat64,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_checked_smi_tag_int32(
        __u1: *mut CheckedSmiTagInt32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_checked_smi_tag_int_ptr(
        __u1: *mut CheckedSmiTagIntPtr,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_checked_smi_tag_uint32(
        __u1: *mut CheckedSmiTagUint32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_checked_smi_untag(
        __u1: *mut CheckedSmiUntag,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_checked_uint32_to_int32(
        __u1: *mut CheckedUint32ToInt32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_checkpointed_jump(
        __u1: *mut CheckpointedJump,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_cons_string_map(
        __u1: *mut ConsStringMap,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_constant_gap_move(
        __u1: *mut ConstantGapMove,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_construct(
        __u1: *mut maglev_ir::Construct,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_construct_forward_varargs(
        __u1: *mut ConstructForwardVarargs,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_construct_with_spread(
        __u1: *mut ConstructWithSpread,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_convert_hole_to_undefined(
        __u1: *mut ConvertHoleToUndefined,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_convert_receiver(
        __u1: *mut ConvertReceiver,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_create_array_literal(
        __u1: *mut CreateArrayLiteral,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_create_closure(
        __u1: *mut CreateClosure,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_create_fast_array_elements(
        __u1: *mut CreateFastArrayElements,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_create_function_context(
        __u1: *mut CreateFunctionContext,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_create_object_literal(
        __u1: *mut CreateObjectLiteral,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_create_regexp_literal(
        __u1: *mut CreateRegExpLiteral,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_create_shallow_array_literal(
        __u1: *mut CreateShallowArrayLiteral,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_create_shallow_object_literal(
        __u1: *mut CreateShallowObjectLiteral,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_dead(__u1: *mut Dead, __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_dead_value(
        __u1: *mut DeadValue,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_debug_break(
        __u1: *mut DebugBreak,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_define_keyed_own_generic(
        __u1: *mut DefineKeyedOwnGeneric,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_define_named_own_generic(
        __u1: *mut DefineNamedOwnGeneric,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_delete_property(
        __u1: *mut DeleteProperty,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_deopt(__u1: *mut Deopt, __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_ensure_writable_fast_elements(
        __u1: *mut EnsureWritableFastElements,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_extend_properties_backing_store(
        __u1: *mut ExtendPropertiesBackingStore,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_fast_create_closure(
        __u1: *mut FastCreateClosure,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_float64_abs(
        __u1: *mut Float64Abs,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_float64_add(
        __u1: *mut Float64Add,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_float64_compare(
        __u1: *mut Float64Compare,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_float64_constant(
        __u1: *mut Float64Constant,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_float64_count_leading_zeros(
        __u1: *mut Float64CountLeadingZeros,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_float64_divide(
        __u1: *mut Float64Divide,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_float64_exponentiate(
        __u1: *mut Float64Exponentiate,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_float64_ieee754_binary(
        __u1: *mut Float64Ieee754Binary,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_float64_ieee754_unary(
        __u1: *mut Float64Ieee754Unary,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_float64_max(
        __u1: *mut Float64Max,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_float64_min(
        __u1: *mut Float64Min,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_float64_modulus(
        __u1: *mut Float64Modulus,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_float64_multiply(
        __u1: *mut Float64Multiply,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_float64_negate(
        __u1: *mut Float64Negate,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_float64_round(
        __u1: *mut Float64Round,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_float64_round_to_float32(
        __u1: *mut Float64RoundToFloat32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_float64_same_value(
        __u1: *mut Float64SameValue,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_float64_speculate_safe_add(
        __u1: *mut Float64SpeculateSafeAdd,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_float64_sqrt(
        __u1: *mut Float64Sqrt,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_float64_subtract(
        __u1: *mut Float64Subtract,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_float64_to_boolean(
        __u1: *mut Float64ToBoolean,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_float64_to_silenced_float64(
        __u1: *mut Float64ToSilencedFloat64,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_float64_to_string(
        __u1: *mut Float64ToString,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_float64_to_tagged(
        __u1: *mut Float64ToTagged,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_float64_to_uint8_clamped(
        __u1: *mut Float64ToUint8Clamped,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_for_in_next(
        __u1: *mut ForInNext,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_for_in_prepare(
        __u1: *mut ForInPrepare,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_fulfill_promise(
        __u1: *mut FulfillPromise,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_function_entry_stack_check(
        __u1: *mut FunctionEntryStackCheck,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_gap_move(
        __u1: *mut GapMove,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_generator_restore_register(
        __u1: *mut GeneratorRestoreRegister,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_generator_store(
        __u1: *mut GeneratorStore,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_generic_add(
        __u1: *mut GenericAdd,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_generic_bitwise_and(
        __u1: *mut GenericBitwiseAnd,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_generic_bitwise_not(
        __u1: *mut GenericBitwiseNot,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_generic_bitwise_or(
        __u1: *mut GenericBitwiseOr,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_generic_bitwise_xor(
        __u1: *mut GenericBitwiseXor,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_generic_decrement(
        __u1: *mut GenericDecrement,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_generic_divide(
        __u1: *mut GenericDivide,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_generic_equal(
        __u1: *mut GenericEqual,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_generic_exponentiate(
        __u1: *mut GenericExponentiate,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_generic_greater_than(
        __u1: *mut GenericGreaterThan,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_generic_greater_than_or_equal(
        __u1: *mut GenericGreaterThanOrEqual,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_generic_increment(
        __u1: *mut GenericIncrement,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_generic_less_than(
        __u1: *mut GenericLessThan,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_generic_less_than_or_equal(
        __u1: *mut GenericLessThanOrEqual,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_generic_modulus(
        __u1: *mut GenericModulus,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_generic_multiply(
        __u1: *mut GenericMultiply,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_generic_negate(
        __u1: *mut GenericNegate,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_generic_shift_left(
        __u1: *mut GenericShiftLeft,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_generic_shift_right(
        __u1: *mut GenericShiftRight,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_generic_shift_right_logical(
        __u1: *mut GenericShiftRightLogical,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_generic_strict_equal(
        __u1: *mut GenericStrictEqual,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_generic_subtract(
        __u1: *mut GenericSubtract,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_get_continuation_preserved_embedder_data(
        __u1: *mut GetContinuationPreservedEmbedderData,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_get_iterator(
        __u1: *mut GetIterator,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_get_keyed_generic(
        __u1: *mut GetKeyedGeneric,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_get_second_returned_value(
        __u1: *mut GetSecondReturnedValue,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_get_template_object(
        __u1: *mut GetTemplateObject,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_handle_no_heap_writes_interrupt(
        __u1: *mut HandleNoHeapWritesInterrupt,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_has_in_prototype_chain(
        __u1: *mut HasInPrototypeChain,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_heap_constant(
        __u1: *mut HeapConstant,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_holey_float64_constant(
        __u1: *mut HoleyFloat64Constant,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_holey_float64_is_undefined_or_hole(
        __u1: *mut HoleyFloat64IsUndefinedOrHole,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_holey_float64_to_tagged(
        __u1: *mut HoleyFloat64ToTagged,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_identity(
        __u1: *mut Identity,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_initial_value(
        __u1: *mut InitialValue,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_abs_with_overflow(
        __u1: *mut Int32AbsWithOverflow,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_add(
        __u1: *mut Int32Add,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_add_with_overflow(
        __u1: *mut Int32AddWithOverflow,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_bitwise_and(
        __u1: *mut Int32BitwiseAnd,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_bitwise_not(
        __u1: *mut Int32BitwiseNot,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_bitwise_or(
        __u1: *mut Int32BitwiseOr,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_bitwise_xor(
        __u1: *mut Int32BitwiseXor,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_compare(
        __u1: *mut Int32Compare,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_constant(
        __u1: *mut Int32Constant,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_count_leading_zeros(
        __u1: *mut Int32CountLeadingZeros,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_decrement(
        __u1: *mut Int32Decrement,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_decrement_with_overflow(
        __u1: *mut Int32DecrementWithOverflow,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_divide(
        __u1: *mut Int32Divide,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_divide_with_overflow(
        __u1: *mut Int32DivideWithOverflow,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_increment(
        __u1: *mut Int32Increment,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_increment_with_overflow(
        __u1: *mut Int32IncrementWithOverflow,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_modulus_with_overflow(
        __u1: *mut Int32ModulusWithOverflow,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_multiply(
        __u1: *mut Int32Multiply,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_multiply_overflown_bits(
        __u1: *mut Int32MultiplyOverflownBits,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_multiply_with_overflow(
        __u1: *mut Int32MultiplyWithOverflow,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_negate_with_overflow(
        __u1: *mut Int32NegateWithOverflow,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_shift_left(
        __u1: *mut Int32ShiftLeft,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_shift_right(
        __u1: *mut Int32ShiftRight,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_shift_right_logical(
        __u1: *mut Int32ShiftRightLogical,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_subtract(
        __u1: *mut Int32Subtract,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_subtract_with_overflow(
        __u1: *mut Int32SubtractWithOverflow,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_to_boolean(
        __u1: *mut Int32ToBoolean,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_to_number(
        __u1: *mut Int32ToNumber,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_to_string(
        __u1: *mut Int32ToString,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int32_to_uint8_clamped(
        __u1: *mut Int32ToUint8Clamped,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int_ptr_constant(
        __u1: *mut IntPtrConstant,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int_ptr_to_boolean(
        __u1: *mut IntPtrToBoolean,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_int_ptr_to_number(
        __u1: *mut IntPtrToNumber,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_jump(__u1: *mut Jump, __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_jump_loop(
        __u1: *mut JumpLoop,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_load_context_slot(
        __u1: *mut LoadContextSlot,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_load_context_slot_no_cells(
        __u1: *mut LoadContextSlotNoCells,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_load_data_view_byte_length(
        __u1: *mut LoadDataViewByteLength,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_load_data_view_data_pointer(
        __u1: *mut LoadDataViewDataPointer,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_load_dictionary_field(
        __u1: *mut LoadDictionaryField,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_load_double_constant_typed_array_element(
        __u1: *mut LoadDoubleConstantTypedArrayElement,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_load_double_data_view_element(
        __u1: *mut LoadDoubleDataViewElement,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_load_double_typed_array_element(
        __u1: *mut LoadDoubleTypedArrayElement,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_load_enum_cache_length(
        __u1: *mut LoadEnumCacheLength,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_load_fixed_array_element(
        __u1: *mut LoadFixedArrayElement,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_load_fixed_double_array_element(
        __u1: *mut LoadFixedDoubleArrayElement,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_load_float64(
        __u1: *mut LoadFloat64,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_load_global(
        __u1: *mut LoadGlobal,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_load_holey_fixed_double_array_element(
        __u1: *mut LoadHoleyFixedDoubleArrayElement,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_load_int32(
        __u1: *mut LoadInt32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_load_int32_data_view_element(
        __u1: *mut LoadInt32DataViewElement,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_load_named_from_super_generic(
        __u1: *mut LoadNamedFromSuperGeneric,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_load_named_generic(
        __u1: *mut LoadNamedGeneric,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_load_signed_int_constant_typed_array_element(
        __u1: *mut LoadSignedIntConstantTypedArrayElement,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_load_signed_int_typed_array_element(
        __u1: *mut LoadSignedIntTypedArrayElement,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_load_tagged_field(
        __u1: *mut LoadTaggedField,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_load_tagged_field_by_field_index(
        __u1: *mut LoadTaggedFieldByFieldIndex,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_load_typed_array_length(
        __u1: *mut LoadTypedArrayLength,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_load_uint32_data_view_element(
        __u1: *mut LoadUint32DataViewElement,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_load_unsigned_int_constant_typed_array_element(
        __u1: *mut LoadUnsignedIntConstantTypedArrayElement,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_load_unsigned_int_typed_array_element(
        __u1: *mut LoadUnsignedIntTypedArrayElement,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_logical_not(
        __u1: *mut LogicalNot,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_major_gc_for_compiler_testing(
        __u1: *mut MajorGCForCompilerTesting,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_map_prototype_get(
        __u1: *mut MapPrototypeGet,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_map_prototype_get_int32_key(
        __u1: *mut MapPrototypeGetInt32Key,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_maybe_grow_fast_elements(
        __u1: *mut MaybeGrowFastElements,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_migrate_map_if_needed(
        __u1: *mut MigrateMapIfNeeded,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_new_cons_string(
        __u1: *mut NewConsString,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_number_to_string(
        __u1: *mut NumberToString,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_object_is_array(
        __u1: *mut ObjectIsArray,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_process_wasm_argument(
        __u1: *mut ProcessWasmArgument,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_reduce_interrupt_budget_for_loop(
        __u1: *mut ReduceInterruptBudgetForLoop,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_reduce_interrupt_budget_for_return(
        __u1: *mut ReduceInterruptBudgetForReturn,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_register_input(
        __u1: *mut RegisterInput,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_rest_length(
        __u1: *mut RestLength,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_retain(__u1: *mut Retain, __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_return(__u1: *mut Return, __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_returned_value(
        __u1: *mut ReturnedValue,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_root_constant(
        __u1: *mut RootConstant,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_set_continuation_preserved_embedder_data(
        __u1: *mut SetContinuationPreservedEmbedderData,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_set_keyed_generic(
        __u1: *mut SetKeyedGeneric,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_set_named_generic(
        __u1: *mut SetNamedGeneric,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_set_pending_message(
        __u1: *mut SetPendingMessage,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_set_prototype_has(
        __u1: *mut SetPrototypeHas,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_smi_constant(
        __u1: *mut SmiConstant,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_smi_to_string(
        __u1: *mut SmiToString,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_store_context_slot_with_write_barrier(
        __u1: *mut StoreContextSlotWithWriteBarrier,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_store_double_constant_typed_array_element(
        __u1: *mut StoreDoubleConstantTypedArrayElement,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_store_double_data_view_element(
        __u1: *mut StoreDoubleDataViewElement,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_store_double_typed_array_element(
        __u1: *mut StoreDoubleTypedArrayElement,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_store_fixed_array_element_no_write_barrier(
        __u1: *mut StoreFixedArrayElementNoWriteBarrier,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_store_fixed_array_element_with_write_barrier(
        __u1: *mut StoreFixedArrayElementWithWriteBarrier,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_store_fixed_double_array_element(
        __u1: *mut StoreFixedDoubleArrayElement,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_store_fixed_double_array_hole(
        __u1: *mut StoreFixedDoubleArrayHole,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_store_fixed_holey_double_array_element(
        __u1: *mut StoreFixedHoleyDoubleArrayElement,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_store_float64(
        __u1: *mut StoreFloat64,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_store_float64_context_cell(
        __u1: *mut StoreFloat64ContextCell,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_store_global(
        __u1: *mut StoreGlobal,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_store_in_array_literal_generic(
        __u1: *mut StoreInArrayLiteralGeneric,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_store_int32(
        __u1: *mut StoreInt32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_store_int32_context_cell(
        __u1: *mut StoreInt32ContextCell,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_store_int32_data_view_element(
        __u1: *mut StoreInt32DataViewElement,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_store_int_constant_typed_array_element(
        __u1: *mut StoreIntConstantTypedArrayElement,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_store_int_typed_array_element(
        __u1: *mut StoreIntTypedArrayElement,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_store_map(
        __u1: *mut StoreMap,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_store_smi_context_cell(
        __u1: *mut StoreSmiContextCell,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_store_tagged_field_no_write_barrier(
        __u1: *mut StoreTaggedFieldNoWriteBarrier,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_store_tagged_field_with_write_barrier(
        __u1: *mut StoreTaggedFieldWithWriteBarrier,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_store_trusted_pointer_field_with_write_barrier(
        __u1: *mut StoreTrustedPointerFieldWithWriteBarrier,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_string_at(
        __u1: *mut StringAt,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_string_concat(
        __u1: *mut StringConcat,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_string_equal(
        __u1: *mut StringEqual,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_string_index_of(
        __u1: *mut StringIndexOf,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_string_length(
        __u1: *mut StringLength,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_string_locale_compare_intl(
        __u1: *mut StringLocaleCompareIntl,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_string_slice(
        __u1: *mut StringSlice,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_string_substring(
        __u1: *mut StringSubstring,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_switch(__u1: *mut Switch, __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_tagged_count_leading_zeros(
        __u1: *mut TaggedCountLeadingZeros,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_tagged_equal(
        __u1: *mut TaggedEqual,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_tagged_index_constant(
        __u1: *mut TaggedIndexConstant,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_tagged_not_equal(
        __u1: *mut TaggedNotEqual,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_test_instance_of(
        __u1: *mut TestInstanceOf,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_test_type_of(
        __u1: *mut TestTypeOf,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_test_undetectable(
        __u1: *mut TestUndetectable,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_throw(__u1: *mut Throw, __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_throw_if_not_callable(
        __u1: *mut ThrowIfNotCallable,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_throw_if_not_super_constructor(
        __u1: *mut ThrowIfNotSuperConstructor,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_throw_reference_error_if_tdz_hole(
        __u1: *mut ThrowReferenceErrorIfTdzHole,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_throw_super_already_called_if_not_tdz_hole(
        __u1: *mut ThrowSuperAlreadyCalledIfNotTdzHole,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_throw_super_not_called_if_tdz_hole(
        __u1: *mut ThrowSuperNotCalledIfTdzHole,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_to_boolean(
        __u1: *mut ToBoolean,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_to_boolean_logical_not(
        __u1: *mut ToBooleanLogicalNot,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_to_name(__u1: *mut ToName, __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_to_number_or_numeric(
        __u1: *mut ToNumberOrNumeric,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_to_object(
        __u1: *mut ToObject,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_to_string(
        __u1: *mut ToString,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_transition_and_store_array_element(
        __u1: *mut TransitionAndStoreArrayElement,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_transition_elements_kind(
        __u1: *mut TransitionElementsKind,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_transition_elements_kind_or_check_map(
        __u1: *mut TransitionElementsKindOrCheckMap,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_trap(__u1: *mut Trap, __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_truncate_checked_number_as_safe_int_to_int32(
        __u1: *mut TruncateCheckedNumberAsSafeIntToInt32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_truncate_checked_number_or_oddball_to_int32(
        __u1: *mut TruncateCheckedNumberOrOddballToInt32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_truncate_float64_as_safe_int_to_int32(
        __u1: *mut TruncateFloat64AsSafeIntToInt32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_truncate_float64_to_int32(
        __u1: *mut TruncateFloat64ToInt32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_truncate_holey_float64_as_safe_int_to_int32(
        __u1: *mut TruncateHoleyFloat64AsSafeIntToInt32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_truncate_holey_float64_to_int32(
        __u1: *mut TruncateHoleyFloat64ToInt32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_truncate_uint32_to_int32(
        __u1: *mut TruncateUint32ToInt32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_truncate_unsafe_number_as_safe_int_to_int32(
        __u1: *mut TruncateUnsafeNumberAsSafeIntToInt32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_truncate_unsafe_number_or_oddball_to_int32(
        __u1: *mut TruncateUnsafeNumberOrOddballToInt32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_trusted_constant(
        __u1: *mut TrustedConstant,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_turbofan_static_assert(
        __u1: *mut TurbofanStaticAssert,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_uint32_constant(
        __u1: *mut Uint32Constant,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_uint32_to_number(
        __u1: *mut Uint32ToNumber,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_uint32_to_uint8_clamped(
        __u1: *mut Uint32ToUint8Clamped,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_unsafe_float64_to_holey_float64(
        __u1: *mut UnsafeFloat64ToHoleyFloat64,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_unsafe_float64_to_int32(
        __u1: *mut UnsafeFloat64ToInt32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_unsafe_holey_float64_to_float64(
        __u1: *mut UnsafeHoleyFloat64ToFloat64,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_unsafe_holey_float64_to_int32(
        __u1: *mut UnsafeHoleyFloat64ToInt32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_unsafe_int32_to_uint32(
        __u1: *mut UnsafeInt32ToUint32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_unsafe_number_or_oddball_to_float64(
        __u1: *mut UnsafeNumberOrOddballToFloat64,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_unsafe_number_or_oddball_to_holey_float64(
        __u1: *mut UnsafeNumberOrOddballToHoleyFloat64,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_unsafe_number_to_float64(
        __u1: *mut UnsafeNumberToFloat64,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_unsafe_smi_tag_float64(
        __u1: *mut UnsafeSmiTagFloat64,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_unsafe_smi_tag_holey_float64(
        __u1: *mut UnsafeSmiTagHoleyFloat64,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_unsafe_smi_tag_int32(
        __u1: *mut UnsafeSmiTagInt32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_unsafe_smi_tag_int_ptr(
        __u1: *mut UnsafeSmiTagIntPtr,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_unsafe_smi_tag_uint32(
        __u1: *mut UnsafeSmiTagUint32,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_unsafe_smi_untag(
        __u1: *mut UnsafeSmiUntag,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_unwrap_string_wrapper(
        __u1: *mut UnwrapStringWrapper,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_update_js_array_length(
        __u1: *mut UpdateJSArrayLength,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_virtual_object(
        __u1: *mut VirtualObject,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: __u1 as *mut NodeBase, second: __u2 }
    }

    #[inline]
    pub unsafe fn with_u1_weak_map_prototype_get(
        __u1: *mut WeakMapPrototypeGet,
        __u2: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base.base.base, second: __u2 }
    }
}

#[cfg(feature = "v8")]
impl pair<MachineType, *mut Node> {
    #[inline]
    pub unsafe fn from_pair_copy<T: Copy>(__p: pair<MachineType, TNode<T>>) -> Self {
        Self { first: __p.first, second: __p.second.to_node_ptr() }
    }
}

#[cfg(feature = "v8")]
impl pair<InstructionOperand, *mut Assessment> {
    #[inline]
    pub unsafe fn from_pair<T: Copy>(__p: pair<InstructionOperand, *mut T>) -> Self {
        Self { first: __p.first, second: __p.second as *mut Assessment }
    }
}

impl<_T1: Copy> pair<_T1, bool> {
    #[inline]
    pub unsafe fn from_pair<_U1: Copy>(__p: pair<_U1, bool>) -> Self
    where
        _T1: New<_U1>,
    {
        Self { first: <_T1 as New<_U1>>::new(__p.first), second: __p.second }
    }

    #[inline]
    pub unsafe fn with_pc_move(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1_2<*mut _T1>,
        __second_args: tuple_0,
    ) -> Self {
        Self::with_piecewise_construct_t_move(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_pc_tuple(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1<*const _T1>,
        __second_args: tuple_0,
    ) -> Self {
        Self::with_piecewise_construct_t_tuple(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_move(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1_2<*mut _T1>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: *get_mut_tuple_ref_3::<_T1>(__first_args), second: false }
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_tuple(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1<*const _T1>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: *get_mut_tuple_ref_2::<_T1>(__first_args), second: false }
    }
}

impl<_T1: Copy> pair<_T1, i32> {
    #[inline]
    pub unsafe fn with_pc_tuple(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1<*const _T1>,
        __second_args: tuple_0,
    ) -> Self {
        Self::with_piecewise_construct_t_tuple(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_pc_move(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1_2<*mut _T1>,
        __second_args: tuple_0,
    ) -> Self {
        Self::with_piecewise_construct_t_move(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_pc_tuple_2<T: Copy, _Args10: Copy>(
        __pc: piecewise_construct_t,
        mut __first_args: T,
        __second_args: tuple_0,
    ) -> Self
    where
        _T1: NewWithZone<_Args10, (), false, (), (), false>,
        *mut T: Get<_Args10>,
    {
        Self::with_piecewise_construct_t_tuple_3::<T, _Args10>(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_tuple(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1<*const _T1>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: *get_mut_tuple_ref_2::<_T1>(__first_args), second: 0 }
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_move(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1_2<*mut _T1>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: *get_mut_tuple_ref_3::<_T1>(__first_args), second: 0 }
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_tuple_3<T: Copy, _Args10: Copy>(
        p1: piecewise_construct_t,
        __first_args: *mut T,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self
    where
        _T1: NewWithZone<_Args10, (), false, (), (), false>,
        *mut T: Get<_Args10>,
    {
        Self {
            first: <_T1 as NewWithZone<_Args10, (), false, (), (), false>>::new(<*mut T as Get<_Args10>>::get(
                __first_args,
            )),
            second: 0,
        }
    }
}

#[cfg(feature = "benchmarks")]
impl pair<string, Counter> {
    #[inline]
    pub unsafe fn with_pc_tuple<T: Copy, _Args10: Copy>(
        __pc: piecewise_construct_t,
        mut __first_args: T,
        __second_args: tuple_0,
    ) -> Self
    where
        string: NewWithZone<_Args10, (), false, (), (), false>,
        *mut T: Get<_Args10>,
    {
        Self::with_piecewise_construct_t_tuple::<T, _Args10>(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_tuple<T: Copy, _Args10: Copy>(
        p1: piecewise_construct_t,
        __first_args: *mut T,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self
    where
        string: NewWithZone<_Args10, (), false, (), (), false>,
        *mut T: Get<_Args10>,
    {
        Self {
            first: <string as NewWithZone<_Args10, (), false, (), (), false>>::new(<*mut T as Get<_Args10>>::get(
                __first_args,
            )),
            second: Counter::new(0.0, CounterFlags::Defaults, Counter::IS1000),
        }
    }
}

impl<T: Copy> pair<string, *const T> {
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn with_pc_string(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1<*const string>,
        __second_args: tuple_0,
    ) -> Self {
        Self::with_piecewise_construct_t_string(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_string(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1<*const string>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: string::new_copy(get_mut_tuple_ref_2::<string>(__first_args)), second: std::ptr::null::<T>() }
    }
}

#[cfg(feature = "torque_base")]
impl<T: Copy> pair<string, optional<*mut implementation_visitor::Binding<T>>> {
    #[inline]
    pub unsafe fn with_pc_string(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1<*const string>,
        __second_args: tuple_0,
    ) -> Self {
        Self::with_piecewise_construct_t_string(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_string(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1<*const string>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        Self {
            first: string::new_copy(get_mut_tuple_ref_2::<string>(__first_args)),
            second: optional::<*mut implementation_visitor::Binding<T>>::new_2(),
        }
    }
}

#[cfg(feature = "unittests")]
impl PairStringBasicStringMoveOnlyAny {
    #[inline]
    pub unsafe fn with_pc_string_view(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1_2<*mut string_view>,
        __second_args: tuple_0,
    ) -> Self {
        Self::with_piecewise_construct_t_string_view(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_string_view(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1_2<*mut string_view>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        Self {
            first: string::with_t(*get_mut_tuple_ref_3::<string_view>(__first_args), rt::zeroed!(allocator<i8>)),
            second: unique_ptr::<MoveOnlyAny, default_delete<MoveOnlyAny>>::new(),
        }
    }
}

impl pair<string, usize> {
    #[inline]
    pub unsafe fn with_pc_string(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1<*const string>,
        __second_args: tuple_0,
    ) -> Self {
        Self::with_piecewise_construct_t_string(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_string(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1<*const string>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: string::new_copy(get_mut_tuple_ref_2::<string>(__first_args)), second: 0 }
    }
}

impl pair<u32, SmallVector<u8, 8>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_with_pc_u32(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1_2<*mut u32>,
        __second_args: tuple_0,
    ) {
        Self::construct_with_piecewise_construct_t_u32(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_with_piecewise_construct_t_u32(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1_2<*mut u32>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) {
        (*this).first = *get_mut_tuple_ref_3::<u32>(__first_args);
        (*this).second = rt::zeroed!(SmallVector<u8, 8>);
        <SmallVector<u8, 8>>::construct::<{ INLINE_SIZE_8 }>(&raw mut (*this).second);
    }
}

impl<T: Copy, U: Copy> pair<*const T, *const U> {
    #[inline]
    pub unsafe fn with_pc_ptr_move(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1_2<*mut *const T>,
        __second_args: tuple_0,
    ) -> Self {
        Self::with_piecewise_construct_t_ptr_move(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_pc_ptr_tuple(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1<*const *const T>,
        __second_args: tuple_0,
    ) -> Self {
        Self::with_piecewise_construct_t_ptr_tuple(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_ptr_move(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1_2<*mut *const T>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: *get_mut_tuple_ref_3::<*const T>(__first_args), second: std::ptr::null::<U>() }
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_ptr_tuple(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1<*const *const T>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: *get_mut_tuple_ref_2::<*const T>(__first_args), second: std::ptr::null::<U>() }
    }
}

impl<T: Copy, _T2: Copy> pair<*mut T, _T2> {
    #[inline]
    pub unsafe fn construct_with_pc_piecewise_construct_t<U: Copy, const N: usize>(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1<*const *mut T>,
        mut __second_args: tuple_1_2<*mut U>,
    ) where
        _T2: ConstructMove<U, N, (), (), (), (), (), (), (), (), (), ()>,
    {
        Self::construct_with_piecewise_construct_t_0::<U, N>(
            this,
            __pc,
            &raw mut __first_args,
            &raw mut __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence_0),
        );
    }

    #[inline]
    pub unsafe fn construct_with_piecewise_construct_t_0<U: Copy, const N: usize>(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1<*const *mut T>,
        __second_args: *mut tuple_1_2<*mut U>,
        p4: __integer_sequence_0,
        p5: __integer_sequence_0,
    ) where
        _T2: ConstructMove<U, N, (), (), (), (), (), (), (), (), (), ()>,
    {
        (*this).first = *get_mut_tuple_ref_2::<*mut T>(__first_args);
        <_T2 as ConstructMove<U, N, (), (), (), (), (), (), (), (), (), ()>>::construct_move(
            &raw mut (*this).second,
            *get_mut_tuple_ref_3::<U>(__second_args),
        );
    }
}

#[cfg(feature = "v8")]
impl pair<*mut InlinedAllocation, CandidateStatus> {
    #[inline]
    pub unsafe fn with_pc_inlined_allocation(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1_2<*mut *mut InlinedAllocation>,
        __second_args: tuple_0,
    ) -> Self {
        Self::with_piecewise_construct_t_inlined_allocation(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_inlined_allocation(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1_2<*mut *mut InlinedAllocation>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        Self {
            first: *get_mut_tuple_ref_3::<*mut InlinedAllocation>(__first_args),
            second: CandidateStatus::CanMaybeElide,
        }
    }
}

#[cfg(feature = "v8")]
impl pair<*mut ValueNode, *mut ValueNode> {
    #[inline]
    pub unsafe fn with_pc_phi(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1_2<*mut *mut Phi>,
        __second_args: tuple_0,
    ) -> Self {
        Self::with_piecewise_construct_t_phi(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_phi(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1_2<*mut *mut Phi>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        Self {
            first: *get_mut_tuple_ref_3::<*mut Phi>(__first_args) as *mut ValueNode,
            second: std::ptr::null_mut::<ValueNode>(),
        }
    }
}

impl<A0: Copy, A1: Copy> pair<A0, A1> {
    #[inline]
    pub unsafe fn assign(this: *mut Self, __p: *const Self) -> *mut Self {
        (*this).first = (*__p).first;
        (*this).second = (*__p).second;
        this
    }
}

impl<T: Copy> pair<string, *mut T> {
    #[inline]
    pub unsafe fn swap_string(this: *mut Self, __p: *mut Self) {
        crate::lib::string::swap(&raw mut (*this).first, &raw mut (*__p).first);
        swap_mut::<*mut T>(&raw mut (*this).second, &raw mut (*__p).second);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl pair<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>> {
    #[inline]
    pub unsafe fn with_piecewise_construct_t_0_fn(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1_2<*mut string>,
        __second_args: *mut tuple_2<*mut Option<unsafe fn()>, *mut Option<unsafe fn()>>,
        p4: __integer_sequence_0,
        p5: __integer_sequence_2,
    ) -> Self {
        Self {
            first: string::new_move(get_mut_tuple_ref_3::<string>(__first_args)),
            second: pair::<Option<unsafe fn()>, Option<unsafe fn()>>::with_u1(
                *get_mut_0_5::<Option<unsafe fn()>, Option<unsafe fn()>>(__second_args),
                *get_mut_1_5::<Option<unsafe fn()>, Option<unsafe fn()>>(__second_args),
            ),
        }
    }
}

impl rt::Destroy for pair<string, string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, string>) { pair::<string, string>::destroy_3(this) }
}

impl<_T1: Copy, _T2: Copy> NewWithZone<*const pair<_T1, _T2>, (), false, (), (), false> for pair<_T1, _T2>
where
    _T1: NewWithZone<*const _T1, (), false, (), (), false>,
{
    #[inline(always)]
    unsafe fn new(other: *const Self) -> Self { pair::<_T1, _T2>::new_copy_pair_2(other) }
}

impl<_T1: Copy, _T2: Copy, T: Copy, const N: bool, U: Copy, V: Copy, const M: bool>
    NewWithZone<*mut pair<_T1, _T2>, T, N, U, V, M> for pair<_T1, _T2>
where
    _T2: NewWithZone<*mut _T2, T, N, U, V, M>,
{
    #[inline(always)]
    unsafe fn new(other: *mut Self) -> Self { pair::<_T1, _T2>::new_move_pair_move::<T, N, U, V, M>(other) }
}

#[cfg(not(feature = "libv8.so"))]
impl<_T1: Copy, _T2: Copy, const N: usize> ConstructMove<*mut pair<_T1, _T2>, N, (), (), (), (), (), (), (), (), (), ()>
    for pair<_T1, _T2>
where
    _T2: ConstructMove<*mut _T2, N, (), (), (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, other: *mut Self) { pair::<_T1, _T2>::construct_move::<N>(this, other) }
}

#[cfg(feature = "v8")]
rt::forward!(pair<MeasureUnit, MeasureUnit> as Construct_3: construct(this: *mut Self) = pair::<MeasureUnit, MeasureUnit>::construct);
#[cfg(feature = "v8")]
rt::forward!(pair<i32, i32> as v8_maybe::New: new() -> Self = pair::<i32, i32>::new_i32);

impl v8_maybe::New for pair<usize, usize> {
    #[inline(always)]
    unsafe fn new() -> Self { pair::<usize, usize>::new_check_pair_construction() }
}

#[cfg(feature = "v8")]
rt::forward!(pair<usize, *const i8> as v8_maybe::New: new() -> Self = pair::<usize, *const i8>::new_usize);

impl<T: Copy> v8_maybe::New for pair<*mut T, usize> {
    #[inline(always)]
    unsafe fn new() -> Self { pair::<*mut T, usize>::new_ptr() }
}

#[cfg(feature = "v8")]
rt::forward!(pair<*mut crate::src::ast::ast::Call, *mut Scope> as v8_maybe::New: new() -> Self = pair::<*mut crate::src::ast::ast::Call, *mut Scope>::new_call);
#[cfg(feature = "v8")]
rt::forward!(pair<*mut VariableProxy, i32> as v8_maybe::New: new() -> Self = pair::<*mut VariableProxy, i32>::new_variable_proxy);
#[cfg(feature = "v8")]
rt::forward!(pair<WasmModuleSignatureStorage, *const FunctionSig> as v8_maybe::New: new() -> Self = pair::<WasmModuleSignatureStorage, *const FunctionSig>::new_wasm_module_signature_storage);

impl<_T1: Copy, _T2: Copy> handles::New<_T1, _T2> for pair<_T1, _T2> {
    #[inline(always)]
    unsafe fn new(__t1: _T1, __t2: _T2) -> Self { pair::<_T1, _T2>::with_t1(__t1, __t2) }
}

impl<_T1: Copy, _T2: Copy, T: Copy, U: Copy> NewWithU1<_T1, _T2, T, U> for pair<_T1, _T2> {
    #[inline(always)]
    unsafe fn new(__u1: _T1, __u2: _T2) -> Self { pair::<_T1, _T2>::with_u1(__u1, __u2) }
}

pub trait New<T>: Sized {
    unsafe fn new(__i: T) -> Self;
}

impl<_T1: Copy, _T2: Copy> memory::NewWithP<pair<_T1, _T2>> for pair<_T1, _T2> {
    #[inline(always)]
    unsafe fn new(__p: pair<_T1, _T2>) -> Self { pair::<_T1, _T2>::from_pair_3(__p) }
}

impl<_T1: Copy, _T2: Copy> memory::NewWithP<*mut pair<_T1, _T2>> for pair<_T1, _T2> {
    #[inline(always)]
    unsafe fn new(__p: *mut pair<_T1, _T2>) -> Self { pair::<_T1, _T2>::from_pair_5(__p) }
}

#[cfg(feature = "shell")]
impl<T: Copy> ConstructWithP for pair<pair<string, ModuleType>, Global<T>> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, __p: *mut pair<pair<string, ModuleType>, Global<T>>) {
        pair::<pair<string, ModuleType>, Global<T>>::construct_from_pair(this, __p)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(pair<string, value::Value> as ConstructWithP: construct(this: *mut Self, __p: *mut pair<string, value::Value>) = pair::<string, value::Value>::construct_from_pair);
#[cfg(feature = "v8")]
rt::forward!(pair<u32, NameMap> as ConstructWithP: construct(this: *mut Self, __p: *mut pair<u32, NameMap>) = pair::<u32, NameMap>::construct_from_pair);
#[cfg(feature = "shell")]
rt::forward!(pair<Global<Module>, string> as ConstructWithP: construct(this: *mut Self, __p: *mut pair<Global<Module>, string>) = pair::<Global<Module>, string>::construct_from_pair);

pub trait NewPiecewiseConstructT<T, _Args10>: Sized {
    unsafe fn new(
        p1: piecewise_construct_t,
        __first_args: *mut T,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self;
}

pub trait NewPiecewiseConstructTI32<T, U, _Args10, _Args20>: Sized {
    unsafe fn new(
        p1: piecewise_construct_t,
        __first_args: *mut T,
        __second_args: *mut U,
        p4: __integer_sequence_0,
        p5: __integer_sequence_0,
    ) -> Self;
}

pub trait ConstructWithPiecewiseConstructT<T, _Args10>: Sized {
    unsafe fn construct(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut T,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    );
}

#[cfg(not(feature = "libv8.so"))]
pub trait NewPiecewiseConstructTString<_T1, T, U, _Args10, _Args20, _Args21>: Sized {
    unsafe fn new(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1_2<_Args10>,
        __second_args: *mut tuple_2<_Args20, _Args21>,
        p4: __integer_sequence_0,
        p5: __integer_sequence_2,
    ) -> Self;
}

impl<T: Copy, U: Copy, _T1: Copy, _T2: Copy, _Args10: Copy, _Args20: Copy>
    NewWith3T<piecewise_construct_t, T, U, _Args10, _Args20> for pair<_T1, _T2>
where
    Self: NewPiecewiseConstructTI32<T, U, _Args10, _Args20>,
{
    #[inline(always)]
    unsafe fn new(__pc: piecewise_construct_t, __first_args: T, __second_args: U) -> Self {
        pair::<_T1, _T2>::with_pc_piecewise_construct_t::<T, U, _Args10, _Args20>(__pc, __first_args, __second_args)
    }
}

#[cfg(feature = "v8")]
rt::forward!(pair<i32, AllocationTrackerScriptData> as ConstructWithPc<tuple_1_2<*mut i32>, TupleScript, 0>: construct(this: *mut Self, __pc: piecewise_construct_t, __first_args: tuple_1_2<*mut i32>, __second_args: TupleScript) = pair::<i32, AllocationTrackerScriptData>::construct_with_pc_isolate);

impl<T: Copy, U: Copy, _T2: Copy, const N: usize> ConstructWithPc<tuple_1<*const *mut T>, tuple_1_2<*mut U>, N>
    for pair<*mut T, _T2>
where
    _T2: ConstructMove<U, N, (), (), (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        __pc: piecewise_construct_t,
        __first_args: tuple_1<*const *mut T>,
        __second_args: tuple_1_2<*mut U>,
    ) {
        pair::<*mut T, _T2>::construct_with_pc_piecewise_construct_t::<U, N>(this, __pc, __first_args, __second_args)
    }
}

impl<A0: Copy, A1: Copy> v8_maybe::AssignMove<*const pair<A0, A1>, (), (), ()> for pair<A0, A1> {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, __p: *const Self) -> *mut Self { pair::<A0, A1>::assign(this, __p) }
}

impl<_T1: Copy, _T2: Copy> v8_maybe::AssignMove<*mut pair<_T1, _T2>, (), (), ()> for pair<_T1, _T2> {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, __p: *mut Self) -> *mut Self { pair::<_T1, _T2>::assign_move(this, __p) }
}

pub trait Construct: Sized {
    unsafe fn construct(this: *mut Self);
}

pub trait NewWithN<T>: Sized {
    unsafe fn new(__n: T) -> Self;
}

pub trait Get<_Tp0>: Sized {
    unsafe fn get(__t: Self) -> _Tp0;
}

impl<_T1: Copy, _T2: Copy> NewPiecewiseConstructT<tuple_1<*const _T1>, *const _T1> for pair<_T1, _T2>
where
    _T2: v8_maybe::New,
{
    #[inline(always)]
    unsafe fn new(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1<*const _T1>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        pair::<_T1, _T2>::with_piecewise_construct_t(p1, __first_args, __second_args, p4, p5)
    }
}

impl<_T1: Copy, _T2: Copy> NewPiecewiseConstructT<tuple_1_2<*mut _T1>, *mut _T1> for pair<_T1, _T2>
where
    _T2: v8_maybe::New,
{
    #[inline(always)]
    unsafe fn new(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1_2<*mut _T1>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        pair::<_T1, _T2>::with_piecewise_construct_t_tuple_2(p1, __first_args, __second_args, p4, p5)
    }
}

impl<_T1: Copy, _T2: Copy> NewPiecewiseConstructTI32<tuple_1<*const _T1>, tuple_1_2<*mut _T2>, *const _T1, *mut _T2>
    for pair<_T1, _T2>
{
    #[inline(always)]
    unsafe fn new(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1<*const _T1>,
        __second_args: *mut tuple_1_2<*mut _T2>,
        p4: __integer_sequence_0,
        p5: __integer_sequence_0,
    ) -> Self {
        pair::<_T1, _T2>::with_piecewise_construct_t_0(p1, __first_args, __second_args, p4, p5)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(pair<i32, i32> as NewPiecewiseConstructTI32<tuple_1_2<*mut i32>, tuple_1<*const i32>, *mut i32, *const i32>: new(p1: piecewise_construct_t, __first_args: *mut tuple_1_2<*mut i32>, __second_args: *mut tuple_1<*const i32>, p4: __integer_sequence_0, p5: __integer_sequence_0) -> Self = pair::<i32, i32>::with_piecewise_construct_t_0_i32);

impl<_T1: Copy, _T2: Copy> ConstructWithPiecewiseConstructT<tuple_1<*const _T1>, *const _T1> for pair<_T1, _T2>
where
    _T2: lazy_instance::Construct,
{
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1<*const _T1>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) {
        pair::<_T1, _T2>::construct_with_piecewise_construct_t(this, p1, __first_args, __second_args, p4, p5)
    }
}

impl<_T1: Copy, _T2: Copy> ConstructWithPiecewiseConstructT<tuple_1_2<*mut _T1>, *mut _T1> for pair<_T1, _T2>
where
    _T2: lazy_instance::Construct,
{
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1_2<*mut _T1>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) {
        pair::<_T1, _T2>::construct_with_piecewise_construct_t_move(this, p1, __first_args, __second_args, p4, p5)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl
    NewPiecewiseConstructTString<
        string,
        Option<unsafe fn()>,
        Option<unsafe fn()>,
        *mut string,
        *mut Option<unsafe fn()>,
        *mut Option<unsafe fn()>,
    > for pair<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>>
{
    #[inline(always)]
    unsafe fn new(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1_2<*mut string>,
        __second_args: *mut tuple_2<*mut Option<unsafe fn()>, *mut Option<unsafe fn()>>,
        p4: __integer_sequence_0,
        p5: __integer_sequence_2,
    ) -> Self {
        pair::<string, pair<Option<unsafe fn()>, Option<unsafe fn()>>>::with_piecewise_construct_t_0_fn(
            p1,
            __first_args,
            __second_args,
            p4,
            p5,
        )
    }
}

#[cfg(feature = "redline")]
rt::forward!(pair<string_view, BindingInfo> as NewPiecewiseConstructTI32<tuple_1_2<*mut string_view>, tuple_1_2<*mut BindingInfo>, *mut string_view, *mut BindingInfo>: new(p1: piecewise_construct_t, __first_args: *mut tuple_1_2<*mut string_view>, __second_args: *mut tuple_1_2<*mut BindingInfo>, p4: __integer_sequence_0, p5: __integer_sequence_0) -> Self = pair::<string_view, BindingInfo>::with_piecewise_construct_t_0_binding_info);
#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
rt::forward!(pair<usize, Global<Context>> as NewPiecewiseConstructTString<usize, *mut v8_isolate::Isolate, Local<Context>, *mut usize, *mut *mut v8_isolate::Isolate, *mut Local<Context>>: new(p1: piecewise_construct_t, __first_args: *mut tuple_1_2<*mut usize>, __second_args: *mut tuple_2<*mut *mut v8_isolate::Isolate, *mut Local<Context>>, p4: __integer_sequence_0, p5: __integer_sequence_2) -> Self = pair::<usize, Global<Context>>::with_piecewise_construct_t_0_isolate);

impl<_T1: Copy, _T2: Copy> NewPiecewiseConstructTI32<tuple_1<*const _T1>, tuple_1<*const _T2>, *const _T1, *const _T2>
    for pair<_T1, _T2>
{
    #[inline(always)]
    unsafe fn new(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1<*const _T1>,
        __second_args: *mut tuple_1<*const _T2>,
        p4: __integer_sequence_0,
        p5: __integer_sequence_0,
    ) -> Self {
        pair::<_T1, _T2>::with_piecewise_construct_t_0_2(p1, __first_args, __second_args, p4, p5)
    }
}

// [pairs.spec], specialized algorithms

#[inline]
pub unsafe fn eq(__x: pair<i32, i32>, __y: pair<i32, i32>) -> bool {
    __x.first == __y.first && __x.second == __y.second
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn eq_fn<T: Copy>(__x: pair<Option<T>, *mut rt::c_void>, __y: pair<Option<T>, *mut rt::c_void>) -> bool {
    rt::fn_address(__x.first) == rt::fn_address(__y.first) && __x.second == __y.second
}

impl EqWithX<i32, i32> for pair<i32, i32> {
    #[inline(always)]
    unsafe fn eq(__x: Self, __y: Self) -> bool { eq(__x, __y) }
}

#[cfg(feature = "unittests")]
rt::forward!(*const pair<InterpreterStateKey, InterpreterStateKey> as EqWithX<InterpreterStateKey, InterpreterStateKey>: eq(__x: Self, __y: Self) -> bool = eq_interpreter_state_key);
#[cfg(feature = "v8")]
rt::forward!(pair<i32, i8> as EqWithX<i32, i8>: eq(__x: Self, __y: Self) -> bool = eq_i32);
#[cfg(feature = "v8")]
rt::forward!(pair<isize, i8> as EqWithX<isize, i8>: eq(__x: Self, __y: Self) -> bool = eq_isize_i8);
#[cfg(feature = "unittests")]
rt::forward!(pair<u32, u8> as EqWithXU32: eq(__x: Self, __y: Self) -> bool = eq_u32);
#[cfg(feature = "torque_base")]
rt::forward!(pair<usize, *mut Symbol> as EqWithX<usize, *mut Symbol>: eq(__x: Self, __y: Self) -> bool = utility::eq);
#[cfg(feature = "v8")]
rt::forward!(pair<Tagged<SharedFunctionInfo>, Tagged<AbstractCode>> as EqWithX<Tagged<SharedFunctionInfo>, Tagged<AbstractCode>>: eq(__x: Self, __y: Self) -> bool = eq_shared_function_info);
#[cfg(feature = "unittests")]
rt::forward!(pair<VariableAllocationInfo, i32> as EqWithXU32: eq(__x: Self, __y: Self) -> bool = eq_variable_allocation_info);
#[cfg(feature = "v8")]
rt::forward!(pair<*mut Node, ZoneCompactSet<MapRef>> as EqWithX<*mut Node, ZoneCompactSet<MapRef>>: eq(__x: Self, __y: Self) -> bool = eq_node_const_map_ref);
#[cfg(feature = "v8")]
rt::forward!(*const pair<*mut Node, LoadEliminationFieldInfo> as EqWithX<*mut Node, LoadEliminationFieldInfo>: eq(__x: Self, __y: Self) -> bool = eq_node_const_field_info);
#[cfg(feature = "v8")]
rt::forward!(pair<OpIndex, i32> as EqWithX<OpIndex, i32>: eq(__x: Self, __y: Self) -> bool = eq_op_index);

pub trait CallWithT<_Tp>: Sized {
    unsafe fn call(this: *const Closure, __t: _Tp, __u: _Tp) -> strong_ordering;
}

#[inline]
pub unsafe fn cmp<_T1: Copy, _T2: Copy>(__x: pair<_T1, _T2>, __y: pair<_T1, _T2>) -> strong_ordering
where
    Closure: CallWithT<_T1> + CallWithT<_T2>,
{
    let c = <Closure as CallWithT<_T1>>::call(SYNTH_THREE_WAY_STATIC.p(), __x.first, __y.first);
    if !eq_strong_ordering_2(c, CmpUnspecifiedParam { _empty: 0 }) {
        return c;
    }
    <Closure as CallWithT<_T2>>::call(SYNTH_THREE_WAY_STATIC.p(), __x.second, __y.second)
}

#[cfg(feature = "shell")]
#[inline]
pub unsafe fn cmp_string<_T2: Copy>(__x: *const pair<string, _T2>, __y: *const pair<string, _T2>) -> strong_ordering
where
    Closure: CallWithT<_T2>,
{
    let c = Closure::call_string(SYNTH_THREE_WAY_STATIC.p(), &raw const (*__x).first, &raw const (*__y).first);
    if !eq_strong_ordering_2(c, CmpUnspecifiedParam { _empty: 0 }) {
        return c;
    }
    <Closure as CallWithT<_T2>>::call(SYNTH_THREE_WAY_STATIC.p(), (*__x).second, (*__y).second)
}

#[cfg(feature = "v8")]
rt::forward!(*const pair<i32, String16> as algorithm::Cmp<weak_ordering, i32, String16>: cmp(__x: Self, __y: Self) -> weak_ordering = cmp_i32);

impl<_T1: Copy, _T2: Copy> algorithm::Cmp<strong_ordering, _T1, _T2> for pair<_T1, _T2>
where
    Closure: CallWithT<_T1> + CallWithT<_T2>,
{
    #[inline(always)]
    unsafe fn cmp(__x: Self, __y: Self) -> strong_ordering { cmp::<_T1, _T2>(__x, __y) }
}

#[cfg(feature = "shell")]
impl<_T2: Copy> algorithm::Cmp<strong_ordering, string, _T2> for *const pair<string, _T2>
where
    Closure: CallWithT<_T2>,
{
    #[inline(always)]
    unsafe fn cmp(__x: Self, __y: Self) -> strong_ordering { cmp_string::<_T2>(__x, __y) }
}

#[inline]
pub unsafe fn swap<_T1: Copy, _T2: Copy>(__x: *mut pair<_T1, _T2>, __y: *mut pair<_T1, _T2>) {
    pair::<_T1, _T2>::swap(__x, __y);
}

#[inline]
pub unsafe fn swap_string<T: Copy>(__x: *mut pair<string, *mut T>, __y: *mut pair<string, *mut T>) {
    pair::<string, *mut T>::swap_string(__x, __y);
}

impl<_T1: Copy, _T2: Copy> Swap<_T1, _T2> for *mut pair<_T1, _T2> {
    #[inline(always)]
    unsafe fn swap(__x: Self, __y: Self) { swap::<_T1, _T2>(__x, __y) }
}

#[inline]
pub unsafe fn make_pair<T: Copy, U: Copy>(__t1: T, __t2: U) -> pair<T, U> { pair::<T, U>::with_u1(__t1, __t2) }

#[inline]
pub unsafe fn make_pair_2<T: Copy, U: Copy>(__t1: T, __t2: U) -> pair<T, U> { pair::<T, U>::with_t1(__t1, __t2) }

#[inline]
pub unsafe fn make_pair_i8<const N: usize, _T2: Copy>(__t1: *const [i8; N], __t2: _T2) -> pair<*const i8, _T2> {
    pair::<*const i8, _T2>::with_u1_move::<[i8; N]>(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_i8_i8<const N: usize, const M: usize>(
    __t1: *const [i8; N],
    __t2: *const [i8; M],
) -> pair<*const i8, *const i8> {
    pair::<*const i8, *const i8>::with_t1(__t1 as *const i8, __t2 as *const i8)
}

#[inline]
pub unsafe fn make_pair_move<T: Copy, _T2: Copy>(__t1: T, __t2: *mut _T2) -> pair<T, _T2>
where
    _T2: NewWithZone<*mut _T2, (), false, (), (), false>,
{
    pair::<T, _T2>::with_u1_4::<*mut _T2, (), false, (), ()>(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_3<T: Copy, U: Copy, V: Copy>(ret: *mut pair<T, U>, __t1: V, __t2: *mut U)
where
    T: NewWithZone<V, (), false, (), (), false>,
{
    *ret = pair::<T, U>::with_u1_5::<V>(__t1, __t2);
}

#[inline]
pub unsafe fn make_pair_move_2<T: Copy, _T2: Copy, U: Copy>(ret: *mut pair<T, _T2>, __t1: U, __t2: *mut _T2)
where
    T: NewWithZone<U, (), false, (), (), false>,
    _T2: NewWithZone<*mut _T2, (), false, (), (), false>,
{
    *ret = pair::<T, _T2>::with_u1_move_3::<U>(__t1, __t2);
}

#[inline]
pub unsafe fn make_pair_ref<T: Copy, U: Copy>(ret: *mut pair<T, U>, __t1: T, __t2: *const U)
where
    U: NewWithZone<*const U, (), false, (), (), false>,
{
    *ret = pair::<T, U>::with_u1_4::<*const U, (), false, (), ()>(__t1, __t2);
}

#[inline]
pub unsafe fn make_pair_4<T: Copy, U: Copy>(__t1: T, __t2: *mut U) -> pair<T, U> { pair::<T, U>::with_u1_2(__t1, __t2) }

#[cfg(feature = "shell")]
#[inline]
pub unsafe fn make_pair_string_pair<T: Copy>(
    ret: *mut pair<pair<string, ModuleType>, Global<T>>,
    __t1: *mut pair<string, ModuleType>,
    __t2: *mut Global<T>,
) {
    pair::<pair<string, ModuleType>, Global<T>>::construct_with_u1_string_pair(ret, __t1, __t2);
}

#[inline]
pub unsafe fn make_pair_string_ref<T: Copy>(ret: *mut pair<string, T>, __t1: *mut string, __t2: *mut T) {
    *ret = pair::<string, T>::with_u1_ref_2(__t1, __t2);
}

#[inline]
pub unsafe fn make_pair_string_ref_ref<T: Copy>(ret: *mut pair<string, T>, __t1: *mut string, __t2: *mut T)
where
    T: NewWithZone<*const T, (), false, (), (), false>,
{
    *ret = pair::<string, T>::with_u1_ref_ref(__t1, __t2);
}

#[cfg(feature = "shell")]
#[inline]
pub unsafe fn make_pair_global<T: Copy, U: Copy>(
    ret: *mut pair<Global<T>, Global<U>>,
    __t1: *mut Global<T>,
    __t2: *mut Global<U>,
) {
    pair::<Global<T>, Global<U>>::construct_with_u1_global(ret, __t1, __t2);
}

#[inline]
pub unsafe fn make_pair_move_3<_T1: Copy, T: Copy, U: Copy>(ret: *mut pair<_T1, T>, __t1: *mut _T1, __t2: U)
where
    _T1: ConstructMove<*mut _T1, 0, (), (), (), (), (), (), (), (), (), ()>,
    T: NewWithZone<U, (), false, (), (), false>,
{
    pair::<_T1, T>::construct_with_u1_move_2::<U>(ret, __t1, __t2);
}

#[inline]
pub unsafe fn make_pair_move_i8<_T1: Copy, const N: usize>(__t1: _T1, __t2: *const [i8; N]) -> pair<_T1, *const i8> {
    pair::<_T1, *const i8>::with_u1_i8::<N>(__t1, __t2)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __get_pair {
    pub _empty: u8,
}

impl __get_pair {
    #[inline]
    pub unsafe fn get<_T1: Copy, _T2: Copy>(__p: *mut pair<_T1, _T2>) -> *const _T1 { &raw const (*__p).first }
}

#[inline]
pub unsafe fn get<_T1: Copy, _T2: Copy>(__p: *mut pair<_T1, _T2>) -> *const _T1 { __get_pair::get::<_T1, _T2>(__p) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct piecewise_construct_t {
    pub _empty: u8,
}

pub const PIECEWISE_CONSTRUCT: piecewise_construct_t = piecewise_construct_t { _empty: 0 };

pub static PIECEWISE_CONSTRUCT_STATIC: rt::Const<piecewise_construct_t> = rt::Const::new(PIECEWISE_CONSTRUCT);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __priority_tag_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __priority_tag_0 {
    pub _empty: u8,
}

/// This tag allows defining non-standard exposition-only constructors while
/// preventing users from being able to use them, since this reserved-name tag
/// needs to be used.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __private_constructor_tag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __scope_guard<_Func> {
    pub __func: _Func,
}

impl<_Func: Copy> __scope_guard<_Func> {
    #[inline]
    pub unsafe fn new(__func: _Func) -> Self { Self { __func } }
}

#[inline]
pub unsafe fn __make_scope_guard<_Func: Copy>(ret: *mut __scope_guard<_Func>, __func: _Func) {
    *ret = __scope_guard::<_Func>::new(__func);
}

pub trait AssignMoveWithOther: Sized {
    unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self;
}

pub trait AssignMoveHeapObjectHeader: Sized {
    unsafe fn assign_move(this: *mut Self, other: Self) -> *mut Self;
}

#[inline]
pub unsafe fn swap_mut<_Tp: Copy>(__x: *mut _Tp, __y: *mut _Tp) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_mut_4<_Tp: Copy, T: Copy, const N: bool, U: Copy, V: Copy>(__x: *mut _Tp, __y: *mut _Tp)
where
    _Tp: rt::Destroy + NewWithZone<*mut _Tp, T, N, U, V, N> + v8_maybe::AssignMove<*mut _Tp, (), (), ()>,
{
    rt::scoped!(_Tp, t = <_Tp as NewWithZone<*mut _Tp, T, N, U, V, N>>::new(__x));
    <_Tp as v8_maybe::AssignMove<*mut _Tp, (), (), ()>>::assign_move(__x, __y);
    <_Tp as v8_maybe::AssignMove<*mut _Tp, (), (), ()>>::assign_move(__y, &raw mut t);
}

#[inline]
pub unsafe fn swap_mut_3<_Tp: Copy>(__x: *mut _Tp, __y: *mut _Tp)
where
    _Tp: v8_maybe::AssignMove<*mut _Tp, (), (), ()>,
{
    let mut t = *__x;
    <_Tp as v8_maybe::AssignMove<*mut _Tp, (), (), ()>>::assign_move(__x, __y);
    <_Tp as v8_maybe::AssignMove<*mut _Tp, (), (), ()>>::assign_move(__y, &raw mut t);
}

#[inline]
pub unsafe fn swap_mut_6<_Tp: Copy>(__x: *mut _Tp, __y: *mut _Tp) {}

#[inline]
pub unsafe fn swap_mut_5<_Tp: Copy>(__x: *mut _Tp, __y: *mut _Tp)
where
    _Tp: AssignMoveHeapObjectHeader,
{
    let t = *__x;
    <_Tp as AssignMoveHeapObjectHeader>::assign_move(__x, *__y);
    <_Tp as AssignMoveHeapObjectHeader>::assign_move(__y, t);
}

#[inline]
pub unsafe fn swap_mut_2<_Tp: Copy>(__x: *mut _Tp, __y: *mut _Tp)
where
    _Tp: ConstructMove<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()> + AssignMoveWithOther,
{
    rt::local!(
        _Tp,
        t = <_Tp as ConstructMove<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>>::construct_move(__x)
    );
    <_Tp as AssignMoveWithOther>::assign_move(__x, __y);
    <_Tp as AssignMoveWithOther>::assign_move(__y, t);
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_closure_2(
    p1: __priority_tag_0,
    p2: impl Fn(*const ConstVector<u32>, *mut Vector<u32>, *mut *mut Tree) -> pair<TreeIteratorTree, bool> + Copy,
    __without_key: impl Fn(*mut Vector<u32>, *mut *mut Tree) -> pair<TreeIteratorTree, bool> + Copy,
    __args: *mut Vector<u32>,
    __args_2: *mut *mut Tree,
) -> pair<TreeIteratorTree, bool> {
    __without_key(__args, __args_2)
}

pub trait CallWithKey<_Tp, T>: Sized {
    unsafe fn call(
        this: *const Self,
        __key: *const _Tp,
        __args2: T,
    ) -> pair<__hash_iterator<*mut __hash_node<_Tp, _Tp>>, bool>;
}

pub trait CallWithKeyBuiltinPointerType<_Tp, T, U>: Sized {
    unsafe fn call(this: *const Self, __key: *const _Tp, __args2: T) -> pair<U, bool>;
}

pub trait CallWithKeyType<_Tp>: Sized {
    unsafe fn call(this: *const Self, __key: *const _Tp, __val: *const _Tp);
}

pub unsafe fn __try_key_extraction_impl_2(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const u16, *mut u16) -> PairU16TreeIterator + Copy,
    p3: impl Fn(u16) -> PairU16TreeIterator + Copy,
    __arg: *mut u16,
) -> PairU16TreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_closure<_KeyT: Copy, T: Copy, U: Copy, V: Copy, _Arg: Copy, W: Copy, X: Copy>(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosure<_KeyT, T, U, V, _Arg, W>,
    p3: impl Fn(X) -> pair<__hash_iterator<*mut __hash_node<_KeyT, _KeyT>>, bool> + Copy,
    __arg: *mut _KeyT,
) -> pair<__hash_iterator<*mut __hash_node<_KeyT, _KeyT>>, bool>
where
    HashTableEmplaceUniqueClosure<_KeyT, T, U, V, _Arg, W>: CallWithKey<_KeyT, *mut _KeyT>,
{
    <HashTableEmplaceUniqueClosure<_KeyT, T, U, V, _Arg, W> as CallWithKey<_KeyT, *mut _KeyT>>::call(
        &raw const __with_key,
        __arg,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl<_KeyT: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosure<_KeyT, T, U, V, *const _KeyT, W>,
    p3: impl Fn(X) -> pair<__hash_iterator<*mut __hash_node<_KeyT, _KeyT>>, bool> + Copy,
    __arg: *const _KeyT,
) -> pair<__hash_iterator<*mut __hash_node<_KeyT, _KeyT>>, bool>
where
    HashTableEmplaceUniqueClosure<_KeyT, T, U, V, *const _KeyT, W>: CallWithKey<_KeyT, *const _KeyT>,
{
    <HashTableEmplaceUniqueClosure<_KeyT, T, U, V, *const _KeyT, W> as CallWithKey<_KeyT, *const _KeyT>>::call(
        &raw const __with_key,
        __arg,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_emplace_unique_closure_move<
    _WithKey: Copy,
    _WithoutKey: Copy,
    _KeyT: Copy,
    T: Copy,
>(
    p1: __priority_tag_1,
    __with_key: _WithKey,
    p3: _WithoutKey,
    __arg: *mut _KeyT,
) -> pair<T, bool>
where
    _WithKey: CallWithKeyBuiltinPointerType<_KeyT, *mut _KeyT, T>,
{
    <_WithKey as CallWithKeyBuiltinPointerType<_KeyT, *mut _KeyT, T>>::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_emplace_unique_closure<
    _WithKey: Copy,
    _WithoutKey: Copy,
    _KeyT: Copy,
    T: Copy,
>(
    p1: __priority_tag_1,
    __with_key: _WithKey,
    p3: _WithoutKey,
    __arg: *const _KeyT,
) -> pair<T, bool>
where
    _WithKey: CallWithKeyBuiltinPointerType<_KeyT, *const _KeyT, T>,
{
    <_WithKey as CallWithKeyBuiltinPointerType<_KeyT, *const _KeyT, T>>::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_insert_range_unique_closure<_KeyT: Copy, T: Copy>(
    p1: __priority_tag_1,
    __with_key: TreeInsertRangeUniqueClosure<_KeyT, T>,
    p3: TreeInsertRangeUniqueClosure_2<_KeyT, T>,
    __arg: *const _KeyT,
) where
    TreeInsertRangeUniqueClosure<_KeyT, T>: CallWithKeyType<_KeyT>,
{
    <TreeInsertRangeUniqueClosure<_KeyT, T> as CallWithKeyType<_KeyT>>::call(&raw const __with_key, __arg, __arg);
}

pub unsafe fn __try_key_extraction_impl_i32<T: Copy>(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const i32, *const i32) -> PairI32TreeIterator + Copy,
    p3: impl Fn(T) -> PairI32TreeIterator + Copy,
    __arg: *const i32,
) -> PairI32TreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_i32_move(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const i32, *mut i32) -> PairI32TreeIterator + Copy,
    p3: impl Fn(i32) -> PairI32TreeIterator + Copy,
    __arg: *mut i32,
) -> PairI32TreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_string_move(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const string, *mut string) -> PairStringTreeIterator + Copy,
    p3: impl Fn(*mut string) -> PairStringTreeIterator + Copy,
    __arg: *mut string,
) -> PairStringTreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_string(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const string, *const string) + Copy,
    p3: impl Fn(*const string) + Copy,
    __arg: *const string,
) {
    __with_key(__arg, __arg);
}

pub unsafe fn __try_key_extraction_impl_u32<T: Copy>(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const u32, *const u32) -> PairU32TreeIterator + Copy,
    p3: impl Fn(T) -> PairU32TreeIterator + Copy,
    __arg: *const u32,
) -> PairU32TreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_u32_move<T: Copy>(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const u32, *mut u32) -> PairU32TreeIterator + Copy,
    p3: impl Fn(T) -> PairU32TreeIterator + Copy,
    __arg: *mut u32,
) -> PairU32TreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_usize(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const usize, *mut usize) -> PairUsizeTreeIterator + Copy,
    p3: impl Fn(usize) -> PairUsizeTreeIterator + Copy,
    __arg: *mut usize,
) -> PairUsizeTreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_region_allocator_region(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const *mut RegionAllocatorRegion,
        *const *mut RegionAllocatorRegion,
    ) -> PairRegionAllocatorRegionTreeIterator
    + Copy,
    p3: impl Fn(*mut RegionAllocatorRegion) -> PairRegionAllocatorRegionTreeIterator + Copy,
    __arg: *const *mut RegionAllocatorRegion,
) -> PairRegionAllocatorRegionTreeIterator {
    __with_key(__arg, __arg)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_instruction_operand<T: Copy>(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const InstructionOperand, *const InstructionOperand) -> PairInstructionOperandTreeIterator + Copy,
    p3: impl Fn(T) -> PairInstructionOperandTreeIterator + Copy,
    __arg: *const InstructionOperand,
) -> PairInstructionOperandTreeIterator {
    __with_key(__arg, __arg)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_node<T: Copy>(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const *mut Node, *const *mut Node) -> PairNodeTreeIterator + Copy,
    p3: impl Fn(T) -> PairNodeTreeIterator + Copy,
    __arg: *const *mut Node,
) -> PairNodeTreeIterator {
    __with_key(__arg, __arg)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_op_index<T: Copy>(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const OpIndex, *const OpIndex) -> PairOpIndexTreeIterator + Copy,
    p3: impl Fn(T) -> PairOpIndexTreeIterator + Copy,
    __arg: *const OpIndex,
) -> PairOpIndexTreeIterator {
    __with_key(__arg, __arg)
}

impl<_WithKey: Copy, _WithoutKey: Copy, _KeyT: Copy, T: Copy>
    TryKeyExtractionImpl<_WithKey, _WithoutKey, *const _KeyT, T, _KeyT, pair<T, bool>, *const _KeyT, ()>
    for __priority_tag_1
where
    _WithKey: CallWithKeyBuiltinPointerType<_KeyT, *const _KeyT, T>,
{
    #[inline(always)]
    unsafe fn __try_key_extraction_impl(
        p1: Self,
        __with_key: _WithKey,
        p3: _WithoutKey,
        __arg: *const _KeyT,
    ) -> pair<T, bool> {
        __try_key_extraction_impl_emplace_unique_closure::<_WithKey, _WithoutKey, _KeyT, T>(p1, __with_key, p3, __arg)
    }
}

pub trait CallWithKeyUsize<T, U, V>: Sized {
    unsafe fn call(
        this: *const Self,
        __key: *const T,
        __args2: *mut pair<T, U>,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, V>, pair<T, V>>>, bool>;
}

pub trait CallWithKeyString<T, U, V, W>: Sized {
    unsafe fn call(this: *const Self, __key: *const T, __args2: *mut pair<T, U>) -> pair<V, bool>;
}

pub unsafe fn __try_key_extraction_impl_pair<
    _KeyT: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
>(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosure<
        __hash_value_type<_KeyT, T>,
        U,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, W>,
        X,
        pair<_KeyT, Y>,
        Z,
    >,
    p3: impl Fn(T2) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool> + Copy,
    __arg: *mut pair<_KeyT, Y>,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    HashTableEmplaceUniqueClosure<
        __hash_value_type<_KeyT, T>,
        U,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, W>,
        X,
        pair<_KeyT, Y>,
        Z,
    >: CallWithKeyUsize<_KeyT, Y, T>,
{
    <HashTableEmplaceUniqueClosure<
        __hash_value_type<_KeyT, T>,
        U,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, W>,
        X,
        pair<_KeyT, Y>,
        Z,
    > as CallWithKeyUsize<_KeyT, Y, T>>::call(&raw const __with_key, &raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_pair_pair<
    _WithKey: Copy,
    _WithoutKey: Copy,
    _KeyT: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
>(
    p1: __priority_tag_1,
    __with_key: _WithKey,
    p3: _WithoutKey,
    __arg: *mut pair<_KeyT, T>,
) -> pair<U, bool>
where
    _WithKey: CallWithKeyString<_KeyT, T, U, V>,
{
    <_WithKey as CallWithKeyString<_KeyT, T, U, V>>::call(&raw const __with_key, &raw const (*__arg).first, __arg)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_pair_i32_hash_value_type<T: Copy>(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosure<
        __hash_value_type<i32, unique_ptr<T, default_delete<T>>>,
        __unordered_map_hasher<i32, pair<i32, unique_ptr<T, default_delete<T>>>, functional::hash<i32>, equal_to<i32>>,
        __unordered_map_equal<i32, pair<i32, unique_ptr<T, default_delete<T>>>, equal_to<i32>, functional::hash<i32>>,
        allocator<pair<i32, unique_ptr<T, default_delete<T>>>>,
        pair<i32, unique_ptr<T, default_delete<T>>>,
        __hash_table<
            __hash_value_type<i32, unique_ptr<T, default_delete<T>>>,
            __unordered_map_hasher<
                i32,
                pair<i32, unique_ptr<T, default_delete<T>>>,
                functional::hash<i32>,
                equal_to<i32>,
            >,
            __unordered_map_equal<
                i32,
                pair<i32, unique_ptr<T, default_delete<T>>>,
                equal_to<i32>,
                functional::hash<i32>,
            >,
            pair<i32, unique_ptr<T, default_delete<T>>>,
        >,
    >,
    p3: impl Fn(
        *mut pair<i32, unique_ptr<T, default_delete<T>>>,
    ) -> pair<
        __hash_iterator<
            *mut __hash_node<
                __hash_value_type<i32, unique_ptr<T, default_delete<T>>>,
                pair<i32, unique_ptr<T, default_delete<T>>>,
            >,
        >,
        bool,
    > + Copy,
    __arg: *mut pair<i32, unique_ptr<T, default_delete<T>>>,
) -> pair<
    __hash_iterator<
        *mut __hash_node<
            __hash_value_type<i32, unique_ptr<T, default_delete<T>>>,
            pair<i32, unique_ptr<T, default_delete<T>>>,
        >,
    >,
    bool,
>
where
    unique_ptr_2<
        __hash_node<
            __hash_value_type<i32, unique_ptr<T, default_delete<T>>>,
            pair<i32, unique_ptr<T, default_delete<T>>>,
        >,
        __hash_node_destructor<
            allocator<
                __hash_node<
                    __hash_value_type<i32, unique_ptr<T, default_delete<T>>>,
                    pair<i32, unique_ptr<T, default_delete<T>>>,
                >,
            >,
        >,
    >: rt::Destroy,
{
    HashTableEmplaceUniqueClosure::<
        __hash_value_type<i32, unique_ptr<T, default_delete<T>>>,
        __unordered_map_hasher<i32, pair<i32, unique_ptr<T, default_delete<T>>>, functional::hash<i32>, equal_to<i32>>,
        __unordered_map_equal<i32, pair<i32, unique_ptr<T, default_delete<T>>>, equal_to<i32>, functional::hash<i32>>,
        allocator<pair<i32, unique_ptr<T, default_delete<T>>>>,
        pair<i32, unique_ptr<T, default_delete<T>>>,
        __hash_table<
            __hash_value_type<i32, unique_ptr<T, default_delete<T>>>,
            __unordered_map_hasher<
                i32,
                pair<i32, unique_ptr<T, default_delete<T>>>,
                functional::hash<i32>,
                equal_to<i32>,
            >,
            __unordered_map_equal<
                i32,
                pair<i32, unique_ptr<T, default_delete<T>>>,
                equal_to<i32>,
                functional::hash<i32>,
            >,
            pair<i32, unique_ptr<T, default_delete<T>>>,
        >,
    >::call(&raw const __with_key, &raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_pair_i32_value_type<T: Copy>(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const i32, *mut pair<i32, i32>) -> PairI32ValueTypeI32 + Copy,
    p3: impl Fn(T) -> PairI32ValueTypeI32 + Copy,
    __arg: *mut pair<i32, i32>,
) -> PairI32ValueTypeI32 {
    __with_key(&raw const (*__arg).first, __arg)
}

#[cfg(feature = "unittests")]
pub unsafe fn __try_key_extraction_impl_pair_string(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const string, *mut pair<string, value::Value>) -> PairStringValueTypeValue + Copy,
    p3: impl Fn(*mut pair<string, value::Value>) -> PairStringValueTypeValue + Copy,
    __arg: *mut pair<string, value::Value>,
) -> PairStringValueTypeValue {
    __with_key(&raw const (*__arg).first, __arg)
}

impl<_WithKey: Copy, _WithoutKey: Copy, _KeyT: Copy, T: Copy, U: Copy, V: Copy>
    TryKeyExtractionImpl<_WithKey, _WithoutKey, *mut pair<_KeyT, T>, U, _KeyT, pair<U, bool>, pair<_KeyT, T>, V>
    for __priority_tag_1
where
    _WithKey: CallWithKeyString<_KeyT, T, U, V>,
{
    #[inline(always)]
    unsafe fn __try_key_extraction_impl(
        p1: Self,
        __with_key: _WithKey,
        p3: _WithoutKey,
        __arg: *mut pair<_KeyT, T>,
    ) -> pair<U, bool> {
        __try_key_extraction_impl_pair_pair::<_WithKey, _WithoutKey, _KeyT, T, U, V>(p1, __with_key, p3, __arg)
    }
}

pub trait CallWithKeyI32<T, U, V, W>: Sized {
    unsafe fn call(
        this: *const Self,
        __key: *const T,
        __args2: U,
        __args2_2: V,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, W>, pair<T, W>>>, bool>;
}

pub unsafe fn __try_key_extraction_impl_with_arg2_2<
    _KeyT: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    _Arg2: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
>(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosure_2<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
        V,
        *const _KeyT,
        _Arg2,
        W,
    >,
    p3: impl Fn(X, Y) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool> + Copy,
    __arg1: *const _KeyT,
    __arg2: Z,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    HashTableEmplaceUniqueClosure_2<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
        V,
        *const _KeyT,
        _Arg2,
        W,
    >: CallWithKeyI32<_KeyT, *const _KeyT, Z, T>,
{
    <HashTableEmplaceUniqueClosure_2<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
        V,
        *const _KeyT,
        _Arg2,
        W,
    > as CallWithKeyI32<_KeyT, *const _KeyT, Z, T>>::call(&raw const __with_key, __arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2<
    _KeyT: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    _Arg1: Copy,
    _Arg2: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
>(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosure_2<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>,
        W,
        _Arg1,
        _Arg2,
        X,
    >,
    p3: impl Fn(Y, Z) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool> + Copy,
    __arg1: *mut _KeyT,
    __arg2: *mut T2,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    HashTableEmplaceUniqueClosure_2<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>,
        W,
        _Arg1,
        _Arg2,
        X,
    >: CallWithKeyI32<_KeyT, *mut _KeyT, *mut T2, T>,
{
    <HashTableEmplaceUniqueClosure_2<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>,
        W,
        _Arg1,
        _Arg2,
        X,
    > as CallWithKeyI32<_KeyT, *mut _KeyT, *mut T2, T>>::call(&raw const __with_key, __arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_i32_i32<T: Copy>(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const i32, *const i32, *const i32) -> PairI32ValueTypeI32 + Copy,
    p3: impl Fn(T, T) -> PairI32ValueTypeI32 + Copy,
    __arg1: *const i32,
    __arg2: *const i32,
) -> PairI32ValueTypeI32 {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_with_arg2_i32<T: Copy>(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const i32, *mut i32, *mut i32) -> PairI32ValueTypeI32 + Copy,
    p3: impl Fn(T, T) -> PairI32ValueTypeI32 + Copy,
    __arg1: *mut i32,
    __arg2: *mut i32,
) -> PairI32ValueTypeI32 {
    __with_key(__arg1, __arg1, __arg2)
}

#[cfg(feature = "torque_base")]
pub unsafe fn __try_key_extraction_impl_with_arg2_string<T: Copy, _Arg2: Copy>(
    p1: __priority_tag_1,
    __with_key: TreeEmplaceUniqueClosureStringPair<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, less<string>>,
        allocator<pair<string, T>>,
        *const string,
        _Arg2,
    >,
    p3: TreeEmplaceUniqueClosureStringPair_2<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, less<string>>,
        allocator<pair<string, T>>,
        *const string,
        _Arg2,
    >,
    __arg1: *const string,
    __arg2: *mut T,
) -> pair<__tree_iterator<__value_type<string, T>, *mut __tree_node<__value_type<string, T>, pair<string, T>>>, bool>
where
    unique_ptr_2<
        __tree_node<__value_type<string, T>, pair<string, T>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
    >: rt::Destroy,
{
    TreeEmplaceUniqueClosureStringPair::<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, less<string>>,
        allocator<pair<string, T>>,
        *const string,
        _Arg2,
    >::call::<
        *mut T,
        unique_ptr_2<
            __tree_node<__value_type<string, T>, pair<string, T>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
        >,
    >(&raw const __with_key, __arg1, __arg1, __arg2)
}

#[cfg(feature = "torque_base")]
pub unsafe fn __try_key_extraction_impl_with_arg2_string_ref<T: Copy, _Arg2: Copy, U: Copy, V: Copy>(
    p1: __priority_tag_1,
    __with_key: TreeEmplaceUniqueClosureStringPair<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, less<string>>,
        allocator<pair<string, T>>,
        *mut string,
        _Arg2,
    >,
    p3: TreeEmplaceUniqueClosureStringPair_2<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, less<string>>,
        allocator<pair<string, T>>,
        *mut string,
        _Arg2,
    >,
    __arg1: *mut string,
    __arg2: U,
) -> pair<__tree_iterator<__value_type<string, T>, *mut __tree_node<__value_type<string, T>, pair<string, T>>>, bool>
where
    V: rt::Destroy
        + tree::NewWithP<
            __tree_node<__value_type<string, T>, pair<string, T>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
        > + Deref<
            __tree_node<__value_type<string, T>, pair<string, T>>,
            *mut __tree_node<__value_type<string, T>, pair<string, T>>,
        > + GetDeleter<__tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>>
        + tree::Get<__tree_node<__value_type<string, T>, pair<string, T>>>
        + Release<__tree_node<__value_type<string, T>, pair<string, T>>>,
    __tree_node<__value_type<string, T>, pair<string, T>>:
        ConstructWithNaString<*mut string, U, allocator<__tree_node<__value_type<string, T>, pair<string, T>>>, _Arg2>,
{
    TreeEmplaceUniqueClosureStringPair::<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, less<string>>,
        allocator<pair<string, T>>,
        *mut string,
        _Arg2,
    >::call::<U, V>(&raw const __with_key, __arg1, __arg1, __arg2)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_with_arg2_u32<_Arg2: Copy>(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosure_2<
        __hash_value_type<u32, _Arg2>,
        __unordered_map_hasher<u32, pair<u32, _Arg2>, functional::hash<u32>, equal_to<u32>>,
        __unordered_map_equal<u32, pair<u32, _Arg2>, equal_to<u32>, functional::hash<u32>>,
        allocator<pair<u32, _Arg2>>,
        *mut u32,
        _Arg2,
        __hash_table<
            __hash_value_type<u32, _Arg2>,
            __unordered_map_hasher<u32, pair<u32, _Arg2>, functional::hash<u32>, equal_to<u32>>,
            __unordered_map_equal<u32, pair<u32, _Arg2>, equal_to<u32>, functional::hash<u32>>,
            pair<u32, _Arg2>,
        >,
    >,
    p3: impl Fn(
        *mut u32,
        *mut _Arg2,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<u32, _Arg2>, pair<u32, _Arg2>>>, bool>
    + Copy,
    __arg1: *mut u32,
    __arg2: *mut _Arg2,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<u32, _Arg2>, pair<u32, _Arg2>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<u32, _Arg2>, pair<u32, _Arg2>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<u32, _Arg2>, pair<u32, _Arg2>>>>,
    >: rt::Destroy,
    *mut pair<u32, _Arg2>: ConstructAt<u32, *mut _Arg2, *mut u32, _Arg2>,
{
    HashTableEmplaceUniqueClosure_2::<
        __hash_value_type<u32, _Arg2>,
        __unordered_map_hasher<u32, pair<u32, _Arg2>, functional::hash<u32>, equal_to<u32>>,
        __unordered_map_equal<u32, pair<u32, _Arg2>, equal_to<u32>, functional::hash<u32>>,
        allocator<pair<u32, _Arg2>>,
        *mut u32,
        _Arg2,
        __hash_table<
            __hash_value_type<u32, _Arg2>,
            __unordered_map_hasher<u32, pair<u32, _Arg2>, functional::hash<u32>, equal_to<u32>>,
            __unordered_map_equal<u32, pair<u32, _Arg2>, equal_to<u32>, functional::hash<u32>>,
            pair<u32, _Arg2>,
        >,
    >::call_u32(&raw const __with_key, __arg1, __arg1, __arg2)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_with_arg2_usize(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const usize, *mut usize, *mut *mut JitPage) -> PairUsizeValueTypeJitPage + Copy,
    p3: impl Fn(*mut usize, *mut *mut JitPage) -> PairUsizeValueTypeJitPage + Copy,
    __arg1: *mut usize,
    __arg2: *mut *mut JitPage,
) -> PairUsizeValueTypeJitPage {
    __with_key(__arg1, __arg1, __arg2)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_with_arg2_builtin_unordered_map<T: Copy>(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosure_2<
        __hash_value_type<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
        __unordered_map_hasher<
            Builtin,
            pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
            functional::hash<i32>,
            equal_to<i32>,
        >,
        __unordered_map_equal<
            Builtin,
            pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
            equal_to<i32>,
            functional::hash<i32>,
        >,
        allocator<pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>>,
        *mut Builtin,
        unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>,
        __hash_table<
            __hash_value_type<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
            __unordered_map_hasher<
                Builtin,
                pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
                functional::hash<i32>,
                equal_to<i32>,
            >,
            __unordered_map_equal<
                Builtin,
                pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
                equal_to<i32>,
                functional::hash<i32>,
            >,
            pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
        >,
    >,
    p3: impl Fn(
        *mut Builtin,
        *mut unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>,
    ) -> pair<
        __hash_iterator<
            *mut __hash_node<
                __hash_value_type<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
                pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
            >,
        >,
        bool,
    > + Copy,
    __arg1: *mut Builtin,
    __arg2: *mut unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>,
) -> pair<
    __hash_iterator<
        *mut __hash_node<
            __hash_value_type<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
            pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
        >,
    >,
    bool,
>
where
    unique_ptr_2<
        __hash_node<
            __hash_value_type<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
            pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
        >,
        __hash_node_destructor<
            allocator<
                __hash_node<
                    __hash_value_type<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
                    pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
                >,
            >,
        >,
    >: rt::Destroy,
{
    HashTableEmplaceUniqueClosure_2::<
        __hash_value_type<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
        __unordered_map_hasher<
            Builtin,
            pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
            functional::hash<i32>,
            equal_to<i32>,
        >,
        __unordered_map_equal<
            Builtin,
            pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
            equal_to<i32>,
            functional::hash<i32>,
        >,
        allocator<pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>>,
        *mut Builtin,
        unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>,
        __hash_table<
            __hash_value_type<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
            __unordered_map_hasher<
                Builtin,
                pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
                functional::hash<i32>,
                equal_to<i32>,
            >,
            __unordered_map_equal<
                Builtin,
                pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
                equal_to<i32>,
                functional::hash<i32>,
            >,
            pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
        >,
    >::call_builtin(&raw const __with_key, __arg1, __arg1, __arg2)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_with_arg2_builtin<T: Copy, U: Copy, V: Copy>(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosure_2<
        __hash_value_type<Builtin, T>,
        __unordered_map_hasher<Builtin, pair<Builtin, T>, functional::hash<i32>, equal_to<i32>>,
        __unordered_map_equal<Builtin, pair<Builtin, T>, equal_to<i32>, functional::hash<i32>>,
        allocator<pair<Builtin, T>>,
        *mut Builtin,
        *mut U,
        __hash_table<
            __hash_value_type<Builtin, T>,
            __unordered_map_hasher<Builtin, pair<Builtin, T>, functional::hash<i32>, equal_to<i32>>,
            __unordered_map_equal<Builtin, pair<Builtin, T>, equal_to<i32>, functional::hash<i32>>,
            pair<Builtin, T>,
        >,
    >,
    p3: impl Fn(
        Builtin,
        V,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<Builtin, T>, pair<Builtin, T>>>, bool>
    + Copy,
    __arg1: *mut Builtin,
    __arg2: *mut V,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<Builtin, T>, pair<Builtin, T>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<Builtin, T>, pair<Builtin, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<Builtin, T>, pair<Builtin, T>>>>,
    >: rt::Destroy,
    *mut pair<Builtin, T>: ConstructAt<Builtin, V, *mut Builtin, *mut U>,
{
    HashTableEmplaceUniqueClosure_2::<
        __hash_value_type<Builtin, T>,
        __unordered_map_hasher<Builtin, pair<Builtin, T>, functional::hash<i32>, equal_to<i32>>,
        __unordered_map_equal<Builtin, pair<Builtin, T>, equal_to<i32>, functional::hash<i32>>,
        allocator<pair<Builtin, T>>,
        *mut Builtin,
        *mut U,
        __hash_table<
            __hash_value_type<Builtin, T>,
            __unordered_map_hasher<Builtin, pair<Builtin, T>, functional::hash<i32>, equal_to<i32>>,
            __unordered_map_equal<Builtin, pair<Builtin, T>, equal_to<i32>, functional::hash<i32>>,
            pair<Builtin, T>,
        >,
    >::call_builtin::<V>(&raw const __with_key, __arg1, __arg1, __arg2)
}

#[cfg(feature = "torque_base")]
impl<T: Copy, _Arg2: Copy>
    TryKeyExtractionImplWithArg1<
        T,
        *const string,
        _Arg2,
        *mut T,
        pair<
            __tree_iterator<__value_type<string, T>, *mut __tree_node<__value_type<string, T>, pair<string, T>>>,
            bool,
        >,
        TreeEmplaceUniqueClosureStringPair<
            __value_type<string, T>,
            __map_value_compare<string, pair<string, T>, less<string>>,
            allocator<pair<string, T>>,
            *const string,
            _Arg2,
        >,
        TreeEmplaceUniqueClosureStringPair_2<
            __value_type<string, T>,
            __map_value_compare<string, pair<string, T>, less<string>>,
            allocator<pair<string, T>>,
            *const string,
            _Arg2,
        >,
        (),
    > for __priority_tag_1
where
    unique_ptr_2<
        __tree_node<__value_type<string, T>, pair<string, T>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
    >: rt::Destroy,
{
    #[inline(always)]
    unsafe fn __try_key_extraction_impl(
        p1: Self,
        __with_key: TreeEmplaceUniqueClosureStringPair<
            __value_type<string, T>,
            __map_value_compare<string, pair<string, T>, less<string>>,
            allocator<pair<string, T>>,
            *const string,
            _Arg2,
        >,
        p3: TreeEmplaceUniqueClosureStringPair_2<
            __value_type<string, T>,
            __map_value_compare<string, pair<string, T>, less<string>>,
            allocator<pair<string, T>>,
            *const string,
            _Arg2,
        >,
        __arg1: *const string,
        __arg2: *mut T,
    ) -> pair<__tree_iterator<__value_type<string, T>, *mut __tree_node<__value_type<string, T>, pair<string, T>>>, bool>
    {
        __try_key_extraction_impl_with_arg2_string::<T, _Arg2>(p1, __with_key, p3, __arg1, __arg2)
    }
}

#[cfg(feature = "torque_base")]
impl<T: Copy, _Arg2: Copy, U: Copy, V: Copy>
    TryKeyExtractionImplWithArg1<
        T,
        *mut string,
        _Arg2,
        U,
        pair<
            __tree_iterator<__value_type<string, T>, *mut __tree_node<__value_type<string, T>, pair<string, T>>>,
            bool,
        >,
        TreeEmplaceUniqueClosureStringPair<
            __value_type<string, T>,
            __map_value_compare<string, pair<string, T>, less<string>>,
            allocator<pair<string, T>>,
            *mut string,
            _Arg2,
        >,
        TreeEmplaceUniqueClosureStringPair_2<
            __value_type<string, T>,
            __map_value_compare<string, pair<string, T>, less<string>>,
            allocator<pair<string, T>>,
            *mut string,
            _Arg2,
        >,
        V,
    > for __priority_tag_1
where
    V: rt::Destroy
        + tree::NewWithP<
            __tree_node<__value_type<string, T>, pair<string, T>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
        > + Deref<
            __tree_node<__value_type<string, T>, pair<string, T>>,
            *mut __tree_node<__value_type<string, T>, pair<string, T>>,
        > + GetDeleter<__tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>>
        + tree::Get<__tree_node<__value_type<string, T>, pair<string, T>>>
        + Release<__tree_node<__value_type<string, T>, pair<string, T>>>,
    __tree_node<__value_type<string, T>, pair<string, T>>:
        ConstructWithNaString<*mut string, U, allocator<__tree_node<__value_type<string, T>, pair<string, T>>>, _Arg2>,
{
    #[inline(always)]
    unsafe fn __try_key_extraction_impl(
        p1: Self,
        __with_key: TreeEmplaceUniqueClosureStringPair<
            __value_type<string, T>,
            __map_value_compare<string, pair<string, T>, less<string>>,
            allocator<pair<string, T>>,
            *mut string,
            _Arg2,
        >,
        p3: TreeEmplaceUniqueClosureStringPair_2<
            __value_type<string, T>,
            __map_value_compare<string, pair<string, T>, less<string>>,
            allocator<pair<string, T>>,
            *mut string,
            _Arg2,
        >,
        __arg1: *mut string,
        __arg2: U,
    ) -> pair<__tree_iterator<__value_type<string, T>, *mut __tree_node<__value_type<string, T>, pair<string, T>>>, bool>
    {
        __try_key_extraction_impl_with_arg2_string_ref::<T, _Arg2, U, V>(p1, __with_key, p3, __arg1, __arg2)
    }
}

pub trait CallWithKeyI32PiecewiseConstructT<T, _Args1, _Args2, U, V>: Sized {
    unsafe fn call(
        this: *const Self,
        __key: *const T,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut _Args1,
        __args2_3: *mut _Args2,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool>;
}

pub trait CallWithKeyStringPiecewiseConstructT<T, U, V, W, X>: Sized {
    unsafe fn call(
        this: *const Self,
        __key: *const T,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut U,
        __args2_3: *mut tuple_0,
    ) -> pair<V, bool>;
}

#[cfg(feature = "torque_base")]
pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_value_type<_KeyT: Copy, T: Copy>(
    p1: __priority_tag_1,
    __with_key: TreeEmplaceUniqueClosure_3<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
        allocator<pair<_KeyT, T>>,
        tuple_1<*const _KeyT>,
    >,
    p3: TreeEmplaceUniqueClosure_4<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
        allocator<pair<_KeyT, T>>,
        tuple_1<*const _KeyT>,
    >,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const _KeyT>,
    __tuple2: *mut tuple_0,
) -> pair<__tree_iterator<__value_type<_KeyT, T>, *mut __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    unique_ptr_2<
        __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>>,
    >: rt::Destroy,
    __lazy_compare_result<functional::LessVoid, _KeyT>: Less_3 + Greater_3,
    __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>:
        ConstructWithNaFn<_KeyT, allocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>, tuple_1<*const _KeyT>>,
{
    TreeEmplaceUniqueClosure_3::<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
        allocator<pair<_KeyT, T>>,
        tuple_1<*const _KeyT>,
    >::call_2(&raw const __with_key, get_mut_tuple_ref_2::<_KeyT>(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t<
    _KeyT: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    _Tuple2: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    T2_2: Copy,
>(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>,
        W,
        tuple_1<*const _KeyT>,
        _Tuple2,
        X,
    >,
    p3: impl Fn(Y, Z, T2) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const _KeyT>,
    __tuple2: *mut _Tuple2,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>,
        W,
        tuple_1<*const _KeyT>,
        _Tuple2,
        X,
    >: CallWithKeyI32PiecewiseConstructT<_KeyT, tuple_1<*const _KeyT>, _Tuple2, T, T2_2>,
{
    <HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>,
        W,
        tuple_1<*const _KeyT>,
        _Tuple2,
        X,
    > as CallWithKeyI32PiecewiseConstructT<_KeyT, tuple_1<*const _KeyT>, _Tuple2, T, T2_2>>::call(
        &raw const __with_key,
        get_mut_tuple_ref_2::<_KeyT>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_basic_block<T: Copy>(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
        __unordered_map_hasher<
            *const BasicBlock,
            pair<*const BasicBlock, vector<T, allocator<T>>>,
            HashPtr<*const BasicBlock>,
            equal_to<*const BasicBlock>,
        >,
        __unordered_map_equal<
            *const BasicBlock,
            pair<*const BasicBlock, vector<T, allocator<T>>>,
            equal_to<*const BasicBlock>,
            HashPtr<*const BasicBlock>,
        >,
        allocator<pair<*const BasicBlock, vector<T, allocator<T>>>>,
        tuple_1<*const *const BasicBlock>,
        tuple_0,
        __hash_table<
            __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
            __unordered_map_hasher<
                *const BasicBlock,
                pair<*const BasicBlock, vector<T, allocator<T>>>,
                HashPtr<*const BasicBlock>,
                equal_to<*const BasicBlock>,
            >,
            __unordered_map_equal<
                *const BasicBlock,
                pair<*const BasicBlock, vector<T, allocator<T>>>,
                equal_to<*const BasicBlock>,
                HashPtr<*const BasicBlock>,
            >,
            pair<*const BasicBlock, vector<T, allocator<T>>>,
        >,
    >,
    p3: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const *const BasicBlock>,
        *mut tuple_0,
    ) -> pair<
        __hash_iterator<
            *mut __hash_node<
                __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                pair<*const BasicBlock, vector<T, allocator<T>>>,
            >,
        >,
        bool,
    > + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const *const BasicBlock>,
    __tuple2: *mut tuple_0,
) -> pair<
    __hash_iterator<
        *mut __hash_node<
            __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
            pair<*const BasicBlock, vector<T, allocator<T>>>,
        >,
    >,
    bool,
>
where
    unique_ptr_2<
        __hash_node<
            __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
            pair<*const BasicBlock, vector<T, allocator<T>>>,
        >,
        __hash_node_destructor<
            allocator<
                __hash_node<
                    __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                    pair<*const BasicBlock, vector<T, allocator<T>>>,
                >,
            >,
        >,
    >: rt::Destroy,
{
    HashTableEmplaceUniqueClosureTuple::<
        __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
        __unordered_map_hasher<
            *const BasicBlock,
            pair<*const BasicBlock, vector<T, allocator<T>>>,
            HashPtr<*const BasicBlock>,
            equal_to<*const BasicBlock>,
        >,
        __unordered_map_equal<
            *const BasicBlock,
            pair<*const BasicBlock, vector<T, allocator<T>>>,
            equal_to<*const BasicBlock>,
            HashPtr<*const BasicBlock>,
        >,
        allocator<pair<*const BasicBlock, vector<T, allocator<T>>>>,
        tuple_1<*const *const BasicBlock>,
        tuple_0,
        __hash_table<
            __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
            __unordered_map_hasher<
                *const BasicBlock,
                pair<*const BasicBlock, vector<T, allocator<T>>>,
                HashPtr<*const BasicBlock>,
                equal_to<*const BasicBlock>,
            >,
            __unordered_map_equal<
                *const BasicBlock,
                pair<*const BasicBlock, vector<T, allocator<T>>>,
                equal_to<*const BasicBlock>,
                HashPtr<*const BasicBlock>,
            >,
            pair<*const BasicBlock, vector<T, allocator<T>>>,
        >,
    >::call_basic_block(
        &raw const __with_key,
        get_mut_tuple_ref_2::<*const BasicBlock>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_hash_value_type<
    _KeyT: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    _Tuple2: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    T2_2: Copy,
>(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>,
        W,
        tuple_1_2<*mut _KeyT>,
        _Tuple2,
        X,
    >,
    p3: impl Fn(Y, Z, T2) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1_2<*mut _KeyT>,
    __tuple2: *mut _Tuple2,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>,
        W,
        tuple_1_2<*mut _KeyT>,
        _Tuple2,
        X,
    >: CallWithKeyI32PiecewiseConstructT<_KeyT, tuple_1_2<*mut _KeyT>, _Tuple2, T, T2_2>,
{
    <HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>,
        W,
        tuple_1_2<*mut _KeyT>,
        _Tuple2,
        X,
    > as CallWithKeyI32PiecewiseConstructT<_KeyT, tuple_1_2<*mut _KeyT>, _Tuple2, T, T2_2>>::call(
        &raw const __with_key,
        get_mut_tuple_ref_3::<_KeyT>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_pair_tuple<
    _WithKey: Copy,
    _WithoutKey: Copy,
    _KeyT: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
>(
    p1: __priority_tag_1,
    __with_key: _WithKey,
    p3: _WithoutKey,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const _KeyT>,
    __tuple2: *mut tuple_0,
) -> pair<T, bool>
where
    _WithKey: CallWithKeyStringPiecewiseConstructT<_KeyT, tuple_1<*const _KeyT>, T, U, V>,
{
    <_WithKey as CallWithKeyStringPiecewiseConstructT<_KeyT, tuple_1<*const _KeyT>, T, U, V>>::call(
        &raw const __with_key,
        get_mut_tuple_ref_2::<_KeyT>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_pair_move<
    _WithKey: Copy,
    _WithoutKey: Copy,
    _KeyT: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
>(
    p1: __priority_tag_1,
    __with_key: _WithKey,
    p3: _WithoutKey,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1_2<*mut _KeyT>,
    __tuple2: *mut tuple_0,
) -> pair<T, bool>
where
    _WithKey: CallWithKeyStringPiecewiseConstructT<_KeyT, tuple_1_2<*mut _KeyT>, T, U, V>,
{
    <_WithKey as CallWithKeyStringPiecewiseConstructT<_KeyT, tuple_1_2<*mut _KeyT>, T, U, V>>::call(
        &raw const __with_key,
        get_mut_tuple_ref_3::<_KeyT>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_i32_tuple<T: Copy, U: Copy>(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<i32, T>,
        __unordered_map_hasher<i32, pair<i32, T>, functional::hash<i32>, equal_to<i32>>,
        __unordered_map_equal<i32, pair<i32, T>, equal_to<i32>, functional::hash<i32>>,
        allocator<pair<i32, T>>,
        tuple_1<*const i32>,
        tuple_0,
        __hash_table<
            __hash_value_type<i32, T>,
            __unordered_map_hasher<i32, pair<i32, T>, functional::hash<i32>, equal_to<i32>>,
            __unordered_map_equal<i32, pair<i32, T>, equal_to<i32>, functional::hash<i32>>,
            pair<i32, T>,
        >,
    >,
    p3: impl Fn(
        piecewise_construct_t,
        tuple_1<*const i32>,
        tuple_0,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<i32, T>, pair<i32, T>>>, bool>
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const i32>,
    __tuple2: *mut tuple_0,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<i32, T>, pair<i32, T>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<i32, T>, pair<i32, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<i32, T>, pair<i32, T>>>>,
    >: rt::Destroy,
    *mut __hash_node<__hash_value_type<i32, T>, pair<i32, T>>: ConstructAtSimd128ReplaceLaneOp<
            usize,
            allocator<__hash_node<__hash_value_type<i32, T>, pair<i32, T>>>,
            piecewise_construct_t,
            tuple_1<*const i32>,
            tuple_0,
            U,
        >,
{
    HashTableEmplaceUniqueClosureTuple::<
        __hash_value_type<i32, T>,
        __unordered_map_hasher<i32, pair<i32, T>, functional::hash<i32>, equal_to<i32>>,
        __unordered_map_equal<i32, pair<i32, T>, equal_to<i32>, functional::hash<i32>>,
        allocator<pair<i32, T>>,
        tuple_1<*const i32>,
        tuple_0,
        __hash_table<
            __hash_value_type<i32, T>,
            __unordered_map_hasher<i32, pair<i32, T>, functional::hash<i32>, equal_to<i32>>,
            __unordered_map_equal<i32, pair<i32, T>, equal_to<i32>, functional::hash<i32>>,
            pair<i32, T>,
        >,
    >::call::<U>(&raw const __with_key, get_mut_tuple_ref_2::<i32>(__tuple1), __pc, __tuple1, __tuple2)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_i32_move<T: Copy, U: Copy>(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<i32, T>,
        __unordered_map_hasher<i32, pair<i32, T>, functional::hash<i32>, equal_to<i32>>,
        __unordered_map_equal<i32, pair<i32, T>, equal_to<i32>, functional::hash<i32>>,
        allocator<pair<i32, T>>,
        tuple_1_2<*mut i32>,
        tuple_0,
        __hash_table<
            __hash_value_type<i32, T>,
            __unordered_map_hasher<i32, pair<i32, T>, functional::hash<i32>, equal_to<i32>>,
            __unordered_map_equal<i32, pair<i32, T>, equal_to<i32>, functional::hash<i32>>,
            pair<i32, T>,
        >,
    >,
    p3: impl Fn(
        piecewise_construct_t,
        tuple_1_2<*mut i32>,
        tuple_0,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<i32, T>, pair<i32, T>>>, bool>
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1_2<*mut i32>,
    __tuple2: *mut tuple_0,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<i32, T>, pair<i32, T>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<i32, T>, pair<i32, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<i32, T>, pair<i32, T>>>>,
    >: rt::Destroy,
    *mut __hash_node<__hash_value_type<i32, T>, pair<i32, T>>: ConstructAtSimd128ReplaceLaneOp<
            usize,
            allocator<__hash_node<__hash_value_type<i32, T>, pair<i32, T>>>,
            piecewise_construct_t,
            tuple_1_2<*mut i32>,
            tuple_0,
            U,
        >,
{
    HashTableEmplaceUniqueClosureTuple::<
        __hash_value_type<i32, T>,
        __unordered_map_hasher<i32, pair<i32, T>, functional::hash<i32>, equal_to<i32>>,
        __unordered_map_equal<i32, pair<i32, T>, equal_to<i32>, functional::hash<i32>>,
        allocator<pair<i32, T>>,
        tuple_1_2<*mut i32>,
        tuple_0,
        __hash_table<
            __hash_value_type<i32, T>,
            __unordered_map_hasher<i32, pair<i32, T>, functional::hash<i32>, equal_to<i32>>,
            __unordered_map_equal<i32, pair<i32, T>, equal_to<i32>, functional::hash<i32>>,
            pair<i32, T>,
        >,
    >::call::<U>(&raw const __with_key, get_mut_tuple_ref_3::<i32>(__tuple1), __pc, __tuple1, __tuple2)
}

#[cfg(feature = "torque_base")]
pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_string_emplace_unique_closure<T: Copy>(
    p1: __priority_tag_1,
    __with_key: TreeEmplaceUniqueClosure_3<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, less<string>>,
        allocator<pair<string, T>>,
        tuple_1<*const string>,
    >,
    p3: TreeEmplaceUniqueClosure_4<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, less<string>>,
        allocator<pair<string, T>>,
        tuple_1<*const string>,
    >,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const string>,
    __tuple2: *mut tuple_0,
) -> pair<__tree_iterator<__value_type<string, T>, *mut __tree_node<__value_type<string, T>, pair<string, T>>>, bool>
where
    unique_ptr_2<
        __tree_node<__value_type<string, T>, pair<string, T>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
    >: rt::Destroy,
    __tree_node<__value_type<string, T>, pair<string, T>>: ConstructWithNaFn<
            string,
            allocator<__tree_node<__value_type<string, T>, pair<string, T>>>,
            tuple_1<*const string>,
        >,
{
    TreeEmplaceUniqueClosure_3::<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, less<string>>,
        allocator<pair<string, T>>,
        tuple_1<*const string>,
    >::call_string(&raw const __with_key, get_mut_tuple_ref_2::<string>(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_string_piecewise_construct_t(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const string,
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut string>,
        *mut tuple_0,
    ) -> PairStringValueTypeSyncPointState
    + Copy,
    p3: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut string>,
        *mut tuple_0,
    ) -> PairStringValueTypeSyncPointState
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1_2<*mut string>,
    __tuple2: *mut tuple_0,
) -> PairStringValueTypeSyncPointState {
    __with_key(get_mut_tuple_ref_3::<string>(__tuple1), __pc, __tuple1, __tuple2)
}

#[cfg(feature = "redline")]
pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_u32<T: Copy>(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<u32, T>,
        __unordered_map_hasher<u32, pair<u32, T>, functional::hash<u32>, equal_to<u32>>,
        __unordered_map_equal<u32, pair<u32, T>, equal_to<u32>, functional::hash<u32>>,
        allocator<pair<u32, T>>,
        tuple_1<*const u32>,
        tuple_0,
        __hash_table<
            __hash_value_type<u32, T>,
            __unordered_map_hasher<u32, pair<u32, T>, functional::hash<u32>, equal_to<u32>>,
            __unordered_map_equal<u32, pair<u32, T>, equal_to<u32>, functional::hash<u32>>,
            pair<u32, T>,
        >,
    >,
    p3: impl Fn(
        piecewise_construct_t,
        tuple_1<*const u32>,
        tuple_0,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<u32, T>, pair<u32, T>>>, bool>
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const u32>,
    __tuple2: *mut tuple_0,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<u32, T>, pair<u32, T>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<u32, T>, pair<u32, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<u32, T>, pair<u32, T>>>>,
    >: rt::Destroy,
    *mut __hash_node<__hash_value_type<u32, T>, pair<u32, T>>: ConstructAtSimd128ReplaceLaneOp<
            usize,
            allocator<__hash_node<__hash_value_type<u32, T>, pair<u32, T>>>,
            piecewise_construct_t,
            tuple_1<*const u32>,
            tuple_0,
            (),
        >,
{
    HashTableEmplaceUniqueClosureTuple::<
        __hash_value_type<u32, T>,
        __unordered_map_hasher<u32, pair<u32, T>, functional::hash<u32>, equal_to<u32>>,
        __unordered_map_equal<u32, pair<u32, T>, equal_to<u32>, functional::hash<u32>>,
        allocator<pair<u32, T>>,
        tuple_1<*const u32>,
        tuple_0,
        __hash_table<
            __hash_value_type<u32, T>,
            __unordered_map_hasher<u32, pair<u32, T>, functional::hash<u32>, equal_to<u32>>,
            __unordered_map_equal<u32, pair<u32, T>, equal_to<u32>, functional::hash<u32>>,
            pair<u32, T>,
        >,
    >::call(&raw const __with_key, get_mut_tuple_ref_2::<u32>(__tuple1), __pc, __tuple1, __tuple2)
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_usize<T: Copy, U: Copy>(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<usize, T>,
        __unordered_map_hasher<usize, pair<usize, T>, functional::hash<usize>, equal_to<usize>>,
        __unordered_map_equal<usize, pair<usize, T>, equal_to<usize>, functional::hash<usize>>,
        allocator<pair<usize, T>>,
        tuple_1<*const usize>,
        tuple_0,
        __hash_table<
            __hash_value_type<usize, T>,
            __unordered_map_hasher<usize, pair<usize, T>, functional::hash<usize>, equal_to<usize>>,
            __unordered_map_equal<usize, pair<usize, T>, equal_to<usize>, functional::hash<usize>>,
            pair<usize, T>,
        >,
    >,
    p3: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const usize>,
        *mut tuple_0,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<usize, T>, pair<usize, T>>>, bool>
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const usize>,
    __tuple2: *mut tuple_0,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<usize, T>, pair<usize, T>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<usize, T>, pair<usize, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<usize, T>, pair<usize, T>>>>,
    >: rt::Destroy,
    *mut __hash_node<__hash_value_type<usize, T>, pair<usize, T>>: ConstructAtSimd128ReplaceLaneOp<
            usize,
            allocator<__hash_node<__hash_value_type<usize, T>, pair<usize, T>>>,
            piecewise_construct_t,
            tuple_1<*const usize>,
            tuple_0,
            U,
        >,
{
    HashTableEmplaceUniqueClosureTuple::<
        __hash_value_type<usize, T>,
        __unordered_map_hasher<usize, pair<usize, T>, functional::hash<usize>, equal_to<usize>>,
        __unordered_map_equal<usize, pair<usize, T>, equal_to<usize>, functional::hash<usize>>,
        allocator<pair<usize, T>>,
        tuple_1<*const usize>,
        tuple_0,
        __hash_table<
            __hash_value_type<usize, T>,
            __unordered_map_hasher<usize, pair<usize, T>, functional::hash<usize>, equal_to<usize>>,
            __unordered_map_equal<usize, pair<usize, T>, equal_to<usize>, functional::hash<usize>>,
            pair<usize, T>,
        >,
    >::call::<U>(&raw const __with_key, get_mut_tuple_ref_2::<usize>(__tuple1), __pc, __tuple1, __tuple2)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_builtin<T: Copy>(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<Builtin, T>,
        __unordered_map_hasher<Builtin, pair<Builtin, T>, functional::hash<i32>, equal_to<i32>>,
        __unordered_map_equal<Builtin, pair<Builtin, T>, equal_to<i32>, functional::hash<i32>>,
        allocator<pair<Builtin, T>>,
        tuple_1<*const i32>,
        tuple_0,
        __hash_table<
            __hash_value_type<Builtin, T>,
            __unordered_map_hasher<Builtin, pair<Builtin, T>, functional::hash<i32>, equal_to<i32>>,
            __unordered_map_equal<Builtin, pair<Builtin, T>, equal_to<i32>, functional::hash<i32>>,
            pair<Builtin, T>,
        >,
    >,
    p3: impl Fn(
        piecewise_construct_t,
        tuple_1<*const i32>,
        tuple_0,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<Builtin, T>, pair<Builtin, T>>>, bool>
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const i32>,
    __tuple2: *mut tuple_0,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<Builtin, T>, pair<Builtin, T>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<Builtin, T>, pair<Builtin, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<Builtin, T>, pair<Builtin, T>>>>,
    >: rt::Destroy,
    *mut __hash_node<__hash_value_type<Builtin, T>, pair<Builtin, T>>: ConstructAtSimd128ReplaceLaneOp<
            usize,
            allocator<__hash_node<__hash_value_type<Builtin, T>, pair<Builtin, T>>>,
            piecewise_construct_t,
            tuple_1<*const i32>,
            tuple_0,
            (),
        >,
{
    HashTableEmplaceUniqueClosureTuple::<
        __hash_value_type<Builtin, T>,
        __unordered_map_hasher<Builtin, pair<Builtin, T>, functional::hash<i32>, equal_to<i32>>,
        __unordered_map_equal<Builtin, pair<Builtin, T>, equal_to<i32>, functional::hash<i32>>,
        allocator<pair<Builtin, T>>,
        tuple_1<*const i32>,
        tuple_0,
        __hash_table<
            __hash_value_type<Builtin, T>,
            __unordered_map_hasher<Builtin, pair<Builtin, T>, functional::hash<i32>, equal_to<i32>>,
            __unordered_map_equal<Builtin, pair<Builtin, T>, equal_to<i32>, functional::hash<i32>>,
            pair<Builtin, T>,
        >,
    >::call_builtin(&raw const __with_key, get_mut_tuple_ref_2::<Builtin>(__tuple1), __pc, __tuple1, __tuple2)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_ptr_2<T: Copy, U: Copy>(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
        __unordered_map_hasher<
            *mut T,
            pair<*mut T, unique_ptr<U, default_delete<U>>>,
            HashPtr<*mut T>,
            equal_to<*mut T>,
        >,
        __unordered_map_equal<
            *mut T,
            pair<*mut T, unique_ptr<U, default_delete<U>>>,
            equal_to<*mut T>,
            HashPtr<*mut T>,
        >,
        allocator<pair<*mut T, unique_ptr<U, default_delete<U>>>>,
        tuple_1<*const *mut T>,
        tuple_0,
        __hash_table<
            __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
            __unordered_map_hasher<
                *mut T,
                pair<*mut T, unique_ptr<U, default_delete<U>>>,
                HashPtr<*mut T>,
                equal_to<*mut T>,
            >,
            __unordered_map_equal<
                *mut T,
                pair<*mut T, unique_ptr<U, default_delete<U>>>,
                equal_to<*mut T>,
                HashPtr<*mut T>,
            >,
            pair<*mut T, unique_ptr<U, default_delete<U>>>,
        >,
    >,
    p3: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const *mut T>,
        *mut tuple_0,
    ) -> pair<
        __hash_iterator<
            *mut __hash_node<
                __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                pair<*mut T, unique_ptr<U, default_delete<U>>>,
            >,
        >,
        bool,
    > + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const *mut T>,
    __tuple2: *mut tuple_0,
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
{
    HashTableEmplaceUniqueClosureTuple::<
        __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
        __unordered_map_hasher<
            *mut T,
            pair<*mut T, unique_ptr<U, default_delete<U>>>,
            HashPtr<*mut T>,
            equal_to<*mut T>,
        >,
        __unordered_map_equal<
            *mut T,
            pair<*mut T, unique_ptr<U, default_delete<U>>>,
            equal_to<*mut T>,
            HashPtr<*mut T>,
        >,
        allocator<pair<*mut T, unique_ptr<U, default_delete<U>>>>,
        tuple_1<*const *mut T>,
        tuple_0,
        __hash_table<
            __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
            __unordered_map_hasher<
                *mut T,
                pair<*mut T, unique_ptr<U, default_delete<U>>>,
                HashPtr<*mut T>,
                equal_to<*mut T>,
            >,
            __unordered_map_equal<
                *mut T,
                pair<*mut T, unique_ptr<U, default_delete<U>>>,
                equal_to<*mut T>,
                HashPtr<*mut T>,
            >,
            pair<*mut T, unique_ptr<U, default_delete<U>>>,
        >,
    >::call_ptr_ptr_2(&raw const __with_key, get_mut_tuple_ref_2::<*mut T>(__tuple1), __pc, __tuple1, __tuple2)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_ptr<T: Copy, U: Copy, V: Copy>(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<*mut T, U>,
        __unordered_map_hasher<*mut T, pair<*mut T, U>, HashPtr<*mut T>, equal_to<*mut T>>,
        __unordered_map_equal<*mut T, pair<*mut T, U>, equal_to<*mut T>, HashPtr<*mut T>>,
        allocator<pair<*mut T, U>>,
        tuple_1<*const *mut T>,
        tuple_0,
        __hash_table<
            __hash_value_type<*mut T, U>,
            __unordered_map_hasher<*mut T, pair<*mut T, U>, HashPtr<*mut T>, equal_to<*mut T>>,
            __unordered_map_equal<*mut T, pair<*mut T, U>, equal_to<*mut T>, HashPtr<*mut T>>,
            pair<*mut T, U>,
        >,
    >,
    p3: impl Fn(
        piecewise_construct_t,
        tuple_1<*const *mut T>,
        tuple_0,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>, bool>
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const *mut T>,
    __tuple2: *mut tuple_0,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>>,
    >: rt::Destroy,
    *mut __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>: ConstructAtSimd128ReplaceLaneOp<
            usize,
            allocator<__hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>,
            piecewise_construct_t,
            tuple_1<*const *mut T>,
            tuple_0,
            V,
        >,
{
    HashTableEmplaceUniqueClosureTuple::<
        __hash_value_type<*mut T, U>,
        __unordered_map_hasher<*mut T, pair<*mut T, U>, HashPtr<*mut T>, equal_to<*mut T>>,
        __unordered_map_equal<*mut T, pair<*mut T, U>, equal_to<*mut T>, HashPtr<*mut T>>,
        allocator<pair<*mut T, U>>,
        tuple_1<*const *mut T>,
        tuple_0,
        __hash_table<
            __hash_value_type<*mut T, U>,
            __unordered_map_hasher<*mut T, pair<*mut T, U>, HashPtr<*mut T>, equal_to<*mut T>>,
            __unordered_map_equal<*mut T, pair<*mut T, U>, equal_to<*mut T>, HashPtr<*mut T>>,
            pair<*mut T, U>,
        >,
    >::call_ptr_ptr::<V>(&raw const __with_key, get_mut_tuple_ref_2::<*mut T>(__tuple1), __pc, __tuple1, __tuple2)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_capture(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const *mut Capture,
        *const piecewise_construct_t,
        *mut tuple_1<*const *mut Capture>,
        *mut tuple_1_2<*mut *mut ZoneList<i32>>,
    ) -> pair<TreeIteratorI32ZoneList, bool>
    + Copy,
    p3: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const *mut Capture>,
        *mut tuple_1_2<*mut *mut ZoneList<i32>>,
    ) -> pair<TreeIteratorI32ZoneList, bool>
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const *mut Capture>,
    __tuple2: *mut tuple_1_2<*mut *mut ZoneList<i32>>,
) -> pair<TreeIteratorI32ZoneList, bool> {
    __with_key(get_mut_tuple_ref_2::<*mut Capture>(__tuple1), __pc, __tuple1, __tuple2)
}

#[cfg(feature = "torque_base")]
pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_source_id<T: Copy>(
    p1: __priority_tag_1,
    __with_key: TreeEmplaceUniqueClosure_3<
        __value_type<SourceId, T>,
        __map_value_compare<SourceId, pair<SourceId, T>, less<SourceId>>,
        allocator<pair<SourceId, T>>,
        tuple_1<*const SourceId>,
    >,
    p3: TreeEmplaceUniqueClosure_4<
        __value_type<SourceId, T>,
        __map_value_compare<SourceId, pair<SourceId, T>, less<SourceId>>,
        allocator<pair<SourceId, T>>,
        tuple_1<*const SourceId>,
    >,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const SourceId>,
    __tuple2: *mut tuple_0,
) -> pair<
    __tree_iterator<__value_type<SourceId, T>, *mut __tree_node<__value_type<SourceId, T>, pair<SourceId, T>>>,
    bool,
>
where
    unique_ptr_2<
        __tree_node<__value_type<SourceId, T>, pair<SourceId, T>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<SourceId, T>, pair<SourceId, T>>>>,
    >: rt::Destroy,
    T: lazy_instance::Construct,
{
    TreeEmplaceUniqueClosure_3::<
        __value_type<SourceId, T>,
        __map_value_compare<SourceId, pair<SourceId, T>, less<SourceId>>,
        allocator<pair<SourceId, T>>,
        tuple_1<*const SourceId>,
    >::call(&raw const __with_key, get_mut_tuple_ref_2::<SourceId>(__tuple1), __pc, __tuple1, __tuple2)
}

impl<_WithKey: Copy, _WithoutKey: Copy, _KeyT: Copy, T: Copy, U: Copy, V: Copy>
    TryKeyExtractionImplWithPc<_WithKey, _WithoutKey, tuple_1<*const _KeyT>, T, _KeyT, pair<T, bool>, U, V>
    for __priority_tag_1
where
    _WithKey: CallWithKeyStringPiecewiseConstructT<_KeyT, tuple_1<*const _KeyT>, T, U, V>,
{
    #[inline(always)]
    unsafe fn __try_key_extraction_impl(
        p1: Self,
        __with_key: _WithKey,
        p3: _WithoutKey,
        __pc: *const piecewise_construct_t,
        __tuple1: *mut tuple_1<*const _KeyT>,
        __tuple2: *mut tuple_0,
    ) -> pair<T, bool> {
        __try_key_extraction_impl_piecewise_construct_t_pair_tuple::<_WithKey, _WithoutKey, _KeyT, T, U, V>(
            p1, __with_key, p3, __pc, __tuple1, __tuple2,
        )
    }
}

impl<_WithKey: Copy, _WithoutKey: Copy, _KeyT: Copy, T: Copy, U: Copy, V: Copy>
    TryKeyExtractionImplWithPc<_WithKey, _WithoutKey, tuple_1_2<*mut _KeyT>, T, _KeyT, pair<T, bool>, U, V>
    for __priority_tag_1
where
    _WithKey: CallWithKeyStringPiecewiseConstructT<_KeyT, tuple_1_2<*mut _KeyT>, T, U, V>,
{
    #[inline(always)]
    unsafe fn __try_key_extraction_impl(
        p1: Self,
        __with_key: _WithKey,
        p3: _WithoutKey,
        __pc: *const piecewise_construct_t,
        __tuple1: *mut tuple_1_2<*mut _KeyT>,
        __tuple2: *mut tuple_0,
    ) -> pair<T, bool> {
        __try_key_extraction_impl_piecewise_construct_t_pair_move::<_WithKey, _WithoutKey, _KeyT, T, U, V>(
            p1, __with_key, p3, __pc, __tuple1, __tuple2,
        )
    }
}

pub trait TryKeyExtractionImpl<_WithKey, _WithoutKey, T, U, _KeyT, _Ret, _Arg, V>: Sized {
    unsafe fn __try_key_extraction_impl(p1: __priority_tag_1, __with_key: _WithKey, p3: _WithoutKey, __arg: T) -> _Ret;
}

pub trait TryKeyExtractionImplWithArg1<T, _Arg1, _Arg2, U, _Ret, _WithKey, _WithoutKey, V>: Sized {
    unsafe fn __try_key_extraction_impl(
        p1: __priority_tag_1,
        __with_key: _WithKey,
        p3: _WithoutKey,
        __arg1: _Arg1,
        __arg2: U,
    ) -> _Ret;
}

pub trait TryKeyExtractionImplWithPc<_WithKey, _WithoutKey, _Tuple1, T, _KeyT, _Ret, U, V>: Sized {
    unsafe fn __try_key_extraction_impl(
        p1: __priority_tag_1,
        __with_key: _WithKey,
        p3: _WithoutKey,
        __pc: *const piecewise_construct_t,
        __tuple1: *mut _Tuple1,
        __tuple2: *mut tuple_0,
    ) -> _Ret;
}

/// This function tries extracting the given _KeyT from _Args...
/// If it succeeds to extract the key, it calls the `__with_key` function with the extracted key and all of the
/// arguments. Otherwise it calls the `__without_key` function with all of the arguments.
///
/// Both `__with_key` and `__without_key` must take all arguments by reference.
#[cfg(feature = "torque_base")]
pub unsafe fn __try_key_extraction_tuple_3<_KeyT: Copy, T: Copy>(
    __with_key: TreeEmplaceUniqueClosure_3<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
        allocator<pair<_KeyT, T>>,
        tuple_1<*const _KeyT>,
    >,
    __without_key: TreeEmplaceUniqueClosure_4<
        __value_type<_KeyT, T>,
        __map_value_compare<_KeyT, pair<_KeyT, T>, less<_KeyT>>,
        allocator<pair<_KeyT, T>>,
        tuple_1<*const _KeyT>,
    >,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const _KeyT>,
    __args_3: *mut tuple_0,
) -> pair<__tree_iterator<__value_type<_KeyT, T>, *mut __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    unique_ptr_2<
        __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>>,
    >: rt::Destroy,
    __lazy_compare_result<functional::LessVoid, _KeyT>: Less_3 + Greater_3,
    __tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>:
        ConstructWithNaFn<_KeyT, allocator<__tree_node<__value_type<_KeyT, T>, pair<_KeyT, T>>>, tuple_1<*const _KeyT>>,
{
    __try_key_extraction_impl_piecewise_construct_t_value_type::<_KeyT, T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_3(
    __with_key: impl Fn(*const u16, *mut u16) -> PairU16TreeIterator + Copy,
    __without_key: impl Fn(u16) -> PairU16TreeIterator + Copy,
    __args: *mut u16,
) -> PairU16TreeIterator {
    __try_key_extraction_impl_2(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure<_KeyT: Copy, T: Copy, U: Copy, V: Copy, _Args0: Copy, W: Copy, X: Copy>(
    __with_key: HashTableEmplaceUniqueClosure<_KeyT, T, U, V, _Args0, W>,
    __without_key: impl Fn(X) -> pair<__hash_iterator<*mut __hash_node<_KeyT, _KeyT>>, bool> + Copy,
    __args: *mut _KeyT,
) -> pair<__hash_iterator<*mut __hash_node<_KeyT, _KeyT>>, bool>
where
    HashTableEmplaceUniqueClosure<_KeyT, T, U, V, _Args0, W>: CallWithKey<_KeyT, *mut _KeyT>,
{
    __try_key_extraction_impl_closure::<_KeyT, T, U, V, _Args0, W, X>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

pub unsafe fn __try_key_extraction<_KeyT: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    __with_key: HashTableEmplaceUniqueClosure<_KeyT, T, U, V, *const _KeyT, W>,
    __without_key: impl Fn(X) -> pair<__hash_iterator<*mut __hash_node<_KeyT, _KeyT>>, bool> + Copy,
    __args: *const _KeyT,
) -> pair<__hash_iterator<*mut __hash_node<_KeyT, _KeyT>>, bool>
where
    HashTableEmplaceUniqueClosure<_KeyT, T, U, V, *const _KeyT, W>: CallWithKey<_KeyT, *const _KeyT>,
{
    __try_key_extraction_impl::<_KeyT, T, U, V, W, X>(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_pair<
    _KeyT: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
>(
    __with_key: HashTableEmplaceUniqueClosure<
        __hash_value_type<_KeyT, T>,
        U,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, W>,
        X,
        pair<_KeyT, Y>,
        Z,
    >,
    __without_key: impl Fn(T2) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
    + Copy,
    __args: *mut pair<_KeyT, Y>,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    HashTableEmplaceUniqueClosure<
        __hash_value_type<_KeyT, T>,
        U,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, W>,
        X,
        pair<_KeyT, Y>,
        Z,
    >: CallWithKeyUsize<_KeyT, Y, T>,
{
    __try_key_extraction_impl_pair::<_KeyT, T, U, V, W, X, Y, Z, T2>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

pub unsafe fn __try_key_extraction_tuple<
    _KeyT: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    _Args2: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    T2_2: Copy,
>(
    __with_key: HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>,
        W,
        tuple_1<*const _KeyT>,
        _Args2,
        X,
    >,
    __without_key: impl Fn(
        Y,
        Z,
        T2,
    )
        -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const _KeyT>,
    __args_3: *mut _Args2,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>,
        W,
        tuple_1<*const _KeyT>,
        _Args2,
        X,
    >: CallWithKeyI32PiecewiseConstructT<_KeyT, tuple_1<*const _KeyT>, _Args2, T, T2_2>,
{
    __try_key_extraction_impl_piecewise_construct_t::<_KeyT, T, U, V, W, _Args2, X, Y, Z, T2, T2_2>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_tuple_basic_block<T: Copy>(
    __with_key: HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
        __unordered_map_hasher<
            *const BasicBlock,
            pair<*const BasicBlock, vector<T, allocator<T>>>,
            HashPtr<*const BasicBlock>,
            equal_to<*const BasicBlock>,
        >,
        __unordered_map_equal<
            *const BasicBlock,
            pair<*const BasicBlock, vector<T, allocator<T>>>,
            equal_to<*const BasicBlock>,
            HashPtr<*const BasicBlock>,
        >,
        allocator<pair<*const BasicBlock, vector<T, allocator<T>>>>,
        tuple_1<*const *const BasicBlock>,
        tuple_0,
        __hash_table<
            __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
            __unordered_map_hasher<
                *const BasicBlock,
                pair<*const BasicBlock, vector<T, allocator<T>>>,
                HashPtr<*const BasicBlock>,
                equal_to<*const BasicBlock>,
            >,
            __unordered_map_equal<
                *const BasicBlock,
                pair<*const BasicBlock, vector<T, allocator<T>>>,
                equal_to<*const BasicBlock>,
                HashPtr<*const BasicBlock>,
            >,
            pair<*const BasicBlock, vector<T, allocator<T>>>,
        >,
    >,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const *const BasicBlock>,
        *mut tuple_0,
    ) -> pair<
        __hash_iterator<
            *mut __hash_node<
                __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                pair<*const BasicBlock, vector<T, allocator<T>>>,
            >,
        >,
        bool,
    > + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const *const BasicBlock>,
    __args_3: *mut tuple_0,
) -> pair<
    __hash_iterator<
        *mut __hash_node<
            __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
            pair<*const BasicBlock, vector<T, allocator<T>>>,
        >,
    >,
    bool,
>
where
    unique_ptr_2<
        __hash_node<
            __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
            pair<*const BasicBlock, vector<T, allocator<T>>>,
        >,
        __hash_node_destructor<
            allocator<
                __hash_node<
                    __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                    pair<*const BasicBlock, vector<T, allocator<T>>>,
                >,
            >,
        >,
    >: rt::Destroy,
{
    __try_key_extraction_impl_piecewise_construct_t_basic_block::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_emplace_unique_closure_2<
    _KeyT: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    _Args1: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
>(
    __with_key: HashTableEmplaceUniqueClosure_2<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
        V,
        *const _KeyT,
        _Args1,
        W,
    >,
    __without_key: impl Fn(
        X,
        Y,
    )
        -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
    + Copy,
    __args: *const _KeyT,
    __args_2: Z,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    HashTableEmplaceUniqueClosure_2<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, equal_to<_KeyT>>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, equal_to<_KeyT>, U>,
        V,
        *const _KeyT,
        _Args1,
        W,
    >: CallWithKeyI32<_KeyT, *const _KeyT, Z, T>,
{
    __try_key_extraction_impl_with_arg2_2::<_KeyT, T, U, V, _Args1, W, X, Y, Z>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_move<
    _KeyT: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    _Args2: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    T2_2: Copy,
>(
    __with_key: HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>,
        W,
        tuple_1_2<*mut _KeyT>,
        _Args2,
        X,
    >,
    __without_key: impl Fn(
        Y,
        Z,
        T2,
    )
        -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1_2<*mut _KeyT>,
    __args_3: *mut _Args2,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>,
        W,
        tuple_1_2<*mut _KeyT>,
        _Args2,
        X,
    >: CallWithKeyI32PiecewiseConstructT<_KeyT, tuple_1_2<*mut _KeyT>, _Args2, T, T2_2>,
{
    __try_key_extraction_impl_piecewise_construct_t_hash_value_type::<_KeyT, T, U, V, W, _Args2, X, Y, Z, T2, T2_2>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_tuple_2<
    _WithKey: Copy,
    _WithoutKey: Copy,
    _Args1: Copy,
    T: Copy,
    _KeyT: Copy,
    U: Copy,
    V: Copy,
>(
    __with_key: _WithKey,
    __without_key: _WithoutKey,
    __args: *const piecewise_construct_t,
    __args_2: *mut _Args1,
    __args_3: *mut tuple_0,
) -> pair<T, bool>
where
    __priority_tag_1: TryKeyExtractionImplWithPc<_WithKey, _WithoutKey, _Args1, T, _KeyT, pair<T, bool>, U, V>,
{
    <__priority_tag_1 as TryKeyExtractionImplWithPc<_WithKey, _WithoutKey, _Args1, T, _KeyT, pair<T, bool>, U, V>>::__try_key_extraction_impl(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_2, __args_3)
}

pub unsafe fn __try_key_extraction_emplace_unique_closure_emplace_unique_closure_move<
    _WithKey: Copy,
    _WithoutKey: Copy,
    _KeyT: Copy,
    T: Copy,
>(
    __with_key: _WithKey,
    __without_key: _WithoutKey,
    __args: *mut _KeyT,
) -> pair<T, bool>
where
    _WithKey: CallWithKeyBuiltinPointerType<_KeyT, *mut _KeyT, T>,
{
    __try_key_extraction_impl_emplace_unique_closure_move::<_WithKey, _WithoutKey, _KeyT, T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

pub unsafe fn __try_key_extraction_emplace_unique_closure_emplace_unique_closure<
    _WithKey: Copy,
    _WithoutKey: Copy,
    T: Copy,
    U: Copy,
    _KeyT: Copy,
    _Args0: Copy,
    V: Copy,
>(
    __with_key: _WithKey,
    __without_key: _WithoutKey,
    __args: T,
) -> pair<U, bool>
where
    __priority_tag_1: TryKeyExtractionImpl<_WithKey, _WithoutKey, T, U, _KeyT, pair<U, bool>, _Args0, V>,
{
    <__priority_tag_1 as TryKeyExtractionImpl<_WithKey, _WithoutKey, T, U, _KeyT, pair<U, bool>, _Args0, V>>::__try_key_extraction_impl(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_insert_range_unique_closure<_KeyT: Copy, T: Copy>(
    __with_key: TreeInsertRangeUniqueClosure<_KeyT, T>,
    __without_key: TreeInsertRangeUniqueClosure_2<_KeyT, T>,
    __args: *const _KeyT,
) where
    TreeInsertRangeUniqueClosure<_KeyT, T>: CallWithKeyType<_KeyT>,
{
    __try_key_extraction_impl_insert_range_unique_closure::<_KeyT, T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    );
}

pub unsafe fn __try_key_extraction_emplace_unique_closure<
    _KeyT: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    _Args0: Copy,
    _Args1: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
>(
    __with_key: HashTableEmplaceUniqueClosure_2<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>,
        W,
        _Args0,
        _Args1,
        X,
    >,
    __without_key: impl Fn(
        Y,
        Z,
    )
        -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
    + Copy,
    __args: *mut _KeyT,
    __args_2: *mut T2,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
where
    HashTableEmplaceUniqueClosure_2<
        __hash_value_type<_KeyT, T>,
        __unordered_map_hasher<_KeyT, pair<_KeyT, T>, U, V>,
        __unordered_map_equal<_KeyT, pair<_KeyT, T>, V, U>,
        W,
        _Args0,
        _Args1,
        X,
    >: CallWithKeyI32<_KeyT, *mut _KeyT, *mut T2, T>,
{
    __try_key_extraction_impl_with_arg2::<_KeyT, T, U, V, W, _Args0, _Args1, X, Y, Z, T2>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_tuple_i32_tuple<T: Copy, U: Copy>(
    __with_key: HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<i32, T>,
        __unordered_map_hasher<i32, pair<i32, T>, functional::hash<i32>, equal_to<i32>>,
        __unordered_map_equal<i32, pair<i32, T>, equal_to<i32>, functional::hash<i32>>,
        allocator<pair<i32, T>>,
        tuple_1<*const i32>,
        tuple_0,
        __hash_table<
            __hash_value_type<i32, T>,
            __unordered_map_hasher<i32, pair<i32, T>, functional::hash<i32>, equal_to<i32>>,
            __unordered_map_equal<i32, pair<i32, T>, equal_to<i32>, functional::hash<i32>>,
            pair<i32, T>,
        >,
    >,
    __without_key: impl Fn(
        piecewise_construct_t,
        tuple_1<*const i32>,
        tuple_0,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<i32, T>, pair<i32, T>>>, bool>
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const i32>,
    __args_3: *mut tuple_0,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<i32, T>, pair<i32, T>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<i32, T>, pair<i32, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<i32, T>, pair<i32, T>>>>,
    >: rt::Destroy,
    *mut __hash_node<__hash_value_type<i32, T>, pair<i32, T>>: ConstructAtSimd128ReplaceLaneOp<
            usize,
            allocator<__hash_node<__hash_value_type<i32, T>, pair<i32, T>>>,
            piecewise_construct_t,
            tuple_1<*const i32>,
            tuple_0,
            U,
        >,
{
    __try_key_extraction_impl_piecewise_construct_t_i32_tuple::<T, U>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_tuple_i32_move<T: Copy, U: Copy>(
    __with_key: HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<i32, T>,
        __unordered_map_hasher<i32, pair<i32, T>, functional::hash<i32>, equal_to<i32>>,
        __unordered_map_equal<i32, pair<i32, T>, equal_to<i32>, functional::hash<i32>>,
        allocator<pair<i32, T>>,
        tuple_1_2<*mut i32>,
        tuple_0,
        __hash_table<
            __hash_value_type<i32, T>,
            __unordered_map_hasher<i32, pair<i32, T>, functional::hash<i32>, equal_to<i32>>,
            __unordered_map_equal<i32, pair<i32, T>, equal_to<i32>, functional::hash<i32>>,
            pair<i32, T>,
        >,
    >,
    __without_key: impl Fn(
        piecewise_construct_t,
        tuple_1_2<*mut i32>,
        tuple_0,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<i32, T>, pair<i32, T>>>, bool>
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1_2<*mut i32>,
    __args_3: *mut tuple_0,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<i32, T>, pair<i32, T>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<i32, T>, pair<i32, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<i32, T>, pair<i32, T>>>>,
    >: rt::Destroy,
    *mut __hash_node<__hash_value_type<i32, T>, pair<i32, T>>: ConstructAtSimd128ReplaceLaneOp<
            usize,
            allocator<__hash_node<__hash_value_type<i32, T>, pair<i32, T>>>,
            piecewise_construct_t,
            tuple_1_2<*mut i32>,
            tuple_0,
            U,
        >,
{
    __try_key_extraction_impl_piecewise_construct_t_i32_move::<T, U>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_closure_i32_pair<T: Copy>(
    __with_key: HashTableEmplaceUniqueClosure<
        __hash_value_type<i32, unique_ptr<T, default_delete<T>>>,
        __unordered_map_hasher<i32, pair<i32, unique_ptr<T, default_delete<T>>>, functional::hash<i32>, equal_to<i32>>,
        __unordered_map_equal<i32, pair<i32, unique_ptr<T, default_delete<T>>>, equal_to<i32>, functional::hash<i32>>,
        allocator<pair<i32, unique_ptr<T, default_delete<T>>>>,
        pair<i32, unique_ptr<T, default_delete<T>>>,
        __hash_table<
            __hash_value_type<i32, unique_ptr<T, default_delete<T>>>,
            __unordered_map_hasher<
                i32,
                pair<i32, unique_ptr<T, default_delete<T>>>,
                functional::hash<i32>,
                equal_to<i32>,
            >,
            __unordered_map_equal<
                i32,
                pair<i32, unique_ptr<T, default_delete<T>>>,
                equal_to<i32>,
                functional::hash<i32>,
            >,
            pair<i32, unique_ptr<T, default_delete<T>>>,
        >,
    >,
    __without_key: impl Fn(
        *mut pair<i32, unique_ptr<T, default_delete<T>>>,
    ) -> pair<
        __hash_iterator<
            *mut __hash_node<
                __hash_value_type<i32, unique_ptr<T, default_delete<T>>>,
                pair<i32, unique_ptr<T, default_delete<T>>>,
            >,
        >,
        bool,
    > + Copy,
    __args: *mut pair<i32, unique_ptr<T, default_delete<T>>>,
) -> pair<
    __hash_iterator<
        *mut __hash_node<
            __hash_value_type<i32, unique_ptr<T, default_delete<T>>>,
            pair<i32, unique_ptr<T, default_delete<T>>>,
        >,
    >,
    bool,
>
where
    unique_ptr_2<
        __hash_node<
            __hash_value_type<i32, unique_ptr<T, default_delete<T>>>,
            pair<i32, unique_ptr<T, default_delete<T>>>,
        >,
        __hash_node_destructor<
            allocator<
                __hash_node<
                    __hash_value_type<i32, unique_ptr<T, default_delete<T>>>,
                    pair<i32, unique_ptr<T, default_delete<T>>>,
                >,
            >,
        >,
    >: rt::Destroy,
{
    __try_key_extraction_impl_pair_i32_hash_value_type::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

pub unsafe fn __try_key_extraction_closure_i32_2<T: Copy>(
    __with_key: impl Fn(*const i32, *const i32, *const i32) -> PairI32ValueTypeI32 + Copy,
    __without_key: impl Fn(T, T) -> PairI32ValueTypeI32 + Copy,
    __args: *const i32,
    __args_2: *const i32,
) -> PairI32ValueTypeI32 {
    __try_key_extraction_impl_with_arg2_i32_i32::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_i32<T: Copy>(
    __with_key: impl Fn(*const i32, *const i32) -> PairI32TreeIterator + Copy,
    __without_key: impl Fn(T) -> PairI32TreeIterator + Copy,
    __args: *const i32,
) -> PairI32TreeIterator {
    __try_key_extraction_impl_i32::<T>(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_closure_i32<T: Copy>(
    __with_key: impl Fn(*const i32, *mut i32, *mut i32) -> PairI32ValueTypeI32 + Copy,
    __without_key: impl Fn(T, T) -> PairI32ValueTypeI32 + Copy,
    __args: *mut i32,
    __args_2: *mut i32,
) -> PairI32ValueTypeI32 {
    __try_key_extraction_impl_with_arg2_i32::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_i32_move(
    __with_key: impl Fn(*const i32, *mut i32) -> PairI32TreeIterator + Copy,
    __without_key: impl Fn(i32) -> PairI32TreeIterator + Copy,
    __args: *mut i32,
) -> PairI32TreeIterator {
    __try_key_extraction_impl_i32_move(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_i32_pair<T: Copy>(
    __with_key: impl Fn(*const i32, *mut pair<i32, i32>) -> PairI32ValueTypeI32 + Copy,
    __without_key: impl Fn(T) -> PairI32ValueTypeI32 + Copy,
    __args: *mut pair<i32, i32>,
) -> PairI32ValueTypeI32 {
    __try_key_extraction_impl_pair_i32_value_type::<T>(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

#[cfg(feature = "torque_base")]
pub unsafe fn __try_key_extraction_string_tuple<T: Copy>(
    __with_key: TreeEmplaceUniqueClosure_3<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, less<string>>,
        allocator<pair<string, T>>,
        tuple_1<*const string>,
    >,
    __without_key: TreeEmplaceUniqueClosure_4<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, less<string>>,
        allocator<pair<string, T>>,
        tuple_1<*const string>,
    >,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const string>,
    __args_3: *mut tuple_0,
) -> pair<__tree_iterator<__value_type<string, T>, *mut __tree_node<__value_type<string, T>, pair<string, T>>>, bool>
where
    unique_ptr_2<
        __tree_node<__value_type<string, T>, pair<string, T>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
    >: rt::Destroy,
    __tree_node<__value_type<string, T>, pair<string, T>>: ConstructWithNaFn<
            string,
            allocator<__tree_node<__value_type<string, T>, pair<string, T>>>,
            tuple_1<*const string>,
        >,
{
    __try_key_extraction_impl_piecewise_construct_t_string_emplace_unique_closure::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_closure_string(
    __with_key: impl Fn(
        *const string,
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut string>,
        *mut tuple_0,
    ) -> PairStringValueTypeSyncPointState
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut string>,
        *mut tuple_0,
    ) -> PairStringValueTypeSyncPointState
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1_2<*mut string>,
    __args_3: *mut tuple_0,
) -> PairStringValueTypeSyncPointState {
    __try_key_extraction_impl_piecewise_construct_t_string_piecewise_construct_t(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_2<T: Copy, _Args0: Copy, _Args1: Copy, U: Copy, V: Copy>(
    __with_key: TreeEmplaceUniqueClosureStringPair<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, less<string>>,
        allocator<pair<string, T>>,
        _Args0,
        _Args1,
    >,
    __without_key: TreeEmplaceUniqueClosureStringPair_2<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, less<string>>,
        allocator<pair<string, T>>,
        _Args0,
        _Args1,
    >,
    __args: _Args0,
    __args_2: U,
) -> pair<__tree_iterator<__value_type<string, T>, *mut __tree_node<__value_type<string, T>, pair<string, T>>>, bool>
where
    __priority_tag_1: TryKeyExtractionImplWithArg1<
            T,
            _Args0,
            _Args1,
            U,
            pair<
                __tree_iterator<__value_type<string, T>, *mut __tree_node<__value_type<string, T>, pair<string, T>>>,
                bool,
            >,
            TreeEmplaceUniqueClosureStringPair<
                __value_type<string, T>,
                __map_value_compare<string, pair<string, T>, less<string>>,
                allocator<pair<string, T>>,
                _Args0,
                _Args1,
            >,
            TreeEmplaceUniqueClosureStringPair_2<
                __value_type<string, T>,
                __map_value_compare<string, pair<string, T>, less<string>>,
                allocator<pair<string, T>>,
                _Args0,
                _Args1,
            >,
            V,
        >,
{
    <__priority_tag_1 as TryKeyExtractionImplWithArg1<
        T,
        _Args0,
        _Args1,
        U,
        pair<
            __tree_iterator<__value_type<string, T>, *mut __tree_node<__value_type<string, T>, pair<string, T>>>,
            bool,
        >,
        TreeEmplaceUniqueClosureStringPair<
            __value_type<string, T>,
            __map_value_compare<string, pair<string, T>, less<string>>,
            allocator<pair<string, T>>,
            _Args0,
            _Args1,
        >,
        TreeEmplaceUniqueClosureStringPair_2<
            __value_type<string, T>,
            __map_value_compare<string, pair<string, T>, less<string>>,
            allocator<pair<string, T>>,
            _Args0,
            _Args1,
        >,
        V,
    >>::__try_key_extraction_impl(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_2)
}

#[cfg(feature = "unittests")]
pub unsafe fn __try_key_extraction_string_pair(
    __with_key: impl Fn(*const string, *mut pair<string, value::Value>) -> PairStringValueTypeValue + Copy,
    __without_key: impl Fn(*mut pair<string, value::Value>) -> PairStringValueTypeValue + Copy,
    __args: *mut pair<string, value::Value>,
) -> PairStringValueTypeValue {
    __try_key_extraction_impl_pair_string(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_string_move(
    __with_key: impl Fn(*const string, *mut string) -> PairStringTreeIterator + Copy,
    __without_key: impl Fn(*mut string) -> PairStringTreeIterator + Copy,
    __args: *mut string,
) -> PairStringTreeIterator {
    __try_key_extraction_impl_string_move(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_string(
    __with_key: impl Fn(*const string, *const string) + Copy,
    __without_key: impl Fn(*const string) + Copy,
    __args: *const string,
) {
    __try_key_extraction_impl_string(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args);
}

#[cfg(feature = "redline")]
pub unsafe fn __try_key_extraction_tuple_u32<T: Copy>(
    __with_key: HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<u32, T>,
        __unordered_map_hasher<u32, pair<u32, T>, functional::hash<u32>, equal_to<u32>>,
        __unordered_map_equal<u32, pair<u32, T>, equal_to<u32>, functional::hash<u32>>,
        allocator<pair<u32, T>>,
        tuple_1<*const u32>,
        tuple_0,
        __hash_table<
            __hash_value_type<u32, T>,
            __unordered_map_hasher<u32, pair<u32, T>, functional::hash<u32>, equal_to<u32>>,
            __unordered_map_equal<u32, pair<u32, T>, equal_to<u32>, functional::hash<u32>>,
            pair<u32, T>,
        >,
    >,
    __without_key: impl Fn(
        piecewise_construct_t,
        tuple_1<*const u32>,
        tuple_0,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<u32, T>, pair<u32, T>>>, bool>
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const u32>,
    __args_3: *mut tuple_0,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<u32, T>, pair<u32, T>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<u32, T>, pair<u32, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<u32, T>, pair<u32, T>>>>,
    >: rt::Destroy,
    *mut __hash_node<__hash_value_type<u32, T>, pair<u32, T>>: ConstructAtSimd128ReplaceLaneOp<
            usize,
            allocator<__hash_node<__hash_value_type<u32, T>, pair<u32, T>>>,
            piecewise_construct_t,
            tuple_1<*const u32>,
            tuple_0,
            (),
        >,
{
    __try_key_extraction_impl_piecewise_construct_t_u32::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_emplace_unique_closure_u32<_Args1: Copy>(
    __with_key: HashTableEmplaceUniqueClosure_2<
        __hash_value_type<u32, _Args1>,
        __unordered_map_hasher<u32, pair<u32, _Args1>, functional::hash<u32>, equal_to<u32>>,
        __unordered_map_equal<u32, pair<u32, _Args1>, equal_to<u32>, functional::hash<u32>>,
        allocator<pair<u32, _Args1>>,
        *mut u32,
        _Args1,
        __hash_table<
            __hash_value_type<u32, _Args1>,
            __unordered_map_hasher<u32, pair<u32, _Args1>, functional::hash<u32>, equal_to<u32>>,
            __unordered_map_equal<u32, pair<u32, _Args1>, equal_to<u32>, functional::hash<u32>>,
            pair<u32, _Args1>,
        >,
    >,
    __without_key: impl Fn(
        *mut u32,
        *mut _Args1,
    ) -> pair<
        __hash_iterator<*mut __hash_node<__hash_value_type<u32, _Args1>, pair<u32, _Args1>>>,
        bool,
    > + Copy,
    __args: *mut u32,
    __args_2: *mut _Args1,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<u32, _Args1>, pair<u32, _Args1>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<u32, _Args1>, pair<u32, _Args1>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<u32, _Args1>, pair<u32, _Args1>>>>,
    >: rt::Destroy,
    *mut pair<u32, _Args1>: ConstructAt<u32, *mut _Args1, *mut u32, _Args1>,
{
    __try_key_extraction_impl_with_arg2_u32::<_Args1>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_u32<T: Copy>(
    __with_key: impl Fn(*const u32, *const u32) -> PairU32TreeIterator + Copy,
    __without_key: impl Fn(T) -> PairU32TreeIterator + Copy,
    __args: *const u32,
) -> PairU32TreeIterator {
    __try_key_extraction_impl_u32::<T>(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_u32_move<T: Copy>(
    __with_key: impl Fn(*const u32, *mut u32) -> PairU32TreeIterator + Copy,
    __without_key: impl Fn(T) -> PairU32TreeIterator + Copy,
    __args: *mut u32,
) -> PairU32TreeIterator {
    __try_key_extraction_impl_u32_move::<T>(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_tuple_usize<T: Copy, U: Copy>(
    __with_key: HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<usize, T>,
        __unordered_map_hasher<usize, pair<usize, T>, functional::hash<usize>, equal_to<usize>>,
        __unordered_map_equal<usize, pair<usize, T>, equal_to<usize>, functional::hash<usize>>,
        allocator<pair<usize, T>>,
        tuple_1<*const usize>,
        tuple_0,
        __hash_table<
            __hash_value_type<usize, T>,
            __unordered_map_hasher<usize, pair<usize, T>, functional::hash<usize>, equal_to<usize>>,
            __unordered_map_equal<usize, pair<usize, T>, equal_to<usize>, functional::hash<usize>>,
            pair<usize, T>,
        >,
    >,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const usize>,
        *mut tuple_0,
    )
        -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<usize, T>, pair<usize, T>>>, bool>
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const usize>,
    __args_3: *mut tuple_0,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<usize, T>, pair<usize, T>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<usize, T>, pair<usize, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<usize, T>, pair<usize, T>>>>,
    >: rt::Destroy,
    *mut __hash_node<__hash_value_type<usize, T>, pair<usize, T>>: ConstructAtSimd128ReplaceLaneOp<
            usize,
            allocator<__hash_node<__hash_value_type<usize, T>, pair<usize, T>>>,
            piecewise_construct_t,
            tuple_1<*const usize>,
            tuple_0,
            U,
        >,
{
    __try_key_extraction_impl_piecewise_construct_t_usize::<T, U>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_closure_jit_page(
    __with_key: impl Fn(*const usize, *mut usize, *mut *mut JitPage) -> PairUsizeValueTypeJitPage + Copy,
    __without_key: impl Fn(*mut usize, *mut *mut JitPage) -> PairUsizeValueTypeJitPage + Copy,
    __args: *mut usize,
    __args_2: *mut *mut JitPage,
) -> PairUsizeValueTypeJitPage {
    __try_key_extraction_impl_with_arg2_usize(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_usize(
    __with_key: impl Fn(*const usize, *mut usize) -> PairUsizeTreeIterator + Copy,
    __without_key: impl Fn(usize) -> PairUsizeTreeIterator + Copy,
    __args: *mut usize,
) -> PairUsizeTreeIterator {
    __try_key_extraction_impl_usize(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_region_allocator_region(
    __with_key: impl Fn(
        *const *mut RegionAllocatorRegion,
        *const *mut RegionAllocatorRegion,
    ) -> PairRegionAllocatorRegionTreeIterator
    + Copy,
    __without_key: impl Fn(*mut RegionAllocatorRegion) -> PairRegionAllocatorRegionTreeIterator + Copy,
    __args: *const *mut RegionAllocatorRegion,
) -> PairRegionAllocatorRegionTreeIterator {
    __try_key_extraction_impl_region_allocator_region(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_closure_u32(
    __with_key: impl Fn(*const ConstVector<u32>, *mut Vector<u32>, *mut *mut Tree) -> pair<TreeIteratorTree, bool> + Copy,
    __without_key: impl Fn(*mut Vector<u32>, *mut *mut Tree) -> pair<TreeIteratorTree, bool> + Copy,
    __args: *mut Vector<u32>,
    __args_2: *mut *mut Tree,
) -> pair<TreeIteratorTree, bool> {
    __try_key_extraction_impl_closure_2(__priority_tag_0 { _empty: 0 }, __with_key, __without_key, __args, __args_2)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_tuple_builtin<T: Copy>(
    __with_key: HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<Builtin, T>,
        __unordered_map_hasher<Builtin, pair<Builtin, T>, functional::hash<i32>, equal_to<i32>>,
        __unordered_map_equal<Builtin, pair<Builtin, T>, equal_to<i32>, functional::hash<i32>>,
        allocator<pair<Builtin, T>>,
        tuple_1<*const i32>,
        tuple_0,
        __hash_table<
            __hash_value_type<Builtin, T>,
            __unordered_map_hasher<Builtin, pair<Builtin, T>, functional::hash<i32>, equal_to<i32>>,
            __unordered_map_equal<Builtin, pair<Builtin, T>, equal_to<i32>, functional::hash<i32>>,
            pair<Builtin, T>,
        >,
    >,
    __without_key: impl Fn(
        piecewise_construct_t,
        tuple_1<*const i32>,
        tuple_0,
    )
        -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<Builtin, T>, pair<Builtin, T>>>, bool>
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const i32>,
    __args_3: *mut tuple_0,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<Builtin, T>, pair<Builtin, T>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<Builtin, T>, pair<Builtin, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<Builtin, T>, pair<Builtin, T>>>>,
    >: rt::Destroy,
    *mut __hash_node<__hash_value_type<Builtin, T>, pair<Builtin, T>>: ConstructAtSimd128ReplaceLaneOp<
            usize,
            allocator<__hash_node<__hash_value_type<Builtin, T>, pair<Builtin, T>>>,
            piecewise_construct_t,
            tuple_1<*const i32>,
            tuple_0,
            (),
        >,
{
    __try_key_extraction_impl_piecewise_construct_t_builtin::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_emplace_unique_closure_builtin<T: Copy, U: Copy, V: Copy>(
    __with_key: HashTableEmplaceUniqueClosure_2<
        __hash_value_type<Builtin, T>,
        __unordered_map_hasher<Builtin, pair<Builtin, T>, functional::hash<i32>, equal_to<i32>>,
        __unordered_map_equal<Builtin, pair<Builtin, T>, equal_to<i32>, functional::hash<i32>>,
        allocator<pair<Builtin, T>>,
        *mut Builtin,
        *mut U,
        __hash_table<
            __hash_value_type<Builtin, T>,
            __unordered_map_hasher<Builtin, pair<Builtin, T>, functional::hash<i32>, equal_to<i32>>,
            __unordered_map_equal<Builtin, pair<Builtin, T>, equal_to<i32>, functional::hash<i32>>,
            pair<Builtin, T>,
        >,
    >,
    __without_key: impl Fn(
        Builtin,
        V,
    )
        -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<Builtin, T>, pair<Builtin, T>>>, bool>
    + Copy,
    __args: *mut Builtin,
    __args_2: *mut V,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<Builtin, T>, pair<Builtin, T>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<Builtin, T>, pair<Builtin, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<Builtin, T>, pair<Builtin, T>>>>,
    >: rt::Destroy,
    *mut pair<Builtin, T>: ConstructAt<Builtin, V, *mut Builtin, *mut U>,
{
    __try_key_extraction_impl_with_arg2_builtin::<T, U, V>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_emplace_unique_closure_builtin_unordered_map<T: Copy>(
    __with_key: HashTableEmplaceUniqueClosure_2<
        __hash_value_type<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
        __unordered_map_hasher<
            Builtin,
            pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
            functional::hash<i32>,
            equal_to<i32>,
        >,
        __unordered_map_equal<
            Builtin,
            pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
            equal_to<i32>,
            functional::hash<i32>,
        >,
        allocator<pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>>,
        *mut Builtin,
        unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>,
        __hash_table<
            __hash_value_type<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
            __unordered_map_hasher<
                Builtin,
                pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
                functional::hash<i32>,
                equal_to<i32>,
            >,
            __unordered_map_equal<
                Builtin,
                pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
                equal_to<i32>,
                functional::hash<i32>,
            >,
            pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
        >,
    >,
    __without_key: impl Fn(
        *mut Builtin,
        *mut unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>,
    ) -> pair<
        __hash_iterator<
            *mut __hash_node<
                __hash_value_type<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
                pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
            >,
        >,
        bool,
    > + Copy,
    __args: *mut Builtin,
    __args_2: *mut unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>,
) -> pair<
    __hash_iterator<
        *mut __hash_node<
            __hash_value_type<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
            pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
        >,
    >,
    bool,
>
where
    unique_ptr_2<
        __hash_node<
            __hash_value_type<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
            pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
        >,
        __hash_node_destructor<
            allocator<
                __hash_node<
                    __hash_value_type<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
                    pair<Builtin, unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
                >,
            >,
        >,
    >: rt::Destroy,
{
    __try_key_extraction_impl_with_arg2_builtin_unordered_map::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_tuple_ptr_tuple_2<T: Copy, U: Copy>(
    __with_key: HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
        __unordered_map_hasher<
            *mut T,
            pair<*mut T, unique_ptr<U, default_delete<U>>>,
            HashPtr<*mut T>,
            equal_to<*mut T>,
        >,
        __unordered_map_equal<
            *mut T,
            pair<*mut T, unique_ptr<U, default_delete<U>>>,
            equal_to<*mut T>,
            HashPtr<*mut T>,
        >,
        allocator<pair<*mut T, unique_ptr<U, default_delete<U>>>>,
        tuple_1<*const *mut T>,
        tuple_0,
        __hash_table<
            __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
            __unordered_map_hasher<
                *mut T,
                pair<*mut T, unique_ptr<U, default_delete<U>>>,
                HashPtr<*mut T>,
                equal_to<*mut T>,
            >,
            __unordered_map_equal<
                *mut T,
                pair<*mut T, unique_ptr<U, default_delete<U>>>,
                equal_to<*mut T>,
                HashPtr<*mut T>,
            >,
            pair<*mut T, unique_ptr<U, default_delete<U>>>,
        >,
    >,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const *mut T>,
        *mut tuple_0,
    ) -> pair<
        __hash_iterator<
            *mut __hash_node<
                __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                pair<*mut T, unique_ptr<U, default_delete<U>>>,
            >,
        >,
        bool,
    > + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const *mut T>,
    __args_3: *mut tuple_0,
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
{
    __try_key_extraction_impl_piecewise_construct_t_ptr_2::<T, U>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_tuple_ptr_tuple<T: Copy, U: Copy, V: Copy>(
    __with_key: HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<*mut T, U>,
        __unordered_map_hasher<*mut T, pair<*mut T, U>, HashPtr<*mut T>, equal_to<*mut T>>,
        __unordered_map_equal<*mut T, pair<*mut T, U>, equal_to<*mut T>, HashPtr<*mut T>>,
        allocator<pair<*mut T, U>>,
        tuple_1<*const *mut T>,
        tuple_0,
        __hash_table<
            __hash_value_type<*mut T, U>,
            __unordered_map_hasher<*mut T, pair<*mut T, U>, HashPtr<*mut T>, equal_to<*mut T>>,
            __unordered_map_equal<*mut T, pair<*mut T, U>, equal_to<*mut T>, HashPtr<*mut T>>,
            pair<*mut T, U>,
        >,
    >,
    __without_key: impl Fn(
        piecewise_construct_t,
        tuple_1<*const *mut T>,
        tuple_0,
    )
        -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>, bool>
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const *mut T>,
    __args_3: *mut tuple_0,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>, bool>
where
    unique_ptr_2<
        __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>>,
    >: rt::Destroy,
    *mut __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>: ConstructAtSimd128ReplaceLaneOp<
            usize,
            allocator<__hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>,
            piecewise_construct_t,
            tuple_1<*const *mut T>,
            tuple_0,
            V,
        >,
{
    __try_key_extraction_impl_piecewise_construct_t_ptr::<T, U, V>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_instruction_operand<T: Copy>(
    __with_key: impl Fn(*const InstructionOperand, *const InstructionOperand) -> PairInstructionOperandTreeIterator + Copy,
    __without_key: impl Fn(T) -> PairInstructionOperandTreeIterator + Copy,
    __args: *const InstructionOperand,
) -> PairInstructionOperandTreeIterator {
    __try_key_extraction_impl_instruction_operand::<T>(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_node<T: Copy>(
    __with_key: impl Fn(*const *mut Node, *const *mut Node) -> PairNodeTreeIterator + Copy,
    __without_key: impl Fn(T) -> PairNodeTreeIterator + Copy,
    __args: *const *mut Node,
) -> PairNodeTreeIterator {
    __try_key_extraction_impl_node::<T>(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_op_index<T: Copy>(
    __with_key: impl Fn(*const OpIndex, *const OpIndex) -> PairOpIndexTreeIterator + Copy,
    __without_key: impl Fn(T) -> PairOpIndexTreeIterator + Copy,
    __args: *const OpIndex,
) -> PairOpIndexTreeIterator {
    __try_key_extraction_impl_op_index::<T>(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_closure_capture(
    __with_key: impl Fn(
        *const *mut Capture,
        *const piecewise_construct_t,
        *mut tuple_1<*const *mut Capture>,
        *mut tuple_1_2<*mut *mut ZoneList<i32>>,
    ) -> pair<TreeIteratorI32ZoneList, bool>
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const *mut Capture>,
        *mut tuple_1_2<*mut *mut ZoneList<i32>>,
    ) -> pair<TreeIteratorI32ZoneList, bool>
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const *mut Capture>,
    __args_3: *mut tuple_1_2<*mut *mut ZoneList<i32>>,
) -> pair<TreeIteratorI32ZoneList, bool> {
    __try_key_extraction_impl_piecewise_construct_t_capture(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

#[cfg(feature = "torque_base")]
pub unsafe fn __try_key_extraction_source_id<T: Copy>(
    __with_key: TreeEmplaceUniqueClosure_3<
        __value_type<SourceId, T>,
        __map_value_compare<SourceId, pair<SourceId, T>, less<SourceId>>,
        allocator<pair<SourceId, T>>,
        tuple_1<*const SourceId>,
    >,
    __without_key: TreeEmplaceUniqueClosure_4<
        __value_type<SourceId, T>,
        __map_value_compare<SourceId, pair<SourceId, T>, less<SourceId>>,
        allocator<pair<SourceId, T>>,
        tuple_1<*const SourceId>,
    >,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const SourceId>,
    __args_3: *mut tuple_0,
) -> pair<
    __tree_iterator<__value_type<SourceId, T>, *mut __tree_node<__value_type<SourceId, T>, pair<SourceId, T>>>,
    bool,
>
where
    unique_ptr_2<
        __tree_node<__value_type<SourceId, T>, pair<SourceId, T>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<SourceId, T>, pair<SourceId, T>>>>,
    >: rt::Destroy,
    T: lazy_instance::Construct,
{
    __try_key_extraction_impl_piecewise_construct_t_source_id::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

#[inline]
pub unsafe fn __libcpp_unreachable() -> ! { rt::unreachable() }

#[cfg(feature = "libv8.so")]
#[path = "../embed/lib/utility.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
