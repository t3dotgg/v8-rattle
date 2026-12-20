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
use crate::include::v8_maybe::{Dtor, NewWithZone};
use crate::include::v8_platform::Task;
use crate::lib::{memory, tree, utility};
use crate::lib::algorithm::{CmpWithValue, EqWithValue, UnwrapIterImplFalse, equal};
use crate::lib::compare::{Closure, weak_ordering};
use crate::lib::functional::{LessVoid, less};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{Arrow, Deref, Rbegin_3, reverse_iterator};
use crate::lib::memory::{
    AllocatorIsize, AllocatorStringPairUsize, AllocatorUsizePairBool, AllocatorUsizePairU32, ConstructAt,
    ConstructAtI32PiecewiseConstructT, ConstructWithNa, ConstructWithNaWrapperTypeInfo,
    UniquePtrI32VectorDefaultDelete, __static_fancy_pointer_cast, allocator, default_delete, pointer_traits,
    shared_ptr, unique_ptr, unique_ptr_2, weak_ptr,
};
use crate::lib::optional::optional_2;
use crate::lib::stdexcept::__throw_out_of_range_2;
use crate::lib::string::{CharTraitsI8, string};
use crate::lib::string_view::string_view;
use crate::lib::tree::{
    CallF64, CallTopLevelLiveRange, CallWithValue, ConstructFromTree, ConstructNode, ConstructNodePiecewiseConstructT,
    ConstructNodeStr, ConstructNodeU8, CopyConstructTree, FindEqual, FindEqualAstRawString, FindEqualWithHint, Get,
    GetValue, LowerUpperBoundUniqueImpl, MoveAssign, New, NewString, Release, TreeEmplaceUniqueClosureStringPair,
    TreeEmplaceUniqueClosureStringPair_2, TreeI32Usize, TreeNodeBoolU32, TreeNodeBoolUsizeValueType,
    TreeNodeI32I32ValueType, TreeNodeI32String, TreeNodeI32StringView, TreeNodeI32U32, TreeNodeI32UnorderedSet,
    TreeNodeI32Usize, TreeNodeI32Vector, TreeNodeI8UniqueArray, TreeNodeStringBasicStringU32, TreeNodeStringConst,
    TreeNodeStringMapUsize, TreeNodeTimeTicks, TreeNodeU32F64, TreeNodeU32I32, TreeNodeU32PairU8, TreeNodeU32U32,
    TreeNodeU32UsizeValueType, TreeNodeU8, TreeNodeU8Ptr, TreeNodeUsizeI32, TreeNodeUsizeString, TreeNodeUsizeUsize,
    TreeNodeWasmCodePointer, TreeStringBasicStringString, TreeTask, __tree, __tree_2, __tree_const_iterator,
    __tree_deleter, __tree_iterator, __tree_node, __tree_node_2, __tree_node_destructor,
};
use crate::lib::tuple::{
    forward_as_tuple, forward_as_tuple_2, forward_as_tuple_with_arg, tuple, tuple_0, tuple_1, tuple_1_2,
};
use crate::lib::unordered_set::UnorderedSetI32EqualTo;
use crate::lib::utility::{
    CallWithCounter, CallWithLhs, Cmp, Gt, LazySynthThreeWayComparatorUsize, Lt, PIECEWISE_CONSTRUCT,
    PIECEWISE_CONSTRUCT_STATIC, PairF64Const, PairStringBasicStringSyncPointState, PairUsizeConstUsize,
    TryKeyExtractionImpl, TryKeyExtractionImplEmplaceUniqueClosureWithArg1, TryKeyExtractionImplWithArg1,
    TryKeyExtractionImplWithPc, TryKeyExtractionImplWithWithoutKey, TryKeyExtractionImplWithWithoutKeyU32,
    __default_three_way_comparator, __default_three_way_comparator_2, __eager_compare_result, __lazy_compare_result,
    __lazy_synth_three_way_comparator, __lazy_synth_three_way_comparator_2, __priority_tag_0, __priority_tag_1, pair,
    piecewise_construct_t, swap_mut_5,
};
use crate::lib::vector::{VectorI8UniqueArray, VectorU32PairU8, vector};
use crate::opaque::{ValueTypeSyncPointState, ValueTypeTask, ValueTypeUsize, __value_type};
use crate::src::base::small_map;
use crate::src::base::growing_circular_queue::Deallocate;
use crate::src::base::iterator::Dec;
use crate::src::base::lazy_instance::Construct;
use crate::src::base::logging::{EqString, NeWithValue};
use crate::src::base::platform::time::TimeTicks;
use crate::src::base::small_map::{Call, Inc, Inc_2, SmallMapMap, select_equal_key_equal_key};
use crate::src::base::synchronization_point_support::SyncPointState;
use crate::src::common::globals::WasmCodePointer;
use crate::src::heap::memory_pool::Ctor;
use crate::src::maglev::maglev_known_node_aspects;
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
    TreeInstanceTypeTreeI32, TreeJsonValue, TreeNodeAggregateType, TreeNodeBitFieldStructDeclaration,
    TreeNodeClassType, TreeNodeJsonObject, TreeNodeJsonValue, TreeNodeLocalValue,
    TreeNodePublishDiagnosticsNotification, TreeNodeSourceIdString, TreeNodeSourcePosition, TreeNodeSourcePositionPair,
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
    ConstructNodeAstRawString, ConstructNodeI32Copy, ConstructNodePiecewiseConstructTF64, TreeAssessment,
    TreeCodeEntryMapInfo, TreeConstIteratorUsizeValueType, TreeNodeAllocatedOperand, TreeNodeAssessment,
    TreeNodeAstNodeSourceRanges, TreeNodeAstRawString, TreeNodeBasicBlock, TreeNodeBlockAssessments,
    TreeNodeBoundsCheckInfo, TreeNodeBranchCondition, TreeNodeBreakpointInfo, TreeNodeBytecodeGraphBuilderEnvironment,
    TreeNodeCaseClause, TreeNodeChooseOneOfTwoPredecessorStatesDummy, TreeNodeCodeEntryMapInfo,
    TreeNodeCompilationPriority, TreeNodeComputeStateFromManyPredecessorsVote, TreeNodeContextScopeInfo,
    TreeNodeDelayedAssessments, TreeNodeFieldInfo, TreeNodeFieldInfo_2, TreeNodeFieldOrElementValue,
    TreeNodeFloat64Constant, TreeNodeHeadAndTailIsolate, TreeNodeHeadAndTailVoid, TreeNodeHeapConstantHeapObjectRef,
    TreeNodeHeapConstantUsize, TreeNodeHoleyFloat64Constant, TreeNodeI32InstructionOperand,
    TreeNodeI32TopLevelLiveRange, TreeNodeI32ZoneList, TreeNodeI32ZoneMap, TreeNodeInductionVariable,
    TreeNodeInlinedAllocation, TreeNodeInliningTree, TreeNodeInstructionOperand, TreeNodeInt32Constant,
    TreeNodeIntPtrConstant, TreeNodeJitAllocation, TreeNodeJitPage, TreeNodeJumpInfo, TreeNodeMapRefZoneCompactSet,
    TreeNodeMapRefZoneVector, TreeNodeMeasureUnit, TreeNodeMigrateMovesDummy, TreeNodeMovableLabel, TreeNodeNameMap,
    TreeNodeNodeBasicBlock, TreeNodeNodeCodeAssemblerVariableImpl, TreeNodeNodeObservation,
    TreeNodeNodePersistentMapI32, TreeNodeNodePersistentMapNodeFieldInfo,
    TreeNodeNodePersistentMapNodeFieldOrElementValue, TreeNodeNodePersistentMapU32, TreeNodeNodeUse,
    TreeNodeNodeVariable, TreeNodeNodeVector, TreeNodeNodeWithType, TreeNodeOpIndex, TreeNodeOrderedStats,
    TreeNodeOsrScopeState, TreeNodePageMemoryRegion, TreeNodePerContextData, TreeNodePhaseStats, TreeNodePhiMapValue,
    TreeNodeRange, TreeNodeRangeStack, TreeNodeRootConstant, TreeNodeSmiConstant,
    TreeNodeSourceTextModuleDescriptorEntry, TreeNodeSourceTextModuleDescriptorEntry_2, TreeNodeStackSegment,
    TreeNodeTaggedIndexConstant, TreeNodeTree, TreeNodeTrustedConstant, TreeNodeU32PairCallTargetVector,
    TreeNodeU32Smi, TreeNodeUint32Constant, TreeNodeUsePosition, TreeNodeUsizeMoveKey, TreeNodeUsizeOpIndex,
    TreeNodeUsizePairUsize, TreeNodeUsizeZone, TreeNodeV8InspectorSessionImpl, TreeNodeWasmCode, TreeNodeWireBytesRef,
    TreeSourceTextModuleDescriptorEntryAstRawStringComparer_2,
};
#[cfg(feature = "v8")]
use crate::lib::utility::{
    LazySynthThreeWayComparatorI32, LazySynthThreeWayComparatorNode, LazySynthThreeWayComparatorSlotKind,
    PairCodeAssemblerVariableImplConst, PairInstructionOperandValueTypeAssessment, PairIsizeConst, PairLabelConst,
    PairNativeModuleCacheKeyConst, PairOpIndexConst, PairSlotKindConst, PairString16ConstDisassemblyCollectorImpl,
    PairString16ConstLocation, PairStringBasicStringCalendar, PairStringBasicStringDateTimePatternGenerator,
    PairStringBasicStringSimpleDateFormat, PairUsizeConstAllocationNode, PairUsizeConstWasmCode,
};
#[cfg(feature = "v8")]
use crate::lib::vector::VectorU32PairCallTargetVector;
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
use crate::src::base::vector::{ConstVector, Vector};
#[cfg(feature = "v8")]
use crate::src::codegen::assembler::JumpInfo;
#[cfg(feature = "v8")]
use crate::src::codegen::label::Label;
#[cfg(feature = "v8")]
use crate::src::common::code_memory_access::{JitAllocation, JitPage, StlAllocator, UpperBound};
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
use crate::src::handles::handles::Handle;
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
use crate::src::maglev::maglev_pre_regalloc_codegen_processors::LiveRangeAndNextUseProcessorNodeUse;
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
use crate::lib::array::array;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::compare::strong_ordering;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::iterator::Rend_3;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::list::list;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::ConstructWithNaFn;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::stdexcept::__throw_out_of_range;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tree::{ConstructNodeI32, Greater_2, Less_2};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::utility::TryKeyExtractionImplString;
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
use crate::src::maglev::maglev_kna_map::KnaMap_2;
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
    *mut WrapperTypeInfo,
    pair<*mut WrapperTypeInfo, Global<ObjectTemplate>>,
    less<*mut WrapperTypeInfo>,
>;

#[cfg(feature = "benchmarks")]
pub type MapValueCompareObjectTemplateVoid =
    __map_value_compare<*mut WrapperTypeInfo, pair<*mut WrapperTypeInfo, Global<ObjectTemplate>>, LessVoid>;

#[cfg(feature = "unittests")]
pub type MapValueCompareValue = __map_value_compare<CZString, pair<CZString, Value>, less<CZString>>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareSymbolFn = __map_value_compare<
    Option<unsafe fn(*mut *const i8) -> bool>,
    pair<Option<unsafe fn(*mut *const i8) -> bool>, Symbol>,
    less<Option<unsafe fn(*mut *const i8) -> bool>>,
>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareSymbolVoid = __map_value_compare<
    Option<unsafe fn(*mut *const i8) -> bool>,
    pair<Option<unsafe fn(*mut *const i8) -> bool>, Symbol>,
    LessVoid,
>;

pub type MapValueCompareI8CharTraitsStringConst = __map_value_compare<string, pair<string, string>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareI8CharTraitsMeasureUnit = __map_value_compare<string, pair<string, MeasureUnit>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueComparePageMemoryRegionStr =
    __map_value_compare<*const u8, pair<*const u8, *mut PageMemoryRegion>, less<*const u8>>;

#[cfg(feature = "v8")]
pub type MapValueComparePageMemoryRegionVoid =
    __map_value_compare<*const u8, pair<*const u8, *mut PageMemoryRegion>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareSourceTextModuleDescriptorEntryAstRawString = __map_value_compare<
    *const AstRawString,
    pair<*const AstRawString, *const SourceTextModuleDescriptorEntry>,
    less<*const AstRawString>,
>;

#[cfg(feature = "v8")]
pub type MapValueCompareSourceTextModuleDescriptorEntryVoid = __map_value_compare<
    *const AstRawString,
    pair<*const AstRawString, *const SourceTextModuleDescriptorEntry>,
    LessVoid,
>;

#[cfg(feature = "v8")]
pub type MapValueCompareSourceTextModuleDescriptorEntryAstRawStringComparer = __map_value_compare<
    *const AstRawString,
    pair<*const AstRawString, *const SourceTextModuleDescriptorEntry>,
    AstRawStringComparer,
>;

#[cfg(feature = "v8")]
pub type MapValueCompareAstRawString = __map_value_compare<
    *const AstRawString,
    pair<*const AstRawString, pair<*const AstRawString, ScannerLocation>>,
    ImportAttributesKeyComparer,
>;

#[cfg(feature = "v8")]
pub type MapValueCompareSourceTextModuleDescriptorEntryAstRawStringComparer_2 = __map_value_compare<
    *const AstRawString,
    pair<*const AstRawString, *mut SourceTextModuleDescriptorEntry>,
    AstRawStringComparer,
>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareStringExternMacro =
    __map_value_compare<*const ExternMacro, pair<*const ExternMacro, string>, less<*const ExternMacro>>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareStringVoidExternMacro =
    __map_value_compare<*const ExternMacro, pair<*const ExternMacro, string>, LessVoid>;

pub type MapValueCompareU8PtrPtr =
    __map_value_compare<*mut *const rt::c_void, pair<*mut *const rt::c_void, *mut u8>, less<*mut *const rt::c_void>>;

pub type MapValueCompareU8PtrLess =
    __map_value_compare<*mut *const rt::c_void, pair<*mut *const rt::c_void, *mut u8>, LessVoid>;

#[cfg(feature = "cctest")]
pub type MapValueCompareCodeEventEntryPtr =
    __map_value_compare<*const rt::c_void, pair<*const rt::c_void, CodeEventEntry>, less<*const rt::c_void>>;

#[cfg(feature = "cctest")]
pub type MapValueCompareCodeEventEntryLess =
    __map_value_compare<*const rt::c_void, pair<*const rt::c_void, CodeEventEntry>, LessVoid>;

#[cfg(feature = "testing")]
pub type MapValueCompareMockObjectStatePtr =
    __map_value_compare<*const rt::c_void, pair<*const rt::c_void, MockObjectState>, less<*const rt::c_void>>;

#[cfg(feature = "testing")]
pub type MapValueCompareMockObjectStateLess =
    __map_value_compare<*const rt::c_void, pair<*const rt::c_void, MockObjectState>, LessVoid>;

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
pub type MapValueCompareInstruction = __map_value_compare<i32, pair<i32, *const Instruction>, less<i32>>;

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
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        less::assign(this as *mut less<_Key>, less::<_Key> { _empty: 0, _of: PhantomData });
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        less::assign_move(this as *mut less<_Key>, less::<_Key> { _empty: 0, _of: PhantomData });
        this
    }

    #[inline]
    pub unsafe fn call(self, __x: pair<_Key, T>, __y: pair<_Key, T>) -> bool
    where
        less<_Key>: Call<_Key, _Key>,
    {
        <less<_Key> as Call<_Key, _Key>>::call(less::<_Key> { _empty: 0, _of: PhantomData }, __x.first, __y.first)
    }

    #[inline]
    pub unsafe fn call_pair(self, __x: *const pair<_Key, T>, __y: *const pair<_Key, T>) -> bool
    where
        less<_Key>: Call<_Key, _Key>,
    {
        <less<_Key> as Call<_Key, _Key>>::call(less::<_Key> { _empty: 0, _of: PhantomData }, (*__x).first, (*__y).first)
    }

    #[inline]
    pub unsafe fn call_value_pair(self, __x: pair<_Key, T>, __y: _Key) -> bool
    where
        less<_Key>: Call<_Key, _Key>,
    {
        <less<_Key> as Call<_Key, _Key>>::call(less::<_Key> { _empty: 0, _of: PhantomData }, __x.first, __y)
    }

    #[inline]
    pub unsafe fn call_value(self, __x: *const pair<_Key, T>, __y: _Key) -> bool
    where
        less<_Key>: Call<_Key, _Key>,
    {
        <less<_Key> as Call<_Key, _Key>>::call(less::<_Key> { _empty: 0, _of: PhantomData }, (*__x).first, __y)
    }

    #[inline]
    pub unsafe fn swap(this: *mut Self, __y: *mut Self) { swap_mut_5(this as *mut less<_Key>, __y as *mut less<_Key>); }
}

pub type MapValueCompareI32VoidI32 = __map_value_compare<i32, pair<i32, i32>, LessVoid>;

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
pub type MapValueCompareCaseClauseI32 = __map_value_compare<i32, pair<i32, *mut CaseClause>, less<i32>>;

#[cfg(feature = "v8")]
pub type MapValueCompareCaseClauseVoid = __map_value_compare<i32, pair<i32, *mut CaseClause>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareScriptI32 = __map_value_compare<i32, pair<i32, Handle<Script>>, less<i32>>;

#[cfg(feature = "v8")]
pub type MapValueCompareScriptVoid = __map_value_compare<i32, pair<i32, Handle<Script>>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareJumpInfoI32 = __map_value_compare<i32, pair<i32, JumpInfo>, less<i32>>;

#[cfg(feature = "v8")]
pub type MapValueCompareJumpInfoVoid = __map_value_compare<i32, pair<i32, JumpInfo>, LessVoid>;

#[cfg(feature = "unittests")]
pub type MapValueCompareMutablePageI32 = __map_value_compare<i32, pair<i32, *mut MutablePage>, less<i32>>;

#[cfg(feature = "unittests")]
pub type MapValueCompareMutablePageVoid = __map_value_compare<i32, pair<i32, *mut MutablePage>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareI32ZoneMapI32 =
    __map_value_compare<i32, pair<i32, *mut ZoneMap<i32, *mut BasicBlock>>, less<i32>>;

#[cfg(feature = "v8")]
pub type MapValueCompareI32ZoneMapVoid =
    __map_value_compare<i32, pair<i32, *mut ZoneMap<i32, *mut BasicBlock>>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareBasicBlockI32 = __map_value_compare<i32, pair<i32, *mut BasicBlock>, less<i32>>;

#[cfg(feature = "v8")]
pub type MapValueCompareBasicBlockVoid = __map_value_compare<i32, pair<i32, *mut BasicBlock>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareBytecodeGraphBuilderEnvironmentI32 =
    __map_value_compare<i32, pair<i32, *mut BytecodeGraphBuilderEnvironment>, less<i32>>;

#[cfg(feature = "v8")]
pub type MapValueCompareBytecodeGraphBuilderEnvironmentVoid =
    __map_value_compare<i32, pair<i32, *mut BytecodeGraphBuilderEnvironment>, LessVoid>;

#[cfg(feature = "unittests")]
pub type MapValueCompareConstantI32 = __map_value_compare<i32, pair<i32, Constant>, less<i32>>;

#[cfg(feature = "unittests")]
pub type MapValueCompareConstantVoid = __map_value_compare<i32, pair<i32, Constant>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareInductionVariableI32 = __map_value_compare<i32, pair<i32, *mut InductionVariable>, less<i32>>;

#[cfg(feature = "v8")]
pub type MapValueCompareInductionVariableVoid = __map_value_compare<i32, pair<i32, *mut InductionVariable>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareNodePersistentMapI32 =
    __map_value_compare<i32, pair<i32, PersistentMap<*mut Node, FieldOrElementValue>>, less<i32>>;

#[cfg(feature = "v8")]
pub type MapValueCompareNodePersistentMapVoidI32 =
    __map_value_compare<i32, pair<i32, PersistentMap<*mut Node, FieldOrElementValue>>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueComparePhiMapValueI32 = __map_value_compare<i32, pair<i32, *mut PhiMapValue>, less<i32>>;

#[cfg(feature = "v8")]
pub type MapValueComparePhiMapValueVoid = __map_value_compare<i32, pair<i32, *mut PhiMapValue>, LessVoid>;

#[cfg(feature = "unittests")]
pub type MapValueCompareBlockI32 = __map_value_compare<i32, pair<i32, *mut Block>, less<i32>>;

#[cfg(feature = "unittests")]
pub type MapValueCompareBlockVoid = __map_value_compare<i32, pair<i32, *mut Block>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareContextScopeInfoI32 = __map_value_compare<i32, pair<i32, ContextScopeInfo>, less<i32>>;

#[cfg(feature = "v8")]
pub type MapValueCompareContextScopeInfoVoid = __map_value_compare<i32, pair<i32, ContextScopeInfo>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareInt32ConstantI32 = __map_value_compare<i32, pair<i32, *mut Int32Constant>, less<i32>>;

#[cfg(feature = "v8")]
pub type MapValueCompareInt32ConstantVoid = __map_value_compare<i32, pair<i32, *mut Int32Constant>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareSmiConstantI32 = __map_value_compare<i32, pair<i32, *mut SmiConstant>, less<i32>>;

#[cfg(feature = "v8")]
pub type MapValueCompareSmiConstantVoid = __map_value_compare<i32, pair<i32, *mut SmiConstant>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareTaggedIndexConstantI32 =
    __map_value_compare<i32, pair<i32, *mut TaggedIndexConstant>, less<i32>>;

#[cfg(feature = "v8")]
pub type MapValueCompareTaggedIndexConstantVoid =
    __map_value_compare<i32, pair<i32, *mut TaggedIndexConstant>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueComparePerContextDataI32 =
    __map_value_compare<i32, pair<i32, V8ConsoleMessageStoragePerContextData>, less<i32>>;

#[cfg(feature = "v8")]
pub type MapValueComparePerContextDataVoid =
    __map_value_compare<i32, pair<i32, V8ConsoleMessageStoragePerContextData>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareV8InspectorSessionImplI32 =
    __map_value_compare<i32, pair<i32, *mut V8InspectorSessionImpl>, less<i32>>;

#[cfg(feature = "v8")]
pub type MapValueCompareV8InspectorSessionImplVoid =
    __map_value_compare<i32, pair<i32, *mut V8InspectorSessionImpl>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareIntPtrConstantIsize = __map_value_compare<isize, pair<isize, *mut IntPtrConstant>, less<isize>>;

#[cfg(feature = "v8")]
pub type MapValueCompareIntPtrConstantVoid = __map_value_compare<isize, pair<isize, *mut IntPtrConstant>, LessVoid>;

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
pub type MapValueCompareUsizeNodeBranchCondition = __map_value_compare<
    pair<*mut Node, usize>,
    pair<pair<*mut Node, usize>, BranchCondition>,
    less<pair<*mut Node, usize>>,
>;

#[cfg(feature = "v8")]
pub type MapValueCompareUsizeVoidNode =
    __map_value_compare<pair<*mut Node, usize>, pair<pair<*mut Node, usize>, BranchCondition>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareUsizeNodeNodeWithType = __map_value_compare<
    pair<*mut Node, usize>,
    pair<pair<*mut Node, usize>, NodeWithType>,
    less<pair<*mut Node, usize>>,
>;

#[cfg(feature = "v8")]
pub type MapValueCompareUsizeVoidNode_2 =
    __map_value_compare<pair<*mut Node, usize>, pair<pair<*mut Node, usize>, NodeWithType>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareInstructionOperand = __map_value_compare<
    pair<*mut ParallelMove, InstructionOperand>,
    pair<pair<*mut ParallelMove, InstructionOperand>, InstructionOperand>,
    DelayedInsertionMapCompare,
>;

#[cfg(feature = "shell")]
pub type MapValueCompareWorker = __map_value_compare<shared_ptr<Worker>, PairWorkerConst, less<shared_ptr<Worker>>>;

#[cfg(feature = "cctest")]
pub type MapValueCompareI8CharTraitsCcTestString = __map_value_compare<string, pair<string, *mut CcTest>, less<string>>;

#[cfg(feature = "cctest")]
pub type MapValueCompareI8CharTraitsCcTestVoid = __map_value_compare<string, pair<string, *mut CcTest>, LessVoid>;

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
    __map_value_compare<string, pair<string, *const JsonObject>, less<string>>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareI8CharTraitsJsonObjectVoid =
    __map_value_compare<string, pair<string, *const JsonObject>, LessVoid>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareI8CharTraitsAggregateTypeString =
    __map_value_compare<string, pair<string, *const AggregateType>, less<string>>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareI8CharTraitsAggregateTypeVoid =
    __map_value_compare<string, pair<string, *const AggregateType>, LessVoid>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareI8CharTraitsClassTypeString =
    __map_value_compare<string, pair<string, *const ClassType>, less<string>>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareI8CharTraitsClassTypeVoid =
    __map_value_compare<string, pair<string, *const ClassType>, LessVoid>;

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
    __map_value_compare<string, pair<string, *mut BitFieldStructDeclaration>, less<string>>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareI8CharTraitsBitFieldStructDeclarationVoid =
    __map_value_compare<string, pair<string, *mut BitFieldStructDeclaration>, LessVoid>;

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
    tuple<SlotKind, i32, *const rt::c_void>,
    PairSlotKindConst,
    less<tuple<SlotKind, i32, *const rt::c_void>>,
>;

#[cfg(feature = "v8")]
pub type MapValueCompareI32VoidSlotKind =
    __map_value_compare<tuple<SlotKind, i32, *const rt::c_void>, PairSlotKindConst, LessVoid>;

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

pub type MapValueCompareI8UniqueArrayU32 = __map_value_compare<u32, pair<u32, VectorI8UniqueArray>, less<u32>>;

pub type MapValueCompareI8UniqueArrayVoid = __map_value_compare<u32, pair<u32, VectorI8UniqueArray>, LessVoid>;

pub type MapValueCompareU32U32 = __map_value_compare<u32, pair<u32, u32>, less<u32>>;

pub type MapValueCompareU32VoidU32 = __map_value_compare<u32, pair<u32, u32>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareInliningTreeU32 = __map_value_compare<u32, pair<u32, Vector<*mut InliningTree>>, less<u32>>;

#[cfg(feature = "v8")]
pub type MapValueCompareInliningTreeVoid = __map_value_compare<u32, pair<u32, Vector<*mut InliningTree>>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareNodeObservationU32 = __map_value_compare<u32, pair<u32, *mut NodeObservation>, less<u32>>;

#[cfg(feature = "v8")]
pub type MapValueCompareNodeObservationVoid = __map_value_compare<u32, pair<u32, *mut NodeObservation>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareNodePersistentMapU32 =
    __map_value_compare<u32, pair<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>, less<u32>>;

#[cfg(feature = "v8")]
pub type MapValueCompareNodePersistentMapVoidU32 =
    __map_value_compare<u32, pair<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareUint32ConstantU32 = __map_value_compare<u32, pair<u32, *mut Uint32Constant>, less<u32>>;

#[cfg(feature = "v8")]
pub type MapValueCompareUint32ConstantVoid = __map_value_compare<u32, pair<u32, *mut Uint32Constant>, LessVoid>;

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
    __map_value_compare<usize, pair<usize, pair<usize, *mut NativeModule>>, less<usize>>;

#[cfg(feature = "v8")]
pub type MapValueCompareUsizePairVoid =
    __map_value_compare<usize, pair<usize, pair<usize, *mut NativeModule>>, LessVoid>;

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
pub type MapValueCompareJitPageUsize = __map_value_compare<usize, pair<usize, *mut JitPage>, less<usize>>;

#[cfg(feature = "v8")]
pub type MapValueCompareJitPageVoid = __map_value_compare<usize, pair<usize, *mut JitPage>, LessVoid>;

pub type MapValueCompareWasmCodePointerUsize = __map_value_compare<usize, pair<usize, WasmCodePointer>, less<usize>>;

pub type MapValueCompareWasmCodePointerVoid = __map_value_compare<usize, pair<usize, WasmCodePointer>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareFloat64ConstantUsize =
    __map_value_compare<usize, pair<usize, *mut Float64Constant>, less<usize>>;

#[cfg(feature = "v8")]
pub type MapValueCompareFloat64ConstantVoid = __map_value_compare<usize, pair<usize, *mut Float64Constant>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareHeapConstantUsize = __map_value_compare<usize, pair<usize, *mut HeapConstant>, less<usize>>;

#[cfg(feature = "v8")]
pub type MapValueCompareHeapConstantVoidUsize = __map_value_compare<usize, pair<usize, *mut HeapConstant>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareHoleyFloat64ConstantUsize =
    __map_value_compare<usize, pair<usize, *mut HoleyFloat64Constant>, less<usize>>;

#[cfg(feature = "v8")]
pub type MapValueCompareHoleyFloat64ConstantVoid =
    __map_value_compare<usize, pair<usize, *mut HoleyFloat64Constant>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareWasmCodeUsize = __map_value_compare<usize, pair<usize, *mut WasmCode>, less<usize>>;

#[cfg(feature = "v8")]
pub type MapValueCompareWasmCodeVoid = __map_value_compare<usize, pair<usize, *mut WasmCode>, LessVoid>;

#[cfg(feature = "unittests")]
pub type MapValueCompareStringCrashKeyId = __map_value_compare<CrashKeyId, pair<CrashKeyId, string>, less<CrashKeyId>>;

#[cfg(feature = "v8")]
pub type MapValueCompareDefaultForegroundTaskRunnerIsolate =
    __map_value_compare<*mut Isolate, pair<*mut Isolate, shared_ptr<DefaultForegroundTaskRunner>>, less<*mut Isolate>>;

#[cfg(feature = "v8")]
pub type MapValueCompareDefaultForegroundTaskRunnerVoid =
    __map_value_compare<*mut Isolate, pair<*mut Isolate, shared_ptr<DefaultForegroundTaskRunner>>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareWasmCompileControlsIsolate =
    __map_value_compare<*mut Isolate, pair<*mut Isolate, WasmCompileControls>, less<*mut Isolate>>;

#[cfg(feature = "v8")]
pub type MapValueCompareWasmCompileControlsVoid =
    __map_value_compare<*mut Isolate, pair<*mut Isolate, WasmCompileControls>, LessVoid>;

#[cfg(feature = "unittests")]
pub type MapValueCompareI32UseCounterFeature =
    __map_value_compare<UseCounterFeature, pair<UseCounterFeature, i32>, less<UseCounterFeature>>;

#[cfg(feature = "unittests")]
pub type MapValueCompareI32VoidUseCounterFeature =
    __map_value_compare<UseCounterFeature, pair<UseCounterFeature, i32>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareU32Vector =
    __map_value_compare<ConstVector<u32>, pair<ConstVector<u32>, *mut Tree>, CharacterClassStringLess>;

#[cfg(feature = "v8")]
pub type MapValueCompareHeadAndTailIsolate =
    __map_value_compare<*mut isolate::Isolate, pair<*mut isolate::Isolate, HeadAndTail>, less<*mut isolate::Isolate>>;

#[cfg(feature = "v8")]
pub type MapValueCompareHeadAndTailVoidLessIsolate =
    __map_value_compare<*mut isolate::Isolate, pair<*mut isolate::Isolate, HeadAndTail>, LessVoid>;

#[cfg(feature = "unittests")]
pub type MapValueCompareI32MachineRepresentation =
    __map_value_compare<MachineRepresentation, pair<MachineRepresentation, i32>, less<MachineRepresentation>>;

#[cfg(feature = "unittests")]
pub type MapValueCompareI32VoidMachineRepresentation =
    __map_value_compare<MachineRepresentation, pair<MachineRepresentation, i32>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareRootConstantRootIndex =
    __map_value_compare<RootIndex, pair<RootIndex, *mut RootConstant>, less<RootIndex>>;

#[cfg(feature = "v8")]
pub type MapValueCompareRootConstantVoid = __map_value_compare<RootIndex, pair<RootIndex, *mut RootConstant>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareSmiSmi = __map_value_compare<TaggedSmi, pair<TaggedSmi, u32>, less<TaggedSmi>>;

#[cfg(feature = "v8")]
pub type MapValueCompareSmiVoid = __map_value_compare<TaggedSmi, pair<TaggedSmi, u32>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareUsizeZone = __map_value_compare<*mut Zone, pair<*mut Zone, usize>, less<*mut Zone>>;

#[cfg(feature = "v8")]
pub type MapValueCompareUsizeVoidZone = __map_value_compare<*mut Zone, pair<*mut Zone, usize>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareAstNodeSourceRangesZoneObject =
    __map_value_compare<*mut ZoneObject, pair<*mut ZoneObject, *mut AstNodeSourceRanges>, less<*mut ZoneObject>>;

#[cfg(feature = "v8")]
pub type MapValueCompareAstNodeSourceRangesVoid =
    __map_value_compare<*mut ZoneObject, pair<*mut ZoneObject, *mut AstNodeSourceRanges>, LessVoid>;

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
    __map_value_compare<*mut BasicBlock, pair<*mut BasicBlock, *mut Node>, less<*mut BasicBlock>>;

#[cfg(feature = "v8")]
pub type MapValueCompareNodeVoidBasicBlock =
    __map_value_compare<*mut BasicBlock, pair<*mut BasicBlock, *mut Node>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareNodeImplComparator = __map_value_compare<
    *mut CodeAssemblerVariableImpl,
    pair<*mut CodeAssemblerVariableImpl, *mut Node>,
    ImplComparator,
>;

#[cfg(feature = "v8")]
pub type MapValueCompareHeapConstantHeapObjectRef =
    __map_value_compare<HeapObjectRef, pair<HeapObjectRef, *mut HeapConstant>, less<HeapObjectRef>>;

#[cfg(feature = "v8")]
pub type MapValueCompareHeapConstantVoidHeapObjectRef =
    __map_value_compare<HeapObjectRef, pair<HeapObjectRef, *mut HeapConstant>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareTrustedConstantHeapObjectRef =
    __map_value_compare<HeapObjectRef, pair<HeapObjectRef, *mut TrustedConstant>, less<HeapObjectRef>>;

#[cfg(feature = "v8")]
pub type MapValueCompareTrustedConstantVoid =
    __map_value_compare<HeapObjectRef, pair<HeapObjectRef, *mut TrustedConstant>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareUsePositionInstructionOperand = __map_value_compare<
    *mut InstructionOperand,
    pair<*mut InstructionOperand, *mut UsePosition>,
    less<*mut InstructionOperand>,
>;

#[cfg(feature = "v8")]
pub type MapValueCompareUsePositionVoid =
    __map_value_compare<*mut InstructionOperand, pair<*mut InstructionOperand, *mut UsePosition>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareI32OperandAsKeyLess =
    __map_value_compare<InstructionOperand, pair<InstructionOperand, i32>, OperandAsKeyLess>;

#[cfg(feature = "unittests")]
pub type MapValueCompareMachineRepresentation =
    __map_value_compare<InstructionOperand, pair<InstructionOperand, MachineRepresentation>, CompareOperandModuloType>;

#[cfg(feature = "v8")]
pub type MapValueCompareAssessment =
    __map_value_compare<InstructionOperand, pair<InstructionOperand, *mut Assessment>, OperandAsKeyLess>;

#[cfg(feature = "v8")]
pub type MapValueCompareMapRefZoneVectorMapRef =
    __map_value_compare<MapRef, pair<MapRef, ZoneVector<MapRef>>, less<MapRef>>;

#[cfg(feature = "v8")]
pub type MapValueCompareMapRefZoneVectorVoid = __map_value_compare<MapRef, pair<MapRef, ZoneVector<MapRef>>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareMapRefZoneCompactSetNode =
    __map_value_compare<*mut Node, pair<*mut Node, ZoneCompactSet<MapRef>>, less<*mut Node>>;

#[cfg(feature = "v8")]
pub type MapValueCompareMapRefZoneCompactSetVoid =
    __map_value_compare<*mut Node, pair<*mut Node, ZoneCompactSet<MapRef>>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareNodeVectorNode = __map_value_compare<*mut Node, pair<*mut Node, NodeVector>, less<*mut Node>>;

#[cfg(feature = "v8")]
pub type MapValueCompareNodeVectorVoid = __map_value_compare<*mut Node, pair<*mut Node, NodeVector>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareFieldInfoNode =
    __map_value_compare<*mut Node, pair<*mut Node, CsaLoadEliminationFieldInfo>, less<*mut Node>>;

#[cfg(feature = "v8")]
pub type MapValueCompareFieldInfoVoid =
    __map_value_compare<*mut Node, pair<*mut Node, CsaLoadEliminationFieldInfo>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareFieldInfoNode_2 =
    __map_value_compare<*mut Node, pair<*mut Node, LoadEliminationFieldInfo>, less<*mut Node>>;

#[cfg(feature = "v8")]
pub type MapValueCompareFieldInfoVoid_2 =
    __map_value_compare<*mut Node, pair<*mut Node, LoadEliminationFieldInfo>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareNodePersistentMapNodeFieldInfo = __map_value_compare<
    *mut Node,
    pair<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
    less<*mut Node>,
>;

#[cfg(feature = "v8")]
pub type MapValueCompareNodePersistentMapVoidNode =
    __map_value_compare<*mut Node, pair<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareNodePersistentMapNodeFieldOrElementValue =
    __map_value_compare<*mut Node, pair<*mut Node, PersistentMap<*mut Node, FieldOrElementValue>>, less<*mut Node>>;

#[cfg(feature = "v8")]
pub type MapValueCompareFieldOrElementValueNode =
    __map_value_compare<*mut Node, pair<*mut Node, FieldOrElementValue>, less<*mut Node>>;

#[cfg(feature = "v8")]
pub type MapValueCompareFieldOrElementValueVoid =
    __map_value_compare<*mut Node, pair<*mut Node, FieldOrElementValue>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareBlockAssessmentsRpoNumber =
    __map_value_compare<RpoNumber, pair<RpoNumber, *mut BlockAssessments>, less<RpoNumber>>;

#[cfg(feature = "v8")]
pub type MapValueCompareBlockAssessmentsVoid =
    __map_value_compare<RpoNumber, pair<RpoNumber, *mut BlockAssessments>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareDelayedAssessmentsRpoNumber =
    __map_value_compare<RpoNumber, pair<RpoNumber, *mut DelayedAssessments>, less<RpoNumber>>;

#[cfg(feature = "v8")]
pub type MapValueCompareDelayedAssessmentsVoid =
    __map_value_compare<RpoNumber, pair<RpoNumber, *mut DelayedAssessments>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareChooseOneOfTwoPredecessorStatesDummyTopLevelLiveRange = __map_value_compare<
    *mut TopLevelLiveRange,
    pair<*mut TopLevelLiveRange, ChooseOneOfTwoPredecessorStatesDummy>,
    less<*mut TopLevelLiveRange>,
>;

#[cfg(feature = "v8")]
pub type MapValueCompareChooseOneOfTwoPredecessorStatesDummyVoid = __map_value_compare<
    *mut TopLevelLiveRange,
    pair<*mut TopLevelLiveRange, ChooseOneOfTwoPredecessorStatesDummy>,
    LessVoid,
>;

#[cfg(feature = "v8")]
pub type MapValueCompareComputeStateFromManyPredecessorsVote = __map_value_compare<
    *mut TopLevelLiveRange,
    pair<*mut TopLevelLiveRange, ComputeStateFromManyPredecessorsVote>,
    TopLevelLiveRangeComparator,
>;

#[cfg(feature = "v8")]
pub type MapValueCompareI32TopLevelLiveRange =
    __map_value_compare<*mut TopLevelLiveRange, pair<*mut TopLevelLiveRange, i32>, less<*mut TopLevelLiveRange>>;

#[cfg(feature = "v8")]
pub type MapValueCompareI32VoidTopLevelLiveRange =
    __map_value_compare<*mut TopLevelLiveRange, pair<*mut TopLevelLiveRange, i32>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareAllocatedOperandTopLevelLiveRange = __map_value_compare<
    *mut TopLevelLiveRange,
    pair<*mut TopLevelLiveRange, *mut AllocatedOperand>,
    less<*mut TopLevelLiveRange>,
>;

#[cfg(feature = "v8")]
pub type MapValueCompareAllocatedOperandVoid =
    __map_value_compare<*mut TopLevelLiveRange, pair<*mut TopLevelLiveRange, *mut AllocatedOperand>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareNodeVariable = __map_value_compare<Variable, pair<Variable, *mut Node>, less<Variable>>;

#[cfg(feature = "v8")]
pub type MapValueCompareNodeVoidVariable = __map_value_compare<Variable, pair<Variable, *mut Node>, LessVoid>;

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
    *mut InlinedAllocation,
    pair<*mut InlinedAllocation, SmallZoneVector<*mut InlinedAllocation, 2>>,
    less<*mut InlinedAllocation>,
>;

#[cfg(feature = "v8")]
pub type MapValueCompareInlinedAllocationVoid = __map_value_compare<
    *mut InlinedAllocation,
    pair<*mut InlinedAllocation, SmallZoneVector<*mut InlinedAllocation, 2>>,
    LessVoid,
>;

#[cfg(feature = "v8")]
pub type MapValueCompareBoundsCheckInfoValueNode =
    __map_value_compare<*mut ValueNode, pair<*mut ValueNode, BoundsCheckInfo>, less<*mut ValueNode>>;

#[cfg(feature = "v8")]
pub type MapValueCompareBoundsCheckInfoVoid =
    __map_value_compare<*mut ValueNode, pair<*mut ValueNode, BoundsCheckInfo>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareNodeUseValueNode = __map_value_compare<
    *mut ValueNode,
    pair<*mut ValueNode, LiveRangeAndNextUseProcessorNodeUse>,
    less<*mut ValueNode>,
>;

#[cfg(feature = "v8")]
pub type MapValueCompareNodeUseVoid =
    __map_value_compare<*mut ValueNode, pair<*mut ValueNode, LiveRangeAndNextUseProcessorNodeUse>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareRangeValueNode =
    __map_value_compare<*mut ValueNode, pair<*mut ValueNode, Range>, less<*mut ValueNode>>;

#[cfg(feature = "v8")]
pub type MapValueCompareRangeVoid = __map_value_compare<*mut ValueNode, pair<*mut ValueNode, Range>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareI32ZoneList = __map_value_compare<
    *mut Capture,
    pair<*mut Capture, *mut ZoneList<i32>>,
    CaptureNameLess<u8, { ParseMode::BuildAST as i32 }>,
>;

#[cfg(feature = "v8")]
pub type MapValueCompareI32ZoneList_2 = __map_value_compare<
    *mut Capture,
    pair<*mut Capture, *mut ZoneList<i32>>,
    CaptureNameLess<u8, { ParseMode::VerifySyntax as i32 }>,
>;

#[cfg(feature = "v8")]
pub type MapValueCompareI32ZoneList_3 = __map_value_compare<
    *mut Capture,
    pair<*mut Capture, *mut ZoneList<i32>>,
    CaptureNameLess<u16, { ParseMode::BuildAST as i32 }>,
>;

#[cfg(feature = "v8")]
pub type MapValueCompareI32ZoneList_4 = __map_value_compare<
    *mut Capture,
    pair<*mut Capture, *mut ZoneList<i32>>,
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
    __map_value_compare<*mut rt::c_void, pair<*mut rt::c_void, HeadAndTail>, less<*mut rt::c_void>>;

#[cfg(feature = "v8")]
pub type MapValueCompareHeadAndTailVoidLessVoid =
    __map_value_compare<*mut rt::c_void, pair<*mut rt::c_void, HeadAndTail>, LessVoid>;

impl<_Key: Copy, T: Copy> __map_value_compare<_Key, pair<_Key, T>, LessVoid> {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0, _of: PhantomData } }
}

impl<_Key: Copy, T: Copy, _Compare: Copy> __map_value_compare<_Key, pair<_Key, T>, _Compare> {
    #[inline]
    pub unsafe fn from_value(__c: _Compare) -> Self { Self { _empty: 0, _of: PhantomData } }

    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const _Compare { this as *const _Compare }
}

impl<T: Copy> __map_value_compare<usize, pair<usize, T>, less<usize>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_value_value_2(self, __x: usize, __y: pair<usize, T>) -> bool {
        less::<usize> { _empty: 0, _of: PhantomData }.call_usize(__x, __y.first)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_value_value(self, __x: usize, __y: *const pair<usize, T>) -> bool {
        less::<usize> { _empty: 0, _of: PhantomData }.call_usize(__x, (*__y).first)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__map_value_compare<f64, PairF64Const, less<f64>> as Call<PairF64Const, PairF64Const>: call(this: Self, __x: PairF64Const, __y: PairF64Const) -> bool = Self::call);
rt::forward!(MapValueCompareI32I32 as Call<pair<i32, i32>, pair<i32, i32>>: call(this: Self, __x: pair<i32, i32>, __y: pair<i32, i32>) -> bool = Self::call);
#[cfg(feature = "torque_base")]
rt::forward!(__map_value_compare<i32, PairI32ConstInstanceTypeTree, less<i32>> as Call<PairI32ConstInstanceTypeTree, PairI32ConstInstanceTypeTree>: call(this: Self, __x: PairI32ConstInstanceTypeTree, __y: PairI32ConstInstanceTypeTree) -> bool = Self::call);

#[cfg(feature = "v8")]
impl<T: Copy> Call<pair<usize, T>, pair<usize, T>> for __map_value_compare<usize, pair<usize, T>, less<usize>> {
    #[inline(always)]
    unsafe fn call(this: Self, __x: pair<usize, T>, __y: pair<usize, T>) -> bool {
        __map_value_compare::<usize, pair<usize, T>, less<usize>>::call(this, __x, __y)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MapValueCompareI32MachineRepresentation as Call<pair<MachineRepresentation, i32>, pair<MachineRepresentation, i32>>: call(this: Self, __x: pair<MachineRepresentation, i32>, __y: pair<MachineRepresentation, i32>) -> bool = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(MapValueCompareI8CharTraitsValueString as CallWithValue<pair<string, Value>, pair<string, Value>>: call(this: Self, __x: *const pair<string, Value>, __y: *const pair<string, Value>) -> bool = Self::call_string);

#[cfg(feature = "v8")]
impl<T: Copy> CallWithValue<pair<usize, T>, pair<usize, T>>
    for __map_value_compare<usize, pair<usize, T>, less<usize>>
{
    #[inline(always)]
    unsafe fn call(this: Self, __x: *const pair<usize, T>, __y: *const pair<usize, T>) -> bool {
        __map_value_compare::<usize, pair<usize, T>, less<usize>>::call_pair(this, __x, __y)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MapValueCompareStringCrashKeyId as CallWithValue<pair<CrashKeyId, string>, pair<CrashKeyId, string>>: call(this: Self, __x: *const pair<CrashKeyId, string>, __y: *const pair<CrashKeyId, string>) -> bool = Self::call_pair);
#[cfg(feature = "unittests")]
rt::forward!(MapValueCompareI8ArrayShuffleKey as CallWithValue<pair<ShuffleKey, array<i8, 16>>, pair<ShuffleKey, array<i8, 16>>>: call(this: Self, __x: *const pair<ShuffleKey, array<i8, 16>>, __y: *const pair<ShuffleKey, array<i8, 16>>) -> bool = Self::call_pair);
rt::forward!(MapValueCompareI32I32 as Call<pair<i32, i32>, i32>: call(this: Self, __x: pair<i32, i32>, __y: i32) -> bool = Self::call_value_pair);

#[cfg(feature = "v8")]
impl<T: Copy> Call<pair<usize, T>, usize> for __map_value_compare<usize, pair<usize, T>, less<usize>> {
    #[inline(always)]
    unsafe fn call(this: Self, __x: pair<usize, T>, __y: usize) -> bool {
        __map_value_compare::<usize, pair<usize, T>, less<usize>>::call_value_pair(this, __x, __y)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MapValueCompareI32MachineRepresentation as Call<pair<MachineRepresentation, i32>, MachineRepresentation>: call(this: Self, __x: pair<MachineRepresentation, i32>, __y: MachineRepresentation) -> bool = Self::call_value_pair);
#[cfg(feature = "unittests")]
rt::forward!(MapValueCompareI8CharTraitsValueString as CallWithValue<pair<string, Value>, string>: call(this: Self, __x: *const pair<string, Value>, __y: *const string) -> bool = Self::call_value_string);
#[cfg(feature = "unittests")]
rt::forward!(MapValueCompareI8CharTraitsValueString as CallWithValue<string, pair<string, Value>>: call(this: Self, __x: *const string, __y: *const pair<string, Value>) -> bool = Self::call_value_value);

#[cfg(feature = "v8")]
impl<T: Copy> Call<usize, pair<usize, T>> for __map_value_compare<usize, pair<usize, T>, less<usize>> {
    #[inline(always)]
    unsafe fn call(this: Self, __x: usize, __y: pair<usize, T>) -> bool {
        __map_value_compare::<usize, pair<usize, T>, less<usize>>::call_value_value_2(this, __x, __y)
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
    pair<*mut WrapperTypeInfo, Global<ObjectTemplate>>,
    __lazy_synth_three_way_comparator_2<LessVoid, *mut WrapperTypeInfo>,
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
    pair<*const u8, *mut PageMemoryRegion>,
    __lazy_synth_three_way_comparator_2<LessVoid, *const u8>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorSourceTextModuleDescriptorEntryAstRawStringVoid =
    LazySynthThreeWayComparatorMapValueComparePair<
        MapValueCompareSourceTextModuleDescriptorEntryVoid,
        pair<*const AstRawString, *const SourceTextModuleDescriptorEntry>,
        __lazy_synth_three_way_comparator_2<LessVoid, *const AstRawString>,
    >;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorSourceTextModuleDescriptorEntryAstRawStringAstRawStringComparer =
    LazySynthThreeWayComparatorMapValueComparePair<
        MapValueCompareSourceTextModuleDescriptorEntryAstRawStringComparer,
        pair<*const AstRawString, *const SourceTextModuleDescriptorEntry>,
        __lazy_synth_three_way_comparator_2<AstRawStringComparer, *const AstRawString>,
    >;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorAstRawStringPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareAstRawString,
    pair<*const AstRawString, pair<*const AstRawString, ScannerLocation>>,
    __lazy_synth_three_way_comparator_2<ImportAttributesKeyComparer, *const AstRawString>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorSourceTextModuleDescriptorEntryAstRawStringAstRawStringComparer_2 =
    LazySynthThreeWayComparatorMapValueComparePair<
        MapValueCompareSourceTextModuleDescriptorEntryAstRawStringComparer_2,
        pair<*const AstRawString, *mut SourceTextModuleDescriptorEntry>,
        __lazy_synth_three_way_comparator_2<AstRawStringComparer, *const AstRawString>,
    >;

pub type ConstLazySynthThreeWayComparatorU8Ptr = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareU8PtrLess,
    pair<*mut *const rt::c_void, *mut u8>,
    __lazy_synth_three_way_comparator_2<LessVoid, *mut *const rt::c_void>,
>;

#[cfg(feature = "cctest")]
pub type ConstLazySynthThreeWayComparatorCodeEventEntry = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareCodeEventEntryLess,
    pair<*const rt::c_void, CodeEventEntry>,
    __lazy_synth_three_way_comparator_2<LessVoid, *const rt::c_void>,
>;

#[cfg(feature = "testing")]
pub type ConstLazySynthThreeWayComparatorMockObjectState = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareMockObjectStateLess,
    pair<*const rt::c_void, MockObjectState>,
    __lazy_synth_three_way_comparator_2<LessVoid, *const rt::c_void>,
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
    pair<i32, *mut CaseClause>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorScriptPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareScriptVoid,
    pair<i32, Handle<Script>>,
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
    pair<i32, *mut MutablePage>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI32ZoneMapPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareI32ZoneMapVoid,
    pair<i32, *mut ZoneMap<i32, *mut BasicBlock>>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorBasicBlockPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareBasicBlockVoid,
    pair<i32, *mut BasicBlock>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorBytecodeGraphBuilderEnvironmentPair =
    LazySynthThreeWayComparatorMapValueComparePair<
        MapValueCompareBytecodeGraphBuilderEnvironmentVoid,
        pair<i32, *mut BytecodeGraphBuilderEnvironment>,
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
    pair<i32, *mut InductionVariable>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNodePersistentMapI32Pair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareNodePersistentMapVoidI32,
    pair<i32, PersistentMap<*mut Node, FieldOrElementValue>>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorPhiMapValuePair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueComparePhiMapValueVoid,
    pair<i32, *mut PhiMapValue>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorBlockPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareBlockVoid,
    pair<i32, *mut Block>,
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
    pair<i32, *mut Int32Constant>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorSmiConstantPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareSmiConstantVoid,
    pair<i32, *mut SmiConstant>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorTaggedIndexConstantPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareTaggedIndexConstantVoid,
    pair<i32, *mut TaggedIndexConstant>,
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
    pair<i32, *mut V8InspectorSessionImpl>,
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
    pair<isize, *mut IntPtrConstant>,
    __lazy_synth_three_way_comparator<LessVoid, isize, isize>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorF64 = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareString16VoidF64,
    pair<pair<i32, String16>, f64>,
    LazySynthThreeWayComparatorI32,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI32I32PairPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareString16VoidI32,
    pair<pair<i32, String16>, i32>,
    LazySynthThreeWayComparatorI32,
>;

pub type LazySynthThreeWayComparatorI32Isize = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareIsizeVoid,
    pair<pair<isize, isize>, i32>,
    utility::LazySynthThreeWayComparatorIsize,
>;

pub type LazySynthThreeWayComparatorBoolUsizePairPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareUsizeVoidUsizePair,
    pair<pair<usize, usize>, bool>,
    LazySynthThreeWayComparatorUsize,
>;

pub type LazySynthThreeWayComparatorU32UsizePairPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareUsizeVoidUsizePair_2,
    pair<pair<usize, usize>, u32>,
    LazySynthThreeWayComparatorUsize,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorBranchCondition = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareUsizeVoidNode,
    pair<pair<*mut Node, usize>, BranchCondition>,
    LazySynthThreeWayComparatorNode,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNodeWithType = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareUsizeVoidNode_2,
    pair<pair<*mut Node, usize>, NodeWithType>,
    LazySynthThreeWayComparatorNode,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorInstructionOperandPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareInstructionOperand,
    pair<pair<*mut ParallelMove, InstructionOperand>, InstructionOperand>,
    __lazy_synth_three_way_comparator_2<DelayedInsertionMapCompare, pair<*mut ParallelMove, InstructionOperand>>,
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
    pair<string, *mut CcTest>,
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
    pair<u32, Vector<*mut InliningTree>>,
    __lazy_synth_three_way_comparator<LessVoid, u32, u32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNodeObservationPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareNodeObservationVoid,
    pair<u32, *mut NodeObservation>,
    __lazy_synth_three_way_comparator<LessVoid, u32, u32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNodePersistentMapU32Pair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareNodePersistentMapVoidU32,
    pair<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
    __lazy_synth_three_way_comparator<LessVoid, u32, u32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorUint32ConstantPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareUint32ConstantVoid,
    pair<u32, *mut Uint32Constant>,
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
    pair<usize, pair<usize, *mut NativeModule>>,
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
    pair<usize, *mut JitPage>,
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
    pair<usize, *mut Float64Constant>,
    __lazy_synth_three_way_comparator<LessVoid, usize, usize>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorHeapConstantUsizePair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareHeapConstantVoidUsize,
    pair<usize, *mut HeapConstant>,
    __lazy_synth_three_way_comparator<LessVoid, usize, usize>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorHoleyFloat64ConstantPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareHoleyFloat64ConstantVoid,
    pair<usize, *mut HoleyFloat64Constant>,
    __lazy_synth_three_way_comparator<LessVoid, usize, usize>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorWasmCodePtrUsizeConst = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareWasmCodeVoid,
    pair<usize, *mut WasmCode>,
    __lazy_synth_three_way_comparator<LessVoid, usize, usize>,
>;

#[cfg(feature = "shell")]
pub type LazySynthThreeWayComparatorFunctionPair = LazySynthThreeWayComparatorMapValueComparePair<
    __map_value_compare<*mut Isolate, PairIsolateConstFunction, LessVoid>,
    PairIsolateConstFunction,
    __lazy_synth_three_way_comparator_2<LessVoid, *mut Isolate>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorDefaultForegroundTaskRunnerPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareDefaultForegroundTaskRunnerVoid,
    pair<*mut Isolate, shared_ptr<DefaultForegroundTaskRunner>>,
    __lazy_synth_three_way_comparator_2<LessVoid, *mut Isolate>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorWasmCompileControlsPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareWasmCompileControlsVoid,
    pair<*mut Isolate, WasmCompileControls>,
    __lazy_synth_three_way_comparator_2<LessVoid, *mut Isolate>,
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
    pair<ConstVector<u32>, *mut Tree>,
    __lazy_synth_three_way_comparator_2<CharacterClassStringLess, ConstVector<u32>>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorHeadAndTailIsolatePair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareHeadAndTailVoidLessIsolate,
    pair<*mut isolate::Isolate, HeadAndTail>,
    __lazy_synth_three_way_comparator_2<LessVoid, *mut isolate::Isolate>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI32VectorPair = LazySynthThreeWayComparatorMapValueComparePair<
    __map_value_compare<*mut Label, PairLabelConst, LessVoid>,
    PairLabelConst,
    __lazy_synth_three_way_comparator_2<LessVoid, *mut Label>,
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
    pair<RootIndex, *mut RootConstant>,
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
    pair<*mut Zone, usize>,
    __lazy_synth_three_way_comparator_2<LessVoid, *mut Zone>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorAstNodeSourceRangesPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareAstNodeSourceRangesVoid,
    pair<*mut ZoneObject, *mut AstNodeSourceRanges>,
    __lazy_synth_three_way_comparator_2<LessVoid, *mut ZoneObject>,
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
    pair<*mut BasicBlock, *mut Node>,
    __lazy_synth_three_way_comparator_2<LessVoid, *mut BasicBlock>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNodeVectorPair = LazySynthThreeWayComparatorMapValueComparePair<
    __map_value_compare<*mut CodeAssemblerVariableImpl, PairCodeAssemblerVariableImplConst, ImplComparator>,
    PairCodeAssemblerVariableImplConst,
    __lazy_synth_three_way_comparator_2<ImplComparator, *mut CodeAssemblerVariableImpl>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNodeCodeAssemblerVariableImplPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareNodeImplComparator,
    pair<*mut CodeAssemblerVariableImpl, *mut Node>,
    __lazy_synth_three_way_comparator_2<ImplComparator, *mut CodeAssemblerVariableImpl>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorHeapConstantHeapObjectRefPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareHeapConstantVoidHeapObjectRef,
    pair<HeapObjectRef, *mut HeapConstant>,
    __lazy_synth_three_way_comparator_2<LessVoid, HeapObjectRef>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorTrustedConstantPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareTrustedConstantVoid,
    pair<HeapObjectRef, *mut TrustedConstant>,
    __lazy_synth_three_way_comparator_2<LessVoid, HeapObjectRef>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorUsePositionPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareUsePositionVoid,
    pair<*mut InstructionOperand, *mut UsePosition>,
    __lazy_synth_three_way_comparator_2<LessVoid, *mut InstructionOperand>,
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
    pair<InstructionOperand, *mut Assessment>,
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
    pair<*mut Node, ZoneCompactSet<MapRef>>,
    __lazy_synth_three_way_comparator_2<LessVoid, *mut Node>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNodeVectorPair_2 = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareNodeVectorVoid,
    pair<*mut Node, NodeVector>,
    __lazy_synth_three_way_comparator_2<LessVoid, *mut Node>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorFieldInfoPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareFieldInfoVoid,
    pair<*mut Node, CsaLoadEliminationFieldInfo>,
    __lazy_synth_three_way_comparator_2<LessVoid, *mut Node>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorFieldInfoPair_2 = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareFieldInfoVoid_2,
    pair<*mut Node, LoadEliminationFieldInfo>,
    __lazy_synth_three_way_comparator_2<LessVoid, *mut Node>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNodePersistentMapNodePair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareNodePersistentMapVoidNode,
    pair<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
    __lazy_synth_three_way_comparator_2<LessVoid, *mut Node>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorFieldOrElementValuePair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareFieldOrElementValueVoid,
    pair<*mut Node, FieldOrElementValue>,
    __lazy_synth_three_way_comparator_2<LessVoid, *mut Node>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorBlockAssessmentsPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareBlockAssessmentsVoid,
    pair<RpoNumber, *mut BlockAssessments>,
    __lazy_synth_three_way_comparator_2<LessVoid, RpoNumber>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorDelayedAssessmentsPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareDelayedAssessmentsVoid,
    pair<RpoNumber, *mut DelayedAssessments>,
    __lazy_synth_three_way_comparator_2<LessVoid, RpoNumber>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorChooseOneOfTwoPredecessorStatesDummyPair =
    LazySynthThreeWayComparatorMapValueComparePair<
        MapValueCompareChooseOneOfTwoPredecessorStatesDummyVoid,
        pair<*mut TopLevelLiveRange, ChooseOneOfTwoPredecessorStatesDummy>,
        __lazy_synth_three_way_comparator_2<LessVoid, *mut TopLevelLiveRange>,
    >;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorComputeStateFromManyPredecessorsVotePair =
    LazySynthThreeWayComparatorMapValueComparePair<
        MapValueCompareComputeStateFromManyPredecessorsVote,
        pair<*mut TopLevelLiveRange, ComputeStateFromManyPredecessorsVote>,
        __lazy_synth_three_way_comparator_2<TopLevelLiveRangeComparator, *mut TopLevelLiveRange>,
    >;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI32TopLevelLiveRangePair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareI32VoidTopLevelLiveRange,
    pair<*mut TopLevelLiveRange, i32>,
    __lazy_synth_three_way_comparator_2<LessVoid, *mut TopLevelLiveRange>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorAllocatedOperandPtrPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareAllocatedOperandVoid,
    pair<*mut TopLevelLiveRange, *mut AllocatedOperand>,
    __lazy_synth_three_way_comparator_2<LessVoid, *mut TopLevelLiveRange>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNodeVariablePair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareNodeVoidVariable,
    pair<Variable, *mut Node>,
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
    pair<*mut InlinedAllocation, SmallZoneVector<*mut InlinedAllocation, 2>>,
    __lazy_synth_three_way_comparator_2<LessVoid, *mut InlinedAllocation>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorBoundsCheckInfoPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareBoundsCheckInfoVoid,
    pair<*mut ValueNode, BoundsCheckInfo>,
    __lazy_synth_three_way_comparator_2<LessVoid, *mut ValueNode>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNodeUsePair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareNodeUseVoid,
    pair<*mut ValueNode, LiveRangeAndNextUseProcessorNodeUse>,
    __lazy_synth_three_way_comparator_2<LessVoid, *mut ValueNode>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorRangePair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareRangeVoid,
    pair<*mut ValueNode, Range>,
    __lazy_synth_three_way_comparator_2<LessVoid, *mut ValueNode>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI32ZoneListPair = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareI32ZoneList,
    pair<*mut Capture, *mut ZoneList<i32>>,
    __lazy_synth_three_way_comparator_2<CaptureNameLess<u8, { ParseMode::BuildAST as i32 }>, *mut Capture>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI32ZoneListPair_2 = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareI32ZoneList_2,
    pair<*mut Capture, *mut ZoneList<i32>>,
    __lazy_synth_three_way_comparator_2<CaptureNameLess<u8, { ParseMode::VerifySyntax as i32 }>, *mut Capture>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI32ZoneListPair_3 = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareI32ZoneList_3,
    pair<*mut Capture, *mut ZoneList<i32>>,
    __lazy_synth_three_way_comparator_2<CaptureNameLess<u16, { ParseMode::BuildAST as i32 }>, *mut Capture>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI32ZoneListPair_4 = LazySynthThreeWayComparatorMapValueComparePair<
    MapValueCompareI32ZoneList_4,
    pair<*mut Capture, *mut ZoneList<i32>>,
    __lazy_synth_three_way_comparator_2<CaptureNameLess<u16, { ParseMode::VerifySyntax as i32 }>, *mut Capture>,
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
    pair<*mut rt::c_void, HeadAndTail>,
    __lazy_synth_three_way_comparator_2<LessVoid, *mut rt::c_void>,
>;

impl<T: Copy, U: Copy, V: Copy>
    LazySynthThreeWayComparatorMapValueComparePair<
        __map_value_compare<T, pair<T, U>, V>,
        pair<T, U>,
        __lazy_synth_three_way_comparator_2<V, T>,
    >
{
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare<T, pair<T, U>, V>) -> Self {
        Self {
            __comp: __lazy_synth_three_way_comparator_2::new(__map_value_compare::key_comp(__comp)),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const pair<T, U>,
        __rhs: *const pair<T, U>,
    ) -> __lazy_compare_result<V, T> {
        __lazy_synth_three_way_comparator_2::call(
            &raw const (*this).__comp,
            &raw const (*__lhs).first,
            &raw const (*__rhs).first,
        )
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
    pub unsafe fn new(__comp: *const __map_value_compare<T, pair<T, U>, LessVoid>) -> Self {
        Self {
            __comp: __lazy_synth_three_way_comparator::new(*__map_value_compare::key_comp(__comp)),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn call_2(
        this: *const Self,
        __lhs: *const pair<T, U>,
        __rhs: *const pair<T, U>,
    ) -> __eager_compare_result
    where
        __default_three_way_comparator_2<T, T>: CallWithLhs<*const T, *const T>,
    {
        __lazy_synth_three_way_comparator::<LessVoid, T, T>::call::<_, _, __default_three_way_comparator_2<T, T>>(
            &raw const (*__lhs).first,
            &raw const (*__rhs).first,
        )
    }

    #[inline]
    pub unsafe fn call_4(this: *const Self, __lhs: pair<T, U>, __rhs: pair<T, U>) -> __eager_compare_result
    where
        __default_three_way_comparator<T>: CallWithLhs<T, T>,
    {
        __lazy_synth_three_way_comparator::<LessVoid, T, T>::call::<_, _, __default_three_way_comparator<T>>(
            __lhs.first,
            __rhs.first,
        )
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __lhs: *const pair<T, U>, __rhs: *const pair<T, U>) -> __eager_compare_result
    where
        __default_three_way_comparator<T>: CallWithLhs<T, T>,
    {
        __lazy_synth_three_way_comparator::<LessVoid, T, T>::call::<_, _, __default_three_way_comparator<T>>(
            (*__lhs).first,
            (*__rhs).first,
        )
    }

    #[inline]
    pub unsafe fn call_3<V: Copy, W: Copy>(
        this: *const Self,
        __lhs: *const pair<T, U>,
        __rhs: *const pair<T, U>,
    ) -> __eager_compare_result
    where
        T: Cmp<V, W>,
    {
        __lazy_synth_three_way_comparator::<LessVoid, T, T>::call_2::<_, V, W>((*__lhs).first, (*__rhs).first)
    }
}

impl<T: Copy, U: Copy, V: Copy>
    LazySynthThreeWayComparatorMapValueComparePair<
        __map_value_compare<pair<T, U>, pair<pair<T, U>, V>, LessVoid>,
        pair<pair<T, U>, V>,
        __lazy_synth_three_way_comparator<LessVoid, pair<T, U>, pair<T, U>>,
    >
{
    #[inline]
    pub unsafe fn call_pair_2<W: Copy>(
        this: *const Self,
        __lhs: *const pair<pair<T, U>, V>,
        __rhs: *const pair<pair<T, U>, V>,
    ) -> __eager_compare_result
    where
        *const pair<T, U>: CmpWithValue<W, T, U>,
        W: Lt + Gt,
    {
        __lazy_synth_three_way_comparator::<LessVoid, pair<T, U>, pair<T, U>>::call_3::<_, W, T, U>(
            &raw const (*__lhs).first,
            &raw const (*__rhs).first,
        )
    }

    #[inline]
    pub unsafe fn call_pair(
        this: *const Self,
        __lhs: *const pair<pair<T, U>, V>,
        __rhs: *const pair<pair<T, U>, V>,
    ) -> __eager_compare_result
    where
        Closure: CallWithCounter<T> + CallWithCounter<U>,
    {
        __lazy_synth_three_way_comparator::<LessVoid, pair<T, U>, pair<T, U>>::call_3((*__lhs).first, (*__rhs).first)
    }
}

impl<T: Copy, U: Copy, V: Copy> New<__map_value_compare<T, pair<T, U>, V>>
    for LazySynthThreeWayComparatorMapValueComparePair<
        __map_value_compare<T, pair<T, U>, V>,
        pair<T, U>,
        __lazy_synth_three_way_comparator_2<V, T>,
    >
{
    #[inline(always)]
    unsafe fn new(__comp: *const __map_value_compare<T, pair<T, U>, V>) -> Self {
        LazySynthThreeWayComparatorMapValueComparePair::<
            __map_value_compare<T, pair<T, U>, V>,
            pair<T, U>,
            __lazy_synth_three_way_comparator_2<V, T>,
        >::new(__comp)
    }
}

impl<T: Copy, U: Copy> NewString<T, U, LessVoid>
    for LazySynthThreeWayComparatorMapValueComparePair<
        __map_value_compare<T, pair<T, U>, LessVoid>,
        pair<T, U>,
        __lazy_synth_three_way_comparator<LessVoid, T, T>,
    >
{
    #[inline(always)]
    unsafe fn new(__comp: *const __map_value_compare<T, pair<T, U>, LessVoid>) -> Self {
        LazySynthThreeWayComparatorMapValueComparePair::<
            __map_value_compare<T, pair<T, U>, LessVoid>,
            pair<T, U>,
            __lazy_synth_three_way_comparator<LessVoid, T, T>,
        >::new(__comp)
    }
}

impl<T: Copy, U: Copy, V: Copy> CallTopLevelLiveRange<pair<T, U>, pair<T, U>, V, T>
    for LazySynthThreeWayComparatorMapValueComparePair<
        __map_value_compare<T, pair<T, U>, V>,
        pair<T, U>,
        __lazy_synth_three_way_comparator_2<V, T>,
    >
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        __lhs: *const pair<T, U>,
        __rhs: *const pair<T, U>,
    ) -> __lazy_compare_result<V, T> {
        LazySynthThreeWayComparatorMapValueComparePair::<
            __map_value_compare<T, pair<T, U>, V>,
            pair<T, U>,
            __lazy_synth_three_way_comparator_2<V, T>,
        >::call(this, __lhs, __rhs)
    }
}

impl<T: Copy> tree::Call<*const pair<string, T>, string, T, ()>
    for LazySynthThreeWayComparatorMapValueComparePair<
        __map_value_compare<string, pair<string, T>, LessVoid>,
        pair<string, T>,
        __lazy_synth_three_way_comparator<LessVoid, string, string>,
    >
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        __lhs: *const pair<string, T>,
        __rhs: *const pair<string, T>,
    ) -> __eager_compare_result {
        LazySynthThreeWayComparatorMapValueComparePair::<
            __map_value_compare<string, pair<string, T>, LessVoid>,
            pair<string, T>,
            __lazy_synth_three_way_comparator<LessVoid, string, string>,
        >::call_2(this, __lhs, __rhs)
    }
}

#[cfg(feature = "v8")]
rt::forward!(LazySynthThreeWayComparatorMapValueComparePair<MapValueCompareI32VoidSlotKind, PairSlotKindConst, LazySynthThreeWayComparatorSlotKind> as tree::Call<*const PairSlotKindConst, tuple<SlotKind, i32, *const rt::c_void>, i32, ()>: call(this: *const Self, __lhs: *const PairSlotKindConst, __rhs: *const PairSlotKindConst) -> __eager_compare_result = Self::call_2);

impl<T: Copy, U: Copy> CallF64<pair<T, U>, T, U>
    for LazySynthThreeWayComparatorMapValueComparePair<
        __map_value_compare<T, pair<T, U>, LessVoid>,
        pair<T, U>,
        __lazy_synth_three_way_comparator<LessVoid, T, T>,
    >
where
    __default_three_way_comparator<T>: CallWithLhs<T, T>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __lhs: pair<T, U>, __rhs: pair<T, U>) -> __eager_compare_result {
        LazySynthThreeWayComparatorMapValueComparePair::<
            __map_value_compare<T, pair<T, U>, LessVoid>,
            pair<T, U>,
            __lazy_synth_three_way_comparator<LessVoid, T, T>,
        >::call_4(this, __lhs, __rhs)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> tree::Call<*const pair<i32, T>, i32, T, ()>
    for LazySynthThreeWayComparatorMapValueComparePair<
        __map_value_compare<i32, pair<i32, T>, LessVoid>,
        pair<i32, T>,
        __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
    >
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        __lhs: *const pair<i32, T>,
        __rhs: *const pair<i32, T>,
    ) -> __eager_compare_result {
        LazySynthThreeWayComparatorMapValueComparePair::<
            __map_value_compare<i32, pair<i32, T>, LessVoid>,
            pair<i32, T>,
            __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
        >::call(this, __lhs, __rhs)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> tree::Call<*const pair<u32, T>, u32, T, ()>
    for LazySynthThreeWayComparatorMapValueComparePair<
        __map_value_compare<u32, pair<u32, T>, LessVoid>,
        pair<u32, T>,
        __lazy_synth_three_way_comparator<LessVoid, u32, u32>,
    >
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        __lhs: *const pair<u32, T>,
        __rhs: *const pair<u32, T>,
    ) -> __eager_compare_result {
        LazySynthThreeWayComparatorMapValueComparePair::<
            __map_value_compare<u32, pair<u32, T>, LessVoid>,
            pair<u32, T>,
            __lazy_synth_three_way_comparator<LessVoid, u32, u32>,
        >::call(this, __lhs, __rhs)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> tree::Call<*const pair<usize, T>, usize, T, ()>
    for LazySynthThreeWayComparatorMapValueComparePair<
        __map_value_compare<usize, pair<usize, T>, LessVoid>,
        pair<usize, T>,
        __lazy_synth_three_way_comparator<LessVoid, usize, usize>,
    >
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        __lhs: *const pair<usize, T>,
        __rhs: *const pair<usize, T>,
    ) -> __eager_compare_result {
        LazySynthThreeWayComparatorMapValueComparePair::<
            __map_value_compare<usize, pair<usize, T>, LessVoid>,
            pair<usize, T>,
            __lazy_synth_three_way_comparator<LessVoid, usize, usize>,
        >::call(this, __lhs, __rhs)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> tree::Call<*const pair<pair<i32, String16>, T>, pair<i32, String16>, T, ()>
    for LazySynthThreeWayComparatorMapValueComparePair<
        __map_value_compare<pair<i32, String16>, pair<pair<i32, String16>, T>, LessVoid>,
        pair<pair<i32, String16>, T>,
        LazySynthThreeWayComparatorI32,
    >
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        __lhs: *const pair<pair<i32, String16>, T>,
        __rhs: *const pair<pair<i32, String16>, T>,
    ) -> __eager_compare_result {
        LazySynthThreeWayComparatorMapValueComparePair::<
            __map_value_compare<pair<i32, String16>, pair<pair<i32, String16>, T>, LessVoid>,
            pair<pair<i32, String16>, T>,
            LazySynthThreeWayComparatorI32,
        >::call_pair_2::<weak_ordering>(this, __lhs, __rhs)
    }
}

#[cfg(feature = "shell")]
impl<T: Copy, U: Copy> tree::Call<*const pair<pair<string, T>, U>, pair<string, T>, U, ()>
    for LazySynthThreeWayComparatorMapValueComparePair<
        __map_value_compare<pair<string, T>, pair<pair<string, T>, U>, LessVoid>,
        pair<pair<string, T>, U>,
        __lazy_synth_three_way_comparator<LessVoid, pair<string, T>, pair<string, T>>,
    >
where
    Closure: CallWithCounter<T>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        __lhs: *const pair<pair<string, T>, U>,
        __rhs: *const pair<pair<string, T>, U>,
    ) -> __eager_compare_result {
        LazySynthThreeWayComparatorMapValueComparePair::<
            __map_value_compare<pair<string, T>, pair<pair<string, T>, U>, LessVoid>,
            pair<pair<string, T>, U>,
            __lazy_synth_three_way_comparator<LessVoid, pair<string, T>, pair<string, T>>,
        >::call_pair_2::<strong_ordering>(this, __lhs, __rhs)
    }
}

#[cfg(feature = "v8")]
rt::forward!(LazySynthThreeWayComparatorI32Isize as tree::Call<*const pair<pair<isize, isize>, i32>, pair<isize, isize>, i32, ()>: call(this: *const Self, __lhs: *const pair<pair<isize, isize>, i32>, __rhs: *const pair<pair<isize, isize>, i32>) -> __eager_compare_result = Self::call_pair);

#[cfg(feature = "v8")]
impl<T: Copy> tree::Call<*const pair<pair<usize, usize>, T>, pair<usize, usize>, T, ()>
    for LazySynthThreeWayComparatorMapValueComparePair<
        __map_value_compare<pair<usize, usize>, pair<pair<usize, usize>, T>, LessVoid>,
        pair<pair<usize, usize>, T>,
        LazySynthThreeWayComparatorUsize,
    >
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        __lhs: *const pair<pair<usize, usize>, T>,
        __rhs: *const pair<pair<usize, usize>, T>,
    ) -> __eager_compare_result {
        LazySynthThreeWayComparatorMapValueComparePair::<
            __map_value_compare<pair<usize, usize>, pair<pair<usize, usize>, T>, LessVoid>,
            pair<pair<usize, usize>, T>,
            LazySynthThreeWayComparatorUsize,
        >::call_pair(this, __lhs, __rhs)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> tree::Call<*const pair<pair<*mut Node, usize>, T>, pair<*mut Node, usize>, T, ()>
    for LazySynthThreeWayComparatorMapValueComparePair<
        __map_value_compare<pair<*mut Node, usize>, pair<pair<*mut Node, usize>, T>, LessVoid>,
        pair<pair<*mut Node, usize>, T>,
        LazySynthThreeWayComparatorNode,
    >
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        __lhs: *const pair<pair<*mut Node, usize>, T>,
        __rhs: *const pair<pair<*mut Node, usize>, T>,
    ) -> __eager_compare_result {
        LazySynthThreeWayComparatorMapValueComparePair::<
            __map_value_compare<pair<*mut Node, usize>, pair<pair<*mut Node, usize>, T>, LessVoid>,
            pair<pair<*mut Node, usize>, T>,
            LazySynthThreeWayComparatorNode,
        >::call_pair(this, __lhs, __rhs)
    }
}

#[cfg(feature = "shell")]
rt::forward!(LazySynthThreeWayComparatorContextPair as tree::Call<*const PairWorkerConst, shared_ptr<Worker>, pair<Global<Context>, Global<Function>>, ()>: call(this: *const Self, __lhs: *const PairWorkerConst, __rhs: *const PairWorkerConst) -> __eager_compare_result = Self::call_3::<Worker, Worker>);
rt::forward!(LazySynthThreeWayComparatorI32StringView as tree::Call<*const pair<string_view, i32>, string_view, i32, ()>: call(this: *const Self, __lhs: *const pair<string_view, i32>, __rhs: *const pair<string_view, i32>) -> __eager_compare_result = Self::call_3::<i8, CharTraitsI8>);
#[cfg(feature = "testing")]
rt::forward!(LazySynthThreeWayComparatorMapValueComparePair<MapValueCompareU16Void, PairU16Const, utility::LazySynthThreeWayComparatorU16> as tree::Call<*const PairU16Const, vector<u16, allocator<u16>>, Global<Module>, ()>: call(this: *const Self, __lhs: *const PairU16Const, __rhs: *const PairU16Const) -> __eager_compare_result = Self::call_u16);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazySynthThreeWayComparatorMapValueCompare<_Comparator, _LHS, _RHS, T> {
    pub __comp: T,
    pub _of: PhantomData<(_Comparator, _LHS, _RHS)>,
}

#[cfg(feature = "benchmarks")]
pub type LazySynthThreeWayComparatorObjectTemplate = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareObjectTemplateVoid,
    *mut WrapperTypeInfo,
    pair<*mut WrapperTypeInfo, Global<ObjectTemplate>>,
    __lazy_synth_three_way_comparator_2<LessVoid, *mut WrapperTypeInfo>,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorSymbol = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareSymbolVoid,
    Option<unsafe fn(*mut *const i8) -> bool>,
    pair<Option<unsafe fn(*mut *const i8) -> bool>, Symbol>,
    __lazy_synth_three_way_comparator_2<LessVoid, Option<unsafe fn(*mut *const i8) -> bool>>,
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
    *const u8,
    pair<*const u8, *mut PageMemoryRegion>,
    __lazy_synth_three_way_comparator_2<less<*const u8>, *const u8>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorPageMemoryRegionVoid = LazySynthThreeWayComparatorMapValueCompare<
    MapValueComparePageMemoryRegionVoid,
    *const u8,
    pair<*const u8, *mut PageMemoryRegion>,
    __lazy_synth_three_way_comparator_2<LessVoid, *const u8>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorSourceTextModuleDescriptorEntryVoid = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareSourceTextModuleDescriptorEntryVoid,
    *const AstRawString,
    pair<*const AstRawString, *const SourceTextModuleDescriptorEntry>,
    __lazy_synth_three_way_comparator_2<LessVoid, *const AstRawString>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorSourceTextModuleDescriptorEntry = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareSourceTextModuleDescriptorEntryAstRawStringComparer,
    *const AstRawString,
    pair<*const AstRawString, *const SourceTextModuleDescriptorEntry>,
    __lazy_synth_three_way_comparator_2<AstRawStringComparer, *const AstRawString>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorAstRawString = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareAstRawString,
    *const AstRawString,
    pair<*const AstRawString, pair<*const AstRawString, ScannerLocation>>,
    __lazy_synth_three_way_comparator_2<ImportAttributesKeyComparer, *const AstRawString>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorSourceTextModuleDescriptorEntry_2 = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareSourceTextModuleDescriptorEntryAstRawStringComparer_2,
    *const AstRawString,
    pair<*const AstRawString, *mut SourceTextModuleDescriptorEntry>,
    __lazy_synth_three_way_comparator_2<AstRawStringComparer, *const AstRawString>,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorStringBasicStringExternMacro = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareStringVoidExternMacro,
    *const ExternMacro,
    pair<*const ExternMacro, string>,
    __lazy_synth_three_way_comparator_2<LessVoid, *const ExternMacro>,
>;

pub type LazySynthThreeWayComparatorU8PtrPtr = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareU8PtrPtr,
    *mut *const rt::c_void,
    pair<*mut *const rt::c_void, *mut u8>,
    __lazy_synth_three_way_comparator_2<less<*mut *const rt::c_void>, *mut *const rt::c_void>,
>;

pub type LazySynthThreeWayComparatorU8Ptr = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareU8PtrLess,
    *mut *const rt::c_void,
    pair<*mut *const rt::c_void, *mut u8>,
    __lazy_synth_three_way_comparator_2<LessVoid, *mut *const rt::c_void>,
>;

#[cfg(feature = "cctest")]
pub type LazySynthThreeWayComparatorCodeEventEntryPtr = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareCodeEventEntryPtr,
    *const rt::c_void,
    pair<*const rt::c_void, CodeEventEntry>,
    __lazy_synth_three_way_comparator_2<less<*const rt::c_void>, *const rt::c_void>,
>;

#[cfg(feature = "cctest")]
pub type LazySynthThreeWayComparatorCodeEventEntry = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareCodeEventEntryLess,
    *const rt::c_void,
    pair<*const rt::c_void, CodeEventEntry>,
    __lazy_synth_three_way_comparator_2<LessVoid, *const rt::c_void>,
>;

#[cfg(feature = "testing")]
pub type LazySynthThreeWayComparatorMockObjectStatePtr = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareMockObjectStatePtr,
    *const rt::c_void,
    pair<*const rt::c_void, MockObjectState>,
    __lazy_synth_three_way_comparator_2<less<*const rt::c_void>, *const rt::c_void>,
>;

#[cfg(feature = "testing")]
pub type LazySynthThreeWayComparatorMockObjectState = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareMockObjectStateLess,
    *const rt::c_void,
    pair<*const rt::c_void, MockObjectState>,
    __lazy_synth_three_way_comparator_2<LessVoid, *const rt::c_void>,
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
    pair<i32, *mut CaseClause>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorScript = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareScriptVoid,
    i32,
    pair<i32, Handle<Script>>,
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
    pair<i32, *mut MutablePage>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI32ZoneMap = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI32ZoneMapVoid,
    i32,
    pair<i32, *mut ZoneMap<i32, *mut BasicBlock>>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorBasicBlock = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareBasicBlockVoid,
    i32,
    pair<i32, *mut BasicBlock>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorBytecodeGraphBuilderEnvironment = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareBytecodeGraphBuilderEnvironmentVoid,
    i32,
    pair<i32, *mut BytecodeGraphBuilderEnvironment>,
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
    pair<i32, *mut InductionVariable>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNodePersistentMapI32 = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareNodePersistentMapVoidI32,
    i32,
    pair<i32, PersistentMap<*mut Node, FieldOrElementValue>>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorPhiMapValue = LazySynthThreeWayComparatorMapValueCompare<
    MapValueComparePhiMapValueVoid,
    i32,
    pair<i32, *mut PhiMapValue>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorBlock = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareBlockVoid,
    i32,
    pair<i32, *mut Block>,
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
    pair<i32, *mut Int32Constant>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorSmiConstant = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareSmiConstantVoid,
    i32,
    pair<i32, *mut SmiConstant>,
    __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorTaggedIndexConstant = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareTaggedIndexConstantVoid,
    i32,
    pair<i32, *mut TaggedIndexConstant>,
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
    pair<i32, *mut V8InspectorSessionImpl>,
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
    pair<isize, *mut IntPtrConstant>,
    __lazy_synth_three_way_comparator<LessVoid, isize, isize>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorString16F64 = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareString16VoidF64,
    pair<i32, String16>,
    pair<pair<i32, String16>, f64>,
    LazySynthThreeWayComparatorI32,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorString16I32 = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareString16VoidI32,
    pair<i32, String16>,
    pair<pair<i32, String16>, i32>,
    LazySynthThreeWayComparatorI32,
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
    LazySynthThreeWayComparatorUsize,
>;

pub type LazySynthThreeWayComparatorUsizeUsizePairU32 = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareUsizeVoidUsizePair_2,
    pair<usize, usize>,
    pair<pair<usize, usize>, u32>,
    LazySynthThreeWayComparatorUsize,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorUsizeNodeBranchCondition = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareUsizeVoidNode,
    pair<*mut Node, usize>,
    pair<pair<*mut Node, usize>, BranchCondition>,
    LazySynthThreeWayComparatorNode,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorUsizeNodeNodeWithType = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareUsizeVoidNode_2,
    pair<*mut Node, usize>,
    pair<pair<*mut Node, usize>, NodeWithType>,
    LazySynthThreeWayComparatorNode,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorInstructionOperand = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareInstructionOperand,
    pair<*mut ParallelMove, InstructionOperand>,
    pair<pair<*mut ParallelMove, InstructionOperand>, InstructionOperand>,
    __lazy_synth_three_way_comparator_2<DelayedInsertionMapCompare, pair<*mut ParallelMove, InstructionOperand>>,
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
    *const i8,
    pair<string, *mut CcTest>,
    __lazy_synth_three_way_comparator<LessVoid, *const i8, string>,
>;

#[cfg(feature = "cctest")]
pub type LazySynthThreeWayComparatorI8CharTraitsCcTest = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsCcTestVoid,
    string,
    pair<string, *mut CcTest>,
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
    pair<string, *const JsonObject>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorI8CharTraitsAggregateType = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsAggregateTypeVoid,
    string,
    pair<string, *const AggregateType>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorI8CharTraitsClassTypeString = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsClassTypeString,
    string,
    pair<string, *const ClassType>,
    __lazy_synth_three_way_comparator<less<string>, string, string>,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorI8CharTraitsClassTypeVoid = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsClassTypeVoid,
    string,
    pair<string, *const ClassType>,
    __lazy_synth_three_way_comparator<LessVoid, string, string>,
>;

pub type LazySynthThreeWayComparatorI32Str = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI8CharTraitsI32Void,
    *const i8,
    pair<string, i32>,
    __lazy_synth_three_way_comparator<LessVoid, *const i8, string>,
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
    *const i8,
    pair<string, UniquePtrI32VectorDefaultDelete>,
    __lazy_synth_three_way_comparator<LessVoid, *const i8, string>,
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
    pair<string, *mut BitFieldStructDeclaration>,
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
    tuple<SlotKind, i32, *const rt::c_void>,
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
    pair<u32, Vector<*mut InliningTree>>,
    __lazy_synth_three_way_comparator<LessVoid, u32, u32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNodeObservation = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareNodeObservationVoid,
    u32,
    pair<u32, *mut NodeObservation>,
    __lazy_synth_three_way_comparator<LessVoid, u32, u32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNodePersistentMapU32 = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareNodePersistentMapVoidU32,
    u32,
    pair<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
    __lazy_synth_three_way_comparator<LessVoid, u32, u32>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorUint32Constant = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareUint32ConstantVoid,
    u32,
    pair<u32, *mut Uint32Constant>,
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
    pair<usize, pair<usize, *mut NativeModule>>,
    __lazy_synth_three_way_comparator<less<usize>, usize, usize>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorUsizePairVoid = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareUsizePairVoid,
    usize,
    pair<usize, pair<usize, *mut NativeModule>>,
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
    pair<usize, *mut JitPage>,
    __lazy_synth_three_way_comparator<less<usize>, usize, usize>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorJitPageVoid = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareJitPageVoid,
    usize,
    pair<usize, *mut JitPage>,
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
    pair<usize, *mut Float64Constant>,
    __lazy_synth_three_way_comparator<LessVoid, usize, usize>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorHeapConstantUsize = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareHeapConstantVoidUsize,
    usize,
    pair<usize, *mut HeapConstant>,
    __lazy_synth_three_way_comparator<LessVoid, usize, usize>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorHoleyFloat64Constant = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareHoleyFloat64ConstantVoid,
    usize,
    pair<usize, *mut HoleyFloat64Constant>,
    __lazy_synth_three_way_comparator<LessVoid, usize, usize>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorWasmCodePtrUsize = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareWasmCodeUsize,
    usize,
    pair<usize, *mut WasmCode>,
    __lazy_synth_three_way_comparator<less<usize>, usize, usize>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorWasmCodePtrVoid = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareWasmCodeVoid,
    usize,
    pair<usize, *mut WasmCode>,
    __lazy_synth_three_way_comparator<LessVoid, usize, usize>,
>;

#[cfg(feature = "shell")]
pub type LazySynthThreeWayComparatorFunction = LazySynthThreeWayComparatorMapValueCompare<
    __map_value_compare<*mut Isolate, PairIsolateConstFunction, LessVoid>,
    *mut Isolate,
    PairIsolateConstFunction,
    __lazy_synth_three_way_comparator_2<LessVoid, *mut Isolate>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorDefaultForegroundTaskRunner = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareDefaultForegroundTaskRunnerVoid,
    *mut Isolate,
    pair<*mut Isolate, shared_ptr<DefaultForegroundTaskRunner>>,
    __lazy_synth_three_way_comparator_2<LessVoid, *mut Isolate>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorWasmCompileControls = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareWasmCompileControlsVoid,
    *mut Isolate,
    pair<*mut Isolate, WasmCompileControls>,
    __lazy_synth_three_way_comparator_2<LessVoid, *mut Isolate>,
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
    ConstVector<u32>,
    pair<ConstVector<u32>, *mut Tree>,
    __lazy_synth_three_way_comparator_2<CharacterClassStringLess, ConstVector<u32>>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorHeadAndTailIsolate = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareHeadAndTailVoidLessIsolate,
    *mut isolate::Isolate,
    pair<*mut isolate::Isolate, HeadAndTail>,
    __lazy_synth_three_way_comparator_2<LessVoid, *mut isolate::Isolate>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI32Vector = LazySynthThreeWayComparatorMapValueCompare<
    __map_value_compare<*mut Label, PairLabelConst, LessVoid>,
    *mut Label,
    PairLabelConst,
    __lazy_synth_three_way_comparator_2<LessVoid, *mut Label>,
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
    pair<RootIndex, *mut RootConstant>,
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
    *mut Zone,
    pair<*mut Zone, usize>,
    __lazy_synth_three_way_comparator_2<LessVoid, *mut Zone>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorAstNodeSourceRanges = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareAstNodeSourceRangesVoid,
    *mut ZoneObject,
    pair<*mut ZoneObject, *mut AstNodeSourceRanges>,
    __lazy_synth_three_way_comparator_2<LessVoid, *mut ZoneObject>,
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
    *mut BasicBlock,
    pair<*mut BasicBlock, *mut Node>,
    __lazy_synth_three_way_comparator_2<LessVoid, *mut BasicBlock>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNodeVector = LazySynthThreeWayComparatorMapValueCompare<
    __map_value_compare<*mut CodeAssemblerVariableImpl, PairCodeAssemblerVariableImplConst, ImplComparator>,
    *mut CodeAssemblerVariableImpl,
    PairCodeAssemblerVariableImplConst,
    __lazy_synth_three_way_comparator_2<ImplComparator, *mut CodeAssemblerVariableImpl>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNodeCodeAssemblerVariableImpl = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareNodeImplComparator,
    *mut CodeAssemblerVariableImpl,
    pair<*mut CodeAssemblerVariableImpl, *mut Node>,
    __lazy_synth_three_way_comparator_2<ImplComparator, *mut CodeAssemblerVariableImpl>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorHeapConstantHeapObjectRef = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareHeapConstantVoidHeapObjectRef,
    HeapObjectRef,
    pair<HeapObjectRef, *mut HeapConstant>,
    __lazy_synth_three_way_comparator_2<LessVoid, HeapObjectRef>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorTrustedConstant = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareTrustedConstantVoid,
    HeapObjectRef,
    pair<HeapObjectRef, *mut TrustedConstant>,
    __lazy_synth_three_way_comparator_2<LessVoid, HeapObjectRef>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorUsePosition = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareUsePositionVoid,
    *mut InstructionOperand,
    pair<*mut InstructionOperand, *mut UsePosition>,
    __lazy_synth_three_way_comparator_2<LessVoid, *mut InstructionOperand>,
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
    pair<InstructionOperand, *mut Assessment>,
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
    *mut Node,
    pair<*mut Node, ZoneCompactSet<MapRef>>,
    __lazy_synth_three_way_comparator_2<LessVoid, *mut Node>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNodeVector_2 = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareNodeVectorVoid,
    *mut Node,
    pair<*mut Node, NodeVector>,
    __lazy_synth_three_way_comparator_2<LessVoid, *mut Node>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorFieldInfo = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareFieldInfoVoid,
    *mut Node,
    pair<*mut Node, CsaLoadEliminationFieldInfo>,
    __lazy_synth_three_way_comparator_2<LessVoid, *mut Node>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorFieldInfo_2 = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareFieldInfoVoid_2,
    *mut Node,
    pair<*mut Node, LoadEliminationFieldInfo>,
    __lazy_synth_three_way_comparator_2<LessVoid, *mut Node>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNodePersistentMapNode = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareNodePersistentMapVoidNode,
    *mut Node,
    pair<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
    __lazy_synth_three_way_comparator_2<LessVoid, *mut Node>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorFieldOrElementValue = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareFieldOrElementValueVoid,
    *mut Node,
    pair<*mut Node, FieldOrElementValue>,
    __lazy_synth_three_way_comparator_2<LessVoid, *mut Node>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorBlockAssessments = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareBlockAssessmentsVoid,
    RpoNumber,
    pair<RpoNumber, *mut BlockAssessments>,
    __lazy_synth_three_way_comparator_2<LessVoid, RpoNumber>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorDelayedAssessments = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareDelayedAssessmentsVoid,
    RpoNumber,
    pair<RpoNumber, *mut DelayedAssessments>,
    __lazy_synth_three_way_comparator_2<LessVoid, RpoNumber>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorChooseOneOfTwoPredecessorStatesDummy = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareChooseOneOfTwoPredecessorStatesDummyVoid,
    *mut TopLevelLiveRange,
    pair<*mut TopLevelLiveRange, ChooseOneOfTwoPredecessorStatesDummy>,
    __lazy_synth_three_way_comparator_2<LessVoid, *mut TopLevelLiveRange>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorComputeStateFromManyPredecessorsVote = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareComputeStateFromManyPredecessorsVote,
    *mut TopLevelLiveRange,
    pair<*mut TopLevelLiveRange, ComputeStateFromManyPredecessorsVote>,
    __lazy_synth_three_way_comparator_2<TopLevelLiveRangeComparator, *mut TopLevelLiveRange>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI32TopLevelLiveRange = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI32VoidTopLevelLiveRange,
    *mut TopLevelLiveRange,
    pair<*mut TopLevelLiveRange, i32>,
    __lazy_synth_three_way_comparator_2<LessVoid, *mut TopLevelLiveRange>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorAllocatedOperandPtr = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareAllocatedOperandVoid,
    *mut TopLevelLiveRange,
    pair<*mut TopLevelLiveRange, *mut AllocatedOperand>,
    __lazy_synth_three_way_comparator_2<LessVoid, *mut TopLevelLiveRange>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNodeVariable = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareNodeVoidVariable,
    Variable,
    pair<Variable, *mut Node>,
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
    *mut InlinedAllocation,
    pair<*mut InlinedAllocation, SmallZoneVector<*mut InlinedAllocation, 2>>,
    __lazy_synth_three_way_comparator_2<LessVoid, *mut InlinedAllocation>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorBoundsCheckInfo = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareBoundsCheckInfoVoid,
    *mut ValueNode,
    pair<*mut ValueNode, BoundsCheckInfo>,
    __lazy_synth_three_way_comparator_2<LessVoid, *mut ValueNode>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNodeUse = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareNodeUseVoid,
    *mut ValueNode,
    pair<*mut ValueNode, LiveRangeAndNextUseProcessorNodeUse>,
    __lazy_synth_three_way_comparator_2<LessVoid, *mut ValueNode>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorRange = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareRangeVoid,
    *mut ValueNode,
    pair<*mut ValueNode, Range>,
    __lazy_synth_three_way_comparator_2<LessVoid, *mut ValueNode>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI32ZoneList = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI32ZoneList,
    *mut Capture,
    pair<*mut Capture, *mut ZoneList<i32>>,
    __lazy_synth_three_way_comparator_2<CaptureNameLess<u8, { ParseMode::BuildAST as i32 }>, *mut Capture>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI32ZoneList_2 = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI32ZoneList_2,
    *mut Capture,
    pair<*mut Capture, *mut ZoneList<i32>>,
    __lazy_synth_three_way_comparator_2<CaptureNameLess<u8, { ParseMode::VerifySyntax as i32 }>, *mut Capture>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI32ZoneList_3 = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI32ZoneList_3,
    *mut Capture,
    pair<*mut Capture, *mut ZoneList<i32>>,
    __lazy_synth_three_way_comparator_2<CaptureNameLess<u16, { ParseMode::BuildAST as i32 }>, *mut Capture>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI32ZoneList_4 = LazySynthThreeWayComparatorMapValueCompare<
    MapValueCompareI32ZoneList_4,
    *mut Capture,
    pair<*mut Capture, *mut ZoneList<i32>>,
    __lazy_synth_three_way_comparator_2<CaptureNameLess<u16, { ParseMode::VerifySyntax as i32 }>, *mut Capture>,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorInstanceTypeTree = LazySynthThreeWayComparatorMapValueCompare<
    __map_value_compare<*mut InstanceTypeTree, PairInstanceTypeTree, CompareUnconstrainedTypes>,
    *mut InstanceTypeTree,
    PairInstanceTypeTree,
    __lazy_synth_three_way_comparator_2<CompareUnconstrainedTypes, *mut InstanceTypeTree>,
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
    *mut rt::c_void,
    pair<*mut rt::c_void, HeadAndTail>,
    __lazy_synth_three_way_comparator_2<LessVoid, *mut rt::c_void>,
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
    pub unsafe fn new(__comp: *const __map_value_compare<_LHS, pair<_LHS, T>, U>) -> Self {
        Self {
            __comp: __lazy_synth_three_way_comparator_2::new(__map_value_compare::key_comp(__comp)),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const _LHS,
        __rhs: *const pair<_LHS, T>,
    ) -> __lazy_compare_result<U, _LHS> {
        __lazy_synth_three_way_comparator_2::call(&raw const (*this).__comp, __lhs, &raw const (*__rhs).first)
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
    pub unsafe fn new(__comp: *const __map_value_compare<T, pair<T, U>, V>) -> Self {
        Self {
            __comp: __lazy_synth_three_way_comparator::new(*__map_value_compare::key_comp(__comp)),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn call_3<W: Copy>(this: *const Self, __lhs: W, __rhs: *const pair<T, U>) -> __eager_compare_result
    where
        __default_three_way_comparator_2<_LHS, T>: CallWithLhs<W, *const T>,
    {
        __lazy_synth_three_way_comparator::<V, _LHS, T>::call::<_, _, __default_three_way_comparator_2<_LHS, T>>(
            __lhs,
            &raw const (*__rhs).first,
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
    pub unsafe fn call(this: *const Self, __lhs: _LHS, __rhs: pair<_LHS, T>) -> __eager_compare_result
    where
        __default_three_way_comparator<_LHS>: CallWithLhs<_LHS, _LHS>,
    {
        __lazy_synth_three_way_comparator::<U, _LHS, _LHS>::call::<_, _, __default_three_way_comparator<_LHS>>(
            __lhs,
            __rhs.first,
        )
    }

    #[inline]
    pub unsafe fn call_2(this: *const Self, __lhs: _LHS, __rhs: *const pair<_LHS, T>) -> __eager_compare_result
    where
        __default_three_way_comparator<_LHS>: CallWithLhs<_LHS, _LHS>,
    {
        __lazy_synth_three_way_comparator::<U, _LHS, _LHS>::call::<_, _, __default_three_way_comparator<_LHS>>(
            __lhs,
            (*__rhs).first,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    LazySynthThreeWayComparatorMapValueCompare<
        __map_value_compare<pair<T, U>, pair<pair<T, U>, V>, W>,
        pair<T, U>,
        pair<pair<T, U>, V>,
        __lazy_synth_three_way_comparator<W, pair<T, U>, pair<T, U>>,
    >
{
    #[inline]
    pub unsafe fn call_pair<X: Copy>(
        this: *const Self,
        __lhs: *const pair<T, U>,
        __rhs: *const pair<pair<T, U>, V>,
    ) -> __eager_compare_result
    where
        *const pair<T, U>: CmpWithValue<X, T, U>,
        X: Lt + Gt,
    {
        __lazy_synth_three_way_comparator::<W, pair<T, U>, pair<T, U>>::call_3::<_, X, T, U>(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy>
    LazySynthThreeWayComparatorMapValueCompare<
        __map_value_compare<pair<T, U>, pair<pair<T, U>, V>, LessVoid>,
        pair<T, U>,
        pair<pair<T, U>, V>,
        __lazy_synth_three_way_comparator<LessVoid, pair<T, U>, pair<T, U>>,
    >
{
    #[inline]
    pub unsafe fn call_pair_2(
        this: *const Self,
        __lhs: pair<T, U>,
        __rhs: *const pair<pair<T, U>, V>,
    ) -> __eager_compare_result
    where
        Closure: CallWithCounter<T> + CallWithCounter<U>,
    {
        __lazy_synth_three_way_comparator::<LessVoid, pair<T, U>, pair<T, U>>::call_3(__lhs, (*__rhs).first)
    }
}

impl<_LHS: Copy, T: Copy>
    LazySynthThreeWayComparatorMapValueCompare<
        __map_value_compare<_LHS, pair<_LHS, T>, LessVoid>,
        _LHS,
        pair<_LHS, T>,
        __lazy_synth_three_way_comparator<LessVoid, _LHS, _LHS>,
    >
{
    #[inline]
    pub unsafe fn call_4<U: Copy, V: Copy>(
        this: *const Self,
        __lhs: _LHS,
        __rhs: *const pair<_LHS, T>,
    ) -> __eager_compare_result
    where
        _LHS: Cmp<U, V>,
    {
        __lazy_synth_three_way_comparator::<LessVoid, _LHS, _LHS>::call_2::<_, U, V>(__lhs, (*__rhs).first)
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
    pub unsafe fn call_string(
        this: *const Self,
        __lhs: *const string,
        __rhs: *const pair<string, T>,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator::<U, string, string>::call_string(__lhs, &raw const (*__rhs).first)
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
    pub unsafe fn call_i8(
        this: *const Self,
        __lhs: *const [i8; N],
        __rhs: *const pair<string, JsonValue>,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator::call_i8(__lhs, &raw const (*__rhs).first)
    }
}

impl<_LHS: Copy, T: Copy, U: Copy> New<__map_value_compare<_LHS, pair<_LHS, T>, U>>
    for LazySynthThreeWayComparatorMapValueCompare<
        __map_value_compare<_LHS, pair<_LHS, T>, U>,
        _LHS,
        pair<_LHS, T>,
        __lazy_synth_three_way_comparator_2<U, _LHS>,
    >
{
    #[inline(always)]
    unsafe fn new(__comp: *const __map_value_compare<_LHS, pair<_LHS, T>, U>) -> Self {
        LazySynthThreeWayComparatorMapValueCompare::<
            __map_value_compare<_LHS, pair<_LHS, T>, U>,
            _LHS,
            pair<_LHS, T>,
            __lazy_synth_three_way_comparator_2<U, _LHS>,
        >::new(__comp)
    }
}

impl<T: Copy, U: Copy, V: Copy, _LHS: Copy> NewString<T, U, V>
    for LazySynthThreeWayComparatorMapValueCompare<
        __map_value_compare<T, pair<T, U>, V>,
        _LHS,
        pair<T, U>,
        __lazy_synth_three_way_comparator<V, _LHS, T>,
    >
{
    #[inline(always)]
    unsafe fn new(__comp: *const __map_value_compare<T, pair<T, U>, V>) -> Self {
        LazySynthThreeWayComparatorMapValueCompare::<
            __map_value_compare<T, pair<T, U>, V>,
            _LHS,
            pair<T, U>,
            __lazy_synth_three_way_comparator<V, _LHS, T>,
        >::new(__comp)
    }
}

impl<_LHS: Copy, T: Copy, U: Copy> CallTopLevelLiveRange<_LHS, pair<_LHS, T>, U, _LHS>
    for LazySynthThreeWayComparatorMapValueCompare<
        __map_value_compare<_LHS, pair<_LHS, T>, U>,
        _LHS,
        pair<_LHS, T>,
        __lazy_synth_three_way_comparator_2<U, _LHS>,
    >
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        __lhs: *const _LHS,
        __rhs: *const pair<_LHS, T>,
    ) -> __lazy_compare_result<U, _LHS> {
        LazySynthThreeWayComparatorMapValueCompare::<
            __map_value_compare<_LHS, pair<_LHS, T>, U>,
            _LHS,
            pair<_LHS, T>,
            __lazy_synth_three_way_comparator_2<U, _LHS>,
        >::call(this, __lhs, __rhs)
    }
}

impl<T: Copy, U: Copy> tree::Call<*const string, string, T, ()>
    for LazySynthThreeWayComparatorMapValueCompare<
        __map_value_compare<string, pair<string, T>, U>,
        string,
        pair<string, T>,
        __lazy_synth_three_way_comparator<U, string, string>,
    >
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __lhs: *const string, __rhs: *const pair<string, T>) -> __eager_compare_result {
        LazySynthThreeWayComparatorMapValueCompare::<
            __map_value_compare<string, pair<string, T>, U>,
            string,
            pair<string, T>,
            __lazy_synth_three_way_comparator<U, string, string>,
        >::call_3::<*const string>(this, __lhs, __rhs)
    }
}

impl<T: Copy> tree::Call<string_view, string, T, ()>
    for LazySynthThreeWayComparatorMapValueCompare<
        __map_value_compare<string, pair<string, T>, LessVoid>,
        string_view,
        pair<string, T>,
        __lazy_synth_three_way_comparator<LessVoid, string_view, string>,
    >
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __lhs: string_view, __rhs: *const pair<string, T>) -> __eager_compare_result {
        LazySynthThreeWayComparatorMapValueCompare::<
            __map_value_compare<string, pair<string, T>, LessVoid>,
            string_view,
            pair<string, T>,
            __lazy_synth_three_way_comparator<LessVoid, string_view, string>,
        >::call_3::<string_view>(this, __lhs, __rhs)
    }
}

#[cfg(feature = "builtins")]
impl<T: Copy> tree::Call<*const i8, string, T, ()>
    for LazySynthThreeWayComparatorMapValueCompare<
        __map_value_compare<string, pair<string, T>, LessVoid>,
        *const i8,
        pair<string, T>,
        __lazy_synth_three_way_comparator<LessVoid, *const i8, string>,
    >
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __lhs: *const i8, __rhs: *const pair<string, T>) -> __eager_compare_result {
        LazySynthThreeWayComparatorMapValueCompare::<
            __map_value_compare<string, pair<string, T>, LessVoid>,
            *const i8,
            pair<string, T>,
            __lazy_synth_three_way_comparator<LessVoid, *const i8, string>,
        >::call_3::<*const i8>(this, __lhs, __rhs)
    }
}

impl<const N: usize, T: Copy> tree::Call<*const [i8; N], string, T, ()>
    for LazySynthThreeWayComparatorMapValueCompare<
        __map_value_compare<string, pair<string, T>, LessVoid>,
        [i8; N],
        pair<string, T>,
        __lazy_synth_three_way_comparator<LessVoid, [i8; N], string>,
    >
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __lhs: *const [i8; N], __rhs: *const pair<string, T>) -> __eager_compare_result {
        LazySynthThreeWayComparatorMapValueCompare::<
            __map_value_compare<string, pair<string, T>, LessVoid>,
            [i8; N],
            pair<string, T>,
            __lazy_synth_three_way_comparator<LessVoid, [i8; N], string>,
        >::call_3::<*const [i8; N]>(this, __lhs, __rhs)
    }
}

#[cfg(feature = "v8")]
rt::forward!(LazySynthThreeWayComparatorI32SlotKind as tree::Call<*const tuple<SlotKind, i32, *const rt::c_void>, tuple<SlotKind, i32, *const rt::c_void>, i32, ()>: call(this: *const Self, __lhs: *const tuple<SlotKind, i32, *const rt::c_void>, __rhs: *const PairSlotKindConst) -> __eager_compare_result = Self::call_3::<*const tuple<SlotKind, i32, *const rt::c_void>>);

impl<_LHS: Copy, T: Copy, U: Copy> CallF64<_LHS, _LHS, T>
    for LazySynthThreeWayComparatorMapValueCompare<
        __map_value_compare<_LHS, pair<_LHS, T>, U>,
        _LHS,
        pair<_LHS, T>,
        __lazy_synth_three_way_comparator<U, _LHS, _LHS>,
    >
where
    __default_three_way_comparator<_LHS>: CallWithLhs<_LHS, _LHS>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __lhs: _LHS, __rhs: pair<_LHS, T>) -> __eager_compare_result {
        LazySynthThreeWayComparatorMapValueCompare::<
            __map_value_compare<_LHS, pair<_LHS, T>, U>,
            _LHS,
            pair<_LHS, T>,
            __lazy_synth_three_way_comparator<U, _LHS, _LHS>,
        >::call(this, __lhs, __rhs)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> tree::Call<i32, i32, T, ()>
    for LazySynthThreeWayComparatorMapValueCompare<
        __map_value_compare<i32, pair<i32, T>, LessVoid>,
        i32,
        pair<i32, T>,
        __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
    >
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __lhs: i32, __rhs: *const pair<i32, T>) -> __eager_compare_result {
        LazySynthThreeWayComparatorMapValueCompare::<
            __map_value_compare<i32, pair<i32, T>, LessVoid>,
            i32,
            pair<i32, T>,
            __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
        >::call_2(this, __lhs, __rhs)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> tree::Call<u32, u32, T, ()>
    for LazySynthThreeWayComparatorMapValueCompare<
        __map_value_compare<u32, pair<u32, T>, LessVoid>,
        u32,
        pair<u32, T>,
        __lazy_synth_three_way_comparator<LessVoid, u32, u32>,
    >
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __lhs: u32, __rhs: *const pair<u32, T>) -> __eager_compare_result {
        LazySynthThreeWayComparatorMapValueCompare::<
            __map_value_compare<u32, pair<u32, T>, LessVoid>,
            u32,
            pair<u32, T>,
            __lazy_synth_three_way_comparator<LessVoid, u32, u32>,
        >::call_2(this, __lhs, __rhs)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> tree::Call<usize, usize, T, ()>
    for LazySynthThreeWayComparatorMapValueCompare<
        __map_value_compare<usize, pair<usize, T>, U>,
        usize,
        pair<usize, T>,
        __lazy_synth_three_way_comparator<U, usize, usize>,
    >
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __lhs: usize, __rhs: *const pair<usize, T>) -> __eager_compare_result {
        LazySynthThreeWayComparatorMapValueCompare::<
            __map_value_compare<usize, pair<usize, T>, U>,
            usize,
            pair<usize, T>,
            __lazy_synth_three_way_comparator<U, usize, usize>,
        >::call_2(this, __lhs, __rhs)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> tree::Call<*const pair<T, U>, pair<T, U>, V, X>
    for LazySynthThreeWayComparatorMapValueCompare<
        __map_value_compare<pair<T, U>, pair<pair<T, U>, V>, W>,
        pair<T, U>,
        pair<pair<T, U>, V>,
        __lazy_synth_three_way_comparator<W, pair<T, U>, pair<T, U>>,
    >
where
    *const pair<T, U>: CmpWithValue<X, T, U>,
    X: Lt + Gt,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        __lhs: *const pair<T, U>,
        __rhs: *const pair<pair<T, U>, V>,
    ) -> __eager_compare_result {
        LazySynthThreeWayComparatorMapValueCompare::<
            __map_value_compare<pair<T, U>, pair<pair<T, U>, V>, W>,
            pair<T, U>,
            pair<pair<T, U>, V>,
            __lazy_synth_three_way_comparator<W, pair<T, U>, pair<T, U>>,
        >::call_pair::<X>(this, __lhs, __rhs)
    }
}

impl<T: Copy, U: Copy, V: Copy> tree::Call<pair<T, U>, pair<T, U>, V, ()>
    for LazySynthThreeWayComparatorMapValueCompare<
        __map_value_compare<pair<T, U>, pair<pair<T, U>, V>, LessVoid>,
        pair<T, U>,
        pair<pair<T, U>, V>,
        __lazy_synth_three_way_comparator<LessVoid, pair<T, U>, pair<T, U>>,
    >
where
    Closure: CallWithCounter<T> + CallWithCounter<U>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __lhs: pair<T, U>, __rhs: *const pair<pair<T, U>, V>) -> __eager_compare_result {
        LazySynthThreeWayComparatorMapValueCompare::<
            __map_value_compare<pair<T, U>, pair<pair<T, U>, V>, LessVoid>,
            pair<T, U>,
            pair<pair<T, U>, V>,
            __lazy_synth_three_way_comparator<LessVoid, pair<T, U>, pair<T, U>>,
        >::call_pair_2(this, __lhs, __rhs)
    }
}

#[cfg(feature = "shell")]
rt::forward!(LazySynthThreeWayComparatorWorker as tree::Call<shared_ptr<Worker>, shared_ptr<Worker>, pair<Global<Context>, Global<Function>>, ()>: call(this: *const Self, __lhs: shared_ptr<Worker>, __rhs: *const PairWorkerConst) -> __eager_compare_result = Self::call_4::<Worker, Worker>);
rt::forward!(LazySynthThreeWayComparatorI8CharTraitsI8 as tree::Call<string_view, string_view, i32, ()>: call(this: *const Self, __lhs: string_view, __rhs: *const pair<string_view, i32>) -> __eager_compare_result = Self::call_4::<i8, CharTraitsI8>);
#[cfg(feature = "testing")]
rt::forward!(LazySynthThreeWayComparatorU16 as tree::Call<*const vector<u16, allocator<u16>>, vector<u16, allocator<u16>>, Global<Module>, ()>: call(this: *const Self, __lhs: *const vector<u16, allocator<u16>>, __rhs: *const PairU16Const) -> __eager_compare_result = Self::call_u16);

#[inline]
pub unsafe fn swap<_Key: Copy, T: Copy>(
    __x: *mut __map_value_compare<_Key, pair<_Key, T>, less<_Key>>,
    __y: *mut __map_value_compare<_Key, pair<_Key, T>, less<_Key>>,
) {
    __map_value_compare::swap(__x, __y);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator<_TreeIterator> {
    pub __i: _TreeIterator,
}

pub type MapIteratorStringConst =
    __map_iterator<__tree_iterator<__value_type<string, string>, *mut TreeNodeStringConst>>;

#[cfg(feature = "v8")]
pub type MapIteratorMeasureUnit =
    __map_iterator<__tree_iterator<__value_type<string, MeasureUnit>, *mut TreeNodeMeasureUnit>>;

#[cfg(feature = "v8")]
pub type MapIteratorPageMemoryRegion =
    __map_iterator<__tree_iterator<__value_type<*const u8, *mut PageMemoryRegion>, *mut TreeNodePageMemoryRegion>>;

#[cfg(feature = "v8")]
pub type MapIteratorSourceTextModuleDescriptorEntry = __map_iterator<
    __tree_iterator<
        __value_type<*const AstRawString, *const SourceTextModuleDescriptorEntry>,
        *mut TreeNodeSourceTextModuleDescriptorEntry,
    >,
>;

#[cfg(feature = "v8")]
pub type MapIteratorSourceTextModuleDescriptorEntry_2 = __map_iterator<
    __tree_iterator<
        __value_type<*const AstRawString, *mut SourceTextModuleDescriptorEntry>,
        *mut TreeNodeSourceTextModuleDescriptorEntry_2,
    >,
>;

pub type MapIteratorU8Ptr =
    __map_iterator<__tree_iterator<__value_type<*mut *const rt::c_void, *mut u8>, *mut TreeNodeU8Ptr>>;

#[cfg(feature = "cctest")]
pub type MapIteratorCodeEventEntry =
    __map_iterator<__tree_iterator<__value_type<*const rt::c_void, CodeEventEntry>, *mut TreeNodeCodeEventEntry>>;

#[cfg(feature = "testing")]
pub type MapIteratorMockObjectState =
    __map_iterator<__tree_iterator<__value_type<*const rt::c_void, MockObjectState>, *mut TreeNodeMockObjectState>>;

pub type MapIteratorTask =
    __map_iterator<__tree_iterator<ValueTypeTask, *mut __tree_node<ValueTypeTask, PairF64Const>>>;

pub type MapIteratorU32F64 = __map_iterator<__tree_iterator<__value_type<f64, u32>, *mut TreeNodeU32F64>>;

#[cfg(feature = "v8")]
pub type MapIteratorOsrScopeState =
    __map_iterator<__tree_iterator<__value_type<i32, OsrScopeState>, *mut TreeNodeOsrScopeState>>;

#[cfg(feature = "v8")]
pub type MapIteratorStackSegment =
    __map_iterator<__tree_iterator<__value_type<i32, StackSegment>, *mut TreeNodeStackSegment>>;

pub type MapIteratorI32I32 = __map_iterator<__tree_iterator<__value_type<i32, i32>, *mut TreeNodeI32I32ValueType>>;

#[cfg(feature = "torque_base")]
pub type MapIteratorInstanceTypeTreeI32 = __map_iterator<
    __tree_iterator<
        ValueTypeInstanceTypeTreeI32,
        *mut __tree_node<ValueTypeInstanceTypeTreeI32, PairI32ConstInstanceTypeTree>,
    >,
>;

pub type MapIteratorI32UnorderedSet =
    __map_iterator<__tree_iterator<__value_type<i32, UnorderedSetI32EqualTo>, *mut TreeNodeI32UnorderedSet>>;

#[cfg(feature = "testing")]
pub type MapIteratorContextVector =
    __map_iterator<__tree_iterator<__value_type<i32, VectorContextGlobal>, *mut TreeNodeContext>>;

pub type MapIteratorU32I32 = __map_iterator<__tree_iterator<__value_type<i32, u32>, *mut TreeNodeU32I32>>;

pub type MapIteratorUsizeI32 = __map_iterator<__tree_iterator<__value_type<i32, usize>, *mut TreeNodeUsizeI32>>;

#[cfg(feature = "v8")]
pub type MapIteratorCaseClause =
    __map_iterator<__tree_iterator<__value_type<i32, *mut CaseClause>, *mut TreeNodeCaseClause>>;

#[cfg(feature = "v8")]
pub type MapIteratorJumpInfo = __map_iterator<__tree_iterator<__value_type<i32, JumpInfo>, *mut TreeNodeJumpInfo>>;

#[cfg(feature = "unittests")]
pub type MapIteratorMutablePage =
    __map_iterator<__tree_iterator<__value_type<i32, *mut MutablePage>, *mut TreeNodeMutablePage>>;

#[cfg(feature = "v8")]
pub type MapIteratorBasicBlock =
    __map_iterator<__tree_iterator<__value_type<i32, *mut BasicBlock>, *mut TreeNodeBasicBlock>>;

#[cfg(feature = "v8")]
pub type MapIteratorBytecodeGraphBuilderEnvironment = __map_iterator<
    __tree_iterator<
        __value_type<i32, *mut BytecodeGraphBuilderEnvironment>,
        *mut TreeNodeBytecodeGraphBuilderEnvironment,
    >,
>;

#[cfg(feature = "unittests")]
pub type MapIteratorConstant = __map_iterator<__tree_iterator<__value_type<i32, Constant>, *mut TreeNodeConstant>>;

#[cfg(feature = "v8")]
pub type MapIteratorInductionVariable =
    __map_iterator<__tree_iterator<__value_type<i32, *mut InductionVariable>, *mut TreeNodeInductionVariable>>;

#[cfg(feature = "v8")]
pub type MapIteratorPhiMapValue =
    __map_iterator<__tree_iterator<__value_type<i32, *mut PhiMapValue>, *mut TreeNodePhiMapValue>>;

#[cfg(feature = "unittests")]
pub type MapIteratorBlock = __map_iterator<__tree_iterator<__value_type<i32, *mut Block>, *mut TreeNodeBlock>>;

#[cfg(feature = "v8")]
pub type MapIteratorContextScopeInfo =
    __map_iterator<__tree_iterator<__value_type<i32, ContextScopeInfo>, *mut TreeNodeContextScopeInfo>>;

#[cfg(feature = "v8")]
pub type MapIteratorInt32Constant =
    __map_iterator<__tree_iterator<__value_type<i32, *mut Int32Constant>, *mut TreeNodeInt32Constant>>;

#[cfg(feature = "v8")]
pub type MapIteratorSmiConstant =
    __map_iterator<__tree_iterator<__value_type<i32, *mut SmiConstant>, *mut TreeNodeSmiConstant>>;

#[cfg(feature = "v8")]
pub type MapIteratorTaggedIndexConstant =
    __map_iterator<__tree_iterator<__value_type<i32, *mut TaggedIndexConstant>, *mut TreeNodeTaggedIndexConstant>>;

#[cfg(feature = "v8")]
pub type MapIteratorPerContextData = __map_iterator<
    __tree_iterator<__value_type<i32, V8ConsoleMessageStoragePerContextData>, *mut TreeNodePerContextData>,
>;

#[cfg(feature = "v8")]
pub type MapIteratorV8InspectorSessionImpl = __map_iterator<
    __tree_iterator<__value_type<i32, *mut V8InspectorSessionImpl>, *mut TreeNodeV8InspectorSessionImpl>,
>;

#[cfg(feature = "v8")]
pub type MapIteratorProtocolPromiseHandler = __map_iterator<
    __tree_iterator<ValueTypeProtocolPromiseHandler, *mut __tree_node<ValueTypeProtocolPromiseHandler, PairIsizeConst>>,
>;

#[cfg(feature = "v8")]
pub type MapIteratorIntPtrConstant =
    __map_iterator<__tree_iterator<__value_type<isize, *mut IntPtrConstant>, *mut TreeNodeIntPtrConstant>>;

#[cfg(feature = "shell")]
pub type MapIteratorModule = __map_iterator<
    __tree_iterator<ValueTypeModuleString, *mut __tree_node<ValueTypeModuleString, PairStringPairConstModule>>,
>;

#[cfg(feature = "shell")]
pub type MapIteratorObject =
    __map_iterator<__tree_iterator<ValueTypeObject, *mut __tree_node<ValueTypeObject, PairStringPairConstObject>>>;

#[cfg(feature = "shell")]
pub type MapIteratorCachedData = __map_iterator<
    __tree_iterator<ValueTypeCachedData, *mut __tree_node<ValueTypeCachedData, PairStringPairConstCachedData>>,
>;

#[cfg(feature = "shell")]
pub type MapIteratorContextPair =
    __map_iterator<__tree_iterator<ValueTypeContext, *mut __tree_node<ValueTypeContext, PairWorkerConst>>>;

#[cfg(feature = "cctest")]
pub type MapIteratorCcTest = __map_iterator<__tree_iterator<__value_type<string, *mut CcTest>, *mut TreeNodeCcTest>>;

#[cfg(feature = "benchmarks")]
pub type MapIteratorCounterStat =
    __map_iterator<__tree_iterator<__value_type<string, CounterStat>, *mut TreeNodeCounterStat>>;

#[cfg(feature = "unittests")]
pub type MapIteratorValue = __map_iterator<__tree_iterator<__value_type<string, Value>, *mut TreeNodeValue>>;

#[cfg(feature = "benchmarks")]
pub type MapIteratorCounter = __map_iterator<__tree_iterator<__value_type<string, Counter>, *mut TreeNodeCounter>>;

#[cfg(feature = "torque_base")]
pub type MapIteratorJsonObject =
    __map_iterator<__tree_iterator<__value_type<string, *const JsonObject>, *mut TreeNodeJsonObject>>;

#[cfg(feature = "torque_base")]
pub type MapIteratorAggregateType =
    __map_iterator<__tree_iterator<__value_type<string, *const AggregateType>, *mut TreeNodeAggregateType>>;

#[cfg(feature = "torque_base")]
pub type MapIteratorClassType =
    __map_iterator<__tree_iterator<__value_type<string, *const ClassType>, *mut TreeNodeClassType>>;

pub type MapIteratorI32String = __map_iterator<__tree_iterator<__value_type<string, i32>, *mut TreeNodeI32String>>;

#[cfg(feature = "torque_base")]
pub type MapIteratorStringMap =
    __map_iterator<__tree_iterator<__value_type<string, MapSourcePosition>, *mut TreeNodeStringMapSourcePosition>>;

#[cfg(feature = "v8")]
pub type MapIteratorCalendar = __map_iterator<
    __tree_iterator<ValueTypeCalendar, *mut __tree_node<ValueTypeCalendar, PairStringBasicStringCalendar>>,
>;

#[cfg(feature = "v8")]
pub type MapIteratorDateTimePatternGenerator = __map_iterator<
    __tree_iterator<
        ValueTypeDateTimePatternGenerator,
        *mut __tree_node<ValueTypeDateTimePatternGenerator, PairStringBasicStringDateTimePatternGenerator>,
    >,
>;

#[cfg(feature = "v8")]
pub type MapIteratorSimpleDateFormat = __map_iterator<
    __tree_iterator<
        ValueTypeSimpleDateFormat,
        *mut __tree_node<ValueTypeSimpleDateFormat, PairStringBasicStringSimpleDateFormat>,
    >,
>;

pub type MapIteratorI32UniquePtr =
    __map_iterator<__tree_iterator<__value_type<string, UniquePtrI32VectorDefaultDelete>, *mut TreeNodeI32Vector>>;

pub type MapIteratorSyncPointState = __map_iterator<
    __tree_iterator<
        ValueTypeSyncPointState,
        *mut __tree_node<ValueTypeSyncPointState, PairStringBasicStringSyncPointState>,
    >,
>;

#[cfg(feature = "torque_base")]
pub type MapIteratorExternMacro = __map_iterator<
    __tree_iterator<ValueTypeExternMacro, *mut __tree_node<ValueTypeExternMacro, PairStringBasicStringExternMacro>>,
>;

#[cfg(feature = "redline")]
pub type MapIteratorHit =
    __map_iterator<__tree_iterator<ValueTypeHit, *mut __tree_node<ValueTypeHit, PairStringBasicStringHit>>>;

#[cfg(feature = "testing")]
pub type MapIteratorTypeParameterizedTestSuiteInfo = __map_iterator<
    __tree_iterator<__value_type<string, TypeParameterizedTestSuiteInfo>, *mut TreeNodeTypeParameterizedTestSuiteInfo>,
>;

pub type MapIteratorUsizeString =
    __map_iterator<__tree_iterator<__value_type<string, usize>, *mut TreeNodeUsizeString>>;

#[cfg(feature = "unittests")]
pub type MapIteratorExportSnapshot =
    __map_iterator<__tree_iterator<__value_type<string, ExportSnapshot>, *mut TreeNodeExportSnapshot>>;

pub type MapIteratorTimeTicks =
    __map_iterator<__tree_iterator<__value_type<string, TimeTicks>, *mut TreeNodeTimeTicks>>;

#[cfg(feature = "v8")]
pub type MapIteratorOrderedStats =
    __map_iterator<__tree_iterator<__value_type<string, OrderedStats>, *mut TreeNodeOrderedStats>>;

#[cfg(feature = "v8")]
pub type MapIteratorPhaseStats =
    __map_iterator<__tree_iterator<__value_type<string, PhaseStats>, *mut TreeNodePhaseStats>>;

#[cfg(feature = "cctest")]
pub type MapIteratorSymbolInfo =
    __map_iterator<__tree_iterator<__value_type<string, SymbolInfo>, *mut TreeNodeSymbolInfo>>;

#[cfg(feature = "unittests")]
pub type MapIteratorCapturedOperation =
    __map_iterator<__tree_iterator<__value_type<string, CapturedOperation>, *mut TreeNodeCapturedOperation>>;

#[cfg(feature = "torque_base")]
pub type MapIteratorBitFieldStructDeclaration = __map_iterator<
    __tree_iterator<__value_type<string, *mut BitFieldStructDeclaration>, *mut TreeNodeBitFieldStructDeclaration>,
>;

#[cfg(feature = "torque_base")]
pub type MapIteratorLocalValue =
    __map_iterator<__tree_iterator<__value_type<string, LocalValue>, *mut TreeNodeLocalValue>>;

#[cfg(feature = "torque_base")]
pub type MapIteratorSourceId =
    __map_iterator<__tree_iterator<__value_type<string, SourceId>, *mut TreeNodeSourceIdString>>;

#[cfg(feature = "torque_base")]
pub type MapIteratorSourcePosition =
    __map_iterator<__tree_iterator<__value_type<string, SourcePosition>, *mut TreeNodeSourcePosition>>;

#[cfg(feature = "torque_base")]
pub type MapIteratorSymbol = __map_iterator<__tree_iterator<__value_type<string, Symbol>, *mut TreeNodeSymbolString>>;

#[cfg(feature = "torque_base")]
pub type MapIteratorJsonValue =
    __map_iterator<__tree_iterator<__value_type<string, JsonValue>, *mut TreeNodeJsonValue>>;

#[cfg(feature = "unittests")]
pub type MapIteratorCanonicalTypeIndex =
    __map_iterator<__tree_iterator<__value_type<string, CanonicalTypeIndex>, *mut TreeNodeCanonicalTypeIndex>>;

pub type MapIteratorI32StringView =
    __map_iterator<__tree_iterator<__value_type<string_view, i32>, *mut TreeNodeI32StringView>>;

#[cfg(feature = "v8")]
pub type MapIteratorI32SlotKind =
    __map_iterator<__tree_iterator<ValueTypeI32, *mut __tree_node<ValueTypeI32, PairSlotKindConst>>>;

pub type MapIteratorU8 = __map_iterator<__tree_iterator<__value_type<u8, u8>, *mut TreeNodeU8>>;

pub type MapIteratorBoolU32 = __map_iterator<__tree_iterator<__value_type<u32, bool>, *mut TreeNodeBoolU32>>;

pub type MapIteratorI32U32 = __map_iterator<__tree_iterator<__value_type<u32, i32>, *mut TreeNodeI32U32>>;

pub type MapIteratorStringBasicStringU32 =
    __map_iterator<__tree_iterator<__value_type<u32, string>, *mut TreeNodeStringBasicStringU32>>;

pub type MapIteratorI8 =
    __map_iterator<__tree_iterator<__value_type<u32, VectorI8UniqueArray>, *mut TreeNodeI8UniqueArray>>;

pub type MapIteratorU32U32 = __map_iterator<__tree_iterator<__value_type<u32, u32>, *mut TreeNodeU32U32>>;

#[cfg(feature = "v8")]
pub type MapIteratorNodeObservation =
    __map_iterator<__tree_iterator<__value_type<u32, *mut NodeObservation>, *mut TreeNodeNodeObservation>>;

#[cfg(feature = "v8")]
pub type MapIteratorUint32Constant =
    __map_iterator<__tree_iterator<__value_type<u32, *mut Uint32Constant>, *mut TreeNodeUint32Constant>>;

#[cfg(feature = "v8")]
pub type MapIteratorMovableLabel =
    __map_iterator<__tree_iterator<__value_type<u32, MovableLabel>, *mut TreeNodeMovableLabel>>;

#[cfg(feature = "v8")]
pub type MapIteratorNameMap = __map_iterator<__tree_iterator<__value_type<u32, NameMap>, *mut TreeNodeNameMap>>;

#[cfg(feature = "v8")]
pub type MapIteratorCompilationPriority =
    __map_iterator<__tree_iterator<__value_type<u32, CompilationPriority>, *mut TreeNodeCompilationPriority>>;

#[cfg(feature = "v8")]
pub type MapIteratorWireBytesRef =
    __map_iterator<__tree_iterator<__value_type<u32, WireBytesRef>, *mut TreeNodeWireBytesRef>>;

pub type MapIteratorBoolUsize =
    __map_iterator<__tree_iterator<__value_type<usize, bool>, *mut TreeNodeBoolUsizeValueType>>;

pub type MapIteratorI32Usize = __map_iterator<__tree_iterator<__value_type<usize, i32>, *mut TreeNodeI32Usize>>;

#[cfg(feature = "redline")]
pub type MapIteratorSignatureInfo =
    __map_iterator<__tree_iterator<__value_type<usize, SignatureInfo>, *mut TreeNodeSignatureInfo>>;

#[cfg(feature = "v8")]
pub type MapIteratorAllocationNode = __map_iterator<
    __tree_iterator<ValueTypeAllocationNode, *mut __tree_node<ValueTypeAllocationNode, PairUsizeConstAllocationNode>>,
>;

#[cfg(feature = "v8")]
pub type MapIteratorWasmCodeUniquePtr =
    __map_iterator<__tree_iterator<ValueTypeWasmCode, *mut __tree_node<ValueTypeWasmCode, PairUsizeConstWasmCode>>>;

pub type MapIteratorUsizeVector =
    __map_iterator<__tree_iterator<ValueTypeUsize, *mut __tree_node<ValueTypeUsize, PairUsizeConstUsize>>>;

pub type MapIteratorU32Usize =
    __map_iterator<__tree_iterator<__value_type<usize, u32>, *mut TreeNodeU32UsizeValueType>>;

pub type MapIteratorUsizeUsize = __map_iterator<__tree_iterator<__value_type<usize, usize>, *mut TreeNodeUsizeUsize>>;

#[cfg(feature = "v8")]
pub type MapIteratorRangeStack =
    __map_iterator<__tree_iterator<__value_type<usize, RangeStack>, *mut TreeNodeRangeStack>>;

#[cfg(feature = "v8")]
pub type MapIteratorCodeEntryMapInfo =
    __map_iterator<__tree_iterator<__value_type<usize, CodeEntryMapInfo>, *mut TreeNodeCodeEntryMapInfo>>;

#[cfg(feature = "v8")]
pub type MapIteratorJitAllocation =
    __map_iterator<__tree_iterator<__value_type<usize, JitAllocation>, *mut TreeNodeJitAllocation>>;

#[cfg(feature = "v8")]
pub type MapIteratorJitPage = __map_iterator<__tree_iterator<__value_type<usize, *mut JitPage>, *mut TreeNodeJitPage>>;

pub type MapIteratorWasmCodePointer =
    __map_iterator<__tree_iterator<__value_type<usize, WasmCodePointer>, *mut TreeNodeWasmCodePointer>>;

#[cfg(feature = "v8")]
pub type MapIteratorFloat64Constant =
    __map_iterator<__tree_iterator<__value_type<usize, *mut Float64Constant>, *mut TreeNodeFloat64Constant>>;

#[cfg(feature = "v8")]
pub type MapIteratorHeapConstantUsize =
    __map_iterator<__tree_iterator<__value_type<usize, *mut HeapConstant>, *mut TreeNodeHeapConstantUsize>>;

#[cfg(feature = "v8")]
pub type MapIteratorHoleyFloat64Constant =
    __map_iterator<__tree_iterator<__value_type<usize, *mut HoleyFloat64Constant>, *mut TreeNodeHoleyFloat64Constant>>;

#[cfg(feature = "v8")]
pub type MapIteratorWasmCodePtr =
    __map_iterator<__tree_iterator<__value_type<usize, *mut WasmCode>, *mut TreeNodeWasmCode>>;

#[cfg(feature = "unittests")]
pub type MapIteratorStringBasicStringCrashKeyId =
    __map_iterator<__tree_iterator<__value_type<CrashKeyId, string>, *mut TreeNodeStringBasicStringCrashKeyId>>;

#[cfg(feature = "shell")]
pub type MapIteratorFunction =
    __map_iterator<__tree_iterator<ValueTypeFunction, *mut __tree_node<ValueTypeFunction, PairIsolateConstFunction>>>;

#[cfg(feature = "v8")]
pub type MapIteratorHeadAndTailIsolate =
    __map_iterator<__tree_iterator<__value_type<*mut isolate::Isolate, HeadAndTail>, *mut TreeNodeHeadAndTailIsolate>>;

#[cfg(feature = "v8")]
pub type MapIteratorI32Vector =
    __map_iterator<__tree_iterator<ValueTypeI32Vector, *mut __tree_node<ValueTypeI32Vector, PairLabelConst>>>;

#[cfg(feature = "unittests")]
pub type MapIteratorI32MachineRepresentation =
    __map_iterator<__tree_iterator<__value_type<MachineRepresentation, i32>, *mut TreeNodeI32MachineRepresentation>>;

#[cfg(feature = "unittests")]
pub type MapIteratorAllocatedOperandVector = __map_iterator<
    __tree_iterator<
        ValueTypeAllocatedOperand,
        *mut __tree_node<ValueTypeAllocatedOperand, PairMachineRepresentationConstAllocatedOperand>,
    >,
>;

#[cfg(feature = "unittests")]
pub type MapIteratorConstantOperand = __map_iterator<
    __tree_iterator<
        ValueTypeConstantOperand,
        *mut __tree_node<ValueTypeConstantOperand, PairMachineRepresentationConstConstantOperand>,
    >,
>;

#[cfg(feature = "v8")]
pub type MapIteratorRootConstant =
    __map_iterator<__tree_iterator<__value_type<RootIndex, *mut RootConstant>, *mut TreeNodeRootConstant>>;

#[cfg(feature = "v8")]
pub type MapIteratorU32Smi = __map_iterator<__tree_iterator<__value_type<TaggedSmi, u32>, *mut TreeNodeU32Smi>>;

#[cfg(feature = "v8")]
pub type MapIteratorUsizeZone = __map_iterator<__tree_iterator<__value_type<*mut Zone, usize>, *mut TreeNodeUsizeZone>>;

#[cfg(feature = "v8")]
pub type MapIteratorAstNodeSourceRanges = __map_iterator<
    __tree_iterator<__value_type<*mut ZoneObject, *mut AstNodeSourceRanges>, *mut TreeNodeAstNodeSourceRanges>,
>;

#[cfg(feature = "v8")]
pub type MapIteratorMigrateMovesDummy =
    __map_iterator<__tree_iterator<__value_type<MoveKey, MigrateMovesDummy>, *mut TreeNodeMigrateMovesDummy>>;

#[cfg(feature = "v8")]
pub type MapIteratorUsizeMoveKey =
    __map_iterator<__tree_iterator<__value_type<MoveKey, usize>, *mut TreeNodeUsizeMoveKey>>;

#[cfg(feature = "v8")]
pub type MapIteratorNodeVector =
    __map_iterator<__tree_iterator<ValueTypeNode, *mut __tree_node<ValueTypeNode, PairCodeAssemblerVariableImplConst>>>;

#[cfg(feature = "v8")]
pub type MapIteratorNodeCodeAssemblerVariableImpl = __map_iterator<
    __tree_iterator<
        __value_type<*mut CodeAssemblerVariableImpl, *mut Node>,
        *mut TreeNodeNodeCodeAssemblerVariableImpl,
    >,
>;

#[cfg(feature = "v8")]
pub type MapIteratorHeapConstantHeapObjectRef = __map_iterator<
    __tree_iterator<__value_type<HeapObjectRef, *mut HeapConstant>, *mut TreeNodeHeapConstantHeapObjectRef>,
>;

#[cfg(feature = "v8")]
pub type MapIteratorTrustedConstant =
    __map_iterator<__tree_iterator<__value_type<HeapObjectRef, *mut TrustedConstant>, *mut TreeNodeTrustedConstant>>;

#[cfg(feature = "v8")]
pub type MapIteratorUsePosition =
    __map_iterator<__tree_iterator<__value_type<*mut InstructionOperand, *mut UsePosition>, *mut TreeNodeUsePosition>>;

#[cfg(feature = "v8")]
pub type MapIteratorI32InstructionOperand =
    __map_iterator<__tree_iterator<__value_type<InstructionOperand, i32>, *mut TreeNodeI32InstructionOperand>>;

#[cfg(feature = "unittests")]
pub type MapIteratorMachineRepresentation = __map_iterator<
    __tree_iterator<__value_type<InstructionOperand, MachineRepresentation>, *mut TreeNodeMachineRepresentation>,
>;

#[cfg(feature = "v8")]
pub type MapIteratorAssessment =
    __map_iterator<__tree_iterator<__value_type<InstructionOperand, *mut Assessment>, *mut TreeNodeAssessment>>;

#[cfg(feature = "v8")]
pub type MapIteratorNodeVector_2 =
    __map_iterator<__tree_iterator<__value_type<*mut Node, NodeVector>, *mut TreeNodeNodeVector>>;

#[cfg(feature = "v8")]
pub type MapIteratorFieldInfo =
    __map_iterator<__tree_iterator<__value_type<*mut Node, CsaLoadEliminationFieldInfo>, *mut TreeNodeFieldInfo>>;

#[cfg(feature = "v8")]
pub type MapIteratorFieldInfo_2 =
    __map_iterator<__tree_iterator<__value_type<*mut Node, LoadEliminationFieldInfo>, *mut TreeNodeFieldInfo_2>>;

#[cfg(feature = "v8")]
pub type MapIteratorFieldOrElementValue =
    __map_iterator<__tree_iterator<__value_type<*mut Node, FieldOrElementValue>, *mut TreeNodeFieldOrElementValue>>;

#[cfg(feature = "v8")]
pub type MapIteratorBlockAssessments =
    __map_iterator<__tree_iterator<__value_type<RpoNumber, *mut BlockAssessments>, *mut TreeNodeBlockAssessments>>;

#[cfg(feature = "v8")]
pub type MapIteratorDelayedAssessments =
    __map_iterator<__tree_iterator<__value_type<RpoNumber, *mut DelayedAssessments>, *mut TreeNodeDelayedAssessments>>;

#[cfg(feature = "v8")]
pub type MapIteratorChooseOneOfTwoPredecessorStatesDummy = __map_iterator<
    __tree_iterator<
        __value_type<*mut TopLevelLiveRange, ChooseOneOfTwoPredecessorStatesDummy>,
        *mut TreeNodeChooseOneOfTwoPredecessorStatesDummy,
    >,
>;

#[cfg(feature = "v8")]
pub type MapIteratorComputeStateFromManyPredecessorsVote = __map_iterator<
    __tree_iterator<
        __value_type<*mut TopLevelLiveRange, ComputeStateFromManyPredecessorsVote>,
        *mut TreeNodeComputeStateFromManyPredecessorsVote,
    >,
>;

#[cfg(feature = "v8")]
pub type MapIteratorI32TopLevelLiveRange =
    __map_iterator<__tree_iterator<__value_type<*mut TopLevelLiveRange, i32>, *mut TreeNodeI32TopLevelLiveRange>>;

#[cfg(feature = "v8")]
pub type MapIteratorAllocatedOperandPtr = __map_iterator<
    __tree_iterator<__value_type<*mut TopLevelLiveRange, *mut AllocatedOperand>, *mut TreeNodeAllocatedOperand>,
>;

#[cfg(feature = "v8")]
pub type MapIteratorNodeVariable =
    __map_iterator<__tree_iterator<__value_type<Variable, *mut Node>, *mut TreeNodeNodeVariable>>;

#[cfg(feature = "unittests")]
pub type MapIteratorInterpreterStateKey = __map_iterator<
    __tree_iterator<__value_type<InterpreterStateKey, InterpreterStateKey>, *mut TreeNodeInterpreterStateKey>,
>;

#[cfg(feature = "v8")]
pub type MapIteratorUsizeOpIndex =
    __map_iterator<__tree_iterator<__value_type<OpIndex, usize>, *mut TreeNodeUsizeOpIndex>>;

#[cfg(feature = "v8")]
pub type MapIteratorOpIndexMap =
    __map_iterator<__tree_iterator<ValueTypeOpIndex, *mut __tree_node<ValueTypeOpIndex, PairOpIndexConst>>>;

#[cfg(feature = "v8")]
pub type MapIteratorOpIndex = __map_iterator<__tree_iterator<__value_type<OpIndex, OpIndex>, *mut TreeNodeOpIndex>>;

#[cfg(feature = "v8")]
pub type MapIteratorBoundsCheckInfo =
    __map_iterator<__tree_iterator<__value_type<*mut ValueNode, BoundsCheckInfo>, *mut TreeNodeBoundsCheckInfo>>;

#[cfg(feature = "v8")]
pub type MapIteratorNodeUse = __map_iterator<
    __tree_iterator<__value_type<*mut ValueNode, LiveRangeAndNextUseProcessorNodeUse>, *mut TreeNodeNodeUse>,
>;

#[cfg(feature = "v8")]
pub type MapIteratorRange = __map_iterator<__tree_iterator<__value_type<*mut ValueNode, Range>, *mut TreeNodeRange>>;

#[cfg(feature = "torque_base")]
pub type MapIteratorInstanceTypeTreeInstanceTypeTree = __map_iterator<
    __tree_iterator<
        ValueTypeInstanceTypeTreeInstanceTypeTree,
        *mut __tree_node<ValueTypeInstanceTypeTreeInstanceTypeTree, PairInstanceTypeTree>,
    >,
>;

#[cfg(feature = "torque_base")]
pub type MapIteratorStringBasicStringDefinitionLocation = __map_iterator<
    __tree_iterator<__value_type<DefinitionLocation, string>, *mut TreeNodeStringBasicStringDefinitionLocation>,
>;

#[cfg(feature = "torque_base")]
pub type MapIteratorSourcePositionPair =
    __map_iterator<__tree_iterator<__value_type<SourceId, VectorSourcePosition>, *mut TreeNodeSourcePositionPair>>;

#[cfg(feature = "torque_base")]
pub type MapIteratorPublishDiagnosticsNotification = __map_iterator<
    __tree_iterator<
        __value_type<SourceId, PublishDiagnosticsNotification>,
        *mut TreeNodePublishDiagnosticsNotification,
    >,
>;

#[cfg(feature = "v8")]
pub type MapIteratorNativeModule = __map_iterator<
    __tree_iterator<ValueTypeNativeModule, *mut __tree_node<ValueTypeNativeModule, PairNativeModuleCacheKeyConst>>,
>;

#[cfg(feature = "testing")]
pub type MapIteratorI32Map =
    __map_iterator<__tree_iterator<__value_type<WasmOpcode, MapU32I32Allocator>, *mut TreeNodeI32Map>>;

#[cfg(feature = "v8")]
pub type MapIteratorDisassemblyCollectorImpl = __map_iterator<
    __tree_iterator<
        ValueTypeDisassemblyCollectorImpl,
        *mut __tree_node<ValueTypeDisassemblyCollectorImpl, PairString16ConstDisassemblyCollectorImpl>,
    >,
>;

#[cfg(feature = "v8")]
pub type MapIteratorLocation =
    __map_iterator<__tree_iterator<ValueTypeLocation, *mut __tree_node<ValueTypeLocation, PairString16ConstLocation>>>;

#[cfg(feature = "v8")]
pub type MapIteratorBreakpointInfo =
    __map_iterator<__tree_iterator<__value_type<String16, BreakpointInfo>, *mut TreeNodeBreakpointInfo>>;

#[cfg(feature = "v8")]
pub type MapIteratorHeadAndTailVoid =
    __map_iterator<__tree_iterator<__value_type<*mut rt::c_void, HeadAndTail>, *mut TreeNodeHeadAndTailVoid>>;

impl<T: Copy, U: Copy, V: Copy> __map_iterator<__tree_iterator<__value_type<T, U>, *mut V>> {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i: __tree_iterator::new() } }

    #[inline]
    pub unsafe fn from___value_type(__i: __tree_iterator<__value_type<T, U>, *mut V>) -> Self { Self { __i } }

    #[inline]
    pub unsafe fn deref(this: *const Self) -> *mut pair<T, U>
    where
        V: GetValue<pair<T, U>>,
    {
        __tree_iterator::<__value_type<T, U>, *mut V>::deref(&raw const (*this).__i)
    }

    #[inline]
    pub unsafe fn arrow(this: *const Self) -> *mut pair<T, U>
    where
        V: GetValue<pair<T, U>>,
    {
        pointer_traits::<*mut pair<T, U>>::pointer_to(__tree_iterator::<__value_type<T, U>, *mut V>::deref(
            &raw const (*this).__i,
        ))
    }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        __tree_iterator::inc(&raw mut (*this).__i);
        this
    }

    #[inline]
    pub unsafe fn post_inc(this: *mut Self, p1: i32) -> Self {
        let t = *this;
        Self::inc(this);
        t
    }

    #[inline]
    pub unsafe fn dec(this: *mut Self) -> *mut Self {
        __tree_iterator::dec(&raw mut (*this).__i);
        this
    }
}

impl<T: Copy>
    __map_iterator<__tree_iterator<__value_type<usize, T>, *mut __tree_node<__value_type<usize, T>, pair<usize, T>>>>
{
    #[inline]
    pub unsafe fn post_dec(this: *mut Self, p1: i32) -> Self {
        let t = *this;
        Self::dec(this);
        t
    }
}

#[inline]
pub unsafe fn eq<T: Copy, U: Copy, V: Copy>(
    __x: __map_iterator<__tree_iterator<__value_type<T, U>, *mut V>>,
    __y: __map_iterator<__tree_iterator<__value_type<T, U>, *mut V>>,
) -> bool {
    tree::eq(__x.__i, __y.__i)
}

#[inline]
pub unsafe fn ne<T: Copy, U: Copy, V: Copy>(
    __x: __map_iterator<__tree_iterator<__value_type<T, U>, *mut V>>,
    __y: __map_iterator<__tree_iterator<__value_type<T, U>, *mut V>>,
) -> bool {
    tree::ne(__x.__i, __y.__i)
}

impl<T: Copy, U: Copy, V: Copy> small_map::New for __map_iterator<__tree_iterator<__value_type<T, U>, *mut V>> {
    #[inline(always)]
    unsafe fn new() -> Self { __map_iterator::<__tree_iterator<__value_type<T, U>, *mut V>>::new() }
}

impl<T: Copy, U: Copy, V: Copy> utility::New<__tree_iterator<__value_type<T, U>, *mut V>>
    for __map_iterator<__tree_iterator<__value_type<T, U>, *mut V>>
{
    #[inline(always)]
    unsafe fn new(__i: __tree_iterator<__value_type<T, U>, *mut V>) -> Self {
        __map_iterator::<__tree_iterator<__value_type<T, U>, *mut V>>::from___value_type(__i)
    }
}

impl<T: Copy, U: Copy, V: Copy> Deref<*mut pair<T, U>> for __map_iterator<__tree_iterator<__value_type<T, U>, *mut V>>
where
    V: GetValue<pair<T, U>>,
{
    #[inline(always)]
    unsafe fn deref(this: *const Self) -> *mut pair<T, U> {
        __map_iterator::<__tree_iterator<__value_type<T, U>, *mut V>>::deref(this)
    }
}

impl<T: Copy, U: Copy, V: Copy> Arrow<*mut pair<T, U>> for __map_iterator<__tree_iterator<__value_type<T, U>, *mut V>>
where
    V: GetValue<pair<T, U>>,
{
    #[inline(always)]
    unsafe fn arrow(this: *const Self) -> *mut pair<T, U> {
        __map_iterator::<__tree_iterator<__value_type<T, U>, *mut V>>::arrow(this)
    }
}

impl<T: Copy, U: Copy, V: Copy> Inc_2 for __map_iterator<__tree_iterator<__value_type<T, U>, *mut V>> {
    #[inline(always)]
    unsafe fn inc(this: *mut Self) -> *mut Self {
        __map_iterator::<__tree_iterator<__value_type<T, U>, *mut V>>::inc(this)
    }
}

rt::forward!(MapIteratorI32I32 as Dec: dec(this: *mut Self) -> *mut Self = Self::dec);
rt::forward!(MapIteratorU32U32 as Dec: dec(this: *mut Self) -> *mut Self = Self::dec);

impl<T: Copy> Dec
    for __map_iterator<
        __tree_iterator<__value_type<usize, T>, *mut __tree_node<__value_type<usize, T>, pair<usize, T>>>,
    >
{
    #[inline(always)]
    unsafe fn dec(this: *mut Self) -> *mut Self {
        __map_iterator::<
            __tree_iterator<__value_type<usize, T>, *mut __tree_node<__value_type<usize, T>, pair<usize, T>>>,
        >::dec(this)
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(MapIteratorSymbol as Dec: dec(this: *mut Self) -> *mut Self = Self::dec_string);

impl<T: Copy, U: Copy, V: Copy> EqString<__tree_iterator<__value_type<T, U>, *mut V>>
    for __map_iterator<__tree_iterator<__value_type<T, U>, *mut V>>
{
    #[inline(always)]
    unsafe fn eq(__x: Self, __y: Self) -> bool { eq::<T, U, V>(__x, __y) }
}

impl<T: Copy, U: Copy, V: Copy> NeWithValue<__tree_iterator<__value_type<T, U>, *mut V>>
    for __map_iterator<__tree_iterator<__value_type<T, U>, *mut V>>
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
    __map_const_iterator<__tree_const_iterator<__value_type<string, string>, *mut TreeNodeStringConst>>;

#[cfg(feature = "v8")]
pub type MapConstIteratorPageMemoryRegion = __map_const_iterator<
    __tree_const_iterator<__value_type<*const u8, *mut PageMemoryRegion>, *mut TreeNodePageMemoryRegion>,
>;

#[cfg(feature = "v8")]
pub type MapConstIteratorSourceTextModuleDescriptorEntry = __map_const_iterator<
    __tree_const_iterator<
        __value_type<*const AstRawString, *const SourceTextModuleDescriptorEntry>,
        *mut TreeNodeSourceTextModuleDescriptorEntry,
    >,
>;

#[cfg(feature = "v8")]
pub type MapConstIteratorSourceTextModuleDescriptorEntry_2 = __map_const_iterator<
    __tree_const_iterator<
        __value_type<*const AstRawString, *mut SourceTextModuleDescriptorEntry>,
        *mut TreeNodeSourceTextModuleDescriptorEntry_2,
    >,
>;

#[cfg(feature = "cctest")]
pub type MapConstIteratorCodeEventEntry = __map_const_iterator<
    __tree_const_iterator<__value_type<*const rt::c_void, CodeEventEntry>, *mut TreeNodeCodeEventEntry>,
>;

#[cfg(feature = "testing")]
pub type MapConstIteratorMockObjectState = __map_const_iterator<
    __tree_const_iterator<__value_type<*const rt::c_void, MockObjectState>, *mut TreeNodeMockObjectState>,
>;

#[cfg(feature = "v8")]
pub type MapConstIteratorStackSegment =
    __map_const_iterator<__tree_const_iterator<__value_type<i32, StackSegment>, *mut TreeNodeStackSegment>>;

pub type MapConstIteratorI32I32 =
    __map_const_iterator<__tree_const_iterator<__value_type<i32, i32>, *mut TreeNodeI32I32ValueType>>;

pub type MapConstIteratorU32I32 =
    __map_const_iterator<__tree_const_iterator<__value_type<i32, u32>, *mut TreeNodeU32I32>>;

#[cfg(feature = "v8")]
pub type MapConstIteratorCaseClause =
    __map_const_iterator<__tree_const_iterator<__value_type<i32, *mut CaseClause>, *mut TreeNodeCaseClause>>;

#[cfg(feature = "unittests")]
pub type MapConstIteratorConstant =
    __map_const_iterator<__tree_const_iterator<__value_type<i32, Constant>, *mut TreeNodeConstant>>;

#[cfg(feature = "v8")]
pub type MapConstIteratorInductionVariable = __map_const_iterator<
    __tree_const_iterator<__value_type<i32, *mut InductionVariable>, *mut TreeNodeInductionVariable>,
>;

#[cfg(feature = "v8")]
pub type MapConstIteratorProtocolPromiseHandler = __map_const_iterator<
    __tree_const_iterator<
        ValueTypeProtocolPromiseHandler,
        *mut __tree_node<ValueTypeProtocolPromiseHandler, PairIsizeConst>,
    >,
>;

#[cfg(feature = "shell")]
pub type MapConstIteratorContext =
    __map_const_iterator<__tree_const_iterator<ValueTypeContext, *mut __tree_node<ValueTypeContext, PairWorkerConst>>>;

#[cfg(feature = "cctest")]
pub type MapConstIteratorCcTest =
    __map_const_iterator<__tree_const_iterator<__value_type<string, *mut CcTest>, *mut TreeNodeCcTest>>;

#[cfg(feature = "unittests")]
pub type MapConstIteratorValue =
    __map_const_iterator<__tree_const_iterator<__value_type<string, Value>, *mut TreeNodeValue>>;

#[cfg(feature = "benchmarks")]
pub type MapConstIteratorCounter =
    __map_const_iterator<__tree_const_iterator<__value_type<string, Counter>, *mut TreeNodeCounter>>;

#[cfg(feature = "torque_base")]
pub type MapConstIteratorJsonObject =
    __map_const_iterator<__tree_const_iterator<__value_type<string, *const JsonObject>, *mut TreeNodeJsonObject>>;

pub type MapConstIteratorStringMap =
    __map_const_iterator<__tree_const_iterator<__value_type<string, MapUsizeString>, *mut TreeNodeStringMapUsize>>;

pub type MapConstIteratorUsizeString =
    __map_const_iterator<__tree_const_iterator<__value_type<string, usize>, *mut TreeNodeUsizeString>>;

#[cfg(feature = "v8")]
pub type MapConstIteratorOrderedStats =
    __map_const_iterator<__tree_const_iterator<__value_type<string, OrderedStats>, *mut TreeNodeOrderedStats>>;

#[cfg(feature = "v8")]
pub type MapConstIteratorPhaseStats =
    __map_const_iterator<__tree_const_iterator<__value_type<string, PhaseStats>, *mut TreeNodePhaseStats>>;

#[cfg(feature = "cctest")]
pub type MapConstIteratorSymbolInfo =
    __map_const_iterator<__tree_const_iterator<__value_type<string, SymbolInfo>, *mut TreeNodeSymbolInfo>>;

#[cfg(feature = "unittests")]
pub type MapConstIteratorCapturedOperation = __map_const_iterator<
    __tree_const_iterator<__value_type<string, CapturedOperation>, *mut TreeNodeCapturedOperation>,
>;

#[cfg(feature = "torque_base")]
pub type MapConstIteratorLocalValue =
    __map_const_iterator<__tree_const_iterator<__value_type<string, LocalValue>, *mut TreeNodeLocalValue>>;

#[cfg(feature = "torque_base")]
pub type MapConstIteratorVisitResult =
    __map_const_iterator<__tree_const_iterator<__value_type<string, VisitResult>, *mut TreeNodeVisitResult>>;

#[cfg(feature = "torque_base")]
pub type MapConstIteratorJsonValue =
    __map_const_iterator<__tree_const_iterator<__value_type<string, JsonValue>, *mut TreeNodeJsonValue>>;

#[cfg(feature = "unittests")]
pub type MapConstIteratorCanonicalTypeIndex = __map_const_iterator<
    __tree_const_iterator<__value_type<string, CanonicalTypeIndex>, *mut TreeNodeCanonicalTypeIndex>,
>;

#[cfg(feature = "v8")]
pub type MapConstIteratorI32SlotKind =
    __map_const_iterator<__tree_const_iterator<ValueTypeI32, *mut __tree_node<ValueTypeI32, PairSlotKindConst>>>;

pub type MapConstIteratorU8 = __map_const_iterator<__tree_const_iterator<__value_type<u8, u8>, *mut TreeNodeU8>>;

pub type MapConstIteratorI32U32 =
    __map_const_iterator<__tree_const_iterator<__value_type<u32, i32>, *mut TreeNodeI32U32>>;

#[cfg(feature = "mksnapshot")]
pub type MapConstIteratorRootIndex = __map_const_iterator<
    __tree_const_iterator<ValueTypeRootIndex, *mut __tree_node<ValueTypeRootIndex, PairU32ConstRootIndex>>,
>;

pub type MapConstIteratorStringBasicString =
    __map_const_iterator<__tree_const_iterator<__value_type<u32, string>, *mut TreeNodeStringBasicStringU32>>;

pub type MapConstIteratorU32PairU8 =
    __map_const_iterator<__tree_const_iterator<__value_type<u32, VectorU32PairU8>, *mut TreeNodeU32PairU8>>;

#[cfg(feature = "v8")]
pub type MapConstIteratorU32PairCallTargetVector = __map_const_iterator<
    __tree_const_iterator<__value_type<u32, VectorU32PairCallTargetVector>, *mut TreeNodeU32PairCallTargetVector>,
>;

pub type MapConstIteratorI8 =
    __map_const_iterator<__tree_const_iterator<__value_type<u32, VectorI8UniqueArray>, *mut TreeNodeI8UniqueArray>>;

pub type MapConstIteratorU32U32 =
    __map_const_iterator<__tree_const_iterator<__value_type<u32, u32>, *mut TreeNodeU32U32>>;

#[cfg(feature = "v8")]
pub type MapConstIteratorCompilationPriority = __map_const_iterator<
    __tree_const_iterator<__value_type<u32, CompilationPriority>, *mut TreeNodeCompilationPriority>,
>;

#[cfg(feature = "v8")]
pub type MapConstIteratorWasmCodeUniquePtr = __map_const_iterator<
    __tree_const_iterator<ValueTypeWasmCode, *mut __tree_node<ValueTypeWasmCode, PairUsizeConstWasmCode>>,
>;

pub type MapConstIteratorUsizeUsize =
    __map_const_iterator<__tree_const_iterator<__value_type<usize, usize>, *mut TreeNodeUsizeUsize>>;

#[cfg(feature = "v8")]
pub type MapConstIteratorRangeStack =
    __map_const_iterator<__tree_const_iterator<__value_type<usize, RangeStack>, *mut TreeNodeRangeStack>>;

#[cfg(feature = "v8")]
pub type MapConstIteratorCodeEntryMapInfo =
    __map_const_iterator<__tree_const_iterator<__value_type<usize, CodeEntryMapInfo>, *mut TreeNodeCodeEntryMapInfo>>;

#[cfg(feature = "v8")]
pub type MapConstIteratorJitAllocation =
    __map_const_iterator<__tree_const_iterator<__value_type<usize, JitAllocation>, *mut TreeNodeJitAllocation>>;

#[cfg(feature = "v8")]
pub type MapConstIteratorJitPage =
    __map_const_iterator<__tree_const_iterator<__value_type<usize, *mut JitPage>, *mut TreeNodeJitPage>>;

#[cfg(feature = "v8")]
pub type MapConstIteratorWasmCodePtr =
    __map_const_iterator<__tree_const_iterator<__value_type<usize, *mut WasmCode>, *mut TreeNodeWasmCode>>;

#[cfg(feature = "unittests")]
pub type MapConstIteratorI32UseCounterFeature = __map_const_iterator<
    __tree_const_iterator<__value_type<UseCounterFeature, i32>, *mut TreeNodeI32UseCounterFeature>,
>;

#[cfg(feature = "unittests")]
pub type MapConstIteratorI32MachineRepresentation = __map_const_iterator<
    __tree_const_iterator<__value_type<MachineRepresentation, i32>, *mut TreeNodeI32MachineRepresentation>,
>;

#[cfg(feature = "v8")]
pub type MapConstIteratorI32InstructionOperand = __map_const_iterator<
    __tree_const_iterator<__value_type<InstructionOperand, i32>, *mut TreeNodeI32InstructionOperand>,
>;

#[cfg(feature = "v8")]
pub type MapConstIteratorAssessment = __map_const_iterator<
    __tree_const_iterator<__value_type<InstructionOperand, *mut Assessment>, *mut TreeNodeAssessment>,
>;

#[cfg(feature = "v8")]
pub type MapConstIteratorFieldInfo = __map_const_iterator<
    __tree_const_iterator<__value_type<*mut Node, CsaLoadEliminationFieldInfo>, *mut TreeNodeFieldInfo>,
>;

#[cfg(feature = "v8")]
pub type MapConstIteratorFieldInfo_2 = __map_const_iterator<
    __tree_const_iterator<__value_type<*mut Node, LoadEliminationFieldInfo>, *mut TreeNodeFieldInfo_2>,
>;

#[cfg(feature = "v8")]
pub type MapConstIteratorFieldOrElementValue = __map_const_iterator<
    __tree_const_iterator<__value_type<*mut Node, FieldOrElementValue>, *mut TreeNodeFieldOrElementValue>,
>;

#[cfg(feature = "v8")]
pub type MapConstIteratorI32TopLevelLiveRange = __map_const_iterator<
    __tree_const_iterator<__value_type<*mut TopLevelLiveRange, i32>, *mut TreeNodeI32TopLevelLiveRange>,
>;

#[cfg(feature = "v8")]
pub type MapConstIteratorNode =
    __map_const_iterator<__tree_const_iterator<__value_type<Variable, *mut Node>, *mut TreeNodeNodeVariable>>;

#[cfg(feature = "unittests")]
pub type MapConstIteratorInterpreterStateKey = __map_const_iterator<
    __tree_const_iterator<__value_type<InterpreterStateKey, InterpreterStateKey>, *mut TreeNodeInterpreterStateKey>,
>;

#[cfg(feature = "v8")]
pub type MapConstIteratorOpIndex =
    __map_const_iterator<__tree_const_iterator<__value_type<OpIndex, OpIndex>, *mut TreeNodeOpIndex>>;

impl<T: Copy, U: Copy, V: Copy> __map_const_iterator<__tree_const_iterator<__value_type<T, U>, *mut V>> {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i: __tree_const_iterator::new() } }

    #[inline]
    pub unsafe fn from___value_type(__i: __tree_const_iterator<__value_type<T, U>, *mut V>) -> Self { Self { __i } }

    #[inline]
    pub unsafe fn from___value_type_tree_iterator(
        __i: __map_iterator<__tree_iterator<__value_type<T, U>, *mut V>>,
    ) -> Self {
        Self { __i: __tree_const_iterator::from___tree_iterator(__i.__i) }
    }

    #[inline]
    pub unsafe fn deref(this: *const Self) -> *const pair<T, U>
    where
        V: GetValue<pair<T, U>>,
    {
        __tree_const_iterator::<__value_type<T, U>, *mut V>::deref::<pair<T, U>>(&raw const (*this).__i)
    }

    #[inline]
    pub unsafe fn arrow(this: *const Self) -> *const pair<T, U>
    where
        V: GetValue<pair<T, U>>,
    {
        pointer_traits::<*const pair<T, U>>::pointer_to(__tree_const_iterator::<__value_type<T, U>, *mut V>::deref::<
            pair<T, U>,
        >(&raw const (*this).__i))
    }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        __tree_const_iterator::inc(&raw mut (*this).__i);
        this
    }

    #[inline]
    pub unsafe fn post_inc(this: *mut Self, p1: i32) -> Self {
        let t = *this;
        Self::inc(this);
        t
    }

    #[inline]
    pub unsafe fn dec(this: *mut Self) -> *mut Self {
        __tree_const_iterator::dec(&raw mut (*this).__i);
        this
    }

    #[inline]
    pub unsafe fn post_dec(this: *mut Self, p1: i32) -> Self {
        let t = *this;
        Self::dec(this);
        t
    }
}

#[inline]
pub unsafe fn eq_tree_const_iterator<T: Copy, U: Copy, V: Copy>(
    __x: __map_const_iterator<__tree_const_iterator<__value_type<T, U>, *mut V>>,
    __y: __map_const_iterator<__tree_const_iterator<__value_type<T, U>, *mut V>>,
) -> bool {
    tree::eq_tree_const_iterator(__x.__i, __y.__i)
}

#[inline]
pub unsafe fn ne_tree_const_iterator<T: Copy, U: Copy, V: Copy>(
    __x: __map_const_iterator<__tree_const_iterator<__value_type<T, U>, *mut V>>,
    __y: __map_const_iterator<__tree_const_iterator<__value_type<T, U>, *mut V>>,
) -> bool {
    tree::ne_tree_const_iterator(__x.__i, __y.__i)
}

impl<T: Copy, U: Copy, V: Copy> v8_maybe::New
    for __map_const_iterator<__tree_const_iterator<__value_type<T, U>, *mut V>>
{
    #[inline(always)]
    unsafe fn new() -> Self { __map_const_iterator::<__tree_const_iterator<__value_type<T, U>, *mut V>>::new() }
}

impl<T: Copy, U: Copy, V: Copy> utility::New<__tree_const_iterator<__value_type<T, U>, *mut V>>
    for __map_const_iterator<__tree_const_iterator<__value_type<T, U>, *mut V>>
{
    #[inline(always)]
    unsafe fn new(__i: __tree_const_iterator<__value_type<T, U>, *mut V>) -> Self {
        __map_const_iterator::<__tree_const_iterator<__value_type<T, U>, *mut V>>::from___value_type(__i)
    }
}

impl<T: Copy, U: Copy, V: Copy> Arrow<*const pair<T, U>>
    for __map_const_iterator<__tree_const_iterator<__value_type<T, U>, *mut V>>
where
    V: GetValue<pair<T, U>>,
{
    #[inline(always)]
    unsafe fn arrow(this: *const Self) -> *const pair<T, U> {
        __map_const_iterator::<__tree_const_iterator<__value_type<T, U>, *mut V>>::arrow(this)
    }
}

impl<T: Copy, U: Copy, V: Copy> Inc for __map_const_iterator<__tree_const_iterator<__value_type<T, U>, *mut V>> {
    #[inline(always)]
    unsafe fn inc(this: *mut Self) -> *mut Self {
        __map_const_iterator::<__tree_const_iterator<__value_type<T, U>, *mut V>>::inc(this)
    }
}

impl<T: Copy, U: Copy, V: Copy> Dec for __map_const_iterator<__tree_const_iterator<__value_type<T, U>, *mut V>> {
    #[inline(always)]
    unsafe fn dec(this: *mut Self) -> *mut Self {
        __map_const_iterator::<__tree_const_iterator<__value_type<T, U>, *mut V>>::dec(this)
    }
}

impl<T: Copy, U: Copy, V: Copy> EqString<__tree_const_iterator<__value_type<T, U>, *mut V>>
    for __map_const_iterator<__tree_const_iterator<__value_type<T, U>, *mut V>>
{
    #[inline(always)]
    unsafe fn eq(__x: Self, __y: Self) -> bool { eq_tree_const_iterator::<T, U, V>(__x, __y) }
}

impl<T: Copy, U: Copy, V: Copy> NeWithValue<__tree_const_iterator<__value_type<T, U>, *mut V>>
    for __map_const_iterator<__tree_const_iterator<__value_type<T, U>, *mut V>>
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
    *mut WrapperTypeInfo,
    Global<ObjectTemplate>,
    less<*mut WrapperTypeInfo>,
    allocator<pair<*mut WrapperTypeInfo, Global<ObjectTemplate>>>,
>;

#[cfg(feature = "torque_base")]
pub type MapSymbolFn = map<
    Option<unsafe fn(*mut *const i8) -> bool>,
    Symbol,
    less<Option<unsafe fn(*mut *const i8) -> bool>>,
    allocator<pair<Option<unsafe fn(*mut *const i8) -> bool>, Symbol>>,
>;

pub type MapStringConst = map<string, string, LessVoid, allocator<pair<string, string>>>;

#[cfg(feature = "v8")]
pub type MapMeasureUnit = map<string, MeasureUnit, LessVoid, allocator<pair<string, MeasureUnit>>>;

#[cfg(feature = "v8")]
pub type MapPageMemoryRegion =
    map<*const u8, *mut PageMemoryRegion, less<*const u8>, allocator<pair<*const u8, *mut PageMemoryRegion>>>;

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
    *const AstRawString,
    *const SourceTextModuleDescriptorEntry,
    less<*const AstRawString>,
    TreeNodeSourceTextModuleDescriptorEntry,
>;

#[cfg(feature = "v8")]
pub type MapAstRawString = MapPairZoneAllocator<
    *const AstRawString,
    pair<*const AstRawString, ScannerLocation>,
    ImportAttributesKeyComparer,
    TreeNodeAstRawString,
>;

#[cfg(feature = "torque_base")]
pub type MapStringBasicStringExternMacro =
    map<*const ExternMacro, string, less<*const ExternMacro>, allocator<pair<*const ExternMacro, string>>>;

pub type MapU8Ptr = map<
    *mut *const rt::c_void,
    *mut u8,
    less<*mut *const rt::c_void>,
    allocator<pair<*mut *const rt::c_void, *mut u8>>,
>;

#[cfg(feature = "cctest")]
pub type MapCodeEventEntry =
    map<*const rt::c_void, CodeEventEntry, less<*const rt::c_void>, allocator<pair<*const rt::c_void, CodeEventEntry>>>;

#[cfg(feature = "testing")]
pub type MapMockObjectState = map<
    *const rt::c_void,
    MockObjectState,
    less<*const rt::c_void>,
    allocator<pair<*const rt::c_void, MockObjectState>>,
>;

#[cfg(feature = "v8")]
pub type MapU32F64 = MapPairZoneAllocator<f64, u32, less<f64>, TreeNodeU32F64>;

#[cfg(feature = "v8")]
pub type MapOsrScopeState = MapPairZoneAllocator<i32, OsrScopeState, less<i32>, TreeNodeOsrScopeState>;

#[cfg(feature = "benchmarks")]
pub type MapPerFamilyRunReports = map<i32, PerFamilyRunReports, less<i32>, allocator<pair<i32, PerFamilyRunReports>>>;

#[cfg(feature = "unittests")]
pub type MapInstruction = map<i32, *const Instruction, less<i32>, allocator<pair<i32, *const Instruction>>>;

#[cfg(feature = "testing")]
pub type MapDevToolsSession =
    map<i32, BasicPersistent<DevToolsSession, StrongPersistentPolicy>, less<i32>, AllocatorI32DevToolsSession>;

#[cfg(feature = "v8")]
pub type MapStackSegment = map<i32, StackSegment, less<i32>, allocator<pair<i32, StackSegment>>>;

pub type MapI32I32Allocator = map<i32, i32, less<i32>, allocator<pair<i32, i32>>>;

#[cfg(feature = "v8")]
pub type MapI32I32ZoneAllocator = MapPairZoneAllocator<i32, i32, less<i32>, TreeNodeI32I32ValueType>;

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
pub type MapCaseClause = map<i32, *mut CaseClause, less<i32>, allocator<pair<i32, *mut CaseClause>>>;

#[cfg(feature = "v8")]
pub type MapScript = map<i32, Handle<Script>, less<i32>, allocator<pair<i32, Handle<Script>>>>;

#[cfg(feature = "v8")]
pub type MapJumpInfo = map<i32, JumpInfo, less<i32>, allocator<pair<i32, JumpInfo>>>;

#[cfg(feature = "unittests")]
pub type MapMutablePage = map<i32, *mut MutablePage, less<i32>, allocator<pair<i32, *mut MutablePage>>>;

#[cfg(feature = "v8")]
pub type MapI32ZoneMap = MapPairZoneAllocator<i32, *mut ZoneMap<i32, *mut BasicBlock>, less<i32>, TreeNodeI32ZoneMap>;

#[cfg(feature = "v8")]
pub type MapBasicBlock = MapPairZoneAllocator<i32, *mut BasicBlock, less<i32>, TreeNodeBasicBlock>;

#[cfg(feature = "v8")]
pub type MapBytecodeGraphBuilderEnvironment =
    MapPairZoneAllocator<i32, *mut BytecodeGraphBuilderEnvironment, less<i32>, TreeNodeBytecodeGraphBuilderEnvironment>;

#[cfg(feature = "unittests")]
pub type MapConstant = map<i32, Constant, less<i32>, allocator<pair<i32, Constant>>>;

#[cfg(feature = "v8")]
pub type MapInductionVariable = MapPairZoneAllocator<i32, *mut InductionVariable, less<i32>, TreeNodeInductionVariable>;

#[cfg(feature = "v8")]
pub type MapNodePersistentMapI32 =
    MapPairZoneAllocator<i32, PersistentMap<*mut Node, FieldOrElementValue>, less<i32>, TreeNodeNodePersistentMapI32>;

#[cfg(feature = "v8")]
pub type MapPhiMapValue = MapPairZoneAllocator<i32, *mut PhiMapValue, less<i32>, TreeNodePhiMapValue>;

#[cfg(feature = "unittests")]
pub type MapBlock = map<i32, *mut Block, less<i32>, allocator<pair<i32, *mut Block>>>;

#[cfg(feature = "v8")]
pub type MapContextScopeInfo = MapPairZoneAllocator<i32, ContextScopeInfo, less<i32>, TreeNodeContextScopeInfo>;

#[cfg(feature = "v8")]
pub type MapInt32Constant = MapPairZoneAllocator<i32, *mut Int32Constant, less<i32>, TreeNodeInt32Constant>;

#[cfg(feature = "v8")]
pub type MapSmiConstant = MapPairZoneAllocator<i32, *mut SmiConstant, less<i32>, TreeNodeSmiConstant>;

#[cfg(feature = "v8")]
pub type MapTaggedIndexConstant =
    MapPairZoneAllocator<i32, *mut TaggedIndexConstant, less<i32>, TreeNodeTaggedIndexConstant>;

#[cfg(feature = "v8")]
pub type MapPerContextData = map<
    i32,
    V8ConsoleMessageStoragePerContextData,
    less<i32>,
    allocator<pair<i32, V8ConsoleMessageStoragePerContextData>>,
>;

#[cfg(feature = "v8")]
pub type MapV8InspectorSessionImpl =
    map<i32, *mut V8InspectorSessionImpl, less<i32>, allocator<pair<i32, *mut V8InspectorSessionImpl>>>;

#[cfg(feature = "v8")]
pub type MapProtocolPromiseHandler = map<
    isize,
    unique_ptr<ProtocolPromiseHandler, default_delete<ProtocolPromiseHandler>>,
    less<isize>,
    allocator<PairIsizeConst>,
>;

#[cfg(feature = "v8")]
pub type MapIntPtrConstant = MapPairZoneAllocator<isize, *mut IntPtrConstant, less<isize>, TreeNodeIntPtrConstant>;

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
pub type MapBranchCondition = MapPairZoneAllocator<
    pair<*mut Node, usize>,
    BranchCondition,
    less<pair<*mut Node, usize>>,
    TreeNodeBranchCondition,
>;

#[cfg(feature = "v8")]
pub type MapNodeWithType =
    MapPairZoneAllocator<pair<*mut Node, usize>, NodeWithType, less<pair<*mut Node, usize>>, TreeNodeNodeWithType>;

#[cfg(feature = "v8")]
pub type MapInstructionOperand = MapPairZoneAllocator<
    pair<*mut ParallelMove, InstructionOperand>,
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
pub type CcTestMapType = map<string, *mut CcTest, less<string>, allocator<pair<string, *mut CcTest>>>;

#[cfg(feature = "benchmarks")]
pub type MapCounterStat = map<string, CounterStat, less<string>, allocator<pair<string, CounterStat>>>;

#[cfg(feature = "unittests")]
pub type MapValueString = map<string, Value, less<string>, allocator<pair<string, Value>>>;

#[cfg(feature = "benchmarks")]
pub type UserCounters = map<string, Counter, less<string>, allocator<pair<string, Counter>>>;

#[cfg(feature = "torque_base")]
pub type MapJsonObject = map<string, *const JsonObject, less<string>, allocator<pair<string, *const JsonObject>>>;

#[cfg(feature = "torque_base")]
pub type MapAggregateType =
    map<string, *const AggregateType, less<string>, allocator<pair<string, *const AggregateType>>>;

#[cfg(feature = "torque_base")]
pub type MapClassType = map<string, *const ClassType, less<string>, allocator<pair<string, *const ClassType>>>;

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
    vector<*const ExternMacro, allocator<*const ExternMacro>>,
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
    map<string, *mut BitFieldStructDeclaration, less<string>, allocator<pair<string, *mut BitFieldStructDeclaration>>>;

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
    tuple<SlotKind, i32, *const rt::c_void>,
    i32,
    less<tuple<SlotKind, i32, *const rt::c_void>>,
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

pub type MapI8 = map<u32, VectorI8UniqueArray, less<u32>, allocator<pair<u32, VectorI8UniqueArray>>>;

pub type MapU32U32 = map<u32, u32, less<u32>, allocator<pair<u32, u32>>>;

#[cfg(feature = "v8")]
pub type MapInliningTree = MapPairZoneAllocator<u32, Vector<*mut InliningTree>, less<u32>, TreeNodeInliningTree>;

#[cfg(feature = "v8")]
pub type MapNodeObservation = MapPairZoneAllocator<u32, *mut NodeObservation, less<u32>, TreeNodeNodeObservation>;

#[cfg(feature = "v8")]
pub type MapNodePersistentMapU32 = MapPairZoneAllocator<
    u32,
    PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>,
    less<u32>,
    TreeNodeNodePersistentMapU32,
>;

#[cfg(feature = "v8")]
pub type MapUint32Constant = MapPairZoneAllocator<u32, *mut Uint32Constant, less<u32>, TreeNodeUint32Constant>;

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
pub type MapUsizePairUsize = map<usize, pair<usize, *mut NativeModule>, less<usize>, AllocatorUsize>;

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
pub type MapJitPage = map<usize, *mut JitPage, less<usize>, StlAllocator<pair<usize, *mut JitPage>>>;

pub type MapWasmCodePointer = map<usize, WasmCodePointer, less<usize>, allocator<pair<usize, WasmCodePointer>>>;

#[cfg(feature = "v8")]
pub type MapFloat64Constant = MapPairZoneAllocator<usize, *mut Float64Constant, less<usize>, TreeNodeFloat64Constant>;

#[cfg(feature = "v8")]
pub type MapHeapConstantUsize = MapPairZoneAllocator<usize, *mut HeapConstant, less<usize>, TreeNodeHeapConstantUsize>;

#[cfg(feature = "v8")]
pub type MapHoleyFloat64Constant =
    MapPairZoneAllocator<usize, *mut HoleyFloat64Constant, less<usize>, TreeNodeHoleyFloat64Constant>;

#[cfg(feature = "v8")]
pub type MapWasmCodePtr = map<usize, *mut WasmCode, less<usize>, allocator<pair<usize, *mut WasmCode>>>;

#[cfg(feature = "shell")]
pub type MapFunction =
    map<*mut Isolate, pair<Global<Function>, Global<Context>>, less<*mut Isolate>, allocator<PairIsolateConstFunction>>;

#[cfg(feature = "v8")]
pub type MapDefaultForegroundTaskRunner = map<
    *mut Isolate,
    shared_ptr<DefaultForegroundTaskRunner>,
    less<*mut Isolate>,
    allocator<pair<*mut Isolate, shared_ptr<DefaultForegroundTaskRunner>>>,
>;

#[cfg(feature = "v8")]
pub type WasmCompileControlsMap =
    map<*mut Isolate, WasmCompileControls, less<*mut Isolate>, allocator<pair<*mut Isolate, WasmCompileControls>>>;

#[cfg(feature = "unittests")]
pub type MapI32UseCounterFeature =
    map<UseCounterFeature, i32, less<UseCounterFeature>, allocator<pair<UseCounterFeature, i32>>>;

#[cfg(feature = "v8")]
pub type MapTree = MapPairZoneAllocator<ConstVector<u32>, *mut Tree, CharacterClassStringLess, TreeNodeTree>;

#[cfg(feature = "v8")]
pub type MapHeadAndTailIsolate = map<
    *mut isolate::Isolate,
    HeadAndTail,
    less<*mut isolate::Isolate>,
    allocator<pair<*mut isolate::Isolate, HeadAndTail>>,
>;

#[cfg(feature = "v8")]
pub type MapI32Vector = map<*mut Label, vector<i32, allocator<i32>>, less<*mut Label>, allocator<PairLabelConst>>;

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
pub type MapRootConstant = MapPairZoneAllocator<RootIndex, *mut RootConstant, less<RootIndex>, TreeNodeRootConstant>;

#[cfg(feature = "v8")]
pub type MapU32Smi = MapPairZoneAllocator<TaggedSmi, u32, less<TaggedSmi>, TreeNodeU32Smi>;

#[cfg(feature = "v8")]
pub type MapUsizeZone = map<*mut Zone, usize, less<*mut Zone>, allocator<pair<*mut Zone, usize>>>;

#[cfg(feature = "v8")]
pub type MapAstNodeSourceRanges =
    MapPairZoneAllocator<*mut ZoneObject, *mut AstNodeSourceRanges, less<*mut ZoneObject>, TreeNodeAstNodeSourceRanges>;

#[cfg(feature = "v8")]
pub type MapMigrateMovesDummy =
    MapPairZoneAllocator<MoveKey, MigrateMovesDummy, less<MoveKey>, TreeNodeMigrateMovesDummy>;

#[cfg(feature = "v8")]
pub type MapUsizeMoveKey = MapPairZoneAllocator<MoveKey, usize, less<MoveKey>, TreeNodeUsizeMoveKey>;

#[cfg(feature = "v8")]
pub type MapNodeBasicBlock =
    MapPairZoneAllocator<*mut BasicBlock, *mut Node, less<*mut BasicBlock>, TreeNodeNodeBasicBlock>;

#[cfg(feature = "v8")]
pub type MapNodeVector = map<
    *mut CodeAssemblerVariableImpl,
    vector<*mut Node, allocator<*mut Node>>,
    ImplComparator,
    allocator<PairCodeAssemblerVariableImplConst>,
>;

#[cfg(feature = "v8")]
pub type MapNodeCodeAssemblerVariableImpl = map<
    *mut CodeAssemblerVariableImpl,
    *mut Node,
    ImplComparator,
    allocator<pair<*mut CodeAssemblerVariableImpl, *mut Node>>,
>;

#[cfg(feature = "v8")]
pub type MapHeapConstantHeapObjectRef =
    MapPairZoneAllocator<HeapObjectRef, *mut HeapConstant, less<HeapObjectRef>, TreeNodeHeapConstantHeapObjectRef>;

#[cfg(feature = "v8")]
pub type MapTrustedConstant =
    MapPairZoneAllocator<HeapObjectRef, *mut TrustedConstant, less<HeapObjectRef>, TreeNodeTrustedConstant>;

#[cfg(feature = "v8")]
pub type MapUsePosition =
    MapPairZoneAllocator<*mut InstructionOperand, *mut UsePosition, less<*mut InstructionOperand>, TreeNodeUsePosition>;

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
    MapPairZoneAllocator<*mut Node, ZoneCompactSet<MapRef>, less<*mut Node>, TreeNodeMapRefZoneCompactSet>;

#[cfg(feature = "v8")]
pub type MapNodeVector_2 = MapPairZoneAllocator<*mut Node, NodeVector, less<*mut Node>, TreeNodeNodeVector>;

#[cfg(feature = "v8")]
pub type MapFieldInfo =
    MapPairZoneAllocator<*mut Node, CsaLoadEliminationFieldInfo, less<*mut Node>, TreeNodeFieldInfo>;

#[cfg(feature = "v8")]
pub type MapFieldInfo_2 =
    MapPairZoneAllocator<*mut Node, LoadEliminationFieldInfo, less<*mut Node>, TreeNodeFieldInfo_2>;

#[cfg(feature = "v8")]
pub type MapNodePersistentMapNodeFieldInfo = MapPairZoneAllocator<
    *mut Node,
    PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>,
    less<*mut Node>,
    TreeNodeNodePersistentMapNodeFieldInfo,
>;

#[cfg(feature = "v8")]
pub type MapNodePersistentMapNodeFieldOrElementValue = MapPairZoneAllocator<
    *mut Node,
    PersistentMap<*mut Node, FieldOrElementValue>,
    less<*mut Node>,
    TreeNodeNodePersistentMapNodeFieldOrElementValue,
>;

#[cfg(feature = "v8")]
pub type MapFieldOrElementValue =
    MapPairZoneAllocator<*mut Node, FieldOrElementValue, less<*mut Node>, TreeNodeFieldOrElementValue>;

#[cfg(feature = "v8")]
pub type MapBlockAssessments =
    MapPairZoneAllocator<RpoNumber, *mut BlockAssessments, less<RpoNumber>, TreeNodeBlockAssessments>;

#[cfg(feature = "v8")]
pub type MapDelayedAssessments =
    MapPairZoneAllocator<RpoNumber, *mut DelayedAssessments, less<RpoNumber>, TreeNodeDelayedAssessments>;

#[cfg(feature = "v8")]
pub type MapChooseOneOfTwoPredecessorStatesDummy = MapPairZoneAllocator<
    *mut TopLevelLiveRange,
    ChooseOneOfTwoPredecessorStatesDummy,
    less<*mut TopLevelLiveRange>,
    TreeNodeChooseOneOfTwoPredecessorStatesDummy,
>;

#[cfg(feature = "v8")]
pub type MapI32TopLevelLiveRange =
    MapPairZoneAllocator<*mut TopLevelLiveRange, i32, less<*mut TopLevelLiveRange>, TreeNodeI32TopLevelLiveRange>;

#[cfg(feature = "v8")]
pub type MapAllocatedOperandPtr = MapPairZoneAllocator<
    *mut TopLevelLiveRange,
    *mut AllocatedOperand,
    less<*mut TopLevelLiveRange>,
    TreeNodeAllocatedOperand,
>;

#[cfg(feature = "v8")]
pub type MapNodeVariable = MapPairZoneAllocator<Variable, *mut Node, less<Variable>, TreeNodeNodeVariable>;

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
    *mut InlinedAllocation,
    SmallZoneVector<*mut InlinedAllocation, 2>,
    less<*mut InlinedAllocation>,
    TreeNodeInlinedAllocation,
>;

#[cfg(feature = "v8")]
pub type MapBoundsCheckInfo =
    MapPairZoneAllocator<*mut ValueNode, BoundsCheckInfo, less<*mut ValueNode>, TreeNodeBoundsCheckInfo>;

#[cfg(feature = "v8")]
pub type MapNodeUse = map<
    *mut ValueNode,
    LiveRangeAndNextUseProcessorNodeUse,
    less<*mut ValueNode>,
    allocator<pair<*mut ValueNode, LiveRangeAndNextUseProcessorNodeUse>>,
>;

#[cfg(feature = "v8")]
pub type MapRange = MapPairZoneAllocator<*mut ValueNode, Range, less<*mut ValueNode>, TreeNodeRange>;

#[cfg(feature = "v8")]
pub type MapI32ZoneList = MapPairZoneAllocator<
    *mut Capture,
    *mut ZoneList<i32>,
    CaptureNameLess<u8, { ParseMode::BuildAST as i32 }>,
    TreeNodeI32ZoneList,
>;

#[cfg(feature = "v8")]
pub type MapI32ZoneList_2 = MapPairZoneAllocator<
    *mut Capture,
    *mut ZoneList<i32>,
    CaptureNameLess<u8, { ParseMode::VerifySyntax as i32 }>,
    TreeNodeI32ZoneList,
>;

#[cfg(feature = "v8")]
pub type MapI32ZoneList_3 = MapPairZoneAllocator<
    *mut Capture,
    *mut ZoneList<i32>,
    CaptureNameLess<u16, { ParseMode::BuildAST as i32 }>,
    TreeNodeI32ZoneList,
>;

#[cfg(feature = "v8")]
pub type MapI32ZoneList_4 = MapPairZoneAllocator<
    *mut Capture,
    *mut ZoneList<i32>,
    CaptureNameLess<u16, { ParseMode::VerifySyntax as i32 }>,
    TreeNodeI32ZoneList,
>;

#[cfg(feature = "torque_base")]
pub type MapInstanceTypeTree = map<
    *mut InstanceTypeTree,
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
    map<SourceId, vector<*mut Declarable, allocator<*mut Declarable>>, less<SourceId>, allocator<PairSourceIdConst>>;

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
    optional_2<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule>,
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
    map<*mut rt::c_void, HeadAndTail, less<*mut rt::c_void>, allocator<pair<*mut rt::c_void, HeadAndTail>>>;

impl<_Key: Copy, _Tp: Copy, _Compare: Copy, _Allocator: Copy> map<_Key, _Tp, _Compare, _Allocator> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        __tree::<__value_type<_Key, _Tp>, __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>, _Allocator>::construct(
            &raw mut (*this).__tree,
            __map_value_compare::<_Key, pair<_Key, _Tp>, _Compare>::from_value(rt::zeroed::<_Compare>()),
        );
    }

    #[inline]
    pub unsafe fn destroy_2<T: Copy>(this: *mut Self)
    where
        T: Deallocate<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
    {
        __tree::<__value_type<_Key, _Tp>, __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>, _Allocator>::destroy_4::<
            pair<_Key, _Tp>,
            T,
        >(&raw mut (*this).__tree);
    }

    #[inline]
    pub unsafe fn begin_mut(
        this: *mut Self,
    ) -> __map_iterator<
        __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
    > {
        __map_iterator::from___value_type(__tree::begin_mut::<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>(
            &raw mut (*this).__tree,
        ))
    }

    #[inline]
    pub unsafe fn end_mut(
        this: *mut Self,
    ) -> __map_iterator<
        __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
    > {
        __map_iterator::from___value_type(__tree::end_mut::<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>(
            &raw mut (*this).__tree,
        ))
    }

    #[inline]
    pub unsafe fn find_mut(
        this: *mut Self,
        __k: *const _Key,
    ) -> __map_iterator<
        __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
    >
    where
        __tree<__value_type<_Key, _Tp>, __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>, _Allocator>:
            FindEqual<_Key, (), ()>,
    {
        __map_iterator::from___value_type(__tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            _Allocator,
        >::find_mut::<_Key, __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>, (), ()>(
            &raw mut (*this).__tree,
            __k,
        ))
    }
}

#[cfg(feature = "v8")]
impl<_Key: Copy, _Tp: Copy, _Compare: Copy, T: Copy> MapPairZoneAllocator<_Key, _Tp, _Compare, T> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, __comp: _Compare, __a: ZoneAllocator<pair<_Key, _Tp>>) {
        __tree_2::construct_with_value(
            &raw mut (*this).__tree,
            __map_value_compare::<_Key, pair<_Key, _Tp>, _Compare>::from_value(__comp),
            __a,
        );
    }

    #[inline]
    pub unsafe fn begin_mut(this: *mut Self) -> __map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut T>> {
        __map_iterator::from___value_type(__tree_2::begin_mut::<T>(&raw mut (*this).__tree))
    }

    #[inline]
    pub unsafe fn begin(
        this: *const Self,
    ) -> __map_const_iterator<__tree_const_iterator<__value_type<_Key, _Tp>, *mut T>> {
        __map_const_iterator::from___value_type(__tree_2::begin(&raw const (*this).__tree))
    }

    #[inline]
    pub unsafe fn end_mut(this: *mut Self) -> __map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut T>> {
        __map_iterator::from___value_type(__tree_2::end_mut::<T>(&raw mut (*this).__tree))
    }

    #[inline]
    pub unsafe fn end(
        this: *const Self,
    ) -> __map_const_iterator<__tree_const_iterator<__value_type<_Key, _Tp>, *mut T>> {
        __map_const_iterator::from___value_type(__tree_2::end(&raw const (*this).__tree))
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_2::size(&raw const (*this).__tree) }

    #[inline]
    pub unsafe fn emplace<_Args0: Copy, _Args1: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        __args: U,
        __args_2: V,
    ) -> pair<__map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut T>>, bool>
    where
        unique_ptr_2<T, __tree_node_destructor<ZoneAllocator<T>>>: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImplWithArg1<
                _Key,
                U,
                V,
                _Tp,
                T,
                U,
                V,
                pair<__tree_iterator<__value_type<_Key, _Tp>, *mut T>, bool>,
                _Args0,
                _Args1,
            >,
        __tree_2<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >: FindEqualAstRawString<_Key, W, X>
            + ConstructNodeAstRawString<U, V, T, _Args0, _Args1>
            + FindEqualAstRawString<pair<_Key, _Tp>, (), ()>,
        T: GetValue<pair<_Key, _Tp>>,
    {
        pair::<__map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut T>>, bool>::from_pair(__tree_2::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >::__emplace_unique_2::<
            _Args0,
            _Args1,
            U,
            V,
            W,
            X,
        >(
            &raw mut (*this).__tree,
            __args,
            __args_2,
        ))
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn emplace_2<_Args0: Copy, _Args1: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        __args: *mut U,
        __args_2: *mut V,
    ) -> pair<__map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut T>>, bool>
    where
        unique_ptr_2<T, __tree_node_destructor<ZoneAllocator<T>>>: rt::Destroy,
        __priority_tag_0: TryKeyExtractionImplWithWithoutKeyU32<
                _Key,
                U,
                V,
                _Tp,
                T,
                U,
                V,
                pair<__tree_iterator<__value_type<_Key, _Tp>, *mut T>, bool>,
                _Args0,
                _Args1,
            >,
        __tree_2<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >: FindEqualAstRawString<_Key, (), ()> + FindEqualAstRawString<pair<_Key, _Tp>, (), ()>,
        T: ConstructWithNaWrapperTypeInfo<*mut ZoneAllocator<T>, U, V, ZoneAllocator<T>, _Args0, _Args1>
            + GetValue<pair<_Key, _Tp>>,
    {
        pair::<__map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut T>>, bool>::from_pair(__tree_2::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >::__emplace_unique_3::<
            _Args0,
            _Args1,
            U,
            V,
        >(
            &raw mut (*this).__tree,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn try_emplace<_Args0: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        __k: *const _Key,
        __args: *mut _Args0,
    ) -> pair<__map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut T>>, bool>
    where
        unique_ptr_2<T, __tree_node_destructor<ZoneAllocator<T>>>: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImplWithPc<
                _Key,
                *const piecewise_construct_t,
                tuple_1<*const _Key>,
                *mut tuple_1_2<*mut _Args0>,
                _Tp,
                T,
                *const piecewise_construct_t,
                *mut tuple_1<*const _Key>,
                *mut tuple_1_2<*mut _Args0>,
                pair<__tree_iterator<__value_type<_Key, _Tp>, *mut T>, bool>,
                tuple_1_2<*mut _Args0>,
            >,
        __tree_2<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >: FindEqualAstRawString<_Key, U, V>
            + ConstructNodePiecewiseConstructTF64<tuple_1<*const _Key>, tuple_1_2<*mut _Args0>, T>
            + FindEqualAstRawString<pair<_Key, _Tp>, (), ()>,
        T: GetValue<pair<_Key, _Tp>>,
    {
        pair::<__map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut T>>, bool>::from_pair(
            __tree_2::<
                __value_type<_Key, _Tp>,
                __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
                ZoneAllocator<pair<_Key, _Tp>>,
                ZoneAllocator<T>,
            >::__emplace_unique_piecewise_construct_t::<tuple_1<*const _Key>, tuple_1_2<*mut _Args0>, U, V>(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_with_arg::<_, tuple_1<*const _Key>>(__k),
                &mut forward_as_tuple_2::<_Args0, _, tuple_1_2<*mut _Args0>>(__args),
            ),
        )
    }

    #[inline]
    pub unsafe fn erase_value<U: Copy, V: Copy>(this: *mut Self, __k: *const _Key) -> usize
    where
        __tree_2<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >: FindEqualAstRawString<_Key, U, V>,
    {
        __tree_2::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >::__erase_unique::<_Key, U, V>(&raw mut (*this).__tree, __k)
    }

    #[inline]
    pub unsafe fn find_mut(
        this: *mut Self,
        __k: *const _Key,
    ) -> __map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut T>>
    where
        __tree_2<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >: FindEqualAstRawString<_Key, (), ()>,
    {
        __map_iterator::from___value_type(__tree_2::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >::find_mut::<_Key, (), ()>(&raw mut (*this).__tree, __k))
    }

    #[inline]
    pub unsafe fn find<U: Copy, V: Copy>(
        this: *const Self,
        __k: *const _Key,
    ) -> __map_const_iterator<__tree_const_iterator<__value_type<_Key, _Tp>, *mut T>>
    where
        __tree_2<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >: FindEqualAstRawString<_Key, U, V>,
    {
        __map_const_iterator::from___value_type(__tree_2::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >::find::<_Key, U, V>(&raw const (*this).__tree, __k))
    }

    pub unsafe fn at(this: *const Self, __k: *const _Key) -> *const _Tp
    where
        __tree_2<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >: FindEqualAstRawString<_Key, (), ()>,
        T: GetValue<pair<_Key, _Tp>>,
    {
        let __child = __tree_2::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >::__find_equal::<_Key, (), ()>(&raw const (*this).__tree, __k)
        .second;
        if (*__child).is_null() {
            __throw_out_of_range_2(c"map::at:  key not found".as_ptr());
        }
        &raw const (*<T as GetValue<pair<_Key, _Tp>>>::__get_value(__static_fancy_pointer_cast::<_, T>(*__child)))
            .second
    }
}

impl<_Tp: Copy, _Compare: Copy> map<string, _Tp, _Compare, allocator<pair<string, _Tp>>> {
    #[inline]
    pub unsafe fn construct_copy<T: Copy>(this: *mut Self, __m: *const Self)
    where
        __tree<
            __value_type<string, _Tp>,
            __map_value_compare<string, pair<string, _Tp>, _Compare>,
            allocator<pair<string, _Tp>>,
        >: ConstructFromTree<__tree_node<__value_type<string, _Tp>, pair<string, _Tp>>, *const pair<string, _Tp>, T>
            + ConstructNode<*const pair<string, _Tp>, T, *const pair<string, _Tp>>,
    {
        __tree::<
            __value_type<string, _Tp>,
            __map_value_compare<string, pair<string, _Tp>, _Compare>,
            allocator<pair<string, _Tp>>,
        >::construct_copy_2::<*const pair<string, _Tp>, T>(&raw mut (*this).__tree, &raw const (*__m).__tree);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn insert_pair_str<T: Copy, U: Copy>(
        this: *mut Self,
        __p: *mut pair<*const i8, T>,
    ) -> pair<
        __map_iterator<
            __tree_iterator<__value_type<string, _Tp>, *mut __tree_node<__value_type<string, _Tp>, pair<string, _Tp>>>,
        >,
        bool,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<string, _Tp>, pair<string, _Tp>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<string, _Tp>, pair<string, _Tp>>>>,
        >: rt::Destroy,
        __priority_tag_0: TryKeyExtractionImplWithWithoutKey<
                pair<*const i8, T>,
                __value_type<string, _Tp>,
                pair<string, _Tp>,
                pair<
                    __tree_iterator<
                        __value_type<string, _Tp>,
                        *mut __tree_node<__value_type<string, _Tp>, pair<string, _Tp>>,
                    >,
                    bool,
                >,
                pair<*const i8, T>,
            >,
        __tree<
            __value_type<string, _Tp>,
            __map_value_compare<string, pair<string, _Tp>, _Compare>,
            allocator<pair<string, _Tp>>,
        >: FindEqual<string, (), ()>
            + ConstructNodeStr<T, _Tp, pair<*const i8, T>>
            + FindEqual<pair<string, _Tp>, U, ()>,
    {
        pair::<
            __map_iterator<
                __tree_iterator<
                    __value_type<string, _Tp>,
                    *mut __tree_node<__value_type<string, _Tp>, pair<string, _Tp>>,
                >,
            >,
            bool,
        >::from_pair(__tree::<
            __value_type<string, _Tp>,
            __map_value_compare<string, pair<string, _Tp>, _Compare>,
            allocator<pair<string, _Tp>>,
        >::__emplace_unique_str::<T, U>(&raw mut (*this).__tree, __p))
    }

    #[inline]
    pub unsafe fn find_mut_less<_K2: Copy>(
        this: *mut Self,
        __k: *const _K2,
    ) -> __map_iterator<
        __tree_iterator<__value_type<string, _Tp>, *mut __tree_node<__value_type<string, _Tp>, pair<string, _Tp>>>,
    >
    where
        __tree<
            __value_type<string, _Tp>,
            __map_value_compare<string, pair<string, _Tp>, _Compare>,
            allocator<pair<string, _Tp>>,
        >: FindEqual<_K2, (), ()>,
    {
        __map_iterator::from___value_type(__tree::<
            __value_type<string, _Tp>,
            __map_value_compare<string, pair<string, _Tp>, _Compare>,
            allocator<pair<string, _Tp>>,
        >::find_mut::<
            _K2,
            __tree_node<__value_type<string, _Tp>, pair<string, _Tp>>,
            (),
            (),
        >(&raw mut (*this).__tree, __k))
    }

    #[inline]
    pub unsafe fn find_less<_K2: Copy>(
        this: *const Self,
        __k: *const _K2,
    ) -> __map_const_iterator<
        __tree_const_iterator<
            __value_type<string, _Tp>,
            *mut __tree_node<__value_type<string, _Tp>, pair<string, _Tp>>,
        >,
    >
    where
        __tree<
            __value_type<string, _Tp>,
            __map_value_compare<string, pair<string, _Tp>, _Compare>,
            allocator<pair<string, _Tp>>,
        >: FindEqual<_K2, (), ()>,
    {
        __map_const_iterator::from___value_type(__tree::<
            __value_type<string, _Tp>,
            __map_value_compare<string, pair<string, _Tp>, _Compare>,
            allocator<pair<string, _Tp>>,
        >::find::<_K2, __tree_node<__value_type<string, _Tp>, pair<string, _Tp>>>(
            &raw const (*this).__tree, __k
        ))
    }
}

impl<_Key: Copy> map<_Key, _Key, less<_Key>, allocator<pair<_Key, _Key>>> {
    #[inline]
    pub unsafe fn construct_copy_map<T: Copy>(this: *mut Self, __m: *const Self)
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
                *const pair<_Key, _Key>,
            >,
    {
        __tree::<
            __value_type<_Key, _Key>,
            __map_value_compare<_Key, pair<_Key, _Key>, less<_Key>>,
            allocator<pair<_Key, _Key>>,
        >::construct_copy::<T>(&raw mut (*this).__tree, &raw const (*__m).__tree);
    }

    #[inline]
    pub unsafe fn begin_mut_2(
        this: *mut Self,
    ) -> __map_iterator<
        __tree_iterator<__value_type<_Key, _Key>, *mut __tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>,
    > {
        __map_iterator::from___value_type(
            __tree::begin_mut::<__tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>(&raw mut (*this).__tree),
        )
    }

    #[inline]
    pub unsafe fn begin_2(
        this: *const Self,
    ) -> __map_const_iterator<
        __tree_const_iterator<__value_type<_Key, _Key>, *mut __tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>,
    > {
        __map_const_iterator::from___value_type(__tree::begin::<
            __tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>,
        >(&raw const (*this).__tree))
    }

    #[inline]
    pub unsafe fn end_mut_3(
        this: *mut Self,
    ) -> __map_iterator<
        __tree_iterator<__value_type<_Key, _Key>, *mut __tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>,
    > {
        __map_iterator::from___value_type(__tree::end_mut::<__tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>(
            &raw mut (*this).__tree,
        ))
    }

    #[inline]
    pub unsafe fn end_mut_2(
        this: *mut Self,
    ) -> __map_iterator<
        __tree_iterator<__value_type<_Key, _Key>, *mut __tree_node<__value_type<_Key, _Key>, pair<_Key, _Key>>>,
    > {
        __map_iterator::from___value_type(__tree::end_mut::<__tree_node<__value_type<_Key, _Key>, pair<_Key, _Key>>>(
            &raw mut (*this).__tree,
        ))
    }

    #[inline]
    pub unsafe fn end_3(
        this: *const Self,
    ) -> __map_const_iterator<
        __tree_const_iterator<__value_type<_Key, _Key>, *mut __tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>,
    > {
        __map_const_iterator::from___value_type(
            __tree::end::<__tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>(&raw const (*this).__tree),
        )
    }

    #[inline]
    pub unsafe fn find_2(
        this: *const Self,
        __k: *const _Key,
    ) -> __map_const_iterator<
        __tree_const_iterator<__value_type<_Key, _Key>, *mut __tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>,
    >
    where
        __tree<
            __value_type<_Key, _Key>,
            __map_value_compare<_Key, pair<_Key, _Key>, less<_Key>>,
            allocator<pair<_Key, _Key>>,
        >: FindEqual<_Key, (), ()>,
    {
        __map_const_iterator::from___value_type(__tree::<
            __value_type<_Key, _Key>,
            __map_value_compare<_Key, pair<_Key, _Key>, less<_Key>>,
            allocator<pair<_Key, _Key>>,
        >::find::<_Key, __tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>(
            &raw const (*this).__tree, __k
        ))
    }

    #[cfg(feature = "v8")]
    pub unsafe fn index_copy_2(this: *mut Self, __k: *const _Key) -> *mut _Key
    where
        unique_ptr_2<
            __tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>,
            __tree_node_destructor<allocator<__tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>>,
        >: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImplWithPc<
                _Key,
                piecewise_construct_t,
                tuple_1<*const _Key>,
                tuple_0,
                _Key,
                __tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>,
                piecewise_construct_t,
                tuple_1<*const _Key>,
                tuple_0,
                pair<
                    __tree_iterator<
                        __value_type<_Key, _Key>,
                        *mut __tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>,
                    >,
                    bool,
                >,
                tuple_0,
            >,
        __tree<
            __value_type<_Key, _Key>,
            __map_value_compare<_Key, pair<_Key, _Key>, less<_Key>>,
            allocator<pair<_Key, _Key>>,
        >: FindEqual<_Key, (), ()> + FindEqual<pair<_Key, _Key>, (), ()>,
        *mut __tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>: ConstructAtI32PiecewiseConstructT<
                allocator<__tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>,
                piecewise_construct_t,
                tuple_1<*const _Key>,
                tuple_0,
                *mut allocator<__tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>,
                *const piecewise_construct_t,
                tuple_1<*const _Key>,
                tuple_0,
                (),
                0,
            >,
    {
        &raw mut (*__tree_iterator::arrow(
            &__tree::<
                __value_type<_Key, _Key>,
                __map_value_compare<_Key, pair<_Key, _Key>, less<_Key>>,
                allocator<pair<_Key, _Key>>,
            >::__emplace_unique_tuple_tuple_2::<
                tuple_1<*const _Key>,
                __tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>,
            >(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT,
                &mut forward_as_tuple_with_arg::<_, tuple_1<*const _Key>>(__k),
                forward_as_tuple(),
            )
            .first,
        ))
        .second
    }

    #[cfg(feature = "v8")]
    pub unsafe fn index_3(this: *mut Self, __k: *mut _Key) -> *mut _Key
    where
        unique_ptr_2<
            __tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>,
            __tree_node_destructor<allocator<__tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>>,
        >: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImplWithPc<
                _Key,
                piecewise_construct_t,
                tuple_1_2<*mut _Key>,
                tuple_0,
                _Key,
                __tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>,
                piecewise_construct_t,
                tuple_1_2<*mut _Key>,
                tuple_0,
                pair<
                    __tree_iterator<
                        __value_type<_Key, _Key>,
                        *mut __tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>,
                    >,
                    bool,
                >,
                tuple_0,
            >,
        __tree<
            __value_type<_Key, _Key>,
            __map_value_compare<_Key, pair<_Key, _Key>, less<_Key>>,
            allocator<pair<_Key, _Key>>,
        >: FindEqual<_Key, (), ()> + FindEqual<pair<_Key, _Key>, (), ()>,
        *mut __tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>: ConstructAtI32PiecewiseConstructT<
                allocator<__tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>,
                piecewise_construct_t,
                tuple_1_2<*mut _Key>,
                tuple_0,
                *mut allocator<__tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>,
                *const piecewise_construct_t,
                tuple_1_2<*mut _Key>,
                tuple_0,
                (),
                0,
            >,
    {
        &raw mut (*__tree_iterator::arrow(
            &__tree::<
                __value_type<_Key, _Key>,
                __map_value_compare<_Key, pair<_Key, _Key>, less<_Key>>,
                allocator<pair<_Key, _Key>>,
            >::__emplace_unique_tuple_tuple_2::<
                tuple_1_2<*mut _Key>,
                __tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>,
            >(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT,
                &mut forward_as_tuple_2::<_Key, _, tuple_1_2<*mut _Key>>(__k),
                forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy>
    MapPairZoneAllocator<
        *mut Node,
        _Tp,
        less<*mut Node>,
        __tree_node<__value_type<*mut Node, _Tp>, pair<*mut Node, _Tp>>,
    >
{
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, __m: *const Self)
    where
        __tree_2<
            __value_type<*mut Node, _Tp>,
            __map_value_compare<*mut Node, pair<*mut Node, _Tp>, less<*mut Node>>,
            ZoneAllocator<pair<*mut Node, _Tp>>,
            ZoneAllocator<__tree_node<__value_type<*mut Node, _Tp>, pair<*mut Node, _Tp>>>,
        >: CopyConstructTree<__tree_node<__value_type<*mut Node, _Tp>, pair<*mut Node, _Tp>>>,
    {
        __tree_2::<
            __value_type<*mut Node, _Tp>,
            __map_value_compare<*mut Node, pair<*mut Node, _Tp>, less<*mut Node>>,
            ZoneAllocator<pair<*mut Node, _Tp>>,
            ZoneAllocator<__tree_node<__value_type<*mut Node, _Tp>, pair<*mut Node, _Tp>>>,
        >::construct_copy(&raw mut (*this).__tree, &raw const (*__m).__tree);
    }

    pub unsafe fn index_copy_node(this: *mut Self, __k: *const *mut Node) -> *mut _Tp
    where
        unique_ptr_2<
            __tree_node<__value_type<*mut Node, _Tp>, pair<*mut Node, _Tp>>,
            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<*mut Node, _Tp>, pair<*mut Node, _Tp>>>>,
        >: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImplWithPc<
                *mut Node,
                *const piecewise_construct_t,
                tuple_1<*const *mut Node>,
                *mut tuple_0,
                _Tp,
                __tree_node<__value_type<*mut Node, _Tp>, pair<*mut Node, _Tp>>,
                *const piecewise_construct_t,
                *mut tuple_1<*const *mut Node>,
                *mut tuple_0,
                pair<
                    __tree_iterator<
                        __value_type<*mut Node, _Tp>,
                        *mut __tree_node<__value_type<*mut Node, _Tp>, pair<*mut Node, _Tp>>,
                    >,
                    bool,
                >,
                tuple_0,
            >,
        *mut __tree_node<__value_type<*mut Node, _Tp>, pair<*mut Node, _Tp>>: ConstructAtI32PiecewiseConstructT<
                *mut ZoneAllocator<__tree_node<__value_type<*mut Node, _Tp>, pair<*mut Node, _Tp>>>,
                piecewise_construct_t,
                tuple_1<*const *mut Node>,
                tuple_0,
                *mut ZoneAllocator<__tree_node<__value_type<*mut Node, _Tp>, pair<*mut Node, _Tp>>>,
                *const piecewise_construct_t,
                tuple_1<*const *mut Node>,
                tuple_0,
                (),
                0,
            >,
    {
        &raw mut (*__tree_iterator::arrow(
            &__tree_2::<
                __value_type<*mut Node, _Tp>,
                __map_value_compare<*mut Node, pair<*mut Node, _Tp>, less<*mut Node>>,
                ZoneAllocator<pair<*mut Node, _Tp>>,
                ZoneAllocator<__tree_node<__value_type<*mut Node, _Tp>, pair<*mut Node, _Tp>>>,
            >::__emplace_unique_piecewise_construct_t::<
                tuple_1<*const *mut Node>,
                tuple_0,
                __map_value_compare<*mut Node, pair<*mut Node, _Tp>, LessVoid>,
                LazySynthThreeWayComparatorMapValueCompare<
                    __map_value_compare<*mut Node, pair<*mut Node, _Tp>, LessVoid>,
                    *mut Node,
                    pair<*mut Node, _Tp>,
                    __lazy_synth_three_way_comparator_2<LessVoid, *mut Node>,
                >,
            >(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_with_arg::<_, tuple_1<*const *mut Node>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl<_Key: Copy, _Tp: Copy> map<_Key, _Tp, less<_Key>, allocator<pair<_Key, _Tp>>> {
    #[inline]
    pub unsafe fn assign<T: Copy>(this: *mut Self, __m: *const Self) -> *mut Self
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
        > as Assign<T>>::assign(&raw mut (*this).__tree, &raw const (*__m).__tree);
        this
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, __m: *mut Self) {
        __tree::construct_move(&raw mut (*this).__tree, &raw mut (*__m).__tree);
    }

    #[inline]
    pub unsafe fn construct_with_il(this: *mut Self, __il: initializer_list<pair<_Key, _Tp>>, __comp: less<_Key>)
    where
        Self: Insert<_Key, _Tp, *const pair<_Key, _Tp>>,
    {
        __tree::construct(
            &raw mut (*this).__tree,
            __map_value_compare::<_Key, pair<_Key, _Tp>, less<_Key>>::from_value(__comp),
        );
        <Self as Insert<_Key, _Tp, *const pair<_Key, _Tp>>>::insert(this, __il.begin(), __il.end());
    }

    #[inline]
    pub unsafe fn destroy_7(this: *mut Self)
    where
        _Tp: Dtor<(), (), (), 0, 0, 0>,
    {
        __tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >::destroy(&raw mut (*this).__tree);
    }

    #[inline]
    pub unsafe fn destroy_3(this: *mut Self)
    where
        _Key: Dtor<(), (), (), 0, 0, 0>,
    {
        __tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >::destroy_9(&raw mut (*this).__tree);
    }

    #[inline]
    pub unsafe fn begin_mut_4(
        this: *mut Self,
    ) -> __map_iterator<
        __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
    > {
        __map_iterator::from___value_type(__tree::begin_mut::<__tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>(
            &raw mut (*this).__tree,
        ))
    }

    #[inline]
    pub unsafe fn begin_3(
        this: *const Self,
    ) -> __map_const_iterator<
        __tree_const_iterator<__value_type<_Key, _Tp>, *mut __tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
    > {
        __map_const_iterator::from___value_type(
            __tree::begin::<__tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>(&raw const (*this).__tree),
        )
    }

    #[inline]
    pub unsafe fn end_mut_4(
        this: *mut Self,
    ) -> __map_iterator<
        __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
    > {
        __map_iterator::from___value_type(__tree::end_mut::<__tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>(
            &raw mut (*this).__tree,
        ))
    }

    #[inline]
    pub unsafe fn end_4(
        this: *const Self,
    ) -> __map_const_iterator<
        __tree_const_iterator<__value_type<_Key, _Tp>, *mut __tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
    > {
        __map_const_iterator::from___value_type(__tree::end::<__tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>(
            &raw const (*this).__tree,
        ))
    }

    #[inline]
    pub unsafe fn cbegin(
        this: *const Self,
    ) -> __map_const_iterator<
        __tree_const_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
    > {
        Self::begin(this)
    }

    #[inline]
    pub unsafe fn cend<T: Copy>(
        this: *const Self,
    ) -> __map_const_iterator<__tree_const_iterator<__value_type<_Key, _Tp>, *mut T>>
    where
        Self: maglev_known_node_aspects::End<
                *const Self,
                __map_const_iterator<__tree_const_iterator<__value_type<_Key, _Tp>, *mut T>>,
            >,
    {
        <Self as maglev_known_node_aspects::End<
            *const Self,
            __map_const_iterator<__tree_const_iterator<__value_type<_Key, _Tp>, *mut T>>,
        >>::end(this)
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree::size(&raw const (*this).__tree) }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_ref_move<_Args1: Copy>(
        this: *mut Self,
        __args: *mut _Key,
        __args_2: *mut _Args1,
    ) -> pair<
        __map_iterator<
            __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >,
        bool,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImplWithArg1<
                _Key,
                *mut _Key,
                *mut _Args1,
                _Tp,
                __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
                _Key,
                *mut _Args1,
                pair<
                    __tree_iterator<
                        __value_type<_Key, _Tp>,
                        *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
                    >,
                    bool,
                >,
                *mut _Key,
                _Args1,
            >,
        __tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >: FindEqual<_Key, (), ()> + FindEqual<pair<_Key, _Tp>, (), ()>,
        *mut pair<_Key, _Tp>: ConstructAt<_Key, *mut _Args1, *mut _Key, _Args1>,
    {
        pair::<
            __map_iterator<
                __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
            >,
            bool,
        >::from_pair(__tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >::__emplace_unique_ref_move::<_Args1>(&raw mut (*this).__tree, __args, __args_2))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_ref<_Args1: Copy, T: Copy, U: Copy>(
        this: *mut Self,
        __args: *mut _Key,
        __args_2: *mut T,
    ) -> pair<__map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut U>>, bool>
    where
        unique_ptr_2<U, __tree_node_destructor<allocator<U>>>: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImplWithArg1<
                _Key,
                *mut _Key,
                *mut T,
                _Tp,
                U,
                _Key,
                T,
                pair<__tree_iterator<__value_type<_Key, _Tp>, *mut U>, bool>,
                *mut _Key,
                _Args1,
            >,
        __tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >: FindEqual<_Key, (), ()>
            + ConstructNodeU8<_Key, T, unique_ptr_2<U, __tree_node_destructor<allocator<U>>>, *mut _Key, _Args1>
            + FindEqual<pair<_Key, _Tp>, (), ()>,
        U: GetValue<pair<_Key, _Tp>>,
    {
        pair::<__map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut U>>, bool>::from_pair(__tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >::__emplace_unique_ref::<
            _Args1,
            T,
            U,
        >(
            &raw mut (*this).__tree,
            __args,
            __args_2,
        ))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn insert_pair<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        __p: *mut pair<_Key, _Tp>,
    ) -> pair<
        __map_iterator<
            __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >,
        bool,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImpl<
                _Key,
                *mut pair<_Key, _Tp>,
                __value_type<_Key, _Tp>,
                __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
                *mut pair<_Key, _Tp>,
                pair<
                    __tree_iterator<
                        __value_type<_Key, _Tp>,
                        *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
                    >,
                    bool,
                >,
                pair<_Key, _Tp>,
            >,
        __tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >: FindEqual<_Key, T, U>
            + ConstructNode<
                *mut pair<_Key, _Tp>,
                unique_ptr_2<
                    __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
                    __tree_node_destructor<allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
                >,
                pair<_Key, _Tp>,
            > + FindEqual<pair<_Key, _Tp>, V, ()>,
    {
        pair::<
            __map_iterator<
                __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
            >,
            bool,
        >::from_pair(__tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >::__emplace_unique_4::<
            pair<_Key, _Tp>,
            *mut pair<_Key, _Tp>,
            __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            _Key,
            T,
            U,
            unique_ptr_2<
                __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
                __tree_node_destructor<allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
            >,
            V,
        >(&raw mut (*this).__tree, __p))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn insert_pair_move<T: Copy>(
        this: *mut Self,
        __v: *mut pair<_Key, _Tp>,
    ) -> pair<__map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut T>>, bool>
    where
        unique_ptr_2<T, __tree_node_destructor<allocator<T>>>: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImpl<
                _Key,
                *mut pair<_Key, _Tp>,
                __value_type<_Key, _Tp>,
                T,
                pair<_Key, _Tp>,
                pair<__tree_iterator<__value_type<_Key, _Tp>, *mut T>, bool>,
                pair<_Key, _Tp>,
            >,
        __tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >: FindEqual<_Key, (), ()>
            + ConstructNode<pair<_Key, _Tp>, unique_ptr_2<T, __tree_node_destructor<allocator<T>>>, pair<_Key, _Tp>>
            + FindEqual<pair<_Key, _Tp>, (), ()>,
        T: GetValue<pair<_Key, _Tp>>,
    {
        pair::<__map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut T>>, bool>::from_pair(__tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >::__emplace_unique::<
            pair<_Key, _Tp>,
            pair<_Key, _Tp>,
            T,
            _Key,
            (),
            allocator<T>,
        >(
            &raw mut (*this).__tree,
            __v,
        ))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn insert<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        __v: *mut pair<_Key, _Tp>,
    ) -> pair<__map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut T>>, bool>
    where
        U: rt::Destroy + Get<T> + Release<T> + tree::Arrow<T>,
        __priority_tag_1: TryKeyExtractionImpl<
                _Key,
                *mut pair<_Key, _Tp>,
                __value_type<_Key, _Tp>,
                T,
                *mut pair<_Key, _Tp>,
                pair<__tree_iterator<__value_type<_Key, _Tp>, *mut T>, bool>,
                pair<_Key, _Tp>,
            >,
        __tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >: FindEqual<_Key, (), ()>
            + ConstructNode<*mut pair<_Key, _Tp>, U, pair<_Key, _Tp>>
            + FindEqual<pair<_Key, _Tp>, V, ()>,
        T: GetValue<pair<_Key, _Tp>>,
    {
        pair::<__map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut T>>, bool>::from_pair(__tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >::__emplace_unique_4::<
            pair<_Key, _Tp>,
            *mut pair<_Key, _Tp>,
            T,
            _Key,
            (),
            (),
            U,
            V,
        >(
            &raw mut (*this).__tree,
            __v,
        ))
    }

    #[inline]
    pub unsafe fn try_emplace_copy<_Args0: Copy, T: Copy>(
        this: *mut Self,
        __k: *const _Key,
        __args: *mut _Args0,
    ) -> pair<
        __map_iterator<
            __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >,
        bool,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImplWithPc<
                _Key,
                *const piecewise_construct_t,
                tuple_1<*const _Key>,
                *mut tuple_1_2<*mut _Args0>,
                _Tp,
                __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
                *const piecewise_construct_t,
                *mut tuple_1<*const _Key>,
                *mut tuple_1_2<*mut _Args0>,
                pair<
                    __tree_iterator<
                        __value_type<_Key, _Tp>,
                        *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
                    >,
                    bool,
                >,
                tuple_1_2<*mut _Args0>,
            >,
        __tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >: FindEqual<_Key, (), ()>
            + ConstructNodePiecewiseConstructT<
                tuple_1<*const _Key>,
                tuple_1_2<*mut _Args0>,
                unique_ptr_2<
                    __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
                    __tree_node_destructor<allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
                >,
                (),
            > + FindEqual<pair<_Key, _Tp>, T, ()>,
    {
        pair::<
            __map_iterator<
                __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
            >,
            bool,
        >::from_pair(__tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >::__emplace_unique_tuple::<
            tuple_1<*const _Key>,
            tuple_1_2<*mut _Args0>,
            (),
            (),
            unique_ptr_2<
                __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
                __tree_node_destructor<allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
            >,
            (),
            T,
        >(
            &raw mut (*this).__tree,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple_with_arg::<_, tuple_1<*const _Key>>(__k),
            &mut forward_as_tuple_2::<_Args0, _, tuple_1_2<*mut _Args0>>(__args),
        ))
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn erase_tree_iterator_value_type___tree_iterator___map_iterator(
        this: *mut Self,
        __p: __map_iterator<
            __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >,
    ) -> __map_iterator<
        __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
    >
    where
        _Tp: Dtor<(), (), (), 0, 0, 0>,
    {
        __map_iterator::from___value_type(__tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >::erase_tree_const_iterator(
            &raw mut (*this).__tree,
            __tree_const_iterator::from___tree_iterator(__p.__i),
        ))
    }

    #[inline]
    pub unsafe fn erase_tree_iterator<T: Copy>(
        this: *mut Self,
        __p: __map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut T>>,
    ) -> __map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut T>> {
        __map_iterator::from___value_type(__tree::erase::<_, allocator<T>>(
            &raw mut (*this).__tree,
            __tree_const_iterator::from___tree_iterator(__p.__i),
        ))
    }

    #[inline]
    pub unsafe fn erase_tree_iterator_value_type___tree_iterator___map_iterator_2(
        this: *mut Self,
        __p: __map_iterator<
            __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >,
    ) -> __map_iterator<
        __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
    >
    where
        _Key: Dtor<(), (), (), 0, 0, 0>,
    {
        __map_iterator::from___value_type(__tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >::erase_value_type_2(
            &raw mut (*this).__tree,
            __tree_const_iterator::from___tree_iterator(__p.__i),
        ))
    }

    #[inline]
    pub unsafe fn erase_tree_iterator_value_type___tree_iterator___map_iterator_3(
        this: *mut Self,
        __p: __map_iterator<
            __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >,
    ) -> __map_iterator<
        __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
    >
    where
        _Tp: Dtor<(), (), (), 0, 0, 0>,
        _Key: Dtor<(), (), (), 0, 0, 0>,
    {
        __map_iterator::from___value_type(__tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >::erase_value_type(
            &raw mut (*this).__tree,
            __tree_const_iterator::from___tree_iterator(__p.__i),
        ))
    }

    #[inline]
    pub unsafe fn erase_value_3(this: *mut Self, __k: *const _Key) -> usize
    where
        __tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >: FindEqual<_Key, (), ()>,
        _Tp: Dtor<(), (), (), 0, 0, 0>,
    {
        __tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >::__erase_unique_2::<_Key>(&raw mut (*this).__tree, __k)
    }

    #[inline]
    pub unsafe fn erase_value_2(this: *mut Self, __k: *const _Key) -> usize
    where
        __tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >: FindEqual<_Key, (), ()>,
        _Tp: Dtor<(), (), (), 0, 0, 0>,
        _Key: Dtor<(), (), (), 0, 0, 0>,
    {
        __tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >::__erase_unique_4(&raw mut (*this).__tree, __k)
    }

    #[inline]
    pub unsafe fn clear_2(this: *mut Self) { __tree::clear(&raw mut (*this).__tree); }

    #[inline]
    pub unsafe fn clear_3(this: *mut Self)
    where
        _Key: Dtor<(), (), (), 0, 0, 0>,
    {
        __tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >::clear_3(&raw mut (*this).__tree);
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self)
    where
        _Tp: Dtor<(), (), (), 0, 0, 0>,
        _Key: Dtor<(), (), (), 0, 0, 0>,
    {
        __tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >::clear_5(&raw mut (*this).__tree);
    }

    #[inline]
    pub unsafe fn find_mut_2(
        this: *mut Self,
        __k: *const _Key,
    ) -> __map_iterator<
        __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
    >
    where
        __tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >: FindEqual<_Key, (), ()>,
    {
        __map_iterator::from___value_type(__tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >::find_mut::<
            _Key,
            __tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            (),
            (),
        >(&raw mut (*this).__tree, __k))
    }

    #[inline]
    pub unsafe fn find(
        this: *const Self,
        __k: *const _Key,
    ) -> __map_const_iterator<
        __tree_const_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
    >
    where
        __tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >: FindEqual<_Key, (), ()>,
    {
        __map_const_iterator::from___value_type(__tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >::find::<_Key, __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>(
            &raw const (*this).__tree, __k
        ))
    }

    #[inline]
    pub unsafe fn count<T: Copy>(this: *const Self, __k: *const _Key) -> usize
    where
        LazySynthThreeWayComparatorMapValueCompare<
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            _Key,
            pair<_Key, _Tp>,
            __lazy_synth_three_way_comparator<less<_Key>, _Key, _Key>,
        >: tree::Call<*const _Key, _Key, _Tp, T>,
    {
        __tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >::__count_unique::<T>(&raw const (*this).__tree, __k)
    }

    #[inline]
    pub unsafe fn upper_bound_mut<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        __k: *const _Key,
    ) -> __map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut T>>
    where
        __tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >: UpperBoundUniqueVoid<_Key, __value_type<_Key, _Tp>, T, U, V>,
    {
        __map_iterator::from___value_type(<__tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        > as UpperBoundUniqueVoid<_Key, __value_type<_Key, _Tp>, T, U, V>>::__upper_bound_unique(
            &raw mut (*this).__tree,
            __k,
        ))
    }

    #[cfg(feature = "torque_base")]
    pub unsafe fn index_copy_4(this: *mut Self, __k: *const _Key) -> *mut _Tp
    where
        unique_ptr_2<
            __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __lazy_compare_result<LessVoid, _Key>: Less_2 + Greater_2,
        __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>: ConstructWithNaFn<
                _Key,
                allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
                tuple_1<*const _Key>,
            >,
    {
        &raw mut (*__tree_iterator::arrow(
            &__tree::<
                __value_type<_Key, _Tp>,
                __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
                allocator<pair<_Key, _Tp>>,
            >::__emplace_unique_tuple_tuple_3(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_with_arg::<_, tuple_1<*const _Key>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }

    #[cfg(feature = "v8")]
    pub unsafe fn index_copy_3(this: *mut Self, __k: *const _Key) -> *mut _Tp
    where
        unique_ptr_2<
            __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImplWithPc<
                _Key,
                piecewise_construct_t,
                tuple_1<*const _Key>,
                tuple_0,
                _Tp,
                __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
                piecewise_construct_t,
                tuple_1<*const _Key>,
                tuple_0,
                pair<
                    __tree_iterator<
                        __value_type<_Key, _Tp>,
                        *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
                    >,
                    bool,
                >,
                tuple_0,
            >,
        __tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >: FindEqual<_Key, (), ()> + FindEqual<pair<_Key, _Tp>, (), ()>,
        *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>: ConstructAtI32PiecewiseConstructT<
                allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
                piecewise_construct_t,
                tuple_1<*const _Key>,
                tuple_0,
                *mut allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
                *const piecewise_construct_t,
                tuple_1<*const _Key>,
                tuple_0,
                (),
                0,
            >,
    {
        &raw mut (*__tree_iterator::arrow(
            &__tree::<
                __value_type<_Key, _Tp>,
                __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
                allocator<pair<_Key, _Tp>>,
            >::__emplace_unique_tuple_tuple_2::<
                tuple_1<*const _Key>,
                __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            >(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT,
                &mut forward_as_tuple_with_arg::<_, tuple_1<*const _Key>>(__k),
                forward_as_tuple(),
            )
            .first,
        ))
        .second
    }

    #[cfg(feature = "v8")]
    pub unsafe fn index_copy_5(this: *mut Self, __k: *const _Key) -> *mut _Tp
    where
        unique_ptr_2<
            __tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __tree_node_destructor<allocator<__tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImplWithPc<
                _Key,
                piecewise_construct_t,
                tuple_1<*const _Key>,
                tuple_0,
                _Tp,
                __tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
                piecewise_construct_t,
                tuple_1<*const _Key>,
                tuple_0,
                pair<
                    __tree_iterator<
                        __value_type<_Key, _Tp>,
                        *mut __tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
                    >,
                    bool,
                >,
                tuple_0,
            >,
        __tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >: FindEqual<_Key, (), ()> + FindEqual<pair<_Key, _Tp>, (), ()>,
        *mut __tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>: ConstructAtI32PiecewiseConstructT<
                allocator<__tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
                piecewise_construct_t,
                tuple_1<*const _Key>,
                tuple_0,
                *mut allocator<__tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
                *const piecewise_construct_t,
                tuple_1<*const _Key>,
                tuple_0,
                (),
                0,
            >,
    {
        &raw mut (*__tree_iterator::arrow(
            &__tree::<
                __value_type<_Key, _Tp>,
                __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
                allocator<pair<_Key, _Tp>>,
            >::__emplace_unique_tuple_tuple_2::<
                tuple_1<*const _Key>,
                __tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            >(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT,
                &mut forward_as_tuple_with_arg::<_, tuple_1<*const _Key>>(__k),
                forward_as_tuple(),
            )
            .first,
        ))
        .second
    }

    #[cfg(feature = "v8")]
    pub unsafe fn index_2(this: *mut Self, __k: *mut _Key) -> *mut _Tp
    where
        unique_ptr_2<
            __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImplWithPc<
                _Key,
                piecewise_construct_t,
                tuple_1_2<*mut _Key>,
                tuple_0,
                _Tp,
                __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
                piecewise_construct_t,
                tuple_1_2<*mut _Key>,
                tuple_0,
                pair<
                    __tree_iterator<
                        __value_type<_Key, _Tp>,
                        *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
                    >,
                    bool,
                >,
                tuple_0,
            >,
        __tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >: FindEqual<_Key, (), ()> + FindEqual<pair<_Key, _Tp>, (), ()>,
        *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>: ConstructAtI32PiecewiseConstructT<
                allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
                piecewise_construct_t,
                tuple_1_2<*mut _Key>,
                tuple_0,
                *mut allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
                *const piecewise_construct_t,
                tuple_1_2<*mut _Key>,
                tuple_0,
                (),
                0,
            >,
    {
        &raw mut (*__tree_iterator::arrow(
            &__tree::<
                __value_type<_Key, _Tp>,
                __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
                allocator<pair<_Key, _Tp>>,
            >::__emplace_unique_tuple_tuple_2::<
                tuple_1_2<*mut _Key>,
                __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            >(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT,
                &mut forward_as_tuple_2::<_Key, _, tuple_1_2<*mut _Key>>(__k),
                forward_as_tuple(),
            )
            .first,
        ))
        .second
    }

    pub unsafe fn at_value(this: *mut Self, __k: *const _Key) -> *mut _Tp
    where
        __tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >: FindEqual<_Key, (), ()>,
    {
        let __child = <__tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        > as FindEqual<_Key, (), ()>>::__find_equal(&raw mut (*this).__tree, __k)
        .second;
        if (*__child).is_null() {
            __throw_out_of_range_2(c"map::at:  key not found".as_ptr());
        }
        &raw mut (*__tree_node::__get_value(__static_fancy_pointer_cast::<
            _,
            __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
        >(*__child)))
        .second
    }
}

#[cfg(feature = "v8")]
impl<_Key: Copy, _Tp: Copy, T: Copy> MapPairZoneAllocator<_Key, _Tp, less<_Key>, T> {
    #[inline]
    pub unsafe fn assign(this: *mut Self, __m: *const Self) -> *mut Self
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
        > as Assign_2>::assign(&raw mut (*this).__tree, &raw const (*__m).__tree);
        this
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, __m: *mut Self) {
        __tree_2::construct_move(&raw mut (*this).__tree, &raw mut (*__m).__tree);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn insert_pair_3<U: Copy, V: Copy>(
        this: *mut Self,
        __v: *mut pair<_Key, _Tp>,
    ) -> pair<__map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut T>>, bool>
    where
        unique_ptr_2<T, __tree_node_destructor<ZoneAllocator<T>>>: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImpl<
                _Key,
                *mut pair<_Key, _Tp>,
                __value_type<_Key, _Tp>,
                T,
                *mut pair<_Key, _Tp>,
                pair<__tree_iterator<__value_type<_Key, _Tp>, *mut T>, bool>,
                pair<_Key, _Tp>,
            >,
        __tree_2<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >: FindEqualAstRawString<_Key, U, V> + FindEqualAstRawString<pair<_Key, _Tp>, (), ()>,
        T: ConstructWithNa<*mut ZoneAllocator<T>, pair<_Key, _Tp>, ZoneAllocator<T>, pair<_Key, _Tp>>
            + GetValue<pair<_Key, _Tp>>,
    {
        pair::<__map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut T>>, bool>::from_pair(__tree_2::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >::__emplace_unique_5::<
            pair<_Key, _Tp>,
            _Key,
            U,
            V,
            (),
            (),
        >(
            &raw mut (*this).__tree,
            __v,
        ))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn index_copy(this: *mut Self, __k: *const _Key) -> *mut _Tp
    where
        unique_ptr_2<T, __tree_node_destructor<ZoneAllocator<T>>>: rt::Destroy,
        T: GetValue<pair<_Key, _Tp>>,
        __priority_tag_1: TryKeyExtractionImplWithPc<
                _Key,
                *const piecewise_construct_t,
                tuple_1<*const _Key>,
                *mut tuple_0,
                _Tp,
                T,
                *const piecewise_construct_t,
                *mut tuple_1<*const _Key>,
                *mut tuple_0,
                pair<__tree_iterator<__value_type<_Key, _Tp>, *mut T>, bool>,
                tuple_0,
            >,
        __tree_2<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >: FindEqualAstRawString<_Key, (), ()> + FindEqualAstRawString<pair<_Key, _Tp>, (), ()>,
        *mut T: ConstructAtI32PiecewiseConstructT<
                *mut ZoneAllocator<T>,
                piecewise_construct_t,
                tuple_1<*const _Key>,
                tuple_0,
                *mut ZoneAllocator<T>,
                *const piecewise_construct_t,
                tuple_1<*const _Key>,
                tuple_0,
                (),
                0,
            >,
    {
        &raw mut (*__tree_iterator::<__value_type<_Key, _Tp>, *mut T>::arrow(
            &__tree_2::<
                __value_type<_Key, _Tp>,
                __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
                ZoneAllocator<pair<_Key, _Tp>>,
                ZoneAllocator<T>,
            >::__emplace_unique_piecewise_construct_t::<tuple_1<*const _Key>, tuple_0, (), ()>(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_with_arg::<_, tuple_1<*const _Key>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn index(this: *mut Self, __k: *mut _Key) -> *mut _Tp
    where
        unique_ptr_2<T, __tree_node_destructor<ZoneAllocator<T>>>: rt::Destroy,
        T: GetValue<pair<_Key, _Tp>>,
        __priority_tag_1: TryKeyExtractionImplWithPc<
                _Key,
                *const piecewise_construct_t,
                tuple_1_2<*mut _Key>,
                *mut tuple_0,
                _Tp,
                T,
                *const piecewise_construct_t,
                *mut tuple_1_2<*mut _Key>,
                *mut tuple_0,
                pair<__tree_iterator<__value_type<_Key, _Tp>, *mut T>, bool>,
                tuple_0,
            >,
        __tree_2<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >: FindEqualAstRawString<_Key, (), ()> + FindEqualAstRawString<pair<_Key, _Tp>, (), ()>,
        *mut T: ConstructAtI32PiecewiseConstructT<
                *mut ZoneAllocator<T>,
                piecewise_construct_t,
                tuple_1_2<*mut _Key>,
                tuple_0,
                *mut ZoneAllocator<T>,
                *const piecewise_construct_t,
                tuple_1_2<*mut _Key>,
                tuple_0,
                (),
                0,
            >,
    {
        &raw mut (*__tree_iterator::<__value_type<_Key, _Tp>, *mut T>::arrow(
            &__tree_2::<
                __value_type<_Key, _Tp>,
                __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
                ZoneAllocator<pair<_Key, _Tp>>,
                ZoneAllocator<T>,
            >::__emplace_unique_piecewise_construct_t::<tuple_1_2<*mut _Key>, tuple_0, (), ()>(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_2::<_Key, _, tuple_1_2<*mut _Key>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl<_Key: Copy, _Tp: Copy, _Compare: Copy> map<_Key, _Tp, _Compare, allocator<pair<_Key, _Tp>>> {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, __m: *mut Self) -> *mut Self
    where
        __tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            allocator<pair<_Key, _Tp>>,
        >: MoveAssign,
    {
        __tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            allocator<pair<_Key, _Tp>>,
        >::assign_move(&raw mut (*this).__tree, &raw mut (*__m).__tree);
        this
    }

    #[inline]
    pub unsafe fn destroy<T: Copy, U: Copy>(this: *mut Self)
    where
        __tree_deleter<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            allocator<pair<_Key, _Tp>>,
            allocator<T>,
        >: memory::Call<T, U>,
    {
        __tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            allocator<pair<_Key, _Tp>>,
        >::destroy_7::<T, U>(&raw mut (*this).__tree);
    }

    #[inline]
    pub unsafe fn destroy_5(this: *mut Self)
    where
        _Tp: Dtor<(), (), (), 0, 0, 0>,
        _Key: Dtor<(), (), (), 0, 0, 0>,
    {
        __tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            allocator<pair<_Key, _Tp>>,
        >::destroy_8(&raw mut (*this).__tree);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn insert_pair_pair_move<T: Copy, U: Copy>(
        this: *mut Self,
        __p: *mut pair<_Key, _Tp>,
    ) -> pair<__map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut T>>, bool>
    where
        unique_ptr_2<T, __tree_node_destructor<allocator<T>>>: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImpl<
                _Key,
                *mut pair<_Key, _Tp>,
                __value_type<_Key, _Tp>,
                T,
                pair<_Key, _Tp>,
                pair<__tree_iterator<__value_type<_Key, _Tp>, *mut T>, bool>,
                pair<_Key, _Tp>,
            >,
        __tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            allocator<pair<_Key, _Tp>>,
        >: FindEqual<_Key, U, ()>
            + ConstructNode<pair<_Key, _Tp>, unique_ptr_2<T, __tree_node_destructor<allocator<T>>>, pair<_Key, _Tp>>
            + FindEqual<pair<_Key, _Tp>, (), ()>,
        T: GetValue<pair<_Key, _Tp>>,
    {
        pair::<__map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut T>>, bool>::from_pair(__tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            allocator<pair<_Key, _Tp>>,
        >::__emplace_unique::<
            pair<_Key, _Tp>,
            pair<_Key, _Tp>,
            T,
            _Key,
            U,
            allocator<T>,
        >(
            &raw mut (*this).__tree,
            __p,
        ))
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn insert_pair_pair_move_2(
        this: *mut Self,
        __p: *mut pair<_Key, _Tp>,
    ) -> pair<
        __map_iterator<
            __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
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
        >: FindEqual<_Key, (), ()>
            + ConstructNodeI32<
                *mut pair<_Key, _Tp>,
                unique_ptr_2<
                    __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
                    __tree_node_destructor<allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
                >,
                pair<_Key, _Tp>,
            >,
    {
        pair::<
            __map_iterator<
                __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
            >,
            bool,
        >::from_pair::<
            __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >(__tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            allocator<pair<_Key, _Tp>>,
        >::__emplace_unique_pair(&raw mut (*this).__tree, __p))
    }

    pub unsafe fn index_copy(this: *mut Self, __k: *const _Key) -> *mut _Tp
    where
        unique_ptr_2<
            __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImplWithPc<
                _Key,
                *const piecewise_construct_t,
                tuple_1<*const _Key>,
                *mut tuple_0,
                _Tp,
                __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
                *const piecewise_construct_t,
                *mut tuple_1<*const _Key>,
                *mut tuple_0,
                pair<
                    __tree_iterator<
                        __value_type<_Key, _Tp>,
                        *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
                    >,
                    bool,
                >,
                tuple_0,
            >,
        __tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            allocator<pair<_Key, _Tp>>,
        >: FindEqual<_Key, (), ()>
            + ConstructNodePiecewiseConstructT<
                tuple_1<*const _Key>,
                tuple_0,
                unique_ptr_2<
                    __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
                    __tree_node_destructor<allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
                >,
                (),
            > + FindEqual<pair<_Key, _Tp>, (), ()>,
    {
        &raw mut (*__tree_iterator::arrow(
            &__tree::<
                __value_type<_Key, _Tp>,
                __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
                allocator<pair<_Key, _Tp>>,
            >::__emplace_unique_tuple::<
                tuple_1<*const _Key>,
                tuple_0,
                (),
                (),
                unique_ptr_2<
                    __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
                    __tree_node_destructor<allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
                >,
                (),
                (),
            >(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_with_arg::<_, tuple_1<*const _Key>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }

    pub unsafe fn index<T: Copy, U: Copy, V: Copy>(this: *mut Self, __k: *mut _Key) -> *mut _Tp
    where
        T: rt::Destroy
            + Get<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>
            + Release<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>
            + tree::Arrow<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        __priority_tag_1: TryKeyExtractionImplWithPc<
                _Key,
                *const piecewise_construct_t,
                tuple_1_2<*mut _Key>,
                *mut tuple_0,
                _Tp,
                __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
                *const piecewise_construct_t,
                *mut tuple_1_2<*mut _Key>,
                *mut tuple_0,
                pair<
                    __tree_iterator<
                        __value_type<_Key, _Tp>,
                        *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
                    >,
                    bool,
                >,
                tuple_0,
            >,
        __tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            allocator<pair<_Key, _Tp>>,
        >: FindEqual<_Key, (), ()>
            + ConstructNodePiecewiseConstructT<tuple_1_2<*mut _Key>, tuple_0, T, U>
            + FindEqual<pair<_Key, _Tp>, V, ()>,
    {
        &raw mut (*__tree_iterator::arrow(
            &__tree::<
                __value_type<_Key, _Tp>,
                __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
                allocator<pair<_Key, _Tp>>,
            >::__emplace_unique_tuple::<tuple_1_2<*mut _Key>, tuple_0, (), (), T, U, V>(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_2::<_Key, _, tuple_1_2<*mut _Key>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

#[cfg(feature = "v8")]
impl<_Key: Copy, _Tp: Copy, _Compare: Copy>
    MapPairZoneAllocator<_Key, _Tp, _Compare, __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>
{
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        __tree_2::destroy::<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>(&raw mut (*this).__tree);
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __tree_2::size(&raw const (*this).__tree) == 0 }

    #[inline]
    pub unsafe fn insert_pair<T: Copy, U: Copy>(
        this: *mut Self,
        __p: *mut pair<_Key, _Tp>,
    ) -> pair<
        __map_iterator<
            __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >,
        bool,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImpl<
                _Key,
                *mut pair<_Key, _Tp>,
                __value_type<_Key, _Tp>,
                __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
                *mut pair<_Key, _Tp>,
                pair<
                    __tree_iterator<
                        __value_type<_Key, _Tp>,
                        *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
                    >,
                    bool,
                >,
                pair<_Key, _Tp>,
            >,
        __tree_2<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >: FindEqualAstRawString<_Key, T, U> + FindEqualAstRawString<pair<_Key, _Tp>, (), ()>,
    {
        pair::<
            __map_iterator<
                __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
            >,
            bool,
        >::from_pair(__tree_2::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >::__emplace_unique_pair::<T, U>(&raw mut (*this).__tree, __p))
    }

    #[inline]
    pub unsafe fn insert<_Pp: Copy, T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        __p: *mut pair<_Key, _Tp>,
    ) -> pair<
        __map_iterator<
            __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >,
        bool,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImpl<
                _Key,
                *mut pair<_Key, _Tp>,
                __value_type<_Key, _Tp>,
                __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
                *mut pair<_Key, _Tp>,
                pair<
                    __tree_iterator<
                        __value_type<_Key, _Tp>,
                        *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
                    >,
                    bool,
                >,
                _Pp,
            >,
        __tree_2<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >: FindEqualAstRawString<_Key, T, U>
            + ConstructNodeI32Copy<*mut pair<_Key, _Tp>, __value_type<_Key, _Tp>, pair<_Key, _Tp>, _Pp>
            + FindEqualAstRawString<pair<_Key, _Tp>, V, ()>,
    {
        pair::<
            __map_iterator<
                __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
            >,
            bool,
        >::from_pair(__tree_2::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >::__emplace_unique::<_Pp, *mut pair<_Key, _Tp>, _Key, T, U, V>(
            &raw mut (*this).__tree, __p
        ))
    }

    #[inline]
    pub unsafe fn insert_pair_2<T: Copy, U: Copy>(
        this: *mut Self,
        __v: *mut pair<_Key, _Tp>,
    ) -> pair<
        __map_iterator<
            __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >,
        bool,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImpl<
                _Key,
                *mut pair<_Key, _Tp>,
                __value_type<_Key, _Tp>,
                __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
                *mut pair<_Key, _Tp>,
                pair<
                    __tree_iterator<
                        __value_type<_Key, _Tp>,
                        *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
                    >,
                    bool,
                >,
                pair<_Key, _Tp>,
            >,
        __tree_2<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >: FindEqualAstRawString<_Key, T, U>
            + ConstructNodeI32Copy<*mut pair<_Key, _Tp>, __value_type<_Key, _Tp>, pair<_Key, _Tp>, pair<_Key, _Tp>>
            + FindEqualAstRawString<pair<_Key, _Tp>, (), ()>,
    {
        pair::<
            __map_iterator<
                __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
            >,
            bool,
        >::from_pair(__tree_2::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >::__emplace_unique::<pair<_Key, _Tp>, *mut pair<_Key, _Tp>, _Key, T, U, ()>(
            &raw mut (*this).__tree, __v
        ))
    }

    #[inline]
    pub unsafe fn erase(
        this: *mut Self,
        __p: __map_iterator<
            __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >,
    ) -> __map_iterator<
        __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
    > {
        __map_iterator::from___value_type(__tree_2::erase(
            &raw mut (*this).__tree,
            __tree_const_iterator::from___tree_iterator(__p.__i),
        ))
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self) { __tree_2::clear(&raw mut (*this).__tree); }
}

#[cfg(feature = "v8")]
impl<_Key: Copy, _Tp: Copy>
    MapPairZoneAllocator<_Key, _Tp, less<_Key>, __tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>
{
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { __tree_2::destroy_2(&raw mut (*this).__tree); }
}

#[cfg(not(feature = "libv8.so"))]
impl<_Key: Copy, T: Copy>
    map<_Key, vector<T, allocator<T>>, less<_Key>, allocator<pair<_Key, vector<T, allocator<T>>>>>
{
    #[inline]
    pub unsafe fn destroy_8(this: *mut Self)
    where
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        __tree::<
            __value_type<_Key, vector<T, allocator<T>>>,
            __map_value_compare<_Key, pair<_Key, vector<T, allocator<T>>>, less<_Key>>,
            allocator<pair<_Key, vector<T, allocator<T>>>>,
        >::destroy_6(&raw mut (*this).__tree);
    }
}

impl<_Key: Copy, T: Copy>
    map<_Key, unique_ptr<T, default_delete<T>>, less<_Key>, allocator<pair<_Key, unique_ptr<T, default_delete<T>>>>>
{
    #[inline]
    pub unsafe fn destroy_8(this: *mut Self)
    where
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        __tree::<
            __value_type<_Key, unique_ptr<T, default_delete<T>>>,
            __map_value_compare<_Key, pair<_Key, unique_ptr<T, default_delete<T>>>, less<_Key>>,
            allocator<pair<_Key, unique_ptr<T, default_delete<T>>>>,
        >::destroy_10(&raw mut (*this).__tree);
    }

    #[inline]
    pub unsafe fn destroy_9(this: *mut Self)
    where
        T: Dtor<(), (), (), 0, 0, 0>,
        _Key: Dtor<(), (), (), 0, 0, 0>,
    {
        __tree::<
            __value_type<_Key, unique_ptr<T, default_delete<T>>>,
            __map_value_compare<_Key, pair<_Key, unique_ptr<T, default_delete<T>>>, less<_Key>>,
            allocator<pair<_Key, unique_ptr<T, default_delete<T>>>>,
        >::destroy_11(&raw mut (*this).__tree);
    }

    #[inline]
    pub unsafe fn erase_value_4(this: *mut Self, __k: *const _Key) -> usize
    where
        __tree<
            __value_type<_Key, unique_ptr<T, default_delete<T>>>,
            __map_value_compare<_Key, pair<_Key, unique_ptr<T, default_delete<T>>>, less<_Key>>,
            allocator<pair<_Key, unique_ptr<T, default_delete<T>>>>,
        >: FindEqual<_Key, (), ()>,
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        __tree::<
            __value_type<_Key, unique_ptr<T, default_delete<T>>>,
            __map_value_compare<_Key, pair<_Key, unique_ptr<T, default_delete<T>>>, less<_Key>>,
            allocator<pair<_Key, unique_ptr<T, default_delete<T>>>>,
        >::__erase_unique_3(&raw mut (*this).__tree, __k)
    }

    #[inline]
    pub unsafe fn clear_4(this: *mut Self)
    where
        T: Dtor<(), (), (), 0, 0, 0>,
        _Key: Dtor<(), (), (), 0, 0, 0>,
    {
        __tree::<
            __value_type<_Key, unique_ptr<T, default_delete<T>>>,
            __map_value_compare<_Key, pair<_Key, unique_ptr<T, default_delete<T>>>, less<_Key>>,
            allocator<pair<_Key, unique_ptr<T, default_delete<T>>>>,
        >::clear_4(&raw mut (*this).__tree);
    }
}

#[cfg(feature = "shell")]
impl<T: Copy>
    map<
        pair<string, ModuleType>,
        Global<T>,
        less<pair<string, ModuleType>>,
        allocator<pair<pair<string, ModuleType>, Global<T>>>,
    >
{
    #[inline]
    pub unsafe fn destroy_4(this: *mut Self) {
        __tree::<
            __value_type<pair<string, ModuleType>, Global<T>>,
            __map_value_compare<
                pair<string, ModuleType>,
                pair<pair<string, ModuleType>, Global<T>>,
                less<pair<string, ModuleType>>,
            >,
            allocator<pair<pair<string, ModuleType>, Global<T>>>,
        >::destroy_2(&raw mut (*this).__tree);
    }
}

impl<_Tp: Copy> map<string, _Tp, less<string>, allocator<pair<string, _Tp>>> {
    #[inline]
    pub unsafe fn destroy_4(this: *mut Self) {
        __tree::<
            __value_type<string, _Tp>,
            __map_value_compare<string, pair<string, _Tp>, less<string>>,
            allocator<pair<string, _Tp>>,
        >::destroy_2(&raw mut (*this).__tree);
    }

    #[inline]
    pub unsafe fn destroy_6(this: *mut Self)
    where
        _Tp: Dtor<(), (), (), 0, 0, 0>,
    {
        __tree::<
            __value_type<string, _Tp>,
            __map_value_compare<string, pair<string, _Tp>, less<string>>,
            allocator<pair<string, _Tp>>,
        >::destroy_3(&raw mut (*this).__tree);
    }

    #[inline]
    pub unsafe fn at_i8<const N: usize>(this: *const Self, __arg: *const [i8; N]) -> *const _Tp {
        let __child = __tree::__find_equal(&raw const (*this).__tree, __arg).second;
        if (*__child).is_null() {
            __throw_out_of_range_2(c"map::at:  key not found".as_ptr());
        }
        &raw const (*__tree_node::__get_value(__static_fancy_pointer_cast::<
            _,
            __tree_node<__value_type<string, _Tp>, pair<string, _Tp>>,
        >(*__child)))
        .second
    }

    #[inline]
    pub unsafe fn emplace_2<_Args0: Copy, _Args1: Copy, T: Copy, U: Copy>(
        this: *mut Self,
        __args: _Args0,
        __args_2: T,
    ) -> pair<
        __map_iterator<
            __tree_iterator<__value_type<string, _Tp>, *mut __tree_node<__value_type<string, _Tp>, pair<string, _Tp>>>,
        >,
        bool,
    >
    where
        __priority_tag_1: TryKeyExtractionImplEmplaceUniqueClosureWithArg1<
                _Tp,
                _Args0,
                _Args1,
                T,
                pair<
                    __tree_iterator<
                        __value_type<string, _Tp>,
                        *mut __tree_node<__value_type<string, _Tp>, pair<string, _Tp>>,
                    >,
                    bool,
                >,
                TreeEmplaceUniqueClosureStringPair<
                    __value_type<string, _Tp>,
                    __map_value_compare<string, pair<string, _Tp>, less<string>>,
                    allocator<pair<string, _Tp>>,
                    _Args0,
                    _Args1,
                >,
                TreeEmplaceUniqueClosureStringPair_2<
                    __value_type<string, _Tp>,
                    __map_value_compare<string, pair<string, _Tp>, less<string>>,
                    allocator<pair<string, _Tp>>,
                    _Args0,
                    _Args1,
                >,
                U,
            >,
    {
        pair::<
            __map_iterator<
                __tree_iterator<
                    __value_type<string, _Tp>,
                    *mut __tree_node<__value_type<string, _Tp>, pair<string, _Tp>>,
                >,
            >,
            bool,
        >::from_pair::<
            __tree_iterator<__value_type<string, _Tp>, *mut __tree_node<__value_type<string, _Tp>, pair<string, _Tp>>>,
        >(__tree::<
            __value_type<string, _Tp>,
            __map_value_compare<string, pair<string, _Tp>, less<string>>,
            allocator<pair<string, _Tp>>,
        >::__emplace_unique_3::<_Args0, _Args1, T, U>(&raw mut (*this).__tree, __args, __args_2))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn insert_pair_string_pair(
        this: *mut Self,
        __p: *mut pair<string, _Tp>,
    ) -> pair<
        __map_iterator<
            __tree_iterator<__value_type<string, _Tp>, *mut __tree_node<__value_type<string, _Tp>, pair<string, _Tp>>>,
        >,
        bool,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<string, _Tp>, pair<string, _Tp>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<string, _Tp>, pair<string, _Tp>>>>,
        >: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImpl<
                string,
                *mut pair<string, _Tp>,
                __value_type<string, _Tp>,
                __tree_node<__value_type<string, _Tp>, pair<string, _Tp>>,
                *mut pair<string, _Tp>,
                pair<
                    __tree_iterator<
                        __value_type<string, _Tp>,
                        *mut __tree_node<__value_type<string, _Tp>, pair<string, _Tp>>,
                    >,
                    bool,
                >,
                pair<string, _Tp>,
            >,
        _Tp: NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        pair::<
            __map_iterator<
                __tree_iterator<
                    __value_type<string, _Tp>,
                    *mut __tree_node<__value_type<string, _Tp>, pair<string, _Tp>>,
                >,
            >,
            bool,
        >::from_pair(__tree::<
            __value_type<string, _Tp>,
            __map_value_compare<string, pair<string, _Tp>, less<string>>,
            allocator<pair<string, _Tp>>,
        >::__emplace_unique_string_pair(&raw mut (*this).__tree, __p))
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn insert_string<T: Copy>(
        this: *mut Self,
        __v: *mut pair<string, _Tp>,
    ) -> pair<
        __map_iterator<
            __tree_iterator<__value_type<string, _Tp>, *mut __tree_node<__value_type<string, _Tp>, pair<string, _Tp>>>,
        >,
        bool,
    >
    where
        T: rt::Destroy
            + Get<__tree_node<__value_type<string, _Tp>, pair<string, _Tp>>>
            + Release<__tree_node<__value_type<string, _Tp>, pair<string, _Tp>>>,
        __tree<
            __value_type<string, _Tp>,
            __map_value_compare<string, pair<string, _Tp>, less<string>>,
            allocator<pair<string, _Tp>>,
        >: ConstructNodeI32<*mut pair<string, _Tp>, T, pair<string, _Tp>>,
    {
        pair::<
            __map_iterator<
                __tree_iterator<
                    __value_type<string, _Tp>,
                    *mut __tree_node<__value_type<string, _Tp>, pair<string, _Tp>>,
                >,
            >,
            bool,
        >::from_pair::<
            __tree_iterator<__value_type<string, _Tp>, *mut __tree_node<__value_type<string, _Tp>, pair<string, _Tp>>>,
        >(__tree::__emplace_unique_6::<pair<string, _Tp>, _, T>(&raw mut (*this).__tree, __v))
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn find_mut_string(
        this: *mut Self,
        __k: *const string,
    ) -> __map_iterator<
        __tree_iterator<__value_type<string, _Tp>, *mut __tree_node<__value_type<string, _Tp>, pair<string, _Tp>>>,
    > {
        __map_iterator::from___value_type(__tree::find_mut_string(&raw mut (*this).__tree, __k))
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn find_string(
        this: *const Self,
        __k: *const string,
    ) -> __map_const_iterator<
        __tree_const_iterator<
            __value_type<string, _Tp>,
            *mut __tree_node<__value_type<string, _Tp>, pair<string, _Tp>>,
        >,
    > {
        __map_const_iterator::from___value_type(__tree::find_string(&raw const (*this).__tree, __k))
    }

    pub unsafe fn index_copy_string_2(this: *mut Self, __k: *const string) -> *mut _Tp
    where
        unique_ptr_2<
            __tree_node<__value_type<string, _Tp>, pair<string, _Tp>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<string, _Tp>, pair<string, _Tp>>>>,
        >: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImplWithPc<
                string,
                *const piecewise_construct_t,
                tuple_1<*const string>,
                *mut tuple_0,
                _Tp,
                __tree_node<__value_type<string, _Tp>, pair<string, _Tp>>,
                *const piecewise_construct_t,
                *mut tuple_1<*const string>,
                *mut tuple_0,
                pair<
                    __tree_iterator<
                        __value_type<string, _Tp>,
                        *mut __tree_node<__value_type<string, _Tp>, pair<string, _Tp>>,
                    >,
                    bool,
                >,
                tuple_0,
            >,
        __tree<
            __value_type<string, _Tp>,
            __map_value_compare<string, pair<string, _Tp>, less<string>>,
            allocator<pair<string, _Tp>>,
        >: ConstructNodePiecewiseConstructT<
                tuple_1<*const string>,
                tuple_0,
                unique_ptr_2<
                    __tree_node<__value_type<string, _Tp>, pair<string, _Tp>>,
                    __tree_node_destructor<allocator<__tree_node<__value_type<string, _Tp>, pair<string, _Tp>>>>,
                >,
                (),
            >,
    {
        &raw mut (*__tree_iterator::arrow(
            &__tree::<
                __value_type<string, _Tp>,
                __map_value_compare<string, pair<string, _Tp>, less<string>>,
                allocator<pair<string, _Tp>>,
            >::__emplace_unique_tuple::<
                tuple_1<*const string>,
                tuple_0,
                (),
                (),
                unique_ptr_2<
                    __tree_node<__value_type<string, _Tp>, pair<string, _Tp>>,
                    __tree_node_destructor<allocator<__tree_node<__value_type<string, _Tp>, pair<string, _Tp>>>>,
                >,
                (),
                LazySynthThreeWayComparatorMapValueComparePair<
                    __map_value_compare<string, pair<string, _Tp>, LessVoid>,
                    pair<string, _Tp>,
                    __lazy_synth_three_way_comparator<LessVoid, string, string>,
                >,
            >(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_with_arg::<_, tuple_1<*const string>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }

    pub unsafe fn index_copy_string_3(this: *mut Self, __k: *const string) -> *mut _Tp
    where
        unique_ptr_2<
            __tree_node<__value_type<string, _Tp>, pair<string, _Tp>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<string, _Tp>, pair<string, _Tp>>>>,
        >: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImplWithPc<
                string,
                *const piecewise_construct_t,
                tuple_1<*const string>,
                *mut tuple_0,
                _Tp,
                __tree_node<__value_type<string, _Tp>, pair<string, _Tp>>,
                *const piecewise_construct_t,
                *mut tuple_1<*const string>,
                *mut tuple_0,
                pair<
                    __tree_iterator<
                        __value_type<string, _Tp>,
                        *mut __tree_node<__value_type<string, _Tp>, pair<string, _Tp>>,
                    >,
                    bool,
                >,
                tuple_0,
            >,
        __tree<
            __value_type<string, _Tp>,
            __map_value_compare<string, pair<string, _Tp>, less<string>>,
            allocator<pair<string, _Tp>>,
        >: ConstructNodePiecewiseConstructT<
                tuple_1<*const string>,
                tuple_0,
                unique_ptr_2<
                    __tree_node<__value_type<string, _Tp>, pair<string, _Tp>>,
                    __tree_node_destructor<allocator<__tree_node<__value_type<string, _Tp>, pair<string, _Tp>>>>,
                >,
                *const string,
            >,
    {
        &raw mut (*__tree_iterator::arrow(
            &__tree::<
                __value_type<string, _Tp>,
                __map_value_compare<string, pair<string, _Tp>, less<string>>,
                allocator<pair<string, _Tp>>,
            >::__emplace_unique_tuple::<
                tuple_1<*const string>,
                tuple_0,
                (),
                (),
                unique_ptr_2<
                    __tree_node<__value_type<string, _Tp>, pair<string, _Tp>>,
                    __tree_node_destructor<allocator<__tree_node<__value_type<string, _Tp>, pair<string, _Tp>>>>,
                >,
                *const string,
                LazySynthThreeWayComparatorMapValueComparePair<
                    __map_value_compare<string, pair<string, _Tp>, LessVoid>,
                    pair<string, _Tp>,
                    __lazy_synth_three_way_comparator<LessVoid, string, string>,
                >,
            >(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_with_arg::<_, tuple_1<*const string>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }

    #[cfg(feature = "torque_base")]
    pub unsafe fn index_copy_string_4(this: *mut Self, __k: *const string) -> *mut _Tp
    where
        unique_ptr_2<
            __tree_node<__value_type<string, _Tp>, pair<string, _Tp>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<string, _Tp>, pair<string, _Tp>>>>,
        >: rt::Destroy,
        __tree_node<__value_type<string, _Tp>, pair<string, _Tp>>: ConstructWithNaFn<
                string,
                allocator<__tree_node<__value_type<string, _Tp>, pair<string, _Tp>>>,
                tuple_1<*const string>,
            >,
    {
        &raw mut (*__tree_iterator::arrow(
            &__tree::<
                __value_type<string, _Tp>,
                __map_value_compare<string, pair<string, _Tp>, less<string>>,
                allocator<pair<string, _Tp>>,
            >::__emplace_unique_string_tuple_piecewise_construct_t(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_with_arg::<_, tuple_1<*const string>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }

    #[cfg(feature = "torque_base")]
    pub unsafe fn index_copy_string(this: *mut Self, __k: *const string) -> *mut _Tp
    where
        unique_ptr_2<
            __tree_node<__value_type<string, _Tp>, pair<string, _Tp>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<string, _Tp>, pair<string, _Tp>>>>,
        >: rt::Destroy,
        _Tp: v8_maybe::New,
    {
        &raw mut (*__tree_iterator::arrow(
            &__tree::<
                __value_type<string, _Tp>,
                __map_value_compare<string, pair<string, _Tp>, less<string>>,
                allocator<pair<string, _Tp>>,
            >::__emplace_unique_tuple_tuple::<
                tuple_1<*const string>,
                unique_ptr_2<
                    __tree_node<__value_type<string, _Tp>, pair<string, _Tp>>,
                    __tree_node_destructor<allocator<__tree_node<__value_type<string, _Tp>, pair<string, _Tp>>>>,
                >,
                *const string,
            >(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_with_arg::<_, tuple_1<*const string>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }

    pub unsafe fn at_string(this: *const Self, __k: *const string) -> *const _Tp {
        let __child = __tree::__find_equal(&raw const (*this).__tree, __k).second;
        if (*__child).is_null() {
            __throw_out_of_range_2(c"map::at:  key not found".as_ptr());
        }
        &raw const (*__tree_node::__get_value(__static_fancy_pointer_cast::<
            _,
            __tree_node<__value_type<string, _Tp>, pair<string, _Tp>>,
        >(*__child)))
        .second
    }
}

#[cfg(feature = "torque_base")]
impl<T: Copy>
    map<SourceId, vector<T, allocator<T>>, less<SourceId>, allocator<pair<SourceId, vector<T, allocator<T>>>>>
{
    #[inline]
    pub unsafe fn destroy_4(this: *mut Self) {
        __tree::<
            __value_type<SourceId, vector<T, allocator<T>>>,
            __map_value_compare<SourceId, pair<SourceId, vector<T, allocator<T>>>, less<SourceId>>,
            allocator<pair<SourceId, vector<T, allocator<T>>>>,
        >::destroy_2(&raw mut (*this).__tree);
    }
}

impl MapStringBasicStringString {
    #[inline]
    pub unsafe fn begin_mut_3(this: *mut Self) -> MapIteratorStringConst {
        MapIteratorStringConst::from___value_type(TreeStringBasicStringString::begin_mut::<TreeNodeStringConst>(
            &raw mut (*this).__tree,
        ))
    }
}

impl<_Key: Copy, _Tp: Copy, _Allocator: Copy> map<_Key, _Tp, less<_Key>, _Allocator> {
    #[inline]
    pub unsafe fn begin(
        this: *const Self,
    ) -> __map_const_iterator<
        __tree_const_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
    > {
        __map_const_iterator::from___value_type(__tree::begin::<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>(
            &raw const (*this).__tree,
        ))
    }

    #[inline]
    pub unsafe fn end(
        this: *const Self,
    ) -> __map_const_iterator<
        __tree_const_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
    > {
        __map_const_iterator::from___value_type(__tree::end::<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>(
            &raw const (*this).__tree,
        ))
    }

    #[inline]
    pub unsafe fn rbegin_mut(
        this: *mut Self,
    ) -> reverse_iterator<
        __map_iterator<
            __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >,
    > {
        reverse_iterator::<
            __map_iterator<
                __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
            >,
        >::new(Self::end_mut(this))
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __tree::size(&raw const (*this).__tree) == 0 }

    #[inline]
    pub unsafe fn emplace<_Args0: Copy, _Args1: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        this: *mut Self,
        __args: T,
        __args_2: U,
    ) -> pair<__map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut V>>, bool>
    where
        __tree<__value_type<_Key, _Tp>, __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>, _Allocator>:
            EmplaceUnique<T, U, _Key, _Tp, V, _Args0, _Args1, W, X, Y, Z>,
    {
        pair::<__map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut V>>, bool>::from_pair(<__tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            _Allocator,
        > as EmplaceUnique<
            T,
            U,
            _Key,
            _Tp,
            V,
            _Args0,
            _Args1,
            W,
            X,
            Y,
            Z,
        >>::__emplace_unique(
            &raw mut (*this).__tree,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn erase_value<T: Copy, U: Copy>(this: *mut Self, __k: *const _Key) -> usize
    where
        __tree<__value_type<_Key, _Tp>, __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>, _Allocator>:
            FindEqual<_Key, (), ()>,
        U: Deallocate<T>,
    {
        __tree::<__value_type<_Key, _Tp>, __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>, _Allocator>::__erase_unique::<_Key, T, U>(&raw mut (*this).__tree, __k)
    }

    #[inline]
    pub unsafe fn swap(this: *mut Self, __m: *mut Self) {
        __tree::<__value_type<_Key, _Tp>, __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>, _Allocator>::swap(
            &raw mut (*this).__tree,
            &raw mut (*__m).__tree,
        );
    }

    #[inline]
    pub unsafe fn lower_bound<T: Copy, U: Copy>(
        this: *mut Self,
        __k: *const _Key,
    ) -> __map_iterator<
        __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
    >
    where
        __tree<__value_type<_Key, _Tp>, __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>, _Allocator>:
            LowerUpperBoundUniqueImpl<_Key, T, U>,
    {
        __map_iterator::from___value_type(__tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            _Allocator,
        >::__lower_bound_unique::<_Key, pair<_Key, _Tp>, T, U>(
            &raw mut (*this).__tree, __k
        ))
    }

    #[inline]
    pub unsafe fn upper_bound<T: Copy, U: Copy>(
        this: *const Self,
        __k: *const _Key,
    ) -> __map_const_iterator<__tree_const_iterator<__value_type<_Key, _Tp>, *mut T>>
    where
        __tree<__value_type<_Key, _Tp>, __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>, _Allocator>:
            UpperBoundUnique<_Key, __value_type<_Key, _Tp>, T, U>,
    {
        __map_const_iterator::from___value_type(<__tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            _Allocator,
        > as UpperBoundUnique<_Key, __value_type<_Key, _Tp>, T, U>>::__upper_bound_unique(
            &raw const (*this).__tree,
            __k,
        ))
    }
}

impl<_Key: Copy, _Compare: Copy> map<_Key, _Key, _Compare, allocator<pair<_Key, _Key>>> {
    #[inline]
    pub unsafe fn end_2(
        this: *const Self,
    ) -> __map_const_iterator<
        __tree_const_iterator<__value_type<_Key, _Key>, *mut __tree_node<__value_type<_Key, _Key>, pair<_Key, _Key>>>,
    > {
        __map_const_iterator::from___value_type(__tree::end::<__tree_node<__value_type<_Key, _Key>, pair<_Key, _Key>>>(
            &raw const (*this).__tree,
        ))
    }
}

#[cfg(feature = "torque_base")]
impl JsonObject {
    #[inline]
    pub unsafe fn at_i8_2<const N: usize>(this: *const Self, __arg: *const [i8; N]) -> *const JsonValue {
        let __child = TreeJsonValue::__find_equal_i8(&raw const (*this).__tree, __arg).second;
        if (*__child).is_null() {
            {
                __throw_out_of_range(c"map::at:  key not found".as_ptr());
                return rt::nothing();
            };
        }
        &raw const (*TreeNodeJsonValue::__get_value(__static_fancy_pointer_cast::<_, TreeNodeJsonValue>(*__child)))
            .second
    }
}

#[cfg(feature = "v8")]
impl<_Key: Copy, _Tp: Copy>
    MapPairZoneAllocator<_Key, _Tp, less<_Key>, __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>
{
    #[inline]
    pub unsafe fn emplace_ref<_Args1: Copy, T: Copy, U: Copy>(
        this: *mut Self,
        __args: *mut _Key,
        __args_2: _Args1,
    ) -> pair<
        __map_iterator<
            __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >,
        bool,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImplWithArg1<
                _Key,
                *mut _Key,
                _Args1,
                _Tp,
                __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
                *mut _Key,
                _Args1,
                pair<
                    __tree_iterator<
                        __value_type<_Key, _Tp>,
                        *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
                    >,
                    bool,
                >,
                *mut _Key,
                _Args1,
            >,
        __tree_2<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >: FindEqualAstRawString<_Key, T, U> + FindEqualAstRawString<pair<_Key, _Tp>, (), ()>,
        *mut pair<_Key, _Tp>: ConstructAt<_Key, _Args1, *mut _Key, _Args1>,
    {
        pair::<
            __map_iterator<
                __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
            >,
            bool,
        >::from_pair(__tree_2::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >::__emplace_unique_ref::<_Args1, T, U>(&raw mut (*this).__tree, __args, __args_2))
    }

    #[inline]
    pub unsafe fn emplace_3<T: Copy, U: Copy>(
        this: *mut Self,
        __args: *const _Key,
        __args_2: *const _Tp,
    ) -> pair<
        __map_iterator<
            __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >,
        bool,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImplWithArg1<
                _Key,
                *const _Key,
                *const _Tp,
                _Tp,
                __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
                *const _Key,
                *const _Tp,
                pair<
                    __tree_iterator<
                        __value_type<_Key, _Tp>,
                        *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
                    >,
                    bool,
                >,
                *const _Key,
                *const _Tp,
            >,
        __tree_2<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >: FindEqualAstRawString<_Key, T, U> + FindEqualAstRawString<pair<_Key, _Tp>, (), ()>,
        *mut pair<_Key, _Tp>: ConstructAt<_Key, *const _Tp, *const _Key, *const _Tp>,
    {
        pair::<
            __map_iterator<
                __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
            >,
            bool,
        >::from_pair(__tree_2::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >::__emplace_unique_4::<T, U>(&raw mut (*this).__tree, __args, __args_2))
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy>
    MapPairZoneAllocator<MoveKey, _Tp, less<MoveKey>, __tree_node<__value_type<MoveKey, _Tp>, pair<MoveKey, _Tp>>>
{
    #[inline]
    pub unsafe fn emplace_move_key(
        this: *mut Self,
        __args: *mut pair<MoveKey, _Tp>,
    ) -> pair<
        __map_iterator<
            __tree_iterator<
                __value_type<MoveKey, _Tp>,
                *mut __tree_node<__value_type<MoveKey, _Tp>, pair<MoveKey, _Tp>>,
            >,
        >,
        bool,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<MoveKey, _Tp>, pair<MoveKey, _Tp>>,
            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<MoveKey, _Tp>, pair<MoveKey, _Tp>>>>,
        >: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImpl<
                MoveKey,
                *mut pair<MoveKey, _Tp>,
                __value_type<MoveKey, _Tp>,
                __tree_node<__value_type<MoveKey, _Tp>, pair<MoveKey, _Tp>>,
                *mut pair<MoveKey, _Tp>,
                pair<
                    __tree_iterator<
                        __value_type<MoveKey, _Tp>,
                        *mut __tree_node<__value_type<MoveKey, _Tp>, pair<MoveKey, _Tp>>,
                    >,
                    bool,
                >,
                pair<MoveKey, _Tp>,
            >,
    {
        pair::<
            __map_iterator<
                __tree_iterator<
                    __value_type<MoveKey, _Tp>,
                    *mut __tree_node<__value_type<MoveKey, _Tp>, pair<MoveKey, _Tp>>,
                >,
            >,
            bool,
        >::from_pair(__tree_2::<
            __value_type<MoveKey, _Tp>,
            __map_value_compare<MoveKey, pair<MoveKey, _Tp>, less<MoveKey>>,
            ZoneAllocator<pair<MoveKey, _Tp>>,
            ZoneAllocator<__tree_node<__value_type<MoveKey, _Tp>, pair<MoveKey, _Tp>>>,
        >::__emplace_unique::<pair<MoveKey, _Tp>, *mut pair<MoveKey, _Tp>, MoveKey, (), (), ()>(
            &raw mut (*this).__tree,
            __args,
        ))
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy>
    MapPairZoneAllocator<
        *mut TopLevelLiveRange,
        _Tp,
        less<*mut TopLevelLiveRange>,
        __tree_node<__value_type<*mut TopLevelLiveRange, _Tp>, pair<*mut TopLevelLiveRange, _Tp>>,
    >
{
    #[inline]
    pub unsafe fn emplace_top_level_live_range(
        this: *mut Self,
        __args: *mut pair<*mut TopLevelLiveRange, _Tp>,
    ) -> pair<
        __map_iterator<
            __tree_iterator<
                __value_type<*mut TopLevelLiveRange, _Tp>,
                *mut __tree_node<__value_type<*mut TopLevelLiveRange, _Tp>, pair<*mut TopLevelLiveRange, _Tp>>,
            >,
        >,
        bool,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<*mut TopLevelLiveRange, _Tp>, pair<*mut TopLevelLiveRange, _Tp>>,
            __tree_node_destructor<
                ZoneAllocator<
                    __tree_node<__value_type<*mut TopLevelLiveRange, _Tp>, pair<*mut TopLevelLiveRange, _Tp>>,
                >,
            >,
        >: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImpl<
                *mut TopLevelLiveRange,
                *mut pair<*mut TopLevelLiveRange, _Tp>,
                __value_type<*mut TopLevelLiveRange, _Tp>,
                __tree_node<__value_type<*mut TopLevelLiveRange, _Tp>, pair<*mut TopLevelLiveRange, _Tp>>,
                *mut pair<*mut TopLevelLiveRange, _Tp>,
                pair<
                    __tree_iterator<
                        __value_type<*mut TopLevelLiveRange, _Tp>,
                        *mut __tree_node<__value_type<*mut TopLevelLiveRange, _Tp>, pair<*mut TopLevelLiveRange, _Tp>>,
                    >,
                    bool,
                >,
                pair<*mut TopLevelLiveRange, _Tp>,
            >,
    {
        pair::<
            __map_iterator<
                __tree_iterator<
                    __value_type<*mut TopLevelLiveRange, _Tp>,
                    *mut __tree_node<__value_type<*mut TopLevelLiveRange, _Tp>, pair<*mut TopLevelLiveRange, _Tp>>,
                >,
            >,
            bool,
        >::from_pair(__tree_2::<
            __value_type<*mut TopLevelLiveRange, _Tp>,
            __map_value_compare<
                *mut TopLevelLiveRange,
                pair<*mut TopLevelLiveRange, _Tp>,
                less<*mut TopLevelLiveRange>,
            >,
            ZoneAllocator<pair<*mut TopLevelLiveRange, _Tp>>,
            ZoneAllocator<__tree_node<__value_type<*mut TopLevelLiveRange, _Tp>, pair<*mut TopLevelLiveRange, _Tp>>>,
        >::__emplace_unique_5::<
            pair<*mut TopLevelLiveRange, _Tp>,
            *mut TopLevelLiveRange,
            (),
            (),
            (),
            (),
        >(&raw mut (*this).__tree, __args))
    }
}

impl<_Tp: Copy, _Allocator: Copy> map<usize, _Tp, less<usize>, _Allocator> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_hint<_Args0: Copy, _Args1: Copy, T: Copy, U: Copy>(
        this: *mut Self,
        __p: __map_const_iterator<
            __tree_const_iterator<
                __value_type<usize, _Tp>,
                *mut __tree_node<__value_type<usize, _Tp>, pair<usize, _Tp>>,
            >,
        >,
        __args: T,
        __args_2: *mut _Tp,
    ) -> __map_iterator<
        __tree_iterator<__value_type<usize, _Tp>, *mut __tree_node<__value_type<usize, _Tp>, pair<usize, _Tp>>>,
    >
    where
        unique_ptr_2<__tree_node<__value_type<usize, _Tp>, pair<usize, _Tp>>, __tree_node_destructor<U>>: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImplWithArg1<
                usize,
                T,
                *mut _Tp,
                _Tp,
                __tree_node<__value_type<usize, _Tp>, pair<usize, _Tp>>,
                T,
                *mut _Tp,
                pair<
                    __tree_iterator<
                        __value_type<usize, _Tp>,
                        *mut __tree_node<__value_type<usize, _Tp>, pair<usize, _Tp>>,
                    >,
                    bool,
                >,
                _Args0,
                _Args1,
            >,
        __tree<__value_type<usize, _Tp>, __map_value_compare<usize, pair<usize, _Tp>, less<usize>>, _Allocator>:
            FindEqualWithHint<
                    __value_type<usize, _Tp>,
                    __tree_node<__value_type<usize, _Tp>, pair<usize, _Tp>>,
                    usize,
                    (),
                > + ConstructNodeU8<
                    T,
                    *mut _Tp,
                    unique_ptr_2<__tree_node<__value_type<usize, _Tp>, pair<usize, _Tp>>, __tree_node_destructor<U>>,
                    _Args0,
                    _Args1,
                > + FindEqualWithHint<
                    __value_type<usize, _Tp>,
                    __tree_node<__value_type<usize, _Tp>, pair<usize, _Tp>>,
                    pair<usize, _Tp>,
                    (),
                >,
    {
        __map_iterator::from___value_type(__tree::<__value_type<usize, _Tp>, __map_value_compare<usize, pair<usize, _Tp>, less<usize>>, _Allocator>::__emplace_hint_unique_usize_tree_const_iterator::<_Args0, _Args1, T, U>(&raw mut (*this).__tree, __p.__i, __args, __args_2).first)
    }

    #[inline]
    pub unsafe fn erase_with_usize<T: Copy>(
        this: *mut Self,
        __f: __map_const_iterator<
            __tree_const_iterator<
                __value_type<usize, _Tp>,
                *mut __tree_node<__value_type<usize, _Tp>, pair<usize, _Tp>>,
            >,
        >,
        __l: __map_const_iterator<
            __tree_const_iterator<
                __value_type<usize, _Tp>,
                *mut __tree_node<__value_type<usize, _Tp>, pair<usize, _Tp>>,
            >,
        >,
    ) -> __map_iterator<
        __tree_iterator<__value_type<usize, _Tp>, *mut __tree_node<__value_type<usize, _Tp>, pair<usize, _Tp>>>,
    >
    where
        T: Deallocate<__tree_node<__value_type<usize, _Tp>, pair<usize, _Tp>>>,
    {
        __map_iterator::from___value_type(__tree::<
            __value_type<usize, _Tp>,
            __map_value_compare<usize, pair<usize, _Tp>, less<usize>>,
            _Allocator,
        >::erase_with___tree_const_iterator::<pair<usize, _Tp>, T>(
            &raw mut (*this).__tree, __f.__i, __l.__i
        ))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn upper_bound_mut_usize_2(
        this: *mut Self,
        __k: *const usize,
    ) -> __map_iterator<
        __tree_iterator<__value_type<usize, _Tp>, *mut __tree_node<__value_type<usize, _Tp>, pair<usize, _Tp>>>,
    > {
        __map_iterator::from___value_type(__tree::__upper_bound_unique_mut_usize(&raw mut (*this).__tree, __k))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn upper_bound_mut_usize(
        this: *mut Self,
        __k: *const usize,
    ) -> __map_iterator<
        __tree_iterator<__value_type<usize, _Tp>, *mut __tree_node<__value_type<usize, _Tp>, pair<usize, _Tp>>>,
    > {
        __map_iterator::from___value_type(__tree::__upper_bound_unique_mut_usize_2(&raw mut (*this).__tree, __k))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn upper_bound_usize(
        this: *const Self,
        __k: *const usize,
    ) -> __map_const_iterator<
        __tree_const_iterator<__value_type<usize, _Tp>, *mut __tree_node<__value_type<usize, _Tp>, pair<usize, _Tp>>>,
    > {
        __map_const_iterator::from___value_type(__tree::__upper_bound_unique_usize_2(&raw const (*this).__tree, __k))
    }
}

#[cfg(feature = "v8")]
impl MapPairZoneAllocator<InstructionOperand, *mut Assessment, OperandAsKeyLess, TreeNodeAssessment> {
    #[inline]
    pub unsafe fn insert_instruction_operand<T: Copy>(
        this: *mut Self,
        __p: *mut pair<InstructionOperand, *mut T>,
    ) -> pair<MapIteratorAssessment, bool>
    where
        __priority_tag_1: TryKeyExtractionImpl<
                InstructionOperand,
                *mut pair<InstructionOperand, *mut T>,
                __value_type<InstructionOperand, *mut Assessment>,
                TreeNodeAssessment,
                *mut pair<InstructionOperand, *mut T>,
                PairInstructionOperandValueTypeAssessment,
                pair<InstructionOperand, *mut T>,
            >,
    {
        pair::<MapIteratorAssessment, bool>::from_pair(TreeAssessment::__emplace_unique_instruction_operand(
            &raw mut (*this).__tree,
            __p,
        ))
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> map<*mut T, HeadAndTail, less<*mut T>, allocator<pair<*mut T, HeadAndTail>>> {
    #[inline]
    pub unsafe fn insert_copy(
        this: *mut Self,
        __v: *const pair<*mut T, HeadAndTail>,
    ) -> pair<
        __map_iterator<
            __tree_iterator<
                __value_type<*mut T, HeadAndTail>,
                *mut __tree_node<__value_type<*mut T, HeadAndTail>, pair<*mut T, HeadAndTail>>,
            >,
        >,
        bool,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<*mut T, HeadAndTail>, pair<*mut T, HeadAndTail>>,
            __tree_node_destructor<
                allocator<__tree_node<__value_type<*mut T, HeadAndTail>, pair<*mut T, HeadAndTail>>>,
            >,
        >: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImpl<
                *mut T,
                *const pair<*mut T, HeadAndTail>,
                __value_type<*mut T, HeadAndTail>,
                __tree_node<__value_type<*mut T, HeadAndTail>, pair<*mut T, HeadAndTail>>,
                *const pair<*mut T, HeadAndTail>,
                pair<
                    __tree_iterator<
                        __value_type<*mut T, HeadAndTail>,
                        *mut __tree_node<__value_type<*mut T, HeadAndTail>, pair<*mut T, HeadAndTail>>,
                    >,
                    bool,
                >,
                *const pair<*mut T, HeadAndTail>,
            >,
        __tree<
            __value_type<*mut T, HeadAndTail>,
            __map_value_compare<*mut T, pair<*mut T, HeadAndTail>, less<*mut T>>,
            allocator<pair<*mut T, HeadAndTail>>,
        >: FindEqual<pair<*mut T, HeadAndTail>, (), ()>,
    {
        pair::<
            __map_iterator<
                __tree_iterator<
                    __value_type<*mut T, HeadAndTail>,
                    *mut __tree_node<__value_type<*mut T, HeadAndTail>, pair<*mut T, HeadAndTail>>,
                >,
            >,
            bool,
        >::from_pair(__tree::<
            __value_type<*mut T, HeadAndTail>,
            __map_value_compare<*mut T, pair<*mut T, HeadAndTail>, less<*mut T>>,
            allocator<pair<*mut T, HeadAndTail>>,
        >::__emplace_unique_4::<
            *const pair<*mut T, HeadAndTail>,
            *const pair<*mut T, HeadAndTail>,
            __tree_node<__value_type<*mut T, HeadAndTail>, pair<*mut T, HeadAndTail>>,
            *mut T,
            (),
            (),
            unique_ptr_2<
                __tree_node<__value_type<*mut T, HeadAndTail>, pair<*mut T, HeadAndTail>>,
                __tree_node_destructor<
                    allocator<__tree_node<__value_type<*mut T, HeadAndTail>, pair<*mut T, HeadAndTail>>>,
                >,
            >,
            (),
        >(&raw mut (*this).__tree, __v))
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<_Key: Copy> map<_Key, i32, less<_Key>, allocator<pair<_Key, i32>>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn insert_first(this: *mut Self, __first: *const pair<_Key, i32>, __last: *const pair<_Key, i32>)
    where
        unique_ptr_2<
            __tree_node_2<__value_type<_Key, i32>, pair<_Key, i32>>,
            __tree_node_destructor<allocator<__tree_node_2<__value_type<_Key, i32>, pair<_Key, i32>>>>,
        >: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImplString<_Key, *const pair<_Key, i32>, pair<_Key, i32>>,
        __map_value_compare<_Key, pair<_Key, i32>, less<_Key>>:
            Call<pair<_Key, i32>, _Key> + Call<pair<_Key, i32>, pair<_Key, i32>>,
        __tree<
            __value_type<_Key, i32>,
            __map_value_compare<_Key, pair<_Key, i32>, less<_Key>>,
            allocator<pair<_Key, i32>>,
        >: FindEqual<_Key, (), ()> + FindEqual<pair<_Key, i32>, (), ()>,
    {
        __tree::<
            __value_type<_Key, i32>,
            __map_value_compare<_Key, pair<_Key, i32>, less<_Key>>,
            allocator<pair<_Key, i32>>,
        >::__insert_range_unique::<_Key>(&raw mut (*this).__tree, __first, __last);
    }
}

#[cfg(feature = "v8")]
impl<_Key: Copy, T: Copy, _Compare: Copy>
    MapPairZoneAllocator<_Key, *mut T, _Compare, __tree_node<__value_type<_Key, *mut T>, pair<_Key, *mut T>>>
{
    #[inline]
    pub unsafe fn insert_with_last<_InputIterator: Copy>(
        this: *mut Self,
        __first: _InputIterator,
        __last: _InputIterator,
    ) where
        __tree_2<
            __value_type<_Key, *mut T>,
            __map_value_compare<_Key, pair<_Key, *mut T>, _Compare>,
            ZoneAllocator<pair<_Key, *mut T>>,
            ZoneAllocator<__tree_node<__value_type<_Key, *mut T>, pair<_Key, *mut T>>>,
        >: InsertRangeUnique<_InputIterator>,
    {
        <__tree_2<
            __value_type<_Key, *mut T>,
            __map_value_compare<_Key, pair<_Key, *mut T>, _Compare>,
            ZoneAllocator<pair<_Key, *mut T>>,
            ZoneAllocator<__tree_node<__value_type<_Key, *mut T>, pair<_Key, *mut T>>>,
        > as InsertRangeUnique<_InputIterator>>::__insert_range_unique(&raw mut (*this).__tree, __first, __last);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, _Tp: Copy> map<pair<string, T>, _Tp, less<pair<string, T>>, allocator<pair<pair<string, T>, _Tp>>> {
    #[cfg(feature = "shell")]
    #[inline]
    pub unsafe fn find_mut_string_pair(
        this: *mut Self,
        __k: *const pair<string, T>,
    ) -> __map_iterator<
        __tree_iterator<
            __value_type<pair<string, T>, _Tp>,
            *mut __tree_node<__value_type<pair<string, T>, _Tp>, pair<pair<string, T>, _Tp>>,
        >,
    >
    where
        Closure: CallWithCounter<T>,
    {
        __map_iterator::from___value_type(__tree::find_mut::<
            _,
            __tree_node<__value_type<pair<string, T>, _Tp>, pair<pair<string, T>, _Tp>>,
            LazySynthThreeWayComparatorMapValueCompare<
                __map_value_compare<pair<string, T>, pair<pair<string, T>, _Tp>, LessVoid>,
                pair<string, T>,
                pair<pair<string, T>, _Tp>,
                __lazy_synth_three_way_comparator<LessVoid, pair<string, T>, pair<string, T>>,
            >,
            strong_ordering,
        >(&raw mut (*this).__tree, __k))
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy>
    MapPairZoneAllocator<
        InstructionOperand,
        _Tp,
        OperandAsKeyLess,
        __tree_node<__value_type<InstructionOperand, _Tp>, pair<InstructionOperand, _Tp>>,
    >
{
    #[inline]
    pub unsafe fn find_mut_instruction_operand(
        this: *mut Self,
        __k: *const InstructionOperand,
    ) -> __map_iterator<
        __tree_iterator<
            __value_type<InstructionOperand, _Tp>,
            *mut __tree_node<__value_type<InstructionOperand, _Tp>, pair<InstructionOperand, _Tp>>,
        >,
    > {
        __map_iterator::from___value_type(__tree_2::find_mut::<
            _,
            LazySynthThreeWayComparatorMapValueCompare<
                __map_value_compare<InstructionOperand, pair<InstructionOperand, _Tp>, OperandAsKeyLess>,
                InstructionOperand,
                pair<InstructionOperand, _Tp>,
                __lazy_synth_three_way_comparator_2<OperandAsKeyLess, InstructionOperand>,
            >,
            (),
        >(&raw mut (*this).__tree, __k))
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, _Tp: Copy>
    MapPairZoneAllocator<*mut T, _Tp, less<*mut T>, __tree_node<__value_type<*mut T, _Tp>, pair<*mut T, _Tp>>>
{
    #[inline]
    pub unsafe fn find_mut_ptr(
        this: *mut Self,
        __k: *const *mut T,
    ) -> __map_iterator<
        __tree_iterator<__value_type<*mut T, _Tp>, *mut __tree_node<__value_type<*mut T, _Tp>, pair<*mut T, _Tp>>>,
    >
    where
        __tree_2<
            __value_type<*mut T, _Tp>,
            __map_value_compare<*mut T, pair<*mut T, _Tp>, less<*mut T>>,
            ZoneAllocator<pair<*mut T, _Tp>>,
            ZoneAllocator<__tree_node<__value_type<*mut T, _Tp>, pair<*mut T, _Tp>>>,
        >: FindEqualAstRawString<
                *mut T,
                __map_value_compare<*mut T, pair<*mut T, _Tp>, LessVoid>,
                LazySynthThreeWayComparatorMapValueCompare<
                    __map_value_compare<*mut T, pair<*mut T, _Tp>, LessVoid>,
                    *mut T,
                    pair<*mut T, _Tp>,
                    __lazy_synth_three_way_comparator_2<LessVoid, *mut T>,
                >,
            >,
    {
        __map_iterator::from___value_type(__tree_2::<
            __value_type<*mut T, _Tp>,
            __map_value_compare<*mut T, pair<*mut T, _Tp>, less<*mut T>>,
            ZoneAllocator<pair<*mut T, _Tp>>,
            ZoneAllocator<__tree_node<__value_type<*mut T, _Tp>, pair<*mut T, _Tp>>>,
        >::find_mut::<
            *mut T,
            __map_value_compare<*mut T, pair<*mut T, _Tp>, LessVoid>,
            LazySynthThreeWayComparatorMapValueCompare<
                __map_value_compare<*mut T, pair<*mut T, _Tp>, LessVoid>,
                *mut T,
                pair<*mut T, _Tp>,
                __lazy_synth_three_way_comparator_2<LessVoid, *mut T>,
            >,
        >(&raw mut (*this).__tree, __k))
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy> map<String16, _Tp, less<String16>, allocator<pair<String16, _Tp>>> {
    #[inline]
    pub unsafe fn find_mut_string16(
        this: *mut Self,
        __k: *const String16,
    ) -> __map_iterator<
        __tree_iterator<
            __value_type<String16, _Tp>,
            *mut __tree_node<__value_type<String16, _Tp>, pair<String16, _Tp>>,
        >,
    > {
        __map_iterator::from___value_type(__tree::find_mut::<
            _,
            __tree_node<__value_type<String16, _Tp>, pair<String16, _Tp>>,
            __map_value_compare<String16, pair<String16, _Tp>, LessVoid>,
            LazySynthThreeWayComparatorMapValueCompare<
                __map_value_compare<String16, pair<String16, _Tp>, LessVoid>,
                String16,
                pair<String16, _Tp>,
                __lazy_synth_three_way_comparator_2<LessVoid, String16>,
            >,
        >(&raw mut (*this).__tree, __k))
    }
}

impl<_Tp: Copy> map<u32, _Tp, less<u32>, allocator<pair<u32, _Tp>>> {
    #[inline]
    pub unsafe fn find_u32(
        this: *const Self,
        __k: *const u32,
    ) -> __map_const_iterator<
        __tree_const_iterator<__value_type<u32, _Tp>, *mut __tree_node_2<__value_type<u32, _Tp>, pair<u32, _Tp>>>,
    >
    where
        __tree<__value_type<u32, _Tp>, __map_value_compare<u32, pair<u32, _Tp>, less<u32>>, allocator<pair<u32, _Tp>>>:
            FindEqual<u32, (), ()>,
    {
        __map_const_iterator::from___value_type(__tree::<
            __value_type<u32, _Tp>,
            __map_value_compare<u32, pair<u32, _Tp>, less<u32>>,
            allocator<pair<u32, _Tp>>,
        >::find::<u32, __tree_node_2<__value_type<u32, _Tp>, pair<u32, _Tp>>>(
            &raw const (*this).__tree, __k
        ))
    }
}

impl rt::Destroy for MapStringBasicStringString {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapStringBasicStringString) { MapStringBasicStringString::destroy_6(this) }
}

impl rt::Destroy for MapUsizeString {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapUsizeString) { MapUsizeString::destroy_4(this) }
}

impl<_Key: Copy, _Tp: Copy, _Compare: Copy, _Allocator: Copy> Construct for map<_Key, _Tp, _Compare, _Allocator> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { map::<_Key, _Tp, _Compare, _Allocator>::construct(this) }
}

pub trait Assign<T>: Sized {
    unsafe fn assign(this: *mut Self, __t: *const Self) -> *mut Self;
}

pub trait Assign_2: Sized {
    unsafe fn assign(this: *mut Self, __t: *const Self) -> *mut Self;
}

impl<_Key: Copy, _Tp: Copy>
    Ctor<*mut map<_Key, _Tp, less<_Key>, allocator<pair<_Key, _Tp>>>, 0, (), (), (), (), (), (), (), (), (), ()>
    for map<_Key, _Tp, less<_Key>, allocator<pair<_Key, _Tp>>>
{
    #[inline(always)]
    unsafe fn ctor(this: *mut Self, __m: *mut Self) {
        map::<_Key, _Tp, less<_Key>, allocator<pair<_Key, _Tp>>>::construct_move(this, __m)
    }
}

pub trait Insert<_Key, _Tp, _InputIterator>: Sized {
    unsafe fn insert(this: *mut Self, __first: _InputIterator, __last: _InputIterator);
}

impl<_Key: Copy, _Tp: Copy, _Compare: Copy, T: Copy, U: Copy> Dtor<T, U, (), 0, 0, 0>
    for map<_Key, _Tp, _Compare, allocator<pair<_Key, _Tp>>>
where
    __tree_deleter<
        __value_type<_Key, _Tp>,
        __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
        allocator<pair<_Key, _Tp>>,
        allocator<T>,
    >: memory::Call<T, U>,
{
    #[inline(always)]
    unsafe fn dtor(this: *mut Self) { map::<_Key, _Tp, _Compare, allocator<pair<_Key, _Tp>>>::destroy::<T, U>(this) }
}

impl<_Key: Copy, _Tp: Copy>
    small_map::Begin<
        __map_iterator<
            __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >,
    > for map<_Key, _Tp, less<_Key>, allocator<pair<_Key, _Tp>>>
{
    #[inline(always)]
    unsafe fn begin(
        this: *mut Self,
    ) -> __map_iterator<
        __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
    > {
        map::<_Key, _Tp, less<_Key>, allocator<pair<_Key, _Tp>>>::begin_mut_4(this)
    }
}

#[cfg(feature = "v8")]
impl<_Key: Copy, _Tp: Copy, T: Copy, _Compare: Copy> Begin_3<_Key, _Tp, T>
    for MapPairZoneAllocator<_Key, _Tp, _Compare, T>
{
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> __map_const_iterator<__tree_const_iterator<__value_type<_Key, _Tp>, *mut T>> {
        MapPairZoneAllocator::<_Key, _Tp, _Compare, T>::begin(this)
    }
}

impl<_Key: Copy> Begin_3<_Key, _Key, __tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>
    for map<_Key, _Key, less<_Key>, allocator<pair<_Key, _Key>>>
{
    #[inline(always)]
    unsafe fn begin(
        this: *const Self,
    ) -> __map_const_iterator<
        __tree_const_iterator<__value_type<_Key, _Key>, *mut __tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>,
    > {
        map::<_Key, _Key, less<_Key>, allocator<pair<_Key, _Key>>>::begin_2(this)
    }
}

impl<_Key: Copy, _Tp: Copy>
    small_map::End<
        __map_iterator<
            __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >,
    > for map<_Key, _Tp, less<_Key>, allocator<pair<_Key, _Tp>>>
{
    #[inline(always)]
    unsafe fn end(
        this: *mut Self,
    ) -> __map_iterator<
        __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
    > {
        map::<_Key, _Tp, less<_Key>, allocator<pair<_Key, _Tp>>>::end_mut_4(this)
    }
}

#[cfg(feature = "v8")]
impl<_Key: Copy, _Tp: Copy, T: Copy, _Compare: Copy> End_3<_Key, _Tp, T>
    for MapPairZoneAllocator<_Key, _Tp, _Compare, T>
{
    #[inline(always)]
    unsafe fn end(this: *const Self) -> __map_const_iterator<__tree_const_iterator<__value_type<_Key, _Tp>, *mut T>> {
        MapPairZoneAllocator::<_Key, _Tp, _Compare, T>::end(this)
    }
}

impl<_Key: Copy, _Tp: Copy, _Allocator: Copy>
    maglev_known_node_aspects::End<
        *const map<_Key, _Tp, less<_Key>, _Allocator>,
        __map_const_iterator<
            __tree_const_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >,
    > for map<_Key, _Tp, less<_Key>, _Allocator>
{
    #[inline(always)]
    unsafe fn end(
        this: *const Self,
    ) -> __map_const_iterator<
        __tree_const_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
    > {
        map::<_Key, _Tp, less<_Key>, _Allocator>::end(this)
    }
}

impl<_Key: Copy> End_3<_Key, _Key, __tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>
    for map<_Key, _Key, less<_Key>, allocator<pair<_Key, _Key>>>
{
    #[inline(always)]
    unsafe fn end(
        this: *const Self,
    ) -> __map_const_iterator<
        __tree_const_iterator<__value_type<_Key, _Key>, *mut __tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>,
    > {
        map::<_Key, _Key, less<_Key>, allocator<pair<_Key, _Key>>>::end_3(this)
    }
}

impl<_Key: Copy, _Tp: Copy>
    maglev_known_node_aspects::End<
        *const map<_Key, _Tp, less<_Key>, allocator<pair<_Key, _Tp>>>,
        __map_const_iterator<
            __tree_const_iterator<
                __value_type<_Key, _Tp>,
                *mut __tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            >,
        >,
    > for map<_Key, _Tp, less<_Key>, allocator<pair<_Key, _Tp>>>
{
    #[inline(always)]
    unsafe fn end(
        this: *const Self,
    ) -> __map_const_iterator<
        __tree_const_iterator<__value_type<_Key, _Tp>, *mut __tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
    > {
        map::<_Key, _Tp, less<_Key>, allocator<pair<_Key, _Tp>>>::end_4(this)
    }
}

impl<_Key: Copy, _Tp: Copy, _Allocator: Copy>
    Rbegin_3<
        __map_iterator<
            __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >,
    > for map<_Key, _Tp, less<_Key>, _Allocator>
{
    #[inline(always)]
    unsafe fn rbegin(
        this: *mut Self,
    ) -> reverse_iterator<
        __map_iterator<
            __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >,
    > {
        map::<_Key, _Tp, less<_Key>, _Allocator>::rbegin_mut(this)
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(MapSymbolString as Rend_3<MapIteratorSymbol>: rend(this: *mut Self) -> reverse_iterator<MapIteratorSymbol> = Self::rend);

#[cfg(feature = "v8")]
impl<_Key: Copy, _Tp: Copy, _Compare: Copy, T: Copy> small_map::Size for MapPairZoneAllocator<_Key, _Tp, _Compare, T> {
    #[inline(always)]
    unsafe fn size(this: *const Self) -> usize { MapPairZoneAllocator::<_Key, _Tp, _Compare, T>::size(this) }
}

impl<_Key: Copy, _Tp: Copy> small_map::Size for map<_Key, _Tp, less<_Key>, allocator<pair<_Key, _Tp>>> {
    #[inline(always)]
    unsafe fn size(this: *const Self) -> usize { map::<_Key, _Tp, less<_Key>, allocator<pair<_Key, _Tp>>>::size(this) }
}

pub trait EmplaceUnique<T, U, V, W, X, _Args0, _Args1, Y, Z, T2, T2_2>: Sized {
    unsafe fn __emplace_unique(
        this: *mut Self,
        __args: T,
        __args_2: U,
    ) -> pair<__tree_iterator<__value_type<V, W>, *mut X>, bool>;
}

pub trait InsertRangeUnique<_InIter>: Sized {
    unsafe fn __insert_range_unique(this: *mut Self, __first: _InIter, __last: _InIter);
}

#[cfg(feature = "unittests")]
impl<_Key: Copy> Insert<_Key, i32, *const pair<_Key, i32>> for map<_Key, i32, less<_Key>, allocator<pair<_Key, i32>>>
where
    unique_ptr_2<
        __tree_node_2<__value_type<_Key, i32>, pair<_Key, i32>>,
        __tree_node_destructor<allocator<__tree_node_2<__value_type<_Key, i32>, pair<_Key, i32>>>>,
    >: rt::Destroy,
    __priority_tag_1: TryKeyExtractionImplString<_Key, *const pair<_Key, i32>, pair<_Key, i32>>,
    __map_value_compare<_Key, pair<_Key, i32>, less<_Key>>:
        Call<pair<_Key, i32>, _Key> + Call<pair<_Key, i32>, pair<_Key, i32>>,
    __tree<__value_type<_Key, i32>, __map_value_compare<_Key, pair<_Key, i32>, less<_Key>>, allocator<pair<_Key, i32>>>:
        FindEqual<_Key, (), ()> + FindEqual<pair<_Key, i32>, (), ()>,
{
    #[inline(always)]
    unsafe fn insert(this: *mut Self, __first: *const pair<_Key, i32>, __last: *const pair<_Key, i32>) {
        map::<_Key, i32, less<_Key>, allocator<pair<_Key, i32>>>::insert_first(this, __first, __last)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(ShuffleMap as Insert<ShuffleKey, array<i8, 16>, *const pair<ShuffleKey, array<i8, 16>>>: insert(this: *mut Self, __first: *const pair<ShuffleKey, array<i8, 16>>, __last: *const pair<ShuffleKey, array<i8, 16>>) = Self::insert_first);

pub trait UpperBoundUniqueVoid<_Key, _Tp, T, U, V>: Sized {
    unsafe fn __upper_bound_unique(this: *mut Self, __v: *const _Key) -> __tree_iterator<_Tp, *mut T>;
}

pub trait UpperBoundUnique<_Key, _Tp, T, U>: Sized {
    unsafe fn __upper_bound_unique(this: *const Self, __v: *const _Key) -> __tree_const_iterator<_Tp, *mut T>;
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy, W: Copy> UpperBound<T, *mut U, __tree_node<__value_type<T, *mut U>, pair<T, *mut U>>, W>
    for map<T, *mut U, less<T>, V>
where
    __tree<__value_type<T, *mut U>, __map_value_compare<T, pair<T, *mut U>, less<T>>, V>:
        UpperBoundUnique<T, __value_type<T, *mut U>, __tree_node<__value_type<T, *mut U>, pair<T, *mut U>>, W>,
{
    #[inline(always)]
    unsafe fn upper_bound(
        this: *const Self,
        __k: *const T,
    ) -> __map_const_iterator<
        __tree_const_iterator<__value_type<T, *mut U>, *mut __tree_node<__value_type<T, *mut U>, pair<T, *mut U>>>,
    > {
        map::<T, *mut U, less<T>, V>::upper_bound::<__tree_node<__value_type<T, *mut U>, pair<T, *mut U>>, W>(this, __k)
    }
}

#[cfg(feature = "v8")]
rt::forward!(MapU32U32 as UpperBound<u32, u32, TreeNodeU32U32, ()>: upper_bound(this: *const Self, __k: *const u32) -> MapConstIteratorU32U32 = Self::upper_bound::<TreeNodeU32U32, ()>);
#[cfg(feature = "v8")]
rt::forward!(MapUsizeUsize as UpperBound<usize, usize, TreeNodeUsizeUsize, ()>: upper_bound(this: *const Self, __k: *const usize) -> MapConstIteratorUsizeUsize = Self::upper_bound::<TreeNodeUsizeUsize, ()>);
#[cfg(feature = "v8")]
rt::forward!(MapUsizePairUsize as UpperBound<usize, pair<usize, *mut NativeModule>, TreeNodeUsizePairUsize, ()>: upper_bound(this: *const Self, __k: *const usize) -> __map_const_iterator<TreeConstIteratorUsizeValueType> = Self::upper_bound_usize);
#[cfg(feature = "v8")]
rt::forward!(MapJitAllocation as UpperBound<usize, JitAllocation, TreeNodeJitAllocation, ()>: upper_bound(this: *const Self, __k: *const usize) -> MapConstIteratorJitAllocation = Self::upper_bound_usize);

#[cfg(feature = "torque_base")]
impl<_Tp: Copy> map<SourceId, _Tp, less<SourceId>, allocator<pair<SourceId, _Tp>>> {
    pub unsafe fn index_copy_source_id(this: *mut Self, __k: *const SourceId) -> *mut _Tp
    where
        unique_ptr_2<
            __tree_node<__value_type<SourceId, _Tp>, pair<SourceId, _Tp>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<SourceId, _Tp>, pair<SourceId, _Tp>>>>,
        >: rt::Destroy,
        _Tp: Construct,
    {
        &raw mut (*__tree_iterator::arrow(
            &__tree::<
                __value_type<SourceId, _Tp>,
                __map_value_compare<SourceId, pair<SourceId, _Tp>, less<SourceId>>,
                allocator<pair<SourceId, _Tp>>,
            >::__emplace_unique_source_id(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_with_arg::<_, tuple_1<*const SourceId>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

pub trait Begin_3<_Key, _Tp, T>: Sized {
    unsafe fn begin(this: *const Self) -> __map_const_iterator<__tree_const_iterator<__value_type<_Key, _Tp>, *mut T>>;
}

pub trait End_3<_Key, _Tp, T>: Sized {
    unsafe fn end(this: *const Self) -> __map_const_iterator<__tree_const_iterator<__value_type<_Key, _Tp>, *mut T>>;
}

#[inline]
pub unsafe fn eq_map<_Key: Copy, _Tp: Copy, T: Copy, U: Copy>(__x: *const T, __y: *const T) -> bool
where
    T: small_map::Size + Begin_3<_Key, _Tp, U> + End_3<_Key, _Tp, U>,
    U: GetValue<pair<_Key, _Tp>>,
    pair<_Key, _Tp>: EqWithValue<_Key, _Tp>,
{
    <T as small_map::Size>::size(__x) == <T as small_map::Size>::size(__y)
        && equal::<
            _,
            _,
            __map_const_iterator<__tree_const_iterator<__value_type<_Key, _Tp>, *mut U>>,
            _,
            UnwrapIterImplFalse<__map_const_iterator<__tree_const_iterator<__value_type<_Key, _Tp>, *mut U>>>,
            UnwrapIterImplFalse<__map_const_iterator<__tree_const_iterator<__value_type<_Key, _Tp>, *mut U>>>,
        >(
            <T as Begin_3<_Key, _Tp, U>>::begin(__x),
            <T as End_3<_Key, _Tp, U>>::end(__x),
            <T as Begin_3<_Key, _Tp, U>>::begin(__y),
        )
}

#[inline]
pub unsafe fn swap_map<_Key: Copy>(
    __x: *mut map<_Key, usize, less<_Key>, allocator<pair<_Key, usize>>>,
    __y: *mut map<_Key, usize, less<_Key>, allocator<pair<_Key, usize>>>,
) {
    map::swap(__x, __y);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn erase_if<const N: usize, const M: usize>(
    __c: *mut MapI32I32Allocator,
    mut __pred: KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_5<KnaMap_2<i32, i32, N, M>>,
) -> usize {
    __libcpp_erase_if_container(__c, &raw mut __pred)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct multimap<_Key, _Tp, _Compare, _Allocator, T> {
    pub __tree: T,
    pub _of: PhantomData<(_Key, _Tp, _Compare, _Allocator)>,
}

#[cfg(feature = "v8")]
pub type MultimapSourceTextModuleDescriptorEntry = multimap<
    *const AstRawString,
    *mut SourceTextModuleDescriptorEntry,
    AstRawStringComparer,
    ZoneAllocator<pair<*const AstRawString, *mut SourceTextModuleDescriptorEntry>>,
    TreeSourceTextModuleDescriptorEntryAstRawStringComparer_2,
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
    pub unsafe fn construct(this: *mut Self) {
        __tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >::construct(
            &raw mut (*this).__tree,
            __map_value_compare::<_Key, pair<_Key, _Tp>, less<_Key>>::from_value(rt::zeroed::<less<_Key>>()),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        _Tp: Dtor<(), (), (), 0, 0, 0>,
    {
        __tree::destroy_7::<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>, ()>(&raw mut (*this).__tree);
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __tree::size(&raw const (*this).__tree) == 0 }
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
    pub unsafe fn destroy_2(this: *mut Self) {
        __tree::destroy_4::<pair<usize, _Tp>, allocator<__tree_node<__value_type<usize, _Tp>, pair<usize, _Tp>>>>(
            &raw mut (*this).__tree,
        );
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self) { __tree::clear(&raw mut (*this).__tree); }
}

impl<_Key: Copy, _Tp: Copy, _Compare: Copy, _Allocator: Copy, T: Copy> multimap<_Key, _Tp, _Compare, _Allocator, T> {
    #[inline]
    pub unsafe fn begin_mut(
        this: *mut Self,
    ) -> __map_iterator<
        __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
    >
    where
        T: Begin<__value_type<_Key, _Tp>, __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
    {
        __map_iterator::from___value_type(<T as Begin<
            __value_type<_Key, _Tp>,
            __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
        >>::begin(&raw mut (*this).__tree))
    }

    #[inline]
    pub unsafe fn begin(
        this: *const Self,
    ) -> __map_const_iterator<
        __tree_const_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
    >
    where
        T: Begin_2<__value_type<_Key, _Tp>, __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
    {
        __map_const_iterator::from___value_type(<T as Begin_2<
            __value_type<_Key, _Tp>,
            __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
        >>::begin(&raw const (*this).__tree))
    }

    #[inline]
    pub unsafe fn end_mut(
        this: *mut Self,
    ) -> __map_iterator<
        __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
    >
    where
        T: End<__value_type<_Key, _Tp>, __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
    {
        __map_iterator::from___value_type(<T as End<
            __value_type<_Key, _Tp>,
            __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
        >>::end(&raw mut (*this).__tree))
    }

    #[inline]
    pub unsafe fn end(
        this: *const Self,
    ) -> __map_const_iterator<
        __tree_const_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
    >
    where
        T: End_2<__value_type<_Key, _Tp>, __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
    {
        __map_const_iterator::from___value_type(<T as End_2<
            __value_type<_Key, _Tp>,
            __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
        >>::end(&raw const (*this).__tree))
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize
    where
        T: Size,
    {
        <T as Size>::size(&raw const (*this).__tree)
    }

    #[inline]
    pub unsafe fn emplace<_Args1: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        __args: U,
        __args_2: V,
    ) -> __map_iterator<
        __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
    >
    where
        T: EmplaceMulti<U, V, _Key, _Tp, *mut _Key, _Args1>,
    {
        __map_iterator::from___value_type(<T as EmplaceMulti<U, V, _Key, _Tp, *mut _Key, _Args1>>::__emplace_multi(
            &raw mut (*this).__tree,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn erase<U: Copy>(
        this: *mut Self,
        __p: __map_iterator<
            __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >,
    ) -> __map_iterator<
        __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
    >
    where
        T: Erase<__value_type<_Key, _Tp>, __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>, U>,
    {
        __map_iterator::from___value_type(<T as Erase<
            __value_type<_Key, _Tp>,
            __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            U,
        >>::erase(
            &raw mut (*this).__tree,
            __tree_const_iterator::from___tree_iterator(__p.__i),
        ))
    }
}

pub trait Begin<_Tp, T>: Sized {
    unsafe fn begin(this: *mut Self) -> __tree_iterator<_Tp, *mut T>;
}

pub trait Begin_2<_Tp, T>: Sized {
    unsafe fn begin(this: *const Self) -> __tree_const_iterator<_Tp, *mut T>;
}

pub trait End<_Tp, T>: Sized {
    unsafe fn end(this: *mut Self) -> __tree_iterator<_Tp, *mut T>;
}

pub trait End_2<_Tp, T>: Sized {
    unsafe fn end(this: *const Self) -> __tree_const_iterator<_Tp, *mut T>;
}

pub trait Size: Sized {
    unsafe fn size(this: *const Self) -> usize;
}

pub trait EmplaceMulti<T, U, V, W, _Args0, _Args1>: Sized {
    unsafe fn __emplace_multi(
        this: *mut Self,
        __args: T,
        __args_2: U,
    ) -> __tree_iterator<__value_type<V, W>, *mut __tree_node<__value_type<V, W>, pair<V, W>>>;
}

pub trait Erase<_Tp, T, U>: Sized {
    unsafe fn erase(this: *mut Self, __p: __tree_const_iterator<_Tp, *mut T>) -> __tree_iterator<_Tp, *mut T>;
}

#[cfg(feature = "libv8.so")]
#[path = "../embed/lib/map.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
