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
use crate::include::v8_maybe::{Destroy, NewWithZone};
use crate::include::v8_platform::Task;
use crate::lib::{iterator, map, memory, set, utility};
use crate::lib::compare::Closure;
use crate::lib::functional::{LessVoid, less};
use crate::lib::map::{
    Assign, Assign_2, Begin, Begin_2, EmplaceMulti, EmplaceUniqueAstRawString, EmplaceUniqueIsolate, EmplaceUniqueMut,
    EmplaceUniquePiecewiseConstructT, EmplaceUniquePiecewiseConstructTCapture, EmplaceUniquePiecewiseConstructTMove,
    EmplaceUniquePiecewiseConstructTMove_2, EmplaceUniquePiecewiseConstructTMove_3,
    EmplaceUniquePiecewiseConstructTString, EmplaceUniquePiecewiseConstructT_2, EmplaceUniquePiecewiseConstructT_3,
    EmplaceUniquePiecewiseConstructT_4, EmplaceUniqueString, End, End_2, Erase, InsertRangeUniqueU32,
    LazySynthThreeWayComparatorI32I32Pair, LazySynthThreeWayComparatorI32I32Void,
    LazySynthThreeWayComparatorI8CharTraitsSyncPointState, LazySynthThreeWayComparatorMapValueCompare,
    LazySynthThreeWayComparatorMapValueComparePair, LazySynthThreeWayComparatorSyncPointState, MapUsizeString,
    MapValueCompareBoolU32, MapValueCompareBoolUsize, MapValueCompareI32I32, MapValueCompareI32U32,
    MapValueCompareI32UnorderedSetI32, MapValueCompareI32Usize, MapValueCompareI8CharTraitsI32String,
    MapValueCompareI8CharTraitsI32VectorString, MapValueCompareI8CharTraitsStringBasicString,
    MapValueCompareI8CharTraitsStringConst, MapValueCompareI8CharTraitsStringMapI8,
    MapValueCompareI8CharTraitsStringView, MapValueCompareI8CharTraitsTimeTicksString,
    MapValueCompareI8CharTraitsUsizePairString, MapValueCompareI8CharTraitsUsizeString,
    MapValueCompareI8UniqueArrayU32, MapValueCompareIsizeIsize, MapValueCompareStringI32, MapValueCompareStringU32,
    MapValueCompareU32F64, MapValueCompareU32I32, MapValueCompareU32PairU32U8, MapValueCompareU32U32,
    MapValueCompareU32Usize, MapValueCompareU8PtrPtr, MapValueCompareU8U8, MapValueCompareUsizeI32,
    MapValueCompareUsizeUsizeLess, MapValueCompareUsizeUsizePairBool, MapValueCompareUsizeUsizePairU32,
    MapValueCompareWasmCodePointerUsize, Size, UpperBoundUnique, UpperBoundUniqueVoid, __map_iterator,
    __map_value_compare, swap,
};
use crate::lib::memory::{
    AllocatorIsize, AllocatorStringPairUsize, AllocatorUsizePairBool, AllocatorUsizePairU32, ConstructAt,
    ConstructAtI32Pair, ConstructAtI32PiecewiseConstructT, ConstructWithNaCopyAssignable,
    ConstructWithNaPiecewiseConstructT, ConstructWithNaString, ConstructWithNaWrapperTypeInfo, ConstructWithP,
    UniquePtrI32VectorDefaultDelete, UniquePtrRegionAllocatorRegion, UniquePtrStringTreeNode,
    UniquePtrStringValueTypeSyncPointState, UniquePtrU16Allocator, __construct_at_ptr_value_type, __construct_at_ref_3,
    __construct_at_ref_tree_node, __construct_at_ref_tree_node_2, __construct_at_ref_value_type,
    __construct_at_ref_value_type_pair, __construct_at_ref_value_type_pair_2, __construct_at_string_value_type,
    __construct_at_string_value_type_move, __construct_at_string_value_type_move_2,
    __construct_at_string_value_type_move_3, __construct_at_string_value_type_tree_node, __construct_at_tree_node,
    __construct_at_tree_node_2, __construct_at_tree_node_4, __construct_at_u32_value_type,
    __construct_at_value_type_allocator_tuple_move_tuple, __construct_at_value_type_allocator_tuple_tuple_4,
    __construct_at_value_type_allocator_value_type_move, __static_fancy_pointer_cast, __static_fancy_pointer_cast_2,
    allocator, allocator_traits, default_delete, pointer_traits, shared_ptr, unique_ptr, unique_ptr_2, weak_ptr,
};
use crate::lib::optional::{nullopt_t, optional_2};
use crate::lib::set::{
    ConstructCopy, CountUnique, EmplaceHintUnique, EmplaceHintUniqueI32, EmplaceUnique, EmplaceUniqueAstModuleRequest,
    EmplaceUniqueI32, EmplaceUniqueU32, EraseUnique, Find, FindIsize, InsertRangeUnique,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{tuple, tuple_0, tuple_1, tuple_1_2};
use crate::lib::type_traits::{__as_transparent, __as_transparent_less, false_type};
use crate::lib::unordered_set::UnorderedSetI32EqualTo;
use crate::lib::utility::{
    CallWithLhs, CallWithT, Cmp, NewPiecewiseConstructTI32, PairAddressRegion, PairF64Const, PairF64ValueType,
    PairI32TreeIterator, PairI32ValueTypeI32, PairRegionAllocatorRegionTreeIterator,
    PairStringBasicStringSyncPointState, PairStringValueTypeSyncPointState, PairU16TreeIterator, PairU32TreeIterator,
    PairU32ValueTypeBool, PairU32ValueTypeI8, PairU32ValueTypeU32, PairU8ValueType, PairUsizeConstUsize,
    PairUsizeValueTypeU32, PairUsizeValueTypeUsize, PairVoidPtr, TryKeyExtractionImpl, TryKeyExtractionImplWithArg1,
    TryKeyExtractionImplWithPc, __default_three_way_comparator, __default_three_way_comparator_2,
    __eager_compare_result, __lazy_compare_result, __lazy_synth_three_way_comparator,
    __lazy_synth_three_way_comparator_2, __priority_tag_1, __try_key_extraction_2, __try_key_extraction_3,
    __try_key_extraction_closure_i32, __try_key_extraction_closure_string,
    __try_key_extraction_emplace_unique_closure_emplace_unique_closure, __try_key_extraction_i32,
    __try_key_extraction_region_allocator_region, __try_key_extraction_tuple_2, pair, piecewise_construct_t, swap_mut,
};
use crate::lib::vector::{VectorI8UniqueArray, VectorU32PairU8, vector};
use crate::opaque::{ValueTypeSyncPointState, ValueTypeTask, ValueTypeUsize, __value_type};
use crate::src::base::address_region::{AddressRegion, StartAddressLess};
use crate::src::base::growing_circular_queue::{Allocate, Deallocate};
use crate::src::base::iterator::Dec;
use crate::src::base::lazy_instance::Construct;
use crate::src::base::platform::time::TimeTicks;
use crate::src::base::region_allocator::{AddressEndOrder, RegionAllocatorRegion, SizeAddressOrder};
use crate::src::base::small_map::Inc;
use crate::src::common::globals::WasmCodePointer;
use crate::src::handles::handles::Handle;
use crate::src::heap::memory_pool::ConstructMove;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory;
use rt::offset_of;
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
use crate::lib::memory::AllocatorWorkerTreeNode;
#[cfg(feature = "shell")]
use crate::lib::utility::{
    PairIsolateConstFunction, PairStringPairConstCachedData, PairStringPairConstModule, PairStringPairConstObject,
    PairWorkerConst, PairWorkerValueType,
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
use crate::lib::memory::AllocatorI32DevToolsSession;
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
    MapValueCompareI8CharTraitsJsonValueString, MapValueCompareI8CharTraitsJsonValueVoid,
    MapValueCompareI8CharTraitsLocalValueString, MapValueCompareI8CharTraitsSourceIdString,
    MapValueCompareI8CharTraitsSourcePositionString, MapValueCompareI8CharTraitsStringMapI8_2,
    MapValueCompareI8CharTraitsSymbolString, MapValueCompareI8CharTraitsVisitResultString,
    MapValueComparePerFileStreamsSourceId, MapValueComparePublishDiagnosticsNotificationSourceId,
    MapValueCompareSourceIdSourceId, MapValueCompareSourcePositionSourceId, MapValueCompareStringDefinitionLocation,
    MapValueCompareStringExternMacro, MapValueCompareSymbolFn,
};
#[cfg(feature = "torque_base")]
use crate::lib::memory::{
    AllocatorStringPairAnnotationParameter, UniquePtrCppInclude, UniquePtrSourceIdTreeNode, __construct_at_source_id,
};
#[cfg(feature = "torque_base")]
use crate::lib::set::SetSourceId;
#[cfg(feature = "torque_base")]
use crate::lib::utility::{
    PairCppIncludeTreeIterator, PairI32ConstInstanceTypeTree, PairInstanceTypeTree, PairItemTreeIterator,
    PairSourceIdConst, PairSourceIdTreeIterator, PairStringBasicStringExternMacro, PairTypeTreeIterator,
    __try_key_extraction_source_id, __try_key_extraction_string_tuple, __try_key_extraction_tuple_3,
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
    LazySynthThreeWayComparatorInterpreterStateKey, MapValueCompareBlockI32, MapValueCompareConstantI32,
    MapValueCompareI32MachineRepresentation, MapValueCompareI32MoveOnlyTypeI32, MapValueCompareI32UseCounterFeature,
    MapValueCompareI8ArrayShuffleKey, MapValueCompareI8CharTraitsCanonicalTypeIndexString,
    MapValueCompareI8CharTraitsCapturedOperationString, MapValueCompareI8CharTraitsExportSnapshotString,
    MapValueCompareI8CharTraitsModuleString, MapValueCompareI8CharTraitsValueString, MapValueCompareInstruction,
    MapValueCompareInterpreterStateKeyInterpreterStateKey, MapValueCompareInterpreterStateKeyVoid,
    MapValueCompareMachineRepresentation, MapValueCompareMutablePageI32, MapValueCompareStringCrashKeyId,
    MapValueCompareUsizeMoveOnlyTypeUsize, MapValueCompareValue,
};
#[cfg(feature = "unittests")]
use crate::lib::memory::AllocatorShuffleKey;
#[cfg(feature = "unittests")]
use crate::lib::utility::{
    PairI32ValueTypeBlock, PairI32ValueTypeMutablePage, PairInterpreterStateKey,
    PairMachineRepresentationConstAllocatedOperand, PairMachineRepresentationConstConstantOperand,
    PairMachineRepresentationValueTypeAllocatedOperand, PairMachineRepresentationValueTypeConstantOperand,
    PairMachineRepresentationValueTypeI32, PairStringBasicStringGcHistogram, PairUseCounterFeatureValueType,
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
    EmplaceUniquePiecewiseConstructTCodeAssemblerVariableImpl, LazySynthThreeWayComparatorJitPageUsizeConst,
    LazySynthThreeWayComparatorJitPageVoid, LazySynthThreeWayComparatorNodeVariable, LazySynthThreeWayComparatorTree,
    LazySynthThreeWayComparatorU32Vector, MapConstIteratorAssessment, MapIteratorJitAllocation,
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
    MapValueCompareI8CharTraitsPhaseStatsString, MapValueCompareInductionVariableI32,
    MapValueCompareInlinedAllocationInlinedAllocation, MapValueCompareInliningTreeU32,
    MapValueCompareInstructionOperand, MapValueCompareInt32ConstantI32, MapValueCompareIntPtrConstantIsize,
    MapValueCompareJitAllocationUsize, MapValueCompareJitPageUsize, MapValueCompareJumpInfoI32,
    MapValueCompareMapRefZoneCompactSetNode, MapValueCompareMapRefZoneVectorMapRef,
    MapValueCompareMigrateMovesDummyMoveKey, MapValueCompareMovableLabelU32, MapValueCompareNameMapU32,
    MapValueCompareNodeBasicBlock, MapValueCompareNodeImplComparator, MapValueCompareNodeObservationU32,
    MapValueCompareNodePersistentMapI32, MapValueCompareNodePersistentMapNodeFieldInfo,
    MapValueCompareNodePersistentMapNodeFieldOrElementValue, MapValueCompareNodePersistentMapU32,
    MapValueCompareNodeUseValueNode, MapValueCompareNodeVariable, MapValueCompareNodeVectorNode,
    MapValueCompareNodeVoidVariable, MapValueCompareOpIndexOpIndex, MapValueCompareOsrScopeStateI32,
    MapValueComparePageMemoryRegionStr, MapValueComparePerContextDataI32, MapValueComparePhiMapValueI32,
    MapValueCompareRangeStackUsize, MapValueCompareRangeValueNode, MapValueCompareRootConstantRootIndex,
    MapValueCompareScriptI32, MapValueCompareSmiConstantI32, MapValueCompareSmiSmi,
    MapValueCompareSourceTextModuleDescriptorEntryAstRawString,
    MapValueCompareSourceTextModuleDescriptorEntryAstRawStringComparer,
    MapValueCompareSourceTextModuleDescriptorEntryAstRawStringComparer_2, MapValueCompareStackSegmentI32,
    MapValueCompareString16I32F64, MapValueCompareString16I32I32, MapValueCompareTaggedIndexConstantI32,
    MapValueCompareTrustedConstantHeapObjectRef, MapValueCompareU32PairU32CallTargetVector, MapValueCompareU32Vector,
    MapValueCompareUint32ConstantU32, MapValueCompareUsePositionInstructionOperand, MapValueCompareUsizeMoveKey,
    MapValueCompareUsizeNodeBranchCondition, MapValueCompareUsizeNodeNodeWithType, MapValueCompareUsizeOpIndex,
    MapValueCompareUsizePairUsize, MapValueCompareUsizeZone, MapValueCompareV8InspectorSessionImplI32,
    MapValueCompareWasmCodeUsize, MapValueCompareWasmCompileControlsIsolate, MapValueCompareWireBytesRefU32,
};
#[cfg(feature = "v8")]
use crate::lib::memory::{
    AllocatorAccessorPairTagged, AllocatorI32PairF64, AllocatorI32PairI32String16, AllocatorNativeModule,
    AllocatorUsize, __construct_at_instruction_operand_value_type,
};
#[cfg(feature = "v8")]
use crate::lib::optional::OptionalMoveBaseNativeModule;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::measunit::MeasureUnit;
#[cfg(feature = "v8")]
use crate::lib::utility::{
    PairAstModuleRequestTreeIterator, PairAstRawStringTreeIterator, PairAstRawStringTreeIterator_2,
    PairBasicBlockValueType, PairBlockTreeIterator, PairCodeAssemblerVariableImplConst,
    PairCodeAssemblerVariableImplTreeIterator, PairCodeAssemblerVariableImplValueType,
    PairCodeAssemblerVariableImplValueTypeVector, PairHeapObjectHeaderTreeIterator, PairHeapObjectRefHeapConstant,
    PairHeapObjectRefTrustedConstant, PairI32ValueTypeBasicBlock, PairI32ValueTypeBytecodeGraphBuilderEnvironment,
    PairI32ValueTypeContextScopeInfo, PairI32ValueTypeInductionVariable, PairI32ValueTypeInt32Constant,
    PairI32ValueTypeJumpInfo, PairI32ValueTypeOsrScopeState, PairI32ValueTypePhiMapValue, PairI32ValueTypeSmiConstant,
    PairI32ValueTypeStackSegment, PairI32ValueTypeTaggedIndexConstant, PairI32ValueTypeV8InspectorSessionImpl,
    PairInlinedAllocationTreeIterator, PairInstructionOperandPtr, PairInstructionOperandTreeIterator,
    PairInstructionOperandValueTypeAssessment, PairInstructionOperandValueTypeI32, PairIsizeConst,
    PairIsizeValueTypeIntPtrConstant, PairIsizeValueTypeProtocolPromiseHandler, PairIsolateTreeIteratorHeadAndTail,
    PairIsolateTreeIteratorWasmCompileControls, PairJSInliningHeuristicCandidateTreeIterator, PairLabelConst,
    PairMoveKeyMigrateMovesDummy, PairMoveKeyUsize, PairNativeModuleCacheKeyConst, PairNativeModuleCacheKeyValueType,
    PairNodeTreeIterator, PairNodeValueTypeFieldInfo, PairNodeValueTypeFieldInfo_2,
    PairNodeValueTypeFieldOrElementValue, PairNodeValueTypeNodeVector, PairOpIndexConst, PairOpIndexTreeIterator,
    PairOpIndexValueTypeOpIndex, PairOpIndexValueTypeUsize, PairPropertyKeyTreeIterator, PairRootIndex,
    PairRpoNumberTreeIterator, PairRpoNumberValueTypeBlockAssessments, PairSlotKindConst, PairSlotKindValueType,
    PairSmiValueType, PairStrValueType, PairString16ConstDisassemblyCollectorImpl, PairString16ConstLocation,
    PairString16TreeIterator, PairString16ValueTypeLocation, PairStringBasicStringCalendar,
    PairStringBasicStringDateTimePatternGenerator, PairStringBasicStringSimpleDateFormat,
    PairTopLevelLiveRangeAllocatedOperand, PairTopLevelLiveRangeChooseOneOfTwoPredecessorStatesDummy,
    PairTopLevelLiveRangeComputeStateFromManyPredecessorsVote, PairTopLevelLiveRangeI32,
    PairU32ValueTypeCompilationPriority, PairU32ValueTypeMovableLabel, PairU32ValueTypeNodeObservation,
    PairU32ValueTypeUint32Constant, PairUsizeConstAllocationNode, PairUsizeConstWasmCode,
    PairUsizeValueTypeAllocationNode, PairUsizeValueTypeFloat64Constant, PairUsizeValueTypeHeapConstant,
    PairUsizeValueTypeHoleyFloat64Constant, PairUsizeValueTypeJitAllocation, PairUsizeValueTypeJitPage,
    PairUsizeValueTypeWasmCodePtr, PairUsizeValueTypeWasmCodeUniquePtr, PairValueNodeTreeIterator,
    PairValueNodeTupleTreeIterator, PairValueNodeValueTypeBoundsCheckInfo, PairValueNodeValueTypeNodeUse,
    PairVariableValueType, PairVoidValueTypeHeadAndTail, PairZoneObject, __try_key_extraction_closure_capture,
    __try_key_extraction_closure_jit_page, __try_key_extraction_closure_u32,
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
use crate::src::ast::{ast, variables};
#[cfg(feature = "v8")]
use crate::src::ast::ast::{
    BinaryOperation, CaseClause, Conditional, ConditionalChain, Expression, FunctionLiteral, IfStatement,
    IterationStatement, JumpStatement, NaryOperation, Suspend, SwitchStatement, Throw, TryCatchStatement,
    TryFinallyStatement,
};
#[cfg(feature = "v8")]
use crate::src::ast::ast_source_ranges::{
    AstNodeSourceRanges, BinaryOperationSourceRanges, BlockSourceRanges, CaseClauseSourceRanges,
    ConditionalChainSourceRanges, ConditionalSourceRanges, ExpressionSourceRanges, FunctionLiteralSourceRanges,
    IfStatementSourceRanges, IterationStatementSourceRanges, JumpStatementSourceRanges, NaryOperationSourceRanges,
    SuspendSourceRanges, SwitchStatementSourceRanges, ThrowSourceRanges, TryCatchStatementSourceRanges,
    TryFinallyStatementSourceRanges,
};
#[cfg(feature = "v8")]
use crate::src::ast::ast_value_factory::AstRawString;
#[cfg(feature = "v8")]
use crate::src::ast::modules::{AstModuleRequest, ModuleRequestComparer, SourceTextModuleDescriptorEntry};
#[cfg(feature = "v8")]
use crate::src::base::vector::{ConstVector, Vector};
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
    ChooseOneOfTwoPredecessorStatesDummy, ComputeStateFromManyPredecessorsVote, LiveRange, PhiMapValue,
    TopLevelLiveRange, UnhandledLiveRangeOrdering, UsePosition,
};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::register_allocator_verifier::{
    Assessment, BlockAssessments, DelayedAssessments, FinalAssessment, OperandAsKeyLess, PendingAssessment,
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
use crate::src::copies::lib::memory::__construct_at_piecewise_construct_t_capture;
#[cfg(feature = "v8")]
use crate::src::copies::lib::tuple::TupleValueNode;
#[cfg(feature = "v8")]
use crate::src::diagnostics::compilation_statistics::{OrderedStats, PhaseStats};
#[cfg(feature = "v8")]
use crate::src::execution::isolate;
#[cfg(feature = "v8")]
use crate::src::execution::futex_emulation::HeadAndTail;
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
use crate::src::maglev::maglev_pre_regalloc_codegen_processors::LiveRangeAndNextUseProcessorNodeUse;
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
use crate::src::profiler::sampling_heap_profiler::AllocationNode;
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_ast::{Capture, CharacterClassStringLess, Tree};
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
    ZoneAllocatorSourceTextModuleTreeNode, ZoneAllocatorStoreOp, ZoneAllocatorU32, ZoneIntAllocator,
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
use crate::lib::array::array;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::iterator::__wrap_iter;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::map::MapU32I32Allocator;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{
    ConstructWithNa, ConstructWithNaFn, UniquePtrStringValueTypeString, __construct_at_2, __construct_at_6,
    __construct_at_ptr_ptr_4, __construct_at_ref_tuple_i32, __construct_at_tree_node_3,
    __construct_at_value_type_allocator_value_type,
};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::utility::{
    CallWithKeyBuiltinPointerType, CallWithKeyString, CallWithKeyStringPiecewiseConstructT, CallWithKeyType,
    PairI32ValueTypeU32, PairStringTreeIterator, PairStringValueTypeTimeTicks, PairStringViewValueType,
    PairUsizeValueTypeBool,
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
use crate::lib::memory::UniquePtrNodeTreeNodeAllocator;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::machine_type::MachineRepresentation;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::source_position_table::PositionTableEntry;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::backend::instruction::{CompareOperandModuloType, Constant, ConstantOperand, Instruction};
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
pub unsafe fn __tree_is_left_child(__x: *mut __tree_node_base) -> bool { __x == (*(*__x).__parent).__left }

/// Returns:  pointer to the left-most node under __x.
#[inline]
pub unsafe fn __tree_min(mut __x: *mut __tree_node_base) -> *mut __tree_node_base {
    while !(*__x).base.__left.is_null() {
        __x = (*__x).base.__left;
    }
    __x
}

/// Returns:  pointer to the right-most node under __x.
#[inline]
pub unsafe fn __tree_max(mut __x: *mut __tree_node_base) -> *mut __tree_node_base {
    while !(*__x).__right.is_null() {
        __x = (*__x).__right;
    }
    __x
}

/// Returns:  pointer to the next in-order node after __x.
pub unsafe fn __tree_next(mut __x: *mut __tree_node_base) -> *mut __tree_node_base {
    if !(*__x).__right.is_null() {
        return __tree_min((*__x).__right);
    }
    while !__tree_is_left_child(__x) {
        __x = __tree_node_base::__parent_unsafe(__x);
    }
    __tree_node_base::__parent_unsafe(__x)
}

/// __tree_next_iter and __tree_prev_iter implement iteration through the tree. The order is as follows:
/// left sub-tree -> node -> right sub-tree. When the right-most node of a sub-tree is reached, we walk up the tree until
/// we find a node where we were in the left sub-tree. We are _always_ in a left sub-tree, since the __end_node_ points
/// to the actual root of the tree through a __left_ pointer. Incrementing the end() pointer is UB, so we can assume that
/// never happens.
#[inline]
pub unsafe fn __tree_next_iter(mut __x: *mut __tree_node_base) -> *mut __tree_end_node {
    if !(*__x).__right.is_null() {
        return __static_fancy_pointer_cast::<__tree_node_base, __tree_end_node>(__tree_min((*__x).__right));
    }
    while !__tree_is_left_child(__x) {
        __x = __tree_node_base::__parent_unsafe(__x);
    }
    __static_fancy_pointer_cast_2::<__tree_end_node>((*__x).__parent)
}

/// Returns:  pointer to the previous in-order node before __x.
/// Note: __x may be the end node.
#[inline]
pub unsafe fn __tree_prev_iter(__x: *mut __tree_end_node) -> *mut __tree_node_base {
    if !(*__x).__left.is_null() {
        return __tree_max((*__x).__left);
    }
    let mut xx = __static_fancy_pointer_cast::<__tree_end_node, __tree_node_base>(__x);
    while __tree_is_left_child(xx) {
        xx = __tree_node_base::__parent_unsafe(xx);
    }
    __tree_node_base::__parent_unsafe(xx)
}

/// Effects:  Makes __x->__right_ the subtree root with __x as its left child
///           while preserving in-order order.
pub unsafe fn __tree_left_rotate(__x: *mut __tree_node_base) {
    let y = (*__x).__right;
    (*__x).__right = (*y).base.__left;
    if !(*__x).__right.is_null() {
        __tree_node_base::__set_parent((*__x).__right, __x);
    }
    (*y).__parent = (*__x).__parent;
    if __tree_is_left_child(__x) {
        (*(*__x).__parent).__left = y;
    } else {
        (*__tree_node_base::__parent_unsafe(__x)).__right = y;
    }
    (*y).base.__left = __x;
    __tree_node_base::__set_parent(__x, y);
}

/// Effects:  Makes __x->__left_ the subtree root with __x as its right child
///           while preserving in-order order.
pub unsafe fn __tree_right_rotate(__x: *mut __tree_node_base) {
    let y = (*__x).base.__left;
    (*__x).base.__left = (*y).__right;
    if !(*__x).base.__left.is_null() {
        __tree_node_base::__set_parent((*__x).base.__left, __x);
    }
    (*y).__parent = (*__x).__parent;
    if __tree_is_left_child(__x) {
        (*(*__x).__parent).__left = y;
    } else {
        (*__tree_node_base::__parent_unsafe(__x)).__right = y;
    }
    (*y).__right = __x;
    __tree_node_base::__set_parent(__x, y);
}

/// Effects:  Rebalances __root after attaching __x to a leaf.
/// Precondition:  __x has no children.
///                __x == __root or == a direct or indirect child of __root.
///                If __x were to be unlinked from __root (setting __root to
///                  nullptr if __root == __x), __tree_invariant(__root) == true.
/// Postcondition: __tree_invariant(end_node->__left_) == true.  end_node->__left_
///                may be different than the value passed in as __root.
pub unsafe fn __tree_balance_after_insert(__root: *mut __tree_node_base, mut __x: *mut __tree_node_base) {
    (*__x).__is_black = __x == __root;
    while __x != __root && !(*__tree_node_base::__parent_unsafe(__x)).__is_black {
        // __x->__parent_ != __root because __x->__parent_->__is_black == false
        if __tree_is_left_child(__tree_node_base::__parent_unsafe(__x)) {
            let y = (*__tree_node_base::__parent_unsafe(__tree_node_base::__parent_unsafe(__x))).__right;
            if !y.is_null() && !(*y).__is_black {
                __x = __tree_node_base::__parent_unsafe(__x);
                (*__x).__is_black = true;
                __x = __tree_node_base::__parent_unsafe(__x);
                (*__x).__is_black = __x == __root;
                (*y).__is_black = true;
            } else {
                if !__tree_is_left_child(__x) {
                    __x = __tree_node_base::__parent_unsafe(__x);
                    __tree_left_rotate(__x);
                }
                __x = __tree_node_base::__parent_unsafe(__x);
                (*__x).__is_black = true;
                __x = __tree_node_base::__parent_unsafe(__x);
                (*__x).__is_black = false;
                __tree_right_rotate(__x);
                break;
            }
        } else {
            let y = (*(*__tree_node_base::__parent_unsafe(__x)).__parent).__left;
            if !y.is_null() && !(*y).__is_black {
                __x = __tree_node_base::__parent_unsafe(__x);
                (*__x).__is_black = true;
                __x = __tree_node_base::__parent_unsafe(__x);
                (*__x).__is_black = __x == __root;
                (*y).__is_black = true;
            } else {
                if __tree_is_left_child(__x) {
                    __x = __tree_node_base::__parent_unsafe(__x);
                    __tree_right_rotate(__x);
                }
                __x = __tree_node_base::__parent_unsafe(__x);
                (*__x).__is_black = true;
                __x = __tree_node_base::__parent_unsafe(__x);
                (*__x).__is_black = false;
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
pub unsafe fn __tree_remove(mut __root: *mut __tree_node_base, __z: *mut __tree_node_base) {
    // __z will be removed from the tree.  Client still needs to destruct/deallocate it
    // __y is either __z, or if __z has two children, __tree_next(__z).
    // __y will have at most one child.
    // __y will be the initial hole in the tree (make the hole at a leaf)
    let y: *mut __tree_node_base =
        if (*__z).base.__left.is_null() || (*__z).__right.is_null() { __z } else { __tree_next(__z) };
    // __x is __y's possibly null single child
    let mut x: *mut __tree_node_base = if !(*y).base.__left.is_null() { (*y).base.__left } else { (*y).__right };
    // __w is __x's possibly null uncle (will become __x's sibling)
    let mut w: *mut __tree_node_base = std::ptr::null_mut::<__tree_node_base>();
    // link __x to __y's parent, and find __w
    if !x.is_null() {
        (*x).__parent = (*y).__parent;
    }
    if __tree_is_left_child(y) {
        (*(*y).__parent).__left = x;
        if y != __root {
            w = (*__tree_node_base::__parent_unsafe(y)).__right;
        } else {
            __root = x; // __w == nullptr
        }
    } else {
        (*__tree_node_base::__parent_unsafe(y)).__right = x;
        // __y can't be root if it is a right child
        w = (*(*y).__parent).__left;
    }
    let removed_black = (*y).__is_black;
    // If we didn't remove __z, do so now by splicing in __y for __z,
    //    but copy __z's color.  This does not impact __x or __w.
    if y != __z {
        // __z->__left_ != nulptr but __z->__right_ might == __x == nullptr
        (*y).__parent = (*__z).__parent;
        if __tree_is_left_child(__z) {
            (*(*y).__parent).__left = y;
        } else {
            (*__tree_node_base::__parent_unsafe(y)).__right = y;
        }
        (*y).base.__left = (*__z).base.__left;
        __tree_node_base::__set_parent((*y).base.__left, y);
        (*y).__right = (*__z).__right;
        if !(*y).__right.is_null() {
            __tree_node_base::__set_parent((*y).__right, y);
        }
        (*y).__is_black = (*__z).__is_black;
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
            (*x).__is_black = true;
        } else {
            //  Else __x isn't root, and is "doubly black", even though it may
            //     be null.  __w can not be null here, else the parent would
            //     see a black height >= 2 on the __x side and a black height
            //     of 1 on the __w side (__w must be a non-null black or a red
            //     with a non-null black child).
            loop {
                // if x is left child
                if !__tree_is_left_child(w) {
                    if !(*w).__is_black {
                        (*w).__is_black = true;
                        (*__tree_node_base::__parent_unsafe(w)).__is_black = false;
                        __tree_left_rotate(__tree_node_base::__parent_unsafe(w));
                        // __x is still valid
                        // reset __root only if necessary
                        if __root == (*w).base.__left {
                            __root = w;
                        }
                        // reset sibling, and it still can't be null
                        w = (*(*w).base.__left).__right;
                    }
                    // __w->__is_black_ is now true, __w may have null children
                    // __w has a red child
                    if ((*w).base.__left.is_null() || (*(*w).base.__left).__is_black)
                        && ((*w).__right.is_null() || (*(*w).__right).__is_black)
                    {
                        (*w).__is_black = false;
                        x = __tree_node_base::__parent_unsafe(w);
                        // __x can no longer be null
                        if x == __root || !(*x).__is_black {
                            (*x).__is_black = true;
                            break;
                        }
                        // reset sibling, and it still can't be null
                        w = if __tree_is_left_child(x) {
                            (*__tree_node_base::__parent_unsafe(x)).__right
                        } else {
                            (*(*x).__parent).__left
                        };
                        // continue;
                    } else {
                        if (*w).__right.is_null() || (*(*w).__right).__is_black {
                            // __w left child is non-null and red
                            (*(*w).base.__left).__is_black = true;
                            (*w).__is_black = false;
                            __tree_right_rotate(w);
                            // __w is known not to be root, so root hasn't changed
                            // reset sibling, and it still can't be null
                            w = __tree_node_base::__parent_unsafe(w);
                        }
                        // __w has a right red child, left child may be null
                        (*w).__is_black = (*__tree_node_base::__parent_unsafe(w)).__is_black;
                        (*__tree_node_base::__parent_unsafe(w)).__is_black = true;
                        (*(*w).__right).__is_black = true;
                        __tree_left_rotate(__tree_node_base::__parent_unsafe(w));
                        break;
                    }
                } else {
                    if !(*w).__is_black {
                        (*w).__is_black = true;
                        (*__tree_node_base::__parent_unsafe(w)).__is_black = false;
                        __tree_right_rotate(__tree_node_base::__parent_unsafe(w));
                        // __x is still valid
                        // reset __root only if necessary
                        if __root == (*w).__right {
                            __root = w;
                        }
                        // reset sibling, and it still can't be null
                        w = (*((*w).__right as *mut __tree_end_node)).__left;
                    }
                    // __w->__is_black_ is now true, __w may have null children
                    // __w has a red child
                    if ((*w).base.__left.is_null() || (*(*w).base.__left).__is_black)
                        && ((*w).__right.is_null() || (*(*w).__right).__is_black)
                    {
                        (*w).__is_black = false;
                        x = __tree_node_base::__parent_unsafe(w);
                        // __x can no longer be null
                        if !(*x).__is_black || x == __root {
                            (*x).__is_black = true;
                            break;
                        }
                        // reset sibling, and it still can't be null
                        w = if __tree_is_left_child(x) {
                            (*__tree_node_base::__parent_unsafe(x)).__right
                        } else {
                            (*(*x).__parent).__left
                        };
                        // continue;
                    } else {
                        if (*w).base.__left.is_null() || (*(*w).base.__left).__is_black {
                            // __w right child is non-null and red
                            (*(*w).__right).__is_black = true;
                            (*w).__is_black = false;
                            __tree_left_rotate(w);
                            // __w is known not to be root, so root hasn't changed
                            // reset sibling, and it still can't be null
                            w = __tree_node_base::__parent_unsafe(w);
                        }
                        // __w has a left red child, right child may be null
                        (*w).__is_black = (*__tree_node_base::__parent_unsafe(w)).__is_black;
                        (*__tree_node_base::__parent_unsafe(w)).__is_black = true;
                        (*(*w).base.__left).__is_black = true;
                        __tree_right_rotate(__tree_node_base::__parent_unsafe(w));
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
    pub __left: *mut __tree_node_base,
}

impl __tree_end_node {
    #[inline]
    pub unsafe fn new() -> Self { Self { __left: std::ptr::null_mut::<__tree_node_base>() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_base {
    pub base: __tree_end_node,
    pub __right: *mut __tree_node_base,
    pub __parent: *mut __tree_end_node,
    pub __is_black: bool,
}

impl __tree_node_base {
    #[inline]
    pub unsafe fn __parent_unsafe(this: *const Self) -> *mut Self {
        __static_fancy_pointer_cast::<__tree_end_node, Self>((*this).__parent)
    }

    #[inline]
    pub unsafe fn __set_parent(this: *mut Self, __p: *mut Self) {
        (*this).__parent = __static_fancy_pointer_cast::<Self, __tree_end_node>(__p);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: __tree_end_node::new(),
            __right: std::ptr::null_mut::<Self>(),
            __parent: std::ptr::null_mut::<__tree_end_node>(),
            __is_black: false,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_2<_Tp, T = _Tp> {
    pub base: __tree_end_node,
    pub __right: *mut __tree_node_base,
    pub __parent: *mut __tree_end_node,
    pub __is_black: bool,
    pub __value: T,
    pub _of: std::marker::PhantomData<_Tp>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node<_Tp, T> {
    pub base: __tree_node_base,
    pub __value: T,
    pub _of: std::marker::PhantomData<_Tp>,
}

#[cfg(feature = "benchmarks")]
pub type TreeNodeObjectTemplate = __tree_node<
    __value_type<*mut WrapperTypeInfo, Global<ObjectTemplate>>,
    pair<*mut WrapperTypeInfo, Global<ObjectTemplate>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeNodeSymbolFn = __tree_node<
    __value_type<Option<unsafe fn(*mut *const i8) -> bool>, Symbol>,
    pair<Option<unsafe fn(*mut *const i8) -> bool>, Symbol>,
>;

pub type TreeNodeStringConst = __tree_node<__value_type<string, string>, pair<string, string>>;

#[cfg(feature = "v8")]
pub type TreeNodeMeasureUnit = __tree_node<__value_type<string, MeasureUnit>, pair<string, MeasureUnit>>;

#[cfg(feature = "v8")]
pub type TreeNodePageMemoryRegion =
    __tree_node<__value_type<*const u8, *mut PageMemoryRegion>, pair<*const u8, *mut PageMemoryRegion>>;

#[cfg(feature = "v8")]
pub type TreeNodeSourceTextModuleDescriptorEntry = __tree_node<
    __value_type<*const AstRawString, *const SourceTextModuleDescriptorEntry>,
    pair<*const AstRawString, *const SourceTextModuleDescriptorEntry>,
>;

#[cfg(feature = "v8")]
pub type TreeNodeAstRawString = __tree_node<
    __value_type<*const AstRawString, pair<*const AstRawString, ScannerLocation>>,
    pair<*const AstRawString, pair<*const AstRawString, ScannerLocation>>,
>;

#[cfg(feature = "v8")]
pub type TreeNodeSourceTextModuleDescriptorEntry_2 = __tree_node<
    __value_type<*const AstRawString, *mut SourceTextModuleDescriptorEntry>,
    pair<*const AstRawString, *mut SourceTextModuleDescriptorEntry>,
>;

#[cfg(feature = "torque_base")]
pub type TreeNodeStringBasicStringExternMacro =
    __tree_node<__value_type<*const ExternMacro, string>, pair<*const ExternMacro, string>>;

pub type TreeNodeU8Ptr =
    __tree_node<__value_type<*mut *const rt::c_void, *mut u8>, pair<*mut *const rt::c_void, *mut u8>>;

#[cfg(feature = "cctest")]
pub type TreeNodeCodeEventEntry =
    __tree_node<__value_type<*const rt::c_void, CodeEventEntry>, pair<*const rt::c_void, CodeEventEntry>>;

#[cfg(feature = "testing")]
pub type TreeNodeMockObjectState =
    __tree_node<__value_type<*const rt::c_void, MockObjectState>, pair<*const rt::c_void, MockObjectState>>;

pub type TreeNodeU32F64 = __tree_node<__value_type<f64, u32>, pair<f64, u32>>;

#[cfg(feature = "v8")]
pub type TreeNodeOsrScopeState = __tree_node<__value_type<i32, OsrScopeState>, pair<i32, OsrScopeState>>;

#[cfg(feature = "benchmarks")]
pub type TreeNodePerFamilyRunReports =
    __tree_node<__value_type<i32, PerFamilyRunReports>, pair<i32, PerFamilyRunReports>>;

#[cfg(feature = "unittests")]
pub type TreeNodeInstruction = __tree_node<__value_type<i32, *const Instruction>, pair<i32, *const Instruction>>;

#[cfg(feature = "testing")]
pub type TreeNodeDevToolsSession = __tree_node<
    __value_type<i32, BasicPersistent<DevToolsSession, StrongPersistentPolicy>>,
    pair<i32, BasicPersistent<DevToolsSession, StrongPersistentPolicy>>,
>;

#[cfg(feature = "v8")]
pub type TreeNodeStackSegment = __tree_node<__value_type<i32, StackSegment>, pair<i32, StackSegment>>;

pub type TreeNodeI32I32ValueType = __tree_node_2<__value_type<i32, i32>, pair<i32, i32>>;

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
pub type TreeNodeCaseClause = __tree_node<__value_type<i32, *mut CaseClause>, pair<i32, *mut CaseClause>>;

#[cfg(feature = "v8")]
pub type TreeNodeScript = __tree_node<__value_type<i32, Handle<Script>>, pair<i32, Handle<Script>>>;

#[cfg(feature = "v8")]
pub type TreeNodeJumpInfo = __tree_node_2<__value_type<i32, JumpInfo>, pair<i32, JumpInfo>>;

#[cfg(feature = "unittests")]
pub type TreeNodeMutablePage = __tree_node<__value_type<i32, *mut MutablePage>, pair<i32, *mut MutablePage>>;

#[cfg(feature = "v8")]
pub type TreeNodeI32ZoneMap =
    __tree_node<__value_type<i32, *mut ZoneMap<i32, *mut BasicBlock>>, pair<i32, *mut ZoneMap<i32, *mut BasicBlock>>>;

#[cfg(feature = "v8")]
pub type TreeNodeBasicBlock = __tree_node<__value_type<i32, *mut BasicBlock>, pair<i32, *mut BasicBlock>>;

#[cfg(feature = "v8")]
pub type TreeNodeBytecodeGraphBuilderEnvironment = __tree_node<
    __value_type<i32, *mut BytecodeGraphBuilderEnvironment>,
    pair<i32, *mut BytecodeGraphBuilderEnvironment>,
>;

#[cfg(feature = "unittests")]
pub type TreeNodeConstant = __tree_node<__value_type<i32, Constant>, pair<i32, Constant>>;

#[cfg(feature = "v8")]
pub type TreeNodeInductionVariable =
    __tree_node<__value_type<i32, *mut InductionVariable>, pair<i32, *mut InductionVariable>>;

#[cfg(feature = "v8")]
pub type TreeNodeNodePersistentMapI32 = __tree_node<
    __value_type<i32, PersistentMap<*mut Node, FieldOrElementValue>>,
    pair<i32, PersistentMap<*mut Node, FieldOrElementValue>>,
>;

#[cfg(feature = "v8")]
pub type TreeNodePhiMapValue = __tree_node<__value_type<i32, *mut PhiMapValue>, pair<i32, *mut PhiMapValue>>;

#[cfg(feature = "unittests")]
pub type TreeNodeBlock = __tree_node<__value_type<i32, *mut Block>, pair<i32, *mut Block>>;

#[cfg(feature = "v8")]
pub type TreeNodeContextScopeInfo = __tree_node<__value_type<i32, ContextScopeInfo>, pair<i32, ContextScopeInfo>>;

#[cfg(feature = "v8")]
pub type TreeNodeInt32Constant = __tree_node<__value_type<i32, *mut Int32Constant>, pair<i32, *mut Int32Constant>>;

#[cfg(feature = "v8")]
pub type TreeNodeSmiConstant = __tree_node<__value_type<i32, *mut SmiConstant>, pair<i32, *mut SmiConstant>>;

#[cfg(feature = "v8")]
pub type TreeNodeTaggedIndexConstant =
    __tree_node<__value_type<i32, *mut TaggedIndexConstant>, pair<i32, *mut TaggedIndexConstant>>;

#[cfg(feature = "v8")]
pub type TreeNodePerContextData = __tree_node<
    __value_type<i32, V8ConsoleMessageStoragePerContextData>,
    pair<i32, V8ConsoleMessageStoragePerContextData>,
>;

#[cfg(feature = "v8")]
pub type TreeNodeV8InspectorSessionImpl =
    __tree_node<__value_type<i32, *mut V8InspectorSessionImpl>, pair<i32, *mut V8InspectorSessionImpl>>;

#[cfg(feature = "v8")]
pub type TreeNodeIntPtrConstant =
    __tree_node<__value_type<isize, *mut IntPtrConstant>, pair<isize, *mut IntPtrConstant>>;

#[cfg(feature = "v8")]
pub type TreeNodeF64 = __tree_node<__value_type<pair<i32, String16>, f64>, pair<pair<i32, String16>, f64>>;

#[cfg(feature = "v8")]
pub type TreeNodeI32I32Pair = __tree_node<__value_type<pair<i32, String16>, i32>, pair<pair<i32, String16>, i32>>;

pub type TreeNodeI32Isize = __tree_node<__value_type<pair<isize, isize>, i32>, pair<pair<isize, isize>, i32>>;

pub type TreeNodeBoolUsizePair = __tree_node<__value_type<pair<usize, usize>, bool>, pair<pair<usize, usize>, bool>>;

pub type TreeNodeU32UsizePair = __tree_node<__value_type<pair<usize, usize>, u32>, pair<pair<usize, usize>, u32>>;

#[cfg(feature = "v8")]
pub type TreeNodeBranchCondition =
    __tree_node<__value_type<pair<*mut Node, usize>, BranchCondition>, pair<pair<*mut Node, usize>, BranchCondition>>;

#[cfg(feature = "v8")]
pub type TreeNodeNodeWithType =
    __tree_node<__value_type<pair<*mut Node, usize>, NodeWithType>, pair<pair<*mut Node, usize>, NodeWithType>>;

#[cfg(feature = "v8")]
pub type TreeNodeInstructionOperand = __tree_node<
    __value_type<pair<*mut ParallelMove, InstructionOperand>, InstructionOperand>,
    pair<pair<*mut ParallelMove, InstructionOperand>, InstructionOperand>,
>;

#[cfg(feature = "cctest")]
pub type TreeNodeCcTest = __tree_node<__value_type<string, *mut CcTest>, pair<string, *mut CcTest>>;

#[cfg(feature = "benchmarks")]
pub type TreeNodeCounterStat = __tree_node<__value_type<string, CounterStat>, pair<string, CounterStat>>;

#[cfg(feature = "unittests")]
pub type TreeNodeValue = __tree_node<__value_type<string, Value>, pair<string, Value>>;

#[cfg(feature = "benchmarks")]
pub type TreeNodeCounter = __tree_node<__value_type<string, Counter>, pair<string, Counter>>;

#[cfg(feature = "torque_base")]
pub type TreeNodeJsonObject = __tree_node<__value_type<string, *const JsonObject>, pair<string, *const JsonObject>>;

#[cfg(feature = "torque_base")]
pub type TreeNodeAggregateType =
    __tree_node<__value_type<string, *const AggregateType>, pair<string, *const AggregateType>>;

#[cfg(feature = "torque_base")]
pub type TreeNodeClassType = __tree_node<__value_type<string, *const ClassType>, pair<string, *const ClassType>>;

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
    __tree_node<__value_type<string, *mut BitFieldStructDeclaration>, pair<string, *mut BitFieldStructDeclaration>>;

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

pub type TreeNodeI8UniqueArray = __tree_node<__value_type<u32, VectorI8UniqueArray>, pair<u32, VectorI8UniqueArray>>;

pub type TreeNodeU32U32 = __tree_node_2<__value_type<u32, u32>, pair<u32, u32>>;

#[cfg(feature = "v8")]
pub type TreeNodeInliningTree =
    __tree_node<__value_type<u32, Vector<*mut InliningTree>>, pair<u32, Vector<*mut InliningTree>>>;

#[cfg(feature = "v8")]
pub type TreeNodeNodeObservation =
    __tree_node<__value_type<u32, *mut NodeObservation>, pair<u32, *mut NodeObservation>>;

#[cfg(feature = "v8")]
pub type TreeNodeNodePersistentMapU32 = __tree_node<
    __value_type<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
    pair<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
>;

#[cfg(feature = "v8")]
pub type TreeNodeUint32Constant = __tree_node<__value_type<u32, *mut Uint32Constant>, pair<u32, *mut Uint32Constant>>;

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
    __tree_node<__value_type<usize, pair<usize, *mut NativeModule>>, pair<usize, pair<usize, *mut NativeModule>>>;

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
pub type TreeNodeJitPage = __tree_node<__value_type<usize, *mut JitPage>, pair<usize, *mut JitPage>>;

pub type TreeNodeWasmCodePointer = __tree_node<__value_type<usize, WasmCodePointer>, pair<usize, WasmCodePointer>>;

#[cfg(feature = "v8")]
pub type TreeNodeFloat64Constant =
    __tree_node<__value_type<usize, *mut Float64Constant>, pair<usize, *mut Float64Constant>>;

#[cfg(feature = "v8")]
pub type TreeNodeHeapConstantUsize =
    __tree_node<__value_type<usize, *mut HeapConstant>, pair<usize, *mut HeapConstant>>;

#[cfg(feature = "v8")]
pub type TreeNodeHoleyFloat64Constant =
    __tree_node<__value_type<usize, *mut HoleyFloat64Constant>, pair<usize, *mut HoleyFloat64Constant>>;

#[cfg(feature = "v8")]
pub type TreeNodeWasmCode = __tree_node<__value_type<usize, *mut WasmCode>, pair<usize, *mut WasmCode>>;

#[cfg(feature = "unittests")]
pub type TreeNodeStringBasicStringCrashKeyId = __tree_node<__value_type<CrashKeyId, string>, pair<CrashKeyId, string>>;

#[cfg(feature = "v8")]
pub type TreeNodeDefaultForegroundTaskRunner = __tree_node<
    __value_type<*mut Isolate, shared_ptr<DefaultForegroundTaskRunner>>,
    pair<*mut Isolate, shared_ptr<DefaultForegroundTaskRunner>>,
>;

#[cfg(feature = "v8")]
pub type TreeNodeWasmCompileControls =
    __tree_node<__value_type<*mut Isolate, WasmCompileControls>, pair<*mut Isolate, WasmCompileControls>>;

#[cfg(feature = "unittests")]
pub type TreeNodeI32UseCounterFeature =
    __tree_node_2<__value_type<UseCounterFeature, i32>, pair<UseCounterFeature, i32>>;

#[cfg(feature = "v8")]
pub type TreeNodeTree = __tree_node<__value_type<ConstVector<u32>, *mut Tree>, pair<ConstVector<u32>, *mut Tree>>;

#[cfg(feature = "v8")]
pub type TreeNodeHeadAndTailIsolate =
    __tree_node<__value_type<*mut isolate::Isolate, HeadAndTail>, pair<*mut isolate::Isolate, HeadAndTail>>;

#[cfg(feature = "unittests")]
pub type TreeNodeI32MachineRepresentation =
    __tree_node_2<__value_type<MachineRepresentation, i32>, pair<MachineRepresentation, i32>>;

#[cfg(feature = "v8")]
pub type TreeNodeRootConstant =
    __tree_node<__value_type<RootIndex, *mut RootConstant>, pair<RootIndex, *mut RootConstant>>;

#[cfg(feature = "v8")]
pub type TreeNodeU32Smi = __tree_node<__value_type<TaggedSmi, u32>, pair<TaggedSmi, u32>>;

#[cfg(feature = "v8")]
pub type TreeNodeUsizeZone = __tree_node<__value_type<*mut Zone, usize>, pair<*mut Zone, usize>>;

#[cfg(feature = "v8")]
pub type TreeNodeAstNodeSourceRanges = __tree_node<
    __value_type<*mut ZoneObject, *mut AstNodeSourceRanges>,
    pair<*mut ZoneObject, *mut AstNodeSourceRanges>,
>;

#[cfg(feature = "v8")]
pub type TreeNodeMigrateMovesDummy =
    __tree_node<__value_type<MoveKey, MigrateMovesDummy>, pair<MoveKey, MigrateMovesDummy>>;

#[cfg(feature = "v8")]
pub type TreeNodeUsizeMoveKey = __tree_node<__value_type<MoveKey, usize>, pair<MoveKey, usize>>;

#[cfg(feature = "v8")]
pub type TreeNodeNodeBasicBlock =
    __tree_node<__value_type<*mut BasicBlock, *mut Node>, pair<*mut BasicBlock, *mut Node>>;

#[cfg(feature = "v8")]
pub type TreeNodeNodeCodeAssemblerVariableImpl = __tree_node<
    __value_type<*mut CodeAssemblerVariableImpl, *mut Node>,
    pair<*mut CodeAssemblerVariableImpl, *mut Node>,
>;

#[cfg(feature = "v8")]
pub type TreeNodeHeapConstantHeapObjectRef =
    __tree_node<__value_type<HeapObjectRef, *mut HeapConstant>, pair<HeapObjectRef, *mut HeapConstant>>;

#[cfg(feature = "v8")]
pub type TreeNodeTrustedConstant =
    __tree_node<__value_type<HeapObjectRef, *mut TrustedConstant>, pair<HeapObjectRef, *mut TrustedConstant>>;

#[cfg(feature = "v8")]
pub type TreeNodeUsePosition = __tree_node<
    __value_type<*mut InstructionOperand, *mut UsePosition>,
    pair<*mut InstructionOperand, *mut UsePosition>,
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
    __tree_node<__value_type<InstructionOperand, *mut Assessment>, pair<InstructionOperand, *mut Assessment>>;

#[cfg(feature = "v8")]
pub type TreeNodeMapRefZoneVector =
    __tree_node<__value_type<MapRef, ZoneVector<MapRef>>, pair<MapRef, ZoneVector<MapRef>>>;

#[cfg(feature = "v8")]
pub type TreeNodeMapRefZoneCompactSet =
    __tree_node<__value_type<*mut Node, ZoneCompactSet<MapRef>>, pair<*mut Node, ZoneCompactSet<MapRef>>>;

#[cfg(feature = "v8")]
pub type TreeNodeNodeVector = __tree_node<__value_type<*mut Node, NodeVector>, pair<*mut Node, NodeVector>>;

#[cfg(feature = "v8")]
pub type TreeNodeFieldInfo =
    __tree_node<__value_type<*mut Node, CsaLoadEliminationFieldInfo>, pair<*mut Node, CsaLoadEliminationFieldInfo>>;

#[cfg(feature = "v8")]
pub type TreeNodeFieldInfo_2 =
    __tree_node<__value_type<*mut Node, LoadEliminationFieldInfo>, pair<*mut Node, LoadEliminationFieldInfo>>;

#[cfg(feature = "v8")]
pub type TreeNodeNodePersistentMapNodeFieldInfo = __tree_node<
    __value_type<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
    pair<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
>;

#[cfg(feature = "v8")]
pub type TreeNodeNodePersistentMapNodeFieldOrElementValue = __tree_node<
    __value_type<*mut Node, PersistentMap<*mut Node, FieldOrElementValue>>,
    pair<*mut Node, PersistentMap<*mut Node, FieldOrElementValue>>,
>;

#[cfg(feature = "v8")]
pub type TreeNodeFieldOrElementValue =
    __tree_node<__value_type<*mut Node, FieldOrElementValue>, pair<*mut Node, FieldOrElementValue>>;

#[cfg(feature = "v8")]
pub type TreeNodeBlockAssessments =
    __tree_node<__value_type<RpoNumber, *mut BlockAssessments>, pair<RpoNumber, *mut BlockAssessments>>;

#[cfg(feature = "v8")]
pub type TreeNodeDelayedAssessments =
    __tree_node<__value_type<RpoNumber, *mut DelayedAssessments>, pair<RpoNumber, *mut DelayedAssessments>>;

#[cfg(feature = "v8")]
pub type TreeNodeChooseOneOfTwoPredecessorStatesDummy = __tree_node<
    __value_type<*mut TopLevelLiveRange, ChooseOneOfTwoPredecessorStatesDummy>,
    pair<*mut TopLevelLiveRange, ChooseOneOfTwoPredecessorStatesDummy>,
>;

#[cfg(feature = "v8")]
pub type TreeNodeComputeStateFromManyPredecessorsVote = __tree_node<
    __value_type<*mut TopLevelLiveRange, ComputeStateFromManyPredecessorsVote>,
    pair<*mut TopLevelLiveRange, ComputeStateFromManyPredecessorsVote>,
>;

#[cfg(feature = "v8")]
pub type TreeNodeI32TopLevelLiveRange =
    __tree_node<__value_type<*mut TopLevelLiveRange, i32>, pair<*mut TopLevelLiveRange, i32>>;

#[cfg(feature = "v8")]
pub type TreeNodeAllocatedOperand = __tree_node<
    __value_type<*mut TopLevelLiveRange, *mut AllocatedOperand>,
    pair<*mut TopLevelLiveRange, *mut AllocatedOperand>,
>;

#[cfg(feature = "v8")]
pub type TreeNodeNodeVariable = __tree_node<__value_type<Variable, *mut Node>, pair<Variable, *mut Node>>;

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
    __value_type<*mut InlinedAllocation, SmallZoneVector<*mut InlinedAllocation, 2>>,
    pair<*mut InlinedAllocation, SmallZoneVector<*mut InlinedAllocation, 2>>,
>;

#[cfg(feature = "v8")]
pub type TreeNodeBoundsCheckInfo =
    __tree_node<__value_type<*mut ValueNode, BoundsCheckInfo>, pair<*mut ValueNode, BoundsCheckInfo>>;

#[cfg(feature = "v8")]
pub type TreeNodeNodeUse = __tree_node<
    __value_type<*mut ValueNode, LiveRangeAndNextUseProcessorNodeUse>,
    pair<*mut ValueNode, LiveRangeAndNextUseProcessorNodeUse>,
>;

#[cfg(feature = "v8")]
pub type TreeNodeRange = __tree_node<__value_type<*mut ValueNode, Range>, pair<*mut ValueNode, Range>>;

#[cfg(feature = "v8")]
pub type TreeNodeI32ZoneList =
    __tree_node<__value_type<*mut Capture, *mut ZoneList<i32>>, pair<*mut Capture, *mut ZoneList<i32>>>;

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
    __tree_node<__value_type<*mut rt::c_void, HeadAndTail>, pair<*mut rt::c_void, HeadAndTail>>;

#[cfg(feature = "torque_base")]
pub type TreeNodeSourceIdTorqueMacro = __tree_node<pair<*mut TorqueMacro, SourceId>, pair<*mut TorqueMacro, SourceId>>;

impl<_Tp: Copy, T: Copy> __tree_node_2<_Tp, T> {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut T { &raw mut (*this).__value }

    #[inline]
    pub unsafe fn construct<U: Copy, _Alloc: Copy>(this: *mut Self, __na: U, __args: T) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<_Alloc>::construct_ref_3::<U, T>(__na, Self::__get_value(this), __args);
    }
}

impl<_Tp: Copy, T: Copy> __tree_node<_Tp, T> {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut T { &raw mut (*this).__value }

    #[inline]
    pub unsafe fn construct_ref_2<U: Copy, _Alloc: Copy>(this: *mut Self, __na: U, __args: T) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<_Alloc>::construct_ref_3::<U, T>(__na, Self::__get_value(this), __args);
    }

    #[inline]
    pub unsafe fn construct_ref_3<U: Copy, _Alloc: Copy>(this: *mut Self, __na: U, __args: *const T) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<_Alloc>::construct_ref_6::<U, T>(__na, Self::__get_value(this), __args);
    }

    #[inline]
    pub unsafe fn construct_tree_node<U: Copy>(this: *mut Self, __na: allocator<Self>, __args: U)
    where
        T: NewWithZone<U, (), false, (), (), false>,
    {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<allocator<__tree_node<_Tp, T>>>::construct::<T, U, (), false, (), (), false>(
            __na,
            Self::__get_value(this),
            __args,
        );
    }
}

impl<_Tp: Copy> __tree_node_2<_Tp> {
    #[inline]
    pub unsafe fn construct_tree_node(this: *mut Self, __na: allocator<Self>, __args: _Tp) {
        let made = __tree_node_base::new();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made as *const u8,
            offset_of!(__tree_node_base, __is_black) + size_of::<bool>(),
        );
        allocator_traits::<allocator<__tree_node_2<_Tp>>>::construct_ref_3::<allocator<__tree_node_2<_Tp>>, _Tp>(
            __na,
            Self::__get_value(this),
            __args,
        );
    }
}

impl<_Tp: Copy> __tree_node<_Tp, _Tp> {
    #[inline]
    pub unsafe fn construct_tree_node_2(this: *mut Self, __na: allocator<Self>, __args: _Tp) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<allocator<__tree_node<_Tp, _Tp>>>::construct_allocator_6::<_Tp>(
            __na,
            Self::__get_value(this),
            __args,
        );
    }

    #[inline]
    pub unsafe fn construct_tree_node_3<T: Copy>(this: *mut Self, __na: allocator<Self>, __args: T)
    where
        _Tp: NewWithZone<T, (), false, (), (), false>,
    {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<allocator<__tree_node<_Tp, _Tp>>>::construct_allocator_7::<_Tp, T>(
            __na,
            Self::__get_value(this),
            __args,
        );
    }
}

impl<T: Copy, U: Copy> __tree_node<__value_type<T, U>, pair<T, U>> {
    #[inline]
    pub unsafe fn construct<V: Copy, W: Copy, X: Copy, _Alloc: Copy, _Args0: Copy, _Args1: Copy>(
        this: *mut Self,
        __na: V,
        __args: W,
        __args_2: X,
    ) where
        *mut pair<T, U>: ConstructAt<W, X, _Args0, _Args1>,
    {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<_Alloc>::construct_ptr_ref::<V, pair<T, U>, W, X, _Args0, _Args1>(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
        );
    }

    #[inline]
    pub unsafe fn construct_tuple_value_type___tree_node_allocator_tuple(
        this: *mut Self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const T>,
        __args_3: tuple_0,
    ) where
        U: v8_maybe::New,
    {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>::construct_allocator_16::<
            pair<T, U>,
            piecewise_construct_t,
            tuple_1<*const T>,
            tuple_0,
            *const piecewise_construct_t,
            tuple_1<*const T>,
            tuple_0,
        >(__na, Self::__get_value(this), __args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn construct_ref_pair<V: Copy, W: Copy, _Alloc: Copy>(this: *mut Self, __na: V, __args: W)
    where
        pair<T, U>: memory::NewWithP<W>,
    {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<_Alloc>::construct_pair_ref::<V, T, U, W>(__na, Self::__get_value(this), __args);
    }

    #[inline]
    pub unsafe fn construct_ptr(this: *mut Self, __na: allocator<Self>, __args: *mut pair<T, U>)
    where
        U: NewWithZone<*mut U, (), false, (), (), false>,
    {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>::construct_pair_allocator::<T, U>(
            __na,
            Self::__get_value(this),
            __args,
        );
    }

    #[inline]
    pub unsafe fn construct_tuple_value_type___tree_node_allocator_tuple_4(
        this: *mut Self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const T>,
        __args_3: tuple_0,
    ) where
        U: Construct,
    {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>::construct_allocator_tuple_pair::<
            T,
            U,
            tuple_1<*const T>,
            *const T,
        >(__na, Self::__get_value(this), __args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn construct_tuple<V: Copy, _Args1: Copy, _Args2: Copy, _Alloc: Copy, W: Copy, const N: usize>(
        this: *mut Self,
        __na: V,
        __args: piecewise_construct_t,
        __args_2: _Args1,
        __args_3: _Args2,
    ) where
        *mut pair<T, U>: ConstructAtI32Pair<
                piecewise_construct_t,
                _Args1,
                _Args2,
                *const piecewise_construct_t,
                _Args1,
                _Args2,
                W,
                N,
            >,
    {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<_Alloc>::construct_ref_7::<
            V,
            pair<T, U>,
            piecewise_construct_t,
            _Args1,
            _Args2,
            *const piecewise_construct_t,
            _Args1,
            _Args2,
            W,
            N,
        >(__na, Self::__get_value(this), __args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn construct_value_type(this: *mut Self, __na: allocator<Self>, __args: *mut pair<T, U>)
    where
        U: NewWithZone<*mut U, (), false, (), (), false>,
    {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>::construct_pair_value_type(
            __na,
            Self::__get_value(this),
            __args,
        );
    }

    #[inline]
    pub unsafe fn construct_ref_4<V: Copy, _Alloc: Copy>(this: *mut Self, __na: V, __args: *mut pair<T, U>) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<_Alloc>::construct_ref_4::<V, pair<T, U>>(__na, Self::__get_value(this), __args);
    }

    #[inline]
    pub unsafe fn construct_tuple_value_type___tree_node_allocator_move_tuple<_Args1: Copy, V: Copy>(
        this: *mut Self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: _Args1,
        __args_3: tuple_1_2<*mut U>,
    ) where
        T: NewWithZone<V, (), false, (), (), false>,
        *mut _Args1: utility::Get<V>,
    {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>::construct_value_type::<_Args1, V>(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
            __args_3,
        );
    }

    #[inline]
    pub unsafe fn construct_value_type_2(this: *mut Self, __na: allocator<Self>, __args: *mut pair<T, U>)
    where
        pair<T, U>: ConstructWithP,
    {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>::construct_pair_allocator_2::<T, U>(
            __na,
            Self::__get_value(this),
            __args,
        );
    }

    #[inline]
    pub unsafe fn construct_tuple_value_type___tree_node_allocator_tuple_3<_Args1: Copy, V: Copy>(
        this: *mut Self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: _Args1,
        __args_3: tuple_0,
    ) where
        T: NewWithZone<V, (), false, (), (), false>,
        *mut _Args1: utility::Get<V>,
        U: v8_maybe::New,
    {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>::construct_allocator_tuple_pair_3::<
            T,
            U,
            _Args1,
            V,
        >(__na, Self::__get_value(this), __args, __args_2, __args_3);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn construct_ref_pair_2<V: Copy, _Alloc: Copy>(this: *mut Self, __na: V, __args: *mut pair<T, U>)
    where
        U: ConstructMove<*mut U, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<_Alloc>::construct_ref_5::<V, pair<T, U>, *mut pair<T, U>, 0>(
            __na,
            Self::__get_value(this),
            __args,
        );
    }
}

impl TreeNodeStringConst {
    #[inline]
    pub unsafe fn construct_string_value_type_tree_node(
        this: *mut Self,
        __na: allocator<Self>,
        __args: *const pair<string, string>,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<allocator<TreeNodeStringConst>>::construct_string_pair::<string>(
            __na,
            Self::__get_value(this),
            __args,
        );
    }
}

impl<T: Copy> __tree_node<__value_type<T, u32>, pair<T, u32>> {
    #[inline]
    pub unsafe fn construct_tuple_tuple<U: Copy, _Alloc: Copy>(
        this: *mut Self,
        __na: U,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const T>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<_Alloc>::construct_ref_tuple_5::<U, T>(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
            __args_3,
        );
    }
}

impl<T: Copy, U: Copy> __tree_node_2<__value_type<T, U>, pair<T, U>> {
    #[inline]
    pub unsafe fn construct_2<V: Copy, W: Copy, X: Copy, _Alloc: Copy, _Args0: Copy, _Args1: Copy>(
        this: *mut Self,
        __na: V,
        __args: W,
        __args_2: X,
    ) where
        *mut pair<T, U>: ConstructAt<W, X, _Args0, _Args1>,
    {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<_Alloc>::construct_ptr_ref::<V, pair<T, U>, W, X, _Args0, _Args1>(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
        );
    }

    #[inline]
    pub unsafe fn construct_tuple_value_type___tree_node_allocator_2(
        this: *mut Self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const T>,
        __args_3: tuple_0,
    ) where
        U: v8_maybe::New,
    {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<allocator<__tree_node_2<__value_type<T, U>, pair<T, U>>>>::construct_ref_7::<
            allocator<__tree_node_2<__value_type<T, U>, pair<T, U>>>,
            pair<T, U>,
            piecewise_construct_t,
            tuple_1<*const T>,
            tuple_0,
            *const piecewise_construct_t,
            tuple_1<*const T>,
            tuple_0,
            *const T,
            0,
        >(__na, Self::__get_value(this), __args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn construct_move(
        this: *mut Self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1_2<*mut T>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<allocator<__tree_node_2<__value_type<T, U>, pair<T, U>>>>::construct_value_type(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
            __args_3,
        );
    }

    #[inline]
    pub unsafe fn construct_value_type(this: *mut Self, __na: allocator<Self>, __args: *const pair<T, U>) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<allocator<__tree_node_2<__value_type<T, U>, pair<T, U>>>>::construct_ref_6::<
            allocator<__tree_node_2<__value_type<T, U>, pair<T, U>>>,
            pair<T, U>,
        >(__na, Self::__get_value(this), __args);
    }
}

impl<T: Copy> __tree_node_2<__value_type<T, i32>, pair<T, i32>> {
    #[inline]
    pub unsafe fn construct_tuple_tuple_2<U: Copy, _Alloc: Copy>(
        this: *mut Self,
        __na: U,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const T>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<_Alloc>::construct_ref_tuple_4::<U, T>(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
            __args_3,
        );
    }
}

impl TreeNodeI32I32ValueType {
    #[inline]
    pub unsafe fn construct_tuple_tuple<T: Copy, _Args1: Copy, _Args2: Copy, _Alloc: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        __na: T,
        __args: piecewise_construct_t,
        __args_2: _Args1,
        __args_3: _Args2,
    ) where
        pair<i32, i32>: NewPiecewiseConstructTI32<_Args1, _Args2, U, V>,
    {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<_Alloc>::construct_ref_8::<T, pair<i32, i32>, piecewise_construct_t, _Args1, _Args2, U, V>(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
            __args_3,
        );
    }
}

impl<T: Copy> __tree_node_2<__value_type<T, u32>, pair<T, u32>> {
    #[inline]
    pub unsafe fn construct_tuple_value_type___tree_node_allocator(
        this: *mut Self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const T>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<allocator<__tree_node_2<__value_type<T, u32>, pair<T, u32>>>>::construct_ref_tuple_5::<
            allocator<__tree_node_2<__value_type<T, u32>, pair<T, u32>>>,
            T,
        >(__na, Self::__get_value(this), __args, __args_2, __args_3);
    }
}

impl<T: Copy, U: Copy> __tree_node<__value_type<T, *mut U>, pair<T, *mut U>> {
    #[inline]
    pub unsafe fn construct_tuple_tuple<V: Copy, _Alloc: Copy>(
        this: *mut Self,
        __na: V,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const T>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<_Alloc>::construct_ref_tuple_2::<V, T, U>(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
            __args_3,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_move(
        this: *mut Self,
        __na: *mut ZoneAllocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1_2<*mut T>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<ZoneAllocator<__tree_node<__value_type<T, *mut U>, pair<T, *mut U>>>>::construct_ref_tuple_3::<
            *mut ZoneAllocator<__tree_node<__value_type<T, *mut U>, pair<T, *mut U>>>,
            T,
            U,
        >(__na, Self::__get_value(this), __args, __args_2, __args_3);
    }
}

impl<T: Copy> __tree_node<__value_type<T, i32>, pair<T, i32>> {
    #[inline]
    pub unsafe fn construct_move(
        this: *mut Self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1_2<*mut T>,
        __args_3: tuple_0,
    ) where
        T: NewWithZone<*mut T, (), false, (), (), false>,
    {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<allocator<__tree_node<__value_type<T, i32>, pair<T, i32>>>>::construct_allocator_tuple_pair_5::<T, tuple_1_2<*mut T>, *mut T>(__na, Self::__get_value(this), __args, __args_2, __args_3);
    }
}

impl<T: Copy, U: Copy>
    __tree_node<__value_type<T, unique_ptr<U, default_delete<U>>>, pair<T, unique_ptr<U, default_delete<U>>>>
{
    #[inline]
    pub unsafe fn construct_tuple_value_type___tree_node_allocator_tuple_2<_Args1: Copy, V: Copy>(
        this: *mut Self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: _Args1,
        __args_3: tuple_0,
    ) where
        T: NewWithZone<V, (), false, (), (), false>,
        *mut _Args1: utility::Get<V>,
    {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<
            allocator<
                __tree_node<
                    __value_type<T, unique_ptr<U, default_delete<U>>>,
                    pair<T, unique_ptr<U, default_delete<U>>>,
                >,
            >,
        >::construct_allocator_tuple_pair_4::<T, U, _Args1, V>(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
            __args_3,
        );
    }
}

#[cfg(feature = "benchmarks")]
impl TreeNodeCounter {
    #[inline]
    pub unsafe fn construct_tuple_string_2<_Args1: Copy, T: Copy>(
        this: *mut Self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: _Args1,
        __args_3: tuple_0,
    ) where
        string: NewWithZone<T, (), false, (), (), false>,
        *mut _Args1: utility::Get<T>,
    {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<allocator<TreeNodeCounter>>::construct_string_ref_value_type::<_Args1, T>(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
            __args_3,
        );
    }
}

impl<T: Copy> __tree_node<__value_type<string, T>, pair<string, T>> {
    #[inline]
    pub unsafe fn construct_2(this: *mut Self, __na: allocator<Self>, __args: *const string, __args_2: *mut T) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>::construct_string_ptr(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
        );
    }

    #[inline]
    pub unsafe fn construct_ref(this: *mut Self, __na: allocator<Self>, __args: *mut string, __args_2: *mut T) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>::construct_string_ptr_ref(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
        );
    }

    #[inline]
    pub unsafe fn construct_tuple_string<_Args1: Copy, U: Copy>(
        this: *mut Self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: _Args1,
        __args_3: tuple_0,
    ) where
        string: NewWithZone<U, (), false, (), (), false>,
        *mut _Args1: utility::Get<U>,
        T: v8_maybe::New,
    {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>::construct_allocator_tuple_string::<T, _Args1, U>(__na, Self::__get_value(this), __args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn construct_string_value_type_tree_node_move(
        this: *mut Self,
        __na: allocator<Self>,
        __args: *mut pair<string, T>,
    ) where
        T: NewWithZone<*mut T, (), false, (), (), false>,
    {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>::construct_string_move_allocator_ref_2::<T>(__na, Self::__get_value(this), __args);
    }

    #[inline]
    pub unsafe fn construct_string_value_type_tree_node_move_2(
        this: *mut Self,
        __na: allocator<Self>,
        __args: *mut pair<string, T>,
    ) where
        T: NewWithZone<*mut T, (), false, (), (), false>,
    {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>::construct_string_move_string_value_type(__na, Self::__get_value(this), __args);
    }

    #[inline]
    pub unsafe fn construct_string_value_type_tree_node_move_3(
        this: *mut Self,
        __na: allocator<Self>,
        __args: *mut pair<string, T>,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>::construct_string_move_string_value_type_2(__na, Self::__get_value(this), __args);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> __tree_node<__value_type<string, *const T>, pair<string, *const T>> {
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn construct_string_tuple_tuple(
        this: *mut Self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const string>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<allocator<__tree_node<__value_type<string, *const T>, pair<string, *const T>>>>::construct_string_ref_value_type(__na, Self::__get_value(this), __args, __args_2, __args_3);
    }
}

impl<T: Copy> __tree_node_2<__value_type<u32, T>, pair<u32, T>> {
    #[inline]
    pub unsafe fn construct_u32_value_type(this: *mut Self, __na: allocator<Self>, __args: pair<u32, T>) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<allocator<__tree_node_2<__value_type<u32, T>, pair<u32, T>>>>::construct_pair_ref::<
            allocator<__tree_node_2<__value_type<u32, T>, pair<u32, T>>>,
            u32,
            T,
            pair<u32, T>,
        >(__na, Self::__get_value(this), __args);
    }
}

#[cfg(feature = "v8")]
impl TreeNodeAssessment {
    #[inline]
    pub unsafe fn construct_instruction_operand<T: Copy>(
        this: *mut Self,
        __na: *mut ZoneAllocator<Self>,
        __args: pair<InstructionOperand, *mut T>,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<ZoneAllocator<TreeNodeAssessment>>::construct::<T>(__na, Self::__get_value(this), __args);
    }
}

#[cfg(feature = "torque_base")]
impl<T: Copy> __tree_node<__value_type<SourceId, T>, pair<SourceId, T>> {
    #[inline]
    pub unsafe fn construct_source_id(
        this: *mut Self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const SourceId>,
        __args_3: tuple_0,
    ) where
        T: Construct,
    {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<allocator<__tree_node<__value_type<SourceId, T>, pair<SourceId, T>>>>::construct_allocator_tuple_pair_6::<SourceId, T, tuple_1<*const SourceId>, *const SourceId>(__na, Self::__get_value(this), __args, __args_2, __args_3);
    }
}

#[cfg(feature = "torque_base")]
impl __tree_node_2<SourceId> {
    #[inline]
    pub unsafe fn construct_source_id(this: *mut Self, __na: allocator<Self>, __args: SourceId) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<allocator<__tree_node_2<SourceId>>>::construct_allocator_6::<SourceId>(
            __na,
            Self::__get_value(this),
            __args,
        );
    }
}

impl<T: Copy, _Tp: Copy> GetValue<T> for __tree_node_2<_Tp, T> {
    #[inline(always)]
    unsafe fn __get_value(this: *mut Self) -> *mut T { __tree_node_2::<_Tp, T>::__get_value(this) }
}

impl<T: Copy, _Tp: Copy> GetValue<T> for __tree_node<_Tp, T> {
    #[inline(always)]
    unsafe fn __get_value(this: *mut Self) -> *mut T { __tree_node::<_Tp, T>::__get_value(this) }
}

impl<U: Copy, T: Copy, _Alloc: Copy, V: Copy, _Tp: Copy> ConstructWithNaCopyAssignable<U, T, _Alloc, V>
    for __tree_node<_Tp, T>
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, __na: U, __args: T) {
        __tree_node::<_Tp, T>::construct_ref_2::<U, _Alloc>(this, __na, __args)
    }
}

impl<U: Copy, T: Copy, _Alloc: Copy, V: Copy, _Tp: Copy> ConstructWithNaCopyAssignable<U, T, _Alloc, V>
    for __tree_node_2<_Tp, T>
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, __na: U, __args: T) {
        __tree_node_2::<_Tp, T>::construct::<U, _Alloc>(this, __na, __args)
    }
}

impl<V: Copy, W: Copy, X: Copy, _Alloc: Copy, _Args0: Copy, _Args1: Copy, T: Copy, U: Copy>
    ConstructWithNaWrapperTypeInfo<V, W, X, _Alloc, _Args0, _Args1> for __tree_node<__value_type<T, U>, pair<T, U>>
where
    *mut pair<T, U>: ConstructAt<W, X, _Args0, _Args1>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, __na: V, __args: W, __args_2: X) {
        __tree_node::<__value_type<T, U>, pair<T, U>>::construct::<V, W, X, _Alloc, _Args0, _Args1>(
            this, __na, __args, __args_2,
        )
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(TreeNodeSymbolFn as ConstructWithNaFn<Option<unsafe fn(*mut *const i8) -> bool>, allocator<TreeNodeSymbolFn>, tuple_1<*const Option<unsafe fn(*mut *const i8) -> bool>>>: construct(this: *mut Self, __na: allocator<TreeNodeSymbolFn>, __args: piecewise_construct_t, __args_2: tuple_1<*const Option<unsafe fn(*mut *const i8) -> bool>>, __args_3: tuple_0) = Self::construct_tuple_value_type___tree_node_allocator_tuple);
#[cfg(feature = "torque_base")]
rt::forward!(TreeNodeStringBasicStringExternMacro as ConstructWithNaFn<*const ExternMacro, allocator<TreeNodeStringBasicStringExternMacro>, tuple_1<*const *const ExternMacro>>: construct(this: *mut Self, __na: allocator<TreeNodeStringBasicStringExternMacro>, __args: piecewise_construct_t, __args_2: tuple_1<*const *const ExternMacro>, __args_3: tuple_0) = Self::construct_tuple_value_type___tree_node_allocator_tuple);

#[cfg(feature = "torque_base")]
impl<T: Copy>
    ConstructWithNaFn<
        SourceId,
        allocator<
            __tree_node<__value_type<SourceId, vector<T, allocator<T>>>, pair<SourceId, vector<T, allocator<T>>>>,
        >,
        tuple_1<*const SourceId>,
    > for __tree_node<__value_type<SourceId, vector<T, allocator<T>>>, pair<SourceId, vector<T, allocator<T>>>>
{
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        __na: allocator<
            __tree_node<__value_type<SourceId, vector<T, allocator<T>>>, pair<SourceId, vector<T, allocator<T>>>>,
        >,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const SourceId>,
        __args_3: tuple_0,
    ) {
        __tree_node::<__value_type<SourceId, vector<T, allocator<T>>>, pair<SourceId, vector<T, allocator<T>>>>::construct_tuple_value_type___tree_node_allocator_tuple(this, __na, __args, __args_2, __args_3)
    }
}

impl<V: Copy, _Args1: Copy, _Args2: Copy, _Alloc: Copy, T: Copy, U: Copy, W: Copy, const N: usize>
    ConstructWithNaPiecewiseConstructT<V, _Args1, _Args2, _Alloc, W, N> for __tree_node<__value_type<T, U>, pair<T, U>>
where
    *mut pair<T, U>:
        ConstructAtI32Pair<piecewise_construct_t, _Args1, _Args2, *const piecewise_construct_t, _Args1, _Args2, W, N>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, __na: V, __args: piecewise_construct_t, __args_2: _Args1, __args_3: _Args2) {
        __tree_node::<__value_type<T, U>, pair<T, U>>::construct_tuple::<V, _Args1, _Args2, _Alloc, W, N>(
            this, __na, __args, __args_2, __args_3,
        )
    }
}

impl<V: Copy, W: Copy, X: Copy, _Alloc: Copy, _Args0: Copy, _Args1: Copy, T: Copy, U: Copy>
    ConstructWithNaWrapperTypeInfo<V, W, X, _Alloc, _Args0, _Args1> for __tree_node_2<__value_type<T, U>, pair<T, U>>
where
    *mut pair<T, U>: ConstructAt<W, X, _Args0, _Args1>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, __na: V, __args: W, __args_2: X) {
        __tree_node_2::<__value_type<T, U>, pair<T, U>>::construct_2::<V, W, X, _Alloc, _Args0, _Args1>(
            this, __na, __args, __args_2,
        )
    }
}

impl<U: Copy, T: Copy, _Alloc: Copy> ConstructWithNaPiecewiseConstructT<U, tuple_1<*const T>, tuple_0, _Alloc, (), 0>
    for __tree_node_2<__value_type<T, i32>, pair<T, i32>>
{
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        __na: U,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const T>,
        __args_3: tuple_0,
    ) {
        __tree_node_2::<__value_type<T, i32>, pair<T, i32>>::construct_tuple_tuple_2::<U, _Alloc>(
            this, __na, __args, __args_2, __args_3,
        )
    }
}

#[cfg(feature = "torque_base")]
impl<T: Copy>
    ConstructWithNa<
        *mut pair<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
        allocator<
            __tree_node<
                __value_type<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
                pair<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
            >,
        >,
        pair<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
    >
    for __tree_node<
        __value_type<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
        pair<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
    >
{
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        __na: allocator<
            __tree_node<
                __value_type<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
                pair<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
            >,
        >,
        __args: *mut pair<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
    ) {
        __tree_node::<
            __value_type<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
            pair<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
        >::construct_value_type(this, __na, __args)
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(TreeNodeStringBasicStringDefinitionLocation as ConstructWithNa<*mut pair<DefinitionLocation, string>, allocator<TreeNodeStringBasicStringDefinitionLocation>, pair<DefinitionLocation, string>>: construct(this: *mut Self, __na: allocator<TreeNodeStringBasicStringDefinitionLocation>, __args: *mut pair<DefinitionLocation, string>) = Self::construct_value_type);

impl<T: Copy>
    ConstructWithNaPiecewiseConstructT<
        allocator<__tree_node_2<__value_type<T, u32>, pair<T, u32>>>,
        tuple_1<*const T>,
        tuple_0,
        allocator<__tree_node_2<__value_type<T, u32>, pair<T, u32>>>,
        (),
        0,
    > for __tree_node_2<__value_type<T, u32>, pair<T, u32>>
{
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        __na: allocator<__tree_node_2<__value_type<T, u32>, pair<T, u32>>>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const T>,
        __args_3: tuple_0,
    ) {
        __tree_node_2::<__value_type<T, u32>, pair<T, u32>>::construct_tuple_value_type___tree_node_allocator(
            this, __na, __args, __args_2, __args_3,
        )
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeNodeJumpInfo as ConstructWithNaPiecewiseConstructT<allocator<TreeNodeJumpInfo>, tuple_1<*const i32>, tuple_0, allocator<TreeNodeJumpInfo>, (), 0>: construct(this: *mut Self, __na: allocator<TreeNodeJumpInfo>, __args: piecewise_construct_t, __args_2: tuple_1<*const i32>, __args_3: tuple_0) = Self::construct_i32_tuple);

impl<T: Copy, U: Copy>
    ConstructWithNaString<*const string, *mut T, allocator<__tree_node<__value_type<string, T>, pair<string, T>>>, U>
    for __tree_node<__value_type<string, T>, pair<string, T>>
{
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        __na: allocator<__tree_node<__value_type<string, T>, pair<string, T>>>,
        __args: *const string,
        __args_2: *mut T,
    ) {
        __tree_node::<__value_type<string, T>, pair<string, T>>::construct_2(this, __na, __args, __args_2)
    }
}

impl<T: Copy, U: Copy>
    ConstructWithNaString<*mut string, *mut T, allocator<__tree_node<__value_type<string, T>, pair<string, T>>>, U>
    for __tree_node<__value_type<string, T>, pair<string, T>>
{
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        __na: allocator<__tree_node<__value_type<string, T>, pair<string, T>>>,
        __args: *mut string,
        __args_2: *mut T,
    ) {
        __tree_node::<__value_type<string, T>, pair<string, T>>::construct_ref(this, __na, __args, __args_2)
    }
}

#[cfg(feature = "torque_base")]
impl<T: Copy>
    ConstructWithNaFn<
        string,
        allocator<__tree_node<__value_type<string, *const T>, pair<string, *const T>>>,
        tuple_1<*const string>,
    > for __tree_node<__value_type<string, *const T>, pair<string, *const T>>
{
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        __na: allocator<__tree_node<__value_type<string, *const T>, pair<string, *const T>>>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const string>,
        __args_3: tuple_0,
    ) {
        __tree_node::<__value_type<string, *const T>, pair<string, *const T>>::construct_string_tuple_tuple(
            this, __na, __args, __args_2, __args_3,
        )
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(TreeNodeAnnotationParameter as ConstructWithNa<*mut pair<string, pair<AnnotationParameter, SourcePosition>>, allocator<TreeNodeAnnotationParameter>, pair<string, pair<AnnotationParameter, SourcePosition>>>: construct(this: *mut Self, __na: allocator<TreeNodeAnnotationParameter>, __args: *mut pair<string, pair<AnnotationParameter, SourcePosition>>) = Self::construct_string_value_type_annotation_parameter);
#[cfg(feature = "torque_base")]
rt::forward!(TreeNodeStringConst as ConstructWithNa<*mut pair<string, string>, allocator<TreeNodeStringConst>, pair<string, string>>: construct(this: *mut Self, __na: allocator<TreeNodeStringConst>, __args: *mut pair<string, string>) = TreeNodeStringConst::construct_string_value_type_string_move);
#[cfg(feature = "torque_base")]
rt::forward!(TreeNodeStringConst as ConstructWithNaString<*mut string, *const string, allocator<TreeNodeStringConst>, *const string>: construct(this: *mut Self, __na: allocator<TreeNodeStringConst>, __args: *mut string, __args_2: *const string) = TreeNodeStringConst::construct_string);
#[cfg(feature = "torque_base")]
rt::forward!(TreeNodeUsizeString as ConstructWithNaFn<string, allocator<TreeNodeUsizeString>, tuple_1<*const string>>: construct(this: *mut Self, __na: allocator<TreeNodeUsizeString>, __args: piecewise_construct_t, __args_2: tuple_1<*const string>, __args_3: tuple_0) = Self::construct_string_tuple_usize);
#[cfg(feature = "torque_base")]
rt::forward!(TreeNodeJsonValue as ConstructWithNa<*mut pair<string, JsonValue>, allocator<TreeNodeJsonValue>, pair<string, JsonValue>>: construct(this: *mut Self, __na: allocator<TreeNodeJsonValue>, __args: *mut pair<string, JsonValue>) = Self::construct_string_value_type_json_value);
#[cfg(feature = "v8")]
rt::forward!(TreeNodeBoolU32 as ConstructWithNaPiecewiseConstructT<*mut ZoneAllocator<TreeNodeBoolU32>, tuple_1_2<*mut u32>, tuple_0, ZoneAllocator<TreeNodeBoolU32>, (), 0>: construct(this: *mut Self, __na: *mut ZoneAllocator<TreeNodeBoolU32>, __args: piecewise_construct_t, __args_2: tuple_1_2<*mut u32>, __args_3: tuple_0) = Self::construct_u32_move);

impl<T: Copy, U: Copy>
    ConstructWithNaPiecewiseConstructT<
        allocator<__tree_node_2<__value_type<T, U>, pair<T, U>>>,
        tuple_1_2<*mut T>,
        tuple_0,
        allocator<__tree_node_2<__value_type<T, U>, pair<T, U>>>,
        (),
        0,
    > for __tree_node_2<__value_type<T, U>, pair<T, U>>
{
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        __na: allocator<__tree_node_2<__value_type<T, U>, pair<T, U>>>,
        __args: piecewise_construct_t,
        __args_2: tuple_1_2<*mut T>,
        __args_3: tuple_0,
    ) {
        __tree_node_2::<__value_type<T, U>, pair<T, U>>::construct_move(this, __na, __args, __args_2, __args_3)
    }
}

#[cfg(feature = "torque_base")]
impl<T: Copy> ConstructWithNa<SourceId, allocator<__tree_node_2<SourceId>>, T> for __tree_node_2<SourceId> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, __na: allocator<__tree_node_2<SourceId>>, __args: SourceId) {
        <__tree_node_2<SourceId>>::construct_source_id(this, __na, __args)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor<_Allocator> {
    pub __na: *mut _Allocator,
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
    pub unsafe fn new(__na: *mut _Allocator, __val: bool) -> Self { Self { __na, __value_constructed: __val } }

    #[inline]
    pub unsafe fn call_tree_node<T: Copy>(this: *mut Self, __p: *mut T)
    where
        _Allocator: Deallocate<T>,
    {
        if !__p.is_null() {
            allocator_traits::<_Allocator>::deallocate::<T>((*this).__na, __p, 1);
        }
    }
}

impl<T: Copy> __tree_node_destructor<allocator<T>> {
    #[inline]
    pub unsafe fn call_tree_node_4(this: *mut Self, __p: *mut T) {
        if !__p.is_null() {
            allocator_traits::<allocator<T>>::deallocate_allocator((*this).__na, __p, 1);
        }
    }
}

impl<T: Copy, U: Copy> __tree_node_destructor<allocator<__tree_node<T, U>>> {
    #[inline]
    pub unsafe fn call_tree_node_2<V: Copy>(this: *mut Self, __p: *mut __tree_node<T, U>)
    where
        U: Destroy<V, (), (), 0, 0, 0>,
    {
        if (*this).__value_constructed {
            allocator_traits::<allocator<__tree_node<T, U>>>::destroy::<U, (), V, 0>(
                *(*this).__na,
                __tree_node::<T, U>::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator<__tree_node<T, U>>>::deallocate::<__tree_node<T, U>>((*this).__na, __p, 1);
        }
    }

    #[inline]
    pub unsafe fn call_tree_node_3(this: *mut Self, __p: *mut __tree_node<T, U>)
    where
        U: Destroy<(), (), (), 0, 0, 0>,
    {
        if (*this).__value_constructed {
            allocator_traits::<allocator<__tree_node<T, U>>>::destroy::<U, (), (), 0>(
                *(*this).__na,
                __tree_node::<T, U>::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator<__tree_node<T, U>>>::deallocate_allocator((*this).__na, __p, 1);
        }
    }
}

impl<T: Copy, U: Copy> __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>> {
    #[inline]
    pub unsafe fn call_value_type(this: *mut Self, __p: *mut __tree_node<__value_type<T, U>, pair<T, U>>)
    where
        U: Destroy<(), (), (), 0, 0, 0>,
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        if (*this).__value_constructed {
            allocator_traits::<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>::destroy_pair::<T, U>(
                *(*this).__na,
                __tree_node::<__value_type<T, U>, pair<T, U>>::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>::deallocate::<
                __tree_node<__value_type<T, U>, pair<T, U>>,
            >((*this).__na, __p, 1);
        }
    }

    #[inline]
    pub unsafe fn call_value_type_2(this: *mut Self, __p: *mut __tree_node<__value_type<T, U>, pair<T, U>>)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        if (*this).__value_constructed {
            allocator_traits::<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>::destroy_pair_2::<T, U>(
                *(*this).__na,
                __tree_node::<__value_type<T, U>, pair<T, U>>::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>::deallocate::<
                __tree_node<__value_type<T, U>, pair<T, U>>,
            >((*this).__na, __p, 1);
        }
    }
}

#[cfg(feature = "torque_base")]
impl<T: Copy>
    __tree_node_destructor<
        allocator<
            __tree_node<
                __value_type<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
                pair<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn call_value_type_5(
        this: *mut Self,
        __p: *mut __tree_node<
            __value_type<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
            pair<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
        >,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<
                allocator<
                    __tree_node<
                        __value_type<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
                        pair<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
                    >,
                >,
            >::destroy_pair_3::<T, InstanceTypeTree>(
                *(*this).__na,
                __tree_node::<
                    __value_type<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
                    pair<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
                >::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<
                allocator<
                    __tree_node<
                        __value_type<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
                        pair<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
                    >,
                >,
            >::deallocate_allocator((*this).__na, __p, 1);
        }
    }
}

impl<T: Copy, U: Copy>
    __tree_node_destructor<
        allocator<__tree_node<__value_type<T, vector<U, allocator<U>>>, pair<T, vector<U, allocator<U>>>>>,
    >
{
    #[inline]
    pub unsafe fn call_value_type_3(
        this: *mut Self,
        __p: *mut __tree_node<__value_type<T, vector<U, allocator<U>>>, pair<T, vector<U, allocator<U>>>>,
    ) where
        U: Destroy<(), (), (), 0, 0, 0>,
    {
        if (*this).__value_constructed {
            allocator_traits::<
                allocator<__tree_node<__value_type<T, vector<U, allocator<U>>>, pair<T, vector<U, allocator<U>>>>>,
            >::destroy_pair_4::<T, U>(
                *(*this).__na,
                __tree_node::<__value_type<T, vector<U, allocator<U>>>, pair<T, vector<U, allocator<U>>>>::__get_value(
                    __p,
                ),
            );
        }
        if !__p.is_null() {
            allocator_traits::<
                allocator<__tree_node<__value_type<T, vector<U, allocator<U>>>, pair<T, vector<U, allocator<U>>>>>,
            >::deallocate::<__tree_node<__value_type<T, vector<U, allocator<U>>>, pair<T, vector<U, allocator<U>>>>>(
                (*this).__na,
                __p,
                1,
            );
        }
    }
}

impl<T: Copy, U: Copy>
    __tree_node_destructor<
        allocator<
            __tree_node<__value_type<T, unique_ptr<U, default_delete<U>>>, pair<T, unique_ptr<U, default_delete<U>>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn call_value_type_4(
        this: *mut Self,
        __p: *mut __tree_node<
            __value_type<T, unique_ptr<U, default_delete<U>>>,
            pair<T, unique_ptr<U, default_delete<U>>>,
        >,
    ) where
        U: Destroy<(), (), (), 0, 0, 0>,
    {
        if (*this).__value_constructed {
            allocator_traits::<
                allocator<
                    __tree_node<
                        __value_type<T, unique_ptr<U, default_delete<U>>>,
                        pair<T, unique_ptr<U, default_delete<U>>>,
                    >,
                >,
            >::destroy_pair_3::<T, U>(
                *(*this).__na,
                __tree_node::<
                    __value_type<T, unique_ptr<U, default_delete<U>>>,
                    pair<T, unique_ptr<U, default_delete<U>>>,
                >::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<
                allocator<
                    __tree_node<
                        __value_type<T, unique_ptr<U, default_delete<U>>>,
                        pair<T, unique_ptr<U, default_delete<U>>>,
                    >,
                >,
            >::deallocate::<
                __tree_node<
                    __value_type<T, unique_ptr<U, default_delete<U>>>,
                    pair<T, unique_ptr<U, default_delete<U>>>,
                >,
            >((*this).__na, __p, 1);
        }
    }

    #[inline]
    pub unsafe fn call_value_type_3(
        this: *mut Self,
        __p: *mut __tree_node<
            __value_type<T, unique_ptr<U, default_delete<U>>>,
            pair<T, unique_ptr<U, default_delete<U>>>,
        >,
    ) where
        U: Destroy<(), (), (), 0, 0, 0>,
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        if (*this).__value_constructed {
            allocator_traits::<
                allocator<
                    __tree_node<
                        __value_type<T, unique_ptr<U, default_delete<U>>>,
                        pair<T, unique_ptr<U, default_delete<U>>>,
                    >,
                >,
            >::destroy_pair_5::<T, U>(
                *(*this).__na,
                __tree_node::<
                    __value_type<T, unique_ptr<U, default_delete<U>>>,
                    pair<T, unique_ptr<U, default_delete<U>>>,
                >::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<
                allocator<
                    __tree_node<
                        __value_type<T, unique_ptr<U, default_delete<U>>>,
                        pair<T, unique_ptr<U, default_delete<U>>>,
                    >,
                >,
            >::deallocate::<
                __tree_node<
                    __value_type<T, unique_ptr<U, default_delete<U>>>,
                    pair<T, unique_ptr<U, default_delete<U>>>,
                >,
            >((*this).__na, __p, 1);
        }
    }
}

#[cfg(feature = "shell")]
impl<T: Copy>
    __tree_node_destructor<
        allocator<
            __tree_node<__value_type<pair<string, ModuleType>, Global<T>>, pair<pair<string, ModuleType>, Global<T>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn call(
        this: *mut Self,
        __p: *mut __tree_node<
            __value_type<pair<string, ModuleType>, Global<T>>,
            pair<pair<string, ModuleType>, Global<T>>,
        >,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<
                allocator<
                    __tree_node<
                        __value_type<pair<string, ModuleType>, Global<T>>,
                        pair<pair<string, ModuleType>, Global<T>>,
                    >,
                >,
            >::destroy_string_pair_pair(
                *(*this).__na,
                __tree_node::<
                    __value_type<pair<string, ModuleType>, Global<T>>,
                    pair<pair<string, ModuleType>, Global<T>>,
                >::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<
                allocator<
                    __tree_node<
                        __value_type<pair<string, ModuleType>, Global<T>>,
                        pair<pair<string, ModuleType>, Global<T>>,
                    >,
                >,
            >::deallocate::<
                __tree_node<
                    __value_type<pair<string, ModuleType>, Global<T>>,
                    pair<pair<string, ModuleType>, Global<T>>,
                >,
            >((*this).__na, __p, 1);
        }
    }
}

impl<T: Copy> __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>> {
    #[inline]
    pub unsafe fn call_string(this: *mut Self, __p: *mut __tree_node<__value_type<string, T>, pair<string, T>>) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>::destroy_pair_2::<
                string,
                T,
            >(*(*this).__na, __tree_node::<__value_type<string, T>, pair<string, T>>::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits::<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>::deallocate_allocator(
                (*this).__na,
                __p,
                1,
            );
        }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node<__value_type<string, T>, pair<string, T>>)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        if (*this).__value_constructed {
            allocator_traits::<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>::destroy_pair::<
                string,
                T,
            >(*(*this).__na, __tree_node::<__value_type<string, T>, pair<string, T>>::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits::<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>::deallocate_allocator(
                (*this).__na,
                __p,
                1,
            );
        }
    }
}

#[cfg(feature = "torque_base")]
impl<T: Copy>
    __tree_node_destructor<
        allocator<
            __tree_node<__value_type<SourceId, vector<T, allocator<T>>>, pair<SourceId, vector<T, allocator<T>>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn call(
        this: *mut Self,
        __p: *mut __tree_node<__value_type<SourceId, vector<T, allocator<T>>>, pair<SourceId, vector<T, allocator<T>>>>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<__tree_node<__value_type<SourceId, vector<T, allocator<T>>>, pair<SourceId, vector<T, allocator<T>>>>>>::destroy_source_id(*(*this).__na, __tree_node::<__value_type<SourceId, vector<T, allocator<T>>>, pair<SourceId, vector<T, allocator<T>>>>::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits::<
                allocator<
                    __tree_node<
                        __value_type<SourceId, vector<T, allocator<T>>>,
                        pair<SourceId, vector<T, allocator<T>>>,
                    >,
                >,
            >::deallocate_allocator((*this).__na, __p, 1);
        }
    }
}

impl<T: Copy, U: Copy, V: Copy> memory::Call<__tree_node<T, U>, V>
    for __tree_node_destructor<allocator<__tree_node<T, U>>>
where
    U: Destroy<V, (), (), 0, 0, 0>,
{
    #[inline(always)]
    unsafe fn call(this: *mut Self, __p: *mut __tree_node<T, U>) {
        __tree_node_destructor::<allocator<__tree_node<T, U>>>::call_tree_node_2::<V>(this, __p)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator<_Tp, _NodePtr> {
    pub __ptr: *mut __tree_end_node,
    pub _of: std::marker::PhantomData<(_Tp, _NodePtr)>,
}

#[cfg(feature = "benchmarks")]
pub type TreeIteratorObjectTemplate =
    __tree_iterator<__value_type<*mut WrapperTypeInfo, Global<ObjectTemplate>>, *mut TreeNodeObjectTemplate>;

#[cfg(feature = "torque_base")]
pub type TreeIteratorSymbol =
    __tree_iterator<__value_type<Option<unsafe fn(*mut *const i8) -> bool>, Symbol>, *mut TreeNodeSymbolFn>;

#[cfg(feature = "v8")]
pub type TreeIteratorAstRawString = __tree_iterator<
    __value_type<*const AstRawString, pair<*const AstRawString, ScannerLocation>>,
    *mut TreeNodeAstRawString,
>;

#[cfg(feature = "testing")]
pub type TreeIteratorDevToolsSession = __tree_iterator<
    __value_type<i32, BasicPersistent<DevToolsSession, StrongPersistentPolicy>>,
    *mut TreeNodeDevToolsSession,
>;

#[cfg(feature = "unittests")]
pub type TreeIteratorI32MoveOnlyType =
    __tree_iterator<__value_type<i32, MoveOnlyType<i32>>, *mut TreeNodeI32MoveOnlyType>;

#[cfg(feature = "v8")]
pub type TreeIteratorScript = __tree_iterator<__value_type<i32, Handle<Script>>, *mut TreeNodeScript>;

#[cfg(feature = "v8")]
pub type TreeIteratorI32ZoneMap =
    __tree_iterator<__value_type<i32, *mut ZoneMap<i32, *mut BasicBlock>>, *mut TreeNodeI32ZoneMap>;

#[cfg(feature = "v8")]
pub type TreeIteratorNodeI32 = __tree_iterator<
    __value_type<i32, PersistentMap<*mut Node, FieldOrElementValue>>,
    *mut TreeNodeNodePersistentMapI32,
>;

#[cfg(feature = "v8")]
pub type TreeIteratorF64 = __tree_iterator<__value_type<pair<i32, String16>, f64>, *mut TreeNodeF64>;

#[cfg(feature = "v8")]
pub type TreeIteratorI32I32 = __tree_iterator<__value_type<pair<i32, String16>, i32>, *mut TreeNodeI32I32Pair>;

pub type TreeIteratorI32Isize = __tree_iterator<__value_type<pair<isize, isize>, i32>, *mut TreeNodeI32Isize>;

pub type TreeIteratorBool = __tree_iterator<__value_type<pair<usize, usize>, bool>, *mut TreeNodeBoolUsizePair>;

pub type TreeIteratorU32 = __tree_iterator<__value_type<pair<usize, usize>, u32>, *mut TreeNodeU32UsizePair>;

#[cfg(feature = "v8")]
pub type TreeIteratorBranchCondition =
    __tree_iterator<__value_type<pair<*mut Node, usize>, BranchCondition>, *mut TreeNodeBranchCondition>;

#[cfg(feature = "v8")]
pub type TreeIteratorNodeWithType =
    __tree_iterator<__value_type<pair<*mut Node, usize>, NodeWithType>, *mut TreeNodeNodeWithType>;

#[cfg(feature = "v8")]
pub type TreeIteratorInstructionOperand = __tree_iterator<
    __value_type<pair<*mut ParallelMove, InstructionOperand>, InstructionOperand>,
    *mut TreeNodeInstructionOperand,
>;

#[cfg(feature = "redline")]
pub type TreeIteratorSelectorRegistryEntry =
    __tree_iterator<__value_type<string, SelectorRegistryEntry<Program>>, *mut TreeNodeSelectorRegistryEntry>;

#[cfg(feature = "redline")]
pub type TreeIteratorSelectorRegistryEntry_2 =
    __tree_iterator<__value_type<string, SelectorRegistryEntry<Generator>>, *mut TreeNodeSelectorRegistryEntry_2>;

#[cfg(feature = "redline")]
pub type TreeIteratorSelectorRegistryEntry_3 =
    __tree_iterator<__value_type<string, SelectorRegistryEntry<Mutator>>, *mut TreeNodeSelectorRegistryEntry_3>;

pub type TreeIteratorUsizePairString =
    __tree_iterator<__value_type<string, pair<usize, usize>>, *mut TreeNodeUsizePairString>;

#[cfg(feature = "torque_base")]
pub type TreeIteratorAnnotationParameter =
    __tree_iterator<__value_type<string, pair<AnnotationParameter, SourcePosition>>, *mut TreeNodeAnnotationParameter>;

#[cfg(feature = "unittests")]
pub type TreeIteratorModule = __tree_iterator<__value_type<string, Global<Module>>, *mut TreeNodeModule>;

#[cfg(feature = "v8")]
pub type TreeIteratorInliningTree =
    __tree_iterator<__value_type<u32, Vector<*mut InliningTree>>, *mut TreeNodeInliningTree>;

#[cfg(feature = "v8")]
pub type TreeIteratorNodeU32 = __tree_iterator<
    __value_type<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
    *mut TreeNodeNodePersistentMapU32,
>;

#[cfg(feature = "v8")]
pub type TreeIteratorUsizePairUsize =
    __tree_iterator<__value_type<usize, pair<usize, *mut NativeModule>>, *mut TreeNodeUsizePairUsize>;

#[cfg(feature = "unittests")]
pub type TreeIteratorUsizeMoveOnlyType =
    __tree_iterator<__value_type<usize, MoveOnlyType<usize>>, *mut TreeNodeUsizeMoveOnlyType>;

#[cfg(feature = "v8")]
pub type TreeIteratorDefaultForegroundTaskRunner = __tree_iterator<
    __value_type<*mut Isolate, shared_ptr<DefaultForegroundTaskRunner>>,
    *mut TreeNodeDefaultForegroundTaskRunner,
>;

#[cfg(feature = "v8")]
pub type TreeIteratorTree = __tree_iterator<__value_type<ConstVector<u32>, *mut Tree>, *mut TreeNodeTree>;

#[cfg(feature = "v8")]
pub type TreeIteratorMapRefZoneVector =
    __tree_iterator<__value_type<MapRef, ZoneVector<MapRef>>, *mut TreeNodeMapRefZoneVector>;

#[cfg(feature = "v8")]
pub type TreeIteratorMapRefZoneCompactSet =
    __tree_iterator<__value_type<*mut Node, ZoneCompactSet<MapRef>>, *mut TreeNodeMapRefZoneCompactSet>;

#[cfg(feature = "v8")]
pub type TreeIteratorNodeNode = __tree_iterator<
    __value_type<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
    *mut TreeNodeNodePersistentMapNodeFieldInfo,
>;

#[cfg(feature = "v8")]
pub type TreeIteratorInlinedAllocation = __tree_iterator<
    __value_type<*mut InlinedAllocation, SmallZoneVector<*mut InlinedAllocation, 2>>,
    *mut TreeNodeInlinedAllocation,
>;

#[cfg(feature = "v8")]
pub type TreeIteratorI32ZoneList =
    __tree_iterator<__value_type<*mut Capture, *mut ZoneList<i32>>, *mut TreeNodeI32ZoneList>;

#[cfg(feature = "unittests")]
pub type TreeIteratorI8 = __tree_iterator<__value_type<ShuffleKey, array<i8, 16>>, *mut TreeNodeI8Array>;

#[cfg(feature = "shell")]
pub type TreeIteratorWorker =
    __tree_iterator<shared_ptr<Worker>, *mut __tree_node<shared_ptr<Worker>, shared_ptr<Worker>>>;

#[cfg(feature = "v8")]
pub type TreeIteratorNativeModule =
    __tree_iterator<shared_ptr<NativeModule>, *mut __tree_node<shared_ptr<NativeModule>, shared_ptr<NativeModule>>>;

#[cfg(feature = "v8")]
pub type TreeIteratorSourceTextModule =
    __tree_iterator<Handle<SourceTextModule>, *mut __tree_node<Handle<SourceTextModule>, Handle<SourceTextModule>>>;

#[cfg(feature = "v8")]
pub type TreeIteratorSegmentedTableSegment = __tree_iterator<
    SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>,
    *mut __tree_node_2<SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>>,
>;

#[cfg(feature = "v8")]
pub type TreeIteratorSegmentedTableSegment_2 = __tree_iterator<
    SegmentedTableSegment<ExternalPointerTableEntry, 536870912>,
    *mut __tree_node_2<SegmentedTableSegment<ExternalPointerTableEntry, 536870912>>,
>;

#[cfg(feature = "v8")]
pub type TreeIteratorSegmentedTableSegment_3 = __tree_iterator<
    SegmentedTableSegment<JSDispatchEntry, 536870912>,
    *mut __tree_node_2<SegmentedTableSegment<JSDispatchEntry, 536870912>>,
>;

#[cfg(feature = "v8")]
pub type TreeIteratorSegmentedTableSegment_4 = __tree_iterator<
    SegmentedTableSegment<TrustedPointerTableEntry, 67108864>,
    *mut __tree_node_2<SegmentedTableSegment<TrustedPointerTableEntry, 67108864>>,
>;

#[cfg(feature = "v8")]
pub type TreeIteratorAccessorPair =
    __tree_iterator<Tagged<AccessorPair>, *mut __tree_node<Tagged<AccessorPair>, Tagged<AccessorPair>>>;

#[cfg(feature = "v8")]
pub type TreeIteratorStoreOp =
    __tree_iterator<StoreLoadInfo<StoreOp>, *mut __tree_node<StoreLoadInfo<StoreOp>, StoreLoadInfo<StoreOp>>>;

impl<T: Copy, U: Copy, V: Copy> __tree_iterator<__value_type<T, U>, *mut V> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr: std::ptr::null_mut::<__tree_end_node>(), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn deref(this: *const Self) -> *mut pair<T, U>
    where
        V: GetValue<pair<T, U>>,
    {
        <V as GetValue<pair<T, U>>>::__get_value(Self::__get_np(this))
    }

    #[inline]
    pub unsafe fn arrow(this: *const Self) -> *mut pair<T, U>
    where
        V: GetValue<pair<T, U>>,
    {
        pointer_traits::<*mut pair<T, U>>::pointer_to(<V as GetValue<pair<T, U>>>::__get_value(Self::__get_np(this)))
    }

    #[inline]
    pub unsafe fn dec(this: *mut Self) -> *mut Self {
        (*this).__ptr =
            __static_fancy_pointer_cast::<__tree_node_base, __tree_end_node>(__tree_prev_iter((*this).__ptr));
        this
    }
}

impl<_Tp: Copy, T: Copy> __tree_iterator<_Tp, *mut T> {
    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        (*this).__ptr =
            __tree_next_iter(__static_fancy_pointer_cast::<__tree_end_node, __tree_node_base>((*this).__ptr));
        this
    }

    #[inline]
    pub unsafe fn with_p(__p: *mut T) -> Self {
        Self { __ptr: __static_fancy_pointer_cast::<T, __tree_end_node>(__p), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_p_void(__p: *mut __tree_end_node) -> Self { Self { __ptr: __p, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut T {
        __static_fancy_pointer_cast::<__tree_end_node, T>((*this).__ptr)
    }
}

#[inline]
pub unsafe fn eq<_Tp: Copy, T: Copy>(__x: __tree_iterator<_Tp, *mut T>, __y: __tree_iterator<_Tp, *mut T>) -> bool {
    __x.__ptr == __y.__ptr
}

#[inline]
pub unsafe fn ne<_Tp: Copy, T: Copy>(__x: __tree_iterator<_Tp, *mut T>, __y: __tree_iterator<_Tp, *mut T>) -> bool {
    !eq::<_Tp, T>(__x, __y)
}

pub trait GetValue<T>: Sized {
    unsafe fn __get_value(this: *mut Self) -> *mut T;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator<_Tp, _NodePtr> {
    pub __ptr: *mut __tree_end_node,
    pub _of: std::marker::PhantomData<(_Tp, _NodePtr)>,
}

#[cfg(feature = "v8")]
pub type TreeConstIteratorAstRawString = __tree_const_iterator<
    __value_type<*const AstRawString, pair<*const AstRawString, ScannerLocation>>,
    *mut TreeNodeAstRawString,
>;

#[cfg(feature = "testing")]
pub type TreeConstIteratorI32ValueTypeDevToolsSession = __tree_const_iterator<
    __value_type<i32, BasicPersistent<DevToolsSession, StrongPersistentPolicy>>,
    *mut TreeNodeDevToolsSession,
>;

#[cfg(feature = "unittests")]
pub type TreeConstIteratorI32ValueTypeI32 =
    __tree_const_iterator<__value_type<i32, MoveOnlyType<i32>>, *mut TreeNodeI32MoveOnlyType>;

#[cfg(feature = "v8")]
pub type TreeConstIteratorI32ValueTypeScript =
    __tree_const_iterator<__value_type<i32, Handle<Script>>, *mut TreeNodeScript>;

#[cfg(feature = "v8")]
pub type TreeConstIteratorI32ValueTypeNode = __tree_const_iterator<
    __value_type<i32, PersistentMap<*mut Node, FieldOrElementValue>>,
    *mut TreeNodeNodePersistentMapI32,
>;

#[cfg(feature = "v8")]
pub type TreeConstIteratorI32PairF64 = __tree_const_iterator<__value_type<pair<i32, String16>, f64>, *mut TreeNodeF64>;

#[cfg(feature = "v8")]
pub type TreeConstIteratorI32PairI32 =
    __tree_const_iterator<__value_type<pair<i32, String16>, i32>, *mut TreeNodeI32I32Pair>;

pub type TreeConstIteratorIsize = __tree_const_iterator<__value_type<pair<isize, isize>, i32>, *mut TreeNodeI32Isize>;

pub type TreeConstIteratorUsizePairBool =
    __tree_const_iterator<__value_type<pair<usize, usize>, bool>, *mut TreeNodeBoolUsizePair>;

pub type TreeConstIteratorUsizePairU32 =
    __tree_const_iterator<__value_type<pair<usize, usize>, u32>, *mut TreeNodeU32UsizePair>;

#[cfg(feature = "v8")]
pub type TreeConstIteratorNodePairBranchCondition =
    __tree_const_iterator<__value_type<pair<*mut Node, usize>, BranchCondition>, *mut TreeNodeBranchCondition>;

#[cfg(feature = "v8")]
pub type TreeConstIteratorNodePairNodeWithType =
    __tree_const_iterator<__value_type<pair<*mut Node, usize>, NodeWithType>, *mut TreeNodeNodeWithType>;

#[cfg(feature = "redline")]
pub type TreeConstIteratorStringSelectorRegistryEntry =
    __tree_const_iterator<__value_type<string, SelectorRegistryEntry<Program>>, *mut TreeNodeSelectorRegistryEntry>;

#[cfg(feature = "redline")]
pub type TreeConstIteratorStringSelectorRegistryEntry_2 =
    __tree_const_iterator<__value_type<string, SelectorRegistryEntry<Generator>>, *mut TreeNodeSelectorRegistryEntry_2>;

#[cfg(feature = "redline")]
pub type TreeConstIteratorStringSelectorRegistryEntry_3 =
    __tree_const_iterator<__value_type<string, SelectorRegistryEntry<Mutator>>, *mut TreeNodeSelectorRegistryEntry_3>;

pub type TreeConstIteratorStringUsize =
    __tree_const_iterator<__value_type<string, pair<usize, usize>>, *mut TreeNodeUsizePairString>;

#[cfg(feature = "torque_base")]
pub type TreeConstIteratorStringAnnotationParameter = __tree_const_iterator<
    __value_type<string, pair<AnnotationParameter, SourcePosition>>,
    *mut TreeNodeAnnotationParameter,
>;

#[cfg(feature = "unittests")]
pub type TreeConstIteratorStringModule =
    __tree_const_iterator<__value_type<string, Global<Module>>, *mut TreeNodeModule>;

#[cfg(feature = "v8")]
pub type TreeConstIteratorU32ValueType = __tree_const_iterator<
    __value_type<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
    *mut TreeNodeNodePersistentMapU32,
>;

#[cfg(feature = "v8")]
pub type TreeConstIteratorUsizeValueType =
    __tree_const_iterator<__value_type<usize, pair<usize, *mut NativeModule>>, *mut TreeNodeUsizePairUsize>;

#[cfg(feature = "v8")]
pub type TreeConstIteratorIsolate = __tree_const_iterator<
    __value_type<*mut Isolate, shared_ptr<DefaultForegroundTaskRunner>>,
    *mut TreeNodeDefaultForegroundTaskRunner,
>;

#[cfg(feature = "v8")]
pub type TreeConstIteratorU32Vector =
    __tree_const_iterator<__value_type<ConstVector<u32>, *mut Tree>, *mut TreeNodeTree>;

#[cfg(feature = "v8")]
pub type TreeConstIteratorNodeValueType =
    __tree_const_iterator<__value_type<*mut Node, ZoneCompactSet<MapRef>>, *mut TreeNodeMapRefZoneCompactSet>;

#[cfg(feature = "v8")]
pub type TreeConstIteratorNodeValueTypeFieldInfo = __tree_const_iterator<
    __value_type<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
    *mut TreeNodeNodePersistentMapNodeFieldInfo,
>;

#[cfg(feature = "v8")]
pub type TreeConstIteratorNodeValueTypeFieldOrElementValue = __tree_const_iterator<
    __value_type<*mut Node, PersistentMap<*mut Node, FieldOrElementValue>>,
    *mut TreeNodeNodePersistentMapNodeFieldOrElementValue,
>;

#[cfg(feature = "unittests")]
pub type TreeConstIteratorShuffleKey =
    __tree_const_iterator<__value_type<ShuffleKey, array<i8, 16>>, *mut TreeNodeI8Array>;

#[cfg(feature = "shell")]
pub type TreeConstIteratorWorker =
    __tree_const_iterator<shared_ptr<Worker>, *mut __tree_node<shared_ptr<Worker>, shared_ptr<Worker>>>;

#[cfg(feature = "v8")]
pub type TreeConstIteratorNativeModule = __tree_const_iterator<
    shared_ptr<NativeModule>,
    *mut __tree_node<shared_ptr<NativeModule>, shared_ptr<NativeModule>>,
>;

#[cfg(feature = "v8")]
pub type TreeConstIteratorSourceTextModule = __tree_const_iterator<
    Handle<SourceTextModule>,
    *mut __tree_node<Handle<SourceTextModule>, Handle<SourceTextModule>>,
>;

#[cfg(feature = "v8")]
pub type TreeConstIteratorSegmentedTableSegment = __tree_const_iterator<
    SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>,
    *mut __tree_node_2<SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>>,
>;

#[cfg(feature = "v8")]
pub type TreeConstIteratorSegmentedTableSegment_2 = __tree_const_iterator<
    SegmentedTableSegment<ExternalPointerTableEntry, 536870912>,
    *mut __tree_node_2<SegmentedTableSegment<ExternalPointerTableEntry, 536870912>>,
>;

#[cfg(feature = "v8")]
pub type TreeConstIteratorSegmentedTableSegment_3 = __tree_const_iterator<
    SegmentedTableSegment<JSDispatchEntry, 536870912>,
    *mut __tree_node_2<SegmentedTableSegment<JSDispatchEntry, 536870912>>,
>;

#[cfg(feature = "v8")]
pub type TreeConstIteratorSegmentedTableSegment_4 = __tree_const_iterator<
    SegmentedTableSegment<TrustedPointerTableEntry, 67108864>,
    *mut __tree_node_2<SegmentedTableSegment<TrustedPointerTableEntry, 67108864>>,
>;

#[cfg(feature = "v8")]
pub type TreeConstIteratorAccessorPair =
    __tree_const_iterator<Tagged<AccessorPair>, *mut __tree_node<Tagged<AccessorPair>, Tagged<AccessorPair>>>;

#[cfg(feature = "v8")]
pub type TreeConstIteratorStoreOp =
    __tree_const_iterator<StoreLoadInfo<StoreOp>, *mut __tree_node<StoreLoadInfo<StoreOp>, StoreLoadInfo<StoreOp>>>;

impl<T: Copy, U: Copy, V: Copy> __tree_const_iterator<__value_type<T, U>, *mut V> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr: std::ptr::null_mut::<__tree_end_node>(), _of: std::marker::PhantomData }
    }
}

impl<_Tp: Copy, T: Copy> __tree_const_iterator<_Tp, *mut T> {
    #[inline]
    pub unsafe fn from___tree_iterator(__p: __tree_iterator<_Tp, *mut T>) -> Self {
        Self { __ptr: __p.__ptr, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn deref<U: Copy>(this: *const Self) -> *const U
    where
        T: GetValue<U>,
    {
        <T as GetValue<U>>::__get_value(Self::__get_np(this))
    }

    #[inline]
    pub unsafe fn arrow(this: *const Self) -> *const _Tp
    where
        T: GetValue<_Tp>,
    {
        pointer_traits::<*const _Tp>::pointer_to(<T as GetValue<_Tp>>::__get_value(Self::__get_np(this)))
    }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        (*this).__ptr =
            __tree_next_iter(__static_fancy_pointer_cast::<__tree_end_node, __tree_node_base>((*this).__ptr));
        this
    }

    #[inline]
    pub unsafe fn dec(this: *mut Self) -> *mut Self {
        (*this).__ptr =
            __static_fancy_pointer_cast::<__tree_node_base, __tree_end_node>(__tree_prev_iter((*this).__ptr));
        this
    }

    #[inline]
    pub unsafe fn with_p(__p: *mut T) -> Self {
        Self { __ptr: __static_fancy_pointer_cast::<T, __tree_end_node>(__p), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_p_void(__p: *mut __tree_end_node) -> Self {
        Self { __ptr: __static_fancy_pointer_cast_2::<__tree_end_node>(__p), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut T {
        __static_fancy_pointer_cast::<__tree_end_node, T>((*this).__ptr)
    }
}

impl<_Tp: Copy> __tree_const_iterator<_Tp, *mut __tree_node<_Tp, _Tp>> {
    #[inline]
    pub unsafe fn post_inc(this: *mut Self, p1: i32) -> Self {
        let t = *this;
        Self::inc(this);
        t
    }
}

#[inline]
pub unsafe fn eq_tree_const_iterator<_Tp: Copy, T: Copy>(
    __x: __tree_const_iterator<_Tp, *mut T>,
    __y: __tree_const_iterator<_Tp, *mut T>,
) -> bool {
    __x.__ptr == __y.__ptr
}

#[inline]
pub unsafe fn ne_tree_const_iterator<_Tp: Copy, T: Copy>(
    __x: __tree_const_iterator<_Tp, *mut T>,
    __y: __tree_const_iterator<_Tp, *mut T>,
) -> bool {
    !eq_tree_const_iterator::<_Tp, T>(__x, __y)
}

impl<_Tp: Copy, T: Copy> utility::New<__tree_iterator<_Tp, *mut T>> for __tree_const_iterator<_Tp, *mut T> {
    #[inline(always)]
    unsafe fn new(__p: __tree_iterator<_Tp, *mut T>) -> Self {
        __tree_const_iterator::<_Tp, *mut T>::from___tree_iterator(__p)
    }
}

impl<U: Copy, _Tp: Copy, T: Copy> iterator::Deref<*const U> for __tree_const_iterator<_Tp, *mut T>
where
    T: GetValue<U>,
{
    #[inline(always)]
    unsafe fn deref(this: *const Self) -> *const U { __tree_const_iterator::<_Tp, *mut T>::deref::<U>(this) }
}

impl<_Tp: Copy, T: Copy> Inc for __tree_const_iterator<_Tp, *mut T> {
    #[inline(always)]
    unsafe fn inc(this: *mut Self) -> *mut Self { __tree_const_iterator::<_Tp, *mut T>::inc(this) }
}

impl<_Tp: Copy, T: Copy> Dec for __tree_const_iterator<_Tp, *mut T> {
    #[inline(always)]
    unsafe fn dec(this: *mut Self) -> *mut Self { __tree_const_iterator::<_Tp, *mut T>::dec(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree<_Tp, _Compare, _Allocator> {
    pub __begin_node: *mut __tree_end_node,
    pub __end_node: __tree_end_node,
    pub __size: usize,
    pub _of: std::marker::PhantomData<(_Tp, _Compare, _Allocator)>,
}

pub type TreeU16 = __tree<u16, less<u16>, allocator<u16>>;

#[cfg(feature = "unittests")]
pub type TreeCopyAssignable =
    __tree<*const CopyAssignable, less<*const CopyAssignable>, allocator<*const CopyAssignable>>;

#[cfg(feature = "v8")]
pub type TreeMemoryChunk = __tree<*const MemoryChunk, less<*const MemoryChunk>, allocator<*const MemoryChunk>>;

#[cfg(feature = "unittests")]
pub type TreeMoveAssignable =
    __tree<*const MoveAssignable, less<*const MoveAssignable>, allocator<*const MoveAssignable>>;

#[cfg(feature = "unittests")]
pub type TreeNotAssignable = __tree<*const NotAssignable, less<*const NotAssignable>, allocator<*const NotAssignable>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_2<_Tp, _Compare, _Allocator, T> {
    pub __begin_node: *mut __tree_end_node,
    pub __end_node: __tree_end_node,
    pub __node_alloc: T,
    pub __size: usize,
    pub _of: std::marker::PhantomData<(_Tp, _Compare, _Allocator)>,
}

#[cfg(feature = "v8")]
pub type TreeAstModuleRequest = __tree_2<
    *const AstModuleRequest,
    ModuleRequestComparer,
    ZoneAllocator<*const AstModuleRequest>,
    ZoneAllocator<__tree_node<*const AstModuleRequest, *const AstModuleRequest>>,
>;

#[cfg(feature = "v8")]
pub type TreeBlock = __tree_2<
    *const Block,
    BlockCmp,
    ZoneAllocator<*const Block>,
    ZoneAllocator<__tree_node<*const Block, *const Block>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeItem = __tree<*const Item, less<*const Item>, allocator<*const Item>>;

#[cfg(feature = "unittests")]
pub type TreeBasePage = __tree<*mut BasePage, less<*mut BasePage>, allocator<*mut BasePage>>;

#[cfg(feature = "v8")]
pub type TreeHeapObjectHeader =
    __tree<*mut HeapObjectHeader, less<*mut HeapObjectHeader>, allocator<*mut HeapObjectHeader>>;

pub type TreeF64F64 = __tree<f64, less<f64>, allocator<f64>>;

pub type TreeF32 = __tree<f32, less<f32>, allocator<f32>>;

pub type TreeI32I32Allocator = __tree<i32, less<i32>, allocator<i32>>;

#[cfg(feature = "unittests")]
pub type TreeI32I32RecyclingZoneAllocator =
    __tree_2<i32, less<i32>, RecyclingZoneAllocator<i32>, RecyclingZoneAllocator<__tree_node_2<i32>>>;

#[cfg(feature = "v8")]
pub type TreeI32ZoneIntAllocator = __tree_2<i32, less<i32>, ZoneIntAllocator, ZoneAllocator<__tree_node_2<i32>>>;

pub type TreeI64 = __tree<i64, less<i64>, allocator<i64>>;

pub type TreeIsize = __tree<isize, less<isize>, allocator<isize>>;

pub type TreeI16 = __tree<i16, less<i16>, allocator<i16>>;

pub type TreeI8 = __tree<i8, less<i8>, allocator<i8>>;

#[cfg(feature = "benchmarks")]
pub type TreeObjectTemplate = __tree<
    __value_type<*mut WrapperTypeInfo, Global<ObjectTemplate>>,
    MapValueCompareObjectTemplateWrapperTypeInfo,
    allocator<pair<*mut WrapperTypeInfo, Global<ObjectTemplate>>>,
>;

#[cfg(feature = "unittests")]
pub type TreeValueCZString =
    __tree<__value_type<CZString, Value>, MapValueCompareValue, allocator<pair<CZString, Value>>>;

#[cfg(feature = "torque_base")]
pub type TreeSymbolFn = __tree<
    __value_type<Option<unsafe fn(*mut *const i8) -> bool>, Symbol>,
    MapValueCompareSymbolFn,
    allocator<pair<Option<unsafe fn(*mut *const i8) -> bool>, Symbol>>,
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
    __value_type<*const u8, *mut PageMemoryRegion>,
    MapValueComparePageMemoryRegionStr,
    allocator<pair<*const u8, *mut PageMemoryRegion>>,
>;

#[cfg(feature = "v8")]
pub type TreeSourceTextModuleDescriptorEntryAstRawString = __tree_2<
    __value_type<*const AstRawString, *const SourceTextModuleDescriptorEntry>,
    MapValueCompareSourceTextModuleDescriptorEntryAstRawString,
    ZoneAllocator<pair<*const AstRawString, *const SourceTextModuleDescriptorEntry>>,
    ZoneAllocator<TreeNodeSourceTextModuleDescriptorEntry>,
>;

#[cfg(feature = "v8")]
pub type TreeSourceTextModuleDescriptorEntryAstRawStringComparer = __tree_2<
    __value_type<*const AstRawString, *const SourceTextModuleDescriptorEntry>,
    MapValueCompareSourceTextModuleDescriptorEntryAstRawStringComparer,
    ZoneAllocator<pair<*const AstRawString, *const SourceTextModuleDescriptorEntry>>,
    ZoneAllocator<TreeNodeSourceTextModuleDescriptorEntry>,
>;

#[cfg(feature = "v8")]
pub type TreeAstRawString = __tree_2<
    __value_type<*const AstRawString, pair<*const AstRawString, ScannerLocation>>,
    MapValueCompareAstRawString,
    ZoneAllocatorAstRawString,
    ZoneAllocator<TreeNodeAstRawString>,
>;

#[cfg(feature = "v8")]
pub type TreeSourceTextModuleDescriptorEntryAstRawStringComparer_2 = __tree_2<
    __value_type<*const AstRawString, *mut SourceTextModuleDescriptorEntry>,
    MapValueCompareSourceTextModuleDescriptorEntryAstRawStringComparer_2,
    ZoneAllocator<pair<*const AstRawString, *mut SourceTextModuleDescriptorEntry>>,
    ZoneAllocator<TreeNodeSourceTextModuleDescriptorEntry_2>,
>;

#[cfg(feature = "torque_base")]
pub type TreeStringBasicStringExternMacro = __tree<
    __value_type<*const ExternMacro, string>,
    MapValueCompareStringExternMacro,
    allocator<pair<*const ExternMacro, string>>,
>;

pub type TreeU8Ptr = __tree<
    __value_type<*mut *const rt::c_void, *mut u8>,
    MapValueCompareU8PtrPtr,
    allocator<pair<*mut *const rt::c_void, *mut u8>>,
>;

#[cfg(feature = "cctest")]
pub type TreeCodeEventEntry = __tree<
    __value_type<*const rt::c_void, CodeEventEntry>,
    MapValueCompareCodeEventEntryPtr,
    allocator<pair<*const rt::c_void, CodeEventEntry>>,
>;

#[cfg(feature = "testing")]
pub type TreeMockObjectState = __tree<
    __value_type<*const rt::c_void, MockObjectState>,
    MapValueCompareMockObjectStatePtr,
    allocator<pair<*const rt::c_void, MockObjectState>>,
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
    __tree<__value_type<i32, *const Instruction>, MapValueCompareInstruction, allocator<pair<i32, *const Instruction>>>;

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
    __tree<__value_type<i32, *mut CaseClause>, MapValueCompareCaseClauseI32, allocator<pair<i32, *mut CaseClause>>>;

#[cfg(feature = "v8")]
pub type TreeScript =
    __tree<__value_type<i32, Handle<Script>>, MapValueCompareScriptI32, allocator<pair<i32, Handle<Script>>>>;

#[cfg(feature = "v8")]
pub type TreeJumpInfo = __tree<__value_type<i32, JumpInfo>, MapValueCompareJumpInfoI32, allocator<pair<i32, JumpInfo>>>;

#[cfg(feature = "unittests")]
pub type TreeMutablePage =
    __tree<__value_type<i32, *mut MutablePage>, MapValueCompareMutablePageI32, allocator<pair<i32, *mut MutablePage>>>;

#[cfg(feature = "v8")]
pub type TreeI32ZoneMap = __tree_2<
    __value_type<i32, *mut ZoneMap<i32, *mut BasicBlock>>,
    MapValueCompareI32ZoneMapI32,
    ZoneAllocatorI32I32,
    ZoneAllocator<TreeNodeI32ZoneMap>,
>;

#[cfg(feature = "v8")]
pub type TreeBasicBlockI32 = __tree_2<
    __value_type<i32, *mut BasicBlock>,
    MapValueCompareBasicBlockI32,
    ZoneAllocator<pair<i32, *mut BasicBlock>>,
    ZoneAllocator<TreeNodeBasicBlock>,
>;

#[cfg(feature = "v8")]
pub type TreeBytecodeGraphBuilderEnvironment = __tree_2<
    __value_type<i32, *mut BytecodeGraphBuilderEnvironment>,
    MapValueCompareBytecodeGraphBuilderEnvironmentI32,
    ZoneAllocator<pair<i32, *mut BytecodeGraphBuilderEnvironment>>,
    ZoneAllocator<TreeNodeBytecodeGraphBuilderEnvironment>,
>;

#[cfg(feature = "unittests")]
pub type TreeConstant = __tree<__value_type<i32, Constant>, MapValueCompareConstantI32, allocator<pair<i32, Constant>>>;

#[cfg(feature = "v8")]
pub type TreeInductionVariable = __tree_2<
    __value_type<i32, *mut InductionVariable>,
    MapValueCompareInductionVariableI32,
    ZoneAllocator<pair<i32, *mut InductionVariable>>,
    ZoneAllocator<TreeNodeInductionVariable>,
>;

#[cfg(feature = "v8")]
pub type TreeNodePersistentMapI32 = __tree_2<
    __value_type<i32, PersistentMap<*mut Node, FieldOrElementValue>>,
    MapValueCompareNodePersistentMapI32,
    ZoneAllocatorI32Node,
    ZoneAllocator<TreeNodeNodePersistentMapI32>,
>;

#[cfg(feature = "v8")]
pub type TreePhiMapValue = __tree_2<
    __value_type<i32, *mut PhiMapValue>,
    MapValueComparePhiMapValueI32,
    ZoneAllocator<pair<i32, *mut PhiMapValue>>,
    ZoneAllocator<TreeNodePhiMapValue>,
>;

#[cfg(feature = "unittests")]
pub type TreeBlock_2 = __tree<__value_type<i32, *mut Block>, MapValueCompareBlockI32, allocator<pair<i32, *mut Block>>>;

#[cfg(feature = "v8")]
pub type TreeContextScopeInfo = __tree_2<
    __value_type<i32, ContextScopeInfo>,
    MapValueCompareContextScopeInfoI32,
    ZoneAllocator<pair<i32, ContextScopeInfo>>,
    ZoneAllocator<TreeNodeContextScopeInfo>,
>;

#[cfg(feature = "v8")]
pub type TreeInt32Constant = __tree_2<
    __value_type<i32, *mut Int32Constant>,
    MapValueCompareInt32ConstantI32,
    ZoneAllocator<pair<i32, *mut Int32Constant>>,
    ZoneAllocator<TreeNodeInt32Constant>,
>;

#[cfg(feature = "v8")]
pub type TreeSmiConstant = __tree_2<
    __value_type<i32, *mut SmiConstant>,
    MapValueCompareSmiConstantI32,
    ZoneAllocator<pair<i32, *mut SmiConstant>>,
    ZoneAllocator<TreeNodeSmiConstant>,
>;

#[cfg(feature = "v8")]
pub type TreeTaggedIndexConstant = __tree_2<
    __value_type<i32, *mut TaggedIndexConstant>,
    MapValueCompareTaggedIndexConstantI32,
    ZoneAllocator<pair<i32, *mut TaggedIndexConstant>>,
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
    __value_type<i32, *mut V8InspectorSessionImpl>,
    MapValueCompareV8InspectorSessionImplI32,
    allocator<pair<i32, *mut V8InspectorSessionImpl>>,
>;

#[cfg(feature = "v8")]
pub type TreeProtocolPromiseHandler = __tree<
    ValueTypeProtocolPromiseHandler,
    __map_value_compare<isize, PairIsizeConst, less<isize>>,
    allocator<PairIsizeConst>,
>;

#[cfg(feature = "v8")]
pub type TreeIntPtrConstant = __tree_2<
    __value_type<isize, *mut IntPtrConstant>,
    MapValueCompareIntPtrConstantIsize,
    ZoneAllocator<pair<isize, *mut IntPtrConstant>>,
    ZoneAllocator<TreeNodeIntPtrConstant>,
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
pub type TreeBranchCondition = __tree_2<
    __value_type<pair<*mut Node, usize>, BranchCondition>,
    MapValueCompareUsizeNodeBranchCondition,
    ZoneAllocatorNodePairBranchCondition,
    ZoneAllocator<TreeNodeBranchCondition>,
>;

#[cfg(feature = "v8")]
pub type TreeNodeWithType = __tree_2<
    __value_type<pair<*mut Node, usize>, NodeWithType>,
    MapValueCompareUsizeNodeNodeWithType,
    ZoneAllocatorNodePairNodeWithType,
    ZoneAllocator<TreeNodeNodeWithType>,
>;

#[cfg(feature = "v8")]
pub type TreeInstructionOperand = __tree_2<
    __value_type<pair<*mut ParallelMove, InstructionOperand>, InstructionOperand>,
    MapValueCompareInstructionOperand,
    ZoneAllocatorParallelMove,
    ZoneAllocator<TreeNodeInstructionOperand>,
>;

#[cfg(feature = "cctest")]
pub type TreeCcTest = __tree<
    __value_type<string, *mut CcTest>,
    MapValueCompareI8CharTraitsCcTestString,
    allocator<pair<string, *mut CcTest>>,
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
    __value_type<string, *const JsonObject>,
    MapValueCompareI8CharTraitsJsonObjectString,
    allocator<pair<string, *const JsonObject>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeAggregateType = __tree<
    __value_type<string, *const AggregateType>,
    MapValueCompareI8CharTraitsAggregateTypeString,
    allocator<pair<string, *const AggregateType>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeClassType = __tree<
    __value_type<string, *const ClassType>,
    MapValueCompareI8CharTraitsClassTypeString,
    allocator<pair<string, *const ClassType>>,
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
    __value_type<string, *mut BitFieldStructDeclaration>,
    MapValueCompareI8CharTraitsBitFieldStructDeclarationString,
    allocator<pair<string, *mut BitFieldStructDeclaration>>,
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

pub type TreeI8UniqueArray = __tree<
    __value_type<u32, VectorI8UniqueArray>,
    MapValueCompareI8UniqueArrayU32,
    allocator<pair<u32, VectorI8UniqueArray>>,
>;

pub type TreeU32U32Pair = __tree<__value_type<u32, u32>, MapValueCompareU32U32, allocator<pair<u32, u32>>>;

#[cfg(feature = "v8")]
pub type TreeInliningTree = __tree_2<
    __value_type<u32, Vector<*mut InliningTree>>,
    MapValueCompareInliningTreeU32,
    ZoneAllocator<pair<u32, Vector<*mut InliningTree>>>,
    ZoneAllocator<TreeNodeInliningTree>,
>;

#[cfg(feature = "v8")]
pub type TreeNodeObservation = __tree_2<
    __value_type<u32, *mut NodeObservation>,
    MapValueCompareNodeObservationU32,
    ZoneAllocator<pair<u32, *mut NodeObservation>>,
    ZoneAllocator<TreeNodeNodeObservation>,
>;

#[cfg(feature = "v8")]
pub type TreeNodePersistentMapU32 = __tree_2<
    __value_type<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
    MapValueCompareNodePersistentMapU32,
    ZoneAllocatorU32,
    ZoneAllocator<TreeNodeNodePersistentMapU32>,
>;

#[cfg(feature = "v8")]
pub type TreeUint32Constant = __tree_2<
    __value_type<u32, *mut Uint32Constant>,
    MapValueCompareUint32ConstantU32,
    ZoneAllocator<pair<u32, *mut Uint32Constant>>,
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
    __tree<__value_type<usize, pair<usize, *mut NativeModule>>, MapValueCompareUsizePairUsize, AllocatorUsize>;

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
    __tree<__value_type<usize, *mut JitPage>, MapValueCompareJitPageUsize, StlAllocator<pair<usize, *mut JitPage>>>;

pub type TreeWasmCodePointer = __tree<
    __value_type<usize, WasmCodePointer>,
    MapValueCompareWasmCodePointerUsize,
    allocator<pair<usize, WasmCodePointer>>,
>;

#[cfg(feature = "v8")]
pub type TreeFloat64Constant = __tree_2<
    __value_type<usize, *mut Float64Constant>,
    MapValueCompareFloat64ConstantUsize,
    ZoneAllocator<pair<usize, *mut Float64Constant>>,
    ZoneAllocator<TreeNodeFloat64Constant>,
>;

#[cfg(feature = "v8")]
pub type TreeHeapConstantUsize = __tree_2<
    __value_type<usize, *mut HeapConstant>,
    MapValueCompareHeapConstantUsize,
    ZoneAllocator<pair<usize, *mut HeapConstant>>,
    ZoneAllocator<TreeNodeHeapConstantUsize>,
>;

#[cfg(feature = "v8")]
pub type TreeHoleyFloat64Constant = __tree_2<
    __value_type<usize, *mut HoleyFloat64Constant>,
    MapValueCompareHoleyFloat64ConstantUsize,
    ZoneAllocator<pair<usize, *mut HoleyFloat64Constant>>,
    ZoneAllocator<TreeNodeHoleyFloat64Constant>,
>;

#[cfg(feature = "v8")]
pub type TreeWasmCodePtr =
    __tree<__value_type<usize, *mut WasmCode>, MapValueCompareWasmCodeUsize, allocator<pair<usize, *mut WasmCode>>>;

#[cfg(feature = "unittests")]
pub type TreeStringBasicStringCrashKeyId =
    __tree<__value_type<CrashKeyId, string>, MapValueCompareStringCrashKeyId, allocator<pair<CrashKeyId, string>>>;

#[cfg(feature = "shell")]
pub type TreeFunction = __tree<
    ValueTypeFunction,
    __map_value_compare<*mut Isolate, PairIsolateConstFunction, less<*mut Isolate>>,
    allocator<PairIsolateConstFunction>,
>;

#[cfg(feature = "v8")]
pub type TreeDefaultForegroundTaskRunner = __tree<
    __value_type<*mut Isolate, shared_ptr<DefaultForegroundTaskRunner>>,
    MapValueCompareDefaultForegroundTaskRunnerIsolate,
    allocator<pair<*mut Isolate, shared_ptr<DefaultForegroundTaskRunner>>>,
>;

#[cfg(feature = "v8")]
pub type TreeWasmCompileControls = __tree<
    __value_type<*mut Isolate, WasmCompileControls>,
    MapValueCompareWasmCompileControlsIsolate,
    allocator<pair<*mut Isolate, WasmCompileControls>>,
>;

#[cfg(feature = "unittests")]
pub type TreeI32UseCounterFeature = __tree<
    __value_type<UseCounterFeature, i32>,
    MapValueCompareI32UseCounterFeature,
    allocator<pair<UseCounterFeature, i32>>,
>;

#[cfg(feature = "v8")]
pub type TreeTree = __tree_2<
    __value_type<ConstVector<u32>, *mut Tree>,
    MapValueCompareU32Vector,
    ZoneAllocator<pair<ConstVector<u32>, *mut Tree>>,
    ZoneAllocator<TreeNodeTree>,
>;

#[cfg(feature = "v8")]
pub type TreeHeadAndTailIsolate = __tree<
    __value_type<*mut isolate::Isolate, HeadAndTail>,
    MapValueCompareHeadAndTailIsolate,
    allocator<pair<*mut isolate::Isolate, HeadAndTail>>,
>;

#[cfg(feature = "v8")]
pub type TreeI32Vector = __tree<
    ValueTypeI32Vector,
    __map_value_compare<*mut Label, PairLabelConst, less<*mut Label>>,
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
    __value_type<RootIndex, *mut RootConstant>,
    MapValueCompareRootConstantRootIndex,
    ZoneAllocator<pair<RootIndex, *mut RootConstant>>,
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
    __tree<__value_type<*mut Zone, usize>, MapValueCompareUsizeZone, allocator<pair<*mut Zone, usize>>>;

#[cfg(feature = "v8")]
pub type TreeAstNodeSourceRanges = __tree_2<
    __value_type<*mut ZoneObject, *mut AstNodeSourceRanges>,
    MapValueCompareAstNodeSourceRangesZoneObject,
    ZoneAllocator<pair<*mut ZoneObject, *mut AstNodeSourceRanges>>,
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
    __value_type<*mut BasicBlock, *mut Node>,
    MapValueCompareNodeBasicBlock,
    ZoneAllocator<pair<*mut BasicBlock, *mut Node>>,
    ZoneAllocator<TreeNodeNodeBasicBlock>,
>;

#[cfg(feature = "v8")]
pub type TreeNodeVector = __tree<
    ValueTypeNode,
    __map_value_compare<*mut CodeAssemblerVariableImpl, PairCodeAssemblerVariableImplConst, ImplComparator>,
    allocator<PairCodeAssemblerVariableImplConst>,
>;

#[cfg(feature = "v8")]
pub type TreeNodeCodeAssemblerVariableImpl = __tree<
    __value_type<*mut CodeAssemblerVariableImpl, *mut Node>,
    MapValueCompareNodeImplComparator,
    allocator<pair<*mut CodeAssemblerVariableImpl, *mut Node>>,
>;

#[cfg(feature = "v8")]
pub type TreeHeapConstantHeapObjectRef = __tree_2<
    __value_type<HeapObjectRef, *mut HeapConstant>,
    MapValueCompareHeapConstantHeapObjectRef,
    ZoneAllocator<pair<HeapObjectRef, *mut HeapConstant>>,
    ZoneAllocator<TreeNodeHeapConstantHeapObjectRef>,
>;

#[cfg(feature = "v8")]
pub type TreeTrustedConstant = __tree_2<
    __value_type<HeapObjectRef, *mut TrustedConstant>,
    MapValueCompareTrustedConstantHeapObjectRef,
    ZoneAllocator<pair<HeapObjectRef, *mut TrustedConstant>>,
    ZoneAllocator<TreeNodeTrustedConstant>,
>;

#[cfg(feature = "v8")]
pub type TreeUsePosition = __tree_2<
    __value_type<*mut InstructionOperand, *mut UsePosition>,
    MapValueCompareUsePositionInstructionOperand,
    ZoneAllocator<pair<*mut InstructionOperand, *mut UsePosition>>,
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
    __value_type<InstructionOperand, *mut Assessment>,
    MapValueCompareAssessment,
    ZoneAllocator<pair<InstructionOperand, *mut Assessment>>,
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
    __value_type<*mut Node, ZoneCompactSet<MapRef>>,
    MapValueCompareMapRefZoneCompactSetNode,
    ZoneAllocator<pair<*mut Node, ZoneCompactSet<MapRef>>>,
    ZoneAllocator<TreeNodeMapRefZoneCompactSet>,
>;

#[cfg(feature = "v8")]
pub type TreeNodeVector_2 = __tree_2<
    __value_type<*mut Node, NodeVector>,
    MapValueCompareNodeVectorNode,
    ZoneAllocator<pair<*mut Node, NodeVector>>,
    ZoneAllocator<TreeNodeNodeVector>,
>;

#[cfg(feature = "v8")]
pub type TreeFieldInfo = __tree_2<
    __value_type<*mut Node, CsaLoadEliminationFieldInfo>,
    MapValueCompareFieldInfoNode,
    ZoneAllocator<pair<*mut Node, CsaLoadEliminationFieldInfo>>,
    ZoneAllocator<TreeNodeFieldInfo>,
>;

#[cfg(feature = "v8")]
pub type TreeFieldInfo_2 = __tree_2<
    __value_type<*mut Node, LoadEliminationFieldInfo>,
    MapValueCompareFieldInfoNode_2,
    ZoneAllocator<pair<*mut Node, LoadEliminationFieldInfo>>,
    ZoneAllocator<TreeNodeFieldInfo_2>,
>;

#[cfg(feature = "v8")]
pub type TreeNodePersistentMapNodeFieldInfo = __tree_2<
    __value_type<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
    MapValueCompareNodePersistentMapNodeFieldInfo,
    ZoneAllocatorNodeFieldInfo,
    ZoneAllocator<TreeNodeNodePersistentMapNodeFieldInfo>,
>;

#[cfg(feature = "v8")]
pub type TreeNodePersistentMapNodeFieldOrElementValue = __tree_2<
    __value_type<*mut Node, PersistentMap<*mut Node, FieldOrElementValue>>,
    MapValueCompareNodePersistentMapNodeFieldOrElementValue,
    ZoneAllocatorNodeFieldOrElementValue,
    ZoneAllocator<TreeNodeNodePersistentMapNodeFieldOrElementValue>,
>;

#[cfg(feature = "v8")]
pub type TreeFieldOrElementValue = __tree_2<
    __value_type<*mut Node, FieldOrElementValue>,
    MapValueCompareFieldOrElementValueNode,
    ZoneAllocator<pair<*mut Node, FieldOrElementValue>>,
    ZoneAllocator<TreeNodeFieldOrElementValue>,
>;

#[cfg(feature = "v8")]
pub type TreeBlockAssessments = __tree_2<
    __value_type<RpoNumber, *mut BlockAssessments>,
    MapValueCompareBlockAssessmentsRpoNumber,
    ZoneAllocator<pair<RpoNumber, *mut BlockAssessments>>,
    ZoneAllocator<TreeNodeBlockAssessments>,
>;

#[cfg(feature = "v8")]
pub type TreeDelayedAssessments = __tree_2<
    __value_type<RpoNumber, *mut DelayedAssessments>,
    MapValueCompareDelayedAssessmentsRpoNumber,
    ZoneAllocator<pair<RpoNumber, *mut DelayedAssessments>>,
    ZoneAllocator<TreeNodeDelayedAssessments>,
>;

#[cfg(feature = "v8")]
pub type TreeChooseOneOfTwoPredecessorStatesDummy = __tree_2<
    __value_type<*mut TopLevelLiveRange, ChooseOneOfTwoPredecessorStatesDummy>,
    MapValueCompareChooseOneOfTwoPredecessorStatesDummyTopLevelLiveRange,
    ZoneAllocator<pair<*mut TopLevelLiveRange, ChooseOneOfTwoPredecessorStatesDummy>>,
    ZoneAllocator<TreeNodeChooseOneOfTwoPredecessorStatesDummy>,
>;

#[cfg(feature = "v8")]
pub type TreeComputeStateFromManyPredecessorsVote = __tree_2<
    __value_type<*mut TopLevelLiveRange, ComputeStateFromManyPredecessorsVote>,
    MapValueCompareComputeStateFromManyPredecessorsVote,
    ZoneAllocator<pair<*mut TopLevelLiveRange, ComputeStateFromManyPredecessorsVote>>,
    ZoneAllocator<TreeNodeComputeStateFromManyPredecessorsVote>,
>;

#[cfg(feature = "v8")]
pub type TreeI32TopLevelLiveRange = __tree_2<
    __value_type<*mut TopLevelLiveRange, i32>,
    MapValueCompareI32TopLevelLiveRange,
    ZoneAllocator<pair<*mut TopLevelLiveRange, i32>>,
    ZoneAllocator<TreeNodeI32TopLevelLiveRange>,
>;

#[cfg(feature = "v8")]
pub type TreeAllocatedOperandPtr = __tree_2<
    __value_type<*mut TopLevelLiveRange, *mut AllocatedOperand>,
    MapValueCompareAllocatedOperandTopLevelLiveRange,
    ZoneAllocator<pair<*mut TopLevelLiveRange, *mut AllocatedOperand>>,
    ZoneAllocator<TreeNodeAllocatedOperand>,
>;

#[cfg(feature = "v8")]
pub type TreeNodeVariable = __tree_2<
    __value_type<Variable, *mut Node>,
    MapValueCompareNodeVariable,
    ZoneAllocator<pair<Variable, *mut Node>>,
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
    __value_type<*mut InlinedAllocation, SmallZoneVector<*mut InlinedAllocation, 2>>,
    MapValueCompareInlinedAllocationInlinedAllocation,
    ZoneAllocatorInlinedAllocation,
    ZoneAllocator<TreeNodeInlinedAllocation>,
>;

#[cfg(feature = "v8")]
pub type TreeBoundsCheckInfo = __tree_2<
    __value_type<*mut ValueNode, BoundsCheckInfo>,
    MapValueCompareBoundsCheckInfoValueNode,
    ZoneAllocator<pair<*mut ValueNode, BoundsCheckInfo>>,
    ZoneAllocator<TreeNodeBoundsCheckInfo>,
>;

#[cfg(feature = "v8")]
pub type TreeNodeUse = __tree<
    __value_type<*mut ValueNode, LiveRangeAndNextUseProcessorNodeUse>,
    MapValueCompareNodeUseValueNode,
    allocator<pair<*mut ValueNode, LiveRangeAndNextUseProcessorNodeUse>>,
>;

#[cfg(feature = "v8")]
pub type TreeRange = __tree_2<
    __value_type<*mut ValueNode, Range>,
    MapValueCompareRangeValueNode,
    ZoneAllocator<pair<*mut ValueNode, Range>>,
    ZoneAllocator<TreeNodeRange>,
>;

#[cfg(feature = "v8")]
pub type TreeI32ZoneList = __tree_2<
    __value_type<*mut Capture, *mut ZoneList<i32>>,
    MapValueCompareI32ZoneList,
    ZoneAllocator<pair<*mut Capture, *mut ZoneList<i32>>>,
    ZoneAllocator<TreeNodeI32ZoneList>,
>;

#[cfg(feature = "v8")]
pub type TreeI32ZoneList_2 = __tree_2<
    __value_type<*mut Capture, *mut ZoneList<i32>>,
    MapValueCompareI32ZoneList_2,
    ZoneAllocator<pair<*mut Capture, *mut ZoneList<i32>>>,
    ZoneAllocator<TreeNodeI32ZoneList>,
>;

#[cfg(feature = "v8")]
pub type TreeI32ZoneList_3 = __tree_2<
    __value_type<*mut Capture, *mut ZoneList<i32>>,
    MapValueCompareI32ZoneList_3,
    ZoneAllocator<pair<*mut Capture, *mut ZoneList<i32>>>,
    ZoneAllocator<TreeNodeI32ZoneList>,
>;

#[cfg(feature = "v8")]
pub type TreeI32ZoneList_4 = __tree_2<
    __value_type<*mut Capture, *mut ZoneList<i32>>,
    MapValueCompareI32ZoneList_4,
    ZoneAllocator<pair<*mut Capture, *mut ZoneList<i32>>>,
    ZoneAllocator<TreeNodeI32ZoneList>,
>;

#[cfg(feature = "torque_base")]
pub type TreeInstanceTypeTreeInstanceTypeTree = __tree<
    ValueTypeInstanceTypeTreeInstanceTypeTree,
    __map_value_compare<*mut InstanceTypeTree, PairInstanceTypeTree, CompareUnconstrainedTypes>,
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
    __value_type<*mut rt::c_void, HeadAndTail>,
    MapValueCompareHeadAndTailVoidPtr,
    allocator<pair<*mut rt::c_void, HeadAndTail>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeSourceIdTorqueMacro = __tree<
    pair<*mut TorqueMacro, SourceId>,
    less<pair<*mut TorqueMacro, SourceId>>,
    allocator<pair<*mut TorqueMacro, SourceId>>,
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
    TupleValueNode,
    less<TupleValueNode>,
    ZoneAllocator<TupleValueNode>,
    ZoneAllocator<__tree_node<TupleValueNode, TupleValueNode>>,
>;

#[cfg(feature = "testing")]
pub type TreeUntypedFunctionMockerBase = __tree<
    *mut UntypedFunctionMockerBase,
    less<*mut UntypedFunctionMockerBase>,
    allocator<*mut UntypedFunctionMockerBase>,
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
    Handle<SourceTextModule>,
    AsyncEvaluationOrdinalCompare,
    ZoneAllocator<Handle<SourceTextModule>>,
    ZoneAllocatorSourceTextModuleTreeNode,
>;

#[cfg(feature = "unittests")]
pub type TreeNormalPage = __tree<*mut NormalPage, less<*mut NormalPage>, allocator<*mut NormalPage>>;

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
    __tree<*mut variables::Variable, less<*mut variables::Variable>, allocator<*mut variables::Variable>>;

#[cfg(feature = "v8")]
pub type TreeCodeAssemblerVariableImpl = __tree_2<
    *mut CodeAssemblerVariableImpl,
    ImplComparator,
    ZoneAllocator<*mut CodeAssemblerVariableImpl>,
    ZoneAllocator<__tree_node<*mut CodeAssemblerVariableImpl, *mut CodeAssemblerVariableImpl>>,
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
pub type TreeLiveRange = __tree_2<
    *mut LiveRange,
    UnhandledLiveRangeOrdering,
    ZoneAllocator<*mut LiveRange>,
    ZoneAllocator<__tree_node<*mut LiveRange, *mut LiveRange>>,
>;

#[cfg(feature = "v8")]
pub type TreeNodeNodeAllocator = __tree<*mut Node, less<*mut Node>, allocator<*mut Node>>;

#[cfg(feature = "v8")]
pub type TreeNodeNodeZoneAllocator =
    __tree_2<*mut Node, less<*mut Node>, ZoneAllocator<*mut Node>, ZoneAllocator<__tree_node<*mut Node, *mut Node>>>;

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
    *mut maglev_basic_block::BasicBlock,
    less<*mut maglev_basic_block::BasicBlock>,
    allocator<*mut maglev_basic_block::BasicBlock>,
>;

#[cfg(feature = "v8")]
pub type TreeInlinedAllocation = __tree_2<
    *mut InlinedAllocation,
    less<*mut InlinedAllocation>,
    ZoneAllocator<*mut InlinedAllocation>,
    ZoneAllocator<__tree_node<*mut InlinedAllocation, *mut InlinedAllocation>>,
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
    *mut ValueNode,
    less<*mut ValueNode>,
    ZoneAllocator<*mut ValueNode>,
    ZoneAllocator<__tree_node<*mut ValueNode, *mut ValueNode>>,
>;

#[cfg(feature = "unittests")]
pub type TreeNodeNodeAllocator_2 =
    __tree<*mut regexp_nodes::Node, less<*mut regexp_nodes::Node>, allocator<*mut regexp_nodes::Node>>;

#[cfg(feature = "torque_base")]
pub type TreeCppInclude = __tree<CppInclude, less<CppInclude>, allocator<CppInclude>>;

#[cfg(feature = "torque_base")]
pub type TreeSourceIdSourceId = __tree<SourceId, less<SourceId>, allocator<SourceId>>;

#[cfg(feature = "torque_base")]
pub type TreeSourcePositionSourcePosition = __tree<SourcePosition, less<SourcePosition>, allocator<SourcePosition>>;

#[cfg(feature = "v8")]
pub type TreeString16 = __tree<String16, less<String16>, allocator<String16>>;

pub type TreeVoid = __tree<*mut rt::c_void, less<*mut rt::c_void>, allocator<*mut rt::c_void>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_deleter<_Tp, _Compare, _Allocator, T> {
    pub __alloc: *mut T,
    pub _of: std::marker::PhantomData<(_Tp, _Compare, _Allocator)>,
}

impl<_Tp: Copy, _Compare: Copy, _Allocator: Copy, T: Copy> __tree_deleter<_Tp, _Compare, _Allocator, T> {
    #[inline]
    pub unsafe fn new(__alloc: *mut T) -> Self { Self { __alloc, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn call_tree_node_2<U: Copy>(this: *mut Self, __ptr: *mut __tree_node_2<_Tp, U>)
    where
        T: Deallocate<__tree_node_2<_Tp, U>>,
    {
        if __ptr.is_null() {
            return;
        }
        Self::call_tree_node_2::<U>(
            this,
            __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<_Tp, U>>(
                (*(__ptr as *mut __tree_end_node)).__left,
            ),
        );
        let right = (*__ptr).__right;
        allocator_traits::<T>::deallocate::<__tree_node_2<_Tp, U>>((*this).__alloc, __ptr, 1);
        Self::call_tree_node_2::<U>(
            this,
            __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<_Tp, U>>(right),
        );
    }

    #[inline]
    pub unsafe fn call<U: Copy>(this: *mut Self, __ptr: *mut __tree_node<_Tp, U>)
    where
        T: Deallocate<__tree_node<_Tp, U>>,
    {
        if __ptr.is_null() {
            return;
        }
        Self::call::<U>(
            this,
            __static_fancy_pointer_cast::<__tree_node_base, __tree_node<_Tp, U>>(
                (*(__ptr as *mut __tree_end_node)).__left,
            ),
        );
        let right = (*(__ptr as *mut __tree_node_base)).__right;
        allocator_traits::<T>::deallocate::<__tree_node<_Tp, U>>((*this).__alloc, __ptr, 1);
        Self::call::<U>(this, __static_fancy_pointer_cast::<__tree_node_base, __tree_node<_Tp, U>>(right));
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy, _Compare: Copy, T: Copy>
    __tree_deleter<_Tp, _Compare, ZoneAllocator<T>, ZoneAllocator<__tree_node<_Tp, T>>>
{
    #[inline]
    pub unsafe fn call_tree_node(this: *mut Self, __ptr: *mut __tree_node<_Tp, T>) {
        if __ptr.is_null() {
            return;
        }
        Self::call_tree_node(
            this,
            __static_fancy_pointer_cast::<__tree_node_base, __tree_node<_Tp, T>>(
                (*(__ptr as *mut __tree_end_node)).__left,
            ),
        );
        let right = (*(__ptr as *mut __tree_node_base)).__right;
        Self::call_tree_node(this, __static_fancy_pointer_cast::<__tree_node_base, __tree_node<_Tp, T>>(right));
    }
}

impl<_Tp: Copy, _Compare: Copy> __tree_deleter<_Tp, _Compare, allocator<_Tp>, allocator<__tree_node<_Tp, _Tp>>> {
    #[inline]
    pub unsafe fn call_tree_node(this: *mut Self, __ptr: *mut __tree_node<_Tp, _Tp>) {
        if __ptr.is_null() {
            return;
        }
        Self::call_tree_node(
            this,
            __static_fancy_pointer_cast::<__tree_node_base, __tree_node<_Tp, _Tp>>(
                (*(__ptr as *mut __tree_end_node)).__left,
            ),
        );
        let right = (*(__ptr as *mut __tree_node_base)).__right;
        allocator_traits::<allocator<__tree_node<_Tp, _Tp>>>::deallocate_allocator((*this).__alloc, __ptr, 1);
        Self::call_tree_node(this, __static_fancy_pointer_cast::<__tree_node_base, __tree_node<_Tp, _Tp>>(right));
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy, _Compare: Copy, T: Copy>
    __tree_deleter<_Tp, _Compare, ZoneAllocator<T>, ZoneAllocator<__tree_node_2<_Tp, T>>>
{
    #[inline]
    pub unsafe fn call_tree_node(this: *mut Self, __ptr: *mut __tree_node_2<_Tp, T>) {
        if __ptr.is_null() {
            return;
        }
        Self::call_tree_node(
            this,
            __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<_Tp, T>>(
                (*(__ptr as *mut __tree_end_node)).__left,
            ),
        );
        let right = (*__ptr).__right;
        Self::call_tree_node(this, __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<_Tp, T>>(right));
    }
}

impl<_Tp: Copy, _Compare: Copy, T: Copy> __tree_deleter<_Tp, _Compare, allocator<T>, allocator<__tree_node<_Tp, T>>> {
    #[inline]
    pub unsafe fn call_tree_node_3<U: Copy>(this: *mut Self, __ptr: *mut __tree_node<_Tp, T>)
    where
        T: Destroy<U, (), (), 0, 0, 0>,
    {
        if __ptr.is_null() {
            return;
        }
        Self::call_tree_node_3::<U>(
            this,
            __static_fancy_pointer_cast::<__tree_node_base, __tree_node<_Tp, T>>(
                (*(__ptr as *mut __tree_end_node)).__left,
            ),
        );
        let right = (*(__ptr as *mut __tree_node_base)).__right;
        allocator_traits::<allocator<__tree_node<_Tp, T>>>::destroy::<T, (), U, 0>(
            *(*this).__alloc,
            __tree_node::<_Tp, T>::__get_value(__ptr),
        );
        allocator_traits::<allocator<__tree_node<_Tp, T>>>::deallocate::<__tree_node<_Tp, T>>(
            (*this).__alloc,
            __ptr,
            1,
        );
        Self::call_tree_node_3::<U>(this, __static_fancy_pointer_cast::<__tree_node_base, __tree_node<_Tp, T>>(right));
    }

    #[inline]
    pub unsafe fn call_tree_node_4(this: *mut Self, __ptr: *mut __tree_node<_Tp, T>)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        if __ptr.is_null() {
            return;
        }
        Self::call_tree_node_4(
            this,
            __static_fancy_pointer_cast::<__tree_node_base, __tree_node<_Tp, T>>(
                (*(__ptr as *mut __tree_end_node)).__left,
            ),
        );
        let right = (*(__ptr as *mut __tree_node_base)).__right;
        allocator_traits::<allocator<__tree_node<_Tp, T>>>::destroy::<T, (), (), 0>(
            *(*this).__alloc,
            __tree_node::<_Tp, T>::__get_value(__ptr),
        );
        allocator_traits::<allocator<__tree_node<_Tp, T>>>::deallocate_allocator((*this).__alloc, __ptr, 1);
        Self::call_tree_node_4(this, __static_fancy_pointer_cast::<__tree_node_base, __tree_node<_Tp, T>>(right));
    }
}

impl<T: Copy, U: Copy, V: Copy>
    __tree_deleter<
        __value_type<T, U>,
        __map_value_compare<T, pair<T, U>, V>,
        allocator<pair<T, U>>,
        allocator<__tree_node<__value_type<T, U>, pair<T, U>>>,
    >
{
    #[inline]
    pub unsafe fn call_value_type(this: *mut Self, __ptr: *mut __tree_node<__value_type<T, U>, pair<T, U>>)
    where
        U: Destroy<(), (), (), 0, 0, 0>,
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        if __ptr.is_null() {
            return;
        }
        Self::call_value_type(
            this,
            __static_fancy_pointer_cast::<__tree_node_base, __tree_node<__value_type<T, U>, pair<T, U>>>(
                (*(__ptr as *mut __tree_end_node)).__left,
            ),
        );
        let right = (*(__ptr as *mut __tree_node_base)).__right;
        allocator_traits::<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>::destroy_pair::<T, U>(
            *(*this).__alloc,
            __tree_node::<__value_type<T, U>, pair<T, U>>::__get_value(__ptr),
        );
        allocator_traits::<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>::deallocate::<
            __tree_node<__value_type<T, U>, pair<T, U>>,
        >((*this).__alloc, __ptr, 1);
        Self::call_value_type(
            this,
            __static_fancy_pointer_cast::<__tree_node_base, __tree_node<__value_type<T, U>, pair<T, U>>>(right),
        );
    }
}

#[cfg(feature = "torque_base")]
impl<T: Copy, U: Copy>
    __tree_deleter<
        __value_type<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
        __map_value_compare<T, pair<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>, U>,
        allocator<pair<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>>,
        allocator<
            __tree_node<
                __value_type<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
                pair<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn call_value_type_5(
        this: *mut Self,
        __ptr: *mut __tree_node<
            __value_type<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
            pair<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
        >,
    ) {
        if __ptr.is_null() {
            return;
        }
        Self::call_value_type_5(
            this,
            __static_fancy_pointer_cast::<
                __tree_node_base,
                __tree_node<
                    __value_type<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
                    pair<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
                >,
            >((*(__ptr as *mut __tree_end_node)).__left),
        );
        let right = (*(__ptr as *mut __tree_node_base)).__right;
        allocator_traits::<
            allocator<
                __tree_node<
                    __value_type<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
                    pair<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
                >,
            >,
        >::destroy_pair_3::<T, InstanceTypeTree>(
            *(*this).__alloc,
            __tree_node::<
                __value_type<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
                pair<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
            >::__get_value(__ptr),
        );
        allocator_traits::<
            allocator<
                __tree_node<
                    __value_type<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
                    pair<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
                >,
            >,
        >::deallocate_allocator((*this).__alloc, __ptr, 1);
        Self::call_value_type_5(
            this,
            __static_fancy_pointer_cast::<
                __tree_node_base,
                __tree_node<
                    __value_type<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
                    pair<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
                >,
            >(right),
        );
    }
}

impl<T: Copy, U: Copy>
    __tree_deleter<
        __value_type<T, vector<U, allocator<U>>>,
        __map_value_compare<T, pair<T, vector<U, allocator<U>>>, less<T>>,
        allocator<pair<T, vector<U, allocator<U>>>>,
        allocator<__tree_node<__value_type<T, vector<U, allocator<U>>>, pair<T, vector<U, allocator<U>>>>>,
    >
{
    #[inline]
    pub unsafe fn call_value_type_3(
        this: *mut Self,
        __ptr: *mut __tree_node<__value_type<T, vector<U, allocator<U>>>, pair<T, vector<U, allocator<U>>>>,
    ) where
        U: Destroy<(), (), (), 0, 0, 0>,
    {
        if __ptr.is_null() {
            return;
        }
        Self::call_value_type_3(
            this,
            __static_fancy_pointer_cast::<
                __tree_node_base,
                __tree_node<__value_type<T, vector<U, allocator<U>>>, pair<T, vector<U, allocator<U>>>>,
            >((*(__ptr as *mut __tree_end_node)).__left),
        );
        let right = (*(__ptr as *mut __tree_node_base)).__right;
        allocator_traits::<
            allocator<__tree_node<__value_type<T, vector<U, allocator<U>>>, pair<T, vector<U, allocator<U>>>>>,
        >::destroy_pair_4::<T, U>(
            *(*this).__alloc,
            __tree_node::<__value_type<T, vector<U, allocator<U>>>, pair<T, vector<U, allocator<U>>>>::__get_value(
                __ptr,
            ),
        );
        allocator_traits::<
            allocator<__tree_node<__value_type<T, vector<U, allocator<U>>>, pair<T, vector<U, allocator<U>>>>>,
        >::deallocate::<__tree_node<__value_type<T, vector<U, allocator<U>>>, pair<T, vector<U, allocator<U>>>>>(
            (*this).__alloc,
            __ptr,
            1,
        );
        Self::call_value_type_3(
            this,
            __static_fancy_pointer_cast::<
                __tree_node_base,
                __tree_node<__value_type<T, vector<U, allocator<U>>>, pair<T, vector<U, allocator<U>>>>,
            >(right),
        );
    }
}

impl<T: Copy, U: Copy>
    __tree_deleter<
        __value_type<T, unique_ptr<U, default_delete<U>>>,
        __map_value_compare<T, pair<T, unique_ptr<U, default_delete<U>>>, less<T>>,
        allocator<pair<T, unique_ptr<U, default_delete<U>>>>,
        allocator<
            __tree_node<__value_type<T, unique_ptr<U, default_delete<U>>>, pair<T, unique_ptr<U, default_delete<U>>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn call_value_type_3(
        this: *mut Self,
        __ptr: *mut __tree_node<
            __value_type<T, unique_ptr<U, default_delete<U>>>,
            pair<T, unique_ptr<U, default_delete<U>>>,
        >,
    ) where
        U: Destroy<(), (), (), 0, 0, 0>,
    {
        if __ptr.is_null() {
            return;
        }
        Self::call_value_type_3(
            this,
            __static_fancy_pointer_cast::<
                __tree_node_base,
                __tree_node<
                    __value_type<T, unique_ptr<U, default_delete<U>>>,
                    pair<T, unique_ptr<U, default_delete<U>>>,
                >,
            >((*(__ptr as *mut __tree_end_node)).__left),
        );
        let right = (*(__ptr as *mut __tree_node_base)).__right;
        allocator_traits::<allocator<__tree_node<__value_type<T, unique_ptr<U, default_delete<U>>>, pair<T, unique_ptr<U, default_delete<U>>>>>>::destroy_pair_3::<T, U>(*(*this).__alloc, __tree_node::<__value_type<T, unique_ptr<U, default_delete<U>>>, pair<T, unique_ptr<U, default_delete<U>>>>::__get_value(__ptr));
        allocator_traits::<
            allocator<
                __tree_node<
                    __value_type<T, unique_ptr<U, default_delete<U>>>,
                    pair<T, unique_ptr<U, default_delete<U>>>,
                >,
            >,
        >::deallocate::<
            __tree_node<__value_type<T, unique_ptr<U, default_delete<U>>>, pair<T, unique_ptr<U, default_delete<U>>>>,
        >((*this).__alloc, __ptr, 1);
        Self::call_value_type_3(
            this,
            __static_fancy_pointer_cast::<
                __tree_node_base,
                __tree_node<
                    __value_type<T, unique_ptr<U, default_delete<U>>>,
                    pair<T, unique_ptr<U, default_delete<U>>>,
                >,
            >(right),
        );
    }

    #[inline]
    pub unsafe fn call_value_type_4(
        this: *mut Self,
        __ptr: *mut __tree_node<
            __value_type<T, unique_ptr<U, default_delete<U>>>,
            pair<T, unique_ptr<U, default_delete<U>>>,
        >,
    ) where
        U: Destroy<(), (), (), 0, 0, 0>,
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        if __ptr.is_null() {
            return;
        }
        Self::call_value_type_4(
            this,
            __static_fancy_pointer_cast::<
                __tree_node_base,
                __tree_node<
                    __value_type<T, unique_ptr<U, default_delete<U>>>,
                    pair<T, unique_ptr<U, default_delete<U>>>,
                >,
            >((*(__ptr as *mut __tree_end_node)).__left),
        );
        let right = (*(__ptr as *mut __tree_node_base)).__right;
        allocator_traits::<allocator<__tree_node<__value_type<T, unique_ptr<U, default_delete<U>>>, pair<T, unique_ptr<U, default_delete<U>>>>>>::destroy_pair_5::<T, U>(*(*this).__alloc, __tree_node::<__value_type<T, unique_ptr<U, default_delete<U>>>, pair<T, unique_ptr<U, default_delete<U>>>>::__get_value(__ptr));
        allocator_traits::<
            allocator<
                __tree_node<
                    __value_type<T, unique_ptr<U, default_delete<U>>>,
                    pair<T, unique_ptr<U, default_delete<U>>>,
                >,
            >,
        >::deallocate::<
            __tree_node<__value_type<T, unique_ptr<U, default_delete<U>>>, pair<T, unique_ptr<U, default_delete<U>>>>,
        >((*this).__alloc, __ptr, 1);
        Self::call_value_type_4(
            this,
            __static_fancy_pointer_cast::<
                __tree_node_base,
                __tree_node<
                    __value_type<T, unique_ptr<U, default_delete<U>>>,
                    pair<T, unique_ptr<U, default_delete<U>>>,
                >,
            >(right),
        );
    }
}

impl<T: Copy, U: Copy>
    __tree_deleter<
        __value_type<T, U>,
        __map_value_compare<T, pair<T, U>, less<T>>,
        allocator<pair<T, U>>,
        allocator<__tree_node<__value_type<T, U>, pair<T, U>>>,
    >
{
    #[inline]
    pub unsafe fn call_value_type_2(this: *mut Self, __ptr: *mut __tree_node<__value_type<T, U>, pair<T, U>>)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        if __ptr.is_null() {
            return;
        }
        Self::call_value_type_2(
            this,
            __static_fancy_pointer_cast::<__tree_node_base, __tree_node<__value_type<T, U>, pair<T, U>>>(
                (*(__ptr as *mut __tree_end_node)).__left,
            ),
        );
        let right = (*(__ptr as *mut __tree_node_base)).__right;
        allocator_traits::<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>::destroy_pair_2::<T, U>(
            *(*this).__alloc,
            __tree_node::<__value_type<T, U>, pair<T, U>>::__get_value(__ptr),
        );
        allocator_traits::<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>::deallocate::<
            __tree_node<__value_type<T, U>, pair<T, U>>,
        >((*this).__alloc, __ptr, 1);
        Self::call_value_type_2(
            this,
            __static_fancy_pointer_cast::<__tree_node_base, __tree_node<__value_type<T, U>, pair<T, U>>>(right),
        );
    }
}

#[cfg(feature = "shell")]
impl<T: Copy>
    __tree_deleter<
        __value_type<pair<string, ModuleType>, Global<T>>,
        __map_value_compare<
            pair<string, ModuleType>,
            pair<pair<string, ModuleType>, Global<T>>,
            less<pair<string, ModuleType>>,
        >,
        allocator<pair<pair<string, ModuleType>, Global<T>>>,
        allocator<
            __tree_node<__value_type<pair<string, ModuleType>, Global<T>>, pair<pair<string, ModuleType>, Global<T>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn call_string_pair(
        this: *mut Self,
        __ptr: *mut __tree_node<
            __value_type<pair<string, ModuleType>, Global<T>>,
            pair<pair<string, ModuleType>, Global<T>>,
        >,
    ) {
        if __ptr.is_null() {
            return;
        }
        Self::call_string_pair(
            this,
            __static_fancy_pointer_cast::<
                __tree_node_base,
                __tree_node<
                    __value_type<pair<string, ModuleType>, Global<T>>,
                    pair<pair<string, ModuleType>, Global<T>>,
                >,
            >((*(__ptr as *mut __tree_end_node)).__left),
        );
        let right = (*(__ptr as *mut __tree_node_base)).__right;
        allocator_traits::<allocator<__tree_node<__value_type<pair<string, ModuleType>, Global<T>>, pair<pair<string, ModuleType>, Global<T>>>>>::destroy_string_pair_pair(*(*this).__alloc, __tree_node::<__value_type<pair<string, ModuleType>, Global<T>>, pair<pair<string, ModuleType>, Global<T>>>::__get_value(__ptr));
        allocator_traits::<
            allocator<
                __tree_node<
                    __value_type<pair<string, ModuleType>, Global<T>>,
                    pair<pair<string, ModuleType>, Global<T>>,
                >,
            >,
        >::deallocate::<
            __tree_node<__value_type<pair<string, ModuleType>, Global<T>>, pair<pair<string, ModuleType>, Global<T>>>,
        >((*this).__alloc, __ptr, 1);
        Self::call_string_pair(
            this,
            __static_fancy_pointer_cast::<
                __tree_node_base,
                __tree_node<
                    __value_type<pair<string, ModuleType>, Global<T>>,
                    pair<pair<string, ModuleType>, Global<T>>,
                >,
            >(right),
        );
    }
}

impl<T: Copy>
    __tree_deleter<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, less<string>>,
        allocator<pair<string, T>>,
        allocator<__tree_node<__value_type<string, T>, pair<string, T>>>,
    >
{
    #[inline]
    pub unsafe fn call_string_value_type_2(
        this: *mut Self,
        __ptr: *mut __tree_node<__value_type<string, T>, pair<string, T>>,
    ) {
        if __ptr.is_null() {
            return;
        }
        Self::call_string_value_type_2(
            this,
            __static_fancy_pointer_cast::<__tree_node_base, __tree_node<__value_type<string, T>, pair<string, T>>>(
                (*(__ptr as *mut __tree_end_node)).__left,
            ),
        );
        let right = (*(__ptr as *mut __tree_node_base)).__right;
        allocator_traits::<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>::destroy_pair_2::<string, T>(
            *(*this).__alloc,
            __tree_node::<__value_type<string, T>, pair<string, T>>::__get_value(__ptr),
        );
        allocator_traits::<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>::deallocate_allocator(
            (*this).__alloc,
            __ptr,
            1,
        );
        Self::call_string_value_type_2(
            this,
            __static_fancy_pointer_cast::<__tree_node_base, __tree_node<__value_type<string, T>, pair<string, T>>>(
                right,
            ),
        );
    }

    #[inline]
    pub unsafe fn call_string_value_type(
        this: *mut Self,
        __ptr: *mut __tree_node<__value_type<string, T>, pair<string, T>>,
    ) where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        if __ptr.is_null() {
            return;
        }
        Self::call_string_value_type(
            this,
            __static_fancy_pointer_cast::<__tree_node_base, __tree_node<__value_type<string, T>, pair<string, T>>>(
                (*(__ptr as *mut __tree_end_node)).__left,
            ),
        );
        let right = (*(__ptr as *mut __tree_node_base)).__right;
        allocator_traits::<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>::destroy_pair::<string, T>(
            *(*this).__alloc,
            __tree_node::<__value_type<string, T>, pair<string, T>>::__get_value(__ptr),
        );
        allocator_traits::<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>::deallocate_allocator(
            (*this).__alloc,
            __ptr,
            1,
        );
        Self::call_string_value_type(
            this,
            __static_fancy_pointer_cast::<__tree_node_base, __tree_node<__value_type<string, T>, pair<string, T>>>(
                right,
            ),
        );
    }
}

#[cfg(feature = "torque_base")]
impl<T: Copy>
    __tree_deleter<
        __value_type<SourceId, vector<T, allocator<T>>>,
        __map_value_compare<SourceId, pair<SourceId, vector<T, allocator<T>>>, less<SourceId>>,
        allocator<pair<SourceId, vector<T, allocator<T>>>>,
        allocator<
            __tree_node<__value_type<SourceId, vector<T, allocator<T>>>, pair<SourceId, vector<T, allocator<T>>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn call_source_id(
        this: *mut Self,
        __ptr: *mut __tree_node<
            __value_type<SourceId, vector<T, allocator<T>>>,
            pair<SourceId, vector<T, allocator<T>>>,
        >,
    ) {
        if __ptr.is_null() {
            return;
        }
        Self::call_source_id(
            this,
            __static_fancy_pointer_cast::<
                __tree_node_base,
                __tree_node<__value_type<SourceId, vector<T, allocator<T>>>, pair<SourceId, vector<T, allocator<T>>>>,
            >((*(__ptr as *mut __tree_end_node)).__left),
        );
        let right = (*(__ptr as *mut __tree_node_base)).__right;
        allocator_traits::<allocator<__tree_node<__value_type<SourceId, vector<T, allocator<T>>>, pair<SourceId, vector<T, allocator<T>>>>>>::destroy_source_id(*(*this).__alloc, __tree_node::<__value_type<SourceId, vector<T, allocator<T>>>, pair<SourceId, vector<T, allocator<T>>>>::__get_value(__ptr));
        allocator_traits::<
            allocator<
                __tree_node<__value_type<SourceId, vector<T, allocator<T>>>, pair<SourceId, vector<T, allocator<T>>>>,
            >,
        >::deallocate_allocator((*this).__alloc, __ptr, 1);
        Self::call_source_id(
            this,
            __static_fancy_pointer_cast::<
                __tree_node_base,
                __tree_node<__value_type<SourceId, vector<T, allocator<T>>>, pair<SourceId, vector<T, allocator<T>>>>,
            >(right),
        );
    }
}

impl<_Tp: Copy> __tree_deleter<_Tp, less<_Tp>, allocator<_Tp>, allocator<__tree_node_2<_Tp>>> {
    #[inline]
    pub unsafe fn call_tree_node(this: *mut Self, __ptr: *mut __tree_node_2<_Tp>) {
        if __ptr.is_null() {
            return;
        }
        Self::call_tree_node(
            this,
            __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<_Tp>>(
                (*(__ptr as *mut __tree_end_node)).__left,
            ),
        );
        let right = (*__ptr).__right;
        allocator_traits::<allocator<__tree_node_2<_Tp>>>::deallocate_allocator((*this).__alloc, __ptr, 1);
        Self::call_tree_node(this, __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<_Tp>>(right));
    }
}

impl<_Tp: Copy, _Compare: Copy, _Allocator: Copy> __tree<_Tp, _Compare, _Allocator> {
    #[inline]
    pub unsafe fn __end_node_mut(this: *mut Self) -> *mut __tree_end_node {
        pointer_traits::<*mut __tree_end_node>::pointer_to(&raw mut (*this).__end_node)
    }

    #[inline]
    pub unsafe fn __end_node(this: *const Self) -> *mut __tree_end_node {
        pointer_traits::<*mut __tree_end_node>::pointer_to(&raw const (*this).__end_node as *mut __tree_end_node)
    }

    #[inline]
    pub unsafe fn __node_alloc_mut<T: Copy>(this: *mut Self) -> *mut T { &raw mut (*this).__begin_node as *mut T }

    #[inline]
    pub unsafe fn __node_alloc<T: Copy>(this: *const Self) -> *const T { &raw const (*this).__begin_node as *const T }

    #[inline]
    pub unsafe fn __alloc<T: Copy, U: Copy>(this: *const Self) -> _Allocator
    where
        _Allocator: container_memory::New<T, U>,
    {
        <_Allocator as container_memory::New<T, U>>::new(*Self::__node_alloc::<T>(this))
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).__size }

    #[inline]
    pub unsafe fn value_comp_mut(this: *mut Self) -> *mut _Compare { &raw mut (*this).__begin_node as *mut _Compare }

    #[inline]
    pub unsafe fn value_comp(this: *const Self) -> *const _Compare {
        &raw const (*this).__begin_node as *const _Compare
    }

    #[inline]
    pub unsafe fn __root<T: Copy>(this: *const Self) -> *mut T {
        __static_fancy_pointer_cast::<__tree_node_base, T>((*Self::__end_node(this)).__left)
    }

    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base {
        &raw mut (*Self::__end_node(this)).__left
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, __comp: _Compare) {
        (*this).__end_node = __tree_end_node::new();
        (*this).__size = 0;
        (*this).__begin_node = Self::__end_node_mut(this);
    }

    #[inline]
    pub unsafe fn destroy_4<T: Copy, U: Copy>(this: *mut Self)
    where
        U: Deallocate<__tree_node<_Tp, T>>,
    {
        Self::destroy_with_nd_tree_node::<T, U>(this, Self::__root::<__tree_node<_Tp, T>>(this));
    }

    #[inline]
    pub unsafe fn begin_mut<T: Copy>(this: *mut Self) -> __tree_iterator<_Tp, *mut T> {
        __tree_iterator::<_Tp, *mut T>::with_p_void((*this).__begin_node)
    }

    #[inline]
    pub unsafe fn begin<T: Copy>(this: *const Self) -> __tree_const_iterator<_Tp, *mut T> {
        __tree_const_iterator::<_Tp, *mut T>::with_p_void((*this).__begin_node)
    }

    #[inline]
    pub unsafe fn end_mut<T: Copy>(this: *mut Self) -> __tree_iterator<_Tp, *mut T> {
        __tree_iterator::<_Tp, *mut T>::with_p_void(Self::__end_node_mut(this))
    }

    #[inline]
    pub unsafe fn end<T: Copy>(this: *const Self) -> __tree_const_iterator<_Tp, *mut T> {
        __tree_const_iterator::<_Tp, *mut T>::with_p_void(Self::__end_node(this))
    }

    #[inline]
    pub unsafe fn __lower_bound_unique<_Key: Copy, T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        __v: *const _Key,
    ) -> __tree_iterator<_Tp, *mut __tree_node<_Tp, T>>
    where
        Self: LowerUpperBoundUniqueImpl<_Key, U, V>,
    {
        __tree_iterator::<_Tp, *mut __tree_node<_Tp, T>>::with_p_void(
            <Self as LowerUpperBoundUniqueImpl<_Key, U, V>>::__lower_upper_bound_unique_impl(this, __v),
        )
    }

    #[inline]
    pub unsafe fn destroy_with_nd_tree_node<T: Copy, U: Copy>(this: *mut Self, __nd: *mut __tree_node<_Tp, T>)
    where
        U: Deallocate<__tree_node<_Tp, T>>,
    {
        __tree_deleter::<_Tp, _Compare, _Allocator, U>::call::<T>(
            &mut __tree_deleter::<_Tp, _Compare, _Allocator, U>::new(&raw mut (*this).__begin_node as *mut U),
            __nd,
        );
    }

    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node,
        __child: *mut *mut __tree_node_base,
        __new_node: *mut __tree_node_base,
    ) {
        (*(__new_node as *mut __tree_end_node)).__left = std::ptr::null_mut::<__tree_node_base>();
        (*__new_node).__right = std::ptr::null_mut::<__tree_node_base>();
        (*__new_node).__parent = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node).__left.is_null() {
            (*this).__begin_node =
                __static_fancy_pointer_cast::<__tree_node_base, __tree_end_node>((*(*this).__begin_node).__left);
        }
        __tree_balance_after_insert((*Self::__end_node_mut(this)).__left, *__child);
        (*this).__size = (*this).__size.wrapping_add(1);
    }

    pub unsafe fn __remove_node_pointer<T: Copy>(this: *mut Self, __ptr: *mut T) -> __tree_iterator<_Tp, *mut T> {
        let mut r = __tree_iterator::<_Tp, *mut T>::with_p(__ptr);
        __tree_iterator::<_Tp, *mut T>::inc(&raw mut r);
        if (*this).__begin_node == __ptr as *mut __tree_end_node {
            (*this).__begin_node = r.__ptr;
        }
        (*this).__size = (*this).__size.wrapping_sub(1);
        __tree_remove((*Self::__end_node_mut(this)).__left, __static_fancy_pointer_cast::<T, __tree_node_base>(__ptr));
        r
    }

    pub unsafe fn erase<T: Copy, U: Copy>(
        this: *mut Self,
        __p: __tree_const_iterator<_Tp, *mut T>,
    ) -> __tree_iterator<_Tp, *mut T>
    where
        U: Deallocate<T>,
    {
        let np = __tree_const_iterator::<_Tp, *mut T>::__get_np(&raw const __p);
        let r = Self::__remove_node_pointer::<T>(this, np);
        let na = Self::__node_alloc_mut::<U>(this);
        allocator_traits::<U>::deallocate::<T>(na, np, 1);
        r
    }

    pub unsafe fn erase_with_l<T: Copy, U: Copy>(
        this: *mut Self,
        mut __f: __tree_const_iterator<_Tp, *mut __tree_node<_Tp, T>>,
        __l: __tree_const_iterator<_Tp, *mut __tree_node<_Tp, T>>,
    ) -> __tree_iterator<_Tp, *mut __tree_node<_Tp, T>>
    where
        U: Deallocate<__tree_node<_Tp, T>>,
    {
        while ne_tree_const_iterator::<_Tp, __tree_node<_Tp, T>>(__f, __l) {
            __f = __tree_const_iterator::<_Tp, *mut __tree_node<_Tp, T>>::from___tree_iterator(Self::erase::<
                __tree_node<_Tp, T>,
                U,
            >(this, __f));
        }
        __tree_iterator::with_p_void(__l.__ptr)
    }
}

impl<_Tp: Copy, _Compare: Copy, _Allocator: Copy, T: Copy> __tree_2<_Tp, _Compare, _Allocator, T> {
    #[inline]
    pub unsafe fn __end_node_mut(this: *mut Self) -> *mut __tree_end_node {
        pointer_traits::<*mut __tree_end_node>::pointer_to(&raw mut (*this).__end_node)
    }

    #[inline]
    pub unsafe fn __end_node(this: *const Self) -> *mut __tree_end_node {
        pointer_traits::<*mut __tree_end_node>::pointer_to(&raw const (*this).__end_node as *mut __tree_end_node)
    }

    #[inline]
    pub unsafe fn __node_alloc_mut(this: *mut Self) -> *mut T { &raw mut (*this).__node_alloc }

    #[inline]
    pub unsafe fn __root<U: Copy>(this: *const Self) -> *mut U {
        __static_fancy_pointer_cast::<__tree_node_base, U>((*Self::__end_node(this)).__left)
    }

    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base {
        &raw mut (*Self::__end_node(this)).__left
    }

    #[inline]
    pub unsafe fn destroy<U: Copy>(this: *mut Self)
    where
        __tree_deleter<_Tp, _Compare, _Allocator, T>: memory::Call<U, ()>,
    {
        Self::destroy_with_nd::<U>(this, Self::__root::<U>(this));
    }

    #[inline]
    pub unsafe fn begin_mut<U: Copy>(this: *mut Self) -> __tree_iterator<_Tp, *mut U> {
        __tree_iterator::<_Tp, *mut U>::with_p_void((*this).__begin_node)
    }

    #[inline]
    pub unsafe fn end_mut<U: Copy>(this: *mut Self) -> __tree_iterator<_Tp, *mut U> {
        __tree_iterator::<_Tp, *mut U>::with_p_void(Self::__end_node_mut(this))
    }

    #[inline]
    pub unsafe fn destroy_with_nd<U: Copy>(this: *mut Self, __nd: *mut U)
    where
        __tree_deleter<_Tp, _Compare, _Allocator, T>: memory::Call<U, ()>,
    {
        <__tree_deleter<_Tp, _Compare, _Allocator, T> as memory::Call<U, ()>>::call(
            &mut __tree_deleter::<_Tp, _Compare, _Allocator, T>::new(&raw mut (*this).__node_alloc),
            __nd,
        );
    }

    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node,
        __child: *mut *mut __tree_node_base,
        __new_node: *mut __tree_node_base,
    ) {
        (*(__new_node as *mut __tree_end_node)).__left = std::ptr::null_mut::<__tree_node_base>();
        (*__new_node).__right = std::ptr::null_mut::<__tree_node_base>();
        (*__new_node).__parent = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node).__left.is_null() {
            (*this).__begin_node =
                __static_fancy_pointer_cast::<__tree_node_base, __tree_end_node>((*(*this).__begin_node).__left);
        }
        __tree_balance_after_insert((*Self::__end_node_mut(this)).__left, *__child);
        (*this).__size = (*this).__size.wrapping_add(1);
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_4<U: Copy, V: Copy>(
        this: *mut Self,
        __args: *const U,
    ) -> unique_ptr_2<V, __tree_node_destructor<T>>
    where
        unique_ptr_2<V, __tree_node_destructor<T>>: rt::Destroy,
        T: Allocate<V>,
        V: ConstructWithNaCopyAssignable<*mut T, U, T, *const U>,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<V, __tree_node_destructor<T>>>::with_p_move(
            allocator_traits::<T>::allocate::<V>(na, 1),
            __tree_node_destructor::<T>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_ref_tree_node::<V, *mut T, U, T, *const U>(
            <unique_ptr_2<V, __tree_node_destructor<T>>>::deref(&raw const h),
            na,
            *__args,
        );
        (*<unique_ptr_2<V, __tree_node_destructor<T>>>::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy, _Compare: Copy, T: Copy> __tree_2<_Tp, _Compare, ZoneAllocator<T>, ZoneAllocator<__tree_node<_Tp, T>>> {
    #[inline]
    pub unsafe fn __node_alloc(this: *const Self) -> *const ZoneAllocator<__tree_node<_Tp, T>> {
        &raw const (*this).__node_alloc
    }

    #[inline]
    pub unsafe fn find_mut_2<_Key: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        __key: *const _Key,
    ) -> __tree_iterator<_Tp, *mut __tree_node<_Tp, T>>
    where
        U: New<_Compare> + CallTopLevelLiveRange<_Key, T, V, _Key>,
        __lazy_compare_result<V, _Key>: Less + Greater,
    {
        let __match = Self::__find_equal_mut_2::<_Key, U, V, _Key>(this, __key).second;
        if (*__match).is_null() {
            return Self::end_mut::<__tree_node<_Tp, T>>(this);
        }
        __tree_iterator::with_p(__static_fancy_pointer_cast::<__tree_node_base, __tree_node<_Tp, T>>(*__match))
    }

    #[inline]
    pub unsafe fn __find_equal_3<_Key: Copy, U: Copy, V: Copy>(
        this: *const Self,
        __v: *const _Key,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base>
    where
        U: New<_Compare> + CallTopLevelLiveRange<_Key, T, V, _Key>,
        __lazy_compare_result<V, _Key>: Less + Greater,
    {
        Self::__find_equal_mut_2::<_Key, U, V, _Key>(this as *mut Self, __v)
    }

    pub unsafe fn construct_copy(this: *mut Self, __t: *const Self)
    where
        Self: CopyConstructTreeBlock<_Tp, T>,
    {
        (*this).__begin_node = Self::__end_node_mut(this);
        (*this).__end_node = __tree_end_node::new();
        (*this).__node_alloc =
            allocator_traits::<ZoneAllocator<__tree_node<_Tp, T>>>::select_on_container_copy_construction(
                *Self::__node_alloc(__t),
            );
        (*this).__size = 0;
        _ = *Self::value_comp(__t);
        if Self::size(__t) == 0 {
            return;
        }
        *Self::__root_ptr(this) =
            __static_fancy_pointer_cast::<__tree_node<_Tp, T>, __tree_node_base>(<Self as CopyConstructTreeBlock<
                _Tp,
                T,
            >>::__copy_construct_tree(
                this,
                Self::__root::<__tree_node<_Tp, T>>(__t),
            ));
        (*(Self::__root::<__tree_node<_Tp, T>>(this) as *mut __tree_node_base)).__parent = Self::__end_node_mut(this);
        (*this).__begin_node = __static_fancy_pointer_cast::<__tree_node_base, __tree_end_node>(__tree_min(
            (*Self::__end_node_mut(this)).__left,
        ));
        (*this).__size = Self::size(__t);
    }

    /// FIXME: Make this function const qualified. Unfortunately doing so
    /// breaks existing code which uses non-const callable comparators.
    pub unsafe fn __find_equal_mut_2<_Key: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        __v: *const _Key,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base>
    where
        U: New<_Compare> + CallTopLevelLiveRange<_Key, T, V, W>,
        __lazy_compare_result<V, W>: Less + Greater,
    {
        let mut nd = Self::__root::<__tree_node<_Tp, T>>(this);
        if nd.is_null() {
            let end = Self::__end_node_mut(this);
            return pair::with_u1(end, &raw mut (*end).__left);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = Self::value_comp_mut(this);
        let comp = <U as New<_Compare>>::new(transparent);
        loop {
            let comp_res = <U as CallTopLevelLiveRange<_Key, T, V, W>>::call(
                &raw const comp,
                __v,
                __tree_node::<_Tp, T>::__get_value(nd),
            );
            if <__lazy_compare_result<V, W> as Less>::__less(&raw const comp_res) {
                if (*(nd as *mut __tree_end_node)).__left.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<__tree_node<_Tp, T>, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_end_node)).__left,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_end_node)).__left;
                nd = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<_Tp, T>>(
                    (*(nd as *mut __tree_end_node)).__left,
                );
            } else if <__lazy_compare_result<V, W> as Greater>::__greater(&raw const comp_res) {
                if (*(nd as *mut __tree_node_base)).__right.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<__tree_node<_Tp, T>, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_node_base)).__right,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_node_base)).__right;
                nd = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<_Tp, T>>(
                    (*(nd as *mut __tree_node_base)).__right,
                );
            } else {
                return pair::with_u1(
                    __static_fancy_pointer_cast::<__tree_node<_Tp, T>, __tree_end_node>(nd),
                    node_ptr,
                );
            }
        }
    }

    pub unsafe fn __find_equal_mut<_Key: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        __v: *const _Key,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base>
    where
        _Compare: AsTransparent<U, V>,
        W: New<U> + CallTopLevelLiveRange<_Key, T, LessVoid, V>,
        __lazy_compare_result<LessVoid, V>: Less_2 + Greater_2,
    {
        let mut nd = Self::__root::<__tree_node<_Tp, T>>(this);
        if nd.is_null() {
            let end = Self::__end_node_mut(this);
            return pair::with_u1(end, &raw mut (*end).__left);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = <_Compare as AsTransparent<U, V>>::__as_transparent(*Self::value_comp_mut(this));
        let comp = <W as New<U>>::new(&raw const transparent);
        loop {
            let comp_res = <W as CallTopLevelLiveRange<_Key, T, LessVoid, V>>::call(
                &raw const comp,
                __v,
                __tree_node::<_Tp, T>::__get_value(nd),
            );
            if <__lazy_compare_result<LessVoid, V> as Less_2>::__less(&raw const comp_res) {
                if (*(nd as *mut __tree_end_node)).__left.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<__tree_node<_Tp, T>, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_end_node)).__left,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_end_node)).__left;
                nd = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<_Tp, T>>(
                    (*(nd as *mut __tree_end_node)).__left,
                );
            } else if <__lazy_compare_result<LessVoid, V> as Greater_2>::__greater(&raw const comp_res) {
                if (*(nd as *mut __tree_node_base)).__right.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<__tree_node<_Tp, T>, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_node_base)).__right,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_node_base)).__right;
                nd = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<_Tp, T>>(
                    (*(nd as *mut __tree_node_base)).__right,
                );
            } else {
                return pair::with_u1(
                    __static_fancy_pointer_cast::<__tree_node<_Tp, T>, __tree_end_node>(nd),
                    node_ptr,
                );
            }
        }
    }

    pub unsafe fn __construct_node_7(
        this: *mut Self,
        __args: *const T,
    ) -> unique_ptr_2<__tree_node<_Tp, T>, __tree_node_destructor<ZoneAllocator<__tree_node<_Tp, T>>>>
    where
        unique_ptr_2<__tree_node<_Tp, T>, __tree_node_destructor<ZoneAllocator<__tree_node<_Tp, T>>>>: rt::Destroy,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<__tree_node<_Tp, T>, __tree_node_destructor<ZoneAllocator<__tree_node<_Tp, T>>>>>::with_p_move(allocator_traits::<ZoneAllocator<__tree_node<_Tp, T>>>::allocate::<__tree_node<_Tp, T>>(na, 1), __tree_node_destructor::<ZoneAllocator<__tree_node<_Tp, T>>>::new(na, false));
        let _h = rt::guard(&raw mut h);
        __construct_at_ref_tree_node_2::<
            _Tp,
            T,
            *mut ZoneAllocator<__tree_node<_Tp, T>>,
            ZoneAllocator<__tree_node<_Tp, T>>,
        >(
            <unique_ptr_2<__tree_node<_Tp, T>, __tree_node_destructor<ZoneAllocator<__tree_node<_Tp, T>>>>>::deref(
                &raw const h,
            ),
            na,
            __args,
        );
        (*<unique_ptr_2<__tree_node<_Tp, T>, __tree_node_destructor<ZoneAllocator<__tree_node<_Tp, T>>>>>::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __erase_unique_2<_Key: Copy, U: Copy, V: Copy>(this: *mut Self, __k: *const _Key) -> usize
    where
        U: New<_Compare> + CallTopLevelLiveRange<_Key, T, V, _Key>,
        __lazy_compare_result<V, _Key>: Less + Greater,
    {
        let i = Self::find_mut_2::<_Key, U, V>(this, __k);
        if eq::<_Tp, __tree_node<_Tp, T>>(i, Self::end_mut::<__tree_node<_Tp, T>>(this)) {
            return 0;
        }
        Self::erase(this, __tree_const_iterator::<_Tp, *mut __tree_node<_Tp, T>>::from___tree_iterator(i));
        1
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy, _Compare: Copy, T: Copy, U: Copy> __tree_2<_Tp, _Compare, ZoneAllocator<T>, ZoneAllocator<U>> {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).__size }

    #[inline]
    pub unsafe fn value_comp_mut(this: *mut Self) -> *mut _Compare { &raw mut (*this).__begin_node as *mut _Compare }

    #[inline]
    pub unsafe fn value_comp(this: *const Self) -> *const _Compare {
        &raw const (*this).__begin_node as *const _Compare
    }

    #[inline]
    pub unsafe fn construct_with_a(this: *mut Self, __comp: _Compare, __a: ZoneAllocator<T>) {
        (*this).__begin_node = std::ptr::null_mut::<__tree_end_node>();
        (*this).__end_node = __tree_end_node::new();
        (*this).__node_alloc = ZoneAllocator::<U>::from_other::<T>(__a);
        (*this).__size = 0;
        (*this).__begin_node = Self::__end_node_mut(this);
    }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> __tree_const_iterator<_Tp, *mut U> {
        __tree_const_iterator::<_Tp, *mut U>::with_p_void((*this).__begin_node)
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> __tree_const_iterator<_Tp, *mut U> {
        __tree_const_iterator::<_Tp, *mut U>::with_p_void(Self::__end_node(this))
    }

    #[inline]
    pub unsafe fn find_mut<_Key: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        __key: *const _Key,
    ) -> __tree_iterator<_Tp, *mut U>
    where
        Self: FindEqualAstRawString<_Key, V, W, X>,
    {
        let __match = <Self as FindEqualAstRawString<_Key, V, W, X>>::__find_equal(this, __key).second;
        if (*__match).is_null() {
            return Self::end_mut::<U>(this);
        }
        __tree_iterator::with_p(__static_fancy_pointer_cast::<__tree_node_base, U>(*__match))
    }

    #[inline]
    pub unsafe fn find<_Key: Copy, V: Copy, W: Copy>(
        this: *const Self,
        __key: *const _Key,
    ) -> __tree_const_iterator<_Tp, *mut U>
    where
        Self: FindEqualI32<_Key, V, W>,
    {
        let __match = <Self as FindEqualI32<_Key, V, W>>::__find_equal(this, __key).second;
        if (*__match).is_null() {
            return Self::end(this);
        }
        __tree_const_iterator::with_p(__static_fancy_pointer_cast::<__tree_node_base, U>(*__match))
    }

    #[inline]
    pub unsafe fn __find_equal<_Key: Copy, V: Copy, W: Copy, X: Copy>(
        this: *const Self,
        __v: *const _Key,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base>
    where
        Self: FindEqualAstRawString<_Key, V, W, X>,
    {
        <Self as FindEqualAstRawString<_Key, V, W, X>>::__find_equal(this as *mut Self, __v)
    }

    pub unsafe fn __construct_node_5<_Args0: Copy>(
        this: *mut Self,
        __args: *mut T,
    ) -> unique_ptr_2<U, __tree_node_destructor<ZoneAllocator<U>>>
    where
        unique_ptr_2<U, __tree_node_destructor<ZoneAllocator<U>>>: rt::Destroy,
        U: ConstructWithNaCopyAssignable<*mut ZoneAllocator<U>, T, ZoneAllocator<U>, _Args0>,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<U, __tree_node_destructor<ZoneAllocator<U>>>>::with_p_move(
            allocator_traits::<ZoneAllocator<U>>::allocate::<U>(na, 1),
            __tree_node_destructor::<ZoneAllocator<U>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_ref_tree_node::<U, *mut ZoneAllocator<U>, T, ZoneAllocator<U>, _Args0>(
            <unique_ptr_2<U, __tree_node_destructor<ZoneAllocator<U>>>>::deref(&raw const h),
            na,
            *__args,
        );
        (*<unique_ptr_2<U, __tree_node_destructor<ZoneAllocator<U>>>>::get_deleter(&raw mut h)).__value_constructed =
            true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __remove_node_pointer(this: *mut Self, __ptr: *mut U) -> __tree_iterator<_Tp, *mut U> {
        let mut r = __tree_iterator::<_Tp, *mut U>::with_p(__ptr);
        __tree_iterator::<_Tp, *mut U>::inc(&raw mut r);
        if (*this).__begin_node == __ptr as *mut __tree_end_node {
            (*this).__begin_node = r.__ptr;
        }
        (*this).__size = (*this).__size.wrapping_sub(1);
        __tree_remove((*Self::__end_node_mut(this)).__left, __static_fancy_pointer_cast::<U, __tree_node_base>(__ptr));
        r
    }

    pub unsafe fn erase(this: *mut Self, __p: __tree_const_iterator<_Tp, *mut U>) -> __tree_iterator<_Tp, *mut U> {
        let np = __tree_const_iterator::<_Tp, *mut U>::__get_np(&raw const __p);
        let r = Self::__remove_node_pointer(this, np);
        r
    }

    pub unsafe fn __erase_unique<_Key: Copy, V: Copy, W: Copy, X: Copy>(this: *mut Self, __k: *const _Key) -> usize
    where
        Self: FindEqualAstRawString<_Key, V, W, X>,
    {
        let i = Self::find_mut::<_Key, V, W, X>(this, __k);
        if eq::<_Tp, U>(i, Self::end_mut::<U>(this)) {
            return 0;
        }
        Self::erase(this, __tree_const_iterator::<_Tp, *mut U>::from___tree_iterator(i));
        1
    }
}

impl<_Allocator: Copy, T: Copy> __tree_2<i32, less<i32>, _Allocator, T> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, __a: _Allocator)
    where
        T: container_memory::New<_Allocator, i32>,
    {
        (*this).__begin_node = std::ptr::null_mut::<__tree_end_node>();
        (*this).__end_node = __tree_end_node::new();
        (*this).__node_alloc = <T as container_memory::New<_Allocator, i32>>::new(__a);
        (*this).__size = 0;
        (*this).__begin_node = Self::__end_node_mut(this);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __emplace_unique(this: *mut Self, __args: *const i32) -> PairI32TreeIterator
    where
        unique_ptr_2<__tree_node_2<i32>, __tree_node_destructor<T>>: rt::Destroy,
        T: Allocate<__tree_node_2<i32>>,
    {
        __try_key_extraction_i32::<*const i32>(
            move |__key: *const i32, __args2: *const i32| -> PairI32TreeIterator {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_3(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<i32>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        unique_ptr_2<__tree_node_2<i32>, __tree_node_destructor<T>>,
                        h = Self::__construct_node_4::<i32, __tree_node_2<i32>>(this, __args2)
                    );
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node_2<i32>, __tree_node_base>(<unique_ptr_2<
                            __tree_node_2<i32>,
                            __tree_node_destructor<T>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<__tree_node_2<i32>, __tree_node_destructor<T>>>::release(&raw mut h);
                    inserted = true;
                }
                PairI32TreeIterator::with_u1(__tree_iterator::<i32, *mut __tree_node_2<i32>>::with_p(r), inserted)
            },
            move |__args2: *const i32| -> PairI32TreeIterator {
                rt::scoped!(
                    unique_ptr_2<__tree_node_2<i32>, __tree_node_destructor<T>>,
                    h = Self::__construct_node_4::<i32, __tree_node_2<i32>>(this, __args2)
                );
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_3(
                    this,
                    <__tree_node_2<i32>>::__get_value(
                        <unique_ptr_2<__tree_node_2<i32>, __tree_node_destructor<T>>>::arrow(&raw const h),
                    ),
                );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<i32>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node_2<i32>, __tree_node_base>(<unique_ptr_2<
                            __tree_node_2<i32>,
                            __tree_node_destructor<T>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<__tree_node_2<i32>, __tree_node_destructor<T>>>::release(&raw mut h);
                    inserted = true;
                }
                PairI32TreeIterator::with_u1(__tree_iterator::<i32, *mut __tree_node_2<i32>>::with_p(r), inserted)
            },
            __args,
        )
    }
}

impl<_Tp: Copy, _Compare: Copy, T: Copy> __tree<_Tp, _Compare, allocator<T>> {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, __t: *mut Self) -> *mut Self
    where
        Self: MoveAssign,
    {
        <Self as MoveAssign>::__move_assign(this, __t, rt::zeroed!(false_type));
        this
    }

    #[inline]
    pub unsafe fn destroy_7<U: Copy, V: Copy>(this: *mut Self)
    where
        __tree_deleter<_Tp, _Compare, allocator<T>, allocator<U>>: memory::Call<U, V>,
    {
        Self::destroy_with_nd::<U, V>(this, Self::__root::<U>(this));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        Self::destroy_with_nd_tree_node_2(this, Self::__root::<__tree_node<_Tp, T>>(this));
    }

    #[inline]
    pub unsafe fn __emplace_unique<U: Copy, _Args0: Copy, V: Copy>(
        this: *mut Self,
        __args: U,
    ) -> pair<__tree_iterator<_Tp, *mut __tree_node<_Tp, T>>, bool>
    where
        __priority_tag_1: TryKeyExtractionImpl<
                TreeEmplaceUniqueClosure<_Tp, _Compare, allocator<T>, _Args0>,
                TreeEmplaceUniqueClosure_2<_Tp, _Compare, allocator<T>, _Args0>,
                U,
                __tree_iterator<_Tp, *mut __tree_node<_Tp, T>>,
                string,
                pair<__tree_iterator<_Tp, *mut __tree_node<_Tp, T>>, bool>,
                _Args0,
                V,
            >,
    {
        __try_key_extraction_emplace_unique_closure_emplace_unique_closure::<
            TreeEmplaceUniqueClosure<_Tp, _Compare, allocator<T>, _Args0>,
            TreeEmplaceUniqueClosure_2<_Tp, _Compare, allocator<T>, _Args0>,
            U,
            __tree_iterator<_Tp, *mut __tree_node<_Tp, T>>,
            string,
            _Args0,
            V,
        >(
            TreeEmplaceUniqueClosure::<_Tp, _Compare, allocator<T>, _Args0> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            TreeEmplaceUniqueClosure_2::<_Tp, _Compare, allocator<T>, _Args0> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn find_mut_2<_Key: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        __key: *const _Key,
    ) -> __tree_iterator<_Tp, *mut __tree_node<_Tp, T>>
    where
        _Compare: AsTransparent<U, _Key>,
        V: New<U> + CallTopLevelLiveRange<_Key, T, LessVoid, _Key>,
        __lazy_compare_result<LessVoid, _Key>: Less_2 + Greater_2,
    {
        let __match = Self::__find_equal_mut_2::<_Key, U, _Key, V>(this, __key).second;
        if (*__match).is_null() {
            return Self::end_mut::<__tree_node<_Tp, T>>(this);
        }
        __tree_iterator::with_p(__static_fancy_pointer_cast::<__tree_node_base, __tree_node<_Tp, T>>(*__match))
    }

    #[inline]
    pub unsafe fn find_mut<_Key: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        __key: *const _Key,
    ) -> __tree_iterator<_Tp, *mut U>
    where
        Self: FindEqualI32Pair<_Key, V, W>,
    {
        let __match = <Self as FindEqualI32Pair<_Key, V, W>>::__find_equal(this, __key).second;
        if (*__match).is_null() {
            return Self::end_mut::<U>(this);
        }
        __tree_iterator::with_p(__static_fancy_pointer_cast::<__tree_node_base, U>(*__match))
    }

    #[inline]
    pub unsafe fn find_mut_5<_Key: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        __key: *const _Key,
    ) -> __tree_iterator<_Tp, *mut __tree_node_2<_Tp, T>>
    where
        _Compare: AsTransparent<U, _Key>,
        V: New<U> + CallTopLevelLiveRange<_Key, T, LessVoid, _Key>,
        __lazy_compare_result<LessVoid, _Key>: Less_2 + Greater_2,
    {
        let __match = Self::__find_equal_mut_3::<_Key, U, _Key, V>(this, __key).second;
        if (*__match).is_null() {
            return Self::end_mut::<__tree_node_2<_Tp, T>>(this);
        }
        __tree_iterator::with_p(__static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<_Tp, T>>(*__match))
    }

    #[inline]
    pub unsafe fn find_mut_6<_Key: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        __key: *const _Key,
    ) -> __tree_iterator<_Tp, *mut __tree_node<_Tp, T>>
    where
        U: New<_Compare> + CallTopLevelLiveRange<_Key, T, V, _Key>,
        __lazy_compare_result<V, _Key>: Less + Greater,
    {
        let __match = Self::__find_equal_mut_7::<_Key, U, V, _Key>(this, __key).second;
        if (*__match).is_null() {
            return Self::end_mut::<__tree_node<_Tp, T>>(this);
        }
        __tree_iterator::with_p(__static_fancy_pointer_cast::<__tree_node_base, __tree_node<_Tp, T>>(*__match))
    }

    #[inline]
    pub unsafe fn find<_Key: Copy, U: Copy>(this: *const Self, __key: *const _Key) -> __tree_const_iterator<_Tp, *mut U>
    where
        Self: FindEqual<_Key>,
    {
        let __match = <Self as FindEqual<_Key>>::__find_equal(this, __key).second;
        if (*__match).is_null() {
            return Self::end::<U>(this);
        }
        __tree_const_iterator::with_p(__static_fancy_pointer_cast::<__tree_node_base, U>(*__match))
    }

    #[inline]
    pub unsafe fn __lower_upper_bound_unique_impl<_Key: Copy, U: Copy, V: Copy>(
        this: *const Self,
        __v: *const _Key,
    ) -> *mut __tree_end_node
    where
        U: New<_Compare> + CallTopLevelLiveRange<_Key, T, V, _Key>,
        __lazy_compare_result<V, _Key>: Less + Greater,
    {
        let mut rt_ = Self::__root::<__tree_node<_Tp, T>>(this);
        let mut result = Self::__end_node(this);
        let comp = <U as New<_Compare>>::new(Self::value_comp(this));
        while !rt_.is_null() {
            let comp_res = <U as CallTopLevelLiveRange<_Key, T, V, _Key>>::call(
                &raw const comp,
                __v,
                __tree_node::<_Tp, T>::__get_value(rt_),
            );
            if <__lazy_compare_result<V, _Key> as Less>::__less(&raw const comp_res) {
                result = __static_fancy_pointer_cast::<__tree_node<_Tp, T>, __tree_end_node>(rt_);
                rt_ = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<_Tp, T>>(
                    (*(rt_ as *mut __tree_end_node)).__left,
                );
            } else if <__lazy_compare_result<V, _Key> as Greater>::__greater(&raw const comp_res) {
                rt_ = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<_Tp, T>>(
                    (*(rt_ as *mut __tree_node_base)).__right,
                );
            } else {
                return if !(*(rt_ as *mut __tree_node_base)).__right.is_null() {
                    __static_fancy_pointer_cast::<__tree_node_base, __tree_end_node>(__tree_min(
                        (*(rt_ as *mut __tree_node_base)).__right,
                    ))
                } else {
                    result
                };
            }
        }
        result
    }

    #[inline]
    pub unsafe fn __lower_upper_bound_unique_impl_lower_bound<_Key: Copy, U: Copy, V: Copy>(
        this: *const Self,
        __v: *const _Key,
    ) -> *mut __tree_end_node
    where
        U: New<_Compare> + CallTopLevelLiveRange<_Key, T, V, _Key>,
        __lazy_compare_result<V, _Key>: Less + Greater,
    {
        let mut rt_ = Self::__root::<__tree_node<_Tp, T>>(this);
        let mut result = Self::__end_node(this);
        let comp = <U as New<_Compare>>::new(Self::value_comp(this));
        while !rt_.is_null() {
            let comp_res = <U as CallTopLevelLiveRange<_Key, T, V, _Key>>::call(
                &raw const comp,
                __v,
                __tree_node::<_Tp, T>::__get_value(rt_),
            );
            if <__lazy_compare_result<V, _Key> as Less>::__less(&raw const comp_res) {
                result = __static_fancy_pointer_cast::<__tree_node<_Tp, T>, __tree_end_node>(rt_);
                rt_ = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<_Tp, T>>(
                    (*(rt_ as *mut __tree_end_node)).__left,
                );
            } else if <__lazy_compare_result<V, _Key> as Greater>::__greater(&raw const comp_res) {
                rt_ = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<_Tp, T>>(
                    (*(rt_ as *mut __tree_node_base)).__right,
                );
            } else {
                return __static_fancy_pointer_cast::<__tree_node<_Tp, T>, __tree_end_node>(rt_);
            }
        }
        result
    }

    #[inline]
    pub unsafe fn __upper_bound_unique_mut_ptr<_Key: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        __v: *const _Key,
    ) -> __tree_iterator<_Tp, *mut __tree_node<_Tp, T>>
    where
        U: New<_Compare> + CallTopLevelLiveRange<_Key, T, V, _Key>,
        __lazy_compare_result<V, _Key>: Less + Greater,
    {
        __tree_iterator::<_Tp, *mut __tree_node<_Tp, T>>::with_p_void(
            Self::__lower_upper_bound_unique_impl::<_Key, U, V>(this, __v),
        )
    }

    #[inline]
    pub unsafe fn __upper_bound_unique<U: Copy, V: Copy>(
        this: *const Self,
        __v: *const *const U,
    ) -> __tree_const_iterator<_Tp, *mut __tree_node<_Tp, T>>
    where
        V: New<_Compare> + CallTopLevelLiveRange<*const U, T, less<*const U>, *const U>,
    {
        __tree_const_iterator::<_Tp, *mut __tree_node<_Tp, T>>::from___tree_iterator(__tree_iterator::<
            _Tp,
            *mut __tree_node<_Tp, T>,
        >::with_p_void(
            Self::__lower_upper_bound_unique_impl::<*const U, V, less<*const U>>(this, __v),
        ))
    }

    #[inline]
    pub unsafe fn __find_equal_5<_Key: Copy, U: Copy, V: Copy>(
        this: *const Self,
        __v: *const _Key,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base>
    where
        _Compare: AsTransparent<U, _Key>,
        V: New<U> + CallTopLevelLiveRange<_Key, T, LessVoid, _Key>,
        __lazy_compare_result<LessVoid, _Key>: Less_2 + Greater_2,
    {
        Self::__find_equal_mut_3::<_Key, U, _Key, V>(this as *mut Self, __v)
    }

    #[inline]
    pub unsafe fn destroy_with_nd<U: Copy, V: Copy>(this: *mut Self, __nd: *mut U)
    where
        __tree_deleter<_Tp, _Compare, allocator<T>, allocator<U>>: memory::Call<U, V>,
    {
        <__tree_deleter<_Tp, _Compare, allocator<T>, allocator<U>> as memory::Call<U, V>>::call(
            &mut __tree_deleter::<_Tp, _Compare, allocator<T>, allocator<U>>::new(
                &raw mut (*this).__begin_node as *mut allocator<U>,
            ),
            __nd,
        );
    }

    #[inline]
    pub unsafe fn destroy_with_nd_tree_node_2(this: *mut Self, __nd: *mut __tree_node<_Tp, T>)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        __tree_deleter::<_Tp, _Compare, allocator<T>, allocator<__tree_node<_Tp, T>>>::call_tree_node_4(
            &mut __tree_deleter::<_Tp, _Compare, allocator<T>, allocator<__tree_node<_Tp, T>>>::new(
                &raw mut (*this).__begin_node as *mut allocator<__tree_node<_Tp, T>>,
            ),
            __nd,
        );
    }

    #[inline]
    pub unsafe fn __move_assign_alloc(this: *mut Self, __t: *mut Self) {
        Self::__move_assign_alloc_with_true_type(this, __t, rt::zeroed!(false_type));
    }

    #[inline]
    pub unsafe fn __move_assign_alloc_with_true_type(this: *mut Self, __t: *mut Self, p2: false_type) {}

    #[inline]
    pub unsafe fn __copy_construct_tree(this: *mut Self, __src: *mut __tree_node<_Tp, T>) -> *mut __tree_node<_Tp, T>
    where
        Self: ConstructFromTree<_Tp, T, _Compare, CopyConstructTreeClosure<_Tp, _Compare, allocator<T>>>,
    {
        <Self as ConstructFromTree<_Tp, T, _Compare, CopyConstructTreeClosure<_Tp, _Compare, allocator<T>>>>::__construct_from_tree(this, __src, CopyConstructTreeClosure::<_Tp, _Compare, allocator<T>> { this_: this, _of: std::marker::PhantomData })
    }

    pub unsafe fn construct_copy_tree(this: *mut Self, __t: *const Self)
    where
        Self: CopyConstructTreeU16<_Tp, T>,
    {
        (*this).__begin_node = Self::__end_node_mut(this);
        (*this).__end_node = __tree_end_node::new();
        _ = allocator_traits::<allocator<__tree_node_2<_Tp, T>>>::select_on_container_copy_construction(
            *Self::__node_alloc::<allocator<__tree_node_2<_Tp, T>>>(__t),
        );
        (*this).__size = 0;
        _ = *Self::value_comp(__t);
        if Self::size(__t) == 0 {
            return;
        }
        *Self::__root_ptr(this) =
            __static_fancy_pointer_cast::<__tree_node_2<_Tp, T>, __tree_node_base>(<Self as CopyConstructTreeU16<
                _Tp,
                T,
            >>::__copy_construct_tree(
                this,
                Self::__root::<__tree_node_2<_Tp, T>>(__t),
            ));
        (*Self::__root::<__tree_node_2<_Tp, T>>(this)).__parent = Self::__end_node_mut(this);
        (*this).__begin_node = __static_fancy_pointer_cast::<__tree_node_base, __tree_end_node>(__tree_min(
            (*Self::__end_node_mut(this)).__left,
        ));
        (*this).__size = Self::size(__t);
    }

    pub unsafe fn construct_copy(this: *mut Self, __t: *const Self)
    where
        Self: CopyConstructTreeType<_Tp, T>,
    {
        (*this).__begin_node = Self::__end_node_mut(this);
        (*this).__end_node = __tree_end_node::new();
        _ = allocator_traits::<allocator<__tree_node<_Tp, T>>>::select_on_container_copy_construction(
            *Self::__node_alloc::<allocator<__tree_node<_Tp, T>>>(__t),
        );
        (*this).__size = 0;
        _ = *Self::value_comp(__t);
        if Self::size(__t) == 0 {
            return;
        }
        *Self::__root_ptr(this) =
            __static_fancy_pointer_cast::<__tree_node<_Tp, T>, __tree_node_base>(<Self as CopyConstructTreeType<
                _Tp,
                T,
            >>::__copy_construct_tree(
                this,
                Self::__root::<__tree_node<_Tp, T>>(__t),
            ));
        (*(Self::__root::<__tree_node<_Tp, T>>(this) as *mut __tree_node_base)).__parent = Self::__end_node_mut(this);
        (*this).__begin_node = __static_fancy_pointer_cast::<__tree_node_base, __tree_end_node>(__tree_min(
            (*Self::__end_node_mut(this)).__left,
        ));
        (*this).__size = Self::size(__t);
    }

    pub unsafe fn construct_move(this: *mut Self, __t: *mut Self) {
        (*this).__begin_node = (*__t).__begin_node;
        (*this).__end_node = (*__t).__end_node;
        (*this).__size = (*__t).__size;
        if (*this).__size == 0 {
            (*this).__begin_node = Self::__end_node_mut(this);
        } else {
            (*(*Self::__end_node_mut(this)).__left).__parent =
                __static_fancy_pointer_cast_2::<__tree_end_node>(Self::__end_node_mut(this));
            (*__t).__begin_node = Self::__end_node_mut(__t);
            (*Self::__end_node_mut(__t)).__left = std::ptr::null_mut::<__tree_node_base>();
            (*__t).__size = 0;
        }
    }

    pub unsafe fn clear(this: *mut Self) {
        Self::destroy_with_nd_tree_node::<T, allocator<__tree_node<_Tp, T>>>(
            this,
            Self::__root::<__tree_node<_Tp, T>>(this),
        );
        (*this).__size = 0;
        (*this).__begin_node = Self::__end_node_mut(this);
        (*Self::__end_node_mut(this)).__left = std::ptr::null_mut::<__tree_node_base>();
    }

    pub unsafe fn clear_2<U: Copy>(this: *mut Self)
    where
        __tree_deleter<_Tp, _Compare, allocator<T>, allocator<U>>: memory::Call<U, ()>,
    {
        Self::destroy_with_nd::<U, ()>(this, Self::__root::<U>(this));
        (*this).__size = 0;
        (*this).__begin_node = Self::__end_node_mut(this);
        (*Self::__end_node_mut(this)).__left = std::ptr::null_mut::<__tree_node_base>();
    }

    pub unsafe fn __find_equal_mut_2<_Key: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        __v: *const _Key,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base>
    where
        _Compare: AsTransparent<U, V>,
        W: New<U> + CallTopLevelLiveRange<_Key, T, LessVoid, V>,
        __lazy_compare_result<LessVoid, V>: Less_2 + Greater_2,
    {
        let mut nd = Self::__root::<__tree_node<_Tp, T>>(this);
        if nd.is_null() {
            let end = Self::__end_node_mut(this);
            return pair::with_u1(end, &raw mut (*end).__left);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = <_Compare as AsTransparent<U, V>>::__as_transparent(*Self::value_comp_mut(this));
        let comp = <W as New<U>>::new(&raw const transparent);
        loop {
            let comp_res = <W as CallTopLevelLiveRange<_Key, T, LessVoid, V>>::call(
                &raw const comp,
                __v,
                __tree_node::<_Tp, T>::__get_value(nd),
            );
            if <__lazy_compare_result<LessVoid, V> as Less_2>::__less(&raw const comp_res) {
                if (*(nd as *mut __tree_end_node)).__left.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<__tree_node<_Tp, T>, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_end_node)).__left,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_end_node)).__left;
                nd = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<_Tp, T>>(
                    (*(nd as *mut __tree_end_node)).__left,
                );
            } else if <__lazy_compare_result<LessVoid, V> as Greater_2>::__greater(&raw const comp_res) {
                if (*(nd as *mut __tree_node_base)).__right.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<__tree_node<_Tp, T>, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_node_base)).__right,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_node_base)).__right;
                nd = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<_Tp, T>>(
                    (*(nd as *mut __tree_node_base)).__right,
                );
            } else {
                return pair::with_u1(
                    __static_fancy_pointer_cast::<__tree_node<_Tp, T>, __tree_end_node>(nd),
                    node_ptr,
                );
            }
        }
    }

    pub unsafe fn __find_equal_mut_8<_Key: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        __v: *const _Key,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base>
    where
        _Compare: AsTransparent<U, _Key>,
        V: New<U> + CallTopLevelLiveRange<_Key, T, LessVoid, _Key>,
        __lazy_compare_result<LessVoid, _Key>: Less_3 + Greater_3,
    {
        let mut nd: *mut __tree_node<_Tp, T> = Self::__root::<__tree_node<_Tp, T>>(this);
        if nd.is_null() {
            let end: *mut __tree_end_node = Self::__end_node_mut(this);
            return pair::with_u1(end, &raw mut (*end).__left);
        }
        let mut node_ptr: *mut *mut __tree_node_base = Self::__root_ptr(this);
        let transparent: U = <_Compare as AsTransparent<U, _Key>>::__as_transparent(*Self::value_comp_mut(this));
        let comp: V = <V as New<U>>::new(&raw const transparent);
        loop {
            let comp_res: __lazy_compare_result<LessVoid, _Key> =
                <V as CallTopLevelLiveRange<_Key, T, LessVoid, _Key>>::call(
                    &raw const comp,
                    __v,
                    __tree_node::<_Tp, T>::__get_value(nd),
                );
            if <__lazy_compare_result<LessVoid, _Key> as Less_3>::__less(&raw const comp_res) {
                if (*(nd as *mut __tree_end_node)).__left.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<__tree_node<_Tp, T>, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_end_node)).__left,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_end_node)).__left;
                nd = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<_Tp, T>>(
                    (*(nd as *mut __tree_end_node)).__left,
                );
            } else if <__lazy_compare_result<LessVoid, _Key> as Greater_3>::__greater(&raw const comp_res) {
                if (*(nd as *mut __tree_node_base)).__right.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<__tree_node<_Tp, T>, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_node_base)).__right,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_node_base)).__right;
                nd = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<_Tp, T>>(
                    (*(nd as *mut __tree_node_base)).__right,
                );
            } else {
                return pair::with_u1(
                    __static_fancy_pointer_cast::<__tree_node<_Tp, T>, __tree_end_node>(nd),
                    node_ptr,
                );
            }
        }
    }

    pub unsafe fn __find_equal_mut_ptr<_Key: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        __v: *const _Key,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base>
    where
        U: New<_Compare> + CallTopLevelLiveRange<_Key, T, V, _Key>,
        __lazy_compare_result<V, _Key>: Less_4 + Greater_4,
    {
        let mut nd: *mut __tree_node<_Tp, T> = Self::__root::<__tree_node<_Tp, T>>(this);
        if nd.is_null() {
            let end: *mut __tree_end_node = Self::__end_node_mut(this);
            return pair::with_u1(end, &raw mut (*end).__left);
        }
        let mut node_ptr: *mut *mut __tree_node_base = Self::__root_ptr(this);
        let transparent: *mut _Compare = Self::value_comp_mut(this);
        let comp: U = <U as New<_Compare>>::new(transparent);
        loop {
            let comp_res: __lazy_compare_result<V, _Key> = <U as CallTopLevelLiveRange<_Key, T, V, _Key>>::call(
                &raw const comp,
                __v,
                __tree_node::<_Tp, T>::__get_value(nd),
            );
            if <__lazy_compare_result<V, _Key> as Less_4>::__less(&raw const comp_res) {
                if (*(nd as *mut __tree_end_node)).__left.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<__tree_node<_Tp, T>, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_end_node)).__left,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_end_node)).__left;
                nd = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<_Tp, T>>(
                    (*(nd as *mut __tree_end_node)).__left,
                );
            } else if <__lazy_compare_result<V, _Key> as Greater_4>::__greater(&raw const comp_res) {
                if (*(nd as *mut __tree_node_base)).__right.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<__tree_node<_Tp, T>, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_node_base)).__right,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_node_base)).__right;
                nd = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<_Tp, T>>(
                    (*(nd as *mut __tree_node_base)).__right,
                );
            } else {
                return pair::with_u1(
                    __static_fancy_pointer_cast::<__tree_node<_Tp, T>, __tree_end_node>(nd),
                    node_ptr,
                );
            }
        }
    }

    pub unsafe fn __find_equal_mut_3<_Key: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        __v: *const _Key,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base>
    where
        _Compare: AsTransparent<U, V>,
        W: New<U> + CallTopLevelLiveRange<_Key, T, LessVoid, V>,
        __lazy_compare_result<LessVoid, V>: Less_2 + Greater_2,
    {
        let mut nd = Self::__root::<__tree_node_2<_Tp, T>>(this);
        if nd.is_null() {
            let end = Self::__end_node_mut(this);
            return pair::with_u1(end, &raw mut (*end).__left);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = <_Compare as AsTransparent<U, V>>::__as_transparent(*Self::value_comp_mut(this));
        let comp = <W as New<U>>::new(&raw const transparent);
        loop {
            let comp_res = <W as CallTopLevelLiveRange<_Key, T, LessVoid, V>>::call(
                &raw const comp,
                __v,
                __tree_node_2::<_Tp, T>::__get_value(nd),
            );
            if <__lazy_compare_result<LessVoid, V> as Less_2>::__less(&raw const comp_res) {
                if (*(nd as *mut __tree_end_node)).__left.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<__tree_node_2<_Tp, T>, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_end_node)).__left,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_end_node)).__left;
                nd = __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<_Tp, T>>(
                    (*(nd as *mut __tree_end_node)).__left,
                );
            } else if <__lazy_compare_result<LessVoid, V> as Greater_2>::__greater(&raw const comp_res) {
                if (*nd).__right.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<__tree_node_2<_Tp, T>, __tree_end_node>(nd),
                        &raw mut (*nd).__right,
                    );
                }
                node_ptr = &raw mut (*nd).__right;
                nd = __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<_Tp, T>>((*nd).__right);
            } else {
                return pair::with_u1(
                    __static_fancy_pointer_cast::<__tree_node_2<_Tp, T>, __tree_end_node>(nd),
                    node_ptr,
                );
            }
        }
    }

    pub unsafe fn __find_equal_mut_7<_Key: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        __v: *const _Key,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base>
    where
        U: New<_Compare> + CallTopLevelLiveRange<_Key, T, V, W>,
        __lazy_compare_result<V, W>: Less + Greater,
    {
        let mut nd = Self::__root::<__tree_node<_Tp, T>>(this);
        if nd.is_null() {
            let end = Self::__end_node_mut(this);
            return pair::with_u1(end, &raw mut (*end).__left);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = Self::value_comp_mut(this);
        let comp = <U as New<_Compare>>::new(transparent);
        loop {
            let comp_res = <U as CallTopLevelLiveRange<_Key, T, V, W>>::call(
                &raw const comp,
                __v,
                __tree_node::<_Tp, T>::__get_value(nd),
            );
            if <__lazy_compare_result<V, W> as Less>::__less(&raw const comp_res) {
                if (*(nd as *mut __tree_end_node)).__left.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<__tree_node<_Tp, T>, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_end_node)).__left,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_end_node)).__left;
                nd = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<_Tp, T>>(
                    (*(nd as *mut __tree_end_node)).__left,
                );
            } else if <__lazy_compare_result<V, W> as Greater>::__greater(&raw const comp_res) {
                if (*(nd as *mut __tree_node_base)).__right.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<__tree_node<_Tp, T>, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_node_base)).__right,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_node_base)).__right;
                nd = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<_Tp, T>>(
                    (*(nd as *mut __tree_node_base)).__right,
                );
            } else {
                return pair::with_u1(
                    __static_fancy_pointer_cast::<__tree_node<_Tp, T>, __tree_end_node>(nd),
                    node_ptr,
                );
            }
        }
    }

    pub unsafe fn __construct_node<U: Copy, _Args0: Copy>(
        this: *mut Self,
        __args: T,
    ) -> unique_ptr_2<U, __tree_node_destructor<allocator<U>>>
    where
        unique_ptr_2<U, __tree_node_destructor<allocator<U>>>: rt::Destroy,
        U: ConstructWithNaCopyAssignable<allocator<U>, T, allocator<U>, _Args0>,
    {
        let na = Self::__node_alloc_mut::<allocator<U>>(this);
        let mut h = <unique_ptr_2<U, __tree_node_destructor<allocator<U>>>>::with_p_move(
            allocator_traits::<allocator<U>>::allocate::<U>(na, 1),
            __tree_node_destructor::<allocator<U>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_ref_tree_node::<U, allocator<U>, T, allocator<U>, _Args0>(
            <unique_ptr_2<U, __tree_node_destructor<allocator<U>>>>::deref(&raw const h),
            *na,
            __args,
        );
        (*<unique_ptr_2<U, __tree_node_destructor<allocator<U>>>>::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "torque_base")]
    pub unsafe fn __construct_node_7<U: Copy, V: Copy, W: Copy, _Args0: Copy>(this: *mut Self, __args: U) -> V
    where
        V: rt::Destroy
            + NewWithP<W, __tree_node_destructor<allocator<W>>>
            + Deref<W, *mut W>
            + GetDeleter<__tree_node_destructor<allocator<W>>>,
        W: ConstructWithNa<U, allocator<W>, _Args0>,
    {
        let na: *mut allocator<W> = Self::__node_alloc_mut::<allocator<W>>(this);
        let mut h: V = <V as NewWithP<W, __tree_node_destructor<allocator<W>>>>::new(
            allocator_traits::<allocator<W>>::allocate_allocator(na, 1),
            __tree_node_destructor::<allocator<W>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_ptr_ptr_4::<W, allocator<W>, U, *mut allocator<W>, _Args0>(
            <V as Deref<W, *mut W>>::deref(&raw const h),
            *na,
            __args,
        );
        (*<V as GetDeleter<__tree_node_destructor<allocator<W>>>>::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_5<U: Copy>(
        this: *mut Self,
        __args: U,
    ) -> unique_ptr_2<__tree_node<_Tp, T>, __tree_node_destructor<allocator<__tree_node<_Tp, T>>>>
    where
        unique_ptr_2<__tree_node<_Tp, T>, __tree_node_destructor<allocator<__tree_node<_Tp, T>>>>: rt::Destroy,
        T: NewWithZone<U, (), false, (), (), false>,
    {
        let na = Self::__node_alloc_mut::<allocator<__tree_node<_Tp, T>>>(this);
        let mut h =
            <unique_ptr_2<__tree_node<_Tp, T>, __tree_node_destructor<allocator<__tree_node<_Tp, T>>>>>::with_p_move(
                allocator_traits::<allocator<__tree_node<_Tp, T>>>::allocate::<__tree_node<_Tp, T>>(na, 1),
                __tree_node_destructor::<allocator<__tree_node<_Tp, T>>>::new(na, false),
            );
        let _h = rt::guard(&raw mut h);
        __construct_at_tree_node_2::<_Tp, T, U>(
            <unique_ptr_2<__tree_node<_Tp, T>, __tree_node_destructor<allocator<__tree_node<_Tp, T>>>>>::deref(
                &raw const h,
            ),
            *na,
            __args,
        );
        (*<unique_ptr_2<__tree_node<_Tp, T>, __tree_node_destructor<allocator<__tree_node<_Tp, T>>>>>::get_deleter(
            &raw mut h,
        ))
        .__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __remove_node_pointer_2(
        this: *mut Self,
        __ptr: *mut __tree_node<_Tp, T>,
    ) -> __tree_iterator<_Tp, *mut __tree_node<_Tp, T>> {
        let mut r: __tree_iterator<_Tp, *mut __tree_node<_Tp, T>> =
            __tree_iterator::<_Tp, *mut __tree_node<_Tp, T>>::with_p(__ptr);
        __tree_iterator::<_Tp, *mut __tree_node<_Tp, T>>::inc(&raw mut r);
        if (*this).__begin_node == __ptr as *mut __tree_end_node {
            (*this).__begin_node = r.__ptr;
        }
        (*this).__size = (*this).__size.wrapping_sub(1);
        __tree_remove(
            (*Self::__end_node_mut(this)).__left,
            __static_fancy_pointer_cast::<__tree_node<_Tp, T>, __tree_node_base>(__ptr),
        );
        r
    }

    pub unsafe fn erase_tree_const_iterator(
        this: *mut Self,
        __p: __tree_const_iterator<_Tp, *mut __tree_node<_Tp, T>>,
    ) -> __tree_iterator<_Tp, *mut __tree_node<_Tp, T>>
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        let np = __tree_const_iterator::<_Tp, *mut __tree_node<_Tp, T>>::__get_np(&raw const __p);
        let r = Self::__remove_node_pointer::<__tree_node<_Tp, T>>(this, np);
        let na = Self::__node_alloc_mut::<allocator<__tree_node<_Tp, T>>>(this);
        allocator_traits::<allocator<__tree_node<_Tp, T>>>::destroy::<T, (), (), 0>(
            *na,
            __tree_const_iterator::<_Tp, *mut __tree_node<_Tp, T>>::deref::<T>(&raw const __p) as *mut T,
        );
        allocator_traits::<allocator<__tree_node<_Tp, T>>>::deallocate::<__tree_node<_Tp, T>>(na, np, 1);
        r
    }

    pub unsafe fn __erase_unique<_Key: Copy, U: Copy, V: Copy>(this: *mut Self, __k: *const _Key) -> usize
    where
        _Compare: AsTransparent<U, _Key>,
        V: New<U> + CallTopLevelLiveRange<_Key, T, LessVoid, _Key>,
        __lazy_compare_result<LessVoid, _Key>: Less_2 + Greater_2,
    {
        let i = Self::find_mut_2::<_Key, U, V>(this, __k);
        if eq::<_Tp, __tree_node<_Tp, T>>(i, Self::end_mut::<__tree_node<_Tp, T>>(this)) {
            return 0;
        }
        Self::erase::<__tree_node<_Tp, T>, allocator<__tree_node<_Tp, T>>>(
            this,
            __tree_const_iterator::<_Tp, *mut __tree_node<_Tp, T>>::from___tree_iterator(i),
        );
        1
    }

    pub unsafe fn __erase_unique_2<_Key: Copy, U: Copy, V: Copy>(this: *mut Self, __k: *const _Key) -> usize
    where
        _Compare: AsTransparent<U, _Key>,
        V: New<U> + CallTopLevelLiveRange<_Key, T, LessVoid, _Key>,
        __lazy_compare_result<LessVoid, _Key>: Less_2 + Greater_2,
    {
        let i = Self::find_mut_5::<_Key, U, V>(this, __k);
        if eq::<_Tp, __tree_node_2<_Tp, T>>(i, Self::end_mut::<__tree_node_2<_Tp, T>>(this)) {
            return 0;
        }
        Self::erase::<__tree_node_2<_Tp, T>, allocator<__tree_node_2<_Tp, T>>>(
            this,
            __tree_const_iterator::<_Tp, *mut __tree_node_2<_Tp, T>>::from___tree_iterator(i),
        );
        1
    }

    pub unsafe fn __count_unique_ptr<_Key: Copy, U: Copy>(this: *const Self, __k: *const _Key) -> usize
    where
        U: New<_Compare> + CallTopLevelLiveRange<_Key, T, less<_Key>, _Key>,
        __lazy_compare_result<less<_Key>, _Key>: Less + Greater,
    {
        let mut rt_ = Self::__root::<__tree_node<_Tp, T>>(this);
        let comp = <U as New<_Compare>>::new(Self::value_comp(this));
        while !rt_.is_null() {
            let comp_res = <U as CallTopLevelLiveRange<_Key, T, less<_Key>, _Key>>::call(
                &raw const comp,
                __k,
                __tree_node::<_Tp, T>::__get_value(rt_),
            );
            if <__lazy_compare_result<less<_Key>, _Key> as Less>::__less(&raw const comp_res) {
                rt_ = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<_Tp, T>>(
                    (*(rt_ as *mut __tree_end_node)).__left,
                );
            } else if <__lazy_compare_result<less<_Key>, _Key> as Greater>::__greater(&raw const comp_res) {
                rt_ = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<_Tp, T>>(
                    (*(rt_ as *mut __tree_node_base)).__right,
                );
            } else {
                return 1;
            }
        }
        0
    }
}

impl<_Compare: Copy> __tree<string, _Compare, allocator<string>> {
    #[inline]
    pub unsafe fn assign_move_string_tree(this: *mut Self, __t: *mut Self) -> *mut Self {
        Self::__move_assign_string_tree(this, __t, rt::zeroed!(false_type));
        this
    }

    #[inline]
    pub unsafe fn find_mut_string(
        this: *mut Self,
        __key: *const string,
    ) -> __tree_iterator<string, *mut __tree_node<string, string>> {
        let __match = Self::__find_equal_mut_string(this, __key).second;
        if (*__match).is_null() {
            return Self::end_mut::<__tree_node<string, string>>(this);
        }
        __tree_iterator::with_p(__static_fancy_pointer_cast::<__tree_node_base, __tree_node<string, string>>(*__match))
    }

    pub unsafe fn __move_assign_string_tree(this: *mut Self, __t: *mut Self, p2: false_type) {
        Self::destroy_with_nd::<__tree_node<string, string>, ()>(
            this,
            __static_fancy_pointer_cast::<__tree_node_base, __tree_node<string, string>>(
                (*Self::__end_node_mut(this)).__left,
            ),
        );
        (*this).__begin_node = (*__t).__begin_node;
        (*this).__end_node = (*__t).__end_node;
        Self::__move_assign_alloc(this, __t);
        (*this).__size = (*__t).__size;
        if (*this).__size == 0 {
            (*this).__begin_node = Self::__end_node_mut(this);
        } else {
            (*(*Self::__end_node_mut(this)).__left).__parent =
                __static_fancy_pointer_cast_2::<__tree_end_node>(Self::__end_node_mut(this));
            (*__t).__begin_node = Self::__end_node_mut(__t);
            (*Self::__end_node_mut(__t)).__left = std::ptr::null_mut::<__tree_node_base>();
            (*__t).__size = 0;
        }
    }

    pub unsafe fn __find_equal_mut_string(
        this: *mut Self,
        __v: *const string,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> {
        let mut nd = Self::__root::<__tree_node<string, string>>(this);
        if nd.is_null() {
            let end = Self::__end_node_mut(this);
            return pair::with_u1(end, &raw mut (*end).__left);
        }
        let mut node_ptr = Self::__root_ptr(this);
        loop {
            let comp_res = __lazy_synth_three_way_comparator::<LessVoid, string, string>::call::<
                *const string,
                *const string,
                __default_three_way_comparator_2<string, string>,
            >(__v, __tree_node::<string, string>::__get_value(nd));
            if comp_res.__less_2() {
                if (*(nd as *mut __tree_end_node)).__left.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<__tree_node<string, string>, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_end_node)).__left,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_end_node)).__left;
                nd = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<string, string>>(
                    (*(nd as *mut __tree_end_node)).__left,
                );
            } else if comp_res.__greater_2() {
                if (*(nd as *mut __tree_node_base)).__right.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<__tree_node<string, string>, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_node_base)).__right,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_node_base)).__right;
                nd = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<string, string>>(
                    (*(nd as *mut __tree_node_base)).__right,
                );
            } else {
                return pair::with_u1(
                    __static_fancy_pointer_cast::<__tree_node<string, string>, __tree_end_node>(nd),
                    node_ptr,
                );
            }
        }
    }
}

impl<_Tp: Copy> __tree<_Tp, less<_Tp>, allocator<_Tp>> {
    #[inline]
    pub unsafe fn assign_move_tree_move<T: Copy>(this: *mut Self, __t: *mut Self) -> *mut Self
    where
        __tree_deleter<_Tp, less<_Tp>, allocator<_Tp>, allocator<T>>: memory::Call<T, ()>,
    {
        Self::__move_assign_tree_ref::<T>(this, __t, rt::zeroed!(false_type));
        this
    }

    #[inline]
    pub unsafe fn destroy_2(this: *mut Self) {
        Self::destroy_with_nd_tree_node_4(this, Self::__root::<__tree_node_2<_Tp>>(this));
    }

    #[inline]
    pub unsafe fn find_mut_3(this: *mut Self, __key: *const _Tp) -> __tree_iterator<_Tp, *mut __tree_node_2<_Tp>>
    where
        __default_three_way_comparator<_Tp>: CallWithLhs<_Tp, _Tp>,
    {
        let __match = Self::__find_equal_mut(this, __key).second;
        if (*__match).is_null() {
            return Self::end_mut::<__tree_node_2<_Tp>>(this);
        }
        __tree_iterator::with_p(__static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<_Tp>>(*__match))
    }

    #[inline]
    pub unsafe fn __find_equal(
        this: *const Self,
        __v: *const _Tp,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base>
    where
        __default_three_way_comparator<_Tp>: CallWithLhs<_Tp, _Tp>,
    {
        Self::__find_equal_mut(this as *mut Self, __v)
    }

    #[inline]
    pub unsafe fn destroy_with_nd_tree_node_4(this: *mut Self, __nd: *mut __tree_node_2<_Tp>) {
        __tree_deleter::<_Tp, less<_Tp>, allocator<_Tp>, allocator<__tree_node_2<_Tp>>>::call_tree_node(
            &mut __tree_deleter::<_Tp, less<_Tp>, allocator<_Tp>, allocator<__tree_node_2<_Tp>>>::new(
                &raw mut (*this).__begin_node as *mut allocator<__tree_node_2<_Tp>>,
            ),
            __nd,
        );
    }

    pub unsafe fn __move_assign(this: *mut Self, __t: *mut Self, p2: false_type) {
        Self::destroy_with_nd_tree_node::<_Tp, allocator<__tree_node<_Tp, _Tp>>>(
            this,
            __static_fancy_pointer_cast::<__tree_node_base, __tree_node<_Tp, _Tp>>(
                (*Self::__end_node_mut(this)).__left,
            ),
        );
        (*this).__begin_node = (*__t).__begin_node;
        (*this).__end_node = (*__t).__end_node;
        Self::__move_assign_alloc(this, __t);
        (*this).__size = (*__t).__size;
        less::<_Tp>::assign_move(
            &raw mut (*this).__begin_node as *mut less<_Tp>,
            *(&raw mut (*__t).__begin_node as *mut less<_Tp>),
        );
        if (*this).__size == 0 {
            (*this).__begin_node = Self::__end_node_mut(this);
        } else {
            (*(*Self::__end_node_mut(this)).__left).__parent =
                __static_fancy_pointer_cast_2::<__tree_end_node>(Self::__end_node_mut(this));
            (*__t).__begin_node = Self::__end_node_mut(__t);
            (*Self::__end_node_mut(__t)).__left = std::ptr::null_mut::<__tree_node_base>();
            (*__t).__size = 0;
        }
    }

    pub unsafe fn __move_assign_tree_ref<T: Copy>(this: *mut Self, __t: *mut Self, p2: false_type)
    where
        __tree_deleter<_Tp, less<_Tp>, allocator<_Tp>, allocator<T>>: memory::Call<T, ()>,
    {
        Self::destroy_with_nd::<T, ()>(
            this,
            __static_fancy_pointer_cast::<__tree_node_base, T>((*Self::__end_node_mut(this)).__left),
        );
        (*this).__begin_node = (*__t).__begin_node;
        (*this).__end_node = (*__t).__end_node;
        Self::__move_assign_alloc(this, __t);
        (*this).__size = (*__t).__size;
        less::<_Tp>::assign_move(
            &raw mut (*this).__begin_node as *mut less<_Tp>,
            *(&raw mut (*__t).__begin_node as *mut less<_Tp>),
        );
        if (*this).__size == 0 {
            (*this).__begin_node = Self::__end_node_mut(this);
        } else {
            (*(*Self::__end_node_mut(this)).__left).__parent =
                __static_fancy_pointer_cast_2::<__tree_end_node>(Self::__end_node_mut(this));
            (*__t).__begin_node = Self::__end_node_mut(__t);
            (*Self::__end_node_mut(__t)).__left = std::ptr::null_mut::<__tree_node_base>();
            (*__t).__size = 0;
        }
    }

    pub unsafe fn __find_equal_mut(
        this: *mut Self,
        __v: *const _Tp,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base>
    where
        __default_three_way_comparator<_Tp>: CallWithLhs<_Tp, _Tp>,
    {
        let mut nd = Self::__root::<__tree_node_2<_Tp>>(this);
        if nd.is_null() {
            let end = Self::__end_node_mut(this);
            return pair::with_u1(end, &raw mut (*end).__left);
        }
        let mut node_ptr = Self::__root_ptr(this);
        loop {
            let comp_res = __lazy_synth_three_way_comparator::<LessVoid, _Tp, _Tp>::call::<
                _Tp,
                _Tp,
                __default_three_way_comparator<_Tp>,
            >(*__v, *<__tree_node_2<_Tp>>::__get_value(nd));
            if comp_res.__less_2() {
                if (*(nd as *mut __tree_end_node)).__left.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<__tree_node_2<_Tp>, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_end_node)).__left,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_end_node)).__left;
                nd = __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<_Tp>>(
                    (*(nd as *mut __tree_end_node)).__left,
                );
            } else if comp_res.__greater_2() {
                if (*nd).__right.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<__tree_node_2<_Tp>, __tree_end_node>(nd),
                        &raw mut (*nd).__right,
                    );
                }
                node_ptr = &raw mut (*nd).__right;
                nd = __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<_Tp>>((*nd).__right);
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<__tree_node_2<_Tp>, __tree_end_node>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __find_equal_mut_5<T: Copy, U: Copy>(
        this: *mut Self,
        __v: *const _Tp,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base>
    where
        _Tp: Cmp<T, U>,
    {
        let mut nd = Self::__root::<__tree_node<_Tp, _Tp>>(this);
        if nd.is_null() {
            let end = Self::__end_node_mut(this);
            return pair::with_u1(end, &raw mut (*end).__left);
        }
        let mut node_ptr = Self::__root_ptr(this);
        loop {
            let comp_res = __lazy_synth_three_way_comparator::<LessVoid, _Tp, _Tp>::call_2::<_Tp, T, U>(
                *__v,
                *__tree_node::<_Tp, _Tp>::__get_value(nd),
            );
            if comp_res.__less_2() {
                if (*(nd as *mut __tree_end_node)).__left.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<__tree_node<_Tp, _Tp>, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_end_node)).__left,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_end_node)).__left;
                nd = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<_Tp, _Tp>>(
                    (*(nd as *mut __tree_end_node)).__left,
                );
            } else if comp_res.__greater_2() {
                if (*(nd as *mut __tree_node_base)).__right.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<__tree_node<_Tp, _Tp>, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_node_base)).__right,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_node_base)).__right;
                nd = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<_Tp, _Tp>>(
                    (*(nd as *mut __tree_node_base)).__right,
                );
            } else {
                return pair::with_u1(
                    __static_fancy_pointer_cast::<__tree_node<_Tp, _Tp>, __tree_end_node>(nd),
                    node_ptr,
                );
            }
        }
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_2(
        this: *mut Self,
        __args: _Tp,
    ) -> unique_ptr_2<__tree_node_2<_Tp>, __tree_node_destructor<allocator<__tree_node_2<_Tp>>>>
    where
        unique_ptr_2<__tree_node_2<_Tp>, __tree_node_destructor<allocator<__tree_node_2<_Tp>>>>: rt::Destroy,
    {
        let na = Self::__node_alloc_mut::<allocator<__tree_node_2<_Tp>>>(this);
        let mut h =
            <unique_ptr_2<__tree_node_2<_Tp>, __tree_node_destructor<allocator<__tree_node_2<_Tp>>>>>::with_p_move(
                allocator_traits::<allocator<__tree_node_2<_Tp>>>::allocate::<__tree_node_2<_Tp>>(na, 1),
                __tree_node_destructor::<allocator<__tree_node_2<_Tp>>>::new(na, false),
            );
        let _h = rt::guard(&raw mut h);
        __construct_at_tree_node::<_Tp>(
            <unique_ptr_2<__tree_node_2<_Tp>, __tree_node_destructor<allocator<__tree_node_2<_Tp>>>>>::deref(
                &raw const h,
            ),
            *na,
            __args,
        );
        (*<unique_ptr_2<__tree_node_2<_Tp>, __tree_node_destructor<allocator<__tree_node_2<_Tp>>>>>::get_deleter(
            &raw mut h,
        ))
        .__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_3<T: Copy>(
        this: *mut Self,
        __args: T,
    ) -> unique_ptr_2<__tree_node<_Tp, _Tp>, __tree_node_destructor<allocator<__tree_node<_Tp, _Tp>>>>
    where
        unique_ptr_2<__tree_node<_Tp, _Tp>, __tree_node_destructor<allocator<__tree_node<_Tp, _Tp>>>>: rt::Destroy,
        _Tp: NewWithZone<T, (), false, (), (), false>,
    {
        let na: *mut allocator<__tree_node<_Tp, _Tp>> =
            Self::__node_alloc_mut::<allocator<__tree_node<_Tp, _Tp>>>(this);
        let mut h: unique_ptr_2<__tree_node<_Tp, _Tp>, __tree_node_destructor<allocator<__tree_node<_Tp, _Tp>>>> = <unique_ptr_2<__tree_node<_Tp, _Tp>, __tree_node_destructor<allocator<__tree_node<_Tp, _Tp>>>>>::with_p_move(allocator_traits::<allocator<__tree_node<_Tp, _Tp>>>::allocate_allocator(na, 1), __tree_node_destructor::<allocator<__tree_node<_Tp, _Tp>>>::new(na, false));
        let _h = rt::guard(&raw mut h);
        __construct_at_tree_node_4::<_Tp, T>(
            <unique_ptr_2<__tree_node<_Tp, _Tp>, __tree_node_destructor<allocator<__tree_node<_Tp, _Tp>>>>>::deref(
                &raw const h,
            ),
            *na,
            __args,
        );
        (*<unique_ptr_2<__tree_node<_Tp, _Tp>, __tree_node_destructor<allocator<__tree_node<_Tp, _Tp>>>>>::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __erase_unique_3(this: *mut Self, __k: *const _Tp) -> usize
    where
        __default_three_way_comparator<_Tp>: CallWithLhs<_Tp, _Tp>,
    {
        let i = Self::find_mut_3(this, __k);
        if eq::<_Tp, __tree_node_2<_Tp>>(i, Self::end_mut::<__tree_node_2<_Tp>>(this)) {
            return 0;
        }
        Self::erase::<__tree_node_2<_Tp>, allocator<__tree_node_2<_Tp>>>(
            this,
            __tree_const_iterator::<_Tp, *mut __tree_node_2<_Tp>>::from___tree_iterator(i),
        );
        1
    }

    pub unsafe fn __count_unique(this: *const Self, __k: *const _Tp) -> usize
    where
        __default_three_way_comparator<_Tp>: CallWithLhs<_Tp, _Tp>,
    {
        let mut rt_ = Self::__root::<__tree_node_2<_Tp>>(this);
        while !rt_.is_null() {
            let comp_res = __lazy_synth_three_way_comparator::<less<_Tp>, _Tp, _Tp>::call::<
                _Tp,
                _Tp,
                __default_three_way_comparator<_Tp>,
            >(*__k, *<__tree_node_2<_Tp>>::__get_value(rt_));
            if comp_res.__less_2() {
                rt_ = __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<_Tp>>(
                    (*(rt_ as *mut __tree_end_node)).__left,
                );
            } else if comp_res.__greater_2() {
                rt_ = __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<_Tp>>((*rt_).__right);
            } else {
                return 1;
            }
        }
        0
    }
}

impl<_Tp: Copy, _Compare: Copy> __tree<_Tp, _Compare, allocator<_Tp>> {
    #[inline]
    pub unsafe fn destroy_5(this: *mut Self) {
        Self::destroy_with_nd_tree_node_3(this, Self::__root::<__tree_node<_Tp, _Tp>>(this));
    }

    #[inline]
    pub unsafe fn destroy_with_nd_tree_node_3(this: *mut Self, __nd: *mut __tree_node<_Tp, _Tp>) {
        __tree_deleter::<_Tp, _Compare, allocator<_Tp>, allocator<__tree_node<_Tp, _Tp>>>::call_tree_node(
            &mut __tree_deleter::<_Tp, _Compare, allocator<_Tp>, allocator<__tree_node<_Tp, _Tp>>>::new(
                &raw mut (*this).__begin_node as *mut allocator<__tree_node<_Tp, _Tp>>,
            ),
            __nd,
        );
    }

    #[cfg(feature = "torque_base")]
    pub unsafe fn __construct_node_8(
        this: *mut Self,
        __args: _Tp,
    ) -> unique_ptr_2<__tree_node<_Tp, _Tp>, __tree_node_destructor<allocator<__tree_node<_Tp, _Tp>>>>
    where
        unique_ptr_2<__tree_node<_Tp, _Tp>, __tree_node_destructor<allocator<__tree_node<_Tp, _Tp>>>>: rt::Destroy,
    {
        let na: *mut allocator<__tree_node<_Tp, _Tp>> =
            Self::__node_alloc_mut::<allocator<__tree_node<_Tp, _Tp>>>(this);
        let mut h: unique_ptr_2<__tree_node<_Tp, _Tp>, __tree_node_destructor<allocator<__tree_node<_Tp, _Tp>>>> = <unique_ptr_2<__tree_node<_Tp, _Tp>, __tree_node_destructor<allocator<__tree_node<_Tp, _Tp>>>>>::with_p_move(allocator_traits::<allocator<__tree_node<_Tp, _Tp>>>::allocate_allocator(na, 1), __tree_node_destructor::<allocator<__tree_node<_Tp, _Tp>>>::new(na, false));
        let _h = rt::guard(&raw mut h);
        __construct_at_tree_node_3::<_Tp>(
            <unique_ptr_2<__tree_node<_Tp, _Tp>, __tree_node_destructor<allocator<__tree_node<_Tp, _Tp>>>>>::deref(
                &raw const h,
            ),
            *na,
            __args,
        );
        (*<unique_ptr_2<__tree_node<_Tp, _Tp>, __tree_node_destructor<allocator<__tree_node<_Tp, _Tp>>>>>::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy, _Compare: Copy, T: Copy>
    __tree_2<_Tp, _Compare, ZoneAllocator<T>, ZoneAllocator<__tree_node_2<_Tp, T>>>
{
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self) {
        Self::destroy_with_nd_2(this, Self::__root::<__tree_node_2<_Tp, T>>(this));
    }

    #[inline]
    pub unsafe fn destroy_with_nd_2(this: *mut Self, __nd: *mut __tree_node_2<_Tp, T>) {
        __tree_deleter::<_Tp, _Compare, ZoneAllocator<T>, ZoneAllocator<__tree_node_2<_Tp, T>>>::call_tree_node(
            &mut __tree_deleter::<_Tp, _Compare, ZoneAllocator<T>, ZoneAllocator<__tree_node_2<_Tp, T>>>::new(
                &raw mut (*this).__node_alloc,
            ),
            __nd,
        );
    }
}

impl<T: Copy, U: Copy, V: Copy>
    __tree<__value_type<T, U>, __map_value_compare<T, pair<T, U>, V>, allocator<pair<T, U>>>
{
    #[inline]
    pub unsafe fn destroy_8(this: *mut Self)
    where
        U: Destroy<(), (), (), 0, 0, 0>,
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        Self::destroy_with_nd_value_type(this, Self::__root::<__tree_node<__value_type<T, U>, pair<T, U>>>(this));
    }

    #[inline]
    pub unsafe fn destroy_with_nd_value_type(this: *mut Self, __nd: *mut __tree_node<__value_type<T, U>, pair<T, U>>)
    where
        U: Destroy<(), (), (), 0, 0, 0>,
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        __tree_deleter::<
            __value_type<T, U>,
            __map_value_compare<T, pair<T, U>, V>,
            allocator<pair<T, U>>,
            allocator<__tree_node<__value_type<T, U>, pair<T, U>>>,
        >::call_value_type(
            &mut __tree_deleter::<
                __value_type<T, U>,
                __map_value_compare<T, pair<T, U>, V>,
                allocator<pair<T, U>>,
                allocator<__tree_node<__value_type<T, U>, pair<T, U>>>,
            >::new(
                &raw mut (*this).__begin_node as *mut allocator<__tree_node<__value_type<T, U>, pair<T, U>>>
            ),
            __nd,
        );
    }

    pub unsafe fn __construct_node_tuple_tuple_2<_Args1: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut _Args1,
        __args_3: *mut tuple_0,
    ) -> W
    where
        W: rt::Destroy
            + NewWithP<
                __tree_node<__value_type<T, U>, pair<T, U>>,
                __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
            > + Deref<__tree_node<__value_type<T, U>, pair<T, U>>, *mut __tree_node<__value_type<T, U>, pair<T, U>>>
            + GetDeleter<__tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>>,
        *mut __tree_node<__value_type<T, U>, pair<T, U>>: ConstructAtI32PiecewiseConstructT<
                allocator<__tree_node<__value_type<T, U>, pair<T, U>>>,
                piecewise_construct_t,
                _Args1,
                tuple_0,
                *mut allocator<__tree_node<__value_type<T, U>, pair<T, U>>>,
                *const piecewise_construct_t,
                _Args1,
                tuple_0,
                X,
                0,
            >,
    {
        let na = Self::__node_alloc_mut::<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>(this);
        let mut h = <W as NewWithP<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >>::new(
            allocator_traits::<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>::allocate::<
                __tree_node<__value_type<T, U>, pair<T, U>>,
            >(na, 1),
            __tree_node_destructor::<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        <*mut __tree_node<__value_type<T, U>, pair<T, U>> as ConstructAtI32PiecewiseConstructT<
            allocator<__tree_node<__value_type<T, U>, pair<T, U>>>,
            piecewise_construct_t,
            _Args1,
            tuple_0,
            *mut allocator<__tree_node<__value_type<T, U>, pair<T, U>>>,
            *const piecewise_construct_t,
            _Args1,
            tuple_0,
            X,
            0,
        >>::__construct_at(
            <W as Deref<
                __tree_node<__value_type<T, U>, pair<T, U>>,
                *mut __tree_node<__value_type<T, U>, pair<T, U>>,
            >>::deref(&raw const h),
            *na,
            *__args,
            *__args_2,
            *__args_3,
        );
        (*<W as GetDeleter<__tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>>>::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_tuple_tuple_3<_Args1: Copy, W: Copy>(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: _Args1,
        __args_3: tuple_0,
    ) -> unique_ptr_2<W, __tree_node_destructor<allocator<W>>>
    where
        unique_ptr_2<W, __tree_node_destructor<allocator<W>>>: rt::Destroy,
        *mut W: ConstructAtI32PiecewiseConstructT<
                allocator<W>,
                piecewise_construct_t,
                _Args1,
                tuple_0,
                *mut allocator<W>,
                *const piecewise_construct_t,
                _Args1,
                tuple_0,
                (),
                0,
            >,
    {
        let na = Self::__node_alloc_mut::<allocator<W>>(this);
        let mut h = <unique_ptr_2<W, __tree_node_destructor<allocator<W>>>>::with_p_move(
            allocator_traits::<allocator<W>>::allocate::<W>(na, 1),
            __tree_node_destructor::<allocator<W>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        <*mut W as ConstructAtI32PiecewiseConstructT<
            allocator<W>,
            piecewise_construct_t,
            _Args1,
            tuple_0,
            *mut allocator<W>,
            *const piecewise_construct_t,
            _Args1,
            tuple_0,
            (),
            0,
        >>::__construct_at(
            <unique_ptr_2<W, __tree_node_destructor<allocator<W>>>>::deref(&raw const h),
            *na,
            __args,
            __args_2,
            __args_3,
        );
        (*<unique_ptr_2<W, __tree_node_destructor<allocator<W>>>>::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_pair_move<W: Copy>(
        this: *mut Self,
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
        pair<T, U>: memory::NewWithP<W>,
    {
        let na = Self::__node_alloc_mut::<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>(this);
        let mut h = <unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >>::with_p_move(
            allocator_traits::<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>::allocate::<
                __tree_node<__value_type<T, U>, pair<T, U>>,
            >(na, 1),
            __tree_node_destructor::<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_ref_value_type_pair::<
            T,
            U,
            allocator<__tree_node<__value_type<T, U>, pair<T, U>>>,
            W,
            allocator<__tree_node<__value_type<T, U>, pair<T, U>>>,
        >(
            <unique_ptr_2<
                __tree_node<__value_type<T, U>, pair<T, U>>,
                __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
            >>::deref(&raw const h),
            *na,
            __args,
        );
        (*<unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >>::get_deleter(&raw mut h))
        .__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

#[cfg(feature = "torque_base")]
impl<T: Copy, U: Copy>
    __tree<
        __value_type<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
        __map_value_compare<T, pair<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>, U>,
        allocator<pair<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>>,
    >
{
    #[inline]
    pub unsafe fn destroy_6(this: *mut Self) {
        Self::destroy_with_nd_value_type_5(
            this,
            Self::__root::<
                __tree_node<
                    __value_type<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
                    pair<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
                >,
            >(this),
        );
    }

    #[inline]
    pub unsafe fn destroy_with_nd_value_type_5(
        this: *mut Self,
        __nd: *mut __tree_node<
            __value_type<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
            pair<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
        >,
    ) {
        __tree_deleter::<
            __value_type<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
            __map_value_compare<T, pair<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>, U>,
            allocator<pair<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>>,
            allocator<
                __tree_node<
                    __value_type<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
                    pair<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
                >,
            >,
        >::call_value_type_5(
            &mut __tree_deleter::<
                __value_type<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
                __map_value_compare<T, pair<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>, U>,
                allocator<pair<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>>,
                allocator<
                    __tree_node<
                        __value_type<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
                        pair<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
                    >,
                >,
            >::new(
                &raw mut (*this).__begin_node
                    as *mut allocator<
                        __tree_node<
                            __value_type<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
                            pair<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
                        >,
                    >,
            ),
            __nd,
        );
    }
}

impl<T: Copy, U: Copy>
    __tree<
        __value_type<T, vector<U, allocator<U>>>,
        __map_value_compare<T, pair<T, vector<U, allocator<U>>>, less<T>>,
        allocator<pair<T, vector<U, allocator<U>>>>,
    >
{
    #[inline]
    pub unsafe fn destroy_6(this: *mut Self)
    where
        U: Destroy<(), (), (), 0, 0, 0>,
    {
        Self::destroy_with_nd_value_type_3(
            this,
            Self::__root::<__tree_node<__value_type<T, vector<U, allocator<U>>>, pair<T, vector<U, allocator<U>>>>>(
                this,
            ),
        );
    }

    #[inline]
    pub unsafe fn destroy_with_nd_value_type_3(
        this: *mut Self,
        __nd: *mut __tree_node<__value_type<T, vector<U, allocator<U>>>, pair<T, vector<U, allocator<U>>>>,
    ) where
        U: Destroy<(), (), (), 0, 0, 0>,
    {
        __tree_deleter::<
            __value_type<T, vector<U, allocator<U>>>,
            __map_value_compare<T, pair<T, vector<U, allocator<U>>>, less<T>>,
            allocator<pair<T, vector<U, allocator<U>>>>,
            allocator<__tree_node<__value_type<T, vector<U, allocator<U>>>, pair<T, vector<U, allocator<U>>>>>,
        >::call_value_type_3(
            &mut __tree_deleter::<
                __value_type<T, vector<U, allocator<U>>>,
                __map_value_compare<T, pair<T, vector<U, allocator<U>>>, less<T>>,
                allocator<pair<T, vector<U, allocator<U>>>>,
                allocator<__tree_node<__value_type<T, vector<U, allocator<U>>>, pair<T, vector<U, allocator<U>>>>>,
            >::new(
                &raw mut (*this).__begin_node
                    as *mut allocator<
                        __tree_node<__value_type<T, vector<U, allocator<U>>>, pair<T, vector<U, allocator<U>>>>,
                    >,
            ),
            __nd,
        );
    }
}

impl<T: Copy, U: Copy>
    __tree<
        __value_type<T, unique_ptr<U, default_delete<U>>>,
        __map_value_compare<T, pair<T, unique_ptr<U, default_delete<U>>>, less<T>>,
        allocator<pair<T, unique_ptr<U, default_delete<U>>>>,
    >
{
    #[inline]
    pub unsafe fn destroy_10(this: *mut Self)
    where
        U: Destroy<(), (), (), 0, 0, 0>,
    {
        Self::destroy_with_nd_value_type_4(
            this,
            Self::__root::<
                __tree_node<
                    __value_type<T, unique_ptr<U, default_delete<U>>>,
                    pair<T, unique_ptr<U, default_delete<U>>>,
                >,
            >(this),
        );
    }

    #[inline]
    pub unsafe fn destroy_11(this: *mut Self)
    where
        U: Destroy<(), (), (), 0, 0, 0>,
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        Self::destroy_with_nd_value_type_3(
            this,
            Self::__root::<
                __tree_node<
                    __value_type<T, unique_ptr<U, default_delete<U>>>,
                    pair<T, unique_ptr<U, default_delete<U>>>,
                >,
            >(this),
        );
    }

    #[inline]
    pub unsafe fn destroy_with_nd_value_type_4(
        this: *mut Self,
        __nd: *mut __tree_node<
            __value_type<T, unique_ptr<U, default_delete<U>>>,
            pair<T, unique_ptr<U, default_delete<U>>>,
        >,
    ) where
        U: Destroy<(), (), (), 0, 0, 0>,
    {
        __tree_deleter::<
            __value_type<T, unique_ptr<U, default_delete<U>>>,
            __map_value_compare<T, pair<T, unique_ptr<U, default_delete<U>>>, less<T>>,
            allocator<pair<T, unique_ptr<U, default_delete<U>>>>,
            allocator<
                __tree_node<
                    __value_type<T, unique_ptr<U, default_delete<U>>>,
                    pair<T, unique_ptr<U, default_delete<U>>>,
                >,
            >,
        >::call_value_type_3(
            &mut __tree_deleter::<
                __value_type<T, unique_ptr<U, default_delete<U>>>,
                __map_value_compare<T, pair<T, unique_ptr<U, default_delete<U>>>, less<T>>,
                allocator<pair<T, unique_ptr<U, default_delete<U>>>>,
                allocator<
                    __tree_node<
                        __value_type<T, unique_ptr<U, default_delete<U>>>,
                        pair<T, unique_ptr<U, default_delete<U>>>,
                    >,
                >,
            >::new(
                &raw mut (*this).__begin_node
                    as *mut allocator<
                        __tree_node<
                            __value_type<T, unique_ptr<U, default_delete<U>>>,
                            pair<T, unique_ptr<U, default_delete<U>>>,
                        >,
                    >,
            ),
            __nd,
        );
    }

    #[inline]
    pub unsafe fn destroy_with_nd_value_type_3(
        this: *mut Self,
        __nd: *mut __tree_node<
            __value_type<T, unique_ptr<U, default_delete<U>>>,
            pair<T, unique_ptr<U, default_delete<U>>>,
        >,
    ) where
        U: Destroy<(), (), (), 0, 0, 0>,
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        __tree_deleter::<
            __value_type<T, unique_ptr<U, default_delete<U>>>,
            __map_value_compare<T, pair<T, unique_ptr<U, default_delete<U>>>, less<T>>,
            allocator<pair<T, unique_ptr<U, default_delete<U>>>>,
            allocator<
                __tree_node<
                    __value_type<T, unique_ptr<U, default_delete<U>>>,
                    pair<T, unique_ptr<U, default_delete<U>>>,
                >,
            >,
        >::call_value_type_4(
            &mut __tree_deleter::<
                __value_type<T, unique_ptr<U, default_delete<U>>>,
                __map_value_compare<T, pair<T, unique_ptr<U, default_delete<U>>>, less<T>>,
                allocator<pair<T, unique_ptr<U, default_delete<U>>>>,
                allocator<
                    __tree_node<
                        __value_type<T, unique_ptr<U, default_delete<U>>>,
                        pair<T, unique_ptr<U, default_delete<U>>>,
                    >,
                >,
            >::new(
                &raw mut (*this).__begin_node
                    as *mut allocator<
                        __tree_node<
                            __value_type<T, unique_ptr<U, default_delete<U>>>,
                            pair<T, unique_ptr<U, default_delete<U>>>,
                        >,
                    >,
            ),
            __nd,
        );
    }

    pub unsafe fn clear_4(this: *mut Self)
    where
        U: Destroy<(), (), (), 0, 0, 0>,
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        Self::destroy_with_nd_value_type_3(
            this,
            Self::__root::<
                __tree_node<
                    __value_type<T, unique_ptr<U, default_delete<U>>>,
                    pair<T, unique_ptr<U, default_delete<U>>>,
                >,
            >(this),
        );
        (*this).__size = 0;
        (*this).__begin_node = Self::__end_node_mut(this);
        (*Self::__end_node_mut(this)).__left = std::ptr::null_mut::<__tree_node_base>();
    }

    pub unsafe fn erase_value_type_3(
        this: *mut Self,
        __p: __tree_const_iterator<
            __value_type<T, unique_ptr<U, default_delete<U>>>,
            *mut __tree_node<
                __value_type<T, unique_ptr<U, default_delete<U>>>,
                pair<T, unique_ptr<U, default_delete<U>>>,
            >,
        >,
    ) -> __tree_iterator<
        __value_type<T, unique_ptr<U, default_delete<U>>>,
        *mut __tree_node<__value_type<T, unique_ptr<U, default_delete<U>>>, pair<T, unique_ptr<U, default_delete<U>>>>,
    >
    where
        U: Destroy<(), (), (), 0, 0, 0>,
    {
        let np = __tree_const_iterator::<
            __value_type<T, unique_ptr<U, default_delete<U>>>,
            *mut __tree_node<
                __value_type<T, unique_ptr<U, default_delete<U>>>,
                pair<T, unique_ptr<U, default_delete<U>>>,
            >,
        >::__get_np(&raw const __p);
        let r = Self::__remove_node_pointer::<
            __tree_node<__value_type<T, unique_ptr<U, default_delete<U>>>, pair<T, unique_ptr<U, default_delete<U>>>>,
        >(this, np);
        let na = Self::__node_alloc_mut::<
            allocator<
                __tree_node<
                    __value_type<T, unique_ptr<U, default_delete<U>>>,
                    pair<T, unique_ptr<U, default_delete<U>>>,
                >,
            >,
        >(this);
        allocator_traits::<
            allocator<
                __tree_node<
                    __value_type<T, unique_ptr<U, default_delete<U>>>,
                    pair<T, unique_ptr<U, default_delete<U>>>,
                >,
            >,
        >::destroy_pair_3::<T, U>(
            *na,
            __tree_const_iterator::<
                __value_type<T, unique_ptr<U, default_delete<U>>>,
                *mut __tree_node<
                    __value_type<T, unique_ptr<U, default_delete<U>>>,
                    pair<T, unique_ptr<U, default_delete<U>>>,
                >,
            >::deref::<pair<T, unique_ptr<U, default_delete<U>>>>(&raw const __p)
                as *mut pair<T, unique_ptr<U, default_delete<U>>>,
        );
        allocator_traits::<
            allocator<
                __tree_node<
                    __value_type<T, unique_ptr<U, default_delete<U>>>,
                    pair<T, unique_ptr<U, default_delete<U>>>,
                >,
            >,
        >::deallocate::<
            __tree_node<__value_type<T, unique_ptr<U, default_delete<U>>>, pair<T, unique_ptr<U, default_delete<U>>>>,
        >(na, np, 1);
        r
    }
}

impl<T: Copy, U: Copy> __tree<__value_type<T, U>, __map_value_compare<T, pair<T, U>, less<T>>, allocator<pair<T, U>>> {
    #[inline]
    pub unsafe fn destroy_9(this: *mut Self)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        Self::destroy_with_nd_value_type_2(this, Self::__root::<__tree_node<__value_type<T, U>, pair<T, U>>>(this));
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __emplace_unique_tuple_2(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const T>,
        __args_3: *mut tuple_0,
    ) -> pair<__tree_iterator<__value_type<T, U>, *mut __tree_node<__value_type<T, U>, pair<T, U>>>, bool>
    where
        unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __lazy_compare_result<LessVoid, T>: Less_3 + Greater_3,
        __tree_node<__value_type<T, U>, pair<T, U>>:
            ConstructWithNaFn<T, allocator<__tree_node<__value_type<T, U>, pair<T, U>>>, tuple_1<*const T>>,
    {
        __try_key_extraction_tuple_3::<T, U>(
            TreeEmplaceUniqueClosure_3::<
                __value_type<T, U>,
                __map_value_compare<T, pair<T, U>, less<T>>,
                allocator<pair<T, U>>,
                tuple_1<*const T>,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
            TreeEmplaceUniqueClosure_4::<
                __value_type<T, U>,
                __map_value_compare<T, pair<T, U>, less<T>>,
                allocator<pair<T, U>>,
                tuple_1<*const T>,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __find_equal_2<_Key: Copy>(
        this: *const Self,
        __v: *const _Key,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base>
    where
        LazySynthThreeWayComparatorMapValueCompare<
            __map_value_compare<T, pair<T, U>, LessVoid>,
            _Key,
            pair<T, U>,
            __lazy_synth_three_way_comparator<LessVoid, _Key, T>,
        >: Call<_Key, T, U, ()>,
    {
        Self::__find_equal_mut_6::<_Key>(this as *mut Self, __v)
    }

    #[inline]
    pub unsafe fn destroy_with_nd_value_type_2(this: *mut Self, __nd: *mut __tree_node<__value_type<T, U>, pair<T, U>>)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        __tree_deleter::<
            __value_type<T, U>,
            __map_value_compare<T, pair<T, U>, less<T>>,
            allocator<pair<T, U>>,
            allocator<__tree_node<__value_type<T, U>, pair<T, U>>>,
        >::call_value_type_2(
            &mut __tree_deleter::<
                __value_type<T, U>,
                __map_value_compare<T, pair<T, U>, less<T>>,
                allocator<pair<T, U>>,
                allocator<__tree_node<__value_type<T, U>, pair<T, U>>>,
            >::new(
                &raw mut (*this).__begin_node as *mut allocator<__tree_node<__value_type<T, U>, pair<T, U>>>
            ),
            __nd,
        );
    }

    pub unsafe fn __move_assign<V: Copy>(this: *mut Self, __t: *mut Self, p2: false_type)
    where
        __tree_deleter<
            __value_type<T, U>,
            __map_value_compare<T, pair<T, U>, less<T>>,
            allocator<pair<T, U>>,
            allocator<V>,
        >: memory::Call<V, ()>,
    {
        Self::destroy_with_nd::<V, ()>(
            this,
            __static_fancy_pointer_cast::<__tree_node_base, V>((*Self::__end_node_mut(this)).__left),
        );
        (*this).__begin_node = (*__t).__begin_node;
        (*this).__end_node = (*__t).__end_node;
        Self::__move_assign_alloc(this, __t);
        (*this).__size = (*__t).__size;
        __map_value_compare::<T, pair<T, U>, less<T>>::assign_move(
            &raw mut (*this).__begin_node as *mut __map_value_compare<T, pair<T, U>, less<T>>,
            &raw mut (*__t).__begin_node as *mut __map_value_compare<T, pair<T, U>, less<T>>,
        );
        if (*this).__size == 0 {
            (*this).__begin_node = Self::__end_node_mut(this);
        } else {
            (*(*Self::__end_node_mut(this)).__left).__parent =
                __static_fancy_pointer_cast_2::<__tree_end_node>(Self::__end_node_mut(this));
            (*__t).__begin_node = Self::__end_node_mut(__t);
            (*Self::__end_node_mut(__t)).__left = std::ptr::null_mut::<__tree_node_base>();
            (*__t).__size = 0;
        }
    }

    pub unsafe fn clear_3(this: *mut Self)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        Self::destroy_with_nd_value_type_2(this, Self::__root::<__tree_node<__value_type<T, U>, pair<T, U>>>(this));
        (*this).__size = 0;
        (*this).__begin_node = Self::__end_node_mut(this);
        (*Self::__end_node_mut(this)).__left = std::ptr::null_mut::<__tree_node_base>();
    }

    pub unsafe fn clear_5(this: *mut Self)
    where
        U: Destroy<(), (), (), 0, 0, 0>,
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        Self::destroy_with_nd_value_type(this, Self::__root::<__tree_node<__value_type<T, U>, pair<T, U>>>(this));
        (*this).__size = 0;
        (*this).__begin_node = Self::__end_node_mut(this);
        (*Self::__end_node_mut(this)).__left = std::ptr::null_mut::<__tree_node_base>();
    }

    pub unsafe fn __find_equal_mut_4<_Key: Copy, V: Copy>(
        this: *mut Self,
        __v: *const _Key,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base>
    where
        V: NewString<T, U, LessVoid> + CallF64<_Key, T, U>,
    {
        let mut nd = Self::__root::<__tree_node_2<__value_type<T, U>, pair<T, U>>>(this);
        if nd.is_null() {
            let end = Self::__end_node_mut(this);
            return pair::with_u1(end, &raw mut (*end).__left);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent::<T, U>(*Self::value_comp_mut(this));
        let comp = <V as NewString<T, U, LessVoid>>::new(&raw const transparent);
        loop {
            let comp_res = <V as CallF64<_Key, T, U>>::call(
                &raw const comp,
                *__v,
                *__tree_node_2::<__value_type<T, U>, pair<T, U>>::__get_value(nd),
            );
            if comp_res.__less_2() {
                if (*(nd as *mut __tree_end_node)).__left.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<__tree_node_2<__value_type<T, U>, pair<T, U>>, __tree_end_node>(
                            nd,
                        ),
                        &raw mut (*(nd as *mut __tree_end_node)).__left,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_end_node)).__left;
                nd = __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<__value_type<T, U>, pair<T, U>>>(
                    (*(nd as *mut __tree_end_node)).__left,
                );
            } else if comp_res.__greater_2() {
                if (*nd).__right.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<__tree_node_2<__value_type<T, U>, pair<T, U>>, __tree_end_node>(
                            nd,
                        ),
                        &raw mut (*nd).__right,
                    );
                }
                node_ptr = &raw mut (*nd).__right;
                nd = __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<__value_type<T, U>, pair<T, U>>>(
                    (*nd).__right,
                );
            } else {
                return pair::with_u1(
                    __static_fancy_pointer_cast::<__tree_node_2<__value_type<T, U>, pair<T, U>>, __tree_end_node>(nd),
                    node_ptr,
                );
            }
        }
    }

    #[cfg(feature = "torque_base")]
    pub unsafe fn __construct_node_tuple_tuple_5(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const T>,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<
        __tree_node<__value_type<T, U>, pair<T, U>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __tree_node<__value_type<T, U>, pair<T, U>>:
            ConstructWithNaFn<T, allocator<__tree_node<__value_type<T, U>, pair<T, U>>>, tuple_1<*const T>>,
    {
        let na: *mut allocator<__tree_node<__value_type<T, U>, pair<T, U>>> =
            Self::__node_alloc_mut::<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>(this);
        let mut h: unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        > = <unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >>::with_p_move(
            allocator_traits::<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>::allocate_allocator(na, 1),
            __tree_node_destructor::<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_6::<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            allocator<__tree_node<__value_type<T, U>, pair<T, U>>>,
            piecewise_construct_t,
            tuple_1<*const T>,
            tuple_0,
            allocator<__tree_node<__value_type<T, U>, pair<T, U>>>,
            *const piecewise_construct_t,
            tuple_1<*const T>,
            tuple_0,
        >(
            <unique_ptr_2<
                __tree_node<__value_type<T, U>, pair<T, U>>,
                __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
            >>::deref(&raw const h),
            *na,
            *__args,
            *__args_2,
            *__args_3,
        );
        (*<unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >>::get_deleter(&raw mut h))
        .__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_2<V: Copy, W: Copy, X: Copy, Y: Copy, _Args0: Copy, _Args1: Copy>(
        this: *mut Self,
        __args: V,
        __args_2: W,
    ) -> X
    where
        X: rt::Destroy
            + NewWithP<Y, __tree_node_destructor<allocator<Y>>>
            + Deref<Y, *mut Y>
            + GetDeleter<__tree_node_destructor<allocator<Y>>>,
        Y: ConstructWithNaWrapperTypeInfo<allocator<Y>, V, W, allocator<Y>, _Args0, _Args1>,
    {
        let na = Self::__node_alloc_mut::<allocator<Y>>(this);
        let mut h = <X as NewWithP<Y, __tree_node_destructor<allocator<Y>>>>::new(
            allocator_traits::<allocator<Y>>::allocate::<Y>(na, 1),
            __tree_node_destructor::<allocator<Y>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_ref_3::<Y, allocator<Y>, V, W, allocator<Y>, _Args0, _Args1>(
            <X as Deref<Y, *mut Y>>::deref(&raw const h),
            *na,
            __args,
            __args_2,
        );
        (*<X as GetDeleter<__tree_node_destructor<allocator<Y>>>>::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_ptr_move(
        this: *mut Self,
        __args: *mut pair<T, U>,
    ) -> unique_ptr_2<
        __tree_node<__value_type<T, U>, pair<T, U>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        U: NewWithZone<*mut U, (), false, (), (), false>,
    {
        let na = Self::__node_alloc_mut::<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>(this);
        let mut h = <unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >>::with_p_move(
            allocator_traits::<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>::allocate::<
                __tree_node<__value_type<T, U>, pair<T, U>>,
            >(na, 1),
            __tree_node_destructor::<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_ptr_value_type::<T, U>(
            <unique_ptr_2<
                __tree_node<__value_type<T, U>, pair<T, U>>,
                __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
            >>::deref(&raw const h),
            *na,
            __args,
        );
        (*<unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >>::get_deleter(&raw mut h))
        .__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_tuple_tuple_4(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const T>,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<
        __tree_node<__value_type<T, U>, pair<T, U>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        U: Construct,
    {
        let na = Self::__node_alloc_mut::<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>(this);
        let mut h = <unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >>::with_p_move(
            allocator_traits::<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>::allocate::<
                __tree_node<__value_type<T, U>, pair<T, U>>,
            >(na, 1),
            __tree_node_destructor::<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_value_type_allocator_tuple_tuple_4::<T, U>(
            <unique_ptr_2<
                __tree_node<__value_type<T, U>, pair<T, U>>,
                __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
            >>::deref(&raw const h),
            *na,
            *__args,
            *__args_2,
            *__args_3,
        );
        (*<unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >>::get_deleter(&raw mut h))
        .__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_tuple_move<_Args1: Copy, V: Copy>(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut _Args1,
        __args_3: *mut tuple_1_2<*mut U>,
    ) -> unique_ptr_2<
        __tree_node<__value_type<T, U>, pair<T, U>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        T: NewWithZone<V, (), false, (), (), false>,
        *mut _Args1: utility::Get<V>,
    {
        let na = Self::__node_alloc_mut::<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>(this);
        let mut h = <unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >>::with_p_move(
            allocator_traits::<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>::allocate::<
                __tree_node<__value_type<T, U>, pair<T, U>>,
            >(na, 1),
            __tree_node_destructor::<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_value_type_allocator_tuple_move_tuple::<T, U, _Args1, V>(
            <unique_ptr_2<
                __tree_node<__value_type<T, U>, pair<T, U>>,
                __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
            >>::deref(&raw const h),
            *na,
            *__args,
            *__args_2,
            *__args_3,
        );
        (*<unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >>::get_deleter(&raw mut h))
        .__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_pair_move_2(
        this: *mut Self,
        __args: *mut pair<T, U>,
    ) -> unique_ptr_2<
        __tree_node<__value_type<T, U>, pair<T, U>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        pair<T, U>: ConstructWithP,
    {
        let na = Self::__node_alloc_mut::<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>(this);
        let mut h = <unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >>::with_p_move(
            allocator_traits::<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>::allocate::<
                __tree_node<__value_type<T, U>, pair<T, U>>,
            >(na, 1),
            __tree_node_destructor::<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_value_type_allocator_value_type_move::<T, U>(
            <unique_ptr_2<
                __tree_node<__value_type<T, U>, pair<T, U>>,
                __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
            >>::deref(&raw const h),
            *na,
            __args,
        );
        (*<unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >>::get_deleter(&raw mut h))
        .__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "unittests")]
    pub unsafe fn __construct_node_pair(
        this: *mut Self,
        __args: *const pair<T, U>,
    ) -> unique_ptr_2<
        __tree_node_2<__value_type<T, U>, pair<T, U>>,
        __tree_node_destructor<allocator<__tree_node_2<__value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __tree_node_2<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<allocator<__tree_node_2<__value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
    {
        let na = Self::__node_alloc_mut::<allocator<__tree_node_2<__value_type<T, U>, pair<T, U>>>>(this);
        let mut h = <unique_ptr_2<
            __tree_node_2<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<allocator<__tree_node_2<__value_type<T, U>, pair<T, U>>>>,
        >>::with_p_move(
            allocator_traits::<allocator<__tree_node_2<__value_type<T, U>, pair<T, U>>>>::allocate::<
                __tree_node_2<__value_type<T, U>, pair<T, U>>,
            >(na, 1),
            __tree_node_destructor::<allocator<__tree_node_2<__value_type<T, U>, pair<T, U>>>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_value_type_allocator_value_type::<T, U>(
            <unique_ptr_2<
                __tree_node_2<__value_type<T, U>, pair<T, U>>,
                __tree_node_destructor<allocator<__tree_node_2<__value_type<T, U>, pair<T, U>>>>,
            >>::deref(&raw const h),
            *na,
            __args,
        );
        (*<unique_ptr_2<
            __tree_node_2<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<allocator<__tree_node_2<__value_type<T, U>, pair<T, U>>>>,
        >>::get_deleter(&raw mut h))
        .__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn erase_value_type_2(
        this: *mut Self,
        __p: __tree_const_iterator<__value_type<T, U>, *mut __tree_node<__value_type<T, U>, pair<T, U>>>,
    ) -> __tree_iterator<__value_type<T, U>, *mut __tree_node<__value_type<T, U>, pair<T, U>>>
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        let np =
            __tree_const_iterator::<__value_type<T, U>, *mut __tree_node<__value_type<T, U>, pair<T, U>>>::__get_np(
                &raw const __p,
            );
        let r = Self::__remove_node_pointer::<__tree_node<__value_type<T, U>, pair<T, U>>>(this, np);
        let na = Self::__node_alloc_mut::<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>(this);
        allocator_traits::<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>::destroy_pair_2::<T, U>(
            *na,
            __tree_const_iterator::<__value_type<T, U>, *mut __tree_node<__value_type<T, U>, pair<T, U>>>::deref::<
                pair<T, U>,
            >(&raw const __p) as *mut pair<T, U>,
        );
        allocator_traits::<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>::deallocate::<
            __tree_node<__value_type<T, U>, pair<T, U>>,
        >(na, np, 1);
        r
    }

    pub unsafe fn erase_value_type(
        this: *mut Self,
        __p: __tree_const_iterator<__value_type<T, U>, *mut __tree_node<__value_type<T, U>, pair<T, U>>>,
    ) -> __tree_iterator<__value_type<T, U>, *mut __tree_node<__value_type<T, U>, pair<T, U>>>
    where
        U: Destroy<(), (), (), 0, 0, 0>,
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        let np =
            __tree_const_iterator::<__value_type<T, U>, *mut __tree_node<__value_type<T, U>, pair<T, U>>>::__get_np(
                &raw const __p,
            );
        let r = Self::__remove_node_pointer::<__tree_node<__value_type<T, U>, pair<T, U>>>(this, np);
        let na = Self::__node_alloc_mut::<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>(this);
        allocator_traits::<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>::destroy_pair::<T, U>(
            *na,
            __tree_const_iterator::<__value_type<T, U>, *mut __tree_node<__value_type<T, U>, pair<T, U>>>::deref::<
                pair<T, U>,
            >(&raw const __p) as *mut pair<T, U>,
        );
        allocator_traits::<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>::deallocate::<
            __tree_node<__value_type<T, U>, pair<T, U>>,
        >(na, np, 1);
        r
    }
}

#[cfg(feature = "shell")]
impl<T: Copy>
    __tree<
        __value_type<pair<string, ModuleType>, Global<T>>,
        __map_value_compare<
            pair<string, ModuleType>,
            pair<pair<string, ModuleType>, Global<T>>,
            less<pair<string, ModuleType>>,
        >,
        allocator<pair<pair<string, ModuleType>, Global<T>>>,
    >
{
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self) {
        Self::destroy_with_nd_string_pair(
            this,
            Self::__root::<
                __tree_node<
                    __value_type<pair<string, ModuleType>, Global<T>>,
                    pair<pair<string, ModuleType>, Global<T>>,
                >,
            >(this),
        );
    }

    #[inline]
    pub unsafe fn destroy_with_nd_string_pair(
        this: *mut Self,
        __nd: *mut __tree_node<
            __value_type<pair<string, ModuleType>, Global<T>>,
            pair<pair<string, ModuleType>, Global<T>>,
        >,
    ) {
        __tree_deleter::<
            __value_type<pair<string, ModuleType>, Global<T>>,
            __map_value_compare<
                pair<string, ModuleType>,
                pair<pair<string, ModuleType>, Global<T>>,
                less<pair<string, ModuleType>>,
            >,
            allocator<pair<pair<string, ModuleType>, Global<T>>>,
            allocator<
                __tree_node<
                    __value_type<pair<string, ModuleType>, Global<T>>,
                    pair<pair<string, ModuleType>, Global<T>>,
                >,
            >,
        >::call_string_pair(
            &mut __tree_deleter::<
                __value_type<pair<string, ModuleType>, Global<T>>,
                __map_value_compare<
                    pair<string, ModuleType>,
                    pair<pair<string, ModuleType>, Global<T>>,
                    less<pair<string, ModuleType>>,
                >,
                allocator<pair<pair<string, ModuleType>, Global<T>>>,
                allocator<
                    __tree_node<
                        __value_type<pair<string, ModuleType>, Global<T>>,
                        pair<pair<string, ModuleType>, Global<T>>,
                    >,
                >,
            >::new(
                &raw mut (*this).__begin_node
                    as *mut allocator<
                        __tree_node<
                            __value_type<pair<string, ModuleType>, Global<T>>,
                            pair<pair<string, ModuleType>, Global<T>>,
                        >,
                    >,
            ),
            __nd,
        );
    }
}

impl<T: Copy>
    __tree<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, less<string>>,
        allocator<pair<string, T>>,
    >
{
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self) {
        Self::destroy_with_nd_string_value_type(
            this,
            Self::__root::<__tree_node<__value_type<string, T>, pair<string, T>>>(this),
        );
    }

    #[inline]
    pub unsafe fn destroy_3(this: *mut Self)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        Self::destroy_with_nd_string_value_type_2(
            this,
            Self::__root::<__tree_node<__value_type<string, T>, pair<string, T>>>(this),
        );
    }

    #[inline]
    pub unsafe fn __emplace_unique_2<_Args0: Copy, U: Copy, _Args1: Copy, V: Copy>(
        this: *mut Self,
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
                    __tree_iterator<
                        __value_type<string, T>,
                        *mut __tree_node<__value_type<string, T>, pair<string, T>>,
                    >,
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
        __try_key_extraction_2::<T, _Args0, _Args1, U, V>(
            TreeEmplaceUniqueClosureStringPair::<
                __value_type<string, T>,
                __map_value_compare<string, pair<string, T>, less<string>>,
                allocator<pair<string, T>>,
                _Args0,
                _Args1,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
            TreeEmplaceUniqueClosureStringPair_2::<
                __value_type<string, T>,
                __map_value_compare<string, pair<string, T>, less<string>>,
                allocator<pair<string, T>>,
                _Args0,
                _Args1,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
            __args_2,
        )
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __emplace_unique_string_tuple(
        this: *mut Self,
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
        __try_key_extraction_string_tuple::<T>(
            TreeEmplaceUniqueClosure_3::<
                __value_type<string, T>,
                __map_value_compare<string, pair<string, T>, less<string>>,
                allocator<pair<string, T>>,
                tuple_1<*const string>,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
            TreeEmplaceUniqueClosure_4::<
                __value_type<string, T>,
                __map_value_compare<string, pair<string, T>, less<string>>,
                allocator<pair<string, T>>,
                tuple_1<*const string>,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_tuple<_Args1: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut _Args1,
        __args_3: *mut tuple_0,
    ) -> pair<__tree_iterator<__value_type<string, T>, *mut __tree_node<__value_type<string, T>, pair<string, T>>>, bool>
    where
        __priority_tag_1: TryKeyExtractionImplWithPc<
                TreeEmplaceUniqueClosure_3<
                    __value_type<string, T>,
                    __map_value_compare<string, pair<string, T>, less<string>>,
                    allocator<pair<string, T>>,
                    _Args1,
                >,
                TreeEmplaceUniqueClosure_4<
                    __value_type<string, T>,
                    __map_value_compare<string, pair<string, T>, less<string>>,
                    allocator<pair<string, T>>,
                    _Args1,
                >,
                _Args1,
                __tree_iterator<__value_type<string, T>, *mut __tree_node<__value_type<string, T>, pair<string, T>>>,
                string,
                pair<
                    __tree_iterator<
                        __value_type<string, T>,
                        *mut __tree_node<__value_type<string, T>, pair<string, T>>,
                    >,
                    bool,
                >,
                U,
                V,
            >,
    {
        __try_key_extraction_tuple_2::<
            TreeEmplaceUniqueClosure_3<
                __value_type<string, T>,
                __map_value_compare<string, pair<string, T>, less<string>>,
                allocator<pair<string, T>>,
                _Args1,
            >,
            TreeEmplaceUniqueClosure_4<
                __value_type<string, T>,
                __map_value_compare<string, pair<string, T>, less<string>>,
                allocator<pair<string, T>>,
                _Args1,
            >,
            _Args1,
            __tree_iterator<__value_type<string, T>, *mut __tree_node<__value_type<string, T>, pair<string, T>>>,
            string,
            U,
            V,
        >(
            TreeEmplaceUniqueClosure_3::<
                __value_type<string, T>,
                __map_value_compare<string, pair<string, T>, less<string>>,
                allocator<pair<string, T>>,
                _Args1,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
            TreeEmplaceUniqueClosure_4::<
                __value_type<string, T>,
                __map_value_compare<string, pair<string, T>, less<string>>,
                allocator<pair<string, T>>,
                _Args1,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn find_mut_string(
        this: *mut Self,
        __key: *const string,
    ) -> __tree_iterator<__value_type<string, T>, *mut __tree_node<__value_type<string, T>, pair<string, T>>> {
        let __match = Self::__find_equal_mut_string(this, __key).second;
        if (*__match).is_null() {
            return Self::end_mut::<__tree_node<__value_type<string, T>, pair<string, T>>>(this);
        }
        __tree_iterator::with_p(__static_fancy_pointer_cast::<
            __tree_node_base,
            __tree_node<__value_type<string, T>, pair<string, T>>,
        >(*__match))
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn find_2(
        this: *const Self,
        __key: *const string,
    ) -> __tree_const_iterator<__value_type<string, T>, *mut __tree_node<__value_type<string, T>, pair<string, T>>>
    {
        let __match = Self::__find_equal_string(this, __key).second;
        if (*__match).is_null() {
            return Self::end::<__tree_node<__value_type<string, T>, pair<string, T>>>(this);
        }
        __tree_const_iterator::with_p(__static_fancy_pointer_cast::<
            __tree_node_base,
            __tree_node<__value_type<string, T>, pair<string, T>>,
        >(*__match))
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __find_equal_string(
        this: *const Self,
        __v: *const string,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> {
        Self::__find_equal_mut_string(this as *mut Self, __v)
    }

    #[inline]
    pub unsafe fn destroy_with_nd_string_value_type(
        this: *mut Self,
        __nd: *mut __tree_node<__value_type<string, T>, pair<string, T>>,
    ) {
        __tree_deleter::<
            __value_type<string, T>,
            __map_value_compare<string, pair<string, T>, less<string>>,
            allocator<pair<string, T>>,
            allocator<__tree_node<__value_type<string, T>, pair<string, T>>>,
        >::call_string_value_type_2(
            &mut __tree_deleter::<
                __value_type<string, T>,
                __map_value_compare<string, pair<string, T>, less<string>>,
                allocator<pair<string, T>>,
                allocator<__tree_node<__value_type<string, T>, pair<string, T>>>,
            >::new(
                &raw mut (*this).__begin_node as *mut allocator<__tree_node<__value_type<string, T>, pair<string, T>>>,
            ),
            __nd,
        );
    }

    #[inline]
    pub unsafe fn destroy_with_nd_string_value_type_2(
        this: *mut Self,
        __nd: *mut __tree_node<__value_type<string, T>, pair<string, T>>,
    ) where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        __tree_deleter::<
            __value_type<string, T>,
            __map_value_compare<string, pair<string, T>, less<string>>,
            allocator<pair<string, T>>,
            allocator<__tree_node<__value_type<string, T>, pair<string, T>>>,
        >::call_string_value_type(
            &mut __tree_deleter::<
                __value_type<string, T>,
                __map_value_compare<string, pair<string, T>, less<string>>,
                allocator<pair<string, T>>,
                allocator<__tree_node<__value_type<string, T>, pair<string, T>>>,
            >::new(
                &raw mut (*this).__begin_node as *mut allocator<__tree_node<__value_type<string, T>, pair<string, T>>>,
            ),
            __nd,
        );
    }

    #[cfg(feature = "torque_base")]
    pub unsafe fn __find_equal_mut_string(
        this: *mut Self,
        __v: *const string,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> {
        let mut nd: *mut __tree_node<__value_type<string, T>, pair<string, T>> =
            Self::__root::<__tree_node<__value_type<string, T>, pair<string, T>>>(this);
        if nd.is_null() {
            let end: *mut __tree_end_node = Self::__end_node_mut(this);
            return pair::with_u1(end, &raw mut (*end).__left);
        }
        let mut node_ptr: *mut *mut __tree_node_base = Self::__root_ptr(this);
        let transparent: __map_value_compare<string, pair<string, T>, LessVoid> =
            __as_transparent::<string, T>(*Self::value_comp_mut(this));
        let comp: LazySynthThreeWayComparatorMapValueCompare<
            __map_value_compare<string, pair<string, T>, LessVoid>,
            string,
            pair<string, T>,
            __lazy_synth_three_way_comparator<LessVoid, string, string>,
        > = LazySynthThreeWayComparatorMapValueCompare::<
            __map_value_compare<string, pair<string, T>, LessVoid>,
            string,
            pair<string, T>,
            __lazy_synth_three_way_comparator<LessVoid, string, string>,
        >::new(&raw const transparent);
        loop {
            let comp_res: __eager_compare_result = LazySynthThreeWayComparatorMapValueCompare::<
                __map_value_compare<string, pair<string, T>, LessVoid>,
                string,
                pair<string, T>,
                __lazy_synth_three_way_comparator<LessVoid, string, string>,
            >::call_string(
                &raw const comp,
                __v,
                __tree_node::<__value_type<string, T>, pair<string, T>>::__get_value(nd),
            );
            if comp_res.__less() {
                if (*(nd as *mut __tree_end_node)).__left.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<
                            __tree_node<__value_type<string, T>, pair<string, T>>,
                            __tree_end_node,
                        >(nd),
                        &raw mut (*(nd as *mut __tree_end_node)).__left,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_end_node)).__left;
                nd = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<__value_type<string, T>, pair<string, T>>,
                >((*(nd as *mut __tree_end_node)).__left);
            } else if comp_res.__greater() {
                if (*(nd as *mut __tree_node_base)).__right.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<
                            __tree_node<__value_type<string, T>, pair<string, T>>,
                            __tree_end_node,
                        >(nd),
                        &raw mut (*(nd as *mut __tree_node_base)).__right,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_node_base)).__right;
                nd = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<__value_type<string, T>, pair<string, T>>,
                >((*(nd as *mut __tree_node_base)).__right);
            } else {
                return pair::with_u1(
                    __static_fancy_pointer_cast::<__tree_node<__value_type<string, T>, pair<string, T>>, __tree_end_node>(
                        nd,
                    ),
                    node_ptr,
                );
            }
        }
    }

    #[cfg(feature = "torque_base")]
    pub unsafe fn __construct_node_4<_Args0: Copy, U: Copy, V: Copy, _Args1: Copy>(
        this: *mut Self,
        __args: _Args0,
        __args_2: U,
    ) -> V
    where
        V: rt::Destroy
            + NewWithP<
                __tree_node<__value_type<string, T>, pair<string, T>>,
                __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
            > + Deref<
                __tree_node<__value_type<string, T>, pair<string, T>>,
                *mut __tree_node<__value_type<string, T>, pair<string, T>>,
            > + GetDeleter<__tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>>,
        __tree_node<__value_type<string, T>, pair<string, T>>:
            ConstructWithNaString<_Args0, U, allocator<__tree_node<__value_type<string, T>, pair<string, T>>>, _Args1>,
    {
        let na: *mut allocator<__tree_node<__value_type<string, T>, pair<string, T>>> =
            Self::__node_alloc_mut::<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>(this);
        let mut h: V = <V as NewWithP<
            __tree_node<__value_type<string, T>, pair<string, T>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
        >>::new(
            allocator_traits::<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>::allocate_allocator(
                na, 1,
            ),
            __tree_node_destructor::<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_2::<
            __tree_node<__value_type<string, T>, pair<string, T>>,
            allocator<__tree_node<__value_type<string, T>, pair<string, T>>>,
            _Args0,
            U,
            *mut allocator<__tree_node<__value_type<string, T>, pair<string, T>>>,
            _Args0,
            _Args1,
        >(
            <V as Deref<
                __tree_node<__value_type<string, T>, pair<string, T>>,
                *mut __tree_node<__value_type<string, T>, pair<string, T>>,
            >>::deref(&raw const h),
            *na,
            __args,
            __args_2,
        );
        (*<V as GetDeleter<
            __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
        >>::get_deleter(&raw mut h))
        .__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_tuple_tuple<_Args1: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut _Args1,
        __args_3: *mut tuple_0,
    ) -> U
    where
        U: rt::Destroy
            + NewWithP<
                __tree_node<__value_type<string, T>, pair<string, T>>,
                __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
            > + Deref<
                __tree_node<__value_type<string, T>, pair<string, T>>,
                *mut __tree_node<__value_type<string, T>, pair<string, T>>,
            > + GetDeleter<__tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>>,
        string: NewWithZone<V, (), false, (), (), false>,
        *mut _Args1: utility::Get<V>,
        T: v8_maybe::New,
    {
        let na: *mut allocator<__tree_node<__value_type<string, T>, pair<string, T>>> =
            Self::__node_alloc_mut::<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>(this);
        let mut h: U = <U as NewWithP<
            __tree_node<__value_type<string, T>, pair<string, T>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
        >>::new(
            allocator_traits::<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>::allocate_allocator(
                na, 1,
            ),
            __tree_node_destructor::<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_string_value_type_tree_node::<T, _Args1, V>(
            <U as Deref<
                __tree_node<__value_type<string, T>, pair<string, T>>,
                *mut __tree_node<__value_type<string, T>, pair<string, T>>,
            >>::deref(&raw const h),
            *na,
            *__args,
            *__args_2,
            *__args_3,
        );
        (*<U as GetDeleter<
            __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
        >>::get_deleter(&raw mut h))
        .__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_string_pair_move<U: Copy>(this: *mut Self, __args: *mut pair<string, T>) -> U
    where
        U: rt::Destroy
            + NewWithP<
                __tree_node<__value_type<string, T>, pair<string, T>>,
                __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
            > + Deref<
                __tree_node<__value_type<string, T>, pair<string, T>>,
                *mut __tree_node<__value_type<string, T>, pair<string, T>>,
            > + GetDeleter<__tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>>,
        T: NewWithZone<*mut T, (), false, (), (), false>,
    {
        let na = Self::__node_alloc_mut::<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>(this);
        let mut h = <U as NewWithP<
            __tree_node<__value_type<string, T>, pair<string, T>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
        >>::new(
            allocator_traits::<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>::allocate::<
                __tree_node<__value_type<string, T>, pair<string, T>>,
            >(na, 1),
            __tree_node_destructor::<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_string_value_type_move::<T>(
            <U as Deref<
                __tree_node<__value_type<string, T>, pair<string, T>>,
                *mut __tree_node<__value_type<string, T>, pair<string, T>>,
            >>::deref(&raw const h),
            *na,
            __args,
        );
        (*<U as GetDeleter<
            __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
        >>::get_deleter(&raw mut h))
        .__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_string_pair_move_2<U: Copy>(this: *mut Self, __args: *mut pair<string, T>) -> U
    where
        U: rt::Destroy
            + NewWithP<
                __tree_node<__value_type<string, T>, pair<string, T>>,
                __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
            > + Deref<
                __tree_node<__value_type<string, T>, pair<string, T>>,
                *mut __tree_node<__value_type<string, T>, pair<string, T>>,
            > + GetDeleter<__tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>>,
        T: NewWithZone<*mut T, (), false, (), (), false>,
    {
        let na = Self::__node_alloc_mut::<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>(this);
        let mut h = <U as NewWithP<
            __tree_node<__value_type<string, T>, pair<string, T>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
        >>::new(
            allocator_traits::<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>::allocate::<
                __tree_node<__value_type<string, T>, pair<string, T>>,
            >(na, 1),
            __tree_node_destructor::<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_string_value_type_move_2::<T>(
            <U as Deref<
                __tree_node<__value_type<string, T>, pair<string, T>>,
                *mut __tree_node<__value_type<string, T>, pair<string, T>>,
            >>::deref(&raw const h),
            *na,
            __args,
        );
        (*<U as GetDeleter<
            __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
        >>::get_deleter(&raw mut h))
        .__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_string_pair_move_3(
        this: *mut Self,
        __args: *mut pair<string, T>,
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
        let na = Self::__node_alloc_mut::<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>(this);
        let mut h = <unique_ptr_2<
            __tree_node<__value_type<string, T>, pair<string, T>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
        >>::with_p_move(
            allocator_traits::<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>::allocate::<
                __tree_node<__value_type<string, T>, pair<string, T>>,
            >(na, 1),
            __tree_node_destructor::<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_string_value_type_move_3::<T>(
            <unique_ptr_2<
                __tree_node<__value_type<string, T>, pair<string, T>>,
                __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
            >>::deref(&raw const h),
            *na,
            __args,
        );
        (*<unique_ptr_2<
            __tree_node<__value_type<string, T>, pair<string, T>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
        >>::get_deleter(&raw mut h))
        .__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

#[cfg(feature = "torque_base")]
impl<T: Copy>
    __tree<
        __value_type<SourceId, vector<T, allocator<T>>>,
        __map_value_compare<SourceId, pair<SourceId, vector<T, allocator<T>>>, less<SourceId>>,
        allocator<pair<SourceId, vector<T, allocator<T>>>>,
    >
{
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self) {
        Self::destroy_with_nd_source_id(
            this,
            Self::__root::<
                __tree_node<__value_type<SourceId, vector<T, allocator<T>>>, pair<SourceId, vector<T, allocator<T>>>>,
            >(this),
        );
    }

    #[inline]
    pub unsafe fn destroy_with_nd_source_id(
        this: *mut Self,
        __nd: *mut __tree_node<
            __value_type<SourceId, vector<T, allocator<T>>>,
            pair<SourceId, vector<T, allocator<T>>>,
        >,
    ) {
        __tree_deleter::<
            __value_type<SourceId, vector<T, allocator<T>>>,
            __map_value_compare<SourceId, pair<SourceId, vector<T, allocator<T>>>, less<SourceId>>,
            allocator<pair<SourceId, vector<T, allocator<T>>>>,
            allocator<
                __tree_node<__value_type<SourceId, vector<T, allocator<T>>>, pair<SourceId, vector<T, allocator<T>>>>,
            >,
        >::call_source_id(
            &mut __tree_deleter::<
                __value_type<SourceId, vector<T, allocator<T>>>,
                __map_value_compare<SourceId, pair<SourceId, vector<T, allocator<T>>>, less<SourceId>>,
                allocator<pair<SourceId, vector<T, allocator<T>>>>,
                allocator<
                    __tree_node<
                        __value_type<SourceId, vector<T, allocator<T>>>,
                        pair<SourceId, vector<T, allocator<T>>>,
                    >,
                >,
            >::new(
                &raw mut (*this).__begin_node
                    as *mut allocator<
                        __tree_node<
                            __value_type<SourceId, vector<T, allocator<T>>>,
                            pair<SourceId, vector<T, allocator<T>>>,
                        >,
                    >,
            ),
            __nd,
        );
    }

    pub unsafe fn __move_assign_source_id(this: *mut Self, __t: *mut Self, p2: false_type) {
        Self::destroy_with_nd_source_id(
            this,
            __static_fancy_pointer_cast::<
                __tree_node_base,
                __tree_node<__value_type<SourceId, vector<T, allocator<T>>>, pair<SourceId, vector<T, allocator<T>>>>,
            >((*Self::__end_node_mut(this)).__left),
        );
        (*this).__begin_node = (*__t).__begin_node;
        (*this).__end_node = (*__t).__end_node;
        Self::__move_assign_alloc(this, __t);
        (*this).__size = (*__t).__size;
        __map_value_compare::<SourceId, pair<SourceId, vector<T, allocator<T>>>, less<SourceId>>::assign_move(
            &raw mut (*this).__begin_node
                as *mut __map_value_compare<SourceId, pair<SourceId, vector<T, allocator<T>>>, less<SourceId>>,
            &raw mut (*__t).__begin_node
                as *mut __map_value_compare<SourceId, pair<SourceId, vector<T, allocator<T>>>, less<SourceId>>,
        );
        if (*this).__size == 0 {
            (*this).__begin_node = Self::__end_node_mut(this);
        } else {
            (*(*Self::__end_node_mut(this)).__left).__parent =
                __static_fancy_pointer_cast_2::<__tree_end_node>(Self::__end_node_mut(this));
            (*__t).__begin_node = Self::__end_node_mut(__t);
            (*Self::__end_node_mut(__t)).__left = std::ptr::null_mut::<__tree_node_base>();
            (*__t).__size = 0;
        }
    }
}

impl TreeU16 {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __emplace_unique_2(this: *mut Self, __args: *mut u16) -> PairU16TreeIterator {
        __try_key_extraction_3(
            move |__key: *const u16, __args2: *mut u16| -> PairU16TreeIterator {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<u16>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(UniquePtrU16Allocator, h = Self::__construct_node_2(this, *__args2));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node_2<u16>, __tree_node_base>(
                            UniquePtrU16Allocator::get(&raw const h),
                        ),
                    );
                    r = UniquePtrU16Allocator::release(&raw mut h);
                    inserted = true;
                }
                PairU16TreeIterator::with_u1(__tree_iterator::<u16, *mut __tree_node_2<u16>>::with_p(r), inserted)
            },
            move |__args2: u16| -> PairU16TreeIterator {
                rt::scoped!(UniquePtrU16Allocator, h = Self::__construct_node_2(this, __args2));
                let pair { first: __parent, second: __child } = Self::__find_equal_mut(
                    this,
                    <__tree_node_2<u16>>::__get_value(UniquePtrU16Allocator::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<u16>>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<__tree_node_2<u16>, __tree_node_base>(
                            UniquePtrU16Allocator::get(&raw const h),
                        ),
                    );
                    r = UniquePtrU16Allocator::release(&raw mut h);
                    inserted = true;
                }
                PairU16TreeIterator::with_u1(__tree_iterator::<u16, *mut __tree_node_2<u16>>::with_p(r), inserted)
            },
            __args,
        )
    }
}

#[cfg(feature = "v8")]
impl TreeI32I32ZoneAllocator {
    #[inline]
    pub unsafe fn __emplace_unique<_Args0: Copy, _Args1: Copy>(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *mut i32,
    ) -> PairI32ValueTypeI32
    where
        *mut pair<i32, i32>: ConstructAt<i32, i32, _Args0, _Args1>,
    {
        __try_key_extraction_closure_i32::<*mut i32>(
            move |__key: *const i32, __args2: *mut i32, __args2_2: *mut i32| -> PairI32ValueTypeI32 {
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<i32, LazySynthThreeWayComparatorI32I32Void>(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32I32ValueType>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<ZoneAllocator<TreeNodeI32I32ValueType>>>, h = Self::__construct_node::<i32, i32, _Args0, _Args1>(this, __args2, __args2_2));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeI32I32ValueType, __tree_node_base>(<unique_ptr_2<
                            TreeNodeI32I32ValueType,
                            __tree_node_destructor<ZoneAllocator<TreeNodeI32I32ValueType>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<
                        TreeNodeI32I32ValueType,
                        __tree_node_destructor<ZoneAllocator<TreeNodeI32I32ValueType>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                PairI32ValueTypeI32::with_u1(
                    __tree_iterator::<__value_type<i32, i32>, *mut TreeNodeI32I32ValueType>::with_p(r),
                    inserted,
                )
            },
            move |__args2: *mut i32, __args2_2: *mut i32| -> PairI32ValueTypeI32 {
                rt::scoped!(unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<ZoneAllocator<TreeNodeI32I32ValueType>>>, h = Self::__construct_node::<i32, i32, _Args0, _Args1>(this, __args2, __args2_2));
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<pair<i32, i32>, LazySynthThreeWayComparatorI32I32Pair>(
                        this,
                        TreeNodeI32I32ValueType::__get_value(<unique_ptr_2<
                            TreeNodeI32I32ValueType,
                            __tree_node_destructor<ZoneAllocator<TreeNodeI32I32ValueType>>,
                        >>::arrow(&raw const h)),
                    );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32I32ValueType>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeI32I32ValueType, __tree_node_base>(<unique_ptr_2<
                            TreeNodeI32I32ValueType,
                            __tree_node_destructor<ZoneAllocator<TreeNodeI32I32ValueType>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<
                        TreeNodeI32I32ValueType,
                        __tree_node_destructor<ZoneAllocator<TreeNodeI32I32ValueType>>,
                    >>::release(&raw mut h);
                    inserted = true;
                }
                PairI32ValueTypeI32::with_u1(
                    __tree_iterator::<__value_type<i32, i32>, *mut TreeNodeI32I32ValueType>::with_p(r),
                    inserted,
                )
            },
            __args,
            __args_2,
        )
    }
}

impl TreeSyncPointState {
    #[inline]
    pub unsafe fn __emplace_unique_string_move(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1_2<*mut string>,
        __args_3: *mut tuple_0,
    ) -> PairStringValueTypeSyncPointState {
        __try_key_extraction_closure_string(
            move |__key: *const string,
                  __args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1_2<*mut string>,
                  __args2_3: *mut tuple_0|
                  -> PairStringValueTypeSyncPointState {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut::<
                    string,
                    LazySynthThreeWayComparatorI8CharTraitsSyncPointState,
                >(this, __key);
                let mut r = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<ValueTypeSyncPointState, PairStringBasicStringSyncPointState>,
                >(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        UniquePtrStringValueTypeSyncPointState,
                        h = Self::__construct_node_tuple_tuple_2::<
                            tuple_1_2<*mut string>,
                            UniquePtrStringValueTypeSyncPointState,
                            *mut string,
                        >(this, __args2, __args2_2, __args2_3)
                    );
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<
                            __tree_node<ValueTypeSyncPointState, PairStringBasicStringSyncPointState>,
                            __tree_node_base,
                        >(UniquePtrStringValueTypeSyncPointState::get(&raw const h)),
                    );
                    r = UniquePtrStringValueTypeSyncPointState::release(&raw mut h);
                    inserted = true;
                }
                PairStringValueTypeSyncPointState::with_u1(
                    __tree_iterator::<
                        ValueTypeSyncPointState,
                        *mut __tree_node<ValueTypeSyncPointState, PairStringBasicStringSyncPointState>,
                    >::with_p(r),
                    inserted,
                )
            },
            move |__args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1_2<*mut string>,
                  __args2_3: *mut tuple_0|
                  -> PairStringValueTypeSyncPointState {
                rt::scoped!(
                    UniquePtrStringValueTypeSyncPointState,
                    h = Self::__construct_node_tuple_tuple_2::<
                        tuple_1_2<*mut string>,
                        UniquePtrStringValueTypeSyncPointState,
                        *mut string,
                    >(this, __args2, __args2_2, __args2_3)
                );
                let pair { first: __parent, second: __child } = Self::__find_equal_mut::<
                    PairStringBasicStringSyncPointState,
                    LazySynthThreeWayComparatorSyncPointState,
                >(
                    this,
                    __tree_node::<ValueTypeSyncPointState, PairStringBasicStringSyncPointState>::__get_value(
                        UniquePtrStringValueTypeSyncPointState::arrow(&raw const h),
                    ),
                );
                let mut r = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<ValueTypeSyncPointState, PairStringBasicStringSyncPointState>,
                >(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<
                            __tree_node<ValueTypeSyncPointState, PairStringBasicStringSyncPointState>,
                            __tree_node_base,
                        >(UniquePtrStringValueTypeSyncPointState::get(&raw const h)),
                    );
                    r = UniquePtrStringValueTypeSyncPointState::release(&raw mut h);
                    inserted = true;
                }
                PairStringValueTypeSyncPointState::with_u1(
                    __tree_iterator::<
                        ValueTypeSyncPointState,
                        *mut __tree_node<ValueTypeSyncPointState, PairStringBasicStringSyncPointState>,
                    >::with_p(r),
                    inserted,
                )
            },
            __args,
            __args_2,
            __args_3,
        )
    }
}

#[cfg(feature = "v8")]
impl TreeJitPage {
    #[inline]
    pub unsafe fn __emplace_unique<_Args0: Copy>(
        this: *mut Self,
        __args: *mut usize,
        __args_2: *mut *mut JitPage,
    ) -> PairUsizeValueTypeJitPage {
        __try_key_extraction_closure_jit_page(
            move |__key: *const usize,
                  __args2: *mut usize,
                  __args2_2: *mut *mut JitPage|
                  -> PairUsizeValueTypeJitPage {
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut_5::<usize, LazySynthThreeWayComparatorJitPageVoid>(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeJitPage>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeJitPage, __tree_node_destructor<StlAllocator<TreeNodeJitPage>>>, h = Self::__construct_node_3::<*mut JitPage, StlAllocator<TreeNodeJitPage>, _Args0, *mut *mut JitPage>(this, __args2, __args2_2));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeJitPage, __tree_node_base>(<unique_ptr_2<
                            TreeNodeJitPage,
                            __tree_node_destructor<StlAllocator<TreeNodeJitPage>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeJitPage, __tree_node_destructor<StlAllocator<TreeNodeJitPage>>>>::release(
                        &raw mut h,
                    );
                    inserted = true;
                }
                PairUsizeValueTypeJitPage::with_u1(
                    __tree_iterator::<__value_type<usize, *mut JitPage>, *mut TreeNodeJitPage>::with_p(r),
                    inserted,
                )
            },
            move |__args2: *mut usize, __args2_2: *mut *mut JitPage| -> PairUsizeValueTypeJitPage {
                rt::scoped!(unique_ptr_2<TreeNodeJitPage, __tree_node_destructor<StlAllocator<TreeNodeJitPage>>>, h = Self::__construct_node_3::<*mut JitPage, StlAllocator<TreeNodeJitPage>, _Args0, *mut *mut JitPage>(this, __args2, __args2_2));
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_5::<
                    pair<usize, *mut JitPage>,
                    LazySynthThreeWayComparatorJitPageUsizeConst,
                >(
                    this,
                    TreeNodeJitPage::__get_value(<unique_ptr_2<
                        TreeNodeJitPage,
                        __tree_node_destructor<StlAllocator<TreeNodeJitPage>>,
                    >>::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeJitPage>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeJitPage, __tree_node_base>(<unique_ptr_2<
                            TreeNodeJitPage,
                            __tree_node_destructor<StlAllocator<TreeNodeJitPage>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeJitPage, __tree_node_destructor<StlAllocator<TreeNodeJitPage>>>>::release(
                        &raw mut h,
                    );
                    inserted = true;
                }
                PairUsizeValueTypeJitPage::with_u1(
                    __tree_iterator::<__value_type<usize, *mut JitPage>, *mut TreeNodeJitPage>::with_p(r),
                    inserted,
                )
            },
            __args,
            __args_2,
        )
    }
}

#[cfg(feature = "v8")]
impl TreeTree {
    #[inline]
    pub unsafe fn __emplace_unique<T: Copy>(
        this: *mut Self,
        __args: *mut Vector<u32>,
        __args_2: *mut *mut Tree,
    ) -> pair<TreeIteratorTree, bool> {
        __try_key_extraction_closure_u32(
            move |__key: *const ConstVector<u32>,
                  __args2: *mut Vector<u32>,
                  __args2_2: *mut *mut Tree|
                  -> pair<TreeIteratorTree, bool> {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_2::<
                    ConstVector<u32>,
                    LazySynthThreeWayComparatorU32Vector,
                    CharacterClassStringLess,
                    ConstVector<u32>,
                >(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeTree>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeTree, __tree_node_destructor<ZoneAllocator<TreeNodeTree>>>, h = Self::__construct_node::<Vector<u32>, *mut Tree, Vector<u32>, *mut T>(this, __args2, __args2_2));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeTree, __tree_node_base>(<unique_ptr_2<
                            TreeNodeTree,
                            __tree_node_destructor<ZoneAllocator<TreeNodeTree>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeTree, __tree_node_destructor<ZoneAllocator<TreeNodeTree>>>>::release(
                        &raw mut h,
                    );
                    inserted = true;
                }
                pair::<TreeIteratorTree, bool>::with_u1(TreeIteratorTree::with_p(r), inserted)
            },
            move |__args2: *mut Vector<u32>, __args2_2: *mut *mut Tree| -> pair<TreeIteratorTree, bool> {
                rt::scoped!(unique_ptr_2<TreeNodeTree, __tree_node_destructor<ZoneAllocator<TreeNodeTree>>>, h = Self::__construct_node::<Vector<u32>, *mut Tree, Vector<u32>, *mut T>(this, __args2, __args2_2));
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_2::<
                    pair<ConstVector<u32>, *mut Tree>,
                    LazySynthThreeWayComparatorTree,
                    CharacterClassStringLess,
                    ConstVector<u32>,
                >(
                    this,
                    TreeNodeTree::__get_value(<unique_ptr_2<
                        TreeNodeTree,
                        __tree_node_destructor<ZoneAllocator<TreeNodeTree>>,
                    >>::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeTree>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeTree, __tree_node_base>(<unique_ptr_2<
                            TreeNodeTree,
                            __tree_node_destructor<ZoneAllocator<TreeNodeTree>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeTree, __tree_node_destructor<ZoneAllocator<TreeNodeTree>>>>::release(
                        &raw mut h,
                    );
                    inserted = true;
                }
                pair::<TreeIteratorTree, bool>::with_u1(TreeIteratorTree::with_p(r), inserted)
            },
            __args,
            __args_2,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, const N: i32>
    __tree_2<
        __value_type<*mut Capture, *mut ZoneList<i32>>,
        __map_value_compare<*mut Capture, pair<*mut Capture, *mut ZoneList<i32>>, CaptureNameLess<T, N>>,
        ZoneAllocator<pair<*mut Capture, *mut ZoneList<i32>>>,
        ZoneAllocator<TreeNodeI32ZoneList>,
    >
{
    #[inline]
    pub unsafe fn __emplace_unique(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const *mut Capture>,
        __args_3: *mut tuple_1_2<*mut *mut ZoneList<i32>>,
    ) -> pair<TreeIteratorI32ZoneList, bool> {
        __try_key_extraction_closure_capture(
            move |__key: *const *mut Capture,
                  __args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1<*const *mut Capture>,
                  __args2_3: *mut tuple_1_2<*mut *mut ZoneList<i32>>|
                  -> pair<TreeIteratorI32ZoneList, bool> {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_2::<
                    *mut Capture,
                    LazySynthThreeWayComparatorMapValueCompare<
                        __map_value_compare<
                            *mut Capture,
                            pair<*mut Capture, *mut ZoneList<i32>>,
                            CaptureNameLess<T, N>,
                        >,
                        *mut Capture,
                        pair<*mut Capture, *mut ZoneList<i32>>,
                        __lazy_synth_three_way_comparator_2<CaptureNameLess<T, N>, *mut Capture>,
                    >,
                    CaptureNameLess<T, N>,
                    *mut Capture,
                >(this, __key);
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32ZoneList>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeI32ZoneList, __tree_node_destructor<ZoneAllocator<TreeNodeI32ZoneList>>>, h = Self::__construct_node_capture(this, __args2, __args2_2, __args2_3));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeI32ZoneList, __tree_node_base>(<unique_ptr_2<
                            TreeNodeI32ZoneList,
                            __tree_node_destructor<ZoneAllocator<TreeNodeI32ZoneList>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeI32ZoneList, __tree_node_destructor<ZoneAllocator<TreeNodeI32ZoneList>>>>::release(&raw mut h);
                    inserted = true;
                }
                pair::<TreeIteratorI32ZoneList, bool>::with_u1(TreeIteratorI32ZoneList::with_p(r), inserted)
            },
            move |__args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1<*const *mut Capture>,
                  __args2_3: *mut tuple_1_2<*mut *mut ZoneList<i32>>|
                  -> pair<TreeIteratorI32ZoneList, bool> {
                rt::scoped!(unique_ptr_2<TreeNodeI32ZoneList, __tree_node_destructor<ZoneAllocator<TreeNodeI32ZoneList>>>, h = Self::__construct_node_capture(this, __args2, __args2_2, __args2_3));
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_2::<
                    pair<*mut Capture, *mut ZoneList<i32>>,
                    LazySynthThreeWayComparatorMapValueComparePair<
                        __map_value_compare<
                            *mut Capture,
                            pair<*mut Capture, *mut ZoneList<i32>>,
                            CaptureNameLess<T, N>,
                        >,
                        pair<*mut Capture, *mut ZoneList<i32>>,
                        __lazy_synth_three_way_comparator_2<CaptureNameLess<T, N>, *mut Capture>,
                    >,
                    CaptureNameLess<T, N>,
                    *mut Capture,
                >(
                    this,
                    TreeNodeI32ZoneList::__get_value(<unique_ptr_2<
                        TreeNodeI32ZoneList,
                        __tree_node_destructor<ZoneAllocator<TreeNodeI32ZoneList>>,
                    >>::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32ZoneList>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<TreeNodeI32ZoneList, __tree_node_base>(<unique_ptr_2<
                            TreeNodeI32ZoneList,
                            __tree_node_destructor<ZoneAllocator<TreeNodeI32ZoneList>>,
                        >>::get(
                            &raw const h
                        )),
                    );
                    r = <unique_ptr_2<TreeNodeI32ZoneList, __tree_node_destructor<ZoneAllocator<TreeNodeI32ZoneList>>>>::release(&raw mut h);
                    inserted = true;
                }
                pair::<TreeIteratorI32ZoneList, bool>::with_u1(TreeIteratorI32ZoneList::with_p(r), inserted)
            },
            __args,
            __args_2,
            __args_3,
        )
    }

    pub unsafe fn __construct_node_capture(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const *mut Capture>,
        __args_3: *mut tuple_1_2<*mut *mut ZoneList<i32>>,
    ) -> unique_ptr_2<TreeNodeI32ZoneList, __tree_node_destructor<ZoneAllocator<TreeNodeI32ZoneList>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<TreeNodeI32ZoneList, __tree_node_destructor<ZoneAllocator<TreeNodeI32ZoneList>>>>::with_p_move(allocator_traits::<ZoneAllocator<TreeNodeI32ZoneList>>::allocate::<TreeNodeI32ZoneList>(na, 1), __tree_node_destructor::<ZoneAllocator<TreeNodeI32ZoneList>>::new(na, false));
        let _h = rt::guard(&raw mut h);
        __construct_at_piecewise_construct_t_capture(
            <unique_ptr_2<TreeNodeI32ZoneList, __tree_node_destructor<ZoneAllocator<TreeNodeI32ZoneList>>>>::deref(
                &raw const h,
            ),
            na,
            *__args,
            *__args_2,
            *__args_3,
        );
        (*<unique_ptr_2<TreeNodeI32ZoneList, __tree_node_destructor<ZoneAllocator<TreeNodeI32ZoneList>>>>::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

#[cfg(feature = "torque_base")]
impl<T: Copy>
    __tree<
        __value_type<SourceId, T>,
        __map_value_compare<SourceId, pair<SourceId, T>, less<SourceId>>,
        allocator<pair<SourceId, T>>,
    >
{
    #[inline]
    pub unsafe fn __emplace_unique_source_id_tuple(
        this: *mut Self,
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
        T: Construct,
    {
        __try_key_extraction_source_id::<T>(
            TreeEmplaceUniqueClosure_3::<
                __value_type<SourceId, T>,
                __map_value_compare<SourceId, pair<SourceId, T>, less<SourceId>>,
                allocator<pair<SourceId, T>>,
                tuple_1<*const SourceId>,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
            TreeEmplaceUniqueClosure_4::<
                __value_type<SourceId, T>,
                __map_value_compare<SourceId, pair<SourceId, T>, less<SourceId>>,
                allocator<pair<SourceId, T>>,
                tuple_1<*const SourceId>,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
            __args_2,
            __args_3,
        )
    }

    pub unsafe fn __construct_node_source_id(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const SourceId>,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<
        __tree_node<__value_type<SourceId, T>, pair<SourceId, T>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<SourceId, T>, pair<SourceId, T>>>>,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<SourceId, T>, pair<SourceId, T>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<SourceId, T>, pair<SourceId, T>>>>,
        >: rt::Destroy,
        T: Construct,
    {
        let na: *mut allocator<__tree_node<__value_type<SourceId, T>, pair<SourceId, T>>> =
            Self::__node_alloc_mut::<allocator<__tree_node<__value_type<SourceId, T>, pair<SourceId, T>>>>(this);
        let mut h: unique_ptr_2<__tree_node<__value_type<SourceId, T>, pair<SourceId, T>>, __tree_node_destructor<allocator<__tree_node<__value_type<SourceId, T>, pair<SourceId, T>>>>> = <unique_ptr_2<__tree_node<__value_type<SourceId, T>, pair<SourceId, T>>, __tree_node_destructor<allocator<__tree_node<__value_type<SourceId, T>, pair<SourceId, T>>>>>>::with_p_move(allocator_traits::<allocator<__tree_node<__value_type<SourceId, T>, pair<SourceId, T>>>>::allocate_allocator(na, 1), __tree_node_destructor::<allocator<__tree_node<__value_type<SourceId, T>, pair<SourceId, T>>>>::new(na, false));
        let _h = rt::guard(&raw mut h);
        __construct_at_source_id::<T>(
            <unique_ptr_2<
                __tree_node<__value_type<SourceId, T>, pair<SourceId, T>>,
                __tree_node_destructor<allocator<__tree_node<__value_type<SourceId, T>, pair<SourceId, T>>>>,
            >>::deref(&raw const h),
            *na,
            *__args,
            *__args_2,
            *__args_3,
        );
        (*<unique_ptr_2<
            __tree_node<__value_type<SourceId, T>, pair<SourceId, T>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<SourceId, T>, pair<SourceId, T>>>>,
        >>::get_deleter(&raw mut h))
        .__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl<_Compare: Copy> __tree<*mut RegionAllocatorRegion, _Compare, allocator<*mut RegionAllocatorRegion>> {
    #[inline]
    pub unsafe fn __emplace_unique_region_allocator_region(
        this: *mut Self,
        __args: *const *mut RegionAllocatorRegion,
    ) -> PairRegionAllocatorRegionTreeIterator
    where
        __lazy_compare_result<_Compare, *mut RegionAllocatorRegion>: Less + Greater,
    {
        __try_key_extraction_region_allocator_region(
            move |__key: *const *mut RegionAllocatorRegion,
                  __args2: *const *mut RegionAllocatorRegion|
                  -> PairRegionAllocatorRegionTreeIterator {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_7::<
                    *mut RegionAllocatorRegion,
                    __lazy_synth_three_way_comparator_2<_Compare, *mut RegionAllocatorRegion>,
                    _Compare,
                    *mut RegionAllocatorRegion,
                >(this, __key);
                let mut r = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>,
                >(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        UniquePtrRegionAllocatorRegion,
                        h = Self::__construct_node::<
                            __tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>,
                            *const *mut RegionAllocatorRegion,
                        >(this, *__args2)
                    );
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<
                            __tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>,
                            __tree_node_base,
                        >(UniquePtrRegionAllocatorRegion::get(&raw const h)),
                    );
                    r = UniquePtrRegionAllocatorRegion::release(&raw mut h);
                    inserted = true;
                }
                PairRegionAllocatorRegionTreeIterator::with_u1(
                    __tree_iterator::<
                        *mut RegionAllocatorRegion,
                        *mut __tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>,
                    >::with_p(r),
                    inserted,
                )
            },
            move |__args2: *mut RegionAllocatorRegion| -> PairRegionAllocatorRegionTreeIterator {
                rt::scoped!(
                    UniquePtrRegionAllocatorRegion,
                    h = Self::__construct_node::<
                        __tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>,
                        *const *mut RegionAllocatorRegion,
                    >(this, __args2)
                );
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_7::<
                    *mut RegionAllocatorRegion,
                    __lazy_synth_three_way_comparator_2<_Compare, *mut RegionAllocatorRegion>,
                    _Compare,
                    *mut RegionAllocatorRegion,
                >(
                    this,
                    __tree_node::<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>::__get_value(
                        UniquePtrRegionAllocatorRegion::arrow(&raw const h),
                    ),
                );
                let mut r = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>,
                >(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<
                            __tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>,
                            __tree_node_base,
                        >(UniquePtrRegionAllocatorRegion::get(&raw const h)),
                    );
                    r = UniquePtrRegionAllocatorRegion::release(&raw mut h);
                    inserted = true;
                }
                PairRegionAllocatorRegionTreeIterator::with_u1(
                    __tree_iterator::<
                        *mut RegionAllocatorRegion,
                        *mut __tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>,
                    >::with_p(r),
                    inserted,
                )
            },
            __args,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TreeEmplaceUniqueClosure<_Tp, _Compare, _Allocator, _Args0> {
    pub this_: *mut __tree<_Tp, _Compare, _Allocator>,
    pub _of: std::marker::PhantomData<(_Tp, _Compare, _Allocator, _Args0)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TreeEmplaceUniqueClosure_3<_Tp, _Compare, _Allocator, _Args1> {
    pub this_: *mut __tree<_Tp, _Compare, _Allocator>,
    pub _of: std::marker::PhantomData<(_Tp, _Compare, _Allocator, _Args1)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TreeEmplaceUniqueClosureStringPair<_Tp, _Compare, _Allocator, _Args0, _Args1> {
    pub this_: *mut __tree<_Tp, _Compare, _Allocator>,
    pub _of: std::marker::PhantomData<(_Tp, _Compare, _Allocator, _Args0, _Args1)>,
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, U: Copy>
    TreeEmplaceUniqueClosure_3<
        __value_type<T, U>,
        __map_value_compare<T, pair<T, U>, less<T>>,
        allocator<pair<T, U>>,
        tuple_1<*const T>,
    >
{
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn call_2(
        this: *const Self,
        __key: *const T,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut tuple_1<*const T>,
        __args2_3: *mut tuple_0,
    ) -> pair<__tree_iterator<__value_type<T, U>, *mut __tree_node<__value_type<T, U>, pair<T, U>>>, bool>
    where
        unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __lazy_compare_result<LessVoid, T>: Less_3 + Greater_3,
        __tree_node<__value_type<T, U>, pair<T, U>>:
            ConstructWithNaFn<T, allocator<__tree_node<__value_type<T, U>, pair<T, U>>>, tuple_1<*const T>>,
    {
        let pair { first: __parent, second: __child } = __tree::<
            __value_type<T, U>,
            __map_value_compare<T, pair<T, U>, less<T>>,
            allocator<pair<T, U>>,
        >::__find_equal_mut_8::<
            T,
            __map_value_compare<T, pair<T, U>, LessVoid>,
            LazySynthThreeWayComparatorMapValueCompare<
                __map_value_compare<T, pair<T, U>, LessVoid>,
                T,
                pair<T, U>,
                __lazy_synth_three_way_comparator_2<LessVoid, T>,
            >,
        >((*this).this_, __key);
        let mut r: *mut __tree_node<__value_type<T, U>, pair<T, U>> =
            __static_fancy_pointer_cast::<__tree_node_base, __tree_node<__value_type<T, U>, pair<T, U>>>(*__child);
        let mut inserted = false;
        if (*__child).is_null() {
            rt::scoped!(unique_ptr_2<__tree_node<__value_type<T, U>, pair<T, U>>, __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>>, h = __tree::<__value_type<T, U>, __map_value_compare<T, pair<T, U>, less<T>>, allocator<pair<T, U>>>::__construct_node_tuple_tuple_5((*this).this_, __args2, __args2_2, __args2_3));
            __tree::<__value_type<T, U>, __map_value_compare<T, pair<T, U>, less<T>>, allocator<pair<T, U>>>::__insert_node_at((*this).this_, __parent, __child, __static_fancy_pointer_cast::<__tree_node<__value_type<T, U>, pair<T, U>>, __tree_node_base>(<unique_ptr_2<__tree_node<__value_type<T, U>, pair<T, U>>, __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>>>::get(&raw const h)));
            r = <unique_ptr_2<
                __tree_node<__value_type<T, U>, pair<T, U>>,
                __tree_node_destructor<allocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
            >>::release(&raw mut h);
            inserted = true;
        }
        pair::with_u1(
            __tree_iterator::<__value_type<T, U>, *mut __tree_node<__value_type<T, U>, pair<T, U>>>::with_p(r),
            inserted,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, _Args0: Copy, _Args1: Copy>
    TreeEmplaceUniqueClosureStringPair<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, less<string>>,
        allocator<pair<string, T>>,
        _Args0,
        _Args1,
    >
{
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn call<U: Copy, V: Copy>(
        this: *const Self,
        __key: *const string,
        __args2: _Args0,
        __args2_2: U,
    ) -> pair<__tree_iterator<__value_type<string, T>, *mut __tree_node<__value_type<string, T>, pair<string, T>>>, bool>
    where
        V: rt::Destroy
            + NewWithP<
                __tree_node<__value_type<string, T>, pair<string, T>>,
                __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
            > + Deref<
                __tree_node<__value_type<string, T>, pair<string, T>>,
                *mut __tree_node<__value_type<string, T>, pair<string, T>>,
            > + GetDeleter<__tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>>
            + Get<__tree_node<__value_type<string, T>, pair<string, T>>>
            + Release<__tree_node<__value_type<string, T>, pair<string, T>>>,
        __tree_node<__value_type<string, T>, pair<string, T>>:
            ConstructWithNaString<_Args0, U, allocator<__tree_node<__value_type<string, T>, pair<string, T>>>, _Args1>,
    {
        let pair { first: __parent, second: __child } = __tree::<
            __value_type<string, T>,
            __map_value_compare<string, pair<string, T>, less<string>>,
            allocator<pair<string, T>>,
        >::__find_equal_mut_string((*this).this_, __key);
        let mut r: *mut __tree_node<__value_type<string, T>, pair<string, T>> = __static_fancy_pointer_cast::<
            __tree_node_base,
            __tree_node<__value_type<string, T>, pair<string, T>>,
        >(*__child);
        let mut inserted = false;
        if (*__child).is_null() {
            rt::scoped!(
                V,
                h = __tree::<
                    __value_type<string, T>,
                    __map_value_compare<string, pair<string, T>, less<string>>,
                    allocator<pair<string, T>>,
                >::__construct_node_4::<_Args0, U, V, _Args1>((*this).this_, __args2, __args2_2)
            );
            __tree::<
                __value_type<string, T>,
                __map_value_compare<string, pair<string, T>, less<string>>,
                allocator<pair<string, T>>,
            >::__insert_node_at(
                (*this).this_,
                __parent,
                __child,
                __static_fancy_pointer_cast::<__tree_node<__value_type<string, T>, pair<string, T>>, __tree_node_base>(
                    <V as Get<__tree_node<__value_type<string, T>, pair<string, T>>>>::get(&raw const h),
                ),
            );
            r = <V as Release<__tree_node<__value_type<string, T>, pair<string, T>>>>::release(&raw mut h);
            inserted = true;
        }
        pair::with_u1(__tree_iterator::<__value_type<string, T>, *mut __tree_node<__value_type<string, T>, pair<string, T>>>::with_p(r), inserted)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy>
    TreeEmplaceUniqueClosure_3<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, less<string>>,
        allocator<pair<string, T>>,
        tuple_1<*const string>,
    >
{
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn call_string(
        this: *const Self,
        __key: *const string,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut tuple_1<*const string>,
        __args2_3: *mut tuple_0,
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
        let pair { first: __parent, second: __child } = __tree::<
            __value_type<string, T>,
            __map_value_compare<string, pair<string, T>, less<string>>,
            allocator<pair<string, T>>,
        >::__find_equal_mut_string((*this).this_, __key);
        let mut r: *mut __tree_node<__value_type<string, T>, pair<string, T>> = __static_fancy_pointer_cast::<
            __tree_node_base,
            __tree_node<__value_type<string, T>, pair<string, T>>,
        >(*__child);
        let mut inserted = false;
        if (*__child).is_null() {
            rt::scoped!(
                unique_ptr_2<
                    __tree_node<__value_type<string, T>, pair<string, T>>,
                    __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
                >,
                h = __tree::<
                    __value_type<string, T>,
                    __map_value_compare<string, pair<string, T>, less<string>>,
                    allocator<pair<string, T>>,
                >::__construct_node_tuple_tuple_5((*this).this_, __args2, __args2_2, __args2_3)
            );
            __tree::<
                __value_type<string, T>,
                __map_value_compare<string, pair<string, T>, less<string>>,
                allocator<pair<string, T>>,
            >::__insert_node_at(
                (*this).this_,
                __parent,
                __child,
                __static_fancy_pointer_cast::<__tree_node<__value_type<string, T>, pair<string, T>>, __tree_node_base>(
                    <unique_ptr_2<
                        __tree_node<__value_type<string, T>, pair<string, T>>,
                        __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
                    >>::get(&raw const h),
                ),
            );
            r = <unique_ptr_2<
                __tree_node<__value_type<string, T>, pair<string, T>>,
                __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
            >>::release(&raw mut h);
            inserted = true;
        }
        pair::with_u1(__tree_iterator::<__value_type<string, T>, *mut __tree_node<__value_type<string, T>, pair<string, T>>>::with_p(r), inserted)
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
    pub unsafe fn call_string<U: Copy>(
        this: *const Self,
        __key: *const string,
        __args2: *mut pair<string, T>,
    ) -> pair<__tree_iterator<__value_type<string, T>, *mut __tree_node<__value_type<string, T>, pair<string, T>>>, bool>
    where
        U: rt::Destroy
            + Get<__tree_node<__value_type<string, T>, pair<string, T>>>
            + Release<__tree_node<__value_type<string, T>, pair<string, T>>>,
        __tree<
            __value_type<string, T>,
            __map_value_compare<string, pair<string, T>, less<string>>,
            allocator<pair<string, T>>,
        >: ConstructNode<*mut pair<string, T>, U, pair<string, T>>,
    {
        let pair { first: __parent, second: __child } = __tree::<
            __value_type<string, T>,
            __map_value_compare<string, pair<string, T>, less<string>>,
            allocator<pair<string, T>>,
        >::__find_equal_mut_string((*this).this_, __key);
        let mut r: *mut __tree_node<__value_type<string, T>, pair<string, T>> = __static_fancy_pointer_cast::<
            __tree_node_base,
            __tree_node<__value_type<string, T>, pair<string, T>>,
        >(*__child);
        let mut inserted = false;
        if (*__child).is_null() {
            rt::scoped!(
                U,
                h = <__tree<
                    __value_type<string, T>,
                    __map_value_compare<string, pair<string, T>, less<string>>,
                    allocator<pair<string, T>>,
                > as ConstructNode<*mut pair<string, T>, U, pair<string, T>>>::__construct_node(
                    (*this).this_, __args2
                )
            );
            __tree::<
                __value_type<string, T>,
                __map_value_compare<string, pair<string, T>, less<string>>,
                allocator<pair<string, T>>,
            >::__insert_node_at(
                (*this).this_,
                __parent,
                __child,
                __static_fancy_pointer_cast::<__tree_node<__value_type<string, T>, pair<string, T>>, __tree_node_base>(
                    <U as Get<__tree_node<__value_type<string, T>, pair<string, T>>>>::get(&raw const h),
                ),
            );
            r = <U as Release<__tree_node<__value_type<string, T>, pair<string, T>>>>::release(&raw mut h);
            inserted = true;
        }
        pair::with_u1(__tree_iterator::<__value_type<string, T>, *mut __tree_node<__value_type<string, T>, pair<string, T>>>::with_p(r), inserted)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, _Args1: Copy>
    TreeEmplaceUniqueClosure_3<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, less<string>>,
        allocator<pair<string, T>>,
        _Args1,
    >
{
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn call<U: Copy, V: Copy>(
        this: *const Self,
        __key: *const string,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut _Args1,
        __args2_3: *mut tuple_0,
    ) -> pair<__tree_iterator<__value_type<string, T>, *mut __tree_node<__value_type<string, T>, pair<string, T>>>, bool>
    where
        U: rt::Destroy
            + NewWithP<
                __tree_node<__value_type<string, T>, pair<string, T>>,
                __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
            > + Deref<
                __tree_node<__value_type<string, T>, pair<string, T>>,
                *mut __tree_node<__value_type<string, T>, pair<string, T>>,
            > + GetDeleter<__tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>>
            + Get<__tree_node<__value_type<string, T>, pair<string, T>>>
            + Release<__tree_node<__value_type<string, T>, pair<string, T>>>,
        string: NewWithZone<V, (), false, (), (), false>,
        *mut _Args1: utility::Get<V>,
        T: v8_maybe::New,
    {
        let pair { first: __parent, second: __child } = __tree::<
            __value_type<string, T>,
            __map_value_compare<string, pair<string, T>, less<string>>,
            allocator<pair<string, T>>,
        >::__find_equal_mut_string((*this).this_, __key);
        let mut r: *mut __tree_node<__value_type<string, T>, pair<string, T>> = __static_fancy_pointer_cast::<
            __tree_node_base,
            __tree_node<__value_type<string, T>, pair<string, T>>,
        >(*__child);
        let mut inserted = false;
        if (*__child).is_null() {
            rt::scoped!(
                U,
                h = __tree::<
                    __value_type<string, T>,
                    __map_value_compare<string, pair<string, T>, less<string>>,
                    allocator<pair<string, T>>,
                >::__construct_node_tuple_tuple::<_Args1, U, V>(
                    (*this).this_, __args2, __args2_2, __args2_3
                )
            );
            __tree::<
                __value_type<string, T>,
                __map_value_compare<string, pair<string, T>, less<string>>,
                allocator<pair<string, T>>,
            >::__insert_node_at(
                (*this).this_,
                __parent,
                __child,
                __static_fancy_pointer_cast::<__tree_node<__value_type<string, T>, pair<string, T>>, __tree_node_base>(
                    <U as Get<__tree_node<__value_type<string, T>, pair<string, T>>>>::get(&raw const h),
                ),
            );
            r = <U as Release<__tree_node<__value_type<string, T>, pair<string, T>>>>::release(&raw mut h);
            inserted = true;
        }
        pair::with_u1(__tree_iterator::<__value_type<string, T>, *mut __tree_node<__value_type<string, T>, pair<string, T>>>::with_p(r), inserted)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<_Tp: Copy, _Compare: Copy, _Args0: Copy> TreeEmplaceUniqueClosure<_Tp, _Compare, allocator<_Args0>, _Args0> {
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn call<T: Copy, U: Copy, V: Copy>(
        this: *const Self,
        __key: *const T,
        __args2: *mut _Args0,
    ) -> pair<__tree_iterator<_Tp, *mut __tree_node<_Tp, _Args0>>, bool>
    where
        unique_ptr_2<__tree_node<_Tp, _Args0>, __tree_node_destructor<allocator<__tree_node<_Tp, _Args0>>>>:
            rt::Destroy,
        _Compare: AsTransparent<U, T>,
        V: New<U> + CallTopLevelLiveRange<T, _Args0, LessVoid, T>,
        __lazy_compare_result<LessVoid, T>: Less_3 + Greater_3,
        __tree<_Tp, _Compare, allocator<_Args0>>: ConstructNode<
                *mut _Args0,
                unique_ptr_2<__tree_node<_Tp, _Args0>, __tree_node_destructor<allocator<__tree_node<_Tp, _Args0>>>>,
                _Args0,
            >,
    {
        let pair { first: __parent, second: __child } =
            __tree::<_Tp, _Compare, allocator<_Args0>>::__find_equal_mut_8::<T, U, V>((*this).this_, __key);
        let mut r: *mut __tree_node<_Tp, _Args0> =
            __static_fancy_pointer_cast::<__tree_node_base, __tree_node<_Tp, _Args0>>(*__child);
        let mut inserted = false;
        if (*__child).is_null() {
            rt::scoped!(
                unique_ptr_2<__tree_node<_Tp, _Args0>, __tree_node_destructor<allocator<__tree_node<_Tp, _Args0>>>>,
                h = <__tree<_Tp, _Compare, allocator<_Args0>> as ConstructNode<
                    *mut _Args0,
                    unique_ptr_2<__tree_node<_Tp, _Args0>, __tree_node_destructor<allocator<__tree_node<_Tp, _Args0>>>>,
                    _Args0,
                >>::__construct_node((*this).this_, __args2)
            );
            __tree::<_Tp, _Compare, allocator<_Args0>>::__insert_node_at(
                (*this).this_,
                __parent,
                __child,
                __static_fancy_pointer_cast::<__tree_node<_Tp, _Args0>, __tree_node_base>(<unique_ptr_2<
                    __tree_node<_Tp, _Args0>,
                    __tree_node_destructor<allocator<__tree_node<_Tp, _Args0>>>,
                >>::get(
                    &raw const h
                )),
            );
            r = <unique_ptr_2<__tree_node<_Tp, _Args0>, __tree_node_destructor<allocator<__tree_node<_Tp, _Args0>>>>>::release(&raw mut h);
            inserted = true;
        }
        pair::with_u1(__tree_iterator::<_Tp, *mut __tree_node<_Tp, _Args0>>::with_p(r), inserted)
    }
}

#[cfg(feature = "torque_base")]
impl<T: Copy>
    TreeEmplaceUniqueClosure_3<
        __value_type<SourceId, T>,
        __map_value_compare<SourceId, pair<SourceId, T>, less<SourceId>>,
        allocator<pair<SourceId, T>>,
        tuple_1<*const SourceId>,
    >
{
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const SourceId,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut tuple_1<*const SourceId>,
        __args2_3: *mut tuple_0,
    ) -> pair<
        __tree_iterator<__value_type<SourceId, T>, *mut __tree_node<__value_type<SourceId, T>, pair<SourceId, T>>>,
        bool,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<SourceId, T>, pair<SourceId, T>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<SourceId, T>, pair<SourceId, T>>>>,
        >: rt::Destroy,
        T: Construct,
    {
        let pair { first: __parent, second: __child } = __tree::<
            __value_type<SourceId, T>,
            __map_value_compare<SourceId, pair<SourceId, T>, less<SourceId>>,
            allocator<pair<SourceId, T>>,
        >::__find_equal_mut_8::<
            SourceId,
            __map_value_compare<SourceId, pair<SourceId, T>, LessVoid>,
            LazySynthThreeWayComparatorMapValueCompare<
                __map_value_compare<SourceId, pair<SourceId, T>, LessVoid>,
                SourceId,
                pair<SourceId, T>,
                __lazy_synth_three_way_comparator_2<LessVoid, SourceId>,
            >,
        >((*this).this_, __key);
        let mut r: *mut __tree_node<__value_type<SourceId, T>, pair<SourceId, T>> = __static_fancy_pointer_cast::<
            __tree_node_base,
            __tree_node<__value_type<SourceId, T>, pair<SourceId, T>>,
        >(*__child);
        let mut inserted = false;
        if (*__child).is_null() {
            rt::scoped!(
                unique_ptr_2<
                    __tree_node<__value_type<SourceId, T>, pair<SourceId, T>>,
                    __tree_node_destructor<allocator<__tree_node<__value_type<SourceId, T>, pair<SourceId, T>>>>,
                >,
                h = __tree::<
                    __value_type<SourceId, T>,
                    __map_value_compare<SourceId, pair<SourceId, T>, less<SourceId>>,
                    allocator<pair<SourceId, T>>,
                >::__construct_node_source_id((*this).this_, __args2, __args2_2, __args2_3)
            );
            __tree::<
                __value_type<SourceId, T>,
                __map_value_compare<SourceId, pair<SourceId, T>, less<SourceId>>,
                allocator<pair<SourceId, T>>,
            >::__insert_node_at(
                (*this).this_,
                __parent,
                __child,
                __static_fancy_pointer_cast::<
                    __tree_node<__value_type<SourceId, T>, pair<SourceId, T>>,
                    __tree_node_base,
                >(<unique_ptr_2<
                    __tree_node<__value_type<SourceId, T>, pair<SourceId, T>>,
                    __tree_node_destructor<allocator<__tree_node<__value_type<SourceId, T>, pair<SourceId, T>>>>,
                >>::get(&raw const h)),
            );
            r = <unique_ptr_2<
                __tree_node<__value_type<SourceId, T>, pair<SourceId, T>>,
                __tree_node_destructor<allocator<__tree_node<__value_type<SourceId, T>, pair<SourceId, T>>>>,
            >>::release(&raw mut h);
            inserted = true;
        }
        pair::with_u1(__tree_iterator::<__value_type<SourceId, T>, *mut __tree_node<__value_type<SourceId, T>, pair<SourceId, T>>>::with_p(r), inserted)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<_Args0: Copy> TreeEmplaceUniqueClosure<string, less<string>, allocator<string>, _Args0> {
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn call_2<T: Copy>(this: *const Self, __key: *const string, __args2: T) -> PairStringTreeIterator
    where
        string: NewWithZone<T, (), false, (), (), false>,
    {
        let pair { first: __parent, second: __child } =
            TreeI8CharTraitsString::__find_equal_mut_string_basic_string((*this).this_, __key);
        let mut r: *mut __tree_node<string, string> =
            __static_fancy_pointer_cast::<__tree_node_base, __tree_node<string, string>>(*__child);
        let mut inserted = false;
        if (*__child).is_null() {
            rt::scoped!(
                UniquePtrStringTreeNode,
                h = TreeI8CharTraitsString::__construct_node_3::<T>((*this).this_, __args2)
            );
            TreeI8CharTraitsString::__insert_node_at(
                (*this).this_,
                __parent,
                __child,
                __static_fancy_pointer_cast::<__tree_node<string, string>, __tree_node_base>(
                    UniquePtrStringTreeNode::get(&raw const h),
                ),
            );
            r = UniquePtrStringTreeNode::release(&raw mut h);
            inserted = true;
        }
        PairStringTreeIterator::with_u1(
            __tree_iterator::<string, *mut __tree_node<string, string>>::with_p(r),
            inserted,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TreeEmplaceUniqueClosure_4<_Tp, _Compare, _Allocator, _Args1> {
    pub this_: *mut __tree<_Tp, _Compare, _Allocator>,
    pub _of: std::marker::PhantomData<(_Tp, _Compare, _Allocator, _Args1)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TreeEmplaceUniqueClosure_2<_Tp, _Compare, _Allocator, _Args0> {
    pub this_: *mut __tree<_Tp, _Compare, _Allocator>,
    pub _of: std::marker::PhantomData<(_Tp, _Compare, _Allocator, _Args0)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TreeEmplaceUniqueClosureStringPair_2<_Tp, _Compare, _Allocator, _Args0, _Args1> {
    pub this_: *mut __tree<_Tp, _Compare, _Allocator>,
    pub _of: std::marker::PhantomData<(_Tp, _Compare, _Allocator, _Args0, _Args1)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TreeInsertRangeUniqueClosure<_Tp, _Compare> {
    pub this_: *mut __tree<_Tp, _Compare, allocator<_Tp>>,
    pub __max_node: *mut *mut __tree_node<_Tp, _Tp>,
    pub _of: std::marker::PhantomData<_Compare>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TreeInsertRangeUniqueClosure_2<_Tp, _Compare> {
    pub this_: *mut __tree<_Tp, _Compare, allocator<_Tp>>,
    pub __max_node: *mut *mut __tree_node<_Tp, _Tp>,
    pub _of: std::marker::PhantomData<_Compare>,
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
    #[inline]
    pub unsafe fn find_mut_3(
        this: *mut Self,
        __key: *const _Key,
    ) -> __tree_iterator<__value_type<_Key, T>, *mut __tree_node<__value_type<_Key, T>, pair<_Key, T>>>
    where
        __default_three_way_comparator<_Key>: CallWithLhs<_Key, _Key>,
    {
        let __match = Self::__find_equal_mut_3::<
            _Key,
            LazySynthThreeWayComparatorMapValueCompare<
                __map_value_compare<_Key, pair<_Key, T>, LessVoid>,
                _Key,
                pair<_Key, T>,
                __lazy_synth_three_way_comparator<LessVoid, _Key, _Key>,
            >,
        >(this, __key)
        .second;
        if (*__match).is_null() {
            return Self::end_mut::<__tree_node<__value_type<_Key, T>, pair<_Key, T>>>(this);
        }
        __tree_iterator::with_p(__static_fancy_pointer_cast::<
            __tree_node_base,
            __tree_node<__value_type<_Key, T>, pair<_Key, T>>,
        >(*__match))
    }

    #[inline]
    pub unsafe fn find_mut_4(
        this: *mut Self,
        __key: *const _Key,
    ) -> __tree_iterator<__value_type<_Key, T>, *mut __tree_node<__value_type<_Key, T>, pair<_Key, T>>>
    where
        LazySynthThreeWayComparatorMapValueCompare<
            __map_value_compare<_Key, pair<_Key, T>, LessVoid>,
            _Key,
            pair<_Key, T>,
            __lazy_synth_three_way_comparator<LessVoid, _Key, _Key>,
        >: Call<_Key, _Key, T, ()>,
    {
        let __match = Self::__find_equal_mut_5(this, __key).second;
        if (*__match).is_null() {
            return Self::end_mut::<__tree_node<__value_type<_Key, T>, pair<_Key, T>>>(this);
        }
        __tree_iterator::with_p(__static_fancy_pointer_cast::<
            __tree_node_base,
            __tree_node<__value_type<_Key, T>, pair<_Key, T>>,
        >(*__match))
    }

    #[inline]
    pub unsafe fn __find_equal_2(
        this: *const Self,
        __v: *const _Key,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base>
    where
        LazySynthThreeWayComparatorMapValueCompare<
            __map_value_compare<_Key, pair<_Key, T>, LessVoid>,
            _Key,
            pair<_Key, T>,
            __lazy_synth_three_way_comparator<LessVoid, _Key, _Key>,
        >: Call<_Key, _Key, T, ()>,
    {
        Self::__find_equal_mut_5(this as *mut Self, __v)
    }

    pub unsafe fn __find_equal_mut_5(
        this: *mut Self,
        __v: *const _Key,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base>
    where
        LazySynthThreeWayComparatorMapValueCompare<
            __map_value_compare<_Key, pair<_Key, T>, LessVoid>,
            _Key,
            pair<_Key, T>,
            __lazy_synth_three_way_comparator<LessVoid, _Key, _Key>,
        >: Call<_Key, _Key, T, ()>,
    {
        let mut nd = Self::__root::<__tree_node<__value_type<_Key, T>, pair<_Key, T>>>(this);
        if nd.is_null() {
            let end = Self::__end_node_mut(this);
            return pair::with_u1(end, &raw mut (*end).__left);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent::<_Key, T>(*Self::value_comp_mut(this));
        let comp = LazySynthThreeWayComparatorMapValueCompare::<
            __map_value_compare<_Key, pair<_Key, T>, LessVoid>,
            _Key,
            pair<_Key, T>,
            __lazy_synth_three_way_comparator<LessVoid, _Key, _Key>,
        >::new(&raw const transparent);
        loop {
            let comp_res = <LazySynthThreeWayComparatorMapValueCompare<
                __map_value_compare<_Key, pair<_Key, T>, LessVoid>,
                _Key,
                pair<_Key, T>,
                __lazy_synth_three_way_comparator<LessVoid, _Key, _Key>,
            > as Call<_Key, _Key, T, ()>>::call(
                &raw const comp,
                *__v,
                __tree_node::<__value_type<_Key, T>, pair<_Key, T>>::__get_value(nd),
            );
            if comp_res.__less_2() {
                if (*(nd as *mut __tree_end_node)).__left.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<__tree_node<__value_type<_Key, T>, pair<_Key, T>>, __tree_end_node>(
                            nd,
                        ),
                        &raw mut (*(nd as *mut __tree_end_node)).__left,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_end_node)).__left;
                nd = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<__value_type<_Key, T>, pair<_Key, T>>>(
                    (*(nd as *mut __tree_end_node)).__left,
                );
            } else if comp_res.__greater_2() {
                if (*(nd as *mut __tree_node_base)).__right.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<__tree_node<__value_type<_Key, T>, pair<_Key, T>>, __tree_end_node>(
                            nd,
                        ),
                        &raw mut (*(nd as *mut __tree_node_base)).__right,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_node_base)).__right;
                nd = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<__value_type<_Key, T>, pair<_Key, T>>>(
                    (*(nd as *mut __tree_node_base)).__right,
                );
            } else {
                return pair::with_u1(
                    __static_fancy_pointer_cast::<__tree_node<__value_type<_Key, T>, pair<_Key, T>>, __tree_end_node>(
                        nd,
                    ),
                    node_ptr,
                );
            }
        }
    }

    pub unsafe fn __erase_unique_3(this: *mut Self, __k: *const _Key) -> usize
    where
        LazySynthThreeWayComparatorMapValueCompare<
            __map_value_compare<_Key, pair<_Key, T>, LessVoid>,
            _Key,
            pair<_Key, T>,
            __lazy_synth_three_way_comparator<LessVoid, _Key, _Key>,
        >: Call<_Key, _Key, T, ()>,
    {
        let i = Self::find_mut_4(this, __k);
        if eq::<__value_type<_Key, T>, __tree_node<__value_type<_Key, T>, pair<_Key, T>>>(
            i,
            Self::end_mut::<__tree_node<__value_type<_Key, T>, pair<_Key, T>>>(this),
        ) {
            return 0;
        }
        Self::erase(this, __tree_const_iterator::<__value_type<_Key, T>, *mut __tree_node<__value_type<_Key, T>, pair<_Key, T>>>::from___tree_iterator(i));
        1
    }
}

impl<T: Copy, U: Copy, _Allocator: Copy>
    __tree<__value_type<T, U>, __map_value_compare<T, pair<T, U>, less<T>>, _Allocator>
{
    #[inline]
    pub unsafe fn find_mut_3<_Key: Copy>(
        this: *mut Self,
        __key: *const _Key,
    ) -> __tree_iterator<__value_type<T, U>, *mut __tree_node<__value_type<T, U>, pair<T, U>>>
    where
        LazySynthThreeWayComparatorMapValueCompare<
            __map_value_compare<T, pair<T, U>, LessVoid>,
            _Key,
            pair<T, U>,
            __lazy_synth_three_way_comparator<LessVoid, _Key, T>,
        >: Call<_Key, T, U, ()>,
    {
        let __match = Self::__find_equal_mut_6::<_Key>(this, __key).second;
        if (*__match).is_null() {
            return Self::end_mut::<__tree_node<__value_type<T, U>, pair<T, U>>>(this);
        }
        __tree_iterator::with_p(__static_fancy_pointer_cast::<
            __tree_node_base,
            __tree_node<__value_type<T, U>, pair<T, U>>,
        >(*__match))
    }

    pub unsafe fn swap(this: *mut Self, __t: *mut Self) {
        swap_mut::<*mut __tree_end_node>(&raw mut (*this).__begin_node, &raw mut (*__t).__begin_node);
        swap_mut::<__tree_end_node>(&raw mut (*this).__end_node, &raw mut (*__t).__end_node);
        swap_mut::<usize>(&raw mut (*this).__size, &raw mut (*__t).__size);
        swap::<T, U>(
            &raw mut (*this).__begin_node as *mut __map_value_compare<T, pair<T, U>, less<T>>,
            &raw mut (*__t).__begin_node as *mut __map_value_compare<T, pair<T, U>, less<T>>,
        );
        if (*this).__size == 0 {
            (*this).__begin_node = Self::__end_node_mut(this);
        } else {
            (*(*Self::__end_node_mut(this)).__left).__parent = Self::__end_node_mut(this);
        }
        if (*__t).__size == 0 {
            (*__t).__begin_node = Self::__end_node_mut(__t);
        } else {
            (*(*Self::__end_node_mut(__t)).__left).__parent = Self::__end_node_mut(__t);
        }
    }

    pub unsafe fn __find_equal_mut_6<_Key: Copy>(
        this: *mut Self,
        __v: *const _Key,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base>
    where
        LazySynthThreeWayComparatorMapValueCompare<
            __map_value_compare<T, pair<T, U>, LessVoid>,
            _Key,
            pair<T, U>,
            __lazy_synth_three_way_comparator<LessVoid, _Key, T>,
        >: Call<_Key, T, U, ()>,
    {
        let mut nd = Self::__root::<__tree_node<__value_type<T, U>, pair<T, U>>>(this);
        if nd.is_null() {
            let end = Self::__end_node_mut(this);
            return pair::with_u1(end, &raw mut (*end).__left);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent::<T, U>(*Self::value_comp_mut(this));
        let comp = LazySynthThreeWayComparatorMapValueCompare::<
            __map_value_compare<T, pair<T, U>, LessVoid>,
            _Key,
            pair<T, U>,
            __lazy_synth_three_way_comparator<LessVoid, _Key, T>,
        >::new(&raw const transparent);
        loop {
            let comp_res = <LazySynthThreeWayComparatorMapValueCompare<
                __map_value_compare<T, pair<T, U>, LessVoid>,
                _Key,
                pair<T, U>,
                __lazy_synth_three_way_comparator<LessVoid, _Key, T>,
            > as Call<_Key, T, U, ()>>::call(
                &raw const comp,
                *__v,
                __tree_node::<__value_type<T, U>, pair<T, U>>::__get_value(nd),
            );
            if comp_res.__less_2() {
                if (*(nd as *mut __tree_end_node)).__left.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<__tree_node<__value_type<T, U>, pair<T, U>>, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_end_node)).__left,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_end_node)).__left;
                nd = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<__value_type<T, U>, pair<T, U>>>(
                    (*(nd as *mut __tree_end_node)).__left,
                );
            } else if comp_res.__greater_2() {
                if (*(nd as *mut __tree_node_base)).__right.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<__tree_node<__value_type<T, U>, pair<T, U>>, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_node_base)).__right,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_node_base)).__right;
                nd = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<__value_type<T, U>, pair<T, U>>>(
                    (*(nd as *mut __tree_node_base)).__right,
                );
            } else {
                return pair::with_u1(
                    __static_fancy_pointer_cast::<__tree_node<__value_type<T, U>, pair<T, U>>, __tree_end_node>(nd),
                    node_ptr,
                );
            }
        }
    }

    pub unsafe fn __find_equal_mut<_Key: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        __v: *const _Key,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base>
    where
        V: NewString<T, U, LessVoid> + Call<*const _Key, T, U, W>,
    {
        let mut nd = Self::__root::<__tree_node<__value_type<T, U>, pair<T, U>>>(this);
        if nd.is_null() {
            let end = Self::__end_node_mut(this);
            return pair::with_u1(end, &raw mut (*end).__left);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent::<T, U>(*Self::value_comp_mut(this));
        let comp = <V as NewString<T, U, LessVoid>>::new(&raw const transparent);
        loop {
            let comp_res = <V as Call<*const _Key, T, U, W>>::call(
                &raw const comp,
                __v,
                __tree_node::<__value_type<T, U>, pair<T, U>>::__get_value(nd),
            );
            if comp_res.__less_2() {
                if (*(nd as *mut __tree_end_node)).__left.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<__tree_node<__value_type<T, U>, pair<T, U>>, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_end_node)).__left,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_end_node)).__left;
                nd = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<__value_type<T, U>, pair<T, U>>>(
                    (*(nd as *mut __tree_end_node)).__left,
                );
            } else if comp_res.__greater_2() {
                if (*(nd as *mut __tree_node_base)).__right.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<__tree_node<__value_type<T, U>, pair<T, U>>, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_node_base)).__right,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_node_base)).__right;
                nd = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<__value_type<T, U>, pair<T, U>>>(
                    (*(nd as *mut __tree_node_base)).__right,
                );
            } else {
                return pair::with_u1(
                    __static_fancy_pointer_cast::<__tree_node<__value_type<T, U>, pair<T, U>>, __tree_end_node>(nd),
                    node_ptr,
                );
            }
        }
    }

    pub unsafe fn __find_equal_mut_5<_Key: Copy, V: Copy>(
        this: *mut Self,
        __v: *const _Key,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base>
    where
        V: NewString<T, U, LessVoid> + CallF64<_Key, T, U>,
    {
        let mut nd = Self::__root::<__tree_node<__value_type<T, U>, pair<T, U>>>(this);
        if nd.is_null() {
            let end = Self::__end_node_mut(this);
            return pair::with_u1(end, &raw mut (*end).__left);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent::<T, U>(*Self::value_comp_mut(this));
        let comp = <V as NewString<T, U, LessVoid>>::new(&raw const transparent);
        loop {
            let comp_res = <V as CallF64<_Key, T, U>>::call(
                &raw const comp,
                *__v,
                *__tree_node::<__value_type<T, U>, pair<T, U>>::__get_value(nd),
            );
            if comp_res.__less_2() {
                if (*(nd as *mut __tree_end_node)).__left.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<__tree_node<__value_type<T, U>, pair<T, U>>, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_end_node)).__left,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_end_node)).__left;
                nd = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<__value_type<T, U>, pair<T, U>>>(
                    (*(nd as *mut __tree_end_node)).__left,
                );
            } else if comp_res.__greater_2() {
                if (*(nd as *mut __tree_node_base)).__right.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<__tree_node<__value_type<T, U>, pair<T, U>>, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_node_base)).__right,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_node_base)).__right;
                nd = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<__value_type<T, U>, pair<T, U>>>(
                    (*(nd as *mut __tree_node_base)).__right,
                );
            } else {
                return pair::with_u1(
                    __static_fancy_pointer_cast::<__tree_node<__value_type<T, U>, pair<T, U>>, __tree_end_node>(nd),
                    node_ptr,
                );
            }
        }
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_3<V: Copy, W: Copy, _Args0: Copy, _Args1: Copy>(
        this: *mut Self,
        __args: *mut T,
        __args_2: *mut V,
    ) -> unique_ptr_2<__tree_node<__value_type<T, U>, pair<T, U>>, __tree_node_destructor<W>>
    where
        unique_ptr_2<__tree_node<__value_type<T, U>, pair<T, U>>, __tree_node_destructor<W>>: rt::Destroy,
        W: Allocate<__tree_node<__value_type<T, U>, pair<T, U>>>,
        *mut pair<T, U>: ConstructAt<T, V, _Args0, _Args1>,
    {
        let na = Self::__node_alloc_mut::<W>(this);
        let mut h = <unique_ptr_2<__tree_node<__value_type<T, U>, pair<T, U>>, __tree_node_destructor<W>>>::with_p_move(
            allocator_traits::<W>::allocate::<__tree_node<__value_type<T, U>, pair<T, U>>>(na, 1),
            __tree_node_destructor::<W>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_ref_3::<__tree_node<__value_type<T, U>, pair<T, U>>, W, T, V, W, _Args0, _Args1>(
            <unique_ptr_2<__tree_node<__value_type<T, U>, pair<T, U>>, __tree_node_destructor<W>>>::deref(&raw const h),
            *na,
            *__args,
            *__args_2,
        );
        (*<unique_ptr_2<__tree_node<__value_type<T, U>, pair<T, U>>, __tree_node_destructor<W>>>::get_deleter(
            &raw mut h,
        ))
        .__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_6<V: Copy>(
        this: *mut Self,
        __args: *mut pair<T, U>,
    ) -> unique_ptr_2<__tree_node<__value_type<T, U>, pair<T, U>>, __tree_node_destructor<V>>
    where
        unique_ptr_2<__tree_node<__value_type<T, U>, pair<T, U>>, __tree_node_destructor<V>>: rt::Destroy,
        V: Allocate<__tree_node<__value_type<T, U>, pair<T, U>>>,
    {
        let na = Self::__node_alloc_mut::<V>(this);
        let mut h = <unique_ptr_2<__tree_node<__value_type<T, U>, pair<T, U>>, __tree_node_destructor<V>>>::with_p_move(
            allocator_traits::<V>::allocate::<__tree_node<__value_type<T, U>, pair<T, U>>>(na, 1),
            __tree_node_destructor::<V>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_ref_value_type::<T, U, V, V>(
            <unique_ptr_2<__tree_node<__value_type<T, U>, pair<T, U>>, __tree_node_destructor<V>>>::deref(&raw const h),
            *na,
            __args,
        );
        (*<unique_ptr_2<__tree_node<__value_type<T, U>, pair<T, U>>, __tree_node_destructor<V>>>::get_deleter(
            &raw mut h,
        ))
        .__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl<_Key: Copy, T: Copy>
    __tree<__value_type<_Key, T>, __map_value_compare<_Key, pair<_Key, T>, less<_Key>>, allocator<pair<_Key, T>>>
{
    #[inline]
    pub unsafe fn find_mut_7(
        this: *mut Self,
        __key: *const _Key,
    ) -> __tree_iterator<__value_type<_Key, T>, *mut __tree_node_2<__value_type<_Key, T>, pair<_Key, T>>>
    where
        __default_three_way_comparator<_Key>: CallWithLhs<_Key, _Key>,
    {
        let __match = Self::__find_equal_mut_4::<
            _Key,
            LazySynthThreeWayComparatorMapValueCompare<
                __map_value_compare<_Key, pair<_Key, T>, LessVoid>,
                _Key,
                pair<_Key, T>,
                __lazy_synth_three_way_comparator<LessVoid, _Key, _Key>,
            >,
        >(this, __key)
        .second;
        if (*__match).is_null() {
            return Self::end_mut::<__tree_node_2<__value_type<_Key, T>, pair<_Key, T>>>(this);
        }
        __tree_iterator::with_p(__static_fancy_pointer_cast::<
            __tree_node_base,
            __tree_node_2<__value_type<_Key, T>, pair<_Key, T>>,
        >(*__match))
    }

    #[inline]
    pub unsafe fn find_mut_8(
        this: *mut Self,
        __key: *const _Key,
    ) -> __tree_iterator<__value_type<_Key, T>, *mut __tree_node<__value_type<_Key, T>, pair<_Key, T>>>
    where
        __lazy_compare_result<LessVoid, _Key>: Less_3 + Greater_3,
    {
        let __match = Self::__find_equal_mut_8::<
            _Key,
            __map_value_compare<_Key, pair<_Key, T>, LessVoid>,
            LazySynthThreeWayComparatorMapValueCompare<
                __map_value_compare<_Key, pair<_Key, T>, LessVoid>,
                _Key,
                pair<_Key, T>,
                __lazy_synth_three_way_comparator_2<LessVoid, _Key>,
            >,
        >(this, __key)
        .second;
        if (*__match).is_null() {
            return Self::end_mut::<__tree_node<__value_type<_Key, T>, pair<_Key, T>>>(this);
        }
        __tree_iterator::with_p(__static_fancy_pointer_cast::<
            __tree_node_base,
            __tree_node<__value_type<_Key, T>, pair<_Key, T>>,
        >(*__match))
    }

    #[inline]
    pub unsafe fn __find_equal_3(
        this: *const Self,
        __v: *const _Key,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base>
    where
        __default_three_way_comparator<_Key>: CallWithLhs<_Key, _Key>,
    {
        Self::__find_equal_mut_5::<
            _Key,
            LazySynthThreeWayComparatorMapValueCompare<
                __map_value_compare<_Key, pair<_Key, T>, LessVoid>,
                _Key,
                pair<_Key, T>,
                __lazy_synth_three_way_comparator<LessVoid, _Key, _Key>,
            >,
        >(this as *mut Self, __v)
    }

    #[inline]
    pub unsafe fn __find_equal_4(
        this: *const Self,
        __v: *const _Key,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base>
    where
        __default_three_way_comparator<_Key>: CallWithLhs<_Key, _Key>,
    {
        Self::__find_equal_mut_4::<
            _Key,
            LazySynthThreeWayComparatorMapValueCompare<
                __map_value_compare<_Key, pair<_Key, T>, LessVoid>,
                _Key,
                pair<_Key, T>,
                __lazy_synth_three_way_comparator<LessVoid, _Key, _Key>,
            >,
        >(this as *mut Self, __v)
    }

    pub unsafe fn __count_unique<U: Copy>(this: *const Self, __k: *const _Key) -> usize
    where
        LazySynthThreeWayComparatorMapValueCompare<
            __map_value_compare<_Key, pair<_Key, T>, less<_Key>>,
            _Key,
            pair<_Key, T>,
            __lazy_synth_three_way_comparator<less<_Key>, _Key, _Key>,
        >: Call<*const _Key, _Key, T, U>,
    {
        let mut rt_ = Self::__root::<__tree_node<__value_type<_Key, T>, pair<_Key, T>>>(this);
        let comp = LazySynthThreeWayComparatorMapValueCompare::<
            __map_value_compare<_Key, pair<_Key, T>, less<_Key>>,
            _Key,
            pair<_Key, T>,
            __lazy_synth_three_way_comparator<less<_Key>, _Key, _Key>,
        >::new(Self::value_comp(this));
        while !rt_.is_null() {
            let comp_res = <LazySynthThreeWayComparatorMapValueCompare<
                __map_value_compare<_Key, pair<_Key, T>, less<_Key>>,
                _Key,
                pair<_Key, T>,
                __lazy_synth_three_way_comparator<less<_Key>, _Key, _Key>,
            > as Call<*const _Key, _Key, T, U>>::call(
                &raw const comp,
                __k,
                __tree_node::<__value_type<_Key, T>, pair<_Key, T>>::__get_value(rt_),
            );
            if comp_res.__less_2() {
                rt_ = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<__value_type<_Key, T>, pair<_Key, T>>>(
                    (*(rt_ as *mut __tree_end_node)).__left,
                );
            } else if comp_res.__greater_2() {
                rt_ = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<__value_type<_Key, T>, pair<_Key, T>>>(
                    (*(rt_ as *mut __tree_node_base)).__right,
                );
            } else {
                return 1;
            }
        }
        0
    }
}

impl<_Key: Copy, T: Copy, _Allocator: Copy>
    __tree<__value_type<_Key, T>, __map_value_compare<_Key, pair<_Key, T>, less<_Key>>, _Allocator>
{
    #[inline]
    pub unsafe fn find_mut_4(
        this: *mut Self,
        __key: *const _Key,
    ) -> __tree_iterator<__value_type<_Key, T>, *mut __tree_node<__value_type<_Key, T>, pair<_Key, T>>>
    where
        __default_three_way_comparator<_Key>: CallWithLhs<_Key, _Key>,
    {
        let __match = Self::__find_equal_mut_5::<
            _Key,
            LazySynthThreeWayComparatorMapValueCompare<
                __map_value_compare<_Key, pair<_Key, T>, LessVoid>,
                _Key,
                pair<_Key, T>,
                __lazy_synth_three_way_comparator<LessVoid, _Key, _Key>,
            >,
        >(this, __key)
        .second;
        if (*__match).is_null() {
            return Self::end_mut::<__tree_node<__value_type<_Key, T>, pair<_Key, T>>>(this);
        }
        __tree_iterator::with_p(__static_fancy_pointer_cast::<
            __tree_node_base,
            __tree_node<__value_type<_Key, T>, pair<_Key, T>>,
        >(*__match))
    }

    pub unsafe fn __erase_unique_3<U: Copy>(this: *mut Self, __k: *const _Key) -> usize
    where
        LazySynthThreeWayComparatorMapValueCompare<
            __map_value_compare<_Key, pair<_Key, T>, LessVoid>,
            _Key,
            pair<_Key, T>,
            __lazy_synth_three_way_comparator<LessVoid, _Key, _Key>,
        >: Call<_Key, _Key, T, ()>,
        U: Deallocate<__tree_node<__value_type<_Key, T>, pair<_Key, T>>>,
    {
        let i = Self::find_mut_3::<_Key>(this, __k);
        if eq::<__value_type<_Key, T>, __tree_node<__value_type<_Key, T>, pair<_Key, T>>>(
            i,
            Self::end_mut::<__tree_node<__value_type<_Key, T>, pair<_Key, T>>>(this),
        ) {
            return 0;
        }
        Self::erase::<__tree_node<__value_type<_Key, T>, pair<_Key, T>>, U>(this, __tree_const_iterator::<__value_type<_Key, T>, *mut __tree_node<__value_type<_Key, T>, pair<_Key, T>>>::from___tree_iterator(i));
        1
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
    pub unsafe fn __lower_upper_bound_unique_impl_no_lower_bound(
        this: *const Self,
        __v: *const _Key,
    ) -> *mut __tree_end_node
    where
        __default_three_way_comparator<_Key>: CallWithLhs<_Key, _Key>,
    {
        let mut rt_ = Self::__root::<__tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>(this);
        let mut result = Self::__end_node(this);
        let comp = LazySynthThreeWayComparatorMapValueCompare::<
            __map_value_compare<_Key, pair<_Key, _Key>, less<_Key>>,
            _Key,
            pair<_Key, _Key>,
            __lazy_synth_three_way_comparator<less<_Key>, _Key, _Key>,
        >::new(Self::value_comp(this));
        while !rt_.is_null() {
            let comp_res = LazySynthThreeWayComparatorMapValueCompare::<
                __map_value_compare<_Key, pair<_Key, _Key>, less<_Key>>,
                _Key,
                pair<_Key, _Key>,
                __lazy_synth_three_way_comparator<less<_Key>, _Key, _Key>,
            >::call(
                &raw const comp,
                *__v,
                *__tree_node_2::<__value_type<_Key, _Key>, pair<_Key, _Key>>::__get_value(rt_),
            );
            if comp_res.__less_2() {
                result = __static_fancy_pointer_cast::<
                    __tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>,
                    __tree_end_node,
                >(rt_);
                rt_ = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>,
                >((*(rt_ as *mut __tree_end_node)).__left);
            } else if comp_res.__greater_2() {
                rt_ = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>,
                >((*rt_).__right);
            } else {
                return if !(*rt_).__right.is_null() {
                    __static_fancy_pointer_cast::<__tree_node_base, __tree_end_node>(__tree_min((*rt_).__right))
                } else {
                    result
                };
            }
        }
        result
    }

    #[inline]
    pub unsafe fn __upper_bound_unique_mut(
        this: *mut Self,
        __v: *const _Key,
    ) -> __tree_iterator<__value_type<_Key, _Key>, *mut __tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>
    where
        __default_three_way_comparator<_Key>: CallWithLhs<_Key, _Key>,
    {
        __tree_iterator::<__value_type<_Key, _Key>, *mut __tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>>::with_p_void(Self::__lower_upper_bound_unique_impl_no_lower_bound(this, __v))
    }
}

impl<T: Copy, _Allocator: Copy>
    __tree<__value_type<usize, T>, __map_value_compare<usize, pair<usize, T>, less<usize>>, _Allocator>
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __lower_upper_bound_unique_impl_usize_2(
        this: *const Self,
        __v: *const usize,
    ) -> *mut __tree_end_node {
        let mut rt_ = Self::__root::<__tree_node<__value_type<usize, T>, pair<usize, T>>>(this);
        let mut result = Self::__end_node(this);
        let comp = LazySynthThreeWayComparatorMapValueCompare::<
            __map_value_compare<usize, pair<usize, T>, less<usize>>,
            usize,
            pair<usize, T>,
            __lazy_synth_three_way_comparator<less<usize>, usize, usize>,
        >::new(Self::value_comp(this));
        while !rt_.is_null() {
            let comp_res = LazySynthThreeWayComparatorMapValueCompare::<
                __map_value_compare<usize, pair<usize, T>, less<usize>>,
                usize,
                pair<usize, T>,
                __lazy_synth_three_way_comparator<less<usize>, usize, usize>,
            >::call_2(
                &raw const comp,
                *__v,
                __tree_node::<__value_type<usize, T>, pair<usize, T>>::__get_value(rt_),
            );
            if comp_res.__less_2() {
                result = __static_fancy_pointer_cast::<
                    __tree_node<__value_type<usize, T>, pair<usize, T>>,
                    __tree_end_node,
                >(rt_);
                rt_ = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<__value_type<usize, T>, pair<usize, T>>,
                >((*(rt_ as *mut __tree_end_node)).__left);
            } else if comp_res.__greater_2() {
                rt_ = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<__value_type<usize, T>, pair<usize, T>>,
                >((*(rt_ as *mut __tree_node_base)).__right);
            } else {
                return if !(*(rt_ as *mut __tree_node_base)).__right.is_null() {
                    __static_fancy_pointer_cast::<__tree_node_base, __tree_end_node>(__tree_min(
                        (*(rt_ as *mut __tree_node_base)).__right,
                    ))
                } else {
                    result
                };
            }
        }
        result
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __lower_upper_bound_unique_impl_usize(this: *const Self, __v: *const usize) -> *mut __tree_end_node {
        let mut rt_ = Self::__root::<__tree_node<__value_type<usize, T>, pair<usize, T>>>(this);
        let mut result = Self::__end_node(this);
        let comp = LazySynthThreeWayComparatorMapValueCompare::<
            __map_value_compare<usize, pair<usize, T>, less<usize>>,
            usize,
            pair<usize, T>,
            __lazy_synth_three_way_comparator<less<usize>, usize, usize>,
        >::new(Self::value_comp(this));
        while !rt_.is_null() {
            let comp_res = LazySynthThreeWayComparatorMapValueCompare::<
                __map_value_compare<usize, pair<usize, T>, less<usize>>,
                usize,
                pair<usize, T>,
                __lazy_synth_three_way_comparator<less<usize>, usize, usize>,
            >::call(
                &raw const comp,
                *__v,
                *__tree_node::<__value_type<usize, T>, pair<usize, T>>::__get_value(rt_),
            );
            if comp_res.__less_2() {
                result = __static_fancy_pointer_cast::<
                    __tree_node<__value_type<usize, T>, pair<usize, T>>,
                    __tree_end_node,
                >(rt_);
                rt_ = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<__value_type<usize, T>, pair<usize, T>>,
                >((*(rt_ as *mut __tree_end_node)).__left);
            } else if comp_res.__greater_2() {
                rt_ = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<__value_type<usize, T>, pair<usize, T>>,
                >((*(rt_ as *mut __tree_node_base)).__right);
            } else {
                return if !(*(rt_ as *mut __tree_node_base)).__right.is_null() {
                    __static_fancy_pointer_cast::<__tree_node_base, __tree_end_node>(__tree_min(
                        (*(rt_ as *mut __tree_node_base)).__right,
                    ))
                } else {
                    result
                };
            }
        }
        result
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __upper_bound_unique_mut_usize(
        this: *mut Self,
        __v: *const usize,
    ) -> __tree_iterator<__value_type<usize, T>, *mut __tree_node<__value_type<usize, T>, pair<usize, T>>> {
        __tree_iterator::<__value_type<usize, T>, *mut __tree_node<__value_type<usize, T>, pair<usize, T>>>::with_p_void(
            Self::__lower_upper_bound_unique_impl_usize(this, __v),
        )
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __upper_bound_unique_mut_usize_2(
        this: *mut Self,
        __v: *const usize,
    ) -> __tree_iterator<__value_type<usize, T>, *mut __tree_node<__value_type<usize, T>, pair<usize, T>>> {
        __tree_iterator::<__value_type<usize, T>, *mut __tree_node<__value_type<usize, T>, pair<usize, T>>>::with_p_void(
            Self::__lower_upper_bound_unique_impl_usize_2(this, __v),
        )
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __upper_bound_unique_usize_2(
        this: *const Self,
        __v: *const usize,
    ) -> __tree_const_iterator<__value_type<usize, T>, *mut __tree_node<__value_type<usize, T>, pair<usize, T>>> {
        __tree_const_iterator::<__value_type<usize, T>, *mut __tree_node<__value_type<usize, T>, pair<usize, T>>>::from___tree_iterator(__tree_iterator::<__value_type<usize, T>, *mut __tree_node<__value_type<usize, T>, pair<usize, T>>>::with_p_void(Self::__lower_upper_bound_unique_impl_usize_2(this, __v)))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __upper_bound_unique_usize(
        this: *const Self,
        __v: *const usize,
    ) -> __tree_const_iterator<__value_type<usize, T>, *mut __tree_node<__value_type<usize, T>, pair<usize, T>>> {
        __tree_const_iterator::<__value_type<usize, T>, *mut __tree_node<__value_type<usize, T>, pair<usize, T>>>::from___tree_iterator(__tree_iterator::<__value_type<usize, T>, *mut __tree_node<__value_type<usize, T>, pair<usize, T>>>::with_p_void(Self::__lower_upper_bound_unique_impl_usize(this, __v)))
    }
}

impl<T: Copy, U: Copy>
    __tree<__value_type<string, T>, __map_value_compare<string, pair<string, T>, U>, allocator<pair<string, T>>>
{
    #[inline]
    pub unsafe fn __find_equal<_Key: Copy, V: Copy>(
        this: *const Self,
        __v: *const _Key,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base>
    where
        Self: FindEqualI32Pair<_Key, V, ()>,
    {
        <Self as FindEqualI32Pair<_Key, V, ()>>::__find_equal(this as *mut Self, __v)
    }
}

#[cfg(feature = "torque_base")]
impl TreeJsonValue {
    #[inline]
    pub unsafe fn __find_equal_i8<const N: usize>(
        this: *const Self,
        __v: *const [i8; N],
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> {
        Self::__find_equal_mut_i8::<N>(this as *mut Self, __v)
    }

    pub unsafe fn __find_equal_mut_i8<const N: usize>(
        this: *mut Self,
        __v: *const [i8; N],
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> {
        let mut nd: *mut TreeNodeJsonValue = Self::__root::<TreeNodeJsonValue>(this);
        if nd.is_null() {
            let end: *mut __tree_end_node = Self::__end_node_mut(this);
            return pair::with_u1(end, &raw mut (*end).__left);
        }
        let mut node_ptr: *mut *mut __tree_node_base = Self::__root_ptr(this);
        let transparent: MapValueCompareI8CharTraitsJsonValueVoid =
            __as_transparent::<string, JsonValue>(*Self::value_comp_mut(this));
        let comp: LazySynthThreeWayComparatorMapValueCompare<
            MapValueCompareI8CharTraitsJsonValueVoid,
            [i8; N],
            pair<string, JsonValue>,
            __lazy_synth_three_way_comparator<LessVoid, [i8; N], string>,
        > = LazySynthThreeWayComparatorMapValueCompare::<
            MapValueCompareI8CharTraitsJsonValueVoid,
            [i8; N],
            pair<string, JsonValue>,
            __lazy_synth_three_way_comparator<LessVoid, [i8; N], string>,
        >::new(&raw const transparent);
        loop {
            let comp_res: __eager_compare_result =
                LazySynthThreeWayComparatorMapValueCompare::<
                    MapValueCompareI8CharTraitsJsonValueVoid,
                    [i8; N],
                    pair<string, JsonValue>,
                    __lazy_synth_three_way_comparator<LessVoid, [i8; N], string>,
                >::call_i8(&raw const comp, __v, TreeNodeJsonValue::__get_value(nd));
            if comp_res.__less() {
                if (*(nd as *mut __tree_end_node)).__left.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<TreeNodeJsonValue, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_end_node)).__left,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_end_node)).__left;
                nd = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeJsonValue>(
                    (*(nd as *mut __tree_end_node)).__left,
                );
            } else if comp_res.__greater() {
                if (*(nd as *mut __tree_node_base)).__right.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<TreeNodeJsonValue, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_node_base)).__right,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_node_base)).__right;
                nd = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeJsonValue>(
                    (*(nd as *mut __tree_node_base)).__right,
                );
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<TreeNodeJsonValue, __tree_end_node>(nd), node_ptr);
            }
        }
    }
}

impl<T: Copy> __tree<__value_type<T, i32>, __map_value_compare<T, pair<T, i32>, less<T>>, allocator<pair<T, i32>>> {
    #[inline]
    pub unsafe fn __assign_value(__lhs: *mut pair<T, i32>, __rhs: *const pair<T, i32>) {
        // This is technically UB, since the object was constructed as `const`.
        // Clang doesn't optimize on this currently though.
        (*__lhs).first = (*__rhs).first;
        (*__lhs).second = (*__rhs).second;
    }

    pub unsafe fn assign(this: *mut Self, __t: *const Self) -> *mut Self
    where
        Self: CopyAssignTree_3<T> + CopyConstructTree_3<T>,
    {
        if this as *const Self == __t {
            return this;
        }
        __map_value_compare::<T, pair<T, i32>, less<T>>::assign(Self::value_comp_mut(this), Self::value_comp(__t));
        if (*this).__size != 0 {
            *Self::__root_ptr(this) = __static_fancy_pointer_cast::<
                __tree_node_2<__value_type<T, i32>, pair<T, i32>>,
                __tree_node_base,
            >(<Self as CopyAssignTree_3<T>>::__copy_assign_tree(
                this,
                Self::__root::<__tree_node_2<__value_type<T, i32>, pair<T, i32>>>(this),
                Self::__root::<__tree_node_2<__value_type<T, i32>, pair<T, i32>>>(__t),
            ));
        } else {
            *Self::__root_ptr(this) = __static_fancy_pointer_cast::<
                __tree_node_2<__value_type<T, i32>, pair<T, i32>>,
                __tree_node_base,
            >(<Self as CopyConstructTree_3<T>>::__copy_construct_tree(
                this,
                Self::__root::<__tree_node_2<__value_type<T, i32>, pair<T, i32>>>(__t),
            ));
            if !Self::__root::<__tree_node_2<__value_type<T, i32>, pair<T, i32>>>(this).is_null() {
                (*Self::__root::<__tree_node_2<__value_type<T, i32>, pair<T, i32>>>(this)).__parent =
                    Self::__end_node_mut(this);
            }
        }
        (*this).__begin_node = if !(*Self::__end_node_mut(this)).__left.is_null() {
            __static_fancy_pointer_cast::<__tree_node_base, __tree_end_node>(__tree_min(
                (*Self::__end_node_mut(this)).__left,
            ))
        } else {
            Self::__end_node_mut(this)
        };
        (*this).__size = Self::size(__t);
        this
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
    pub unsafe fn __assign_value(__lhs: *mut pair<T, U>, __rhs: *const pair<T, U>) {
        // This is technically UB, since the object was constructed as `const`.
        // Clang doesn't optimize on this currently though.
        (*__lhs).first = (*__rhs).first;
        (*__lhs).second = (*__rhs).second;
    }

    pub unsafe fn construct_move(this: *mut Self, __t: *mut Self) {
        (*this).__begin_node = (*__t).__begin_node;
        (*this).__end_node = (*__t).__end_node;
        (*this).__node_alloc = (*__t).__node_alloc;
        (*this).__size = (*__t).__size;
        if (*this).__size == 0 {
            (*this).__begin_node = Self::__end_node_mut(this);
        } else {
            (*(*Self::__end_node_mut(this)).__left).__parent =
                __static_fancy_pointer_cast_2::<__tree_end_node>(Self::__end_node_mut(this));
            (*__t).__begin_node = Self::__end_node_mut(__t);
            (*Self::__end_node_mut(__t)).__left = std::ptr::null_mut::<__tree_node_base>();
            (*__t).__size = 0;
        }
    }

    pub unsafe fn __construct_node_2(
        this: *mut Self,
        __args: *const T,
        __args_2: *const U,
    ) -> unique_ptr_2<V, __tree_node_destructor<ZoneAllocator<V>>>
    where
        unique_ptr_2<V, __tree_node_destructor<ZoneAllocator<V>>>: rt::Destroy,
        V: ConstructWithNaWrapperTypeInfo<*mut ZoneAllocator<V>, T, U, ZoneAllocator<V>, *const T, *const U>,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<V, __tree_node_destructor<ZoneAllocator<V>>>>::with_p_move(
            allocator_traits::<ZoneAllocator<V>>::allocate::<V>(na, 1),
            __tree_node_destructor::<ZoneAllocator<V>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_ref_3::<V, *mut ZoneAllocator<V>, T, U, ZoneAllocator<V>, *const T, *const U>(
            <unique_ptr_2<V, __tree_node_destructor<ZoneAllocator<V>>>>::deref(&raw const h),
            na,
            *__args,
            *__args_2,
        );
        (*<unique_ptr_2<V, __tree_node_destructor<ZoneAllocator<V>>>>::get_deleter(&raw mut h)).__value_constructed =
            true;
        core::mem::forget(_h);
        h
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    __tree_2<
        __value_type<pair<*mut Node, usize>, T>,
        __map_value_compare<pair<*mut Node, usize>, pair<pair<*mut Node, usize>, T>, less<pair<*mut Node, usize>>>,
        ZoneAllocator<pair<pair<*mut Node, usize>, T>>,
        ZoneAllocator<__tree_node<__value_type<pair<*mut Node, usize>, T>, pair<pair<*mut Node, usize>, T>>>,
    >
{
    #[inline]
    pub unsafe fn __assign_value_node(
        __lhs: *mut pair<pair<*mut Node, usize>, T>,
        __rhs: *const pair<pair<*mut Node, usize>, T>,
    ) {
        // This is technically UB, since the object was constructed as `const`.
        // Clang doesn't optimize on this currently though.
        pair::<*mut Node, usize>::assign(&raw mut (*__lhs).first, &raw const (*__rhs).first);
        (*__lhs).second = (*__rhs).second;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyConstructTreeClosure<_Tp, _Compare, _Allocator> {
    pub this_: *mut __tree<_Tp, _Compare, _Allocator>,
    pub _of: std::marker::PhantomData<(_Tp, _Compare, _Allocator)>,
}

impl<_Tp: Copy, _Compare: Copy, T: Copy> CopyConstructTreeClosure<_Tp, _Compare, allocator<T>> {
    #[inline]
    pub unsafe fn call<U: Copy, V: Copy>(this: *const Self, __val: *const U) -> V
    where
        __tree<_Tp, _Compare, allocator<T>>: ConstructNodeItem<*const U, V, *const T>,
    {
        <__tree<_Tp, _Compare, allocator<T>> as ConstructNodeItem<*const U, V, *const T>>::__construct_node(
            (*this).this_,
            __val,
        )
    }
}

impl<_Tp: Copy, _Compare: Copy, _Allocator: Copy> Size for __tree<_Tp, _Compare, _Allocator> {
    #[inline(always)]
    unsafe fn size(this: *const Self) -> usize { __tree::<_Tp, _Compare, _Allocator>::size(this) }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy, _Compare: Copy, T: Copy, U: Copy> Size for __tree_2<_Tp, _Compare, ZoneAllocator<T>, ZoneAllocator<U>> {
    #[inline(always)]
    unsafe fn size(this: *const Self) -> usize {
        __tree_2::<_Tp, _Compare, ZoneAllocator<T>, ZoneAllocator<U>>::size(this)
    }
}

impl<_Allocator: Copy, T: Copy> set::Construct<_Allocator> for __tree_2<i32, less<i32>, _Allocator, T>
where
    T: container_memory::New<_Allocator, i32>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, __a: _Allocator) {
        __tree_2::<i32, less<i32>, _Allocator, T>::construct(this, __a)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(__tree<usize, less<usize>, StrongRootAllocatorUsize> as set::Construct<*const StrongRootAllocatorUsize>: construct(this: *mut Self, __a: *const StrongRootAllocatorUsize) = __tree::<usize, less<usize>, StrongRootAllocatorUsize>::construct_from_usize);

pub trait MoveAssign: Sized {
    unsafe fn __move_assign(this: *mut Self, __t: *mut Self, p2: false_type);
}

impl<_Tp: Copy, _Compare: Copy, T: Copy, U: Copy, V: Copy> set::Destroy<U, V> for __tree<_Tp, _Compare, allocator<T>>
where
    __tree_deleter<_Tp, _Compare, allocator<T>, allocator<U>>: memory::Call<U, V>,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { __tree::<_Tp, _Compare, allocator<T>>::destroy_7::<U, V>(this) }
}

impl<_Tp: Copy, _Compare: Copy, _Allocator: Copy, T: Copy, U: Copy> set::Destroy<U, ()>
    for __tree_2<_Tp, _Compare, _Allocator, T>
where
    __tree_deleter<_Tp, _Compare, _Allocator, T>: memory::Call<U, ()>,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { __tree_2::<_Tp, _Compare, _Allocator, T>::destroy::<U>(this) }
}

impl<_Tp: Copy, T: Copy, _Compare: Copy, _Allocator: Copy> Begin<_Tp, T> for __tree<_Tp, _Compare, _Allocator> {
    #[inline(always)]
    unsafe fn begin(this: *mut Self) -> __tree_iterator<_Tp, *mut T> {
        __tree::<_Tp, _Compare, _Allocator>::begin_mut::<T>(this)
    }
}

impl<_Tp: Copy, U: Copy, _Compare: Copy, _Allocator: Copy, T: Copy> Begin<_Tp, U>
    for __tree_2<_Tp, _Compare, _Allocator, T>
{
    #[inline(always)]
    unsafe fn begin(this: *mut Self) -> __tree_iterator<_Tp, *mut U> {
        __tree_2::<_Tp, _Compare, _Allocator, T>::begin_mut::<U>(this)
    }
}

impl<_Tp: Copy, T: Copy, _Compare: Copy, _Allocator: Copy> Begin_2<_Tp, T> for __tree<_Tp, _Compare, _Allocator> {
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> __tree_const_iterator<_Tp, *mut T> {
        __tree::<_Tp, _Compare, _Allocator>::begin::<T>(this)
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy, U: Copy, _Compare: Copy, T: Copy> Begin_2<_Tp, U>
    for __tree_2<_Tp, _Compare, ZoneAllocator<T>, ZoneAllocator<U>>
{
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> __tree_const_iterator<_Tp, *mut U> {
        __tree_2::<_Tp, _Compare, ZoneAllocator<T>, ZoneAllocator<U>>::begin(this)
    }
}

impl<_Tp: Copy, T: Copy, _Compare: Copy, _Allocator: Copy> End<_Tp, T> for __tree<_Tp, _Compare, _Allocator> {
    #[inline(always)]
    unsafe fn end(this: *mut Self) -> __tree_iterator<_Tp, *mut T> {
        __tree::<_Tp, _Compare, _Allocator>::end_mut::<T>(this)
    }
}

impl<_Tp: Copy, U: Copy, _Compare: Copy, _Allocator: Copy, T: Copy> End<_Tp, U>
    for __tree_2<_Tp, _Compare, _Allocator, T>
{
    #[inline(always)]
    unsafe fn end(this: *mut Self) -> __tree_iterator<_Tp, *mut U> {
        __tree_2::<_Tp, _Compare, _Allocator, T>::end_mut::<U>(this)
    }
}

impl<_Tp: Copy, T: Copy, _Compare: Copy, _Allocator: Copy> End_2<_Tp, T> for __tree<_Tp, _Compare, _Allocator> {
    #[inline(always)]
    unsafe fn end(this: *const Self) -> __tree_const_iterator<_Tp, *mut T> {
        __tree::<_Tp, _Compare, _Allocator>::end::<T>(this)
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy, U: Copy, _Compare: Copy, T: Copy> End_2<_Tp, U>
    for __tree_2<_Tp, _Compare, ZoneAllocator<T>, ZoneAllocator<U>>
{
    #[inline(always)]
    unsafe fn end(this: *const Self) -> __tree_const_iterator<_Tp, *mut U> {
        __tree_2::<_Tp, _Compare, ZoneAllocator<T>, ZoneAllocator<U>>::end(this)
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeAstModuleRequest as EmplaceUniqueAstModuleRequest<*const AstModuleRequest>: __emplace_unique(this: *mut Self, __args: *mut *const AstModuleRequest) -> PairAstModuleRequestTreeIterator = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeBlock as EmplaceUnique<*const *const Block, *const Block, *const Block, *const *const Block, ()>: __emplace_unique(this: *mut Self, __args: *const *const Block) -> PairBlockTreeIterator = Self::__emplace_unique);
#[cfg(feature = "torque_base")]
rt::forward!(TreeItem as EmplaceUniqueAstModuleRequest<*const Item>: __emplace_unique(this: *mut Self, __args: *mut *const Item) -> PairItemTreeIterator = Self::__emplace_unique_item);
#[cfg(feature = "torque_base")]
rt::forward!(__tree<*const Type, TypeLess, allocator<*const Type>> as EmplaceUniqueAstModuleRequest<*const Type>: __emplace_unique(this: *mut Self, __args: *mut *const Type) -> PairTypeTreeIterator = __tree::<*const Type, TypeLess, allocator<*const Type>>::__emplace_unique_type_move);

#[cfg(feature = "v8")]
impl<_Allocator: Copy, T: Copy> EmplaceUniqueI32<i32, *const i32> for __tree_2<i32, less<i32>, _Allocator, T>
where
    unique_ptr_2<__tree_node_2<i32>, __tree_node_destructor<T>>: rt::Destroy,
    T: Allocate<__tree_node_2<i32>>,
{
    #[inline(always)]
    unsafe fn __emplace_unique(this: *mut Self, __args: *const i32) -> PairI32TreeIterator {
        __tree_2::<i32, less<i32>, _Allocator, T>::__emplace_unique(this, __args)
    }
}

#[cfg(feature = "benchmarks")]
rt::forward!(TreeObjectTemplate as EmplaceUniqueString<*mut *mut WrapperTypeInfo, *mut Global<ObjectTemplate>, *mut WrapperTypeInfo, Global<ObjectTemplate>, TreeNodeObjectTemplate, *mut WrapperTypeInfo, Global<ObjectTemplate>, ()>: __emplace_unique(this: *mut Self, __args: *mut *mut WrapperTypeInfo, __args_2: *mut Global<ObjectTemplate>) -> pair<TreeIteratorObjectTemplate, bool> = Self::__emplace_unique_object_template);
#[cfg(feature = "v8")]
rt::forward!(TreePageMemoryRegion as EmplaceUniqueString<*mut u8, *mut PageMemoryRegion, *const u8, *mut PageMemoryRegion, TreeNodePageMemoryRegion, *mut u8, *mut *mut PageMemoryRegion, ()>: __emplace_unique(this: *mut Self, __args: *mut u8, __args_2: *mut PageMemoryRegion) -> PairStrValueType = Self::__emplace_unique_page_memory_region);
#[cfg(feature = "v8")]
rt::forward!(TreeSourceTextModuleDescriptorEntryAstRawString as EmplaceUniqueAstRawString<*const AstRawString, *const SourceTextModuleDescriptorEntry, *const SourceTextModuleDescriptorEntry, pair<*const AstRawString, *const SourceTextModuleDescriptorEntry>>: __emplace_unique(this: *mut Self, __args: *mut pair<*const AstRawString, *const SourceTextModuleDescriptorEntry>) -> PairAstRawStringTreeIterator = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeSourceTextModuleDescriptorEntryAstRawStringComparer as EmplaceUniqueMut<*const *const AstRawString, *mut *const SourceTextModuleDescriptorEntry, *const AstRawString, *const SourceTextModuleDescriptorEntry, TreeNodeSourceTextModuleDescriptorEntry, *const *const AstRawString, *mut *const SourceTextModuleDescriptorEntry>: __emplace_unique(this: *mut Self, __args: *const *const AstRawString, __args_2: *mut *const SourceTextModuleDescriptorEntry) -> PairAstRawStringTreeIterator = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeAstRawString as EmplaceUniqueAstRawString<*const AstRawString, pair<*const AstRawString, ScannerLocation>, pair<*const AstRawString, ScannerLocation>, pair<*const AstRawString, pair<*const AstRawString, ScannerLocation>>>: __emplace_unique(this: *mut Self, __args: *mut pair<*const AstRawString, pair<*const AstRawString, ScannerLocation>>) -> pair<TreeIteratorAstRawString, bool> = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeSourceTextModuleDescriptorEntryAstRawStringComparer_2 as EmplaceUniqueMut<*mut *const AstRawString, *mut *mut SourceTextModuleDescriptorEntry, *const AstRawString, *mut SourceTextModuleDescriptorEntry, TreeNodeSourceTextModuleDescriptorEntry_2, *mut *const AstRawString, *mut *mut SourceTextModuleDescriptorEntry>: __emplace_unique(this: *mut Self, __args: *mut *const AstRawString, __args_2: *mut *mut SourceTextModuleDescriptorEntry) -> PairAstRawStringTreeIterator_2 = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeU8Ptr as EmplaceUniqueString<*mut *mut *const rt::c_void, *mut *mut rt::c_void, *mut *const rt::c_void, *mut u8, TreeNodeU8Ptr, *mut *mut *const rt::c_void, *mut rt::c_void, ()>: __emplace_unique(this: *mut Self, __args: *mut *mut *const rt::c_void, __args_2: *mut *mut rt::c_void) -> PairVoidPtr = Self::__emplace_unique_mutrtcvoid);
#[cfg(feature = "v8")]
rt::forward!(TreeU32F64 as EmplaceUniquePiecewiseConstructT<f64, u32, TreeNodeU32F64, tuple_1<*const f64>>: __emplace_unique(this: *mut Self, __args: *const piecewise_construct_t, __args_2: *mut tuple_1<*const f64>, __args_3: *mut tuple_0) -> PairF64ValueType = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeOsrScopeState as EmplaceUniqueMut<*mut i32, *const OsrScopeState, i32, OsrScopeState, TreeNodeOsrScopeState, *mut i32, *const OsrScopeState>: __emplace_unique(this: *mut Self, __args: *mut i32, __args_2: *const OsrScopeState) -> PairI32ValueTypeOsrScopeState = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeStackSegment as EmplaceUniquePiecewiseConstructT_2<i32, StackSegment, tuple_1<*const i32>>: __emplace_unique(this: *mut Self, __args: piecewise_construct_t, __args_2: *mut tuple_1<*const i32>, __args_3: tuple_0) -> PairI32ValueTypeStackSegment = Self::__emplace_unique_i32_tuple_stack_segment);
#[cfg(feature = "unittests")]
rt::forward!(TreeI32I32Allocator_2 as EmplaceUniqueString<*const i32, *const i32, i32, i32, TreeNodeI32I32ValueType, *const i32, *const i32, ()>: __emplace_unique(this: *mut Self, __args: *const i32, __args_2: *const i32) -> PairI32ValueTypeI32 = Self::__emplace_unique_i32_i32);
#[cfg(feature = "unittests")]
rt::forward!(TreeI32I32Allocator_2 as EmplaceUniquePiecewiseConstructT_4<i32, tuple_1<*const i32>>: __emplace_unique(this: *mut Self, __args: piecewise_construct_t, __args_2: *mut tuple_1<*const i32>, __args_3: tuple_0) -> PairI32ValueTypeI32 = Self::__emplace_unique_i32_tuple_i32_tuple);
#[cfg(feature = "v8")]
rt::forward!(TreeI32I32Allocator_2 as EmplaceUniquePiecewiseConstructTMove_2<i32, tuple_1_2<*mut i32>>: __emplace_unique(this: *mut Self, __args: piecewise_construct_t, __args_2: *mut tuple_1_2<*mut i32>, __args_3: tuple_0) -> PairI32ValueTypeI32 = Self::__emplace_unique_i32_move_i32_tuple);
#[cfg(feature = "unittests")]
rt::forward!(TreeI32I32Allocator_2 as EmplaceUniqueString<*mut i32, *mut i32, i32, i32, TreeNodeI32I32ValueType, *mut i32, i32, ()>: __emplace_unique(this: *mut Self, __args: *mut i32, __args_2: *mut i32) -> PairI32ValueTypeI32 = Self::__emplace_unique_i32_i32_ref);
#[cfg(feature = "unittests")]
rt::forward!(TreeI32I32ZoneAllocator as EmplaceUniqueMut<*const i32, *const i32, i32, i32, TreeNodeI32I32ValueType, *const i32, *const i32>: __emplace_unique(this: *mut Self, __args: *const i32, __args_2: *const i32) -> PairI32ValueTypeI32 = Self::__emplace_unique_i32_i32);
#[cfg(feature = "v8")]
rt::forward!(TreeI32I32ZoneAllocator as EmplaceUniqueMut<*const i32, *mut i32, i32, i32, TreeNodeI32I32ValueType, *const i32, *mut i32>: __emplace_unique(this: *mut Self, __args: *const i32, __args_2: *mut i32) -> PairI32ValueTypeI32 = Self::__emplace_unique_i32_ref);
#[cfg(feature = "v8")]
rt::forward!(TreeI32I32ZoneAllocator as EmplaceUniquePiecewiseConstructT<i32, i32, TreeNodeI32I32ValueType, tuple_1<*const i32>>: __emplace_unique(this: *mut Self, __args: *const piecewise_construct_t, __args_2: *mut tuple_1<*const i32>, __args_3: *mut tuple_0) -> PairI32ValueTypeI32 = Self::__emplace_unique_i32_tuple_tuple);
#[cfg(feature = "v8")]
rt::forward!(TreeI32I32ZoneAllocator as EmplaceUniquePiecewiseConstructTCapture<i32, i32, i32, TreeNodeI32I32ValueType, tuple_1<*const i32>, tuple_1_2<*mut i32>>: __emplace_unique(this: *mut Self, __args: *const piecewise_construct_t, __args_2: *mut tuple_1<*const i32>, __args_3: *mut tuple_1_2<*mut i32>) -> PairI32ValueTypeI32 = Self::__emplace_unique_i32_tuple_i32);

#[cfg(feature = "v8")]
impl<_Args0: Copy, _Args1: Copy> EmplaceUniqueMut<*mut i32, *mut i32, i32, i32, TreeNodeI32I32ValueType, _Args0, _Args1>
    for TreeI32I32ZoneAllocator
where
    *mut pair<i32, i32>: ConstructAt<i32, i32, _Args0, _Args1>,
{
    #[inline(always)]
    unsafe fn __emplace_unique(this: *mut Self, __args: *mut i32, __args_2: *mut i32) -> PairI32ValueTypeI32 {
        TreeI32I32ZoneAllocator::__emplace_unique::<_Args0, _Args1>(this, __args, __args_2)
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeI32I32ZoneAllocator as map::EmplaceUnique<i32, i32, TreeNodeI32I32ValueType>: __emplace_unique(this: *mut Self, __args: *mut pair<i32, i32>) -> PairI32ValueTypeI32 = Self::__emplace_unique_i32_value_type);
#[cfg(feature = "v8")]
rt::forward!(TreeI32I32ZoneAllocator as EmplaceUniqueMut<*mut u32, *mut i32, i32, i32, TreeNodeI32I32ValueType, *mut u32, i32>: __emplace_unique(this: *mut Self, __args: *mut u32, __args_2: *mut i32) -> PairI32ValueTypeI32 = Self::__emplace_unique_i32_u32);
#[cfg(feature = "testing")]
rt::forward!(TreeU32I32Allocator as EmplaceUniquePiecewiseConstructT_3<i32, u32, tuple_1<*const i32>>: __emplace_unique(this: *mut Self, __args: piecewise_construct_t, __args_2: *mut tuple_1<*const i32>, __args_3: tuple_0) -> PairI32ValueTypeU32 = Self::__emplace_unique_i32_tuple_u32);
#[cfg(feature = "unittests")]
rt::forward!(TreeU32I32ZoneAllocator as EmplaceUniqueMut<*const i32, *const u32, i32, u32, TreeNodeU32I32, *const i32, *const u32>: __emplace_unique(this: *mut Self, __args: *const i32, __args_2: *const u32) -> PairI32ValueTypeU32 = Self::__emplace_unique);
#[cfg(feature = "unittests")]
rt::forward!(TreeU32I32ZoneAllocator as EmplaceUniqueMut<*mut i32, *mut u32, i32, u32, TreeNodeU32I32, *mut i32, *mut u32>: __emplace_unique(this: *mut Self, __args: *mut i32, __args_2: *mut u32) -> PairI32ValueTypeU32 = Self::__emplace_unique_u32_ref);
#[cfg(feature = "unittests")]
rt::forward!(TreeI32MoveOnlyType as EmplaceUniquePiecewiseConstructT_3<i32, MoveOnlyType<i32>, tuple_1<*const i32>>: __emplace_unique(this: *mut Self, __args: piecewise_construct_t, __args_2: *mut tuple_1<*const i32>, __args_3: tuple_0) -> pair<TreeIteratorI32MoveOnlyType, bool> = Self::__emplace_unique_i32_tuple_i32_move_only_type);
#[cfg(feature = "v8")]
rt::forward!(TreeScript as EmplaceUniquePiecewiseConstructTMove_3<i32, Handle<Script>, tuple_1_2<*mut i32>>: __emplace_unique(this: *mut Self, __args: piecewise_construct_t, __args_2: *mut tuple_1_2<*mut i32>, __args_3: tuple_0) -> pair<TreeIteratorScript, bool> = Self::__emplace_unique_i32_move_script);
#[cfg(feature = "v8")]
rt::forward!(TreeJumpInfo as EmplaceUniquePiecewiseConstructT_3<i32, JumpInfo, tuple_1<*const i32>>: __emplace_unique(this: *mut Self, __args: piecewise_construct_t, __args_2: *mut tuple_1<*const i32>, __args_3: tuple_0) -> PairI32ValueTypeJumpInfo = Self::__emplace_unique_i32_tuple_jump_info);
#[cfg(feature = "unittests")]
rt::forward!(TreeMutablePage as EmplaceUniquePiecewiseConstructT_2<i32, *mut MutablePage, tuple_1<*const i32>>: __emplace_unique(this: *mut Self, __args: piecewise_construct_t, __args_2: *mut tuple_1<*const i32>, __args_3: tuple_0) -> PairI32ValueTypeMutablePage = Self::__emplace_unique_i32_tuple_mutable_page);
#[cfg(feature = "v8")]
rt::forward!(TreeI32ZoneMap as EmplaceUniquePiecewiseConstructT<i32, *mut ZoneMap<i32, *mut BasicBlock>, TreeNodeI32ZoneMap, tuple_1<*const i32>>: __emplace_unique(this: *mut Self, __args: *const piecewise_construct_t, __args_2: *mut tuple_1<*const i32>, __args_3: *mut tuple_0) -> pair<TreeIteratorI32ZoneMap, bool> = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeBasicBlockI32 as map::EmplaceUnique<i32, *mut BasicBlock, TreeNodeBasicBlock>: __emplace_unique(this: *mut Self, __args: *mut pair<i32, *mut BasicBlock>) -> PairI32ValueTypeBasicBlock = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeBytecodeGraphBuilderEnvironment as EmplaceUniquePiecewiseConstructT<i32, *mut BytecodeGraphBuilderEnvironment, TreeNodeBytecodeGraphBuilderEnvironment, tuple_1<*const i32>>: __emplace_unique(this: *mut Self, __args: *const piecewise_construct_t, __args_2: *mut tuple_1<*const i32>, __args_3: *mut tuple_0) -> PairI32ValueTypeBytecodeGraphBuilderEnvironment = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeInductionVariable as EmplaceUniquePiecewiseConstructTMove<i32, *mut InductionVariable, TreeNodeInductionVariable, tuple_1_2<*mut i32>>: __emplace_unique(this: *mut Self, __args: *const piecewise_construct_t, __args_2: *mut tuple_1_2<*mut i32>, __args_3: *mut tuple_0) -> PairI32ValueTypeInductionVariable = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeNodePersistentMapI32 as EmplaceUniqueMut<*const i32, *const PersistentMap<*mut Node, FieldOrElementValue>, i32, PersistentMap<*mut Node, FieldOrElementValue>, TreeNodeNodePersistentMapI32, *const i32, *const PersistentMap<*mut Node, FieldOrElementValue>>: __emplace_unique(this: *mut Self, __args: *const i32, __args_2: *const PersistentMap<*mut Node, FieldOrElementValue>) -> pair<TreeIteratorNodeI32, bool> = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeNodePersistentMapI32 as EmplaceUniqueMut<*mut i32, *mut PersistentMap<*mut Node, FieldOrElementValue>, i32, PersistentMap<*mut Node, FieldOrElementValue>, TreeNodeNodePersistentMapI32, *mut i32, *mut PersistentMap<*mut Node, FieldOrElementValue>>: __emplace_unique(this: *mut Self, __args: *mut i32, __args_2: *mut PersistentMap<*mut Node, FieldOrElementValue>) -> pair<TreeIteratorNodeI32, bool> = Self::__emplace_unique_node_persistent_map_ref);
#[cfg(feature = "v8")]
rt::forward!(TreePhiMapValue as EmplaceUniqueAstRawString<i32, *mut PhiMapValue, *mut PhiMapValue, pair<i32, *mut PhiMapValue>>: __emplace_unique(this: *mut Self, __args: *mut pair<i32, *mut PhiMapValue>) -> PairI32ValueTypePhiMapValue = Self::__emplace_unique);
#[cfg(feature = "unittests")]
rt::forward!(TreeBlock_2 as EmplaceUniquePiecewiseConstructT_2<i32, *mut Block, tuple_1<*const i32>>: __emplace_unique(this: *mut Self, __args: piecewise_construct_t, __args_2: *mut tuple_1<*const i32>, __args_3: tuple_0) -> PairI32ValueTypeBlock = Self::__emplace_unique_i32_tuple_block);
#[cfg(feature = "v8")]
rt::forward!(TreeContextScopeInfo as map::EmplaceUnique<i32, ContextScopeInfo, TreeNodeContextScopeInfo>: __emplace_unique(this: *mut Self, __args: *mut pair<i32, ContextScopeInfo>) -> PairI32ValueTypeContextScopeInfo = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeInt32Constant as EmplaceUniqueMut<*mut i32, *mut *mut Int32Constant, i32, *mut Int32Constant, TreeNodeInt32Constant, *mut i32, *mut *mut Int32Constant>: __emplace_unique(this: *mut Self, __args: *mut i32, __args_2: *mut *mut Int32Constant) -> PairI32ValueTypeInt32Constant = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeSmiConstant as EmplaceUniqueMut<*mut i32, *mut *mut SmiConstant, i32, *mut SmiConstant, TreeNodeSmiConstant, *mut i32, *mut *mut SmiConstant>: __emplace_unique(this: *mut Self, __args: *mut i32, __args_2: *mut *mut SmiConstant) -> PairI32ValueTypeSmiConstant = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeTaggedIndexConstant as EmplaceUniqueMut<*mut i32, *mut *mut TaggedIndexConstant, i32, *mut TaggedIndexConstant, TreeNodeTaggedIndexConstant, *mut i32, *mut *mut TaggedIndexConstant>: __emplace_unique(this: *mut Self, __args: *mut i32, __args_2: *mut *mut TaggedIndexConstant) -> PairI32ValueTypeTaggedIndexConstant = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeV8InspectorSessionImpl as EmplaceUniquePiecewiseConstructT_2<i32, *mut V8InspectorSessionImpl, tuple_1<*const i32>>: __emplace_unique(this: *mut Self, __args: piecewise_construct_t, __args_2: *mut tuple_1<*const i32>, __args_3: tuple_0) -> PairI32ValueTypeV8InspectorSessionImpl = Self::__emplace_unique_i32_tuple_v8_inspector_session_impl);
#[cfg(feature = "v8")]
rt::forward!(TreeProtocolPromiseHandler as EmplaceUniqueString<*mut isize, *mut *mut ProtocolPromiseHandler, isize, unique_ptr<ProtocolPromiseHandler, default_delete<ProtocolPromiseHandler>>, __tree_node<ValueTypeProtocolPromiseHandler, PairIsizeConst>, *mut isize, *mut *mut ProtocolPromiseHandler, ()>: __emplace_unique(this: *mut Self, __args: *mut isize, __args_2: *mut *mut ProtocolPromiseHandler) -> PairIsizeValueTypeProtocolPromiseHandler = Self::__emplace_unique_protocol_promise_handler);
#[cfg(feature = "v8")]
rt::forward!(TreeIntPtrConstant as EmplaceUniqueMut<*mut isize, *mut *mut IntPtrConstant, isize, *mut IntPtrConstant, TreeNodeIntPtrConstant, *mut isize, *mut *mut IntPtrConstant>: __emplace_unique(this: *mut Self, __args: *mut isize, __args_2: *mut *mut IntPtrConstant) -> PairIsizeValueTypeIntPtrConstant = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeU32UsizePair as EmplaceUniquePiecewiseConstructT_2<pair<usize, usize>, u32, tuple_1<*const pair<usize, usize>>>: __emplace_unique(this: *mut Self, __args: piecewise_construct_t, __args_2: *mut tuple_1<*const pair<usize, usize>>, __args_3: tuple_0) -> pair<TreeIteratorU32, bool> = Self::__emplace_unique_usize_pair_tuple);
#[cfg(feature = "v8")]
rt::forward!(TreeU32UsizePair as EmplaceUniquePiecewiseConstructTMove_3<pair<usize, usize>, u32, tuple_1_2<*mut pair<usize, usize>>>: __emplace_unique(this: *mut Self, __args: piecewise_construct_t, __args_2: *mut tuple_1_2<*mut pair<usize, usize>>, __args_3: tuple_0) -> pair<TreeIteratorU32, bool> = Self::__emplace_unique_usize_pair_move);
#[cfg(feature = "v8")]
rt::forward!(TreeBranchCondition as EmplaceUniqueMut<*const pair<*mut Node, usize>, *const BranchCondition, pair<*mut Node, usize>, BranchCondition, TreeNodeBranchCondition, *const pair<*mut Node, usize>, *const BranchCondition>: __emplace_unique(this: *mut Self, __args: *const pair<*mut Node, usize>, __args_2: *const BranchCondition) -> pair<TreeIteratorBranchCondition, bool> = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeBranchCondition as EmplaceUniqueMut<*mut pair<*mut Node, usize>, *mut BranchCondition, pair<*mut Node, usize>, BranchCondition, TreeNodeBranchCondition, *mut pair<*mut Node, usize>, *mut BranchCondition>: __emplace_unique(this: *mut Self, __args: *mut pair<*mut Node, usize>, __args_2: *mut BranchCondition) -> pair<TreeIteratorBranchCondition, bool> = Self::__emplace_unique_branch_condition);
#[cfg(feature = "v8")]
rt::forward!(TreeNodeWithType as EmplaceUniqueMut<*const pair<*mut Node, usize>, *const NodeWithType, pair<*mut Node, usize>, NodeWithType, TreeNodeNodeWithType, *const pair<*mut Node, usize>, *const NodeWithType>: __emplace_unique(this: *mut Self, __args: *const pair<*mut Node, usize>, __args_2: *const NodeWithType) -> pair<TreeIteratorNodeWithType, bool> = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeNodeWithType as EmplaceUniqueMut<*mut pair<*mut Node, usize>, *mut NodeWithType, pair<*mut Node, usize>, NodeWithType, TreeNodeNodeWithType, *mut pair<*mut Node, usize>, *mut NodeWithType>: __emplace_unique(this: *mut Self, __args: *mut pair<*mut Node, usize>, __args_2: *mut NodeWithType) -> pair<TreeIteratorNodeWithType, bool> = Self::__emplace_unique_node_with_type);
#[cfg(feature = "v8")]
rt::forward!(TreeInstructionOperand as EmplaceUniqueAstRawString<pair<*mut ParallelMove, InstructionOperand>, InstructionOperand, InstructionOperand, pair<pair<*mut ParallelMove, InstructionOperand>, InstructionOperand>>: __emplace_unique(this: *mut Self, __args: *mut pair<pair<*mut ParallelMove, InstructionOperand>, InstructionOperand>) -> pair<TreeIteratorInstructionOperand, bool> = Self::__emplace_unique);
#[cfg(feature = "shell")]
rt::forward!(__tree<ValueTypeContext, MapValueCompareWorker, allocator<PairWorkerConst>> as EmplaceUniqueString<*const shared_ptr<Worker>, *mut pair<Global<Context>, Global<Function>>, shared_ptr<Worker>, pair<Global<Context>, Global<Function>>, __tree_node<ValueTypeContext, PairWorkerConst>, *const shared_ptr<Worker>, pair<Global<Context>, Global<Function>>, ()>: __emplace_unique(this: *mut Self, __args: *const shared_ptr<Worker>, __args_2: *mut pair<Global<Context>, Global<Function>>) -> PairWorkerValueType = __tree::<ValueTypeContext, MapValueCompareWorker, allocator<PairWorkerConst>>::__emplace_unique_context);

impl<_Args0: Copy, U: Copy, T: Copy, _Args1: Copy, V: Copy>
    EmplaceUniqueString<_Args0, U, string, T, __tree_node<__value_type<string, T>, pair<string, T>>, _Args0, _Args1, V>
    for __tree<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, less<string>>,
        allocator<pair<string, T>>,
    >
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
    #[inline(always)]
    unsafe fn __emplace_unique(
        this: *mut Self,
        __args: _Args0,
        __args_2: U,
    ) -> pair<__tree_iterator<__value_type<string, T>, *mut __tree_node<__value_type<string, T>, pair<string, T>>>, bool>
    {
        __tree::<
            __value_type<string, T>,
            __map_value_compare<string, pair<string, T>, less<string>>,
            allocator<pair<string, T>>,
        >::__emplace_unique_2::<_Args0, U, _Args1, V>(this, __args, __args_2)
    }
}

impl<U: Copy, _Tp: Copy, T: Copy, _Args0: Copy, _Compare: Copy, V: Copy> EmplaceUnique<U, _Tp, T, _Args0, V>
    for __tree<_Tp, _Compare, allocator<T>>
where
    __priority_tag_1: TryKeyExtractionImpl<
            TreeEmplaceUniqueClosure<_Tp, _Compare, allocator<T>, _Args0>,
            TreeEmplaceUniqueClosure_2<_Tp, _Compare, allocator<T>, _Args0>,
            U,
            __tree_iterator<_Tp, *mut __tree_node<_Tp, T>>,
            string,
            pair<__tree_iterator<_Tp, *mut __tree_node<_Tp, T>>, bool>,
            _Args0,
            V,
        >,
{
    #[inline(always)]
    unsafe fn __emplace_unique(
        this: *mut Self,
        __args: U,
    ) -> pair<__tree_iterator<_Tp, *mut __tree_node<_Tp, T>>, bool> {
        __tree::<_Tp, _Compare, allocator<T>>::__emplace_unique::<U, _Args0, V>(this, __args)
    }
}

#[cfg(feature = "shell")]
rt::forward!(TreeTimeTicks as EmplaceUniquePiecewiseConstructTString<string, TimeTicks, TimeTicks, tuple_1<*const string>, tuple_1_2<*mut TimeTicks>>: __emplace_unique(this: *mut Self, __args: *const piecewise_construct_t, __args_2: *mut tuple_1<*const string>, __args_3: *mut tuple_1_2<*mut TimeTicks>) -> PairStringValueTypeTimeTicks = Self::__emplace_unique_string_tuple_time_ticks);
#[cfg(feature = "redline")]
rt::forward!(TreeI32StringView as EmplaceUniquePiecewiseConstructT_2<string_view, i32, tuple_1<*const string_view>>: __emplace_unique(this: *mut Self, __args: piecewise_construct_t, __args_2: *mut tuple_1<*const string_view>, __args_3: tuple_0) -> PairStringViewValueType = Self::__emplace_unique_string_view);
#[cfg(feature = "v8")]
rt::forward!(TreeI32SlotKind as EmplaceUniqueAstRawString<tuple<SlotKind, i32, *const rt::c_void>, i32, i32, *mut PairSlotKindConst>: __emplace_unique(this: *mut Self, __args: *mut PairSlotKindConst) -> PairSlotKindValueType = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeU8ValueType as EmplaceUniqueString<*mut u8, *mut i32, u8, u8, TreeNodeU8, *mut u8, i32, ()>: __emplace_unique(this: *mut Self, __args: *mut u8, __args_2: *mut i32) -> PairU8ValueType = Self::__emplace_unique_i32_u8);
#[cfg(feature = "v8")]
rt::forward!(TreeBoolU32 as EmplaceUniquePiecewiseConstructTMove<u32, bool, TreeNodeBoolU32, tuple_1_2<*mut u32>>: __emplace_unique(this: *mut Self, __args: *const piecewise_construct_t, __args_2: *mut tuple_1_2<*mut u32>, __args_3: *mut tuple_0) -> PairU32ValueTypeBool = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeBoolU32 as EmplaceUniqueMut<*mut u32, *mut bool, u32, bool, TreeNodeBoolU32, *mut u32, *mut bool>: __emplace_unique(this: *mut Self, __args: *mut u32, __args_2: *mut bool) -> PairU32ValueTypeBool = Self::__emplace_unique_bool);
#[cfg(feature = "v8")]
rt::forward!(TreeI8UniqueArray as EmplaceUniquePiecewiseConstructTString<u32, usize, VectorI8UniqueArray, tuple_1<*const u32>, tuple_1_2<*mut usize>>: __emplace_unique(this: *mut Self, __args: *const piecewise_construct_t, __args_2: *mut tuple_1<*const u32>, __args_3: *mut tuple_1_2<*mut usize>) -> PairU32ValueTypeI8 = Self::__emplace_unique_u32_tuple);
#[cfg(feature = "v8")]
rt::forward!(TreeU32U32Pair as EmplaceUniquePiecewiseConstructT_4<u32, tuple_1<*const u32>>: __emplace_unique(this: *mut Self, __args: piecewise_construct_t, __args_2: *mut tuple_1<*const u32>, __args_3: tuple_0) -> PairU32ValueTypeU32 = Self::__emplace_unique_u32_tuple);
#[cfg(feature = "shell")]
rt::forward!(TreeU32U32Pair as EmplaceUniquePiecewiseConstructTMove_2<u32, tuple_1_2<*mut u32>>: __emplace_unique(this: *mut Self, __args: piecewise_construct_t, __args_2: *mut tuple_1_2<*mut u32>, __args_3: tuple_0) -> PairU32ValueTypeU32 = Self::__emplace_unique_u32_move);
#[cfg(feature = "v8")]
rt::forward!(TreeU32U32Pair as EmplaceUniqueString<*mut u32, *mut u32, u32, u32, TreeNodeU32U32, *mut u32, u32, ()>: __emplace_unique(this: *mut Self, __args: *mut u32, __args_2: *mut u32) -> PairU32ValueTypeU32 = Self::__emplace_unique_u32_ref);
#[cfg(feature = "v8")]
rt::forward!(TreeInliningTree as EmplaceUniquePiecewiseConstructTMove<u32, Vector<*mut InliningTree>, TreeNodeInliningTree, tuple_1_2<*mut u32>>: __emplace_unique(this: *mut Self, __args: *const piecewise_construct_t, __args_2: *mut tuple_1_2<*mut u32>, __args_3: *mut tuple_0) -> pair<TreeIteratorInliningTree, bool> = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeInliningTree as EmplaceUniqueMut<*mut u32, *mut Vector<*mut InliningTree>, u32, Vector<*mut InliningTree>, TreeNodeInliningTree, *mut u32, *mut Vector<*mut InliningTree>>: __emplace_unique(this: *mut Self, __args: *mut u32, __args_2: *mut Vector<*mut InliningTree>) -> pair<TreeIteratorInliningTree, bool> = Self::__emplace_unique_inlining_tree);
#[cfg(feature = "v8")]
rt::forward!(TreeNodeObservation as EmplaceUniquePiecewiseConstructTMove<u32, *mut NodeObservation, TreeNodeNodeObservation, tuple_1_2<*mut u32>>: __emplace_unique(this: *mut Self, __args: *const piecewise_construct_t, __args_2: *mut tuple_1_2<*mut u32>, __args_3: *mut tuple_0) -> PairU32ValueTypeNodeObservation = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeNodePersistentMapU32 as EmplaceUniqueMut<*const u32, *const PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>, u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>, TreeNodeNodePersistentMapU32, *const u32, *const PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>: __emplace_unique(this: *mut Self, __args: *const u32, __args_2: *const PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>) -> pair<TreeIteratorNodeU32, bool> = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeNodePersistentMapU32 as EmplaceUniqueMut<*mut u32, *mut PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>, u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>, TreeNodeNodePersistentMapU32, *mut u32, *mut PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>: __emplace_unique(this: *mut Self, __args: *mut u32, __args_2: *mut PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>) -> pair<TreeIteratorNodeU32, bool> = Self::__emplace_unique_node_persistent_map_ref);
#[cfg(feature = "v8")]
rt::forward!(TreeUint32Constant as EmplaceUniqueMut<*mut u32, *mut *mut Uint32Constant, u32, *mut Uint32Constant, TreeNodeUint32Constant, *mut u32, *mut *mut Uint32Constant>: __emplace_unique(this: *mut Self, __args: *mut u32, __args_2: *mut *mut Uint32Constant) -> PairU32ValueTypeUint32Constant = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeMovableLabel as EmplaceUniqueMut<*mut u32, *mut *mut Zone, u32, MovableLabel, TreeNodeMovableLabel, *mut u32, *mut *mut Zone>: __emplace_unique(this: *mut Self, __args: *mut u32, __args_2: *mut *mut Zone) -> PairU32ValueTypeMovableLabel = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeCompilationPriority as EmplaceUniqueString<*mut u32, *mut CompilationPriority, u32, CompilationPriority, TreeNodeCompilationPriority, *mut u32, CompilationPriority, ()>: __emplace_unique(this: *mut Self, __args: *mut u32, __args_2: *mut CompilationPriority) -> PairU32ValueTypeCompilationPriority = Self::__emplace_unique_compilation_priority);
#[cfg(feature = "unittests")]
rt::forward!(TreeBoolUsizeValueType as EmplaceUniquePiecewiseConstructT_2<usize, bool, tuple_1<*const usize>>: __emplace_unique(this: *mut Self, __args: piecewise_construct_t, __args_2: *mut tuple_1<*const usize>, __args_3: tuple_0) -> PairUsizeValueTypeBool = Self::__emplace_unique_usize_tuple);
#[cfg(feature = "unittests")]
rt::forward!(TreeBoolUsizeValueType as EmplaceUniquePiecewiseConstructTMove_3<usize, bool, tuple_1_2<*mut usize>>: __emplace_unique(this: *mut Self, __args: piecewise_construct_t, __args_2: *mut tuple_1_2<*mut usize>, __args_3: tuple_0) -> PairUsizeValueTypeBool = Self::__emplace_unique_usize_move);
#[cfg(feature = "v8")]
rt::forward!(TreeAllocationNode as EmplaceUniqueString<*mut usize, *mut unique_ptr<AllocationNode, default_delete<AllocationNode>>, usize, unique_ptr<AllocationNode, default_delete<AllocationNode>>, __tree_node<ValueTypeAllocationNode, PairUsizeConstAllocationNode>, *mut usize, unique_ptr<AllocationNode, default_delete<AllocationNode>>, ()>: __emplace_unique(this: *mut Self, __args: *mut usize, __args_2: *mut unique_ptr<AllocationNode, default_delete<AllocationNode>>) -> PairUsizeValueTypeAllocationNode = Self::__emplace_unique_allocation_node);
#[cfg(feature = "v8")]
rt::forward!(TreeU32UsizeAllocator as EmplaceUniquePiecewiseConstructT_2<usize, u32, tuple_1<*const usize>>: __emplace_unique(this: *mut Self, __args: piecewise_construct_t, __args_2: *mut tuple_1<*const usize>, __args_3: tuple_0) -> PairUsizeValueTypeU32 = Self::__emplace_unique_usize_tuple);
#[cfg(feature = "v8")]
rt::forward!(TreeUsizeUsizeValueType as EmplaceUniqueString<*mut usize, *mut usize, usize, usize, TreeNodeUsizeUsize, *mut usize, *mut usize, ()>: __emplace_unique(this: *mut Self, __args: *mut usize, __args_2: *mut usize) -> PairUsizeValueTypeUsize = Self::__emplace_unique_usize_ref);
#[cfg(feature = "unittests")]
rt::forward!(TreeUsizeMoveOnlyType as EmplaceUniqueString<*mut usize, *mut MoveOnlyType<usize>, usize, MoveOnlyType<usize>, TreeNodeUsizeMoveOnlyType, *mut usize, MoveOnlyType<usize>, ()>: __emplace_unique(this: *mut Self, __args: *mut usize, __args_2: *mut MoveOnlyType<usize>) -> pair<TreeIteratorUsizeMoveOnlyType, bool> = Self::__emplace_unique_usize_move_only_type);
#[cfg(feature = "v8")]
rt::forward!(TreeJitAllocation as EmplaceUniqueString<*mut usize, *mut JitAllocation, usize, JitAllocation, TreeNodeJitAllocation, *mut usize, JitAllocation, ()>: __emplace_unique(this: *mut Self, __args: *mut usize, __args_2: *mut JitAllocation) -> PairUsizeValueTypeJitAllocation = Self::__emplace_unique);

#[cfg(feature = "v8")]
impl<_Args0: Copy>
    EmplaceUniqueString<
        *mut usize,
        *mut *mut JitPage,
        usize,
        *mut JitPage,
        TreeNodeJitPage,
        _Args0,
        *mut *mut JitPage,
        (),
    > for TreeJitPage
{
    #[inline(always)]
    unsafe fn __emplace_unique(
        this: *mut Self,
        __args: *mut usize,
        __args_2: *mut *mut JitPage,
    ) -> PairUsizeValueTypeJitPage {
        TreeJitPage::__emplace_unique::<_Args0>(this, __args, __args_2)
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeFloat64Constant as EmplaceUniqueMut<*mut usize, *mut *mut Float64Constant, usize, *mut Float64Constant, TreeNodeFloat64Constant, *mut usize, *mut *mut Float64Constant>: __emplace_unique(this: *mut Self, __args: *mut usize, __args_2: *mut *mut Float64Constant) -> PairUsizeValueTypeFloat64Constant = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeHeapConstantUsize as EmplaceUniqueMut<*mut usize, *mut *mut HeapConstant, usize, *mut HeapConstant, TreeNodeHeapConstantUsize, *mut usize, *mut *mut HeapConstant>: __emplace_unique(this: *mut Self, __args: *mut usize, __args_2: *mut *mut HeapConstant) -> PairUsizeValueTypeHeapConstant = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeHoleyFloat64Constant as EmplaceUniqueMut<*mut usize, *mut *mut HoleyFloat64Constant, usize, *mut HoleyFloat64Constant, TreeNodeHoleyFloat64Constant, *mut usize, *mut *mut HoleyFloat64Constant>: __emplace_unique(this: *mut Self, __args: *mut usize, __args_2: *mut *mut HoleyFloat64Constant) -> PairUsizeValueTypeHoleyFloat64Constant = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeWasmCompileControls as EmplaceUniquePiecewiseConstructT_2<*mut Isolate, WasmCompileControls, tuple_1<*const *mut Isolate>>: __emplace_unique(this: *mut Self, __args: piecewise_construct_t, __args_2: *mut tuple_1<*const *mut Isolate>, __args_3: tuple_0) -> PairIsolateTreeIteratorWasmCompileControls = Self::__emplace_unique_isolate_tuple);
#[cfg(feature = "unittests")]
rt::forward!(TreeI32UseCounterFeature as EmplaceUniquePiecewiseConstructT_3<UseCounterFeature, i32, tuple_1<*const UseCounterFeature>>: __emplace_unique(this: *mut Self, __args: piecewise_construct_t, __args_2: *mut tuple_1<*const UseCounterFeature>, __args_3: tuple_0) -> PairUseCounterFeatureValueType = Self::__emplace_unique_use_counter_feature);

#[cfg(feature = "v8")]
impl<T: Copy>
    EmplaceUniqueMut<*mut Vector<u32>, *mut *mut Tree, ConstVector<u32>, *mut Tree, TreeNodeTree, Vector<u32>, *mut T>
    for TreeTree
{
    #[inline(always)]
    unsafe fn __emplace_unique(
        this: *mut Self,
        __args: *mut Vector<u32>,
        __args_2: *mut *mut Tree,
    ) -> pair<TreeIteratorTree, bool> {
        TreeTree::__emplace_unique::<T>(this, __args, __args_2)
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeHeadAndTailIsolate as EmplaceUniqueIsolate<*mut isolate::Isolate, HeadAndTail, TreeNodeHeadAndTailIsolate, *const pair<*mut isolate::Isolate, HeadAndTail>>: __emplace_unique(this: *mut Self, __args: *const pair<*mut isolate::Isolate, HeadAndTail>) -> PairIsolateTreeIteratorHeadAndTail = Self::__emplace_unique_isolate_value_type_isolate);
#[cfg(feature = "unittests")]
rt::forward!(TreeI32MachineRepresentation as EmplaceUniqueString<*mut MachineRepresentation, *const i32, MachineRepresentation, i32, TreeNodeI32MachineRepresentation, MachineRepresentation, *const i32, ()>: __emplace_unique(this: *mut Self, __args: *mut MachineRepresentation, __args_2: *const i32) -> PairMachineRepresentationValueTypeI32 = Self::__emplace_unique_i32_machine_representation);
#[cfg(feature = "unittests")]
rt::forward!(TreeAllocatedOperandVector as EmplaceUniqueString<*mut MachineRepresentation, *mut vector<AllocatedOperand, allocator<AllocatedOperand>>, MachineRepresentation, vector<AllocatedOperand, allocator<AllocatedOperand>>, __tree_node<ValueTypeAllocatedOperand, PairMachineRepresentationConstAllocatedOperand>, *mut MachineRepresentation, vector<AllocatedOperand, allocator<AllocatedOperand>>, ()>: __emplace_unique(this: *mut Self, __args: *mut MachineRepresentation, __args_2: *mut vector<AllocatedOperand, allocator<AllocatedOperand>>) -> PairMachineRepresentationValueTypeAllocatedOperand = Self::__emplace_unique_allocated_operand);
#[cfg(feature = "unittests")]
rt::forward!(TreeConstantOperand as EmplaceUniqueString<*mut MachineRepresentation, *mut vector<ConstantOperand, allocator<ConstantOperand>>, MachineRepresentation, vector<ConstantOperand, allocator<ConstantOperand>>, __tree_node<ValueTypeConstantOperand, PairMachineRepresentationConstConstantOperand>, *mut MachineRepresentation, vector<ConstantOperand, allocator<ConstantOperand>>, ()>: __emplace_unique(this: *mut Self, __args: *mut MachineRepresentation, __args_2: *mut vector<ConstantOperand, allocator<ConstantOperand>>) -> PairMachineRepresentationValueTypeConstantOperand = Self::__emplace_unique_constant_operand);
#[cfg(feature = "v8")]
rt::forward!(TreeRootConstant as EmplaceUniqueMut<*mut RootIndex, *mut *mut RootConstant, RootIndex, *mut RootConstant, TreeNodeRootConstant, *mut RootIndex, *mut *mut RootConstant>: __emplace_unique(this: *mut Self, __args: *mut RootIndex, __args_2: *mut *mut RootConstant) -> PairRootIndex = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeU32Smi as EmplaceUniquePiecewiseConstructT<TaggedSmi, u32, TreeNodeU32Smi, tuple_1<*const TaggedSmi>>: __emplace_unique(this: *mut Self, __args: *const piecewise_construct_t, __args_2: *mut tuple_1<*const TaggedSmi>, __args_3: *mut tuple_0) -> PairSmiValueType = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeU32Smi as EmplaceUniqueMut<*mut TaggedSmi, *mut u32, TaggedSmi, u32, TreeNodeU32Smi, *mut TaggedSmi, u32>: __emplace_unique(this: *mut Self, __args: *mut TaggedSmi, __args_2: *mut u32) -> PairSmiValueType = Self::__emplace_unique_u32);
#[cfg(feature = "v8")]
rt::forward!(TreeAstNodeSourceRanges as EmplaceUniqueMut<*mut *mut BinaryOperation, *mut *mut BinaryOperationSourceRanges, *mut ZoneObject, *mut AstNodeSourceRanges, TreeNodeAstNodeSourceRanges, *mut *mut BinaryOperation, *mut *mut BinaryOperationSourceRanges>: __emplace_unique(this: *mut Self, __args: *mut *mut BinaryOperation, __args_2: *mut *mut BinaryOperationSourceRanges) -> PairZoneObject = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeAstNodeSourceRanges as EmplaceUniqueMut<*mut *mut ast::Block, *mut *mut BlockSourceRanges, *mut ZoneObject, *mut AstNodeSourceRanges, TreeNodeAstNodeSourceRanges, *mut *mut ast::Block, *mut *mut BlockSourceRanges>: __emplace_unique(this: *mut Self, __args: *mut *mut ast::Block, __args_2: *mut *mut BlockSourceRanges) -> PairZoneObject = Self::__emplace_unique_block_source_ranges);
#[cfg(feature = "v8")]
rt::forward!(TreeAstNodeSourceRanges as EmplaceUniqueMut<*mut *mut CaseClause, *mut *mut CaseClauseSourceRanges, *mut ZoneObject, *mut AstNodeSourceRanges, TreeNodeAstNodeSourceRanges, *mut *mut CaseClause, *mut *mut CaseClauseSourceRanges>: __emplace_unique(this: *mut Self, __args: *mut *mut CaseClause, __args_2: *mut *mut CaseClauseSourceRanges) -> PairZoneObject = Self::__emplace_unique_case_clause_source_ranges);
#[cfg(feature = "v8")]
rt::forward!(TreeAstNodeSourceRanges as EmplaceUniqueMut<*mut *mut Conditional, *mut *mut ConditionalSourceRanges, *mut ZoneObject, *mut AstNodeSourceRanges, TreeNodeAstNodeSourceRanges, *mut *mut Conditional, *mut *mut ConditionalSourceRanges>: __emplace_unique(this: *mut Self, __args: *mut *mut Conditional, __args_2: *mut *mut ConditionalSourceRanges) -> PairZoneObject = Self::__emplace_unique_conditional_source_ranges);
#[cfg(feature = "v8")]
rt::forward!(TreeAstNodeSourceRanges as EmplaceUniqueMut<*mut *mut ConditionalChain, *mut *mut ConditionalChainSourceRanges, *mut ZoneObject, *mut AstNodeSourceRanges, TreeNodeAstNodeSourceRanges, *mut *mut ConditionalChain, *mut *mut ConditionalChainSourceRanges>: __emplace_unique(this: *mut Self, __args: *mut *mut ConditionalChain, __args_2: *mut *mut ConditionalChainSourceRanges) -> PairZoneObject = Self::__emplace_unique_conditional_chain_source_ranges);
#[cfg(feature = "v8")]
rt::forward!(TreeAstNodeSourceRanges as EmplaceUniqueMut<*mut *mut Expression, *mut *mut ExpressionSourceRanges, *mut ZoneObject, *mut AstNodeSourceRanges, TreeNodeAstNodeSourceRanges, *mut *mut Expression, *mut *mut ExpressionSourceRanges>: __emplace_unique(this: *mut Self, __args: *mut *mut Expression, __args_2: *mut *mut ExpressionSourceRanges) -> PairZoneObject = Self::__emplace_unique_expression_source_ranges);
#[cfg(feature = "v8")]
rt::forward!(TreeAstNodeSourceRanges as EmplaceUniqueMut<*mut *mut FunctionLiteral, *mut *mut FunctionLiteralSourceRanges, *mut ZoneObject, *mut AstNodeSourceRanges, TreeNodeAstNodeSourceRanges, *mut *mut FunctionLiteral, *mut *mut FunctionLiteralSourceRanges>: __emplace_unique(this: *mut Self, __args: *mut *mut FunctionLiteral, __args_2: *mut *mut FunctionLiteralSourceRanges) -> PairZoneObject = Self::__emplace_unique_function_literal_source_ranges);
#[cfg(feature = "v8")]
rt::forward!(TreeAstNodeSourceRanges as EmplaceUniqueMut<*mut *mut IfStatement, *mut *mut IfStatementSourceRanges, *mut ZoneObject, *mut AstNodeSourceRanges, TreeNodeAstNodeSourceRanges, *mut *mut IfStatement, *mut *mut IfStatementSourceRanges>: __emplace_unique(this: *mut Self, __args: *mut *mut IfStatement, __args_2: *mut *mut IfStatementSourceRanges) -> PairZoneObject = Self::__emplace_unique_if_statement_source_ranges);
#[cfg(feature = "v8")]
rt::forward!(TreeAstNodeSourceRanges as EmplaceUniqueMut<*mut *mut IterationStatement, *mut *mut IterationStatementSourceRanges, *mut ZoneObject, *mut AstNodeSourceRanges, TreeNodeAstNodeSourceRanges, *mut *mut IterationStatement, *mut *mut IterationStatementSourceRanges>: __emplace_unique(this: *mut Self, __args: *mut *mut IterationStatement, __args_2: *mut *mut IterationStatementSourceRanges) -> PairZoneObject = Self::__emplace_unique_iteration_statement_source_ranges);
#[cfg(feature = "v8")]
rt::forward!(TreeAstNodeSourceRanges as EmplaceUniqueMut<*mut *mut JumpStatement, *mut *mut JumpStatementSourceRanges, *mut ZoneObject, *mut AstNodeSourceRanges, TreeNodeAstNodeSourceRanges, *mut *mut JumpStatement, *mut *mut JumpStatementSourceRanges>: __emplace_unique(this: *mut Self, __args: *mut *mut JumpStatement, __args_2: *mut *mut JumpStatementSourceRanges) -> PairZoneObject = Self::__emplace_unique_jump_statement_source_ranges);
#[cfg(feature = "v8")]
rt::forward!(TreeAstNodeSourceRanges as EmplaceUniqueMut<*mut *mut NaryOperation, *mut *mut NaryOperationSourceRanges, *mut ZoneObject, *mut AstNodeSourceRanges, TreeNodeAstNodeSourceRanges, *mut *mut NaryOperation, *mut *mut NaryOperationSourceRanges>: __emplace_unique(this: *mut Self, __args: *mut *mut NaryOperation, __args_2: *mut *mut NaryOperationSourceRanges) -> PairZoneObject = Self::__emplace_unique_nary_operation_source_ranges);
#[cfg(feature = "v8")]
rt::forward!(TreeAstNodeSourceRanges as EmplaceUniqueMut<*mut *mut Suspend, *mut *mut SuspendSourceRanges, *mut ZoneObject, *mut AstNodeSourceRanges, TreeNodeAstNodeSourceRanges, *mut *mut Suspend, *mut *mut SuspendSourceRanges>: __emplace_unique(this: *mut Self, __args: *mut *mut Suspend, __args_2: *mut *mut SuspendSourceRanges) -> PairZoneObject = Self::__emplace_unique_suspend_source_ranges);
#[cfg(feature = "v8")]
rt::forward!(TreeAstNodeSourceRanges as EmplaceUniqueMut<*mut *mut SwitchStatement, *mut *mut SwitchStatementSourceRanges, *mut ZoneObject, *mut AstNodeSourceRanges, TreeNodeAstNodeSourceRanges, *mut *mut SwitchStatement, *mut *mut SwitchStatementSourceRanges>: __emplace_unique(this: *mut Self, __args: *mut *mut SwitchStatement, __args_2: *mut *mut SwitchStatementSourceRanges) -> PairZoneObject = Self::__emplace_unique_switch_statement_source_ranges);
#[cfg(feature = "v8")]
rt::forward!(TreeAstNodeSourceRanges as EmplaceUniqueMut<*mut *mut Throw, *mut *mut ThrowSourceRanges, *mut ZoneObject, *mut AstNodeSourceRanges, TreeNodeAstNodeSourceRanges, *mut *mut Throw, *mut *mut ThrowSourceRanges>: __emplace_unique(this: *mut Self, __args: *mut *mut Throw, __args_2: *mut *mut ThrowSourceRanges) -> PairZoneObject = Self::__emplace_unique_throw_source_ranges);
#[cfg(feature = "v8")]
rt::forward!(TreeAstNodeSourceRanges as EmplaceUniqueMut<*mut *mut TryCatchStatement, *mut *mut TryCatchStatementSourceRanges, *mut ZoneObject, *mut AstNodeSourceRanges, TreeNodeAstNodeSourceRanges, *mut *mut TryCatchStatement, *mut *mut TryCatchStatementSourceRanges>: __emplace_unique(this: *mut Self, __args: *mut *mut TryCatchStatement, __args_2: *mut *mut TryCatchStatementSourceRanges) -> PairZoneObject = Self::__emplace_unique_try_catch_statement_source_ranges);
#[cfg(feature = "v8")]
rt::forward!(TreeAstNodeSourceRanges as EmplaceUniqueMut<*mut *mut TryFinallyStatement, *mut *mut TryFinallyStatementSourceRanges, *mut ZoneObject, *mut AstNodeSourceRanges, TreeNodeAstNodeSourceRanges, *mut *mut TryFinallyStatement, *mut *mut TryFinallyStatementSourceRanges>: __emplace_unique(this: *mut Self, __args: *mut *mut TryFinallyStatement, __args_2: *mut *mut TryFinallyStatementSourceRanges) -> PairZoneObject = Self::__emplace_unique_try_finally_statement_source_ranges);
#[cfg(feature = "v8")]
rt::forward!(TreeMigrateMovesDummy as map::EmplaceUnique<MoveKey, MigrateMovesDummy, TreeNodeMigrateMovesDummy>: __emplace_unique(this: *mut Self, __args: *mut pair<MoveKey, MigrateMovesDummy>) -> PairMoveKeyMigrateMovesDummy = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeMigrateMovesDummy as EmplaceUniqueMut<*mut MoveKey, *mut MigrateMovesDummy, MoveKey, MigrateMovesDummy, TreeNodeMigrateMovesDummy, *mut MoveKey, MigrateMovesDummy>: __emplace_unique(this: *mut Self, __args: *mut MoveKey, __args_2: *mut MigrateMovesDummy) -> PairMoveKeyMigrateMovesDummy = Self::__emplace_unique_migrate_moves_dummy);
#[cfg(feature = "v8")]
rt::forward!(TreeUsizeMoveKey as map::EmplaceUnique<MoveKey, usize, TreeNodeUsizeMoveKey>: __emplace_unique(this: *mut Self, __args: *mut pair<MoveKey, usize>) -> PairMoveKeyUsize = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeUsizeMoveKey as EmplaceUniqueMut<*mut MoveKey, *mut i32, MoveKey, usize, TreeNodeUsizeMoveKey, *mut MoveKey, i32>: __emplace_unique(this: *mut Self, __args: *mut MoveKey, __args_2: *mut i32) -> PairMoveKeyUsize = Self::__emplace_unique_i32_move_key);
#[cfg(feature = "v8")]
rt::forward!(TreeNodeBasicBlock_2 as EmplaceUniquePiecewiseConstructT<*mut BasicBlock, *mut Node, TreeNodeNodeBasicBlock, tuple_1<*const *mut BasicBlock>>: __emplace_unique(this: *mut Self, __args: *const piecewise_construct_t, __args_2: *mut tuple_1<*const *mut BasicBlock>, __args_3: *mut tuple_0) -> PairBasicBlockValueType = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeNodeVector as EmplaceUniquePiecewiseConstructTCodeAssemblerVariableImpl<vector<*mut Node, allocator<*mut Node>>>: __emplace_unique(this: *mut Self, __args: *const piecewise_construct_t, __args_2: *mut tuple_1<*const *mut CodeAssemblerVariableImpl>, __args_3: *mut tuple_0) -> PairCodeAssemblerVariableImplValueTypeVector = Self::__emplace_unique_code_assembler_variable_impl);
#[cfg(feature = "v8")]
rt::forward!(TreeNodeCodeAssemblerVariableImpl as EmplaceUniquePiecewiseConstructTCodeAssemblerVariableImpl<*mut Node>: __emplace_unique(this: *mut Self, __args: *const piecewise_construct_t, __args_2: *mut tuple_1<*const *mut CodeAssemblerVariableImpl>, __args_3: *mut tuple_0) -> PairCodeAssemblerVariableImplValueType = Self::__emplace_unique_code_assembler_variable_impl);
#[cfg(feature = "v8")]
rt::forward!(TreeHeapConstantHeapObjectRef as EmplaceUniqueMut<*mut HeapObjectRef, *mut *mut HeapConstant, HeapObjectRef, *mut HeapConstant, TreeNodeHeapConstantHeapObjectRef, *mut HeapObjectRef, *mut *mut HeapConstant>: __emplace_unique(this: *mut Self, __args: *mut HeapObjectRef, __args_2: *mut *mut HeapConstant) -> PairHeapObjectRefHeapConstant = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeTrustedConstant as EmplaceUniqueMut<*mut HeapObjectRef, *mut *mut TrustedConstant, HeapObjectRef, *mut TrustedConstant, TreeNodeTrustedConstant, *mut HeapObjectRef, *mut *mut TrustedConstant>: __emplace_unique(this: *mut Self, __args: *mut HeapObjectRef, __args_2: *mut *mut TrustedConstant) -> PairHeapObjectRefTrustedConstant = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeUsePosition as EmplaceUniqueAstRawString<*mut InstructionOperand, *mut UsePosition, *mut UsePosition, pair<*mut InstructionOperand, *mut UsePosition>>: __emplace_unique(this: *mut Self, __args: *mut pair<*mut InstructionOperand, *mut UsePosition>) -> PairInstructionOperandPtr = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeI32InstructionOperand as EmplaceUniqueAstRawString<InstructionOperand, i32, i32, pair<InstructionOperand, i32>>: __emplace_unique(this: *mut Self, __args: *mut pair<InstructionOperand, i32>) -> PairInstructionOperandValueTypeI32 = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeAssessment as EmplaceUniquePiecewiseConstructT<InstructionOperand, *mut Assessment, TreeNodeAssessment, tuple_1<*const InstructionOperand>>: __emplace_unique(this: *mut Self, __args: *const piecewise_construct_t, __args_2: *mut tuple_1<*const InstructionOperand>, __args_3: *mut tuple_0) -> PairInstructionOperandValueTypeAssessment = Self::__emplace_unique_instruction_operand_tuple);
#[cfg(feature = "v8")]
rt::forward!(TreeAssessment as EmplaceUniqueAstRawString<InstructionOperand, *mut Assessment, *mut Assessment, pair<InstructionOperand, *mut Assessment>>: __emplace_unique(this: *mut Self, __args: *mut pair<InstructionOperand, *mut Assessment>) -> PairInstructionOperandValueTypeAssessment = Self::__emplace_unique_instruction_operand_value_type);
#[cfg(feature = "v8")]
rt::forward!(TreeAssessment as EmplaceUniqueAstRawString<InstructionOperand, *mut FinalAssessment, *mut Assessment, pair<InstructionOperand, *mut FinalAssessment>>: __emplace_unique(this: *mut Self, __args: *mut pair<InstructionOperand, *mut FinalAssessment>) -> PairInstructionOperandValueTypeAssessment = Self::__emplace_unique_instruction_operand_value_type_2);
#[cfg(feature = "v8")]
rt::forward!(TreeAssessment as EmplaceUniqueAstRawString<InstructionOperand, *mut PendingAssessment, *mut Assessment, pair<InstructionOperand, *mut PendingAssessment>>: __emplace_unique(this: *mut Self, __args: *mut pair<InstructionOperand, *mut PendingAssessment>) -> PairInstructionOperandValueTypeAssessment = Self::__emplace_unique_instruction_operand_value_type_3);
#[cfg(feature = "v8")]
rt::forward!(TreeMapRefZoneVector as map::EmplaceUnique<MapRef, ZoneVector<MapRef>, TreeNodeMapRefZoneVector>: __emplace_unique(this: *mut Self, __args: *mut pair<MapRef, ZoneVector<MapRef>>) -> pair<TreeIteratorMapRefZoneVector, bool> = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeMapRefZoneCompactSet as EmplaceUniquePiecewiseConstructT<*mut Node, ZoneCompactSet<MapRef>, TreeNodeMapRefZoneCompactSet, tuple_1<*const *mut Node>>: __emplace_unique(this: *mut Self, __args: *const piecewise_construct_t, __args_2: *mut tuple_1<*const *mut Node>, __args_3: *mut tuple_0) -> pair<TreeIteratorMapRefZoneCompactSet, bool> = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeMapRefZoneCompactSet as EmplaceUniqueAstRawString<*mut Node, ZoneCompactSet<MapRef>, ZoneCompactSet<MapRef>, pair<*mut Node, ZoneCompactSet<MapRef>>>: __emplace_unique(this: *mut Self, __args: *mut pair<*mut Node, ZoneCompactSet<MapRef>>) -> pair<TreeIteratorMapRefZoneCompactSet, bool> = Self::__emplace_unique_node_value_type_map_ref);
#[cfg(feature = "v8")]
rt::forward!(TreeMapRefZoneCompactSet as EmplaceUniqueAstRawString<*mut Node, ZoneCompactSet<MapRef>, ZoneCompactSet<MapRef>, *mut pair<*mut Node, ZoneCompactSet<MapRef>>>: __emplace_unique(this: *mut Self, __args: *mut pair<*mut Node, ZoneCompactSet<MapRef>>) -> pair<TreeIteratorMapRefZoneCompactSet, bool> = Self::__emplace_unique_node_value_type_map_ref_ref);
#[cfg(feature = "v8")]
rt::forward!(TreeNodeVector_2 as map::EmplaceUnique<*mut Node, NodeVector, TreeNodeNodeVector>: __emplace_unique(this: *mut Self, __args: *mut pair<*mut Node, NodeVector>) -> PairNodeValueTypeNodeVector = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeFieldInfo as EmplaceUniqueMut<*mut *mut Node, *mut CsaLoadEliminationFieldInfo, *mut Node, CsaLoadEliminationFieldInfo, TreeNodeFieldInfo, *mut *mut Node, *mut CsaLoadEliminationFieldInfo>: __emplace_unique(this: *mut Self, __args: *mut *mut Node, __args_2: *mut CsaLoadEliminationFieldInfo) -> PairNodeValueTypeFieldInfo = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeFieldInfo as EmplaceUniqueMut<*const *mut Node, *const CsaLoadEliminationFieldInfo, *mut Node, CsaLoadEliminationFieldInfo, TreeNodeFieldInfo, *const *mut Node, *const CsaLoadEliminationFieldInfo>: __emplace_unique(this: *mut Self, __args: *const *mut Node, __args_2: *const CsaLoadEliminationFieldInfo) -> PairNodeValueTypeFieldInfo = Self::__emplace_unique_field_info);
#[cfg(feature = "v8")]
rt::forward!(TreeFieldInfo_2 as EmplaceUniquePiecewiseConstructT<*mut Node, LoadEliminationFieldInfo, TreeNodeFieldInfo_2, tuple_1<*const *mut Node>>: __emplace_unique(this: *mut Self, __args: *const piecewise_construct_t, __args_2: *mut tuple_1<*const *mut Node>, __args_3: *mut tuple_0) -> PairNodeValueTypeFieldInfo_2 = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeFieldInfo_2 as EmplaceUniqueAstRawString<*mut Node, LoadEliminationFieldInfo, LoadEliminationFieldInfo, pair<*mut Node, LoadEliminationFieldInfo>>: __emplace_unique(this: *mut Self, __args: *mut pair<*mut Node, LoadEliminationFieldInfo>) -> PairNodeValueTypeFieldInfo_2 = Self::__emplace_unique_node_value_type_node_move);
#[cfg(feature = "v8")]
rt::forward!(TreeFieldInfo_2 as EmplaceUniqueAstRawString<*mut Node, LoadEliminationFieldInfo, LoadEliminationFieldInfo, *mut pair<*mut Node, LoadEliminationFieldInfo>>: __emplace_unique(this: *mut Self, __args: *mut pair<*mut Node, LoadEliminationFieldInfo>) -> PairNodeValueTypeFieldInfo_2 = Self::__emplace_unique_node_value_type_node_ref);
#[cfg(feature = "v8")]
rt::forward!(TreeNodePersistentMapNodeFieldInfo as EmplaceUniqueMut<*mut *mut Node, *mut PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>, *mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>, TreeNodeNodePersistentMapNodeFieldInfo, *mut *mut Node, *mut PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>: __emplace_unique(this: *mut Self, __args: *mut *mut Node, __args_2: *mut PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>) -> pair<TreeIteratorNodeNode, bool> = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeNodePersistentMapNodeFieldInfo as EmplaceUniqueMut<*const *mut Node, *const PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>, *mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>, TreeNodeNodePersistentMapNodeFieldInfo, *const *mut Node, *const PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>: __emplace_unique(this: *mut Self, __args: *const *mut Node, __args_2: *const PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>) -> pair<TreeIteratorNodeNode, bool> = Self::__emplace_unique_node_persistent_map);
#[cfg(feature = "v8")]
rt::forward!(TreeFieldOrElementValue as EmplaceUniqueMut<*mut *mut Node, *mut FieldOrElementValue, *mut Node, FieldOrElementValue, TreeNodeFieldOrElementValue, *mut *mut Node, *mut FieldOrElementValue>: __emplace_unique(this: *mut Self, __args: *mut *mut Node, __args_2: *mut FieldOrElementValue) -> PairNodeValueTypeFieldOrElementValue = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeFieldOrElementValue as EmplaceUniqueMut<*const *mut Node, *const FieldOrElementValue, *mut Node, FieldOrElementValue, TreeNodeFieldOrElementValue, *const *mut Node, *const FieldOrElementValue>: __emplace_unique(this: *mut Self, __args: *const *mut Node, __args_2: *const FieldOrElementValue) -> PairNodeValueTypeFieldOrElementValue = Self::__emplace_unique_field_or_element_value);
#[cfg(feature = "v8")]
rt::forward!(TreeBlockAssessments as EmplaceUniquePiecewiseConstructT<RpoNumber, *mut BlockAssessments, TreeNodeBlockAssessments, tuple_1<*const RpoNumber>>: __emplace_unique(this: *mut Self, __args: *const piecewise_construct_t, __args_2: *mut tuple_1<*const RpoNumber>, __args_3: *mut tuple_0) -> PairRpoNumberValueTypeBlockAssessments = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeBlockAssessments as EmplaceUniquePiecewiseConstructTMove<RpoNumber, *mut BlockAssessments, TreeNodeBlockAssessments, tuple_1_2<*mut RpoNumber>>: __emplace_unique(this: *mut Self, __args: *const piecewise_construct_t, __args_2: *mut tuple_1_2<*mut RpoNumber>, __args_3: *mut tuple_0) -> PairRpoNumberValueTypeBlockAssessments = Self::__emplace_unique_rpo_number);
#[cfg(feature = "v8")]
rt::forward!(TreeChooseOneOfTwoPredecessorStatesDummy as map::EmplaceUnique<*mut TopLevelLiveRange, ChooseOneOfTwoPredecessorStatesDummy, TreeNodeChooseOneOfTwoPredecessorStatesDummy>: __emplace_unique(this: *mut Self, __args: *mut pair<*mut TopLevelLiveRange, ChooseOneOfTwoPredecessorStatesDummy>) -> PairTopLevelLiveRangeChooseOneOfTwoPredecessorStatesDummy = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeChooseOneOfTwoPredecessorStatesDummy as EmplaceUniqueMut<*mut *mut TopLevelLiveRange, *mut ChooseOneOfTwoPredecessorStatesDummy, *mut TopLevelLiveRange, ChooseOneOfTwoPredecessorStatesDummy, TreeNodeChooseOneOfTwoPredecessorStatesDummy, *mut *mut TopLevelLiveRange, ChooseOneOfTwoPredecessorStatesDummy>: __emplace_unique(this: *mut Self, __args: *mut *mut TopLevelLiveRange, __args_2: *mut ChooseOneOfTwoPredecessorStatesDummy) -> PairTopLevelLiveRangeChooseOneOfTwoPredecessorStatesDummy = Self::__emplace_unique_choose_one_of_two_predecessor_states_dummy);
#[cfg(feature = "v8")]
rt::forward!(TreeComputeStateFromManyPredecessorsVote as EmplaceUniquePiecewiseConstructTCapture<*mut TopLevelLiveRange, i32, ComputeStateFromManyPredecessorsVote, TreeNodeComputeStateFromManyPredecessorsVote, tuple_1<*const *mut TopLevelLiveRange>, tuple_1_2<*mut i32>>: __emplace_unique(this: *mut Self, __args: *const piecewise_construct_t, __args_2: *mut tuple_1<*const *mut TopLevelLiveRange>, __args_3: *mut tuple_1_2<*mut i32>) -> PairTopLevelLiveRangeComputeStateFromManyPredecessorsVote = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeComputeStateFromManyPredecessorsVote as map::EmplaceUnique<*mut TopLevelLiveRange, ComputeStateFromManyPredecessorsVote, TreeNodeComputeStateFromManyPredecessorsVote>: __emplace_unique(this: *mut Self, __args: *mut pair<*mut TopLevelLiveRange, ComputeStateFromManyPredecessorsVote>) -> PairTopLevelLiveRangeComputeStateFromManyPredecessorsVote = Self::__emplace_unique_top_level_live_range);
#[cfg(feature = "v8")]
rt::forward!(TreeI32TopLevelLiveRange as map::EmplaceUnique<*mut TopLevelLiveRange, i32, TreeNodeI32TopLevelLiveRange>: __emplace_unique(this: *mut Self, __args: *mut pair<*mut TopLevelLiveRange, i32>) -> PairTopLevelLiveRangeI32 = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeI32TopLevelLiveRange as EmplaceUniqueMut<*mut *mut TopLevelLiveRange, *mut i32, *mut TopLevelLiveRange, i32, TreeNodeI32TopLevelLiveRange, *mut TopLevelLiveRange, i32>: __emplace_unique(this: *mut Self, __args: *mut *mut TopLevelLiveRange, __args_2: *mut i32) -> PairTopLevelLiveRangeI32 = Self::__emplace_unique_i32_top_level_live_range);
#[cfg(feature = "v8")]
rt::forward!(TreeI32TopLevelLiveRange as EmplaceUniqueMut<*const *mut TopLevelLiveRange, *mut i32, *mut TopLevelLiveRange, i32, TreeNodeI32TopLevelLiveRange, *const *mut TopLevelLiveRange, *mut i32>: __emplace_unique(this: *mut Self, __args: *const *mut TopLevelLiveRange, __args_2: *mut i32) -> PairTopLevelLiveRangeI32 = Self::__emplace_unique_i32_ref);
#[cfg(feature = "v8")]
rt::forward!(TreeAllocatedOperandPtr as EmplaceUniqueMut<*mut *mut TopLevelLiveRange, *mut *mut AllocatedOperand, *mut TopLevelLiveRange, *mut AllocatedOperand, TreeNodeAllocatedOperand, *mut *mut TopLevelLiveRange, *mut *mut AllocatedOperand>: __emplace_unique(this: *mut Self, __args: *mut *mut TopLevelLiveRange, __args_2: *mut *mut AllocatedOperand) -> PairTopLevelLiveRangeAllocatedOperand = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeNodeVariable as EmplaceUniqueMut<*const Variable, *const *mut Node, Variable, *mut Node, TreeNodeNodeVariable, *const Variable, *const *mut Node>: __emplace_unique(this: *mut Self, __args: *const Variable, __args_2: *const *mut Node) -> PairVariableValueType = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeNodeVariable as EmplaceUniqueMut<*mut Variable, *mut *mut Node, Variable, *mut Node, TreeNodeNodeVariable, *mut Variable, *mut *mut Node>: __emplace_unique(this: *mut Self, __args: *mut Variable, __args_2: *mut *mut Node) -> PairVariableValueType = Self::__emplace_unique_node_ref);
#[cfg(feature = "unittests")]
rt::forward!(TreeInterpreterStateKey as EmplaceUniquePiecewiseConstructTMove_2<InterpreterStateKey, tuple_1_2<*mut InterpreterStateKey>>: __emplace_unique(this: *mut Self, __args: piecewise_construct_t, __args_2: *mut tuple_1_2<*mut InterpreterStateKey>, __args_3: tuple_0) -> PairInterpreterStateKey = Self::__emplace_unique_interpreter_state_key);
#[cfg(feature = "v8")]
rt::forward!(TreeUsizeOpIndex as EmplaceUniquePiecewiseConstructT<OpIndex, usize, TreeNodeUsizeOpIndex, tuple_1<*const OpIndex>>: __emplace_unique(this: *mut Self, __args: *const piecewise_construct_t, __args_2: *mut tuple_1<*const OpIndex>, __args_3: *mut tuple_0) -> PairOpIndexValueTypeUsize = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeUsizeOpIndex as map::EmplaceUnique<OpIndex, usize, TreeNodeUsizeOpIndex>: __emplace_unique(this: *mut Self, __args: *mut pair<OpIndex, usize>) -> PairOpIndexValueTypeUsize = Self::__emplace_unique_op_index);
#[cfg(feature = "v8")]
rt::forward!(TreeOpIndexPair as EmplaceUniqueIsolate<OpIndex, OpIndex, TreeNodeOpIndex, *const pair<OpIndex, OpIndex>>: __emplace_unique(this: *mut Self, __args: *const pair<OpIndex, OpIndex>) -> PairOpIndexValueTypeOpIndex = Self::__emplace_unique_op_index_value_type);
#[cfg(feature = "v8")]
rt::forward!(TreeOpIndexPair as EmplaceUniquePiecewiseConstructT_4<OpIndex, tuple_1<*const OpIndex>>: __emplace_unique(this: *mut Self, __args: piecewise_construct_t, __args_2: *mut tuple_1<*const OpIndex>, __args_3: tuple_0) -> PairOpIndexValueTypeOpIndex = Self::__emplace_unique_op_index_tuple);
#[cfg(feature = "v8")]
rt::forward!(TreeInlinedAllocationSmallZoneVector as EmplaceUniquePiecewiseConstructTCapture<*mut InlinedAllocation, *mut Zone, SmallZoneVector<*mut InlinedAllocation, 2>, TreeNodeInlinedAllocation, tuple_1<*const *mut InlinedAllocation>, tuple_1_2<*mut *mut Zone>>: __emplace_unique(this: *mut Self, __args: *const piecewise_construct_t, __args_2: *mut tuple_1<*const *mut InlinedAllocation>, __args_3: *mut tuple_1_2<*mut *mut Zone>) -> pair<TreeIteratorInlinedAllocation, bool> = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeInlinedAllocationSmallZoneVector as EmplaceUniqueMut<*mut *mut InlinedAllocation, *mut *mut Zone, *mut InlinedAllocation, SmallZoneVector<*mut InlinedAllocation, 2>, TreeNodeInlinedAllocation, *mut *mut InlinedAllocation, *mut Zone>: __emplace_unique(this: *mut Self, __args: *mut *mut InlinedAllocation, __args_2: *mut *mut Zone) -> pair<TreeIteratorInlinedAllocation, bool> = Self::__emplace_unique_zone);
#[cfg(feature = "v8")]
rt::forward!(TreeBoundsCheckInfo as map::EmplaceUnique<*mut ValueNode, BoundsCheckInfo, TreeNodeBoundsCheckInfo>: __emplace_unique(this: *mut Self, __args: *mut pair<*mut ValueNode, BoundsCheckInfo>) -> PairValueNodeValueTypeBoundsCheckInfo = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeNodeUse as EmplaceUniqueString<*mut *mut ValueNode, *mut LiveRangeAndNextUseProcessorNodeUse, *mut ValueNode, LiveRangeAndNextUseProcessorNodeUse, TreeNodeNodeUse, *mut *mut ValueNode, LiveRangeAndNextUseProcessorNodeUse, ()>: __emplace_unique(this: *mut Self, __args: *mut *mut ValueNode, __args_2: *mut LiveRangeAndNextUseProcessorNodeUse) -> PairValueNodeValueTypeNodeUse = Self::__emplace_unique_node_use);

#[cfg(feature = "v8")]
impl<T: Copy, const N: i32>
    EmplaceUniquePiecewiseConstructTCapture<
        *mut Capture,
        *mut ZoneList<i32>,
        *mut ZoneList<i32>,
        TreeNodeI32ZoneList,
        tuple_1<*const *mut Capture>,
        tuple_1_2<*mut *mut ZoneList<i32>>,
    >
    for __tree_2<
        __value_type<*mut Capture, *mut ZoneList<i32>>,
        __map_value_compare<*mut Capture, pair<*mut Capture, *mut ZoneList<i32>>, CaptureNameLess<T, N>>,
        ZoneAllocator<pair<*mut Capture, *mut ZoneList<i32>>>,
        ZoneAllocator<TreeNodeI32ZoneList>,
    >
{
    #[inline(always)]
    unsafe fn __emplace_unique(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const *mut Capture>,
        __args_3: *mut tuple_1_2<*mut *mut ZoneList<i32>>,
    ) -> pair<TreeIteratorI32ZoneList, bool> {
        __tree_2::<
            __value_type<*mut Capture, *mut ZoneList<i32>>,
            __map_value_compare<*mut Capture, pair<*mut Capture, *mut ZoneList<i32>>, CaptureNameLess<T, N>>,
            ZoneAllocator<pair<*mut Capture, *mut ZoneList<i32>>>,
            ZoneAllocator<TreeNodeI32ZoneList>,
        >::__emplace_unique(this, __args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeNativeModuleWeakPtr as EmplaceUniqueString<*const NativeModuleCacheKey, *mut optional_2<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule>, NativeModuleCacheKey, optional_2<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule>, __tree_node<ValueTypeNativeModule, PairNativeModuleCacheKeyConst>, *const NativeModuleCacheKey, optional_2<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule>, ()>: __emplace_unique(this: *mut Self, __args: *const NativeModuleCacheKey, __args_2: *mut optional_2<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule>) -> PairNativeModuleCacheKeyValueType = Self::__emplace_unique_native_module_weak_ptr);
#[cfg(feature = "v8")]
rt::forward!(TreeNativeModuleWeakPtr as EmplaceUniqueString<*mut NativeModuleCacheKey, *const nullopt_t, NativeModuleCacheKey, optional_2<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule>, __tree_node<ValueTypeNativeModule, PairNativeModuleCacheKeyConst>, *mut NativeModuleCacheKey, *const nullopt_t, ()>: __emplace_unique(this: *mut Self, __args: *mut NativeModuleCacheKey, __args_2: *const nullopt_t) -> PairNativeModuleCacheKeyValueType = Self::__emplace_unique_nullopt_t);
#[cfg(feature = "v8")]
rt::forward!(TreeLocation as EmplaceUniqueString<*const String16, *mut unique_ptr<Location, default_delete<Location>>, String16, unique_ptr<Location, default_delete<Location>>, __tree_node<ValueTypeLocation, PairString16ConstLocation>, *const String16, unique_ptr<Location, default_delete<Location>>, ()>: __emplace_unique(this: *mut Self, __args: *const String16, __args_2: *mut unique_ptr<Location, default_delete<Location>>) -> PairString16ValueTypeLocation = Self::__emplace_unique_location);
#[cfg(feature = "v8")]
rt::forward!(TreeHeadAndTailVoid as EmplaceUniqueIsolate<*mut rt::c_void, HeadAndTail, TreeNodeHeadAndTailVoid, *const pair<*mut rt::c_void, HeadAndTail>>: __emplace_unique(this: *mut Self, __args: *const pair<*mut rt::c_void, HeadAndTail>) -> PairVoidValueTypeHeadAndTail = Self::__emplace_unique_void_value_type_head_and_tail);
#[cfg(feature = "torque_base")]
rt::forward!(TreeI8CharTraitsString as EmplaceUniqueAstModuleRequest<string>: __emplace_unique(this: *mut Self, __args: *mut string) -> PairStringTreeIterator = Self::__emplace_unique_string_basic_string_string_less_basic_string);
#[cfg(feature = "v8")]
rt::forward!(TreeI32ValueNode as EmplaceUnique<*const TupleValueNode, TupleValueNode, TupleValueNode, *const TupleValueNode, ()>: __emplace_unique(this: *mut Self, __args: *const TupleValueNode) -> PairValueNodeTupleTreeIterator = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeU32U32ZoneAllocator as EmplaceUniqueI32<u32, *const u32>: __emplace_unique(this: *mut Self, __args: *const u32) -> PairU32TreeIterator = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeU32U32ZoneAllocator as EmplaceUniqueU32<u32>: __emplace_unique(this: *mut Self, __args: *mut u32) -> PairU32TreeIterator = Self::__emplace_unique_u32);
#[cfg(feature = "v8")]
rt::forward!(TreeSourceTextModule as EmplaceUniqueAstModuleRequest<Handle<SourceTextModule>>: __emplace_unique(this: *mut Self, __args: *mut Handle<SourceTextModule>) -> pair<TreeIteratorSourceTextModule, bool> = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeCodeAssemblerVariableImpl as EmplaceUnique<*const *mut CodeAssemblerVariableImpl, *mut CodeAssemblerVariableImpl, *mut CodeAssemblerVariableImpl, *const *mut CodeAssemblerVariableImpl, ()>: __emplace_unique(this: *mut Self, __args: *const *mut CodeAssemblerVariableImpl) -> PairCodeAssemblerVariableImplTreeIterator = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeInstructionOperand_2 as EmplaceUnique<*const InstructionOperand, InstructionOperand, InstructionOperand, *const InstructionOperand, ()>: __emplace_unique(this: *mut Self, __args: *const InstructionOperand) -> PairInstructionOperandTreeIterator = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeJSInliningHeuristicCandidate as EmplaceUnique<*const JSInliningHeuristicCandidate, JSInliningHeuristicCandidate, JSInliningHeuristicCandidate, *const JSInliningHeuristicCandidate, ()>: __emplace_unique(this: *mut Self, __args: *const JSInliningHeuristicCandidate) -> PairJSInliningHeuristicCandidateTreeIterator = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeNodeNodeZoneAllocator as EmplaceUnique<*const *mut Node, *mut Node, *mut Node, *const *mut Node, ()>: __emplace_unique(this: *mut Self, __args: *const *mut Node) -> PairNodeTreeIterator = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeRpoNumberZoneAllocator as EmplaceUniqueI32<RpoNumber, *const RpoNumber>: __emplace_unique(this: *mut Self, __args: *const RpoNumber) -> PairRpoNumberTreeIterator = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeOpIndexZoneAllocator as EmplaceUniqueI32<OpIndex, *const OpIndex>: __emplace_unique(this: *mut Self, __args: *const OpIndex) -> PairOpIndexTreeIterator = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeStoreOp as EmplaceUnique<*const StoreLoadInfo<StoreOp>, StoreLoadInfo<StoreOp>, StoreLoadInfo<StoreOp>, *const StoreLoadInfo<StoreOp>, ()>: __emplace_unique(this: *mut Self, __args: *const StoreLoadInfo<StoreOp>) -> pair<TreeIteratorStoreOp, bool> = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeInlinedAllocation as EmplaceUnique<*const *mut InlinedAllocation, *mut InlinedAllocation, *mut InlinedAllocation, *const *mut InlinedAllocation, ()>: __emplace_unique(this: *mut Self, __args: *const *mut InlinedAllocation) -> PairInlinedAllocationTreeIterator = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreePropertyKey as EmplaceUnique<*const PropertyKey, PropertyKey, PropertyKey, *const PropertyKey, ()>: __emplace_unique(this: *mut Self, __args: *const PropertyKey) -> PairPropertyKeyTreeIterator = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreePropertyKey as EmplaceUniqueAstModuleRequest<PropertyKey>: __emplace_unique(this: *mut Self, __args: *mut PropertyKey) -> PairPropertyKeyTreeIterator = Self::__emplace_unique_property_key);
#[cfg(feature = "v8")]
rt::forward!(TreeValueNode as EmplaceUniqueAstModuleRequest<*mut ValueNode>: __emplace_unique(this: *mut Self, __args: *mut *mut ValueNode) -> PairValueNodeTreeIterator = Self::__emplace_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeValueNode as EmplaceUnique<*const *mut ValueNode, *mut ValueNode, *mut ValueNode, *const *mut ValueNode, ()>: __emplace_unique(this: *mut Self, __args: *const *mut ValueNode) -> PairValueNodeTreeIterator = Self::__emplace_unique_value_node);
#[cfg(feature = "torque_base")]
rt::forward!(TreeCppInclude as EmplaceUniqueAstModuleRequest<CppInclude>: __emplace_unique(this: *mut Self, __args: *mut CppInclude) -> PairCppIncludeTreeIterator = Self::__emplace_unique_cpp_include);
#[cfg(feature = "torque_base")]
rt::forward!(TreeSourceIdSourceId as EmplaceUniqueI32<SourceId, *const SourceId>: __emplace_unique(this: *mut Self, __args: *const SourceId) -> PairSourceIdTreeIterator = Self::__emplace_unique_source_id);
#[cfg(feature = "torque_base")]
rt::forward!(TreeSourceIdSourceId as EmplaceUniqueU32<SourceId>: __emplace_unique(this: *mut Self, __args: *mut SourceId) -> PairSourceIdTreeIterator = Self::__emplace_unique_source_id_move);

pub trait Get<T>: Sized {
    unsafe fn get(this: *const Self) -> *mut T;
}

pub trait Release<T>: Sized {
    unsafe fn release(this: *mut Self) -> *mut T;
}

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureStringBasicStringJsonValue = TreeEmplaceUniqueClosure<
    __value_type<string, JsonValue>,
    MapValueCompareI8CharTraitsJsonValueString,
    allocator<pair<string, JsonValue>>,
    pair<string, JsonValue>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureJsonValueMove = TreeEmplaceUniqueClosure_3<
    __value_type<string, JsonValue>,
    MapValueCompareI8CharTraitsJsonValueString,
    allocator<pair<string, JsonValue>>,
    tuple_1_2<*mut string>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureJsonValueTuple = TreeEmplaceUniqueClosure_3<
    __value_type<string, JsonValue>,
    MapValueCompareI8CharTraitsJsonValueString,
    allocator<pair<string, JsonValue>>,
    tuple_1<*const string>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureInstanceTypeTree = TreeEmplaceUniqueClosure<
    ValueTypeInstanceTypeTreeInstanceTypeTree,
    __map_value_compare<*mut InstanceTypeTree, PairInstanceTypeTree, CompareUnconstrainedTypes>,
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
    tuple_1_2<*mut string>,
>;

pub type TreeEmplaceUniqueClosureStringPairString = TreeEmplaceUniqueClosureStringPair<
    __value_type<string, string>,
    MapValueCompareI8CharTraitsStringBasicString,
    allocator<pair<string, string>>,
    *mut string,
    *const string,
>;

pub type TreeEmplaceUniqueClosureStringBasicStringStringPairTuple = TreeEmplaceUniqueClosure_3<
    __value_type<string, string>,
    MapValueCompareI8CharTraitsStringBasicString,
    allocator<pair<string, string>>,
    tuple_1<*const string>,
>;

pub type TreeEmplaceUniqueClosureUsize = TreeEmplaceUniqueClosure_3<
    __value_type<string, usize>,
    MapValueCompareI8CharTraitsUsizeString,
    allocator<pair<string, usize>>,
    tuple_1<*const string>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosurePerFileStreams = TreeEmplaceUniqueClosure_3<
    __value_type<SourceId, PerFileStreams>,
    MapValueComparePerFileStreamsSourceId,
    allocator<pair<SourceId, PerFileStreams>>,
    tuple_1<*const SourceId>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureStringPairBitFieldStructDeclarationRef = TreeEmplaceUniqueClosureStringPair<
    __value_type<string, *mut BitFieldStructDeclaration>,
    MapValueCompareI8CharTraitsBitFieldStructDeclarationString,
    allocator<pair<string, *mut BitFieldStructDeclaration>>,
    *mut string,
    *mut *mut BitFieldStructDeclaration,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureStringPairBitFieldStructDeclaration = TreeEmplaceUniqueClosureStringPair<
    __value_type<string, *mut BitFieldStructDeclaration>,
    MapValueCompareI8CharTraitsBitFieldStructDeclarationString,
    allocator<pair<string, *mut BitFieldStructDeclaration>>,
    *const string,
    *mut *mut BitFieldStructDeclaration,
>;

pub type TreeEmplaceUniqueClosureI8 = TreeEmplaceUniqueClosure<string, less<string>, allocator<string>, string>;

pub type TreeEmplaceUniqueClosureStringBasicStringI8 =
    TreeEmplaceUniqueClosure<string, less<string>, allocator<string>, *const string>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureClassType = TreeEmplaceUniqueClosure_3<
    __value_type<string, *const ClassType>,
    MapValueCompareI8CharTraitsClassTypeString,
    allocator<pair<string, *const ClassType>>,
    tuple_1<*const string>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureItem =
    TreeEmplaceUniqueClosure<*const Item, less<*const Item>, allocator<*const Item>, *const Item>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureExternMacro = TreeEmplaceUniqueClosure_3<
    ValueTypeExternMacro,
    __map_value_compare<string, PairStringBasicStringExternMacro, less<string>>,
    allocator<PairStringBasicStringExternMacro>,
    tuple_1<*const string>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureSymbolString = TreeEmplaceUniqueClosure_3<
    __value_type<string, Symbol>,
    MapValueCompareI8CharTraitsSymbolString,
    allocator<pair<string, Symbol>>,
    tuple_1<*const string>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosurePublishDiagnosticsNotification = TreeEmplaceUniqueClosure_3<
    __value_type<SourceId, PublishDiagnosticsNotification>,
    MapValueComparePublishDiagnosticsNotificationSourceId,
    allocator<pair<SourceId, PublishDiagnosticsNotification>>,
    tuple_1<*const SourceId>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureTorqueMacro = TreeEmplaceUniqueClosure<
    pair<*mut TorqueMacro, SourceId>,
    less<pair<*mut TorqueMacro, SourceId>>,
    allocator<pair<*mut TorqueMacro, SourceId>>,
    *const pair<*mut TorqueMacro, SourceId>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureVisitResult = TreeEmplaceUniqueClosure_3<
    __value_type<string, VisitResult>,
    MapValueCompareI8CharTraitsVisitResultString,
    allocator<pair<string, VisitResult>>,
    tuple_1<*const string>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureSourcePosition = TreeEmplaceUniqueClosure_3<
    __value_type<SourceId, VectorSourcePosition>,
    MapValueCompareSourcePositionSourceId,
    allocator<pair<SourceId, VectorSourcePosition>>,
    tuple_1<*const SourceId>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureStringBasicStringExternMacro = TreeEmplaceUniqueClosure_3<
    __value_type<*const ExternMacro, string>,
    MapValueCompareStringExternMacro,
    allocator<pair<*const ExternMacro, string>>,
    tuple_1<*const *const ExternMacro>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureSourceId_2 =
    TreeEmplaceUniqueClosure<SourceId, less<SourceId>, allocator<SourceId>, *const SourceId>;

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
    *const string,
    SourcePosition,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureStringPairJsonObjectRef = TreeEmplaceUniqueClosureStringPair<
    __value_type<string, *const JsonObject>,
    MapValueCompareI8CharTraitsJsonObjectString,
    allocator<pair<string, *const JsonObject>>,
    *mut string,
    *const JsonObject,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureStringPairJsonObject = TreeEmplaceUniqueClosureStringPair<
    __value_type<string, *const JsonObject>,
    MapValueCompareI8CharTraitsJsonObjectString,
    allocator<pair<string, *const JsonObject>>,
    *const string,
    *const JsonObject,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureCppInclude =
    TreeEmplaceUniqueClosure<CppInclude, less<CppInclude>, allocator<CppInclude>, CppInclude>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureStringPairSourceId = TreeEmplaceUniqueClosureStringPair<
    __value_type<string, SourceId>,
    MapValueCompareI8CharTraitsSourceIdString,
    allocator<pair<string, SourceId>>,
    *mut string,
    SourceId,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureSymbolFn = TreeEmplaceUniqueClosure_3<
    __value_type<Option<unsafe fn(*mut *const i8) -> bool>, Symbol>,
    MapValueCompareSymbolFn,
    allocator<pair<Option<unsafe fn(*mut *const i8) -> bool>, Symbol>>,
    tuple_1<*const Option<unsafe fn(*mut *const i8) -> bool>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureDefinitionLocation = TreeEmplaceUniqueClosure<
    __value_type<DefinitionLocation, string>,
    MapValueCompareStringDefinitionLocation,
    allocator<pair<DefinitionLocation, string>>,
    pair<DefinitionLocation, string>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureType =
    TreeEmplaceUniqueClosure<*const Type, TypeLess, allocator<*const Type>, *const Type>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureType_2 =
    TreeEmplaceUniqueClosure<*const Type, TypeLess, allocator<*const Type>, *const *const Type>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureAggregateType = TreeEmplaceUniqueClosure_3<
    __value_type<string, *const AggregateType>,
    MapValueCompareI8CharTraitsAggregateTypeString,
    allocator<pair<string, *const AggregateType>>,
    tuple_1<*const string>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureDeclarable = TreeEmplaceUniqueClosure_3<
    ValueTypeDeclarable,
    __map_value_compare<SourceId, PairSourceIdConst, less<SourceId>>,
    allocator<PairSourceIdConst>,
    tuple_1<*const SourceId>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureStringMap = TreeEmplaceUniqueClosure_3<
    __value_type<string, MapSourcePosition>,
    MapValueCompareI8CharTraitsStringMapI8_2,
    allocator<pair<string, MapSourcePosition>>,
    tuple_1<*const string>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureSourceId = TreeEmplaceUniqueClosure_3<
    __value_type<SourceId, SetSourceId>,
    MapValueCompareSourceIdSourceId,
    allocator<pair<SourceId, SetSourceId>>,
    tuple_1<*const SourceId>,
>;

pub trait ConstructNode<T, U, _Args0>: Sized {
    unsafe fn __construct_node(this: *mut Self, __args: T) -> U;
}

#[cfg(feature = "torque_base")]
impl<T: Copy, U: Copy>
    CallWithKeyString<
        string,
        T,
        __tree_iterator<__value_type<string, T>, *mut __tree_node<__value_type<string, T>, pair<string, T>>>,
        U,
    >
    for TreeEmplaceUniqueClosure<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, less<string>>,
        allocator<pair<string, T>>,
        pair<string, T>,
    >
where
    U: rt::Destroy
        + Get<__tree_node<__value_type<string, T>, pair<string, T>>>
        + Release<__tree_node<__value_type<string, T>, pair<string, T>>>,
    __tree<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, less<string>>,
        allocator<pair<string, T>>,
    >: ConstructNode<*mut pair<string, T>, U, pair<string, T>>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *mut pair<string, T>,
    ) -> pair<__tree_iterator<__value_type<string, T>, *mut __tree_node<__value_type<string, T>, pair<string, T>>>, bool>
    {
        TreeEmplaceUniqueClosure::<
            __value_type<string, T>,
            __map_value_compare<string, pair<string, T>, less<string>>,
            allocator<pair<string, T>>,
            pair<string, T>,
        >::call_string::<U>(this, __key, __args2)
    }
}

#[cfg(feature = "torque_base")]
impl<_Args1: Copy, T: Copy, U: Copy, V: Copy>
    CallWithKeyStringPiecewiseConstructT<
        string,
        _Args1,
        __tree_iterator<__value_type<string, T>, *mut __tree_node<__value_type<string, T>, pair<string, T>>>,
        U,
        V,
    >
    for TreeEmplaceUniqueClosure_3<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, less<string>>,
        allocator<pair<string, T>>,
        _Args1,
    >
where
    U: rt::Destroy
        + NewWithP<
            __tree_node<__value_type<string, T>, pair<string, T>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>,
        > + Deref<
            __tree_node<__value_type<string, T>, pair<string, T>>,
            *mut __tree_node<__value_type<string, T>, pair<string, T>>,
        > + GetDeleter<__tree_node_destructor<allocator<__tree_node<__value_type<string, T>, pair<string, T>>>>>
        + Get<__tree_node<__value_type<string, T>, pair<string, T>>>
        + Release<__tree_node<__value_type<string, T>, pair<string, T>>>,
    string: NewWithZone<V, (), false, (), (), false>,
    *mut _Args1: utility::Get<V>,
    T: v8_maybe::New,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut _Args1,
        __args2_3: *mut tuple_0,
    ) -> pair<__tree_iterator<__value_type<string, T>, *mut __tree_node<__value_type<string, T>, pair<string, T>>>, bool>
    {
        TreeEmplaceUniqueClosure_3::<
            __value_type<string, T>,
            __map_value_compare<string, pair<string, T>, less<string>>,
            allocator<pair<string, T>>,
            _Args1,
        >::call::<U, V>(this, __key, __args2, __args2_2, __args2_3)
    }
}

#[cfg(feature = "torque_base")]
impl<T: Copy, _Args0: Copy>
    CallWithKeyBuiltinPointerType<string, T, __tree_iterator<string, *mut __tree_node<string, string>>>
    for TreeEmplaceUniqueClosure<string, less<string>, allocator<string>, _Args0>
where
    string: NewWithZone<T, (), false, (), (), false>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __key: *const string, __args2: T) -> PairStringTreeIterator {
        TreeEmplaceUniqueClosure::<string, less<string>, allocator<string>, _Args0>::call_2::<T>(this, __key, __args2)
    }
}

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureJsonValueMove_2 = TreeEmplaceUniqueClosure_4<
    __value_type<string, JsonValue>,
    MapValueCompareI8CharTraitsJsonValueString,
    allocator<pair<string, JsonValue>>,
    tuple_1_2<*mut string>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureStringBasicStringJsonValue_2 = TreeEmplaceUniqueClosure_2<
    __value_type<string, JsonValue>,
    MapValueCompareI8CharTraitsJsonValueString,
    allocator<pair<string, JsonValue>>,
    pair<string, JsonValue>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureJsonValueTuple_2 = TreeEmplaceUniqueClosure_4<
    __value_type<string, JsonValue>,
    MapValueCompareI8CharTraitsJsonValueString,
    allocator<pair<string, JsonValue>>,
    tuple_1<*const string>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureInstanceTypeTree_2 = TreeEmplaceUniqueClosure_2<
    ValueTypeInstanceTypeTreeInstanceTypeTree,
    __map_value_compare<*mut InstanceTypeTree, PairInstanceTypeTree, CompareUnconstrainedTypes>,
    allocator<PairInstanceTypeTree>,
    PairInstanceTypeTree,
>;

pub type TreeEmplaceUniqueClosureStringBasicStringStringBasicString_2 = TreeEmplaceUniqueClosure_2<
    __value_type<string, string>,
    MapValueCompareI8CharTraitsStringBasicString,
    allocator<pair<string, string>>,
    pair<string, string>,
>;

pub type TreeEmplaceUniqueClosureStringBasicStringStringPairTuple_2 = TreeEmplaceUniqueClosure_4<
    __value_type<string, string>,
    MapValueCompareI8CharTraitsStringBasicString,
    allocator<pair<string, string>>,
    tuple_1<*const string>,
>;

pub type TreeEmplaceUniqueClosureStringPairString_2 = TreeEmplaceUniqueClosureStringPair_2<
    __value_type<string, string>,
    MapValueCompareI8CharTraitsStringBasicString,
    allocator<pair<string, string>>,
    *mut string,
    *const string,
>;

pub type TreeEmplaceUniqueClosureStringBasicStringStringPairMove_2 = TreeEmplaceUniqueClosure_4<
    __value_type<string, string>,
    MapValueCompareI8CharTraitsStringBasicString,
    allocator<pair<string, string>>,
    tuple_1_2<*mut string>,
>;

pub type TreeEmplaceUniqueClosureUsize_2 = TreeEmplaceUniqueClosure_4<
    __value_type<string, usize>,
    MapValueCompareI8CharTraitsUsizeString,
    allocator<pair<string, usize>>,
    tuple_1<*const string>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosurePerFileStreams_2 = TreeEmplaceUniqueClosure_4<
    __value_type<SourceId, PerFileStreams>,
    MapValueComparePerFileStreamsSourceId,
    allocator<pair<SourceId, PerFileStreams>>,
    tuple_1<*const SourceId>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureStringPairBitFieldStructDeclarationRef_2 = TreeEmplaceUniqueClosureStringPair_2<
    __value_type<string, *mut BitFieldStructDeclaration>,
    MapValueCompareI8CharTraitsBitFieldStructDeclarationString,
    allocator<pair<string, *mut BitFieldStructDeclaration>>,
    *mut string,
    *mut *mut BitFieldStructDeclaration,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureStringPairBitFieldStructDeclaration_2 = TreeEmplaceUniqueClosureStringPair_2<
    __value_type<string, *mut BitFieldStructDeclaration>,
    MapValueCompareI8CharTraitsBitFieldStructDeclarationString,
    allocator<pair<string, *mut BitFieldStructDeclaration>>,
    *const string,
    *mut *mut BitFieldStructDeclaration,
>;

pub type TreeEmplaceUniqueClosureI8_2 = TreeEmplaceUniqueClosure_2<string, less<string>, allocator<string>, string>;

pub type TreeEmplaceUniqueClosureStringBasicStringI8_2 =
    TreeEmplaceUniqueClosure_2<string, less<string>, allocator<string>, *const string>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureClassType_2 = TreeEmplaceUniqueClosure_4<
    __value_type<string, *const ClassType>,
    MapValueCompareI8CharTraitsClassTypeString,
    allocator<pair<string, *const ClassType>>,
    tuple_1<*const string>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureItem_2 =
    TreeEmplaceUniqueClosure_2<*const Item, less<*const Item>, allocator<*const Item>, *const Item>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureExternMacro_2 = TreeEmplaceUniqueClosure_4<
    ValueTypeExternMacro,
    __map_value_compare<string, PairStringBasicStringExternMacro, less<string>>,
    allocator<PairStringBasicStringExternMacro>,
    tuple_1<*const string>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureSymbolString_2 = TreeEmplaceUniqueClosure_4<
    __value_type<string, Symbol>,
    MapValueCompareI8CharTraitsSymbolString,
    allocator<pair<string, Symbol>>,
    tuple_1<*const string>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosurePublishDiagnosticsNotification_2 = TreeEmplaceUniqueClosure_4<
    __value_type<SourceId, PublishDiagnosticsNotification>,
    MapValueComparePublishDiagnosticsNotificationSourceId,
    allocator<pair<SourceId, PublishDiagnosticsNotification>>,
    tuple_1<*const SourceId>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureTorqueMacro_2 = TreeEmplaceUniqueClosure_2<
    pair<*mut TorqueMacro, SourceId>,
    less<pair<*mut TorqueMacro, SourceId>>,
    allocator<pair<*mut TorqueMacro, SourceId>>,
    *const pair<*mut TorqueMacro, SourceId>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureVisitResult_2 = TreeEmplaceUniqueClosure_4<
    __value_type<string, VisitResult>,
    MapValueCompareI8CharTraitsVisitResultString,
    allocator<pair<string, VisitResult>>,
    tuple_1<*const string>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureSourcePosition_2 = TreeEmplaceUniqueClosure_4<
    __value_type<SourceId, VectorSourcePosition>,
    MapValueCompareSourcePositionSourceId,
    allocator<pair<SourceId, VectorSourcePosition>>,
    tuple_1<*const SourceId>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureStringBasicStringExternMacro_2 = TreeEmplaceUniqueClosure_4<
    __value_type<*const ExternMacro, string>,
    MapValueCompareStringExternMacro,
    allocator<pair<*const ExternMacro, string>>,
    tuple_1<*const *const ExternMacro>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureSourceId_4 =
    TreeEmplaceUniqueClosure_2<SourceId, less<SourceId>, allocator<SourceId>, SourceId>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureSourceId_5 =
    TreeEmplaceUniqueClosure_2<SourceId, less<SourceId>, allocator<SourceId>, *const SourceId>;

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
    *const string,
    SourcePosition,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureStringPairJsonObjectRef_2 = TreeEmplaceUniqueClosureStringPair_2<
    __value_type<string, *const JsonObject>,
    MapValueCompareI8CharTraitsJsonObjectString,
    allocator<pair<string, *const JsonObject>>,
    *mut string,
    *const JsonObject,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureStringPairJsonObject_2 = TreeEmplaceUniqueClosureStringPair_2<
    __value_type<string, *const JsonObject>,
    MapValueCompareI8CharTraitsJsonObjectString,
    allocator<pair<string, *const JsonObject>>,
    *const string,
    *const JsonObject,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureCppInclude_2 =
    TreeEmplaceUniqueClosure_2<CppInclude, less<CppInclude>, allocator<CppInclude>, CppInclude>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureStringPairSourceId_2 = TreeEmplaceUniqueClosureStringPair_2<
    __value_type<string, SourceId>,
    MapValueCompareI8CharTraitsSourceIdString,
    allocator<pair<string, SourceId>>,
    *mut string,
    SourceId,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureSymbolFn_2 = TreeEmplaceUniqueClosure_4<
    __value_type<Option<unsafe fn(*mut *const i8) -> bool>, Symbol>,
    MapValueCompareSymbolFn,
    allocator<pair<Option<unsafe fn(*mut *const i8) -> bool>, Symbol>>,
    tuple_1<*const Option<unsafe fn(*mut *const i8) -> bool>>,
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
    TreeEmplaceUniqueClosure_2<*const Type, TypeLess, allocator<*const Type>, *const Type>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureType_4 =
    TreeEmplaceUniqueClosure_2<*const Type, TypeLess, allocator<*const Type>, *const *const Type>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureAggregateType_2 = TreeEmplaceUniqueClosure_4<
    __value_type<string, *const AggregateType>,
    MapValueCompareI8CharTraitsAggregateTypeString,
    allocator<pair<string, *const AggregateType>>,
    tuple_1<*const string>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureDeclarable_2 = TreeEmplaceUniqueClosure_4<
    ValueTypeDeclarable,
    __map_value_compare<SourceId, PairSourceIdConst, less<SourceId>>,
    allocator<PairSourceIdConst>,
    tuple_1<*const SourceId>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureStringMap_2 = TreeEmplaceUniqueClosure_4<
    __value_type<string, MapSourcePosition>,
    MapValueCompareI8CharTraitsStringMapI8_2,
    allocator<pair<string, MapSourcePosition>>,
    tuple_1<*const string>,
>;

#[cfg(feature = "torque_base")]
pub type TreeEmplaceUniqueClosureSourceId_6 = TreeEmplaceUniqueClosure_4<
    __value_type<SourceId, SetSourceId>,
    MapValueCompareSourceIdSourceId,
    allocator<pair<SourceId, SetSourceId>>,
    tuple_1<*const SourceId>,
>;

#[cfg(feature = "v8")]
rt::forward!(TreeHeapObjectHeader as EmplaceHintUnique<*mut HeapObjectHeader, *const *mut HeapObjectHeader>: __emplace_hint_unique(this: *mut Self, __p: __tree_const_iterator<*mut HeapObjectHeader, *mut __tree_node<*mut HeapObjectHeader, *mut HeapObjectHeader>>, __args: *const *mut HeapObjectHeader) -> PairHeapObjectHeaderTreeIterator = Self::__emplace_hint_unique_heap_object_header);
#[cfg(feature = "unittests")]
rt::forward!(TreeI32I32Allocator as EmplaceHintUniqueI32<i32, __tree_node_2<i32>>: __emplace_hint_unique(this: *mut Self, __p: __tree_const_iterator<i32, *mut __tree_node_2<i32>>, __args: *mut i32) -> PairI32TreeIterator = Self::__emplace_hint_unique_i32);
#[cfg(feature = "v8")]
rt::forward!(TreeWasmCodeUniquePtr as map::EmplaceHintUnique<unique_ptr<WasmCode, default_delete<WasmCode>>, *mut usize, usize, unique_ptr<WasmCode, default_delete<WasmCode>>>: __emplace_hint_unique(this: *mut Self, __p: __tree_const_iterator<ValueTypeWasmCode, *mut __tree_node<ValueTypeWasmCode, PairUsizeConstWasmCode>>, __args: *mut usize, __args_2: *mut unique_ptr<WasmCode, default_delete<WasmCode>>) -> PairUsizeValueTypeWasmCodeUniquePtr = Self::__emplace_hint_unique_wasm_code_unique_ptr);
#[cfg(feature = "v8")]
rt::forward!(TreeJitAllocation as map::EmplaceHintUnique<JitAllocation, *const usize, *const usize, *mut JitAllocation>: __emplace_hint_unique(this: *mut Self, __p: __tree_const_iterator<__value_type<usize, JitAllocation>, *mut TreeNodeJitAllocation>, __args: *const usize, __args_2: *mut JitAllocation) -> PairUsizeValueTypeJitAllocation = Self::__emplace_hint_unique_jit_allocation);
#[cfg(feature = "v8")]
rt::forward!(TreeWasmCodePtr as map::EmplaceHintUnique<*mut WasmCode, *mut usize, usize, *mut *mut WasmCode>: __emplace_hint_unique(this: *mut Self, __p: __tree_const_iterator<__value_type<usize, *mut WasmCode>, *mut TreeNodeWasmCode>, __args: *mut usize, __args_2: *mut *mut WasmCode) -> PairUsizeValueTypeWasmCodePtr = Self::__emplace_hint_unique_wasm_code_ptr);
#[cfg(feature = "v8")]
rt::forward!(__tree<AddressRegion, StartAddressLess, allocator<AddressRegion>> as EmplaceHintUnique<AddressRegion, *const AddressRegion>: __emplace_hint_unique(this: *mut Self, __p: __tree_const_iterator<AddressRegion, *mut __tree_node<AddressRegion, AddressRegion>>, __args: *const AddressRegion) -> PairAddressRegion = __tree::<AddressRegion, StartAddressLess, allocator<AddressRegion>>::__emplace_hint_unique_address_region);
#[cfg(feature = "v8")]
rt::forward!(__tree<AddressRegion, StartAddressLess, allocator<AddressRegion>> as EmplaceHintUniqueI32<AddressRegion, __tree_node<AddressRegion, AddressRegion>>: __emplace_hint_unique(this: *mut Self, __p: __tree_const_iterator<AddressRegion, *mut __tree_node<AddressRegion, AddressRegion>>, __args: *mut AddressRegion) -> PairAddressRegion = __tree::<AddressRegion, StartAddressLess, allocator<AddressRegion>>::__emplace_hint_unique_address_region_move);
#[cfg(feature = "v8")]
rt::forward!(TreeString16 as EmplaceHintUnique<String16, *const String16>: __emplace_hint_unique(this: *mut Self, __p: __tree_const_iterator<String16, *mut __tree_node<String16, String16>>, __args: *const String16) -> PairString16TreeIterator = Self::__emplace_hint_unique_string16);
#[cfg(feature = "v8")]
rt::forward!(TreeU16 as InsertRangeUnique<*const u16>: __insert_range_unique(this: *mut Self, __first: *const u16, __last: *const u16) = Self::__insert_range_unique_u16);
#[cfg(feature = "torque_base")]
rt::forward!(__tree<*const Type, TypeLess, allocator<*const Type>> as InsertRangeUnique<*const *const Type>: __insert_range_unique(this: *mut Self, __first: *const *const Type, __last: *const *const Type) = __tree::<*const Type, TypeLess, allocator<*const Type>>::__insert_range_unique_type);
#[cfg(feature = "unittests")]
rt::forward!(TreeI32I32Allocator as InsertRangeUnique<*const i32>: __insert_range_unique(this: *mut Self, __first: *const i32, __last: *const i32) = Self::__insert_range_unique_i32_ptr);
#[cfg(feature = "unittests")]
rt::forward!(TreeI32I32Allocator_2 as map::InsertRangeUnique<*const pair<i32, i32>>: __insert_range_unique(this: *mut Self, __first: *const pair<i32, i32>, __last: *const pair<i32, i32>) = Self::__insert_range_unique_i32_pair);
#[cfg(feature = "v8")]
rt::forward!(TreeJitAllocation as map::InsertRangeUnique<MapIteratorJitAllocation>: __insert_range_unique(this: *mut Self, __first: MapIteratorJitAllocation, __last: MapIteratorJitAllocation) = Self::__insert_range_unique_usize_value_type);
#[cfg(feature = "v8")]
rt::forward!(TreeTree as InsertRangeUniqueU32<__map_iterator<TreeIteratorTree>>: __insert_range_unique(this: *mut Self, __first: __map_iterator<TreeIteratorTree>, __last: __map_iterator<TreeIteratorTree>) = Self::__insert_range_unique);
#[cfg(feature = "unittests")]
rt::forward!(TreeI32MachineRepresentation as map::InsertRangeUnique<*const pair<MachineRepresentation, i32>>: __insert_range_unique(this: *mut Self, __first: *const pair<MachineRepresentation, i32>, __last: *const pair<MachineRepresentation, i32>) = Self::__insert_range_unique_machine_representation);
#[cfg(feature = "v8")]
rt::forward!(TreeAssessment as InsertRangeUniqueU32<MapConstIteratorAssessment>: __insert_range_unique(this: *mut Self, __first: MapConstIteratorAssessment, __last: MapConstIteratorAssessment) = Self::__insert_range_unique);
#[cfg(feature = "unittests")]
rt::forward!(TreeI8Array as map::InsertRangeUnique<*const pair<ShuffleKey, array<i8, 16>>>: __insert_range_unique(this: *mut Self, __first: *const pair<ShuffleKey, array<i8, 16>>, __last: *const pair<ShuffleKey, array<i8, 16>>) = Self::__insert_range_unique_shuffle_key);
#[cfg(feature = "unittests")]
rt::forward!(__tree<string, LengthThenLex, allocator<string>> as InsertRangeUnique<__tree_const_iterator<string, *mut __tree_node<string, string>>>: __insert_range_unique(this: *mut Self, __first: __tree_const_iterator<string, *mut __tree_node<string, string>>, __last: __tree_const_iterator<string, *mut __tree_node<string, string>>) = __tree::<string, LengthThenLex, allocator<string>>::__insert_range_unique_string_tree_const_iterator);
#[cfg(feature = "v8")]
rt::forward!(TreeI8CharTraitsString as InsertRangeUnique<*const string>: __insert_range_unique(this: *mut Self, __first: *const string, __last: *const string) = Self::__insert_range_unique_string_ptr_2);
#[cfg(feature = "v8")]
rt::forward!(TreeI8CharTraitsStringView as InsertRangeUnique<*const string_view>: __insert_range_unique(this: *mut Self, __first: *const string_view, __last: *const string_view) = Self::__insert_range_unique_string_view);
#[cfg(feature = "v8")]
rt::forward!(TreeI32ValueNode as InsertRangeUnique<__tree_const_iterator<TupleValueNode, *mut __tree_node<TupleValueNode, TupleValueNode>>>: __insert_range_unique(this: *mut Self, __first: __tree_const_iterator<TupleValueNode, *mut __tree_node<TupleValueNode, TupleValueNode>>, __last: __tree_const_iterator<TupleValueNode, *mut __tree_node<TupleValueNode, TupleValueNode>>) = Self::__insert_range_unique);
#[cfg(feature = "redline")]
rt::forward!(TreeU32U32Allocator as InsertRangeUnique<__wrap_iter<*mut u32>>: __insert_range_unique(this: *mut Self, __first: __wrap_iter<*mut u32>, __last: __wrap_iter<*mut u32>) = Self::__insert_range_unique_u32);
#[cfg(feature = "unittests")]
rt::forward!(TreeUsizeUsize as InsertRangeUnique<*const usize>: __insert_range_unique(this: *mut Self, __first: *const usize, __last: *const usize) = Self::__insert_range_unique_usize_ptr);
#[cfg(feature = "unittests")]
rt::forward!(__tree<AddressRegion, StartAddressLess, allocator<AddressRegion>> as InsertRangeUnique<*const AddressRegion>: __insert_range_unique(this: *mut Self, __first: *const AddressRegion, __last: *const AddressRegion) = __tree::<AddressRegion, StartAddressLess, allocator<AddressRegion>>::__insert_range_unique_address_region);
#[cfg(feature = "v8")]
rt::forward!(TreeElementsKind as InsertRangeUnique<*const ElementsKind>: __insert_range_unique(this: *mut Self, __first: *const ElementsKind, __last: *const ElementsKind) = Self::__insert_range_unique_elements_kind);
#[cfg(feature = "unittests")]
rt::forward!(__tree<PositionTableEntry, PositionTableEntryComparer, allocator<PositionTableEntry>> as InsertRangeUnique<__wrap_iter<*const PositionTableEntry>>: __insert_range_unique(this: *mut Self, __first: __wrap_iter<*const PositionTableEntry>, __last: __wrap_iter<*const PositionTableEntry>) = __tree::<PositionTableEntry, PositionTableEntryComparer, allocator<PositionTableEntry>>::__insert_range_unique_position_table_entry);
#[cfg(feature = "v8")]
rt::forward!(TreeInstructionOperand_2 as InsertRangeUnique<__tree_const_iterator<InstructionOperand, *mut __tree_node<InstructionOperand, InstructionOperand>>>: __insert_range_unique(this: *mut Self, __first: __tree_const_iterator<InstructionOperand, *mut __tree_node<InstructionOperand, InstructionOperand>>, __last: __tree_const_iterator<InstructionOperand, *mut __tree_node<InstructionOperand, InstructionOperand>>) = Self::__insert_range_unique);
#[cfg(feature = "unittests")]
rt::forward!(TreeOpIndexAllocator as InsertRangeUnique<*const OpIndex>: __insert_range_unique(this: *mut Self, __first: *const OpIndex, __last: *const OpIndex) = Self::__insert_range_unique_op_index);
#[cfg(feature = "v8")]
rt::forward!(TreeBasicBlockBasicBlock as InsertRangeUnique<*const *mut maglev_basic_block::BasicBlock>: __insert_range_unique(this: *mut Self, __first: *const *mut maglev_basic_block::BasicBlock, __last: *const *mut maglev_basic_block::BasicBlock) = Self::__insert_range_unique_basic_block);
#[cfg(feature = "v8")]
rt::forward!(TreeInlinedAllocation as InsertRangeUnique<__tree_const_iterator<*mut InlinedAllocation, *mut __tree_node<*mut InlinedAllocation, *mut InlinedAllocation>>>: __insert_range_unique(this: *mut Self, __first: __tree_const_iterator<*mut InlinedAllocation, *mut __tree_node<*mut InlinedAllocation, *mut InlinedAllocation>>, __last: __tree_const_iterator<*mut InlinedAllocation, *mut __tree_node<*mut InlinedAllocation, *mut InlinedAllocation>>) = Self::__insert_range_unique);
#[cfg(feature = "v8")]
rt::forward!(TreePropertyKey as InsertRangeUnique<__tree_const_iterator<PropertyKey, *mut __tree_node<PropertyKey, PropertyKey>>>: __insert_range_unique(this: *mut Self, __first: __tree_const_iterator<PropertyKey, *mut __tree_node<PropertyKey, PropertyKey>>, __last: __tree_const_iterator<PropertyKey, *mut __tree_node<PropertyKey, PropertyKey>>) = Self::__insert_range_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeValueNode as InsertRangeUnique<__tree_const_iterator<*mut ValueNode, *mut __tree_node<*mut ValueNode, *mut ValueNode>>>: __insert_range_unique(this: *mut Self, __first: __tree_const_iterator<*mut ValueNode, *mut __tree_node<*mut ValueNode, *mut ValueNode>>, __last: __tree_const_iterator<*mut ValueNode, *mut __tree_node<*mut ValueNode, *mut ValueNode>>) = Self::__insert_range_unique);
#[cfg(feature = "unittests")]
rt::forward!(TreeVoid as InsertRangeUnique<*const *mut rt::c_void>: __insert_range_unique(this: *mut Self, __first: *const *mut rt::c_void, __last: *const *mut rt::c_void) = Self::__insert_range_unique_void);
#[cfg(feature = "torque_base")]
rt::forward!(TreeInsertRangeUniqueClosure<*const Type, TypeLess> as CallWithKeyType<*const Type>: call(this: *const Self, __key: *const *const Type, __val: *const *const Type) = TreeInsertRangeUniqueClosure::<*const Type, TypeLess>::call);
#[cfg(feature = "torque_base")]
rt::forward!(TreeInsertRangeUniqueClosure<string, less<string>> as CallWithKeyType<string>: call(this: *const Self, __key: *const string, __val: *const string) = TreeInsertRangeUniqueClosure::<string, less<string>>::call);

pub trait FindEqualI32Pair<_Key, T, U>: Sized {
    unsafe fn __find_equal(this: *mut Self, __v: *const _Key)
    -> pair<*mut __tree_end_node, *mut *mut __tree_node_base>;
}

pub trait FindEqualAstRawString<_Key, T, U, V>: Sized {
    unsafe fn __find_equal(this: *mut Self, __v: *const _Key)
    -> pair<*mut __tree_end_node, *mut *mut __tree_node_base>;
}

impl<_Key: Copy, _Tp: Copy, U: Copy, _Compare: Copy, T: Copy, V: Copy, W: Copy> FindIsize<_Key, _Tp, U, V, W, ()>
    for __tree<_Tp, _Compare, allocator<T>>
where
    Self: FindEqualI32Pair<_Key, V, W>,
{
    #[inline(always)]
    unsafe fn find(this: *mut Self, __key: *const _Key) -> __tree_iterator<_Tp, *mut U> {
        __tree::<_Tp, _Compare, allocator<T>>::find_mut::<_Key, U, V, W>(this, __key)
    }
}

#[cfg(feature = "v8")]
impl<_Key: Copy, _Tp: Copy, U: Copy, _Compare: Copy, T: Copy, V: Copy, W: Copy, X: Copy>
    FindIsize<_Key, _Tp, U, V, W, X> for __tree_2<_Tp, _Compare, ZoneAllocator<T>, ZoneAllocator<U>>
where
    Self: FindEqualAstRawString<_Key, V, W, X>,
{
    #[inline(always)]
    unsafe fn find(this: *mut Self, __key: *const _Key) -> __tree_iterator<_Tp, *mut U> {
        __tree_2::<_Tp, _Compare, ZoneAllocator<T>, ZoneAllocator<U>>::find_mut::<_Key, V, W, X>(this, __key)
    }
}

pub trait FindEqual<_Key>: Sized {
    unsafe fn __find_equal(
        this: *const Self,
        __v: *const _Key,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base>;
}

pub trait FindEqualI32<_Key, T, U>: Sized {
    unsafe fn __find_equal(
        this: *const Self,
        __v: *const _Key,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base>;
}

impl<_Key: Copy, _Tp: Copy, U: Copy, _Compare: Copy, T: Copy> Find<_Key, _Tp, U, (), ()>
    for __tree<_Tp, _Compare, allocator<T>>
where
    Self: FindEqual<_Key>,
{
    #[inline(always)]
    unsafe fn find(this: *const Self, __key: *const _Key) -> __tree_const_iterator<_Tp, *mut U> {
        __tree::<_Tp, _Compare, allocator<T>>::find::<_Key, U>(this, __key)
    }
}

#[cfg(feature = "v8")]
impl<_Key: Copy, _Tp: Copy, U: Copy, _Compare: Copy, T: Copy, V: Copy, W: Copy> Find<_Key, _Tp, U, V, W>
    for __tree_2<_Tp, _Compare, ZoneAllocator<T>, ZoneAllocator<U>>
where
    Self: FindEqualI32<_Key, V, W>,
{
    #[inline(always)]
    unsafe fn find(this: *const Self, __key: *const _Key) -> __tree_const_iterator<_Tp, *mut U> {
        __tree_2::<_Tp, _Compare, ZoneAllocator<T>, ZoneAllocator<U>>::find::<_Key, V, W>(this, __key)
    }
}

pub trait Less: Sized {
    unsafe fn __less(this: *const Self) -> bool;
}

pub trait Greater: Sized {
    unsafe fn __greater(this: *const Self) -> bool;
}

pub trait New<_Comparator>: Sized {
    unsafe fn new(__comp: *const _Comparator) -> Self;
}

pub trait CallTopLevelLiveRange<_LHS, _RHS, T, U>: Sized {
    unsafe fn call(this: *const Self, __lhs: *const _LHS, __rhs: *const _RHS) -> __lazy_compare_result<T, U>;
}

impl<_Key: Copy, _Tp: Copy, _Compare: Copy, T: Copy, U: Copy, V: Copy> LowerUpperBoundUniqueImpl<_Key, U, V>
    for __tree<_Tp, _Compare, allocator<T>>
where
    U: New<_Compare> + CallTopLevelLiveRange<_Key, T, V, _Key>,
    __lazy_compare_result<V, _Key>: Less + Greater,
{
    #[inline(always)]
    unsafe fn __lower_upper_bound_unique_impl(this: *const Self, __v: *const _Key) -> *mut __tree_end_node {
        __tree::<_Tp, _Compare, allocator<T>>::__lower_upper_bound_unique_impl_lower_bound::<_Key, U, V>(this, __v)
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeJitAllocation as LowerUpperBoundUniqueImpl<usize, (), ()>: __lower_upper_bound_unique_impl(this: *const Self, __v: *const usize) -> *mut __tree_end_node = Self::__lower_upper_bound_unique_impl);

pub trait LowerUpperBoundUniqueImpl<_Key, T, U>: Sized {
    unsafe fn __lower_upper_bound_unique_impl(this: *const Self, __v: *const _Key) -> *mut __tree_end_node;
}

impl<_Key: Copy, _Tp: Copy, T: Copy, _Compare: Copy, U: Copy, V: Copy>
    UpperBoundUniqueVoid<_Key, _Tp, __tree_node<_Tp, T>, U, V> for __tree<_Tp, _Compare, allocator<T>>
where
    U: New<_Compare> + CallTopLevelLiveRange<_Key, T, V, _Key>,
    __lazy_compare_result<V, _Key>: Less + Greater,
{
    #[inline(always)]
    unsafe fn __upper_bound_unique(
        this: *mut Self,
        __v: *const _Key,
    ) -> __tree_iterator<_Tp, *mut __tree_node<_Tp, T>> {
        __tree::<_Tp, _Compare, allocator<T>>::__upper_bound_unique_mut_ptr::<_Key, U, V>(this, __v)
    }
}

impl<_Key: Copy>
    UpperBoundUniqueVoid<
        _Key,
        __value_type<_Key, _Key>,
        __tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>,
        (),
        (),
    >
    for __tree<
        __value_type<_Key, _Key>,
        __map_value_compare<_Key, pair<_Key, _Key>, less<_Key>>,
        allocator<pair<_Key, _Key>>,
    >
where
    __default_three_way_comparator<_Key>: CallWithLhs<_Key, _Key>,
{
    #[inline(always)]
    unsafe fn __upper_bound_unique(
        this: *mut Self,
        __v: *const _Key,
    ) -> __tree_iterator<__value_type<_Key, _Key>, *mut __tree_node_2<__value_type<_Key, _Key>, pair<_Key, _Key>>> {
        __tree::<
            __value_type<_Key, _Key>,
            __map_value_compare<_Key, pair<_Key, _Key>, less<_Key>>,
            allocator<pair<_Key, _Key>>,
        >::__upper_bound_unique_mut(this, __v)
    }
}

impl<U: Copy, _Tp: Copy, T: Copy, _Compare: Copy, V: Copy> UpperBoundUnique<*const U, _Tp, __tree_node<_Tp, T>, V>
    for __tree<_Tp, _Compare, allocator<T>>
where
    V: New<_Compare> + CallTopLevelLiveRange<*const U, T, less<*const U>, *const U>,
{
    #[inline(always)]
    unsafe fn __upper_bound_unique(
        this: *const Self,
        __v: *const *const U,
    ) -> __tree_const_iterator<_Tp, *mut __tree_node<_Tp, T>> {
        __tree::<_Tp, _Compare, allocator<T>>::__upper_bound_unique::<U, V>(this, __v)
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeU32U32Pair as UpperBoundUnique<u32, __value_type<u32, u32>, TreeNodeU32U32, ()>: __upper_bound_unique(this: *const Self, __v: *const u32) -> __tree_const_iterator<__value_type<u32, u32>, *mut TreeNodeU32U32> = Self::__upper_bound_unique_u32);

#[cfg(feature = "v8")]
impl<T: Copy, _Allocator: Copy>
    UpperBoundUnique<usize, __value_type<usize, T>, __tree_node<__value_type<usize, T>, pair<usize, T>>, ()>
    for __tree<__value_type<usize, T>, __map_value_compare<usize, pair<usize, T>, less<usize>>, _Allocator>
{
    #[inline(always)]
    unsafe fn __upper_bound_unique(
        this: *const Self,
        __v: *const usize,
    ) -> __tree_const_iterator<__value_type<usize, T>, *mut __tree_node<__value_type<usize, T>, pair<usize, T>>> {
        __tree::<__value_type<usize, T>, __map_value_compare<usize, pair<usize, T>, less<usize>>, _Allocator>::__upper_bound_unique_usize(this, __v)
    }
}

rt::forward!(TreeU16 as FindEqual<u16>: __find_equal(this: *const Self, __v: *const u16) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> = Self::__find_equal);
#[cfg(feature = "unittests")]
rt::forward!(TreeI32I32Allocator as FindEqual<i32>: __find_equal(this: *const Self, __v: *const i32) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> = Self::__find_equal);

impl FindEqual<string_view> for TreeStringConst {
    #[inline(always)]
    unsafe fn __find_equal(
        this: *const Self,
        __v: *const string_view,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> {
        TreeStringConst::__find_equal::<string_view, ()>(this, __v)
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
    unsafe fn __find_equal(
        this: *const Self,
        __v: *const [i8; N],
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> {
        __tree::<
            __value_type<string, T>,
            __map_value_compare<string, pair<string, T>, less<string>>,
            allocator<pair<string, T>>,
        >::__find_equal::<
            [i8; N],
            LazySynthThreeWayComparatorMapValueCompare<
                __map_value_compare<string, pair<string, T>, LessVoid>,
                [i8; N],
                pair<string, T>,
                __lazy_synth_three_way_comparator<LessVoid, [i8; N], string>,
            >,
        >(this, __v)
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
    unsafe fn __find_equal(
        this: *const Self,
        __v: *const string,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> {
        __tree::<
            __value_type<string, T>,
            __map_value_compare<string, pair<string, T>, less<string>>,
            allocator<pair<string, T>>,
        >::__find_equal::<
            string,
            LazySynthThreeWayComparatorMapValueCompare<
                __map_value_compare<string, pair<string, T>, LessVoid>,
                string,
                pair<string, T>,
                __lazy_synth_three_way_comparator<LessVoid, string, string>,
            >,
        >(this, __v)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> FindEqualI32<*const AstRawString, (), ()>
    for __tree_2<
        __value_type<*const AstRawString, T>,
        __map_value_compare<*const AstRawString, pair<*const AstRawString, T>, U>,
        ZoneAllocator<pair<*const AstRawString, T>>,
        ZoneAllocator<__tree_node<__value_type<*const AstRawString, T>, pair<*const AstRawString, T>>>,
    >
where
    __lazy_compare_result<U, *const AstRawString>: Less + Greater,
{
    #[inline(always)]
    unsafe fn __find_equal(
        this: *const Self,
        __v: *const *const AstRawString,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> {
        __tree_2::<
            __value_type<*const AstRawString, T>,
            __map_value_compare<*const AstRawString, pair<*const AstRawString, T>, U>,
            ZoneAllocator<pair<*const AstRawString, T>>,
            ZoneAllocator<__tree_node<__value_type<*const AstRawString, T>, pair<*const AstRawString, T>>>,
        >::__find_equal_3::<
            *const AstRawString,
            LazySynthThreeWayComparatorMapValueCompare<
                __map_value_compare<*const AstRawString, pair<*const AstRawString, T>, U>,
                *const AstRawString,
                pair<*const AstRawString, T>,
                __lazy_synth_three_way_comparator_2<U, *const AstRawString>,
            >,
            U,
        >(this, __v)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy, W: Copy> FindEqualI32<InstructionOperand, W, ()>
    for __tree_2<T, U, ZoneAllocator<V>, ZoneAllocator<__tree_node<T, V>>>
where
    W: New<U> + CallTopLevelLiveRange<InstructionOperand, V, OperandAsKeyLess, InstructionOperand>,
{
    #[inline(always)]
    unsafe fn __find_equal(
        this: *const Self,
        __v: *const InstructionOperand,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> {
        __tree_2::<T, U, ZoneAllocator<V>, ZoneAllocator<__tree_node<T, V>>>::__find_equal_3::<
            InstructionOperand,
            W,
            OperandAsKeyLess,
        >(this, __v)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> FindEqualI32<i32, (), ()>
    for __tree_2<
        __value_type<i32, T>,
        __map_value_compare<i32, pair<i32, T>, less<i32>>,
        ZoneAllocator<pair<i32, T>>,
        ZoneAllocator<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>,
    >
{
    #[inline(always)]
    unsafe fn __find_equal(
        this: *const Self,
        __v: *const i32,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> {
        __tree_2::<
            __value_type<i32, T>,
            __map_value_compare<i32, pair<i32, T>, less<i32>>,
            ZoneAllocator<pair<i32, T>>,
            ZoneAllocator<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>,
        >::__find_equal::<
            i32,
            LazySynthThreeWayComparatorMapValueCompare<
                __map_value_compare<i32, pair<i32, T>, LessVoid>,
                i32,
                pair<i32, T>,
                __lazy_synth_three_way_comparator<LessVoid, i32, i32>,
            >,
            (),
            (),
        >(this, __v)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy> FindEqualI32<*mut T, X, Y>
    for __tree_2<U, V, ZoneAllocator<W>, ZoneAllocator<__tree_node<U, W>>>
where
    V: AsTransparent<X, *mut T>,
    Y: New<X> + CallTopLevelLiveRange<*mut T, W, LessVoid, *mut T>,
{
    #[inline(always)]
    unsafe fn __find_equal(
        this: *const Self,
        __v: *const *mut T,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> {
        __tree_2::<U, V, ZoneAllocator<W>, ZoneAllocator<__tree_node<U, W>>>::__find_equal::<*mut T, X, *mut T, Y>(
            this, __v,
        )
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeNodeVariable as FindEqualI32<Variable, (), ()>: __find_equal(this: *const Self, __v: *const Variable) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> = Self::__find_equal::<Variable, MapValueCompareNodeVoidVariable, Variable, LazySynthThreeWayComparatorNodeVariable>);
#[cfg(feature = "v8")]
rt::forward!(TreeCaseClause as FindEqual<i32>: __find_equal(this: *const Self, __v: *const i32) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> = Self::__find_equal_3);
#[cfg(feature = "v8")]
rt::forward!(TreeScript as FindEqual<i32>: __find_equal(this: *const Self, __v: *const i32) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> = Self::__find_equal_3);
#[cfg(feature = "v8")]
rt::forward!(TreeProtocolPromiseHandler as FindEqual<isize>: __find_equal(this: *const Self, __v: *const isize) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> = Self::__find_equal_3);
#[cfg(feature = "unittests")]
rt::forward!(TreeConstant as FindEqual<i32>: __find_equal(this: *const Self, __v: *const i32) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> = Self::__find_equal_2::<i32>);

impl<T: Copy, U: Copy> FindEqual<pair<T, T>>
    for __tree<
        __value_type<pair<T, T>, U>,
        __map_value_compare<pair<T, T>, pair<pair<T, T>, U>, less<pair<T, T>>>,
        allocator<pair<pair<T, T>, U>>,
    >
where
    Closure: CallWithT<T>,
{
    #[inline(always)]
    unsafe fn __find_equal(
        this: *const Self,
        __v: *const pair<T, T>,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> {
        __tree::<
            __value_type<pair<T, T>, U>,
            __map_value_compare<pair<T, T>, pair<pair<T, T>, U>, less<pair<T, T>>>,
            allocator<pair<pair<T, T>, U>>,
        >::__find_equal_2::<pair<T, T>>(this, __v)
    }
}

#[cfg(feature = "shell")]
rt::forward!(__tree<ValueTypeContext, MapValueCompareWorker, allocator<PairWorkerConst>> as FindEqual<shared_ptr<Worker>>: __find_equal(this: *const Self, __v: *const shared_ptr<Worker>) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> = Self::__find_equal_2::<shared_ptr<Worker>>);
#[cfg(feature = "cctest")]
rt::forward!(TreeCcTest as FindEqual<*const i8>: __find_equal(this: *const Self, __v: *const *const i8) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> = Self::__find_equal_2::<*const i8>);

#[cfg(feature = "v8")]
impl<T: Copy> FindEqual<u32>
    for __tree<
        __value_type<u32, vector<pair<u32, T>, allocator<pair<u32, T>>>>,
        __map_value_compare<u32, pair<u32, vector<pair<u32, T>, allocator<pair<u32, T>>>>, less<u32>>,
        allocator<pair<u32, vector<pair<u32, T>, allocator<pair<u32, T>>>>>,
    >
{
    #[inline(always)]
    unsafe fn __find_equal(
        this: *const Self,
        __v: *const u32,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> {
        __tree::<
            __value_type<u32, vector<pair<u32, T>, allocator<pair<u32, T>>>>,
            __map_value_compare<u32, pair<u32, vector<pair<u32, T>, allocator<pair<u32, T>>>>, less<u32>>,
            allocator<pair<u32, vector<pair<u32, T>, allocator<pair<u32, T>>>>>,
        >::__find_equal_2::<u32>(this, __v)
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeInductionVariable as FindEqualI32<i32, (), ()>: __find_equal(this: *const Self, __v: *const i32) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> = Self::__find_equal_i32);
#[cfg(feature = "v8")]
rt::forward!(TreeNodePersistentMapI32 as FindEqualI32<i32, (), ()>: __find_equal(this: *const Self, __v: *const i32) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> = Self::__find_equal_2);

#[cfg(feature = "v8")]
impl<T: Copy> FindEqualI32<pair<*mut Node, usize>, (), ()>
    for __tree_2<
        __value_type<pair<*mut Node, usize>, T>,
        __map_value_compare<pair<*mut Node, usize>, pair<pair<*mut Node, usize>, T>, less<pair<*mut Node, usize>>>,
        ZoneAllocator<pair<pair<*mut Node, usize>, T>>,
        ZoneAllocator<__tree_node<__value_type<pair<*mut Node, usize>, T>, pair<pair<*mut Node, usize>, T>>>,
    >
{
    #[inline(always)]
    unsafe fn __find_equal(
        this: *const Self,
        __v: *const pair<*mut Node, usize>,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> {
        __tree_2::<
            __value_type<pair<*mut Node, usize>, T>,
            __map_value_compare<pair<*mut Node, usize>, pair<pair<*mut Node, usize>, T>, less<pair<*mut Node, usize>>>,
            ZoneAllocator<pair<pair<*mut Node, usize>, T>>,
            ZoneAllocator<__tree_node<__value_type<pair<*mut Node, usize>, T>, pair<pair<*mut Node, usize>, T>>>,
        >::__find_equal_2(this, __v)
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeNodePersistentMapU32 as FindEqualI32<u32, (), ()>: __find_equal(this: *const Self, __v: *const u32) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> = Self::__find_equal_2);
#[cfg(feature = "v8")]
rt::forward!(TreeI32SlotKind as FindEqualI32<tuple<SlotKind, i32, *const rt::c_void>, (), ()>: __find_equal(this: *const Self, __v: *const tuple<SlotKind, i32, *const rt::c_void>) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> = Self::__find_equal_slot_kind);
#[cfg(feature = "v8")]
rt::forward!(TreeU8ValueType as FindEqual<u8>: __find_equal(this: *const Self, __v: *const u8) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> = Self::__find_equal_4);
#[cfg(feature = "unittests")]
rt::forward!(TreeI32U32 as FindEqual<u32>: __find_equal(this: *const Self, __v: *const u32) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> = Self::__find_equal_4);
#[cfg(feature = "v8")]
rt::forward!(TreeCompilationPriority as FindEqual<u32>: __find_equal(this: *const Self, __v: *const u32) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> = Self::__find_equal_4);
#[cfg(feature = "unittests")]
rt::forward!(TreeInterpreterStateKey as FindEqual<InterpreterStateKey>: __find_equal(this: *const Self, __v: *const InterpreterStateKey) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> = Self::__find_equal_5::<InterpreterStateKey, MapValueCompareInterpreterStateKeyVoid, LazySynthThreeWayComparatorInterpreterStateKey>);
#[cfg(feature = "v8")]
rt::forward!(TreeRpoNumberAllocator as FindEqual<RpoNumber>: __find_equal(this: *const Self, __v: *const RpoNumber) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> = Self::__find_equal_5::<RpoNumber, LessVoid, __lazy_synth_three_way_comparator_2<LessVoid, RpoNumber>>);
#[cfg(feature = "unittests")]
rt::forward!(TreeOpIndexAllocator as FindEqual<OpIndex>: __find_equal(this: *const Self, __v: *const OpIndex) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> = Self::__find_equal_5::<OpIndex, LessVoid, __lazy_synth_three_way_comparator_2<LessVoid, OpIndex>>);
#[cfg(feature = "shell")]
rt::forward!(TreeWorker as FindEqual<shared_ptr<Worker>>: __find_equal(this: *const Self, __v: *const shared_ptr<Worker>) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> = Self::__find_equal_worker);
#[cfg(feature = "v8")]
rt::forward!(TreeI8CharTraitsString as FindEqual<*const i8>: __find_equal(this: *const Self, __v: *const *const i8) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> = Self::__find_equal_str);
#[cfg(feature = "v8")]
rt::forward!(TreeI8CharTraitsString as FindEqual<string>: __find_equal(this: *const Self, __v: *const string) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> = Self::__find_equal_string_basic_string_2);

pub type TreeDeleterU16 = __tree_deleter<u16, less<u16>, allocator<u16>, allocator<__tree_node_2<u16>>>;

#[cfg(feature = "unittests")]
pub type TreeDeleterCopyAssignable = __tree_deleter<
    *const CopyAssignable,
    less<*const CopyAssignable>,
    allocator<*const CopyAssignable>,
    allocator<__tree_node<*const CopyAssignable, *const CopyAssignable>>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterMemoryChunk = __tree_deleter<
    *const MemoryChunk,
    less<*const MemoryChunk>,
    allocator<*const MemoryChunk>,
    allocator<__tree_node<*const MemoryChunk, *const MemoryChunk>>,
>;

#[cfg(feature = "unittests")]
pub type TreeDeleterMoveAssignable = __tree_deleter<
    *const MoveAssignable,
    less<*const MoveAssignable>,
    allocator<*const MoveAssignable>,
    allocator<__tree_node<*const MoveAssignable, *const MoveAssignable>>,
>;

#[cfg(feature = "unittests")]
pub type TreeDeleterNotAssignable = __tree_deleter<
    *const NotAssignable,
    less<*const NotAssignable>,
    allocator<*const NotAssignable>,
    allocator<__tree_node<*const NotAssignable, *const NotAssignable>>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterBlockCmp = __tree_deleter<
    *const Block,
    BlockCmp,
    ZoneAllocator<*const Block>,
    ZoneAllocator<__tree_node<*const Block, *const Block>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeDeleterItem = __tree_deleter<
    *const Item,
    less<*const Item>,
    allocator<*const Item>,
    allocator<__tree_node<*const Item, *const Item>>,
>;

#[cfg(feature = "torque_base")]
pub type TreeDeleterTypeLess =
    __tree_deleter<*const Type, TypeLess, allocator<*const Type>, allocator<__tree_node<*const Type, *const Type>>>;

#[cfg(feature = "unittests")]
pub type TreeDeleterBasePage = __tree_deleter<
    *mut BasePage,
    less<*mut BasePage>,
    allocator<*mut BasePage>,
    allocator<__tree_node<*mut BasePage, *mut BasePage>>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterHeapObjectHeader = __tree_deleter<
    *mut HeapObjectHeader,
    less<*mut HeapObjectHeader>,
    allocator<*mut HeapObjectHeader>,
    allocator<__tree_node<*mut HeapObjectHeader, *mut HeapObjectHeader>>,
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

pub type TreeDeleterI64 = __tree_deleter<i64, less<i64>, allocator<i64>, allocator<__tree_node<i64, i64>>>;

pub type TreeDeleterIsize = __tree_deleter<isize, less<isize>, allocator<isize>, allocator<__tree_node<isize, isize>>>;

#[cfg(feature = "unittests")]
pub type TreeDeleterRuneRangeLess =
    __tree_deleter<RuneRange, RuneRangeLess, allocator<RuneRange>, allocator<__tree_node_2<RuneRange>>>;

pub type TreeDeleterI16 = __tree_deleter<i16, less<i16>, allocator<i16>, allocator<__tree_node_2<i16>>>;

pub type TreeDeleterI8 = __tree_deleter<i8, less<i8>, allocator<i8>, allocator<__tree_node_2<i8>>>;

#[cfg(feature = "benchmarks")]
pub type TreeDeleterObjectTemplate = __tree_deleter<
    __value_type<*mut WrapperTypeInfo, Global<ObjectTemplate>>,
    MapValueCompareObjectTemplateWrapperTypeInfo,
    allocator<pair<*mut WrapperTypeInfo, Global<ObjectTemplate>>>,
    allocator<TreeNodeObjectTemplate>,
>;

#[cfg(feature = "torque_base")]
pub type TreeDeleterSymbolFn = __tree_deleter<
    __value_type<Option<unsafe fn(*mut *const i8) -> bool>, Symbol>,
    MapValueCompareSymbolFn,
    allocator<pair<Option<unsafe fn(*mut *const i8) -> bool>, Symbol>>,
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
    __value_type<*const u8, *mut PageMemoryRegion>,
    MapValueComparePageMemoryRegionStr,
    allocator<pair<*const u8, *mut PageMemoryRegion>>,
    allocator<TreeNodePageMemoryRegion>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterSourceTextModuleDescriptorEntry = __tree_deleter<
    __value_type<*const AstRawString, *const SourceTextModuleDescriptorEntry>,
    MapValueCompareSourceTextModuleDescriptorEntryAstRawString,
    ZoneAllocator<pair<*const AstRawString, *const SourceTextModuleDescriptorEntry>>,
    ZoneAllocator<TreeNodeSourceTextModuleDescriptorEntry>,
>;

#[cfg(feature = "torque_base")]
pub type TreeDeleterStringBasicStringExternMacro = __tree_deleter<
    __value_type<*const ExternMacro, string>,
    MapValueCompareStringExternMacro,
    allocator<pair<*const ExternMacro, string>>,
    allocator<TreeNodeStringBasicStringExternMacro>,
>;

pub type TreeDeleterU8Ptr = __tree_deleter<
    __value_type<*mut *const rt::c_void, *mut u8>,
    MapValueCompareU8PtrPtr,
    allocator<pair<*mut *const rt::c_void, *mut u8>>,
    allocator<TreeNodeU8Ptr>,
>;

#[cfg(feature = "cctest")]
pub type TreeDeleterCodeEventEntry = __tree_deleter<
    __value_type<*const rt::c_void, CodeEventEntry>,
    MapValueCompareCodeEventEntryPtr,
    allocator<pair<*const rt::c_void, CodeEventEntry>>,
    allocator<TreeNodeCodeEventEntry>,
>;

#[cfg(feature = "testing")]
pub type TreeDeleterMockObjectState = __tree_deleter<
    __value_type<*const rt::c_void, MockObjectState>,
    MapValueCompareMockObjectStatePtr,
    allocator<pair<*const rt::c_void, MockObjectState>>,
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
    __value_type<i32, *const Instruction>,
    MapValueCompareInstruction,
    allocator<pair<i32, *const Instruction>>,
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
    __value_type<i32, *mut CaseClause>,
    MapValueCompareCaseClauseI32,
    allocator<pair<i32, *mut CaseClause>>,
    allocator<TreeNodeCaseClause>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterScript = __tree_deleter<
    __value_type<i32, Handle<Script>>,
    MapValueCompareScriptI32,
    allocator<pair<i32, Handle<Script>>>,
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
    __value_type<i32, *mut MutablePage>,
    MapValueCompareMutablePageI32,
    allocator<pair<i32, *mut MutablePage>>,
    allocator<TreeNodeMutablePage>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterI32Ptr = __tree_deleter<
    __value_type<i32, *mut ZoneMap<i32, *mut BasicBlock>>,
    MapValueCompareI32ZoneMapI32,
    ZoneAllocatorI32I32,
    ZoneAllocator<TreeNodeI32ZoneMap>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterBytecodeGraphBuilderEnvironment = __tree_deleter<
    __value_type<i32, *mut BytecodeGraphBuilderEnvironment>,
    MapValueCompareBytecodeGraphBuilderEnvironmentI32,
    ZoneAllocator<pair<i32, *mut BytecodeGraphBuilderEnvironment>>,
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
    __value_type<i32, *mut InductionVariable>,
    MapValueCompareInductionVariableI32,
    ZoneAllocator<pair<i32, *mut InductionVariable>>,
    ZoneAllocator<TreeNodeInductionVariable>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterNodePersistentMapI32 = __tree_deleter<
    __value_type<i32, PersistentMap<*mut Node, FieldOrElementValue>>,
    MapValueCompareNodePersistentMapI32,
    ZoneAllocatorI32Node,
    ZoneAllocator<TreeNodeNodePersistentMapI32>,
>;

#[cfg(feature = "unittests")]
pub type TreeDeleterBlock = __tree_deleter<
    __value_type<i32, *mut Block>,
    MapValueCompareBlockI32,
    allocator<pair<i32, *mut Block>>,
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
    __value_type<i32, *mut V8InspectorSessionImpl>,
    MapValueCompareV8InspectorSessionImplI32,
    allocator<pair<i32, *mut V8InspectorSessionImpl>>,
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
pub type TreeDeleterBranchCondition = __tree_deleter<
    __value_type<pair<*mut Node, usize>, BranchCondition>,
    MapValueCompareUsizeNodeBranchCondition,
    ZoneAllocatorNodePairBranchCondition,
    ZoneAllocator<TreeNodeBranchCondition>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterNodeWithType = __tree_deleter<
    __value_type<pair<*mut Node, usize>, NodeWithType>,
    MapValueCompareUsizeNodeNodeWithType,
    ZoneAllocatorNodePairNodeWithType,
    ZoneAllocator<TreeNodeNodeWithType>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterInstructionOperand = __tree_deleter<
    __value_type<pair<*mut ParallelMove, InstructionOperand>, InstructionOperand>,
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
    __value_type<string, *const JsonObject>,
    MapValueCompareI8CharTraitsJsonObjectString,
    allocator<pair<string, *const JsonObject>>,
    allocator<TreeNodeJsonObject>,
>;

#[cfg(feature = "torque_base")]
pub type TreeDeleterAggregateType = __tree_deleter<
    __value_type<string, *const AggregateType>,
    MapValueCompareI8CharTraitsAggregateTypeString,
    allocator<pair<string, *const AggregateType>>,
    allocator<TreeNodeAggregateType>,
>;

#[cfg(feature = "torque_base")]
pub type TreeDeleterClassType = __tree_deleter<
    __value_type<string, *const ClassType>,
    MapValueCompareI8CharTraitsClassTypeString,
    allocator<pair<string, *const ClassType>>,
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
    __value_type<string, *mut BitFieldStructDeclaration>,
    MapValueCompareI8CharTraitsBitFieldStructDeclarationString,
    allocator<pair<string, *mut BitFieldStructDeclaration>>,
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
    __value_type<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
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
    __value_type<usize, pair<usize, *mut NativeModule>>,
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
    __value_type<usize, *mut JitPage>,
    MapValueCompareJitPageUsize,
    StlAllocator<pair<usize, *mut JitPage>>,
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
    __value_type<usize, *mut WasmCode>,
    MapValueCompareWasmCodeUsize,
    allocator<pair<usize, *mut WasmCode>>,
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
    __map_value_compare<*mut Isolate, PairIsolateConstFunction, less<*mut Isolate>>,
    allocator<PairIsolateConstFunction>,
    allocator<__tree_node<ValueTypeFunction, PairIsolateConstFunction>>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterDefaultForegroundTaskRunner = __tree_deleter<
    __value_type<*mut Isolate, shared_ptr<DefaultForegroundTaskRunner>>,
    MapValueCompareDefaultForegroundTaskRunnerIsolate,
    allocator<pair<*mut Isolate, shared_ptr<DefaultForegroundTaskRunner>>>,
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
    __value_type<ConstVector<u32>, *mut Tree>,
    MapValueCompareU32Vector,
    ZoneAllocator<pair<ConstVector<u32>, *mut Tree>>,
    ZoneAllocator<TreeNodeTree>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterI32Vector = __tree_deleter<
    ValueTypeI32Vector,
    __map_value_compare<*mut Label, PairLabelConst, less<*mut Label>>,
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
    __value_type<*mut Zone, usize>,
    MapValueCompareUsizeZone,
    allocator<pair<*mut Zone, usize>>,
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
    __value_type<*mut BasicBlock, *mut Node>,
    MapValueCompareNodeBasicBlock,
    ZoneAllocator<pair<*mut BasicBlock, *mut Node>>,
    ZoneAllocator<TreeNodeNodeBasicBlock>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterNodeVector = __tree_deleter<
    ValueTypeNode,
    __map_value_compare<*mut CodeAssemblerVariableImpl, PairCodeAssemblerVariableImplConst, ImplComparator>,
    allocator<PairCodeAssemblerVariableImplConst>,
    allocator<__tree_node<ValueTypeNode, PairCodeAssemblerVariableImplConst>>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterNodeCodeAssemblerVariableImpl = __tree_deleter<
    __value_type<*mut CodeAssemblerVariableImpl, *mut Node>,
    MapValueCompareNodeImplComparator,
    allocator<pair<*mut CodeAssemblerVariableImpl, *mut Node>>,
    allocator<TreeNodeNodeCodeAssemblerVariableImpl>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterUsePosition = __tree_deleter<
    __value_type<*mut InstructionOperand, *mut UsePosition>,
    MapValueCompareUsePositionInstructionOperand,
    ZoneAllocator<pair<*mut InstructionOperand, *mut UsePosition>>,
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
    __value_type<InstructionOperand, *mut Assessment>,
    MapValueCompareAssessment,
    ZoneAllocator<pair<InstructionOperand, *mut Assessment>>,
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
    __value_type<*mut Node, ZoneCompactSet<MapRef>>,
    MapValueCompareMapRefZoneCompactSetNode,
    ZoneAllocator<pair<*mut Node, ZoneCompactSet<MapRef>>>,
    ZoneAllocator<TreeNodeMapRefZoneCompactSet>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterNodeVector_2 = __tree_deleter<
    __value_type<*mut Node, NodeVector>,
    MapValueCompareNodeVectorNode,
    ZoneAllocator<pair<*mut Node, NodeVector>>,
    ZoneAllocator<TreeNodeNodeVector>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterFieldInfo = __tree_deleter<
    __value_type<*mut Node, CsaLoadEliminationFieldInfo>,
    MapValueCompareFieldInfoNode,
    ZoneAllocator<pair<*mut Node, CsaLoadEliminationFieldInfo>>,
    ZoneAllocator<TreeNodeFieldInfo>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterFieldInfo_2 = __tree_deleter<
    __value_type<*mut Node, LoadEliminationFieldInfo>,
    MapValueCompareFieldInfoNode_2,
    ZoneAllocator<pair<*mut Node, LoadEliminationFieldInfo>>,
    ZoneAllocator<TreeNodeFieldInfo_2>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterNodePersistentMapNode = __tree_deleter<
    __value_type<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
    MapValueCompareNodePersistentMapNodeFieldInfo,
    ZoneAllocatorNodeFieldInfo,
    ZoneAllocator<TreeNodeNodePersistentMapNodeFieldInfo>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterFieldOrElementValue = __tree_deleter<
    __value_type<*mut Node, FieldOrElementValue>,
    MapValueCompareFieldOrElementValueNode,
    ZoneAllocator<pair<*mut Node, FieldOrElementValue>>,
    ZoneAllocator<TreeNodeFieldOrElementValue>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterChooseOneOfTwoPredecessorStatesDummy = __tree_deleter<
    __value_type<*mut TopLevelLiveRange, ChooseOneOfTwoPredecessorStatesDummy>,
    MapValueCompareChooseOneOfTwoPredecessorStatesDummyTopLevelLiveRange,
    ZoneAllocator<pair<*mut TopLevelLiveRange, ChooseOneOfTwoPredecessorStatesDummy>>,
    ZoneAllocator<TreeNodeChooseOneOfTwoPredecessorStatesDummy>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterComputeStateFromManyPredecessorsVote = __tree_deleter<
    __value_type<*mut TopLevelLiveRange, ComputeStateFromManyPredecessorsVote>,
    MapValueCompareComputeStateFromManyPredecessorsVote,
    ZoneAllocator<pair<*mut TopLevelLiveRange, ComputeStateFromManyPredecessorsVote>>,
    ZoneAllocator<TreeNodeComputeStateFromManyPredecessorsVote>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterI32TopLevelLiveRange = __tree_deleter<
    __value_type<*mut TopLevelLiveRange, i32>,
    MapValueCompareI32TopLevelLiveRange,
    ZoneAllocator<pair<*mut TopLevelLiveRange, i32>>,
    ZoneAllocator<TreeNodeI32TopLevelLiveRange>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterNodeVariable = __tree_deleter<
    __value_type<Variable, *mut Node>,
    MapValueCompareNodeVariable,
    ZoneAllocator<pair<Variable, *mut Node>>,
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
    __value_type<*mut ValueNode, BoundsCheckInfo>,
    MapValueCompareBoundsCheckInfoValueNode,
    ZoneAllocator<pair<*mut ValueNode, BoundsCheckInfo>>,
    ZoneAllocator<TreeNodeBoundsCheckInfo>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterNodeUse = __tree_deleter<
    __value_type<*mut ValueNode, LiveRangeAndNextUseProcessorNodeUse>,
    MapValueCompareNodeUseValueNode,
    allocator<pair<*mut ValueNode, LiveRangeAndNextUseProcessorNodeUse>>,
    allocator<TreeNodeNodeUse>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterRange = __tree_deleter<
    __value_type<*mut ValueNode, Range>,
    MapValueCompareRangeValueNode,
    ZoneAllocator<pair<*mut ValueNode, Range>>,
    ZoneAllocator<TreeNodeRange>,
>;

#[cfg(feature = "torque_base")]
pub type TreeDeleterInstanceTypeTreeInstanceTypeTree = __tree_deleter<
    ValueTypeInstanceTypeTreeInstanceTypeTree,
    __map_value_compare<*mut InstanceTypeTree, PairInstanceTypeTree, CompareUnconstrainedTypes>,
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
    pair<*mut TorqueMacro, SourceId>,
    less<pair<*mut TorqueMacro, SourceId>>,
    allocator<pair<*mut TorqueMacro, SourceId>>,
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
    *mut UntypedFunctionMockerBase,
    less<*mut UntypedFunctionMockerBase>,
    allocator<*mut UntypedFunctionMockerBase>,
    allocator<__tree_node<*mut UntypedFunctionMockerBase, *mut UntypedFunctionMockerBase>>,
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
    *mut RegionAllocatorRegion,
    AddressEndOrder,
    allocator<*mut RegionAllocatorRegion>,
    allocator<__tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>>,
>;

pub type TreeDeleterSizeAddressOrder = __tree_deleter<
    *mut RegionAllocatorRegion,
    SizeAddressOrder,
    allocator<*mut RegionAllocatorRegion>,
    allocator<__tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterElementsKind =
    __tree_deleter<ElementsKind, less<ElementsKind>, allocator<ElementsKind>, allocator<__tree_node_2<ElementsKind>>>;

#[cfg(feature = "v8")]
pub type TreeDeleterSourceTextModule = __tree_deleter<
    Handle<SourceTextModule>,
    AsyncEvaluationOrdinalCompare,
    ZoneAllocator<Handle<SourceTextModule>>,
    ZoneAllocatorSourceTextModuleTreeNode,
>;

#[cfg(feature = "unittests")]
pub type TreeDeleterNormalPage = __tree_deleter<
    *mut NormalPage,
    less<*mut NormalPage>,
    allocator<*mut NormalPage>,
    allocator<__tree_node<*mut NormalPage, *mut NormalPage>>,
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
    *mut variables::Variable,
    less<*mut variables::Variable>,
    allocator<*mut variables::Variable>,
    allocator<__tree_node<*mut variables::Variable, *mut variables::Variable>>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterImplComparator = __tree_deleter<
    *mut CodeAssemblerVariableImpl,
    ImplComparator,
    ZoneAllocator<*mut CodeAssemblerVariableImpl>,
    ZoneAllocator<__tree_node<*mut CodeAssemblerVariableImpl, *mut CodeAssemblerVariableImpl>>,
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
pub type TreeDeleterUnhandledLiveRangeOrdering = __tree_deleter<
    *mut LiveRange,
    UnhandledLiveRangeOrdering,
    ZoneAllocator<*mut LiveRange>,
    ZoneAllocator<__tree_node<*mut LiveRange, *mut LiveRange>>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterNodeNodeAllocator =
    __tree_deleter<*mut Node, less<*mut Node>, allocator<*mut Node>, allocator<__tree_node<*mut Node, *mut Node>>>;

#[cfg(feature = "v8")]
pub type TreeDeleterNodeNodeZoneAllocator = __tree_deleter<
    *mut Node,
    less<*mut Node>,
    ZoneAllocator<*mut Node>,
    ZoneAllocator<__tree_node<*mut Node, *mut Node>>,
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
    *mut maglev_basic_block::BasicBlock,
    less<*mut maglev_basic_block::BasicBlock>,
    allocator<*mut maglev_basic_block::BasicBlock>,
    allocator<__tree_node<*mut maglev_basic_block::BasicBlock, *mut maglev_basic_block::BasicBlock>>,
>;

#[cfg(feature = "v8")]
pub type TreeDeleterValueNode = __tree_deleter<
    *mut ValueNode,
    less<*mut ValueNode>,
    ZoneAllocator<*mut ValueNode>,
    ZoneAllocator<__tree_node<*mut ValueNode, *mut ValueNode>>,
>;

#[cfg(feature = "unittests")]
pub type TreeDeleterNodeNodeAllocator_2 = __tree_deleter<
    *mut regexp_nodes::Node,
    less<*mut regexp_nodes::Node>,
    allocator<*mut regexp_nodes::Node>,
    allocator<__tree_node<*mut regexp_nodes::Node, *mut regexp_nodes::Node>>,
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
    *mut rt::c_void,
    less<*mut rt::c_void>,
    allocator<*mut rt::c_void>,
    allocator<__tree_node<*mut rt::c_void, *mut rt::c_void>>,
>;

impl<_Tp: Copy, U: Copy, _Compare: Copy, _Allocator: Copy, T: Copy> memory::Call<__tree_node_2<_Tp, U>, ()>
    for __tree_deleter<_Tp, _Compare, _Allocator, T>
where
    T: Deallocate<__tree_node_2<_Tp, U>>,
{
    #[inline(always)]
    unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_2<_Tp, U>) {
        __tree_deleter::<_Tp, _Compare, _Allocator, T>::call_tree_node_2::<U>(this, __ptr)
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy, T: Copy, _Compare: Copy> memory::Call<__tree_node<_Tp, T>, ()>
    for __tree_deleter<_Tp, _Compare, ZoneAllocator<T>, ZoneAllocator<__tree_node<_Tp, T>>>
{
    #[inline(always)]
    unsafe fn call(this: *mut Self, __ptr: *mut __tree_node<_Tp, T>) {
        __tree_deleter::<_Tp, _Compare, ZoneAllocator<T>, ZoneAllocator<__tree_node<_Tp, T>>>::call_tree_node(
            this, __ptr,
        )
    }
}

impl<_Tp: Copy, T: Copy, _Compare: Copy, U: Copy> memory::Call<__tree_node<_Tp, T>, U>
    for __tree_deleter<_Tp, _Compare, allocator<T>, allocator<__tree_node<_Tp, T>>>
where
    T: Destroy<U, (), (), 0, 0, 0>,
{
    #[inline(always)]
    unsafe fn call(this: *mut Self, __ptr: *mut __tree_node<_Tp, T>) {
        __tree_deleter::<_Tp, _Compare, allocator<T>, allocator<__tree_node<_Tp, T>>>::call_tree_node_3::<U>(
            this, __ptr,
        )
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(__tree<*const Type, TypeLess, allocator<*const Type>> as ConstructFromTree<*const Type, *const Type, TypeLess, CopyConstructTreeClosure<*const Type, TypeLess, allocator<*const Type>>>: __construct_from_tree(this: *mut Self, __src: *mut __tree_node<*const Type, *const Type>, __construct: CopyConstructTreeClosure<*const Type, TypeLess, allocator<*const Type>>) -> *mut __tree_node<*const Type, *const Type> = __tree::<*const Type, TypeLess, allocator<*const Type>>::__construct_from_tree_type);
#[cfg(feature = "torque_base")]
rt::forward!(TreeStringBasicStringString as ConstructFromTree<__value_type<string, string>, pair<string, string>, MapValueCompareI8CharTraitsStringBasicString, CopyConstructTreeClosureString>: __construct_from_tree(this: *mut Self, __src: *mut TreeNodeStringConst, __construct: CopyConstructTreeClosureString) -> *mut TreeNodeStringConst = Self::__construct_from_tree_string_value_type);

pub trait ConstructFromTree<_Tp, T, _Compare, _NodeConstructor>: Sized {
    unsafe fn __construct_from_tree(
        this: *mut Self,
        __src: *mut __tree_node<_Tp, T>,
        __construct: _NodeConstructor,
    ) -> *mut __tree_node<_Tp, T>;
}

#[cfg(feature = "v8")]
rt::forward!(TreeU16 as CopyConstructTreeU16<u16, u16>: __copy_construct_tree(this: *mut Self, __src: *mut __tree_node_2<u16>) -> *mut __tree_node_2<u16> = Self::__copy_construct_tree_u16);
#[cfg(feature = "v8")]
rt::forward!(TreeBlock as CopyConstructTreeBlock<*const Block, *const Block>: __copy_construct_tree(this: *mut Self, __src: *mut __tree_node<*const Block, *const Block>) -> *mut __tree_node<*const Block, *const Block> = Self::__copy_construct_tree);
#[cfg(feature = "torque_base")]
rt::forward!(__tree<*const Type, TypeLess, allocator<*const Type>> as CopyConstructTreeType<*const Type, *const Type>: __copy_construct_tree(this: *mut Self, __src: *mut __tree_node<*const Type, *const Type>) -> *mut __tree_node<*const Type, *const Type> = Self::__copy_construct_tree);
#[cfg(feature = "torque_base")]
rt::forward!(TreeStringBasicStringString as CopyConstructTreeType<__value_type<string, string>, pair<string, string>>: __copy_construct_tree(this: *mut Self, __src: *mut TreeNodeStringConst) -> *mut TreeNodeStringConst = Self::__copy_construct_tree);
#[cfg(feature = "unittests")]
rt::forward!(TreeI32I32Allocator as CopyConstructTreeU16<i32, i32>: __copy_construct_tree(this: *mut Self, __src: *mut __tree_node_2<i32>) -> *mut __tree_node_2<i32> = Self::__copy_construct_tree_i32);
#[cfg(feature = "v8")]
rt::forward!(TreeStringConst as CopyConstructTreeType<__value_type<string, string>, pair<string, string>>: __copy_construct_tree(this: *mut Self, __src: *mut TreeNodeStringConst) -> *mut TreeNodeStringConst = Self::__copy_construct_tree_string_const);
#[cfg(feature = "unittests")]
rt::forward!(TreeI32I32Allocator_2 as CopyConstructTree_3<i32>: __copy_construct_tree(this: *mut Self, __src: *mut TreeNodeI32I32ValueType) -> *mut TreeNodeI32I32ValueType = Self::__copy_construct_tree_i32);
#[cfg(feature = "unittests")]
rt::forward!(TreeI32I32ZoneAllocator as CopyConstructTree_2<i32>: __copy_construct_tree(this: *mut Self, __src: *mut TreeNodeI32I32ValueType) -> *mut TreeNodeI32I32ValueType = Self::__copy_construct_tree);
#[cfg(feature = "unittests")]
rt::forward!(TreeU32I32ZoneAllocator as CopyConstructTree_2<u32>: __copy_construct_tree(this: *mut Self, __src: *mut TreeNodeU32I32) -> *mut TreeNodeU32I32 = Self::__copy_construct_tree);
#[cfg(feature = "v8")]
rt::forward!(TreeNodePersistentMapI32 as CopyConstructTree<i32, PersistentMap<*mut Node, FieldOrElementValue>>: __copy_construct_tree(this: *mut Self, __src: *mut TreeNodeNodePersistentMapI32) -> *mut TreeNodeNodePersistentMapI32 = Self::__copy_construct_tree);
#[cfg(feature = "v8")]
rt::forward!(TreeBranchCondition as CopyConstructTree<pair<*mut Node, usize>, BranchCondition>: __copy_construct_tree(this: *mut Self, __src: *mut TreeNodeBranchCondition) -> *mut TreeNodeBranchCondition = Self::__copy_construct_tree);
#[cfg(feature = "v8")]
rt::forward!(TreeNodeWithType as CopyConstructTree<pair<*mut Node, usize>, NodeWithType>: __copy_construct_tree(this: *mut Self, __src: *mut TreeNodeNodeWithType) -> *mut TreeNodeNodeWithType = Self::__copy_construct_tree);
#[cfg(feature = "benchmarks")]
rt::forward!(TreeCounter as CopyConstructTreeType<__value_type<string, Counter>, pair<string, Counter>>: __copy_construct_tree(this: *mut Self, __src: *mut TreeNodeCounter) -> *mut TreeNodeCounter = Self::__copy_construct_tree_counter);
#[cfg(feature = "unittests")]
rt::forward!(TreeI32U32 as CopyConstructTree_3<u32>: __copy_construct_tree(this: *mut Self, __src: *mut TreeNodeI32U32) -> *mut TreeNodeI32U32 = Self::__copy_construct_tree_i32);
#[cfg(feature = "testing")]
rt::forward!(TreeU32U32Pair as CopyConstructTreeU16<__value_type<u32, u32>, pair<u32, u32>>: __copy_construct_tree(this: *mut Self, __src: *mut TreeNodeU32U32) -> *mut TreeNodeU32U32 = Self::__copy_construct_tree_u32);
#[cfg(feature = "v8")]
rt::forward!(TreeNodePersistentMapU32 as CopyConstructTree<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>: __copy_construct_tree(this: *mut Self, __src: *mut TreeNodeNodePersistentMapU32) -> *mut TreeNodeNodePersistentMapU32 = Self::__copy_construct_tree);
#[cfg(feature = "v8")]
rt::forward!(TreeMapRefZoneCompactSet as CopyConstructTreeBlock<__value_type<*mut Node, ZoneCompactSet<MapRef>>, pair<*mut Node, ZoneCompactSet<MapRef>>>: __copy_construct_tree(this: *mut Self, __src: *mut TreeNodeMapRefZoneCompactSet) -> *mut TreeNodeMapRefZoneCompactSet = Self::__copy_construct_tree);
#[cfg(feature = "v8")]
rt::forward!(TreeFieldInfo as CopyConstructTree<*mut Node, CsaLoadEliminationFieldInfo>: __copy_construct_tree(this: *mut Self, __src: *mut TreeNodeFieldInfo) -> *mut TreeNodeFieldInfo = Self::__copy_construct_tree);
#[cfg(feature = "v8")]
rt::forward!(TreeFieldInfo_2 as CopyConstructTreeBlock<__value_type<*mut Node, LoadEliminationFieldInfo>, pair<*mut Node, LoadEliminationFieldInfo>>: __copy_construct_tree(this: *mut Self, __src: *mut TreeNodeFieldInfo_2) -> *mut TreeNodeFieldInfo_2 = Self::__copy_construct_tree);
#[cfg(feature = "v8")]
rt::forward!(TreeNodePersistentMapNodeFieldInfo as CopyConstructTree<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>: __copy_construct_tree(this: *mut Self, __src: *mut TreeNodeNodePersistentMapNodeFieldInfo) -> *mut TreeNodeNodePersistentMapNodeFieldInfo = Self::__copy_construct_tree);
#[cfg(feature = "v8")]
rt::forward!(TreeFieldOrElementValue as CopyConstructTree<*mut Node, FieldOrElementValue>: __copy_construct_tree(this: *mut Self, __src: *mut TreeNodeFieldOrElementValue) -> *mut TreeNodeFieldOrElementValue = Self::__copy_construct_tree);
#[cfg(feature = "v8")]
rt::forward!(TreeNodeVariable as CopyConstructTree<Variable, *mut Node>: __copy_construct_tree(this: *mut Self, __src: *mut TreeNodeNodeVariable) -> *mut TreeNodeNodeVariable = Self::__copy_construct_tree);
#[cfg(feature = "unittests")]
rt::forward!(TreeInterpreterStateKey as CopyConstructTreeU16<__value_type<InterpreterStateKey, InterpreterStateKey>, pair<InterpreterStateKey, InterpreterStateKey>>: __copy_construct_tree(this: *mut Self, __src: *mut TreeNodeInterpreterStateKey) -> *mut TreeNodeInterpreterStateKey = Self::__copy_construct_tree_interpreter_state_key);
#[cfg(feature = "v8")]
rt::forward!(TreeUsizeUsize as CopyConstructTreeType<usize, usize>: __copy_construct_tree(this: *mut Self, __src: *mut __tree_node<usize, usize>) -> *mut __tree_node<usize, usize> = Self::__copy_construct_tree_usize);

pub type CopyConstructTreeClosureString = CopyConstructTreeClosure<
    __value_type<string, string>,
    MapValueCompareI8CharTraitsStringBasicString,
    allocator<pair<string, string>>,
>;

pub trait ConstructNodeItem<T, U, _Args0>: Sized {
    unsafe fn __construct_node(this: *mut Self, __args: T) -> U;
}

#[cfg(feature = "unittests")]
rt::forward!(TreeI32I32Allocator_2 as CopyAssignTree_3<i32>: __copy_assign_tree(this: *mut Self, __dest: *mut TreeNodeI32I32ValueType, __src: *mut TreeNodeI32I32ValueType) -> *mut TreeNodeI32I32ValueType = Self::__copy_assign_tree);
#[cfg(feature = "unittests")]
rt::forward!(TreeI32I32ZoneAllocator as CopyAssignTree_2<i32>: __copy_assign_tree(this: *mut Self, __dest: *mut TreeNodeI32I32ValueType, __src: *mut TreeNodeI32I32ValueType) -> *mut TreeNodeI32I32ValueType = Self::__copy_assign_tree);
#[cfg(feature = "unittests")]
rt::forward!(TreeU32I32ZoneAllocator as CopyAssignTree_2<u32>: __copy_assign_tree(this: *mut Self, __dest: *mut TreeNodeU32I32, __src: *mut TreeNodeU32I32) -> *mut TreeNodeU32I32 = Self::__copy_assign_tree);
#[cfg(feature = "v8")]
rt::forward!(TreeNodePersistentMapI32 as CopyAssignTree<i32, PersistentMap<*mut Node, FieldOrElementValue>>: __copy_assign_tree(this: *mut Self, __dest: *mut TreeNodeNodePersistentMapI32, __src: *mut TreeNodeNodePersistentMapI32) -> *mut TreeNodeNodePersistentMapI32 = Self::__copy_assign_tree);
#[cfg(feature = "v8")]
rt::forward!(TreeBranchCondition as CopyAssignTree<pair<*mut Node, usize>, BranchCondition>: __copy_assign_tree(this: *mut Self, __dest: *mut TreeNodeBranchCondition, __src: *mut TreeNodeBranchCondition) -> *mut TreeNodeBranchCondition = Self::__copy_assign_tree);
#[cfg(feature = "v8")]
rt::forward!(TreeNodeWithType as CopyAssignTree<pair<*mut Node, usize>, NodeWithType>: __copy_assign_tree(this: *mut Self, __dest: *mut TreeNodeNodeWithType, __src: *mut TreeNodeNodeWithType) -> *mut TreeNodeNodeWithType = Self::__copy_assign_tree);
#[cfg(feature = "unittests")]
rt::forward!(TreeI32U32 as CopyAssignTree_3<u32>: __copy_assign_tree(this: *mut Self, __dest: *mut TreeNodeI32U32, __src: *mut TreeNodeI32U32) -> *mut TreeNodeI32U32 = Self::__copy_assign_tree);
#[cfg(feature = "v8")]
rt::forward!(TreeNodePersistentMapU32 as CopyAssignTree<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>: __copy_assign_tree(this: *mut Self, __dest: *mut TreeNodeNodePersistentMapU32, __src: *mut TreeNodeNodePersistentMapU32) -> *mut TreeNodeNodePersistentMapU32 = Self::__copy_assign_tree);
#[cfg(feature = "v8")]
rt::forward!(TreeFieldInfo as CopyAssignTree<*mut Node, CsaLoadEliminationFieldInfo>: __copy_assign_tree(this: *mut Self, __dest: *mut TreeNodeFieldInfo, __src: *mut TreeNodeFieldInfo) -> *mut TreeNodeFieldInfo = Self::__copy_assign_tree);
#[cfg(feature = "v8")]
rt::forward!(TreeNodePersistentMapNodeFieldInfo as CopyAssignTree<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>: __copy_assign_tree(this: *mut Self, __dest: *mut TreeNodeNodePersistentMapNodeFieldInfo, __src: *mut TreeNodeNodePersistentMapNodeFieldInfo) -> *mut TreeNodeNodePersistentMapNodeFieldInfo = Self::__copy_assign_tree);
#[cfg(feature = "v8")]
rt::forward!(TreeFieldOrElementValue as CopyAssignTree<*mut Node, FieldOrElementValue>: __copy_assign_tree(this: *mut Self, __dest: *mut TreeNodeFieldOrElementValue, __src: *mut TreeNodeFieldOrElementValue) -> *mut TreeNodeFieldOrElementValue = Self::__copy_assign_tree);
#[cfg(feature = "v8")]
rt::forward!(TreeNodeVariable as CopyAssignTree<Variable, *mut Node>: __copy_assign_tree(this: *mut Self, __dest: *mut TreeNodeNodeVariable, __src: *mut TreeNodeNodeVariable) -> *mut TreeNodeNodeVariable = Self::__copy_assign_tree);

pub trait CopyConstructTree_3<T>: Sized {
    unsafe fn __copy_construct_tree(
        this: *mut Self,
        __src: *mut __tree_node_2<__value_type<T, i32>, pair<T, i32>>,
    ) -> *mut __tree_node_2<__value_type<T, i32>, pair<T, i32>>;
}

pub trait CopyConstructTree_2<T>: Sized {
    unsafe fn __copy_construct_tree(
        this: *mut Self,
        __src: *mut __tree_node_2<__value_type<i32, T>, pair<i32, T>>,
    ) -> *mut __tree_node_2<__value_type<i32, T>, pair<i32, T>>;
}

pub trait CopyConstructTree<T, U>: Sized {
    unsafe fn __copy_construct_tree(
        this: *mut Self,
        __src: *mut __tree_node<__value_type<T, U>, pair<T, U>>,
    ) -> *mut __tree_node<__value_type<T, U>, pair<T, U>>;
}

pub trait CopyAssignTree_3<T>: Sized {
    unsafe fn __copy_assign_tree(
        this: *mut Self,
        __dest: *mut __tree_node_2<__value_type<T, i32>, pair<T, i32>>,
        __src: *mut __tree_node_2<__value_type<T, i32>, pair<T, i32>>,
    ) -> *mut __tree_node_2<__value_type<T, i32>, pair<T, i32>>;
}

pub trait CopyAssignTree_2<T>: Sized {
    unsafe fn __copy_assign_tree(
        this: *mut Self,
        __dest: *mut __tree_node_2<__value_type<i32, T>, pair<i32, T>>,
        __src: *mut __tree_node_2<__value_type<i32, T>, pair<i32, T>>,
    ) -> *mut __tree_node_2<__value_type<i32, T>, pair<i32, T>>;
}

pub trait CopyAssignTree<T, U>: Sized {
    unsafe fn __copy_assign_tree(
        this: *mut Self,
        __dest: *mut __tree_node<__value_type<T, U>, pair<T, U>>,
        __src: *mut __tree_node<__value_type<T, U>, pair<T, U>>,
    ) -> *mut __tree_node<__value_type<T, U>, pair<T, U>>;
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
    pub unsafe fn assign(this: *mut Self, __t: *const Self) -> *mut Self
    where
        Self: CopyAssignTree_2<T> + CopyConstructTree_2<T>,
    {
        if this as *const Self == __t {
            return this;
        }
        __map_value_compare::<i32, pair<i32, T>, less<i32>>::assign(Self::value_comp_mut(this), Self::value_comp(__t));
        if (*this).__size != 0 {
            *Self::__root_ptr(this) = __static_fancy_pointer_cast::<
                __tree_node_2<__value_type<i32, T>, pair<i32, T>>,
                __tree_node_base,
            >(<Self as CopyAssignTree_2<T>>::__copy_assign_tree(
                this,
                Self::__root::<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>(this),
                Self::__root::<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>(__t),
            ));
        } else {
            *Self::__root_ptr(this) = __static_fancy_pointer_cast::<
                __tree_node_2<__value_type<i32, T>, pair<i32, T>>,
                __tree_node_base,
            >(<Self as CopyConstructTree_2<T>>::__copy_construct_tree(
                this,
                Self::__root::<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>(__t),
            ));
            if !Self::__root::<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>(this).is_null() {
                (*Self::__root::<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>(this)).__parent =
                    Self::__end_node_mut(this);
            }
        }
        (*this).__begin_node = if !(*Self::__end_node_mut(this)).__left.is_null() {
            __static_fancy_pointer_cast::<__tree_node_base, __tree_end_node>(__tree_min(
                (*Self::__end_node_mut(this)).__left,
            ))
        } else {
            Self::__end_node_mut(this)
        };
        (*this).__size = Self::size(__t);
        this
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
    pub unsafe fn assign(this: *mut Self, __t: *const Self) -> *mut Self
    where
        Self: CopyAssignTree<T, U> + CopyConstructTree<T, U>,
    {
        if this as *const Self == __t {
            return this;
        }
        __map_value_compare::<T, pair<T, U>, less<T>>::assign(Self::value_comp_mut(this), Self::value_comp(__t));
        if (*this).__size != 0 {
            *Self::__root_ptr(this) = __static_fancy_pointer_cast::<
                __tree_node<__value_type<T, U>, pair<T, U>>,
                __tree_node_base,
            >(<Self as CopyAssignTree<T, U>>::__copy_assign_tree(
                this,
                Self::__root::<__tree_node<__value_type<T, U>, pair<T, U>>>(this),
                Self::__root::<__tree_node<__value_type<T, U>, pair<T, U>>>(__t),
            ));
        } else {
            *Self::__root_ptr(this) = __static_fancy_pointer_cast::<
                __tree_node<__value_type<T, U>, pair<T, U>>,
                __tree_node_base,
            >(<Self as CopyConstructTree<T, U>>::__copy_construct_tree(
                this,
                Self::__root::<__tree_node<__value_type<T, U>, pair<T, U>>>(__t),
            ));
            if !Self::__root::<__tree_node<__value_type<T, U>, pair<T, U>>>(this).is_null() {
                (*(Self::__root::<__tree_node<__value_type<T, U>, pair<T, U>>>(this) as *mut __tree_node_base))
                    .__parent = Self::__end_node_mut(this);
            }
        }
        (*this).__begin_node = if !(*Self::__end_node_mut(this)).__left.is_null() {
            __static_fancy_pointer_cast::<__tree_node_base, __tree_end_node>(__tree_min(
                (*Self::__end_node_mut(this)).__left,
            ))
        } else {
            Self::__end_node_mut(this)
        };
        (*this).__size = Self::size(__t);
        this
    }

    pub unsafe fn __find_equal_mut_3<_Key: Copy, V: Copy>(
        this: *mut Self,
        __v: *const _Key,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base>
    where
        V: NewString<T, U, LessVoid> + CallF64<_Key, T, U>,
    {
        let mut nd = Self::__root::<__tree_node<__value_type<T, U>, pair<T, U>>>(this);
        if nd.is_null() {
            let end = Self::__end_node_mut(this);
            return pair::with_u1(end, &raw mut (*end).__left);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent::<T, U>(*Self::value_comp_mut(this));
        let comp = <V as NewString<T, U, LessVoid>>::new(&raw const transparent);
        loop {
            let comp_res = <V as CallF64<_Key, T, U>>::call(
                &raw const comp,
                *__v,
                *__tree_node::<__value_type<T, U>, pair<T, U>>::__get_value(nd),
            );
            if comp_res.__less_2() {
                if (*(nd as *mut __tree_end_node)).__left.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<__tree_node<__value_type<T, U>, pair<T, U>>, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_end_node)).__left,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_end_node)).__left;
                nd = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<__value_type<T, U>, pair<T, U>>>(
                    (*(nd as *mut __tree_end_node)).__left,
                );
            } else if comp_res.__greater_2() {
                if (*(nd as *mut __tree_node_base)).__right.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<__tree_node<__value_type<T, U>, pair<T, U>>, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_node_base)).__right,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_node_base)).__right;
                nd = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<__value_type<T, U>, pair<T, U>>>(
                    (*(nd as *mut __tree_node_base)).__right,
                );
            } else {
                return pair::with_u1(
                    __static_fancy_pointer_cast::<__tree_node<__value_type<T, U>, pair<T, U>>, __tree_end_node>(nd),
                    node_ptr,
                );
            }
        }
    }

    pub unsafe fn __find_equal_mut_4<_Key: Copy, V: Copy>(
        this: *mut Self,
        __v: *const _Key,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base>
    where
        V: NewString<T, U, LessVoid> + Call<*const _Key, T, U, ()>,
    {
        let mut nd = Self::__root::<__tree_node<__value_type<T, U>, pair<T, U>>>(this);
        if nd.is_null() {
            let end = Self::__end_node_mut(this);
            return pair::with_u1(end, &raw mut (*end).__left);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent::<T, U>(*Self::value_comp_mut(this));
        let comp = <V as NewString<T, U, LessVoid>>::new(&raw const transparent);
        loop {
            let comp_res = <V as Call<*const _Key, T, U, ()>>::call(
                &raw const comp,
                __v,
                __tree_node::<__value_type<T, U>, pair<T, U>>::__get_value(nd),
            );
            if comp_res.__less_2() {
                if (*(nd as *mut __tree_end_node)).__left.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<__tree_node<__value_type<T, U>, pair<T, U>>, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_end_node)).__left,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_end_node)).__left;
                nd = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<__value_type<T, U>, pair<T, U>>>(
                    (*(nd as *mut __tree_end_node)).__left,
                );
            } else if comp_res.__greater_2() {
                if (*(nd as *mut __tree_node_base)).__right.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<__tree_node<__value_type<T, U>, pair<T, U>>, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_node_base)).__right,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_node_base)).__right;
                nd = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<__value_type<T, U>, pair<T, U>>>(
                    (*(nd as *mut __tree_node_base)).__right,
                );
            } else {
                return pair::with_u1(
                    __static_fancy_pointer_cast::<__tree_node<__value_type<T, U>, pair<T, U>>, __tree_end_node>(nd),
                    node_ptr,
                );
            }
        }
    }

    pub unsafe fn __construct_node_ref<_Args1: Copy>(
        this: *mut Self,
        __args: *mut T,
        __args_2: _Args1,
    ) -> unique_ptr_2<
        __tree_node<__value_type<T, U>, pair<T, U>>,
        __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        *mut pair<T, U>: ConstructAt<T, _Args1, *mut T, _Args1>,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >>::with_p_move(
            allocator_traits::<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>::allocate::<
                __tree_node<__value_type<T, U>, pair<T, U>>,
            >(na, 1),
            __tree_node_destructor::<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_ref_3::<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            *mut ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>,
            T,
            _Args1,
            ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>,
            *mut T,
            _Args1,
        >(
            <unique_ptr_2<
                __tree_node<__value_type<T, U>, pair<T, U>>,
                __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
            >>::deref(&raw const h),
            na,
            *__args,
            __args_2,
        );
        (*<unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >>::get_deleter(&raw mut h))
        .__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_3(
        this: *mut Self,
        __args: *const T,
        __args_2: *const U,
    ) -> unique_ptr_2<
        __tree_node<__value_type<T, U>, pair<T, U>>,
        __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        *mut pair<T, U>: ConstructAt<T, *const U, *const T, *const U>,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >>::with_p_move(
            allocator_traits::<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>::allocate::<
                __tree_node<__value_type<T, U>, pair<T, U>>,
            >(na, 1),
            __tree_node_destructor::<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_ref_3::<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            *mut ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>,
            T,
            *const U,
            ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>,
            *const T,
            *const U,
        >(
            <unique_ptr_2<
                __tree_node<__value_type<T, U>, pair<T, U>>,
                __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
            >>::deref(&raw const h),
            na,
            *__args,
            __args_2,
        );
        (*<unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >>::get_deleter(&raw mut h))
        .__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl<T: Copy> Assign
    for __tree<__value_type<T, i32>, __map_value_compare<T, pair<T, i32>, less<T>>, allocator<pair<T, i32>>>
where
    Self: CopyAssignTree_3<T> + CopyConstructTree_3<T>,
{
    #[inline(always)]
    unsafe fn assign(this: *mut Self, __t: *const Self) -> *mut Self {
        __tree::<__value_type<T, i32>, __map_value_compare<T, pair<T, i32>, less<T>>, allocator<pair<T, i32>>>::assign(
            this, __t,
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> Assign_2
    for __tree_2<
        __value_type<i32, T>,
        __map_value_compare<i32, pair<i32, T>, less<i32>>,
        ZoneAllocator<pair<i32, T>>,
        ZoneAllocator<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>,
    >
where
    Self: CopyAssignTree_2<T> + CopyConstructTree_2<T>,
{
    #[inline(always)]
    unsafe fn assign(this: *mut Self, __t: *const Self) -> *mut Self {
        __tree_2::<
            __value_type<i32, T>,
            __map_value_compare<i32, pair<i32, T>, less<i32>>,
            ZoneAllocator<pair<i32, T>>,
            ZoneAllocator<__tree_node_2<__value_type<i32, T>, pair<i32, T>>>,
        >::assign(this, __t)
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
    Self: CopyAssignTree<T, U> + CopyConstructTree<T, U>,
{
    #[inline(always)]
    unsafe fn assign(this: *mut Self, __t: *const Self) -> *mut Self {
        __tree_2::<
            __value_type<T, U>,
            __map_value_compare<T, pair<T, U>, less<T>>,
            ZoneAllocator<pair<T, U>>,
            ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>,
        >::assign(this, __t)
    }
}

#[cfg(feature = "benchmarks")]
rt::forward!(TreeCounter as Assign: assign(this: *mut Self, __t: *const Self) -> *mut Self = Self::assign);
#[cfg(feature = "v8")]
rt::forward!(TreeStringBasicStringString as Assign: assign(this: *mut Self, __t: *const Self) -> *mut Self = Self::assign);

pub trait CopyConstructTreeU16<_Tp, T>: Sized {
    unsafe fn __copy_construct_tree(this: *mut Self, __src: *mut __tree_node_2<_Tp, T>) -> *mut __tree_node_2<_Tp, T>;
}

pub trait CopyConstructTreeBlock<_Tp, T>: Sized {
    unsafe fn __copy_construct_tree(this: *mut Self, __src: *mut __tree_node<_Tp, T>) -> *mut __tree_node<_Tp, T>;
}

pub trait CopyConstructTreeType<_Tp, T>: Sized {
    unsafe fn __copy_construct_tree(this: *mut Self, __src: *mut __tree_node<_Tp, T>) -> *mut __tree_node<_Tp, T>;
}

#[cfg(feature = "v8")]
impl<_Tp: Copy, _Compare: Copy, T: Copy> ConstructCopy
    for __tree_2<_Tp, _Compare, ZoneAllocator<T>, ZoneAllocator<__tree_node<_Tp, T>>>
where
    Self: CopyConstructTreeBlock<_Tp, T>,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, __t: *const Self) {
        __tree_2::<_Tp, _Compare, ZoneAllocator<T>, ZoneAllocator<__tree_node<_Tp, T>>>::construct_copy(this, __t)
    }
}

impl<_Tp: Copy, _Compare: Copy, T: Copy> ConstructCopy for __tree<_Tp, _Compare, allocator<T>>
where
    Self: CopyConstructTreeType<_Tp, T>,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, __t: *const Self) {
        __tree::<_Tp, _Compare, allocator<T>>::construct_copy(this, __t)
    }
}

impl<_Tp: Copy> MoveAssign for __tree<_Tp, less<_Tp>, allocator<_Tp>> {
    #[inline(always)]
    unsafe fn __move_assign(this: *mut Self, __t: *mut Self, p2: false_type) {
        __tree::<_Tp, less<_Tp>, allocator<_Tp>>::__move_assign(this, __t, p2)
    }
}

rt::forward!(TreeI32I32Allocator_2 as MoveAssign: __move_assign(this: *mut Self, __t: *mut Self, p2: false_type) = Self::__move_assign::<TreeNodeI32I32ValueType>);
rt::forward!(TreeU8ValueType as MoveAssign: __move_assign(this: *mut Self, __t: *mut Self, p2: false_type) = Self::__move_assign::<TreeNodeU8>);
rt::forward!(TreeU32PairU8 as MoveAssign: __move_assign(this: *mut Self, __t: *mut Self, p2: false_type) = Self::__move_assign::<TreeNodeU32PairU8>);
#[cfg(feature = "v8")]
rt::forward!(TreeCompilationPriority as MoveAssign: __move_assign(this: *mut Self, __t: *mut Self, p2: false_type) = Self::__move_assign::<TreeNodeCompilationPriority>);
#[cfg(feature = "benchmarks")]
rt::forward!(TreeCounter as MoveAssign: __move_assign(this: *mut Self, __t: *mut Self, p2: false_type) = Self::__move_assign_string_value_type);
#[cfg(feature = "redline")]
rt::forward!(TreeStringConst as MoveAssign: __move_assign(this: *mut Self, __t: *mut Self, p2: false_type) = TreeStringConst::__move_assign);
#[cfg(feature = "v8")]
rt::forward!(TreeU32PairCallTargetVector as MoveAssign: __move_assign(this: *mut Self, __t: *mut Self, p2: false_type) = Self::__move_assign_u32);

#[cfg(feature = "torque_base")]
impl<T: Copy> MoveAssign
    for __tree<
        __value_type<SourceId, vector<T, allocator<T>>>,
        __map_value_compare<SourceId, pair<SourceId, vector<T, allocator<T>>>, less<SourceId>>,
        allocator<pair<SourceId, vector<T, allocator<T>>>>,
    >
{
    #[inline(always)]
    unsafe fn __move_assign(this: *mut Self, __t: *mut Self, p2: false_type) {
        __tree::<
            __value_type<SourceId, vector<T, allocator<T>>>,
            __map_value_compare<SourceId, pair<SourceId, vector<T, allocator<T>>>, less<SourceId>>,
            allocator<pair<SourceId, vector<T, allocator<T>>>>,
        >::__move_assign_source_id(this, __t, p2)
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
    pub unsafe fn clear(this: *mut Self) {
        Self::destroy_with_nd::<__tree_node<__value_type<T, U>, pair<T, U>>>(
            this,
            Self::__root::<__tree_node<__value_type<T, U>, pair<T, U>>>(this),
        );
        (*this).__size = 0;
        (*this).__begin_node = Self::__end_node_mut(this);
        (*Self::__end_node_mut(this)).__left = std::ptr::null_mut::<__tree_node_base>();
    }

    pub unsafe fn __construct_node_pair(
        this: *mut Self,
        __args: *mut pair<T, U>,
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
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >>::with_p_move(
            allocator_traits::<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>::allocate::<
                __tree_node<__value_type<T, U>, pair<T, U>>,
            >(na, 1),
            __tree_node_destructor::<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_ref_value_type_pair::<
            T,
            U,
            *mut ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>,
            pair<T, U>,
            ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>,
        >(
            <unique_ptr_2<
                __tree_node<__value_type<T, U>, pair<T, U>>,
                __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
            >>::deref(&raw const h),
            na,
            *__args,
        );
        (*<unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >>::get_deleter(&raw mut h))
        .__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_pair_2(
        this: *mut Self,
        __args: *mut pair<T, U>,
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
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >>::with_p_move(
            allocator_traits::<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>::allocate::<
                __tree_node<__value_type<T, U>, pair<T, U>>,
            >(na, 1),
            __tree_node_destructor::<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_ref_value_type_pair::<
            T,
            U,
            *mut ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>,
            *mut pair<T, U>,
            ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>,
        >(
            <unique_ptr_2<
                __tree_node<__value_type<T, U>, pair<T, U>>,
                __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
            >>::deref(&raw const h),
            na,
            __args,
        );
        (*<unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >>::get_deleter(&raw mut h))
        .__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_6(
        this: *mut Self,
        __args: *mut pair<T, U>,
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
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >>::with_p_move(
            allocator_traits::<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>::allocate::<
                __tree_node<__value_type<T, U>, pair<T, U>>,
            >(na, 1),
            __tree_node_destructor::<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_ref_value_type::<
            T,
            U,
            *mut ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>,
            ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>,
        >(
            <unique_ptr_2<
                __tree_node<__value_type<T, U>, pair<T, U>>,
                __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
            >>::deref(&raw const h),
            na,
            __args,
        );
        (*<unique_ptr_2<
            __tree_node<__value_type<T, U>, pair<T, U>>,
            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, U>, pair<T, U>>>>,
        >>::get_deleter(&raw mut h))
        .__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl<_Tp: Copy, _Allocator: Copy> __tree<_Tp, less<_Tp>, _Allocator> {
    pub unsafe fn __find_equal_mut_4(
        this: *mut Self,
        __v: *const _Tp,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base>
    where
        __default_three_way_comparator<_Tp>: CallWithLhs<_Tp, _Tp>,
    {
        let mut nd = Self::__root::<__tree_node<_Tp, _Tp>>(this);
        if nd.is_null() {
            let end = Self::__end_node_mut(this);
            return pair::with_u1(end, &raw mut (*end).__left);
        }
        let mut node_ptr = Self::__root_ptr(this);
        loop {
            let comp_res = __lazy_synth_three_way_comparator::<LessVoid, _Tp, _Tp>::call::<
                _Tp,
                _Tp,
                __default_three_way_comparator<_Tp>,
            >(*__v, *__tree_node::<_Tp, _Tp>::__get_value(nd));
            if comp_res.__less_2() {
                if (*(nd as *mut __tree_end_node)).__left.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<__tree_node<_Tp, _Tp>, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_end_node)).__left,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_end_node)).__left;
                nd = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<_Tp, _Tp>>(
                    (*(nd as *mut __tree_end_node)).__left,
                );
            } else if comp_res.__greater_2() {
                if (*(nd as *mut __tree_node_base)).__right.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<__tree_node<_Tp, _Tp>, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_node_base)).__right,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_node_base)).__right;
                nd = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<_Tp, _Tp>>(
                    (*(nd as *mut __tree_node_base)).__right,
                );
            } else {
                return pair::with_u1(
                    __static_fancy_pointer_cast::<__tree_node<_Tp, _Tp>, __tree_end_node>(nd),
                    node_ptr,
                );
            }
        }
    }
}

impl<_Tp: Copy, _Allocator: Copy, T: Copy> __tree_2<_Tp, less<_Tp>, _Allocator, T> {
    pub unsafe fn __find_equal_mut_3(
        this: *mut Self,
        __v: *const _Tp,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base>
    where
        __default_three_way_comparator<_Tp>: CallWithLhs<_Tp, _Tp>,
    {
        let mut nd = Self::__root::<__tree_node_2<_Tp>>(this);
        if nd.is_null() {
            let end = Self::__end_node_mut(this);
            return pair::with_u1(end, &raw mut (*end).__left);
        }
        let mut node_ptr = Self::__root_ptr(this);
        loop {
            let comp_res = __lazy_synth_three_way_comparator::<LessVoid, _Tp, _Tp>::call::<
                _Tp,
                _Tp,
                __default_three_way_comparator<_Tp>,
            >(*__v, *<__tree_node_2<_Tp>>::__get_value(nd));
            if comp_res.__less_2() {
                if (*(nd as *mut __tree_end_node)).__left.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<__tree_node_2<_Tp>, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_end_node)).__left,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_end_node)).__left;
                nd = __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<_Tp>>(
                    (*(nd as *mut __tree_end_node)).__left,
                );
            } else if comp_res.__greater_2() {
                if (*nd).__right.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<__tree_node_2<_Tp>, __tree_end_node>(nd),
                        &raw mut (*nd).__right,
                    );
                }
                node_ptr = &raw mut (*nd).__right;
                nd = __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<_Tp>>((*nd).__right);
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<__tree_node_2<_Tp>, __tree_end_node>(nd), node_ptr);
            }
        }
    }
}

impl<T: Copy>
    __tree<__value_type<string, T>, __map_value_compare<string, pair<string, T>, LessVoid>, allocator<pair<string, T>>>
{
    pub unsafe fn __find_equal_mut<_Key: Copy, U: Copy>(
        this: *mut Self,
        __v: *const _Key,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base>
    where
        U: NewString<string, T, LessVoid> + Call<*const _Key, string, T, ()>,
    {
        let mut nd = Self::__root::<__tree_node<__value_type<string, T>, pair<string, T>>>(this);
        if nd.is_null() {
            let end = Self::__end_node_mut(this);
            return pair::with_u1(end, &raw mut (*end).__left);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = Self::value_comp_mut(this);
        let comp = <U as NewString<string, T, LessVoid>>::new(transparent);
        loop {
            let comp_res = <U as Call<*const _Key, string, T, ()>>::call(
                &raw const comp,
                __v,
                __tree_node::<__value_type<string, T>, pair<string, T>>::__get_value(nd),
            );
            if comp_res.__less_2() {
                if (*(nd as *mut __tree_end_node)).__left.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<
                            __tree_node<__value_type<string, T>, pair<string, T>>,
                            __tree_end_node,
                        >(nd),
                        &raw mut (*(nd as *mut __tree_end_node)).__left,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_end_node)).__left;
                nd = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<__value_type<string, T>, pair<string, T>>,
                >((*(nd as *mut __tree_end_node)).__left);
            } else if comp_res.__greater_2() {
                if (*(nd as *mut __tree_node_base)).__right.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<
                            __tree_node<__value_type<string, T>, pair<string, T>>,
                            __tree_end_node,
                        >(nd),
                        &raw mut (*(nd as *mut __tree_node_base)).__right,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_node_base)).__right;
                nd = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<__value_type<string, T>, pair<string, T>>,
                >((*(nd as *mut __tree_node_base)).__right);
            } else {
                return pair::with_u1(
                    __static_fancy_pointer_cast::<__tree_node<__value_type<string, T>, pair<string, T>>, __tree_end_node>(
                        nd,
                    ),
                    node_ptr,
                );
            }
        }
    }

    pub unsafe fn __find_equal_mut_string_view(
        this: *mut Self,
        __v: *const string_view,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> {
        let mut nd = Self::__root::<__tree_node<__value_type<string, T>, pair<string, T>>>(this);
        if nd.is_null() {
            let end = Self::__end_node_mut(this);
            return pair::with_u1(end, &raw mut (*end).__left);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = Self::value_comp_mut(this);
        let comp = LazySynthThreeWayComparatorMapValueCompare::<
            __map_value_compare<string, pair<string, T>, LessVoid>,
            string_view,
            pair<string, T>,
            __lazy_synth_three_way_comparator<LessVoid, string_view, string>,
        >::new(transparent);
        loop {
            let comp_res = LazySynthThreeWayComparatorMapValueCompare::<
                __map_value_compare<string, pair<string, T>, LessVoid>,
                string_view,
                pair<string, T>,
                __lazy_synth_three_way_comparator<LessVoid, string_view, string>,
            >::call_3::<string_view>(
                &raw const comp,
                *__v,
                __tree_node::<__value_type<string, T>, pair<string, T>>::__get_value(nd),
            );
            if comp_res.__less_2() {
                if (*(nd as *mut __tree_end_node)).__left.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<
                            __tree_node<__value_type<string, T>, pair<string, T>>,
                            __tree_end_node,
                        >(nd),
                        &raw mut (*(nd as *mut __tree_end_node)).__left,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_end_node)).__left;
                nd = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<__value_type<string, T>, pair<string, T>>,
                >((*(nd as *mut __tree_end_node)).__left);
            } else if comp_res.__greater_2() {
                if (*(nd as *mut __tree_node_base)).__right.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<
                            __tree_node<__value_type<string, T>, pair<string, T>>,
                            __tree_end_node,
                        >(nd),
                        &raw mut (*(nd as *mut __tree_node_base)).__right,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_node_base)).__right;
                nd = __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<__value_type<string, T>, pair<string, T>>,
                >((*(nd as *mut __tree_node_base)).__right);
            } else {
                return pair::with_u1(
                    __static_fancy_pointer_cast::<__tree_node<__value_type<string, T>, pair<string, T>>, __tree_end_node>(
                        nd,
                    ),
                    node_ptr,
                );
            }
        }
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
    pub unsafe fn __find_equal_mut<_Key: Copy, V: Copy>(
        this: *mut Self,
        __v: *const _Key,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base>
    where
        V: NewString<T, U, LessVoid> + CallF64<_Key, T, U>,
    {
        let mut nd = Self::__root::<__tree_node_2<__value_type<T, U>, pair<T, U>>>(this);
        if nd.is_null() {
            let end = Self::__end_node_mut(this);
            return pair::with_u1(end, &raw mut (*end).__left);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent::<T, U>(*Self::value_comp_mut(this));
        let comp = <V as NewString<T, U, LessVoid>>::new(&raw const transparent);
        loop {
            let comp_res = <V as CallF64<_Key, T, U>>::call(
                &raw const comp,
                *__v,
                *__tree_node_2::<__value_type<T, U>, pair<T, U>>::__get_value(nd),
            );
            if comp_res.__less_2() {
                if (*(nd as *mut __tree_end_node)).__left.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<__tree_node_2<__value_type<T, U>, pair<T, U>>, __tree_end_node>(
                            nd,
                        ),
                        &raw mut (*(nd as *mut __tree_end_node)).__left,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_end_node)).__left;
                nd = __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<__value_type<T, U>, pair<T, U>>>(
                    (*(nd as *mut __tree_end_node)).__left,
                );
            } else if comp_res.__greater_2() {
                if (*nd).__right.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<__tree_node_2<__value_type<T, U>, pair<T, U>>, __tree_end_node>(
                            nd,
                        ),
                        &raw mut (*nd).__right,
                    );
                }
                node_ptr = &raw mut (*nd).__right;
                nd = __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<__value_type<T, U>, pair<T, U>>>(
                    (*nd).__right,
                );
            } else {
                return pair::with_u1(
                    __static_fancy_pointer_cast::<__tree_node_2<__value_type<T, U>, pair<T, U>>, __tree_end_node>(nd),
                    node_ptr,
                );
            }
        }
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy> __tree_2<_Tp, less<_Tp>, ZoneAllocator<_Tp>, ZoneAllocator<__tree_node_2<_Tp>>> {
    pub unsafe fn __find_equal_mut(
        this: *mut Self,
        __v: *const _Tp,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base>
    where
        __lazy_compare_result<LessVoid, _Tp>: Less_2 + Greater_2,
    {
        let mut nd = Self::__root::<__tree_node_2<_Tp>>(this);
        if nd.is_null() {
            let end = Self::__end_node_mut(this);
            return pair::with_u1(end, &raw mut (*end).__left);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_less::<_Tp>(*Self::value_comp_mut(this));
        let comp = __lazy_synth_three_way_comparator_2::<LessVoid, _Tp>::new(&raw const transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_2::<LessVoid, _Tp>::call(
                &raw const comp,
                __v,
                <__tree_node_2<_Tp>>::__get_value(nd),
            );
            if <__lazy_compare_result<LessVoid, _Tp> as Less_2>::__less(&raw const comp_res) {
                if (*(nd as *mut __tree_end_node)).__left.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<__tree_node_2<_Tp>, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_end_node)).__left,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_end_node)).__left;
                nd = __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<_Tp>>(
                    (*(nd as *mut __tree_end_node)).__left,
                );
            } else if <__lazy_compare_result<LessVoid, _Tp> as Greater_2>::__greater(&raw const comp_res) {
                if (*nd).__right.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<__tree_node_2<_Tp>, __tree_end_node>(nd),
                        &raw mut (*nd).__right,
                    );
                }
                node_ptr = &raw mut (*nd).__right;
                nd = __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<_Tp>>((*nd).__right);
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<__tree_node_2<_Tp>, __tree_end_node>(nd), node_ptr);
            }
        }
    }
}

pub trait AsTransparent<T, _ArgumentType>: Sized {
    unsafe fn __as_transparent(p1: Self) -> T;
}

pub trait Less_2: Sized {
    unsafe fn __less(this: *const Self) -> bool;
}

pub trait Less_3: Sized {
    unsafe fn __less(this: *const Self) -> bool;
}

pub trait Less_4: Sized {
    unsafe fn __less(this: *const Self) -> bool;
}

pub trait Greater_2: Sized {
    unsafe fn __greater(this: *const Self) -> bool;
}

pub trait Greater_3: Sized {
    unsafe fn __greater(this: *const Self) -> bool;
}

pub trait Greater_4: Sized {
    unsafe fn __greater(this: *const Self) -> bool;
}

pub trait NewString<T, U, V>: Sized {
    unsafe fn new(__comp: *const __map_value_compare<T, pair<T, U>, V>) -> Self;
}

pub trait Call<T, U, V, W>: Sized {
    unsafe fn call(this: *const Self, __lhs: T, __rhs: *const pair<U, V>) -> __eager_compare_result;
}

pub trait CallF64<_LHS, T, U>: Sized {
    unsafe fn call(this: *const Self, __lhs: _LHS, __rhs: pair<T, U>) -> __eager_compare_result;
}

impl<_Tp: Copy, _Allocator: Copy> FindEqualI32Pair<_Tp, (), ()> for __tree<_Tp, less<_Tp>, _Allocator>
where
    __default_three_way_comparator<_Tp>: CallWithLhs<_Tp, _Tp>,
{
    #[inline(always)]
    unsafe fn __find_equal(this: *mut Self, __v: *const _Tp) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> {
        __tree::<_Tp, less<_Tp>, _Allocator>::__find_equal_mut_4(this, __v)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(__tree<RuneRange, RuneRangeLess, allocator<RuneRange>> as FindEqualI32Pair<RuneRange, (), ()>: __find_equal(this: *mut Self, __v: *const RuneRange) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> = __tree::<RuneRange, RuneRangeLess, allocator<RuneRange>>::__find_equal_mut);

impl<T: Copy> FindEqualI32Pair<string_view, (), ()>
    for __tree<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, LessVoid>,
        allocator<pair<string, T>>,
    >
{
    #[inline(always)]
    unsafe fn __find_equal(
        this: *mut Self,
        __v: *const string_view,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> {
        __tree::<
            __value_type<string, T>,
            __map_value_compare<string, pair<string, T>, LessVoid>,
            allocator<pair<string, T>>,
        >::__find_equal_mut_string_view(this, __v)
    }
}

#[cfg(feature = "v8")]
impl<_Key: Copy, _Tp: Copy, _Compare: Copy, T: Copy, U: Copy, V: Copy, W: Copy> FindEqualAstRawString<_Key, U, V, W>
    for __tree_2<_Tp, _Compare, ZoneAllocator<T>, ZoneAllocator<__tree_node<_Tp, T>>>
where
    _Compare: AsTransparent<U, V>,
    W: New<U> + CallTopLevelLiveRange<_Key, T, LessVoid, V>,
    __lazy_compare_result<LessVoid, V>: Less_2 + Greater_2,
{
    #[inline(always)]
    unsafe fn __find_equal(
        this: *mut Self,
        __v: *const _Key,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> {
        __tree_2::<_Tp, _Compare, ZoneAllocator<T>, ZoneAllocator<__tree_node<_Tp, T>>>::__find_equal_mut::<_Key, U, V, W>(
            this, __v,
        )
    }
}

impl<_Key: Copy, T: Copy, U: Copy, _Allocator: Copy, V: Copy, W: Copy> FindEqualI32Pair<_Key, V, W>
    for __tree<__value_type<T, U>, __map_value_compare<T, pair<T, U>, less<T>>, _Allocator>
where
    V: NewString<T, U, LessVoid> + Call<*const _Key, T, U, W>,
{
    #[inline(always)]
    unsafe fn __find_equal(
        this: *mut Self,
        __v: *const _Key,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> {
        __tree::<__value_type<T, U>, __map_value_compare<T, pair<T, U>, less<T>>, _Allocator>::__find_equal_mut::<
            _Key,
            V,
            W,
        >(this, __v)
    }
}

#[cfg(feature = "v8")]
impl<_Key: Copy, T: Copy, U: Copy, V: Copy> FindEqualAstRawString<_Key, V, (), ()>
    for __tree_2<
        __value_type<T, U>,
        __map_value_compare<T, pair<T, U>, less<T>>,
        ZoneAllocator<pair<T, U>>,
        ZoneAllocator<__tree_node_2<__value_type<T, U>, pair<T, U>>>,
    >
where
    V: NewString<T, U, LessVoid> + CallF64<_Key, T, U>,
{
    #[inline(always)]
    unsafe fn __find_equal(
        this: *mut Self,
        __v: *const _Key,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> {
        __tree_2::<
            __value_type<T, U>,
            __map_value_compare<T, pair<T, U>, less<T>>,
            ZoneAllocator<pair<T, U>>,
            ZoneAllocator<__tree_node_2<__value_type<T, U>, pair<T, U>>>,
        >::__find_equal_mut::<_Key, V>(this, __v)
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy> FindEqualAstRawString<_Tp, (), (), ()>
    for __tree_2<_Tp, less<_Tp>, ZoneAllocator<_Tp>, ZoneAllocator<__tree_node_2<_Tp>>>
where
    __lazy_compare_result<LessVoid, _Tp>: Less_2 + Greater_2,
{
    #[inline(always)]
    unsafe fn __find_equal(this: *mut Self, __v: *const _Tp) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> {
        __tree_2::<_Tp, less<_Tp>, ZoneAllocator<_Tp>, ZoneAllocator<__tree_node_2<_Tp>>>::__find_equal_mut(this, __v)
    }
}

impl<T: Copy>
    __tree<__value_type<usize, T>, __map_value_compare<usize, pair<usize, T>, less<usize>>, allocator<pair<usize, T>>>
{
    #[cfg(feature = "v8")]
    pub unsafe fn __find_equal_tree_const_iterator(
        this: *mut Self,
        __hint: __tree_const_iterator<__value_type<usize, T>, *mut __tree_node<__value_type<usize, T>, pair<usize, T>>>,
        __dummy: *mut *mut __tree_node_base,
        __v: *const pair<usize, T>,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> {
        if eq_tree_const_iterator::<__value_type<usize, T>, __tree_node<__value_type<usize, T>, pair<usize, T>>>(__hint, __tree_const_iterator::<__value_type<usize, T>, *mut __tree_node<__value_type<usize, T>, pair<usize, T>>>::from___tree_iterator(Self::end_mut::<__tree_node<__value_type<usize, T>, pair<usize, T>>>(this))) || (*Self::value_comp_mut(this)).call_2(*__v, *__tree_const_iterator::<__value_type<usize, T>, *mut __tree_node<__value_type<usize, T>, pair<usize, T>>>::deref::<pair<usize, T>>(&raw const __hint)) {
            // check before
            // __v < *__hint
            let mut prior = __hint;
            if eq_tree_const_iterator::<__value_type<usize, T>, __tree_node<__value_type<usize, T>, pair<usize, T>>>(prior, __tree_const_iterator::<__value_type<usize, T>, *mut __tree_node<__value_type<usize, T>, pair<usize, T>>>::from___tree_iterator(Self::begin_mut::<__tree_node<__value_type<usize, T>, pair<usize, T>>>(this))) || {
                let object = Self::value_comp_mut(this) as *const __map_value_compare<usize, pair<usize, T>, less<usize>>;
                let p = __tree_const_iterator::<__value_type<usize, T>, *mut __tree_node<__value_type<usize, T>, pair<usize, T>>>::deref::<pair<usize, T>>(__tree_const_iterator::<__value_type<usize, T>, *mut __tree_node<__value_type<usize, T>, pair<usize, T>>>::dec(&raw mut prior));
                (*object).call_2(*p, *__v)
            } {
                // *prev(__hint) < __v < *__hint
                if (*__hint.__ptr).__left.is_null() {
                    return pair::with_u1(__hint.__ptr, &raw mut (*__hint.__ptr).__left);
                }
                return pair::with_u1(prior.__ptr, &raw mut (*__static_fancy_pointer_cast::<__tree_end_node, __tree_node<__value_type<usize, T>, pair<usize, T>>>(prior.__ptr)).base.__right);
            }
            // __v <= *prev(__hint)
            return Self::__find_equal_mut_5::<pair<usize, T>, LazySynthThreeWayComparatorMapValueComparePair<__map_value_compare<usize, pair<usize, T>, LessVoid>, pair<usize, T>, __lazy_synth_three_way_comparator<LessVoid, usize, usize>>>(this, __v);
        }
        if (*Self::value_comp_mut(this)).call_2(*__tree_const_iterator::<__value_type<usize, T>, *mut __tree_node<__value_type<usize, T>, pair<usize, T>>>::deref::<pair<usize, T>>(&raw const __hint), *__v) {
            // check after
            // *__hint < __v
            let next = iterator::next::<__tree_const_iterator<__value_type<usize, T>, *mut __tree_node<__value_type<usize, T>, pair<usize, T>>>>(__hint, 1);
            if eq_tree_const_iterator::<__value_type<usize, T>, __tree_node<__value_type<usize, T>, pair<usize, T>>>(next, __tree_const_iterator::<__value_type<usize, T>, *mut __tree_node<__value_type<usize, T>, pair<usize, T>>>::from___tree_iterator(Self::end_mut::<__tree_node<__value_type<usize, T>, pair<usize, T>>>(this))) || (*Self::value_comp_mut(this)).call_2(*__v, *__tree_const_iterator::<__value_type<usize, T>, *mut __tree_node<__value_type<usize, T>, pair<usize, T>>>::deref::<pair<usize, T>>(&raw const next)) {
                // *__hint < __v < *std::next(__hint)
                if (*__tree_const_iterator::<__value_type<usize, T>, *mut __tree_node<__value_type<usize, T>, pair<usize, T>>>::__get_np(&raw const __hint)).base.__right.is_null() {
                    return pair::with_u1(__hint.__ptr, &raw mut (*__static_fancy_pointer_cast::<__tree_end_node, __tree_node<__value_type<usize, T>, pair<usize, T>>>(__hint.__ptr)).base.__right);
                }
                return pair::with_u1(next.__ptr, &raw mut (*next.__ptr).__left);
            }
            // *next(__hint) <= __v
            return Self::__find_equal_mut_5::<pair<usize, T>, LazySynthThreeWayComparatorMapValueComparePair<__map_value_compare<usize, pair<usize, T>, LessVoid>, pair<usize, T>, __lazy_synth_three_way_comparator<LessVoid, usize, usize>>>(this, __v);
        }
        // else __v == *__hint
        *__dummy = __static_fancy_pointer_cast::<__tree_end_node, __tree_node_base>(__hint.__ptr);
        pair::with_u1(__hint.__ptr, __dummy)
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __find_equal_tree_const_iterator_usize(
        this: *mut Self,
        __hint: __tree_const_iterator<__value_type<usize, T>, *mut __tree_node<__value_type<usize, T>, pair<usize, T>>>,
        __dummy: *mut *mut __tree_node_base,
        __v: *const usize,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> {
        if eq_tree_const_iterator::<__value_type<usize, T>, __tree_node<__value_type<usize, T>, pair<usize, T>>>(__hint, __tree_const_iterator::<__value_type<usize, T>, *mut __tree_node<__value_type<usize, T>, pair<usize, T>>>::from___tree_iterator(Self::end_mut::<__tree_node<__value_type<usize, T>, pair<usize, T>>>(this))) || (*Self::value_comp_mut(this)).call_x_2(*__v, *__tree_const_iterator::<__value_type<usize, T>, *mut __tree_node<__value_type<usize, T>, pair<usize, T>>>::deref::<pair<usize, T>>(&raw const __hint)) {
            // check before
            // __v < *__hint
            let mut prior = __hint;
            if eq_tree_const_iterator::<__value_type<usize, T>, __tree_node<__value_type<usize, T>, pair<usize, T>>>(prior, __tree_const_iterator::<__value_type<usize, T>, *mut __tree_node<__value_type<usize, T>, pair<usize, T>>>::from___tree_iterator(Self::begin_mut::<__tree_node<__value_type<usize, T>, pair<usize, T>>>(this))) || {
                let object = Self::value_comp_mut(this) as *const __map_value_compare<usize, pair<usize, T>, less<usize>>;
                let p = __tree_const_iterator::<__value_type<usize, T>, *mut __tree_node<__value_type<usize, T>, pair<usize, T>>>::deref::<pair<usize, T>>(__tree_const_iterator::<__value_type<usize, T>, *mut __tree_node<__value_type<usize, T>, pair<usize, T>>>::dec(&raw mut prior));
                (*object).call_y_2(*p, *__v)
            } {
                // *prev(__hint) < __v < *__hint
                if (*__hint.__ptr).__left.is_null() {
                    return pair::with_u1(__hint.__ptr, &raw mut (*__hint.__ptr).__left);
                }
                return pair::with_u1(prior.__ptr, &raw mut (*__static_fancy_pointer_cast::<__tree_end_node, __tree_node<__value_type<usize, T>, pair<usize, T>>>(prior.__ptr)).base.__right);
            }
            // __v <= *prev(__hint)
            return Self::__find_equal_mut_5::<usize, LazySynthThreeWayComparatorMapValueCompare<__map_value_compare<usize, pair<usize, T>, LessVoid>, usize, pair<usize, T>, __lazy_synth_three_way_comparator<LessVoid, usize, usize>>>(this, __v);
        }
        if (*Self::value_comp_mut(this)).call_y_2(*__tree_const_iterator::<__value_type<usize, T>, *mut __tree_node<__value_type<usize, T>, pair<usize, T>>>::deref::<pair<usize, T>>(&raw const __hint), *__v) {
            // check after
            // *__hint < __v
            let next = iterator::next::<__tree_const_iterator<__value_type<usize, T>, *mut __tree_node<__value_type<usize, T>, pair<usize, T>>>>(__hint, 1);
            if eq_tree_const_iterator::<__value_type<usize, T>, __tree_node<__value_type<usize, T>, pair<usize, T>>>(next, __tree_const_iterator::<__value_type<usize, T>, *mut __tree_node<__value_type<usize, T>, pair<usize, T>>>::from___tree_iterator(Self::end_mut::<__tree_node<__value_type<usize, T>, pair<usize, T>>>(this))) || (*Self::value_comp_mut(this)).call_x_2(*__v, *__tree_const_iterator::<__value_type<usize, T>, *mut __tree_node<__value_type<usize, T>, pair<usize, T>>>::deref::<pair<usize, T>>(&raw const next)) {
                // *__hint < __v < *std::next(__hint)
                if (*__tree_const_iterator::<__value_type<usize, T>, *mut __tree_node<__value_type<usize, T>, pair<usize, T>>>::__get_np(&raw const __hint)).base.__right.is_null() {
                    return pair::with_u1(__hint.__ptr, &raw mut (*__static_fancy_pointer_cast::<__tree_end_node, __tree_node<__value_type<usize, T>, pair<usize, T>>>(__hint.__ptr)).base.__right);
                }
                return pair::with_u1(next.__ptr, &raw mut (*next.__ptr).__left);
            }
            // *next(__hint) <= __v
            return Self::__find_equal_mut_5::<usize, LazySynthThreeWayComparatorMapValueCompare<__map_value_compare<usize, pair<usize, T>, LessVoid>, usize, pair<usize, T>, __lazy_synth_three_way_comparator<LessVoid, usize, usize>>>(this, __v);
        }
        // else __v == *__hint
        *__dummy = __static_fancy_pointer_cast::<__tree_end_node, __tree_node_base>(__hint.__ptr);
        pair::with_u1(__hint.__ptr, __dummy)
    }
}

pub trait NewWithP<T, _Dp>: Sized {
    unsafe fn new(__p: *mut T, __d: _Dp) -> Self;
}

pub trait Deref<_Tp, _Ptr>: Sized {
    unsafe fn deref(this: *const Self) -> _Ptr;
}

pub trait GetDeleter<_Dp>: Sized {
    unsafe fn get_deleter(this: *mut Self) -> *mut _Dp;
}

impl<T: Copy, _Args1: Copy>
    __tree<__value_type<T, _Args1>, __map_value_compare<T, pair<T, _Args1>, less<T>>, allocator<pair<T, _Args1>>>
{
    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_move<U: Copy, _Args0: Copy>(
        this: *mut Self,
        __args: *mut U,
        __args_2: *mut _Args1,
    ) -> unique_ptr_2<
        __tree_node<__value_type<T, _Args1>, pair<T, _Args1>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<T, _Args1>, pair<T, _Args1>>>>,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<T, _Args1>, pair<T, _Args1>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<T, _Args1>, pair<T, _Args1>>>>,
        >: rt::Destroy,
        *mut pair<T, _Args1>: ConstructAt<U, *mut _Args1, _Args0, _Args1>,
    {
        let na = Self::__node_alloc_mut::<allocator<__tree_node<__value_type<T, _Args1>, pair<T, _Args1>>>>(this);
        let mut h = <unique_ptr_2<
            __tree_node<__value_type<T, _Args1>, pair<T, _Args1>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<T, _Args1>, pair<T, _Args1>>>>,
        >>::with_p_move(
            allocator_traits::<allocator<__tree_node<__value_type<T, _Args1>, pair<T, _Args1>>>>::allocate::<
                __tree_node<__value_type<T, _Args1>, pair<T, _Args1>>,
            >(na, 1),
            __tree_node_destructor::<allocator<__tree_node<__value_type<T, _Args1>, pair<T, _Args1>>>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_ref_3::<
            __tree_node<__value_type<T, _Args1>, pair<T, _Args1>>,
            allocator<__tree_node<__value_type<T, _Args1>, pair<T, _Args1>>>,
            U,
            *mut _Args1,
            allocator<__tree_node<__value_type<T, _Args1>, pair<T, _Args1>>>,
            _Args0,
            _Args1,
        >(
            <unique_ptr_2<
                __tree_node<__value_type<T, _Args1>, pair<T, _Args1>>,
                __tree_node_destructor<allocator<__tree_node<__value_type<T, _Args1>, pair<T, _Args1>>>>,
            >>::deref(&raw const h),
            *na,
            *__args,
            __args_2,
        );
        (*<unique_ptr_2<
            __tree_node<__value_type<T, _Args1>, pair<T, _Args1>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<T, _Args1>, pair<T, _Args1>>>>,
        >>::get_deleter(&raw mut h))
        .__value_constructed = true;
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
    pub unsafe fn __construct_node_string_pair<U: Copy>(this: *mut Self, __args: *const pair<string, string>) -> U
    where
        U: rt::Destroy
            + NewWithP<TreeNodeStringConst, __tree_node_destructor<allocator<TreeNodeStringConst>>>
            + Deref<TreeNodeStringConst, *mut TreeNodeStringConst>
            + GetDeleter<__tree_node_destructor<allocator<TreeNodeStringConst>>>,
    {
        let na = Self::__node_alloc_mut::<allocator<TreeNodeStringConst>>(this);
        let mut h = <U as NewWithP<TreeNodeStringConst, __tree_node_destructor<allocator<TreeNodeStringConst>>>>::new(
            allocator_traits::<allocator<TreeNodeStringConst>>::allocate::<TreeNodeStringConst>(na, 1),
            __tree_node_destructor::<allocator<TreeNodeStringConst>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_string_value_type(
            <U as Deref<TreeNodeStringConst, *mut TreeNodeStringConst>>::deref(&raw const h),
            *na,
            __args,
        );
        (*<U as GetDeleter<__tree_node_destructor<allocator<TreeNodeStringConst>>>>::get_deleter(&raw mut h))
            .__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy, W: Copy>
    __tree_2<__value_type<T, U>, __map_value_compare<T, pair<T, U>, V>, ZoneAllocator<pair<T, U>>, ZoneAllocator<W>>
{
    pub unsafe fn __construct_node_ref_2(
        this: *mut Self,
        __args: *const T,
        __args_2: *mut U,
    ) -> unique_ptr_2<W, __tree_node_destructor<ZoneAllocator<W>>>
    where
        unique_ptr_2<W, __tree_node_destructor<ZoneAllocator<W>>>: rt::Destroy,
        W: ConstructWithNaWrapperTypeInfo<*mut ZoneAllocator<W>, T, U, ZoneAllocator<W>, *const T, *mut U>,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<W, __tree_node_destructor<ZoneAllocator<W>>>>::with_p_move(
            allocator_traits::<ZoneAllocator<W>>::allocate::<W>(na, 1),
            __tree_node_destructor::<ZoneAllocator<W>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_ref_3::<W, *mut ZoneAllocator<W>, T, U, ZoneAllocator<W>, *const T, *mut U>(
            <unique_ptr_2<W, __tree_node_destructor<ZoneAllocator<W>>>>::deref(&raw const h),
            na,
            *__args,
            *__args_2,
        );
        (*<unique_ptr_2<W, __tree_node_destructor<ZoneAllocator<W>>>>::get_deleter(&raw mut h)).__value_constructed =
            true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node<X: Copy, Y: Copy, _Args0: Copy, _Args1: Copy>(
        this: *mut Self,
        __args: *mut X,
        __args_2: *mut Y,
    ) -> unique_ptr_2<W, __tree_node_destructor<ZoneAllocator<W>>>
    where
        unique_ptr_2<W, __tree_node_destructor<ZoneAllocator<W>>>: rt::Destroy,
        W: ConstructWithNaWrapperTypeInfo<*mut ZoneAllocator<W>, X, Y, ZoneAllocator<W>, _Args0, _Args1>,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<W, __tree_node_destructor<ZoneAllocator<W>>>>::with_p_move(
            allocator_traits::<ZoneAllocator<W>>::allocate::<W>(na, 1),
            __tree_node_destructor::<ZoneAllocator<W>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_ref_3::<W, *mut ZoneAllocator<W>, X, Y, ZoneAllocator<W>, _Args0, _Args1>(
            <unique_ptr_2<W, __tree_node_destructor<ZoneAllocator<W>>>>::deref(&raw const h),
            na,
            *__args,
            *__args_2,
        );
        (*<unique_ptr_2<W, __tree_node_destructor<ZoneAllocator<W>>>>::get_deleter(&raw mut h)).__value_constructed =
            true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_tuple<_Args1: Copy, _Args2: Copy, const N: usize>(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut _Args1,
        __args_3: *mut _Args2,
    ) -> unique_ptr_2<W, __tree_node_destructor<ZoneAllocator<W>>>
    where
        unique_ptr_2<W, __tree_node_destructor<ZoneAllocator<W>>>: rt::Destroy,
        *mut W: ConstructAtI32PiecewiseConstructT<
                *mut ZoneAllocator<W>,
                piecewise_construct_t,
                _Args1,
                _Args2,
                *mut ZoneAllocator<W>,
                *const piecewise_construct_t,
                _Args1,
                _Args2,
                (),
                N,
            >,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<W, __tree_node_destructor<ZoneAllocator<W>>>>::with_p_move(
            allocator_traits::<ZoneAllocator<W>>::allocate::<W>(na, 1),
            __tree_node_destructor::<ZoneAllocator<W>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        <*mut W as ConstructAtI32PiecewiseConstructT<
            *mut ZoneAllocator<W>,
            piecewise_construct_t,
            _Args1,
            _Args2,
            *mut ZoneAllocator<W>,
            *const piecewise_construct_t,
            _Args1,
            _Args2,
            (),
            N,
        >>::__construct_at(
            <unique_ptr_2<W, __tree_node_destructor<ZoneAllocator<W>>>>::deref(&raw const h),
            na,
            *__args,
            *__args_2,
            *__args_3,
        );
        (*<unique_ptr_2<W, __tree_node_destructor<ZoneAllocator<W>>>>::get_deleter(&raw mut h)).__value_constructed =
            true;
        core::mem::forget(_h);
        h
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TreeI32I32Allocator_2 {
    #[cfg(feature = "unittests")]
    pub unsafe fn __construct_node_tuple_tuple<_Args1: Copy, _Args2: Copy, T: Copy, U: Copy>(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: _Args1,
        __args_3: _Args2,
    ) -> unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>>
    where
        pair<i32, i32>: NewPiecewiseConstructTI32<_Args1, _Args2, T, U>,
    {
        let na = Self::__node_alloc_mut::<allocator<TreeNodeI32I32ValueType>>(this);
        let mut h = <unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>>>::with_p_move(allocator_traits::<allocator<TreeNodeI32I32ValueType>>::allocate::<TreeNodeI32I32ValueType>(na, 1), __tree_node_destructor::<allocator<TreeNodeI32I32ValueType>>::new(na, false));
        let _h = rt::guard(&raw mut h);
        __construct_at_ref_tuple_i32::<
            allocator<TreeNodeI32I32ValueType>,
            _Args1,
            _Args2,
            allocator<TreeNodeI32I32ValueType>,
            T,
            U,
        >(
            <unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>>>::deref(
                &raw const h,
            ),
            *na,
            __args,
            __args_2,
            __args_3,
        );
        (*<unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<allocator<TreeNodeI32I32ValueType>>>>::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl<T: Copy> __tree<__value_type<u32, T>, __map_value_compare<u32, pair<u32, T>, less<u32>>, allocator<pair<u32, T>>> {
    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_u32_pair(
        this: *mut Self,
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
        let na = Self::__node_alloc_mut::<allocator<__tree_node_2<__value_type<u32, T>, pair<u32, T>>>>(this);
        let mut h = <unique_ptr_2<
            __tree_node_2<__value_type<u32, T>, pair<u32, T>>,
            __tree_node_destructor<allocator<__tree_node_2<__value_type<u32, T>, pair<u32, T>>>>,
        >>::with_p_move(
            allocator_traits::<allocator<__tree_node_2<__value_type<u32, T>, pair<u32, T>>>>::allocate::<
                __tree_node_2<__value_type<u32, T>, pair<u32, T>>,
            >(na, 1),
            __tree_node_destructor::<allocator<__tree_node_2<__value_type<u32, T>, pair<u32, T>>>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_u32_value_type::<T>(
            <unique_ptr_2<
                __tree_node_2<__value_type<u32, T>, pair<u32, T>>,
                __tree_node_destructor<allocator<__tree_node_2<__value_type<u32, T>, pair<u32, T>>>>,
            >>::deref(&raw const h),
            *na,
            __args,
        );
        (*<unique_ptr_2<
            __tree_node_2<__value_type<u32, T>, pair<u32, T>>,
            __tree_node_destructor<allocator<__tree_node_2<__value_type<u32, T>, pair<u32, T>>>>,
        >>::get_deleter(&raw mut h))
        .__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    __tree<
        __value_type<*mut T, HeadAndTail>,
        __map_value_compare<*mut T, pair<*mut T, HeadAndTail>, less<*mut T>>,
        allocator<pair<*mut T, HeadAndTail>>,
    >
{
    pub unsafe fn __construct_node_ptr(
        this: *mut Self,
        __args: *const pair<*mut T, HeadAndTail>,
    ) -> unique_ptr_2<
        __tree_node<__value_type<*mut T, HeadAndTail>, pair<*mut T, HeadAndTail>>,
        __tree_node_destructor<allocator<__tree_node<__value_type<*mut T, HeadAndTail>, pair<*mut T, HeadAndTail>>>>,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<*mut T, HeadAndTail>, pair<*mut T, HeadAndTail>>,
            __tree_node_destructor<
                allocator<__tree_node<__value_type<*mut T, HeadAndTail>, pair<*mut T, HeadAndTail>>>,
            >,
        >: rt::Destroy,
    {
        let na = Self::__node_alloc_mut::<
            allocator<__tree_node<__value_type<*mut T, HeadAndTail>, pair<*mut T, HeadAndTail>>>,
        >(this);
        let mut h = <unique_ptr_2<__tree_node<__value_type<*mut T, HeadAndTail>, pair<*mut T, HeadAndTail>>, __tree_node_destructor<allocator<__tree_node<__value_type<*mut T, HeadAndTail>, pair<*mut T, HeadAndTail>>>>>>::with_p_move(allocator_traits::<allocator<__tree_node<__value_type<*mut T, HeadAndTail>, pair<*mut T, HeadAndTail>>>>::allocate::<__tree_node<__value_type<*mut T, HeadAndTail>, pair<*mut T, HeadAndTail>>>(na, 1), __tree_node_destructor::<allocator<__tree_node<__value_type<*mut T, HeadAndTail>, pair<*mut T, HeadAndTail>>>>::new(na, false));
        let _h = rt::guard(&raw mut h);
        __construct_at_ref_tree_node_2::<
            __value_type<*mut T, HeadAndTail>,
            pair<*mut T, HeadAndTail>,
            allocator<__tree_node<__value_type<*mut T, HeadAndTail>, pair<*mut T, HeadAndTail>>>,
            allocator<__tree_node<__value_type<*mut T, HeadAndTail>, pair<*mut T, HeadAndTail>>>,
        >(
            <unique_ptr_2<
                __tree_node<__value_type<*mut T, HeadAndTail>, pair<*mut T, HeadAndTail>>,
                __tree_node_destructor<
                    allocator<__tree_node<__value_type<*mut T, HeadAndTail>, pair<*mut T, HeadAndTail>>>,
                >,
            >>::deref(&raw const h),
            *na,
            __args,
        );
        (*<unique_ptr_2<
            __tree_node<__value_type<*mut T, HeadAndTail>, pair<*mut T, HeadAndTail>>,
            __tree_node_destructor<
                allocator<__tree_node<__value_type<*mut T, HeadAndTail>, pair<*mut T, HeadAndTail>>>,
            >,
        >>::get_deleter(&raw mut h))
        .__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

#[cfg(feature = "v8")]
impl TreeAssessment {
    pub unsafe fn __construct_node_instruction_operand<T: Copy>(
        this: *mut Self,
        __args: *mut pair<InstructionOperand, *mut T>,
    ) -> unique_ptr_2<TreeNodeAssessment, __tree_node_destructor<ZoneAllocator<TreeNodeAssessment>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h =
            <unique_ptr_2<TreeNodeAssessment, __tree_node_destructor<ZoneAllocator<TreeNodeAssessment>>>>::with_p_move(
                allocator_traits::<ZoneAllocator<TreeNodeAssessment>>::allocate::<TreeNodeAssessment>(na, 1),
                __tree_node_destructor::<ZoneAllocator<TreeNodeAssessment>>::new(na, false),
            );
        let _h = rt::guard(&raw mut h);
        __construct_at_instruction_operand_value_type::<T>(
            <unique_ptr_2<TreeNodeAssessment, __tree_node_destructor<ZoneAllocator<TreeNodeAssessment>>>>::deref(
                &raw const h,
            ),
            na,
            *__args,
        );
        (*<unique_ptr_2<TreeNodeAssessment, __tree_node_destructor<ZoneAllocator<TreeNodeAssessment>>>>::get_deleter(
            &raw mut h,
        ))
        .__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy>
    __tree_2<
        __value_type<T, ZoneVector<T>>,
        __map_value_compare<T, pair<T, ZoneVector<T>>, less<T>>,
        ZoneAllocator<pair<T, ZoneVector<T>>>,
        ZoneAllocator<__tree_node<__value_type<T, ZoneVector<T>>, pair<T, ZoneVector<T>>>>,
    >
{
    pub unsafe fn __construct_node_pair_3(
        this: *mut Self,
        __args: *mut pair<T, ZoneVector<T>>,
    ) -> unique_ptr_2<
        __tree_node<__value_type<T, ZoneVector<T>>, pair<T, ZoneVector<T>>>,
        __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, ZoneVector<T>>, pair<T, ZoneVector<T>>>>>,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<T, ZoneVector<T>>, pair<T, ZoneVector<T>>>,
            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, ZoneVector<T>>, pair<T, ZoneVector<T>>>>>,
        >: rt::Destroy,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<__tree_node<__value_type<T, ZoneVector<T>>, pair<T, ZoneVector<T>>>, __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, ZoneVector<T>>, pair<T, ZoneVector<T>>>>>>>::with_p_move(allocator_traits::<ZoneAllocator<__tree_node<__value_type<T, ZoneVector<T>>, pair<T, ZoneVector<T>>>>>::allocate::<__tree_node<__value_type<T, ZoneVector<T>>, pair<T, ZoneVector<T>>>>(na, 1), __tree_node_destructor::<ZoneAllocator<__tree_node<__value_type<T, ZoneVector<T>>, pair<T, ZoneVector<T>>>>>::new(na, false));
        let _h = rt::guard(&raw mut h);
        __construct_at_ref_value_type_pair_2::<
            T,
            ZoneVector<T>,
            *mut ZoneAllocator<__tree_node<__value_type<T, ZoneVector<T>>, pair<T, ZoneVector<T>>>>,
            ZoneAllocator<__tree_node<__value_type<T, ZoneVector<T>>, pair<T, ZoneVector<T>>>>,
        >(
            <unique_ptr_2<
                __tree_node<__value_type<T, ZoneVector<T>>, pair<T, ZoneVector<T>>>,
                __tree_node_destructor<
                    ZoneAllocator<__tree_node<__value_type<T, ZoneVector<T>>, pair<T, ZoneVector<T>>>>,
                >,
            >>::deref(&raw const h),
            na,
            __args,
        );
        (*<unique_ptr_2<
            __tree_node<__value_type<T, ZoneVector<T>>, pair<T, ZoneVector<T>>>,
            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, ZoneVector<T>>, pair<T, ZoneVector<T>>>>>,
        >>::get_deleter(&raw mut h))
        .__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

#[cfg(feature = "torque_base")]
impl<_Tp: Copy, T: Copy, _Compare: Copy>
    ConstructNodeItem<
        _Tp,
        unique_ptr_2<__tree_node<_Tp, _Tp>, __tree_node_destructor<allocator<__tree_node<_Tp, _Tp>>>>,
        *const T,
    > for __tree<_Tp, _Compare, allocator<_Tp>>
where
    unique_ptr_2<__tree_node<_Tp, _Tp>, __tree_node_destructor<allocator<__tree_node<_Tp, _Tp>>>>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn __construct_node(
        this: *mut Self,
        __args: _Tp,
    ) -> unique_ptr_2<__tree_node<_Tp, _Tp>, __tree_node_destructor<allocator<__tree_node<_Tp, _Tp>>>> {
        __tree::<_Tp, _Compare, allocator<_Tp>>::__construct_node_8(this, __args)
    }
}

#[cfg(feature = "torque_base")]
impl<T: Copy, U: Copy>
    ConstructNode<
        *mut pair<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
        unique_ptr_2<
            __tree_node<
                __value_type<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
                pair<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
            >,
            __tree_node_destructor<
                allocator<
                    __tree_node<
                        __value_type<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
                        pair<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
                    >,
                >,
            >,
        >,
        pair<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
    >
    for __tree<
        __value_type<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
        __map_value_compare<T, pair<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>, U>,
        allocator<pair<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>>,
    >
where
    unique_ptr_2<
        __tree_node<
            __value_type<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
            pair<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
        >,
        __tree_node_destructor<
            allocator<
                __tree_node<
                    __value_type<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
                    pair<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
                >,
            >,
        >,
    >: rt::Destroy,
{
    #[inline(always)]
    unsafe fn __construct_node(
        this: *mut Self,
        __args: *mut pair<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
    ) -> unique_ptr_2<
        __tree_node<
            __value_type<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
            pair<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
        >,
        __tree_node_destructor<
            allocator<
                __tree_node<
                    __value_type<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
                    pair<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
                >,
            >,
        >,
    > {
        __tree::<
            __value_type<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
            __map_value_compare<T, pair<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>, U>,
            allocator<pair<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>>,
        >::__construct_node_7::<
            *mut pair<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
            unique_ptr_2<
                __tree_node<
                    __value_type<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
                    pair<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
                >,
                __tree_node_destructor<
                    allocator<
                        __tree_node<
                            __value_type<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
                            pair<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
                        >,
                    >,
                >,
            >,
            __tree_node<
                __value_type<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
                pair<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
            >,
            pair<T, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>,
        >(this, __args)
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(TreeAnnotationParameter as ConstructNode<*mut pair<string, pair<AnnotationParameter, SourcePosition>>, unique_ptr_2<TreeNodeAnnotationParameter, __tree_node_destructor<allocator<TreeNodeAnnotationParameter>>>, pair<string, pair<AnnotationParameter, SourcePosition>>>: __construct_node(this: *mut Self, __args: *mut pair<string, pair<AnnotationParameter, SourcePosition>>) -> unique_ptr_2<TreeNodeAnnotationParameter, __tree_node_destructor<allocator<TreeNodeAnnotationParameter>>> = Self::__construct_node_7::<*mut pair<string, pair<AnnotationParameter, SourcePosition>>, unique_ptr_2<TreeNodeAnnotationParameter, __tree_node_destructor<allocator<TreeNodeAnnotationParameter>>>, TreeNodeAnnotationParameter, pair<string, pair<AnnotationParameter, SourcePosition>>>);

#[cfg(feature = "torque_base")]
impl<T: Copy, U: Copy> ConstructNode<*mut pair<T, string>, U, pair<T, string>>
    for __tree<__value_type<T, string>, __map_value_compare<T, pair<T, string>, less<T>>, allocator<pair<T, string>>>
where
    U: rt::Destroy
        + NewWithP<
            __tree_node<__value_type<T, string>, pair<T, string>>,
            __tree_node_destructor<allocator<__tree_node<__value_type<T, string>, pair<T, string>>>>,
        > + Deref<
            __tree_node<__value_type<T, string>, pair<T, string>>,
            *mut __tree_node<__value_type<T, string>, pair<T, string>>,
        > + GetDeleter<__tree_node_destructor<allocator<__tree_node<__value_type<T, string>, pair<T, string>>>>>,
    __tree_node<__value_type<T, string>, pair<T, string>>: ConstructWithNa<
            *mut pair<T, string>,
            allocator<__tree_node<__value_type<T, string>, pair<T, string>>>,
            pair<T, string>,
        >,
{
    #[inline(always)]
    unsafe fn __construct_node(this: *mut Self, __args: *mut pair<T, string>) -> U {
        __tree::<__value_type<T, string>, __map_value_compare<T, pair<T, string>, less<T>>, allocator<pair<T, string>>>::__construct_node_7::<*mut pair<T, string>, U, __tree_node<__value_type<T, string>, pair<T, string>>, pair<T, string>>(this, __args)
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(TreeJsonValue as ConstructNode<*mut pair<string, JsonValue>, unique_ptr_2<TreeNodeJsonValue, __tree_node_destructor<allocator<TreeNodeJsonValue>>>, pair<string, JsonValue>>: __construct_node(this: *mut Self, __args: *mut pair<string, JsonValue>) -> unique_ptr_2<TreeNodeJsonValue, __tree_node_destructor<allocator<TreeNodeJsonValue>>> = Self::__construct_node_7::<*mut pair<string, JsonValue>, unique_ptr_2<TreeNodeJsonValue, __tree_node_destructor<allocator<TreeNodeJsonValue>>>, TreeNodeJsonValue, pair<string, JsonValue>>);

#[cfg(feature = "torque_base")]
impl<T: Copy> ConstructNode<SourceId, UniquePtrSourceIdTreeNode, T> for TreeSourceIdSourceId {
    #[inline(always)]
    unsafe fn __construct_node(this: *mut Self, __args: SourceId) -> UniquePtrSourceIdTreeNode {
        TreeSourceIdSourceId::__construct_node_7::<SourceId, UniquePtrSourceIdTreeNode, __tree_node_2<SourceId>, T>(
            this, __args,
        )
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(TreeStringBasicStringString as ConstructNodeItem<*const pair<string, string>, UniquePtrStringValueTypeString, *const pair<string, string>>: __construct_node(this: *mut Self, __args: *const pair<string, string>) -> UniquePtrStringValueTypeString = Self::__construct_node_string_value_type_string);
#[cfg(feature = "torque_base")]
rt::forward!(TreeLocalValue as ConstructNode<*mut pair<string, LocalValue>, unique_ptr_2<TreeNodeLocalValue, __tree_node_destructor<allocator<TreeNodeLocalValue>>>, pair<string, LocalValue>>: __construct_node(this: *mut Self, __args: *mut pair<string, LocalValue>) -> unique_ptr_2<TreeNodeLocalValue, __tree_node_destructor<allocator<TreeNodeLocalValue>>> = Self::__construct_node_string_value_type_local_value);

impl<T: Copy, U: Copy> ConstructNode<T, UniquePtrStringTreeNode, U> for TreeI8CharTraitsString
where
    string: NewWithZone<T, (), false, (), (), false>,
{
    #[inline(always)]
    unsafe fn __construct_node(this: *mut Self, __args: T) -> UniquePtrStringTreeNode {
        TreeI8CharTraitsString::__construct_node_3::<T>(this, __args)
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(TreeCppInclude as ConstructNode<*mut CppInclude, UniquePtrCppInclude, CppInclude>: __construct_node(this: *mut Self, __args: *mut CppInclude) -> UniquePtrCppInclude = Self::__construct_node_3::<*mut CppInclude>);

#[cfg(feature = "v8")]
impl TreeCodeEntryMapInfo {
    pub unsafe fn __emplace_multi<_Args1: Copy>(
        this: *mut Self,
        __args: usize,
        __args_2: CodeEntryMapInfo,
    ) -> __tree_iterator<__value_type<usize, CodeEntryMapInfo>, *mut TreeNodeCodeEntryMapInfo> {
        rt::scoped!(unique_ptr_2<TreeNodeCodeEntryMapInfo, __tree_node_destructor<allocator<TreeNodeCodeEntryMapInfo>>>, h = Self::__construct_node_2::<usize, CodeEntryMapInfo, unique_ptr_2<TreeNodeCodeEntryMapInfo, __tree_node_destructor<allocator<TreeNodeCodeEntryMapInfo>>>, TreeNodeCodeEntryMapInfo, *mut usize, _Args1>(this, __args, __args_2));
        let mut parent = std::ptr::null_mut::<__tree_end_node>();
        let child = TreeCodeEntryMapInfo::__find_leaf_high(
            this,
            &raw mut parent,
            TreeNodeCodeEntryMapInfo::__get_value(<unique_ptr_2<
                TreeNodeCodeEntryMapInfo,
                __tree_node_destructor<allocator<TreeNodeCodeEntryMapInfo>>,
            >>::arrow(&raw const h)),
        );
        Self::__insert_node_at(
            this,
            parent,
            child,
            __static_fancy_pointer_cast::<TreeNodeCodeEntryMapInfo, __tree_node_base>(<unique_ptr_2<
                TreeNodeCodeEntryMapInfo,
                __tree_node_destructor<allocator<TreeNodeCodeEntryMapInfo>>,
            >>::get(&raw const h)),
        );
        __tree_iterator::with_p(__static_fancy_pointer_cast_2::<TreeNodeCodeEntryMapInfo>(<unique_ptr_2<
            TreeNodeCodeEntryMapInfo,
            __tree_node_destructor<allocator<TreeNodeCodeEntryMapInfo>>,
        >>::release(
            &raw mut h
        )))
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl TreeNodeNodeAllocator {
    #[cfg(feature = "unittests")]
    pub unsafe fn __emplace_multi<_Args0: Copy>(
        this: *mut Self,
        __args: *mut Node,
    ) -> __tree_iterator<*mut Node, *mut __tree_node<*mut Node, *mut Node>> {
        rt::scoped!(
            UniquePtrNodeTreeNodeAllocator,
            h = Self::__construct_node::<__tree_node<*mut Node, *mut Node>, _Args0>(this, __args)
        );
        let mut parent = std::ptr::null_mut::<__tree_end_node>();
        let child = TreeNodeNodeAllocator::__find_leaf_high(
            this,
            &raw mut parent,
            __tree_node::<*mut Node, *mut Node>::__get_value(UniquePtrNodeTreeNodeAllocator::arrow(&raw const h)),
        );
        Self::__insert_node_at(
            this,
            parent,
            child,
            __static_fancy_pointer_cast::<__tree_node<*mut Node, *mut Node>, __tree_node_base>(
                UniquePtrNodeTreeNodeAllocator::get(&raw const h),
            ),
        );
        __tree_iterator::with_p(__static_fancy_pointer_cast_2::<__tree_node<*mut Node, *mut Node>>(
            UniquePtrNodeTreeNodeAllocator::release(&raw mut h),
        ))
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeSourceTextModuleDescriptorEntryAstRawStringComparer_2 as EmplaceMulti<*mut *const AstRawString, *mut *mut SourceTextModuleDescriptorEntry, *const AstRawString, *mut SourceTextModuleDescriptorEntry, *mut *const AstRawString, *mut *mut SourceTextModuleDescriptorEntry>: __emplace_multi(this: *mut Self, __args: *mut *const AstRawString, __args_2: *mut *mut SourceTextModuleDescriptorEntry) -> __tree_iterator<__value_type<*const AstRawString, *mut SourceTextModuleDescriptorEntry>, *mut TreeNodeSourceTextModuleDescriptorEntry_2> = Self::__emplace_multi);
#[cfg(feature = "v8")]
rt::forward!(TreeTask as EmplaceMulti<*mut f64, *mut unique_ptr<Task, default_delete<Task>>, f64, unique_ptr<Task, default_delete<Task>>, *mut f64, unique_ptr<Task, default_delete<Task>>>: __emplace_multi(this: *mut Self, __args: *mut f64, __args_2: *mut unique_ptr<Task, default_delete<Task>>) -> __tree_iterator<ValueTypeTask, *mut __tree_node<ValueTypeTask, PairF64Const>> = Self::__emplace_multi);

#[cfg(feature = "v8")]
impl<_Args1: Copy> EmplaceMulti<usize, CodeEntryMapInfo, usize, CodeEntryMapInfo, *mut usize, _Args1>
    for TreeCodeEntryMapInfo
{
    #[inline(always)]
    unsafe fn __emplace_multi(
        this: *mut Self,
        __args: usize,
        __args_2: CodeEntryMapInfo,
    ) -> __tree_iterator<__value_type<usize, CodeEntryMapInfo>, *mut TreeNodeCodeEntryMapInfo> {
        TreeCodeEntryMapInfo::__emplace_multi::<_Args1>(this, __args, __args_2)
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeLiveRange as set::EmplaceMulti<*const *mut LiveRange, LiveRange, *const *mut LiveRange>: __emplace_multi(this: *mut Self, __args: *const *mut LiveRange) -> __tree_iterator<*mut LiveRange, *mut __tree_node<*mut LiveRange, *mut LiveRange>> = Self::__emplace_multi);

#[cfg(feature = "unittests")]
impl<_Args0: Copy> set::EmplaceMulti<*mut Node, Node, _Args0> for TreeNodeNodeAllocator {
    #[inline(always)]
    unsafe fn __emplace_multi(
        this: *mut Self,
        __args: *mut Node,
    ) -> __tree_iterator<*mut Node, *mut __tree_node<*mut Node, *mut Node>> {
        TreeNodeNodeAllocator::__emplace_multi::<_Args0>(this, __args)
    }
}

impl<_Tp: Copy, T: Copy, _Compare: Copy, _Allocator: Copy, U: Copy> Erase<_Tp, T, U>
    for __tree<_Tp, _Compare, _Allocator>
where
    U: Deallocate<T>,
{
    #[inline(always)]
    unsafe fn erase(this: *mut Self, __p: __tree_const_iterator<_Tp, *mut T>) -> __tree_iterator<_Tp, *mut T> {
        __tree::<_Tp, _Compare, _Allocator>::erase::<T, U>(this, __p)
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy, U: Copy, _Compare: Copy, T: Copy> Erase<_Tp, U, ()>
    for __tree_2<_Tp, _Compare, ZoneAllocator<T>, ZoneAllocator<U>>
{
    #[inline(always)]
    unsafe fn erase(this: *mut Self, __p: __tree_const_iterator<_Tp, *mut U>) -> __tree_iterator<_Tp, *mut U> {
        __tree_2::<_Tp, _Compare, ZoneAllocator<T>, ZoneAllocator<U>>::erase(this, __p)
    }
}

impl<T: Copy> __tree<__value_type<i32, T>, __map_value_compare<i32, pair<i32, T>, less<i32>>, allocator<pair<i32, T>>> {
    #[cfg(feature = "v8")]
    pub unsafe fn __erase_unique_i32(this: *mut Self, __k: *const i32) -> usize
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        let i = Self::find_mut_3::<i32>(this, __k);
        if eq::<__value_type<i32, T>, __tree_node<__value_type<i32, T>, pair<i32, T>>>(
            i,
            Self::end_mut::<__tree_node<__value_type<i32, T>, pair<i32, T>>>(this),
        ) {
            return 0;
        }
        Self::erase_tree_const_iterator(this, __tree_const_iterator::<__value_type<i32, T>, *mut __tree_node<__value_type<i32, T>, pair<i32, T>>>::from___tree_iterator(i));
        1
    }
}

impl<_Key: Copy, T: Copy, _Allocator: Copy>
    __tree<__value_type<_Key, *mut T>, __map_value_compare<_Key, pair<_Key, *mut T>, less<_Key>>, _Allocator>
{
    pub unsafe fn __erase_unique_4<U: Copy>(this: *mut Self, __k: *const _Key) -> usize
    where
        __default_three_way_comparator<_Key>: CallWithLhs<_Key, _Key>,
        U: Deallocate<__tree_node<__value_type<_Key, *mut T>, pair<_Key, *mut T>>>,
    {
        let i = Self::find_mut_4(this, __k);
        if eq::<__value_type<_Key, *mut T>, __tree_node<__value_type<_Key, *mut T>, pair<_Key, *mut T>>>(
            i,
            Self::end_mut::<__tree_node<__value_type<_Key, *mut T>, pair<_Key, *mut T>>>(this),
        ) {
            return 0;
        }
        Self::erase::<__tree_node<__value_type<_Key, *mut T>, pair<_Key, *mut T>>, U>(
            this,
            __tree_const_iterator::<
                __value_type<_Key, *mut T>,
                *mut __tree_node<__value_type<_Key, *mut T>, pair<_Key, *mut T>>,
            >::from___tree_iterator(i),
        );
        1
    }
}

impl<_Key: Copy, T: Copy>
    __tree<
        __value_type<_Key, unique_ptr<T, default_delete<T>>>,
        __map_value_compare<_Key, pair<_Key, unique_ptr<T, default_delete<T>>>, less<_Key>>,
        allocator<pair<_Key, unique_ptr<T, default_delete<T>>>>,
    >
{
    pub unsafe fn __erase_unique_4(this: *mut Self, __k: *const _Key) -> usize
    where
        __default_three_way_comparator<_Key>: CallWithLhs<_Key, _Key>,
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        let i = Self::find_mut_4(this, __k);
        if eq::<
            __value_type<_Key, unique_ptr<T, default_delete<T>>>,
            __tree_node<
                __value_type<_Key, unique_ptr<T, default_delete<T>>>,
                pair<_Key, unique_ptr<T, default_delete<T>>>,
            >,
        >(
            i,
            Self::end_mut::<
                __tree_node<
                    __value_type<_Key, unique_ptr<T, default_delete<T>>>,
                    pair<_Key, unique_ptr<T, default_delete<T>>>,
                >,
            >(this),
        ) {
            return 0;
        }
        Self::erase_value_type_3(
            this,
            __tree_const_iterator::<
                __value_type<_Key, unique_ptr<T, default_delete<T>>>,
                *mut __tree_node<
                    __value_type<_Key, unique_ptr<T, default_delete<T>>>,
                    pair<_Key, unique_ptr<T, default_delete<T>>>,
                >,
            >::from___tree_iterator(i),
        );
        1
    }
}

impl<_Key: Copy, _Tp: Copy, _Compare: Copy, T: Copy, U: Copy, V: Copy> EraseUnique<_Key, U, V, ()>
    for __tree<_Tp, _Compare, allocator<T>>
where
    _Compare: AsTransparent<U, _Key>,
    V: New<U> + CallTopLevelLiveRange<_Key, T, LessVoid, _Key>,
    __lazy_compare_result<LessVoid, _Key>: Less_2 + Greater_2,
{
    #[inline(always)]
    unsafe fn __erase_unique(this: *mut Self, __k: *const _Key) -> usize {
        __tree::<_Tp, _Compare, allocator<T>>::__erase_unique::<_Key, U, V>(this, __k)
    }
}

#[cfg(feature = "v8")]
impl<_Key: Copy, _Tp: Copy, _Compare: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> EraseUnique<_Key, V, W, X>
    for __tree_2<_Tp, _Compare, ZoneAllocator<T>, ZoneAllocator<U>>
where
    Self: FindEqualAstRawString<_Key, V, W, X>,
{
    #[inline(always)]
    unsafe fn __erase_unique(this: *mut Self, __k: *const _Key) -> usize {
        __tree_2::<_Tp, _Compare, ZoneAllocator<T>, ZoneAllocator<U>>::__erase_unique::<_Key, V, W, X>(this, __k)
    }
}

impl<_Key: Copy, _Tp: Copy, _Compare: Copy, T: Copy, U: Copy> CountUnique<_Key, U>
    for __tree<_Tp, _Compare, allocator<T>>
where
    U: New<_Compare> + CallTopLevelLiveRange<_Key, T, less<_Key>, _Key>,
    __lazy_compare_result<less<_Key>, _Key>: Less + Greater,
{
    #[inline(always)]
    unsafe fn __count_unique(this: *const Self, __k: *const _Key) -> usize {
        __tree::<_Tp, _Compare, allocator<T>>::__count_unique_ptr::<_Key, U>(this, __k)
    }
}

#[cfg(feature = "v8")]
rt::forward!(TreeI32ZoneIntAllocator as CountUnique<i32, ()>: __count_unique(this: *const Self, __k: *const i32) -> usize = Self::__count_unique);
#[cfg(feature = "v8")]
rt::forward!(TreeOpIndexZoneAllocator as CountUnique<OpIndex, ()>: __count_unique(this: *const Self, __k: *const OpIndex) -> usize = Self::__count_unique);

#[cfg(feature = "libv8.so")]
#[path = "../embed/lib/tree.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
