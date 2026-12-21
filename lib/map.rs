// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/map

use crate::include::v8_maybe;
use crate::include::v8_platform::Task;
use crate::lib::{memory, tree, utility};
use crate::lib::algorithm::{CallVoid, EqualIterImpl, UnwrapIterImplFalse, __equal_to, equal};
use crate::lib::array::array;
use crate::lib::compare::{Closure, weak_ordering};
use crate::lib::functional::{LessVoid, __identity, less};
use crate::lib::hash_table::ConstructAtBasicBlock;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::reverse_iterator;
use crate::lib::memory::{
    AllocatorI32I32Pair, AllocatorIsize, AllocatorStringPairUsize, AllocatorUsizePairBool, AllocatorUsizePairU32,
    ConstructAtChunkSourceChunk, Deallocate, UniquePtrI32VectorDefaultDelete, __static_fancy_pointer_cast, allocator,
    allocator_traits, default_delete, pointer_traits, shared_ptr, unique_ptr, unique_ptr_2, weak_ptr,
};
use crate::lib::optional::optional;
use crate::lib::stdexcept::__throw_out_of_range_2;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tree::{
    AssignMove, CallString, CallWithValue, CallWithValueUsize, ConstructFromTree, ConstructNode,
    ConstructNodeAstModuleRequest, ConstructNodeStr, ConstructNodeU8, CopyConstructTree, Destroy, FindEqual,
    FindEqualAstRawString, FindEqualWithHint, FindLeafHigh, Greater_2, Less_2, LowerUpperBoundUniqueImpl,
    LowerUpperBoundUniqueImplAddressRegion, MoveAssign, TreeConstIteratorI32ValueTypeI32Pair, TreeI32Usize,
    TreeNodeBoolU32, TreeNodeBoolUsizeValueType, TreeNodeI32I32ValueType, TreeNodeI32Pair, TreeNodeI32String,
    TreeNodeI32StringView, TreeNodeI32U32, TreeNodeI32UnorderedSet, TreeNodeI32Usize, TreeNodeI32Vector,
    TreeNodeStringBasicStringU32, TreeNodeStringConst, TreeNodeStringMapUsize, TreeNodeTimeTicks, TreeNodeU32F64,
    TreeNodeU32I32, TreeNodeU32PairU8, TreeNodeU32U32, TreeNodeU32UsizeValueType, TreeNodeU8, TreeNodeU8Ptr,
    TreeNodeUsizeI32, TreeNodeUsizeString, TreeNodeUsizeUsize, TreeNodeWasmCodePointer, TreeTask, __tree, __tree_2,
    __tree_const_iterator, __tree_iterator, __tree_node, __tree_node_2, __tree_node_destructor,
};
use crate::lib::tuple::{forward_as_tuple, forward_as_tuple_2, forward_as_tuple_with_arg, tuple, tuple_0, tuple_1};
use crate::lib::unordered_set::UnorderedSetI32EqualTo;
use crate::lib::utility::{
    DefaultThreeWayComparatorIsize, DefaultThreeWayComparatorUsizeUsize, LazySynthThreeWayComparatorUsizeArray,
    LazySynthThreeWayComparatorUsizePair, NewWithWrapperTypeInfo, PIECEWISE_CONSTRUCT, PIECEWISE_CONSTRUCT_STATIC,
    PairF64Const, PairStringBasicStringSyncPointState, PairUsizeConstUsize, __default_three_way_comparator,
    __default_three_way_comparator_2, __eager_compare_result, __lazy_compare_result, __lazy_synth_three_way_comparator,
    __lazy_synth_three_way_comparator_2, pair, piecewise_construct_t, swap_mut_less,
};
use crate::lib::vector::{VectorU32PairU8, vector};
use crate::opaque::{ValueTypeSyncPointState, ValueTypeTask, ValueTypeUsize, __value_type};
use crate::src::base::iterator;
use crate::src::base::logging::{EqUsize, Ne};
use crate::src::base::platform::time::TimeTicks;
use crate::src::base::small_map::{Call, Emplace, New, SmallMapMap, select_equal_key_equal_key};
use crate::src::base::synchronization_point_support::SyncPointState;
use crate::src::common::globals::WasmCodePointer;
use crate::src::maglev::maglev_kna_map;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{Begin, End};
use rt::{Place as _, Ptr, Text as _};
use std::marker::PhantomData;
#[cfg(feature = "benchmarks")]
use crate::lib::tree::{TreeNodeCounter, TreeNodeCounterStat};
#[cfg(feature = "benchmarks")]
use crate::test_::benchmarks::cpp::bindings::WrapperTypeInfo;
#[cfg(feature = "benchmarks")]
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::Counter;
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
use crate::lib::utility::PairU32ConstRootIndex;
#[cfg(feature = "mksnapshot")]
use crate::opaque::ValueTypeRootIndex;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::program::Program;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::selection::SelectorRegistryEntry;
#[cfg(feature = "redline")]
use crate::experimental::redline::engine::fuzzer::SignatureInfo;
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::generator::Generator;
#[cfg(feature = "redline")]
use crate::experimental::redline::mutators::mutator::Mutator;
#[cfg(feature = "redline")]
use crate::experimental::redline::mutators::probing::Hit;
#[cfg(feature = "redline")]
use crate::lib::tree::TreeNodeSignatureInfo;
#[cfg(feature = "redline")]
use crate::lib::utility::PairStringBasicStringHit;
#[cfg(feature = "redline")]
use crate::opaque::ValueTypeHit;
#[cfg(feature = "shell")]
use crate::lib::utility::{
    LazySynthThreeWayComparatorStringString, LazySynthThreeWayComparatorStringVoidModuleType,
    LazySynthThreeWayComparatorStringVoidScriptType, PairIsolateConstFunction, PairStringPairConstCachedData,
    PairStringPairConstModule, PairStringPairConstObject, PairWorkerConst,
};
#[cfg(feature = "shell")]
use crate::opaque::{ValueTypeCachedData, ValueTypeContext, ValueTypeFunction, ValueTypeModuleString, ValueTypeObject};
#[cfg(feature = "shell")]
use crate::src::d8::d8::{ModuleType, Worker};
#[cfg(feature = "testing")]
use crate::lib::memory::AllocatorI32DevToolsSession;
#[cfg(feature = "testing")]
use crate::lib::tree::{TreeNodeContext, TreeNodeI32Map, TreeNodeMockObjectState, TreeNodeTypeParameterizedTestSuiteInfo};
#[cfg(feature = "testing")]
use crate::lib::utility::PairU16Const;
#[cfg(feature = "testing")]
use crate::lib::vector::VectorContextGlobal;
#[cfg(feature = "testing")]
use crate::test_::inspector::devtools_session::DevToolsSession;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googlemock::src::gmock_spec_builders::MockObjectState;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::TypeParameterizedTestSuiteInfo;
#[cfg(feature = "torque_base")]
use crate::lib::memory::AllocatorStringPairAnnotationParameter;
#[cfg(feature = "torque_base")]
use crate::lib::set::SetSourceId;
#[cfg(feature = "torque_base")]
use crate::lib::tree::{
    TreeInstanceTypeTreeI32, TreeNodeAggregateType, TreeNodeBitFieldStructDeclaration, TreeNodeClassType,
    TreeNodeJsonObject, TreeNodeJsonValue, TreeNodeLocalValue, TreeNodePublishDiagnosticsNotification,
    TreeNodeSourceIdString, TreeNodeSourcePosition, TreeNodeSourcePositionPair,
    TreeNodeStringBasicStringDefinitionLocation, TreeNodeStringMapSourcePosition, TreeNodeSymbolString,
    TreeNodeVisitResult,
};
#[cfg(feature = "torque_base")]
use crate::lib::utility::{
    PairI32ConstInstanceTypeTree, PairInstanceTypeTree, PairSourceIdConst, PairStringBasicStringExternMacro,
};
#[cfg(feature = "torque_base")]
use crate::lib::vector::VectorSourcePosition;
#[cfg(feature = "torque_base")]
use crate::opaque::{ValueTypeExternMacro, ValueTypeInstanceTypeTreeI32, ValueTypeInstanceTypeTreeInstanceTypeTree};
#[cfg(feature = "torque_base")]
use crate::src::torque::ast::{AnnotationParameter, BitFieldStructDeclaration};
#[cfg(feature = "torque_base")]
use crate::src::torque::declarable::{Declarable, ExternMacro};
#[cfg(feature = "torque_base")]
use crate::src::torque::earley_parser::Symbol;
#[cfg(feature = "torque_base")]
use crate::src::torque::global_context::PerFileStreams;
#[cfg(feature = "torque_base")]
use crate::src::torque::implementation_visitor::LocalValue;
#[cfg(feature = "torque_base")]
use crate::src::torque::instance_type_generator::{CompareUnconstrainedTypes, InstanceTypeTree};
#[cfg(feature = "torque_base")]
use crate::src::torque::instructions::DefinitionLocation;
#[cfg(feature = "torque_base")]
use crate::src::torque::ls::json::JsonValue;
#[cfg(feature = "torque_base")]
use crate::src::torque::ls::message::PublishDiagnosticsNotification;
#[cfg(feature = "torque_base")]
use crate::src::torque::source_positions::{SourceId, SourcePosition};
#[cfg(feature = "torque_base")]
use crate::src::torque::types::{AggregateType, ClassType, VisitResult};
#[cfg(feature = "unittests")]
use crate::experimental::fuzztests::modules_fuzztest::ExportSnapshot;
#[cfg(feature = "unittests")]
use crate::lib::iterator::__libcpp_erase_if_container;
#[cfg(feature = "unittests")]
use crate::lib::json::value::{CZString, Value};
#[cfg(feature = "unittests")]
use crate::lib::memory::AllocatorShuffleKey;
#[cfg(feature = "unittests")]
use crate::lib::tree::{
    TreeNodeBlock, TreeNodeCanonicalTypeIndex, TreeNodeCapturedOperation, TreeNodeConstant, TreeNodeExportSnapshot,
    TreeNodeI32MachineRepresentation, TreeNodeI32UseCounterFeature, TreeNodeInterpreterStateKey,
    TreeNodeMachineRepresentation, TreeNodeMutablePage, TreeNodeStringBasicStringCrashKeyId, TreeNodeValue,
    TreeStringBasicStringCrashKeyId,
};
#[cfg(feature = "unittests")]
use crate::lib::utility::{
    PairMachineRepresentationConstAllocatedOperand, PairMachineRepresentationConstConstantOperand,
    PairStringBasicStringGcHistogram,
};
#[cfg(feature = "unittests")]
use crate::opaque::{ValueTypeAllocatedOperand, ValueTypeConstantOperand};
#[cfg(feature = "unittests")]
use crate::src::maglev::maglev_kna_map::KnaMap_2;
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::smallmap_unittest::MoveOnlyType;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::gap_resolver_unittest::InterpreterStateKey;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::reducer_test::CapturedOperation;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::gc_tracer_unittest::GcHistogram;
#[cfg(feature = "unittests")]
use crate::test_::unittests::maglev::maglev_kna_map_unittest::KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_5;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::run_wasm_simd_unittest::ShuffleKey;
#[cfg(feature = "v8")]
use crate::gen_::src::inspector::protocol::Debugger::Location;
#[cfg(feature = "v8")]
use crate::include::v8_isolate::Isolate;
#[cfg(feature = "v8")]
use crate::lib::memory::{AllocatorI32PairF64, AllocatorI32PairI32String16, AllocatorUsize};
#[cfg(feature = "v8")]
use crate::lib::optional::OptionalMoveBaseNativeModule;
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
    TreeCodeEntryMapInfo, TreeNodeAllocatedOperand, TreeNodeAssessment, TreeNodeAstNodeSourceRanges,
    TreeNodeAstRawString, TreeNodeBasicBlock, TreeNodeBlockAssessments, TreeNodeBoundsCheckInfo,
    TreeNodeBranchCondition, TreeNodeBreakpointInfo, TreeNodeBytecodeGraphBuilderEnvironment, TreeNodeCaseClause,
    TreeNodeChooseOneOfTwoPredecessorStatesDummy, TreeNodeCodeEntryMapInfo, TreeNodeCompilationPriority,
    TreeNodeComputeStateFromManyPredecessorsVote, TreeNodeContextScopeInfo, TreeNodeDelayedAssessments,
    TreeNodeFieldInfo, TreeNodeFieldInfo_2, TreeNodeFieldOrElementValue, TreeNodeFloat64Constant,
    TreeNodeHeadAndTailIsolate, TreeNodeHeadAndTailVoid, TreeNodeHeapConstantHeapObjectRef, TreeNodeHeapConstantUsize,
    TreeNodeHoleyFloat64Constant, TreeNodeI32InstructionOperand, TreeNodeI32TopLevelLiveRange, TreeNodeI32ZoneList,
    TreeNodeI32ZoneMap, TreeNodeI8UniqueArray, TreeNodeInductionVariable, TreeNodeInlinedAllocation,
    TreeNodeInliningTree, TreeNodeInstructionOperand, TreeNodeInt32Constant, TreeNodeIntPtrConstant,
    TreeNodeJitAllocation, TreeNodeJitPage, TreeNodeJumpInfo, TreeNodeLabelArray, TreeNodeLabelPair,
    TreeNodeMapRefZoneCompactSet, TreeNodeMapRefZoneVector, TreeNodeMeasureUnit, TreeNodeMigrateMovesDummy,
    TreeNodeMovableLabel, TreeNodeNameMap, TreeNodeNodeBasicBlock, TreeNodeNodeCodeAssemblerVariableImpl,
    TreeNodeNodeObservation, TreeNodeNodePersistentMapI32, TreeNodeNodePersistentMapNodeFieldInfo,
    TreeNodeNodePersistentMapNodeFieldOrElementValue, TreeNodeNodePersistentMapU32, TreeNodeNodeVariable,
    TreeNodeNodeVector, TreeNodeNodeWithType, TreeNodeOpIndex, TreeNodeOrderedStats, TreeNodeOsrScopeState,
    TreeNodePageMemoryRegion, TreeNodePerContextData, TreeNodePhaseStats, TreeNodePhiMapValue, TreeNodeRange,
    TreeNodeRangeStack, TreeNodeRootConstant, TreeNodeSmiConstant, TreeNodeSourceTextModuleDescriptorEntry,
    TreeNodeStackSegment, TreeNodeTaggedIndexConstant, TreeNodeTree, TreeNodeTrustedConstant,
    TreeNodeU32PairCallTargetVector, TreeNodeU32Smi, TreeNodeUint32Constant, TreeNodeUsePosition, TreeNodeUsizeMoveKey,
    TreeNodeUsizeOpIndex, TreeNodeUsizeZone, TreeNodeV8InspectorSessionImpl, TreeNodeWasmCode, TreeNodeWireBytesRef,
    TreeSourceTextModuleDescriptorEntryAstRawStringComparer,
};
#[cfg(feature = "v8")]
use crate::lib::utility::{
    DefaultThreeWayComparatorUsizeNode, LazySynthThreeWayComparatorNode, LazySynthThreeWayComparatorSlotKind,
    PairCodeAssemblerVariableImplConst, PairIsizeConst, PairLabelConst, PairNativeModuleCacheKeyConst,
    PairOpIndexConst, PairSlotKindConst, PairString16ConstDisassemblyCollectorImpl, PairString16ConstLocation,
    PairStringBasicStringCalendar, PairStringBasicStringDateTimePatternGenerator,
    PairStringBasicStringSimpleDateFormat, PairUsizeConstAllocationNode, PairUsizeConstWasmCode,
};
#[cfg(feature = "v8")]
use crate::lib::vector::{VectorI8UniqueArray, VectorU32PairCallTargetVector};
#[cfg(feature = "v8")]
use crate::opaque::{
    ValueTypeAllocationNode, ValueTypeCalendar, ValueTypeDateTimePatternGenerator, ValueTypeDisassemblyCollectorImpl,
    ValueTypeI32, ValueTypeI32Vector, ValueTypeLocation, ValueTypeNativeModule, ValueTypeNode, ValueTypeOpIndex,
    ValueTypeProtocolPromiseHandler, ValueTypeSimpleDateFormat, ValueTypeWasmCode,
};
#[cfg(feature = "v8")]
use crate::src::ast::ast::CaseClause;
#[cfg(feature = "v8")]
use crate::src::ast::ast_source_ranges::AstNodeSourceRanges;
#[cfg(feature = "v8")]
use crate::src::ast::ast_value_factory::AstRawString;
#[cfg(feature = "v8")]
use crate::src::ast::modules::{AstRawStringComparer, SourceTextModuleDescriptorEntry};
#[cfg(feature = "v8")]
use crate::src::base::vector::Vector;
#[cfg(feature = "v8")]
use crate::src::codegen::assembler::JumpInfo;
#[cfg(feature = "v8")]
use crate::src::codegen::label::Label;
#[cfg(feature = "v8")]
use crate::src::common::code_memory_access::{JitAllocation, JitPage, StlAllocator};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction::{AllocatedOperand, InstructionOperand, ParallelMove, RpoNumber};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::move_optimizer::{MigrateMovesDummy, MoveKey};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::register_allocator::{
    ChooseOneOfTwoPredecessorStatesDummy, ComputeStateFromManyPredecessorsVote, DelayedInsertionMapCompare,
    PhiMapValue, TopLevelLiveRange, TopLevelLiveRangeComparator, UsePosition,
};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::register_allocator_verifier::{
    Assessment, BlockAssessments, DelayedAssessments, OperandAsKeyLess,
};
#[cfg(feature = "v8")]
use crate::src::compiler::branch_elimination::BranchCondition;
#[cfg(feature = "v8")]
use crate::src::compiler::bytecode_graph_builder::BytecodeGraphBuilderEnvironment;
#[cfg(feature = "v8")]
use crate::src::compiler::code_assembler::{CodeAssemblerVariableImpl, ImplComparator};
#[cfg(feature = "v8")]
use crate::src::compiler::csa_load_elimination::CsaLoadEliminationFieldInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::escape_analysis::Variable;
#[cfg(feature = "v8")]
use crate::src::compiler::heap_refs::{HeapObjectRef, MapRef};
#[cfg(feature = "v8")]
use crate::src::compiler::load_elimination::LoadEliminationFieldInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::loop_variable_optimizer::InductionVariable;
#[cfg(feature = "v8")]
use crate::src::compiler::node::Node;
#[cfg(feature = "v8")]
use crate::src::compiler::node_observer::NodeObservation;
#[cfg(feature = "v8")]
use crate::src::compiler::persistent_map::PersistentMap;
#[cfg(feature = "v8")]
use crate::src::compiler::schedule::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::OpIndex;
#[cfg(feature = "v8")]
use crate::src::compiler::wasm_gc_operator_reducer::NodeWithType;
#[cfg(feature = "v8")]
use crate::src::compiler::wasm_load_elimination::FieldOrElementValue;
#[cfg(feature = "v8")]
use crate::src::diagnostics::compilation_statistics::{OrderedStats, PhaseStats};
#[cfg(feature = "v8")]
use crate::src::execution::isolate;
#[cfg(feature = "v8")]
use crate::src::execution::futex_emulation::HeadAndTail;
#[cfg(feature = "v8")]
use crate::src::handles::handles::Handle_2;
#[cfg(feature = "v8")]
use crate::src::heap::base::stack::StackSegment;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::page_memory::PageMemoryRegion;
#[cfg(feature = "v8")]
use crate::src::inspector::injected_script::ProtocolPromiseHandler;
#[cfg(feature = "v8")]
use crate::src::inspector::string_16::String16;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_console_message::V8ConsoleMessageStoragePerContextData;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger_agent_impl::{BreakpointInfo, DisassemblyCollectorImpl};
#[cfg(feature = "v8")]
use crate::src::inspector::v8_inspector_session_impl::V8InspectorSessionImpl;
#[cfg(feature = "v8")]
use crate::src::interpreter::bytecode_generator::SlotKind;
#[cfg(feature = "v8")]
use crate::src::libplatform::default_foreground_task_runner::DefaultForegroundTaskRunner;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_compilation_unit::ContextScopeInfo;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_builder::OsrScopeState;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{
    Float64Constant, HeapConstant, HoleyFloat64Constant, InlinedAllocation, Int32Constant, IntPtrConstant,
    RootConstant, SmiConstant, TaggedIndexConstant, TrustedConstant, Uint32Constant, ValueNode,
};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_post_hoc_optimizations_processors::BoundsCheckInfo;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_range::Range;
#[cfg(feature = "v8")]
use crate::src::objects::script::Script;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::TaggedSmi;
#[cfg(feature = "v8")]
use crate::src::parsing::import_attributes::ImportAttributesKeyComparer;
#[cfg(feature = "v8")]
use crate::src::parsing::scanner::ScannerLocation;
#[cfg(feature = "v8")]
use crate::src::profiler::allocation_tracker::RangeStack;
#[cfg(feature = "v8")]
use crate::src::profiler::profile_generator::CodeEntryMapInfo;
#[cfg(feature = "v8")]
use crate::src::profiler::sampling_heap_profiler::AllocationNode;
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_ast::{Capture, CharacterClassStringLess, Tree};
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_parser::{CaptureNameLess, ParseMode};
#[cfg(feature = "v8")]
use crate::src::roots::roots::RootIndex;
#[cfg(feature = "v8")]
use crate::src::runtime::runtime_test_wasm::WasmCompileControls;
#[cfg(feature = "v8")]
use crate::src::wasm::baseline::liftoff_compiler::MovableLabel;
#[cfg(feature = "v8")]
use crate::src::wasm::inlining_tree::InliningTree;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_engine::NativeModuleCacheKey;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_module::{CompilationPriority, NameMap, WireBytesRef};
#[cfg(feature = "v8")]
use crate::src::zone::zone::{Zone, ZoneObject};
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::ZoneAllocator;
#[cfg(feature = "v8")]
use crate::src::zone::zone_compact_set::ZoneCompactSet;
#[cfg(feature = "v8")]
use crate::src::zone::zone_containers::{NodeVector, SmallZoneVector, ZoneMap, ZoneVector};
#[cfg(feature = "v8")]
use crate::src::zone::zone_list::ZoneList;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::compare::strong_ordering;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::list::list;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{ConstructAtItem, ConstructWithNaString};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::stdexcept::__throw_out_of_range;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tree::{
    CallString_2, ConstructNodePiecewiseConstructT, ConstructNodeString, Greater_3, Less_3, TreeStringBasicStringString,
};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::internal::pointer_policies::StrongPersistentPolicy;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::persistent::BasicPersistent;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_callbacks::CrashKeyId;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_context::Context;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_function::Function;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_isolate::UseCounterFeature;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_object::Object;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_persistent_handle::Global;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_script::{CachedData, Module, ScriptType};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_template::ObjectTemplate;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::machine_type::MachineRepresentation;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::backend::instruction::{CompareOperandModuloType, Constant, ConstantOperand, Instruction};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::graph::Block;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::mutable_page::MutablePage;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::value_type::CanonicalTypeIndex;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::wasm_opcodes::WasmOpcode;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare<_Key, _CP, _Compare> {
    pub _empty: u8,
    pub _of: PhantomData<(_Key, _CP, _Compare)>,
}

#[cfg(feature = "benchmarks")]
pub type MapValueCompareObjectTemplateWrapperTypeInfo = __map_value_compare<
    Ptr<WrapperTypeInfo>,
    pair<Ptr<WrapperTypeInfo>, Global<ObjectTemplate>>,
    less<Ptr<WrapperTypeInfo>>,
>;

#[cfg(feature = "benchmarks")]
pub type MapValueCompareObjectTemplateVoid =
    __map_value_compare<Ptr<WrapperTypeInfo>, pair<Ptr<WrapperTypeInfo>, Global<ObjectTemplate>>, LessVoid>;

#[cfg(feature = "unittests")]
pub type MapValueCompareValue = __map_value_compare<CZString, pair<CZString, Value>, less<CZString>>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareSymbolFn = __map_value_compare<
    Option<unsafe fn(*mut Ptr<i8>) -> bool>,
    pair<Option<unsafe fn(*mut Ptr<i8>) -> bool>, Symbol>,
    less<Option<unsafe fn(*mut Ptr<i8>) -> bool>>,
>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareSymbolVoid = __map_value_compare<
    Option<unsafe fn(*mut Ptr<i8>) -> bool>,
    pair<Option<unsafe fn(*mut Ptr<i8>) -> bool>, Symbol>,
    LessVoid,
>;

pub type MapValueCompareI8CharTraitsStringConst = __map_value_compare<string, pair<string, string>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareI8CharTraitsMeasureUnit = __map_value_compare<string, pair<string, MeasureUnit>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueComparePageMemoryRegionStr =
    __map_value_compare<Ptr<u8>, pair<Ptr<u8>, Ptr<PageMemoryRegion>>, less<Ptr<u8>>>;

#[cfg(feature = "v8")]
pub type MapValueComparePageMemoryRegionVoid =
    __map_value_compare<Ptr<u8>, pair<Ptr<u8>, Ptr<PageMemoryRegion>>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareSourceTextModuleDescriptorEntryAstRawString = __map_value_compare<
    Ptr<AstRawString>,
    pair<Ptr<AstRawString>, Ptr<SourceTextModuleDescriptorEntry>>,
    less<Ptr<AstRawString>>,
>;

#[cfg(feature = "v8")]
pub type MapValueCompareSourceTextModuleDescriptorEntryVoid =
    __map_value_compare<Ptr<AstRawString>, pair<Ptr<AstRawString>, Ptr<SourceTextModuleDescriptorEntry>>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareSourceTextModuleDescriptorEntryAstRawStringComparer = __map_value_compare<
    Ptr<AstRawString>,
    pair<Ptr<AstRawString>, Ptr<SourceTextModuleDescriptorEntry>>,
    AstRawStringComparer,
>;

#[cfg(feature = "v8")]
pub type MapValueCompareAstRawString = __map_value_compare<
    Ptr<AstRawString>,
    pair<Ptr<AstRawString>, pair<Ptr<AstRawString>, ScannerLocation>>,
    ImportAttributesKeyComparer,
>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareStringExternMacro =
    __map_value_compare<Ptr<ExternMacro>, pair<Ptr<ExternMacro>, string>, less<Ptr<ExternMacro>>>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareStringVoidExternMacro =
    __map_value_compare<Ptr<ExternMacro>, pair<Ptr<ExternMacro>, string>, LessVoid>;

pub type MapValueCompareU8PtrPtr =
    __map_value_compare<Ptr<Ptr<rt::c_void>>, pair<Ptr<Ptr<rt::c_void>>, Ptr<u8>>, less<Ptr<Ptr<rt::c_void>>>>;

pub type MapValueCompareU8PtrLess =
    __map_value_compare<Ptr<Ptr<rt::c_void>>, pair<Ptr<Ptr<rt::c_void>>, Ptr<u8>>, LessVoid>;

#[cfg(feature = "cctest")]
pub type MapValueCompareCodeEventEntryPtr =
    __map_value_compare<Ptr<rt::c_void>, pair<Ptr<rt::c_void>, CodeEventEntry>, less<Ptr<rt::c_void>>>;

#[cfg(feature = "cctest")]
pub type MapValueCompareCodeEventEntryLess =
    __map_value_compare<Ptr<rt::c_void>, pair<Ptr<rt::c_void>, CodeEventEntry>, LessVoid>;

#[cfg(feature = "testing")]
pub type MapValueCompareMockObjectStatePtr =
    __map_value_compare<Ptr<rt::c_void>, pair<Ptr<rt::c_void>, MockObjectState>, less<Ptr<rt::c_void>>>;

#[cfg(feature = "testing")]
pub type MapValueCompareMockObjectStateLess =
    __map_value_compare<Ptr<rt::c_void>, pair<Ptr<rt::c_void>, MockObjectState>, LessVoid>;

pub type MapValueCompareU32F64 = __map_value_compare<f64, pair<f64, u32>, less<f64>>;

pub type MapValueCompareU32VoidF64 = __map_value_compare<f64, pair<f64, u32>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareOsrScopeStateI32 = __map_value_compare<i32, pair<i32, OsrScopeState>, less<i32>>;

#[cfg(feature = "v8")]
pub type MapValueCompareOsrScopeStateVoid = __map_value_compare<i32, pair<i32, OsrScopeState>, LessVoid>;

#[cfg(feature = "benchmarks")]
pub type MapValueComparePerFamilyRunReportsI32 = __map_value_compare<i32, pair<i32, PerFamilyRunReports>, less<i32>>;

#[cfg(feature = "benchmarks")]
pub type MapValueComparePerFamilyRunReportsVoid = __map_value_compare<i32, pair<i32, PerFamilyRunReports>, LessVoid>;

#[cfg(feature = "unittests")]
pub type MapValueCompareInstruction = __map_value_compare<i32, pair<i32, Ptr<Instruction>>, less<i32>>;

#[cfg(feature = "testing")]
pub type MapValueCompareDevToolsSessionI32 =
    __map_value_compare<i32, pair<i32, BasicPersistent<DevToolsSession, StrongPersistentPolicy>>, less<i32>>;

#[cfg(feature = "testing")]
pub type MapValueCompareDevToolsSessionVoid =
    __map_value_compare<i32, pair<i32, BasicPersistent<DevToolsSession, StrongPersistentPolicy>>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareStackSegmentI32 = __map_value_compare<i32, pair<i32, StackSegment>, less<i32>>;

#[cfg(feature = "v8")]
pub type MapValueCompareStackSegmentVoid = __map_value_compare<i32, pair<i32, StackSegment>, LessVoid>;

pub type MapValueCompareI32I32 = __map_value_compare<i32, pair<i32, i32>, less<i32>>;

impl<_Key: Copy, T: Copy> __map_value_compare<_Key, pair<_Key, T>, less<_Key>> {
    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.p().cast::<less<_Key>>().assign(less::<_Key> { _empty: 0, _of: PhantomData });
        self.p()
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.p().cast::<less<_Key>>().assign_move(less::<_Key> { _empty: 0, _of: PhantomData });
        self.p()
    }

    #[inline]
    pub unsafe fn call_pair(self, __x: pair<_Key, T>, __y: pair<_Key, T>) -> bool
    where
        less<_Key>: Call<_Key>,
    {
        <less<_Key> as Call<_Key>>::call(&less::<_Key> { _empty: 0, _of: PhantomData }, __x.first, __y.first)
    }

    #[inline]
    pub unsafe fn call(self, __x: Ptr<pair<_Key, T>>, __y: Ptr<pair<_Key, T>>) -> bool
    where
        less<_Key>: Call<_Key>,
    {
        <less<_Key> as Call<_Key>>::call(&less::<_Key> { _empty: 0, _of: PhantomData }, __x.first, __y.first)
    }

    #[inline]
    pub unsafe fn call_value_pair(self, __x: pair<_Key, T>, __y: _Key) -> bool
    where
        less<_Key>: Call<_Key>,
    {
        <less<_Key> as Call<_Key>>::call(&less::<_Key> { _empty: 0, _of: PhantomData }, __x.first, __y)
    }

    #[inline]
    pub unsafe fn call_value(self, __x: Ptr<pair<_Key, T>>, __y: _Key) -> bool
    where
        less<_Key>: Call<_Key>,
    {
        <less<_Key> as Call<_Key>>::call(&less::<_Key> { _empty: 0, _of: PhantomData }, __x.first, __y)
    }

    #[inline]
    pub unsafe fn swap(&self, __y: Ptr<Self>) { swap_mut_less::<_Key>(self.p().cast(), __y.cast()); }
}

pub type MapValueCompareI32VoidI32 = __map_value_compare<i32, pair<i32, i32>, LessVoid>;

pub type MapValueCompareI32PairI32 = __map_value_compare<i32, pair<i32, pair<i32, i32>>, less<i32>>;

pub type MapValueCompareI32PairVoid = __map_value_compare<i32, pair<i32, pair<i32, i32>>, LessVoid>;

pub type MapValueCompareStringI32 = __map_value_compare<i32, pair<i32, string>, less<i32>>;

pub type MapValueCompareStringVoidI32 = __map_value_compare<i32, pair<i32, string>, LessVoid>;

pub type MapValueCompareI32UnorderedSetI32 = __map_value_compare<i32, pair<i32, UnorderedSetI32EqualTo>, less<i32>>;

pub type MapValueCompareI32UnorderedSetVoid = __map_value_compare<i32, pair<i32, UnorderedSetI32EqualTo>, LessVoid>;

#[cfg(feature = "testing")]
pub type MapValueCompareContextI32 = __map_value_compare<i32, pair<i32, VectorContextGlobal>, less<i32>>;

#[cfg(feature = "testing")]
pub type MapValueCompareContextVoid = __map_value_compare<i32, pair<i32, VectorContextGlobal>, LessVoid>;

pub type MapValueCompareU32I32 = __map_value_compare<i32, pair<i32, u32>, less<i32>>;

pub type MapValueCompareU32VoidI32 = __map_value_compare<i32, pair<i32, u32>, LessVoid>;

pub type MapValueCompareUsizeI32 = __map_value_compare<i32, pair<i32, usize>, less<i32>>;

pub type MapValueCompareUsizeVoidI32 = __map_value_compare<i32, pair<i32, usize>, LessVoid>;

#[cfg(feature = "unittests")]
pub type MapValueCompareI32MoveOnlyTypeI32 = __map_value_compare<i32, pair<i32, MoveOnlyType<i32>>, less<i32>>;

#[cfg(feature = "unittests")]
pub type MapValueCompareI32MoveOnlyTypeVoid = __map_value_compare<i32, pair<i32, MoveOnlyType<i32>>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareCaseClauseI32 = __map_value_compare<i32, pair<i32, Ptr<CaseClause>>, less<i32>>;

#[cfg(feature = "v8")]
pub type MapValueCompareCaseClauseVoid = __map_value_compare<i32, pair<i32, Ptr<CaseClause>>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareScriptI32 = __map_value_compare<i32, pair<i32, Handle_2<Script>>, less<i32>>;

#[cfg(feature = "v8")]
pub type MapValueCompareScriptVoid = __map_value_compare<i32, pair<i32, Handle_2<Script>>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareJumpInfoI32 = __map_value_compare<i32, pair<i32, JumpInfo>, less<i32>>;

#[cfg(feature = "v8")]
pub type MapValueCompareJumpInfoVoid = __map_value_compare<i32, pair<i32, JumpInfo>, LessVoid>;

#[cfg(feature = "unittests")]
pub type MapValueCompareMutablePageI32 = __map_value_compare<i32, pair<i32, Ptr<MutablePage>>, less<i32>>;

#[cfg(feature = "unittests")]
pub type MapValueCompareMutablePageVoid = __map_value_compare<i32, pair<i32, Ptr<MutablePage>>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareI32ZoneMapI32 =
    __map_value_compare<i32, pair<i32, Ptr<ZoneMap<i32, Ptr<BasicBlock>>>>, less<i32>>;

#[cfg(feature = "v8")]
pub type MapValueCompareI32ZoneMapVoid =
    __map_value_compare<i32, pair<i32, Ptr<ZoneMap<i32, Ptr<BasicBlock>>>>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareBasicBlockI32 = __map_value_compare<i32, pair<i32, Ptr<BasicBlock>>, less<i32>>;

#[cfg(feature = "v8")]
pub type MapValueCompareBasicBlockVoid = __map_value_compare<i32, pair<i32, Ptr<BasicBlock>>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareBytecodeGraphBuilderEnvironmentI32 =
    __map_value_compare<i32, pair<i32, Ptr<BytecodeGraphBuilderEnvironment>>, less<i32>>;

#[cfg(feature = "v8")]
pub type MapValueCompareBytecodeGraphBuilderEnvironmentVoid =
    __map_value_compare<i32, pair<i32, Ptr<BytecodeGraphBuilderEnvironment>>, LessVoid>;

#[cfg(feature = "unittests")]
pub type MapValueCompareConstantI32 = __map_value_compare<i32, pair<i32, Constant>, less<i32>>;

#[cfg(feature = "unittests")]
pub type MapValueCompareConstantVoid = __map_value_compare<i32, pair<i32, Constant>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareInductionVariableI32 = __map_value_compare<i32, pair<i32, Ptr<InductionVariable>>, less<i32>>;

#[cfg(feature = "v8")]
pub type MapValueCompareInductionVariableVoid = __map_value_compare<i32, pair<i32, Ptr<InductionVariable>>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareNodePersistentMapI32 =
    __map_value_compare<i32, pair<i32, PersistentMap<Ptr<Node>, FieldOrElementValue>>, less<i32>>;

#[cfg(feature = "v8")]
pub type MapValueCompareNodePersistentMapVoidI32 =
    __map_value_compare<i32, pair<i32, PersistentMap<Ptr<Node>, FieldOrElementValue>>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueComparePhiMapValueI32 = __map_value_compare<i32, pair<i32, Ptr<PhiMapValue>>, less<i32>>;

#[cfg(feature = "v8")]
pub type MapValueComparePhiMapValueVoid = __map_value_compare<i32, pair<i32, Ptr<PhiMapValue>>, LessVoid>;

#[cfg(feature = "unittests")]
pub type MapValueCompareBlockI32 = __map_value_compare<i32, pair<i32, Ptr<Block>>, less<i32>>;

#[cfg(feature = "unittests")]
pub type MapValueCompareBlockVoid = __map_value_compare<i32, pair<i32, Ptr<Block>>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareContextScopeInfoI32 = __map_value_compare<i32, pair<i32, ContextScopeInfo>, less<i32>>;

#[cfg(feature = "v8")]
pub type MapValueCompareContextScopeInfoVoid = __map_value_compare<i32, pair<i32, ContextScopeInfo>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareInt32ConstantI32 = __map_value_compare<i32, pair<i32, Ptr<Int32Constant>>, less<i32>>;

#[cfg(feature = "v8")]
pub type MapValueCompareInt32ConstantVoid = __map_value_compare<i32, pair<i32, Ptr<Int32Constant>>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareSmiConstantI32 = __map_value_compare<i32, pair<i32, Ptr<SmiConstant>>, less<i32>>;

#[cfg(feature = "v8")]
pub type MapValueCompareSmiConstantVoid = __map_value_compare<i32, pair<i32, Ptr<SmiConstant>>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareTaggedIndexConstantI32 =
    __map_value_compare<i32, pair<i32, Ptr<TaggedIndexConstant>>, less<i32>>;

#[cfg(feature = "v8")]
pub type MapValueCompareTaggedIndexConstantVoid =
    __map_value_compare<i32, pair<i32, Ptr<TaggedIndexConstant>>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueComparePerContextDataI32 =
    __map_value_compare<i32, pair<i32, V8ConsoleMessageStoragePerContextData>, less<i32>>;

#[cfg(feature = "v8")]
pub type MapValueComparePerContextDataVoid =
    __map_value_compare<i32, pair<i32, V8ConsoleMessageStoragePerContextData>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareV8InspectorSessionImplI32 =
    __map_value_compare<i32, pair<i32, Ptr<V8InspectorSessionImpl>>, less<i32>>;

#[cfg(feature = "v8")]
pub type MapValueCompareV8InspectorSessionImplVoid =
    __map_value_compare<i32, pair<i32, Ptr<V8InspectorSessionImpl>>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareIntPtrConstantIsize = __map_value_compare<isize, pair<isize, Ptr<IntPtrConstant>>, less<isize>>;

#[cfg(feature = "v8")]
pub type MapValueCompareIntPtrConstantVoid = __map_value_compare<isize, pair<isize, Ptr<IntPtrConstant>>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompare4Usize =
    __map_value_compare<array<usize, 4>, pair<array<usize, 4>, Label>, less<array<usize, 4>>>;

#[cfg(feature = "v8")]
pub type MapValueCompare4Void = __map_value_compare<array<usize, 4>, pair<array<usize, 4>, Label>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareString16I32F64 =
    __map_value_compare<pair<i32, String16>, pair<pair<i32, String16>, f64>, less<pair<i32, String16>>>;

#[cfg(feature = "v8")]
pub type MapValueCompareString16VoidF64 =
    __map_value_compare<pair<i32, String16>, pair<pair<i32, String16>, f64>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareString16I32I32 =
    __map_value_compare<pair<i32, String16>, pair<pair<i32, String16>, i32>, less<pair<i32, String16>>>;

#[cfg(feature = "v8")]
pub type MapValueCompareString16VoidI32 =
    __map_value_compare<pair<i32, String16>, pair<pair<i32, String16>, i32>, LessVoid>;

pub type MapValueCompareIsizeIsize =
    __map_value_compare<pair<isize, isize>, pair<pair<isize, isize>, i32>, less<pair<isize, isize>>>;

pub type MapValueCompareIsizeVoid = __map_value_compare<pair<isize, isize>, pair<pair<isize, isize>, i32>, LessVoid>;

#[cfg(feature = "shell")]
pub type MapValueCompareModuleTypeStringModule =
    __map_value_compare<pair<string, ModuleType>, PairStringPairConstModule, less<pair<string, ModuleType>>>;

#[cfg(feature = "shell")]
pub type MapValueCompareModuleTypeVoidModule =
    __map_value_compare<pair<string, ModuleType>, PairStringPairConstModule, LessVoid>;

#[cfg(feature = "shell")]
pub type MapValueCompareModuleTypeStringObject =
    __map_value_compare<pair<string, ModuleType>, PairStringPairConstObject, less<pair<string, ModuleType>>>;

#[cfg(feature = "shell")]
pub type MapValueCompareModuleTypeVoidObject =
    __map_value_compare<pair<string, ModuleType>, PairStringPairConstObject, LessVoid>;

#[cfg(feature = "shell")]
pub type MapValueCompareScriptTypeString =
    __map_value_compare<pair<string, ScriptType>, PairStringPairConstCachedData, less<pair<string, ScriptType>>>;

#[cfg(feature = "shell")]
pub type MapValueCompareScriptTypeVoid =
    __map_value_compare<pair<string, ScriptType>, PairStringPairConstCachedData, LessVoid>;

pub type MapValueCompareUsizeUsizePairBool =
    __map_value_compare<pair<usize, usize>, pair<pair<usize, usize>, bool>, less<pair<usize, usize>>>;

pub type MapValueCompareUsizeVoidUsizePair =
    __map_value_compare<pair<usize, usize>, pair<pair<usize, usize>, bool>, LessVoid>;

pub type MapValueCompareUsizeUsizePairU32 =
    __map_value_compare<pair<usize, usize>, pair<pair<usize, usize>, u32>, less<pair<usize, usize>>>;

pub type MapValueCompareUsizeVoidUsizePair_2 =
    __map_value_compare<pair<usize, usize>, pair<pair<usize, usize>, u32>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareUsizeUsizePairLabel =
    __map_value_compare<pair<usize, usize>, pair<pair<usize, usize>, Label>, less<pair<usize, usize>>>;

#[cfg(feature = "v8")]
pub type MapValueCompareUsizeVoidUsizePair_3 =
    __map_value_compare<pair<usize, usize>, pair<pair<usize, usize>, Label>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareUsizeNodeBranchCondition = __map_value_compare<
    pair<Ptr<Node>, usize>,
    pair<pair<Ptr<Node>, usize>, BranchCondition>,
    less<pair<Ptr<Node>, usize>>,
>;

#[cfg(feature = "v8")]
pub type MapValueCompareUsizeVoidNode =
    __map_value_compare<pair<Ptr<Node>, usize>, pair<pair<Ptr<Node>, usize>, BranchCondition>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareUsizeNodeNodeWithType = __map_value_compare<
    pair<Ptr<Node>, usize>,
    pair<pair<Ptr<Node>, usize>, NodeWithType>,
    less<pair<Ptr<Node>, usize>>,
>;

#[cfg(feature = "v8")]
pub type MapValueCompareUsizeVoidNode_2 =
    __map_value_compare<pair<Ptr<Node>, usize>, pair<pair<Ptr<Node>, usize>, NodeWithType>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareInstructionOperand = __map_value_compare<
    pair<Ptr<ParallelMove>, InstructionOperand>,
    pair<pair<Ptr<ParallelMove>, InstructionOperand>, InstructionOperand>,
    DelayedInsertionMapCompare,
>;

#[cfg(feature = "shell")]
pub type MapValueCompareWorker = __map_value_compare<shared_ptr<Worker>, PairWorkerConst, less<shared_ptr<Worker>>>;

#[cfg(feature = "cctest")]
pub type MapValueCompareI8CharTraitsCcTestString = __map_value_compare<string, pair<string, Ptr<CcTest>>, less<string>>;

#[cfg(feature = "cctest")]
pub type MapValueCompareI8CharTraitsCcTestVoid = __map_value_compare<string, pair<string, Ptr<CcTest>>, LessVoid>;

#[cfg(feature = "benchmarks")]
pub type MapValueCompareI8CharTraitsCounterStatString =
    __map_value_compare<string, pair<string, CounterStat>, less<string>>;

#[cfg(feature = "benchmarks")]
pub type MapValueCompareI8CharTraitsCounterStatVoid = __map_value_compare<string, pair<string, CounterStat>, LessVoid>;

#[cfg(feature = "unittests")]
pub type MapValueCompareI8CharTraitsValueString = __map_value_compare<string, pair<string, Value>, less<string>>;

#[cfg(feature = "unittests")]
pub type MapValueCompareI8CharTraitsValueVoid = __map_value_compare<string, pair<string, Value>, LessVoid>;

#[cfg(feature = "benchmarks")]
pub type MapValueCompareI8CharTraitsCounterString = __map_value_compare<string, pair<string, Counter>, less<string>>;

#[cfg(feature = "benchmarks")]
pub type MapValueCompareI8CharTraitsCounterVoid = __map_value_compare<string, pair<string, Counter>, LessVoid>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareI8CharTraitsJsonObjectString =
    __map_value_compare<string, pair<string, Ptr<JsonObject>>, less<string>>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareI8CharTraitsJsonObjectVoid =
    __map_value_compare<string, pair<string, Ptr<JsonObject>>, LessVoid>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareI8CharTraitsAggregateTypeString =
    __map_value_compare<string, pair<string, Ptr<AggregateType>>, less<string>>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareI8CharTraitsAggregateTypeVoid =
    __map_value_compare<string, pair<string, Ptr<AggregateType>>, LessVoid>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareI8CharTraitsClassTypeString =
    __map_value_compare<string, pair<string, Ptr<ClassType>>, less<string>>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareI8CharTraitsClassTypeVoid = __map_value_compare<string, pair<string, Ptr<ClassType>>, LessVoid>;

pub type MapValueCompareI8CharTraitsI32String = __map_value_compare<string, pair<string, i32>, less<string>>;

pub type MapValueCompareI8CharTraitsI32Void = __map_value_compare<string, pair<string, i32>, LessVoid>;

#[cfg(feature = "redline")]
pub type MapValueCompareI8CharTraitsSelectorRegistryEntryString =
    __map_value_compare<string, pair<string, SelectorRegistryEntry<Program>>, less<string>>;

#[cfg(feature = "redline")]
pub type MapValueCompareI8CharTraitsSelectorRegistryEntryVoid =
    __map_value_compare<string, pair<string, SelectorRegistryEntry<Program>>, LessVoid>;

#[cfg(feature = "redline")]
pub type MapValueCompareI8CharTraitsSelectorRegistryEntryString_2 =
    __map_value_compare<string, pair<string, SelectorRegistryEntry<Generator>>, less<string>>;

#[cfg(feature = "redline")]
pub type MapValueCompareI8CharTraitsSelectorRegistryEntryVoid_2 =
    __map_value_compare<string, pair<string, SelectorRegistryEntry<Generator>>, LessVoid>;

#[cfg(feature = "redline")]
pub type MapValueCompareI8CharTraitsSelectorRegistryEntryString_3 =
    __map_value_compare<string, pair<string, SelectorRegistryEntry<Mutator>>, less<string>>;

#[cfg(feature = "redline")]
pub type MapValueCompareI8CharTraitsSelectorRegistryEntryVoid_3 =
    __map_value_compare<string, pair<string, SelectorRegistryEntry<Mutator>>, LessVoid>;

pub type MapValueCompareI8CharTraitsStringMapI8 =
    __map_value_compare<string, pair<string, MapUsizeString>, less<string>>;

pub type MapValueCompareI8CharTraitsStringMapUsize =
    __map_value_compare<string, pair<string, MapUsizeString>, LessVoid>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareI8CharTraitsStringMapI8_2 =
    __map_value_compare<string, pair<string, MapSourcePosition>, less<string>>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareI8CharTraitsStringMapSourcePosition =
    __map_value_compare<string, pair<string, MapSourcePosition>, LessVoid>;

pub type MapValueCompareI8CharTraitsUsizePairString =
    __map_value_compare<string, pair<string, pair<usize, usize>>, less<string>>;

pub type MapValueCompareI8CharTraitsUsizePairVoid =
    __map_value_compare<string, pair<string, pair<usize, usize>>, LessVoid>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareI8CharTraitsAnnotationParameterString =
    __map_value_compare<string, pair<string, pair<AnnotationParameter, SourcePosition>>, less<string>>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareI8CharTraitsAnnotationParameterVoid =
    __map_value_compare<string, pair<string, pair<AnnotationParameter, SourcePosition>>, LessVoid>;

pub type MapValueCompareI8CharTraitsStringBasicString = __map_value_compare<string, pair<string, string>, less<string>>;

pub type MapValueCompareI8CharTraitsI32VectorString =
    __map_value_compare<string, pair<string, UniquePtrI32VectorDefaultDelete>, less<string>>;

pub type MapValueCompareI8CharTraitsI32VectorVoid =
    __map_value_compare<string, pair<string, UniquePtrI32VectorDefaultDelete>, LessVoid>;

#[cfg(feature = "testing")]
pub type MapValueCompareI8CharTraitsTypeParameterizedTestSuiteInfoString =
    __map_value_compare<string, pair<string, TypeParameterizedTestSuiteInfo>, less<string>>;

#[cfg(feature = "testing")]
pub type MapValueCompareI8CharTraitsTypeParameterizedTestSuiteInfoVoid =
    __map_value_compare<string, pair<string, TypeParameterizedTestSuiteInfo>, LessVoid>;

pub type MapValueCompareI8CharTraitsUsizeString = __map_value_compare<string, pair<string, usize>, less<string>>;

pub type MapValueCompareI8CharTraitsUsizeVoid = __map_value_compare<string, pair<string, usize>, LessVoid>;

#[cfg(feature = "unittests")]
pub type MapValueCompareI8CharTraitsExportSnapshotString =
    __map_value_compare<string, pair<string, ExportSnapshot>, less<string>>;

#[cfg(feature = "unittests")]
pub type MapValueCompareI8CharTraitsExportSnapshotVoid =
    __map_value_compare<string, pair<string, ExportSnapshot>, LessVoid>;

#[cfg(feature = "unittests")]
pub type MapValueCompareI8CharTraitsModuleString =
    __map_value_compare<string, pair<string, Global<Module>>, less<string>>;

#[cfg(feature = "unittests")]
pub type MapValueCompareI8CharTraitsModuleVoid = __map_value_compare<string, pair<string, Global<Module>>, LessVoid>;

pub type MapValueCompareI8CharTraitsTimeTicksString =
    __map_value_compare<string, pair<string, TimeTicks>, less<string>>;

pub type MapValueCompareI8CharTraitsTimeTicksVoid = __map_value_compare<string, pair<string, TimeTicks>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareI8CharTraitsOrderedStatsString =
    __map_value_compare<string, pair<string, OrderedStats>, less<string>>;

#[cfg(feature = "v8")]
pub type MapValueCompareI8CharTraitsOrderedStatsVoid =
    __map_value_compare<string, pair<string, OrderedStats>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareI8CharTraitsPhaseStatsString =
    __map_value_compare<string, pair<string, PhaseStats>, less<string>>;

#[cfg(feature = "v8")]
pub type MapValueCompareI8CharTraitsPhaseStatsVoid = __map_value_compare<string, pair<string, PhaseStats>, LessVoid>;

#[cfg(feature = "cctest")]
pub type MapValueCompareI8CharTraitsSymbolInfoString =
    __map_value_compare<string, pair<string, SymbolInfo>, less<string>>;

#[cfg(feature = "cctest")]
pub type MapValueCompareI8CharTraitsSymbolInfoVoid = __map_value_compare<string, pair<string, SymbolInfo>, LessVoid>;

#[cfg(feature = "unittests")]
pub type MapValueCompareI8CharTraitsCapturedOperationString =
    __map_value_compare<string, pair<string, CapturedOperation>, less<string>>;

#[cfg(feature = "unittests")]
pub type MapValueCompareI8CharTraitsCapturedOperationVoid =
    __map_value_compare<string, pair<string, CapturedOperation>, LessVoid>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareI8CharTraitsBitFieldStructDeclarationString =
    __map_value_compare<string, pair<string, Ptr<BitFieldStructDeclaration>>, less<string>>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareI8CharTraitsBitFieldStructDeclarationVoid =
    __map_value_compare<string, pair<string, Ptr<BitFieldStructDeclaration>>, LessVoid>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareI8CharTraitsLocalValueString =
    __map_value_compare<string, pair<string, LocalValue>, less<string>>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareI8CharTraitsLocalValueVoid = __map_value_compare<string, pair<string, LocalValue>, LessVoid>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareI8CharTraitsSourceIdString = __map_value_compare<string, pair<string, SourceId>, less<string>>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareI8CharTraitsSourceIdVoid = __map_value_compare<string, pair<string, SourceId>, LessVoid>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareI8CharTraitsSourcePositionString =
    __map_value_compare<string, pair<string, SourcePosition>, less<string>>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareI8CharTraitsSourcePositionVoid =
    __map_value_compare<string, pair<string, SourcePosition>, LessVoid>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareI8CharTraitsSymbolString = __map_value_compare<string, pair<string, Symbol>, less<string>>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareI8CharTraitsSymbolVoid = __map_value_compare<string, pair<string, Symbol>, LessVoid>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareI8CharTraitsVisitResultString =
    __map_value_compare<string, pair<string, VisitResult>, less<string>>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareI8CharTraitsVisitResultVoid = __map_value_compare<string, pair<string, VisitResult>, LessVoid>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareI8CharTraitsJsonValueString =
    __map_value_compare<string, pair<string, JsonValue>, less<string>>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareI8CharTraitsJsonValueVoid = __map_value_compare<string, pair<string, JsonValue>, LessVoid>;

#[cfg(feature = "unittests")]
pub type MapValueCompareI8CharTraitsCanonicalTypeIndexString =
    __map_value_compare<string, pair<string, CanonicalTypeIndex>, less<string>>;

#[cfg(feature = "unittests")]
pub type MapValueCompareI8CharTraitsCanonicalTypeIndexVoid =
    __map_value_compare<string, pair<string, CanonicalTypeIndex>, LessVoid>;

pub type MapValueCompareI8CharTraitsStringView =
    __map_value_compare<string_view, pair<string_view, i32>, less<string_view>>;

pub type MapValueCompareI8CharTraitsVoid = __map_value_compare<string_view, pair<string_view, i32>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareI32SlotKind = __map_value_compare<
    tuple<SlotKind, i32, Ptr<rt::c_void>>,
    PairSlotKindConst,
    less<tuple<SlotKind, i32, Ptr<rt::c_void>>>,
>;

#[cfg(feature = "v8")]
pub type MapValueCompareI32VoidSlotKind =
    __map_value_compare<tuple<SlotKind, i32, Ptr<rt::c_void>>, PairSlotKindConst, LessVoid>;

#[cfg(feature = "testing")]
pub type MapValueCompareU16U16 =
    __map_value_compare<vector<u16, allocator<u16>>, PairU16Const, less<vector<u16, allocator<u16>>>>;

#[cfg(feature = "testing")]
pub type MapValueCompareU16Void = __map_value_compare<vector<u16, allocator<u16>>, PairU16Const, LessVoid>;

pub type MapValueCompareU8U8 = __map_value_compare<u8, pair<u8, u8>, less<u8>>;

pub type MapValueCompareU8Void = __map_value_compare<u8, pair<u8, u8>, LessVoid>;

pub type MapValueCompareBoolU32 = __map_value_compare<u32, pair<u32, bool>, less<u32>>;

pub type MapValueCompareBoolVoidU32 = __map_value_compare<u32, pair<u32, bool>, LessVoid>;

pub type MapValueCompareI32U32 = __map_value_compare<u32, pair<u32, i32>, less<u32>>;

pub type MapValueCompareI32VoidU32 = __map_value_compare<u32, pair<u32, i32>, LessVoid>;

pub type MapValueCompareStringU32 = __map_value_compare<u32, pair<u32, string>, less<u32>>;

pub type MapValueCompareStringVoidU32 = __map_value_compare<u32, pair<u32, string>, LessVoid>;

pub type MapValueCompareU32PairU32U8 = __map_value_compare<u32, pair<u32, VectorU32PairU8>, less<u32>>;

pub type MapValueCompareU32PairVoidU8 = __map_value_compare<u32, pair<u32, VectorU32PairU8>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareU32PairU32CallTargetVector =
    __map_value_compare<u32, pair<u32, VectorU32PairCallTargetVector>, less<u32>>;

#[cfg(feature = "v8")]
pub type MapValueCompareU32PairVoidCallTargetVector =
    __map_value_compare<u32, pair<u32, VectorU32PairCallTargetVector>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareI8UniqueArrayU32 = __map_value_compare<u32, pair<u32, VectorI8UniqueArray>, less<u32>>;

#[cfg(feature = "v8")]
pub type MapValueCompareI8UniqueArrayVoid = __map_value_compare<u32, pair<u32, VectorI8UniqueArray>, LessVoid>;

pub type MapValueCompareU32U32 = __map_value_compare<u32, pair<u32, u32>, less<u32>>;

pub type MapValueCompareU32VoidU32 = __map_value_compare<u32, pair<u32, u32>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareInliningTreeU32 = __map_value_compare<u32, pair<u32, Vector<Ptr<InliningTree>>>, less<u32>>;

#[cfg(feature = "v8")]
pub type MapValueCompareInliningTreeVoid = __map_value_compare<u32, pair<u32, Vector<Ptr<InliningTree>>>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareNodeObservationU32 = __map_value_compare<u32, pair<u32, Ptr<NodeObservation>>, less<u32>>;

#[cfg(feature = "v8")]
pub type MapValueCompareNodeObservationVoid = __map_value_compare<u32, pair<u32, Ptr<NodeObservation>>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareNodePersistentMapU32 =
    __map_value_compare<u32, pair<u32, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>, less<u32>>;

#[cfg(feature = "v8")]
pub type MapValueCompareNodePersistentMapVoidU32 =
    __map_value_compare<u32, pair<u32, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareUint32ConstantU32 = __map_value_compare<u32, pair<u32, Ptr<Uint32Constant>>, less<u32>>;

#[cfg(feature = "v8")]
pub type MapValueCompareUint32ConstantVoid = __map_value_compare<u32, pair<u32, Ptr<Uint32Constant>>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareMovableLabelU32 = __map_value_compare<u32, pair<u32, MovableLabel>, less<u32>>;

#[cfg(feature = "v8")]
pub type MapValueCompareMovableLabelVoid = __map_value_compare<u32, pair<u32, MovableLabel>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareNameMapU32 = __map_value_compare<u32, pair<u32, NameMap>, less<u32>>;

#[cfg(feature = "v8")]
pub type MapValueCompareNameMapVoid = __map_value_compare<u32, pair<u32, NameMap>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareCompilationPriorityU32 = __map_value_compare<u32, pair<u32, CompilationPriority>, less<u32>>;

#[cfg(feature = "v8")]
pub type MapValueCompareCompilationPriorityVoid = __map_value_compare<u32, pair<u32, CompilationPriority>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareWireBytesRefU32 = __map_value_compare<u32, pair<u32, WireBytesRef>, less<u32>>;

#[cfg(feature = "v8")]
pub type MapValueCompareWireBytesRefVoid = __map_value_compare<u32, pair<u32, WireBytesRef>, LessVoid>;

pub type MapValueCompareBoolUsize = __map_value_compare<usize, pair<usize, bool>, less<usize>>;

pub type MapValueCompareBoolVoidUsize = __map_value_compare<usize, pair<usize, bool>, LessVoid>;

pub type MapValueCompareI32Usize = __map_value_compare<usize, pair<usize, i32>, less<usize>>;

pub type MapValueCompareI32VoidUsize = __map_value_compare<usize, pair<usize, i32>, LessVoid>;

#[cfg(feature = "redline")]
pub type MapValueCompareSignatureInfoUsize = __map_value_compare<usize, pair<usize, SignatureInfo>, less<usize>>;

#[cfg(feature = "redline")]
pub type MapValueCompareSignatureInfoVoid = __map_value_compare<usize, pair<usize, SignatureInfo>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareUsizePairUsize =
    __map_value_compare<usize, pair<usize, pair<usize, Ptr<NativeModule>>>, less<usize>>;

#[cfg(feature = "v8")]
pub type MapValueCompareUsizePairVoid =
    __map_value_compare<usize, pair<usize, pair<usize, Ptr<NativeModule>>>, LessVoid>;

pub type MapValueCompareU32Usize = __map_value_compare<usize, pair<usize, u32>, less<usize>>;

pub type MapValueCompareU32VoidUsize = __map_value_compare<usize, pair<usize, u32>, LessVoid>;

pub type MapValueCompareUsizeUsizeLess = __map_value_compare<usize, pair<usize, usize>, less<usize>>;

pub type MapValueCompareUsizeVoidUsize = __map_value_compare<usize, pair<usize, usize>, LessVoid>;

#[cfg(feature = "unittests")]
pub type MapValueCompareUsizeMoveOnlyTypeUsize =
    __map_value_compare<usize, pair<usize, MoveOnlyType<usize>>, less<usize>>;

#[cfg(feature = "unittests")]
pub type MapValueCompareUsizeMoveOnlyTypeVoid = __map_value_compare<usize, pair<usize, MoveOnlyType<usize>>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareRangeStackUsize = __map_value_compare<usize, pair<usize, RangeStack>, less<usize>>;

#[cfg(feature = "v8")]
pub type MapValueCompareRangeStackVoid = __map_value_compare<usize, pair<usize, RangeStack>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareCodeEntryMapInfo = __map_value_compare<usize, pair<usize, CodeEntryMapInfo>, less<usize>>;

#[cfg(feature = "v8")]
pub type MapValueCompareJitAllocationUsize = __map_value_compare<usize, pair<usize, JitAllocation>, less<usize>>;

#[cfg(feature = "v8")]
pub type MapValueCompareJitAllocationVoid = __map_value_compare<usize, pair<usize, JitAllocation>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareJitPageUsize = __map_value_compare<usize, pair<usize, Ptr<JitPage>>, less<usize>>;

#[cfg(feature = "v8")]
pub type MapValueCompareJitPageVoid = __map_value_compare<usize, pair<usize, Ptr<JitPage>>, LessVoid>;

pub type MapValueCompareWasmCodePointerUsize = __map_value_compare<usize, pair<usize, WasmCodePointer>, less<usize>>;

pub type MapValueCompareWasmCodePointerVoid = __map_value_compare<usize, pair<usize, WasmCodePointer>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareFloat64ConstantUsize =
    __map_value_compare<usize, pair<usize, Ptr<Float64Constant>>, less<usize>>;

#[cfg(feature = "v8")]
pub type MapValueCompareFloat64ConstantVoid = __map_value_compare<usize, pair<usize, Ptr<Float64Constant>>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareHeapConstantUsize = __map_value_compare<usize, pair<usize, Ptr<HeapConstant>>, less<usize>>;

#[cfg(feature = "v8")]
pub type MapValueCompareHeapConstantVoidUsize = __map_value_compare<usize, pair<usize, Ptr<HeapConstant>>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareHoleyFloat64ConstantUsize =
    __map_value_compare<usize, pair<usize, Ptr<HoleyFloat64Constant>>, less<usize>>;

#[cfg(feature = "v8")]
pub type MapValueCompareHoleyFloat64ConstantVoid =
    __map_value_compare<usize, pair<usize, Ptr<HoleyFloat64Constant>>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareWasmCodeUsize = __map_value_compare<usize, pair<usize, Ptr<WasmCode>>, less<usize>>;

#[cfg(feature = "v8")]
pub type MapValueCompareWasmCodeVoid = __map_value_compare<usize, pair<usize, Ptr<WasmCode>>, LessVoid>;

#[cfg(feature = "unittests")]
pub type MapValueCompareStringCrashKeyId = __map_value_compare<CrashKeyId, pair<CrashKeyId, string>, less<CrashKeyId>>;

#[cfg(feature = "v8")]
pub type MapValueCompareDefaultForegroundTaskRunnerIsolate =
    __map_value_compare<Ptr<Isolate>, pair<Ptr<Isolate>, shared_ptr<DefaultForegroundTaskRunner>>, less<Ptr<Isolate>>>;

#[cfg(feature = "v8")]
pub type MapValueCompareDefaultForegroundTaskRunnerVoid =
    __map_value_compare<Ptr<Isolate>, pair<Ptr<Isolate>, shared_ptr<DefaultForegroundTaskRunner>>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareWasmCompileControlsIsolate =
    __map_value_compare<Ptr<Isolate>, pair<Ptr<Isolate>, WasmCompileControls>, less<Ptr<Isolate>>>;

#[cfg(feature = "v8")]
pub type MapValueCompareWasmCompileControlsVoid =
    __map_value_compare<Ptr<Isolate>, pair<Ptr<Isolate>, WasmCompileControls>, LessVoid>;

#[cfg(feature = "unittests")]
pub type MapValueCompareI32UseCounterFeature =
    __map_value_compare<UseCounterFeature, pair<UseCounterFeature, i32>, less<UseCounterFeature>>;

#[cfg(feature = "unittests")]
pub type MapValueCompareI32VoidUseCounterFeature =
    __map_value_compare<UseCounterFeature, pair<UseCounterFeature, i32>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareU32Vector =
    __map_value_compare<Vector<u32>, pair<Vector<u32>, Ptr<Tree>>, CharacterClassStringLess>;

#[cfg(feature = "v8")]
pub type MapValueCompareHeadAndTailIsolate =
    __map_value_compare<Ptr<isolate::Isolate>, pair<Ptr<isolate::Isolate>, HeadAndTail>, less<Ptr<isolate::Isolate>>>;

#[cfg(feature = "v8")]
pub type MapValueCompareHeadAndTailVoidLessIsolate =
    __map_value_compare<Ptr<isolate::Isolate>, pair<Ptr<isolate::Isolate>, HeadAndTail>, LessVoid>;

#[cfg(feature = "unittests")]
pub type MapValueCompareI32MachineRepresentation =
    __map_value_compare<MachineRepresentation, pair<MachineRepresentation, i32>, less<MachineRepresentation>>;

#[cfg(feature = "unittests")]
pub type MapValueCompareI32VoidMachineRepresentation =
    __map_value_compare<MachineRepresentation, pair<MachineRepresentation, i32>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareRootConstantRootIndex =
    __map_value_compare<RootIndex, pair<RootIndex, Ptr<RootConstant>>, less<RootIndex>>;

#[cfg(feature = "v8")]
pub type MapValueCompareRootConstantVoid = __map_value_compare<RootIndex, pair<RootIndex, Ptr<RootConstant>>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareSmiSmi = __map_value_compare<TaggedSmi, pair<TaggedSmi, u32>, less<TaggedSmi>>;

#[cfg(feature = "v8")]
pub type MapValueCompareSmiVoid = __map_value_compare<TaggedSmi, pair<TaggedSmi, u32>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareUsizeZone = __map_value_compare<Ptr<Zone>, pair<Ptr<Zone>, usize>, less<Ptr<Zone>>>;

#[cfg(feature = "v8")]
pub type MapValueCompareUsizeVoidZone = __map_value_compare<Ptr<Zone>, pair<Ptr<Zone>, usize>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareAstNodeSourceRangesZoneObject =
    __map_value_compare<Ptr<ZoneObject>, pair<Ptr<ZoneObject>, Ptr<AstNodeSourceRanges>>, less<Ptr<ZoneObject>>>;

#[cfg(feature = "v8")]
pub type MapValueCompareAstNodeSourceRangesVoid =
    __map_value_compare<Ptr<ZoneObject>, pair<Ptr<ZoneObject>, Ptr<AstNodeSourceRanges>>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareMigrateMovesDummyMoveKey =
    __map_value_compare<MoveKey, pair<MoveKey, MigrateMovesDummy>, less<MoveKey>>;

#[cfg(feature = "v8")]
pub type MapValueCompareMigrateMovesDummyVoid =
    __map_value_compare<MoveKey, pair<MoveKey, MigrateMovesDummy>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareUsizeMoveKey = __map_value_compare<MoveKey, pair<MoveKey, usize>, less<MoveKey>>;

#[cfg(feature = "v8")]
pub type MapValueCompareUsizeVoidMoveKey = __map_value_compare<MoveKey, pair<MoveKey, usize>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareNodeBasicBlock =
    __map_value_compare<Ptr<BasicBlock>, pair<Ptr<BasicBlock>, Ptr<Node>>, less<Ptr<BasicBlock>>>;

#[cfg(feature = "v8")]
pub type MapValueCompareNodeVoidBasicBlock =
    __map_value_compare<Ptr<BasicBlock>, pair<Ptr<BasicBlock>, Ptr<Node>>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareNodeImplComparator = __map_value_compare<
    Ptr<CodeAssemblerVariableImpl>,
    pair<Ptr<CodeAssemblerVariableImpl>, Ptr<Node>>,
    ImplComparator,
>;

#[cfg(feature = "v8")]
pub type MapValueCompareHeapConstantHeapObjectRef =
    __map_value_compare<HeapObjectRef, pair<HeapObjectRef, Ptr<HeapConstant>>, less<HeapObjectRef>>;

#[cfg(feature = "v8")]
pub type MapValueCompareHeapConstantVoidHeapObjectRef =
    __map_value_compare<HeapObjectRef, pair<HeapObjectRef, Ptr<HeapConstant>>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareTrustedConstantHeapObjectRef =
    __map_value_compare<HeapObjectRef, pair<HeapObjectRef, Ptr<TrustedConstant>>, less<HeapObjectRef>>;

#[cfg(feature = "v8")]
pub type MapValueCompareTrustedConstantVoid =
    __map_value_compare<HeapObjectRef, pair<HeapObjectRef, Ptr<TrustedConstant>>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareUsePositionInstructionOperand = __map_value_compare<
    Ptr<InstructionOperand>,
    pair<Ptr<InstructionOperand>, Ptr<UsePosition>>,
    less<Ptr<InstructionOperand>>,
>;

#[cfg(feature = "v8")]
pub type MapValueCompareUsePositionVoid =
    __map_value_compare<Ptr<InstructionOperand>, pair<Ptr<InstructionOperand>, Ptr<UsePosition>>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareI32OperandAsKeyLess =
    __map_value_compare<InstructionOperand, pair<InstructionOperand, i32>, OperandAsKeyLess>;

#[cfg(feature = "unittests")]
pub type MapValueCompareMachineRepresentation =
    __map_value_compare<InstructionOperand, pair<InstructionOperand, MachineRepresentation>, CompareOperandModuloType>;

#[cfg(feature = "v8")]
pub type MapValueCompareAssessment =
    __map_value_compare<InstructionOperand, pair<InstructionOperand, Ptr<Assessment>>, OperandAsKeyLess>;

#[cfg(feature = "v8")]
pub type MapValueCompareMapRefZoneVectorMapRef =
    __map_value_compare<MapRef, pair<MapRef, ZoneVector<MapRef>>, less<MapRef>>;

#[cfg(feature = "v8")]
pub type MapValueCompareMapRefZoneVectorVoid = __map_value_compare<MapRef, pair<MapRef, ZoneVector<MapRef>>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareMapRefZoneCompactSetNode =
    __map_value_compare<Ptr<Node>, pair<Ptr<Node>, ZoneCompactSet<MapRef>>, less<Ptr<Node>>>;

#[cfg(feature = "v8")]
pub type MapValueCompareMapRefZoneCompactSetVoid =
    __map_value_compare<Ptr<Node>, pair<Ptr<Node>, ZoneCompactSet<MapRef>>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareNodeVectorNode = __map_value_compare<Ptr<Node>, pair<Ptr<Node>, NodeVector>, less<Ptr<Node>>>;

#[cfg(feature = "v8")]
pub type MapValueCompareNodeVectorVoid = __map_value_compare<Ptr<Node>, pair<Ptr<Node>, NodeVector>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareFieldInfoNode =
    __map_value_compare<Ptr<Node>, pair<Ptr<Node>, CsaLoadEliminationFieldInfo>, less<Ptr<Node>>>;

#[cfg(feature = "v8")]
pub type MapValueCompareFieldInfoVoid =
    __map_value_compare<Ptr<Node>, pair<Ptr<Node>, CsaLoadEliminationFieldInfo>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareFieldInfoNode_2 =
    __map_value_compare<Ptr<Node>, pair<Ptr<Node>, LoadEliminationFieldInfo>, less<Ptr<Node>>>;

#[cfg(feature = "v8")]
pub type MapValueCompareFieldInfoVoid_2 =
    __map_value_compare<Ptr<Node>, pair<Ptr<Node>, LoadEliminationFieldInfo>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareNodePersistentMapNodeFieldInfo = __map_value_compare<
    Ptr<Node>,
    pair<Ptr<Node>, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>,
    less<Ptr<Node>>,
>;

#[cfg(feature = "v8")]
pub type MapValueCompareNodePersistentMapVoidNode =
    __map_value_compare<Ptr<Node>, pair<Ptr<Node>, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareNodePersistentMapNodeFieldOrElementValue =
    __map_value_compare<Ptr<Node>, pair<Ptr<Node>, PersistentMap<Ptr<Node>, FieldOrElementValue>>, less<Ptr<Node>>>;

#[cfg(feature = "v8")]
pub type MapValueCompareNodePersistentMapVoidNode_2 =
    __map_value_compare<Ptr<Node>, pair<Ptr<Node>, PersistentMap<Ptr<Node>, FieldOrElementValue>>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareFieldOrElementValueNode =
    __map_value_compare<Ptr<Node>, pair<Ptr<Node>, FieldOrElementValue>, less<Ptr<Node>>>;

#[cfg(feature = "v8")]
pub type MapValueCompareFieldOrElementValueVoid =
    __map_value_compare<Ptr<Node>, pair<Ptr<Node>, FieldOrElementValue>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareBlockAssessmentsRpoNumber =
    __map_value_compare<RpoNumber, pair<RpoNumber, Ptr<BlockAssessments>>, less<RpoNumber>>;

#[cfg(feature = "v8")]
pub type MapValueCompareBlockAssessmentsVoid =
    __map_value_compare<RpoNumber, pair<RpoNumber, Ptr<BlockAssessments>>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareDelayedAssessmentsRpoNumber =
    __map_value_compare<RpoNumber, pair<RpoNumber, Ptr<DelayedAssessments>>, less<RpoNumber>>;

#[cfg(feature = "v8")]
pub type MapValueCompareDelayedAssessmentsVoid =
    __map_value_compare<RpoNumber, pair<RpoNumber, Ptr<DelayedAssessments>>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareChooseOneOfTwoPredecessorStatesDummyTopLevelLiveRange = __map_value_compare<
    Ptr<TopLevelLiveRange>,
    pair<Ptr<TopLevelLiveRange>, ChooseOneOfTwoPredecessorStatesDummy>,
    less<Ptr<TopLevelLiveRange>>,
>;

#[cfg(feature = "v8")]
pub type MapValueCompareChooseOneOfTwoPredecessorStatesDummyVoid = __map_value_compare<
    Ptr<TopLevelLiveRange>,
    pair<Ptr<TopLevelLiveRange>, ChooseOneOfTwoPredecessorStatesDummy>,
    LessVoid,
>;

#[cfg(feature = "v8")]
pub type MapValueCompareComputeStateFromManyPredecessorsVote = __map_value_compare<
    Ptr<TopLevelLiveRange>,
    pair<Ptr<TopLevelLiveRange>, ComputeStateFromManyPredecessorsVote>,
    TopLevelLiveRangeComparator,
>;

#[cfg(feature = "v8")]
pub type MapValueCompareI32TopLevelLiveRange =
    __map_value_compare<Ptr<TopLevelLiveRange>, pair<Ptr<TopLevelLiveRange>, i32>, less<Ptr<TopLevelLiveRange>>>;

#[cfg(feature = "v8")]
pub type MapValueCompareI32VoidTopLevelLiveRange =
    __map_value_compare<Ptr<TopLevelLiveRange>, pair<Ptr<TopLevelLiveRange>, i32>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareAllocatedOperandTopLevelLiveRange = __map_value_compare<
    Ptr<TopLevelLiveRange>,
    pair<Ptr<TopLevelLiveRange>, Ptr<AllocatedOperand>>,
    less<Ptr<TopLevelLiveRange>>,
>;

#[cfg(feature = "v8")]
pub type MapValueCompareAllocatedOperandVoid =
    __map_value_compare<Ptr<TopLevelLiveRange>, pair<Ptr<TopLevelLiveRange>, Ptr<AllocatedOperand>>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareNodeVariable = __map_value_compare<Variable, pair<Variable, Ptr<Node>>, less<Variable>>;

#[cfg(feature = "v8")]
pub type MapValueCompareNodeVoidVariable = __map_value_compare<Variable, pair<Variable, Ptr<Node>>, LessVoid>;

#[cfg(feature = "unittests")]
pub type MapValueCompareInterpreterStateKeyInterpreterStateKey =
    __map_value_compare<InterpreterStateKey, pair<InterpreterStateKey, InterpreterStateKey>, less<InterpreterStateKey>>;

#[cfg(feature = "unittests")]
pub type MapValueCompareInterpreterStateKeyVoid =
    __map_value_compare<InterpreterStateKey, pair<InterpreterStateKey, InterpreterStateKey>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareUsizeOpIndex = __map_value_compare<OpIndex, pair<OpIndex, usize>, less<OpIndex>>;

#[cfg(feature = "v8")]
pub type MapValueCompareUsizeVoidOpIndex = __map_value_compare<OpIndex, pair<OpIndex, usize>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareOpIndexOpIndex = __map_value_compare<OpIndex, pair<OpIndex, OpIndex>, less<OpIndex>>;

#[cfg(feature = "v8")]
pub type MapValueCompareOpIndexVoid = __map_value_compare<OpIndex, pair<OpIndex, OpIndex>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareInlinedAllocationInlinedAllocation = __map_value_compare<
    Ptr<InlinedAllocation>,
    pair<Ptr<InlinedAllocation>, SmallZoneVector<Ptr<InlinedAllocation>, 2>>,
    less<Ptr<InlinedAllocation>>,
>;

#[cfg(feature = "v8")]
pub type MapValueCompareInlinedAllocationVoid = __map_value_compare<
    Ptr<InlinedAllocation>,
    pair<Ptr<InlinedAllocation>, SmallZoneVector<Ptr<InlinedAllocation>, 2>>,
    LessVoid,
>;

#[cfg(feature = "v8")]
pub type MapValueCompareBoundsCheckInfoValueNode =
    __map_value_compare<Ptr<ValueNode>, pair<Ptr<ValueNode>, BoundsCheckInfo>, less<Ptr<ValueNode>>>;

#[cfg(feature = "v8")]
pub type MapValueCompareBoundsCheckInfoVoid =
    __map_value_compare<Ptr<ValueNode>, pair<Ptr<ValueNode>, BoundsCheckInfo>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareRangeValueNode =
    __map_value_compare<Ptr<ValueNode>, pair<Ptr<ValueNode>, Range>, less<Ptr<ValueNode>>>;

#[cfg(feature = "v8")]
pub type MapValueCompareRangeVoid = __map_value_compare<Ptr<ValueNode>, pair<Ptr<ValueNode>, Range>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareI32ZoneList = __map_value_compare<
    Ptr<Capture>,
    pair<Ptr<Capture>, Ptr<ZoneList<i32>>>,
    CaptureNameLess<u8, { ParseMode::BuildAST as i32 }>,
>;

#[cfg(feature = "v8")]
pub type MapValueCompareI32ZoneList_2 = __map_value_compare<
    Ptr<Capture>,
    pair<Ptr<Capture>, Ptr<ZoneList<i32>>>,
    CaptureNameLess<u8, { ParseMode::VerifySyntax as i32 }>,
>;

#[cfg(feature = "v8")]
pub type MapValueCompareI32ZoneList_3 = __map_value_compare<
    Ptr<Capture>,
    pair<Ptr<Capture>, Ptr<ZoneList<i32>>>,
    CaptureNameLess<u16, { ParseMode::BuildAST as i32 }>,
>;

#[cfg(feature = "v8")]
pub type MapValueCompareI32ZoneList_4 = __map_value_compare<
    Ptr<Capture>,
    pair<Ptr<Capture>, Ptr<ZoneList<i32>>>,
    CaptureNameLess<u16, { ParseMode::VerifySyntax as i32 }>,
>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareStringDefinitionLocation =
    __map_value_compare<DefinitionLocation, pair<DefinitionLocation, string>, less<DefinitionLocation>>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareStringVoidDefinitionLocation =
    __map_value_compare<DefinitionLocation, pair<DefinitionLocation, string>, LessVoid>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareSourceIdSourceId = __map_value_compare<SourceId, pair<SourceId, SetSourceId>, less<SourceId>>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareSourceIdVoid = __map_value_compare<SourceId, pair<SourceId, SetSourceId>, LessVoid>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareSourcePositionSourceId =
    __map_value_compare<SourceId, pair<SourceId, VectorSourcePosition>, less<SourceId>>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareSourcePositionVoid =
    __map_value_compare<SourceId, pair<SourceId, VectorSourcePosition>, LessVoid>;

#[cfg(feature = "torque_base")]
pub type MapValueComparePerFileStreamsSourceId =
    __map_value_compare<SourceId, pair<SourceId, PerFileStreams>, less<SourceId>>;

#[cfg(feature = "torque_base")]
pub type MapValueComparePerFileStreamsVoid = __map_value_compare<SourceId, pair<SourceId, PerFileStreams>, LessVoid>;

#[cfg(feature = "torque_base")]
pub type MapValueComparePublishDiagnosticsNotificationSourceId =
    __map_value_compare<SourceId, pair<SourceId, PublishDiagnosticsNotification>, less<SourceId>>;

#[cfg(feature = "torque_base")]
pub type MapValueComparePublishDiagnosticsNotificationVoid =
    __map_value_compare<SourceId, pair<SourceId, PublishDiagnosticsNotification>, LessVoid>;

#[cfg(feature = "testing")]
pub type MapValueCompareI32MapWasmOpcode =
    __map_value_compare<WasmOpcode, pair<WasmOpcode, MapU32I32Allocator>, less<u32>>;

#[cfg(feature = "testing")]
pub type MapValueCompareI32MapVoid = __map_value_compare<WasmOpcode, pair<WasmOpcode, MapU32I32Allocator>, LessVoid>;

#[cfg(feature = "unittests")]
pub type MapValueCompareI8ArrayShuffleKey =
    __map_value_compare<ShuffleKey, pair<ShuffleKey, array<i8, 16>>, less<ShuffleKey>>;

#[cfg(feature = "unittests")]
pub type MapValueCompareI8ArrayVoid = __map_value_compare<ShuffleKey, pair<ShuffleKey, array<i8, 16>>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareBreakpointInfoString16 =
    __map_value_compare<String16, pair<String16, BreakpointInfo>, less<String16>>;

#[cfg(feature = "v8")]
pub type MapValueCompareBreakpointInfoVoid = __map_value_compare<String16, pair<String16, BreakpointInfo>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareHeadAndTailVoidPtr =
    __map_value_compare<Ptr<rt::c_void>, pair<Ptr<rt::c_void>, HeadAndTail>, less<Ptr<rt::c_void>>>;

#[cfg(feature = "v8")]
pub type MapValueCompareHeadAndTailVoidLessVoid =
    __map_value_compare<Ptr<rt::c_void>, pair<Ptr<rt::c_void>, HeadAndTail>, LessVoid>;

impl<_Key: Copy, T: Copy> AssignMove for __map_value_compare<_Key, pair<_Key, T>, less<_Key>> {
    #[inline(always)]
    unsafe fn assign_move(
        &self,
        other: Ptr<__map_value_compare<_Key, pair<_Key, T>, less<_Key>>>,
    ) -> Ptr<__map_value_compare<_Key, pair<_Key, T>, less<_Key>>> {
        __map_value_compare::<_Key, pair<_Key, T>, less<_Key>>::assign_move(self, other)
    }
}

#[cfg(feature = "redline")]
rt::forward!(MapValueCompareI8CharTraitsStringConst as AssignMove: assign_move(&self, other: Ptr<MapValueCompareI8CharTraitsStringConst>) -> Ptr<MapValueCompareI8CharTraitsStringConst> = Self::assign_move);

impl<_Key: Copy, T: Copy> __map_value_compare<_Key, pair<_Key, T>, LessVoid> {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0, _of: PhantomData } }
}

impl<_Key: Copy, T: Copy, _Compare: Copy> __map_value_compare<_Key, pair<_Key, T>, _Compare> {
    #[inline]
    pub unsafe fn from_value(__c: _Compare) -> Self { Self { _empty: 0, _of: PhantomData } }

    #[inline]
    pub unsafe fn key_comp(&self) -> Ptr<_Compare> { self.p().cast() }
}

impl<T: Copy> __map_value_compare<usize, pair<usize, T>, less<usize>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_value_value_2(self, __x: usize, __y: pair<usize, T>) -> bool {
        less::<usize> { _empty: 0, _of: PhantomData }.call(__x, __y.first)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_value_value(self, __x: usize, __y: Ptr<pair<usize, T>>) -> bool {
        less::<usize> { _empty: 0, _of: PhantomData }.call(__x, __y.first)
    }
}

impl<_Key: Copy, T: Copy> CallWithValue<pair<_Key, T>, pair<_Key, T>>
    for __map_value_compare<_Key, pair<_Key, T>, less<_Key>>
where
    less<_Key>: Call<_Key>,
{
    #[inline(always)]
    unsafe fn call(&self, __x: pair<_Key, T>, __y: pair<_Key, T>) -> bool {
        __map_value_compare::<_Key, pair<_Key, T>, less<_Key>>::call_pair(*self, __x, __y)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MapValueCompareI8CharTraitsValueString as CallWithValueUsize<pair<string, Value>, pair<string, Value>>: call(self, __x: Ptr<pair<string, Value>>, __y: Ptr<pair<string, Value>>) -> bool = Self::call_string);

#[cfg(feature = "v8")]
impl<T: Copy> CallWithValueUsize<pair<usize, T>, pair<usize, T>>
    for __map_value_compare<usize, pair<usize, T>, less<usize>>
{
    #[inline(always)]
    unsafe fn call(&self, __x: Ptr<pair<usize, T>>, __y: Ptr<pair<usize, T>>) -> bool {
        __map_value_compare::<usize, pair<usize, T>, less<usize>>::call(*self, __x, __y)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MapValueCompareStringCrashKeyId as CallWithValueUsize<pair<CrashKeyId, string>, pair<CrashKeyId, string>>: call(self, __x: Ptr<pair<CrashKeyId, string>>, __y: Ptr<pair<CrashKeyId, string>>) -> bool = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(MapValueCompareI8ArrayShuffleKey as CallWithValueUsize<pair<ShuffleKey, array<i8, 16>>, pair<ShuffleKey, array<i8, 16>>>: call(self, __x: Ptr<pair<ShuffleKey, array<i8, 16>>>, __y: Ptr<pair<ShuffleKey, array<i8, 16>>>) -> bool = Self::call);
rt::forward!(MapValueCompareI32I32 as CallWithValue<pair<i32, i32>, i32>: call(self, __x: pair<i32, i32>, __y: i32) -> bool = Self::call_value_pair);

#[cfg(feature = "v8")]
impl<T: Copy> CallWithValue<pair<usize, T>, usize> for __map_value_compare<usize, pair<usize, T>, less<usize>> {
    #[inline(always)]
    unsafe fn call(&self, __x: pair<usize, T>, __y: usize) -> bool {
        __map_value_compare::<usize, pair<usize, T>, less<usize>>::call_value_pair(*self, __x, __y)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MapValueCompareI32MachineRepresentation as CallWithValue<pair<MachineRepresentation, i32>, MachineRepresentation>: call(self, __x: pair<MachineRepresentation, i32>, __y: MachineRepresentation) -> bool = Self::call_value_pair);
#[cfg(feature = "unittests")]
rt::forward!(MapValueCompareI8CharTraitsValueString as CallWithValueUsize<pair<string, Value>, string>: call(self, __x: Ptr<pair<string, Value>>, __y: Ptr<string>) -> bool = Self::call_value_string);
#[cfg(feature = "unittests")]
rt::forward!(MapValueCompareI8CharTraitsValueString as CallWithValueUsize<string, pair<string, Value>>: call(self, __x: Ptr<string>, __y: Ptr<pair<string, Value>>) -> bool = Self::call_value_value);

#[cfg(feature = "v8")]
impl<T: Copy> CallWithValue<usize, pair<usize, T>> for __map_value_compare<usize, pair<usize, T>, less<usize>> {
    #[inline(always)]
    unsafe fn call(&self, __x: usize, __y: pair<usize, T>) -> bool {
        __map_value_compare::<usize, pair<usize, T>, less<usize>>::call_value_value_2(*self, __x, __y)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazySynthThreeWayComparatorMapValueComparePair<_Comparator, _LHS, T> {
    pub __comp: T,
    pub _of: PhantomData<(_Comparator, _LHS)>,
}

#[cfg(feature = "benchmarks")]
pub type LazySynthThreeWayComparatorObjectTemplatePair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareObjectTemplateVoid,
    pair<Ptr<WrapperTypeInfo>, Global<ObjectTemplate>>,
    __lazy_synth_three_way_comparator_2<LessVoid, Ptr<WrapperTypeInfo>>,
>;

pub type LazySynthThreeWayComparatorStringConst = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareI8CharTraitsStringConst,
    pair<string, string>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorMeasureUnit = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareI8CharTraitsMeasureUnit,
    pair<string, MeasureUnit>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorPageMemoryRegionStrConst = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueComparePageMemoryRegionVoid,
    pair<Ptr<u8>, Ptr<PageMemoryRegion>>,
    __lazy_synth_three_way_comparator_2<LessVoid, Ptr<u8>>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorSourceTextModuleDescriptorEntryAstRawStringVoid =
    LazySynthThreeWayComparatorMapValueComparePair<
        MapValueCompareSourceTextModuleDescriptorEntryVoid,
        pair<Ptr<AstRawString>, Ptr<SourceTextModuleDescriptorEntry>>,
        __lazy_synth_three_way_comparator_2<LessVoid, Ptr<AstRawString>>,
    >;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorSourceTextModuleDescriptorEntryAstRawStringAstRawStringComparer =
    LazySynthThreeWayComparatorMapValueComparePair<
        MapValueCompareSourceTextModuleDescriptorEntryAstRawStringComparer,
        pair<Ptr<AstRawString>, Ptr<SourceTextModuleDescriptorEntry>>,
        __lazy_synth_three_way_comparator_2<AstRawStringComparer, Ptr<AstRawString>>,
    >;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorAstRawStringPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareAstRawString,
    pair<Ptr<AstRawString>, pair<Ptr<AstRawString>, ScannerLocation>>,
    __lazy_synth_three_way_comparator_2<ImportAttributesKeyComparer, Ptr<AstRawString>>,
>;

pub type ConstLazySynthThreeWayComparatorU8Ptr = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareU8PtrLess,
    pair<Ptr<Ptr<rt::c_void>>, Ptr<u8>>,
    __lazy_synth_three_way_comparator_2<LessVoid, Ptr<Ptr<rt::c_void>>>,
>;

#[cfg(feature = "cctest")]
pub type ConstLazySynthThreeWayComparatorCodeEventEntry = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareCodeEventEntryLess,
    pair<Ptr<rt::c_void>, CodeEventEntry>,
    __lazy_synth_three_way_comparator_2<LessVoid, Ptr<rt::c_void>>,
>;

#[cfg(feature = "testing")]
pub type ConstLazySynthThreeWayComparatorMockObjectState = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareMockObjectStateLess,
    pair<Ptr<rt::c_void>, MockObjectState>,
    __lazy_synth_three_way_comparator_2<LessVoid, Ptr<rt::c_void>>,
>;

pub type LazySynthThreeWayComparatorU32F64Pair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareU32VoidF64,
    pair<f64, u32>,
    __lazy_synth_three_way_comparator<LessVoid, f64, f64>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorOsrScopeStatePair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareOsrScopeStateVoid,
    pair<i32, OsrScopeState>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "benchmarks")]
pub type LazySynthThreeWayComparatorPerFamilyRunReportsPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueComparePerFamilyRunReportsVoid,
    pair<i32, PerFamilyRunReports>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "testing")]
pub type LazySynthThreeWayComparatorDevToolsSessionPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareDevToolsSessionVoid,
    pair<i32, BasicPersistent<DevToolsSession, StrongPersistentPolicy>>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorStackSegmentPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareStackSegmentVoid,
    pair<i32, StackSegment>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

pub type LazySynthThreeWayComparatorI32I32Pair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareI32VoidI32,
    pair<i32, i32>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

pub type LazySynthThreeWayComparatorI32PairPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareI32PairVoid,
    pair<i32, pair<i32, i32>>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

pub type LazySynthThreeWayComparatorStringBasicStringI32Pair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareStringVoidI32,
    pair<i32, string>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

pub type LazySynthThreeWayComparatorI32UnorderedSetPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareI32UnorderedSetVoid,
    pair<i32, UnorderedSetI32EqualTo>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "testing")]
pub type LazySynthThreeWayComparatorContextVectorPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareContextVoid,
    pair<i32, VectorContextGlobal>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

pub type LazySynthThreeWayComparatorU32I32Pair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareU32VoidI32,
    pair<i32, u32>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

pub type LazySynthThreeWayComparatorUsizeI32Pair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareUsizeVoidI32,
    pair<i32, usize>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorI32MoveOnlyTypePair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareI32MoveOnlyTypeVoid,
    pair<i32, MoveOnlyType<i32>>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorCaseClausePair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareCaseClauseVoid,
    pair<i32, Ptr<CaseClause>>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorScriptPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareScriptVoid,
    pair<i32, Handle_2<Script>>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorJumpInfoPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareJumpInfoVoid,
    pair<i32, JumpInfo>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorMutablePagePair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareMutablePageVoid,
    pair<i32, Ptr<MutablePage>>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI32ZoneMapPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareI32ZoneMapVoid,
    pair<i32, Ptr<ZoneMap<i32, Ptr<BasicBlock>>>>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorBasicBlockPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareBasicBlockVoid,
    pair<i32, Ptr<BasicBlock>>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorBytecodeGraphBuilderEnvironmentPair =
    LazySynthThreeWayComparatorMapValueComparePair<
        MapValueCompareBytecodeGraphBuilderEnvironmentVoid,
        pair<i32, Ptr<BytecodeGraphBuilderEnvironment>>,
        __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
    >;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorConstantPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareConstantVoid,
    pair<i32, Constant>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorInductionVariablePair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareInductionVariableVoid,
    pair<i32, Ptr<InductionVariable>>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNodePersistentMapI32Pair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareNodePersistentMapVoidI32,
    pair<i32, PersistentMap<Ptr<Node>, FieldOrElementValue>>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorPhiMapValuePair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueComparePhiMapValueVoid,
    pair<i32, Ptr<PhiMapValue>>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorBlockPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareBlockVoid,
    pair<i32, Ptr<Block>>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorContextScopeInfoPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareContextScopeInfoVoid,
    pair<i32, ContextScopeInfo>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorInt32ConstantPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareInt32ConstantVoid,
    pair<i32, Ptr<Int32Constant>>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorSmiConstantPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareSmiConstantVoid,
    pair<i32, Ptr<SmiConstant>>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorTaggedIndexConstantPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareTaggedIndexConstantVoid,
    pair<i32, Ptr<TaggedIndexConstant>>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorPerContextDataPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueComparePerContextDataVoid,
    pair<i32, V8ConsoleMessageStoragePerContextData>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorV8InspectorSessionImplPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareV8InspectorSessionImplVoid,
    pair<i32, Ptr<V8InspectorSessionImpl>>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorProtocolPromiseHandlerPair = LazySynthThreeWayComparatorMapValueComparePair<
    __map_value_compare<isize, PairIsizeConst, LessVoid>,
    PairIsizeConst,
    __lazy_synth_three_way_comparator<LessVoid, isize, isize>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorIntPtrConstantPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareIntPtrConstantVoid,
    pair<isize, Ptr<IntPtrConstant>>,
    __lazy_synth_three_way_comparator<LessVoid, isize, isize>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorLabelArray = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompare4Void,
    pair<array<usize, 4>, Label>,
    LazySynthThreeWayComparatorUsizeArray,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorF64 = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareString16VoidF64,
    pair<pair<i32, String16>, f64>,
    utility::LazySynthThreeWayComparatorI32Pair,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI32I32PairPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareString16VoidI32,
    pair<pair<i32, String16>, i32>,
    utility::LazySynthThreeWayComparatorI32Pair,
>;

pub type LazySynthThreeWayComparatorI32Isize = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareIsizeVoid,
    pair<pair<isize, isize>, i32>,
    utility::LazySynthThreeWayComparatorIsize,
>;

pub type LazySynthThreeWayComparatorBoolUsizePairPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareUsizeVoidUsizePair,
    pair<pair<usize, usize>, bool>,
    LazySynthThreeWayComparatorUsizePair,
>;

pub type LazySynthThreeWayComparatorU32UsizePairPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareUsizeVoidUsizePair_2,
    pair<pair<usize, usize>, u32>,
    LazySynthThreeWayComparatorUsizePair,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorLabelPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareUsizeVoidUsizePair_3,
    pair<pair<usize, usize>, Label>,
    LazySynthThreeWayComparatorUsizePair,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorBranchCondition = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareUsizeVoidNode,
    pair<pair<Ptr<Node>, usize>, BranchCondition>,
    LazySynthThreeWayComparatorNode,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNodeWithType = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareUsizeVoidNode_2,
    pair<pair<Ptr<Node>, usize>, NodeWithType>,
    LazySynthThreeWayComparatorNode,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorInstructionOperandPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareInstructionOperand,
    pair<pair<Ptr<ParallelMove>, InstructionOperand>, InstructionOperand>,
    __lazy_synth_three_way_comparator_2<DelayedInsertionMapCompare, pair<Ptr<ParallelMove>, InstructionOperand>>,
>;

#[cfg(feature = "shell")]
pub type LazySynthThreeWayComparatorContextPair = LazySynthThreeWayComparatorMapValueComparePair<
    __map_value_compare<shared_ptr<Worker>, PairWorkerConst, LessVoid>,
    PairWorkerConst,
    utility::LazySynthThreeWayComparatorWorker,
>;

#[cfg(feature = "cctest")]
pub type LazySynthThreeWayComparatorCcTestString = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareI8CharTraitsCcTestVoid,
    pair<string, Ptr<CcTest>>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

#[cfg(feature = "benchmarks")]
pub type LazySynthThreeWayComparatorCounterStat = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareI8CharTraitsCounterStatVoid,
    pair<string, CounterStat>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorValue = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareI8CharTraitsValueVoid,
    pair<string, Value>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

#[cfg(feature = "benchmarks")]
pub type LazySynthThreeWayComparatorCounterString = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareI8CharTraitsCounterVoid,
    pair<string, Counter>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

pub type LazySynthThreeWayComparatorI32String = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareI8CharTraitsI32Void,
    pair<string, i32>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

#[cfg(feature = "redline")]
pub type LazySynthThreeWayComparatorSelectorRegistryEntry = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareI8CharTraitsSelectorRegistryEntryVoid,
    pair<string, SelectorRegistryEntry<Program>>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

#[cfg(feature = "redline")]
pub type LazySynthThreeWayComparatorSelectorRegistryEntry_2 = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareI8CharTraitsSelectorRegistryEntryVoid_2,
    pair<string, SelectorRegistryEntry<Generator>>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

#[cfg(feature = "redline")]
pub type LazySynthThreeWayComparatorSelectorRegistryEntry_3 = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareI8CharTraitsSelectorRegistryEntryVoid_3,
    pair<string, SelectorRegistryEntry<Mutator>>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

pub type LazySynthThreeWayComparatorStringMap = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareI8CharTraitsStringMapUsize,
    pair<string, MapUsizeString>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

pub type LazySynthThreeWayComparatorUsizePairI8 = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareI8CharTraitsUsizePairVoid,
    pair<string, pair<usize, usize>>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorCalendar = LazySynthThreeWayComparatorMapValueComparePair<
    __map_value_compare<string, PairStringBasicStringCalendar, LessVoid>,
    PairStringBasicStringCalendar,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorDateTimePatternGenerator = LazySynthThreeWayComparatorMapValueComparePair<
    __map_value_compare<string, PairStringBasicStringDateTimePatternGenerator, LessVoid>,
    PairStringBasicStringDateTimePatternGenerator,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorSimpleDateFormat = LazySynthThreeWayComparatorMapValueComparePair<
    __map_value_compare<string, PairStringBasicStringSimpleDateFormat, LessVoid>,
    PairStringBasicStringSimpleDateFormat,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

pub type LazySynthThreeWayComparatorI32VectorUniquePtrString = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareI8CharTraitsI32VectorVoid,
    pair<string, UniquePtrI32VectorDefaultDelete>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

pub type LazySynthThreeWayComparatorSyncPointState = LazySynthThreeWayComparatorMapValueComparePair<
    __map_value_compare<string, PairStringBasicStringSyncPointState, LessVoid>,
    PairStringBasicStringSyncPointState,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorGcHistogram = LazySynthThreeWayComparatorMapValueComparePair<
    __map_value_compare<string, PairStringBasicStringGcHistogram, LessVoid>,
    PairStringBasicStringGcHistogram,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

#[cfg(feature = "redline")]
pub type LazySynthThreeWayComparatorHit = LazySynthThreeWayComparatorMapValueComparePair<
    __map_value_compare<string, PairStringBasicStringHit, LessVoid>,
    PairStringBasicStringHit,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

#[cfg(feature = "testing")]
pub type LazySynthThreeWayComparatorTypeParameterizedTestSuiteInfo = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareI8CharTraitsTypeParameterizedTestSuiteInfoVoid,
    pair<string, TypeParameterizedTestSuiteInfo>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

pub type LazySynthThreeWayComparatorUsizeString = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareI8CharTraitsUsizeVoid,
    pair<string, usize>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorExportSnapshot = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareI8CharTraitsExportSnapshotVoid,
    pair<string, ExportSnapshot>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorModuleString = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareI8CharTraitsModuleVoid,
    pair<string, Global<Module>>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

pub type LazySynthThreeWayComparatorTimeTicks = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareI8CharTraitsTimeTicksVoid,
    pair<string, TimeTicks>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorOrderedStats = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareI8CharTraitsOrderedStatsVoid,
    pair<string, OrderedStats>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorPhaseStats = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareI8CharTraitsPhaseStatsVoid,
    pair<string, PhaseStats>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

#[cfg(feature = "cctest")]
pub type LazySynthThreeWayComparatorSymbolInfo = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareI8CharTraitsSymbolInfoVoid,
    pair<string, SymbolInfo>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorCapturedOperation = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareI8CharTraitsCapturedOperationVoid,
    pair<string, CapturedOperation>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorJsonValueString = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareI8CharTraitsJsonValueVoid,
    pair<string, JsonValue>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorCanonicalTypeIndex = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareI8CharTraitsCanonicalTypeIndexVoid,
    pair<string, CanonicalTypeIndex>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

pub type LazySynthThreeWayComparatorI32StringView = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareI8CharTraitsVoid,
    pair<string_view, i32>,
    __lazy_synth_three_way_comparator<LessVoid, string_view, string_view>,
>;

pub type LazySynthThreeWayComparatorU8Pair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareU8Void,
    pair<u8, u8>,
    __lazy_synth_three_way_comparator<LessVoid, u8, u8>,
>;

pub type LazySynthThreeWayComparatorBoolU32Pair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareBoolVoidU32,
    pair<u32, bool>,
    __lazy_synth_three_way_comparator<LessVoid, u32, u32>,
>;

pub type LazySynthThreeWayComparatorI32U32Pair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareI32VoidU32,
    pair<u32, i32>,
    __lazy_synth_three_way_comparator<LessVoid, u32, u32>,
>;

#[cfg(feature = "mksnapshot")]
pub type LazySynthThreeWayComparatorRootIndexPair = LazySynthThreeWayComparatorMapValueComparePair<
    __map_value_compare<u32, PairU32ConstRootIndex, LessVoid>,
    PairU32ConstRootIndex,
    __lazy_synth_three_way_comparator<LessVoid, u32, u32>,
>;

pub type LazySynthThreeWayComparatorStringBasicStringU32Pair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareStringVoidU32,
    pair<u32, string>,
    __lazy_synth_three_way_comparator<LessVoid, u32, u32>,
>;

pub type LazySynthThreeWayComparatorU32PairU8 = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareU32PairVoidU8,
    pair<u32, VectorU32PairU8>,
    __lazy_synth_three_way_comparator<LessVoid, u32, u32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorU32PairCallTargetVector = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareU32PairVoidCallTargetVector,
    pair<u32, VectorU32PairCallTargetVector>,
    __lazy_synth_three_way_comparator<LessVoid, u32, u32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI8UniqueArrayPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareI8UniqueArrayVoid,
    pair<u32, VectorI8UniqueArray>,
    __lazy_synth_three_way_comparator<LessVoid, u32, u32>,
>;

pub type LazySynthThreeWayComparatorU32U32Pair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareU32VoidU32,
    pair<u32, u32>,
    __lazy_synth_three_way_comparator<LessVoid, u32, u32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorInliningTreePair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareInliningTreeVoid,
    pair<u32, Vector<Ptr<InliningTree>>>,
    __lazy_synth_three_way_comparator<LessVoid, u32, u32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNodeObservationPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareNodeObservationVoid,
    pair<u32, Ptr<NodeObservation>>,
    __lazy_synth_three_way_comparator<LessVoid, u32, u32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNodePersistentMapU32Pair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareNodePersistentMapVoidU32,
    pair<u32, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>,
    __lazy_synth_three_way_comparator<LessVoid, u32, u32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorUint32ConstantPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareUint32ConstantVoid,
    pair<u32, Ptr<Uint32Constant>>,
    __lazy_synth_three_way_comparator<LessVoid, u32, u32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorMovableLabelPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareMovableLabelVoid,
    pair<u32, MovableLabel>,
    __lazy_synth_three_way_comparator<LessVoid, u32, u32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNameMapPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareNameMapVoid,
    pair<u32, NameMap>,
    __lazy_synth_three_way_comparator<LessVoid, u32, u32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorCompilationPriorityPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareCompilationPriorityVoid,
    pair<u32, CompilationPriority>,
    __lazy_synth_three_way_comparator<LessVoid, u32, u32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorWireBytesRefPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareWireBytesRefVoid,
    pair<u32, WireBytesRef>,
    __lazy_synth_three_way_comparator<LessVoid, u32, u32>,
>;

pub type LazySynthThreeWayComparatorBoolUsizePair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareBoolVoidUsize,
    pair<usize, bool>,
    __lazy_synth_three_way_comparator<LessVoid, usize, usize>,
>;

#[cfg(feature = "redline")]
pub type LazySynthThreeWayComparatorSignatureInfoPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareSignatureInfoVoid,
    pair<usize, SignatureInfo>,
    __lazy_synth_three_way_comparator<LessVoid, usize, usize>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorUsizePairUsizeConst = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareUsizePairVoid,
    pair<usize, pair<usize, Ptr<NativeModule>>>,
    __lazy_synth_three_way_comparator<LessVoid, usize, usize>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorAllocationNodePair = LazySynthThreeWayComparatorMapValueComparePair<
    __map_value_compare<usize, PairUsizeConstAllocationNode, LessVoid>,
    PairUsizeConstAllocationNode,
    __lazy_synth_three_way_comparator<LessVoid, usize, usize>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorWasmCodeUniquePtrUsizeConst = LazySynthThreeWayComparatorMapValueComparePair<
    __map_value_compare<usize, PairUsizeConstWasmCode, LessVoid>,
    PairUsizeConstWasmCode,
    __lazy_synth_three_way_comparator<LessVoid, usize, usize>,
>;

pub type LazySynthThreeWayComparatorUsizeVectorPair = LazySynthThreeWayComparatorMapValueComparePair<
    __map_value_compare<usize, PairUsizeConstUsize, LessVoid>,
    PairUsizeConstUsize,
    __lazy_synth_three_way_comparator<LessVoid, usize, usize>,
>;

pub type LazySynthThreeWayComparatorU32UsizePair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareU32VoidUsize,
    pair<usize, u32>,
    __lazy_synth_three_way_comparator<LessVoid, usize, usize>,
>;

pub type LazySynthThreeWayComparatorUsizeUsizePairUsize = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareUsizeVoidUsize,
    pair<usize, usize>,
    __lazy_synth_three_way_comparator<LessVoid, usize, usize>,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorUsizeMoveOnlyTypePair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareUsizeMoveOnlyTypeVoid,
    pair<usize, MoveOnlyType<usize>>,
    __lazy_synth_three_way_comparator<LessVoid, usize, usize>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorRangeStackUsizeConst = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareRangeStackVoid,
    pair<usize, RangeStack>,
    __lazy_synth_three_way_comparator<LessVoid, usize, usize>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorJitAllocationUsizeConst = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareJitAllocationVoid,
    pair<usize, JitAllocation>,
    __lazy_synth_three_way_comparator<LessVoid, usize, usize>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorJitPageUsizeConst = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareJitPageVoid,
    pair<usize, Ptr<JitPage>>,
    __lazy_synth_three_way_comparator<LessVoid, usize, usize>,
>;

pub type LazySynthThreeWayComparatorWasmCodePointerPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareWasmCodePointerVoid,
    pair<usize, WasmCodePointer>,
    __lazy_synth_three_way_comparator<LessVoid, usize, usize>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorFloat64ConstantPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareFloat64ConstantVoid,
    pair<usize, Ptr<Float64Constant>>,
    __lazy_synth_three_way_comparator<LessVoid, usize, usize>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorHeapConstantUsizePair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareHeapConstantVoidUsize,
    pair<usize, Ptr<HeapConstant>>,
    __lazy_synth_three_way_comparator<LessVoid, usize, usize>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorHoleyFloat64ConstantPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareHoleyFloat64ConstantVoid,
    pair<usize, Ptr<HoleyFloat64Constant>>,
    __lazy_synth_three_way_comparator<LessVoid, usize, usize>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorWasmCodePtrUsizeConst = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareWasmCodeVoid,
    pair<usize, Ptr<WasmCode>>,
    __lazy_synth_three_way_comparator<LessVoid, usize, usize>,
>;

#[cfg(feature = "shell")]
pub type LazySynthThreeWayComparatorFunctionPair = LazySynthThreeWayComparatorMapValueComparePair<
    __map_value_compare<Ptr<Isolate>, PairIsolateConstFunction, LessVoid>,
    PairIsolateConstFunction,
    __lazy_synth_three_way_comparator_2<LessVoid, Ptr<Isolate>>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorDefaultForegroundTaskRunnerPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareDefaultForegroundTaskRunnerVoid,
    pair<Ptr<Isolate>, shared_ptr<DefaultForegroundTaskRunner>>,
    __lazy_synth_three_way_comparator_2<LessVoid, Ptr<Isolate>>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorWasmCompileControlsPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareWasmCompileControlsVoid,
    pair<Ptr<Isolate>, WasmCompileControls>,
    __lazy_synth_three_way_comparator_2<LessVoid, Ptr<Isolate>>,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorI32UseCounterFeaturePair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareI32VoidUseCounterFeature,
    pair<UseCounterFeature, i32>,
    __lazy_synth_three_way_comparator_2<LessVoid, UseCounterFeature>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorTree = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareU32Vector,
    pair<Vector<u32>, Ptr<Tree>>,
    __lazy_synth_three_way_comparator_2<CharacterClassStringLess, Vector<u32>>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorHeadAndTailIsolatePair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareHeadAndTailVoidLessIsolate,
    pair<Ptr<isolate::Isolate>, HeadAndTail>,
    __lazy_synth_three_way_comparator_2<LessVoid, Ptr<isolate::Isolate>>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI32VectorPair = LazySynthThreeWayComparatorMapValueComparePair<
    __map_value_compare<Ptr<Label>, PairLabelConst, LessVoid>,
    PairLabelConst,
    __lazy_synth_three_way_comparator_2<LessVoid, Ptr<Label>>,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorI32MachineRepresentationPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareI32VoidMachineRepresentation,
    pair<MachineRepresentation, i32>,
    __lazy_synth_three_way_comparator_2<LessVoid, MachineRepresentation>,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorAllocatedOperandVectorPair = LazySynthThreeWayComparatorMapValueComparePair<
    __map_value_compare<MachineRepresentation, PairMachineRepresentationConstAllocatedOperand, LessVoid>,
    PairMachineRepresentationConstAllocatedOperand,
    __lazy_synth_three_way_comparator_2<LessVoid, MachineRepresentation>,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorConstantOperandPair = LazySynthThreeWayComparatorMapValueComparePair<
    __map_value_compare<MachineRepresentation, PairMachineRepresentationConstConstantOperand, LessVoid>,
    PairMachineRepresentationConstConstantOperand,
    __lazy_synth_three_way_comparator_2<LessVoid, MachineRepresentation>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorRootConstantPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareRootConstantVoid,
    pair<RootIndex, Ptr<RootConstant>>,
    __lazy_synth_three_way_comparator_2<LessVoid, RootIndex>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorU32Smi = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareSmiVoid,
    pair<TaggedSmi, u32>,
    __lazy_synth_three_way_comparator_2<LessVoid, TaggedSmi>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorUsizeZonePair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareUsizeVoidZone,
    pair<Ptr<Zone>, usize>,
    __lazy_synth_three_way_comparator_2<LessVoid, Ptr<Zone>>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorAstNodeSourceRangesPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareAstNodeSourceRangesVoid,
    pair<Ptr<ZoneObject>, Ptr<AstNodeSourceRanges>>,
    __lazy_synth_three_way_comparator_2<LessVoid, Ptr<ZoneObject>>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorMigrateMovesDummyPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareMigrateMovesDummyVoid,
    pair<MoveKey, MigrateMovesDummy>,
    __lazy_synth_three_way_comparator_2<LessVoid, MoveKey>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorUsizeMoveKeyPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareUsizeVoidMoveKey,
    pair<MoveKey, usize>,
    __lazy_synth_three_way_comparator_2<LessVoid, MoveKey>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNodeBasicBlockPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareNodeVoidBasicBlock,
    pair<Ptr<BasicBlock>, Ptr<Node>>,
    __lazy_synth_three_way_comparator_2<LessVoid, Ptr<BasicBlock>>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNodeVectorPair = LazySynthThreeWayComparatorMapValueComparePair<
    __map_value_compare<Ptr<CodeAssemblerVariableImpl>, PairCodeAssemblerVariableImplConst, ImplComparator>,
    PairCodeAssemblerVariableImplConst,
    __lazy_synth_three_way_comparator_2<ImplComparator, Ptr<CodeAssemblerVariableImpl>>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNodeCodeAssemblerVariableImplPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareNodeImplComparator,
    pair<Ptr<CodeAssemblerVariableImpl>, Ptr<Node>>,
    __lazy_synth_three_way_comparator_2<ImplComparator, Ptr<CodeAssemblerVariableImpl>>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorHeapConstantHeapObjectRefPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareHeapConstantVoidHeapObjectRef,
    pair<HeapObjectRef, Ptr<HeapConstant>>,
    __lazy_synth_three_way_comparator_2<LessVoid, HeapObjectRef>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorTrustedConstantPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareTrustedConstantVoid,
    pair<HeapObjectRef, Ptr<TrustedConstant>>,
    __lazy_synth_three_way_comparator_2<LessVoid, HeapObjectRef>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorUsePositionPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareUsePositionVoid,
    pair<Ptr<InstructionOperand>, Ptr<UsePosition>>,
    __lazy_synth_three_way_comparator_2<LessVoid, Ptr<InstructionOperand>>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI32InstructionOperandPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareI32OperandAsKeyLess,
    pair<InstructionOperand, i32>,
    __lazy_synth_three_way_comparator_2<OperandAsKeyLess, InstructionOperand>,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorMachineRepresentationPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareMachineRepresentation,
    pair<InstructionOperand, MachineRepresentation>,
    __lazy_synth_three_way_comparator_2<CompareOperandModuloType, InstructionOperand>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorAssessmentPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareAssessment,
    pair<InstructionOperand, Ptr<Assessment>>,
    __lazy_synth_three_way_comparator_2<OperandAsKeyLess, InstructionOperand>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorMapRefZoneVectorPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareMapRefZoneVectorVoid,
    pair<MapRef, ZoneVector<MapRef>>,
    __lazy_synth_three_way_comparator_2<LessVoid, MapRef>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorMapRefZoneCompactSetPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareMapRefZoneCompactSetVoid,
    pair<Ptr<Node>, ZoneCompactSet<MapRef>>,
    __lazy_synth_three_way_comparator_2<LessVoid, Ptr<Node>>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNodeVectorPair_2 = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareNodeVectorVoid,
    pair<Ptr<Node>, NodeVector>,
    __lazy_synth_three_way_comparator_2<LessVoid, Ptr<Node>>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorFieldInfoPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareFieldInfoVoid,
    pair<Ptr<Node>, CsaLoadEliminationFieldInfo>,
    __lazy_synth_three_way_comparator_2<LessVoid, Ptr<Node>>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorFieldInfoPair_2 = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareFieldInfoVoid_2,
    pair<Ptr<Node>, LoadEliminationFieldInfo>,
    __lazy_synth_three_way_comparator_2<LessVoid, Ptr<Node>>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNodePersistentMapNodePair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareNodePersistentMapVoidNode,
    pair<Ptr<Node>, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>,
    __lazy_synth_three_way_comparator_2<LessVoid, Ptr<Node>>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorFieldOrElementValuePair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareFieldOrElementValueVoid,
    pair<Ptr<Node>, FieldOrElementValue>,
    __lazy_synth_three_way_comparator_2<LessVoid, Ptr<Node>>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorBlockAssessmentsPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareBlockAssessmentsVoid,
    pair<RpoNumber, Ptr<BlockAssessments>>,
    __lazy_synth_three_way_comparator_2<LessVoid, RpoNumber>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorDelayedAssessmentsPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareDelayedAssessmentsVoid,
    pair<RpoNumber, Ptr<DelayedAssessments>>,
    __lazy_synth_three_way_comparator_2<LessVoid, RpoNumber>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorChooseOneOfTwoPredecessorStatesDummyPair =
    LazySynthThreeWayComparatorMapValueComparePair<
        MapValueCompareChooseOneOfTwoPredecessorStatesDummyVoid,
        pair<Ptr<TopLevelLiveRange>, ChooseOneOfTwoPredecessorStatesDummy>,
        __lazy_synth_three_way_comparator_2<LessVoid, Ptr<TopLevelLiveRange>>,
    >;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorComputeStateFromManyPredecessorsVotePair =
    LazySynthThreeWayComparatorMapValueComparePair<
        MapValueCompareComputeStateFromManyPredecessorsVote,
        pair<Ptr<TopLevelLiveRange>, ComputeStateFromManyPredecessorsVote>,
        __lazy_synth_three_way_comparator_2<TopLevelLiveRangeComparator, Ptr<TopLevelLiveRange>>,
    >;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI32TopLevelLiveRangePair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareI32VoidTopLevelLiveRange,
    pair<Ptr<TopLevelLiveRange>, i32>,
    __lazy_synth_three_way_comparator_2<LessVoid, Ptr<TopLevelLiveRange>>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorAllocatedOperandPtrPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareAllocatedOperandVoid,
    pair<Ptr<TopLevelLiveRange>, Ptr<AllocatedOperand>>,
    __lazy_synth_three_way_comparator_2<LessVoid, Ptr<TopLevelLiveRange>>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNodeVariablePair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareNodeVoidVariable,
    pair<Variable, Ptr<Node>>,
    __lazy_synth_three_way_comparator_2<LessVoid, Variable>,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorInterpreterStateKeyPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareInterpreterStateKeyVoid,
    pair<InterpreterStateKey, InterpreterStateKey>,
    __lazy_synth_three_way_comparator_2<LessVoid, InterpreterStateKey>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorUsizeOpIndexPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareUsizeVoidOpIndex,
    pair<OpIndex, usize>,
    __lazy_synth_three_way_comparator_2<LessVoid, OpIndex>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorOpIndexMapPair = LazySynthThreeWayComparatorMapValueComparePair<
    __map_value_compare<OpIndex, PairOpIndexConst, LessVoid>,
    PairOpIndexConst,
    __lazy_synth_three_way_comparator_2<LessVoid, OpIndex>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorOpIndexPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareOpIndexVoid,
    pair<OpIndex, OpIndex>,
    __lazy_synth_three_way_comparator_2<LessVoid, OpIndex>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorInlinedAllocationPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareInlinedAllocationVoid,
    pair<Ptr<InlinedAllocation>, SmallZoneVector<Ptr<InlinedAllocation>, 2>>,
    __lazy_synth_three_way_comparator_2<LessVoid, Ptr<InlinedAllocation>>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorBoundsCheckInfoPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareBoundsCheckInfoVoid,
    pair<Ptr<ValueNode>, BoundsCheckInfo>,
    __lazy_synth_three_way_comparator_2<LessVoid, Ptr<ValueNode>>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorRangePair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareRangeVoid,
    pair<Ptr<ValueNode>, Range>,
    __lazy_synth_three_way_comparator_2<LessVoid, Ptr<ValueNode>>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI32ZoneListPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareI32ZoneList,
    pair<Ptr<Capture>, Ptr<ZoneList<i32>>>,
    __lazy_synth_three_way_comparator_2<CaptureNameLess<u8, { ParseMode::BuildAST as i32 }>, Ptr<Capture>>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI32ZoneListPair_2 = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareI32ZoneList_2,
    pair<Ptr<Capture>, Ptr<ZoneList<i32>>>,
    __lazy_synth_three_way_comparator_2<CaptureNameLess<u8, { ParseMode::VerifySyntax as i32 }>, Ptr<Capture>>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI32ZoneListPair_3 = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareI32ZoneList_3,
    pair<Ptr<Capture>, Ptr<ZoneList<i32>>>,
    __lazy_synth_three_way_comparator_2<CaptureNameLess<u16, { ParseMode::BuildAST as i32 }>, Ptr<Capture>>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI32ZoneListPair_4 = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareI32ZoneList_4,
    pair<Ptr<Capture>, Ptr<ZoneList<i32>>>,
    __lazy_synth_three_way_comparator_2<CaptureNameLess<u16, { ParseMode::VerifySyntax as i32 }>, Ptr<Capture>>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNativeModuleNativeModuleCacheKeyConst =
    LazySynthThreeWayComparatorMapValueComparePair<
        __map_value_compare<NativeModuleCacheKey, PairNativeModuleCacheKeyConst, LessVoid>,
        PairNativeModuleCacheKeyConst,
        __lazy_synth_three_way_comparator_2<LessVoid, NativeModuleCacheKey>,
    >;

#[cfg(feature = "testing")]
pub type LazySynthThreeWayComparatorI32MapPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareI32MapVoid,
    pair<WasmOpcode, MapU32I32Allocator>,
    __lazy_synth_three_way_comparator_2<LessVoid, WasmOpcode>,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorI8ArrayPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareI8ArrayVoid,
    pair<ShuffleKey, array<i8, 16>>,
    __lazy_synth_three_way_comparator_2<LessVoid, ShuffleKey>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorDisassemblyCollectorImplPair = LazySynthThreeWayComparatorMapValueComparePair<
    __map_value_compare<String16, PairString16ConstDisassemblyCollectorImpl, LessVoid>,
    PairString16ConstDisassemblyCollectorImpl,
    __lazy_synth_three_way_comparator_2<LessVoid, String16>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorLocationPair = LazySynthThreeWayComparatorMapValueComparePair<
    __map_value_compare<String16, PairString16ConstLocation, LessVoid>,
    PairString16ConstLocation,
    __lazy_synth_three_way_comparator_2<LessVoid, String16>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorBreakpointInfoPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareBreakpointInfoVoid,
    pair<String16, BreakpointInfo>,
    __lazy_synth_three_way_comparator_2<LessVoid, String16>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorHeadAndTailVoidPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareHeadAndTailVoidLessVoid,
    pair<Ptr<rt::c_void>, HeadAndTail>,
    __lazy_synth_three_way_comparator_2<LessVoid, Ptr<rt::c_void>>,
>;

impl<T: Copy, U: Copy, V: Copy>
    LazySynthThreeWayComparatorMapValueComparePair<
        __map_value_compare<T, pair<T, U>, V>,
        pair<T, U>,
        __lazy_synth_three_way_comparator_2<V, T>,
    >
{
    #[inline]
    pub unsafe fn new(__comp: Ptr<__map_value_compare<T, pair<T, U>, V>>) -> Self {
        Self { __comp: __lazy_synth_three_way_comparator_2::new(__comp.key_comp()), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn call(&self, __lhs: Ptr<pair<T, U>>, __rhs: Ptr<pair<T, U>>) -> __lazy_compare_result<V, T> {
        self.__comp.call(__lhs.first.p(), __rhs.first.p())
    }
}

impl<T: Copy, U: Copy>
    LazySynthThreeWayComparatorMapValueComparePair<
        __map_value_compare<T, pair<T, U>, LessVoid>,
        pair<T, U>,
        __lazy_synth_three_way_comparator<LessVoid, T, T>,
    >
{
    #[inline]
    pub unsafe fn new(__comp: Ptr<__map_value_compare<T, pair<T, U>, LessVoid>>) -> Self {
        Self { __comp: __lazy_synth_three_way_comparator::new(*__comp.key_comp()), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn call_2<V: Copy>(&self, __lhs: Ptr<pair<T, U>>, __rhs: Ptr<pair<T, U>>) -> __eager_compare_result
    where
        __default_three_way_comparator_2<T, T>: utility::Call<Ptr<T>, Ptr<T>, V>,
    {
        __lazy_synth_three_way_comparator::<LessVoid, T, T>::call::<_, _, __default_three_way_comparator_2<T, T>, V>(
            __lhs.first.p(),
            __rhs.first.p(),
        )
    }

    #[inline]
    pub unsafe fn call_3(&self, __lhs: pair<T, U>, __rhs: pair<T, U>) -> __eager_compare_result
    where
        __default_three_way_comparator<T>: utility::Call<T, T, ()>,
    {
        __lazy_synth_three_way_comparator::<LessVoid, T, T>::call::<_, _, __default_three_way_comparator<T>, ()>(
            __lhs.first,
            __rhs.first,
        )
    }

    #[inline]
    pub unsafe fn call<V: Copy>(&self, __lhs: Ptr<pair<T, U>>, __rhs: Ptr<pair<T, U>>) -> __eager_compare_result
    where
        V: utility::Call<T, T, ()>,
    {
        __lazy_synth_three_way_comparator::<LessVoid, T, T>::call::<_, _, V, ()>(__lhs.first, __rhs.first)
    }
}

impl<T: Copy> tree::Call<string, T>
    for LazySynthThreeWayComparatorMapValueComparePair<
        __map_value_compare<string, pair<string, T>, LessVoid>,
        pair<string, T>,
        __lazy_synth_three_way_comparator<LessVoid, string, string>,
    >
{
    #[inline(always)]
    unsafe fn call(&self, __lhs: Ptr<pair<string, T>>, __rhs: Ptr<pair<string, T>>) -> __eager_compare_result {
        LazySynthThreeWayComparatorMapValueComparePair::<
            __map_value_compare<string, pair<string, T>, LessVoid>,
            pair<string, T>,
            __lazy_synth_three_way_comparator<LessVoid, string, string>,
        >::call_2::<()>(self, __lhs, __rhs)
    }
}

#[cfg(feature = "v8")]
rt::forward!(LazySynthThreeWayComparatorLabelArray as tree::Call<array<usize, 4>, Label>: call(&self, __lhs: Ptr<pair<array<usize, 4>, Label>>, __rhs: Ptr<pair<array<usize, 4>, Label>>) -> __eager_compare_result = Self::call_2::<()>);

#[cfg(feature = "v8")]
impl<T: Copy> tree::Call<pair<i32, String16>, T>
    for LazySynthThreeWayComparatorMapValueComparePair<
        __map_value_compare<pair<i32, String16>, pair<pair<i32, String16>, T>, LessVoid>,
        pair<pair<i32, String16>, T>,
        utility::LazySynthThreeWayComparatorI32Pair,
    >
{
    #[inline(always)]
    unsafe fn call(
        &self,
        __lhs: Ptr<pair<pair<i32, String16>, T>>,
        __rhs: Ptr<pair<pair<i32, String16>, T>>,
    ) -> __eager_compare_result {
        LazySynthThreeWayComparatorMapValueComparePair::<
            __map_value_compare<pair<i32, String16>, pair<pair<i32, String16>, T>, LessVoid>,
            pair<pair<i32, String16>, T>,
            utility::LazySynthThreeWayComparatorI32Pair,
        >::call_2::<weak_ordering>(self, __lhs, __rhs)
    }
}

#[cfg(feature = "shell")]
impl<T: Copy, U: Copy> tree::Call<pair<string, T>, U>
    for LazySynthThreeWayComparatorMapValueComparePair<
        __map_value_compare<pair<string, T>, pair<pair<string, T>, U>, LessVoid>,
        pair<pair<string, T>, U>,
        __lazy_synth_three_way_comparator<LessVoid, pair<string, T>, pair<string, T>>,
    >
where
    Closure: CallVoid<T>,
{
    #[inline(always)]
    unsafe fn call(
        &self,
        __lhs: Ptr<pair<pair<string, T>, U>>,
        __rhs: Ptr<pair<pair<string, T>, U>>,
    ) -> __eager_compare_result {
        LazySynthThreeWayComparatorMapValueComparePair::<
            __map_value_compare<pair<string, T>, pair<pair<string, T>, U>, LessVoid>,
            pair<pair<string, T>, U>,
            __lazy_synth_three_way_comparator<LessVoid, pair<string, T>, pair<string, T>>,
        >::call_2::<strong_ordering>(self, __lhs, __rhs)
    }
}

#[cfg(feature = "v8")]
rt::forward!(LazySynthThreeWayComparatorMapValueComparePair<MapValueCompareI32VoidSlotKind, PairSlotKindConst, LazySynthThreeWayComparatorSlotKind> as tree::Call<tuple<SlotKind, i32, Ptr<rt::c_void>>, i32>: call(&self, __lhs: Ptr<PairSlotKindConst>, __rhs: Ptr<PairSlotKindConst>) -> __eager_compare_result = Self::call_2::<()>);
#[cfg(feature = "testing")]
rt::forward!(LazySynthThreeWayComparatorMapValueComparePair<MapValueCompareU16Void, PairU16Const, utility::LazySynthThreeWayComparatorU16> as tree::Call<vector<u16, allocator<u16>>, Global<Module>>: call(&self, __lhs: Ptr<PairU16Const>, __rhs: Ptr<PairU16Const>) -> __eager_compare_result = Self::call_2::<()>);

#[cfg(feature = "v8")]
impl<T: Copy> tree::Call<i32, T>
    for LazySynthThreeWayComparatorMapValueComparePair<
        __map_value_compare<i32, pair<i32, T>, LessVoid>,
        pair<i32, T>,
        __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
    >
{
    #[inline(always)]
    unsafe fn call(&self, __lhs: Ptr<pair<i32, T>>, __rhs: Ptr<pair<i32, T>>) -> __eager_compare_result {
        LazySynthThreeWayComparatorMapValueComparePair::<
            __map_value_compare<i32, pair<i32, T>, LessVoid>,
            pair<i32, T>,
            __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
        >::call::<__default_three_way_comparator<i32>>(self, __lhs, __rhs)
    }
}

#[cfg(feature = "v8")]
rt::forward!(LazySynthThreeWayComparatorI32Isize as tree::Call<pair<isize, isize>, i32>: call(&self, __lhs: Ptr<pair<pair<isize, isize>, i32>>, __rhs: Ptr<pair<pair<isize, isize>, i32>>) -> __eager_compare_result = Self::call::<DefaultThreeWayComparatorIsize>);

#[cfg(feature = "v8")]
impl<T: Copy> tree::Call<pair<usize, usize>, T>
    for LazySynthThreeWayComparatorMapValueComparePair<
        __map_value_compare<pair<usize, usize>, pair<pair<usize, usize>, T>, LessVoid>,
        pair<pair<usize, usize>, T>,
        LazySynthThreeWayComparatorUsizePair,
    >
{
    #[inline(always)]
    unsafe fn call(
        &self,
        __lhs: Ptr<pair<pair<usize, usize>, T>>,
        __rhs: Ptr<pair<pair<usize, usize>, T>>,
    ) -> __eager_compare_result {
        LazySynthThreeWayComparatorMapValueComparePair::<
            __map_value_compare<pair<usize, usize>, pair<pair<usize, usize>, T>, LessVoid>,
            pair<pair<usize, usize>, T>,
            LazySynthThreeWayComparatorUsizePair,
        >::call::<DefaultThreeWayComparatorUsizeUsize>(self, __lhs, __rhs)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> tree::Call<pair<Ptr<Node>, usize>, T>
    for LazySynthThreeWayComparatorMapValueComparePair<
        __map_value_compare<pair<Ptr<Node>, usize>, pair<pair<Ptr<Node>, usize>, T>, LessVoid>,
        pair<pair<Ptr<Node>, usize>, T>,
        LazySynthThreeWayComparatorNode,
    >
{
    #[inline(always)]
    unsafe fn call(
        &self,
        __lhs: Ptr<pair<pair<Ptr<Node>, usize>, T>>,
        __rhs: Ptr<pair<pair<Ptr<Node>, usize>, T>>,
    ) -> __eager_compare_result {
        LazySynthThreeWayComparatorMapValueComparePair::<
            __map_value_compare<pair<Ptr<Node>, usize>, pair<pair<Ptr<Node>, usize>, T>, LessVoid>,
            pair<pair<Ptr<Node>, usize>, T>,
            LazySynthThreeWayComparatorNode,
        >::call::<DefaultThreeWayComparatorUsizeNode>(self, __lhs, __rhs)
    }
}

#[cfg(feature = "shell")]
rt::forward!(LazySynthThreeWayComparatorContextPair as tree::Call<shared_ptr<Worker>, pair<Global<Context>, Global<Function>>>: call(&self, __lhs: Ptr<PairWorkerConst>, __rhs: Ptr<PairWorkerConst>) -> __eager_compare_result = Self::call::<__default_three_way_comparator_2<shared_ptr<Worker>, shared_ptr<Worker>>>);
rt::forward!(LazySynthThreeWayComparatorI32StringView as tree::Call<string_view, i32>: call(&self, __lhs: Ptr<pair<string_view, i32>>, __rhs: Ptr<pair<string_view, i32>>) -> __eager_compare_result = Self::call::<__default_three_way_comparator_2<string_view, string_view>>);

#[cfg(feature = "v8")]
impl<T: Copy> tree::Call<u32, T>
    for LazySynthThreeWayComparatorMapValueComparePair<
        __map_value_compare<u32, pair<u32, T>, LessVoid>,
        pair<u32, T>,
        __lazy_synth_three_way_comparator<LessVoid, u32, u32>,
    >
{
    #[inline(always)]
    unsafe fn call(&self, __lhs: Ptr<pair<u32, T>>, __rhs: Ptr<pair<u32, T>>) -> __eager_compare_result {
        LazySynthThreeWayComparatorMapValueComparePair::<
            __map_value_compare<u32, pair<u32, T>, LessVoid>,
            pair<u32, T>,
            __lazy_synth_three_way_comparator<LessVoid, u32, u32>,
        >::call::<__default_three_way_comparator<u32>>(self, __lhs, __rhs)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> tree::Call<usize, T>
    for LazySynthThreeWayComparatorMapValueComparePair<
        __map_value_compare<usize, pair<usize, T>, LessVoid>,
        pair<usize, T>,
        __lazy_synth_three_way_comparator<LessVoid, usize, usize>,
    >
{
    #[inline(always)]
    unsafe fn call(&self, __lhs: Ptr<pair<usize, T>>, __rhs: Ptr<pair<usize, T>>) -> __eager_compare_result {
        LazySynthThreeWayComparatorMapValueComparePair::<
            __map_value_compare<usize, pair<usize, T>, LessVoid>,
            pair<usize, T>,
            __lazy_synth_three_way_comparator<LessVoid, usize, usize>,
        >::call::<__default_three_way_comparator<usize>>(self, __lhs, __rhs)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazySynthThreeWayComparatorMapValueCompare<_Comparator, _LHS, _RHS, T> {
    pub __comp: T,
    pub _of: PhantomData<(_Comparator, _LHS, _RHS)>,
}

#[cfg(feature = "benchmarks")]
pub type LazySynthThreeWayComparatorObjectTemplate = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareObjectTemplateVoid,
    Ptr<WrapperTypeInfo>,
    pair<Ptr<WrapperTypeInfo>, Global<ObjectTemplate>>,
    __lazy_synth_three_way_comparator_2<LessVoid, Ptr<WrapperTypeInfo>>,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorSymbol = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareSymbolVoid,
    Option<unsafe fn(*mut Ptr<i8>) -> bool>,
    pair<Option<unsafe fn(*mut Ptr<i8>) -> bool>, Symbol>,
    __lazy_synth_three_way_comparator_2<LessVoid, Option<unsafe fn(*mut Ptr<i8>) -> bool>>,
>;

pub type LazySynthThreeWayComparatorI8CharTraitsStringBasicString = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsStringConst,
    string,
    pair<string, string>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

pub type LazySynthThreeWayComparatorI8CharTraitsVoidString = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsStringConst,
    string_view,
    pair<string, string>,
    __lazy_synth_three_way_comparator<LessVoid, string_view, string>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI8CharTraitsMeasureUnit = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsMeasureUnit,
    string,
    pair<string, MeasureUnit>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI8CharTraitsVoidMeasureUnit = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsMeasureUnit,
    string_view,
    pair<string, MeasureUnit>,
    __lazy_synth_three_way_comparator<LessVoid, string_view, string>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorPageMemoryRegionStr = LazySynthThreeWayComparatorMapValueCompare<
    MapValueComparePageMemoryRegionStr,
    Ptr<u8>,
    pair<Ptr<u8>, Ptr<PageMemoryRegion>>,
    __lazy_synth_three_way_comparator_2<less<Ptr<u8>>, Ptr<u8>>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorPageMemoryRegionVoid = LazySynthThreeWayComparatorMapValueCompare<
    MapValueComparePageMemoryRegionVoid,
    Ptr<u8>,
    pair<Ptr<u8>, Ptr<PageMemoryRegion>>,
    __lazy_synth_three_way_comparator_2<LessVoid, Ptr<u8>>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorSourceTextModuleDescriptorEntryVoid = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareSourceTextModuleDescriptorEntryVoid,
    Ptr<AstRawString>,
    pair<Ptr<AstRawString>, Ptr<SourceTextModuleDescriptorEntry>>,
    __lazy_synth_three_way_comparator_2<LessVoid, Ptr<AstRawString>>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorSourceTextModuleDescriptorEntry = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareSourceTextModuleDescriptorEntryAstRawStringComparer,
    Ptr<AstRawString>,
    pair<Ptr<AstRawString>, Ptr<SourceTextModuleDescriptorEntry>>,
    __lazy_synth_three_way_comparator_2<AstRawStringComparer, Ptr<AstRawString>>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorAstRawString = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareAstRawString,
    Ptr<AstRawString>,
    pair<Ptr<AstRawString>, pair<Ptr<AstRawString>, ScannerLocation>>,
    __lazy_synth_three_way_comparator_2<ImportAttributesKeyComparer, Ptr<AstRawString>>,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorStringBasicStringExternMacro = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareStringVoidExternMacro,
    Ptr<ExternMacro>,
    pair<Ptr<ExternMacro>, string>,
    __lazy_synth_three_way_comparator_2<LessVoid, Ptr<ExternMacro>>,
>;

pub type LazySynthThreeWayComparatorU8PtrPtr = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareU8PtrPtr,
    Ptr<Ptr<rt::c_void>>,
    pair<Ptr<Ptr<rt::c_void>>, Ptr<u8>>,
    __lazy_synth_three_way_comparator_2<less<Ptr<Ptr<rt::c_void>>>, Ptr<Ptr<rt::c_void>>>,
>;

pub type LazySynthThreeWayComparatorU8Ptr = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareU8PtrLess,
    Ptr<Ptr<rt::c_void>>,
    pair<Ptr<Ptr<rt::c_void>>, Ptr<u8>>,
    __lazy_synth_three_way_comparator_2<LessVoid, Ptr<Ptr<rt::c_void>>>,
>;

#[cfg(feature = "cctest")]
pub type LazySynthThreeWayComparatorCodeEventEntryPtr = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareCodeEventEntryPtr,
    Ptr<rt::c_void>,
    pair<Ptr<rt::c_void>, CodeEventEntry>,
    __lazy_synth_three_way_comparator_2<less<Ptr<rt::c_void>>, Ptr<rt::c_void>>,
>;

#[cfg(feature = "cctest")]
pub type LazySynthThreeWayComparatorCodeEventEntry = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareCodeEventEntryLess,
    Ptr<rt::c_void>,
    pair<Ptr<rt::c_void>, CodeEventEntry>,
    __lazy_synth_three_way_comparator_2<LessVoid, Ptr<rt::c_void>>,
>;

#[cfg(feature = "testing")]
pub type LazySynthThreeWayComparatorMockObjectStatePtr = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareMockObjectStatePtr,
    Ptr<rt::c_void>,
    pair<Ptr<rt::c_void>, MockObjectState>,
    __lazy_synth_three_way_comparator_2<less<Ptr<rt::c_void>>, Ptr<rt::c_void>>,
>;

#[cfg(feature = "testing")]
pub type LazySynthThreeWayComparatorMockObjectState = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareMockObjectStateLess,
    Ptr<rt::c_void>,
    pair<Ptr<rt::c_void>, MockObjectState>,
    __lazy_synth_three_way_comparator_2<LessVoid, Ptr<rt::c_void>>,
>;

pub type LazySynthThreeWayComparatorU32F64 = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareU32VoidF64,
    f64,
    pair<f64, u32>,
    __lazy_synth_three_way_comparator<LessVoid, f64, f64>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorOsrScopeState = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareOsrScopeStateVoid,
    i32,
    pair<i32, OsrScopeState>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "benchmarks")]
pub type LazySynthThreeWayComparatorPerFamilyRunReports = LazySynthThreeWayComparatorMapValueCompare<
    MapValueComparePerFamilyRunReportsVoid,
    i32,
    pair<i32, PerFamilyRunReports>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "testing")]
pub type LazySynthThreeWayComparatorDevToolsSession = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareDevToolsSessionVoid,
    i32,
    pair<i32, BasicPersistent<DevToolsSession, StrongPersistentPolicy>>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorStackSegment = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareStackSegmentVoid,
    i32,
    pair<i32, StackSegment>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

pub type LazySynthThreeWayComparatorI32I32I32 = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI32I32,
    i32,
    pair<i32, i32>,
    __lazy_synth_three_way_comparator<less<i32>, i32, i32>,
>;

pub type LazySynthThreeWayComparatorI32I32Void = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI32VoidI32,
    i32,
    pair<i32, i32>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

pub type LazySynthThreeWayComparatorI32Pair = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI32PairVoid,
    i32,
    pair<i32, pair<i32, i32>>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

pub type LazySynthThreeWayComparatorStringBasicStringI32 = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareStringVoidI32,
    i32,
    pair<i32, string>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

pub type LazySynthThreeWayComparatorI32UnorderedSet = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI32UnorderedSetVoid,
    i32,
    pair<i32, UnorderedSetI32EqualTo>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "testing")]
pub type LazySynthThreeWayComparatorContextVector = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareContextVoid,
    i32,
    pair<i32, VectorContextGlobal>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

pub type LazySynthThreeWayComparatorU32I32 = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareU32VoidI32,
    i32,
    pair<i32, u32>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

pub type LazySynthThreeWayComparatorUsizeI32 = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareUsizeVoidI32,
    i32,
    pair<i32, usize>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorI32MoveOnlyType = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI32MoveOnlyTypeVoid,
    i32,
    pair<i32, MoveOnlyType<i32>>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorCaseClause = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareCaseClauseVoid,
    i32,
    pair<i32, Ptr<CaseClause>>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorScript = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareScriptVoid,
    i32,
    pair<i32, Handle_2<Script>>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorJumpInfo = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareJumpInfoVoid,
    i32,
    pair<i32, JumpInfo>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorMutablePage = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareMutablePageVoid,
    i32,
    pair<i32, Ptr<MutablePage>>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI32ZoneMap = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI32ZoneMapVoid,
    i32,
    pair<i32, Ptr<ZoneMap<i32, Ptr<BasicBlock>>>>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorBasicBlock = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareBasicBlockVoid,
    i32,
    pair<i32, Ptr<BasicBlock>>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorBytecodeGraphBuilderEnvironment = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareBytecodeGraphBuilderEnvironmentVoid,
    i32,
    pair<i32, Ptr<BytecodeGraphBuilderEnvironment>>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorConstant = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareConstantVoid,
    i32,
    pair<i32, Constant>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorInductionVariable = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareInductionVariableVoid,
    i32,
    pair<i32, Ptr<InductionVariable>>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNodePersistentMapI32 = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareNodePersistentMapVoidI32,
    i32,
    pair<i32, PersistentMap<Ptr<Node>, FieldOrElementValue>>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorPhiMapValue = LazySynthThreeWayComparatorMapValueCompare<
    MapValueComparePhiMapValueVoid,
    i32,
    pair<i32, Ptr<PhiMapValue>>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorBlock = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareBlockVoid,
    i32,
    pair<i32, Ptr<Block>>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorContextScopeInfo = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareContextScopeInfoVoid,
    i32,
    pair<i32, ContextScopeInfo>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorInt32Constant = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareInt32ConstantVoid,
    i32,
    pair<i32, Ptr<Int32Constant>>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorSmiConstant = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareSmiConstantVoid,
    i32,
    pair<i32, Ptr<SmiConstant>>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorTaggedIndexConstant = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareTaggedIndexConstantVoid,
    i32,
    pair<i32, Ptr<TaggedIndexConstant>>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorPerContextData = LazySynthThreeWayComparatorMapValueCompare<
    MapValueComparePerContextDataVoid,
    i32,
    pair<i32, V8ConsoleMessageStoragePerContextData>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorV8InspectorSessionImpl = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareV8InspectorSessionImplVoid,
    i32,
    pair<i32, Ptr<V8InspectorSessionImpl>>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorProtocolPromiseHandler = LazySynthThreeWayComparatorMapValueCompare<
    __map_value_compare<isize, PairIsizeConst, LessVoid>,
    isize,
    PairIsizeConst,
    __lazy_synth_three_way_comparator<LessVoid, isize, isize>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorIntPtrConstant = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareIntPtrConstantVoid,
    isize,
    pair<isize, Ptr<IntPtrConstant>>,
    __lazy_synth_three_way_comparator<LessVoid, isize, isize>,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_4 = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompare4Void,
    array<usize, 4>,
    pair<array<usize, 4>, Label>,
    LazySynthThreeWayComparatorUsizeArray,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorString16F64 = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareString16VoidF64,
    pair<i32, String16>,
    pair<pair<i32, String16>, f64>,
    utility::LazySynthThreeWayComparatorI32Pair,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorString16I32 = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareString16VoidI32,
    pair<i32, String16>,
    pair<pair<i32, String16>, i32>,
    utility::LazySynthThreeWayComparatorI32Pair,
>;

pub type LazySynthThreeWayComparatorIsize = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareIsizeVoid,
    pair<isize, isize>,
    pair<pair<isize, isize>, i32>,
    utility::LazySynthThreeWayComparatorIsize,
>;

#[cfg(feature = "shell")]
pub type LazySynthThreeWayComparatorModuleTypeStringModule = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareModuleTypeStringModule,
    pair<string, ModuleType>,
    PairStringPairConstModule,
    LazySynthThreeWayComparatorStringString,
>;

#[cfg(feature = "shell")]
pub type LazySynthThreeWayComparatorModuleTypeVoidModule = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareModuleTypeVoidModule,
    pair<string, ModuleType>,
    PairStringPairConstModule,
    LazySynthThreeWayComparatorStringVoidModuleType,
>;

#[cfg(feature = "shell")]
pub type LazySynthThreeWayComparatorModuleTypeStringObject = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareModuleTypeStringObject,
    pair<string, ModuleType>,
    PairStringPairConstObject,
    LazySynthThreeWayComparatorStringString,
>;

#[cfg(feature = "shell")]
pub type LazySynthThreeWayComparatorModuleTypeVoidObject = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareModuleTypeVoidObject,
    pair<string, ModuleType>,
    PairStringPairConstObject,
    LazySynthThreeWayComparatorStringVoidModuleType,
>;

#[cfg(feature = "shell")]
pub type LazySynthThreeWayComparatorScriptType = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareScriptTypeVoid,
    pair<string, ScriptType>,
    PairStringPairConstCachedData,
    LazySynthThreeWayComparatorStringVoidScriptType,
>;

pub type LazySynthThreeWayComparatorUsizeUsizePairBool = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareUsizeVoidUsizePair,
    pair<usize, usize>,
    pair<pair<usize, usize>, bool>,
    LazySynthThreeWayComparatorUsizePair,
>;

pub type LazySynthThreeWayComparatorUsizeUsizePairU32 = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareUsizeVoidUsizePair_2,
    pair<usize, usize>,
    pair<pair<usize, usize>, u32>,
    LazySynthThreeWayComparatorUsizePair,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorUsizeUsizePairLabel = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareUsizeVoidUsizePair_3,
    pair<usize, usize>,
    pair<pair<usize, usize>, Label>,
    LazySynthThreeWayComparatorUsizePair,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorUsizeNodeBranchCondition = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareUsizeVoidNode,
    pair<Ptr<Node>, usize>,
    pair<pair<Ptr<Node>, usize>, BranchCondition>,
    LazySynthThreeWayComparatorNode,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorUsizeNodeNodeWithType = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareUsizeVoidNode_2,
    pair<Ptr<Node>, usize>,
    pair<pair<Ptr<Node>, usize>, NodeWithType>,
    LazySynthThreeWayComparatorNode,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorInstructionOperand = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareInstructionOperand,
    pair<Ptr<ParallelMove>, InstructionOperand>,
    pair<pair<Ptr<ParallelMove>, InstructionOperand>, InstructionOperand>,
    __lazy_synth_three_way_comparator_2<DelayedInsertionMapCompare, pair<Ptr<ParallelMove>, InstructionOperand>>,
>;

#[cfg(feature = "shell")]
pub type LazySynthThreeWayComparatorWorker = LazySynthThreeWayComparatorMapValueCompare<
    __map_value_compare<shared_ptr<Worker>, PairWorkerConst, LessVoid>,
    shared_ptr<Worker>,
    PairWorkerConst,
    utility::LazySynthThreeWayComparatorWorker,
>;

#[cfg(feature = "cctest")]
pub type LazySynthThreeWayComparatorCcTestStr = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsCcTestVoid,
    Ptr<i8>,
    pair<string, Ptr<CcTest>>,
    __lazy_synth_three_way_comparator<LessVoid, Ptr<i8>, string>,
>;

#[cfg(feature = "cctest")]
pub type LazySynthThreeWayComparatorI8CharTraitsCcTest = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsCcTestVoid,
    string,
    pair<string, Ptr<CcTest>>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

#[cfg(feature = "benchmarks")]
pub type LazySynthThreeWayComparatorI8CharTraitsCounterStat = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsCounterStatVoid,
    string,
    pair<string, CounterStat>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorI8CharTraitsValue = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsValueVoid,
    string,
    pair<string, Value>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

#[cfg(feature = "benchmarks")]
pub type LazySynthThreeWayComparatorCounterI8 = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsCounterVoid,
    [i8; 17],
    pair<string, Counter>,
    __lazy_synth_three_way_comparator<LessVoid, [i8; 17], string>,
>;

#[cfg(feature = "benchmarks")]
pub type LazySynthThreeWayComparatorI8CharTraitsCounter = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsCounterVoid,
    string,
    pair<string, Counter>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorI8CharTraitsJsonObject = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsJsonObjectVoid,
    string,
    pair<string, Ptr<JsonObject>>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorI8CharTraitsAggregateType = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsAggregateTypeVoid,
    string,
    pair<string, Ptr<AggregateType>>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorI8CharTraitsClassTypeString = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsClassTypeString,
    string,
    pair<string, Ptr<ClassType>>,
    __lazy_synth_three_way_comparator<less<string>, string, string>,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorI8CharTraitsClassTypeVoid = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsClassTypeVoid,
    string,
    pair<string, Ptr<ClassType>>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

pub type LazySynthThreeWayComparatorI32Str = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsI32Void,
    Ptr<i8>,
    pair<string, i32>,
    __lazy_synth_three_way_comparator<LessVoid, Ptr<i8>, string>,
>;

pub type LazySynthThreeWayComparatorI8CharTraitsI32 = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsI32Void,
    string,
    pair<string, i32>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

#[cfg(feature = "redline")]
pub type LazySynthThreeWayComparatorI8CharTraitsSelectorRegistryEntry = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsSelectorRegistryEntryVoid,
    string,
    pair<string, SelectorRegistryEntry<Program>>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

#[cfg(feature = "redline")]
pub type LazySynthThreeWayComparatorI8CharTraitsSelectorRegistryEntry_2 = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsSelectorRegistryEntryVoid_2,
    string,
    pair<string, SelectorRegistryEntry<Generator>>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

#[cfg(feature = "redline")]
pub type LazySynthThreeWayComparatorI8CharTraitsSelectorRegistryEntry_3 = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsSelectorRegistryEntryVoid_3,
    string,
    pair<string, SelectorRegistryEntry<Mutator>>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

pub type LazySynthThreeWayComparatorI8CharTraitsStringMapUsize = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsStringMapUsize,
    string,
    pair<string, MapUsizeString>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorI8CharTraitsStringMapSourcePosition = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsStringMapSourcePosition,
    string,
    pair<string, MapSourcePosition>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

pub type LazySynthThreeWayComparatorI8CharTraitsUsizePair = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsUsizePairVoid,
    string,
    pair<string, pair<usize, usize>>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorI8CharTraitsAnnotationParameter = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsAnnotationParameterVoid,
    string,
    pair<string, pair<AnnotationParameter, SourcePosition>>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

pub type LazySynthThreeWayComparatorStringBasicStringI8 = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsStringConst,
    [i8; 3],
    pair<string, string>,
    __lazy_synth_three_way_comparator<LessVoid, [i8; 3], string>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI8CharTraitsCalendar = LazySynthThreeWayComparatorMapValueCompare<
    __map_value_compare<string, PairStringBasicStringCalendar, LessVoid>,
    string,
    PairStringBasicStringCalendar,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI8CharTraitsDateTimePatternGenerator = LazySynthThreeWayComparatorMapValueCompare<
    __map_value_compare<string, PairStringBasicStringDateTimePatternGenerator, LessVoid>,
    string,
    PairStringBasicStringDateTimePatternGenerator,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI8CharTraitsSimpleDateFormat = LazySynthThreeWayComparatorMapValueCompare<
    __map_value_compare<string, PairStringBasicStringSimpleDateFormat, LessVoid>,
    string,
    PairStringBasicStringSimpleDateFormat,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

pub type LazySynthThreeWayComparatorI32VectorUniquePtrStr = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsI32VectorVoid,
    Ptr<i8>,
    pair<string, UniquePtrI32VectorDefaultDelete>,
    __lazy_synth_three_way_comparator<LessVoid, Ptr<i8>, string>,
>;

pub type LazySynthThreeWayComparatorI8CharTraitsI32Vector = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsI32VectorVoid,
    string,
    pair<string, UniquePtrI32VectorDefaultDelete>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

pub type LazySynthThreeWayComparatorI8CharTraitsSyncPointState = LazySynthThreeWayComparatorMapValueCompare<
    __map_value_compare<string, PairStringBasicStringSyncPointState, LessVoid>,
    string,
    PairStringBasicStringSyncPointState,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

pub type LazySynthThreeWayComparatorI8CharTraitsVoidSyncPointState = LazySynthThreeWayComparatorMapValueCompare<
    __map_value_compare<string, PairStringBasicStringSyncPointState, LessVoid>,
    string_view,
    PairStringBasicStringSyncPointState,
    __lazy_synth_three_way_comparator<LessVoid, string_view, string>,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorI8CharTraitsGcHistogram = LazySynthThreeWayComparatorMapValueCompare<
    __map_value_compare<string, PairStringBasicStringGcHistogram, LessVoid>,
    string,
    PairStringBasicStringGcHistogram,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorI8CharTraitsExternMacro = LazySynthThreeWayComparatorMapValueCompare<
    __map_value_compare<string, PairStringBasicStringExternMacro, LessVoid>,
    string,
    PairStringBasicStringExternMacro,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

#[cfg(feature = "redline")]
pub type LazySynthThreeWayComparatorI8CharTraitsHit = LazySynthThreeWayComparatorMapValueCompare<
    __map_value_compare<string, PairStringBasicStringHit, LessVoid>,
    string,
    PairStringBasicStringHit,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

#[cfg(feature = "testing")]
pub type LazySynthThreeWayComparatorI8CharTraitsTypeParameterizedTestSuiteInfo =
    LazySynthThreeWayComparatorMapValueCompare<
        MapValueCompareI8CharTraitsTypeParameterizedTestSuiteInfoVoid,
        string,
        pair<string, TypeParameterizedTestSuiteInfo>,
        __lazy_synth_three_way_comparator<LessVoid, string, string>,
    >;

pub type LazySynthThreeWayComparatorI8CharTraitsUsize = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsUsizeVoid,
    string,
    pair<string, usize>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorI8CharTraitsExportSnapshot = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsExportSnapshotVoid,
    string,
    pair<string, ExportSnapshot>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorModuleI8 = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsModuleVoid,
    [i8; 9],
    pair<string, Global<Module>>,
    __lazy_synth_three_way_comparator<LessVoid, [i8; 9], string>,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorI8CharTraitsModule = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsModuleVoid,
    string,
    pair<string, Global<Module>>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

pub type LazySynthThreeWayComparatorI8CharTraitsTimeTicks = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsTimeTicksVoid,
    string,
    pair<string, TimeTicks>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI8CharTraitsOrderedStats = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsOrderedStatsVoid,
    string,
    pair<string, OrderedStats>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI8CharTraitsPhaseStats = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsPhaseStatsVoid,
    string,
    pair<string, PhaseStats>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

#[cfg(feature = "cctest")]
pub type LazySynthThreeWayComparatorI8CharTraitsSymbolInfo = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsSymbolInfoVoid,
    string,
    pair<string, SymbolInfo>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorI8CharTraitsCapturedOperation = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsCapturedOperationVoid,
    string,
    pair<string, CapturedOperation>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorI8CharTraitsBitFieldStructDeclaration = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsBitFieldStructDeclarationVoid,
    string,
    pair<string, Ptr<BitFieldStructDeclaration>>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorI8CharTraitsLocalValue = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsLocalValueVoid,
    string,
    pair<string, LocalValue>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorI8CharTraitsSourceId = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsSourceIdVoid,
    string,
    pair<string, SourceId>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorI8CharTraitsSourcePosition = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsSourcePositionVoid,
    string,
    pair<string, SourcePosition>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorI8CharTraitsSymbol = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsSymbolVoid,
    string,
    pair<string, Symbol>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorI8CharTraitsVisitResult = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsVisitResultVoid,
    string,
    pair<string, VisitResult>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorI8CharTraitsJsonValueString = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsJsonValueString,
    string,
    pair<string, JsonValue>,
    __lazy_synth_three_way_comparator<less<string>, string, string>,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorJsonValueI8 = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsJsonValueVoid,
    [i8; 10],
    pair<string, JsonValue>,
    __lazy_synth_three_way_comparator<LessVoid, [i8; 10], string>,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorJsonValueI8_2 = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsJsonValueVoid,
    [i8; 19],
    pair<string, JsonValue>,
    __lazy_synth_three_way_comparator<LessVoid, [i8; 19], string>,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorJsonValueI8_3 = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsJsonValueVoid,
    [i8; 23],
    pair<string, JsonValue>,
    __lazy_synth_three_way_comparator<LessVoid, [i8; 23], string>,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorJsonValueI8_4 = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsJsonValueVoid,
    [i8; 3],
    pair<string, JsonValue>,
    __lazy_synth_three_way_comparator<LessVoid, [i8; 3], string>,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorJsonValueI8_5 = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsJsonValueVoid,
    [i8; 4],
    pair<string, JsonValue>,
    __lazy_synth_three_way_comparator<LessVoid, [i8; 4], string>,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorJsonValueI8_6 = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsJsonValueVoid,
    [i8; 5],
    pair<string, JsonValue>,
    __lazy_synth_three_way_comparator<LessVoid, [i8; 5], string>,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorJsonValueI8_7 = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsJsonValueVoid,
    [i8; 6],
    pair<string, JsonValue>,
    __lazy_synth_three_way_comparator<LessVoid, [i8; 6], string>,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorJsonValueI8_8 = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsJsonValueVoid,
    [i8; 7],
    pair<string, JsonValue>,
    __lazy_synth_three_way_comparator<LessVoid, [i8; 7], string>,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorJsonValueI8_9 = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsJsonValueVoid,
    [i8; 8],
    pair<string, JsonValue>,
    __lazy_synth_three_way_comparator<LessVoid, [i8; 8], string>,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorJsonValueI8_10 = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsJsonValueVoid,
    [i8; 9],
    pair<string, JsonValue>,
    __lazy_synth_three_way_comparator<LessVoid, [i8; 9], string>,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorI8CharTraitsJsonValueVoid = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsJsonValueVoid,
    string,
    pair<string, JsonValue>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorI8CharTraitsCanonicalTypeIndex = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsCanonicalTypeIndexVoid,
    string,
    pair<string, CanonicalTypeIndex>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

pub type LazySynthThreeWayComparatorI8CharTraitsI8 = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsVoid,
    string_view,
    pair<string_view, i32>,
    __lazy_synth_three_way_comparator<LessVoid, string_view, string_view>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI32SlotKind = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI32VoidSlotKind,
    tuple<SlotKind, i32, Ptr<rt::c_void>>,
    PairSlotKindConst,
    LazySynthThreeWayComparatorSlotKind,
>;

#[cfg(feature = "testing")]
pub type LazySynthThreeWayComparatorU16 = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareU16Void,
    vector<u16, allocator<u16>>,
    PairU16Const,
    utility::LazySynthThreeWayComparatorU16,
>;

pub type LazySynthThreeWayComparatorU8 = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareU8Void,
    u8,
    pair<u8, u8>,
    __lazy_synth_three_way_comparator<LessVoid, u8, u8>,
>;

pub type LazySynthThreeWayComparatorBoolU32 = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareBoolVoidU32,
    u32,
    pair<u32, bool>,
    __lazy_synth_three_way_comparator<LessVoid, u32, u32>,
>;

pub type LazySynthThreeWayComparatorI32U32 = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI32VoidU32,
    u32,
    pair<u32, i32>,
    __lazy_synth_three_way_comparator<LessVoid, u32, u32>,
>;

#[cfg(feature = "mksnapshot")]
pub type LazySynthThreeWayComparatorRootIndex = LazySynthThreeWayComparatorMapValueCompare<
    __map_value_compare<u32, PairU32ConstRootIndex, LessVoid>,
    u32,
    PairU32ConstRootIndex,
    __lazy_synth_three_way_comparator<LessVoid, u32, u32>,
>;

pub type LazySynthThreeWayComparatorStringBasicStringU32 = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareStringVoidU32,
    u32,
    pair<u32, string>,
    __lazy_synth_three_way_comparator<LessVoid, u32, u32>,
>;

pub type LazySynthThreeWayComparatorU32PairU32 = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareU32PairVoidU8,
    u32,
    pair<u32, VectorU32PairU8>,
    __lazy_synth_three_way_comparator<LessVoid, u32, u32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorU32PairCallTarget = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareU32PairVoidCallTargetVector,
    u32,
    pair<u32, VectorU32PairCallTargetVector>,
    __lazy_synth_three_way_comparator<LessVoid, u32, u32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI8UniqueArray = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8UniqueArrayVoid,
    u32,
    pair<u32, VectorI8UniqueArray>,
    __lazy_synth_three_way_comparator<LessVoid, u32, u32>,
>;

pub type LazySynthThreeWayComparatorU32U32U32 = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareU32U32,
    u32,
    pair<u32, u32>,
    __lazy_synth_three_way_comparator<less<u32>, u32, u32>,
>;

pub type LazySynthThreeWayComparatorU32U32Void = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareU32VoidU32,
    u32,
    pair<u32, u32>,
    __lazy_synth_three_way_comparator<LessVoid, u32, u32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorInliningTree = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareInliningTreeVoid,
    u32,
    pair<u32, Vector<Ptr<InliningTree>>>,
    __lazy_synth_three_way_comparator<LessVoid, u32, u32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNodeObservation = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareNodeObservationVoid,
    u32,
    pair<u32, Ptr<NodeObservation>>,
    __lazy_synth_three_way_comparator<LessVoid, u32, u32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNodePersistentMapU32 = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareNodePersistentMapVoidU32,
    u32,
    pair<u32, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>,
    __lazy_synth_three_way_comparator<LessVoid, u32, u32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorUint32Constant = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareUint32ConstantVoid,
    u32,
    pair<u32, Ptr<Uint32Constant>>,
    __lazy_synth_three_way_comparator<LessVoid, u32, u32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorMovableLabel = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareMovableLabelVoid,
    u32,
    pair<u32, MovableLabel>,
    __lazy_synth_three_way_comparator<LessVoid, u32, u32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNameMap = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareNameMapVoid,
    u32,
    pair<u32, NameMap>,
    __lazy_synth_three_way_comparator<LessVoid, u32, u32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorCompilationPriority = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareCompilationPriorityVoid,
    u32,
    pair<u32, CompilationPriority>,
    __lazy_synth_three_way_comparator<LessVoid, u32, u32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorWireBytesRef = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareWireBytesRefVoid,
    u32,
    pair<u32, WireBytesRef>,
    __lazy_synth_three_way_comparator<LessVoid, u32, u32>,
>;

pub type LazySynthThreeWayComparatorBoolUsize = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareBoolVoidUsize,
    usize,
    pair<usize, bool>,
    __lazy_synth_three_way_comparator<LessVoid, usize, usize>,
>;

pub type LazySynthThreeWayComparatorI32Usize = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI32VoidUsize,
    usize,
    pair<usize, i32>,
    __lazy_synth_three_way_comparator<LessVoid, usize, usize>,
>;

#[cfg(feature = "redline")]
pub type LazySynthThreeWayComparatorSignatureInfo = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareSignatureInfoVoid,
    usize,
    pair<usize, SignatureInfo>,
    __lazy_synth_three_way_comparator<LessVoid, usize, usize>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorUsizePairUsize = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareUsizePairUsize,
    usize,
    pair<usize, pair<usize, Ptr<NativeModule>>>,
    __lazy_synth_three_way_comparator<less<usize>, usize, usize>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorUsizePairVoid = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareUsizePairVoid,
    usize,
    pair<usize, pair<usize, Ptr<NativeModule>>>,
    __lazy_synth_three_way_comparator<LessVoid, usize, usize>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorAllocationNode = LazySynthThreeWayComparatorMapValueCompare<
    __map_value_compare<usize, PairUsizeConstAllocationNode, LessVoid>,
    usize,
    PairUsizeConstAllocationNode,
    __lazy_synth_three_way_comparator<LessVoid, usize, usize>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorWasmCodeUniquePtrUsize = LazySynthThreeWayComparatorMapValueCompare<
    __map_value_compare<usize, PairUsizeConstWasmCode, less<usize>>,
    usize,
    PairUsizeConstWasmCode,
    __lazy_synth_three_way_comparator<less<usize>, usize, usize>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorWasmCodeUniquePtrVoid = LazySynthThreeWayComparatorMapValueCompare<
    __map_value_compare<usize, PairUsizeConstWasmCode, LessVoid>,
    usize,
    PairUsizeConstWasmCode,
    __lazy_synth_three_way_comparator<LessVoid, usize, usize>,
>;

pub type LazySynthThreeWayComparatorUsizeVector = LazySynthThreeWayComparatorMapValueCompare<
    __map_value_compare<usize, PairUsizeConstUsize, LessVoid>,
    usize,
    PairUsizeConstUsize,
    __lazy_synth_three_way_comparator<LessVoid, usize, usize>,
>;

pub type LazySynthThreeWayComparatorU32Usize = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareU32VoidUsize,
    usize,
    pair<usize, u32>,
    __lazy_synth_three_way_comparator<LessVoid, usize, usize>,
>;

pub type LazySynthThreeWayComparatorUsizeUsizeUsize = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareUsizeUsizeLess,
    usize,
    pair<usize, usize>,
    __lazy_synth_three_way_comparator<less<usize>, usize, usize>,
>;

pub type LazySynthThreeWayComparatorUsizeUsizeVoid = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareUsizeVoidUsize,
    usize,
    pair<usize, usize>,
    __lazy_synth_three_way_comparator<LessVoid, usize, usize>,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorUsizeMoveOnlyType = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareUsizeMoveOnlyTypeVoid,
    usize,
    pair<usize, MoveOnlyType<usize>>,
    __lazy_synth_three_way_comparator<LessVoid, usize, usize>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorRangeStackUsize = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareRangeStackUsize,
    usize,
    pair<usize, RangeStack>,
    __lazy_synth_three_way_comparator<less<usize>, usize, usize>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorRangeStackVoid = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareRangeStackVoid,
    usize,
    pair<usize, RangeStack>,
    __lazy_synth_three_way_comparator<LessVoid, usize, usize>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorCodeEntryMapInfo = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareCodeEntryMapInfo,
    usize,
    pair<usize, CodeEntryMapInfo>,
    __lazy_synth_three_way_comparator<less<usize>, usize, usize>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorJitAllocationUsize = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareJitAllocationUsize,
    usize,
    pair<usize, JitAllocation>,
    __lazy_synth_three_way_comparator<less<usize>, usize, usize>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorJitAllocationVoid = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareJitAllocationVoid,
    usize,
    pair<usize, JitAllocation>,
    __lazy_synth_three_way_comparator<LessVoid, usize, usize>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorJitPageUsize = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareJitPageUsize,
    usize,
    pair<usize, Ptr<JitPage>>,
    __lazy_synth_three_way_comparator<less<usize>, usize, usize>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorJitPageVoid = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareJitPageVoid,
    usize,
    pair<usize, Ptr<JitPage>>,
    __lazy_synth_three_way_comparator<LessVoid, usize, usize>,
>;

pub type LazySynthThreeWayComparatorWasmCodePointer = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareWasmCodePointerVoid,
    usize,
    pair<usize, WasmCodePointer>,
    __lazy_synth_three_way_comparator<LessVoid, usize, usize>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorFloat64Constant = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareFloat64ConstantVoid,
    usize,
    pair<usize, Ptr<Float64Constant>>,
    __lazy_synth_three_way_comparator<LessVoid, usize, usize>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorHeapConstantUsize = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareHeapConstantVoidUsize,
    usize,
    pair<usize, Ptr<HeapConstant>>,
    __lazy_synth_three_way_comparator<LessVoid, usize, usize>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorHoleyFloat64Constant = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareHoleyFloat64ConstantVoid,
    usize,
    pair<usize, Ptr<HoleyFloat64Constant>>,
    __lazy_synth_three_way_comparator<LessVoid, usize, usize>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorWasmCodePtrUsize = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareWasmCodeUsize,
    usize,
    pair<usize, Ptr<WasmCode>>,
    __lazy_synth_three_way_comparator<less<usize>, usize, usize>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorWasmCodePtrVoid = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareWasmCodeVoid,
    usize,
    pair<usize, Ptr<WasmCode>>,
    __lazy_synth_three_way_comparator<LessVoid, usize, usize>,
>;

#[cfg(feature = "shell")]
pub type LazySynthThreeWayComparatorFunction = LazySynthThreeWayComparatorMapValueCompare<
    __map_value_compare<Ptr<Isolate>, PairIsolateConstFunction, LessVoid>,
    Ptr<Isolate>,
    PairIsolateConstFunction,
    __lazy_synth_three_way_comparator_2<LessVoid, Ptr<Isolate>>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorDefaultForegroundTaskRunner = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareDefaultForegroundTaskRunnerVoid,
    Ptr<Isolate>,
    pair<Ptr<Isolate>, shared_ptr<DefaultForegroundTaskRunner>>,
    __lazy_synth_three_way_comparator_2<LessVoid, Ptr<Isolate>>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorWasmCompileControls = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareWasmCompileControlsVoid,
    Ptr<Isolate>,
    pair<Ptr<Isolate>, WasmCompileControls>,
    __lazy_synth_three_way_comparator_2<LessVoid, Ptr<Isolate>>,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorI32UseCounterFeature = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI32VoidUseCounterFeature,
    UseCounterFeature,
    pair<UseCounterFeature, i32>,
    __lazy_synth_three_way_comparator_2<LessVoid, UseCounterFeature>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorU32Vector = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareU32Vector,
    Vector<u32>,
    pair<Vector<u32>, Ptr<Tree>>,
    __lazy_synth_three_way_comparator_2<CharacterClassStringLess, Vector<u32>>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorHeadAndTailIsolate = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareHeadAndTailVoidLessIsolate,
    Ptr<isolate::Isolate>,
    pair<Ptr<isolate::Isolate>, HeadAndTail>,
    __lazy_synth_three_way_comparator_2<LessVoid, Ptr<isolate::Isolate>>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI32Vector = LazySynthThreeWayComparatorMapValueCompare<
    __map_value_compare<Ptr<Label>, PairLabelConst, LessVoid>,
    Ptr<Label>,
    PairLabelConst,
    __lazy_synth_three_way_comparator_2<LessVoid, Ptr<Label>>,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorI32MachineRepresentation = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI32VoidMachineRepresentation,
    MachineRepresentation,
    pair<MachineRepresentation, i32>,
    __lazy_synth_three_way_comparator_2<LessVoid, MachineRepresentation>,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorAllocatedOperandVector = LazySynthThreeWayComparatorMapValueCompare<
    __map_value_compare<MachineRepresentation, PairMachineRepresentationConstAllocatedOperand, LessVoid>,
    MachineRepresentation,
    PairMachineRepresentationConstAllocatedOperand,
    __lazy_synth_three_way_comparator_2<LessVoid, MachineRepresentation>,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorConstantOperand = LazySynthThreeWayComparatorMapValueCompare<
    __map_value_compare<MachineRepresentation, PairMachineRepresentationConstConstantOperand, LessVoid>,
    MachineRepresentation,
    PairMachineRepresentationConstConstantOperand,
    __lazy_synth_three_way_comparator_2<LessVoid, MachineRepresentation>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorRootConstant = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareRootConstantVoid,
    RootIndex,
    pair<RootIndex, Ptr<RootConstant>>,
    __lazy_synth_three_way_comparator_2<LessVoid, RootIndex>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorSmi = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareSmiVoid,
    TaggedSmi,
    pair<TaggedSmi, u32>,
    __lazy_synth_three_way_comparator_2<LessVoid, TaggedSmi>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorUsizeZone = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareUsizeVoidZone,
    Ptr<Zone>,
    pair<Ptr<Zone>, usize>,
    __lazy_synth_three_way_comparator_2<LessVoid, Ptr<Zone>>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorAstNodeSourceRanges = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareAstNodeSourceRangesVoid,
    Ptr<ZoneObject>,
    pair<Ptr<ZoneObject>, Ptr<AstNodeSourceRanges>>,
    __lazy_synth_three_way_comparator_2<LessVoid, Ptr<ZoneObject>>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorMigrateMovesDummy = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareMigrateMovesDummyVoid,
    MoveKey,
    pair<MoveKey, MigrateMovesDummy>,
    __lazy_synth_three_way_comparator_2<LessVoid, MoveKey>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorUsizeMoveKey = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareUsizeVoidMoveKey,
    MoveKey,
    pair<MoveKey, usize>,
    __lazy_synth_three_way_comparator_2<LessVoid, MoveKey>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNodeBasicBlock = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareNodeVoidBasicBlock,
    Ptr<BasicBlock>,
    pair<Ptr<BasicBlock>, Ptr<Node>>,
    __lazy_synth_three_way_comparator_2<LessVoid, Ptr<BasicBlock>>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNodeVector = LazySynthThreeWayComparatorMapValueCompare<
    __map_value_compare<Ptr<CodeAssemblerVariableImpl>, PairCodeAssemblerVariableImplConst, ImplComparator>,
    Ptr<CodeAssemblerVariableImpl>,
    PairCodeAssemblerVariableImplConst,
    __lazy_synth_three_way_comparator_2<ImplComparator, Ptr<CodeAssemblerVariableImpl>>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNodeCodeAssemblerVariableImpl = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareNodeImplComparator,
    Ptr<CodeAssemblerVariableImpl>,
    pair<Ptr<CodeAssemblerVariableImpl>, Ptr<Node>>,
    __lazy_synth_three_way_comparator_2<ImplComparator, Ptr<CodeAssemblerVariableImpl>>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorHeapConstantHeapObjectRef = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareHeapConstantVoidHeapObjectRef,
    HeapObjectRef,
    pair<HeapObjectRef, Ptr<HeapConstant>>,
    __lazy_synth_three_way_comparator_2<LessVoid, HeapObjectRef>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorTrustedConstant = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareTrustedConstantVoid,
    HeapObjectRef,
    pair<HeapObjectRef, Ptr<TrustedConstant>>,
    __lazy_synth_three_way_comparator_2<LessVoid, HeapObjectRef>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorUsePosition = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareUsePositionVoid,
    Ptr<InstructionOperand>,
    pair<Ptr<InstructionOperand>, Ptr<UsePosition>>,
    __lazy_synth_three_way_comparator_2<LessVoid, Ptr<InstructionOperand>>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI32InstructionOperand = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI32OperandAsKeyLess,
    InstructionOperand,
    pair<InstructionOperand, i32>,
    __lazy_synth_three_way_comparator_2<OperandAsKeyLess, InstructionOperand>,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorMachineRepresentation = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareMachineRepresentation,
    InstructionOperand,
    pair<InstructionOperand, MachineRepresentation>,
    __lazy_synth_three_way_comparator_2<CompareOperandModuloType, InstructionOperand>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorAssessment = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareAssessment,
    InstructionOperand,
    pair<InstructionOperand, Ptr<Assessment>>,
    __lazy_synth_three_way_comparator_2<OperandAsKeyLess, InstructionOperand>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorMapRefZoneVector = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareMapRefZoneVectorVoid,
    MapRef,
    pair<MapRef, ZoneVector<MapRef>>,
    __lazy_synth_three_way_comparator_2<LessVoid, MapRef>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorMapRefZoneCompactSet = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareMapRefZoneCompactSetVoid,
    Ptr<Node>,
    pair<Ptr<Node>, ZoneCompactSet<MapRef>>,
    __lazy_synth_three_way_comparator_2<LessVoid, Ptr<Node>>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNodeVector_2 = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareNodeVectorVoid,
    Ptr<Node>,
    pair<Ptr<Node>, NodeVector>,
    __lazy_synth_three_way_comparator_2<LessVoid, Ptr<Node>>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorFieldInfo = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareFieldInfoVoid,
    Ptr<Node>,
    pair<Ptr<Node>, CsaLoadEliminationFieldInfo>,
    __lazy_synth_three_way_comparator_2<LessVoid, Ptr<Node>>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorFieldInfo_2 = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareFieldInfoVoid_2,
    Ptr<Node>,
    pair<Ptr<Node>, LoadEliminationFieldInfo>,
    __lazy_synth_three_way_comparator_2<LessVoid, Ptr<Node>>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNodePersistentMapNodeFieldInfo = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareNodePersistentMapVoidNode,
    Ptr<Node>,
    pair<Ptr<Node>, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>,
    __lazy_synth_three_way_comparator_2<LessVoid, Ptr<Node>>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNodePersistentMapNodeFieldOrElementValue =
    LazySynthThreeWayComparatorMapValueCompare<
        MapValueCompareNodePersistentMapVoidNode_2,
        Ptr<Node>,
        pair<Ptr<Node>, PersistentMap<Ptr<Node>, FieldOrElementValue>>,
        __lazy_synth_three_way_comparator_2<LessVoid, Ptr<Node>>,
    >;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorFieldOrElementValue = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareFieldOrElementValueVoid,
    Ptr<Node>,
    pair<Ptr<Node>, FieldOrElementValue>,
    __lazy_synth_three_way_comparator_2<LessVoid, Ptr<Node>>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorBlockAssessments = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareBlockAssessmentsVoid,
    RpoNumber,
    pair<RpoNumber, Ptr<BlockAssessments>>,
    __lazy_synth_three_way_comparator_2<LessVoid, RpoNumber>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorDelayedAssessments = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareDelayedAssessmentsVoid,
    RpoNumber,
    pair<RpoNumber, Ptr<DelayedAssessments>>,
    __lazy_synth_three_way_comparator_2<LessVoid, RpoNumber>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorChooseOneOfTwoPredecessorStatesDummy = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareChooseOneOfTwoPredecessorStatesDummyVoid,
    Ptr<TopLevelLiveRange>,
    pair<Ptr<TopLevelLiveRange>, ChooseOneOfTwoPredecessorStatesDummy>,
    __lazy_synth_three_way_comparator_2<LessVoid, Ptr<TopLevelLiveRange>>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorComputeStateFromManyPredecessorsVote = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareComputeStateFromManyPredecessorsVote,
    Ptr<TopLevelLiveRange>,
    pair<Ptr<TopLevelLiveRange>, ComputeStateFromManyPredecessorsVote>,
    __lazy_synth_three_way_comparator_2<TopLevelLiveRangeComparator, Ptr<TopLevelLiveRange>>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI32TopLevelLiveRange = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI32VoidTopLevelLiveRange,
    Ptr<TopLevelLiveRange>,
    pair<Ptr<TopLevelLiveRange>, i32>,
    __lazy_synth_three_way_comparator_2<LessVoid, Ptr<TopLevelLiveRange>>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorAllocatedOperandPtr = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareAllocatedOperandVoid,
    Ptr<TopLevelLiveRange>,
    pair<Ptr<TopLevelLiveRange>, Ptr<AllocatedOperand>>,
    __lazy_synth_three_way_comparator_2<LessVoid, Ptr<TopLevelLiveRange>>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNodeVariable = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareNodeVoidVariable,
    Variable,
    pair<Variable, Ptr<Node>>,
    __lazy_synth_three_way_comparator_2<LessVoid, Variable>,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorInterpreterStateKey = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareInterpreterStateKeyVoid,
    InterpreterStateKey,
    pair<InterpreterStateKey, InterpreterStateKey>,
    __lazy_synth_three_way_comparator_2<LessVoid, InterpreterStateKey>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorUsizeOpIndexOpIndex = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareUsizeOpIndex,
    OpIndex,
    pair<OpIndex, usize>,
    __lazy_synth_three_way_comparator_2<less<OpIndex>, OpIndex>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorUsizeOpIndexVoid = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareUsizeVoidOpIndex,
    OpIndex,
    pair<OpIndex, usize>,
    __lazy_synth_three_way_comparator_2<LessVoid, OpIndex>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorOpIndexMap = LazySynthThreeWayComparatorMapValueCompare<
    __map_value_compare<OpIndex, PairOpIndexConst, LessVoid>,
    OpIndex,
    PairOpIndexConst,
    __lazy_synth_three_way_comparator_2<LessVoid, OpIndex>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorOpIndex = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareOpIndexVoid,
    OpIndex,
    pair<OpIndex, OpIndex>,
    __lazy_synth_three_way_comparator_2<LessVoid, OpIndex>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorInlinedAllocation = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareInlinedAllocationVoid,
    Ptr<InlinedAllocation>,
    pair<Ptr<InlinedAllocation>, SmallZoneVector<Ptr<InlinedAllocation>, 2>>,
    __lazy_synth_three_way_comparator_2<LessVoid, Ptr<InlinedAllocation>>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorBoundsCheckInfo = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareBoundsCheckInfoVoid,
    Ptr<ValueNode>,
    pair<Ptr<ValueNode>, BoundsCheckInfo>,
    __lazy_synth_three_way_comparator_2<LessVoid, Ptr<ValueNode>>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorRange = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareRangeVoid,
    Ptr<ValueNode>,
    pair<Ptr<ValueNode>, Range>,
    __lazy_synth_three_way_comparator_2<LessVoid, Ptr<ValueNode>>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI32ZoneList = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI32ZoneList,
    Ptr<Capture>,
    pair<Ptr<Capture>, Ptr<ZoneList<i32>>>,
    __lazy_synth_three_way_comparator_2<CaptureNameLess<u8, { ParseMode::BuildAST as i32 }>, Ptr<Capture>>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI32ZoneList_2 = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI32ZoneList_2,
    Ptr<Capture>,
    pair<Ptr<Capture>, Ptr<ZoneList<i32>>>,
    __lazy_synth_three_way_comparator_2<CaptureNameLess<u8, { ParseMode::VerifySyntax as i32 }>, Ptr<Capture>>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI32ZoneList_3 = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI32ZoneList_3,
    Ptr<Capture>,
    pair<Ptr<Capture>, Ptr<ZoneList<i32>>>,
    __lazy_synth_three_way_comparator_2<CaptureNameLess<u16, { ParseMode::BuildAST as i32 }>, Ptr<Capture>>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI32ZoneList_4 = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI32ZoneList_4,
    Ptr<Capture>,
    pair<Ptr<Capture>, Ptr<ZoneList<i32>>>,
    __lazy_synth_three_way_comparator_2<CaptureNameLess<u16, { ParseMode::VerifySyntax as i32 }>, Ptr<Capture>>,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorInstanceTypeTree = LazySynthThreeWayComparatorMapValueCompare<
    __map_value_compare<Ptr<InstanceTypeTree>, PairInstanceTypeTree, CompareUnconstrainedTypes>,
    Ptr<InstanceTypeTree>,
    PairInstanceTypeTree,
    __lazy_synth_three_way_comparator_2<CompareUnconstrainedTypes, Ptr<InstanceTypeTree>>,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorStringBasicStringDefinitionLocation = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareStringVoidDefinitionLocation,
    DefinitionLocation,
    pair<DefinitionLocation, string>,
    __lazy_synth_three_way_comparator_2<LessVoid, DefinitionLocation>,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorSourceId = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareSourceIdVoid,
    SourceId,
    pair<SourceId, SetSourceId>,
    __lazy_synth_three_way_comparator_2<LessVoid, SourceId>,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorSourcePosition = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareSourcePositionVoid,
    SourceId,
    pair<SourceId, VectorSourcePosition>,
    __lazy_synth_three_way_comparator_2<LessVoid, SourceId>,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorDeclarable = LazySynthThreeWayComparatorMapValueCompare<
    __map_value_compare<SourceId, PairSourceIdConst, LessVoid>,
    SourceId,
    PairSourceIdConst,
    __lazy_synth_three_way_comparator_2<LessVoid, SourceId>,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorPerFileStreams = LazySynthThreeWayComparatorMapValueCompare<
    MapValueComparePerFileStreamsVoid,
    SourceId,
    pair<SourceId, PerFileStreams>,
    __lazy_synth_three_way_comparator_2<LessVoid, SourceId>,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorPublishDiagnosticsNotification = LazySynthThreeWayComparatorMapValueCompare<
    MapValueComparePublishDiagnosticsNotificationVoid,
    SourceId,
    pair<SourceId, PublishDiagnosticsNotification>,
    __lazy_synth_three_way_comparator_2<LessVoid, SourceId>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNativeModuleNativeModuleCacheKey = LazySynthThreeWayComparatorMapValueCompare<
    __map_value_compare<NativeModuleCacheKey, PairNativeModuleCacheKeyConst, less<NativeModuleCacheKey>>,
    NativeModuleCacheKey,
    PairNativeModuleCacheKeyConst,
    __lazy_synth_three_way_comparator_2<less<NativeModuleCacheKey>, NativeModuleCacheKey>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNativeModuleVoid = LazySynthThreeWayComparatorMapValueCompare<
    __map_value_compare<NativeModuleCacheKey, PairNativeModuleCacheKeyConst, LessVoid>,
    NativeModuleCacheKey,
    PairNativeModuleCacheKeyConst,
    __lazy_synth_three_way_comparator_2<LessVoid, NativeModuleCacheKey>,
>;

#[cfg(feature = "testing")]
pub type LazySynthThreeWayComparatorI32Map = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI32MapVoid,
    WasmOpcode,
    pair<WasmOpcode, MapU32I32Allocator>,
    __lazy_synth_three_way_comparator_2<LessVoid, WasmOpcode>,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorI8Array = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8ArrayVoid,
    ShuffleKey,
    pair<ShuffleKey, array<i8, 16>>,
    __lazy_synth_three_way_comparator_2<LessVoid, ShuffleKey>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorDisassemblyCollectorImpl = LazySynthThreeWayComparatorMapValueCompare<
    __map_value_compare<String16, PairString16ConstDisassemblyCollectorImpl, LessVoid>,
    String16,
    PairString16ConstDisassemblyCollectorImpl,
    __lazy_synth_three_way_comparator_2<LessVoid, String16>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorLocation = LazySynthThreeWayComparatorMapValueCompare<
    __map_value_compare<String16, PairString16ConstLocation, LessVoid>,
    String16,
    PairString16ConstLocation,
    __lazy_synth_three_way_comparator_2<LessVoid, String16>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorBreakpointInfo = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareBreakpointInfoVoid,
    String16,
    pair<String16, BreakpointInfo>,
    __lazy_synth_three_way_comparator_2<LessVoid, String16>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorHeadAndTailVoid = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareHeadAndTailVoidLessVoid,
    Ptr<rt::c_void>,
    pair<Ptr<rt::c_void>, HeadAndTail>,
    __lazy_synth_three_way_comparator_2<LessVoid, Ptr<rt::c_void>>,
>;

impl<_LHS: Copy, T: Copy, U: Copy>
    LazySynthThreeWayComparatorMapValueCompare<
        __map_value_compare<_LHS, pair<_LHS, T>, U>,
        _LHS,
        pair<_LHS, T>,
        __lazy_synth_three_way_comparator_2<U, _LHS>,
    >
{
    #[inline]
    pub unsafe fn new(__comp: Ptr<__map_value_compare<_LHS, pair<_LHS, T>, U>>) -> Self {
        Self { __comp: __lazy_synth_three_way_comparator_2::new(__comp.key_comp()), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn call(&self, __lhs: Ptr<_LHS>, __rhs: Ptr<pair<_LHS, T>>) -> __lazy_compare_result<U, _LHS> {
        self.__comp.call(__lhs, __rhs.first.p())
    }
}

impl<T: Copy, U: Copy, V: Copy, _LHS: Copy>
    LazySynthThreeWayComparatorMapValueCompare<
        __map_value_compare<T, pair<T, U>, V>,
        _LHS,
        pair<T, U>,
        __lazy_synth_three_way_comparator<V, _LHS, T>,
    >
{
    #[inline]
    pub unsafe fn new(__comp: Ptr<__map_value_compare<T, pair<T, U>, V>>) -> Self {
        Self { __comp: __lazy_synth_three_way_comparator::new(*__comp.key_comp()), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn call_3<W: Copy, X: Copy>(&self, __lhs: W, __rhs: Ptr<pair<T, U>>) -> __eager_compare_result
    where
        __default_three_way_comparator_2<_LHS, T>: utility::Call<W, Ptr<T>, X>,
    {
        __lazy_synth_three_way_comparator::<V, _LHS, T>::call::<_, _, __default_three_way_comparator_2<_LHS, T>, X>(
            __lhs,
            __rhs.first.p(),
        )
    }
}

impl<_LHS: Copy, T: Copy, U: Copy>
    LazySynthThreeWayComparatorMapValueCompare<
        __map_value_compare<_LHS, pair<_LHS, T>, U>,
        _LHS,
        pair<_LHS, T>,
        __lazy_synth_three_way_comparator<U, _LHS, _LHS>,
    >
{
    #[inline]
    pub unsafe fn call_2(&self, __lhs: _LHS, __rhs: pair<_LHS, T>) -> __eager_compare_result
    where
        __default_three_way_comparator<_LHS>: utility::Call<_LHS, _LHS, ()>,
    {
        __lazy_synth_three_way_comparator::<U, _LHS, _LHS>::call::<_, _, __default_three_way_comparator<_LHS>, ()>(
            __lhs,
            __rhs.first,
        )
    }

    #[inline]
    pub unsafe fn call<V: Copy>(&self, __lhs: _LHS, __rhs: Ptr<pair<_LHS, T>>) -> __eager_compare_result
    where
        V: utility::Call<_LHS, _LHS, ()>,
    {
        __lazy_synth_three_way_comparator::<U, _LHS, _LHS>::call::<_, _, V, ()>(__lhs, __rhs.first)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, U: Copy>
    LazySynthThreeWayComparatorMapValueCompare<
        __map_value_compare<string, pair<string, T>, U>,
        string,
        pair<string, T>,
        __lazy_synth_three_way_comparator<U, string, string>,
    >
{
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn call_string(&self, __lhs: Ptr<string>, __rhs: Ptr<pair<string, T>>) -> __eager_compare_result {
        __lazy_synth_three_way_comparator::<U, string, string>::call_string(__lhs, __rhs.first.p())
    }
}

#[cfg(feature = "torque_base")]
impl<const N: usize>
    LazySynthThreeWayComparatorMapValueCompare<
        MapValueCompareI8CharTraitsJsonValueVoid,
        [i8; N],
        pair<string, JsonValue>,
        __lazy_synth_three_way_comparator<LessVoid, [i8; N], string>,
    >
{
    #[inline]
    pub unsafe fn call_i8(&self, __lhs: Ptr<[i8; N]>, __rhs: Ptr<pair<string, JsonValue>>) -> __eager_compare_result {
        __lazy_synth_three_way_comparator::call_i8(__lhs, __rhs.first.p())
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy> CallString<Ptr<T>, U, V, Y>
    for LazySynthThreeWayComparatorMapValueCompare<
        __map_value_compare<U, pair<U, V>, W>,
        X,
        pair<U, V>,
        __lazy_synth_three_way_comparator<W, X, U>,
    >
where
    __default_three_way_comparator_2<X, U>: utility::Call<Ptr<T>, Ptr<U>, Y>,
{
    #[inline(always)]
    unsafe fn call(&self, __lhs: Ptr<T>, __rhs: Ptr<pair<U, V>>) -> __eager_compare_result {
        LazySynthThreeWayComparatorMapValueCompare::<
            __map_value_compare<U, pair<U, V>, W>,
            X,
            pair<U, V>,
            __lazy_synth_three_way_comparator<W, X, U>,
        >::call_3::<Ptr<T>, Y>(self, __lhs, __rhs)
    }
}

impl<T: Copy> CallString<string_view, string, T, ()>
    for LazySynthThreeWayComparatorMapValueCompare<
        __map_value_compare<string, pair<string, T>, LessVoid>,
        string_view,
        pair<string, T>,
        __lazy_synth_three_way_comparator<LessVoid, string_view, string>,
    >
{
    #[inline(always)]
    unsafe fn call(&self, __lhs: string_view, __rhs: Ptr<pair<string, T>>) -> __eager_compare_result {
        LazySynthThreeWayComparatorMapValueCompare::<
            __map_value_compare<string, pair<string, T>, LessVoid>,
            string_view,
            pair<string, T>,
            __lazy_synth_three_way_comparator<LessVoid, string_view, string>,
        >::call_3::<string_view, ()>(self, __lhs, __rhs)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> CallString<i32, i32, T, ()>
    for LazySynthThreeWayComparatorMapValueCompare<
        __map_value_compare<i32, pair<i32, T>, LessVoid>,
        i32,
        pair<i32, T>,
        __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
    >
{
    #[inline(always)]
    unsafe fn call(&self, __lhs: i32, __rhs: Ptr<pair<i32, T>>) -> __eager_compare_result {
        LazySynthThreeWayComparatorMapValueCompare::<
            __map_value_compare<i32, pair<i32, T>, LessVoid>,
            i32,
            pair<i32, T>,
            __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
        >::call::<__default_three_way_comparator<i32>>(self, __lhs, __rhs)
    }
}

impl<T: Copy, U: Copy, V: Copy> CallString<pair<T, U>, pair<T, U>, V, ()>
    for LazySynthThreeWayComparatorMapValueCompare<
        __map_value_compare<pair<T, U>, pair<pair<T, U>, V>, LessVoid>,
        pair<T, U>,
        pair<pair<T, U>, V>,
        __lazy_synth_three_way_comparator<LessVoid, pair<T, U>, pair<T, U>>,
    >
where
    Closure: CallVoid<T> + CallVoid<U>,
{
    #[inline(always)]
    unsafe fn call(&self, __lhs: pair<T, U>, __rhs: Ptr<pair<pair<T, U>, V>>) -> __eager_compare_result {
        LazySynthThreeWayComparatorMapValueCompare::<
            __map_value_compare<pair<T, U>, pair<pair<T, U>, V>, LessVoid>,
            pair<T, U>,
            pair<pair<T, U>, V>,
            __lazy_synth_three_way_comparator<LessVoid, pair<T, U>, pair<T, U>>,
        >::call::<__default_three_way_comparator_2<pair<T, U>, pair<T, U>>>(self, __lhs, __rhs)
    }
}

#[cfg(feature = "shell")]
rt::forward!(LazySynthThreeWayComparatorWorker as CallString<shared_ptr<Worker>, shared_ptr<Worker>, pair<Global<Context>, Global<Function>>, ()>: call(&self, __lhs: shared_ptr<Worker>, __rhs: Ptr<PairWorkerConst>) -> __eager_compare_result = Self::call::<__default_three_way_comparator_2<shared_ptr<Worker>, shared_ptr<Worker>>>);
rt::forward!(LazySynthThreeWayComparatorI8CharTraitsI8 as CallString<string_view, string_view, i32, ()>: call(&self, __lhs: string_view, __rhs: Ptr<pair<string_view, i32>>) -> __eager_compare_result = Self::call::<__default_three_way_comparator_2<string_view, string_view>>);

#[cfg(feature = "v8")]
impl<T: Copy> CallString<u32, u32, T, ()>
    for LazySynthThreeWayComparatorMapValueCompare<
        __map_value_compare<u32, pair<u32, T>, LessVoid>,
        u32,
        pair<u32, T>,
        __lazy_synth_three_way_comparator<LessVoid, u32, u32>,
    >
{
    #[inline(always)]
    unsafe fn call(&self, __lhs: u32, __rhs: Ptr<pair<u32, T>>) -> __eager_compare_result {
        LazySynthThreeWayComparatorMapValueCompare::<
            __map_value_compare<u32, pair<u32, T>, LessVoid>,
            u32,
            pair<u32, T>,
            __lazy_synth_three_way_comparator<LessVoid, u32, u32>,
        >::call::<__default_three_way_comparator<u32>>(self, __lhs, __rhs)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> CallString<usize, usize, T, ()>
    for LazySynthThreeWayComparatorMapValueCompare<
        __map_value_compare<usize, pair<usize, T>, U>,
        usize,
        pair<usize, T>,
        __lazy_synth_three_way_comparator<U, usize, usize>,
    >
{
    #[inline(always)]
    unsafe fn call(&self, __lhs: usize, __rhs: Ptr<pair<usize, T>>) -> __eager_compare_result {
        LazySynthThreeWayComparatorMapValueCompare::<
            __map_value_compare<usize, pair<usize, T>, U>,
            usize,
            pair<usize, T>,
            __lazy_synth_three_way_comparator<U, usize, usize>,
        >::call::<__default_three_way_comparator<usize>>(self, __lhs, __rhs)
    }
}

#[cfg(feature = "torque_base")]
impl<T: Copy, U: Copy> CallString_2<string, T>
    for LazySynthThreeWayComparatorMapValueCompare<
        __map_value_compare<string, pair<string, T>, U>,
        string,
        pair<string, T>,
        __lazy_synth_three_way_comparator<U, string, string>,
    >
{
    #[inline(always)]
    unsafe fn call(&self, __lhs: Ptr<string>, __rhs: Ptr<pair<string, T>>) -> __eager_compare_result {
        LazySynthThreeWayComparatorMapValueCompare::<
            __map_value_compare<string, pair<string, T>, U>,
            string,
            pair<string, T>,
            __lazy_synth_three_way_comparator<U, string, string>,
        >::call_string(self, __lhs, __rhs)
    }
}

#[cfg(feature = "torque_base")]
impl<const N: usize> CallString_2<[i8; N], JsonValue>
    for LazySynthThreeWayComparatorMapValueCompare<
        MapValueCompareI8CharTraitsJsonValueVoid,
        [i8; N],
        pair<string, JsonValue>,
        __lazy_synth_three_way_comparator<LessVoid, [i8; N], string>,
    >
{
    #[inline(always)]
    unsafe fn call(&self, __lhs: Ptr<[i8; N]>, __rhs: Ptr<pair<string, JsonValue>>) -> __eager_compare_result {
        LazySynthThreeWayComparatorMapValueCompare::<
            MapValueCompareI8CharTraitsJsonValueVoid,
            [i8; N],
            pair<string, JsonValue>,
            __lazy_synth_three_way_comparator<LessVoid, [i8; N], string>,
        >::call_i8(self, __lhs, __rhs)
    }
}

#[inline]
pub unsafe fn swap<_Key: Copy, T: Copy>(
    __x: Ptr<__map_value_compare<_Key, pair<_Key, T>, less<_Key>>>,
    __y: Ptr<__map_value_compare<_Key, pair<_Key, T>, less<_Key>>>,
) {
    __x.swap(__y);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator<_TreeIterator> {
    pub __i: _TreeIterator,
}

pub type MapIteratorStringConst =
    __map_iterator<__tree_iterator<__value_type<string, string>, Ptr<TreeNodeStringConst>>>;

#[cfg(feature = "v8")]
pub type MapIteratorMeasureUnit =
    __map_iterator<__tree_iterator<__value_type<string, MeasureUnit>, Ptr<TreeNodeMeasureUnit>>>;

#[cfg(feature = "v8")]
pub type MapIteratorPageMemoryRegion =
    __map_iterator<__tree_iterator<__value_type<Ptr<u8>, Ptr<PageMemoryRegion>>, Ptr<TreeNodePageMemoryRegion>>>;

#[cfg(feature = "v8")]
pub type MapIteratorSourceTextModuleDescriptorEntry = __map_iterator<
    __tree_iterator<
        __value_type<Ptr<AstRawString>, Ptr<SourceTextModuleDescriptorEntry>>,
        Ptr<TreeNodeSourceTextModuleDescriptorEntry>,
    >,
>;

pub type MapIteratorU8Ptr =
    __map_iterator<__tree_iterator<__value_type<Ptr<Ptr<rt::c_void>>, Ptr<u8>>, Ptr<TreeNodeU8Ptr>>>;

#[cfg(feature = "cctest")]
pub type MapIteratorCodeEventEntry =
    __map_iterator<__tree_iterator<__value_type<Ptr<rt::c_void>, CodeEventEntry>, Ptr<TreeNodeCodeEventEntry>>>;

#[cfg(feature = "testing")]
pub type MapIteratorMockObjectState =
    __map_iterator<__tree_iterator<__value_type<Ptr<rt::c_void>, MockObjectState>, Ptr<TreeNodeMockObjectState>>>;

pub type MapIteratorTask =
    __map_iterator<__tree_iterator<ValueTypeTask, Ptr<__tree_node<ValueTypeTask, PairF64Const>>>>;

pub type MapIteratorU32F64 = __map_iterator<__tree_iterator<__value_type<f64, u32>, Ptr<TreeNodeU32F64>>>;

#[cfg(feature = "v8")]
pub type MapIteratorOsrScopeState =
    __map_iterator<__tree_iterator<__value_type<i32, OsrScopeState>, Ptr<TreeNodeOsrScopeState>>>;

#[cfg(feature = "v8")]
pub type MapIteratorStackSegment =
    __map_iterator<__tree_iterator<__value_type<i32, StackSegment>, Ptr<TreeNodeStackSegment>>>;

pub type MapIteratorI32I32 = __map_iterator<__tree_iterator<__value_type<i32, i32>, Ptr<TreeNodeI32I32ValueType>>>;

#[cfg(feature = "torque_base")]
pub type MapIteratorInstanceTypeTreeI32 = __map_iterator<
    __tree_iterator<
        ValueTypeInstanceTypeTreeI32,
        Ptr<__tree_node<ValueTypeInstanceTypeTreeI32, PairI32ConstInstanceTypeTree>>,
    >,
>;

pub type MapIteratorI32UnorderedSet =
    __map_iterator<__tree_iterator<__value_type<i32, UnorderedSetI32EqualTo>, Ptr<TreeNodeI32UnorderedSet>>>;

#[cfg(feature = "testing")]
pub type MapIteratorContextVector =
    __map_iterator<__tree_iterator<__value_type<i32, VectorContextGlobal>, Ptr<TreeNodeContext>>>;

pub type MapIteratorU32I32 = __map_iterator<__tree_iterator<__value_type<i32, u32>, Ptr<TreeNodeU32I32>>>;

pub type MapIteratorUsizeI32 = __map_iterator<__tree_iterator<__value_type<i32, usize>, Ptr<TreeNodeUsizeI32>>>;

#[cfg(feature = "v8")]
pub type MapIteratorCaseClause =
    __map_iterator<__tree_iterator<__value_type<i32, Ptr<CaseClause>>, Ptr<TreeNodeCaseClause>>>;

#[cfg(feature = "v8")]
pub type MapIteratorJumpInfo = __map_iterator<__tree_iterator<__value_type<i32, JumpInfo>, Ptr<TreeNodeJumpInfo>>>;

#[cfg(feature = "unittests")]
pub type MapIteratorMutablePage =
    __map_iterator<__tree_iterator<__value_type<i32, Ptr<MutablePage>>, Ptr<TreeNodeMutablePage>>>;

#[cfg(feature = "v8")]
pub type MapIteratorBasicBlock =
    __map_iterator<__tree_iterator<__value_type<i32, Ptr<BasicBlock>>, Ptr<TreeNodeBasicBlock>>>;

#[cfg(feature = "v8")]
pub type MapIteratorBytecodeGraphBuilderEnvironment = __map_iterator<
    __tree_iterator<
        __value_type<i32, Ptr<BytecodeGraphBuilderEnvironment>>,
        Ptr<TreeNodeBytecodeGraphBuilderEnvironment>,
    >,
>;

#[cfg(feature = "unittests")]
pub type MapIteratorConstant = __map_iterator<__tree_iterator<__value_type<i32, Constant>, Ptr<TreeNodeConstant>>>;

#[cfg(feature = "v8")]
pub type MapIteratorInductionVariable =
    __map_iterator<__tree_iterator<__value_type<i32, Ptr<InductionVariable>>, Ptr<TreeNodeInductionVariable>>>;

#[cfg(feature = "v8")]
pub type MapIteratorPhiMapValue =
    __map_iterator<__tree_iterator<__value_type<i32, Ptr<PhiMapValue>>, Ptr<TreeNodePhiMapValue>>>;

#[cfg(feature = "unittests")]
pub type MapIteratorBlock = __map_iterator<__tree_iterator<__value_type<i32, Ptr<Block>>, Ptr<TreeNodeBlock>>>;

#[cfg(feature = "v8")]
pub type MapIteratorContextScopeInfo =
    __map_iterator<__tree_iterator<__value_type<i32, ContextScopeInfo>, Ptr<TreeNodeContextScopeInfo>>>;

#[cfg(feature = "v8")]
pub type MapIteratorInt32Constant =
    __map_iterator<__tree_iterator<__value_type<i32, Ptr<Int32Constant>>, Ptr<TreeNodeInt32Constant>>>;

#[cfg(feature = "v8")]
pub type MapIteratorSmiConstant =
    __map_iterator<__tree_iterator<__value_type<i32, Ptr<SmiConstant>>, Ptr<TreeNodeSmiConstant>>>;

#[cfg(feature = "v8")]
pub type MapIteratorTaggedIndexConstant =
    __map_iterator<__tree_iterator<__value_type<i32, Ptr<TaggedIndexConstant>>, Ptr<TreeNodeTaggedIndexConstant>>>;

#[cfg(feature = "v8")]
pub type MapIteratorPerContextData = __map_iterator<
    __tree_iterator<__value_type<i32, V8ConsoleMessageStoragePerContextData>, Ptr<TreeNodePerContextData>>,
>;

#[cfg(feature = "v8")]
pub type MapIteratorV8InspectorSessionImpl = __map_iterator<
    __tree_iterator<__value_type<i32, Ptr<V8InspectorSessionImpl>>, Ptr<TreeNodeV8InspectorSessionImpl>>,
>;

#[cfg(feature = "v8")]
pub type MapIteratorProtocolPromiseHandler = __map_iterator<
    __tree_iterator<ValueTypeProtocolPromiseHandler, Ptr<__tree_node<ValueTypeProtocolPromiseHandler, PairIsizeConst>>>,
>;

#[cfg(feature = "v8")]
pub type MapIteratorIntPtrConstant =
    __map_iterator<__tree_iterator<__value_type<isize, Ptr<IntPtrConstant>>, Ptr<TreeNodeIntPtrConstant>>>;

#[cfg(feature = "shell")]
pub type MapIteratorModule = __map_iterator<
    __tree_iterator<ValueTypeModuleString, Ptr<__tree_node<ValueTypeModuleString, PairStringPairConstModule>>>,
>;

#[cfg(feature = "shell")]
pub type MapIteratorObject =
    __map_iterator<__tree_iterator<ValueTypeObject, Ptr<__tree_node<ValueTypeObject, PairStringPairConstObject>>>>;

#[cfg(feature = "shell")]
pub type MapIteratorCachedData = __map_iterator<
    __tree_iterator<ValueTypeCachedData, Ptr<__tree_node<ValueTypeCachedData, PairStringPairConstCachedData>>>,
>;

#[cfg(feature = "shell")]
pub type MapIteratorContextPair =
    __map_iterator<__tree_iterator<ValueTypeContext, Ptr<__tree_node<ValueTypeContext, PairWorkerConst>>>>;

#[cfg(feature = "cctest")]
pub type MapIteratorCcTest = __map_iterator<__tree_iterator<__value_type<string, Ptr<CcTest>>, Ptr<TreeNodeCcTest>>>;

#[cfg(feature = "benchmarks")]
pub type MapIteratorCounterStat =
    __map_iterator<__tree_iterator<__value_type<string, CounterStat>, Ptr<TreeNodeCounterStat>>>;

#[cfg(feature = "unittests")]
pub type MapIteratorValue = __map_iterator<__tree_iterator<__value_type<string, Value>, Ptr<TreeNodeValue>>>;

#[cfg(feature = "benchmarks")]
pub type MapIteratorCounter = __map_iterator<__tree_iterator<__value_type<string, Counter>, Ptr<TreeNodeCounter>>>;

#[cfg(feature = "torque_base")]
pub type MapIteratorJsonObject =
    __map_iterator<__tree_iterator<__value_type<string, Ptr<JsonObject>>, Ptr<TreeNodeJsonObject>>>;

#[cfg(feature = "torque_base")]
pub type MapIteratorAggregateType =
    __map_iterator<__tree_iterator<__value_type<string, Ptr<AggregateType>>, Ptr<TreeNodeAggregateType>>>;

#[cfg(feature = "torque_base")]
pub type MapIteratorClassType =
    __map_iterator<__tree_iterator<__value_type<string, Ptr<ClassType>>, Ptr<TreeNodeClassType>>>;

pub type MapIteratorI32String = __map_iterator<__tree_iterator<__value_type<string, i32>, Ptr<TreeNodeI32String>>>;

#[cfg(feature = "torque_base")]
pub type MapIteratorStringMap =
    __map_iterator<__tree_iterator<__value_type<string, MapSourcePosition>, Ptr<TreeNodeStringMapSourcePosition>>>;

#[cfg(feature = "v8")]
pub type MapIteratorCalendar = __map_iterator<
    __tree_iterator<ValueTypeCalendar, Ptr<__tree_node<ValueTypeCalendar, PairStringBasicStringCalendar>>>,
>;

#[cfg(feature = "v8")]
pub type MapIteratorDateTimePatternGenerator = __map_iterator<
    __tree_iterator<
        ValueTypeDateTimePatternGenerator,
        Ptr<__tree_node<ValueTypeDateTimePatternGenerator, PairStringBasicStringDateTimePatternGenerator>>,
    >,
>;

#[cfg(feature = "v8")]
pub type MapIteratorSimpleDateFormat = __map_iterator<
    __tree_iterator<
        ValueTypeSimpleDateFormat,
        Ptr<__tree_node<ValueTypeSimpleDateFormat, PairStringBasicStringSimpleDateFormat>>,
    >,
>;

pub type MapIteratorI32UniquePtr =
    __map_iterator<__tree_iterator<__value_type<string, UniquePtrI32VectorDefaultDelete>, Ptr<TreeNodeI32Vector>>>;

pub type MapIteratorSyncPointState = __map_iterator<
    __tree_iterator<
        ValueTypeSyncPointState,
        Ptr<__tree_node<ValueTypeSyncPointState, PairStringBasicStringSyncPointState>>,
    >,
>;

#[cfg(feature = "torque_base")]
pub type MapIteratorExternMacro = __map_iterator<
    __tree_iterator<ValueTypeExternMacro, Ptr<__tree_node<ValueTypeExternMacro, PairStringBasicStringExternMacro>>>,
>;

#[cfg(feature = "redline")]
pub type MapIteratorHit =
    __map_iterator<__tree_iterator<ValueTypeHit, Ptr<__tree_node<ValueTypeHit, PairStringBasicStringHit>>>>;

#[cfg(feature = "testing")]
pub type MapIteratorTypeParameterizedTestSuiteInfo = __map_iterator<
    __tree_iterator<__value_type<string, TypeParameterizedTestSuiteInfo>, Ptr<TreeNodeTypeParameterizedTestSuiteInfo>>,
>;

pub type MapIteratorUsizeString =
    __map_iterator<__tree_iterator<__value_type<string, usize>, Ptr<TreeNodeUsizeString>>>;

#[cfg(feature = "unittests")]
pub type MapIteratorExportSnapshot =
    __map_iterator<__tree_iterator<__value_type<string, ExportSnapshot>, Ptr<TreeNodeExportSnapshot>>>;

pub type MapIteratorTimeTicks =
    __map_iterator<__tree_iterator<__value_type<string, TimeTicks>, Ptr<TreeNodeTimeTicks>>>;

#[cfg(feature = "v8")]
pub type MapIteratorOrderedStats =
    __map_iterator<__tree_iterator<__value_type<string, OrderedStats>, Ptr<TreeNodeOrderedStats>>>;

#[cfg(feature = "v8")]
pub type MapIteratorPhaseStats =
    __map_iterator<__tree_iterator<__value_type<string, PhaseStats>, Ptr<TreeNodePhaseStats>>>;

#[cfg(feature = "cctest")]
pub type MapIteratorSymbolInfo =
    __map_iterator<__tree_iterator<__value_type<string, SymbolInfo>, Ptr<TreeNodeSymbolInfo>>>;

#[cfg(feature = "unittests")]
pub type MapIteratorCapturedOperation =
    __map_iterator<__tree_iterator<__value_type<string, CapturedOperation>, Ptr<TreeNodeCapturedOperation>>>;

#[cfg(feature = "torque_base")]
pub type MapIteratorBitFieldStructDeclaration = __map_iterator<
    __tree_iterator<__value_type<string, Ptr<BitFieldStructDeclaration>>, Ptr<TreeNodeBitFieldStructDeclaration>>,
>;

#[cfg(feature = "torque_base")]
pub type MapIteratorLocalValue =
    __map_iterator<__tree_iterator<__value_type<string, LocalValue>, Ptr<TreeNodeLocalValue>>>;

#[cfg(feature = "torque_base")]
pub type MapIteratorSourceId =
    __map_iterator<__tree_iterator<__value_type<string, SourceId>, Ptr<TreeNodeSourceIdString>>>;

#[cfg(feature = "torque_base")]
pub type MapIteratorSourcePosition =
    __map_iterator<__tree_iterator<__value_type<string, SourcePosition>, Ptr<TreeNodeSourcePosition>>>;

#[cfg(feature = "torque_base")]
pub type MapIteratorSymbol = __map_iterator<__tree_iterator<__value_type<string, Symbol>, Ptr<TreeNodeSymbolString>>>;

#[cfg(feature = "torque_base")]
pub type MapIteratorJsonValue =
    __map_iterator<__tree_iterator<__value_type<string, JsonValue>, Ptr<TreeNodeJsonValue>>>;

#[cfg(feature = "unittests")]
pub type MapIteratorCanonicalTypeIndex =
    __map_iterator<__tree_iterator<__value_type<string, CanonicalTypeIndex>, Ptr<TreeNodeCanonicalTypeIndex>>>;

pub type MapIteratorI32StringView =
    __map_iterator<__tree_iterator<__value_type<string_view, i32>, Ptr<TreeNodeI32StringView>>>;

#[cfg(feature = "v8")]
pub type MapIteratorI32SlotKind =
    __map_iterator<__tree_iterator<ValueTypeI32, Ptr<__tree_node<ValueTypeI32, PairSlotKindConst>>>>;

pub type MapIteratorU8 = __map_iterator<__tree_iterator<__value_type<u8, u8>, Ptr<TreeNodeU8>>>;

pub type MapIteratorBoolU32 = __map_iterator<__tree_iterator<__value_type<u32, bool>, Ptr<TreeNodeBoolU32>>>;

pub type MapIteratorI32U32 = __map_iterator<__tree_iterator<__value_type<u32, i32>, Ptr<TreeNodeI32U32>>>;

pub type MapIteratorStringBasicStringU32 =
    __map_iterator<__tree_iterator<__value_type<u32, string>, Ptr<TreeNodeStringBasicStringU32>>>;

#[cfg(feature = "v8")]
pub type MapIteratorI8 =
    __map_iterator<__tree_iterator<__value_type<u32, VectorI8UniqueArray>, Ptr<TreeNodeI8UniqueArray>>>;

pub type MapIteratorU32U32 = __map_iterator<__tree_iterator<__value_type<u32, u32>, Ptr<TreeNodeU32U32>>>;

#[cfg(feature = "v8")]
pub type MapIteratorNodeObservation =
    __map_iterator<__tree_iterator<__value_type<u32, Ptr<NodeObservation>>, Ptr<TreeNodeNodeObservation>>>;

#[cfg(feature = "v8")]
pub type MapIteratorUint32Constant =
    __map_iterator<__tree_iterator<__value_type<u32, Ptr<Uint32Constant>>, Ptr<TreeNodeUint32Constant>>>;

#[cfg(feature = "v8")]
pub type MapIteratorMovableLabel =
    __map_iterator<__tree_iterator<__value_type<u32, MovableLabel>, Ptr<TreeNodeMovableLabel>>>;

#[cfg(feature = "v8")]
pub type MapIteratorNameMap = __map_iterator<__tree_iterator<__value_type<u32, NameMap>, Ptr<TreeNodeNameMap>>>;

#[cfg(feature = "v8")]
pub type MapIteratorCompilationPriority =
    __map_iterator<__tree_iterator<__value_type<u32, CompilationPriority>, Ptr<TreeNodeCompilationPriority>>>;

#[cfg(feature = "v8")]
pub type MapIteratorWireBytesRef =
    __map_iterator<__tree_iterator<__value_type<u32, WireBytesRef>, Ptr<TreeNodeWireBytesRef>>>;

pub type MapIteratorBoolUsize =
    __map_iterator<__tree_iterator<__value_type<usize, bool>, Ptr<TreeNodeBoolUsizeValueType>>>;

pub type MapIteratorI32Usize = __map_iterator<__tree_iterator<__value_type<usize, i32>, Ptr<TreeNodeI32Usize>>>;

#[cfg(feature = "redline")]
pub type MapIteratorSignatureInfo =
    __map_iterator<__tree_iterator<__value_type<usize, SignatureInfo>, Ptr<TreeNodeSignatureInfo>>>;

#[cfg(feature = "v8")]
pub type MapIteratorAllocationNode = __map_iterator<
    __tree_iterator<ValueTypeAllocationNode, Ptr<__tree_node<ValueTypeAllocationNode, PairUsizeConstAllocationNode>>>,
>;

#[cfg(feature = "v8")]
pub type MapIteratorWasmCodeUniquePtr =
    __map_iterator<__tree_iterator<ValueTypeWasmCode, Ptr<__tree_node<ValueTypeWasmCode, PairUsizeConstWasmCode>>>>;

pub type MapIteratorUsizeVector =
    __map_iterator<__tree_iterator<ValueTypeUsize, Ptr<__tree_node<ValueTypeUsize, PairUsizeConstUsize>>>>;

pub type MapIteratorU32Usize =
    __map_iterator<__tree_iterator<__value_type<usize, u32>, Ptr<TreeNodeU32UsizeValueType>>>;

pub type MapIteratorUsizeUsize = __map_iterator<__tree_iterator<__value_type<usize, usize>, Ptr<TreeNodeUsizeUsize>>>;

#[cfg(feature = "v8")]
pub type MapIteratorRangeStack =
    __map_iterator<__tree_iterator<__value_type<usize, RangeStack>, Ptr<TreeNodeRangeStack>>>;

#[cfg(feature = "v8")]
pub type MapIteratorCodeEntryMapInfo =
    __map_iterator<__tree_iterator<__value_type<usize, CodeEntryMapInfo>, Ptr<TreeNodeCodeEntryMapInfo>>>;

#[cfg(feature = "v8")]
pub type MapIteratorJitAllocation =
    __map_iterator<__tree_iterator<__value_type<usize, JitAllocation>, Ptr<TreeNodeJitAllocation>>>;

#[cfg(feature = "v8")]
pub type MapIteratorJitPage = __map_iterator<__tree_iterator<__value_type<usize, Ptr<JitPage>>, Ptr<TreeNodeJitPage>>>;

pub type MapIteratorWasmCodePointer =
    __map_iterator<__tree_iterator<__value_type<usize, WasmCodePointer>, Ptr<TreeNodeWasmCodePointer>>>;

#[cfg(feature = "v8")]
pub type MapIteratorFloat64Constant =
    __map_iterator<__tree_iterator<__value_type<usize, Ptr<Float64Constant>>, Ptr<TreeNodeFloat64Constant>>>;

#[cfg(feature = "v8")]
pub type MapIteratorHeapConstantUsize =
    __map_iterator<__tree_iterator<__value_type<usize, Ptr<HeapConstant>>, Ptr<TreeNodeHeapConstantUsize>>>;

#[cfg(feature = "v8")]
pub type MapIteratorHoleyFloat64Constant =
    __map_iterator<__tree_iterator<__value_type<usize, Ptr<HoleyFloat64Constant>>, Ptr<TreeNodeHoleyFloat64Constant>>>;

#[cfg(feature = "v8")]
pub type MapIteratorWasmCodePtr =
    __map_iterator<__tree_iterator<__value_type<usize, Ptr<WasmCode>>, Ptr<TreeNodeWasmCode>>>;

#[cfg(feature = "unittests")]
pub type MapIteratorStringBasicStringCrashKeyId =
    __map_iterator<__tree_iterator<__value_type<CrashKeyId, string>, Ptr<TreeNodeStringBasicStringCrashKeyId>>>;

#[cfg(feature = "shell")]
pub type MapIteratorFunction =
    __map_iterator<__tree_iterator<ValueTypeFunction, Ptr<__tree_node<ValueTypeFunction, PairIsolateConstFunction>>>>;

#[cfg(feature = "v8")]
pub type MapIteratorHeadAndTailIsolate =
    __map_iterator<__tree_iterator<__value_type<Ptr<isolate::Isolate>, HeadAndTail>, Ptr<TreeNodeHeadAndTailIsolate>>>;

#[cfg(feature = "v8")]
pub type MapIteratorI32Vector =
    __map_iterator<__tree_iterator<ValueTypeI32Vector, Ptr<__tree_node<ValueTypeI32Vector, PairLabelConst>>>>;

#[cfg(feature = "unittests")]
pub type MapIteratorI32MachineRepresentation =
    __map_iterator<__tree_iterator<__value_type<MachineRepresentation, i32>, Ptr<TreeNodeI32MachineRepresentation>>>;

#[cfg(feature = "unittests")]
pub type MapIteratorAllocatedOperandVector = __map_iterator<
    __tree_iterator<
        ValueTypeAllocatedOperand,
        Ptr<__tree_node<ValueTypeAllocatedOperand, PairMachineRepresentationConstAllocatedOperand>>,
    >,
>;

#[cfg(feature = "unittests")]
pub type MapIteratorConstantOperand = __map_iterator<
    __tree_iterator<
        ValueTypeConstantOperand,
        Ptr<__tree_node<ValueTypeConstantOperand, PairMachineRepresentationConstConstantOperand>>,
    >,
>;

#[cfg(feature = "v8")]
pub type MapIteratorRootConstant =
    __map_iterator<__tree_iterator<__value_type<RootIndex, Ptr<RootConstant>>, Ptr<TreeNodeRootConstant>>>;

#[cfg(feature = "v8")]
pub type MapIteratorU32Smi = __map_iterator<__tree_iterator<__value_type<TaggedSmi, u32>, Ptr<TreeNodeU32Smi>>>;

#[cfg(feature = "v8")]
pub type MapIteratorUsizeZone = __map_iterator<__tree_iterator<__value_type<Ptr<Zone>, usize>, Ptr<TreeNodeUsizeZone>>>;

#[cfg(feature = "v8")]
pub type MapIteratorAstNodeSourceRanges = __map_iterator<
    __tree_iterator<__value_type<Ptr<ZoneObject>, Ptr<AstNodeSourceRanges>>, Ptr<TreeNodeAstNodeSourceRanges>>,
>;

#[cfg(feature = "v8")]
pub type MapIteratorMigrateMovesDummy =
    __map_iterator<__tree_iterator<__value_type<MoveKey, MigrateMovesDummy>, Ptr<TreeNodeMigrateMovesDummy>>>;

#[cfg(feature = "v8")]
pub type MapIteratorUsizeMoveKey =
    __map_iterator<__tree_iterator<__value_type<MoveKey, usize>, Ptr<TreeNodeUsizeMoveKey>>>;

#[cfg(feature = "v8")]
pub type MapIteratorNodeVector =
    __map_iterator<__tree_iterator<ValueTypeNode, Ptr<__tree_node<ValueTypeNode, PairCodeAssemblerVariableImplConst>>>>;

#[cfg(feature = "v8")]
pub type MapIteratorNodeCodeAssemblerVariableImpl = __map_iterator<
    __tree_iterator<
        __value_type<Ptr<CodeAssemblerVariableImpl>, Ptr<Node>>,
        Ptr<TreeNodeNodeCodeAssemblerVariableImpl>,
    >,
>;

#[cfg(feature = "v8")]
pub type MapIteratorHeapConstantHeapObjectRef = __map_iterator<
    __tree_iterator<__value_type<HeapObjectRef, Ptr<HeapConstant>>, Ptr<TreeNodeHeapConstantHeapObjectRef>>,
>;

#[cfg(feature = "v8")]
pub type MapIteratorTrustedConstant =
    __map_iterator<__tree_iterator<__value_type<HeapObjectRef, Ptr<TrustedConstant>>, Ptr<TreeNodeTrustedConstant>>>;

#[cfg(feature = "v8")]
pub type MapIteratorUsePosition =
    __map_iterator<__tree_iterator<__value_type<Ptr<InstructionOperand>, Ptr<UsePosition>>, Ptr<TreeNodeUsePosition>>>;

#[cfg(feature = "v8")]
pub type MapIteratorI32InstructionOperand =
    __map_iterator<__tree_iterator<__value_type<InstructionOperand, i32>, Ptr<TreeNodeI32InstructionOperand>>>;

#[cfg(feature = "unittests")]
pub type MapIteratorMachineRepresentation = __map_iterator<
    __tree_iterator<__value_type<InstructionOperand, MachineRepresentation>, Ptr<TreeNodeMachineRepresentation>>,
>;

#[cfg(feature = "v8")]
pub type MapIteratorAssessment =
    __map_iterator<__tree_iterator<__value_type<InstructionOperand, Ptr<Assessment>>, Ptr<TreeNodeAssessment>>>;

#[cfg(feature = "v8")]
pub type MapIteratorNodeVector_2 =
    __map_iterator<__tree_iterator<__value_type<Ptr<Node>, NodeVector>, Ptr<TreeNodeNodeVector>>>;

#[cfg(feature = "v8")]
pub type MapIteratorFieldInfo =
    __map_iterator<__tree_iterator<__value_type<Ptr<Node>, CsaLoadEliminationFieldInfo>, Ptr<TreeNodeFieldInfo>>>;

#[cfg(feature = "v8")]
pub type MapIteratorFieldInfo_2 =
    __map_iterator<__tree_iterator<__value_type<Ptr<Node>, LoadEliminationFieldInfo>, Ptr<TreeNodeFieldInfo_2>>>;

#[cfg(feature = "v8")]
pub type MapIteratorFieldOrElementValue =
    __map_iterator<__tree_iterator<__value_type<Ptr<Node>, FieldOrElementValue>, Ptr<TreeNodeFieldOrElementValue>>>;

#[cfg(feature = "v8")]
pub type MapIteratorBlockAssessments =
    __map_iterator<__tree_iterator<__value_type<RpoNumber, Ptr<BlockAssessments>>, Ptr<TreeNodeBlockAssessments>>>;

#[cfg(feature = "v8")]
pub type MapIteratorDelayedAssessments =
    __map_iterator<__tree_iterator<__value_type<RpoNumber, Ptr<DelayedAssessments>>, Ptr<TreeNodeDelayedAssessments>>>;

#[cfg(feature = "v8")]
pub type MapIteratorChooseOneOfTwoPredecessorStatesDummy = __map_iterator<
    __tree_iterator<
        __value_type<Ptr<TopLevelLiveRange>, ChooseOneOfTwoPredecessorStatesDummy>,
        Ptr<TreeNodeChooseOneOfTwoPredecessorStatesDummy>,
    >,
>;

#[cfg(feature = "v8")]
pub type MapIteratorComputeStateFromManyPredecessorsVote = __map_iterator<
    __tree_iterator<
        __value_type<Ptr<TopLevelLiveRange>, ComputeStateFromManyPredecessorsVote>,
        Ptr<TreeNodeComputeStateFromManyPredecessorsVote>,
    >,
>;

#[cfg(feature = "v8")]
pub type MapIteratorI32TopLevelLiveRange =
    __map_iterator<__tree_iterator<__value_type<Ptr<TopLevelLiveRange>, i32>, Ptr<TreeNodeI32TopLevelLiveRange>>>;

#[cfg(feature = "v8")]
pub type MapIteratorAllocatedOperandPtr = __map_iterator<
    __tree_iterator<__value_type<Ptr<TopLevelLiveRange>, Ptr<AllocatedOperand>>, Ptr<TreeNodeAllocatedOperand>>,
>;

#[cfg(feature = "v8")]
pub type MapIteratorNodeVariable =
    __map_iterator<__tree_iterator<__value_type<Variable, Ptr<Node>>, Ptr<TreeNodeNodeVariable>>>;

#[cfg(feature = "unittests")]
pub type MapIteratorInterpreterStateKey = __map_iterator<
    __tree_iterator<__value_type<InterpreterStateKey, InterpreterStateKey>, Ptr<TreeNodeInterpreterStateKey>>,
>;

#[cfg(feature = "v8")]
pub type MapIteratorUsizeOpIndex =
    __map_iterator<__tree_iterator<__value_type<OpIndex, usize>, Ptr<TreeNodeUsizeOpIndex>>>;

#[cfg(feature = "v8")]
pub type MapIteratorOpIndexMap =
    __map_iterator<__tree_iterator<ValueTypeOpIndex, Ptr<__tree_node<ValueTypeOpIndex, PairOpIndexConst>>>>;

#[cfg(feature = "v8")]
pub type MapIteratorOpIndex = __map_iterator<__tree_iterator<__value_type<OpIndex, OpIndex>, Ptr<TreeNodeOpIndex>>>;

#[cfg(feature = "v8")]
pub type MapIteratorBoundsCheckInfo =
    __map_iterator<__tree_iterator<__value_type<Ptr<ValueNode>, BoundsCheckInfo>, Ptr<TreeNodeBoundsCheckInfo>>>;

#[cfg(feature = "v8")]
pub type MapIteratorRange = __map_iterator<__tree_iterator<__value_type<Ptr<ValueNode>, Range>, Ptr<TreeNodeRange>>>;

#[cfg(feature = "torque_base")]
pub type MapIteratorInstanceTypeTreeInstanceTypeTree = __map_iterator<
    __tree_iterator<
        ValueTypeInstanceTypeTreeInstanceTypeTree,
        Ptr<__tree_node<ValueTypeInstanceTypeTreeInstanceTypeTree, PairInstanceTypeTree>>,
    >,
>;

#[cfg(feature = "torque_base")]
pub type MapIteratorStringBasicStringDefinitionLocation = __map_iterator<
    __tree_iterator<__value_type<DefinitionLocation, string>, Ptr<TreeNodeStringBasicStringDefinitionLocation>>,
>;

#[cfg(feature = "torque_base")]
pub type MapIteratorSourcePositionPair =
    __map_iterator<__tree_iterator<__value_type<SourceId, VectorSourcePosition>, Ptr<TreeNodeSourcePositionPair>>>;

#[cfg(feature = "torque_base")]
pub type MapIteratorPublishDiagnosticsNotification = __map_iterator<
    __tree_iterator<
        __value_type<SourceId, PublishDiagnosticsNotification>,
        Ptr<TreeNodePublishDiagnosticsNotification>,
    >,
>;

#[cfg(feature = "v8")]
pub type MapIteratorNativeModule = __map_iterator<
    __tree_iterator<ValueTypeNativeModule, Ptr<__tree_node<ValueTypeNativeModule, PairNativeModuleCacheKeyConst>>>,
>;

#[cfg(feature = "testing")]
pub type MapIteratorI32Map =
    __map_iterator<__tree_iterator<__value_type<WasmOpcode, MapU32I32Allocator>, Ptr<TreeNodeI32Map>>>;

#[cfg(feature = "v8")]
pub type MapIteratorDisassemblyCollectorImpl = __map_iterator<
    __tree_iterator<
        ValueTypeDisassemblyCollectorImpl,
        Ptr<__tree_node<ValueTypeDisassemblyCollectorImpl, PairString16ConstDisassemblyCollectorImpl>>,
    >,
>;

#[cfg(feature = "v8")]
pub type MapIteratorLocation =
    __map_iterator<__tree_iterator<ValueTypeLocation, Ptr<__tree_node<ValueTypeLocation, PairString16ConstLocation>>>>;

#[cfg(feature = "v8")]
pub type MapIteratorBreakpointInfo =
    __map_iterator<__tree_iterator<__value_type<String16, BreakpointInfo>, Ptr<TreeNodeBreakpointInfo>>>;

#[cfg(feature = "v8")]
pub type MapIteratorHeadAndTailVoid =
    __map_iterator<__tree_iterator<__value_type<Ptr<rt::c_void>, HeadAndTail>, Ptr<TreeNodeHeadAndTailVoid>>>;

impl<T: Copy, U: Copy, V: Copy> __map_iterator<__tree_iterator<__value_type<T, U>, Ptr<V>>> {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i: __tree_iterator::new() } }

    #[inline]
    pub unsafe fn from___value_type(__i: __tree_iterator<__value_type<T, U>, Ptr<V>>) -> Self { Self { __i } }

    #[inline]
    pub unsafe fn deref(&self) -> Ptr<pair<T, U>>
    where
        __tree_iterator<__value_type<T, U>, Ptr<V>>: Deref<T, U>,
    {
        <__tree_iterator<__value_type<T, U>, Ptr<V>> as Deref<T, U>>::deref(&self.__i)
    }

    #[inline]
    pub unsafe fn arrow(&self) -> Ptr<pair<T, U>>
    where
        __tree_iterator<__value_type<T, U>, Ptr<V>>: Deref<T, U>,
    {
        pointer_traits::<Ptr<pair<T, U>>>::pointer_to(
            <__tree_iterator<__value_type<T, U>, Ptr<V>> as Deref<T, U>>::deref(&self.__i),
        )
    }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        self.__i.inc();
        self.p()
    }

    #[inline]
    pub unsafe fn post_inc(&self, p1: i32) -> Self {
        let t = *self;
        self.inc();
        t
    }

    #[inline]
    pub unsafe fn dec(&self) -> Ptr<Self> {
        self.__i.dec();
        self.p()
    }
}

impl<T: Copy>
    __map_iterator<__tree_iterator<__value_type<usize, T>, Ptr<__tree_node<__value_type<usize, T>, pair<usize, T>>>>>
{
    #[inline]
    pub unsafe fn post_dec(&self, p1: i32) -> Self {
        let t = *self;
        self.dec();
        t
    }
}

#[inline]
pub unsafe fn eq<T: Copy, U: Copy, V: Copy>(
    __x: __map_iterator<__tree_iterator<__value_type<T, U>, Ptr<V>>>,
    __y: __map_iterator<__tree_iterator<__value_type<T, U>, Ptr<V>>>,
) -> bool {
    tree::eq(__x.__i, __y.__i)
}

#[inline]
pub unsafe fn ne<T: Copy, U: Copy, V: Copy>(
    __x: __map_iterator<__tree_iterator<__value_type<T, U>, Ptr<V>>>,
    __y: __map_iterator<__tree_iterator<__value_type<T, U>, Ptr<V>>>,
) -> bool {
    tree::ne(__x.__i, __y.__i)
}

rt::leads!([T: Copy, U: Copy, V: Copy] __map_iterator<__tree_iterator<__value_type<T, U>, Ptr<V>>> => pair<T, U>, |this| this.arrow(), where __tree_iterator<__value_type<T, U>, Ptr<V>>: Deref<T, U>);

impl<T: Copy, U: Copy, V: Copy> New for __map_iterator<__tree_iterator<__value_type<T, U>, Ptr<V>>> {
    #[inline(always)]
    unsafe fn new() -> Self { __map_iterator::<__tree_iterator<__value_type<T, U>, Ptr<V>>>::new() }
}

impl<T: Copy, U: Copy, V: Copy> NewWithWrapperTypeInfo<__tree_iterator<__value_type<T, U>, Ptr<V>>>
    for __map_iterator<__tree_iterator<__value_type<T, U>, Ptr<V>>>
{
    #[inline(always)]
    unsafe fn new(__i: __tree_iterator<__value_type<T, U>, Ptr<V>>) -> Self {
        __map_iterator::<__tree_iterator<__value_type<T, U>, Ptr<V>>>::from___value_type(__i)
    }
}

pub trait Deref<T, U>: Sized {
    unsafe fn deref(&self) -> Ptr<pair<T, U>>;
}

impl<T: Copy, U: Copy, V: Copy> EqUsize<__tree_iterator<__value_type<T, U>, Ptr<V>>>
    for __map_iterator<__tree_iterator<__value_type<T, U>, Ptr<V>>>
{
    #[inline(always)]
    unsafe fn eq(__x: Self, __y: Self) -> bool { eq::<T, U, V>(__x, __y) }
}

impl<T: Copy, U: Copy, V: Copy> Ne<__tree_iterator<__value_type<T, U>, Ptr<V>>>
    for __map_iterator<__tree_iterator<__value_type<T, U>, Ptr<V>>>
{
    #[inline(always)]
    unsafe fn ne(__x: Self, __y: Self) -> bool { ne::<T, U, V>(__x, __y) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator<_TreeIterator> {
    pub __i: _TreeIterator,
}

pub type MapConstIteratorStringConst =
    __map_const_iterator<__tree_const_iterator<__value_type<string, string>, Ptr<TreeNodeStringConst>>>;

#[cfg(feature = "v8")]
pub type MapConstIteratorPageMemoryRegion = __map_const_iterator<
    __tree_const_iterator<__value_type<Ptr<u8>, Ptr<PageMemoryRegion>>, Ptr<TreeNodePageMemoryRegion>>,
>;

#[cfg(feature = "v8")]
pub type MapConstIteratorSourceTextModuleDescriptorEntry = __map_const_iterator<
    __tree_const_iterator<
        __value_type<Ptr<AstRawString>, Ptr<SourceTextModuleDescriptorEntry>>,
        Ptr<TreeNodeSourceTextModuleDescriptorEntry>,
    >,
>;

#[cfg(feature = "cctest")]
pub type MapConstIteratorCodeEventEntry = __map_const_iterator<
    __tree_const_iterator<__value_type<Ptr<rt::c_void>, CodeEventEntry>, Ptr<TreeNodeCodeEventEntry>>,
>;

#[cfg(feature = "testing")]
pub type MapConstIteratorMockObjectState = __map_const_iterator<
    __tree_const_iterator<__value_type<Ptr<rt::c_void>, MockObjectState>, Ptr<TreeNodeMockObjectState>>,
>;

#[cfg(feature = "v8")]
pub type MapConstIteratorStackSegment =
    __map_const_iterator<__tree_const_iterator<__value_type<i32, StackSegment>, Ptr<TreeNodeStackSegment>>>;

pub type MapConstIteratorI32I32 =
    __map_const_iterator<__tree_const_iterator<__value_type<i32, i32>, Ptr<TreeNodeI32I32ValueType>>>;

pub type MapConstIteratorU32I32 =
    __map_const_iterator<__tree_const_iterator<__value_type<i32, u32>, Ptr<TreeNodeU32I32>>>;

#[cfg(feature = "v8")]
pub type MapConstIteratorCaseClause =
    __map_const_iterator<__tree_const_iterator<__value_type<i32, Ptr<CaseClause>>, Ptr<TreeNodeCaseClause>>>;

#[cfg(feature = "unittests")]
pub type MapConstIteratorConstant =
    __map_const_iterator<__tree_const_iterator<__value_type<i32, Constant>, Ptr<TreeNodeConstant>>>;

#[cfg(feature = "v8")]
pub type MapConstIteratorInductionVariable = __map_const_iterator<
    __tree_const_iterator<__value_type<i32, Ptr<InductionVariable>>, Ptr<TreeNodeInductionVariable>>,
>;

#[cfg(feature = "v8")]
pub type MapConstIteratorProtocolPromiseHandler = __map_const_iterator<
    __tree_const_iterator<
        ValueTypeProtocolPromiseHandler,
        Ptr<__tree_node<ValueTypeProtocolPromiseHandler, PairIsizeConst>>,
    >,
>;

#[cfg(feature = "shell")]
pub type MapConstIteratorContext =
    __map_const_iterator<__tree_const_iterator<ValueTypeContext, Ptr<__tree_node<ValueTypeContext, PairWorkerConst>>>>;

#[cfg(feature = "cctest")]
pub type MapConstIteratorCcTest =
    __map_const_iterator<__tree_const_iterator<__value_type<string, Ptr<CcTest>>, Ptr<TreeNodeCcTest>>>;

#[cfg(feature = "unittests")]
pub type MapConstIteratorValue =
    __map_const_iterator<__tree_const_iterator<__value_type<string, Value>, Ptr<TreeNodeValue>>>;

#[cfg(feature = "benchmarks")]
pub type MapConstIteratorCounter =
    __map_const_iterator<__tree_const_iterator<__value_type<string, Counter>, Ptr<TreeNodeCounter>>>;

#[cfg(feature = "torque_base")]
pub type MapConstIteratorJsonObject =
    __map_const_iterator<__tree_const_iterator<__value_type<string, Ptr<JsonObject>>, Ptr<TreeNodeJsonObject>>>;

pub type MapConstIteratorStringMap =
    __map_const_iterator<__tree_const_iterator<__value_type<string, MapUsizeString>, Ptr<TreeNodeStringMapUsize>>>;

pub type MapConstIteratorUsizeString =
    __map_const_iterator<__tree_const_iterator<__value_type<string, usize>, Ptr<TreeNodeUsizeString>>>;

#[cfg(feature = "v8")]
pub type MapConstIteratorOrderedStats =
    __map_const_iterator<__tree_const_iterator<__value_type<string, OrderedStats>, Ptr<TreeNodeOrderedStats>>>;

#[cfg(feature = "v8")]
pub type MapConstIteratorPhaseStats =
    __map_const_iterator<__tree_const_iterator<__value_type<string, PhaseStats>, Ptr<TreeNodePhaseStats>>>;

#[cfg(feature = "cctest")]
pub type MapConstIteratorSymbolInfo =
    __map_const_iterator<__tree_const_iterator<__value_type<string, SymbolInfo>, Ptr<TreeNodeSymbolInfo>>>;

#[cfg(feature = "unittests")]
pub type MapConstIteratorCapturedOperation = __map_const_iterator<
    __tree_const_iterator<__value_type<string, CapturedOperation>, Ptr<TreeNodeCapturedOperation>>,
>;

#[cfg(feature = "torque_base")]
pub type MapConstIteratorLocalValue =
    __map_const_iterator<__tree_const_iterator<__value_type<string, LocalValue>, Ptr<TreeNodeLocalValue>>>;

#[cfg(feature = "torque_base")]
pub type MapConstIteratorVisitResult =
    __map_const_iterator<__tree_const_iterator<__value_type<string, VisitResult>, Ptr<TreeNodeVisitResult>>>;

#[cfg(feature = "torque_base")]
pub type MapConstIteratorJsonValue =
    __map_const_iterator<__tree_const_iterator<__value_type<string, JsonValue>, Ptr<TreeNodeJsonValue>>>;

#[cfg(feature = "unittests")]
pub type MapConstIteratorCanonicalTypeIndex = __map_const_iterator<
    __tree_const_iterator<__value_type<string, CanonicalTypeIndex>, Ptr<TreeNodeCanonicalTypeIndex>>,
>;

#[cfg(feature = "v8")]
pub type MapConstIteratorI32SlotKind =
    __map_const_iterator<__tree_const_iterator<ValueTypeI32, Ptr<__tree_node<ValueTypeI32, PairSlotKindConst>>>>;

pub type MapConstIteratorU8 = __map_const_iterator<__tree_const_iterator<__value_type<u8, u8>, Ptr<TreeNodeU8>>>;

pub type MapConstIteratorI32U32 =
    __map_const_iterator<__tree_const_iterator<__value_type<u32, i32>, Ptr<TreeNodeI32U32>>>;

#[cfg(feature = "mksnapshot")]
pub type MapConstIteratorRootIndex = __map_const_iterator<
    __tree_const_iterator<ValueTypeRootIndex, Ptr<__tree_node<ValueTypeRootIndex, PairU32ConstRootIndex>>>,
>;

pub type MapConstIteratorStringBasicString =
    __map_const_iterator<__tree_const_iterator<__value_type<u32, string>, Ptr<TreeNodeStringBasicStringU32>>>;

pub type MapConstIteratorU32PairU8 =
    __map_const_iterator<__tree_const_iterator<__value_type<u32, VectorU32PairU8>, Ptr<TreeNodeU32PairU8>>>;

#[cfg(feature = "v8")]
pub type MapConstIteratorU32PairCallTargetVector = __map_const_iterator<
    __tree_const_iterator<__value_type<u32, VectorU32PairCallTargetVector>, Ptr<TreeNodeU32PairCallTargetVector>>,
>;

#[cfg(feature = "v8")]
pub type MapConstIteratorI8 =
    __map_const_iterator<__tree_const_iterator<__value_type<u32, VectorI8UniqueArray>, Ptr<TreeNodeI8UniqueArray>>>;

pub type MapConstIteratorU32U32 =
    __map_const_iterator<__tree_const_iterator<__value_type<u32, u32>, Ptr<TreeNodeU32U32>>>;

#[cfg(feature = "v8")]
pub type MapConstIteratorCompilationPriority = __map_const_iterator<
    __tree_const_iterator<__value_type<u32, CompilationPriority>, Ptr<TreeNodeCompilationPriority>>,
>;

#[cfg(feature = "v8")]
pub type MapConstIteratorWasmCodeUniquePtr = __map_const_iterator<
    __tree_const_iterator<ValueTypeWasmCode, Ptr<__tree_node<ValueTypeWasmCode, PairUsizeConstWasmCode>>>,
>;

pub type MapConstIteratorUsizeUsize =
    __map_const_iterator<__tree_const_iterator<__value_type<usize, usize>, Ptr<TreeNodeUsizeUsize>>>;

#[cfg(feature = "v8")]
pub type MapConstIteratorRangeStack =
    __map_const_iterator<__tree_const_iterator<__value_type<usize, RangeStack>, Ptr<TreeNodeRangeStack>>>;

#[cfg(feature = "v8")]
pub type MapConstIteratorCodeEntryMapInfo =
    __map_const_iterator<__tree_const_iterator<__value_type<usize, CodeEntryMapInfo>, Ptr<TreeNodeCodeEntryMapInfo>>>;

#[cfg(feature = "v8")]
pub type MapConstIteratorJitAllocation =
    __map_const_iterator<__tree_const_iterator<__value_type<usize, JitAllocation>, Ptr<TreeNodeJitAllocation>>>;

#[cfg(feature = "v8")]
pub type MapConstIteratorJitPage =
    __map_const_iterator<__tree_const_iterator<__value_type<usize, Ptr<JitPage>>, Ptr<TreeNodeJitPage>>>;

#[cfg(feature = "v8")]
pub type MapConstIteratorWasmCodePtr =
    __map_const_iterator<__tree_const_iterator<__value_type<usize, Ptr<WasmCode>>, Ptr<TreeNodeWasmCode>>>;

#[cfg(feature = "unittests")]
pub type MapConstIteratorI32UseCounterFeature = __map_const_iterator<
    __tree_const_iterator<__value_type<UseCounterFeature, i32>, Ptr<TreeNodeI32UseCounterFeature>>,
>;

#[cfg(feature = "unittests")]
pub type MapConstIteratorI32MachineRepresentation = __map_const_iterator<
    __tree_const_iterator<__value_type<MachineRepresentation, i32>, Ptr<TreeNodeI32MachineRepresentation>>,
>;

#[cfg(feature = "v8")]
pub type MapConstIteratorI32InstructionOperand = __map_const_iterator<
    __tree_const_iterator<__value_type<InstructionOperand, i32>, Ptr<TreeNodeI32InstructionOperand>>,
>;

#[cfg(feature = "v8")]
pub type MapConstIteratorAssessment = __map_const_iterator<
    __tree_const_iterator<__value_type<InstructionOperand, Ptr<Assessment>>, Ptr<TreeNodeAssessment>>,
>;

#[cfg(feature = "v8")]
pub type MapConstIteratorFieldInfo = __map_const_iterator<
    __tree_const_iterator<__value_type<Ptr<Node>, CsaLoadEliminationFieldInfo>, Ptr<TreeNodeFieldInfo>>,
>;

#[cfg(feature = "v8")]
pub type MapConstIteratorFieldInfo_2 = __map_const_iterator<
    __tree_const_iterator<__value_type<Ptr<Node>, LoadEliminationFieldInfo>, Ptr<TreeNodeFieldInfo_2>>,
>;

#[cfg(feature = "v8")]
pub type MapConstIteratorFieldOrElementValue = __map_const_iterator<
    __tree_const_iterator<__value_type<Ptr<Node>, FieldOrElementValue>, Ptr<TreeNodeFieldOrElementValue>>,
>;

#[cfg(feature = "v8")]
pub type MapConstIteratorI32TopLevelLiveRange = __map_const_iterator<
    __tree_const_iterator<__value_type<Ptr<TopLevelLiveRange>, i32>, Ptr<TreeNodeI32TopLevelLiveRange>>,
>;

#[cfg(feature = "v8")]
pub type MapConstIteratorNode =
    __map_const_iterator<__tree_const_iterator<__value_type<Variable, Ptr<Node>>, Ptr<TreeNodeNodeVariable>>>;

#[cfg(feature = "unittests")]
pub type MapConstIteratorInterpreterStateKey = __map_const_iterator<
    __tree_const_iterator<__value_type<InterpreterStateKey, InterpreterStateKey>, Ptr<TreeNodeInterpreterStateKey>>,
>;

#[cfg(feature = "v8")]
pub type MapConstIteratorOpIndex =
    __map_const_iterator<__tree_const_iterator<__value_type<OpIndex, OpIndex>, Ptr<TreeNodeOpIndex>>>;

impl<T: Copy, U: Copy, V: Copy> __map_const_iterator<__tree_const_iterator<__value_type<T, U>, Ptr<V>>> {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i: __tree_const_iterator::new() } }

    #[inline]
    pub unsafe fn from___value_type(__i: __tree_const_iterator<__value_type<T, U>, Ptr<V>>) -> Self { Self { __i } }

    #[inline]
    pub unsafe fn from___value_type_tree_iterator(
        __i: __map_iterator<__tree_iterator<__value_type<T, U>, Ptr<V>>>,
    ) -> Self {
        Self { __i: __tree_const_iterator::from___tree_iterator(__i.__i) }
    }

    #[inline]
    pub unsafe fn deref(&self) -> Ptr<pair<T, U>>
    where
        __tree_const_iterator<__value_type<T, U>, Ptr<V>>: gtest_printers::Deref<pair<T, U>>,
    {
        <__tree_const_iterator<__value_type<T, U>, Ptr<V>> as gtest_printers::Deref<pair<T, U>>>::deref(&self.__i)
    }

    #[inline]
    pub unsafe fn arrow(&self) -> Ptr<pair<T, U>>
    where
        __tree_const_iterator<__value_type<T, U>, Ptr<V>>: gtest_printers::Deref<pair<T, U>>,
    {
        pointer_traits::<Ptr<pair<T, U>>>::pointer_to(
            <__tree_const_iterator<__value_type<T, U>, Ptr<V>> as gtest_printers::Deref<pair<T, U>>>::deref(&self.__i),
        )
    }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        self.__i.inc();
        self.p()
    }

    #[inline]
    pub unsafe fn post_inc(&self, p1: i32) -> Self {
        let t = *self;
        self.inc();
        t
    }

    #[inline]
    pub unsafe fn dec(&self) -> Ptr<Self> {
        self.__i.dec();
        self.p()
    }

    #[inline]
    pub unsafe fn post_dec(&self, p1: i32) -> Self {
        let t = *self;
        self.dec();
        t
    }
}

#[inline]
pub unsafe fn eq_tree_const_iterator<T: Copy, U: Copy, V: Copy>(
    __x: __map_const_iterator<__tree_const_iterator<__value_type<T, U>, Ptr<V>>>,
    __y: __map_const_iterator<__tree_const_iterator<__value_type<T, U>, Ptr<V>>>,
) -> bool {
    tree::eq_tree_const_iterator(__x.__i, __y.__i)
}

#[inline]
pub unsafe fn ne_tree_const_iterator<T: Copy, U: Copy, V: Copy>(
    __x: __map_const_iterator<__tree_const_iterator<__value_type<T, U>, Ptr<V>>>,
    __y: __map_const_iterator<__tree_const_iterator<__value_type<T, U>, Ptr<V>>>,
) -> bool {
    tree::ne_tree_const_iterator(__x.__i, __y.__i)
}

rt::leads!([T: Copy, U: Copy, V: Copy] __map_const_iterator<__tree_const_iterator<__value_type<T, U>, Ptr<V>>> => pair<T, U>, |this| this.arrow(), where __tree_const_iterator<__value_type<T, U>, Ptr<V>>: gtest_printers::Deref<pair<T, U>>);

impl<T: Copy, U: Copy, V: Copy> v8_maybe::New
    for __map_const_iterator<__tree_const_iterator<__value_type<T, U>, Ptr<V>>>
{
    #[inline(always)]
    unsafe fn new() -> Self { __map_const_iterator::<__tree_const_iterator<__value_type<T, U>, Ptr<V>>>::new() }
}

impl<T: Copy, U: Copy, V: Copy> NewWithWrapperTypeInfo<__tree_const_iterator<__value_type<T, U>, Ptr<V>>>
    for __map_const_iterator<__tree_const_iterator<__value_type<T, U>, Ptr<V>>>
{
    #[inline(always)]
    unsafe fn new(__i: __tree_const_iterator<__value_type<T, U>, Ptr<V>>) -> Self {
        __map_const_iterator::<__tree_const_iterator<__value_type<T, U>, Ptr<V>>>::from___value_type(__i)
    }
}

impl<T: Copy, U: Copy, V: Copy> EqUsize<__tree_const_iterator<__value_type<T, U>, Ptr<V>>>
    for __map_const_iterator<__tree_const_iterator<__value_type<T, U>, Ptr<V>>>
{
    #[inline(always)]
    unsafe fn eq(__x: Self, __y: Self) -> bool { eq_tree_const_iterator::<T, U, V>(__x, __y) }
}

impl<T: Copy, U: Copy, V: Copy> Ne<__tree_const_iterator<__value_type<T, U>, Ptr<V>>>
    for __map_const_iterator<__tree_const_iterator<__value_type<T, U>, Ptr<V>>>
{
    #[inline(always)]
    unsafe fn ne(__x: Self, __y: Self) -> bool { ne_tree_const_iterator::<T, U, V>(__x, __y) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map<_Key, _Tp, _Compare, _Allocator> {
    pub __tree: __tree<__value_type<_Key, _Tp>, __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>, _Allocator>,
    pub _of: PhantomData<(_Key, _Tp, _Compare, _Allocator)>,
}

#[cfg(feature = "benchmarks")]
pub type MapObjectTemplate = map<
    Ptr<WrapperTypeInfo>,
    Global<ObjectTemplate>,
    less<Ptr<WrapperTypeInfo>>,
    allocator<pair<Ptr<WrapperTypeInfo>, Global<ObjectTemplate>>>,
>;

#[cfg(feature = "torque_base")]
pub type MapSymbolFn = map<
    Option<unsafe fn(*mut Ptr<i8>) -> bool>,
    Symbol,
    less<Option<unsafe fn(*mut Ptr<i8>) -> bool>>,
    allocator<pair<Option<unsafe fn(*mut Ptr<i8>) -> bool>, Symbol>>,
>;

pub type MapStringConst = map<string, string, LessVoid, allocator<pair<string, string>>>;

#[cfg(feature = "v8")]
pub type MapMeasureUnit = map<string, MeasureUnit, LessVoid, allocator<pair<string, MeasureUnit>>>;

#[cfg(feature = "v8")]
pub type MapPageMemoryRegion =
    map<Ptr<u8>, Ptr<PageMemoryRegion>, less<Ptr<u8>>, allocator<pair<Ptr<u8>, Ptr<PageMemoryRegion>>>>;

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPairZoneAllocator<_Key, _Tp, _Compare, T> {
    pub __tree: __tree_2<
        __value_type<_Key, _Tp>,
        __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
        ZoneAllocator<pair<_Key, _Tp>>,
        ZoneAllocator<T>,
    >,
    pub _of: PhantomData<(_Key, _Tp, _Compare, T)>,
}

#[cfg(feature = "v8")]
pub type MapSourceTextModuleDescriptorEntry = MapPairZoneAllocator<
    Ptr<AstRawString>,
    Ptr<SourceTextModuleDescriptorEntry>,
    less<Ptr<AstRawString>>,
    TreeNodeSourceTextModuleDescriptorEntry,
>;

#[cfg(feature = "v8")]
pub type MapAstRawString = MapPairZoneAllocator<
    Ptr<AstRawString>,
    pair<Ptr<AstRawString>, ScannerLocation>,
    ImportAttributesKeyComparer,
    TreeNodeAstRawString,
>;

#[cfg(feature = "torque_base")]
pub type MapStringBasicStringExternMacro =
    map<Ptr<ExternMacro>, string, less<Ptr<ExternMacro>>, allocator<pair<Ptr<ExternMacro>, string>>>;

pub type MapU8Ptr =
    map<Ptr<Ptr<rt::c_void>>, Ptr<u8>, less<Ptr<Ptr<rt::c_void>>>, allocator<pair<Ptr<Ptr<rt::c_void>>, Ptr<u8>>>>;

#[cfg(feature = "cctest")]
pub type MapCodeEventEntry =
    map<Ptr<rt::c_void>, CodeEventEntry, less<Ptr<rt::c_void>>, allocator<pair<Ptr<rt::c_void>, CodeEventEntry>>>;

#[cfg(feature = "testing")]
pub type MapMockObjectState =
    map<Ptr<rt::c_void>, MockObjectState, less<Ptr<rt::c_void>>, allocator<pair<Ptr<rt::c_void>, MockObjectState>>>;

#[cfg(feature = "v8")]
pub type MapU32F64 = MapPairZoneAllocator<f64, u32, less<f64>, TreeNodeU32F64>;

#[cfg(feature = "v8")]
pub type MapOsrScopeState = MapPairZoneAllocator<i32, OsrScopeState, less<i32>, TreeNodeOsrScopeState>;

#[cfg(feature = "benchmarks")]
pub type MapPerFamilyRunReports = map<i32, PerFamilyRunReports, less<i32>, allocator<pair<i32, PerFamilyRunReports>>>;

#[cfg(feature = "unittests")]
pub type MapInstruction = map<i32, Ptr<Instruction>, less<i32>, allocator<pair<i32, Ptr<Instruction>>>>;

#[cfg(feature = "testing")]
pub type MapDevToolsSession =
    map<i32, BasicPersistent<DevToolsSession, StrongPersistentPolicy>, less<i32>, AllocatorI32DevToolsSession>;

#[cfg(feature = "v8")]
pub type MapStackSegment = map<i32, StackSegment, less<i32>, allocator<pair<i32, StackSegment>>>;

pub type MapI32I32Allocator = map<i32, i32, less<i32>, allocator<pair<i32, i32>>>;

#[cfg(feature = "v8")]
pub type MapI32I32ZoneAllocator = MapPairZoneAllocator<i32, i32, less<i32>, TreeNodeI32I32ValueType>;

pub type MapI32Pair = map<i32, pair<i32, i32>, less<i32>, AllocatorI32I32Pair>;

pub type MapStringBasicStringI32 = map<i32, string, less<i32>, allocator<pair<i32, string>>>;

pub type MapI32UnorderedSet = map<i32, UnorderedSetI32EqualTo, less<i32>, allocator<pair<i32, UnorderedSetI32EqualTo>>>;

#[cfg(feature = "testing")]
pub type MapContextVector = map<i32, VectorContextGlobal, less<i32>, allocator<pair<i32, VectorContextGlobal>>>;

pub type MapU32I32Allocator = map<i32, u32, less<i32>, allocator<pair<i32, u32>>>;

#[cfg(feature = "unittests")]
pub type MapU32I32ZoneAllocator = MapPairZoneAllocator<i32, u32, less<i32>, TreeNodeU32I32>;

pub type MapUsizeI32 = map<i32, usize, less<i32>, allocator<pair<i32, usize>>>;

#[cfg(feature = "unittests")]
pub type MapI32MoveOnlyType = map<i32, MoveOnlyType<i32>, less<i32>, allocator<pair<i32, MoveOnlyType<i32>>>>;

#[cfg(feature = "v8")]
pub type MapCaseClause = map<i32, Ptr<CaseClause>, less<i32>, allocator<pair<i32, Ptr<CaseClause>>>>;

#[cfg(feature = "v8")]
pub type MapScript = map<i32, Handle_2<Script>, less<i32>, allocator<pair<i32, Handle_2<Script>>>>;

#[cfg(feature = "v8")]
pub type MapJumpInfo = map<i32, JumpInfo, less<i32>, allocator<pair<i32, JumpInfo>>>;

#[cfg(feature = "unittests")]
pub type MapMutablePage = map<i32, Ptr<MutablePage>, less<i32>, allocator<pair<i32, Ptr<MutablePage>>>>;

#[cfg(feature = "v8")]
pub type MapI32ZoneMap = MapPairZoneAllocator<i32, Ptr<ZoneMap<i32, Ptr<BasicBlock>>>, less<i32>, TreeNodeI32ZoneMap>;

#[cfg(feature = "v8")]
pub type MapBasicBlock = MapPairZoneAllocator<i32, Ptr<BasicBlock>, less<i32>, TreeNodeBasicBlock>;

#[cfg(feature = "v8")]
pub type MapBytecodeGraphBuilderEnvironment =
    MapPairZoneAllocator<i32, Ptr<BytecodeGraphBuilderEnvironment>, less<i32>, TreeNodeBytecodeGraphBuilderEnvironment>;

#[cfg(feature = "unittests")]
pub type MapConstant = map<i32, Constant, less<i32>, allocator<pair<i32, Constant>>>;

#[cfg(feature = "v8")]
pub type MapInductionVariable = MapPairZoneAllocator<i32, Ptr<InductionVariable>, less<i32>, TreeNodeInductionVariable>;

#[cfg(feature = "v8")]
pub type MapNodePersistentMapI32 =
    MapPairZoneAllocator<i32, PersistentMap<Ptr<Node>, FieldOrElementValue>, less<i32>, TreeNodeNodePersistentMapI32>;

#[cfg(feature = "v8")]
pub type MapPhiMapValue = MapPairZoneAllocator<i32, Ptr<PhiMapValue>, less<i32>, TreeNodePhiMapValue>;

#[cfg(feature = "unittests")]
pub type MapBlock = map<i32, Ptr<Block>, less<i32>, allocator<pair<i32, Ptr<Block>>>>;

#[cfg(feature = "v8")]
pub type MapContextScopeInfo = MapPairZoneAllocator<i32, ContextScopeInfo, less<i32>, TreeNodeContextScopeInfo>;

#[cfg(feature = "v8")]
pub type MapInt32Constant = MapPairZoneAllocator<i32, Ptr<Int32Constant>, less<i32>, TreeNodeInt32Constant>;

#[cfg(feature = "v8")]
pub type MapSmiConstant = MapPairZoneAllocator<i32, Ptr<SmiConstant>, less<i32>, TreeNodeSmiConstant>;

#[cfg(feature = "v8")]
pub type MapTaggedIndexConstant =
    MapPairZoneAllocator<i32, Ptr<TaggedIndexConstant>, less<i32>, TreeNodeTaggedIndexConstant>;

#[cfg(feature = "v8")]
pub type MapPerContextData = map<
    i32,
    V8ConsoleMessageStoragePerContextData,
    less<i32>,
    allocator<pair<i32, V8ConsoleMessageStoragePerContextData>>,
>;

#[cfg(feature = "v8")]
pub type MapV8InspectorSessionImpl =
    map<i32, Ptr<V8InspectorSessionImpl>, less<i32>, allocator<pair<i32, Ptr<V8InspectorSessionImpl>>>>;

#[cfg(feature = "v8")]
pub type MapProtocolPromiseHandler = map<
    isize,
    unique_ptr<ProtocolPromiseHandler, default_delete<ProtocolPromiseHandler>>,
    less<isize>,
    allocator<PairIsizeConst>,
>;

#[cfg(feature = "v8")]
pub type MapIntPtrConstant = MapPairZoneAllocator<isize, Ptr<IntPtrConstant>, less<isize>, TreeNodeIntPtrConstant>;

#[cfg(feature = "v8")]
pub type MapLabelArray = MapPairZoneAllocator<array<usize, 4>, Label, less<array<usize, 4>>, TreeNodeLabelArray>;

#[cfg(feature = "v8")]
pub type MapF64 = map<pair<i32, String16>, f64, less<pair<i32, String16>>, AllocatorI32PairF64>;

#[cfg(feature = "v8")]
pub type MapI32I32Pair = map<pair<i32, String16>, i32, less<pair<i32, String16>>, AllocatorI32PairI32String16>;

pub type MapI32Isize = map<pair<isize, isize>, i32, less<pair<isize, isize>>, AllocatorIsize>;

#[cfg(feature = "shell")]
pub type MapModuleStringPair =
    map<pair<string, ModuleType>, Global<Module>, less<pair<string, ModuleType>>, allocator<PairStringPairConstModule>>;

#[cfg(feature = "shell")]
pub type MapObject =
    map<pair<string, ModuleType>, Global<Object>, less<pair<string, ModuleType>>, allocator<PairStringPairConstObject>>;

#[cfg(feature = "shell")]
pub type MapCachedData = map<
    pair<string, ScriptType>,
    unique_ptr<CachedData, default_delete<CachedData>>,
    less<pair<string, ScriptType>>,
    allocator<PairStringPairConstCachedData>,
>;

pub type MapBoolUsizePair = map<pair<usize, usize>, bool, less<pair<usize, usize>>, AllocatorUsizePairBool>;

pub type MapU32UsizePair = map<pair<usize, usize>, u32, less<pair<usize, usize>>, AllocatorUsizePairU32>;

#[cfg(feature = "v8")]
pub type MapLabelPair = MapPairZoneAllocator<pair<usize, usize>, Label, less<pair<usize, usize>>, TreeNodeLabelPair>;

#[cfg(feature = "v8")]
pub type MapBranchCondition = MapPairZoneAllocator<
    pair<Ptr<Node>, usize>,
    BranchCondition,
    less<pair<Ptr<Node>, usize>>,
    TreeNodeBranchCondition,
>;

#[cfg(feature = "v8")]
pub type MapNodeWithType =
    MapPairZoneAllocator<pair<Ptr<Node>, usize>, NodeWithType, less<pair<Ptr<Node>, usize>>, TreeNodeNodeWithType>;

#[cfg(feature = "v8")]
pub type MapInstructionOperand = MapPairZoneAllocator<
    pair<Ptr<ParallelMove>, InstructionOperand>,
    InstructionOperand,
    DelayedInsertionMapCompare,
    TreeNodeInstructionOperand,
>;

#[cfg(feature = "shell")]
pub type MapContextPair = map<
    shared_ptr<Worker>,
    pair<Global<Context>, Global<Function>>,
    less<shared_ptr<Worker>>,
    allocator<PairWorkerConst>,
>;

#[cfg(feature = "cctest")]
pub type CcTestMapType = map<string, Ptr<CcTest>, less<string>, allocator<pair<string, Ptr<CcTest>>>>;

#[cfg(feature = "benchmarks")]
pub type MapCounterStat = map<string, CounterStat, less<string>, allocator<pair<string, CounterStat>>>;

#[cfg(feature = "unittests")]
pub type MapValueString = map<string, Value, less<string>, allocator<pair<string, Value>>>;

#[cfg(feature = "benchmarks")]
pub type UserCounters = map<string, Counter, less<string>, allocator<pair<string, Counter>>>;

#[cfg(feature = "torque_base")]
pub type MapJsonObject = map<string, Ptr<JsonObject>, less<string>, allocator<pair<string, Ptr<JsonObject>>>>;

#[cfg(feature = "torque_base")]
pub type MapAggregateType = map<string, Ptr<AggregateType>, less<string>, allocator<pair<string, Ptr<AggregateType>>>>;

#[cfg(feature = "torque_base")]
pub type MapClassType = map<string, Ptr<ClassType>, less<string>, allocator<pair<string, Ptr<ClassType>>>>;

pub type MapI32String = map<string, i32, less<string>, allocator<pair<string, i32>>>;

#[cfg(feature = "redline")]
pub type MapSelectorRegistryEntry =
    map<string, SelectorRegistryEntry<Program>, less<string>, allocator<pair<string, SelectorRegistryEntry<Program>>>>;

#[cfg(feature = "redline")]
pub type MapSelectorRegistryEntry_2 = map<
    string,
    SelectorRegistryEntry<Generator>,
    less<string>,
    allocator<pair<string, SelectorRegistryEntry<Generator>>>,
>;

#[cfg(feature = "redline")]
pub type MapSelectorRegistryEntry_3 =
    map<string, SelectorRegistryEntry<Mutator>, less<string>, allocator<pair<string, SelectorRegistryEntry<Mutator>>>>;

pub type MapStringMapUsize = map<string, MapUsizeString, less<string>, allocator<pair<string, MapUsizeString>>>;

#[cfg(feature = "torque_base")]
pub type MapStringMapSourcePosition =
    map<string, MapSourcePosition, less<string>, allocator<pair<string, MapSourcePosition>>>;

pub type MapUsizePairString = map<string, pair<usize, usize>, less<string>, AllocatorStringPairUsize>;

#[cfg(feature = "torque_base")]
pub type MapAnnotationParameter =
    map<string, pair<AnnotationParameter, SourcePosition>, less<string>, AllocatorStringPairAnnotationParameter>;

pub type MapStringBasicStringString = map<string, string, less<string>, allocator<pair<string, string>>>;

#[cfg(feature = "v8")]
pub type MapCalendar =
    map<string, unique_ptr<Calendar, default_delete<Calendar>>, less<string>, allocator<PairStringBasicStringCalendar>>;

#[cfg(feature = "v8")]
pub type MapDateTimePatternGenerator = map<
    string,
    unique_ptr<DateTimePatternGenerator, default_delete<DateTimePatternGenerator>>,
    less<string>,
    allocator<PairStringBasicStringDateTimePatternGenerator>,
>;

#[cfg(feature = "v8")]
pub type MapSimpleDateFormat = map<
    string,
    unique_ptr<SimpleDateFormat, default_delete<SimpleDateFormat>>,
    less<string>,
    allocator<PairStringBasicStringSimpleDateFormat>,
>;

pub type MapI32VectorUniquePtr = map<
    string,
    UniquePtrI32VectorDefaultDelete,
    less<string>,
    allocator<pair<string, UniquePtrI32VectorDefaultDelete>>,
>;

pub type MapSyncPointState = map<
    string,
    unique_ptr<SyncPointState, default_delete<SyncPointState>>,
    LessVoid,
    allocator<PairStringBasicStringSyncPointState>,
>;

#[cfg(feature = "unittests")]
pub type MapGcHistogram = map<
    string,
    unique_ptr<GcHistogram, default_delete<GcHistogram>>,
    less<string>,
    allocator<PairStringBasicStringGcHistogram>,
>;

#[cfg(feature = "torque_base")]
pub type MapExternMacro = map<
    string,
    vector<Ptr<ExternMacro>, allocator<Ptr<ExternMacro>>>,
    less<string>,
    allocator<PairStringBasicStringExternMacro>,
>;

#[cfg(feature = "redline")]
pub type MapHit = map<string, vector<Hit, allocator<Hit>>, less<string>, allocator<PairStringBasicStringHit>>;

#[cfg(feature = "testing")]
pub type MapTypeParameterizedTestSuiteInfo =
    map<string, TypeParameterizedTestSuiteInfo, less<string>, allocator<pair<string, TypeParameterizedTestSuiteInfo>>>;

pub type MapUsizeString = map<string, usize, less<string>, allocator<pair<string, usize>>>;

#[cfg(feature = "unittests")]
pub type MapExportSnapshot = map<string, ExportSnapshot, less<string>, allocator<pair<string, ExportSnapshot>>>;

#[cfg(feature = "unittests")]
pub type MapModuleStringBasicString =
    map<string, Global<Module>, less<string>, allocator<pair<string, Global<Module>>>>;

pub type MapTimeTicks = map<string, TimeTicks, less<string>, allocator<pair<string, TimeTicks>>>;

#[cfg(feature = "v8")]
pub type MapOrderedStats = map<string, OrderedStats, less<string>, allocator<pair<string, OrderedStats>>>;

#[cfg(feature = "v8")]
pub type MapPhaseStats = map<string, PhaseStats, less<string>, allocator<pair<string, PhaseStats>>>;

#[cfg(feature = "cctest")]
pub type MapSymbolInfo = map<string, SymbolInfo, less<string>, allocator<pair<string, SymbolInfo>>>;

#[cfg(feature = "unittests")]
pub type MapCapturedOperation =
    map<string, CapturedOperation, less<string>, allocator<pair<string, CapturedOperation>>>;

#[cfg(feature = "torque_base")]
pub type MapBitFieldStructDeclaration =
    map<string, Ptr<BitFieldStructDeclaration>, less<string>, allocator<pair<string, Ptr<BitFieldStructDeclaration>>>>;

#[cfg(feature = "torque_base")]
pub type MapLocalValue = map<string, LocalValue, less<string>, allocator<pair<string, LocalValue>>>;

#[cfg(feature = "torque_base")]
pub type MapSourceId = map<string, SourceId, less<string>, allocator<pair<string, SourceId>>>;

#[cfg(feature = "torque_base")]
pub type MapSourcePosition = map<string, SourcePosition, less<string>, allocator<pair<string, SourcePosition>>>;

#[cfg(feature = "torque_base")]
pub type MapSymbolString = map<string, Symbol, less<string>, allocator<pair<string, Symbol>>>;

#[cfg(feature = "torque_base")]
pub type MapVisitResult = map<string, VisitResult, less<string>, allocator<pair<string, VisitResult>>>;

#[cfg(feature = "torque_base")]
pub type JsonObject = map<string, JsonValue, less<string>, allocator<pair<string, JsonValue>>>;

#[cfg(feature = "unittests")]
pub type MapCanonicalTypeIndex =
    map<string, CanonicalTypeIndex, less<string>, allocator<pair<string, CanonicalTypeIndex>>>;

pub type MapI32StringView = map<string_view, i32, less<string_view>, allocator<pair<string_view, i32>>>;

#[cfg(feature = "v8")]
pub type MapI32SlotKind = MapPairZoneAllocator<
    tuple<SlotKind, i32, Ptr<rt::c_void>>,
    i32,
    less<tuple<SlotKind, i32, Ptr<rt::c_void>>>,
    __tree_node<ValueTypeI32, PairSlotKindConst>,
>;

#[cfg(feature = "testing")]
pub type MapModuleU16 =
    map<vector<u16, allocator<u16>>, Global<Module>, less<vector<u16, allocator<u16>>>, allocator<PairU16Const>>;

pub type MapU8 = map<u8, u8, less<u8>, allocator<pair<u8, u8>>>;

#[cfg(feature = "v8")]
pub type MapBoolU32 = MapPairZoneAllocator<u32, bool, less<u32>, TreeNodeBoolU32>;

pub type MapI32U32 = map<u32, i32, less<u32>, allocator<pair<u32, i32>>>;

#[cfg(feature = "mksnapshot")]
pub type MapRootIndex = map<u32, list<RootIndex, allocator<RootIndex>>, less<u32>, allocator<PairU32ConstRootIndex>>;

pub type MapStringBasicStringU32 = map<u32, string, less<u32>, allocator<pair<u32, string>>>;

pub type MapU32PairU8 = map<u32, VectorU32PairU8, less<u32>, allocator<pair<u32, VectorU32PairU8>>>;

#[cfg(feature = "v8")]
pub type MapU32PairCallTargetVector =
    map<u32, VectorU32PairCallTargetVector, less<u32>, allocator<pair<u32, VectorU32PairCallTargetVector>>>;

#[cfg(feature = "v8")]
pub type MapI8 = map<u32, VectorI8UniqueArray, less<u32>, allocator<pair<u32, VectorI8UniqueArray>>>;

pub type MapU32U32 = map<u32, u32, less<u32>, allocator<pair<u32, u32>>>;

#[cfg(feature = "v8")]
pub type MapInliningTree = MapPairZoneAllocator<u32, Vector<Ptr<InliningTree>>, less<u32>, TreeNodeInliningTree>;

#[cfg(feature = "v8")]
pub type MapNodeObservation = MapPairZoneAllocator<u32, Ptr<NodeObservation>, less<u32>, TreeNodeNodeObservation>;

#[cfg(feature = "v8")]
pub type MapNodePersistentMapU32 = MapPairZoneAllocator<
    u32,
    PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>,
    less<u32>,
    TreeNodeNodePersistentMapU32,
>;

#[cfg(feature = "v8")]
pub type MapUint32Constant = MapPairZoneAllocator<u32, Ptr<Uint32Constant>, less<u32>, TreeNodeUint32Constant>;

#[cfg(feature = "v8")]
pub type MapMovableLabel = MapPairZoneAllocator<u32, MovableLabel, less<u32>, TreeNodeMovableLabel>;

#[cfg(feature = "v8")]
pub type MapNameMap = map<u32, NameMap, less<u32>, allocator<pair<u32, NameMap>>>;

#[cfg(feature = "v8")]
pub type CompilationPriorities = map<u32, CompilationPriority, less<u32>, allocator<pair<u32, CompilationPriority>>>;

#[cfg(feature = "v8")]
pub type MapWireBytesRef = map<u32, WireBytesRef, less<u32>, allocator<pair<u32, WireBytesRef>>>;

pub type MapBoolUsize = map<usize, bool, less<usize>, allocator<pair<usize, bool>>>;

#[cfg(feature = "redline")]
pub type MapSignatureInfo = map<usize, SignatureInfo, less<usize>, allocator<pair<usize, SignatureInfo>>>;

#[cfg(feature = "v8")]
pub type MapUsizePairUsize = map<usize, pair<usize, Ptr<NativeModule>>, less<usize>, AllocatorUsize>;

#[cfg(feature = "v8")]
pub type MapAllocationNode = map<
    usize,
    unique_ptr<AllocationNode, default_delete<AllocationNode>>,
    less<usize>,
    allocator<PairUsizeConstAllocationNode>,
>;

#[cfg(feature = "v8")]
pub type MapWasmCodeUniquePtr =
    map<usize, unique_ptr<WasmCode, default_delete<WasmCode>>, less<usize>, allocator<PairUsizeConstWasmCode>>;

pub type MapUsizeVector = map<usize, vector<usize, allocator<usize>>, less<usize>, allocator<PairUsizeConstUsize>>;

pub type MapU32UsizeAllocator = map<usize, u32, less<usize>, allocator<pair<usize, u32>>>;

pub type MapUsizeUsize = map<usize, usize, less<usize>, allocator<pair<usize, usize>>>;

#[cfg(feature = "unittests")]
pub type MapUsizeMoveOnlyType =
    map<usize, MoveOnlyType<usize>, less<usize>, allocator<pair<usize, MoveOnlyType<usize>>>>;

#[cfg(feature = "v8")]
pub type MapRangeStack = map<usize, RangeStack, less<usize>, allocator<pair<usize, RangeStack>>>;

#[cfg(feature = "v8")]
pub type MapJitAllocation = map<usize, JitAllocation, less<usize>, StlAllocator<pair<usize, JitAllocation>>>;

#[cfg(feature = "v8")]
pub type MapJitPage = map<usize, Ptr<JitPage>, less<usize>, StlAllocator<pair<usize, Ptr<JitPage>>>>;

pub type MapWasmCodePointer = map<usize, WasmCodePointer, less<usize>, allocator<pair<usize, WasmCodePointer>>>;

#[cfg(feature = "v8")]
pub type MapFloat64Constant = MapPairZoneAllocator<usize, Ptr<Float64Constant>, less<usize>, TreeNodeFloat64Constant>;

#[cfg(feature = "v8")]
pub type MapHeapConstantUsize = MapPairZoneAllocator<usize, Ptr<HeapConstant>, less<usize>, TreeNodeHeapConstantUsize>;

#[cfg(feature = "v8")]
pub type MapHoleyFloat64Constant =
    MapPairZoneAllocator<usize, Ptr<HoleyFloat64Constant>, less<usize>, TreeNodeHoleyFloat64Constant>;

#[cfg(feature = "v8")]
pub type MapWasmCodePtr = map<usize, Ptr<WasmCode>, less<usize>, allocator<pair<usize, Ptr<WasmCode>>>>;

#[cfg(feature = "shell")]
pub type MapFunction =
    map<Ptr<Isolate>, pair<Global<Function>, Global<Context>>, less<Ptr<Isolate>>, allocator<PairIsolateConstFunction>>;

#[cfg(feature = "v8")]
pub type MapDefaultForegroundTaskRunner = map<
    Ptr<Isolate>,
    shared_ptr<DefaultForegroundTaskRunner>,
    less<Ptr<Isolate>>,
    allocator<pair<Ptr<Isolate>, shared_ptr<DefaultForegroundTaskRunner>>>,
>;

#[cfg(feature = "v8")]
pub type WasmCompileControlsMap =
    map<Ptr<Isolate>, WasmCompileControls, less<Ptr<Isolate>>, allocator<pair<Ptr<Isolate>, WasmCompileControls>>>;

#[cfg(feature = "unittests")]
pub type MapI32UseCounterFeature =
    map<UseCounterFeature, i32, less<UseCounterFeature>, allocator<pair<UseCounterFeature, i32>>>;

#[cfg(feature = "v8")]
pub type MapTree = MapPairZoneAllocator<Vector<u32>, Ptr<Tree>, CharacterClassStringLess, TreeNodeTree>;

#[cfg(feature = "v8")]
pub type MapHeadAndTailIsolate = map<
    Ptr<isolate::Isolate>,
    HeadAndTail,
    less<Ptr<isolate::Isolate>>,
    allocator<pair<Ptr<isolate::Isolate>, HeadAndTail>>,
>;

#[cfg(feature = "v8")]
pub type MapI32Vector = map<Ptr<Label>, vector<i32, allocator<i32>>, less<Ptr<Label>>, allocator<PairLabelConst>>;

#[cfg(feature = "unittests")]
pub type MapI32MachineRepresentation =
    map<MachineRepresentation, i32, less<MachineRepresentation>, allocator<pair<MachineRepresentation, i32>>>;

#[cfg(feature = "unittests")]
pub type MapAllocatedOperandVector = map<
    MachineRepresentation,
    vector<AllocatedOperand, allocator<AllocatedOperand>>,
    less<MachineRepresentation>,
    allocator<PairMachineRepresentationConstAllocatedOperand>,
>;

#[cfg(feature = "unittests")]
pub type MapConstantOperand = map<
    MachineRepresentation,
    vector<ConstantOperand, allocator<ConstantOperand>>,
    less<MachineRepresentation>,
    allocator<PairMachineRepresentationConstConstantOperand>,
>;

#[cfg(feature = "v8")]
pub type MapRootConstant = MapPairZoneAllocator<RootIndex, Ptr<RootConstant>, less<RootIndex>, TreeNodeRootConstant>;

#[cfg(feature = "v8")]
pub type MapU32Smi = MapPairZoneAllocator<TaggedSmi, u32, less<TaggedSmi>, TreeNodeU32Smi>;

#[cfg(feature = "v8")]
pub type MapUsizeZone = map<Ptr<Zone>, usize, less<Ptr<Zone>>, allocator<pair<Ptr<Zone>, usize>>>;

#[cfg(feature = "v8")]
pub type MapAstNodeSourceRanges =
    MapPairZoneAllocator<Ptr<ZoneObject>, Ptr<AstNodeSourceRanges>, less<Ptr<ZoneObject>>, TreeNodeAstNodeSourceRanges>;

#[cfg(feature = "v8")]
pub type MapMigrateMovesDummy =
    MapPairZoneAllocator<MoveKey, MigrateMovesDummy, less<MoveKey>, TreeNodeMigrateMovesDummy>;

#[cfg(feature = "v8")]
pub type MapUsizeMoveKey = MapPairZoneAllocator<MoveKey, usize, less<MoveKey>, TreeNodeUsizeMoveKey>;

#[cfg(feature = "v8")]
pub type MapNodeBasicBlock =
    MapPairZoneAllocator<Ptr<BasicBlock>, Ptr<Node>, less<Ptr<BasicBlock>>, TreeNodeNodeBasicBlock>;

#[cfg(feature = "v8")]
pub type MapNodeVector = map<
    Ptr<CodeAssemblerVariableImpl>,
    vector<Ptr<Node>, allocator<Ptr<Node>>>,
    ImplComparator,
    allocator<PairCodeAssemblerVariableImplConst>,
>;

#[cfg(feature = "v8")]
pub type MapNodeCodeAssemblerVariableImpl = map<
    Ptr<CodeAssemblerVariableImpl>,
    Ptr<Node>,
    ImplComparator,
    allocator<pair<Ptr<CodeAssemblerVariableImpl>, Ptr<Node>>>,
>;

#[cfg(feature = "v8")]
pub type MapHeapConstantHeapObjectRef =
    MapPairZoneAllocator<HeapObjectRef, Ptr<HeapConstant>, less<HeapObjectRef>, TreeNodeHeapConstantHeapObjectRef>;

#[cfg(feature = "v8")]
pub type MapTrustedConstant =
    MapPairZoneAllocator<HeapObjectRef, Ptr<TrustedConstant>, less<HeapObjectRef>, TreeNodeTrustedConstant>;

#[cfg(feature = "v8")]
pub type MapUsePosition =
    MapPairZoneAllocator<Ptr<InstructionOperand>, Ptr<UsePosition>, less<Ptr<InstructionOperand>>, TreeNodeUsePosition>;

#[cfg(feature = "unittests")]
pub type MapMachineRepresentation = map<
    InstructionOperand,
    MachineRepresentation,
    CompareOperandModuloType,
    allocator<pair<InstructionOperand, MachineRepresentation>>,
>;

#[cfg(feature = "v8")]
pub type MapMapRefZoneVector = MapPairZoneAllocator<MapRef, ZoneVector<MapRef>, less<MapRef>, TreeNodeMapRefZoneVector>;

#[cfg(feature = "v8")]
pub type MapMapRefZoneCompactSet =
    MapPairZoneAllocator<Ptr<Node>, ZoneCompactSet<MapRef>, less<Ptr<Node>>, TreeNodeMapRefZoneCompactSet>;

#[cfg(feature = "v8")]
pub type MapNodeVector_2 = MapPairZoneAllocator<Ptr<Node>, NodeVector, less<Ptr<Node>>, TreeNodeNodeVector>;

#[cfg(feature = "v8")]
pub type MapFieldInfo =
    MapPairZoneAllocator<Ptr<Node>, CsaLoadEliminationFieldInfo, less<Ptr<Node>>, TreeNodeFieldInfo>;

#[cfg(feature = "v8")]
pub type MapFieldInfo_2 =
    MapPairZoneAllocator<Ptr<Node>, LoadEliminationFieldInfo, less<Ptr<Node>>, TreeNodeFieldInfo_2>;

#[cfg(feature = "v8")]
pub type MapNodePersistentMapNodeFieldInfo = MapPairZoneAllocator<
    Ptr<Node>,
    PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>,
    less<Ptr<Node>>,
    TreeNodeNodePersistentMapNodeFieldInfo,
>;

#[cfg(feature = "v8")]
pub type MapNodePersistentMapNodeFieldOrElementValue = MapPairZoneAllocator<
    Ptr<Node>,
    PersistentMap<Ptr<Node>, FieldOrElementValue>,
    less<Ptr<Node>>,
    TreeNodeNodePersistentMapNodeFieldOrElementValue,
>;

#[cfg(feature = "v8")]
pub type MapFieldOrElementValue =
    MapPairZoneAllocator<Ptr<Node>, FieldOrElementValue, less<Ptr<Node>>, TreeNodeFieldOrElementValue>;

#[cfg(feature = "v8")]
pub type MapBlockAssessments =
    MapPairZoneAllocator<RpoNumber, Ptr<BlockAssessments>, less<RpoNumber>, TreeNodeBlockAssessments>;

#[cfg(feature = "v8")]
pub type MapDelayedAssessments =
    MapPairZoneAllocator<RpoNumber, Ptr<DelayedAssessments>, less<RpoNumber>, TreeNodeDelayedAssessments>;

#[cfg(feature = "v8")]
pub type MapChooseOneOfTwoPredecessorStatesDummy = MapPairZoneAllocator<
    Ptr<TopLevelLiveRange>,
    ChooseOneOfTwoPredecessorStatesDummy,
    less<Ptr<TopLevelLiveRange>>,
    TreeNodeChooseOneOfTwoPredecessorStatesDummy,
>;

#[cfg(feature = "v8")]
pub type MapI32TopLevelLiveRange =
    MapPairZoneAllocator<Ptr<TopLevelLiveRange>, i32, less<Ptr<TopLevelLiveRange>>, TreeNodeI32TopLevelLiveRange>;

#[cfg(feature = "v8")]
pub type MapAllocatedOperandPtr = MapPairZoneAllocator<
    Ptr<TopLevelLiveRange>,
    Ptr<AllocatedOperand>,
    less<Ptr<TopLevelLiveRange>>,
    TreeNodeAllocatedOperand,
>;

#[cfg(feature = "v8")]
pub type MapNodeVariable = MapPairZoneAllocator<Variable, Ptr<Node>, less<Variable>, TreeNodeNodeVariable>;

#[cfg(feature = "unittests")]
pub type MapInterpreterStateKey = map<
    InterpreterStateKey,
    InterpreterStateKey,
    less<InterpreterStateKey>,
    allocator<pair<InterpreterStateKey, InterpreterStateKey>>,
>;

#[cfg(feature = "v8")]
pub type MapUsizeOpIndex = MapPairZoneAllocator<OpIndex, usize, less<OpIndex>, TreeNodeUsizeOpIndex>;

#[cfg(feature = "v8")]
pub type MapOpIndexMap = map<
    OpIndex,
    SmallMapMap<select_equal_key_equal_key<MapOpIndex>, OpIndex>,
    less<OpIndex>,
    allocator<PairOpIndexConst>,
>;

#[cfg(feature = "v8")]
pub type MapOpIndex = map<OpIndex, OpIndex, less<OpIndex>, allocator<pair<OpIndex, OpIndex>>>;

#[cfg(feature = "v8")]
pub type MapInlinedAllocation = MapPairZoneAllocator<
    Ptr<InlinedAllocation>,
    SmallZoneVector<Ptr<InlinedAllocation>, 2>,
    less<Ptr<InlinedAllocation>>,
    TreeNodeInlinedAllocation,
>;

#[cfg(feature = "v8")]
pub type MapBoundsCheckInfo =
    MapPairZoneAllocator<Ptr<ValueNode>, BoundsCheckInfo, less<Ptr<ValueNode>>, TreeNodeBoundsCheckInfo>;

#[cfg(feature = "v8")]
pub type MapRange = MapPairZoneAllocator<Ptr<ValueNode>, Range, less<Ptr<ValueNode>>, TreeNodeRange>;

#[cfg(feature = "v8")]
pub type MapI32ZoneList = MapPairZoneAllocator<
    Ptr<Capture>,
    Ptr<ZoneList<i32>>,
    CaptureNameLess<u8, { ParseMode::BuildAST as i32 }>,
    TreeNodeI32ZoneList,
>;

#[cfg(feature = "v8")]
pub type MapI32ZoneList_2 = MapPairZoneAllocator<
    Ptr<Capture>,
    Ptr<ZoneList<i32>>,
    CaptureNameLess<u8, { ParseMode::VerifySyntax as i32 }>,
    TreeNodeI32ZoneList,
>;

#[cfg(feature = "v8")]
pub type MapI32ZoneList_3 = MapPairZoneAllocator<
    Ptr<Capture>,
    Ptr<ZoneList<i32>>,
    CaptureNameLess<u16, { ParseMode::BuildAST as i32 }>,
    TreeNodeI32ZoneList,
>;

#[cfg(feature = "v8")]
pub type MapI32ZoneList_4 = MapPairZoneAllocator<
    Ptr<Capture>,
    Ptr<ZoneList<i32>>,
    CaptureNameLess<u16, { ParseMode::VerifySyntax as i32 }>,
    TreeNodeI32ZoneList,
>;

#[cfg(feature = "torque_base")]
pub type MapInstanceTypeTree = map<
    Ptr<InstanceTypeTree>,
    unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>,
    CompareUnconstrainedTypes,
    allocator<PairInstanceTypeTree>,
>;

#[cfg(feature = "torque_base")]
pub type MapStringBasicStringDefinitionLocation =
    map<DefinitionLocation, string, less<DefinitionLocation>, allocator<pair<DefinitionLocation, string>>>;

#[cfg(feature = "torque_base")]
pub type MapSourceIdSet = map<SourceId, SetSourceId, less<SourceId>, allocator<pair<SourceId, SetSourceId>>>;

#[cfg(feature = "torque_base")]
pub type MapSourcePositionPair =
    map<SourceId, VectorSourcePosition, less<SourceId>, allocator<pair<SourceId, VectorSourcePosition>>>;

#[cfg(feature = "torque_base")]
pub type MapDeclarable =
    map<SourceId, vector<Ptr<Declarable>, allocator<Ptr<Declarable>>>, less<SourceId>, allocator<PairSourceIdConst>>;

#[cfg(feature = "torque_base")]
pub type MapPerFileStreams = map<SourceId, PerFileStreams, less<SourceId>, allocator<pair<SourceId, PerFileStreams>>>;

#[cfg(feature = "torque_base")]
pub type MapPublishDiagnosticsNotification = map<
    SourceId,
    PublishDiagnosticsNotification,
    less<SourceId>,
    allocator<pair<SourceId, PublishDiagnosticsNotification>>,
>;

#[cfg(feature = "v8")]
pub type MapNativeModule = map<
    NativeModuleCacheKey,
    optional<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule>,
    less<NativeModuleCacheKey>,
    allocator<PairNativeModuleCacheKeyConst>,
>;

#[cfg(feature = "testing")]
pub type MapI32Map = map<WasmOpcode, MapU32I32Allocator, less<u32>, allocator<pair<WasmOpcode, MapU32I32Allocator>>>;

#[cfg(feature = "unittests")]
pub type ShuffleMap = map<ShuffleKey, array<i8, 16>, less<ShuffleKey>, AllocatorShuffleKey>;

#[cfg(feature = "v8")]
pub type MapDisassemblyCollectorImpl = map<
    String16,
    unique_ptr<DisassemblyCollectorImpl, default_delete<DisassemblyCollectorImpl>>,
    less<String16>,
    allocator<PairString16ConstDisassemblyCollectorImpl>,
>;

#[cfg(feature = "v8")]
pub type MapLocation =
    map<String16, unique_ptr<Location, default_delete<Location>>, less<String16>, allocator<PairString16ConstLocation>>;

#[cfg(feature = "v8")]
pub type MapBreakpointInfo = map<String16, BreakpointInfo, less<String16>, allocator<pair<String16, BreakpointInfo>>>;

#[cfg(feature = "v8")]
pub type MapHeadAndTailVoid =
    map<Ptr<rt::c_void>, HeadAndTail, less<Ptr<rt::c_void>>, allocator<pair<Ptr<rt::c_void>, HeadAndTail>>>;

impl<_Key: Copy, _Tp: Copy, _Compare: Copy, _Allocator: Copy> map<_Key, _Tp, _Compare, _Allocator> {
    #[inline]
    pub unsafe fn construct(&self) {
        self.__tree
            .construct(__map_value_compare::<_Key, pair<_Key, _Tp>, _Compare>::from_value(rt::zeroed::<_Compare>()));
    }

    #[inline]
    pub unsafe fn destroy_3<T: Copy>(&self)
    where
        allocator_traits<T>: Deallocate<T, __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
    {
        self.__tree.destroy_3::<pair<_Key, _Tp>, T>();
    }

    #[inline]
    pub unsafe fn begin_mut(
        &self,
    ) -> __map_iterator<
        __tree_iterator<__value_type<_Key, _Tp>, Ptr<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
    > {
        __map_iterator::from___value_type(
            self.__tree.begin_mut::<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>(),
        )
    }

    #[inline]
    pub unsafe fn end_mut(
        &self,
    ) -> __map_iterator<
        __tree_iterator<__value_type<_Key, _Tp>, Ptr<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
    > {
        __map_iterator::from___value_type(
            self.__tree.end_mut::<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>(),
        )
    }

    #[inline]
    pub unsafe fn find_mut(
        &self,
        __k: Ptr<_Key>,
    ) -> __map_iterator<
        __tree_iterator<__value_type<_Key, _Tp>, Ptr<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
    >
    where
        __tree<__value_type<_Key, _Tp>, __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>, _Allocator>:
            FindEqual<_Key>,
    {
        __map_iterator::from___value_type(
            self.__tree.find_mut::<_Key, __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>(__k),
        )
    }
}

#[cfg(feature = "v8")]
impl<_Key: Copy, _Tp: Copy, _Compare: Copy, T: Copy> MapPairZoneAllocator<_Key, _Tp, _Compare, T> {
    #[inline]
    pub unsafe fn construct(&self, __comp: _Compare, __a: ZoneAllocator<pair<_Key, _Tp>>) {
        self.__tree
            .construct_with_value(__map_value_compare::<_Key, pair<_Key, _Tp>, _Compare>::from_value(__comp), __a);
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        __tree_2<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >: Destroy<T>,
    {
        self.__tree.destroy::<T>();
    }

    #[inline]
    pub unsafe fn begin_mut(&self) -> __map_iterator<__tree_iterator<__value_type<_Key, _Tp>, Ptr<T>>> {
        __map_iterator::from___value_type(self.__tree.begin_mut::<T>())
    }

    #[inline]
    pub unsafe fn begin(&self) -> __map_const_iterator<__tree_const_iterator<__value_type<_Key, _Tp>, Ptr<T>>> {
        __map_const_iterator::from___value_type(self.__tree.begin())
    }

    #[inline]
    pub unsafe fn end_mut(&self) -> __map_iterator<__tree_iterator<__value_type<_Key, _Tp>, Ptr<T>>> {
        __map_iterator::from___value_type(self.__tree.end_mut::<T>())
    }

    #[inline]
    pub unsafe fn end(&self) -> __map_const_iterator<__tree_const_iterator<__value_type<_Key, _Tp>, Ptr<T>>> {
        __map_const_iterator::from___value_type(self.__tree.end())
    }

    #[inline]
    pub unsafe fn size(&self) -> usize { self.__tree.size() }

    #[inline]
    pub unsafe fn emplace_ref(
        &self,
        __args: Ptr<_Key>,
        __args_2: Ptr<_Tp>,
    ) -> pair<__map_iterator<__tree_iterator<__value_type<_Key, _Tp>, Ptr<T>>>, bool>
    where
        __tree_2<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >: EmplaceUniqueAstRawString<_Key, _Tp, _Tp, T, Ptr<_Key>, Ptr<_Tp>>,
    {
        pair::<__map_iterator<__tree_iterator<__value_type<_Key, _Tp>, Ptr<T>>>, bool>::from_pair(
            <__tree_2<
                __value_type<_Key, _Tp>,
                __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
                ZoneAllocator<pair<_Key, _Tp>>,
                ZoneAllocator<T>,
            > as EmplaceUniqueAstRawString<_Key, _Tp, _Tp, T, Ptr<_Key>, Ptr<_Tp>>>::__emplace_unique(
                &self.__tree,
                __args,
                __args_2,
            ),
        )
    }

    #[inline]
    pub unsafe fn try_emplace<_Args0: Copy>(
        &self,
        __k: Ptr<_Key>,
        __args: Ptr<_Args0>,
    ) -> pair<__map_iterator<__tree_iterator<__value_type<_Key, _Tp>, Ptr<T>>>, bool>
    where
        __tree_2<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >: EmplaceUniquePiecewiseConstructT<_Key, tuple_1<Ptr<_Args0>>, _Tp, T, tuple_1<Ptr<_Key>>>,
    {
        pair::<__map_iterator<__tree_iterator<__value_type<_Key, _Tp>, Ptr<T>>>, bool>::from_pair(<__tree_2<__value_type<_Key, _Tp>, __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>, ZoneAllocator<pair<_Key, _Tp>>, ZoneAllocator<T>> as EmplaceUniquePiecewiseConstructT<_Key, tuple_1<Ptr<_Args0>>, _Tp, T, tuple_1<Ptr<_Key>>>>::__emplace_unique(&self.__tree, PIECEWISE_CONSTRUCT_STATIC.p(), Ptr::to(&mut forward_as_tuple_with_arg(__k)), Ptr::to(&mut forward_as_tuple(__args))))
    }

    #[inline]
    pub unsafe fn erase_value(&self, __k: Ptr<_Key>) -> usize
    where
        __tree_2<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >: FindEqualAstRawString<_Key>,
    {
        self.__tree.__erase_unique::<_Key>(__k)
    }

    #[inline]
    pub unsafe fn find_mut(&self, __k: Ptr<_Key>) -> __map_iterator<__tree_iterator<__value_type<_Key, _Tp>, Ptr<T>>>
    where
        __tree_2<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >: FindEqualAstRawString<_Key>,
    {
        __map_iterator::from___value_type(self.__tree.find_mut::<_Key>(__k))
    }

    #[inline]
    pub unsafe fn find(
        &self,
        __k: Ptr<_Key>,
    ) -> __map_const_iterator<__tree_const_iterator<__value_type<_Key, _Tp>, Ptr<T>>>
    where
        __tree_2<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >: FindEqualAstRawString<_Key>,
    {
        __map_const_iterator::from___value_type(self.__tree.find::<_Key>(__k))
    }

    pub unsafe fn index_copy(&self, __k: Ptr<_Key>) -> Ptr<_Tp>
    where
        __tree_2<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >: EmplaceUniquePiecewiseConstructT<_Key, tuple_0, _Tp, T, tuple_1<Ptr<_Key>>>,
        __tree_iterator<__value_type<_Key, _Tp>, Ptr<T>>: Arrow<_Key, _Tp>,
    {
        <__tree_iterator<__value_type<_Key, _Tp>, Ptr<T>> as Arrow<_Key, _Tp>>::arrow(
            &<__tree_2<
                __value_type<_Key, _Tp>,
                __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
                ZoneAllocator<pair<_Key, _Tp>>,
                ZoneAllocator<T>,
            > as EmplaceUniquePiecewiseConstructT<_Key, tuple_0, _Tp, T, tuple_1<Ptr<_Key>>>>::__emplace_unique(
                &self.__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                Ptr::to(&mut forward_as_tuple_with_arg(__k)),
                Ptr::to(&mut forward_as_tuple_2()),
            )
            .first,
        )
        .second
        .p()
    }
}

impl<_Tp: Copy, _Compare: Copy> map<string, _Tp, _Compare, allocator<pair<string, _Tp>>> {
    #[inline]
    pub unsafe fn construct_copy<T: Copy>(&self, __m: Ptr<Self>)
    where
        __tree<
            __value_type<string, _Tp>,
            __map_value_compare<string, pair<string, _Tp>, _Compare>,
            allocator<pair<string, _Tp>>,
        >: ConstructFromTree<__tree_node<__value_type<string, _Tp>, pair<string, _Tp>>, Ptr<pair<string, _Tp>>, T>
            + ConstructNode<Ptr<pair<string, _Tp>>, T, Ptr<pair<string, _Tp>>>,
    {
        self.__tree.construct_copy_2::<Ptr<pair<string, _Tp>>, T>(__m.__tree.p());
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn insert_pair_str<T: Copy>(
        &self,
        __p: Ptr<pair<Ptr<i8>, T>>,
    ) -> pair<
        __map_iterator<
            __tree_iterator<__value_type<string, _Tp>, Ptr<__tree_node<__value_type<string, _Tp>, pair<string, _Tp>>>>,
        >,
        bool,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<string, _Tp>, pair<string, _Tp>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<string, _Tp>, pair<string, _Tp>>>>,
        >: rt::Destroy,
        __tree<
            __value_type<string, _Tp>,
            __map_value_compare<string, pair<string, _Tp>, _Compare>,
            allocator<pair<string, _Tp>>,
        >: FindEqual<string> + ConstructNodeStr<T, _Tp, pair<Ptr<i8>, T>> + FindEqual<pair<string, _Tp>>,
    {
        pair::<
            __map_iterator<
                __tree_iterator<
                    __value_type<string, _Tp>,
                    Ptr<__tree_node<__value_type<string, _Tp>, pair<string, _Tp>>>,
                >,
            >,
            bool,
        >::from_pair(self.__tree.__emplace_unique_str::<T>(__p))
    }

    #[inline]
    pub unsafe fn find_mut_less<_K2: Copy>(
        &self,
        __k: Ptr<_K2>,
    ) -> __map_iterator<
        __tree_iterator<__value_type<string, _Tp>, Ptr<__tree_node<__value_type<string, _Tp>, pair<string, _Tp>>>>,
    >
    where
        __tree<
            __value_type<string, _Tp>,
            __map_value_compare<string, pair<string, _Tp>, _Compare>,
            allocator<pair<string, _Tp>>,
        >: FindEqual<_K2>,
    {
        __map_iterator::from___value_type(
            self.__tree.find_mut::<_K2, __tree_node<__value_type<string, _Tp>, pair<string, _Tp>>>(__k),
        )
    }

    #[inline]
    pub unsafe fn find_less<_K2: Copy>(
        &self,
        __k: Ptr<_K2>,
    ) -> __map_const_iterator<
        __tree_const_iterator<
            __value_type<string, _Tp>,
            Ptr<__tree_node<__value_type<string, _Tp>, pair<string, _Tp>>>,
        >,
    >
    where
        __tree<
            __value_type<string, _Tp>,
            __map_value_compare<string, pair<string, _Tp>, _Compare>,
            allocator<pair<string, _Tp>>,
        >: FindEqual<_K2>,
    {
        __map_const_iterator::from___value_type(
            self.__tree.find::<_K2, __tree_node<__value_type<string, _Tp>, pair<string, _Tp>>>(__k),
        )
    }
}

impl<_Key: Copy> map<_Key, _Key, less<_Key>, allocator<pair<_Key, _Key>>> {
    #[inline]
    pub unsafe fn construct_copy_map<T: Copy>(&self, __m: Ptr<Self>)
    where
        __tree<
            __value_type<_Key, _Key>,
            __map_value_compare<_Key, pair<_Key, _Key>, less<_Key>>,
            allocator<pair<_Key, _Key>>,
        >: ConstructFromTree<
                __tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>,
                T,
                unique_ptr_2<
                    __tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>,
                    __tree_node_destructor<allocator<__tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>>,
                >,
            > + ConstructNode<
                T,
                unique_ptr_2<
                    __tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>,
                    __tree_node_destructor<allocator<__tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>>,
                >,
                Ptr<pair<_Key, _Key>>,
            >,
    {
        self.__tree.construct_copy::<T>(__m.__tree.p());
    }

    #[inline]
    pub unsafe fn destroy_5(&self) {
        self.__tree.destroy_2::<__tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>();
    }

    #[inline]
    pub unsafe fn begin_mut_2(
        &self,
    ) -> __map_iterator<
        __tree_iterator<__value_type<_Key, _Key>, Ptr<__tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>>,
    > {
        __map_iterator::from___value_type(
            self.__tree.begin_mut::<__tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>(),
        )
    }

    #[inline]
    pub unsafe fn begin_3(
        &self,
    ) -> __map_const_iterator<
        __tree_const_iterator<__value_type<_Key, _Key>, Ptr<__tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>>,
    > {
        __map_const_iterator::from___value_type(
            self.__tree.begin::<__tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>(),
        )
    }

    #[inline]
    pub unsafe fn end_mut_3(
        &self,
    ) -> __map_iterator<
        __tree_iterator<__value_type<_Key, _Key>, Ptr<__tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>>,
    > {
        __map_iterator::from___value_type(
            self.__tree.end_mut::<__tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>(),
        )
    }

    #[inline]
    pub unsafe fn end_mut_2(
        &self,
    ) -> __map_iterator<
        __tree_iterator<__value_type<_Key, _Key>, Ptr<__tree_node<__value_type<_Key, _Key>, pair<_Key, _Key>>>>,
    > {
        __map_iterator::from___value_type(
            self.__tree.end_mut::<__tree_node<__value_type<_Key, _Key>, pair<_Key, _Key>>>(),
        )
    }

    #[inline]
    pub unsafe fn end_4(
        &self,
    ) -> __map_const_iterator<
        __tree_const_iterator<__value_type<_Key, _Key>, Ptr<__tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>>,
    > {
        __map_const_iterator::from___value_type(
            self.__tree.end::<__tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>(),
        )
    }

    #[inline]
    pub unsafe fn find_2(
        &self,
        __k: Ptr<_Key>,
    ) -> __map_const_iterator<
        __tree_const_iterator<__value_type<_Key, _Key>, Ptr<__tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>>,
    >
    where
        __tree<
            __value_type<_Key, _Key>,
            __map_value_compare<_Key, pair<_Key, _Key>, less<_Key>>,
            allocator<pair<_Key, _Key>>,
        >: FindEqual<_Key>,
    {
        __map_const_iterator::from___value_type(
            self.__tree.find::<_Key, __tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>(__k),
        )
    }

    #[cfg(feature = "v8")]
    pub unsafe fn index_copy_2(&self, __k: Ptr<_Key>) -> Ptr<_Key>
    where
        unique_ptr_2<
            __tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>,
            __tree_node_destructor<allocator<__tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>>,
        >: rt::Destroy,
        __tree<
            __value_type<_Key, _Key>,
            __map_value_compare<_Key, pair<_Key, _Key>, less<_Key>>,
            allocator<pair<_Key, _Key>>,
        >: FindEqual<_Key> + FindEqual<pair<_Key, _Key>>,
        pair<_Key, _Key>: maglev_kna_map::New<_Key, Ptr<_Key>>,
    {
        self.__tree
            .__emplace_unique_tuple_tuple_2(
                PIECEWISE_CONSTRUCT,
                Ptr::to(&mut forward_as_tuple_with_arg(__k)),
                forward_as_tuple_2(),
            )
            .first
            .arrow()
            .second
            .p()
    }

    #[cfg(feature = "v8")]
    pub unsafe fn index_4(&self, __k: Ptr<_Key>) -> Ptr<_Key>
    where
        unique_ptr_2<
            __tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>,
            __tree_node_destructor<allocator<__tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>>,
        >: rt::Destroy,
        __tree<
            __value_type<_Key, _Key>,
            __map_value_compare<_Key, pair<_Key, _Key>, less<_Key>>,
            allocator<pair<_Key, _Key>>,
        >: FindEqual<_Key> + FindEqual<pair<_Key, _Key>>,
        pair<_Key, _Key>: maglev_kna_map::New<_Key, Ptr<_Key>>,
    {
        self.__tree
            .__emplace_unique_tuple_tuple_2(
                PIECEWISE_CONSTRUCT,
                Ptr::to(&mut forward_as_tuple(__k)),
                forward_as_tuple_2(),
            )
            .first
            .arrow()
            .second
            .p()
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy>
    MapPairZoneAllocator<
        Ptr<Node>,
        _Tp,
        less<Ptr<Node>>,
        __tree_node<__value_type<Ptr<Node>, _Tp>, pair<Ptr<Node>, _Tp>>,
    >
{
    #[inline]
    pub unsafe fn construct_copy(&self, __m: Ptr<Self>)
    where
        __tree_2<
            __value_type<Ptr<Node>, _Tp>,
            __map_value_compare<Ptr<Node>, pair<Ptr<Node>, _Tp>, less<Ptr<Node>>>,
            ZoneAllocator<pair<Ptr<Node>, _Tp>>,
            ZoneAllocator<__tree_node<__value_type<Ptr<Node>, _Tp>, pair<Ptr<Node>, _Tp>>>,
        >: CopyConstructTree<__tree_node<__value_type<Ptr<Node>, _Tp>, pair<Ptr<Node>, _Tp>>>,
    {
        self.__tree.construct_copy(__m.__tree.p());
    }
}

impl<_Key: Copy, _Tp: Copy> map<_Key, _Tp, less<_Key>, allocator<pair<_Key, _Tp>>> {
    #[inline]
    pub unsafe fn assign<T: Copy>(&self, __m: Ptr<Self>) -> Ptr<Self>
    where
        __tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >: Assign<T>,
    {
        <__tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        > as Assign<T>>::assign(&self.__tree, __m.__tree.p());
        self.p()
    }

    #[inline]
    pub unsafe fn construct_move(&self, __m: Ptr<Self>) { self.__tree.construct_move(__m.__tree.p()); }

    #[inline]
    pub unsafe fn construct_with_il(&self, __il: initializer_list<pair<_Key, _Tp>>, __comp: less<_Key>)
    where
        __tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >: InsertRangeUnique<Ptr<pair<_Key, _Tp>>>,
    {
        self.__tree.construct(__map_value_compare::<_Key, pair<_Key, _Tp>, less<_Key>>::from_value(__comp));
        self.insert_first::<Ptr<pair<_Key, _Tp>>>(__il.begin(), __il.end());
    }

    #[inline]
    pub unsafe fn destroy_4(&self) {
        self.__tree.destroy_2::<__tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>();
    }

    #[inline]
    pub unsafe fn begin_mut_4(
        &self,
    ) -> __map_iterator<
        __tree_iterator<__value_type<_Key, _Tp>, Ptr<__tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
    > {
        __map_iterator::from___value_type(
            self.__tree.begin_mut::<__tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>(),
        )
    }

    #[inline]
    pub unsafe fn begin_2(
        &self,
    ) -> __map_const_iterator<
        __tree_const_iterator<__value_type<_Key, _Tp>, Ptr<__tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
    > {
        __map_const_iterator::from___value_type(
            self.__tree.begin::<__tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>(),
        )
    }

    #[inline]
    pub unsafe fn end_mut_4(
        &self,
    ) -> __map_iterator<
        __tree_iterator<__value_type<_Key, _Tp>, Ptr<__tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
    > {
        __map_iterator::from___value_type(
            self.__tree.end_mut::<__tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>(),
        )
    }

    #[inline]
    pub unsafe fn end_3(
        &self,
    ) -> __map_const_iterator<
        __tree_const_iterator<__value_type<_Key, _Tp>, Ptr<__tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
    > {
        __map_const_iterator::from___value_type(
            self.__tree.end::<__tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>(),
        )
    }

    #[inline]
    pub unsafe fn cbegin<T: Copy>(&self) -> __map_const_iterator<__tree_const_iterator<__value_type<_Key, _Tp>, Ptr<T>>>
    where
        Self: Begin<_Key, _Tp, T>,
    {
        <Self as Begin<_Key, _Tp, T>>::begin(self)
    }

    #[inline]
    pub unsafe fn cend<T: Copy>(&self) -> __map_const_iterator<__tree_const_iterator<__value_type<_Key, _Tp>, Ptr<T>>>
    where
        Self: End<_Key, _Tp, T>,
    {
        <Self as End<_Key, _Tp, T>>::end(self)
    }

    #[inline]
    pub unsafe fn size(&self) -> usize { self.__tree.size() }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_ref<_Args1: Copy>(
        &self,
        __args: Ptr<_Key>,
        __args_2: Ptr<_Args1>,
    ) -> pair<
        __map_iterator<
            __tree_iterator<__value_type<_Key, _Tp>, Ptr<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >,
        bool,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >: FindEqual<_Key>
            + ConstructNodeU8<
                _Key,
                Ptr<_Args1>,
                __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
                allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
                Ptr<_Key>,
                _Args1,
            > + FindEqual<pair<_Key, _Tp>>,
    {
        pair::<
            __map_iterator<
                __tree_iterator<__value_type<_Key, _Tp>, Ptr<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
            >,
            bool,
        >::from_pair(self.__tree.__emplace_unique_ref::<_Args1>(__args, __args_2))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn insert_pair(
        &self,
        __p: Ptr<pair<_Key, _Tp>>,
    ) -> pair<
        __map_iterator<
            __tree_iterator<__value_type<_Key, _Tp>, Ptr<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >,
        bool,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >: FindEqual<_Key>
            + ConstructNode<
                Ptr<pair<_Key, _Tp>>,
                unique_ptr_2<
                    __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
                    __tree_node_destructor<allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
                >,
                pair<_Key, _Tp>,
            > + FindEqual<pair<_Key, _Tp>>,
    {
        pair::<
            __map_iterator<
                __tree_iterator<__value_type<_Key, _Tp>, Ptr<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
            >,
            bool,
        >::from_pair(self.__tree.__emplace_unique::<pair<_Key, _Tp>, _Key>(__p))
    }

    #[inline]
    pub unsafe fn insert_pair_move<T: Copy, U: Copy>(
        &self,
        __v: Ptr<pair<_Key, _Tp>>,
    ) -> pair<__map_iterator<__tree_iterator<__value_type<_Key, _Tp>, Ptr<T>>>, bool>
    where
        __tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >: EmplaceUnique<pair<_Key, _Tp>, __value_type<_Key, _Tp>, T, pair<_Key, _Tp>, _Key, U>,
    {
        pair::<__map_iterator<__tree_iterator<__value_type<_Key, _Tp>, Ptr<T>>>, bool>::from_pair(<__tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        > as EmplaceUnique<
            pair<_Key, _Tp>,
            __value_type<_Key, _Tp>,
            T,
            pair<_Key, _Tp>,
            _Key,
            U,
        >>::__emplace_unique(
            &self.__tree, __v
        ))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn insert(
        &self,
        __v: Ptr<pair<_Key, _Tp>>,
    ) -> pair<
        __map_iterator<
            __tree_iterator<__value_type<_Key, _Tp>, Ptr<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >,
        bool,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >: FindEqual<_Key>
            + ConstructNode<
                Ptr<pair<_Key, _Tp>>,
                unique_ptr_2<
                    __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
                    __tree_node_destructor<allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
                >,
                pair<_Key, _Tp>,
            > + FindEqual<pair<_Key, _Tp>>,
    {
        pair::<
            __map_iterator<
                __tree_iterator<__value_type<_Key, _Tp>, Ptr<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
            >,
            bool,
        >::from_pair(self.__tree.__emplace_unique::<pair<_Key, _Tp>, _Key>(__v))
    }

    #[inline]
    pub unsafe fn try_emplace_copy<_Args0: Copy>(
        &self,
        __k: Ptr<_Key>,
        __args: Ptr<_Args0>,
    ) -> pair<
        __map_iterator<
            __tree_iterator<__value_type<_Key, _Tp>, Ptr<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >,
        bool,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >: FindEqual<_Key> + FindEqual<pair<_Key, _Tp>>,
        Ptr<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>: ConstructAtBasicBlock<
                allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
                piecewise_construct_t,
                tuple_1<Ptr<_Key>>,
                tuple_1<Ptr<_Args0>>,
                Ptr<allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
                Ptr<piecewise_construct_t>,
                tuple_1<Ptr<_Key>>,
                tuple_1<Ptr<_Args0>>,
            >,
    {
        pair::<
            __map_iterator<
                __tree_iterator<__value_type<_Key, _Tp>, Ptr<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
            >,
            bool,
        >::from_pair(self.__tree.__emplace_unique_tuple::<tuple_1<Ptr<_Args0>>>(
            PIECEWISE_CONSTRUCT_STATIC.p(),
            Ptr::to(&mut forward_as_tuple_with_arg(__k)),
            Ptr::to(&mut forward_as_tuple(__args)),
        ))
    }

    #[inline]
    pub unsafe fn erase_tree_iterator(
        &self,
        __p: __map_iterator<
            __tree_iterator<__value_type<_Key, _Tp>, Ptr<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >,
    ) -> __map_iterator<
        __tree_iterator<__value_type<_Key, _Tp>, Ptr<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
    >
    where
        pair<_Key, _Tp>: memory::Destroy,
    {
        __map_iterator::from___value_type(
            self.__tree.erase_tree_const_iterator(__tree_const_iterator::from___tree_iterator(__p.__i)),
        )
    }

    #[inline]
    pub unsafe fn erase_tree_iterator_2<T: Copy>(
        &self,
        __p: __map_iterator<__tree_iterator<__value_type<_Key, _Tp>, Ptr<T>>>,
    ) -> __map_iterator<__tree_iterator<__value_type<_Key, _Tp>, Ptr<T>>> {
        __map_iterator::from___value_type(
            self.__tree.erase::<_, allocator<T>>(__tree_const_iterator::from___tree_iterator(__p.__i)),
        )
    }

    #[inline]
    pub unsafe fn erase_value_2(&self, __k: Ptr<_Key>) -> usize
    where
        __tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >: FindEqual<_Key>,
        pair<_Key, _Tp>: memory::Destroy,
    {
        self.__tree.__erase_unique_2::<_Key>(__k)
    }

    #[inline]
    pub unsafe fn clear(&self)
    where
        pair<_Key, _Tp>: memory::Destroy,
    {
        self.__tree.clear::<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>();
    }

    #[inline]
    pub unsafe fn clear_2(&self) { self.__tree.clear_2(); }

    #[inline]
    pub unsafe fn find_mut_2(
        &self,
        __k: Ptr<_Key>,
    ) -> __map_iterator<
        __tree_iterator<__value_type<_Key, _Tp>, Ptr<__tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
    >
    where
        __tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >: FindEqual<_Key>,
    {
        __map_iterator::from___value_type(
            self.__tree.find_mut::<_Key, __tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>(__k),
        )
    }

    #[inline]
    pub unsafe fn find(
        &self,
        __k: Ptr<_Key>,
    ) -> __map_const_iterator<
        __tree_const_iterator<__value_type<_Key, _Tp>, Ptr<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
    >
    where
        __tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >: FindEqual<_Key>,
    {
        __map_const_iterator::from___value_type(
            self.__tree.find::<_Key, __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>(__k),
        )
    }

    #[inline]
    pub unsafe fn count<T: Copy>(&self, __k: Ptr<_Key>) -> usize
    where
        __default_three_way_comparator_2<_Key, _Key>: utility::Call<Ptr<_Key>, Ptr<_Key>, T>,
    {
        self.__tree.__count_unique::<T>(__k)
    }

    #[cfg(feature = "torque_base")]
    pub unsafe fn index_copy_4(&self, __k: Ptr<_Key>) -> Ptr<_Tp>
    where
        unique_ptr_2<
            __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __lazy_compare_result<LessVoid, _Key>: Less_3 + Greater_3,
        __tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >: ConstructNodePiecewiseConstructT<_Key, _Tp, tuple_1<Ptr<_Key>>>,
    {
        self.__tree
            .__emplace_unique_tuple_tuple_4(
                PIECEWISE_CONSTRUCT_STATIC.p(),
                Ptr::to(&mut forward_as_tuple_with_arg(__k)),
                Ptr::to(&mut forward_as_tuple_2()),
            )
            .first
            .arrow()
            .second
            .p()
    }

    #[cfg(feature = "v8")]
    pub unsafe fn index_copy_3(&self, __k: Ptr<_Key>) -> Ptr<_Tp>
    where
        unique_ptr_2<
            __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >: FindEqual<_Key> + FindEqual<pair<_Key, _Tp>>,
        pair<_Key, _Tp>: maglev_kna_map::New<_Key, Ptr<_Key>>,
    {
        self.__tree
            .__emplace_unique_tuple_tuple_3(
                PIECEWISE_CONSTRUCT,
                Ptr::to(&mut forward_as_tuple_with_arg(__k)),
                forward_as_tuple_2(),
            )
            .first
            .arrow()
            .second
            .p()
    }

    #[cfg(feature = "v8")]
    pub unsafe fn index_copy_5(&self, __k: Ptr<_Key>) -> Ptr<_Tp>
    where
        unique_ptr_2<
            __tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __tree_node_destructor<allocator<__tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >: FindEqual<_Key> + FindEqual<pair<_Key, _Tp>>,
        pair<_Key, _Tp>: maglev_kna_map::New<_Key, Ptr<_Key>>,
    {
        self.__tree
            .__emplace_unique_tuple_tuple_2(
                PIECEWISE_CONSTRUCT,
                Ptr::to(&mut forward_as_tuple_with_arg(__k)),
                forward_as_tuple_2(),
            )
            .first
            .arrow()
            .second
            .p()
    }

    #[cfg(feature = "v8")]
    pub unsafe fn index(&self, __k: Ptr<_Key>) -> Ptr<_Tp>
    where
        unique_ptr_2<
            __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >: FindEqual<_Key> + FindEqual<pair<_Key, _Tp>>,
        pair<_Key, _Tp>: maglev_kna_map::New<_Key, Ptr<_Key>>,
    {
        self.__tree
            .__emplace_unique_tuple_tuple_3(
                PIECEWISE_CONSTRUCT,
                Ptr::to(&mut forward_as_tuple(__k)),
                forward_as_tuple_2(),
            )
            .first
            .arrow()
            .second
            .p()
    }

    #[cfg(feature = "unittests")]
    pub unsafe fn index_3(&self, __k: Ptr<_Key>) -> Ptr<_Tp>
    where
        unique_ptr_2<
            __tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __tree_node_destructor<allocator<__tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >: FindEqual<_Key> + FindEqual<pair<_Key, _Tp>>,
        pair<_Key, _Tp>: maglev_kna_map::New<_Key, Ptr<_Key>>,
    {
        self.__tree
            .__emplace_unique_tuple_tuple_2(
                PIECEWISE_CONSTRUCT,
                Ptr::to(&mut forward_as_tuple(__k)),
                forward_as_tuple_2(),
            )
            .first
            .arrow()
            .second
            .p()
    }

    pub unsafe fn at_value(&self, __k: Ptr<_Key>) -> Ptr<_Tp>
    where
        __tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >: FindEqual<_Key>,
    {
        let __child = <__tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        > as FindEqual<_Key>>::__find_equal(&self.__tree, __k)
        .second;
        if (*__child).is_null() {
            __throw_out_of_range_2(c"map::at:  key not found".p());
        }
        __static_fancy_pointer_cast::<_, __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>(*__child)
            .__get_value()
            .second
            .p()
    }
}

#[cfg(feature = "v8")]
impl<_Key: Copy, _Tp: Copy, T: Copy> MapPairZoneAllocator<_Key, _Tp, less<_Key>, T> {
    #[inline]
    pub unsafe fn assign(&self, __m: Ptr<Self>) -> Ptr<Self>
    where
        __tree_2<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >: Assign_2,
    {
        <__tree_2<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        > as Assign_2>::assign(&self.__tree, __m.__tree.p());
        self.p()
    }

    #[inline]
    pub unsafe fn construct_move(&self, __m: Ptr<Self>) { self.__tree.construct_move(__m.__tree.p()); }

    #[inline]
    pub unsafe fn insert_pair_2(
        &self,
        __v: Ptr<pair<_Key, _Tp>>,
    ) -> pair<__map_iterator<__tree_iterator<__value_type<_Key, _Tp>, Ptr<T>>>, bool>
    where
        __tree_2<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >: EmplaceUniqueAstModuleRequest<pair<_Key, _Tp>, __value_type<_Key, _Tp>, T, pair<_Key, _Tp>, _Key>,
    {
        pair::<__map_iterator<__tree_iterator<__value_type<_Key, _Tp>, Ptr<T>>>, bool>::from_pair(<__tree_2<__value_type<_Key, _Tp>, __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>, ZoneAllocator<pair<_Key, _Tp>>, ZoneAllocator<T>> as EmplaceUniqueAstModuleRequest<pair<_Key, _Tp>, __value_type<_Key, _Tp>, T, pair<_Key, _Tp>, _Key>>::__emplace_unique(&self.__tree, __v))
    }

    pub unsafe fn index(&self, __k: Ptr<_Key>) -> Ptr<_Tp>
    where
        __tree_2<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >: EmplaceUniquePiecewiseConstructT<_Key, tuple_0, _Tp, T, tuple_1<Ptr<_Key>>>,
        __tree_iterator<__value_type<_Key, _Tp>, Ptr<T>>: Arrow<_Key, _Tp>,
    {
        <__tree_iterator<__value_type<_Key, _Tp>, Ptr<T>> as Arrow<_Key, _Tp>>::arrow(
            &<__tree_2<
                __value_type<_Key, _Tp>,
                __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
                ZoneAllocator<pair<_Key, _Tp>>,
                ZoneAllocator<T>,
            > as EmplaceUniquePiecewiseConstructT<_Key, tuple_0, _Tp, T, tuple_1<Ptr<_Key>>>>::__emplace_unique(
                &self.__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                Ptr::to(&mut forward_as_tuple(__k)),
                Ptr::to(&mut forward_as_tuple_2()),
            )
            .first,
        )
        .second
        .p()
    }
}

impl<_Key: Copy, _Tp: Copy, _Compare: Copy> map<_Key, _Tp, _Compare, allocator<pair<_Key, _Tp>>> {
    #[inline]
    pub unsafe fn assign_move<T: Copy>(&self, __m: Ptr<Self>) -> Ptr<Self>
    where
        __tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            allocator<pair<_Key, _Tp>>,
        >: MoveAssign<T>,
    {
        self.__tree.assign_move::<T>(__m.__tree.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        pair<_Key, _Tp>: memory::Destroy,
    {
        self.__tree.destroy_2::<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>();
    }

    #[inline]
    pub unsafe fn destroy_2(&self)
    where
        pair<_Key, _Tp>: memory::Destroy,
    {
        self.__tree.destroy();
    }

    #[inline]
    pub unsafe fn insert_pair_pair<T: Copy, U: Copy>(
        &self,
        __p: Ptr<pair<_Key, _Tp>>,
    ) -> pair<__map_iterator<__tree_iterator<__value_type<_Key, _Tp>, Ptr<T>>>, bool>
    where
        __tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            allocator<pair<_Key, _Tp>>,
        >: EmplaceUnique<pair<_Key, _Tp>, __value_type<_Key, _Tp>, T, pair<_Key, _Tp>, _Key, U>,
    {
        pair::<__map_iterator<__tree_iterator<__value_type<_Key, _Tp>, Ptr<T>>>, bool>::from_pair(<__tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            allocator<pair<_Key, _Tp>>,
        > as EmplaceUnique<
            pair<_Key, _Tp>,
            __value_type<_Key, _Tp>,
            T,
            pair<_Key, _Tp>,
            _Key,
            U,
        >>::__emplace_unique(
            &self.__tree, __p
        ))
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn insert_pair_pair_2(
        &self,
        __p: Ptr<pair<_Key, _Tp>>,
    ) -> pair<
        __map_iterator<
            __tree_iterator<__value_type<_Key, _Tp>, Ptr<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >,
        bool,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            allocator<pair<_Key, _Tp>>,
        >: FindEqual<_Key>,
        Ptr<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>: ConstructAtItem<
                allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
                Ptr<pair<_Key, _Tp>>,
                Ptr<allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
                pair<_Key, _Tp>,
            >,
    {
        pair::<
            __map_iterator<
                __tree_iterator<__value_type<_Key, _Tp>, Ptr<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
            >,
            bool,
        >::from_pair::<
            __tree_iterator<__value_type<_Key, _Tp>, Ptr<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >(self.__tree.__emplace_unique_pair(__p))
    }

    #[cfg(feature = "v8")]
    pub unsafe fn index_copy(&self, __k: Ptr<_Key>) -> Ptr<_Tp>
    where
        unique_ptr_2<
            __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            allocator<pair<_Key, _Tp>>,
        >: FindEqual<_Key> + FindEqual<pair<_Key, _Tp>>,
        Ptr<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>: ConstructAtBasicBlock<
                allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
                piecewise_construct_t,
                tuple_1<Ptr<_Key>>,
                tuple_0,
                Ptr<allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
                Ptr<piecewise_construct_t>,
                tuple_1<Ptr<_Key>>,
                tuple_0,
            >,
    {
        self.__tree
            .__emplace_unique_tuple::<tuple_0>(
                PIECEWISE_CONSTRUCT_STATIC.p(),
                Ptr::to(&mut forward_as_tuple_with_arg(__k)),
                Ptr::to(&mut forward_as_tuple_2()),
            )
            .first
            .arrow()
            .second
            .p()
    }

    pub unsafe fn index_2(&self, __k: Ptr<_Key>) -> Ptr<_Tp>
    where
        unique_ptr_2<
            __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            allocator<pair<_Key, _Tp>>,
        >: FindEqual<_Key> + FindEqual<pair<_Key, _Tp>>,
        Ptr<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>: ConstructAtBasicBlock<
                allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
                piecewise_construct_t,
                tuple_1<Ptr<_Key>>,
                tuple_0,
                Ptr<allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
                Ptr<piecewise_construct_t>,
                tuple_1<Ptr<_Key>>,
                tuple_0,
            >,
    {
        self.__tree
            .__emplace_unique_tuple::<tuple_0>(
                PIECEWISE_CONSTRUCT_STATIC.p(),
                Ptr::to(&mut forward_as_tuple(__k)),
                Ptr::to(&mut forward_as_tuple_2()),
            )
            .first
            .arrow()
            .second
            .p()
    }
}

impl<_Compare: Copy> map<string, string, _Compare, allocator<pair<string, string>>> {
    #[inline]
    pub unsafe fn destroy_6(&self) { self.__tree.destroy_2::<TreeNodeStringConst>(); }
}

impl MapStringBasicStringString {
    #[inline]
    pub unsafe fn begin_mut_3(&self) -> MapIteratorStringConst {
        MapIteratorStringConst::from___value_type(self.__tree.begin_mut::<TreeNodeStringConst>())
    }

    #[cfg(feature = "benchmarks")]
    #[inline]
    pub unsafe fn emplace_string<_Args0: Copy>(
        &self,
        __args: Ptr<string>,
        __args_2: Ptr<string>,
    ) -> pair<MapIteratorStringConst, bool>
    where
        TreeStringBasicStringString: ConstructNodeString<_Args0>,
    {
        pair::<MapIteratorStringConst, bool>::from_pair(self.__tree.__emplace_unique_string::<_Args0>(__args, __args_2))
    }
}

impl<_Key: Copy, _Tp: Copy, _Allocator: Copy> map<_Key, _Tp, less<_Key>, _Allocator> {
    #[inline]
    pub unsafe fn begin(
        &self,
    ) -> __map_const_iterator<
        __tree_const_iterator<__value_type<_Key, _Tp>, Ptr<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
    > {
        __map_const_iterator::from___value_type(
            self.__tree.begin::<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>(),
        )
    }

    #[inline]
    pub unsafe fn end(
        &self,
    ) -> __map_const_iterator<
        __tree_const_iterator<__value_type<_Key, _Tp>, Ptr<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
    > {
        __map_const_iterator::from___value_type(
            self.__tree.end::<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>(),
        )
    }

    #[inline]
    pub unsafe fn rbegin_mut(
        &self,
    ) -> reverse_iterator<
        __map_iterator<
            __tree_iterator<__value_type<_Key, _Tp>, Ptr<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >,
    > {
        reverse_iterator::<
            __map_iterator<
                __tree_iterator<__value_type<_Key, _Tp>, Ptr<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
            >,
        >::new(self.end_mut())
    }

    #[inline]
    pub unsafe fn empty(&self) -> bool { self.__tree.size() == 0 }

    #[inline]
    pub unsafe fn emplace<_Args0: Copy, _Args1: Copy, T: Copy, U: Copy, V: Copy>(
        &self,
        __args: Ptr<_Key>,
        __args_2: Ptr<T>,
    ) -> pair<__map_iterator<__tree_iterator<__value_type<_Key, _Tp>, Ptr<U>>>, bool>
    where
        __tree<__value_type<_Key, _Tp>, __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>, _Allocator>:
            EmplaceUniqueWrapperTypeInfo<_Key, T, _Tp, U, _Args0, _Args1, V>,
    {
        pair::<__map_iterator<__tree_iterator<__value_type<_Key, _Tp>, Ptr<U>>>, bool>::from_pair(<__tree<__value_type<_Key, _Tp>, __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>, _Allocator> as EmplaceUniqueWrapperTypeInfo<_Key, T, _Tp, U, _Args0, _Args1, V>>::__emplace_unique(&self.__tree, __args, __args_2))
    }

    #[inline]
    pub unsafe fn insert_first<_InputIterator: Copy>(&self, __first: _InputIterator, __last: _InputIterator)
    where
        __tree<__value_type<_Key, _Tp>, __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>, _Allocator>:
            InsertRangeUnique<_InputIterator>,
    {
        <__tree<__value_type<_Key, _Tp>, __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>, _Allocator> as InsertRangeUnique<_InputIterator>>::__insert_range_unique(&self.__tree, __first, __last);
    }

    #[inline]
    pub unsafe fn erase_value<T: Copy, U: Copy>(&self, __k: Ptr<_Key>) -> usize
    where
        __tree<__value_type<_Key, _Tp>, __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>, _Allocator>:
            FindEqual<_Key>,
        allocator_traits<U>: Deallocate<U, T>,
    {
        self.__tree.__erase_unique::<_Key, T, U>(__k)
    }

    #[inline]
    pub unsafe fn swap(&self, __m: Ptr<Self>) { self.__tree.swap(__m.__tree.p()); }

    #[inline]
    pub unsafe fn lower_bound(
        &self,
        __k: Ptr<_Key>,
    ) -> __map_iterator<
        __tree_iterator<__value_type<_Key, _Tp>, Ptr<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
    >
    where
        __tree<__value_type<_Key, _Tp>, __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>, _Allocator>:
            LowerUpperBoundUniqueImplAddressRegion<_Key>,
    {
        __map_iterator::from___value_type(self.__tree.__lower_bound_unique::<_Key, pair<_Key, _Tp>>(__k))
    }

    #[inline]
    pub unsafe fn upper_bound_mut<T: Copy>(
        &self,
        __k: Ptr<_Key>,
    ) -> __map_iterator<__tree_iterator<__value_type<_Key, _Tp>, Ptr<T>>>
    where
        __tree<__value_type<_Key, _Tp>, __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>, _Allocator>:
            LowerUpperBoundUniqueImpl<_Key>,
    {
        __map_iterator::from___value_type(self.__tree.__upper_bound_unique_mut::<_Key, T>(__k))
    }

    #[inline]
    pub unsafe fn upper_bound<T: Copy>(
        &self,
        __k: Ptr<_Key>,
    ) -> __map_const_iterator<__tree_const_iterator<__value_type<_Key, _Tp>, Ptr<T>>>
    where
        __tree<__value_type<_Key, _Tp>, __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>, _Allocator>:
            LowerUpperBoundUniqueImpl<_Key>,
    {
        __map_const_iterator::from___value_type(self.__tree.__upper_bound_unique::<_Key, T>(__k))
    }
}

impl<_Key: Copy, _Compare: Copy> map<_Key, _Key, _Compare, allocator<pair<_Key, _Key>>> {
    #[inline]
    pub unsafe fn end_2(
        &self,
    ) -> __map_const_iterator<
        __tree_const_iterator<__value_type<_Key, _Key>, Ptr<__tree_node<__value_type<_Key, _Key>, pair<_Key, _Key>>>>,
    > {
        __map_const_iterator::from___value_type(
            self.__tree.end::<__tree_node<__value_type<_Key, _Key>, pair<_Key, _Key>>>(),
        )
    }
}

#[cfg(feature = "v8")]
impl<_Key: Copy, _Tp: Copy, _Compare: Copy>
    MapPairZoneAllocator<_Key, _Tp, _Compare, __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>
{
    #[inline]
    pub unsafe fn empty(&self) -> bool { self.__tree.size() == 0 }

    #[inline]
    pub unsafe fn insert(
        &self,
        __p: Ptr<pair<_Key, _Tp>>,
    ) -> pair<
        __map_iterator<
            __tree_iterator<__value_type<_Key, _Tp>, Ptr<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >,
        bool,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __tree_2<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >: FindEqualAstRawString<_Key> + FindEqualAstRawString<pair<_Key, _Tp>>,
    {
        pair::<
            __map_iterator<
                __tree_iterator<__value_type<_Key, _Tp>, Ptr<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
            >,
            bool,
        >::from_pair(self.__tree.__emplace_unique_pair(__p))
    }

    #[inline]
    pub unsafe fn insert_pair(
        &self,
        __p: Ptr<pair<_Key, _Tp>>,
    ) -> pair<
        __map_iterator<
            __tree_iterator<__value_type<_Key, _Tp>, Ptr<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >,
        bool,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __tree_2<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >: FindEqualAstRawString<_Key> + FindEqualAstRawString<pair<_Key, _Tp>>,
    {
        pair::<
            __map_iterator<
                __tree_iterator<__value_type<_Key, _Tp>, Ptr<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
            >,
            bool,
        >::from_pair(self.__tree.__emplace_unique_pair_2(__p))
    }

    #[inline]
    pub unsafe fn insert_2<_Pp: Copy, T: Copy>(
        &self,
        __p: Ptr<pair<_Key, T>>,
    ) -> pair<
        __map_iterator<
            __tree_iterator<__value_type<_Key, _Tp>, Ptr<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >,
        bool,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __tree_2<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >: FindEqualAstRawString<_Key>
            + ConstructNodeAstModuleRequest<
                pair<_Key, T>,
                __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
                ZoneAllocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
                _Pp,
            > + FindEqualAstRawString<pair<_Key, _Tp>>,
    {
        pair::<
            __map_iterator<
                __tree_iterator<__value_type<_Key, _Tp>, Ptr<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
            >,
            bool,
        >::from_pair(self.__tree.__emplace_unique_5::<_Pp, pair<_Key, T>, _Key>(__p))
    }

    #[inline]
    pub unsafe fn erase(
        &self,
        __p: __map_iterator<
            __tree_iterator<__value_type<_Key, _Tp>, Ptr<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >,
    ) -> __map_iterator<
        __tree_iterator<__value_type<_Key, _Tp>, Ptr<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
    > {
        __map_iterator::from___value_type(self.__tree.erase(__tree_const_iterator::from___tree_iterator(__p.__i)))
    }

    #[inline]
    pub unsafe fn clear(&self) { self.__tree.clear(); }
}

impl<_Tp: Copy> map<string, _Tp, less<string>, allocator<pair<string, _Tp>>> {
    #[inline]
    pub unsafe fn at_i8<const N: usize>(&self, __arg: Ptr<[i8; N]>) -> Ptr<_Tp> {
        let __child = self.__tree.__find_equal(__arg).second;
        if (*__child).is_null() {
            __throw_out_of_range_2(c"map::at:  key not found".p());
        }
        __static_fancy_pointer_cast::<_, __tree_node<__value_type<string, _Tp>, pair<string, _Tp>>>(*__child)
            .__get_value()
            .second
            .p()
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn emplace_2<_Args1: Copy>(
        &self,
        __args: Ptr<string>,
        __args_2: Ptr<_Tp>,
    ) -> pair<
        __map_iterator<
            __tree_iterator<__value_type<string, _Tp>, Ptr<__tree_node<__value_type<string, _Tp>, pair<string, _Tp>>>>,
        >,
        bool,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<string, _Tp>, pair<string, _Tp>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<string, _Tp>, pair<string, _Tp>>>>,
        >: rt::Destroy,
        __tree_node<__value_type<string, _Tp>, pair<string, _Tp>>:
            ConstructWithNaString<_Tp, allocator<__tree_node<__value_type<string, _Tp>, pair<string, _Tp>>>, _Args1>,
    {
        pair::<
            __map_iterator<
                __tree_iterator<
                    __value_type<string, _Tp>,
                    Ptr<__tree_node<__value_type<string, _Tp>, pair<string, _Tp>>>,
                >,
            >,
            bool,
        >::from_pair::<
            __tree_iterator<__value_type<string, _Tp>, Ptr<__tree_node<__value_type<string, _Tp>, pair<string, _Tp>>>>,
        >(self.__tree.__emplace_unique_4::<_Args1>(__args, __args_2))
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn insert_string_pair(
        &self,
        __v: Ptr<pair<string, _Tp>>,
    ) -> pair<
        __map_iterator<
            __tree_iterator<__value_type<string, _Tp>, Ptr<__tree_node<__value_type<string, _Tp>, pair<string, _Tp>>>>,
        >,
        bool,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<string, _Tp>, pair<string, _Tp>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<string, _Tp>, pair<string, _Tp>>>>,
        >: rt::Destroy,
        Ptr<__tree_node<__value_type<string, _Tp>, pair<string, _Tp>>>: ConstructAtItem<
                allocator<__tree_node<__value_type<string, _Tp>, pair<string, _Tp>>>,
                Ptr<pair<string, _Tp>>,
                Ptr<allocator<__tree_node<__value_type<string, _Tp>, pair<string, _Tp>>>>,
                pair<string, _Tp>,
            >,
    {
        pair::<
            __map_iterator<
                __tree_iterator<
                    __value_type<string, _Tp>,
                    Ptr<__tree_node<__value_type<string, _Tp>, pair<string, _Tp>>>,
                >,
            >,
            bool,
        >::from_pair::<
            __tree_iterator<__value_type<string, _Tp>, Ptr<__tree_node<__value_type<string, _Tp>, pair<string, _Tp>>>>,
        >(self.__tree.__emplace_unique_string_pair(__v))
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn find_mut_string(
        &self,
        __k: Ptr<string>,
    ) -> __map_iterator<
        __tree_iterator<__value_type<string, _Tp>, Ptr<__tree_node<__value_type<string, _Tp>, pair<string, _Tp>>>>,
    > {
        __map_iterator::from___value_type(self.__tree.find_mut_string(__k))
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn find_string(
        &self,
        __k: Ptr<string>,
    ) -> __map_const_iterator<
        __tree_const_iterator<
            __value_type<string, _Tp>,
            Ptr<__tree_node<__value_type<string, _Tp>, pair<string, _Tp>>>,
        >,
    > {
        __map_const_iterator::from___value_type(self.__tree.find_2(__k))
    }

    #[cfg(feature = "v8")]
    pub unsafe fn index_copy_string_2(&self, __k: Ptr<string>) -> Ptr<_Tp>
    where
        unique_ptr_2<
            __tree_node<__value_type<string, _Tp>, pair<string, _Tp>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<string, _Tp>, pair<string, _Tp>>>>,
        >: rt::Destroy,
        _Tp: v8_maybe::New,
    {
        self.__tree
            .__emplace_unique_string_tuple_piecewise_construct_t_2(
                PIECEWISE_CONSTRUCT_STATIC.p(),
                Ptr::to(&mut forward_as_tuple_with_arg(__k)),
                Ptr::to(&mut forward_as_tuple_2()),
            )
            .first
            .arrow()
            .second
            .p()
    }

    #[cfg(feature = "torque_base")]
    pub unsafe fn index_copy_string(&self, __k: Ptr<string>) -> Ptr<_Tp>
    where
        unique_ptr_2<
            __tree_node<__value_type<string, _Tp>, pair<string, _Tp>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<string, _Tp>, pair<string, _Tp>>>>,
        >: rt::Destroy,
        __tree<
            __value_type<string, _Tp>,
            __map_value_compare<string, pair<string, _Tp>, less<string>>,
            allocator<pair<string, _Tp>>,
        >: ConstructNodePiecewiseConstructT<string, _Tp, tuple_1<Ptr<string>>>,
    {
        self.__tree
            .__emplace_unique_string_tuple_piecewise_construct_t(
                PIECEWISE_CONSTRUCT_STATIC.p(),
                Ptr::to(&mut forward_as_tuple_with_arg(__k)),
                Ptr::to(&mut forward_as_tuple_2()),
            )
            .first
            .arrow()
            .second
            .p()
    }

    pub unsafe fn at_string(&self, __k: Ptr<string>) -> Ptr<_Tp> {
        let __child = self.__tree.__find_equal(__k).second;
        if (*__child).is_null() {
            __throw_out_of_range_2(c"map::at:  key not found".p());
        }
        __static_fancy_pointer_cast::<_, __tree_node<__value_type<string, _Tp>, pair<string, _Tp>>>(*__child)
            .__get_value()
            .second
            .p()
    }
}

#[cfg(feature = "torque_base")]
impl JsonObject {
    #[inline]
    pub unsafe fn at_i8_2<const N: usize>(&self, __arg: Ptr<[i8; N]>) -> Ptr<JsonValue> {
        let __child = self.__tree.__find_equal_2(__arg).second;
        if (*__child).is_null() {
            {
                __throw_out_of_range(c"map::at:  key not found".p());
                return rt::nothing();
            };
        }
        __static_fancy_pointer_cast::<_, TreeNodeJsonValue>(*__child).__get_value().second.p()
    }
}

#[cfg(feature = "v8")]
impl<_Key: Copy, _Tp: Copy>
    MapPairZoneAllocator<_Key, _Tp, less<_Key>, __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>
{
    #[inline]
    pub unsafe fn emplace_ref_2(
        &self,
        __args: Ptr<_Key>,
        __args_2: Ptr<_Tp>,
    ) -> pair<
        __map_iterator<
            __tree_iterator<__value_type<_Key, _Tp>, Ptr<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >,
        bool,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __tree_2<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >: FindEqualAstRawString<_Key> + FindEqualAstRawString<pair<_Key, _Tp>>,
        pair<_Key, _Tp>: iterator::New<_Key, Ptr<_Tp>, Ptr<_Key>, Ptr<_Tp>>,
    {
        pair::<
            __map_iterator<
                __tree_iterator<__value_type<_Key, _Tp>, Ptr<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
            >,
            bool,
        >::from_pair(self.__tree.__emplace_unique_ref(__args, __args_2))
    }

    #[inline]
    pub unsafe fn emplace_2(
        &self,
        __args: Ptr<_Key>,
        __args_2: Ptr<_Tp>,
    ) -> pair<
        __map_iterator<
            __tree_iterator<__value_type<_Key, _Tp>, Ptr<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >,
        bool,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __tree_2<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >: FindEqualAstRawString<_Key> + FindEqualAstRawString<pair<_Key, _Tp>>,
    {
        pair::<
            __map_iterator<
                __tree_iterator<__value_type<_Key, _Tp>, Ptr<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
            >,
            bool,
        >::from_pair(self.__tree.__emplace_unique_3(__args, __args_2))
    }

    #[inline]
    pub unsafe fn emplace_ref_move(
        &self,
        __args: Ptr<_Key>,
        __args_2: Ptr<_Tp>,
    ) -> pair<
        __map_iterator<
            __tree_iterator<__value_type<_Key, _Tp>, Ptr<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >,
        bool,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __tree_2<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >: FindEqualAstRawString<_Key> + FindEqualAstRawString<pair<_Key, _Tp>>,
        pair<_Key, _Tp>: iterator::New<_Key, _Tp, Ptr<_Key>, _Tp>,
    {
        pair::<
            __map_iterator<
                __tree_iterator<__value_type<_Key, _Tp>, Ptr<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
            >,
            bool,
        >::from_pair(self.__tree.__emplace_unique::<_Tp, _Tp, _Key>(__args, __args_2))
    }

    #[inline]
    pub unsafe fn emplace_3(
        &self,
        __args: Ptr<_Key>,
        __args_2: Ptr<_Tp>,
    ) -> pair<
        __map_iterator<
            __tree_iterator<__value_type<_Key, _Tp>, Ptr<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >,
        bool,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __lazy_compare_result<LessVoid, _Key>: Less_2 + Greater_2,
    {
        pair::<
            __map_iterator<
                __tree_iterator<__value_type<_Key, _Tp>, Ptr<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
            >,
            bool,
        >::from_pair(self.__tree.__emplace_unique_4(__args, __args_2))
    }

    #[inline]
    pub unsafe fn insert_pair_3(
        &self,
        __v: Ptr<pair<_Key, _Tp>>,
    ) -> pair<
        __map_iterator<
            __tree_iterator<__value_type<_Key, _Tp>, Ptr<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >,
        bool,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __tree_2<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >: FindEqualAstRawString<_Key> + FindEqualAstRawString<pair<_Key, _Tp>>,
        Ptr<pair<_Key, _Tp>>: ConstructAtChunkSourceChunk<Ptr<pair<_Key, _Tp>>, pair<_Key, _Tp>, 0, 0, false>,
    {
        pair::<
            __map_iterator<
                __tree_iterator<__value_type<_Key, _Tp>, Ptr<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
            >,
            bool,
        >::from_pair(self.__tree.__emplace_unique_6::<pair<_Key, _Tp>, _Key>(__v))
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<_Tp: Copy> MapPairZoneAllocator<i32, _Tp, less<i32>, __tree_node_2<__value_type<i32, _Tp>, pair<i32, _Tp>>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn emplace_i32(
        &self,
        __args: Ptr<i32>,
        __args_2: Ptr<_Tp>,
    ) -> pair<
        __map_iterator<
            __tree_iterator<__value_type<i32, _Tp>, Ptr<__tree_node_2<__value_type<i32, _Tp>, pair<i32, _Tp>>>>,
        >,
        bool,
    >
    where
        unique_ptr_2<
            __tree_node_2<__value_type<i32, _Tp>, pair<i32, _Tp>>,
            __tree_node_destructor<ZoneAllocator<__tree_node_2<__value_type<i32, _Tp>, pair<i32, _Tp>>>>,
        >: rt::Destroy,
    {
        pair::<
            __map_iterator<
                __tree_iterator<__value_type<i32, _Tp>, Ptr<__tree_node_2<__value_type<i32, _Tp>, pair<i32, _Tp>>>>,
            >,
            bool,
        >::from_pair(self.__tree.__emplace_unique_i32(__args, __args_2))
    }
}

#[cfg(feature = "v8")]
impl MapI32I32ZoneAllocator {
    #[inline]
    pub unsafe fn emplace(&self, __args: Ptr<i32>, __args_2: Ptr<i32>) -> pair<MapIteratorI32I32, bool> {
        pair::<MapIteratorI32I32, bool>::from_pair(
            self.__tree.__emplace_unique::<Ptr<i32>, Ptr<i32>, _>(__args, __args_2),
        )
    }
}

#[cfg(feature = "v8")]
impl<_Key: Copy, T: Copy, _Compare: Copy>
    MapPairZoneAllocator<_Key, Ptr<T>, _Compare, __tree_node<__value_type<_Key, Ptr<T>>, pair<_Key, Ptr<T>>>>
{
    #[inline]
    pub unsafe fn emplace<_Args0: Copy, U: Copy, V: Copy, W: Copy>(
        &self,
        __args: Ptr<U>,
        __args_2: Ptr<Ptr<V>>,
    ) -> pair<
        __map_iterator<
            __tree_iterator<
                __value_type<_Key, Ptr<T>>,
                Ptr<__tree_node<__value_type<_Key, Ptr<T>>, pair<_Key, Ptr<T>>>>,
            >,
        >,
        bool,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<_Key, Ptr<T>>, pair<_Key, Ptr<T>>>,
            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<_Key, Ptr<T>>, pair<_Key, Ptr<T>>>>>,
        >: rt::Destroy,
        __tree_2<
            __value_type<_Key, Ptr<T>>,
            __map_value_compare<_Key, pair<_Key, Ptr<T>>, _Compare>,
            ZoneAllocator<pair<_Key, Ptr<T>>>,
            ZoneAllocator<__tree_node<__value_type<_Key, Ptr<T>>, pair<_Key, Ptr<T>>>>,
        >: FindEqualAstRawString<_Key> + FindEqualAstRawString<pair<_Key, Ptr<T>>>,
        pair<_Key, Ptr<T>>: iterator::New<U, Ptr<V>, _Args0, Ptr<W>>,
    {
        pair::<
            __map_iterator<
                __tree_iterator<
                    __value_type<_Key, Ptr<T>>,
                    Ptr<__tree_node<__value_type<_Key, Ptr<T>>, pair<_Key, Ptr<T>>>>,
                >,
            >,
            bool,
        >::from_pair(self.__tree.__emplace_unique_2::<_Args0, U, V, W>(__args, __args_2))
    }

    #[inline]
    pub unsafe fn insert_with_last<_InputIterator: Copy>(&self, __first: _InputIterator, __last: _InputIterator)
    where
        __tree_2<
            __value_type<_Key, Ptr<T>>,
            __map_value_compare<_Key, pair<_Key, Ptr<T>>, _Compare>,
            ZoneAllocator<pair<_Key, Ptr<T>>>,
            ZoneAllocator<__tree_node<__value_type<_Key, Ptr<T>>, pair<_Key, Ptr<T>>>>,
        >: InsertRangeUniqueU32<_InputIterator>,
    {
        <__tree_2<
            __value_type<_Key, Ptr<T>>,
            __map_value_compare<_Key, pair<_Key, Ptr<T>>, _Compare>,
            ZoneAllocator<pair<_Key, Ptr<T>>>,
            ZoneAllocator<__tree_node<__value_type<_Key, Ptr<T>>, pair<_Key, Ptr<T>>>>,
        > as InsertRangeUniqueU32<_InputIterator>>::__insert_range_unique(&self.__tree, __first, __last);
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy>
    MapPairZoneAllocator<MoveKey, _Tp, less<MoveKey>, __tree_node<__value_type<MoveKey, _Tp>, pair<MoveKey, _Tp>>>
{
    #[inline]
    pub unsafe fn emplace_move_key(
        &self,
        __args: Ptr<pair<MoveKey, _Tp>>,
    ) -> pair<
        __map_iterator<
            __tree_iterator<
                __value_type<MoveKey, _Tp>,
                Ptr<__tree_node<__value_type<MoveKey, _Tp>, pair<MoveKey, _Tp>>>,
            >,
        >,
        bool,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<MoveKey, _Tp>, pair<MoveKey, _Tp>>,
            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<MoveKey, _Tp>, pair<MoveKey, _Tp>>>>,
        >: rt::Destroy,
        Ptr<pair<MoveKey, _Tp>>: ConstructAtChunkSourceChunk<Ptr<pair<MoveKey, _Tp>>, pair<MoveKey, _Tp>, 0, 0, false>,
    {
        pair::<
            __map_iterator<
                __tree_iterator<
                    __value_type<MoveKey, _Tp>,
                    Ptr<__tree_node<__value_type<MoveKey, _Tp>, pair<MoveKey, _Tp>>>,
                >,
            >,
            bool,
        >::from_pair(self.__tree.__emplace_unique_6::<pair<MoveKey, _Tp>, MoveKey>(__args))
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy>
    MapPairZoneAllocator<
        Ptr<TopLevelLiveRange>,
        _Tp,
        less<Ptr<TopLevelLiveRange>>,
        __tree_node<__value_type<Ptr<TopLevelLiveRange>, _Tp>, pair<Ptr<TopLevelLiveRange>, _Tp>>,
    >
{
    #[inline]
    pub unsafe fn emplace_top_level_live_range(
        &self,
        __args: Ptr<pair<Ptr<TopLevelLiveRange>, _Tp>>,
    ) -> pair<
        __map_iterator<
            __tree_iterator<
                __value_type<Ptr<TopLevelLiveRange>, _Tp>,
                Ptr<__tree_node<__value_type<Ptr<TopLevelLiveRange>, _Tp>, pair<Ptr<TopLevelLiveRange>, _Tp>>>,
            >,
        >,
        bool,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<Ptr<TopLevelLiveRange>, _Tp>, pair<Ptr<TopLevelLiveRange>, _Tp>>,
            __tree_node_destructor<
                ZoneAllocator<
                    __tree_node<__value_type<Ptr<TopLevelLiveRange>, _Tp>, pair<Ptr<TopLevelLiveRange>, _Tp>>,
                >,
            >,
        >: rt::Destroy,
    {
        pair::<
            __map_iterator<
                __tree_iterator<
                    __value_type<Ptr<TopLevelLiveRange>, _Tp>,
                    Ptr<__tree_node<__value_type<Ptr<TopLevelLiveRange>, _Tp>, pair<Ptr<TopLevelLiveRange>, _Tp>>>,
                >,
            >,
            bool,
        >::from_pair(
            self.__tree.__emplace_unique_5::<pair<Ptr<TopLevelLiveRange>, _Tp>, _, Ptr<TopLevelLiveRange>>(__args),
        )
    }
}

impl<_Tp: Copy, _Allocator: Copy> map<usize, _Tp, less<usize>, _Allocator> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_hint<_Args0: Copy, _Args1: Copy, T: Copy>(
        &self,
        __p: __map_const_iterator<
            __tree_const_iterator<
                __value_type<usize, _Tp>,
                Ptr<__tree_node<__value_type<usize, _Tp>, pair<usize, _Tp>>>,
            >,
        >,
        __args: Ptr<usize>,
        __args_2: Ptr<_Tp>,
    ) -> __map_iterator<
        __tree_iterator<__value_type<usize, _Tp>, Ptr<__tree_node<__value_type<usize, _Tp>, pair<usize, _Tp>>>>,
    >
    where
        unique_ptr_2<__tree_node<__value_type<usize, _Tp>, pair<usize, _Tp>>, __tree_node_destructor<T>>: rt::Destroy,
        __tree<__value_type<usize, _Tp>, __map_value_compare<usize, pair<usize, _Tp>, less<usize>>, _Allocator>:
            FindEqualWithHint<__value_type<usize, _Tp>, pair<usize, _Tp>, usize>
                + ConstructNodeU8<
                    Ptr<usize>,
                    Ptr<_Tp>,
                    __tree_node<__value_type<usize, _Tp>, pair<usize, _Tp>>,
                    T,
                    _Args0,
                    _Args1,
                > + FindEqualWithHint<__value_type<usize, _Tp>, pair<usize, _Tp>, pair<usize, _Tp>>,
    {
        __map_iterator::from___value_type(
            self.__tree.__emplace_hint_unique_2::<_Args0, _Args1, T>(__p.__i, __args, __args_2).first,
        )
    }

    #[inline]
    pub unsafe fn erase_with_usize<T: Copy>(
        &self,
        __f: __map_const_iterator<
            __tree_const_iterator<
                __value_type<usize, _Tp>,
                Ptr<__tree_node<__value_type<usize, _Tp>, pair<usize, _Tp>>>,
            >,
        >,
        __l: __map_const_iterator<
            __tree_const_iterator<
                __value_type<usize, _Tp>,
                Ptr<__tree_node<__value_type<usize, _Tp>, pair<usize, _Tp>>>,
            >,
        >,
    ) -> __map_iterator<
        __tree_iterator<__value_type<usize, _Tp>, Ptr<__tree_node<__value_type<usize, _Tp>, pair<usize, _Tp>>>>,
    >
    where
        allocator_traits<T>: Deallocate<T, __tree_node<__value_type<usize, _Tp>, pair<usize, _Tp>>>,
    {
        __map_iterator::from___value_type(
            self.__tree.erase_with___tree_const_iterator::<pair<usize, _Tp>, T>(__f.__i, __l.__i),
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> map<Ptr<T>, HeadAndTail, less<Ptr<T>>, allocator<pair<Ptr<T>, HeadAndTail>>> {
    #[inline]
    pub unsafe fn insert_copy(
        &self,
        __v: Ptr<pair<Ptr<T>, HeadAndTail>>,
    ) -> pair<
        __map_iterator<
            __tree_iterator<
                __value_type<Ptr<T>, HeadAndTail>,
                Ptr<__tree_node<__value_type<Ptr<T>, HeadAndTail>, pair<Ptr<T>, HeadAndTail>>>,
            >,
        >,
        bool,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<Ptr<T>, HeadAndTail>, pair<Ptr<T>, HeadAndTail>>,
            __tree_node_destructor<
                allocator<__tree_node<__value_type<Ptr<T>, HeadAndTail>, pair<Ptr<T>, HeadAndTail>>>,
            >,
        >: rt::Destroy,
        __tree<
            __value_type<Ptr<T>, HeadAndTail>,
            __map_value_compare<Ptr<T>, pair<Ptr<T>, HeadAndTail>, less<Ptr<T>>>,
            allocator<pair<Ptr<T>, HeadAndTail>>,
        >: FindEqual<Ptr<T>> + FindEqual<pair<Ptr<T>, HeadAndTail>>,
    {
        pair::<
            __map_iterator<
                __tree_iterator<
                    __value_type<Ptr<T>, HeadAndTail>,
                    Ptr<__tree_node<__value_type<Ptr<T>, HeadAndTail>, pair<Ptr<T>, HeadAndTail>>>,
                >,
            >,
            bool,
        >::from_pair(self.__tree.__emplace_unique::<Ptr<pair<Ptr<T>, HeadAndTail>>, Ptr<T>>(__v))
    }
}

impl<_Tp: Copy> map<u32, _Tp, less<u32>, allocator<pair<u32, _Tp>>> {
    #[inline]
    pub unsafe fn find_u32(
        &self,
        __k: Ptr<u32>,
    ) -> __map_const_iterator<
        __tree_const_iterator<__value_type<u32, _Tp>, Ptr<__tree_node_2<__value_type<u32, _Tp>, pair<u32, _Tp>>>>,
    >
    where
        __tree<__value_type<u32, _Tp>, __map_value_compare<u32, pair<u32, _Tp>, less<u32>>, allocator<pair<u32, _Tp>>>:
            FindEqual<u32>,
    {
        __map_const_iterator::from___value_type(
            self.__tree.find::<u32, __tree_node_2<__value_type<u32, _Tp>, pair<u32, _Tp>>>(__k),
        )
    }
}

impl rt::Destroy for MapStringBasicStringString {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapStringBasicStringString) { MapStringBasicStringString::destroy_2(&*this) }
}

impl rt::Destroy for MapUsizeString {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapUsizeString) { MapUsizeString::destroy_2(&*this) }
}

pub trait Assign<T>: Sized {
    unsafe fn assign(&self, __t: Ptr<Self>) -> Ptr<Self>;
}

pub trait Assign_2: Sized {
    unsafe fn assign(&self, __t: Ptr<Self>) -> Ptr<Self>;
}

impl<_Key: Copy, _Tp: Copy, _Allocator: Copy> Begin<_Key, _Tp, __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>
    for map<_Key, _Tp, less<_Key>, _Allocator>
{
    #[inline(always)]
    unsafe fn begin(
        &self,
    ) -> __map_const_iterator<
        __tree_const_iterator<__value_type<_Key, _Tp>, Ptr<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
    > {
        map::<_Key, _Tp, less<_Key>, _Allocator>::begin(self)
    }
}

rt::forward!(MapI32I32Allocator as Begin<i32, i32, TreeNodeI32I32ValueType>: begin(&self) -> MapConstIteratorI32I32 = Self::begin_3);
rt::forward!(MapU32U32 as Begin<u32, u32, TreeNodeU32U32>: begin(&self) -> MapConstIteratorU32U32 = Self::begin_3);
#[cfg(feature = "unittests")]
rt::forward!(MapInterpreterStateKey as Begin<InterpreterStateKey, InterpreterStateKey, TreeNodeInterpreterStateKey>: begin(&self) -> MapConstIteratorInterpreterStateKey = Self::begin_3);
#[cfg(feature = "v8")]
rt::forward!(MapOpIndex as Begin<OpIndex, OpIndex, TreeNodeOpIndex>: begin(&self) -> MapConstIteratorOpIndex = Self::begin_3);
rt::forward!(MapI32Pair as Begin<i32, pair<i32, i32>, TreeNodeI32Pair>: begin(&self) -> __map_const_iterator<TreeConstIteratorI32ValueTypeI32Pair> = Self::begin_2);
rt::forward!(MapU32I32Allocator as Begin<i32, u32, TreeNodeU32I32>: begin(&self) -> MapConstIteratorU32I32 = Self::begin_2);
#[cfg(feature = "v8")]
rt::forward!(CompilationPriorities as Begin<u32, CompilationPriority, TreeNodeCompilationPriority>: begin(&self) -> MapConstIteratorCompilationPriority = Self::begin_2);
#[cfg(feature = "unittests")]
rt::forward!(MapI32UseCounterFeature as Begin<UseCounterFeature, i32, TreeNodeI32UseCounterFeature>: begin(&self) -> MapConstIteratorI32UseCounterFeature = Self::begin_2);
#[cfg(feature = "unittests")]
rt::forward!(MapI32MachineRepresentation as Begin<MachineRepresentation, i32, TreeNodeI32MachineRepresentation>: begin(&self) -> MapConstIteratorI32MachineRepresentation = Self::begin_2);

impl<_Key: Copy, _Tp: Copy, _Allocator: Copy> End<_Key, _Tp, __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>
    for map<_Key, _Tp, less<_Key>, _Allocator>
{
    #[inline(always)]
    unsafe fn end(
        &self,
    ) -> __map_const_iterator<
        __tree_const_iterator<__value_type<_Key, _Tp>, Ptr<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
    > {
        map::<_Key, _Tp, less<_Key>, _Allocator>::end(self)
    }
}

rt::forward!(MapI32I32Allocator as End<i32, i32, TreeNodeI32I32ValueType>: end(&self) -> MapConstIteratorI32I32 = Self::end_4);
rt::forward!(MapU8 as End<u8, u8, TreeNodeU8>: end(&self) -> MapConstIteratorU8 = Self::end_4);
#[cfg(feature = "unittests")]
rt::forward!(MapInterpreterStateKey as End<InterpreterStateKey, InterpreterStateKey, TreeNodeInterpreterStateKey>: end(&self) -> MapConstIteratorInterpreterStateKey = Self::end_4);
#[cfg(feature = "v8")]
rt::forward!(MapOpIndex as End<OpIndex, OpIndex, TreeNodeOpIndex>: end(&self) -> MapConstIteratorOpIndex = Self::end_4);
rt::forward!(MapI32Pair as End<i32, pair<i32, i32>, TreeNodeI32Pair>: end(&self) -> __map_const_iterator<TreeConstIteratorI32ValueTypeI32Pair> = Self::end_3);
rt::forward!(MapU32I32Allocator as End<i32, u32, TreeNodeU32I32>: end(&self) -> MapConstIteratorU32I32 = Self::end_3);

impl<T: Copy> End<u32, T, __tree_node_2<__value_type<u32, T>, pair<u32, T>>>
    for map<u32, T, less<u32>, allocator<pair<u32, T>>>
{
    #[inline(always)]
    unsafe fn end(
        &self,
    ) -> __map_const_iterator<
        __tree_const_iterator<__value_type<u32, T>, Ptr<__tree_node_2<__value_type<u32, T>, pair<u32, T>>>>,
    > {
        map::<u32, T, less<u32>, allocator<pair<u32, T>>>::end_3(self)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MapI32UseCounterFeature as End<UseCounterFeature, i32, TreeNodeI32UseCounterFeature>: end(&self) -> MapConstIteratorI32UseCounterFeature = Self::end_3);
#[cfg(feature = "unittests")]
rt::forward!(MapI32MachineRepresentation as End<MachineRepresentation, i32, TreeNodeI32MachineRepresentation>: end(&self) -> MapConstIteratorI32MachineRepresentation = Self::end_3);

pub trait EmplaceUniqueWrapperTypeInfo<T, U, V, W, _Args0, _Args1, X>: Sized {
    unsafe fn __emplace_unique(
        &self,
        __args: Ptr<T>,
        __args_2: Ptr<U>,
    ) -> pair<__tree_iterator<__value_type<T, V>, Ptr<W>>, bool>;
}

pub trait EmplaceUniqueAstRawString<T, U, V, W, _Args0, _Args1>: Sized {
    unsafe fn __emplace_unique(
        &self,
        __args: Ptr<T>,
        __args_2: Ptr<U>,
    ) -> pair<__tree_iterator<__value_type<T, V>, Ptr<W>>, bool>;
}

#[cfg(feature = "v8")]
impl<_Key: Copy, _Tp: Copy, T: Copy, _Compare: Copy> Emplace<_Key, _Tp, T, Ptr<_Key>, Ptr<_Tp>>
    for MapPairZoneAllocator<_Key, _Tp, _Compare, T>
where
    __tree_2<
        __value_type<_Key, _Tp>,
        __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
        ZoneAllocator<pair<_Key, _Tp>>,
        ZoneAllocator<T>,
    >: EmplaceUniqueAstRawString<_Key, _Tp, _Tp, T, Ptr<_Key>, Ptr<_Tp>>,
{
    #[inline(always)]
    unsafe fn emplace(
        &self,
        __args: Ptr<_Key>,
        __args_2: Ptr<_Tp>,
    ) -> pair<__map_iterator<__tree_iterator<__value_type<_Key, _Tp>, Ptr<T>>>, bool> {
        MapPairZoneAllocator::<_Key, _Tp, _Compare, T>::emplace_ref(self, __args, __args_2)
    }
}

#[cfg(feature = "v8")]
rt::forward!(MapU32Smi as Emplace<TaggedSmi, u32, TreeNodeU32Smi, Ptr<TaggedSmi>, u32>: emplace(&self, __args: Ptr<TaggedSmi>, __args_2: Ptr<u32>) -> pair<MapIteratorU32Smi, bool> = Self::emplace_ref_move);
#[cfg(feature = "v8")]
rt::forward!(MapMigrateMovesDummy as Emplace<MoveKey, MigrateMovesDummy, TreeNodeMigrateMovesDummy, Ptr<MoveKey>, MigrateMovesDummy>: emplace(&self, __args: Ptr<MoveKey>, __args_2: Ptr<MigrateMovesDummy>) -> pair<MapIteratorMigrateMovesDummy, bool> = Self::emplace_ref_move);
#[cfg(feature = "v8")]
rt::forward!(MapChooseOneOfTwoPredecessorStatesDummy as Emplace<Ptr<TopLevelLiveRange>, ChooseOneOfTwoPredecessorStatesDummy, TreeNodeChooseOneOfTwoPredecessorStatesDummy, Ptr<Ptr<TopLevelLiveRange>>, ChooseOneOfTwoPredecessorStatesDummy>: emplace(&self, __args: Ptr<Ptr<TopLevelLiveRange>>, __args_2: Ptr<ChooseOneOfTwoPredecessorStatesDummy>) -> pair<MapIteratorChooseOneOfTwoPredecessorStatesDummy, bool> = Self::emplace_ref_move);
#[cfg(feature = "v8")]
rt::forward!(MapI32TopLevelLiveRange as Emplace<Ptr<TopLevelLiveRange>, i32, TreeNodeI32TopLevelLiveRange, Ptr<TopLevelLiveRange>, i32>: emplace(&self, __args: Ptr<Ptr<TopLevelLiveRange>>, __args_2: Ptr<i32>) -> pair<MapIteratorI32TopLevelLiveRange, bool> = Self::emplace);

pub trait EmplaceUnique<T, _Tp, U, _Args0, V, W>: Sized {
    unsafe fn __emplace_unique(&self, __args: Ptr<T>) -> pair<__tree_iterator<_Tp, Ptr<U>>, bool>;
}

pub trait EmplaceUniqueAstModuleRequest<T, _Tp, U, _Args0, V>: Sized {
    unsafe fn __emplace_unique(&self, __args: Ptr<T>) -> pair<__tree_iterator<_Tp, Ptr<U>>, bool>;
}

pub trait InsertRangeUnique<_InIter>: Sized {
    unsafe fn __insert_range_unique(&self, __first: _InIter, __last: _InIter);
}

pub trait InsertRangeUniqueU32<_InIter>: Sized {
    unsafe fn __insert_range_unique(&self, __first: _InIter, __last: _InIter);
}

pub trait EmplaceUniquePiecewiseConstructT<T, _Args2, U, V, _Args1>: Sized {
    unsafe fn __emplace_unique(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<_Args1>,
        __args_3: Ptr<_Args2>,
    ) -> pair<__tree_iterator<__value_type<T, U>, Ptr<V>>, bool>;
}

pub trait Arrow<T, U>: Sized {
    unsafe fn arrow(&self) -> Ptr<pair<T, U>>;
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<_Tp: Copy, _Compare: Copy>
    MapPairZoneAllocator<
        Ptr<AstRawString>,
        _Tp,
        _Compare,
        __tree_node<__value_type<Ptr<AstRawString>, _Tp>, pair<Ptr<AstRawString>, _Tp>>,
    >
{
    #[cfg(feature = "unittests")]
    pub unsafe fn at(&self, __k: Ptr<Ptr<AstRawString>>) -> Ptr<_Tp>
    where
        __tree_2<
            __value_type<Ptr<AstRawString>, _Tp>,
            __map_value_compare<Ptr<AstRawString>, pair<Ptr<AstRawString>, _Tp>, _Compare>,
            ZoneAllocator<pair<Ptr<AstRawString>, _Tp>>,
            ZoneAllocator<__tree_node<__value_type<Ptr<AstRawString>, _Tp>, pair<Ptr<AstRawString>, _Tp>>>,
        >: FindEqualAstRawString<Ptr<AstRawString>>,
    {
        let __child = self.__tree.__find_equal::<Ptr<AstRawString>>(__k).second;
        if (*__child).is_null() {
            __throw_out_of_range_2(c"map::at:  key not found".p());
        }
        __static_fancy_pointer_cast::<_, __tree_node<__value_type<Ptr<AstRawString>, _Tp>, pair<Ptr<AstRawString>, _Tp>>>(*__child).__get_value().second.p()
    }
}

#[inline]
pub unsafe fn eq_map<_Key: Copy, _Tp: Copy>(
    __x: Ptr<map<_Key, _Tp, less<_Key>, allocator<pair<_Key, _Tp>>>>,
    __y: Ptr<map<_Key, _Tp, less<_Key>, allocator<pair<_Key, _Tp>>>>,
) -> bool
where
    __map_const_iterator<
        __tree_const_iterator<__value_type<_Key, _Tp>, Ptr<__tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
    >: EqualIterImpl<
            __map_const_iterator<
                __tree_const_iterator<
                    __value_type<_Key, _Tp>,
                    Ptr<__tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
                >,
            >,
            __equal_to,
            __identity,
            __equal_to,
        >,
    map<_Key, _Tp, less<_Key>, allocator<pair<_Key, _Tp>>>: Begin<_Key, _Tp, __tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>
        + End<_Key, _Tp, __tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
{
    __x.size() == __y.size()
        && equal::<
            _,
            _,
            __map_const_iterator<
                __tree_const_iterator<
                    __value_type<_Key, _Tp>,
                    Ptr<__tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
                >,
            >,
            __map_const_iterator<
                __tree_const_iterator<
                    __value_type<_Key, _Tp>,
                    Ptr<__tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
                >,
            >,
            UnwrapIterImplFalse<
                __map_const_iterator<
                    __tree_const_iterator<
                        __value_type<_Key, _Tp>,
                        Ptr<__tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
                    >,
                >,
            >,
            UnwrapIterImplFalse<
                __map_const_iterator<
                    __tree_const_iterator<
                        __value_type<_Key, _Tp>,
                        Ptr<__tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
                    >,
                >,
            >,
        >(
            <map<_Key, _Tp, less<_Key>, allocator<pair<_Key, _Tp>>> as Begin<
                _Key,
                _Tp,
                __tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            >>::begin(&__x),
            <map<_Key, _Tp, less<_Key>, allocator<pair<_Key, _Tp>>> as End<
                _Key,
                _Tp,
                __tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            >>::end(&__x),
            <map<_Key, _Tp, less<_Key>, allocator<pair<_Key, _Tp>>> as Begin<
                _Key,
                _Tp,
                __tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            >>::begin(&__y),
        )
}

#[inline]
pub unsafe fn swap_map<_Key: Copy>(
    __x: Ptr<map<_Key, usize, less<_Key>, allocator<pair<_Key, usize>>>>,
    __y: Ptr<map<_Key, usize, less<_Key>, allocator<pair<_Key, usize>>>>,
) {
    __x.swap(__y);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn erase_if<const N: usize, const M: usize>(
    __c: Ptr<MapI32I32Allocator>,
    mut __pred: KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_5<KnaMap_2<i32, i32, N, M>>,
) -> usize {
    __libcpp_erase_if_container(__c, __pred.p())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct multimap<_Key, _Tp, _Compare, _Allocator, T> {
    pub __tree: T,
    pub _of: PhantomData<(_Key, _Tp, _Compare, _Allocator)>,
}

#[cfg(feature = "v8")]
pub type MultimapSourceTextModuleDescriptorEntry = multimap<
    Ptr<AstRawString>,
    Ptr<SourceTextModuleDescriptorEntry>,
    AstRawStringComparer,
    ZoneAllocator<pair<Ptr<AstRawString>, Ptr<SourceTextModuleDescriptorEntry>>>,
    TreeSourceTextModuleDescriptorEntryAstRawStringComparer,
>;

pub type MultimapTask =
    multimap<f64, unique_ptr<Task, default_delete<Task>>, less<f64>, allocator<PairF64Const>, TreeTask>;

#[cfg(feature = "torque_base")]
pub type MultimapInstanceTypeTree = multimap<
    i32,
    unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>,
    less<i32>,
    allocator<PairI32ConstInstanceTypeTree>,
    TreeInstanceTypeTreeI32,
>;

pub type MultimapI32 = multimap<usize, i32, less<usize>, allocator<pair<usize, i32>>, TreeI32Usize>;

#[cfg(feature = "v8")]
pub type MultimapCodeEntryMapInfo =
    multimap<usize, CodeEntryMapInfo, less<usize>, allocator<pair<usize, CodeEntryMapInfo>>, TreeCodeEntryMapInfo>;

#[cfg(feature = "unittests")]
pub type MultimapString = multimap<
    CrashKeyId,
    string,
    less<CrashKeyId>,
    allocator<pair<CrashKeyId, string>>,
    TreeStringBasicStringCrashKeyId,
>;

impl<_Key: Copy, _Tp: Copy>
    multimap<
        _Key,
        _Tp,
        less<_Key>,
        allocator<pair<_Key, _Tp>>,
        __tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >,
    >
{
    #[inline]
    pub unsafe fn construct(&self) {
        self.__tree.construct(__map_value_compare::<_Key, pair<_Key, _Tp>, less<_Key>>::from_value(rt::zeroed::<
            less<_Key>,
        >()));
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        pair<_Key, _Tp>: memory::Destroy,
    {
        self.__tree.destroy_2::<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>();
    }

    #[inline]
    pub unsafe fn begin_mut(
        &self,
    ) -> __map_iterator<
        __tree_iterator<__value_type<_Key, _Tp>, Ptr<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
    > {
        __map_iterator::from___value_type(
            self.__tree.begin_mut::<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>(),
        )
    }

    #[inline]
    pub unsafe fn end_mut(
        &self,
    ) -> __map_iterator<
        __tree_iterator<__value_type<_Key, _Tp>, Ptr<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
    > {
        __map_iterator::from___value_type(
            self.__tree.end_mut::<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>(),
        )
    }

    #[inline]
    pub unsafe fn empty(&self) -> bool { self.__tree.size() == 0 }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace<_Args1: Copy, T: Copy, U: Copy>(
        &self,
        __args: T,
        __args_2: U,
    ) -> __map_iterator<
        __tree_iterator<__value_type<_Key, _Tp>, Ptr<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >: ConstructNodeU8<
                T,
                U,
                __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
                allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
                Ptr<_Key>,
                _Args1,
            > + FindLeafHigh<pair<_Key, _Tp>>,
    {
        __map_iterator::from___value_type(self.__tree.__emplace_multi_ref::<_Args1, T, U>(__args, __args_2))
    }
}

impl<_Tp: Copy>
    multimap<
        usize,
        _Tp,
        less<usize>,
        allocator<pair<usize, _Tp>>,
        __tree<
            __value_type<usize, _Tp>,
            __map_value_compare<usize, pair<usize, _Tp>, less<usize>>,
            allocator<pair<usize, _Tp>>,
        >,
    >
{
    #[inline]
    pub unsafe fn destroy_2(&self) {
        self.__tree.destroy_3::<pair<usize, _Tp>, allocator<__tree_node<__value_type<usize, _Tp>, pair<usize, _Tp>>>>();
    }

    #[inline]
    pub unsafe fn clear(&self) { self.__tree.clear_2(); }
}
