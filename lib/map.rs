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

use crate::experimental::fuzztests::modules_fuzztest::{Destroy, ExportSnapshot};
use crate::experimental::redline::base::json_parser;
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::experimental::redline::fast::scope;
use crate::lib::{compare, hash_table, memory, tree, utility};
use crate::lib::algorithm::{UnwrapIterImplFalse, equal};
use crate::lib::array::array;
use crate::lib::compare::{Closure, Gt, Lt, strong_ordering};
use crate::lib::functional::{LessIsize, LessStringView, LessUsize, LessVoid, less};
use crate::lib::hash_table::{Call_4, Inc, Ne};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::reverse_iterator;
use crate::lib::memory::{
    AllocatorF64PairF64Const, AllocatorI32PairI32, AllocatorI32PairI32UnorderedSet, AllocatorI32PairU32,
    AllocatorI32PairUsize, AllocatorU32PairI32, AllocatorU32PairI8, AllocatorU32PairU32,
    AllocatorU32PairU32PairVectorU8, AllocatorU8Pair, AllocatorUsizePairBool, AllocatorUsizePairI32,
    AllocatorUsizePairU32, AllocatorUsizePairUsize, AllocatorUsizePairUsizeVector, AllocatorUsizePairWasmCodePointer,
    AllocatorVoidPtrPtrPair, Construct_2, Get, GetDeleter, New_3, Release, UniquePtrI32Vector, UniquePtrSyncPointState,
    UniquePtrTask, __static_fancy_pointer_cast, allocator, allocator_traits, default_delete, pointer_traits,
    shared_ptr, unique_ptr, unique_ptr_2,
};
use crate::lib::stdexcept::{__throw_out_of_range, __throw_out_of_range_2};
use crate::lib::string::{BasicStringShortI8, CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tree::{
    Assign, Assign_2, Call_3, ConstructNode, ConstructNode_2, Construct_3, CopyConstructTree, Deref, EmplaceMulti,
    EmplaceUnique, EmplaceUnique_4, EmplaceUnique_5, Erase, FindEqual, GetValue, InsertRangeUnique,
    InsertRangeUnique_2, LowerUpperBoundUniqueImpl, MoveAssign, TreeConstIteratorU32ValueTypeU32,
    TreeConstIteratorUsizeValueTypeJitAllocation, TreeConstIteratorUsizeValueTypeUsize,
    TreeEmplaceHintUniqueClosureUsize, TreeEmplaceHintUniqueClosureUsize_2, TreeEmplaceUniqueClosureValueType,
    TreeEmplaceUniqueClosureValueType_2, TreeI32Usize, TreeInsertRangeUniqueClosure, TreeIteratorI32I32ValueType,
    TreeIteratorJitAllocation, TreeIteratorStringBasicStringConst, TreeIteratorU32U32, TreeNodeBoolU32, TreeNodeI32I32,
    TreeNodeJitAllocation, TreeNodeU32F64, TreeNodeU32I32, TreeNodeU32U32, TreeNodeUsizeUsize,
    TreeStringBasicStringString, TreeTask, UpperBoundUnique, UpperBoundUnique_2, __tree, __tree_2,
    __tree_const_iterator, __tree_iterator, __tree_node, __tree_node_2, __tree_node_base, __tree_node_destructor,
    __tree_tree_deleter,
};
use crate::lib::tuple::{forward_as_tuple, forward_as_tuple_10, forward_as_tuple_2, tuple, tuple_5};
use crate::lib::unordered_set::UnorderedSetI32EqualTo;
use crate::lib::utility::{
    Cmp, Construct, DefaultThreeWayComparatorString, Greater_3, LazySynthThreeWayComparatorF64,
    LazySynthThreeWayComparatorFn, LazySynthThreeWayComparatorI32I32, LazySynthThreeWayComparatorI32Void,
    LazySynthThreeWayComparatorI8Array, LazySynthThreeWayComparatorI8Array_10, LazySynthThreeWayComparatorI8Array_11,
    LazySynthThreeWayComparatorI8Array_2, LazySynthThreeWayComparatorI8Array_3, LazySynthThreeWayComparatorI8Array_4,
    LazySynthThreeWayComparatorI8Array_5, LazySynthThreeWayComparatorI8Array_6, LazySynthThreeWayComparatorI8Array_7,
    LazySynthThreeWayComparatorI8Array_8, LazySynthThreeWayComparatorI8Array_9, LazySynthThreeWayComparatorIsizePair,
    LazySynthThreeWayComparatorLess, LazySynthThreeWayComparatorStrStr, LazySynthThreeWayComparatorStrVoid,
    LazySynthThreeWayComparatorStringBasicStringConst, LazySynthThreeWayComparatorStringBasicStringString,
    LazySynthThreeWayComparatorStringViewVoidString, LazySynthThreeWayComparatorStringViewVoidStringView,
    LazySynthThreeWayComparatorU16Vector, LazySynthThreeWayComparatorU32U32, LazySynthThreeWayComparatorU32Void,
    LazySynthThreeWayComparatorUsizePair, LazySynthThreeWayComparatorUsizeUsize, LazySynthThreeWayComparatorUsizeVoid,
    LazySynthThreeWayComparatorVoidPtr, LazySynthThreeWayComparatorVoidPtrPtr, Less_3, PIECEWISE_CONSTRUCT,
    PIECEWISE_CONSTRUCT_STATIC, PairDefinitionLocationConst, PairI32ConstString, PairIsizePairConstI32,
    PairStringBasicStringConstExportSnapshot, PairStringBasicStringConstI32,
    PairStringBasicStringConstI32VectorUniquePtr, PairStringBasicStringConstStringBasicStringConst,
    PairStringBasicStringConstStringMapUsize, PairStringBasicStringConstSyncPointState,
    PairStringBasicStringConstTimeTicks, PairStringBasicStringConstUsize, PairStringBasicStringConstUsizePair,
    PairStringViewBasicStringViewConstI32, PairU32ConstString, PairUsizePairConstBool, PairUsizePairConstU32,
    PriorityTag1, TryKeyExtractionImpl, __default_three_way_comparator, __default_three_way_comparator_2,
    __eager_compare_result, __lazy_compare_result, pair, piecewise_construct_t, swap_ref_5,
};
use crate::lib::vector::{
    VectorElementOfImplCorpusTypeAllocator, VectorI32Allocator, VectorI8UniqueArrayAllocator, VectorU16Allocator,
    VectorU32PairAllocatorU8, vector,
};
use crate::opaque::{ValueTypeStringBasicStringConst, __value_type};
use crate::src::base::small_vector;
use crate::src::base::iterator::Dec;
use crate::src::base::platform::time::TimeTicks;
use crate::src::base::small_vector::{Rbegin, Rend};
use crate::src::base::unique_array::Eq;
use crate::src::common::code_memory_access::{
    Allocate, Deallocate, JitAllocation, JitPage, ThreadIsolationStlAllocator,
    ThreadIsolationStlAllocatorJitAllocation, ThreadIsolationStlAllocatorJitPage,
};
use crate::src::common::globals::WasmCodePointer;
use crate::src::compiler::backend::move_optimizer::MigrateMovesDummy;
use crate::src::handles::handles::Handle;
use crate::src::sandbox::segmented_table;
use crate::src::torque::instructions::DefinitionLocation;
#[cfg(feature = "benchmarks")]
use crate::lib::memory::AllocatorI32PairPerFamilyRunReports;
#[cfg(feature = "benchmarks")]
use crate::lib::utility::{
    PairStringBasicStringConstCounter, PairStringBasicStringConstCounterStat, PairWrapperTypeInfoPtrConst,
};
#[cfg(feature = "benchmarks")]
use crate::test_::benchmarks::cpp::bindings::WrapperTypeInfo;
#[cfg(feature = "benchmarks")]
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::Counter;
#[cfg(feature = "benchmarks")]
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::PerFamilyRunReports;
#[cfg(feature = "benchmarks")]
use crate::third_party::google_benchmark_chrome::src::src::statistics::CounterStat;
#[cfg(feature = "cctest")]
use crate::lib::memory::AllocatorVoidPtrPairCodeEventEntry;
#[cfg(feature = "cctest")]
use crate::lib::utility::{PairStringBasicStringConstCcTest, PairStringBasicStringConstSymbolInfo};
#[cfg(feature = "cctest")]
use crate::test_::cctest::cctest::CcTest;
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_disasm_regex_helper::SymbolInfo;
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_sampler_api::CodeEventEntry;
#[cfg(feature = "mksnapshot")]
use crate::lib::list::ListRootIndex;
#[cfg(feature = "mksnapshot")]
use crate::lib::memory::AllocatorU32PairRootIndex;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::program::Program;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::selection::SelectorRegistryEntry;
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::generator::Generator;
#[cfg(feature = "redline")]
use crate::experimental::redline::mutators::mutator::Mutator;
#[cfg(feature = "redline")]
use crate::lib::memory::AllocatorUsizePairSignatureInfo;
#[cfg(feature = "redline")]
use crate::lib::utility::{
    PairStringBasicStringConstHit, PairStringBasicStringConstSelectorRegistryEntry,
    PairStringBasicStringConstSelectorRegistryEntry_2, PairStringBasicStringConstSelectorRegistryEntry_3,
};
#[cfg(feature = "redline")]
use crate::lib::vector::VectorHit;
#[cfg(feature = "shell")]
use crate::lib::memory::{AllocatorIsolatePtrPairFunction, AllocatorStringPairPair};
#[cfg(feature = "shell")]
use crate::lib::utility::{
    LazySynthThreeWayComparatorStringPairString, LazySynthThreeWayComparatorStringPairVoidModuleType,
    LazySynthThreeWayComparatorStringPairVoidScriptType, PairContextGlobalFunction, PairFunction,
    PairStringBasicStringModuleType, PairStringBasicStringScriptType, PairStringPairConstModule,
    PairStringPairConstObject, PairWorkerSharedPtrConst,
};
#[cfg(feature = "shell")]
use crate::src::d8::d8::Worker;
#[cfg(feature = "testing")]
use crate::lib::memory::{AllocatorI32PairContext, AllocatorVoidPtrPairMockObjectState, AllocatorWasmOpcodePairI32};
#[cfg(feature = "testing")]
use crate::lib::utility::{
    PairI32ConstDevToolsSession, PairStringBasicStringConstTypeParameterizedTestSuiteInfo, PairU16VectorConst,
};
#[cfg(feature = "testing")]
use crate::lib::vector::VectorContextGlobalAllocator;
#[cfg(feature = "testing")]
use crate::test_::inspector::devtools_session::DevToolsSession;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googlemock::src::gmock_spec_builders::MockObjectState;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::TypeParameterizedTestSuiteInfo;
#[cfg(feature = "torque_base")]
use crate::lib::memory::{
    AllocatorI32PairInstanceTypeTree, AllocatorInstanceTypeTree, AllocatorSourceIdPairDeclarable,
    AllocatorSourceIdPairPerFileStreams, AllocatorSourceIdPairSourceId, AllocatorSourceIdPairSourcePosition,
    UniquePtrInstanceTypeTree,
};
#[cfg(feature = "torque_base")]
use crate::lib::set::SetSourceId;
#[cfg(feature = "torque_base")]
use crate::lib::tree::{TreeInstanceTypeTreeI32, TreeIteratorSymbolString, TreeJsonValue};
#[cfg(feature = "torque_base")]
use crate::lib::utility::{
    PairExternMacroPtrConst, PairFnConst, PairSourceId, PairStringBasicStringConstAggregateType,
    PairStringBasicStringConstAnnotationParameter, PairStringBasicStringConstBitFieldStructDeclaration,
    PairStringBasicStringConstClassType, PairStringBasicStringConstExternMacro, PairStringBasicStringConstJsonObject,
    PairStringBasicStringConstJsonValue, PairStringBasicStringConstLocalValue, PairStringBasicStringConstSourceId,
    PairStringBasicStringConstSourcePosition, PairStringBasicStringConstStringMapSourcePosition,
    PairStringBasicStringConstSymbol, PairStringBasicStringConstVisitResult,
};
#[cfg(feature = "torque_base")]
use crate::lib::vector::{VectorDeclarablePtrAllocator, VectorExternMacro, VectorSourcePositionPairAllocator};
#[cfg(feature = "torque_base")]
use crate::opaque::ValueTypeJsonValue;
#[cfg(feature = "torque_base")]
use crate::src::torque::ast::{AnnotationParameter, BitFieldStructDeclaration};
#[cfg(feature = "torque_base")]
use crate::src::torque::declarable::ExternMacro;
#[cfg(feature = "torque_base")]
use crate::src::torque::earley_parser::Symbol;
#[cfg(feature = "torque_base")]
use crate::src::torque::global_context::PerFileStreams;
#[cfg(feature = "torque_base")]
use crate::src::torque::implementation_visitor::LocalValue;
#[cfg(feature = "torque_base")]
use crate::src::torque::instance_type_generator::{CompareUnconstrainedTypes, InstanceTypeTree};
#[cfg(feature = "torque_base")]
use crate::src::torque::ls::json::JsonValue;
#[cfg(feature = "torque_base")]
use crate::src::torque::ls::message::{PublishDiagnosticsParams, RequestVtable};
#[cfg(feature = "torque_base")]
use crate::src::torque::source_positions::{SourceId, SourcePosition};
#[cfg(feature = "torque_base")]
use crate::src::torque::types::{AggregateType, ClassType, VisitResult};
#[cfg(feature = "unittests")]
use crate::lib::iterator::__libcpp_erase_if_container;
#[cfg(feature = "unittests")]
use crate::lib::json::value::{CZString, Value};
#[cfg(feature = "unittests")]
use crate::lib::memory::{
    AllocatorI32PairBlock, AllocatorI32PairConstant, AllocatorI32PairInstruction, AllocatorI32PairMutablePage,
    AllocatorInstructionOperandPair, AllocatorInterpreterStateKey, AllocatorMachineRepresentationPairAllocatedOperand,
    AllocatorMachineRepresentationPairConstantOperand, AllocatorMachineRepresentationPairI32,
    AllocatorUseCounterFeature, UniquePtrGcHistogram,
};
#[cfg(feature = "unittests")]
use crate::lib::tree::TreeStringBasicStringCrashKeyId;
#[cfg(feature = "unittests")]
use crate::lib::utility::{
    PairCrashKeyId, PairI32ConstI32MoveOnlyType, PairShuffleKey, PairStringBasicStringConstCanonicalTypeIndex,
    PairStringBasicStringConstCapturedOperation, PairStringBasicStringConstGcHistogram,
    PairStringBasicStringConstModule, PairStringBasicStringConstValue, PairUsizeConstUsizeMoveOnlyType,
};
#[cfg(feature = "unittests")]
use crate::lib::vector::{VectorAllocatedOperand, VectorConstantOperand};
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::smallmap_unittest::MoveOnlyType;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::gap_resolver_unittest::InterpreterStateKey;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::reducer_test::CapturedOperation;
#[cfg(feature = "unittests")]
use crate::test_::unittests::maglev::maglev_kna_map_unittest::KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_7;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::run_wasm_simd_unittest::ShuffleKey;
#[cfg(feature = "v8")]
use crate::experimental::redline::engine::fuzzer::SignatureInfo;
#[cfg(feature = "v8")]
use crate::include::cppgc::internal::pointer_policies::StrongPersistentPolicy;
#[cfg(feature = "v8")]
use crate::include::cppgc::persistent::BasicPersistent;
#[cfg(feature = "v8")]
use crate::include::v8_callbacks::CrashKeyId;
#[cfg(feature = "v8")]
use crate::include::v8_isolate::{Isolate, UseCounterFeature};
#[cfg(feature = "v8")]
use crate::include::v8_object::Object;
#[cfg(feature = "v8")]
use crate::include::v8_persistent_handle::Global;
#[cfg(feature = "v8")]
use crate::include::v8_script::Module;
#[cfg(feature = "v8")]
use crate::include::v8_template::ObjectTemplate;
#[cfg(feature = "v8")]
use crate::lib::functional::{LessI32, LessNode};
#[cfg(feature = "v8")]
use crate::lib::memory::{
    AllocatorCodeAssemblerVariableImplNodePtr, AllocatorCodeAssemblerVariableImplNodePtrVector,
    AllocatorI32PairCaseClause, AllocatorI32PairJumpInfo, AllocatorI32PairPerContextData, AllocatorI32PairStackSegment,
    AllocatorI32PairV8InspectorSessionImpl, AllocatorIsizePairIsizeConst, AllocatorIsolatePtrPairHeadAndTail,
    AllocatorIsolatePtrPairWasmCompileControls, AllocatorLabel, AllocatorNativeModuleCacheKey,
    AllocatorOpIndexPairOpIndex, AllocatorOpIndexPairOpIndexMapSmallMap, AllocatorStrPairPageMemoryRegion,
    AllocatorString16PairBreakpointInfo, AllocatorString16PairDisassemblyCollectorImpl, AllocatorString16PairLocation,
    AllocatorU32PairCompilationPriority, AllocatorU32PairU32PairVectorCallTargetVector, AllocatorU32PairWireBytesRef,
    AllocatorUsizePairAllocationNode, AllocatorUsizePairCodeEntryMapInfo, AllocatorUsizePairRangeStack,
    AllocatorUsizePairWasmCodePtr, AllocatorUsizePairWasmCodeUniquePtr, AllocatorValueNodeNodeUse,
    AllocatorVoidPtrPairHeadAndTail, AllocatorZonePtrPair, UniquePtrAllocationNode, UniquePtrCachedData,
    UniquePtrCalendar, UniquePtrDateTimePatternGenerator, UniquePtrDisassemblyCollectorImpl, UniquePtrLocation,
    UniquePtrProtocolPromiseHandler, UniquePtrSimpleDateFormat, UniquePtrWasmCode,
};
#[cfg(feature = "v8")]
use crate::lib::optional::OptionalNativeModule;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::measunit::MeasureUnit;
#[cfg(feature = "v8")]
use crate::lib::tree::{
    TreeCodeEntryMapInfo, TreeConstIteratorUsizeValueTypeUsizePair, TreeNodeAllocatedOperandPtr, TreeNodeAssessment,
    TreeNodeAstNodeSourceRanges, TreeNodeBasicBlock, TreeNodeBlockAssessments, TreeNodeBoundsCheckInfo,
    TreeNodeBytecodeGraphBuilderEnvironment, TreeNodeChooseOneOfTwoPredecessorStatesDummy,
    TreeNodeComputeStateFromManyPredecessorsVote, TreeNodeContextScopeInfo, TreeNodeDelayedAssessments,
    TreeNodeFieldInfo, TreeNodeFieldInfo_2, TreeNodeFieldOrElementValue, TreeNodeFloat64Constant,
    TreeNodeHeapConstantHeapObjectRef, TreeNodeHeapConstantUsize, TreeNodeHoleyFloat64Constant,
    TreeNodeI32InstructionOperand, TreeNodeI32SlotKind, TreeNodeI32TopLevelLiveRange, TreeNodeInductionVariable,
    TreeNodeInt32Constant, TreeNodeIntPtrConstant, TreeNodeMigrateMovesDummy, TreeNodeMovableLabel,
    TreeNodeNodeObservation, TreeNodeNodePtrBasicBlock, TreeNodeNodePtrVariable, TreeNodeOsrScopeState,
    TreeNodePhiMapValue, TreeNodeRange, TreeNodeRootConstant, TreeNodeSmiConstant,
    TreeNodeSourceTextModuleDescriptorEntry, TreeNodeSourceTextModuleDescriptorEntry_2, TreeNodeTaggedIndexConstant,
    TreeNodeTrustedConstant, TreeNodeU32Smi, TreeNodeUint32Constant, TreeNodeUsePosition, TreeNodeUsizeMoveKey,
    TreeNodeUsizeOpIndex, TreeSourceTextModuleDescriptorEntryAstRawStringComparer_2,
};
#[cfg(feature = "v8")]
use crate::lib::tuple::TupleI32Void;
#[cfg(feature = "v8")]
use crate::lib::utility::{
    LazySynthThreeWayComparatorCapture, LazySynthThreeWayComparatorCapture_2, LazySynthThreeWayComparatorCapture_3,
    LazySynthThreeWayComparatorCapture_4, LazySynthThreeWayComparatorI32Pair,
    LazySynthThreeWayComparatorNativeModuleCacheKey, LazySynthThreeWayComparatorNodePtrPair,
    LazySynthThreeWayComparatorParallelMove, LazySynthThreeWayComparatorSlotKind, LazySynthThreeWayComparatorU32Vector,
    PairAstRawStringPtr, PairCapturePtrConst, PairI32ConstI32ZoneMapPtr, PairI32ConstNode, PairI32ConstScript,
    PairI32PairConstF64, PairI32PairConstI32String16, PairInlinedAllocationPtrConst, PairIsolatePtr, PairMapRefConst,
    PairNodePtr, PairNodePtrConst, PairNodePtrFieldInfo, PairNodePtrFieldOrElementValue,
    PairNodePtrPairConstBranchCondition, PairNodePtrPairConstNodeWithType, PairParallelMovePtrPairConst,
    PairStringBasicStringConstCalendar, PairStringBasicStringConstDateTimePatternGenerator,
    PairStringBasicStringConstMeasureUnit, PairStringBasicStringConstOrderedStats,
    PairStringBasicStringConstPhaseStats, PairStringBasicStringConstSimpleDateFormat, PairU32ConstInliningTree,
    PairU32ConstNameMap, PairU32ConstNode, PairU32VectorConst, PairUsizeConstUsizePair,
};
#[cfg(feature = "v8")]
use crate::lib::vector::{VectorNodePtrAllocator_2, VectorU32PairAllocatorCallTargetVector};
#[cfg(feature = "v8")]
use crate::opaque::{
    ValueTypeAstRawString, ValueTypeBranchCondition, ValueTypeI32ZoneListPtr, ValueTypeI32ZoneMapPtr,
    ValueTypeInlinedAllocation, ValueTypeInliningTree, ValueTypeInstructionOperand, ValueTypeMapRefZoneCompactSet,
    ValueTypeMapRefZoneVector, ValueTypeNodePtrPersistentMapI32, ValueTypeNodePtrPersistentMapNodeFieldInfo,
    ValueTypeNodePtrPersistentMapNodeFieldOrElementValue, ValueTypeNodePtrPersistentMapU32, ValueTypeNodePtrZoneVector,
    ValueTypeNodeWithType, ValueTypeTree, ValueTypeUsizePairUsize,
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
use crate::src::base::small_map::SmallMapOpIndex;
#[cfg(feature = "v8")]
use crate::src::base::vector::{ConstVector, Vector};
#[cfg(feature = "v8")]
use crate::src::codegen::assembler::JumpInfo;
#[cfg(feature = "v8")]
use crate::src::codegen::label::Label;
#[cfg(feature = "v8")]
use crate::src::codegen::machine_type::MachineRepresentation;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, CompareOperandModuloType, Constant, Instruction, InstructionOperand, ParallelMove, RpoNumber,
};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::move_optimizer::MoveKey;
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
use crate::src::compiler::turboshaft::graph::Block;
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
use crate::src::heap::base::stack::StackSegment;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::page_memory::PageMemoryRegion;
#[cfg(feature = "v8")]
use crate::src::heap::mutable_page::MutablePage;
#[cfg(feature = "v8")]
use crate::src::inspector::string_16::String16;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_console_message::V8ConsoleMessageStoragePerContextData;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger_agent_impl::BreakpointInfo;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_inspector_session_impl::V8InspectorSessionImpl;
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
use crate::src::maglev::maglev_kna_map::KnaMap_2;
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
use crate::src::wasm::value_type::CanonicalTypeIndex;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_engine::NativeModuleCacheKey;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_module::{AdaptiveMap, CompilationPriority, WireBytesRef};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_opcodes::WasmOpcode;
#[cfg(feature = "v8")]
use crate::src::zone::zone::{Zone, ZoneObject};
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::{ZoneAllocator, ZoneAllocatorAstRawStringPtrPairSourceTextModuleDescriptorEntry_2};
#[cfg(feature = "v8")]
use crate::src::zone::zone_compact_set::ZoneCompactSet;
#[cfg(feature = "v8")]
use crate::src::zone::zone_containers::{SmallZoneVector, ZoneMap, ZoneVector};
#[cfg(feature = "v8")]
use crate::src::zone::zone_list::ZoneList;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare<_Key, _CP, _Compare> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(_Key, _CP, _Compare)>,
}

#[cfg(feature = "benchmarks")]
pub type MapValueCompareObjectTemplateWrapperTypeInfo =
    __map_value_compare<*mut WrapperTypeInfo, PairWrapperTypeInfoPtrConst, less<*mut WrapperTypeInfo>>;

#[cfg(feature = "benchmarks")]
pub type MapValueCompareObjectTemplateVoid =
    __map_value_compare<*mut WrapperTypeInfo, PairWrapperTypeInfoPtrConst, LessVoid>;

#[cfg(feature = "unittests")]
pub type MapValueCompareValue = __map_value_compare<CZString, pair<CZString, Value>, less<CZString>>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareSymbolFn = __map_value_compare<
    Option<unsafe fn(*mut *const i8) -> bool>,
    PairFnConst,
    less<Option<unsafe fn(*mut *const i8) -> bool>>,
>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareSymbolVoid =
    __map_value_compare<Option<unsafe fn(*mut *const i8) -> bool>, PairFnConst, LessVoid>;

pub type MapValueCompareI8CharTraitsStringBasicStringConst =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstStringBasicStringConst, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareI8CharTraitsMeasureUnit =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstMeasureUnit, LessVoid>;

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
pub type MapValueCompareAstRawString =
    __map_value_compare<*const AstRawString, PairAstRawStringPtr, ImportAttributesKeyComparer>;

#[cfg(feature = "v8")]
pub type MapValueCompareSourceTextModuleDescriptorEntryAstRawStringComparer_2 = __map_value_compare<
    *const AstRawString,
    pair<*const AstRawString, *mut SourceTextModuleDescriptorEntry>,
    AstRawStringComparer,
>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareStringExternMacro =
    __map_value_compare<*const ExternMacro, PairExternMacroPtrConst, less<*const ExternMacro>>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareStringVoidExternMacro =
    __map_value_compare<*const ExternMacro, PairExternMacroPtrConst, LessVoid>;

pub type MapValueCompareU8PtrVoidPtrPtrLess =
    __map_value_compare<*mut *const rt::c_void, pair<*mut *const rt::c_void, *mut u8>, less<*mut *const rt::c_void>>;

pub type MapValueCompareU8PtrVoidLess =
    __map_value_compare<*mut *const rt::c_void, pair<*mut *const rt::c_void, *mut u8>, LessVoid>;

#[cfg(feature = "cctest")]
pub type MapValueCompareCodeEventEntryVoidPtrLess =
    __map_value_compare<*const rt::c_void, pair<*const rt::c_void, CodeEventEntry>, less<*const rt::c_void>>;

#[cfg(feature = "cctest")]
pub type MapValueCompareCodeEventEntryVoidLess =
    __map_value_compare<*const rt::c_void, pair<*const rt::c_void, CodeEventEntry>, LessVoid>;

#[cfg(feature = "testing")]
pub type MapValueCompareMockObjectStateVoidPtrLess =
    __map_value_compare<*const rt::c_void, pair<*const rt::c_void, MockObjectState>, less<*const rt::c_void>>;

#[cfg(feature = "testing")]
pub type MapValueCompareMockObjectStateVoidLess =
    __map_value_compare<*const rt::c_void, pair<*const rt::c_void, MockObjectState>, LessVoid>;

pub type MapValueCompareTask = __map_value_compare<f64, pair<f64, UniquePtrTask>, less<f64>>;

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
pub type MapValueCompareDevToolsSessionI32 = __map_value_compare<i32, PairI32ConstDevToolsSession, less<i32>>;

#[cfg(feature = "testing")]
pub type MapValueCompareDevToolsSessionVoid = __map_value_compare<i32, PairI32ConstDevToolsSession, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareStackSegmentI32 = __map_value_compare<i32, pair<i32, StackSegment>, less<i32>>;

#[cfg(feature = "v8")]
pub type MapValueCompareStackSegmentVoid = __map_value_compare<i32, pair<i32, StackSegment>, LessVoid>;

pub type MapValueCompareI32I32 = __map_value_compare<i32, pair<i32, i32>, less<i32>>;

impl<_Key: Copy, T: Copy> __map_value_compare<_Key, pair<_Key, T>, less<_Key>> {
    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self {
        less::<_Key>::assign(this as *mut less<_Key>, less::<_Key> { _empty: 0, _of: std::marker::PhantomData });
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        less::<_Key>::assign_move(this as *mut less<_Key>, less::<_Key> { _empty: 0, _of: std::marker::PhantomData });
        this
    }

    #[inline]
    pub unsafe fn swap(this: *mut Self, __y: *mut Self) {
        swap_ref_5::<less<_Key>>(this as *mut less<_Key>, __y as *mut less<_Key>);
    }
}

pub type MapValueCompareI32VoidI32 = __map_value_compare<i32, pair<i32, i32>, LessVoid>;

pub type MapValueCompareStringI32 = __map_value_compare<i32, PairI32ConstString, less<i32>>;

pub type MapValueCompareStringVoidI32 = __map_value_compare<i32, PairI32ConstString, LessVoid>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareInstanceTypeTreeI32 = __map_value_compare<i32, pair<i32, UniquePtrInstanceTypeTree>, less<i32>>;

pub type MapValueCompareI32UnorderedSetI32 = __map_value_compare<i32, pair<i32, UnorderedSetI32EqualTo>, less<i32>>;

pub type MapValueCompareI32UnorderedSetVoid = __map_value_compare<i32, pair<i32, UnorderedSetI32EqualTo>, LessVoid>;

#[cfg(feature = "testing")]
pub type MapValueCompareContextI32 = __map_value_compare<i32, pair<i32, VectorContextGlobalAllocator>, less<i32>>;

#[cfg(feature = "testing")]
pub type MapValueCompareContextVoid = __map_value_compare<i32, pair<i32, VectorContextGlobalAllocator>, LessVoid>;

pub type MapValueCompareU32I32 = __map_value_compare<i32, pair<i32, u32>, less<i32>>;

pub type MapValueCompareU32VoidI32 = __map_value_compare<i32, pair<i32, u32>, LessVoid>;

pub type MapValueCompareUsizeI32 = __map_value_compare<i32, pair<i32, usize>, less<i32>>;

pub type MapValueCompareUsizeVoidI32 = __map_value_compare<i32, pair<i32, usize>, LessVoid>;

#[cfg(feature = "unittests")]
pub type MapValueCompareI32MoveOnlyTypeI32 = __map_value_compare<i32, PairI32ConstI32MoveOnlyType, less<i32>>;

#[cfg(feature = "unittests")]
pub type MapValueCompareI32MoveOnlyTypeVoid = __map_value_compare<i32, PairI32ConstI32MoveOnlyType, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareCaseClauseI32 = __map_value_compare<i32, pair<i32, *mut CaseClause>, less<i32>>;

#[cfg(feature = "v8")]
pub type MapValueCompareCaseClauseVoid = __map_value_compare<i32, pair<i32, *mut CaseClause>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareScriptI32 = __map_value_compare<i32, PairI32ConstScript, less<i32>>;

#[cfg(feature = "v8")]
pub type MapValueCompareScriptVoid = __map_value_compare<i32, PairI32ConstScript, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareJumpInfoI32 = __map_value_compare<i32, pair<i32, JumpInfo>, less<i32>>;

#[cfg(feature = "v8")]
pub type MapValueCompareJumpInfoVoid = __map_value_compare<i32, pair<i32, JumpInfo>, LessVoid>;

#[cfg(feature = "unittests")]
pub type MapValueCompareMutablePageI32 = __map_value_compare<i32, pair<i32, *mut MutablePage>, less<i32>>;

#[cfg(feature = "unittests")]
pub type MapValueCompareMutablePageVoid = __map_value_compare<i32, pair<i32, *mut MutablePage>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareI32ZoneMapPtrI32 = __map_value_compare<i32, PairI32ConstI32ZoneMapPtr, less<i32>>;

#[cfg(feature = "v8")]
pub type MapValueCompareI32ZoneMapPtrVoid = __map_value_compare<i32, PairI32ConstI32ZoneMapPtr, LessVoid>;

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
pub type MapValueCompareNodePtrPersistentMapI32 = __map_value_compare<i32, PairI32ConstNode, less<i32>>;

#[cfg(feature = "v8")]
pub type MapValueCompareNodePtrPersistentMapVoidI32 = __map_value_compare<i32, PairI32ConstNode, LessVoid>;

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
pub type MapValueCompareProtocolPromiseHandlerIsize =
    __map_value_compare<isize, pair<isize, UniquePtrProtocolPromiseHandler>, less<isize>>;

#[cfg(feature = "v8")]
pub type MapValueCompareProtocolPromiseHandlerVoid =
    __map_value_compare<isize, pair<isize, UniquePtrProtocolPromiseHandler>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareIntPtrConstantIsize = __map_value_compare<isize, pair<isize, *mut IntPtrConstant>, less<isize>>;

#[cfg(feature = "v8")]
pub type MapValueCompareIntPtrConstantVoid = __map_value_compare<isize, pair<isize, *mut IntPtrConstant>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareString16I32F64 = __map_value_compare<pair<i32, String16>, PairI32PairConstF64, LessI32>;

#[cfg(feature = "v8")]
pub type MapValueCompareString16VoidF64 = __map_value_compare<pair<i32, String16>, PairI32PairConstF64, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareString16I32I32 = __map_value_compare<pair<i32, String16>, PairI32PairConstI32String16, LessI32>;

#[cfg(feature = "v8")]
pub type MapValueCompareString16VoidI32 =
    __map_value_compare<pair<i32, String16>, PairI32PairConstI32String16, LessVoid>;

pub type MapValueCompareIsizeIsize = __map_value_compare<pair<isize, isize>, PairIsizePairConstI32, LessIsize>;

pub type MapValueCompareIsizeVoid = __map_value_compare<pair<isize, isize>, PairIsizePairConstI32, LessVoid>;

#[cfg(feature = "shell")]
pub type MapValueCompareModuleTypeStringModule = __map_value_compare<
    PairStringBasicStringModuleType,
    PairStringPairConstModule,
    less<PairStringBasicStringModuleType>,
>;

#[cfg(feature = "shell")]
pub type MapValueCompareModuleTypeVoidModule =
    __map_value_compare<PairStringBasicStringModuleType, PairStringPairConstModule, LessVoid>;

#[cfg(feature = "shell")]
pub type MapValueCompareModuleTypeStringObject = __map_value_compare<
    PairStringBasicStringModuleType,
    PairStringPairConstObject,
    less<PairStringBasicStringModuleType>,
>;

#[cfg(feature = "shell")]
pub type MapValueCompareModuleTypeVoidObject =
    __map_value_compare<PairStringBasicStringModuleType, PairStringPairConstObject, LessVoid>;

#[cfg(feature = "shell")]
pub type MapValueCompareScriptTypeString = __map_value_compare<
    PairStringBasicStringScriptType,
    pair<PairStringBasicStringScriptType, UniquePtrCachedData>,
    less<PairStringBasicStringScriptType>,
>;

#[cfg(feature = "shell")]
pub type MapValueCompareScriptTypeVoid = __map_value_compare<
    PairStringBasicStringScriptType,
    pair<PairStringBasicStringScriptType, UniquePtrCachedData>,
    LessVoid,
>;

pub type MapValueCompareUsizeUsizePairLessBool =
    __map_value_compare<pair<usize, usize>, PairUsizePairConstBool, LessUsize>;

pub type MapValueCompareUsizeVoidUsizePair = __map_value_compare<pair<usize, usize>, PairUsizePairConstBool, LessVoid>;

pub type MapValueCompareUsizeUsizePairLessU32 =
    __map_value_compare<pair<usize, usize>, PairUsizePairConstU32, LessUsize>;

pub type MapValueCompareUsizeVoidUsizePair_2 = __map_value_compare<pair<usize, usize>, PairUsizePairConstU32, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareUsizeNodeBranchCondition =
    __map_value_compare<pair<*mut Node, usize>, PairNodePtrPairConstBranchCondition, LessNode>;

#[cfg(feature = "v8")]
pub type MapValueCompareUsizeVoidNode =
    __map_value_compare<pair<*mut Node, usize>, PairNodePtrPairConstBranchCondition, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareUsizeNodeNodeWithType =
    __map_value_compare<pair<*mut Node, usize>, PairNodePtrPairConstNodeWithType, LessNode>;

#[cfg(feature = "v8")]
pub type MapValueCompareUsizeVoidNode_2 =
    __map_value_compare<pair<*mut Node, usize>, PairNodePtrPairConstNodeWithType, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareInstructionOperand = __map_value_compare<
    pair<*mut ParallelMove, InstructionOperand>,
    PairParallelMovePtrPairConst,
    DelayedInsertionMapCompare,
>;

#[cfg(feature = "shell")]
pub type MapValueCompareWorkerWorker =
    __map_value_compare<shared_ptr<Worker>, PairWorkerSharedPtrConst, less<shared_ptr<Worker>>>;

#[cfg(feature = "shell")]
pub type MapValueCompareWorkerVoid = __map_value_compare<shared_ptr<Worker>, PairWorkerSharedPtrConst, LessVoid>;

#[cfg(feature = "cctest")]
pub type MapValueCompareI8CharTraitsCcTestString =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstCcTest, less<basic_string<i8>>>;

#[cfg(feature = "cctest")]
pub type MapValueCompareI8CharTraitsCcTestVoid =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstCcTest, LessVoid>;

#[cfg(feature = "benchmarks")]
pub type MapValueCompareI8CharTraitsCounterStatString =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstCounterStat, less<basic_string<i8>>>;

#[cfg(feature = "benchmarks")]
pub type MapValueCompareI8CharTraitsCounterStatVoid =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstCounterStat, LessVoid>;

#[cfg(feature = "unittests")]
pub type MapValueCompareI8CharTraitsValueString =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstValue, less<basic_string<i8>>>;

#[cfg(feature = "unittests")]
pub type MapValueCompareI8CharTraitsValueVoid =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstValue, LessVoid>;

#[cfg(feature = "benchmarks")]
pub type MapValueCompareI8CharTraitsCounterString =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstCounter, less<basic_string<i8>>>;

#[cfg(feature = "benchmarks")]
pub type MapValueCompareI8CharTraitsCounterVoid =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstCounter, LessVoid>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareI8CharTraitsJsonObjectString =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstJsonObject, less<basic_string<i8>>>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareI8CharTraitsJsonObjectVoid =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstJsonObject, LessVoid>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareI8CharTraitsAggregateTypeString =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstAggregateType, less<basic_string<i8>>>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareI8CharTraitsAggregateTypeVoid =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstAggregateType, LessVoid>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareI8CharTraitsClassTypeString =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstClassType, less<basic_string<i8>>>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareI8CharTraitsClassTypeVoid =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstClassType, LessVoid>;

pub type MapValueCompareI8CharTraitsI32String =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstI32, less<basic_string<i8>>>;

pub type MapValueCompareI8CharTraitsI32Void =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstI32, LessVoid>;

#[cfg(feature = "redline")]
pub type MapValueCompareI8CharTraitsSelectorRegistryEntryString =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstSelectorRegistryEntry, less<basic_string<i8>>>;

#[cfg(feature = "redline")]
pub type MapValueCompareI8CharTraitsSelectorRegistryEntryVoid =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstSelectorRegistryEntry, LessVoid>;

#[cfg(feature = "redline")]
pub type MapValueCompareI8CharTraitsSelectorRegistryEntryString_2 =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstSelectorRegistryEntry_2, less<basic_string<i8>>>;

#[cfg(feature = "redline")]
pub type MapValueCompareI8CharTraitsSelectorRegistryEntryVoid_2 =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstSelectorRegistryEntry_2, LessVoid>;

#[cfg(feature = "redline")]
pub type MapValueCompareI8CharTraitsSelectorRegistryEntryString_3 =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstSelectorRegistryEntry_3, less<basic_string<i8>>>;

#[cfg(feature = "redline")]
pub type MapValueCompareI8CharTraitsSelectorRegistryEntryVoid_3 =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstSelectorRegistryEntry_3, LessVoid>;

pub type MapValueCompareI8CharTraitsStringMapI8 =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstStringMapUsize, less<basic_string<i8>>>;

pub type MapValueCompareI8CharTraitsStringMapUsize =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstStringMapUsize, LessVoid>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareI8CharTraitsStringMapI8_2 =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstStringMapSourcePosition, less<basic_string<i8>>>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareI8CharTraitsStringMapSourcePosition =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstStringMapSourcePosition, LessVoid>;

pub type MapValueCompareI8CharTraitsUsizePairString =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstUsizePair, less<basic_string<i8>>>;

pub type MapValueCompareI8CharTraitsUsizePairVoid =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstUsizePair, LessVoid>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareI8CharTraitsAnnotationParameterString =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstAnnotationParameter, less<basic_string<i8>>>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareI8CharTraitsAnnotationParameterVoid =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstAnnotationParameter, LessVoid>;

pub type MapValueCompareI8CharTraitsStringBasicString =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstStringBasicStringConst, less<basic_string<i8>>>;

#[cfg(feature = "v8")]
pub type MapValueCompareI8CharTraitsCalendarString =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstCalendar, less<basic_string<i8>>>;

#[cfg(feature = "v8")]
pub type MapValueCompareI8CharTraitsCalendarVoid =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstCalendar, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareI8CharTraitsDateTimePatternGeneratorString =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstDateTimePatternGenerator, less<basic_string<i8>>>;

#[cfg(feature = "v8")]
pub type MapValueCompareI8CharTraitsDateTimePatternGeneratorVoid =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstDateTimePatternGenerator, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareI8CharTraitsSimpleDateFormatString =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstSimpleDateFormat, less<basic_string<i8>>>;

#[cfg(feature = "v8")]
pub type MapValueCompareI8CharTraitsSimpleDateFormatVoid =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstSimpleDateFormat, LessVoid>;

pub type MapValueCompareI8CharTraitsI32VectorUniquePtrString =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstI32VectorUniquePtr, less<basic_string<i8>>>;

pub type MapValueCompareI8CharTraitsI32VectorUniquePtrVoid =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstI32VectorUniquePtr, LessVoid>;

pub type MapValueCompareI8CharTraitsSyncPointState =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstSyncPointState, LessVoid>;

#[cfg(feature = "unittests")]
pub type MapValueCompareI8CharTraitsGcHistogramString =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstGcHistogram, less<basic_string<i8>>>;

#[cfg(feature = "unittests")]
pub type MapValueCompareI8CharTraitsGcHistogramVoid =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstGcHistogram, LessVoid>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareI8CharTraitsExternMacroString =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstExternMacro, less<basic_string<i8>>>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareI8CharTraitsExternMacroVoid =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstExternMacro, LessVoid>;

#[cfg(feature = "redline")]
pub type MapValueCompareI8CharTraitsHitString =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstHit, less<basic_string<i8>>>;

#[cfg(feature = "redline")]
pub type MapValueCompareI8CharTraitsHitVoid =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstHit, LessVoid>;

#[cfg(feature = "testing")]
pub type MapValueCompareI8CharTraitsTypeParameterizedTestSuiteInfoString = __map_value_compare<
    basic_string<i8>,
    PairStringBasicStringConstTypeParameterizedTestSuiteInfo,
    less<basic_string<i8>>,
>;

#[cfg(feature = "testing")]
pub type MapValueCompareI8CharTraitsTypeParameterizedTestSuiteInfoVoid =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstTypeParameterizedTestSuiteInfo, LessVoid>;

pub type MapValueCompareI8CharTraitsUsizeString =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstUsize, less<basic_string<i8>>>;

pub type MapValueCompareI8CharTraitsUsizeVoid =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstUsize, LessVoid>;

pub type MapValueCompareI8CharTraitsExportSnapshotString =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstExportSnapshot, less<basic_string<i8>>>;

pub type MapValueCompareI8CharTraitsExportSnapshotVoid =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstExportSnapshot, LessVoid>;

#[cfg(feature = "unittests")]
pub type MapValueCompareI8CharTraitsModuleString =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstModule, less<basic_string<i8>>>;

#[cfg(feature = "unittests")]
pub type MapValueCompareI8CharTraitsModuleVoid =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstModule, LessVoid>;

pub type MapValueCompareI8CharTraitsTimeTicksString =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstTimeTicks, less<basic_string<i8>>>;

pub type MapValueCompareI8CharTraitsTimeTicksVoid =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstTimeTicks, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareI8CharTraitsOrderedStatsString =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstOrderedStats, less<basic_string<i8>>>;

#[cfg(feature = "v8")]
pub type MapValueCompareI8CharTraitsOrderedStatsVoid =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstOrderedStats, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareI8CharTraitsPhaseStatsString =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstPhaseStats, less<basic_string<i8>>>;

#[cfg(feature = "v8")]
pub type MapValueCompareI8CharTraitsPhaseStatsVoid =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstPhaseStats, LessVoid>;

#[cfg(feature = "cctest")]
pub type MapValueCompareI8CharTraitsSymbolInfoString =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstSymbolInfo, less<basic_string<i8>>>;

#[cfg(feature = "cctest")]
pub type MapValueCompareI8CharTraitsSymbolInfoVoid =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstSymbolInfo, LessVoid>;

#[cfg(feature = "unittests")]
pub type MapValueCompareI8CharTraitsCapturedOperationString =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstCapturedOperation, less<basic_string<i8>>>;

#[cfg(feature = "unittests")]
pub type MapValueCompareI8CharTraitsCapturedOperationVoid =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstCapturedOperation, LessVoid>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareI8CharTraitsBitFieldStructDeclarationString =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstBitFieldStructDeclaration, less<basic_string<i8>>>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareI8CharTraitsBitFieldStructDeclarationVoid =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstBitFieldStructDeclaration, LessVoid>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareI8CharTraitsLocalValueString =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstLocalValue, less<basic_string<i8>>>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareI8CharTraitsLocalValueVoid =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstLocalValue, LessVoid>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareI8CharTraitsSourceIdString =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstSourceId, less<basic_string<i8>>>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareI8CharTraitsSourceIdVoid =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstSourceId, LessVoid>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareI8CharTraitsSourcePositionString =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstSourcePosition, less<basic_string<i8>>>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareI8CharTraitsSourcePositionVoid =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstSourcePosition, LessVoid>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareI8CharTraitsSymbolString =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstSymbol, less<basic_string<i8>>>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareI8CharTraitsSymbolVoid =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstSymbol, LessVoid>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareI8CharTraitsVisitResultString =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstVisitResult, less<basic_string<i8>>>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareI8CharTraitsVisitResultVoid =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstVisitResult, LessVoid>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareI8CharTraitsJsonValueString =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstJsonValue, less<basic_string<i8>>>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareI8CharTraitsJsonValueVoid =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstJsonValue, LessVoid>;

#[cfg(feature = "unittests")]
pub type MapValueCompareI8CharTraitsCanonicalTypeIndexString =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstCanonicalTypeIndex, less<basic_string<i8>>>;

#[cfg(feature = "unittests")]
pub type MapValueCompareI8CharTraitsCanonicalTypeIndexVoid =
    __map_value_compare<basic_string<i8>, PairStringBasicStringConstCanonicalTypeIndex, LessVoid>;

pub type MapValueCompareI8CharTraitsStringView =
    __map_value_compare<basic_string_view<i8, CharTraitsI8>, PairStringViewBasicStringViewConstI32, LessStringView>;

pub type MapValueCompareI8CharTraitsVoid =
    __map_value_compare<basic_string_view<i8, CharTraitsI8>, PairStringViewBasicStringViewConstI32, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareI32SlotKind = __map_value_compare<TupleI32Void, pair<TupleI32Void, i32>, less<TupleI32Void>>;

#[cfg(feature = "v8")]
pub type MapValueCompareI32VoidSlotKind = __map_value_compare<TupleI32Void, pair<TupleI32Void, i32>, LessVoid>;

#[cfg(feature = "testing")]
pub type MapValueCompareU16U16 = __map_value_compare<VectorU16Allocator, PairU16VectorConst, less<VectorU16Allocator>>;

#[cfg(feature = "testing")]
pub type MapValueCompareU16Void = __map_value_compare<VectorU16Allocator, PairU16VectorConst, LessVoid>;

pub type MapValueCompareU8U8 = __map_value_compare<u8, pair<u8, u8>, less<u8>>;

pub type MapValueCompareU8Void = __map_value_compare<u8, pair<u8, u8>, LessVoid>;

pub type MapValueCompareBoolU32 = __map_value_compare<u32, pair<u32, bool>, less<u32>>;

pub type MapValueCompareBoolVoidU32 = __map_value_compare<u32, pair<u32, bool>, LessVoid>;

pub type MapValueCompareI32U32 = __map_value_compare<u32, pair<u32, i32>, less<u32>>;

pub type MapValueCompareI32VoidU32 = __map_value_compare<u32, pair<u32, i32>, LessVoid>;

#[cfg(feature = "mksnapshot")]
pub type MapValueCompareRootIndexU32 = __map_value_compare<u32, pair<u32, ListRootIndex>, less<u32>>;

#[cfg(feature = "mksnapshot")]
pub type MapValueCompareRootIndexVoid = __map_value_compare<u32, pair<u32, ListRootIndex>, LessVoid>;

pub type MapValueCompareStringU32 = __map_value_compare<u32, PairU32ConstString, less<u32>>;

pub type MapValueCompareStringVoidU32 = __map_value_compare<u32, PairU32ConstString, LessVoid>;

pub type MapValueCompareU32PairVectorU32U8 = __map_value_compare<u32, pair<u32, VectorU32PairAllocatorU8>, less<u32>>;

pub type MapValueCompareU32PairVectorVoidU8 = __map_value_compare<u32, pair<u32, VectorU32PairAllocatorU8>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareU32PairVectorU32CallTargetVector =
    __map_value_compare<u32, pair<u32, VectorU32PairAllocatorCallTargetVector>, less<u32>>;

#[cfg(feature = "v8")]
pub type MapValueCompareU32PairVectorVoidCallTargetVector =
    __map_value_compare<u32, pair<u32, VectorU32PairAllocatorCallTargetVector>, LessVoid>;

pub type MapValueCompareI8UniqueArrayVectorU32 =
    __map_value_compare<u32, pair<u32, VectorI8UniqueArrayAllocator>, less<u32>>;

pub type MapValueCompareI8UniqueArrayVectorVoid =
    __map_value_compare<u32, pair<u32, VectorI8UniqueArrayAllocator>, LessVoid>;

pub type MapValueCompareU32U32 = __map_value_compare<u32, pair<u32, u32>, less<u32>>;

pub type MapValueCompareU32VoidU32 = __map_value_compare<u32, pair<u32, u32>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareInliningTreeU32 = __map_value_compare<u32, PairU32ConstInliningTree, less<u32>>;

#[cfg(feature = "v8")]
pub type MapValueCompareInliningTreeVoid = __map_value_compare<u32, PairU32ConstInliningTree, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareNodeObservationU32 = __map_value_compare<u32, pair<u32, *mut NodeObservation>, less<u32>>;

#[cfg(feature = "v8")]
pub type MapValueCompareNodeObservationVoid = __map_value_compare<u32, pair<u32, *mut NodeObservation>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareNodePtrPersistentMapU32 = __map_value_compare<u32, PairU32ConstNode, less<u32>>;

#[cfg(feature = "v8")]
pub type MapValueCompareNodePtrPersistentMapVoidU32 = __map_value_compare<u32, PairU32ConstNode, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareUint32ConstantU32 = __map_value_compare<u32, pair<u32, *mut Uint32Constant>, less<u32>>;

#[cfg(feature = "v8")]
pub type MapValueCompareUint32ConstantVoid = __map_value_compare<u32, pair<u32, *mut Uint32Constant>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareMovableLabelU32 = __map_value_compare<u32, pair<u32, MovableLabel>, less<u32>>;

#[cfg(feature = "v8")]
pub type MapValueCompareMovableLabelVoid = __map_value_compare<u32, pair<u32, MovableLabel>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareNameMapU32 = __map_value_compare<u32, PairU32ConstNameMap, less<u32>>;

#[cfg(feature = "v8")]
pub type MapValueCompareNameMapVoid = __map_value_compare<u32, PairU32ConstNameMap, LessVoid>;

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
pub type MapValueCompareUsizePairUsize = __map_value_compare<usize, PairUsizeConstUsizePair, less<usize>>;

#[cfg(feature = "v8")]
pub type MapValueCompareUsizePairVoid = __map_value_compare<usize, PairUsizeConstUsizePair, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareAllocationNodeUsize =
    __map_value_compare<usize, pair<usize, UniquePtrAllocationNode>, less<usize>>;

#[cfg(feature = "v8")]
pub type MapValueCompareAllocationNodeVoid = __map_value_compare<usize, pair<usize, UniquePtrAllocationNode>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareWasmCodeUniquePtrUsize =
    __map_value_compare<usize, pair<usize, UniquePtrWasmCode>, less<usize>>;

#[cfg(feature = "v8")]
pub type MapValueCompareWasmCodeUniquePtrVoid = __map_value_compare<usize, pair<usize, UniquePtrWasmCode>, LessVoid>;

pub type MapValueCompareUsizeVectorUsize =
    __map_value_compare<usize, pair<usize, VectorElementOfImplCorpusTypeAllocator>, less<usize>>;

pub type MapValueCompareUsizeVectorVoid =
    __map_value_compare<usize, pair<usize, VectorElementOfImplCorpusTypeAllocator>, LessVoid>;

pub type MapValueCompareU32Usize = __map_value_compare<usize, pair<usize, u32>, less<usize>>;

pub type MapValueCompareU32VoidUsize = __map_value_compare<usize, pair<usize, u32>, LessVoid>;

pub type MapValueCompareUsizeUsizeLess = __map_value_compare<usize, pair<usize, usize>, less<usize>>;

pub type MapValueCompareUsizeVoidUsize = __map_value_compare<usize, pair<usize, usize>, LessVoid>;

#[cfg(feature = "unittests")]
pub type MapValueCompareUsizeMoveOnlyTypeUsize =
    __map_value_compare<usize, PairUsizeConstUsizeMoveOnlyType, less<usize>>;

#[cfg(feature = "unittests")]
pub type MapValueCompareUsizeMoveOnlyTypeVoid = __map_value_compare<usize, PairUsizeConstUsizeMoveOnlyType, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareRangeStackUsize = __map_value_compare<usize, pair<usize, RangeStack>, less<usize>>;

#[cfg(feature = "v8")]
pub type MapValueCompareRangeStackVoid = __map_value_compare<usize, pair<usize, RangeStack>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareCodeEntryMapInfo = __map_value_compare<usize, pair<usize, CodeEntryMapInfo>, less<usize>>;

pub type MapValueCompareJitAllocationUsize = __map_value_compare<usize, pair<usize, JitAllocation>, less<usize>>;

pub type MapValueCompareJitAllocationVoid = __map_value_compare<usize, pair<usize, JitAllocation>, LessVoid>;

pub type MapValueCompareJitPageUsize = __map_value_compare<usize, pair<usize, *mut JitPage>, less<usize>>;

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
pub type MapValueCompareWasmCodePtrUsize = __map_value_compare<usize, pair<usize, *mut WasmCode>, less<usize>>;

#[cfg(feature = "v8")]
pub type MapValueCompareWasmCodePtrVoid = __map_value_compare<usize, pair<usize, *mut WasmCode>, LessVoid>;

#[cfg(feature = "unittests")]
pub type MapValueCompareStringCrashKeyId = __map_value_compare<CrashKeyId, PairCrashKeyId, less<CrashKeyId>>;

#[cfg(feature = "shell")]
pub type MapValueCompareFunctionIsolate =
    __map_value_compare<*mut Isolate, pair<*mut Isolate, PairFunction>, less<*mut Isolate>>;

#[cfg(feature = "shell")]
pub type MapValueCompareFunctionVoid = __map_value_compare<*mut Isolate, pair<*mut Isolate, PairFunction>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareDefaultForegroundTaskRunnerIsolate =
    __map_value_compare<*mut Isolate, PairIsolatePtr, less<*mut Isolate>>;

#[cfg(feature = "v8")]
pub type MapValueCompareDefaultForegroundTaskRunnerVoid = __map_value_compare<*mut Isolate, PairIsolatePtr, LessVoid>;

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
pub type MapValueCompareU32VectorConst =
    __map_value_compare<ConstVector<u32>, PairU32VectorConst, CharacterClassStringLess>;

#[cfg(feature = "v8")]
pub type MapValueCompareHeadAndTailIsolate =
    __map_value_compare<*mut isolate::Isolate, pair<*mut isolate::Isolate, HeadAndTail>, less<*mut isolate::Isolate>>;

#[cfg(feature = "v8")]
pub type MapValueCompareHeadAndTailVoidLessIsolate =
    __map_value_compare<*mut isolate::Isolate, pair<*mut isolate::Isolate, HeadAndTail>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareI32VectorLabel =
    __map_value_compare<*mut Label, pair<*mut Label, VectorI32Allocator>, less<*mut Label>>;

#[cfg(feature = "v8")]
pub type MapValueCompareI32VectorVoid = __map_value_compare<*mut Label, pair<*mut Label, VectorI32Allocator>, LessVoid>;

#[cfg(feature = "unittests")]
pub type MapValueCompareI32MachineRepresentation =
    __map_value_compare<MachineRepresentation, pair<MachineRepresentation, i32>, less<MachineRepresentation>>;

#[cfg(feature = "unittests")]
pub type MapValueCompareI32VoidMachineRepresentation =
    __map_value_compare<MachineRepresentation, pair<MachineRepresentation, i32>, LessVoid>;

#[cfg(feature = "unittests")]
pub type MapValueCompareAllocatedOperandVectorMachineRepresentation = __map_value_compare<
    MachineRepresentation,
    pair<MachineRepresentation, VectorAllocatedOperand>,
    less<MachineRepresentation>,
>;

#[cfg(feature = "unittests")]
pub type MapValueCompareAllocatedOperandVectorVoid =
    __map_value_compare<MachineRepresentation, pair<MachineRepresentation, VectorAllocatedOperand>, LessVoid>;

#[cfg(feature = "unittests")]
pub type MapValueCompareConstantOperandMachineRepresentation = __map_value_compare<
    MachineRepresentation,
    pair<MachineRepresentation, VectorConstantOperand>,
    less<MachineRepresentation>,
>;

#[cfg(feature = "unittests")]
pub type MapValueCompareConstantOperandVoid =
    __map_value_compare<MachineRepresentation, pair<MachineRepresentation, VectorConstantOperand>, LessVoid>;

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
pub type MapValueCompareNodePtrBasicBlock =
    __map_value_compare<*mut BasicBlock, pair<*mut BasicBlock, *mut Node>, less<*mut BasicBlock>>;

#[cfg(feature = "v8")]
pub type MapValueCompareNodePtrVoidBasicBlock =
    __map_value_compare<*mut BasicBlock, pair<*mut BasicBlock, *mut Node>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareNodePtrVector = __map_value_compare<
    *mut CodeAssemblerVariableImpl,
    pair<*mut CodeAssemblerVariableImpl, VectorNodePtrAllocator_2>,
    ImplComparator,
>;

#[cfg(feature = "v8")]
pub type MapValueCompareNodePtrImplComparator = __map_value_compare<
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
pub type MapValueCompareMapRefZoneVectorMapRef = __map_value_compare<MapRef, PairMapRefConst, less<MapRef>>;

#[cfg(feature = "v8")]
pub type MapValueCompareMapRefZoneVectorVoid = __map_value_compare<MapRef, PairMapRefConst, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareMapRefZoneCompactSetNode = __map_value_compare<*mut Node, PairNodePtr, less<*mut Node>>;

#[cfg(feature = "v8")]
pub type MapValueCompareMapRefZoneCompactSetVoid = __map_value_compare<*mut Node, PairNodePtr, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareNodePtrZoneVectorNode = __map_value_compare<*mut Node, PairNodePtrConst, less<*mut Node>>;

#[cfg(feature = "v8")]
pub type MapValueCompareNodePtrZoneVectorVoid = __map_value_compare<*mut Node, PairNodePtrConst, LessVoid>;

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
pub type MapValueCompareNodePtrPersistentMapNodeFieldInfo =
    __map_value_compare<*mut Node, PairNodePtrFieldInfo, less<*mut Node>>;

#[cfg(feature = "v8")]
pub type MapValueCompareNodePtrPersistentMapVoidNode = __map_value_compare<*mut Node, PairNodePtrFieldInfo, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareNodePtrPersistentMapNodeFieldOrElementValue =
    __map_value_compare<*mut Node, PairNodePtrFieldOrElementValue, less<*mut Node>>;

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
pub type MapValueCompareAllocatedOperandPtrTopLevelLiveRange = __map_value_compare<
    *mut TopLevelLiveRange,
    pair<*mut TopLevelLiveRange, *mut AllocatedOperand>,
    less<*mut TopLevelLiveRange>,
>;

#[cfg(feature = "v8")]
pub type MapValueCompareAllocatedOperandPtrVoid =
    __map_value_compare<*mut TopLevelLiveRange, pair<*mut TopLevelLiveRange, *mut AllocatedOperand>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareNodePtrVariable = __map_value_compare<Variable, pair<Variable, *mut Node>, less<Variable>>;

#[cfg(feature = "v8")]
pub type MapValueCompareNodePtrVoidVariable = __map_value_compare<Variable, pair<Variable, *mut Node>, LessVoid>;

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
pub type MapValueCompareOpIndexMapSmallMapOpIndex =
    __map_value_compare<OpIndex, pair<OpIndex, SmallMapOpIndex>, less<OpIndex>>;

#[cfg(feature = "v8")]
pub type MapValueCompareOpIndexMapSmallMapVoid = __map_value_compare<OpIndex, pair<OpIndex, SmallMapOpIndex>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareOpIndexOpIndex = __map_value_compare<OpIndex, pair<OpIndex, OpIndex>, less<OpIndex>>;

#[cfg(feature = "v8")]
pub type MapValueCompareOpIndexVoid = __map_value_compare<OpIndex, pair<OpIndex, OpIndex>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareInlinedAllocationInlinedAllocation =
    __map_value_compare<*mut InlinedAllocation, PairInlinedAllocationPtrConst, less<*mut InlinedAllocation>>;

#[cfg(feature = "v8")]
pub type MapValueCompareInlinedAllocationVoid =
    __map_value_compare<*mut InlinedAllocation, PairInlinedAllocationPtrConst, LessVoid>;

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
pub type MapValueCompareI32ZoneListPtr =
    __map_value_compare<*mut Capture, PairCapturePtrConst, CaptureNameLess<u8, { ParseMode::BuildAST as i32 }>>;

#[cfg(feature = "v8")]
pub type MapValueCompareI32ZoneListPtr_2 =
    __map_value_compare<*mut Capture, PairCapturePtrConst, CaptureNameLess<u8, { ParseMode::VerifySyntax as i32 }>>;

#[cfg(feature = "v8")]
pub type MapValueCompareI32ZoneListPtr_3 =
    __map_value_compare<*mut Capture, PairCapturePtrConst, CaptureNameLess<u16, { ParseMode::BuildAST as i32 }>>;

#[cfg(feature = "v8")]
pub type MapValueCompareI32ZoneListPtr_4 =
    __map_value_compare<*mut Capture, PairCapturePtrConst, CaptureNameLess<u16, { ParseMode::VerifySyntax as i32 }>>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareInstanceTypeTreeInstanceTypeTree = __map_value_compare<
    *mut InstanceTypeTree,
    pair<*mut InstanceTypeTree, UniquePtrInstanceTypeTree>,
    CompareUnconstrainedTypes,
>;

pub type MapValueCompareStringDefinitionLocation =
    __map_value_compare<DefinitionLocation, PairDefinitionLocationConst, less<DefinitionLocation>>;

pub type MapValueCompareStringVoidDefinitionLocation =
    __map_value_compare<DefinitionLocation, PairDefinitionLocationConst, LessVoid>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareSourceIdSourceId = __map_value_compare<SourceId, pair<SourceId, SetSourceId>, less<SourceId>>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareSourceIdVoid = __map_value_compare<SourceId, pair<SourceId, SetSourceId>, LessVoid>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareSourcePositionSourceId =
    __map_value_compare<SourceId, pair<SourceId, VectorSourcePositionPairAllocator>, less<SourceId>>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareSourcePositionVoid =
    __map_value_compare<SourceId, pair<SourceId, VectorSourcePositionPairAllocator>, LessVoid>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareDeclarableSourceId =
    __map_value_compare<SourceId, pair<SourceId, VectorDeclarablePtrAllocator>, less<SourceId>>;

#[cfg(feature = "torque_base")]
pub type MapValueCompareDeclarableVoid =
    __map_value_compare<SourceId, pair<SourceId, VectorDeclarablePtrAllocator>, LessVoid>;

#[cfg(feature = "torque_base")]
pub type MapValueComparePerFileStreamsSourceId =
    __map_value_compare<SourceId, pair<SourceId, PerFileStreams>, less<SourceId>>;

#[cfg(feature = "torque_base")]
pub type MapValueComparePerFileStreamsVoid = __map_value_compare<SourceId, pair<SourceId, PerFileStreams>, LessVoid>;

#[cfg(feature = "torque_base")]
pub type MapValueComparePublishDiagnosticsNotificationSourceId =
    __map_value_compare<SourceId, PairSourceId, less<SourceId>>;

#[cfg(feature = "torque_base")]
pub type MapValueComparePublishDiagnosticsNotificationVoid = __map_value_compare<SourceId, PairSourceId, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareNativeModuleNativeModuleCacheKey = __map_value_compare<
    NativeModuleCacheKey,
    pair<NativeModuleCacheKey, OptionalNativeModule>,
    less<NativeModuleCacheKey>,
>;

#[cfg(feature = "v8")]
pub type MapValueCompareNativeModuleVoid =
    __map_value_compare<NativeModuleCacheKey, pair<NativeModuleCacheKey, OptionalNativeModule>, LessVoid>;

#[cfg(feature = "testing")]
pub type MapValueCompareI32MapWasmOpcode =
    __map_value_compare<WasmOpcode, pair<WasmOpcode, MapU32I32PairAllocator>, less<u32>>;

#[cfg(feature = "testing")]
pub type MapValueCompareI32MapVoid =
    __map_value_compare<WasmOpcode, pair<WasmOpcode, MapU32I32PairAllocator>, LessVoid>;

#[cfg(feature = "unittests")]
pub type MapValueCompareI8ArrayConstShuffleKey = __map_value_compare<ShuffleKey, PairShuffleKey, less<ShuffleKey>>;

#[cfg(feature = "unittests")]
pub type MapValueCompareI8ArrayConstVoid = __map_value_compare<ShuffleKey, PairShuffleKey, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareDisassemblyCollectorImplString16 =
    __map_value_compare<String16, pair<String16, UniquePtrDisassemblyCollectorImpl>, less<String16>>;

#[cfg(feature = "v8")]
pub type MapValueCompareDisassemblyCollectorImplVoid =
    __map_value_compare<String16, pair<String16, UniquePtrDisassemblyCollectorImpl>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareLocationString16 =
    __map_value_compare<String16, pair<String16, UniquePtrLocation>, less<String16>>;

#[cfg(feature = "v8")]
pub type MapValueCompareLocationVoid = __map_value_compare<String16, pair<String16, UniquePtrLocation>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareBreakpointInfoString16 =
    __map_value_compare<String16, pair<String16, BreakpointInfo>, less<String16>>;

#[cfg(feature = "v8")]
pub type MapValueCompareBreakpointInfoVoid = __map_value_compare<String16, pair<String16, BreakpointInfo>, LessVoid>;

#[cfg(feature = "v8")]
pub type MapValueCompareHeadAndTailVoidPtrLess =
    __map_value_compare<*mut rt::c_void, pair<*mut rt::c_void, HeadAndTail>, less<*mut rt::c_void>>;

#[cfg(feature = "v8")]
pub type MapValueCompareHeadAndTailVoidLessVoid =
    __map_value_compare<*mut rt::c_void, pair<*mut rt::c_void, HeadAndTail>, LessVoid>;

impl<_Key: Copy, T: Copy> __map_value_compare<_Key, pair<_Key, T>, LessVoid> {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0, _of: std::marker::PhantomData } }
}

impl<_Key: Copy, T: Copy, _Compare: Copy> __map_value_compare<_Key, pair<_Key, T>, _Compare> {
    #[inline]
    pub unsafe fn from_c(__c: _Compare) -> Self { Self { _empty: 0, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const _Compare { this as *const _Compare }
}

impl<T: Copy> __map_value_compare<usize, pair<usize, T>, less<usize>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_y_usize(self, __x: pair<usize, T>, __y: usize) -> bool {
        less::<usize> { _empty: 0, _of: std::marker::PhantomData }.call_usize(__x.first, __y)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_y(self, __x: *const pair<usize, T>, __y: usize) -> bool {
        less::<usize> { _empty: 0, _of: std::marker::PhantomData }.call_usize((*__x).first, __y)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_x_usize(self, __x: usize, __y: pair<usize, T>) -> bool {
        less::<usize> { _empty: 0, _of: std::marker::PhantomData }.call_usize(__x, __y.first)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_x(self, __x: usize, __y: *const pair<usize, T>) -> bool {
        less::<usize> { _empty: 0, _of: std::marker::PhantomData }.call_usize(__x, (*__y).first)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazySynthThreeWayComparatorPair<
    _Comparator,
    _LHS,
    T = LazySynthThreeWayComparatorLess<
        LessVoid,
        basic_string<i8, CharTraitsI8, BasicStringShortI8>,
        basic_string<i8, CharTraitsI8, BasicStringShortI8>,
    >,
> {
    pub __comp: T,
    pub _of: std::marker::PhantomData<(_Comparator, _LHS)>,
}

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorPageMemoryRegionStrConst = LazySynthThreeWayComparatorPair<
    MapValueComparePageMemoryRegionVoid,
    pair<*const u8, *mut PageMemoryRegion>,
    utility::__lazy_synth_three_way_comparator<LessVoid, *const u8>,
>;

pub type LazySynthThreeWayComparatorI32I32Pair =
    LazySynthThreeWayComparatorPair<MapValueCompareI32VoidI32, pair<i32, i32>, LazySynthThreeWayComparatorI32Void>;

pub type LazySynthThreeWayComparatorJitAllocationUsizeConst = LazySynthThreeWayComparatorPair<
    MapValueCompareJitAllocationVoid,
    pair<usize, JitAllocation>,
    LazySynthThreeWayComparatorUsizeVoid,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorTree = LazySynthThreeWayComparatorPair<
    MapValueCompareU32VectorConst,
    PairU32VectorConst,
    LazySynthThreeWayComparatorU32Vector,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorAstNodeSourceRangesZoneObjectPtrPair = LazySynthThreeWayComparatorPair<
    MapValueCompareAstNodeSourceRangesVoid,
    pair<*mut ZoneObject, *mut AstNodeSourceRanges>,
    utility::__lazy_synth_three_way_comparator<LessVoid, *mut ZoneObject>,
>;

impl<T: Copy, U: Copy>
    LazySynthThreeWayComparatorPair<
        __map_value_compare<T, pair<T, U>, LessVoid>,
        pair<T, U>,
        LazySynthThreeWayComparatorLess<LessVoid, T, T>,
    >
{
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare<T, pair<T, U>, LessVoid>) -> Self {
        Self {
            __comp: LazySynthThreeWayComparatorLess::<LessVoid, T, T>::new(*__map_value_compare::<
                T,
                pair<T, U>,
                LessVoid,
            >::key_comp(__comp)),
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy, U: Copy, V: Copy>
    LazySynthThreeWayComparatorPair<
        __map_value_compare<T, pair<T, *mut U>, V>,
        pair<T, *mut U>,
        utility::__lazy_synth_three_way_comparator<V, T>,
    >
{
    #[inline]
    pub unsafe fn new_2(__comp: *const __map_value_compare<T, pair<T, *mut U>, V>) -> Self {
        Self {
            __comp: utility::__lazy_synth_three_way_comparator::<V, T>::new(
                __map_value_compare::<T, pair<T, *mut U>, V>::key_comp(__comp),
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn call_pair(
        this: *const Self,
        __lhs: *const pair<T, *mut U>,
        __rhs: *const pair<T, *mut U>,
    ) -> __lazy_compare_result<V, T> {
        utility::__lazy_synth_three_way_comparator::<V, T>::call(
            &raw const (*this).__comp,
            &raw const (*__lhs).first,
            &raw const (*__rhs).first,
        )
    }
}

impl<T: Copy>
    LazySynthThreeWayComparatorPair<
        __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, LessVoid>,
        pair<basic_string<i8>, T>,
    >
{
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const pair<basic_string<i8>, T>,
        __rhs: *const pair<basic_string<i8>, T>,
    ) -> __eager_compare_result {
        LazySynthThreeWayComparatorStringBasicStringConst::call::<
            *const basic_string<i8>,
            *const basic_string<i8>,
            DefaultThreeWayComparatorString,
        >(&raw const (*__lhs).first, &raw const (*__rhs).first)
    }
}

pub trait New<T, U, V>: Sized {
    unsafe fn new(__comp: *const __map_value_compare<T, pair<T, U>, V>) -> Self;
}

impl<T: Copy, U: Copy> New<T, U, LessVoid>
    for LazySynthThreeWayComparatorPair<
        __map_value_compare<T, pair<T, U>, LessVoid>,
        pair<T, U>,
        LazySynthThreeWayComparatorLess<LessVoid, T, T>,
    >
{
    #[inline(always)]
    unsafe fn new(__comp: *const __map_value_compare<T, pair<T, U>, LessVoid>) -> Self {
        LazySynthThreeWayComparatorPair::<
            __map_value_compare<T, pair<T, U>, LessVoid>,
            pair<T, U>,
            LazySynthThreeWayComparatorLess<LessVoid, T, T>,
        >::new(__comp)
    }
}

impl<T: Copy, U: Copy, V: Copy> utility::New<__map_value_compare<T, pair<T, *mut U>, V>>
    for LazySynthThreeWayComparatorPair<
        __map_value_compare<T, pair<T, *mut U>, V>,
        pair<T, *mut U>,
        utility::__lazy_synth_three_way_comparator<V, T>,
    >
{
    #[inline(always)]
    unsafe fn new(__comp: *const __map_value_compare<T, pair<T, *mut U>, V>) -> Self {
        LazySynthThreeWayComparatorPair::<
            __map_value_compare<T, pair<T, *mut U>, V>,
            pair<T, *mut U>,
            utility::__lazy_synth_three_way_comparator<V, T>,
        >::new_2(__comp)
    }
}

pub trait Call<T, U, V>: Sized {
    unsafe fn call(this: *const Self, __lhs: T, __rhs: *const pair<U, V>) -> __eager_compare_result;
}

pub trait Call_2<_LHS, T, U>: Sized {
    unsafe fn call(this: *const Self, __lhs: _LHS, __rhs: pair<T, U>) -> __eager_compare_result;
}

impl<T: Copy> Call<*const pair<basic_string<i8>, T>, basic_string<i8>, T>
    for LazySynthThreeWayComparatorPair<
        __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, LessVoid>,
        pair<basic_string<i8>, T>,
    >
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        __lhs: *const pair<basic_string<i8>, T>,
        __rhs: *const pair<basic_string<i8>, T>,
    ) -> __eager_compare_result {
        <LazySynthThreeWayComparatorPair<
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, LessVoid>,
            pair<basic_string<i8>, T>,
        >>::call(this, __lhs, __rhs)
    }
}

impl<T: Copy, U: Copy, V: Copy> utility::Call_2<pair<T, *mut U>, pair<T, *mut U>, V, T>
    for LazySynthThreeWayComparatorPair<
        __map_value_compare<T, pair<T, *mut U>, V>,
        pair<T, *mut U>,
        utility::__lazy_synth_three_way_comparator<V, T>,
    >
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        __lhs: *const pair<T, *mut U>,
        __rhs: *const pair<T, *mut U>,
    ) -> __lazy_compare_result<V, T> {
        LazySynthThreeWayComparatorPair::<
            __map_value_compare<T, pair<T, *mut U>, V>,
            pair<T, *mut U>,
            utility::__lazy_synth_three_way_comparator<V, T>,
        >::call_pair(this, __lhs, __rhs)
    }
}

#[cfg(feature = "v8")]
impl Call_2<pair<i32, i32>, i32, i32> for LazySynthThreeWayComparatorI32I32Pair {
    #[inline(always)]
    unsafe fn call(this: *const Self, __lhs: pair<i32, i32>, __rhs: pair<i32, i32>) -> __eager_compare_result {
        LazySynthThreeWayComparatorI32I32Pair::call_i32(this, __lhs, __rhs)
    }
}

#[cfg(feature = "v8")]
impl Call<*const pair<usize, JitAllocation>, usize, JitAllocation>
    for LazySynthThreeWayComparatorJitAllocationUsizeConst
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        __lhs: *const pair<usize, JitAllocation>,
        __rhs: *const pair<usize, JitAllocation>,
    ) -> __eager_compare_result {
        LazySynthThreeWayComparatorJitAllocationUsizeConst::call_usize(this, __lhs, __rhs)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator<_Comparator, _LHS, _RHS, T> {
    pub __comp: T,
    pub _of: std::marker::PhantomData<(_Comparator, _LHS, _RHS)>,
}

#[cfg(feature = "benchmarks")]
pub type LazySynthThreeWayComparatorObjectTemplate = __lazy_synth_three_way_comparator<
    MapValueCompareObjectTemplateVoid,
    *mut WrapperTypeInfo,
    PairWrapperTypeInfoPtrConst,
    utility::__lazy_synth_three_way_comparator<LessVoid, *mut WrapperTypeInfo>,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorSymbol = __lazy_synth_three_way_comparator<
    MapValueCompareSymbolVoid,
    Option<unsafe fn(*mut *const i8) -> bool>,
    PairFnConst,
    LazySynthThreeWayComparatorFn,
>;

pub type LazySynthThreeWayComparatorI8CharTraitsVoidString = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsStringBasicStringConst,
    basic_string_view<i8, CharTraitsI8>,
    PairStringBasicStringConstStringBasicStringConst,
    LazySynthThreeWayComparatorStringViewVoidString,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI8CharTraitsVoidMeasureUnit = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsMeasureUnit,
    basic_string_view<i8, CharTraitsI8>,
    PairStringBasicStringConstMeasureUnit,
    LazySynthThreeWayComparatorStringViewVoidString,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorPageMemoryRegionStr = __lazy_synth_three_way_comparator<
    MapValueComparePageMemoryRegionStr,
    *const u8,
    pair<*const u8, *mut PageMemoryRegion>,
    LazySynthThreeWayComparatorStrStr,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorPageMemoryRegionVoid = __lazy_synth_three_way_comparator<
    MapValueComparePageMemoryRegionVoid,
    *const u8,
    pair<*const u8, *mut PageMemoryRegion>,
    utility::__lazy_synth_three_way_comparator<LessVoid, *const u8>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorSourceTextModuleDescriptorEntryVoid = __lazy_synth_three_way_comparator<
    MapValueCompareSourceTextModuleDescriptorEntryVoid,
    *const AstRawString,
    pair<*const AstRawString, *const SourceTextModuleDescriptorEntry>,
    utility::__lazy_synth_three_way_comparator<LessVoid, *const AstRawString>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorSourceTextModuleDescriptorEntryAstRawStringComparer =
    __lazy_synth_three_way_comparator<
        MapValueCompareSourceTextModuleDescriptorEntryAstRawStringComparer,
        *const AstRawString,
        pair<*const AstRawString, *const SourceTextModuleDescriptorEntry>,
        utility::__lazy_synth_three_way_comparator<AstRawStringComparer, *const AstRawString>,
    >;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorAstRawString = __lazy_synth_three_way_comparator<
    MapValueCompareAstRawString,
    *const AstRawString,
    PairAstRawStringPtr,
    utility::__lazy_synth_three_way_comparator<ImportAttributesKeyComparer, *const AstRawString>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorSourceTextModuleDescriptorEntryAstRawStringComparer_2 =
    __lazy_synth_three_way_comparator<
        MapValueCompareSourceTextModuleDescriptorEntryAstRawStringComparer_2,
        *const AstRawString,
        pair<*const AstRawString, *mut SourceTextModuleDescriptorEntry>,
        utility::__lazy_synth_three_way_comparator<AstRawStringComparer, *const AstRawString>,
    >;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorStringExternMacro = __lazy_synth_three_way_comparator<
    MapValueCompareStringVoidExternMacro,
    *const ExternMacro,
    PairExternMacroPtrConst,
    utility::__lazy_synth_three_way_comparator<LessVoid, *const ExternMacro>,
>;

pub type LazySynthThreeWayComparatorU8PtrVoidPtrPtrLess = __lazy_synth_three_way_comparator<
    MapValueCompareU8PtrVoidPtrPtrLess,
    *mut *const rt::c_void,
    pair<*mut *const rt::c_void, *mut u8>,
    LazySynthThreeWayComparatorVoidPtrPtr,
>;

pub type LazySynthThreeWayComparatorU8PtrVoidLess = __lazy_synth_three_way_comparator<
    MapValueCompareU8PtrVoidLess,
    *mut *const rt::c_void,
    pair<*mut *const rt::c_void, *mut u8>,
    utility::__lazy_synth_three_way_comparator<LessVoid, *mut *const rt::c_void>,
>;

#[cfg(feature = "cctest")]
pub type LazySynthThreeWayComparatorCodeEventEntryVoidPtrLess = __lazy_synth_three_way_comparator<
    MapValueCompareCodeEventEntryVoidPtrLess,
    *const rt::c_void,
    pair<*const rt::c_void, CodeEventEntry>,
    LazySynthThreeWayComparatorVoidPtr,
>;

#[cfg(feature = "cctest")]
pub type LazySynthThreeWayComparatorCodeEventEntryVoidLess = __lazy_synth_three_way_comparator<
    MapValueCompareCodeEventEntryVoidLess,
    *const rt::c_void,
    pair<*const rt::c_void, CodeEventEntry>,
    utility::__lazy_synth_three_way_comparator<LessVoid, *const rt::c_void>,
>;

#[cfg(feature = "testing")]
pub type LazySynthThreeWayComparatorMockObjectStateVoidPtrLess = __lazy_synth_three_way_comparator<
    MapValueCompareMockObjectStateVoidPtrLess,
    *const rt::c_void,
    pair<*const rt::c_void, MockObjectState>,
    LazySynthThreeWayComparatorVoidPtr,
>;

#[cfg(feature = "testing")]
pub type LazySynthThreeWayComparatorMockObjectStateVoidLess = __lazy_synth_three_way_comparator<
    MapValueCompareMockObjectStateVoidLess,
    *const rt::c_void,
    pair<*const rt::c_void, MockObjectState>,
    utility::__lazy_synth_three_way_comparator<LessVoid, *const rt::c_void>,
>;

pub type LazySynthThreeWayComparatorU32F64 =
    __lazy_synth_three_way_comparator<MapValueCompareU32VoidF64, f64, pair<f64, u32>, LazySynthThreeWayComparatorF64>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorOsrScopeState = __lazy_synth_three_way_comparator<
    MapValueCompareOsrScopeStateVoid,
    i32,
    pair<i32, OsrScopeState>,
    LazySynthThreeWayComparatorI32Void,
>;

#[cfg(feature = "benchmarks")]
pub type LazySynthThreeWayComparatorPerFamilyRunReports = __lazy_synth_three_way_comparator<
    MapValueComparePerFamilyRunReportsVoid,
    i32,
    pair<i32, PerFamilyRunReports>,
    LazySynthThreeWayComparatorI32Void,
>;

#[cfg(feature = "testing")]
pub type LazySynthThreeWayComparatorDevToolsSession = __lazy_synth_three_way_comparator<
    MapValueCompareDevToolsSessionVoid,
    i32,
    PairI32ConstDevToolsSession,
    LazySynthThreeWayComparatorI32Void,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorStackSegment = __lazy_synth_three_way_comparator<
    MapValueCompareStackSegmentVoid,
    i32,
    pair<i32, StackSegment>,
    LazySynthThreeWayComparatorI32Void,
>;

pub type LazySynthThreeWayComparatorI32I32I32 =
    __lazy_synth_three_way_comparator<MapValueCompareI32I32, i32, pair<i32, i32>, LazySynthThreeWayComparatorI32I32>;

pub type LazySynthThreeWayComparatorI32I32Void = __lazy_synth_three_way_comparator<
    MapValueCompareI32VoidI32,
    i32,
    pair<i32, i32>,
    LazySynthThreeWayComparatorI32Void,
>;

pub type LazySynthThreeWayComparatorStringI32 = __lazy_synth_three_way_comparator<
    MapValueCompareStringVoidI32,
    i32,
    PairI32ConstString,
    LazySynthThreeWayComparatorI32Void,
>;

pub type LazySynthThreeWayComparatorI32UnorderedSet = __lazy_synth_three_way_comparator<
    MapValueCompareI32UnorderedSetVoid,
    i32,
    pair<i32, UnorderedSetI32EqualTo>,
    LazySynthThreeWayComparatorI32Void,
>;

#[cfg(feature = "testing")]
pub type LazySynthThreeWayComparatorContext = __lazy_synth_three_way_comparator<
    MapValueCompareContextVoid,
    i32,
    pair<i32, VectorContextGlobalAllocator>,
    LazySynthThreeWayComparatorI32Void,
>;

pub type LazySynthThreeWayComparatorU32I32 = __lazy_synth_three_way_comparator<
    MapValueCompareU32VoidI32,
    i32,
    pair<i32, u32>,
    LazySynthThreeWayComparatorI32Void,
>;

pub type LazySynthThreeWayComparatorUsizeI32 = __lazy_synth_three_way_comparator<
    MapValueCompareUsizeVoidI32,
    i32,
    pair<i32, usize>,
    LazySynthThreeWayComparatorI32Void,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorI32MoveOnlyType = __lazy_synth_three_way_comparator<
    MapValueCompareI32MoveOnlyTypeVoid,
    i32,
    PairI32ConstI32MoveOnlyType,
    LazySynthThreeWayComparatorI32Void,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorCaseClause = __lazy_synth_three_way_comparator<
    MapValueCompareCaseClauseVoid,
    i32,
    pair<i32, *mut CaseClause>,
    LazySynthThreeWayComparatorI32Void,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorScript = __lazy_synth_three_way_comparator<
    MapValueCompareScriptVoid,
    i32,
    PairI32ConstScript,
    LazySynthThreeWayComparatorI32Void,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorJumpInfo = __lazy_synth_three_way_comparator<
    MapValueCompareJumpInfoVoid,
    i32,
    pair<i32, JumpInfo>,
    LazySynthThreeWayComparatorI32Void,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorMutablePage = __lazy_synth_three_way_comparator<
    MapValueCompareMutablePageVoid,
    i32,
    pair<i32, *mut MutablePage>,
    LazySynthThreeWayComparatorI32Void,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI32ZoneMapPtr = __lazy_synth_three_way_comparator<
    MapValueCompareI32ZoneMapPtrVoid,
    i32,
    PairI32ConstI32ZoneMapPtr,
    LazySynthThreeWayComparatorI32Void,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorBasicBlock = __lazy_synth_three_way_comparator<
    MapValueCompareBasicBlockVoid,
    i32,
    pair<i32, *mut BasicBlock>,
    LazySynthThreeWayComparatorI32Void,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorBytecodeGraphBuilderEnvironment = __lazy_synth_three_way_comparator<
    MapValueCompareBytecodeGraphBuilderEnvironmentVoid,
    i32,
    pair<i32, *mut BytecodeGraphBuilderEnvironment>,
    LazySynthThreeWayComparatorI32Void,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorConstant = __lazy_synth_three_way_comparator<
    MapValueCompareConstantVoid,
    i32,
    pair<i32, Constant>,
    LazySynthThreeWayComparatorI32Void,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorInductionVariable = __lazy_synth_three_way_comparator<
    MapValueCompareInductionVariableVoid,
    i32,
    pair<i32, *mut InductionVariable>,
    LazySynthThreeWayComparatorI32Void,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNodePtrPersistentMapI32 = __lazy_synth_three_way_comparator<
    MapValueCompareNodePtrPersistentMapVoidI32,
    i32,
    PairI32ConstNode,
    LazySynthThreeWayComparatorI32Void,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorPhiMapValue = __lazy_synth_three_way_comparator<
    MapValueComparePhiMapValueVoid,
    i32,
    pair<i32, *mut PhiMapValue>,
    LazySynthThreeWayComparatorI32Void,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorBlock = __lazy_synth_three_way_comparator<
    MapValueCompareBlockVoid,
    i32,
    pair<i32, *mut Block>,
    LazySynthThreeWayComparatorI32Void,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorContextScopeInfo = __lazy_synth_three_way_comparator<
    MapValueCompareContextScopeInfoVoid,
    i32,
    pair<i32, ContextScopeInfo>,
    LazySynthThreeWayComparatorI32Void,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorInt32Constant = __lazy_synth_three_way_comparator<
    MapValueCompareInt32ConstantVoid,
    i32,
    pair<i32, *mut Int32Constant>,
    LazySynthThreeWayComparatorI32Void,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorSmiConstant = __lazy_synth_three_way_comparator<
    MapValueCompareSmiConstantVoid,
    i32,
    pair<i32, *mut SmiConstant>,
    LazySynthThreeWayComparatorI32Void,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorTaggedIndexConstant = __lazy_synth_three_way_comparator<
    MapValueCompareTaggedIndexConstantVoid,
    i32,
    pair<i32, *mut TaggedIndexConstant>,
    LazySynthThreeWayComparatorI32Void,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorPerContextData = __lazy_synth_three_way_comparator<
    MapValueComparePerContextDataVoid,
    i32,
    pair<i32, V8ConsoleMessageStoragePerContextData>,
    LazySynthThreeWayComparatorI32Void,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorV8InspectorSessionImpl = __lazy_synth_three_way_comparator<
    MapValueCompareV8InspectorSessionImplVoid,
    i32,
    pair<i32, *mut V8InspectorSessionImpl>,
    LazySynthThreeWayComparatorI32Void,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorProtocolPromiseHandler = __lazy_synth_three_way_comparator<
    MapValueCompareProtocolPromiseHandlerVoid,
    isize,
    pair<isize, UniquePtrProtocolPromiseHandler>,
    utility::LazySynthThreeWayComparatorIsize,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorIntPtrConstant = __lazy_synth_three_way_comparator<
    MapValueCompareIntPtrConstantVoid,
    isize,
    pair<isize, *mut IntPtrConstant>,
    utility::LazySynthThreeWayComparatorIsize,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorString16F64 = __lazy_synth_three_way_comparator<
    MapValueCompareString16VoidF64,
    pair<i32, String16>,
    PairI32PairConstF64,
    LazySynthThreeWayComparatorI32Pair,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorString16I32 = __lazy_synth_three_way_comparator<
    MapValueCompareString16VoidI32,
    pair<i32, String16>,
    PairI32PairConstI32String16,
    LazySynthThreeWayComparatorI32Pair,
>;

pub type LazySynthThreeWayComparatorIsize = __lazy_synth_three_way_comparator<
    MapValueCompareIsizeVoid,
    pair<isize, isize>,
    PairIsizePairConstI32,
    LazySynthThreeWayComparatorIsizePair,
>;

#[cfg(feature = "shell")]
pub type LazySynthThreeWayComparatorModuleTypeStringModule = __lazy_synth_three_way_comparator<
    MapValueCompareModuleTypeStringModule,
    PairStringBasicStringModuleType,
    PairStringPairConstModule,
    LazySynthThreeWayComparatorStringPairString,
>;

#[cfg(feature = "shell")]
pub type LazySynthThreeWayComparatorModuleTypeVoidModule = __lazy_synth_three_way_comparator<
    MapValueCompareModuleTypeVoidModule,
    PairStringBasicStringModuleType,
    PairStringPairConstModule,
    LazySynthThreeWayComparatorStringPairVoidModuleType,
>;

#[cfg(feature = "shell")]
pub type LazySynthThreeWayComparatorModuleTypeStringObject = __lazy_synth_three_way_comparator<
    MapValueCompareModuleTypeStringObject,
    PairStringBasicStringModuleType,
    PairStringPairConstObject,
    LazySynthThreeWayComparatorStringPairString,
>;

#[cfg(feature = "shell")]
pub type LazySynthThreeWayComparatorModuleTypeVoidObject = __lazy_synth_three_way_comparator<
    MapValueCompareModuleTypeVoidObject,
    PairStringBasicStringModuleType,
    PairStringPairConstObject,
    LazySynthThreeWayComparatorStringPairVoidModuleType,
>;

#[cfg(feature = "shell")]
pub type LazySynthThreeWayComparatorScriptType = __lazy_synth_three_way_comparator<
    MapValueCompareScriptTypeVoid,
    PairStringBasicStringScriptType,
    pair<PairStringBasicStringScriptType, UniquePtrCachedData>,
    LazySynthThreeWayComparatorStringPairVoidScriptType,
>;

pub type LazySynthThreeWayComparatorUsizeUsizePairMapValueCompareBool = __lazy_synth_three_way_comparator<
    MapValueCompareUsizeVoidUsizePair,
    pair<usize, usize>,
    PairUsizePairConstBool,
    LazySynthThreeWayComparatorUsizePair,
>;

pub type LazySynthThreeWayComparatorUsizeUsizePairMapValueCompareU32 = __lazy_synth_three_way_comparator<
    MapValueCompareUsizeVoidUsizePair_2,
    pair<usize, usize>,
    PairUsizePairConstU32,
    LazySynthThreeWayComparatorUsizePair,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorUsizeNodeBranchCondition = __lazy_synth_three_way_comparator<
    MapValueCompareUsizeVoidNode,
    pair<*mut Node, usize>,
    PairNodePtrPairConstBranchCondition,
    LazySynthThreeWayComparatorNodePtrPair,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorUsizeNodeNodeWithType = __lazy_synth_three_way_comparator<
    MapValueCompareUsizeVoidNode_2,
    pair<*mut Node, usize>,
    PairNodePtrPairConstNodeWithType,
    LazySynthThreeWayComparatorNodePtrPair,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorInstructionOperand = __lazy_synth_three_way_comparator<
    MapValueCompareInstructionOperand,
    pair<*mut ParallelMove, InstructionOperand>,
    PairParallelMovePtrPairConst,
    LazySynthThreeWayComparatorParallelMove,
>;

#[cfg(feature = "shell")]
pub type LazySynthThreeWayComparatorWorker = __lazy_synth_three_way_comparator<
    MapValueCompareWorkerVoid,
    shared_ptr<Worker>,
    PairWorkerSharedPtrConst,
    utility::LazySynthThreeWayComparatorWorker,
>;

#[cfg(feature = "cctest")]
pub type LazySynthThreeWayComparatorCcTest = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsCcTestVoid,
    *const i8,
    PairStringBasicStringConstCcTest,
    LazySynthThreeWayComparatorStrVoid,
>;

#[cfg(feature = "cctest")]
pub type LazySynthThreeWayComparatorI8CharTraitsCcTest = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsCcTestVoid,
    basic_string<i8>,
    PairStringBasicStringConstCcTest,
    LazySynthThreeWayComparatorStringBasicStringConst,
>;

#[cfg(feature = "benchmarks")]
pub type LazySynthThreeWayComparatorI8CharTraitsCounterStat = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsCounterStatVoid,
    basic_string<i8>,
    PairStringBasicStringConstCounterStat,
    LazySynthThreeWayComparatorStringBasicStringConst,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorI8CharTraitsValue = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsValueVoid,
    basic_string<i8>,
    PairStringBasicStringConstValue,
    LazySynthThreeWayComparatorStringBasicStringConst,
>;

#[cfg(feature = "benchmarks")]
pub type LazySynthThreeWayComparatorCounter = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsCounterVoid,
    [i8; 17],
    PairStringBasicStringConstCounter,
    LazySynthThreeWayComparatorI8Array_2,
>;

#[cfg(feature = "benchmarks")]
pub type LazySynthThreeWayComparatorI8CharTraitsCounter = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsCounterVoid,
    basic_string<i8>,
    PairStringBasicStringConstCounter,
    LazySynthThreeWayComparatorStringBasicStringConst,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorI8CharTraitsJsonObject = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsJsonObjectVoid,
    basic_string<i8>,
    PairStringBasicStringConstJsonObject,
    LazySynthThreeWayComparatorStringBasicStringConst,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorI8CharTraitsAggregateType = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsAggregateTypeVoid,
    basic_string<i8>,
    PairStringBasicStringConstAggregateType,
    LazySynthThreeWayComparatorStringBasicStringConst,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorI8CharTraitsClassTypeString = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsClassTypeString,
    basic_string<i8>,
    PairStringBasicStringConstClassType,
    LazySynthThreeWayComparatorStringBasicStringString,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorI8CharTraitsClassTypeVoid = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsClassTypeVoid,
    basic_string<i8>,
    PairStringBasicStringConstClassType,
    LazySynthThreeWayComparatorStringBasicStringConst,
>;

pub type LazySynthThreeWayComparatorI32Str = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsI32Void,
    *const i8,
    PairStringBasicStringConstI32,
    LazySynthThreeWayComparatorStrVoid,
>;

pub type LazySynthThreeWayComparatorI8CharTraitsI32 = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsI32Void,
    basic_string<i8>,
    PairStringBasicStringConstI32,
    LazySynthThreeWayComparatorStringBasicStringConst,
>;

#[cfg(feature = "redline")]
pub type LazySynthThreeWayComparatorI8CharTraitsSelectorRegistryEntry = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsSelectorRegistryEntryVoid,
    basic_string<i8>,
    PairStringBasicStringConstSelectorRegistryEntry,
    LazySynthThreeWayComparatorStringBasicStringConst,
>;

#[cfg(feature = "redline")]
pub type LazySynthThreeWayComparatorI8CharTraitsSelectorRegistryEntry_2 = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsSelectorRegistryEntryVoid_2,
    basic_string<i8>,
    PairStringBasicStringConstSelectorRegistryEntry_2,
    LazySynthThreeWayComparatorStringBasicStringConst,
>;

#[cfg(feature = "redline")]
pub type LazySynthThreeWayComparatorI8CharTraitsSelectorRegistryEntry_3 = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsSelectorRegistryEntryVoid_3,
    basic_string<i8>,
    PairStringBasicStringConstSelectorRegistryEntry_3,
    LazySynthThreeWayComparatorStringBasicStringConst,
>;

pub type LazySynthThreeWayComparatorI8CharTraitsStringMapUsize = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsStringMapUsize,
    basic_string<i8>,
    PairStringBasicStringConstStringMapUsize,
    LazySynthThreeWayComparatorStringBasicStringConst,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorI8CharTraitsStringMapSourcePosition = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsStringMapSourcePosition,
    basic_string<i8>,
    PairStringBasicStringConstStringMapSourcePosition,
    LazySynthThreeWayComparatorStringBasicStringConst,
>;

pub type LazySynthThreeWayComparatorI8CharTraitsUsizePair = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsUsizePairVoid,
    basic_string<i8>,
    PairStringBasicStringConstUsizePair,
    LazySynthThreeWayComparatorStringBasicStringConst,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorI8CharTraitsAnnotationParameter = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsAnnotationParameterVoid,
    basic_string<i8>,
    PairStringBasicStringConstAnnotationParameter,
    LazySynthThreeWayComparatorStringBasicStringConst,
>;

pub type LazySynthThreeWayComparatorStringString = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsStringBasicStringConst,
    [i8; 3],
    PairStringBasicStringConstStringBasicStringConst,
    LazySynthThreeWayComparatorI8Array_5,
>;

pub type LazySynthThreeWayComparatorI8CharTraitsStringBasicString = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsStringBasicStringConst,
    basic_string<i8>,
    PairStringBasicStringConstStringBasicStringConst,
    LazySynthThreeWayComparatorStringBasicStringConst,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI8CharTraitsCalendar = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsCalendarVoid,
    basic_string<i8>,
    PairStringBasicStringConstCalendar,
    LazySynthThreeWayComparatorStringBasicStringConst,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI8CharTraitsDateTimePatternGenerator = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsDateTimePatternGeneratorVoid,
    basic_string<i8>,
    PairStringBasicStringConstDateTimePatternGenerator,
    LazySynthThreeWayComparatorStringBasicStringConst,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI8CharTraitsSimpleDateFormat = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsSimpleDateFormatVoid,
    basic_string<i8>,
    PairStringBasicStringConstSimpleDateFormat,
    LazySynthThreeWayComparatorStringBasicStringConst,
>;

pub type LazySynthThreeWayComparatorI32VectorUniquePtr = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsI32VectorUniquePtrVoid,
    *const i8,
    PairStringBasicStringConstI32VectorUniquePtr,
    LazySynthThreeWayComparatorStrVoid,
>;

pub type LazySynthThreeWayComparatorI8CharTraitsI32VectorUniquePtr = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsI32VectorUniquePtrVoid,
    basic_string<i8>,
    PairStringBasicStringConstI32VectorUniquePtr,
    LazySynthThreeWayComparatorStringBasicStringConst,
>;

pub type LazySynthThreeWayComparatorI8CharTraitsSyncPointState = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsSyncPointState,
    basic_string<i8>,
    PairStringBasicStringConstSyncPointState,
    LazySynthThreeWayComparatorStringBasicStringConst,
>;

pub type LazySynthThreeWayComparatorI8CharTraitsVoidSyncPointState = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsSyncPointState,
    basic_string_view<i8, CharTraitsI8>,
    PairStringBasicStringConstSyncPointState,
    LazySynthThreeWayComparatorStringViewVoidString,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorI8CharTraitsGcHistogram = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsGcHistogramVoid,
    basic_string<i8>,
    PairStringBasicStringConstGcHistogram,
    LazySynthThreeWayComparatorStringBasicStringConst,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorI8CharTraitsExternMacro = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsExternMacroVoid,
    basic_string<i8>,
    PairStringBasicStringConstExternMacro,
    LazySynthThreeWayComparatorStringBasicStringConst,
>;

#[cfg(feature = "redline")]
pub type LazySynthThreeWayComparatorI8CharTraitsHit = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsHitVoid,
    basic_string<i8>,
    PairStringBasicStringConstHit,
    LazySynthThreeWayComparatorStringBasicStringConst,
>;

#[cfg(feature = "testing")]
pub type LazySynthThreeWayComparatorI8CharTraitsTypeParameterizedTestSuiteInfo = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsTypeParameterizedTestSuiteInfoVoid,
    basic_string<i8>,
    PairStringBasicStringConstTypeParameterizedTestSuiteInfo,
    LazySynthThreeWayComparatorStringBasicStringConst,
>;

pub type LazySynthThreeWayComparatorI8CharTraitsUsize = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsUsizeVoid,
    basic_string<i8>,
    PairStringBasicStringConstUsize,
    LazySynthThreeWayComparatorStringBasicStringConst,
>;

pub type LazySynthThreeWayComparatorI8CharTraitsExportSnapshot = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsExportSnapshotVoid,
    basic_string<i8>,
    PairStringBasicStringConstExportSnapshot,
    LazySynthThreeWayComparatorStringBasicStringConst,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorModule = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsModuleVoid,
    [i8; 9],
    PairStringBasicStringConstModule,
    LazySynthThreeWayComparatorI8Array_11,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorI8CharTraitsModule = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsModuleVoid,
    basic_string<i8>,
    PairStringBasicStringConstModule,
    LazySynthThreeWayComparatorStringBasicStringConst,
>;

pub type LazySynthThreeWayComparatorI8CharTraitsTimeTicks = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsTimeTicksVoid,
    basic_string<i8>,
    PairStringBasicStringConstTimeTicks,
    LazySynthThreeWayComparatorStringBasicStringConst,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI8CharTraitsOrderedStats = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsOrderedStatsVoid,
    basic_string<i8>,
    PairStringBasicStringConstOrderedStats,
    LazySynthThreeWayComparatorStringBasicStringConst,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI8CharTraitsPhaseStats = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsPhaseStatsVoid,
    basic_string<i8>,
    PairStringBasicStringConstPhaseStats,
    LazySynthThreeWayComparatorStringBasicStringConst,
>;

#[cfg(feature = "cctest")]
pub type LazySynthThreeWayComparatorI8CharTraitsSymbolInfo = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsSymbolInfoVoid,
    basic_string<i8>,
    PairStringBasicStringConstSymbolInfo,
    LazySynthThreeWayComparatorStringBasicStringConst,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorI8CharTraitsCapturedOperation = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsCapturedOperationVoid,
    basic_string<i8>,
    PairStringBasicStringConstCapturedOperation,
    LazySynthThreeWayComparatorStringBasicStringConst,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorI8CharTraitsBitFieldStructDeclaration = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsBitFieldStructDeclarationVoid,
    basic_string<i8>,
    PairStringBasicStringConstBitFieldStructDeclaration,
    LazySynthThreeWayComparatorStringBasicStringConst,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorI8CharTraitsLocalValue = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsLocalValueVoid,
    basic_string<i8>,
    PairStringBasicStringConstLocalValue,
    LazySynthThreeWayComparatorStringBasicStringConst,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorI8CharTraitsSourceId = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsSourceIdVoid,
    basic_string<i8>,
    PairStringBasicStringConstSourceId,
    LazySynthThreeWayComparatorStringBasicStringConst,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorI8CharTraitsSourcePosition = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsSourcePositionVoid,
    basic_string<i8>,
    PairStringBasicStringConstSourcePosition,
    LazySynthThreeWayComparatorStringBasicStringConst,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorI8CharTraitsSymbol = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsSymbolVoid,
    basic_string<i8>,
    PairStringBasicStringConstSymbol,
    LazySynthThreeWayComparatorStringBasicStringConst,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorI8CharTraitsVisitResult = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsVisitResultVoid,
    basic_string<i8>,
    PairStringBasicStringConstVisitResult,
    LazySynthThreeWayComparatorStringBasicStringConst,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorI8CharTraitsJsonValueString = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsJsonValueString,
    basic_string<i8>,
    PairStringBasicStringConstJsonValue,
    LazySynthThreeWayComparatorStringBasicStringString,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorJsonValue = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsJsonValueVoid,
    [i8; 10],
    PairStringBasicStringConstJsonValue,
    LazySynthThreeWayComparatorI8Array,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorJsonValue_2 = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsJsonValueVoid,
    [i8; 19],
    PairStringBasicStringConstJsonValue,
    LazySynthThreeWayComparatorI8Array_3,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorJsonValue_3 = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsJsonValueVoid,
    [i8; 23],
    PairStringBasicStringConstJsonValue,
    LazySynthThreeWayComparatorI8Array_4,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorJsonValue_4 = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsJsonValueVoid,
    [i8; 3],
    PairStringBasicStringConstJsonValue,
    LazySynthThreeWayComparatorI8Array_5,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorJsonValue_5 = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsJsonValueVoid,
    [i8; 4],
    PairStringBasicStringConstJsonValue,
    LazySynthThreeWayComparatorI8Array_6,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorJsonValue_6 = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsJsonValueVoid,
    [i8; 5],
    PairStringBasicStringConstJsonValue,
    LazySynthThreeWayComparatorI8Array_7,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorJsonValue_7 = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsJsonValueVoid,
    [i8; 6],
    PairStringBasicStringConstJsonValue,
    LazySynthThreeWayComparatorI8Array_8,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorJsonValue_8 = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsJsonValueVoid,
    [i8; 7],
    PairStringBasicStringConstJsonValue,
    LazySynthThreeWayComparatorI8Array_9,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorJsonValue_9 = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsJsonValueVoid,
    [i8; 8],
    PairStringBasicStringConstJsonValue,
    LazySynthThreeWayComparatorI8Array_10,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorJsonValue_10 = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsJsonValueVoid,
    [i8; 9],
    PairStringBasicStringConstJsonValue,
    LazySynthThreeWayComparatorI8Array_11,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorI8CharTraitsJsonValueVoid = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsJsonValueVoid,
    basic_string<i8>,
    PairStringBasicStringConstJsonValue,
    LazySynthThreeWayComparatorStringBasicStringConst,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorI8CharTraitsCanonicalTypeIndex = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsCanonicalTypeIndexVoid,
    basic_string<i8>,
    PairStringBasicStringConstCanonicalTypeIndex,
    LazySynthThreeWayComparatorStringBasicStringConst,
>;

pub type LazySynthThreeWayComparatorI8CharTraitsI8 = __lazy_synth_three_way_comparator<
    MapValueCompareI8CharTraitsVoid,
    basic_string_view<i8, CharTraitsI8>,
    PairStringViewBasicStringViewConstI32,
    LazySynthThreeWayComparatorStringViewVoidStringView,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI32SlotKind = __lazy_synth_three_way_comparator<
    MapValueCompareI32VoidSlotKind,
    TupleI32Void,
    pair<TupleI32Void, i32>,
    LazySynthThreeWayComparatorSlotKind,
>;

#[cfg(feature = "testing")]
pub type LazySynthThreeWayComparatorU16 = __lazy_synth_three_way_comparator<
    MapValueCompareU16Void,
    VectorU16Allocator,
    PairU16VectorConst,
    LazySynthThreeWayComparatorU16Vector,
>;

pub type LazySynthThreeWayComparatorU8 =
    __lazy_synth_three_way_comparator<MapValueCompareU8Void, u8, pair<u8, u8>, utility::LazySynthThreeWayComparatorU8>;

pub type LazySynthThreeWayComparatorBoolU32 = __lazy_synth_three_way_comparator<
    MapValueCompareBoolVoidU32,
    u32,
    pair<u32, bool>,
    LazySynthThreeWayComparatorU32Void,
>;

pub type LazySynthThreeWayComparatorI32U32 = __lazy_synth_three_way_comparator<
    MapValueCompareI32VoidU32,
    u32,
    pair<u32, i32>,
    LazySynthThreeWayComparatorU32Void,
>;

#[cfg(feature = "mksnapshot")]
pub type LazySynthThreeWayComparatorRootIndex = __lazy_synth_three_way_comparator<
    MapValueCompareRootIndexVoid,
    u32,
    pair<u32, ListRootIndex>,
    LazySynthThreeWayComparatorU32Void,
>;

pub type LazySynthThreeWayComparatorStringU32 = __lazy_synth_three_way_comparator<
    MapValueCompareStringVoidU32,
    u32,
    PairU32ConstString,
    LazySynthThreeWayComparatorU32Void,
>;

pub type LazySynthThreeWayComparatorU32PairVectorU8 = __lazy_synth_three_way_comparator<
    MapValueCompareU32PairVectorVoidU8,
    u32,
    pair<u32, VectorU32PairAllocatorU8>,
    LazySynthThreeWayComparatorU32Void,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorU32PairVectorCallTargetVector = __lazy_synth_three_way_comparator<
    MapValueCompareU32PairVectorVoidCallTargetVector,
    u32,
    pair<u32, VectorU32PairAllocatorCallTargetVector>,
    LazySynthThreeWayComparatorU32Void,
>;

pub type LazySynthThreeWayComparatorI8UniqueArrayVector = __lazy_synth_three_way_comparator<
    MapValueCompareI8UniqueArrayVectorVoid,
    u32,
    pair<u32, VectorI8UniqueArrayAllocator>,
    LazySynthThreeWayComparatorU32Void,
>;

pub type LazySynthThreeWayComparatorU32U32U32 =
    __lazy_synth_three_way_comparator<MapValueCompareU32U32, u32, pair<u32, u32>, LazySynthThreeWayComparatorU32U32>;

pub type LazySynthThreeWayComparatorU32U32Void = __lazy_synth_three_way_comparator<
    MapValueCompareU32VoidU32,
    u32,
    pair<u32, u32>,
    LazySynthThreeWayComparatorU32Void,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorInliningTree = __lazy_synth_three_way_comparator<
    MapValueCompareInliningTreeVoid,
    u32,
    PairU32ConstInliningTree,
    LazySynthThreeWayComparatorU32Void,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNodeObservation = __lazy_synth_three_way_comparator<
    MapValueCompareNodeObservationVoid,
    u32,
    pair<u32, *mut NodeObservation>,
    LazySynthThreeWayComparatorU32Void,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNodePtrPersistentMapU32 = __lazy_synth_three_way_comparator<
    MapValueCompareNodePtrPersistentMapVoidU32,
    u32,
    PairU32ConstNode,
    LazySynthThreeWayComparatorU32Void,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorUint32Constant = __lazy_synth_three_way_comparator<
    MapValueCompareUint32ConstantVoid,
    u32,
    pair<u32, *mut Uint32Constant>,
    LazySynthThreeWayComparatorU32Void,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorMovableLabel = __lazy_synth_three_way_comparator<
    MapValueCompareMovableLabelVoid,
    u32,
    pair<u32, MovableLabel>,
    LazySynthThreeWayComparatorU32Void,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNameMap = __lazy_synth_three_way_comparator<
    MapValueCompareNameMapVoid,
    u32,
    PairU32ConstNameMap,
    LazySynthThreeWayComparatorU32Void,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorCompilationPriority = __lazy_synth_three_way_comparator<
    MapValueCompareCompilationPriorityVoid,
    u32,
    pair<u32, CompilationPriority>,
    LazySynthThreeWayComparatorU32Void,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorWireBytesRef = __lazy_synth_three_way_comparator<
    MapValueCompareWireBytesRefVoid,
    u32,
    pair<u32, WireBytesRef>,
    LazySynthThreeWayComparatorU32Void,
>;

pub type LazySynthThreeWayComparatorBoolUsize = __lazy_synth_three_way_comparator<
    MapValueCompareBoolVoidUsize,
    usize,
    pair<usize, bool>,
    LazySynthThreeWayComparatorUsizeVoid,
>;

pub type LazySynthThreeWayComparatorI32Usize = __lazy_synth_three_way_comparator<
    MapValueCompareI32VoidUsize,
    usize,
    pair<usize, i32>,
    LazySynthThreeWayComparatorUsizeVoid,
>;

#[cfg(feature = "redline")]
pub type LazySynthThreeWayComparatorSignatureInfo = __lazy_synth_three_way_comparator<
    MapValueCompareSignatureInfoVoid,
    usize,
    pair<usize, SignatureInfo>,
    LazySynthThreeWayComparatorUsizeVoid,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorUsizePairUsize = __lazy_synth_three_way_comparator<
    MapValueCompareUsizePairUsize,
    usize,
    PairUsizeConstUsizePair,
    LazySynthThreeWayComparatorUsizeUsize,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorUsizePairVoid = __lazy_synth_three_way_comparator<
    MapValueCompareUsizePairVoid,
    usize,
    PairUsizeConstUsizePair,
    LazySynthThreeWayComparatorUsizeVoid,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorAllocationNode = __lazy_synth_three_way_comparator<
    MapValueCompareAllocationNodeVoid,
    usize,
    pair<usize, UniquePtrAllocationNode>,
    LazySynthThreeWayComparatorUsizeVoid,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorWasmCodeUniquePtrUsize = __lazy_synth_three_way_comparator<
    MapValueCompareWasmCodeUniquePtrUsize,
    usize,
    pair<usize, UniquePtrWasmCode>,
    LazySynthThreeWayComparatorUsizeUsize,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorWasmCodeUniquePtrVoid = __lazy_synth_three_way_comparator<
    MapValueCompareWasmCodeUniquePtrVoid,
    usize,
    pair<usize, UniquePtrWasmCode>,
    LazySynthThreeWayComparatorUsizeVoid,
>;

pub type LazySynthThreeWayComparatorUsizeVector = __lazy_synth_three_way_comparator<
    MapValueCompareUsizeVectorVoid,
    usize,
    pair<usize, VectorElementOfImplCorpusTypeAllocator>,
    LazySynthThreeWayComparatorUsizeVoid,
>;

pub type LazySynthThreeWayComparatorU32Usize = __lazy_synth_three_way_comparator<
    MapValueCompareU32VoidUsize,
    usize,
    pair<usize, u32>,
    LazySynthThreeWayComparatorUsizeVoid,
>;

pub type LazySynthThreeWayComparatorUsizeUsizeMapValueCompareUsize = __lazy_synth_three_way_comparator<
    MapValueCompareUsizeUsizeLess,
    usize,
    pair<usize, usize>,
    LazySynthThreeWayComparatorUsizeUsize,
>;

pub type LazySynthThreeWayComparatorUsizeUsizeMapValueCompareVoid = __lazy_synth_three_way_comparator<
    MapValueCompareUsizeVoidUsize,
    usize,
    pair<usize, usize>,
    LazySynthThreeWayComparatorUsizeVoid,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorUsizeMoveOnlyType = __lazy_synth_three_way_comparator<
    MapValueCompareUsizeMoveOnlyTypeVoid,
    usize,
    PairUsizeConstUsizeMoveOnlyType,
    LazySynthThreeWayComparatorUsizeVoid,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorRangeStackUsize = __lazy_synth_three_way_comparator<
    MapValueCompareRangeStackUsize,
    usize,
    pair<usize, RangeStack>,
    LazySynthThreeWayComparatorUsizeUsize,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorRangeStackVoid = __lazy_synth_three_way_comparator<
    MapValueCompareRangeStackVoid,
    usize,
    pair<usize, RangeStack>,
    LazySynthThreeWayComparatorUsizeVoid,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorCodeEntryMapInfo = __lazy_synth_three_way_comparator<
    MapValueCompareCodeEntryMapInfo,
    usize,
    pair<usize, CodeEntryMapInfo>,
    LazySynthThreeWayComparatorUsizeUsize,
>;

pub type LazySynthThreeWayComparatorJitAllocationUsize = __lazy_synth_three_way_comparator<
    MapValueCompareJitAllocationUsize,
    usize,
    pair<usize, JitAllocation>,
    LazySynthThreeWayComparatorUsizeUsize,
>;

pub type LazySynthThreeWayComparatorJitAllocationVoid = __lazy_synth_three_way_comparator<
    MapValueCompareJitAllocationVoid,
    usize,
    pair<usize, JitAllocation>,
    LazySynthThreeWayComparatorUsizeVoid,
>;

pub type LazySynthThreeWayComparatorJitPageUsize = __lazy_synth_three_way_comparator<
    MapValueCompareJitPageUsize,
    usize,
    pair<usize, *mut JitPage>,
    LazySynthThreeWayComparatorUsizeUsize,
>;

pub type LazySynthThreeWayComparatorJitPageVoid = __lazy_synth_three_way_comparator<
    MapValueCompareJitPageVoid,
    usize,
    pair<usize, *mut JitPage>,
    LazySynthThreeWayComparatorUsizeVoid,
>;

pub type LazySynthThreeWayComparatorWasmCodePointer = __lazy_synth_three_way_comparator<
    MapValueCompareWasmCodePointerVoid,
    usize,
    pair<usize, WasmCodePointer>,
    LazySynthThreeWayComparatorUsizeVoid,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorFloat64Constant = __lazy_synth_three_way_comparator<
    MapValueCompareFloat64ConstantVoid,
    usize,
    pair<usize, *mut Float64Constant>,
    LazySynthThreeWayComparatorUsizeVoid,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorHeapConstantUsize = __lazy_synth_three_way_comparator<
    MapValueCompareHeapConstantVoidUsize,
    usize,
    pair<usize, *mut HeapConstant>,
    LazySynthThreeWayComparatorUsizeVoid,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorHoleyFloat64Constant = __lazy_synth_three_way_comparator<
    MapValueCompareHoleyFloat64ConstantVoid,
    usize,
    pair<usize, *mut HoleyFloat64Constant>,
    LazySynthThreeWayComparatorUsizeVoid,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorWasmCodePtrUsize = __lazy_synth_three_way_comparator<
    MapValueCompareWasmCodePtrUsize,
    usize,
    pair<usize, *mut WasmCode>,
    LazySynthThreeWayComparatorUsizeUsize,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorWasmCodePtrVoid = __lazy_synth_three_way_comparator<
    MapValueCompareWasmCodePtrVoid,
    usize,
    pair<usize, *mut WasmCode>,
    LazySynthThreeWayComparatorUsizeVoid,
>;

#[cfg(feature = "shell")]
pub type LazySynthThreeWayComparatorFunction = __lazy_synth_three_way_comparator<
    MapValueCompareFunctionVoid,
    *mut Isolate,
    pair<*mut Isolate, PairFunction>,
    utility::__lazy_synth_three_way_comparator<LessVoid, *mut Isolate>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorDefaultForegroundTaskRunner = __lazy_synth_three_way_comparator<
    MapValueCompareDefaultForegroundTaskRunnerVoid,
    *mut Isolate,
    PairIsolatePtr,
    utility::__lazy_synth_three_way_comparator<LessVoid, *mut Isolate>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorWasmCompileControls = __lazy_synth_three_way_comparator<
    MapValueCompareWasmCompileControlsVoid,
    *mut Isolate,
    pair<*mut Isolate, WasmCompileControls>,
    utility::__lazy_synth_three_way_comparator<LessVoid, *mut Isolate>,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorI32UseCounterFeature = __lazy_synth_three_way_comparator<
    MapValueCompareI32VoidUseCounterFeature,
    UseCounterFeature,
    pair<UseCounterFeature, i32>,
    utility::__lazy_synth_three_way_comparator<LessVoid, UseCounterFeature>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorU32VectorConst = __lazy_synth_three_way_comparator<
    MapValueCompareU32VectorConst,
    ConstVector<u32>,
    PairU32VectorConst,
    LazySynthThreeWayComparatorU32Vector,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorHeadAndTailIsolate = __lazy_synth_three_way_comparator<
    MapValueCompareHeadAndTailVoidLessIsolate,
    *mut isolate::Isolate,
    pair<*mut isolate::Isolate, HeadAndTail>,
    utility::__lazy_synth_three_way_comparator<LessVoid, *mut isolate::Isolate>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI32Vector = __lazy_synth_three_way_comparator<
    MapValueCompareI32VectorVoid,
    *mut Label,
    pair<*mut Label, VectorI32Allocator>,
    utility::__lazy_synth_three_way_comparator<LessVoid, *mut Label>,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorI32MachineRepresentation = __lazy_synth_three_way_comparator<
    MapValueCompareI32VoidMachineRepresentation,
    MachineRepresentation,
    pair<MachineRepresentation, i32>,
    utility::__lazy_synth_three_way_comparator<LessVoid, MachineRepresentation>,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorAllocatedOperandVector = __lazy_synth_three_way_comparator<
    MapValueCompareAllocatedOperandVectorVoid,
    MachineRepresentation,
    pair<MachineRepresentation, VectorAllocatedOperand>,
    utility::__lazy_synth_three_way_comparator<LessVoid, MachineRepresentation>,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorConstantOperand = __lazy_synth_three_way_comparator<
    MapValueCompareConstantOperandVoid,
    MachineRepresentation,
    pair<MachineRepresentation, VectorConstantOperand>,
    utility::__lazy_synth_three_way_comparator<LessVoid, MachineRepresentation>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorRootConstant = __lazy_synth_three_way_comparator<
    MapValueCompareRootConstantVoid,
    RootIndex,
    pair<RootIndex, *mut RootConstant>,
    utility::__lazy_synth_three_way_comparator<LessVoid, RootIndex>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorSmi = __lazy_synth_three_way_comparator<
    MapValueCompareSmiVoid,
    TaggedSmi,
    pair<TaggedSmi, u32>,
    utility::__lazy_synth_three_way_comparator<LessVoid, TaggedSmi>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorUsizeZone = __lazy_synth_three_way_comparator<
    MapValueCompareUsizeVoidZone,
    *mut Zone,
    pair<*mut Zone, usize>,
    utility::__lazy_synth_three_way_comparator<LessVoid, *mut Zone>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorAstNodeSourceRangesZoneObjectPtr = __lazy_synth_three_way_comparator<
    MapValueCompareAstNodeSourceRangesVoid,
    *mut ZoneObject,
    pair<*mut ZoneObject, *mut AstNodeSourceRanges>,
    utility::__lazy_synth_three_way_comparator<LessVoid, *mut ZoneObject>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorMigrateMovesDummy = __lazy_synth_three_way_comparator<
    MapValueCompareMigrateMovesDummyVoid,
    MoveKey,
    pair<MoveKey, MigrateMovesDummy>,
    utility::__lazy_synth_three_way_comparator<LessVoid, MoveKey>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorUsizeMoveKey = __lazy_synth_three_way_comparator<
    MapValueCompareUsizeVoidMoveKey,
    MoveKey,
    pair<MoveKey, usize>,
    utility::__lazy_synth_three_way_comparator<LessVoid, MoveKey>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNodePtrBasicBlock = __lazy_synth_three_way_comparator<
    MapValueCompareNodePtrVoidBasicBlock,
    *mut BasicBlock,
    pair<*mut BasicBlock, *mut Node>,
    utility::__lazy_synth_three_way_comparator<LessVoid, *mut BasicBlock>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNodePtrVector = __lazy_synth_three_way_comparator<
    MapValueCompareNodePtrVector,
    *mut CodeAssemblerVariableImpl,
    pair<*mut CodeAssemblerVariableImpl, VectorNodePtrAllocator_2>,
    utility::__lazy_synth_three_way_comparator<ImplComparator, *mut CodeAssemblerVariableImpl>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNodePtrCodeAssemblerVariableImpl = __lazy_synth_three_way_comparator<
    MapValueCompareNodePtrImplComparator,
    *mut CodeAssemblerVariableImpl,
    pair<*mut CodeAssemblerVariableImpl, *mut Node>,
    utility::__lazy_synth_three_way_comparator<ImplComparator, *mut CodeAssemblerVariableImpl>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorHeapConstantHeapObjectRef = __lazy_synth_three_way_comparator<
    MapValueCompareHeapConstantVoidHeapObjectRef,
    HeapObjectRef,
    pair<HeapObjectRef, *mut HeapConstant>,
    utility::__lazy_synth_three_way_comparator<LessVoid, HeapObjectRef>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorTrustedConstant = __lazy_synth_three_way_comparator<
    MapValueCompareTrustedConstantVoid,
    HeapObjectRef,
    pair<HeapObjectRef, *mut TrustedConstant>,
    utility::__lazy_synth_three_way_comparator<LessVoid, HeapObjectRef>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorUsePosition = __lazy_synth_three_way_comparator<
    MapValueCompareUsePositionVoid,
    *mut InstructionOperand,
    pair<*mut InstructionOperand, *mut UsePosition>,
    utility::__lazy_synth_three_way_comparator<LessVoid, *mut InstructionOperand>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI32InstructionOperand = __lazy_synth_three_way_comparator<
    MapValueCompareI32OperandAsKeyLess,
    InstructionOperand,
    pair<InstructionOperand, i32>,
    utility::__lazy_synth_three_way_comparator<OperandAsKeyLess, InstructionOperand>,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorMachineRepresentation = __lazy_synth_three_way_comparator<
    MapValueCompareMachineRepresentation,
    InstructionOperand,
    pair<InstructionOperand, MachineRepresentation>,
    utility::__lazy_synth_three_way_comparator<CompareOperandModuloType, InstructionOperand>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorAssessment = __lazy_synth_three_way_comparator<
    MapValueCompareAssessment,
    InstructionOperand,
    pair<InstructionOperand, *mut Assessment>,
    utility::__lazy_synth_three_way_comparator<OperandAsKeyLess, InstructionOperand>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorMapRefZoneVector = __lazy_synth_three_way_comparator<
    MapValueCompareMapRefZoneVectorVoid,
    MapRef,
    PairMapRefConst,
    utility::__lazy_synth_three_way_comparator<LessVoid, MapRef>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorMapRefZoneCompactSet = __lazy_synth_three_way_comparator<
    MapValueCompareMapRefZoneCompactSetVoid,
    *mut Node,
    PairNodePtr,
    utility::__lazy_synth_three_way_comparator<LessVoid, *mut Node>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNodePtrZoneVector = __lazy_synth_three_way_comparator<
    MapValueCompareNodePtrZoneVectorVoid,
    *mut Node,
    PairNodePtrConst,
    utility::__lazy_synth_three_way_comparator<LessVoid, *mut Node>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorFieldInfo = __lazy_synth_three_way_comparator<
    MapValueCompareFieldInfoVoid,
    *mut Node,
    pair<*mut Node, CsaLoadEliminationFieldInfo>,
    utility::__lazy_synth_three_way_comparator<LessVoid, *mut Node>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorFieldInfo_2 = __lazy_synth_three_way_comparator<
    MapValueCompareFieldInfoVoid_2,
    *mut Node,
    pair<*mut Node, LoadEliminationFieldInfo>,
    utility::__lazy_synth_three_way_comparator<LessVoid, *mut Node>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNodePtrPersistentMapNode = __lazy_synth_three_way_comparator<
    MapValueCompareNodePtrPersistentMapVoidNode,
    *mut Node,
    PairNodePtrFieldInfo,
    utility::__lazy_synth_three_way_comparator<LessVoid, *mut Node>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorFieldOrElementValue = __lazy_synth_three_way_comparator<
    MapValueCompareFieldOrElementValueVoid,
    *mut Node,
    pair<*mut Node, FieldOrElementValue>,
    utility::__lazy_synth_three_way_comparator<LessVoid, *mut Node>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorBlockAssessments = __lazy_synth_three_way_comparator<
    MapValueCompareBlockAssessmentsVoid,
    RpoNumber,
    pair<RpoNumber, *mut BlockAssessments>,
    utility::__lazy_synth_three_way_comparator<LessVoid, RpoNumber>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorDelayedAssessments = __lazy_synth_three_way_comparator<
    MapValueCompareDelayedAssessmentsVoid,
    RpoNumber,
    pair<RpoNumber, *mut DelayedAssessments>,
    utility::__lazy_synth_three_way_comparator<LessVoid, RpoNumber>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorChooseOneOfTwoPredecessorStatesDummy = __lazy_synth_three_way_comparator<
    MapValueCompareChooseOneOfTwoPredecessorStatesDummyVoid,
    *mut TopLevelLiveRange,
    pair<*mut TopLevelLiveRange, ChooseOneOfTwoPredecessorStatesDummy>,
    utility::__lazy_synth_three_way_comparator<LessVoid, *mut TopLevelLiveRange>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorComputeStateFromManyPredecessorsVote = __lazy_synth_three_way_comparator<
    MapValueCompareComputeStateFromManyPredecessorsVote,
    *mut TopLevelLiveRange,
    pair<*mut TopLevelLiveRange, ComputeStateFromManyPredecessorsVote>,
    utility::__lazy_synth_three_way_comparator<TopLevelLiveRangeComparator, *mut TopLevelLiveRange>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI32TopLevelLiveRange = __lazy_synth_three_way_comparator<
    MapValueCompareI32VoidTopLevelLiveRange,
    *mut TopLevelLiveRange,
    pair<*mut TopLevelLiveRange, i32>,
    utility::__lazy_synth_three_way_comparator<LessVoid, *mut TopLevelLiveRange>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorAllocatedOperandPtr = __lazy_synth_three_way_comparator<
    MapValueCompareAllocatedOperandPtrVoid,
    *mut TopLevelLiveRange,
    pair<*mut TopLevelLiveRange, *mut AllocatedOperand>,
    utility::__lazy_synth_three_way_comparator<LessVoid, *mut TopLevelLiveRange>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNodePtrVariable = __lazy_synth_three_way_comparator<
    MapValueCompareNodePtrVoidVariable,
    Variable,
    pair<Variable, *mut Node>,
    utility::__lazy_synth_three_way_comparator<LessVoid, Variable>,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorInterpreterStateKey = __lazy_synth_three_way_comparator<
    MapValueCompareInterpreterStateKeyVoid,
    InterpreterStateKey,
    pair<InterpreterStateKey, InterpreterStateKey>,
    utility::__lazy_synth_three_way_comparator<LessVoid, InterpreterStateKey>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorUsizeOpIndexOpIndex = __lazy_synth_three_way_comparator<
    MapValueCompareUsizeOpIndex,
    OpIndex,
    pair<OpIndex, usize>,
    utility::LazySynthThreeWayComparatorOpIndex,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorUsizeOpIndexVoid = __lazy_synth_three_way_comparator<
    MapValueCompareUsizeVoidOpIndex,
    OpIndex,
    pair<OpIndex, usize>,
    utility::__lazy_synth_three_way_comparator<LessVoid, OpIndex>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorOpIndexMapSmallMap = __lazy_synth_three_way_comparator<
    MapValueCompareOpIndexMapSmallMapVoid,
    OpIndex,
    pair<OpIndex, SmallMapOpIndex>,
    utility::__lazy_synth_three_way_comparator<LessVoid, OpIndex>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorOpIndex = __lazy_synth_three_way_comparator<
    MapValueCompareOpIndexVoid,
    OpIndex,
    pair<OpIndex, OpIndex>,
    utility::__lazy_synth_three_way_comparator<LessVoid, OpIndex>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorInlinedAllocation = __lazy_synth_three_way_comparator<
    MapValueCompareInlinedAllocationVoid,
    *mut InlinedAllocation,
    PairInlinedAllocationPtrConst,
    utility::__lazy_synth_three_way_comparator<LessVoid, *mut InlinedAllocation>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorBoundsCheckInfo = __lazy_synth_three_way_comparator<
    MapValueCompareBoundsCheckInfoVoid,
    *mut ValueNode,
    pair<*mut ValueNode, BoundsCheckInfo>,
    utility::__lazy_synth_three_way_comparator<LessVoid, *mut ValueNode>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNodeUse = __lazy_synth_three_way_comparator<
    MapValueCompareNodeUseVoid,
    *mut ValueNode,
    pair<*mut ValueNode, LiveRangeAndNextUseProcessorNodeUse>,
    utility::__lazy_synth_three_way_comparator<LessVoid, *mut ValueNode>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorRange = __lazy_synth_three_way_comparator<
    MapValueCompareRangeVoid,
    *mut ValueNode,
    pair<*mut ValueNode, Range>,
    utility::__lazy_synth_three_way_comparator<LessVoid, *mut ValueNode>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI32ZoneListPtr = __lazy_synth_three_way_comparator<
    MapValueCompareI32ZoneListPtr,
    *mut Capture,
    PairCapturePtrConst,
    LazySynthThreeWayComparatorCapture,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI32ZoneListPtr_2 = __lazy_synth_three_way_comparator<
    MapValueCompareI32ZoneListPtr_2,
    *mut Capture,
    PairCapturePtrConst,
    LazySynthThreeWayComparatorCapture_2,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI32ZoneListPtr_3 = __lazy_synth_three_way_comparator<
    MapValueCompareI32ZoneListPtr_3,
    *mut Capture,
    PairCapturePtrConst,
    LazySynthThreeWayComparatorCapture_3,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorI32ZoneListPtr_4 = __lazy_synth_three_way_comparator<
    MapValueCompareI32ZoneListPtr_4,
    *mut Capture,
    PairCapturePtrConst,
    LazySynthThreeWayComparatorCapture_4,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorInstanceTypeTree = __lazy_synth_three_way_comparator<
    MapValueCompareInstanceTypeTreeInstanceTypeTree,
    *mut InstanceTypeTree,
    pair<*mut InstanceTypeTree, UniquePtrInstanceTypeTree>,
    utility::__lazy_synth_three_way_comparator<CompareUnconstrainedTypes, *mut InstanceTypeTree>,
>;

pub type LazySynthThreeWayComparatorStringDefinitionLocation = __lazy_synth_three_way_comparator<
    MapValueCompareStringVoidDefinitionLocation,
    DefinitionLocation,
    PairDefinitionLocationConst,
    utility::__lazy_synth_three_way_comparator<LessVoid, DefinitionLocation>,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorSourceId = __lazy_synth_three_way_comparator<
    MapValueCompareSourceIdVoid,
    SourceId,
    pair<SourceId, SetSourceId>,
    utility::__lazy_synth_three_way_comparator<LessVoid, SourceId>,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorSourcePosition = __lazy_synth_three_way_comparator<
    MapValueCompareSourcePositionVoid,
    SourceId,
    pair<SourceId, VectorSourcePositionPairAllocator>,
    utility::__lazy_synth_three_way_comparator<LessVoid, SourceId>,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorDeclarable = __lazy_synth_three_way_comparator<
    MapValueCompareDeclarableVoid,
    SourceId,
    pair<SourceId, VectorDeclarablePtrAllocator>,
    utility::__lazy_synth_three_way_comparator<LessVoid, SourceId>,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorPerFileStreams = __lazy_synth_three_way_comparator<
    MapValueComparePerFileStreamsVoid,
    SourceId,
    pair<SourceId, PerFileStreams>,
    utility::__lazy_synth_three_way_comparator<LessVoid, SourceId>,
>;

#[cfg(feature = "torque_base")]
pub type LazySynthThreeWayComparatorPublishDiagnosticsNotification = __lazy_synth_three_way_comparator<
    MapValueComparePublishDiagnosticsNotificationVoid,
    SourceId,
    PairSourceId,
    utility::__lazy_synth_three_way_comparator<LessVoid, SourceId>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNativeModuleNativeModuleCacheKey = __lazy_synth_three_way_comparator<
    MapValueCompareNativeModuleNativeModuleCacheKey,
    NativeModuleCacheKey,
    pair<NativeModuleCacheKey, OptionalNativeModule>,
    LazySynthThreeWayComparatorNativeModuleCacheKey,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorNativeModuleVoid = __lazy_synth_three_way_comparator<
    MapValueCompareNativeModuleVoid,
    NativeModuleCacheKey,
    pair<NativeModuleCacheKey, OptionalNativeModule>,
    utility::__lazy_synth_three_way_comparator<LessVoid, NativeModuleCacheKey>,
>;

#[cfg(feature = "testing")]
pub type LazySynthThreeWayComparatorI32Map = __lazy_synth_three_way_comparator<
    MapValueCompareI32MapVoid,
    WasmOpcode,
    pair<WasmOpcode, MapU32I32PairAllocator>,
    utility::__lazy_synth_three_way_comparator<LessVoid, WasmOpcode>,
>;

#[cfg(feature = "unittests")]
pub type LazySynthThreeWayComparatorI8ArrayConst = __lazy_synth_three_way_comparator<
    MapValueCompareI8ArrayConstVoid,
    ShuffleKey,
    PairShuffleKey,
    utility::__lazy_synth_three_way_comparator<LessVoid, ShuffleKey>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorDisassemblyCollectorImpl = __lazy_synth_three_way_comparator<
    MapValueCompareDisassemblyCollectorImplVoid,
    String16,
    pair<String16, UniquePtrDisassemblyCollectorImpl>,
    utility::__lazy_synth_three_way_comparator<LessVoid, String16>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorLocation = __lazy_synth_three_way_comparator<
    MapValueCompareLocationVoid,
    String16,
    pair<String16, UniquePtrLocation>,
    utility::__lazy_synth_three_way_comparator<LessVoid, String16>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorBreakpointInfo = __lazy_synth_three_way_comparator<
    MapValueCompareBreakpointInfoVoid,
    String16,
    pair<String16, BreakpointInfo>,
    utility::__lazy_synth_three_way_comparator<LessVoid, String16>,
>;

#[cfg(feature = "v8")]
pub type LazySynthThreeWayComparatorHeadAndTailVoid = __lazy_synth_three_way_comparator<
    MapValueCompareHeadAndTailVoidLessVoid,
    *mut rt::c_void,
    pair<*mut rt::c_void, HeadAndTail>,
    utility::__lazy_synth_three_way_comparator<LessVoid, *mut rt::c_void>,
>;

impl<_LHS: Copy, T: Copy, U: Copy>
    __lazy_synth_three_way_comparator<
        __map_value_compare<_LHS, pair<_LHS, T>, U>,
        _LHS,
        pair<_LHS, T>,
        utility::__lazy_synth_three_way_comparator<U, _LHS>,
    >
{
    #[inline]
    pub unsafe fn new_2(__comp: *const __map_value_compare<_LHS, pair<_LHS, T>, U>) -> Self {
        Self {
            __comp: utility::__lazy_synth_three_way_comparator::<U, _LHS>::new(__map_value_compare::<
                _LHS,
                pair<_LHS, T>,
                U,
            >::key_comp(__comp)),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn call_2(
        this: *const Self,
        __lhs: *const _LHS,
        __rhs: *const pair<_LHS, T>,
    ) -> __lazy_compare_result<U, _LHS> {
        utility::__lazy_synth_three_way_comparator::<U, _LHS>::call(
            &raw const (*this).__comp,
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy, _LHS: Copy>
    __lazy_synth_three_way_comparator<
        __map_value_compare<T, pair<T, U>, V>,
        _LHS,
        pair<T, U>,
        LazySynthThreeWayComparatorLess<V, _LHS, T>,
    >
{
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare<T, pair<T, U>, V>) -> Self {
        Self {
            __comp: LazySynthThreeWayComparatorLess::<V, _LHS, T>::new(
                *__map_value_compare::<T, pair<T, U>, V>::key_comp(__comp),
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn call_3<W: Copy>(this: *const Self, __lhs: W, __rhs: *const pair<T, U>) -> __eager_compare_result
    where
        __default_three_way_comparator_2<_LHS, T>: utility::Call<W, *const T>,
    {
        LazySynthThreeWayComparatorLess::<V, _LHS, T>::call::<W, *const T, __default_three_way_comparator_2<_LHS, T>>(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl<_LHS: Copy, T: Copy, U: Copy>
    __lazy_synth_three_way_comparator<
        __map_value_compare<_LHS, pair<_LHS, T>, U>,
        _LHS,
        pair<_LHS, T>,
        LazySynthThreeWayComparatorLess<U, _LHS, _LHS>,
    >
{
    #[inline]
    pub unsafe fn call(this: *const Self, __lhs: _LHS, __rhs: pair<_LHS, T>) -> __eager_compare_result
    where
        __default_three_way_comparator<_LHS>: utility::Call<_LHS, _LHS>,
    {
        LazySynthThreeWayComparatorLess::<U, _LHS, _LHS>::call::<_LHS, _LHS, __default_three_way_comparator<_LHS>>(
            __lhs,
            __rhs.first,
        )
    }

    #[inline]
    pub unsafe fn call_4(this: *const Self, __lhs: _LHS, __rhs: *const pair<_LHS, T>) -> __eager_compare_result
    where
        __default_three_way_comparator<_LHS>: utility::Call<_LHS, _LHS>,
    {
        LazySynthThreeWayComparatorLess::<U, _LHS, _LHS>::call::<_LHS, _LHS, __default_three_way_comparator<_LHS>>(
            __lhs,
            (*__rhs).first,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    __lazy_synth_three_way_comparator<
        __map_value_compare<pair<T, U>, pair<pair<T, U>, V>, W>,
        pair<T, U>,
        pair<pair<T, U>, V>,
        LazySynthThreeWayComparatorLess<W, pair<T, U>, pair<T, U>>,
    >
{
    #[inline]
    pub unsafe fn call_pair<X: Copy>(
        this: *const Self,
        __lhs: *const pair<T, U>,
        __rhs: *const pair<pair<T, U>, V>,
    ) -> __eager_compare_result
    where
        *const pair<T, U>: Cmp<X, T, U>,
        X: Lt + Gt,
    {
        LazySynthThreeWayComparatorLess::<W, pair<T, U>, pair<T, U>>::call_2::<*const pair<T, U>, X, T, U>(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy>
    __lazy_synth_three_way_comparator<
        __map_value_compare<pair<T, U>, pair<pair<T, U>, V>, LessVoid>,
        pair<T, U>,
        pair<pair<T, U>, V>,
        LazySynthThreeWayComparatorLess<LessVoid, pair<T, U>, pair<T, U>>,
    >
{
    #[inline]
    pub unsafe fn call_pair_2(
        this: *const Self,
        __lhs: pair<T, U>,
        __rhs: *const pair<pair<T, U>, V>,
    ) -> __eager_compare_result
    where
        Closure: compare::Call<T> + compare::Call<U>,
    {
        LazySynthThreeWayComparatorLess::<LessVoid, pair<T, U>, pair<T, U>>::call_2::<pair<T, U>, strong_ordering, T, U>(
            __lhs,
            (*__rhs).first,
        )
    }
}

impl<_LHS: Copy, T: Copy>
    __lazy_synth_three_way_comparator<
        __map_value_compare<_LHS, pair<_LHS, T>, LessVoid>,
        _LHS,
        pair<_LHS, T>,
        LazySynthThreeWayComparatorLess<LessVoid, _LHS, _LHS>,
    >
{
    #[inline]
    pub unsafe fn call_5<U: Copy, V: Copy>(
        this: *const Self,
        __lhs: _LHS,
        __rhs: *const pair<_LHS, T>,
    ) -> __eager_compare_result
    where
        _LHS: memory::Cmp<U, V>,
    {
        LazySynthThreeWayComparatorLess::<LessVoid, _LHS, _LHS>::call_3::<_LHS, U, V>(__lhs, (*__rhs).first)
    }
}

impl<T: Copy, U: Copy>
    __lazy_synth_three_way_comparator<
        __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, U>,
        basic_string<i8>,
        pair<basic_string<i8>, T>,
        LazySynthThreeWayComparatorLess<U, basic_string<i8>, basic_string<i8>>,
    >
{
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn call_string(
        this: *const Self,
        __lhs: *const basic_string<i8>,
        __rhs: *const pair<basic_string<i8>, T>,
    ) -> __eager_compare_result {
        LazySynthThreeWayComparatorLess::<U, basic_string<i8>, basic_string<i8>>::call_string(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

#[cfg(feature = "torque_base")]
impl<const N: usize>
    __lazy_synth_three_way_comparator<
        MapValueCompareI8CharTraitsJsonValueVoid,
        [i8; N],
        PairStringBasicStringConstJsonValue,
        LazySynthThreeWayComparatorLess<LessVoid, [i8; N], basic_string<i8>>,
    >
{
    #[inline]
    pub unsafe fn call_i8(
        this: *const Self,
        __lhs: *const [i8; N],
        __rhs: *const PairStringBasicStringConstJsonValue,
    ) -> __eager_compare_result {
        LazySynthThreeWayComparatorLess::<LessVoid, [i8; N], basic_string<i8>>::call_i8(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl<_LHS: Copy, T: Copy, U: Copy> utility::New<__map_value_compare<_LHS, pair<_LHS, T>, U>>
    for __lazy_synth_three_way_comparator<
        __map_value_compare<_LHS, pair<_LHS, T>, U>,
        _LHS,
        pair<_LHS, T>,
        utility::__lazy_synth_three_way_comparator<U, _LHS>,
    >
{
    #[inline(always)]
    unsafe fn new(__comp: *const __map_value_compare<_LHS, pair<_LHS, T>, U>) -> Self {
        __lazy_synth_three_way_comparator::<
            __map_value_compare<_LHS, pair<_LHS, T>, U>,
            _LHS,
            pair<_LHS, T>,
            utility::__lazy_synth_three_way_comparator<U, _LHS>,
        >::new_2(__comp)
    }
}

impl<T: Copy, U: Copy, V: Copy, _LHS: Copy> New<T, U, V>
    for __lazy_synth_three_way_comparator<
        __map_value_compare<T, pair<T, U>, V>,
        _LHS,
        pair<T, U>,
        LazySynthThreeWayComparatorLess<V, _LHS, T>,
    >
{
    #[inline(always)]
    unsafe fn new(__comp: *const __map_value_compare<T, pair<T, U>, V>) -> Self {
        __lazy_synth_three_way_comparator::<
            __map_value_compare<T, pair<T, U>, V>,
            _LHS,
            pair<T, U>,
            LazySynthThreeWayComparatorLess<V, _LHS, T>,
        >::new(__comp)
    }
}

impl<_LHS: Copy, T: Copy, U: Copy> utility::Call_2<_LHS, pair<_LHS, T>, U, _LHS>
    for __lazy_synth_three_way_comparator<
        __map_value_compare<_LHS, pair<_LHS, T>, U>,
        _LHS,
        pair<_LHS, T>,
        utility::__lazy_synth_three_way_comparator<U, _LHS>,
    >
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        __lhs: *const _LHS,
        __rhs: *const pair<_LHS, T>,
    ) -> __lazy_compare_result<U, _LHS> {
        __lazy_synth_three_way_comparator::<
            __map_value_compare<_LHS, pair<_LHS, T>, U>,
            _LHS,
            pair<_LHS, T>,
            utility::__lazy_synth_three_way_comparator<U, _LHS>,
        >::call_2(this, __lhs, __rhs)
    }
}

impl<W: Copy, T: Copy, U: Copy, V: Copy, _LHS: Copy> Call<W, T, U>
    for __lazy_synth_three_way_comparator<
        __map_value_compare<T, pair<T, U>, V>,
        _LHS,
        pair<T, U>,
        LazySynthThreeWayComparatorLess<V, _LHS, T>,
    >
where
    __default_three_way_comparator_2<_LHS, T>: utility::Call<W, *const T>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __lhs: W, __rhs: *const pair<T, U>) -> __eager_compare_result {
        __lazy_synth_three_way_comparator::<
            __map_value_compare<T, pair<T, U>, V>,
            _LHS,
            pair<T, U>,
            LazySynthThreeWayComparatorLess<V, _LHS, T>,
        >::call_3::<W>(this, __lhs, __rhs)
    }
}

impl<_LHS: Copy, T: Copy, U: Copy> Call_2<_LHS, _LHS, T>
    for __lazy_synth_three_way_comparator<
        __map_value_compare<_LHS, pair<_LHS, T>, U>,
        _LHS,
        pair<_LHS, T>,
        LazySynthThreeWayComparatorLess<U, _LHS, _LHS>,
    >
where
    __default_three_way_comparator<_LHS>: utility::Call<_LHS, _LHS>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __lhs: _LHS, __rhs: pair<_LHS, T>) -> __eager_compare_result {
        __lazy_synth_three_way_comparator::<
            __map_value_compare<_LHS, pair<_LHS, T>, U>,
            _LHS,
            pair<_LHS, T>,
            LazySynthThreeWayComparatorLess<U, _LHS, _LHS>,
        >::call(this, __lhs, __rhs)
    }
}

#[inline]
pub unsafe fn swap<_Key: Copy, T: Copy>(
    __x: *mut __map_value_compare<_Key, pair<_Key, T>, less<_Key>>,
    __y: *mut __map_value_compare<_Key, pair<_Key, T>, less<_Key>>,
) {
    __map_value_compare::<_Key, pair<_Key, T>, less<_Key>>::swap(__x, __y);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator<_TreeIterator> {
    pub __i: _TreeIterator,
}

impl<T: Copy, U: Copy, V: Copy> __map_iterator<__tree_iterator<__value_type<T, U>, *mut V>> {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i: __tree_iterator::<__value_type<T, U>, *mut V>::new() } }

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
        __tree_iterator::<__value_type<T, U>, *mut V>::inc(&raw mut (*this).__i);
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
        __tree_iterator::<__value_type<T, U>, *mut V>::dec(&raw mut (*this).__i);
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
    tree::eq::<__value_type<T, U>, V>(__x.__i, __y.__i)
}

#[inline]
pub unsafe fn ne<T: Copy, U: Copy, V: Copy>(
    __x: __map_iterator<__tree_iterator<__value_type<T, U>, *mut V>>,
    __y: __map_iterator<__tree_iterator<__value_type<T, U>, *mut V>>,
) -> bool {
    tree::ne::<__value_type<T, U>, V>(__x.__i, __y.__i)
}

pub trait New_2: Sized {
    unsafe fn new() -> Self;
}

impl<T: Copy, U: Copy, V: Copy> New_2 for __map_iterator<__tree_iterator<__value_type<T, U>, *mut V>> {
    #[inline(always)]
    unsafe fn new() -> Self { __map_iterator::<__tree_iterator<__value_type<T, U>, *mut V>>::new() }
}

impl<T: Copy, U: Copy, V: Copy> hash_table::New<__tree_iterator<__value_type<T, U>, *mut V>>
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

pub trait Arrow<T>: Sized {
    unsafe fn arrow(this: *const Self) -> T;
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

impl<T: Copy, U: Copy, V: Copy> Inc for __map_iterator<__tree_iterator<__value_type<T, U>, *mut V>> {
    #[inline(always)]
    unsafe fn inc(this: *mut Self) -> *mut Self {
        __map_iterator::<__tree_iterator<__value_type<T, U>, *mut V>>::inc(this)
    }
}

impl Dec for __map_iterator<TreeIteratorI32I32ValueType> {
    #[inline(always)]
    unsafe fn dec(this: *mut Self) -> *mut Self { __map_iterator::<TreeIteratorI32I32ValueType>::dec(this) }
}

impl Dec for __map_iterator<TreeIteratorU32U32> {
    #[inline(always)]
    unsafe fn dec(this: *mut Self) -> *mut Self { __map_iterator::<TreeIteratorU32U32>::dec(this) }
}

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
impl Dec for __map_iterator<TreeIteratorSymbolString> {
    #[inline(always)]
    unsafe fn dec(this: *mut Self) -> *mut Self { __map_iterator::<TreeIteratorSymbolString>::dec_string(this) }
}

impl<T: Copy, U: Copy, V: Copy> Ne<__tree_iterator<__value_type<T, U>, *mut V>>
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

impl<T: Copy, U: Copy, V: Copy> __map_const_iterator<__tree_const_iterator<__value_type<T, U>, *mut V>> {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i: __tree_const_iterator::<__value_type<T, U>, *mut V>::new() } }

    #[inline]
    pub unsafe fn from___value_type(__i: __tree_const_iterator<__value_type<T, U>, *mut V>) -> Self { Self { __i } }

    #[inline]
    pub unsafe fn from___value_type_tree_iterator(
        __i: __map_iterator<__tree_iterator<__value_type<T, U>, *mut V>>,
    ) -> Self {
        Self { __i: __tree_const_iterator::<__value_type<T, U>, *mut V>::from___tree_iterator(__i.__i) }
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
        __tree_const_iterator::<__value_type<T, U>, *mut V>::inc(&raw mut (*this).__i);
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
        __tree_const_iterator::<__value_type<T, U>, *mut V>::dec(&raw mut (*this).__i);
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
    tree::eq_tree_const_iterator::<__value_type<T, U>, V>(__x.__i, __y.__i)
}

#[inline]
pub unsafe fn ne_tree_const_iterator<T: Copy, U: Copy, V: Copy>(
    __x: __map_const_iterator<__tree_const_iterator<__value_type<T, U>, *mut V>>,
    __y: __map_const_iterator<__tree_const_iterator<__value_type<T, U>, *mut V>>,
) -> bool {
    tree::ne_tree_const_iterator::<__value_type<T, U>, V>(__x.__i, __y.__i)
}

impl<T: Copy, U: Copy, V: Copy> scope::New for __map_const_iterator<__tree_const_iterator<__value_type<T, U>, *mut V>> {
    #[inline(always)]
    unsafe fn new() -> Self { __map_const_iterator::<__tree_const_iterator<__value_type<T, U>, *mut V>>::new() }
}

impl<T: Copy, U: Copy, V: Copy> hash_table::New<__tree_const_iterator<__value_type<T, U>, *mut V>>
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

impl<T: Copy, U: Copy, V: Copy> segmented_table::Inc
    for __map_const_iterator<__tree_const_iterator<__value_type<T, U>, *mut V>>
{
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

impl<T: Copy, U: Copy, V: Copy> Eq<__tree_const_iterator<__value_type<T, U>, *mut V>>
    for __map_const_iterator<__tree_const_iterator<__value_type<T, U>, *mut V>>
{
    #[inline(always)]
    unsafe fn eq(__x: Self, __y: Self) -> bool { eq_tree_const_iterator::<T, U, V>(__x, __y) }
}

impl<T: Copy, U: Copy, V: Copy> Ne<__tree_const_iterator<__value_type<T, U>, *mut V>>
    for __map_const_iterator<__tree_const_iterator<__value_type<T, U>, *mut V>>
{
    #[inline(always)]
    unsafe fn ne(__x: Self, __y: Self) -> bool { ne_tree_const_iterator::<T, U, V>(__x, __y) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map<_Key, _Tp, _Compare, _Allocator> {
    pub __tree: __tree<__value_type<_Key, _Tp>, __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>, _Allocator>,
    pub _of: std::marker::PhantomData<(_Key, _Tp, _Compare, _Allocator)>,
}

#[cfg(feature = "benchmarks")]
pub type MapObjectTemplate = map<
    *mut WrapperTypeInfo,
    Global<ObjectTemplate>,
    less<*mut WrapperTypeInfo>,
    allocator<PairWrapperTypeInfoPtrConst>,
>;

#[cfg(feature = "torque_base")]
pub type MapSymbolFn = map<
    Option<unsafe fn(*mut *const i8) -> bool>,
    Symbol,
    less<Option<unsafe fn(*mut *const i8) -> bool>>,
    allocator<PairFnConst>,
>;

pub type MapStringBasicStringConst =
    map<basic_string<i8>, basic_string<i8>, LessVoid, allocator<PairStringBasicStringConstStringBasicStringConst>>;

#[cfg(feature = "v8")]
pub type MapMeasureUnit =
    map<basic_string<i8>, MeasureUnit, LessVoid, allocator<PairStringBasicStringConstMeasureUnit>>;

#[cfg(feature = "v8")]
pub type MapPageMemoryRegion = map<*const u8, *mut PageMemoryRegion, less<*const u8>, AllocatorStrPairPageMemoryRegion>;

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
    pub _of: std::marker::PhantomData<(_Key, _Tp, _Compare, T)>,
}

#[cfg(feature = "v8")]
pub type MapSourceTextModuleDescriptorEntryAstRawString = MapPairZoneAllocator<
    *const AstRawString,
    *const SourceTextModuleDescriptorEntry,
    less<*const AstRawString>,
    TreeNodeSourceTextModuleDescriptorEntry,
>;

#[cfg(feature = "v8")]
pub type MapSourceTextModuleDescriptorEntryAstRawStringComparer = MapPairZoneAllocator<
    *const AstRawString,
    *const SourceTextModuleDescriptorEntry,
    AstRawStringComparer,
    TreeNodeSourceTextModuleDescriptorEntry,
>;

#[cfg(feature = "v8")]
pub type MapAstRawString = MapPairZoneAllocator<
    *const AstRawString,
    pair<*const AstRawString, ScannerLocation>,
    ImportAttributesKeyComparer,
    __tree_node<ValueTypeAstRawString, PairAstRawStringPtr>,
>;

#[cfg(feature = "v8")]
pub type MapSourceTextModuleDescriptorEntryAstRawStringComparer_2 = MapPairZoneAllocator<
    *const AstRawString,
    *mut SourceTextModuleDescriptorEntry,
    AstRawStringComparer,
    TreeNodeSourceTextModuleDescriptorEntry_2,
>;

#[cfg(feature = "torque_base")]
pub type MapStringBasicStringExternMacro =
    map<*const ExternMacro, basic_string<i8>, less<*const ExternMacro>, allocator<PairExternMacroPtrConst>>;

pub type MapU8Ptr = map<*mut *const rt::c_void, *mut u8, less<*mut *const rt::c_void>, AllocatorVoidPtrPtrPair>;

#[cfg(feature = "cctest")]
pub type MapCodeEventEntry =
    map<*const rt::c_void, CodeEventEntry, less<*const rt::c_void>, AllocatorVoidPtrPairCodeEventEntry>;

#[cfg(feature = "testing")]
pub type MapMockObjectState =
    map<*const rt::c_void, MockObjectState, less<*const rt::c_void>, AllocatorVoidPtrPairMockObjectState>;

#[cfg(feature = "v8")]
pub type MapU32F64 = MapPairZoneAllocator<f64, u32, less<f64>, TreeNodeU32F64>;

#[cfg(feature = "v8")]
pub type MapOsrScopeState = MapPairZoneAllocator<i32, OsrScopeState, less<i32>, TreeNodeOsrScopeState>;

#[cfg(feature = "benchmarks")]
pub type MapPerFamilyRunReports = map<i32, PerFamilyRunReports, less<i32>, AllocatorI32PairPerFamilyRunReports>;

#[cfg(feature = "unittests")]
pub type MapInstruction = map<i32, *const Instruction, less<i32>, AllocatorI32PairInstruction>;

#[cfg(feature = "testing")]
pub type MapDevToolsSession = map<
    i32,
    BasicPersistent<DevToolsSession, StrongPersistentPolicy>,
    less<i32>,
    allocator<PairI32ConstDevToolsSession>,
>;

#[cfg(feature = "v8")]
pub type MapStackSegment = map<i32, StackSegment, less<i32>, AllocatorI32PairStackSegment>;

pub type MapI32I32PairAllocator = map<i32, i32, less<i32>, AllocatorI32PairI32>;

#[cfg(feature = "v8")]
pub type MapI32I32PairZoneAllocator = MapPairZoneAllocator<i32, i32, less<i32>, TreeNodeI32I32>;

pub type MapStringBasicStringI32 = map<i32, basic_string<i8>, less<i32>, allocator<PairI32ConstString>>;

pub type MapI32UnorderedSet = map<i32, UnorderedSetI32EqualTo, less<i32>, AllocatorI32PairI32UnorderedSet>;

#[cfg(feature = "testing")]
pub type MapContextGlobalVector = map<i32, VectorContextGlobalAllocator, less<i32>, AllocatorI32PairContext>;

pub type MapU32I32PairAllocator = map<i32, u32, less<i32>, AllocatorI32PairU32>;

#[cfg(feature = "unittests")]
pub type MapU32I32PairZoneAllocator = MapPairZoneAllocator<i32, u32, less<i32>, TreeNodeU32I32>;

pub type MapUsizeI32 = map<i32, usize, less<i32>, AllocatorI32PairUsize>;

#[cfg(feature = "unittests")]
pub type MapI32MoveOnlyType = map<i32, MoveOnlyType<i32>, less<i32>, allocator<PairI32ConstI32MoveOnlyType>>;

#[cfg(feature = "v8")]
pub type MapCaseClause = map<i32, *mut CaseClause, less<i32>, AllocatorI32PairCaseClause>;

#[cfg(feature = "v8")]
pub type MapScript = map<i32, Handle<Script>, less<i32>, allocator<PairI32ConstScript>>;

#[cfg(feature = "v8")]
pub type MapJumpInfo = map<i32, JumpInfo, less<i32>, AllocatorI32PairJumpInfo>;

#[cfg(feature = "unittests")]
pub type MapMutablePage = map<i32, *mut MutablePage, less<i32>, AllocatorI32PairMutablePage>;

#[cfg(feature = "v8")]
pub type MapI32ZoneMapPtr = MapPairZoneAllocator<
    i32,
    *mut ZoneMap<i32, *mut BasicBlock>,
    less<i32>,
    __tree_node<ValueTypeI32ZoneMapPtr, PairI32ConstI32ZoneMapPtr>,
>;

#[cfg(feature = "v8")]
pub type MapBasicBlock = MapPairZoneAllocator<i32, *mut BasicBlock, less<i32>, TreeNodeBasicBlock>;

#[cfg(feature = "v8")]
pub type MapBytecodeGraphBuilderEnvironment =
    MapPairZoneAllocator<i32, *mut BytecodeGraphBuilderEnvironment, less<i32>, TreeNodeBytecodeGraphBuilderEnvironment>;

#[cfg(feature = "unittests")]
pub type MapConstant = map<i32, Constant, less<i32>, AllocatorI32PairConstant>;

#[cfg(feature = "v8")]
pub type MapInductionVariable = MapPairZoneAllocator<i32, *mut InductionVariable, less<i32>, TreeNodeInductionVariable>;

#[cfg(feature = "v8")]
pub type MapNodePtrPersistentMapI32 = MapPairZoneAllocator<
    i32,
    PersistentMap<*mut Node, FieldOrElementValue>,
    less<i32>,
    __tree_node<ValueTypeNodePtrPersistentMapI32, PairI32ConstNode>,
>;

#[cfg(feature = "v8")]
pub type MapPhiMapValue = MapPairZoneAllocator<i32, *mut PhiMapValue, less<i32>, TreeNodePhiMapValue>;

#[cfg(feature = "unittests")]
pub type MapBlock = map<i32, *mut Block, less<i32>, AllocatorI32PairBlock>;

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
pub type MapPerContextData = map<i32, V8ConsoleMessageStoragePerContextData, less<i32>, AllocatorI32PairPerContextData>;

#[cfg(feature = "v8")]
pub type MapV8InspectorSessionImpl =
    map<i32, *mut V8InspectorSessionImpl, less<i32>, AllocatorI32PairV8InspectorSessionImpl>;

#[cfg(feature = "v8")]
pub type MapProtocolPromiseHandler =
    map<isize, UniquePtrProtocolPromiseHandler, less<isize>, AllocatorIsizePairIsizeConst>;

#[cfg(feature = "v8")]
pub type MapIntPtrConstant = MapPairZoneAllocator<isize, *mut IntPtrConstant, less<isize>, TreeNodeIntPtrConstant>;

#[cfg(feature = "v8")]
pub type MapF64 = map<pair<i32, String16>, f64, LessI32, allocator<PairI32PairConstF64>>;

#[cfg(feature = "v8")]
pub type MapI32I32PairPairAllocator = map<pair<i32, String16>, i32, LessI32, allocator<PairI32PairConstI32String16>>;

pub type MapI32Isize = map<pair<isize, isize>, i32, LessIsize, allocator<PairIsizePairConstI32>>;

#[cfg(feature = "shell")]
pub type MapModuleStringPair = map<
    PairStringBasicStringModuleType,
    Global<Module>,
    less<PairStringBasicStringModuleType>,
    allocator<PairStringPairConstModule>,
>;

#[cfg(feature = "shell")]
pub type MapObject = map<
    PairStringBasicStringModuleType,
    Global<Object>,
    less<PairStringBasicStringModuleType>,
    allocator<PairStringPairConstObject>,
>;

#[cfg(feature = "shell")]
pub type MapCachedData = map<
    PairStringBasicStringScriptType,
    UniquePtrCachedData,
    less<PairStringBasicStringScriptType>,
    AllocatorStringPairPair,
>;

pub type MapBoolUsizePair = map<pair<usize, usize>, bool, LessUsize, allocator<PairUsizePairConstBool>>;

pub type MapU32UsizePairPairAllocator = map<pair<usize, usize>, u32, LessUsize, allocator<PairUsizePairConstU32>>;

#[cfg(feature = "v8")]
pub type MapBranchCondition = MapPairZoneAllocator<
    pair<*mut Node, usize>,
    BranchCondition,
    LessNode,
    __tree_node<ValueTypeBranchCondition, PairNodePtrPairConstBranchCondition>,
>;

#[cfg(feature = "v8")]
pub type MapNodeWithType = MapPairZoneAllocator<
    pair<*mut Node, usize>,
    NodeWithType,
    LessNode,
    __tree_node<ValueTypeNodeWithType, PairNodePtrPairConstNodeWithType>,
>;

#[cfg(feature = "v8")]
pub type MapInstructionOperand = MapPairZoneAllocator<
    pair<*mut ParallelMove, InstructionOperand>,
    InstructionOperand,
    DelayedInsertionMapCompare,
    __tree_node<ValueTypeInstructionOperand, PairParallelMovePtrPairConst>,
>;

#[cfg(feature = "shell")]
pub type MapContextGlobalPair =
    map<shared_ptr<Worker>, PairContextGlobalFunction, less<shared_ptr<Worker>>, allocator<PairWorkerSharedPtrConst>>;

#[cfg(feature = "cctest")]
pub type MapCcTest =
    map<basic_string<i8>, *mut CcTest, less<basic_string<i8>>, allocator<PairStringBasicStringConstCcTest>>;

#[cfg(feature = "benchmarks")]
pub type MapCounterStat =
    map<basic_string<i8>, CounterStat, less<basic_string<i8>>, allocator<PairStringBasicStringConstCounterStat>>;

#[cfg(feature = "unittests")]
pub type MapValueString =
    map<basic_string<i8>, Value, less<basic_string<i8>>, allocator<PairStringBasicStringConstValue>>;

#[cfg(feature = "benchmarks")]
pub type MapCounter =
    map<basic_string<i8>, Counter, less<basic_string<i8>>, allocator<PairStringBasicStringConstCounter>>;

#[cfg(feature = "torque_base")]
pub type MapJsonObject =
    map<basic_string<i8>, *const MapJsonValue, less<basic_string<i8>>, allocator<PairStringBasicStringConstJsonObject>>;

#[cfg(feature = "torque_base")]
pub type MapAggregateType = map<
    basic_string<i8>,
    *const AggregateType,
    less<basic_string<i8>>,
    allocator<PairStringBasicStringConstAggregateType>,
>;

#[cfg(feature = "torque_base")]
pub type MapClassType =
    map<basic_string<i8>, *const ClassType, less<basic_string<i8>>, allocator<PairStringBasicStringConstClassType>>;

pub type MapI32String = map<basic_string<i8>, i32, less<basic_string<i8>>, allocator<PairStringBasicStringConstI32>>;

#[cfg(feature = "redline")]
pub type MapSelectorRegistryEntry = map<
    basic_string<i8>,
    SelectorRegistryEntry<Program>,
    less<basic_string<i8>>,
    allocator<PairStringBasicStringConstSelectorRegistryEntry>,
>;

#[cfg(feature = "redline")]
pub type MapSelectorRegistryEntry_2 = map<
    basic_string<i8>,
    SelectorRegistryEntry<Generator>,
    less<basic_string<i8>>,
    allocator<PairStringBasicStringConstSelectorRegistryEntry_2>,
>;

#[cfg(feature = "redline")]
pub type MapSelectorRegistryEntry_3 = map<
    basic_string<i8>,
    SelectorRegistryEntry<Mutator>,
    less<basic_string<i8>>,
    allocator<PairStringBasicStringConstSelectorRegistryEntry_3>,
>;

pub type MapStringMapUsize =
    map<basic_string<i8>, MapUsizeString, less<basic_string<i8>>, allocator<PairStringBasicStringConstStringMapUsize>>;

#[cfg(feature = "torque_base")]
pub type MapStringMapSourcePosition = map<
    basic_string<i8>,
    MapSourcePosition,
    less<basic_string<i8>>,
    allocator<PairStringBasicStringConstStringMapSourcePosition>,
>;

pub type MapUsizePairString =
    map<basic_string<i8>, pair<usize, usize>, less<basic_string<i8>>, allocator<PairStringBasicStringConstUsizePair>>;

#[cfg(feature = "torque_base")]
pub type MapAnnotationParameter = map<
    basic_string<i8>,
    pair<AnnotationParameter, SourcePosition>,
    less<basic_string<i8>>,
    allocator<PairStringBasicStringConstAnnotationParameter>,
>;

pub type MapStringBasicStringString = map<
    basic_string<i8>,
    basic_string<i8>,
    less<basic_string<i8>>,
    allocator<PairStringBasicStringConstStringBasicStringConst>,
>;

#[cfg(feature = "v8")]
pub type MapCalendar =
    map<basic_string<i8>, UniquePtrCalendar, less<basic_string<i8>>, allocator<PairStringBasicStringConstCalendar>>;

#[cfg(feature = "v8")]
pub type MapDateTimePatternGenerator = map<
    basic_string<i8>,
    UniquePtrDateTimePatternGenerator,
    less<basic_string<i8>>,
    allocator<PairStringBasicStringConstDateTimePatternGenerator>,
>;

#[cfg(feature = "v8")]
pub type MapSimpleDateFormat = map<
    basic_string<i8>,
    UniquePtrSimpleDateFormat,
    less<basic_string<i8>>,
    allocator<PairStringBasicStringConstSimpleDateFormat>,
>;

pub type MapI32VectorUniquePtr = map<
    basic_string<i8>,
    UniquePtrI32Vector,
    less<basic_string<i8>>,
    allocator<PairStringBasicStringConstI32VectorUniquePtr>,
>;

pub type MapSyncPointState =
    map<basic_string<i8>, UniquePtrSyncPointState, LessVoid, allocator<PairStringBasicStringConstSyncPointState>>;

#[cfg(feature = "unittests")]
pub type MapGcHistogram = map<
    basic_string<i8>,
    UniquePtrGcHistogram,
    less<basic_string<i8>>,
    allocator<PairStringBasicStringConstGcHistogram>,
>;

#[cfg(feature = "torque_base")]
pub type MapExternMacro =
    map<basic_string<i8>, VectorExternMacro, less<basic_string<i8>>, allocator<PairStringBasicStringConstExternMacro>>;

#[cfg(feature = "redline")]
pub type MapHit = map<basic_string<i8>, VectorHit, less<basic_string<i8>>, allocator<PairStringBasicStringConstHit>>;

#[cfg(feature = "testing")]
pub type MapTypeParameterizedTestSuiteInfo = map<
    basic_string<i8>,
    TypeParameterizedTestSuiteInfo,
    less<basic_string<i8>>,
    allocator<PairStringBasicStringConstTypeParameterizedTestSuiteInfo>,
>;

pub type MapUsizeString =
    map<basic_string<i8>, usize, less<basic_string<i8>>, allocator<PairStringBasicStringConstUsize>>;

pub type MapExportSnapshot =
    map<basic_string<i8>, ExportSnapshot, less<basic_string<i8>>, allocator<PairStringBasicStringConstExportSnapshot>>;

#[cfg(feature = "unittests")]
pub type MapModuleStringBasicString =
    map<basic_string<i8>, Global<Module>, less<basic_string<i8>>, allocator<PairStringBasicStringConstModule>>;

pub type MapTimeTicks =
    map<basic_string<i8>, TimeTicks, less<basic_string<i8>>, allocator<PairStringBasicStringConstTimeTicks>>;

#[cfg(feature = "v8")]
pub type MapOrderedStats =
    map<basic_string<i8>, OrderedStats, less<basic_string<i8>>, allocator<PairStringBasicStringConstOrderedStats>>;

#[cfg(feature = "v8")]
pub type MapPhaseStats =
    map<basic_string<i8>, PhaseStats, less<basic_string<i8>>, allocator<PairStringBasicStringConstPhaseStats>>;

#[cfg(feature = "cctest")]
pub type MapSymbolInfo =
    map<basic_string<i8>, SymbolInfo, less<basic_string<i8>>, allocator<PairStringBasicStringConstSymbolInfo>>;

#[cfg(feature = "unittests")]
pub type MapCapturedOperation = map<
    basic_string<i8>,
    CapturedOperation,
    less<basic_string<i8>>,
    allocator<PairStringBasicStringConstCapturedOperation>,
>;

#[cfg(feature = "torque_base")]
pub type MapBitFieldStructDeclaration = map<
    basic_string<i8>,
    *mut BitFieldStructDeclaration,
    less<basic_string<i8>>,
    allocator<PairStringBasicStringConstBitFieldStructDeclaration>,
>;

#[cfg(feature = "torque_base")]
pub type MapLocalValue =
    map<basic_string<i8>, LocalValue, less<basic_string<i8>>, allocator<PairStringBasicStringConstLocalValue>>;

#[cfg(feature = "torque_base")]
pub type MapSourceId =
    map<basic_string<i8>, SourceId, less<basic_string<i8>>, allocator<PairStringBasicStringConstSourceId>>;

#[cfg(feature = "torque_base")]
pub type MapSourcePosition =
    map<basic_string<i8>, SourcePosition, less<basic_string<i8>>, allocator<PairStringBasicStringConstSourcePosition>>;

#[cfg(feature = "torque_base")]
pub type MapSymbolString =
    map<basic_string<i8>, Symbol, less<basic_string<i8>>, allocator<PairStringBasicStringConstSymbol>>;

#[cfg(feature = "torque_base")]
pub type MapVisitResult =
    map<basic_string<i8>, VisitResult, less<basic_string<i8>>, allocator<PairStringBasicStringConstVisitResult>>;

#[cfg(feature = "torque_base")]
pub type MapJsonValue =
    map<basic_string<i8>, JsonValue, less<basic_string<i8>>, allocator<PairStringBasicStringConstJsonValue>>;

#[cfg(feature = "unittests")]
pub type MapCanonicalTypeIndex = map<
    basic_string<i8>,
    CanonicalTypeIndex,
    less<basic_string<i8>>,
    allocator<PairStringBasicStringConstCanonicalTypeIndex>,
>;

pub type MapI32StringView =
    map<basic_string_view<i8, CharTraitsI8>, i32, LessStringView, allocator<PairStringViewBasicStringViewConstI32>>;

#[cfg(feature = "v8")]
pub type MapI32SlotKind = MapPairZoneAllocator<TupleI32Void, i32, less<TupleI32Void>, TreeNodeI32SlotKind>;

#[cfg(feature = "testing")]
pub type MapModuleU16 =
    map<VectorU16Allocator, Global<Module>, less<VectorU16Allocator>, allocator<PairU16VectorConst>>;

pub type MapU8 = map<u8, u8, less<u8>, AllocatorU8Pair>;

#[cfg(feature = "v8")]
pub type MapBoolU32 = MapPairZoneAllocator<u32, bool, less<u32>, TreeNodeBoolU32>;

pub type MapI32U32 = map<u32, i32, less<u32>, AllocatorU32PairI32>;

#[cfg(feature = "mksnapshot")]
pub type MapRootIndex = map<u32, ListRootIndex, less<u32>, AllocatorU32PairRootIndex>;

pub type MapStringBasicStringU32 = map<u32, basic_string<i8>, less<u32>, allocator<PairU32ConstString>>;

pub type MapU32PairVectorU8 = map<u32, VectorU32PairAllocatorU8, less<u32>, AllocatorU32PairU32PairVectorU8>;

#[cfg(feature = "v8")]
pub type MapU32PairVectorCallTargetVector =
    map<u32, VectorU32PairAllocatorCallTargetVector, less<u32>, AllocatorU32PairU32PairVectorCallTargetVector>;

pub type MapI8UniqueArrayVector = map<u32, VectorI8UniqueArrayAllocator, less<u32>, AllocatorU32PairI8>;

pub type MapU32U32 = map<u32, u32, less<u32>, AllocatorU32PairU32>;

#[cfg(feature = "v8")]
pub type MapInliningTree = MapPairZoneAllocator<
    u32,
    Vector<*mut InliningTree>,
    less<u32>,
    __tree_node<ValueTypeInliningTree, PairU32ConstInliningTree>,
>;

#[cfg(feature = "v8")]
pub type MapNodeObservation = MapPairZoneAllocator<u32, *mut NodeObservation, less<u32>, TreeNodeNodeObservation>;

#[cfg(feature = "v8")]
pub type MapNodePtrPersistentMapU32 = MapPairZoneAllocator<
    u32,
    PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>,
    less<u32>,
    __tree_node<ValueTypeNodePtrPersistentMapU32, PairU32ConstNode>,
>;

#[cfg(feature = "v8")]
pub type MapUint32Constant = MapPairZoneAllocator<u32, *mut Uint32Constant, less<u32>, TreeNodeUint32Constant>;

#[cfg(feature = "v8")]
pub type MapMovableLabel = MapPairZoneAllocator<u32, MovableLabel, less<u32>, TreeNodeMovableLabel>;

#[cfg(feature = "v8")]
pub type MapNameMap = map<u32, AdaptiveMap<WireBytesRef>, less<u32>, allocator<PairU32ConstNameMap>>;

#[cfg(feature = "v8")]
pub type MapCompilationPriority = map<u32, CompilationPriority, less<u32>, AllocatorU32PairCompilationPriority>;

#[cfg(feature = "v8")]
pub type MapWireBytesRef = map<u32, WireBytesRef, less<u32>, AllocatorU32PairWireBytesRef>;

pub type MapBoolUsize = map<usize, bool, less<usize>, AllocatorUsizePairBool>;

#[cfg(feature = "redline")]
pub type MapSignatureInfo = map<usize, SignatureInfo, less<usize>, AllocatorUsizePairSignatureInfo>;

#[cfg(feature = "v8")]
pub type MapUsizePairUsize =
    map<usize, pair<usize, *mut NativeModule>, less<usize>, allocator<PairUsizeConstUsizePair>>;

#[cfg(feature = "v8")]
pub type MapAllocationNode = map<usize, UniquePtrAllocationNode, less<usize>, AllocatorUsizePairAllocationNode>;

#[cfg(feature = "v8")]
pub type MapWasmCodeUniquePtr = map<usize, UniquePtrWasmCode, less<usize>, AllocatorUsizePairWasmCodeUniquePtr>;

pub type MapUsizeVector =
    map<usize, VectorElementOfImplCorpusTypeAllocator, less<usize>, AllocatorUsizePairUsizeVector>;

pub type MapU32UsizePairAllocator = map<usize, u32, less<usize>, AllocatorUsizePairU32>;

pub type MapUsizeUsize = map<usize, usize, less<usize>, AllocatorUsizePairUsize>;

#[cfg(feature = "unittests")]
pub type MapUsizeMoveOnlyType =
    map<usize, MoveOnlyType<usize>, less<usize>, allocator<PairUsizeConstUsizeMoveOnlyType>>;

#[cfg(feature = "v8")]
pub type MapRangeStack = map<usize, RangeStack, less<usize>, AllocatorUsizePairRangeStack>;

pub type MapJitAllocation = map<usize, JitAllocation, less<usize>, ThreadIsolationStlAllocatorJitAllocation>;

pub type MapJitPage = map<usize, *mut JitPage, less<usize>, ThreadIsolationStlAllocatorJitPage>;

pub type MapWasmCodePointer = map<usize, WasmCodePointer, less<usize>, AllocatorUsizePairWasmCodePointer>;

#[cfg(feature = "v8")]
pub type MapFloat64Constant = MapPairZoneAllocator<usize, *mut Float64Constant, less<usize>, TreeNodeFloat64Constant>;

#[cfg(feature = "v8")]
pub type MapHeapConstantUsize = MapPairZoneAllocator<usize, *mut HeapConstant, less<usize>, TreeNodeHeapConstantUsize>;

#[cfg(feature = "v8")]
pub type MapHoleyFloat64Constant =
    MapPairZoneAllocator<usize, *mut HoleyFloat64Constant, less<usize>, TreeNodeHoleyFloat64Constant>;

#[cfg(feature = "v8")]
pub type MapWasmCodePtr = map<usize, *mut WasmCode, less<usize>, AllocatorUsizePairWasmCodePtr>;

#[cfg(feature = "shell")]
pub type MapFunction = map<*mut Isolate, PairFunction, less<*mut Isolate>, AllocatorIsolatePtrPairFunction>;

#[cfg(feature = "v8")]
pub type MapDefaultForegroundTaskRunner =
    map<*mut Isolate, shared_ptr<DefaultForegroundTaskRunner>, less<*mut Isolate>, allocator<PairIsolatePtr>>;

#[cfg(feature = "v8")]
pub type MapWasmCompileControls =
    map<*mut Isolate, WasmCompileControls, less<*mut Isolate>, AllocatorIsolatePtrPairWasmCompileControls>;

#[cfg(feature = "unittests")]
pub type MapI32UseCounterFeature = map<UseCounterFeature, i32, less<UseCounterFeature>, AllocatorUseCounterFeature>;

#[cfg(feature = "v8")]
pub type MapTree = MapPairZoneAllocator<
    ConstVector<u32>,
    *mut Tree,
    CharacterClassStringLess,
    __tree_node<ValueTypeTree, PairU32VectorConst>,
>;

#[cfg(feature = "v8")]
pub type MapHeadAndTailIsolate =
    map<*mut isolate::Isolate, HeadAndTail, less<*mut isolate::Isolate>, AllocatorIsolatePtrPairHeadAndTail>;

#[cfg(feature = "v8")]
pub type MapI32Vector = map<*mut Label, VectorI32Allocator, less<*mut Label>, AllocatorLabel>;

#[cfg(feature = "unittests")]
pub type MapI32MachineRepresentation =
    map<MachineRepresentation, i32, less<MachineRepresentation>, AllocatorMachineRepresentationPairI32>;

#[cfg(feature = "unittests")]
pub type MapAllocatedOperandVector = map<
    MachineRepresentation,
    VectorAllocatedOperand,
    less<MachineRepresentation>,
    AllocatorMachineRepresentationPairAllocatedOperand,
>;

#[cfg(feature = "unittests")]
pub type MapConstantOperand = map<
    MachineRepresentation,
    VectorConstantOperand,
    less<MachineRepresentation>,
    AllocatorMachineRepresentationPairConstantOperand,
>;

#[cfg(feature = "v8")]
pub type MapRootConstant = MapPairZoneAllocator<RootIndex, *mut RootConstant, less<RootIndex>, TreeNodeRootConstant>;

#[cfg(feature = "v8")]
pub type MapU32Smi = MapPairZoneAllocator<TaggedSmi, u32, less<TaggedSmi>, TreeNodeU32Smi>;

#[cfg(feature = "v8")]
pub type MapUsizeZone = map<*mut Zone, usize, less<*mut Zone>, AllocatorZonePtrPair>;

#[cfg(feature = "v8")]
pub type MapAstNodeSourceRanges =
    MapPairZoneAllocator<*mut ZoneObject, *mut AstNodeSourceRanges, less<*mut ZoneObject>, TreeNodeAstNodeSourceRanges>;

#[cfg(feature = "v8")]
pub type MapMigrateMovesDummy =
    MapPairZoneAllocator<MoveKey, MigrateMovesDummy, less<MoveKey>, TreeNodeMigrateMovesDummy>;

#[cfg(feature = "v8")]
pub type MapUsizeMoveKey = MapPairZoneAllocator<MoveKey, usize, less<MoveKey>, TreeNodeUsizeMoveKey>;

#[cfg(feature = "v8")]
pub type MapNodePtrBasicBlock =
    MapPairZoneAllocator<*mut BasicBlock, *mut Node, less<*mut BasicBlock>, TreeNodeNodePtrBasicBlock>;

#[cfg(feature = "v8")]
pub type MapNodePtrVector = map<
    *mut CodeAssemblerVariableImpl,
    VectorNodePtrAllocator_2,
    ImplComparator,
    AllocatorCodeAssemblerVariableImplNodePtrVector,
>;

#[cfg(feature = "v8")]
pub type MapNodePtrCodeAssemblerVariableImpl =
    map<*mut CodeAssemblerVariableImpl, *mut Node, ImplComparator, AllocatorCodeAssemblerVariableImplNodePtr>;

#[cfg(feature = "v8")]
pub type MapHeapConstantHeapObjectRef =
    MapPairZoneAllocator<HeapObjectRef, *mut HeapConstant, less<HeapObjectRef>, TreeNodeHeapConstantHeapObjectRef>;

#[cfg(feature = "v8")]
pub type MapTrustedConstant =
    MapPairZoneAllocator<HeapObjectRef, *mut TrustedConstant, less<HeapObjectRef>, TreeNodeTrustedConstant>;

#[cfg(feature = "v8")]
pub type MapUsePosition =
    MapPairZoneAllocator<*mut InstructionOperand, *mut UsePosition, less<*mut InstructionOperand>, TreeNodeUsePosition>;

#[cfg(feature = "v8")]
pub type MapI32InstructionOperand =
    MapPairZoneAllocator<InstructionOperand, i32, OperandAsKeyLess, TreeNodeI32InstructionOperand>;

#[cfg(feature = "unittests")]
pub type MapMachineRepresentation =
    map<InstructionOperand, MachineRepresentation, CompareOperandModuloType, AllocatorInstructionOperandPair>;

#[cfg(feature = "v8")]
pub type MapAssessment =
    MapPairZoneAllocator<InstructionOperand, *mut Assessment, OperandAsKeyLess, TreeNodeAssessment>;

#[cfg(feature = "v8")]
pub type MapMapRefZoneVector = MapPairZoneAllocator<
    MapRef,
    ZoneVector<MapRef>,
    less<MapRef>,
    __tree_node<ValueTypeMapRefZoneVector, PairMapRefConst>,
>;

#[cfg(feature = "v8")]
pub type MapMapRefZoneCompactSet = MapPairZoneAllocator<
    *mut Node,
    ZoneCompactSet<MapRef>,
    less<*mut Node>,
    __tree_node<ValueTypeMapRefZoneCompactSet, PairNodePtr>,
>;

#[cfg(feature = "v8")]
pub type MapNodePtrZoneVector = MapPairZoneAllocator<
    *mut Node,
    ZoneVector<*mut Node>,
    less<*mut Node>,
    __tree_node<ValueTypeNodePtrZoneVector, PairNodePtrConst>,
>;

#[cfg(feature = "v8")]
pub type MapFieldInfo =
    MapPairZoneAllocator<*mut Node, CsaLoadEliminationFieldInfo, less<*mut Node>, TreeNodeFieldInfo>;

#[cfg(feature = "v8")]
pub type MapFieldInfo_2 =
    MapPairZoneAllocator<*mut Node, LoadEliminationFieldInfo, less<*mut Node>, TreeNodeFieldInfo_2>;

#[cfg(feature = "v8")]
pub type MapNodePtrPersistentMapNodeFieldInfo = MapPairZoneAllocator<
    *mut Node,
    PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>,
    less<*mut Node>,
    __tree_node<ValueTypeNodePtrPersistentMapNodeFieldInfo, PairNodePtrFieldInfo>,
>;

#[cfg(feature = "v8")]
pub type MapNodePtrPersistentMapNodeFieldOrElementValue = MapPairZoneAllocator<
    *mut Node,
    PersistentMap<*mut Node, FieldOrElementValue>,
    less<*mut Node>,
    __tree_node<ValueTypeNodePtrPersistentMapNodeFieldOrElementValue, PairNodePtrFieldOrElementValue>,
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
pub type MapComputeStateFromManyPredecessorsVote = MapPairZoneAllocator<
    *mut TopLevelLiveRange,
    ComputeStateFromManyPredecessorsVote,
    TopLevelLiveRangeComparator,
    TreeNodeComputeStateFromManyPredecessorsVote,
>;

#[cfg(feature = "v8")]
pub type MapI32TopLevelLiveRange =
    MapPairZoneAllocator<*mut TopLevelLiveRange, i32, less<*mut TopLevelLiveRange>, TreeNodeI32TopLevelLiveRange>;

#[cfg(feature = "v8")]
pub type MapAllocatedOperandPtr = MapPairZoneAllocator<
    *mut TopLevelLiveRange,
    *mut AllocatedOperand,
    less<*mut TopLevelLiveRange>,
    TreeNodeAllocatedOperandPtr,
>;

#[cfg(feature = "v8")]
pub type MapNodePtrVariable = MapPairZoneAllocator<Variable, *mut Node, less<Variable>, TreeNodeNodePtrVariable>;

#[cfg(feature = "unittests")]
pub type MapInterpreterStateKey =
    map<InterpreterStateKey, InterpreterStateKey, less<InterpreterStateKey>, AllocatorInterpreterStateKey>;

#[cfg(feature = "v8")]
pub type MapUsizeOpIndex = MapPairZoneAllocator<OpIndex, usize, less<OpIndex>, TreeNodeUsizeOpIndex>;

#[cfg(feature = "v8")]
pub type MapOpIndexMapSmallMap = map<OpIndex, SmallMapOpIndex, less<OpIndex>, AllocatorOpIndexPairOpIndexMapSmallMap>;

#[cfg(feature = "v8")]
pub type MapOpIndex = map<OpIndex, OpIndex, less<OpIndex>, AllocatorOpIndexPairOpIndex>;

#[cfg(feature = "v8")]
pub type MapInlinedAllocation = MapPairZoneAllocator<
    *mut InlinedAllocation,
    SmallZoneVector<*mut InlinedAllocation, 2>,
    less<*mut InlinedAllocation>,
    __tree_node<ValueTypeInlinedAllocation, PairInlinedAllocationPtrConst>,
>;

#[cfg(feature = "v8")]
pub type MapBoundsCheckInfo =
    MapPairZoneAllocator<*mut ValueNode, BoundsCheckInfo, less<*mut ValueNode>, TreeNodeBoundsCheckInfo>;

#[cfg(feature = "v8")]
pub type MapNodeUse =
    map<*mut ValueNode, LiveRangeAndNextUseProcessorNodeUse, less<*mut ValueNode>, AllocatorValueNodeNodeUse>;

#[cfg(feature = "v8")]
pub type MapRange = MapPairZoneAllocator<*mut ValueNode, Range, less<*mut ValueNode>, TreeNodeRange>;

#[cfg(feature = "v8")]
pub type MapI32ZoneListPtr = MapPairZoneAllocator<
    *mut Capture,
    *mut ZoneList<i32>,
    CaptureNameLess<u8, { ParseMode::BuildAST as i32 }>,
    __tree_node<ValueTypeI32ZoneListPtr, PairCapturePtrConst>,
>;

#[cfg(feature = "v8")]
pub type MapI32ZoneListPtr_2 = MapPairZoneAllocator<
    *mut Capture,
    *mut ZoneList<i32>,
    CaptureNameLess<u8, { ParseMode::VerifySyntax as i32 }>,
    __tree_node<ValueTypeI32ZoneListPtr, PairCapturePtrConst>,
>;

#[cfg(feature = "v8")]
pub type MapI32ZoneListPtr_3 = MapPairZoneAllocator<
    *mut Capture,
    *mut ZoneList<i32>,
    CaptureNameLess<u16, { ParseMode::BuildAST as i32 }>,
    __tree_node<ValueTypeI32ZoneListPtr, PairCapturePtrConst>,
>;

#[cfg(feature = "v8")]
pub type MapI32ZoneListPtr_4 = MapPairZoneAllocator<
    *mut Capture,
    *mut ZoneList<i32>,
    CaptureNameLess<u16, { ParseMode::VerifySyntax as i32 }>,
    __tree_node<ValueTypeI32ZoneListPtr, PairCapturePtrConst>,
>;

#[cfg(feature = "torque_base")]
pub type MapInstanceTypeTree =
    map<*mut InstanceTypeTree, UniquePtrInstanceTypeTree, CompareUnconstrainedTypes, AllocatorInstanceTypeTree>;

pub type MapStringBasicStringDefinitionLocation =
    map<DefinitionLocation, basic_string<i8>, less<DefinitionLocation>, allocator<PairDefinitionLocationConst>>;

#[cfg(feature = "torque_base")]
pub type MapSourceIdSet = map<SourceId, SetSourceId, less<SourceId>, AllocatorSourceIdPairSourceId>;

#[cfg(feature = "torque_base")]
pub type MapSourcePositionPairVector =
    map<SourceId, VectorSourcePositionPairAllocator, less<SourceId>, AllocatorSourceIdPairSourcePosition>;

#[cfg(feature = "torque_base")]
pub type MapDeclarable = map<SourceId, VectorDeclarablePtrAllocator, less<SourceId>, AllocatorSourceIdPairDeclarable>;

#[cfg(feature = "torque_base")]
pub type MapPerFileStreams = map<SourceId, PerFileStreams, less<SourceId>, AllocatorSourceIdPairPerFileStreams>;

#[cfg(feature = "torque_base")]
pub type MapPublishDiagnosticsNotification =
    map<SourceId, RequestVtable<PublishDiagnosticsParams>, less<SourceId>, allocator<PairSourceId>>;

#[cfg(feature = "v8")]
pub type MapNativeModule =
    map<NativeModuleCacheKey, OptionalNativeModule, less<NativeModuleCacheKey>, AllocatorNativeModuleCacheKey>;

#[cfg(feature = "testing")]
pub type MapI32Map = map<WasmOpcode, MapU32I32PairAllocator, less<u32>, AllocatorWasmOpcodePairI32>;

#[cfg(feature = "unittests")]
pub type MapI8ArrayConst = map<ShuffleKey, array<i8, 16>, less<ShuffleKey>, allocator<PairShuffleKey>>;

#[cfg(feature = "v8")]
pub type MapDisassemblyCollectorImpl =
    map<String16, UniquePtrDisassemblyCollectorImpl, less<String16>, AllocatorString16PairDisassemblyCollectorImpl>;

#[cfg(feature = "v8")]
pub type MapLocation = map<String16, UniquePtrLocation, less<String16>, AllocatorString16PairLocation>;

#[cfg(feature = "v8")]
pub type MapBreakpointInfo = map<String16, BreakpointInfo, less<String16>, AllocatorString16PairBreakpointInfo>;

#[cfg(feature = "v8")]
pub type MapHeadAndTailVoid = map<*mut rt::c_void, HeadAndTail, less<*mut rt::c_void>, AllocatorVoidPtrPairHeadAndTail>;

impl<_Key: Copy, _Tp: Copy, _Compare: Copy, _Allocator: Copy> map<_Key, _Tp, _Compare, _Allocator> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        __tree::<__value_type<_Key, _Tp>, __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>, _Allocator>::construct(
            &raw mut (*this).__tree,
            __map_value_compare::<_Key, pair<_Key, _Tp>, _Compare>::from_c(rt::zeroed::<_Compare>()),
        );
    }

    #[inline]
    pub unsafe fn destroy_4<T: Copy>(this: *mut Self)
    where
        T: Deallocate<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
    {
        __tree::<__value_type<_Key, _Tp>, __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>, _Allocator>::destroy_3::<
            pair<_Key, _Tp>,
            T,
        >(&raw mut (*this).__tree);
    }

    #[inline]
    pub unsafe fn begin(
        this: *mut Self,
    ) -> __map_iterator<
        __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
    > {
        __map_iterator::<
            __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >::from___value_type(__tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            _Allocator,
        >::begin::<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>(
            &raw mut (*this).__tree
        ))
    }

    #[inline]
    pub unsafe fn end(
        this: *mut Self,
    ) -> __map_iterator<
        __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
    > {
        __map_iterator::<
            __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >::from___value_type(__tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            _Allocator,
        >::end::<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>(
            &raw mut (*this).__tree
        ))
    }

    #[inline]
    pub unsafe fn find(
        this: *mut Self,
        __k: *const _Key,
    ) -> __map_iterator<
        __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
    >
    where
        __tree<__value_type<_Key, _Tp>, __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>, _Allocator>:
            FindEqual<_Key, (), ()>,
    {
        __map_iterator::<
            __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >::from___value_type(__tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            _Allocator,
        >::find::<_Key, __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>, (), ()>(
            &raw mut (*this).__tree, __k
        ))
    }
}

#[cfg(feature = "v8")]
impl<_Key: Copy, _Tp: Copy, _Compare: Copy, T: Copy> MapPairZoneAllocator<_Key, _Tp, _Compare, T> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, __comp: _Compare, __a: ZoneAllocator<pair<_Key, _Tp>>) {
        __tree_2::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >::construct_with_a(
            &raw mut (*this).__tree,
            __map_value_compare::<_Key, pair<_Key, _Tp>, _Compare>::from_c(__comp),
            __a,
        );
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut T>> {
        __map_iterator::<__tree_iterator<__value_type<_Key, _Tp>, *mut T>>::from___value_type(__tree_2::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >::begin::<T>(
            &raw mut (*this).__tree
        ))
    }

    #[inline]
    pub unsafe fn begin_const(
        this: *const Self,
    ) -> __map_const_iterator<__tree_const_iterator<__value_type<_Key, _Tp>, *mut T>> {
        __map_const_iterator::<__tree_const_iterator<__value_type<_Key, _Tp>, *mut T>>::from___value_type(__tree_2::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >::begin_const(
            &raw const (*this).__tree,
        ))
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut T>> {
        __map_iterator::<__tree_iterator<__value_type<_Key, _Tp>, *mut T>>::from___value_type(__tree_2::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >::end::<T>(
            &raw mut (*this).__tree
        ))
    }

    #[inline]
    pub unsafe fn end_const(
        this: *const Self,
    ) -> __map_const_iterator<__tree_const_iterator<__value_type<_Key, _Tp>, *mut T>> {
        __map_const_iterator::<__tree_const_iterator<__value_type<_Key, _Tp>, *mut T>>::from___value_type(__tree_2::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >::end_const(
            &raw const (*this).__tree,
        ))
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __tree_2::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >::size(&raw const (*this).__tree)
    }

    #[inline]
    pub unsafe fn emplace<U: Copy, V: Copy, _Args0: Copy, _Args1: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        __args: U,
        __args_2: V,
    ) -> pair<__map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut T>>, bool>
    where
        PriorityTag1: TryKeyExtractionImpl<
                TreeEmplaceUniqueClosureValueType<
                    __value_type<_Key, _Tp>,
                    __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
                    ZoneAllocator<pair<_Key, _Tp>>,
                    _Args0,
                    _Args1,
                    __tree_2<
                        __value_type<_Key, _Tp>,
                        __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
                        ZoneAllocator<pair<_Key, _Tp>>,
                        ZoneAllocator<T>,
                    >,
                >,
                TreeEmplaceUniqueClosureValueType_2<
                    __value_type<_Key, _Tp>,
                    __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
                    ZoneAllocator<pair<_Key, _Tp>>,
                    _Args0,
                    _Args1,
                    __tree_2<
                        __value_type<_Key, _Tp>,
                        __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
                        ZoneAllocator<pair<_Key, _Tp>>,
                        ZoneAllocator<T>,
                    >,
                >,
                U,
                V,
                __tree_iterator<__value_type<_Key, _Tp>, *mut T>,
                _Key,
                pair<__tree_iterator<__value_type<_Key, _Tp>, *mut T>, bool>,
                _Args0,
                _Args1,
                W,
                X,
                unique_ptr_2<T, __tree_node_destructor<ZoneAllocator<T>>>,
                (),
            >,
    {
        pair::<__map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut T>>, bool>::from_pair_move::<
            __tree_iterator<__value_type<_Key, _Tp>, *mut T>,
        >(__tree_2::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >::__emplace_unique_2::<U, V, _Args0, _Args1, W, X>(&raw mut (*this).__tree, __args, __args_2))
    }

    #[inline]
    pub unsafe fn emplace_2<U: Copy, V: Copy, _Args0: Copy, _Args1: Copy>(
        this: *mut Self,
        __args: *mut U,
        __args_2: *mut V,
    ) -> pair<__map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut T>>, bool>
    where
        unique_ptr_2<T, __tree_node_destructor<ZoneAllocator<T>>>: rt::Destroy,
        T: Construct_3<*mut ZoneAllocator<T>, U, V, ZoneAllocator<T>, _Args0, _Args1> + GetValue<pair<_Key, _Tp>>,
        __tree_2<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >: FindEqual<pair<_Key, _Tp>, (), ()>,
    {
        pair::<__map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut T>>, bool>::from_pair_move::<
            __tree_iterator<__value_type<_Key, _Tp>, *mut T>,
        >(__tree_2::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >::__emplace_unique_3::<U, V, _Args0, _Args1>(&raw mut (*this).__tree, __args, __args_2))
    }

    #[inline]
    pub unsafe fn try_emplace<_Args0: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        __k: *const _Key,
        __args: *mut _Args0,
    ) -> pair<__map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut T>>, bool>
    where
        unique_ptr_2<T, __tree_node_destructor<ZoneAllocator<T>>>: rt::Destroy,
        __tree_2<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >: FindEqual<_Key, U, V>
            + ConstructNode_2<
                *const _Key,
                tuple<*mut _Args0>,
                unique_ptr_2<T, __tree_node_destructor<ZoneAllocator<T>>>,
                tuple<*const _Key>,
            >,
    {
        pair::<__map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut T>>, bool>::from_pair_move::<
            __tree_iterator<__value_type<_Key, _Tp>, *mut T>,
        >(__tree_2::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >::__emplace_unique_tuple::<
            *const _Key,
            tuple<*mut _Args0>,
            U,
            V,
            unique_ptr_2<T, __tree_node_destructor<ZoneAllocator<T>>>,
        >(
            &raw mut (*this).__tree,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple_10::<*const _Key>(__k),
            &mut forward_as_tuple::<*mut _Args0>(__args),
        ))
    }

    #[inline]
    pub unsafe fn erase_k<U: Copy, V: Copy>(this: *mut Self, __k: *const _Key) -> usize
    where
        __tree_2<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >: FindEqual<_Key, U, V>,
    {
        __tree_2::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >::__erase_unique::<_Key, U, V>(&raw mut (*this).__tree, __k)
    }

    #[inline]
    pub unsafe fn find(
        this: *mut Self,
        __k: *const _Key,
    ) -> __map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut T>>
    where
        __tree_2<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >: FindEqual<_Key, (), ()>,
    {
        __map_iterator::<__tree_iterator<__value_type<_Key, _Tp>, *mut T>>::from___value_type(__tree_2::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >::find::<_Key, (), ()>(
            &raw mut (*this).__tree,
            __k,
        ))
    }

    #[inline]
    pub unsafe fn find_const<U: Copy, V: Copy>(
        this: *const Self,
        __k: *const _Key,
    ) -> __map_const_iterator<__tree_const_iterator<__value_type<_Key, _Tp>, *mut T>>
    where
        __tree_2<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >: FindEqual<_Key, U, V>,
    {
        __map_const_iterator::<__tree_const_iterator<__value_type<_Key, _Tp>, *mut T>>::from___value_type(__tree_2::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >::find_const::<
            _Key,
            U,
            V,
        >(
            &raw const (*this).__tree,
            __k,
        ))
    }

    pub unsafe fn at(this: *const Self, __k: *const _Key) -> *const _Tp
    where
        __tree_2<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >: FindEqual<_Key, (), ()>,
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
        &raw const (*<T as GetValue<pair<_Key, _Tp>>>::__get_value(__static_fancy_pointer_cast::<__tree_node_base, T>(
            *__child,
        )))
        .second
    }
}

impl<_Tp: Copy, _Compare: Copy> map<basic_string<i8>, _Tp, _Compare, allocator<pair<basic_string<i8>, _Tp>>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_copy<T: Copy>(this: *mut Self, __m: *const Self)
    where
        T: rt::Destroy
            + New_3<
                __tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
                __tree_node_destructor<
                    allocator<__tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>>,
                >,
            > + memory::Deref<
                __tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
                *mut __tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
            > + GetDeleter<
                __tree_node_destructor<
                    allocator<__tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>>,
                >,
            > + Release<__tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>>,
        unique_ptr_2<
            __tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
            __tree_tree_deleter<
                __value_type<basic_string<i8>, _Tp>,
                __map_value_compare<basic_string<i8>, pair<basic_string<i8>, _Tp>, _Compare>,
                allocator<pair<basic_string<i8>, _Tp>>,
                allocator<__tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>>,
            >,
        >: rt::Destroy,
        pair<basic_string<i8>, _Tp>:
            ConstructCopy<*const pair<basic_string<i8>, _Tp>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        __tree::<
            __value_type<basic_string<i8>, _Tp>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, _Tp>, _Compare>,
            allocator<pair<basic_string<i8>, _Tp>>,
        >::construct_copy::<T>(&raw mut (*this).__tree, &raw const (*__m).__tree);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn insert_str<T: Copy>(
        this: *mut Self,
        __p: *mut pair<*const i8, T>,
    ) -> pair<
        __map_iterator<
            __tree_iterator<
                __value_type<basic_string<i8>, _Tp>,
                *mut __tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
            >,
        >,
        bool,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
            __tree_node_destructor<
                allocator<__tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>>,
            >,
        >: rt::Destroy,
        pair<basic_string<i8>, _Tp>: Construct<*mut pair<*const i8, T>, *const i8, T>,
        __tree<
            __value_type<basic_string<i8>, _Tp>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, _Tp>, _Compare>,
            allocator<pair<basic_string<i8>, _Tp>>,
        >: FindEqual<pair<basic_string<i8>, _Tp>, (), ()>,
    {
        pair::<
            __map_iterator<
                __tree_iterator<
                    __value_type<basic_string<i8>, _Tp>,
                    *mut __tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
                >,
            >,
            bool,
        >::from_pair_move::<
            __tree_iterator<
                __value_type<basic_string<i8>, _Tp>,
                *mut __tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
            >,
        >(__tree::<
            __value_type<basic_string<i8>, _Tp>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, _Tp>, _Compare>,
            allocator<pair<basic_string<i8>, _Tp>>,
        >::__emplace_unique_9::<pair<*const i8, T>, pair<*const i8, T>>(&raw mut (*this).__tree, __p))
    }

    #[inline]
    pub unsafe fn find_less<_K2: Copy>(
        this: *mut Self,
        __k: *const _K2,
    ) -> __map_iterator<
        __tree_iterator<
            __value_type<basic_string<i8>, _Tp>,
            *mut __tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
        >,
    >
    where
        __tree<
            __value_type<basic_string<i8>, _Tp>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, _Tp>, _Compare>,
            allocator<pair<basic_string<i8>, _Tp>>,
        >: FindEqual<_K2, (), ()>,
    {
        __map_iterator::<
            __tree_iterator<
                __value_type<basic_string<i8>, _Tp>,
                *mut __tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
            >,
        >::from___value_type(__tree::<
            __value_type<basic_string<i8>, _Tp>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, _Tp>, _Compare>,
            allocator<pair<basic_string<i8>, _Tp>>,
        >::find::<
            _K2,
            __tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
            (),
            (),
        >(&raw mut (*this).__tree, __k))
    }

    #[inline]
    pub unsafe fn find_const_less<_K2: Copy>(
        this: *const Self,
        __k: *const _K2,
    ) -> __map_const_iterator<
        __tree_const_iterator<
            __value_type<basic_string<i8>, _Tp>,
            *mut __tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
        >,
    >
    where
        __tree<
            __value_type<basic_string<i8>, _Tp>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, _Tp>, _Compare>,
            allocator<pair<basic_string<i8>, _Tp>>,
        >: FindEqual<_K2, (), ()>,
    {
        __map_const_iterator::<
            __tree_const_iterator<
                __value_type<basic_string<i8>, _Tp>,
                *mut __tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
            >,
        >::from___value_type(__tree::<
            __value_type<basic_string<i8>, _Tp>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, _Tp>, _Compare>,
            allocator<pair<basic_string<i8>, _Tp>>,
        >::find_const::<
            _K2,
            __tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
        >(&raw const (*this).__tree, __k))
    }
}

impl<_Key: Copy> map<_Key, _Key, less<_Key>, allocator<pair<_Key, _Key>>> {
    #[inline]
    pub unsafe fn construct_copy_map(this: *mut Self, __m: *const Self)
    where
        __tree<
            __value_type<_Key, _Key>,
            __map_value_compare<_Key, pair<_Key, _Key>, less<_Key>>,
            allocator<pair<_Key, _Key>>,
        >: CopyConstructTree<__tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>, ()>,
    {
        __tree::<
            __value_type<_Key, _Key>,
            __map_value_compare<_Key, pair<_Key, _Key>, less<_Key>>,
            allocator<pair<_Key, _Key>>,
        >::construct_copy_tree(&raw mut (*this).__tree, &raw const (*__m).__tree);
    }

    #[inline]
    pub unsafe fn begin_2(
        this: *mut Self,
    ) -> __map_iterator<
        __tree_iterator<__value_type<_Key, _Key>, *mut __tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>,
    > {
        __map_iterator::<
            __tree_iterator<__value_type<_Key, _Key>, *mut __tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>,
        >::from___value_type(__tree::<
            __value_type<_Key, _Key>,
            __map_value_compare<_Key, pair<_Key, _Key>, less<_Key>>,
            allocator<pair<_Key, _Key>>,
        >::begin::<__tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>(
            &raw mut (*this).__tree
        ))
    }

    #[inline]
    pub unsafe fn begin_const_2(
        this: *const Self,
    ) -> __map_const_iterator<
        __tree_const_iterator<__value_type<_Key, _Key>, *mut __tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>,
    > {
        __map_const_iterator::<
            __tree_const_iterator<
                __value_type<_Key, _Key>,
                *mut __tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>,
            >,
        >::from___value_type(__tree::<
            __value_type<_Key, _Key>,
            __map_value_compare<_Key, pair<_Key, _Key>, less<_Key>>,
            allocator<pair<_Key, _Key>>,
        >::begin_const::<__tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>(
            &raw const (*this).__tree
        ))
    }

    #[inline]
    pub unsafe fn end_2(
        this: *mut Self,
    ) -> __map_iterator<
        __tree_iterator<__value_type<_Key, _Key>, *mut __tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>,
    > {
        __map_iterator::<
            __tree_iterator<__value_type<_Key, _Key>, *mut __tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>,
        >::from___value_type(__tree::<
            __value_type<_Key, _Key>,
            __map_value_compare<_Key, pair<_Key, _Key>, less<_Key>>,
            allocator<pair<_Key, _Key>>,
        >::end::<__tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>(
            &raw mut (*this).__tree
        ))
    }

    #[inline]
    pub unsafe fn end_4(
        this: *mut Self,
    ) -> __map_iterator<
        __tree_iterator<__value_type<_Key, _Key>, *mut __tree_node<__value_type<_Key, _Key>, pair<_Key, _Key>>>,
    > {
        __map_iterator::<
            __tree_iterator<__value_type<_Key, _Key>, *mut __tree_node<__value_type<_Key, _Key>, pair<_Key, _Key>>>,
        >::from___value_type(__tree::<
            __value_type<_Key, _Key>,
            __map_value_compare<_Key, pair<_Key, _Key>, less<_Key>>,
            allocator<pair<_Key, _Key>>,
        >::end::<__tree_node<__value_type<_Key, _Key>, pair<_Key, _Key>>>(
            &raw mut (*this).__tree
        ))
    }

    #[inline]
    pub unsafe fn end_const_2(
        this: *const Self,
    ) -> __map_const_iterator<
        __tree_const_iterator<__value_type<_Key, _Key>, *mut __tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>,
    > {
        __map_const_iterator::<
            __tree_const_iterator<
                __value_type<_Key, _Key>,
                *mut __tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>,
            >,
        >::from___value_type(__tree::<
            __value_type<_Key, _Key>,
            __map_value_compare<_Key, pair<_Key, _Key>, less<_Key>>,
            allocator<pair<_Key, _Key>>,
        >::end_const::<__tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>(
            &raw const (*this).__tree
        ))
    }

    #[inline]
    pub unsafe fn erase_k_3(this: *mut Self, __k: *const _Key) -> usize
    where
        __tree<
            __value_type<_Key, _Key>,
            __map_value_compare<_Key, pair<_Key, _Key>, less<_Key>>,
            allocator<pair<_Key, _Key>>,
        >: FindEqual<_Key, (), ()>,
    {
        __tree::<
            __value_type<_Key, _Key>,
            __map_value_compare<_Key, pair<_Key, _Key>, less<_Key>>,
            allocator<pair<_Key, _Key>>,
        >::__erase_unique::<
            _Key,
            __tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>,
            allocator<__tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>,
        >(&raw mut (*this).__tree, __k)
    }

    #[inline]
    pub unsafe fn find_const_2(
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
        __map_const_iterator::<
            __tree_const_iterator<
                __value_type<_Key, _Key>,
                *mut __tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>,
            >,
        >::from___value_type(__tree::<
            __value_type<_Key, _Key>,
            __map_value_compare<_Key, pair<_Key, _Key>, less<_Key>>,
            allocator<pair<_Key, _Key>>,
        >::find_const::<_Key, __tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>(
            &raw const (*this).__tree,
            __k,
        ))
    }

    #[cfg(feature = "v8")]
    pub unsafe fn index_5(this: *mut Self, __k: *const _Key) -> *mut _Key
    where
        unique_ptr_2<
            __tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>,
            __tree_node_destructor<allocator<__tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>>,
        >: rt::Destroy,
        __tree<
            __value_type<_Key, _Key>,
            __map_value_compare<_Key, pair<_Key, _Key>, less<_Key>>,
            allocator<pair<_Key, _Key>>,
        >: FindEqual<_Key, (), ()>,
        allocator_traits<allocator<__tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>>: Construct_2<
                allocator<__tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>,
                pair<_Key, _Key>,
                piecewise_construct_t,
                tuple<*const _Key>,
                tuple_5,
                *const piecewise_construct_t,
                tuple<*const _Key>,
                tuple_5,
            >,
    {
        &raw mut (*__tree_iterator::<
            __value_type<_Key, _Key>,
            *mut __tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>,
        >::arrow(
            &__tree::<
                __value_type<_Key, _Key>,
                __map_value_compare<_Key, pair<_Key, _Key>, less<_Key>>,
                allocator<pair<_Key, _Key>>,
            >::__emplace_unique_piecewise_construct_t_tuple_3::<
                piecewise_construct_t,
                *const _Key,
                tuple_5,
                __tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>,
                tuple_5,
                (),
                (),
                (),
            >(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT,
                &mut forward_as_tuple_10::<*const _Key>(__k),
                forward_as_tuple_2(),
            )
            .first,
        ))
        .second
    }

    #[cfg(feature = "v8")]
    pub unsafe fn index_move_3(this: *mut Self, __k: *mut _Key) -> *mut _Key
    where
        unique_ptr_2<
            __tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>,
            __tree_node_destructor<allocator<__tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>>,
        >: rt::Destroy,
        __tree<
            __value_type<_Key, _Key>,
            __map_value_compare<_Key, pair<_Key, _Key>, less<_Key>>,
            allocator<pair<_Key, _Key>>,
        >: FindEqual<_Key, (), ()>,
        allocator_traits<allocator<__tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>>: Construct_2<
                allocator<__tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>,
                pair<_Key, _Key>,
                piecewise_construct_t,
                tuple<*mut _Key>,
                tuple_5,
                *const piecewise_construct_t,
                tuple<*mut _Key>,
                tuple_5,
            >,
    {
        &raw mut (*__tree_iterator::<
            __value_type<_Key, _Key>,
            *mut __tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>,
        >::arrow(
            &__tree::<
                __value_type<_Key, _Key>,
                __map_value_compare<_Key, pair<_Key, _Key>, less<_Key>>,
                allocator<pair<_Key, _Key>>,
            >::__emplace_unique_piecewise_construct_t_tuple_3::<
                piecewise_construct_t,
                *mut _Key,
                tuple_5,
                __tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>,
                tuple_5,
                (),
                (),
                (),
            >(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT,
                &mut forward_as_tuple::<*mut _Key>(__k),
                forward_as_tuple_2(),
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
        >: CopyConstructTree<__tree_node<__value_type<*mut Node, _Tp>, pair<*mut Node, _Tp>>, ()>,
    {
        __tree_2::<
            __value_type<*mut Node, _Tp>,
            __map_value_compare<*mut Node, pair<*mut Node, _Tp>, less<*mut Node>>,
            ZoneAllocator<pair<*mut Node, _Tp>>,
            ZoneAllocator<__tree_node<__value_type<*mut Node, _Tp>, pair<*mut Node, _Tp>>>,
        >::construct_copy(&raw mut (*this).__tree, &raw const (*__m).__tree);
    }

    pub unsafe fn index_node(this: *mut Self, __k: *const *mut Node) -> *mut _Tp
    where
        unique_ptr_2<
            __tree_node<__value_type<*mut Node, _Tp>, pair<*mut Node, _Tp>>,
            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<*mut Node, _Tp>, pair<*mut Node, _Tp>>>>,
        >: rt::Destroy,
        __tree_2<
            __value_type<*mut Node, _Tp>,
            __map_value_compare<*mut Node, pair<*mut Node, _Tp>, less<*mut Node>>,
            ZoneAllocator<pair<*mut Node, _Tp>>,
            ZoneAllocator<__tree_node<__value_type<*mut Node, _Tp>, pair<*mut Node, _Tp>>>,
        >: ConstructNode_2<
                *const *mut Node,
                tuple_5,
                unique_ptr_2<
                    __tree_node<__value_type<*mut Node, _Tp>, pair<*mut Node, _Tp>>,
                    __tree_node_destructor<
                        ZoneAllocator<__tree_node<__value_type<*mut Node, _Tp>, pair<*mut Node, _Tp>>>,
                    >,
                >,
                tuple<*const *mut Node>,
            >,
    {
        &raw mut (*__tree_iterator::<
            __value_type<*mut Node, _Tp>,
            *mut __tree_node<__value_type<*mut Node, _Tp>, pair<*mut Node, _Tp>>,
        >::arrow(
            &__tree_2::<
                __value_type<*mut Node, _Tp>,
                __map_value_compare<*mut Node, pair<*mut Node, _Tp>, less<*mut Node>>,
                ZoneAllocator<pair<*mut Node, _Tp>>,
                ZoneAllocator<__tree_node<__value_type<*mut Node, _Tp>, pair<*mut Node, _Tp>>>,
            >::__emplace_unique_tuple::<
                *const *mut Node,
                tuple_5,
                __map_value_compare<*mut Node, pair<*mut Node, _Tp>, LessVoid>,
                __lazy_synth_three_way_comparator<
                    __map_value_compare<*mut Node, pair<*mut Node, _Tp>, LessVoid>,
                    *mut Node,
                    pair<*mut Node, _Tp>,
                    utility::__lazy_synth_three_way_comparator<LessVoid, *mut Node>,
                >,
                unique_ptr_2<
                    __tree_node<__value_type<*mut Node, _Tp>, pair<*mut Node, _Tp>>,
                    __tree_node_destructor<
                        ZoneAllocator<__tree_node<__value_type<*mut Node, _Tp>, pair<*mut Node, _Tp>>>,
                    >,
                >,
            >(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_10::<*const *mut Node>(__k),
                &mut forward_as_tuple_2(),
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
        __tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >::construct_move(&raw mut (*this).__tree, &raw mut (*__m).__tree);
    }

    #[inline]
    pub unsafe fn construct_with_il(this: *mut Self, __il: initializer_list<pair<_Key, _Tp>>, __comp: less<_Key>)
    where
        Self: Insert<*const pair<_Key, _Tp>>,
    {
        __tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >::construct(
            &raw mut (*this).__tree, __map_value_compare::<_Key, pair<_Key, _Tp>, less<_Key>>::from_c(__comp)
        );
        <Self as Insert<*const pair<_Key, _Tp>>>::insert(this, __il.begin(), __il.end());
    }

    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        _Tp: Destroy<(), (), (), 0, 0, 0>,
    {
        __tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >::destroy(&raw mut (*this).__tree);
    }

    #[inline]
    pub unsafe fn destroy_7(this: *mut Self)
    where
        _Key: Destroy<(), (), (), 0, 0, 0>,
    {
        __tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >::destroy_9(&raw mut (*this).__tree);
    }

    #[inline]
    pub unsafe fn begin_3(
        this: *mut Self,
    ) -> __map_iterator<
        __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
    > {
        __map_iterator::<
            __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >::from___value_type(__tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >::begin::<__tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>(
            &raw mut (*this).__tree
        ))
    }

    #[inline]
    pub unsafe fn begin_const_3(
        this: *const Self,
    ) -> __map_const_iterator<
        __tree_const_iterator<__value_type<_Key, _Tp>, *mut __tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
    > {
        __map_const_iterator::<
            __tree_const_iterator<
                __value_type<_Key, _Tp>,
                *mut __tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            >,
        >::from___value_type(__tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >::begin_const::<__tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>(
            &raw const (*this).__tree
        ))
    }

    #[inline]
    pub unsafe fn end_3(
        this: *mut Self,
    ) -> __map_iterator<
        __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
    > {
        __map_iterator::<
            __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >::from___value_type(__tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >::end::<__tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>(
            &raw mut (*this).__tree
        ))
    }

    #[inline]
    pub unsafe fn end_const_3(
        this: *const Self,
    ) -> __map_const_iterator<
        __tree_const_iterator<__value_type<_Key, _Tp>, *mut __tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
    > {
        __map_const_iterator::<
            __tree_const_iterator<
                __value_type<_Key, _Tp>,
                *mut __tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            >,
        >::from___value_type(__tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >::end_const::<__tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>(
            &raw const (*this).__tree
        ))
    }

    #[inline]
    pub unsafe fn rbegin_const(
        this: *const Self,
    ) -> reverse_iterator<
        __map_const_iterator<
            __tree_const_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >,
    > {
        reverse_iterator::<
            __map_const_iterator<
                __tree_const_iterator<
                    __value_type<_Key, _Tp>,
                    *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
                >,
            >,
        >::new(Self::end_const(this))
    }

    #[inline]
    pub unsafe fn cbegin(
        this: *const Self,
    ) -> __map_const_iterator<
        __tree_const_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
    > {
        Self::begin_const(this)
    }

    #[inline]
    pub unsafe fn cend<T: Copy>(
        this: *const Self,
    ) -> __map_const_iterator<__tree_const_iterator<__value_type<_Key, _Tp>, *mut T>>
    where
        Self: small_vector::End<*const Self, __map_const_iterator<__tree_const_iterator<__value_type<_Key, _Tp>, *mut T>>>,
    {
        <Self as small_vector::End<
            *const Self,
            __map_const_iterator<__tree_const_iterator<__value_type<_Key, _Tp>, *mut T>>,
        >>::end(this)
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >::size(&raw const (*this).__tree)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_move<T: Copy>(
        this: *mut Self,
        __args: *mut _Key,
        __args_2: *mut _Tp,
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
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >: FindEqual<_Key, (), ()>,
        allocator_traits<allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>: memory::Construct<
                allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
                pair<_Key, _Tp>,
                _Key,
                *mut _Tp,
                *mut T,
                _Tp,
            >,
    {
        pair::<
            __map_iterator<
                __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
            >,
            bool,
        >::from_pair_move::<
            __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >(__tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >::__emplace_unique_move::<T>(&raw mut (*this).__tree, __args, __args_2))
    }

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
        __tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >: FindEqual<_Key, (), ()>,
        allocator_traits<allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>: memory::Construct<
                allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
                pair<_Key, _Tp>,
                _Key,
                *mut _Args1,
                *mut _Key,
                _Args1,
            >,
    {
        pair::<
            __map_iterator<
                __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
            >,
            bool,
        >::from_pair_move::<
            __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >(__tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >::__emplace_unique_ref_move::<_Args1>(&raw mut (*this).__tree, __args, __args_2))
    }

    #[inline]
    pub unsafe fn emplace<T: Copy, U: Copy, V: Copy, _Args0: Copy, _Args1: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        __args: T,
        __args_2: U,
    ) -> pair<__map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut V>>, bool>
    where
        __tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >: EmplaceUnique<T, U, _Key, _Tp, V, _Args0, _Args1, W, X, Y>,
    {
        pair::<__map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut V>>, bool>::from_pair_move::<
            __tree_iterator<__value_type<_Key, _Tp>, *mut V>,
        >(<__tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        > as EmplaceUnique<T, U, _Key, _Tp, V, _Args0, _Args1, W, X, Y>>::__emplace_unique(
            &raw mut (*this).__tree,
            __args,
            __args_2,
        ))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_ref<T: Copy, _Args1: Copy>(
        this: *mut Self,
        __args: *mut _Key,
        __args_2: *mut _Tp,
    ) -> pair<__map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut T>>, bool>
    where
        unique_ptr_2<T, __tree_node_destructor<allocator<T>>>: rt::Destroy,
        __tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >: FindEqual<_Key, (), ()>,
        T: Construct_3<allocator<T>, _Key, _Tp, allocator<T>, *mut _Key, _Args1>,
    {
        pair::<__map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut T>>, bool>::from_pair_move::<
            __tree_iterator<__value_type<_Key, _Tp>, *mut T>,
        >(__tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >::__emplace_unique_ref::<T, _Args1>(&raw mut (*this).__tree, __args, __args_2))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn insert(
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
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >: FindEqual<_Key, (), ()>
            + ConstructNode<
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
        >::from_pair_move::<
            __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >(__tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >::__emplace_unique::<
            *mut pair<_Key, _Tp>,
            __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            pair<_Key, _Tp>,
            _Key,
            (),
            (),
            unique_ptr_2<
                __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
                __tree_node_destructor<allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
            >,
        >(&raw mut (*this).__tree, __p))
    }

    #[inline]
    pub unsafe fn insert_v<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        __v: *const pair<_Key, _Tp>,
    ) -> pair<__map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut T>>, bool>
    where
        __tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >: EmplaceUnique_5<_Key, _Tp, T, *const pair<_Key, _Tp>, U, V>,
    {
        pair::<__map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut T>>, bool>::from_pair_move::<
            __tree_iterator<__value_type<_Key, _Tp>, *mut T>,
        >(<__tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        > as EmplaceUnique_5<_Key, _Tp, T, *const pair<_Key, _Tp>, U, V>>::__emplace_unique(
            &raw mut (*this).__tree,
            __v,
        ))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn insert_pair_move<T: Copy>(
        this: *mut Self,
        __v: *mut pair<_Key, _Tp>,
    ) -> pair<__map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut T>>, bool>
    where
        unique_ptr_2<T, __tree_node_destructor<allocator<T>>>: rt::Destroy,
        __tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >: FindEqual<_Key, (), ()>
            + ConstructNode<pair<_Key, _Tp>, unique_ptr_2<T, __tree_node_destructor<allocator<T>>>, pair<_Key, _Tp>>,
    {
        pair::<__map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut T>>, bool>::from_pair_move::<
            __tree_iterator<__value_type<_Key, _Tp>, *mut T>,
        >(__tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >::__emplace_unique_pair::<T, ()>(&raw mut (*this).__tree, __v))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn insert_2<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        __v: *mut pair<_Key, _Tp>,
    ) -> pair<__map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut T>>, bool>
    where
        unique_ptr_2<T, __tree_node_destructor<allocator<T>>>: rt::Destroy,
        __tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >: FindEqual<_Key, U, V>
            + ConstructNode<*mut pair<_Key, _Tp>, unique_ptr_2<T, __tree_node_destructor<allocator<T>>>, pair<_Key, _Tp>>,
    {
        pair::<__map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut T>>, bool>::from_pair_move::<
            __tree_iterator<__value_type<_Key, _Tp>, *mut T>,
        >(__tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >::__emplace_unique::<
            *mut pair<_Key, _Tp>,
            T,
            pair<_Key, _Tp>,
            _Key,
            U,
            V,
            unique_ptr_2<T, __tree_node_destructor<allocator<T>>>,
        >(&raw mut (*this).__tree, __v))
    }

    #[inline]
    pub unsafe fn try_emplace<_Args0: Copy>(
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
        __tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >: FindEqual<_Key, (), ()>
            + ConstructNode_2<
                *const _Key,
                tuple<*mut _Args0>,
                unique_ptr_2<
                    __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
                    __tree_node_destructor<allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
                >,
                tuple<*const _Key>,
            >,
    {
        pair::<
            __map_iterator<
                __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
            >,
            bool,
        >::from_pair_move::<
            __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >(__tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >::__emplace_unique_piecewise_construct_t_tuple_3::<
            *const piecewise_construct_t,
            *const _Key,
            *mut tuple<*mut _Args0>,
            __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            tuple<*mut _Args0>,
            (),
            (),
            unique_ptr_2<
                __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
                __tree_node_destructor<allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
            >,
        >(
            &raw mut (*this).__tree,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple_10::<*const _Key>(__k),
            &mut forward_as_tuple::<*mut _Args0>(__args),
        ))
    }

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
        _Tp: Destroy<(), (), (), 0, 0, 0>,
    {
        __map_iterator::<
            __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >::from___value_type(
            __tree::<
                __value_type<_Key, _Tp>,
                __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
                allocator<pair<_Key, _Tp>>,
            >::erase_tree_const_iterator(
                &raw mut (*this).__tree,
                __tree_const_iterator::<
                    __value_type<_Key, _Tp>,
                    *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
                >::from___tree_iterator(__p.__i),
            ),
        )
    }

    #[inline]
    pub unsafe fn erase_tree_iterator<T: Copy>(
        this: *mut Self,
        __p: __map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut T>>,
    ) -> __map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut T>> {
        __map_iterator::<__tree_iterator<__value_type<_Key, _Tp>, *mut T>>::from___value_type(__tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >::erase::<T, allocator<T>>(
            &raw mut (*this).__tree,
            __tree_const_iterator::<__value_type<_Key, _Tp>, *mut T>::from___tree_iterator(__p.__i),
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
        _Key: Destroy<(), (), (), 0, 0, 0>,
    {
        __map_iterator::<
            __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >::from___value_type(
            __tree::<
                __value_type<_Key, _Tp>,
                __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
                allocator<pair<_Key, _Tp>>,
            >::erase_value_type___tree_const_iterator_2(
                &raw mut (*this).__tree,
                __tree_const_iterator::<
                    __value_type<_Key, _Tp>,
                    *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
                >::from___tree_iterator(__p.__i),
            ),
        )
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
        _Tp: Destroy<(), (), (), 0, 0, 0>,
        _Key: Destroy<(), (), (), 0, 0, 0>,
    {
        __map_iterator::<
            __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >::from___value_type(
            __tree::<
                __value_type<_Key, _Tp>,
                __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
                allocator<pair<_Key, _Tp>>,
            >::erase_value_type___tree_const_iterator_3(
                &raw mut (*this).__tree,
                __tree_const_iterator::<
                    __value_type<_Key, _Tp>,
                    *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
                >::from___tree_iterator(__p.__i),
            ),
        )
    }

    #[inline]
    pub unsafe fn erase_k(this: *mut Self, __k: *const _Key) -> usize
    where
        __tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >: FindEqual<_Key, (), ()>,
    {
        __tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >::__erase_unique::<
            _Key,
            __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >(&raw mut (*this).__tree, __k)
    }

    #[inline]
    pub unsafe fn erase_k_2(this: *mut Self, __k: *const _Key) -> usize
    where
        __tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >: FindEqual<_Key, (), ()>,
        _Tp: Destroy<(), (), (), 0, 0, 0>,
    {
        __tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >::__erase_unique_3::<_Key>(&raw mut (*this).__tree, __k)
    }

    #[inline]
    pub unsafe fn erase_k_5(this: *mut Self, __k: *const _Key) -> usize
    where
        __tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >: FindEqual<_Key, (), ()>,
        _Tp: Destroy<(), (), (), 0, 0, 0>,
        _Key: Destroy<(), (), (), 0, 0, 0>,
    {
        __tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >::__erase_unique_5(&raw mut (*this).__tree, __k)
    }

    #[inline]
    pub unsafe fn clear_2(this: *mut Self) {
        __tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >::clear(&raw mut (*this).__tree);
    }

    #[inline]
    pub unsafe fn clear_3(this: *mut Self)
    where
        _Key: Destroy<(), (), (), 0, 0, 0>,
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
        _Tp: Destroy<(), (), (), 0, 0, 0>,
        _Key: Destroy<(), (), (), 0, 0, 0>,
    {
        __tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >::clear_5(&raw mut (*this).__tree);
    }

    #[inline]
    pub unsafe fn find_2(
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
        __map_iterator::<
            __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >::from___value_type(__tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >::find::<_Key, __tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>, (), ()>(
            &raw mut (*this).__tree, __k
        ))
    }

    #[inline]
    pub unsafe fn find_3(
        this: *mut Self,
        __k: *const _Key,
    ) -> __map_iterator<
        __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
    >
    where
        __tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >: FindEqual<
                _Key,
                __map_value_compare<_Key, pair<_Key, _Tp>, LessVoid>,
                __lazy_synth_three_way_comparator<
                    __map_value_compare<_Key, pair<_Key, _Tp>, LessVoid>,
                    _Key,
                    pair<_Key, _Tp>,
                    utility::__lazy_synth_three_way_comparator<LessVoid, _Key>,
                >,
            >,
    {
        __map_iterator::<
            __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >::from___value_type(__tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >::find::<
            _Key,
            __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __map_value_compare<_Key, pair<_Key, _Tp>, LessVoid>,
            __lazy_synth_three_way_comparator<
                __map_value_compare<_Key, pair<_Key, _Tp>, LessVoid>,
                _Key,
                pair<_Key, _Tp>,
                utility::__lazy_synth_three_way_comparator<LessVoid, _Key>,
            >,
        >(&raw mut (*this).__tree, __k))
    }

    #[inline]
    pub unsafe fn find_const(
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
        __map_const_iterator::<
            __tree_const_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >::from___value_type(__tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >::find_const::<_Key, __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>(
            &raw const (*this).__tree, __k
        ))
    }

    #[inline]
    pub unsafe fn upper_bound<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        __k: *const _Key,
    ) -> __map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut T>>
    where
        __tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >: UpperBoundUnique_2<_Key, __value_type<_Key, _Tp>, T, U, V>,
    {
        __map_iterator::<__tree_iterator<__value_type<_Key, _Tp>, *mut T>>::from___value_type(<__tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        > as UpperBoundUnique_2<
            _Key,
            __value_type<_Key, _Tp>,
            T,
            U,
            V,
        >>::__upper_bound_unique(
            &raw mut (*this).__tree,
            __k,
        ))
    }

    #[cfg(feature = "torque_base")]
    pub unsafe fn index_2(this: *mut Self, __k: *const _Key) -> *mut _Tp
    where
        unique_ptr_2<
            __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __lazy_compare_result<LessVoid, _Key>: Less_3 + Greater_3,
        _Tp: scope::New,
    {
        &raw mut (*__tree_iterator::<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>::arrow(&__tree::<__value_type<_Key, _Tp>, __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>, allocator<pair<_Key, _Tp>>>::__emplace_unique_piecewise_construct_t_tuple(&raw mut (*this).__tree, PIECEWISE_CONSTRUCT_STATIC.p(), &mut forward_as_tuple_10::<*const _Key>(__k), &mut forward_as_tuple_2()).first)).second
    }

    #[cfg(feature = "torque_base")]
    pub unsafe fn index_3(this: *mut Self, __k: *const _Key) -> *mut _Tp
    where
        unique_ptr_2<
            __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __lazy_compare_result<LessVoid, _Key>: Less_3 + Greater_3,
        __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>: tree::Construct_2<
                _Key,
                allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
                tuple<*const _Key>,
            >,
    {
        &raw mut (*__tree_iterator::<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>::arrow(&__tree::<__value_type<_Key, _Tp>, __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>, allocator<pair<_Key, _Tp>>>::__emplace_unique_piecewise_construct_t_tuple_2(&raw mut (*this).__tree, PIECEWISE_CONSTRUCT_STATIC.p(), &mut forward_as_tuple_10::<*const _Key>(__k), &mut forward_as_tuple_2()).first)).second
    }

    #[cfg(feature = "v8")]
    pub unsafe fn index_4(this: *mut Self, __k: *const _Key) -> *mut _Tp
    where
        unique_ptr_2<
            __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >: FindEqual<_Key, (), ()>,
        allocator_traits<allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>: Construct_2<
                allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
                pair<_Key, _Tp>,
                piecewise_construct_t,
                tuple<*const _Key>,
                tuple_5,
                *const piecewise_construct_t,
                tuple<*const _Key>,
                tuple_5,
            >,
    {
        &raw mut (*__tree_iterator::<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>::arrow(&__tree::<__value_type<_Key, _Tp>, __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>, allocator<pair<_Key, _Tp>>>::__emplace_unique_piecewise_construct_t_tuple_3::<piecewise_construct_t, *const _Key, tuple_5, __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>, tuple_5, (), (), ()>(&raw mut (*this).__tree, PIECEWISE_CONSTRUCT, &mut forward_as_tuple_10::<*const _Key>(__k), forward_as_tuple_2()).first)).second
    }

    #[cfg(feature = "v8")]
    pub unsafe fn index_6(this: *mut Self, __k: *const _Key) -> *mut _Tp
    where
        unique_ptr_2<
            __tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __tree_node_destructor<allocator<__tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >: FindEqual<_Key, (), ()>,
        allocator_traits<allocator<__tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>: Construct_2<
                allocator<__tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
                pair<_Key, _Tp>,
                piecewise_construct_t,
                tuple<*const _Key>,
                tuple_5,
                *const piecewise_construct_t,
                tuple<*const _Key>,
                tuple_5,
            >,
    {
        &raw mut (*__tree_iterator::<
            __value_type<_Key, _Tp>,
            *mut __tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
        >::arrow(
            &__tree::<
                __value_type<_Key, _Tp>,
                __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
                allocator<pair<_Key, _Tp>>,
            >::__emplace_unique_piecewise_construct_t_tuple_3::<
                piecewise_construct_t,
                *const _Key,
                tuple_5,
                __tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
                tuple_5,
                (),
                (),
                (),
            >(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT,
                &mut forward_as_tuple_10::<*const _Key>(__k),
                forward_as_tuple_2(),
            )
            .first,
        ))
        .second
    }

    #[cfg(feature = "v8")]
    pub unsafe fn index_move(this: *mut Self, __k: *mut _Key) -> *mut _Tp
    where
        unique_ptr_2<
            __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >: FindEqual<_Key, (), ()>,
        allocator_traits<allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>: Construct_2<
                allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
                pair<_Key, _Tp>,
                piecewise_construct_t,
                tuple<*mut _Key>,
                tuple_5,
                *const piecewise_construct_t,
                tuple<*mut _Key>,
                tuple_5,
            >,
    {
        &raw mut (*__tree_iterator::<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>::arrow(&__tree::<__value_type<_Key, _Tp>, __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>, allocator<pair<_Key, _Tp>>>::__emplace_unique_piecewise_construct_t_tuple_3::<piecewise_construct_t, *mut _Key, tuple_5, __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>, tuple_5, (), (), ()>(&raw mut (*this).__tree, PIECEWISE_CONSTRUCT, &mut forward_as_tuple::<*mut _Key>(__k), forward_as_tuple_2()).first)).second
    }

    pub unsafe fn at_k(this: *mut Self, __k: *const _Key) -> *mut _Tp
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
        &raw mut (*__tree_node::<__value_type<_Key, _Tp>, pair<_Key, _Tp>>::__get_value(__static_fancy_pointer_cast::<
            __tree_node_base,
            __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
        >(*__child)))
        .second
    }
}

#[cfg(feature = "v8")]
impl<_Key: Copy, _Tp: Copy, T: Copy> MapPairZoneAllocator<_Key, _Tp, less<_Key>, T> {
    #[inline]
    pub unsafe fn assign<U: Copy>(this: *mut Self, __m: *const Self) -> *mut Self
    where
        __tree_2<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >: Assign_2<U>,
    {
        <__tree_2<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        > as Assign_2<U>>::assign(&raw mut (*this).__tree, &raw const (*__m).__tree);
        this
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, __m: *mut Self) {
        __tree_2::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >::construct_move(&raw mut (*this).__tree, &raw mut (*__m).__tree);
    }

    #[inline]
    pub unsafe fn insert_pair_3<U: Copy, V: Copy>(
        this: *mut Self,
        __v: *mut pair<_Key, _Tp>,
    ) -> pair<__map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut T>>, bool>
    where
        unique_ptr_2<T, __tree_node_destructor<ZoneAllocator<T>>>: rt::Destroy,
        __tree_2<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >: FindEqual<_Key, U, V>,
        T: tree::Construct<*mut ZoneAllocator<T>, pair<_Key, _Tp>, ZoneAllocator<T>, pair<_Key, _Tp>>,
    {
        pair::<__map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut T>>, bool>::from_pair_move::<
            __tree_iterator<__value_type<_Key, _Tp>, *mut T>,
        >(__tree_2::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >::__emplace_unique_6::<pair<_Key, _Tp>, U, V>(&raw mut (*this).__tree, __v))
    }

    pub unsafe fn index(this: *mut Self, __k: *const _Key) -> *mut _Tp
    where
        unique_ptr_2<T, __tree_node_destructor<ZoneAllocator<T>>>: rt::Destroy,
        T: GetValue<pair<_Key, _Tp>>,
        __tree_2<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >: FindEqual<_Key, (), ()>
            + ConstructNode_2<
                *const _Key,
                tuple_5,
                unique_ptr_2<T, __tree_node_destructor<ZoneAllocator<T>>>,
                tuple<*const _Key>,
            >,
    {
        &raw mut (*__tree_iterator::<__value_type<_Key, _Tp>, *mut T>::arrow(
            &__tree_2::<
                __value_type<_Key, _Tp>,
                __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
                ZoneAllocator<pair<_Key, _Tp>>,
                ZoneAllocator<T>,
            >::__emplace_unique_tuple::<
                *const _Key,
                tuple_5,
                (),
                (),
                unique_ptr_2<T, __tree_node_destructor<ZoneAllocator<T>>>,
            >(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_10::<*const _Key>(__k),
                &mut forward_as_tuple_2(),
            )
            .first,
        ))
        .second
    }

    pub unsafe fn index_move(this: *mut Self, __k: *mut _Key) -> *mut _Tp
    where
        unique_ptr_2<T, __tree_node_destructor<ZoneAllocator<T>>>: rt::Destroy,
        T: GetValue<pair<_Key, _Tp>>,
        __tree_2<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >: FindEqual<_Key, (), ()>
            + ConstructNode_2<
                *mut _Key,
                tuple_5,
                unique_ptr_2<T, __tree_node_destructor<ZoneAllocator<T>>>,
                tuple<*mut _Key>,
            >,
    {
        &raw mut (*__tree_iterator::<__value_type<_Key, _Tp>, *mut T>::arrow(
            &__tree_2::<
                __value_type<_Key, _Tp>,
                __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
                ZoneAllocator<pair<_Key, _Tp>>,
                ZoneAllocator<T>,
            >::__emplace_unique_tuple::<
                *mut _Key,
                tuple_5,
                unique_ptr_2<T, __tree_node_destructor<ZoneAllocator<T>>>,
                (),
                (),
            >(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple::<*mut _Key>(__k),
                &mut forward_as_tuple_2(),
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
        __tree_tree_deleter<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            allocator<pair<_Key, _Tp>>,
            allocator<T>,
        >: Call_4<T, U>,
    {
        __tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            allocator<pair<_Key, _Tp>>,
        >::destroy_2::<T, U>(&raw mut (*this).__tree);
    }

    #[inline]
    pub unsafe fn destroy_3(this: *mut Self)
    where
        _Tp: Destroy<(), (), (), 0, 0, 0>,
        _Key: Destroy<(), (), (), 0, 0, 0>,
    {
        __tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            allocator<pair<_Key, _Tp>>,
        >::destroy_5(&raw mut (*this).__tree);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn insert_pair<T: Copy, U: Copy>(
        this: *mut Self,
        __p: *mut pair<_Key, _Tp>,
    ) -> pair<__map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut T>>, bool>
    where
        unique_ptr_2<T, __tree_node_destructor<allocator<T>>>: rt::Destroy,
        __tree<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            allocator<pair<_Key, _Tp>>,
        >: FindEqual<_Key, U, ()>
            + ConstructNode<pair<_Key, _Tp>, unique_ptr_2<T, __tree_node_destructor<allocator<T>>>, pair<_Key, _Tp>>,
    {
        pair::<__map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut T>>, bool>::from_pair_move::<
            __tree_iterator<__value_type<_Key, _Tp>, *mut T>,
        >(__tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            allocator<pair<_Key, _Tp>>,
        >::__emplace_unique_pair::<T, U>(&raw mut (*this).__tree, __p))
    }

    pub unsafe fn index(this: *mut Self, __k: *const _Key) -> *mut _Tp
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
            + ConstructNode_2<
                *const _Key,
                tuple_5,
                unique_ptr_2<
                    __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
                    __tree_node_destructor<allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
                >,
                tuple<*const _Key>,
            >,
    {
        &raw mut (*__tree_iterator::<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>::arrow(&__tree::<__value_type<_Key, _Tp>, __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>, allocator<pair<_Key, _Tp>>>::__emplace_unique_piecewise_construct_t_tuple_3::<*const piecewise_construct_t, *const _Key, *mut tuple_5, __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>, tuple_5, (), (), unique_ptr_2<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>, __tree_node_destructor<allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>>>(&raw mut (*this).__tree, PIECEWISE_CONSTRUCT_STATIC.p(), &mut forward_as_tuple_10::<*const _Key>(__k), &mut forward_as_tuple_2()).first)).second
    }

    pub unsafe fn index_move_2(this: *mut Self, __k: *mut _Key) -> *mut _Tp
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
            + ConstructNode_2<
                *mut _Key,
                tuple_5,
                unique_ptr_2<
                    __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
                    __tree_node_destructor<allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
                >,
                tuple<*mut _Key>,
            >,
    {
        &raw mut (*__tree_iterator::<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>::arrow(&__tree::<__value_type<_Key, _Tp>, __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>, allocator<pair<_Key, _Tp>>>::__emplace_unique_piecewise_construct_t_tuple_3::<*const piecewise_construct_t, *mut _Key, *mut tuple_5, __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>, tuple_5, unique_ptr_2<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>, __tree_node_destructor<allocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>>, (), ()>(&raw mut (*this).__tree, PIECEWISE_CONSTRUCT_STATIC.p(), &mut forward_as_tuple::<*mut _Key>(__k), &mut forward_as_tuple_2()).first)).second
    }
}

#[cfg(feature = "v8")]
impl<_Key: Copy, _Tp: Copy, _Compare: Copy>
    MapPairZoneAllocator<_Key, _Tp, _Compare, __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>
{
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        __tree_2::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >::destroy::<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>(&raw mut (*this).__tree);
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __tree_2::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >::size(&raw const (*this).__tree)
            == 0
    }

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
        __tree_2<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >: FindEqual<_Key, T, U>,
    {
        pair::<
            __map_iterator<
                __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
            >,
            bool,
        >::from_pair_move::<
            __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >(__tree_2::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >::__emplace_unique_pair_move::<T, U>(&raw mut (*this).__tree, __p))
    }

    #[inline]
    pub unsafe fn insert<_Pp: Copy, T: Copy, U: Copy>(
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
        __tree_2<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >: FindEqual<_Key, T, U>
            + ConstructNode<
                *mut pair<_Key, _Tp>,
                unique_ptr_2<
                    __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
                    __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
                >,
                _Pp,
            >,
    {
        pair::<
            __map_iterator<
                __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
            >,
            bool,
        >::from_pair_move::<
            __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >(__tree_2::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >::__emplace_unique::<
            *mut pair<_Key, _Tp>,
            _Pp,
            _Key,
            T,
            U,
            unique_ptr_2<
                __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
                __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
            >,
        >(&raw mut (*this).__tree, __p))
    }

    #[inline]
    pub unsafe fn insert_2<T: Copy, _Pp: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        __p: *mut pair<_Key, T>,
    ) -> pair<
        __map_iterator<
            __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >,
        bool,
    >
    where
        __tree_2<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >: EmplaceUnique_4<_Key, T, _Tp, __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>, _Pp, U, V>,
    {
        pair::<__map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>, bool>::from_pair_move::<__tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>(<__tree_2<__value_type<_Key, _Tp>, __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>, ZoneAllocator<pair<_Key, _Tp>>, ZoneAllocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>> as EmplaceUnique_4<_Key, T, _Tp, __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>, _Pp, U, V>>::__emplace_unique(&raw mut (*this).__tree, __p))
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
        __tree_2<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >: FindEqual<_Key, T, U>
            + ConstructNode<
                *mut pair<_Key, _Tp>,
                unique_ptr_2<
                    __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
                    __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
                >,
                pair<_Key, _Tp>,
            >,
    {
        pair::<
            __map_iterator<
                __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
            >,
            bool,
        >::from_pair_move::<
            __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >(__tree_2::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >::__emplace_unique::<
            *mut pair<_Key, _Tp>,
            pair<_Key, _Tp>,
            _Key,
            T,
            U,
            unique_ptr_2<
                __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
                __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
            >,
        >(&raw mut (*this).__tree, __v))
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
        __map_iterator::<
            __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >::from___value_type(
            __tree_2::<
                __value_type<_Key, _Tp>,
                __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
                ZoneAllocator<pair<_Key, _Tp>>,
                ZoneAllocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
            >::erase(
                &raw mut (*this).__tree,
                __tree_const_iterator::<
                    __value_type<_Key, _Tp>,
                    *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
                >::from___tree_iterator(__p.__i),
            ),
        )
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        __tree_2::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >::clear(&raw mut (*this).__tree);
    }
}

#[cfg(feature = "v8")]
impl<_Key: Copy, _Tp: Copy>
    MapPairZoneAllocator<_Key, _Tp, less<_Key>, __tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>
{
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self) {
        __tree_2::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<__tree_node_2<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >::destroy_2(&raw mut (*this).__tree);
    }
}

impl<_Key: Copy, T: Copy>
    map<_Key, vector<T, allocator<T>>, less<_Key>, allocator<pair<_Key, vector<T, allocator<T>>>>>
{
    #[inline]
    pub unsafe fn destroy_5(this: *mut Self)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        __tree::<
            __value_type<_Key, vector<T, allocator<T>>>,
            __map_value_compare<_Key, pair<_Key, vector<T, allocator<T>>>, less<_Key>>,
            allocator<pair<_Key, vector<T, allocator<T>>>>,
        >::destroy_7(&raw mut (*this).__tree);
    }
}

impl<_Key: Copy, T: Copy>
    map<_Key, unique_ptr<T, default_delete<T>>, less<_Key>, allocator<pair<_Key, unique_ptr<T, default_delete<T>>>>>
{
    #[inline]
    pub unsafe fn destroy_6(this: *mut Self)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        __tree::<
            __value_type<_Key, unique_ptr<T, default_delete<T>>>,
            __map_value_compare<_Key, pair<_Key, unique_ptr<T, default_delete<T>>>, less<_Key>>,
            allocator<pair<_Key, unique_ptr<T, default_delete<T>>>>,
        >::destroy_8(&raw mut (*this).__tree);
    }

    #[inline]
    pub unsafe fn destroy_11(this: *mut Self)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
        _Key: Destroy<(), (), (), 0, 0, 0>,
    {
        __tree::<
            __value_type<_Key, unique_ptr<T, default_delete<T>>>,
            __map_value_compare<_Key, pair<_Key, unique_ptr<T, default_delete<T>>>, less<_Key>>,
            allocator<pair<_Key, unique_ptr<T, default_delete<T>>>>,
        >::destroy_13(&raw mut (*this).__tree);
    }

    #[inline]
    pub unsafe fn erase_k_4(this: *mut Self, __k: *const _Key) -> usize
    where
        __tree<
            __value_type<_Key, unique_ptr<T, default_delete<T>>>,
            __map_value_compare<_Key, pair<_Key, unique_ptr<T, default_delete<T>>>, less<_Key>>,
            allocator<pair<_Key, unique_ptr<T, default_delete<T>>>>,
        >: FindEqual<_Key, (), ()>,
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        __tree::<
            __value_type<_Key, unique_ptr<T, default_delete<T>>>,
            __map_value_compare<_Key, pair<_Key, unique_ptr<T, default_delete<T>>>, less<_Key>>,
            allocator<pair<_Key, unique_ptr<T, default_delete<T>>>>,
        >::__erase_unique_4(&raw mut (*this).__tree, __k)
    }

    #[inline]
    pub unsafe fn clear_4(this: *mut Self)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
        _Key: Destroy<(), (), (), 0, 0, 0>,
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
        PairStringBasicStringModuleType,
        Global<T>,
        less<PairStringBasicStringModuleType>,
        allocator<pair<PairStringBasicStringModuleType, Global<T>>>,
    >
{
    #[inline]
    pub unsafe fn destroy_8(this: *mut Self) {
        __tree::<
            __value_type<PairStringBasicStringModuleType, Global<T>>,
            __map_value_compare<
                PairStringBasicStringModuleType,
                pair<PairStringBasicStringModuleType, Global<T>>,
                less<PairStringBasicStringModuleType>,
            >,
            allocator<pair<PairStringBasicStringModuleType, Global<T>>>,
        >::destroy_10(&raw mut (*this).__tree);
    }

    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const PairStringBasicStringModuleType) -> usize {
        __tree::<
            __value_type<PairStringBasicStringModuleType, Global<T>>,
            __map_value_compare<
                PairStringBasicStringModuleType,
                pair<PairStringBasicStringModuleType, Global<T>>,
                less<PairStringBasicStringModuleType>,
            >,
            allocator<pair<PairStringBasicStringModuleType, Global<T>>>,
        >::__count_unique_string_pair(&raw const (*this).__tree, __k)
    }
}

impl<_Tp: Copy> map<basic_string<i8>, _Tp, less<basic_string<i8>>, allocator<pair<basic_string<i8>, _Tp>>> {
    #[inline]
    pub unsafe fn destroy_9(this: *mut Self) {
        __tree::<
            __value_type<basic_string<i8>, _Tp>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, _Tp>, less<basic_string<i8>>>,
            allocator<pair<basic_string<i8>, _Tp>>,
        >::destroy_11(&raw mut (*this).__tree);
    }

    #[inline]
    pub unsafe fn destroy_10(this: *mut Self)
    where
        _Tp: Destroy<(), (), (), 0, 0, 0>,
    {
        __tree::<
            __value_type<basic_string<i8>, _Tp>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, _Tp>, less<basic_string<i8>>>,
            allocator<pair<basic_string<i8>, _Tp>>,
        >::destroy_12(&raw mut (*this).__tree);
    }

    #[inline]
    pub unsafe fn at_i8<const N: usize>(this: *const Self, __arg: *const [i8; N]) -> *const _Tp {
        let __child = __tree::<
            __value_type<basic_string<i8>, _Tp>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, _Tp>, less<basic_string<i8>>>,
            allocator<pair<basic_string<i8>, _Tp>>,
        >::__find_equal::<[i8; N]>(&raw const (*this).__tree, __arg)
        .second;
        if (*__child).is_null() {
            __throw_out_of_range_2(c"map::at:  key not found".as_ptr());
        }
        &raw const (*__tree_node::<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>::__get_value(
            __static_fancy_pointer_cast::<
                __tree_node_base,
                __tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
            >(*__child),
        ))
        .second
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn emplace_string<_Args1: Copy>(
        this: *mut Self,
        __args: *const basic_string<i8>,
        __args_2: *mut _Tp,
    ) -> pair<
        __map_iterator<
            __tree_iterator<
                __value_type<basic_string<i8>, _Tp>,
                *mut __tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
            >,
        >,
        bool,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
            __tree_node_destructor<
                allocator<__tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>>,
            >,
        >: rt::Destroy,
        allocator_traits<allocator<__tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>>>:
            memory::Construct<
                    allocator<__tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>>,
                    pair<basic_string<i8>, _Tp>,
                    *const basic_string<i8>,
                    *mut _Tp,
                    *const basic_string<i8>,
                    _Args1,
                >,
    {
        pair::<
            __map_iterator<
                __tree_iterator<
                    __value_type<basic_string<i8>, _Tp>,
                    *mut __tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
                >,
            >,
            bool,
        >::from_pair_move::<
            __tree_iterator<
                __value_type<basic_string<i8>, _Tp>,
                *mut __tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
            >,
        >(__tree::<
            __value_type<basic_string<i8>, _Tp>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, _Tp>, less<basic_string<i8>>>,
            allocator<pair<basic_string<i8>, _Tp>>,
        >::__emplace_unique_string::<_Args1>(&raw mut (*this).__tree, __args, __args_2))
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn emplace_string_ref<T: Copy, _Args1: Copy, U: Copy>(
        this: *mut Self,
        __args: *mut basic_string<i8>,
        __args_2: T,
    ) -> pair<
        __map_iterator<
            __tree_iterator<
                __value_type<basic_string<i8>, _Tp>,
                *mut __tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
            >,
        >,
        bool,
    >
    where
        U: rt::Destroy
            + New_3<
                __tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
                __tree_node_destructor<
                    allocator<__tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>>,
                >,
            > + memory::Deref<
                __tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
                *mut __tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
            > + GetDeleter<
                __tree_node_destructor<
                    allocator<__tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>>,
                >,
            > + Get<__tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>>
            + Release<__tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>>,
        allocator_traits<allocator<__tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>>>:
            memory::Construct<
                    allocator<__tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>>,
                    pair<basic_string<i8>, _Tp>,
                    *mut basic_string<i8>,
                    T,
                    *mut basic_string<i8>,
                    _Args1,
                >,
    {
        pair::<
            __map_iterator<
                __tree_iterator<
                    __value_type<basic_string<i8>, _Tp>,
                    *mut __tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
                >,
            >,
            bool,
        >::from_pair_move::<
            __tree_iterator<
                __value_type<basic_string<i8>, _Tp>,
                *mut __tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
            >,
        >(__tree::<
            __value_type<basic_string<i8>, _Tp>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, _Tp>, less<basic_string<i8>>>,
            allocator<pair<basic_string<i8>, _Tp>>,
        >::__emplace_unique_string_ref::<T, _Args1, U>(&raw mut (*this).__tree, __args, __args_2))
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn insert_string_2<T: Copy>(
        this: *mut Self,
        __v: *mut pair<basic_string<i8>, _Tp>,
    ) -> pair<
        __map_iterator<
            __tree_iterator<
                __value_type<basic_string<i8>, _Tp>,
                *mut __tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
            >,
        >,
        bool,
    >
    where
        T: rt::Destroy
            + New_3<
                __tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
                __tree_node_destructor<
                    allocator<__tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>>,
                >,
            > + memory::Deref<
                __tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
                *mut __tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
            > + GetDeleter<
                __tree_node_destructor<
                    allocator<__tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>>,
                >,
            > + Get<__tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>>
            + Release<__tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>>,
        _Tp: ConstructCopy<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        pair::<
            __map_iterator<
                __tree_iterator<
                    __value_type<basic_string<i8>, _Tp>,
                    *mut __tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
                >,
            >,
            bool,
        >::from_pair_move::<
            __tree_iterator<
                __value_type<basic_string<i8>, _Tp>,
                *mut __tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
            >,
        >(__tree::<
            __value_type<basic_string<i8>, _Tp>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, _Tp>, less<basic_string<i8>>>,
            allocator<pair<basic_string<i8>, _Tp>>,
        >::__emplace_unique_string_pair_string_pair_move::<T>(&raw mut (*this).__tree, __v))
    }

    #[inline]
    pub unsafe fn insert_string_3<T: Copy>(
        this: *mut Self,
        __v: *mut pair<basic_string<i8>, _Tp>,
    ) -> pair<
        __map_iterator<
            __tree_iterator<
                __value_type<basic_string<i8>, _Tp>,
                *mut __tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
            >,
        >,
        bool,
    >
    where
        T: rt::Destroy
            + New_3<
                __tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
                __tree_node_destructor<
                    allocator<__tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>>,
                >,
            > + memory::Deref<
                __tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
                *mut __tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
            > + GetDeleter<
                __tree_node_destructor<
                    allocator<__tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>>,
                >,
            > + Get<__tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>>
            + Release<__tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>>,
        _Tp: ConstructCopy<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        pair::<
            __map_iterator<
                __tree_iterator<
                    __value_type<basic_string<i8>, _Tp>,
                    *mut __tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
                >,
            >,
            bool,
        >::from_pair_move::<
            __tree_iterator<
                __value_type<basic_string<i8>, _Tp>,
                *mut __tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
            >,
        >(__tree::<
            __value_type<basic_string<i8>, _Tp>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, _Tp>, less<basic_string<i8>>>,
            allocator<pair<basic_string<i8>, _Tp>>,
        >::__emplace_unique_string_pair_string_pair_move_2::<T>(&raw mut (*this).__tree, __v))
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn find_string(
        this: *mut Self,
        __k: *const basic_string<i8>,
    ) -> __map_iterator<
        __tree_iterator<
            __value_type<basic_string<i8>, _Tp>,
            *mut __tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
        >,
    > {
        __map_iterator::<
            __tree_iterator<
                __value_type<basic_string<i8>, _Tp>,
                *mut __tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
            >,
        >::from___value_type(__tree::<
            __value_type<basic_string<i8>, _Tp>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, _Tp>, less<basic_string<i8>>>,
            allocator<pair<basic_string<i8>, _Tp>>,
        >::find_string(&raw mut (*this).__tree, __k))
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn find_const_string(
        this: *const Self,
        __k: *const basic_string<i8>,
    ) -> __map_const_iterator<
        __tree_const_iterator<
            __value_type<basic_string<i8>, _Tp>,
            *mut __tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
        >,
    > {
        __map_const_iterator::<
            __tree_const_iterator<
                __value_type<basic_string<i8>, _Tp>,
                *mut __tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
            >,
        >::from___value_type(__tree::<
            __value_type<basic_string<i8>, _Tp>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, _Tp>, less<basic_string<i8>>>,
            allocator<pair<basic_string<i8>, _Tp>>,
        >::find_const_string(&raw const (*this).__tree, __k))
    }

    #[cfg(feature = "torque_base")]
    pub unsafe fn index_string(this: *mut Self, __k: *const basic_string<i8>) -> *mut _Tp
    where
        unique_ptr_2<
            __tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
            __tree_node_destructor<
                allocator<__tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>>,
            >,
        >: rt::Destroy,
        __tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>: tree::Construct_2<
                basic_string<i8>,
                allocator<__tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>>,
                tuple<*const basic_string<i8>>,
            >,
    {
        &raw mut (*__tree_iterator::<
            __value_type<basic_string<i8>, _Tp>,
            *mut __tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
        >::arrow(
            &__tree::<
                __value_type<basic_string<i8>, _Tp>,
                __map_value_compare<basic_string<i8>, pair<basic_string<i8>, _Tp>, less<basic_string<i8>>>,
                allocator<pair<basic_string<i8>, _Tp>>,
            >::__emplace_unique_piecewise_construct_t_string(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_10::<*const basic_string<i8>>(__k),
                &mut forward_as_tuple_2(),
            )
            .first,
        ))
        .second
    }

    #[cfg(feature = "torque_base")]
    pub unsafe fn index_string_2<T: Copy>(this: *mut Self, __k: *const basic_string<i8>) -> *mut _Tp
    where
        T: rt::Destroy
            + New_3<
                __tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
                __tree_node_destructor<
                    allocator<__tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>>,
                >,
            > + memory::Deref<
                __tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
                *mut __tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
            > + GetDeleter<
                __tree_node_destructor<
                    allocator<__tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>>,
                >,
            > + Get<__tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>>
            + Release<__tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>>,
        _Tp: json_parser::Construct,
    {
        &raw mut (*__tree_iterator::<
            __value_type<basic_string<i8>, _Tp>,
            *mut __tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
        >::arrow(
            &__tree::<
                __value_type<basic_string<i8>, _Tp>,
                __map_value_compare<basic_string<i8>, pair<basic_string<i8>, _Tp>, less<basic_string<i8>>>,
                allocator<pair<basic_string<i8>, _Tp>>,
            >::__emplace_unique_piecewise_construct_t_string_2::<T>(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_10::<*const basic_string<i8>>(__k),
                &mut forward_as_tuple_2(),
            )
            .first,
        ))
        .second
    }

    pub unsafe fn at_string(this: *const Self, __k: *const basic_string<i8>) -> *const _Tp {
        let __child = __tree::<
            __value_type<basic_string<i8>, _Tp>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, _Tp>, less<basic_string<i8>>>,
            allocator<pair<basic_string<i8>, _Tp>>,
        >::__find_equal::<basic_string<i8>>(&raw const (*this).__tree, __k)
        .second;
        if (*__child).is_null() {
            __throw_out_of_range_2(c"map::at:  key not found".as_ptr());
        }
        &raw const (*__tree_node::<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>::__get_value(
            __static_fancy_pointer_cast::<
                __tree_node_base,
                __tree_node<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
            >(*__child),
        ))
        .second
    }
}

#[cfg(feature = "torque_base")]
impl<T: Copy>
    map<SourceId, vector<T, allocator<T>>, less<SourceId>, allocator<pair<SourceId, vector<T, allocator<T>>>>>
{
    #[inline]
    pub unsafe fn destroy_12(this: *mut Self) {
        __tree::<
            __value_type<SourceId, vector<T, allocator<T>>>,
            __map_value_compare<SourceId, pair<SourceId, vector<T, allocator<T>>>, less<SourceId>>,
            allocator<pair<SourceId, vector<T, allocator<T>>>>,
        >::destroy_14(&raw mut (*this).__tree);
    }
}

impl MapStringBasicStringString {
    #[inline]
    pub unsafe fn begin_4(this: *mut Self) -> __map_iterator<TreeIteratorStringBasicStringConst> {
        __map_iterator::<TreeIteratorStringBasicStringConst>::from___value_type(TreeStringBasicStringString::begin::<
            __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
        >(&raw mut (*this).__tree))
    }
}

impl<_Key: Copy, _Tp: Copy, _Allocator: Copy> map<_Key, _Tp, less<_Key>, _Allocator> {
    #[inline]
    pub unsafe fn begin_const(
        this: *const Self,
    ) -> __map_const_iterator<
        __tree_const_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
    > {
        __map_const_iterator::<
            __tree_const_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >::from___value_type(__tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            _Allocator,
        >::begin_const::<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>(
            &raw const (*this).__tree
        ))
    }

    #[inline]
    pub unsafe fn end_const(
        this: *const Self,
    ) -> __map_const_iterator<
        __tree_const_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
    > {
        __map_const_iterator::<
            __tree_const_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >::from___value_type(__tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            _Allocator,
        >::end_const::<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>(
            &raw const (*this).__tree
        ))
    }

    #[inline]
    pub unsafe fn rbegin(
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
        >::new(Self::end(this))
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __tree::<__value_type<_Key, _Tp>, __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>, _Allocator>::size(
            &raw const (*this).__tree,
        ) == 0
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_2<T: Copy, _Args0: Copy, _Args1: Copy, U: Copy>(
        this: *mut Self,
        __args: *mut _Key,
        __args_2: *mut T,
    ) -> pair<
        __map_iterator<
            __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >,
        bool,
    >
    where
        unique_ptr_2<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>, __tree_node_destructor<U>>: rt::Destroy,
        __tree<__value_type<_Key, _Tp>, __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>, _Allocator>:
            FindEqual<_Key, (), ()>,
        U: Allocate<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        allocator_traits<U>: memory::Construct<U, pair<_Key, _Tp>, _Key, T, _Args0, _Args1>,
    {
        pair::<__map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>, bool>::from_pair_move::<__tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>(__tree::<__value_type<_Key, _Tp>, __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>, _Allocator>::__emplace_unique_2::<T, _Args0, _Args1, U>(&raw mut (*this).__tree, __args, __args_2))
    }

    #[inline]
    pub unsafe fn insert_first<_InputIterator: Copy, T: Copy, U: Copy>(
        this: *mut Self,
        __first: _InputIterator,
        __last: _InputIterator,
    ) where
        __tree<__value_type<_Key, _Tp>, __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>, _Allocator>:
            InsertRangeUnique<_InputIterator, T, U>,
    {
        <__tree<__value_type<_Key, _Tp>, __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>, _Allocator> as InsertRangeUnique<_InputIterator, T, U>>::__insert_range_unique(&raw mut (*this).__tree, __first, __last);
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
        __map_iterator::<
            __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >::from___value_type(__tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            _Allocator,
        >::__lower_bound_unique::<_Key, pair<_Key, _Tp>, T, U>(
            &raw mut (*this).__tree, __k
        ))
    }

    #[inline]
    pub unsafe fn upper_bound_const<T: Copy, U: Copy>(
        this: *const Self,
        __k: *const _Key,
    ) -> __map_const_iterator<__tree_const_iterator<__value_type<_Key, _Tp>, *mut T>>
    where
        __tree<__value_type<_Key, _Tp>, __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>, _Allocator>:
            UpperBoundUnique<_Key, __value_type<_Key, _Tp>, T, U>,
    {
        __map_const_iterator::<__tree_const_iterator<__value_type<_Key, _Tp>, *mut T>>::from___value_type(<__tree<__value_type<_Key, _Tp>, __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>, _Allocator> as UpperBoundUnique<_Key, __value_type<_Key, _Tp>, T, U>>::__upper_bound_unique(&raw const (*this).__tree, __k))
    }
}

impl<_Key: Copy, _Compare: Copy> map<_Key, _Key, _Compare, allocator<pair<_Key, _Key>>> {
    #[inline]
    pub unsafe fn end_const_4(
        this: *const Self,
    ) -> __map_const_iterator<
        __tree_const_iterator<__value_type<_Key, _Key>, *mut __tree_node<__value_type<_Key, _Key>, pair<_Key, _Key>>>,
    > {
        __map_const_iterator::<
            __tree_const_iterator<
                __value_type<_Key, _Key>,
                *mut __tree_node<__value_type<_Key, _Key>, pair<_Key, _Key>>,
            >,
        >::from___value_type(__tree::<
            __value_type<_Key, _Key>,
            __map_value_compare<_Key, pair<_Key, _Key>, _Compare>,
            allocator<pair<_Key, _Key>>,
        >::end_const::<__tree_node<__value_type<_Key, _Key>, pair<_Key, _Key>>>(
            &raw const (*this).__tree
        ))
    }
}

#[cfg(feature = "torque_base")]
impl MapJsonValue {
    #[inline]
    pub unsafe fn at_i8_2<const N: usize>(this: *const Self, __arg: *const [i8; N]) -> *const JsonValue {
        let __child = TreeJsonValue::__find_equal_i8::<N>(&raw const (*this).__tree, __arg).second;
        if (*__child).is_null() {
            {
                __throw_out_of_range(c"map::at:  key not found".as_ptr());
                return rt::nothing();
            };
        }
        &raw const (*__tree_node::<ValueTypeJsonValue, PairStringBasicStringConstJsonValue>::__get_value(
            __static_fancy_pointer_cast::<
                __tree_node_base,
                __tree_node<ValueTypeJsonValue, PairStringBasicStringConstJsonValue>,
            >(*__child),
        ))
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
        __tree_2<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >: FindEqual<_Key, T, U>,
        allocator_traits<ZoneAllocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>: memory::Construct<
                *mut ZoneAllocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
                pair<_Key, _Tp>,
                _Key,
                _Args1,
                *mut _Key,
                _Args1,
            >,
    {
        pair::<
            __map_iterator<
                __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
            >,
            bool,
        >::from_pair_move::<
            __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >(__tree_2::<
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
        __tree_2<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >: FindEqual<_Key, T, U>,
        allocator_traits<ZoneAllocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>: memory::Construct<
                *mut ZoneAllocator<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
                pair<_Key, _Tp>,
                _Key,
                *const _Tp,
                *const _Key,
                *const _Tp,
            >,
    {
        pair::<
            __map_iterator<
                __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
            >,
            bool,
        >::from_pair_move::<
            __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >(__tree_2::<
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
        __tree_2<
            __value_type<MoveKey, _Tp>,
            __map_value_compare<MoveKey, pair<MoveKey, _Tp>, less<MoveKey>>,
            ZoneAllocator<pair<MoveKey, _Tp>>,
            ZoneAllocator<__tree_node<__value_type<MoveKey, _Tp>, pair<MoveKey, _Tp>>>,
        >: ConstructNode<
                *mut pair<MoveKey, _Tp>,
                unique_ptr_2<
                    __tree_node<__value_type<MoveKey, _Tp>, pair<MoveKey, _Tp>>,
                    __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<MoveKey, _Tp>, pair<MoveKey, _Tp>>>>,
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
        >::from_pair_move::<
            __tree_iterator<
                __value_type<MoveKey, _Tp>,
                *mut __tree_node<__value_type<MoveKey, _Tp>, pair<MoveKey, _Tp>>,
            >,
        >(__tree_2::<
            __value_type<MoveKey, _Tp>,
            __map_value_compare<MoveKey, pair<MoveKey, _Tp>, less<MoveKey>>,
            ZoneAllocator<pair<MoveKey, _Tp>>,
            ZoneAllocator<__tree_node<__value_type<MoveKey, _Tp>, pair<MoveKey, _Tp>>>,
        >::__emplace_unique::<
            *mut pair<MoveKey, _Tp>,
            pair<MoveKey, _Tp>,
            MoveKey,
            (),
            (),
            unique_ptr_2<
                __tree_node<__value_type<MoveKey, _Tp>, pair<MoveKey, _Tp>>,
                __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<MoveKey, _Tp>, pair<MoveKey, _Tp>>>>,
            >,
        >(&raw mut (*this).__tree, __args))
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
    {
        pair::<
            __map_iterator<
                __tree_iterator<
                    __value_type<*mut TopLevelLiveRange, _Tp>,
                    *mut __tree_node<__value_type<*mut TopLevelLiveRange, _Tp>, pair<*mut TopLevelLiveRange, _Tp>>,
                >,
            >,
            bool,
        >::from_pair_move::<
            __tree_iterator<
                __value_type<*mut TopLevelLiveRange, _Tp>,
                *mut __tree_node<__value_type<*mut TopLevelLiveRange, _Tp>, pair<*mut TopLevelLiveRange, _Tp>>,
            >,
        >(__tree_2::<
            __value_type<*mut TopLevelLiveRange, _Tp>,
            __map_value_compare<
                *mut TopLevelLiveRange,
                pair<*mut TopLevelLiveRange, _Tp>,
                less<*mut TopLevelLiveRange>,
            >,
            ZoneAllocator<pair<*mut TopLevelLiveRange, _Tp>>,
            ZoneAllocator<__tree_node<__value_type<*mut TopLevelLiveRange, _Tp>, pair<*mut TopLevelLiveRange, _Tp>>>,
        >::__emplace_unique_6::<pair<*mut TopLevelLiveRange, _Tp>, (), ()>(
            &raw mut (*this).__tree, __args
        ))
    }
}

impl<_Tp: Copy, _Allocator: Copy> map<usize, _Tp, less<usize>, _Allocator> {
    #[inline]
    pub unsafe fn emplace_hint<T: Copy, _Args0: Copy, _Args1: Copy>(
        this: *mut Self,
        __p: __map_const_iterator<
            __tree_const_iterator<
                __value_type<usize, _Tp>,
                *mut __tree_node<__value_type<usize, _Tp>, pair<usize, _Tp>>,
            >,
        >,
        __args: T,
        __args_3: *mut _Tp,
    ) -> __map_iterator<
        __tree_iterator<__value_type<usize, _Tp>, *mut __tree_node<__value_type<usize, _Tp>, pair<usize, _Tp>>>,
    >
    where
        PriorityTag1: TryKeyExtractionImpl<
                TreeEmplaceHintUniqueClosureUsize<_Allocator, _Args0, _Args1, _Tp>,
                TreeEmplaceHintUniqueClosureUsize_2<_Allocator, _Args0, _Args1, _Tp>,
                T,
                *mut _Tp,
                __tree_iterator<__value_type<usize, _Tp>, *mut __tree_node<__value_type<usize, _Tp>, pair<usize, _Tp>>>,
                usize,
                pair<
                    __tree_iterator<
                        __value_type<usize, _Tp>,
                        *mut __tree_node<__value_type<usize, _Tp>, pair<usize, _Tp>>,
                    >,
                    bool,
                >,
                _Args0,
                _Args1,
                (),
                (),
                (),
                (),
            >,
    {
        __map_iterator::<__tree_iterator<__value_type<usize, _Tp>, *mut __tree_node<__value_type<usize, _Tp>, pair<usize, _Tp>>>>::from___value_type(__tree::<__value_type<usize, _Tp>, __map_value_compare<usize, pair<usize, _Tp>, less<usize>>, _Allocator>::__emplace_hint_unique_usize___value_type___tree_const_iterator::<T, _Args0, _Args1>(&raw mut (*this).__tree, __p.__i, __args, __args_3).first)
    }

    #[inline]
    pub unsafe fn erase_with_l<T: Copy>(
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
        __map_iterator::<
            __tree_iterator<__value_type<usize, _Tp>, *mut __tree_node<__value_type<usize, _Tp>, pair<usize, _Tp>>>,
        >::from___value_type(__tree::<
            __value_type<usize, _Tp>,
            __map_value_compare<usize, pair<usize, _Tp>, less<usize>>,
            _Allocator,
        >::erase_with_l::<pair<usize, _Tp>, T>(
            &raw mut (*this).__tree, __f.__i, __l.__i
        ))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn upper_bound_usize(
        this: *mut Self,
        __k: *const usize,
    ) -> __map_iterator<
        __tree_iterator<__value_type<usize, _Tp>, *mut __tree_node<__value_type<usize, _Tp>, pair<usize, _Tp>>>,
    > {
        __map_iterator::<
            __tree_iterator<__value_type<usize, _Tp>, *mut __tree_node<__value_type<usize, _Tp>, pair<usize, _Tp>>>,
        >::from___value_type(__tree::<
            __value_type<usize, _Tp>,
            __map_value_compare<usize, pair<usize, _Tp>, less<usize>>,
            _Allocator,
        >::__upper_bound_unique_usize(&raw mut (*this).__tree, __k))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn upper_bound_usize_2(
        this: *mut Self,
        __k: *const usize,
    ) -> __map_iterator<
        __tree_iterator<__value_type<usize, _Tp>, *mut __tree_node<__value_type<usize, _Tp>, pair<usize, _Tp>>>,
    > {
        __map_iterator::<
            __tree_iterator<__value_type<usize, _Tp>, *mut __tree_node<__value_type<usize, _Tp>, pair<usize, _Tp>>>,
        >::from___value_type(__tree::<
            __value_type<usize, _Tp>,
            __map_value_compare<usize, pair<usize, _Tp>, less<usize>>,
            _Allocator,
        >::__upper_bound_unique_usize_2(&raw mut (*this).__tree, __k))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn upper_bound_const_usize(
        this: *const Self,
        __k: *const usize,
    ) -> __map_const_iterator<
        __tree_const_iterator<__value_type<usize, _Tp>, *mut __tree_node<__value_type<usize, _Tp>, pair<usize, _Tp>>>,
    > {
        __map_const_iterator::<
            __tree_const_iterator<
                __value_type<usize, _Tp>,
                *mut __tree_node<__value_type<usize, _Tp>, pair<usize, _Tp>>,
            >,
        >::from___value_type(__tree::<
            __value_type<usize, _Tp>,
            __map_value_compare<usize, pair<usize, _Tp>, less<usize>>,
            _Allocator,
        >::__upper_bound_unique_const_usize(&raw const (*this).__tree, __k))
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
        >: InsertRangeUnique_2<_InputIterator>,
    {
        <__tree_2<
            __value_type<_Key, *mut T>,
            __map_value_compare<_Key, pair<_Key, *mut T>, _Compare>,
            ZoneAllocator<pair<_Key, *mut T>>,
            ZoneAllocator<__tree_node<__value_type<_Key, *mut T>, pair<_Key, *mut T>>>,
        > as InsertRangeUnique_2<_InputIterator>>::__insert_range_unique(
            &raw mut (*this).__tree, __first, __last
        );
    }
}

impl<_Tp: Copy> map<usize, _Tp, less<usize>, ThreadIsolationStlAllocator<pair<usize, _Tp>>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn erase_k_usize(this: *mut Self, __k: *const usize) -> usize
    where
        __tree<
            __value_type<usize, _Tp>,
            __map_value_compare<usize, pair<usize, _Tp>, less<usize>>,
            ThreadIsolationStlAllocator<pair<usize, _Tp>>,
        >: FindEqual<usize, (), ()>,
    {
        __tree::<
            __value_type<usize, _Tp>,
            __map_value_compare<usize, pair<usize, _Tp>, less<usize>>,
            ThreadIsolationStlAllocator<pair<usize, _Tp>>,
        >::__erase_unique::<
            usize,
            __tree_node<__value_type<usize, _Tp>, pair<usize, _Tp>>,
            ThreadIsolationStlAllocator<__tree_node<__value_type<usize, _Tp>, pair<usize, _Tp>>>,
        >(&raw mut (*this).__tree, __k)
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
    pub unsafe fn find_instruction_operand(
        this: *mut Self,
        __k: *const InstructionOperand,
    ) -> __map_iterator<
        __tree_iterator<
            __value_type<InstructionOperand, _Tp>,
            *mut __tree_node<__value_type<InstructionOperand, _Tp>, pair<InstructionOperand, _Tp>>,
        >,
    > {
        __map_iterator::<
            __tree_iterator<
                __value_type<InstructionOperand, _Tp>,
                *mut __tree_node<__value_type<InstructionOperand, _Tp>, pair<InstructionOperand, _Tp>>,
            >,
        >::from___value_type(__tree_2::<
            __value_type<InstructionOperand, _Tp>,
            __map_value_compare<InstructionOperand, pair<InstructionOperand, _Tp>, OperandAsKeyLess>,
            ZoneAllocator<pair<InstructionOperand, _Tp>>,
            ZoneAllocator<__tree_node<__value_type<InstructionOperand, _Tp>, pair<InstructionOperand, _Tp>>>,
        >::find::<
            InstructionOperand,
            __lazy_synth_three_way_comparator<
                __map_value_compare<InstructionOperand, pair<InstructionOperand, _Tp>, OperandAsKeyLess>,
                InstructionOperand,
                pair<InstructionOperand, _Tp>,
                utility::__lazy_synth_three_way_comparator<OperandAsKeyLess, InstructionOperand>,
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
    pub unsafe fn find_ptr(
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
        >: FindEqual<
                *mut T,
                __map_value_compare<*mut T, pair<*mut T, _Tp>, LessVoid>,
                __lazy_synth_three_way_comparator<
                    __map_value_compare<*mut T, pair<*mut T, _Tp>, LessVoid>,
                    *mut T,
                    pair<*mut T, _Tp>,
                    utility::__lazy_synth_three_way_comparator<LessVoid, *mut T>,
                >,
            >,
    {
        __map_iterator::<
            __tree_iterator<__value_type<*mut T, _Tp>, *mut __tree_node<__value_type<*mut T, _Tp>, pair<*mut T, _Tp>>>,
        >::from___value_type(__tree_2::<
            __value_type<*mut T, _Tp>,
            __map_value_compare<*mut T, pair<*mut T, _Tp>, less<*mut T>>,
            ZoneAllocator<pair<*mut T, _Tp>>,
            ZoneAllocator<__tree_node<__value_type<*mut T, _Tp>, pair<*mut T, _Tp>>>,
        >::find::<
            *mut T,
            __map_value_compare<*mut T, pair<*mut T, _Tp>, LessVoid>,
            __lazy_synth_three_way_comparator<
                __map_value_compare<*mut T, pair<*mut T, _Tp>, LessVoid>,
                *mut T,
                pair<*mut T, _Tp>,
                utility::__lazy_synth_three_way_comparator<LessVoid, *mut T>,
            >,
        >(&raw mut (*this).__tree, __k))
    }
}

impl<_Tp: Copy> map<u32, _Tp, less<u32>, allocator<pair<u32, _Tp>>> {
    #[inline]
    pub unsafe fn find_const_u32(
        this: *const Self,
        __k: *const u32,
    ) -> __map_const_iterator<
        __tree_const_iterator<__value_type<u32, _Tp>, *mut __tree_node_2<__value_type<u32, _Tp>, pair<u32, _Tp>>>,
    >
    where
        __tree<__value_type<u32, _Tp>, __map_value_compare<u32, pair<u32, _Tp>, less<u32>>, allocator<pair<u32, _Tp>>>:
            FindEqual<u32, (), ()>,
    {
        __map_const_iterator::<
            __tree_const_iterator<__value_type<u32, _Tp>, *mut __tree_node_2<__value_type<u32, _Tp>, pair<u32, _Tp>>>,
        >::from___value_type(__tree::<
            __value_type<u32, _Tp>,
            __map_value_compare<u32, pair<u32, _Tp>, less<u32>>,
            allocator<pair<u32, _Tp>>,
        >::find_const::<u32, __tree_node_2<__value_type<u32, _Tp>, pair<u32, _Tp>>>(
            &raw const (*this).__tree, __k
        ))
    }
}

impl rt::Destroy for MapStringBasicStringString {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapStringBasicStringString) { MapStringBasicStringString::destroy_10(this) }
}

impl rt::Destroy for MapUsizeString {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapUsizeString) { MapUsizeString::destroy_9(this) }
}

impl<_Key: Copy, _Tp: Copy, _Compare: Copy, _Allocator: Copy> json_parser::Construct
    for map<_Key, _Tp, _Compare, _Allocator>
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { map::<_Key, _Tp, _Compare, _Allocator>::construct(this) }
}

impl<_Key: Copy, _Tp: Copy>
    ConstructCopy<
        *mut map<_Key, _Tp, less<_Key>, allocator<pair<_Key, _Tp>>>,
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
    > for map<_Key, _Tp, less<_Key>, allocator<pair<_Key, _Tp>>>
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, __m: *mut Self) {
        map::<_Key, _Tp, less<_Key>, allocator<pair<_Key, _Tp>>>::construct_move(this, __m)
    }
}

impl<_Key: Copy, _Tp: Copy, _Compare: Copy, T: Copy, U: Copy> Destroy<T, U, (), 0, 0, 0>
    for map<_Key, _Tp, _Compare, allocator<pair<_Key, _Tp>>>
where
    __tree_tree_deleter<
        __value_type<_Key, _Tp>,
        __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
        allocator<pair<_Key, _Tp>>,
        allocator<T>,
    >: Call_4<T, U>,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { map::<_Key, _Tp, _Compare, allocator<pair<_Key, _Tp>>>::destroy::<T, U>(this) }
}

pub trait Begin_2<T>: Sized {
    unsafe fn begin(this: *mut Self) -> T;
}

impl<_Key: Copy, _Tp: Copy>
    Begin_2<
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
        map::<_Key, _Tp, less<_Key>, allocator<pair<_Key, _Tp>>>::begin_3(this)
    }
}

pub trait Begin<_Key, _Tp, T>: Sized {
    unsafe fn begin(this: *const Self) -> __map_const_iterator<__tree_const_iterator<__value_type<_Key, _Tp>, *mut T>>;
}

#[cfg(feature = "v8")]
impl<_Key: Copy, _Tp: Copy, T: Copy, _Compare: Copy> Begin<_Key, _Tp, T>
    for MapPairZoneAllocator<_Key, _Tp, _Compare, T>
{
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> __map_const_iterator<__tree_const_iterator<__value_type<_Key, _Tp>, *mut T>> {
        MapPairZoneAllocator::<_Key, _Tp, _Compare, T>::begin_const(this)
    }
}

impl<_Key: Copy> Begin<_Key, _Key, __tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>
    for map<_Key, _Key, less<_Key>, allocator<pair<_Key, _Key>>>
{
    #[inline(always)]
    unsafe fn begin(
        this: *const Self,
    ) -> __map_const_iterator<
        __tree_const_iterator<__value_type<_Key, _Key>, *mut __tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>,
    > {
        map::<_Key, _Key, less<_Key>, allocator<pair<_Key, _Key>>>::begin_const_2(this)
    }
}

pub trait End<T>: Sized {
    unsafe fn end(this: *mut Self) -> T;
}

impl<_Key: Copy, _Tp: Copy>
    End<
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
        map::<_Key, _Tp, less<_Key>, allocator<pair<_Key, _Tp>>>::end_3(this)
    }
}

pub trait End_2<_Key, _Tp, T>: Sized {
    unsafe fn end(this: *const Self) -> __map_const_iterator<__tree_const_iterator<__value_type<_Key, _Tp>, *mut T>>;
}

#[cfg(feature = "v8")]
impl<_Key: Copy, _Tp: Copy, T: Copy, _Compare: Copy> End_2<_Key, _Tp, T>
    for MapPairZoneAllocator<_Key, _Tp, _Compare, T>
{
    #[inline(always)]
    unsafe fn end(this: *const Self) -> __map_const_iterator<__tree_const_iterator<__value_type<_Key, _Tp>, *mut T>> {
        MapPairZoneAllocator::<_Key, _Tp, _Compare, T>::end_const(this)
    }
}

impl<_Key: Copy, _Tp: Copy, _Allocator: Copy>
    small_vector::End<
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
        map::<_Key, _Tp, less<_Key>, _Allocator>::end_const(this)
    }
}

impl<_Key: Copy> End_2<_Key, _Key, __tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>
    for map<_Key, _Key, less<_Key>, allocator<pair<_Key, _Key>>>
{
    #[inline(always)]
    unsafe fn end(
        this: *const Self,
    ) -> __map_const_iterator<
        __tree_const_iterator<__value_type<_Key, _Key>, *mut __tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>,
    > {
        map::<_Key, _Key, less<_Key>, allocator<pair<_Key, _Key>>>::end_const_2(this)
    }
}

impl<_Key: Copy, _Tp: Copy>
    small_vector::End<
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
        map::<_Key, _Tp, less<_Key>, allocator<pair<_Key, _Tp>>>::end_const_3(this)
    }
}

impl<_Key: Copy, _Tp: Copy, _Allocator: Copy>
    Rbegin<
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
        map::<_Key, _Tp, less<_Key>, _Allocator>::rbegin(this)
    }
}

#[cfg(feature = "torque_base")]
impl Rend<__map_iterator<TreeIteratorSymbolString>> for MapSymbolString {
    #[inline(always)]
    unsafe fn rend(this: *mut Self) -> reverse_iterator<__map_iterator<TreeIteratorSymbolString>> {
        MapSymbolString::rend(this)
    }
}

pub trait Size: Sized {
    unsafe fn size(this: *const Self) -> usize;
}

#[cfg(feature = "v8")]
impl<_Key: Copy, _Tp: Copy, _Compare: Copy, T: Copy> Size for MapPairZoneAllocator<_Key, _Tp, _Compare, T> {
    #[inline(always)]
    unsafe fn size(this: *const Self) -> usize { MapPairZoneAllocator::<_Key, _Tp, _Compare, T>::size(this) }
}

impl<_Key: Copy, _Tp: Copy> Size for map<_Key, _Tp, less<_Key>, allocator<pair<_Key, _Tp>>> {
    #[inline(always)]
    unsafe fn size(this: *const Self) -> usize { map::<_Key, _Tp, less<_Key>, allocator<pair<_Key, _Tp>>>::size(this) }
}

pub trait Insert<_InputIterator>: Sized {
    unsafe fn insert(this: *mut Self, __first: _InputIterator, __last: _InputIterator);
}

#[cfg(feature = "unittests")]
impl<T: Copy> Insert<*const pair<T, i32>> for map<T, i32, less<T>, allocator<pair<T, i32>>>
where
    unique_ptr_2<
        __tree_node_2<__value_type<T, i32>, pair<T, i32>>,
        __tree_node_destructor<allocator<__tree_node_2<__value_type<T, i32>, pair<T, i32>>>>,
    >: rt::Destroy,
    TreeInsertRangeUniqueClosure<
        __value_type<T, i32>,
        __map_value_compare<T, pair<T, i32>, less<T>>,
        allocator<pair<T, i32>>,
        *const pair<T, i32>,
        __tree<__value_type<T, i32>, __map_value_compare<T, pair<T, i32>, less<T>>, allocator<pair<T, i32>>>,
        __tree_node_2<__value_type<T, i32>, pair<T, i32>>,
    >: Call_3<T, i32>,
{
    #[inline(always)]
    unsafe fn insert(this: *mut Self, __first: *const pair<T, i32>, __last: *const pair<T, i32>) {
        map::<T, i32, less<T>, allocator<pair<T, i32>>>::insert_first::<
            *const pair<T, i32>,
            __tree_node_2<__value_type<T, i32>, pair<T, i32>>,
            T,
        >(this, __first, __last)
    }
}

#[cfg(feature = "v8")]
impl Insert<__map_iterator<TreeIteratorJitAllocation>> for MapJitAllocation {
    #[inline(always)]
    unsafe fn insert(
        this: *mut Self,
        __first: __map_iterator<TreeIteratorJitAllocation>,
        __last: __map_iterator<TreeIteratorJitAllocation>,
    ) {
        MapJitAllocation::insert_first::<__map_iterator<TreeIteratorJitAllocation>, (), ()>(this, __first, __last)
    }
}

#[cfg(feature = "unittests")]
impl Insert<*const PairShuffleKey> for MapI8ArrayConst {
    #[inline(always)]
    unsafe fn insert(this: *mut Self, __first: *const PairShuffleKey, __last: *const PairShuffleKey) {
        MapI8ArrayConst::insert_first_shuffle_key(this, __first, __last)
    }
}

pub trait UpperBound<_Key, _Tp, T, U>: Sized {
    unsafe fn upper_bound(
        this: *const Self,
        __k: *const _Key,
    ) -> __map_const_iterator<__tree_const_iterator<__value_type<_Key, _Tp>, *mut T>>;
}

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
        map::<T, *mut U, less<T>, V>::upper_bound_const::<__tree_node<__value_type<T, *mut U>, pair<T, *mut U>>, W>(
            this, __k,
        )
    }
}

#[cfg(feature = "v8")]
impl UpperBound<u32, u32, TreeNodeU32U32, ()> for MapU32U32 {
    #[inline(always)]
    unsafe fn upper_bound(
        this: *const Self,
        __k: *const u32,
    ) -> __map_const_iterator<TreeConstIteratorU32ValueTypeU32> {
        MapU32U32::upper_bound_const::<TreeNodeU32U32, ()>(this, __k)
    }
}

#[cfg(feature = "v8")]
impl UpperBound<usize, usize, TreeNodeUsizeUsize, ()> for MapUsizeUsize {
    #[inline(always)]
    unsafe fn upper_bound(
        this: *const Self,
        __k: *const usize,
    ) -> __map_const_iterator<TreeConstIteratorUsizeValueTypeUsize> {
        MapUsizeUsize::upper_bound_const::<TreeNodeUsizeUsize, ()>(this, __k)
    }
}

#[cfg(feature = "v8")]
impl
    UpperBound<usize, pair<usize, *mut NativeModule>, __tree_node<ValueTypeUsizePairUsize, PairUsizeConstUsizePair>, ()>
    for MapUsizePairUsize
{
    #[inline(always)]
    unsafe fn upper_bound(
        this: *const Self,
        __k: *const usize,
    ) -> __map_const_iterator<TreeConstIteratorUsizeValueTypeUsizePair> {
        MapUsizePairUsize::upper_bound_const_usize(this, __k)
    }
}

#[cfg(feature = "v8")]
impl UpperBound<usize, JitAllocation, TreeNodeJitAllocation, ()> for MapJitAllocation {
    #[inline(always)]
    unsafe fn upper_bound(
        this: *const Self,
        __k: *const usize,
    ) -> __map_const_iterator<TreeConstIteratorUsizeValueTypeJitAllocation> {
        MapJitAllocation::upper_bound_const_usize(this, __k)
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy> map<String16, _Tp, less<String16>, allocator<pair<String16, _Tp>>> {
    pub unsafe fn index_string16(this: *mut Self, __k: *const String16) -> *mut _Tp
    where
        unique_ptr_2<
            __tree_node<__value_type<String16, _Tp>, pair<String16, _Tp>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<String16, _Tp>, pair<String16, _Tp>>>>,
        >: rt::Destroy,
        __tree<
            __value_type<String16, _Tp>,
            __map_value_compare<String16, pair<String16, _Tp>, less<String16>>,
            allocator<pair<String16, _Tp>>,
        >: ConstructNode_2<
                *const String16,
                tuple_5,
                unique_ptr_2<
                    __tree_node<__value_type<String16, _Tp>, pair<String16, _Tp>>,
                    __tree_node_destructor<allocator<__tree_node<__value_type<String16, _Tp>, pair<String16, _Tp>>>>,
                >,
                tuple<*const String16>,
            >,
    {
        &raw mut (*__tree_iterator::<
            __value_type<String16, _Tp>,
            *mut __tree_node<__value_type<String16, _Tp>, pair<String16, _Tp>>,
        >::arrow(
            &__tree::<
                __value_type<String16, _Tp>,
                __map_value_compare<String16, pair<String16, _Tp>, less<String16>>,
                allocator<pair<String16, _Tp>>,
            >::__emplace_unique_piecewise_construct_t_tuple_3::<
                *const piecewise_construct_t,
                *const String16,
                *mut tuple_5,
                __tree_node<__value_type<String16, _Tp>, pair<String16, _Tp>>,
                tuple_5,
                __map_value_compare<String16, pair<String16, _Tp>, LessVoid>,
                __lazy_synth_three_way_comparator<
                    __map_value_compare<String16, pair<String16, _Tp>, LessVoid>,
                    String16,
                    pair<String16, _Tp>,
                    utility::__lazy_synth_three_way_comparator<LessVoid, String16>,
                >,
                unique_ptr_2<
                    __tree_node<__value_type<String16, _Tp>, pair<String16, _Tp>>,
                    __tree_node_destructor<allocator<__tree_node<__value_type<String16, _Tp>, pair<String16, _Tp>>>>,
                >,
            >(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_10::<*const String16>(__k),
                &mut forward_as_tuple_2(),
            )
            .first,
        ))
        .second
    }
}

#[inline]
pub unsafe fn eq_map<T: Copy, _Key: Copy, _Tp: Copy, U: Copy>(__x: *const T, __y: *const T) -> bool
where
    T: Size + Begin<_Key, _Tp, U> + End_2<_Key, _Tp, U>,
    pair<_Key, _Tp>: utility::Eq<_Key, _Tp>,
    U: GetValue<pair<_Key, _Tp>>,
{
    <T as Size>::size(__x) == <T as Size>::size(__y)
        && equal::<
            __map_const_iterator<__tree_const_iterator<__value_type<_Key, _Tp>, *mut U>>,
            __map_const_iterator<__tree_const_iterator<__value_type<_Key, _Tp>, *mut U>>,
            __map_const_iterator<__tree_const_iterator<__value_type<_Key, _Tp>, *mut U>>,
            __map_const_iterator<__tree_const_iterator<__value_type<_Key, _Tp>, *mut U>>,
            UnwrapIterImplFalse<__map_const_iterator<__tree_const_iterator<__value_type<_Key, _Tp>, *mut U>>>,
            UnwrapIterImplFalse<__map_const_iterator<__tree_const_iterator<__value_type<_Key, _Tp>, *mut U>>>,
        >(
            <T as Begin<_Key, _Tp, U>>::begin(__x),
            <T as End_2<_Key, _Tp, U>>::end(__x),
            <T as Begin<_Key, _Tp, U>>::begin(__y),
        )
}

#[inline]
pub unsafe fn swap_map<_Key: Copy>(
    __x: *mut map<_Key, usize, less<_Key>, allocator<pair<_Key, usize>>>,
    __y: *mut map<_Key, usize, less<_Key>, allocator<pair<_Key, usize>>>,
) {
    map::<_Key, usize, less<_Key>, allocator<pair<_Key, usize>>>::swap(__x, __y);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn erase_if<const N: usize, const M: usize>(
    __c: *mut MapI32I32PairAllocator,
    mut __pred: KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure_7<KnaMap_2<i32, i32, N, M>>,
) -> usize {
    __libcpp_erase_if_container::<N, M>(__c, &raw mut __pred)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct multimap<_Key, _Tp, _Compare, _Allocator, T> {
    pub __tree: T,
    pub _of: std::marker::PhantomData<(_Key, _Tp, _Compare, _Allocator)>,
}

#[cfg(feature = "v8")]
pub type MultimapSourceTextModuleDescriptorEntry = multimap<
    *const AstRawString,
    *mut SourceTextModuleDescriptorEntry,
    AstRawStringComparer,
    ZoneAllocatorAstRawStringPtrPairSourceTextModuleDescriptorEntry_2,
    TreeSourceTextModuleDescriptorEntryAstRawStringComparer_2,
>;

pub type MultimapTask = multimap<f64, UniquePtrTask, less<f64>, AllocatorF64PairF64Const, TreeTask>;

#[cfg(feature = "torque_base")]
pub type MultimapInstanceTypeTree =
    multimap<i32, UniquePtrInstanceTypeTree, less<i32>, AllocatorI32PairInstanceTypeTree, TreeInstanceTypeTreeI32>;

pub type MultimapI32 = multimap<usize, i32, less<usize>, AllocatorUsizePairI32, TreeI32Usize>;

#[cfg(feature = "v8")]
pub type MultimapCodeEntryMapInfo =
    multimap<usize, CodeEntryMapInfo, less<usize>, AllocatorUsizePairCodeEntryMapInfo, TreeCodeEntryMapInfo>;

#[cfg(feature = "unittests")]
pub type MultimapString = multimap<
    CrashKeyId,
    basic_string<i8>,
    less<CrashKeyId>,
    allocator<PairCrashKeyId>,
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
            __map_value_compare::<_Key, pair<_Key, _Tp>, less<_Key>>::from_c(rt::zeroed::<less<_Key>>()),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        _Tp: Destroy<(), (), (), 0, 0, 0>,
    {
        __tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >::destroy_2::<__tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>, ()>(&raw mut (*this).__tree);
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __tree::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >::size(&raw const (*this).__tree)
            == 0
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
    pub unsafe fn destroy_2(this: *mut Self) {
        __tree::<
            __value_type<usize, _Tp>,
            __map_value_compare<usize, pair<usize, _Tp>, less<usize>>,
            allocator<pair<usize, _Tp>>,
        >::destroy_3::<pair<usize, _Tp>, allocator<__tree_node<__value_type<usize, _Tp>, pair<usize, _Tp>>>>(
            &raw mut (*this).__tree,
        );
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        __tree::<
            __value_type<usize, _Tp>,
            __map_value_compare<usize, pair<usize, _Tp>, less<usize>>,
            allocator<pair<usize, _Tp>>,
        >::clear(&raw mut (*this).__tree);
    }
}

impl<_Key: Copy, _Tp: Copy, _Compare: Copy, _Allocator: Copy, T: Copy> multimap<_Key, _Tp, _Compare, _Allocator, T> {
    #[inline]
    pub unsafe fn begin(
        this: *mut Self,
    ) -> __map_iterator<
        __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
    >
    where
        T: tree::Begin<__value_type<_Key, _Tp>, __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
    {
        __map_iterator::<
            __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >::from___value_type(<T as tree::Begin<
            __value_type<_Key, _Tp>,
            __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
        >>::begin(&raw mut (*this).__tree))
    }

    #[inline]
    pub unsafe fn begin_const(
        this: *const Self,
    ) -> __map_const_iterator<
        __tree_const_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
    >
    where
        T: tree::Begin_2<__value_type<_Key, _Tp>, __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
    {
        __map_const_iterator::<
            __tree_const_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >::from___value_type(<T as tree::Begin_2<
            __value_type<_Key, _Tp>,
            __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
        >>::begin(&raw const (*this).__tree))
    }

    #[inline]
    pub unsafe fn end(
        this: *mut Self,
    ) -> __map_iterator<
        __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
    >
    where
        T: tree::End<__value_type<_Key, _Tp>, __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
    {
        __map_iterator::<
            __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >::from___value_type(<T as tree::End<
            __value_type<_Key, _Tp>,
            __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
        >>::end(&raw mut (*this).__tree))
    }

    #[inline]
    pub unsafe fn end_const(
        this: *const Self,
    ) -> __map_const_iterator<
        __tree_const_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
    >
    where
        T: tree::End_2<__value_type<_Key, _Tp>, __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
    {
        __map_const_iterator::<
            __tree_const_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >::from___value_type(<T as tree::End_2<
            __value_type<_Key, _Tp>,
            __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
        >>::end(&raw const (*this).__tree))
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize
    where
        T: tree::Size,
    {
        <T as tree::Size>::size(&raw const (*this).__tree)
    }

    #[inline]
    pub unsafe fn emplace<U: Copy, V: Copy, _Args1: Copy>(
        this: *mut Self,
        __args: U,
        __args_2: V,
    ) -> __map_iterator<
        __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
    >
    where
        T: EmplaceMulti<U, V, _Key, _Tp, *mut _Key, _Args1>,
    {
        __map_iterator::<
            __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >::from___value_type(<T as EmplaceMulti<U, V, _Key, _Tp, *mut _Key, _Args1>>::__emplace_multi(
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
        __map_iterator::<
            __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >::from___value_type(
            <T as Erase<__value_type<_Key, _Tp>, __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>, U>>::erase(
                &raw mut (*this).__tree,
                __tree_const_iterator::<
                    __value_type<_Key, _Tp>,
                    *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
                >::from___tree_iterator(__p.__i),
            ),
        )
    }
}
