// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__tree

use crate::include::v8_maybe;
use crate::include::v8_maybe::NewWithZone;
use crate::include::v8_platform::Task;
use crate::lib::{map, memory, utility};
use crate::lib::algorithm::CallVoid;
use crate::lib::array::array;
use crate::lib::compare::{Closure, weak_ordering};
use crate::lib::functional::{LessVoid, less};
use crate::lib::hash_table::ConstructAtBasicBlock;
use crate::lib::map::{
    Arrow, Assign, Assign_2, Deref, EmplaceUnique, EmplaceUniqueAstModuleRequest, EmplaceUniqueAstRawString,
    EmplaceUniquePiecewiseConstructT, EmplaceUniqueWrapperTypeInfo, InsertRangeUniqueU32,
    LazySynthThreeWayComparatorMapValueCompare, LazySynthThreeWayComparatorMapValueComparePair, MapUsizeString,
    MapValueCompareBoolU32, MapValueCompareBoolUsize, MapValueCompareI32I32, MapValueCompareI32PairI32,
    MapValueCompareI32U32, MapValueCompareI32UnorderedSetI32, MapValueCompareI32Usize,
    MapValueCompareI8CharTraitsI32String, MapValueCompareI8CharTraitsI32VectorString,
    MapValueCompareI8CharTraitsStringBasicString, MapValueCompareI8CharTraitsStringConst,
    MapValueCompareI8CharTraitsStringMapI8, MapValueCompareI8CharTraitsStringView,
    MapValueCompareI8CharTraitsTimeTicksString, MapValueCompareI8CharTraitsUsizePairString,
    MapValueCompareI8CharTraitsUsizeString, MapValueCompareIsizeIsize, MapValueCompareStringI32,
    MapValueCompareStringU32, MapValueCompareU32F64, MapValueCompareU32I32, MapValueCompareU32PairU32U8,
    MapValueCompareU32U32, MapValueCompareU32Usize, MapValueCompareU8PtrPtr, MapValueCompareU8U8,
    MapValueCompareUsizeI32, MapValueCompareUsizeUsizeLess, MapValueCompareUsizeUsizePairBool,
    MapValueCompareUsizeUsizePairU32, MapValueCompareWasmCodePointerUsize, __map_iterator, __map_value_compare, swap,
};
use crate::lib::memory::{
    AllocatorI32I32Pair, AllocatorIsize, AllocatorStringPairUsize, AllocatorUsizePairBool, AllocatorUsizePairU32,
    CallWrapperTypeInfo, ConstructAtChunkSourceChunk, ConstructAtCopyAssignable, ConstructAtF64, ConstructAtItem,
    ConstructAtJsonObject, ConstructAtStr, ConstructWithNaF64, ConstructWithNaMut, ConstructWithNaPiecewiseConstructT,
    ConstructWithNaString, ConstructWithU1, Deallocate, DestroyAt, NewWithI32, UniquePtrAddressRegion,
    UniquePtrF64ValueType, UniquePtrI32TreeNodeAllocator, UniquePtrI32VectorDefaultDelete, UniquePtrStringTreeNode,
    UniquePtrStringValueTypeString, UniquePtrStringView, UniquePtrU16Allocator, UniquePtrU32TreeNodeAllocator,
    UniquePtrUsizeTreeNodeAllocator, __construct_at_string_value_type_2, __construct_at_tree_node,
    __construct_at_tuple_string_tuple_2, __construct_at_u32, __construct_at_value_type_pair,
    __construct_at_value_type_ref, __construct_at_with_2_args, __construct_at_with_2_args_4,
    __construct_at_with_3_args, __construct_at_with_4_args, __static_fancy_pointer_cast, __static_fancy_pointer_cast_2,
    allocator, allocator_traits, default_delete, pointer_traits, shared_ptr, unique_ptr, unique_ptr_2, weak_ptr,
};
use crate::lib::optional::{nullopt_t, optional};
use crate::lib::set::{CountUnique, EmplaceHintUnique, InsertRangeUnique, InsertRangeUniqueInlinedAllocation};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{tuple, tuple_0, tuple_1, tuple_3};
use crate::lib::type_traits::{__as_transparent, __as_transparent_less, false_type};
use crate::lib::unordered_set::UnorderedSetI32EqualTo;
use crate::lib::utility::{
    Construct, ConstructTopLevelLiveRange, NewWithPiecewiseConstructT, NewWithWrapperTypeInfo, PairF64Const,
    PairStringBasicStringSyncPointState, PairStringValueTypeStringBasicString, PairUsizeConstUsize,
    TryKeyExtractionImpl, __default_three_way_comparator, __default_three_way_comparator_2, __eager_compare_result,
    __lazy_compare_result, __lazy_synth_three_way_comparator, __lazy_synth_three_way_comparator_2, __priority_tag_1,
    __try_key_extraction, __try_key_extraction_closure, __try_key_extraction_closure_2,
    __try_key_extraction_closure_closure, __try_key_extraction_closure_closure_3, __try_key_extraction_tuple, pair,
    piecewise_construct_t, swap_mut,
};
use crate::lib::vector::{VectorU32PairU8, vector};
use crate::opaque::{ValueTypeSyncPointState, ValueTypeTask, ValueTypeUsize, __value_type};
use crate::src::base::{iterator, small_map};
use crate::src::base::address_region::{AddressRegion, StartAddressLess};
use crate::src::base::logging::EqWithValue;
use crate::src::base::platform::time::TimeTicks;
use crate::src::base::region_allocator::{AddressEndOrder, RegionAllocatorRegion, SizeAddressOrder};
use crate::src::common::globals::WasmCodePointer;
use crate::src::maglev::maglev_kna_map::New;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::Allocate;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers;
use rt::{Place as _, Ptr, Text as _, offset_of};
use std::marker::PhantomData;
#[cfg(feature = "benchmarks")]
use crate::lib::map::{
    MapValueCompareI8CharTraitsCounterStatString, MapValueCompareI8CharTraitsCounterString,
    MapValueCompareObjectTemplateWrapperTypeInfo, MapValueComparePerFamilyRunReportsI32,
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
use crate::lib::map::{
    MapValueCompareCodeEventEntryPtr, MapValueCompareI8CharTraitsCcTestString,
    MapValueCompareI8CharTraitsSymbolInfoString,
};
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
use crate::lib::map::{
    MapValueCompareI8CharTraitsSelectorRegistryEntryString, MapValueCompareI8CharTraitsSelectorRegistryEntryString_2,
    MapValueCompareI8CharTraitsSelectorRegistryEntryString_3, MapValueCompareSignatureInfoUsize,
};
#[cfg(feature = "redline")]
use crate::lib::utility::PairStringBasicStringHit;
#[cfg(feature = "redline")]
use crate::opaque::ValueTypeHit;
#[cfg(feature = "shell")]
use crate::lib::map::{
    MapValueCompareModuleTypeStringModule, MapValueCompareModuleTypeStringObject, MapValueCompareScriptTypeString,
    MapValueCompareWorker,
};
#[cfg(feature = "shell")]
use crate::lib::memory::{AllocatorWorkerTreeNode, UniquePtrWorkerValueType};
#[cfg(feature = "shell")]
use crate::lib::utility::{
    PairIsolateConstFunction, PairStringPairConstCachedData, PairStringPairConstModule, PairStringPairConstObject,
    PairWorkerConst,
};
#[cfg(feature = "shell")]
use crate::opaque::{ValueTypeCachedData, ValueTypeContext, ValueTypeFunction, ValueTypeModuleString, ValueTypeObject};
#[cfg(feature = "shell")]
use crate::src::d8::d8::{ModuleType, Worker};
#[cfg(feature = "testing")]
use crate::lib::map::{
    MapValueCompareContextI32, MapValueCompareDevToolsSessionI32, MapValueCompareI32MapWasmOpcode,
    MapValueCompareI8CharTraitsTypeParameterizedTestSuiteInfoString, MapValueCompareMockObjectStatePtr,
    MapValueCompareU16U16,
};
#[cfg(feature = "testing")]
use crate::lib::memory::{AllocatorI32DevToolsSession, UniquePtrExpectation};
#[cfg(feature = "testing")]
use crate::lib::utility::PairU16Const;
#[cfg(feature = "testing")]
use crate::lib::vector::VectorContextGlobal;
#[cfg(feature = "testing")]
use crate::opaque::ValueTypeModuleU16;
#[cfg(feature = "testing")]
use crate::test_::inspector::devtools_session::DevToolsSession;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    Expectation, ExpectationLess, UntypedFunctionMockerBase,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googlemock::src::gmock_spec_builders::MockObjectState;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::TypeParameterizedTestSuiteInfo;
#[cfg(feature = "torque_base")]
use crate::lib::map::{
    JsonObject, MapSourcePosition, MapValueCompareI8CharTraitsAggregateTypeString,
    MapValueCompareI8CharTraitsAnnotationParameterString, MapValueCompareI8CharTraitsBitFieldStructDeclarationString,
    MapValueCompareI8CharTraitsClassTypeString, MapValueCompareI8CharTraitsJsonObjectString,
    MapValueCompareI8CharTraitsJsonValueString, MapValueCompareI8CharTraitsLocalValueString,
    MapValueCompareI8CharTraitsSourceIdString, MapValueCompareI8CharTraitsSourcePositionString,
    MapValueCompareI8CharTraitsStringMapI8_2, MapValueCompareI8CharTraitsSymbolString,
    MapValueCompareI8CharTraitsVisitResultString, MapValueComparePerFileStreamsSourceId,
    MapValueComparePublishDiagnosticsNotificationSourceId, MapValueCompareSourceIdSourceId,
    MapValueCompareSourcePositionSourceId, MapValueCompareStringDefinitionLocation, MapValueCompareStringExternMacro,
    MapValueCompareSymbolFn,
};
#[cfg(feature = "torque_base")]
use crate::lib::memory::{
    AllocatorStringPairAnnotationParameter, UniquePtrStringValueTypeExternMacro, __construct_at_tuple_string_tuple,
};
#[cfg(feature = "torque_base")]
use crate::lib::set::SetSourceId;
#[cfg(feature = "torque_base")]
use crate::lib::utility::{
    PairI32ConstInstanceTypeTree, PairInstanceTypeTree, PairSourceIdConst, PairStringBasicStringExternMacro,
    __try_key_extraction_emplace_unique_closure_string, __try_key_extraction_pair,
    __try_key_extraction_piecewise_construct_t_2, __try_key_extraction_string_2, __try_key_extraction_string_pair,
};
#[cfg(feature = "torque_base")]
use crate::lib::vector::VectorSourcePosition;
#[cfg(feature = "torque_base")]
use crate::opaque::{
    ValueTypeDeclarable, ValueTypeExternMacro, ValueTypeInstanceTypeTreeI32, ValueTypeInstanceTypeTreeInstanceTypeTree,
};
#[cfg(feature = "torque_base")]
use crate::src::torque::ast::{AnnotationParameter, BitFieldStructDeclaration};
#[cfg(feature = "torque_base")]
use crate::src::torque::declarable::{ExternMacro, TorqueMacro};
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
use crate::src::torque::ls::json::JsonValue;
#[cfg(feature = "torque_base")]
use crate::src::torque::ls::message::PublishDiagnosticsNotification;
#[cfg(feature = "torque_base")]
use crate::src::torque::source_positions::{SourceId, SourcePosition};
#[cfg(feature = "torque_base")]
use crate::src::torque::types::{AggregateType, ClassType, Type, TypeLess, VisitResult};
#[cfg(feature = "unittests")]
use crate::experimental::fuzztests::modules_fuzztest::ExportSnapshot;
#[cfg(feature = "unittests")]
use crate::lib::json::value::{CZString, Value};
#[cfg(feature = "unittests")]
use crate::lib::map::{
    MapValueCompareBlockI32, MapValueCompareConstantI32, MapValueCompareI32MachineRepresentation,
    MapValueCompareI32MoveOnlyTypeI32, MapValueCompareI32UseCounterFeature, MapValueCompareI8ArrayShuffleKey,
    MapValueCompareI8CharTraitsCanonicalTypeIndexString, MapValueCompareI8CharTraitsCapturedOperationString,
    MapValueCompareI8CharTraitsExportSnapshotString, MapValueCompareI8CharTraitsModuleString,
    MapValueCompareI8CharTraitsValueString, MapValueCompareInstruction,
    MapValueCompareInterpreterStateKeyInterpreterStateKey, MapValueCompareMachineRepresentation,
    MapValueCompareMutablePageI32, MapValueCompareStringCrashKeyId, MapValueCompareUsizeMoveOnlyTypeUsize,
    MapValueCompareValue,
};
#[cfg(feature = "unittests")]
use crate::lib::memory::{
    AllocatorShuffleKey, UniquePtrInstructionOperandAllocator, UniquePtrOpIndexTreeNodeAllocator,
    UniquePtrPositionTableEntry, UniquePtrRuneRange, UniquePtrSmiTagged,
};
#[cfg(feature = "unittests")]
use crate::lib::utility::{
    PairMachineRepresentationConstAllocatedOperand, PairMachineRepresentationConstConstantOperand,
    PairStringBasicStringGcHistogram,
};
#[cfg(feature = "unittests")]
use crate::opaque::{ValueTypeAllocatedOperand, ValueTypeConstantOperand, ValueTypeGcHistogram};
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::smallmap_unittest::MoveOnlyType;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::gap_resolver_unittest::InterpreterStateKey;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::reducer_test::CapturedOperation;
#[cfg(feature = "unittests")]
use crate::test_::unittests::interpreter::source_position_matcher::PositionTableEntryComparer;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::run_wasm_simd_unittest::ShuffleKey;
#[cfg(feature = "unittests")]
use crate::test_::unittests::zone::zone_vector_unittest::{CopyAssignable, MoveAssignable, NotAssignable};
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::prefilter::LengthThenLex;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::regexp::{RuneRange, RuneRangeLess};
#[cfg(feature = "v8")]
use crate::gen_::src::inspector::protocol::Debugger::Location;
#[cfg(feature = "v8")]
use crate::include::v8_isolate::Isolate;
#[cfg(feature = "v8")]
use crate::lib::map::{
    MapConstIteratorAssessment, MapIteratorJitAllocation, MapValueCompare4Usize,
    MapValueCompareAllocatedOperandTopLevelLiveRange, MapValueCompareAssessment,
    MapValueCompareAstNodeSourceRangesZoneObject, MapValueCompareAstRawString, MapValueCompareBasicBlockI32,
    MapValueCompareBlockAssessmentsRpoNumber, MapValueCompareBoundsCheckInfoValueNode,
    MapValueCompareBreakpointInfoString16, MapValueCompareBytecodeGraphBuilderEnvironmentI32,
    MapValueCompareCaseClauseI32, MapValueCompareChooseOneOfTwoPredecessorStatesDummyTopLevelLiveRange,
    MapValueCompareCodeEntryMapInfo, MapValueCompareCompilationPriorityU32,
    MapValueCompareComputeStateFromManyPredecessorsVote, MapValueCompareContextScopeInfoI32,
    MapValueCompareDefaultForegroundTaskRunnerIsolate, MapValueCompareDelayedAssessmentsRpoNumber,
    MapValueCompareFieldInfoNode, MapValueCompareFieldInfoNode_2, MapValueCompareFieldOrElementValueNode,
    MapValueCompareFloat64ConstantUsize, MapValueCompareHeadAndTailIsolate, MapValueCompareHeadAndTailVoidPtr,
    MapValueCompareHeapConstantHeapObjectRef, MapValueCompareHeapConstantUsize,
    MapValueCompareHoleyFloat64ConstantUsize, MapValueCompareI32OperandAsKeyLess, MapValueCompareI32SlotKind,
    MapValueCompareI32TopLevelLiveRange, MapValueCompareI32ZoneList, MapValueCompareI32ZoneList_2,
    MapValueCompareI32ZoneList_3, MapValueCompareI32ZoneList_4, MapValueCompareI32ZoneMapI32,
    MapValueCompareI8CharTraitsMeasureUnit, MapValueCompareI8CharTraitsOrderedStatsString,
    MapValueCompareI8CharTraitsPhaseStatsString, MapValueCompareI8UniqueArrayU32, MapValueCompareInductionVariableI32,
    MapValueCompareInlinedAllocationInlinedAllocation, MapValueCompareInliningTreeU32,
    MapValueCompareInstructionOperand, MapValueCompareInt32ConstantI32, MapValueCompareIntPtrConstantIsize,
    MapValueCompareJitAllocationUsize, MapValueCompareJitPageUsize, MapValueCompareJumpInfoI32,
    MapValueCompareMapRefZoneCompactSetNode, MapValueCompareMapRefZoneVectorMapRef,
    MapValueCompareMigrateMovesDummyMoveKey, MapValueCompareMovableLabelU32, MapValueCompareNameMapU32,
    MapValueCompareNodeBasicBlock, MapValueCompareNodeImplComparator, MapValueCompareNodeObservationU32,
    MapValueCompareNodePersistentMapI32, MapValueCompareNodePersistentMapNodeFieldInfo,
    MapValueCompareNodePersistentMapNodeFieldOrElementValue, MapValueCompareNodePersistentMapU32,
    MapValueCompareNodeVariable, MapValueCompareNodeVectorNode, MapValueCompareOpIndexOpIndex,
    MapValueCompareOsrScopeStateI32, MapValueComparePageMemoryRegionStr, MapValueComparePerContextDataI32,
    MapValueComparePhiMapValueI32, MapValueCompareRangeStackUsize, MapValueCompareRangeValueNode,
    MapValueCompareRootConstantRootIndex, MapValueCompareScriptI32, MapValueCompareSmiConstantI32,
    MapValueCompareSmiSmi, MapValueCompareSourceTextModuleDescriptorEntryAstRawString,
    MapValueCompareSourceTextModuleDescriptorEntryAstRawStringComparer, MapValueCompareStackSegmentI32,
    MapValueCompareString16I32F64, MapValueCompareString16I32I32, MapValueCompareTaggedIndexConstantI32,
    MapValueCompareTrustedConstantHeapObjectRef, MapValueCompareU32PairU32CallTargetVector, MapValueCompareU32Vector,
    MapValueCompareUint32ConstantU32, MapValueCompareUsePositionInstructionOperand, MapValueCompareUsizeMoveKey,
    MapValueCompareUsizeNodeBranchCondition, MapValueCompareUsizeNodeNodeWithType, MapValueCompareUsizeOpIndex,
    MapValueCompareUsizePairUsize, MapValueCompareUsizeUsizePairLabel, MapValueCompareUsizeZone,
    MapValueCompareV8InspectorSessionImplI32, MapValueCompareWasmCodeUsize, MapValueCompareWasmCompileControlsIsolate,
    MapValueCompareWireBytesRefU32,
};
#[cfg(feature = "v8")]
use crate::lib::memory::{
    AllocatorAccessorPairTagged, AllocatorI32PairF64, AllocatorI32PairI32String16, AllocatorNativeModule,
    AllocatorUsize, UniquePtrAccessorPair, UniquePtrElementsKind, UniquePtrIsizeValueType,
    UniquePtrNativeModuleCacheKey, UniquePtrPropertyKey, UniquePtrRpoNumberAllocator, UniquePtrSourceTextModuleHandle,
    UniquePtrString16TreeNode, UniquePtrString16ValueTypeLocation, UniquePtrU32TreeNodeZoneAllocator,
    UniquePtrValueNodeTuple, UniquePtrWeakCallbackItem, __construct_at_instruction_operand_value_type,
    __construct_at_value_type_value_type, __construct_at_value_type_value_type_2,
};
#[cfg(feature = "v8")]
use crate::lib::optional::OptionalMoveBaseNativeModule;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::measunit::MeasureUnit;
#[cfg(feature = "v8")]
use crate::lib::utility::{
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
use crate::src::ast::variables;
#[cfg(feature = "v8")]
use crate::src::ast::ast::CaseClause;
#[cfg(feature = "v8")]
use crate::src::ast::ast_source_ranges::AstNodeSourceRanges;
#[cfg(feature = "v8")]
use crate::src::ast::ast_value_factory::AstRawString;
#[cfg(feature = "v8")]
use crate::src::ast::modules::{AstModuleRequest, ModuleRequestComparer, SourceTextModuleDescriptorEntry};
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
    ChooseOneOfTwoPredecessorStatesDummy, ComputeStateFromManyPredecessorsVote, PhiMapValue, TopLevelLiveRange,
    UsePosition,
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
use crate::src::compiler::persistent_map::PersistentMap;
#[cfg(feature = "v8")]
use crate::src::compiler::schedule::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::graph::Block;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::OpIndex;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::loop_finder::BlockCmp;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::StoreOp;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_revec_reducer::{StoreInfoCompare, StoreLoadInfo};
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
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::marking_worklists::WeakCallbackItem;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::page_memory::PageMemoryRegion;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::remembered_set::OldToNewRememberedSetStruct;
#[cfg(feature = "v8")]
use crate::src::heap::memory_chunk::MemoryChunk;
#[cfg(feature = "v8")]
use crate::src::inspector::injected_script::ProtocolPromiseHandler;
#[cfg(feature = "v8")]
use crate::src::inspector::string_16::String16;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_console_message::V8ConsoleMessageStoragePerContextData;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger_agent_impl::BreakpointInfo;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_inspector_session_impl::V8InspectorSessionImpl;
#[cfg(feature = "v8")]
use crate::src::interpreter::bytecode_generator::SlotKind;
#[cfg(feature = "v8")]
use crate::src::libplatform::default_foreground_task_runner::DefaultForegroundTaskRunner;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_basic_block;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_compilation_unit::ContextScopeInfo;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_builder::OsrScopeState;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{
    Float64Constant, HeapConstant, HoleyFloat64Constant, InlinedAllocation, Int32Constant, IntPtrConstant, PropertyKey,
    RootConstant, SmiConstant, TaggedIndexConstant, TrustedConstant, Uint32Constant, ValueNode,
};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_post_hoc_optimizations_processors::BoundsCheckInfo;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_range::Range;
#[cfg(feature = "v8")]
use crate::src::objects::elements_kind::ElementsKind;
#[cfg(feature = "v8")]
use crate::src::objects::script::Script;
#[cfg(feature = "v8")]
use crate::src::objects::source_text_module::{AsyncEvaluationOrdinalCompare, SourceTextModule};
#[cfg(feature = "v8")]
use crate::src::objects::struct_::AccessorPair;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{Tagged, TaggedSmi};
#[cfg(feature = "v8")]
use crate::src::parsing::scanner::ScannerLocation;
#[cfg(feature = "v8")]
use crate::src::profiler::allocation_tracker::RangeStack;
#[cfg(feature = "v8")]
use crate::src::profiler::profile_generator::CodeEntryMapInfo;
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_ast::{Capture, Tree};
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
use crate::src::sandbox::segmented_table::SegmentedTableSegment;
#[cfg(feature = "v8")]
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTableEntry;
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
use crate::src::zone::zone_allocator::{
    ZoneAllocator, ZoneAllocatorAstRawString, ZoneAllocatorI32I32, ZoneAllocatorI32Node,
    ZoneAllocatorInlinedAllocation, ZoneAllocatorNodeFieldInfo, ZoneAllocatorNodeFieldOrElementValue,
    ZoneAllocatorNodePairBranchCondition, ZoneAllocatorNodePairNodeWithType, ZoneAllocatorParallelMove,
    ZoneAllocatorSourceTextModuleTreeNode, ZoneAllocatorStoreOp, ZoneAllocatorU32, ZoneAllocatorUsizeArray,
    ZoneAllocatorUsizePair, ZoneAllocatorValueNode, ZoneIntAllocator,
};
#[cfg(feature = "v8")]
use crate::src::zone::zone_compact_set::ZoneCompactSet;
#[cfg(feature = "v8")]
use crate::src::zone::zone_containers::{NodeVector, SmallZoneVector, ZoneMap, ZoneVector};
#[cfg(feature = "v8")]
use crate::src::zone::zone_list::ZoneList;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_internal::StrongRootAllocator;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::compare::strong_ordering;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::iterator::__wrap_iter;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::map::MapU32I32Allocator;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{
    ConstructWithNa, UniquePtrF32TreeNode, UniquePtrF64TreeNode, UniquePtrI16, UniquePtrI64, UniquePtrI8TreeNode,
    UniquePtrIsizeTreeNode, UniquePtrU64, UniquePtrU8TreeNode, __construct_at_i32, __construct_at_tuple_tuple_2,
    __construct_at_with_3_args_2, __construct_at_with_4_args_2,
};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::utility::{
    CallWithKeyType, PairI32TreeIterator, PairI32ValueTypeI32, PairStringTreeIterator,
    __try_key_extraction_closure_closure_2, __try_key_extraction_emplace_unique_closure,
    __try_key_extraction_piecewise_construct_t,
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
use crate::include::v8_persistent_handle::Global;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_script::Module;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_template::ObjectTemplate;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::machine_type::MachineRepresentation;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::source_position_table::PositionTableEntry;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::backend::instruction::{CompareOperandModuloType, Constant, Instruction};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::persistent_map::IterationOrder;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::cppgc_internal::heap_page::BasePage;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::heap::StrongRootAllocatorUsize;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::mutable_page::MutablePage;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::normal_page::NormalPage;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::regexp::regexp_nodes;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::value_type::CanonicalTypeIndex;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::wasm_opcodes::WasmOpcode;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::zone::zone_allocator::RecyclingZoneAllocator;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::test_::unittests::compiler::persistent_unittest::PersistentMapTestIterationOrderTestTestBodyBadHash;

//
// _NodePtr algorithms
//
// The algorithms taking _NodePtr are red black tree algorithms.  Those
// algorithms taking a parameter named __root should assume that __root
// points to a proper red black tree (unless otherwise specified).
//
// Each algorithm herein assumes that __root->__parent_ points to a non-null
// structure which has a member __left_ which points back to __root.  No other
// member is read or written to at __root->__parent_.
//
// __root->__parent_ will be referred to below (in comments only) as end_node.
// end_node->__left_ is an externably accessible lvalue for __root, and can be
// changed by node insertion and removal (without explicit reference to end_node).
//
// All nodes (with the exception of end_node), even the node referred to as
// __root, have a non-null __parent_ field.

/// Returns:  true if __x is a left child of its parent, else false
/// Precondition:  __x != nullptr.
#[inline]
pub unsafe fn __tree_is_left_child(__x: Ptr<__tree_node_base>) -> bool { __x == __x.__parent.__left }

/// Returns:  pointer to the left-most node under __x.
#[inline]
pub unsafe fn __tree_min(mut __x: Ptr<__tree_node_base>) -> Ptr<__tree_node_base> {
    while !__x.__left.is_null() {
        __x = __x.__left;
    }
    __x
}

/// Returns:  pointer to the right-most node under __x.
#[inline]
pub unsafe fn __tree_max(mut __x: Ptr<__tree_node_base>) -> Ptr<__tree_node_base> {
    while !__x.__right.is_null() {
        __x = __x.__right;
    }
    __x
}

/// Returns:  pointer to the next in-order node after __x.
pub unsafe fn __tree_next(mut __x: Ptr<__tree_node_base>) -> Ptr<__tree_node_base> {
    if !__x.__right.is_null() {
        return __tree_min(__x.__right);
    }
    while !__tree_is_left_child(__x) {
        __x = __x.__parent_unsafe();
    }
    __x.__parent_unsafe()
}

/// __tree_next_iter and __tree_prev_iter implement iteration through the tree. The order is as follows:
/// left sub-tree -> node -> right sub-tree. When the right-most node of a sub-tree is reached, we walk up the tree until
/// we find a node where we were in the left sub-tree. We are _always_ in a left sub-tree, since the __end_node_ points
/// to the actual root of the tree through a __left_ pointer. Incrementing the end() pointer is UB, so we can assume that
/// never happens.
#[inline]
pub unsafe fn __tree_next_iter(mut __x: Ptr<__tree_node_base>) -> Ptr<__tree_end_node> {
    if !__x.__right.is_null() {
        return __static_fancy_pointer_cast::<__tree_node_base, __tree_end_node>(__tree_min(__x.__right));
    }
    while !__tree_is_left_child(__x) {
        __x = __x.__parent_unsafe();
    }
    __static_fancy_pointer_cast_2(__x.__parent)
}

/// Returns:  pointer to the previous in-order node before __x.
/// Note: __x may be the end node.
#[inline]
pub unsafe fn __tree_prev_iter(__x: Ptr<__tree_end_node>) -> Ptr<__tree_node_base> {
    if !__x.__left.is_null() {
        return __tree_max(__x.__left);
    }
    let mut xx = __static_fancy_pointer_cast::<_, __tree_node_base>(__x);
    while __tree_is_left_child(xx) {
        xx = xx.__parent_unsafe();
    }
    xx.__parent_unsafe()
}

/// Effects:  Makes __x->__right_ the subtree root with __x as its left child
///           while preserving in-order order.
pub unsafe fn __tree_left_rotate(__x: Ptr<__tree_node_base>) {
    let y = __x.__right;
    __x.m().__right = y.__left;
    if !__x.__right.is_null() {
        __x.__right.__set_parent(__x);
    }
    y.m().__parent = __x.__parent;
    if __tree_is_left_child(__x) {
        __x.__parent.m().__left = y;
    } else {
        __x.__parent_unsafe().m().__right = y;
    }
    y.m().__left = __x;
    __x.__set_parent(y);
}

/// Effects:  Makes __x->__left_ the subtree root with __x as its right child
///           while preserving in-order order.
pub unsafe fn __tree_right_rotate(__x: Ptr<__tree_node_base>) {
    let y = __x.__left;
    __x.m().__left = y.__right;
    if !__x.__left.is_null() {
        __x.__left.__set_parent(__x);
    }
    y.m().__parent = __x.__parent;
    if __tree_is_left_child(__x) {
        __x.__parent.m().__left = y;
    } else {
        __x.__parent_unsafe().m().__right = y;
    }
    y.m().__right = __x;
    __x.__set_parent(y);
}

/// Effects:  Rebalances __root after attaching __x to a leaf.
/// Precondition:  __x has no children.
///                __x == __root or == a direct or indirect child of __root.
///                If __x were to be unlinked from __root (setting __root to
///                  nullptr if __root == __x), __tree_invariant(__root) == true.
/// Postcondition: __tree_invariant(end_node->__left_) == true.  end_node->__left_
///                may be different than the value passed in as __root.
pub unsafe fn __tree_balance_after_insert(__root: Ptr<__tree_node_base>, mut __x: Ptr<__tree_node_base>) {
    __x.m().__is_black = __x == __root;
    while __x != __root && !__x.__parent_unsafe().__is_black {
        // __x->__parent_ != __root because __x->__parent_->__is_black == false
        if __tree_is_left_child(__x.__parent_unsafe()) {
            let y = __x.__parent_unsafe().__parent_unsafe().__right;
            if !y.is_null() && !y.__is_black {
                __x = __x.__parent_unsafe();
                __x.m().__is_black = true;
                __x = __x.__parent_unsafe();
                __x.m().__is_black = __x == __root;
                y.m().__is_black = true;
            } else {
                if !__tree_is_left_child(__x) {
                    __x = __x.__parent_unsafe();
                    __tree_left_rotate(__x);
                }
                __x = __x.__parent_unsafe();
                __x.m().__is_black = true;
                __x = __x.__parent_unsafe();
                __x.m().__is_black = false;
                __tree_right_rotate(__x);
                break;
            }
        } else {
            let y = __x.__parent_unsafe().__parent.__left;
            if !y.is_null() && !y.__is_black {
                __x = __x.__parent_unsafe();
                __x.m().__is_black = true;
                __x = __x.__parent_unsafe();
                __x.m().__is_black = __x == __root;
                y.m().__is_black = true;
            } else {
                if __tree_is_left_child(__x) {
                    __x = __x.__parent_unsafe();
                    __tree_right_rotate(__x);
                }
                __x = __x.__parent_unsafe();
                __x.m().__is_black = true;
                __x = __x.__parent_unsafe();
                __x.m().__is_black = false;
                __tree_left_rotate(__x);
                break;
            }
        }
    }
}

/// Precondition:  __z == __root or == a direct or indirect child of __root.
/// Effects:  unlinks __z from the tree rooted at __root, rebalancing as needed.
/// Postcondition: __tree_invariant(end_node->__left_) == true && end_node->__left_
///                nor any of its children refer to __z.  end_node->__left_
///                may be different than the value passed in as __root.
pub unsafe fn __tree_remove(mut __root: Ptr<__tree_node_base>, __z: Ptr<__tree_node_base>) {
    // __z will be removed from the tree.  Client still needs to destruct/deallocate it
    // __y is either __z, or if __z has two children, __tree_next(__z).
    // __y will have at most one child.
    // __y will be the initial hole in the tree (make the hole at a leaf)
    let y: Ptr<__tree_node_base> = if __z.__left.is_null() || __z.__right.is_null() { __z } else { __tree_next(__z) };
    // __x is __y's possibly null single child
    let mut x: Ptr<__tree_node_base> = if !y.__left.is_null() { y.__left } else { y.__right };
    // __w is __x's possibly null uncle (will become __x's sibling)
    let mut w: Ptr<__tree_node_base> = Ptr::null();
    // link __x to __y's parent, and find __w
    if !x.is_null() {
        x.m().__parent = y.__parent;
    }
    if __tree_is_left_child(y) {
        y.__parent.m().__left = x;
        if y != __root {
            w = y.__parent_unsafe().__right;
        } else {
            __root = x; // __w == nullptr
        }
    } else {
        y.__parent_unsafe().m().__right = x;
        // __y can't be root if it is a right child
        w = y.__parent.__left;
    }
    let removed_black = y.__is_black;
    // If we didn't remove __z, do so now by splicing in __y for __z,
    //    but copy __z's color.  This does not impact __x or __w.
    if y != __z {
        // __z->__left_ != nulptr but __z->__right_ might == __x == nullptr
        y.m().__parent = __z.__parent;
        if __tree_is_left_child(__z) {
            y.__parent.m().__left = y;
        } else {
            y.__parent_unsafe().m().__right = y;
        }
        y.m().__left = __z.__left;
        y.__left.__set_parent(y);
        y.m().__right = __z.__right;
        if !y.__right.is_null() {
            y.__right.__set_parent(y);
        }
        y.m().__is_black = __z.__is_black;
        if __root == __z {
            __root = y;
        }
    }
    // There is no need to rebalance if we removed a red, or if we removed
    //     the last node.
    if removed_black && !__root.is_null() {
        // Rebalance:
        // __x has an implicit black color (transferred from the removed __y)
        //    associated with it, no matter what its color is.
        // If __x is __root (in which case it can't be null), it is supposed
        //    to be black anyway, and if it is doubly black, then the double
        //    can just be ignored.
        // If __x is red (in which case it can't be null), then it can absorb
        //    the implicit black just by setting its color to black.
        // Since __y was black and only had one child (which __x points to), __x
        //   is either red with no children, else null, otherwise __y would have
        //   different black heights under left and right pointers.
        // if (__x == __root || __x != nullptr && !__x->__is_black_)
        if !x.is_null() {
            x.m().__is_black = true;
        } else {
            //  Else __x isn't root, and is "doubly black", even though it may
            //     be null.  __w can not be null here, else the parent would
            //     see a black height >= 2 on the __x side and a black height
            //     of 1 on the __w side (__w must be a non-null black or a red
            //     with a non-null black child).
            loop {
                // if x is left child
                if !__tree_is_left_child(w) {
                    if !w.__is_black {
                        w.m().__is_black = true;
                        w.__parent_unsafe().m().__is_black = false;
                        __tree_left_rotate(w.__parent_unsafe());
                        // __x is still valid
                        // reset __root only if necessary
                        if __root == w.__left {
                            __root = w;
                        }
                        // reset sibling, and it still can't be null
                        w = w.__left.__right;
                    }
                    // __w->__is_black_ is now true, __w may have null children
                    // __w has a red child
                    if (w.__left.is_null() || w.__left.__is_black) && (w.__right.is_null() || w.__right.__is_black) {
                        w.m().__is_black = false;
                        x = w.__parent_unsafe();
                        // __x can no longer be null
                        if x == __root || !x.__is_black {
                            x.m().__is_black = true;
                            break;
                        }
                        // reset sibling, and it still can't be null
                        w = if __tree_is_left_child(x) { x.__parent_unsafe().__right } else { x.__parent.__left };
                        // continue;
                    } else {
                        if w.__right.is_null() || w.__right.__is_black {
                            // __w left child is non-null and red
                            w.__left.m().__is_black = true;
                            w.m().__is_black = false;
                            __tree_right_rotate(w);
                            // __w is known not to be root, so root hasn't changed
                            // reset sibling, and it still can't be null
                            w = w.__parent_unsafe();
                        }
                        // __w has a right red child, left child may be null
                        w.m().__is_black = w.__parent_unsafe().__is_black;
                        w.__parent_unsafe().m().__is_black = true;
                        w.__right.m().__is_black = true;
                        __tree_left_rotate(w.__parent_unsafe());
                        break;
                    }
                } else {
                    if !w.__is_black {
                        w.m().__is_black = true;
                        w.__parent_unsafe().m().__is_black = false;
                        __tree_right_rotate(w.__parent_unsafe());
                        // __x is still valid
                        // reset __root only if necessary
                        if __root == w.__right {
                            __root = w;
                        }
                        // reset sibling, and it still can't be null
                        w = w.__right.__left;
                    }
                    // __w->__is_black_ is now true, __w may have null children
                    // __w has a red child
                    if (w.__left.is_null() || w.__left.__is_black) && (w.__right.is_null() || w.__right.__is_black) {
                        w.m().__is_black = false;
                        x = w.__parent_unsafe();
                        // __x can no longer be null
                        if !x.__is_black || x == __root {
                            x.m().__is_black = true;
                            break;
                        }
                        // reset sibling, and it still can't be null
                        w = if __tree_is_left_child(x) { x.__parent_unsafe().__right } else { x.__parent.__left };
                        // continue;
                    } else {
                        if w.__left.is_null() || w.__left.__is_black {
                            // __w right child is non-null and red
                            w.__right.m().__is_black = true;
                            w.m().__is_black = false;
                            __tree_left_rotate(w);
                            // __w is known not to be root, so root hasn't changed
                            // reset sibling, and it still can't be null
                            w = w.__parent_unsafe();
                        }
                        // __w has a left red child, right child may be null
                        w.m().__is_black = w.__parent_unsafe().__is_black;
                        w.__parent_unsafe().m().__is_black = true;
                        w.__left.m().__is_black = true;
                        __tree_right_rotate(w.__parent_unsafe());
                        break;
                    }
                }
            }
        }
    }
}

// node

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_end_node {
    pub __left: Ptr<__tree_node_base>,
}

impl __tree_end_node {
    #[inline]
    pub unsafe fn new() -> Self { Self { __left: Ptr::null() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_base {
    pub base: __tree_end_node,
    pub __right: Ptr<__tree_node_base>,
    pub __parent: Ptr<__tree_end_node>,
    pub __is_black: bool,
}

rt::derives!(__tree_node_base, base: __tree_end_node);

impl __tree_node_base {
    #[inline]
    pub unsafe fn __parent_unsafe(&self) -> Ptr<Self> { __static_fancy_pointer_cast::<_, Self>(self.__parent) }

    #[inline]
    pub unsafe fn __set_parent(&self, __p: Ptr<Self>) {
        self.m().__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(__p);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: __tree_end_node::new(), __right: Ptr::null(), __parent: Ptr::null(), __is_black: false }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_2<_Tp, T = _Tp> {
    pub base: __tree_end_node,
    pub __right: Ptr<__tree_node_base>,
    pub __parent: Ptr<__tree_end_node>,
    pub __is_black: bool,
    pub __value: T,
    pub _of: PhantomData<_Tp>,
}

rt::derives!([_Tp: Copy, T: Copy] __tree_node_2<_Tp, T>, base: __tree_end_node);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node<_Tp, T> {
    pub base: __tree_node_base,
    pub __value: T,
    pub _of: PhantomData<_Tp>,
}

rt::derives!([_Tp: Copy, T: Copy] __tree_node<_Tp, T>, base: __tree_node_base);

#[cfg(feature = "benchmarks")]
pub type TreeNodeObjectTemplate = __tree_node<
    __value_type<Ptr<WrapperTypeInfo>, Global<ObjectTemplate>>,
    pair<Ptr<WrapperTypeInfo>, Global<ObjectTemplate>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeNodeSymbolFn = __tree_node<
    __value_type<Option<unsafe fn(*mut Ptr<i8>) -> bool>, Symbol>,
    pair<Option<unsafe fn(*mut Ptr<i8>) -> bool>, Symbol>,
>;

pub type TreeNodeStringConst = __tree_node<__value_type<string, string>, pair<string, string>>;

#[cfg(feature = "v8")]
pub type TreeNodeMeasureUnit = __tree_node<__value_type<string, MeasureUnit>, pair<string, MeasureUnit>>;

#[cfg(feature = "v8")]
pub type TreeNodePageMemoryRegion =
    __tree_node<__value_type<Ptr<u8>, Ptr<PageMemoryRegion>>, pair<Ptr<u8>, Ptr<PageMemoryRegion>>>;

#[cfg(feature = "v8")]
pub type TreeNodeSourceTextModuleDescriptorEntry = __tree_node<
    __value_type<Ptr<AstRawString>, Ptr<SourceTextModuleDescriptorEntry>>,
    pair<Ptr<AstRawString>, Ptr<SourceTextModuleDescriptorEntry>>,
>;

#[cfg(feature = "v8")]
pub type TreeNodeAstRawString = __tree_node<
    __value_type<Ptr<AstRawString>, pair<Ptr<AstRawString>, ScannerLocation>>,
    pair<Ptr<AstRawString>, pair<Ptr<AstRawString>, ScannerLocation>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeNodeStringBasicStringExternMacro =
    __tree_node<__value_type<Ptr<ExternMacro>, string>, pair<Ptr<ExternMacro>, string>>;

pub type TreeNodeU8Ptr = __tree_node<__value_type<Ptr<Ptr<rt::c_void>>, Ptr<u8>>, pair<Ptr<Ptr<rt::c_void>>, Ptr<u8>>>;

#[cfg(feature = "cctest")]
pub type TreeNodeCodeEventEntry =
    __tree_node<__value_type<Ptr<rt::c_void>, CodeEventEntry>, pair<Ptr<rt::c_void>, CodeEventEntry>>;

#[cfg(feature = "testing")]
pub type TreeNodeMockObjectState =
    __tree_node<__value_type<Ptr<rt::c_void>, MockObjectState>, pair<Ptr<rt::c_void>, MockObjectState>>;

pub type TreeNodeU32F64 = __tree_node<__value_type<f64, u32>, pair<f64, u32>>;

#[cfg(feature = "v8")]
pub type TreeNodeOsrScopeState = __tree_node<__value_type<i32, OsrScopeState>, pair<i32, OsrScopeState>>;

#[cfg(feature = "benchmarks")]
pub type TreeNodePerFamilyRunReports =
    __tree_node<__value_type<i32, PerFamilyRunReports>, pair<i32, PerFamilyRunReports>>;

#[cfg(feature = "unittests")]
pub type TreeNodeInstruction = __tree_node<__value_type<i32, Ptr<Instruction>>, pair<i32, Ptr<Instruction>>>;

#[cfg(feature = "testing")]
pub type TreeNodeDevToolsSession = __tree_node<
    __value_type<i32, BasicPersistent<DevToolsSession, StrongPersistentPolicy>>,
    pair<i32, BasicPersistent<DevToolsSession, StrongPersistentPolicy>>,
>;

#[cfg(feature = "v8")]
pub type TreeNodeStackSegment = __tree_node<__value_type<i32, StackSegment>, pair<i32, StackSegment>>;

pub type TreeNodeI32I32ValueType = __tree_node_2<__value_type<i32, i32>, pair<i32, i32>>;

pub type TreeNodeI32Pair = __tree_node_2<__value_type<i32, pair<i32, i32>>, pair<i32, pair<i32, i32>>>;

pub type TreeNodeStringBasicStringI32 = __tree_node<__value_type<i32, string>, pair<i32, string>>;

pub type TreeNodeI32UnorderedSet =
    __tree_node<__value_type<i32, UnorderedSetI32EqualTo>, pair<i32, UnorderedSetI32EqualTo>>;

#[cfg(feature = "testing")]
pub type TreeNodeContext = __tree_node<__value_type<i32, VectorContextGlobal>, pair<i32, VectorContextGlobal>>;

pub type TreeNodeU32I32 = __tree_node_2<__value_type<i32, u32>, pair<i32, u32>>;

pub type TreeNodeUsizeI32 = __tree_node<__value_type<i32, usize>, pair<i32, usize>>;

#[cfg(feature = "unittests")]
pub type TreeNodeI32MoveOnlyType = __tree_node_2<__value_type<i32, MoveOnlyType<i32>>, pair<i32, MoveOnlyType<i32>>>;

#[cfg(feature = "v8")]
pub type TreeNodeCaseClause = __tree_node<__value_type<i32, Ptr<CaseClause>>, pair<i32, Ptr<CaseClause>>>;

#[cfg(feature = "v8")]
pub type TreeNodeScript = __tree_node<__value_type<i32, Handle_2<Script>>, pair<i32, Handle_2<Script>>>;

#[cfg(feature = "v8")]
pub type TreeNodeJumpInfo = __tree_node_2<__value_type<i32, JumpInfo>, pair<i32, JumpInfo>>;

#[cfg(feature = "unittests")]
pub type TreeNodeMutablePage = __tree_node<__value_type<i32, Ptr<MutablePage>>, pair<i32, Ptr<MutablePage>>>;

#[cfg(feature = "v8")]
pub type TreeNodeI32ZoneMap =
    __tree_node<__value_type<i32, Ptr<ZoneMap<i32, Ptr<BasicBlock>>>>, pair<i32, Ptr<ZoneMap<i32, Ptr<BasicBlock>>>>>;

#[cfg(feature = "v8")]
pub type TreeNodeBasicBlock = __tree_node<__value_type<i32, Ptr<BasicBlock>>, pair<i32, Ptr<BasicBlock>>>;

#[cfg(feature = "v8")]
pub type TreeNodeBytecodeGraphBuilderEnvironment = __tree_node<
    __value_type<i32, Ptr<BytecodeGraphBuilderEnvironment>>,
    pair<i32, Ptr<BytecodeGraphBuilderEnvironment>>,
>;

#[cfg(feature = "unittests")]
pub type TreeNodeConstant = __tree_node<__value_type<i32, Constant>, pair<i32, Constant>>;

#[cfg(feature = "v8")]
pub type TreeNodeInductionVariable =
    __tree_node<__value_type<i32, Ptr<InductionVariable>>, pair<i32, Ptr<InductionVariable>>>;

#[cfg(feature = "v8")]
pub type TreeNodeNodePersistentMapI32 = __tree_node<
    __value_type<i32, PersistentMap<Ptr<Node>, FieldOrElementValue>>,
    pair<i32, PersistentMap<Ptr<Node>, FieldOrElementValue>>,
>;

#[cfg(feature = "v8")]
pub type TreeNodePhiMapValue = __tree_node<__value_type<i32, Ptr<PhiMapValue>>, pair<i32, Ptr<PhiMapValue>>>;

#[cfg(feature = "unittests")]
pub type TreeNodeBlock = __tree_node<__value_type<i32, Ptr<Block>>, pair<i32, Ptr<Block>>>;

#[cfg(feature = "v8")]
pub type TreeNodeContextScopeInfo = __tree_node<__value_type<i32, ContextScopeInfo>, pair<i32, ContextScopeInfo>>;

#[cfg(feature = "v8")]
pub type TreeNodeInt32Constant = __tree_node<__value_type<i32, Ptr<Int32Constant>>, pair<i32, Ptr<Int32Constant>>>;

#[cfg(feature = "v8")]
pub type TreeNodeSmiConstant = __tree_node<__value_type<i32, Ptr<SmiConstant>>, pair<i32, Ptr<SmiConstant>>>;

#[cfg(feature = "v8")]
pub type TreeNodeTaggedIndexConstant =
    __tree_node<__value_type<i32, Ptr<TaggedIndexConstant>>, pair<i32, Ptr<TaggedIndexConstant>>>;

#[cfg(feature = "v8")]
pub type TreeNodePerContextData = __tree_node<
    __value_type<i32, V8ConsoleMessageStoragePerContextData>,
    pair<i32, V8ConsoleMessageStoragePerContextData>,
>;

#[cfg(feature = "v8")]
pub type TreeNodeV8InspectorSessionImpl =
    __tree_node<__value_type<i32, Ptr<V8InspectorSessionImpl>>, pair<i32, Ptr<V8InspectorSessionImpl>>>;

#[cfg(feature = "v8")]
pub type TreeNodeIntPtrConstant =
    __tree_node<__value_type<isize, Ptr<IntPtrConstant>>, pair<isize, Ptr<IntPtrConstant>>>;

#[cfg(feature = "v8")]
pub type TreeNodeLabelArray = __tree_node<__value_type<array<usize, 4>, Label>, pair<array<usize, 4>, Label>>;

#[cfg(feature = "v8")]
pub type TreeNodeF64 = __tree_node<__value_type<pair<i32, String16>, f64>, pair<pair<i32, String16>, f64>>;

#[cfg(feature = "v8")]
pub type TreeNodeI32I32Pair = __tree_node<__value_type<pair<i32, String16>, i32>, pair<pair<i32, String16>, i32>>;

pub type TreeNodeI32Isize = __tree_node<__value_type<pair<isize, isize>, i32>, pair<pair<isize, isize>, i32>>;

pub type TreeNodeBoolUsizePair = __tree_node<__value_type<pair<usize, usize>, bool>, pair<pair<usize, usize>, bool>>;

pub type TreeNodeU32UsizePair = __tree_node<__value_type<pair<usize, usize>, u32>, pair<pair<usize, usize>, u32>>;

#[cfg(feature = "v8")]
pub type TreeNodeLabelPair = __tree_node<__value_type<pair<usize, usize>, Label>, pair<pair<usize, usize>, Label>>;

#[cfg(feature = "v8")]
pub type TreeNodeBranchCondition =
    __tree_node<__value_type<pair<Ptr<Node>, usize>, BranchCondition>, pair<pair<Ptr<Node>, usize>, BranchCondition>>;

#[cfg(feature = "v8")]
pub type TreeNodeNodeWithType =
    __tree_node<__value_type<pair<Ptr<Node>, usize>, NodeWithType>, pair<pair<Ptr<Node>, usize>, NodeWithType>>;

#[cfg(feature = "v8")]
pub type TreeNodeInstructionOperand = __tree_node<
    __value_type<pair<Ptr<ParallelMove>, InstructionOperand>, InstructionOperand>,
    pair<pair<Ptr<ParallelMove>, InstructionOperand>, InstructionOperand>,
>;

#[cfg(feature = "cctest")]
pub type TreeNodeCcTest = __tree_node<__value_type<string, Ptr<CcTest>>, pair<string, Ptr<CcTest>>>;

#[cfg(feature = "benchmarks")]
pub type TreeNodeCounterStat = __tree_node<__value_type<string, CounterStat>, pair<string, CounterStat>>;

#[cfg(feature = "unittests")]
pub type TreeNodeValue = __tree_node<__value_type<string, Value>, pair<string, Value>>;

#[cfg(feature = "benchmarks")]
pub type TreeNodeCounter = __tree_node<__value_type<string, Counter>, pair<string, Counter>>;

#[cfg(feature = "torque_base")]
pub type TreeNodeJsonObject = __tree_node<__value_type<string, Ptr<JsonObject>>, pair<string, Ptr<JsonObject>>>;

#[cfg(feature = "torque_base")]
pub type TreeNodeAggregateType =
    __tree_node<__value_type<string, Ptr<AggregateType>>, pair<string, Ptr<AggregateType>>>;

#[cfg(feature = "torque_base")]
pub type TreeNodeClassType = __tree_node<__value_type<string, Ptr<ClassType>>, pair<string, Ptr<ClassType>>>;

pub type TreeNodeI32String = __tree_node<__value_type<string, i32>, pair<string, i32>>;

#[cfg(feature = "redline")]
pub type TreeNodeSelectorRegistryEntry =
    __tree_node<__value_type<string, SelectorRegistryEntry<Program>>, pair<string, SelectorRegistryEntry<Program>>>;

#[cfg(feature = "redline")]
pub type TreeNodeSelectorRegistryEntry_2 =
    __tree_node<__value_type<string, SelectorRegistryEntry<Generator>>, pair<string, SelectorRegistryEntry<Generator>>>;

#[cfg(feature = "redline")]
pub type TreeNodeSelectorRegistryEntry_3 =
    __tree_node<__value_type<string, SelectorRegistryEntry<Mutator>>, pair<string, SelectorRegistryEntry<Mutator>>>;

pub type TreeNodeStringMapUsize = __tree_node<__value_type<string, MapUsizeString>, pair<string, MapUsizeString>>;

#[cfg(feature = "torque_base")]
pub type TreeNodeStringMapSourcePosition =
    __tree_node<__value_type<string, MapSourcePosition>, pair<string, MapSourcePosition>>;

pub type TreeNodeUsizePairString =
    __tree_node<__value_type<string, pair<usize, usize>>, pair<string, pair<usize, usize>>>;

#[cfg(feature = "torque_base")]
pub type TreeNodeAnnotationParameter = __tree_node<
    __value_type<string, pair<AnnotationParameter, SourcePosition>>,
    pair<string, pair<AnnotationParameter, SourcePosition>>,
>;

pub type TreeNodeI32Vector =
    __tree_node<__value_type<string, UniquePtrI32VectorDefaultDelete>, pair<string, UniquePtrI32VectorDefaultDelete>>;

#[cfg(feature = "testing")]
pub type TreeNodeTypeParameterizedTestSuiteInfo =
    __tree_node<__value_type<string, TypeParameterizedTestSuiteInfo>, pair<string, TypeParameterizedTestSuiteInfo>>;

pub type TreeNodeUsizeString = __tree_node<__value_type<string, usize>, pair<string, usize>>;

#[cfg(feature = "unittests")]
pub type TreeNodeExportSnapshot = __tree_node<__value_type<string, ExportSnapshot>, pair<string, ExportSnapshot>>;

#[cfg(feature = "unittests")]
pub type TreeNodeModule = __tree_node<__value_type<string, Global<Module>>, pair<string, Global<Module>>>;

pub type TreeNodeTimeTicks = __tree_node<__value_type<string, TimeTicks>, pair<string, TimeTicks>>;

#[cfg(feature = "v8")]
pub type TreeNodeOrderedStats = __tree_node<__value_type<string, OrderedStats>, pair<string, OrderedStats>>;

#[cfg(feature = "v8")]
pub type TreeNodePhaseStats = __tree_node<__value_type<string, PhaseStats>, pair<string, PhaseStats>>;

#[cfg(feature = "cctest")]
pub type TreeNodeSymbolInfo = __tree_node<__value_type<string, SymbolInfo>, pair<string, SymbolInfo>>;

#[cfg(feature = "unittests")]
pub type TreeNodeCapturedOperation =
    __tree_node<__value_type<string, CapturedOperation>, pair<string, CapturedOperation>>;

#[cfg(feature = "torque_base")]
pub type TreeNodeBitFieldStructDeclaration =
    __tree_node<__value_type<string, Ptr<BitFieldStructDeclaration>>, pair<string, Ptr<BitFieldStructDeclaration>>>;

#[cfg(feature = "torque_base")]
pub type TreeNodeLocalValue = __tree_node<__value_type<string, LocalValue>, pair<string, LocalValue>>;

#[cfg(feature = "torque_base")]
pub type TreeNodeSourceIdString = __tree_node<__value_type<string, SourceId>, pair<string, SourceId>>;

#[cfg(feature = "torque_base")]
pub type TreeNodeSourcePosition = __tree_node<__value_type<string, SourcePosition>, pair<string, SourcePosition>>;

#[cfg(feature = "torque_base")]
pub type TreeNodeSymbolString = __tree_node<__value_type<string, Symbol>, pair<string, Symbol>>;

#[cfg(feature = "torque_base")]
pub type TreeNodeVisitResult = __tree_node<__value_type<string, VisitResult>, pair<string, VisitResult>>;

#[cfg(feature = "torque_base")]
pub type TreeNodeJsonValue = __tree_node<__value_type<string, JsonValue>, pair<string, JsonValue>>;

#[cfg(feature = "unittests")]
pub type TreeNodeCanonicalTypeIndex =
    __tree_node<__value_type<string, CanonicalTypeIndex>, pair<string, CanonicalTypeIndex>>;

pub type TreeNodeI32StringView = __tree_node<__value_type<string_view, i32>, pair<string_view, i32>>;

pub type TreeNodeU8 = __tree_node_2<__value_type<u8, u8>, pair<u8, u8>>;

pub type TreeNodeBoolU32 = __tree_node_2<__value_type<u32, bool>, pair<u32, bool>>;

pub type TreeNodeI32U32 = __tree_node_2<__value_type<u32, i32>, pair<u32, i32>>;

pub type TreeNodeStringBasicStringU32 = __tree_node<__value_type<u32, string>, pair<u32, string>>;

pub type TreeNodeU32PairU8 = __tree_node<__value_type<u32, VectorU32PairU8>, pair<u32, VectorU32PairU8>>;

#[cfg(feature = "v8")]
pub type TreeNodeU32PairCallTargetVector =
    __tree_node<__value_type<u32, VectorU32PairCallTargetVector>, pair<u32, VectorU32PairCallTargetVector>>;

#[cfg(feature = "v8")]
pub type TreeNodeI8UniqueArray = __tree_node<__value_type<u32, VectorI8UniqueArray>, pair<u32, VectorI8UniqueArray>>;

pub type TreeNodeU32U32 = __tree_node_2<__value_type<u32, u32>, pair<u32, u32>>;

#[cfg(feature = "v8")]
pub type TreeNodeInliningTree =
    __tree_node<__value_type<u32, Vector<Ptr<InliningTree>>>, pair<u32, Vector<Ptr<InliningTree>>>>;

#[cfg(feature = "v8")]
pub type TreeNodeNodeObservation =
    __tree_node<__value_type<u32, Ptr<NodeObservation>>, pair<u32, Ptr<NodeObservation>>>;

#[cfg(feature = "v8")]
pub type TreeNodeNodePersistentMapU32 = __tree_node<
    __value_type<u32, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>,
    pair<u32, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>,
>;

#[cfg(feature = "v8")]
pub type TreeNodeUint32Constant = __tree_node<__value_type<u32, Ptr<Uint32Constant>>, pair<u32, Ptr<Uint32Constant>>>;

#[cfg(feature = "v8")]
pub type TreeNodeMovableLabel = __tree_node_2<__value_type<u32, MovableLabel>, pair<u32, MovableLabel>>;

#[cfg(feature = "v8")]
pub type TreeNodeNameMap = __tree_node<__value_type<u32, NameMap>, pair<u32, NameMap>>;

#[cfg(feature = "v8")]
pub type TreeNodeCompilationPriority =
    __tree_node_2<__value_type<u32, CompilationPriority>, pair<u32, CompilationPriority>>;

#[cfg(feature = "v8")]
pub type TreeNodeWireBytesRef = __tree_node_2<__value_type<u32, WireBytesRef>, pair<u32, WireBytesRef>>;

pub type TreeNodeBoolUsizeValueType = __tree_node<__value_type<usize, bool>, pair<usize, bool>>;

pub type TreeNodeI32Usize = __tree_node<__value_type<usize, i32>, pair<usize, i32>>;

#[cfg(feature = "redline")]
pub type TreeNodeSignatureInfo = __tree_node<__value_type<usize, SignatureInfo>, pair<usize, SignatureInfo>>;

#[cfg(feature = "v8")]
pub type TreeNodeUsizePairUsize =
    __tree_node<__value_type<usize, pair<usize, Ptr<NativeModule>>>, pair<usize, pair<usize, Ptr<NativeModule>>>>;

pub type TreeNodeU32UsizeValueType = __tree_node<__value_type<usize, u32>, pair<usize, u32>>;

pub type TreeNodeUsizeUsize = __tree_node<__value_type<usize, usize>, pair<usize, usize>>;

#[cfg(feature = "unittests")]
pub type TreeNodeUsizeMoveOnlyType =
    __tree_node<__value_type<usize, MoveOnlyType<usize>>, pair<usize, MoveOnlyType<usize>>>;

#[cfg(feature = "v8")]
pub type TreeNodeRangeStack = __tree_node<__value_type<usize, RangeStack>, pair<usize, RangeStack>>;

#[cfg(feature = "v8")]
pub type TreeNodeCodeEntryMapInfo = __tree_node<__value_type<usize, CodeEntryMapInfo>, pair<usize, CodeEntryMapInfo>>;

#[cfg(feature = "v8")]
pub type TreeNodeJitAllocation = __tree_node<__value_type<usize, JitAllocation>, pair<usize, JitAllocation>>;

#[cfg(feature = "v8")]
pub type TreeNodeJitPage = __tree_node<__value_type<usize, Ptr<JitPage>>, pair<usize, Ptr<JitPage>>>;

pub type TreeNodeWasmCodePointer = __tree_node<__value_type<usize, WasmCodePointer>, pair<usize, WasmCodePointer>>;

#[cfg(feature = "v8")]
pub type TreeNodeFloat64Constant =
    __tree_node<__value_type<usize, Ptr<Float64Constant>>, pair<usize, Ptr<Float64Constant>>>;

#[cfg(feature = "v8")]
pub type TreeNodeHeapConstantUsize =
    __tree_node<__value_type<usize, Ptr<HeapConstant>>, pair<usize, Ptr<HeapConstant>>>;

#[cfg(feature = "v8")]
pub type TreeNodeHoleyFloat64Constant =
    __tree_node<__value_type<usize, Ptr<HoleyFloat64Constant>>, pair<usize, Ptr<HoleyFloat64Constant>>>;

#[cfg(feature = "v8")]
pub type TreeNodeWasmCode = __tree_node<__value_type<usize, Ptr<WasmCode>>, pair<usize, Ptr<WasmCode>>>;

#[cfg(feature = "unittests")]
pub type TreeNodeStringBasicStringCrashKeyId = __tree_node<__value_type<CrashKeyId, string>, pair<CrashKeyId, string>>;

#[cfg(feature = "v8")]
pub type TreeNodeDefaultForegroundTaskRunner = __tree_node<
    __value_type<Ptr<Isolate>, shared_ptr<DefaultForegroundTaskRunner>>,
    pair<Ptr<Isolate>, shared_ptr<DefaultForegroundTaskRunner>>,
>;

#[cfg(feature = "v8")]
pub type TreeNodeWasmCompileControls =
    __tree_node<__value_type<Ptr<Isolate>, WasmCompileControls>, pair<Ptr<Isolate>, WasmCompileControls>>;

#[cfg(feature = "unittests")]
pub type TreeNodeI32UseCounterFeature =
    __tree_node_2<__value_type<UseCounterFeature, i32>, pair<UseCounterFeature, i32>>;

#[cfg(feature = "v8")]
pub type TreeNodeTree = __tree_node<__value_type<Vector<u32>, Ptr<Tree>>, pair<Vector<u32>, Ptr<Tree>>>;

#[cfg(feature = "v8")]
pub type TreeNodeHeadAndTailIsolate =
    __tree_node<__value_type<Ptr<isolate::Isolate>, HeadAndTail>, pair<Ptr<isolate::Isolate>, HeadAndTail>>;

#[cfg(feature = "unittests")]
pub type TreeNodeI32MachineRepresentation =
    __tree_node_2<__value_type<MachineRepresentation, i32>, pair<MachineRepresentation, i32>>;

#[cfg(feature = "v8")]
pub type TreeNodeRootConstant =
    __tree_node<__value_type<RootIndex, Ptr<RootConstant>>, pair<RootIndex, Ptr<RootConstant>>>;

#[cfg(feature = "v8")]
pub type TreeNodeU32Smi = __tree_node<__value_type<TaggedSmi, u32>, pair<TaggedSmi, u32>>;

#[cfg(feature = "v8")]
pub type TreeNodeUsizeZone = __tree_node<__value_type<Ptr<Zone>, usize>, pair<Ptr<Zone>, usize>>;

#[cfg(feature = "v8")]
pub type TreeNodeAstNodeSourceRanges = __tree_node<
    __value_type<Ptr<ZoneObject>, Ptr<AstNodeSourceRanges>>,
    pair<Ptr<ZoneObject>, Ptr<AstNodeSourceRanges>>,
>;

#[cfg(feature = "v8")]
pub type TreeNodeMigrateMovesDummy =
    __tree_node<__value_type<MoveKey, MigrateMovesDummy>, pair<MoveKey, MigrateMovesDummy>>;

#[cfg(feature = "v8")]
pub type TreeNodeUsizeMoveKey = __tree_node<__value_type<MoveKey, usize>, pair<MoveKey, usize>>;

#[cfg(feature = "v8")]
pub type TreeNodeNodeBasicBlock =
    __tree_node<__value_type<Ptr<BasicBlock>, Ptr<Node>>, pair<Ptr<BasicBlock>, Ptr<Node>>>;

#[cfg(feature = "v8")]
pub type TreeNodeNodeCodeAssemblerVariableImpl = __tree_node<
    __value_type<Ptr<CodeAssemblerVariableImpl>, Ptr<Node>>,
    pair<Ptr<CodeAssemblerVariableImpl>, Ptr<Node>>,
>;

#[cfg(feature = "v8")]
pub type TreeNodeHeapConstantHeapObjectRef =
    __tree_node<__value_type<HeapObjectRef, Ptr<HeapConstant>>, pair<HeapObjectRef, Ptr<HeapConstant>>>;

#[cfg(feature = "v8")]
pub type TreeNodeTrustedConstant =
    __tree_node<__value_type<HeapObjectRef, Ptr<TrustedConstant>>, pair<HeapObjectRef, Ptr<TrustedConstant>>>;

#[cfg(feature = "v8")]
pub type TreeNodeUsePosition = __tree_node<
    __value_type<Ptr<InstructionOperand>, Ptr<UsePosition>>,
    pair<Ptr<InstructionOperand>, Ptr<UsePosition>>,
>;

#[cfg(feature = "v8")]
pub type TreeNodeI32InstructionOperand =
    __tree_node<__value_type<InstructionOperand, i32>, pair<InstructionOperand, i32>>;

#[cfg(feature = "unittests")]
pub type TreeNodeMachineRepresentation = __tree_node<
    __value_type<InstructionOperand, MachineRepresentation>,
    pair<InstructionOperand, MachineRepresentation>,
>;

#[cfg(feature = "v8")]
pub type TreeNodeAssessment =
    __tree_node<__value_type<InstructionOperand, Ptr<Assessment>>, pair<InstructionOperand, Ptr<Assessment>>>;

#[cfg(feature = "v8")]
pub type TreeNodeMapRefZoneVector =
    __tree_node<__value_type<MapRef, ZoneVector<MapRef>>, pair<MapRef, ZoneVector<MapRef>>>;

#[cfg(feature = "v8")]
pub type TreeNodeMapRefZoneCompactSet =
    __tree_node<__value_type<Ptr<Node>, ZoneCompactSet<MapRef>>, pair<Ptr<Node>, ZoneCompactSet<MapRef>>>;

#[cfg(feature = "v8")]
pub type TreeNodeNodeVector = __tree_node<__value_type<Ptr<Node>, NodeVector>, pair<Ptr<Node>, NodeVector>>;

#[cfg(feature = "v8")]
pub type TreeNodeFieldInfo =
    __tree_node<__value_type<Ptr<Node>, CsaLoadEliminationFieldInfo>, pair<Ptr<Node>, CsaLoadEliminationFieldInfo>>;

#[cfg(feature = "v8")]
pub type TreeNodeFieldInfo_2 =
    __tree_node<__value_type<Ptr<Node>, LoadEliminationFieldInfo>, pair<Ptr<Node>, LoadEliminationFieldInfo>>;

#[cfg(feature = "v8")]
pub type TreeNodeNodePersistentMapNodeFieldInfo = __tree_node<
    __value_type<Ptr<Node>, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>,
    pair<Ptr<Node>, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>,
>;

#[cfg(feature = "v8")]
pub type TreeNodeNodePersistentMapNodeFieldOrElementValue = __tree_node<
    __value_type<Ptr<Node>, PersistentMap<Ptr<Node>, FieldOrElementValue>>,
    pair<Ptr<Node>, PersistentMap<Ptr<Node>, FieldOrElementValue>>,
>;

#[cfg(feature = "v8")]
pub type TreeNodeFieldOrElementValue =
    __tree_node<__value_type<Ptr<Node>, FieldOrElementValue>, pair<Ptr<Node>, FieldOrElementValue>>;

#[cfg(feature = "v8")]
pub type TreeNodeBlockAssessments =
    __tree_node<__value_type<RpoNumber, Ptr<BlockAssessments>>, pair<RpoNumber, Ptr<BlockAssessments>>>;

#[cfg(feature = "v8")]
pub type TreeNodeDelayedAssessments =
    __tree_node<__value_type<RpoNumber, Ptr<DelayedAssessments>>, pair<RpoNumber, Ptr<DelayedAssessments>>>;

#[cfg(feature = "v8")]
pub type TreeNodeChooseOneOfTwoPredecessorStatesDummy = __tree_node<
    __value_type<Ptr<TopLevelLiveRange>, ChooseOneOfTwoPredecessorStatesDummy>,
    pair<Ptr<TopLevelLiveRange>, ChooseOneOfTwoPredecessorStatesDummy>,
>;

#[cfg(feature = "v8")]
pub type TreeNodeComputeStateFromManyPredecessorsVote = __tree_node<
    __value_type<Ptr<TopLevelLiveRange>, ComputeStateFromManyPredecessorsVote>,
    pair<Ptr<TopLevelLiveRange>, ComputeStateFromManyPredecessorsVote>,
>;

#[cfg(feature = "v8")]
pub type TreeNodeI32TopLevelLiveRange =
    __tree_node<__value_type<Ptr<TopLevelLiveRange>, i32>, pair<Ptr<TopLevelLiveRange>, i32>>;

#[cfg(feature = "v8")]
pub type TreeNodeAllocatedOperand = __tree_node<
    __value_type<Ptr<TopLevelLiveRange>, Ptr<AllocatedOperand>>,
    pair<Ptr<TopLevelLiveRange>, Ptr<AllocatedOperand>>,
>;

#[cfg(feature = "v8")]
pub type TreeNodeNodeVariable = __tree_node<__value_type<Variable, Ptr<Node>>, pair<Variable, Ptr<Node>>>;

#[cfg(feature = "unittests")]
pub type TreeNodeInterpreterStateKey = __tree_node_2<
    __value_type<InterpreterStateKey, InterpreterStateKey>,
    pair<InterpreterStateKey, InterpreterStateKey>,
>;

#[cfg(feature = "v8")]
pub type TreeNodeUsizeOpIndex = __tree_node<__value_type<OpIndex, usize>, pair<OpIndex, usize>>;

#[cfg(feature = "v8")]
pub type TreeNodeOpIndex = __tree_node_2<__value_type<OpIndex, OpIndex>, pair<OpIndex, OpIndex>>;

#[cfg(feature = "v8")]
pub type TreeNodeInlinedAllocation = __tree_node<
    __value_type<Ptr<InlinedAllocation>, SmallZoneVector<Ptr<InlinedAllocation>, 2>>,
    pair<Ptr<InlinedAllocation>, SmallZoneVector<Ptr<InlinedAllocation>, 2>>,
>;

#[cfg(feature = "v8")]
pub type TreeNodeBoundsCheckInfo =
    __tree_node<__value_type<Ptr<ValueNode>, BoundsCheckInfo>, pair<Ptr<ValueNode>, BoundsCheckInfo>>;

#[cfg(feature = "v8")]
pub type TreeNodeRange = __tree_node<__value_type<Ptr<ValueNode>, Range>, pair<Ptr<ValueNode>, Range>>;

#[cfg(feature = "v8")]
pub type TreeNodeI32ZoneList =
    __tree_node<__value_type<Ptr<Capture>, Ptr<ZoneList<i32>>>, pair<Ptr<Capture>, Ptr<ZoneList<i32>>>>;

#[cfg(feature = "torque_base")]
pub type TreeNodeStringBasicStringDefinitionLocation =
    __tree_node<__value_type<DefinitionLocation, string>, pair<DefinitionLocation, string>>;

#[cfg(feature = "torque_base")]
pub type TreeNodeSourceIdSet = __tree_node<__value_type<SourceId, SetSourceId>, pair<SourceId, SetSourceId>>;

#[cfg(feature = "torque_base")]
pub type TreeNodeSourcePositionPair =
    __tree_node<__value_type<SourceId, VectorSourcePosition>, pair<SourceId, VectorSourcePosition>>;

#[cfg(feature = "torque_base")]
pub type TreeNodePerFileStreams = __tree_node<__value_type<SourceId, PerFileStreams>, pair<SourceId, PerFileStreams>>;

#[cfg(feature = "torque_base")]
pub type TreeNodePublishDiagnosticsNotification =
    __tree_node<__value_type<SourceId, PublishDiagnosticsNotification>, pair<SourceId, PublishDiagnosticsNotification>>;

#[cfg(feature = "testing")]
pub type TreeNodeI32Map =
    __tree_node<__value_type<WasmOpcode, MapU32I32Allocator>, pair<WasmOpcode, MapU32I32Allocator>>;

#[cfg(feature = "unittests")]
pub type TreeNodeI8Array = __tree_node_2<__value_type<ShuffleKey, array<i8, 16>>, pair<ShuffleKey, array<i8, 16>>>;

#[cfg(feature = "v8")]
pub type TreeNodeBreakpointInfo = __tree_node<__value_type<String16, BreakpointInfo>, pair<String16, BreakpointInfo>>;

#[cfg(feature = "v8")]
pub type TreeNodeHeadAndTailVoid =
    __tree_node<__value_type<Ptr<rt::c_void>, HeadAndTail>, pair<Ptr<rt::c_void>, HeadAndTail>>;

#[cfg(feature = "torque_base")]
pub type TreeNodeSourceIdTorqueMacro = __tree_node<pair<Ptr<TorqueMacro>, SourceId>, pair<Ptr<TorqueMacro>, SourceId>>;

impl<_Tp: Copy, T: Copy> __tree_node_2<_Tp, T> {
    #[inline]
    pub unsafe fn __get_value(&self) -> Ptr<T> { self.__value.p() }

    #[inline]
    pub unsafe fn construct_ref<_Alloc: Copy, _Args0: Copy, U: Copy, V: Copy>(&self, __na: U, __args: V)
    where
        Ptr<T>: ConstructAtChunkSourceChunk<V, _Args0, 0, 0, false>,
    {
        *self.p().cast::<__tree_node_base>().m() = __tree_node_base::new();
        allocator_traits::<_Alloc>::construct_with_arg::<_, _Args0, _, _, 0, 0, false>(
            __na,
            self.__get_value(),
            __args,
        );
    }
}

impl<_Tp: Copy, T: Copy> __tree_node<_Tp, T> {
    #[inline]
    pub unsafe fn __get_value(&self) -> Ptr<T> { self.__value.p() }

    #[inline]
    pub unsafe fn construct_ref<_Alloc: Copy, _Args0: Copy, U: Copy, V: Copy>(&self, __na: U, __args: V)
    where
        Ptr<T>: ConstructAtChunkSourceChunk<V, _Args0, 0, 0, false>,
    {
        *self.p().cast::<__tree_node_base>().m() = __tree_node_base::new();
        allocator_traits::<_Alloc>::construct_with_arg::<_, _Args0, _, _, 0, 0, false>(
            __na,
            self.__get_value(),
            __args,
        );
    }

    #[inline]
    pub unsafe fn construct<_Alloc: Copy, _Args0: Copy, U: Copy, V: Copy>(&self, __na: U, __args: V)
    where
        Ptr<T>: ConstructAtJsonObject<V, _Args0>,
    {
        *self.p().cast::<__tree_node_base>().m() = __tree_node_base::new();
        allocator_traits::<_Alloc>::construct_with_arg_2::<T, _Args0, _, _>(__na, self.__get_value(), __args);
    }
}

impl<_Tp: Copy> __tree_node_2<_Tp> {
    #[inline]
    pub unsafe fn construct_tree_node<_Args0: Copy>(&self, __na: allocator<Self>, __args: _Tp)
    where
        Ptr<_Tp>: ConstructAtChunkSourceChunk<_Tp, _Args0, 0, 0, false>,
    {
        let made = __tree_node_base::new();
        rt::copy_bytes(
            self.p().cast::<u8>(),
            made.p().cast::<u8>(),
            offset_of!(__tree_node_base, __is_black) + size_of::<bool>(),
        );
        allocator_traits::<allocator<__tree_node_2<_Tp>>>::construct_with_arg::<_, _Args0, _, _, 0, 0, false>(
            __na,
            self.__get_value(),
            __args,
        );
    }
}

impl<T: Copy, U: Copy> __tree_node<__value_type<T, U>, pair<T, U>> {
    #[inline]
    pub unsafe fn construct_move<_Alloc: Copy, _Args1: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        &self,
        __na: V,
        __args: W,
        __args_2: Ptr<X>,
    ) where
        pair<T, U>: ConstructWithU1<W, X, Ptr<Y>, _Args1>,
    {
        *self.p().cast::<__tree_node_base>().m() = __tree_node_base::new();
        allocator_traits::<_Alloc>::construct_with_2_args_ref_2::<_, _, _, _, Ptr<Y>, _Args1>(
            __na,
            self.__get_value(),
            __args,
            __args_2,
        );
    }

    #[inline]
    pub unsafe fn construct_tuple_value_type___tree_node_allocator(
        &self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<Ptr<T>>,
        __args_3: tuple_0,
    ) where
        pair<T, U>: New<T, Ptr<T>>,
    {
        *self.p().cast::<__tree_node_base>().m() = __tree_node_base::new();
        allocator_traits::<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>::construct_with_3_args_allocator_ref_2::<pair<T, U>, Ptr<piecewise_construct_t>, tuple_1<Ptr<T>>, tuple_0, piecewise_construct_t, tuple_1<Ptr<T>>, tuple_0>(__na, self.__get_value(), __args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn construct_tuple_value_type___tree_node_allocator_2(
        &self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<Ptr<T>>,
        __args_3: tuple_0,
    ) where
        pair<T, U>: Construct<T, Ptr<T>>,
    {
        *self.p().cast::<__tree_node_base>().m() = __tree_node_base::new();
        allocator_traits::construct_with_3_args_allocator_ref(__na, self.__get_value(), __args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn construct_2<_Alloc: Copy, _Args0: Copy, _Args1: Copy, V: Copy, W: Copy, X: Copy>(
        &self,
        __na: V,
        __args: W,
        __args_2: X,
    ) where
        pair<T, U>: iterator::New<W, X, _Args0, _Args1>,
    {
        *self.p().cast::<__tree_node_base>().m() = __tree_node_base::new();
        allocator_traits::<_Alloc>::construct_with_2_args::<_, _Args0, _Args1, _, _, _>(
            __na,
            self.__get_value(),
            __args,
            __args_2,
        );
    }

    #[inline]
    pub unsafe fn construct_ref_pair<_Alloc: Copy, V: Copy, W: Copy>(&self, __na: V, __args: W)
    where
        pair<T, U>: NewWithI32<W>,
    {
        *self.p().cast::<__tree_node_base>().m() = __tree_node_base::new();
        allocator_traits::<_Alloc>::construct_pair_ref(__na, self.__get_value(), __args);
    }

    #[inline]
    pub unsafe fn construct_tuple_tuple<_Alloc: Copy, V: Copy>(
        &self,
        __na: V,
        __args: piecewise_construct_t,
        __args_2: tuple_1<Ptr<T>>,
        __args_3: tuple_0,
    ) where
        pair<T, U>: New<T, Ptr<T>>,
    {
        *self.p().cast::<__tree_node_base>().m() = __tree_node_base::new();
        allocator_traits::<_Alloc>::construct_ref_tuple::<V, T, U, T>(
            __na,
            self.__get_value(),
            __args,
            __args_2,
            __args_3,
        );
    }

    #[inline]
    pub unsafe fn construct_value_type(&self, __na: allocator<Self>, __args: Ptr<pair<T, U>>)
    where
        U: NewWithZone<Ptr<U>, false, (), (), (), false>,
    {
        *self.p().cast::<__tree_node_base>().m() = __tree_node_base::new();
        allocator_traits::<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>::construct_pair_value_type(
            __na,
            self.__get_value(),
            __args,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_value_type_tree_node_zone_allocator(
        &self,
        __na: Ptr<ZoneAllocator<Self>>,
        __args: T,
        __args_2: Ptr<U>,
    ) {
        *self.p().cast::<__tree_node_base>().m() = __tree_node_base::new();
        allocator_traits::construct_with_2_args_value_type(__na, self.__get_value(), __args, __args_2);
    }

    #[inline]
    pub unsafe fn construct_tuple_move_tuple<_Alloc: Copy, V: Copy, W: Copy>(
        &self,
        __na: V,
        __args: piecewise_construct_t,
        __args_2: tuple_1<Ptr<T>>,
        __args_3: tuple_1<Ptr<W>>,
    ) where
        pair<T, U>: NewWithPiecewiseConstructT<T, W, Ptr<T>, Ptr<W>>,
    {
        *self.p().cast::<__tree_node_base>().m() = __tree_node_base::new();
        allocator_traits::<_Alloc>::construct_with_3_args(__na, self.__get_value(), __args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn construct_tuple_value_type___tree_node_allocator_3(
        &self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<Ptr<T>>,
        __args_3: tuple_0,
    ) where
        pair<T, U>: Construct<T, Ptr<T>>,
    {
        *self.p().cast::<__tree_node_base>().m() = __tree_node_base::new();
        allocator_traits::construct_allocator_pair::<_, U>(__na, self.__get_value(), __args, __args_2, __args_3);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_value_type_tree_node_zone_allocator_2(
        &self,
        __na: Ptr<ZoneAllocator<Self>>,
        __args: T,
        __args_2: U,
    ) {
        *self.p().cast::<__tree_node_base>().m() = __tree_node_base::new();
        allocator_traits::<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>::construct_with_2_args_ref(
            __na,
            self.__get_value(),
            __args,
            __args_2,
        );
    }
}

impl<T: Copy> __tree_node_2<__value_type<i32, T>, pair<i32, T>> {
    #[inline]
    pub unsafe fn construct_i32<_Alloc: Copy, U: Copy>(&self, __na: U, __args: i32, __args_2: T) {
        *self.p().cast::<__tree_node_base>().m() = __tree_node_base::new();
        allocator_traits::<_Alloc>::construct_with_2_args_ref(__na, self.__get_value(), __args, __args_2);
    }
}

impl<T: Copy, U: Copy> __tree_node_2<__value_type<T, U>, pair<T, U>> {
    #[inline]
    pub unsafe fn construct_tuple_tuple_2<_Alloc: Copy, V: Copy>(
        &self,
        __na: V,
        __args: piecewise_construct_t,
        __args_2: tuple_1<Ptr<T>>,
        __args_3: tuple_0,
    ) where
        pair<T, U>: New<T, Ptr<T>>,
    {
        *self.p().cast::<__tree_node_base>().m() = __tree_node_base::new();
        allocator_traits::<_Alloc>::construct_ref_tuple::<V, T, U, T>(
            __na,
            self.__get_value(),
            __args,
            __args_2,
            __args_3,
        );
    }

    #[inline]
    pub unsafe fn construct<_Alloc: Copy, _Args0: Copy, _Args1: Copy, V: Copy, W: Copy, X: Copy>(
        &self,
        __na: V,
        __args: W,
        __args_2: X,
    ) where
        pair<T, U>: iterator::New<W, X, _Args0, _Args1>,
    {
        *self.p().cast::<__tree_node_base>().m() = __tree_node_base::new();
        allocator_traits::<_Alloc>::construct_with_2_args::<_, _Args0, _Args1, _, _, _>(
            __na,
            self.__get_value(),
            __args,
            __args_2,
        );
    }
}

impl TreeNodeI32I32ValueType {
    #[inline]
    pub unsafe fn construct_tuple_tuple<_Alloc: Copy, T: Copy>(
        &self,
        __na: T,
        __args: piecewise_construct_t,
        __args_2: tuple_1<Ptr<i32>>,
        __args_3: tuple_1<Ptr<i32>>,
    ) {
        *self.p().cast::<__tree_node_base>().m() = __tree_node_base::new();
        allocator_traits::<_Alloc>::construct_with_3_args(__na, self.__get_value(), __args, __args_2, __args_3);
    }
}

impl<T: Copy> __tree_node<__value_type<string, T>, pair<string, T>> {
    #[inline]
    pub unsafe fn construct_string_tuple_2(
        &self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<Ptr<string>>,
        __args_3: tuple_0,
    ) where
        T: v8_maybe::New,
    {
        *self.p().cast::<__tree_node_base>().m() = __tree_node_base::new();
        allocator_traits::construct_allocator_string_2(__na, self.__get_value(), __args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn construct_string<_Args1: Copy>(&self, __na: allocator<Self>, __args: Ptr<string>, __args_2: Ptr<T>)
    where
        pair<string, T>: iterator::New<Ptr<string>, Ptr<T>, Ptr<string>, _Args1>,
    {
        *self.p().cast::<__tree_node_base>().m() = __tree_node_base::new();
        allocator_traits::construct_with_2_args_allocator::<pair<string, T>, _, _Args1, _, _>(
            __na,
            self.__get_value(),
            __args,
            __args_2,
        );
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn construct_string_value_type_tree_node(&self, __na: allocator<Self>, __args: Ptr<pair<string, T>>)
    where
        T: NewWithZone<Ptr<T>, false, (), (), (), false>,
    {
        *self.p().cast::<__tree_node_base>().m() = __tree_node_base::new();
        allocator_traits::<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>::construct_string_move_string_value_type(__na, self.__get_value(), __args);
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn construct_string_tuple(
        &self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<Ptr<string>>,
        __args_3: tuple_0,
    ) where
        T: v8_maybe::New,
    {
        *self.p().cast::<__tree_node_base>().m() = __tree_node_base::new();
        allocator_traits::construct_allocator_string::<T>(__na, self.__get_value(), __args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn construct_string_move_tree_node(
        &self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<Ptr<string>>,
        __args_3: tuple_0,
    ) where
        T: v8_maybe::New,
    {
        *self.p().cast::<__tree_node_base>().m() = __tree_node_base::new();
        allocator_traits::<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>::construct_string_ref_value_type(__na, self.__get_value(), __args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn construct_string_value_type_tree_node_2(&self, __na: allocator<Self>, __args: Ptr<pair<string, T>>)
    where
        T: NewWithZone<Ptr<T>, false, (), (), (), false>,
    {
        *self.p().cast::<__tree_node_base>().m() = __tree_node_base::new();
        allocator_traits::<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>::construct_string_move_string_value_type_2(__na, self.__get_value(), __args);
    }

    #[inline]
    pub unsafe fn construct_string_value_type_tree_node_3(&self, __na: allocator<Self>, __args: Ptr<pair<string, T>>) {
        *self.p().cast::<__tree_node_base>().m() = __tree_node_base::new();
        allocator_traits::construct_string_move_string_value_type_3(__na, self.__get_value(), __args);
    }
}

impl<T: Copy> __tree_node_2<__value_type<u32, T>, pair<u32, T>> {
    #[inline]
    pub unsafe fn construct_u32(&self, __na: allocator<Self>, __args: pair<u32, T>) {
        *self.p().cast::<__tree_node_base>().m() = __tree_node_base::new();
        allocator_traits::<allocator<__tree_node_2<__value_type<u32, T>, pair<u32, T>>>>::construct_pair_ref(
            __na,
            self.__get_value(),
            __args,
        );
    }
}

#[cfg(feature = "v8")]
impl TreeNodeAssessment {
    #[inline]
    pub unsafe fn construct_instruction_operand<T: Copy>(
        &self,
        __na: Ptr<ZoneAllocator<Self>>,
        __args: pair<InstructionOperand, Ptr<T>>,
    ) {
        *self.p().cast::<__tree_node_base>().m() = __tree_node_base::new();
        allocator_traits::construct_instruction_operand(__na, self.__get_value(), __args);
    }
}

impl<T: Copy, U: Copy> __tree_node<__value_type<Ptr<T>, U>, pair<Ptr<T>, U>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_ptr<V: Copy>(
        &self,
        __na: Ptr<ZoneAllocator<Self>>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<Ptr<Ptr<T>>>,
        __args_3: tuple_1<Ptr<V>>,
    ) where
        pair<Ptr<T>, U>: ConstructTopLevelLiveRange<T, V, Ptr<Ptr<T>>, Ptr<V>>,
    {
        *self.p().cast::<__tree_node_base>().m() = __tree_node_base::new();
        allocator_traits::<ZoneAllocator<__tree_node<__value_type<Ptr<T>, U>, pair<Ptr<T>, U>>>>::construct_ptr::<V>(
            __na,
            self.__get_value(),
            __args,
            __args_2,
            __args_3,
        );
    }
}

#[cfg(feature = "torque_base")]
impl __tree_node_2<SourceId> {
    #[inline]
    pub unsafe fn construct<_Args0: Copy>(&self, __na: allocator<Self>, __args: SourceId) {
        *self.p().cast::<__tree_node_base>().m() = __tree_node_base::new();
        allocator_traits::<allocator<__tree_node_2<SourceId>>>::construct_with_arg_2::<SourceId, _Args0, _, _>(
            __na,
            self.__get_value(),
            __args,
        );
    }
}

impl<V: Copy, T: Copy, _Alloc: Copy, U: Copy> ConstructWithNaF64<V, T, tuple_0, _Alloc, tuple_1<Ptr<T>>>
    for __tree_node<__value_type<T, U>, pair<T, U>>
where
    pair<T, U>: New<T, Ptr<T>>,
{
    #[inline(always)]
    unsafe fn construct(&self, __na: V, __args: piecewise_construct_t, __args_2: tuple_1<Ptr<T>>, __args_3: tuple_0) {
        __tree_node::<__value_type<T, U>, pair<T, U>>::construct_tuple_tuple::<_Alloc, V>(
            self, __na, __args, __args_2, __args_3,
        )
    }
}

impl<V: Copy, T: Copy, _Alloc: Copy, U: Copy> ConstructWithNaPiecewiseConstructT<V, T, tuple_0, _Alloc, tuple_1<Ptr<T>>>
    for __tree_node_2<__value_type<T, U>, pair<T, U>>
where
    pair<T, U>: New<T, Ptr<T>>,
{
    #[inline(always)]
    unsafe fn construct(&self, __na: V, __args: piecewise_construct_t, __args_2: tuple_1<Ptr<T>>, __args_3: tuple_0) {
        __tree_node_2::<__value_type<T, U>, pair<T, U>>::construct_tuple_tuple_2::<_Alloc, V>(
            self, __na, __args, __args_2, __args_3,
        )
    }
}

impl<T: Copy, _Alloc: Copy> ConstructWithNaPiecewiseConstructT<T, i32, tuple_1<Ptr<i32>>, _Alloc, tuple_1<Ptr<i32>>>
    for TreeNodeI32I32ValueType
{
    #[inline(always)]
    unsafe fn construct(
        &self,
        __na: T,
        __args: piecewise_construct_t,
        __args_2: tuple_1<Ptr<i32>>,
        __args_3: tuple_1<Ptr<i32>>,
    ) {
        TreeNodeI32I32ValueType::construct_tuple_tuple::<_Alloc, T>(self, __na, __args, __args_2, __args_3)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy> ConstructWithNaMut<T, U, V, W, X, Y>
    for __tree_node_2<__value_type<i32, V>, pair<i32, V>>
where
    pair<i32, V>: iterator::New<U, V, X, Y>,
{
    #[inline(always)]
    unsafe fn construct(&self, __na: T, __args: U, __args_2: V) {
        __tree_node_2::<__value_type<i32, V>, pair<i32, V>>::construct::<W, X, Y, T, U, V>(self, __na, __args, __args_2)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> ConstructWithNaMut<T, u32, U, V, Ptr<u32>, W>
    for __tree_node_2<__value_type<u32, X>, pair<u32, X>>
where
    pair<u32, X>: iterator::New<u32, U, Ptr<u32>, W>,
{
    #[inline(always)]
    unsafe fn construct(&self, __na: T, __args: u32, __args_2: U) {
        __tree_node_2::<__value_type<u32, X>, pair<u32, X>>::construct::<V, Ptr<u32>, W, T, u32, U>(
            self, __na, __args, __args_2,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(TreeNodeI32MachineRepresentation as ConstructWithNaMut<allocator<TreeNodeI32MachineRepresentation>, MachineRepresentation, i32, allocator<TreeNodeI32MachineRepresentation>, MachineRepresentation, Ptr<i32>>: construct(&self, __na: allocator<TreeNodeI32MachineRepresentation>, __args: MachineRepresentation, __args_2: i32) = Self::construct::<allocator<TreeNodeI32MachineRepresentation>, MachineRepresentation, Ptr<i32>, allocator<TreeNodeI32MachineRepresentation>, MachineRepresentation, i32>);

#[cfg(feature = "torque_base")]
impl<T: Copy>
    ConstructWithNa<
        T,
        unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>,
        allocator<
            __tree_node<
                __value_type<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
                pair<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
            >,
        >,
    >
    for __tree_node<
        __value_type<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
        pair<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
    >
{
    #[inline(always)]
    unsafe fn construct(
        &self,
        __na: allocator<
            __tree_node<
                __value_type<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
                pair<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
            >,
        >,
        __args: Ptr<pair<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>>,
    ) {
        __tree_node::<
            __value_type<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
            pair<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
        >::construct_value_type(self, __na, __args)
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(TreeNodeStringBasicStringDefinitionLocation as ConstructWithNa<DefinitionLocation, string, allocator<TreeNodeStringBasicStringDefinitionLocation>>: construct(&self, __na: allocator<TreeNodeStringBasicStringDefinitionLocation>, __args: Ptr<pair<DefinitionLocation, string>>) = Self::construct_value_type);

impl<V: Copy, T: Copy, W: Copy, _Alloc: Copy, U: Copy>
    ConstructWithNaF64<V, T, tuple_1<Ptr<W>>, _Alloc, tuple_1<Ptr<T>>> for __tree_node<__value_type<T, U>, pair<T, U>>
where
    pair<T, U>: NewWithPiecewiseConstructT<T, W, Ptr<T>, Ptr<W>>,
{
    #[inline(always)]
    unsafe fn construct(
        &self,
        __na: V,
        __args: piecewise_construct_t,
        __args_2: tuple_1<Ptr<T>>,
        __args_3: tuple_1<Ptr<W>>,
    ) {
        __tree_node::<__value_type<T, U>, pair<T, U>>::construct_tuple_move_tuple::<_Alloc, V, W>(
            self, __na, __args, __args_2, __args_3,
        )
    }
}

impl<T: Copy, U: Copy>
    ConstructWithNaString<Ptr<T>, allocator<__tree_node<__value_type<string, Ptr<T>>, pair<string, Ptr<T>>>>, Ptr<U>>
    for __tree_node<__value_type<string, Ptr<T>>, pair<string, Ptr<T>>>
where
    pair<string, Ptr<T>>: iterator::New<Ptr<string>, Ptr<Ptr<T>>, Ptr<string>, Ptr<U>>,
{
    #[inline(always)]
    unsafe fn construct(
        &self,
        __na: allocator<__tree_node<__value_type<string, Ptr<T>>, pair<string, Ptr<T>>>>,
        __args: Ptr<string>,
        __args_2: Ptr<Ptr<T>>,
    ) {
        __tree_node::<__value_type<string, Ptr<T>>, pair<string, Ptr<T>>>::construct_string::<Ptr<U>>(
            self, __na, __args, __args_2,
        )
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(TreeNodeSourceIdString as ConstructWithNaString<SourceId, allocator<TreeNodeSourceIdString>, SourceId>: construct(&self, __na: allocator<TreeNodeSourceIdString>, __args: Ptr<string>, __args_2: Ptr<SourceId>) = Self::construct_string::<SourceId>);
#[cfg(feature = "torque_base")]
rt::forward!(TreeNodeSourcePosition as ConstructWithNaString<SourcePosition, allocator<TreeNodeSourcePosition>, SourcePosition>: construct(&self, __na: allocator<TreeNodeSourcePosition>, __args: Ptr<string>, __args_2: Ptr<SourcePosition>) = Self::construct_string::<SourcePosition>);
#[cfg(feature = "torque_base")]
rt::forward!(TreeNodeStringConst as ConstructWithNaString<string, allocator<TreeNodeStringConst>, Ptr<string>>: construct(&self, __na: allocator<TreeNodeStringConst>, __args: Ptr<string>, __args_2: Ptr<string>) = Self::construct_string_ref);
#[cfg(feature = "torque_base")]
rt::forward!(TreeNodeJsonValue as ConstructWithNa<string, JsonValue, allocator<TreeNodeJsonValue>>: construct(&self, __na: allocator<TreeNodeJsonValue>, __args: Ptr<pair<string, JsonValue>>) = Self::construct_string_value_type_json_value);
#[cfg(feature = "v8")]
rt::forward!(TreeNodeU8 as ConstructWithNaMut<allocator<TreeNodeU8>, u8, i32, allocator<TreeNodeU8>, Ptr<u8>, i32>: construct(&self, __na: allocator<TreeNodeU8>, __args: u8, __args_2: i32) = Self::construct_i32);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor<_Allocator> {
    pub __na: Ptr<_Allocator>,
    pub __value_constructed: bool,
}

#[cfg(feature = "v8")]
pub type TreeNodeDestructorSegmentedTableSegment =
    __tree_node_destructor<allocator<__tree_node_2<SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>>>>;

#[cfg(feature = "v8")]
pub type TreeNodeDestructorSegmentedTableSegment_2 =
    __tree_node_destructor<allocator<__tree_node_2<SegmentedTableSegment<ExternalPointerTableEntry, 536870912>>>>;

#[cfg(feature = "v8")]
pub type TreeNodeDestructorSegmentedTableSegment_3 =
    __tree_node_destructor<allocator<__tree_node_2<SegmentedTableSegment<JSDispatchEntry, 536870912>>>>;

#[cfg(feature = "v8")]
pub type TreeNodeDestructorSegmentedTableSegment_4 =
    __tree_node_destructor<allocator<__tree_node_2<SegmentedTableSegment<TrustedPointerTableEntry, 67108864>>>>;

impl<_Allocator: Copy> __tree_node_destructor<_Allocator> {
    #[inline]
    pub unsafe fn new(__na: Ptr<_Allocator>, __val: bool) -> Self { Self { __na, __value_constructed: __val } }

    #[inline]
    pub unsafe fn call_2<T: Copy>(&self, __p: Ptr<T>)
    where
        allocator_traits<_Allocator>: Deallocate<_Allocator, T>,
    {
        if !__p.is_null() {
            <allocator_traits<_Allocator> as Deallocate<_Allocator, T>>::deallocate(self.__na, __p, 1);
        }
    }
}

impl<T: Copy> __tree_node_destructor<allocator<T>> {
    #[inline]
    pub unsafe fn call_4(&self, __p: Ptr<T>) {
        if !__p.is_null() {
            allocator_traits::deallocate_2(self.__na, __p, 1);
        }
    }
}

impl<T: Copy, U: Copy> __tree_node_destructor<allocator<__tree_node<T, U>>> {
    #[inline]
    pub unsafe fn call_3(&self, __p: Ptr<__tree_node<T, U>>)
    where
        Ptr<U>: DestroyAt<()>,
    {
        if self.__value_constructed {
            allocator_traits::<allocator<__tree_node<T, U>>>::destroy::<U, allocator<__tree_node<T, U>>, ()>(
                *self.__na,
                __p.__get_value(),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator<__tree_node<T, U>>>::deallocate(self.__na, __p, 1);
        }
    }

    #[inline]
    pub unsafe fn call(&self, __p: Ptr<__tree_node<T, U>>)
    where
        Ptr<U>: DestroyAt<()>,
    {
        if self.__value_constructed {
            allocator_traits::<allocator<__tree_node<T, U>>>::destroy::<U, allocator<__tree_node<T, U>>, ()>(
                *self.__na,
                __p.__get_value(),
            );
        }
        if !__p.is_null() {
            allocator_traits::deallocate_2(self.__na, __p, 1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator<_Tp, _NodePtr> {
    pub __ptr: Ptr<__tree_end_node>,
    pub _of: PhantomData<(_Tp, _NodePtr)>,
}

#[cfg(feature = "benchmarks")]
pub type TreeIteratorObjectTemplate =
    __tree_iterator<__value_type<Ptr<WrapperTypeInfo>, Global<ObjectTemplate>>, Ptr<TreeNodeObjectTemplate>>;

#[cfg(feature = "torque_base")]
pub type TreeIteratorSymbol =
    __tree_iterator<__value_type<Option<unsafe fn(*mut Ptr<i8>) -> bool>, Symbol>, Ptr<TreeNodeSymbolFn>>;

#[cfg(feature = "v8")]
pub type TreeIteratorAstRawString = __tree_iterator<
    __value_type<Ptr<AstRawString>, pair<Ptr<AstRawString>, ScannerLocation>>,
    Ptr<TreeNodeAstRawString>,
>;

#[cfg(feature = "testing")]
pub type TreeIteratorDevToolsSession = __tree_iterator<
    __value_type<i32, BasicPersistent<DevToolsSession, StrongPersistentPolicy>>,
    Ptr<TreeNodeDevToolsSession>,
>;

pub type TreeIteratorI32Pair = __tree_iterator<__value_type<i32, pair<i32, i32>>, Ptr<TreeNodeI32Pair>>;

#[cfg(feature = "unittests")]
pub type TreeIteratorI32MoveOnlyType =
    __tree_iterator<__value_type<i32, MoveOnlyType<i32>>, Ptr<TreeNodeI32MoveOnlyType>>;

#[cfg(feature = "v8")]
pub type TreeIteratorScript = __tree_iterator<__value_type<i32, Handle_2<Script>>, Ptr<TreeNodeScript>>;

#[cfg(feature = "v8")]
pub type TreeIteratorI32ZoneMap =
    __tree_iterator<__value_type<i32, Ptr<ZoneMap<i32, Ptr<BasicBlock>>>>, Ptr<TreeNodeI32ZoneMap>>;

#[cfg(feature = "v8")]
pub type TreeIteratorNodeI32 = __tree_iterator<
    __value_type<i32, PersistentMap<Ptr<Node>, FieldOrElementValue>>,
    Ptr<TreeNodeNodePersistentMapI32>,
>;

#[cfg(feature = "v8")]
pub type TreeIteratorLabelArray = __tree_iterator<__value_type<array<usize, 4>, Label>, Ptr<TreeNodeLabelArray>>;

#[cfg(feature = "v8")]
pub type TreeIteratorF64 = __tree_iterator<__value_type<pair<i32, String16>, f64>, Ptr<TreeNodeF64>>;

#[cfg(feature = "v8")]
pub type TreeIteratorI32I32 = __tree_iterator<__value_type<pair<i32, String16>, i32>, Ptr<TreeNodeI32I32Pair>>;

pub type TreeIteratorI32Isize = __tree_iterator<__value_type<pair<isize, isize>, i32>, Ptr<TreeNodeI32Isize>>;

pub type TreeIteratorBool = __tree_iterator<__value_type<pair<usize, usize>, bool>, Ptr<TreeNodeBoolUsizePair>>;

pub type TreeIteratorU32 = __tree_iterator<__value_type<pair<usize, usize>, u32>, Ptr<TreeNodeU32UsizePair>>;

#[cfg(feature = "v8")]
pub type TreeIteratorLabelPair = __tree_iterator<__value_type<pair<usize, usize>, Label>, Ptr<TreeNodeLabelPair>>;

#[cfg(feature = "v8")]
pub type TreeIteratorBranchCondition =
    __tree_iterator<__value_type<pair<Ptr<Node>, usize>, BranchCondition>, Ptr<TreeNodeBranchCondition>>;

#[cfg(feature = "v8")]
pub type TreeIteratorNodeWithType =
    __tree_iterator<__value_type<pair<Ptr<Node>, usize>, NodeWithType>, Ptr<TreeNodeNodeWithType>>;

#[cfg(feature = "v8")]
pub type TreeIteratorInstructionOperand = __tree_iterator<
    __value_type<pair<Ptr<ParallelMove>, InstructionOperand>, InstructionOperand>,
    Ptr<TreeNodeInstructionOperand>,
>;

#[cfg(feature = "redline")]
pub type TreeIteratorSelectorRegistryEntry =
    __tree_iterator<__value_type<string, SelectorRegistryEntry<Program>>, Ptr<TreeNodeSelectorRegistryEntry>>;

#[cfg(feature = "redline")]
pub type TreeIteratorSelectorRegistryEntry_2 =
    __tree_iterator<__value_type<string, SelectorRegistryEntry<Generator>>, Ptr<TreeNodeSelectorRegistryEntry_2>>;

#[cfg(feature = "redline")]
pub type TreeIteratorSelectorRegistryEntry_3 =
    __tree_iterator<__value_type<string, SelectorRegistryEntry<Mutator>>, Ptr<TreeNodeSelectorRegistryEntry_3>>;

pub type TreeIteratorUsizePairString =
    __tree_iterator<__value_type<string, pair<usize, usize>>, Ptr<TreeNodeUsizePairString>>;

#[cfg(feature = "torque_base")]
pub type TreeIteratorAnnotationParameter =
    __tree_iterator<__value_type<string, pair<AnnotationParameter, SourcePosition>>, Ptr<TreeNodeAnnotationParameter>>;

#[cfg(feature = "unittests")]
pub type TreeIteratorModule = __tree_iterator<__value_type<string, Global<Module>>, Ptr<TreeNodeModule>>;

#[cfg(feature = "v8")]
pub type TreeIteratorInliningTree =
    __tree_iterator<__value_type<u32, Vector<Ptr<InliningTree>>>, Ptr<TreeNodeInliningTree>>;

#[cfg(feature = "v8")]
pub type TreeIteratorNodeU32 = __tree_iterator<
    __value_type<u32, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>,
    Ptr<TreeNodeNodePersistentMapU32>,
>;

#[cfg(feature = "v8")]
pub type TreeIteratorUsizePairUsize =
    __tree_iterator<__value_type<usize, pair<usize, Ptr<NativeModule>>>, Ptr<TreeNodeUsizePairUsize>>;

#[cfg(feature = "unittests")]
pub type TreeIteratorUsizeMoveOnlyType =
    __tree_iterator<__value_type<usize, MoveOnlyType<usize>>, Ptr<TreeNodeUsizeMoveOnlyType>>;

#[cfg(feature = "v8")]
pub type TreeIteratorDefaultForegroundTaskRunner = __tree_iterator<
    __value_type<Ptr<Isolate>, shared_ptr<DefaultForegroundTaskRunner>>,
    Ptr<TreeNodeDefaultForegroundTaskRunner>,
>;

#[cfg(feature = "v8")]
pub type TreeIteratorTree = __tree_iterator<__value_type<Vector<u32>, Ptr<Tree>>, Ptr<TreeNodeTree>>;

#[cfg(feature = "v8")]
pub type TreeIteratorMapRefZoneVector =
    __tree_iterator<__value_type<MapRef, ZoneVector<MapRef>>, Ptr<TreeNodeMapRefZoneVector>>;

#[cfg(feature = "v8")]
pub type TreeIteratorMapRefZoneCompactSet =
    __tree_iterator<__value_type<Ptr<Node>, ZoneCompactSet<MapRef>>, Ptr<TreeNodeMapRefZoneCompactSet>>;

#[cfg(feature = "v8")]
pub type TreeIteratorNodeNode = __tree_iterator<
    __value_type<Ptr<Node>, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>,
    Ptr<TreeNodeNodePersistentMapNodeFieldInfo>,
>;

#[cfg(feature = "v8")]
pub type TreeIteratorInlinedAllocation = __tree_iterator<
    __value_type<Ptr<InlinedAllocation>, SmallZoneVector<Ptr<InlinedAllocation>, 2>>,
    Ptr<TreeNodeInlinedAllocation>,
>;

#[cfg(feature = "v8")]
pub type TreeIteratorI32ZoneList =
    __tree_iterator<__value_type<Ptr<Capture>, Ptr<ZoneList<i32>>>, Ptr<TreeNodeI32ZoneList>>;

#[cfg(feature = "unittests")]
pub type TreeIteratorI8 = __tree_iterator<__value_type<ShuffleKey, array<i8, 16>>, Ptr<TreeNodeI8Array>>;

#[cfg(feature = "shell")]
pub type TreeIteratorWorker =
    __tree_iterator<shared_ptr<Worker>, Ptr<__tree_node<shared_ptr<Worker>, shared_ptr<Worker>>>>;

#[cfg(feature = "v8")]
pub type TreeIteratorNativeModule =
    __tree_iterator<shared_ptr<NativeModule>, Ptr<__tree_node<shared_ptr<NativeModule>, shared_ptr<NativeModule>>>>;

#[cfg(feature = "v8")]
pub type TreeIteratorI32ValueNode =
    __tree_iterator<tuple_3<Ptr<ValueNode>>, Ptr<__tree_node<tuple_3<Ptr<ValueNode>>, tuple_3<Ptr<ValueNode>>>>>;

#[cfg(feature = "v8")]
pub type TreeIteratorSourceTextModule = __tree_iterator<
    Handle_2<SourceTextModule>,
    Ptr<__tree_node<Handle_2<SourceTextModule>, Handle_2<SourceTextModule>>>,
>;

#[cfg(feature = "v8")]
pub type TreeIteratorSegmentedTableSegment = __tree_iterator<
    SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>,
    Ptr<__tree_node_2<SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>>>,
>;

#[cfg(feature = "v8")]
pub type TreeIteratorSegmentedTableSegment_2 = __tree_iterator<
    SegmentedTableSegment<ExternalPointerTableEntry, 536870912>,
    Ptr<__tree_node_2<SegmentedTableSegment<ExternalPointerTableEntry, 536870912>>>,
>;

#[cfg(feature = "v8")]
pub type TreeIteratorSegmentedTableSegment_3 = __tree_iterator<
    SegmentedTableSegment<JSDispatchEntry, 536870912>,
    Ptr<__tree_node_2<SegmentedTableSegment<JSDispatchEntry, 536870912>>>,
>;

#[cfg(feature = "v8")]
pub type TreeIteratorSegmentedTableSegment_4 = __tree_iterator<
    SegmentedTableSegment<TrustedPointerTableEntry, 67108864>,
    Ptr<__tree_node_2<SegmentedTableSegment<TrustedPointerTableEntry, 67108864>>>,
>;

#[cfg(feature = "v8")]
pub type TreeIteratorAccessorPair =
    __tree_iterator<Tagged<AccessorPair>, Ptr<__tree_node<Tagged<AccessorPair>, Tagged<AccessorPair>>>>;

#[cfg(feature = "v8")]
pub type TreeIteratorStoreOp =
    __tree_iterator<StoreLoadInfo<StoreOp>, Ptr<__tree_node<StoreLoadInfo<StoreOp>, StoreLoadInfo<StoreOp>>>>;

impl<T: Copy, U: Copy, V: Copy> __tree_iterator<__value_type<T, U>, Ptr<V>> {
    #[inline]
    pub unsafe fn new() -> Self { Self { __ptr: Ptr::null(), _of: PhantomData } }

    #[inline]
    pub unsafe fn dec(&self) -> Ptr<Self> {
        self.m().__ptr = __static_fancy_pointer_cast::<_, __tree_end_node>(__tree_prev_iter(self.__ptr));
        self.p()
    }
}

impl<T: Copy, U: Copy> __tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>> {
    #[inline]
    pub unsafe fn deref(&self) -> Ptr<pair<T, U>> { self.__get_np().__get_value() }

    #[inline]
    pub unsafe fn arrow(&self) -> Ptr<pair<T, U>> {
        pointer_traits::<Ptr<pair<T, U>>>::pointer_to(self.__get_np().__get_value())
    }
}

impl<T: Copy, U: Copy> __tree_iterator<__value_type<T, U>, Ptr<__tree_node_2<__value_type<T, U>, pair<T, U>>>> {
    #[inline]
    pub unsafe fn deref(&self) -> Ptr<pair<T, U>> { self.__get_np().__get_value() }

    #[inline]
    pub unsafe fn arrow(&self) -> Ptr<pair<T, U>> { pointer_traits::pointer_to(self.__get_np().__get_value()) }
}

impl<_Tp: Copy, T: Copy> __tree_iterator<_Tp, Ptr<T>> {
    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        self.m().__ptr = __tree_next_iter(__static_fancy_pointer_cast::<_, __tree_node_base>(self.__ptr));
        self.p()
    }

    #[inline]
    pub unsafe fn with___tree_node(__p: Ptr<T>) -> Self {
        Self { __ptr: __static_fancy_pointer_cast::<_, __tree_end_node>(__p), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_void(__p: Ptr<__tree_end_node>) -> Self { Self { __ptr: __p, _of: PhantomData } }

    #[inline]
    pub unsafe fn __get_np(&self) -> Ptr<T> { __static_fancy_pointer_cast::<_, T>(self.__ptr) }
}

#[inline]
pub unsafe fn eq<_Tp: Copy, T: Copy>(__x: __tree_iterator<_Tp, Ptr<T>>, __y: __tree_iterator<_Tp, Ptr<T>>) -> bool {
    __x.__ptr == __y.__ptr
}

#[inline]
pub unsafe fn ne<_Tp: Copy, T: Copy>(__x: __tree_iterator<_Tp, Ptr<T>>, __y: __tree_iterator<_Tp, Ptr<T>>) -> bool {
    !eq(__x, __y)
}

rt::leads!(__tree_iterator<__value_type<string, string>, Ptr<TreeNodeStringConst>> => pair<string, string>, |this| this.arrow());

rt::leads!(__tree_iterator<ValueTypeSyncPointState, Ptr<__tree_node<ValueTypeSyncPointState, PairStringBasicStringSyncPointState>>> => PairStringBasicStringSyncPointState, |this| this.arrow());

rt::leads!(__tree_iterator<__value_type<string, usize>, Ptr<TreeNodeUsizeString>> => pair<string, usize>, |this| this.arrow());

impl<T: Copy, U: Copy> Deref<T, U>
    for __tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>
{
    #[inline(always)]
    unsafe fn deref(&self) -> Ptr<pair<T, U>> {
        __tree_iterator::<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>::deref(self)
    }
}

impl<T: Copy, U: Copy> Deref<T, U>
    for __tree_iterator<__value_type<T, U>, Ptr<__tree_node_2<__value_type<T, U>, pair<T, U>>>>
{
    #[inline(always)]
    unsafe fn deref(&self) -> Ptr<pair<T, U>> {
        __tree_iterator::<__value_type<T, U>, Ptr<__tree_node_2<__value_type<T, U>, pair<T, U>>>>::deref(self)
    }
}

impl<T: Copy, U: Copy> Arrow<T, U>
    for __tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>
{
    #[inline(always)]
    unsafe fn arrow(&self) -> Ptr<pair<T, U>> {
        __tree_iterator::<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>::arrow(self)
    }
}

impl<T: Copy, U: Copy> Arrow<T, U>
    for __tree_iterator<__value_type<T, U>, Ptr<__tree_node_2<__value_type<T, U>, pair<T, U>>>>
{
    #[inline(always)]
    unsafe fn arrow(&self) -> Ptr<pair<T, U>> {
        __tree_iterator::<__value_type<T, U>, Ptr<__tree_node_2<__value_type<T, U>, pair<T, U>>>>::arrow(self)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator<_Tp, _NodePtr> {
    pub __ptr: Ptr<__tree_end_node>,
    pub _of: PhantomData<(_Tp, _NodePtr)>,
}

#[cfg(feature = "v8")]
pub type TreeConstIteratorAstRawString = __tree_const_iterator<
    __value_type<Ptr<AstRawString>, pair<Ptr<AstRawString>, ScannerLocation>>,
    Ptr<TreeNodeAstRawString>,
>;

#[cfg(feature = "testing")]
pub type TreeConstIteratorI32ValueTypeDevToolsSession = __tree_const_iterator<
    __value_type<i32, BasicPersistent<DevToolsSession, StrongPersistentPolicy>>,
    Ptr<TreeNodeDevToolsSession>,
>;

pub type TreeConstIteratorI32ValueTypeI32Pair =
    __tree_const_iterator<__value_type<i32, pair<i32, i32>>, Ptr<TreeNodeI32Pair>>;

#[cfg(feature = "unittests")]
pub type TreeConstIteratorI32ValueTypeI32MoveOnlyType =
    __tree_const_iterator<__value_type<i32, MoveOnlyType<i32>>, Ptr<TreeNodeI32MoveOnlyType>>;

#[cfg(feature = "v8")]
pub type TreeConstIteratorI32ValueTypeScript =
    __tree_const_iterator<__value_type<i32, Handle_2<Script>>, Ptr<TreeNodeScript>>;

#[cfg(feature = "v8")]
pub type TreeConstIteratorI32ValueTypeNode = __tree_const_iterator<
    __value_type<i32, PersistentMap<Ptr<Node>, FieldOrElementValue>>,
    Ptr<TreeNodeNodePersistentMapI32>,
>;

#[cfg(feature = "v8")]
pub type TreeConstIteratorI32PairF64 = __tree_const_iterator<__value_type<pair<i32, String16>, f64>, Ptr<TreeNodeF64>>;

#[cfg(feature = "v8")]
pub type TreeConstIteratorI32PairI32 =
    __tree_const_iterator<__value_type<pair<i32, String16>, i32>, Ptr<TreeNodeI32I32Pair>>;

pub type TreeConstIteratorIsize = __tree_const_iterator<__value_type<pair<isize, isize>, i32>, Ptr<TreeNodeI32Isize>>;

pub type TreeConstIteratorUsizePairBool =
    __tree_const_iterator<__value_type<pair<usize, usize>, bool>, Ptr<TreeNodeBoolUsizePair>>;

pub type TreeConstIteratorUsizePairU32 =
    __tree_const_iterator<__value_type<pair<usize, usize>, u32>, Ptr<TreeNodeU32UsizePair>>;

#[cfg(feature = "v8")]
pub type TreeConstIteratorNodePairBranchCondition =
    __tree_const_iterator<__value_type<pair<Ptr<Node>, usize>, BranchCondition>, Ptr<TreeNodeBranchCondition>>;

#[cfg(feature = "v8")]
pub type TreeConstIteratorNodePairNodeWithType =
    __tree_const_iterator<__value_type<pair<Ptr<Node>, usize>, NodeWithType>, Ptr<TreeNodeNodeWithType>>;

#[cfg(feature = "redline")]
pub type TreeConstIteratorStringSelectorRegistryEntry =
    __tree_const_iterator<__value_type<string, SelectorRegistryEntry<Program>>, Ptr<TreeNodeSelectorRegistryEntry>>;

#[cfg(feature = "redline")]
pub type TreeConstIteratorStringSelectorRegistryEntry_2 =
    __tree_const_iterator<__value_type<string, SelectorRegistryEntry<Generator>>, Ptr<TreeNodeSelectorRegistryEntry_2>>;

#[cfg(feature = "redline")]
pub type TreeConstIteratorStringSelectorRegistryEntry_3 =
    __tree_const_iterator<__value_type<string, SelectorRegistryEntry<Mutator>>, Ptr<TreeNodeSelectorRegistryEntry_3>>;

pub type TreeConstIteratorStringUsize =
    __tree_const_iterator<__value_type<string, pair<usize, usize>>, Ptr<TreeNodeUsizePairString>>;

#[cfg(feature = "torque_base")]
pub type TreeConstIteratorStringAnnotationParameter = __tree_const_iterator<
    __value_type<string, pair<AnnotationParameter, SourcePosition>>,
    Ptr<TreeNodeAnnotationParameter>,
>;

#[cfg(feature = "unittests")]
pub type TreeConstIteratorStringModule =
    __tree_const_iterator<__value_type<string, Global<Module>>, Ptr<TreeNodeModule>>;

#[cfg(feature = "v8")]
pub type TreeConstIteratorU32ValueType = __tree_const_iterator<
    __value_type<u32, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>,
    Ptr<TreeNodeNodePersistentMapU32>,
>;

#[cfg(feature = "v8")]
pub type TreeConstIteratorUsizeValueType =
    __tree_const_iterator<__value_type<usize, pair<usize, Ptr<NativeModule>>>, Ptr<TreeNodeUsizePairUsize>>;

#[cfg(feature = "v8")]
pub type TreeConstIteratorIsolate = __tree_const_iterator<
    __value_type<Ptr<Isolate>, shared_ptr<DefaultForegroundTaskRunner>>,
    Ptr<TreeNodeDefaultForegroundTaskRunner>,
>;

#[cfg(feature = "v8")]
pub type TreeConstIteratorU32Vector = __tree_const_iterator<__value_type<Vector<u32>, Ptr<Tree>>, Ptr<TreeNodeTree>>;

#[cfg(feature = "v8")]
pub type TreeConstIteratorNodeValueType =
    __tree_const_iterator<__value_type<Ptr<Node>, ZoneCompactSet<MapRef>>, Ptr<TreeNodeMapRefZoneCompactSet>>;

#[cfg(feature = "v8")]
pub type TreeConstIteratorNodeValueTypeFieldInfo = __tree_const_iterator<
    __value_type<Ptr<Node>, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>,
    Ptr<TreeNodeNodePersistentMapNodeFieldInfo>,
>;

#[cfg(feature = "v8")]
pub type TreeConstIteratorNodeValueTypeFieldOrElementValue = __tree_const_iterator<
    __value_type<Ptr<Node>, PersistentMap<Ptr<Node>, FieldOrElementValue>>,
    Ptr<TreeNodeNodePersistentMapNodeFieldOrElementValue>,
>;

#[cfg(feature = "unittests")]
pub type TreeConstIteratorShuffleKey =
    __tree_const_iterator<__value_type<ShuffleKey, array<i8, 16>>, Ptr<TreeNodeI8Array>>;

#[cfg(feature = "shell")]
pub type TreeConstIteratorWorker =
    __tree_const_iterator<shared_ptr<Worker>, Ptr<__tree_node<shared_ptr<Worker>, shared_ptr<Worker>>>>;

#[cfg(feature = "v8")]
pub type TreeConstIteratorNativeModule = __tree_const_iterator<
    shared_ptr<NativeModule>,
    Ptr<__tree_node<shared_ptr<NativeModule>, shared_ptr<NativeModule>>>,
>;

#[cfg(feature = "v8")]
pub type TreeConstIteratorValueNode =
    __tree_const_iterator<tuple_3<Ptr<ValueNode>>, Ptr<__tree_node<tuple_3<Ptr<ValueNode>>, tuple_3<Ptr<ValueNode>>>>>;

#[cfg(feature = "v8")]
pub type TreeConstIteratorSourceTextModule = __tree_const_iterator<
    Handle_2<SourceTextModule>,
    Ptr<__tree_node<Handle_2<SourceTextModule>, Handle_2<SourceTextModule>>>,
>;

#[cfg(feature = "v8")]
pub type TreeConstIteratorSegmentedTableSegment = __tree_const_iterator<
    SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>,
    Ptr<__tree_node_2<SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>>>,
>;

#[cfg(feature = "v8")]
pub type TreeConstIteratorSegmentedTableSegment_2 = __tree_const_iterator<
    SegmentedTableSegment<ExternalPointerTableEntry, 536870912>,
    Ptr<__tree_node_2<SegmentedTableSegment<ExternalPointerTableEntry, 536870912>>>,
>;

#[cfg(feature = "v8")]
pub type TreeConstIteratorSegmentedTableSegment_3 = __tree_const_iterator<
    SegmentedTableSegment<JSDispatchEntry, 536870912>,
    Ptr<__tree_node_2<SegmentedTableSegment<JSDispatchEntry, 536870912>>>,
>;

#[cfg(feature = "v8")]
pub type TreeConstIteratorSegmentedTableSegment_4 = __tree_const_iterator<
    SegmentedTableSegment<TrustedPointerTableEntry, 67108864>,
    Ptr<__tree_node_2<SegmentedTableSegment<TrustedPointerTableEntry, 67108864>>>,
>;

#[cfg(feature = "v8")]
pub type TreeConstIteratorAccessorPair =
    __tree_const_iterator<Tagged<AccessorPair>, Ptr<__tree_node<Tagged<AccessorPair>, Tagged<AccessorPair>>>>;

#[cfg(feature = "v8")]
pub type TreeConstIteratorStoreOp =
    __tree_const_iterator<StoreLoadInfo<StoreOp>, Ptr<__tree_node<StoreLoadInfo<StoreOp>, StoreLoadInfo<StoreOp>>>>;

impl<T: Copy, U: Copy, V: Copy> __tree_const_iterator<__value_type<T, U>, Ptr<V>> {
    #[inline]
    pub unsafe fn new() -> Self { Self { __ptr: Ptr::null(), _of: PhantomData } }
}

impl<_Tp: Copy, T: Copy> __tree_const_iterator<_Tp, Ptr<T>> {
    #[inline]
    pub unsafe fn from___tree_iterator(__p: __tree_iterator<_Tp, Ptr<T>>) -> Self {
        Self { __ptr: __p.__ptr, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        self.m().__ptr = __tree_next_iter(__static_fancy_pointer_cast::<_, __tree_node_base>(self.__ptr));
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
        self.m().__ptr = __static_fancy_pointer_cast::<_, __tree_end_node>(__tree_prev_iter(self.__ptr));
        self.p()
    }

    #[inline]
    pub unsafe fn with___tree_node(__p: Ptr<T>) -> Self {
        Self { __ptr: __static_fancy_pointer_cast::<_, __tree_end_node>(__p), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_void(__p: Ptr<__tree_end_node>) -> Self {
        Self { __ptr: __static_fancy_pointer_cast_2(__p), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn __get_np(&self) -> Ptr<T> { __static_fancy_pointer_cast::<_, T>(self.__ptr) }
}

impl<_Tp: Copy, T: Copy> __tree_const_iterator<_Tp, Ptr<__tree_node_2<_Tp, T>>> {
    #[inline]
    pub unsafe fn deref(&self) -> Ptr<T> { self.__get_np().__get_value() }
}

impl<_Tp: Copy, T: Copy> __tree_const_iterator<_Tp, Ptr<__tree_node<_Tp, T>>> {
    #[inline]
    pub unsafe fn deref(&self) -> Ptr<T> { self.__get_np().__get_value() }
}

impl<_Tp: Copy> __tree_const_iterator<_Tp, Ptr<__tree_node<_Tp, _Tp>>> {
    #[inline]
    pub unsafe fn arrow(&self) -> Ptr<_Tp> { pointer_traits::pointer_to(self.__get_np().__get_value()) }
}

#[inline]
pub unsafe fn eq_tree_const_iterator<_Tp: Copy, T: Copy>(
    __x: __tree_const_iterator<_Tp, Ptr<T>>,
    __y: __tree_const_iterator<_Tp, Ptr<T>>,
) -> bool {
    __x.__ptr == __y.__ptr
}

#[inline]
pub unsafe fn ne_tree_const_iterator<_Tp: Copy, T: Copy>(
    __x: __tree_const_iterator<_Tp, Ptr<T>>,
    __y: __tree_const_iterator<_Tp, Ptr<T>>,
) -> bool {
    !eq_tree_const_iterator(__x, __y)
}

impl<_Tp: Copy, T: Copy> NewWithWrapperTypeInfo<__tree_iterator<_Tp, Ptr<T>>> for __tree_const_iterator<_Tp, Ptr<T>> {
    #[inline(always)]
    unsafe fn new(__p: __tree_iterator<_Tp, Ptr<T>>) -> Self {
        __tree_const_iterator::<_Tp, Ptr<T>>::from___tree_iterator(__p)
    }
}

impl<T: Copy, _Tp: Copy> gtest_printers::Deref<T> for __tree_const_iterator<_Tp, Ptr<__tree_node_2<_Tp, T>>> {
    #[inline(always)]
    unsafe fn deref(&self) -> Ptr<T> { __tree_const_iterator::<_Tp, Ptr<__tree_node_2<_Tp, T>>>::deref(self) }
}

impl<T: Copy, _Tp: Copy> gtest_printers::Deref<T> for __tree_const_iterator<_Tp, Ptr<__tree_node<_Tp, T>>> {
    #[inline(always)]
    unsafe fn deref(&self) -> Ptr<T> { __tree_const_iterator::<_Tp, Ptr<__tree_node<_Tp, T>>>::deref(self) }
}

impl<_Tp: Copy, T: Copy> EqWithValue<__tree_const_iterator<_Tp, Ptr<T>>, _Tp, Ptr<T>, isize>
    for __tree_const_iterator<_Tp, Ptr<T>>
{
    #[inline(always)]
    unsafe fn eq(__x: Self, __y: Self) -> bool { eq_tree_const_iterator::<_Tp, T>(__x, __y) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree<_Tp, _Compare, _Allocator> {
    pub __begin_node: Ptr<__tree_end_node>,
    pub __end_node: __tree_end_node,
    pub __size: usize,
    pub _of: PhantomData<(_Tp, _Compare, _Allocator)>,
}

pub type TreeU16 = __tree<u16, less<u16>, allocator<u16>>;

#[cfg(feature = "unittests")]
pub type TreeCopyAssignable = __tree<Ptr<CopyAssignable>, less<Ptr<CopyAssignable>>, allocator<Ptr<CopyAssignable>>>;

#[cfg(feature = "v8")]
pub type TreeMemoryChunk = __tree<Ptr<MemoryChunk>, less<Ptr<MemoryChunk>>, allocator<Ptr<MemoryChunk>>>;

#[cfg(feature = "unittests")]
pub type TreeMoveAssignable = __tree<Ptr<MoveAssignable>, less<Ptr<MoveAssignable>>, allocator<Ptr<MoveAssignable>>>;

#[cfg(feature = "unittests")]
pub type TreeNotAssignable = __tree<Ptr<NotAssignable>, less<Ptr<NotAssignable>>, allocator<Ptr<NotAssignable>>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_2<_Tp, _Compare, _Allocator, T> {
    pub __begin_node: Ptr<__tree_end_node>,
    pub __end_node: __tree_end_node,
    pub __node_alloc: T,
    pub __size: usize,
    pub _of: PhantomData<(_Tp, _Compare, _Allocator)>,
}

#[cfg(feature = "v8")]
pub type TreeAstModuleRequest = __tree_2<
    Ptr<AstModuleRequest>,
    ModuleRequestComparer,
    ZoneAllocator<Ptr<AstModuleRequest>>,
    ZoneAllocator<__tree_node<Ptr<AstModuleRequest>, Ptr<AstModuleRequest>>>,
>;

#[cfg(feature = "v8")]
pub type TreeBlock =
    __tree_2<Ptr<Block>, BlockCmp, ZoneAllocator<Ptr<Block>>, ZoneAllocator<__tree_node<Ptr<Block>, Ptr<Block>>>>;

#[cfg(feature = "torque_base")]
pub type TreeItem = __tree<Ptr<Item>, less<Ptr<Item>>, allocator<Ptr<Item>>>;

#[cfg(feature = "unittests")]
pub type TreeBasePage = __tree<Ptr<BasePage>, less<Ptr<BasePage>>, allocator<Ptr<BasePage>>>;

#[cfg(feature = "v8")]
pub type TreeHeapObjectHeader =
    __tree<Ptr<HeapObjectHeader>, less<Ptr<HeapObjectHeader>>, allocator<Ptr<HeapObjectHeader>>>;

pub type TreeF64F64 = __tree<f64, less<f64>, allocator<f64>>;

pub type TreeF32 = __tree<f32, less<f32>, allocator<f32>>;

pub type TreeI32I32Allocator = __tree<i32, less<i32>, allocator<i32>>;

#[cfg(feature = "unittests")]
pub type TreeI32I32RecyclingZoneAllocator =
    __tree_2<i32, less<i32>, RecyclingZoneAllocator<i32>, RecyclingZoneAllocator<__tree_node_2<i32>>>;

#[cfg(feature = "v8")]
pub type TreeI32ZoneIntAllocator = __tree_2<i32, less<i32>, ZoneIntAllocator, ZoneAllocator<__tree_node_2<i32>>>;

#[cfg(feature = "unittests")]
pub type TreeI32 =
    __tree<i32, IterationOrder<i32, i32, PersistentMapTestIterationOrderTestTestBodyBadHash>, allocator<i32>>;

pub type TreeI64 = __tree<i64, less<i64>, allocator<i64>>;

pub type TreeIsize = __tree<isize, less<isize>, allocator<isize>>;

pub type TreeI16 = __tree<i16, less<i16>, allocator<i16>>;

pub type TreeI8 = __tree<i8, less<i8>, allocator<i8>>;

#[cfg(feature = "benchmarks")]
pub type TreeObjectTemplate = __tree<
    __value_type<Ptr<WrapperTypeInfo>, Global<ObjectTemplate>>,
    MapValueCompareObjectTemplateWrapperTypeInfo,
    allocator<pair<Ptr<WrapperTypeInfo>, Global<ObjectTemplate>>>,
>;

#[cfg(feature = "unittests")]
pub type TreeValueCZString =
    __tree<__value_type<CZString, Value>, MapValueCompareValue, allocator<pair<CZString, Value>>>;

#[cfg(feature = "torque_base")]
pub type TreeSymbolFn = __tree<
    __value_type<Option<unsafe fn(*mut Ptr<i8>) -> bool>, Symbol>,
    MapValueCompareSymbolFn,
    allocator<pair<Option<unsafe fn(*mut Ptr<i8>) -> bool>, Symbol>>,
>;

pub type TreeStringConst =
    __tree<__value_type<string, string>, MapValueCompareI8CharTraitsStringConst, allocator<pair<string, string>>>;

#[cfg(feature = "v8")]
pub type TreeMeasureUnit = __tree<
    __value_type<string, MeasureUnit>,
    MapValueCompareI8CharTraitsMeasureUnit,
    allocator<pair<string, MeasureUnit>>,
>;

#[cfg(feature = "v8")]
pub type TreePageMemoryRegion = __tree<
    __value_type<Ptr<u8>, Ptr<PageMemoryRegion>>,
    MapValueComparePageMemoryRegionStr,
    allocator<pair<Ptr<u8>, Ptr<PageMemoryRegion>>>,
>;

#[cfg(feature = "v8")]
pub type TreeSourceTextModuleDescriptorEntryAstRawString = __tree_2<
    __value_type<Ptr<AstRawString>, Ptr<SourceTextModuleDescriptorEntry>>,
    MapValueCompareSourceTextModuleDescriptorEntryAstRawString,
    ZoneAllocator<pair<Ptr<AstRawString>, Ptr<SourceTextModuleDescriptorEntry>>>,
    ZoneAllocator<TreeNodeSourceTextModuleDescriptorEntry>,
>;

#[cfg(feature = "v8")]
pub type TreeSourceTextModuleDescriptorEntryAstRawStringComparer = __tree_2<
    __value_type<Ptr<AstRawString>, Ptr<SourceTextModuleDescriptorEntry>>,
    MapValueCompareSourceTextModuleDescriptorEntryAstRawStringComparer,
    ZoneAllocator<pair<Ptr<AstRawString>, Ptr<SourceTextModuleDescriptorEntry>>>,
    ZoneAllocator<TreeNodeSourceTextModuleDescriptorEntry>,
>;

#[cfg(feature = "v8")]
pub type TreeAstRawString = __tree_2<
    __value_type<Ptr<AstRawString>, pair<Ptr<AstRawString>, ScannerLocation>>,
    MapValueCompareAstRawString,
    ZoneAllocatorAstRawString,
    ZoneAllocator<TreeNodeAstRawString>,
>;

#[cfg(feature = "torque_base")]
pub type TreeStringBasicStringExternMacro = __tree<
    __value_type<Ptr<ExternMacro>, string>,
    MapValueCompareStringExternMacro,
    allocator<pair<Ptr<ExternMacro>, string>>,
>;

pub type TreeU8Ptr = __tree<
    __value_type<Ptr<Ptr<rt::c_void>>, Ptr<u8>>,
    MapValueCompareU8PtrPtr,
    allocator<pair<Ptr<Ptr<rt::c_void>>, Ptr<u8>>>,
>;

#[cfg(feature = "cctest")]
pub type TreeCodeEventEntry = __tree<
    __value_type<Ptr<rt::c_void>, CodeEventEntry>,
    MapValueCompareCodeEventEntryPtr,
    allocator<pair<Ptr<rt::c_void>, CodeEventEntry>>,
>;

#[cfg(feature = "testing")]
pub type TreeMockObjectState = __tree<
    __value_type<Ptr<rt::c_void>, MockObjectState>,
    MapValueCompareMockObjectStatePtr,
    allocator<pair<Ptr<rt::c_void>, MockObjectState>>,
>;

pub type TreeTask = __tree<ValueTypeTask, __map_value_compare<f64, PairF64Const, less<f64>>, allocator<PairF64Const>>;

#[cfg(feature = "v8")]
pub type TreeU32F64 = __tree_2<
    __value_type<f64, u32>,
    MapValueCompareU32F64,
    ZoneAllocator<pair<f64, u32>>,
    ZoneAllocator<TreeNodeU32F64>,
>;

#[cfg(feature = "v8")]
pub type TreeOsrScopeState = __tree_2<
    __value_type<i32, OsrScopeState>,
    MapValueCompareOsrScopeStateI32,
    ZoneAllocator<pair<i32, OsrScopeState>>,
    ZoneAllocator<TreeNodeOsrScopeState>,
>;

#[cfg(feature = "benchmarks")]
pub type TreePerFamilyRunReports = __tree<
    __value_type<i32, PerFamilyRunReports>,
    MapValueComparePerFamilyRunReportsI32,
    allocator<pair<i32, PerFamilyRunReports>>,
>;

#[cfg(feature = "unittests")]
pub type TreeInstruction =
    __tree<__value_type<i32, Ptr<Instruction>>, MapValueCompareInstruction, allocator<pair<i32, Ptr<Instruction>>>>;

#[cfg(feature = "testing")]
pub type TreeDevToolsSession = __tree<
    __value_type<i32, BasicPersistent<DevToolsSession, StrongPersistentPolicy>>,
    MapValueCompareDevToolsSessionI32,
    AllocatorI32DevToolsSession,
>;

#[cfg(feature = "v8")]
pub type TreeStackSegment =
    __tree<__value_type<i32, StackSegment>, MapValueCompareStackSegmentI32, allocator<pair<i32, StackSegment>>>;

pub type TreeI32I32Allocator_2 = __tree<__value_type<i32, i32>, MapValueCompareI32I32, allocator<pair<i32, i32>>>;

#[cfg(feature = "v8")]
pub type TreeI32I32ZoneAllocator = __tree_2<
    __value_type<i32, i32>,
    MapValueCompareI32I32,
    ZoneAllocator<pair<i32, i32>>,
    ZoneAllocator<TreeNodeI32I32ValueType>,
>;

pub type TreeI32Pair = __tree<__value_type<i32, pair<i32, i32>>, MapValueCompareI32PairI32, AllocatorI32I32Pair>;

pub type TreeStringBasicStringI32 =
    __tree<__value_type<i32, string>, MapValueCompareStringI32, allocator<pair<i32, string>>>;

#[cfg(feature = "torque_base")]
pub type TreeInstanceTypeTreeI32 = __tree<
    ValueTypeInstanceTypeTreeI32,
    __map_value_compare<i32, PairI32ConstInstanceTypeTree, less<i32>>,
    allocator<PairI32ConstInstanceTypeTree>,
>;

pub type TreeI32UnorderedSet = __tree<
    __value_type<i32, UnorderedSetI32EqualTo>,
    MapValueCompareI32UnorderedSetI32,
    allocator<pair<i32, UnorderedSetI32EqualTo>>,
>;

#[cfg(feature = "testing")]
pub type TreeContext = __tree<
    __value_type<i32, VectorContextGlobal>,
    MapValueCompareContextI32,
    allocator<pair<i32, VectorContextGlobal>>,
>;

pub type TreeU32I32Allocator = __tree<__value_type<i32, u32>, MapValueCompareU32I32, allocator<pair<i32, u32>>>;

#[cfg(feature = "unittests")]
pub type TreeU32I32ZoneAllocator = __tree_2<
    __value_type<i32, u32>,
    MapValueCompareU32I32,
    ZoneAllocator<pair<i32, u32>>,
    ZoneAllocator<TreeNodeU32I32>,
>;

pub type TreeUsizeI32 = __tree<__value_type<i32, usize>, MapValueCompareUsizeI32, allocator<pair<i32, usize>>>;

#[cfg(feature = "unittests")]
pub type TreeI32MoveOnlyType = __tree<
    __value_type<i32, MoveOnlyType<i32>>,
    MapValueCompareI32MoveOnlyTypeI32,
    allocator<pair<i32, MoveOnlyType<i32>>>,
>;

#[cfg(feature = "v8")]
pub type TreeCaseClause =
    __tree<__value_type<i32, Ptr<CaseClause>>, MapValueCompareCaseClauseI32, allocator<pair<i32, Ptr<CaseClause>>>>;

#[cfg(feature = "v8")]
pub type TreeScript =
    __tree<__value_type<i32, Handle_2<Script>>, MapValueCompareScriptI32, allocator<pair<i32, Handle_2<Script>>>>;

#[cfg(feature = "v8")]
pub type TreeJumpInfo = __tree<__value_type<i32, JumpInfo>, MapValueCompareJumpInfoI32, allocator<pair<i32, JumpInfo>>>;

#[cfg(feature = "unittests")]
pub type TreeMutablePage =
    __tree<__value_type<i32, Ptr<MutablePage>>, MapValueCompareMutablePageI32, allocator<pair<i32, Ptr<MutablePage>>>>;

#[cfg(feature = "v8")]
pub type TreeI32ZoneMap = __tree_2<
    __value_type<i32, Ptr<ZoneMap<i32, Ptr<BasicBlock>>>>,
    MapValueCompareI32ZoneMapI32,
    ZoneAllocatorI32I32,
    ZoneAllocator<TreeNodeI32ZoneMap>,
>;

#[cfg(feature = "v8")]
pub type TreeBasicBlockI32 = __tree_2<
    __value_type<i32, Ptr<BasicBlock>>,
    MapValueCompareBasicBlockI32,
    ZoneAllocator<pair<i32, Ptr<BasicBlock>>>,
    ZoneAllocator<TreeNodeBasicBlock>,
>;

#[cfg(feature = "v8")]
pub type TreeBytecodeGraphBuilderEnvironment = __tree_2<
    __value_type<i32, Ptr<BytecodeGraphBuilderEnvironment>>,
    MapValueCompareBytecodeGraphBuilderEnvironmentI32,
    ZoneAllocator<pair<i32, Ptr<BytecodeGraphBuilderEnvironment>>>,
    ZoneAllocator<TreeNodeBytecodeGraphBuilderEnvironment>,
>;

#[cfg(feature = "unittests")]
pub type TreeConstant = __tree<__value_type<i32, Constant>, MapValueCompareConstantI32, allocator<pair<i32, Constant>>>;

#[cfg(feature = "v8")]
pub type TreeInductionVariable = __tree_2<
    __value_type<i32, Ptr<InductionVariable>>,
    MapValueCompareInductionVariableI32,
    ZoneAllocator<pair<i32, Ptr<InductionVariable>>>,
    ZoneAllocator<TreeNodeInductionVariable>,
>;

#[cfg(feature = "v8")]
pub type TreeNodePersistentMapI32 = __tree_2<
    __value_type<i32, PersistentMap<Ptr<Node>, FieldOrElementValue>>,
    MapValueCompareNodePersistentMapI32,
    ZoneAllocatorI32Node,
    ZoneAllocator<TreeNodeNodePersistentMapI32>,
>;

#[cfg(feature = "v8")]
pub type TreePhiMapValue = __tree_2<
    __value_type<i32, Ptr<PhiMapValue>>,
    MapValueComparePhiMapValueI32,
    ZoneAllocator<pair<i32, Ptr<PhiMapValue>>>,
    ZoneAllocator<TreeNodePhiMapValue>,
>;

#[cfg(feature = "unittests")]
pub type TreeBlock_2 = __tree<__value_type<i32, Ptr<Block>>, MapValueCompareBlockI32, allocator<pair<i32, Ptr<Block>>>>;

#[cfg(feature = "v8")]
pub type TreeContextScopeInfo = __tree_2<
    __value_type<i32, ContextScopeInfo>,
    MapValueCompareContextScopeInfoI32,
    ZoneAllocator<pair<i32, ContextScopeInfo>>,
    ZoneAllocator<TreeNodeContextScopeInfo>,
>;

#[cfg(feature = "v8")]
pub type TreeInt32Constant = __tree_2<
    __value_type<i32, Ptr<Int32Constant>>,
    MapValueCompareInt32ConstantI32,
    ZoneAllocator<pair<i32, Ptr<Int32Constant>>>,
    ZoneAllocator<TreeNodeInt32Constant>,
>;

#[cfg(feature = "v8")]
pub type TreeSmiConstant = __tree_2<
    __value_type<i32, Ptr<SmiConstant>>,
    MapValueCompareSmiConstantI32,
    ZoneAllocator<pair<i32, Ptr<SmiConstant>>>,
    ZoneAllocator<TreeNodeSmiConstant>,
>;

#[cfg(feature = "v8")]
pub type TreeTaggedIndexConstant = __tree_2<
    __value_type<i32, Ptr<TaggedIndexConstant>>,
    MapValueCompareTaggedIndexConstantI32,
    ZoneAllocator<pair<i32, Ptr<TaggedIndexConstant>>>,
    ZoneAllocator<TreeNodeTaggedIndexConstant>,
>;

#[cfg(feature = "v8")]
pub type TreePerContextData = __tree<
    __value_type<i32, V8ConsoleMessageStoragePerContextData>,
    MapValueComparePerContextDataI32,
    allocator<pair<i32, V8ConsoleMessageStoragePerContextData>>,
>;

#[cfg(feature = "v8")]
pub type TreeV8InspectorSessionImpl = __tree<
    __value_type<i32, Ptr<V8InspectorSessionImpl>>,
    MapValueCompareV8InspectorSessionImplI32,
    allocator<pair<i32, Ptr<V8InspectorSessionImpl>>>,
>;

#[cfg(feature = "v8")]
pub type TreeProtocolPromiseHandler = __tree<
    ValueTypeProtocolPromiseHandler,
    __map_value_compare<isize, PairIsizeConst, less<isize>>,
    allocator<PairIsizeConst>,
>;

#[cfg(feature = "v8")]
pub type TreeIntPtrConstant = __tree_2<
    __value_type<isize, Ptr<IntPtrConstant>>,
    MapValueCompareIntPtrConstantIsize,
    ZoneAllocator<pair<isize, Ptr<IntPtrConstant>>>,
    ZoneAllocator<TreeNodeIntPtrConstant>,
>;

#[cfg(feature = "v8")]
pub type TreeLabelArray = __tree_2<
    __value_type<array<usize, 4>, Label>,
    MapValueCompare4Usize,
    ZoneAllocatorUsizeArray,
    ZoneAllocator<TreeNodeLabelArray>,
>;

#[cfg(feature = "v8")]
pub type TreeF64I32 =
    __tree<__value_type<pair<i32, String16>, f64>, MapValueCompareString16I32F64, AllocatorI32PairF64>;

#[cfg(feature = "v8")]
pub type TreeI32I32Pair =
    __tree<__value_type<pair<i32, String16>, i32>, MapValueCompareString16I32I32, AllocatorI32PairI32String16>;

pub type TreeI32Isize = __tree<__value_type<pair<isize, isize>, i32>, MapValueCompareIsizeIsize, AllocatorIsize>;

pub type TreeBoolUsizePair =
    __tree<__value_type<pair<usize, usize>, bool>, MapValueCompareUsizeUsizePairBool, AllocatorUsizePairBool>;

pub type TreeU32UsizePair =
    __tree<__value_type<pair<usize, usize>, u32>, MapValueCompareUsizeUsizePairU32, AllocatorUsizePairU32>;

#[cfg(feature = "v8")]
pub type TreeLabelPair = __tree_2<
    __value_type<pair<usize, usize>, Label>,
    MapValueCompareUsizeUsizePairLabel,
    ZoneAllocatorUsizePair,
    ZoneAllocator<TreeNodeLabelPair>,
>;

#[cfg(feature = "v8")]
pub type TreeBranchCondition = __tree_2<
    __value_type<pair<Ptr<Node>, usize>, BranchCondition>,
    MapValueCompareUsizeNodeBranchCondition,
    ZoneAllocatorNodePairBranchCondition,
    ZoneAllocator<TreeNodeBranchCondition>,
>;

#[cfg(feature = "v8")]
pub type TreeNodeWithType = __tree_2<
    __value_type<pair<Ptr<Node>, usize>, NodeWithType>,
    MapValueCompareUsizeNodeNodeWithType,
    ZoneAllocatorNodePairNodeWithType,
    ZoneAllocator<TreeNodeNodeWithType>,
>;

#[cfg(feature = "v8")]
pub type TreeInstructionOperand = __tree_2<
    __value_type<pair<Ptr<ParallelMove>, InstructionOperand>, InstructionOperand>,
    MapValueCompareInstructionOperand,
    ZoneAllocatorParallelMove,
    ZoneAllocator<TreeNodeInstructionOperand>,
>;

#[cfg(feature = "cctest")]
pub type TreeCcTest = __tree<
    __value_type<string, Ptr<CcTest>>,
    MapValueCompareI8CharTraitsCcTestString,
    allocator<pair<string, Ptr<CcTest>>>,
>;

#[cfg(feature = "benchmarks")]
pub type TreeCounterStat = __tree<
    __value_type<string, CounterStat>,
    MapValueCompareI8CharTraitsCounterStatString,
    allocator<pair<string, CounterStat>>,
>;

#[cfg(feature = "unittests")]
pub type TreeValueString =
    __tree<__value_type<string, Value>, MapValueCompareI8CharTraitsValueString, allocator<pair<string, Value>>>;

#[cfg(feature = "benchmarks")]
pub type TreeCounter =
    __tree<__value_type<string, Counter>, MapValueCompareI8CharTraitsCounterString, allocator<pair<string, Counter>>>;

#[cfg(feature = "torque_base")]
pub type TreeJsonObject = __tree<
    __value_type<string, Ptr<JsonObject>>,
    MapValueCompareI8CharTraitsJsonObjectString,
    allocator<pair<string, Ptr<JsonObject>>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeAggregateType = __tree<
    __value_type<string, Ptr<AggregateType>>,
    MapValueCompareI8CharTraitsAggregateTypeString,
    allocator<pair<string, Ptr<AggregateType>>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeClassType = __tree<
    __value_type<string, Ptr<ClassType>>,
    MapValueCompareI8CharTraitsClassTypeString,
    allocator<pair<string, Ptr<ClassType>>>,
>;

pub type TreeI32String =
    __tree<__value_type<string, i32>, MapValueCompareI8CharTraitsI32String, allocator<pair<string, i32>>>;

#[cfg(feature = "redline")]
pub type TreeSelectorRegistryEntry = __tree<
    __value_type<string, SelectorRegistryEntry<Program>>,
    MapValueCompareI8CharTraitsSelectorRegistryEntryString,
    allocator<pair<string, SelectorRegistryEntry<Program>>>,
>;

#[cfg(feature = "redline")]
pub type TreeSelectorRegistryEntry_2 = __tree<
    __value_type<string, SelectorRegistryEntry<Generator>>,
    MapValueCompareI8CharTraitsSelectorRegistryEntryString_2,
    allocator<pair<string, SelectorRegistryEntry<Generator>>>,
>;

#[cfg(feature = "redline")]
pub type TreeSelectorRegistryEntry_3 = __tree<
    __value_type<string, SelectorRegistryEntry<Mutator>>,
    MapValueCompareI8CharTraitsSelectorRegistryEntryString_3,
    allocator<pair<string, SelectorRegistryEntry<Mutator>>>,
>;

pub type TreeStringMapUsize = __tree<
    __value_type<string, MapUsizeString>,
    MapValueCompareI8CharTraitsStringMapI8,
    allocator<pair<string, MapUsizeString>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeStringMapSourcePosition = __tree<
    __value_type<string, MapSourcePosition>,
    MapValueCompareI8CharTraitsStringMapI8_2,
    allocator<pair<string, MapSourcePosition>>,
>;

pub type TreeUsizePairString = __tree<
    __value_type<string, pair<usize, usize>>,
    MapValueCompareI8CharTraitsUsizePairString,
    AllocatorStringPairUsize,
>;

#[cfg(feature = "torque_base")]
pub type TreeAnnotationParameter = __tree<
    __value_type<string, pair<AnnotationParameter, SourcePosition>>,
    MapValueCompareI8CharTraitsAnnotationParameterString,
    AllocatorStringPairAnnotationParameter,
>;

pub type TreeStringBasicStringString =
    __tree<__value_type<string, string>, MapValueCompareI8CharTraitsStringBasicString, allocator<pair<string, string>>>;

#[cfg(feature = "v8")]
pub type TreeCalendar = __tree<
    ValueTypeCalendar,
    __map_value_compare<string, PairStringBasicStringCalendar, less<string>>,
    allocator<PairStringBasicStringCalendar>,
>;

#[cfg(feature = "v8")]
pub type TreeDateTimePatternGenerator = __tree<
    ValueTypeDateTimePatternGenerator,
    __map_value_compare<string, PairStringBasicStringDateTimePatternGenerator, less<string>>,
    allocator<PairStringBasicStringDateTimePatternGenerator>,
>;

#[cfg(feature = "v8")]
pub type TreeSimpleDateFormat = __tree<
    ValueTypeSimpleDateFormat,
    __map_value_compare<string, PairStringBasicStringSimpleDateFormat, less<string>>,
    allocator<PairStringBasicStringSimpleDateFormat>,
>;

pub type TreeI32VectorUniquePtr = __tree<
    __value_type<string, UniquePtrI32VectorDefaultDelete>,
    MapValueCompareI8CharTraitsI32VectorString,
    allocator<pair<string, UniquePtrI32VectorDefaultDelete>>,
>;

pub type TreeSyncPointState = __tree<
    ValueTypeSyncPointState,
    __map_value_compare<string, PairStringBasicStringSyncPointState, LessVoid>,
    allocator<PairStringBasicStringSyncPointState>,
>;

#[cfg(feature = "unittests")]
pub type TreeGcHistogram = __tree<
    ValueTypeGcHistogram,
    __map_value_compare<string, PairStringBasicStringGcHistogram, less<string>>,
    allocator<PairStringBasicStringGcHistogram>,
>;

#[cfg(feature = "torque_base")]
pub type TreeExternMacro = __tree<
    ValueTypeExternMacro,
    __map_value_compare<string, PairStringBasicStringExternMacro, less<string>>,
    allocator<PairStringBasicStringExternMacro>,
>;

#[cfg(feature = "redline")]
pub type TreeHit = __tree<
    ValueTypeHit,
    __map_value_compare<string, PairStringBasicStringHit, less<string>>,
    allocator<PairStringBasicStringHit>,
>;

#[cfg(feature = "testing")]
pub type TreeTypeParameterizedTestSuiteInfo = __tree<
    __value_type<string, TypeParameterizedTestSuiteInfo>,
    MapValueCompareI8CharTraitsTypeParameterizedTestSuiteInfoString,
    allocator<pair<string, TypeParameterizedTestSuiteInfo>>,
>;

pub type TreeUsizeString =
    __tree<__value_type<string, usize>, MapValueCompareI8CharTraitsUsizeString, allocator<pair<string, usize>>>;

#[cfg(feature = "unittests")]
pub type TreeExportSnapshot = __tree<
    __value_type<string, ExportSnapshot>,
    MapValueCompareI8CharTraitsExportSnapshotString,
    allocator<pair<string, ExportSnapshot>>,
>;

#[cfg(feature = "unittests")]
pub type TreeModule = __tree<
    __value_type<string, Global<Module>>,
    MapValueCompareI8CharTraitsModuleString,
    allocator<pair<string, Global<Module>>>,
>;

pub type TreeTimeTicks = __tree<
    __value_type<string, TimeTicks>,
    MapValueCompareI8CharTraitsTimeTicksString,
    allocator<pair<string, TimeTicks>>,
>;

#[cfg(feature = "v8")]
pub type TreeOrderedStats = __tree<
    __value_type<string, OrderedStats>,
    MapValueCompareI8CharTraitsOrderedStatsString,
    allocator<pair<string, OrderedStats>>,
>;

#[cfg(feature = "v8")]
pub type TreePhaseStats = __tree<
    __value_type<string, PhaseStats>,
    MapValueCompareI8CharTraitsPhaseStatsString,
    allocator<pair<string, PhaseStats>>,
>;

#[cfg(feature = "cctest")]
pub type TreeSymbolInfo = __tree<
    __value_type<string, SymbolInfo>,
    MapValueCompareI8CharTraitsSymbolInfoString,
    allocator<pair<string, SymbolInfo>>,
>;

#[cfg(feature = "unittests")]
pub type TreeCapturedOperation = __tree<
    __value_type<string, CapturedOperation>,
    MapValueCompareI8CharTraitsCapturedOperationString,
    allocator<pair<string, CapturedOperation>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeBitFieldStructDeclaration = __tree<
    __value_type<string, Ptr<BitFieldStructDeclaration>>,
    MapValueCompareI8CharTraitsBitFieldStructDeclarationString,
    allocator<pair<string, Ptr<BitFieldStructDeclaration>>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeLocalValue = __tree<
    __value_type<string, LocalValue>,
    MapValueCompareI8CharTraitsLocalValueString,
    allocator<pair<string, LocalValue>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeSourceIdString = __tree<
    __value_type<string, SourceId>,
    MapValueCompareI8CharTraitsSourceIdString,
    allocator<pair<string, SourceId>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeSourcePositionString = __tree<
    __value_type<string, SourcePosition>,
    MapValueCompareI8CharTraitsSourcePositionString,
    allocator<pair<string, SourcePosition>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeSymbolString =
    __tree<__value_type<string, Symbol>, MapValueCompareI8CharTraitsSymbolString, allocator<pair<string, Symbol>>>;

#[cfg(feature = "torque_base")]
pub type TreeVisitResult = __tree<
    __value_type<string, VisitResult>,
    MapValueCompareI8CharTraitsVisitResultString,
    allocator<pair<string, VisitResult>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeJsonValue = __tree<
    __value_type<string, JsonValue>,
    MapValueCompareI8CharTraitsJsonValueString,
    allocator<pair<string, JsonValue>>,
>;

#[cfg(feature = "unittests")]
pub type TreeCanonicalTypeIndex = __tree<
    __value_type<string, CanonicalTypeIndex>,
    MapValueCompareI8CharTraitsCanonicalTypeIndexString,
    allocator<pair<string, CanonicalTypeIndex>>,
>;

pub type TreeI32StringView =
    __tree<__value_type<string_view, i32>, MapValueCompareI8CharTraitsStringView, allocator<pair<string_view, i32>>>;

#[cfg(feature = "v8")]
pub type TreeI32SlotKind = __tree_2<
    ValueTypeI32,
    MapValueCompareI32SlotKind,
    ZoneAllocator<PairSlotKindConst>,
    ZoneAllocator<__tree_node<ValueTypeI32, PairSlotKindConst>>,
>;

pub type TreeU8ValueType = __tree<__value_type<u8, u8>, MapValueCompareU8U8, allocator<pair<u8, u8>>>;

#[cfg(feature = "v8")]
pub type TreeBoolU32 = __tree_2<
    __value_type<u32, bool>,
    MapValueCompareBoolU32,
    ZoneAllocator<pair<u32, bool>>,
    ZoneAllocator<TreeNodeBoolU32>,
>;

pub type TreeI32U32 = __tree<__value_type<u32, i32>, MapValueCompareI32U32, allocator<pair<u32, i32>>>;

#[cfg(feature = "mksnapshot")]
pub type TreeRootIndex = __tree<
    ValueTypeRootIndex,
    __map_value_compare<u32, PairU32ConstRootIndex, less<u32>>,
    allocator<PairU32ConstRootIndex>,
>;

pub type TreeStringBasicStringU32 =
    __tree<__value_type<u32, string>, MapValueCompareStringU32, allocator<pair<u32, string>>>;

pub type TreeU32PairU8 =
    __tree<__value_type<u32, VectorU32PairU8>, MapValueCompareU32PairU32U8, allocator<pair<u32, VectorU32PairU8>>>;

#[cfg(feature = "v8")]
pub type TreeU32PairCallTargetVector = __tree<
    __value_type<u32, VectorU32PairCallTargetVector>,
    MapValueCompareU32PairU32CallTargetVector,
    allocator<pair<u32, VectorU32PairCallTargetVector>>,
>;

#[cfg(feature = "v8")]
pub type TreeI8UniqueArray = __tree<
    __value_type<u32, VectorI8UniqueArray>,
    MapValueCompareI8UniqueArrayU32,
    allocator<pair<u32, VectorI8UniqueArray>>,
>;

pub type TreeU32U32Pair = __tree<__value_type<u32, u32>, MapValueCompareU32U32, allocator<pair<u32, u32>>>;

#[cfg(feature = "v8")]
pub type TreeInliningTree = __tree_2<
    __value_type<u32, Vector<Ptr<InliningTree>>>,
    MapValueCompareInliningTreeU32,
    ZoneAllocator<pair<u32, Vector<Ptr<InliningTree>>>>,
    ZoneAllocator<TreeNodeInliningTree>,
>;

#[cfg(feature = "v8")]
pub type TreeNodeObservation = __tree_2<
    __value_type<u32, Ptr<NodeObservation>>,
    MapValueCompareNodeObservationU32,
    ZoneAllocator<pair<u32, Ptr<NodeObservation>>>,
    ZoneAllocator<TreeNodeNodeObservation>,
>;

#[cfg(feature = "v8")]
pub type TreeNodePersistentMapU32 = __tree_2<
    __value_type<u32, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>,
    MapValueCompareNodePersistentMapU32,
    ZoneAllocatorU32,
    ZoneAllocator<TreeNodeNodePersistentMapU32>,
>;

#[cfg(feature = "v8")]
pub type TreeUint32Constant = __tree_2<
    __value_type<u32, Ptr<Uint32Constant>>,
    MapValueCompareUint32ConstantU32,
    ZoneAllocator<pair<u32, Ptr<Uint32Constant>>>,
    ZoneAllocator<TreeNodeUint32Constant>,
>;

#[cfg(feature = "v8")]
pub type TreeMovableLabel = __tree_2<
    __value_type<u32, MovableLabel>,
    MapValueCompareMovableLabelU32,
    ZoneAllocator<pair<u32, MovableLabel>>,
    ZoneAllocator<TreeNodeMovableLabel>,
>;

#[cfg(feature = "v8")]
pub type TreeNameMap = __tree<__value_type<u32, NameMap>, MapValueCompareNameMapU32, allocator<pair<u32, NameMap>>>;

#[cfg(feature = "v8")]
pub type TreeCompilationPriority = __tree<
    __value_type<u32, CompilationPriority>,
    MapValueCompareCompilationPriorityU32,
    allocator<pair<u32, CompilationPriority>>,
>;

#[cfg(feature = "v8")]
pub type TreeWireBytesRef =
    __tree<__value_type<u32, WireBytesRef>, MapValueCompareWireBytesRefU32, allocator<pair<u32, WireBytesRef>>>;

pub type TreeBoolUsizeValueType =
    __tree<__value_type<usize, bool>, MapValueCompareBoolUsize, allocator<pair<usize, bool>>>;

pub type TreeI32Usize = __tree<__value_type<usize, i32>, MapValueCompareI32Usize, allocator<pair<usize, i32>>>;

#[cfg(feature = "redline")]
pub type TreeSignatureInfo = __tree<
    __value_type<usize, SignatureInfo>,
    MapValueCompareSignatureInfoUsize,
    allocator<pair<usize, SignatureInfo>>,
>;

#[cfg(feature = "v8")]
pub type TreeUsizePairUsize =
    __tree<__value_type<usize, pair<usize, Ptr<NativeModule>>>, MapValueCompareUsizePairUsize, AllocatorUsize>;

#[cfg(feature = "v8")]
pub type TreeAllocationNode = __tree<
    ValueTypeAllocationNode,
    __map_value_compare<usize, PairUsizeConstAllocationNode, less<usize>>,
    allocator<PairUsizeConstAllocationNode>,
>;

#[cfg(feature = "v8")]
pub type TreeWasmCodeUniquePtr = __tree<
    ValueTypeWasmCode,
    __map_value_compare<usize, PairUsizeConstWasmCode, less<usize>>,
    allocator<PairUsizeConstWasmCode>,
>;

pub type TreeUsizeVector = __tree<
    ValueTypeUsize,
    __map_value_compare<usize, PairUsizeConstUsize, less<usize>>,
    allocator<PairUsizeConstUsize>,
>;

pub type TreeU32UsizeAllocator = __tree<__value_type<usize, u32>, MapValueCompareU32Usize, allocator<pair<usize, u32>>>;

pub type TreeUsizeUsizeValueType =
    __tree<__value_type<usize, usize>, MapValueCompareUsizeUsizeLess, allocator<pair<usize, usize>>>;

#[cfg(feature = "unittests")]
pub type TreeUsizeMoveOnlyType = __tree<
    __value_type<usize, MoveOnlyType<usize>>,
    MapValueCompareUsizeMoveOnlyTypeUsize,
    allocator<pair<usize, MoveOnlyType<usize>>>,
>;

#[cfg(feature = "v8")]
pub type TreeRangeStack =
    __tree<__value_type<usize, RangeStack>, MapValueCompareRangeStackUsize, allocator<pair<usize, RangeStack>>>;

#[cfg(feature = "v8")]
pub type TreeCodeEntryMapInfo = __tree<
    __value_type<usize, CodeEntryMapInfo>,
    MapValueCompareCodeEntryMapInfo,
    allocator<pair<usize, CodeEntryMapInfo>>,
>;

#[cfg(feature = "v8")]
pub type TreeJitAllocation = __tree<
    __value_type<usize, JitAllocation>,
    MapValueCompareJitAllocationUsize,
    StlAllocator<pair<usize, JitAllocation>>,
>;

#[cfg(feature = "v8")]
pub type TreeJitPage =
    __tree<__value_type<usize, Ptr<JitPage>>, MapValueCompareJitPageUsize, StlAllocator<pair<usize, Ptr<JitPage>>>>;

pub type TreeWasmCodePointer = __tree<
    __value_type<usize, WasmCodePointer>,
    MapValueCompareWasmCodePointerUsize,
    allocator<pair<usize, WasmCodePointer>>,
>;

#[cfg(feature = "v8")]
pub type TreeFloat64Constant = __tree_2<
    __value_type<usize, Ptr<Float64Constant>>,
    MapValueCompareFloat64ConstantUsize,
    ZoneAllocator<pair<usize, Ptr<Float64Constant>>>,
    ZoneAllocator<TreeNodeFloat64Constant>,
>;

#[cfg(feature = "v8")]
pub type TreeHeapConstantUsize = __tree_2<
    __value_type<usize, Ptr<HeapConstant>>,
    MapValueCompareHeapConstantUsize,
    ZoneAllocator<pair<usize, Ptr<HeapConstant>>>,
    ZoneAllocator<TreeNodeHeapConstantUsize>,
>;

#[cfg(feature = "v8")]
pub type TreeHoleyFloat64Constant = __tree_2<
    __value_type<usize, Ptr<HoleyFloat64Constant>>,
    MapValueCompareHoleyFloat64ConstantUsize,
    ZoneAllocator<pair<usize, Ptr<HoleyFloat64Constant>>>,
    ZoneAllocator<TreeNodeHoleyFloat64Constant>,
>;

#[cfg(feature = "v8")]
pub type TreeWasmCodePtr =
    __tree<__value_type<usize, Ptr<WasmCode>>, MapValueCompareWasmCodeUsize, allocator<pair<usize, Ptr<WasmCode>>>>;

#[cfg(feature = "unittests")]
pub type TreeStringBasicStringCrashKeyId =
    __tree<__value_type<CrashKeyId, string>, MapValueCompareStringCrashKeyId, allocator<pair<CrashKeyId, string>>>;

#[cfg(feature = "shell")]
pub type TreeFunction = __tree<
    ValueTypeFunction,
    __map_value_compare<Ptr<Isolate>, PairIsolateConstFunction, less<Ptr<Isolate>>>,
    allocator<PairIsolateConstFunction>,
>;

#[cfg(feature = "v8")]
pub type TreeDefaultForegroundTaskRunner = __tree<
    __value_type<Ptr<Isolate>, shared_ptr<DefaultForegroundTaskRunner>>,
    MapValueCompareDefaultForegroundTaskRunnerIsolate,
    allocator<pair<Ptr<Isolate>, shared_ptr<DefaultForegroundTaskRunner>>>,
>;

#[cfg(feature = "v8")]
pub type TreeWasmCompileControls = __tree<
    __value_type<Ptr<Isolate>, WasmCompileControls>,
    MapValueCompareWasmCompileControlsIsolate,
    allocator<pair<Ptr<Isolate>, WasmCompileControls>>,
>;

#[cfg(feature = "unittests")]
pub type TreeI32UseCounterFeature = __tree<
    __value_type<UseCounterFeature, i32>,
    MapValueCompareI32UseCounterFeature,
    allocator<pair<UseCounterFeature, i32>>,
>;

#[cfg(feature = "v8")]
pub type TreeTree = __tree_2<
    __value_type<Vector<u32>, Ptr<Tree>>,
    MapValueCompareU32Vector,
    ZoneAllocator<pair<Vector<u32>, Ptr<Tree>>>,
    ZoneAllocator<TreeNodeTree>,
>;

#[cfg(feature = "v8")]
pub type TreeHeadAndTailIsolate = __tree<
    __value_type<Ptr<isolate::Isolate>, HeadAndTail>,
    MapValueCompareHeadAndTailIsolate,
    allocator<pair<Ptr<isolate::Isolate>, HeadAndTail>>,
>;

#[cfg(feature = "v8")]
pub type TreeI32Vector = __tree<
    ValueTypeI32Vector,
    __map_value_compare<Ptr<Label>, PairLabelConst, less<Ptr<Label>>>,
    allocator<PairLabelConst>,
>;

#[cfg(feature = "unittests")]
pub type TreeI32MachineRepresentation = __tree<
    __value_type<MachineRepresentation, i32>,
    MapValueCompareI32MachineRepresentation,
    allocator<pair<MachineRepresentation, i32>>,
>;

#[cfg(feature = "unittests")]
pub type TreeAllocatedOperandVector = __tree<
    ValueTypeAllocatedOperand,
    __map_value_compare<
        MachineRepresentation,
        PairMachineRepresentationConstAllocatedOperand,
        less<MachineRepresentation>,
    >,
    allocator<PairMachineRepresentationConstAllocatedOperand>,
>;

#[cfg(feature = "unittests")]
pub type TreeConstantOperand = __tree<
    ValueTypeConstantOperand,
    __map_value_compare<
        MachineRepresentation,
        PairMachineRepresentationConstConstantOperand,
        less<MachineRepresentation>,
    >,
    allocator<PairMachineRepresentationConstConstantOperand>,
>;

#[cfg(feature = "v8")]
pub type TreeRootConstant = __tree_2<
    __value_type<RootIndex, Ptr<RootConstant>>,
    MapValueCompareRootConstantRootIndex,
    ZoneAllocator<pair<RootIndex, Ptr<RootConstant>>>,
    ZoneAllocator<TreeNodeRootConstant>,
>;

#[cfg(feature = "v8")]
pub type TreeU32Smi = __tree_2<
    __value_type<TaggedSmi, u32>,
    MapValueCompareSmiSmi,
    ZoneAllocator<pair<TaggedSmi, u32>>,
    ZoneAllocator<TreeNodeU32Smi>,
>;

#[cfg(feature = "v8")]
pub type TreeUsizeZone =
    __tree<__value_type<Ptr<Zone>, usize>, MapValueCompareUsizeZone, allocator<pair<Ptr<Zone>, usize>>>;

#[cfg(feature = "v8")]
pub type TreeAstNodeSourceRanges = __tree_2<
    __value_type<Ptr<ZoneObject>, Ptr<AstNodeSourceRanges>>,
    MapValueCompareAstNodeSourceRangesZoneObject,
    ZoneAllocator<pair<Ptr<ZoneObject>, Ptr<AstNodeSourceRanges>>>,
    ZoneAllocator<TreeNodeAstNodeSourceRanges>,
>;

#[cfg(feature = "v8")]
pub type TreeMigrateMovesDummy = __tree_2<
    __value_type<MoveKey, MigrateMovesDummy>,
    MapValueCompareMigrateMovesDummyMoveKey,
    ZoneAllocator<pair<MoveKey, MigrateMovesDummy>>,
    ZoneAllocator<TreeNodeMigrateMovesDummy>,
>;

#[cfg(feature = "v8")]
pub type TreeUsizeMoveKey = __tree_2<
    __value_type<MoveKey, usize>,
    MapValueCompareUsizeMoveKey,
    ZoneAllocator<pair<MoveKey, usize>>,
    ZoneAllocator<TreeNodeUsizeMoveKey>,
>;

#[cfg(feature = "v8")]
pub type TreeNodeBasicBlock_2 = __tree_2<
    __value_type<Ptr<BasicBlock>, Ptr<Node>>,
    MapValueCompareNodeBasicBlock,
    ZoneAllocator<pair<Ptr<BasicBlock>, Ptr<Node>>>,
    ZoneAllocator<TreeNodeNodeBasicBlock>,
>;

#[cfg(feature = "v8")]
pub type TreeNodeVector = __tree<
    ValueTypeNode,
    __map_value_compare<Ptr<CodeAssemblerVariableImpl>, PairCodeAssemblerVariableImplConst, ImplComparator>,
    allocator<PairCodeAssemblerVariableImplConst>,
>;

#[cfg(feature = "v8")]
pub type TreeNodeCodeAssemblerVariableImpl = __tree<
    __value_type<Ptr<CodeAssemblerVariableImpl>, Ptr<Node>>,
    MapValueCompareNodeImplComparator,
    allocator<pair<Ptr<CodeAssemblerVariableImpl>, Ptr<Node>>>,
>;

#[cfg(feature = "v8")]
pub type TreeHeapConstantHeapObjectRef = __tree_2<
    __value_type<HeapObjectRef, Ptr<HeapConstant>>,
    MapValueCompareHeapConstantHeapObjectRef,
    ZoneAllocator<pair<HeapObjectRef, Ptr<HeapConstant>>>,
    ZoneAllocator<TreeNodeHeapConstantHeapObjectRef>,
>;

#[cfg(feature = "v8")]
pub type TreeTrustedConstant = __tree_2<
    __value_type<HeapObjectRef, Ptr<TrustedConstant>>,
    MapValueCompareTrustedConstantHeapObjectRef,
    ZoneAllocator<pair<HeapObjectRef, Ptr<TrustedConstant>>>,
    ZoneAllocator<TreeNodeTrustedConstant>,
>;

#[cfg(feature = "v8")]
pub type TreeUsePosition = __tree_2<
    __value_type<Ptr<InstructionOperand>, Ptr<UsePosition>>,
    MapValueCompareUsePositionInstructionOperand,
    ZoneAllocator<pair<Ptr<InstructionOperand>, Ptr<UsePosition>>>,
    ZoneAllocator<TreeNodeUsePosition>,
>;

#[cfg(feature = "v8")]
pub type TreeI32InstructionOperand = __tree_2<
    __value_type<InstructionOperand, i32>,
    MapValueCompareI32OperandAsKeyLess,
    ZoneAllocator<pair<InstructionOperand, i32>>,
    ZoneAllocator<TreeNodeI32InstructionOperand>,
>;

#[cfg(feature = "unittests")]
pub type TreeMachineRepresentation = __tree<
    __value_type<InstructionOperand, MachineRepresentation>,
    MapValueCompareMachineRepresentation,
    allocator<pair<InstructionOperand, MachineRepresentation>>,
>;

#[cfg(feature = "v8")]
pub type TreeAssessment = __tree_2<
    __value_type<InstructionOperand, Ptr<Assessment>>,
    MapValueCompareAssessment,
    ZoneAllocator<pair<InstructionOperand, Ptr<Assessment>>>,
    ZoneAllocator<TreeNodeAssessment>,
>;

#[cfg(feature = "v8")]
pub type TreeMapRefZoneVector = __tree_2<
    __value_type<MapRef, ZoneVector<MapRef>>,
    MapValueCompareMapRefZoneVectorMapRef,
    ZoneAllocator<pair<MapRef, ZoneVector<MapRef>>>,
    ZoneAllocator<TreeNodeMapRefZoneVector>,
>;

#[cfg(feature = "v8")]
pub type TreeMapRefZoneCompactSet = __tree_2<
    __value_type<Ptr<Node>, ZoneCompactSet<MapRef>>,
    MapValueCompareMapRefZoneCompactSetNode,
    ZoneAllocator<pair<Ptr<Node>, ZoneCompactSet<MapRef>>>,
    ZoneAllocator<TreeNodeMapRefZoneCompactSet>,
>;

#[cfg(feature = "v8")]
pub type TreeNodeVector_2 = __tree_2<
    __value_type<Ptr<Node>, NodeVector>,
    MapValueCompareNodeVectorNode,
    ZoneAllocator<pair<Ptr<Node>, NodeVector>>,
    ZoneAllocator<TreeNodeNodeVector>,
>;

#[cfg(feature = "v8")]
pub type TreeFieldInfo = __tree_2<
    __value_type<Ptr<Node>, CsaLoadEliminationFieldInfo>,
    MapValueCompareFieldInfoNode,
    ZoneAllocator<pair<Ptr<Node>, CsaLoadEliminationFieldInfo>>,
    ZoneAllocator<TreeNodeFieldInfo>,
>;

#[cfg(feature = "v8")]
pub type TreeFieldInfo_2 = __tree_2<
    __value_type<Ptr<Node>, LoadEliminationFieldInfo>,
    MapValueCompareFieldInfoNode_2,
    ZoneAllocator<pair<Ptr<Node>, LoadEliminationFieldInfo>>,
    ZoneAllocator<TreeNodeFieldInfo_2>,
>;

#[cfg(feature = "v8")]
pub type TreeNodePersistentMapNodeFieldInfo = __tree_2<
    __value_type<Ptr<Node>, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>,
    MapValueCompareNodePersistentMapNodeFieldInfo,
    ZoneAllocatorNodeFieldInfo,
    ZoneAllocator<TreeNodeNodePersistentMapNodeFieldInfo>,
>;

#[cfg(feature = "v8")]
pub type TreeNodePersistentMapNodeFieldOrElementValue = __tree_2<
    __value_type<Ptr<Node>, PersistentMap<Ptr<Node>, FieldOrElementValue>>,
    MapValueCompareNodePersistentMapNodeFieldOrElementValue,
    ZoneAllocatorNodeFieldOrElementValue,
    ZoneAllocator<TreeNodeNodePersistentMapNodeFieldOrElementValue>,
>;

#[cfg(feature = "v8")]
pub type TreeFieldOrElementValue = __tree_2<
    __value_type<Ptr<Node>, FieldOrElementValue>,
    MapValueCompareFieldOrElementValueNode,
    ZoneAllocator<pair<Ptr<Node>, FieldOrElementValue>>,
    ZoneAllocator<TreeNodeFieldOrElementValue>,
>;

#[cfg(feature = "v8")]
pub type TreeBlockAssessments = __tree_2<
    __value_type<RpoNumber, Ptr<BlockAssessments>>,
    MapValueCompareBlockAssessmentsRpoNumber,
    ZoneAllocator<pair<RpoNumber, Ptr<BlockAssessments>>>,
    ZoneAllocator<TreeNodeBlockAssessments>,
>;

#[cfg(feature = "v8")]
pub type TreeDelayedAssessments = __tree_2<
    __value_type<RpoNumber, Ptr<DelayedAssessments>>,
    MapValueCompareDelayedAssessmentsRpoNumber,
    ZoneAllocator<pair<RpoNumber, Ptr<DelayedAssessments>>>,
    ZoneAllocator<TreeNodeDelayedAssessments>,
>;

#[cfg(feature = "v8")]
pub type TreeChooseOneOfTwoPredecessorStatesDummy = __tree_2<
    __value_type<Ptr<TopLevelLiveRange>, ChooseOneOfTwoPredecessorStatesDummy>,
    MapValueCompareChooseOneOfTwoPredecessorStatesDummyTopLevelLiveRange,
    ZoneAllocator<pair<Ptr<TopLevelLiveRange>, ChooseOneOfTwoPredecessorStatesDummy>>,
    ZoneAllocator<TreeNodeChooseOneOfTwoPredecessorStatesDummy>,
>;

#[cfg(feature = "v8")]
pub type TreeComputeStateFromManyPredecessorsVote = __tree_2<
    __value_type<Ptr<TopLevelLiveRange>, ComputeStateFromManyPredecessorsVote>,
    MapValueCompareComputeStateFromManyPredecessorsVote,
    ZoneAllocator<pair<Ptr<TopLevelLiveRange>, ComputeStateFromManyPredecessorsVote>>,
    ZoneAllocator<TreeNodeComputeStateFromManyPredecessorsVote>,
>;

#[cfg(feature = "v8")]
pub type TreeI32TopLevelLiveRange = __tree_2<
    __value_type<Ptr<TopLevelLiveRange>, i32>,
    MapValueCompareI32TopLevelLiveRange,
    ZoneAllocator<pair<Ptr<TopLevelLiveRange>, i32>>,
    ZoneAllocator<TreeNodeI32TopLevelLiveRange>,
>;

#[cfg(feature = "v8")]
pub type TreeAllocatedOperandPtr = __tree_2<
    __value_type<Ptr<TopLevelLiveRange>, Ptr<AllocatedOperand>>,
    MapValueCompareAllocatedOperandTopLevelLiveRange,
    ZoneAllocator<pair<Ptr<TopLevelLiveRange>, Ptr<AllocatedOperand>>>,
    ZoneAllocator<TreeNodeAllocatedOperand>,
>;

#[cfg(feature = "v8")]
pub type TreeNodeVariable = __tree_2<
    __value_type<Variable, Ptr<Node>>,
    MapValueCompareNodeVariable,
    ZoneAllocator<pair<Variable, Ptr<Node>>>,
    ZoneAllocator<TreeNodeNodeVariable>,
>;

#[cfg(feature = "unittests")]
pub type TreeInterpreterStateKey = __tree<
    __value_type<InterpreterStateKey, InterpreterStateKey>,
    MapValueCompareInterpreterStateKeyInterpreterStateKey,
    allocator<pair<InterpreterStateKey, InterpreterStateKey>>,
>;

#[cfg(feature = "v8")]
pub type TreeUsizeOpIndex = __tree_2<
    __value_type<OpIndex, usize>,
    MapValueCompareUsizeOpIndex,
    ZoneAllocator<pair<OpIndex, usize>>,
    ZoneAllocator<TreeNodeUsizeOpIndex>,
>;

#[cfg(feature = "v8")]
pub type TreeOpIndexMap = __tree<
    ValueTypeOpIndex,
    __map_value_compare<OpIndex, PairOpIndexConst, less<OpIndex>>,
    allocator<PairOpIndexConst>,
>;

#[cfg(feature = "v8")]
pub type TreeOpIndexPair =
    __tree<__value_type<OpIndex, OpIndex>, MapValueCompareOpIndexOpIndex, allocator<pair<OpIndex, OpIndex>>>;

#[cfg(feature = "v8")]
pub type TreeInlinedAllocationSmallZoneVector = __tree_2<
    __value_type<Ptr<InlinedAllocation>, SmallZoneVector<Ptr<InlinedAllocation>, 2>>,
    MapValueCompareInlinedAllocationInlinedAllocation,
    ZoneAllocatorInlinedAllocation,
    ZoneAllocator<TreeNodeInlinedAllocation>,
>;

#[cfg(feature = "v8")]
pub type TreeBoundsCheckInfo = __tree_2<
    __value_type<Ptr<ValueNode>, BoundsCheckInfo>,
    MapValueCompareBoundsCheckInfoValueNode,
    ZoneAllocator<pair<Ptr<ValueNode>, BoundsCheckInfo>>,
    ZoneAllocator<TreeNodeBoundsCheckInfo>,
>;

#[cfg(feature = "v8")]
pub type TreeRange = __tree_2<
    __value_type<Ptr<ValueNode>, Range>,
    MapValueCompareRangeValueNode,
    ZoneAllocator<pair<Ptr<ValueNode>, Range>>,
    ZoneAllocator<TreeNodeRange>,
>;

#[cfg(feature = "v8")]
pub type TreeI32ZoneList = __tree_2<
    __value_type<Ptr<Capture>, Ptr<ZoneList<i32>>>,
    MapValueCompareI32ZoneList,
    ZoneAllocator<pair<Ptr<Capture>, Ptr<ZoneList<i32>>>>,
    ZoneAllocator<TreeNodeI32ZoneList>,
>;

#[cfg(feature = "v8")]
pub type TreeI32ZoneList_2 = __tree_2<
    __value_type<Ptr<Capture>, Ptr<ZoneList<i32>>>,
    MapValueCompareI32ZoneList_2,
    ZoneAllocator<pair<Ptr<Capture>, Ptr<ZoneList<i32>>>>,
    ZoneAllocator<TreeNodeI32ZoneList>,
>;

#[cfg(feature = "v8")]
pub type TreeI32ZoneList_3 = __tree_2<
    __value_type<Ptr<Capture>, Ptr<ZoneList<i32>>>,
    MapValueCompareI32ZoneList_3,
    ZoneAllocator<pair<Ptr<Capture>, Ptr<ZoneList<i32>>>>,
    ZoneAllocator<TreeNodeI32ZoneList>,
>;

#[cfg(feature = "v8")]
pub type TreeI32ZoneList_4 = __tree_2<
    __value_type<Ptr<Capture>, Ptr<ZoneList<i32>>>,
    MapValueCompareI32ZoneList_4,
    ZoneAllocator<pair<Ptr<Capture>, Ptr<ZoneList<i32>>>>,
    ZoneAllocator<TreeNodeI32ZoneList>,
>;

#[cfg(feature = "torque_base")]
pub type TreeInstanceTypeTreeInstanceTypeTree = __tree<
    ValueTypeInstanceTypeTreeInstanceTypeTree,
    __map_value_compare<Ptr<InstanceTypeTree>, PairInstanceTypeTree, CompareUnconstrainedTypes>,
    allocator<PairInstanceTypeTree>,
>;

#[cfg(feature = "torque_base")]
pub type TreeStringBasicStringDefinitionLocation = __tree<
    __value_type<DefinitionLocation, string>,
    MapValueCompareStringDefinitionLocation,
    allocator<pair<DefinitionLocation, string>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeSourceIdSet = __tree<
    __value_type<SourceId, SetSourceId>,
    MapValueCompareSourceIdSourceId,
    allocator<pair<SourceId, SetSourceId>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeSourcePositionPair = __tree<
    __value_type<SourceId, VectorSourcePosition>,
    MapValueCompareSourcePositionSourceId,
    allocator<pair<SourceId, VectorSourcePosition>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeDeclarable = __tree<
    ValueTypeDeclarable,
    __map_value_compare<SourceId, PairSourceIdConst, less<SourceId>>,
    allocator<PairSourceIdConst>,
>;

#[cfg(feature = "torque_base")]
pub type TreePerFileStreams = __tree<
    __value_type<SourceId, PerFileStreams>,
    MapValueComparePerFileStreamsSourceId,
    allocator<pair<SourceId, PerFileStreams>>,
>;

#[cfg(feature = "torque_base")]
pub type TreePublishDiagnosticsNotification = __tree<
    __value_type<SourceId, PublishDiagnosticsNotification>,
    MapValueComparePublishDiagnosticsNotificationSourceId,
    allocator<pair<SourceId, PublishDiagnosticsNotification>>,
>;

#[cfg(feature = "v8")]
pub type TreeNativeModuleWeakPtr = __tree<
    ValueTypeNativeModule,
    __map_value_compare<NativeModuleCacheKey, PairNativeModuleCacheKeyConst, less<NativeModuleCacheKey>>,
    allocator<PairNativeModuleCacheKeyConst>,
>;

#[cfg(feature = "testing")]
pub type TreeI32Map = __tree<
    __value_type<WasmOpcode, MapU32I32Allocator>,
    MapValueCompareI32MapWasmOpcode,
    allocator<pair<WasmOpcode, MapU32I32Allocator>>,
>;

#[cfg(feature = "unittests")]
pub type TreeI8Array =
    __tree<__value_type<ShuffleKey, array<i8, 16>>, MapValueCompareI8ArrayShuffleKey, AllocatorShuffleKey>;

#[cfg(feature = "v8")]
pub type TreeDisassemblyCollectorImpl = __tree<
    ValueTypeDisassemblyCollectorImpl,
    __map_value_compare<String16, PairString16ConstDisassemblyCollectorImpl, less<String16>>,
    allocator<PairString16ConstDisassemblyCollectorImpl>,
>;

#[cfg(feature = "v8")]
pub type TreeLocation = __tree<
    ValueTypeLocation,
    __map_value_compare<String16, PairString16ConstLocation, less<String16>>,
    allocator<PairString16ConstLocation>,
>;

#[cfg(feature = "v8")]
pub type TreeBreakpointInfo = __tree<
    __value_type<String16, BreakpointInfo>,
    MapValueCompareBreakpointInfoString16,
    allocator<pair<String16, BreakpointInfo>>,
>;

#[cfg(feature = "v8")]
pub type TreeHeadAndTailVoid = __tree<
    __value_type<Ptr<rt::c_void>, HeadAndTail>,
    MapValueCompareHeadAndTailVoidPtr,
    allocator<pair<Ptr<rt::c_void>, HeadAndTail>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeSourceIdTorqueMacro = __tree<
    pair<Ptr<TorqueMacro>, SourceId>,
    less<pair<Ptr<TorqueMacro>, SourceId>>,
    allocator<pair<Ptr<TorqueMacro>, SourceId>>,
>;

#[cfg(feature = "shell")]
pub type TreeWorker = __tree<shared_ptr<Worker>, less<shared_ptr<Worker>>, allocator<shared_ptr<Worker>>>;

#[cfg(feature = "v8")]
pub type TreeNativeModuleSharedPtr =
    __tree<shared_ptr<NativeModule>, less<shared_ptr<NativeModule>>, allocator<shared_ptr<NativeModule>>>;

pub type TreeI8CharTraitsString = __tree<string, less<string>, allocator<string>>;

pub type TreeI8CharTraitsStringView = __tree<string_view, less<string_view>, allocator<string_view>>;

#[cfg(feature = "v8")]
pub type TreeI32ValueNode = __tree_2<
    tuple_3<Ptr<ValueNode>>,
    less<tuple_3<Ptr<ValueNode>>>,
    ZoneAllocator<tuple_3<Ptr<ValueNode>>>,
    ZoneAllocatorValueNode,
>;

#[cfg(feature = "testing")]
pub type TreeUntypedFunctionMockerBase = __tree<
    Ptr<UntypedFunctionMockerBase>,
    less<Ptr<UntypedFunctionMockerBase>>,
    allocator<Ptr<UntypedFunctionMockerBase>>,
>;

pub type TreeU8 = __tree<u8, less<u8>, allocator<u8>>;

pub type TreeU32U32Allocator = __tree<u32, less<u32>, allocator<u32>>;

#[cfg(feature = "v8")]
pub type TreeU32U32ZoneAllocator = __tree_2<u32, less<u32>, ZoneAllocator<u32>, ZoneAllocator<__tree_node_2<u32>>>;

pub type TreeU64 = __tree<u64, less<u64>, allocator<u64>>;

pub type TreeUsizeUsize = __tree<usize, less<usize>, allocator<usize>>;

#[cfg(feature = "v8")]
pub type TreeElementsKind = __tree<ElementsKind, less<ElementsKind>, allocator<ElementsKind>>;

#[cfg(feature = "v8")]
pub type TreeSourceTextModule = __tree_2<
    Handle_2<SourceTextModule>,
    AsyncEvaluationOrdinalCompare,
    ZoneAllocator<Handle_2<SourceTextModule>>,
    ZoneAllocatorSourceTextModuleTreeNode,
>;

#[cfg(feature = "unittests")]
pub type TreeNormalPage = __tree<Ptr<NormalPage>, less<Ptr<NormalPage>>, allocator<Ptr<NormalPage>>>;

#[cfg(feature = "v8")]
pub type TreeSegmentedTableSegment = __tree<
    SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>,
    less<SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>>,
    allocator<SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>>,
>;

#[cfg(feature = "v8")]
pub type TreeSegmentedTableSegment_2 = __tree<
    SegmentedTableSegment<ExternalPointerTableEntry, 536870912>,
    less<SegmentedTableSegment<ExternalPointerTableEntry, 536870912>>,
    allocator<SegmentedTableSegment<ExternalPointerTableEntry, 536870912>>,
>;

#[cfg(feature = "v8")]
pub type TreeSegmentedTableSegment_3 = __tree<
    SegmentedTableSegment<JSDispatchEntry, 536870912>,
    less<SegmentedTableSegment<JSDispatchEntry, 536870912>>,
    allocator<SegmentedTableSegment<JSDispatchEntry, 536870912>>,
>;

#[cfg(feature = "v8")]
pub type TreeSegmentedTableSegment_4 = __tree<
    SegmentedTableSegment<TrustedPointerTableEntry, 67108864>,
    less<SegmentedTableSegment<TrustedPointerTableEntry, 67108864>>,
    allocator<SegmentedTableSegment<TrustedPointerTableEntry, 67108864>>,
>;

#[cfg(feature = "v8")]
pub type TreeAccessorPair = __tree<Tagged<AccessorPair>, less<Tagged<AccessorPair>>, allocator<Tagged<AccessorPair>>>;

#[cfg(feature = "unittests")]
pub type TreeSmi = __tree<TaggedSmi, less<TaggedSmi>, allocator<TaggedSmi>>;

#[cfg(feature = "v8")]
pub type TreeVariable =
    __tree<Ptr<variables::Variable>, less<Ptr<variables::Variable>>, allocator<Ptr<variables::Variable>>>;

#[cfg(feature = "v8")]
pub type TreeCodeAssemblerVariableImpl = __tree_2<
    Ptr<CodeAssemblerVariableImpl>,
    ImplComparator,
    ZoneAllocator<Ptr<CodeAssemblerVariableImpl>>,
    ZoneAllocator<__tree_node<Ptr<CodeAssemblerVariableImpl>, Ptr<CodeAssemblerVariableImpl>>>,
>;

#[cfg(feature = "v8")]
pub type TreeInstructionOperand_2 = __tree_2<
    InstructionOperand,
    OperandAsKeyLess,
    ZoneAllocator<InstructionOperand>,
    ZoneAllocator<__tree_node<InstructionOperand, InstructionOperand>>,
>;

#[cfg(feature = "v8")]
pub type TreeJSInliningHeuristicCandidate = __tree_2<
    JSInliningHeuristicCandidate,
    CandidateCompare,
    ZoneAllocator<JSInliningHeuristicCandidate>,
    ZoneAllocator<__tree_node<JSInliningHeuristicCandidate, JSInliningHeuristicCandidate>>,
>;

#[cfg(feature = "v8")]
pub type TreeNodeNodeAllocator = __tree<Ptr<Node>, less<Ptr<Node>>, allocator<Ptr<Node>>>;

#[cfg(feature = "v8")]
pub type TreeNodeNodeZoneAllocator =
    __tree_2<Ptr<Node>, less<Ptr<Node>>, ZoneAllocator<Ptr<Node>>, ZoneAllocator<__tree_node<Ptr<Node>, Ptr<Node>>>>;

#[cfg(feature = "v8")]
pub type TreeRpoNumberAllocator = __tree<RpoNumber, less<RpoNumber>, allocator<RpoNumber>>;

#[cfg(feature = "v8")]
pub type TreeRpoNumberZoneAllocator =
    __tree_2<RpoNumber, less<RpoNumber>, ZoneAllocator<RpoNumber>, ZoneAllocator<__tree_node_2<RpoNumber>>>;

#[cfg(feature = "unittests")]
pub type TreeOpIndexAllocator = __tree<OpIndex, less<OpIndex>, allocator<OpIndex>>;

#[cfg(feature = "v8")]
pub type TreeOpIndexZoneAllocator =
    __tree_2<OpIndex, less<OpIndex>, ZoneAllocator<OpIndex>, ZoneAllocator<__tree_node_2<OpIndex>>>;

#[cfg(feature = "v8")]
pub type TreeStoreOp =
    __tree_2<StoreLoadInfo<StoreOp>, StoreInfoCompare, ZoneAllocator<StoreLoadInfo<StoreOp>>, ZoneAllocatorStoreOp>;

#[cfg(feature = "v8")]
pub type TreeBasicBlockBasicBlock = __tree<
    Ptr<maglev_basic_block::BasicBlock>,
    less<Ptr<maglev_basic_block::BasicBlock>>,
    allocator<Ptr<maglev_basic_block::BasicBlock>>,
>;

#[cfg(feature = "v8")]
pub type TreeInlinedAllocation = __tree_2<
    Ptr<InlinedAllocation>,
    less<Ptr<InlinedAllocation>>,
    ZoneAllocator<Ptr<InlinedAllocation>>,
    ZoneAllocator<__tree_node<Ptr<InlinedAllocation>, Ptr<InlinedAllocation>>>,
>;

#[cfg(feature = "v8")]
pub type TreePropertyKey = __tree_2<
    PropertyKey,
    less<PropertyKey>,
    ZoneAllocator<PropertyKey>,
    ZoneAllocator<__tree_node<PropertyKey, PropertyKey>>,
>;

#[cfg(feature = "v8")]
pub type TreeValueNode = __tree_2<
    Ptr<ValueNode>,
    less<Ptr<ValueNode>>,
    ZoneAllocator<Ptr<ValueNode>>,
    ZoneAllocator<__tree_node<Ptr<ValueNode>, Ptr<ValueNode>>>,
>;

#[cfg(feature = "unittests")]
pub type TreeNodeNodeAllocator_2 =
    __tree<Ptr<regexp_nodes::Node>, less<Ptr<regexp_nodes::Node>>, allocator<Ptr<regexp_nodes::Node>>>;

#[cfg(feature = "torque_base")]
pub type TreeCppInclude = __tree<CppInclude, less<CppInclude>, allocator<CppInclude>>;

#[cfg(feature = "torque_base")]
pub type TreeSourceIdSourceId = __tree<SourceId, less<SourceId>, allocator<SourceId>>;

#[cfg(feature = "torque_base")]
pub type TreeSourcePositionSourcePosition = __tree<SourcePosition, less<SourcePosition>, allocator<SourcePosition>>;

#[cfg(feature = "v8")]
pub type TreeString16 = __tree<String16, less<String16>, allocator<String16>>;

pub type TreeVoid = __tree<Ptr<rt::c_void>, less<Ptr<rt::c_void>>, allocator<Ptr<rt::c_void>>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_deleter<_Tp, _Compare, _Allocator, T> {
    pub __alloc: Ptr<T>,
    pub _of: PhantomData<(_Tp, _Compare, _Allocator)>,
}

impl<_Tp: Copy, _Compare: Copy, _Allocator: Copy, T: Copy> __tree_deleter<_Tp, _Compare, _Allocator, T> {
    #[inline]
    pub unsafe fn new(__alloc: Ptr<T>) -> Self { Self { __alloc, _of: PhantomData } }

    #[inline]
    pub unsafe fn call_5<U: Copy>(&self, __ptr: Ptr<__tree_node_2<_Tp, U>>)
    where
        allocator_traits<T>: Deallocate<T, __tree_node_2<_Tp, U>>,
    {
        if __ptr.is_null() {
            return;
        }
        self.call_5::<U>(__static_fancy_pointer_cast::<_, __tree_node_2<_Tp, U>>(__ptr.__left));
        let right = __ptr.__right;
        <allocator_traits<T> as Deallocate<T, __tree_node_2<_Tp, U>>>::deallocate(self.__alloc, __ptr, 1);
        self.call_5::<U>(__static_fancy_pointer_cast::<_, __tree_node_2<_Tp, U>>(right));
    }

    #[inline]
    pub unsafe fn call<U: Copy>(&self, __ptr: Ptr<__tree_node<_Tp, U>>)
    where
        allocator_traits<T>: Deallocate<T, __tree_node<_Tp, U>>,
    {
        if __ptr.is_null() {
            return;
        }
        self.call::<U>(__static_fancy_pointer_cast::<_, __tree_node<_Tp, U>>(__ptr.__left));
        let right = __ptr.__right;
        <allocator_traits<T> as Deallocate<T, __tree_node<_Tp, U>>>::deallocate(self.__alloc, __ptr, 1);
        self.call::<U>(__static_fancy_pointer_cast::<_, __tree_node<_Tp, U>>(right));
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy, _Compare: Copy, T: Copy>
    __tree_deleter<_Tp, _Compare, ZoneAllocator<T>, ZoneAllocator<__tree_node<_Tp, T>>>
{
    #[inline]
    pub unsafe fn call_2(&self, __ptr: Ptr<__tree_node<_Tp, T>>) {
        if __ptr.is_null() {
            return;
        }
        self.call_2(__static_fancy_pointer_cast::<_, __tree_node<_Tp, T>>(__ptr.__left));
        let right = __ptr.__right;
        self.call_2(__static_fancy_pointer_cast::<_, __tree_node<_Tp, T>>(right));
    }
}

impl<_Tp: Copy, _Compare: Copy> __tree_deleter<_Tp, _Compare, allocator<_Tp>, allocator<__tree_node<_Tp, _Tp>>> {
    #[inline]
    pub unsafe fn call_3(&self, __ptr: Ptr<__tree_node<_Tp, _Tp>>) {
        if __ptr.is_null() {
            return;
        }
        self.call_3(__static_fancy_pointer_cast::<_, __tree_node<_Tp, _Tp>>(__ptr.__left));
        let right = __ptr.__right;
        allocator_traits::deallocate_2(self.__alloc, __ptr, 1);
        self.call_3(__static_fancy_pointer_cast::<_, __tree_node<_Tp, _Tp>>(right));
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy, _Compare: Copy, T: Copy>
    __tree_deleter<_Tp, _Compare, ZoneAllocator<T>, ZoneAllocator<__tree_node_2<_Tp, T>>>
{
    #[inline]
    pub unsafe fn call_2(&self, __ptr: Ptr<__tree_node_2<_Tp, T>>) {
        if __ptr.is_null() {
            return;
        }
        self.call_2(__static_fancy_pointer_cast::<_, __tree_node_2<_Tp, T>>(__ptr.__left));
        let right = __ptr.__right;
        self.call_2(__static_fancy_pointer_cast::<_, __tree_node_2<_Tp, T>>(right));
    }
}

impl<_Tp: Copy, _Compare: Copy, T: Copy> __tree_deleter<_Tp, _Compare, allocator<T>, allocator<__tree_node<_Tp, T>>> {
    #[inline]
    pub unsafe fn call_4(&self, __ptr: Ptr<__tree_node<_Tp, T>>)
    where
        Ptr<T>: DestroyAt<()>,
    {
        if __ptr.is_null() {
            return;
        }
        self.call_4(__static_fancy_pointer_cast::<_, __tree_node<_Tp, T>>(__ptr.__left));
        let right = __ptr.__right;
        allocator_traits::<allocator<__tree_node<_Tp, T>>>::destroy::<T, allocator<__tree_node<_Tp, T>>, ()>(
            *self.__alloc,
            __ptr.__get_value(),
        );
        allocator_traits::<allocator<__tree_node<_Tp, T>>>::deallocate(self.__alloc, __ptr, 1);
        self.call_4(__static_fancy_pointer_cast::<_, __tree_node<_Tp, T>>(right));
    }

    #[inline]
    pub unsafe fn call_2(&self, __ptr: Ptr<__tree_node<_Tp, T>>)
    where
        Ptr<T>: DestroyAt<()>,
    {
        if __ptr.is_null() {
            return;
        }
        self.call_2(__static_fancy_pointer_cast::<_, __tree_node<_Tp, T>>(__ptr.__left));
        let right = __ptr.__right;
        allocator_traits::<allocator<__tree_node<_Tp, T>>>::destroy::<T, allocator<__tree_node<_Tp, T>>, ()>(
            *self.__alloc,
            __ptr.__get_value(),
        );
        allocator_traits::deallocate_2(self.__alloc, __ptr, 1);
        self.call_2(__static_fancy_pointer_cast::<_, __tree_node<_Tp, T>>(right));
    }
}

impl<_Tp: Copy> __tree_deleter<_Tp, less<_Tp>, allocator<_Tp>, allocator<__tree_node_2<_Tp>>> {
    #[inline]
    pub unsafe fn call_2(&self, __ptr: Ptr<__tree_node_2<_Tp>>) {
        if __ptr.is_null() {
            return;
        }
        self.call_2(__static_fancy_pointer_cast::<_, __tree_node_2<_Tp>>(__ptr.__left));
        let right = __ptr.__right;
        allocator_traits::deallocate_2(self.__alloc, __ptr, 1);
        self.call_2(__static_fancy_pointer_cast::<_, __tree_node_2<_Tp>>(right));
    }
}

impl<_Tp: Copy, _Compare: Copy, _Allocator: Copy> __tree<_Tp, _Compare, _Allocator> {
    #[inline]
    pub unsafe fn __end_node_mut(&self) -> Ptr<__tree_end_node> { pointer_traits::pointer_to(self.__end_node.p()) }

    #[inline]
    pub unsafe fn __end_node(&self) -> Ptr<__tree_end_node> { pointer_traits::pointer_to(self.__end_node.p()) }

    #[inline]
    pub unsafe fn __node_alloc_mut<T: Copy>(&self) -> Ptr<T> { self.__begin_node.p().cast() }

    #[inline]
    pub unsafe fn __node_alloc<T: Copy>(&self) -> Ptr<T> { self.__begin_node.p().cast() }

    #[inline]
    pub unsafe fn __alloc<T: Copy, U: Copy>(&self) -> _Allocator
    where
        _Allocator: container_memory::New<T, U>,
    {
        <_Allocator as container_memory::New<T, U>>::new(*self.__node_alloc::<T>())
    }

    #[inline]
    pub unsafe fn size(&self) -> usize { self.__size }

    #[inline]
    pub unsafe fn value_comp_mut(&self) -> Ptr<_Compare> { self.__begin_node.p().cast() }

    #[inline]
    pub unsafe fn value_comp(&self) -> Ptr<_Compare> { self.__begin_node.p().cast() }

    #[inline]
    pub unsafe fn __root<T: Copy>(&self) -> Ptr<T> { __static_fancy_pointer_cast::<_, T>(self.__end_node().__left) }

    #[inline]
    pub unsafe fn __root_ptr(&self) -> Ptr<Ptr<__tree_node_base>> { self.__end_node().__left.p() }

    #[inline]
    pub unsafe fn construct(&self, __comp: _Compare) {
        self.m().__end_node = __tree_end_node::new();
        self.m().__size = 0;
        self.m().__begin_node = self.__end_node_mut();
    }

    #[inline]
    pub unsafe fn destroy_3<T: Copy, U: Copy>(&self)
    where
        allocator_traits<U>: Deallocate<U, __tree_node<_Tp, T>>,
    {
        self.destroy_with_nd_2::<T, U>(self.__root::<__tree_node<_Tp, T>>());
    }

    #[inline]
    pub unsafe fn begin_mut<T: Copy>(&self) -> __tree_iterator<_Tp, Ptr<T>> {
        __tree_iterator::with_void(self.__begin_node)
    }

    #[inline]
    pub unsafe fn begin<T: Copy>(&self) -> __tree_const_iterator<_Tp, Ptr<T>> {
        __tree_const_iterator::with_void(self.__begin_node)
    }

    #[inline]
    pub unsafe fn end_mut<T: Copy>(&self) -> __tree_iterator<_Tp, Ptr<T>> {
        __tree_iterator::with_void(self.__end_node_mut())
    }

    #[inline]
    pub unsafe fn end<T: Copy>(&self) -> __tree_const_iterator<_Tp, Ptr<T>> {
        __tree_const_iterator::with_void(self.__end_node())
    }

    #[inline]
    pub unsafe fn __emplace_unique_6<_Args0: Copy, T: Copy, U: Copy, V: Copy>(
        &self,
        __args: Ptr<T>,
    ) -> pair<__tree_iterator<_Tp, Ptr<__tree_node<_Tp, T>>>, bool>
    where
        unique_ptr_2<__tree_node<_Tp, T>, __tree_node_destructor<V>>: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImpl<
                U,
                T,
                _Tp,
                __tree_node<_Tp, T>,
                T,
                pair<__tree_iterator<_Tp, Ptr<__tree_node<_Tp, T>>>, bool>,
                _Args0,
            >,
        Self: FindEqual<U>
            + ConstructNode<T, unique_ptr_2<__tree_node<_Tp, T>, __tree_node_destructor<V>>, _Args0>
            + FindEqual<T>,
    {
        __try_key_extraction::<U, _Args0, _, _Tp, __tree_node<_Tp, T>, T>(
            move |__key: Ptr<U>, __args2: Ptr<T>| -> pair<__tree_iterator<_Tp, Ptr<__tree_node<_Tp, T>>>, bool> {
                let pair { first: __parent, second: __child } = <Self as FindEqual<U>>::__find_equal(self, __key);
                let mut r = __static_fancy_pointer_cast::<_, __tree_node<_Tp, T>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        unique_ptr_2<__tree_node<_Tp, T>, __tree_node_destructor<V>>,
                        h = <Self as ConstructNode<
                            T,
                            unique_ptr_2<__tree_node<_Tp, T>, __tree_node_destructor<V>>,
                            _Args0,
                        >>::__construct_node(self, *__args2)
                    );
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                pair::with_u1(__tree_iterator::<_Tp, Ptr<__tree_node<_Tp, T>>>::with___tree_node(r), inserted)
            },
            move |__args2: T| -> pair<__tree_iterator<_Tp, Ptr<__tree_node<_Tp, T>>>, bool> {
                rt::scoped!(
                    unique_ptr_2<__tree_node<_Tp, T>, __tree_node_destructor<V>>,
                    h = <Self as ConstructNode<
                        T,
                        unique_ptr_2<__tree_node<_Tp, T>, __tree_node_destructor<V>>,
                        _Args0,
                    >>::__construct_node(self, __args2)
                );
                let pair { first: __parent, second: __child } =
                    <Self as FindEqual<T>>::__find_equal(self, h.arrow().__get_value());
                let mut r = __static_fancy_pointer_cast::<_, __tree_node<_Tp, T>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                pair::with_u1(__tree_iterator::<_Tp, Ptr<__tree_node<_Tp, T>>>::with___tree_node(r), inserted)
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn find_mut<_Key: Copy, T: Copy>(&self, __key: Ptr<_Key>) -> __tree_iterator<_Tp, Ptr<T>>
    where
        Self: FindEqual<_Key>,
    {
        let __match = <Self as FindEqual<_Key>>::__find_equal(self, __key).second;
        if (*__match).is_null() {
            return self.end_mut::<T>();
        }
        __tree_iterator::with___tree_node(__static_fancy_pointer_cast::<_, T>(*__match))
    }

    #[inline]
    pub unsafe fn __lower_bound_unique<_Key: Copy, T: Copy>(
        &self,
        __v: Ptr<_Key>,
    ) -> __tree_iterator<_Tp, Ptr<__tree_node<_Tp, T>>>
    where
        Self: LowerUpperBoundUniqueImplAddressRegion<_Key>,
    {
        __tree_iterator::with_void(
            <Self as LowerUpperBoundUniqueImplAddressRegion<_Key>>::__lower_upper_bound_unique_impl(self, __v),
        )
    }

    #[inline]
    pub unsafe fn __upper_bound_unique_mut<_Key: Copy, T: Copy>(&self, __v: Ptr<_Key>) -> __tree_iterator<_Tp, Ptr<T>>
    where
        Self: LowerUpperBoundUniqueImpl<_Key>,
    {
        __tree_iterator::with_void(<Self as LowerUpperBoundUniqueImpl<_Key>>::__lower_upper_bound_unique_impl(
            self, __v,
        ))
    }

    #[inline]
    pub unsafe fn __upper_bound_unique<_Key: Copy, T: Copy>(&self, __v: Ptr<_Key>) -> __tree_const_iterator<_Tp, Ptr<T>>
    where
        Self: LowerUpperBoundUniqueImpl<_Key>,
    {
        __tree_const_iterator::from___tree_iterator(__tree_iterator::<_Tp, Ptr<T>>::with_void(
            <Self as LowerUpperBoundUniqueImpl<_Key>>::__lower_upper_bound_unique_impl(self, __v),
        ))
    }

    #[inline]
    pub unsafe fn destroy_with_nd_2<T: Copy, U: Copy>(&self, __nd: Ptr<__tree_node<_Tp, T>>)
    where
        allocator_traits<U>: Deallocate<U, __tree_node<_Tp, T>>,
    {
        Ptr::to(&mut __tree_deleter::<_Tp, _Compare, _Allocator, U>::new(self.__begin_node.p().cast())).call::<T>(__nd);
    }

    pub unsafe fn __insert_node_at(
        &self,
        __parent: Ptr<__tree_end_node>,
        __child: Ptr<Ptr<__tree_node_base>>,
        __new_node: Ptr<__tree_node_base>,
    ) {
        __new_node.m().__left = Ptr::null();
        __new_node.m().__right = Ptr::null();
        __new_node.m().__parent = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child.m() = __new_node;
        if !self.__begin_node.__left.is_null() {
            self.m().__begin_node = __static_fancy_pointer_cast::<_, __tree_end_node>(self.__begin_node.__left);
        }
        __tree_balance_after_insert(self.__end_node_mut().__left, *__child);
        self.m().__size = self.__size.wrapping_add(1);
    }

    pub unsafe fn __construct_node<_Args0: Copy, T: Copy, U: Copy, V: Copy>(
        &self,
        __args: T,
    ) -> unique_ptr_2<U, __tree_node_destructor<V>>
    where
        unique_ptr_2<U, __tree_node_destructor<V>>: rt::Destroy,
        allocator_traits<V>: Allocate<V, U>,
        Ptr<U>: ConstructAtCopyAssignable<V, T, V, _Args0>,
    {
        let na = self.__node_alloc_mut::<V>();
        let mut h = <unique_ptr_2<U, __tree_node_destructor<V>>>::with_ptr_move(
            <allocator_traits<V> as Allocate<V, U>>::allocate(na, 1),
            __tree_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        __construct_at_with_2_args::<_, _, _, V, _Args0>(h.deref(), *na, __args);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __remove_node_pointer<T: Copy>(&self, __ptr: Ptr<T>) -> __tree_iterator<_Tp, Ptr<T>> {
        let r = __tree_iterator::<_Tp, Ptr<T>>::with___tree_node(__ptr);
        r.inc();
        if self.__begin_node == __ptr.cast() {
            self.m().__begin_node = r.__ptr;
        }
        self.m().__size = self.__size.wrapping_sub(1);
        __tree_remove(self.__end_node_mut().__left, __static_fancy_pointer_cast::<_, __tree_node_base>(__ptr));
        r
    }

    pub unsafe fn erase<T: Copy, U: Copy>(
        &self,
        __p: __tree_const_iterator<_Tp, Ptr<T>>,
    ) -> __tree_iterator<_Tp, Ptr<T>>
    where
        allocator_traits<U>: Deallocate<U, T>,
    {
        let np = __p.__get_np();
        let r = self.__remove_node_pointer(np);
        let na = self.__node_alloc_mut::<U>();
        <allocator_traits<U> as Deallocate<U, T>>::deallocate(na, np, 1);
        r
    }

    pub unsafe fn erase_with___tree_const_iterator<T: Copy, U: Copy>(
        &self,
        mut __f: __tree_const_iterator<_Tp, Ptr<__tree_node<_Tp, T>>>,
        __l: __tree_const_iterator<_Tp, Ptr<__tree_node<_Tp, T>>>,
    ) -> __tree_iterator<_Tp, Ptr<__tree_node<_Tp, T>>>
    where
        allocator_traits<U>: Deallocate<U, __tree_node<_Tp, T>>,
    {
        while ne_tree_const_iterator(__f, __l) {
            __f = __tree_const_iterator::from___tree_iterator(self.erase::<_, U>(__f));
        }
        __tree_iterator::with_void(__l.__ptr)
    }

    pub unsafe fn __erase_unique<_Key: Copy, T: Copy, U: Copy>(&self, __k: Ptr<_Key>) -> usize
    where
        Self: FindEqual<_Key>,
        allocator_traits<U>: Deallocate<U, T>,
    {
        let i = self.find_mut::<_Key, T>(__k);
        if eq(i, self.end_mut::<T>()) {
            return 0;
        }
        self.erase::<_, U>(__tree_const_iterator::from___tree_iterator(i));
        1
    }
}

impl<_Tp: Copy, _Compare: Copy, _Allocator: Copy, T: Copy> __tree_2<_Tp, _Compare, _Allocator, T> {
    #[inline]
    pub unsafe fn __end_node_mut(&self) -> Ptr<__tree_end_node> { pointer_traits::pointer_to(self.__end_node.p()) }

    #[inline]
    pub unsafe fn __end_node(&self) -> Ptr<__tree_end_node> { pointer_traits::pointer_to(self.__end_node.p()) }

    #[inline]
    pub unsafe fn __node_alloc_mut(&self) -> Ptr<T> { self.__node_alloc.p() }

    #[inline]
    pub unsafe fn __root<U: Copy>(&self) -> Ptr<U> { __static_fancy_pointer_cast::<_, U>(self.__end_node().__left) }

    #[inline]
    pub unsafe fn __root_ptr(&self) -> Ptr<Ptr<__tree_node_base>> { self.__end_node().__left.p() }

    #[inline]
    pub unsafe fn destroy<U: Copy>(&self)
    where
        Self: Destroy<U>,
    {
        <Self as Destroy<U>>::destroy(self, self.__root::<U>());
    }

    #[inline]
    pub unsafe fn begin_mut<U: Copy>(&self) -> __tree_iterator<_Tp, Ptr<U>> {
        __tree_iterator::with_void(self.__begin_node)
    }

    #[inline]
    pub unsafe fn end_mut<U: Copy>(&self) -> __tree_iterator<_Tp, Ptr<U>> {
        __tree_iterator::with_void(self.__end_node_mut())
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __emplace_unique_7<_Args0: Copy, U: Copy, V: Copy>(
        &self,
        __args: Ptr<U>,
    ) -> pair<__tree_iterator<_Tp, Ptr<__tree_node_2<_Tp, U>>>, bool>
    where
        unique_ptr_2<__tree_node_2<_Tp, U>, __tree_node_destructor<T>>: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImpl<
                V,
                U,
                _Tp,
                __tree_node_2<_Tp, U>,
                Ptr<U>,
                pair<__tree_iterator<_Tp, Ptr<__tree_node_2<_Tp, U>>>, bool>,
                _Args0,
            >,
        Self: FindEqualAstRawString<V> + FindEqualAstRawString<U>,
        allocator_traits<T>: Allocate<T, __tree_node_2<_Tp, U>>,
        Ptr<U>: ConstructAtChunkSourceChunk<U, _Args0, 0, 0, false>,
    {
        __try_key_extraction::<V, _Args0, _, _Tp, __tree_node_2<_Tp, U>, Ptr<U>>(
            move |__key: Ptr<V>, __args2: Ptr<U>| -> pair<__tree_iterator<_Tp, Ptr<__tree_node_2<_Tp, U>>>, bool> {
                let pair { first: __parent, second: __child } =
                    <Self as FindEqualAstRawString<V>>::__find_equal(self, __key);
                let mut r = __static_fancy_pointer_cast::<_, __tree_node_2<_Tp, U>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        unique_ptr_2<__tree_node_2<_Tp, U>, __tree_node_destructor<T>>,
                        h = self.__construct_node::<_Args0, U, __tree_node_2<_Tp, U>>(__args2)
                    );
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                pair::with_u1(__tree_iterator::<_Tp, Ptr<__tree_node_2<_Tp, U>>>::with___tree_node(r), inserted)
            },
            move |__args2: Ptr<U>| -> pair<__tree_iterator<_Tp, Ptr<__tree_node_2<_Tp, U>>>, bool> {
                rt::scoped!(
                    unique_ptr_2<__tree_node_2<_Tp, U>, __tree_node_destructor<T>>,
                    h = self.__construct_node::<_Args0, U, __tree_node_2<_Tp, U>>(__args2)
                );
                let pair { first: __parent, second: __child } =
                    <Self as FindEqualAstRawString<U>>::__find_equal(self, h.arrow().__get_value());
                let mut r = __static_fancy_pointer_cast::<_, __tree_node_2<_Tp, U>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                pair::with_u1(__tree_iterator::<_Tp, Ptr<__tree_node_2<_Tp, U>>>::with___tree_node(r), inserted)
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn destroy_with_nd<U: Copy>(&self, __nd: Ptr<U>)
    where
        __tree_deleter<_Tp, _Compare, _Allocator, T>: CallWrapperTypeInfo<U>,
    {
        <__tree_deleter<_Tp, _Compare, _Allocator, T> as CallWrapperTypeInfo<U>>::call(
            &Ptr::to(&mut __tree_deleter::<_Tp, _Compare, _Allocator, T>::new(self.__node_alloc.p())),
            __nd,
        );
    }

    pub unsafe fn __insert_node_at(
        &self,
        __parent: Ptr<__tree_end_node>,
        __child: Ptr<Ptr<__tree_node_base>>,
        __new_node: Ptr<__tree_node_base>,
    ) {
        __new_node.m().__left = Ptr::null();
        __new_node.m().__right = Ptr::null();
        __new_node.m().__parent = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child.m() = __new_node;
        if !self.__begin_node.__left.is_null() {
            self.m().__begin_node = __static_fancy_pointer_cast::<_, __tree_end_node>(self.__begin_node.__left);
        }
        __tree_balance_after_insert(self.__end_node_mut().__left, *__child);
        self.m().__size = self.__size.wrapping_add(1);
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node<_Args0: Copy, U: Copy, V: Copy>(
        &self,
        __args: Ptr<U>,
    ) -> unique_ptr_2<V, __tree_node_destructor<T>>
    where
        unique_ptr_2<V, __tree_node_destructor<T>>: rt::Destroy,
        allocator_traits<T>: Allocate<T, V>,
        Ptr<V>: ConstructAtCopyAssignable<Ptr<T>, U, T, _Args0>,
    {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<V, __tree_node_destructor<T>>>::with_ptr_move(
            <allocator_traits<T> as Allocate<T, V>>::allocate(na, 1),
            __tree_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        __construct_at_with_2_args::<_, _, _, T, _Args0>(h.deref(), na, *__args);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy, _Compare: Copy, T: Copy> __tree_2<_Tp, _Compare, ZoneAllocator<T>, ZoneAllocator<__tree_node<_Tp, T>>> {
    #[inline]
    pub unsafe fn __node_alloc(&self) -> Ptr<ZoneAllocator<__tree_node<_Tp, T>>> { self.__node_alloc.p() }

    #[inline]
    pub unsafe fn __emplace_unique_5<_Args0: Copy, U: Copy, V: Copy>(
        &self,
        __args: Ptr<U>,
    ) -> pair<__tree_iterator<_Tp, Ptr<__tree_node<_Tp, T>>>, bool>
    where
        unique_ptr_2<__tree_node<_Tp, T>, __tree_node_destructor<ZoneAllocator<__tree_node<_Tp, T>>>>: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImpl<
                V,
                U,
                _Tp,
                __tree_node<_Tp, T>,
                Ptr<U>,
                pair<__tree_iterator<_Tp, Ptr<__tree_node<_Tp, T>>>, bool>,
                _Args0,
            >,
        Self: FindEqualAstRawString<V>
            + ConstructNodeAstModuleRequest<U, __tree_node<_Tp, T>, ZoneAllocator<__tree_node<_Tp, T>>, _Args0>
            + FindEqualAstRawString<T>,
    {
        __try_key_extraction::<V, _Args0, _, _Tp, __tree_node<_Tp, T>, Ptr<U>>(
            move |__key: Ptr<V>, __args2: Ptr<U>| -> pair<__tree_iterator<_Tp, Ptr<__tree_node<_Tp, T>>>, bool> {
                let pair { first: __parent, second: __child } =
                    <Self as FindEqualAstRawString<V>>::__find_equal(self, __key);
                let mut r = __static_fancy_pointer_cast::<_, __tree_node<_Tp, T>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        unique_ptr_2<__tree_node<_Tp, T>, __tree_node_destructor<ZoneAllocator<__tree_node<_Tp, T>>>>,
                        h = <Self as ConstructNodeAstModuleRequest<
                            U,
                            __tree_node<_Tp, T>,
                            ZoneAllocator<__tree_node<_Tp, T>>,
                            _Args0,
                        >>::__construct_node(self, __args2)
                    );
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                pair::with_u1(__tree_iterator::<_Tp, Ptr<__tree_node<_Tp, T>>>::with___tree_node(r), inserted)
            },
            move |__args2: Ptr<U>| -> pair<__tree_iterator<_Tp, Ptr<__tree_node<_Tp, T>>>, bool> {
                rt::scoped!(
                    unique_ptr_2<__tree_node<_Tp, T>, __tree_node_destructor<ZoneAllocator<__tree_node<_Tp, T>>>>,
                    h = <Self as ConstructNodeAstModuleRequest<
                        U,
                        __tree_node<_Tp, T>,
                        ZoneAllocator<__tree_node<_Tp, T>>,
                        _Args0,
                    >>::__construct_node(self, __args2)
                );
                let pair { first: __parent, second: __child } =
                    <Self as FindEqualAstRawString<T>>::__find_equal(self, h.arrow().__get_value());
                let mut r = __static_fancy_pointer_cast::<_, __tree_node<_Tp, T>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                pair::with_u1(__tree_iterator::<_Tp, Ptr<__tree_node<_Tp, T>>>::with___tree_node(r), inserted)
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_6<_Args0: Copy, U: Copy>(
        &self,
        __args: Ptr<T>,
    ) -> pair<__tree_iterator<_Tp, Ptr<__tree_node<_Tp, T>>>, bool>
    where
        unique_ptr_2<__tree_node<_Tp, T>, __tree_node_destructor<ZoneAllocator<__tree_node<_Tp, T>>>>: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImpl<
                U,
                T,
                _Tp,
                __tree_node<_Tp, T>,
                Ptr<T>,
                pair<__tree_iterator<_Tp, Ptr<__tree_node<_Tp, T>>>, bool>,
                _Args0,
            >,
        Self: FindEqualAstRawString<U> + FindEqualAstRawString<T>,
        Ptr<T>: ConstructAtChunkSourceChunk<Ptr<T>, _Args0, 0, 0, false>,
    {
        __try_key_extraction::<U, _Args0, _, _Tp, __tree_node<_Tp, T>, Ptr<T>>(
            move |__key: Ptr<U>, __args2: Ptr<T>| -> pair<__tree_iterator<_Tp, Ptr<__tree_node<_Tp, T>>>, bool> {
                let pair { first: __parent, second: __child } =
                    <Self as FindEqualAstRawString<U>>::__find_equal(self, __key);
                let mut r = __static_fancy_pointer_cast::<_, __tree_node<_Tp, T>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        unique_ptr_2<__tree_node<_Tp, T>, __tree_node_destructor<ZoneAllocator<__tree_node<_Tp, T>>>>,
                        h = self.__construct_node_5::<_Args0>(__args2)
                    );
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                pair::with_u1(__tree_iterator::<_Tp, Ptr<__tree_node<_Tp, T>>>::with___tree_node(r), inserted)
            },
            move |__args2: Ptr<T>| -> pair<__tree_iterator<_Tp, Ptr<__tree_node<_Tp, T>>>, bool> {
                rt::scoped!(
                    unique_ptr_2<__tree_node<_Tp, T>, __tree_node_destructor<ZoneAllocator<__tree_node<_Tp, T>>>>,
                    h = self.__construct_node_5::<_Args0>(__args2)
                );
                let pair { first: __parent, second: __child } =
                    <Self as FindEqualAstRawString<T>>::__find_equal(self, h.arrow().__get_value());
                let mut r = __static_fancy_pointer_cast::<_, __tree_node<_Tp, T>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                pair::with_u1(__tree_iterator::<_Tp, Ptr<__tree_node<_Tp, T>>>::with___tree_node(r), inserted)
            },
            __args,
        )
    }

    /// This copy construction will always produce a correct red-black-tree assuming the incoming tree is correct, since we
    /// copy the exact structure 1:1. Since this is for copy construction _only_ we know that we get a correct tree. If we
    /// didn't get a correct tree, the invariants of __tree are broken and we have a much bigger problem than an improperly
    /// balanced tree.
    #[inline]
    pub unsafe fn __construct_from_tree(
        &self,
        __src: Ptr<__tree_node<_Tp, T>>,
        __construct: impl Fn(
            Ptr<T>,
        ) -> unique_ptr_2<
            __tree_node<_Tp, T>,
            __tree_node_destructor<ZoneAllocator<__tree_node<_Tp, T>>>,
        > + Copy,
    ) -> Ptr<__tree_node<_Tp, T>>
    where
        unique_ptr_2<__tree_node<_Tp, T>, __tree_node_destructor<ZoneAllocator<__tree_node<_Tp, T>>>>: rt::Destroy,
        unique_ptr_2<
            __tree_node<_Tp, T>,
            __tree_deleter<_Tp, _Compare, ZoneAllocator<T>, ZoneAllocator<__tree_node<_Tp, T>>>,
        >: rt::Destroy,
    {
        if __src.is_null() {
            return Ptr::null();
        }
        rt::scoped!(
            unique_ptr_2<__tree_node<_Tp, T>, __tree_node_destructor<ZoneAllocator<__tree_node<_Tp, T>>>>,
            new_node = __construct(__src.__get_value())
        );
        rt::scoped!(
            unique_ptr_2<
                __tree_node<_Tp, T>,
                __tree_deleter<_Tp, _Compare, ZoneAllocator<T>, ZoneAllocator<__tree_node<_Tp, T>>>,
            >,
            left = <unique_ptr_2<
                __tree_node<_Tp, T>,
                __tree_deleter<_Tp, _Compare, ZoneAllocator<T>, ZoneAllocator<__tree_node<_Tp, T>>>,
            >>::with_ptr_move(
                self.__construct_from_tree(
                    __static_fancy_pointer_cast::<_, __tree_node<_Tp, T>>(__src.__left),
                    __construct
                ),
                __tree_deleter::<_Tp, _Compare, ZoneAllocator<T>, ZoneAllocator<__tree_node<_Tp, T>>>::new(
                    self.__node_alloc.p()
                )
            )
        );
        let right = self
            .__construct_from_tree(__static_fancy_pointer_cast::<_, __tree_node<_Tp, T>>(__src.__right), __construct);
        let new_node_ptr = new_node.release();
        new_node_ptr.m().__is_black = __src.__is_black;
        new_node_ptr.m().__left = __static_fancy_pointer_cast::<_, __tree_node_base>(left.release());
        new_node_ptr.m().__right = __static_fancy_pointer_cast::<_, __tree_node_base>(right);
        if !new_node_ptr.__left.is_null() {
            new_node_ptr.__left.m().__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        if !new_node_ptr.__right.is_null() {
            new_node_ptr.__right.m().__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        new_node_ptr
    }

    pub unsafe fn construct_copy(&self, __t: Ptr<Self>)
    where
        Self: CopyConstructTree<__tree_node<_Tp, T>>,
    {
        self.m().__begin_node = self.__end_node_mut();
        self.m().__end_node = __tree_end_node::new();
        self.m().__node_alloc = allocator_traits::select_on_container_copy_construction(*__t.__node_alloc());
        self.m().__size = 0;
        _ = *__t.value_comp();
        if __t.size() == 0 {
            return;
        }
        *self.__root_ptr().m() = __static_fancy_pointer_cast::<_, __tree_node_base>(<Self as CopyConstructTree<
            __tree_node<_Tp, T>,
        >>::__copy_construct_tree(
            self,
            __t.__root::<__tree_node<_Tp, T>>(),
        ));
        self.__root::<__tree_node<_Tp, T>>().m().__parent = self.__end_node_mut();
        self.m().__begin_node =
            __static_fancy_pointer_cast::<_, __tree_end_node>(__tree_min(self.__end_node_mut().__left));
        self.m().__size = __t.size();
    }

    pub unsafe fn __construct_node_5<_Args0: Copy>(
        &self,
        __args: Ptr<T>,
    ) -> unique_ptr_2<__tree_node<_Tp, T>, __tree_node_destructor<ZoneAllocator<__tree_node<_Tp, T>>>>
    where
        unique_ptr_2<__tree_node<_Tp, T>, __tree_node_destructor<ZoneAllocator<__tree_node<_Tp, T>>>>: rt::Destroy,
        Ptr<T>: ConstructAtChunkSourceChunk<Ptr<T>, _Args0, 0, 0, false>,
    {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<__tree_node<_Tp, T>, __tree_node_destructor<ZoneAllocator<__tree_node<_Tp, T>>>>>::with_ptr_move(allocator_traits::<ZoneAllocator<__tree_node<_Tp, T>>>::allocate(na, 1), __tree_node_destructor::new(na, false));
        let _h = rt::guard(h.p());
        __construct_at_with_2_args::<_, _, _, ZoneAllocator<__tree_node<_Tp, T>>, _Args0>(h.deref(), na, __args);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy, _Compare: Copy, T: Copy, U: Copy> __tree_2<_Tp, _Compare, ZoneAllocator<T>, ZoneAllocator<U>> {
    #[inline]
    pub unsafe fn size(&self) -> usize { self.__size }

    #[inline]
    pub unsafe fn value_comp_mut(&self) -> Ptr<_Compare> { self.__begin_node.p().cast() }

    #[inline]
    pub unsafe fn value_comp(&self) -> Ptr<_Compare> { self.__begin_node.p().cast() }

    #[inline]
    pub unsafe fn construct_with_value(&self, __comp: _Compare, __a: ZoneAllocator<T>) {
        self.m().__begin_node = Ptr::null();
        self.m().__end_node = __tree_end_node::new();
        self.m().__node_alloc = ZoneAllocator::<U>::from_other(__a);
        self.m().__size = 0;
        self.m().__begin_node = self.__end_node_mut();
    }

    #[inline]
    pub unsafe fn begin(&self) -> __tree_const_iterator<_Tp, Ptr<U>> {
        __tree_const_iterator::with_void(self.__begin_node)
    }

    #[inline]
    pub unsafe fn end(&self) -> __tree_const_iterator<_Tp, Ptr<U>> {
        __tree_const_iterator::with_void(self.__end_node())
    }

    #[inline]
    pub unsafe fn find_mut<_Key: Copy>(&self, __key: Ptr<_Key>) -> __tree_iterator<_Tp, Ptr<U>>
    where
        Self: FindEqualAstRawString<_Key>,
    {
        let __match = <Self as FindEqualAstRawString<_Key>>::__find_equal(self, __key).second;
        if (*__match).is_null() {
            return self.end_mut::<U>();
        }
        __tree_iterator::with___tree_node(__static_fancy_pointer_cast::<_, U>(*__match))
    }

    #[inline]
    pub unsafe fn find<_Key: Copy>(&self, __key: Ptr<_Key>) -> __tree_const_iterator<_Tp, Ptr<U>>
    where
        Self: FindEqualAstRawString<_Key>,
    {
        let __match = self.__find_equal::<_Key>(__key).second;
        if (*__match).is_null() {
            return self.end();
        }
        __tree_const_iterator::with___tree_node(__static_fancy_pointer_cast::<_, U>(*__match))
    }

    #[inline]
    pub unsafe fn __find_equal<_Key: Copy>(
        &self,
        __v: Ptr<_Key>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>>
    where
        Self: FindEqualAstRawString<_Key>,
    {
        <Self as FindEqualAstRawString<_Key>>::__find_equal(self, __v)
    }

    #[inline]
    pub unsafe fn __copy_construct_tree(&self, __src: Ptr<U>) -> Ptr<U>
    where
        unique_ptr_2<U, __tree_node_destructor<ZoneAllocator<U>>>: rt::Destroy,
        Self: ConstructFromTreeBlock<U, T>,
        Ptr<U>: ConstructAtCopyAssignable<Ptr<ZoneAllocator<U>>, T, ZoneAllocator<U>, Ptr<T>>,
    {
        <Self as ConstructFromTreeBlock<U, T>>::__construct_from_tree(self, __src, move |__val: Ptr<T>| {
            self.__construct_node::<Ptr<T>, T, U>(__val)
        })
    }

    pub unsafe fn __remove_node_pointer(&self, __ptr: Ptr<U>) -> __tree_iterator<_Tp, Ptr<U>> {
        let r = __tree_iterator::<_Tp, Ptr<U>>::with___tree_node(__ptr);
        r.inc();
        if self.__begin_node == __ptr.cast() {
            self.m().__begin_node = r.__ptr;
        }
        self.m().__size = self.__size.wrapping_sub(1);
        __tree_remove(self.__end_node_mut().__left, __static_fancy_pointer_cast::<_, __tree_node_base>(__ptr));
        r
    }

    pub unsafe fn erase(&self, __p: __tree_const_iterator<_Tp, Ptr<U>>) -> __tree_iterator<_Tp, Ptr<U>> {
        let np = __p.__get_np();
        let r = self.__remove_node_pointer(np);
        r
    }

    pub unsafe fn __erase_unique<_Key: Copy>(&self, __k: Ptr<_Key>) -> usize
    where
        Self: FindEqualAstRawString<_Key>,
    {
        let i = self.find_mut::<_Key>(__k);
        if eq(i, self.end_mut::<U>()) {
            return 0;
        }
        self.erase(__tree_const_iterator::from___tree_iterator(i));
        1
    }
}

impl<_Allocator: Copy, T: Copy> __tree_2<i32, less<i32>, _Allocator, T> {
    #[inline]
    pub unsafe fn construct(&self, __a: _Allocator)
    where
        T: container_memory::New<_Allocator, i32>,
    {
        self.m().__begin_node = Ptr::null();
        self.m().__end_node = __tree_end_node::new();
        self.m().__node_alloc = <T as container_memory::New<_Allocator, i32>>::new(__a);
        self.m().__size = 0;
        self.m().__begin_node = self.__end_node_mut();
    }
}

impl<_Tp: Copy, _Compare: Copy, T: Copy> __tree<_Tp, _Compare, allocator<T>> {
    #[inline]
    pub unsafe fn assign_move<U: Copy>(&self, __t: Ptr<Self>) -> Ptr<Self>
    where
        Self: MoveAssign<U>,
    {
        <Self as MoveAssign<U>>::__move_assign(self, __t, rt::zeroed!(false_type));
        self.p()
    }

    #[inline]
    pub unsafe fn destroy_2<U: Copy>(&self)
    where
        __tree_deleter<_Tp, _Compare, allocator<T>, allocator<U>>: CallWrapperTypeInfo<U>,
    {
        self.destroy_with_nd::<U>(self.__root::<U>());
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        Ptr<T>: DestroyAt<()>,
    {
        self.destroy_with_nd_3(self.__root::<__tree_node<_Tp, T>>());
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __emplace_unique_5<_Args0: Copy, U: Copy>(
        &self,
        __args: Ptr<T>,
    ) -> pair<__tree_iterator<_Tp, Ptr<__tree_node_2<_Tp, T>>>, bool>
    where
        unique_ptr_2<__tree_node_2<_Tp, T>, __tree_node_destructor<allocator<__tree_node_2<_Tp, T>>>>: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImpl<
                U,
                T,
                _Tp,
                __tree_node_2<_Tp, T>,
                T,
                pair<__tree_iterator<_Tp, Ptr<__tree_node_2<_Tp, T>>>, bool>,
                _Args0,
            >,
        Self: FindEqual<U>
            + ConstructNode<
                T,
                unique_ptr_2<__tree_node_2<_Tp, T>, __tree_node_destructor<allocator<__tree_node_2<_Tp, T>>>>,
                _Args0,
            > + FindEqual<T>,
    {
        __try_key_extraction::<U, _Args0, _, _Tp, __tree_node_2<_Tp, T>, T>(
            move |__key: Ptr<U>, __args2: Ptr<T>| -> pair<__tree_iterator<_Tp, Ptr<__tree_node_2<_Tp, T>>>, bool> {
                let pair { first: __parent, second: __child } = <Self as FindEqual<U>>::__find_equal(self, __key);
                let mut r = __static_fancy_pointer_cast::<_, __tree_node_2<_Tp, T>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        unique_ptr_2<__tree_node_2<_Tp, T>, __tree_node_destructor<allocator<__tree_node_2<_Tp, T>>>>,
                        h = <Self as ConstructNode<
                            T,
                            unique_ptr_2<
                                __tree_node_2<_Tp, T>,
                                __tree_node_destructor<allocator<__tree_node_2<_Tp, T>>>,
                            >,
                            _Args0,
                        >>::__construct_node(self, *__args2)
                    );
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                pair::with_u1(__tree_iterator::<_Tp, Ptr<__tree_node_2<_Tp, T>>>::with___tree_node(r), inserted)
            },
            move |__args2: T| -> pair<__tree_iterator<_Tp, Ptr<__tree_node_2<_Tp, T>>>, bool> {
                rt::scoped!(
                    unique_ptr_2<__tree_node_2<_Tp, T>, __tree_node_destructor<allocator<__tree_node_2<_Tp, T>>>>,
                    h = <Self as ConstructNode<
                        T,
                        unique_ptr_2<__tree_node_2<_Tp, T>, __tree_node_destructor<allocator<__tree_node_2<_Tp, T>>>>,
                        _Args0,
                    >>::__construct_node(self, __args2)
                );
                let pair { first: __parent, second: __child } =
                    <Self as FindEqual<T>>::__find_equal(self, h.arrow().__get_value());
                let mut r = __static_fancy_pointer_cast::<_, __tree_node_2<_Tp, T>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                pair::with_u1(__tree_iterator::<_Tp, Ptr<__tree_node_2<_Tp, T>>>::with___tree_node(r), inserted)
            },
            __args,
        )
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __emplace_unique<_Args0: Copy, U: Copy>(
        &self,
        __args: Ptr<T>,
    ) -> pair<__tree_iterator<_Tp, Ptr<__tree_node<_Tp, T>>>, bool>
    where
        unique_ptr_2<__tree_node<_Tp, T>, __tree_node_destructor<allocator<__tree_node<_Tp, T>>>>: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImpl<
                U,
                T,
                _Tp,
                __tree_node<_Tp, T>,
                Ptr<T>,
                pair<__tree_iterator<_Tp, Ptr<__tree_node<_Tp, T>>>, bool>,
                _Args0,
            >,
        Self: FindEqual<U>
            + ConstructNode<
                Ptr<T>,
                unique_ptr_2<__tree_node<_Tp, T>, __tree_node_destructor<allocator<__tree_node<_Tp, T>>>>,
                _Args0,
            > + FindEqual<T>,
    {
        __try_key_extraction::<U, _Args0, _, _Tp, __tree_node<_Tp, T>, Ptr<T>>(
            move |__key: Ptr<U>, __args2: Ptr<T>| -> pair<__tree_iterator<_Tp, Ptr<__tree_node<_Tp, T>>>, bool> {
                let pair { first: __parent, second: __child } = <Self as FindEqual<U>>::__find_equal(self, __key);
                let mut r = __static_fancy_pointer_cast::<_, __tree_node<_Tp, T>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        unique_ptr_2<__tree_node<_Tp, T>, __tree_node_destructor<allocator<__tree_node<_Tp, T>>>>,
                        h = <Self as ConstructNode<
                            Ptr<T>,
                            unique_ptr_2<__tree_node<_Tp, T>, __tree_node_destructor<allocator<__tree_node<_Tp, T>>>>,
                            _Args0,
                        >>::__construct_node(self, __args2)
                    );
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                pair::with_u1(__tree_iterator::<_Tp, Ptr<__tree_node<_Tp, T>>>::with___tree_node(r), inserted)
            },
            move |__args2: Ptr<T>| -> pair<__tree_iterator<_Tp, Ptr<__tree_node<_Tp, T>>>, bool> {
                rt::scoped!(
                    unique_ptr_2<__tree_node<_Tp, T>, __tree_node_destructor<allocator<__tree_node<_Tp, T>>>>,
                    h = <Self as ConstructNode<
                        Ptr<T>,
                        unique_ptr_2<__tree_node<_Tp, T>, __tree_node_destructor<allocator<__tree_node<_Tp, T>>>>,
                        _Args0,
                    >>::__construct_node(self, __args2)
                );
                let pair { first: __parent, second: __child } =
                    <Self as FindEqual<T>>::__find_equal(self, h.arrow().__get_value());
                let mut r = __static_fancy_pointer_cast::<_, __tree_node<_Tp, T>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                pair::with_u1(__tree_iterator::<_Tp, Ptr<__tree_node<_Tp, T>>>::with___tree_node(r), inserted)
            },
            __args,
        )
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __emplace_hint_unique_tree_const_iterator<_Args0: Copy, U: Copy>(
        &self,
        __p: __tree_const_iterator<_Tp, Ptr<__tree_node<_Tp, T>>>,
        __args: Ptr<T>,
    ) -> pair<__tree_iterator<_Tp, Ptr<__tree_node<_Tp, T>>>, bool>
    where
        unique_ptr_2<__tree_node<_Tp, T>, __tree_node_destructor<allocator<__tree_node<_Tp, T>>>>: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImpl<
                U,
                T,
                _Tp,
                __tree_node<_Tp, T>,
                Ptr<T>,
                pair<__tree_iterator<_Tp, Ptr<__tree_node<_Tp, T>>>, bool>,
                _Args0,
            >,
        Self: FindEqualWithHint<_Tp, T, U> + FindEqualWithHint<_Tp, T, T>,
        Ptr<T>: ConstructAtChunkSourceChunk<Ptr<T>, _Args0, 0, 0, false>,
    {
        __try_key_extraction::<U, _Args0, _, _Tp, __tree_node<_Tp, T>, Ptr<T>>(
            move |__key: Ptr<U>, __args2: Ptr<T>| -> pair<__tree_iterator<_Tp, Ptr<__tree_node<_Tp, T>>>, bool> {
                let mut dummy = Ptr::<__tree_node_base>::null();
                let pair { first: __parent, second: __child } =
                    <Self as FindEqualWithHint<_Tp, T, U>>::__find_equal(self, __p, dummy.p(), __key);
                let mut r = __static_fancy_pointer_cast::<_, __tree_node<_Tp, T>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        unique_ptr_2<__tree_node<_Tp, T>, __tree_node_destructor<allocator<__tree_node<_Tp, T>>>>,
                        h = self.__construct_node::<_Args0, _, __tree_node<_Tp, T>, allocator<__tree_node<_Tp, T>>>(
                            __args2
                        )
                    );
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                pair::with_u1(__tree_iterator::<_Tp, Ptr<__tree_node<_Tp, T>>>::with___tree_node(r), inserted)
            },
            move |__args2: Ptr<T>| -> pair<__tree_iterator<_Tp, Ptr<__tree_node<_Tp, T>>>, bool> {
                rt::scoped!(
                    unique_ptr_2<__tree_node<_Tp, T>, __tree_node_destructor<allocator<__tree_node<_Tp, T>>>>,
                    h = self
                        .__construct_node::<_Args0, _, __tree_node<_Tp, T>, allocator<__tree_node<_Tp, T>>>(__args2)
                );
                let mut dummy = Ptr::<__tree_node_base>::null();
                let pair { first: __parent, second: __child } =
                    <Self as FindEqualWithHint<_Tp, T, T>>::__find_equal(self, __p, dummy.p(), h.arrow().__get_value());
                let mut r = __static_fancy_pointer_cast::<_, __tree_node<_Tp, T>>(*__child);
                if (*__child).is_null() {
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                }
                pair::with_u1(
                    __tree_iterator::<_Tp, Ptr<__tree_node<_Tp, T>>>::with___tree_node(r),
                    (*__child).is_null(),
                )
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn find<_Key: Copy, U: Copy>(&self, __key: Ptr<_Key>) -> __tree_const_iterator<_Tp, Ptr<U>>
    where
        Self: FindEqual<_Key>,
    {
        let __match = self.__find_equal::<_Key>(__key).second;
        if (*__match).is_null() {
            return self.end::<U>();
        }
        __tree_const_iterator::with___tree_node(__static_fancy_pointer_cast::<_, U>(*__match))
    }

    #[inline]
    pub unsafe fn __find_equal<_Key: Copy>(
        &self,
        __v: Ptr<_Key>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>>
    where
        Self: FindEqual<_Key>,
    {
        <Self as FindEqual<_Key>>::__find_equal(self, __v)
    }

    #[inline]
    pub unsafe fn destroy_with_nd<U: Copy>(&self, __nd: Ptr<U>)
    where
        __tree_deleter<_Tp, _Compare, allocator<T>, allocator<U>>: CallWrapperTypeInfo<U>,
    {
        <__tree_deleter<_Tp, _Compare, allocator<T>, allocator<U>> as CallWrapperTypeInfo<U>>::call(
            &Ptr::to(&mut __tree_deleter::<_Tp, _Compare, allocator<T>, allocator<U>>::new(
                self.__begin_node.p().cast(),
            )),
            __nd,
        );
    }

    #[inline]
    pub unsafe fn destroy_with_nd_3(&self, __nd: Ptr<__tree_node<_Tp, T>>)
    where
        Ptr<T>: DestroyAt<()>,
    {
        Ptr::to(&mut __tree_deleter::<_Tp, _Compare, allocator<T>, allocator<__tree_node<_Tp, T>>>::new(
            self.__begin_node.p().cast(),
        ))
        .call_2(__nd);
    }

    #[inline]
    pub unsafe fn __move_assign_alloc(&self, __t: Ptr<Self>) {
        self.__move_assign_alloc_with_true_type(__t, rt::zeroed!(false_type));
    }

    #[inline]
    pub unsafe fn __move_assign_alloc_with_true_type(&self, __t: Ptr<Self>, p2: false_type) {}

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __construct_from_tree(
        &self,
        __src: Ptr<__tree_node<_Tp, T>>,
        __construct: impl Fn(
            Ptr<T>,
        )
            -> unique_ptr_2<__tree_node<_Tp, T>, __tree_node_destructor<allocator<__tree_node<_Tp, T>>>>
        + Copy,
    ) -> Ptr<__tree_node<_Tp, T>>
    where
        unique_ptr_2<__tree_node<_Tp, T>, __tree_node_destructor<allocator<__tree_node<_Tp, T>>>>: rt::Destroy,
        unique_ptr_2<__tree_node<_Tp, T>, __tree_deleter<_Tp, _Compare, allocator<T>, allocator<__tree_node<_Tp, T>>>>:
            rt::Destroy,
    {
        if __src.is_null() {
            return Ptr::null();
        }
        rt::scoped!(
            unique_ptr_2<__tree_node<_Tp, T>, __tree_node_destructor<allocator<__tree_node<_Tp, T>>>>,
            new_node = __construct(__src.__get_value())
        );
        rt::scoped!(
            unique_ptr_2<
                __tree_node<_Tp, T>,
                __tree_deleter<_Tp, _Compare, allocator<T>, allocator<__tree_node<_Tp, T>>>,
            >,
            left = <unique_ptr_2<
                __tree_node<_Tp, T>,
                __tree_deleter<_Tp, _Compare, allocator<T>, allocator<__tree_node<_Tp, T>>>,
            >>::with_ptr_move(
                self.__construct_from_tree(
                    __static_fancy_pointer_cast::<_, __tree_node<_Tp, T>>(__src.__left),
                    __construct
                ),
                __tree_deleter::<_Tp, _Compare, allocator<T>, allocator<__tree_node<_Tp, T>>>::new(
                    self.__begin_node.p().cast()
                )
            )
        );
        let right = self
            .__construct_from_tree(__static_fancy_pointer_cast::<_, __tree_node<_Tp, T>>(__src.__right), __construct);
        let new_node_ptr = new_node.release();
        new_node_ptr.m().__is_black = __src.__is_black;
        new_node_ptr.m().__left = __static_fancy_pointer_cast::<_, __tree_node_base>(left.release());
        new_node_ptr.m().__right = __static_fancy_pointer_cast::<_, __tree_node_base>(right);
        if !new_node_ptr.__left.is_null() {
            new_node_ptr.__left.m().__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        if !new_node_ptr.__right.is_null() {
            new_node_ptr.__right.m().__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        new_node_ptr
    }

    #[inline]
    pub unsafe fn __copy_construct_tree<U: Copy, V: Copy, W: Copy>(&self, __src: Ptr<U>) -> Ptr<U>
    where
        Self: ConstructFromTree<U, V, W> + ConstructNode<V, W, Ptr<T>>,
    {
        <Self as ConstructFromTree<U, V, W>>::__construct_from_tree(self, __src, move |__val: V| {
            <Self as ConstructNode<V, W, Ptr<T>>>::__construct_node(self, __val)
        })
    }

    #[inline]
    pub unsafe fn __copy_construct_tree_2(&self, __src: Ptr<__tree_node<_Tp, T>>) -> Ptr<__tree_node<_Tp, T>>
    where
        Self: ConstructFromTreeType<_Tp, T, _Compare, CopyConstructTreeClosure<_Tp, _Compare, allocator<T>>>,
    {
        <Self as ConstructFromTreeType<_Tp, T, _Compare, CopyConstructTreeClosure<_Tp, _Compare, allocator<T>>>>::__construct_from_tree(self, __src, CopyConstructTreeClosure::<_Tp, _Compare, allocator<T>> { this_: self.p(), _of: PhantomData })
    }

    #[inline]
    pub unsafe fn __assign_from_tree(
        &self,
        __dest: Ptr<__tree_node<_Tp, T>>,
        __src: Ptr<__tree_node<_Tp, T>>,
        __assign: impl Fn(Ptr<T>, Ptr<T>) + Copy,
        __construct_subtree: impl Fn(Ptr<__tree_node<_Tp, T>>) -> Ptr<__tree_node<_Tp, T>> + Copy,
    ) -> Ptr<__tree_node<_Tp, T>>
    where
        Ptr<T>: DestroyAt<()>,
    {
        if __src.is_null() {
            self.destroy_with_nd::<__tree_node<_Tp, T>>(__dest);
            return Ptr::null();
        }
        __assign(__dest.__get_value(), __src.__get_value());
        __dest.m().__is_black = __src.__is_black;
        // If we already have a left node in the destination tree, reuse it and copy-assign recursively
        if !__dest.__left.is_null() {
            __dest.m().__left = __static_fancy_pointer_cast::<_, __tree_node_base>(self.__assign_from_tree(
                __static_fancy_pointer_cast::<_, __tree_node<_Tp, T>>(__dest.__left),
                __static_fancy_pointer_cast::<_, __tree_node<_Tp, T>>(__src.__left),
                __assign,
                __construct_subtree,
            ));
            // Otherwise, we must create new nodes; copy-construct from here on
        } else if !__src.__left.is_null() {
            let new_left: Ptr<__tree_node<_Tp, T>> =
                __construct_subtree(__static_fancy_pointer_cast::<_, __tree_node<_Tp, T>>(__src.__left));
            __dest.m().__left = __static_fancy_pointer_cast::<_, __tree_node_base>(new_left);
            new_left.m().__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(__dest);
        }
        // Identical to the left case above, just for the right nodes
        if !__dest.__right.is_null() {
            __dest.m().__right = __static_fancy_pointer_cast::<_, __tree_node_base>(self.__assign_from_tree(
                __static_fancy_pointer_cast::<_, __tree_node<_Tp, T>>(__dest.__right),
                __static_fancy_pointer_cast::<_, __tree_node<_Tp, T>>(__src.__right),
                __assign,
                __construct_subtree,
            ));
        } else if !__src.__right.is_null() {
            let new_right: Ptr<__tree_node<_Tp, T>> =
                __construct_subtree(__static_fancy_pointer_cast::<_, __tree_node<_Tp, T>>(__src.__right));
            __dest.m().__right = __static_fancy_pointer_cast::<_, __tree_node_base>(new_right);
            new_right.m().__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(__dest);
        }
        __dest
    }

    pub unsafe fn construct_copy<U: Copy>(&self, __t: Ptr<Self>)
    where
        Self: ConstructFromTree<
                __tree_node_2<_Tp, T>,
                U,
                unique_ptr_2<__tree_node_2<_Tp, T>, __tree_node_destructor<allocator<__tree_node_2<_Tp, T>>>>,
            > + ConstructNode<
                U,
                unique_ptr_2<__tree_node_2<_Tp, T>, __tree_node_destructor<allocator<__tree_node_2<_Tp, T>>>>,
                Ptr<T>,
            >,
    {
        self.m().__begin_node = self.__end_node_mut();
        self.m().__end_node = __tree_end_node::new();
        _ = allocator_traits::select_on_container_copy_construction(
            *__t.__node_alloc::<allocator<__tree_node_2<_Tp, T>>>(),
        );
        self.m().__size = 0;
        _ = *__t.value_comp();
        if __t.size() == 0 {
            return;
        }
        *self.__root_ptr().m() = __static_fancy_pointer_cast::<_, __tree_node_base>(self.__copy_construct_tree::<__tree_node_2<_Tp, T>, U, unique_ptr_2<__tree_node_2<_Tp, T>, __tree_node_destructor<allocator<__tree_node_2<_Tp, T>>>>>(__t.__root::<__tree_node_2<_Tp, T>>()));
        self.__root::<__tree_node_2<_Tp, T>>().m().__parent = self.__end_node_mut();
        self.m().__begin_node =
            __static_fancy_pointer_cast::<_, __tree_end_node>(__tree_min(self.__end_node_mut().__left));
        self.m().__size = __t.size();
    }

    pub unsafe fn construct_copy_3(&self, __t: Ptr<Self>)
    where
        Self: ConstructFromTreeType<_Tp, T, _Compare, CopyConstructTreeClosure<_Tp, _Compare, allocator<T>>>,
    {
        self.m().__begin_node = self.__end_node_mut();
        self.m().__end_node = __tree_end_node::new();
        _ = allocator_traits::select_on_container_copy_construction(
            *__t.__node_alloc::<allocator<__tree_node<_Tp, T>>>(),
        );
        self.m().__size = 0;
        _ = *__t.value_comp();
        if __t.size() == 0 {
            return;
        }
        *self.__root_ptr().m() = __static_fancy_pointer_cast::<__tree_node<_Tp, T>, __tree_node_base>(
            self.__copy_construct_tree_2(__t.__root::<__tree_node<_Tp, T>>()),
        );
        self.__root::<__tree_node<_Tp, T>>().m().__parent = self.__end_node_mut();
        self.m().__begin_node =
            __static_fancy_pointer_cast::<__tree_node_base, __tree_end_node>(__tree_min(self.__end_node_mut().__left));
        self.m().__size = __t.size();
    }

    pub unsafe fn construct_copy_2<U: Copy, V: Copy>(&self, __t: Ptr<Self>)
    where
        Self: ConstructFromTree<__tree_node<_Tp, T>, U, V> + ConstructNode<U, V, Ptr<T>>,
    {
        self.m().__begin_node = self.__end_node_mut();
        self.m().__end_node = __tree_end_node::new();
        _ = allocator_traits::select_on_container_copy_construction(
            *__t.__node_alloc::<allocator<__tree_node<_Tp, T>>>(),
        );
        self.m().__size = 0;
        _ = *__t.value_comp();
        if __t.size() == 0 {
            return;
        }
        *self.__root_ptr().m() = __static_fancy_pointer_cast::<_, __tree_node_base>(
            self.__copy_construct_tree::<__tree_node<_Tp, T>, U, V>(__t.__root::<__tree_node<_Tp, T>>()),
        );
        self.__root::<__tree_node<_Tp, T>>().m().__parent = self.__end_node_mut();
        self.m().__begin_node =
            __static_fancy_pointer_cast::<_, __tree_end_node>(__tree_min(self.__end_node_mut().__left));
        self.m().__size = __t.size();
    }

    pub unsafe fn construct_move(&self, __t: Ptr<Self>) {
        self.m().__begin_node = __t.__begin_node;
        self.m().__end_node = __t.__end_node;
        self.m().__size = __t.__size;
        if self.__size == 0 {
            self.m().__begin_node = self.__end_node_mut();
        } else {
            self.__end_node_mut().__left.m().__parent =
                __static_fancy_pointer_cast_2::<__tree_end_node>(self.__end_node_mut());
            __t.m().__begin_node = __t.__end_node_mut();
            __t.__end_node_mut().m().__left = Ptr::null();
            __t.m().__size = 0;
        }
    }

    pub unsafe fn clear_2(&self) {
        self.destroy_with_nd_2::<_, allocator<__tree_node<_Tp, T>>>(self.__root::<__tree_node<_Tp, T>>());
        self.m().__size = 0;
        self.m().__begin_node = self.__end_node_mut();
        self.__end_node_mut().m().__left = Ptr::null();
    }

    pub unsafe fn clear<U: Copy>(&self)
    where
        __tree_deleter<_Tp, _Compare, allocator<T>, allocator<U>>: CallWrapperTypeInfo<U>,
    {
        self.destroy_with_nd::<U>(self.__root::<U>());
        self.m().__size = 0;
        self.m().__begin_node = self.__end_node_mut();
        self.__end_node_mut().m().__left = Ptr::null();
    }

    #[cfg(feature = "torque_base")]
    pub unsafe fn __construct_node_5<_Args0: Copy, U: Copy, V: Copy>(
        &self,
        __args: U,
    ) -> unique_ptr_2<V, __tree_node_destructor<allocator<V>>>
    where
        unique_ptr_2<V, __tree_node_destructor<allocator<V>>>: rt::Destroy,
        Ptr<V>: ConstructAtItem<allocator<V>, U, Ptr<allocator<V>>, _Args0>,
    {
        let na: Ptr<allocator<V>> = self.__node_alloc_mut::<allocator<V>>();
        let mut h: unique_ptr_2<V, __tree_node_destructor<allocator<V>>> =
            <unique_ptr_2<V, __tree_node_destructor<allocator<V>>>>::with_ptr_move(
                allocator_traits::allocate_2(na, 1),
                __tree_node_destructor::new(na, false),
            );
        let _h = rt::guard(h.p());
        __construct_at_with_2_args_4::<V, Ptr<allocator<V>>, _Args0, _, _>(h.deref(), *na, __args);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __emplace_multi<_Args0: Copy, U: Copy>(
        &self,
        __args: U,
    ) -> __tree_iterator<_Tp, Ptr<__tree_node<_Tp, T>>>
    where
        unique_ptr_2<__tree_node<_Tp, T>, __tree_node_destructor<allocator<__tree_node<_Tp, T>>>>: rt::Destroy,
        Self: ConstructNode<
                U,
                unique_ptr_2<__tree_node<_Tp, T>, __tree_node_destructor<allocator<__tree_node<_Tp, T>>>>,
                _Args0,
            > + FindLeafHigh<T>,
    {
        rt::scoped!(
            unique_ptr_2<__tree_node<_Tp, T>, __tree_node_destructor<allocator<__tree_node<_Tp, T>>>>,
            h = <Self as ConstructNode<
                U,
                unique_ptr_2<__tree_node<_Tp, T>, __tree_node_destructor<allocator<__tree_node<_Tp, T>>>>,
                _Args0,
            >>::__construct_node(self, __args)
        );
        let mut parent = Ptr::<__tree_end_node>::null();
        let child = <Self as FindLeafHigh<T>>::__find_leaf_high(self, parent.p(), h.arrow().__get_value());
        self.__insert_node_at(parent, child, __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()));
        __tree_iterator::with___tree_node(__static_fancy_pointer_cast_2(h.release()))
    }

    pub unsafe fn __remove_node_pointer_2(
        &self,
        __ptr: Ptr<__tree_node<_Tp, T>>,
    ) -> __tree_iterator<_Tp, Ptr<__tree_node<_Tp, T>>> {
        let r: __tree_iterator<_Tp, Ptr<__tree_node<_Tp, T>>> =
            __tree_iterator::<_Tp, Ptr<__tree_node<_Tp, T>>>::with___tree_node(__ptr);
        r.inc();
        if self.__begin_node == __ptr.cast() {
            self.m().__begin_node = r.__ptr;
        }
        self.m().__size = self.__size.wrapping_sub(1);
        __tree_remove(self.__end_node_mut().__left, __static_fancy_pointer_cast::<_, __tree_node_base>(__ptr));
        r
    }

    pub unsafe fn erase_tree_const_iterator(
        &self,
        __p: __tree_const_iterator<_Tp, Ptr<__tree_node<_Tp, T>>>,
    ) -> __tree_iterator<_Tp, Ptr<__tree_node<_Tp, T>>>
    where
        Ptr<T>: DestroyAt<()>,
    {
        let np = __p.__get_np();
        let r = self.__remove_node_pointer(np);
        let na = self.__node_alloc_mut::<allocator<__tree_node<_Tp, T>>>();
        allocator_traits::<allocator<__tree_node<_Tp, T>>>::destroy::<T, allocator<__tree_node<_Tp, T>>, ()>(
            *na,
            __p.deref(),
        );
        allocator_traits::<allocator<__tree_node<_Tp, T>>>::deallocate(na, np, 1);
        r
    }

    pub unsafe fn __erase_unique_2<_Key: Copy>(&self, __k: Ptr<_Key>) -> usize
    where
        Self: FindEqual<_Key>,
        Ptr<T>: DestroyAt<()>,
    {
        let i = self.find_mut::<_Key, __tree_node<_Tp, T>>(__k);
        if eq(i, self.end_mut::<__tree_node<_Tp, T>>()) {
            return 0;
        }
        self.erase_tree_const_iterator(__tree_const_iterator::from___tree_iterator(i));
        1
    }
}

impl<_Tp: Copy, _Compare: Copy> __tree<_Tp, _Compare, allocator<_Tp>> {
    #[inline]
    pub unsafe fn destroy_4(&self) { self.destroy_with_nd_4(self.__root::<__tree_node<_Tp, _Tp>>()); }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __emplace_unique_7<_Args0: Copy, T: Copy>(
        &self,
        __args: Ptr<_Tp>,
    ) -> pair<__tree_iterator<_Tp, Ptr<T>>, bool>
    where
        unique_ptr_2<T, __tree_node_destructor<allocator<T>>>: rt::Destroy,
        Self: FindEqual<_Tp>,
        Ptr<T>: ConstructAtItem<allocator<T>, _Tp, Ptr<allocator<T>>, _Args0>,
    {
        __try_key_extraction_emplace_unique_closure::<_Tp, _, _, _, _, _>(
            TreeEmplaceUniqueClosure::<_Tp, _Compare, allocator<_Tp>, _Args0> { this_: self.p(), _of: PhantomData },
            TreeEmplaceUniqueClosure_2::<_Tp, _Compare, allocator<_Tp>, _Args0> { this_: self.p(), _of: PhantomData },
            __args,
        )
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __emplace_hint_unique<_Args0: Copy>(
        &self,
        __p: __tree_const_iterator<_Tp, Ptr<__tree_node<_Tp, _Tp>>>,
        __args: Ptr<_Tp>,
    ) -> pair<__tree_iterator<_Tp, Ptr<__tree_node<_Tp, _Tp>>>, bool>
    where
        unique_ptr_2<__tree_node<_Tp, _Tp>, __tree_node_destructor<allocator<__tree_node<_Tp, _Tp>>>>: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImpl<
                _Tp,
                _Tp,
                _Tp,
                __tree_node<_Tp, _Tp>,
                _Tp,
                pair<__tree_iterator<_Tp, Ptr<__tree_node<_Tp, _Tp>>>, bool>,
                _Args0,
            >,
        Self: FindEqualWithHintHeapObjectHeader<_Tp>,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<_Tp, _Args0, 0, 0, false>,
    {
        __try_key_extraction::<_Tp, _Args0, _, _Tp, __tree_node<_Tp, _Tp>, _Tp>(
            move |__key: Ptr<_Tp>, __args2: Ptr<_Tp>| -> pair<__tree_iterator<_Tp, Ptr<__tree_node<_Tp, _Tp>>>, bool> {
                let mut dummy = Ptr::<__tree_node_base>::null();
                let pair { first: __parent, second: __child } =
                    <Self as FindEqualWithHintHeapObjectHeader<_Tp>>::__find_equal(self, __p, dummy.p(), __key);
                let mut r = __static_fancy_pointer_cast::<_, __tree_node<_Tp, _Tp>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        unique_ptr_2<__tree_node<_Tp, _Tp>, __tree_node_destructor<allocator<__tree_node<_Tp, _Tp>>>>,
                        h = self
                            .__construct_node::<_Args0, _, __tree_node<_Tp, _Tp>, allocator<__tree_node<_Tp, _Tp>>>(
                                *__args2
                            )
                    );
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                pair::with_u1(__tree_iterator::<_Tp, Ptr<__tree_node<_Tp, _Tp>>>::with___tree_node(r), inserted)
            },
            move |__args2: _Tp| -> pair<__tree_iterator<_Tp, Ptr<__tree_node<_Tp, _Tp>>>, bool> {
                rt::scoped!(
                    unique_ptr_2<__tree_node<_Tp, _Tp>, __tree_node_destructor<allocator<__tree_node<_Tp, _Tp>>>>,
                    h = self.__construct_node::<_Args0, _, __tree_node<_Tp, _Tp>, allocator<__tree_node<_Tp, _Tp>>>(
                        __args2
                    )
                );
                let mut dummy = Ptr::<__tree_node_base>::null();
                let pair { first: __parent, second: __child } =
                    <Self as FindEqualWithHintHeapObjectHeader<_Tp>>::__find_equal(
                        self,
                        __p,
                        dummy.p(),
                        h.arrow().__get_value(),
                    );
                let mut r = __static_fancy_pointer_cast::<_, __tree_node<_Tp, _Tp>>(*__child);
                if (*__child).is_null() {
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                }
                pair::with_u1(
                    __tree_iterator::<_Tp, Ptr<__tree_node<_Tp, _Tp>>>::with___tree_node(r),
                    (*__child).is_null(),
                )
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __lower_upper_bound_unique_impl_lower_bound(&self, __v: Ptr<_Tp>) -> Ptr<__tree_end_node>
    where
        __lazy_compare_result<_Compare, _Tp>: Less + Greater,
    {
        let mut rt_ = self.__root::<__tree_node<_Tp, _Tp>>();
        let mut result = self.__end_node();
        let comp = __lazy_synth_three_way_comparator_2::<_Compare, _Tp>::new(self.value_comp());
        while !rt_.is_null() {
            let comp_res = comp.call(__v, rt_.__get_value());
            if <__lazy_compare_result<_Compare, _Tp> as Less>::__less(&comp_res) {
                result = __static_fancy_pointer_cast::<_, __tree_end_node>(rt_);
                rt_ = __static_fancy_pointer_cast::<_, __tree_node<_Tp, _Tp>>(rt_.__left);
            } else if <__lazy_compare_result<_Compare, _Tp> as Greater>::__greater(&comp_res) {
                rt_ = __static_fancy_pointer_cast::<_, __tree_node<_Tp, _Tp>>(rt_.__right);
            } else {
                return __static_fancy_pointer_cast::<_, __tree_end_node>(rt_);
            }
        }
        result
    }

    #[inline]
    pub unsafe fn destroy_with_nd_4(&self, __nd: Ptr<__tree_node<_Tp, _Tp>>) {
        Ptr::to(&mut __tree_deleter::<_Tp, _Compare, allocator<_Tp>, allocator<__tree_node<_Tp, _Tp>>>::new(
            self.__begin_node.p().cast(),
        ))
        .call_3(__nd);
    }

    /// FIXME: Make this function const qualified. Unfortunately doing so
    /// breaks existing code which uses non-const callable comparators.
    pub unsafe fn __find_equal_mut_2(&self, __v: Ptr<_Tp>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>>
    where
        __lazy_compare_result<_Compare, _Tp>: Less + Greater,
    {
        let mut nd = self.__root::<__tree_node<_Tp, _Tp>>();
        if nd.is_null() {
            let end = self.__end_node_mut();
            return pair::with_u1(end, end.__left.p());
        }
        let mut node_ptr = self.__root_ptr();
        let transparent = self.value_comp_mut();
        let comp = __lazy_synth_three_way_comparator_2::<_Compare, _Tp>::new(transparent);
        loop {
            let comp_res = comp.call(__v, nd.__get_value());
            if <__lazy_compare_result<_Compare, _Tp> as Less>::__less(&comp_res) {
                if nd.__left.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__left.p());
                }
                node_ptr = nd.__left.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<_Tp, _Tp>>(nd.__left);
            } else if <__lazy_compare_result<_Compare, _Tp> as Greater>::__greater(&comp_res) {
                if nd.__right.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__right.p());
                }
                node_ptr = nd.__right.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<_Tp, _Tp>>(nd.__right);
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __find_equal_mut_11(&self, __v: Ptr<_Tp>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>>
    where
        __lazy_compare_result<_Compare, _Tp>: Less_4 + Greater_4,
    {
        let mut nd = self.__root::<__tree_node_2<_Tp>>();
        if nd.is_null() {
            let end = self.__end_node_mut();
            return pair::with_u1(end, end.__left.p());
        }
        let mut node_ptr = self.__root_ptr();
        let transparent = self.value_comp_mut();
        let comp = __lazy_synth_three_way_comparator_2::<_Compare, _Tp>::new(transparent);
        loop {
            let comp_res = comp.call(__v, nd.__get_value());
            if <__lazy_compare_result<_Compare, _Tp> as Less_4>::__less(&comp_res) {
                if nd.__left.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__left.p());
                }
                node_ptr = nd.__left.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node_2<_Tp>>(nd.__left);
            } else if <__lazy_compare_result<_Compare, _Tp> as Greater_4>::__greater(&comp_res) {
                if nd.__right.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__right.p());
                }
                node_ptr = nd.__right.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node_2<_Tp>>(nd.__right);
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }
}

impl<_Tp: Copy> __tree<_Tp, less<_Tp>, allocator<_Tp>> {
    #[inline]
    pub unsafe fn destroy_5(&self) { self.destroy_with_nd_5(self.__root::<__tree_node_2<_Tp>>()); }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __emplace_unique_2<_Args0: Copy>(
        &self,
        __args: Ptr<_Tp>,
    ) -> pair<__tree_iterator<_Tp, Ptr<__tree_node_2<_Tp>>>, bool>
    where
        unique_ptr_2<__tree_node_2<_Tp>, __tree_node_destructor<allocator<__tree_node_2<_Tp>>>>: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImpl<
                _Tp,
                _Tp,
                _Tp,
                __tree_node_2<_Tp>,
                _Tp,
                pair<__tree_iterator<_Tp, Ptr<__tree_node_2<_Tp>>>, bool>,
                _Args0,
            >,
        LessVoid: utility::CallWithValue<_Tp, Ptr<_Tp>>,
        Self: ConstructNode<
                _Tp,
                unique_ptr_2<__tree_node_2<_Tp>, __tree_node_destructor<allocator<__tree_node_2<_Tp>>>>,
                _Args0,
            >,
    {
        __try_key_extraction::<_Tp, _Args0, _Tp, _Tp, __tree_node_2<_Tp>, _Tp>(
            move |__key: Ptr<_Tp>, __args2: Ptr<_Tp>| -> pair<__tree_iterator<_Tp, Ptr<__tree_node_2<_Tp>>>, bool> {
                let pair { first: __parent, second: __child } = self.__find_equal_mut_5(__key);
                let mut r = __static_fancy_pointer_cast::<_, __tree_node_2<_Tp>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        unique_ptr_2<__tree_node_2<_Tp>, __tree_node_destructor<allocator<__tree_node_2<_Tp>>>>,
                        h = <Self as ConstructNode<
                            _Tp,
                            unique_ptr_2<__tree_node_2<_Tp>, __tree_node_destructor<allocator<__tree_node_2<_Tp>>>>,
                            _Args0,
                        >>::__construct_node(self, *__args2)
                    );
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                pair::with_u1(__tree_iterator::<_Tp, Ptr<__tree_node_2<_Tp>>>::with___tree_node(r), inserted)
            },
            move |__args2: _Tp| -> pair<__tree_iterator<_Tp, Ptr<__tree_node_2<_Tp>>>, bool> {
                rt::scoped!(
                    unique_ptr_2<__tree_node_2<_Tp>, __tree_node_destructor<allocator<__tree_node_2<_Tp>>>>,
                    h = <Self as ConstructNode<
                        _Tp,
                        unique_ptr_2<__tree_node_2<_Tp>, __tree_node_destructor<allocator<__tree_node_2<_Tp>>>>,
                        _Args0,
                    >>::__construct_node(self, __args2)
                );
                let pair { first: __parent, second: __child } = self.__find_equal_mut_5(h.arrow().__get_value());
                let mut r = __static_fancy_pointer_cast::<_, __tree_node_2<_Tp>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                pair::with_u1(__tree_iterator::<_Tp, Ptr<__tree_node_2<_Tp>>>::with___tree_node(r), inserted)
            },
            __args,
        )
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __insert_range_unique_ptr(&self, mut __first: Ptr<_Tp>, __last: Ptr<_Tp>)
    where
        unique_ptr_2<__tree_node_2<_Tp>, __tree_node_destructor<allocator<__tree_node_2<_Tp>>>>: rt::Destroy,
        Self: ConstructNode<
                _Tp,
                unique_ptr_2<__tree_node_2<_Tp>, __tree_node_destructor<allocator<__tree_node_2<_Tp>>>>,
                Ptr<_Tp>,
            >,
        less<_Tp>: small_map::Call<_Tp>,
        __default_three_way_comparator<_Tp>: utility::Call<_Tp, _Tp, ()>,
    {
        if __first == __last {
            return;
        }
        if self.__root::<__tree_node_2<_Tp>>().is_null() {
            self.__insert_node_at(
                self.__end_node_mut(),
                self.__end_node_mut().__left.p(),
                __static_fancy_pointer_cast::<_, __tree_node_base>(
                    Ptr::to(
                        &mut rt::scoped(<Self as ConstructNode<
                            _Tp,
                            unique_ptr_2<__tree_node_2<_Tp>, __tree_node_destructor<allocator<__tree_node_2<_Tp>>>>,
                            Ptr<_Tp>,
                        >>::__construct_node(self, *__first))
                        .0,
                    )
                    .release(),
                ),
            );
            __first = __first.add(1);
        }
        let mut max_node =
            __static_fancy_pointer_cast::<_, __tree_node_2<_Tp>>(__tree_max(__static_fancy_pointer_cast::<
                _,
                __tree_node_base,
            >(
                self.__root::<__tree_node_2<_Tp>>()
            )));
        while __first != __last {
            __try_key_extraction_closure_closure::<_, _Tp>(
                {
                    let max_node = max_node.p();
                    move |__key: Ptr<_Tp>, __val: Ptr<_Tp>| {
                        if <less<_Tp> as small_map::Call<_Tp>>::call(
                            &self.value_comp_mut(),
                            *(*max_node).__get_value(),
                            *__key,
                        ) {
                            // __key > __max_node
                            rt::scoped!(
                                unique_ptr_2<__tree_node_2<_Tp>, __tree_node_destructor<allocator<__tree_node_2<_Tp>>>>,
                                nd = <Self as ConstructNode<
                                    _Tp,
                                    unique_ptr_2<
                                        __tree_node_2<_Tp>,
                                        __tree_node_destructor<allocator<__tree_node_2<_Tp>>>,
                                    >,
                                    Ptr<_Tp>,
                                >>::__construct_node(self, *__val)
                            );
                            self.__insert_node_at(
                                __static_fancy_pointer_cast::<_, __tree_end_node>(*max_node),
                                (*max_node).__right.p(),
                                __static_fancy_pointer_cast::<_, __tree_node_base>(nd.get()),
                            );
                            *max_node.m() = nd.release();
                        } else {
                            let pair { first: __parent, second: __child } = self.__find_equal_mut_3(__key);
                            if (*__child).is_null() {
                                rt::scoped!(
                                    unique_ptr_2<
                                        __tree_node_2<_Tp>,
                                        __tree_node_destructor<allocator<__tree_node_2<_Tp>>>,
                                    >,
                                    nd = <Self as ConstructNode<
                                        _Tp,
                                        unique_ptr_2<
                                            __tree_node_2<_Tp>,
                                            __tree_node_destructor<allocator<__tree_node_2<_Tp>>>,
                                        >,
                                        Ptr<_Tp>,
                                    >>::__construct_node(self, *__val)
                                );
                                self.__insert_node_at(
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<_, __tree_node_base>(nd.release()),
                                );
                            }
                        }
                    }
                },
                {
                    let max_node = max_node.p();
                    move |__val: _Tp| {
                        rt::scoped!(
                            unique_ptr_2<__tree_node_2<_Tp>, __tree_node_destructor<allocator<__tree_node_2<_Tp>>>>,
                            nd = <Self as ConstructNode<
                                _Tp,
                                unique_ptr_2<__tree_node_2<_Tp>, __tree_node_destructor<allocator<__tree_node_2<_Tp>>>>,
                                Ptr<_Tp>,
                            >>::__construct_node(self, __val)
                        );
                        if <less<_Tp> as small_map::Call<_Tp>>::call(
                            &self.value_comp_mut(),
                            *(*max_node).__get_value(),
                            *nd.arrow().__get_value(),
                        ) {
                            // __node > __max_node
                            self.__insert_node_at(
                                __static_fancy_pointer_cast::<_, __tree_end_node>(*max_node),
                                (*max_node).__right.p(),
                                __static_fancy_pointer_cast::<_, __tree_node_base>(nd.get()),
                            );
                            *max_node.m() = nd.release();
                        } else {
                            let pair { first: __parent, second: __child } =
                                self.__find_equal_mut_3(nd.arrow().__get_value());
                            if (*__child).is_null() {
                                self.__insert_node_at(
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<_, __tree_node_base>(nd.release()),
                                );
                            }
                        }
                    }
                },
                __first,
            );
            __first = __first.add(1);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __insert_range_unique(&self, mut __first: Ptr<_Tp>, __last: Ptr<_Tp>)
    where
        unique_ptr_2<__tree_node<_Tp, _Tp>, __tree_node_destructor<allocator<__tree_node<_Tp, _Tp>>>>: rt::Destroy,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<_Tp, Ptr<_Tp>, 0, 0, false>,
        less<_Tp>: small_map::Call<_Tp>,
        Self: FindEqual<_Tp>,
    {
        if __first == __last {
            return;
        }
        if self.__root::<__tree_node<_Tp, _Tp>>().is_null() {
            self.__insert_node_at(self.__end_node_mut(), self.__end_node_mut().__left.p(), __static_fancy_pointer_cast::<_, __tree_node_base>(Ptr::to(&mut rt::scoped(self.__construct_node::<Ptr<_Tp>, _, __tree_node<_Tp, _Tp>, allocator<__tree_node<_Tp, _Tp>>>(*__first)).0).release()));
            __first = __first.add(1);
        }
        let mut max_node =
            __static_fancy_pointer_cast::<_, __tree_node<_Tp, _Tp>>(__tree_max(__static_fancy_pointer_cast::<
                _,
                __tree_node_base,
            >(
                self.__root::<__tree_node<_Tp, _Tp>>(),
            )));
        while __first != __last {
            __try_key_extraction_closure_closure::<_, _Tp>(
                {
                    let max_node = max_node.p();
                    move |__key: Ptr<_Tp>, __val: Ptr<_Tp>| {
                        if <less<_Tp> as small_map::Call<_Tp>>::call(
                            &self.value_comp_mut(),
                            *(*max_node).__get_value(),
                            *__key,
                        ) {
                            // __key > __max_node
                            rt::scoped!(unique_ptr_2<__tree_node<_Tp, _Tp>, __tree_node_destructor<allocator<__tree_node<_Tp, _Tp>>>>, nd = self.__construct_node::<Ptr<_Tp>, _, __tree_node<_Tp, _Tp>, allocator<__tree_node<_Tp, _Tp>>>(*__val));
                            self.__insert_node_at(
                                __static_fancy_pointer_cast::<_, __tree_end_node>(*max_node),
                                (*max_node).__right.p(),
                                __static_fancy_pointer_cast::<_, __tree_node_base>(nd.get()),
                            );
                            *max_node.m() = nd.release();
                        } else {
                            let pair { first: __parent, second: __child } =
                                <Self as FindEqual<_Tp>>::__find_equal(self, __key);
                            if (*__child).is_null() {
                                rt::scoped!(unique_ptr_2<__tree_node<_Tp, _Tp>, __tree_node_destructor<allocator<__tree_node<_Tp, _Tp>>>>, nd = self.__construct_node::<Ptr<_Tp>, _, __tree_node<_Tp, _Tp>, allocator<__tree_node<_Tp, _Tp>>>(*__val));
                                self.__insert_node_at(
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<_, __tree_node_base>(nd.release()),
                                );
                            }
                        }
                    }
                },
                {
                    let max_node = max_node.p();
                    move |__val: _Tp| {
                        rt::scoped!(unique_ptr_2<__tree_node<_Tp, _Tp>, __tree_node_destructor<allocator<__tree_node<_Tp, _Tp>>>>, nd = self.__construct_node::<Ptr<_Tp>, _, __tree_node<_Tp, _Tp>, allocator<__tree_node<_Tp, _Tp>>>(__val));
                        if <less<_Tp> as small_map::Call<_Tp>>::call(
                            &self.value_comp_mut(),
                            *(*max_node).__get_value(),
                            *nd.arrow().__get_value(),
                        ) {
                            // __node > __max_node
                            self.__insert_node_at(
                                __static_fancy_pointer_cast::<_, __tree_end_node>(*max_node),
                                (*max_node).__right.p(),
                                __static_fancy_pointer_cast::<_, __tree_node_base>(nd.get()),
                            );
                            *max_node.m() = nd.release();
                        } else {
                            let pair { first: __parent, second: __child } =
                                <Self as FindEqual<_Tp>>::__find_equal(self, nd.arrow().__get_value());
                            if (*__child).is_null() {
                                self.__insert_node_at(
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<_, __tree_node_base>(nd.release()),
                                );
                            }
                        }
                    }
                },
                __first,
            );
            __first = __first.add(1);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __insert_range_unique_ptr_2(&self, mut __first: Ptr<_Tp>, __last: Ptr<_Tp>)
    where
        unique_ptr_2<__tree_node_2<_Tp>, __tree_node_destructor<allocator<__tree_node_2<_Tp>>>>: rt::Destroy,
        Self: ConstructNode<
                _Tp,
                unique_ptr_2<__tree_node_2<_Tp>, __tree_node_destructor<allocator<__tree_node_2<_Tp>>>>,
                Ptr<_Tp>,
            >,
        less<_Tp>: small_map::Call<_Tp>,
        LessVoid: utility::CallWithValue<_Tp, Ptr<_Tp>>,
    {
        if __first == __last {
            return;
        }
        if self.__root::<__tree_node_2<_Tp>>().is_null() {
            self.__insert_node_at(
                self.__end_node_mut(),
                self.__end_node_mut().__left.p(),
                __static_fancy_pointer_cast::<_, __tree_node_base>(
                    Ptr::to(
                        &mut rt::scoped(<Self as ConstructNode<
                            _Tp,
                            unique_ptr_2<__tree_node_2<_Tp>, __tree_node_destructor<allocator<__tree_node_2<_Tp>>>>,
                            Ptr<_Tp>,
                        >>::__construct_node(self, *__first))
                        .0,
                    )
                    .release(),
                ),
            );
            __first = __first.add(1);
        }
        let mut max_node =
            __static_fancy_pointer_cast::<_, __tree_node_2<_Tp>>(__tree_max(__static_fancy_pointer_cast::<
                _,
                __tree_node_base,
            >(
                self.__root::<__tree_node_2<_Tp>>()
            )));
        while __first != __last {
            __try_key_extraction_closure_closure::<_, _Tp>(
                {
                    let max_node = max_node.p();
                    move |__key: Ptr<_Tp>, __val: Ptr<_Tp>| {
                        if <less<_Tp> as small_map::Call<_Tp>>::call(
                            &self.value_comp_mut(),
                            *(*max_node).__get_value(),
                            *__key,
                        ) {
                            // __key > __max_node
                            rt::scoped!(
                                unique_ptr_2<__tree_node_2<_Tp>, __tree_node_destructor<allocator<__tree_node_2<_Tp>>>>,
                                nd = <Self as ConstructNode<
                                    _Tp,
                                    unique_ptr_2<
                                        __tree_node_2<_Tp>,
                                        __tree_node_destructor<allocator<__tree_node_2<_Tp>>>,
                                    >,
                                    Ptr<_Tp>,
                                >>::__construct_node(self, *__val)
                            );
                            self.__insert_node_at(
                                __static_fancy_pointer_cast::<_, __tree_end_node>(*max_node),
                                (*max_node).__right.p(),
                                __static_fancy_pointer_cast::<_, __tree_node_base>(nd.get()),
                            );
                            *max_node.m() = nd.release();
                        } else {
                            let pair { first: __parent, second: __child } = self.__find_equal_mut_5(__key);
                            if (*__child).is_null() {
                                rt::scoped!(
                                    unique_ptr_2<
                                        __tree_node_2<_Tp>,
                                        __tree_node_destructor<allocator<__tree_node_2<_Tp>>>,
                                    >,
                                    nd = <Self as ConstructNode<
                                        _Tp,
                                        unique_ptr_2<
                                            __tree_node_2<_Tp>,
                                            __tree_node_destructor<allocator<__tree_node_2<_Tp>>>,
                                        >,
                                        Ptr<_Tp>,
                                    >>::__construct_node(self, *__val)
                                );
                                self.__insert_node_at(
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<_, __tree_node_base>(nd.release()),
                                );
                            }
                        }
                    }
                },
                {
                    let max_node = max_node.p();
                    move |__val: _Tp| {
                        rt::scoped!(
                            unique_ptr_2<__tree_node_2<_Tp>, __tree_node_destructor<allocator<__tree_node_2<_Tp>>>>,
                            nd = <Self as ConstructNode<
                                _Tp,
                                unique_ptr_2<__tree_node_2<_Tp>, __tree_node_destructor<allocator<__tree_node_2<_Tp>>>>,
                                Ptr<_Tp>,
                            >>::__construct_node(self, __val)
                        );
                        if <less<_Tp> as small_map::Call<_Tp>>::call(
                            &self.value_comp_mut(),
                            *(*max_node).__get_value(),
                            *nd.arrow().__get_value(),
                        ) {
                            // __node > __max_node
                            self.__insert_node_at(
                                __static_fancy_pointer_cast::<_, __tree_end_node>(*max_node),
                                (*max_node).__right.p(),
                                __static_fancy_pointer_cast::<_, __tree_node_base>(nd.get()),
                            );
                            *max_node.m() = nd.release();
                        } else {
                            let pair { first: __parent, second: __child } =
                                self.__find_equal_mut_5(nd.arrow().__get_value());
                            if (*__child).is_null() {
                                self.__insert_node_at(
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<_, __tree_node_base>(nd.release()),
                                );
                            }
                        }
                    }
                },
                __first,
            );
            __first = __first.add(1);
        }
    }

    #[inline]
    pub unsafe fn find_2(&self, __key: Ptr<_Tp>) -> __tree_const_iterator<_Tp, Ptr<__tree_node_2<_Tp>>>
    where
        LessVoid: utility::CallWithValue<_Tp, Ptr<_Tp>>,
    {
        let __match = self.__find_equal_2(__key).second;
        if (*__match).is_null() {
            return self.end::<__tree_node_2<_Tp>>();
        }
        __tree_const_iterator::with___tree_node(__static_fancy_pointer_cast::<_, __tree_node_2<_Tp>>(*__match))
    }

    #[inline]
    pub unsafe fn __find_equal_2(&self, __v: Ptr<_Tp>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>>
    where
        LessVoid: utility::CallWithValue<_Tp, Ptr<_Tp>>,
    {
        self.__find_equal_mut_5(__v)
    }

    #[inline]
    pub unsafe fn destroy_with_nd_5(&self, __nd: Ptr<__tree_node_2<_Tp>>) {
        Ptr::to(&mut __tree_deleter::<_Tp, less<_Tp>, allocator<_Tp>, allocator<__tree_node_2<_Tp>>>::new(
            self.__begin_node.p().cast(),
        ))
        .call_2(__nd);
    }

    pub unsafe fn __move_assign(&self, __t: Ptr<Self>, p2: false_type) {
        self.destroy_with_nd_2::<_, allocator<__tree_node<_Tp, _Tp>>>(__static_fancy_pointer_cast::<
            _,
            __tree_node<_Tp, _Tp>,
        >(self.__end_node_mut().__left));
        self.m().__begin_node = __t.__begin_node;
        self.m().__end_node = __t.__end_node;
        self.__move_assign_alloc(__t);
        self.m().__size = __t.__size;
        self.__begin_node.p().cast::<less<_Tp>>().assign_move(*__t.__begin_node.p().cast::<less<_Tp>>());
        if self.__size == 0 {
            self.m().__begin_node = self.__end_node_mut();
        } else {
            self.__end_node_mut().__left.m().__parent = __static_fancy_pointer_cast_2(self.__end_node_mut());
            __t.m().__begin_node = __t.__end_node_mut();
            __t.__end_node_mut().m().__left = Ptr::null();
            __t.m().__size = 0;
        }
    }

    pub unsafe fn __move_assign_tree<T: Copy>(&self, __t: Ptr<Self>, p2: false_type)
    where
        __tree_deleter<_Tp, less<_Tp>, allocator<_Tp>, allocator<T>>: CallWrapperTypeInfo<T>,
    {
        self.destroy_with_nd::<T>(__static_fancy_pointer_cast::<_, T>(self.__end_node_mut().__left));
        self.m().__begin_node = __t.__begin_node;
        self.m().__end_node = __t.__end_node;
        self.__move_assign_alloc(__t);
        self.m().__size = __t.__size;
        self.__begin_node.p().cast::<less<_Tp>>().assign_move(*__t.__begin_node.p().cast::<less<_Tp>>());
        if self.__size == 0 {
            self.m().__begin_node = self.__end_node_mut();
        } else {
            self.__end_node_mut().__left.m().__parent = __static_fancy_pointer_cast_2(self.__end_node_mut());
            __t.m().__begin_node = __t.__end_node_mut();
            __t.__end_node_mut().m().__left = Ptr::null();
            __t.m().__size = 0;
        }
    }

    pub unsafe fn __find_equal_mut_3(&self, __v: Ptr<_Tp>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>>
    where
        __default_three_way_comparator<_Tp>: utility::Call<_Tp, _Tp, ()>,
    {
        let mut nd = self.__root::<__tree_node_2<_Tp>>();
        if nd.is_null() {
            let end = self.__end_node_mut();
            return pair::with_u1(end, end.__left.p());
        }
        let mut node_ptr = self.__root_ptr();
        loop {
            let comp_res = __lazy_synth_three_way_comparator::<LessVoid, _Tp, _Tp>::call::<
                _,
                _,
                __default_three_way_comparator<_Tp>,
                (),
            >(*__v, *nd.__get_value());
            if comp_res.__less_2() {
                if nd.__left.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__left.p());
                }
                node_ptr = nd.__left.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node_2<_Tp>>(nd.__left);
            } else if comp_res.__greater_2() {
                if nd.__right.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__right.p());
                }
                node_ptr = nd.__right.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node_2<_Tp>>(nd.__right);
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __find_equal_mut(&self, __v: Ptr<_Tp>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>>
    where
        __lazy_compare_result<LessVoid, _Tp>: Less_2 + Greater_2,
    {
        let mut nd = self.__root::<__tree_node<_Tp, _Tp>>();
        if nd.is_null() {
            let end = self.__end_node_mut();
            return pair::with_u1(end, end.__left.p());
        }
        let mut node_ptr = self.__root_ptr();
        let transparent = __as_transparent_less(*self.value_comp_mut());
        let comp = __lazy_synth_three_way_comparator_2::<LessVoid, _Tp>::new(transparent.p());
        loop {
            let comp_res = comp.call(__v, nd.__get_value());
            if <__lazy_compare_result<LessVoid, _Tp> as Less_2>::__less(&comp_res) {
                if nd.__left.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__left.p());
                }
                node_ptr = nd.__left.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<_Tp, _Tp>>(nd.__left);
            } else if <__lazy_compare_result<LessVoid, _Tp> as Greater_2>::__greater(&comp_res) {
                if nd.__right.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__right.p());
                }
                node_ptr = nd.__right.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<_Tp, _Tp>>(nd.__right);
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __find_equal_mut_6(&self, __v: Ptr<_Tp>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>>
    where
        __lazy_compare_result<LessVoid, _Tp>: Less_3 + Greater_3,
    {
        let mut nd: Ptr<__tree_node<_Tp, _Tp>> = self.__root::<__tree_node<_Tp, _Tp>>();
        if nd.is_null() {
            let end: Ptr<__tree_end_node> = self.__end_node_mut();
            return pair::with_u1(end, end.__left.p());
        }
        let mut node_ptr: Ptr<Ptr<__tree_node_base>> = self.__root_ptr();
        let transparent: LessVoid = __as_transparent_less(*self.value_comp_mut());
        let comp: __lazy_synth_three_way_comparator_2<LessVoid, _Tp> =
            __lazy_synth_three_way_comparator_2::<LessVoid, _Tp>::new(transparent.p());
        loop {
            let comp_res: __lazy_compare_result<LessVoid, _Tp> = comp.call(__v, nd.__get_value());
            if <__lazy_compare_result<LessVoid, _Tp> as Less_3>::__less(&comp_res) {
                if nd.__left.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__left.p());
                }
                node_ptr = nd.__left.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<_Tp, _Tp>>(nd.__left);
            } else if <__lazy_compare_result<LessVoid, _Tp> as Greater_3>::__greater(&comp_res) {
                if nd.__right.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__right.p());
                }
                node_ptr = nd.__right.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<_Tp, _Tp>>(nd.__right);
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __find_equal_mut_5(&self, __v: Ptr<_Tp>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>>
    where
        LessVoid: utility::CallWithValue<_Tp, Ptr<_Tp>>,
    {
        let mut nd = self.__root::<__tree_node_2<_Tp>>();
        if nd.is_null() {
            let end = self.__end_node_mut();
            return pair::with_u1(end, end.__left.p());
        }
        let mut node_ptr = self.__root_ptr();
        let transparent = __as_transparent_less(*self.value_comp_mut());
        let comp = __lazy_synth_three_way_comparator_2::<LessVoid, _Tp>::new(transparent.p());
        loop {
            let comp_res = comp.call(__v, nd.__get_value());
            if comp_res.__less() {
                if nd.__left.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__left.p());
                }
                node_ptr = nd.__left.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node_2<_Tp>>(nd.__left);
            } else if comp_res.__greater() {
                if nd.__right.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__right.p());
                }
                node_ptr = nd.__right.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node_2<_Tp>>(nd.__right);
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_2<_Args0: Copy>(
        &self,
        __args: _Tp,
    ) -> unique_ptr_2<__tree_node_2<_Tp>, __tree_node_destructor<allocator<__tree_node_2<_Tp>>>>
    where
        unique_ptr_2<__tree_node_2<_Tp>, __tree_node_destructor<allocator<__tree_node_2<_Tp>>>>: rt::Destroy,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<_Tp, _Args0, 0, 0, false>,
    {
        let na = self.__node_alloc_mut::<allocator<__tree_node_2<_Tp>>>();
        let mut h =
            <unique_ptr_2<__tree_node_2<_Tp>, __tree_node_destructor<allocator<__tree_node_2<_Tp>>>>>::with_ptr_move(
                allocator_traits::<allocator<__tree_node_2<_Tp>>>::allocate(na, 1),
                __tree_node_destructor::new(na, false),
            );
        let _h = rt::guard(h.p());
        __construct_at_tree_node::<_Args0, _>(h.deref(), *na, __args);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __count_unique(&self, __k: Ptr<_Tp>) -> usize
    where
        __default_three_way_comparator<_Tp>: utility::Call<_Tp, _Tp, ()>,
    {
        let mut rt_ = self.__root::<__tree_node_2<_Tp>>();
        while !rt_.is_null() {
            let comp_res = __lazy_synth_three_way_comparator::<less<_Tp>, _Tp, _Tp>::call::<
                _,
                _,
                __default_three_way_comparator<_Tp>,
                (),
            >(*__k, *rt_.__get_value());
            if comp_res.__less_2() {
                rt_ = __static_fancy_pointer_cast::<_, __tree_node_2<_Tp>>(rt_.__left);
            } else if comp_res.__greater_2() {
                rt_ = __static_fancy_pointer_cast::<_, __tree_node_2<_Tp>>(rt_.__right);
            } else {
                return 1;
            }
        }
        0
    }
}

impl<T: Copy, U: Copy, _Allocator: Copy>
    __tree<__value_type<T, U>, __map_value_compare<T, pair<T, U>, less<T>>, _Allocator>
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __emplace_unique_2<_Args0: Copy, _Args1: Copy, V: Copy, W: Copy>(
        &self,
        __args: Ptr<T>,
        __args_2: Ptr<V>,
    ) -> pair<__tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>, bool>
    where
        unique_ptr_2<__tree_node<__value_type<T, U>, pair<T, U>>, __tree_node_destructor<W>>: rt::Destroy,
        Self: FindEqual<T>
            + ConstructNodeU8<Ptr<T>, Ptr<V>, __tree_node<__value_type<T, U>, pair<T, U>>, W, _Args0, _Args1>
            + FindEqual<pair<T, U>>,
    {
        __try_key_extraction_closure::<_, _, U, __tree_node<__value_type<T, U>, pair<T, U>>, Ptr<T>, Ptr<V>>(
            move |__key: Ptr<T>,
                  __args2: Ptr<T>,
                  __args2_2: Ptr<V>|
                  -> pair<
                __tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>,
                bool,
            > {
                let pair { first: __parent, second: __child } = <Self as FindEqual<T>>::__find_equal(self, __key);
                let mut r = __static_fancy_pointer_cast::<_, __tree_node<__value_type<T, U>, pair<T, U>>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        unique_ptr_2<__tree_node<__value_type<T, U>, pair<T, U>>, __tree_node_destructor<W>>,
                        h = <Self as ConstructNodeU8<
                            Ptr<T>,
                            Ptr<V>,
                            __tree_node<__value_type<T, U>, pair<T, U>>,
                            W,
                            _Args0,
                            _Args1,
                        >>::__construct_node(self, __args2, __args2_2)
                    );
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                pair::with_u1(__tree_iterator::<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>::with___tree_node(r), inserted)
            },
            move |__args2: Ptr<T>,
                  __args2_2: Ptr<V>|
                  -> pair<
                __tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>,
                bool,
            > {
                rt::scoped!(
                    unique_ptr_2<__tree_node<__value_type<T, U>, pair<T, U>>, __tree_node_destructor<W>>,
                    h = <Self as ConstructNodeU8<
                        Ptr<T>,
                        Ptr<V>,
                        __tree_node<__value_type<T, U>, pair<T, U>>,
                        W,
                        _Args0,
                        _Args1,
                    >>::__construct_node(self, __args2, __args2_2)
                );
                let pair { first: __parent, second: __child } =
                    <Self as FindEqual<pair<T, U>>>::__find_equal(self, h.arrow().__get_value());
                let mut r = __static_fancy_pointer_cast::<_, __tree_node<__value_type<T, U>, pair<T, U>>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                pair::with_u1(__tree_iterator::<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>::with___tree_node(r), inserted)
            },
            __args,
            __args_2,
        )
    }

    pub unsafe fn swap(&self, __t: Ptr<Self>) {
        swap_mut(self.__begin_node.p(), __t.__begin_node.p());
        swap_mut(self.__end_node.p(), __t.__end_node.p());
        swap_mut(self.__size.p(), __t.__size.p());
        swap::<T, U>(self.__begin_node.p().cast(), __t.__begin_node.p().cast());
        if self.__size == 0 {
            self.m().__begin_node = self.__end_node_mut();
        } else {
            self.__end_node_mut().__left.m().__parent = self.__end_node_mut();
        }
        if __t.__size == 0 {
            __t.m().__begin_node = __t.__end_node_mut();
        } else {
            __t.__end_node_mut().__left.m().__parent = __t.__end_node_mut();
        }
    }

    pub unsafe fn __find_equal_mut<_Key: Copy>(
        &self,
        __v: Ptr<_Key>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>>
    where
        LazySynthThreeWayComparatorMapValueCompare<
            __map_value_compare<T, pair<T, U>, LessVoid>,
            _Key,
            pair<T, U>,
            __lazy_synth_three_way_comparator<LessVoid, _Key, T>,
        >: CallString<_Key, T, U, ()>,
    {
        let mut nd = self.__root::<__tree_node<__value_type<T, U>, pair<T, U>>>();
        if nd.is_null() {
            let end = self.__end_node_mut();
            return pair::with_u1(end, end.__left.p());
        }
        let mut node_ptr = self.__root_ptr();
        let transparent = __as_transparent(*self.value_comp_mut());
        let comp = LazySynthThreeWayComparatorMapValueCompare::<
            __map_value_compare<T, pair<T, U>, LessVoid>,
            _Key,
            pair<T, U>,
            __lazy_synth_three_way_comparator<LessVoid, _Key, T>,
        >::new(transparent.p());
        loop {
            let comp_res = <LazySynthThreeWayComparatorMapValueCompare<
                __map_value_compare<T, pair<T, U>, LessVoid>,
                _Key,
                pair<T, U>,
                __lazy_synth_three_way_comparator<LessVoid, _Key, T>,
            > as CallString<_Key, T, U, ()>>::call(&comp, *__v, nd.__get_value());
            if comp_res.__less_2() {
                if nd.__left.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__left.p());
                }
                node_ptr = nd.__left.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<__value_type<T, U>, pair<T, U>>>(nd.__left);
            } else if comp_res.__greater_2() {
                if nd.__right.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__right.p());
                }
                node_ptr = nd.__right.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<__value_type<T, U>, pair<T, U>>>(nd.__right);
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __find_equal_mut_pair(
        &self,
        __v: Ptr<pair<T, U>>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>>
    where
        LazySynthThreeWayComparatorMapValueComparePair<
            __map_value_compare<T, pair<T, U>, LessVoid>,
            pair<T, U>,
            __lazy_synth_three_way_comparator<LessVoid, T, T>,
        >: Call<T, U>,
    {
        let mut nd = self.__root::<__tree_node<__value_type<T, U>, pair<T, U>>>();
        if nd.is_null() {
            let end = self.__end_node_mut();
            return pair::with_u1(end, end.__left.p());
        }
        let mut node_ptr = self.__root_ptr();
        let transparent = __as_transparent(*self.value_comp_mut());
        let comp = LazySynthThreeWayComparatorMapValueComparePair::<
            __map_value_compare<T, pair<T, U>, LessVoid>,
            pair<T, U>,
            __lazy_synth_three_way_comparator<LessVoid, T, T>,
        >::new(transparent.p());
        loop {
            let comp_res = <LazySynthThreeWayComparatorMapValueComparePair<
                __map_value_compare<T, pair<T, U>, LessVoid>,
                pair<T, U>,
                __lazy_synth_three_way_comparator<LessVoid, T, T>,
            > as Call<T, U>>::call(&comp, __v, nd.__get_value());
            if comp_res.__less_2() {
                if nd.__left.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__left.p());
                }
                node_ptr = nd.__left.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<__value_type<T, U>, pair<T, U>>>(nd.__left);
            } else if comp_res.__greater_2() {
                if nd.__right.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__right.p());
                }
                node_ptr = nd.__right.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<__value_type<T, U>, pair<T, U>>>(nd.__right);
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __find_equal_mut_pair_3(
        &self,
        __v: Ptr<pair<T, U>>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>>
    where
        __default_three_way_comparator<T>: utility::Call<T, T, ()>,
    {
        let mut nd = self.__root::<__tree_node<__value_type<T, U>, pair<T, U>>>();
        if nd.is_null() {
            let end = self.__end_node_mut();
            return pair::with_u1(end, end.__left.p());
        }
        let mut node_ptr = self.__root_ptr();
        let transparent = __as_transparent(*self.value_comp_mut());
        let comp = LazySynthThreeWayComparatorMapValueComparePair::<
            __map_value_compare<T, pair<T, U>, LessVoid>,
            pair<T, U>,
            __lazy_synth_three_way_comparator<LessVoid, T, T>,
        >::new(transparent.p());
        loop {
            let comp_res = comp.call_3(*__v, *nd.__get_value());
            if comp_res.__less_2() {
                if nd.__left.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__left.p());
                }
                node_ptr = nd.__left.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<__value_type<T, U>, pair<T, U>>>(nd.__left);
            } else if comp_res.__greater_2() {
                if nd.__right.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__right.p());
                }
                node_ptr = nd.__right.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<__value_type<T, U>, pair<T, U>>>(nd.__right);
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __find_equal_tree_const_iterator_value_type___tree_const_iterator<_Key: Copy>(
        &self,
        __hint: __tree_const_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        __dummy: Ptr<Ptr<__tree_node_base>>,
        __v: Ptr<_Key>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>>
    where
        __map_value_compare<T, pair<T, U>, less<T>>:
            CallWithValueUsize<_Key, pair<T, U>> + CallWithValueUsize<pair<T, U>, _Key>,
        Self: FindEqual<_Key>,
    {
        if eq_tree_const_iterator(
            __hint,
            __tree_const_iterator::from___tree_iterator(self.end_mut::<__tree_node<__value_type<T, U>, pair<T, U>>>()),
        ) || <__map_value_compare<T, pair<T, U>, less<T>> as CallWithValueUsize<_Key, pair<T, U>>>::call(
            &self.value_comp_mut(),
            __v,
            __hint.deref(),
        ) {
            // check before
            // __v < *__hint
            let prior = __hint;
            if eq_tree_const_iterator(
                prior,
                __tree_const_iterator::from___tree_iterator(
                    self.begin_mut::<__tree_node<__value_type<T, U>, pair<T, U>>>(),
                ),
            ) || {
                let object = self.value_comp_mut();
                let a = (*prior.dec()).deref();
                <__map_value_compare<T, pair<T, U>, less<T>> as CallWithValueUsize<pair<T, U>, _Key>>::call(
                    &object, a, __v,
                )
            } {
                // *prev(__hint) < __v < *__hint
                if __hint.__ptr.__left.is_null() {
                    return pair::with_u1(__hint.__ptr, __hint.__ptr.__left.p());
                }
                return pair::with_u1(
                    prior.__ptr,
                    __static_fancy_pointer_cast::<_, __tree_node<__value_type<T, U>, pair<T, U>>>(prior.__ptr)
                        .__right
                        .p(),
                );
            }
            // __v <= *prev(__hint)
            return <Self as FindEqual<_Key>>::__find_equal(self, __v);
        }
        if <__map_value_compare<T, pair<T, U>, less<T>> as CallWithValueUsize<pair<T, U>, _Key>>::call(
            &self.value_comp_mut(),
            __hint.deref(),
            __v,
        ) {
            // check after
            // *__hint < __v
            let next = crate::lib::iterator::next(__hint, 1);
            if eq_tree_const_iterator(
                next,
                __tree_const_iterator::from___tree_iterator(
                    self.end_mut::<__tree_node<__value_type<T, U>, pair<T, U>>>(),
                ),
            ) || <__map_value_compare<T, pair<T, U>, less<T>> as CallWithValueUsize<_Key, pair<T, U>>>::call(
                &self.value_comp_mut(),
                __v,
                next.deref(),
            ) {
                // *__hint < __v < *std::next(__hint)
                if __hint.__get_np().__right.is_null() {
                    return pair::with_u1(
                        __hint.__ptr,
                        __static_fancy_pointer_cast::<_, __tree_node<__value_type<T, U>, pair<T, U>>>(__hint.__ptr)
                            .__right
                            .p(),
                    );
                }
                return pair::with_u1(next.__ptr, next.__ptr.__left.p());
            }
            // *next(__hint) <= __v
            return <Self as FindEqual<_Key>>::__find_equal(self, __v);
        }
        // else __v == *__hint
        *__dummy.m() = __static_fancy_pointer_cast::<_, __tree_node_base>(__hint.__ptr);
        pair::with_u1(__hint.__ptr, __dummy)
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_3<_Args0: Copy, _Args1: Copy, V: Copy, W: Copy>(
        &self,
        __args: Ptr<T>,
        __args_2: Ptr<V>,
    ) -> unique_ptr_2<__tree_node<__value_type<T, U>, pair<T, U>>, __tree_node_destructor<W>>
    where
        unique_ptr_2<__tree_node<__value_type<T, U>, pair<T, U>>, __tree_node_destructor<W>>: rt::Destroy,
        allocator_traits<W>: Allocate<W, __tree_node<__value_type<T, U>, pair<T, U>>>,
        pair<T, U>: iterator::New<T, V, _Args0, _Args1>,
    {
        let na = self.__node_alloc_mut::<W>();
        let mut h =
            <unique_ptr_2<__tree_node<__value_type<T, U>, pair<T, U>>, __tree_node_destructor<W>>>::with_ptr_move(
                <allocator_traits<W> as Allocate<W, __tree_node<__value_type<T, U>, pair<T, U>>>>::allocate(na, 1),
                __tree_node_destructor::new(na, false),
            );
        let _h = rt::guard(h.p());
        __construct_at_with_3_args::<_, _, _, _, W, _Args0, _Args1, _>(h.deref(), *na, *__args, *__args_2);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl<T: Copy, U: Copy> __tree<__value_type<T, U>, __map_value_compare<T, pair<T, U>, less<T>>, allocator<pair<T, U>>> {
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __emplace_unique_tuple_tuple_4(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<T>>>,
        __args_3: Ptr<tuple_0>,
    ) -> pair<__tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>, bool>
    where
        unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __lazy_compare_result<LessVoid, T>: Less_3 + Greater_3,
        Self: ConstructNodePiecewiseConstructT<T, U, tuple_1<Ptr<T>>>,
    {
        __try_key_extraction_piecewise_construct_t_2::<T, U>(
            TreeEmplaceUniqueClosure_3::<
                __value_type<T, U>,
                __map_value_compare<T, pair<T, U>, less<T>>,
                allocator<pair<T, U>>,
                tuple_1<Ptr<T>>,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            TreeEmplaceUniqueClosure_4::<
                __value_type<T, U>,
                __map_value_compare<T, pair<T, U>, less<T>>,
                allocator<pair<T, U>>,
                tuple_1<Ptr<T>>,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __emplace_unique_ref<_Args1: Copy>(
        &self,
        __args: Ptr<T>,
        __args_2: Ptr<_Args1>,
    ) -> pair<__tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>, bool>
    where
        unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        Self: FindEqual<T>
            + ConstructNodeU8<
                T,
                Ptr<_Args1>,
                __tree_node<__value_type<T, U>, pair<T, U>>,
                allocator<__tree_node<__value_type<T, U>, pair<T, U>>>,
                Ptr<T>,
                _Args1,
            > + FindEqual<pair<T, U>>,
    {
        __try_key_extraction_closure::<_, _, U, __tree_node<__value_type<T, U>, pair<T, U>>, T, Ptr<_Args1>>(
            move |__key: Ptr<T>,
                  __args2: Ptr<T>,
                  __args2_2: Ptr<_Args1>|
                  -> pair<
                __tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>,
                bool,
            > {
                let pair { first: __parent, second: __child } = <Self as FindEqual<T>>::__find_equal(self, __key);
                let mut r = __static_fancy_pointer_cast::<_, __tree_node<__value_type<T, U>, pair<T, U>>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        unique_ptr_2<
                            __tree_node<__value_type<T, U>, pair<T, U>>,
                            __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
                        >,
                        h = <Self as ConstructNodeU8<
                            T,
                            Ptr<_Args1>,
                            __tree_node<__value_type<T, U>, pair<T, U>>,
                            allocator<__tree_node<__value_type<T, U>, pair<T, U>>>,
                            Ptr<T>,
                            _Args1,
                        >>::__construct_node(self, *__args2, __args2_2)
                    );
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                pair::with_u1(__tree_iterator::<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>::with___tree_node(r), inserted)
            },
            move |__args2: T,
                  __args2_2: Ptr<_Args1>|
                  -> pair<
                __tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>,
                bool,
            > {
                rt::scoped!(
                    unique_ptr_2<
                        __tree_node<__value_type<T, U>, pair<T, U>>,
                        __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
                    >,
                    h = <Self as ConstructNodeU8<
                        T,
                        Ptr<_Args1>,
                        __tree_node<__value_type<T, U>, pair<T, U>>,
                        allocator<__tree_node<__value_type<T, U>, pair<T, U>>>,
                        Ptr<T>,
                        _Args1,
                    >>::__construct_node(self, __args2, __args2_2)
                );
                let pair { first: __parent, second: __child } =
                    <Self as FindEqual<pair<T, U>>>::__find_equal(self, h.arrow().__get_value());
                let mut r = __static_fancy_pointer_cast::<_, __tree_node<__value_type<T, U>, pair<T, U>>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                pair::with_u1(__tree_iterator::<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>::with___tree_node(r), inserted)
            },
            __args,
            __args_2,
        )
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __emplace_unique_tuple_tuple_3(
        &self,
        __args: piecewise_construct_t,
        __args_2: Ptr<tuple_1<Ptr<T>>>,
        __args_3: tuple_0,
    ) -> pair<__tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>, bool>
    where
        unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        Self: FindEqual<T> + FindEqual<pair<T, U>>,
        pair<T, U>: New<T, Ptr<T>>,
    {
        __try_key_extraction_tuple::<
            _,
            _,
            _,
            U,
            __tree_node<__value_type<T, U>, pair<T, U>>,
            piecewise_construct_t,
            tuple_1<Ptr<T>>,
            tuple_0,
        >(
            move |__key: Ptr<T>,
                  __args2: piecewise_construct_t,
                  __args2_2: Ptr<tuple_1<Ptr<T>>>,
                  __args2_3: tuple_0|
                  -> pair<
                __tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>,
                bool,
            > {
                let pair { first: __parent, second: __child } = <Self as FindEqual<T>>::__find_equal(self, __key);
                let mut r = __static_fancy_pointer_cast::<_, __tree_node<__value_type<T, U>, pair<T, U>>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        unique_ptr_2<
                            __tree_node<__value_type<T, U>, pair<T, U>>,
                            __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
                        >,
                        h = self.__construct_node_tuple::<tuple_0, __tree_node<__value_type<T, U>, pair<T, U>>>(
                            __args2, *__args2_2, __args2_3
                        )
                    );
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                pair::with_u1(__tree_iterator::<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>::with___tree_node(r), inserted)
            },
            move |__args2: piecewise_construct_t,
                  __args2_2: tuple_1<Ptr<T>>,
                  __args2_3: tuple_0|
                  -> pair<
                __tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>,
                bool,
            > {
                rt::scoped!(
                    unique_ptr_2<
                        __tree_node<__value_type<T, U>, pair<T, U>>,
                        __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
                    >,
                    h = self.__construct_node_tuple::<tuple_0, __tree_node<__value_type<T, U>, pair<T, U>>>(
                        __args2, __args2_2, __args2_3
                    )
                );
                let pair { first: __parent, second: __child } =
                    <Self as FindEqual<pair<T, U>>>::__find_equal(self, h.arrow().__get_value());
                let mut r = __static_fancy_pointer_cast::<_, __tree_node<__value_type<T, U>, pair<T, U>>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                pair::with_u1(__tree_iterator::<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>::with___tree_node(r), inserted)
            },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __emplace_unique_3<_Args0: Copy, _Args1: Copy, V: Copy>(
        &self,
        __args: Ptr<T>,
        __args_2: Ptr<V>,
    ) -> pair<__tree_iterator<__value_type<T, U>, Ptr<__tree_node_2<__value_type<T, U>, pair<T, U>>>>, bool>
    where
        unique_ptr_2<
            __tree_node_2<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<allocator<__tree_node_2<__value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        Self: FindEqual<T>
            + ConstructNodeU8<
                T,
                V,
                __tree_node_2<__value_type<T, U>, pair<T, U>>,
                allocator<__tree_node_2<__value_type<T, U>, pair<T, U>>>,
                _Args0,
                _Args1,
            > + FindEqual<pair<T, U>>,
    {
        __try_key_extraction_closure::<_, _, U, __tree_node_2<__value_type<T, U>, pair<T, U>>, T, V>(
            move |__key: Ptr<T>,
                  __args2: Ptr<T>,
                  __args2_2: Ptr<V>|
                  -> pair<
                __tree_iterator<__value_type<T, U>, Ptr<__tree_node_2<__value_type<T, U>, pair<T, U>>>>,
                bool,
            > {
                let pair { first: __parent, second: __child } = <Self as FindEqual<T>>::__find_equal(self, __key);
                let mut r = __static_fancy_pointer_cast::<_, __tree_node_2<__value_type<T, U>, pair<T, U>>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        unique_ptr_2<
                            __tree_node_2<__value_type<T, U>, pair<T, U>>,
                            __tree_node_destructor<allocator<__tree_node_2<__value_type<T, U>, pair<T, U>>>>,
                        >,
                        h = <Self as ConstructNodeU8<
                            T,
                            V,
                            __tree_node_2<__value_type<T, U>, pair<T, U>>,
                            allocator<__tree_node_2<__value_type<T, U>, pair<T, U>>>,
                            _Args0,
                            _Args1,
                        >>::__construct_node(self, *__args2, *__args2_2)
                    );
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                pair::with_u1(__tree_iterator::<__value_type<T, U>, Ptr<__tree_node_2<__value_type<T, U>, pair<T, U>>>>::with___tree_node(r), inserted)
            },
            move |__args2: T,
                  __args2_2: V|
                  -> pair<
                __tree_iterator<__value_type<T, U>, Ptr<__tree_node_2<__value_type<T, U>, pair<T, U>>>>,
                bool,
            > {
                rt::scoped!(
                    unique_ptr_2<
                        __tree_node_2<__value_type<T, U>, pair<T, U>>,
                        __tree_node_destructor<allocator<__tree_node_2<__value_type<T, U>, pair<T, U>>>>,
                    >,
                    h = <Self as ConstructNodeU8<
                        T,
                        V,
                        __tree_node_2<__value_type<T, U>, pair<T, U>>,
                        allocator<__tree_node_2<__value_type<T, U>, pair<T, U>>>,
                        _Args0,
                        _Args1,
                    >>::__construct_node(self, __args2, __args2_2)
                );
                let pair { first: __parent, second: __child } =
                    <Self as FindEqual<pair<T, U>>>::__find_equal(self, h.arrow().__get_value());
                let mut r = __static_fancy_pointer_cast::<_, __tree_node_2<__value_type<T, U>, pair<T, U>>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                pair::with_u1(__tree_iterator::<__value_type<T, U>, Ptr<__tree_node_2<__value_type<T, U>, pair<T, U>>>>::with___tree_node(r), inserted)
            },
            __args,
            __args_2,
        )
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __emplace_unique_tuple_tuple_2(
        &self,
        __args: piecewise_construct_t,
        __args_2: Ptr<tuple_1<Ptr<T>>>,
        __args_3: tuple_0,
    ) -> pair<__tree_iterator<__value_type<T, U>, Ptr<__tree_node_2<__value_type<T, U>, pair<T, U>>>>, bool>
    where
        unique_ptr_2<
            __tree_node_2<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<allocator<__tree_node_2<__value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        Self: FindEqual<T> + FindEqual<pair<T, U>>,
        pair<T, U>: New<T, Ptr<T>>,
    {
        __try_key_extraction_tuple::<
            _,
            _,
            _,
            U,
            __tree_node_2<__value_type<T, U>, pair<T, U>>,
            piecewise_construct_t,
            tuple_1<Ptr<T>>,
            tuple_0,
        >(
            move |__key: Ptr<T>,
                  __args2: piecewise_construct_t,
                  __args2_2: Ptr<tuple_1<Ptr<T>>>,
                  __args2_3: tuple_0|
                  -> pair<
                __tree_iterator<__value_type<T, U>, Ptr<__tree_node_2<__value_type<T, U>, pair<T, U>>>>,
                bool,
            > {
                let pair { first: __parent, second: __child } = <Self as FindEqual<T>>::__find_equal(self, __key);
                let mut r = __static_fancy_pointer_cast::<_, __tree_node_2<__value_type<T, U>, pair<T, U>>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        unique_ptr_2<
                            __tree_node_2<__value_type<T, U>, pair<T, U>>,
                            __tree_node_destructor<allocator<__tree_node_2<__value_type<T, U>, pair<T, U>>>>,
                        >,
                        h = self.__construct_node_tuple::<tuple_0, __tree_node_2<__value_type<T, U>, pair<T, U>>>(
                            __args2, *__args2_2, __args2_3
                        )
                    );
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                pair::with_u1(__tree_iterator::<__value_type<T, U>, Ptr<__tree_node_2<__value_type<T, U>, pair<T, U>>>>::with___tree_node(r), inserted)
            },
            move |__args2: piecewise_construct_t,
                  __args2_2: tuple_1<Ptr<T>>,
                  __args2_3: tuple_0|
                  -> pair<
                __tree_iterator<__value_type<T, U>, Ptr<__tree_node_2<__value_type<T, U>, pair<T, U>>>>,
                bool,
            > {
                rt::scoped!(
                    unique_ptr_2<
                        __tree_node_2<__value_type<T, U>, pair<T, U>>,
                        __tree_node_destructor<allocator<__tree_node_2<__value_type<T, U>, pair<T, U>>>>,
                    >,
                    h = self.__construct_node_tuple::<tuple_0, __tree_node_2<__value_type<T, U>, pair<T, U>>>(
                        __args2, __args2_2, __args2_3
                    )
                );
                let pair { first: __parent, second: __child } =
                    <Self as FindEqual<pair<T, U>>>::__find_equal(self, h.arrow().__get_value());
                let mut r = __static_fancy_pointer_cast::<_, __tree_node_2<__value_type<T, U>, pair<T, U>>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                pair::with_u1(__tree_iterator::<__value_type<T, U>, Ptr<__tree_node_2<__value_type<T, U>, pair<T, U>>>>::with___tree_node(r), inserted)
            },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __copy_assign_tree<V: Copy, W: Copy, X: Copy>(&self, __dest: Ptr<V>, __src: Ptr<V>) -> Ptr<V>
    where
        Self: AssignFromTreeString<V, pair<T, U>>
            + AssignValue_2<T, U, Ptr<pair<T, U>>>
            + ConstructFromTree<V, W, X>
            + ConstructNode<W, X, Ptr<pair<T, U>>>,
    {
        <Self as AssignFromTreeString<V, pair<T, U>>>::__assign_from_tree(
            self,
            __dest,
            __src,
            |__lhs: Ptr<pair<T, U>>, __rhs: Ptr<pair<T, U>>| {
                <Self as AssignValue_2<T, U, Ptr<pair<T, U>>>>::__assign_value(__lhs, __rhs);
            },
            move |__nd: Ptr<V>| self.__copy_construct_tree::<V, W, X>(__nd),
        )
    }

    pub unsafe fn __move_assign_value_type(&self, __t: Ptr<Self>, p2: false_type)
    where
        pair<T, U>: memory::Destroy,
    {
        self.destroy_with_nd_3(__static_fancy_pointer_cast::<_, __tree_node<__value_type<T, U>, pair<T, U>>>(
            self.__end_node_mut().__left,
        ));
        self.m().__begin_node = __t.__begin_node;
        self.m().__end_node = __t.__end_node;
        self.__move_assign_alloc(__t);
        self.m().__size = __t.__size;
        self.__begin_node
            .p()
            .cast::<__map_value_compare<T, pair<T, U>, less<T>>>()
            .assign_move(__t.__begin_node.p().cast());
        if self.__size == 0 {
            self.m().__begin_node = self.__end_node_mut();
        } else {
            self.__end_node_mut().__left.m().__parent =
                __static_fancy_pointer_cast_2::<__tree_end_node>(self.__end_node_mut());
            __t.m().__begin_node = __t.__end_node_mut();
            __t.__end_node_mut().m().__left = Ptr::null();
            __t.m().__size = 0;
        }
    }

    /// Find upper_bound place to insert
    /// Set __parent to parent of null leaf
    /// Return reference to null leaf
    pub unsafe fn __find_leaf_high(
        &self,
        __parent: Ptr<Ptr<__tree_end_node>>,
        __v: Ptr<pair<T, U>>,
    ) -> Ptr<Ptr<__tree_node_base>>
    where
        less<T>: small_map::Call<T>,
    {
        let mut nd = self.__root::<__tree_node<__value_type<T, U>, pair<T, U>>>();
        if !nd.is_null() {
            loop {
                if self.value_comp_mut().call_pair(*__v, *nd.__get_value()) {
                    if !nd.__left.is_null() {
                        nd = __static_fancy_pointer_cast::<_, __tree_node<__value_type<T, U>, pair<T, U>>>(nd.__left);
                    } else {
                        *__parent.m() = __static_fancy_pointer_cast::<_, __tree_end_node>(nd);
                        return (*__parent).__left.p();
                    }
                } else if !nd.__right.is_null() {
                    nd = __static_fancy_pointer_cast::<_, __tree_node<__value_type<T, U>, pair<T, U>>>(nd.__right);
                } else {
                    *__parent.m() = __static_fancy_pointer_cast::<_, __tree_end_node>(nd);
                    return nd.__right.p();
                }
            }
        }
        *__parent.m() = self.__end_node_mut();
        (*__parent).__left.p()
    }

    pub unsafe fn __find_leaf_high_ptr___tree_node_base_ptr___tree_end_node_ptr_ref(
        &self,
        __parent: Ptr<Ptr<__tree_end_node>>,
        __v: Ptr<pair<T, U>>,
    ) -> Ptr<Ptr<__tree_node_base>>
    where
        less<T>: small_map::Call<T>,
    {
        let mut nd = self.__root::<__tree_node<__value_type<T, U>, pair<T, U>>>();
        if !nd.is_null() {
            loop {
                if self.value_comp_mut().call(__v, nd.__get_value()) {
                    if !nd.__left.is_null() {
                        nd = __static_fancy_pointer_cast::<_, __tree_node<__value_type<T, U>, pair<T, U>>>(nd.__left);
                    } else {
                        *__parent.m() = __static_fancy_pointer_cast::<_, __tree_end_node>(nd);
                        return (*__parent).__left.p();
                    }
                } else if !nd.__right.is_null() {
                    nd = __static_fancy_pointer_cast::<_, __tree_node<__value_type<T, U>, pair<T, U>>>(nd.__right);
                } else {
                    *__parent.m() = __static_fancy_pointer_cast::<_, __tree_end_node>(nd);
                    return nd.__right.p();
                }
            }
        }
        *__parent.m() = self.__end_node_mut();
        (*__parent).__left.p()
    }

    pub unsafe fn __find_equal_mut_pair_2(
        &self,
        __v: Ptr<pair<T, U>>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>>
    where
        __lazy_compare_result<LessVoid, T>: Less_2 + Greater_2,
    {
        let mut nd = self.__root::<__tree_node<__value_type<T, U>, pair<T, U>>>();
        if nd.is_null() {
            let end = self.__end_node_mut();
            return pair::with_u1(end, end.__left.p());
        }
        let mut node_ptr = self.__root_ptr();
        let transparent = __as_transparent(*self.value_comp_mut());
        let comp = LazySynthThreeWayComparatorMapValueComparePair::<
            __map_value_compare<T, pair<T, U>, LessVoid>,
            pair<T, U>,
            __lazy_synth_three_way_comparator_2<LessVoid, T>,
        >::new(transparent.p());
        loop {
            let comp_res = comp.call(__v, nd.__get_value());
            if <__lazy_compare_result<LessVoid, T> as Less_2>::__less(&comp_res) {
                if nd.__left.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__left.p());
                }
                node_ptr = nd.__left.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<__value_type<T, U>, pair<T, U>>>(nd.__left);
            } else if <__lazy_compare_result<LessVoid, T> as Greater_2>::__greater(&comp_res) {
                if nd.__right.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__right.p());
                }
                node_ptr = nd.__right.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<__value_type<T, U>, pair<T, U>>>(nd.__right);
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __find_equal_mut_pair_4(
        &self,
        __v: Ptr<pair<T, U>>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>>
    where
        __default_three_way_comparator<T>: utility::Call<T, T, ()>,
    {
        let mut nd = self.__root::<__tree_node_2<__value_type<T, U>, pair<T, U>>>();
        if nd.is_null() {
            let end = self.__end_node_mut();
            return pair::with_u1(end, end.__left.p());
        }
        let mut node_ptr = self.__root_ptr();
        let transparent = __as_transparent(*self.value_comp_mut());
        let comp = LazySynthThreeWayComparatorMapValueComparePair::<
            __map_value_compare<T, pair<T, U>, LessVoid>,
            pair<T, U>,
            __lazy_synth_three_way_comparator<LessVoid, T, T>,
        >::new(transparent.p());
        loop {
            let comp_res = comp.call_3(*__v, *nd.__get_value());
            if comp_res.__less_2() {
                if nd.__left.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__left.p());
                }
                node_ptr = nd.__left.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node_2<__value_type<T, U>, pair<T, U>>>(nd.__left);
            } else if comp_res.__greater_2() {
                if nd.__right.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__right.p());
                }
                node_ptr = nd.__right.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node_2<__value_type<T, U>, pair<T, U>>>(nd.__right);
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __find_equal_mut_4<_Key: Copy, V: Copy>(
        &self,
        __v: Ptr<_Key>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>>
    where
        __default_three_way_comparator_2<_Key, T>: utility::Call<Ptr<_Key>, Ptr<T>, V>,
    {
        let mut nd = self.__root::<__tree_node<__value_type<T, U>, pair<T, U>>>();
        if nd.is_null() {
            let end = self.__end_node_mut();
            return pair::with_u1(end, end.__left.p());
        }
        let mut node_ptr = self.__root_ptr();
        let transparent = __as_transparent(*self.value_comp_mut());
        let comp = LazySynthThreeWayComparatorMapValueCompare::<
            __map_value_compare<T, pair<T, U>, LessVoid>,
            _Key,
            pair<T, U>,
            __lazy_synth_three_way_comparator<LessVoid, _Key, T>,
        >::new(transparent.p());
        loop {
            let comp_res = comp.call_3::<Ptr<_Key>, V>(__v, nd.__get_value());
            if comp_res.__less_2() {
                if nd.__left.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__left.p());
                }
                node_ptr = nd.__left.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<__value_type<T, U>, pair<T, U>>>(nd.__left);
            } else if comp_res.__greater_2() {
                if nd.__right.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__right.p());
                }
                node_ptr = nd.__right.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<__value_type<T, U>, pair<T, U>>>(nd.__right);
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __find_equal_mut_pair_5(
        &self,
        __v: Ptr<pair<T, U>>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>>
    where
        LessVoid: utility::CallWithValue<T, Ptr<T>>,
    {
        let mut nd = self.__root::<__tree_node_2<__value_type<T, U>, pair<T, U>>>();
        if nd.is_null() {
            let end = self.__end_node_mut();
            return pair::with_u1(end, end.__left.p());
        }
        let mut node_ptr = self.__root_ptr();
        let transparent = __as_transparent(*self.value_comp_mut());
        let comp = LazySynthThreeWayComparatorMapValueComparePair::<
            __map_value_compare<T, pair<T, U>, LessVoid>,
            pair<T, U>,
            __lazy_synth_three_way_comparator_2<LessVoid, T>,
        >::new(transparent.p());
        loop {
            let comp_res = comp.call(__v, nd.__get_value());
            if comp_res.__less() {
                if nd.__left.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__left.p());
                }
                node_ptr = nd.__left.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node_2<__value_type<T, U>, pair<T, U>>>(nd.__left);
            } else if comp_res.__greater() {
                if nd.__right.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__right.p());
                }
                node_ptr = nd.__right.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node_2<__value_type<T, U>, pair<T, U>>>(nd.__right);
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }

    #[cfg(feature = "torque_base")]
    pub unsafe fn __construct_node_tuple_tuple(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<T>>>,
        __args_3: Ptr<tuple_0>,
    ) -> unique_ptr_2<
        __tree_node<__value_type<T, U>, pair<T, U>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        pair<T, U>: New<T, Ptr<T>>,
    {
        let na: Ptr<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>> =
            self.__node_alloc_mut::<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>();
        let mut h: unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        > = <unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >>::with_ptr_move(allocator_traits::allocate_2(na, 1), __tree_node_destructor::new(na, false));
        let _h = rt::guard(h.p());
        __construct_at_with_4_args_2::<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            Ptr<piecewise_construct_t>,
            tuple_1<Ptr<T>>,
            tuple_0,
            allocator<__tree_node<__value_type<T, U>, pair<T, U>>>,
            piecewise_construct_t,
            tuple_1<Ptr<T>>,
            tuple_0,
            allocator<__tree_node<__value_type<T, U>, pair<T, U>>>,
        >(h.deref(), *na, *__args, *__args_2, *__args_3);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_2<_Args0: Copy, _Args1: Copy, V: Copy, W: Copy, X: Copy>(
        &self,
        __args: V,
        __args_2: W,
    ) -> unique_ptr_2<X, __tree_node_destructor<allocator<X>>>
    where
        unique_ptr_2<X, __tree_node_destructor<allocator<X>>>: rt::Destroy,
        Ptr<X>: ConstructAtStr<allocator<X>, V, W, allocator<X>, _Args0, _Args1, false>,
    {
        let na = self.__node_alloc_mut::<allocator<X>>();
        let mut h = <unique_ptr_2<X, __tree_node_destructor<allocator<X>>>>::with_ptr_move(
            allocator_traits::<allocator<X>>::allocate(na, 1),
            __tree_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        __construct_at_with_3_args::<_, _, _, _, allocator<X>, _Args0, _Args1, false>(h.deref(), *na, __args, __args_2);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "torque_base")]
    pub unsafe fn __construct_node_tuple_tuple_2(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<T>>>,
        __args_3: Ptr<tuple_0>,
    ) -> unique_ptr_2<
        __tree_node<__value_type<T, U>, pair<T, U>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        pair<T, U>: Construct<T, Ptr<T>>,
    {
        let na: Ptr<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>> =
            self.__node_alloc_mut::<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>();
        let mut h: unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        > = <unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >>::with_ptr_move(allocator_traits::allocate_2(na, 1), __tree_node_destructor::new(na, false));
        let _h = rt::guard(h.p());
        __construct_at_tuple_tuple_2(h.deref(), *na, *__args, *__args_2, *__args_3);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __emplace_multi_ref<_Args1: Copy, V: Copy, W: Copy>(
        &self,
        __args: V,
        __args_2: W,
    ) -> __tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>
    where
        unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        Self: ConstructNodeU8<
                V,
                W,
                __tree_node<__value_type<T, U>, pair<T, U>>,
                allocator<__tree_node<__value_type<T, U>, pair<T, U>>>,
                Ptr<T>,
                _Args1,
            > + FindLeafHigh<pair<T, U>>,
    {
        rt::scoped!(
            unique_ptr_2<
                __tree_node<__value_type<T, U>, pair<T, U>>,
                __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
            >,
            h = <Self as ConstructNodeU8<
                V,
                W,
                __tree_node<__value_type<T, U>, pair<T, U>>,
                allocator<__tree_node<__value_type<T, U>, pair<T, U>>>,
                Ptr<T>,
                _Args1,
            >>::__construct_node(self, __args, __args_2)
        );
        let mut parent = Ptr::<__tree_end_node>::null();
        let child = <Self as FindLeafHigh<pair<T, U>>>::__find_leaf_high(self, parent.p(), h.arrow().__get_value());
        self.__insert_node_at(parent, child, __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()));
        __tree_iterator::with___tree_node(__static_fancy_pointer_cast_2(h.release()))
    }
}

impl<T: Copy, U: Copy>
    __tree<__value_type<string, T>, __map_value_compare<string, pair<string, T>, U>, allocator<pair<string, T>>>
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __emplace_unique_str<V: Copy>(
        &self,
        __args: Ptr<pair<Ptr<i8>, V>>,
    ) -> pair<__tree_iterator<__value_type<string, T>, Ptr<__tree_node<__value_type<string, T>, pair<string, T>>>>, bool>
    where
        unique_ptr_2<
            __tree_node<__value_type<string, T>, pair<string, T>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
        >: rt::Destroy,
        Self: FindEqual<string> + ConstructNodeStr<V, T, pair<Ptr<i8>, V>> + FindEqual<pair<string, T>>,
    {
        __try_key_extraction_closure_closure_3::<_, __value_type<string, T>, pair<string, T>>(
            move |__key: Ptr<string>,
                  __args2: Ptr<pair<Ptr<i8>, V>>|
                  -> pair<
                __tree_iterator<__value_type<string, T>, Ptr<__tree_node<__value_type<string, T>, pair<string, T>>>>,
                bool,
            > {
                let pair { first: __parent, second: __child } = <Self as FindEqual<string>>::__find_equal(self, __key);
                let mut r =
                    __static_fancy_pointer_cast::<_, __tree_node<__value_type<string, T>, pair<string, T>>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        unique_ptr_2<
                            __tree_node<__value_type<string, T>, pair<string, T>>,
                            __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
                        >,
                        h = <Self as ConstructNodeStr<V, T, pair<Ptr<i8>, V>>>::__construct_node(self, __args2)
                    );
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                pair::with_u1(
                    __tree_iterator::<
                        __value_type<string, T>,
                        Ptr<__tree_node<__value_type<string, T>, pair<string, T>>>,
                    >::with___tree_node(r),
                    inserted,
                )
            },
            move |__args2: Ptr<pair<Ptr<i8>, V>>| -> pair<
                __tree_iterator<__value_type<string, T>, Ptr<__tree_node<__value_type<string, T>, pair<string, T>>>>,
                bool,
            > {
                rt::scoped!(
                    unique_ptr_2<
                        __tree_node<__value_type<string, T>, pair<string, T>>,
                        __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
                    >,
                    h = <Self as ConstructNodeStr<V, T, pair<Ptr<i8>, V>>>::__construct_node(self, __args2)
                );
                let pair { first: __parent, second: __child } =
                    <Self as FindEqual<pair<string, T>>>::__find_equal(self, h.arrow().__get_value());
                let mut r =
                    __static_fancy_pointer_cast::<_, __tree_node<__value_type<string, T>, pair<string, T>>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                pair::with_u1(
                    __tree_iterator::<
                        __value_type<string, T>,
                        Ptr<__tree_node<__value_type<string, T>, pair<string, T>>>,
                    >::with___tree_node(r),
                    inserted,
                )
            },
            __args,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy>
    __tree_2<
        __value_type<T, U>,
        __map_value_compare<T, pair<T, U>, V>,
        ZoneAllocator<pair<T, U>>,
        ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>,
    >
{
    #[inline]
    pub unsafe fn __emplace_unique_pair(
        &self,
        __args: Ptr<pair<T, U>>,
    ) -> pair<__tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>, bool>
    where
        unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        Self: FindEqualAstRawString<T> + FindEqualAstRawString<pair<T, U>>,
    {
        __try_key_extraction::<
            T,
            pair<T, U>,
            _,
            __value_type<T, U>,
            __tree_node<__value_type<T, U>, pair<T, U>>,
            Ptr<pair<T, U>>,
        >(
            move |__key: Ptr<T>,
                  __args2: Ptr<pair<T, U>>|
                  -> pair<
                __tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>,
                bool,
            > {
                let pair { first: __parent, second: __child } =
                    <Self as FindEqualAstRawString<T>>::__find_equal(self, __key);
                let mut r = __static_fancy_pointer_cast::<_, __tree_node<__value_type<T, U>, pair<T, U>>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        unique_ptr_2<
                            __tree_node<__value_type<T, U>, pair<T, U>>,
                            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
                        >,
                        h = self.__construct_node_pair(__args2)
                    );
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                pair::with_u1(__tree_iterator::<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>::with___tree_node(r), inserted)
            },
            move |__args2: Ptr<pair<T, U>>| -> pair<
                __tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>,
                bool,
            > {
                rt::scoped!(
                    unique_ptr_2<
                        __tree_node<__value_type<T, U>, pair<T, U>>,
                        __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
                    >,
                    h = self.__construct_node_pair(__args2)
                );
                let pair { first: __parent, second: __child } =
                    <Self as FindEqualAstRawString<pair<T, U>>>::__find_equal(self, h.arrow().__get_value());
                let mut r = __static_fancy_pointer_cast::<_, __tree_node<__value_type<T, U>, pair<T, U>>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                pair::with_u1(__tree_iterator::<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>::with___tree_node(r), inserted)
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique<_Args1: Copy, W: Copy, X: Copy>(
        &self,
        __args: Ptr<T>,
        __args_2: Ptr<W>,
    ) -> pair<__tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>, bool>
    where
        unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        Self: FindEqualAstRawString<T> + FindEqualAstRawString<pair<T, U>>,
        pair<T, U>: iterator::New<T, W, Ptr<X>, _Args1>,
    {
        __try_key_extraction_closure::<_, _, U, __tree_node<__value_type<T, U>, pair<T, U>>, Ptr<T>, Ptr<W>>(
            move |__key: Ptr<T>,
                  __args2: Ptr<T>,
                  __args2_2: Ptr<W>|
                  -> pair<
                __tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>,
                bool,
            > {
                let pair { first: __parent, second: __child } =
                    <Self as FindEqualAstRawString<T>>::__find_equal(self, __key);
                let mut r = __static_fancy_pointer_cast::<_, __tree_node<__value_type<T, U>, pair<T, U>>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        unique_ptr_2<
                            __tree_node<__value_type<T, U>, pair<T, U>>,
                            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
                        >,
                        h = self.__construct_node_2::<Ptr<X>, _Args1, _, _>(__args2, __args2_2)
                    );
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                pair::with_u1(__tree_iterator::<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>::with___tree_node(r), inserted)
            },
            move |__args2: Ptr<T>,
                  __args2_2: Ptr<W>|
                  -> pair<
                __tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>,
                bool,
            > {
                rt::scoped!(
                    unique_ptr_2<
                        __tree_node<__value_type<T, U>, pair<T, U>>,
                        __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
                    >,
                    h = self.__construct_node_2::<Ptr<X>, _Args1, _, _>(__args2, __args2_2)
                );
                let pair { first: __parent, second: __child } =
                    <Self as FindEqualAstRawString<pair<T, U>>>::__find_equal(self, h.arrow().__get_value());
                let mut r = __static_fancy_pointer_cast::<_, __tree_node<__value_type<T, U>, pair<T, U>>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                pair::with_u1(__tree_iterator::<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>::with___tree_node(r), inserted)
            },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_pair_2(
        &self,
        __args: Ptr<pair<T, U>>,
    ) -> pair<__tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>, bool>
    where
        unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        Self: FindEqualAstRawString<T> + FindEqualAstRawString<pair<T, U>>,
    {
        __try_key_extraction::<
            T,
            pair<T, U>,
            _,
            __value_type<T, U>,
            __tree_node<__value_type<T, U>, pair<T, U>>,
            Ptr<pair<T, U>>,
        >(
            move |__key: Ptr<T>,
                  __args2: Ptr<pair<T, U>>|
                  -> pair<
                __tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>,
                bool,
            > {
                let pair { first: __parent, second: __child } =
                    <Self as FindEqualAstRawString<T>>::__find_equal(self, __key);
                let mut r = __static_fancy_pointer_cast::<_, __tree_node<__value_type<T, U>, pair<T, U>>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        unique_ptr_2<
                            __tree_node<__value_type<T, U>, pair<T, U>>,
                            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
                        >,
                        h = self.__construct_node_pair_2(__args2)
                    );
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                pair::with_u1(__tree_iterator::<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>::with___tree_node(r), inserted)
            },
            move |__args2: Ptr<pair<T, U>>| -> pair<
                __tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>,
                bool,
            > {
                rt::scoped!(
                    unique_ptr_2<
                        __tree_node<__value_type<T, U>, pair<T, U>>,
                        __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
                    >,
                    h = self.__construct_node_pair_2(__args2)
                );
                let pair { first: __parent, second: __child } =
                    <Self as FindEqualAstRawString<pair<T, U>>>::__find_equal(self, h.arrow().__get_value());
                let mut r = __static_fancy_pointer_cast::<_, __tree_node<__value_type<T, U>, pair<T, U>>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                pair::with_u1(__tree_iterator::<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>::with___tree_node(r), inserted)
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_piecewise_construct_t<_Args2: Copy>(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<T>>>,
        __args_3: Ptr<_Args2>,
    ) -> pair<__tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>, bool>
    where
        unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        Self: FindEqualAstRawString<T> + FindEqualAstRawString<pair<T, U>>,
        Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>: ConstructAtBasicBlock<
                Ptr<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
                piecewise_construct_t,
                tuple_1<Ptr<T>>,
                _Args2,
                Ptr<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
                Ptr<piecewise_construct_t>,
                tuple_1<Ptr<T>>,
                _Args2,
            >,
    {
        __try_key_extraction_tuple::<
            _,
            _,
            _,
            U,
            __tree_node<__value_type<T, U>, pair<T, U>>,
            Ptr<piecewise_construct_t>,
            Ptr<tuple_1<Ptr<T>>>,
            Ptr<_Args2>,
        >(
            move |__key: Ptr<T>,
                  __args2: Ptr<piecewise_construct_t>,
                  __args2_2: Ptr<tuple_1<Ptr<T>>>,
                  __args2_3: Ptr<_Args2>|
                  -> pair<
                __tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>,
                bool,
            > {
                let pair { first: __parent, second: __child } =
                    <Self as FindEqualAstRawString<T>>::__find_equal(self, __key);
                let mut r = __static_fancy_pointer_cast::<_, __tree_node<__value_type<T, U>, pair<T, U>>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        unique_ptr_2<
                            __tree_node<__value_type<T, U>, pair<T, U>>,
                            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
                        >,
                        h = self.__construct_node_piecewise_construct_t::<_Args2>(__args2, __args2_2, __args2_3)
                    );
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                pair::with_u1(__tree_iterator::<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>::with___tree_node(r), inserted)
            },
            move |__args2: Ptr<piecewise_construct_t>,
                  __args2_2: Ptr<tuple_1<Ptr<T>>>,
                  __args2_3: Ptr<_Args2>|
                  -> pair<
                __tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>,
                bool,
            > {
                rt::scoped!(
                    unique_ptr_2<
                        __tree_node<__value_type<T, U>, pair<T, U>>,
                        __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
                    >,
                    h = self.__construct_node_piecewise_construct_t::<_Args2>(__args2, __args2_2, __args2_3)
                );
                let pair { first: __parent, second: __child } =
                    <Self as FindEqualAstRawString<pair<T, U>>>::__find_equal(self, h.arrow().__get_value());
                let mut r = __static_fancy_pointer_cast::<_, __tree_node<__value_type<T, U>, pair<T, U>>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                pair::with_u1(__tree_iterator::<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>::with___tree_node(r), inserted)
            },
            __args,
            __args_2,
            __args_3,
        )
    }

    pub unsafe fn clear(&self) {
        self.destroy_with_nd::<__tree_node<__value_type<T, U>, pair<T, U>>>(
            self.__root::<__tree_node<__value_type<T, U>, pair<T, U>>>(),
        );
        self.m().__size = 0;
        self.m().__begin_node = self.__end_node_mut();
        self.__end_node_mut().m().__left = Ptr::null();
    }

    pub unsafe fn __find_equal_mut_pair_3(
        &self,
        __v: Ptr<pair<T, U>>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>>
    where
        __lazy_compare_result<V, T>: Less + Greater,
    {
        let mut nd = self.__root::<__tree_node<__value_type<T, U>, pair<T, U>>>();
        if nd.is_null() {
            let end = self.__end_node_mut();
            return pair::with_u1(end, end.__left.p());
        }
        let mut node_ptr = self.__root_ptr();
        let transparent = self.value_comp_mut();
        let comp = LazySynthThreeWayComparatorMapValueComparePair::<
            __map_value_compare<T, pair<T, U>, V>,
            pair<T, U>,
            __lazy_synth_three_way_comparator_2<V, T>,
        >::new(transparent);
        loop {
            let comp_res = comp.call(__v, nd.__get_value());
            if <__lazy_compare_result<V, T> as Less>::__less(&comp_res) {
                if nd.__left.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__left.p());
                }
                node_ptr = nd.__left.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<__value_type<T, U>, pair<T, U>>>(nd.__left);
            } else if <__lazy_compare_result<V, T> as Greater>::__greater(&comp_res) {
                if nd.__right.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__right.p());
                }
                node_ptr = nd.__right.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<__value_type<T, U>, pair<T, U>>>(nd.__right);
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __construct_node_pair(
        &self,
        __args: Ptr<pair<T, U>>,
    ) -> unique_ptr_2<
        __tree_node<__value_type<T, U>, pair<T, U>>,
        __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
    {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >>::with_ptr_move(
            allocator_traits::<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>::allocate(na, 1),
            __tree_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        __construct_at_value_type_pair::<_, _, _, _, ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>(
            h.deref(),
            na,
            *__args,
        );
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_pair_2(
        &self,
        __args: Ptr<pair<T, U>>,
    ) -> unique_ptr_2<
        __tree_node<__value_type<T, U>, pair<T, U>>,
        __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
    {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >>::with_ptr_move(
            allocator_traits::<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>::allocate(na, 1),
            __tree_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        __construct_at_value_type_pair::<_, _, _, _, ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>(
            h.deref(),
            na,
            __args,
        );
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl<T: Copy, U: Copy, V: Copy>
    __tree<__value_type<T, U>, __map_value_compare<T, pair<T, U>, V>, allocator<pair<T, U>>>
{
    #[inline]
    pub unsafe fn __emplace_unique_tuple<_Args2: Copy>(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<T>>>,
        __args_3: Ptr<_Args2>,
    ) -> pair<__tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>, bool>
    where
        unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        Self: FindEqual<T> + FindEqual<pair<T, U>>,
        Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>: ConstructAtBasicBlock<
                allocator<__tree_node<__value_type<T, U>, pair<T, U>>>,
                piecewise_construct_t,
                tuple_1<Ptr<T>>,
                _Args2,
                Ptr<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
                Ptr<piecewise_construct_t>,
                tuple_1<Ptr<T>>,
                _Args2,
            >,
    {
        __try_key_extraction_tuple::<
            _,
            _,
            _,
            U,
            __tree_node<__value_type<T, U>, pair<T, U>>,
            Ptr<piecewise_construct_t>,
            Ptr<tuple_1<Ptr<T>>>,
            Ptr<_Args2>,
        >(
            move |__key: Ptr<T>,
                  __args2: Ptr<piecewise_construct_t>,
                  __args2_2: Ptr<tuple_1<Ptr<T>>>,
                  __args2_3: Ptr<_Args2>|
                  -> pair<
                __tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>,
                bool,
            > {
                let pair { first: __parent, second: __child } = <Self as FindEqual<T>>::__find_equal(self, __key);
                let mut r = __static_fancy_pointer_cast::<_, __tree_node<__value_type<T, U>, pair<T, U>>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        unique_ptr_2<
                            __tree_node<__value_type<T, U>, pair<T, U>>,
                            __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
                        >,
                        h = self.__construct_node_tuple_2::<_Args2>(__args2, __args2_2, __args2_3)
                    );
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                pair::with_u1(__tree_iterator::<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>::with___tree_node(r), inserted)
            },
            move |__args2: Ptr<piecewise_construct_t>,
                  __args2_2: Ptr<tuple_1<Ptr<T>>>,
                  __args2_3: Ptr<_Args2>|
                  -> pair<
                __tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>,
                bool,
            > {
                rt::scoped!(
                    unique_ptr_2<
                        __tree_node<__value_type<T, U>, pair<T, U>>,
                        __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
                    >,
                    h = self.__construct_node_tuple_2::<_Args2>(__args2, __args2_2, __args2_3)
                );
                let pair { first: __parent, second: __child } =
                    <Self as FindEqual<pair<T, U>>>::__find_equal(self, h.arrow().__get_value());
                let mut r = __static_fancy_pointer_cast::<_, __tree_node<__value_type<T, U>, pair<T, U>>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                pair::with_u1(__tree_iterator::<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>::with___tree_node(r), inserted)
            },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __emplace_unique_pair(
        &self,
        __args: Ptr<pair<T, U>>,
    ) -> pair<__tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>, bool>
    where
        unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        Self: FindEqual<T>,
        Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>: ConstructAtItem<
                allocator<__tree_node<__value_type<T, U>, pair<T, U>>>,
                Ptr<pair<T, U>>,
                Ptr<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
                pair<T, U>,
            >,
    {
        __try_key_extraction_pair::<T, U, V>(
            TreeEmplaceUniqueClosure::<
                __value_type<T, U>,
                __map_value_compare<T, pair<T, U>, V>,
                allocator<pair<T, U>>,
                pair<T, U>,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            TreeEmplaceUniqueClosure_2::<
                __value_type<T, U>,
                __map_value_compare<T, pair<T, U>, V>,
                allocator<pair<T, U>>,
                pair<T, U>,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            __args,
        )
    }

    pub unsafe fn __move_assign<W: Copy>(&self, __t: Ptr<Self>, p2: false_type)
    where
        __tree_deleter<__value_type<T, U>, __map_value_compare<T, pair<T, U>, V>, allocator<pair<T, U>>, allocator<W>>:
            CallWrapperTypeInfo<W>,
        __map_value_compare<T, pair<T, U>, V>: AssignMove,
    {
        self.destroy_with_nd::<W>(__static_fancy_pointer_cast::<_, W>(self.__end_node_mut().__left));
        self.m().__begin_node = __t.__begin_node;
        self.m().__end_node = __t.__end_node;
        self.__move_assign_alloc(__t);
        self.m().__size = __t.__size;
        <__map_value_compare<T, pair<T, U>, V> as AssignMove>::assign_move(
            &self.__begin_node.p().cast::<__map_value_compare<T, pair<T, U>, V>>(),
            __t.__begin_node.p().cast(),
        );
        if self.__size == 0 {
            self.m().__begin_node = self.__end_node_mut();
        } else {
            self.__end_node_mut().__left.m().__parent = __static_fancy_pointer_cast_2(self.__end_node_mut());
            __t.m().__begin_node = __t.__end_node_mut();
            __t.__end_node_mut().m().__left = Ptr::null();
            __t.m().__size = 0;
        }
    }

    pub unsafe fn __find_equal_mut_pair_6(
        &self,
        __v: Ptr<pair<T, U>>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>>
    where
        __lazy_compare_result<V, T>: Less + Greater,
    {
        let mut nd = self.__root::<__tree_node<__value_type<T, U>, pair<T, U>>>();
        if nd.is_null() {
            let end = self.__end_node_mut();
            return pair::with_u1(end, end.__left.p());
        }
        let mut node_ptr = self.__root_ptr();
        let transparent = self.value_comp_mut();
        let comp = LazySynthThreeWayComparatorMapValueComparePair::<
            __map_value_compare<T, pair<T, U>, V>,
            pair<T, U>,
            __lazy_synth_three_way_comparator_2<V, T>,
        >::new(transparent);
        loop {
            let comp_res = comp.call(__v, nd.__get_value());
            if <__lazy_compare_result<V, T> as Less>::__less(&comp_res) {
                if nd.__left.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__left.p());
                }
                node_ptr = nd.__left.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<__value_type<T, U>, pair<T, U>>>(nd.__left);
            } else if <__lazy_compare_result<V, T> as Greater>::__greater(&comp_res) {
                if nd.__right.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__right.p());
                }
                node_ptr = nd.__right.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<__value_type<T, U>, pair<T, U>>>(nd.__right);
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __construct_node_tuple_2<_Args2: Copy>(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<T>>>,
        __args_3: Ptr<_Args2>,
    ) -> unique_ptr_2<
        __tree_node<__value_type<T, U>, pair<T, U>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>: ConstructAtBasicBlock<
                allocator<__tree_node<__value_type<T, U>, pair<T, U>>>,
                piecewise_construct_t,
                tuple_1<Ptr<T>>,
                _Args2,
                Ptr<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
                Ptr<piecewise_construct_t>,
                tuple_1<Ptr<T>>,
                _Args2,
            >,
    {
        let na = self.__node_alloc_mut::<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>();
        let mut h = <unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >>::with_ptr_move(
            allocator_traits::<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>::allocate(na, 1),
            __tree_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        <Ptr<__tree_node<__value_type<T, U>, pair<T, U>>> as ConstructAtBasicBlock<
            allocator<__tree_node<__value_type<T, U>, pair<T, U>>>,
            piecewise_construct_t,
            tuple_1<Ptr<T>>,
            _Args2,
            Ptr<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
            Ptr<piecewise_construct_t>,
            tuple_1<Ptr<T>>,
            _Args2,
        >>::__construct_at(h.deref(), *na, *__args, *__args_2, *__args_3);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_tuple<_Args2: Copy, W: Copy>(
        &self,
        __args: piecewise_construct_t,
        __args_2: tuple_1<Ptr<T>>,
        __args_3: _Args2,
    ) -> unique_ptr_2<W, __tree_node_destructor<allocator<W>>>
    where
        unique_ptr_2<W, __tree_node_destructor<allocator<W>>>: rt::Destroy,
        Ptr<W>: ConstructAtF64<allocator<W>, piecewise_construct_t, tuple_1<Ptr<T>>, _Args2, allocator<W>, (), ()>,
    {
        let na = self.__node_alloc_mut::<allocator<W>>();
        let mut h = <unique_ptr_2<W, __tree_node_destructor<allocator<W>>>>::with_ptr_move(
            allocator_traits::<allocator<W>>::allocate(na, 1),
            __tree_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        __construct_at_with_4_args::<
            W,
            allocator<W>,
            piecewise_construct_t,
            tuple_1<Ptr<T>>,
            _Args2,
            allocator<W>,
            (),
            (),
        >(h.deref(), *na, __args, __args_2, __args_3);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_pair<W: Copy>(
        &self,
        __args: W,
    ) -> unique_ptr_2<
        __tree_node<__value_type<T, U>, pair<T, U>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        pair<T, U>: NewWithI32<W>,
    {
        let na = self.__node_alloc_mut::<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>();
        let mut h = <unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >>::with_ptr_move(
            allocator_traits::<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>::allocate(na, 1),
            __tree_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        __construct_at_value_type_pair::<_, _, _, _, allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>(
            h.deref(),
            *na,
            __args,
        );
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    __tree_2<
        __value_type<T, U>,
        __map_value_compare<T, pair<T, U>, less<T>>,
        ZoneAllocator<pair<T, U>>,
        ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>,
    >
{
    #[inline]
    pub unsafe fn __emplace_unique_ref(
        &self,
        __args: Ptr<T>,
        __args_2: Ptr<U>,
    ) -> pair<__tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>, bool>
    where
        unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        Self: FindEqualAstRawString<T> + FindEqualAstRawString<pair<T, U>>,
        pair<T, U>: iterator::New<T, Ptr<U>, Ptr<T>, Ptr<U>>,
    {
        __try_key_extraction_closure::<_, _, U, __tree_node<__value_type<T, U>, pair<T, U>>, Ptr<T>, Ptr<U>>(
            move |__key: Ptr<T>,
                  __args2: Ptr<T>,
                  __args2_2: Ptr<U>|
                  -> pair<
                __tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>,
                bool,
            > {
                let pair { first: __parent, second: __child } =
                    <Self as FindEqualAstRawString<T>>::__find_equal(self, __key);
                let mut r = __static_fancy_pointer_cast::<_, __tree_node<__value_type<T, U>, pair<T, U>>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        unique_ptr_2<
                            __tree_node<__value_type<T, U>, pair<T, U>>,
                            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
                        >,
                        h = self.__construct_node_ref(__args2, __args2_2)
                    );
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                pair::with_u1(__tree_iterator::<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>::with___tree_node(r), inserted)
            },
            move |__args2: Ptr<T>,
                  __args2_2: Ptr<U>|
                  -> pair<
                __tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>,
                bool,
            > {
                rt::scoped!(
                    unique_ptr_2<
                        __tree_node<__value_type<T, U>, pair<T, U>>,
                        __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
                    >,
                    h = self.__construct_node_ref(__args2, __args2_2)
                );
                let pair { first: __parent, second: __child } =
                    <Self as FindEqualAstRawString<pair<T, U>>>::__find_equal(self, h.arrow().__get_value());
                let mut r = __static_fancy_pointer_cast::<_, __tree_node<__value_type<T, U>, pair<T, U>>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                pair::with_u1(__tree_iterator::<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>::with___tree_node(r), inserted)
            },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_3(
        &self,
        __args: Ptr<T>,
        __args_2: Ptr<U>,
    ) -> pair<__tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>, bool>
    where
        unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        Self: FindEqualAstRawString<T> + FindEqualAstRawString<pair<T, U>>,
    {
        __try_key_extraction_closure::<_, _, U, __tree_node<__value_type<T, U>, pair<T, U>>, Ptr<T>, Ptr<U>>(
            move |__key: Ptr<T>,
                  __args2: Ptr<T>,
                  __args2_2: Ptr<U>|
                  -> pair<
                __tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>,
                bool,
            > {
                let pair { first: __parent, second: __child } =
                    <Self as FindEqualAstRawString<T>>::__find_equal(self, __key);
                let mut r = __static_fancy_pointer_cast::<_, __tree_node<__value_type<T, U>, pair<T, U>>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        unique_ptr_2<
                            __tree_node<__value_type<T, U>, pair<T, U>>,
                            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
                        >,
                        h = self.__construct_node_3(__args2, __args2_2)
                    );
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                pair::with_u1(__tree_iterator::<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>::with___tree_node(r), inserted)
            },
            move |__args2: Ptr<T>,
                  __args2_2: Ptr<U>|
                  -> pair<
                __tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>,
                bool,
            > {
                rt::scoped!(
                    unique_ptr_2<
                        __tree_node<__value_type<T, U>, pair<T, U>>,
                        __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
                    >,
                    h = self.__construct_node_3(__args2, __args2_2)
                );
                let pair { first: __parent, second: __child } =
                    <Self as FindEqualAstRawString<pair<T, U>>>::__find_equal(self, h.arrow().__get_value());
                let mut r = __static_fancy_pointer_cast::<_, __tree_node<__value_type<T, U>, pair<T, U>>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                pair::with_u1(__tree_iterator::<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>::with___tree_node(r), inserted)
            },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_4(
        &self,
        __args: Ptr<T>,
        __args_2: Ptr<U>,
    ) -> pair<__tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>, bool>
    where
        unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __lazy_compare_result<LessVoid, T>: Less_2 + Greater_2,
    {
        __try_key_extraction_closure::<_, _, U, __tree_node<__value_type<T, U>, pair<T, U>>, Ptr<T>, Ptr<U>>(
            move |__key: Ptr<T>,
                  __args2: Ptr<T>,
                  __args2_2: Ptr<U>|
                  -> pair<
                __tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>,
                bool,
            > {
                let pair { first: __parent, second: __child } = self.__find_equal_mut(__key);
                let mut r = __static_fancy_pointer_cast::<_, __tree_node<__value_type<T, U>, pair<T, U>>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        unique_ptr_2<
                            __tree_node<__value_type<T, U>, pair<T, U>>,
                            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
                        >,
                        h = self.__construct_node_4(__args2, __args2_2)
                    );
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                pair::with_u1(__tree_iterator::<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>::with___tree_node(r), inserted)
            },
            move |__args2: Ptr<T>,
                  __args2_2: Ptr<U>|
                  -> pair<
                __tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>,
                bool,
            > {
                rt::scoped!(
                    unique_ptr_2<
                        __tree_node<__value_type<T, U>, pair<T, U>>,
                        __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
                    >,
                    h = self.__construct_node_4(__args2, __args2_2)
                );
                let pair { first: __parent, second: __child } = self.__find_equal_mut_pair(h.arrow().__get_value());
                let mut r = __static_fancy_pointer_cast::<_, __tree_node<__value_type<T, U>, pair<T, U>>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                pair::with_u1(__tree_iterator::<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>::with___tree_node(r), inserted)
            },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn __copy_construct_tree_value_type___tree_node_ptr(
        &self,
        __src: Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>,
    ) -> Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>
    where
        unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_deleter<
                __value_type<T, U>,
                __map_value_compare<T, pair<T, U>, less<T>>,
                ZoneAllocator<pair<T, U>>,
                ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>,
            >,
        >: rt::Destroy,
        Ptr<pair<T, U>>: ConstructAtChunkSourceChunk<Ptr<pair<T, U>>, Ptr<pair<T, U>>, 0, 0, false>,
    {
        self.__construct_from_tree(__src, move |__val: Ptr<pair<T, U>>| {
            self.__construct_node_5::<Ptr<pair<T, U>>>(__val)
        })
    }

    #[inline]
    pub unsafe fn __assign_from_tree(
        &self,
        __dest: Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>,
        __src: Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>,
        __assign: impl Fn(Ptr<pair<T, U>>, Ptr<pair<T, U>>) + Copy,
        __construct_subtree: impl Fn(
            Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>,
        ) -> Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>
        + Copy,
    ) -> Ptr<__tree_node<__value_type<T, U>, pair<T, U>>> {
        if __src.is_null() {
            self.destroy_with_nd::<__tree_node<__value_type<T, U>, pair<T, U>>>(__dest);
            return Ptr::null();
        }
        __assign(__dest.__get_value(), __src.__get_value());
        __dest.m().__is_black = __src.__is_black;
        // If we already have a left node in the destination tree, reuse it and copy-assign recursively
        if !__dest.__left.is_null() {
            __dest.m().__left = __static_fancy_pointer_cast::<_, __tree_node_base>(self.__assign_from_tree(
                __static_fancy_pointer_cast::<_, __tree_node<__value_type<T, U>, pair<T, U>>>(__dest.__left),
                __static_fancy_pointer_cast::<_, __tree_node<__value_type<T, U>, pair<T, U>>>(__src.__left),
                __assign,
                __construct_subtree,
            ));
            // Otherwise, we must create new nodes; copy-construct from here on
        } else if !__src.__left.is_null() {
            let new_left: Ptr<__tree_node<__value_type<T, U>, pair<T, U>>> = __construct_subtree(
                __static_fancy_pointer_cast::<_, __tree_node<__value_type<T, U>, pair<T, U>>>(__src.__left),
            );
            __dest.m().__left = __static_fancy_pointer_cast::<_, __tree_node_base>(new_left);
            new_left.m().__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(__dest);
        }
        // Identical to the left case above, just for the right nodes
        if !__dest.__right.is_null() {
            __dest.m().__right = __static_fancy_pointer_cast::<_, __tree_node_base>(self.__assign_from_tree(
                __static_fancy_pointer_cast::<_, __tree_node<__value_type<T, U>, pair<T, U>>>(__dest.__right),
                __static_fancy_pointer_cast::<_, __tree_node<__value_type<T, U>, pair<T, U>>>(__src.__right),
                __assign,
                __construct_subtree,
            ));
        } else if !__src.__right.is_null() {
            let new_right: Ptr<__tree_node<__value_type<T, U>, pair<T, U>>> = __construct_subtree(
                __static_fancy_pointer_cast::<_, __tree_node<__value_type<T, U>, pair<T, U>>>(__src.__right),
            );
            __dest.m().__right = __static_fancy_pointer_cast::<_, __tree_node_base>(new_right);
            new_right.m().__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(__dest);
        }
        __dest
    }

    pub unsafe fn assign(&self, __t: Ptr<Self>) -> Ptr<Self>
    where
        Self: AssignValue<T, U, Ptr<pair<T, U>>> + CopyConstructTree<__tree_node<__value_type<T, U>, pair<T, U>>>,
    {
        if self.p() == __t {
            return self.p();
        }
        self.value_comp_mut().assign(__t.value_comp());
        if self.__size != 0 {
            *self.__root_ptr().m() = __static_fancy_pointer_cast::<_, __tree_node_base>(self.__copy_assign_tree(
                self.__root::<__tree_node<__value_type<T, U>, pair<T, U>>>(),
                __t.__root::<__tree_node<__value_type<T, U>, pair<T, U>>>(),
            ));
        } else {
            *self.__root_ptr().m() = __static_fancy_pointer_cast::<_, __tree_node_base>(<Self as CopyConstructTree<
                __tree_node<__value_type<T, U>, pair<T, U>>,
            >>::__copy_construct_tree(
                self,
                __t.__root::<__tree_node<__value_type<T, U>, pair<T, U>>>(),
            ));
            if !self.__root::<__tree_node<__value_type<T, U>, pair<T, U>>>().is_null() {
                self.__root::<__tree_node<__value_type<T, U>, pair<T, U>>>().m().__parent = self.__end_node_mut();
            }
        }
        self.m().__begin_node = if !self.__end_node_mut().__left.is_null() {
            __static_fancy_pointer_cast::<_, __tree_end_node>(__tree_min(self.__end_node_mut().__left))
        } else {
            self.__end_node_mut()
        };
        self.m().__size = __t.size();
        self.p()
    }

    pub unsafe fn __find_equal_mut_pair(
        &self,
        __v: Ptr<pair<T, U>>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>>
    where
        __lazy_compare_result<LessVoid, T>: Less_2 + Greater_2,
    {
        let mut nd = self.__root::<__tree_node<__value_type<T, U>, pair<T, U>>>();
        if nd.is_null() {
            let end = self.__end_node_mut();
            return pair::with_u1(end, end.__left.p());
        }
        let mut node_ptr = self.__root_ptr();
        let transparent = __as_transparent(*self.value_comp_mut());
        let comp = LazySynthThreeWayComparatorMapValueComparePair::<
            __map_value_compare<T, pair<T, U>, LessVoid>,
            pair<T, U>,
            __lazy_synth_three_way_comparator_2<LessVoid, T>,
        >::new(transparent.p());
        loop {
            let comp_res = comp.call(__v, nd.__get_value());
            if <__lazy_compare_result<LessVoid, T> as Less_2>::__less(&comp_res) {
                if nd.__left.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__left.p());
                }
                node_ptr = nd.__left.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<__value_type<T, U>, pair<T, U>>>(nd.__left);
            } else if <__lazy_compare_result<LessVoid, T> as Greater_2>::__greater(&comp_res) {
                if nd.__right.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__right.p());
                }
                node_ptr = nd.__right.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<__value_type<T, U>, pair<T, U>>>(nd.__right);
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __find_equal_mut_pair_4(
        &self,
        __v: Ptr<pair<T, U>>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>>
    where
        __default_three_way_comparator<T>: utility::Call<T, T, ()>,
    {
        let mut nd = self.__root::<__tree_node<__value_type<T, U>, pair<T, U>>>();
        if nd.is_null() {
            let end = self.__end_node_mut();
            return pair::with_u1(end, end.__left.p());
        }
        let mut node_ptr = self.__root_ptr();
        let transparent = __as_transparent(*self.value_comp_mut());
        let comp = LazySynthThreeWayComparatorMapValueComparePair::<
            __map_value_compare<T, pair<T, U>, LessVoid>,
            pair<T, U>,
            __lazy_synth_three_way_comparator<LessVoid, T, T>,
        >::new(transparent.p());
        loop {
            let comp_res = comp.call_3(*__v, *nd.__get_value());
            if comp_res.__less_2() {
                if nd.__left.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__left.p());
                }
                node_ptr = nd.__left.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<__value_type<T, U>, pair<T, U>>>(nd.__left);
            } else if comp_res.__greater_2() {
                if nd.__right.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__right.p());
                }
                node_ptr = nd.__right.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<__value_type<T, U>, pair<T, U>>>(nd.__right);
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __find_equal_mut_pair_2(
        &self,
        __v: Ptr<pair<T, U>>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>>
    where
        LazySynthThreeWayComparatorMapValueComparePair<
            __map_value_compare<T, pair<T, U>, LessVoid>,
            pair<T, U>,
            __lazy_synth_three_way_comparator<LessVoid, T, T>,
        >: Call<T, U>,
    {
        let mut nd = self.__root::<__tree_node<__value_type<T, U>, pair<T, U>>>();
        if nd.is_null() {
            let end = self.__end_node_mut();
            return pair::with_u1(end, end.__left.p());
        }
        let mut node_ptr = self.__root_ptr();
        let transparent = __as_transparent(*self.value_comp_mut());
        let comp = LazySynthThreeWayComparatorMapValueComparePair::<
            __map_value_compare<T, pair<T, U>, LessVoid>,
            pair<T, U>,
            __lazy_synth_three_way_comparator<LessVoid, T, T>,
        >::new(transparent.p());
        loop {
            let comp_res = <LazySynthThreeWayComparatorMapValueComparePair<
                __map_value_compare<T, pair<T, U>, LessVoid>,
                pair<T, U>,
                __lazy_synth_three_way_comparator<LessVoid, T, T>,
            > as Call<T, U>>::call(&comp, __v, nd.__get_value());
            if comp_res.__less_2() {
                if nd.__left.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__left.p());
                }
                node_ptr = nd.__left.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<__value_type<T, U>, pair<T, U>>>(nd.__left);
            } else if comp_res.__greater_2() {
                if nd.__right.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__right.p());
                }
                node_ptr = nd.__right.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<__value_type<T, U>, pair<T, U>>>(nd.__right);
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __construct_node_ref(
        &self,
        __args: Ptr<T>,
        __args_2: Ptr<U>,
    ) -> unique_ptr_2<
        __tree_node<__value_type<T, U>, pair<T, U>>,
        __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        pair<T, U>: iterator::New<T, Ptr<U>, Ptr<T>, Ptr<U>>,
    {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >>::with_ptr_move(
            allocator_traits::<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>::allocate(na, 1),
            __tree_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        __construct_at_with_3_args::<
            _,
            _,
            _,
            _,
            ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>,
            Ptr<T>,
            Ptr<U>,
            _,
        >(h.deref(), na, *__args, __args_2);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_3(
        &self,
        __args: Ptr<T>,
        __args_2: Ptr<U>,
    ) -> unique_ptr_2<
        __tree_node<__value_type<T, U>, pair<T, U>>,
        __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
    {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >>::with_ptr_move(
            allocator_traits::<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>::allocate(na, 1),
            __tree_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        __construct_at_value_type_value_type(h.deref(), na, *__args, __args_2);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_4(
        &self,
        __args: Ptr<T>,
        __args_2: Ptr<U>,
    ) -> unique_ptr_2<
        __tree_node<__value_type<T, U>, pair<T, U>>,
        __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
    {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >>::with_ptr_move(
            allocator_traits::<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>::allocate(na, 1),
            __tree_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        __construct_at_value_type_value_type_2(h.deref(), na, *__args, *__args_2);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TreeI32I32Allocator_2 {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __emplace_unique_tuple_tuple(
        &self,
        __args: piecewise_construct_t,
        __args_2: Ptr<tuple_1<Ptr<i32>>>,
        __args_3: Ptr<tuple_1<Ptr<i32>>>,
    ) -> PairI32ValueTypeI32 {
        __try_key_extraction_tuple::<
            _,
            _,
            _,
            i32,
            TreeNodeI32I32ValueType,
            piecewise_construct_t,
            tuple_1<Ptr<i32>>,
            tuple_1<Ptr<i32>>,
        >(
            move |__key: Ptr<i32>,
                  __args2: piecewise_construct_t,
                  __args2_2: Ptr<tuple_1<Ptr<i32>>>,
                  __args2_3: Ptr<tuple_1<Ptr<i32>>>|
                  -> PairI32ValueTypeI32 {
                let pair { first: __parent, second: __child } = self.__find_equal_mut_7(__key);
                let mut r = __static_fancy_pointer_cast::<_, TreeNodeI32I32ValueType>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>>, h = self.__construct_node_tuple::<tuple_1<Ptr<i32>>, TreeNodeI32I32ValueType>(__args2, *__args2_2, *__args2_3));
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                PairI32ValueTypeI32::with_u1(
                    __tree_iterator::<__value_type<i32, i32>, Ptr<TreeNodeI32I32ValueType>>::with___tree_node(r),
                    inserted,
                )
            },
            move |__args2: piecewise_construct_t,
                  __args2_2: tuple_1<Ptr<i32>>,
                  __args2_3: tuple_1<Ptr<i32>>|
                  -> PairI32ValueTypeI32 {
                rt::scoped!(unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>>, h = self.__construct_node_tuple::<tuple_1<Ptr<i32>>, TreeNodeI32I32ValueType>(__args2, __args2_2, __args2_3));
                let pair { first: __parent, second: __child } = self.__find_equal_mut_pair_4(h.__get_value());
                let mut r = __static_fancy_pointer_cast::<_, TreeNodeI32I32ValueType>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                PairI32ValueTypeI32::with_u1(
                    __tree_iterator::<__value_type<i32, i32>, Ptr<TreeNodeI32I32ValueType>>::with___tree_node(r),
                    inserted,
                )
            },
            __args,
            __args_2,
            __args_3,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy>
    __tree_2<
        __value_type<i32, T>,
        __map_value_compare<i32, pair<i32, T>, less<i32>>,
        ZoneAllocator<pair<i32, T>>,
        ZoneAllocator<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __emplace_unique_i32(
        &self,
        __args: Ptr<i32>,
        __args_2: Ptr<T>,
    ) -> pair<__tree_iterator<__value_type<i32, T>, Ptr<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>>, bool>
    where
        unique_ptr_2<
            __tree_node_2<__value_type<i32, T>, pair<i32, T>>,
            __tree_node_destructor<ZoneAllocator<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>>,
        >: rt::Destroy,
    {
        __try_key_extraction_closure::<_, _, T, __tree_node_2<__value_type<i32, T>, pair<i32, T>>, Ptr<i32>, Ptr<T>>(
            move |__key: Ptr<i32>,
                  __args2: Ptr<i32>,
                  __args2_2: Ptr<T>|
                  -> pair<
                __tree_iterator<__value_type<i32, T>, Ptr<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>>,
                bool,
            > {
                let pair { first: __parent, second: __child } = self.__find_equal_mut(__key);
                let mut r =
                    __static_fancy_pointer_cast::<_, __tree_node_2<__value_type<i32, T>, pair<i32, T>>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        unique_ptr_2<
                            __tree_node_2<__value_type<i32, T>, pair<i32, T>>,
                            __tree_node_destructor<ZoneAllocator<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>>,
                        >,
                        h = self.__construct_node_i32(__args2, __args2_2)
                    );
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                pair::with_u1(__tree_iterator::<__value_type<i32, T>, Ptr<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>>::with___tree_node(r), inserted)
            },
            move |__args2: Ptr<i32>,
                  __args2_2: Ptr<T>|
                  -> pair<
                __tree_iterator<__value_type<i32, T>, Ptr<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>>,
                bool,
            > {
                rt::scoped!(
                    unique_ptr_2<
                        __tree_node_2<__value_type<i32, T>, pair<i32, T>>,
                        __tree_node_destructor<ZoneAllocator<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>>,
                    >,
                    h = self.__construct_node_i32(__args2, __args2_2)
                );
                let pair { first: __parent, second: __child } = self.__find_equal_mut_pair(h.arrow().__get_value());
                let mut r =
                    __static_fancy_pointer_cast::<_, __tree_node_2<__value_type<i32, T>, pair<i32, T>>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                pair::with_u1(__tree_iterator::<__value_type<i32, T>, Ptr<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>>::with___tree_node(r), inserted)
            },
            __args,
            __args_2,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __construct_from_tree(
        &self,
        __src: Ptr<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>,
        __construct: impl Fn(
            Ptr<pair<i32, T>>,
        ) -> unique_ptr_2<
            __tree_node_2<__value_type<i32, T>, pair<i32, T>>,
            __tree_node_destructor<ZoneAllocator<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>>,
        > + Copy,
    ) -> Ptr<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>
    where
        unique_ptr_2<
            __tree_node_2<__value_type<i32, T>, pair<i32, T>>,
            __tree_node_destructor<ZoneAllocator<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>>,
        >: rt::Destroy,
        unique_ptr_2<
            __tree_node_2<__value_type<i32, T>, pair<i32, T>>,
            __tree_deleter<
                __value_type<i32, T>,
                __map_value_compare<i32, pair<i32, T>, less<i32>>,
                ZoneAllocator<pair<i32, T>>,
                ZoneAllocator<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>,
            >,
        >: rt::Destroy,
    {
        if __src.is_null() {
            return Ptr::null();
        }
        rt::scoped!(
            unique_ptr_2<
                __tree_node_2<__value_type<i32, T>, pair<i32, T>>,
                __tree_node_destructor<ZoneAllocator<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>>,
            >,
            new_node = __construct(__src.__get_value())
        );
        rt::scoped!(
            unique_ptr_2<
                __tree_node_2<__value_type<i32, T>, pair<i32, T>>,
                __tree_deleter<
                    __value_type<i32, T>,
                    __map_value_compare<i32, pair<i32, T>, less<i32>>,
                    ZoneAllocator<pair<i32, T>>,
                    ZoneAllocator<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>,
                >,
            >,
            left = <unique_ptr_2<
                __tree_node_2<__value_type<i32, T>, pair<i32, T>>,
                __tree_deleter<
                    __value_type<i32, T>,
                    __map_value_compare<i32, pair<i32, T>, less<i32>>,
                    ZoneAllocator<pair<i32, T>>,
                    ZoneAllocator<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>,
                >,
            >>::with_ptr_move(
                self.__construct_from_tree(
                    __static_fancy_pointer_cast::<_, __tree_node_2<__value_type<i32, T>, pair<i32, T>>>(__src.__left),
                    __construct
                ),
                __tree_deleter::<
                    __value_type<i32, T>,
                    __map_value_compare<i32, pair<i32, T>, less<i32>>,
                    ZoneAllocator<pair<i32, T>>,
                    ZoneAllocator<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>,
                >::new(self.__node_alloc.p())
            )
        );
        let right = self.__construct_from_tree(
            __static_fancy_pointer_cast::<_, __tree_node_2<__value_type<i32, T>, pair<i32, T>>>(__src.__right),
            __construct,
        );
        let new_node_ptr = new_node.release();
        new_node_ptr.m().__is_black = __src.__is_black;
        new_node_ptr.m().__left = __static_fancy_pointer_cast::<_, __tree_node_base>(left.release());
        new_node_ptr.m().__right = __static_fancy_pointer_cast::<_, __tree_node_base>(right);
        if !new_node_ptr.__left.is_null() {
            new_node_ptr.__left.m().__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        if !new_node_ptr.__right.is_null() {
            new_node_ptr.__right.m().__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        new_node_ptr
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __assign_from_tree(
        &self,
        __dest: Ptr<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>,
        __src: Ptr<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>,
        __assign: impl Fn(Ptr<pair<i32, T>>, Ptr<pair<i32, T>>) + Copy,
        __construct_subtree: impl Fn(
            Ptr<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>,
        ) -> Ptr<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>
        + Copy,
    ) -> Ptr<__tree_node_2<__value_type<i32, T>, pair<i32, T>>> {
        if __src.is_null() {
            self.destroy_with_nd_2(__dest);
            return Ptr::null();
        }
        __assign(__dest.__get_value(), __src.__get_value());
        __dest.m().__is_black = __src.__is_black;
        // If we already have a left node in the destination tree, reuse it and copy-assign recursively
        if !__dest.__left.is_null() {
            __dest.m().__left = __static_fancy_pointer_cast::<_, __tree_node_base>(self.__assign_from_tree(
                __static_fancy_pointer_cast::<_, __tree_node_2<__value_type<i32, T>, pair<i32, T>>>(__dest.__left),
                __static_fancy_pointer_cast::<_, __tree_node_2<__value_type<i32, T>, pair<i32, T>>>(__src.__left),
                __assign,
                __construct_subtree,
            ));
            // Otherwise, we must create new nodes; copy-construct from here on
        } else if !__src.__left.is_null() {
            let new_left: Ptr<__tree_node_2<__value_type<i32, T>, pair<i32, T>>> = __construct_subtree(
                __static_fancy_pointer_cast::<_, __tree_node_2<__value_type<i32, T>, pair<i32, T>>>(__src.__left),
            );
            __dest.m().__left = __static_fancy_pointer_cast::<_, __tree_node_base>(new_left);
            new_left.m().__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(__dest);
        }
        // Identical to the left case above, just for the right nodes
        if !__dest.__right.is_null() {
            __dest.m().__right = __static_fancy_pointer_cast::<_, __tree_node_base>(self.__assign_from_tree(
                __static_fancy_pointer_cast::<_, __tree_node_2<__value_type<i32, T>, pair<i32, T>>>(__dest.__right),
                __static_fancy_pointer_cast::<_, __tree_node_2<__value_type<i32, T>, pair<i32, T>>>(__src.__right),
                __assign,
                __construct_subtree,
            ));
        } else if !__src.__right.is_null() {
            let new_right: Ptr<__tree_node_2<__value_type<i32, T>, pair<i32, T>>> = __construct_subtree(
                __static_fancy_pointer_cast::<_, __tree_node_2<__value_type<i32, T>, pair<i32, T>>>(__src.__right),
            );
            __dest.m().__right = __static_fancy_pointer_cast::<_, __tree_node_base>(new_right);
            new_right.m().__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(__dest);
        }
        __dest
    }

    #[cfg(feature = "unittests")]
    pub unsafe fn assign(&self, __t: Ptr<Self>) -> Ptr<Self>
    where
        unique_ptr_2<
            __tree_node_2<__value_type<i32, T>, pair<i32, T>>,
            __tree_node_destructor<ZoneAllocator<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>>,
        >: rt::Destroy,
        unique_ptr_2<
            __tree_node_2<__value_type<i32, T>, pair<i32, T>>,
            __tree_deleter<
                __value_type<i32, T>,
                __map_value_compare<i32, pair<i32, T>, less<i32>>,
                ZoneAllocator<pair<i32, T>>,
                ZoneAllocator<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>,
            >,
        >: rt::Destroy,
    {
        if self.p() == __t {
            return self.p();
        }
        self.value_comp_mut().assign(__t.value_comp());
        if self.__size != 0 {
            *self.__root_ptr().m() = __static_fancy_pointer_cast::<_, __tree_node_base>(self.__copy_assign_tree(
                self.__root::<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>(),
                __t.__root::<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>(),
            ));
        } else {
            *self.__root_ptr().m() = __static_fancy_pointer_cast::<_, __tree_node_base>(
                self.__copy_construct_tree(__t.__root::<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>()),
            );
            if !self.__root::<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>().is_null() {
                self.__root::<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>().m().__parent = self.__end_node_mut();
            }
        }
        self.m().__begin_node = if !self.__end_node_mut().__left.is_null() {
            __static_fancy_pointer_cast::<_, __tree_end_node>(__tree_min(self.__end_node_mut().__left))
        } else {
            self.__end_node_mut()
        };
        self.m().__size = __t.size();
        self.p()
    }

    #[cfg(feature = "unittests")]
    pub unsafe fn __construct_node_i32(
        &self,
        __args: Ptr<i32>,
        __args_2: Ptr<T>,
    ) -> unique_ptr_2<
        __tree_node_2<__value_type<i32, T>, pair<i32, T>>,
        __tree_node_destructor<ZoneAllocator<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>>,
    >
    where
        unique_ptr_2<
            __tree_node_2<__value_type<i32, T>, pair<i32, T>>,
            __tree_node_destructor<ZoneAllocator<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>>,
        >: rt::Destroy,
    {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<
            __tree_node_2<__value_type<i32, T>, pair<i32, T>>,
            __tree_node_destructor<ZoneAllocator<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>>,
        >>::with_ptr_move(
            allocator_traits::<ZoneAllocator<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>>::allocate(na, 1),
            __tree_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        __construct_at_i32::<_, _, ZoneAllocator<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>>(
            h.deref(),
            na,
            *__args,
            *__args_2,
        );
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    __tree_2<
        __value_type<T, U>,
        __map_value_compare<T, pair<T, U>, less<T>>,
        ZoneAllocator<pair<T, U>>,
        ZoneAllocator<__tree_node_2<__value_type<T, U>, pair<T, U>>>,
    >
{
    #[inline]
    pub unsafe fn __emplace_unique<_Args0: Copy, _Args1: Copy, V: Copy>(
        &self,
        __args: Ptr<T>,
        __args_2: Ptr<V>,
    ) -> pair<__tree_iterator<__value_type<T, U>, Ptr<__tree_node_2<__value_type<T, U>, pair<T, U>>>>, bool>
    where
        unique_ptr_2<
            __tree_node_2<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<ZoneAllocator<__tree_node_2<__value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __default_three_way_comparator<T>: utility::Call<T, T, ()>,
        __tree_node_2<__value_type<T, U>, pair<T, U>>: ConstructWithNaMut<
                Ptr<ZoneAllocator<__tree_node_2<__value_type<T, U>, pair<T, U>>>>,
                T,
                V,
                ZoneAllocator<__tree_node_2<__value_type<T, U>, pair<T, U>>>,
                _Args0,
                _Args1,
            >,
    {
        __try_key_extraction_closure::<_, _, U, __tree_node_2<__value_type<T, U>, pair<T, U>>, Ptr<T>, Ptr<V>>(
            move |__key: Ptr<T>,
                  __args2: Ptr<T>,
                  __args2_2: Ptr<V>|
                  -> pair<
                __tree_iterator<__value_type<T, U>, Ptr<__tree_node_2<__value_type<T, U>, pair<T, U>>>>,
                bool,
            > {
                let pair { first: __parent, second: __child } = self.__find_equal_mut(__key);
                let mut r = __static_fancy_pointer_cast::<_, __tree_node_2<__value_type<T, U>, pair<T, U>>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        unique_ptr_2<
                            __tree_node_2<__value_type<T, U>, pair<T, U>>,
                            __tree_node_destructor<ZoneAllocator<__tree_node_2<__value_type<T, U>, pair<T, U>>>>,
                        >,
                        h = self.__construct_node_2::<_Args0, _Args1, _, _>(__args2, __args2_2)
                    );
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                pair::with_u1(__tree_iterator::<__value_type<T, U>, Ptr<__tree_node_2<__value_type<T, U>, pair<T, U>>>>::with___tree_node(r), inserted)
            },
            move |__args2: Ptr<T>,
                  __args2_2: Ptr<V>|
                  -> pair<
                __tree_iterator<__value_type<T, U>, Ptr<__tree_node_2<__value_type<T, U>, pair<T, U>>>>,
                bool,
            > {
                rt::scoped!(
                    unique_ptr_2<
                        __tree_node_2<__value_type<T, U>, pair<T, U>>,
                        __tree_node_destructor<ZoneAllocator<__tree_node_2<__value_type<T, U>, pair<T, U>>>>,
                    >,
                    h = self.__construct_node_2::<_Args0, _Args1, _, _>(__args2, __args2_2)
                );
                let pair { first: __parent, second: __child } = self.__find_equal_mut_pair(h.arrow().__get_value());
                let mut r = __static_fancy_pointer_cast::<_, __tree_node_2<__value_type<T, U>, pair<T, U>>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                pair::with_u1(__tree_iterator::<__value_type<T, U>, Ptr<__tree_node_2<__value_type<T, U>, pair<T, U>>>>::with___tree_node(r), inserted)
            },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_piecewise_construct_t<_Args2: Copy>(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<T>>>,
        __args_3: Ptr<_Args2>,
    ) -> pair<__tree_iterator<__value_type<T, U>, Ptr<__tree_node_2<__value_type<T, U>, pair<T, U>>>>, bool>
    where
        unique_ptr_2<
            __tree_node_2<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<ZoneAllocator<__tree_node_2<__value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __default_three_way_comparator<T>: utility::Call<T, T, ()>,
        __tree_node_2<__value_type<T, U>, pair<T, U>>: ConstructWithNaPiecewiseConstructT<
                Ptr<ZoneAllocator<__tree_node_2<__value_type<T, U>, pair<T, U>>>>,
                T,
                _Args2,
                ZoneAllocator<__tree_node_2<__value_type<T, U>, pair<T, U>>>,
                tuple_1<Ptr<T>>,
            >,
    {
        __try_key_extraction_tuple::<
            _,
            _,
            _,
            U,
            __tree_node_2<__value_type<T, U>, pair<T, U>>,
            Ptr<piecewise_construct_t>,
            Ptr<tuple_1<Ptr<T>>>,
            Ptr<_Args2>,
        >(
            move |__key: Ptr<T>,
                  __args2: Ptr<piecewise_construct_t>,
                  __args2_2: Ptr<tuple_1<Ptr<T>>>,
                  __args2_3: Ptr<_Args2>|
                  -> pair<
                __tree_iterator<__value_type<T, U>, Ptr<__tree_node_2<__value_type<T, U>, pair<T, U>>>>,
                bool,
            > {
                let pair { first: __parent, second: __child } = self.__find_equal_mut(__key);
                let mut r = __static_fancy_pointer_cast::<_, __tree_node_2<__value_type<T, U>, pair<T, U>>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        unique_ptr_2<
                            __tree_node_2<__value_type<T, U>, pair<T, U>>,
                            __tree_node_destructor<ZoneAllocator<__tree_node_2<__value_type<T, U>, pair<T, U>>>>,
                        >,
                        h = self.__construct_node_piecewise_construct_t::<_Args2>(__args2, __args2_2, __args2_3)
                    );
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                pair::with_u1(__tree_iterator::<__value_type<T, U>, Ptr<__tree_node_2<__value_type<T, U>, pair<T, U>>>>::with___tree_node(r), inserted)
            },
            move |__args2: Ptr<piecewise_construct_t>,
                  __args2_2: Ptr<tuple_1<Ptr<T>>>,
                  __args2_3: Ptr<_Args2>|
                  -> pair<
                __tree_iterator<__value_type<T, U>, Ptr<__tree_node_2<__value_type<T, U>, pair<T, U>>>>,
                bool,
            > {
                rt::scoped!(
                    unique_ptr_2<
                        __tree_node_2<__value_type<T, U>, pair<T, U>>,
                        __tree_node_destructor<ZoneAllocator<__tree_node_2<__value_type<T, U>, pair<T, U>>>>,
                    >,
                    h = self.__construct_node_piecewise_construct_t::<_Args2>(__args2, __args2_2, __args2_3)
                );
                let pair { first: __parent, second: __child } = self.__find_equal_mut_pair(h.arrow().__get_value());
                let mut r = __static_fancy_pointer_cast::<_, __tree_node_2<__value_type<T, U>, pair<T, U>>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                pair::with_u1(__tree_iterator::<__value_type<T, U>, Ptr<__tree_node_2<__value_type<T, U>, pair<T, U>>>>::with___tree_node(r), inserted)
            },
            __args,
            __args_2,
            __args_3,
        )
    }

    pub unsafe fn __find_equal_mut_pair(
        &self,
        __v: Ptr<pair<T, U>>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>>
    where
        __default_three_way_comparator<T>: utility::Call<T, T, ()>,
    {
        let mut nd = self.__root::<__tree_node_2<__value_type<T, U>, pair<T, U>>>();
        if nd.is_null() {
            let end = self.__end_node_mut();
            return pair::with_u1(end, end.__left.p());
        }
        let mut node_ptr = self.__root_ptr();
        let transparent = __as_transparent(*self.value_comp_mut());
        let comp = LazySynthThreeWayComparatorMapValueComparePair::<
            __map_value_compare<T, pair<T, U>, LessVoid>,
            pair<T, U>,
            __lazy_synth_three_way_comparator<LessVoid, T, T>,
        >::new(transparent.p());
        loop {
            let comp_res = comp.call_3(*__v, *nd.__get_value());
            if comp_res.__less_2() {
                if nd.__left.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__left.p());
                }
                node_ptr = nd.__left.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node_2<__value_type<T, U>, pair<T, U>>>(nd.__left);
            } else if comp_res.__greater_2() {
                if nd.__right.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__right.p());
                }
                node_ptr = nd.__right.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node_2<__value_type<T, U>, pair<T, U>>>(nd.__right);
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }
}

impl<T: Copy>
    __tree<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, less<string>>,
        allocator<pair<string, T>>,
    >
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __emplace_unique_string_tuple_piecewise_construct_t_2(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<string>>>,
        __args_3: Ptr<tuple_0>,
    ) -> pair<__tree_iterator<__value_type<string, T>, Ptr<__tree_node<__value_type<string, T>, pair<string, T>>>>, bool>
    where
        unique_ptr_2<
            __tree_node<__value_type<string, T>, pair<string, T>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
        >: rt::Destroy,
        T: v8_maybe::New,
    {
        __try_key_extraction_tuple::<
            _,
            _,
            _,
            T,
            __tree_node<__value_type<string, T>, pair<string, T>>,
            Ptr<piecewise_construct_t>,
            Ptr<tuple_1<Ptr<string>>>,
            Ptr<tuple_0>,
        >(
            move |__key: Ptr<string>,
                  __args2: Ptr<piecewise_construct_t>,
                  __args2_2: Ptr<tuple_1<Ptr<string>>>,
                  __args2_3: Ptr<tuple_0>|
                  -> pair<
                __tree_iterator<__value_type<string, T>, Ptr<__tree_node<__value_type<string, T>, pair<string, T>>>>,
                bool,
            > {
                let pair { first: __parent, second: __child } = self.__find_equal_mut_4::<_, ()>(__key);
                let mut r =
                    __static_fancy_pointer_cast::<_, __tree_node<__value_type<string, T>, pair<string, T>>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        unique_ptr_2<
                            __tree_node<__value_type<string, T>, pair<string, T>>,
                            __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
                        >,
                        h = self.__construct_node_string_tuple_piecewise_construct_t_2(__args2, __args2_2, __args2_3)
                    );
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                pair::with_u1(
                    __tree_iterator::<
                        __value_type<string, T>,
                        Ptr<__tree_node<__value_type<string, T>, pair<string, T>>>,
                    >::with___tree_node(r),
                    inserted,
                )
            },
            move |__args2: Ptr<piecewise_construct_t>,
                  __args2_2: Ptr<tuple_1<Ptr<string>>>,
                  __args2_3: Ptr<tuple_0>|
                  -> pair<
                __tree_iterator<__value_type<string, T>, Ptr<__tree_node<__value_type<string, T>, pair<string, T>>>>,
                bool,
            > {
                rt::scoped!(
                    unique_ptr_2<
                        __tree_node<__value_type<string, T>, pair<string, T>>,
                        __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
                    >,
                    h = self.__construct_node_string_tuple_piecewise_construct_t_2(__args2, __args2_2, __args2_3)
                );
                let pair { first: __parent, second: __child } = self.__find_equal_mut_pair(h.arrow().__get_value());
                let mut r =
                    __static_fancy_pointer_cast::<_, __tree_node<__value_type<string, T>, pair<string, T>>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                pair::with_u1(
                    __tree_iterator::<
                        __value_type<string, T>,
                        Ptr<__tree_node<__value_type<string, T>, pair<string, T>>>,
                    >::with___tree_node(r),
                    inserted,
                )
            },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __emplace_unique_4<_Args1: Copy>(
        &self,
        __args: Ptr<string>,
        __args_2: Ptr<T>,
    ) -> pair<__tree_iterator<__value_type<string, T>, Ptr<__tree_node<__value_type<string, T>, pair<string, T>>>>, bool>
    where
        unique_ptr_2<
            __tree_node<__value_type<string, T>, pair<string, T>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
        >: rt::Destroy,
        __tree_node<__value_type<string, T>, pair<string, T>>:
            ConstructWithNaString<T, allocator<__tree_node<__value_type<string, T>, pair<string, T>>>, _Args1>,
    {
        __try_key_extraction_emplace_unique_closure_string(
            TreeEmplaceUniqueClosureStringPair::<
                __value_type<string, T>,
                __map_value_compare<string, pair<string, T>, less<string>>,
                allocator<pair<string, T>>,
                _Args1,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            TreeEmplaceUniqueClosureStringPair_2::<
                __value_type<string, T>,
                __map_value_compare<string, pair<string, T>, less<string>>,
                allocator<pair<string, T>>,
                _Args1,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            __args,
            __args_2,
        )
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __emplace_unique_string_tuple_piecewise_construct_t(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<string>>>,
        __args_3: Ptr<tuple_0>,
    ) -> pair<__tree_iterator<__value_type<string, T>, Ptr<__tree_node<__value_type<string, T>, pair<string, T>>>>, bool>
    where
        unique_ptr_2<
            __tree_node<__value_type<string, T>, pair<string, T>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
        >: rt::Destroy,
        Self: ConstructNodePiecewiseConstructT<string, T, tuple_1<Ptr<string>>>,
    {
        __try_key_extraction_piecewise_construct_t::<
            string,
            TreeEmplaceUniqueClosure_3<
                __value_type<string, T>,
                __map_value_compare<string, pair<string, T>, less<string>>,
                allocator<pair<string, T>>,
                tuple_1<Ptr<string>>,
            >,
            TreeEmplaceUniqueClosure_4<
                __value_type<string, T>,
                __map_value_compare<string, pair<string, T>, less<string>>,
                allocator<pair<string, T>>,
                tuple_1<Ptr<string>>,
            >,
            __tree_iterator<__value_type<string, T>, Ptr<__tree_node<__value_type<string, T>, pair<string, T>>>>,
        >(
            TreeEmplaceUniqueClosure_3::<
                __value_type<string, T>,
                __map_value_compare<string, pair<string, T>, less<string>>,
                allocator<pair<string, T>>,
                tuple_1<Ptr<string>>,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            TreeEmplaceUniqueClosure_4::<
                __value_type<string, T>,
                __map_value_compare<string, pair<string, T>, less<string>>,
                allocator<pair<string, T>>,
                tuple_1<Ptr<string>>,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __emplace_unique_string_pair(
        &self,
        __args: Ptr<pair<string, T>>,
    ) -> pair<__tree_iterator<__value_type<string, T>, Ptr<__tree_node<__value_type<string, T>, pair<string, T>>>>, bool>
    where
        unique_ptr_2<
            __tree_node<__value_type<string, T>, pair<string, T>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
        >: rt::Destroy,
        Ptr<__tree_node<__value_type<string, T>, pair<string, T>>>: ConstructAtItem<
                allocator<__tree_node<__value_type<string, T>, pair<string, T>>>,
                Ptr<pair<string, T>>,
                Ptr<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
                pair<string, T>,
            >,
    {
        __try_key_extraction_string_pair(
            TreeEmplaceUniqueClosure::<
                __value_type<string, T>,
                __map_value_compare<string, pair<string, T>, less<string>>,
                allocator<pair<string, T>>,
                pair<string, T>,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            TreeEmplaceUniqueClosure_2::<
                __value_type<string, T>,
                __map_value_compare<string, pair<string, T>, less<string>>,
                allocator<pair<string, T>>,
                pair<string, T>,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            __args,
        )
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn find_mut_string(
        &self,
        __key: Ptr<string>,
    ) -> __tree_iterator<__value_type<string, T>, Ptr<__tree_node<__value_type<string, T>, pair<string, T>>>> {
        let __match = self.__find_equal_mut_6(__key).second;
        if (*__match).is_null() {
            return self.end_mut::<__tree_node<__value_type<string, T>, pair<string, T>>>();
        }
        __tree_iterator::with___tree_node(__static_fancy_pointer_cast::<
            _,
            __tree_node<__value_type<string, T>, pair<string, T>>,
        >(*__match))
    }

    #[inline]
    pub unsafe fn find_2<_Key: Copy>(
        &self,
        __key: Ptr<_Key>,
    ) -> __tree_const_iterator<__value_type<string, T>, Ptr<__tree_node<__value_type<string, T>, pair<string, T>>>>
    where
        LazySynthThreeWayComparatorMapValueCompare<
            __map_value_compare<string, pair<string, T>, LessVoid>,
            _Key,
            pair<string, T>,
            __lazy_synth_three_way_comparator<LessVoid, _Key, string>,
        >: CallString_2<_Key, T>,
    {
        let __match = self.__find_equal_2::<_Key>(__key).second;
        if (*__match).is_null() {
            return self.end::<__tree_node<__value_type<string, T>, pair<string, T>>>();
        }
        __tree_const_iterator::with___tree_node(__static_fancy_pointer_cast::<
            _,
            __tree_node<__value_type<string, T>, pair<string, T>>,
        >(*__match))
    }

    #[inline]
    pub unsafe fn __find_equal_2<_Key: Copy>(
        &self,
        __v: Ptr<_Key>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>>
    where
        LazySynthThreeWayComparatorMapValueCompare<
            __map_value_compare<string, pair<string, T>, LessVoid>,
            _Key,
            pair<string, T>,
            __lazy_synth_three_way_comparator<LessVoid, _Key, string>,
        >: CallString_2<_Key, T>,
    {
        self.__find_equal_mut_6::<_Key>(__v)
    }

    pub unsafe fn assign_string<U: Copy>(&self, __t: Ptr<Self>) -> Ptr<Self>
    where
        Self: AssignValue_2<string, T, Ptr<pair<string, T>>>
            + ConstructFromTree<__tree_node<__value_type<string, T>, pair<string, T>>, Ptr<pair<string, T>>, U>
            + ConstructNode<Ptr<pair<string, T>>, U, Ptr<pair<string, T>>>,
        pair<string, T>: memory::Destroy,
    {
        if self.p() == __t {
            return self.p();
        }
        self.value_comp_mut().assign(__t.value_comp());
        if self.__size != 0 {
            *self.__root_ptr().m() =
                __static_fancy_pointer_cast::<_, __tree_node_base>(self.__copy_assign_tree::<__tree_node<
                    __value_type<string, T>,
                    pair<string, T>,
                >, Ptr<pair<string, T>>, U>(
                    self.__root::<__tree_node<__value_type<string, T>, pair<string, T>>>(),
                    __t.__root::<__tree_node<__value_type<string, T>, pair<string, T>>>(),
                ));
        } else {
            *self.__root_ptr().m() =
                __static_fancy_pointer_cast::<_, __tree_node_base>(self.__copy_construct_tree::<__tree_node<
                    __value_type<string, T>,
                    pair<string, T>,
                >, Ptr<pair<string, T>>, U>(
                    __t.__root::<__tree_node<__value_type<string, T>, pair<string, T>>>(),
                ));
            if !self.__root::<__tree_node<__value_type<string, T>, pair<string, T>>>().is_null() {
                self.__root::<__tree_node<__value_type<string, T>, pair<string, T>>>().m().__parent =
                    self.__end_node_mut();
            }
        }
        self.m().__begin_node = if !self.__end_node_mut().__left.is_null() {
            __static_fancy_pointer_cast::<_, __tree_end_node>(__tree_min(self.__end_node_mut().__left))
        } else {
            self.__end_node_mut()
        };
        self.m().__size = __t.size();
        self.p()
    }

    pub unsafe fn __find_equal_mut_6<_Key: Copy>(
        &self,
        __v: Ptr<_Key>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>>
    where
        LazySynthThreeWayComparatorMapValueCompare<
            __map_value_compare<string, pair<string, T>, LessVoid>,
            _Key,
            pair<string, T>,
            __lazy_synth_three_way_comparator<LessVoid, _Key, string>,
        >: CallString_2<_Key, T>,
    {
        let mut nd: Ptr<__tree_node<__value_type<string, T>, pair<string, T>>> =
            self.__root::<__tree_node<__value_type<string, T>, pair<string, T>>>();
        if nd.is_null() {
            let end: Ptr<__tree_end_node> = self.__end_node_mut();
            return pair::with_u1(end, end.__left.p());
        }
        let mut node_ptr: Ptr<Ptr<__tree_node_base>> = self.__root_ptr();
        let transparent: __map_value_compare<string, pair<string, T>, LessVoid> =
            __as_transparent(*self.value_comp_mut());
        let comp: LazySynthThreeWayComparatorMapValueCompare<
            __map_value_compare<string, pair<string, T>, LessVoid>,
            _Key,
            pair<string, T>,
            __lazy_synth_three_way_comparator<LessVoid, _Key, string>,
        > = LazySynthThreeWayComparatorMapValueCompare::<
            __map_value_compare<string, pair<string, T>, LessVoid>,
            _Key,
            pair<string, T>,
            __lazy_synth_three_way_comparator<LessVoid, _Key, string>,
        >::new(transparent.p());
        loop {
            let comp_res: __eager_compare_result =
                <LazySynthThreeWayComparatorMapValueCompare<
                    __map_value_compare<string, pair<string, T>, LessVoid>,
                    _Key,
                    pair<string, T>,
                    __lazy_synth_three_way_comparator<LessVoid, _Key, string>,
                > as CallString_2<_Key, T>>::call(&comp, __v, nd.__get_value());
            if comp_res.__less() {
                if nd.__left.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__left.p());
                }
                node_ptr = nd.__left.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<__value_type<string, T>, pair<string, T>>>(nd.__left);
            } else if comp_res.__greater() {
                if nd.__right.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__right.p());
                }
                node_ptr = nd.__right.p();
                nd =
                    __static_fancy_pointer_cast::<_, __tree_node<__value_type<string, T>, pair<string, T>>>(nd.__right);
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_string_tuple_piecewise_construct_t_2(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<string>>>,
        __args_3: Ptr<tuple_0>,
    ) -> unique_ptr_2<
        __tree_node<__value_type<string, T>, pair<string, T>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<string, T>, pair<string, T>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
        >: rt::Destroy,
        T: v8_maybe::New,
    {
        let na = self.__node_alloc_mut::<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>();
        let mut h = <unique_ptr_2<
            __tree_node<__value_type<string, T>, pair<string, T>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
        >>::with_ptr_move(
            allocator_traits::<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>::allocate(na, 1),
            __tree_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        __construct_at_tuple_string_tuple_2(h.deref(), *na, *__args, *__args_2, *__args_3);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "torque_base")]
    pub unsafe fn __construct_node_4<_Args1: Copy>(
        &self,
        __args: Ptr<string>,
        __args_2: Ptr<T>,
    ) -> unique_ptr_2<
        __tree_node<__value_type<string, T>, pair<string, T>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<string, T>, pair<string, T>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
        >: rt::Destroy,
        __tree_node<__value_type<string, T>, pair<string, T>>:
            ConstructWithNaString<T, allocator<__tree_node<__value_type<string, T>, pair<string, T>>>, _Args1>,
    {
        let na: Ptr<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>> =
            self.__node_alloc_mut::<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>();
        let mut h: unique_ptr_2<
            __tree_node<__value_type<string, T>, pair<string, T>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
        > = <unique_ptr_2<
            __tree_node<__value_type<string, T>, pair<string, T>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
        >>::with_ptr_move(allocator_traits::allocate_2(na, 1), __tree_node_destructor::new(na, false));
        let _h = rt::guard(h.p());
        __construct_at_with_3_args_2::<
            __tree_node<__value_type<string, T>, pair<string, T>>,
            Ptr<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
            Ptr<string>,
            _Args1,
            allocator<__tree_node<__value_type<string, T>, pair<string, T>>>,
            Ptr<string>,
            Ptr<T>,
        >(h.deref(), *na, __args, __args_2);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "torque_base")]
    pub unsafe fn __construct_node_string_tuple_piecewise_construct_t(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<string>>>,
        __args_3: Ptr<tuple_0>,
    ) -> unique_ptr_2<
        __tree_node<__value_type<string, T>, pair<string, T>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<string, T>, pair<string, T>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
        >: rt::Destroy,
        T: v8_maybe::New,
    {
        let na: Ptr<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>> =
            self.__node_alloc_mut::<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>();
        let mut h: unique_ptr_2<
            __tree_node<__value_type<string, T>, pair<string, T>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
        > = <unique_ptr_2<
            __tree_node<__value_type<string, T>, pair<string, T>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
        >>::with_ptr_move(allocator_traits::allocate_2(na, 1), __tree_node_destructor::new(na, false));
        let _h = rt::guard(h.p());
        __construct_at_tuple_string_tuple(h.deref(), *na, *__args, *__args_2, *__args_3);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_string_pair(
        &self,
        __args: Ptr<pair<string, T>>,
    ) -> unique_ptr_2<
        __tree_node<__value_type<string, T>, pair<string, T>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<string, T>, pair<string, T>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
        >: rt::Destroy,
    {
        let na = self.__node_alloc_mut::<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>();
        let mut h = <unique_ptr_2<
            __tree_node<__value_type<string, T>, pair<string, T>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
        >>::with_ptr_move(
            allocator_traits::<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>::allocate(na, 1),
            __tree_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        __construct_at_string_value_type_2(h.deref(), *na, __args);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl<T: Copy>
    __tree<
        __value_type<string, string>,
        __map_value_compare<string, pair<string, string>, T>,
        allocator<pair<string, string>>,
    >
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __emplace_unique_tuple_tuple(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<string>>>,
        __args_3: Ptr<tuple_0>,
    ) -> PairStringValueTypeStringBasicString
    where
        Self: FindEqual<string> + ConstructNodePiecewiseConstructTString + FindEqual<pair<string, string>>,
    {
        __try_key_extraction_tuple::<
            _,
            _,
            _,
            string,
            TreeNodeStringConst,
            Ptr<piecewise_construct_t>,
            Ptr<tuple_1<Ptr<string>>>,
            Ptr<tuple_0>,
        >(
            move |__key: Ptr<string>,
                  __args2: Ptr<piecewise_construct_t>,
                  __args2_2: Ptr<tuple_1<Ptr<string>>>,
                  __args2_3: Ptr<tuple_0>|
                  -> PairStringValueTypeStringBasicString {
                let pair { first: __parent, second: __child } = <Self as FindEqual<string>>::__find_equal(self, __key);
                let mut r = __static_fancy_pointer_cast::<_, TreeNodeStringConst>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        UniquePtrStringValueTypeString,
                        h = <Self as ConstructNodePiecewiseConstructTString>::__construct_node(
                            self, __args2, __args2_2, __args2_3
                        )
                    );
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                PairStringValueTypeStringBasicString::with_u1(
                    __tree_iterator::<__value_type<string, string>, Ptr<TreeNodeStringConst>>::with___tree_node(r),
                    inserted,
                )
            },
            move |__args2: Ptr<piecewise_construct_t>,
                  __args2_2: Ptr<tuple_1<Ptr<string>>>,
                  __args2_3: Ptr<tuple_0>|
                  -> PairStringValueTypeStringBasicString {
                rt::scoped!(
                    UniquePtrStringValueTypeString,
                    h = <Self as ConstructNodePiecewiseConstructTString>::__construct_node(
                        self, __args2, __args2_2, __args2_3
                    )
                );
                let pair { first: __parent, second: __child } =
                    <Self as FindEqual<pair<string, string>>>::__find_equal(self, h.__get_value());
                let mut r = __static_fancy_pointer_cast::<_, TreeNodeStringConst>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                PairStringValueTypeStringBasicString::with_u1(
                    __tree_iterator::<__value_type<string, string>, Ptr<TreeNodeStringConst>>::with___tree_node(r),
                    inserted,
                )
            },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl TreeStringBasicStringString {
    #[cfg(feature = "benchmarks")]
    #[inline]
    pub unsafe fn __emplace_unique_string<_Args0: Copy>(
        &self,
        __args: Ptr<string>,
        __args_2: Ptr<string>,
    ) -> PairStringValueTypeStringBasicString
    where
        Self: ConstructNodeString<_Args0>,
    {
        __try_key_extraction_closure::<_, _, string, TreeNodeStringConst, Ptr<string>, Ptr<string>>(
            move |__key: Ptr<string>,
                  __args2: Ptr<string>,
                  __args2_2: Ptr<string>|
                  -> PairStringValueTypeStringBasicString {
                let pair { first: __parent, second: __child } = self.__find_equal_mut_4::<_, ()>(__key);
                let mut r = __static_fancy_pointer_cast::<_, TreeNodeStringConst>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        UniquePtrStringValueTypeString,
                        h = <Self as ConstructNodeString<_Args0>>::__construct_node(self, __args2, __args2_2)
                    );
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                PairStringValueTypeStringBasicString::with_u1(
                    __tree_iterator::<__value_type<string, string>, Ptr<TreeNodeStringConst>>::with___tree_node(r),
                    inserted,
                )
            },
            move |__args2: Ptr<string>, __args2_2: Ptr<string>| -> PairStringValueTypeStringBasicString {
                rt::scoped!(
                    UniquePtrStringValueTypeString,
                    h = <Self as ConstructNodeString<_Args0>>::__construct_node(self, __args2, __args2_2)
                );
                let pair { first: __parent, second: __child } = self.__find_equal_mut_pair(h.__get_value());
                let mut r = __static_fancy_pointer_cast::<_, TreeNodeStringConst>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                PairStringValueTypeStringBasicString::with_u1(
                    __tree_iterator::<__value_type<string, string>, Ptr<TreeNodeStringConst>>::with___tree_node(r),
                    inserted,
                )
            },
            __args,
            __args_2,
        )
    }

    pub unsafe fn __construct_node_string<_Args0: Copy>(
        &self,
        __args: Ptr<pair<string, string>>,
    ) -> UniquePtrStringValueTypeString
    where
        Ptr<pair<string, string>>: ConstructAtChunkSourceChunk<Ptr<pair<string, string>>, _Args0, 0, 0, false>,
    {
        let na = self.__node_alloc_mut::<allocator<TreeNodeStringConst>>();
        let mut h = UniquePtrStringValueTypeString::new(
            allocator_traits::<allocator<TreeNodeStringConst>>::allocate(na, 1),
            __tree_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        __construct_at_with_2_args::<_, _, _, allocator<TreeNodeStringConst>, _Args0>(h.deref(), *na, __args);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_string_2<_Args0: Copy>(
        &self,
        __args: Ptr<pair<string, string>>,
    ) -> UniquePtrStringValueTypeString
    where
        Ptr<TreeNodeStringConst>: ConstructAtItem<
                allocator<TreeNodeStringConst>,
                Ptr<pair<string, string>>,
                Ptr<allocator<TreeNodeStringConst>>,
                _Args0,
            >,
    {
        let na: Ptr<allocator<TreeNodeStringConst>> = self.__node_alloc_mut::<allocator<TreeNodeStringConst>>();
        let mut h: UniquePtrStringValueTypeString = UniquePtrStringValueTypeString::new(
            allocator_traits::allocate_2(na, 1),
            __tree_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        __construct_at_with_2_args_4::<
            TreeNodeStringConst,
            Ptr<allocator<TreeNodeStringConst>>,
            _Args0,
            allocator<TreeNodeStringConst>,
            Ptr<pair<string, string>>,
        >(h.deref(), *na, __args);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy>
    __tree_2<
        __value_type<T, Ptr<U>>,
        __map_value_compare<T, pair<T, Ptr<U>>, V>,
        ZoneAllocator<pair<T, Ptr<U>>>,
        ZoneAllocator<__tree_node<__value_type<T, Ptr<U>>, pair<T, Ptr<U>>>>,
    >
{
    #[inline]
    pub unsafe fn __emplace_unique_2<_Args0: Copy, W: Copy, X: Copy, Y: Copy>(
        &self,
        __args: Ptr<W>,
        __args_2: Ptr<Ptr<X>>,
    ) -> pair<__tree_iterator<__value_type<T, Ptr<U>>, Ptr<__tree_node<__value_type<T, Ptr<U>>, pair<T, Ptr<U>>>>>, bool>
    where
        unique_ptr_2<
            __tree_node<__value_type<T, Ptr<U>>, pair<T, Ptr<U>>>,
            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, Ptr<U>>, pair<T, Ptr<U>>>>>,
        >: rt::Destroy,
        Self: FindEqualAstRawString<T> + FindEqualAstRawString<pair<T, Ptr<U>>>,
        pair<T, Ptr<U>>: iterator::New<W, Ptr<X>, _Args0, Ptr<Y>>,
    {
        __try_key_extraction_closure_2::<
            T,
            W,
            Ptr<X>,
            Ptr<U>,
            __tree_node<__value_type<T, Ptr<U>>, pair<T, Ptr<U>>>,
            _,
            _,
        >(
            move |__key: Ptr<T>,
                  __args2: Ptr<W>,
                  __args2_2: Ptr<Ptr<X>>|
                  -> pair<
                __tree_iterator<__value_type<T, Ptr<U>>, Ptr<__tree_node<__value_type<T, Ptr<U>>, pair<T, Ptr<U>>>>>,
                bool,
            > {
                let pair { first: __parent, second: __child } =
                    <Self as FindEqualAstRawString<T>>::__find_equal(self, __key);
                let mut r =
                    __static_fancy_pointer_cast::<_, __tree_node<__value_type<T, Ptr<U>>, pair<T, Ptr<U>>>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        unique_ptr_2<
                            __tree_node<__value_type<T, Ptr<U>>, pair<T, Ptr<U>>>,
                            __tree_node_destructor<
                                ZoneAllocator<__tree_node<__value_type<T, Ptr<U>>, pair<T, Ptr<U>>>>,
                            >,
                        >,
                        h = self.__construct_node_2::<_Args0, Ptr<Y>, _, _>(__args2, __args2_2)
                    );
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                pair::with_u1(
                    __tree_iterator::<
                        __value_type<T, Ptr<U>>,
                        Ptr<__tree_node<__value_type<T, Ptr<U>>, pair<T, Ptr<U>>>>,
                    >::with___tree_node(r),
                    inserted,
                )
            },
            move |__args2: Ptr<W>,
                  __args2_2: Ptr<Ptr<X>>|
                  -> pair<
                __tree_iterator<__value_type<T, Ptr<U>>, Ptr<__tree_node<__value_type<T, Ptr<U>>, pair<T, Ptr<U>>>>>,
                bool,
            > {
                rt::scoped!(
                    unique_ptr_2<
                        __tree_node<__value_type<T, Ptr<U>>, pair<T, Ptr<U>>>,
                        __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, Ptr<U>>, pair<T, Ptr<U>>>>>,
                    >,
                    h = self.__construct_node_2::<_Args0, Ptr<Y>, _, _>(__args2, __args2_2)
                );
                let pair { first: __parent, second: __child } =
                    <Self as FindEqualAstRawString<pair<T, Ptr<U>>>>::__find_equal(self, h.arrow().__get_value());
                let mut r =
                    __static_fancy_pointer_cast::<_, __tree_node<__value_type<T, Ptr<U>>, pair<T, Ptr<U>>>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                pair::with_u1(
                    __tree_iterator::<
                        __value_type<T, Ptr<U>>,
                        Ptr<__tree_node<__value_type<T, Ptr<U>>, pair<T, Ptr<U>>>>,
                    >::with___tree_node(r),
                    inserted,
                )
            },
            __args,
            __args_2,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TreeI8CharTraitsString {
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __emplace_unique_string<_Args0: Copy>(&self, __args: Ptr<string>) -> PairStringTreeIterator
    where
        Ptr<__tree_node<string, string>>: ConstructAtItem<
                allocator<__tree_node<string, string>>,
                Ptr<string>,
                Ptr<allocator<__tree_node<string, string>>>,
                _Args0,
            >,
    {
        __try_key_extraction_string_2(
            TreeEmplaceUniqueClosure::<string, less<string>, allocator<string>, _Args0> {
                this_: self.p(),
                _of: PhantomData,
            },
            TreeEmplaceUniqueClosure_2::<string, less<string>, allocator<string>, _Args0> {
                this_: self.p(),
                _of: PhantomData,
            },
            __args,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TreeEmplaceUniqueClosure<_Tp, _Compare, _Allocator, _Args0> {
    pub this_: Ptr<__tree<_Tp, _Compare, _Allocator>>,
    pub _of: PhantomData<(_Tp, _Compare, _Allocator, _Args0)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TreeEmplaceUniqueClosure_3<_Tp, _Compare, _Allocator, _Args1> {
    pub this_: Ptr<__tree<_Tp, _Compare, _Allocator>>,
    pub _of: PhantomData<(_Tp, _Compare, _Allocator, _Args1)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TreeEmplaceUniqueClosureStringPair<_Tp, _Compare, _Allocator, _Args1> {
    pub this_: Ptr<__tree<_Tp, _Compare, _Allocator>>,
    pub _of: PhantomData<(_Tp, _Compare, _Allocator, _Args1)>,
}

#[cfg(not(feature = "libv8.so"))]
impl<_Tp: Copy, _Compare: Copy, _Args0: Copy> TreeEmplaceUniqueClosure<_Tp, _Compare, allocator<_Tp>, _Args0> {
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn call_2<T: Copy>(&self, __key: Ptr<_Tp>, __args2: Ptr<_Tp>) -> pair<__tree_iterator<_Tp, Ptr<T>>, bool>
    where
        unique_ptr_2<T, __tree_node_destructor<allocator<T>>>: rt::Destroy,
        __tree<_Tp, _Compare, allocator<_Tp>>: FindEqual<_Tp>,
        Ptr<T>: ConstructAtItem<allocator<T>, _Tp, Ptr<allocator<T>>, _Args0>,
    {
        let pair { first: __parent, second: __child } =
            <__tree<_Tp, _Compare, allocator<_Tp>> as FindEqual<_Tp>>::__find_equal(&self.this_, __key);
        let mut r: Ptr<T> = __static_fancy_pointer_cast::<_, T>(*__child);
        let mut inserted = false;
        if (*__child).is_null() {
            rt::scoped!(unique_ptr_2<T, __tree_node_destructor<allocator<T>>>, h = self.this_.__construct_node_5::<_Args0, _, T>(*__args2));
            self.this_.__insert_node_at(__parent, __child, __static_fancy_pointer_cast::<T, __tree_node_base>(h.get()));
            r = h.release();
            inserted = true;
        }
        pair::with_u1(__tree_iterator::<_Tp, Ptr<T>>::with___tree_node(r), inserted)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, U: Copy>
    TreeEmplaceUniqueClosure_3<
        __value_type<T, U>,
        __map_value_compare<T, pair<T, U>, less<T>>,
        allocator<pair<T, U>>,
        tuple_1<Ptr<T>>,
    >
{
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn call_2(
        &self,
        __key: Ptr<T>,
        __args2: Ptr<piecewise_construct_t>,
        __args2_2: Ptr<tuple_1<Ptr<T>>>,
        __args2_3: Ptr<tuple_0>,
    ) -> pair<__tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>, bool>
    where
        unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __lazy_compare_result<LessVoid, T>: Less_3 + Greater_3,
        __tree<__value_type<T, U>, __map_value_compare<T, pair<T, U>, less<T>>, allocator<pair<T, U>>>:
            ConstructNodePiecewiseConstructT<T, U, tuple_1<Ptr<T>>>,
    {
        let pair { first: __parent, second: __child } = self.this_.__find_equal_mut_8(__key);
        let mut r: Ptr<__tree_node<__value_type<T, U>, pair<T, U>>> =
            __static_fancy_pointer_cast::<_, __tree_node<__value_type<T, U>, pair<T, U>>>(*__child);
        let mut inserted = false;
        if (*__child).is_null() {
            rt::scoped!(unique_ptr_2<__tree_node<__value_type<T, U>, pair<T, U>>, __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>>, h = <__tree<__value_type<T, U>, __map_value_compare<T, pair<T, U>, less<T>>, allocator<pair<T, U>>> as ConstructNodePiecewiseConstructT<T, U, tuple_1<Ptr<T>>>>::__construct_node(&self.this_, __args2, __args2_2, __args2_3));
            self.this_.__insert_node_at(
                __parent,
                __child,
                __static_fancy_pointer_cast::<__tree_node<__value_type<T, U>, pair<T, U>>, __tree_node_base>(h.get()),
            );
            r = h.release();
            inserted = true;
        }
        pair::with_u1(
            __tree_iterator::<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>::with___tree_node(
                r,
            ),
            inserted,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, _Args1: Copy>
    TreeEmplaceUniqueClosureStringPair<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, less<string>>,
        allocator<pair<string, T>>,
        _Args1,
    >
{
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn call(
        &self,
        __key: Ptr<string>,
        __args2: Ptr<string>,
        __args2_2: Ptr<T>,
    ) -> pair<__tree_iterator<__value_type<string, T>, Ptr<__tree_node<__value_type<string, T>, pair<string, T>>>>, bool>
    where
        unique_ptr_2<
            __tree_node<__value_type<string, T>, pair<string, T>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
        >: rt::Destroy,
        __tree_node<__value_type<string, T>, pair<string, T>>:
            ConstructWithNaString<T, allocator<__tree_node<__value_type<string, T>, pair<string, T>>>, _Args1>,
    {
        let pair { first: __parent, second: __child } = self.this_.__find_equal_mut_6(__key);
        let mut r: Ptr<__tree_node<__value_type<string, T>, pair<string, T>>> =
            __static_fancy_pointer_cast::<_, __tree_node<__value_type<string, T>, pair<string, T>>>(*__child);
        let mut inserted = false;
        if (*__child).is_null() {
            rt::scoped!(
                unique_ptr_2<
                    __tree_node<__value_type<string, T>, pair<string, T>>,
                    __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
                >,
                h = self.this_.__construct_node_4::<_Args1>(__args2, __args2_2)
            );
            self.this_.__insert_node_at(
                __parent,
                __child,
                __static_fancy_pointer_cast::<__tree_node<__value_type<string, T>, pair<string, T>>, __tree_node_base>(
                    h.get(),
                ),
            );
            r = h.release();
            inserted = true;
        }
        pair::with_u1(__tree_iterator::<__value_type<string, T>, Ptr<__tree_node<__value_type<string, T>, pair<string, T>>>>::with___tree_node(r), inserted)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy>
    TreeEmplaceUniqueClosure_3<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, less<string>>,
        allocator<pair<string, T>>,
        tuple_1<Ptr<string>>,
    >
{
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn call(
        &self,
        __key: Ptr<string>,
        __args2: Ptr<piecewise_construct_t>,
        __args2_2: Ptr<tuple_1<Ptr<string>>>,
        __args2_3: Ptr<tuple_0>,
    ) -> pair<__tree_iterator<__value_type<string, T>, Ptr<__tree_node<__value_type<string, T>, pair<string, T>>>>, bool>
    where
        unique_ptr_2<
            __tree_node<__value_type<string, T>, pair<string, T>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
        >: rt::Destroy,
        __tree<
            __value_type<string, T>,
            __map_value_compare<string, pair<string, T>, less<string>>,
            allocator<pair<string, T>>,
        >: ConstructNodePiecewiseConstructT<string, T, tuple_1<Ptr<string>>>,
    {
        let pair { first: __parent, second: __child } = self.this_.__find_equal_mut_6(__key);
        let mut r: Ptr<__tree_node<__value_type<string, T>, pair<string, T>>> =
            __static_fancy_pointer_cast::<_, __tree_node<__value_type<string, T>, pair<string, T>>>(*__child);
        let mut inserted = false;
        if (*__child).is_null() {
            rt::scoped!(
                unique_ptr_2<
                    __tree_node<__value_type<string, T>, pair<string, T>>,
                    __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
                >,
                h = <__tree<
                    __value_type<string, T>,
                    __map_value_compare<string, pair<string, T>, less<string>>,
                    allocator<pair<string, T>>,
                > as ConstructNodePiecewiseConstructT<string, T, tuple_1<Ptr<string>>>>::__construct_node(
                    &self.this_,
                    __args2,
                    __args2_2,
                    __args2_3
                )
            );
            self.this_.__insert_node_at(
                __parent,
                __child,
                __static_fancy_pointer_cast::<__tree_node<__value_type<string, T>, pair<string, T>>, __tree_node_base>(
                    h.get(),
                ),
            );
            r = h.release();
            inserted = true;
        }
        pair::with_u1(__tree_iterator::<__value_type<string, T>, Ptr<__tree_node<__value_type<string, T>, pair<string, T>>>>::with___tree_node(r), inserted)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy>
    TreeEmplaceUniqueClosure<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, less<string>>,
        allocator<pair<string, T>>,
        pair<string, T>,
    >
{
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn call_string_pair(
        &self,
        __key: Ptr<string>,
        __args2: Ptr<pair<string, T>>,
    ) -> pair<__tree_iterator<__value_type<string, T>, Ptr<__tree_node<__value_type<string, T>, pair<string, T>>>>, bool>
    where
        unique_ptr_2<
            __tree_node<__value_type<string, T>, pair<string, T>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
        >: rt::Destroy,
        Ptr<__tree_node<__value_type<string, T>, pair<string, T>>>: ConstructAtItem<
                allocator<__tree_node<__value_type<string, T>, pair<string, T>>>,
                Ptr<pair<string, T>>,
                Ptr<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
                pair<string, T>,
            >,
    {
        let pair { first: __parent, second: __child } = self.this_.__find_equal_mut_6(__key);
        let mut r: Ptr<__tree_node<__value_type<string, T>, pair<string, T>>> =
            __static_fancy_pointer_cast::<_, __tree_node<__value_type<string, T>, pair<string, T>>>(*__child);
        let mut inserted = false;
        if (*__child).is_null() {
            rt::scoped!(unique_ptr_2<__tree_node<__value_type<string, T>, pair<string, T>>, __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>>, h = self.this_.__construct_node_5::<pair<string, T>, Ptr<pair<string, T>>, __tree_node<__value_type<string, T>, pair<string, T>>>(__args2));
            self.this_.__insert_node_at(
                __parent,
                __child,
                __static_fancy_pointer_cast::<__tree_node<__value_type<string, T>, pair<string, T>>, __tree_node_base>(
                    h.get(),
                ),
            );
            r = h.release();
            inserted = true;
        }
        pair::with_u1(__tree_iterator::<__value_type<string, T>, Ptr<__tree_node<__value_type<string, T>, pair<string, T>>>>::with___tree_node(r), inserted)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<_Tp: Copy, _Compare: Copy, _Args0: Copy> TreeEmplaceUniqueClosure<_Tp, _Compare, allocator<_Args0>, _Args0> {
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn call<T: Copy>(
        &self,
        __key: Ptr<T>,
        __args2: Ptr<_Args0>,
    ) -> pair<__tree_iterator<_Tp, Ptr<__tree_node<_Tp, _Args0>>>, bool>
    where
        unique_ptr_2<__tree_node<_Tp, _Args0>, __tree_node_destructor<allocator<__tree_node<_Tp, _Args0>>>>:
            rt::Destroy,
        __tree<_Tp, _Compare, allocator<_Args0>>: FindEqual<T>,
        Ptr<__tree_node<_Tp, _Args0>>: ConstructAtItem<
                allocator<__tree_node<_Tp, _Args0>>,
                Ptr<_Args0>,
                Ptr<allocator<__tree_node<_Tp, _Args0>>>,
                _Args0,
            >,
    {
        let pair { first: __parent, second: __child } =
            <__tree<_Tp, _Compare, allocator<_Args0>> as FindEqual<T>>::__find_equal(&self.this_, __key);
        let mut r: Ptr<__tree_node<_Tp, _Args0>> = __static_fancy_pointer_cast::<_, __tree_node<_Tp, _Args0>>(*__child);
        let mut inserted = false;
        if (*__child).is_null() {
            rt::scoped!(
                unique_ptr_2<__tree_node<_Tp, _Args0>, __tree_node_destructor<allocator<__tree_node<_Tp, _Args0>>>>,
                h = self.this_.__construct_node_5::<_Args0, _, __tree_node<_Tp, _Args0>>(__args2)
            );
            self.this_.__insert_node_at(
                __parent,
                __child,
                __static_fancy_pointer_cast::<__tree_node<_Tp, _Args0>, __tree_node_base>(h.get()),
            );
            r = h.release();
            inserted = true;
        }
        pair::with_u1(__tree_iterator::<_Tp, Ptr<__tree_node<_Tp, _Args0>>>::with___tree_node(r), inserted)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<_Args0: Copy> TreeEmplaceUniqueClosure<string, less<string>, allocator<string>, _Args0> {
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn call_string(&self, __key: Ptr<string>, __args2: Ptr<string>) -> PairStringTreeIterator
    where
        Ptr<__tree_node<string, string>>: ConstructAtItem<
                allocator<__tree_node<string, string>>,
                Ptr<string>,
                Ptr<allocator<__tree_node<string, string>>>,
                _Args0,
            >,
    {
        let pair { first: __parent, second: __child } = self.this_.__find_equal_mut_string_basic_string(__key);
        let mut r: Ptr<__tree_node<string, string>> =
            __static_fancy_pointer_cast::<_, __tree_node<string, string>>(*__child);
        let mut inserted = false;
        if (*__child).is_null() {
            rt::scoped!(
                UniquePtrStringTreeNode,
                h = self.this_.__construct_node_5::<_Args0, Ptr<string>, __tree_node<string, string>>(__args2)
            );
            self.this_.__insert_node_at(
                __parent,
                __child,
                __static_fancy_pointer_cast::<__tree_node<string, string>, __tree_node_base>(h.get()),
            );
            r = h.release();
            inserted = true;
        }
        PairStringTreeIterator::with_u1(
            __tree_iterator::<string, Ptr<__tree_node<string, string>>>::with___tree_node(r),
            inserted,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TreeEmplaceUniqueClosure_4<_Tp, _Compare, _Allocator, _Args1> {
    pub this_: Ptr<__tree<_Tp, _Compare, _Allocator>>,
    pub _of: PhantomData<(_Tp, _Compare, _Allocator, _Args1)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TreeEmplaceUniqueClosure_2<_Tp, _Compare, _Allocator, _Args0> {
    pub this_: Ptr<__tree<_Tp, _Compare, _Allocator>>,
    pub _of: PhantomData<(_Tp, _Compare, _Allocator, _Args0)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TreeEmplaceUniqueClosureStringPair_2<_Tp, _Compare, _Allocator, _Args1> {
    pub this_: Ptr<__tree<_Tp, _Compare, _Allocator>>,
    pub _of: PhantomData<(_Tp, _Compare, _Allocator, _Args1)>,
}

impl<T: Copy, _Allocator: Copy>
    __tree<__value_type<usize, T>, __map_value_compare<usize, pair<usize, T>, less<usize>>, _Allocator>
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __emplace_hint_unique_2<_Args0: Copy, _Args1: Copy, U: Copy>(
        &self,
        __p: __tree_const_iterator<__value_type<usize, T>, Ptr<__tree_node<__value_type<usize, T>, pair<usize, T>>>>,
        __args: Ptr<usize>,
        __args_2: Ptr<T>,
    ) -> pair<__tree_iterator<__value_type<usize, T>, Ptr<__tree_node<__value_type<usize, T>, pair<usize, T>>>>, bool>
    where
        unique_ptr_2<__tree_node<__value_type<usize, T>, pair<usize, T>>, __tree_node_destructor<U>>: rt::Destroy,
        Self: FindEqualWithHint<__value_type<usize, T>, pair<usize, T>, usize>
            + ConstructNodeU8<Ptr<usize>, Ptr<T>, __tree_node<__value_type<usize, T>, pair<usize, T>>, U, _Args0, _Args1>
            + FindEqualWithHint<__value_type<usize, T>, pair<usize, T>, pair<usize, T>>,
    {
        __try_key_extraction_closure::<_, _, T, __tree_node<__value_type<usize, T>, pair<usize, T>>, Ptr<usize>, Ptr<T>>(
            move |__key: Ptr<usize>,
                  __args2: Ptr<usize>,
                  __args2_2: Ptr<T>|
                  -> pair<
                __tree_iterator<__value_type<usize, T>, Ptr<__tree_node<__value_type<usize, T>, pair<usize, T>>>>,
                bool,
            > {
                let mut dummy = Ptr::<__tree_node_base>::null();
                let pair { first: __parent, second: __child } = <Self as FindEqualWithHint<
                    __value_type<usize, T>,
                    pair<usize, T>,
                    usize,
                >>::__find_equal(
                    self, __p, dummy.p(), __key
                );
                let mut r =
                    __static_fancy_pointer_cast::<_, __tree_node<__value_type<usize, T>, pair<usize, T>>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        unique_ptr_2<__tree_node<__value_type<usize, T>, pair<usize, T>>, __tree_node_destructor<U>>,
                        h = <Self as ConstructNodeU8<
                            Ptr<usize>,
                            Ptr<T>,
                            __tree_node<__value_type<usize, T>, pair<usize, T>>,
                            U,
                            _Args0,
                            _Args1,
                        >>::__construct_node(self, __args2, __args2_2)
                    );
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                    inserted = true;
                }
                pair::with_u1(__tree_iterator::<__value_type<usize, T>, Ptr<__tree_node<__value_type<usize, T>, pair<usize, T>>>>::with___tree_node(r), inserted)
            },
            move |__args2: Ptr<usize>,
                  __args2_2: Ptr<T>|
                  -> pair<
                __tree_iterator<__value_type<usize, T>, Ptr<__tree_node<__value_type<usize, T>, pair<usize, T>>>>,
                bool,
            > {
                rt::scoped!(
                    unique_ptr_2<__tree_node<__value_type<usize, T>, pair<usize, T>>, __tree_node_destructor<U>>,
                    h = <Self as ConstructNodeU8<
                        Ptr<usize>,
                        Ptr<T>,
                        __tree_node<__value_type<usize, T>, pair<usize, T>>,
                        U,
                        _Args0,
                        _Args1,
                    >>::__construct_node(self, __args2, __args2_2)
                );
                let mut dummy = Ptr::<__tree_node_base>::null();
                let pair { first: __parent, second: __child } = <Self as FindEqualWithHint<
                    __value_type<usize, T>,
                    pair<usize, T>,
                    pair<usize, T>,
                >>::__find_equal(
                    self, __p, dummy.p(), h.arrow().__get_value()
                );
                let mut r =
                    __static_fancy_pointer_cast::<_, __tree_node<__value_type<usize, T>, pair<usize, T>>>(*__child);
                if (*__child).is_null() {
                    self.__insert_node_at(
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(h.get()),
                    );
                    r = h.release();
                }
                pair::with_u1(__tree_iterator::<__value_type<usize, T>, Ptr<__tree_node<__value_type<usize, T>, pair<usize, T>>>>::with___tree_node(r), (*__child).is_null())
            },
            __args,
            __args_2,
        )
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __lower_upper_bound_unique_impl_usize(&self, __v: Ptr<usize>) -> Ptr<__tree_end_node> {
        let mut rt_ = self.__root::<__tree_node<__value_type<usize, T>, pair<usize, T>>>();
        let mut result = self.__end_node();
        let comp = LazySynthThreeWayComparatorMapValueCompare::<
            __map_value_compare<usize, pair<usize, T>, less<usize>>,
            usize,
            pair<usize, T>,
            __lazy_synth_three_way_comparator<less<usize>, usize, usize>,
        >::new(self.value_comp());
        while !rt_.is_null() {
            let comp_res = comp.call::<__default_three_way_comparator<usize>>(*__v, rt_.__get_value());
            if comp_res.__less_2() {
                result = __static_fancy_pointer_cast::<_, __tree_end_node>(rt_);
                rt_ = __static_fancy_pointer_cast::<_, __tree_node<__value_type<usize, T>, pair<usize, T>>>(rt_.__left);
            } else if comp_res.__greater_2() {
                rt_ =
                    __static_fancy_pointer_cast::<_, __tree_node<__value_type<usize, T>, pair<usize, T>>>(rt_.__right);
            } else {
                return if !rt_.__right.is_null() {
                    __static_fancy_pointer_cast::<_, __tree_end_node>(__tree_min(rt_.__right))
                } else {
                    result
                };
            }
        }
        result
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __lower_upper_bound_unique_impl(&self, __v: Ptr<usize>) -> Ptr<__tree_end_node> {
        let mut rt_ = self.__root::<__tree_node<__value_type<usize, T>, pair<usize, T>>>();
        let mut result = self.__end_node();
        let comp = LazySynthThreeWayComparatorMapValueCompare::<
            __map_value_compare<usize, pair<usize, T>, less<usize>>,
            usize,
            pair<usize, T>,
            __lazy_synth_three_way_comparator<less<usize>, usize, usize>,
        >::new(self.value_comp());
        while !rt_.is_null() {
            let comp_res = comp.call_2(*__v, *rt_.__get_value());
            if comp_res.__less_2() {
                result = __static_fancy_pointer_cast::<_, __tree_end_node>(rt_);
                rt_ = __static_fancy_pointer_cast::<_, __tree_node<__value_type<usize, T>, pair<usize, T>>>(rt_.__left);
            } else if comp_res.__greater_2() {
                rt_ =
                    __static_fancy_pointer_cast::<_, __tree_node<__value_type<usize, T>, pair<usize, T>>>(rt_.__right);
            } else {
                return if !rt_.__right.is_null() {
                    __static_fancy_pointer_cast::<_, __tree_end_node>(__tree_min(rt_.__right))
                } else {
                    result
                };
            }
        }
        result
    }
}

impl<T: Copy> __tree<__value_type<T, i32>, __map_value_compare<T, pair<T, i32>, less<T>>, allocator<pair<T, i32>>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __insert_range_unique(&self, mut __first: Ptr<pair<T, i32>>, __last: Ptr<pair<T, i32>>)
    where
        unique_ptr_2<
            __tree_node_2<__value_type<T, i32>, pair<T, i32>>,
            __tree_node_destructor<allocator<__tree_node_2<__value_type<T, i32>, pair<T, i32>>>>,
        >: rt::Destroy,
        less<T>: small_map::Call<T>,
        Self: FindEqual<T> + FindEqual<pair<T, i32>>,
    {
        if __first == __last {
            return;
        }
        if self.__root::<__tree_node_2<__value_type<T, i32>, pair<T, i32>>>().is_null() {
            self.__insert_node_at(self.__end_node_mut(), self.__end_node_mut().__left.p(), __static_fancy_pointer_cast::<_, __tree_node_base>(Ptr::to(&mut rt::scoped(self.__construct_node::<Ptr<pair<T, i32>>, _, __tree_node_2<__value_type<T, i32>, pair<T, i32>>, allocator<__tree_node_2<__value_type<T, i32>, pair<T, i32>>>>(*__first)).0).release()));
            __first = __first.add(1);
        }
        let mut max_node = __static_fancy_pointer_cast::<_, __tree_node_2<__value_type<T, i32>, pair<T, i32>>>(
            __tree_max(__static_fancy_pointer_cast::<_, __tree_node_base>(
                self.__root::<__tree_node_2<__value_type<T, i32>, pair<T, i32>>>(),
            )),
        );
        while __first != __last {
            __try_key_extraction_closure_closure_2::<_, _, pair<T, i32>>(
                {
                    let max_node = max_node.p();
                    move |__key: Ptr<T>, __val: Ptr<pair<T, i32>>| {
                        if self.value_comp_mut().call_value_pair(*(*max_node).__get_value(), *__key) {
                            // __key > __max_node
                            rt::scoped!(unique_ptr_2<__tree_node_2<__value_type<T, i32>, pair<T, i32>>, __tree_node_destructor<allocator<__tree_node_2<__value_type<T, i32>, pair<T, i32>>>>>, nd = self.__construct_node::<Ptr<pair<T, i32>>, _, __tree_node_2<__value_type<T, i32>, pair<T, i32>>, allocator<__tree_node_2<__value_type<T, i32>, pair<T, i32>>>>(*__val));
                            self.__insert_node_at(
                                __static_fancy_pointer_cast::<_, __tree_end_node>(*max_node),
                                (*max_node).__right.p(),
                                __static_fancy_pointer_cast::<_, __tree_node_base>(nd.get()),
                            );
                            *max_node.m() = nd.release();
                        } else {
                            let pair { first: __parent, second: __child } =
                                <Self as FindEqual<T>>::__find_equal(self, __key);
                            if (*__child).is_null() {
                                rt::scoped!(unique_ptr_2<__tree_node_2<__value_type<T, i32>, pair<T, i32>>, __tree_node_destructor<allocator<__tree_node_2<__value_type<T, i32>, pair<T, i32>>>>>, nd = self.__construct_node::<Ptr<pair<T, i32>>, _, __tree_node_2<__value_type<T, i32>, pair<T, i32>>, allocator<__tree_node_2<__value_type<T, i32>, pair<T, i32>>>>(*__val));
                                self.__insert_node_at(
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<_, __tree_node_base>(nd.release()),
                                );
                            }
                        }
                    }
                },
                {
                    let max_node = max_node.p();
                    move |__val: pair<T, i32>| {
                        rt::scoped!(unique_ptr_2<__tree_node_2<__value_type<T, i32>, pair<T, i32>>, __tree_node_destructor<allocator<__tree_node_2<__value_type<T, i32>, pair<T, i32>>>>>, nd = self.__construct_node::<Ptr<pair<T, i32>>, _, __tree_node_2<__value_type<T, i32>, pair<T, i32>>, allocator<__tree_node_2<__value_type<T, i32>, pair<T, i32>>>>(__val));
                        if self.value_comp_mut().call_pair(*(*max_node).__get_value(), *nd.arrow().__get_value()) {
                            // __node > __max_node
                            self.__insert_node_at(
                                __static_fancy_pointer_cast::<_, __tree_end_node>(*max_node),
                                (*max_node).__right.p(),
                                __static_fancy_pointer_cast::<_, __tree_node_base>(nd.get()),
                            );
                            *max_node.m() = nd.release();
                        } else {
                            let pair { first: __parent, second: __child } =
                                <Self as FindEqual<pair<T, i32>>>::__find_equal(self, nd.arrow().__get_value());
                            if (*__child).is_null() {
                                self.__insert_node_at(
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<_, __tree_node_base>(nd.release()),
                                );
                            }
                        }
                    }
                },
                __first,
            );
            __first = __first.add(1);
        }
    }

    #[inline]
    pub unsafe fn __assign_value(__lhs: Ptr<pair<T, i32>>, __rhs: Ptr<pair<T, i32>>) {
        // This is technically UB, since the object was constructed as `const`.
        // Clang doesn't optimize on this currently though.
        __lhs.m().first = __rhs.first;
        __lhs.m().second = __rhs.second;
    }

    #[inline]
    pub unsafe fn __assign_from_tree_value_type___tree_node_ptr(
        &self,
        __dest: Ptr<__tree_node_2<__value_type<T, i32>, pair<T, i32>>>,
        __src: Ptr<__tree_node_2<__value_type<T, i32>, pair<T, i32>>>,
        __assign: impl Fn(Ptr<pair<T, i32>>, Ptr<pair<T, i32>>) + Copy,
        __construct_subtree: impl Fn(
            Ptr<__tree_node_2<__value_type<T, i32>, pair<T, i32>>>,
        ) -> Ptr<__tree_node_2<__value_type<T, i32>, pair<T, i32>>>
        + Copy,
    ) -> Ptr<__tree_node_2<__value_type<T, i32>, pair<T, i32>>> {
        if __src.is_null() {
            self.destroy_with_nd::<__tree_node_2<__value_type<T, i32>, pair<T, i32>>>(__dest);
            return Ptr::null();
        }
        __assign(__dest.__get_value(), __src.__get_value());
        __dest.m().__is_black = __src.__is_black;
        // If we already have a left node in the destination tree, reuse it and copy-assign recursively
        if !__dest.__left.is_null() {
            __dest.m().__left =
                __static_fancy_pointer_cast::<_, __tree_node_base>(self.__assign_from_tree_value_type___tree_node_ptr(
                    __static_fancy_pointer_cast::<_, __tree_node_2<__value_type<T, i32>, pair<T, i32>>>(__dest.__left),
                    __static_fancy_pointer_cast::<_, __tree_node_2<__value_type<T, i32>, pair<T, i32>>>(__src.__left),
                    __assign,
                    __construct_subtree,
                ));
            // Otherwise, we must create new nodes; copy-construct from here on
        } else if !__src.__left.is_null() {
            let new_left: Ptr<__tree_node_2<__value_type<T, i32>, pair<T, i32>>> = __construct_subtree(
                __static_fancy_pointer_cast::<_, __tree_node_2<__value_type<T, i32>, pair<T, i32>>>(__src.__left),
            );
            __dest.m().__left = __static_fancy_pointer_cast::<_, __tree_node_base>(new_left);
            new_left.m().__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(__dest);
        }
        // Identical to the left case above, just for the right nodes
        if !__dest.__right.is_null() {
            __dest.m().__right =
                __static_fancy_pointer_cast::<_, __tree_node_base>(self.__assign_from_tree_value_type___tree_node_ptr(
                    __static_fancy_pointer_cast::<_, __tree_node_2<__value_type<T, i32>, pair<T, i32>>>(__dest.__right),
                    __static_fancy_pointer_cast::<_, __tree_node_2<__value_type<T, i32>, pair<T, i32>>>(__src.__right),
                    __assign,
                    __construct_subtree,
                ));
        } else if !__src.__right.is_null() {
            let new_right: Ptr<__tree_node_2<__value_type<T, i32>, pair<T, i32>>> = __construct_subtree(
                __static_fancy_pointer_cast::<_, __tree_node_2<__value_type<T, i32>, pair<T, i32>>>(__src.__right),
            );
            __dest.m().__right = __static_fancy_pointer_cast::<_, __tree_node_base>(new_right);
            new_right.m().__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(__dest);
        }
        __dest
    }

    pub unsafe fn assign(&self, __t: Ptr<Self>) -> Ptr<Self>
    where
        unique_ptr_2<
            __tree_node_2<__value_type<T, i32>, pair<T, i32>>,
            __tree_node_destructor<allocator<__tree_node_2<__value_type<T, i32>, pair<T, i32>>>>,
        >: rt::Destroy,
        Self: ConstructFromTree<
                __tree_node_2<__value_type<T, i32>, pair<T, i32>>,
                pair<T, i32>,
                unique_ptr_2<
                    __tree_node_2<__value_type<T, i32>, pair<T, i32>>,
                    __tree_node_destructor<allocator<__tree_node_2<__value_type<T, i32>, pair<T, i32>>>>,
                >,
            >,
    {
        if self.p() == __t {
            return self.p();
        }
        self.value_comp_mut().assign(__t.value_comp());
        if self.__size != 0 {
            *self.__root_ptr().m() =
                __static_fancy_pointer_cast::<_, __tree_node_base>(self.__copy_assign_tree::<__tree_node_2<
                    __value_type<T, i32>,
                    pair<T, i32>,
                >, pair<T, i32>, unique_ptr_2<
                    __tree_node_2<__value_type<T, i32>, pair<T, i32>>,
                    __tree_node_destructor<allocator<__tree_node_2<__value_type<T, i32>, pair<T, i32>>>>,
                >>(
                    self.__root::<__tree_node_2<__value_type<T, i32>, pair<T, i32>>>(),
                    __t.__root::<__tree_node_2<__value_type<T, i32>, pair<T, i32>>>(),
                ));
        } else {
            *self.__root_ptr().m() =
                __static_fancy_pointer_cast::<_, __tree_node_base>(self.__copy_construct_tree::<__tree_node_2<
                    __value_type<T, i32>,
                    pair<T, i32>,
                >, pair<T, i32>, unique_ptr_2<
                    __tree_node_2<__value_type<T, i32>, pair<T, i32>>,
                    __tree_node_destructor<allocator<__tree_node_2<__value_type<T, i32>, pair<T, i32>>>>,
                >>(
                    __t.__root::<__tree_node_2<__value_type<T, i32>, pair<T, i32>>>(),
                ));
            if !self.__root::<__tree_node_2<__value_type<T, i32>, pair<T, i32>>>().is_null() {
                self.__root::<__tree_node_2<__value_type<T, i32>, pair<T, i32>>>().m().__parent = self.__end_node_mut();
            }
        }
        self.m().__begin_node = if !self.__end_node_mut().__left.is_null() {
            __static_fancy_pointer_cast::<_, __tree_end_node>(__tree_min(self.__end_node_mut().__left))
        } else {
            self.__end_node_mut()
        };
        self.m().__size = __t.size();
        self.p()
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy> __tree_2<_Tp, less<_Tp>, ZoneAllocator<_Tp>, ZoneAllocator<__tree_node<_Tp, _Tp>>> {
    #[inline]
    pub unsafe fn __insert_range_unique(
        &self,
        __first: __tree_const_iterator<_Tp, Ptr<__tree_node<_Tp, _Tp>>>,
        __last: __tree_const_iterator<_Tp, Ptr<__tree_node<_Tp, _Tp>>>,
    ) where
        unique_ptr_2<__tree_node<_Tp, _Tp>, __tree_node_destructor<ZoneAllocator<__tree_node<_Tp, _Tp>>>>: rt::Destroy,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<_Tp, Ptr<_Tp>, 0, 0, false>,
        less<_Tp>: small_map::Call<_Tp>,
        LessVoid: utility::CallWithValue<_Tp, Ptr<_Tp>>,
    {
        if eq_tree_const_iterator(__first, __last) {
            return;
        }
        if self.__root::<__tree_node<_Tp, _Tp>>().is_null() {
            self.__insert_node_at(
                self.__end_node_mut(),
                self.__end_node_mut().__left.p(),
                __static_fancy_pointer_cast::<_, __tree_node_base>(
                    Ptr::to(
                        &mut rt::scoped(self.__construct_node::<Ptr<_Tp>, _, __tree_node<_Tp, _Tp>>(__first.deref())).0,
                    )
                    .release(),
                ),
            );
            __first.inc();
        }
        let mut max_node =
            __static_fancy_pointer_cast::<_, __tree_node<_Tp, _Tp>>(__tree_max(__static_fancy_pointer_cast::<
                _,
                __tree_node_base,
            >(
                self.__root::<__tree_node<_Tp, _Tp>>(),
            )));
        while ne_tree_const_iterator(__first, __last) {
            __try_key_extraction_closure_closure::<_, Ptr<_Tp>>(
                {
                    let max_node = max_node.p();
                    move |__key: Ptr<_Tp>, __val: Ptr<_Tp>| {
                        if <less<_Tp> as small_map::Call<_Tp>>::call(
                            &self.value_comp_mut(),
                            *(*max_node).__get_value(),
                            *__key,
                        ) {
                            // __key > __max_node
                            rt::scoped!(
                                unique_ptr_2<
                                    __tree_node<_Tp, _Tp>,
                                    __tree_node_destructor<ZoneAllocator<__tree_node<_Tp, _Tp>>>,
                                >,
                                nd = self.__construct_node::<Ptr<_Tp>, _, __tree_node<_Tp, _Tp>>(__val)
                            );
                            self.__insert_node_at(
                                __static_fancy_pointer_cast::<_, __tree_end_node>(*max_node),
                                (*max_node).__right.p(),
                                __static_fancy_pointer_cast::<_, __tree_node_base>(nd.get()),
                            );
                            *max_node.m() = nd.release();
                        } else {
                            let pair { first: __parent, second: __child } = self.__find_equal_mut(__key);
                            if (*__child).is_null() {
                                rt::scoped!(
                                    unique_ptr_2<
                                        __tree_node<_Tp, _Tp>,
                                        __tree_node_destructor<ZoneAllocator<__tree_node<_Tp, _Tp>>>,
                                    >,
                                    nd = self.__construct_node::<Ptr<_Tp>, _, __tree_node<_Tp, _Tp>>(__val)
                                );
                                self.__insert_node_at(
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<_, __tree_node_base>(nd.release()),
                                );
                            }
                        }
                    }
                },
                {
                    let max_node = max_node.p();
                    move |__val: Ptr<_Tp>| {
                        rt::scoped!(
                            unique_ptr_2<
                                __tree_node<_Tp, _Tp>,
                                __tree_node_destructor<ZoneAllocator<__tree_node<_Tp, _Tp>>>,
                            >,
                            nd = self.__construct_node::<Ptr<_Tp>, _, __tree_node<_Tp, _Tp>>(__val)
                        );
                        if <less<_Tp> as small_map::Call<_Tp>>::call(
                            &self.value_comp_mut(),
                            *(*max_node).__get_value(),
                            *nd.arrow().__get_value(),
                        ) {
                            // __node > __max_node
                            self.__insert_node_at(
                                __static_fancy_pointer_cast::<_, __tree_end_node>(*max_node),
                                (*max_node).__right.p(),
                                __static_fancy_pointer_cast::<_, __tree_node_base>(nd.get()),
                            );
                            *max_node.m() = nd.release();
                        } else {
                            let pair { first: __parent, second: __child } =
                                self.__find_equal_mut(nd.arrow().__get_value());
                            if (*__child).is_null() {
                                self.__insert_node_at(
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<_, __tree_node_base>(nd.release()),
                                );
                            }
                        }
                    }
                },
                __first.deref(),
            );
            __first.inc();
        }
    }

    pub unsafe fn __find_equal_mut(&self, __v: Ptr<_Tp>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>>
    where
        LessVoid: utility::CallWithValue<_Tp, Ptr<_Tp>>,
    {
        let mut nd = self.__root::<__tree_node<_Tp, _Tp>>();
        if nd.is_null() {
            let end = self.__end_node_mut();
            return pair::with_u1(end, end.__left.p());
        }
        let mut node_ptr = self.__root_ptr();
        let transparent = __as_transparent_less(*self.value_comp_mut());
        let comp = __lazy_synth_three_way_comparator_2::<LessVoid, _Tp>::new(transparent.p());
        loop {
            let comp_res = comp.call(__v, nd.__get_value());
            if comp_res.__less() {
                if nd.__left.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__left.p());
                }
                node_ptr = nd.__left.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<_Tp, _Tp>>(nd.__left);
            } else if comp_res.__greater() {
                if nd.__right.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__right.p());
                }
                node_ptr = nd.__right.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<_Tp, _Tp>>(nd.__right);
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TreeInsertRangeUniqueClosure<_Tp, _Compare> {
    pub this_: Ptr<__tree<_Tp, _Compare, allocator<_Tp>>>,
    pub __max_node: Ptr<Ptr<__tree_node<_Tp, _Tp>>>,
    pub _of: PhantomData<_Compare>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TreeInsertRangeUniqueClosure_2<_Tp, _Compare> {
    pub this_: Ptr<__tree<_Tp, _Compare, allocator<_Tp>>>,
    pub __max_node: Ptr<Ptr<__tree_node<_Tp, _Tp>>>,
    pub _of: PhantomData<_Compare>,
}

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize>
    __tree<SegmentedTableSegment<T, N>, less<SegmentedTableSegment<T, N>>, allocator<SegmentedTableSegment<T, N>>>
{
    #[inline]
    pub unsafe fn find_mut_segmented_table_segment(
        &self,
        __key: Ptr<SegmentedTableSegment<T, N>>,
    ) -> __tree_iterator<SegmentedTableSegment<T, N>, Ptr<__tree_node_2<SegmentedTableSegment<T, N>>>> {
        let __match = self.__find_equal_mut_5(__key).second;
        if (*__match).is_null() {
            return self.end_mut::<__tree_node_2<SegmentedTableSegment<T, N>>>();
        }
        __tree_iterator::with___tree_node(__static_fancy_pointer_cast::<_, __tree_node_2<SegmentedTableSegment<T, N>>>(
            *__match,
        ))
    }

    pub unsafe fn __erase_unique_segmented_table_segment(&self, __k: Ptr<SegmentedTableSegment<T, N>>) -> usize {
        let i = self.find_mut_segmented_table_segment(__k);
        if eq(i, self.end_mut::<__tree_node_2<SegmentedTableSegment<T, N>>>()) {
            return 0;
        }
        self.erase::<_, allocator<__tree_node_2<SegmentedTableSegment<T, N>>>>(
            __tree_const_iterator::from___tree_iterator(i),
        );
        1
    }
}

impl<T: Copy, _Compare: Copy> __tree<Ptr<T>, _Compare, allocator<Ptr<T>>> {
    #[inline]
    pub unsafe fn __lower_upper_bound_unique_impl(&self, __v: Ptr<Ptr<T>>) -> Ptr<__tree_end_node>
    where
        __lazy_compare_result<_Compare, Ptr<T>>: Less + Greater,
    {
        let mut rt_ = self.__root::<__tree_node<Ptr<T>, Ptr<T>>>();
        let mut result = self.__end_node();
        let comp = __lazy_synth_three_way_comparator_2::<_Compare, Ptr<T>>::new(self.value_comp());
        while !rt_.is_null() {
            let comp_res = comp.call(__v, rt_.__get_value());
            if <__lazy_compare_result<_Compare, Ptr<T>> as Less>::__less(&comp_res) {
                result = __static_fancy_pointer_cast::<_, __tree_end_node>(rt_);
                rt_ = __static_fancy_pointer_cast::<_, __tree_node<Ptr<T>, Ptr<T>>>(rt_.__left);
            } else if <__lazy_compare_result<_Compare, Ptr<T>> as Greater>::__greater(&comp_res) {
                rt_ = __static_fancy_pointer_cast::<_, __tree_node<Ptr<T>, Ptr<T>>>(rt_.__right);
            } else {
                return if !rt_.__right.is_null() {
                    __static_fancy_pointer_cast::<_, __tree_end_node>(__tree_min(rt_.__right))
                } else {
                    result
                };
            }
        }
        result
    }
}

impl<T: Copy, U: Copy>
    __tree<
        __value_type<Ptr<T>, U>,
        __map_value_compare<Ptr<T>, pair<Ptr<T>, U>, less<Ptr<T>>>,
        allocator<pair<Ptr<T>, U>>,
    >
{
    #[inline]
    pub unsafe fn __lower_upper_bound_unique_impl(&self, __v: Ptr<Ptr<T>>) -> Ptr<__tree_end_node> {
        let mut rt_ = self.__root::<__tree_node<__value_type<Ptr<T>, U>, pair<Ptr<T>, U>>>();
        let mut result = self.__end_node();
        let comp = LazySynthThreeWayComparatorMapValueCompare::<
            __map_value_compare<Ptr<T>, pair<Ptr<T>, U>, less<Ptr<T>>>,
            Ptr<T>,
            pair<Ptr<T>, U>,
            __lazy_synth_three_way_comparator_2<less<Ptr<T>>, Ptr<T>>,
        >::new(self.value_comp());
        while !rt_.is_null() {
            let comp_res = comp.call(__v, rt_.__get_value());
            if comp_res.__less() {
                result = __static_fancy_pointer_cast::<_, __tree_end_node>(rt_);
                rt_ =
                    __static_fancy_pointer_cast::<_, __tree_node<__value_type<Ptr<T>, U>, pair<Ptr<T>, U>>>(rt_.__left);
            } else if comp_res.__greater() {
                rt_ = __static_fancy_pointer_cast::<_, __tree_node<__value_type<Ptr<T>, U>, pair<Ptr<T>, U>>>(
                    rt_.__right,
                );
            } else {
                return if !rt_.__right.is_null() {
                    __static_fancy_pointer_cast::<_, __tree_end_node>(__tree_min(rt_.__right))
                } else {
                    result
                };
            }
        }
        result
    }
}

impl<_Key: Copy, T: Copy>
    __tree<__value_type<_Key, T>, __map_value_compare<_Key, pair<_Key, T>, less<_Key>>, allocator<pair<_Key, T>>>
{
    #[inline]
    pub unsafe fn __lower_upper_bound_unique_impl_lower_bound_2(&self, __v: Ptr<_Key>) -> Ptr<__tree_end_node>
    where
        __lazy_compare_result<less<_Key>, _Key>: Less + Greater,
    {
        let mut rt_ = self.__root::<__tree_node<__value_type<_Key, T>, pair<_Key, T>>>();
        let mut result = self.__end_node();
        let comp = LazySynthThreeWayComparatorMapValueCompare::<
            __map_value_compare<_Key, pair<_Key, T>, less<_Key>>,
            _Key,
            pair<_Key, T>,
            __lazy_synth_three_way_comparator_2<less<_Key>, _Key>,
        >::new(self.value_comp());
        while !rt_.is_null() {
            let comp_res = comp.call(__v, rt_.__get_value());
            if <__lazy_compare_result<less<_Key>, _Key> as Less>::__less(&comp_res) {
                result = __static_fancy_pointer_cast::<_, __tree_end_node>(rt_);
                rt_ = __static_fancy_pointer_cast::<_, __tree_node<__value_type<_Key, T>, pair<_Key, T>>>(rt_.__left);
            } else if <__lazy_compare_result<less<_Key>, _Key> as Greater>::__greater(&comp_res) {
                rt_ = __static_fancy_pointer_cast::<_, __tree_node<__value_type<_Key, T>, pair<_Key, T>>>(rt_.__right);
            } else {
                return __static_fancy_pointer_cast::<_, __tree_end_node>(rt_);
            }
        }
        result
    }

    pub unsafe fn __find_equal_mut_3(&self, __v: Ptr<_Key>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>>
    where
        __lazy_compare_result<LessVoid, _Key>: Less_2 + Greater_2,
    {
        let mut nd = self.__root::<__tree_node<__value_type<_Key, T>, pair<_Key, T>>>();
        if nd.is_null() {
            let end = self.__end_node_mut();
            return pair::with_u1(end, end.__left.p());
        }
        let mut node_ptr = self.__root_ptr();
        let transparent = __as_transparent(*self.value_comp_mut());
        let comp = LazySynthThreeWayComparatorMapValueCompare::<
            __map_value_compare<_Key, pair<_Key, T>, LessVoid>,
            _Key,
            pair<_Key, T>,
            __lazy_synth_three_way_comparator_2<LessVoid, _Key>,
        >::new(transparent.p());
        loop {
            let comp_res = comp.call(__v, nd.__get_value());
            if <__lazy_compare_result<LessVoid, _Key> as Less_2>::__less(&comp_res) {
                if nd.__left.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__left.p());
                }
                node_ptr = nd.__left.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<__value_type<_Key, T>, pair<_Key, T>>>(nd.__left);
            } else if <__lazy_compare_result<LessVoid, _Key> as Greater_2>::__greater(&comp_res) {
                if nd.__right.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__right.p());
                }
                node_ptr = nd.__right.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<__value_type<_Key, T>, pair<_Key, T>>>(nd.__right);
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __find_equal_mut_8(&self, __v: Ptr<_Key>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>>
    where
        __lazy_compare_result<LessVoid, _Key>: Less_3 + Greater_3,
    {
        let mut nd: Ptr<__tree_node<__value_type<_Key, T>, pair<_Key, T>>> =
            self.__root::<__tree_node<__value_type<_Key, T>, pair<_Key, T>>>();
        if nd.is_null() {
            let end: Ptr<__tree_end_node> = self.__end_node_mut();
            return pair::with_u1(end, end.__left.p());
        }
        let mut node_ptr: Ptr<Ptr<__tree_node_base>> = self.__root_ptr();
        let transparent: __map_value_compare<_Key, pair<_Key, T>, LessVoid> = __as_transparent(*self.value_comp_mut());
        let comp: LazySynthThreeWayComparatorMapValueCompare<
            __map_value_compare<_Key, pair<_Key, T>, LessVoid>,
            _Key,
            pair<_Key, T>,
            __lazy_synth_three_way_comparator_2<LessVoid, _Key>,
        > = LazySynthThreeWayComparatorMapValueCompare::<
            __map_value_compare<_Key, pair<_Key, T>, LessVoid>,
            _Key,
            pair<_Key, T>,
            __lazy_synth_three_way_comparator_2<LessVoid, _Key>,
        >::new(transparent.p());
        loop {
            let comp_res: __lazy_compare_result<LessVoid, _Key> = comp.call(__v, nd.__get_value());
            if <__lazy_compare_result<LessVoid, _Key> as Less_3>::__less(&comp_res) {
                if nd.__left.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__left.p());
                }
                node_ptr = nd.__left.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<__value_type<_Key, T>, pair<_Key, T>>>(nd.__left);
            } else if <__lazy_compare_result<LessVoid, _Key> as Greater_3>::__greater(&comp_res) {
                if nd.__right.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__right.p());
                }
                node_ptr = nd.__right.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<__value_type<_Key, T>, pair<_Key, T>>>(nd.__right);
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __find_equal_mut_7(&self, __v: Ptr<_Key>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>>
    where
        __default_three_way_comparator<_Key>: utility::Call<_Key, _Key, ()>,
    {
        let mut nd = self.__root::<__tree_node_2<__value_type<_Key, T>, pair<_Key, T>>>();
        if nd.is_null() {
            let end = self.__end_node_mut();
            return pair::with_u1(end, end.__left.p());
        }
        let mut node_ptr = self.__root_ptr();
        let transparent = __as_transparent(*self.value_comp_mut());
        let comp = LazySynthThreeWayComparatorMapValueCompare::<
            __map_value_compare<_Key, pair<_Key, T>, LessVoid>,
            _Key,
            pair<_Key, T>,
            __lazy_synth_three_way_comparator<LessVoid, _Key, _Key>,
        >::new(transparent.p());
        loop {
            let comp_res = comp.call_2(*__v, *nd.__get_value());
            if comp_res.__less_2() {
                if nd.__left.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__left.p());
                }
                node_ptr = nd.__left.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node_2<__value_type<_Key, T>, pair<_Key, T>>>(nd.__left);
            } else if comp_res.__greater_2() {
                if nd.__right.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__right.p());
                }
                node_ptr = nd.__right.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node_2<__value_type<_Key, T>, pair<_Key, T>>>(nd.__right);
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __find_equal_mut_9(&self, __v: Ptr<_Key>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>>
    where
        LessVoid: utility::CallWithValue<_Key, Ptr<_Key>>,
    {
        let mut nd = self.__root::<__tree_node_2<__value_type<_Key, T>, pair<_Key, T>>>();
        if nd.is_null() {
            let end = self.__end_node_mut();
            return pair::with_u1(end, end.__left.p());
        }
        let mut node_ptr = self.__root_ptr();
        let transparent = __as_transparent(*self.value_comp_mut());
        let comp = LazySynthThreeWayComparatorMapValueCompare::<
            __map_value_compare<_Key, pair<_Key, T>, LessVoid>,
            _Key,
            pair<_Key, T>,
            __lazy_synth_three_way_comparator_2<LessVoid, _Key>,
        >::new(transparent.p());
        loop {
            let comp_res = comp.call(__v, nd.__get_value());
            if comp_res.__less() {
                if nd.__left.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__left.p());
                }
                node_ptr = nd.__left.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node_2<__value_type<_Key, T>, pair<_Key, T>>>(nd.__left);
            } else if comp_res.__greater() {
                if nd.__right.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__right.p());
                }
                node_ptr = nd.__right.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node_2<__value_type<_Key, T>, pair<_Key, T>>>(nd.__right);
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __count_unique<U: Copy>(&self, __k: Ptr<_Key>) -> usize
    where
        __default_three_way_comparator_2<_Key, _Key>: utility::Call<Ptr<_Key>, Ptr<_Key>, U>,
    {
        let mut rt_ = self.__root::<__tree_node<__value_type<_Key, T>, pair<_Key, T>>>();
        let comp = LazySynthThreeWayComparatorMapValueCompare::<
            __map_value_compare<_Key, pair<_Key, T>, less<_Key>>,
            _Key,
            pair<_Key, T>,
            __lazy_synth_three_way_comparator<less<_Key>, _Key, _Key>,
        >::new(self.value_comp());
        while !rt_.is_null() {
            let comp_res = comp.call_3::<Ptr<_Key>, U>(__k, rt_.__get_value());
            if comp_res.__less_2() {
                rt_ = __static_fancy_pointer_cast::<_, __tree_node<__value_type<_Key, T>, pair<_Key, T>>>(rt_.__left);
            } else if comp_res.__greater_2() {
                rt_ = __static_fancy_pointer_cast::<_, __tree_node<__value_type<_Key, T>, pair<_Key, T>>>(rt_.__right);
            } else {
                return 1;
            }
        }
        0
    }
}

impl<_Key: Copy>
    __tree<
        __value_type<_Key, _Key>,
        __map_value_compare<_Key, pair<_Key, _Key>, less<_Key>>,
        allocator<pair<_Key, _Key>>,
    >
{
    #[inline]
    pub unsafe fn __lower_upper_bound_unique_impl_no_lower_bound(&self, __v: Ptr<_Key>) -> Ptr<__tree_end_node>
    where
        __default_three_way_comparator<_Key>: utility::Call<_Key, _Key, ()>,
    {
        let mut rt_ = self.__root::<__tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>();
        let mut result = self.__end_node();
        let comp = LazySynthThreeWayComparatorMapValueCompare::<
            __map_value_compare<_Key, pair<_Key, _Key>, less<_Key>>,
            _Key,
            pair<_Key, _Key>,
            __lazy_synth_three_way_comparator<less<_Key>, _Key, _Key>,
        >::new(self.value_comp());
        while !rt_.is_null() {
            let comp_res = comp.call_2(*__v, *rt_.__get_value());
            if comp_res.__less_2() {
                result = __static_fancy_pointer_cast::<_, __tree_end_node>(rt_);
                rt_ = __static_fancy_pointer_cast::<_, __tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>(
                    rt_.__left,
                );
            } else if comp_res.__greater_2() {
                rt_ = __static_fancy_pointer_cast::<_, __tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>(
                    rt_.__right,
                );
            } else {
                return if !rt_.__right.is_null() {
                    __static_fancy_pointer_cast::<_, __tree_end_node>(__tree_min(rt_.__right))
                } else {
                    result
                };
            }
        }
        result
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy, _Compare: Copy, T: Copy>
    __tree_2<_Tp, _Compare, ZoneAllocator<T>, ZoneAllocator<__tree_node_2<_Tp, T>>>
{
    #[inline]
    pub unsafe fn destroy_with_nd_2(&self, __nd: Ptr<__tree_node_2<_Tp, T>>) {
        Ptr::to(&mut __tree_deleter::<_Tp, _Compare, ZoneAllocator<T>, ZoneAllocator<__tree_node_2<_Tp, T>>>::new(
            self.__node_alloc.p(),
        ))
        .call_2(__nd);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy>
    __tree_2<
        __value_type<T, U>,
        __map_value_compare<T, pair<T, U>, less<T>>,
        ZoneAllocator<pair<T, U>>,
        ZoneAllocator<V>,
    >
{
    #[inline]
    pub unsafe fn __assign_value(__lhs: Ptr<pair<T, U>>, __rhs: Ptr<pair<T, U>>) {
        // This is technically UB, since the object was constructed as `const`.
        // Clang doesn't optimize on this currently though.
        __lhs.m().first = __rhs.first;
        __lhs.m().second = __rhs.second;
    }

    #[inline]
    pub unsafe fn __copy_assign_tree(&self, __dest: Ptr<V>, __src: Ptr<V>) -> Ptr<V>
    where
        Self: AssignFromTree<V, T, U> + AssignValue<T, U, Ptr<pair<T, U>>> + CopyConstructTree<V>,
    {
        <Self as AssignFromTree<V, T, U>>::__assign_from_tree(
            self,
            __dest,
            __src,
            |__lhs: Ptr<pair<T, U>>, __rhs: Ptr<pair<T, U>>| {
                <Self as AssignValue<T, U, Ptr<pair<T, U>>>>::__assign_value(__lhs, __rhs);
            },
            move |__nd: Ptr<V>| <Self as CopyConstructTree<V>>::__copy_construct_tree(self, __nd),
        )
    }

    pub unsafe fn construct_move(&self, __t: Ptr<Self>) {
        self.m().__begin_node = __t.__begin_node;
        self.m().__end_node = __t.__end_node;
        self.m().__node_alloc = __t.__node_alloc;
        self.m().__size = __t.__size;
        if self.__size == 0 {
            self.m().__begin_node = self.__end_node_mut();
        } else {
            self.__end_node_mut().__left.m().__parent = __static_fancy_pointer_cast_2(self.__end_node_mut());
            __t.m().__begin_node = __t.__end_node_mut();
            __t.__end_node_mut().m().__left = Ptr::null();
            __t.m().__size = 0;
        }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    __tree_2<
        __value_type<pair<Ptr<Node>, usize>, T>,
        __map_value_compare<pair<Ptr<Node>, usize>, pair<pair<Ptr<Node>, usize>, T>, less<pair<Ptr<Node>, usize>>>,
        ZoneAllocator<pair<pair<Ptr<Node>, usize>, T>>,
        ZoneAllocator<__tree_node<__value_type<pair<Ptr<Node>, usize>, T>, pair<pair<Ptr<Node>, usize>, T>>>,
    >
{
    #[inline]
    pub unsafe fn __assign_value_node(
        __lhs: Ptr<pair<pair<Ptr<Node>, usize>, T>>,
        __rhs: Ptr<pair<pair<Ptr<Node>, usize>, T>>,
    ) {
        // This is technically UB, since the object was constructed as `const`.
        // Clang doesn't optimize on this currently though.
        __lhs.first.assign(__rhs.first.p());
        __lhs.m().second = __rhs.second;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyConstructTreeClosure<_Tp, _Compare, _Allocator> {
    pub this_: Ptr<__tree<_Tp, _Compare, _Allocator>>,
    pub _of: PhantomData<(_Tp, _Compare, _Allocator)>,
}

impl<_Tp: Copy, _Compare: Copy, T: Copy> CopyConstructTreeClosure<_Tp, _Compare, allocator<T>> {
    #[inline]
    pub unsafe fn call<U: Copy, V: Copy>(&self, __val: Ptr<U>) -> V
    where
        __tree<_Tp, _Compare, allocator<T>>: ConstructNodeItem<Ptr<U>, V, Ptr<T>>,
    {
        <__tree<_Tp, _Compare, allocator<T>> as ConstructNodeItem<Ptr<U>, V, Ptr<T>>>::__construct_node(
            &self.this_,
            __val,
        )
    }
}

pub trait MoveAssign<T>: Sized {
    unsafe fn __move_assign(&self, __t: Ptr<Self>, p2: false_type);
}

pub trait Destroy<T>: Sized {
    unsafe fn destroy(&self, __nd: Ptr<T>);
}

pub trait FindEqual<_Key>: Sized {
    unsafe fn __find_equal(&self, __v: Ptr<_Key>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>>;
}

pub trait FindEqualAstRawString<_Key>: Sized {
    unsafe fn __find_equal(&self, __v: Ptr<_Key>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>>;
}

pub trait ConstructNode<T, U, _Args0>: Sized {
    unsafe fn __construct_node(&self, __args: T) -> U;
}

pub trait ConstructNodeAstModuleRequest<T, U, V, _Args0>: Sized {
    unsafe fn __construct_node(&self, __args: Ptr<T>) -> unique_ptr_2<U, __tree_node_destructor<V>>;
}

pub trait ConstructNodeU8<T, U, V, W, _Args0, _Args1>: Sized {
    unsafe fn __construct_node(&self, __args: T, __args_2: U) -> unique_ptr_2<V, __tree_node_destructor<W>>;
}

pub trait ConstructNodeStr<T, U, _Args0>: Sized {
    unsafe fn __construct_node(
        &self,
        __args: Ptr<_Args0>,
    ) -> unique_ptr_2<
        __tree_node<__value_type<string, U>, pair<string, U>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<string, U>, pair<string, U>>>>,
    >;
}

pub trait ConstructNodePiecewiseConstructTString: Sized {
    unsafe fn __construct_node(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<string>>>,
        __args_3: Ptr<tuple_0>,
    ) -> UniquePtrStringValueTypeString;
}

pub trait ConstructNodeString<_Args0>: Sized {
    unsafe fn __construct_node(&self, __args: Ptr<string>, __args_2: Ptr<string>) -> UniquePtrStringValueTypeString;
}

#[cfg(feature = "v8")]
impl<T: Copy, _Tp: Copy, _Args0: Copy, _Compare: Copy, U: Copy>
    EmplaceUnique<T, _Tp, __tree_node_2<_Tp, T>, _Args0, U, ()> for __tree<_Tp, _Compare, allocator<T>>
where
    unique_ptr_2<__tree_node_2<_Tp, T>, __tree_node_destructor<allocator<__tree_node_2<_Tp, T>>>>: rt::Destroy,
    __priority_tag_1: TryKeyExtractionImpl<
            U,
            T,
            _Tp,
            __tree_node_2<_Tp, T>,
            T,
            pair<__tree_iterator<_Tp, Ptr<__tree_node_2<_Tp, T>>>, bool>,
            _Args0,
        >,
    Self: FindEqual<U>
        + ConstructNode<
            T,
            unique_ptr_2<__tree_node_2<_Tp, T>, __tree_node_destructor<allocator<__tree_node_2<_Tp, T>>>>,
            _Args0,
        > + FindEqual<T>,
{
    #[inline(always)]
    unsafe fn __emplace_unique(&self, __args: Ptr<T>) -> pair<__tree_iterator<_Tp, Ptr<__tree_node_2<_Tp, T>>>, bool> {
        __tree::<_Tp, _Compare, allocator<T>>::__emplace_unique_5::<_Args0, U>(self, __args)
    }
}

impl<T: Copy, _Tp: Copy, _Args0: Copy, _Compare: Copy, _Allocator: Copy, U: Copy, V: Copy>
    EmplaceUnique<T, _Tp, __tree_node<_Tp, T>, _Args0, U, V> for __tree<_Tp, _Compare, _Allocator>
where
    unique_ptr_2<__tree_node<_Tp, T>, __tree_node_destructor<V>>: rt::Destroy,
    __priority_tag_1: TryKeyExtractionImpl<
            U,
            T,
            _Tp,
            __tree_node<_Tp, T>,
            T,
            pair<__tree_iterator<_Tp, Ptr<__tree_node<_Tp, T>>>, bool>,
            _Args0,
        >,
    Self: FindEqual<U>
        + ConstructNode<T, unique_ptr_2<__tree_node<_Tp, T>, __tree_node_destructor<V>>, _Args0>
        + FindEqual<T>,
{
    #[inline(always)]
    unsafe fn __emplace_unique(&self, __args: Ptr<T>) -> pair<__tree_iterator<_Tp, Ptr<__tree_node<_Tp, T>>>, bool> {
        __tree::<_Tp, _Compare, _Allocator>::__emplace_unique_6::<_Args0, T, U, V>(self, __args)
    }
}

#[cfg(feature = "v8")]
impl<U: Copy, _Tp: Copy, T: Copy, _Args0: Copy, _Compare: Copy, V: Copy>
    EmplaceUniqueAstModuleRequest<U, _Tp, __tree_node<_Tp, T>, _Args0, V>
    for __tree_2<_Tp, _Compare, ZoneAllocator<T>, ZoneAllocator<__tree_node<_Tp, T>>>
where
    unique_ptr_2<__tree_node<_Tp, T>, __tree_node_destructor<ZoneAllocator<__tree_node<_Tp, T>>>>: rt::Destroy,
    __priority_tag_1: TryKeyExtractionImpl<
            V,
            U,
            _Tp,
            __tree_node<_Tp, T>,
            Ptr<U>,
            pair<__tree_iterator<_Tp, Ptr<__tree_node<_Tp, T>>>, bool>,
            _Args0,
        >,
    Self: FindEqualAstRawString<V>
        + ConstructNodeAstModuleRequest<U, __tree_node<_Tp, T>, ZoneAllocator<__tree_node<_Tp, T>>, _Args0>
        + FindEqualAstRawString<T>,
{
    #[inline(always)]
    unsafe fn __emplace_unique(&self, __args: Ptr<U>) -> pair<__tree_iterator<_Tp, Ptr<__tree_node<_Tp, T>>>, bool> {
        __tree_2::<_Tp, _Compare, ZoneAllocator<T>, ZoneAllocator<__tree_node<_Tp, T>>>::__emplace_unique_5::<
            _Args0,
            U,
            V,
        >(self, __args)
    }
}

#[cfg(feature = "v8")]
impl<U: Copy, _Tp: Copy, _Args0: Copy, _Compare: Copy, _Allocator: Copy, T: Copy, V: Copy>
    EmplaceUniqueAstModuleRequest<U, _Tp, __tree_node_2<_Tp, U>, _Args0, V> for __tree_2<_Tp, _Compare, _Allocator, T>
where
    unique_ptr_2<__tree_node_2<_Tp, U>, __tree_node_destructor<T>>: rt::Destroy,
    __priority_tag_1: TryKeyExtractionImpl<
            V,
            U,
            _Tp,
            __tree_node_2<_Tp, U>,
            Ptr<U>,
            pair<__tree_iterator<_Tp, Ptr<__tree_node_2<_Tp, U>>>, bool>,
            _Args0,
        >,
    Self: FindEqualAstRawString<V> + FindEqualAstRawString<U>,
    allocator_traits<T>: Allocate<T, __tree_node_2<_Tp, U>>,
    Ptr<U>: ConstructAtChunkSourceChunk<U, _Args0, 0, 0, false>,
{
    #[inline(always)]
    unsafe fn __emplace_unique(&self, __args: Ptr<U>) -> pair<__tree_iterator<_Tp, Ptr<__tree_node_2<_Tp, U>>>, bool> {
        __tree_2::<_Tp, _Compare, _Allocator, T>::__emplace_unique_7::<_Args0, U, V>(self, __args)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, V: Copy, U: Copy, _Args0: Copy, _Args1: Copy, _Allocator: Copy, W: Copy>
    EmplaceUniqueWrapperTypeInfo<T, V, U, __tree_node<__value_type<T, U>, pair<T, U>>, _Args0, _Args1, W>
    for __tree<__value_type<T, U>, __map_value_compare<T, pair<T, U>, less<T>>, _Allocator>
where
    unique_ptr_2<__tree_node<__value_type<T, U>, pair<T, U>>, __tree_node_destructor<W>>: rt::Destroy,
    Self: FindEqual<T>
        + ConstructNodeU8<Ptr<T>, Ptr<V>, __tree_node<__value_type<T, U>, pair<T, U>>, W, _Args0, _Args1>
        + FindEqual<pair<T, U>>,
{
    #[inline(always)]
    unsafe fn __emplace_unique(
        &self,
        __args: Ptr<T>,
        __args_2: Ptr<V>,
    ) -> pair<__tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>, bool> {
        __tree::<__value_type<T, U>, __map_value_compare<T, pair<T, U>, less<T>>, _Allocator>::__emplace_unique_2::<
            _Args0,
            _Args1,
            V,
            W,
        >(self, __args, __args_2)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, W: Copy, U: Copy, X: Copy, _Args1: Copy, V: Copy>
    EmplaceUniqueAstRawString<T, W, U, __tree_node<__value_type<T, U>, pair<T, U>>, Ptr<X>, _Args1>
    for __tree_2<
        __value_type<T, U>,
        __map_value_compare<T, pair<T, U>, V>,
        ZoneAllocator<pair<T, U>>,
        ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>,
    >
where
    unique_ptr_2<
        __tree_node<__value_type<T, U>, pair<T, U>>,
        __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
    >: rt::Destroy,
    Self: FindEqualAstRawString<T> + FindEqualAstRawString<pair<T, U>>,
    pair<T, U>: iterator::New<T, W, Ptr<X>, _Args1>,
{
    #[inline(always)]
    unsafe fn __emplace_unique(
        &self,
        __args: Ptr<T>,
        __args_2: Ptr<W>,
    ) -> pair<__tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>, bool> {
        __tree_2::<
            __value_type<T, U>,
            __map_value_compare<T, pair<T, U>, V>,
            ZoneAllocator<pair<T, U>>,
            ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>,
        >::__emplace_unique::<_Args1, W, X>(self, __args, __args_2)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, _Args2: Copy, U: Copy, V: Copy>
    EmplaceUniquePiecewiseConstructT<T, _Args2, U, __tree_node<__value_type<T, U>, pair<T, U>>, tuple_1<Ptr<T>>>
    for __tree_2<
        __value_type<T, U>,
        __map_value_compare<T, pair<T, U>, V>,
        ZoneAllocator<pair<T, U>>,
        ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>,
    >
where
    unique_ptr_2<
        __tree_node<__value_type<T, U>, pair<T, U>>,
        __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
    >: rt::Destroy,
    Self: FindEqualAstRawString<T> + FindEqualAstRawString<pair<T, U>>,
    Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>: ConstructAtBasicBlock<
            Ptr<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
            piecewise_construct_t,
            tuple_1<Ptr<T>>,
            _Args2,
            Ptr<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
            Ptr<piecewise_construct_t>,
            tuple_1<Ptr<T>>,
            _Args2,
        >,
{
    #[inline(always)]
    unsafe fn __emplace_unique(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<T>>>,
        __args_3: Ptr<_Args2>,
    ) -> pair<__tree_iterator<__value_type<T, U>, Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>>, bool> {
        __tree_2::<
            __value_type<T, U>,
            __map_value_compare<T, pair<T, U>, V>,
            ZoneAllocator<pair<T, U>>,
            ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>,
        >::__emplace_unique_piecewise_construct_t::<_Args2>(self, __args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, V: Copy, U: Copy, _Args0: Copy, _Args1: Copy>
    EmplaceUniqueWrapperTypeInfo<T, V, U, __tree_node_2<__value_type<T, U>, pair<T, U>>, _Args0, _Args1, ()>
    for __tree<__value_type<T, U>, __map_value_compare<T, pair<T, U>, less<T>>, allocator<pair<T, U>>>
where
    unique_ptr_2<
        __tree_node_2<__value_type<T, U>, pair<T, U>>,
        __tree_node_destructor<allocator<__tree_node_2<__value_type<T, U>, pair<T, U>>>>,
    >: rt::Destroy,
    Self: FindEqual<T>
        + ConstructNodeU8<
            T,
            V,
            __tree_node_2<__value_type<T, U>, pair<T, U>>,
            allocator<__tree_node_2<__value_type<T, U>, pair<T, U>>>,
            _Args0,
            _Args1,
        > + FindEqual<pair<T, U>>,
{
    #[inline(always)]
    unsafe fn __emplace_unique(
        &self,
        __args: Ptr<T>,
        __args_2: Ptr<V>,
    ) -> pair<__tree_iterator<__value_type<T, U>, Ptr<__tree_node_2<__value_type<T, U>, pair<T, U>>>>, bool> {
        __tree::<__value_type<T, U>, __map_value_compare<T, pair<T, U>, less<T>>, allocator<pair<T, U>>>::__emplace_unique_3::<_Args0, _Args1, V>(self, __args, __args_2)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, V: Copy, U: Copy, _Args0: Copy, _Args1: Copy>
    EmplaceUniqueAstRawString<T, V, U, __tree_node_2<__value_type<T, U>, pair<T, U>>, _Args0, _Args1>
    for __tree_2<
        __value_type<T, U>,
        __map_value_compare<T, pair<T, U>, less<T>>,
        ZoneAllocator<pair<T, U>>,
        ZoneAllocator<__tree_node_2<__value_type<T, U>, pair<T, U>>>,
    >
where
    unique_ptr_2<
        __tree_node_2<__value_type<T, U>, pair<T, U>>,
        __tree_node_destructor<ZoneAllocator<__tree_node_2<__value_type<T, U>, pair<T, U>>>>,
    >: rt::Destroy,
    __default_three_way_comparator<T>: utility::Call<T, T, ()>,
    __tree_node_2<__value_type<T, U>, pair<T, U>>: ConstructWithNaMut<
            Ptr<ZoneAllocator<__tree_node_2<__value_type<T, U>, pair<T, U>>>>,
            T,
            V,
            ZoneAllocator<__tree_node_2<__value_type<T, U>, pair<T, U>>>,
            _Args0,
            _Args1,
        >,
{
    #[inline(always)]
    unsafe fn __emplace_unique(
        &self,
        __args: Ptr<T>,
        __args_2: Ptr<V>,
    ) -> pair<__tree_iterator<__value_type<T, U>, Ptr<__tree_node_2<__value_type<T, U>, pair<T, U>>>>, bool> {
        __tree_2::<
            __value_type<T, U>,
            __map_value_compare<T, pair<T, U>, less<T>>,
            ZoneAllocator<pair<T, U>>,
            ZoneAllocator<__tree_node_2<__value_type<T, U>, pair<T, U>>>,
        >::__emplace_unique::<_Args0, _Args1, V>(self, __args, __args_2)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, _Args2: Copy, U: Copy>
    EmplaceUniquePiecewiseConstructT<T, _Args2, U, __tree_node_2<__value_type<T, U>, pair<T, U>>, tuple_1<Ptr<T>>>
    for __tree_2<
        __value_type<T, U>,
        __map_value_compare<T, pair<T, U>, less<T>>,
        ZoneAllocator<pair<T, U>>,
        ZoneAllocator<__tree_node_2<__value_type<T, U>, pair<T, U>>>,
    >
where
    unique_ptr_2<
        __tree_node_2<__value_type<T, U>, pair<T, U>>,
        __tree_node_destructor<ZoneAllocator<__tree_node_2<__value_type<T, U>, pair<T, U>>>>,
    >: rt::Destroy,
    __default_three_way_comparator<T>: utility::Call<T, T, ()>,
    __tree_node_2<__value_type<T, U>, pair<T, U>>: ConstructWithNaPiecewiseConstructT<
            Ptr<ZoneAllocator<__tree_node_2<__value_type<T, U>, pair<T, U>>>>,
            T,
            _Args2,
            ZoneAllocator<__tree_node_2<__value_type<T, U>, pair<T, U>>>,
            tuple_1<Ptr<T>>,
        >,
{
    #[inline(always)]
    unsafe fn __emplace_unique(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<T>>>,
        __args_3: Ptr<_Args2>,
    ) -> pair<__tree_iterator<__value_type<T, U>, Ptr<__tree_node_2<__value_type<T, U>, pair<T, U>>>>, bool> {
        __tree_2::<
            __value_type<T, U>,
            __map_value_compare<T, pair<T, U>, less<T>>,
            ZoneAllocator<pair<T, U>>,
            ZoneAllocator<__tree_node_2<__value_type<T, U>, pair<T, U>>>,
        >::__emplace_unique_piecewise_construct_t::<_Args2>(self, __args, __args_2, __args_3)
    }
}

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureStringBasicStringJsonValue = TreeEmplaceUniqueClosure<
    __value_type<string, JsonValue>,
    MapValueCompareI8CharTraitsJsonValueString,
    allocator<pair<string, JsonValue>>,
    pair<string, JsonValue>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureJsonValue = TreeEmplaceUniqueClosure_3<
    __value_type<string, JsonValue>,
    MapValueCompareI8CharTraitsJsonValueString,
    allocator<pair<string, JsonValue>>,
    tuple_1<Ptr<string>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureInstanceTypeTree = TreeEmplaceUniqueClosure<
    ValueTypeInstanceTypeTreeInstanceTypeTree,
    __map_value_compare<Ptr<InstanceTypeTree>, PairInstanceTypeTree, CompareUnconstrainedTypes>,
    allocator<PairInstanceTypeTree>,
    PairInstanceTypeTree,
>;

pub type TreeEmplaceUniqueClosureStringBasicStringStringBasicString = TreeEmplaceUniqueClosure<
    __value_type<string, string>,
    MapValueCompareI8CharTraitsStringBasicString,
    allocator<pair<string, string>>,
    pair<string, string>,
>;

pub type TreeEmplaceUniqueClosureStringBasicStringStringPairMove = TreeEmplaceUniqueClosure_3<
    __value_type<string, string>,
    MapValueCompareI8CharTraitsStringBasicString,
    allocator<pair<string, string>>,
    tuple_1<Ptr<string>>,
>;

pub type TreeEmplaceUniqueClosureStringPairString = TreeEmplaceUniqueClosureStringPair<
    __value_type<string, string>,
    MapValueCompareI8CharTraitsStringBasicString,
    allocator<pair<string, string>>,
    Ptr<string>,
>;

pub type TreeEmplaceUniqueClosureUsize = TreeEmplaceUniqueClosure_3<
    __value_type<string, usize>,
    MapValueCompareI8CharTraitsUsizeString,
    allocator<pair<string, usize>>,
    tuple_1<Ptr<string>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosurePerFileStreams = TreeEmplaceUniqueClosure_3<
    __value_type<SourceId, PerFileStreams>,
    MapValueComparePerFileStreamsSourceId,
    allocator<pair<SourceId, PerFileStreams>>,
    tuple_1<Ptr<SourceId>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureStringPairBitFieldStructDeclaration = TreeEmplaceUniqueClosureStringPair<
    __value_type<string, Ptr<BitFieldStructDeclaration>>,
    MapValueCompareI8CharTraitsBitFieldStructDeclarationString,
    allocator<pair<string, Ptr<BitFieldStructDeclaration>>>,
    Ptr<Ptr<BitFieldStructDeclaration>>,
>;

pub type TreeEmplaceUniqueClosureI8 = TreeEmplaceUniqueClosure<string, less<string>, allocator<string>, string>;

pub type TreeEmplaceUniqueClosureStringBasicStringI8 =
    TreeEmplaceUniqueClosure<string, less<string>, allocator<string>, Ptr<string>>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureClassType = TreeEmplaceUniqueClosure_3<
    __value_type<string, Ptr<ClassType>>,
    MapValueCompareI8CharTraitsClassTypeString,
    allocator<pair<string, Ptr<ClassType>>>,
    tuple_1<Ptr<string>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureItem =
    TreeEmplaceUniqueClosure<Ptr<Item>, less<Ptr<Item>>, allocator<Ptr<Item>>, Ptr<Item>>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureExternMacro = TreeEmplaceUniqueClosure_3<
    ValueTypeExternMacro,
    __map_value_compare<string, PairStringBasicStringExternMacro, less<string>>,
    allocator<PairStringBasicStringExternMacro>,
    tuple_1<Ptr<string>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureSymbolString = TreeEmplaceUniqueClosure_3<
    __value_type<string, Symbol>,
    MapValueCompareI8CharTraitsSymbolString,
    allocator<pair<string, Symbol>>,
    tuple_1<Ptr<string>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosurePublishDiagnosticsNotification = TreeEmplaceUniqueClosure_3<
    __value_type<SourceId, PublishDiagnosticsNotification>,
    MapValueComparePublishDiagnosticsNotificationSourceId,
    allocator<pair<SourceId, PublishDiagnosticsNotification>>,
    tuple_1<Ptr<SourceId>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureTorqueMacro = TreeEmplaceUniqueClosure<
    pair<Ptr<TorqueMacro>, SourceId>,
    less<pair<Ptr<TorqueMacro>, SourceId>>,
    allocator<pair<Ptr<TorqueMacro>, SourceId>>,
    Ptr<pair<Ptr<TorqueMacro>, SourceId>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureVisitResult = TreeEmplaceUniqueClosure_3<
    __value_type<string, VisitResult>,
    MapValueCompareI8CharTraitsVisitResultString,
    allocator<pair<string, VisitResult>>,
    tuple_1<Ptr<string>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureSourcePosition = TreeEmplaceUniqueClosure_3<
    __value_type<SourceId, VectorSourcePosition>,
    MapValueCompareSourcePositionSourceId,
    allocator<pair<SourceId, VectorSourcePosition>>,
    tuple_1<Ptr<SourceId>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureStringBasicStringExternMacro = TreeEmplaceUniqueClosure_3<
    __value_type<Ptr<ExternMacro>, string>,
    MapValueCompareStringExternMacro,
    allocator<pair<Ptr<ExternMacro>, string>>,
    tuple_1<Ptr<Ptr<ExternMacro>>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureSourceId_2 =
    TreeEmplaceUniqueClosure<SourceId, less<SourceId>, allocator<SourceId>, Ptr<SourceId>>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureSourceId_3 =
    TreeEmplaceUniqueClosure<SourceId, less<SourceId>, allocator<SourceId>, SourceId>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureStringBasicStringLocalValue = TreeEmplaceUniqueClosure<
    __value_type<string, LocalValue>,
    MapValueCompareI8CharTraitsLocalValueString,
    allocator<pair<string, LocalValue>>,
    pair<string, LocalValue>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureStringBasicStringAnnotationParameter = TreeEmplaceUniqueClosure<
    __value_type<string, pair<AnnotationParameter, SourcePosition>>,
    MapValueCompareI8CharTraitsAnnotationParameterString,
    AllocatorStringPairAnnotationParameter,
    pair<string, pair<AnnotationParameter, SourcePosition>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureStringPairSourcePosition = TreeEmplaceUniqueClosureStringPair<
    __value_type<string, SourcePosition>,
    MapValueCompareI8CharTraitsSourcePositionString,
    allocator<pair<string, SourcePosition>>,
    SourcePosition,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureStringPairJsonObject = TreeEmplaceUniqueClosureStringPair<
    __value_type<string, Ptr<JsonObject>>,
    MapValueCompareI8CharTraitsJsonObjectString,
    allocator<pair<string, Ptr<JsonObject>>>,
    Ptr<JsonObject>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureCppInclude =
    TreeEmplaceUniqueClosure<CppInclude, less<CppInclude>, allocator<CppInclude>, CppInclude>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureStringPairSourceId = TreeEmplaceUniqueClosureStringPair<
    __value_type<string, SourceId>,
    MapValueCompareI8CharTraitsSourceIdString,
    allocator<pair<string, SourceId>>,
    SourceId,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureSymbolFn = TreeEmplaceUniqueClosure_3<
    __value_type<Option<unsafe fn(*mut Ptr<i8>) -> bool>, Symbol>,
    MapValueCompareSymbolFn,
    allocator<pair<Option<unsafe fn(*mut Ptr<i8>) -> bool>, Symbol>>,
    tuple_1<Ptr<Option<unsafe fn(*mut Ptr<i8>) -> bool>>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureDefinitionLocation = TreeEmplaceUniqueClosure<
    __value_type<DefinitionLocation, string>,
    MapValueCompareStringDefinitionLocation,
    allocator<pair<DefinitionLocation, string>>,
    pair<DefinitionLocation, string>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureType = TreeEmplaceUniqueClosure<Ptr<Type>, TypeLess, allocator<Ptr<Type>>, Ptr<Type>>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureType_2 =
    TreeEmplaceUniqueClosure<Ptr<Type>, TypeLess, allocator<Ptr<Type>>, Ptr<Ptr<Type>>>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureAggregateType = TreeEmplaceUniqueClosure_3<
    __value_type<string, Ptr<AggregateType>>,
    MapValueCompareI8CharTraitsAggregateTypeString,
    allocator<pair<string, Ptr<AggregateType>>>,
    tuple_1<Ptr<string>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureDeclarable = TreeEmplaceUniqueClosure_3<
    ValueTypeDeclarable,
    __map_value_compare<SourceId, PairSourceIdConst, less<SourceId>>,
    allocator<PairSourceIdConst>,
    tuple_1<Ptr<SourceId>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureStringMap = TreeEmplaceUniqueClosure_3<
    __value_type<string, MapSourcePosition>,
    MapValueCompareI8CharTraitsStringMapI8_2,
    allocator<pair<string, MapSourcePosition>>,
    tuple_1<Ptr<string>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureSourceId = TreeEmplaceUniqueClosure_3<
    __value_type<SourceId, SetSourceId>,
    MapValueCompareSourceIdSourceId,
    allocator<pair<SourceId, SetSourceId>>,
    tuple_1<Ptr<SourceId>>,
>;

pub trait ConstructNodePiecewiseConstructT<T, U, _Args1>: Sized {
    unsafe fn __construct_node(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<_Args1>,
        __args_3: Ptr<tuple_0>,
    ) -> unique_ptr_2<
        __tree_node<__value_type<T, U>, pair<T, U>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
    >;
}

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureJsonValue_2 = TreeEmplaceUniqueClosure_4<
    __value_type<string, JsonValue>,
    MapValueCompareI8CharTraitsJsonValueString,
    allocator<pair<string, JsonValue>>,
    tuple_1<Ptr<string>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureStringBasicStringJsonValue_2 = TreeEmplaceUniqueClosure_2<
    __value_type<string, JsonValue>,
    MapValueCompareI8CharTraitsJsonValueString,
    allocator<pair<string, JsonValue>>,
    pair<string, JsonValue>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureInstanceTypeTree_2 = TreeEmplaceUniqueClosure_2<
    ValueTypeInstanceTypeTreeInstanceTypeTree,
    __map_value_compare<Ptr<InstanceTypeTree>, PairInstanceTypeTree, CompareUnconstrainedTypes>,
    allocator<PairInstanceTypeTree>,
    PairInstanceTypeTree,
>;

pub type TreeEmplaceUniqueClosureStringBasicStringStringBasicString_2 = TreeEmplaceUniqueClosure_2<
    __value_type<string, string>,
    MapValueCompareI8CharTraitsStringBasicString,
    allocator<pair<string, string>>,
    pair<string, string>,
>;

pub type TreeEmplaceUniqueClosureStringBasicStringStringPairTuple = TreeEmplaceUniqueClosure_4<
    __value_type<string, string>,
    MapValueCompareI8CharTraitsStringBasicString,
    allocator<pair<string, string>>,
    tuple_1<Ptr<string>>,
>;

pub type TreeEmplaceUniqueClosureStringPairString_2 = TreeEmplaceUniqueClosureStringPair_2<
    __value_type<string, string>,
    MapValueCompareI8CharTraitsStringBasicString,
    allocator<pair<string, string>>,
    Ptr<string>,
>;

pub type TreeEmplaceUniqueClosureUsize_2 = TreeEmplaceUniqueClosure_4<
    __value_type<string, usize>,
    MapValueCompareI8CharTraitsUsizeString,
    allocator<pair<string, usize>>,
    tuple_1<Ptr<string>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosurePerFileStreams_2 = TreeEmplaceUniqueClosure_4<
    __value_type<SourceId, PerFileStreams>,
    MapValueComparePerFileStreamsSourceId,
    allocator<pair<SourceId, PerFileStreams>>,
    tuple_1<Ptr<SourceId>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureStringPairBitFieldStructDeclaration_2 = TreeEmplaceUniqueClosureStringPair_2<
    __value_type<string, Ptr<BitFieldStructDeclaration>>,
    MapValueCompareI8CharTraitsBitFieldStructDeclarationString,
    allocator<pair<string, Ptr<BitFieldStructDeclaration>>>,
    Ptr<Ptr<BitFieldStructDeclaration>>,
>;

pub type TreeEmplaceUniqueClosureI8_2 = TreeEmplaceUniqueClosure_2<string, less<string>, allocator<string>, string>;

pub type TreeEmplaceUniqueClosureStringBasicStringI8_2 =
    TreeEmplaceUniqueClosure_2<string, less<string>, allocator<string>, Ptr<string>>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureClassType_2 = TreeEmplaceUniqueClosure_4<
    __value_type<string, Ptr<ClassType>>,
    MapValueCompareI8CharTraitsClassTypeString,
    allocator<pair<string, Ptr<ClassType>>>,
    tuple_1<Ptr<string>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureItem_2 =
    TreeEmplaceUniqueClosure_2<Ptr<Item>, less<Ptr<Item>>, allocator<Ptr<Item>>, Ptr<Item>>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureExternMacro_2 = TreeEmplaceUniqueClosure_4<
    ValueTypeExternMacro,
    __map_value_compare<string, PairStringBasicStringExternMacro, less<string>>,
    allocator<PairStringBasicStringExternMacro>,
    tuple_1<Ptr<string>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureSymbolString_2 = TreeEmplaceUniqueClosure_4<
    __value_type<string, Symbol>,
    MapValueCompareI8CharTraitsSymbolString,
    allocator<pair<string, Symbol>>,
    tuple_1<Ptr<string>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosurePublishDiagnosticsNotification_2 = TreeEmplaceUniqueClosure_4<
    __value_type<SourceId, PublishDiagnosticsNotification>,
    MapValueComparePublishDiagnosticsNotificationSourceId,
    allocator<pair<SourceId, PublishDiagnosticsNotification>>,
    tuple_1<Ptr<SourceId>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureTorqueMacro_2 = TreeEmplaceUniqueClosure_2<
    pair<Ptr<TorqueMacro>, SourceId>,
    less<pair<Ptr<TorqueMacro>, SourceId>>,
    allocator<pair<Ptr<TorqueMacro>, SourceId>>,
    Ptr<pair<Ptr<TorqueMacro>, SourceId>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureVisitResult_2 = TreeEmplaceUniqueClosure_4<
    __value_type<string, VisitResult>,
    MapValueCompareI8CharTraitsVisitResultString,
    allocator<pair<string, VisitResult>>,
    tuple_1<Ptr<string>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureSourcePosition_2 = TreeEmplaceUniqueClosure_4<
    __value_type<SourceId, VectorSourcePosition>,
    MapValueCompareSourcePositionSourceId,
    allocator<pair<SourceId, VectorSourcePosition>>,
    tuple_1<Ptr<SourceId>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureStringBasicStringExternMacro_2 = TreeEmplaceUniqueClosure_4<
    __value_type<Ptr<ExternMacro>, string>,
    MapValueCompareStringExternMacro,
    allocator<pair<Ptr<ExternMacro>, string>>,
    tuple_1<Ptr<Ptr<ExternMacro>>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureSourceId_4 =
    TreeEmplaceUniqueClosure_2<SourceId, less<SourceId>, allocator<SourceId>, SourceId>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureSourceId_5 =
    TreeEmplaceUniqueClosure_2<SourceId, less<SourceId>, allocator<SourceId>, Ptr<SourceId>>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureStringBasicStringLocalValue_2 = TreeEmplaceUniqueClosure_2<
    __value_type<string, LocalValue>,
    MapValueCompareI8CharTraitsLocalValueString,
    allocator<pair<string, LocalValue>>,
    pair<string, LocalValue>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureStringBasicStringAnnotationParameter_2 = TreeEmplaceUniqueClosure_2<
    __value_type<string, pair<AnnotationParameter, SourcePosition>>,
    MapValueCompareI8CharTraitsAnnotationParameterString,
    AllocatorStringPairAnnotationParameter,
    pair<string, pair<AnnotationParameter, SourcePosition>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureStringPairSourcePosition_2 = TreeEmplaceUniqueClosureStringPair_2<
    __value_type<string, SourcePosition>,
    MapValueCompareI8CharTraitsSourcePositionString,
    allocator<pair<string, SourcePosition>>,
    SourcePosition,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureStringPairJsonObject_2 = TreeEmplaceUniqueClosureStringPair_2<
    __value_type<string, Ptr<JsonObject>>,
    MapValueCompareI8CharTraitsJsonObjectString,
    allocator<pair<string, Ptr<JsonObject>>>,
    Ptr<JsonObject>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureCppInclude_2 =
    TreeEmplaceUniqueClosure_2<CppInclude, less<CppInclude>, allocator<CppInclude>, CppInclude>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureStringPairSourceId_2 = TreeEmplaceUniqueClosureStringPair_2<
    __value_type<string, SourceId>,
    MapValueCompareI8CharTraitsSourceIdString,
    allocator<pair<string, SourceId>>,
    SourceId,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureSymbolFn_2 = TreeEmplaceUniqueClosure_4<
    __value_type<Option<unsafe fn(*mut Ptr<i8>) -> bool>, Symbol>,
    MapValueCompareSymbolFn,
    allocator<pair<Option<unsafe fn(*mut Ptr<i8>) -> bool>, Symbol>>,
    tuple_1<Ptr<Option<unsafe fn(*mut Ptr<i8>) -> bool>>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureDefinitionLocation_2 = TreeEmplaceUniqueClosure_2<
    __value_type<DefinitionLocation, string>,
    MapValueCompareStringDefinitionLocation,
    allocator<pair<DefinitionLocation, string>>,
    pair<DefinitionLocation, string>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureType_3 =
    TreeEmplaceUniqueClosure_2<Ptr<Type>, TypeLess, allocator<Ptr<Type>>, Ptr<Type>>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureType_4 =
    TreeEmplaceUniqueClosure_2<Ptr<Type>, TypeLess, allocator<Ptr<Type>>, Ptr<Ptr<Type>>>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureAggregateType_2 = TreeEmplaceUniqueClosure_4<
    __value_type<string, Ptr<AggregateType>>,
    MapValueCompareI8CharTraitsAggregateTypeString,
    allocator<pair<string, Ptr<AggregateType>>>,
    tuple_1<Ptr<string>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureDeclarable_2 = TreeEmplaceUniqueClosure_4<
    ValueTypeDeclarable,
    __map_value_compare<SourceId, PairSourceIdConst, less<SourceId>>,
    allocator<PairSourceIdConst>,
    tuple_1<Ptr<SourceId>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureStringMap_2 = TreeEmplaceUniqueClosure_4<
    __value_type<string, MapSourcePosition>,
    MapValueCompareI8CharTraitsStringMapI8_2,
    allocator<pair<string, MapSourcePosition>>,
    tuple_1<Ptr<string>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureSourceId_6 = TreeEmplaceUniqueClosure_4<
    __value_type<SourceId, SetSourceId>,
    MapValueCompareSourceIdSourceId,
    allocator<pair<SourceId, SetSourceId>>,
    tuple_1<Ptr<SourceId>>,
>;

pub trait FindEqualWithHintHeapObjectHeader<_Tp>: Sized {
    unsafe fn __find_equal(
        &self,
        __hint: __tree_const_iterator<_Tp, Ptr<__tree_node<_Tp, _Tp>>>,
        __dummy: Ptr<Ptr<__tree_node_base>>,
        __v: Ptr<_Tp>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>>;
}

pub trait FindEqualWithHint<_Tp, T, _Key>: Sized {
    unsafe fn __find_equal(
        &self,
        __hint: __tree_const_iterator<_Tp, Ptr<__tree_node<_Tp, T>>>,
        __dummy: Ptr<Ptr<__tree_node_base>>,
        __v: Ptr<_Key>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>>;
}

#[cfg(feature = "v8")]
impl<_Tp: Copy, _Args0: Copy, _Compare: Copy> EmplaceHintUnique<_Tp, __tree_node<_Tp, _Tp>, _Args0>
    for __tree<_Tp, _Compare, allocator<_Tp>>
where
    unique_ptr_2<__tree_node<_Tp, _Tp>, __tree_node_destructor<allocator<__tree_node<_Tp, _Tp>>>>: rt::Destroy,
    __priority_tag_1: TryKeyExtractionImpl<
            _Tp,
            _Tp,
            _Tp,
            __tree_node<_Tp, _Tp>,
            _Tp,
            pair<__tree_iterator<_Tp, Ptr<__tree_node<_Tp, _Tp>>>, bool>,
            _Args0,
        >,
    Self: FindEqualWithHintHeapObjectHeader<_Tp>,
    Ptr<_Tp>: ConstructAtChunkSourceChunk<_Tp, _Args0, 0, 0, false>,
{
    #[inline(always)]
    unsafe fn __emplace_hint_unique(
        &self,
        __p: __tree_const_iterator<_Tp, Ptr<__tree_node<_Tp, _Tp>>>,
        __args: Ptr<_Tp>,
    ) -> pair<__tree_iterator<_Tp, Ptr<__tree_node<_Tp, _Tp>>>, bool> {
        __tree::<_Tp, _Compare, allocator<_Tp>>::__emplace_hint_unique::<_Args0>(self, __p, __args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(TreeI32I32Allocator as EmplaceHintUnique<i32, __tree_node_2<i32>, i32>: __emplace_hint_unique(&self, __p: __tree_const_iterator<i32, Ptr<__tree_node_2<i32>>>, __args: Ptr<i32>) -> PairI32TreeIterator = Self::__emplace_hint_unique_i32);
#[cfg(feature = "v8")]
rt::forward!(TreeU16 as InsertRangeUnique<Ptr<u16>>: __insert_range_unique(&self, __first: Ptr<u16>, __last: Ptr<u16>) = Self::__insert_range_unique_ptr);
#[cfg(feature = "unittests")]
rt::forward!(TreeI32I32Allocator as InsertRangeUnique<Ptr<i32>>: __insert_range_unique(&self, __first: Ptr<i32>, __last: Ptr<i32>) = Self::__insert_range_unique_ptr);
#[cfg(feature = "torque_base")]
rt::forward!(__tree<Ptr<Type>, TypeLess, allocator<Ptr<Type>>> as InsertRangeUnique<Ptr<Ptr<Type>>>: __insert_range_unique(&self, __first: Ptr<Ptr<Type>>, __last: Ptr<Ptr<Type>>) = Self::__insert_range_unique);

#[cfg(feature = "unittests")]
impl<T: Copy> map::InsertRangeUnique<Ptr<pair<T, i32>>>
    for __tree<__value_type<T, i32>, __map_value_compare<T, pair<T, i32>, less<T>>, allocator<pair<T, i32>>>
where
    unique_ptr_2<
        __tree_node_2<__value_type<T, i32>, pair<T, i32>>,
        __tree_node_destructor<allocator<__tree_node_2<__value_type<T, i32>, pair<T, i32>>>>,
    >: rt::Destroy,
    less<T>: small_map::Call<T>,
    Self: FindEqual<T> + FindEqual<pair<T, i32>>,
{
    #[inline(always)]
    unsafe fn __insert_range_unique(&self, __first: Ptr<pair<T, i32>>, __last: Ptr<pair<T, i32>>) {
        __tree::<__value_type<T, i32>, __map_value_compare<T, pair<T, i32>, less<T>>, allocator<pair<T, i32>>>::__insert_range_unique(self, __first, __last)
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeJitAllocation as map::InsertRangeUnique<MapIteratorJitAllocation>: __insert_range_unique(&self, __first: MapIteratorJitAllocation, __last: MapIteratorJitAllocation) = Self::__insert_range_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeTree as InsertRangeUniqueU32<__map_iterator<TreeIteratorTree>>: __insert_range_unique(&self, __first: __map_iterator<TreeIteratorTree>, __last: __map_iterator<TreeIteratorTree>) = Self::__insert_range_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeAssessment as InsertRangeUniqueU32<MapConstIteratorAssessment>: __insert_range_unique(&self, __first: MapConstIteratorAssessment, __last: MapConstIteratorAssessment) = Self::__insert_range_unique);
#[cfg(feature = "unittests")]
rt::forward!(TreeI8Array as map::InsertRangeUnique<Ptr<pair<ShuffleKey, array<i8, 16>>>>: __insert_range_unique(&self, __first: Ptr<pair<ShuffleKey, array<i8, 16>>>, __last: Ptr<pair<ShuffleKey, array<i8, 16>>>) = Self::__insert_range_unique);
#[cfg(feature = "unittests")]
rt::forward!(__tree<string, LengthThenLex, allocator<string>> as InsertRangeUnique<__tree_const_iterator<string, Ptr<__tree_node<string, string>>>>: __insert_range_unique(&self, __first: __tree_const_iterator<string, Ptr<__tree_node<string, string>>>, __last: __tree_const_iterator<string, Ptr<__tree_node<string, string>>>) = Self::__insert_range_unique);
#[cfg(feature = "torque_base")]
rt::forward!(TreeI8CharTraitsString as InsertRangeUnique<Ptr<string>>: __insert_range_unique(&self, __first: Ptr<string>, __last: Ptr<string>) = Self::__insert_range_unique_string);
#[cfg(feature = "v8")]
rt::forward!(TreeI8CharTraitsStringView as InsertRangeUnique<Ptr<string_view>>: __insert_range_unique(&self, __first: Ptr<string_view>, __last: Ptr<string_view>) = Self::__insert_range_unique);
#[cfg(feature = "unittests")]
rt::forward!(TreeUsizeUsize as InsertRangeUnique<Ptr<usize>>: __insert_range_unique(&self, __first: Ptr<usize>, __last: Ptr<usize>) = Self::__insert_range_unique);

#[cfg(feature = "v8")]
impl<T: Copy> InsertRangeUnique<Ptr<Ptr<T>>> for __tree<Ptr<T>, less<Ptr<T>>, allocator<Ptr<T>>>
where
    unique_ptr_2<__tree_node<Ptr<T>, Ptr<T>>, __tree_node_destructor<allocator<__tree_node<Ptr<T>, Ptr<T>>>>>:
        rt::Destroy,
    Ptr<Ptr<T>>: ConstructAtChunkSourceChunk<Ptr<T>, Ptr<Ptr<T>>, 0, 0, false>,
    Self: FindEqual<Ptr<T>>,
{
    #[inline(always)]
    unsafe fn __insert_range_unique(&self, __first: Ptr<Ptr<T>>, __last: Ptr<Ptr<T>>) {
        __tree::<Ptr<T>, less<Ptr<T>>, allocator<Ptr<T>>>::__insert_range_unique(self, __first, __last)
    }
}

#[cfg(feature = "redline")]
rt::forward!(TreeU32U32Allocator as InsertRangeUnique<__wrap_iter<Ptr<u32>>>: __insert_range_unique(&self, __first: __wrap_iter<Ptr<u32>>, __last: __wrap_iter<Ptr<u32>>) = Self::__insert_range_unique_u32);
#[cfg(feature = "unittests")]
rt::forward!(__tree<AddressRegion, StartAddressLess, allocator<AddressRegion>> as InsertRangeUnique<Ptr<AddressRegion>>: __insert_range_unique(&self, __first: Ptr<AddressRegion>, __last: Ptr<AddressRegion>) = Self::__insert_range_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeElementsKind as InsertRangeUnique<Ptr<ElementsKind>>: __insert_range_unique(&self, __first: Ptr<ElementsKind>, __last: Ptr<ElementsKind>) = Self::__insert_range_unique_ptr_2);
#[cfg(feature = "unittests")]
rt::forward!(TreeOpIndexAllocator as InsertRangeUnique<Ptr<OpIndex>>: __insert_range_unique(&self, __first: Ptr<OpIndex>, __last: Ptr<OpIndex>) = Self::__insert_range_unique_ptr_2);
#[cfg(feature = "unittests")]
rt::forward!(__tree<PositionTableEntry, PositionTableEntryComparer, allocator<PositionTableEntry>> as InsertRangeUnique<__wrap_iter<Ptr<PositionTableEntry>>>: __insert_range_unique(&self, __first: __wrap_iter<Ptr<PositionTableEntry>>, __last: __wrap_iter<Ptr<PositionTableEntry>>) = Self::__insert_range_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeInstructionOperand_2 as InsertRangeUniqueInlinedAllocation<InstructionOperand, __tree_const_iterator<InstructionOperand, Ptr<__tree_node<InstructionOperand, InstructionOperand>>>>: __insert_range_unique(&self, __first: __tree_const_iterator<InstructionOperand, Ptr<__tree_node<InstructionOperand, InstructionOperand>>>, __last: __tree_const_iterator<InstructionOperand, Ptr<__tree_node<InstructionOperand, InstructionOperand>>>) = Self::__insert_range_unique);

#[cfg(feature = "v8")]
impl<_Tp: Copy> InsertRangeUniqueInlinedAllocation<_Tp, __tree_const_iterator<_Tp, Ptr<__tree_node<_Tp, _Tp>>>>
    for __tree_2<_Tp, less<_Tp>, ZoneAllocator<_Tp>, ZoneAllocator<__tree_node<_Tp, _Tp>>>
where
    unique_ptr_2<__tree_node<_Tp, _Tp>, __tree_node_destructor<ZoneAllocator<__tree_node<_Tp, _Tp>>>>: rt::Destroy,
    Ptr<_Tp>: ConstructAtChunkSourceChunk<_Tp, Ptr<_Tp>, 0, 0, false>,
    less<_Tp>: small_map::Call<_Tp>,
    LessVoid: utility::CallWithValue<_Tp, Ptr<_Tp>>,
{
    #[inline(always)]
    unsafe fn __insert_range_unique(
        &self,
        __first: __tree_const_iterator<_Tp, Ptr<__tree_node<_Tp, _Tp>>>,
        __last: __tree_const_iterator<_Tp, Ptr<__tree_node<_Tp, _Tp>>>,
    ) {
        __tree_2::<_Tp, less<_Tp>, ZoneAllocator<_Tp>, ZoneAllocator<__tree_node<_Tp, _Tp>>>::__insert_range_unique(
            self, __first, __last,
        )
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(TreeInsertRangeUniqueClosure<Ptr<Type>, TypeLess> as CallWithKeyType<Ptr<Type>>: call(&self, __key: Ptr<Ptr<Type>>, __val: Ptr<Ptr<Type>>) = Self::call);
#[cfg(feature = "torque_base")]
rt::forward!(TreeInsertRangeUniqueClosure<string, less<string>> as CallWithKeyType<string>: call(&self, __key: Ptr<string>, __val: Ptr<string>) = Self::call);

pub trait Less: Sized {
    unsafe fn __less(&self) -> bool;
}

pub trait Greater: Sized {
    unsafe fn __greater(&self) -> bool;
}

impl<T: Copy, _Compare: Copy> LowerUpperBoundUniqueImpl<Ptr<T>> for __tree<Ptr<T>, _Compare, allocator<Ptr<T>>>
where
    __lazy_compare_result<_Compare, Ptr<T>>: Less + Greater,
{
    #[inline(always)]
    unsafe fn __lower_upper_bound_unique_impl(&self, __v: Ptr<Ptr<T>>) -> Ptr<__tree_end_node> {
        __tree::<Ptr<T>, _Compare, allocator<Ptr<T>>>::__lower_upper_bound_unique_impl(self, __v)
    }
}

impl<T: Copy, U: Copy> LowerUpperBoundUniqueImpl<Ptr<T>>
    for __tree<
        __value_type<Ptr<T>, U>,
        __map_value_compare<Ptr<T>, pair<Ptr<T>, U>, less<Ptr<T>>>,
        allocator<pair<Ptr<T>, U>>,
    >
{
    #[inline(always)]
    unsafe fn __lower_upper_bound_unique_impl(&self, __v: Ptr<Ptr<T>>) -> Ptr<__tree_end_node> {
        __tree::<
            __value_type<Ptr<T>, U>,
            __map_value_compare<Ptr<T>, pair<Ptr<T>, U>, less<Ptr<T>>>,
            allocator<pair<Ptr<T>, U>>,
        >::__lower_upper_bound_unique_impl(self, __v)
    }
}

impl<_Key: Copy, T: Copy> LowerUpperBoundUniqueImplAddressRegion<_Key>
    for __tree<__value_type<_Key, T>, __map_value_compare<_Key, pair<_Key, T>, less<_Key>>, allocator<pair<_Key, T>>>
where
    __lazy_compare_result<less<_Key>, _Key>: Less + Greater,
{
    #[inline(always)]
    unsafe fn __lower_upper_bound_unique_impl(&self, __v: Ptr<_Key>) -> Ptr<__tree_end_node> {
        __tree::<__value_type<_Key, T>, __map_value_compare<_Key, pair<_Key, T>, less<_Key>>, allocator<pair<_Key, T>>>::__lower_upper_bound_unique_impl_lower_bound_2(self, __v)
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeI32I32Allocator_2 as LowerUpperBoundUniqueImpl<i32>: __lower_upper_bound_unique_impl(&self, __v: Ptr<i32>) -> Ptr<__tree_end_node> = Self::__lower_upper_bound_unique_impl_no_lower_bound);
#[cfg(feature = "v8")]
rt::forward!(TreeU32U32Pair as LowerUpperBoundUniqueImpl<u32>: __lower_upper_bound_unique_impl(&self, __v: Ptr<u32>) -> Ptr<__tree_end_node> = Self::__lower_upper_bound_unique_impl_no_lower_bound);
#[cfg(feature = "v8")]
rt::forward!(TreeUsizePairUsize as LowerUpperBoundUniqueImpl<usize>: __lower_upper_bound_unique_impl(&self, __v: Ptr<usize>) -> Ptr<__tree_end_node> = Self::__lower_upper_bound_unique_impl_usize);
#[cfg(feature = "v8")]
rt::forward!(TreeRangeStack as LowerUpperBoundUniqueImpl<usize>: __lower_upper_bound_unique_impl(&self, __v: Ptr<usize>) -> Ptr<__tree_end_node> = Self::__lower_upper_bound_unique_impl_usize);
#[cfg(feature = "v8")]
rt::forward!(TreeJitAllocation as LowerUpperBoundUniqueImpl<usize>: __lower_upper_bound_unique_impl(&self, __v: Ptr<usize>) -> Ptr<__tree_end_node> = Self::__lower_upper_bound_unique_impl_usize);
#[cfg(feature = "v8")]
rt::forward!(TreeWasmCodeUniquePtr as LowerUpperBoundUniqueImpl<usize>: __lower_upper_bound_unique_impl(&self, __v: Ptr<usize>) -> Ptr<__tree_end_node> = Self::__lower_upper_bound_unique_impl);
#[cfg(feature = "v8")]
rt::forward!(TreeUsizeUsizeValueType as LowerUpperBoundUniqueImpl<usize>: __lower_upper_bound_unique_impl(&self, __v: Ptr<usize>) -> Ptr<__tree_end_node> = Self::__lower_upper_bound_unique_impl);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> LowerUpperBoundUniqueImpl<usize>
    for __tree<__value_type<usize, Ptr<T>>, __map_value_compare<usize, pair<usize, Ptr<T>>, less<usize>>, U>
{
    #[inline(always)]
    unsafe fn __lower_upper_bound_unique_impl(&self, __v: Ptr<usize>) -> Ptr<__tree_end_node> {
        __tree::<__value_type<usize, Ptr<T>>, __map_value_compare<usize, pair<usize, Ptr<T>>, less<usize>>, U>::__lower_upper_bound_unique_impl(self, __v)
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeJitAllocation as LowerUpperBoundUniqueImplAddressRegion<usize>: __lower_upper_bound_unique_impl(&self, __v: Ptr<usize>) -> Ptr<__tree_end_node> = Self::__lower_upper_bound_unique_impl_usize_value_type);
#[cfg(feature = "v8")]
rt::forward!(__tree<AddressRegion, StartAddressLess, allocator<AddressRegion>> as LowerUpperBoundUniqueImplAddressRegion<AddressRegion>: __lower_upper_bound_unique_impl(&self, __v: Ptr<AddressRegion>) -> Ptr<__tree_end_node> = Self::__lower_upper_bound_unique_impl_lower_bound);

impl<T: Copy, U: Copy> LowerUpperBoundUniqueImplAddressRegion<Ptr<T>> for __tree<Ptr<T>, U, allocator<Ptr<T>>>
where
    __lazy_compare_result<U, Ptr<T>>: Less + Greater,
{
    #[inline(always)]
    unsafe fn __lower_upper_bound_unique_impl(&self, __v: Ptr<Ptr<T>>) -> Ptr<__tree_end_node> {
        __tree::<Ptr<T>, U, allocator<Ptr<T>>>::__lower_upper_bound_unique_impl_lower_bound(self, __v)
    }
}

pub trait LowerUpperBoundUniqueImplAddressRegion<_Key>: Sized {
    unsafe fn __lower_upper_bound_unique_impl(&self, __v: Ptr<_Key>) -> Ptr<__tree_end_node>;
}

pub trait LowerUpperBoundUniqueImpl<_Key>: Sized {
    unsafe fn __lower_upper_bound_unique_impl(&self, __v: Ptr<_Key>) -> Ptr<__tree_end_node>;
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy> Destroy<__tree_node<T, U>>
    for __tree_2<T, V, ZoneAllocator<U>, ZoneAllocator<__tree_node<T, U>>>
{
    #[inline(always)]
    unsafe fn destroy(&self, __nd: Ptr<__tree_node<T, U>>) {
        __tree_2::<T, V, ZoneAllocator<U>, ZoneAllocator<__tree_node<T, U>>>::destroy_with_nd::<__tree_node<T, U>>(
            self, __nd,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(TreeI32I32RecyclingZoneAllocator as Destroy<__tree_node_2<i32>>: destroy(&self, __nd: Ptr<__tree_node_2<i32>>) = Self::destroy_with_nd::<__tree_node_2<i32>>);

#[cfg(feature = "v8")]
impl<_Tp: Copy, T: Copy, _Compare: Copy> Destroy<__tree_node_2<_Tp, T>>
    for __tree_2<_Tp, _Compare, ZoneAllocator<T>, ZoneAllocator<__tree_node_2<_Tp, T>>>
{
    #[inline(always)]
    unsafe fn destroy(&self, __nd: Ptr<__tree_node_2<_Tp, T>>) {
        __tree_2::<_Tp, _Compare, ZoneAllocator<T>, ZoneAllocator<__tree_node_2<_Tp, T>>>::destroy_with_nd_2(self, __nd)
    }
}

impl<T: Copy> AssignValue_2<T, i32, Ptr<pair<T, i32>>>
    for __tree<__value_type<T, i32>, __map_value_compare<T, pair<T, i32>, less<T>>, allocator<pair<T, i32>>>
{
    #[inline(always)]
    unsafe fn __assign_value(__lhs: Ptr<pair<T, i32>>, __rhs: Ptr<pair<T, i32>>) {
        __tree::<__value_type<T, i32>, __map_value_compare<T, pair<T, i32>, less<T>>, allocator<pair<T, i32>>>::__assign_value(__lhs, __rhs)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> AssignValue<i32, T, Ptr<pair<i32, T>>>
    for __tree_2<
        __value_type<i32, T>,
        __map_value_compare<i32, pair<i32, T>, less<i32>>,
        ZoneAllocator<pair<i32, T>>,
        ZoneAllocator<U>,
    >
{
    #[inline(always)]
    unsafe fn __assign_value(__lhs: Ptr<pair<i32, T>>, __rhs: Ptr<pair<i32, T>>) {
        __tree_2::<
            __value_type<i32, T>,
            __map_value_compare<i32, pair<i32, T>, less<i32>>,
            ZoneAllocator<pair<i32, T>>,
            ZoneAllocator<U>,
        >::__assign_value(__lhs, __rhs)
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeNodePersistentMapU32 as AssignValue<u32, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>, Ptr<pair<u32, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>>>: __assign_value(__lhs: Ptr<pair<u32, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>>, __rhs: Ptr<pair<u32, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>>) = Self::__assign_value);

#[cfg(feature = "v8")]
impl<T: Copy> AssignValue<Ptr<Node>, T, Ptr<pair<Ptr<Node>, T>>>
    for __tree_2<
        __value_type<Ptr<Node>, T>,
        __map_value_compare<Ptr<Node>, pair<Ptr<Node>, T>, less<Ptr<Node>>>,
        ZoneAllocator<pair<Ptr<Node>, T>>,
        ZoneAllocator<__tree_node<__value_type<Ptr<Node>, T>, pair<Ptr<Node>, T>>>,
    >
{
    #[inline(always)]
    unsafe fn __assign_value(__lhs: Ptr<pair<Ptr<Node>, T>>, __rhs: Ptr<pair<Ptr<Node>, T>>) {
        __tree_2::<
            __value_type<Ptr<Node>, T>,
            __map_value_compare<Ptr<Node>, pair<Ptr<Node>, T>, less<Ptr<Node>>>,
            ZoneAllocator<pair<Ptr<Node>, T>>,
            ZoneAllocator<__tree_node<__value_type<Ptr<Node>, T>, pair<Ptr<Node>, T>>>,
        >::__assign_value(__lhs, __rhs)
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeNodeVariable as AssignValue<Variable, Ptr<Node>, Ptr<pair<Variable, Ptr<Node>>>>: __assign_value(__lhs: Ptr<pair<Variable, Ptr<Node>>>, __rhs: Ptr<pair<Variable, Ptr<Node>>>) = Self::__assign_value);

#[cfg(feature = "v8")]
impl<T: Copy> AssignValue<pair<Ptr<Node>, usize>, T, Ptr<pair<pair<Ptr<Node>, usize>, T>>>
    for __tree_2<
        __value_type<pair<Ptr<Node>, usize>, T>,
        __map_value_compare<pair<Ptr<Node>, usize>, pair<pair<Ptr<Node>, usize>, T>, less<pair<Ptr<Node>, usize>>>,
        ZoneAllocator<pair<pair<Ptr<Node>, usize>, T>>,
        ZoneAllocator<__tree_node<__value_type<pair<Ptr<Node>, usize>, T>, pair<pair<Ptr<Node>, usize>, T>>>,
    >
{
    #[inline(always)]
    unsafe fn __assign_value(__lhs: Ptr<pair<pair<Ptr<Node>, usize>, T>>, __rhs: Ptr<pair<pair<Ptr<Node>, usize>, T>>) {
        __tree_2::<
            __value_type<pair<Ptr<Node>, usize>, T>,
            __map_value_compare<pair<Ptr<Node>, usize>, pair<pair<Ptr<Node>, usize>, T>, less<pair<Ptr<Node>, usize>>>,
            ZoneAllocator<pair<pair<Ptr<Node>, usize>, T>>,
            ZoneAllocator<__tree_node<__value_type<pair<Ptr<Node>, usize>, T>, pair<pair<Ptr<Node>, usize>, T>>>,
        >::__assign_value_node(__lhs, __rhs)
    }
}

#[cfg(feature = "benchmarks")]
rt::forward!(TreeCounter as AssignValue_2<string, Counter, Ptr<pair<string, Counter>>>: __assign_value(__lhs: Ptr<pair<string, Counter>>, __rhs: Ptr<pair<string, Counter>>) = Self::__assign_value);
#[cfg(feature = "v8")]
rt::forward!(TreeStringBasicStringString as AssignValue_2<string, string, Ptr<pair<string, string>>>: __assign_value(__lhs: Ptr<pair<string, string>>, __rhs: Ptr<pair<string, string>>) = Self::__assign_value);

pub type TreeDeleterU16 = __tree_deleter<u16, less<u16>, allocator<u16>, allocator<__tree_node_2<u16>>>;

#[cfg(feature = "unittests")]
pub type TreeDeleterCopyAssignable = __tree_deleter<
    Ptr<CopyAssignable>,
    less<Ptr<CopyAssignable>>,
    allocator<Ptr<CopyAssignable>>,
    allocator<__tree_node<Ptr<CopyAssignable>, Ptr<CopyAssignable>>>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterMemoryChunk = __tree_deleter<
    Ptr<MemoryChunk>,
    less<Ptr<MemoryChunk>>,
    allocator<Ptr<MemoryChunk>>,
    allocator<__tree_node<Ptr<MemoryChunk>, Ptr<MemoryChunk>>>,
>;

#[cfg(feature = "unittests")]
pub type TreeDeleterMoveAssignable = __tree_deleter<
    Ptr<MoveAssignable>,
    less<Ptr<MoveAssignable>>,
    allocator<Ptr<MoveAssignable>>,
    allocator<__tree_node<Ptr<MoveAssignable>, Ptr<MoveAssignable>>>,
>;

#[cfg(feature = "unittests")]
pub type TreeDeleterNotAssignable = __tree_deleter<
    Ptr<NotAssignable>,
    less<Ptr<NotAssignable>>,
    allocator<Ptr<NotAssignable>>,
    allocator<__tree_node<Ptr<NotAssignable>, Ptr<NotAssignable>>>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterBlockCmp =
    __tree_deleter<Ptr<Block>, BlockCmp, ZoneAllocator<Ptr<Block>>, ZoneAllocator<__tree_node<Ptr<Block>, Ptr<Block>>>>;

#[cfg(feature = "torque_base")]
pub type TreeDeleterItem =
    __tree_deleter<Ptr<Item>, less<Ptr<Item>>, allocator<Ptr<Item>>, allocator<__tree_node<Ptr<Item>, Ptr<Item>>>>;

#[cfg(feature = "torque_base")]
pub type TreeDeleterTypeLess =
    __tree_deleter<Ptr<Type>, TypeLess, allocator<Ptr<Type>>, allocator<__tree_node<Ptr<Type>, Ptr<Type>>>>;

#[cfg(feature = "unittests")]
pub type TreeDeleterBasePage = __tree_deleter<
    Ptr<BasePage>,
    less<Ptr<BasePage>>,
    allocator<Ptr<BasePage>>,
    allocator<__tree_node<Ptr<BasePage>, Ptr<BasePage>>>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterHeapObjectHeader = __tree_deleter<
    Ptr<HeapObjectHeader>,
    less<Ptr<HeapObjectHeader>>,
    allocator<Ptr<HeapObjectHeader>>,
    allocator<__tree_node<Ptr<HeapObjectHeader>, Ptr<HeapObjectHeader>>>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterOldToNewRememberedSetStruct = __tree_deleter<
    WeakCallbackItem,
    OldToNewRememberedSetStruct,
    allocator<WeakCallbackItem>,
    allocator<__tree_node<WeakCallbackItem, WeakCallbackItem>>,
>;

pub type TreeDeleterF64F64 = __tree_deleter<f64, less<f64>, allocator<f64>, allocator<__tree_node<f64, f64>>>;

pub type TreeDeleterF32 = __tree_deleter<f32, less<f32>, allocator<f32>, allocator<__tree_node_2<f32>>>;

pub type TreeDeleterI32I32Allocator = __tree_deleter<i32, less<i32>, allocator<i32>, allocator<__tree_node_2<i32>>>;

#[cfg(feature = "unittests")]
pub type TreeDeleterI32I32RecyclingZoneAllocator =
    __tree_deleter<i32, less<i32>, RecyclingZoneAllocator<i32>, RecyclingZoneAllocator<__tree_node_2<i32>>>;

#[cfg(feature = "unittests")]
pub type TreeDeleterI32ZoneIntAllocator =
    __tree_deleter<i32, less<i32>, ZoneIntAllocator, ZoneAllocator<__tree_node_2<i32>>>;

#[cfg(feature = "unittests")]
pub type TreeDeleterIterationOrder = __tree_deleter<
    i32,
    IterationOrder<i32, i32, PersistentMapTestIterationOrderTestTestBodyBadHash>,
    allocator<i32>,
    allocator<__tree_node_2<i32>>,
>;

pub type TreeDeleterI64 = __tree_deleter<i64, less<i64>, allocator<i64>, allocator<__tree_node<i64, i64>>>;

pub type TreeDeleterIsize = __tree_deleter<isize, less<isize>, allocator<isize>, allocator<__tree_node<isize, isize>>>;

#[cfg(feature = "unittests")]
pub type TreeDeleterRuneRangeLess =
    __tree_deleter<RuneRange, RuneRangeLess, allocator<RuneRange>, allocator<__tree_node_2<RuneRange>>>;

pub type TreeDeleterI16 = __tree_deleter<i16, less<i16>, allocator<i16>, allocator<__tree_node_2<i16>>>;

pub type TreeDeleterI8 = __tree_deleter<i8, less<i8>, allocator<i8>, allocator<__tree_node_2<i8>>>;

#[cfg(feature = "benchmarks")]
pub type TreeDeleterObjectTemplate = __tree_deleter<
    __value_type<Ptr<WrapperTypeInfo>, Global<ObjectTemplate>>,
    MapValueCompareObjectTemplateWrapperTypeInfo,
    allocator<pair<Ptr<WrapperTypeInfo>, Global<ObjectTemplate>>>,
    allocator<TreeNodeObjectTemplate>,
>;

#[cfg(feature = "torque_base")]
pub type TreeDeleterSymbolFn = __tree_deleter<
    __value_type<Option<unsafe fn(*mut Ptr<i8>) -> bool>, Symbol>,
    MapValueCompareSymbolFn,
    allocator<pair<Option<unsafe fn(*mut Ptr<i8>) -> bool>, Symbol>>,
    allocator<TreeNodeSymbolFn>,
>;

pub type TreeDeleterStringConst = __tree_deleter<
    __value_type<string, string>,
    MapValueCompareI8CharTraitsStringConst,
    allocator<pair<string, string>>,
    allocator<TreeNodeStringConst>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterMeasureUnit = __tree_deleter<
    __value_type<string, MeasureUnit>,
    MapValueCompareI8CharTraitsMeasureUnit,
    allocator<pair<string, MeasureUnit>>,
    allocator<TreeNodeMeasureUnit>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterPageMemoryRegion = __tree_deleter<
    __value_type<Ptr<u8>, Ptr<PageMemoryRegion>>,
    MapValueComparePageMemoryRegionStr,
    allocator<pair<Ptr<u8>, Ptr<PageMemoryRegion>>>,
    allocator<TreeNodePageMemoryRegion>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterSourceTextModuleDescriptorEntry = __tree_deleter<
    __value_type<Ptr<AstRawString>, Ptr<SourceTextModuleDescriptorEntry>>,
    MapValueCompareSourceTextModuleDescriptorEntryAstRawString,
    ZoneAllocator<pair<Ptr<AstRawString>, Ptr<SourceTextModuleDescriptorEntry>>>,
    ZoneAllocator<TreeNodeSourceTextModuleDescriptorEntry>,
>;

#[cfg(feature = "torque_base")]
pub type TreeDeleterStringBasicStringExternMacro = __tree_deleter<
    __value_type<Ptr<ExternMacro>, string>,
    MapValueCompareStringExternMacro,
    allocator<pair<Ptr<ExternMacro>, string>>,
    allocator<TreeNodeStringBasicStringExternMacro>,
>;

pub type TreeDeleterU8Ptr = __tree_deleter<
    __value_type<Ptr<Ptr<rt::c_void>>, Ptr<u8>>,
    MapValueCompareU8PtrPtr,
    allocator<pair<Ptr<Ptr<rt::c_void>>, Ptr<u8>>>,
    allocator<TreeNodeU8Ptr>,
>;

#[cfg(feature = "cctest")]
pub type TreeDeleterCodeEventEntry = __tree_deleter<
    __value_type<Ptr<rt::c_void>, CodeEventEntry>,
    MapValueCompareCodeEventEntryPtr,
    allocator<pair<Ptr<rt::c_void>, CodeEventEntry>>,
    allocator<TreeNodeCodeEventEntry>,
>;

#[cfg(feature = "testing")]
pub type TreeDeleterMockObjectState = __tree_deleter<
    __value_type<Ptr<rt::c_void>, MockObjectState>,
    MapValueCompareMockObjectStatePtr,
    allocator<pair<Ptr<rt::c_void>, MockObjectState>>,
    allocator<TreeNodeMockObjectState>,
>;

pub type TreeDeleterTask = __tree_deleter<
    ValueTypeTask,
    __map_value_compare<f64, PairF64Const, less<f64>>,
    allocator<PairF64Const>,
    allocator<__tree_node<ValueTypeTask, PairF64Const>>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterU32F64 = __tree_deleter<
    __value_type<f64, u32>,
    MapValueCompareU32F64,
    ZoneAllocator<pair<f64, u32>>,
    ZoneAllocator<TreeNodeU32F64>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterOsrScopeState = __tree_deleter<
    __value_type<i32, OsrScopeState>,
    MapValueCompareOsrScopeStateI32,
    ZoneAllocator<pair<i32, OsrScopeState>>,
    ZoneAllocator<TreeNodeOsrScopeState>,
>;

#[cfg(feature = "benchmarks")]
pub type TreeDeleterPerFamilyRunReports = __tree_deleter<
    __value_type<i32, PerFamilyRunReports>,
    MapValueComparePerFamilyRunReportsI32,
    allocator<pair<i32, PerFamilyRunReports>>,
    allocator<TreeNodePerFamilyRunReports>,
>;

#[cfg(feature = "unittests")]
pub type TreeDeleterInstruction = __tree_deleter<
    __value_type<i32, Ptr<Instruction>>,
    MapValueCompareInstruction,
    allocator<pair<i32, Ptr<Instruction>>>,
    allocator<TreeNodeInstruction>,
>;

#[cfg(feature = "testing")]
pub type TreeDeleterDevToolsSession = __tree_deleter<
    __value_type<i32, BasicPersistent<DevToolsSession, StrongPersistentPolicy>>,
    MapValueCompareDevToolsSessionI32,
    AllocatorI32DevToolsSession,
    allocator<TreeNodeDevToolsSession>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterStackSegment = __tree_deleter<
    __value_type<i32, StackSegment>,
    MapValueCompareStackSegmentI32,
    allocator<pair<i32, StackSegment>>,
    allocator<TreeNodeStackSegment>,
>;

pub type TreeDeleterI32I32Allocator_2 = __tree_deleter<
    __value_type<i32, i32>,
    MapValueCompareI32I32,
    allocator<pair<i32, i32>>,
    allocator<TreeNodeI32I32ValueType>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterI32I32ZoneAllocator = __tree_deleter<
    __value_type<i32, i32>,
    MapValueCompareI32I32,
    ZoneAllocator<pair<i32, i32>>,
    ZoneAllocator<TreeNodeI32I32ValueType>,
>;

pub type TreeDeleterI32Pair = __tree_deleter<
    __value_type<i32, pair<i32, i32>>,
    MapValueCompareI32PairI32,
    AllocatorI32I32Pair,
    allocator<TreeNodeI32Pair>,
>;

pub type TreeDeleterStringBasicStringI32 = __tree_deleter<
    __value_type<i32, string>,
    MapValueCompareStringI32,
    allocator<pair<i32, string>>,
    allocator<TreeNodeStringBasicStringI32>,
>;

#[cfg(feature = "torque_base")]
pub type TreeDeleterInstanceTypeTreeI32 = __tree_deleter<
    ValueTypeInstanceTypeTreeI32,
    __map_value_compare<i32, PairI32ConstInstanceTypeTree, less<i32>>,
    allocator<PairI32ConstInstanceTypeTree>,
    allocator<__tree_node<ValueTypeInstanceTypeTreeI32, PairI32ConstInstanceTypeTree>>,
>;

pub type TreeDeleterI32UnorderedSet = __tree_deleter<
    __value_type<i32, UnorderedSetI32EqualTo>,
    MapValueCompareI32UnorderedSetI32,
    allocator<pair<i32, UnorderedSetI32EqualTo>>,
    allocator<TreeNodeI32UnorderedSet>,
>;

#[cfg(feature = "testing")]
pub type TreeDeleterContextVector = __tree_deleter<
    __value_type<i32, VectorContextGlobal>,
    MapValueCompareContextI32,
    allocator<pair<i32, VectorContextGlobal>>,
    allocator<TreeNodeContext>,
>;

pub type TreeDeleterU32I32Allocator =
    __tree_deleter<__value_type<i32, u32>, MapValueCompareU32I32, allocator<pair<i32, u32>>, allocator<TreeNodeU32I32>>;

#[cfg(feature = "unittests")]
pub type TreeDeleterU32I32ZoneAllocator = __tree_deleter<
    __value_type<i32, u32>,
    MapValueCompareU32I32,
    ZoneAllocator<pair<i32, u32>>,
    ZoneAllocator<TreeNodeU32I32>,
>;

pub type TreeDeleterUsizeI32 = __tree_deleter<
    __value_type<i32, usize>,
    MapValueCompareUsizeI32,
    allocator<pair<i32, usize>>,
    allocator<TreeNodeUsizeI32>,
>;

#[cfg(feature = "unittests")]
pub type TreeDeleterI32MoveOnlyType = __tree_deleter<
    __value_type<i32, MoveOnlyType<i32>>,
    MapValueCompareI32MoveOnlyTypeI32,
    allocator<pair<i32, MoveOnlyType<i32>>>,
    allocator<TreeNodeI32MoveOnlyType>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterCaseClause = __tree_deleter<
    __value_type<i32, Ptr<CaseClause>>,
    MapValueCompareCaseClauseI32,
    allocator<pair<i32, Ptr<CaseClause>>>,
    allocator<TreeNodeCaseClause>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterScript = __tree_deleter<
    __value_type<i32, Handle_2<Script>>,
    MapValueCompareScriptI32,
    allocator<pair<i32, Handle_2<Script>>>,
    allocator<TreeNodeScript>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterJumpInfo = __tree_deleter<
    __value_type<i32, JumpInfo>,
    MapValueCompareJumpInfoI32,
    allocator<pair<i32, JumpInfo>>,
    allocator<TreeNodeJumpInfo>,
>;

#[cfg(feature = "unittests")]
pub type TreeDeleterMutablePage = __tree_deleter<
    __value_type<i32, Ptr<MutablePage>>,
    MapValueCompareMutablePageI32,
    allocator<pair<i32, Ptr<MutablePage>>>,
    allocator<TreeNodeMutablePage>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterI32Ptr = __tree_deleter<
    __value_type<i32, Ptr<ZoneMap<i32, Ptr<BasicBlock>>>>,
    MapValueCompareI32ZoneMapI32,
    ZoneAllocatorI32I32,
    ZoneAllocator<TreeNodeI32ZoneMap>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterBytecodeGraphBuilderEnvironment = __tree_deleter<
    __value_type<i32, Ptr<BytecodeGraphBuilderEnvironment>>,
    MapValueCompareBytecodeGraphBuilderEnvironmentI32,
    ZoneAllocator<pair<i32, Ptr<BytecodeGraphBuilderEnvironment>>>,
    ZoneAllocator<TreeNodeBytecodeGraphBuilderEnvironment>,
>;

#[cfg(feature = "unittests")]
pub type TreeDeleterConstant = __tree_deleter<
    __value_type<i32, Constant>,
    MapValueCompareConstantI32,
    allocator<pair<i32, Constant>>,
    allocator<TreeNodeConstant>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterInductionVariable = __tree_deleter<
    __value_type<i32, Ptr<InductionVariable>>,
    MapValueCompareInductionVariableI32,
    ZoneAllocator<pair<i32, Ptr<InductionVariable>>>,
    ZoneAllocator<TreeNodeInductionVariable>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterNodePersistentMapI32 = __tree_deleter<
    __value_type<i32, PersistentMap<Ptr<Node>, FieldOrElementValue>>,
    MapValueCompareNodePersistentMapI32,
    ZoneAllocatorI32Node,
    ZoneAllocator<TreeNodeNodePersistentMapI32>,
>;

#[cfg(feature = "unittests")]
pub type TreeDeleterBlock = __tree_deleter<
    __value_type<i32, Ptr<Block>>,
    MapValueCompareBlockI32,
    allocator<pair<i32, Ptr<Block>>>,
    allocator<TreeNodeBlock>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterContextScopeInfo = __tree_deleter<
    __value_type<i32, ContextScopeInfo>,
    MapValueCompareContextScopeInfoI32,
    ZoneAllocator<pair<i32, ContextScopeInfo>>,
    ZoneAllocator<TreeNodeContextScopeInfo>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterPerContextData = __tree_deleter<
    __value_type<i32, V8ConsoleMessageStoragePerContextData>,
    MapValueComparePerContextDataI32,
    allocator<pair<i32, V8ConsoleMessageStoragePerContextData>>,
    allocator<TreeNodePerContextData>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterV8InspectorSessionImpl = __tree_deleter<
    __value_type<i32, Ptr<V8InspectorSessionImpl>>,
    MapValueCompareV8InspectorSessionImplI32,
    allocator<pair<i32, Ptr<V8InspectorSessionImpl>>>,
    allocator<TreeNodeV8InspectorSessionImpl>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterProtocolPromiseHandler = __tree_deleter<
    ValueTypeProtocolPromiseHandler,
    __map_value_compare<isize, PairIsizeConst, less<isize>>,
    allocator<PairIsizeConst>,
    allocator<__tree_node<ValueTypeProtocolPromiseHandler, PairIsizeConst>>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterLabelArray = __tree_deleter<
    __value_type<array<usize, 4>, Label>,
    MapValueCompare4Usize,
    ZoneAllocatorUsizeArray,
    ZoneAllocator<TreeNodeLabelArray>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterF64I32 = __tree_deleter<
    __value_type<pair<i32, String16>, f64>,
    MapValueCompareString16I32F64,
    AllocatorI32PairF64,
    allocator<TreeNodeF64>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterI32I32Pair = __tree_deleter<
    __value_type<pair<i32, String16>, i32>,
    MapValueCompareString16I32I32,
    AllocatorI32PairI32String16,
    allocator<TreeNodeI32I32Pair>,
>;

pub type TreeDeleterI32Isize = __tree_deleter<
    __value_type<pair<isize, isize>, i32>,
    MapValueCompareIsizeIsize,
    AllocatorIsize,
    allocator<TreeNodeI32Isize>,
>;

#[cfg(feature = "shell")]
pub type TreeDeleterModuleStringPair = __tree_deleter<
    ValueTypeModuleString,
    MapValueCompareModuleTypeStringModule,
    allocator<PairStringPairConstModule>,
    allocator<__tree_node<ValueTypeModuleString, PairStringPairConstModule>>,
>;

#[cfg(feature = "shell")]
pub type TreeDeleterObject = __tree_deleter<
    ValueTypeObject,
    MapValueCompareModuleTypeStringObject,
    allocator<PairStringPairConstObject>,
    allocator<__tree_node<ValueTypeObject, PairStringPairConstObject>>,
>;

#[cfg(feature = "shell")]
pub type TreeDeleterCachedData = __tree_deleter<
    ValueTypeCachedData,
    MapValueCompareScriptTypeString,
    allocator<PairStringPairConstCachedData>,
    allocator<__tree_node<ValueTypeCachedData, PairStringPairConstCachedData>>,
>;

pub type TreeDeleterBoolPair = __tree_deleter<
    __value_type<pair<usize, usize>, bool>,
    MapValueCompareUsizeUsizePairBool,
    AllocatorUsizePairBool,
    allocator<TreeNodeBoolUsizePair>,
>;

pub type TreeDeleterU32UsizePair = __tree_deleter<
    __value_type<pair<usize, usize>, u32>,
    MapValueCompareUsizeUsizePairU32,
    AllocatorUsizePairU32,
    allocator<TreeNodeU32UsizePair>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterLabelPair = __tree_deleter<
    __value_type<pair<usize, usize>, Label>,
    MapValueCompareUsizeUsizePairLabel,
    ZoneAllocatorUsizePair,
    ZoneAllocator<TreeNodeLabelPair>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterBranchCondition = __tree_deleter<
    __value_type<pair<Ptr<Node>, usize>, BranchCondition>,
    MapValueCompareUsizeNodeBranchCondition,
    ZoneAllocatorNodePairBranchCondition,
    ZoneAllocator<TreeNodeBranchCondition>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterNodeWithType = __tree_deleter<
    __value_type<pair<Ptr<Node>, usize>, NodeWithType>,
    MapValueCompareUsizeNodeNodeWithType,
    ZoneAllocatorNodePairNodeWithType,
    ZoneAllocator<TreeNodeNodeWithType>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterInstructionOperand = __tree_deleter<
    __value_type<pair<Ptr<ParallelMove>, InstructionOperand>, InstructionOperand>,
    MapValueCompareInstructionOperand,
    ZoneAllocatorParallelMove,
    ZoneAllocator<TreeNodeInstructionOperand>,
>;

#[cfg(feature = "shell")]
pub type TreeDeleterContextPair = __tree_deleter<
    ValueTypeContext,
    MapValueCompareWorker,
    allocator<PairWorkerConst>,
    allocator<__tree_node<ValueTypeContext, PairWorkerConst>>,
>;

#[cfg(feature = "benchmarks")]
pub type TreeDeleterCounterStat = __tree_deleter<
    __value_type<string, CounterStat>,
    MapValueCompareI8CharTraitsCounterStatString,
    allocator<pair<string, CounterStat>>,
    allocator<TreeNodeCounterStat>,
>;

#[cfg(feature = "unittests")]
pub type TreeDeleterValue = __tree_deleter<
    __value_type<string, Value>,
    MapValueCompareI8CharTraitsValueString,
    allocator<pair<string, Value>>,
    allocator<TreeNodeValue>,
>;

#[cfg(feature = "benchmarks")]
pub type TreeDeleterCounter = __tree_deleter<
    __value_type<string, Counter>,
    MapValueCompareI8CharTraitsCounterString,
    allocator<pair<string, Counter>>,
    allocator<TreeNodeCounter>,
>;

#[cfg(feature = "torque_base")]
pub type TreeDeleterJsonObject = __tree_deleter<
    __value_type<string, Ptr<JsonObject>>,
    MapValueCompareI8CharTraitsJsonObjectString,
    allocator<pair<string, Ptr<JsonObject>>>,
    allocator<TreeNodeJsonObject>,
>;

#[cfg(feature = "torque_base")]
pub type TreeDeleterAggregateType = __tree_deleter<
    __value_type<string, Ptr<AggregateType>>,
    MapValueCompareI8CharTraitsAggregateTypeString,
    allocator<pair<string, Ptr<AggregateType>>>,
    allocator<TreeNodeAggregateType>,
>;

#[cfg(feature = "torque_base")]
pub type TreeDeleterClassType = __tree_deleter<
    __value_type<string, Ptr<ClassType>>,
    MapValueCompareI8CharTraitsClassTypeString,
    allocator<pair<string, Ptr<ClassType>>>,
    allocator<TreeNodeClassType>,
>;

pub type TreeDeleterI32String = __tree_deleter<
    __value_type<string, i32>,
    MapValueCompareI8CharTraitsI32String,
    allocator<pair<string, i32>>,
    allocator<TreeNodeI32String>,
>;

pub type TreeDeleterStringMapUsize = __tree_deleter<
    __value_type<string, MapUsizeString>,
    MapValueCompareI8CharTraitsStringMapI8,
    allocator<pair<string, MapUsizeString>>,
    allocator<TreeNodeStringMapUsize>,
>;

#[cfg(feature = "torque_base")]
pub type TreeDeleterStringMapSourcePosition = __tree_deleter<
    __value_type<string, MapSourcePosition>,
    MapValueCompareI8CharTraitsStringMapI8_2,
    allocator<pair<string, MapSourcePosition>>,
    allocator<TreeNodeStringMapSourcePosition>,
>;

#[cfg(feature = "torque_base")]
pub type TreeDeleterAnnotationParameter = __tree_deleter<
    __value_type<string, pair<AnnotationParameter, SourcePosition>>,
    MapValueCompareI8CharTraitsAnnotationParameterString,
    AllocatorStringPairAnnotationParameter,
    allocator<TreeNodeAnnotationParameter>,
>;

pub type TreeDeleterStringBasicStringString = __tree_deleter<
    __value_type<string, string>,
    MapValueCompareI8CharTraitsStringBasicString,
    allocator<pair<string, string>>,
    allocator<TreeNodeStringConst>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterCalendar = __tree_deleter<
    ValueTypeCalendar,
    __map_value_compare<string, PairStringBasicStringCalendar, less<string>>,
    allocator<PairStringBasicStringCalendar>,
    allocator<__tree_node<ValueTypeCalendar, PairStringBasicStringCalendar>>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterDateTimePatternGenerator = __tree_deleter<
    ValueTypeDateTimePatternGenerator,
    __map_value_compare<string, PairStringBasicStringDateTimePatternGenerator, less<string>>,
    allocator<PairStringBasicStringDateTimePatternGenerator>,
    allocator<__tree_node<ValueTypeDateTimePatternGenerator, PairStringBasicStringDateTimePatternGenerator>>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterSimpleDateFormat = __tree_deleter<
    ValueTypeSimpleDateFormat,
    __map_value_compare<string, PairStringBasicStringSimpleDateFormat, less<string>>,
    allocator<PairStringBasicStringSimpleDateFormat>,
    allocator<__tree_node<ValueTypeSimpleDateFormat, PairStringBasicStringSimpleDateFormat>>,
>;

pub type TreeDeleterI32UniquePtr = __tree_deleter<
    __value_type<string, UniquePtrI32VectorDefaultDelete>,
    MapValueCompareI8CharTraitsI32VectorString,
    allocator<pair<string, UniquePtrI32VectorDefaultDelete>>,
    allocator<TreeNodeI32Vector>,
>;

#[cfg(feature = "unittests")]
pub type TreeDeleterGcHistogram = __tree_deleter<
    ValueTypeGcHistogram,
    __map_value_compare<string, PairStringBasicStringGcHistogram, less<string>>,
    allocator<PairStringBasicStringGcHistogram>,
    allocator<__tree_node<ValueTypeGcHistogram, PairStringBasicStringGcHistogram>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeDeleterExternMacro = __tree_deleter<
    ValueTypeExternMacro,
    __map_value_compare<string, PairStringBasicStringExternMacro, less<string>>,
    allocator<PairStringBasicStringExternMacro>,
    allocator<__tree_node<ValueTypeExternMacro, PairStringBasicStringExternMacro>>,
>;

#[cfg(feature = "redline")]
pub type TreeDeleterHit = __tree_deleter<
    ValueTypeHit,
    __map_value_compare<string, PairStringBasicStringHit, less<string>>,
    allocator<PairStringBasicStringHit>,
    allocator<__tree_node<ValueTypeHit, PairStringBasicStringHit>>,
>;

#[cfg(feature = "testing")]
pub type TreeDeleterTypeParameterizedTestSuiteInfo = __tree_deleter<
    __value_type<string, TypeParameterizedTestSuiteInfo>,
    MapValueCompareI8CharTraitsTypeParameterizedTestSuiteInfoString,
    allocator<pair<string, TypeParameterizedTestSuiteInfo>>,
    allocator<TreeNodeTypeParameterizedTestSuiteInfo>,
>;

pub type TreeDeleterUsizeString = __tree_deleter<
    __value_type<string, usize>,
    MapValueCompareI8CharTraitsUsizeString,
    allocator<pair<string, usize>>,
    allocator<TreeNodeUsizeString>,
>;

#[cfg(feature = "unittests")]
pub type TreeDeleterExportSnapshot = __tree_deleter<
    __value_type<string, ExportSnapshot>,
    MapValueCompareI8CharTraitsExportSnapshotString,
    allocator<pair<string, ExportSnapshot>>,
    allocator<TreeNodeExportSnapshot>,
>;

#[cfg(feature = "unittests")]
pub type TreeDeleterModuleStringValueType = __tree_deleter<
    __value_type<string, Global<Module>>,
    MapValueCompareI8CharTraitsModuleString,
    allocator<pair<string, Global<Module>>>,
    allocator<TreeNodeModule>,
>;

pub type TreeDeleterTimeTicks = __tree_deleter<
    __value_type<string, TimeTicks>,
    MapValueCompareI8CharTraitsTimeTicksString,
    allocator<pair<string, TimeTicks>>,
    allocator<TreeNodeTimeTicks>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterOrderedStats = __tree_deleter<
    __value_type<string, OrderedStats>,
    MapValueCompareI8CharTraitsOrderedStatsString,
    allocator<pair<string, OrderedStats>>,
    allocator<TreeNodeOrderedStats>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterPhaseStats = __tree_deleter<
    __value_type<string, PhaseStats>,
    MapValueCompareI8CharTraitsPhaseStatsString,
    allocator<pair<string, PhaseStats>>,
    allocator<TreeNodePhaseStats>,
>;

#[cfg(feature = "cctest")]
pub type TreeDeleterSymbolInfo = __tree_deleter<
    __value_type<string, SymbolInfo>,
    MapValueCompareI8CharTraitsSymbolInfoString,
    allocator<pair<string, SymbolInfo>>,
    allocator<TreeNodeSymbolInfo>,
>;

#[cfg(feature = "unittests")]
pub type TreeDeleterCapturedOperation = __tree_deleter<
    __value_type<string, CapturedOperation>,
    MapValueCompareI8CharTraitsCapturedOperationString,
    allocator<pair<string, CapturedOperation>>,
    allocator<TreeNodeCapturedOperation>,
>;

#[cfg(feature = "torque_base")]
pub type TreeDeleterBitFieldStructDeclaration = __tree_deleter<
    __value_type<string, Ptr<BitFieldStructDeclaration>>,
    MapValueCompareI8CharTraitsBitFieldStructDeclarationString,
    allocator<pair<string, Ptr<BitFieldStructDeclaration>>>,
    allocator<TreeNodeBitFieldStructDeclaration>,
>;

#[cfg(feature = "torque_base")]
pub type TreeDeleterLocalValue = __tree_deleter<
    __value_type<string, LocalValue>,
    MapValueCompareI8CharTraitsLocalValueString,
    allocator<pair<string, LocalValue>>,
    allocator<TreeNodeLocalValue>,
>;

#[cfg(feature = "torque_base")]
pub type TreeDeleterSourceIdString = __tree_deleter<
    __value_type<string, SourceId>,
    MapValueCompareI8CharTraitsSourceIdString,
    allocator<pair<string, SourceId>>,
    allocator<TreeNodeSourceIdString>,
>;

#[cfg(feature = "torque_base")]
pub type TreeDeleterSourcePositionString = __tree_deleter<
    __value_type<string, SourcePosition>,
    MapValueCompareI8CharTraitsSourcePositionString,
    allocator<pair<string, SourcePosition>>,
    allocator<TreeNodeSourcePosition>,
>;

#[cfg(feature = "torque_base")]
pub type TreeDeleterSymbolString = __tree_deleter<
    __value_type<string, Symbol>,
    MapValueCompareI8CharTraitsSymbolString,
    allocator<pair<string, Symbol>>,
    allocator<TreeNodeSymbolString>,
>;

#[cfg(feature = "torque_base")]
pub type TreeDeleterVisitResult = __tree_deleter<
    __value_type<string, VisitResult>,
    MapValueCompareI8CharTraitsVisitResultString,
    allocator<pair<string, VisitResult>>,
    allocator<TreeNodeVisitResult>,
>;

#[cfg(feature = "torque_base")]
pub type TreeDeleterJsonValue = __tree_deleter<
    __value_type<string, JsonValue>,
    MapValueCompareI8CharTraitsJsonValueString,
    allocator<pair<string, JsonValue>>,
    allocator<TreeNodeJsonValue>,
>;

#[cfg(feature = "unittests")]
pub type TreeDeleterCanonicalTypeIndex = __tree_deleter<
    __value_type<string, CanonicalTypeIndex>,
    MapValueCompareI8CharTraitsCanonicalTypeIndexString,
    allocator<pair<string, CanonicalTypeIndex>>,
    allocator<TreeNodeCanonicalTypeIndex>,
>;

pub type TreeDeleterI32StringView = __tree_deleter<
    __value_type<string_view, i32>,
    MapValueCompareI8CharTraitsStringView,
    allocator<pair<string_view, i32>>,
    allocator<TreeNodeI32StringView>,
>;

#[cfg(feature = "testing")]
pub type TreeDeleterModuleU16 = __tree_deleter<
    ValueTypeModuleU16,
    MapValueCompareU16U16,
    allocator<PairU16Const>,
    allocator<__tree_node<ValueTypeModuleU16, PairU16Const>>,
>;

pub type TreeDeleterU8ValueType =
    __tree_deleter<__value_type<u8, u8>, MapValueCompareU8U8, allocator<pair<u8, u8>>, allocator<TreeNodeU8>>;

pub type TreeDeleterI32U32 =
    __tree_deleter<__value_type<u32, i32>, MapValueCompareI32U32, allocator<pair<u32, i32>>, allocator<TreeNodeI32U32>>;

#[cfg(feature = "mksnapshot")]
pub type TreeDeleterRootIndex = __tree_deleter<
    ValueTypeRootIndex,
    __map_value_compare<u32, PairU32ConstRootIndex, less<u32>>,
    allocator<PairU32ConstRootIndex>,
    allocator<__tree_node<ValueTypeRootIndex, PairU32ConstRootIndex>>,
>;

pub type TreeDeleterStringBasicStringU32 = __tree_deleter<
    __value_type<u32, string>,
    MapValueCompareStringU32,
    allocator<pair<u32, string>>,
    allocator<TreeNodeStringBasicStringU32>,
>;

pub type TreeDeleterU32PairU8 = __tree_deleter<
    __value_type<u32, VectorU32PairU8>,
    MapValueCompareU32PairU32U8,
    allocator<pair<u32, VectorU32PairU8>>,
    allocator<TreeNodeU32PairU8>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterU32PairCallTargetVector = __tree_deleter<
    __value_type<u32, VectorU32PairCallTargetVector>,
    MapValueCompareU32PairU32CallTargetVector,
    allocator<pair<u32, VectorU32PairCallTargetVector>>,
    allocator<TreeNodeU32PairCallTargetVector>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterI8UniqueArray = __tree_deleter<
    __value_type<u32, VectorI8UniqueArray>,
    MapValueCompareI8UniqueArrayU32,
    allocator<pair<u32, VectorI8UniqueArray>>,
    allocator<TreeNodeI8UniqueArray>,
>;

pub type TreeDeleterU32U32Pair =
    __tree_deleter<__value_type<u32, u32>, MapValueCompareU32U32, allocator<pair<u32, u32>>, allocator<TreeNodeU32U32>>;

#[cfg(feature = "v8")]
pub type TreeDeleterNodePersistentMapU32 = __tree_deleter<
    __value_type<u32, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>,
    MapValueCompareNodePersistentMapU32,
    ZoneAllocatorU32,
    ZoneAllocator<TreeNodeNodePersistentMapU32>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterMovableLabel = __tree_deleter<
    __value_type<u32, MovableLabel>,
    MapValueCompareMovableLabelU32,
    ZoneAllocator<pair<u32, MovableLabel>>,
    ZoneAllocator<TreeNodeMovableLabel>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterNameMap = __tree_deleter<
    __value_type<u32, NameMap>,
    MapValueCompareNameMapU32,
    allocator<pair<u32, NameMap>>,
    allocator<TreeNodeNameMap>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterCompilationPriority = __tree_deleter<
    __value_type<u32, CompilationPriority>,
    MapValueCompareCompilationPriorityU32,
    allocator<pair<u32, CompilationPriority>>,
    allocator<TreeNodeCompilationPriority>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterWireBytesRef = __tree_deleter<
    __value_type<u32, WireBytesRef>,
    MapValueCompareWireBytesRefU32,
    allocator<pair<u32, WireBytesRef>>,
    allocator<TreeNodeWireBytesRef>,
>;

pub type TreeDeleterBoolValueType = __tree_deleter<
    __value_type<usize, bool>,
    MapValueCompareBoolUsize,
    allocator<pair<usize, bool>>,
    allocator<TreeNodeBoolUsizeValueType>,
>;

pub type TreeDeleterI32Usize = __tree_deleter<
    __value_type<usize, i32>,
    MapValueCompareI32Usize,
    allocator<pair<usize, i32>>,
    allocator<TreeNodeI32Usize>,
>;

#[cfg(feature = "redline")]
pub type TreeDeleterSignatureInfo = __tree_deleter<
    __value_type<usize, SignatureInfo>,
    MapValueCompareSignatureInfoUsize,
    allocator<pair<usize, SignatureInfo>>,
    allocator<TreeNodeSignatureInfo>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterUsizePair = __tree_deleter<
    __value_type<usize, pair<usize, Ptr<NativeModule>>>,
    MapValueCompareUsizePairUsize,
    AllocatorUsize,
    allocator<TreeNodeUsizePairUsize>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterAllocationNode = __tree_deleter<
    ValueTypeAllocationNode,
    __map_value_compare<usize, PairUsizeConstAllocationNode, less<usize>>,
    allocator<PairUsizeConstAllocationNode>,
    allocator<__tree_node<ValueTypeAllocationNode, PairUsizeConstAllocationNode>>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterWasmCodeUniquePtr = __tree_deleter<
    ValueTypeWasmCode,
    __map_value_compare<usize, PairUsizeConstWasmCode, less<usize>>,
    allocator<PairUsizeConstWasmCode>,
    allocator<__tree_node<ValueTypeWasmCode, PairUsizeConstWasmCode>>,
>;

pub type TreeDeleterUsizeVector = __tree_deleter<
    ValueTypeUsize,
    __map_value_compare<usize, PairUsizeConstUsize, less<usize>>,
    allocator<PairUsizeConstUsize>,
    allocator<__tree_node<ValueTypeUsize, PairUsizeConstUsize>>,
>;

pub type TreeDeleterU32UsizeAllocator = __tree_deleter<
    __value_type<usize, u32>,
    MapValueCompareU32Usize,
    allocator<pair<usize, u32>>,
    allocator<TreeNodeU32UsizeValueType>,
>;

pub type TreeDeleterUsizeUsizePair = __tree_deleter<
    __value_type<usize, usize>,
    MapValueCompareUsizeUsizeLess,
    allocator<pair<usize, usize>>,
    allocator<TreeNodeUsizeUsize>,
>;

#[cfg(feature = "unittests")]
pub type TreeDeleterUsizeMoveOnlyType = __tree_deleter<
    __value_type<usize, MoveOnlyType<usize>>,
    MapValueCompareUsizeMoveOnlyTypeUsize,
    allocator<pair<usize, MoveOnlyType<usize>>>,
    allocator<TreeNodeUsizeMoveOnlyType>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterRangeStack = __tree_deleter<
    __value_type<usize, RangeStack>,
    MapValueCompareRangeStackUsize,
    allocator<pair<usize, RangeStack>>,
    allocator<TreeNodeRangeStack>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterCodeEntryMapInfo = __tree_deleter<
    __value_type<usize, CodeEntryMapInfo>,
    MapValueCompareCodeEntryMapInfo,
    allocator<pair<usize, CodeEntryMapInfo>>,
    allocator<TreeNodeCodeEntryMapInfo>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterJitAllocation = __tree_deleter<
    __value_type<usize, JitAllocation>,
    MapValueCompareJitAllocationUsize,
    StlAllocator<pair<usize, JitAllocation>>,
    StlAllocator<TreeNodeJitAllocation>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterJitPage = __tree_deleter<
    __value_type<usize, Ptr<JitPage>>,
    MapValueCompareJitPageUsize,
    StlAllocator<pair<usize, Ptr<JitPage>>>,
    StlAllocator<TreeNodeJitPage>,
>;

pub type TreeDeleterWasmCodePointer = __tree_deleter<
    __value_type<usize, WasmCodePointer>,
    MapValueCompareWasmCodePointerUsize,
    allocator<pair<usize, WasmCodePointer>>,
    allocator<TreeNodeWasmCodePointer>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterWasmCodePtr = __tree_deleter<
    __value_type<usize, Ptr<WasmCode>>,
    MapValueCompareWasmCodeUsize,
    allocator<pair<usize, Ptr<WasmCode>>>,
    allocator<TreeNodeWasmCode>,
>;

#[cfg(feature = "unittests")]
pub type TreeDeleterStringBasicStringCrashKeyId = __tree_deleter<
    __value_type<CrashKeyId, string>,
    MapValueCompareStringCrashKeyId,
    allocator<pair<CrashKeyId, string>>,
    allocator<TreeNodeStringBasicStringCrashKeyId>,
>;

#[cfg(feature = "shell")]
pub type TreeDeleterFunction = __tree_deleter<
    ValueTypeFunction,
    __map_value_compare<Ptr<Isolate>, PairIsolateConstFunction, less<Ptr<Isolate>>>,
    allocator<PairIsolateConstFunction>,
    allocator<__tree_node<ValueTypeFunction, PairIsolateConstFunction>>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterDefaultForegroundTaskRunner = __tree_deleter<
    __value_type<Ptr<Isolate>, shared_ptr<DefaultForegroundTaskRunner>>,
    MapValueCompareDefaultForegroundTaskRunnerIsolate,
    allocator<pair<Ptr<Isolate>, shared_ptr<DefaultForegroundTaskRunner>>>,
    allocator<TreeNodeDefaultForegroundTaskRunner>,
>;

#[cfg(feature = "unittests")]
pub type TreeDeleterI32UseCounterFeature = __tree_deleter<
    __value_type<UseCounterFeature, i32>,
    MapValueCompareI32UseCounterFeature,
    allocator<pair<UseCounterFeature, i32>>,
    allocator<TreeNodeI32UseCounterFeature>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterTree = __tree_deleter<
    __value_type<Vector<u32>, Ptr<Tree>>,
    MapValueCompareU32Vector,
    ZoneAllocator<pair<Vector<u32>, Ptr<Tree>>>,
    ZoneAllocator<TreeNodeTree>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterI32Vector = __tree_deleter<
    ValueTypeI32Vector,
    __map_value_compare<Ptr<Label>, PairLabelConst, less<Ptr<Label>>>,
    allocator<PairLabelConst>,
    allocator<__tree_node<ValueTypeI32Vector, PairLabelConst>>,
>;

#[cfg(feature = "unittests")]
pub type TreeDeleterI32MachineRepresentation = __tree_deleter<
    __value_type<MachineRepresentation, i32>,
    MapValueCompareI32MachineRepresentation,
    allocator<pair<MachineRepresentation, i32>>,
    allocator<TreeNodeI32MachineRepresentation>,
>;

#[cfg(feature = "unittests")]
pub type TreeDeleterAllocatedOperand = __tree_deleter<
    ValueTypeAllocatedOperand,
    __map_value_compare<
        MachineRepresentation,
        PairMachineRepresentationConstAllocatedOperand,
        less<MachineRepresentation>,
    >,
    allocator<PairMachineRepresentationConstAllocatedOperand>,
    allocator<__tree_node<ValueTypeAllocatedOperand, PairMachineRepresentationConstAllocatedOperand>>,
>;

#[cfg(feature = "unittests")]
pub type TreeDeleterConstantOperand = __tree_deleter<
    ValueTypeConstantOperand,
    __map_value_compare<
        MachineRepresentation,
        PairMachineRepresentationConstConstantOperand,
        less<MachineRepresentation>,
    >,
    allocator<PairMachineRepresentationConstConstantOperand>,
    allocator<__tree_node<ValueTypeConstantOperand, PairMachineRepresentationConstConstantOperand>>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterU32Smi = __tree_deleter<
    __value_type<TaggedSmi, u32>,
    MapValueCompareSmiSmi,
    ZoneAllocator<pair<TaggedSmi, u32>>,
    ZoneAllocator<TreeNodeU32Smi>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterUsizeZone = __tree_deleter<
    __value_type<Ptr<Zone>, usize>,
    MapValueCompareUsizeZone,
    allocator<pair<Ptr<Zone>, usize>>,
    allocator<TreeNodeUsizeZone>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterMigrateMovesDummy = __tree_deleter<
    __value_type<MoveKey, MigrateMovesDummy>,
    MapValueCompareMigrateMovesDummyMoveKey,
    ZoneAllocator<pair<MoveKey, MigrateMovesDummy>>,
    ZoneAllocator<TreeNodeMigrateMovesDummy>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterUsizeMoveKey = __tree_deleter<
    __value_type<MoveKey, usize>,
    MapValueCompareUsizeMoveKey,
    ZoneAllocator<pair<MoveKey, usize>>,
    ZoneAllocator<TreeNodeUsizeMoveKey>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterNodeBasicBlock = __tree_deleter<
    __value_type<Ptr<BasicBlock>, Ptr<Node>>,
    MapValueCompareNodeBasicBlock,
    ZoneAllocator<pair<Ptr<BasicBlock>, Ptr<Node>>>,
    ZoneAllocator<TreeNodeNodeBasicBlock>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterNodeVector = __tree_deleter<
    ValueTypeNode,
    __map_value_compare<Ptr<CodeAssemblerVariableImpl>, PairCodeAssemblerVariableImplConst, ImplComparator>,
    allocator<PairCodeAssemblerVariableImplConst>,
    allocator<__tree_node<ValueTypeNode, PairCodeAssemblerVariableImplConst>>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterNodeCodeAssemblerVariableImpl = __tree_deleter<
    __value_type<Ptr<CodeAssemblerVariableImpl>, Ptr<Node>>,
    MapValueCompareNodeImplComparator,
    allocator<pair<Ptr<CodeAssemblerVariableImpl>, Ptr<Node>>>,
    allocator<TreeNodeNodeCodeAssemblerVariableImpl>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterUsePosition = __tree_deleter<
    __value_type<Ptr<InstructionOperand>, Ptr<UsePosition>>,
    MapValueCompareUsePositionInstructionOperand,
    ZoneAllocator<pair<Ptr<InstructionOperand>, Ptr<UsePosition>>>,
    ZoneAllocator<TreeNodeUsePosition>,
>;

#[cfg(feature = "unittests")]
pub type TreeDeleterMachineRepresentation = __tree_deleter<
    __value_type<InstructionOperand, MachineRepresentation>,
    MapValueCompareMachineRepresentation,
    allocator<pair<InstructionOperand, MachineRepresentation>>,
    allocator<TreeNodeMachineRepresentation>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterAssessment = __tree_deleter<
    __value_type<InstructionOperand, Ptr<Assessment>>,
    MapValueCompareAssessment,
    ZoneAllocator<pair<InstructionOperand, Ptr<Assessment>>>,
    ZoneAllocator<TreeNodeAssessment>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterMapRefZoneVector = __tree_deleter<
    __value_type<MapRef, ZoneVector<MapRef>>,
    MapValueCompareMapRefZoneVectorMapRef,
    ZoneAllocator<pair<MapRef, ZoneVector<MapRef>>>,
    ZoneAllocator<TreeNodeMapRefZoneVector>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterMapRefZoneCompactSet = __tree_deleter<
    __value_type<Ptr<Node>, ZoneCompactSet<MapRef>>,
    MapValueCompareMapRefZoneCompactSetNode,
    ZoneAllocator<pair<Ptr<Node>, ZoneCompactSet<MapRef>>>,
    ZoneAllocator<TreeNodeMapRefZoneCompactSet>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterNodeVector_2 = __tree_deleter<
    __value_type<Ptr<Node>, NodeVector>,
    MapValueCompareNodeVectorNode,
    ZoneAllocator<pair<Ptr<Node>, NodeVector>>,
    ZoneAllocator<TreeNodeNodeVector>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterFieldInfo = __tree_deleter<
    __value_type<Ptr<Node>, CsaLoadEliminationFieldInfo>,
    MapValueCompareFieldInfoNode,
    ZoneAllocator<pair<Ptr<Node>, CsaLoadEliminationFieldInfo>>,
    ZoneAllocator<TreeNodeFieldInfo>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterFieldInfo_2 = __tree_deleter<
    __value_type<Ptr<Node>, LoadEliminationFieldInfo>,
    MapValueCompareFieldInfoNode_2,
    ZoneAllocator<pair<Ptr<Node>, LoadEliminationFieldInfo>>,
    ZoneAllocator<TreeNodeFieldInfo_2>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterNodePersistentMapNode = __tree_deleter<
    __value_type<Ptr<Node>, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>,
    MapValueCompareNodePersistentMapNodeFieldInfo,
    ZoneAllocatorNodeFieldInfo,
    ZoneAllocator<TreeNodeNodePersistentMapNodeFieldInfo>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterFieldOrElementValue = __tree_deleter<
    __value_type<Ptr<Node>, FieldOrElementValue>,
    MapValueCompareFieldOrElementValueNode,
    ZoneAllocator<pair<Ptr<Node>, FieldOrElementValue>>,
    ZoneAllocator<TreeNodeFieldOrElementValue>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterChooseOneOfTwoPredecessorStatesDummy = __tree_deleter<
    __value_type<Ptr<TopLevelLiveRange>, ChooseOneOfTwoPredecessorStatesDummy>,
    MapValueCompareChooseOneOfTwoPredecessorStatesDummyTopLevelLiveRange,
    ZoneAllocator<pair<Ptr<TopLevelLiveRange>, ChooseOneOfTwoPredecessorStatesDummy>>,
    ZoneAllocator<TreeNodeChooseOneOfTwoPredecessorStatesDummy>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterComputeStateFromManyPredecessorsVote = __tree_deleter<
    __value_type<Ptr<TopLevelLiveRange>, ComputeStateFromManyPredecessorsVote>,
    MapValueCompareComputeStateFromManyPredecessorsVote,
    ZoneAllocator<pair<Ptr<TopLevelLiveRange>, ComputeStateFromManyPredecessorsVote>>,
    ZoneAllocator<TreeNodeComputeStateFromManyPredecessorsVote>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterI32TopLevelLiveRange = __tree_deleter<
    __value_type<Ptr<TopLevelLiveRange>, i32>,
    MapValueCompareI32TopLevelLiveRange,
    ZoneAllocator<pair<Ptr<TopLevelLiveRange>, i32>>,
    ZoneAllocator<TreeNodeI32TopLevelLiveRange>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterNodeVariable = __tree_deleter<
    __value_type<Variable, Ptr<Node>>,
    MapValueCompareNodeVariable,
    ZoneAllocator<pair<Variable, Ptr<Node>>>,
    ZoneAllocator<TreeNodeNodeVariable>,
>;

#[cfg(feature = "unittests")]
pub type TreeDeleterInterpreterStateKey = __tree_deleter<
    __value_type<InterpreterStateKey, InterpreterStateKey>,
    MapValueCompareInterpreterStateKeyInterpreterStateKey,
    allocator<pair<InterpreterStateKey, InterpreterStateKey>>,
    allocator<TreeNodeInterpreterStateKey>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterUsizeOpIndex = __tree_deleter<
    __value_type<OpIndex, usize>,
    MapValueCompareUsizeOpIndex,
    ZoneAllocator<pair<OpIndex, usize>>,
    ZoneAllocator<TreeNodeUsizeOpIndex>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterOpIndexMap = __tree_deleter<
    ValueTypeOpIndex,
    __map_value_compare<OpIndex, PairOpIndexConst, less<OpIndex>>,
    allocator<PairOpIndexConst>,
    allocator<__tree_node<ValueTypeOpIndex, PairOpIndexConst>>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterOpIndexPair = __tree_deleter<
    __value_type<OpIndex, OpIndex>,
    MapValueCompareOpIndexOpIndex,
    allocator<pair<OpIndex, OpIndex>>,
    allocator<TreeNodeOpIndex>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterBoundsCheckInfo = __tree_deleter<
    __value_type<Ptr<ValueNode>, BoundsCheckInfo>,
    MapValueCompareBoundsCheckInfoValueNode,
    ZoneAllocator<pair<Ptr<ValueNode>, BoundsCheckInfo>>,
    ZoneAllocator<TreeNodeBoundsCheckInfo>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterRange = __tree_deleter<
    __value_type<Ptr<ValueNode>, Range>,
    MapValueCompareRangeValueNode,
    ZoneAllocator<pair<Ptr<ValueNode>, Range>>,
    ZoneAllocator<TreeNodeRange>,
>;

#[cfg(feature = "torque_base")]
pub type TreeDeleterInstanceTypeTreeInstanceTypeTree = __tree_deleter<
    ValueTypeInstanceTypeTreeInstanceTypeTree,
    __map_value_compare<Ptr<InstanceTypeTree>, PairInstanceTypeTree, CompareUnconstrainedTypes>,
    allocator<PairInstanceTypeTree>,
    allocator<__tree_node<ValueTypeInstanceTypeTreeInstanceTypeTree, PairInstanceTypeTree>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeDeleterStringBasicStringDefinitionLocation = __tree_deleter<
    __value_type<DefinitionLocation, string>,
    MapValueCompareStringDefinitionLocation,
    allocator<pair<DefinitionLocation, string>>,
    allocator<TreeNodeStringBasicStringDefinitionLocation>,
>;

#[cfg(feature = "torque_base")]
pub type TreeDeleterSourceIdSet = __tree_deleter<
    __value_type<SourceId, SetSourceId>,
    MapValueCompareSourceIdSourceId,
    allocator<pair<SourceId, SetSourceId>>,
    allocator<TreeNodeSourceIdSet>,
>;

#[cfg(feature = "torque_base")]
pub type TreeDeleterSourcePositionPair = __tree_deleter<
    __value_type<SourceId, VectorSourcePosition>,
    MapValueCompareSourcePositionSourceId,
    allocator<pair<SourceId, VectorSourcePosition>>,
    allocator<TreeNodeSourcePositionPair>,
>;

#[cfg(feature = "torque_base")]
pub type TreeDeleterDeclarable = __tree_deleter<
    ValueTypeDeclarable,
    __map_value_compare<SourceId, PairSourceIdConst, less<SourceId>>,
    allocator<PairSourceIdConst>,
    allocator<__tree_node<ValueTypeDeclarable, PairSourceIdConst>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeDeleterPerFileStreams = __tree_deleter<
    __value_type<SourceId, PerFileStreams>,
    MapValueComparePerFileStreamsSourceId,
    allocator<pair<SourceId, PerFileStreams>>,
    allocator<TreeNodePerFileStreams>,
>;

#[cfg(feature = "torque_base")]
pub type TreeDeleterPublishDiagnosticsNotification = __tree_deleter<
    __value_type<SourceId, PublishDiagnosticsNotification>,
    MapValueComparePublishDiagnosticsNotificationSourceId,
    allocator<pair<SourceId, PublishDiagnosticsNotification>>,
    allocator<TreeNodePublishDiagnosticsNotification>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterNativeModuleWeakPtr = __tree_deleter<
    ValueTypeNativeModule,
    __map_value_compare<NativeModuleCacheKey, PairNativeModuleCacheKeyConst, less<NativeModuleCacheKey>>,
    allocator<PairNativeModuleCacheKeyConst>,
    allocator<__tree_node<ValueTypeNativeModule, PairNativeModuleCacheKeyConst>>,
>;

#[cfg(feature = "testing")]
pub type TreeDeleterI32Map = __tree_deleter<
    __value_type<WasmOpcode, MapU32I32Allocator>,
    MapValueCompareI32MapWasmOpcode,
    allocator<pair<WasmOpcode, MapU32I32Allocator>>,
    allocator<TreeNodeI32Map>,
>;

#[cfg(feature = "unittests")]
pub type TreeDeleterI8Array = __tree_deleter<
    __value_type<ShuffleKey, array<i8, 16>>,
    MapValueCompareI8ArrayShuffleKey,
    AllocatorShuffleKey,
    allocator<TreeNodeI8Array>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterDisassemblyCollectorImpl = __tree_deleter<
    ValueTypeDisassemblyCollectorImpl,
    __map_value_compare<String16, PairString16ConstDisassemblyCollectorImpl, less<String16>>,
    allocator<PairString16ConstDisassemblyCollectorImpl>,
    allocator<__tree_node<ValueTypeDisassemblyCollectorImpl, PairString16ConstDisassemblyCollectorImpl>>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterLocation = __tree_deleter<
    ValueTypeLocation,
    __map_value_compare<String16, PairString16ConstLocation, less<String16>>,
    allocator<PairString16ConstLocation>,
    allocator<__tree_node<ValueTypeLocation, PairString16ConstLocation>>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterBreakpointInfo = __tree_deleter<
    __value_type<String16, BreakpointInfo>,
    MapValueCompareBreakpointInfoString16,
    allocator<pair<String16, BreakpointInfo>>,
    allocator<TreeNodeBreakpointInfo>,
>;

#[cfg(feature = "torque_base")]
pub type TreeDeleterSourceIdTorqueMacro = __tree_deleter<
    pair<Ptr<TorqueMacro>, SourceId>,
    less<pair<Ptr<TorqueMacro>, SourceId>>,
    allocator<pair<Ptr<TorqueMacro>, SourceId>>,
    allocator<TreeNodeSourceIdTorqueMacro>,
>;

#[cfg(feature = "shell")]
pub type TreeDeleterWorker = __tree_deleter<
    shared_ptr<Worker>,
    less<shared_ptr<Worker>>,
    allocator<shared_ptr<Worker>>,
    AllocatorWorkerTreeNode,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterNativeModuleSharedPtr = __tree_deleter<
    shared_ptr<NativeModule>,
    less<shared_ptr<NativeModule>>,
    allocator<shared_ptr<NativeModule>>,
    AllocatorNativeModule,
>;

#[cfg(feature = "unittests")]
pub type TreeDeleterI8CharTraitsLengthThenLex =
    __tree_deleter<string, LengthThenLex, allocator<string>, allocator<__tree_node<string, string>>>;

pub type TreeDeleterI8CharTraitsString =
    __tree_deleter<string, less<string>, allocator<string>, allocator<__tree_node<string, string>>>;

pub type TreeDeleterI8CharTraitsVoid =
    __tree_deleter<string, LessVoid, allocator<string>, allocator<__tree_node<string, string>>>;

#[cfg(feature = "testing")]
pub type TreeDeleterExpectationLess = __tree_deleter<
    Expectation,
    ExpectationLess,
    allocator<Expectation>,
    allocator<__tree_node<Expectation, Expectation>>,
>;

#[cfg(feature = "testing")]
pub type TreeDeleterUntypedFunctionMockerBase = __tree_deleter<
    Ptr<UntypedFunctionMockerBase>,
    less<Ptr<UntypedFunctionMockerBase>>,
    allocator<Ptr<UntypedFunctionMockerBase>>,
    allocator<__tree_node<Ptr<UntypedFunctionMockerBase>, Ptr<UntypedFunctionMockerBase>>>,
>;

pub type TreeDeleterU8 = __tree_deleter<u8, less<u8>, allocator<u8>, allocator<__tree_node_2<u8>>>;

pub type TreeDeleterU32U32Allocator = __tree_deleter<u32, less<u32>, allocator<u32>, allocator<__tree_node_2<u32>>>;

#[cfg(feature = "v8")]
pub type TreeDeleterU32U32ZoneAllocator =
    __tree_deleter<u32, less<u32>, ZoneAllocator<u32>, ZoneAllocator<__tree_node_2<u32>>>;

pub type TreeDeleterU64 = __tree_deleter<u64, less<u64>, allocator<u64>, allocator<__tree_node<u64, u64>>>;

pub type TreeDeleterUsizeUsizeAllocator =
    __tree_deleter<usize, less<usize>, allocator<usize>, allocator<__tree_node<usize, usize>>>;

#[cfg(feature = "unittests")]
pub type TreeDeleterUsizeUsizeStrongRootAllocator =
    __tree_deleter<usize, less<usize>, StrongRootAllocatorUsize, StrongRootAllocator<__tree_node<usize, usize>>>;

pub type TreeDeleterStartAddressLess = __tree_deleter<
    AddressRegion,
    StartAddressLess,
    allocator<AddressRegion>,
    allocator<__tree_node<AddressRegion, AddressRegion>>,
>;

pub type TreeDeleterAddressEndOrder = __tree_deleter<
    Ptr<RegionAllocatorRegion>,
    AddressEndOrder,
    allocator<Ptr<RegionAllocatorRegion>>,
    allocator<__tree_node<Ptr<RegionAllocatorRegion>, Ptr<RegionAllocatorRegion>>>,
>;

pub type TreeDeleterSizeAddressOrder = __tree_deleter<
    Ptr<RegionAllocatorRegion>,
    SizeAddressOrder,
    allocator<Ptr<RegionAllocatorRegion>>,
    allocator<__tree_node<Ptr<RegionAllocatorRegion>, Ptr<RegionAllocatorRegion>>>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterElementsKind =
    __tree_deleter<ElementsKind, less<ElementsKind>, allocator<ElementsKind>, allocator<__tree_node_2<ElementsKind>>>;

#[cfg(feature = "v8")]
pub type TreeDeleterSourceTextModule = __tree_deleter<
    Handle_2<SourceTextModule>,
    AsyncEvaluationOrdinalCompare,
    ZoneAllocator<Handle_2<SourceTextModule>>,
    ZoneAllocatorSourceTextModuleTreeNode,
>;

#[cfg(feature = "unittests")]
pub type TreeDeleterNormalPage = __tree_deleter<
    Ptr<NormalPage>,
    less<Ptr<NormalPage>>,
    allocator<Ptr<NormalPage>>,
    allocator<__tree_node<Ptr<NormalPage>, Ptr<NormalPage>>>,
>;

#[cfg(feature = "unittests")]
pub type TreeDeleterPositionTableEntryComparer = __tree_deleter<
    PositionTableEntry,
    PositionTableEntryComparer,
    allocator<PositionTableEntry>,
    allocator<__tree_node<PositionTableEntry, PositionTableEntry>>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterSegmentedTableSegment = __tree_deleter<
    SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>,
    less<SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>>,
    allocator<SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>>,
    allocator<__tree_node_2<SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>>>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterSegmentedTableSegment_2 = __tree_deleter<
    SegmentedTableSegment<ExternalPointerTableEntry, 536870912>,
    less<SegmentedTableSegment<ExternalPointerTableEntry, 536870912>>,
    allocator<SegmentedTableSegment<ExternalPointerTableEntry, 536870912>>,
    allocator<__tree_node_2<SegmentedTableSegment<ExternalPointerTableEntry, 536870912>>>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterSegmentedTableSegment_3 = __tree_deleter<
    SegmentedTableSegment<JSDispatchEntry, 536870912>,
    less<SegmentedTableSegment<JSDispatchEntry, 536870912>>,
    allocator<SegmentedTableSegment<JSDispatchEntry, 536870912>>,
    allocator<__tree_node_2<SegmentedTableSegment<JSDispatchEntry, 536870912>>>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterSegmentedTableSegment_4 = __tree_deleter<
    SegmentedTableSegment<TrustedPointerTableEntry, 67108864>,
    less<SegmentedTableSegment<TrustedPointerTableEntry, 67108864>>,
    allocator<SegmentedTableSegment<TrustedPointerTableEntry, 67108864>>,
    allocator<__tree_node_2<SegmentedTableSegment<TrustedPointerTableEntry, 67108864>>>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterAccessorPair = __tree_deleter<
    Tagged<AccessorPair>,
    less<Tagged<AccessorPair>>,
    allocator<Tagged<AccessorPair>>,
    AllocatorAccessorPairTagged,
>;

#[cfg(feature = "unittests")]
pub type TreeDeleterSmi =
    __tree_deleter<TaggedSmi, less<TaggedSmi>, allocator<TaggedSmi>, allocator<__tree_node<TaggedSmi, TaggedSmi>>>;

#[cfg(feature = "v8")]
pub type TreeDeleterVariable = __tree_deleter<
    Ptr<variables::Variable>,
    less<Ptr<variables::Variable>>,
    allocator<Ptr<variables::Variable>>,
    allocator<__tree_node<Ptr<variables::Variable>, Ptr<variables::Variable>>>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterImplComparator = __tree_deleter<
    Ptr<CodeAssemblerVariableImpl>,
    ImplComparator,
    ZoneAllocator<Ptr<CodeAssemblerVariableImpl>>,
    ZoneAllocator<__tree_node<Ptr<CodeAssemblerVariableImpl>, Ptr<CodeAssemblerVariableImpl>>>,
>;

#[cfg(feature = "unittests")]
pub type TreeDeleterCompareOperandModuloType = __tree_deleter<
    InstructionOperand,
    CompareOperandModuloType,
    allocator<InstructionOperand>,
    allocator<__tree_node<InstructionOperand, InstructionOperand>>,
>;

#[cfg(feature = "unittests")]
pub type TreeDeleterOperandAsKeyLess = __tree_deleter<
    InstructionOperand,
    OperandAsKeyLess,
    ZoneAllocator<InstructionOperand>,
    ZoneAllocator<__tree_node<InstructionOperand, InstructionOperand>>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterCandidateCompare = __tree_deleter<
    JSInliningHeuristicCandidate,
    CandidateCompare,
    ZoneAllocator<JSInliningHeuristicCandidate>,
    ZoneAllocator<__tree_node<JSInliningHeuristicCandidate, JSInliningHeuristicCandidate>>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterNodeNodeAllocator =
    __tree_deleter<Ptr<Node>, less<Ptr<Node>>, allocator<Ptr<Node>>, allocator<__tree_node<Ptr<Node>, Ptr<Node>>>>;

#[cfg(feature = "v8")]
pub type TreeDeleterNodeNodeZoneAllocator = __tree_deleter<
    Ptr<Node>,
    less<Ptr<Node>>,
    ZoneAllocator<Ptr<Node>>,
    ZoneAllocator<__tree_node<Ptr<Node>, Ptr<Node>>>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterRpoNumberAllocator =
    __tree_deleter<RpoNumber, less<RpoNumber>, allocator<RpoNumber>, allocator<__tree_node_2<RpoNumber>>>;

#[cfg(feature = "v8")]
pub type TreeDeleterRpoNumberZoneAllocator =
    __tree_deleter<RpoNumber, less<RpoNumber>, ZoneAllocator<RpoNumber>, ZoneAllocator<__tree_node_2<RpoNumber>>>;

#[cfg(feature = "unittests")]
pub type TreeDeleterOpIndexAllocator =
    __tree_deleter<OpIndex, less<OpIndex>, allocator<OpIndex>, allocator<__tree_node_2<OpIndex>>>;

#[cfg(feature = "v8")]
pub type TreeDeleterOpIndexZoneAllocator =
    __tree_deleter<OpIndex, less<OpIndex>, ZoneAllocator<OpIndex>, ZoneAllocator<__tree_node_2<OpIndex>>>;

#[cfg(feature = "v8")]
pub type TreeDeleterStoreOp = __tree_deleter<
    StoreLoadInfo<StoreOp>,
    StoreInfoCompare,
    ZoneAllocator<StoreLoadInfo<StoreOp>>,
    ZoneAllocatorStoreOp,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterBasicBlock = __tree_deleter<
    Ptr<maglev_basic_block::BasicBlock>,
    less<Ptr<maglev_basic_block::BasicBlock>>,
    allocator<Ptr<maglev_basic_block::BasicBlock>>,
    allocator<__tree_node<Ptr<maglev_basic_block::BasicBlock>, Ptr<maglev_basic_block::BasicBlock>>>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterValueNode = __tree_deleter<
    Ptr<ValueNode>,
    less<Ptr<ValueNode>>,
    ZoneAllocator<Ptr<ValueNode>>,
    ZoneAllocator<__tree_node<Ptr<ValueNode>, Ptr<ValueNode>>>,
>;

#[cfg(feature = "unittests")]
pub type TreeDeleterNodeNodeAllocator_2 = __tree_deleter<
    Ptr<regexp_nodes::Node>,
    less<Ptr<regexp_nodes::Node>>,
    allocator<Ptr<regexp_nodes::Node>>,
    allocator<__tree_node<Ptr<regexp_nodes::Node>, Ptr<regexp_nodes::Node>>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeDeleterCppInclude =
    __tree_deleter<CppInclude, less<CppInclude>, allocator<CppInclude>, allocator<__tree_node<CppInclude, CppInclude>>>;

#[cfg(feature = "torque_base")]
pub type TreeDeleterSourceIdSourceId =
    __tree_deleter<SourceId, less<SourceId>, allocator<SourceId>, allocator<__tree_node_2<SourceId>>>;

#[cfg(feature = "torque_base")]
pub type TreeDeleterSourcePositionSourcePosition = __tree_deleter<
    SourcePosition,
    less<SourcePosition>,
    allocator<SourcePosition>,
    allocator<__tree_node_2<SourcePosition>>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterString16 =
    __tree_deleter<String16, less<String16>, allocator<String16>, allocator<__tree_node<String16, String16>>>;

pub type TreeDeleterVoid = __tree_deleter<
    Ptr<rt::c_void>,
    less<Ptr<rt::c_void>>,
    allocator<Ptr<rt::c_void>>,
    allocator<__tree_node<Ptr<rt::c_void>, Ptr<rt::c_void>>>,
>;

impl<_Tp: Copy, U: Copy, _Compare: Copy, _Allocator: Copy, T: Copy> CallWrapperTypeInfo<__tree_node_2<_Tp, U>>
    for __tree_deleter<_Tp, _Compare, _Allocator, T>
where
    allocator_traits<T>: Deallocate<T, __tree_node_2<_Tp, U>>,
{
    #[inline(always)]
    unsafe fn call(&self, __ptr: Ptr<__tree_node_2<_Tp, U>>) {
        __tree_deleter::<_Tp, _Compare, _Allocator, T>::call_5::<U>(self, __ptr)
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy, T: Copy, _Compare: Copy> CallWrapperTypeInfo<__tree_node<_Tp, T>>
    for __tree_deleter<_Tp, _Compare, ZoneAllocator<T>, ZoneAllocator<__tree_node<_Tp, T>>>
{
    #[inline(always)]
    unsafe fn call(&self, __ptr: Ptr<__tree_node<_Tp, T>>) {
        __tree_deleter::<_Tp, _Compare, ZoneAllocator<T>, ZoneAllocator<__tree_node<_Tp, T>>>::call_2(self, __ptr)
    }
}

impl<_Tp: Copy, T: Copy, _Compare: Copy> CallWrapperTypeInfo<__tree_node<_Tp, T>>
    for __tree_deleter<_Tp, _Compare, allocator<T>, allocator<__tree_node<_Tp, T>>>
where
    Ptr<T>: DestroyAt<()>,
{
    #[inline(always)]
    unsafe fn call(&self, __ptr: Ptr<__tree_node<_Tp, T>>) {
        __tree_deleter::<_Tp, _Compare, allocator<T>, allocator<__tree_node<_Tp, T>>>::call_4(self, __ptr)
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeU16 as ConstructFromTree<__tree_node_2<u16>, u16, UniquePtrU16Allocator>: __construct_from_tree(&self, __src: Ptr<__tree_node_2<u16>>, __construct: impl Fn(u16) -> UniquePtrU16Allocator + Copy) -> Ptr<__tree_node_2<u16>> = Self::__construct_from_tree_u16);

#[cfg(feature = "v8")]
impl<_Tp: Copy, T: Copy, _Compare: Copy> ConstructFromTreeBlock<__tree_node<_Tp, T>, T>
    for __tree_2<_Tp, _Compare, ZoneAllocator<T>, ZoneAllocator<__tree_node<_Tp, T>>>
where
    unique_ptr_2<__tree_node<_Tp, T>, __tree_node_destructor<ZoneAllocator<__tree_node<_Tp, T>>>>: rt::Destroy,
    unique_ptr_2<
        __tree_node<_Tp, T>,
        __tree_deleter<_Tp, _Compare, ZoneAllocator<T>, ZoneAllocator<__tree_node<_Tp, T>>>,
    >: rt::Destroy,
{
    #[inline(always)]
    unsafe fn __construct_from_tree(
        &self,
        __src: Ptr<__tree_node<_Tp, T>>,
        __construct: impl Fn(
            Ptr<T>,
        ) -> unique_ptr_2<
            __tree_node<_Tp, T>,
            __tree_node_destructor<ZoneAllocator<__tree_node<_Tp, T>>>,
        > + Copy,
    ) -> Ptr<__tree_node<_Tp, T>> {
        __tree_2::<_Tp, _Compare, ZoneAllocator<T>, ZoneAllocator<__tree_node<_Tp, T>>>::__construct_from_tree(
            self,
            __src,
            __construct,
        )
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(__tree<Ptr<Type>, TypeLess, allocator<Ptr<Type>>> as ConstructFromTreeType<Ptr<Type>, Ptr<Type>, TypeLess, CopyConstructTreeClosure<Ptr<Type>, TypeLess, allocator<Ptr<Type>>>>: __construct_from_tree(&self, __src: Ptr<__tree_node<Ptr<Type>, Ptr<Type>>>, __construct: CopyConstructTreeClosure<Ptr<Type>, TypeLess, allocator<Ptr<Type>>>) -> Ptr<__tree_node<Ptr<Type>, Ptr<Type>>> = Self::__construct_from_tree_type);
#[cfg(feature = "unittests")]
rt::forward!(TreeI32I32Allocator as ConstructFromTree<__tree_node_2<i32>, i32, UniquePtrI32TreeNodeAllocator>: __construct_from_tree(&self, __src: Ptr<__tree_node_2<i32>>, __construct: impl Fn(i32) -> UniquePtrI32TreeNodeAllocator + Copy) -> Ptr<__tree_node_2<i32>> = Self::__construct_from_tree_i32_less);

#[cfg(feature = "v8")]
impl<_Tp: Copy, T: Copy, _Compare: Copy>
    ConstructFromTree<
        __tree_node<_Tp, T>,
        Ptr<T>,
        unique_ptr_2<__tree_node<_Tp, T>, __tree_node_destructor<allocator<__tree_node<_Tp, T>>>>,
    > for __tree<_Tp, _Compare, allocator<T>>
where
    unique_ptr_2<__tree_node<_Tp, T>, __tree_node_destructor<allocator<__tree_node<_Tp, T>>>>: rt::Destroy,
    unique_ptr_2<__tree_node<_Tp, T>, __tree_deleter<_Tp, _Compare, allocator<T>, allocator<__tree_node<_Tp, T>>>>:
        rt::Destroy,
{
    #[inline(always)]
    unsafe fn __construct_from_tree(
        &self,
        __src: Ptr<__tree_node<_Tp, T>>,
        __construct: impl Fn(
            Ptr<T>,
        )
            -> unique_ptr_2<__tree_node<_Tp, T>, __tree_node_destructor<allocator<__tree_node<_Tp, T>>>>
        + Copy,
    ) -> Ptr<__tree_node<_Tp, T>> {
        __tree::<_Tp, _Compare, allocator<T>>::__construct_from_tree(self, __src, __construct)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(TreeI32I32Allocator_2 as ConstructFromTree<TreeNodeI32I32ValueType, pair<i32, i32>, unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>>>: __construct_from_tree(&self, __src: Ptr<TreeNodeI32I32ValueType>, __construct: impl Fn(pair<i32, i32>) -> unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>> + Copy) -> Ptr<TreeNodeI32I32ValueType> = Self::__construct_from_tree_i32_map_value_compare);

#[cfg(feature = "unittests")]
impl<T: Copy> ConstructFromTreeBlock<__tree_node_2<__value_type<i32, T>, pair<i32, T>>, pair<i32, T>>
    for __tree_2<
        __value_type<i32, T>,
        __map_value_compare<i32, pair<i32, T>, less<i32>>,
        ZoneAllocator<pair<i32, T>>,
        ZoneAllocator<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>,
    >
where
    unique_ptr_2<
        __tree_node_2<__value_type<i32, T>, pair<i32, T>>,
        __tree_node_destructor<ZoneAllocator<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>>,
    >: rt::Destroy,
    unique_ptr_2<
        __tree_node_2<__value_type<i32, T>, pair<i32, T>>,
        __tree_deleter<
            __value_type<i32, T>,
            __map_value_compare<i32, pair<i32, T>, less<i32>>,
            ZoneAllocator<pair<i32, T>>,
            ZoneAllocator<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>,
        >,
    >: rt::Destroy,
{
    #[inline(always)]
    unsafe fn __construct_from_tree(
        &self,
        __src: Ptr<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>,
        __construct: impl Fn(
            Ptr<pair<i32, T>>,
        ) -> unique_ptr_2<
            __tree_node_2<__value_type<i32, T>, pair<i32, T>>,
            __tree_node_destructor<ZoneAllocator<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>>,
        > + Copy,
    ) -> Ptr<__tree_node_2<__value_type<i32, T>, pair<i32, T>>> {
        __tree_2::<
            __value_type<i32, T>,
            __map_value_compare<i32, pair<i32, T>, less<i32>>,
            ZoneAllocator<pair<i32, T>>,
            ZoneAllocator<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>,
        >::__construct_from_tree(self, __src, __construct)
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(TreeStringBasicStringString as ConstructFromTreeType<__value_type<string, string>, pair<string, string>, MapValueCompareI8CharTraitsStringBasicString, CopyConstructTreeClosureString>: __construct_from_tree(&self, __src: Ptr<TreeNodeStringConst>, __construct: CopyConstructTreeClosureString) -> Ptr<TreeNodeStringConst> = Self::__construct_from_tree_string_value_type);
#[cfg(feature = "v8")]
rt::forward!(TreeStringBasicStringString as ConstructFromTree<TreeNodeStringConst, Ptr<pair<string, string>>, UniquePtrStringValueTypeString>: __construct_from_tree(&self, __src: Ptr<TreeNodeStringConst>, __construct: impl Fn(Ptr<pair<string, string>>) -> UniquePtrStringValueTypeString + Copy) -> Ptr<TreeNodeStringConst> = Self::__construct_from_tree_string_map_value_compare);
#[cfg(feature = "unittests")]
rt::forward!(TreeI32U32 as ConstructFromTree<TreeNodeI32U32, pair<u32, i32>, unique_ptr_2<TreeNodeI32U32, __tree_node_destructor<allocator<TreeNodeI32U32>>>>: __construct_from_tree(&self, __src: Ptr<TreeNodeI32U32>, __construct: impl Fn(pair<u32, i32>) -> unique_ptr_2<TreeNodeI32U32, __tree_node_destructor<allocator<TreeNodeI32U32>>> + Copy) -> Ptr<TreeNodeI32U32> = Self::__construct_from_tree_u32);
#[cfg(feature = "testing")]
rt::forward!(TreeU32U32Pair as ConstructFromTree<TreeNodeU32U32, pair<u32, u32>, unique_ptr_2<TreeNodeU32U32, __tree_node_destructor<allocator<TreeNodeU32U32>>>>: __construct_from_tree(&self, __src: Ptr<TreeNodeU32U32>, __construct: impl Fn(pair<u32, u32>) -> unique_ptr_2<TreeNodeU32U32, __tree_node_destructor<allocator<TreeNodeU32U32>>> + Copy) -> Ptr<TreeNodeU32U32> = Self::__construct_from_tree_u32);
#[cfg(feature = "unittests")]
rt::forward!(TreeInterpreterStateKey as ConstructFromTree<TreeNodeInterpreterStateKey, Ptr<pair<InterpreterStateKey, InterpreterStateKey>>, unique_ptr_2<TreeNodeInterpreterStateKey, __tree_node_destructor<allocator<TreeNodeInterpreterStateKey>>>>: __construct_from_tree(&self, __src: Ptr<TreeNodeInterpreterStateKey>, __construct: impl Fn(Ptr<pair<InterpreterStateKey, InterpreterStateKey>>) -> unique_ptr_2<TreeNodeInterpreterStateKey, __tree_node_destructor<allocator<TreeNodeInterpreterStateKey>>> + Copy) -> Ptr<TreeNodeInterpreterStateKey> = Self::__construct_from_tree_interpreter_state_key);
#[cfg(feature = "v8")]
rt::forward!(TreeUsizeUsize as ConstructFromTree<__tree_node<usize, usize>, usize, UniquePtrUsizeTreeNodeAllocator>: __construct_from_tree(&self, __src: Ptr<__tree_node<usize, usize>>, __construct: impl Fn(usize) -> UniquePtrUsizeTreeNodeAllocator + Copy) -> Ptr<__tree_node<usize, usize>> = Self::__construct_from_tree_usize);

pub trait ConstructFromTree<T, U, V>: Sized {
    unsafe fn __construct_from_tree(&self, __src: Ptr<T>, __construct: impl Fn(U) -> V + Copy) -> Ptr<T>;
}

#[cfg(feature = "v8")]
pub trait ConstructFromTreeBlock<T, U>: Sized {
    unsafe fn __construct_from_tree(
        &self,
        __src: Ptr<T>,
        __construct: impl Fn(Ptr<U>) -> unique_ptr_2<T, __tree_node_destructor<ZoneAllocator<T>>> + Copy,
    ) -> Ptr<T>;
}

pub trait ConstructFromTreeType<_Tp, T, _Compare, _NodeConstructor>: Sized {
    unsafe fn __construct_from_tree(
        &self,
        __src: Ptr<__tree_node<_Tp, T>>,
        __construct: _NodeConstructor,
    ) -> Ptr<__tree_node<_Tp, T>>;
}

#[cfg(feature = "v8")]
rt::forward!(TreeBlock as CopyConstructTree<__tree_node<Ptr<Block>, Ptr<Block>>>: __copy_construct_tree(&self, __src: Ptr<__tree_node<Ptr<Block>, Ptr<Block>>>) -> Ptr<__tree_node<Ptr<Block>, Ptr<Block>>> = Self::__copy_construct_tree);

#[cfg(feature = "unittests")]
impl<T: Copy> CopyConstructTree<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>
    for __tree_2<
        __value_type<i32, T>,
        __map_value_compare<i32, pair<i32, T>, less<i32>>,
        ZoneAllocator<pair<i32, T>>,
        ZoneAllocator<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>,
    >
where
    unique_ptr_2<
        __tree_node_2<__value_type<i32, T>, pair<i32, T>>,
        __tree_node_destructor<ZoneAllocator<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>>,
    >: rt::Destroy,
    unique_ptr_2<
        __tree_node_2<__value_type<i32, T>, pair<i32, T>>,
        __tree_deleter<
            __value_type<i32, T>,
            __map_value_compare<i32, pair<i32, T>, less<i32>>,
            ZoneAllocator<pair<i32, T>>,
            ZoneAllocator<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>,
        >,
    >: rt::Destroy,
{
    #[inline(always)]
    unsafe fn __copy_construct_tree(
        &self,
        __src: Ptr<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>,
    ) -> Ptr<__tree_node_2<__value_type<i32, T>, pair<i32, T>>> {
        __tree_2::<
            __value_type<i32, T>,
            __map_value_compare<i32, pair<i32, T>, less<i32>>,
            ZoneAllocator<pair<i32, T>>,
            ZoneAllocator<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>,
        >::__copy_construct_tree(self, __src)
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeMapRefZoneCompactSet as CopyConstructTree<TreeNodeMapRefZoneCompactSet>: __copy_construct_tree(&self, __src: Ptr<TreeNodeMapRefZoneCompactSet>) -> Ptr<TreeNodeMapRefZoneCompactSet> = Self::__copy_construct_tree);
#[cfg(feature = "v8")]
rt::forward!(TreeFieldOrElementValue as CopyConstructTree<TreeNodeFieldOrElementValue>: __copy_construct_tree(&self, __src: Ptr<TreeNodeFieldOrElementValue>) -> Ptr<TreeNodeFieldOrElementValue> = Self::__copy_construct_tree);
#[cfg(feature = "v8")]
rt::forward!(TreeNodeVariable as CopyConstructTree<TreeNodeNodeVariable>: __copy_construct_tree(&self, __src: Ptr<TreeNodeNodeVariable>) -> Ptr<TreeNodeNodeVariable> = Self::__copy_construct_tree);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    CopyConstructTree<__tree_node<__value_type<T, PersistentMap<Ptr<Node>, U>>, pair<T, PersistentMap<Ptr<Node>, U>>>>
    for __tree_2<
        __value_type<T, PersistentMap<Ptr<Node>, U>>,
        __map_value_compare<T, pair<T, PersistentMap<Ptr<Node>, U>>, less<T>>,
        ZoneAllocator<pair<T, PersistentMap<Ptr<Node>, U>>>,
        ZoneAllocator<__tree_node<__value_type<T, PersistentMap<Ptr<Node>, U>>, pair<T, PersistentMap<Ptr<Node>, U>>>>,
    >
where
    unique_ptr_2<
        __tree_node<__value_type<T, PersistentMap<Ptr<Node>, U>>, pair<T, PersistentMap<Ptr<Node>, U>>>,
        __tree_node_destructor<
            ZoneAllocator<
                __tree_node<__value_type<T, PersistentMap<Ptr<Node>, U>>, pair<T, PersistentMap<Ptr<Node>, U>>>,
            >,
        >,
    >: rt::Destroy,
    unique_ptr_2<
        __tree_node<__value_type<T, PersistentMap<Ptr<Node>, U>>, pair<T, PersistentMap<Ptr<Node>, U>>>,
        __tree_deleter<
            __value_type<T, PersistentMap<Ptr<Node>, U>>,
            __map_value_compare<T, pair<T, PersistentMap<Ptr<Node>, U>>, less<T>>,
            ZoneAllocator<pair<T, PersistentMap<Ptr<Node>, U>>>,
            ZoneAllocator<
                __tree_node<__value_type<T, PersistentMap<Ptr<Node>, U>>, pair<T, PersistentMap<Ptr<Node>, U>>>,
            >,
        >,
    >: rt::Destroy,
{
    #[inline(always)]
    unsafe fn __copy_construct_tree(
        &self,
        __src: Ptr<__tree_node<__value_type<T, PersistentMap<Ptr<Node>, U>>, pair<T, PersistentMap<Ptr<Node>, U>>>>,
    ) -> Ptr<__tree_node<__value_type<T, PersistentMap<Ptr<Node>, U>>, pair<T, PersistentMap<Ptr<Node>, U>>>> {
        __tree_2::<
            __value_type<T, PersistentMap<Ptr<Node>, U>>,
            __map_value_compare<T, pair<T, PersistentMap<Ptr<Node>, U>>, less<T>>,
            ZoneAllocator<pair<T, PersistentMap<Ptr<Node>, U>>>,
            ZoneAllocator<
                __tree_node<__value_type<T, PersistentMap<Ptr<Node>, U>>, pair<T, PersistentMap<Ptr<Node>, U>>>,
            >,
        >::__copy_construct_tree_value_type___tree_node_ptr(self, __src)
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeBranchCondition as CopyConstructTree<TreeNodeBranchCondition>: __copy_construct_tree(&self, __src: Ptr<TreeNodeBranchCondition>) -> Ptr<TreeNodeBranchCondition> = Self::__copy_construct_tree_value_type___tree_node_ptr);
#[cfg(feature = "v8")]
rt::forward!(TreeNodeWithType as CopyConstructTree<TreeNodeNodeWithType>: __copy_construct_tree(&self, __src: Ptr<TreeNodeNodeWithType>) -> Ptr<TreeNodeNodeWithType> = Self::__copy_construct_tree_value_type___tree_node_ptr);
#[cfg(feature = "v8")]
rt::forward!(TreeFieldInfo as CopyConstructTree<TreeNodeFieldInfo>: __copy_construct_tree(&self, __src: Ptr<TreeNodeFieldInfo>) -> Ptr<TreeNodeFieldInfo> = Self::__copy_construct_tree_value_type___tree_node_ptr);
#[cfg(feature = "v8")]
rt::forward!(TreeFieldInfo_2 as CopyConstructTree<TreeNodeFieldInfo_2>: __copy_construct_tree(&self, __src: Ptr<TreeNodeFieldInfo_2>) -> Ptr<TreeNodeFieldInfo_2> = Self::__copy_construct_tree_value_type___tree_node_ptr);

pub type CopyConstructTreeClosureString = CopyConstructTreeClosure<
    __value_type<string, string>,
    MapValueCompareI8CharTraitsStringBasicString,
    allocator<pair<string, string>>,
>;

pub trait ConstructNodeItem<T, U, _Args0>: Sized {
    unsafe fn __construct_node(&self, __args: T) -> U;
}

impl<T: Copy> AssignFromTreeString<__tree_node_2<__value_type<T, i32>, pair<T, i32>>, pair<T, i32>>
    for __tree<__value_type<T, i32>, __map_value_compare<T, pair<T, i32>, less<T>>, allocator<pair<T, i32>>>
{
    #[inline(always)]
    unsafe fn __assign_from_tree(
        &self,
        __dest: Ptr<__tree_node_2<__value_type<T, i32>, pair<T, i32>>>,
        __src: Ptr<__tree_node_2<__value_type<T, i32>, pair<T, i32>>>,
        __assign: impl Fn(Ptr<pair<T, i32>>, Ptr<pair<T, i32>>) + Copy,
        __construct_subtree: impl Fn(
            Ptr<__tree_node_2<__value_type<T, i32>, pair<T, i32>>>,
        ) -> Ptr<__tree_node_2<__value_type<T, i32>, pair<T, i32>>>
        + Copy,
    ) -> Ptr<__tree_node_2<__value_type<T, i32>, pair<T, i32>>> {
        __tree::<__value_type<T, i32>, __map_value_compare<T, pair<T, i32>, less<T>>, allocator<pair<T, i32>>>::__assign_from_tree_value_type___tree_node_ptr(self, __dest, __src, __assign, __construct_subtree)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> AssignFromTree<__tree_node_2<__value_type<i32, T>, pair<i32, T>>, i32, T>
    for __tree_2<
        __value_type<i32, T>,
        __map_value_compare<i32, pair<i32, T>, less<i32>>,
        ZoneAllocator<pair<i32, T>>,
        ZoneAllocator<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>,
    >
{
    #[inline(always)]
    unsafe fn __assign_from_tree(
        &self,
        __dest: Ptr<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>,
        __src: Ptr<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>,
        __assign: impl Fn(Ptr<pair<i32, T>>, Ptr<pair<i32, T>>) + Copy,
        __construct_subtree: impl Fn(
            Ptr<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>,
        ) -> Ptr<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>
        + Copy,
    ) -> Ptr<__tree_node_2<__value_type<i32, T>, pair<i32, T>>> {
        __tree_2::<
            __value_type<i32, T>,
            __map_value_compare<i32, pair<i32, T>, less<i32>>,
            ZoneAllocator<pair<i32, T>>,
            ZoneAllocator<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>,
        >::__assign_from_tree(self, __dest, __src, __assign, __construct_subtree)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> AssignFromTree<__tree_node<__value_type<T, U>, pair<T, U>>, T, U>
    for __tree_2<
        __value_type<T, U>,
        __map_value_compare<T, pair<T, U>, less<T>>,
        ZoneAllocator<pair<T, U>>,
        ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>,
    >
{
    #[inline(always)]
    unsafe fn __assign_from_tree(
        &self,
        __dest: Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>,
        __src: Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>,
        __assign: impl Fn(Ptr<pair<T, U>>, Ptr<pair<T, U>>) + Copy,
        __construct_subtree: impl Fn(
            Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>,
        ) -> Ptr<__tree_node<__value_type<T, U>, pair<T, U>>>
        + Copy,
    ) -> Ptr<__tree_node<__value_type<T, U>, pair<T, U>>> {
        __tree_2::<
            __value_type<T, U>,
            __map_value_compare<T, pair<T, U>, less<T>>,
            ZoneAllocator<pair<T, U>>,
            ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>,
        >::__assign_from_tree(self, __dest, __src, __assign, __construct_subtree)
    }
}

impl<_Tp: Copy, T: Copy, _Compare: Copy> AssignFromTreeString<__tree_node<_Tp, T>, T>
    for __tree<_Tp, _Compare, allocator<T>>
where
    Ptr<T>: DestroyAt<()>,
{
    #[inline(always)]
    unsafe fn __assign_from_tree(
        &self,
        __dest: Ptr<__tree_node<_Tp, T>>,
        __src: Ptr<__tree_node<_Tp, T>>,
        __assign: impl Fn(Ptr<T>, Ptr<T>) + Copy,
        __construct_subtree: impl Fn(Ptr<__tree_node<_Tp, T>>) -> Ptr<__tree_node<_Tp, T>> + Copy,
    ) -> Ptr<__tree_node<_Tp, T>> {
        __tree::<_Tp, _Compare, allocator<T>>::__assign_from_tree(self, __dest, __src, __assign, __construct_subtree)
    }
}

pub trait AssignValue_2<T, U, _From>: Sized {
    unsafe fn __assign_value(__lhs: _From, __rhs: _From);
}

pub trait AssignValue<T, U, _From>: Sized {
    unsafe fn __assign_value(__lhs: _From, __rhs: _From);
}

pub trait CopyConstructTree<T>: Sized {
    unsafe fn __copy_construct_tree(&self, __src: Ptr<T>) -> Ptr<T>;
}

pub trait AssignFromTreeString<T, U>: Sized {
    unsafe fn __assign_from_tree(
        &self,
        __dest: Ptr<T>,
        __src: Ptr<T>,
        __assign: impl Fn(Ptr<U>, Ptr<U>) + Copy,
        __construct_subtree: impl Fn(Ptr<T>) -> Ptr<T> + Copy,
    ) -> Ptr<T>;
}

pub trait AssignFromTree<T, U, V>: Sized {
    unsafe fn __assign_from_tree(
        &self,
        __dest: Ptr<T>,
        __src: Ptr<T>,
        __assign: impl Fn(Ptr<pair<U, V>>, Ptr<pair<U, V>>) + Copy,
        __construct_subtree: impl Fn(Ptr<T>) -> Ptr<T> + Copy,
    ) -> Ptr<T>;
}

#[cfg(feature = "unittests")]
rt::forward!(TreeI32I32Allocator_2 as Assign<()>: assign(&self, __t: Ptr<TreeI32I32Allocator_2>) -> Ptr<TreeI32I32Allocator_2> = Self::assign);
#[cfg(feature = "unittests")]
rt::forward!(TreeI32U32 as Assign<()>: assign(&self, __t: Ptr<TreeI32U32>) -> Ptr<TreeI32U32> = Self::assign);

#[cfg(feature = "unittests")]
impl<T: Copy> Assign_2
    for __tree_2<
        __value_type<i32, T>,
        __map_value_compare<i32, pair<i32, T>, less<i32>>,
        ZoneAllocator<pair<i32, T>>,
        ZoneAllocator<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>,
    >
where
    unique_ptr_2<
        __tree_node_2<__value_type<i32, T>, pair<i32, T>>,
        __tree_node_destructor<ZoneAllocator<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>>,
    >: rt::Destroy,
    unique_ptr_2<
        __tree_node_2<__value_type<i32, T>, pair<i32, T>>,
        __tree_deleter<
            __value_type<i32, T>,
            __map_value_compare<i32, pair<i32, T>, less<i32>>,
            ZoneAllocator<pair<i32, T>>,
            ZoneAllocator<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>,
        >,
    >: rt::Destroy,
{
    #[inline(always)]
    unsafe fn assign(
        &self,
        __t: Ptr<
            __tree_2<
                __value_type<i32, T>,
                __map_value_compare<i32, pair<i32, T>, less<i32>>,
                ZoneAllocator<pair<i32, T>>,
                ZoneAllocator<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>,
            >,
        >,
    ) -> Ptr<
        __tree_2<
            __value_type<i32, T>,
            __map_value_compare<i32, pair<i32, T>, less<i32>>,
            ZoneAllocator<pair<i32, T>>,
            ZoneAllocator<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>,
        >,
    > {
        __tree_2::<
            __value_type<i32, T>,
            __map_value_compare<i32, pair<i32, T>, less<i32>>,
            ZoneAllocator<pair<i32, T>>,
            ZoneAllocator<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>,
        >::assign(self, __t)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> Assign_2
    for __tree_2<
        __value_type<T, U>,
        __map_value_compare<T, pair<T, U>, less<T>>,
        ZoneAllocator<pair<T, U>>,
        ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>,
    >
where
    Self: AssignValue<T, U, Ptr<pair<T, U>>> + CopyConstructTree<__tree_node<__value_type<T, U>, pair<T, U>>>,
{
    #[inline(always)]
    unsafe fn assign(
        &self,
        __t: Ptr<
            __tree_2<
                __value_type<T, U>,
                __map_value_compare<T, pair<T, U>, less<T>>,
                ZoneAllocator<pair<T, U>>,
                ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>,
            >,
        >,
    ) -> Ptr<
        __tree_2<
            __value_type<T, U>,
            __map_value_compare<T, pair<T, U>, less<T>>,
            ZoneAllocator<pair<T, U>>,
            ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>,
        >,
    > {
        __tree_2::<
            __value_type<T, U>,
            __map_value_compare<T, pair<T, U>, less<T>>,
            ZoneAllocator<pair<T, U>>,
            ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>,
        >::assign(self, __t)
    }
}

impl<T: Copy, U: Copy> Assign<U>
    for __tree<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, less<string>>,
        allocator<pair<string, T>>,
    >
where
    Self: AssignValue_2<string, T, Ptr<pair<string, T>>>
        + ConstructFromTree<__tree_node<__value_type<string, T>, pair<string, T>>, Ptr<pair<string, T>>, U>
        + ConstructNode<Ptr<pair<string, T>>, U, Ptr<pair<string, T>>>,
    pair<string, T>: memory::Destroy,
{
    #[inline(always)]
    unsafe fn assign(
        &self,
        __t: Ptr<
            __tree<
                __value_type<string, T>,
                __map_value_compare<string, pair<string, T>, less<string>>,
                allocator<pair<string, T>>,
            >,
        >,
    ) -> Ptr<
        __tree<
            __value_type<string, T>,
            __map_value_compare<string, pair<string, T>, less<string>>,
            allocator<pair<string, T>>,
        >,
    > {
        __tree::<
            __value_type<string, T>,
            __map_value_compare<string, pair<string, T>, less<string>>,
            allocator<pair<string, T>>,
        >::assign_string::<U>(self, __t)
    }
}

impl<_Compare: Copy> __tree<string, _Compare, allocator<string>> {
    pub unsafe fn __move_assign_string(&self, __t: Ptr<Self>, p2: false_type) {
        self.destroy_with_nd::<__tree_node<string, string>>(__static_fancy_pointer_cast::<
            _,
            __tree_node<string, string>,
        >(self.__end_node_mut().__left));
        self.m().__begin_node = __t.__begin_node;
        self.m().__end_node = __t.__end_node;
        self.__move_assign_alloc(__t);
        self.m().__size = __t.__size;
        if self.__size == 0 {
            self.m().__begin_node = self.__end_node_mut();
        } else {
            self.__end_node_mut().__left.m().__parent = __static_fancy_pointer_cast_2(self.__end_node_mut());
            __t.m().__begin_node = __t.__end_node_mut();
            __t.__end_node_mut().m().__left = Ptr::null();
            __t.m().__size = 0;
        }
    }

    pub unsafe fn __find_equal_mut_string(
        &self,
        __v: Ptr<string>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        let mut nd = self.__root::<__tree_node<string, string>>();
        if nd.is_null() {
            let end = self.__end_node_mut();
            return pair::with_u1(end, end.__left.p());
        }
        let mut node_ptr = self.__root_ptr();
        loop {
            let comp_res = __lazy_synth_three_way_comparator::<LessVoid, string, string>::call::<
                _,
                _,
                __default_three_way_comparator_2<string, string>,
                (),
            >(__v, nd.__get_value());
            if comp_res.__less_2() {
                if nd.__left.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__left.p());
                }
                node_ptr = nd.__left.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<string, string>>(nd.__left);
            } else if comp_res.__greater_2() {
                if nd.__right.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__right.p());
                }
                node_ptr = nd.__right.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<string, string>>(nd.__right);
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }
}

pub trait AssignMove: Sized {
    unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self>;
}

#[cfg(feature = "v8")]
rt::forward!(TreeHeapObjectHeader as MoveAssign<()>: __move_assign(&self, __t: Ptr<TreeHeapObjectHeader>, p2: false_type) = Self::__move_assign);
rt::forward!(TreeUsizeUsize as MoveAssign<()>: __move_assign(&self, __t: Ptr<TreeUsizeUsize>, p2: false_type) = Self::__move_assign);
rt::forward!(TreeI32I32Allocator_2 as MoveAssign<()>: __move_assign(&self, __t: Ptr<TreeI32I32Allocator_2>, p2: false_type) = Self::__move_assign::<TreeNodeI32I32ValueType>);
#[cfg(feature = "benchmarks")]
rt::forward!(TreeCounter as MoveAssign<()>: __move_assign(&self, __t: Ptr<TreeCounter>, p2: false_type) = Self::__move_assign::<TreeNodeCounter>);
#[cfg(feature = "redline")]
rt::forward!(TreeStringConst as MoveAssign<()>: __move_assign(&self, __t: Ptr<TreeStringConst>, p2: false_type) = Self::__move_assign::<TreeNodeStringConst>);
rt::forward!(TreeU8ValueType as MoveAssign<()>: __move_assign(&self, __t: Ptr<TreeU8ValueType>, p2: false_type) = Self::__move_assign::<TreeNodeU8>);

impl<T: Copy, U: Copy> MoveAssign<U>
    for __tree<__value_type<u32, T>, __map_value_compare<u32, pair<u32, T>, less<u32>>, allocator<pair<u32, T>>>
where
    __tree_deleter<
        __value_type<u32, T>,
        __map_value_compare<u32, pair<u32, T>, less<u32>>,
        allocator<pair<u32, T>>,
        allocator<U>,
    >: CallWrapperTypeInfo<U>,
{
    #[inline(always)]
    unsafe fn __move_assign(
        &self,
        __t: Ptr<
            __tree<__value_type<u32, T>, __map_value_compare<u32, pair<u32, T>, less<u32>>, allocator<pair<u32, T>>>,
        >,
        p2: false_type,
    ) {
        __tree::<__value_type<u32, T>, __map_value_compare<u32, pair<u32, T>, less<u32>>, allocator<pair<u32, T>>>::__move_assign::<U>(self, __t, p2)
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(TreeJsonObject as MoveAssign<()>: __move_assign(&self, __t: Ptr<TreeJsonObject>, p2: false_type) = Self::__move_assign_value_type);

#[cfg(feature = "torque_base")]
impl<T: Copy> MoveAssign<()>
    for __tree<
        __value_type<SourceId, vector<T, allocator<T>>>,
        __map_value_compare<SourceId, pair<SourceId, vector<T, allocator<T>>>, less<SourceId>>,
        allocator<pair<SourceId, vector<T, allocator<T>>>>,
    >
{
    #[inline(always)]
    unsafe fn __move_assign(
        &self,
        __t: Ptr<
            __tree<
                __value_type<SourceId, vector<T, allocator<T>>>,
                __map_value_compare<SourceId, pair<SourceId, vector<T, allocator<T>>>, less<SourceId>>,
                allocator<pair<SourceId, vector<T, allocator<T>>>>,
            >,
        >,
        p2: false_type,
    ) {
        __tree::<
            __value_type<SourceId, vector<T, allocator<T>>>,
            __map_value_compare<SourceId, pair<SourceId, vector<T, allocator<T>>>, less<SourceId>>,
            allocator<pair<SourceId, vector<T, allocator<T>>>>,
        >::__move_assign_value_type(self, __t, p2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(__tree<string, LengthThenLex, allocator<string>> as MoveAssign<()>: __move_assign(&self, __t: Ptr<__tree<string, LengthThenLex, allocator<string>>>, p2: false_type) = Self::__move_assign_string);
rt::forward!(__tree<string, LessVoid, allocator<string>> as MoveAssign<()>: __move_assign(&self, __t: Ptr<__tree<string, LessVoid, allocator<string>>>, p2: false_type) = Self::__move_assign_string);
rt::forward!(TreeI8CharTraitsString as MoveAssign<()>: __move_assign(&self, __t: Ptr<TreeI8CharTraitsString>, p2: false_type) = Self::__move_assign_tree::<__tree_node<string, string>>);
#[cfg(feature = "unittests")]
rt::forward!(TreeOpIndexAllocator as MoveAssign<()>: __move_assign(&self, __t: Ptr<TreeOpIndexAllocator>, p2: false_type) = Self::__move_assign_tree::<__tree_node_2<OpIndex>>);
#[cfg(feature = "v8")]
rt::forward!(TreeTask as FindLeafHigh<PairF64Const>: __find_leaf_high(&self, __parent: Ptr<Ptr<__tree_end_node>>, __v: Ptr<PairF64Const>) -> Ptr<Ptr<__tree_node_base>> = Self::__find_leaf_high);
#[cfg(feature = "v8")]
rt::forward!(TreeI32Usize as FindLeafHigh<pair<usize, i32>>: __find_leaf_high(&self, __parent: Ptr<Ptr<__tree_end_node>>, __v: Ptr<pair<usize, i32>>) -> Ptr<Ptr<__tree_node_base>> = Self::__find_leaf_high);
#[cfg(feature = "v8")]
rt::forward!(TreeCodeEntryMapInfo as FindLeafHigh<pair<usize, CodeEntryMapInfo>>: __find_leaf_high(&self, __parent: Ptr<Ptr<__tree_end_node>>, __v: Ptr<pair<usize, CodeEntryMapInfo>>) -> Ptr<Ptr<__tree_node_base>> = Self::__find_leaf_high_ptr___tree_node_base_ptr___tree_end_node_ptr_ref);
#[cfg(feature = "unittests")]
rt::forward!(TreeStringBasicStringCrashKeyId as FindLeafHigh<pair<CrashKeyId, string>>: __find_leaf_high(&self, __parent: Ptr<Ptr<__tree_end_node>>, __v: Ptr<pair<CrashKeyId, string>>) -> Ptr<Ptr<__tree_node_base>> = Self::__find_leaf_high_ptr___tree_node_base_ptr___tree_end_node_ptr_ref);
#[cfg(feature = "unittests")]
rt::forward!(TreeNodeNodeAllocator as FindLeafHigh<Ptr<Node>>: __find_leaf_high(&self, __parent: Ptr<Ptr<__tree_end_node>>, __v: Ptr<Ptr<Node>>) -> Ptr<Ptr<__tree_node_base>> = Self::__find_leaf_high);

#[cfg(feature = "v8")]
impl<_Tp: Copy, _Compare: Copy> __tree_2<_Tp, _Compare, ZoneAllocator<_Tp>, ZoneAllocator<__tree_node<_Tp, _Tp>>> {
    pub unsafe fn __find_equal_mut_3(&self, __v: Ptr<_Tp>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>>
    where
        __lazy_compare_result<_Compare, _Tp>: Less + Greater,
    {
        let mut nd = self.__root::<__tree_node<_Tp, _Tp>>();
        if nd.is_null() {
            let end = self.__end_node_mut();
            return pair::with_u1(end, end.__left.p());
        }
        let mut node_ptr = self.__root_ptr();
        let transparent = self.value_comp_mut();
        let comp = __lazy_synth_three_way_comparator_2::<_Compare, _Tp>::new(transparent);
        loop {
            let comp_res = comp.call(__v, nd.__get_value());
            if <__lazy_compare_result<_Compare, _Tp> as Less>::__less(&comp_res) {
                if nd.__left.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__left.p());
                }
                node_ptr = nd.__left.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<_Tp, _Tp>>(nd.__left);
            } else if <__lazy_compare_result<_Compare, _Tp> as Greater>::__greater(&comp_res) {
                if nd.__right.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__right.p());
                }
                node_ptr = nd.__right.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<_Tp, _Tp>>(nd.__right);
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }
}

impl<_Tp: Copy, _Allocator: Copy> __tree<_Tp, less<_Tp>, _Allocator> {
    pub unsafe fn __find_equal_mut_4<T: Copy>(
        &self,
        __v: Ptr<_Tp>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>>
    where
        T: utility::Call<_Tp, _Tp, ()>,
    {
        let mut nd = self.__root::<__tree_node<_Tp, _Tp>>();
        if nd.is_null() {
            let end = self.__end_node_mut();
            return pair::with_u1(end, end.__left.p());
        }
        let mut node_ptr = self.__root_ptr();
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator::<LessVoid, _Tp, _Tp>::call::<_, _, T, ()>(*__v, *nd.__get_value());
            if comp_res.__less_2() {
                if nd.__left.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__left.p());
                }
                node_ptr = nd.__left.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<_Tp, _Tp>>(nd.__left);
            } else if comp_res.__greater_2() {
                if nd.__right.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__right.p());
                }
                node_ptr = nd.__right.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<_Tp, _Tp>>(nd.__right);
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }
}

impl<_Tp: Copy, _Allocator: Copy, T: Copy> __tree_2<_Tp, less<_Tp>, _Allocator, T> {
    pub unsafe fn __find_equal_mut_2(&self, __v: Ptr<_Tp>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>>
    where
        __default_three_way_comparator<_Tp>: utility::Call<_Tp, _Tp, ()>,
    {
        let mut nd = self.__root::<__tree_node_2<_Tp>>();
        if nd.is_null() {
            let end = self.__end_node_mut();
            return pair::with_u1(end, end.__left.p());
        }
        let mut node_ptr = self.__root_ptr();
        loop {
            let comp_res = __lazy_synth_three_way_comparator::<LessVoid, _Tp, _Tp>::call::<
                _,
                _,
                __default_three_way_comparator<_Tp>,
                (),
            >(*__v, *nd.__get_value());
            if comp_res.__less_2() {
                if nd.__left.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__left.p());
                }
                node_ptr = nd.__left.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node_2<_Tp>>(nd.__left);
            } else if comp_res.__greater_2() {
                if nd.__right.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__right.p());
                }
                node_ptr = nd.__right.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node_2<_Tp>>(nd.__right);
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }
}

impl<T: Copy>
    __tree<__value_type<string, T>, __map_value_compare<string, pair<string, T>, LessVoid>, allocator<pair<string, T>>>
{
    pub unsafe fn __find_equal_mut(
        &self,
        __v: Ptr<pair<string, T>>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        let mut nd = self.__root::<__tree_node<__value_type<string, T>, pair<string, T>>>();
        if nd.is_null() {
            let end = self.__end_node_mut();
            return pair::with_u1(end, end.__left.p());
        }
        let mut node_ptr = self.__root_ptr();
        let transparent = self.value_comp_mut();
        let comp = LazySynthThreeWayComparatorMapValueComparePair::<
            __map_value_compare<string, pair<string, T>, LessVoid>,
            pair<string, T>,
            __lazy_synth_three_way_comparator<LessVoid, string, string>,
        >::new(transparent);
        loop {
            let comp_res = comp.call_2::<()>(__v, nd.__get_value());
            if comp_res.__less_2() {
                if nd.__left.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__left.p());
                }
                node_ptr = nd.__left.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<__value_type<string, T>, pair<string, T>>>(nd.__left);
            } else if comp_res.__greater_2() {
                if nd.__right.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__right.p());
                }
                node_ptr = nd.__right.p();
                nd =
                    __static_fancy_pointer_cast::<_, __tree_node<__value_type<string, T>, pair<string, T>>>(nd.__right);
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __find_equal_mut_string(
        &self,
        __v: Ptr<string>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        let mut nd = self.__root::<__tree_node<__value_type<string, T>, pair<string, T>>>();
        if nd.is_null() {
            let end = self.__end_node_mut();
            return pair::with_u1(end, end.__left.p());
        }
        let mut node_ptr = self.__root_ptr();
        let transparent = self.value_comp_mut();
        let comp = LazySynthThreeWayComparatorMapValueCompare::<
            __map_value_compare<string, pair<string, T>, LessVoid>,
            string,
            pair<string, T>,
            __lazy_synth_three_way_comparator<LessVoid, string, string>,
        >::new(transparent);
        loop {
            let comp_res = comp.call_3::<_, ()>(__v, nd.__get_value());
            if comp_res.__less_2() {
                if nd.__left.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__left.p());
                }
                node_ptr = nd.__left.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<__value_type<string, T>, pair<string, T>>>(nd.__left);
            } else if comp_res.__greater_2() {
                if nd.__right.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__right.p());
                }
                node_ptr = nd.__right.p();
                nd =
                    __static_fancy_pointer_cast::<_, __tree_node<__value_type<string, T>, pair<string, T>>>(nd.__right);
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __find_equal_mut_string_view(
        &self,
        __v: Ptr<string_view>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        let mut nd = self.__root::<__tree_node<__value_type<string, T>, pair<string, T>>>();
        if nd.is_null() {
            let end = self.__end_node_mut();
            return pair::with_u1(end, end.__left.p());
        }
        let mut node_ptr = self.__root_ptr();
        let transparent = self.value_comp_mut();
        let comp = LazySynthThreeWayComparatorMapValueCompare::<
            __map_value_compare<string, pair<string, T>, LessVoid>,
            string_view,
            pair<string, T>,
            __lazy_synth_three_way_comparator<LessVoid, string_view, string>,
        >::new(transparent);
        loop {
            let comp_res = comp.call_3::<_, ()>(*__v, nd.__get_value());
            if comp_res.__less_2() {
                if nd.__left.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__left.p());
                }
                node_ptr = nd.__left.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<__value_type<string, T>, pair<string, T>>>(nd.__left);
            } else if comp_res.__greater_2() {
                if nd.__right.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__right.p());
                }
                node_ptr = nd.__right.p();
                nd =
                    __static_fancy_pointer_cast::<_, __tree_node<__value_type<string, T>, pair<string, T>>>(nd.__right);
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }
}

#[cfg(feature = "v8")]
impl<_Key: Copy, T: Copy>
    __tree_2<
        __value_type<_Key, T>,
        __map_value_compare<_Key, pair<_Key, T>, less<_Key>>,
        ZoneAllocator<pair<_Key, T>>,
        ZoneAllocator<__tree_node<__value_type<_Key, T>, pair<_Key, T>>>,
    >
{
    pub unsafe fn __find_equal_mut(&self, __v: Ptr<_Key>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>>
    where
        __lazy_compare_result<LessVoid, _Key>: Less_2 + Greater_2,
    {
        let mut nd = self.__root::<__tree_node<__value_type<_Key, T>, pair<_Key, T>>>();
        if nd.is_null() {
            let end = self.__end_node_mut();
            return pair::with_u1(end, end.__left.p());
        }
        let mut node_ptr = self.__root_ptr();
        let transparent = __as_transparent(*self.value_comp_mut());
        let comp = LazySynthThreeWayComparatorMapValueCompare::<
            __map_value_compare<_Key, pair<_Key, T>, LessVoid>,
            _Key,
            pair<_Key, T>,
            __lazy_synth_three_way_comparator_2<LessVoid, _Key>,
        >::new(transparent.p());
        loop {
            let comp_res = comp.call(__v, nd.__get_value());
            if <__lazy_compare_result<LessVoid, _Key> as Less_2>::__less(&comp_res) {
                if nd.__left.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__left.p());
                }
                node_ptr = nd.__left.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<__value_type<_Key, T>, pair<_Key, T>>>(nd.__left);
            } else if <__lazy_compare_result<LessVoid, _Key> as Greater_2>::__greater(&comp_res) {
                if nd.__right.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__right.p());
                }
                node_ptr = nd.__right.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<__value_type<_Key, T>, pair<_Key, T>>>(nd.__right);
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __find_equal_mut_5(&self, __v: Ptr<_Key>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>>
    where
        __default_three_way_comparator<_Key>: utility::Call<_Key, _Key, ()>,
    {
        let mut nd = self.__root::<__tree_node<__value_type<_Key, T>, pair<_Key, T>>>();
        if nd.is_null() {
            let end = self.__end_node_mut();
            return pair::with_u1(end, end.__left.p());
        }
        let mut node_ptr = self.__root_ptr();
        let transparent = __as_transparent(*self.value_comp_mut());
        let comp = LazySynthThreeWayComparatorMapValueCompare::<
            __map_value_compare<_Key, pair<_Key, T>, LessVoid>,
            _Key,
            pair<_Key, T>,
            __lazy_synth_three_way_comparator<LessVoid, _Key, _Key>,
        >::new(transparent.p());
        loop {
            let comp_res = comp.call_2(*__v, *nd.__get_value());
            if comp_res.__less_2() {
                if nd.__left.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__left.p());
                }
                node_ptr = nd.__left.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<__value_type<_Key, T>, pair<_Key, T>>>(nd.__left);
            } else if comp_res.__greater_2() {
                if nd.__right.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__right.p());
                }
                node_ptr = nd.__right.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<__value_type<_Key, T>, pair<_Key, T>>>(nd.__right);
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __find_equal_mut_4<U: Copy>(
        &self,
        __v: Ptr<_Key>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>>
    where
        U: utility::Call<_Key, _Key, ()>,
    {
        let mut nd = self.__root::<__tree_node<__value_type<_Key, T>, pair<_Key, T>>>();
        if nd.is_null() {
            let end = self.__end_node_mut();
            return pair::with_u1(end, end.__left.p());
        }
        let mut node_ptr = self.__root_ptr();
        let transparent = __as_transparent(*self.value_comp_mut());
        let comp = LazySynthThreeWayComparatorMapValueCompare::<
            __map_value_compare<_Key, pair<_Key, T>, LessVoid>,
            _Key,
            pair<_Key, T>,
            __lazy_synth_three_way_comparator<LessVoid, _Key, _Key>,
        >::new(transparent.p());
        loop {
            let comp_res = comp.call::<U>(*__v, nd.__get_value());
            if comp_res.__less_2() {
                if nd.__left.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__left.p());
                }
                node_ptr = nd.__left.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<__value_type<_Key, T>, pair<_Key, T>>>(nd.__left);
            } else if comp_res.__greater_2() {
                if nd.__right.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__right.p());
                }
                node_ptr = nd.__right.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<__value_type<_Key, T>, pair<_Key, T>>>(nd.__right);
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __find_equal_mut_6(&self, __v: Ptr<_Key>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>>
    where
        __default_three_way_comparator_2<_Key, _Key>: utility::Call<Ptr<_Key>, Ptr<_Key>, ()>,
    {
        let mut nd = self.__root::<__tree_node<__value_type<_Key, T>, pair<_Key, T>>>();
        if nd.is_null() {
            let end = self.__end_node_mut();
            return pair::with_u1(end, end.__left.p());
        }
        let mut node_ptr = self.__root_ptr();
        let transparent = __as_transparent(*self.value_comp_mut());
        let comp = LazySynthThreeWayComparatorMapValueCompare::<
            __map_value_compare<_Key, pair<_Key, T>, LessVoid>,
            _Key,
            pair<_Key, T>,
            __lazy_synth_three_way_comparator<LessVoid, _Key, _Key>,
        >::new(transparent.p());
        loop {
            let comp_res = comp.call_3::<Ptr<_Key>, ()>(__v, nd.__get_value());
            if comp_res.__less_2() {
                if nd.__left.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__left.p());
                }
                node_ptr = nd.__left.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<__value_type<_Key, T>, pair<_Key, T>>>(nd.__left);
            } else if comp_res.__greater_2() {
                if nd.__right.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__right.p());
                }
                node_ptr = nd.__right.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<__value_type<_Key, T>, pair<_Key, T>>>(nd.__right);
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }
}

#[cfg(feature = "v8")]
impl<_Key: Copy, T: Copy, U: Copy>
    __tree_2<
        __value_type<_Key, T>,
        __map_value_compare<_Key, pair<_Key, T>, U>,
        ZoneAllocator<pair<_Key, T>>,
        ZoneAllocator<__tree_node<__value_type<_Key, T>, pair<_Key, T>>>,
    >
{
    pub unsafe fn __find_equal_mut_2(&self, __v: Ptr<_Key>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>>
    where
        __lazy_compare_result<U, _Key>: Less + Greater,
    {
        let mut nd = self.__root::<__tree_node<__value_type<_Key, T>, pair<_Key, T>>>();
        if nd.is_null() {
            let end = self.__end_node_mut();
            return pair::with_u1(end, end.__left.p());
        }
        let mut node_ptr = self.__root_ptr();
        let transparent = self.value_comp_mut();
        let comp = LazySynthThreeWayComparatorMapValueCompare::<
            __map_value_compare<_Key, pair<_Key, T>, U>,
            _Key,
            pair<_Key, T>,
            __lazy_synth_three_way_comparator_2<U, _Key>,
        >::new(transparent);
        loop {
            let comp_res = comp.call(__v, nd.__get_value());
            if <__lazy_compare_result<U, _Key> as Less>::__less(&comp_res) {
                if nd.__left.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__left.p());
                }
                node_ptr = nd.__left.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<__value_type<_Key, T>, pair<_Key, T>>>(nd.__left);
            } else if <__lazy_compare_result<U, _Key> as Greater>::__greater(&comp_res) {
                if nd.__right.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__right.p());
                }
                node_ptr = nd.__right.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<__value_type<_Key, T>, pair<_Key, T>>>(nd.__right);
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }
}

#[cfg(feature = "v8")]
impl<_Key: Copy, T: Copy>
    __tree_2<
        __value_type<_Key, T>,
        __map_value_compare<_Key, pair<_Key, T>, less<_Key>>,
        ZoneAllocator<pair<_Key, T>>,
        ZoneAllocator<__tree_node_2<__value_type<_Key, T>, pair<_Key, T>>>,
    >
{
    pub unsafe fn __find_equal_mut(&self, __v: Ptr<_Key>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>>
    where
        __default_three_way_comparator<_Key>: utility::Call<_Key, _Key, ()>,
    {
        let mut nd = self.__root::<__tree_node_2<__value_type<_Key, T>, pair<_Key, T>>>();
        if nd.is_null() {
            let end = self.__end_node_mut();
            return pair::with_u1(end, end.__left.p());
        }
        let mut node_ptr = self.__root_ptr();
        let transparent = __as_transparent(*self.value_comp_mut());
        let comp = LazySynthThreeWayComparatorMapValueCompare::<
            __map_value_compare<_Key, pair<_Key, T>, LessVoid>,
            _Key,
            pair<_Key, T>,
            __lazy_synth_three_way_comparator<LessVoid, _Key, _Key>,
        >::new(transparent.p());
        loop {
            let comp_res = comp.call_2(*__v, *nd.__get_value());
            if comp_res.__less_2() {
                if nd.__left.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__left.p());
                }
                node_ptr = nd.__left.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node_2<__value_type<_Key, T>, pair<_Key, T>>>(nd.__left);
            } else if comp_res.__greater_2() {
                if nd.__right.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__right.p());
                }
                node_ptr = nd.__right.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node_2<__value_type<_Key, T>, pair<_Key, T>>>(nd.__right);
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }
}

impl<_Key: Copy, T: Copy, _Allocator: Copy>
    __tree<__value_type<_Key, T>, __map_value_compare<_Key, pair<_Key, T>, less<_Key>>, _Allocator>
{
    pub unsafe fn __find_equal_mut_5(&self, __v: Ptr<_Key>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>>
    where
        __default_three_way_comparator<_Key>: utility::Call<_Key, _Key, ()>,
    {
        let mut nd = self.__root::<__tree_node<__value_type<_Key, T>, pair<_Key, T>>>();
        if nd.is_null() {
            let end = self.__end_node_mut();
            return pair::with_u1(end, end.__left.p());
        }
        let mut node_ptr = self.__root_ptr();
        let transparent = __as_transparent(*self.value_comp_mut());
        let comp = LazySynthThreeWayComparatorMapValueCompare::<
            __map_value_compare<_Key, pair<_Key, T>, LessVoid>,
            _Key,
            pair<_Key, T>,
            __lazy_synth_three_way_comparator<LessVoid, _Key, _Key>,
        >::new(transparent.p());
        loop {
            let comp_res = comp.call_2(*__v, *nd.__get_value());
            if comp_res.__less_2() {
                if nd.__left.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__left.p());
                }
                node_ptr = nd.__left.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<__value_type<_Key, T>, pair<_Key, T>>>(nd.__left);
            } else if comp_res.__greater_2() {
                if nd.__right.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__right.p());
                }
                node_ptr = nd.__right.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<__value_type<_Key, T>, pair<_Key, T>>>(nd.__right);
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }
}

impl<_Key: Copy, T: Copy, U: Copy>
    __tree<__value_type<_Key, T>, __map_value_compare<_Key, pair<_Key, T>, U>, allocator<pair<_Key, T>>>
{
    pub unsafe fn __find_equal_mut_10(&self, __v: Ptr<_Key>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>>
    where
        __lazy_compare_result<U, _Key>: Less + Greater,
    {
        let mut nd = self.__root::<__tree_node<__value_type<_Key, T>, pair<_Key, T>>>();
        if nd.is_null() {
            let end = self.__end_node_mut();
            return pair::with_u1(end, end.__left.p());
        }
        let mut node_ptr = self.__root_ptr();
        let transparent = self.value_comp_mut();
        let comp = LazySynthThreeWayComparatorMapValueCompare::<
            __map_value_compare<_Key, pair<_Key, T>, U>,
            _Key,
            pair<_Key, T>,
            __lazy_synth_three_way_comparator_2<U, _Key>,
        >::new(transparent);
        loop {
            let comp_res = comp.call(__v, nd.__get_value());
            if <__lazy_compare_result<U, _Key> as Less>::__less(&comp_res) {
                if nd.__left.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__left.p());
                }
                node_ptr = nd.__left.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<__value_type<_Key, T>, pair<_Key, T>>>(nd.__left);
            } else if <__lazy_compare_result<U, _Key> as Greater>::__greater(&comp_res) {
                if nd.__right.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__right.p());
                }
                node_ptr = nd.__right.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node<__value_type<_Key, T>, pair<_Key, T>>>(nd.__right);
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy> __tree_2<_Tp, less<_Tp>, ZoneAllocator<_Tp>, ZoneAllocator<__tree_node_2<_Tp>>> {
    pub unsafe fn __find_equal_mut(&self, __v: Ptr<_Tp>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>>
    where
        LessVoid: utility::CallWithValue<_Tp, Ptr<_Tp>>,
    {
        let mut nd = self.__root::<__tree_node_2<_Tp>>();
        if nd.is_null() {
            let end = self.__end_node_mut();
            return pair::with_u1(end, end.__left.p());
        }
        let mut node_ptr = self.__root_ptr();
        let transparent = __as_transparent_less(*self.value_comp_mut());
        let comp = __lazy_synth_three_way_comparator_2::<LessVoid, _Tp>::new(transparent.p());
        loop {
            let comp_res = comp.call(__v, nd.__get_value());
            if comp_res.__less() {
                if nd.__left.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__left.p());
                }
                node_ptr = nd.__left.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node_2<_Tp>>(nd.__left);
            } else if comp_res.__greater() {
                if nd.__right.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), nd.__right.p());
                }
                node_ptr = nd.__right.p();
                nd = __static_fancy_pointer_cast::<_, __tree_node_2<_Tp>>(nd.__right);
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }
}

pub trait Less_4: Sized {
    unsafe fn __less(&self) -> bool;
}

pub trait Less_2: Sized {
    unsafe fn __less(&self) -> bool;
}

pub trait Less_3: Sized {
    unsafe fn __less(&self) -> bool;
}

pub trait Greater_4: Sized {
    unsafe fn __greater(&self) -> bool;
}

pub trait Greater_2: Sized {
    unsafe fn __greater(&self) -> bool;
}

pub trait Greater_3: Sized {
    unsafe fn __greater(&self) -> bool;
}

pub trait Call<T, U>: Sized {
    unsafe fn call(&self, __lhs: Ptr<pair<T, U>>, __rhs: Ptr<pair<T, U>>) -> __eager_compare_result;
}

pub trait CallString<T, U, V, W>: Sized {
    unsafe fn call(&self, __lhs: T, __rhs: Ptr<pair<U, V>>) -> __eager_compare_result;
}

pub trait CallString_2<_LHS, T>: Sized {
    unsafe fn call(&self, __lhs: Ptr<_LHS>, __rhs: Ptr<pair<string, T>>) -> __eager_compare_result;
}

impl FindEqual<u16> for TreeU16 {
    #[inline(always)]
    unsafe fn __find_equal(&self, __v: Ptr<u16>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        TreeU16::__find_equal_mut_3(self, __v)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(TreeF32 as FindEqual<f32>: __find_equal(&self, __v: Ptr<f32>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_3);
#[cfg(feature = "v8")]
rt::forward!(TreeI32I32Allocator as FindEqual<i32>: __find_equal(&self, __v: Ptr<i32>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_3);
#[cfg(feature = "unittests")]
rt::forward!(TreeI16 as FindEqual<i16>: __find_equal(&self, __v: Ptr<i16>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_3);
#[cfg(feature = "unittests")]
rt::forward!(TreeI8 as FindEqual<i8>: __find_equal(&self, __v: Ptr<i8>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_3);
#[cfg(feature = "unittests")]
rt::forward!(TreeU8 as FindEqual<u8>: __find_equal(&self, __v: Ptr<u8>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_3);
#[cfg(feature = "v8")]
rt::forward!(TreeU32U32Allocator as FindEqual<u32>: __find_equal(&self, __v: Ptr<u32>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_3);
#[cfg(feature = "unittests")]
rt::forward!(TreeCopyAssignable as FindEqual<Ptr<CopyAssignable>>: __find_equal(&self, __v: Ptr<Ptr<CopyAssignable>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut);
#[cfg(feature = "v8")]
rt::forward!(TreeMemoryChunk as FindEqual<Ptr<MemoryChunk>>: __find_equal(&self, __v: Ptr<Ptr<MemoryChunk>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut);
#[cfg(feature = "unittests")]
rt::forward!(TreeMoveAssignable as FindEqual<Ptr<MoveAssignable>>: __find_equal(&self, __v: Ptr<Ptr<MoveAssignable>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut);
#[cfg(feature = "unittests")]
rt::forward!(TreeNotAssignable as FindEqual<Ptr<NotAssignable>>: __find_equal(&self, __v: Ptr<Ptr<NotAssignable>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut);
#[cfg(feature = "unittests")]
rt::forward!(TreeBasePage as FindEqual<Ptr<BasePage>>: __find_equal(&self, __v: Ptr<Ptr<BasePage>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut);
#[cfg(feature = "v8")]
rt::forward!(TreeHeapObjectHeader as FindEqual<Ptr<HeapObjectHeader>>: __find_equal(&self, __v: Ptr<Ptr<HeapObjectHeader>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut);
#[cfg(feature = "testing")]
rt::forward!(TreeUntypedFunctionMockerBase as FindEqual<Ptr<UntypedFunctionMockerBase>>: __find_equal(&self, __v: Ptr<Ptr<UntypedFunctionMockerBase>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut);
#[cfg(feature = "unittests")]
rt::forward!(TreeNormalPage as FindEqual<Ptr<NormalPage>>: __find_equal(&self, __v: Ptr<Ptr<NormalPage>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut);
#[cfg(feature = "v8")]
rt::forward!(TreeAccessorPair as FindEqual<Tagged<AccessorPair>>: __find_equal(&self, __v: Ptr<Tagged<AccessorPair>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut);
#[cfg(feature = "unittests")]
rt::forward!(TreeSmi as FindEqual<TaggedSmi>: __find_equal(&self, __v: Ptr<TaggedSmi>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut);
#[cfg(feature = "v8")]
rt::forward!(TreeVariable as FindEqual<Ptr<variables::Variable>>: __find_equal(&self, __v: Ptr<Ptr<variables::Variable>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut);
#[cfg(feature = "v8")]
rt::forward!(TreeNodeNodeAllocator as FindEqual<Ptr<Node>>: __find_equal(&self, __v: Ptr<Ptr<Node>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut);
#[cfg(feature = "v8")]
rt::forward!(TreeBasicBlockBasicBlock as FindEqual<Ptr<maglev_basic_block::BasicBlock>>: __find_equal(&self, __v: Ptr<Ptr<maglev_basic_block::BasicBlock>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut);
#[cfg(feature = "unittests")]
rt::forward!(TreeNodeNodeAllocator_2 as FindEqual<Ptr<regexp_nodes::Node>>: __find_equal(&self, __v: Ptr<Ptr<regexp_nodes::Node>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut);
#[cfg(feature = "v8")]
rt::forward!(TreeString16 as FindEqual<String16>: __find_equal(&self, __v: Ptr<String16>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut);
rt::forward!(TreeVoid as FindEqual<Ptr<rt::c_void>>: __find_equal(&self, __v: Ptr<Ptr<rt::c_void>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut);
#[cfg(feature = "v8")]
rt::forward!(TreeAstModuleRequest as FindEqualAstRawString<Ptr<AstModuleRequest>>: __find_equal(&self, __v: Ptr<Ptr<AstModuleRequest>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_3);
#[cfg(feature = "v8")]
rt::forward!(TreeBlock as FindEqualAstRawString<Ptr<Block>>: __find_equal(&self, __v: Ptr<Ptr<Block>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_3);
#[cfg(feature = "v8")]
rt::forward!(TreeSourceTextModule as FindEqualAstRawString<Handle_2<SourceTextModule>>: __find_equal(&self, __v: Ptr<Handle_2<SourceTextModule>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_3);
#[cfg(feature = "v8")]
rt::forward!(TreeCodeAssemblerVariableImpl as FindEqualAstRawString<Ptr<CodeAssemblerVariableImpl>>: __find_equal(&self, __v: Ptr<Ptr<CodeAssemblerVariableImpl>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_3);
#[cfg(feature = "v8")]
rt::forward!(TreeInstructionOperand_2 as FindEqualAstRawString<InstructionOperand>: __find_equal(&self, __v: Ptr<InstructionOperand>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_3);
#[cfg(feature = "v8")]
rt::forward!(TreeJSInliningHeuristicCandidate as FindEqualAstRawString<JSInliningHeuristicCandidate>: __find_equal(&self, __v: Ptr<JSInliningHeuristicCandidate>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_3);
#[cfg(feature = "v8")]
rt::forward!(TreeStoreOp as FindEqualAstRawString<StoreLoadInfo<StoreOp>>: __find_equal(&self, __v: Ptr<StoreLoadInfo<StoreOp>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_3);
#[cfg(feature = "torque_base")]
rt::forward!(TreeItem as FindEqual<Ptr<Item>>: __find_equal(&self, __v: Ptr<Ptr<Item>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_6);
#[cfg(feature = "torque_base")]
rt::forward!(TreeCppInclude as FindEqual<CppInclude>: __find_equal(&self, __v: Ptr<CppInclude>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_6);
#[cfg(feature = "torque_base")]
rt::forward!(__tree<Ptr<Type>, TypeLess, allocator<Ptr<Type>>> as FindEqual<Ptr<Type>>: __find_equal(&self, __v: Ptr<Ptr<Type>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut);
#[cfg(feature = "v8")]
rt::forward!(__tree<WeakCallbackItem, OldToNewRememberedSetStruct, allocator<WeakCallbackItem>> as FindEqual<WeakCallbackItem>: __find_equal(&self, __v: Ptr<WeakCallbackItem>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_2);
#[cfg(feature = "unittests")]
rt::forward!(__tree<string, LengthThenLex, allocator<string>> as FindEqual<string>: __find_equal(&self, __v: Ptr<string>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_2);
#[cfg(feature = "testing")]
rt::forward!(__tree<Expectation, ExpectationLess, allocator<Expectation>> as FindEqual<Expectation>: __find_equal(&self, __v: Ptr<Expectation>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_2);
#[cfg(feature = "v8")]
rt::forward!(__tree<AddressRegion, StartAddressLess, allocator<AddressRegion>> as FindEqual<AddressRegion>: __find_equal(&self, __v: Ptr<AddressRegion>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_2);

impl<T: Copy> FindEqual<Ptr<RegionAllocatorRegion>>
    for __tree<Ptr<RegionAllocatorRegion>, T, allocator<Ptr<RegionAllocatorRegion>>>
where
    __lazy_compare_result<T, Ptr<RegionAllocatorRegion>>: Less + Greater,
{
    #[inline(always)]
    unsafe fn __find_equal(
        &self,
        __v: Ptr<Ptr<RegionAllocatorRegion>>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        __tree::<Ptr<RegionAllocatorRegion>, T, allocator<Ptr<RegionAllocatorRegion>>>::__find_equal_mut_2(self, __v)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(__tree<PositionTableEntry, PositionTableEntryComparer, allocator<PositionTableEntry>> as FindEqual<PositionTableEntry>: __find_equal(&self, __v: Ptr<PositionTableEntry>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_2);
#[cfg(feature = "unittests")]
rt::forward!(__tree<InstructionOperand, CompareOperandModuloType, allocator<InstructionOperand>> as FindEqual<InstructionOperand>: __find_equal(&self, __v: Ptr<InstructionOperand>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_2);
#[cfg(feature = "unittests")]
rt::forward!(TreeF64F64 as FindEqual<f64>: __find_equal(&self, __v: Ptr<f64>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_4::<__default_three_way_comparator<f64>>);
#[cfg(feature = "unittests")]
rt::forward!(TreeI64 as FindEqual<i64>: __find_equal(&self, __v: Ptr<i64>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_4::<__default_three_way_comparator<i64>>);
#[cfg(feature = "unittests")]
rt::forward!(TreeIsize as FindEqual<isize>: __find_equal(&self, __v: Ptr<isize>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_4::<__default_three_way_comparator<isize>>);

impl<T: Copy> FindEqual<shared_ptr<T>> for __tree<shared_ptr<T>, less<shared_ptr<T>>, allocator<shared_ptr<T>>> {
    #[inline(always)]
    unsafe fn __find_equal(&self, __v: Ptr<shared_ptr<T>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        __tree::<shared_ptr<T>, less<shared_ptr<T>>, allocator<shared_ptr<T>>>::__find_equal_mut_4::<
            __default_three_way_comparator_2<shared_ptr<T>, shared_ptr<T>>,
        >(self, __v)
    }
}

rt::forward!(TreeI8CharTraitsStringView as FindEqual<string_view>: __find_equal(&self, __v: Ptr<string_view>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_4::<__default_three_way_comparator_2<string_view, string_view>>);
#[cfg(feature = "unittests")]
rt::forward!(TreeU64 as FindEqual<u64>: __find_equal(&self, __v: Ptr<u64>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_4::<__default_three_way_comparator<u64>>);

#[cfg(feature = "v8")]
impl<T: Copy> FindEqual<usize> for __tree<usize, less<usize>, T> {
    #[inline(always)]
    unsafe fn __find_equal(&self, __v: Ptr<usize>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        __tree::<usize, less<usize>, T>::__find_equal_mut_4::<__default_three_way_comparator<usize>>(self, __v)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> FindEqualAstRawString<i32> for __tree_2<i32, less<i32>, T, U> {
    #[inline(always)]
    unsafe fn __find_equal(&self, __v: Ptr<i32>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        __tree_2::<i32, less<i32>, T, U>::__find_equal_mut_2(self, __v)
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeU32U32ZoneAllocator as FindEqualAstRawString<u32>: __find_equal(&self, __v: Ptr<u32>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_2);
#[cfg(feature = "unittests")]
rt::forward!(TreeI32 as FindEqual<i32>: __find_equal(&self, __v: Ptr<i32>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_11);
#[cfg(feature = "unittests")]
rt::forward!(__tree<RuneRange, RuneRangeLess, allocator<RuneRange>> as FindEqual<RuneRange>: __find_equal(&self, __v: Ptr<RuneRange>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_11);
#[cfg(feature = "benchmarks")]
rt::forward!(TreeObjectTemplate as FindEqual<Ptr<WrapperTypeInfo>>: __find_equal(&self, __v: Ptr<Ptr<WrapperTypeInfo>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_3);
#[cfg(feature = "v8")]
rt::forward!(TreePageMemoryRegion as FindEqual<Ptr<u8>>: __find_equal(&self, __v: Ptr<Ptr<u8>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_3);
rt::forward!(TreeU8Ptr as FindEqual<Ptr<Ptr<rt::c_void>>>: __find_equal(&self, __v: Ptr<Ptr<Ptr<rt::c_void>>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_3);

impl<T: Copy> FindEqual<Ptr<rt::c_void>>
    for __tree<
        __value_type<Ptr<rt::c_void>, T>,
        __map_value_compare<Ptr<rt::c_void>, pair<Ptr<rt::c_void>, T>, less<Ptr<rt::c_void>>>,
        allocator<pair<Ptr<rt::c_void>, T>>,
    >
{
    #[inline(always)]
    unsafe fn __find_equal(&self, __v: Ptr<Ptr<rt::c_void>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        __tree::<
            __value_type<Ptr<rt::c_void>, T>,
            __map_value_compare<Ptr<rt::c_void>, pair<Ptr<rt::c_void>, T>, less<Ptr<rt::c_void>>>,
            allocator<pair<Ptr<rt::c_void>, T>>,
        >::__find_equal_mut_3(self, __v)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> FindEqual<Ptr<Isolate>>
    for __tree<
        __value_type<Ptr<Isolate>, T>,
        __map_value_compare<Ptr<Isolate>, pair<Ptr<Isolate>, T>, less<Ptr<Isolate>>>,
        allocator<pair<Ptr<Isolate>, T>>,
    >
{
    #[inline(always)]
    unsafe fn __find_equal(&self, __v: Ptr<Ptr<Isolate>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        __tree::<
            __value_type<Ptr<Isolate>, T>,
            __map_value_compare<Ptr<Isolate>, pair<Ptr<Isolate>, T>, less<Ptr<Isolate>>>,
            allocator<pair<Ptr<Isolate>, T>>,
        >::__find_equal_mut_3(self, __v)
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeHeadAndTailIsolate as FindEqual<Ptr<isolate::Isolate>>: __find_equal(&self, __v: Ptr<Ptr<isolate::Isolate>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_3);
#[cfg(feature = "v8")]
rt::forward!(TreeI32Vector as FindEqual<Ptr<Label>>: __find_equal(&self, __v: Ptr<Ptr<Label>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_3);

#[cfg(feature = "unittests")]
impl<T: Copy> FindEqual<MachineRepresentation>
    for __tree<
        __value_type<MachineRepresentation, vector<T, allocator<T>>>,
        __map_value_compare<
            MachineRepresentation,
            pair<MachineRepresentation, vector<T, allocator<T>>>,
            less<MachineRepresentation>,
        >,
        allocator<pair<MachineRepresentation, vector<T, allocator<T>>>>,
    >
{
    #[inline(always)]
    unsafe fn __find_equal(
        &self,
        __v: Ptr<MachineRepresentation>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        __tree::<
            __value_type<MachineRepresentation, vector<T, allocator<T>>>,
            __map_value_compare<
                MachineRepresentation,
                pair<MachineRepresentation, vector<T, allocator<T>>>,
                less<MachineRepresentation>,
            >,
            allocator<pair<MachineRepresentation, vector<T, allocator<T>>>>,
        >::__find_equal_mut_3(self, __v)
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeUsizeZone as FindEqual<Ptr<Zone>>: __find_equal(&self, __v: Ptr<Ptr<Zone>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_3);
#[cfg(feature = "v8")]
rt::forward!(TreeOpIndexMap as FindEqual<OpIndex>: __find_equal(&self, __v: Ptr<OpIndex>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_3);
#[cfg(feature = "v8")]
rt::forward!(TreeNativeModuleWeakPtr as FindEqual<NativeModuleCacheKey>: __find_equal(&self, __v: Ptr<NativeModuleCacheKey>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_3);
#[cfg(feature = "testing")]
rt::forward!(TreeI32Map as FindEqual<WasmOpcode>: __find_equal(&self, __v: Ptr<WasmOpcode>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_3);

#[cfg(feature = "v8")]
impl<T: Copy> FindEqual<String16>
    for __tree<
        __value_type<String16, T>,
        __map_value_compare<String16, pair<String16, T>, less<String16>>,
        allocator<pair<String16, T>>,
    >
{
    #[inline(always)]
    unsafe fn __find_equal(&self, __v: Ptr<String16>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        __tree::<
            __value_type<String16, T>,
            __map_value_compare<String16, pair<String16, T>, less<String16>>,
            allocator<pair<String16, T>>,
        >::__find_equal_mut_3(self, __v)
    }
}

#[cfg(feature = "benchmarks")]
rt::forward!(TreeObjectTemplate as FindEqual<pair<Ptr<WrapperTypeInfo>, Global<ObjectTemplate>>>: __find_equal(&self, __v: Ptr<pair<Ptr<WrapperTypeInfo>, Global<ObjectTemplate>>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair_2);
#[cfg(feature = "v8")]
rt::forward!(TreePageMemoryRegion as FindEqual<pair<Ptr<u8>, Ptr<PageMemoryRegion>>>: __find_equal(&self, __v: Ptr<pair<Ptr<u8>, Ptr<PageMemoryRegion>>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair_2);
rt::forward!(TreeU8Ptr as FindEqual<pair<Ptr<Ptr<rt::c_void>>, Ptr<u8>>>: __find_equal(&self, __v: Ptr<pair<Ptr<Ptr<rt::c_void>>, Ptr<u8>>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair_2);

impl<T: Copy> FindEqual<pair<Ptr<rt::c_void>, T>>
    for __tree<
        __value_type<Ptr<rt::c_void>, T>,
        __map_value_compare<Ptr<rt::c_void>, pair<Ptr<rt::c_void>, T>, less<Ptr<rt::c_void>>>,
        allocator<pair<Ptr<rt::c_void>, T>>,
    >
{
    #[inline(always)]
    unsafe fn __find_equal(
        &self,
        __v: Ptr<pair<Ptr<rt::c_void>, T>>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        __tree::<
            __value_type<Ptr<rt::c_void>, T>,
            __map_value_compare<Ptr<rt::c_void>, pair<Ptr<rt::c_void>, T>, less<Ptr<rt::c_void>>>,
            allocator<pair<Ptr<rt::c_void>, T>>,
        >::__find_equal_mut_pair_2(self, __v)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> FindEqual<pair<Ptr<Isolate>, T>>
    for __tree<
        __value_type<Ptr<Isolate>, T>,
        __map_value_compare<Ptr<Isolate>, pair<Ptr<Isolate>, T>, less<Ptr<Isolate>>>,
        allocator<pair<Ptr<Isolate>, T>>,
    >
{
    #[inline(always)]
    unsafe fn __find_equal(
        &self,
        __v: Ptr<pair<Ptr<Isolate>, T>>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        __tree::<
            __value_type<Ptr<Isolate>, T>,
            __map_value_compare<Ptr<Isolate>, pair<Ptr<Isolate>, T>, less<Ptr<Isolate>>>,
            allocator<pair<Ptr<Isolate>, T>>,
        >::__find_equal_mut_pair_2(self, __v)
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeHeadAndTailIsolate as FindEqual<pair<Ptr<isolate::Isolate>, HeadAndTail>>: __find_equal(&self, __v: Ptr<pair<Ptr<isolate::Isolate>, HeadAndTail>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair_2);
#[cfg(feature = "v8")]
rt::forward!(TreeI32Vector as FindEqual<PairLabelConst>: __find_equal(&self, __v: Ptr<PairLabelConst>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair_2);

#[cfg(feature = "unittests")]
impl<T: Copy> FindEqual<pair<MachineRepresentation, vector<T, allocator<T>>>>
    for __tree<
        __value_type<MachineRepresentation, vector<T, allocator<T>>>,
        __map_value_compare<
            MachineRepresentation,
            pair<MachineRepresentation, vector<T, allocator<T>>>,
            less<MachineRepresentation>,
        >,
        allocator<pair<MachineRepresentation, vector<T, allocator<T>>>>,
    >
{
    #[inline(always)]
    unsafe fn __find_equal(
        &self,
        __v: Ptr<pair<MachineRepresentation, vector<T, allocator<T>>>>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        __tree::<
            __value_type<MachineRepresentation, vector<T, allocator<T>>>,
            __map_value_compare<
                MachineRepresentation,
                pair<MachineRepresentation, vector<T, allocator<T>>>,
                less<MachineRepresentation>,
            >,
            allocator<pair<MachineRepresentation, vector<T, allocator<T>>>>,
        >::__find_equal_mut_pair_2(self, __v)
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeUsizeZone as FindEqual<pair<Ptr<Zone>, usize>>: __find_equal(&self, __v: Ptr<pair<Ptr<Zone>, usize>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair_2);
#[cfg(feature = "v8")]
rt::forward!(TreeOpIndexMap as FindEqual<PairOpIndexConst>: __find_equal(&self, __v: Ptr<PairOpIndexConst>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair_2);
#[cfg(feature = "v8")]
rt::forward!(TreeNativeModuleWeakPtr as FindEqual<PairNativeModuleCacheKeyConst>: __find_equal(&self, __v: Ptr<PairNativeModuleCacheKeyConst>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair_2);
#[cfg(feature = "testing")]
rt::forward!(TreeI32Map as FindEqual<pair<WasmOpcode, MapU32I32Allocator>>: __find_equal(&self, __v: Ptr<pair<WasmOpcode, MapU32I32Allocator>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair_2);

#[cfg(feature = "v8")]
impl<T: Copy> FindEqual<pair<String16, T>>
    for __tree<
        __value_type<String16, T>,
        __map_value_compare<String16, pair<String16, T>, less<String16>>,
        allocator<pair<String16, T>>,
    >
{
    #[inline(always)]
    unsafe fn __find_equal(
        &self,
        __v: Ptr<pair<String16, T>>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        __tree::<
            __value_type<String16, T>,
            __map_value_compare<String16, pair<String16, T>, less<String16>>,
            allocator<pair<String16, T>>,
        >::__find_equal_mut_pair_2(self, __v)
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(TreeSymbolFn as FindEqual<Option<unsafe fn(*mut Ptr<i8>) -> bool>>: __find_equal(&self, __v: Ptr<Option<unsafe fn(*mut Ptr<i8>) -> bool>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_8);
#[cfg(feature = "torque_base")]
rt::forward!(TreeStringBasicStringExternMacro as FindEqual<Ptr<ExternMacro>>: __find_equal(&self, __v: Ptr<Ptr<ExternMacro>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_8);
#[cfg(feature = "torque_base")]
rt::forward!(TreeStringBasicStringDefinitionLocation as FindEqual<DefinitionLocation>: __find_equal(&self, __v: Ptr<DefinitionLocation>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_8);

#[cfg(feature = "torque_base")]
impl<T: Copy> FindEqual<SourceId>
    for __tree<
        __value_type<SourceId, T>,
        __map_value_compare<SourceId, pair<SourceId, T>, less<SourceId>>,
        allocator<pair<SourceId, T>>,
    >
{
    #[inline(always)]
    unsafe fn __find_equal(&self, __v: Ptr<SourceId>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        __tree::<
            __value_type<SourceId, T>,
            __map_value_compare<SourceId, pair<SourceId, T>, less<SourceId>>,
            allocator<pair<SourceId, T>>,
        >::__find_equal_mut_8(self, __v)
    }
}

impl<T: Copy> FindEqual<pair<string, T>>
    for __tree<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, LessVoid>,
        allocator<pair<string, T>>,
    >
{
    #[inline(always)]
    unsafe fn __find_equal(&self, __v: Ptr<pair<string, T>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        __tree::<
            __value_type<string, T>,
            __map_value_compare<string, pair<string, T>, LessVoid>,
            allocator<pair<string, T>>,
        >::__find_equal_mut(self, __v)
    }
}

impl<T: Copy> FindEqual<string>
    for __tree<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, LessVoid>,
        allocator<pair<string, T>>,
    >
{
    #[inline(always)]
    unsafe fn __find_equal(&self, __v: Ptr<string>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        __tree::<
            __value_type<string, T>,
            __map_value_compare<string, pair<string, T>, LessVoid>,
            allocator<pair<string, T>>,
        >::__find_equal_mut_string(self, __v)
    }
}

impl<T: Copy> FindEqual<string_view>
    for __tree<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, LessVoid>,
        allocator<pair<string, T>>,
    >
{
    #[inline(always)]
    unsafe fn __find_equal(&self, __v: Ptr<string_view>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        __tree::<
            __value_type<string, T>,
            __map_value_compare<string, pair<string, T>, LessVoid>,
            allocator<pair<string, T>>,
        >::__find_equal_mut_string_view(self, __v)
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeSourceTextModuleDescriptorEntryAstRawString as FindEqualAstRawString<Ptr<AstRawString>>: __find_equal(&self, __v: Ptr<Ptr<AstRawString>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut);
#[cfg(feature = "v8")]
rt::forward!(TreeRootConstant as FindEqualAstRawString<RootIndex>: __find_equal(&self, __v: Ptr<RootIndex>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut);
#[cfg(feature = "v8")]
rt::forward!(TreeU32Smi as FindEqualAstRawString<TaggedSmi>: __find_equal(&self, __v: Ptr<TaggedSmi>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut);
#[cfg(feature = "v8")]
rt::forward!(TreeAstNodeSourceRanges as FindEqualAstRawString<Ptr<ZoneObject>>: __find_equal(&self, __v: Ptr<Ptr<ZoneObject>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut);

#[cfg(feature = "v8")]
impl<T: Copy> FindEqualAstRawString<MoveKey>
    for __tree_2<
        __value_type<MoveKey, T>,
        __map_value_compare<MoveKey, pair<MoveKey, T>, less<MoveKey>>,
        ZoneAllocator<pair<MoveKey, T>>,
        ZoneAllocator<__tree_node<__value_type<MoveKey, T>, pair<MoveKey, T>>>,
    >
{
    #[inline(always)]
    unsafe fn __find_equal(&self, __v: Ptr<MoveKey>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        __tree_2::<
            __value_type<MoveKey, T>,
            __map_value_compare<MoveKey, pair<MoveKey, T>, less<MoveKey>>,
            ZoneAllocator<pair<MoveKey, T>>,
            ZoneAllocator<__tree_node<__value_type<MoveKey, T>, pair<MoveKey, T>>>,
        >::__find_equal_mut(self, __v)
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeNodeBasicBlock_2 as FindEqualAstRawString<Ptr<BasicBlock>>: __find_equal(&self, __v: Ptr<Ptr<BasicBlock>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut);

#[cfg(feature = "v8")]
impl<T: Copy> FindEqualAstRawString<HeapObjectRef>
    for __tree_2<
        __value_type<HeapObjectRef, Ptr<T>>,
        __map_value_compare<HeapObjectRef, pair<HeapObjectRef, Ptr<T>>, less<HeapObjectRef>>,
        ZoneAllocator<pair<HeapObjectRef, Ptr<T>>>,
        ZoneAllocator<__tree_node<__value_type<HeapObjectRef, Ptr<T>>, pair<HeapObjectRef, Ptr<T>>>>,
    >
{
    #[inline(always)]
    unsafe fn __find_equal(&self, __v: Ptr<HeapObjectRef>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        __tree_2::<
            __value_type<HeapObjectRef, Ptr<T>>,
            __map_value_compare<HeapObjectRef, pair<HeapObjectRef, Ptr<T>>, less<HeapObjectRef>>,
            ZoneAllocator<pair<HeapObjectRef, Ptr<T>>>,
            ZoneAllocator<__tree_node<__value_type<HeapObjectRef, Ptr<T>>, pair<HeapObjectRef, Ptr<T>>>>,
        >::__find_equal_mut(self, __v)
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeUsePosition as FindEqualAstRawString<Ptr<InstructionOperand>>: __find_equal(&self, __v: Ptr<Ptr<InstructionOperand>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut);
#[cfg(feature = "v8")]
rt::forward!(TreeMapRefZoneVector as FindEqualAstRawString<MapRef>: __find_equal(&self, __v: Ptr<MapRef>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut);

#[cfg(feature = "v8")]
impl<T: Copy> FindEqualAstRawString<Ptr<Node>>
    for __tree_2<
        __value_type<Ptr<Node>, T>,
        __map_value_compare<Ptr<Node>, pair<Ptr<Node>, T>, less<Ptr<Node>>>,
        ZoneAllocator<pair<Ptr<Node>, T>>,
        ZoneAllocator<__tree_node<__value_type<Ptr<Node>, T>, pair<Ptr<Node>, T>>>,
    >
{
    #[inline(always)]
    unsafe fn __find_equal(&self, __v: Ptr<Ptr<Node>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        __tree_2::<
            __value_type<Ptr<Node>, T>,
            __map_value_compare<Ptr<Node>, pair<Ptr<Node>, T>, less<Ptr<Node>>>,
            ZoneAllocator<pair<Ptr<Node>, T>>,
            ZoneAllocator<__tree_node<__value_type<Ptr<Node>, T>, pair<Ptr<Node>, T>>>,
        >::__find_equal_mut(self, __v)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> FindEqualAstRawString<RpoNumber>
    for __tree_2<
        __value_type<RpoNumber, Ptr<T>>,
        __map_value_compare<RpoNumber, pair<RpoNumber, Ptr<T>>, less<RpoNumber>>,
        ZoneAllocator<pair<RpoNumber, Ptr<T>>>,
        ZoneAllocator<__tree_node<__value_type<RpoNumber, Ptr<T>>, pair<RpoNumber, Ptr<T>>>>,
    >
{
    #[inline(always)]
    unsafe fn __find_equal(&self, __v: Ptr<RpoNumber>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        __tree_2::<
            __value_type<RpoNumber, Ptr<T>>,
            __map_value_compare<RpoNumber, pair<RpoNumber, Ptr<T>>, less<RpoNumber>>,
            ZoneAllocator<pair<RpoNumber, Ptr<T>>>,
            ZoneAllocator<__tree_node<__value_type<RpoNumber, Ptr<T>>, pair<RpoNumber, Ptr<T>>>>,
        >::__find_equal_mut(self, __v)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> FindEqualAstRawString<Ptr<TopLevelLiveRange>>
    for __tree_2<
        __value_type<Ptr<TopLevelLiveRange>, T>,
        __map_value_compare<Ptr<TopLevelLiveRange>, pair<Ptr<TopLevelLiveRange>, T>, less<Ptr<TopLevelLiveRange>>>,
        ZoneAllocator<pair<Ptr<TopLevelLiveRange>, T>>,
        ZoneAllocator<__tree_node<__value_type<Ptr<TopLevelLiveRange>, T>, pair<Ptr<TopLevelLiveRange>, T>>>,
    >
{
    #[inline(always)]
    unsafe fn __find_equal(
        &self,
        __v: Ptr<Ptr<TopLevelLiveRange>>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        __tree_2::<
            __value_type<Ptr<TopLevelLiveRange>, T>,
            __map_value_compare<Ptr<TopLevelLiveRange>, pair<Ptr<TopLevelLiveRange>, T>, less<Ptr<TopLevelLiveRange>>>,
            ZoneAllocator<pair<Ptr<TopLevelLiveRange>, T>>,
            ZoneAllocator<__tree_node<__value_type<Ptr<TopLevelLiveRange>, T>, pair<Ptr<TopLevelLiveRange>, T>>>,
        >::__find_equal_mut(self, __v)
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeNodeVariable as FindEqualAstRawString<Variable>: __find_equal(&self, __v: Ptr<Variable>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut);
#[cfg(feature = "v8")]
rt::forward!(TreeUsizeOpIndex as FindEqualAstRawString<OpIndex>: __find_equal(&self, __v: Ptr<OpIndex>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut);
#[cfg(feature = "v8")]
rt::forward!(TreeInlinedAllocationSmallZoneVector as FindEqualAstRawString<Ptr<InlinedAllocation>>: __find_equal(&self, __v: Ptr<Ptr<InlinedAllocation>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut);

#[cfg(feature = "v8")]
impl<T: Copy> FindEqualAstRawString<Ptr<ValueNode>>
    for __tree_2<
        __value_type<Ptr<ValueNode>, T>,
        __map_value_compare<Ptr<ValueNode>, pair<Ptr<ValueNode>, T>, less<Ptr<ValueNode>>>,
        ZoneAllocator<pair<Ptr<ValueNode>, T>>,
        ZoneAllocator<__tree_node<__value_type<Ptr<ValueNode>, T>, pair<Ptr<ValueNode>, T>>>,
    >
{
    #[inline(always)]
    unsafe fn __find_equal(&self, __v: Ptr<Ptr<ValueNode>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        __tree_2::<
            __value_type<Ptr<ValueNode>, T>,
            __map_value_compare<Ptr<ValueNode>, pair<Ptr<ValueNode>, T>, less<Ptr<ValueNode>>>,
            ZoneAllocator<pair<Ptr<ValueNode>, T>>,
            ZoneAllocator<__tree_node<__value_type<Ptr<ValueNode>, T>, pair<Ptr<ValueNode>, T>>>,
        >::__find_equal_mut(self, __v)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> FindEqualAstRawString<pair<Ptr<T>, U>>
    for __tree_2<
        __value_type<Ptr<T>, U>,
        __map_value_compare<Ptr<T>, pair<Ptr<T>, U>, less<Ptr<T>>>,
        ZoneAllocator<pair<Ptr<T>, U>>,
        ZoneAllocator<__tree_node<__value_type<Ptr<T>, U>, pair<Ptr<T>, U>>>,
    >
{
    #[inline(always)]
    unsafe fn __find_equal(&self, __v: Ptr<pair<Ptr<T>, U>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        __tree_2::<
            __value_type<Ptr<T>, U>,
            __map_value_compare<Ptr<T>, pair<Ptr<T>, U>, less<Ptr<T>>>,
            ZoneAllocator<pair<Ptr<T>, U>>,
            ZoneAllocator<__tree_node<__value_type<Ptr<T>, U>, pair<Ptr<T>, U>>>,
        >::__find_equal_mut_pair(self, __v)
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeRootConstant as FindEqualAstRawString<pair<RootIndex, Ptr<RootConstant>>>: __find_equal(&self, __v: Ptr<pair<RootIndex, Ptr<RootConstant>>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair);
#[cfg(feature = "v8")]
rt::forward!(TreeU32Smi as FindEqualAstRawString<pair<TaggedSmi, u32>>: __find_equal(&self, __v: Ptr<pair<TaggedSmi, u32>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair);

#[cfg(feature = "v8")]
impl<T: Copy> FindEqualAstRawString<pair<MoveKey, T>>
    for __tree_2<
        __value_type<MoveKey, T>,
        __map_value_compare<MoveKey, pair<MoveKey, T>, less<MoveKey>>,
        ZoneAllocator<pair<MoveKey, T>>,
        ZoneAllocator<__tree_node<__value_type<MoveKey, T>, pair<MoveKey, T>>>,
    >
{
    #[inline(always)]
    unsafe fn __find_equal(
        &self,
        __v: Ptr<pair<MoveKey, T>>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        __tree_2::<
            __value_type<MoveKey, T>,
            __map_value_compare<MoveKey, pair<MoveKey, T>, less<MoveKey>>,
            ZoneAllocator<pair<MoveKey, T>>,
            ZoneAllocator<__tree_node<__value_type<MoveKey, T>, pair<MoveKey, T>>>,
        >::__find_equal_mut_pair(self, __v)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> FindEqualAstRawString<pair<HeapObjectRef, Ptr<T>>>
    for __tree_2<
        __value_type<HeapObjectRef, Ptr<T>>,
        __map_value_compare<HeapObjectRef, pair<HeapObjectRef, Ptr<T>>, less<HeapObjectRef>>,
        ZoneAllocator<pair<HeapObjectRef, Ptr<T>>>,
        ZoneAllocator<__tree_node<__value_type<HeapObjectRef, Ptr<T>>, pair<HeapObjectRef, Ptr<T>>>>,
    >
{
    #[inline(always)]
    unsafe fn __find_equal(
        &self,
        __v: Ptr<pair<HeapObjectRef, Ptr<T>>>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        __tree_2::<
            __value_type<HeapObjectRef, Ptr<T>>,
            __map_value_compare<HeapObjectRef, pair<HeapObjectRef, Ptr<T>>, less<HeapObjectRef>>,
            ZoneAllocator<pair<HeapObjectRef, Ptr<T>>>,
            ZoneAllocator<__tree_node<__value_type<HeapObjectRef, Ptr<T>>, pair<HeapObjectRef, Ptr<T>>>>,
        >::__find_equal_mut_pair(self, __v)
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeMapRefZoneVector as FindEqualAstRawString<pair<MapRef, ZoneVector<MapRef>>>: __find_equal(&self, __v: Ptr<pair<MapRef, ZoneVector<MapRef>>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair);

#[cfg(feature = "v8")]
impl<T: Copy> FindEqualAstRawString<pair<RpoNumber, Ptr<T>>>
    for __tree_2<
        __value_type<RpoNumber, Ptr<T>>,
        __map_value_compare<RpoNumber, pair<RpoNumber, Ptr<T>>, less<RpoNumber>>,
        ZoneAllocator<pair<RpoNumber, Ptr<T>>>,
        ZoneAllocator<__tree_node<__value_type<RpoNumber, Ptr<T>>, pair<RpoNumber, Ptr<T>>>>,
    >
{
    #[inline(always)]
    unsafe fn __find_equal(
        &self,
        __v: Ptr<pair<RpoNumber, Ptr<T>>>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        __tree_2::<
            __value_type<RpoNumber, Ptr<T>>,
            __map_value_compare<RpoNumber, pair<RpoNumber, Ptr<T>>, less<RpoNumber>>,
            ZoneAllocator<pair<RpoNumber, Ptr<T>>>,
            ZoneAllocator<__tree_node<__value_type<RpoNumber, Ptr<T>>, pair<RpoNumber, Ptr<T>>>>,
        >::__find_equal_mut_pair(self, __v)
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeNodeVariable as FindEqualAstRawString<pair<Variable, Ptr<Node>>>: __find_equal(&self, __v: Ptr<pair<Variable, Ptr<Node>>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair);
#[cfg(feature = "v8")]
rt::forward!(TreeUsizeOpIndex as FindEqualAstRawString<pair<OpIndex, usize>>: __find_equal(&self, __v: Ptr<pair<OpIndex, usize>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair);

#[cfg(feature = "v8")]
impl FindEqualAstRawString<Ptr<AstRawString>> for TreeSourceTextModuleDescriptorEntryAstRawStringComparer {
    #[inline(always)]
    unsafe fn __find_equal(
        &self,
        __v: Ptr<Ptr<AstRawString>>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        TreeSourceTextModuleDescriptorEntryAstRawStringComparer::__find_equal_mut_2(self, __v)
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeAstRawString as FindEqualAstRawString<Ptr<AstRawString>>: __find_equal(&self, __v: Ptr<Ptr<AstRawString>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_2);
#[cfg(feature = "v8")]
rt::forward!(TreeInstructionOperand as FindEqualAstRawString<pair<Ptr<ParallelMove>, InstructionOperand>>: __find_equal(&self, __v: Ptr<pair<Ptr<ParallelMove>, InstructionOperand>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_2);
#[cfg(feature = "v8")]
rt::forward!(TreeTree as FindEqualAstRawString<Vector<u32>>: __find_equal(&self, __v: Ptr<Vector<u32>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_2);

#[cfg(feature = "v8")]
impl<T: Copy> FindEqualAstRawString<InstructionOperand>
    for __tree_2<
        __value_type<InstructionOperand, T>,
        __map_value_compare<InstructionOperand, pair<InstructionOperand, T>, OperandAsKeyLess>,
        ZoneAllocator<pair<InstructionOperand, T>>,
        ZoneAllocator<__tree_node<__value_type<InstructionOperand, T>, pair<InstructionOperand, T>>>,
    >
{
    #[inline(always)]
    unsafe fn __find_equal(
        &self,
        __v: Ptr<InstructionOperand>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        __tree_2::<
            __value_type<InstructionOperand, T>,
            __map_value_compare<InstructionOperand, pair<InstructionOperand, T>, OperandAsKeyLess>,
            ZoneAllocator<pair<InstructionOperand, T>>,
            ZoneAllocator<__tree_node<__value_type<InstructionOperand, T>, pair<InstructionOperand, T>>>,
        >::__find_equal_mut_2(self, __v)
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeComputeStateFromManyPredecessorsVote as FindEqualAstRawString<Ptr<TopLevelLiveRange>>: __find_equal(&self, __v: Ptr<Ptr<TopLevelLiveRange>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_2);

#[cfg(feature = "v8")]
impl<T: Copy, const N: i32> FindEqualAstRawString<Ptr<Capture>>
    for __tree_2<
        __value_type<Ptr<Capture>, Ptr<ZoneList<i32>>>,
        __map_value_compare<Ptr<Capture>, pair<Ptr<Capture>, Ptr<ZoneList<i32>>>, CaptureNameLess<T, N>>,
        ZoneAllocator<pair<Ptr<Capture>, Ptr<ZoneList<i32>>>>,
        ZoneAllocator<TreeNodeI32ZoneList>,
    >
{
    #[inline(always)]
    unsafe fn __find_equal(&self, __v: Ptr<Ptr<Capture>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        __tree_2::<
            __value_type<Ptr<Capture>, Ptr<ZoneList<i32>>>,
            __map_value_compare<Ptr<Capture>, pair<Ptr<Capture>, Ptr<ZoneList<i32>>>, CaptureNameLess<T, N>>,
            ZoneAllocator<pair<Ptr<Capture>, Ptr<ZoneList<i32>>>>,
            ZoneAllocator<TreeNodeI32ZoneList>,
        >::__find_equal_mut_2(self, __v)
    }
}

#[cfg(feature = "v8")]
impl FindEqualAstRawString<pair<Ptr<AstRawString>, Ptr<SourceTextModuleDescriptorEntry>>>
    for TreeSourceTextModuleDescriptorEntryAstRawStringComparer
{
    #[inline(always)]
    unsafe fn __find_equal(
        &self,
        __v: Ptr<pair<Ptr<AstRawString>, Ptr<SourceTextModuleDescriptorEntry>>>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        TreeSourceTextModuleDescriptorEntryAstRawStringComparer::__find_equal_mut_pair_3(self, __v)
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeAstRawString as FindEqualAstRawString<pair<Ptr<AstRawString>, pair<Ptr<AstRawString>, ScannerLocation>>>: __find_equal(&self, __v: Ptr<pair<Ptr<AstRawString>, pair<Ptr<AstRawString>, ScannerLocation>>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair_3);
#[cfg(feature = "v8")]
rt::forward!(TreeInstructionOperand as FindEqualAstRawString<pair<pair<Ptr<ParallelMove>, InstructionOperand>, InstructionOperand>>: __find_equal(&self, __v: Ptr<pair<pair<Ptr<ParallelMove>, InstructionOperand>, InstructionOperand>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair_3);
#[cfg(feature = "v8")]
rt::forward!(TreeTree as FindEqualAstRawString<pair<Vector<u32>, Ptr<Tree>>>: __find_equal(&self, __v: Ptr<pair<Vector<u32>, Ptr<Tree>>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair_3);

#[cfg(feature = "v8")]
impl<T: Copy> FindEqualAstRawString<pair<InstructionOperand, T>>
    for __tree_2<
        __value_type<InstructionOperand, T>,
        __map_value_compare<InstructionOperand, pair<InstructionOperand, T>, OperandAsKeyLess>,
        ZoneAllocator<pair<InstructionOperand, T>>,
        ZoneAllocator<__tree_node<__value_type<InstructionOperand, T>, pair<InstructionOperand, T>>>,
    >
{
    #[inline(always)]
    unsafe fn __find_equal(
        &self,
        __v: Ptr<pair<InstructionOperand, T>>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        __tree_2::<
            __value_type<InstructionOperand, T>,
            __map_value_compare<InstructionOperand, pair<InstructionOperand, T>, OperandAsKeyLess>,
            ZoneAllocator<pair<InstructionOperand, T>>,
            ZoneAllocator<__tree_node<__value_type<InstructionOperand, T>, pair<InstructionOperand, T>>>,
        >::__find_equal_mut_pair_3(self, __v)
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeComputeStateFromManyPredecessorsVote as FindEqualAstRawString<pair<Ptr<TopLevelLiveRange>, ComputeStateFromManyPredecessorsVote>>: __find_equal(&self, __v: Ptr<pair<Ptr<TopLevelLiveRange>, ComputeStateFromManyPredecessorsVote>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair_3);

#[cfg(feature = "v8")]
impl<T: Copy, const N: i32> FindEqualAstRawString<pair<Ptr<Capture>, Ptr<ZoneList<i32>>>>
    for __tree_2<
        __value_type<Ptr<Capture>, Ptr<ZoneList<i32>>>,
        __map_value_compare<Ptr<Capture>, pair<Ptr<Capture>, Ptr<ZoneList<i32>>>, CaptureNameLess<T, N>>,
        ZoneAllocator<pair<Ptr<Capture>, Ptr<ZoneList<i32>>>>,
        ZoneAllocator<TreeNodeI32ZoneList>,
    >
{
    #[inline(always)]
    unsafe fn __find_equal(
        &self,
        __v: Ptr<pair<Ptr<Capture>, Ptr<ZoneList<i32>>>>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        __tree_2::<
            __value_type<Ptr<Capture>, Ptr<ZoneList<i32>>>,
            __map_value_compare<Ptr<Capture>, pair<Ptr<Capture>, Ptr<ZoneList<i32>>>, CaptureNameLess<T, N>>,
            ZoneAllocator<pair<Ptr<Capture>, Ptr<ZoneList<i32>>>>,
            ZoneAllocator<TreeNodeI32ZoneList>,
        >::__find_equal_mut_pair_3(self, __v)
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeU32F64 as FindEqualAstRawString<f64>: __find_equal(&self, __v: Ptr<f64>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_5);

#[cfg(feature = "v8")]
impl<T: Copy> FindEqualAstRawString<i32>
    for __tree_2<
        __value_type<i32, Ptr<T>>,
        __map_value_compare<i32, pair<i32, Ptr<T>>, less<i32>>,
        ZoneAllocator<pair<i32, Ptr<T>>>,
        ZoneAllocator<__tree_node<__value_type<i32, Ptr<T>>, pair<i32, Ptr<T>>>>,
    >
{
    #[inline(always)]
    unsafe fn __find_equal(&self, __v: Ptr<i32>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        __tree_2::<
            __value_type<i32, Ptr<T>>,
            __map_value_compare<i32, pair<i32, Ptr<T>>, less<i32>>,
            ZoneAllocator<pair<i32, Ptr<T>>>,
            ZoneAllocator<__tree_node<__value_type<i32, Ptr<T>>, pair<i32, Ptr<T>>>>,
        >::__find_equal_mut_5(self, __v)
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeIntPtrConstant as FindEqualAstRawString<isize>: __find_equal(&self, __v: Ptr<isize>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_5);

#[cfg(feature = "v8")]
impl<T: Copy> FindEqualAstRawString<u32>
    for __tree_2<
        __value_type<u32, Ptr<T>>,
        __map_value_compare<u32, pair<u32, Ptr<T>>, less<u32>>,
        ZoneAllocator<pair<u32, Ptr<T>>>,
        ZoneAllocator<__tree_node<__value_type<u32, Ptr<T>>, pair<u32, Ptr<T>>>>,
    >
{
    #[inline(always)]
    unsafe fn __find_equal(&self, __v: Ptr<u32>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        __tree_2::<
            __value_type<u32, Ptr<T>>,
            __map_value_compare<u32, pair<u32, Ptr<T>>, less<u32>>,
            ZoneAllocator<pair<u32, Ptr<T>>>,
            ZoneAllocator<__tree_node<__value_type<u32, Ptr<T>>, pair<u32, Ptr<T>>>>,
        >::__find_equal_mut_5(self, __v)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> FindEqualAstRawString<usize>
    for __tree_2<
        __value_type<usize, Ptr<T>>,
        __map_value_compare<usize, pair<usize, Ptr<T>>, less<usize>>,
        ZoneAllocator<pair<usize, Ptr<T>>>,
        ZoneAllocator<__tree_node<__value_type<usize, Ptr<T>>, pair<usize, Ptr<T>>>>,
    >
{
    #[inline(always)]
    unsafe fn __find_equal(&self, __v: Ptr<usize>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        __tree_2::<
            __value_type<usize, Ptr<T>>,
            __map_value_compare<usize, pair<usize, Ptr<T>>, less<usize>>,
            ZoneAllocator<pair<usize, Ptr<T>>>,
            ZoneAllocator<__tree_node<__value_type<usize, Ptr<T>>, pair<usize, Ptr<T>>>>,
        >::__find_equal_mut_5(self, __v)
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeU32F64 as FindEqualAstRawString<pair<f64, u32>>: __find_equal(&self, __v: Ptr<pair<f64, u32>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair_4);

#[cfg(feature = "v8")]
impl<T: Copy> FindEqualAstRawString<pair<i32, Ptr<T>>>
    for __tree_2<
        __value_type<i32, Ptr<T>>,
        __map_value_compare<i32, pair<i32, Ptr<T>>, less<i32>>,
        ZoneAllocator<pair<i32, Ptr<T>>>,
        ZoneAllocator<__tree_node<__value_type<i32, Ptr<T>>, pair<i32, Ptr<T>>>>,
    >
{
    #[inline(always)]
    unsafe fn __find_equal(
        &self,
        __v: Ptr<pair<i32, Ptr<T>>>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        __tree_2::<
            __value_type<i32, Ptr<T>>,
            __map_value_compare<i32, pair<i32, Ptr<T>>, less<i32>>,
            ZoneAllocator<pair<i32, Ptr<T>>>,
            ZoneAllocator<__tree_node<__value_type<i32, Ptr<T>>, pair<i32, Ptr<T>>>>,
        >::__find_equal_mut_pair_4(self, __v)
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeIntPtrConstant as FindEqualAstRawString<pair<isize, Ptr<IntPtrConstant>>>: __find_equal(&self, __v: Ptr<pair<isize, Ptr<IntPtrConstant>>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair_4);

#[cfg(feature = "v8")]
impl<T: Copy> FindEqualAstRawString<pair<u32, Ptr<T>>>
    for __tree_2<
        __value_type<u32, Ptr<T>>,
        __map_value_compare<u32, pair<u32, Ptr<T>>, less<u32>>,
        ZoneAllocator<pair<u32, Ptr<T>>>,
        ZoneAllocator<__tree_node<__value_type<u32, Ptr<T>>, pair<u32, Ptr<T>>>>,
    >
{
    #[inline(always)]
    unsafe fn __find_equal(
        &self,
        __v: Ptr<pair<u32, Ptr<T>>>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        __tree_2::<
            __value_type<u32, Ptr<T>>,
            __map_value_compare<u32, pair<u32, Ptr<T>>, less<u32>>,
            ZoneAllocator<pair<u32, Ptr<T>>>,
            ZoneAllocator<__tree_node<__value_type<u32, Ptr<T>>, pair<u32, Ptr<T>>>>,
        >::__find_equal_mut_pair_4(self, __v)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> FindEqualAstRawString<pair<usize, Ptr<T>>>
    for __tree_2<
        __value_type<usize, Ptr<T>>,
        __map_value_compare<usize, pair<usize, Ptr<T>>, less<usize>>,
        ZoneAllocator<pair<usize, Ptr<T>>>,
        ZoneAllocator<__tree_node<__value_type<usize, Ptr<T>>, pair<usize, Ptr<T>>>>,
    >
{
    #[inline(always)]
    unsafe fn __find_equal(
        &self,
        __v: Ptr<pair<usize, Ptr<T>>>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        __tree_2::<
            __value_type<usize, Ptr<T>>,
            __map_value_compare<usize, pair<usize, Ptr<T>>, less<usize>>,
            ZoneAllocator<pair<usize, Ptr<T>>>,
            ZoneAllocator<__tree_node<__value_type<usize, Ptr<T>>, pair<usize, Ptr<T>>>>,
        >::__find_equal_mut_pair_4(self, __v)
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeOsrScopeState as FindEqualAstRawString<i32>: __find_equal(&self, __v: Ptr<i32>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_4::<__default_three_way_comparator<i32>>);
#[cfg(feature = "v8")]
rt::forward!(TreeNodePersistentMapI32 as FindEqualAstRawString<i32>: __find_equal(&self, __v: Ptr<i32>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_4::<__default_three_way_comparator<i32>>);
#[cfg(feature = "v8")]
rt::forward!(TreeContextScopeInfo as FindEqualAstRawString<i32>: __find_equal(&self, __v: Ptr<i32>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_4::<__default_three_way_comparator<i32>>);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> FindEqualAstRawString<pair<T, usize>>
    for __tree_2<
        __value_type<pair<T, usize>, U>,
        __map_value_compare<pair<T, usize>, pair<pair<T, usize>, U>, less<pair<T, usize>>>,
        ZoneAllocator<pair<pair<T, usize>, U>>,
        ZoneAllocator<__tree_node<__value_type<pair<T, usize>, U>, pair<pair<T, usize>, U>>>,
    >
where
    Closure: CallVoid<T>,
{
    #[inline(always)]
    unsafe fn __find_equal(&self, __v: Ptr<pair<T, usize>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        __tree_2::<
            __value_type<pair<T, usize>, U>,
            __map_value_compare<pair<T, usize>, pair<pair<T, usize>, U>, less<pair<T, usize>>>,
            ZoneAllocator<pair<pair<T, usize>, U>>,
            ZoneAllocator<__tree_node<__value_type<pair<T, usize>, U>, pair<pair<T, usize>, U>>>,
        >::__find_equal_mut_4::<__default_three_way_comparator_2<pair<T, usize>, pair<T, usize>>>(self, __v)
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeInliningTree as FindEqualAstRawString<u32>: __find_equal(&self, __v: Ptr<u32>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_4::<__default_three_way_comparator<u32>>);
#[cfg(feature = "v8")]
rt::forward!(TreeNodePersistentMapU32 as FindEqualAstRawString<u32>: __find_equal(&self, __v: Ptr<u32>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_4::<__default_three_way_comparator<u32>>);
#[cfg(feature = "v8")]
rt::forward!(TreeOsrScopeState as FindEqualAstRawString<pair<i32, OsrScopeState>>: __find_equal(&self, __v: Ptr<pair<i32, OsrScopeState>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair_2);
#[cfg(feature = "v8")]
rt::forward!(TreeNodePersistentMapI32 as FindEqualAstRawString<pair<i32, PersistentMap<Ptr<Node>, FieldOrElementValue>>>: __find_equal(&self, __v: Ptr<pair<i32, PersistentMap<Ptr<Node>, FieldOrElementValue>>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair_2);
#[cfg(feature = "v8")]
rt::forward!(TreeContextScopeInfo as FindEqualAstRawString<pair<i32, ContextScopeInfo>>: __find_equal(&self, __v: Ptr<pair<i32, ContextScopeInfo>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair_2);
#[cfg(feature = "v8")]
rt::forward!(TreeLabelArray as FindEqualAstRawString<pair<array<usize, 4>, Label>>: __find_equal(&self, __v: Ptr<pair<array<usize, 4>, Label>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair_2);
#[cfg(feature = "v8")]
rt::forward!(TreeLabelPair as FindEqualAstRawString<pair<pair<usize, usize>, Label>>: __find_equal(&self, __v: Ptr<pair<pair<usize, usize>, Label>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair_2);
#[cfg(feature = "v8")]
rt::forward!(TreeBranchCondition as FindEqualAstRawString<pair<pair<Ptr<Node>, usize>, BranchCondition>>: __find_equal(&self, __v: Ptr<pair<pair<Ptr<Node>, usize>, BranchCondition>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair_2);
#[cfg(feature = "v8")]
rt::forward!(TreeNodeWithType as FindEqualAstRawString<pair<pair<Ptr<Node>, usize>, NodeWithType>>: __find_equal(&self, __v: Ptr<pair<pair<Ptr<Node>, usize>, NodeWithType>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair_2);
#[cfg(feature = "v8")]
rt::forward!(TreeI32SlotKind as FindEqualAstRawString<PairSlotKindConst>: __find_equal(&self, __v: Ptr<PairSlotKindConst>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair_2);
#[cfg(feature = "v8")]
rt::forward!(TreeInliningTree as FindEqualAstRawString<pair<u32, Vector<Ptr<InliningTree>>>>: __find_equal(&self, __v: Ptr<pair<u32, Vector<Ptr<InliningTree>>>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair_2);
#[cfg(feature = "v8")]
rt::forward!(TreeNodePersistentMapU32 as FindEqualAstRawString<pair<u32, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>>: __find_equal(&self, __v: Ptr<pair<u32, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair_2);
#[cfg(feature = "benchmarks")]
rt::forward!(TreePerFamilyRunReports as FindEqual<i32>: __find_equal(&self, __v: Ptr<i32>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut::<i32>);
#[cfg(feature = "testing")]
rt::forward!(TreeDevToolsSession as FindEqual<i32>: __find_equal(&self, __v: Ptr<i32>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut::<i32>);
#[cfg(feature = "v8")]
rt::forward!(TreeStackSegment as FindEqual<i32>: __find_equal(&self, __v: Ptr<i32>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut::<i32>);
#[cfg(feature = "unittests")]
rt::forward!(TreeStringBasicStringI32 as FindEqual<i32>: __find_equal(&self, __v: Ptr<i32>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut::<i32>);
#[cfg(feature = "v8")]
rt::forward!(TreeI32UnorderedSet as FindEqual<i32>: __find_equal(&self, __v: Ptr<i32>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut::<i32>);
#[cfg(feature = "testing")]
rt::forward!(TreeContext as FindEqual<i32>: __find_equal(&self, __v: Ptr<i32>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut::<i32>);
#[cfg(feature = "unittests")]
rt::forward!(TreeConstant as FindEqual<i32>: __find_equal(&self, __v: Ptr<i32>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut::<i32>);
#[cfg(feature = "v8")]
rt::forward!(TreePerContextData as FindEqual<i32>: __find_equal(&self, __v: Ptr<i32>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut::<i32>);
#[cfg(feature = "v8")]
rt::forward!(TreeI32Isize as FindEqual<pair<isize, isize>>: __find_equal(&self, __v: Ptr<pair<isize, isize>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut::<pair<isize, isize>>);
#[cfg(feature = "v8")]
rt::forward!(TreeBoolUsizePair as FindEqual<pair<usize, usize>>: __find_equal(&self, __v: Ptr<pair<usize, usize>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut::<pair<usize, usize>>);
#[cfg(feature = "v8")]
rt::forward!(TreeU32UsizePair as FindEqual<pair<usize, usize>>: __find_equal(&self, __v: Ptr<pair<usize, usize>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut::<pair<usize, usize>>);
#[cfg(feature = "shell")]
rt::forward!(__tree<ValueTypeContext, MapValueCompareWorker, allocator<PairWorkerConst>> as FindEqual<shared_ptr<Worker>>: __find_equal(&self, __v: Ptr<shared_ptr<Worker>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut::<shared_ptr<Worker>>);

#[cfg(feature = "builtins")]
impl<T: Copy> FindEqual<Ptr<i8>>
    for __tree<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, less<string>>,
        allocator<pair<string, T>>,
    >
{
    #[inline(always)]
    unsafe fn __find_equal(&self, __v: Ptr<Ptr<i8>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        __tree::<
            __value_type<string, T>,
            __map_value_compare<string, pair<string, T>, less<string>>,
            allocator<pair<string, T>>,
        >::__find_equal_mut::<Ptr<i8>>(self, __v)
    }
}

rt::forward!(TreeI32StringView as FindEqual<string_view>: __find_equal(&self, __v: Ptr<string_view>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut::<string_view>);
#[cfg(feature = "mksnapshot")]
rt::forward!(TreeRootIndex as FindEqual<u32>: __find_equal(&self, __v: Ptr<u32>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut::<u32>);
#[cfg(feature = "v8")]
rt::forward!(TreeStringBasicStringU32 as FindEqual<u32>: __find_equal(&self, __v: Ptr<u32>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut::<u32>);

#[cfg(feature = "v8")]
impl<T: Copy> FindEqual<u32>
    for __tree<
        __value_type<u32, vector<T, allocator<T>>>,
        __map_value_compare<u32, pair<u32, vector<T, allocator<T>>>, less<u32>>,
        allocator<pair<u32, vector<T, allocator<T>>>>,
    >
{
    #[inline(always)]
    unsafe fn __find_equal(&self, __v: Ptr<u32>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        __tree::<
            __value_type<u32, vector<T, allocator<T>>>,
            __map_value_compare<u32, pair<u32, vector<T, allocator<T>>>, less<u32>>,
            allocator<pair<u32, vector<T, allocator<T>>>>,
        >::__find_equal_mut::<u32>(self, __v)
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeNameMap as FindEqual<u32>: __find_equal(&self, __v: Ptr<u32>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut::<u32>);
#[cfg(feature = "redline")]
rt::forward!(TreeSignatureInfo as FindEqual<usize>: __find_equal(&self, __v: Ptr<usize>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut::<usize>);
#[cfg(feature = "v8")]
rt::forward!(TreeUsizePairUsize as FindEqual<usize>: __find_equal(&self, __v: Ptr<usize>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut::<usize>);
#[cfg(feature = "redline")]
rt::forward!(TreeUsizeVector as FindEqual<usize>: __find_equal(&self, __v: Ptr<usize>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut::<usize>);
#[cfg(feature = "unittests")]
rt::forward!(TreeUsizeMoveOnlyType as FindEqual<usize>: __find_equal(&self, __v: Ptr<usize>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut::<usize>);
#[cfg(feature = "v8")]
rt::forward!(TreeRangeStack as FindEqual<usize>: __find_equal(&self, __v: Ptr<usize>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut::<usize>);
#[cfg(feature = "v8")]
rt::forward!(TreeJitAllocation as FindEqual<usize>: __find_equal(&self, __v: Ptr<usize>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut::<usize>);
#[cfg(feature = "benchmarks")]
rt::forward!(TreePerFamilyRunReports as FindEqual<pair<i32, PerFamilyRunReports>>: __find_equal(&self, __v: Ptr<pair<i32, PerFamilyRunReports>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair);
#[cfg(feature = "testing")]
rt::forward!(TreeDevToolsSession as FindEqual<pair<i32, BasicPersistent<DevToolsSession, StrongPersistentPolicy>>>: __find_equal(&self, __v: Ptr<pair<i32, BasicPersistent<DevToolsSession, StrongPersistentPolicy>>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair);
#[cfg(feature = "v8")]
rt::forward!(TreeStackSegment as FindEqual<pair<i32, StackSegment>>: __find_equal(&self, __v: Ptr<pair<i32, StackSegment>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair);
#[cfg(feature = "unittests")]
rt::forward!(TreeStringBasicStringI32 as FindEqual<pair<i32, string>>: __find_equal(&self, __v: Ptr<pair<i32, string>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair);
#[cfg(feature = "v8")]
rt::forward!(TreeI32UnorderedSet as FindEqual<pair<i32, UnorderedSetI32EqualTo>>: __find_equal(&self, __v: Ptr<pair<i32, UnorderedSetI32EqualTo>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair);
#[cfg(feature = "testing")]
rt::forward!(TreeContext as FindEqual<pair<i32, VectorContextGlobal>>: __find_equal(&self, __v: Ptr<pair<i32, VectorContextGlobal>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair);
#[cfg(feature = "unittests")]
rt::forward!(TreeConstant as FindEqual<pair<i32, Constant>>: __find_equal(&self, __v: Ptr<pair<i32, Constant>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair);
#[cfg(feature = "v8")]
rt::forward!(TreePerContextData as FindEqual<pair<i32, V8ConsoleMessageStoragePerContextData>>: __find_equal(&self, __v: Ptr<pair<i32, V8ConsoleMessageStoragePerContextData>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair);

impl<T: Copy, U: Copy, V: Copy> FindEqual<pair<pair<T, U>, V>>
    for __tree<
        __value_type<pair<T, U>, V>,
        __map_value_compare<pair<T, U>, pair<pair<T, U>, V>, less<pair<T, U>>>,
        allocator<pair<pair<T, U>, V>>,
    >
where
    LazySynthThreeWayComparatorMapValueComparePair<
        __map_value_compare<pair<T, U>, pair<pair<T, U>, V>, LessVoid>,
        pair<pair<T, U>, V>,
        __lazy_synth_three_way_comparator<LessVoid, pair<T, U>, pair<T, U>>,
    >: Call<pair<T, U>, V>,
{
    #[inline(always)]
    unsafe fn __find_equal(
        &self,
        __v: Ptr<pair<pair<T, U>, V>>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        __tree::<
            __value_type<pair<T, U>, V>,
            __map_value_compare<pair<T, U>, pair<pair<T, U>, V>, less<pair<T, U>>>,
            allocator<pair<pair<T, U>, V>>,
        >::__find_equal_mut_pair(self, __v)
    }
}

#[cfg(feature = "shell")]
rt::forward!(__tree<ValueTypeContext, MapValueCompareWorker, allocator<PairWorkerConst>> as FindEqual<PairWorkerConst>: __find_equal(&self, __v: Ptr<PairWorkerConst>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair);

impl<T: Copy> FindEqual<pair<string, T>>
    for __tree<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, less<string>>,
        allocator<pair<string, T>>,
    >
{
    #[inline(always)]
    unsafe fn __find_equal(&self, __v: Ptr<pair<string, T>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        __tree::<
            __value_type<string, T>,
            __map_value_compare<string, pair<string, T>, less<string>>,
            allocator<pair<string, T>>,
        >::__find_equal_mut_pair(self, __v)
    }
}

rt::forward!(TreeI32StringView as FindEqual<pair<string_view, i32>>: __find_equal(&self, __v: Ptr<pair<string_view, i32>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair);
#[cfg(feature = "testing")]
rt::forward!(__tree<ValueTypeModuleU16, MapValueCompareU16U16, allocator<PairU16Const>> as FindEqual<PairU16Const>: __find_equal(&self, __v: Ptr<PairU16Const>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair);
#[cfg(feature = "mksnapshot")]
rt::forward!(TreeRootIndex as FindEqual<PairU32ConstRootIndex>: __find_equal(&self, __v: Ptr<PairU32ConstRootIndex>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair);
#[cfg(feature = "v8")]
rt::forward!(TreeStringBasicStringU32 as FindEqual<pair<u32, string>>: __find_equal(&self, __v: Ptr<pair<u32, string>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair);

#[cfg(feature = "v8")]
impl<T: Copy> FindEqual<pair<u32, vector<T, allocator<T>>>>
    for __tree<
        __value_type<u32, vector<T, allocator<T>>>,
        __map_value_compare<u32, pair<u32, vector<T, allocator<T>>>, less<u32>>,
        allocator<pair<u32, vector<T, allocator<T>>>>,
    >
{
    #[inline(always)]
    unsafe fn __find_equal(
        &self,
        __v: Ptr<pair<u32, vector<T, allocator<T>>>>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        __tree::<
            __value_type<u32, vector<T, allocator<T>>>,
            __map_value_compare<u32, pair<u32, vector<T, allocator<T>>>, less<u32>>,
            allocator<pair<u32, vector<T, allocator<T>>>>,
        >::__find_equal_mut_pair(self, __v)
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeNameMap as FindEqual<pair<u32, NameMap>>: __find_equal(&self, __v: Ptr<pair<u32, NameMap>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair);
#[cfg(feature = "redline")]
rt::forward!(TreeSignatureInfo as FindEqual<pair<usize, SignatureInfo>>: __find_equal(&self, __v: Ptr<pair<usize, SignatureInfo>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair);
#[cfg(feature = "v8")]
rt::forward!(TreeUsizePairUsize as FindEqual<pair<usize, pair<usize, Ptr<NativeModule>>>>: __find_equal(&self, __v: Ptr<pair<usize, pair<usize, Ptr<NativeModule>>>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair);
#[cfg(feature = "redline")]
rt::forward!(TreeUsizeVector as FindEqual<PairUsizeConstUsize>: __find_equal(&self, __v: Ptr<PairUsizeConstUsize>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair);
#[cfg(feature = "unittests")]
rt::forward!(TreeUsizeMoveOnlyType as FindEqual<pair<usize, MoveOnlyType<usize>>>: __find_equal(&self, __v: Ptr<pair<usize, MoveOnlyType<usize>>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair);
#[cfg(feature = "v8")]
rt::forward!(TreeRangeStack as FindEqual<pair<usize, RangeStack>>: __find_equal(&self, __v: Ptr<pair<usize, RangeStack>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair);
#[cfg(feature = "v8")]
rt::forward!(TreeJitAllocation as FindEqual<pair<usize, JitAllocation>>: __find_equal(&self, __v: Ptr<pair<usize, JitAllocation>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair);
#[cfg(feature = "v8")]
rt::forward!(TreeI32I32Allocator_2 as FindEqual<i32>: __find_equal(&self, __v: Ptr<i32>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_7);
#[cfg(feature = "unittests")]
rt::forward!(TreeI32Pair as FindEqual<i32>: __find_equal(&self, __v: Ptr<i32>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_7);
#[cfg(feature = "testing")]
rt::forward!(TreeU32I32Allocator as FindEqual<i32>: __find_equal(&self, __v: Ptr<i32>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_7);
#[cfg(feature = "v8")]
rt::forward!(TreeJumpInfo as FindEqual<i32>: __find_equal(&self, __v: Ptr<i32>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_7);
#[cfg(feature = "v8")]
rt::forward!(TreeU8ValueType as FindEqual<u8>: __find_equal(&self, __v: Ptr<u8>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_7);
#[cfg(feature = "v8")]
rt::forward!(TreeI32U32 as FindEqual<u32>: __find_equal(&self, __v: Ptr<u32>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_7);
#[cfg(feature = "v8")]
rt::forward!(TreeU32U32Pair as FindEqual<u32>: __find_equal(&self, __v: Ptr<u32>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_7);
#[cfg(feature = "v8")]
rt::forward!(TreeCompilationPriority as FindEqual<u32>: __find_equal(&self, __v: Ptr<u32>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_7);
#[cfg(feature = "v8")]
rt::forward!(TreeWireBytesRef as FindEqual<u32>: __find_equal(&self, __v: Ptr<u32>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_7);
#[cfg(feature = "v8")]
rt::forward!(TreeI32I32Allocator_2 as FindEqual<pair<i32, i32>>: __find_equal(&self, __v: Ptr<pair<i32, i32>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair_4);
#[cfg(feature = "unittests")]
rt::forward!(TreeI32Pair as FindEqual<pair<i32, pair<i32, i32>>>: __find_equal(&self, __v: Ptr<pair<i32, pair<i32, i32>>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair_4);
#[cfg(feature = "testing")]
rt::forward!(TreeU32I32Allocator as FindEqual<pair<i32, u32>>: __find_equal(&self, __v: Ptr<pair<i32, u32>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair_4);
#[cfg(feature = "v8")]
rt::forward!(TreeJumpInfo as FindEqual<pair<i32, JumpInfo>>: __find_equal(&self, __v: Ptr<pair<i32, JumpInfo>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair_4);
#[cfg(feature = "v8")]
rt::forward!(TreeU8ValueType as FindEqual<pair<u8, u8>>: __find_equal(&self, __v: Ptr<pair<u8, u8>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair_4);
#[cfg(feature = "v8")]
rt::forward!(TreeI32U32 as FindEqual<pair<u32, i32>>: __find_equal(&self, __v: Ptr<pair<u32, i32>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair_4);
#[cfg(feature = "v8")]
rt::forward!(TreeU32U32Pair as FindEqual<pair<u32, u32>>: __find_equal(&self, __v: Ptr<pair<u32, u32>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair_4);
#[cfg(feature = "v8")]
rt::forward!(TreeCompilationPriority as FindEqual<pair<u32, CompilationPriority>>: __find_equal(&self, __v: Ptr<pair<u32, CompilationPriority>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair_4);
#[cfg(feature = "v8")]
rt::forward!(TreeWireBytesRef as FindEqual<pair<u32, WireBytesRef>>: __find_equal(&self, __v: Ptr<pair<u32, WireBytesRef>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair_4);
#[cfg(feature = "v8")]
rt::forward!(TreeI32I32ZoneAllocator as FindEqualAstRawString<i32>: __find_equal(&self, __v: Ptr<i32>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut);
#[cfg(feature = "unittests")]
rt::forward!(TreeU32I32ZoneAllocator as FindEqualAstRawString<i32>: __find_equal(&self, __v: Ptr<i32>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut);
#[cfg(feature = "v8")]
rt::forward!(TreeBoolU32 as FindEqualAstRawString<u32>: __find_equal(&self, __v: Ptr<u32>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut);
#[cfg(feature = "v8")]
rt::forward!(TreeMovableLabel as FindEqualAstRawString<u32>: __find_equal(&self, __v: Ptr<u32>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut);
#[cfg(feature = "v8")]
rt::forward!(TreeI32I32ZoneAllocator as FindEqualAstRawString<pair<i32, i32>>: __find_equal(&self, __v: Ptr<pair<i32, i32>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair);
#[cfg(feature = "unittests")]
rt::forward!(TreeU32I32ZoneAllocator as FindEqualAstRawString<pair<i32, u32>>: __find_equal(&self, __v: Ptr<pair<i32, u32>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair);
#[cfg(feature = "v8")]
rt::forward!(TreeBoolU32 as FindEqualAstRawString<pair<u32, bool>>: __find_equal(&self, __v: Ptr<pair<u32, bool>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair);
#[cfg(feature = "v8")]
rt::forward!(TreeMovableLabel as FindEqualAstRawString<pair<u32, MovableLabel>>: __find_equal(&self, __v: Ptr<pair<u32, MovableLabel>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair);
#[cfg(feature = "cctest")]
rt::forward!(TreeUsizeI32 as FindEqual<i32>: __find_equal(&self, __v: Ptr<i32>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_5);

#[cfg(feature = "v8")]
impl<T: Copy> FindEqual<i32>
    for __tree<
        __value_type<i32, Ptr<T>>,
        __map_value_compare<i32, pair<i32, Ptr<T>>, less<i32>>,
        allocator<pair<i32, Ptr<T>>>,
    >
{
    #[inline(always)]
    unsafe fn __find_equal(&self, __v: Ptr<i32>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        __tree::<
            __value_type<i32, Ptr<T>>,
            __map_value_compare<i32, pair<i32, Ptr<T>>, less<i32>>,
            allocator<pair<i32, Ptr<T>>>,
        >::__find_equal_mut_5(self, __v)
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeScript as FindEqual<i32>: __find_equal(&self, __v: Ptr<i32>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_5);
#[cfg(feature = "v8")]
rt::forward!(TreeProtocolPromiseHandler as FindEqual<isize>: __find_equal(&self, __v: Ptr<isize>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_5);
#[cfg(feature = "unittests")]
rt::forward!(TreeBoolUsizeValueType as FindEqual<usize>: __find_equal(&self, __v: Ptr<usize>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_5);
#[cfg(feature = "v8")]
rt::forward!(TreeI32Usize as FindEqual<usize>: __find_equal(&self, __v: Ptr<usize>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_5);

#[cfg(feature = "v8")]
impl<T: Copy> FindEqual<usize>
    for __tree<
        __value_type<usize, unique_ptr<T, default_delete<T>>>,
        __map_value_compare<usize, pair<usize, unique_ptr<T, default_delete<T>>>, less<usize>>,
        allocator<pair<usize, unique_ptr<T, default_delete<T>>>>,
    >
{
    #[inline(always)]
    unsafe fn __find_equal(&self, __v: Ptr<usize>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        __tree::<
            __value_type<usize, unique_ptr<T, default_delete<T>>>,
            __map_value_compare<usize, pair<usize, unique_ptr<T, default_delete<T>>>, less<usize>>,
            allocator<pair<usize, unique_ptr<T, default_delete<T>>>>,
        >::__find_equal_mut_5(self, __v)
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeU32UsizeAllocator as FindEqual<usize>: __find_equal(&self, __v: Ptr<usize>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_5);
#[cfg(feature = "v8")]
rt::forward!(TreeUsizeUsizeValueType as FindEqual<usize>: __find_equal(&self, __v: Ptr<usize>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_5);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> FindEqual<usize>
    for __tree<__value_type<usize, Ptr<T>>, __map_value_compare<usize, pair<usize, Ptr<T>>, less<usize>>, U>
{
    #[inline(always)]
    unsafe fn __find_equal(&self, __v: Ptr<usize>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        __tree::<__value_type<usize, Ptr<T>>, __map_value_compare<usize, pair<usize, Ptr<T>>, less<usize>>, U>::__find_equal_mut_5(self, __v)
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeWasmCodePointer as FindEqual<usize>: __find_equal(&self, __v: Ptr<usize>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_5);
#[cfg(feature = "cctest")]
rt::forward!(TreeUsizeI32 as FindEqual<pair<i32, usize>>: __find_equal(&self, __v: Ptr<pair<i32, usize>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair_3);

#[cfg(feature = "v8")]
impl<T: Copy> FindEqual<pair<i32, Ptr<T>>>
    for __tree<
        __value_type<i32, Ptr<T>>,
        __map_value_compare<i32, pair<i32, Ptr<T>>, less<i32>>,
        allocator<pair<i32, Ptr<T>>>,
    >
{
    #[inline(always)]
    unsafe fn __find_equal(
        &self,
        __v: Ptr<pair<i32, Ptr<T>>>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        __tree::<
            __value_type<i32, Ptr<T>>,
            __map_value_compare<i32, pair<i32, Ptr<T>>, less<i32>>,
            allocator<pair<i32, Ptr<T>>>,
        >::__find_equal_mut_pair_3(self, __v)
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeScript as FindEqual<pair<i32, Handle_2<Script>>>: __find_equal(&self, __v: Ptr<pair<i32, Handle_2<Script>>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair_3);
#[cfg(feature = "v8")]
rt::forward!(TreeProtocolPromiseHandler as FindEqual<PairIsizeConst>: __find_equal(&self, __v: Ptr<PairIsizeConst>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair_3);
#[cfg(feature = "unittests")]
rt::forward!(TreeBoolUsizeValueType as FindEqual<pair<usize, bool>>: __find_equal(&self, __v: Ptr<pair<usize, bool>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair_3);

#[cfg(feature = "v8")]
impl<T: Copy> FindEqual<pair<usize, unique_ptr<T, default_delete<T>>>>
    for __tree<
        __value_type<usize, unique_ptr<T, default_delete<T>>>,
        __map_value_compare<usize, pair<usize, unique_ptr<T, default_delete<T>>>, less<usize>>,
        allocator<pair<usize, unique_ptr<T, default_delete<T>>>>,
    >
{
    #[inline(always)]
    unsafe fn __find_equal(
        &self,
        __v: Ptr<pair<usize, unique_ptr<T, default_delete<T>>>>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        __tree::<
            __value_type<usize, unique_ptr<T, default_delete<T>>>,
            __map_value_compare<usize, pair<usize, unique_ptr<T, default_delete<T>>>, less<usize>>,
            allocator<pair<usize, unique_ptr<T, default_delete<T>>>>,
        >::__find_equal_mut_pair_3(self, __v)
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeU32UsizeAllocator as FindEqual<pair<usize, u32>>: __find_equal(&self, __v: Ptr<pair<usize, u32>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair_3);
#[cfg(feature = "v8")]
rt::forward!(TreeUsizeUsizeValueType as FindEqual<pair<usize, usize>>: __find_equal(&self, __v: Ptr<pair<usize, usize>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair_3);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> FindEqual<pair<usize, Ptr<T>>>
    for __tree<__value_type<usize, Ptr<T>>, __map_value_compare<usize, pair<usize, Ptr<T>>, less<usize>>, U>
{
    #[inline(always)]
    unsafe fn __find_equal(
        &self,
        __v: Ptr<pair<usize, Ptr<T>>>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        __tree::<__value_type<usize, Ptr<T>>, __map_value_compare<usize, pair<usize, Ptr<T>>, less<usize>>, U>::__find_equal_mut_pair_3(self, __v)
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeWasmCodePointer as FindEqual<pair<usize, WasmCodePointer>>: __find_equal(&self, __v: Ptr<pair<usize, WasmCodePointer>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair_3);
#[cfg(feature = "unittests")]
rt::forward!(TreeI32MoveOnlyType as FindEqual<i32>: __find_equal(&self, __v: Ptr<i32>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_i32);
#[cfg(feature = "unittests")]
rt::forward!(TreeI32MoveOnlyType as FindEqual<pair<i32, MoveOnlyType<i32>>>: __find_equal(&self, __v: Ptr<pair<i32, MoveOnlyType<i32>>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_i32_pair);
#[cfg(feature = "v8")]
rt::forward!(TreeLabelArray as FindEqualAstRawString<array<usize, 4>>: __find_equal(&self, __v: Ptr<array<usize, 4>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_6);
#[cfg(feature = "v8")]
rt::forward!(TreeI32SlotKind as FindEqualAstRawString<tuple<SlotKind, i32, Ptr<rt::c_void>>>: __find_equal(&self, __v: Ptr<tuple<SlotKind, i32, Ptr<rt::c_void>>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_6);

#[cfg(feature = "v8")]
impl<T: Copy> FindEqual<pair<i32, String16>>
    for __tree<
        __value_type<pair<i32, String16>, T>,
        __map_value_compare<pair<i32, String16>, pair<pair<i32, String16>, T>, less<pair<i32, String16>>>,
        allocator<pair<pair<i32, String16>, T>>,
    >
{
    #[inline(always)]
    unsafe fn __find_equal(
        &self,
        __v: Ptr<pair<i32, String16>>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        __tree::<
            __value_type<pair<i32, String16>, T>,
            __map_value_compare<pair<i32, String16>, pair<pair<i32, String16>, T>, less<pair<i32, String16>>>,
            allocator<pair<pair<i32, String16>, T>>,
        >::__find_equal_mut_4::<pair<i32, String16>, weak_ordering>(self, __v)
    }
}

#[cfg(feature = "shell")]
impl<T: Copy, U: Copy> FindEqual<pair<string, T>>
    for __tree<
        __value_type<pair<string, T>, U>,
        __map_value_compare<pair<string, T>, pair<pair<string, T>, U>, less<pair<string, T>>>,
        allocator<pair<pair<string, T>, U>>,
    >
where
    Closure: CallVoid<T>,
{
    #[inline(always)]
    unsafe fn __find_equal(&self, __v: Ptr<pair<string, T>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        __tree::<
            __value_type<pair<string, T>, U>,
            __map_value_compare<pair<string, T>, pair<pair<string, T>, U>, less<pair<string, T>>>,
            allocator<pair<pair<string, T>, U>>,
        >::__find_equal_mut_4::<pair<string, T>, strong_ordering>(self, __v)
    }
}

impl<T: Copy> FindEqual<string>
    for __tree<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, less<string>>,
        allocator<pair<string, T>>,
    >
{
    #[inline(always)]
    unsafe fn __find_equal(&self, __v: Ptr<string>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        __tree::<
            __value_type<string, T>,
            __map_value_compare<string, pair<string, T>, less<string>>,
            allocator<pair<string, T>>,
        >::__find_equal_mut_4::<string, ()>(self, __v)
    }
}

impl<const N: usize, T: Copy> FindEqual<[i8; N]>
    for __tree<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, less<string>>,
        allocator<pair<string, T>>,
    >
{
    #[inline(always)]
    unsafe fn __find_equal(&self, __v: Ptr<[i8; N]>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        __tree::<
            __value_type<string, T>,
            __map_value_compare<string, pair<string, T>, less<string>>,
            allocator<pair<string, T>>,
        >::__find_equal_mut_4::<[i8; N], ()>(self, __v)
    }
}

#[cfg(feature = "testing")]
rt::forward!(__tree<ValueTypeModuleU16, MapValueCompareU16U16, allocator<PairU16Const>> as FindEqual<vector<u16, allocator<u16>>>: __find_equal(&self, __v: Ptr<vector<u16, allocator<u16>>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_4::<vector<u16, allocator<u16>>, ()>);
#[cfg(feature = "unittests")]
rt::forward!(TreeI32UseCounterFeature as FindEqual<pair<UseCounterFeature, i32>>: __find_equal(&self, __v: Ptr<pair<UseCounterFeature, i32>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair_5);
#[cfg(feature = "unittests")]
rt::forward!(TreeI32MachineRepresentation as FindEqual<pair<MachineRepresentation, i32>>: __find_equal(&self, __v: Ptr<pair<MachineRepresentation, i32>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair_5);
#[cfg(feature = "unittests")]
rt::forward!(TreeInterpreterStateKey as FindEqual<pair<InterpreterStateKey, InterpreterStateKey>>: __find_equal(&self, __v: Ptr<pair<InterpreterStateKey, InterpreterStateKey>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair_5);
#[cfg(feature = "v8")]
rt::forward!(TreeOpIndexPair as FindEqual<pair<OpIndex, OpIndex>>: __find_equal(&self, __v: Ptr<pair<OpIndex, OpIndex>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair_5);
#[cfg(feature = "unittests")]
rt::forward!(TreeI8Array as FindEqual<pair<ShuffleKey, array<i8, 16>>>: __find_equal(&self, __v: Ptr<pair<ShuffleKey, array<i8, 16>>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair_5);
#[cfg(feature = "unittests")]
rt::forward!(TreeI32UseCounterFeature as FindEqual<UseCounterFeature>: __find_equal(&self, __v: Ptr<UseCounterFeature>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_9);
#[cfg(feature = "unittests")]
rt::forward!(TreeI32MachineRepresentation as FindEqual<MachineRepresentation>: __find_equal(&self, __v: Ptr<MachineRepresentation>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_9);
#[cfg(feature = "unittests")]
rt::forward!(TreeInterpreterStateKey as FindEqual<InterpreterStateKey>: __find_equal(&self, __v: Ptr<InterpreterStateKey>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_9);
#[cfg(feature = "v8")]
rt::forward!(TreeOpIndexPair as FindEqual<OpIndex>: __find_equal(&self, __v: Ptr<OpIndex>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_9);
#[cfg(feature = "unittests")]
rt::forward!(TreeI8Array as FindEqual<ShuffleKey>: __find_equal(&self, __v: Ptr<ShuffleKey>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_9);

#[cfg(feature = "v8")]
impl<T: Copy> FindEqual<pair<Ptr<CodeAssemblerVariableImpl>, T>>
    for __tree<
        __value_type<Ptr<CodeAssemblerVariableImpl>, T>,
        __map_value_compare<Ptr<CodeAssemblerVariableImpl>, pair<Ptr<CodeAssemblerVariableImpl>, T>, ImplComparator>,
        allocator<pair<Ptr<CodeAssemblerVariableImpl>, T>>,
    >
{
    #[inline(always)]
    unsafe fn __find_equal(
        &self,
        __v: Ptr<pair<Ptr<CodeAssemblerVariableImpl>, T>>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        __tree::<
            __value_type<Ptr<CodeAssemblerVariableImpl>, T>,
            __map_value_compare<
                Ptr<CodeAssemblerVariableImpl>,
                pair<Ptr<CodeAssemblerVariableImpl>, T>,
                ImplComparator,
            >,
            allocator<pair<Ptr<CodeAssemblerVariableImpl>, T>>,
        >::__find_equal_mut_pair_6(self, __v)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(TreeMachineRepresentation as FindEqual<pair<InstructionOperand, MachineRepresentation>>: __find_equal(&self, __v: Ptr<pair<InstructionOperand, MachineRepresentation>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_pair_6);

#[cfg(feature = "v8")]
impl<T: Copy> FindEqual<Ptr<CodeAssemblerVariableImpl>>
    for __tree<
        __value_type<Ptr<CodeAssemblerVariableImpl>, T>,
        __map_value_compare<Ptr<CodeAssemblerVariableImpl>, pair<Ptr<CodeAssemblerVariableImpl>, T>, ImplComparator>,
        allocator<pair<Ptr<CodeAssemblerVariableImpl>, T>>,
    >
{
    #[inline(always)]
    unsafe fn __find_equal(
        &self,
        __v: Ptr<Ptr<CodeAssemblerVariableImpl>>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        __tree::<
            __value_type<Ptr<CodeAssemblerVariableImpl>, T>,
            __map_value_compare<
                Ptr<CodeAssemblerVariableImpl>,
                pair<Ptr<CodeAssemblerVariableImpl>, T>,
                ImplComparator,
            >,
            allocator<pair<Ptr<CodeAssemblerVariableImpl>, T>>,
        >::__find_equal_mut_10(self, __v)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(TreeMachineRepresentation as FindEqual<InstructionOperand>: __find_equal(&self, __v: Ptr<InstructionOperand>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_10);
#[cfg(feature = "torque_base")]
rt::forward!(TreeInstanceTypeTreeInstanceTypeTree as FindEqual<Ptr<InstanceTypeTree>>: __find_equal(&self, __v: Ptr<Ptr<InstanceTypeTree>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut);
#[cfg(feature = "torque_base")]
rt::forward!(TreeSourceIdTorqueMacro as FindEqual<pair<Ptr<TorqueMacro>, SourceId>>: __find_equal(&self, __v: Ptr<pair<Ptr<TorqueMacro>, SourceId>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_torque_macro);
#[cfg(feature = "v8")]
rt::forward!(TreeI8CharTraitsString as FindEqual<Ptr<i8>>: __find_equal(&self, __v: Ptr<Ptr<i8>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_str);
rt::forward!(TreeI8CharTraitsString as FindEqual<string>: __find_equal(&self, __v: Ptr<string>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_string);
rt::forward!(__tree<string, LessVoid, allocator<string>> as FindEqual<string>: __find_equal(&self, __v: Ptr<string>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_string);
#[cfg(feature = "v8")]
rt::forward!(TreeI32ValueNode as FindEqualAstRawString<tuple_3<Ptr<ValueNode>>>: __find_equal(&self, __v: Ptr<tuple_3<Ptr<ValueNode>>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_value_node);
#[cfg(feature = "v8")]
rt::forward!(TreeNodeNodeZoneAllocator as FindEqualAstRawString<Ptr<Node>>: __find_equal(&self, __v: Ptr<Ptr<Node>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut);
#[cfg(feature = "v8")]
rt::forward!(TreeInlinedAllocation as FindEqualAstRawString<Ptr<InlinedAllocation>>: __find_equal(&self, __v: Ptr<Ptr<InlinedAllocation>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut);
#[cfg(feature = "v8")]
rt::forward!(TreePropertyKey as FindEqualAstRawString<PropertyKey>: __find_equal(&self, __v: Ptr<PropertyKey>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut);
#[cfg(feature = "v8")]
rt::forward!(TreeValueNode as FindEqualAstRawString<Ptr<ValueNode>>: __find_equal(&self, __v: Ptr<Ptr<ValueNode>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut);
#[cfg(feature = "v8")]
rt::forward!(TreeRpoNumberZoneAllocator as FindEqualAstRawString<RpoNumber>: __find_equal(&self, __v: Ptr<RpoNumber>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut);
#[cfg(feature = "v8")]
rt::forward!(TreeOpIndexZoneAllocator as FindEqualAstRawString<OpIndex>: __find_equal(&self, __v: Ptr<OpIndex>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut);
#[cfg(feature = "torque_base")]
rt::forward!(TreeSourceIdSourceId as FindEqual<SourceId>: __find_equal(&self, __v: Ptr<SourceId>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_mut_source_id);

impl<T: Copy>
    __tree<__value_type<usize, T>, __map_value_compare<usize, pair<usize, T>, less<usize>>, allocator<pair<usize, T>>>
{
    pub unsafe fn __find_equal_tree_const_iterator<_Key: Copy>(
        &self,
        __hint: __tree_const_iterator<__value_type<usize, T>, Ptr<__tree_node<__value_type<usize, T>, pair<usize, T>>>>,
        __dummy: Ptr<Ptr<__tree_node_base>>,
        __v: Ptr<_Key>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>>
    where
        __map_value_compare<usize, pair<usize, T>, less<usize>>:
            CallWithValue<_Key, pair<usize, T>> + CallWithValue<pair<usize, T>, _Key>,
        Self: FindEqual<_Key>,
    {
        if eq_tree_const_iterator(
            __hint,
            __tree_const_iterator::from___tree_iterator(
                self.end_mut::<__tree_node<__value_type<usize, T>, pair<usize, T>>>(),
            ),
        ) || <__map_value_compare<usize, pair<usize, T>, less<usize>> as CallWithValue<_Key, pair<usize, T>>>::call(
            &self.value_comp_mut(),
            *__v,
            *__hint.deref(),
        ) {
            // check before
            // __v < *__hint
            let prior = __hint;
            if eq_tree_const_iterator(
                prior,
                __tree_const_iterator::from___tree_iterator(
                    self.begin_mut::<__tree_node<__value_type<usize, T>, pair<usize, T>>>(),
                ),
            ) || {
                let object = self.value_comp_mut();
                let p = (*prior.dec()).deref();
                <__map_value_compare<usize, pair<usize, T>, less<usize>> as CallWithValue<pair<usize, T>, _Key>>::call(
                    &object, *p, *__v,
                )
            } {
                // *prev(__hint) < __v < *__hint
                if __hint.__ptr.__left.is_null() {
                    return pair::with_u1(__hint.__ptr, __hint.__ptr.__left.p());
                }
                return pair::with_u1(
                    prior.__ptr,
                    __static_fancy_pointer_cast::<_, __tree_node<__value_type<usize, T>, pair<usize, T>>>(prior.__ptr)
                        .__right
                        .p(),
                );
            }
            // __v <= *prev(__hint)
            return <Self as FindEqual<_Key>>::__find_equal(self, __v);
        }
        if <__map_value_compare<usize, pair<usize, T>, less<usize>> as CallWithValue<pair<usize, T>, _Key>>::call(
            &self.value_comp_mut(),
            *__hint.deref(),
            *__v,
        ) {
            // check after
            // *__hint < __v
            let next = crate::lib::iterator::next(__hint, 1);
            if eq_tree_const_iterator(next, __tree_const_iterator::from___tree_iterator(self.end_mut::<__tree_node<__value_type<usize, T>, pair<usize, T>>>())) || <__map_value_compare<usize, pair<usize, T>, less<usize>> as CallWithValue<_Key, pair<usize, T>>>::call(&self.value_comp_mut(), *__v, *next.deref()) {
                // *__hint < __v < *std::next(__hint)
                if __hint.__get_np().__right.is_null() {
                    return pair::with_u1(__hint.__ptr, __static_fancy_pointer_cast::<_, __tree_node<__value_type<usize, T>, pair<usize, T>>>(__hint.__ptr).__right.p());
                }
                return pair::with_u1(next.__ptr, next.__ptr.__left.p());
            }
            // *next(__hint) <= __v
            return <Self as FindEqual<_Key>>::__find_equal(self, __v);
        }
        // else __v == *__hint
        *__dummy.m() = __static_fancy_pointer_cast::<_, __tree_node_base>(__hint.__ptr);
        pair::with_u1(__hint.__ptr, __dummy)
    }
}

pub trait CallWithValue<T, U>: Sized {
    unsafe fn call(&self, __x: T, __y: U) -> bool;
}

pub trait CallWithValueUsize<T, U>: Sized {
    unsafe fn call(&self, __x: Ptr<T>, __y: Ptr<U>) -> bool;
}

#[cfg(feature = "v8")]
rt::forward!(TreeHeapObjectHeader as FindEqualWithHintHeapObjectHeader<Ptr<HeapObjectHeader>>: __find_equal(&self, __hint: __tree_const_iterator<Ptr<HeapObjectHeader>, Ptr<__tree_node<Ptr<HeapObjectHeader>, Ptr<HeapObjectHeader>>>>, __dummy: Ptr<Ptr<__tree_node_base>>, __v: Ptr<Ptr<HeapObjectHeader>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_tree_const_iterator);

#[cfg(feature = "unittests")]
impl<T: Copy> FindEqualWithHint<__value_type<string, Value>, pair<string, Value>, T> for TreeValueString
where
    MapValueCompareI8CharTraitsValueString:
        CallWithValueUsize<T, pair<string, Value>> + CallWithValueUsize<pair<string, Value>, T>,
    Self: FindEqual<T>,
{
    #[inline(always)]
    unsafe fn __find_equal(
        &self,
        __hint: __tree_const_iterator<__value_type<string, Value>, Ptr<TreeNodeValue>>,
        __dummy: Ptr<Ptr<__tree_node_base>>,
        __v: Ptr<T>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        TreeValueString::__find_equal_tree_const_iterator_value_type___tree_const_iterator::<T>(
            self, __hint, __dummy, __v,
        )
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeJitAllocation as FindEqualWithHint<__value_type<usize, JitAllocation>, pair<usize, JitAllocation>, pair<usize, JitAllocation>>: __find_equal(&self, __hint: __tree_const_iterator<__value_type<usize, JitAllocation>, Ptr<TreeNodeJitAllocation>>, __dummy: Ptr<Ptr<__tree_node_base>>, __v: Ptr<pair<usize, JitAllocation>>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_tree_const_iterator_value_type___tree_const_iterator::<pair<usize, JitAllocation>>);

#[cfg(feature = "v8")]
impl<T: Copy> FindEqualWithHint<ValueTypeWasmCode, PairUsizeConstWasmCode, T> for TreeWasmCodeUniquePtr
where
    __map_value_compare<usize, PairUsizeConstWasmCode, less<usize>>:
        CallWithValue<T, PairUsizeConstWasmCode> + CallWithValue<PairUsizeConstWasmCode, T>,
    Self: FindEqual<T>,
{
    #[inline(always)]
    unsafe fn __find_equal(
        &self,
        __hint: __tree_const_iterator<ValueTypeWasmCode, Ptr<__tree_node<ValueTypeWasmCode, PairUsizeConstWasmCode>>>,
        __dummy: Ptr<Ptr<__tree_node_base>>,
        __v: Ptr<T>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        TreeWasmCodeUniquePtr::__find_equal_tree_const_iterator::<T>(self, __hint, __dummy, __v)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> FindEqualWithHint<__value_type<usize, Ptr<WasmCode>>, pair<usize, Ptr<WasmCode>>, T> for TreeWasmCodePtr
where
    MapValueCompareWasmCodeUsize:
        CallWithValue<T, pair<usize, Ptr<WasmCode>>> + CallWithValue<pair<usize, Ptr<WasmCode>>, T>,
    Self: FindEqual<T>,
{
    #[inline(always)]
    unsafe fn __find_equal(
        &self,
        __hint: __tree_const_iterator<__value_type<usize, Ptr<WasmCode>>, Ptr<TreeNodeWasmCode>>,
        __dummy: Ptr<Ptr<__tree_node_base>>,
        __v: Ptr<T>,
    ) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> {
        TreeWasmCodePtr::__find_equal_tree_const_iterator::<T>(self, __hint, __dummy, __v)
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeJitAllocation as FindEqualWithHint<__value_type<usize, JitAllocation>, pair<usize, JitAllocation>, usize>: __find_equal(&self, __hint: __tree_const_iterator<__value_type<usize, JitAllocation>, Ptr<TreeNodeJitAllocation>>, __dummy: Ptr<Ptr<__tree_node_base>>, __v: Ptr<usize>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_tree_const_iterator);
#[cfg(feature = "v8")]
rt::forward!(__tree<AddressRegion, StartAddressLess, allocator<AddressRegion>> as FindEqualWithHintHeapObjectHeader<AddressRegion>: __find_equal(&self, __hint: __tree_const_iterator<AddressRegion, Ptr<__tree_node<AddressRegion, AddressRegion>>>, __dummy: Ptr<Ptr<__tree_node_base>>, __v: Ptr<AddressRegion>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_tree_const_iterator);
#[cfg(feature = "v8")]
rt::forward!(TreeString16 as FindEqualWithHint<String16, String16, String16>: __find_equal(&self, __hint: __tree_const_iterator<String16, Ptr<__tree_node<String16, String16>>>, __dummy: Ptr<Ptr<__tree_node_base>>, __v: Ptr<String16>) -> pair<Ptr<__tree_end_node>, Ptr<Ptr<__tree_node_base>>> = Self::__find_equal_tree_const_iterator);

impl<T: Copy, _Args1: Copy>
    __tree<__value_type<T, _Args1>, __map_value_compare<T, pair<T, _Args1>, less<T>>, allocator<pair<T, _Args1>>>
{
    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_move_3<U: Copy>(
        &self,
        __args: Ptr<T>,
        __args_2: Ptr<_Args1>,
    ) -> unique_ptr_2<
        __tree_node<__value_type<T, _Args1>, pair<T, _Args1>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<T, _Args1>, pair<T, _Args1>>>>,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<T, _Args1>, pair<T, _Args1>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<T, _Args1>, pair<T, _Args1>>>>,
        >: rt::Destroy,
        pair<T, _Args1>: ConstructWithU1<T, _Args1, Ptr<U>, _Args1>,
    {
        let na = self.__node_alloc_mut::<allocator<__tree_node<__value_type<T, _Args1>, pair<T, _Args1>>>>();
        let mut h = <unique_ptr_2<
            __tree_node<__value_type<T, _Args1>, pair<T, _Args1>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<T, _Args1>, pair<T, _Args1>>>>,
        >>::with_ptr_move(
            allocator_traits::<allocator<__tree_node<__value_type<T, _Args1>, pair<T, _Args1>>>>::allocate(na, 1),
            __tree_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        __construct_at_value_type_ref::<
            _Args1,
            _,
            _,
            _,
            _,
            _,
            allocator<__tree_node<__value_type<T, _Args1>, pair<T, _Args1>>>,
            U,
        >(h.deref(), *na, *__args, __args_2);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_move<_Args0: Copy, U: Copy>(
        &self,
        __args: Ptr<U>,
        __args_2: Ptr<_Args1>,
    ) -> unique_ptr_2<
        __tree_node<__value_type<T, _Args1>, pair<T, _Args1>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<T, _Args1>, pair<T, _Args1>>>>,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<T, _Args1>, pair<T, _Args1>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<T, _Args1>, pair<T, _Args1>>>>,
        >: rt::Destroy,
        pair<T, _Args1>: iterator::New<U, Ptr<_Args1>, _Args0, _Args1>,
    {
        let na = self.__node_alloc_mut::<allocator<__tree_node<__value_type<T, _Args1>, pair<T, _Args1>>>>();
        let mut h = <unique_ptr_2<
            __tree_node<__value_type<T, _Args1>, pair<T, _Args1>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<T, _Args1>, pair<T, _Args1>>>>,
        >>::with_ptr_move(
            allocator_traits::<allocator<__tree_node<__value_type<T, _Args1>, pair<T, _Args1>>>>::allocate(na, 1),
            __tree_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        __construct_at_with_3_args::<
            _,
            _,
            _,
            _,
            allocator<__tree_node<__value_type<T, _Args1>, pair<T, _Args1>>>,
            _Args0,
            _Args1,
            _,
        >(h.deref(), *na, *__args, __args_2);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_move_2<U: Copy>(
        &self,
        __args: U,
        __args_2: Ptr<_Args1>,
    ) -> unique_ptr_2<
        __tree_node<__value_type<T, _Args1>, pair<T, _Args1>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<T, _Args1>, pair<T, _Args1>>>>,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<T, _Args1>, pair<T, _Args1>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<T, _Args1>, pair<T, _Args1>>>>,
        >: rt::Destroy,
        pair<T, _Args1>: ConstructWithU1<U, _Args1, Ptr<T>, _Args1>,
    {
        let na = self.__node_alloc_mut::<allocator<__tree_node<__value_type<T, _Args1>, pair<T, _Args1>>>>();
        let mut h = <unique_ptr_2<
            __tree_node<__value_type<T, _Args1>, pair<T, _Args1>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<T, _Args1>, pair<T, _Args1>>>>,
        >>::with_ptr_move(
            allocator_traits::<allocator<__tree_node<__value_type<T, _Args1>, pair<T, _Args1>>>>::allocate(na, 1),
            __tree_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        __construct_at_value_type_ref::<
            _Args1,
            _,
            _,
            _,
            _,
            _,
            allocator<__tree_node<__value_type<T, _Args1>, pair<T, _Args1>>>,
            T,
        >(h.deref(), *na, __args, __args_2);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy, W: Copy>
    __tree_2<__value_type<T, U>, __map_value_compare<T, pair<T, U>, V>, ZoneAllocator<pair<T, U>>, ZoneAllocator<W>>
{
    pub unsafe fn __construct_node_2<_Args0: Copy, _Args1: Copy, X: Copy, Y: Copy>(
        &self,
        __args: Ptr<X>,
        __args_2: Ptr<Y>,
    ) -> unique_ptr_2<W, __tree_node_destructor<ZoneAllocator<W>>>
    where
        unique_ptr_2<W, __tree_node_destructor<ZoneAllocator<W>>>: rt::Destroy,
        Ptr<W>: ConstructAtStr<Ptr<ZoneAllocator<W>>, X, Y, ZoneAllocator<W>, _Args0, _Args1, false>,
    {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<W, __tree_node_destructor<ZoneAllocator<W>>>>::with_ptr_move(
            allocator_traits::<ZoneAllocator<W>>::allocate(na, 1),
            __tree_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        __construct_at_with_3_args::<_, _, _, _, ZoneAllocator<W>, _Args0, _Args1, false>(
            h.deref(),
            na,
            *__args,
            *__args_2,
        );
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_piecewise_construct_t<_Args2: Copy>(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<T>>>,
        __args_3: Ptr<_Args2>,
    ) -> unique_ptr_2<W, __tree_node_destructor<ZoneAllocator<W>>>
    where
        unique_ptr_2<W, __tree_node_destructor<ZoneAllocator<W>>>: rt::Destroy,
        Ptr<W>: ConstructAtBasicBlock<
                Ptr<ZoneAllocator<W>>,
                piecewise_construct_t,
                tuple_1<Ptr<T>>,
                _Args2,
                Ptr<ZoneAllocator<W>>,
                Ptr<piecewise_construct_t>,
                tuple_1<Ptr<T>>,
                _Args2,
            >,
    {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<W, __tree_node_destructor<ZoneAllocator<W>>>>::with_ptr_move(
            allocator_traits::<ZoneAllocator<W>>::allocate(na, 1),
            __tree_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        <Ptr<W> as ConstructAtBasicBlock<
            Ptr<ZoneAllocator<W>>,
            piecewise_construct_t,
            tuple_1<Ptr<T>>,
            _Args2,
            Ptr<ZoneAllocator<W>>,
            Ptr<piecewise_construct_t>,
            tuple_1<Ptr<T>>,
            _Args2,
        >>::__construct_at(h.deref(), na, *__args, *__args_2, *__args_3);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl<T: Copy> __tree<__value_type<u32, T>, __map_value_compare<u32, pair<u32, T>, less<u32>>, allocator<pair<u32, T>>> {
    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_u32(
        &self,
        __args: pair<u32, T>,
    ) -> unique_ptr_2<
        __tree_node_2<__value_type<u32, T>, pair<u32, T>>,
        __tree_node_destructor<allocator<__tree_node_2<__value_type<u32, T>, pair<u32, T>>>>,
    >
    where
        unique_ptr_2<
            __tree_node_2<__value_type<u32, T>, pair<u32, T>>,
            __tree_node_destructor<allocator<__tree_node_2<__value_type<u32, T>, pair<u32, T>>>>,
        >: rt::Destroy,
    {
        let na = self.__node_alloc_mut::<allocator<__tree_node_2<__value_type<u32, T>, pair<u32, T>>>>();
        let mut h = <unique_ptr_2<
            __tree_node_2<__value_type<u32, T>, pair<u32, T>>,
            __tree_node_destructor<allocator<__tree_node_2<__value_type<u32, T>, pair<u32, T>>>>,
        >>::with_ptr_move(
            allocator_traits::<allocator<__tree_node_2<__value_type<u32, T>, pair<u32, T>>>>::allocate(na, 1),
            __tree_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        __construct_at_u32(h.deref(), *na, __args);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

#[cfg(feature = "v8")]
impl TreeAssessment {
    pub unsafe fn __construct_node_instruction_operand<T: Copy>(
        &self,
        __args: Ptr<pair<InstructionOperand, Ptr<T>>>,
    ) -> unique_ptr_2<TreeNodeAssessment, __tree_node_destructor<ZoneAllocator<TreeNodeAssessment>>> {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<TreeNodeAssessment, __tree_node_destructor<ZoneAllocator<TreeNodeAssessment>>>>::with_ptr_move(allocator_traits::<ZoneAllocator<TreeNodeAssessment>>::allocate(na, 1), __tree_node_destructor::new(na, false));
        let _h = rt::guard(h.p());
        __construct_at_instruction_operand_value_type(h.deref(), na, *__args);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> ConstructNode<u16, UniquePtrU16Allocator, T> for TreeU16 {
    #[inline(always)]
    unsafe fn __construct_node(&self, __args: u16) -> UniquePtrU16Allocator {
        TreeU16::__construct_node_2::<T>(self, __args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(TreeI16 as ConstructNode<i16, UniquePtrI16, Ptr<i16>>: __construct_node(&self, __args: i16) -> UniquePtrI16 = Self::__construct_node_2::<Ptr<i16>>);
#[cfg(feature = "unittests")]
rt::forward!(TreeI8 as ConstructNode<i8, UniquePtrI8TreeNode, Ptr<i8>>: __construct_node(&self, __args: i8) -> UniquePtrI8TreeNode = Self::__construct_node_2::<Ptr<i8>>);
#[cfg(feature = "unittests")]
rt::forward!(TreeU8 as ConstructNode<u8, UniquePtrU8TreeNode, Ptr<u8>>: __construct_node(&self, __args: u8) -> UniquePtrU8TreeNode = Self::__construct_node_2::<Ptr<u8>>);

#[cfg(feature = "v8")]
impl<T: Copy> ConstructNode<ElementsKind, UniquePtrElementsKind, T> for TreeElementsKind {
    #[inline(always)]
    unsafe fn __construct_node(&self, __args: ElementsKind) -> UniquePtrElementsKind {
        TreeElementsKind::__construct_node_2::<T>(self, __args)
    }
}

impl<T: Copy, U: Copy, V: Copy>
    ConstructNode<
        Ptr<T>,
        unique_ptr_2<__tree_node<Ptr<T>, Ptr<T>>, __tree_node_destructor<allocator<__tree_node<Ptr<T>, Ptr<T>>>>>,
        Ptr<U>,
    > for __tree<Ptr<T>, V, allocator<Ptr<T>>>
where
    unique_ptr_2<__tree_node<Ptr<T>, Ptr<T>>, __tree_node_destructor<allocator<__tree_node<Ptr<T>, Ptr<T>>>>>:
        rt::Destroy,
    Ptr<Ptr<T>>: ConstructAtChunkSourceChunk<Ptr<T>, Ptr<U>, 0, 0, false>,
{
    #[inline(always)]
    unsafe fn __construct_node(
        &self,
        __args: Ptr<T>,
    ) -> unique_ptr_2<__tree_node<Ptr<T>, Ptr<T>>, __tree_node_destructor<allocator<__tree_node<Ptr<T>, Ptr<T>>>>> {
        __tree::<Ptr<T>, V, allocator<Ptr<T>>>::__construct_node::<
            Ptr<U>,
            Ptr<T>,
            __tree_node<Ptr<T>, Ptr<T>>,
            allocator<__tree_node<Ptr<T>, Ptr<T>>>,
        >(self, __args)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__tree<WeakCallbackItem, OldToNewRememberedSetStruct, allocator<WeakCallbackItem>> as ConstructNode<WeakCallbackItem, UniquePtrWeakCallbackItem, Ptr<WeakCallbackItem>>: __construct_node(&self, __args: WeakCallbackItem) -> UniquePtrWeakCallbackItem = Self::__construct_node::<Ptr<WeakCallbackItem>, WeakCallbackItem, __tree_node<WeakCallbackItem, WeakCallbackItem>, allocator<__tree_node<WeakCallbackItem, WeakCallbackItem>>>);
#[cfg(feature = "unittests")]
rt::forward!(TreeF64F64 as ConstructNode<f64, UniquePtrF64TreeNode, Ptr<f64>>: __construct_node(&self, __args: f64) -> UniquePtrF64TreeNode = Self::__construct_node::<Ptr<f64>, f64, __tree_node<f64, f64>, allocator<__tree_node<f64, f64>>>);
#[cfg(feature = "unittests")]
rt::forward!(TreeF32 as ConstructNode<f32, UniquePtrF32TreeNode, Ptr<f32>>: __construct_node(&self, __args: f32) -> UniquePtrF32TreeNode = Self::__construct_node::<Ptr<f32>, f32, __tree_node_2<f32>, allocator<__tree_node_2<f32>>>);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> ConstructNode<i32, UniquePtrI32TreeNodeAllocator, T> for __tree<i32, U, allocator<i32>> {
    #[inline(always)]
    unsafe fn __construct_node(&self, __args: i32) -> UniquePtrI32TreeNodeAllocator {
        __tree::<i32, U, allocator<i32>>::__construct_node::<T, i32, __tree_node_2<i32>, allocator<__tree_node_2<i32>>>(
            self, __args,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(TreeI64 as ConstructNode<i64, UniquePtrI64, Ptr<i64>>: __construct_node(&self, __args: i64) -> UniquePtrI64 = Self::__construct_node::<Ptr<i64>, i64, __tree_node<i64, i64>, allocator<__tree_node<i64, i64>>>);

#[cfg(feature = "unittests")]
impl<T: Copy> ConstructNode<isize, UniquePtrIsizeTreeNode, T> for TreeIsize {
    #[inline(always)]
    unsafe fn __construct_node(&self, __args: isize) -> UniquePtrIsizeTreeNode {
        TreeIsize::__construct_node::<T, isize, __tree_node<isize, isize>, allocator<__tree_node<isize, isize>>>(
            self, __args,
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> ConstructNode<RuneRange, UniquePtrRuneRange, T>
    for __tree<RuneRange, RuneRangeLess, allocator<RuneRange>>
{
    #[inline(always)]
    unsafe fn __construct_node(&self, __args: RuneRange) -> UniquePtrRuneRange {
        __tree::<RuneRange, RuneRangeLess, allocator<RuneRange>>::__construct_node::<
            T,
            RuneRange,
            __tree_node_2<RuneRange>,
            allocator<__tree_node_2<RuneRange>>,
        >(self, __args)
    }
}

impl<T: Copy, U: Copy, V: Copy>
    ConstructNode<
        Ptr<pair<T, string>>,
        unique_ptr_2<
            __tree_node<__value_type<T, string>, pair<T, string>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<T, string>, pair<T, string>>>>,
        >,
        U,
    > for __tree<__value_type<T, string>, __map_value_compare<T, pair<T, string>, V>, allocator<pair<T, string>>>
where
    unique_ptr_2<
        __tree_node<__value_type<T, string>, pair<T, string>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<T, string>, pair<T, string>>>>,
    >: rt::Destroy,
    Ptr<pair<T, string>>: ConstructAtChunkSourceChunk<Ptr<pair<T, string>>, U, 0, 0, false>,
{
    #[inline(always)]
    unsafe fn __construct_node(
        &self,
        __args: Ptr<pair<T, string>>,
    ) -> unique_ptr_2<
        __tree_node<__value_type<T, string>, pair<T, string>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<T, string>, pair<T, string>>>>,
    > {
        __tree::<__value_type<T, string>, __map_value_compare<T, pair<T, string>, V>, allocator<pair<T, string>>>::__construct_node::<U, Ptr<pair<T, string>>, __tree_node<__value_type<T, string>, pair<T, string>>, allocator<__tree_node<__value_type<T, string>, pair<T, string>>>>(self, __args)
    }
}

impl<T: Copy>
    ConstructNode<
        pair<T, i32>,
        unique_ptr_2<
            __tree_node_2<__value_type<T, i32>, pair<T, i32>>,
            __tree_node_destructor<allocator<__tree_node_2<__value_type<T, i32>, pair<T, i32>>>>,
        >,
        Ptr<pair<T, i32>>,
    > for __tree<__value_type<T, i32>, __map_value_compare<T, pair<T, i32>, less<T>>, allocator<pair<T, i32>>>
where
    unique_ptr_2<
        __tree_node_2<__value_type<T, i32>, pair<T, i32>>,
        __tree_node_destructor<allocator<__tree_node_2<__value_type<T, i32>, pair<T, i32>>>>,
    >: rt::Destroy,
{
    #[inline(always)]
    unsafe fn __construct_node(
        &self,
        __args: pair<T, i32>,
    ) -> unique_ptr_2<
        __tree_node_2<__value_type<T, i32>, pair<T, i32>>,
        __tree_node_destructor<allocator<__tree_node_2<__value_type<T, i32>, pair<T, i32>>>>,
    > {
        __tree::<__value_type<T, i32>, __map_value_compare<T, pair<T, i32>, less<T>>, allocator<pair<T, i32>>>::__construct_node::<Ptr<pair<T, i32>>, pair<T, i32>, __tree_node_2<__value_type<T, i32>, pair<T, i32>>, allocator<__tree_node_2<__value_type<T, i32>, pair<T, i32>>>>(self, __args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(TreeI32I32Allocator_2 as ConstructNode<pair<i32, i32>, unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>>, pair<i32, i32>>: __construct_node(&self, __args: pair<i32, i32>) -> unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>> = Self::__construct_node::<pair<i32, i32>, pair<i32, i32>, TreeNodeI32I32ValueType, allocator<TreeNodeI32I32ValueType>>);
#[cfg(feature = "unittests")]
rt::forward!(TreeI32Pair as ConstructNode<pair<i32, pair<i32, i32>>, unique_ptr_2<TreeNodeI32Pair, __tree_node_destructor<allocator<TreeNodeI32Pair>>>, pair<i32, pair<i32, i32>>>: __construct_node(&self, __args: pair<i32, pair<i32, i32>>) -> unique_ptr_2<TreeNodeI32Pair, __tree_node_destructor<allocator<TreeNodeI32Pair>>> = Self::__construct_node::<pair<i32, pair<i32, i32>>, pair<i32, pair<i32, i32>>, TreeNodeI32Pair, allocator<TreeNodeI32Pair>>);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy>
    ConstructNode<
        Ptr<pair<T, MoveOnlyType<T>>>,
        unique_ptr_2<U, __tree_node_destructor<allocator<U>>>,
        pair<T, MoveOnlyType<T>>,
    >
    for __tree<
        __value_type<T, MoveOnlyType<T>>,
        __map_value_compare<T, pair<T, MoveOnlyType<T>>, less<T>>,
        allocator<pair<T, MoveOnlyType<T>>>,
    >
where
    unique_ptr_2<U, __tree_node_destructor<allocator<U>>>: rt::Destroy,
    Ptr<U>:
        ConstructAtCopyAssignable<allocator<U>, Ptr<pair<T, MoveOnlyType<T>>>, allocator<U>, pair<T, MoveOnlyType<T>>>,
{
    #[inline(always)]
    unsafe fn __construct_node(
        &self,
        __args: Ptr<pair<T, MoveOnlyType<T>>>,
    ) -> unique_ptr_2<U, __tree_node_destructor<allocator<U>>> {
        __tree::<
            __value_type<T, MoveOnlyType<T>>,
            __map_value_compare<T, pair<T, MoveOnlyType<T>>, less<T>>,
            allocator<pair<T, MoveOnlyType<T>>>,
        >::__construct_node::<pair<T, MoveOnlyType<T>>, Ptr<pair<T, MoveOnlyType<T>>>, U, allocator<U>>(
            self, __args
        )
    }
}

impl<T: Copy>
    ConstructNode<
        pair<i32, Ptr<T>>,
        unique_ptr_2<
            __tree_node<__value_type<i32, Ptr<T>>, pair<i32, Ptr<T>>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<i32, Ptr<T>>, pair<i32, Ptr<T>>>>>,
        >,
        pair<i32, Ptr<T>>,
    >
    for __tree<
        __value_type<i32, Ptr<T>>,
        __map_value_compare<i32, pair<i32, Ptr<T>>, less<i32>>,
        allocator<pair<i32, Ptr<T>>>,
    >
where
    unique_ptr_2<
        __tree_node<__value_type<i32, Ptr<T>>, pair<i32, Ptr<T>>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<i32, Ptr<T>>, pair<i32, Ptr<T>>>>>,
    >: rt::Destroy,
{
    #[inline(always)]
    unsafe fn __construct_node(
        &self,
        __args: pair<i32, Ptr<T>>,
    ) -> unique_ptr_2<
        __tree_node<__value_type<i32, Ptr<T>>, pair<i32, Ptr<T>>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<i32, Ptr<T>>, pair<i32, Ptr<T>>>>>,
    > {
        __tree::<
            __value_type<i32, Ptr<T>>,
            __map_value_compare<i32, pair<i32, Ptr<T>>, less<i32>>,
            allocator<pair<i32, Ptr<T>>>,
        >::__construct_node::<
            pair<i32, Ptr<T>>,
            pair<i32, Ptr<T>>,
            __tree_node<__value_type<i32, Ptr<T>>, pair<i32, Ptr<T>>>,
            allocator<__tree_node<__value_type<i32, Ptr<T>>, pair<i32, Ptr<T>>>>,
        >(self, __args)
    }
}

#[cfg(feature = "shell")]
impl<T: Copy>
    ConstructNode<
        Ptr<pair<pair<string, ModuleType>, Global<T>>>,
        unique_ptr_2<
            __tree_node<__value_type<pair<string, ModuleType>, Global<T>>, pair<pair<string, ModuleType>, Global<T>>>,
            __tree_node_destructor<
                allocator<
                    __tree_node<
                        __value_type<pair<string, ModuleType>, Global<T>>,
                        pair<pair<string, ModuleType>, Global<T>>,
                    >,
                >,
            >,
        >,
        pair<pair<string, ModuleType>, Global<T>>,
    >
    for __tree<
        __value_type<pair<string, ModuleType>, Global<T>>,
        __map_value_compare<
            pair<string, ModuleType>,
            pair<pair<string, ModuleType>, Global<T>>,
            less<pair<string, ModuleType>>,
        >,
        allocator<pair<pair<string, ModuleType>, Global<T>>>,
    >
where
    unique_ptr_2<
        __tree_node<__value_type<pair<string, ModuleType>, Global<T>>, pair<pair<string, ModuleType>, Global<T>>>,
        __tree_node_destructor<
            allocator<
                __tree_node<
                    __value_type<pair<string, ModuleType>, Global<T>>,
                    pair<pair<string, ModuleType>, Global<T>>,
                >,
            >,
        >,
    >: rt::Destroy,
{
    #[inline(always)]
    unsafe fn __construct_node(
        &self,
        __args: Ptr<pair<pair<string, ModuleType>, Global<T>>>,
    ) -> unique_ptr_2<
        __tree_node<__value_type<pair<string, ModuleType>, Global<T>>, pair<pair<string, ModuleType>, Global<T>>>,
        __tree_node_destructor<
            allocator<
                __tree_node<
                    __value_type<pair<string, ModuleType>, Global<T>>,
                    pair<pair<string, ModuleType>, Global<T>>,
                >,
            >,
        >,
    > {
        __tree::<
            __value_type<pair<string, ModuleType>, Global<T>>,
            __map_value_compare<
                pair<string, ModuleType>,
                pair<pair<string, ModuleType>, Global<T>>,
                less<pair<string, ModuleType>>,
            >,
            allocator<pair<pair<string, ModuleType>, Global<T>>>,
        >::__construct_node::<
            pair<pair<string, ModuleType>, Global<T>>,
            Ptr<pair<pair<string, ModuleType>, Global<T>>>,
            __tree_node<__value_type<pair<string, ModuleType>, Global<T>>, pair<pair<string, ModuleType>, Global<T>>>,
            allocator<
                __tree_node<
                    __value_type<pair<string, ModuleType>, Global<T>>,
                    pair<pair<string, ModuleType>, Global<T>>,
                >,
            >,
        >(self, __args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(TreeValueString as ConstructNode<Ptr<pair<string, Value>>, unique_ptr_2<TreeNodeValue, __tree_node_destructor<allocator<TreeNodeValue>>>, pair<string, Value>>: __construct_node(&self, __args: Ptr<pair<string, Value>>) -> unique_ptr_2<TreeNodeValue, __tree_node_destructor<allocator<TreeNodeValue>>> = Self::__construct_node::<pair<string, Value>, Ptr<pair<string, Value>>, TreeNodeValue, allocator<TreeNodeValue>>);
#[cfg(feature = "benchmarks")]
rt::forward!(TreeCounter as ConstructNode<Ptr<pair<string, Counter>>, unique_ptr_2<TreeNodeCounter, __tree_node_destructor<allocator<TreeNodeCounter>>>, Ptr<pair<string, Counter>>>: __construct_node(&self, __args: Ptr<pair<string, Counter>>) -> unique_ptr_2<TreeNodeCounter, __tree_node_destructor<allocator<TreeNodeCounter>>> = Self::__construct_node::<Ptr<pair<string, Counter>>, Ptr<pair<string, Counter>>, TreeNodeCounter, allocator<TreeNodeCounter>>);

impl<T: Copy>
    ConstructNode<
        Ptr<pair<string, unique_ptr<T, default_delete<T>>>>,
        unique_ptr_2<
            __tree_node<
                __value_type<string, unique_ptr<T, default_delete<T>>>,
                pair<string, unique_ptr<T, default_delete<T>>>,
            >,
            __tree_node_destructor<
                allocator<
                    __tree_node<
                        __value_type<string, unique_ptr<T, default_delete<T>>>,
                        pair<string, unique_ptr<T, default_delete<T>>>,
                    >,
                >,
            >,
        >,
        pair<string, unique_ptr<T, default_delete<T>>>,
    >
    for __tree<
        __value_type<string, unique_ptr<T, default_delete<T>>>,
        __map_value_compare<string, pair<string, unique_ptr<T, default_delete<T>>>, less<string>>,
        allocator<pair<string, unique_ptr<T, default_delete<T>>>>,
    >
where
    unique_ptr_2<
        __tree_node<
            __value_type<string, unique_ptr<T, default_delete<T>>>,
            pair<string, unique_ptr<T, default_delete<T>>>,
        >,
        __tree_node_destructor<
            allocator<
                __tree_node<
                    __value_type<string, unique_ptr<T, default_delete<T>>>,
                    pair<string, unique_ptr<T, default_delete<T>>>,
                >,
            >,
        >,
    >: rt::Destroy,
{
    #[inline(always)]
    unsafe fn __construct_node(
        &self,
        __args: Ptr<pair<string, unique_ptr<T, default_delete<T>>>>,
    ) -> unique_ptr_2<
        __tree_node<
            __value_type<string, unique_ptr<T, default_delete<T>>>,
            pair<string, unique_ptr<T, default_delete<T>>>,
        >,
        __tree_node_destructor<
            allocator<
                __tree_node<
                    __value_type<string, unique_ptr<T, default_delete<T>>>,
                    pair<string, unique_ptr<T, default_delete<T>>>,
                >,
            >,
        >,
    > {
        __tree::<
            __value_type<string, unique_ptr<T, default_delete<T>>>,
            __map_value_compare<string, pair<string, unique_ptr<T, default_delete<T>>>, less<string>>,
            allocator<pair<string, unique_ptr<T, default_delete<T>>>>,
        >::__construct_node::<
            pair<string, unique_ptr<T, default_delete<T>>>,
            Ptr<pair<string, unique_ptr<T, default_delete<T>>>>,
            __tree_node<
                __value_type<string, unique_ptr<T, default_delete<T>>>,
                pair<string, unique_ptr<T, default_delete<T>>>,
            >,
            allocator<
                __tree_node<
                    __value_type<string, unique_ptr<T, default_delete<T>>>,
                    pair<string, unique_ptr<T, default_delete<T>>>,
                >,
            >,
        >(self, __args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(TreeCapturedOperation as ConstructNode<Ptr<pair<string, CapturedOperation>>, unique_ptr_2<TreeNodeCapturedOperation, __tree_node_destructor<allocator<TreeNodeCapturedOperation>>>, pair<string, CapturedOperation>>: __construct_node(&self, __args: Ptr<pair<string, CapturedOperation>>) -> unique_ptr_2<TreeNodeCapturedOperation, __tree_node_destructor<allocator<TreeNodeCapturedOperation>>> = Self::__construct_node::<pair<string, CapturedOperation>, Ptr<pair<string, CapturedOperation>>, TreeNodeCapturedOperation, allocator<TreeNodeCapturedOperation>>);
#[cfg(feature = "testing")]
rt::forward!(TreeU32U32Pair as ConstructNode<pair<u32, u32>, unique_ptr_2<TreeNodeU32U32, __tree_node_destructor<allocator<TreeNodeU32U32>>>, Ptr<pair<u32, u32>>>: __construct_node(&self, __args: pair<u32, u32>) -> unique_ptr_2<TreeNodeU32U32, __tree_node_destructor<allocator<TreeNodeU32U32>>> = Self::__construct_node::<Ptr<pair<u32, u32>>, pair<u32, u32>, TreeNodeU32U32, allocator<TreeNodeU32U32>>);
#[cfg(feature = "v8")]
rt::forward!(TreeNameMap as ConstructNode<Ptr<pair<u32, NameMap>>, unique_ptr_2<TreeNodeNameMap, __tree_node_destructor<allocator<TreeNodeNameMap>>>, pair<u32, NameMap>>: __construct_node(&self, __args: Ptr<pair<u32, NameMap>>) -> unique_ptr_2<TreeNodeNameMap, __tree_node_destructor<allocator<TreeNodeNameMap>>> = Self::__construct_node::<pair<u32, NameMap>, Ptr<pair<u32, NameMap>>, TreeNodeNameMap, allocator<TreeNodeNameMap>>);
#[cfg(feature = "v8")]
rt::forward!(TreeRangeStack as ConstructNode<Ptr<pair<usize, RangeStack>>, unique_ptr_2<TreeNodeRangeStack, __tree_node_destructor<allocator<TreeNodeRangeStack>>>, pair<usize, RangeStack>>: __construct_node(&self, __args: Ptr<pair<usize, RangeStack>>) -> unique_ptr_2<TreeNodeRangeStack, __tree_node_destructor<allocator<TreeNodeRangeStack>>> = Self::__construct_node::<pair<usize, RangeStack>, Ptr<pair<usize, RangeStack>>, TreeNodeRangeStack, allocator<TreeNodeRangeStack>>);
#[cfg(feature = "v8")]
rt::forward!(TreeJitAllocation as ConstructNode<Ptr<pair<usize, JitAllocation>>, unique_ptr_2<TreeNodeJitAllocation, __tree_node_destructor<StlAllocator<TreeNodeJitAllocation>>>, Ptr<pair<usize, JitAllocation>>>: __construct_node(&self, __args: Ptr<pair<usize, JitAllocation>>) -> unique_ptr_2<TreeNodeJitAllocation, __tree_node_destructor<StlAllocator<TreeNodeJitAllocation>>> = Self::__construct_node::<Ptr<pair<usize, JitAllocation>>, Ptr<pair<usize, JitAllocation>>, TreeNodeJitAllocation, StlAllocator<TreeNodeJitAllocation>>);
#[cfg(feature = "v8")]
rt::forward!(TreeWasmCodePointer as ConstructNode<pair<usize, WasmCodePointer>, unique_ptr_2<TreeNodeWasmCodePointer, __tree_node_destructor<allocator<TreeNodeWasmCodePointer>>>, pair<usize, WasmCodePointer>>: __construct_node(&self, __args: pair<usize, WasmCodePointer>) -> unique_ptr_2<TreeNodeWasmCodePointer, __tree_node_destructor<allocator<TreeNodeWasmCodePointer>>> = Self::__construct_node::<pair<usize, WasmCodePointer>, pair<usize, WasmCodePointer>, TreeNodeWasmCodePointer, allocator<TreeNodeWasmCodePointer>>);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    ConstructNode<
        Ptr<pair<Ptr<T>, HeadAndTail>>,
        unique_ptr_2<
            __tree_node<__value_type<Ptr<T>, HeadAndTail>, pair<Ptr<T>, HeadAndTail>>,
            __tree_node_destructor<
                allocator<__tree_node<__value_type<Ptr<T>, HeadAndTail>, pair<Ptr<T>, HeadAndTail>>>,
            >,
        >,
        U,
    >
    for __tree<
        __value_type<Ptr<T>, HeadAndTail>,
        __map_value_compare<Ptr<T>, pair<Ptr<T>, HeadAndTail>, less<Ptr<T>>>,
        allocator<pair<Ptr<T>, HeadAndTail>>,
    >
where
    unique_ptr_2<
        __tree_node<__value_type<Ptr<T>, HeadAndTail>, pair<Ptr<T>, HeadAndTail>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<Ptr<T>, HeadAndTail>, pair<Ptr<T>, HeadAndTail>>>>,
    >: rt::Destroy,
{
    #[inline(always)]
    unsafe fn __construct_node(
        &self,
        __args: Ptr<pair<Ptr<T>, HeadAndTail>>,
    ) -> unique_ptr_2<
        __tree_node<__value_type<Ptr<T>, HeadAndTail>, pair<Ptr<T>, HeadAndTail>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<Ptr<T>, HeadAndTail>, pair<Ptr<T>, HeadAndTail>>>>,
    > {
        __tree::<
            __value_type<Ptr<T>, HeadAndTail>,
            __map_value_compare<Ptr<T>, pair<Ptr<T>, HeadAndTail>, less<Ptr<T>>>,
            allocator<pair<Ptr<T>, HeadAndTail>>,
        >::__construct_node::<
            U,
            Ptr<pair<Ptr<T>, HeadAndTail>>,
            __tree_node<__value_type<Ptr<T>, HeadAndTail>, pair<Ptr<T>, HeadAndTail>>,
            allocator<__tree_node<__value_type<Ptr<T>, HeadAndTail>, pair<Ptr<T>, HeadAndTail>>>,
        >(self, __args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(TreeInterpreterStateKey as ConstructNode<Ptr<pair<InterpreterStateKey, InterpreterStateKey>>, unique_ptr_2<TreeNodeInterpreterStateKey, __tree_node_destructor<allocator<TreeNodeInterpreterStateKey>>>, Ptr<pair<InterpreterStateKey, InterpreterStateKey>>>: __construct_node(&self, __args: Ptr<pair<InterpreterStateKey, InterpreterStateKey>>) -> unique_ptr_2<TreeNodeInterpreterStateKey, __tree_node_destructor<allocator<TreeNodeInterpreterStateKey>>> = Self::__construct_node::<Ptr<pair<InterpreterStateKey, InterpreterStateKey>>, Ptr<pair<InterpreterStateKey, InterpreterStateKey>>, TreeNodeInterpreterStateKey, allocator<TreeNodeInterpreterStateKey>>);

#[cfg(feature = "v8")]
impl<T: Copy>
    ConstructNode<
        pair<OpIndex, OpIndex>,
        unique_ptr_2<TreeNodeOpIndex, __tree_node_destructor<allocator<TreeNodeOpIndex>>>,
        T,
    > for TreeOpIndexPair
{
    #[inline(always)]
    unsafe fn __construct_node(
        &self,
        __args: pair<OpIndex, OpIndex>,
    ) -> unique_ptr_2<TreeNodeOpIndex, __tree_node_destructor<allocator<TreeNodeOpIndex>>> {
        TreeOpIndexPair::__construct_node::<T, pair<OpIndex, OpIndex>, TreeNodeOpIndex, allocator<TreeNodeOpIndex>>(
            self, __args,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(TreeI8Array as ConstructNode<Ptr<pair<ShuffleKey, array<i8, 16>>>, unique_ptr_2<TreeNodeI8Array, __tree_node_destructor<allocator<TreeNodeI8Array>>>, Ptr<pair<ShuffleKey, array<i8, 16>>>>: __construct_node(&self, __args: Ptr<pair<ShuffleKey, array<i8, 16>>>) -> unique_ptr_2<TreeNodeI8Array, __tree_node_destructor<allocator<TreeNodeI8Array>>> = Self::__construct_node::<Ptr<pair<ShuffleKey, array<i8, 16>>>, Ptr<pair<ShuffleKey, array<i8, 16>>>, TreeNodeI8Array, allocator<TreeNodeI8Array>>);

impl<T: Copy>
    ConstructNode<
        Ptr<shared_ptr<T>>,
        unique_ptr_2<
            __tree_node<shared_ptr<T>, shared_ptr<T>>,
            __tree_node_destructor<allocator<__tree_node<shared_ptr<T>, shared_ptr<T>>>>,
        >,
        shared_ptr<T>,
    > for __tree<shared_ptr<T>, less<shared_ptr<T>>, allocator<shared_ptr<T>>>
where
    unique_ptr_2<
        __tree_node<shared_ptr<T>, shared_ptr<T>>,
        __tree_node_destructor<allocator<__tree_node<shared_ptr<T>, shared_ptr<T>>>>,
    >: rt::Destroy,
{
    #[inline(always)]
    unsafe fn __construct_node(
        &self,
        __args: Ptr<shared_ptr<T>>,
    ) -> unique_ptr_2<
        __tree_node<shared_ptr<T>, shared_ptr<T>>,
        __tree_node_destructor<allocator<__tree_node<shared_ptr<T>, shared_ptr<T>>>>,
    > {
        __tree::<shared_ptr<T>, less<shared_ptr<T>>, allocator<shared_ptr<T>>>::__construct_node::<
            shared_ptr<T>,
            Ptr<shared_ptr<T>>,
            __tree_node<shared_ptr<T>, shared_ptr<T>>,
            allocator<__tree_node<shared_ptr<T>, shared_ptr<T>>>,
        >(self, __args)
    }
}

impl<T: Copy, U: Copy> ConstructNode<Ptr<string>, UniquePtrStringTreeNode, T> for __tree<string, U, allocator<string>>
where
    Ptr<string>: ConstructAtChunkSourceChunk<Ptr<string>, T, 0, 0, false>,
{
    #[inline(always)]
    unsafe fn __construct_node(&self, __args: Ptr<string>) -> UniquePtrStringTreeNode {
        __tree::<string, U, allocator<string>>::__construct_node::<
            T,
            Ptr<string>,
            __tree_node<string, string>,
            allocator<__tree_node<string, string>>,
        >(self, __args)
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeI8CharTraitsStringView as ConstructNode<string_view, UniquePtrStringView, Ptr<string_view>>: __construct_node(&self, __args: string_view) -> UniquePtrStringView = Self::__construct_node::<Ptr<string_view>, string_view, __tree_node<string_view, string_view>, allocator<__tree_node<string_view, string_view>>>);
#[cfg(feature = "testing")]
rt::forward!(__tree<Expectation, ExpectationLess, allocator<Expectation>> as ConstructNode<Ptr<Expectation>, UniquePtrExpectation, Ptr<Expectation>>: __construct_node(&self, __args: Ptr<Expectation>) -> UniquePtrExpectation = Self::__construct_node::<Ptr<Expectation>, Ptr<Expectation>, __tree_node<Expectation, Expectation>, allocator<__tree_node<Expectation, Expectation>>>);

#[cfg(feature = "v8")]
impl<T: Copy> ConstructNode<u32, UniquePtrU32TreeNodeAllocator, T> for TreeU32U32Allocator {
    #[inline(always)]
    unsafe fn __construct_node(&self, __args: u32) -> UniquePtrU32TreeNodeAllocator {
        TreeU32U32Allocator::__construct_node::<T, u32, __tree_node_2<u32>, allocator<__tree_node_2<u32>>>(self, __args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(TreeU64 as ConstructNode<u64, UniquePtrU64, Ptr<u64>>: __construct_node(&self, __args: u64) -> UniquePtrU64 = Self::__construct_node::<Ptr<u64>, u64, __tree_node<u64, u64>, allocator<__tree_node<u64, u64>>>);

impl<T: Copy, U: Copy, V: Copy>
    ConstructNode<usize, unique_ptr_2<__tree_node<usize, usize>, __tree_node_destructor<T>>, U>
    for __tree<usize, less<usize>, V>
where
    unique_ptr_2<__tree_node<usize, usize>, __tree_node_destructor<T>>: rt::Destroy,
    allocator_traits<T>: Allocate<T, __tree_node<usize, usize>>,
{
    #[inline(always)]
    unsafe fn __construct_node(
        &self,
        __args: usize,
    ) -> unique_ptr_2<__tree_node<usize, usize>, __tree_node_destructor<T>> {
        __tree::<usize, less<usize>, V>::__construct_node::<U, usize, __tree_node<usize, usize>, T>(self, __args)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> ConstructNode<AddressRegion, UniquePtrAddressRegion, T>
    for __tree<AddressRegion, StartAddressLess, allocator<AddressRegion>>
{
    #[inline(always)]
    unsafe fn __construct_node(&self, __args: AddressRegion) -> UniquePtrAddressRegion {
        __tree::<AddressRegion, StartAddressLess, allocator<AddressRegion>>::__construct_node::<
            T,
            AddressRegion,
            __tree_node<AddressRegion, AddressRegion>,
            allocator<__tree_node<AddressRegion, AddressRegion>>,
        >(self, __args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(__tree<PositionTableEntry, PositionTableEntryComparer, allocator<PositionTableEntry>> as ConstructNode<PositionTableEntry, UniquePtrPositionTableEntry, Ptr<PositionTableEntry>>: __construct_node(&self, __args: PositionTableEntry) -> UniquePtrPositionTableEntry = Self::__construct_node::<Ptr<PositionTableEntry>, PositionTableEntry, __tree_node<PositionTableEntry, PositionTableEntry>, allocator<__tree_node<PositionTableEntry, PositionTableEntry>>>);

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize>
    ConstructNode<
        SegmentedTableSegment<T, N>,
        unique_ptr_2<
            __tree_node_2<SegmentedTableSegment<T, N>>,
            __tree_node_destructor<allocator<__tree_node_2<SegmentedTableSegment<T, N>>>>,
        >,
        Ptr<SegmentedTableSegment<T, N>>,
    > for __tree<SegmentedTableSegment<T, N>, less<SegmentedTableSegment<T, N>>, allocator<SegmentedTableSegment<T, N>>>
where
    unique_ptr_2<
        __tree_node_2<SegmentedTableSegment<T, N>>,
        __tree_node_destructor<allocator<__tree_node_2<SegmentedTableSegment<T, N>>>>,
    >: rt::Destroy,
{
    #[inline(always)]
    unsafe fn __construct_node(
        &self,
        __args: SegmentedTableSegment<T, N>,
    ) -> unique_ptr_2<
        __tree_node_2<SegmentedTableSegment<T, N>>,
        __tree_node_destructor<allocator<__tree_node_2<SegmentedTableSegment<T, N>>>>,
    > {
        __tree::<SegmentedTableSegment<T, N>, less<SegmentedTableSegment<T, N>>, allocator<SegmentedTableSegment<T, N>>>::__construct_node::<Ptr<SegmentedTableSegment<T, N>>, SegmentedTableSegment<T, N>, __tree_node_2<SegmentedTableSegment<T, N>>, allocator<__tree_node_2<SegmentedTableSegment<T, N>>>>(self, __args)
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeAccessorPair as ConstructNode<Tagged<AccessorPair>, UniquePtrAccessorPair, Ptr<Tagged<AccessorPair>>>: __construct_node(&self, __args: Tagged<AccessorPair>) -> UniquePtrAccessorPair = Self::__construct_node::<Ptr<Tagged<AccessorPair>>, Tagged<AccessorPair>, __tree_node<Tagged<AccessorPair>, Tagged<AccessorPair>>, AllocatorAccessorPairTagged>);
#[cfg(feature = "unittests")]
rt::forward!(TreeSmi as ConstructNode<TaggedSmi, UniquePtrSmiTagged, TaggedSmi>: __construct_node(&self, __args: TaggedSmi) -> UniquePtrSmiTagged = Self::__construct_node::<TaggedSmi, TaggedSmi, __tree_node<TaggedSmi, TaggedSmi>, allocator<__tree_node<TaggedSmi, TaggedSmi>>>);
#[cfg(feature = "unittests")]
rt::forward!(__tree<InstructionOperand, CompareOperandModuloType, allocator<InstructionOperand>> as ConstructNode<InstructionOperand, UniquePtrInstructionOperandAllocator, Ptr<InstructionOperand>>: __construct_node(&self, __args: InstructionOperand) -> UniquePtrInstructionOperandAllocator = Self::__construct_node::<Ptr<InstructionOperand>, InstructionOperand, __tree_node<InstructionOperand, InstructionOperand>, allocator<__tree_node<InstructionOperand, InstructionOperand>>>);
#[cfg(feature = "v8")]
rt::forward!(TreeRpoNumberAllocator as ConstructNode<RpoNumber, UniquePtrRpoNumberAllocator, RpoNumber>: __construct_node(&self, __args: RpoNumber) -> UniquePtrRpoNumberAllocator = Self::__construct_node::<RpoNumber, RpoNumber, __tree_node_2<RpoNumber>, allocator<__tree_node_2<RpoNumber>>>);
#[cfg(feature = "unittests")]
rt::forward!(TreeOpIndexAllocator as ConstructNode<OpIndex, UniquePtrOpIndexTreeNodeAllocator, Ptr<OpIndex>>: __construct_node(&self, __args: OpIndex) -> UniquePtrOpIndexTreeNodeAllocator = Self::__construct_node::<Ptr<OpIndex>, OpIndex, __tree_node_2<OpIndex>, allocator<__tree_node_2<OpIndex>>>);
#[cfg(feature = "v8")]
rt::forward!(TreeString16 as ConstructNode<Ptr<String16>, UniquePtrString16TreeNode, Ptr<String16>>: __construct_node(&self, __args: Ptr<String16>) -> UniquePtrString16TreeNode = Self::__construct_node::<Ptr<String16>, Ptr<String16>, __tree_node<String16, String16>, allocator<__tree_node<String16, String16>>>);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy> ConstructNodeAstModuleRequest<T, U, V, Ptr<W>>
    for __tree_2<X, Y, Z, V>
where
    unique_ptr_2<U, __tree_node_destructor<V>>: rt::Destroy,
    allocator_traits<V>: Allocate<V, U>,
    Ptr<U>: ConstructAtCopyAssignable<Ptr<V>, T, V, Ptr<W>>,
{
    #[inline(always)]
    unsafe fn __construct_node(&self, __args: Ptr<T>) -> unique_ptr_2<U, __tree_node_destructor<V>> {
        __tree_2::<X, Y, Z, V>::__construct_node::<Ptr<W>, T, U>(self, __args)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy> ConstructNodeAstModuleRequest<pair<T, U>, V, ZoneAllocator<V>, pair<T, U>>
    for __tree_2<
        __value_type<T, U>,
        __map_value_compare<T, pair<T, U>, less<T>>,
        ZoneAllocator<pair<T, U>>,
        ZoneAllocator<V>,
    >
where
    unique_ptr_2<V, __tree_node_destructor<ZoneAllocator<V>>>: rt::Destroy,
    Ptr<V>: ConstructAtCopyAssignable<Ptr<ZoneAllocator<V>>, pair<T, U>, ZoneAllocator<V>, pair<T, U>>,
{
    #[inline(always)]
    unsafe fn __construct_node(
        &self,
        __args: Ptr<pair<T, U>>,
    ) -> unique_ptr_2<V, __tree_node_destructor<ZoneAllocator<V>>> {
        __tree_2::<
            __value_type<T, U>,
            __map_value_compare<T, pair<T, U>, less<T>>,
            ZoneAllocator<pair<T, U>>,
            ZoneAllocator<V>,
        >::__construct_node::<pair<T, U>, pair<T, U>, V>(self, __args)
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeI32ValueNode as ConstructNodeAstModuleRequest<tuple_3<Ptr<ValueNode>>, __tree_node<tuple_3<Ptr<ValueNode>>, tuple_3<Ptr<ValueNode>>>, ZoneAllocatorValueNode, tuple_3<Ptr<ValueNode>>>: __construct_node(&self, __args: Ptr<tuple_3<Ptr<ValueNode>>>) -> UniquePtrValueNodeTuple = Self::__construct_node::<tuple_3<Ptr<ValueNode>>, tuple_3<Ptr<ValueNode>>, __tree_node<tuple_3<Ptr<ValueNode>>, tuple_3<Ptr<ValueNode>>>>);
#[cfg(feature = "v8")]
rt::forward!(TreeU32U32ZoneAllocator as ConstructNodeAstModuleRequest<u32, __tree_node_2<u32>, ZoneAllocator<__tree_node_2<u32>>, u32>: __construct_node(&self, __args: Ptr<u32>) -> UniquePtrU32TreeNodeZoneAllocator = Self::__construct_node::<u32, u32, __tree_node_2<u32>>);
#[cfg(feature = "v8")]
rt::forward!(TreeSourceTextModule as ConstructNodeAstModuleRequest<Handle_2<SourceTextModule>, __tree_node<Handle_2<SourceTextModule>, Handle_2<SourceTextModule>>, ZoneAllocatorSourceTextModuleTreeNode, Handle_2<SourceTextModule>>: __construct_node(&self, __args: Ptr<Handle_2<SourceTextModule>>) -> UniquePtrSourceTextModuleHandle = Self::__construct_node::<Handle_2<SourceTextModule>, Handle_2<SourceTextModule>, __tree_node<Handle_2<SourceTextModule>, Handle_2<SourceTextModule>>>);
#[cfg(feature = "v8")]
rt::forward!(TreePropertyKey as ConstructNodeAstModuleRequest<PropertyKey, __tree_node<PropertyKey, PropertyKey>, ZoneAllocator<__tree_node<PropertyKey, PropertyKey>>, PropertyKey>: __construct_node(&self, __args: Ptr<PropertyKey>) -> UniquePtrPropertyKey = Self::__construct_node::<PropertyKey, PropertyKey, __tree_node<PropertyKey, PropertyKey>>);

#[cfg(feature = "torque_base")]
impl<U: Copy, V: Copy, _Args0: Copy, _Tp: Copy, _Compare: Copy, T: Copy>
    ConstructNodeItem<U, unique_ptr_2<V, __tree_node_destructor<allocator<V>>>, _Args0>
    for __tree<_Tp, _Compare, allocator<T>>
where
    unique_ptr_2<V, __tree_node_destructor<allocator<V>>>: rt::Destroy,
    Ptr<V>: ConstructAtItem<allocator<V>, U, Ptr<allocator<V>>, _Args0>,
{
    #[inline(always)]
    unsafe fn __construct_node(&self, __args: U) -> unique_ptr_2<V, __tree_node_destructor<allocator<V>>> {
        __tree::<_Tp, _Compare, allocator<T>>::__construct_node_5::<_Args0, U, V>(self, __args)
    }
}

#[cfg(feature = "benchmarks")]
rt::forward!(TreeObjectTemplate as ConstructNodeU8<Ptr<Ptr<WrapperTypeInfo>>, Ptr<Global<ObjectTemplate>>, TreeNodeObjectTemplate, allocator<TreeNodeObjectTemplate>, Ptr<WrapperTypeInfo>, Global<ObjectTemplate>>: __construct_node(&self, __args: Ptr<Ptr<WrapperTypeInfo>>, __args_2: Ptr<Global<ObjectTemplate>>) -> unique_ptr_2<TreeNodeObjectTemplate, __tree_node_destructor<allocator<TreeNodeObjectTemplate>>> = Self::__construct_node_move_3::<WrapperTypeInfo>);
#[cfg(feature = "shell")]
rt::forward!(__tree<ValueTypeContext, MapValueCompareWorker, allocator<PairWorkerConst>> as ConstructNodeU8<Ptr<shared_ptr<Worker>>, Ptr<pair<Global<Context>, Global<Function>>>, __tree_node<ValueTypeContext, PairWorkerConst>, allocator<__tree_node<ValueTypeContext, PairWorkerConst>>, Ptr<shared_ptr<Worker>>, pair<Global<Context>, Global<Function>>>: __construct_node(&self, __args: Ptr<shared_ptr<Worker>>, __args_2: Ptr<pair<Global<Context>, Global<Function>>>) -> UniquePtrWorkerValueType = Self::__construct_node_move_3::<shared_ptr<Worker>>);
#[cfg(feature = "torque_base")]
rt::forward!(TreeSymbolFn as ConstructNodePiecewiseConstructT<Option<unsafe fn(*mut Ptr<i8>) -> bool>, Symbol, tuple_1<Ptr<Option<unsafe fn(*mut Ptr<i8>) -> bool>>>>: __construct_node(&self, __args: Ptr<piecewise_construct_t>, __args_2: Ptr<tuple_1<Ptr<Option<unsafe fn(*mut Ptr<i8>) -> bool>>>>, __args_3: Ptr<tuple_0>) -> unique_ptr_2<TreeNodeSymbolFn, __tree_node_destructor<allocator<TreeNodeSymbolFn>>> = Self::__construct_node_tuple_tuple);
#[cfg(feature = "torque_base")]
rt::forward!(TreeStringBasicStringExternMacro as ConstructNodePiecewiseConstructT<Ptr<ExternMacro>, string, tuple_1<Ptr<Ptr<ExternMacro>>>>: __construct_node(&self, __args: Ptr<piecewise_construct_t>, __args_2: Ptr<tuple_1<Ptr<Ptr<ExternMacro>>>>, __args_3: Ptr<tuple_0>) -> unique_ptr_2<TreeNodeStringBasicStringExternMacro, __tree_node_destructor<allocator<TreeNodeStringBasicStringExternMacro>>> = Self::__construct_node_tuple_tuple);

#[cfg(feature = "torque_base")]
impl<T: Copy> ConstructNodePiecewiseConstructT<string, Ptr<T>, tuple_1<Ptr<string>>>
    for __tree<
        __value_type<string, Ptr<T>>,
        __map_value_compare<string, pair<string, Ptr<T>>, less<string>>,
        allocator<pair<string, Ptr<T>>>,
    >
where
    unique_ptr_2<
        __tree_node<__value_type<string, Ptr<T>>, pair<string, Ptr<T>>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<string, Ptr<T>>, pair<string, Ptr<T>>>>>,
    >: rt::Destroy,
    pair<string, Ptr<T>>: New<string, Ptr<string>>,
{
    #[inline(always)]
    unsafe fn __construct_node(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<string>>>,
        __args_3: Ptr<tuple_0>,
    ) -> unique_ptr_2<
        __tree_node<__value_type<string, Ptr<T>>, pair<string, Ptr<T>>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<string, Ptr<T>>, pair<string, Ptr<T>>>>>,
    > {
        __tree::<
            __value_type<string, Ptr<T>>,
            __map_value_compare<string, pair<string, Ptr<T>>, less<string>>,
            allocator<pair<string, Ptr<T>>>,
        >::__construct_node_tuple_tuple(self, __args, __args_2, __args_3)
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(TreeUsizeString as ConstructNodePiecewiseConstructT<string, usize, tuple_1<Ptr<string>>>: __construct_node(&self, __args: Ptr<piecewise_construct_t>, __args_2: Ptr<tuple_1<Ptr<string>>>, __args_3: Ptr<tuple_0>) -> unique_ptr_2<TreeNodeUsizeString, __tree_node_destructor<allocator<TreeNodeUsizeString>>> = Self::__construct_node_tuple_tuple);

#[cfg(feature = "torque_base")]
impl<T: Copy> ConstructNodePiecewiseConstructT<SourceId, vector<T, allocator<T>>, tuple_1<Ptr<SourceId>>>
    for __tree<
        __value_type<SourceId, vector<T, allocator<T>>>,
        __map_value_compare<SourceId, pair<SourceId, vector<T, allocator<T>>>, less<SourceId>>,
        allocator<pair<SourceId, vector<T, allocator<T>>>>,
    >
where
    unique_ptr_2<
        __tree_node<__value_type<SourceId, vector<T, allocator<T>>>, pair<SourceId, vector<T, allocator<T>>>>,
        __tree_node_destructor<
            allocator<
                __tree_node<__value_type<SourceId, vector<T, allocator<T>>>, pair<SourceId, vector<T, allocator<T>>>>,
            >,
        >,
    >: rt::Destroy,
{
    #[inline(always)]
    unsafe fn __construct_node(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<SourceId>>>,
        __args_3: Ptr<tuple_0>,
    ) -> unique_ptr_2<
        __tree_node<__value_type<SourceId, vector<T, allocator<T>>>, pair<SourceId, vector<T, allocator<T>>>>,
        __tree_node_destructor<
            allocator<
                __tree_node<__value_type<SourceId, vector<T, allocator<T>>>, pair<SourceId, vector<T, allocator<T>>>>,
            >,
        >,
    > {
        __tree::<
            __value_type<SourceId, vector<T, allocator<T>>>,
            __map_value_compare<SourceId, pair<SourceId, vector<T, allocator<T>>>, less<SourceId>>,
            allocator<pair<SourceId, vector<T, allocator<T>>>>,
        >::__construct_node_tuple_tuple(self, __args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeStringConst as ConstructNodeStr<Ptr<i8>, string, pair<Ptr<i8>, Ptr<i8>>>: __construct_node(&self, __args: Ptr<pair<Ptr<i8>, Ptr<i8>>>) -> unique_ptr_2<TreeNodeStringConst, __tree_node_destructor<allocator<TreeNodeStringConst>>> = Self::__construct_node_string_value_type_string_const);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>
    ConstructNodeU8<
        T,
        Ptr<U>,
        __tree_node<__value_type<V, Ptr<W>>, pair<V, Ptr<W>>>,
        allocator<__tree_node<__value_type<V, Ptr<W>>, pair<V, Ptr<W>>>>,
        X,
        Ptr<Y>,
    > for __tree<__value_type<V, Ptr<W>>, __map_value_compare<V, pair<V, Ptr<W>>, less<V>>, allocator<pair<V, Ptr<W>>>>
where
    unique_ptr_2<
        __tree_node<__value_type<V, Ptr<W>>, pair<V, Ptr<W>>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<V, Ptr<W>>, pair<V, Ptr<W>>>>>,
    >: rt::Destroy,
    pair<V, Ptr<W>>: iterator::New<T, Ptr<U>, X, Ptr<Y>>,
{
    #[inline(always)]
    unsafe fn __construct_node(
        &self,
        __args: T,
        __args_2: Ptr<U>,
    ) -> unique_ptr_2<
        __tree_node<__value_type<V, Ptr<W>>, pair<V, Ptr<W>>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<V, Ptr<W>>, pair<V, Ptr<W>>>>>,
    > {
        __tree::<__value_type<V, Ptr<W>>, __map_value_compare<V, pair<V, Ptr<W>>, less<V>>, allocator<pair<V, Ptr<W>>>>::__construct_node_2::<X, Ptr<Y>, T, Ptr<U>, __tree_node<__value_type<V, Ptr<W>>, pair<V, Ptr<W>>>>(self, __args, __args_2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(TreeI32I32Allocator_2 as ConstructNodeU8<i32, i32, TreeNodeI32I32ValueType, allocator<TreeNodeI32I32ValueType>, Ptr<i32>, i32>: __construct_node(&self, __args: i32, __args_2: i32) -> unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>> = Self::__construct_node_2::<Ptr<i32>, i32, i32, i32, TreeNodeI32I32ValueType>);
#[cfg(feature = "benchmarks")]
rt::forward!(TreeCounterStat as ConstructNodeU8<Ptr<string>, Ptr<CounterStat>, TreeNodeCounterStat, allocator<TreeNodeCounterStat>, Ptr<string>, CounterStat>: __construct_node(&self, __args: Ptr<string>, __args_2: Ptr<CounterStat>) -> unique_ptr_2<TreeNodeCounterStat, __tree_node_destructor<allocator<TreeNodeCounterStat>>> = Self::__construct_node_2::<Ptr<string>, CounterStat, Ptr<string>, Ptr<CounterStat>, TreeNodeCounterStat>);

#[cfg(feature = "redline")]
impl<T: Copy>
    ConstructNodeU8<
        Ptr<string>,
        Ptr<SelectorRegistryEntry<T>>,
        __tree_node<__value_type<string, SelectorRegistryEntry<T>>, pair<string, SelectorRegistryEntry<T>>>,
        allocator<__tree_node<__value_type<string, SelectorRegistryEntry<T>>, pair<string, SelectorRegistryEntry<T>>>>,
        Ptr<string>,
        SelectorRegistryEntry<T>,
    >
    for __tree<
        __value_type<string, SelectorRegistryEntry<T>>,
        __map_value_compare<string, pair<string, SelectorRegistryEntry<T>>, less<string>>,
        allocator<pair<string, SelectorRegistryEntry<T>>>,
    >
where
    unique_ptr_2<
        __tree_node<__value_type<string, SelectorRegistryEntry<T>>, pair<string, SelectorRegistryEntry<T>>>,
        __tree_node_destructor<
            allocator<
                __tree_node<__value_type<string, SelectorRegistryEntry<T>>, pair<string, SelectorRegistryEntry<T>>>,
            >,
        >,
    >: rt::Destroy,
{
    #[inline(always)]
    unsafe fn __construct_node(
        &self,
        __args: Ptr<string>,
        __args_2: Ptr<SelectorRegistryEntry<T>>,
    ) -> unique_ptr_2<
        __tree_node<__value_type<string, SelectorRegistryEntry<T>>, pair<string, SelectorRegistryEntry<T>>>,
        __tree_node_destructor<
            allocator<
                __tree_node<__value_type<string, SelectorRegistryEntry<T>>, pair<string, SelectorRegistryEntry<T>>>,
            >,
        >,
    > {
        __tree::<
            __value_type<string, SelectorRegistryEntry<T>>,
            __map_value_compare<string, pair<string, SelectorRegistryEntry<T>>, less<string>>,
            allocator<pair<string, SelectorRegistryEntry<T>>>,
        >::__construct_node_2::<
            Ptr<string>,
            SelectorRegistryEntry<T>,
            Ptr<string>,
            Ptr<SelectorRegistryEntry<T>>,
            __tree_node<__value_type<string, SelectorRegistryEntry<T>>, pair<string, SelectorRegistryEntry<T>>>,
        >(self, __args, __args_2)
    }
}

#[cfg(feature = "testing")]
rt::forward!(TreeTypeParameterizedTestSuiteInfo as ConstructNodeU8<Ptr<string>, Ptr<TypeParameterizedTestSuiteInfo>, TreeNodeTypeParameterizedTestSuiteInfo, allocator<TreeNodeTypeParameterizedTestSuiteInfo>, string, TypeParameterizedTestSuiteInfo>: __construct_node(&self, __args: Ptr<string>, __args_2: Ptr<TypeParameterizedTestSuiteInfo>) -> unique_ptr_2<TreeNodeTypeParameterizedTestSuiteInfo, __tree_node_destructor<allocator<TreeNodeTypeParameterizedTestSuiteInfo>>> = Self::__construct_node_2::<string, TypeParameterizedTestSuiteInfo, Ptr<string>, Ptr<TypeParameterizedTestSuiteInfo>, TreeNodeTypeParameterizedTestSuiteInfo>);
#[cfg(feature = "unittests")]
rt::forward!(TreeExportSnapshot as ConstructNodeU8<Ptr<string>, Ptr<ExportSnapshot>, TreeNodeExportSnapshot, allocator<TreeNodeExportSnapshot>, Ptr<string>, ExportSnapshot>: __construct_node(&self, __args: Ptr<string>, __args_2: Ptr<ExportSnapshot>) -> unique_ptr_2<TreeNodeExportSnapshot, __tree_node_destructor<allocator<TreeNodeExportSnapshot>>> = Self::__construct_node_2::<Ptr<string>, ExportSnapshot, Ptr<string>, Ptr<ExportSnapshot>, TreeNodeExportSnapshot>);
#[cfg(feature = "cctest")]
rt::forward!(TreeSymbolInfo as ConstructNodeU8<Ptr<string>, Ptr<SymbolInfo>, TreeNodeSymbolInfo, allocator<TreeNodeSymbolInfo>, Ptr<string>, SymbolInfo>: __construct_node(&self, __args: Ptr<string>, __args_2: Ptr<SymbolInfo>) -> unique_ptr_2<TreeNodeSymbolInfo, __tree_node_destructor<allocator<TreeNodeSymbolInfo>>> = Self::__construct_node_2::<Ptr<string>, SymbolInfo, Ptr<string>, Ptr<SymbolInfo>, TreeNodeSymbolInfo>);
#[cfg(feature = "v8")]
rt::forward!(TreeU8ValueType as ConstructNodeU8<u8, i32, TreeNodeU8, allocator<TreeNodeU8>, Ptr<u8>, i32>: __construct_node(&self, __args: u8, __args_2: i32) -> unique_ptr_2<TreeNodeU8, __tree_node_destructor<allocator<TreeNodeU8>>> = Self::__construct_node_2::<Ptr<u8>, i32, u8, i32, TreeNodeU8>);
#[cfg(feature = "v8")]
rt::forward!(TreeU32U32Pair as ConstructNodeU8<u32, u32, TreeNodeU32U32, allocator<TreeNodeU32U32>, Ptr<u32>, u32>: __construct_node(&self, __args: u32, __args_2: u32) -> unique_ptr_2<TreeNodeU32U32, __tree_node_destructor<allocator<TreeNodeU32U32>>> = Self::__construct_node_2::<Ptr<u32>, u32, u32, u32, TreeNodeU32U32>);
#[cfg(feature = "v8")]
rt::forward!(TreeCompilationPriority as ConstructNodeU8<u32, CompilationPriority, TreeNodeCompilationPriority, allocator<TreeNodeCompilationPriority>, Ptr<u32>, CompilationPriority>: __construct_node(&self, __args: u32, __args_2: CompilationPriority) -> unique_ptr_2<TreeNodeCompilationPriority, __tree_node_destructor<allocator<TreeNodeCompilationPriority>>> = Self::__construct_node_2::<Ptr<u32>, CompilationPriority, u32, CompilationPriority, TreeNodeCompilationPriority>);
#[cfg(feature = "v8")]
rt::forward!(TreeUsizeUsizeValueType as ConstructNodeU8<usize, usize, TreeNodeUsizeUsize, allocator<TreeNodeUsizeUsize>, Ptr<usize>, Ptr<usize>>: __construct_node(&self, __args: usize, __args_2: usize) -> unique_ptr_2<TreeNodeUsizeUsize, __tree_node_destructor<allocator<TreeNodeUsizeUsize>>> = Self::__construct_node_2::<Ptr<usize>, Ptr<usize>, usize, usize, TreeNodeUsizeUsize>);

#[cfg(feature = "v8")]
impl<T: Copy>
    ConstructNodeU8<
        usize,
        CodeEntryMapInfo,
        TreeNodeCodeEntryMapInfo,
        allocator<TreeNodeCodeEntryMapInfo>,
        Ptr<usize>,
        T,
    > for TreeCodeEntryMapInfo
{
    #[inline(always)]
    unsafe fn __construct_node(
        &self,
        __args: usize,
        __args_2: CodeEntryMapInfo,
    ) -> unique_ptr_2<TreeNodeCodeEntryMapInfo, __tree_node_destructor<allocator<TreeNodeCodeEntryMapInfo>>> {
        TreeCodeEntryMapInfo::__construct_node_2::<Ptr<usize>, T, usize, CodeEntryMapInfo, TreeNodeCodeEntryMapInfo>(
            self, __args, __args_2,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(TreeI32MachineRepresentation as ConstructNodeU8<MachineRepresentation, i32, TreeNodeI32MachineRepresentation, allocator<TreeNodeI32MachineRepresentation>, MachineRepresentation, Ptr<i32>>: __construct_node(&self, __args: MachineRepresentation, __args_2: i32) -> unique_ptr_2<TreeNodeI32MachineRepresentation, __tree_node_destructor<allocator<TreeNodeI32MachineRepresentation>>> = Self::__construct_node_2::<MachineRepresentation, Ptr<i32>, MachineRepresentation, i32, TreeNodeI32MachineRepresentation>);
#[cfg(feature = "v8")]
rt::forward!(TreeNativeModuleWeakPtr as ConstructNodeU8<Ptr<NativeModuleCacheKey>, Ptr<nullopt_t>, __tree_node<ValueTypeNativeModule, PairNativeModuleCacheKeyConst>, allocator<__tree_node<ValueTypeNativeModule, PairNativeModuleCacheKeyConst>>, Ptr<NativeModuleCacheKey>, Ptr<nullopt_t>>: __construct_node(&self, __args: Ptr<NativeModuleCacheKey>, __args_2: Ptr<nullopt_t>) -> UniquePtrNativeModuleCacheKey = Self::__construct_node_2::<Ptr<NativeModuleCacheKey>, Ptr<nullopt_t>, Ptr<NativeModuleCacheKey>, Ptr<nullopt_t>, __tree_node<ValueTypeNativeModule, PairNativeModuleCacheKeyConst>>);
#[cfg(feature = "v8")]
rt::forward!(TreeLocation as ConstructNodeU8<Ptr<String16>, Ptr<unique_ptr<Location, default_delete<Location>>>, __tree_node<ValueTypeLocation, PairString16ConstLocation>, allocator<__tree_node<ValueTypeLocation, PairString16ConstLocation>>, Ptr<String16>, unique_ptr<Location, default_delete<Location>>>: __construct_node(&self, __args: Ptr<String16>, __args_2: Ptr<unique_ptr<Location, default_delete<Location>>>) -> UniquePtrString16ValueTypeLocation = Self::__construct_node_2::<Ptr<String16>, unique_ptr<Location, default_delete<Location>>, Ptr<String16>, Ptr<unique_ptr<Location, default_delete<Location>>>, __tree_node<ValueTypeLocation, PairString16ConstLocation>>);
#[cfg(feature = "cctest")]
rt::forward!(TreeCodeEventEntry as ConstructNode<Ptr<pair<Ptr<rt::c_void>, CodeEventEntry>>, unique_ptr_2<TreeNodeCodeEventEntry, __tree_node_destructor<allocator<TreeNodeCodeEventEntry>>>, pair<Ptr<rt::c_void>, CodeEventEntry>>: __construct_node(&self, __args: Ptr<pair<Ptr<rt::c_void>, CodeEventEntry>>) -> unique_ptr_2<TreeNodeCodeEventEntry, __tree_node_destructor<allocator<TreeNodeCodeEventEntry>>> = Self::__construct_node_void);
#[cfg(feature = "v8")]
rt::forward!(TreeTask as ConstructNodeU8<Ptr<f64>, Ptr<unique_ptr<Task, default_delete<Task>>>, __tree_node<ValueTypeTask, PairF64Const>, allocator<__tree_node<ValueTypeTask, PairF64Const>>, Ptr<f64>, unique_ptr<Task, default_delete<Task>>>: __construct_node(&self, __args: Ptr<f64>, __args_2: Ptr<unique_ptr<Task, default_delete<Task>>>) -> UniquePtrF64ValueType = Self::__construct_node_move::<Ptr<f64>, f64>);
#[cfg(feature = "mksnapshot")]
rt::forward!(TreeI32String as ConstructNodeU8<Ptr<Ptr<i8>>, Ptr<i32>, TreeNodeI32String, allocator<TreeNodeI32String>, Ptr<Ptr<i8>>, i32>: __construct_node(&self, __args: Ptr<Ptr<i8>>, __args_2: Ptr<i32>) -> unique_ptr_2<TreeNodeI32String, __tree_node_destructor<allocator<TreeNodeI32String>>> = Self::__construct_node_move::<Ptr<Ptr<i8>>, Ptr<i8>>);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    ConstructNodeU8<
        Ptr<usize>,
        Ptr<unique_ptr<T, default_delete<T>>>,
        __tree_node<
            __value_type<usize, unique_ptr<T, default_delete<T>>>,
            pair<usize, unique_ptr<T, default_delete<T>>>,
        >,
        allocator<
            __tree_node<
                __value_type<usize, unique_ptr<T, default_delete<T>>>,
                pair<usize, unique_ptr<T, default_delete<T>>>,
            >,
        >,
        U,
        unique_ptr<T, default_delete<T>>,
    >
    for __tree<
        __value_type<usize, unique_ptr<T, default_delete<T>>>,
        __map_value_compare<usize, pair<usize, unique_ptr<T, default_delete<T>>>, less<usize>>,
        allocator<pair<usize, unique_ptr<T, default_delete<T>>>>,
    >
where
    unique_ptr_2<
        __tree_node<
            __value_type<usize, unique_ptr<T, default_delete<T>>>,
            pair<usize, unique_ptr<T, default_delete<T>>>,
        >,
        __tree_node_destructor<
            allocator<
                __tree_node<
                    __value_type<usize, unique_ptr<T, default_delete<T>>>,
                    pair<usize, unique_ptr<T, default_delete<T>>>,
                >,
            >,
        >,
    >: rt::Destroy,
{
    #[inline(always)]
    unsafe fn __construct_node(
        &self,
        __args: Ptr<usize>,
        __args_2: Ptr<unique_ptr<T, default_delete<T>>>,
    ) -> unique_ptr_2<
        __tree_node<
            __value_type<usize, unique_ptr<T, default_delete<T>>>,
            pair<usize, unique_ptr<T, default_delete<T>>>,
        >,
        __tree_node_destructor<
            allocator<
                __tree_node<
                    __value_type<usize, unique_ptr<T, default_delete<T>>>,
                    pair<usize, unique_ptr<T, default_delete<T>>>,
                >,
            >,
        >,
    > {
        __tree::<
            __value_type<usize, unique_ptr<T, default_delete<T>>>,
            __map_value_compare<usize, pair<usize, unique_ptr<T, default_delete<T>>>, less<usize>>,
            allocator<pair<usize, unique_ptr<T, default_delete<T>>>>,
        >::__construct_node_move::<U, usize>(self, __args, __args_2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    ConstructNodeU8<
        Ptr<MachineRepresentation>,
        Ptr<vector<T, allocator<T>>>,
        __tree_node<
            __value_type<MachineRepresentation, vector<T, allocator<T>>>,
            pair<MachineRepresentation, vector<T, allocator<T>>>,
        >,
        allocator<
            __tree_node<
                __value_type<MachineRepresentation, vector<T, allocator<T>>>,
                pair<MachineRepresentation, vector<T, allocator<T>>>,
            >,
        >,
        Ptr<MachineRepresentation>,
        vector<T, allocator<T>>,
    >
    for __tree<
        __value_type<MachineRepresentation, vector<T, allocator<T>>>,
        __map_value_compare<
            MachineRepresentation,
            pair<MachineRepresentation, vector<T, allocator<T>>>,
            less<MachineRepresentation>,
        >,
        allocator<pair<MachineRepresentation, vector<T, allocator<T>>>>,
    >
where
    unique_ptr_2<
        __tree_node<
            __value_type<MachineRepresentation, vector<T, allocator<T>>>,
            pair<MachineRepresentation, vector<T, allocator<T>>>,
        >,
        __tree_node_destructor<
            allocator<
                __tree_node<
                    __value_type<MachineRepresentation, vector<T, allocator<T>>>,
                    pair<MachineRepresentation, vector<T, allocator<T>>>,
                >,
            >,
        >,
    >: rt::Destroy,
{
    #[inline(always)]
    unsafe fn __construct_node(
        &self,
        __args: Ptr<MachineRepresentation>,
        __args_2: Ptr<vector<T, allocator<T>>>,
    ) -> unique_ptr_2<
        __tree_node<
            __value_type<MachineRepresentation, vector<T, allocator<T>>>,
            pair<MachineRepresentation, vector<T, allocator<T>>>,
        >,
        __tree_node_destructor<
            allocator<
                __tree_node<
                    __value_type<MachineRepresentation, vector<T, allocator<T>>>,
                    pair<MachineRepresentation, vector<T, allocator<T>>>,
                >,
            >,
        >,
    > {
        __tree::<
            __value_type<MachineRepresentation, vector<T, allocator<T>>>,
            __map_value_compare<
                MachineRepresentation,
                pair<MachineRepresentation, vector<T, allocator<T>>>,
                less<MachineRepresentation>,
            >,
            allocator<pair<MachineRepresentation, vector<T, allocator<T>>>>,
        >::__construct_node_move::<Ptr<MachineRepresentation>, MachineRepresentation>(self, __args, __args_2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(TreeI32I32Allocator_2 as ConstructNodeU8<i32, i32, TreeNodeI32I32ValueType, allocator<TreeNodeI32I32ValueType>, Ptr<i32>, Ptr<i32>>: __construct_node(&self, __args: i32, __args_2: i32) -> unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>> = Self::__construct_node_i32);

#[cfg(feature = "v8")]
impl<T: Copy>
    ConstructNode<
        pair<T, usize>,
        unique_ptr_2<
            __tree_node<__value_type<T, usize>, pair<T, usize>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<T, usize>, pair<T, usize>>>>,
        >,
        pair<T, usize>,
    > for __tree<__value_type<T, usize>, __map_value_compare<T, pair<T, usize>, less<T>>, allocator<pair<T, usize>>>
where
    unique_ptr_2<
        __tree_node<__value_type<T, usize>, pair<T, usize>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<T, usize>, pair<T, usize>>>>,
    >: rt::Destroy,
{
    #[inline(always)]
    unsafe fn __construct_node(
        &self,
        __args: pair<T, usize>,
    ) -> unique_ptr_2<
        __tree_node<__value_type<T, usize>, pair<T, usize>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<T, usize>, pair<T, usize>>>>,
    > {
        __tree::<__value_type<T, usize>, __map_value_compare<T, pair<T, usize>, less<T>>, allocator<pair<T, usize>>>::__construct_node_pair::<pair<T, usize>>(self, __args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(TreeConstant as ConstructNode<Ptr<pair<i32, Constant>>, unique_ptr_2<TreeNodeConstant, __tree_node_destructor<allocator<TreeNodeConstant>>>, pair<i32, Constant>>: __construct_node(&self, __args: Ptr<pair<i32, Constant>>) -> unique_ptr_2<TreeNodeConstant, __tree_node_destructor<allocator<TreeNodeConstant>>> = Self::__construct_node_pair::<Ptr<pair<i32, Constant>>>);
#[cfg(feature = "v8")]
rt::forward!(TreeI32Isize as ConstructNode<Ptr<pair<pair<isize, isize>, i32>>, unique_ptr_2<TreeNodeI32Isize, __tree_node_destructor<allocator<TreeNodeI32Isize>>>, pair<pair<isize, isize>, i32>>: __construct_node(&self, __args: Ptr<pair<pair<isize, isize>, i32>>) -> unique_ptr_2<TreeNodeI32Isize, __tree_node_destructor<allocator<TreeNodeI32Isize>>> = Self::__construct_node_pair::<Ptr<pair<pair<isize, isize>, i32>>>);
#[cfg(feature = "builtins")]
rt::forward!(TreeBoolUsizePair as ConstructNode<Ptr<pair<pair<usize, usize>, bool>>, unique_ptr_2<TreeNodeBoolUsizePair, __tree_node_destructor<allocator<TreeNodeBoolUsizePair>>>, pair<pair<usize, usize>, bool>>: __construct_node(&self, __args: Ptr<pair<pair<usize, usize>, bool>>) -> unique_ptr_2<TreeNodeBoolUsizePair, __tree_node_destructor<allocator<TreeNodeBoolUsizePair>>> = Self::__construct_node_pair::<Ptr<pair<pair<usize, usize>, bool>>>);
#[cfg(feature = "v8")]
rt::forward!(TreeI32Usize as ConstructNode<pair<usize, i32>, unique_ptr_2<TreeNodeI32Usize, __tree_node_destructor<allocator<TreeNodeI32Usize>>>, pair<usize, i32>>: __construct_node(&self, __args: pair<usize, i32>) -> unique_ptr_2<TreeNodeI32Usize, __tree_node_destructor<allocator<TreeNodeI32Usize>>> = Self::__construct_node_pair::<pair<usize, i32>>);
#[cfg(feature = "v8")]
rt::forward!(TreeUsizePairUsize as ConstructNode<Ptr<pair<usize, pair<usize, Ptr<NativeModule>>>>, unique_ptr_2<TreeNodeUsizePairUsize, __tree_node_destructor<allocator<TreeNodeUsizePairUsize>>>, pair<usize, pair<usize, Ptr<NativeModule>>>>: __construct_node(&self, __args: Ptr<pair<usize, pair<usize, Ptr<NativeModule>>>>) -> unique_ptr_2<TreeNodeUsizePairUsize, __tree_node_destructor<allocator<TreeNodeUsizePairUsize>>> = Self::__construct_node_pair::<Ptr<pair<usize, pair<usize, Ptr<NativeModule>>>>>);
#[cfg(feature = "unittests")]
rt::forward!(TreeMachineRepresentation as ConstructNode<pair<InstructionOperand, MachineRepresentation>, unique_ptr_2<TreeNodeMachineRepresentation, __tree_node_destructor<allocator<TreeNodeMachineRepresentation>>>, pair<InstructionOperand, MachineRepresentation>>: __construct_node(&self, __args: pair<InstructionOperand, MachineRepresentation>) -> unique_ptr_2<TreeNodeMachineRepresentation, __tree_node_destructor<allocator<TreeNodeMachineRepresentation>>> = Self::__construct_node_pair::<pair<InstructionOperand, MachineRepresentation>>);
#[cfg(feature = "v8")]
rt::forward!(TreeProtocolPromiseHandler as ConstructNodeU8<Ptr<isize>, Ptr<Ptr<ProtocolPromiseHandler>>, __tree_node<ValueTypeProtocolPromiseHandler, PairIsizeConst>, allocator<__tree_node<ValueTypeProtocolPromiseHandler, PairIsizeConst>>, Ptr<isize>, Ptr<Ptr<ProtocolPromiseHandler>>>: __construct_node(&self, __args: Ptr<isize>, __args_2: Ptr<Ptr<ProtocolPromiseHandler>>) -> UniquePtrIsizeValueType = Self::__construct_node_3::<Ptr<isize>, Ptr<Ptr<ProtocolPromiseHandler>>, Ptr<ProtocolPromiseHandler>, allocator<__tree_node<ValueTypeProtocolPromiseHandler, PairIsizeConst>>>);

#[cfg(feature = "v8")]
impl<T: Copy>
    ConstructNodeU8<
        Ptr<usize>,
        Ptr<JitAllocation>,
        TreeNodeJitAllocation,
        StlAllocator<TreeNodeJitAllocation>,
        Ptr<usize>,
        T,
    > for TreeJitAllocation
{
    #[inline(always)]
    unsafe fn __construct_node(
        &self,
        __args: Ptr<usize>,
        __args_2: Ptr<JitAllocation>,
    ) -> unique_ptr_2<TreeNodeJitAllocation, __tree_node_destructor<StlAllocator<TreeNodeJitAllocation>>> {
        TreeJitAllocation::__construct_node_3::<Ptr<usize>, T, JitAllocation, StlAllocator<TreeNodeJitAllocation>>(
            self, __args, __args_2,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    ConstructNodeU8<Ptr<usize>, Ptr<Ptr<JitPage>>, TreeNodeJitPage, StlAllocator<TreeNodeJitPage>, T, Ptr<Ptr<JitPage>>>
    for TreeJitPage
{
    #[inline(always)]
    unsafe fn __construct_node(
        &self,
        __args: Ptr<usize>,
        __args_2: Ptr<Ptr<JitPage>>,
    ) -> unique_ptr_2<TreeNodeJitPage, __tree_node_destructor<StlAllocator<TreeNodeJitPage>>> {
        TreeJitPage::__construct_node_3::<T, Ptr<Ptr<JitPage>>, Ptr<JitPage>, StlAllocator<TreeNodeJitPage>>(
            self, __args, __args_2,
        )
    }
}

#[cfg(feature = "mksnapshot")]
rt::forward!(TreeI32String as ConstructNodeStr<i32, i32, pair<Ptr<i8>, i32>>: __construct_node(&self, __args: Ptr<pair<Ptr<i8>, i32>>) -> unique_ptr_2<TreeNodeI32String, __tree_node_destructor<allocator<TreeNodeI32String>>> = Self::__construct_node_string_value_type_i32_str);
#[cfg(feature = "unittests")]
rt::forward!(TreeI32String as ConstructNode<Ptr<pair<string, i32>>, unique_ptr_2<TreeNodeI32String, __tree_node_destructor<allocator<TreeNodeI32String>>>, pair<string, i32>>: __construct_node(&self, __args: Ptr<pair<string, i32>>) -> unique_ptr_2<TreeNodeI32String, __tree_node_destructor<allocator<TreeNodeI32String>>> = Self::__construct_node_string_value_type_i32_string);
#[cfg(feature = "torque_base")]
rt::forward!(TreeStringMapSourcePosition as ConstructNodePiecewiseConstructT<string, MapSourcePosition, tuple_1<Ptr<string>>>: __construct_node(&self, __args: Ptr<piecewise_construct_t>, __args_2: Ptr<tuple_1<Ptr<string>>>, __args_3: Ptr<tuple_0>) -> unique_ptr_2<TreeNodeStringMapSourcePosition, __tree_node_destructor<allocator<TreeNodeStringMapSourcePosition>>> = Self::__construct_node_tuple_tuple_2);
#[cfg(feature = "torque_base")]
rt::forward!(TreeSourceIdSet as ConstructNodePiecewiseConstructT<SourceId, SetSourceId, tuple_1<Ptr<SourceId>>>: __construct_node(&self, __args: Ptr<piecewise_construct_t>, __args_2: Ptr<tuple_1<Ptr<SourceId>>>, __args_3: Ptr<tuple_0>) -> unique_ptr_2<TreeNodeSourceIdSet, __tree_node_destructor<allocator<TreeNodeSourceIdSet>>> = Self::__construct_node_tuple_tuple_2);
#[cfg(feature = "torque_base")]
rt::forward!(TreePerFileStreams as ConstructNodePiecewiseConstructT<SourceId, PerFileStreams, tuple_1<Ptr<SourceId>>>: __construct_node(&self, __args: Ptr<piecewise_construct_t>, __args_2: Ptr<tuple_1<Ptr<SourceId>>>, __args_3: Ptr<tuple_0>) -> unique_ptr_2<TreeNodePerFileStreams, __tree_node_destructor<allocator<TreeNodePerFileStreams>>> = Self::__construct_node_tuple_tuple_2);
#[cfg(feature = "torque_base")]
rt::forward!(TreePublishDiagnosticsNotification as ConstructNodePiecewiseConstructT<SourceId, PublishDiagnosticsNotification, tuple_1<Ptr<SourceId>>>: __construct_node(&self, __args: Ptr<piecewise_construct_t>, __args_2: Ptr<tuple_1<Ptr<SourceId>>>, __args_3: Ptr<tuple_0>) -> unique_ptr_2<TreeNodePublishDiagnosticsNotification, __tree_node_destructor<allocator<TreeNodePublishDiagnosticsNotification>>> = Self::__construct_node_tuple_tuple_2);

impl<_Args0: Copy> ConstructNode<Ptr<pair<string, string>>, UniquePtrStringValueTypeString, _Args0>
    for TreeStringBasicStringString
where
    Ptr<pair<string, string>>: ConstructAtChunkSourceChunk<Ptr<pair<string, string>>, _Args0, 0, 0, false>,
{
    #[inline(always)]
    unsafe fn __construct_node(&self, __args: Ptr<pair<string, string>>) -> UniquePtrStringValueTypeString {
        TreeStringBasicStringString::__construct_node_string::<_Args0>(self, __args)
    }
}

impl<_Args0: Copy> ConstructNodeItem<Ptr<pair<string, string>>, UniquePtrStringValueTypeString, _Args0>
    for TreeStringBasicStringString
where
    Ptr<TreeNodeStringConst>: ConstructAtItem<
            allocator<TreeNodeStringConst>,
            Ptr<pair<string, string>>,
            Ptr<allocator<TreeNodeStringConst>>,
            _Args0,
        >,
{
    #[inline(always)]
    unsafe fn __construct_node(&self, __args: Ptr<pair<string, string>>) -> UniquePtrStringValueTypeString {
        TreeStringBasicStringString::__construct_node_string_2::<_Args0>(self, __args)
    }
}

#[cfg(feature = "samples")]
rt::forward!(TreeStringBasicStringString as ConstructNodePiecewiseConstructTString: __construct_node(&self, __args: Ptr<piecewise_construct_t>, __args_2: Ptr<tuple_1<Ptr<string>>>, __args_3: Ptr<tuple_0>) -> UniquePtrStringValueTypeString = Self::__construct_node_string_tuple_string_2);
#[cfg(feature = "benchmarks")]
rt::forward!(TreeStringBasicStringString as ConstructNodeString<Ptr<string>>: __construct_node(&self, __args: Ptr<string>, __args_2: Ptr<string>) -> UniquePtrStringValueTypeString = Self::__construct_node_string_3);
#[cfg(feature = "benchmarks")]
rt::forward!(TreeStringBasicStringString as ConstructNodeString<string>: __construct_node(&self, __args: Ptr<string>, __args_2: Ptr<string>) -> UniquePtrStringValueTypeString = Self::__construct_node_string_basic_string);
#[cfg(feature = "redline")]
rt::forward!(TreeStringConst as ConstructNodePiecewiseConstructTString: __construct_node(&self, __args: Ptr<piecewise_construct_t>, __args_2: Ptr<tuple_1<Ptr<string>>>, __args_3: Ptr<tuple_0>) -> UniquePtrStringValueTypeString = Self::__construct_node_string_move);
#[cfg(feature = "torque_base")]
rt::forward!(TreeExternMacro as ConstructNodePiecewiseConstructT<string, vector<Ptr<ExternMacro>, allocator<Ptr<ExternMacro>>>, tuple_1<Ptr<string>>>: __construct_node(&self, __args: Ptr<piecewise_construct_t>, __args_2: Ptr<tuple_1<Ptr<string>>>, __args_3: Ptr<tuple_0>) -> UniquePtrStringValueTypeExternMacro = Self::__construct_node_string_tuple_piecewise_construct_t);
#[cfg(feature = "torque_base")]
rt::forward!(TreeSymbolString as ConstructNodePiecewiseConstructT<string, Symbol, tuple_1<Ptr<string>>>: __construct_node(&self, __args: Ptr<piecewise_construct_t>, __args_2: Ptr<tuple_1<Ptr<string>>>, __args_3: Ptr<tuple_0>) -> unique_ptr_2<TreeNodeSymbolString, __tree_node_destructor<allocator<TreeNodeSymbolString>>> = Self::__construct_node_string_tuple_piecewise_construct_t);
#[cfg(feature = "torque_base")]
rt::forward!(TreeVisitResult as ConstructNodePiecewiseConstructT<string, VisitResult, tuple_1<Ptr<string>>>: __construct_node(&self, __args: Ptr<piecewise_construct_t>, __args_2: Ptr<tuple_1<Ptr<string>>>, __args_3: Ptr<tuple_0>) -> unique_ptr_2<TreeNodeVisitResult, __tree_node_destructor<allocator<TreeNodeVisitResult>>> = Self::__construct_node_string_tuple_piecewise_construct_t);
#[cfg(feature = "torque_base")]
rt::forward!(TreeJsonValue as ConstructNodePiecewiseConstructT<string, JsonValue, tuple_1<Ptr<string>>>: __construct_node(&self, __args: Ptr<piecewise_construct_t>, __args_2: Ptr<tuple_1<Ptr<string>>>, __args_3: Ptr<tuple_0>) -> unique_ptr_2<TreeNodeJsonValue, __tree_node_destructor<allocator<TreeNodeJsonValue>>> = Self::__construct_node_string_tuple_piecewise_construct_t);
rt::forward!(TreeUsizeString as ConstructNode<Ptr<pair<string, usize>>, unique_ptr_2<TreeNodeUsizeString, __tree_node_destructor<allocator<TreeNodeUsizeString>>>, pair<string, usize>>: __construct_node(&self, __args: Ptr<pair<string, usize>>) -> unique_ptr_2<TreeNodeUsizeString, __tree_node_destructor<allocator<TreeNodeUsizeString>>> = Self::__construct_node_string_pair);
#[cfg(feature = "unittests")]
rt::forward!(TreeCanonicalTypeIndex as ConstructNode<Ptr<pair<string, CanonicalTypeIndex>>, unique_ptr_2<TreeNodeCanonicalTypeIndex, __tree_node_destructor<allocator<TreeNodeCanonicalTypeIndex>>>, pair<string, CanonicalTypeIndex>>: __construct_node(&self, __args: Ptr<pair<string, CanonicalTypeIndex>>) -> unique_ptr_2<TreeNodeCanonicalTypeIndex, __tree_node_destructor<allocator<TreeNodeCanonicalTypeIndex>>> = Self::__construct_node_string_pair);
#[cfg(feature = "unittests")]
rt::forward!(TreeModule as ConstructNodeU8<Ptr<string>, Ptr<Global<Module>>, TreeNodeModule, allocator<TreeNodeModule>, Ptr<string>, Global<Module>>: __construct_node(&self, __args: Ptr<string>, __args_2: Ptr<Global<Module>>) -> unique_ptr_2<TreeNodeModule, __tree_node_destructor<allocator<TreeNodeModule>>> = Self::__construct_node_move_2::<Ptr<string>>);
#[cfg(feature = "unittests")]
rt::forward!(TreeUsizeMoveOnlyType as ConstructNodeU8<usize, Ptr<MoveOnlyType<usize>>, TreeNodeUsizeMoveOnlyType, allocator<TreeNodeUsizeMoveOnlyType>, Ptr<usize>, MoveOnlyType<usize>>: __construct_node(&self, __args: usize, __args_2: Ptr<MoveOnlyType<usize>>) -> unique_ptr_2<TreeNodeUsizeMoveOnlyType, __tree_node_destructor<allocator<TreeNodeUsizeMoveOnlyType>>> = Self::__construct_node_move_2::<usize>);
#[cfg(feature = "v8")]
rt::forward!(TreeNativeModuleWeakPtr as ConstructNodeU8<Ptr<NativeModuleCacheKey>, Ptr<optional<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule>>, __tree_node<ValueTypeNativeModule, PairNativeModuleCacheKeyConst>, allocator<__tree_node<ValueTypeNativeModule, PairNativeModuleCacheKeyConst>>, Ptr<NativeModuleCacheKey>, optional<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule>>: __construct_node(&self, __args: Ptr<NativeModuleCacheKey>, __args_2: Ptr<optional<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule>>) -> UniquePtrNativeModuleCacheKey = Self::__construct_node_move_2::<Ptr<NativeModuleCacheKey>>);
#[cfg(feature = "v8")]
rt::forward!(TreeOrderedStats as ConstructNode<Ptr<pair<string, OrderedStats>>, unique_ptr_2<TreeNodeOrderedStats, __tree_node_destructor<allocator<TreeNodeOrderedStats>>>, pair<string, OrderedStats>>: __construct_node(&self, __args: Ptr<pair<string, OrderedStats>>) -> unique_ptr_2<TreeNodeOrderedStats, __tree_node_destructor<allocator<TreeNodeOrderedStats>>> = Self::__construct_node_string_value_type_ordered_stats);
#[cfg(feature = "v8")]
rt::forward!(TreePhaseStats as ConstructNode<Ptr<pair<string, PhaseStats>>, unique_ptr_2<TreeNodePhaseStats, __tree_node_destructor<allocator<TreeNodePhaseStats>>>, pair<string, PhaseStats>>: __construct_node(&self, __args: Ptr<pair<string, PhaseStats>>) -> unique_ptr_2<TreeNodePhaseStats, __tree_node_destructor<allocator<TreeNodePhaseStats>>> = Self::__construct_node_string_value_type_phase_stats);
#[cfg(feature = "v8")]
rt::forward!(TreeI32U32 as ConstructNode<pair<u32, i32>, unique_ptr_2<TreeNodeI32U32, __tree_node_destructor<allocator<TreeNodeI32U32>>>, pair<u32, i32>>: __construct_node(&self, __args: pair<u32, i32>) -> unique_ptr_2<TreeNodeI32U32, __tree_node_destructor<allocator<TreeNodeI32U32>>> = Self::__construct_node_u32);
#[cfg(feature = "v8")]
rt::forward!(TreeU32U32Pair as ConstructNode<pair<u32, u32>, unique_ptr_2<TreeNodeU32U32, __tree_node_destructor<allocator<TreeNodeU32U32>>>, pair<u32, u32>>: __construct_node(&self, __args: pair<u32, u32>) -> unique_ptr_2<TreeNodeU32U32, __tree_node_destructor<allocator<TreeNodeU32U32>>> = Self::__construct_node_u32);
#[cfg(feature = "v8")]
rt::forward!(TreeWireBytesRef as ConstructNode<pair<u32, WireBytesRef>, unique_ptr_2<TreeNodeWireBytesRef, __tree_node_destructor<allocator<TreeNodeWireBytesRef>>>, pair<u32, WireBytesRef>>: __construct_node(&self, __args: pair<u32, WireBytesRef>) -> unique_ptr_2<TreeNodeWireBytesRef, __tree_node_destructor<allocator<TreeNodeWireBytesRef>>> = Self::__construct_node_u32);
#[cfg(feature = "v8")]
rt::forward!(TreeDefaultForegroundTaskRunner as ConstructNode<Ptr<pair<Ptr<Isolate>, shared_ptr<DefaultForegroundTaskRunner>>>, unique_ptr_2<TreeNodeDefaultForegroundTaskRunner, __tree_node_destructor<allocator<TreeNodeDefaultForegroundTaskRunner>>>, pair<Ptr<Isolate>, shared_ptr<DefaultForegroundTaskRunner>>>: __construct_node(&self, __args: Ptr<pair<Ptr<Isolate>, shared_ptr<DefaultForegroundTaskRunner>>>) -> unique_ptr_2<TreeNodeDefaultForegroundTaskRunner, __tree_node_destructor<allocator<TreeNodeDefaultForegroundTaskRunner>>> = Self::__construct_node_isolate);

#[cfg(feature = "v8")]
impl<T: Copy>
    ConstructNodeAstModuleRequest<
        pair<InstructionOperand, Ptr<T>>,
        TreeNodeAssessment,
        ZoneAllocator<TreeNodeAssessment>,
        pair<InstructionOperand, Ptr<T>>,
    > for TreeAssessment
{
    #[inline(always)]
    unsafe fn __construct_node(
        &self,
        __args: Ptr<pair<InstructionOperand, Ptr<T>>>,
    ) -> unique_ptr_2<TreeNodeAssessment, __tree_node_destructor<ZoneAllocator<TreeNodeAssessment>>> {
        TreeAssessment::__construct_node_instruction_operand::<T>(self, __args)
    }
}

pub trait FindLeafHigh<T>: Sized {
    unsafe fn __find_leaf_high(&self, __parent: Ptr<Ptr<__tree_end_node>>, __v: Ptr<T>) -> Ptr<Ptr<__tree_node_base>>;
}

impl<T: Copy> __tree<Ptr<T>, less<Ptr<T>>, allocator<Ptr<T>>> {
    pub unsafe fn __count_unique_ptr(&self, __k: Ptr<Ptr<T>>) -> usize {
        let mut rt_ = self.__root::<__tree_node<Ptr<T>, Ptr<T>>>();
        let comp = __lazy_synth_three_way_comparator_2::<less<Ptr<T>>, Ptr<T>>::new(self.value_comp());
        while !rt_.is_null() {
            let comp_res = comp.call(__k, rt_.__get_value());
            if comp_res.__less() {
                rt_ = __static_fancy_pointer_cast::<_, __tree_node<Ptr<T>, Ptr<T>>>(rt_.__left);
            } else if comp_res.__greater() {
                rt_ = __static_fancy_pointer_cast::<_, __tree_node<Ptr<T>, Ptr<T>>>(rt_.__right);
            } else {
                return 1;
            }
        }
        0
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeI32ZoneIntAllocator as CountUnique<i32>: __count_unique(&self, __k: Ptr<i32>) -> usize = Self::__count_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeOpIndexZoneAllocator as CountUnique<OpIndex>: __count_unique(&self, __k: Ptr<OpIndex>) -> usize = Self::__count_unique);
