// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__optional/common.h, third_party/libc++/src/include/__optional/comparison.h, third_party/libc++/src/include/__optional/make_optional.h, third_party/libc++/src/include/__optional/nullopt_t.h, third_party/libc++/src/include/__optional/optional.h, third_party/libc++/src/include/__optional/swap.h

use crate::imports::{__libcpp_verbose_abort, __libcpp_verbose_abort_2};
use crate::include::v8_maybe;
use crate::include::v8_maybe::{Dtor, NewWithZone, NullMaybeType, OpAssign};
use crate::include::v8_platform::SharedMemoryHandle;
use crate::lib::{memory, utility};
use crate::lib::absl::functional::function_ref;
use crate::lib::absl::strings::cord::Cord;
use crate::lib::array::array;
use crate::lib::exception::exception;
use crate::lib::fstream::ofstream;
use crate::lib::functional::{NewMove, __policy_func, __policy_storage, function, function_7};
use crate::lib::initializer_list::initializer_list;
use crate::lib::list::{DeleteNode, ListElementOfImplCorpusType, __list_imp, list};
use crate::lib::locale_dir::locale;
use crate::lib::memory::{
    ConstructAtSimd128ReplaceLaneOp, ConstructWithIsolate_2, OperatorDelete, __construct_at_ptr, __construct_at_ptr_2,
    __construct_at_ptr_3, __construct_at_ptr_ptr_move, __construct_at_string_ref_stream, __construct_at_with_5_args,
    __construct_at_with_arg, __construct_at_with_arg_10, __construct_at_with_arg_12, __construct_at_with_arg_13,
    __construct_at_with_arg_2, __construct_at_with_arg_3, __construct_at_with_arg_4, __construct_at_with_arg_6,
    __construct_at_with_arg_7, __construct_at_with_arg_9, __construct_at_with_arg_list, allocator, default_delete,
    shared_ptr, unique_ptr, weak_ptr,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::tuple::{
    TupleArray, TupleI32I32U8, TupleI32I32U8Allocator, TupleListList, TupleTuple, TupleV, tuple, tuple_13, tuple_1_3,
    tuple_1_4, tuple_1_5, tuple_4,
};
use crate::lib::utility::{IN_PLACE, in_place_index_t, in_place_t, pair};
use crate::lib::vector::{VectorI32Vector, VectorU16Vector, VectorU8Vector, vector};
use crate::opaque::IsNewGenerationTag;
use crate::src::base::lazy_instance;
use crate::src::base::flags::{Eq, Flags};
use crate::src::base::logging::EqWithValue;
use crate::src::base::platform::mutex::{MutexGuard, RecursiveMutexGuard};
use crate::src::base::platform::platform_linux::MemoryRegion;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::unique_array::UniqueArray;
use crate::src::codegen::compiler;
use crate::src::heap::memory_pool::Ctor;
use crate::src::torque::declarable;
use crate::third_party::abseil_cpp::absl::status::status_builder::Stream;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{Emplace, NewWithDynamicImportData};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{Deref_2, ToBool};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::NewWithValueUCollationResult;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    EqWithValueAndValue, EqWithValueAtomicMemoryOrder,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::ToBool_2;
use rt::offset_of;
use std::ptr;
use std::marker::PhantomData;
#[cfg(feature = "testing")]
use crate::test_::common::wasm::fuzzer_common::ExecutionResult;
#[cfg(feature = "torque_base")]
use crate::imports::{bad_optional_access_vtable, dispose_43};
#[cfg(feature = "torque_base")]
use crate::lib::vector::TypeVector;
#[cfg(feature = "torque_base")]
use crate::src::torque::types;
#[cfg(feature = "torque_base")]
use crate::src::torque::ast::{AnnotationParameter, ImplicitParameters, TypeExpression};
#[cfg(feature = "torque_base")]
use crate::src::torque::cfg::CfgAssembler;
#[cfg(feature = "torque_base")]
use crate::src::torque::copies::lib::tuple::TupleUsizeString;
#[cfg(feature = "torque_base")]
use crate::src::torque::cpp_builder::IncludeGuardScope;
#[cfg(feature = "torque_base")]
use crate::src::torque::declarable::{GenericType, TypeConstraint};
#[cfg(feature = "torque_base")]
use crate::src::torque::earley_parser::ParseResult;
#[cfg(feature = "torque_base")]
use crate::src::torque::implementation_visitor::{Binding, LocalLabel, LocalValue, LocationReference};
#[cfg(feature = "torque_base")]
use crate::src::torque::instructions::DefinitionLocation;
#[cfg(feature = "torque_base")]
use crate::src::torque::source_positions::SourceFileMap;
#[cfg(feature = "torque_base")]
use crate::src::torque::types::{BitField, NameAndType, SpecializationKey, VisitResult};
#[cfg(feature = "torque_base")]
use crate::src::torque::utils::{Stack, TorqueMessage};
#[cfg(feature = "unittests")]
use crate::lib::map::MapValueString;
#[cfg(feature = "unittests")]
use crate::lib::tuple::{
    TupleCopyableAnyTupleCopyableAny, TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2, TupleElementOfImplCorpusTypeVariantList, TupleFlagVariant,
    TupleI8Variant, TupleU8ListTupleU8, TupleU8ListU8,
};
#[cfg(feature = "unittests")]
use crate::lib::variant::{
    CopyAssignmentElementOfImplCorpusType, CopyAssignmentElementOfImplCorpusTypeTuple, CopyConstructorStringTuple,
    TraitsString, VariantCopyableAny, VariantElementOfImplCorpusType, VariantI8TupleU16, VariantI8TupleU8,
    VariantVariant,
};
#[cfg(feature = "unittests")]
use crate::lib::vector::{
    VectorDriverActionSpec, VectorEdgeSpec, VectorFieldType, VectorFuzzBinopOp, VectorModuleVector,
    VectorRecursionGroup, VectorSourceModuleSpec, VectorStmtSpec, VectorSubType, VectorSyntheticModuleKind,
    VectorValType, VectorValueVector,
};
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterfaceBranchEliminationReducerGraphVisitor,
    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::optional::eq_u32;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::tuple::{
    TupleCopyableAny, TupleCopyableAnyCopyableAny, TupleElementOfImplCorpusTypeCopyableAny,
    TupleElementOfImplCorpusTypeTuple, TupleElementOfImplCorpusTypeU8, TupleElementOfImplCorpusTypeVariant,
    TupleElementOfImplCorpusTypeVariantVariant, TupleF64, TupleI32VectorI32, TupleI8,
    TupleStringBasicStringCopyableAny, TupleStringBasicStringI8, TupleStringBasicStringString,
    TupleU8ElementOfImplCorpusType, TupleU8Tuple, TupleVariant,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{
    AssemblerBranchEliminationReducer, AssemblerBranchEliminationReducerMachineOptimizationReducer,
    AssemblerDeadCodeEliminationReducer, AssemblerDuplicationOptimizationReducer,
    AssemblerInstructionSelectionNormalizationReducerGraphVisitor, AssemblerLateLoadEliminationReducer,
    AssemblerLoadStoreSimplificationReducer, AssemblerLoopPeelingReducer, AssemblerMachineLoweringReducer,
    AssemblerMachineOptimizationReducer, AssemblerSelectLoweringReducer, AssemblerStoreStoreEliminationReducer,
    AssemblerValueNumberingReducer, AssemblerWasmLoadEliminationReducer,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::objects::swiss_name_dictionary_infra::{FakeH1, FakeH2};
#[cfg(feature = "unittests")]
use crate::test_::unittests::test_utils::IsolateWrapper;
#[cfg(feature = "unittests")]
use crate::test_::unittests::zone::zone_vector_unittest::{CopyAssignable, MoveAssignable, NotAssignable, Trivial};
#[cfg(feature = "unittests")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapString;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::RegexpDFAEdge;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::FuzzTestFuzzerImplInput;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;
#[cfg(feature = "v8")]
use crate::include::v8_microtask_queue;
#[cfg(feature = "v8")]
use crate::include::cppgc::common::{EmbedderStackState, StackStartScope};
#[cfg(feature = "v8")]
use crate::include::v8_isolate::{Isolate, IsolatePriority};
#[cfg(feature = "v8")]
use crate::include::v8_message::ScriptOrigin;
#[cfg(feature = "v8")]
use crate::include::v8_metrics::WasmModuleDecoded;
#[cfg(feature = "v8")]
use crate::include::v8_microtask_queue::{MicrotasksScope, MicrotasksScopeType};
#[cfg(feature = "v8")]
use crate::include::v8_unwinder::StateTag;
#[cfg(feature = "v8")]
use crate::lib::memory::{
    __construct_at_float_type, __construct_at_i8, __construct_at_local_heap, __construct_at_word_type,
};
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Instant::Instant;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::OwnedRelativeTo::OwnedRelativeTo;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ParsedDate::ParsedDate;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ParsedDateTime::ParsedDateTime;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ParsedZonedDateTime::ParsedZonedDateTime;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::PlainDate;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDateTime::PlainDateTime;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainMonthDay::PlainMonthDay;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainTime::PlainTime;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainYearMonth::PlainYearMonth;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Provider::Provider;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Unit::Unit;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime;
#[cfg(feature = "v8")]
use crate::lib::tuple::TupleObjectWord32V;
#[cfg(feature = "v8")]
use crate::lib::utility::{
    PairSegmentedTableSegment, PairSegmentedTableSegment_2, PairSegmentedTableSegment_3, PairSegmentedTableSegment_4,
    PairSegmentedTableSegment_5,
};
#[cfg(feature = "v8")]
use crate::lib::variant::Destroy;
#[cfg(feature = "v8")]
use crate::lib::vector::VectorFn_3;
#[cfg(feature = "v8")]
use crate::src::api::api;
#[cfg(feature = "v8")]
use crate::src::ast::ast_function_literal_id_reindexer::AllowReindexScope;
#[cfg(feature = "v8")]
use crate::src::ast::scopes::{HeritageParsingScope, Scope};
#[cfg(feature = "v8")]
use crate::src::base::functional::function_ref::FunctionRef;
#[cfg(feature = "v8")]
use crate::src::base::strong_alias::StrongAlias;
#[cfg(feature = "v8")]
use crate::src::base::vector::Vector;
#[cfg(feature = "v8")]
use crate::src::baseline::bytecode_offset_iterator::BytecodeOffsetIterator;
#[cfg(feature = "v8")]
use crate::src::codegen::assembler::CpuFeatureScope;
#[cfg(feature = "v8")]
use crate::src::codegen::handler_table::HandlerTable;
#[cfg(feature = "v8")]
use crate::src::codegen::script_details::ScriptDetails;
#[cfg(feature = "v8")]
use crate::src::codegen::tnode::{JSDispatchHandleT, TNode};
#[cfg(feature = "v8")]
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
#[cfg(feature = "v8")]
use crate::src::common::assert_scope::{DisallowJavascriptExecution, DisallowSideEffectsInInterruptHandler};
#[cfg(feature = "v8")]
use crate::src::common::code_memory_access::{JitPageReference, RwxMemoryWriteScope};
#[cfg(feature = "v8")]
use crate::src::compiler::access_info::ElementAccessInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::register_allocator::UseInterval;
#[cfg(feature = "v8")]
use crate::src::compiler::heap_refs::{ContextRef, MapRef};
#[cfg(feature = "v8")]
use crate::src::compiler::machine_operator_reducer::BitfieldCheck;
#[cfg(feature = "v8")]
use crate::src::compiler::node::Node;
#[cfg(feature = "v8")]
use crate::src::compiler::node_origin_table::NodeOriginTable;
#[cfg(feature = "v8")]
use crate::src::compiler::pipeline::{PipelineState, TFDataAndPipeline};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::machine_optimization_reducer;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::assembler::{
    AssemblerAssertTypesReducer, AssemblerBlockInstrumentationReducer, AssemblerDataViewLoweringReducerVariableReducer,
    AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, AssemblerGraphVisitor, AssemblerGraphVisitor_2,
    AssemblerIfElseCascadeToSwitchReducer, AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
    AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
    AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
    AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer, AssemblerLoopOptimizationReducer,
    AssemblerLoopPeelingReducerMachineOptimizationReducer,
    AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
    AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
    AssemblerMachineOptimizationReducerBranchEliminationReducer,
    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
    AssemblerMachineOptimizationReducerValueNumberingReducer, AssemblerMaglevAssertTypesReducer,
    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
    AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer, AssemblerSimplifiedOptimizationReducer,
    AssemblerTypedOptimizationsReducer, AssemblerWasmInJSInliningReducer,
    AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
    AssemblerWasmLoweringReducerMachineOptimizationReducer, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
    AssemblerWasmRevecReducer, AssemblerWasmShuffleReducer, CatchScopeImpl, EmitProjectionReducer,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::branch_elimination_reducer::KnownCondition;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::OperationStateLiveness;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::graph::Block;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::{OpIndex, V, Word, Word32, Word64};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::late_load_elimination_reducer::LateLoadEliminationReducer;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::memory_optimization_reducer::MemoryAnalyzer;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::VariableData;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::phase::{
    CodegenComponent, GraphComponent, InstructionComponent, PipelineData, RegisterComponent,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::sidetable::FixedOpIndexSidetable;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::snapshot_table::{NoKeyData, SnapshotTableKey, SnapshotTableSnapshot, Variable};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::store_store_elimination_reducer::{MaybeRedundantStoresKeyData, StoreObservability};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::types::{FloatType, Type, WordType};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::use_map::UseMap;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_code_coverage_reducer::WasmCodeCoverageReducer;
#[cfg(feature = "v8")]
use crate::src::compiler::zone_stats::ZoneStats;
#[cfg(feature = "v8")]
use crate::src::copies::lib::optional::eq_value_isolate_priority;
#[cfg(feature = "v8")]
use crate::src::copies::lib::tuple::TupleValueNode;
#[cfg(feature = "v8")]
use crate::src::debug::debug::{DisableTemporaryObjectTracking, SuppressDebug};
#[cfg(feature = "v8")]
use crate::src::debug::debug_interface::SideEffectCheckScope;
#[cfg(feature = "v8")]
use crate::src::execution::isolate;
#[cfg(feature = "v8")]
use crate::src::execution::isolate::{ExceptionScope, SetCurrentIsolateScope};
#[cfg(feature = "v8")]
use crate::src::execution::microtask_queue::MicrotaskQueue;
#[cfg(feature = "v8")]
use crate::src::execution::vm_state::VMState;
#[cfg(feature = "v8")]
use crate::src::handles::handles::{DirectHandle, Handle};
#[cfg(feature = "v8")]
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeObjectHandle};
#[cfg(feature = "v8")]
use crate::src::heap::allocation_observer::AllocationCounter;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_base::CheckedAllocationSampler;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::stats_collector::{InternalScope, ScopeContext, TraceCategory};
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::sweeper::SweptPageState;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_js::cpp_heap::{
    SweepingOnMutatorThreadForGlobalHandlesScope, WeakProcessingForGlobalHandlesScope,
};
#[cfg(feature = "v8")]
use crate::src::heap::heap::{EmbedderStackStateOrigin, EmbedderStackStateScope, Heap, IgnoreLocalGCRequests};
#[cfg(feature = "v8")]
use crate::src::heap::linear_allocation_area::LinearAllocationArea;
#[cfg(feature = "v8")]
use crate::src::heap::local_heap::LocalHeap;
#[cfg(feature = "v8")]
use crate::src::heap::main_allocator::{InGCTag, LinearAreaOriginalData, MainAllocator};
#[cfg(feature = "v8")]
use crate::src::heap::mark_compact::ProfilingMigrationObserver;
#[cfg(feature = "v8")]
use crate::src::heap::marking_worklist::MarkingWorklistsLocal;
#[cfg(feature = "v8")]
use crate::src::heap::memory_allocator::MemoryChunkAllocationResult;
#[cfg(feature = "v8")]
use crate::src::heap::memory_pool::{PooledPage, PooledVirtualMemory};
#[cfg(feature = "v8")]
use crate::src::heap::paged_spaces::{CompactionSpace, OldSpace};
#[cfg(feature = "v8")]
use crate::src::heap::parked_scope::{ParkedMutexGuard, UnparkedScope};
#[cfg(feature = "v8")]
use crate::src::heap::safepoint::{GlobalSafepointScope, IsolateSafepointScope, SafepointScope};
#[cfg(feature = "v8")]
use crate::src::heap::spaces::SpaceWithLinearArea;
#[cfg(feature = "v8")]
use crate::src::inspector::string_16::String16;
#[cfg(feature = "v8")]
use crate::src::inspector::string_util::Binary;
#[cfg(feature = "v8")]
use crate::src::interpreter::bytecode_register;
#[cfg(feature = "v8")]
use crate::src::interpreter::bytecode_generator::{
    BytecodeGenerator, BytecodeGeneratorContextScope, BytecodeGeneratorCurrentScope, HoleCheckElisionScope,
};
#[cfg(feature = "v8")]
use crate::src::json::json_stringifier::FastJsonStringifier;
#[cfg(feature = "v8")]
use crate::src::logging::counters_scopes;
#[cfg(feature = "v8")]
use crate::src::logging::counters::TimedHistogram;
#[cfg(feature = "v8")]
use crate::src::logging::counters_scopes::{OptionalTimedHistogramScopeMode, TimedHistogramScope};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_code_generator::{GapMoveTargets, GapMoveTargetsRegister};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_builder::{MaglevGraphBuilder, MaglevSubGraphBuilder};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_labeller::MaglevGraphLabellerScope;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_optimizer::MaglevGraphOptimizer;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{BasicBlockRef, OpProperties, ValueNode};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_kna_processor::RecomputeKnownNodeAspectsProcessor;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_known_node_aspects::{IgnoreListCursor, LoopInvariantPropertyFilter};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_loop_peeler::MaglevLoopPeelerLoopInfo;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_map_inference::MapInference;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_phi_representation_selector::MaglevPhiRepresentationSelector;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_range_verification::MaglevRangeVerificationProcessor;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_reducer::{PendingSplice, ReduceResult, SubgraphBaseLabel, SubgraphBaseVariable};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_truncation::TruncationProcessor;
#[cfg(feature = "v8")]
use crate::src::objects::js_objects;
#[cfg(feature = "v8")]
use crate::src::objects::bigint::FreshlyAllocatedBigInt;
#[cfg(feature = "v8")]
use crate::src::objects::code::{Code, GcSafeCode};
#[cfg(feature = "v8")]
use crate::src::objects::compressed_slots::CompressedObjectSlot;
#[cfg(feature = "v8")]
use crate::src::objects::contexts::NativeContext;
#[cfg(feature = "v8")]
use crate::src::objects::debug_objects::DebugInfo;
#[cfg(feature = "v8")]
use crate::src::objects::feedback_vector::FeedbackNexus;
#[cfg(feature = "v8")]
use crate::src::objects::fixed_array::FixedArray;
#[cfg(feature = "v8")]
use crate::src::objects::fixed_primitive_array::FixedDoubleArray;
#[cfg(feature = "v8")]
use crate::src::objects::heap_number::HeapNumber;
#[cfg(feature = "v8")]
use crate::src::objects::heap_object::HeapObject;
#[cfg(feature = "v8")]
use crate::src::objects::instruction_stream::{InstructionStream, WriteBarrierPromise};
#[cfg(feature = "v8")]
use crate::src::objects::js_array::JSArray;
#[cfg(feature = "v8")]
use crate::src::objects::js_function::JSFunction;
#[cfg(feature = "v8")]
use crate::src::objects::js_regexp::JSRegExpFlag;
#[cfg(feature = "v8")]
use crate::src::objects::map::Map;
#[cfg(feature = "v8")]
use crate::src::objects::name::Name;
#[cfg(feature = "v8")]
use crate::src::objects::objects::{Object, SharedObjectConditionalSafePublishGuard};
#[cfg(feature = "v8")]
use crate::src::objects::property_array::PropertyArray;
#[cfg(feature = "v8")]
use crate::src::objects::property_cell::PropertyCell;
#[cfg(feature = "v8")]
use crate::src::objects::script::Script;
#[cfg(feature = "v8")]
use crate::src::objects::string::{ConsString, FlatContent, InternalizedString, SeqOneByteString, SeqTwoByteString, String};
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{Tagged, TaggedHeapObject};
#[cfg(feature = "v8")]
use crate::src::objects::templates::CFunctionWithSignature;
#[cfg(feature = "v8")]
use crate::src::objects::union::Union;
#[cfg(feature = "v8")]
use crate::src::parsing::parser::Parser;
#[cfg(feature = "v8")]
use crate::src::parsing::parser_base::ParserBaseBlockState;
#[cfg(feature = "v8")]
use crate::src::parsing::preparser::PreParser;
#[cfg(feature = "v8")]
use crate::src::regexp::experimental::experimental_interpreter::{InterpreterThread, LookaroundInfo};
#[cfg(feature = "v8")]
use crate::src::sandbox::compactible_external_entity_table::CompactionResult;
#[cfg(feature = "v8")]
use crate::src::sandbox::cppheap_pointer_table::CppHeapPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::external_pointer_table::ExternalPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::js_dispatch_table::JSDispatchEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::segmented_table::{FreelistHead, SegmentedTableBaseSegmentBase, SegmentedTableSegment};
#[cfg(feature = "v8")]
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::utils::allocation::VirtualMemory;
#[cfg(feature = "v8")]
use crate::src::utils::bit_vector::BitVector;
#[cfg(feature = "v8")]
use crate::src::utils::ostreams::{OFStream, StdoutStream};
#[cfg(feature = "v8")]
use crate::src::wasm::baseline::liftoff_compiler::TraceFunctionExit;
#[cfg(feature = "v8")]
use crate::src::wasm::compilation_environment::CompilationEnv;
#[cfg(feature = "v8")]
use crate::src::wasm::fuzzing::random_module_generation::GeneratorRecursionScope;
#[cfg(feature = "v8")]
use crate::src::wasm::module_compiler::CompileLazyTimingScope;
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::ModuleTypeIndex;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_manager::NativeModule;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_objects::{WasmArray, WasmContinuationObject, WasmStruct};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperHandle;
#[cfg(feature = "v8")]
use crate::src::zone::accounting_allocator::AccountingAllocator;
#[cfg(feature = "v8")]
use crate::src::zone::zone::Zone;
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::RecyclingZoneAllocator;
#[cfg(feature = "v8")]
use crate::src::zone::zone_compact_set::ZoneCompactSet;
#[cfg(feature = "v8")]
use crate::src::zone::zone_containers::{ZoneMapLess, ZoneVector};
#[cfg(feature = "v8")]
use crate::src::zone::zone_list::ZoneList;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::absl::types::span::Span;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::NewWithInPlaceIndexTAndArgsI8;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::set::SetI32Allocator;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tuple::TupleList;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::utility::swap_mut;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::vector::VectorConstructTransaction;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::NewWithValue;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_context::{BackupIncumbentScope, ContextScope};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_exception::TryCatch;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_locker::Locker;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_primitive::Utf8Value;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_value_serializer::SharedValueConveyor;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::__construct_at_with_arg_5;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::lib::variant::{
    CopyConstructorElementOfImplCorpusType, DestroyClosure, TraitsElementOfImplCorpusType,
    UnionElementOfImplCorpusTypeI32, UnionElementOfImplCorpusTypeU32, UnionFlag, UnionI8, VisitAlt, VisitationBase,
    __copy_constructor, __dtor, __traits, variant, variant_2, variant_3,
};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::tnode::{BoolT, Float64T, Int32T, IntPtrT, Uint32T, UintPtrT};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::code_assembler::CodeAssemblerCheckedNode;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::copies::lib::tuple::TupleBool;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::handles::handles::{DirectHandleVector, HandleScope};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::handles::persistent_handles::PersistentHandlesScope;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::allocation_site::AllocationSite;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::js_objects::JSReceiver;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::managed::CppGCManagedPtr;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::smi::Smi;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::union::JSAny;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::profiler::heap_snapshot_generator::EntrySourceLocation;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::regexp::regexp_flags::Flag;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::code_space_access::CodeSpaceWriteScope;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::function_compiler::WasmCompilationResult;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::zone::zone_containers;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct bad_optional_access {
    pub base: exception,
}

#[cfg(not(feature = "libv8.so"))]
impl bad_optional_access {
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: exception::new() };
        this.base.vptr = (bad_optional_access_vtable.p() as *const usize).add(2) as *const rt::Table;
        this
    }
}

#[cfg(feature = "torque_base")]
impl rt::Destroy for bad_optional_access {
    #[inline(always)]
    unsafe fn destroy(this: *mut bad_optional_access) { dispose_43(this) }
}

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn __throw_bad_optional_access() -> ! {
    let thrown = rt::exception::<bad_optional_access>();
    *thrown = bad_optional_access::new();
    rt::throw(thrown, &[rt::Kind(c"St19bad_optional_access", 0), rt::Kind(c"St9exception", 0)]);
    rt::uncaught()
}

#[inline]
pub unsafe fn __throw_bad_optional_access_2() -> ! {
    __libcpp_verbose_abort_2(c"bad_optional_access was thrown in -fno-exceptions mode".as_ptr())
}

// [optional.relops] Relational operators

#[inline]
pub unsafe fn eq_i32(__x: *const optional<i32>, __y: *const optional<i32>) -> bool {
    if (*__x).to_bool() != (*__y).to_bool() {
        return false;
    }
    if !(*__x).to_bool() {
        return true;
    }
    *optional::deref(__x) == *optional::deref(__y)
}

#[inline]
pub unsafe fn eq<_Tp: Copy>(__x: *const optional<_Tp>, __y: *const optional<_Tp>) -> bool
where
    _Tp: Eq<_Tp>,
{
    if (*__x).to_bool() != (*__y).to_bool() {
        return false;
    }
    if !(*__x).to_bool() {
        return true;
    }
    <_Tp as Eq<_Tp>>::eq(*optional::deref(__x), *optional::deref(__y))
}

impl<_Tp: Copy> EqWithValue<optional<_Tp>> for *const optional<_Tp>
where
    _Tp: Eq<_Tp>,
{
    #[inline(always)]
    unsafe fn eq(__x: Self, __y: Self) -> bool { eq::<_Tp>(__x, __y) }
}

// [optional.nullops] Comparison with nullopt

#[inline]
pub unsafe fn eq_optional_2<_Tp: Copy>(__x: optional<_Tp>, p2: nullopt_t) -> bool { !__x.to_bool() }

#[inline]
pub unsafe fn eq_optional<T: Copy>(__x: *const T, p2: nullopt_t) -> bool
where
    T: ToBool_2,
{
    !<T as ToBool_2>::to_bool(__x)
}

// [optional.comp.with.t] Comparison with T

#[inline]
pub unsafe fn eq_optional_value(__x: *const optional<u8>, __v: *const u8) -> bool {
    if (*__x).base.base.base.base.base.has_value() {
        return *optional::deref(__x) == *__v;
    }
    false
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn eq_optional_value_tagged<T: Copy>(__x: *const optional<Tagged<T>>, __v: *const Tagged<T>) -> bool {
    if (*__x).base.base.base.base.base.has_value() {
        return (*optional::deref(__x)).base.base.eq((*__v).base.base);
    }
    false
}

#[cfg(feature = "v8")]
rt::forward!(*const optional<IsolatePriority> as EqWithValueAtomicMemoryOrder<IsolatePriority>: eq(__x: Self, __v: *const IsolatePriority) -> bool = eq_value_isolate_priority);

impl EqWithValueAtomicMemoryOrder<u8> for *const optional<u8> {
    #[inline(always)]
    unsafe fn eq(__x: Self, __v: *const u8) -> bool { eq_optional_value(__x, __v) }
}

#[cfg(feature = "v8")]
impl<T: Copy> EqWithValue<Tagged<T>> for *const optional<Tagged<T>> {
    #[inline(always)]
    unsafe fn eq(__x: Self, __v: *const Tagged<T>) -> bool { eq_optional_value_tagged::<T>(__x, __v) }
}

#[cfg(feature = "v8")]
rt::forward!(*const i32 as EqWithValueAndValue<i32>: eq(__v: Self, __x: *const optional<i32>) -> bool = crate::src::copies::lib::optional::eq_i32);
#[cfg(feature = "unittests")]
rt::forward!(*const u32 as EqWithValueAndValue<usize>: eq(__v: Self, __x: *const optional<usize>) -> bool = eq_u32);

#[inline]
pub unsafe fn make_optional<_Tp: Copy>(__v: _Tp) -> optional<_Tp> { optional::from_value(__v) }

#[inline]
pub unsafe fn make_optional_3<_Tp: Copy>(
    ret: *mut optional_2<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>,
    __v: *mut _Tp,
) where
    _Tp: NewWithZone<*mut _Tp, (), false, (), (), false>,
{
    *ret = optional_2::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::from_value(__v);
}

#[inline]
pub unsafe fn make_optional_2<_Tp: Copy>(__v: *mut _Tp) -> optional<_Tp> { optional::from_value_4(__v) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct nullopt_t {
    pub _empty: u8,
}

pub const NULLOPT: nullopt_t = nullopt_t { _empty: 0 };

pub static NULLOPT_STATIC: rt::Const<nullopt_t> = rt::Const::new(NULLOPT);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base<_Tp> {
    pub __val: _Tp,
    pub __engaged: bool,
}

impl<_Tp: Copy> __optional_destruct_base<_Tp> {
    #[inline(always)]
    pub unsafe fn __null_state(&self) -> *mut i8 { &raw const self.__val as *mut i8 }
}

#[cfg(feature = "unittests")]
pub type OptionalDestructBaseI32Vector = __optional_destruct_base<DictionaryEntry<vector<i32, allocator<i32>>>>;

#[cfg(feature = "unittests")]
pub type OptionalDestructBaseU8 = __optional_destruct_base<DictionaryEntry<vector<u8, allocator<u8>>>>;

#[cfg(feature = "unittests")]
pub type OptionalDestructBaseU16 = __optional_destruct_base<DictionaryEntry<vector<u16, allocator<u16>>>>;

#[cfg(feature = "unittests")]
pub type OptionalDestructBaseFnFunction =
    __optional_destruct_base<function<*mut vector<MapValueString, allocator<MapValueString>>>>;

#[cfg(not(feature = "libv8.so"))]
pub type OptionalDestructBaseFnFunction_2 =
    __optional_destruct_base<function<*mut vector<SetI32Allocator, allocator<SetI32Allocator>>>>;

#[cfg(not(feature = "libv8.so"))]
pub type OptionalDestructBaseFnFunction_3 = __optional_destruct_base<function<*mut vector<string, allocator<string>>>>;

#[cfg(feature = "unittests")]
pub type OptionalDestructBaseCopyableAnyTuple =
    __optional_destruct_base<tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>>;

#[cfg(feature = "unittests")]
pub type OptionalDestructBaseElementOfImplCorpusTypeTupleFalse =
    __optional_destruct_base<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>>;

#[cfg(feature = "unittests")]
pub type OptionalDestructBaseCopyableAnyList =
    __optional_destruct_base<TupleList<list<CopyableAny, allocator<CopyableAny>>>>;

pub type OptionalDestructBaseI32List = __optional_destruct_base<TupleListList<list<i32, allocator<i32>>>>;

#[cfg(feature = "unittests")]
pub type OptionalDestructBaseString = __optional_destruct_base<
    TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalDestructBaseElementOfImplCorpusTypeTupleVariant = __optional_destruct_base<
    TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalDestructBaseTuple = __optional_destruct_base<
    TupleList<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalDestructBaseVariant =
    __optional_destruct_base<TupleList<list<VariantVariant, allocator<VariantVariant>>>>;

impl<_Tp: Copy> __optional_destruct_base<_Tp> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        _Tp: Dtor<(), (), (), 0, 0, 0>,
    {
        if (*this).__engaged {
            <_Tp as Dtor<(), (), (), 0, 0, 0>>::dtor(&raw mut (*this).__val);
        }
    }

    #[inline]
    pub unsafe fn destroy_3(this: *mut Self) {}

    #[inline]
    pub unsafe fn new() -> Self { Self { __val: rt::room::<_Tp>(), __engaged: false } }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(*this).__null_state() = 0;
        (*this).__engaged = false;
    }

    #[inline]
    pub unsafe fn construct_with_in_place_t_ref(this: *mut Self, p1: in_place_t, __args: *mut _Tp)
    where
        _Tp: Ctor<*const _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        <_Tp as Ctor<*const _Tp, 0, (), (), (), (), (), (), (), (), (), ()>>::ctor(&raw mut (*this).__val, __args);
        (*this).__engaged = true;
    }

    #[inline]
    pub unsafe fn construct_with_in_place_t(this: *mut Self, p1: in_place_t, __args: *mut _Tp)
    where
        _Tp: Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        <_Tp as Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>>::ctor(&raw mut (*this).__val, __args);
        (*this).__engaged = true;
    }

    #[inline]
    pub unsafe fn with_in_place_t_ref(p1: in_place_t, __args: *mut _Tp) -> Self
    where
        _Tp: NewWithZone<*const _Tp, (), false, (), (), false>,
    {
        Self { __val: <_Tp as NewWithZone<*const _Tp, (), false, (), (), false>>::new(__args), __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t<T: Copy>(p1: in_place_t, __args: T) -> Self
    where
        _Tp: NewWithZone<T, (), false, (), (), false>,
    {
        Self { __val: <_Tp as NewWithZone<T, (), false, (), (), false>>::new(__args), __engaged: true }
    }

    #[inline]
    pub unsafe fn construct_with_in_place_t_2<T: Copy>(this: *mut Self, p1: in_place_t, __args: *mut T)
    where
        _Tp: ConstructWithGenJitOptimizeClosure<T>,
    {
        <_Tp as ConstructWithGenJitOptimizeClosure<T>>::construct(&raw mut (*this).__val, *__args);
        (*this).__engaged = true;
    }

    #[inline]
    pub unsafe fn reset(this: *mut Self)
    where
        _Tp: Dtor<(), (), (), 0, 0, 0>,
    {
        if (*this).__engaged {
            <_Tp as Dtor<(), (), (), 0, 0, 0>>::dtor(&raw mut (*this).__val);
            (*this).__engaged = false;
        }
    }

    #[inline]
    pub unsafe fn reset_2(this: *mut Self) {
        if (*this).__engaged {
            (*this).__engaged = false;
        }
    }
}

impl<T: Copy> __optional_destruct_base<list<T, allocator<T>>> {
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self) {
        if (*this).__engaged {
            list::<T, allocator<T>>::destroy(&raw mut (*this).__val);
        }
    }

    #[inline]
    pub unsafe fn reset_3(this: *mut Self) {
        if (*this).__engaged {
            list::<T, allocator<T>>::destroy(&raw mut (*this).__val);
            (*this).__engaged = false;
        }
    }
}

impl<T: Copy> __optional_destruct_base<unique_ptr<T, default_delete<T>>> {
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        T: OperatorDelete,
    {
        if (*this).__engaged {
            unique_ptr::<T, default_delete<T>>::destroy_5(&raw mut (*this).__val);
        }
    }
}

impl<T: Copy> __optional_destruct_base<vector<T, allocator<T>>> {
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self) {
        if (*this).__engaged {
            vector::destroy_3(&raw mut (*this).__val);
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with_in_place_t_vector_ref(p1: in_place_t, __args: *mut vector<T, allocator<T>>) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    {
        Self { __val: vector::new_copy(__args), __engaged: true }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with_in_place_t_vector(p1: in_place_t, __args: *const vector<T, allocator<T>>) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    {
        Self { __val: vector::new_copy(__args), __engaged: true }
    }
}

impl __optional_destruct_base<string> {
    #[inline]
    pub unsafe fn with_in_place_t_i8<const N: usize>(p1: in_place_t, __args: *const [i8; N]) -> Self {
        Self { __val: string::with_value(__args as *const i8, rt::zeroed!(allocator<i8>)), __engaged: true }
    }
}

#[cfg(feature = "v8")]
impl __optional_destruct_base<Zone> {
    #[inline]
    pub unsafe fn construct_with_in_place_t_accounting_allocator<const N: usize>(
        this: *mut Self,
        p1: in_place_t,
        __args: *mut AccountingAllocator,
        __args_2: *const [i8; N],
    ) {
        Zone::construct(&raw mut (*this).__val, __args, __args_2 as *const i8);
        (*this).__engaged = true;
    }
}

impl rt::Destroy for __optional_destruct_base<string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base<string>) { __optional_destruct_base::destroy(this) }
}

impl<_Tp: Copy> New_2 for __optional_destruct_base<_Tp> {
    #[inline(always)]
    unsafe fn new() -> Self { __optional_destruct_base::<_Tp>::new() }
}

impl<_Tp: Copy> Construct_2 for __optional_destruct_base<_Tp> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { __optional_destruct_base::<_Tp>::construct(this) }
}

pub trait ConstructWithGenJitOptimizeClosure<_Fp>: Sized {
    unsafe fn construct(this: *mut Self, __f: _Fp);
}

impl<_Tp: Copy> ConstructWithInPlaceT<_Tp, _Tp> for __optional_destruct_base<_Tp>
where
    _Tp: Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: in_place_t, __args: *mut _Tp) {
        __optional_destruct_base::<_Tp>::construct_with_in_place_t(this, p1, __args)
    }
}

impl<T: Copy, U: Copy, _Tp: Copy> NewWithInPlaceTAndArgs<T, U> for __optional_destruct_base<_Tp>
where
    _Tp: NewWithZone<T, (), false, (), (), false>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, __args: T) -> Self {
        __optional_destruct_base::<_Tp>::with_in_place_t::<T>(p1, __args)
    }
}

impl<_Tp: Copy> Reset for __optional_destruct_base<_Tp>
where
    _Tp: Dtor<(), (), (), 0, 0, 0>,
{
    #[inline(always)]
    unsafe fn reset(this: *mut Self) { __optional_destruct_base::<_Tp>::reset(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalDestructBaseTrue<_Tp> {
    pub __val: _Tp,
    pub __engaged: bool,
}

impl<_Tp: Copy> OptionalDestructBaseTrue<_Tp> {
    #[inline(always)]
    pub unsafe fn __null_state(&self) -> *mut i8 { &raw const self.__val as *mut i8 }
}

impl<_Tp: Copy> OptionalDestructBaseTrue<_Tp> {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        *(&raw mut (*this).__val as *mut OptionalDestructBaseUnion<_Tp>) =
            *(&raw mut (*other).__val as *mut OptionalDestructBaseUnion<_Tp>);
        (*this).__engaged = (*other).__engaged;
        this
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        *(&raw mut (*this).__val as *mut OptionalDestructBaseUnion<_Tp>) =
            *(&raw const (*other).__val as *const OptionalDestructBaseUnion<_Tp>);
        (*this).__engaged = (*other).__engaged;
        this
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { __val: rt::room::<_Tp>(), __engaged: false } }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(*this).__null_state() = 0;
        (*this).__engaged = false;
    }

    #[inline]
    pub unsafe fn with_in_place_t(p1: in_place_t, __args: _Tp) -> Self { Self { __val: __args, __engaged: true } }

    #[inline]
    pub unsafe fn with_in_place_t_5(p1: in_place_t, __args: *const _Tp) -> Self {
        Self { __val: *__args, __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_2(p1: in_place_t, __args: *mut _Tp) -> Self {
        Self { __val: *__args, __engaged: true }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn with_in_place_t_4<T: Copy>(p1: in_place_t, __args: T) -> Self
    where
        _Tp: js_objects::New<T>,
    {
        Self { __val: <_Tp as js_objects::New<T>>::new(__args), __engaged: true }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn with_in_place_t_3<T: Copy, U: Copy>(p1: in_place_t, __args: T) -> Self
    where
        _Tp: api::New<T, U>,
    {
        Self { __val: <_Tp as api::New<T, U>>::new(__args), __engaged: true }
    }

    #[inline]
    pub unsafe fn reset(this: *mut Self) {
        if (*this).__engaged {
            (*this).__engaged = false;
        }
    }
}

#[cfg(feature = "v8")]
pub type OptionalDestructBaseI32Pair = OptionalDestructBaseTrue<allocator<pair<i32, GapMoveTargets<Register>>>>;

#[cfg(feature = "v8")]
pub type OptionalDestructBaseI32Pair_2 = OptionalDestructBaseTrue<allocator<pair<i32, GapMoveTargets<XMMRegister>>>>;

#[cfg(feature = "v8")]
pub type OptionalDestructBaseSegmentedTableSegment =
    OptionalDestructBaseTrue<pair<SegmentedTableSegment<ExternalPointerTableEntry, 536870912>, CompactionResult>>;

pub type OptionalDestructBaseElementOfImplCorpusTypeTupleTrue =
    OptionalDestructBaseTrue<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>;

#[cfg(feature = "unittests")]
pub type OptionalDestructBaseI8 = OptionalDestructBaseTrue<variant_2<__traits<i8, ElementOfImplCorpusType>, UnionI8>>;

#[cfg(feature = "unittests")]
pub type OptionalDestructBaseElementOfImplCorpusTypeVariantI32 =
    OptionalDestructBaseTrue<variant_2<__traits<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>>;

#[cfg(feature = "unittests")]
pub type OptionalDestructBaseElementOfImplCorpusTypeVariantU32 =
    OptionalDestructBaseTrue<variant_2<__traits<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>>;

#[cfg(feature = "unittests")]
pub type OptionalDestructBaseFlag = OptionalDestructBaseTrue<variant_2<__traits<Flag, Flag>, UnionFlag>>;

#[cfg(feature = "v8")]
pub type OptionalDestructBaseFnFunctionRef =
    OptionalDestructBaseTrue<FunctionRef<unsafe fn(usize, *mut ValueNode, *mut ValueNode) -> ReduceResult>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalDestructBaseUnion<_Tp> {
    pub __val: _Tp,
}

impl<_Tp: Copy> OptionalDestructBaseUnion<_Tp> {
    #[inline(always)]
    pub unsafe fn __null_state(&self) -> *mut i8 { &raw const self.__val as *mut i8 }
}

impl OptionalDestructBaseTrue<i32> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { __val: 0, __engaged: false } }
}

impl OptionalDestructBaseTrue<i8> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { __val: 0, __engaged: false } }
}

impl<T: Copy> OptionalDestructBaseTrue<*const T> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { __val: ptr::null(), __engaged: false } }
}

impl<T: Copy> OptionalDestructBaseTrue<*mut T> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { __val: ptr::null_mut(), __engaged: false } }

    #[inline]
    pub unsafe fn with_in_place_t_ptr<U: Copy>(p1: in_place_t, __args: *mut U) -> Self {
        Self { __val: __args as *mut T, __engaged: true }
    }
}

impl OptionalDestructBaseTrue<usize> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { __val: 0, __engaged: false } }

    #[inline]
    pub unsafe fn with_in_place_t_i32(p1: in_place_t, __args: i32) -> Self {
        Self { __val: __args as usize, __engaged: true }
    }
}

impl OptionalDestructBaseTrue<u32> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { __val: 0, __engaged: false } }
}

impl OptionalDestructBaseTrue<u8> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { __val: 0, __engaged: false } }
}

impl OptionalDestructBaseTrue<u16> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { __val: 0, __engaged: false } }
}

impl OptionalDestructBaseTrue<string_view> {
    #[inline]
    pub unsafe fn with_in_place_t_i8<const N: usize>(p1: in_place_t, __args: *const [i8; N]) -> Self {
        Self { __val: string_view::from_value(__args as *const i8), __engaged: true }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> OptionalDestructBaseTrue<FunctionRef<T>> {
    #[inline]
    pub unsafe fn with_in_place_t_try_reduce_array_map_closure<U: Copy>(p1: in_place_t, __args: *mut U) -> Self
    where
        function_ref::FunctionRef<T>: function_ref::New<*const U, *const U>,
    {
        Self { __val: FunctionRef::<T>::new::<U>(__args), __engaged: true }
    }
}

impl OptionalDestructBaseTrue<MemoryRegion> {
    #[inline]
    pub unsafe fn construct_with_in_place_t(this: *mut Self, p1: in_place_t, __args: *mut MemoryRegion) {
        (*this).__val = *__args;
        (*this).__engaged = true;
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy> OptionalDestructBaseTrue<TNode<T>> {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn with_in_place_t_checked_node<U: Copy>(
        p1: in_place_t,
        __args: *mut CodeAssemblerCheckedNode<U, true>,
    ) -> Self {
        Self { __val: CodeAssemblerCheckedNode::to_t_node(__args), __engaged: true }
    }
}

#[cfg(feature = "v8")]
impl OptionalDestructBaseTrue<Type> {
    #[inline]
    pub unsafe fn with_in_place_t_word_type<const N: usize>(p1: in_place_t, __args: *mut WordType<N>) -> Self {
        Self { __val: (*__args).base, __engaged: true }
    }
}

impl<_Tp: Copy> New_2 for OptionalDestructBaseTrue<_Tp> {
    #[inline(always)]
    unsafe fn new() -> Self { OptionalDestructBaseTrue::<_Tp>::new() }
}

impl<_Tp: Copy> Construct_2 for OptionalDestructBaseTrue<_Tp> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { OptionalDestructBaseTrue::<_Tp>::construct(this) }
}

impl<_Tp: Copy, T: Copy> NewWithInPlaceTAndArgs<_Tp, T> for OptionalDestructBaseTrue<_Tp> {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, __args: _Tp) -> Self { OptionalDestructBaseTrue::<_Tp>::with_in_place_t(p1, __args) }
}

rt::forward!(OptionalDestructBaseTrue<MemoryRegion> as ConstructWithInPlaceT<MemoryRegion, MemoryRegion>: construct(this: *mut Self, p1: in_place_t, __args: *mut MemoryRegion) = Self::construct_with_in_place_t);
#[cfg(feature = "v8")]
rt::forward!(OptionalDestructBaseTrue<BasicBlockRef> as ConstructWithInPlaceT<BasicBlockRef, *mut *mut BasicBlockRef>: construct(this: *mut Self, p1: in_place_t, __args: *mut BasicBlockRef) = Self::construct_with_in_place_t);

impl<_Tp: Copy> Reset for OptionalDestructBaseTrue<_Tp> {
    #[inline(always)]
    unsafe fn reset(this: *mut Self) { OptionalDestructBaseTrue::<_Tp>::reset(this) }
}

pub trait New_2: Sized {
    unsafe fn new() -> Self;
}

pub trait Construct_2: Sized {
    unsafe fn construct(this: *mut Self);
}

pub trait ConstructWithInPlaceT<_Tp, _Args0>: Sized {
    unsafe fn construct(this: *mut Self, p1: in_place_t, __args: *mut _Tp);
}

pub trait NewWithInPlaceTAndArgs<T, _Args0>: Sized {
    unsafe fn new(p1: in_place_t, __args: T) -> Self;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base<_Tp, T> {
    pub base: T,
    pub _of: PhantomData<_Tp>,
}

impl<_Tp: Copy, T: Copy> __optional_storage_base<_Tp, T> {
    #[inline]
    pub unsafe fn with_in_place_t_and_<U: Copy, V: Copy>(p1: in_place_t, p2: U) -> Self
    where
        T: NewWithInPlaceTAndArgs<U, V>,
    {
        Self { base: <T as NewWithInPlaceTAndArgs<U, V>>::new(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn new() -> Self
    where
        T: New_2,
    {
        Self { base: <T as New_2>::new(), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self)
    where
        T: Construct_2,
    {
        <T as Construct_2>::construct(this as *mut T);
    }

    #[inline]
    pub unsafe fn construct_with_in_place_t<U: Copy>(this: *mut Self, p1: in_place_t, p2: *mut _Tp)
    where
        T: ConstructWithInPlaceT<_Tp, U>,
    {
        <T as ConstructWithInPlaceT<_Tp, U>>::construct(this as *mut T, p1, p2);
    }
}

impl __optional_storage_base<i32, OptionalDestructBaseTrue<i32>> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: OptionalDestructBaseTrue::<i32>::new_2(), _of: PhantomData } }
}

impl<_Tp: Copy> __optional_storage_base<_Tp, __optional_destruct_base<_Tp>> {
    #[inline]
    pub unsafe fn construct_with_in_place_t_ref(this: *mut Self, p1: in_place_t, p2: *mut _Tp)
    where
        _Tp: Ctor<*const _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        __optional_destruct_base::<_Tp>::construct_with_in_place_t_ref(
            this as *mut __optional_destruct_base<_Tp>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        _Tp: Dtor<(), (), (), 0, 0, 0>,
    {
        __optional_destruct_base::<_Tp>::destroy(this as *mut __optional_destruct_base<_Tp>);
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__ref(p1: in_place_t, p2: *mut _Tp) -> Self
    where
        _Tp: NewWithZone<*const _Tp, (), false, (), (), false>,
    {
        Self { base: __optional_destruct_base::<_Tp>::with_in_place_t_ref(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn construct_with_in_place_t_2<T: Copy>(this: *mut Self, p1: in_place_t, p2: *mut T)
    where
        _Tp: ConstructWithGenJitOptimizeClosure<T>,
    {
        __optional_destruct_base::<_Tp>::construct_with_in_place_t_2::<T>(
            this as *mut __optional_destruct_base<_Tp>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn destroy_3(this: *mut Self) {
        __optional_destruct_base::destroy_3(this as *mut __optional_destruct_base<_Tp>);
    }

    #[inline]
    pub unsafe fn has_value(this: *const Self) -> bool { (*this).base.__engaged }

    #[inline]
    pub unsafe fn __get_mut(this: *mut Self) -> *mut _Tp { &raw mut (*this).base.__val }

    #[inline]
    pub unsafe fn __get(this: *const Self) -> *const _Tp { &raw const (*this).base.__val }

    #[inline]
    pub unsafe fn __get_move(this: *mut Self) -> *mut _Tp { &raw mut (*this).base.__val }

    #[inline]
    pub unsafe fn __construct_with_2_args<_Args0: Copy, _Args1: Copy, T: Copy, U: Copy>(
        this: *mut Self,
        __args: T,
        __args_2: U,
    ) where
        *mut _Tp: memory::ConstructAt<T, U, _Args0, _Args1>,
    {
        <*mut _Tp as memory::ConstructAt<T, U, _Args0, _Args1>>::__construct_at(
            &raw mut (*this).base.__val,
            __args,
            __args_2,
        );
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_with_arg<T: Copy>(this: *mut Self, __args: T)
    where
        _Tp: NewWithZone<T, (), false, (), (), false>,
    {
        __construct_at_with_arg_4::<_, _, (), false, (), (), false>(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct(this: *mut Self, __args: *mut _Tp)
    where
        _Tp: Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        __construct_at_with_arg_6::<_, _, 0>(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_with_arg_2<T: Copy>(this: *mut Self, __args: T)
    where
        _Tp: NewWithZone<T, (), false, (), (), false>,
    {
        __construct_at_with_arg_7(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_with_arg_4<T: Copy>(this: *mut Self, __args: *mut T)
    where
        _Tp: ConstructWithIsolate_2<T>,
    {
        __construct_at_with_arg_10(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_with_3_args<
        _Args0: Copy,
        _Args1: Copy,
        _Args2: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
    >(
        this: *mut Self,
        __args: T,
        __args_2: U,
        __args_3: V,
    ) where
        *mut _Tp: ConstructAt<T, U, V, _Args0, _Args1, _Args2, W>,
    {
        <*mut _Tp as ConstructAt<T, U, V, _Args0, _Args1, _Args2, W>>::__construct_at(
            &raw mut (*this).base.__val,
            __args,
            __args_2,
            __args_3,
        );
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_ptr<_Args1: Copy, _Args2: Copy, T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        __args: *mut T,
        __args_2: _Args1,
        __args_3: _Args2,
        __args_4: U,
        __args_5: V,
    ) where
        *mut _Tp: ConstructAtSimd128ReplaceLaneOp<*mut T, _Args1, _Args2, U, V, ()>,
    {
        __construct_at_with_5_args::<_Tp, *mut T, _Args1, _Args2, U, V, ()>(
            &raw mut (*this).base.__val,
            __args,
            __args_2,
            __args_3,
            __args_4,
            __args_5,
        );
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_2(this: *mut Self)
    where
        _Tp: lazy_instance::Construct,
    {
        __construct_at_ptr_3(&raw mut (*this).base.__val);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_3(this: *mut Self, __args: *mut _Tp)
    where
        _Tp: Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        __construct_at_ptr(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_with_arg_5<T: Copy>(this: *mut Self, __args: *mut T)
    where
        _Tp: NewWithZone<*const T, (), false, (), (), false>,
    {
        __construct_at_with_arg_13(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_with_arg_3<T: Copy>(this: *mut Self, __args: T)
    where
        _Tp: Ctor<T, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        __construct_at_with_arg_9(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_ref(this: *mut Self, __args: *mut _Tp)
    where
        _Tp: NewWithZone<*const _Tp, (), false, (), (), false>,
    {
        __construct_at_with_arg_12(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_from_optional_copy_base_2(
        this: *mut Self,
        __opt: *const OptionalCopyBaseFalse<_Tp, __optional_destruct_base<_Tp>>,
    ) where
        _Tp: NewWithZone<*const _Tp, (), false, (), (), false>,
    {
        if Self::has_value(__opt as *const Self) {
            Self::__construct_with_arg::<*const _Tp>(this, Self::__get(__opt as *const Self));
        }
    }

    #[inline]
    pub unsafe fn __construct_from_optional_move_base_2(
        this: *mut Self,
        __opt: *mut __optional_move_base<_Tp, __optional_destruct_base<_Tp>>,
    ) where
        _Tp: NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        if Self::has_value(__opt as *const Self) {
            Self::__construct_with_arg::<*mut _Tp>(this, Self::__get_move(__opt as *mut Self));
        }
    }

    #[inline]
    pub unsafe fn __construct_from_optional_move_base_3(
        this: *mut Self,
        __opt: *mut __optional_move_base<_Tp, __optional_destruct_base<_Tp>>,
    ) where
        _Tp: Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        if Self::has_value(__opt as *const Self) {
            Self::__construct(this, Self::__get_move(__opt as *mut Self));
        }
    }

    #[inline]
    pub unsafe fn __construct_from_optional_copy_base_3(
        this: *mut Self,
        __opt: *const OptionalCopyBaseFalse<_Tp, __optional_destruct_base<_Tp>>,
    ) where
        _Tp: NewWithZone<*const _Tp, (), false, (), (), false>,
    {
        if Self::has_value(__opt as *const Self) {
            Self::__construct_with_arg_2::<*const _Tp>(this, Self::__get(__opt as *const Self));
        }
    }

    #[inline]
    pub unsafe fn __construct_from(
        this: *mut Self,
        __opt: *mut __optional_move_base<_Tp, __optional_destruct_base<_Tp>>,
    ) where
        _Tp: NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        if Self::has_value(__opt as *const Self) {
            Self::__construct_with_arg_2::<*mut _Tp>(this, Self::__get_move(__opt as *mut Self));
        }
    }

    #[inline]
    pub unsafe fn __construct_from_optional_copy_base(
        this: *mut Self,
        __opt: *const OptionalCopyBaseFalse<_Tp, __optional_destruct_base<_Tp>>,
    ) where
        _Tp: Ctor<*const _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        if Self::has_value(__opt as *const Self) {
            Self::__construct_with_arg_3::<*const _Tp>(this, Self::__get(__opt as *const Self));
        }
    }

    #[inline]
    pub unsafe fn __construct_from_optional_move_base(
        this: *mut Self,
        __opt: *mut __optional_move_base<_Tp, __optional_destruct_base<_Tp>>,
    ) where
        _Tp: Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        if Self::has_value(__opt as *const Self) {
            Self::__construct_with_arg_3::<*mut _Tp>(this, Self::__get_move(__opt as *mut Self));
        }
    }

    #[inline]
    pub unsafe fn __assign_from_optional_move_assign_base_2(
        this: *mut Self,
        __opt: *mut OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>,
    ) where
        _Tp: OpAssign<*mut _Tp, (), (), ()>
            + Dtor<(), (), (), 0, 0, 0>
            + NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        if (*this).base.__engaged == Self::has_value(__opt as *const Self) {
            if (*this).base.__engaged {
                <_Tp as OpAssign<*mut _Tp, (), (), ()>>::op_assign(
                    &raw mut (*this).base.__val,
                    Self::__get_move(__opt as *mut Self),
                );
            }
        } else if (*this).base.__engaged {
            __optional_destruct_base::<_Tp>::reset(this as *mut __optional_destruct_base<_Tp>);
        } else {
            Self::__construct_with_arg::<*mut _Tp>(this, Self::__get_move(__opt as *mut Self));
        }
    }

    #[inline]
    pub unsafe fn __assign_from(
        this: *mut Self,
        __opt: *mut OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>,
    ) where
        _Tp: OpAssign<*mut _Tp, (), (), ()>
            + Dtor<(), (), (), 0, 0, 0>
            + Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        if (*this).base.__engaged == Self::has_value(__opt as *const Self) {
            if (*this).base.__engaged {
                <_Tp as OpAssign<*mut _Tp, (), (), ()>>::op_assign(
                    &raw mut (*this).base.__val,
                    Self::__get_move(__opt as *mut Self),
                );
            }
        } else if (*this).base.__engaged {
            __optional_destruct_base::<_Tp>::reset(this as *mut __optional_destruct_base<_Tp>);
        } else {
            Self::__construct(this, Self::__get_move(__opt as *mut Self));
        }
    }

    #[inline]
    pub unsafe fn __assign_from_optional_move_assign_base(
        this: *mut Self,
        __opt: *mut OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>,
    ) where
        _Tp: OpAssign<*mut _Tp, (), (), ()>
            + NewWithZone<*mut _Tp, (), false, (), (), false>
            + Dtor<(), (), (), 0, 0, 0>,
    {
        if (*this).base.__engaged == Self::has_value(__opt as *const Self) {
            if (*this).base.__engaged {
                <_Tp as OpAssign<*mut _Tp, (), (), ()>>::op_assign(
                    &raw mut (*this).base.__val,
                    Self::__get_move(__opt as *mut Self),
                );
            }
        } else if (*this).base.__engaged {
            __optional_destruct_base::<_Tp>::reset(this as *mut __optional_destruct_base<_Tp>);
        } else {
            Self::__construct_with_arg_2::<*mut _Tp>(this, Self::__get_move(__opt as *mut Self));
        }
    }
}

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseIRObject =
    __optional_storage_base<Span<IRObject>, OptionalDestructBaseTrue<Span<IRObject>>>;

impl __optional_storage_base<i8, OptionalDestructBaseTrue<i8>> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: OptionalDestructBaseTrue::<i8>::new_2(), _of: PhantomData } }
}

impl<T: Copy> __optional_storage_base<*const T, OptionalDestructBaseTrue<*const T>> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: OptionalDestructBaseTrue::<*const T>::new_2(), _of: PhantomData } }
}

impl<_Tp: Copy> __optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>> {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        OptionalDestructBaseTrue::assign_move(
            this as *mut OptionalDestructBaseTrue<_Tp>,
            other as *mut OptionalDestructBaseTrue<_Tp>,
        );
        this
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        OptionalDestructBaseTrue::assign(
            this as *mut OptionalDestructBaseTrue<_Tp>,
            other as *const OptionalDestructBaseTrue<_Tp>,
        );
        this
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__5(p1: in_place_t, p2: *const _Tp) -> Self {
        Self { base: OptionalDestructBaseTrue::with_in_place_t_5(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__2(p1: in_place_t, p2: *mut _Tp) -> Self {
        Self { base: OptionalDestructBaseTrue::with_in_place_t_2(p1, p2), _of: PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn with_in_place_t_and__4<T: Copy>(p1: in_place_t, p2: T) -> Self
    where
        _Tp: js_objects::New<T>,
    {
        Self { base: OptionalDestructBaseTrue::<_Tp>::with_in_place_t_4::<T>(p1, p2), _of: PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn with_in_place_t_and__3<T: Copy, U: Copy>(p1: in_place_t, p2: T) -> Self
    where
        _Tp: api::New<T, U>,
    {
        Self { base: OptionalDestructBaseTrue::<_Tp>::with_in_place_t_3::<T, U>(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn has_value(self) -> bool { self.base.__engaged }

    #[inline]
    pub unsafe fn has_value_2(this: *const Self) -> bool { (*this).base.__engaged }

    #[inline]
    pub unsafe fn __get_mut(this: *mut Self) -> *mut _Tp { &raw mut (*this).base.__val }

    #[inline]
    pub unsafe fn __get(this: *const Self) -> *const _Tp { &raw const (*this).base.__val }

    #[inline]
    pub unsafe fn __get_move(this: *mut Self) -> *mut _Tp { &raw mut (*this).base.__val }

    #[inline]
    pub unsafe fn __construct_with_arg(this: *mut Self, __args: _Tp) {
        __construct_at_with_arg(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct(this: *mut Self)
    where
        _Tp: v8_maybe::New,
    {
        __construct_at_ptr_2(&raw mut (*this).base.__val);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_with_arg_3(this: *mut Self, __args: _Tp) {
        __construct_at_with_arg_3(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_with_arg_2(this: *mut Self, __args: *mut _Tp) {
        __construct_at_with_arg_2(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_with_2_args<_Args0: Copy, _Args1: Copy, T: Copy, U: Copy>(
        this: *mut Self,
        __args: T,
        __args_2: U,
    ) where
        *mut _Tp: memory::ConstructAt<T, U, _Args0, _Args1>,
    {
        <*mut _Tp as memory::ConstructAt<T, U, _Args0, _Args1>>::__construct_at(
            &raw mut (*this).base.__val,
            __args,
            __args_2,
        );
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_ptr_ref<_Args1: Copy, T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        __args: T,
        __args_2: _Args1,
        __args_3: U,
    ) where
        *mut _Tp: ConstructAtLoopInvariantPropertyFilter<T, _Args1, U, *mut T, *mut V>,
    {
        <*mut _Tp as ConstructAtLoopInvariantPropertyFilter<T, _Args1, U, *mut T, *mut V>>::__construct_at(
            &raw mut (*this).base.__val,
            __args,
            __args_2,
            __args_3,
        );
        (*this).base.__engaged = true;
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __construct_2<_Args0: Copy>(this: *mut Self, __args: _Args0)
    where
        _Tp: api::New<_Args0, String>,
    {
        __construct_at_with_arg_5::<_, _, String>(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_with_arg_4<T: Copy>(this: *mut Self, __args: T)
    where
        _Tp: NewWithZone<T, (), false, (), (), false>,
    {
        __construct_at_with_arg_4::<_, _, (), false, (), (), false>(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

impl<T: Copy> __optional_storage_base<*mut T, OptionalDestructBaseTrue<*mut T>> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: OptionalDestructBaseTrue::<*mut T>::new_2(), _of: PhantomData } }

    #[inline]
    pub unsafe fn with_in_place_t_and__ptr<U: Copy>(p1: in_place_t, p2: *mut U) -> Self {
        Self { base: OptionalDestructBaseTrue::with_in_place_t_ptr(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn __construct_ptr<U: Copy>(this: *mut Self, __args: *mut U) {
        __construct_at_ptr_ptr_move(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

#[cfg(feature = "v8")]
pub type OptionalStorageBaseInternalScope = __optional_storage_base<
    InternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>,
    __optional_destruct_base<InternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseStringDictionaryEntry =
    __optional_storage_base<DictionaryEntry<string>, __optional_destruct_base<DictionaryEntry<string>>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseI32DictionaryEntry =
    __optional_storage_base<DictionaryEntry<vector<i32, allocator<i32>>>, OptionalDestructBaseI32Vector>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseU8DictionaryEntry =
    __optional_storage_base<DictionaryEntry<vector<u8, allocator<u8>>>, OptionalDestructBaseU8>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseU16DictionaryEntry =
    __optional_storage_base<DictionaryEntry<vector<u16, allocator<u16>>>, OptionalDestructBaseU16>;

impl __optional_storage_base<usize, OptionalDestructBaseTrue<usize>> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: OptionalDestructBaseTrue::<usize>::new_2(), _of: PhantomData } }

    #[inline]
    pub unsafe fn with_in_place_t_and__6(p1: in_place_t, p2: i32) -> Self {
        Self { base: OptionalDestructBaseTrue::<usize>::with_in_place_t_i32(p1, p2), _of: PhantomData }
    }
}

#[cfg(feature = "v8")]
pub type OptionalStorageBaseI32Allocator =
    __optional_storage_base<allocator<pair<i32, GapMoveTargets<Register>>>, OptionalDestructBaseI32Pair>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseI32Allocator_2 = __optional_storage_base<
    allocator<pair<i32, GapMoveTargetsRegister>>,
    OptionalDestructBaseTrue<allocator<pair<i32, GapMoveTargetsRegister>>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseI32Allocator_3 =
    __optional_storage_base<allocator<pair<i32, GapMoveTargets<XMMRegister>>>, OptionalDestructBaseI32Pair_2>;

pub type OptionalStorageBaseI32Array = __optional_storage_base<array<i32, 4>, OptionalDestructBaseTrue<array<i32, 4>>>;

pub type OptionalStorageBaseU8Array = __optional_storage_base<array<u8, 16>, OptionalDestructBaseTrue<array<u8, 16>>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseFnFunction = __optional_storage_base<
    function<*mut vector<MapValueString, allocator<MapValueString>>>,
    OptionalDestructBaseFnFunction,
>;

#[cfg(not(feature = "libv8.so"))]
pub type OptionalStorageBaseFnFunction_2 = __optional_storage_base<
    function<*mut vector<SetI32Allocator, allocator<SetI32Allocator>>>,
    OptionalDestructBaseFnFunction_2,
>;

#[cfg(not(feature = "libv8.so"))]
pub type OptionalStorageBaseFnFunction_3 =
    __optional_storage_base<function<*mut vector<string, allocator<string>>>, OptionalDestructBaseFnFunction_3>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseFnFunction_4 = __optional_storage_base<
    function<*mut VectorValueVector>,
    __optional_destruct_base<function<*mut VectorValueVector>>,
>;

#[cfg(not(feature = "libv8.so"))]
pub type OptionalStorageBaseFnFunction_5 =
    __optional_storage_base<function<*mut VectorI32Vector>, __optional_destruct_base<function<*mut VectorI32Vector>>>;

#[cfg(not(feature = "libv8.so"))]
pub type OptionalStorageBaseFnFunction_6 =
    __optional_storage_base<function<*mut VectorU8Vector>, __optional_destruct_base<function<*mut VectorU8Vector>>>;

#[cfg(not(feature = "libv8.so"))]
pub type OptionalStorageBaseFnFunction_7 =
    __optional_storage_base<function<*mut VectorU16Vector>, __optional_destruct_base<function<*mut VectorU16Vector>>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseFnFunction_8 = __optional_storage_base<
    function<*mut VectorDriverActionSpec>,
    __optional_destruct_base<function<*mut VectorDriverActionSpec>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseFnFunction_9 =
    __optional_storage_base<function<*mut VectorEdgeSpec>, __optional_destruct_base<function<*mut VectorEdgeSpec>>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseFnFunction_10 = __optional_storage_base<
    function<*mut VectorSourceModuleSpec>,
    __optional_destruct_base<function<*mut VectorSourceModuleSpec>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseFnFunction_11 =
    __optional_storage_base<function<*mut VectorStmtSpec>, __optional_destruct_base<function<*mut VectorStmtSpec>>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseFnFunction_12 = __optional_storage_base<
    function<*mut VectorSyntheticModuleKind>,
    __optional_destruct_base<function<*mut VectorSyntheticModuleKind>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseFnFunction_13 = __optional_storage_base<
    function<*mut VectorFuzzBinopOp>,
    __optional_destruct_base<function<*mut VectorFuzzBinopOp>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseFnFunction_14 =
    __optional_storage_base<function<*mut VectorFieldType>, __optional_destruct_base<function<*mut VectorFieldType>>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseFnFunction_15 = __optional_storage_base<
    function<*mut VectorModuleVector>,
    __optional_destruct_base<function<*mut VectorModuleVector>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseFnFunction_16 = __optional_storage_base<
    function<*mut VectorRecursionGroup>,
    __optional_destruct_base<function<*mut VectorRecursionGroup>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseFnFunction_17 =
    __optional_storage_base<function<*mut VectorSubType>, __optional_destruct_base<function<*mut VectorSubType>>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseFnFunction_18 =
    __optional_storage_base<function<*mut VectorValType>, __optional_destruct_base<function<*mut VectorValType>>>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseFnFunction_19 = __optional_storage_base<
    function<*mut LocationReference>,
    __optional_destruct_base<function<*mut LocationReference>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseFnFunction_20 = __optional_storage_base<
    function_7<*mut TaggedHeapObject, *mut CompressedObjectSlot, *mut TaggedHeapObject>,
    __optional_destruct_base<function_7<*mut TaggedHeapObject, *mut CompressedObjectSlot, *mut TaggedHeapObject>>,
>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type OptionalStorageBaseFnFunction_21 = __optional_storage_base<
    function<*const __policy_storage, *mut Node>,
    __optional_destruct_base<function<*const __policy_storage, *mut Node>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseCopyableAnyList = __optional_storage_base<
    list<CopyableAny, allocator<CopyableAny>>,
    __optional_destruct_base<list<CopyableAny, allocator<CopyableAny>>>,
>;

pub type OptionalStorageBaseElementOfImplCorpusTypeList = __optional_storage_base<
    list<ElementOfImplCorpusType, allocator<usize>>,
    __optional_destruct_base<list<ElementOfImplCorpusType, allocator<usize>>>,
>;

impl<T: Copy> __optional_storage_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>> {
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self) {
        __optional_destruct_base::<list<T, allocator<T>>>::destroy_2(
            this as *mut __optional_destruct_base<list<T, allocator<T>>>,
        );
    }

    #[inline]
    pub unsafe fn __construct_list(this: *mut Self, __args: *mut list<T, allocator<T>>) {
        __construct_at_with_arg_list::<T, *mut list<T, allocator<T>>>(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

pub type OptionalStorageBaseI32List =
    __optional_storage_base<list<i32, allocator<i32>>, __optional_destruct_base<list<i32, allocator<i32>>>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseI8Tuple = __optional_storage_base<
    list<TupleI8, allocator<TupleI8>>,
    __optional_destruct_base<list<TupleI8, allocator<TupleI8>>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseElementOfImplCorpusTypeList_2 = __optional_storage_base<
    list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>,
    __optional_destruct_base<list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseU8ListTuple = __optional_storage_base<
    list<TupleU8ListU8, allocator<TupleU8ListU8>>,
    __optional_destruct_base<list<TupleU8ListU8, allocator<TupleU8ListU8>>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseStringList = __optional_storage_base<
    list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>,
    __optional_destruct_base<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseI8VariantTuple = __optional_storage_base<
    list<TupleI8Variant, allocator<TupleI8Variant>>,
    __optional_destruct_base<list<TupleI8Variant, allocator<TupleI8Variant>>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseElementOfImplCorpusTypeVariantList = __optional_storage_base<
    list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
    __optional_destruct_base<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseVariantTuple = __optional_storage_base<
    list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>,
    __optional_destruct_base<
        list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>,
    >,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseElementOfImplCorpusTypeVariantVariant = __optional_storage_base<
    list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
    __optional_destruct_base<
        list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
    >,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseU8List = __optional_storage_base<
    list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>,
    __optional_destruct_base<list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseTupleList = __optional_storage_base<
    list<VariantVariant, allocator<VariantVariant>>,
    __optional_destruct_base<list<VariantVariant, allocator<VariantVariant>>>,
>;

pub type OptionalStorageBaseUnitValue = __optional_storage_base<optional<u32>, OptionalDestructBaseTrue<optional<u32>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseUnit = __optional_storage_base<optional<Unit>, OptionalDestructBaseTrue<optional<Unit>>>;

pub type OptionalStorageBaseUsizeOptional =
    __optional_storage_base<optional<usize>, OptionalDestructBaseTrue<optional<usize>>>;

pub type OptionalStorageBaseI32Pair = __optional_storage_base<pair<i32, i32>, OptionalDestructBaseTrue<pair<i32, i32>>>;

pub type OptionalStorageBaseU32Pair = __optional_storage_base<pair<u32, u32>, OptionalDestructBaseTrue<pair<u32, u32>>>;

pub type OptionalStorageBaseUsizePair =
    __optional_storage_base<pair<usize, usize>, OptionalDestructBaseTrue<pair<usize, usize>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseMaybeObjectHandle = __optional_storage_base<
    pair<MaybeObjectHandle, MaybeObjectHandle>,
    OptionalDestructBaseTrue<pair<MaybeObjectHandle, MaybeObjectHandle>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseSegmentedTableSegment = __optional_storage_base<
    pair<SegmentedTableSegment<ExternalPointerTableEntry, 536870912>, CompactionResult>,
    OptionalDestructBaseSegmentedTableSegment,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseJitPageReference = __optional_storage_base<
    pair<JitPageReference, JitPageReference>,
    __optional_destruct_base<pair<JitPageReference, JitPageReference>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseContextRef =
    __optional_storage_base<pair<ContextRef, usize>, OptionalDestructBaseTrue<pair<ContextRef, usize>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseNodeU32 =
    __optional_storage_base<pair<*mut Node, u32>, OptionalDestructBaseTrue<pair<*mut Node, u32>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseNodeUsize =
    __optional_storage_base<pair<*mut Node, usize>, OptionalDestructBaseTrue<pair<*mut Node, usize>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseUseInterval =
    __optional_storage_base<pair<UseInterval, UseInterval>, OptionalDestructBaseTrue<pair<UseInterval, UseInterval>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseModuleTypeIndex =
    __optional_storage_base<pair<ModuleTypeIndex, u32>, OptionalDestructBaseTrue<pair<ModuleTypeIndex, u32>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseWasmWrapperHandle =
    __optional_storage_base<shared_ptr<WasmWrapperHandle>, __optional_destruct_base<shared_ptr<WasmWrapperHandle>>>;

impl __optional_storage_base<string, __optional_destruct_base<string>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__i8<const N: usize>(p1: in_place_t, p2: *const [i8; N]) -> Self {
        Self { base: __optional_destruct_base::<string>::with_in_place_t_i8(p1, p2), _of: PhantomData }
    }
}

impl __optional_storage_base<string_view, OptionalDestructBaseTrue<string_view>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__i8<const N: usize>(p1: in_place_t, p2: *const [i8; N]) -> Self {
        Self { base: OptionalDestructBaseTrue::with_in_place_t_i8(p1, p2), _of: PhantomData }
    }
}

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseCopyableAnyTupleCopyableAny = __optional_storage_base<
    tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
    OptionalDestructBaseCopyableAnyTuple,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseCopyableAnyTuple = __optional_storage_base<
    tuple<CopyableAny, CopyableAny, CopyableAny>,
    __optional_destruct_base<tuple<CopyableAny, CopyableAny, CopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseElementOfImplCorpusTypeTupleCopyableAnyCopyableAny = __optional_storage_base<
    tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
    __optional_destruct_base<tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseElementOfImplCorpusTypeTupleCopyableAnyElementOfImplCorpusType = __optional_storage_base<
    tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>,
    OptionalDestructBaseElementOfImplCorpusTypeTupleFalse,
>;

pub type OptionalStorageBaseElementOfImplCorpusTypeTupleElementOfImplCorpusType = __optional_storage_base<
    tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
    OptionalDestructBaseElementOfImplCorpusTypeTupleTrue,
>;

pub type OptionalStorageBaseElementOfImplCorpusTypeTupleU8U8 = __optional_storage_base<
    tuple_13<ElementOfImplCorpusType, u8, bool>,
    OptionalDestructBaseTrue<tuple_13<ElementOfImplCorpusType, u8, bool>>,
>;

pub type OptionalStorageBaseElementOfImplCorpusTypeTupleU8 = __optional_storage_base<
    tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
    OptionalDestructBaseTrue<tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseASTNode = __optional_storage_base<
    tuple<ASTNode, CopyableAny, CopyableAny>,
    __optional_destruct_base<tuple<ASTNode, CopyableAny, CopyableAny>>,
>;

pub type OptionalStorageBaseI32TupleTuple =
    __optional_storage_base<tuple<i32, i32, tuple_1_3>, OptionalDestructBaseTrue<tuple<i32, i32, tuple_1_3>>>;

pub type OptionalStorageBaseI32TupleArray =
    __optional_storage_base<TupleArray<array<i32, 4>>, OptionalDestructBaseTrue<TupleArray<array<i32, 4>>>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseCopyableAnyListTuple =
    __optional_storage_base<TupleList<list<CopyableAny, allocator<CopyableAny>>>, OptionalDestructBaseCopyableAnyList>;

pub type OptionalStorageBaseI32TupleList =
    __optional_storage_base<TupleListList<list<i32, allocator<i32>>>, OptionalDestructBaseI32List>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseStringTuple = __optional_storage_base<
    TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
    OptionalDestructBaseString,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseElementOfImplCorpusTypeVariantList_2 = __optional_storage_base<
    TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>,
    OptionalDestructBaseElementOfImplCorpusTypeTupleVariant,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseTupleVariant = __optional_storage_base<
    TupleList<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>,
    OptionalDestructBaseTuple,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseVariantList =
    __optional_storage_base<TupleList<list<VariantVariant, allocator<VariantVariant>>>, OptionalDestructBaseVariant>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseCopyableAnyTupleTuple =
    __optional_storage_base<TupleTuple<TupleCopyableAny>, __optional_destruct_base<TupleTuple<TupleCopyableAny>>>;

pub type OptionalStorageBaseElementOfImplCorpusTypeTuple =
    __optional_storage_base<TupleTuple<tuple_1_4>, OptionalDestructBaseTrue<TupleTuple<tuple_1_4>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseMapV = __optional_storage_base<TupleV<V<Map>>, OptionalDestructBaseTrue<TupleV<V<Map>>>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseWord32Tuple =
    __optional_storage_base<TupleV<V<Word32>>, OptionalDestructBaseTrue<TupleV<V<Word32>>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseWord64 =
    __optional_storage_base<TupleV<V<Word64>>, OptionalDestructBaseTrue<TupleV<V<Word64>>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseDuration = __optional_storage_base<
    unique_ptr<Duration, default_delete<Duration>>,
    __optional_destruct_base<unique_ptr<Duration, default_delete<Duration>>>,
>;

impl<T: Copy>
    __optional_storage_base<
        unique_ptr<T, default_delete<T>>,
        __optional_destruct_base<unique_ptr<T, default_delete<T>>>,
    >
{
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        T: OperatorDelete,
    {
        __optional_destruct_base::<unique_ptr<T, default_delete<T>>>::destroy_2(
            this as *mut __optional_destruct_base<unique_ptr<T, default_delete<T>>>,
        );
    }
}

#[cfg(feature = "v8")]
pub type OptionalStorageBaseInstant = __optional_storage_base<
    unique_ptr<Instant, default_delete<Instant>>,
    __optional_destruct_base<unique_ptr<Instant, default_delete<Instant>>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseParsedDate = __optional_storage_base<
    unique_ptr<ParsedDate, default_delete<ParsedDate>>,
    __optional_destruct_base<unique_ptr<ParsedDate, default_delete<ParsedDate>>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseParsedDateTime = __optional_storage_base<
    unique_ptr<ParsedDateTime, default_delete<ParsedDateTime>>,
    __optional_destruct_base<unique_ptr<ParsedDateTime, default_delete<ParsedDateTime>>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseParsedZonedDateTime = __optional_storage_base<
    unique_ptr<ParsedZonedDateTime, default_delete<ParsedZonedDateTime>>,
    __optional_destruct_base<unique_ptr<ParsedZonedDateTime, default_delete<ParsedZonedDateTime>>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBasePlainDate = __optional_storage_base<
    unique_ptr<PlainDate, default_delete<PlainDate>>,
    __optional_destruct_base<unique_ptr<PlainDate, default_delete<PlainDate>>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBasePlainDateTime = __optional_storage_base<
    unique_ptr<PlainDateTime, default_delete<PlainDateTime>>,
    __optional_destruct_base<unique_ptr<PlainDateTime, default_delete<PlainDateTime>>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBasePlainMonthDay = __optional_storage_base<
    unique_ptr<PlainMonthDay, default_delete<PlainMonthDay>>,
    __optional_destruct_base<unique_ptr<PlainMonthDay, default_delete<PlainMonthDay>>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBasePlainTime = __optional_storage_base<
    unique_ptr<PlainTime, default_delete<PlainTime>>,
    __optional_destruct_base<unique_ptr<PlainTime, default_delete<PlainTime>>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBasePlainYearMonth = __optional_storage_base<
    unique_ptr<PlainYearMonth, default_delete<PlainYearMonth>>,
    __optional_destruct_base<unique_ptr<PlainYearMonth, default_delete<PlainYearMonth>>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseProvider = __optional_storage_base<
    unique_ptr<Provider, default_delete<Provider>>,
    __optional_destruct_base<unique_ptr<Provider, default_delete<Provider>>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseZonedDateTime = __optional_storage_base<
    unique_ptr<ZonedDateTime, default_delete<ZonedDateTime>>,
    __optional_destruct_base<unique_ptr<ZonedDateTime, default_delete<ZonedDateTime>>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseI8Variant =
    __optional_storage_base<variant_2<__traits<i8, ElementOfImplCorpusType>, UnionI8>, OptionalDestructBaseI8>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseCopyableAnyVariant = __optional_storage_base<
    variant<TraitsString, CopyConstructorStringTuple>,
    __optional_destruct_base<variant<TraitsString, CopyConstructorStringTuple>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType = __optional_storage_base<
    variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
    OptionalDestructBaseTrue<variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseElementOfImplCorpusTypeVariantI32 = __optional_storage_base<
    variant_2<__traits<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
    OptionalDestructBaseElementOfImplCorpusTypeVariantI32,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseElementOfImplCorpusTypeVariantU32 = __optional_storage_base<
    variant_2<__traits<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
    OptionalDestructBaseElementOfImplCorpusTypeVariantU32,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseElementOfImplCorpusTypeVariant = __optional_storage_base<
    variant_3<8, CopyAssignmentElementOfImplCorpusType>,
    OptionalDestructBaseTrue<variant_3<8, CopyAssignmentElementOfImplCorpusType>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseElementOfImplCorpusTypeVariantVariant_2 = __optional_storage_base<
    variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
    OptionalDestructBaseTrue<variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseFlag =
    __optional_storage_base<variant_2<__traits<Flag, Flag>, UnionFlag>, OptionalDestructBaseFlag>;

impl<T: Copy> __optional_storage_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>> {
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self) {
        __optional_destruct_base::<vector<T, allocator<T>>>::destroy_2(
            this as *mut __optional_destruct_base<vector<T, allocator<T>>>,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with_in_place_t_and__vector_ref(p1: in_place_t, p2: *mut vector<T, allocator<T>>) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    {
        Self { base: __optional_destruct_base::with_in_place_t_vector_ref(p1, p2), _of: PhantomData }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with_in_place_t_and__vector(p1: in_place_t, p2: *const vector<T, allocator<T>>) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    {
        Self { base: __optional_destruct_base::with_in_place_t_vector(p1, p2), _of: PhantomData }
    }
}

pub type OptionalStorageBaseF64 =
    __optional_storage_base<vector<f64, allocator<f64>>, __optional_destruct_base<vector<f64, allocator<f64>>>>;

pub type OptionalStorageBaseF32 =
    __optional_storage_base<vector<f32, allocator<f32>>, __optional_destruct_base<vector<f32, allocator<f32>>>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseRegexpDFAEdge = __optional_storage_base<
    vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>,
    __optional_destruct_base<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>,
>;

pub type OptionalStorageBaseI32Vector =
    __optional_storage_base<vector<i32, allocator<i32>>, __optional_destruct_base<vector<i32, allocator<i32>>>>;

pub type OptionalStorageBaseStringVector = __optional_storage_base<
    vector<string, allocator<string>>,
    __optional_destruct_base<vector<string, allocator<string>>>,
>;

pub type OptionalStorageBaseU8Vector =
    __optional_storage_base<vector<u8, allocator<u8>>, __optional_destruct_base<vector<u8, allocator<u8>>>>;

pub type OptionalStorageBaseU32Vector =
    __optional_storage_base<vector<u32, allocator<u32>>, __optional_destruct_base<vector<u32, allocator<u32>>>>;

pub type OptionalStorageBaseUsizeVector =
    __optional_storage_base<vector<usize, allocator<usize>>, __optional_destruct_base<vector<usize, allocator<usize>>>>;

pub type OptionalStorageBaseU16Vector =
    __optional_storage_base<vector<u16, allocator<u16>>, __optional_destruct_base<vector<u16, allocator<u16>>>>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseTypeConstraint = __optional_storage_base<
    vector<TypeConstraint, allocator<TypeConstraint>>,
    __optional_destruct_base<vector<TypeConstraint, allocator<TypeConstraint>>>,
>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseTypeExpression = __optional_storage_base<
    vector<*mut TypeExpression, allocator<*mut TypeExpression>>,
    __optional_destruct_base<vector<*mut TypeExpression, allocator<*mut TypeExpression>>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseNativeModule =
    __optional_storage_base<weak_ptr<NativeModule>, __optional_destruct_base<weak_ptr<NativeModule>>>;

impl __optional_storage_base<u32, OptionalDestructBaseTrue<u32>> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: OptionalDestructBaseTrue::<u32>::new_2(), _of: PhantomData } }
}

impl __optional_storage_base<u8, OptionalDestructBaseTrue<u8>> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: OptionalDestructBaseTrue::<u8>::new_2(), _of: PhantomData } }
}

impl __optional_storage_base<u16, OptionalDestructBaseTrue<u16>> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: OptionalDestructBaseTrue::<u16>::new_2(), _of: PhantomData } }
}

#[cfg(feature = "v8")]
pub type OptionalStorageBaseJSRegExpFlag =
    __optional_storage_base<Flags<JSRegExpFlag, u32>, OptionalDestructBaseTrue<Flags<JSRegExpFlag, u32>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseFnFunctionRef = __optional_storage_base<
    FunctionRef<unsafe fn(usize, *mut ValueNode) -> ReduceResult>,
    OptionalDestructBaseTrue<FunctionRef<unsafe fn(usize, *mut ValueNode) -> ReduceResult>>,
>;

#[cfg(feature = "v8")]
impl<T: Copy> __optional_storage_base<FunctionRef<T>, OptionalDestructBaseTrue<FunctionRef<T>>> {
    #[inline]
    pub unsafe fn with_in_place_t_and_try_reduce_array_map_closure<U: Copy>(p1: in_place_t, p2: *mut U) -> Self
    where
        function_ref::FunctionRef<T>: function_ref::New<*const U, *const U>,
    {
        Self {
            base: OptionalDestructBaseTrue::<FunctionRef<T>>::with_in_place_t_try_reduce_array_map_closure::<U>(p1, p2),
            _of: PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
pub type OptionalStorageBaseFnFunctionRef_2 = __optional_storage_base<
    FunctionRef<unsafe fn(usize, *mut ValueNode, *mut ValueNode) -> ReduceResult>,
    OptionalDestructBaseFnFunctionRef,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseValueNodeSmallVector =
    __optional_storage_base<SmallVector<*mut ValueNode, 8>, __optional_destruct_base<SmallVector<*mut ValueNode, 8>>>;

pub type OptionalStorageBaseI8UniqueArray =
    __optional_storage_base<UniqueArray<i8>, __optional_destruct_base<UniqueArray<i8>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseUsizeVector_2 =
    __optional_storage_base<Vector<usize>, OptionalDestructBaseTrue<Vector<usize>>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseCppGCManagedPtr =
    __optional_storage_base<CppGCManagedPtr<NativeModule>, __optional_destruct_base<CppGCManagedPtr<NativeModule>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseInternalizedString = __optional_storage_base<
    DirectHandle<InternalizedString>,
    OptionalDestructBaseTrue<DirectHandle<InternalizedString>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseMapDirectHandle =
    __optional_storage_base<DirectHandle<Map>, OptionalDestructBaseTrue<DirectHandle<Map>>>;

#[cfg(feature = "testing")]
pub type OptionalStorageBaseJSFunctionDirectHandleVector =
    __optional_storage_base<DirectHandleVector<JSFunction>, __optional_destruct_base<DirectHandleVector<JSFunction>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseU16FastJsonStringifier =
    __optional_storage_base<FastJsonStringifier<u16>, __optional_destruct_base<FastJsonStringifier<u16>>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseMapHandle = __optional_storage_base<Handle<Map>, OptionalDestructBaseTrue<Handle<Map>>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseObjectHandle =
    __optional_storage_base<Handle<Object>, OptionalDestructBaseTrue<Handle<Object>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseStringHandle =
    __optional_storage_base<Handle<String>, OptionalDestructBaseTrue<Handle<String>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseJSArrayMaybeDirectHandle =
    __optional_storage_base<MaybeDirectHandle<JSArray>, OptionalDestructBaseTrue<MaybeDirectHandle<JSArray>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseStringMaybeDirectHandle =
    __optional_storage_base<MaybeDirectHandle<String>, OptionalDestructBaseTrue<MaybeDirectHandle<String>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseBlockState =
    __optional_storage_base<ParserBaseBlockState<Parser>, __optional_destruct_base<ParserBaseBlockState<Parser>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseBlockState_2 =
    __optional_storage_base<ParserBaseBlockState<PreParser>, __optional_destruct_base<ParserBaseBlockState<PreParser>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseI32RecyclingZoneAllocator =
    __optional_storage_base<RecyclingZoneAllocator<i32>, OptionalDestructBaseTrue<RecyclingZoneAllocator<i32>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseUsizeRecyclingZoneAllocator =
    __optional_storage_base<RecyclingZoneAllocator<usize>, OptionalDestructBaseTrue<RecyclingZoneAllocator<usize>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseFreelistHead = __optional_storage_base<
    FreelistHead<CppHeapPointerTableEntry, 536870912>,
    OptionalDestructBaseTrue<FreelistHead<CppHeapPointerTableEntry, 536870912>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseFreelistHead_2 = __optional_storage_base<
    FreelistHead<ExternalPointerTableEntry, 536870912>,
    OptionalDestructBaseTrue<FreelistHead<ExternalPointerTableEntry, 536870912>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseFreelistHead_3 = __optional_storage_base<
    FreelistHead<JSDispatchEntry, 536870912>,
    OptionalDestructBaseTrue<FreelistHead<JSDispatchEntry, 536870912>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseFreelistHead_4 = __optional_storage_base<
    FreelistHead<TrustedPointerTableEntry, 67108864>,
    OptionalDestructBaseTrue<FreelistHead<TrustedPointerTableEntry, 67108864>>,
>;

#[cfg(feature = "builtins")]
pub type OptionalStorageBaseAllocationSite =
    __optional_storage_base<TNode<AllocationSite>, OptionalDestructBaseTrue<TNode<AllocationSite>>>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy> __optional_storage_base<TNode<T>, OptionalDestructBaseTrue<TNode<T>>> {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn with_in_place_t_and_checked_node<U: Copy>(
        p1: in_place_t,
        p2: *mut CodeAssemblerCheckedNode<U, true>,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::with_in_place_t_checked_node(p1, p2), _of: PhantomData }
    }
}

#[cfg(feature = "builtins")]
pub type OptionalStorageBaseBoolT = __optional_storage_base<TNode<BoolT>, OptionalDestructBaseTrue<TNode<BoolT>>>;

#[cfg(feature = "builtins")]
pub type OptionalStorageBaseFixedArrayTNode =
    __optional_storage_base<TNode<FixedArray>, OptionalDestructBaseTrue<TNode<FixedArray>>>;

#[cfg(feature = "builtins")]
pub type OptionalStorageBaseFloat64T =
    __optional_storage_base<TNode<Float64T>, OptionalDestructBaseTrue<TNode<Float64T>>>;

#[cfg(feature = "builtins")]
pub type OptionalStorageBaseHeapObjectTNode =
    __optional_storage_base<TNode<HeapObject>, OptionalDestructBaseTrue<TNode<HeapObject>>>;

#[cfg(feature = "builtins")]
pub type OptionalStorageBaseInt32T = __optional_storage_base<TNode<Int32T>, OptionalDestructBaseTrue<TNode<Int32T>>>;

#[cfg(feature = "builtins")]
pub type OptionalStorageBaseIntPtrT = __optional_storage_base<TNode<IntPtrT>, OptionalDestructBaseTrue<TNode<IntPtrT>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseJSArrayTNode =
    __optional_storage_base<TNode<JSArray>, OptionalDestructBaseTrue<TNode<JSArray>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseJSDispatchHandleT =
    __optional_storage_base<TNode<JSDispatchHandleT>, OptionalDestructBaseTrue<TNode<JSDispatchHandleT>>>;

#[cfg(feature = "builtins")]
pub type OptionalStorageBaseJSReceiver =
    __optional_storage_base<TNode<JSReceiver>, OptionalDestructBaseTrue<TNode<JSReceiver>>>;

#[cfg(feature = "builtins")]
pub type OptionalStorageBaseMapTNode = __optional_storage_base<TNode<Map>, OptionalDestructBaseTrue<TNode<Map>>>;

#[cfg(feature = "builtins")]
pub type OptionalStorageBaseNativeContextTNode =
    __optional_storage_base<TNode<NativeContext>, OptionalDestructBaseTrue<TNode<NativeContext>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseObjectTNode =
    __optional_storage_base<TNode<Object>, OptionalDestructBaseTrue<TNode<Object>>>;

#[cfg(feature = "builtins")]
pub type OptionalStorageBaseSmi = __optional_storage_base<TNode<Smi>, OptionalDestructBaseTrue<TNode<Smi>>>;

#[cfg(feature = "builtins")]
pub type OptionalStorageBaseUint32T = __optional_storage_base<TNode<Uint32T>, OptionalDestructBaseTrue<TNode<Uint32T>>>;

#[cfg(feature = "builtins")]
pub type OptionalStorageBaseUintPtrT =
    __optional_storage_base<TNode<UintPtrT>, OptionalDestructBaseTrue<TNode<UintPtrT>>>;

#[cfg(feature = "builtins")]
pub type OptionalStorageBaseJSAny = __optional_storage_base<TNode<JSAny>, OptionalDestructBaseTrue<TNode<JSAny>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseCode = __optional_storage_base<Tagged<Code>, OptionalDestructBaseTrue<Tagged<Code>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseConsStringTagged =
    __optional_storage_base<Tagged<ConsString>, OptionalDestructBaseTrue<Tagged<ConsString>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseDebugInfo =
    __optional_storage_base<Tagged<DebugInfo>, OptionalDestructBaseTrue<Tagged<DebugInfo>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseGcSafeCode =
    __optional_storage_base<Tagged<GcSafeCode>, OptionalDestructBaseTrue<Tagged<GcSafeCode>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseInstructionStream =
    __optional_storage_base<Tagged<InstructionStream>, OptionalDestructBaseTrue<Tagged<InstructionStream>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseJSFunctionTagged =
    __optional_storage_base<Tagged<JSFunction>, OptionalDestructBaseTrue<Tagged<JSFunction>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseMapTagged = __optional_storage_base<Tagged<Map>, OptionalDestructBaseTrue<Tagged<Map>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseName = __optional_storage_base<Tagged<Name>, OptionalDestructBaseTrue<Tagged<Name>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseNativeContextTagged =
    __optional_storage_base<Tagged<NativeContext>, OptionalDestructBaseTrue<Tagged<NativeContext>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBasePropertyCell =
    __optional_storage_base<Tagged<PropertyCell>, OptionalDestructBaseTrue<Tagged<PropertyCell>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseScript = __optional_storage_base<Tagged<Script>, OptionalDestructBaseTrue<Tagged<Script>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseVMStateGC = __optional_storage_base<
    VMState<{ StateTag::GC as u16 }>,
    __optional_destruct_base<VMState<{ StateTag::GC as u16 }>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseVMStateLOGGING = __optional_storage_base<
    VMState<{ StateTag::LOGGING as u16 }>,
    __optional_destruct_base<VMState<{ StateTag::LOGGING as u16 }>>,
>;

#[cfg(feature = "v8")]
impl __optional_storage_base<Zone, __optional_destruct_base<Zone>> {
    #[inline]
    pub unsafe fn construct_with_in_place_t_accounting_allocator<const N: usize>(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut AccountingAllocator,
        p3: *const [i8; N],
    ) {
        __optional_destruct_base::construct_with_in_place_t_accounting_allocator(
            this as *mut __optional_destruct_base<Zone>,
            p1,
            p2,
            p3,
        );
    }
}

#[cfg(feature = "v8")]
pub type OptionalStorageBaseMapRef =
    __optional_storage_base<ZoneCompactSet<MapRef>, OptionalDestructBaseTrue<ZoneCompactSet<MapRef>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseBoolZoneList =
    __optional_storage_base<ZoneList<bool>, OptionalDestructBaseTrue<ZoneList<bool>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseU8ZoneList =
    __optional_storage_base<ZoneList<Vector<u8>>, OptionalDestructBaseTrue<ZoneList<Vector<u8>>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseU16ZoneList =
    __optional_storage_base<ZoneList<Vector<u16>>, OptionalDestructBaseTrue<ZoneList<Vector<u16>>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseI32ZoneMap =
    __optional_storage_base<ZoneMapLess<i32, i32>, __optional_destruct_base<ZoneMapLess<i32, i32>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseVariable = __optional_storage_base<
    ZoneVector<pair<Variable, OpIndex>>,
    __optional_destruct_base<ZoneVector<pair<Variable, OpIndex>>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseU8ZoneVector =
    __optional_storage_base<ZoneVector<u8>, __optional_destruct_base<ZoneVector<u8>>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseCopyAssignable =
    __optional_storage_base<ZoneVector<CopyAssignable>, __optional_destruct_base<ZoneVector<CopyAssignable>>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseMoveAssignable =
    __optional_storage_base<ZoneVector<MoveAssignable>, __optional_destruct_base<ZoneVector<MoveAssignable>>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseNotAssignable =
    __optional_storage_base<ZoneVector<NotAssignable>, __optional_destruct_base<ZoneVector<NotAssignable>>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseTrivial =
    __optional_storage_base<ZoneVector<Trivial>, __optional_destruct_base<ZoneVector<Trivial>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseBoolZoneVector =
    __optional_storage_base<ZoneVector<ZoneVector<bool>>, __optional_destruct_base<ZoneVector<ZoneVector<bool>>>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseKnownCondition = __optional_storage_base<
    KnownCondition<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>>,
    OptionalDestructBaseTrue<
        KnownCondition<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>>,
    >,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseKnownCondition_2 = __optional_storage_base<
    KnownCondition<
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
        >,
    >,
    OptionalDestructBaseTrue<
        KnownCondition<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            >,
        >,
    >,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseKnownCondition_3 = __optional_storage_base<
    KnownCondition<
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
        >,
    >,
    OptionalDestructBaseTrue<
        KnownCondition<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
            >,
        >,
    >,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseKnownCondition_4 = __optional_storage_base<
    KnownCondition<LateLoadEliminationReducer<WasmCodeCoverageReducer>>,
    OptionalDestructBaseTrue<KnownCondition<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseKnownCondition_5 = __optional_storage_base<
    KnownCondition<
        MachineOptimizationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
        >,
    >,
    OptionalDestructBaseTrue<
        KnownCondition<
            MachineOptimizationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
            >,
        >,
    >,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseAssemblerSimplifiedOptimizationReducer = __optional_storage_base<
    CatchScopeImpl<AssemblerSimplifiedOptimizationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerSimplifiedOptimizationReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseAssemblerAssertTypesReducer = __optional_storage_base<
    CatchScopeImpl<AssemblerAssertTypesReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerAssertTypesReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseAssemblerBlockInstrumentationReducer = __optional_storage_base<
    CatchScopeImpl<AssemblerBlockInstrumentationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerBlockInstrumentationReducer>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseAssemblerBranchEliminationReducerMachineOptimizationReducer = __optional_storage_base<
    CatchScopeImpl<AssemblerBranchEliminationReducerMachineOptimizationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerBranchEliminationReducerMachineOptimizationReducer>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseAssemblerBranchEliminationReducer = __optional_storage_base<
    CatchScopeImpl<AssemblerBranchEliminationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerBranchEliminationReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseAssemblerDeadCodeEliminationReducerStackCheckLoweringReducer = __optional_storage_base<
    CatchScopeImpl<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseAssemblerDeadCodeEliminationReducer = __optional_storage_base<
    CatchScopeImpl<AssemblerDeadCodeEliminationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerDeadCodeEliminationReducer>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseAssemblerDuplicationOptimizationReducer = __optional_storage_base<
    CatchScopeImpl<AssemblerDuplicationOptimizationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerDuplicationOptimizationReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseAssemblerIfElseCascadeToSwitchReducer = __optional_storage_base<
    CatchScopeImpl<AssemblerIfElseCascadeToSwitchReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerIfElseCascadeToSwitchReducer>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseAssemblerInstructionSelectionNormalizationReducer = __optional_storage_base<
    CatchScopeImpl<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>,
    __optional_destruct_base<CatchScopeImpl<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseAssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer = __optional_storage_base<
    CatchScopeImpl<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseAssemblerLateEscapeAnalysisReducerValueNumberingReducer = __optional_storage_base<
    CatchScopeImpl<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseAssemblerLateLoadEliminationReducerMachineOptimizationReducer = __optional_storage_base<
    CatchScopeImpl<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseAssemblerLateLoadEliminationReducer = __optional_storage_base<
    CatchScopeImpl<AssemblerLateLoadEliminationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerLateLoadEliminationReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseAssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer =
    __optional_storage_base<
        CatchScopeImpl<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>,
        __optional_destruct_base<
            CatchScopeImpl<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>,
        >,
    >;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseAssemblerLoadStoreSimplificationReducer = __optional_storage_base<
    CatchScopeImpl<AssemblerLoadStoreSimplificationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerLoadStoreSimplificationReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseAssemblerLoopOptimizationReducer = __optional_storage_base<
    CatchScopeImpl<AssemblerLoopOptimizationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerLoopOptimizationReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseAssemblerLoopPeelingReducerMachineOptimizationReducer = __optional_storage_base<
    CatchScopeImpl<AssemblerLoopPeelingReducerMachineOptimizationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerLoopPeelingReducerMachineOptimizationReducer>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseAssemblerLoopPeelingReducer = __optional_storage_base<
    CatchScopeImpl<AssemblerLoopPeelingReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerLoopPeelingReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseAssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer = __optional_storage_base<
    CatchScopeImpl<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseAssemblerLoopStackCheckElisionReducerLoopUnrollingReducer = __optional_storage_base<
    CatchScopeImpl<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseAssemblerMachineLoweringReducer = __optional_storage_base<
    CatchScopeImpl<AssemblerMachineLoweringReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerMachineLoweringReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseAssemblerMachineOptimizationReducerBranchEliminationReducer = __optional_storage_base<
    CatchScopeImpl<AssemblerMachineOptimizationReducerBranchEliminationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerMachineOptimizationReducerBranchEliminationReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseAssemblerMachineOptimizationReducerMemoryOptimizationReducer = __optional_storage_base<
    CatchScopeImpl<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseAssemblerMachineOptimizationReducerValueNumberingReducer = __optional_storage_base<
    CatchScopeImpl<AssemblerMachineOptimizationReducerValueNumberingReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerMachineOptimizationReducerValueNumberingReducer>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseAssemblerMachineOptimizationReducer = __optional_storage_base<
    CatchScopeImpl<AssemblerMachineOptimizationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerMachineOptimizationReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseAssemblerMaglevAssertTypesReducer = __optional_storage_base<
    CatchScopeImpl<AssemblerMaglevAssertTypesReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerMaglevAssertTypesReducer>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseAssemblerSelectLoweringReducer = __optional_storage_base<
    CatchScopeImpl<AssemblerSelectLoweringReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerSelectLoweringReducer>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseAssemblerStoreStoreEliminationReducer = __optional_storage_base<
    CatchScopeImpl<AssemblerStoreStoreEliminationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerStoreStoreEliminationReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseAssemblerTypedOptimizationsReducer = __optional_storage_base<
    CatchScopeImpl<AssemblerTypedOptimizationsReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerTypedOptimizationsReducer>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseAssemblerValueNumberingReducer = __optional_storage_base<
    CatchScopeImpl<AssemblerValueNumberingReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerValueNumberingReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseAssemblerWasmInJSInliningReducer = __optional_storage_base<
    CatchScopeImpl<AssemblerWasmInJSInliningReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerWasmInJSInliningReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseAssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer = __optional_storage_base<
    CatchScopeImpl<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseAssemblerWasmLoadEliminationReducer = __optional_storage_base<
    CatchScopeImpl<AssemblerWasmLoadEliminationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerWasmLoadEliminationReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseAssemblerWasmLoweringReducerMachineOptimizationReducer = __optional_storage_base<
    CatchScopeImpl<AssemblerWasmLoweringReducerMachineOptimizationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerWasmLoweringReducerMachineOptimizationReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseAssemblerWasmLoweringReducerStringEscapeAnalysisReducer = __optional_storage_base<
    CatchScopeImpl<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseAssemblerWasmRevecReducer = __optional_storage_base<
    CatchScopeImpl<AssemblerWasmRevecReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerWasmRevecReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseAssemblerWasmShuffleReducer = __optional_storage_base<
    CatchScopeImpl<AssemblerWasmShuffleReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerWasmShuffleReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseAssembler = __optional_storage_base<
    CatchScopeImpl<AssemblerGraphVisitor>,
    __optional_destruct_base<CatchScopeImpl<AssemblerGraphVisitor>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseAssemblerGraphVisitor = __optional_storage_base<
    CatchScopeImpl<AssemblerGraphVisitor_2>,
    __optional_destruct_base<CatchScopeImpl<AssemblerGraphVisitor_2>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseAssemblerDataViewLoweringReducer = __optional_storage_base<
    CatchScopeImpl<AssemblerDataViewLoweringReducerVariableReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerDataViewLoweringReducerVariableReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseOperationStateLiveness = __optional_storage_base<
    FixedOpIndexSidetable<OperationStateLiveness>,
    __optional_destruct_base<FixedOpIndexSidetable<OperationStateLiveness>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseSnapshotTableSnapshot = __optional_storage_base<
    SnapshotTableSnapshot<OpIndex, VariableData>,
    OptionalDestructBaseTrue<SnapshotTableSnapshot<OpIndex, VariableData>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseSnapshotTableSnapshot_2 = __optional_storage_base<
    SnapshotTableSnapshot<StoreObservability, MaybeRedundantStoresKeyData>,
    OptionalDestructBaseTrue<SnapshotTableSnapshot<StoreObservability, MaybeRedundantStoresKeyData>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseSnapshotTableSnapshot_3 =
    __optional_storage_base<SnapshotTableSnapshot<Type>, OptionalDestructBaseTrue<SnapshotTableSnapshot<Type>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseBoolSnapshotTableKey = __optional_storage_base<
    SnapshotTableKey<bool, NoKeyData>,
    OptionalDestructBaseTrue<SnapshotTableKey<bool, NoKeyData>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseTypeSnapshotTableKey = __optional_storage_base<
    SnapshotTableKey<Type, NoKeyData>,
    OptionalDestructBaseTrue<SnapshotTableKey<Type, NoKeyData>>,
>;

#[cfg(feature = "v8")]
impl __optional_storage_base<Type, OptionalDestructBaseTrue<Type>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__move<const N: usize>(p1: in_place_t, p2: *mut WordType<N>) -> Self {
        Self { base: OptionalDestructBaseTrue::with_in_place_t_word_type(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn __construct_float_type<const N: usize>(this: *mut Self, __args: *mut FloatType<N>) {
        __construct_at_float_type(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_word_type<const N: usize>(this: *mut Self, __args: *mut WordType<N>) {
        __construct_at_word_type(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_from<const N: usize>(this: *mut Self, __opt: *mut optional<FloatType<N>>) {
        if __optional_storage_base::has_value_2(
            __opt as *const __optional_storage_base<FloatType<N>, OptionalDestructBaseTrue<FloatType<N>>>,
        ) {
            Self::__construct_float_type(
                this,
                __optional_storage_base::<FloatType<N>, OptionalDestructBaseTrue<FloatType<N>>>::__get_move(
                    __opt as *mut __optional_storage_base<FloatType<N>, OptionalDestructBaseTrue<FloatType<N>>>,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn __construct_from_optional<const N: usize>(this: *mut Self, __opt: *mut optional<WordType<N>>) {
        if __optional_storage_base::has_value_2(
            __opt as *const __optional_storage_base<WordType<N>, OptionalDestructBaseTrue<WordType<N>>>,
        ) {
            Self::__construct_word_type(
                this,
                __optional_storage_base::<WordType<N>, OptionalDestructBaseTrue<WordType<N>>>::__get_move(
                    __opt as *mut __optional_storage_base<WordType<N>, OptionalDestructBaseTrue<WordType<N>>>,
                ),
            );
        }
    }
}

#[cfg(feature = "v8")]
pub type OptionalStorageBaseConsStringV =
    __optional_storage_base<V<ConsString>, OptionalDestructBaseTrue<V<ConsString>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseFreshlyAllocatedBigInt =
    __optional_storage_base<V<FreshlyAllocatedBigInt>, OptionalDestructBaseTrue<V<FreshlyAllocatedBigInt>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseHeapNumber =
    __optional_storage_base<V<HeapNumber>, OptionalDestructBaseTrue<V<HeapNumber>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseHeapObjectV =
    __optional_storage_base<V<HeapObject>, OptionalDestructBaseTrue<V<HeapObject>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBasePropertyArray =
    __optional_storage_base<V<PropertyArray>, OptionalDestructBaseTrue<V<PropertyArray>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseSeqOneByteString =
    __optional_storage_base<V<SeqOneByteString>, OptionalDestructBaseTrue<V<SeqOneByteString>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseSeqTwoByteString =
    __optional_storage_base<V<SeqTwoByteString>, OptionalDestructBaseTrue<V<SeqTwoByteString>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseFixedArrayUnion = __optional_storage_base<
    V<Union<FixedArray, FixedDoubleArray>>,
    OptionalDestructBaseTrue<V<Union<FixedArray, FixedDoubleArray>>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseWasmArray = __optional_storage_base<V<WasmArray>, OptionalDestructBaseTrue<V<WasmArray>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseWasmContinuationObject =
    __optional_storage_base<V<WasmContinuationObject>, OptionalDestructBaseTrue<V<WasmContinuationObject>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseWasmStruct =
    __optional_storage_base<V<WasmStruct>, OptionalDestructBaseTrue<V<WasmStruct>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseWord = __optional_storage_base<V<Word>, OptionalDestructBaseTrue<V<Word>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseWord32 = __optional_storage_base<V<Word32>, OptionalDestructBaseTrue<V<Word32>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseValueNodeTuple = __optional_storage_base<
    IgnoreListCursor<TupleValueNode>,
    OptionalDestructBaseTrue<IgnoreListCursor<TupleValueNode>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBasePendingSplice = __optional_storage_base<
    PendingSplice<MaglevGraphBuilder>,
    __optional_destruct_base<PendingSplice<MaglevGraphBuilder>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBasePendingSplice_2 = __optional_storage_base<
    PendingSplice<MaglevGraphOptimizer>,
    __optional_destruct_base<PendingSplice<MaglevGraphOptimizer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBasePendingSplice_3 = __optional_storage_base<
    PendingSplice<MaglevPhiRepresentationSelector>,
    __optional_destruct_base<PendingSplice<MaglevPhiRepresentationSelector>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBasePendingSplice_4 = __optional_storage_base<
    PendingSplice<MaglevRangeVerificationProcessor>,
    __optional_destruct_base<PendingSplice<MaglevRangeVerificationProcessor>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBasePendingSplice_5 = __optional_storage_base<
    PendingSplice<RecomputeKnownNodeAspectsProcessor>,
    __optional_destruct_base<PendingSplice<RecomputeKnownNodeAspectsProcessor>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBasePendingSplice_6 = __optional_storage_base<
    PendingSplice<TruncationProcessor>,
    __optional_destruct_base<PendingSplice<TruncationProcessor>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseMaglevGraphBuilder = __optional_storage_base<
    MapInference<MaglevGraphBuilder>,
    OptionalDestructBaseTrue<MapInference<MaglevGraphBuilder>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseSubgraphBaseLabel = __optional_storage_base<
    SubgraphBaseLabel<MaglevSubGraphBuilder, MaglevGraphBuilder>,
    __optional_destruct_base<SubgraphBaseLabel<MaglevSubGraphBuilder, MaglevGraphBuilder>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseSubgraphBaseVariable = __optional_storage_base<
    SubgraphBaseVariable<MaglevSubGraphBuilder, MaglevGraphBuilder>,
    OptionalDestructBaseTrue<SubgraphBaseVariable<MaglevSubGraphBuilder, MaglevGraphBuilder>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseInterpreterThread =
    __optional_storage_base<InterpreterThread<u8>, OptionalDestructBaseTrue<InterpreterThread<u8>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseLookaroundInfo =
    __optional_storage_base<LookaroundInfo<u8>, OptionalDestructBaseTrue<LookaroundInfo<u8>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseInterpreterThread_2 =
    __optional_storage_base<InterpreterThread<u16>, OptionalDestructBaseTrue<InterpreterThread<u16>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseLookaroundInfo_2 =
    __optional_storage_base<LookaroundInfo<u16>, OptionalDestructBaseTrue<LookaroundInfo<u16>>>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseLocalLabelPtr =
    __optional_storage_base<*mut Binding<LocalLabel>, OptionalDestructBaseTrue<*mut Binding<LocalLabel>>>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseLocalLabel =
    __optional_storage_base<Binding<LocalLabel>, __optional_destruct_base<Binding<LocalLabel>>>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseLocalValue =
    __optional_storage_base<*mut Binding<LocalValue>, OptionalDestructBaseTrue<*mut Binding<LocalValue>>>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseGenericType =
    __optional_storage_base<SpecializationKey<GenericType>, __optional_destruct_base<SpecializationKey<GenericType>>>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseTypePtr =
    __optional_storage_base<Stack<*const types::Type>, __optional_destruct_base<Stack<*const types::Type>>>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseStringStack =
    __optional_storage_base<Stack<string>, __optional_destruct_base<Stack<string>>>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseDefinitionLocation =
    __optional_storage_base<Stack<DefinitionLocation>, __optional_destruct_base<Stack<DefinitionLocation>>>;

impl __optional_storage_base<Stream, __optional_destruct_base<Stream>> {
    #[inline]
    pub unsafe fn __construct_string_ref(this: *mut Self, __args: *mut string) {
        __construct_at_string_ref_stream(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

#[cfg(feature = "v8")]
impl __optional_storage_base<MainAllocator, __optional_destruct_base<MainAllocator>> {
    #[inline]
    pub unsafe fn __construct_local_heap_ptr<T: Copy>(
        this: *mut Self,
        __args: *mut LocalHeap,
        __args_2: *mut T,
        __args_3: StrongAlias<IsNewGenerationTag, bool>,
    ) {
        __construct_at_local_heap(&raw mut (*this).base.__val, __args, __args_2, __args_3);
        (*this).base.__engaged = true;
    }
}

#[cfg(feature = "v8")]
impl __optional_storage_base<RwxMemoryWriteScope, __optional_destruct_base<RwxMemoryWriteScope>> {
    #[inline]
    pub unsafe fn __construct_i8_array<const N: usize>(this: *mut Self, __args: *const [i8; N]) {
        __construct_at_i8(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

impl<T: Copy, U: Copy> __optional_storage_base<pair<T, U>, OptionalDestructBaseTrue<pair<T, U>>> {
    #[inline]
    pub unsafe fn __assign_from(
        this: *mut Self,
        __opt: *mut OptionalMoveAssignBaseFalse<
            pair<T, U>,
            OptionalMoveBaseTrue<pair<T, U>, __optional_copy_base<pair<T, U>>>,
        >,
    ) {
        if (*this).base.__engaged == Self::has_value_2(__opt as *const Self) {
            if (*this).base.__engaged {
                pair::assign_move(&raw mut (*this).base.__val, Self::__get_move(__opt as *mut Self));
            }
        } else if (*this).base.__engaged {
            OptionalDestructBaseTrue::reset(this as *mut OptionalDestructBaseTrue<pair<T, U>>);
        } else {
            Self::__construct_with_arg(this, *Self::__get_move(__opt as *mut Self));
        }
    }
}

impl rt::Destroy for __optional_storage_base<string, __optional_destruct_base<string>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base<string, __optional_destruct_base<string>>) {
        __optional_storage_base::destroy(this)
    }
}

impl<_Tp: Copy> HasValue for __optional_storage_base<_Tp, __optional_destruct_base<_Tp>> {
    #[inline(always)]
    unsafe fn has_value(this: *const Self) -> bool {
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::has_value(this)
    }
}

impl<_Tp: Copy> HasValue for __optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>> {
    #[inline(always)]
    unsafe fn has_value(this: *const Self) -> bool {
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::has_value_2(this)
    }
}

impl<_Tp: Copy> Get<_Tp> for __optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>> {
    #[inline(always)]
    unsafe fn __get(this: *mut Self) -> *mut _Tp {
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_mut(this)
    }
}

impl<_Tp: Copy> Get<_Tp> for __optional_storage_base<_Tp, __optional_destruct_base<_Tp>> {
    #[inline(always)]
    unsafe fn __get(this: *mut Self) -> *mut _Tp {
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get_mut(this)
    }
}

impl<_Tp: Copy> Get_2<_Tp> for __optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>> {
    #[inline(always)]
    unsafe fn __get(this: *const Self) -> *const _Tp {
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get(this)
    }
}

impl<_Tp: Copy> Get_2<_Tp> for __optional_storage_base<_Tp, __optional_destruct_base<_Tp>> {
    #[inline(always)]
    unsafe fn __get(this: *const Self) -> *const _Tp {
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get(this)
    }
}

pub trait ConstructAt<T, U, V, _Args0, _Args1, _Args2, W>: Sized {
    unsafe fn __construct_at(__location: Self, __args: T, __args_2: U, __args_3: V) -> Self;
}

pub trait ConstructAtLoopInvariantPropertyFilter<T, _Args1, U, _Args0, _Args2>: Sized {
    unsafe fn __construct_at(__location: Self, __args: T, __args_2: _Args1, __args_3: U) -> Self;
}

impl<T: Copy, U: Copy, _Args0: Copy, _Args1: Copy, _Tp: Copy> ConstructWith2Args<T, U, _Args0, _Args1>
    for __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>
where
    *mut _Tp: memory::ConstructAt<T, U, _Args0, _Args1>,
{
    #[inline(always)]
    unsafe fn __construct(this: *mut Self, __args: T, __args_2: U) {
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__construct_with_2_args::<_Args0, _Args1, T, U>(
            this, __args, __args_2,
        )
    }
}

impl<T: Copy, U: Copy, _Args0: Copy, _Args1: Copy, _Tp: Copy> ConstructWith2Args<T, U, _Args0, _Args1>
    for __optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>>
where
    *mut _Tp: memory::ConstructAt<T, U, _Args0, _Args1>,
{
    #[inline(always)]
    unsafe fn __construct(this: *mut Self, __args: T, __args_2: U) {
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__construct_with_2_args::<_Args0, _Args1, T, U>(
            this, __args, __args_2,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    ConstructWith3Args<
        *mut Isolate,
        *mut MicrotaskQueue,
        MicrotasksScopeType,
        *mut *mut Isolate,
        *mut T,
        MicrotasksScopeType,
    > for __optional_storage_base<MicrotasksScope, __optional_destruct_base<MicrotasksScope>>
{
    #[inline(always)]
    unsafe fn __construct(
        this: *mut Self,
        __args: *mut Isolate,
        __args_2: *mut MicrotaskQueue,
        __args_3: MicrotasksScopeType,
    ) {
        __optional_storage_base::<MicrotasksScope, __optional_destruct_base<MicrotasksScope>>::__construct_with_3_args::<
            *mut *mut Isolate,
            *mut T,
            MicrotasksScopeType,
            *mut Isolate,
            *mut MicrotaskQueue,
            MicrotasksScopeType,
            v8_microtask_queue::MicrotaskQueue,
        >(this, __args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__optional_storage_base<EmbedderStackStateScope, __optional_destruct_base<EmbedderStackStateScope>> as ConstructWith3Args<*mut Heap, EmbedderStackStateOrigin, EmbedderStackState, *mut Heap, EmbedderStackStateOrigin, *mut EmbedderStackState>: __construct(this: *mut Self, __args: *mut Heap, __args_2: EmbedderStackStateOrigin, __args_3: EmbedderStackState) = Self::__construct_with_3_args::<*mut Heap, EmbedderStackStateOrigin, *mut EmbedderStackState, *mut Heap, EmbedderStackStateOrigin, EmbedderStackState, ()>);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> ConstructWith3Args<*mut Heap, *mut T, InGCTag, *mut *mut Heap, U, *const InGCTag>
    for __optional_storage_base<MainAllocator, __optional_destruct_base<MainAllocator>>
{
    #[inline(always)]
    unsafe fn __construct(this: *mut Self, __args: *mut Heap, __args_2: *mut T, __args_3: InGCTag) {
        __optional_storage_base::<MainAllocator, __optional_destruct_base<MainAllocator>>::__construct_with_3_args::<
            *mut *mut Heap,
            U,
            *const InGCTag,
            *mut Heap,
            *mut T,
            InGCTag,
            SpaceWithLinearArea,
        >(this, __args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
rt::forward!(OptionalStorageBaseU8ZoneVector as ConstructWith3Args<*const u8, *const u8, *mut Zone, *const *const u8, *const u8, *mut *mut Zone>: __construct(this: *mut Self, __args: *const u8, __args_2: *const u8, __args_3: *mut Zone) = Self::__construct_with_3_args::<*const *const u8, *const u8, *mut *mut Zone, *const u8, *const u8, *mut Zone, ()>);

#[cfg(feature = "v8")]
impl<T: Copy>
    ConstructWith3Args<
        *mut MaglevSubGraphBuilder,
        i32,
        initializer_list<*mut SubgraphBaseVariable<MaglevSubGraphBuilder, MaglevGraphBuilder>>,
        *mut MaglevSubGraphBuilder,
        T,
        initializer_list<*mut SubgraphBaseVariable<MaglevSubGraphBuilder, MaglevGraphBuilder>>,
    > for OptionalStorageBaseSubgraphBaseLabel
{
    #[inline(always)]
    unsafe fn __construct(
        this: *mut Self,
        __args: *mut MaglevSubGraphBuilder,
        __args_2: i32,
        __args_3: initializer_list<*mut SubgraphBaseVariable<MaglevSubGraphBuilder, MaglevGraphBuilder>>,
    ) {
        OptionalStorageBaseSubgraphBaseLabel::__construct_with_3_args::<
            *mut MaglevSubGraphBuilder,
            T,
            initializer_list<*mut SubgraphBaseVariable<MaglevSubGraphBuilder, MaglevGraphBuilder>>,
            *mut MaglevSubGraphBuilder,
            i32,
            initializer_list<*mut SubgraphBaseVariable<MaglevSubGraphBuilder, MaglevGraphBuilder>>,
            (),
        >(this, __args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__optional_storage_base<AllocationCounter, __optional_destruct_base<AllocationCounter>> as Construct: __construct(this: *mut Self) = Self::__construct_allocation_counter);
#[cfg(feature = "v8")]
rt::forward!(__optional_storage_base<DisallowJavascriptExecution, __optional_destruct_base<DisallowJavascriptExecution>> as Construct: __construct(this: *mut Self) = Self::__construct_2);
#[cfg(feature = "v8")]
rt::forward!(__optional_storage_base<StdoutStream, __optional_destruct_base<StdoutStream>> as Construct: __construct(this: *mut Self) = Self::__construct_2);
#[cfg(feature = "unittests")]
rt::forward!(__optional_storage_base<CodeSpaceWriteScope, __optional_destruct_base<CodeSpaceWriteScope>> as Construct: __construct(this: *mut Self) = Self::__construct_2);
#[cfg(feature = "v8")]
rt::forward!(__optional_storage_base<LinearAreaOriginalData, __optional_destruct_base<LinearAreaOriginalData>> as Construct: __construct(this: *mut Self) = Self::__construct_linear_area_original_data);

#[cfg(feature = "v8")]
impl<T: Copy>
    ConstructWith3Args<
        *mut LocalHeap,
        *mut T,
        StrongAlias<IsNewGenerationTag, bool>,
        *mut *mut LocalHeap,
        *mut T,
        *const StrongAlias<IsNewGenerationTag, bool>,
    > for __optional_storage_base<MainAllocator, __optional_destruct_base<MainAllocator>>
{
    #[inline(always)]
    unsafe fn __construct(
        this: *mut Self,
        __args: *mut LocalHeap,
        __args_2: *mut T,
        __args_3: StrongAlias<IsNewGenerationTag, bool>,
    ) {
        __optional_storage_base::<MainAllocator, __optional_destruct_base<MainAllocator>>::__construct_local_heap_ptr::<T>(
            this, __args, __args_2, __args_3,
        )
    }
}

#[cfg(feature = "v8")]
rt::forward!(__optional_storage_base<MainAllocator, __optional_destruct_base<MainAllocator>> as ConstructWith4Args<OldSpace, *mut OldSpace>: __construct(this: *mut Self, __args: *mut LocalHeap, __args_2: *mut OldSpace, __args_3: StrongAlias<IsNewGenerationTag, bool>, __args_4: *mut LinearAllocationArea) = Self::__construct_local_heap_old_space);
#[cfg(feature = "v8")]
rt::forward!(__optional_storage_base<MainAllocator, __optional_destruct_base<MainAllocator>> as ConstructWith4Args<SpaceWithLinearArea, *mut SpaceWithLinearArea>: __construct(this: *mut Self, __args: *mut LocalHeap, __args_2: *mut SpaceWithLinearArea, __args_3: StrongAlias<IsNewGenerationTag, bool>, __args_4: *mut LinearAllocationArea) = Self::__construct_local_heap_space_with_linear_area);
#[cfg(feature = "v8")]
rt::forward!(__optional_storage_base<counters_scopes::OptionalTimedHistogramScope, __optional_destruct_base<counters_scopes::OptionalTimedHistogramScope>> as ConstructWith3Args<*mut TimedHistogram, *mut isolate::Isolate, OptionalTimedHistogramScopeMode, *mut TimedHistogram, *mut *mut isolate::Isolate, OptionalTimedHistogramScopeMode>: __construct(this: *mut Self, __args: *mut TimedHistogram, __args_2: *mut isolate::Isolate, __args_3: OptionalTimedHistogramScopeMode) = Self::__construct_timed_histogram);
#[cfg(feature = "v8")]
rt::forward!(__optional_storage_base<BytecodeGeneratorContextScope, __optional_destruct_base<BytecodeGeneratorContextScope>> as ConstructWith3Args<*mut BytecodeGenerator, *mut Scope, bytecode_register::Register, *mut *mut BytecodeGenerator, *mut *mut Scope, *mut bytecode_register::Register>: __construct(this: *mut Self, __args: *mut BytecodeGenerator, __args_2: *mut Scope, __args_3: bytecode_register::Register) = Self::__construct_bytecode_generator);

#[cfg(feature = "v8")]
impl<const N: usize> ConstructFrom<FloatType<N>, optional<FloatType<N>>>
    for __optional_storage_base<Type, OptionalDestructBaseTrue<Type>>
{
    #[inline(always)]
    unsafe fn __construct_from(this: *mut Self, __opt: *mut optional<FloatType<N>>) {
        __optional_storage_base::<Type, OptionalDestructBaseTrue<Type>>::__construct_from::<N>(this, __opt)
    }
}

#[cfg(feature = "v8")]
impl<const N: usize> ConstructFrom<WordType<N>, optional<WordType<N>>>
    for __optional_storage_base<Type, OptionalDestructBaseTrue<Type>>
{
    #[inline(always)]
    unsafe fn __construct_from(this: *mut Self, __opt: *mut optional<WordType<N>>) {
        __optional_storage_base::<Type, OptionalDestructBaseTrue<Type>>::__construct_from_optional::<N>(this, __opt)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base<_Tp> {
    pub base: __optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>>,
}

impl<_Tp: Copy> __optional_copy_base<_Tp> {
    #[inline]
    pub unsafe fn with_in_place_t_and_<T: Copy>(p1: in_place_t, p2: _Tp) -> Self {
        Self { base: __optional_storage_base::with_in_place_t_and_::<_, T>(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base::new() } }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        __optional_storage_base::assign_move(
            this as *mut __optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>>,
            other as *mut __optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>>,
        );
        this
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        __optional_storage_base::construct(this as *mut __optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>>);
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        __optional_storage_base::assign(
            this as *mut __optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>>,
            other as *const __optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>>,
        );
        this
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__5(p1: in_place_t, p2: *const _Tp) -> Self {
        Self { base: __optional_storage_base::with_in_place_t_and__5(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__2(p1: in_place_t, p2: *mut _Tp) -> Self {
        Self { base: __optional_storage_base::with_in_place_t_and__2(p1, p2) }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn with_in_place_t_and__4<T: Copy>(p1: in_place_t, p2: T) -> Self
    where
        _Tp: js_objects::New<T>,
    {
        Self {
            base: __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::with_in_place_t_and__4::<T>(p1, p2),
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn with_in_place_t_and__3<T: Copy, U: Copy>(p1: in_place_t, p2: T) -> Self
    where
        _Tp: api::New<T, U>,
    {
        Self {
            base: __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::with_in_place_t_and__3::<T, U>(p1, p2),
        }
    }
}

impl __optional_copy_base<i32> {
    #[inline]
    pub unsafe fn new_2() -> Self {
        Self { base: __optional_storage_base::<i32, OptionalDestructBaseTrue<i32>>::new_2() }
    }
}

impl __optional_copy_base<i8> {
    #[inline]
    pub unsafe fn new_2() -> Self {
        Self { base: __optional_storage_base::<i8, OptionalDestructBaseTrue<i8>>::new_2() }
    }
}

impl<T: Copy> __optional_copy_base<*const T> {
    #[inline]
    pub unsafe fn new_2() -> Self {
        Self { base: __optional_storage_base::<*const T, OptionalDestructBaseTrue<*const T>>::new_2() }
    }
}

impl<T: Copy> __optional_copy_base<*mut T> {
    #[inline]
    pub unsafe fn new_2() -> Self {
        Self { base: __optional_storage_base::<*mut T, OptionalDestructBaseTrue<*mut T>>::new_2() }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__ptr<U: Copy>(p1: in_place_t, p2: *mut U) -> Self {
        Self { base: __optional_storage_base::with_in_place_t_and__ptr(p1, p2) }
    }
}

impl __optional_copy_base<usize> {
    #[inline]
    pub unsafe fn new_2() -> Self {
        Self { base: __optional_storage_base::<usize, OptionalDestructBaseTrue<usize>>::new_2() }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__6(p1: in_place_t, p2: i32) -> Self {
        Self { base: __optional_storage_base::with_in_place_t_and__6(p1, p2) }
    }
}

#[cfg(feature = "v8")]
pub type OptionalCopyBaseI32Allocator = __optional_copy_base<allocator<pair<i32, GapMoveTargets<Register>>>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseI32Allocator_2 = __optional_copy_base<allocator<pair<i32, GapMoveTargets<XMMRegister>>>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseSegmentedTableSegment =
    __optional_copy_base<pair<SegmentedTableSegment<ExternalPointerTableEntry, 536870912>, CompactionResult>>;

impl __optional_copy_base<string_view> {
    #[inline]
    pub unsafe fn with_in_place_t_and__i8<const N: usize>(p1: in_place_t, p2: *const [i8; N]) -> Self {
        Self {
            base:
                __optional_storage_base::<string_view, OptionalDestructBaseTrue<string_view>>::with_in_place_t_and__i8(
                    p1, p2,
                ),
        }
    }
}

pub type OptionalCopyBaseElementOfImplCorpusTypeTupleU8 =
    __optional_copy_base<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseI8Variant = __optional_copy_base<variant_2<__traits<i8, ElementOfImplCorpusType>, UnionI8>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseElementOfImplCorpusTypeVariantI32 =
    __optional_copy_base<variant_2<__traits<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseElementOfImplCorpusTypeVariantU32 =
    __optional_copy_base<variant_2<__traits<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseFlag = __optional_copy_base<variant_2<__traits<Flag, Flag>, UnionFlag>>;

impl __optional_copy_base<u32> {
    #[inline]
    pub unsafe fn new_2() -> Self {
        Self { base: __optional_storage_base::<u32, OptionalDestructBaseTrue<u32>>::new_2() }
    }
}

impl __optional_copy_base<u8> {
    #[inline]
    pub unsafe fn new_2() -> Self {
        Self { base: __optional_storage_base::<u8, OptionalDestructBaseTrue<u8>>::new_2() }
    }
}

impl __optional_copy_base<u16> {
    #[inline]
    pub unsafe fn new_2() -> Self {
        Self { base: __optional_storage_base::<u16, OptionalDestructBaseTrue<u16>>::new_2() }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __optional_copy_base<FunctionRef<T>> {
    #[inline]
    pub unsafe fn with_in_place_t_and_try_reduce_array_map_closure<U: Copy>(p1: in_place_t, p2: *mut U) -> Self
    where
        function_ref::FunctionRef<T>: function_ref::New<*const U, *const U>,
    {
        Self { base: __optional_storage_base::<FunctionRef<T>, OptionalDestructBaseTrue<FunctionRef<T>>>::with_in_place_t_and_try_reduce_array_map_closure::<U>(p1, p2) }
    }
}

#[cfg(feature = "v8")]
pub type OptionalCopyBaseFnFunctionRef =
    __optional_copy_base<FunctionRef<unsafe fn(usize, *mut ValueNode, *mut ValueNode) -> ReduceResult>>;

impl __optional_copy_base<MemoryRegion> {
    #[inline]
    pub unsafe fn construct_with_in_place_t(this: *mut Self, p1: in_place_t, p2: *mut MemoryRegion) {
        __optional_storage_base::construct_with_in_place_t::<MemoryRegion>(
            this as *mut __optional_storage_base<MemoryRegion, OptionalDestructBaseTrue<MemoryRegion>>,
            p1,
            p2,
        );
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy> __optional_copy_base<TNode<T>> {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn with_in_place_t_and_checked_node<U: Copy>(
        p1: in_place_t,
        p2: *mut CodeAssemblerCheckedNode<U, true>,
    ) -> Self {
        Self { base: __optional_storage_base::with_in_place_t_and_checked_node(p1, p2) }
    }
}

#[cfg(feature = "v8")]
impl __optional_copy_base<Type> {
    #[inline]
    pub unsafe fn with_in_place_t_and__move<const N: usize>(p1: in_place_t, p2: *mut WordType<N>) -> Self {
        Self { base: __optional_storage_base::with_in_place_t_and__move(p1, p2) }
    }
}

impl<_Tp: Copy> New_3 for __optional_copy_base<_Tp> {
    #[inline(always)]
    unsafe fn new() -> Self { __optional_copy_base::<_Tp>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalCopyBaseFalse<_Tp, T> {
    pub base: __optional_storage_base<_Tp, T>,
    pub _of: PhantomData<_Tp>,
}

impl<_Tp: Copy> OptionalCopyBaseFalse<_Tp, __optional_destruct_base<_Tp>> {
    #[inline]
    pub unsafe fn construct_with_in_place_t_in_place_t_ref(this: *mut Self, p1: in_place_t, p2: *mut _Tp)
    where
        _Tp: Ctor<*const _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::construct_with_in_place_t_ref(
            this as *mut __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        _Tp: Dtor<(), (), (), 0, 0, 0>,
    {
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::destroy(
            this as *mut __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>,
        );
    }

    #[inline]
    pub unsafe fn with_in_place_t<T: Copy, U: Copy>(p1: in_place_t, p2: T) -> Self
    where
        _Tp: NewWithZone<T, (), false, (), (), false>,
    {
        Self { base: __optional_storage_base::with_in_place_t_and_::<_, U>(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_in_place_t_ref(p1: in_place_t, p2: *mut _Tp) -> Self
    where
        _Tp: NewWithZone<*const _Tp, (), false, (), (), false>,
    {
        Self {
            base: __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::with_in_place_t_and__ref(p1, p2),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn construct_with_in_place_t_in_place_t<T: Copy>(this: *mut Self, p1: in_place_t, p2: *mut T)
    where
        _Tp: ConstructWithGenJitOptimizeClosure<T>,
    {
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::construct_with_in_place_t_2::<T>(
            this as *mut __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn destroy_3(this: *mut Self) {
        __optional_storage_base::destroy_3(this as *mut __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        __optional_storage_base::construct(this as *mut __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>);
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, __opt: *const Self)
    where
        _Tp: NewWithZone<*const _Tp, (), false, (), (), false>,
    {
        let made = __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::new();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made as *const u8,
            core::mem::offset_of!(__optional_storage_base<_Tp, __optional_destruct_base<_Tp>>, base.__engaged)
                + size_of::<bool>(),
        );
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__construct_from_optional_copy_base_2(
            this as *mut __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>,
            __opt,
        );
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn construct_copy_optional_copy_base(this: *mut Self, __opt: *const Self)
    where
        _Tp: NewWithZone<*const _Tp, (), false, (), (), false>,
    {
        let made = __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::new();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made as *const u8,
            core::mem::offset_of!(__optional_storage_base<_Tp, __optional_destruct_base<_Tp>>, base.__engaged)
                + size_of::<bool>(),
        );

        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__construct_from_optional_copy_base_3(
            this as *mut __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>,
            __opt,
        );
    }
}

impl<_Tp: Copy, T: Copy> OptionalCopyBaseFalse<_Tp, T> {
    #[inline]
    pub unsafe fn construct_with_in_place_t<U: Copy>(this: *mut Self, p1: in_place_t, p2: *mut _Tp)
    where
        T: ConstructWithInPlaceT<_Tp, U>,
    {
        __optional_storage_base::<_Tp, T>::construct_with_in_place_t::<U>(
            this as *mut __optional_storage_base<_Tp, T>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn new() -> Self
    where
        T: New_2,
    {
        Self { base: __optional_storage_base::<_Tp, T>::new(), _of: PhantomData }
    }
}

#[cfg(feature = "v8")]
pub type OptionalCopyBaseInternalScope = OptionalCopyBaseFalse<
    InternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>,
    __optional_destruct_base<InternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseStringDictionaryEntry =
    OptionalCopyBaseFalse<DictionaryEntry<string>, __optional_destruct_base<DictionaryEntry<string>>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseI32DictionaryEntry =
    OptionalCopyBaseFalse<DictionaryEntry<vector<i32, allocator<i32>>>, OptionalDestructBaseI32Vector>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseU8DictionaryEntry =
    OptionalCopyBaseFalse<DictionaryEntry<vector<u8, allocator<u8>>>, OptionalDestructBaseU8>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseU16DictionaryEntry =
    OptionalCopyBaseFalse<DictionaryEntry<vector<u16, allocator<u16>>>, OptionalDestructBaseU16>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseFnFunction = OptionalCopyBaseFalse<
    function<*mut vector<MapValueString, allocator<MapValueString>>>,
    OptionalDestructBaseFnFunction,
>;

#[cfg(not(feature = "libv8.so"))]
pub type OptionalCopyBaseFnFunction_2 = OptionalCopyBaseFalse<
    function<*mut vector<SetI32Allocator, allocator<SetI32Allocator>>>,
    OptionalDestructBaseFnFunction_2,
>;

#[cfg(not(feature = "libv8.so"))]
pub type OptionalCopyBaseFnFunction_3 =
    OptionalCopyBaseFalse<function<*mut vector<string, allocator<string>>>, OptionalDestructBaseFnFunction_3>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseFnFunction_4 =
    OptionalCopyBaseFalse<function<*mut VectorValueVector>, __optional_destruct_base<function<*mut VectorValueVector>>>;

#[cfg(not(feature = "libv8.so"))]
pub type OptionalCopyBaseFnFunction_5 =
    OptionalCopyBaseFalse<function<*mut VectorI32Vector>, __optional_destruct_base<function<*mut VectorI32Vector>>>;

#[cfg(not(feature = "libv8.so"))]
pub type OptionalCopyBaseFnFunction_6 =
    OptionalCopyBaseFalse<function<*mut VectorU8Vector>, __optional_destruct_base<function<*mut VectorU8Vector>>>;

#[cfg(not(feature = "libv8.so"))]
pub type OptionalCopyBaseFnFunction_7 =
    OptionalCopyBaseFalse<function<*mut VectorU16Vector>, __optional_destruct_base<function<*mut VectorU16Vector>>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseFnFunction_8 = OptionalCopyBaseFalse<
    function<*mut VectorDriverActionSpec>,
    __optional_destruct_base<function<*mut VectorDriverActionSpec>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseFnFunction_9 =
    OptionalCopyBaseFalse<function<*mut VectorEdgeSpec>, __optional_destruct_base<function<*mut VectorEdgeSpec>>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseFnFunction_10 = OptionalCopyBaseFalse<
    function<*mut VectorSourceModuleSpec>,
    __optional_destruct_base<function<*mut VectorSourceModuleSpec>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseFnFunction_11 =
    OptionalCopyBaseFalse<function<*mut VectorStmtSpec>, __optional_destruct_base<function<*mut VectorStmtSpec>>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseFnFunction_12 = OptionalCopyBaseFalse<
    function<*mut VectorSyntheticModuleKind>,
    __optional_destruct_base<function<*mut VectorSyntheticModuleKind>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseFnFunction_13 =
    OptionalCopyBaseFalse<function<*mut VectorFuzzBinopOp>, __optional_destruct_base<function<*mut VectorFuzzBinopOp>>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseFnFunction_14 =
    OptionalCopyBaseFalse<function<*mut VectorFieldType>, __optional_destruct_base<function<*mut VectorFieldType>>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseFnFunction_15 = OptionalCopyBaseFalse<
    function<*mut VectorModuleVector>,
    __optional_destruct_base<function<*mut VectorModuleVector>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseFnFunction_16 = OptionalCopyBaseFalse<
    function<*mut VectorRecursionGroup>,
    __optional_destruct_base<function<*mut VectorRecursionGroup>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseFnFunction_17 =
    OptionalCopyBaseFalse<function<*mut VectorSubType>, __optional_destruct_base<function<*mut VectorSubType>>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseFnFunction_18 =
    OptionalCopyBaseFalse<function<*mut VectorValType>, __optional_destruct_base<function<*mut VectorValType>>>;

#[cfg(feature = "torque_base")]
pub type OptionalCopyBaseFnFunction_19 =
    OptionalCopyBaseFalse<function<*mut LocationReference>, __optional_destruct_base<function<*mut LocationReference>>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseFnFunction_20 = OptionalCopyBaseFalse<
    function_7<*mut TaggedHeapObject, *mut CompressedObjectSlot, *mut TaggedHeapObject>,
    __optional_destruct_base<function_7<*mut TaggedHeapObject, *mut CompressedObjectSlot, *mut TaggedHeapObject>>,
>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type OptionalCopyBaseFnFunction_21 = OptionalCopyBaseFalse<
    function<*const __policy_storage, *mut Node>,
    __optional_destruct_base<function<*const __policy_storage, *mut Node>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseCopyableAnyList = OptionalCopyBaseFalse<
    list<CopyableAny, allocator<CopyableAny>>,
    __optional_destruct_base<list<CopyableAny, allocator<CopyableAny>>>,
>;

pub type OptionalCopyBaseElementOfImplCorpusTypeList = OptionalCopyBaseFalse<
    list<ElementOfImplCorpusType, allocator<usize>>,
    __optional_destruct_base<list<ElementOfImplCorpusType, allocator<usize>>>,
>;

impl<T: Copy> OptionalCopyBaseFalse<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>> {
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self) {
        __optional_storage_base::<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>::destroy_2(
            this as *mut __optional_storage_base<
                list<T, allocator<T>>,
                __optional_destruct_base<list<T, allocator<T>>>,
            >,
        );
    }
}

pub type OptionalCopyBaseI32List =
    OptionalCopyBaseFalse<list<i32, allocator<i32>>, __optional_destruct_base<list<i32, allocator<i32>>>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseI8Tuple = OptionalCopyBaseFalse<
    list<TupleI8, allocator<TupleI8>>,
    __optional_destruct_base<list<TupleI8, allocator<TupleI8>>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseElementOfImplCorpusTypeTupleList = OptionalCopyBaseFalse<
    list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>,
    __optional_destruct_base<list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseU8ListTuple = OptionalCopyBaseFalse<
    list<TupleU8ListU8, allocator<TupleU8ListU8>>,
    __optional_destruct_base<list<TupleU8ListU8, allocator<TupleU8ListU8>>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseStringList = OptionalCopyBaseFalse<
    list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>,
    __optional_destruct_base<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseI8VariantTuple = OptionalCopyBaseFalse<
    list<TupleI8Variant, allocator<TupleI8Variant>>,
    __optional_destruct_base<list<TupleI8Variant, allocator<TupleI8Variant>>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseElementOfImplCorpusTypeTupleVariant = OptionalCopyBaseFalse<
    list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
    __optional_destruct_base<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseVariantTuple = OptionalCopyBaseFalse<
    list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>,
    __optional_destruct_base<
        list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>,
    >,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseElementOfImplCorpusTypeTupleVariant_2 = OptionalCopyBaseFalse<
    list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
    __optional_destruct_base<
        list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
    >,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseU8List = OptionalCopyBaseFalse<
    list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>,
    __optional_destruct_base<list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseTupleList = OptionalCopyBaseFalse<
    list<VariantVariant, allocator<VariantVariant>>,
    __optional_destruct_base<list<VariantVariant, allocator<VariantVariant>>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseJitPageReference = OptionalCopyBaseFalse<
    pair<JitPageReference, JitPageReference>,
    __optional_destruct_base<pair<JitPageReference, JitPageReference>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseWasmWrapperHandle =
    OptionalCopyBaseFalse<shared_ptr<WasmWrapperHandle>, __optional_destruct_base<shared_ptr<WasmWrapperHandle>>>;

impl OptionalCopyBaseFalse<string, __optional_destruct_base<string>> {
    #[inline]
    pub unsafe fn with_in_place_t_in_place_t_i8<const N: usize>(p1: in_place_t, p2: *const [i8; N]) -> Self {
        Self {
            base: __optional_storage_base::<string, __optional_destruct_base<string>>::with_in_place_t_and__i8(p1, p2),
            _of: PhantomData,
        }
    }
}

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseCopyableAnyTupleCopyableAny = OptionalCopyBaseFalse<
    tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
    OptionalDestructBaseCopyableAnyTuple,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseCopyableAnyTuple = OptionalCopyBaseFalse<
    tuple<CopyableAny, CopyableAny, CopyableAny>,
    __optional_destruct_base<tuple<CopyableAny, CopyableAny, CopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseElementOfImplCorpusTypeTuple = OptionalCopyBaseFalse<
    tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
    __optional_destruct_base<tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseElementOfImplCorpusTypeTupleCopyableAny = OptionalCopyBaseFalse<
    tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>,
    OptionalDestructBaseElementOfImplCorpusTypeTupleFalse,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseASTNode = OptionalCopyBaseFalse<
    tuple<ASTNode, CopyableAny, CopyableAny>,
    __optional_destruct_base<tuple<ASTNode, CopyableAny, CopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseCopyableAnyListTuple =
    OptionalCopyBaseFalse<TupleList<list<CopyableAny, allocator<CopyableAny>>>, OptionalDestructBaseCopyableAnyList>;

pub type OptionalCopyBaseI32Tuple =
    OptionalCopyBaseFalse<TupleListList<list<i32, allocator<i32>>>, OptionalDestructBaseI32List>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseStringTuple = OptionalCopyBaseFalse<
    TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
    OptionalDestructBaseString,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseElementOfImplCorpusTypeTupleVariant_3 = OptionalCopyBaseFalse<
    TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>,
    OptionalDestructBaseElementOfImplCorpusTypeTupleVariant,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseTupleVariant = OptionalCopyBaseFalse<
    TupleList<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>,
    OptionalDestructBaseTuple,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseVariantList =
    OptionalCopyBaseFalse<TupleList<list<VariantVariant, allocator<VariantVariant>>>, OptionalDestructBaseVariant>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseCopyableAnyTupleTuple =
    OptionalCopyBaseFalse<TupleTuple<TupleCopyableAny>, __optional_destruct_base<TupleTuple<TupleCopyableAny>>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseDuration = OptionalCopyBaseFalse<
    unique_ptr<Duration, default_delete<Duration>>,
    __optional_destruct_base<unique_ptr<Duration, default_delete<Duration>>>,
>;

impl<T: Copy>
    OptionalCopyBaseFalse<unique_ptr<T, default_delete<T>>, __optional_destruct_base<unique_ptr<T, default_delete<T>>>>
{
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        T: OperatorDelete,
    {
        __optional_storage_base::<
            unique_ptr<T, default_delete<T>>,
            __optional_destruct_base<unique_ptr<T, default_delete<T>>>,
        >::destroy_2(
            this as *mut __optional_storage_base<
                unique_ptr<T, default_delete<T>>,
                __optional_destruct_base<unique_ptr<T, default_delete<T>>>,
            >,
        );
    }
}

#[cfg(feature = "v8")]
pub type OptionalCopyBaseInstant = OptionalCopyBaseFalse<
    unique_ptr<Instant, default_delete<Instant>>,
    __optional_destruct_base<unique_ptr<Instant, default_delete<Instant>>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseParsedDate = OptionalCopyBaseFalse<
    unique_ptr<ParsedDate, default_delete<ParsedDate>>,
    __optional_destruct_base<unique_ptr<ParsedDate, default_delete<ParsedDate>>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseParsedDateTime = OptionalCopyBaseFalse<
    unique_ptr<ParsedDateTime, default_delete<ParsedDateTime>>,
    __optional_destruct_base<unique_ptr<ParsedDateTime, default_delete<ParsedDateTime>>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseParsedZonedDateTime = OptionalCopyBaseFalse<
    unique_ptr<ParsedZonedDateTime, default_delete<ParsedZonedDateTime>>,
    __optional_destruct_base<unique_ptr<ParsedZonedDateTime, default_delete<ParsedZonedDateTime>>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyBasePlainDate = OptionalCopyBaseFalse<
    unique_ptr<PlainDate, default_delete<PlainDate>>,
    __optional_destruct_base<unique_ptr<PlainDate, default_delete<PlainDate>>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyBasePlainDateTime = OptionalCopyBaseFalse<
    unique_ptr<PlainDateTime, default_delete<PlainDateTime>>,
    __optional_destruct_base<unique_ptr<PlainDateTime, default_delete<PlainDateTime>>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyBasePlainMonthDay = OptionalCopyBaseFalse<
    unique_ptr<PlainMonthDay, default_delete<PlainMonthDay>>,
    __optional_destruct_base<unique_ptr<PlainMonthDay, default_delete<PlainMonthDay>>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyBasePlainTime = OptionalCopyBaseFalse<
    unique_ptr<PlainTime, default_delete<PlainTime>>,
    __optional_destruct_base<unique_ptr<PlainTime, default_delete<PlainTime>>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyBasePlainYearMonth = OptionalCopyBaseFalse<
    unique_ptr<PlainYearMonth, default_delete<PlainYearMonth>>,
    __optional_destruct_base<unique_ptr<PlainYearMonth, default_delete<PlainYearMonth>>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseProvider = OptionalCopyBaseFalse<
    unique_ptr<Provider, default_delete<Provider>>,
    __optional_destruct_base<unique_ptr<Provider, default_delete<Provider>>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseZonedDateTime = OptionalCopyBaseFalse<
    unique_ptr<ZonedDateTime, default_delete<ZonedDateTime>>,
    __optional_destruct_base<unique_ptr<ZonedDateTime, default_delete<ZonedDateTime>>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseCopyableAnyVariant = OptionalCopyBaseFalse<
    variant<TraitsString, CopyConstructorStringTuple>,
    __optional_destruct_base<variant<TraitsString, CopyConstructorStringTuple>>,
>;

impl<T: Copy> OptionalCopyBaseFalse<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>> {
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self) {
        __optional_storage_base::<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>::destroy_2(this as *mut __optional_storage_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with_in_place_t_in_place_t_vector_ref(p1: in_place_t, p2: *mut vector<T, allocator<T>>) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    {
        Self { base: __optional_storage_base::with_in_place_t_and__vector_ref(p1, p2), _of: PhantomData }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with_in_place_t_in_place_t_vector(p1: in_place_t, p2: *const vector<T, allocator<T>>) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    {
        Self { base: __optional_storage_base::with_in_place_t_and__vector(p1, p2), _of: PhantomData }
    }
}

pub type OptionalCopyBaseF64 =
    OptionalCopyBaseFalse<vector<f64, allocator<f64>>, __optional_destruct_base<vector<f64, allocator<f64>>>>;

pub type OptionalCopyBaseF32 =
    OptionalCopyBaseFalse<vector<f32, allocator<f32>>, __optional_destruct_base<vector<f32, allocator<f32>>>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseRegexpDFAEdge = OptionalCopyBaseFalse<
    vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>,
    __optional_destruct_base<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>,
>;

pub type OptionalCopyBaseI32Vector =
    OptionalCopyBaseFalse<vector<i32, allocator<i32>>, __optional_destruct_base<vector<i32, allocator<i32>>>>;

pub type OptionalCopyBaseStringVector = OptionalCopyBaseFalse<
    vector<string, allocator<string>>,
    __optional_destruct_base<vector<string, allocator<string>>>,
>;

pub type OptionalCopyBaseU8Vector =
    OptionalCopyBaseFalse<vector<u8, allocator<u8>>, __optional_destruct_base<vector<u8, allocator<u8>>>>;

pub type OptionalCopyBaseU32 =
    OptionalCopyBaseFalse<vector<u32, allocator<u32>>, __optional_destruct_base<vector<u32, allocator<u32>>>>;

pub type OptionalCopyBaseUsize =
    OptionalCopyBaseFalse<vector<usize, allocator<usize>>, __optional_destruct_base<vector<usize, allocator<usize>>>>;

pub type OptionalCopyBaseU16Vector =
    OptionalCopyBaseFalse<vector<u16, allocator<u16>>, __optional_destruct_base<vector<u16, allocator<u16>>>>;

#[cfg(feature = "torque_base")]
pub type OptionalCopyBaseTypeConstraint = OptionalCopyBaseFalse<
    vector<TypeConstraint, allocator<TypeConstraint>>,
    __optional_destruct_base<vector<TypeConstraint, allocator<TypeConstraint>>>,
>;

#[cfg(feature = "torque_base")]
pub type OptionalCopyBaseTypeExpression = OptionalCopyBaseFalse<
    vector<*mut TypeExpression, allocator<*mut TypeExpression>>,
    __optional_destruct_base<vector<*mut TypeExpression, allocator<*mut TypeExpression>>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseNativeModule =
    OptionalCopyBaseFalse<weak_ptr<NativeModule>, __optional_destruct_base<weak_ptr<NativeModule>>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseValueNode =
    OptionalCopyBaseFalse<SmallVector<*mut ValueNode, 8>, __optional_destruct_base<SmallVector<*mut ValueNode, 8>>>;

pub type OptionalCopyBaseI8UniqueArray =
    OptionalCopyBaseFalse<UniqueArray<i8>, __optional_destruct_base<UniqueArray<i8>>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseCppGCManagedPtr =
    OptionalCopyBaseFalse<CppGCManagedPtr<NativeModule>, __optional_destruct_base<CppGCManagedPtr<NativeModule>>>;

#[cfg(feature = "testing")]
pub type OptionalCopyBaseJSFunction =
    OptionalCopyBaseFalse<DirectHandleVector<JSFunction>, __optional_destruct_base<DirectHandleVector<JSFunction>>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseU16FastJsonStringifier =
    OptionalCopyBaseFalse<FastJsonStringifier<u16>, __optional_destruct_base<FastJsonStringifier<u16>>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseBlockState =
    OptionalCopyBaseFalse<ParserBaseBlockState<Parser>, __optional_destruct_base<ParserBaseBlockState<Parser>>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseBlockState_2 =
    OptionalCopyBaseFalse<ParserBaseBlockState<PreParser>, __optional_destruct_base<ParserBaseBlockState<PreParser>>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseVMStateGC =
    OptionalCopyBaseFalse<VMState<{ StateTag::GC as u16 }>, __optional_destruct_base<VMState<{ StateTag::GC as u16 }>>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseVMStateLOGGING = OptionalCopyBaseFalse<
    VMState<{ StateTag::LOGGING as u16 }>,
    __optional_destruct_base<VMState<{ StateTag::LOGGING as u16 }>>,
>;

#[cfg(feature = "v8")]
impl OptionalCopyBaseFalse<Zone, __optional_destruct_base<Zone>> {
    #[inline]
    pub unsafe fn construct_with_in_place_t_accounting_allocator<const N: usize>(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut AccountingAllocator,
        p3: *const [i8; N],
    ) {
        __optional_storage_base::construct_with_in_place_t_accounting_allocator(
            this as *mut __optional_storage_base<Zone, __optional_destruct_base<Zone>>,
            p1,
            p2,
            p3,
        );
    }
}

#[cfg(feature = "v8")]
pub type OptionalCopyBaseBoolZoneList = OptionalCopyBaseFalse<ZoneList<bool>, OptionalDestructBaseTrue<ZoneList<bool>>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseU8ZoneList =
    OptionalCopyBaseFalse<ZoneList<Vector<u8>>, OptionalDestructBaseTrue<ZoneList<Vector<u8>>>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseU16ZoneList =
    OptionalCopyBaseFalse<ZoneList<Vector<u16>>, OptionalDestructBaseTrue<ZoneList<Vector<u16>>>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseI32ZoneMap =
    OptionalCopyBaseFalse<ZoneMapLess<i32, i32>, __optional_destruct_base<ZoneMapLess<i32, i32>>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseVariable = OptionalCopyBaseFalse<
    ZoneVector<pair<Variable, OpIndex>>,
    __optional_destruct_base<ZoneVector<pair<Variable, OpIndex>>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseU8ZoneVector = OptionalCopyBaseFalse<ZoneVector<u8>, __optional_destruct_base<ZoneVector<u8>>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseCopyAssignable =
    OptionalCopyBaseFalse<ZoneVector<CopyAssignable>, __optional_destruct_base<ZoneVector<CopyAssignable>>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseMoveAssignable =
    OptionalCopyBaseFalse<ZoneVector<MoveAssignable>, __optional_destruct_base<ZoneVector<MoveAssignable>>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseNotAssignable =
    OptionalCopyBaseFalse<ZoneVector<NotAssignable>, __optional_destruct_base<ZoneVector<NotAssignable>>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseTrivial =
    OptionalCopyBaseFalse<ZoneVector<Trivial>, __optional_destruct_base<ZoneVector<Trivial>>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseBoolZoneVector =
    OptionalCopyBaseFalse<ZoneVector<ZoneVector<bool>>, __optional_destruct_base<ZoneVector<ZoneVector<bool>>>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseAssemblerSimplifiedOptimizationReducer = OptionalCopyBaseFalse<
    CatchScopeImpl<AssemblerSimplifiedOptimizationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerSimplifiedOptimizationReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseAssemblerAssertTypesReducer = OptionalCopyBaseFalse<
    CatchScopeImpl<AssemblerAssertTypesReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerAssertTypesReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseAssemblerBlockInstrumentationReducer = OptionalCopyBaseFalse<
    CatchScopeImpl<AssemblerBlockInstrumentationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerBlockInstrumentationReducer>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseAssemblerBranchEliminationReducerMachineOptimizationReducer = OptionalCopyBaseFalse<
    CatchScopeImpl<AssemblerBranchEliminationReducerMachineOptimizationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerBranchEliminationReducerMachineOptimizationReducer>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseAssemblerBranchEliminationReducer = OptionalCopyBaseFalse<
    CatchScopeImpl<AssemblerBranchEliminationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerBranchEliminationReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseAssemblerDeadCodeEliminationReducerStackCheckLoweringReducer = OptionalCopyBaseFalse<
    CatchScopeImpl<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseAssemblerDeadCodeEliminationReducer = OptionalCopyBaseFalse<
    CatchScopeImpl<AssemblerDeadCodeEliminationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerDeadCodeEliminationReducer>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseAssemblerDuplicationOptimizationReducer = OptionalCopyBaseFalse<
    CatchScopeImpl<AssemblerDuplicationOptimizationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerDuplicationOptimizationReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseAssemblerIfElseCascadeToSwitchReducer = OptionalCopyBaseFalse<
    CatchScopeImpl<AssemblerIfElseCascadeToSwitchReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerIfElseCascadeToSwitchReducer>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseAssemblerInstructionSelectionNormalizationReducer = OptionalCopyBaseFalse<
    CatchScopeImpl<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>,
    __optional_destruct_base<CatchScopeImpl<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseAssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer = OptionalCopyBaseFalse<
    CatchScopeImpl<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseAssemblerLateEscapeAnalysisReducerValueNumberingReducer = OptionalCopyBaseFalse<
    CatchScopeImpl<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseAssemblerLateLoadEliminationReducerMachineOptimizationReducer = OptionalCopyBaseFalse<
    CatchScopeImpl<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseAssemblerLateLoadEliminationReducer = OptionalCopyBaseFalse<
    CatchScopeImpl<AssemblerLateLoadEliminationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerLateLoadEliminationReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseAssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer =
    OptionalCopyBaseFalse<
        CatchScopeImpl<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>,
        __optional_destruct_base<
            CatchScopeImpl<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>,
        >,
    >;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseAssemblerLoadStoreSimplificationReducer = OptionalCopyBaseFalse<
    CatchScopeImpl<AssemblerLoadStoreSimplificationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerLoadStoreSimplificationReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseAssemblerLoopOptimizationReducer = OptionalCopyBaseFalse<
    CatchScopeImpl<AssemblerLoopOptimizationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerLoopOptimizationReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseAssemblerLoopPeelingReducerMachineOptimizationReducer = OptionalCopyBaseFalse<
    CatchScopeImpl<AssemblerLoopPeelingReducerMachineOptimizationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerLoopPeelingReducerMachineOptimizationReducer>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseAssemblerLoopPeelingReducer = OptionalCopyBaseFalse<
    CatchScopeImpl<AssemblerLoopPeelingReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerLoopPeelingReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseAssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer = OptionalCopyBaseFalse<
    CatchScopeImpl<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseAssemblerLoopStackCheckElisionReducerLoopUnrollingReducer = OptionalCopyBaseFalse<
    CatchScopeImpl<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseAssemblerMachineLoweringReducer = OptionalCopyBaseFalse<
    CatchScopeImpl<AssemblerMachineLoweringReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerMachineLoweringReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseAssemblerMachineOptimizationReducerBranchEliminationReducer = OptionalCopyBaseFalse<
    CatchScopeImpl<AssemblerMachineOptimizationReducerBranchEliminationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerMachineOptimizationReducerBranchEliminationReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseAssemblerMachineOptimizationReducerMemoryOptimizationReducer = OptionalCopyBaseFalse<
    CatchScopeImpl<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseAssemblerMachineOptimizationReducerValueNumberingReducer = OptionalCopyBaseFalse<
    CatchScopeImpl<AssemblerMachineOptimizationReducerValueNumberingReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerMachineOptimizationReducerValueNumberingReducer>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseAssemblerMachineOptimizationReducer = OptionalCopyBaseFalse<
    CatchScopeImpl<AssemblerMachineOptimizationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerMachineOptimizationReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseAssemblerMaglevAssertTypesReducer = OptionalCopyBaseFalse<
    CatchScopeImpl<AssemblerMaglevAssertTypesReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerMaglevAssertTypesReducer>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseAssemblerSelectLoweringReducer = OptionalCopyBaseFalse<
    CatchScopeImpl<AssemblerSelectLoweringReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerSelectLoweringReducer>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseAssemblerStoreStoreEliminationReducer = OptionalCopyBaseFalse<
    CatchScopeImpl<AssemblerStoreStoreEliminationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerStoreStoreEliminationReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseAssemblerTypedOptimizationsReducer = OptionalCopyBaseFalse<
    CatchScopeImpl<AssemblerTypedOptimizationsReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerTypedOptimizationsReducer>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseAssemblerValueNumberingReducer = OptionalCopyBaseFalse<
    CatchScopeImpl<AssemblerValueNumberingReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerValueNumberingReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseAssemblerWasmInJSInliningReducer = OptionalCopyBaseFalse<
    CatchScopeImpl<AssemblerWasmInJSInliningReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerWasmInJSInliningReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseAssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer = OptionalCopyBaseFalse<
    CatchScopeImpl<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseAssemblerWasmLoadEliminationReducer = OptionalCopyBaseFalse<
    CatchScopeImpl<AssemblerWasmLoadEliminationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerWasmLoadEliminationReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseAssemblerWasmLoweringReducerMachineOptimizationReducer = OptionalCopyBaseFalse<
    CatchScopeImpl<AssemblerWasmLoweringReducerMachineOptimizationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerWasmLoweringReducerMachineOptimizationReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseAssemblerWasmLoweringReducerStringEscapeAnalysisReducer = OptionalCopyBaseFalse<
    CatchScopeImpl<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseAssemblerWasmRevecReducer = OptionalCopyBaseFalse<
    CatchScopeImpl<AssemblerWasmRevecReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerWasmRevecReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseAssemblerWasmShuffleReducer = OptionalCopyBaseFalse<
    CatchScopeImpl<AssemblerWasmShuffleReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerWasmShuffleReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseAssembler = OptionalCopyBaseFalse<
    CatchScopeImpl<AssemblerGraphVisitor>,
    __optional_destruct_base<CatchScopeImpl<AssemblerGraphVisitor>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseAssemblerGraphVisitor = OptionalCopyBaseFalse<
    CatchScopeImpl<AssemblerGraphVisitor_2>,
    __optional_destruct_base<CatchScopeImpl<AssemblerGraphVisitor_2>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseAssemblerDataViewLoweringReducer = OptionalCopyBaseFalse<
    CatchScopeImpl<AssemblerDataViewLoweringReducerVariableReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerDataViewLoweringReducerVariableReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseOperationStateLiveness = OptionalCopyBaseFalse<
    FixedOpIndexSidetable<OperationStateLiveness>,
    __optional_destruct_base<FixedOpIndexSidetable<OperationStateLiveness>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyBasePendingSplice = OptionalCopyBaseFalse<
    PendingSplice<MaglevGraphBuilder>,
    __optional_destruct_base<PendingSplice<MaglevGraphBuilder>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyBasePendingSplice_2 = OptionalCopyBaseFalse<
    PendingSplice<MaglevGraphOptimizer>,
    __optional_destruct_base<PendingSplice<MaglevGraphOptimizer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyBasePendingSplice_3 = OptionalCopyBaseFalse<
    PendingSplice<MaglevPhiRepresentationSelector>,
    __optional_destruct_base<PendingSplice<MaglevPhiRepresentationSelector>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyBasePendingSplice_4 = OptionalCopyBaseFalse<
    PendingSplice<MaglevRangeVerificationProcessor>,
    __optional_destruct_base<PendingSplice<MaglevRangeVerificationProcessor>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyBasePendingSplice_5 = OptionalCopyBaseFalse<
    PendingSplice<RecomputeKnownNodeAspectsProcessor>,
    __optional_destruct_base<PendingSplice<RecomputeKnownNodeAspectsProcessor>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyBasePendingSplice_6 = OptionalCopyBaseFalse<
    PendingSplice<TruncationProcessor>,
    __optional_destruct_base<PendingSplice<TruncationProcessor>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseSubgraphBaseLabel = OptionalCopyBaseFalse<
    SubgraphBaseLabel<MaglevSubGraphBuilder, MaglevGraphBuilder>,
    __optional_destruct_base<SubgraphBaseLabel<MaglevSubGraphBuilder, MaglevGraphBuilder>>,
>;

#[cfg(feature = "torque_base")]
pub type OptionalCopyBaseLocalLabel =
    OptionalCopyBaseFalse<Binding<LocalLabel>, __optional_destruct_base<Binding<LocalLabel>>>;

#[cfg(feature = "torque_base")]
pub type OptionalCopyBaseGenericType =
    OptionalCopyBaseFalse<SpecializationKey<GenericType>, __optional_destruct_base<SpecializationKey<GenericType>>>;

#[cfg(feature = "torque_base")]
pub type OptionalCopyBaseType =
    OptionalCopyBaseFalse<Stack<*const types::Type>, __optional_destruct_base<Stack<*const types::Type>>>;

#[cfg(feature = "torque_base")]
pub type OptionalCopyBaseStringStack = OptionalCopyBaseFalse<Stack<string>, __optional_destruct_base<Stack<string>>>;

#[cfg(feature = "torque_base")]
pub type OptionalCopyBaseDefinitionLocation =
    OptionalCopyBaseFalse<Stack<DefinitionLocation>, __optional_destruct_base<Stack<DefinitionLocation>>>;

impl rt::Destroy for OptionalCopyBaseFalse<string, __optional_destruct_base<string>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyBaseFalse<string, __optional_destruct_base<string>>) {
        OptionalCopyBaseFalse::destroy(this)
    }
}

impl<_Tp: Copy, T: Copy> New_3 for OptionalCopyBaseFalse<_Tp, T>
where
    T: New_2,
{
    #[inline(always)]
    unsafe fn new() -> Self { OptionalCopyBaseFalse::<_Tp, T>::new() }
}

pub trait New_3: Sized {
    unsafe fn new() -> Self;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalMoveBaseTrue<_Tp, T> {
    pub base: T,
    pub _of: PhantomData<_Tp>,
}

impl<_Tp: Copy> OptionalMoveBaseTrue<_Tp, __optional_copy_base<_Tp>> {
    #[inline]
    pub unsafe fn with_in_place_t_and_<T: Copy>(p1: in_place_t, p2: _Tp) -> Self {
        Self { base: __optional_copy_base::with_in_place_t_and_::<T>(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        __optional_copy_base::assign_move(
            this as *mut __optional_copy_base<_Tp>,
            other as *mut __optional_copy_base<_Tp>,
        );
        this
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        __optional_copy_base::construct(this as *mut __optional_copy_base<_Tp>);
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        __optional_copy_base::assign(this as *mut __optional_copy_base<_Tp>, other as *const __optional_copy_base<_Tp>);
        this
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__3(p1: in_place_t, p2: *const _Tp) -> Self {
        Self { base: __optional_copy_base::with_in_place_t_and__5(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__2(p1: in_place_t, p2: *mut _Tp) -> Self {
        Self { base: __optional_copy_base::with_in_place_t_and__2(p1, p2), _of: PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn with_in_place_t_and__5<T: Copy>(p1: in_place_t, p2: T) -> Self
    where
        _Tp: js_objects::New<T>,
    {
        Self { base: __optional_copy_base::<_Tp>::with_in_place_t_and__4::<T>(p1, p2), _of: PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn with_in_place_t_and__4<T: Copy, U: Copy>(p1: in_place_t, p2: T) -> Self
    where
        _Tp: api::New<T, U>,
    {
        Self { base: __optional_copy_base::<_Tp>::with_in_place_t_and__3::<T, U>(p1, p2), _of: PhantomData }
    }
}

impl OptionalMoveBaseTrue<i32, __optional_copy_base<i32>> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: __optional_copy_base::<i32>::new_2(), _of: PhantomData } }
}

impl<_Tp: Copy, T: Copy> OptionalMoveBaseTrue<_Tp, T> {
    #[inline]
    pub unsafe fn new() -> Self
    where
        T: New_3,
    {
        Self { base: <T as New_3>::new(), _of: PhantomData }
    }
}

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseIRObject = OptionalMoveBaseTrue<Span<IRObject>, __optional_copy_base<Span<IRObject>>>;

impl OptionalMoveBaseTrue<i8, __optional_copy_base<i8>> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: __optional_copy_base::<i8>::new_2(), _of: PhantomData } }
}

impl<T: Copy> OptionalMoveBaseTrue<*const T, __optional_copy_base<*const T>> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: __optional_copy_base::<*const T>::new_2(), _of: PhantomData } }
}

impl<T: Copy> OptionalMoveBaseTrue<*mut T, __optional_copy_base<*mut T>> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: __optional_copy_base::<*mut T>::new_2(), _of: PhantomData } }

    #[inline]
    pub unsafe fn with_in_place_t_and__ptr<U: Copy>(p1: in_place_t, p2: *mut U) -> Self {
        Self { base: __optional_copy_base::with_in_place_t_and__ptr(p1, p2), _of: PhantomData }
    }
}

impl OptionalMoveBaseTrue<usize, __optional_copy_base<usize>> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: __optional_copy_base::<usize>::new_2(), _of: PhantomData } }

    #[inline]
    pub unsafe fn with_in_place_t_and__6(p1: in_place_t, p2: i32) -> Self {
        Self { base: __optional_copy_base::with_in_place_t_and__6(p1, p2), _of: PhantomData }
    }
}

#[cfg(feature = "v8")]
pub type OptionalMoveBaseI32Allocator =
    OptionalMoveBaseTrue<allocator<pair<i32, GapMoveTargets<Register>>>, OptionalCopyBaseI32Allocator>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseI32Allocator_2 = OptionalMoveBaseTrue<
    allocator<pair<i32, GapMoveTargetsRegister>>,
    __optional_copy_base<allocator<pair<i32, GapMoveTargetsRegister>>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseI32Allocator_3 =
    OptionalMoveBaseTrue<allocator<pair<i32, GapMoveTargets<XMMRegister>>>, OptionalCopyBaseI32Allocator_2>;

pub type OptionalMoveBaseI32Array = OptionalMoveBaseTrue<array<i32, 4>, __optional_copy_base<array<i32, 4>>>;

pub type OptionalMoveBaseU8Array = OptionalMoveBaseTrue<array<u8, 16>, __optional_copy_base<array<u8, 16>>>;

pub type OptionalMoveBaseUnitValue = OptionalMoveBaseTrue<optional<u32>, __optional_copy_base<optional<u32>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseUnit = OptionalMoveBaseTrue<optional<Unit>, __optional_copy_base<optional<Unit>>>;

pub type OptionalMoveBaseUsizeOptional = OptionalMoveBaseTrue<optional<usize>, __optional_copy_base<optional<usize>>>;

pub type OptionalMoveBaseI32Pair = OptionalMoveBaseTrue<pair<i32, i32>, __optional_copy_base<pair<i32, i32>>>;

pub type OptionalMoveBaseU32Pair = OptionalMoveBaseTrue<pair<u32, u32>, __optional_copy_base<pair<u32, u32>>>;

pub type OptionalMoveBaseUsizePair = OptionalMoveBaseTrue<pair<usize, usize>, __optional_copy_base<pair<usize, usize>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseMaybeObjectHandle = OptionalMoveBaseTrue<
    pair<MaybeObjectHandle, MaybeObjectHandle>,
    __optional_copy_base<pair<MaybeObjectHandle, MaybeObjectHandle>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseSegmentedTableSegment = OptionalMoveBaseTrue<
    pair<SegmentedTableSegment<ExternalPointerTableEntry, 536870912>, CompactionResult>,
    OptionalCopyBaseSegmentedTableSegment,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseContextRef =
    OptionalMoveBaseTrue<pair<ContextRef, usize>, __optional_copy_base<pair<ContextRef, usize>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseNodeU32 =
    OptionalMoveBaseTrue<pair<*mut Node, u32>, __optional_copy_base<pair<*mut Node, u32>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseNodeUsize =
    OptionalMoveBaseTrue<pair<*mut Node, usize>, __optional_copy_base<pair<*mut Node, usize>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseUseInterval =
    OptionalMoveBaseTrue<pair<UseInterval, UseInterval>, __optional_copy_base<pair<UseInterval, UseInterval>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseModuleTypeIndex =
    OptionalMoveBaseTrue<pair<ModuleTypeIndex, u32>, __optional_copy_base<pair<ModuleTypeIndex, u32>>>;

impl OptionalMoveBaseTrue<string_view, __optional_copy_base<string_view>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__i8<const N: usize>(p1: in_place_t, p2: *const [i8; N]) -> Self {
        Self { base: __optional_copy_base::with_in_place_t_and__i8(p1, p2), _of: PhantomData }
    }
}

pub type OptionalMoveBaseElementOfImplCorpusTypeTupleElementOfImplCorpusType = OptionalMoveBaseTrue<
    tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
    OptionalCopyBaseElementOfImplCorpusTypeTupleU8,
>;

pub type OptionalMoveBaseElementOfImplCorpusTypeTupleU8U8 = OptionalMoveBaseTrue<
    tuple_13<ElementOfImplCorpusType, u8, bool>,
    __optional_copy_base<tuple_13<ElementOfImplCorpusType, u8, bool>>,
>;

pub type OptionalMoveBaseElementOfImplCorpusTypeTupleU8 = OptionalMoveBaseTrue<
    tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
    __optional_copy_base<tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>,
>;

pub type OptionalMoveBaseI32TupleTuple =
    OptionalMoveBaseTrue<tuple<i32, i32, tuple_1_3>, __optional_copy_base<tuple<i32, i32, tuple_1_3>>>;

pub type OptionalMoveBaseI32TupleArray =
    OptionalMoveBaseTrue<TupleArray<array<i32, 4>>, __optional_copy_base<TupleArray<array<i32, 4>>>>;

pub type OptionalMoveBaseElementOfImplCorpusTypeTuple =
    OptionalMoveBaseTrue<TupleTuple<tuple_1_4>, __optional_copy_base<TupleTuple<tuple_1_4>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseMapV = OptionalMoveBaseTrue<TupleV<V<Map>>, __optional_copy_base<TupleV<V<Map>>>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseWord32Tuple = OptionalMoveBaseTrue<TupleV<V<Word32>>, __optional_copy_base<TupleV<V<Word32>>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseWord64 = OptionalMoveBaseTrue<TupleV<V<Word64>>, __optional_copy_base<TupleV<V<Word64>>>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseI8Variant =
    OptionalMoveBaseTrue<variant_2<__traits<i8, ElementOfImplCorpusType>, UnionI8>, OptionalCopyBaseI8Variant>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType = OptionalMoveBaseTrue<
    variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
    __optional_copy_base<variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseElementOfImplCorpusTypeVariantI32 = OptionalMoveBaseTrue<
    variant_2<__traits<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
    OptionalCopyBaseElementOfImplCorpusTypeVariantI32,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseElementOfImplCorpusTypeVariantU32 = OptionalMoveBaseTrue<
    variant_2<__traits<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
    OptionalCopyBaseElementOfImplCorpusTypeVariantU32,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseElementOfImplCorpusTypeVariant = OptionalMoveBaseTrue<
    variant_3<8, CopyAssignmentElementOfImplCorpusType>,
    __optional_copy_base<variant_3<8, CopyAssignmentElementOfImplCorpusType>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseElementOfImplCorpusTypeVariantVariant = OptionalMoveBaseTrue<
    variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
    __optional_copy_base<variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseFlag = OptionalMoveBaseTrue<variant_2<__traits<Flag, Flag>, UnionFlag>, OptionalCopyBaseFlag>;

impl OptionalMoveBaseTrue<u32, __optional_copy_base<u32>> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: __optional_copy_base::<u32>::new_2(), _of: PhantomData } }
}

impl OptionalMoveBaseTrue<u8, __optional_copy_base<u8>> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: __optional_copy_base::<u8>::new_2(), _of: PhantomData } }
}

impl OptionalMoveBaseTrue<u16, __optional_copy_base<u16>> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: __optional_copy_base::<u16>::new_2(), _of: PhantomData } }
}

#[cfg(feature = "v8")]
pub type OptionalMoveBaseJSRegExpFlag =
    OptionalMoveBaseTrue<Flags<JSRegExpFlag, u32>, __optional_copy_base<Flags<JSRegExpFlag, u32>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseFnFunctionRef = OptionalMoveBaseTrue<
    FunctionRef<unsafe fn(usize, *mut ValueNode) -> ReduceResult>,
    __optional_copy_base<FunctionRef<unsafe fn(usize, *mut ValueNode) -> ReduceResult>>,
>;

#[cfg(feature = "v8")]
impl<T: Copy> OptionalMoveBaseTrue<FunctionRef<T>, __optional_copy_base<FunctionRef<T>>> {
    #[inline]
    pub unsafe fn with_in_place_t_and_try_reduce_array_map_closure<U: Copy>(p1: in_place_t, p2: *mut U) -> Self
    where
        function_ref::FunctionRef<T>: function_ref::New<*const U, *const U>,
    {
        Self {
            base: __optional_copy_base::<FunctionRef<T>>::with_in_place_t_and_try_reduce_array_map_closure::<U>(p1, p2),
            _of: PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
pub type OptionalMoveBaseFnFunctionRef_2 = OptionalMoveBaseTrue<
    FunctionRef<unsafe fn(usize, *mut ValueNode, *mut ValueNode) -> ReduceResult>,
    OptionalCopyBaseFnFunctionRef,
>;

impl OptionalMoveBaseTrue<MemoryRegion, __optional_copy_base<MemoryRegion>> {
    #[inline]
    pub unsafe fn construct_with_in_place_t(this: *mut Self, p1: in_place_t, p2: *mut MemoryRegion) {
        __optional_copy_base::<MemoryRegion>::construct_with_in_place_t(
            this as *mut __optional_copy_base<MemoryRegion>,
            p1,
            p2,
        );
    }
}

#[cfg(feature = "v8")]
pub type OptionalMoveBaseUsizeVector = OptionalMoveBaseTrue<Vector<usize>, __optional_copy_base<Vector<usize>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseInternalizedString =
    OptionalMoveBaseTrue<DirectHandle<InternalizedString>, __optional_copy_base<DirectHandle<InternalizedString>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseMapDirectHandle =
    OptionalMoveBaseTrue<DirectHandle<Map>, __optional_copy_base<DirectHandle<Map>>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseMapHandle = OptionalMoveBaseTrue<Handle<Map>, __optional_copy_base<Handle<Map>>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseObjectHandle = OptionalMoveBaseTrue<Handle<Object>, __optional_copy_base<Handle<Object>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseStringHandle = OptionalMoveBaseTrue<Handle<String>, __optional_copy_base<Handle<String>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseWriteBarrierPromise = OptionalMoveBaseTrue<
    WriteBarrierPromise,
    OptionalCopyBaseFalse<WriteBarrierPromise, OptionalDestructBaseTrue<WriteBarrierPromise>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseJSArrayMaybeDirectHandle =
    OptionalMoveBaseTrue<MaybeDirectHandle<JSArray>, __optional_copy_base<MaybeDirectHandle<JSArray>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseStringMaybeDirectHandle =
    OptionalMoveBaseTrue<MaybeDirectHandle<String>, __optional_copy_base<MaybeDirectHandle<String>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseI32RecyclingZoneAllocator =
    OptionalMoveBaseTrue<RecyclingZoneAllocator<i32>, __optional_copy_base<RecyclingZoneAllocator<i32>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseUsizeRecyclingZoneAllocator =
    OptionalMoveBaseTrue<RecyclingZoneAllocator<usize>, __optional_copy_base<RecyclingZoneAllocator<usize>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseFreelistHead = OptionalMoveBaseTrue<
    FreelistHead<CppHeapPointerTableEntry, 536870912>,
    __optional_copy_base<FreelistHead<CppHeapPointerTableEntry, 536870912>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseFreelistHead_2 = OptionalMoveBaseTrue<
    FreelistHead<ExternalPointerTableEntry, 536870912>,
    __optional_copy_base<FreelistHead<ExternalPointerTableEntry, 536870912>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseFreelistHead_3 = OptionalMoveBaseTrue<
    FreelistHead<JSDispatchEntry, 536870912>,
    __optional_copy_base<FreelistHead<JSDispatchEntry, 536870912>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseFreelistHead_4 = OptionalMoveBaseTrue<
    FreelistHead<TrustedPointerTableEntry, 67108864>,
    __optional_copy_base<FreelistHead<TrustedPointerTableEntry, 67108864>>,
>;

#[cfg(feature = "builtins")]
pub type OptionalMoveBaseAllocationSite =
    OptionalMoveBaseTrue<TNode<AllocationSite>, __optional_copy_base<TNode<AllocationSite>>>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy> OptionalMoveBaseTrue<TNode<T>, __optional_copy_base<TNode<T>>> {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn with_in_place_t_and_checked_node<U: Copy>(
        p1: in_place_t,
        p2: *mut CodeAssemblerCheckedNode<U, true>,
    ) -> Self {
        Self { base: __optional_copy_base::with_in_place_t_and_checked_node(p1, p2), _of: PhantomData }
    }
}

#[cfg(feature = "builtins")]
pub type OptionalMoveBaseBoolT = OptionalMoveBaseTrue<TNode<BoolT>, __optional_copy_base<TNode<BoolT>>>;

#[cfg(feature = "builtins")]
pub type OptionalMoveBaseFixedArrayTNode =
    OptionalMoveBaseTrue<TNode<FixedArray>, __optional_copy_base<TNode<FixedArray>>>;

#[cfg(feature = "builtins")]
pub type OptionalMoveBaseFloat64T = OptionalMoveBaseTrue<TNode<Float64T>, __optional_copy_base<TNode<Float64T>>>;

#[cfg(feature = "builtins")]
pub type OptionalMoveBaseHeapObjectTNode =
    OptionalMoveBaseTrue<TNode<HeapObject>, __optional_copy_base<TNode<HeapObject>>>;

#[cfg(feature = "builtins")]
pub type OptionalMoveBaseInt32T = OptionalMoveBaseTrue<TNode<Int32T>, __optional_copy_base<TNode<Int32T>>>;

#[cfg(feature = "builtins")]
pub type OptionalMoveBaseIntPtrT = OptionalMoveBaseTrue<TNode<IntPtrT>, __optional_copy_base<TNode<IntPtrT>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseJSArrayTNode = OptionalMoveBaseTrue<TNode<JSArray>, __optional_copy_base<TNode<JSArray>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseJSDispatchHandleT =
    OptionalMoveBaseTrue<TNode<JSDispatchHandleT>, __optional_copy_base<TNode<JSDispatchHandleT>>>;

#[cfg(feature = "builtins")]
pub type OptionalMoveBaseJSReceiver = OptionalMoveBaseTrue<TNode<JSReceiver>, __optional_copy_base<TNode<JSReceiver>>>;

#[cfg(feature = "builtins")]
pub type OptionalMoveBaseMapTNode = OptionalMoveBaseTrue<TNode<Map>, __optional_copy_base<TNode<Map>>>;

#[cfg(feature = "builtins")]
pub type OptionalMoveBaseNativeContextTNode =
    OptionalMoveBaseTrue<TNode<NativeContext>, __optional_copy_base<TNode<NativeContext>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseObjectTNode = OptionalMoveBaseTrue<TNode<Object>, __optional_copy_base<TNode<Object>>>;

#[cfg(feature = "builtins")]
pub type OptionalMoveBaseSmi = OptionalMoveBaseTrue<TNode<Smi>, __optional_copy_base<TNode<Smi>>>;

#[cfg(feature = "builtins")]
pub type OptionalMoveBaseUint32T = OptionalMoveBaseTrue<TNode<Uint32T>, __optional_copy_base<TNode<Uint32T>>>;

#[cfg(feature = "builtins")]
pub type OptionalMoveBaseUintPtrT = OptionalMoveBaseTrue<TNode<UintPtrT>, __optional_copy_base<TNode<UintPtrT>>>;

#[cfg(feature = "builtins")]
pub type OptionalMoveBaseJSAny = OptionalMoveBaseTrue<TNode<JSAny>, __optional_copy_base<TNode<JSAny>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseCode = OptionalMoveBaseTrue<Tagged<Code>, __optional_copy_base<Tagged<Code>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseConsStringTagged =
    OptionalMoveBaseTrue<Tagged<ConsString>, __optional_copy_base<Tagged<ConsString>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseDebugInfo = OptionalMoveBaseTrue<Tagged<DebugInfo>, __optional_copy_base<Tagged<DebugInfo>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseGcSafeCode =
    OptionalMoveBaseTrue<Tagged<GcSafeCode>, __optional_copy_base<Tagged<GcSafeCode>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseInstructionStream =
    OptionalMoveBaseTrue<Tagged<InstructionStream>, __optional_copy_base<Tagged<InstructionStream>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseJSFunctionTagged =
    OptionalMoveBaseTrue<Tagged<JSFunction>, __optional_copy_base<Tagged<JSFunction>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseMapTagged = OptionalMoveBaseTrue<Tagged<Map>, __optional_copy_base<Tagged<Map>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseName = OptionalMoveBaseTrue<Tagged<Name>, __optional_copy_base<Tagged<Name>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseNativeContextTagged =
    OptionalMoveBaseTrue<Tagged<NativeContext>, __optional_copy_base<Tagged<NativeContext>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBasePropertyCell =
    OptionalMoveBaseTrue<Tagged<PropertyCell>, __optional_copy_base<Tagged<PropertyCell>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseScript = OptionalMoveBaseTrue<Tagged<Script>, __optional_copy_base<Tagged<Script>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseMapRef =
    OptionalMoveBaseTrue<ZoneCompactSet<MapRef>, __optional_copy_base<ZoneCompactSet<MapRef>>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseKnownCondition = OptionalMoveBaseTrue<
    KnownCondition<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>>,
    __optional_copy_base<
        KnownCondition<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>>,
    >,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseKnownCondition_2 = OptionalMoveBaseTrue<
    KnownCondition<
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
        >,
    >,
    __optional_copy_base<
        KnownCondition<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            >,
        >,
    >,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseKnownCondition_3 = OptionalMoveBaseTrue<
    KnownCondition<
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
        >,
    >,
    __optional_copy_base<
        KnownCondition<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
            >,
        >,
    >,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseKnownCondition_4 = OptionalMoveBaseTrue<
    KnownCondition<LateLoadEliminationReducer<WasmCodeCoverageReducer>>,
    __optional_copy_base<KnownCondition<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseKnownCondition_5 = OptionalMoveBaseTrue<
    KnownCondition<
        MachineOptimizationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
        >,
    >,
    __optional_copy_base<
        KnownCondition<
            MachineOptimizationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
            >,
        >,
    >,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseSnapshotTableSnapshot = OptionalMoveBaseTrue<
    SnapshotTableSnapshot<OpIndex, VariableData>,
    __optional_copy_base<SnapshotTableSnapshot<OpIndex, VariableData>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseSnapshotTableSnapshot_2 = OptionalMoveBaseTrue<
    SnapshotTableSnapshot<StoreObservability, MaybeRedundantStoresKeyData>,
    __optional_copy_base<SnapshotTableSnapshot<StoreObservability, MaybeRedundantStoresKeyData>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseSnapshotTableSnapshot_3 =
    OptionalMoveBaseTrue<SnapshotTableSnapshot<Type>, __optional_copy_base<SnapshotTableSnapshot<Type>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseBoolSnapshotTableKey =
    OptionalMoveBaseTrue<SnapshotTableKey<bool, NoKeyData>, __optional_copy_base<SnapshotTableKey<bool, NoKeyData>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseTypeSnapshotTableKey =
    OptionalMoveBaseTrue<SnapshotTableKey<Type, NoKeyData>, __optional_copy_base<SnapshotTableKey<Type, NoKeyData>>>;

#[cfg(feature = "v8")]
impl OptionalMoveBaseTrue<Type, __optional_copy_base<Type>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__move<const N: usize>(p1: in_place_t, p2: *mut WordType<N>) -> Self {
        Self { base: __optional_copy_base::with_in_place_t_and__move(p1, p2), _of: PhantomData }
    }
}

#[cfg(feature = "v8")]
pub type OptionalMoveBaseConsStringV = OptionalMoveBaseTrue<V<ConsString>, __optional_copy_base<V<ConsString>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseFreshlyAllocatedBigInt =
    OptionalMoveBaseTrue<V<FreshlyAllocatedBigInt>, __optional_copy_base<V<FreshlyAllocatedBigInt>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseHeapNumber = OptionalMoveBaseTrue<V<HeapNumber>, __optional_copy_base<V<HeapNumber>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseHeapObjectV = OptionalMoveBaseTrue<V<HeapObject>, __optional_copy_base<V<HeapObject>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBasePropertyArray = OptionalMoveBaseTrue<V<PropertyArray>, __optional_copy_base<V<PropertyArray>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseSeqOneByteString =
    OptionalMoveBaseTrue<V<SeqOneByteString>, __optional_copy_base<V<SeqOneByteString>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseSeqTwoByteString =
    OptionalMoveBaseTrue<V<SeqTwoByteString>, __optional_copy_base<V<SeqTwoByteString>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseFixedArrayUnion = OptionalMoveBaseTrue<
    V<Union<FixedArray, FixedDoubleArray>>,
    __optional_copy_base<V<Union<FixedArray, FixedDoubleArray>>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseWasmArray = OptionalMoveBaseTrue<V<WasmArray>, __optional_copy_base<V<WasmArray>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseWasmContinuationObject =
    OptionalMoveBaseTrue<V<WasmContinuationObject>, __optional_copy_base<V<WasmContinuationObject>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseWasmStruct = OptionalMoveBaseTrue<V<WasmStruct>, __optional_copy_base<V<WasmStruct>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseWord = OptionalMoveBaseTrue<V<Word>, __optional_copy_base<V<Word>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseWord32 = OptionalMoveBaseTrue<V<Word32>, __optional_copy_base<V<Word32>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseValueNodeTuple =
    OptionalMoveBaseTrue<IgnoreListCursor<TupleValueNode>, __optional_copy_base<IgnoreListCursor<TupleValueNode>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseMaglevGraphBuilder =
    OptionalMoveBaseTrue<MapInference<MaglevGraphBuilder>, __optional_copy_base<MapInference<MaglevGraphBuilder>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseSubgraphBaseVariable = OptionalMoveBaseTrue<
    SubgraphBaseVariable<MaglevSubGraphBuilder, MaglevGraphBuilder>,
    __optional_copy_base<SubgraphBaseVariable<MaglevSubGraphBuilder, MaglevGraphBuilder>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseInterpreterThread =
    OptionalMoveBaseTrue<InterpreterThread<u8>, __optional_copy_base<InterpreterThread<u8>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseLookaroundInfo =
    OptionalMoveBaseTrue<LookaroundInfo<u8>, __optional_copy_base<LookaroundInfo<u8>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseInterpreterThread_2 =
    OptionalMoveBaseTrue<InterpreterThread<u16>, __optional_copy_base<InterpreterThread<u16>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseLookaroundInfo_2 =
    OptionalMoveBaseTrue<LookaroundInfo<u16>, __optional_copy_base<LookaroundInfo<u16>>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseLocalLabelPtr =
    OptionalMoveBaseTrue<*mut Binding<LocalLabel>, __optional_copy_base<*mut Binding<LocalLabel>>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseLocalValue =
    OptionalMoveBaseTrue<*mut Binding<LocalValue>, __optional_copy_base<*mut Binding<LocalValue>>>;

impl<_Tp: Copy, T: Copy> NewWithInPlaceT<_Tp, T> for OptionalMoveBaseTrue<_Tp, __optional_copy_base<_Tp>> {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, p2: _Tp) -> Self {
        OptionalMoveBaseTrue::<_Tp, __optional_copy_base<_Tp>>::with_in_place_t_and_::<T>(p1, p2)
    }
}

impl<_Tp: Copy, T: Copy> New for OptionalMoveBaseTrue<_Tp, T>
where
    T: New_3,
{
    #[inline(always)]
    unsafe fn new() -> Self { OptionalMoveBaseTrue::<_Tp, T>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base<_Tp, T> {
    pub base: OptionalCopyBaseFalse<_Tp, T>,
    pub _of: PhantomData<_Tp>,
}

impl<_Tp: Copy> __optional_move_base<_Tp, __optional_destruct_base<_Tp>> {
    #[inline]
    pub unsafe fn construct_with_in_place_t_in_place_t_ref(this: *mut Self, p1: in_place_t, p2: *mut _Tp)
    where
        _Tp: Ctor<*const _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        OptionalCopyBaseFalse::<_Tp, __optional_destruct_base<_Tp>>::construct_with_in_place_t_in_place_t_ref(
            this as *mut OptionalCopyBaseFalse<_Tp, __optional_destruct_base<_Tp>>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        _Tp: Dtor<(), (), (), 0, 0, 0>,
    {
        OptionalCopyBaseFalse::<_Tp, __optional_destruct_base<_Tp>>::destroy(
            this as *mut OptionalCopyBaseFalse<_Tp, __optional_destruct_base<_Tp>>,
        );
    }

    #[inline]
    pub unsafe fn with_in_place_t<T: Copy, U: Copy>(p1: in_place_t, p2: T) -> Self
    where
        _Tp: NewWithZone<T, (), false, (), (), false>,
    {
        Self {
            base: OptionalCopyBaseFalse::<_Tp, __optional_destruct_base<_Tp>>::with_in_place_t::<T, U>(p1, p2),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_in_place_t_ref(p1: in_place_t, p2: *mut _Tp) -> Self
    where
        _Tp: NewWithZone<*const _Tp, (), false, (), (), false>,
    {
        Self {
            base: OptionalCopyBaseFalse::<_Tp, __optional_destruct_base<_Tp>>::with_in_place_t_in_place_t_ref(p1, p2),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn construct_with_in_place_t_in_place_t<T: Copy>(this: *mut Self, p1: in_place_t, p2: *mut T)
    where
        _Tp: ConstructWithGenJitOptimizeClosure<T>,
    {
        OptionalCopyBaseFalse::<_Tp, __optional_destruct_base<_Tp>>::construct_with_in_place_t_in_place_t::<T>(
            this as *mut OptionalCopyBaseFalse<_Tp, __optional_destruct_base<_Tp>>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn destroy_3(this: *mut Self) {
        OptionalCopyBaseFalse::destroy_3(this as *mut OptionalCopyBaseFalse<_Tp, __optional_destruct_base<_Tp>>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        OptionalCopyBaseFalse::construct(this as *mut OptionalCopyBaseFalse<_Tp, __optional_destruct_base<_Tp>>);
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self)
    where
        _Tp: NewWithZone<*const _Tp, (), false, (), (), false>,
    {
        OptionalCopyBaseFalse::<_Tp, __optional_destruct_base<_Tp>>::construct_copy(
            this as *mut OptionalCopyBaseFalse<_Tp, __optional_destruct_base<_Tp>>,
            other as *const OptionalCopyBaseFalse<_Tp, __optional_destruct_base<_Tp>>,
        );
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn construct_copy_optional_move_base(this: *mut Self, other: *const Self)
    where
        _Tp: NewWithZone<*const _Tp, (), false, (), (), false>,
    {
        OptionalCopyBaseFalse::<_Tp, __optional_destruct_base<_Tp>>::construct_copy_optional_copy_base(
            this as *mut OptionalCopyBaseFalse<_Tp, __optional_destruct_base<_Tp>>,
            other as *const OptionalCopyBaseFalse<_Tp, __optional_destruct_base<_Tp>>,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, __opt: *mut Self)
    where
        _Tp: NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        let made = OptionalCopyBaseFalse::<_Tp, __optional_destruct_base<_Tp>>::new();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made as *const u8,
            core::mem::offset_of!(OptionalCopyBaseFalse<_Tp, __optional_destruct_base<_Tp>>, base.base.__engaged)
                + size_of::<bool>(),
        );
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__construct_from_optional_move_base_2(
            &raw mut (*this).base.base,
            __opt,
        );
    }

    #[inline]
    pub unsafe fn construct_move_optional_move_base_move_2(this: *mut Self, __opt: *mut Self)
    where
        _Tp: Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        let made = OptionalCopyBaseFalse::<_Tp, __optional_destruct_base<_Tp>>::new();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made as *const u8,
            core::mem::offset_of!(OptionalCopyBaseFalse<_Tp, __optional_destruct_base<_Tp>>, base.base.__engaged)
                + size_of::<bool>(),
        );
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__construct_from_optional_move_base_3(
            &raw mut (*this).base.base,
            __opt,
        );
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn construct_move_optional_move_base_move(this: *mut Self, __opt: *mut Self)
    where
        _Tp: NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        let made = OptionalCopyBaseFalse::<_Tp, __optional_destruct_base<_Tp>>::new();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made as *const u8,
            core::mem::offset_of!(OptionalCopyBaseFalse<_Tp, __optional_destruct_base<_Tp>>, base.base.__engaged)
                + size_of::<bool>(),
        );
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__construct_from(
            &raw mut (*this).base.base,
            __opt,
        );
    }
}

impl<_Tp: Copy, T: Copy> __optional_move_base<_Tp, T> {
    #[inline]
    pub unsafe fn construct_with_in_place_t<U: Copy>(this: *mut Self, p1: in_place_t, p2: *mut _Tp)
    where
        T: ConstructWithInPlaceT<_Tp, U>,
    {
        OptionalCopyBaseFalse::<_Tp, T>::construct_with_in_place_t::<U>(
            this as *mut OptionalCopyBaseFalse<_Tp, T>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn new() -> Self
    where
        T: New_2,
    {
        Self { base: OptionalCopyBaseFalse::<_Tp, T>::new(), _of: PhantomData }
    }
}

#[cfg(feature = "v8")]
pub type OptionalMoveBaseInternalScope = __optional_move_base<
    InternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>,
    __optional_destruct_base<InternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseStringDictionaryEntry =
    __optional_move_base<DictionaryEntry<string>, __optional_destruct_base<DictionaryEntry<string>>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseI32DictionaryEntry =
    __optional_move_base<DictionaryEntry<vector<i32, allocator<i32>>>, OptionalDestructBaseI32Vector>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseU8DictionaryEntry =
    __optional_move_base<DictionaryEntry<vector<u8, allocator<u8>>>, OptionalDestructBaseU8>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseU16DictionaryEntry =
    __optional_move_base<DictionaryEntry<vector<u16, allocator<u16>>>, OptionalDestructBaseU16>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseFnFunction = __optional_move_base<
    function<*mut vector<MapValueString, allocator<MapValueString>>>,
    OptionalDestructBaseFnFunction,
>;

#[cfg(not(feature = "libv8.so"))]
pub type OptionalMoveBaseFnFunction_2 = __optional_move_base<
    function<*mut vector<SetI32Allocator, allocator<SetI32Allocator>>>,
    OptionalDestructBaseFnFunction_2,
>;

#[cfg(not(feature = "libv8.so"))]
pub type OptionalMoveBaseFnFunction_3 =
    __optional_move_base<function<*mut vector<string, allocator<string>>>, OptionalDestructBaseFnFunction_3>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseFnFunction_4 =
    __optional_move_base<function<*mut VectorValueVector>, __optional_destruct_base<function<*mut VectorValueVector>>>;

#[cfg(not(feature = "libv8.so"))]
pub type OptionalMoveBaseFnFunction_5 =
    __optional_move_base<function<*mut VectorI32Vector>, __optional_destruct_base<function<*mut VectorI32Vector>>>;

#[cfg(not(feature = "libv8.so"))]
pub type OptionalMoveBaseFnFunction_6 =
    __optional_move_base<function<*mut VectorU8Vector>, __optional_destruct_base<function<*mut VectorU8Vector>>>;

#[cfg(not(feature = "libv8.so"))]
pub type OptionalMoveBaseFnFunction_7 =
    __optional_move_base<function<*mut VectorU16Vector>, __optional_destruct_base<function<*mut VectorU16Vector>>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseFnFunction_8 = __optional_move_base<
    function<*mut VectorDriverActionSpec>,
    __optional_destruct_base<function<*mut VectorDriverActionSpec>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseFnFunction_9 =
    __optional_move_base<function<*mut VectorEdgeSpec>, __optional_destruct_base<function<*mut VectorEdgeSpec>>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseFnFunction_10 = __optional_move_base<
    function<*mut VectorSourceModuleSpec>,
    __optional_destruct_base<function<*mut VectorSourceModuleSpec>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseFnFunction_11 =
    __optional_move_base<function<*mut VectorStmtSpec>, __optional_destruct_base<function<*mut VectorStmtSpec>>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseFnFunction_12 = __optional_move_base<
    function<*mut VectorSyntheticModuleKind>,
    __optional_destruct_base<function<*mut VectorSyntheticModuleKind>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseFnFunction_13 =
    __optional_move_base<function<*mut VectorFuzzBinopOp>, __optional_destruct_base<function<*mut VectorFuzzBinopOp>>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseFnFunction_14 =
    __optional_move_base<function<*mut VectorFieldType>, __optional_destruct_base<function<*mut VectorFieldType>>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseFnFunction_15 = __optional_move_base<
    function<*mut VectorModuleVector>,
    __optional_destruct_base<function<*mut VectorModuleVector>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseFnFunction_16 = __optional_move_base<
    function<*mut VectorRecursionGroup>,
    __optional_destruct_base<function<*mut VectorRecursionGroup>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseFnFunction_17 =
    __optional_move_base<function<*mut VectorSubType>, __optional_destruct_base<function<*mut VectorSubType>>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseFnFunction_18 =
    __optional_move_base<function<*mut VectorValType>, __optional_destruct_base<function<*mut VectorValType>>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseFnFunction_19 =
    __optional_move_base<function<*mut LocationReference>, __optional_destruct_base<function<*mut LocationReference>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseFnFunction_20 = __optional_move_base<
    function_7<*mut TaggedHeapObject, *mut CompressedObjectSlot, *mut TaggedHeapObject>,
    __optional_destruct_base<function_7<*mut TaggedHeapObject, *mut CompressedObjectSlot, *mut TaggedHeapObject>>,
>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type OptionalMoveBaseFnFunction_21 = __optional_move_base<
    function<*const __policy_storage, *mut Node>,
    __optional_destruct_base<function<*const __policy_storage, *mut Node>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseCopyableAnyList = __optional_move_base<
    list<CopyableAny, allocator<CopyableAny>>,
    __optional_destruct_base<list<CopyableAny, allocator<CopyableAny>>>,
>;

pub type OptionalMoveBaseElementOfImplCorpusTypeList = __optional_move_base<
    list<ElementOfImplCorpusType, allocator<usize>>,
    __optional_destruct_base<list<ElementOfImplCorpusType, allocator<usize>>>,
>;

impl<T: Copy> __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>> {
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self) {
        OptionalCopyBaseFalse::<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>::destroy_2(
            this as *mut OptionalCopyBaseFalse<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
        );
    }
}

pub type OptionalMoveBaseI32List =
    __optional_move_base<list<i32, allocator<i32>>, __optional_destruct_base<list<i32, allocator<i32>>>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseI8Tuple = __optional_move_base<
    list<TupleI8, allocator<TupleI8>>,
    __optional_destruct_base<list<TupleI8, allocator<TupleI8>>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseElementOfImplCorpusTypeList_2 = __optional_move_base<
    list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>,
    __optional_destruct_base<list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseU8ListTuple = __optional_move_base<
    list<TupleU8ListU8, allocator<TupleU8ListU8>>,
    __optional_destruct_base<list<TupleU8ListU8, allocator<TupleU8ListU8>>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseStringList = __optional_move_base<
    list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>,
    __optional_destruct_base<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseI8VariantTuple = __optional_move_base<
    list<TupleI8Variant, allocator<TupleI8Variant>>,
    __optional_destruct_base<list<TupleI8Variant, allocator<TupleI8Variant>>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseElementOfImplCorpusTypeVariantList = __optional_move_base<
    list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
    __optional_destruct_base<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseVariantTuple = __optional_move_base<
    list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>,
    __optional_destruct_base<
        list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>,
    >,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseElementOfImplCorpusTypeVariantVariant_2 = __optional_move_base<
    list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
    __optional_destruct_base<
        list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
    >,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseU8List = __optional_move_base<
    list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>,
    __optional_destruct_base<list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseTupleList = __optional_move_base<
    list<VariantVariant, allocator<VariantVariant>>,
    __optional_destruct_base<list<VariantVariant, allocator<VariantVariant>>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseJitPageReference = __optional_move_base<
    pair<JitPageReference, JitPageReference>,
    __optional_destruct_base<pair<JitPageReference, JitPageReference>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseWasmWrapperHandle =
    __optional_move_base<shared_ptr<WasmWrapperHandle>, __optional_destruct_base<shared_ptr<WasmWrapperHandle>>>;

impl __optional_move_base<string, __optional_destruct_base<string>> {
    #[inline]
    pub unsafe fn with_in_place_t_in_place_t_i8<const N: usize>(p1: in_place_t, p2: *const [i8; N]) -> Self {
        Self { base: OptionalCopyBaseFalse::with_in_place_t_in_place_t_i8(p1, p2), _of: PhantomData }
    }
}

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseCopyableAnyTupleCopyableAny = __optional_move_base<
    tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
    OptionalDestructBaseCopyableAnyTuple,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseCopyableAnyTuple = __optional_move_base<
    tuple<CopyableAny, CopyableAny, CopyableAny>,
    __optional_destruct_base<tuple<CopyableAny, CopyableAny, CopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAnyCopyableAny = __optional_move_base<
    tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
    __optional_destruct_base<tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAnyElementOfImplCorpusType = __optional_move_base<
    tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>,
    OptionalDestructBaseElementOfImplCorpusTypeTupleFalse,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseASTNode = __optional_move_base<
    tuple<ASTNode, CopyableAny, CopyableAny>,
    __optional_destruct_base<tuple<ASTNode, CopyableAny, CopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseCopyableAnyListTuple =
    __optional_move_base<TupleList<list<CopyableAny, allocator<CopyableAny>>>, OptionalDestructBaseCopyableAnyList>;

pub type OptionalMoveBaseI32TupleList =
    __optional_move_base<TupleListList<list<i32, allocator<i32>>>, OptionalDestructBaseI32List>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseStringTuple = __optional_move_base<
    TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
    OptionalDestructBaseString,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseElementOfImplCorpusTypeVariantList_2 = __optional_move_base<
    TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>,
    OptionalDestructBaseElementOfImplCorpusTypeTupleVariant,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseTupleVariant = __optional_move_base<
    TupleList<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>,
    OptionalDestructBaseTuple,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseVariantList =
    __optional_move_base<TupleList<list<VariantVariant, allocator<VariantVariant>>>, OptionalDestructBaseVariant>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseCopyableAnyTupleTuple =
    __optional_move_base<TupleTuple<TupleCopyableAny>, __optional_destruct_base<TupleTuple<TupleCopyableAny>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseDuration = __optional_move_base<
    unique_ptr<Duration, default_delete<Duration>>,
    __optional_destruct_base<unique_ptr<Duration, default_delete<Duration>>>,
>;

impl<T: Copy>
    __optional_move_base<unique_ptr<T, default_delete<T>>, __optional_destruct_base<unique_ptr<T, default_delete<T>>>>
{
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        T: OperatorDelete,
    {
        OptionalCopyBaseFalse::<
            unique_ptr<T, default_delete<T>>,
            __optional_destruct_base<unique_ptr<T, default_delete<T>>>,
        >::destroy_2(
            this as *mut OptionalCopyBaseFalse<
                unique_ptr<T, default_delete<T>>,
                __optional_destruct_base<unique_ptr<T, default_delete<T>>>,
            >,
        );
    }
}

#[cfg(feature = "v8")]
pub type OptionalMoveBaseInstant = __optional_move_base<
    unique_ptr<Instant, default_delete<Instant>>,
    __optional_destruct_base<unique_ptr<Instant, default_delete<Instant>>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseParsedDate = __optional_move_base<
    unique_ptr<ParsedDate, default_delete<ParsedDate>>,
    __optional_destruct_base<unique_ptr<ParsedDate, default_delete<ParsedDate>>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseParsedDateTime = __optional_move_base<
    unique_ptr<ParsedDateTime, default_delete<ParsedDateTime>>,
    __optional_destruct_base<unique_ptr<ParsedDateTime, default_delete<ParsedDateTime>>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseParsedZonedDateTime = __optional_move_base<
    unique_ptr<ParsedZonedDateTime, default_delete<ParsedZonedDateTime>>,
    __optional_destruct_base<unique_ptr<ParsedZonedDateTime, default_delete<ParsedZonedDateTime>>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBasePlainDate = __optional_move_base<
    unique_ptr<PlainDate, default_delete<PlainDate>>,
    __optional_destruct_base<unique_ptr<PlainDate, default_delete<PlainDate>>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBasePlainDateTime = __optional_move_base<
    unique_ptr<PlainDateTime, default_delete<PlainDateTime>>,
    __optional_destruct_base<unique_ptr<PlainDateTime, default_delete<PlainDateTime>>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBasePlainMonthDay = __optional_move_base<
    unique_ptr<PlainMonthDay, default_delete<PlainMonthDay>>,
    __optional_destruct_base<unique_ptr<PlainMonthDay, default_delete<PlainMonthDay>>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBasePlainTime = __optional_move_base<
    unique_ptr<PlainTime, default_delete<PlainTime>>,
    __optional_destruct_base<unique_ptr<PlainTime, default_delete<PlainTime>>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBasePlainYearMonth = __optional_move_base<
    unique_ptr<PlainYearMonth, default_delete<PlainYearMonth>>,
    __optional_destruct_base<unique_ptr<PlainYearMonth, default_delete<PlainYearMonth>>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseProvider = __optional_move_base<
    unique_ptr<Provider, default_delete<Provider>>,
    __optional_destruct_base<unique_ptr<Provider, default_delete<Provider>>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseZonedDateTime = __optional_move_base<
    unique_ptr<ZonedDateTime, default_delete<ZonedDateTime>>,
    __optional_destruct_base<unique_ptr<ZonedDateTime, default_delete<ZonedDateTime>>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseCopyableAnyVariant = __optional_move_base<
    variant<TraitsString, CopyConstructorStringTuple>,
    __optional_destruct_base<variant<TraitsString, CopyConstructorStringTuple>>,
>;

impl<T: Copy> __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>> {
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self) {
        OptionalCopyBaseFalse::<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>::destroy_2(
            this as *mut OptionalCopyBaseFalse<
                vector<T, allocator<T>>,
                __optional_destruct_base<vector<T, allocator<T>>>,
            >,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with_in_place_t_in_place_t_vector_ref(p1: in_place_t, p2: *mut vector<T, allocator<T>>) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    {
        Self { base: OptionalCopyBaseFalse::with_in_place_t_in_place_t_vector_ref(p1, p2), _of: PhantomData }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with_in_place_t_in_place_t_vector(p1: in_place_t, p2: *const vector<T, allocator<T>>) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    {
        Self { base: OptionalCopyBaseFalse::with_in_place_t_in_place_t_vector(p1, p2), _of: PhantomData }
    }
}

pub type OptionalMoveBaseF64 =
    __optional_move_base<vector<f64, allocator<f64>>, __optional_destruct_base<vector<f64, allocator<f64>>>>;

pub type OptionalMoveBaseF32 =
    __optional_move_base<vector<f32, allocator<f32>>, __optional_destruct_base<vector<f32, allocator<f32>>>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseRegexpDFAEdge = __optional_move_base<
    vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>,
    __optional_destruct_base<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>,
>;

pub type OptionalMoveBaseI32Vector =
    __optional_move_base<vector<i32, allocator<i32>>, __optional_destruct_base<vector<i32, allocator<i32>>>>;

pub type OptionalMoveBaseStringVector = __optional_move_base<
    vector<string, allocator<string>>,
    __optional_destruct_base<vector<string, allocator<string>>>,
>;

pub type OptionalMoveBaseU8Vector =
    __optional_move_base<vector<u8, allocator<u8>>, __optional_destruct_base<vector<u8, allocator<u8>>>>;

pub type OptionalMoveBaseU32Vector =
    __optional_move_base<vector<u32, allocator<u32>>, __optional_destruct_base<vector<u32, allocator<u32>>>>;

pub type OptionalMoveBaseUsizeVector_2 =
    __optional_move_base<vector<usize, allocator<usize>>, __optional_destruct_base<vector<usize, allocator<usize>>>>;

pub type OptionalMoveBaseU16Vector =
    __optional_move_base<vector<u16, allocator<u16>>, __optional_destruct_base<vector<u16, allocator<u16>>>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseTypeConstraint = __optional_move_base<
    vector<TypeConstraint, allocator<TypeConstraint>>,
    __optional_destruct_base<vector<TypeConstraint, allocator<TypeConstraint>>>,
>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseTypeExpression = __optional_move_base<
    vector<*mut TypeExpression, allocator<*mut TypeExpression>>,
    __optional_destruct_base<vector<*mut TypeExpression, allocator<*mut TypeExpression>>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseNativeModule =
    __optional_move_base<weak_ptr<NativeModule>, __optional_destruct_base<weak_ptr<NativeModule>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseValueNodeSmallVector =
    __optional_move_base<SmallVector<*mut ValueNode, 8>, __optional_destruct_base<SmallVector<*mut ValueNode, 8>>>;

pub type OptionalMoveBaseI8UniqueArray =
    __optional_move_base<UniqueArray<i8>, __optional_destruct_base<UniqueArray<i8>>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseCppGCManagedPtr =
    __optional_move_base<CppGCManagedPtr<NativeModule>, __optional_destruct_base<CppGCManagedPtr<NativeModule>>>;

#[cfg(feature = "testing")]
pub type OptionalMoveBaseJSFunctionDirectHandleVector =
    __optional_move_base<DirectHandleVector<JSFunction>, __optional_destruct_base<DirectHandleVector<JSFunction>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseU16FastJsonStringifier =
    __optional_move_base<FastJsonStringifier<u16>, __optional_destruct_base<FastJsonStringifier<u16>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseBlockState =
    __optional_move_base<ParserBaseBlockState<Parser>, __optional_destruct_base<ParserBaseBlockState<Parser>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseBlockState_2 =
    __optional_move_base<ParserBaseBlockState<PreParser>, __optional_destruct_base<ParserBaseBlockState<PreParser>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseVMStateGC =
    __optional_move_base<VMState<{ StateTag::GC as u16 }>, __optional_destruct_base<VMState<{ StateTag::GC as u16 }>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseVMStateLOGGING = __optional_move_base<
    VMState<{ StateTag::LOGGING as u16 }>,
    __optional_destruct_base<VMState<{ StateTag::LOGGING as u16 }>>,
>;

#[cfg(feature = "v8")]
impl __optional_move_base<Zone, __optional_destruct_base<Zone>> {
    #[inline]
    pub unsafe fn construct_with_in_place_t_accounting_allocator<const N: usize>(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut AccountingAllocator,
        p3: *const [i8; N],
    ) {
        OptionalCopyBaseFalse::construct_with_in_place_t_accounting_allocator(
            this as *mut OptionalCopyBaseFalse<Zone, __optional_destruct_base<Zone>>,
            p1,
            p2,
            p3,
        );
    }
}

#[cfg(feature = "v8")]
pub type OptionalMoveBaseBoolZoneList = __optional_move_base<ZoneList<bool>, OptionalDestructBaseTrue<ZoneList<bool>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseU8ZoneList =
    __optional_move_base<ZoneList<Vector<u8>>, OptionalDestructBaseTrue<ZoneList<Vector<u8>>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseU16ZoneList =
    __optional_move_base<ZoneList<Vector<u16>>, OptionalDestructBaseTrue<ZoneList<Vector<u16>>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseI32ZoneMap =
    __optional_move_base<ZoneMapLess<i32, i32>, __optional_destruct_base<ZoneMapLess<i32, i32>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseVariable = __optional_move_base<
    ZoneVector<pair<Variable, OpIndex>>,
    __optional_destruct_base<ZoneVector<pair<Variable, OpIndex>>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseU8ZoneVector = __optional_move_base<ZoneVector<u8>, __optional_destruct_base<ZoneVector<u8>>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseCopyAssignable =
    __optional_move_base<ZoneVector<CopyAssignable>, __optional_destruct_base<ZoneVector<CopyAssignable>>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseMoveAssignable =
    __optional_move_base<ZoneVector<MoveAssignable>, __optional_destruct_base<ZoneVector<MoveAssignable>>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseNotAssignable =
    __optional_move_base<ZoneVector<NotAssignable>, __optional_destruct_base<ZoneVector<NotAssignable>>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseTrivial =
    __optional_move_base<ZoneVector<Trivial>, __optional_destruct_base<ZoneVector<Trivial>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseBoolZoneVector =
    __optional_move_base<ZoneVector<ZoneVector<bool>>, __optional_destruct_base<ZoneVector<ZoneVector<bool>>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseAssemblerSimplifiedOptimizationReducer = __optional_move_base<
    CatchScopeImpl<AssemblerSimplifiedOptimizationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerSimplifiedOptimizationReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseAssemblerAssertTypesReducer = __optional_move_base<
    CatchScopeImpl<AssemblerAssertTypesReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerAssertTypesReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseAssemblerBlockInstrumentationReducer = __optional_move_base<
    CatchScopeImpl<AssemblerBlockInstrumentationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerBlockInstrumentationReducer>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseAssemblerBranchEliminationReducerMachineOptimizationReducer = __optional_move_base<
    CatchScopeImpl<AssemblerBranchEliminationReducerMachineOptimizationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerBranchEliminationReducerMachineOptimizationReducer>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseAssemblerBranchEliminationReducer = __optional_move_base<
    CatchScopeImpl<AssemblerBranchEliminationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerBranchEliminationReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseAssemblerDeadCodeEliminationReducerStackCheckLoweringReducer = __optional_move_base<
    CatchScopeImpl<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseAssemblerDeadCodeEliminationReducer = __optional_move_base<
    CatchScopeImpl<AssemblerDeadCodeEliminationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerDeadCodeEliminationReducer>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseAssemblerDuplicationOptimizationReducer = __optional_move_base<
    CatchScopeImpl<AssemblerDuplicationOptimizationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerDuplicationOptimizationReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseAssemblerIfElseCascadeToSwitchReducer = __optional_move_base<
    CatchScopeImpl<AssemblerIfElseCascadeToSwitchReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerIfElseCascadeToSwitchReducer>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseAssemblerInstructionSelectionNormalizationReducer = __optional_move_base<
    CatchScopeImpl<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>,
    __optional_destruct_base<CatchScopeImpl<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseAssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer = __optional_move_base<
    CatchScopeImpl<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseAssemblerLateEscapeAnalysisReducerValueNumberingReducer = __optional_move_base<
    CatchScopeImpl<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseAssemblerLateLoadEliminationReducerMachineOptimizationReducer = __optional_move_base<
    CatchScopeImpl<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseAssemblerLateLoadEliminationReducer = __optional_move_base<
    CatchScopeImpl<AssemblerLateLoadEliminationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerLateLoadEliminationReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseAssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer =
    __optional_move_base<
        CatchScopeImpl<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>,
        __optional_destruct_base<
            CatchScopeImpl<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>,
        >,
    >;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseAssemblerLoadStoreSimplificationReducer = __optional_move_base<
    CatchScopeImpl<AssemblerLoadStoreSimplificationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerLoadStoreSimplificationReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseAssemblerLoopOptimizationReducer = __optional_move_base<
    CatchScopeImpl<AssemblerLoopOptimizationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerLoopOptimizationReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseAssemblerLoopPeelingReducerMachineOptimizationReducer = __optional_move_base<
    CatchScopeImpl<AssemblerLoopPeelingReducerMachineOptimizationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerLoopPeelingReducerMachineOptimizationReducer>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseAssemblerLoopPeelingReducer = __optional_move_base<
    CatchScopeImpl<AssemblerLoopPeelingReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerLoopPeelingReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseAssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer = __optional_move_base<
    CatchScopeImpl<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseAssemblerLoopStackCheckElisionReducerLoopUnrollingReducer = __optional_move_base<
    CatchScopeImpl<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseAssemblerMachineLoweringReducer = __optional_move_base<
    CatchScopeImpl<AssemblerMachineLoweringReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerMachineLoweringReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseAssemblerMachineOptimizationReducerBranchEliminationReducer = __optional_move_base<
    CatchScopeImpl<AssemblerMachineOptimizationReducerBranchEliminationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerMachineOptimizationReducerBranchEliminationReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseAssemblerMachineOptimizationReducerMemoryOptimizationReducer = __optional_move_base<
    CatchScopeImpl<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseAssemblerMachineOptimizationReducerValueNumberingReducer = __optional_move_base<
    CatchScopeImpl<AssemblerMachineOptimizationReducerValueNumberingReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerMachineOptimizationReducerValueNumberingReducer>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseAssemblerMachineOptimizationReducer = __optional_move_base<
    CatchScopeImpl<AssemblerMachineOptimizationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerMachineOptimizationReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseAssemblerMaglevAssertTypesReducer = __optional_move_base<
    CatchScopeImpl<AssemblerMaglevAssertTypesReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerMaglevAssertTypesReducer>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseAssemblerSelectLoweringReducer = __optional_move_base<
    CatchScopeImpl<AssemblerSelectLoweringReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerSelectLoweringReducer>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseAssemblerStoreStoreEliminationReducer = __optional_move_base<
    CatchScopeImpl<AssemblerStoreStoreEliminationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerStoreStoreEliminationReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseAssemblerTypedOptimizationsReducer = __optional_move_base<
    CatchScopeImpl<AssemblerTypedOptimizationsReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerTypedOptimizationsReducer>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseAssemblerValueNumberingReducer = __optional_move_base<
    CatchScopeImpl<AssemblerValueNumberingReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerValueNumberingReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseAssemblerWasmInJSInliningReducer = __optional_move_base<
    CatchScopeImpl<AssemblerWasmInJSInliningReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerWasmInJSInliningReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseAssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer = __optional_move_base<
    CatchScopeImpl<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseAssemblerWasmLoadEliminationReducer = __optional_move_base<
    CatchScopeImpl<AssemblerWasmLoadEliminationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerWasmLoadEliminationReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseAssemblerWasmLoweringReducerMachineOptimizationReducer = __optional_move_base<
    CatchScopeImpl<AssemblerWasmLoweringReducerMachineOptimizationReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerWasmLoweringReducerMachineOptimizationReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseAssemblerWasmLoweringReducerStringEscapeAnalysisReducer = __optional_move_base<
    CatchScopeImpl<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseAssemblerWasmRevecReducer = __optional_move_base<
    CatchScopeImpl<AssemblerWasmRevecReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerWasmRevecReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseAssemblerWasmShuffleReducer = __optional_move_base<
    CatchScopeImpl<AssemblerWasmShuffleReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerWasmShuffleReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseAssembler = __optional_move_base<
    CatchScopeImpl<AssemblerGraphVisitor>,
    __optional_destruct_base<CatchScopeImpl<AssemblerGraphVisitor>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseAssemblerGraphVisitor = __optional_move_base<
    CatchScopeImpl<AssemblerGraphVisitor_2>,
    __optional_destruct_base<CatchScopeImpl<AssemblerGraphVisitor_2>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseAssemblerDataViewLoweringReducer = __optional_move_base<
    CatchScopeImpl<AssemblerDataViewLoweringReducerVariableReducer>,
    __optional_destruct_base<CatchScopeImpl<AssemblerDataViewLoweringReducerVariableReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseOperationStateLiveness = __optional_move_base<
    FixedOpIndexSidetable<OperationStateLiveness>,
    __optional_destruct_base<FixedOpIndexSidetable<OperationStateLiveness>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBasePendingSplice = __optional_move_base<
    PendingSplice<MaglevGraphBuilder>,
    __optional_destruct_base<PendingSplice<MaglevGraphBuilder>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBasePendingSplice_2 = __optional_move_base<
    PendingSplice<MaglevGraphOptimizer>,
    __optional_destruct_base<PendingSplice<MaglevGraphOptimizer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBasePendingSplice_3 = __optional_move_base<
    PendingSplice<MaglevPhiRepresentationSelector>,
    __optional_destruct_base<PendingSplice<MaglevPhiRepresentationSelector>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBasePendingSplice_4 = __optional_move_base<
    PendingSplice<MaglevRangeVerificationProcessor>,
    __optional_destruct_base<PendingSplice<MaglevRangeVerificationProcessor>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBasePendingSplice_5 = __optional_move_base<
    PendingSplice<RecomputeKnownNodeAspectsProcessor>,
    __optional_destruct_base<PendingSplice<RecomputeKnownNodeAspectsProcessor>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBasePendingSplice_6 = __optional_move_base<
    PendingSplice<TruncationProcessor>,
    __optional_destruct_base<PendingSplice<TruncationProcessor>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseSubgraphBaseLabel = __optional_move_base<
    SubgraphBaseLabel<MaglevSubGraphBuilder, MaglevGraphBuilder>,
    __optional_destruct_base<SubgraphBaseLabel<MaglevSubGraphBuilder, MaglevGraphBuilder>>,
>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseLocalLabel =
    __optional_move_base<Binding<LocalLabel>, __optional_destruct_base<Binding<LocalLabel>>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseGenericType =
    __optional_move_base<SpecializationKey<GenericType>, __optional_destruct_base<SpecializationKey<GenericType>>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseTypePtr =
    __optional_move_base<Stack<*const types::Type>, __optional_destruct_base<Stack<*const types::Type>>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseStringStack = __optional_move_base<Stack<string>, __optional_destruct_base<Stack<string>>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseDefinitionLocation =
    __optional_move_base<Stack<DefinitionLocation>, __optional_destruct_base<Stack<DefinitionLocation>>>;

impl<T: Copy, _Tp: Copy, U: Copy> NewWithInPlaceT<T, U> for __optional_move_base<_Tp, __optional_destruct_base<_Tp>>
where
    _Tp: NewWithZone<T, (), false, (), (), false>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, p2: T) -> Self {
        __optional_move_base::<_Tp, __optional_destruct_base<_Tp>>::with_in_place_t::<T, U>(p1, p2)
    }
}

impl rt::Destroy for __optional_move_base<string, __optional_destruct_base<string>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base<string, __optional_destruct_base<string>>) {
        __optional_move_base::destroy(this)
    }
}

impl<_Tp: Copy, T: Copy> New for __optional_move_base<_Tp, T>
where
    T: New_2,
{
    #[inline(always)]
    unsafe fn new() -> Self { __optional_move_base::<_Tp, T>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base<_Tp> {
    pub base: OptionalMoveBaseTrue<_Tp, __optional_copy_base<_Tp>>,
}

impl<_Tp: Copy> __optional_copy_assign_base<_Tp> {
    #[inline]
    pub unsafe fn with_in_place_t_and_<T: Copy>(p1: in_place_t, p2: _Tp) -> Self {
        Self { base: OptionalMoveBaseTrue::with_in_place_t_and_::<T>(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: OptionalMoveBaseTrue::new() } }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        OptionalMoveBaseTrue::assign_move(
            this as *mut OptionalMoveBaseTrue<_Tp, __optional_copy_base<_Tp>>,
            other as *mut OptionalMoveBaseTrue<_Tp, __optional_copy_base<_Tp>>,
        );
        this
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        OptionalMoveBaseTrue::construct(this as *mut OptionalMoveBaseTrue<_Tp, __optional_copy_base<_Tp>>);
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        OptionalMoveBaseTrue::assign(
            this as *mut OptionalMoveBaseTrue<_Tp, __optional_copy_base<_Tp>>,
            other as *const OptionalMoveBaseTrue<_Tp, __optional_copy_base<_Tp>>,
        );
        this
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__5(p1: in_place_t, p2: *const _Tp) -> Self {
        Self { base: OptionalMoveBaseTrue::with_in_place_t_and__3(p1, p2) }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn with_in_place_t_and__4<T: Copy>(p1: in_place_t, p2: T) -> Self
    where
        _Tp: js_objects::New<T>,
    {
        Self { base: OptionalMoveBaseTrue::<_Tp, __optional_copy_base<_Tp>>::with_in_place_t_and__5::<T>(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__3(p1: in_place_t, p2: *mut _Tp) -> Self {
        Self { base: OptionalMoveBaseTrue::with_in_place_t_and__2(p1, p2) }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn with_in_place_t_and__2<T: Copy, U: Copy>(p1: in_place_t, p2: T) -> Self
    where
        _Tp: api::New<T, U>,
    {
        Self { base: OptionalMoveBaseTrue::<_Tp, __optional_copy_base<_Tp>>::with_in_place_t_and__4::<T, U>(p1, p2) }
    }
}

impl __optional_copy_assign_base<i32> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: OptionalMoveBaseTrue::<i32, __optional_copy_base<i32>>::new_2() } }
}

impl __optional_copy_assign_base<i8> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: OptionalMoveBaseTrue::<i8, __optional_copy_base<i8>>::new_2() } }
}

impl<T: Copy> __optional_copy_assign_base<*const T> {
    #[inline]
    pub unsafe fn new_2() -> Self {
        Self { base: OptionalMoveBaseTrue::<*const T, __optional_copy_base<*const T>>::new_2() }
    }
}

impl<T: Copy> __optional_copy_assign_base<*mut T> {
    #[inline]
    pub unsafe fn new_2() -> Self {
        Self { base: OptionalMoveBaseTrue::<*mut T, __optional_copy_base<*mut T>>::new_2() }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__ptr<U: Copy>(p1: in_place_t, p2: *mut U) -> Self {
        Self { base: OptionalMoveBaseTrue::with_in_place_t_and__ptr(p1, p2) }
    }
}

impl __optional_copy_assign_base<usize> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: OptionalMoveBaseTrue::<usize, __optional_copy_base<usize>>::new_2() } }

    #[inline]
    pub unsafe fn with_in_place_t_and__6(p1: in_place_t, p2: i32) -> Self {
        Self { base: OptionalMoveBaseTrue::with_in_place_t_and__6(p1, p2) }
    }
}

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseI32Pair = __optional_copy_assign_base<allocator<pair<i32, GapMoveTargets<Register>>>>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseI32Pair_2 =
    __optional_copy_assign_base<allocator<pair<i32, GapMoveTargets<XMMRegister>>>>;

impl __optional_copy_assign_base<string_view> {
    #[inline]
    pub unsafe fn with_in_place_t_and__i8<const N: usize>(p1: in_place_t, p2: *const [i8; N]) -> Self {
        Self { base: OptionalMoveBaseTrue::with_in_place_t_and__i8(p1, p2) }
    }
}

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseI8Variant =
    __optional_copy_assign_base<variant_2<__traits<i8, ElementOfImplCorpusType>, UnionI8>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseElementOfImplCorpusTypeVariantI32 =
    __optional_copy_assign_base<variant_2<__traits<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseElementOfImplCorpusTypeVariantU32 =
    __optional_copy_assign_base<variant_2<__traits<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseFlag = __optional_copy_assign_base<variant_2<__traits<Flag, Flag>, UnionFlag>>;

impl __optional_copy_assign_base<u32> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: OptionalMoveBaseTrue::<u32, __optional_copy_base<u32>>::new_2() } }
}

impl __optional_copy_assign_base<u8> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: OptionalMoveBaseTrue::<u8, __optional_copy_base<u8>>::new_2() } }
}

impl __optional_copy_assign_base<u16> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: OptionalMoveBaseTrue::<u16, __optional_copy_base<u16>>::new_2() } }
}

impl __optional_copy_assign_base<MemoryRegion> {
    #[inline]
    pub unsafe fn construct_with_in_place_t(this: *mut Self, p1: in_place_t, p2: *mut MemoryRegion) {
        OptionalMoveBaseTrue::<MemoryRegion, __optional_copy_base<MemoryRegion>>::construct_with_in_place_t(
            this as *mut OptionalMoveBaseTrue<MemoryRegion, __optional_copy_base<MemoryRegion>>,
            p1,
            p2,
        );
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy> __optional_copy_assign_base<TNode<T>> {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn with_in_place_t_and_checked_node<U: Copy>(
        p1: in_place_t,
        p2: *mut CodeAssemblerCheckedNode<U, true>,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::with_in_place_t_and_checked_node(p1, p2) }
    }
}

#[cfg(feature = "v8")]
impl __optional_copy_assign_base<Type> {
    #[inline]
    pub unsafe fn with_in_place_t_and__move<const N: usize>(p1: in_place_t, p2: *mut WordType<N>) -> Self {
        Self { base: OptionalMoveBaseTrue::with_in_place_t_and__move(p1, p2) }
    }
}

pub trait NewWithInPlaceT<T, U>: Sized {
    unsafe fn new(p1: in_place_t, p2: T) -> Self;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalCopyAssignBaseFalse<_Tp, T> {
    pub base: T,
    pub _of: PhantomData<_Tp>,
}

pub type OptionalCopyAssignBaseCord =
    OptionalCopyAssignBaseFalse<Cord, __optional_move_base<Cord, __optional_destruct_base<Cord>>>;

impl<_Tp: Copy> OptionalCopyAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>> {
    #[inline]
    pub unsafe fn construct_with_in_place_t_in_place_t_ref(this: *mut Self, p1: in_place_t, p2: *mut _Tp)
    where
        _Tp: Ctor<*const _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        __optional_move_base::<_Tp, __optional_destruct_base<_Tp>>::construct_with_in_place_t_in_place_t_ref(
            this as *mut __optional_move_base<_Tp, __optional_destruct_base<_Tp>>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        _Tp: Dtor<(), (), (), 0, 0, 0>,
    {
        __optional_move_base::<_Tp, __optional_destruct_base<_Tp>>::destroy(
            this as *mut __optional_move_base<_Tp, __optional_destruct_base<_Tp>>,
        );
    }

    #[inline]
    pub unsafe fn with_in_place_t_in_place_t_ref(p1: in_place_t, p2: *mut _Tp) -> Self
    where
        _Tp: NewWithZone<*const _Tp, (), false, (), (), false>,
    {
        Self {
            base: __optional_move_base::<_Tp, __optional_destruct_base<_Tp>>::with_in_place_t_in_place_t_ref(p1, p2),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn construct_with_in_place_t_in_place_t<T: Copy>(this: *mut Self, p1: in_place_t, p2: *mut T)
    where
        _Tp: ConstructWithGenJitOptimizeClosure<T>,
    {
        __optional_move_base::<_Tp, __optional_destruct_base<_Tp>>::construct_with_in_place_t_in_place_t::<T>(
            this as *mut __optional_move_base<_Tp, __optional_destruct_base<_Tp>>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn destroy_3(this: *mut Self) {
        __optional_move_base::destroy_3(this as *mut __optional_move_base<_Tp, __optional_destruct_base<_Tp>>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        __optional_move_base::construct(this as *mut __optional_move_base<_Tp, __optional_destruct_base<_Tp>>);
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self)
    where
        _Tp: NewWithZone<*const _Tp, (), false, (), (), false>,
    {
        __optional_move_base::<_Tp, __optional_destruct_base<_Tp>>::construct_copy(
            this as *mut __optional_move_base<_Tp, __optional_destruct_base<_Tp>>,
            other as *const __optional_move_base<_Tp, __optional_destruct_base<_Tp>>,
        );
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn construct_copy_optional_copy_assign_base(this: *mut Self, other: *const Self)
    where
        _Tp: NewWithZone<*const _Tp, (), false, (), (), false>,
    {
        __optional_move_base::<_Tp, __optional_destruct_base<_Tp>>::construct_copy_optional_move_base(
            this as *mut __optional_move_base<_Tp, __optional_destruct_base<_Tp>>,
            other as *const __optional_move_base<_Tp, __optional_destruct_base<_Tp>>,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self)
    where
        _Tp: NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        __optional_move_base::<_Tp, __optional_destruct_base<_Tp>>::construct_move(
            this as *mut __optional_move_base<_Tp, __optional_destruct_base<_Tp>>,
            other as *mut __optional_move_base<_Tp, __optional_destruct_base<_Tp>>,
        );
    }

    #[inline]
    pub unsafe fn construct_move_optional_copy_assign_base_move_2(this: *mut Self, other: *mut Self)
    where
        _Tp: Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        __optional_move_base::<_Tp, __optional_destruct_base<_Tp>>::construct_move_optional_move_base_move_2(
            this as *mut __optional_move_base<_Tp, __optional_destruct_base<_Tp>>,
            other as *mut __optional_move_base<_Tp, __optional_destruct_base<_Tp>>,
        );
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn construct_move_optional_copy_assign_base_move(this: *mut Self, other: *mut Self)
    where
        _Tp: NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        __optional_move_base::<_Tp, __optional_destruct_base<_Tp>>::construct_move_optional_move_base_move(
            this as *mut __optional_move_base<_Tp, __optional_destruct_base<_Tp>>,
            other as *mut __optional_move_base<_Tp, __optional_destruct_base<_Tp>>,
        );
    }
}

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseStringFlatHashMap = OptionalCopyAssignBaseFalse<
    FlatHashMapString,
    __optional_move_base<FlatHashMapString, __optional_destruct_base<FlatHashMapString>>,
>;

pub type OptionalCopyAssignBaseStream =
    OptionalCopyAssignBaseFalse<Stream, __optional_move_base<Stream, __optional_destruct_base<Stream>>>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseStackStartScope = OptionalCopyAssignBaseFalse<
    StackStartScope,
    __optional_move_base<StackStartScope, __optional_destruct_base<StackStartScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseSweptPageState = OptionalCopyAssignBaseFalse<
    SweptPageState,
    __optional_move_base<SweptPageState, __optional_destruct_base<SweptPageState>>,
>;

impl<_Tp: Copy, T: Copy> OptionalCopyAssignBaseFalse<_Tp, __optional_move_base<_Tp, T>> {
    #[inline]
    pub unsafe fn construct_with_in_place_t<U: Copy>(this: *mut Self, p1: in_place_t, p2: *mut _Tp)
    where
        T: ConstructWithInPlaceT<_Tp, U>,
    {
        __optional_move_base::<_Tp, T>::construct_with_in_place_t::<U>(
            this as *mut __optional_move_base<_Tp, T>,
            p1,
            p2,
        );
    }
}

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseCheckedAllocationSampler = OptionalCopyAssignBaseFalse<
    CheckedAllocationSampler,
    __optional_move_base<CheckedAllocationSampler, __optional_destruct_base<CheckedAllocationSampler>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseCopyableAny =
    OptionalCopyAssignBaseFalse<CopyableAny, __optional_move_base<CopyableAny, __optional_destruct_base<CopyableAny>>>;

impl<_Tp: Copy, T: Copy> OptionalCopyAssignBaseFalse<_Tp, T> {
    #[inline]
    pub unsafe fn with_in_place_t<U: Copy, V: Copy>(p1: in_place_t, p2: U) -> Self
    where
        T: NewWithInPlaceT<U, V>,
    {
        Self { base: <T as NewWithInPlaceT<U, V>>::new(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn new() -> Self
    where
        T: New,
    {
        Self { base: <T as New>::new(), _of: PhantomData }
    }
}

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseI32VectorDictionaryEntry =
    OptionalCopyAssignBaseFalse<DictionaryEntry<vector<i32, allocator<i32>>>, OptionalMoveBaseI32DictionaryEntry>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseU8DictionaryEntry =
    OptionalCopyAssignBaseFalse<DictionaryEntry<vector<u8, allocator<u8>>>, OptionalMoveBaseU8DictionaryEntry>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseU16DictionaryEntry =
    OptionalCopyAssignBaseFalse<DictionaryEntry<vector<u16, allocator<u16>>>, OptionalMoveBaseU16DictionaryEntry>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseFuzzTestFuzzerImplInput = OptionalCopyAssignBaseFalse<
    FuzzTestFuzzerImplInput,
    __optional_move_base<FuzzTestFuzzerImplInput, __optional_destruct_base<FuzzTestFuzzerImplInput>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseASTNode =
    OptionalCopyAssignBaseFalse<ASTNode, __optional_move_base<ASTNode, __optional_destruct_base<ASTNode>>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseIRObject =
    OptionalCopyAssignBaseFalse<IRObject, __optional_move_base<IRObject, __optional_destruct_base<IRObject>>>;

pub type OptionalCopyAssignBaseUnicodeString = OptionalCopyAssignBaseFalse<
    UnicodeString,
    __optional_move_base<UnicodeString, __optional_destruct_base<UnicodeString>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseFnFunction = OptionalCopyAssignBaseFalse<
    function<*mut vector<MapValueString, allocator<MapValueString>>>,
    OptionalMoveBaseFnFunction,
>;

#[cfg(not(feature = "libv8.so"))]
pub type OptionalCopyAssignBaseFnFunction_2 = OptionalCopyAssignBaseFalse<
    function<*mut vector<SetI32Allocator, allocator<SetI32Allocator>>>,
    OptionalMoveBaseFnFunction_2,
>;

#[cfg(not(feature = "libv8.so"))]
pub type OptionalCopyAssignBaseFnFunction_3 =
    OptionalCopyAssignBaseFalse<function<*mut vector<string, allocator<string>>>, OptionalMoveBaseFnFunction_3>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseFnFunction_4 = OptionalCopyAssignBaseFalse<
    function_7<*mut TaggedHeapObject, *mut CompressedObjectSlot, *mut TaggedHeapObject>,
    OptionalMoveBaseFnFunction_20,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseCopyableAnyList =
    OptionalCopyAssignBaseFalse<list<CopyableAny, allocator<CopyableAny>>, OptionalMoveBaseCopyableAnyList>;

pub type OptionalCopyAssignBaseElementOfImplCorpusTypeList = OptionalCopyAssignBaseFalse<
    list<ElementOfImplCorpusType, allocator<usize>>,
    OptionalMoveBaseElementOfImplCorpusTypeList,
>;

impl<T: Copy>
    OptionalCopyAssignBaseFalse<
        list<T, allocator<T>>,
        __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
    >
{
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self) {
        __optional_move_base::<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>::destroy_2(
            this as *mut __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
        );
    }
}

pub type OptionalCopyAssignBaseI32List =
    OptionalCopyAssignBaseFalse<list<i32, allocator<i32>>, OptionalMoveBaseI32List>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseI8List =
    OptionalCopyAssignBaseFalse<list<TupleI8, allocator<TupleI8>>, OptionalMoveBaseI8Tuple>;

pub type OptionalCopyAssignBaseElementOfImplCorpusTypeListElementOfImplCorpusType = OptionalCopyAssignBaseFalse<
    ListElementOfImplCorpusType,
    __optional_move_base<ListElementOfImplCorpusType, __optional_destruct_base<ListElementOfImplCorpusType>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseElementOfImplCorpusTypeListU8 = OptionalCopyAssignBaseFalse<
    list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>,
    OptionalMoveBaseElementOfImplCorpusTypeList_2,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseU8ListTuple =
    OptionalCopyAssignBaseFalse<list<TupleU8ListU8, allocator<TupleU8ListU8>>, OptionalMoveBaseU8ListTuple>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseStringList = OptionalCopyAssignBaseFalse<
    list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>,
    OptionalMoveBaseStringList,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseI8TupleList =
    OptionalCopyAssignBaseFalse<list<TupleI8Variant, allocator<TupleI8Variant>>, OptionalMoveBaseI8VariantTuple>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseElementOfImplCorpusTypeVariant = OptionalCopyAssignBaseFalse<
    list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
    OptionalMoveBaseElementOfImplCorpusTypeVariantList,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseVariantTuple = OptionalCopyAssignBaseFalse<
    list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>,
    OptionalMoveBaseVariantTuple,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseElementOfImplCorpusTypeVariantList = OptionalCopyAssignBaseFalse<
    list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
    OptionalMoveBaseElementOfImplCorpusTypeVariantVariant_2,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseU8List = OptionalCopyAssignBaseFalse<
    list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>,
    OptionalMoveBaseU8List,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseTupleVariantList =
    OptionalCopyAssignBaseFalse<list<VariantVariant, allocator<VariantVariant>>, OptionalMoveBaseTupleList>;

pub type OptionalCopyAssignBaseLocale =
    OptionalCopyAssignBaseFalse<locale, __optional_move_base<locale, __optional_destruct_base<locale>>>;

pub type OptionalCopyAssignBaseOfstream =
    OptionalCopyAssignBaseFalse<ofstream, __optional_move_base<ofstream, __optional_destruct_base<ofstream>>>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseSegmentedTableSegmentFreelistHead = OptionalCopyAssignBaseFalse<
    PairSegmentedTableSegment,
    OptionalMoveBaseTrue<PairSegmentedTableSegment, __optional_copy_base<PairSegmentedTableSegment>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseSegmentedTableSegmentCompactionResult = OptionalCopyAssignBaseFalse<
    pair<SegmentedTableSegment<ExternalPointerTableEntry, 536870912>, CompactionResult>,
    OptionalMoveBaseSegmentedTableSegment,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseSegmentedTableSegmentFreelistHead_2 = OptionalCopyAssignBaseFalse<
    PairSegmentedTableSegment_2,
    OptionalMoveBaseTrue<PairSegmentedTableSegment_2, __optional_copy_base<PairSegmentedTableSegment_2>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseSegmentedTableSegmentFreelistHead_3 = OptionalCopyAssignBaseFalse<
    PairSegmentedTableSegment_3,
    OptionalMoveBaseTrue<PairSegmentedTableSegment_3, __optional_copy_base<PairSegmentedTableSegment_3>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseSegmentedTableSegmentFreelistHead_4 = OptionalCopyAssignBaseFalse<
    PairSegmentedTableSegment_4,
    OptionalMoveBaseTrue<PairSegmentedTableSegment_4, __optional_copy_base<PairSegmentedTableSegment_4>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseSegmentedTableSegmentFreelistHead_5 = OptionalCopyAssignBaseFalse<
    PairSegmentedTableSegment_5,
    OptionalMoveBaseTrue<PairSegmentedTableSegment_5, __optional_copy_base<PairSegmentedTableSegment_5>>,
>;

pub type OptionalCopyAssignBaseStringBasicString =
    OptionalCopyAssignBaseFalse<string, __optional_move_base<string, __optional_destruct_base<string>>>;

impl OptionalCopyAssignBaseStringBasicString {
    #[inline]
    pub unsafe fn with_in_place_t_in_place_t_i8<const N: usize>(p1: in_place_t, p2: *const [i8; N]) -> Self {
        Self { base: __optional_move_base::with_in_place_t_in_place_t_i8(p1, p2), _of: PhantomData }
    }
}

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseBool =
    OptionalCopyAssignBaseFalse<TupleBool, OptionalMoveBaseTrue<TupleBool, __optional_copy_base<TupleBool>>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseI8Tuple =
    OptionalCopyAssignBaseFalse<TupleI8, OptionalMoveBaseTrue<TupleI8, __optional_copy_base<TupleI8>>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseF64Tuple =
    OptionalCopyAssignBaseFalse<TupleF64, OptionalMoveBaseTrue<TupleF64, __optional_copy_base<TupleF64>>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseCopyableAnyTupleCopyableAnyCopyableAny = OptionalCopyAssignBaseFalse<
    tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
    OptionalMoveBaseCopyableAnyTupleCopyableAny,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseCopyableAnyTupleCopyableAnyCopyableAny_2 =
    OptionalCopyAssignBaseFalse<tuple<CopyableAny, CopyableAny, CopyableAny>, OptionalMoveBaseCopyableAnyTuple>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseCopyableAnyTupleCopyableAny = OptionalCopyAssignBaseFalse<
    TupleCopyableAnyCopyableAny,
    __optional_move_base<TupleCopyableAnyCopyableAny, __optional_destruct_base<TupleCopyableAnyCopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseCopyableAnyTuple = OptionalCopyAssignBaseFalse<
    TupleCopyableAny,
    __optional_move_base<TupleCopyableAny, __optional_destruct_base<TupleCopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseElementOfImplCorpusTypeTupleCopyableAny = OptionalCopyAssignBaseFalse<
    tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
    OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAnyCopyableAny,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseElementOfImplCorpusTypeTupleCopyableAny_2 = OptionalCopyAssignBaseFalse<
    TupleElementOfImplCorpusTypeCopyableAny,
    __optional_move_base<
        TupleElementOfImplCorpusTypeCopyableAny,
        __optional_destruct_base<TupleElementOfImplCorpusTypeCopyableAny>,
    >,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseElementOfImplCorpusTypeTupleCopyableAny_3 = OptionalCopyAssignBaseFalse<
    tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>,
    OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAnyElementOfImplCorpusType,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseElementOfImplCorpusTypeTupleElementOfImplCorpusType = OptionalCopyAssignBaseFalse<
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    __optional_move_base<
        TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
        __optional_destruct_base<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>,
    >,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseElementOfImplCorpusTypeTupleCopyableAnyTuple = OptionalCopyAssignBaseFalse<
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
    __optional_move_base<
        TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
        __optional_destruct_base<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>,
    >,
>;

pub type OptionalCopyAssignBaseElementOfImplCorpusTypeTupleU8ElementOfImplCorpusType = OptionalCopyAssignBaseFalse<
    tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
    OptionalMoveBaseElementOfImplCorpusTypeTupleElementOfImplCorpusType,
>;

impl<_Tp: Copy> OptionalCopyAssignBaseFalse<_Tp, OptionalMoveBaseTrue<_Tp, __optional_copy_base<_Tp>>> {
    #[inline]
    pub unsafe fn with_in_place_t_in_place_t(p1: in_place_t, p2: *mut _Tp) -> Self {
        Self { base: OptionalMoveBaseTrue::with_in_place_t_and__2(p1, p2), _of: PhantomData }
    }
}

pub type OptionalCopyAssignBaseElementOfImplCorpusTypeTupleU8U8 = OptionalCopyAssignBaseFalse<
    tuple_13<ElementOfImplCorpusType, u8, bool>,
    OptionalMoveBaseElementOfImplCorpusTypeTupleU8U8,
>;

pub type OptionalCopyAssignBaseElementOfImplCorpusTypeTupleElementOfImplCorpusType_2 = OptionalCopyAssignBaseFalse<
    tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
    OptionalMoveBaseElementOfImplCorpusTypeTupleU8,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseElementOfImplCorpusTypeTupleBool = OptionalCopyAssignBaseFalse<
    TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
    __optional_move_base<
        TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
        __optional_destruct_base<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
    >,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseElementOfImplCorpusTypeTupleU8 = OptionalCopyAssignBaseFalse<
    TupleElementOfImplCorpusTypeU8,
    OptionalMoveBaseTrue<TupleElementOfImplCorpusTypeU8, __optional_copy_base<TupleElementOfImplCorpusTypeU8>>,
>;

pub type OptionalCopyAssignBaseElementOfImplCorpusTypeTuple =
    OptionalCopyAssignBaseFalse<tuple_1_4, OptionalMoveBaseTrue<tuple_1_4, __optional_copy_base<tuple_1_4>>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseASTNodeTuple =
    OptionalCopyAssignBaseFalse<tuple<ASTNode, CopyableAny, CopyableAny>, OptionalMoveBaseASTNode>;

pub type OptionalCopyAssignBaseI32TupleI32 =
    OptionalCopyAssignBaseFalse<tuple<i32, i32, tuple_1_3>, OptionalMoveBaseI32TupleTuple>;

pub type OptionalCopyAssignBaseI32TupleBool = OptionalCopyAssignBaseFalse<
    TupleI32I32U8Allocator,
    __optional_move_base<TupleI32I32U8Allocator, __optional_destruct_base<TupleI32I32U8Allocator>>,
>;

pub type OptionalCopyAssignBaseI32TupleU8 = OptionalCopyAssignBaseFalse<
    TupleI32I32U8,
    __optional_move_base<TupleI32I32U8, __optional_destruct_base<TupleI32I32U8>>,
>;

pub type OptionalCopyAssignBaseI32Tuple =
    OptionalCopyAssignBaseFalse<tuple_1_3, OptionalMoveBaseTrue<tuple_1_3, __optional_copy_base<tuple_1_3>>>;

pub type OptionalCopyAssignBaseI32Array =
    OptionalCopyAssignBaseFalse<TupleArray<array<i32, 4>>, OptionalMoveBaseI32TupleArray>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseCopyableAnyListTuple = OptionalCopyAssignBaseFalse<
    TupleList<list<CopyableAny, allocator<CopyableAny>>>,
    OptionalMoveBaseCopyableAnyListTuple,
>;

pub type OptionalCopyAssignBaseI32ListTuple =
    OptionalCopyAssignBaseFalse<TupleListList<list<i32, allocator<i32>>>, OptionalMoveBaseI32TupleList>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseU8TupleList = OptionalCopyAssignBaseFalse<
    TupleU8ListTupleU8,
    __optional_move_base<TupleU8ListTupleU8, __optional_destruct_base<TupleU8ListTupleU8>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseStringTupleList = OptionalCopyAssignBaseFalse<
    TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
    OptionalMoveBaseStringTuple,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseElementOfImplCorpusTypeVariant_2 = OptionalCopyAssignBaseFalse<
    TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>,
    OptionalMoveBaseElementOfImplCorpusTypeVariantList_2,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseTupleList = OptionalCopyAssignBaseFalse<
    TupleVariant,
    __optional_move_base<TupleVariant, __optional_destruct_base<TupleVariant>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseTupleVariantVariant = OptionalCopyAssignBaseFalse<
    TupleList<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>,
    OptionalMoveBaseTupleVariant,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseU8TupleList_2 = OptionalCopyAssignBaseFalse<
    TupleU8ListU8,
    __optional_move_base<TupleU8ListU8, __optional_destruct_base<TupleU8ListU8>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseVariantList = OptionalCopyAssignBaseFalse<
    TupleList<list<VariantVariant, allocator<VariantVariant>>>,
    OptionalMoveBaseVariantList,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseStringTupleCopyableAny = OptionalCopyAssignBaseFalse<
    TupleStringBasicStringCopyableAny,
    __optional_move_base<
        TupleStringBasicStringCopyableAny,
        __optional_destruct_base<TupleStringBasicStringCopyableAny>,
    >,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseStringTupleString = OptionalCopyAssignBaseFalse<
    TupleStringBasicStringString,
    __optional_move_base<TupleStringBasicStringString, __optional_destruct_base<TupleStringBasicStringString>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseStringTupleI8 = OptionalCopyAssignBaseFalse<
    TupleStringBasicStringI8,
    __optional_move_base<TupleStringBasicStringI8, __optional_destruct_base<TupleStringBasicStringI8>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseCopyableAnyTupleTuple = OptionalCopyAssignBaseFalse<
    TupleCopyableAnyTupleCopyableAny,
    __optional_move_base<TupleCopyableAnyTupleCopyableAny, __optional_destruct_base<TupleCopyableAnyTupleCopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseU8TupleTuple = OptionalCopyAssignBaseFalse<
    TupleU8Tuple,
    __optional_move_base<TupleU8Tuple, __optional_destruct_base<TupleU8Tuple>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseElementOfImplCorpusTypeVariantTuple = OptionalCopyAssignBaseFalse<
    TupleElementOfImplCorpusTypeTuple,
    OptionalMoveBaseTrue<TupleElementOfImplCorpusTypeTuple, __optional_copy_base<TupleElementOfImplCorpusTypeTuple>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseI8Tuple_2 = OptionalCopyAssignBaseFalse<
    TupleI8Variant,
    OptionalMoveBaseTrue<TupleI8Variant, __optional_copy_base<TupleI8Variant>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseElementOfImplCorpusTypeTuple_2 = OptionalCopyAssignBaseFalse<
    crate::lib::tuple::TupleElementOfImplCorpusTypeVariant,
    OptionalMoveBaseTrue<
        crate::lib::tuple::TupleElementOfImplCorpusTypeVariant,
        __optional_copy_base<crate::lib::tuple::TupleElementOfImplCorpusTypeVariant>,
    >,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseElementOfImplCorpusTypeVariant_3 = OptionalCopyAssignBaseFalse<
    TupleElementOfImplCorpusTypeVariant,
    OptionalMoveBaseTrue<
        TupleElementOfImplCorpusTypeVariant,
        __optional_copy_base<TupleElementOfImplCorpusTypeVariant>,
    >,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseTupleVariantList_2 = OptionalCopyAssignBaseFalse<
    TupleElementOfImplCorpusTypeVariantList,
    __optional_move_base<
        TupleElementOfImplCorpusTypeVariantList,
        __optional_destruct_base<TupleElementOfImplCorpusTypeVariantList>,
    >,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseElementOfImplCorpusTypeVariant_4 = OptionalCopyAssignBaseFalse<
    TupleElementOfImplCorpusTypeVariantVariant,
    OptionalMoveBaseTrue<
        TupleElementOfImplCorpusTypeVariantVariant,
        __optional_copy_base<TupleElementOfImplCorpusTypeVariantVariant>,
    >,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseFlagTuple = OptionalCopyAssignBaseFalse<
    TupleFlagVariant,
    OptionalMoveBaseTrue<TupleFlagVariant, __optional_copy_base<TupleFlagVariant>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseI32VectorTuple = OptionalCopyAssignBaseFalse<
    TupleI32VectorI32,
    __optional_move_base<TupleI32VectorI32, __optional_destruct_base<TupleI32VectorI32>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseU8Tuple = OptionalCopyAssignBaseFalse<
    TupleU8ElementOfImplCorpusType,
    OptionalMoveBaseTrue<TupleU8ElementOfImplCorpusType, __optional_copy_base<TupleU8ElementOfImplCorpusType>>,
>;

pub type OptionalCopyAssignBaseU32Tuple =
    OptionalCopyAssignBaseFalse<tuple_1_5, OptionalMoveBaseTrue<tuple_1_5, __optional_copy_base<tuple_1_5>>>;

#[cfg(feature = "torque_base")]
pub type OptionalCopyAssignBaseUsizeTuple = OptionalCopyAssignBaseFalse<
    TupleUsizeString,
    __optional_move_base<TupleUsizeString, __optional_destruct_base<TupleUsizeString>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseObject = OptionalCopyAssignBaseFalse<
    TupleObjectWord32V,
    OptionalMoveBaseTrue<TupleObjectWord32V, __optional_copy_base<TupleObjectWord32V>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseDuration =
    OptionalCopyAssignBaseFalse<unique_ptr<Duration, default_delete<Duration>>, OptionalMoveBaseDuration>;

impl<T: Copy>
    OptionalCopyAssignBaseFalse<
        unique_ptr<T, default_delete<T>>,
        __optional_move_base<
            unique_ptr<T, default_delete<T>>,
            __optional_destruct_base<unique_ptr<T, default_delete<T>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        T: OperatorDelete,
    {
        __optional_move_base::<
            unique_ptr<T, default_delete<T>>,
            __optional_destruct_base<unique_ptr<T, default_delete<T>>>,
        >::destroy_2(
            this as *mut __optional_move_base<
                unique_ptr<T, default_delete<T>>,
                __optional_destruct_base<unique_ptr<T, default_delete<T>>>,
            >,
        );
    }
}

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseInstant =
    OptionalCopyAssignBaseFalse<unique_ptr<Instant, default_delete<Instant>>, OptionalMoveBaseInstant>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseParsedDate =
    OptionalCopyAssignBaseFalse<unique_ptr<ParsedDate, default_delete<ParsedDate>>, OptionalMoveBaseParsedDate>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseParsedDateTime = OptionalCopyAssignBaseFalse<
    unique_ptr<ParsedDateTime, default_delete<ParsedDateTime>>,
    OptionalMoveBaseParsedDateTime,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseParsedZonedDateTime = OptionalCopyAssignBaseFalse<
    unique_ptr<ParsedZonedDateTime, default_delete<ParsedZonedDateTime>>,
    OptionalMoveBaseParsedZonedDateTime,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBasePlainDate =
    OptionalCopyAssignBaseFalse<unique_ptr<PlainDate, default_delete<PlainDate>>, OptionalMoveBasePlainDate>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBasePlainDateTime = OptionalCopyAssignBaseFalse<
    unique_ptr<PlainDateTime, default_delete<PlainDateTime>>,
    OptionalMoveBasePlainDateTime,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBasePlainMonthDay = OptionalCopyAssignBaseFalse<
    unique_ptr<PlainMonthDay, default_delete<PlainMonthDay>>,
    OptionalMoveBasePlainMonthDay,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBasePlainTime =
    OptionalCopyAssignBaseFalse<unique_ptr<PlainTime, default_delete<PlainTime>>, OptionalMoveBasePlainTime>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBasePlainYearMonth = OptionalCopyAssignBaseFalse<
    unique_ptr<PlainYearMonth, default_delete<PlainYearMonth>>,
    OptionalMoveBasePlainYearMonth,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseProvider =
    OptionalCopyAssignBaseFalse<unique_ptr<Provider, default_delete<Provider>>, OptionalMoveBaseProvider>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseZonedDateTime = OptionalCopyAssignBaseFalse<
    unique_ptr<ZonedDateTime, default_delete<ZonedDateTime>>,
    OptionalMoveBaseZonedDateTime,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseCopyableAnyVariant = OptionalCopyAssignBaseFalse<
    VariantCopyableAny,
    __optional_move_base<VariantCopyableAny, __optional_destruct_base<VariantCopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseElementOfImplCorpusTypeVariantI8U8 = OptionalCopyAssignBaseFalse<
    VariantI8TupleU8,
    __optional_move_base<VariantI8TupleU8, __optional_destruct_base<VariantI8TupleU8>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseElementOfImplCorpusTypeVariantI8U16 = OptionalCopyAssignBaseFalse<
    VariantI8TupleU16,
    __optional_move_base<VariantI8TupleU16, __optional_destruct_base<VariantI8TupleU16>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseElementOfImplCorpusTypeVariantVariant = OptionalCopyAssignBaseFalse<
    VariantElementOfImplCorpusType,
    __optional_move_base<VariantElementOfImplCorpusType, __optional_destruct_base<VariantElementOfImplCorpusType>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseList = OptionalCopyAssignBaseFalse<
    VariantVariant,
    __optional_move_base<VariantVariant, __optional_destruct_base<VariantVariant>>,
>;

#[cfg(feature = "torque_base")]
pub type OptionalCopyAssignBaseTypeVector =
    OptionalCopyAssignBaseFalse<TypeVector, __optional_move_base<TypeVector, __optional_destruct_base<TypeVector>>>;

impl<T: Copy>
    OptionalCopyAssignBaseFalse<
        vector<T, allocator<T>>,
        __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
    >
{
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self) {
        __optional_move_base::<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>::destroy_2(
            this as *mut __optional_move_base<
                vector<T, allocator<T>>,
                __optional_destruct_base<vector<T, allocator<T>>>,
            >,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with_in_place_t_in_place_t_vector_ref(p1: in_place_t, p2: *mut vector<T, allocator<T>>) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    {
        Self { base: __optional_move_base::with_in_place_t_in_place_t_vector_ref(p1, p2), _of: PhantomData }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with_in_place_t_in_place_t_vector(p1: in_place_t, p2: *const vector<T, allocator<T>>) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    {
        Self { base: __optional_move_base::with_in_place_t_in_place_t_vector(p1, p2), _of: PhantomData }
    }
}

pub type OptionalCopyAssignBaseF64Vector =
    OptionalCopyAssignBaseFalse<vector<f64, allocator<f64>>, OptionalMoveBaseF64>;

pub type OptionalCopyAssignBaseF32 = OptionalCopyAssignBaseFalse<vector<f32, allocator<f32>>, OptionalMoveBaseF32>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseRegexpDFAEdge =
    OptionalCopyAssignBaseFalse<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>, OptionalMoveBaseRegexpDFAEdge>;

pub type OptionalCopyAssignBaseI32Vector =
    OptionalCopyAssignBaseFalse<vector<i32, allocator<i32>>, OptionalMoveBaseI32Vector>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseFnPair =
    OptionalCopyAssignBaseFalse<VectorFn_3, __optional_move_base<VectorFn_3, __optional_destruct_base<VectorFn_3>>>;

pub type OptionalCopyAssignBaseStringVector =
    OptionalCopyAssignBaseFalse<vector<string, allocator<string>>, OptionalMoveBaseStringVector>;

pub type OptionalCopyAssignBaseU8Vector =
    OptionalCopyAssignBaseFalse<vector<u8, allocator<u8>>, OptionalMoveBaseU8Vector>;

pub type OptionalCopyAssignBaseU32Vector =
    OptionalCopyAssignBaseFalse<vector<u32, allocator<u32>>, OptionalMoveBaseU32Vector>;

pub type OptionalCopyAssignBaseUsizeVector =
    OptionalCopyAssignBaseFalse<vector<usize, allocator<usize>>, OptionalMoveBaseUsizeVector_2>;

pub type OptionalCopyAssignBaseU16 =
    OptionalCopyAssignBaseFalse<vector<u16, allocator<u16>>, OptionalMoveBaseU16Vector>;

#[cfg(feature = "torque_base")]
pub type OptionalCopyAssignBaseTypeConstraint =
    OptionalCopyAssignBaseFalse<vector<TypeConstraint, allocator<TypeConstraint>>, OptionalMoveBaseTypeConstraint>;

#[cfg(feature = "torque_base")]
pub type OptionalCopyAssignBaseTypeExpression = OptionalCopyAssignBaseFalse<
    vector<*mut TypeExpression, allocator<*mut TypeExpression>>,
    OptionalMoveBaseTypeExpression,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseOwnedRelativeTo = OptionalCopyAssignBaseFalse<
    OwnedRelativeTo,
    __optional_move_base<OwnedRelativeTo, __optional_destruct_base<OwnedRelativeTo>>,
>;

#[cfg(feature = "cctest")]
pub type OptionalCopyAssignBaseBackupIncumbentScope = OptionalCopyAssignBaseFalse<
    BackupIncumbentScope,
    __optional_move_base<BackupIncumbentScope, __optional_destruct_base<BackupIncumbentScope>>,
>;

#[cfg(feature = "shell")]
pub type OptionalCopyAssignBaseContextScope = OptionalCopyAssignBaseFalse<
    ContextScope,
    __optional_move_base<ContextScope, __optional_destruct_base<ContextScope>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseIsolateWrapper = OptionalCopyAssignBaseFalse<
    IsolateWrapper,
    __optional_move_base<IsolateWrapper, __optional_destruct_base<IsolateWrapper>>,
>;

#[cfg(feature = "testing")]
pub type OptionalCopyAssignBaseLocker =
    OptionalCopyAssignBaseFalse<Locker, __optional_move_base<Locker, __optional_destruct_base<Locker>>>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseMicrotasksScope = OptionalCopyAssignBaseFalse<
    MicrotasksScope,
    __optional_move_base<MicrotasksScope, __optional_destruct_base<MicrotasksScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseScriptOrigin =
    OptionalCopyAssignBaseFalse<ScriptOrigin, OptionalMoveBaseTrue<ScriptOrigin, __optional_copy_base<ScriptOrigin>>>;

#[cfg(feature = "shell")]
pub type OptionalCopyAssignBaseSharedValueConveyor = OptionalCopyAssignBaseFalse<
    SharedValueConveyor,
    __optional_move_base<SharedValueConveyor, __optional_destruct_base<SharedValueConveyor>>,
>;

#[cfg(feature = "shell")]
pub type OptionalCopyAssignBaseUtf8Value =
    OptionalCopyAssignBaseFalse<Utf8Value, __optional_move_base<Utf8Value, __optional_destruct_base<Utf8Value>>>;

#[cfg(feature = "cctest")]
pub type OptionalCopyAssignBaseTryCatch =
    OptionalCopyAssignBaseFalse<TryCatch, __optional_move_base<TryCatch, __optional_destruct_base<TryCatch>>>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseFnFunctionRef = OptionalCopyAssignBaseFalse<
    FunctionRef<unsafe fn(usize, *mut ValueNode) -> ReduceResult>,
    OptionalMoveBaseFnFunctionRef,
>;

#[cfg(feature = "v8")]
impl<T: Copy>
    OptionalCopyAssignBaseFalse<
        FunctionRef<T>,
        OptionalMoveBaseTrue<FunctionRef<T>, __optional_copy_base<FunctionRef<T>>>,
    >
{
    #[inline]
    pub unsafe fn with_in_place_t_in_place_t_try_reduce_array_map_closure<U: Copy>(p1: in_place_t, p2: *mut U) -> Self
    where
        function_ref::FunctionRef<T>: function_ref::New<*const U, *const U>,
    {
        Self { base: OptionalMoveBaseTrue::<FunctionRef<T>, __optional_copy_base<FunctionRef<T>>>::with_in_place_t_and_try_reduce_array_map_closure::<U>(p1, p2), _of: PhantomData }
    }
}

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseFnFunctionRef_2 = OptionalCopyAssignBaseFalse<
    FunctionRef<unsafe fn(usize, *mut ValueNode, *mut ValueNode) -> ReduceResult>,
    OptionalMoveBaseFnFunctionRef_2,
>;

pub type OptionalCopyAssignBaseMutexGuard =
    OptionalCopyAssignBaseFalse<MutexGuard, __optional_move_base<MutexGuard, __optional_destruct_base<MutexGuard>>>;

pub type OptionalCopyAssignBaseRecursiveMutexGuard = OptionalCopyAssignBaseFalse<
    RecursiveMutexGuard,
    __optional_move_base<RecursiveMutexGuard, __optional_destruct_base<RecursiveMutexGuard>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseSideEffectCheckScope = OptionalCopyAssignBaseFalse<
    SideEffectCheckScope,
    __optional_move_base<SideEffectCheckScope, __optional_destruct_base<SideEffectCheckScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseSweepingOnMutatorThreadForGlobalHandlesScope = OptionalCopyAssignBaseFalse<
    SweepingOnMutatorThreadForGlobalHandlesScope,
    __optional_move_base<
        SweepingOnMutatorThreadForGlobalHandlesScope,
        __optional_destruct_base<SweepingOnMutatorThreadForGlobalHandlesScope>,
    >,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseWeakProcessingForGlobalHandlesScope = OptionalCopyAssignBaseFalse<
    WeakProcessingForGlobalHandlesScope,
    __optional_move_base<
        WeakProcessingForGlobalHandlesScope,
        __optional_destruct_base<WeakProcessingForGlobalHandlesScope>,
    >,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseAllocationCounter = OptionalCopyAssignBaseFalse<
    AllocationCounter,
    __optional_move_base<AllocationCounter, __optional_destruct_base<AllocationCounter>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseAllowReindexScope = OptionalCopyAssignBaseFalse<
    AllowReindexScope,
    __optional_move_base<AllowReindexScope, __optional_destruct_base<AllowReindexScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseBitVector =
    OptionalCopyAssignBaseFalse<BitVector, __optional_move_base<BitVector, OptionalDestructBaseTrue<BitVector>>>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseCFunctionWithSignature = OptionalCopyAssignBaseFalse<
    CFunctionWithSignature,
    OptionalMoveBaseTrue<CFunctionWithSignature, __optional_copy_base<CFunctionWithSignature>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseHeritageParsingScope = OptionalCopyAssignBaseFalse<
    HeritageParsingScope,
    __optional_move_base<HeritageParsingScope, __optional_destruct_base<HeritageParsingScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseCompactionSpace = OptionalCopyAssignBaseFalse<
    CompactionSpace,
    __optional_move_base<CompactionSpace, __optional_destruct_base<CompactionSpace>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseCpuFeatureScope = OptionalCopyAssignBaseFalse<
    CpuFeatureScope,
    __optional_move_base<CpuFeatureScope, __optional_destruct_base<CpuFeatureScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseDisableTemporaryObjectTracking = OptionalCopyAssignBaseFalse<
    DisableTemporaryObjectTracking,
    __optional_move_base<DisableTemporaryObjectTracking, __optional_destruct_base<DisableTemporaryObjectTracking>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseDisallowJavascriptExecution = OptionalCopyAssignBaseFalse<
    DisallowJavascriptExecution,
    __optional_move_base<DisallowJavascriptExecution, __optional_destruct_base<DisallowJavascriptExecution>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseDisallowSideEffectsInInterruptHandler = OptionalCopyAssignBaseFalse<
    DisallowSideEffectsInInterruptHandler,
    __optional_move_base<
        DisallowSideEffectsInInterruptHandler,
        __optional_destruct_base<DisallowSideEffectsInInterruptHandler>,
    >,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseEmbedderStackStateScope = OptionalCopyAssignBaseFalse<
    EmbedderStackStateScope,
    __optional_move_base<EmbedderStackStateScope, __optional_destruct_base<EmbedderStackStateScope>>,
>;

#[cfg(feature = "cctest")]
pub type OptionalCopyAssignBaseEntrySourceLocation = OptionalCopyAssignBaseFalse<
    EntrySourceLocation,
    OptionalMoveBaseTrue<EntrySourceLocation, __optional_copy_base<EntrySourceLocation>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseFeedbackNexus = OptionalCopyAssignBaseFalse<
    FeedbackNexus,
    OptionalMoveBaseTrue<FeedbackNexus, __optional_copy_base<FeedbackNexus>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseGlobalSafepointScope = OptionalCopyAssignBaseFalse<
    GlobalSafepointScope,
    __optional_move_base<GlobalSafepointScope, __optional_destruct_base<GlobalSafepointScope>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseHandleScope =
    OptionalCopyAssignBaseFalse<HandleScope, __optional_move_base<HandleScope, __optional_destruct_base<HandleScope>>>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseHandlerTable =
    OptionalCopyAssignBaseFalse<HandlerTable, OptionalMoveBaseTrue<HandlerTable, __optional_copy_base<HandlerTable>>>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseIgnoreLocalGCRequests = OptionalCopyAssignBaseFalse<
    IgnoreLocalGCRequests,
    __optional_move_base<IgnoreLocalGCRequests, __optional_destruct_base<IgnoreLocalGCRequests>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseExceptionScope = OptionalCopyAssignBaseFalse<
    ExceptionScope,
    __optional_move_base<ExceptionScope, __optional_destruct_base<ExceptionScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseIsolateSafepointScope = OptionalCopyAssignBaseFalse<
    IsolateSafepointScope,
    __optional_move_base<IsolateSafepointScope, __optional_destruct_base<IsolateSafepointScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseLinearAreaOriginalData = OptionalCopyAssignBaseFalse<
    LinearAreaOriginalData,
    __optional_move_base<LinearAreaOriginalData, __optional_destruct_base<LinearAreaOriginalData>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseMainAllocator = OptionalCopyAssignBaseFalse<
    MainAllocator,
    __optional_move_base<MainAllocator, __optional_destruct_base<MainAllocator>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseMarkingWorklistsLocal = OptionalCopyAssignBaseFalse<
    MarkingWorklistsLocal,
    __optional_move_base<MarkingWorklistsLocal, __optional_destruct_base<MarkingWorklistsLocal>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseMemoryChunkAllocationResult = OptionalCopyAssignBaseFalse<
    MemoryChunkAllocationResult,
    __optional_move_base<MemoryChunkAllocationResult, __optional_destruct_base<MemoryChunkAllocationResult>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBasePooledVirtualMemory = OptionalCopyAssignBaseFalse<
    PooledVirtualMemory,
    __optional_move_base<PooledVirtualMemory, __optional_destruct_base<PooledVirtualMemory>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseOFStream =
    OptionalCopyAssignBaseFalse<OFStream, __optional_move_base<OFStream, __optional_destruct_base<OFStream>>>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseOptionalTimedHistogramScope = OptionalCopyAssignBaseFalse<
    counters_scopes::OptionalTimedHistogramScope,
    __optional_move_base<
        counters_scopes::OptionalTimedHistogramScope,
        __optional_destruct_base<counters_scopes::OptionalTimedHistogramScope>,
    >,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseParkedMutexGuard = OptionalCopyAssignBaseFalse<
    ParkedMutexGuard,
    __optional_move_base<ParkedMutexGuard, __optional_destruct_base<ParkedMutexGuard>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBasePersistentHandlesScope = OptionalCopyAssignBaseFalse<
    PersistentHandlesScope,
    __optional_move_base<PersistentHandlesScope, __optional_destruct_base<PersistentHandlesScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBasePooledPage =
    OptionalCopyAssignBaseFalse<PooledPage, __optional_move_base<PooledPage, __optional_destruct_base<PooledPage>>>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseProfilingMigrationObserver = OptionalCopyAssignBaseFalse<
    ProfilingMigrationObserver,
    __optional_move_base<ProfilingMigrationObserver, __optional_destruct_base<ProfilingMigrationObserver>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseRwxMemoryWriteScope = OptionalCopyAssignBaseFalse<
    RwxMemoryWriteScope,
    __optional_move_base<RwxMemoryWriteScope, __optional_destruct_base<RwxMemoryWriteScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseSafepointScope = OptionalCopyAssignBaseFalse<
    SafepointScope,
    __optional_move_base<SafepointScope, __optional_destruct_base<SafepointScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseScriptDetails = OptionalCopyAssignBaseFalse<
    ScriptDetails,
    OptionalMoveBaseTrue<ScriptDetails, __optional_copy_base<ScriptDetails>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseSegmentBase = OptionalCopyAssignBaseFalse<
    SegmentedTableBaseSegmentBase,
    OptionalMoveBaseTrue<SegmentedTableBaseSegmentBase, __optional_copy_base<SegmentedTableBaseSegmentBase>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseSetCurrentIsolateScope = OptionalCopyAssignBaseFalse<
    SetCurrentIsolateScope,
    __optional_move_base<SetCurrentIsolateScope, __optional_destruct_base<SetCurrentIsolateScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseSharedObjectConditionalSafePublishGuard = OptionalCopyAssignBaseFalse<
    SharedObjectConditionalSafePublishGuard,
    __optional_move_base<
        SharedObjectConditionalSafePublishGuard,
        __optional_destruct_base<SharedObjectConditionalSafePublishGuard>,
    >,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseStdoutStream = OptionalCopyAssignBaseFalse<
    StdoutStream,
    __optional_move_base<StdoutStream, __optional_destruct_base<StdoutStream>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseFlatContent =
    OptionalCopyAssignBaseFalse<FlatContent, __optional_move_base<FlatContent, __optional_destruct_base<FlatContent>>>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseSuppressDebug = OptionalCopyAssignBaseFalse<
    SuppressDebug,
    __optional_move_base<SuppressDebug, __optional_destruct_base<SuppressDebug>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseJitPageReference = OptionalCopyAssignBaseFalse<
    JitPageReference,
    __optional_move_base<JitPageReference, __optional_destruct_base<JitPageReference>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseTimedHistogramScope = OptionalCopyAssignBaseFalse<
    TimedHistogramScope,
    __optional_move_base<TimedHistogramScope, __optional_destruct_base<TimedHistogramScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseUnparkedScope = OptionalCopyAssignBaseFalse<
    UnparkedScope,
    __optional_move_base<UnparkedScope, __optional_destruct_base<UnparkedScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseVirtualMemory = OptionalCopyAssignBaseFalse<
    VirtualMemory,
    __optional_move_base<VirtualMemory, __optional_destruct_base<VirtualMemory>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseZone =
    OptionalCopyAssignBaseFalse<Zone, __optional_move_base<Zone, __optional_destruct_base<Zone>>>;

#[cfg(feature = "v8")]
impl OptionalCopyAssignBaseZone {
    #[inline]
    pub unsafe fn construct_with_in_place_t_accounting_allocator<const N: usize>(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut AccountingAllocator,
        p3: *const [i8; N],
    ) {
        __optional_move_base::construct_with_in_place_t_accounting_allocator(
            this as *mut __optional_move_base<Zone, __optional_destruct_base<Zone>>,
            p1,
            p2,
            p3,
        );
    }
}

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseVariable =
    OptionalCopyAssignBaseFalse<ZoneVector<pair<Variable, OpIndex>>, OptionalMoveBaseVariable>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseBytecodeOffsetIterator = OptionalCopyAssignBaseFalse<
    BytecodeOffsetIterator,
    __optional_move_base<BytecodeOffsetIterator, __optional_destruct_base<BytecodeOffsetIterator>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseBitfieldCheck = OptionalCopyAssignBaseFalse<
    BitfieldCheck,
    OptionalMoveBaseTrue<BitfieldCheck, __optional_copy_base<BitfieldCheck>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseTFDataAndPipeline = OptionalCopyAssignBaseFalse<
    TFDataAndPipeline,
    __optional_move_base<TFDataAndPipeline, __optional_destruct_base<TFDataAndPipeline>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseElementAccessInfo = OptionalCopyAssignBaseFalse<
    ElementAccessInfo,
    __optional_move_base<ElementAccessInfo, __optional_destruct_base<ElementAccessInfo>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseNodeOriginTable = OptionalCopyAssignBaseFalse<
    NodeOriginTable,
    __optional_move_base<NodeOriginTable, __optional_destruct_base<NodeOriginTable>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBasePipelineState = OptionalCopyAssignBaseFalse<
    PipelineState,
    __optional_move_base<PipelineState, __optional_destruct_base<PipelineState>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseMemoryAnalyzer = OptionalCopyAssignBaseFalse<
    MemoryAnalyzer,
    __optional_move_base<MemoryAnalyzer, __optional_destruct_base<MemoryAnalyzer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBasePipelineData = OptionalCopyAssignBaseFalse<
    PipelineData,
    __optional_move_base<PipelineData, __optional_destruct_base<PipelineData>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseUseMap =
    OptionalCopyAssignBaseFalse<UseMap, __optional_move_base<UseMap, __optional_destruct_base<UseMap>>>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseBitfieldCheck_2 = OptionalCopyAssignBaseFalse<
    machine_optimization_reducer::BitfieldCheck,
    OptionalMoveBaseTrue<
        machine_optimization_reducer::BitfieldCheck,
        __optional_copy_base<machine_optimization_reducer::BitfieldCheck>,
    >,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseCodegenComponent = OptionalCopyAssignBaseFalse<
    CodegenComponent,
    __optional_move_base<CodegenComponent, __optional_destruct_base<CodegenComponent>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseGraphComponent = OptionalCopyAssignBaseFalse<
    GraphComponent,
    __optional_move_base<GraphComponent, __optional_destruct_base<GraphComponent>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseInstructionComponent = OptionalCopyAssignBaseFalse<
    InstructionComponent,
    __optional_move_base<InstructionComponent, __optional_destruct_base<InstructionComponent>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseRegisterComponent = OptionalCopyAssignBaseFalse<
    RegisterComponent,
    __optional_move_base<RegisterComponent, __optional_destruct_base<RegisterComponent>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseContextScope_2 = OptionalCopyAssignBaseFalse<
    BytecodeGeneratorContextScope,
    __optional_move_base<BytecodeGeneratorContextScope, __optional_destruct_base<BytecodeGeneratorContextScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseCurrentScope = OptionalCopyAssignBaseFalse<
    BytecodeGeneratorCurrentScope,
    __optional_move_base<BytecodeGeneratorCurrentScope, __optional_destruct_base<BytecodeGeneratorCurrentScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseHoleCheckElisionScope = OptionalCopyAssignBaseFalse<
    HoleCheckElisionScope,
    __optional_move_base<HoleCheckElisionScope, __optional_destruct_base<HoleCheckElisionScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseLoopInvariantPropertyFilter = OptionalCopyAssignBaseFalse<
    LoopInvariantPropertyFilter,
    OptionalMoveBaseTrue<LoopInvariantPropertyFilter, __optional_copy_base<LoopInvariantPropertyFilter>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseBasicBlockRef = OptionalCopyAssignBaseFalse<
    BasicBlockRef,
    __optional_move_base<BasicBlockRef, OptionalDestructBaseTrue<BasicBlockRef>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseMaglevGraphLabellerScope = OptionalCopyAssignBaseFalse<
    MaglevGraphLabellerScope,
    __optional_move_base<MaglevGraphLabellerScope, __optional_destruct_base<MaglevGraphLabellerScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseLoopInfo = OptionalCopyAssignBaseFalse<
    MaglevLoopPeelerLoopInfo,
    __optional_move_base<MaglevLoopPeelerLoopInfo, __optional_destruct_base<MaglevLoopPeelerLoopInfo>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseOpProperties =
    OptionalCopyAssignBaseFalse<OpProperties, OptionalMoveBaseTrue<OpProperties, __optional_copy_base<OpProperties>>>;

#[cfg(feature = "torque_base")]
pub type OptionalCopyAssignBaseAnnotationParameter = OptionalCopyAssignBaseFalse<
    AnnotationParameter,
    __optional_move_base<AnnotationParameter, __optional_destruct_base<AnnotationParameter>>,
>;

#[cfg(feature = "torque_base")]
pub type OptionalCopyAssignBaseBitField =
    OptionalCopyAssignBaseFalse<BitField, __optional_move_base<BitField, __optional_destruct_base<BitField>>>;

#[cfg(feature = "torque_base")]
pub type OptionalCopyAssignBaseCfgAssembler = OptionalCopyAssignBaseFalse<
    CfgAssembler,
    __optional_move_base<CfgAssembler, __optional_destruct_base<CfgAssembler>>,
>;

#[cfg(feature = "torque_base")]
pub type OptionalCopyAssignBaseImplicitParameters = OptionalCopyAssignBaseFalse<
    ImplicitParameters,
    __optional_move_base<ImplicitParameters, __optional_destruct_base<ImplicitParameters>>,
>;

#[cfg(feature = "torque_base")]
pub type OptionalCopyAssignBaseLocationReference = OptionalCopyAssignBaseFalse<
    LocationReference,
    __optional_move_base<LocationReference, __optional_destruct_base<LocationReference>>,
>;

#[cfg(feature = "torque_base")]
pub type OptionalCopyAssignBaseNameAndType =
    OptionalCopyAssignBaseFalse<NameAndType, __optional_move_base<NameAndType, __optional_destruct_base<NameAndType>>>;

#[cfg(feature = "torque_base")]
pub type OptionalCopyAssignBaseParseResult =
    OptionalCopyAssignBaseFalse<ParseResult, __optional_move_base<ParseResult, __optional_destruct_base<ParseResult>>>;

#[cfg(feature = "torque_base")]
pub type OptionalCopyAssignBaseSourceFileMap = OptionalCopyAssignBaseFalse<
    SourceFileMap,
    __optional_move_base<SourceFileMap, __optional_destruct_base<SourceFileMap>>,
>;

#[cfg(feature = "torque_base")]
pub type OptionalCopyAssignBaseTorqueMessage = OptionalCopyAssignBaseFalse<
    TorqueMessage,
    __optional_move_base<TorqueMessage, __optional_destruct_base<TorqueMessage>>,
>;

#[cfg(feature = "torque_base")]
pub type OptionalCopyAssignBaseVisitResult =
    OptionalCopyAssignBaseFalse<VisitResult, __optional_move_base<VisitResult, __optional_destruct_base<VisitResult>>>;

#[cfg(feature = "torque_base")]
pub type OptionalCopyAssignBaseIncludeGuardScope = OptionalCopyAssignBaseFalse<
    IncludeGuardScope,
    __optional_move_base<IncludeGuardScope, __optional_destruct_base<IncludeGuardScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseCompileLazyTimingScope = OptionalCopyAssignBaseFalse<
    CompileLazyTimingScope,
    __optional_move_base<CompileLazyTimingScope, __optional_destruct_base<CompileLazyTimingScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseTraceFunctionExit = OptionalCopyAssignBaseFalse<
    TraceFunctionExit,
    __optional_move_base<TraceFunctionExit, __optional_destruct_base<TraceFunctionExit>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseCodeSpaceWriteScope = OptionalCopyAssignBaseFalse<
    CodeSpaceWriteScope,
    __optional_move_base<CodeSpaceWriteScope, __optional_destruct_base<CodeSpaceWriteScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseCompilationEnv = OptionalCopyAssignBaseFalse<
    CompilationEnv,
    __optional_move_base<CompilationEnv, __optional_destruct_base<CompilationEnv>>,
>;

#[cfg(feature = "testing")]
pub type OptionalCopyAssignBaseWasmCompilationResult = OptionalCopyAssignBaseFalse<
    WasmCompilationResult,
    __optional_move_base<WasmCompilationResult, __optional_destruct_base<WasmCompilationResult>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseGeneratorRecursionScope = OptionalCopyAssignBaseFalse<
    GeneratorRecursionScope,
    __optional_move_base<GeneratorRecursionScope, __optional_destruct_base<GeneratorRecursionScope>>,
>;

#[cfg(feature = "testing")]
pub type OptionalCopyAssignBaseExecutionResult = OptionalCopyAssignBaseFalse<
    ExecutionResult,
    __optional_move_base<ExecutionResult, __optional_destruct_base<ExecutionResult>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseWasmModuleDecoded = OptionalCopyAssignBaseFalse<
    WasmModuleDecoded,
    OptionalMoveBaseTrue<WasmModuleDecoded, __optional_copy_base<WasmModuleDecoded>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseString16 =
    OptionalCopyAssignBaseFalse<String16, __optional_move_base<String16, __optional_destruct_base<String16>>>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseBinary =
    OptionalCopyAssignBaseFalse<Binary, __optional_move_base<Binary, __optional_destruct_base<Binary>>>;

impl rt::Destroy for OptionalCopyAssignBaseStringBasicString {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyAssignBaseStringBasicString) {
        OptionalCopyAssignBaseStringBasicString::destroy(this)
    }
}

pub trait New: Sized {
    unsafe fn new() -> Self;
}

#[cfg(feature = "torque_base")]
rt::forward!(OptionalCopyAssignBaseFalse<pair<i32, i32>, OptionalMoveBaseI32Pair> as Assign: assign(this: *mut Self, __opt: *const Self) -> *mut Self = Self::assign_i32);
#[cfg(feature = "unittests")]
rt::forward!(OptionalCopyAssignBaseStringBasicString as Assign: assign(this: *mut Self, __opt: *const Self) -> *mut Self = Self::assign_string_2);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base<_Tp> {
    pub base: __optional_copy_assign_base<_Tp>,
}

impl<_Tp: Copy> __optional_move_assign_base<_Tp> {
    #[inline]
    pub unsafe fn with_in_place_t_and_<T: Copy>(p1: in_place_t, p2: _Tp) -> Self {
        Self { base: __optional_copy_assign_base::with_in_place_t_and_::<T>(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base::new() } }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        __optional_copy_assign_base::assign_move(
            this as *mut __optional_copy_assign_base<_Tp>,
            other as *mut __optional_copy_assign_base<_Tp>,
        );
        this
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        __optional_copy_assign_base::construct(this as *mut __optional_copy_assign_base<_Tp>);
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        __optional_copy_assign_base::assign(
            this as *mut __optional_copy_assign_base<_Tp>,
            other as *const __optional_copy_assign_base<_Tp>,
        );
        this
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__5(p1: in_place_t, p2: *const _Tp) -> Self {
        Self { base: __optional_copy_assign_base::with_in_place_t_and__5(p1, p2) }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn with_in_place_t_and__2<T: Copy>(p1: in_place_t, p2: T) -> Self
    where
        _Tp: js_objects::New<T>,
    {
        Self { base: __optional_copy_assign_base::<_Tp>::with_in_place_t_and__4::<T>(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__4(p1: in_place_t, p2: *mut _Tp) -> Self {
        Self { base: __optional_copy_assign_base::with_in_place_t_and__3(p1, p2) }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn with_in_place_t_and__3<T: Copy, U: Copy>(p1: in_place_t, p2: T) -> Self
    where
        _Tp: api::New<T, U>,
    {
        Self { base: __optional_copy_assign_base::<_Tp>::with_in_place_t_and__2::<T, U>(p1, p2) }
    }
}

impl __optional_move_assign_base<i32> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: __optional_copy_assign_base::<i32>::new_2() } }
}

impl __optional_move_assign_base<i8> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: __optional_copy_assign_base::<i8>::new_2() } }
}

impl<T: Copy> __optional_move_assign_base<*const T> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: __optional_copy_assign_base::<*const T>::new_2() } }
}

impl<T: Copy> __optional_move_assign_base<*mut T> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: __optional_copy_assign_base::<*mut T>::new_2() } }

    #[inline]
    pub unsafe fn with_in_place_t_and__ptr<U: Copy>(p1: in_place_t, p2: *mut U) -> Self {
        Self { base: __optional_copy_assign_base::with_in_place_t_and__ptr(p1, p2) }
    }
}

impl __optional_move_assign_base<usize> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: __optional_copy_assign_base::<usize>::new_2() } }

    #[inline]
    pub unsafe fn with_in_place_t_and__6(p1: in_place_t, p2: i32) -> Self {
        Self { base: __optional_copy_assign_base::with_in_place_t_and__6(p1, p2) }
    }
}

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseI32Pair = __optional_move_assign_base<allocator<pair<i32, GapMoveTargets<Register>>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseI32Pair_2 =
    __optional_move_assign_base<allocator<pair<i32, GapMoveTargets<XMMRegister>>>>;

impl __optional_move_assign_base<string_view> {
    #[inline]
    pub unsafe fn with_in_place_t_and__i8<const N: usize>(p1: in_place_t, p2: *const [i8; N]) -> Self {
        Self { base: __optional_copy_assign_base::with_in_place_t_and__i8(p1, p2) }
    }
}

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseI8Variant =
    __optional_move_assign_base<variant_2<__traits<i8, ElementOfImplCorpusType>, UnionI8>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseElementOfImplCorpusTypeVariantI32 =
    __optional_move_assign_base<variant_2<__traits<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseElementOfImplCorpusTypeVariantU32 =
    __optional_move_assign_base<variant_2<__traits<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseFlag = __optional_move_assign_base<variant_2<__traits<Flag, Flag>, UnionFlag>>;

impl __optional_move_assign_base<u32> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: __optional_copy_assign_base::<u32>::new_2() } }
}

impl __optional_move_assign_base<u8> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: __optional_copy_assign_base::<u8>::new_2() } }
}

impl __optional_move_assign_base<u16> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: __optional_copy_assign_base::<u16>::new_2() } }
}

impl __optional_move_assign_base<MemoryRegion> {
    #[inline]
    pub unsafe fn construct_with_in_place_t(this: *mut Self, p1: in_place_t, p2: *mut MemoryRegion) {
        __optional_copy_assign_base::<MemoryRegion>::construct_with_in_place_t(
            this as *mut __optional_copy_assign_base<MemoryRegion>,
            p1,
            p2,
        );
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy> __optional_move_assign_base<TNode<T>> {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn with_in_place_t_and_checked_node<U: Copy>(
        p1: in_place_t,
        p2: *mut CodeAssemblerCheckedNode<U, true>,
    ) -> Self {
        Self { base: __optional_copy_assign_base::with_in_place_t_and_checked_node(p1, p2) }
    }
}

#[cfg(feature = "v8")]
impl __optional_move_assign_base<Type> {
    #[inline]
    pub unsafe fn with_in_place_t_and__move<const N: usize>(p1: in_place_t, p2: *mut WordType<N>) -> Self {
        Self { base: __optional_copy_assign_base::with_in_place_t_and__move(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalMoveAssignBaseFalse<_Tp, T> {
    pub base: OptionalCopyAssignBaseFalse<_Tp, T>,
    pub _of: PhantomData<_Tp>,
}

pub type OptionalMoveAssignBaseCord =
    OptionalMoveAssignBaseFalse<Cord, __optional_move_base<Cord, __optional_destruct_base<Cord>>>;

impl<_Tp: Copy> OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>> {
    #[inline]
    pub unsafe fn construct_with_in_place_t_in_place_t_ref(this: *mut Self, p1: in_place_t, p2: *mut _Tp)
    where
        _Tp: Ctor<*const _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        OptionalCopyAssignBaseFalse::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::construct_with_in_place_t_in_place_t_ref(this as *mut OptionalCopyAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>, p1, p2);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        _Tp: Dtor<(), (), (), 0, 0, 0>,
    {
        OptionalCopyAssignBaseFalse::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::destroy(
            this as *mut OptionalCopyAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>,
        );
    }

    #[inline]
    pub unsafe fn with_in_place_t_in_place_t_ref(p1: in_place_t, p2: *mut _Tp) -> Self
    where
        _Tp: NewWithZone<*const _Tp, (), false, (), (), false>,
    {
        Self { base: OptionalCopyAssignBaseFalse::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::with_in_place_t_in_place_t_ref(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn construct_with_in_place_t_in_place_t<T: Copy>(this: *mut Self, p1: in_place_t, p2: *mut T)
    where
        _Tp: ConstructWithGenJitOptimizeClosure<T>,
    {
        OptionalCopyAssignBaseFalse::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::construct_with_in_place_t_in_place_t::<T>(this as *mut OptionalCopyAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>, p1, p2);
    }

    #[inline]
    pub unsafe fn destroy_3(this: *mut Self) {
        OptionalCopyAssignBaseFalse::destroy_3(
            this as *mut OptionalCopyAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        OptionalCopyAssignBaseFalse::construct(
            this as *mut OptionalCopyAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>,
        );
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, __opt: *const Self)
    where
        _Tp: NewWithZone<*const _Tp, (), false, (), (), false>,
    {
        OptionalCopyAssignBaseFalse::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::construct_copy(
            this as *mut OptionalCopyAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>,
            __opt as *const OptionalCopyAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>,
        );
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn construct_copy_optional_move_assign_base(this: *mut Self, __opt: *const Self)
    where
        _Tp: NewWithZone<*const _Tp, (), false, (), (), false>,
    {
        OptionalCopyAssignBaseFalse::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::construct_copy_optional_copy_assign_base(this as *mut OptionalCopyAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>, __opt as *const OptionalCopyAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self)
    where
        _Tp: NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        OptionalCopyAssignBaseFalse::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::construct_move(
            this as *mut OptionalCopyAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>,
            other as *mut OptionalCopyAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>,
        );
    }

    #[inline]
    pub unsafe fn construct_move_optional_move_assign_base_move_2(this: *mut Self, other: *mut Self)
    where
        _Tp: Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        OptionalCopyAssignBaseFalse::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::construct_move_optional_copy_assign_base_move_2(this as *mut OptionalCopyAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>, other as *mut OptionalCopyAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>);
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn construct_move_optional_move_assign_base_move(this: *mut Self, other: *mut Self)
    where
        _Tp: NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        OptionalCopyAssignBaseFalse::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::construct_move_optional_copy_assign_base_move(this as *mut OptionalCopyAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>, other as *mut OptionalCopyAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>);
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, __opt: *mut Self) -> *mut Self
    where
        _Tp: OpAssign<*mut _Tp, (), (), ()>
            + Dtor<(), (), (), 0, 0, 0>
            + NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__assign_from_optional_move_assign_base_2(
            &raw mut (*this).base.base.base.base,
            __opt,
        );
        this
    }
}

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseStringFlatHashMap = OptionalMoveAssignBaseFalse<
    FlatHashMapString,
    __optional_move_base<FlatHashMapString, __optional_destruct_base<FlatHashMapString>>,
>;

pub type OptionalMoveAssignBaseStream =
    OptionalMoveAssignBaseFalse<Stream, __optional_move_base<Stream, __optional_destruct_base<Stream>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseStackStartScope = OptionalMoveAssignBaseFalse<
    StackStartScope,
    __optional_move_base<StackStartScope, __optional_destruct_base<StackStartScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseSweptPageState = OptionalMoveAssignBaseFalse<
    SweptPageState,
    __optional_move_base<SweptPageState, __optional_destruct_base<SweptPageState>>,
>;

impl<_Tp: Copy, T: Copy> OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, T>> {
    #[inline]
    pub unsafe fn construct_with_in_place_t<U: Copy>(this: *mut Self, p1: in_place_t, p2: *mut _Tp)
    where
        T: ConstructWithInPlaceT<_Tp, U>,
    {
        OptionalCopyAssignBaseFalse::<_Tp, __optional_move_base<_Tp, T>>::construct_with_in_place_t::<U>(
            this as *mut OptionalCopyAssignBaseFalse<_Tp, __optional_move_base<_Tp, T>>,
            p1,
            p2,
        );
    }
}

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseCheckedAllocationSampler = OptionalMoveAssignBaseFalse<
    CheckedAllocationSampler,
    __optional_move_base<CheckedAllocationSampler, __optional_destruct_base<CheckedAllocationSampler>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseCopyableAny =
    OptionalMoveAssignBaseFalse<CopyableAny, __optional_move_base<CopyableAny, __optional_destruct_base<CopyableAny>>>;

impl<_Tp: Copy, T: Copy> OptionalMoveAssignBaseFalse<_Tp, T> {
    #[inline]
    pub unsafe fn with_in_place_t<U: Copy, V: Copy>(p1: in_place_t, p2: U) -> Self
    where
        T: NewWithInPlaceT<U, V>,
    {
        Self { base: OptionalCopyAssignBaseFalse::<_Tp, T>::with_in_place_t::<U, V>(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn new() -> Self
    where
        T: New,
    {
        Self { base: OptionalCopyAssignBaseFalse::<_Tp, T>::new(), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self
    where
        OptionalCopyAssignBaseFalse<_Tp, T>: Assign,
    {
        <OptionalCopyAssignBaseFalse<_Tp, T> as Assign>::assign(
            this as *mut OptionalCopyAssignBaseFalse<_Tp, T>,
            other as *const OptionalCopyAssignBaseFalse<_Tp, T>,
        );
        this
    }
}

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseI32VectorDictionaryEntry =
    OptionalMoveAssignBaseFalse<DictionaryEntry<vector<i32, allocator<i32>>>, OptionalMoveBaseI32DictionaryEntry>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseU8DictionaryEntry =
    OptionalMoveAssignBaseFalse<DictionaryEntry<vector<u8, allocator<u8>>>, OptionalMoveBaseU8DictionaryEntry>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseU16DictionaryEntry =
    OptionalMoveAssignBaseFalse<DictionaryEntry<vector<u16, allocator<u16>>>, OptionalMoveBaseU16DictionaryEntry>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseFuzzTestFuzzerImplInput = OptionalMoveAssignBaseFalse<
    FuzzTestFuzzerImplInput,
    __optional_move_base<FuzzTestFuzzerImplInput, __optional_destruct_base<FuzzTestFuzzerImplInput>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseASTNode =
    OptionalMoveAssignBaseFalse<ASTNode, __optional_move_base<ASTNode, __optional_destruct_base<ASTNode>>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseIRObject =
    OptionalMoveAssignBaseFalse<IRObject, __optional_move_base<IRObject, __optional_destruct_base<IRObject>>>;

pub type OptionalMoveAssignBaseUnicodeString = OptionalMoveAssignBaseFalse<
    UnicodeString,
    __optional_move_base<UnicodeString, __optional_destruct_base<UnicodeString>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseFnFunction = OptionalMoveAssignBaseFalse<
    function<*mut vector<MapValueString, allocator<MapValueString>>>,
    OptionalMoveBaseFnFunction,
>;

#[cfg(not(feature = "libv8.so"))]
pub type OptionalMoveAssignBaseFnFunction_2 = OptionalMoveAssignBaseFalse<
    function<*mut vector<SetI32Allocator, allocator<SetI32Allocator>>>,
    OptionalMoveBaseFnFunction_2,
>;

#[cfg(not(feature = "libv8.so"))]
pub type OptionalMoveAssignBaseFnFunction_3 =
    OptionalMoveAssignBaseFalse<function<*mut vector<string, allocator<string>>>, OptionalMoveBaseFnFunction_3>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseFnFunction_4 = OptionalMoveAssignBaseFalse<
    function_7<*mut TaggedHeapObject, *mut CompressedObjectSlot, *mut TaggedHeapObject>,
    OptionalMoveBaseFnFunction_20,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseCopyableAnyList =
    OptionalMoveAssignBaseFalse<list<CopyableAny, allocator<CopyableAny>>, OptionalMoveBaseCopyableAnyList>;

pub type OptionalMoveAssignBaseElementOfImplCorpusTypeList = OptionalMoveAssignBaseFalse<
    list<ElementOfImplCorpusType, allocator<usize>>,
    OptionalMoveBaseElementOfImplCorpusTypeList,
>;

impl<T: Copy>
    OptionalMoveAssignBaseFalse<
        list<T, allocator<T>>,
        __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
    >
{
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self) {
        OptionalCopyAssignBaseFalse::<
            list<T, allocator<T>>,
            __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
        >::destroy_2(
            this as *mut OptionalCopyAssignBaseFalse<
                list<T, allocator<T>>,
                __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
            >,
        );
    }
}

pub type OptionalMoveAssignBaseI32List =
    OptionalMoveAssignBaseFalse<list<i32, allocator<i32>>, OptionalMoveBaseI32List>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseI8List =
    OptionalMoveAssignBaseFalse<list<TupleI8, allocator<TupleI8>>, OptionalMoveBaseI8Tuple>;

pub type OptionalMoveAssignBaseElementOfImplCorpusTypeListElementOfImplCorpusType = OptionalMoveAssignBaseFalse<
    ListElementOfImplCorpusType,
    __optional_move_base<ListElementOfImplCorpusType, __optional_destruct_base<ListElementOfImplCorpusType>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseElementOfImplCorpusTypeListU8 = OptionalMoveAssignBaseFalse<
    list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>,
    OptionalMoveBaseElementOfImplCorpusTypeList_2,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseU8ListTuple =
    OptionalMoveAssignBaseFalse<list<TupleU8ListU8, allocator<TupleU8ListU8>>, OptionalMoveBaseU8ListTuple>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseStringList = OptionalMoveAssignBaseFalse<
    list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>,
    OptionalMoveBaseStringList,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseI8TupleList =
    OptionalMoveAssignBaseFalse<list<TupleI8Variant, allocator<TupleI8Variant>>, OptionalMoveBaseI8VariantTuple>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseElementOfImplCorpusTypeVariant = OptionalMoveAssignBaseFalse<
    list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
    OptionalMoveBaseElementOfImplCorpusTypeVariantList,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseVariantTuple = OptionalMoveAssignBaseFalse<
    list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>,
    OptionalMoveBaseVariantTuple,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseElementOfImplCorpusTypeVariantList = OptionalMoveAssignBaseFalse<
    list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
    OptionalMoveBaseElementOfImplCorpusTypeVariantVariant_2,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseU8List = OptionalMoveAssignBaseFalse<
    list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>,
    OptionalMoveBaseU8List,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseTupleVariantList =
    OptionalMoveAssignBaseFalse<list<VariantVariant, allocator<VariantVariant>>, OptionalMoveBaseTupleList>;

pub type OptionalMoveAssignBaseLocale =
    OptionalMoveAssignBaseFalse<locale, __optional_move_base<locale, __optional_destruct_base<locale>>>;

pub type OptionalMoveAssignBaseOfstream =
    OptionalMoveAssignBaseFalse<ofstream, __optional_move_base<ofstream, __optional_destruct_base<ofstream>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseSegmentedTableSegmentFreelistHead = OptionalMoveAssignBaseFalse<
    PairSegmentedTableSegment,
    OptionalMoveBaseTrue<PairSegmentedTableSegment, __optional_copy_base<PairSegmentedTableSegment>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseSegmentedTableSegmentCompactionResult = OptionalMoveAssignBaseFalse<
    pair<SegmentedTableSegment<ExternalPointerTableEntry, 536870912>, CompactionResult>,
    OptionalMoveBaseSegmentedTableSegment,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseSegmentedTableSegmentFreelistHead_2 = OptionalMoveAssignBaseFalse<
    PairSegmentedTableSegment_2,
    OptionalMoveBaseTrue<PairSegmentedTableSegment_2, __optional_copy_base<PairSegmentedTableSegment_2>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseSegmentedTableSegmentFreelistHead_3 = OptionalMoveAssignBaseFalse<
    PairSegmentedTableSegment_3,
    OptionalMoveBaseTrue<PairSegmentedTableSegment_3, __optional_copy_base<PairSegmentedTableSegment_3>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseSegmentedTableSegmentFreelistHead_4 = OptionalMoveAssignBaseFalse<
    PairSegmentedTableSegment_4,
    OptionalMoveBaseTrue<PairSegmentedTableSegment_4, __optional_copy_base<PairSegmentedTableSegment_4>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseSegmentedTableSegmentFreelistHead_5 = OptionalMoveAssignBaseFalse<
    PairSegmentedTableSegment_5,
    OptionalMoveBaseTrue<PairSegmentedTableSegment_5, __optional_copy_base<PairSegmentedTableSegment_5>>,
>;

pub type OptionalMoveAssignBaseStringBasicString =
    OptionalMoveAssignBaseFalse<string, __optional_move_base<string, __optional_destruct_base<string>>>;

impl OptionalMoveAssignBaseStringBasicString {
    #[inline]
    pub unsafe fn with_in_place_t_in_place_t_i8<const N: usize>(p1: in_place_t, p2: *const [i8; N]) -> Self {
        Self { base: OptionalCopyAssignBaseStringBasicString::with_in_place_t_in_place_t_i8(p1, p2), _of: PhantomData }
    }
}

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseBool =
    OptionalMoveAssignBaseFalse<TupleBool, OptionalMoveBaseTrue<TupleBool, __optional_copy_base<TupleBool>>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseI8Tuple =
    OptionalMoveAssignBaseFalse<TupleI8, OptionalMoveBaseTrue<TupleI8, __optional_copy_base<TupleI8>>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseF64Tuple =
    OptionalMoveAssignBaseFalse<TupleF64, OptionalMoveBaseTrue<TupleF64, __optional_copy_base<TupleF64>>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseCopyableAnyTupleCopyableAnyCopyableAny = OptionalMoveAssignBaseFalse<
    tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
    OptionalMoveBaseCopyableAnyTupleCopyableAny,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseCopyableAnyTupleCopyableAnyCopyableAny_2 =
    OptionalMoveAssignBaseFalse<tuple<CopyableAny, CopyableAny, CopyableAny>, OptionalMoveBaseCopyableAnyTuple>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseCopyableAnyTupleCopyableAny = OptionalMoveAssignBaseFalse<
    TupleCopyableAnyCopyableAny,
    __optional_move_base<TupleCopyableAnyCopyableAny, __optional_destruct_base<TupleCopyableAnyCopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseCopyableAnyTuple = OptionalMoveAssignBaseFalse<
    TupleCopyableAny,
    __optional_move_base<TupleCopyableAny, __optional_destruct_base<TupleCopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseElementOfImplCorpusTypeTupleCopyableAny = OptionalMoveAssignBaseFalse<
    tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
    OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAnyCopyableAny,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseElementOfImplCorpusTypeTupleCopyableAny_2 = OptionalMoveAssignBaseFalse<
    TupleElementOfImplCorpusTypeCopyableAny,
    __optional_move_base<
        TupleElementOfImplCorpusTypeCopyableAny,
        __optional_destruct_base<TupleElementOfImplCorpusTypeCopyableAny>,
    >,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseElementOfImplCorpusTypeTupleCopyableAny_3 = OptionalMoveAssignBaseFalse<
    tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>,
    OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAnyElementOfImplCorpusType,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseElementOfImplCorpusTypeTupleElementOfImplCorpusType = OptionalMoveAssignBaseFalse<
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    __optional_move_base<
        TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
        __optional_destruct_base<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>,
    >,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseElementOfImplCorpusTypeTupleCopyableAnyTuple = OptionalMoveAssignBaseFalse<
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
    __optional_move_base<
        TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
        __optional_destruct_base<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>,
    >,
>;

pub type OptionalMoveAssignBaseElementOfImplCorpusTypeTupleU8ElementOfImplCorpusType = OptionalMoveAssignBaseFalse<
    tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
    OptionalMoveBaseElementOfImplCorpusTypeTupleElementOfImplCorpusType,
>;

impl<_Tp: Copy> OptionalMoveAssignBaseFalse<_Tp, OptionalMoveBaseTrue<_Tp, __optional_copy_base<_Tp>>> {
    #[inline]
    pub unsafe fn with_in_place_t_in_place_t(p1: in_place_t, p2: *mut _Tp) -> Self {
        Self { base: OptionalCopyAssignBaseFalse::with_in_place_t_in_place_t(p1, p2), _of: PhantomData }
    }
}

pub type OptionalMoveAssignBaseElementOfImplCorpusTypeTupleU8U8 = OptionalMoveAssignBaseFalse<
    tuple_13<ElementOfImplCorpusType, u8, bool>,
    OptionalMoveBaseElementOfImplCorpusTypeTupleU8U8,
>;

pub type OptionalMoveAssignBaseElementOfImplCorpusTypeTupleElementOfImplCorpusType_2 = OptionalMoveAssignBaseFalse<
    tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
    OptionalMoveBaseElementOfImplCorpusTypeTupleU8,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseElementOfImplCorpusTypeTupleBool = OptionalMoveAssignBaseFalse<
    TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
    __optional_move_base<
        TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
        __optional_destruct_base<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
    >,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseElementOfImplCorpusTypeTupleU8 = OptionalMoveAssignBaseFalse<
    TupleElementOfImplCorpusTypeU8,
    OptionalMoveBaseTrue<TupleElementOfImplCorpusTypeU8, __optional_copy_base<TupleElementOfImplCorpusTypeU8>>,
>;

pub type OptionalMoveAssignBaseElementOfImplCorpusTypeTuple =
    OptionalMoveAssignBaseFalse<tuple_1_4, OptionalMoveBaseTrue<tuple_1_4, __optional_copy_base<tuple_1_4>>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseASTNodeTuple =
    OptionalMoveAssignBaseFalse<tuple<ASTNode, CopyableAny, CopyableAny>, OptionalMoveBaseASTNode>;

pub type OptionalMoveAssignBaseI32TupleI32 =
    OptionalMoveAssignBaseFalse<tuple<i32, i32, tuple_1_3>, OptionalMoveBaseI32TupleTuple>;

pub type OptionalMoveAssignBaseI32TupleBool = OptionalMoveAssignBaseFalse<
    TupleI32I32U8Allocator,
    __optional_move_base<TupleI32I32U8Allocator, __optional_destruct_base<TupleI32I32U8Allocator>>,
>;

pub type OptionalMoveAssignBaseI32TupleU8 = OptionalMoveAssignBaseFalse<
    TupleI32I32U8,
    __optional_move_base<TupleI32I32U8, __optional_destruct_base<TupleI32I32U8>>,
>;

pub type OptionalMoveAssignBaseI32Tuple =
    OptionalMoveAssignBaseFalse<tuple_1_3, OptionalMoveBaseTrue<tuple_1_3, __optional_copy_base<tuple_1_3>>>;

pub type OptionalMoveAssignBaseI32Array =
    OptionalMoveAssignBaseFalse<TupleArray<array<i32, 4>>, OptionalMoveBaseI32TupleArray>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseCopyableAnyListTuple = OptionalMoveAssignBaseFalse<
    TupleList<list<CopyableAny, allocator<CopyableAny>>>,
    OptionalMoveBaseCopyableAnyListTuple,
>;

pub type OptionalMoveAssignBaseI32ListTuple =
    OptionalMoveAssignBaseFalse<TupleListList<list<i32, allocator<i32>>>, OptionalMoveBaseI32TupleList>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseU8TupleList = OptionalMoveAssignBaseFalse<
    TupleU8ListTupleU8,
    __optional_move_base<TupleU8ListTupleU8, __optional_destruct_base<TupleU8ListTupleU8>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseStringTupleList = OptionalMoveAssignBaseFalse<
    TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
    OptionalMoveBaseStringTuple,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseElementOfImplCorpusTypeVariant_2 = OptionalMoveAssignBaseFalse<
    TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>,
    OptionalMoveBaseElementOfImplCorpusTypeVariantList_2,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseTupleList = OptionalMoveAssignBaseFalse<
    TupleVariant,
    __optional_move_base<TupleVariant, __optional_destruct_base<TupleVariant>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseTupleVariantVariant = OptionalMoveAssignBaseFalse<
    TupleList<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>,
    OptionalMoveBaseTupleVariant,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseU8TupleList_2 = OptionalMoveAssignBaseFalse<
    TupleU8ListU8,
    __optional_move_base<TupleU8ListU8, __optional_destruct_base<TupleU8ListU8>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseVariantList = OptionalMoveAssignBaseFalse<
    TupleList<list<VariantVariant, allocator<VariantVariant>>>,
    OptionalMoveBaseVariantList,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseStringTupleCopyableAny = OptionalMoveAssignBaseFalse<
    TupleStringBasicStringCopyableAny,
    __optional_move_base<
        TupleStringBasicStringCopyableAny,
        __optional_destruct_base<TupleStringBasicStringCopyableAny>,
    >,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseStringTupleString = OptionalMoveAssignBaseFalse<
    TupleStringBasicStringString,
    __optional_move_base<TupleStringBasicStringString, __optional_destruct_base<TupleStringBasicStringString>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseStringTupleI8 = OptionalMoveAssignBaseFalse<
    TupleStringBasicStringI8,
    __optional_move_base<TupleStringBasicStringI8, __optional_destruct_base<TupleStringBasicStringI8>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseCopyableAnyTupleTuple = OptionalMoveAssignBaseFalse<
    TupleCopyableAnyTupleCopyableAny,
    __optional_move_base<TupleCopyableAnyTupleCopyableAny, __optional_destruct_base<TupleCopyableAnyTupleCopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseU8TupleTuple = OptionalMoveAssignBaseFalse<
    TupleU8Tuple,
    __optional_move_base<TupleU8Tuple, __optional_destruct_base<TupleU8Tuple>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseElementOfImplCorpusTypeVariantTuple = OptionalMoveAssignBaseFalse<
    TupleElementOfImplCorpusTypeTuple,
    OptionalMoveBaseTrue<TupleElementOfImplCorpusTypeTuple, __optional_copy_base<TupleElementOfImplCorpusTypeTuple>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseI8Tuple_2 = OptionalMoveAssignBaseFalse<
    TupleI8Variant,
    OptionalMoveBaseTrue<TupleI8Variant, __optional_copy_base<TupleI8Variant>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseElementOfImplCorpusTypeTuple_2 = OptionalMoveAssignBaseFalse<
    crate::lib::tuple::TupleElementOfImplCorpusTypeVariant,
    OptionalMoveBaseTrue<
        crate::lib::tuple::TupleElementOfImplCorpusTypeVariant,
        __optional_copy_base<crate::lib::tuple::TupleElementOfImplCorpusTypeVariant>,
    >,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseElementOfImplCorpusTypeVariant_3 = OptionalMoveAssignBaseFalse<
    TupleElementOfImplCorpusTypeVariant,
    OptionalMoveBaseTrue<
        TupleElementOfImplCorpusTypeVariant,
        __optional_copy_base<TupleElementOfImplCorpusTypeVariant>,
    >,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseTupleVariantList_2 = OptionalMoveAssignBaseFalse<
    TupleElementOfImplCorpusTypeVariantList,
    __optional_move_base<
        TupleElementOfImplCorpusTypeVariantList,
        __optional_destruct_base<TupleElementOfImplCorpusTypeVariantList>,
    >,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseElementOfImplCorpusTypeVariant_4 = OptionalMoveAssignBaseFalse<
    TupleElementOfImplCorpusTypeVariantVariant,
    OptionalMoveBaseTrue<
        TupleElementOfImplCorpusTypeVariantVariant,
        __optional_copy_base<TupleElementOfImplCorpusTypeVariantVariant>,
    >,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseFlagTuple = OptionalMoveAssignBaseFalse<
    TupleFlagVariant,
    OptionalMoveBaseTrue<TupleFlagVariant, __optional_copy_base<TupleFlagVariant>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseI32VectorTuple = OptionalMoveAssignBaseFalse<
    TupleI32VectorI32,
    __optional_move_base<TupleI32VectorI32, __optional_destruct_base<TupleI32VectorI32>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseU8Tuple = OptionalMoveAssignBaseFalse<
    TupleU8ElementOfImplCorpusType,
    OptionalMoveBaseTrue<TupleU8ElementOfImplCorpusType, __optional_copy_base<TupleU8ElementOfImplCorpusType>>,
>;

pub type OptionalMoveAssignBaseU32Tuple =
    OptionalMoveAssignBaseFalse<tuple_1_5, OptionalMoveBaseTrue<tuple_1_5, __optional_copy_base<tuple_1_5>>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveAssignBaseUsizeTuple = OptionalMoveAssignBaseFalse<
    TupleUsizeString,
    __optional_move_base<TupleUsizeString, __optional_destruct_base<TupleUsizeString>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseObject = OptionalMoveAssignBaseFalse<
    TupleObjectWord32V,
    OptionalMoveBaseTrue<TupleObjectWord32V, __optional_copy_base<TupleObjectWord32V>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseDuration =
    OptionalMoveAssignBaseFalse<unique_ptr<Duration, default_delete<Duration>>, OptionalMoveBaseDuration>;

impl<T: Copy>
    OptionalMoveAssignBaseFalse<
        unique_ptr<T, default_delete<T>>,
        __optional_move_base<
            unique_ptr<T, default_delete<T>>,
            __optional_destruct_base<unique_ptr<T, default_delete<T>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        T: OperatorDelete,
    {
        OptionalCopyAssignBaseFalse::<
            unique_ptr<T, default_delete<T>>,
            __optional_move_base<
                unique_ptr<T, default_delete<T>>,
                __optional_destruct_base<unique_ptr<T, default_delete<T>>>,
            >,
        >::destroy_2(
            this as *mut OptionalCopyAssignBaseFalse<
                unique_ptr<T, default_delete<T>>,
                __optional_move_base<
                    unique_ptr<T, default_delete<T>>,
                    __optional_destruct_base<unique_ptr<T, default_delete<T>>>,
                >,
            >,
        );
    }
}

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseInstant =
    OptionalMoveAssignBaseFalse<unique_ptr<Instant, default_delete<Instant>>, OptionalMoveBaseInstant>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseParsedDate =
    OptionalMoveAssignBaseFalse<unique_ptr<ParsedDate, default_delete<ParsedDate>>, OptionalMoveBaseParsedDate>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseParsedDateTime = OptionalMoveAssignBaseFalse<
    unique_ptr<ParsedDateTime, default_delete<ParsedDateTime>>,
    OptionalMoveBaseParsedDateTime,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseParsedZonedDateTime = OptionalMoveAssignBaseFalse<
    unique_ptr<ParsedZonedDateTime, default_delete<ParsedZonedDateTime>>,
    OptionalMoveBaseParsedZonedDateTime,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBasePlainDate =
    OptionalMoveAssignBaseFalse<unique_ptr<PlainDate, default_delete<PlainDate>>, OptionalMoveBasePlainDate>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBasePlainDateTime = OptionalMoveAssignBaseFalse<
    unique_ptr<PlainDateTime, default_delete<PlainDateTime>>,
    OptionalMoveBasePlainDateTime,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBasePlainMonthDay = OptionalMoveAssignBaseFalse<
    unique_ptr<PlainMonthDay, default_delete<PlainMonthDay>>,
    OptionalMoveBasePlainMonthDay,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBasePlainTime =
    OptionalMoveAssignBaseFalse<unique_ptr<PlainTime, default_delete<PlainTime>>, OptionalMoveBasePlainTime>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBasePlainYearMonth = OptionalMoveAssignBaseFalse<
    unique_ptr<PlainYearMonth, default_delete<PlainYearMonth>>,
    OptionalMoveBasePlainYearMonth,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseProvider =
    OptionalMoveAssignBaseFalse<unique_ptr<Provider, default_delete<Provider>>, OptionalMoveBaseProvider>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseZonedDateTime = OptionalMoveAssignBaseFalse<
    unique_ptr<ZonedDateTime, default_delete<ZonedDateTime>>,
    OptionalMoveBaseZonedDateTime,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseCopyableAnyVariant = OptionalMoveAssignBaseFalse<
    VariantCopyableAny,
    __optional_move_base<VariantCopyableAny, __optional_destruct_base<VariantCopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseElementOfImplCorpusTypeVariantI8U8 = OptionalMoveAssignBaseFalse<
    VariantI8TupleU8,
    __optional_move_base<VariantI8TupleU8, __optional_destruct_base<VariantI8TupleU8>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseElementOfImplCorpusTypeVariantI8U16 = OptionalMoveAssignBaseFalse<
    VariantI8TupleU16,
    __optional_move_base<VariantI8TupleU16, __optional_destruct_base<VariantI8TupleU16>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseElementOfImplCorpusTypeVariantVariant = OptionalMoveAssignBaseFalse<
    VariantElementOfImplCorpusType,
    __optional_move_base<VariantElementOfImplCorpusType, __optional_destruct_base<VariantElementOfImplCorpusType>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseList = OptionalMoveAssignBaseFalse<
    VariantVariant,
    __optional_move_base<VariantVariant, __optional_destruct_base<VariantVariant>>,
>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveAssignBaseTypeVector =
    OptionalMoveAssignBaseFalse<TypeVector, __optional_move_base<TypeVector, __optional_destruct_base<TypeVector>>>;

impl<T: Copy>
    OptionalMoveAssignBaseFalse<
        vector<T, allocator<T>>,
        __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
    >
{
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self) {
        OptionalCopyAssignBaseFalse::<
            vector<T, allocator<T>>,
            __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
        >::destroy_2(
            this as *mut OptionalCopyAssignBaseFalse<
                vector<T, allocator<T>>,
                __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
            >,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with_in_place_t_in_place_t_vector_ref(p1: in_place_t, p2: *mut vector<T, allocator<T>>) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    {
        Self { base: OptionalCopyAssignBaseFalse::with_in_place_t_in_place_t_vector_ref(p1, p2), _of: PhantomData }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with_in_place_t_in_place_t_vector(p1: in_place_t, p2: *const vector<T, allocator<T>>) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    {
        Self { base: OptionalCopyAssignBaseFalse::with_in_place_t_in_place_t_vector(p1, p2), _of: PhantomData }
    }
}

pub type OptionalMoveAssignBaseF64Vector =
    OptionalMoveAssignBaseFalse<vector<f64, allocator<f64>>, OptionalMoveBaseF64>;

pub type OptionalMoveAssignBaseF32 = OptionalMoveAssignBaseFalse<vector<f32, allocator<f32>>, OptionalMoveBaseF32>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseRegexpDFAEdge =
    OptionalMoveAssignBaseFalse<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>, OptionalMoveBaseRegexpDFAEdge>;

pub type OptionalMoveAssignBaseI32Vector =
    OptionalMoveAssignBaseFalse<vector<i32, allocator<i32>>, OptionalMoveBaseI32Vector>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseFnPair =
    OptionalMoveAssignBaseFalse<VectorFn_3, __optional_move_base<VectorFn_3, __optional_destruct_base<VectorFn_3>>>;

pub type OptionalMoveAssignBaseStringVector =
    OptionalMoveAssignBaseFalse<vector<string, allocator<string>>, OptionalMoveBaseStringVector>;

pub type OptionalMoveAssignBaseU8Vector =
    OptionalMoveAssignBaseFalse<vector<u8, allocator<u8>>, OptionalMoveBaseU8Vector>;

pub type OptionalMoveAssignBaseU32Vector =
    OptionalMoveAssignBaseFalse<vector<u32, allocator<u32>>, OptionalMoveBaseU32Vector>;

pub type OptionalMoveAssignBaseUsizeVector =
    OptionalMoveAssignBaseFalse<vector<usize, allocator<usize>>, OptionalMoveBaseUsizeVector_2>;

pub type OptionalMoveAssignBaseU16 =
    OptionalMoveAssignBaseFalse<vector<u16, allocator<u16>>, OptionalMoveBaseU16Vector>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveAssignBaseTypeConstraint =
    OptionalMoveAssignBaseFalse<vector<TypeConstraint, allocator<TypeConstraint>>, OptionalMoveBaseTypeConstraint>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveAssignBaseTypeExpression = OptionalMoveAssignBaseFalse<
    vector<*mut TypeExpression, allocator<*mut TypeExpression>>,
    OptionalMoveBaseTypeExpression,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseOwnedRelativeTo = OptionalMoveAssignBaseFalse<
    OwnedRelativeTo,
    __optional_move_base<OwnedRelativeTo, __optional_destruct_base<OwnedRelativeTo>>,
>;

#[cfg(feature = "cctest")]
pub type OptionalMoveAssignBaseBackupIncumbentScope = OptionalMoveAssignBaseFalse<
    BackupIncumbentScope,
    __optional_move_base<BackupIncumbentScope, __optional_destruct_base<BackupIncumbentScope>>,
>;

#[cfg(feature = "shell")]
pub type OptionalMoveAssignBaseContextScope = OptionalMoveAssignBaseFalse<
    ContextScope,
    __optional_move_base<ContextScope, __optional_destruct_base<ContextScope>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseIsolateWrapper = OptionalMoveAssignBaseFalse<
    IsolateWrapper,
    __optional_move_base<IsolateWrapper, __optional_destruct_base<IsolateWrapper>>,
>;

#[cfg(feature = "testing")]
pub type OptionalMoveAssignBaseLocker =
    OptionalMoveAssignBaseFalse<Locker, __optional_move_base<Locker, __optional_destruct_base<Locker>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseMicrotasksScope = OptionalMoveAssignBaseFalse<
    MicrotasksScope,
    __optional_move_base<MicrotasksScope, __optional_destruct_base<MicrotasksScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseScriptOrigin =
    OptionalMoveAssignBaseFalse<ScriptOrigin, OptionalMoveBaseTrue<ScriptOrigin, __optional_copy_base<ScriptOrigin>>>;

#[cfg(feature = "shell")]
pub type OptionalMoveAssignBaseSharedValueConveyor = OptionalMoveAssignBaseFalse<
    SharedValueConveyor,
    __optional_move_base<SharedValueConveyor, __optional_destruct_base<SharedValueConveyor>>,
>;

#[cfg(feature = "shell")]
pub type OptionalMoveAssignBaseUtf8Value =
    OptionalMoveAssignBaseFalse<Utf8Value, __optional_move_base<Utf8Value, __optional_destruct_base<Utf8Value>>>;

#[cfg(feature = "cctest")]
pub type OptionalMoveAssignBaseTryCatch =
    OptionalMoveAssignBaseFalse<TryCatch, __optional_move_base<TryCatch, __optional_destruct_base<TryCatch>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseFnFunctionRef = OptionalMoveAssignBaseFalse<
    FunctionRef<unsafe fn(usize, *mut ValueNode) -> ReduceResult>,
    OptionalMoveBaseFnFunctionRef,
>;

#[cfg(feature = "v8")]
impl<T: Copy>
    OptionalMoveAssignBaseFalse<
        FunctionRef<T>,
        OptionalMoveBaseTrue<FunctionRef<T>, __optional_copy_base<FunctionRef<T>>>,
    >
{
    #[inline]
    pub unsafe fn with_in_place_t_in_place_t_try_reduce_array_map_closure<U: Copy>(p1: in_place_t, p2: *mut U) -> Self
    where
        function_ref::FunctionRef<T>: function_ref::New<*const U, *const U>,
    {
        Self {
            base: OptionalCopyAssignBaseFalse::<
                FunctionRef<T>,
                OptionalMoveBaseTrue<FunctionRef<T>, __optional_copy_base<FunctionRef<T>>>,
            >::with_in_place_t_in_place_t_try_reduce_array_map_closure::<U>(p1, p2),
            _of: PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseFnFunctionRef_2 = OptionalMoveAssignBaseFalse<
    FunctionRef<unsafe fn(usize, *mut ValueNode, *mut ValueNode) -> ReduceResult>,
    OptionalMoveBaseFnFunctionRef_2,
>;

pub type OptionalMoveAssignBaseMutexGuard =
    OptionalMoveAssignBaseFalse<MutexGuard, __optional_move_base<MutexGuard, __optional_destruct_base<MutexGuard>>>;

pub type OptionalMoveAssignBaseRecursiveMutexGuard = OptionalMoveAssignBaseFalse<
    RecursiveMutexGuard,
    __optional_move_base<RecursiveMutexGuard, __optional_destruct_base<RecursiveMutexGuard>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseSideEffectCheckScope = OptionalMoveAssignBaseFalse<
    SideEffectCheckScope,
    __optional_move_base<SideEffectCheckScope, __optional_destruct_base<SideEffectCheckScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseSweepingOnMutatorThreadForGlobalHandlesScope = OptionalMoveAssignBaseFalse<
    SweepingOnMutatorThreadForGlobalHandlesScope,
    __optional_move_base<
        SweepingOnMutatorThreadForGlobalHandlesScope,
        __optional_destruct_base<SweepingOnMutatorThreadForGlobalHandlesScope>,
    >,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseWeakProcessingForGlobalHandlesScope = OptionalMoveAssignBaseFalse<
    WeakProcessingForGlobalHandlesScope,
    __optional_move_base<
        WeakProcessingForGlobalHandlesScope,
        __optional_destruct_base<WeakProcessingForGlobalHandlesScope>,
    >,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseAllocationCounter = OptionalMoveAssignBaseFalse<
    AllocationCounter,
    __optional_move_base<AllocationCounter, __optional_destruct_base<AllocationCounter>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseAllowReindexScope = OptionalMoveAssignBaseFalse<
    AllowReindexScope,
    __optional_move_base<AllowReindexScope, __optional_destruct_base<AllowReindexScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseBitVector =
    OptionalMoveAssignBaseFalse<BitVector, __optional_move_base<BitVector, OptionalDestructBaseTrue<BitVector>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseCFunctionWithSignature = OptionalMoveAssignBaseFalse<
    CFunctionWithSignature,
    OptionalMoveBaseTrue<CFunctionWithSignature, __optional_copy_base<CFunctionWithSignature>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseHeritageParsingScope = OptionalMoveAssignBaseFalse<
    HeritageParsingScope,
    __optional_move_base<HeritageParsingScope, __optional_destruct_base<HeritageParsingScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseCompactionSpace = OptionalMoveAssignBaseFalse<
    CompactionSpace,
    __optional_move_base<CompactionSpace, __optional_destruct_base<CompactionSpace>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseCpuFeatureScope = OptionalMoveAssignBaseFalse<
    CpuFeatureScope,
    __optional_move_base<CpuFeatureScope, __optional_destruct_base<CpuFeatureScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseDisableTemporaryObjectTracking = OptionalMoveAssignBaseFalse<
    DisableTemporaryObjectTracking,
    __optional_move_base<DisableTemporaryObjectTracking, __optional_destruct_base<DisableTemporaryObjectTracking>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseDisallowJavascriptExecution = OptionalMoveAssignBaseFalse<
    DisallowJavascriptExecution,
    __optional_move_base<DisallowJavascriptExecution, __optional_destruct_base<DisallowJavascriptExecution>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseDisallowSideEffectsInInterruptHandler = OptionalMoveAssignBaseFalse<
    DisallowSideEffectsInInterruptHandler,
    __optional_move_base<
        DisallowSideEffectsInInterruptHandler,
        __optional_destruct_base<DisallowSideEffectsInInterruptHandler>,
    >,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseEmbedderStackStateScope = OptionalMoveAssignBaseFalse<
    EmbedderStackStateScope,
    __optional_move_base<EmbedderStackStateScope, __optional_destruct_base<EmbedderStackStateScope>>,
>;

#[cfg(feature = "cctest")]
pub type OptionalMoveAssignBaseEntrySourceLocation = OptionalMoveAssignBaseFalse<
    EntrySourceLocation,
    OptionalMoveBaseTrue<EntrySourceLocation, __optional_copy_base<EntrySourceLocation>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseFeedbackNexus = OptionalMoveAssignBaseFalse<
    FeedbackNexus,
    OptionalMoveBaseTrue<FeedbackNexus, __optional_copy_base<FeedbackNexus>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseGlobalSafepointScope = OptionalMoveAssignBaseFalse<
    GlobalSafepointScope,
    __optional_move_base<GlobalSafepointScope, __optional_destruct_base<GlobalSafepointScope>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseHandleScope =
    OptionalMoveAssignBaseFalse<HandleScope, __optional_move_base<HandleScope, __optional_destruct_base<HandleScope>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseHandlerTable =
    OptionalMoveAssignBaseFalse<HandlerTable, OptionalMoveBaseTrue<HandlerTable, __optional_copy_base<HandlerTable>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseIgnoreLocalGCRequests = OptionalMoveAssignBaseFalse<
    IgnoreLocalGCRequests,
    __optional_move_base<IgnoreLocalGCRequests, __optional_destruct_base<IgnoreLocalGCRequests>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseExceptionScope = OptionalMoveAssignBaseFalse<
    ExceptionScope,
    __optional_move_base<ExceptionScope, __optional_destruct_base<ExceptionScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseIsolateSafepointScope = OptionalMoveAssignBaseFalse<
    IsolateSafepointScope,
    __optional_move_base<IsolateSafepointScope, __optional_destruct_base<IsolateSafepointScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseLinearAreaOriginalData = OptionalMoveAssignBaseFalse<
    LinearAreaOriginalData,
    __optional_move_base<LinearAreaOriginalData, __optional_destruct_base<LinearAreaOriginalData>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseMainAllocator = OptionalMoveAssignBaseFalse<
    MainAllocator,
    __optional_move_base<MainAllocator, __optional_destruct_base<MainAllocator>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseMarkingWorklistsLocal = OptionalMoveAssignBaseFalse<
    MarkingWorklistsLocal,
    __optional_move_base<MarkingWorklistsLocal, __optional_destruct_base<MarkingWorklistsLocal>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseMemoryChunkAllocationResult = OptionalMoveAssignBaseFalse<
    MemoryChunkAllocationResult,
    __optional_move_base<MemoryChunkAllocationResult, __optional_destruct_base<MemoryChunkAllocationResult>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBasePooledVirtualMemory = OptionalMoveAssignBaseFalse<
    PooledVirtualMemory,
    __optional_move_base<PooledVirtualMemory, __optional_destruct_base<PooledVirtualMemory>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseOFStream =
    OptionalMoveAssignBaseFalse<OFStream, __optional_move_base<OFStream, __optional_destruct_base<OFStream>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseOptionalTimedHistogramScope = OptionalMoveAssignBaseFalse<
    counters_scopes::OptionalTimedHistogramScope,
    __optional_move_base<
        counters_scopes::OptionalTimedHistogramScope,
        __optional_destruct_base<counters_scopes::OptionalTimedHistogramScope>,
    >,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseParkedMutexGuard = OptionalMoveAssignBaseFalse<
    ParkedMutexGuard,
    __optional_move_base<ParkedMutexGuard, __optional_destruct_base<ParkedMutexGuard>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBasePersistentHandlesScope = OptionalMoveAssignBaseFalse<
    PersistentHandlesScope,
    __optional_move_base<PersistentHandlesScope, __optional_destruct_base<PersistentHandlesScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBasePooledPage =
    OptionalMoveAssignBaseFalse<PooledPage, __optional_move_base<PooledPage, __optional_destruct_base<PooledPage>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseProfilingMigrationObserver = OptionalMoveAssignBaseFalse<
    ProfilingMigrationObserver,
    __optional_move_base<ProfilingMigrationObserver, __optional_destruct_base<ProfilingMigrationObserver>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseRwxMemoryWriteScope = OptionalMoveAssignBaseFalse<
    RwxMemoryWriteScope,
    __optional_move_base<RwxMemoryWriteScope, __optional_destruct_base<RwxMemoryWriteScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseSafepointScope = OptionalMoveAssignBaseFalse<
    SafepointScope,
    __optional_move_base<SafepointScope, __optional_destruct_base<SafepointScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseScriptDetails = OptionalMoveAssignBaseFalse<
    ScriptDetails,
    OptionalMoveBaseTrue<ScriptDetails, __optional_copy_base<ScriptDetails>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseSegmentBase = OptionalMoveAssignBaseFalse<
    SegmentedTableBaseSegmentBase,
    OptionalMoveBaseTrue<SegmentedTableBaseSegmentBase, __optional_copy_base<SegmentedTableBaseSegmentBase>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseSetCurrentIsolateScope = OptionalMoveAssignBaseFalse<
    SetCurrentIsolateScope,
    __optional_move_base<SetCurrentIsolateScope, __optional_destruct_base<SetCurrentIsolateScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseSharedObjectConditionalSafePublishGuard = OptionalMoveAssignBaseFalse<
    SharedObjectConditionalSafePublishGuard,
    __optional_move_base<
        SharedObjectConditionalSafePublishGuard,
        __optional_destruct_base<SharedObjectConditionalSafePublishGuard>,
    >,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseStdoutStream = OptionalMoveAssignBaseFalse<
    StdoutStream,
    __optional_move_base<StdoutStream, __optional_destruct_base<StdoutStream>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseFlatContent =
    OptionalMoveAssignBaseFalse<FlatContent, __optional_move_base<FlatContent, __optional_destruct_base<FlatContent>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseSuppressDebug = OptionalMoveAssignBaseFalse<
    SuppressDebug,
    __optional_move_base<SuppressDebug, __optional_destruct_base<SuppressDebug>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseJitPageReference = OptionalMoveAssignBaseFalse<
    JitPageReference,
    __optional_move_base<JitPageReference, __optional_destruct_base<JitPageReference>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseTimedHistogramScope = OptionalMoveAssignBaseFalse<
    TimedHistogramScope,
    __optional_move_base<TimedHistogramScope, __optional_destruct_base<TimedHistogramScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseUnparkedScope = OptionalMoveAssignBaseFalse<
    UnparkedScope,
    __optional_move_base<UnparkedScope, __optional_destruct_base<UnparkedScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseVirtualMemory = OptionalMoveAssignBaseFalse<
    VirtualMemory,
    __optional_move_base<VirtualMemory, __optional_destruct_base<VirtualMemory>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseZone =
    OptionalMoveAssignBaseFalse<Zone, __optional_move_base<Zone, __optional_destruct_base<Zone>>>;

#[cfg(feature = "v8")]
impl OptionalMoveAssignBaseZone {
    #[inline]
    pub unsafe fn construct_with_in_place_t_accounting_allocator<const N: usize>(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut AccountingAllocator,
        p3: *const [i8; N],
    ) {
        OptionalCopyAssignBaseZone::construct_with_in_place_t_accounting_allocator(
            this as *mut OptionalCopyAssignBaseZone,
            p1,
            p2,
            p3,
        );
    }
}

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseVariable =
    OptionalMoveAssignBaseFalse<ZoneVector<pair<Variable, OpIndex>>, OptionalMoveBaseVariable>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseBytecodeOffsetIterator = OptionalMoveAssignBaseFalse<
    BytecodeOffsetIterator,
    __optional_move_base<BytecodeOffsetIterator, __optional_destruct_base<BytecodeOffsetIterator>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseBitfieldCheck = OptionalMoveAssignBaseFalse<
    BitfieldCheck,
    OptionalMoveBaseTrue<BitfieldCheck, __optional_copy_base<BitfieldCheck>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseTFDataAndPipeline = OptionalMoveAssignBaseFalse<
    TFDataAndPipeline,
    __optional_move_base<TFDataAndPipeline, __optional_destruct_base<TFDataAndPipeline>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseElementAccessInfo = OptionalMoveAssignBaseFalse<
    ElementAccessInfo,
    __optional_move_base<ElementAccessInfo, __optional_destruct_base<ElementAccessInfo>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseNodeOriginTable = OptionalMoveAssignBaseFalse<
    NodeOriginTable,
    __optional_move_base<NodeOriginTable, __optional_destruct_base<NodeOriginTable>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBasePipelineState = OptionalMoveAssignBaseFalse<
    PipelineState,
    __optional_move_base<PipelineState, __optional_destruct_base<PipelineState>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseMemoryAnalyzer = OptionalMoveAssignBaseFalse<
    MemoryAnalyzer,
    __optional_move_base<MemoryAnalyzer, __optional_destruct_base<MemoryAnalyzer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBasePipelineData = OptionalMoveAssignBaseFalse<
    PipelineData,
    __optional_move_base<PipelineData, __optional_destruct_base<PipelineData>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseUseMap =
    OptionalMoveAssignBaseFalse<UseMap, __optional_move_base<UseMap, __optional_destruct_base<UseMap>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseBitfieldCheck_2 = OptionalMoveAssignBaseFalse<
    machine_optimization_reducer::BitfieldCheck,
    OptionalMoveBaseTrue<
        machine_optimization_reducer::BitfieldCheck,
        __optional_copy_base<machine_optimization_reducer::BitfieldCheck>,
    >,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseCodegenComponent = OptionalMoveAssignBaseFalse<
    CodegenComponent,
    __optional_move_base<CodegenComponent, __optional_destruct_base<CodegenComponent>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseGraphComponent = OptionalMoveAssignBaseFalse<
    GraphComponent,
    __optional_move_base<GraphComponent, __optional_destruct_base<GraphComponent>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseInstructionComponent = OptionalMoveAssignBaseFalse<
    InstructionComponent,
    __optional_move_base<InstructionComponent, __optional_destruct_base<InstructionComponent>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseRegisterComponent = OptionalMoveAssignBaseFalse<
    RegisterComponent,
    __optional_move_base<RegisterComponent, __optional_destruct_base<RegisterComponent>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseContextScope_2 = OptionalMoveAssignBaseFalse<
    BytecodeGeneratorContextScope,
    __optional_move_base<BytecodeGeneratorContextScope, __optional_destruct_base<BytecodeGeneratorContextScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseCurrentScope = OptionalMoveAssignBaseFalse<
    BytecodeGeneratorCurrentScope,
    __optional_move_base<BytecodeGeneratorCurrentScope, __optional_destruct_base<BytecodeGeneratorCurrentScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseHoleCheckElisionScope = OptionalMoveAssignBaseFalse<
    HoleCheckElisionScope,
    __optional_move_base<HoleCheckElisionScope, __optional_destruct_base<HoleCheckElisionScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseLoopInvariantPropertyFilter = OptionalMoveAssignBaseFalse<
    LoopInvariantPropertyFilter,
    OptionalMoveBaseTrue<LoopInvariantPropertyFilter, __optional_copy_base<LoopInvariantPropertyFilter>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseBasicBlockRef = OptionalMoveAssignBaseFalse<
    BasicBlockRef,
    __optional_move_base<BasicBlockRef, OptionalDestructBaseTrue<BasicBlockRef>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseMaglevGraphLabellerScope = OptionalMoveAssignBaseFalse<
    MaglevGraphLabellerScope,
    __optional_move_base<MaglevGraphLabellerScope, __optional_destruct_base<MaglevGraphLabellerScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseLoopInfo = OptionalMoveAssignBaseFalse<
    MaglevLoopPeelerLoopInfo,
    __optional_move_base<MaglevLoopPeelerLoopInfo, __optional_destruct_base<MaglevLoopPeelerLoopInfo>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseOpProperties =
    OptionalMoveAssignBaseFalse<OpProperties, OptionalMoveBaseTrue<OpProperties, __optional_copy_base<OpProperties>>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveAssignBaseAnnotationParameter = OptionalMoveAssignBaseFalse<
    AnnotationParameter,
    __optional_move_base<AnnotationParameter, __optional_destruct_base<AnnotationParameter>>,
>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveAssignBaseBitField =
    OptionalMoveAssignBaseFalse<BitField, __optional_move_base<BitField, __optional_destruct_base<BitField>>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveAssignBaseCfgAssembler = OptionalMoveAssignBaseFalse<
    CfgAssembler,
    __optional_move_base<CfgAssembler, __optional_destruct_base<CfgAssembler>>,
>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveAssignBaseImplicitParameters = OptionalMoveAssignBaseFalse<
    ImplicitParameters,
    __optional_move_base<ImplicitParameters, __optional_destruct_base<ImplicitParameters>>,
>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveAssignBaseLocationReference = OptionalMoveAssignBaseFalse<
    LocationReference,
    __optional_move_base<LocationReference, __optional_destruct_base<LocationReference>>,
>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveAssignBaseNameAndType =
    OptionalMoveAssignBaseFalse<NameAndType, __optional_move_base<NameAndType, __optional_destruct_base<NameAndType>>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveAssignBaseParseResult =
    OptionalMoveAssignBaseFalse<ParseResult, __optional_move_base<ParseResult, __optional_destruct_base<ParseResult>>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveAssignBaseSourceFileMap = OptionalMoveAssignBaseFalse<
    SourceFileMap,
    __optional_move_base<SourceFileMap, __optional_destruct_base<SourceFileMap>>,
>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveAssignBaseTorqueMessage = OptionalMoveAssignBaseFalse<
    TorqueMessage,
    __optional_move_base<TorqueMessage, __optional_destruct_base<TorqueMessage>>,
>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveAssignBaseVisitResult =
    OptionalMoveAssignBaseFalse<VisitResult, __optional_move_base<VisitResult, __optional_destruct_base<VisitResult>>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveAssignBaseIncludeGuardScope = OptionalMoveAssignBaseFalse<
    IncludeGuardScope,
    __optional_move_base<IncludeGuardScope, __optional_destruct_base<IncludeGuardScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseCompileLazyTimingScope = OptionalMoveAssignBaseFalse<
    CompileLazyTimingScope,
    __optional_move_base<CompileLazyTimingScope, __optional_destruct_base<CompileLazyTimingScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseTraceFunctionExit = OptionalMoveAssignBaseFalse<
    TraceFunctionExit,
    __optional_move_base<TraceFunctionExit, __optional_destruct_base<TraceFunctionExit>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseCodeSpaceWriteScope = OptionalMoveAssignBaseFalse<
    CodeSpaceWriteScope,
    __optional_move_base<CodeSpaceWriteScope, __optional_destruct_base<CodeSpaceWriteScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseCompilationEnv = OptionalMoveAssignBaseFalse<
    CompilationEnv,
    __optional_move_base<CompilationEnv, __optional_destruct_base<CompilationEnv>>,
>;

#[cfg(feature = "testing")]
pub type OptionalMoveAssignBaseWasmCompilationResult = OptionalMoveAssignBaseFalse<
    WasmCompilationResult,
    __optional_move_base<WasmCompilationResult, __optional_destruct_base<WasmCompilationResult>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseGeneratorRecursionScope = OptionalMoveAssignBaseFalse<
    GeneratorRecursionScope,
    __optional_move_base<GeneratorRecursionScope, __optional_destruct_base<GeneratorRecursionScope>>,
>;

#[cfg(feature = "testing")]
pub type OptionalMoveAssignBaseExecutionResult = OptionalMoveAssignBaseFalse<
    ExecutionResult,
    __optional_move_base<ExecutionResult, __optional_destruct_base<ExecutionResult>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseWasmModuleDecoded = OptionalMoveAssignBaseFalse<
    WasmModuleDecoded,
    OptionalMoveBaseTrue<WasmModuleDecoded, __optional_copy_base<WasmModuleDecoded>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseString16 =
    OptionalMoveAssignBaseFalse<String16, __optional_move_base<String16, __optional_destruct_base<String16>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseBinary =
    OptionalMoveAssignBaseFalse<Binary, __optional_move_base<Binary, __optional_destruct_base<Binary>>>;

impl<T: Copy, U: Copy>
    OptionalMoveAssignBaseFalse<pair<T, U>, OptionalMoveBaseTrue<pair<T, U>, __optional_copy_base<pair<T, U>>>>
{
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, __opt: *mut Self) -> *mut Self {
        __optional_storage_base::<pair<T, U>, OptionalDestructBaseTrue<pair<T, U>>>::__assign_from(
            &raw mut (*this).base.base.base.base,
            __opt,
        );
        this
    }
}

pub trait Assign: Sized {
    unsafe fn assign(this: *mut Self, __opt: *const Self) -> *mut Self;
}

#[cfg(feature = "unittests")]
impl<T: Copy> AssignMove
    for OptionalMoveAssignBaseFalse<
        DictionaryEntry<T>,
        __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
    >
where
    T: OpAssign<*mut T, (), (), ()> + Dtor<(), (), (), 0, 0, 0> + NewWithZone<*mut T, (), false, (), (), false>,
{
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, __opt: *mut Self) -> *mut Self {
        OptionalMoveAssignBaseFalse::<
            DictionaryEntry<T>,
            __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
        >::assign_move(this, __opt)
    }
}

rt::forward!(OptionalMoveAssignBaseStringBasicString as AssignMove: assign_move(this: *mut Self, __opt: *mut Self) -> *mut Self = Self::assign_move);
#[cfg(feature = "unittests")]
rt::forward!(OptionalMoveAssignBaseASTNode as AssignMove: assign_move(this: *mut Self, __opt: *mut Self) -> *mut Self = Self::assign_move_ast_node);

impl<T: Copy, U: Copy> AssignMove
    for OptionalMoveAssignBaseFalse<pair<T, U>, OptionalMoveBaseTrue<pair<T, U>, __optional_copy_base<pair<T, U>>>>
{
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, __opt: *mut Self) -> *mut Self {
        OptionalMoveAssignBaseFalse::<pair<T, U>, OptionalMoveBaseTrue<pair<T, U>, __optional_copy_base<pair<T, U>>>>::assign_move(this, __opt)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional<_Tp> {
    pub base: __optional_move_assign_base<_Tp>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_2<_Tp, T> {
    pub base: OptionalMoveAssignBaseFalse<_Tp, T>,
    pub _of: PhantomData<_Tp>,
}

pub type OptionalCord = optional_2<Cord, __optional_move_base<Cord, __optional_destruct_base<Cord>>>;

impl<_Tp: Copy> optional_2<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        _Tp: Dtor<(), (), (), 0, 0, 0>,
    {
        OptionalMoveAssignBaseFalse::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::destroy(
            this as *mut OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>,
        );
    }

    #[inline]
    pub unsafe fn destroy_2(this: *mut Self) {
        OptionalMoveAssignBaseFalse::destroy_3(
            this as *mut OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        OptionalMoveAssignBaseFalse::construct(
            this as *mut OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>,
        );
    }

    #[inline]
    pub unsafe fn construct_copy_optional(this: *mut Self, other: *const Self)
    where
        _Tp: NewWithZone<*const _Tp, (), false, (), (), false>,
    {
        OptionalMoveAssignBaseFalse::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::construct_copy(
            this as *mut OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>,
            other as *const OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>,
        );
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self)
    where
        _Tp: NewWithZone<*const _Tp, (), false, (), (), false>,
    {
        OptionalMoveAssignBaseFalse::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::construct_copy_optional_move_assign_base(this as *mut OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>, other as *const OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self)
    where
        _Tp: NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        OptionalMoveAssignBaseFalse::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::construct_move(
            this as *mut OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>,
            other as *mut OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>,
        );
    }

    #[inline]
    pub unsafe fn construct_move_optional_move_2(this: *mut Self, other: *mut Self)
    where
        _Tp: Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        OptionalMoveAssignBaseFalse::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::construct_move_optional_move_assign_base_move_2(this as *mut OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>, other as *mut OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>);
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn construct_move_optional_move(this: *mut Self, other: *mut Self)
    where
        _Tp: NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        OptionalMoveAssignBaseFalse::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::construct_move_optional_move_assign_base_move(this as *mut OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>, other as *mut OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>);
    }

    #[inline]
    pub unsafe fn construct_from_nullopt_t(this: *mut Self, p1: nullopt_t) {
        OptionalMoveAssignBaseFalse::construct(
            this as *mut OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>,
        );
    }

    #[inline]
    pub unsafe fn construct_from_value_ref(this: *mut Self, __v: *mut _Tp)
    where
        _Tp: Ctor<*const _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        OptionalMoveAssignBaseFalse::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::construct_with_in_place_t_in_place_t_ref(this as *mut OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>, IN_PLACE, __v);
    }

    #[inline]
    pub unsafe fn construct_from_value(this: *mut Self, __v: *mut _Tp)
    where
        _Tp: Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        OptionalMoveAssignBaseFalse::construct_with_in_place_t::<_Tp>(
            this as *mut OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>,
            IN_PLACE,
            __v,
        );
    }

    #[inline]
    pub unsafe fn from_value_ref(__v: *mut _Tp) -> Self
    where
        _Tp: NewWithZone<*const _Tp, (), false, (), (), false>,
    {
        Self { base: OptionalMoveAssignBaseFalse::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::with_in_place_t_in_place_t_ref(IN_PLACE, __v), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_value(__v: *mut _Tp) -> Self
    where
        _Tp: NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        Self { base: OptionalMoveAssignBaseFalse::with_in_place_t::<_, _Tp>(IN_PLACE, __v), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn construct_from_value_2<T: Copy>(this: *mut Self, __v: *mut T)
    where
        _Tp: ConstructWithGenJitOptimizeClosure<T>,
    {
        OptionalMoveAssignBaseFalse::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::construct_with_in_place_t_in_place_t::<T>(this as *mut OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>, IN_PLACE, __v);
    }

    #[inline]
    pub unsafe fn from_value_2(__v: *const _Tp) -> Self
    where
        _Tp: NewWithZone<*const _Tp, (), false, (), (), false>,
    {
        Self { base: OptionalMoveAssignBaseFalse::with_in_place_t::<_, *const _Tp>(IN_PLACE, __v), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: nullopt_t) -> *mut Self
    where
        _Tp: Dtor<(), (), (), 0, 0, 0>,
    {
        __optional_destruct_base::<_Tp>::reset(&raw mut (*this).base.base.base.base.base.base);
        this
    }

    #[inline]
    pub unsafe fn assign_2(this: *mut Self, p1: nullopt_t) -> *mut Self
    where
        _Tp: Dtor<(), (), (), 0, 0, 0>,
    {
        __optional_destruct_base::<_Tp>::reset(this as *mut __optional_destruct_base<_Tp>);
        this
    }

    /// LWG2756
    #[inline]
    pub unsafe fn assign_value<T: Copy>(this: *mut Self, __v: T) -> *mut Self
    where
        _Tp: OpAssign<T, (), (), ()> + NewWithZone<T, (), false, (), (), false>,
    {
        if __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::has_value(
            &raw const (*this).base.base.base.base.base,
        ) {
            <_Tp as OpAssign<T, (), (), ()>>::op_assign(
                __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get_mut(
                    &raw mut (*this).base.base.base.base.base,
                ),
                __v,
            );
        } else {
            __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__construct_with_arg::<T>(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn assign_value_2<T: Copy>(this: *mut Self, __v: T) -> *mut Self
    where
        _Tp: OpAssign<T, (), (), ()> + NewWithZone<T, (), false, (), (), false>,
    {
        if __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::has_value(
            &raw const (*this).base.base.base.base.base,
        ) {
            <_Tp as OpAssign<T, (), (), ()>>::op_assign(
                __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get_mut(
                    &raw mut (*this).base.base.base.base.base,
                ),
                __v,
            );
        } else {
            __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__construct_with_arg_2::<T>(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn assign_value_move_2(this: *mut Self, __v: *mut _Tp) -> *mut Self
    where
        _Tp: AssignMoveOperationStateLiveness + Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        if __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::has_value(
            &raw const (*this).base.base.base.base.base,
        ) {
            <_Tp as AssignMoveOperationStateLiveness>::assign_move(
                __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get_mut(
                    &raw mut (*this).base.base.base.base.base,
                ),
                __v,
            );
        } else {
            __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__construct(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn assign_value_move(this: *mut Self, __v: *mut _Tp) -> *mut Self
    where
        _Tp: OpAssign<*mut _Tp, (), (), ()> + Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        if __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::has_value(
            this as *const __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>,
        ) {
            <_Tp as OpAssign<*mut _Tp, (), (), ()>>::op_assign(
                __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get_mut(
                    this as *mut __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>,
                ),
                __v,
            );
        } else {
            __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__construct_with_arg_3::<*mut _Tp>(
                this as *mut __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>,
                __v,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn assign_value_ref(this: *mut Self, __v: *mut _Tp) -> *mut Self
    where
        _Tp: OpAssign<*const _Tp, (), (), ()> + NewWithZone<*const _Tp, (), false, (), (), false>,
    {
        if __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::has_value(
            &raw const (*this).base.base.base.base.base,
        ) {
            <_Tp as OpAssign<*const _Tp, (), (), ()>>::op_assign(
                __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get_mut(
                    &raw mut (*this).base.base.base.base.base,
                ),
                __v,
            );
        } else {
            __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__construct_with_arg_5::<_Tp>(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn assign_value_ref_2(this: *mut Self, __v: *mut _Tp) -> *mut Self
    where
        _Tp: OpAssign<*const _Tp, (), (), ()> + NewWithZone<*const _Tp, (), false, (), (), false>,
    {
        if __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::has_value(
            &raw const (*this).base.base.base.base.base,
        ) {
            <_Tp as OpAssign<*const _Tp, (), (), ()>>::op_assign(
                __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get_mut(
                    &raw mut (*this).base.base.base.base.base,
                ),
                __v,
            );
        } else {
            __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__construct_ref(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn emplace_2<_Args1: Copy, T: Copy>(this: *mut Self, __args: *const T, __args_2: *mut _Args1) -> *mut _Tp
    where
        *mut _Tp: memory::ConstructAt<T, _Args1, *const T, _Args1>,
        _Tp: Dtor<(), (), (), 0, 0, 0>,
    {
        __optional_destruct_base::<_Tp>::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__construct_with_2_args::<
            *const T,
            _Args1,
            T,
            _Args1,
        >(&raw mut (*this).base.base.base.base.base, *__args, *__args_2);
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn emplace(this: *mut Self, __args: *mut _Tp) -> *mut _Tp
    where
        _Tp: Dtor<(), (), (), 0, 0, 0> + NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        __optional_destruct_base::<_Tp>::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__construct_with_arg::<*mut _Tp>(
            &raw mut (*this).base.base.base.base.base,
            __args,
        );
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn emplace_0(this: *mut Self, __args: *mut _Tp) -> *mut _Tp
    where
        _Tp: Dtor<(), (), (), 0, 0, 0> + Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        __optional_destruct_base::<_Tp>::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__construct(
            &raw mut (*this).base.base.base.base.base,
            __args,
        );
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn emplace_with_2_args_2<_Args1: Copy, T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        __args: *mut T,
        __args_2: *mut U,
    ) -> *mut _Tp
    where
        _Tp: Dtor<(), (), (), 0, 0, 0>,
        *mut _Tp: memory::ConstructAt<T, U, *mut V, _Args1>,
    {
        __optional_destruct_base::<_Tp>::reset(this as *mut __optional_destruct_base<_Tp>);
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__construct_with_2_args::<*mut V, _Args1, T, U>(
            this as *mut __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>,
            *__args,
            *__args_2,
        );
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get_mut(
            this as *mut __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>,
        )
    }

    #[inline]
    pub unsafe fn emplace_with_arg_2<T: Copy>(this: *mut Self, __args: *mut *mut T) -> *mut _Tp
    where
        _Tp: Dtor<(), (), (), 0, 0, 0> + ConstructWithIsolate_2<T>,
    {
        __optional_destruct_base::<_Tp>::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__construct_with_arg_4::<T>(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn emplace_with_3_args<_Args1: Copy, _Args2: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        __args: *mut *mut T,
        __args_2: *mut U,
        __args_3: *mut V,
    ) -> *mut _Tp
    where
        __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>:
            ConstructWith3Args<*mut T, U, V, *mut W, _Args1, _Args2>,
        _Tp: Dtor<(), (), (), 0, 0, 0>,
    {
        __optional_destruct_base::<_Tp>::reset(&raw mut (*this).base.base.base.base.base.base);
        <__optional_storage_base<_Tp, __optional_destruct_base<_Tp>> as ConstructWith3Args<
            *mut T,
            U,
            V,
            *mut W,
            _Args1,
            _Args2,
        >>::__construct(&raw mut (*this).base.base.base.base.base, *__args, *__args_2, *__args_3);
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn emplace_with_arg<T: Copy>(this: *mut Self, __args: *mut *mut T) -> *mut _Tp
    where
        _Tp: Dtor<(), (), (), 0, 0, 0> + NewWithZone<*mut T, (), false, (), (), false>,
    {
        __optional_destruct_base::<_Tp>::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__construct_with_arg::<*mut T>(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn emplace_0_3(this: *mut Self) -> *mut _Tp
    where
        __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>: Construct,
        _Tp: Dtor<(), (), (), 0, 0, 0>,
    {
        __optional_destruct_base::<_Tp>::reset(this as *mut __optional_destruct_base<_Tp>);
        <__optional_storage_base<_Tp, __optional_destruct_base<_Tp>> as Construct>::__construct(
            this as *mut __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>,
        );
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get_mut(
            this as *mut __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>,
        )
    }

    #[inline]
    pub unsafe fn emplace_0_2(this: *mut Self) -> *mut _Tp
    where
        __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>: Construct,
        _Tp: Dtor<(), (), (), 0, 0, 0>,
    {
        __optional_destruct_base::<_Tp>::reset(&raw mut (*this).base.base.base.base.base.base);
        <__optional_storage_base<_Tp, __optional_destruct_base<_Tp>> as Construct>::__construct(
            &raw mut (*this).base.base.base.base.base,
        );
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn emplace_ref_0<T: Copy>(this: *mut Self, __args: *mut *mut T) -> *mut _Tp
    where
        _Tp: NewWithZone<*mut T, (), false, (), (), false>,
    {
        __optional_destruct_base::reset_2(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__construct_with_arg::<*mut T>(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn emplace_ptr<T: Copy, U: Copy>(this: *mut Self, __args: *mut *mut T, __args_2: *const U) -> *mut _Tp
    where
        _Tp: Dtor<(), (), (), 0, 0, 0>,
        *mut _Tp: memory::ConstructAt<*mut T, U, *mut T, *const U>,
    {
        __optional_destruct_base::<_Tp>::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__construct_with_2_args::<
            *mut T,
            *const U,
            *mut T,
            U,
        >(&raw mut (*this).base.base.base.base.base, *__args, *__args_2);
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_zone_stats_ref(this: *mut Self, __args: *mut *mut ZoneStats) -> *mut _Tp
    where
        _Tp: Dtor<(), (), (), 0, 0, 0> + NewWithZone<*mut ZoneStats, (), false, (), (), false>,
    {
        __optional_destruct_base::<_Tp>::reset(this as *mut __optional_destruct_base<_Tp>);
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__construct_with_arg::<*mut ZoneStats>(
            this as *mut __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>,
            *__args,
        );
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get_mut(
            this as *mut __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>,
        )
    }

    /// [optional.observe]
    #[inline]
    pub unsafe fn deref(this: *const Self) -> *const _Tp {
        rt::check!(__optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::has_value(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:499: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get(
            &raw const (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn deref_2(this: *const Self) -> *const _Tp {
        rt::check!(__optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::has_value(this as *const __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:499: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get(
            this as *const __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>,
        )
    }

    #[inline]
    pub unsafe fn deref_mut_2(this: *mut Self) -> *mut _Tp {
        rt::check!(__optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::has_value(this as *const __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get_mut(
            this as *mut __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>,
        )
    }

    #[inline]
    pub unsafe fn deref_mut(this: *mut Self) -> *mut _Tp {
        rt::check!(__optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::has_value(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn deref_move(this: *mut Self) -> *mut _Tp {
        rt::check!(__optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::has_value(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:509: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn deref_move_2(this: *mut Self) -> *mut _Tp {
        rt::check!(__optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::has_value(this as *const __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:509: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get_mut(
            this as *mut __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>,
        )
    }

    #[inline]
    pub unsafe fn arrow_2(this: *const Self) -> *const _Tp {
        rt::check!(__optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::has_value(this as *const __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:518: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get(
            this as *const __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>,
        )
    }

    #[inline]
    pub unsafe fn arrow_mut(this: *mut Self) -> *mut _Tp {
        rt::check!(__optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::has_value(this as *const __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:523: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get_mut(
            this as *mut __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>,
        )
    }

    #[inline]
    pub unsafe fn value_mut_2(this: *mut Self) -> *mut _Tp {
        if !__optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::has_value(
            this as *const __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>,
        ) {
            __throw_bad_optional_access_2();
        }
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get_mut(
            this as *mut __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>,
        )
    }

    #[inline]
    pub unsafe fn value_move(this: *mut Self) -> *mut _Tp {
        if !__optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::has_value(
            &raw const (*this).base.base.base.base.base,
        ) {
            __throw_bad_optional_access_2();
        }
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn to_bool_2(this: *const Self) -> bool {
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::has_value(
            this as *const __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>,
        )
    }

    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool {
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::has_value(
            &raw const (*this).base.base.base.base.base,
        )
    }
}

#[cfg(feature = "unittests")]
pub type OptionalStringFlatHashMap =
    optional_2<FlatHashMapString, __optional_move_base<FlatHashMapString, __optional_destruct_base<FlatHashMapString>>>;

pub type OptionalStream = optional_2<Stream, __optional_move_base<Stream, __optional_destruct_base<Stream>>>;

#[cfg(feature = "v8")]
pub type OptionalStackStartScope =
    optional_2<StackStartScope, __optional_move_base<StackStartScope, __optional_destruct_base<StackStartScope>>>;

#[cfg(feature = "v8")]
pub type OptionalSweptPageState =
    optional_2<SweptPageState, __optional_move_base<SweptPageState, __optional_destruct_base<SweptPageState>>>;

#[cfg(feature = "v8")]
pub type OptionalCheckedAllocationSampler = optional_2<
    CheckedAllocationSampler,
    __optional_move_base<CheckedAllocationSampler, __optional_destruct_base<CheckedAllocationSampler>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyableAny =
    optional_2<CopyableAny, __optional_move_base<CopyableAny, __optional_destruct_base<CopyableAny>>>;

#[cfg(feature = "unittests")]
pub type OptionalI32VectorDictionaryEntry =
    optional_2<DictionaryEntry<vector<i32, allocator<i32>>>, OptionalMoveBaseI32DictionaryEntry>;

#[cfg(feature = "unittests")]
pub type OptionalU8DictionaryEntry =
    optional_2<DictionaryEntry<vector<u8, allocator<u8>>>, OptionalMoveBaseU8DictionaryEntry>;

#[cfg(feature = "unittests")]
pub type OptionalU16DictionaryEntry =
    optional_2<DictionaryEntry<vector<u16, allocator<u16>>>, OptionalMoveBaseU16DictionaryEntry>;

#[cfg(feature = "unittests")]
pub type OptionalFuzzTestFuzzerImplInput = optional_2<
    FuzzTestFuzzerImplInput,
    __optional_move_base<FuzzTestFuzzerImplInput, __optional_destruct_base<FuzzTestFuzzerImplInput>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalASTNode = optional_2<ASTNode, __optional_move_base<ASTNode, __optional_destruct_base<ASTNode>>>;

#[cfg(feature = "unittests")]
pub type OptionalIRObject = optional_2<IRObject, __optional_move_base<IRObject, __optional_destruct_base<IRObject>>>;

pub type OptionalUnicodeString =
    optional_2<UnicodeString, __optional_move_base<UnicodeString, __optional_destruct_base<UnicodeString>>>;

#[cfg(feature = "v8")]
pub type OptionalI32Pair = optional<allocator<pair<i32, GapMoveTargets<Register>>>>;

#[cfg(feature = "v8")]
pub type OptionalI32Pair_2 = optional<allocator<pair<i32, GapMoveTargets<XMMRegister>>>>;

#[cfg(feature = "unittests")]
pub type OptionalFnFunction =
    optional_2<function<*mut vector<MapValueString, allocator<MapValueString>>>, OptionalMoveBaseFnFunction>;

#[cfg(not(feature = "libv8.so"))]
pub type OptionalFnFunction_2 =
    optional_2<function<*mut vector<SetI32Allocator, allocator<SetI32Allocator>>>, OptionalMoveBaseFnFunction_2>;

#[cfg(not(feature = "libv8.so"))]
pub type OptionalFnFunction_3 =
    optional_2<function<*mut vector<string, allocator<string>>>, OptionalMoveBaseFnFunction_3>;

#[cfg(feature = "v8")]
pub type OptionalFnFunction_4 = optional_2<
    function_7<*mut TaggedHeapObject, *mut CompressedObjectSlot, *mut TaggedHeapObject>,
    OptionalMoveBaseFnFunction_20,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyableAnyList =
    optional_2<list<CopyableAny, allocator<CopyableAny>>, OptionalMoveBaseCopyableAnyList>;

pub type OptionalElementOfImplCorpusTypeList =
    optional_2<list<ElementOfImplCorpusType, allocator<usize>>, OptionalMoveBaseElementOfImplCorpusTypeList>;

impl<T: Copy>
    optional_2<
        list<T, allocator<T>>,
        __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
    >
{
    #[inline]
    pub unsafe fn destroy_3(this: *mut Self) {
        OptionalMoveAssignBaseFalse::<
            list<T, allocator<T>>,
            __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
        >::destroy_2(
            this as *mut OptionalMoveAssignBaseFalse<
                list<T, allocator<T>>,
                __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
            >,
        );
    }

    #[inline]
    pub unsafe fn emplace_list_2(this: *mut Self, __args: *mut list<T, allocator<T>>) -> *mut list<T, allocator<T>>
    where
        __list_imp<T, allocator<T>>: DeleteNode<T>,
    {
        __optional_destruct_base::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::__construct_list(&raw mut (*this).base.base.base.base.base, __args);
        __optional_storage_base::<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn emplace_list(this: *mut Self, __args: *mut list<T, allocator<T>>) -> *mut list<T, allocator<T>> {
        __optional_destruct_base::reset_3(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::__construct_list(&raw mut (*this).base.base.base.base.base, __args);
        __optional_storage_base::<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }
}

pub type OptionalI32List = optional_2<list<i32, allocator<i32>>, OptionalMoveBaseI32List>;

#[cfg(feature = "unittests")]
pub type OptionalI8List = optional_2<list<TupleI8, allocator<TupleI8>>, OptionalMoveBaseI8Tuple>;

pub type OptionalElementOfImplCorpusTypeListElementOfImplCorpusType = optional_2<
    ListElementOfImplCorpusType,
    __optional_move_base<ListElementOfImplCorpusType, __optional_destruct_base<ListElementOfImplCorpusType>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalElementOfImplCorpusTypeListU8 = optional_2<
    list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>,
    OptionalMoveBaseElementOfImplCorpusTypeList_2,
>;

#[cfg(feature = "unittests")]
pub type OptionalU8ListTuple = optional_2<list<TupleU8ListU8, allocator<TupleU8ListU8>>, OptionalMoveBaseU8ListTuple>;

#[cfg(feature = "unittests")]
pub type OptionalStringList = optional_2<
    list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>,
    OptionalMoveBaseStringList,
>;

#[cfg(feature = "unittests")]
pub type OptionalI8TupleList =
    optional_2<list<TupleI8Variant, allocator<TupleI8Variant>>, OptionalMoveBaseI8VariantTuple>;

#[cfg(feature = "unittests")]
pub type OptionalElementOfImplCorpusTypeVariant = optional_2<
    list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
    OptionalMoveBaseElementOfImplCorpusTypeVariantList,
>;

#[cfg(feature = "unittests")]
pub type OptionalVariantTuple = optional_2<
    list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>,
    OptionalMoveBaseVariantTuple,
>;

#[cfg(feature = "unittests")]
pub type OptionalElementOfImplCorpusTypeVariantList = optional_2<
    list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
    OptionalMoveBaseElementOfImplCorpusTypeVariantVariant_2,
>;

#[cfg(feature = "unittests")]
pub type OptionalU8List =
    optional_2<list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>, OptionalMoveBaseU8List>;

#[cfg(feature = "unittests")]
pub type OptionalTupleVariantList =
    optional_2<list<VariantVariant, allocator<VariantVariant>>, OptionalMoveBaseTupleList>;

pub type OptionalLocale = optional_2<locale, __optional_move_base<locale, __optional_destruct_base<locale>>>;

pub type OptionalOfstream = optional_2<ofstream, __optional_move_base<ofstream, __optional_destruct_base<ofstream>>>;

#[cfg(feature = "v8")]
pub type OptionalSegmentedTableSegmentFreelistHead = optional_2<
    PairSegmentedTableSegment,
    OptionalMoveBaseTrue<PairSegmentedTableSegment, __optional_copy_base<PairSegmentedTableSegment>>,
>;

#[cfg(feature = "v8")]
pub type OptionalSegmentedTableSegmentCompactionResult = optional_2<
    pair<SegmentedTableSegment<ExternalPointerTableEntry, 536870912>, CompactionResult>,
    OptionalMoveBaseSegmentedTableSegment,
>;

#[cfg(feature = "v8")]
pub type OptionalSegmentedTableSegmentFreelistHead_2 = optional_2<
    PairSegmentedTableSegment_2,
    OptionalMoveBaseTrue<PairSegmentedTableSegment_2, __optional_copy_base<PairSegmentedTableSegment_2>>,
>;

#[cfg(feature = "v8")]
pub type OptionalSegmentedTableSegmentFreelistHead_3 = optional_2<
    PairSegmentedTableSegment_3,
    OptionalMoveBaseTrue<PairSegmentedTableSegment_3, __optional_copy_base<PairSegmentedTableSegment_3>>,
>;

#[cfg(feature = "v8")]
pub type OptionalSegmentedTableSegmentFreelistHead_4 = optional_2<
    PairSegmentedTableSegment_4,
    OptionalMoveBaseTrue<PairSegmentedTableSegment_4, __optional_copy_base<PairSegmentedTableSegment_4>>,
>;

#[cfg(feature = "v8")]
pub type OptionalSegmentedTableSegmentFreelistHead_5 = optional_2<
    PairSegmentedTableSegment_5,
    OptionalMoveBaseTrue<PairSegmentedTableSegment_5, __optional_copy_base<PairSegmentedTableSegment_5>>,
>;

pub type OptionalStringBasicString = optional_2<string, __optional_move_base<string, __optional_destruct_base<string>>>;

#[cfg(feature = "unittests")]
pub type OptionalBool = optional_2<TupleBool, OptionalMoveBaseTrue<TupleBool, __optional_copy_base<TupleBool>>>;

#[cfg(feature = "unittests")]
pub type OptionalI8Tuple = optional_2<TupleI8, OptionalMoveBaseTrue<TupleI8, __optional_copy_base<TupleI8>>>;

#[cfg(feature = "unittests")]
pub type OptionalF64Tuple = optional_2<TupleF64, OptionalMoveBaseTrue<TupleF64, __optional_copy_base<TupleF64>>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyableAnyTupleCopyableAnyCopyableAny = optional_2<
    tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
    OptionalMoveBaseCopyableAnyTupleCopyableAny,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyableAnyTupleCopyableAnyCopyableAny_2 =
    optional_2<tuple<CopyableAny, CopyableAny, CopyableAny>, OptionalMoveBaseCopyableAnyTuple>;

#[cfg(feature = "unittests")]
pub type OptionalCopyableAnyTupleCopyableAny = optional_2<
    TupleCopyableAnyCopyableAny,
    __optional_move_base<TupleCopyableAnyCopyableAny, __optional_destruct_base<TupleCopyableAnyCopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyableAnyTuple =
    optional_2<TupleCopyableAny, __optional_move_base<TupleCopyableAny, __optional_destruct_base<TupleCopyableAny>>>;

#[cfg(feature = "unittests")]
pub type OptionalElementOfImplCorpusTypeTupleCopyableAny = optional_2<
    tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
    OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAnyCopyableAny,
>;

#[cfg(feature = "unittests")]
pub type OptionalElementOfImplCorpusTypeTupleCopyableAny_2 = optional_2<
    TupleElementOfImplCorpusTypeCopyableAny,
    __optional_move_base<
        TupleElementOfImplCorpusTypeCopyableAny,
        __optional_destruct_base<TupleElementOfImplCorpusTypeCopyableAny>,
    >,
>;

#[cfg(feature = "unittests")]
pub type OptionalElementOfImplCorpusTypeTupleCopyableAny_3 = optional_2<
    tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>,
    OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAnyElementOfImplCorpusType,
>;

#[cfg(feature = "unittests")]
pub type OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType = optional_2<
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    __optional_move_base<
        TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
        __optional_destruct_base<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>,
    >,
>;

#[cfg(feature = "unittests")]
pub type OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple = optional_2<
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
    __optional_move_base<
        TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
        __optional_destruct_base<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>,
    >,
>;

pub type OptionalElementOfImplCorpusTypeTupleU8ElementOfImplCorpusType = optional_2<
    tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
    OptionalMoveBaseElementOfImplCorpusTypeTupleElementOfImplCorpusType,
>;

pub type OptionalElementOfImplCorpusTypeTupleU8U8 =
    optional_2<tuple_13<ElementOfImplCorpusType, u8, bool>, OptionalMoveBaseElementOfImplCorpusTypeTupleU8U8>;

pub type OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2 = optional_2<
    tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
    OptionalMoveBaseElementOfImplCorpusTypeTupleU8,
>;

#[cfg(feature = "unittests")]
pub type OptionalElementOfImplCorpusTypeTupleBool = optional_2<
    TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
    __optional_move_base<
        TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
        __optional_destruct_base<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
    >,
>;

#[cfg(feature = "unittests")]
pub type OptionalElementOfImplCorpusTypeTupleU8 = optional_2<
    TupleElementOfImplCorpusTypeU8,
    OptionalMoveBaseTrue<TupleElementOfImplCorpusTypeU8, __optional_copy_base<TupleElementOfImplCorpusTypeU8>>,
>;

pub type OptionalElementOfImplCorpusTypeTuple =
    optional_2<tuple_1_4, OptionalMoveBaseTrue<tuple_1_4, __optional_copy_base<tuple_1_4>>>;

#[cfg(feature = "unittests")]
pub type OptionalASTNodeTuple = optional_2<tuple<ASTNode, CopyableAny, CopyableAny>, OptionalMoveBaseASTNode>;

pub type OptionalI32TupleI32 = optional_2<tuple<i32, i32, tuple_1_3>, OptionalMoveBaseI32TupleTuple>;

pub type OptionalI32TupleBool = optional_2<
    TupleI32I32U8Allocator,
    __optional_move_base<TupleI32I32U8Allocator, __optional_destruct_base<TupleI32I32U8Allocator>>,
>;

pub type OptionalI32TupleU8 =
    optional_2<TupleI32I32U8, __optional_move_base<TupleI32I32U8, __optional_destruct_base<TupleI32I32U8>>>;

pub type OptionalI32Tuple = optional_2<tuple_1_3, OptionalMoveBaseTrue<tuple_1_3, __optional_copy_base<tuple_1_3>>>;

pub type OptionalI32Array = optional_2<TupleArray<array<i32, 4>>, OptionalMoveBaseI32TupleArray>;

#[cfg(feature = "unittests")]
pub type OptionalCopyableAnyListTuple =
    optional_2<TupleList<list<CopyableAny, allocator<CopyableAny>>>, OptionalMoveBaseCopyableAnyListTuple>;

pub type OptionalI32ListTuple = optional_2<TupleListList<list<i32, allocator<i32>>>, OptionalMoveBaseI32TupleList>;

#[cfg(feature = "unittests")]
pub type OptionalU8TupleList = optional_2<
    TupleU8ListTupleU8,
    __optional_move_base<TupleU8ListTupleU8, __optional_destruct_base<TupleU8ListTupleU8>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStringTupleList = optional_2<
    TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
    OptionalMoveBaseStringTuple,
>;

#[cfg(feature = "unittests")]
pub type OptionalElementOfImplCorpusTypeVariant_2 = optional_2<
    TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>,
    OptionalMoveBaseElementOfImplCorpusTypeVariantList_2,
>;

#[cfg(feature = "unittests")]
pub type OptionalTupleList =
    optional_2<TupleVariant, __optional_move_base<TupleVariant, __optional_destruct_base<TupleVariant>>>;

#[cfg(feature = "unittests")]
pub type OptionalTupleVariantVariant = optional_2<
    TupleList<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>,
    OptionalMoveBaseTupleVariant,
>;

#[cfg(feature = "unittests")]
pub type OptionalU8TupleList_2 =
    optional_2<TupleU8ListU8, __optional_move_base<TupleU8ListU8, __optional_destruct_base<TupleU8ListU8>>>;

#[cfg(feature = "unittests")]
pub type OptionalVariantList =
    optional_2<TupleList<list<VariantVariant, allocator<VariantVariant>>>, OptionalMoveBaseVariantList>;

#[cfg(feature = "unittests")]
pub type OptionalStringTupleCopyableAny = optional_2<
    TupleStringBasicStringCopyableAny,
    __optional_move_base<
        TupleStringBasicStringCopyableAny,
        __optional_destruct_base<TupleStringBasicStringCopyableAny>,
    >,
>;

#[cfg(feature = "unittests")]
pub type OptionalStringTupleString = optional_2<
    TupleStringBasicStringString,
    __optional_move_base<TupleStringBasicStringString, __optional_destruct_base<TupleStringBasicStringString>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStringTupleI8 = optional_2<
    TupleStringBasicStringI8,
    __optional_move_base<TupleStringBasicStringI8, __optional_destruct_base<TupleStringBasicStringI8>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyableAnyTupleTuple = optional_2<
    TupleCopyableAnyTupleCopyableAny,
    __optional_move_base<TupleCopyableAnyTupleCopyableAny, __optional_destruct_base<TupleCopyableAnyTupleCopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalU8TupleTuple =
    optional_2<TupleU8Tuple, __optional_move_base<TupleU8Tuple, __optional_destruct_base<TupleU8Tuple>>>;

#[cfg(feature = "unittests")]
pub type OptionalElementOfImplCorpusTypeVariantTuple = optional_2<
    TupleElementOfImplCorpusTypeTuple,
    OptionalMoveBaseTrue<TupleElementOfImplCorpusTypeTuple, __optional_copy_base<TupleElementOfImplCorpusTypeTuple>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalI8Tuple_2 =
    optional_2<TupleI8Variant, OptionalMoveBaseTrue<TupleI8Variant, __optional_copy_base<TupleI8Variant>>>;

#[cfg(feature = "unittests")]
pub type OptionalElementOfImplCorpusTypeTuple_2 = optional_2<
    crate::lib::tuple::TupleElementOfImplCorpusTypeVariant,
    OptionalMoveBaseTrue<
        crate::lib::tuple::TupleElementOfImplCorpusTypeVariant,
        __optional_copy_base<crate::lib::tuple::TupleElementOfImplCorpusTypeVariant>,
    >,
>;

#[cfg(feature = "unittests")]
pub type OptionalElementOfImplCorpusTypeVariant_3 = optional_2<
    TupleElementOfImplCorpusTypeVariant,
    OptionalMoveBaseTrue<
        TupleElementOfImplCorpusTypeVariant,
        __optional_copy_base<TupleElementOfImplCorpusTypeVariant>,
    >,
>;

#[cfg(feature = "unittests")]
pub type OptionalTupleVariantList_2 = optional_2<
    TupleElementOfImplCorpusTypeVariantList,
    __optional_move_base<
        TupleElementOfImplCorpusTypeVariantList,
        __optional_destruct_base<TupleElementOfImplCorpusTypeVariantList>,
    >,
>;

#[cfg(feature = "unittests")]
pub type OptionalElementOfImplCorpusTypeVariant_4 = optional_2<
    TupleElementOfImplCorpusTypeVariantVariant,
    OptionalMoveBaseTrue<
        TupleElementOfImplCorpusTypeVariantVariant,
        __optional_copy_base<TupleElementOfImplCorpusTypeVariantVariant>,
    >,
>;

#[cfg(feature = "unittests")]
pub type OptionalFlagTuple =
    optional_2<TupleFlagVariant, OptionalMoveBaseTrue<TupleFlagVariant, __optional_copy_base<TupleFlagVariant>>>;

#[cfg(feature = "unittests")]
pub type OptionalI32VectorTuple =
    optional_2<TupleI32VectorI32, __optional_move_base<TupleI32VectorI32, __optional_destruct_base<TupleI32VectorI32>>>;

#[cfg(feature = "unittests")]
pub type OptionalU8Tuple = optional_2<
    TupleU8ElementOfImplCorpusType,
    OptionalMoveBaseTrue<TupleU8ElementOfImplCorpusType, __optional_copy_base<TupleU8ElementOfImplCorpusType>>,
>;

pub type OptionalU32Tuple = optional_2<tuple_1_5, OptionalMoveBaseTrue<tuple_1_5, __optional_copy_base<tuple_1_5>>>;

#[cfg(feature = "torque_base")]
pub type OptionalUsizeTuple =
    optional_2<TupleUsizeString, __optional_move_base<TupleUsizeString, __optional_destruct_base<TupleUsizeString>>>;

#[cfg(feature = "v8")]
pub type OptionalObject =
    optional_2<TupleObjectWord32V, OptionalMoveBaseTrue<TupleObjectWord32V, __optional_copy_base<TupleObjectWord32V>>>;

#[cfg(feature = "v8")]
pub type OptionalDuration = optional_2<unique_ptr<Duration, default_delete<Duration>>, OptionalMoveBaseDuration>;

impl<T: Copy>
    optional_2<
        unique_ptr<T, default_delete<T>>,
        __optional_move_base<
            unique_ptr<T, default_delete<T>>,
            __optional_destruct_base<unique_ptr<T, default_delete<T>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn destroy_3(this: *mut Self)
    where
        T: OperatorDelete,
    {
        OptionalMoveAssignBaseFalse::<
            unique_ptr<T, default_delete<T>>,
            __optional_move_base<
                unique_ptr<T, default_delete<T>>,
                __optional_destruct_base<unique_ptr<T, default_delete<T>>>,
            >,
        >::destroy_2(
            this as *mut OptionalMoveAssignBaseFalse<
                unique_ptr<T, default_delete<T>>,
                __optional_move_base<
                    unique_ptr<T, default_delete<T>>,
                    __optional_destruct_base<unique_ptr<T, default_delete<T>>>,
                >,
            >,
        );
    }
}

#[cfg(feature = "v8")]
pub type OptionalInstant = optional_2<unique_ptr<Instant, default_delete<Instant>>, OptionalMoveBaseInstant>;

#[cfg(feature = "v8")]
pub type OptionalParsedDate =
    optional_2<unique_ptr<ParsedDate, default_delete<ParsedDate>>, OptionalMoveBaseParsedDate>;

#[cfg(feature = "v8")]
pub type OptionalParsedDateTime =
    optional_2<unique_ptr<ParsedDateTime, default_delete<ParsedDateTime>>, OptionalMoveBaseParsedDateTime>;

#[cfg(feature = "v8")]
pub type OptionalParsedZonedDateTime = optional_2<
    unique_ptr<ParsedZonedDateTime, default_delete<ParsedZonedDateTime>>,
    OptionalMoveBaseParsedZonedDateTime,
>;

#[cfg(feature = "v8")]
pub type OptionalPlainDate = optional_2<unique_ptr<PlainDate, default_delete<PlainDate>>, OptionalMoveBasePlainDate>;

#[cfg(feature = "v8")]
pub type OptionalPlainDateTime =
    optional_2<unique_ptr<PlainDateTime, default_delete<PlainDateTime>>, OptionalMoveBasePlainDateTime>;

#[cfg(feature = "v8")]
pub type OptionalPlainMonthDay =
    optional_2<unique_ptr<PlainMonthDay, default_delete<PlainMonthDay>>, OptionalMoveBasePlainMonthDay>;

#[cfg(feature = "v8")]
pub type OptionalPlainTime = optional_2<unique_ptr<PlainTime, default_delete<PlainTime>>, OptionalMoveBasePlainTime>;

#[cfg(feature = "v8")]
pub type OptionalPlainYearMonth =
    optional_2<unique_ptr<PlainYearMonth, default_delete<PlainYearMonth>>, OptionalMoveBasePlainYearMonth>;

#[cfg(feature = "v8")]
pub type OptionalProvider = optional_2<unique_ptr<Provider, default_delete<Provider>>, OptionalMoveBaseProvider>;

#[cfg(feature = "v8")]
pub type OptionalZonedDateTime =
    optional_2<unique_ptr<ZonedDateTime, default_delete<ZonedDateTime>>, OptionalMoveBaseZonedDateTime>;

#[cfg(feature = "unittests")]
pub type OptionalI8Variant = optional<variant_2<__traits<i8, ElementOfImplCorpusType>, UnionI8>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyableAnyVariant = optional_2<
    VariantCopyableAny,
    __optional_move_base<VariantCopyableAny, __optional_destruct_base<VariantCopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalElementOfImplCorpusTypeVariantI32 =
    optional<variant_2<__traits<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>>;

#[cfg(feature = "unittests")]
pub type OptionalElementOfImplCorpusTypeVariantI8U8 =
    optional_2<VariantI8TupleU8, __optional_move_base<VariantI8TupleU8, __optional_destruct_base<VariantI8TupleU8>>>;

#[cfg(feature = "unittests")]
pub type OptionalElementOfImplCorpusTypeVariantI8U16 =
    optional_2<VariantI8TupleU16, __optional_move_base<VariantI8TupleU16, __optional_destruct_base<VariantI8TupleU16>>>;

#[cfg(feature = "unittests")]
pub type OptionalElementOfImplCorpusTypeVariantU32 =
    optional<variant_2<__traits<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>>;

#[cfg(feature = "unittests")]
pub type OptionalElementOfImplCorpusTypeVariantVariant = optional_2<
    VariantElementOfImplCorpusType,
    __optional_move_base<VariantElementOfImplCorpusType, __optional_destruct_base<VariantElementOfImplCorpusType>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalList =
    optional_2<VariantVariant, __optional_move_base<VariantVariant, __optional_destruct_base<VariantVariant>>>;

#[cfg(feature = "unittests")]
pub type OptionalFlag = optional<variant_2<__traits<Flag, Flag>, UnionFlag>>;

#[cfg(feature = "torque_base")]
pub type OptionalTypeVector =
    optional_2<TypeVector, __optional_move_base<TypeVector, __optional_destruct_base<TypeVector>>>;

impl<T: Copy>
    optional_2<
        vector<T, allocator<T>>,
        __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
    >
{
    #[inline]
    pub unsafe fn destroy_3(this: *mut Self) {
        OptionalMoveAssignBaseFalse::<
            vector<T, allocator<T>>,
            __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
        >::destroy_2(
            this as *mut OptionalMoveAssignBaseFalse<
                vector<T, allocator<T>>,
                __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
            >,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn from_value_vector_ref(__v: *mut vector<T, allocator<T>>) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    {
        Self {
            base: OptionalMoveAssignBaseFalse::with_in_place_t_in_place_t_vector_ref(IN_PLACE, __v),
            _of: PhantomData,
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn from_value_vector(__v: *const vector<T, allocator<T>>) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    {
        Self { base: OptionalMoveAssignBaseFalse::with_in_place_t_in_place_t_vector(IN_PLACE, __v), _of: PhantomData }
    }
}

pub type OptionalF64Vector = optional_2<vector<f64, allocator<f64>>, OptionalMoveBaseF64>;

pub type OptionalF32 = optional_2<vector<f32, allocator<f32>>, OptionalMoveBaseF32>;

#[cfg(feature = "unittests")]
pub type OptionalRegexpDFAEdge =
    optional_2<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>, OptionalMoveBaseRegexpDFAEdge>;

pub type OptionalI32Vector = optional_2<vector<i32, allocator<i32>>, OptionalMoveBaseI32Vector>;

#[cfg(feature = "v8")]
pub type OptionalFnPair =
    optional_2<VectorFn_3, __optional_move_base<VectorFn_3, __optional_destruct_base<VectorFn_3>>>;

pub type OptionalStringVector = optional_2<vector<string, allocator<string>>, OptionalMoveBaseStringVector>;

pub type OptionalU8Vector = optional_2<vector<u8, allocator<u8>>, OptionalMoveBaseU8Vector>;

pub type OptionalU32Vector = optional_2<vector<u32, allocator<u32>>, OptionalMoveBaseU32Vector>;

pub type OptionalUsizeVector = optional_2<vector<usize, allocator<usize>>, OptionalMoveBaseUsizeVector_2>;

pub type OptionalU16 = optional_2<vector<u16, allocator<u16>>, OptionalMoveBaseU16Vector>;

#[cfg(feature = "torque_base")]
pub type OptionalTypeConstraint =
    optional_2<vector<TypeConstraint, allocator<TypeConstraint>>, OptionalMoveBaseTypeConstraint>;

#[cfg(feature = "torque_base")]
pub type OptionalTypeExpression =
    optional_2<vector<*mut TypeExpression, allocator<*mut TypeExpression>>, OptionalMoveBaseTypeExpression>;

#[cfg(feature = "v8")]
pub type OptionalOwnedRelativeTo =
    optional_2<OwnedRelativeTo, __optional_move_base<OwnedRelativeTo, __optional_destruct_base<OwnedRelativeTo>>>;

#[cfg(feature = "cctest")]
pub type OptionalBackupIncumbentScope = optional_2<
    BackupIncumbentScope,
    __optional_move_base<BackupIncumbentScope, __optional_destruct_base<BackupIncumbentScope>>,
>;

#[cfg(feature = "shell")]
pub type OptionalContextScope =
    optional_2<ContextScope, __optional_move_base<ContextScope, __optional_destruct_base<ContextScope>>>;

#[cfg(feature = "unittests")]
pub type OptionalIsolateWrapper =
    optional_2<IsolateWrapper, __optional_move_base<IsolateWrapper, __optional_destruct_base<IsolateWrapper>>>;

#[cfg(feature = "testing")]
pub type OptionalLocker = optional_2<Locker, __optional_move_base<Locker, __optional_destruct_base<Locker>>>;

#[cfg(feature = "v8")]
pub type OptionalMicrotasksScope =
    optional_2<MicrotasksScope, __optional_move_base<MicrotasksScope, __optional_destruct_base<MicrotasksScope>>>;

#[cfg(feature = "v8")]
pub type OptionalScriptOrigin =
    optional_2<ScriptOrigin, OptionalMoveBaseTrue<ScriptOrigin, __optional_copy_base<ScriptOrigin>>>;

pub type PlatformSharedMemoryHandle = optional<SharedMemoryHandle>;

#[cfg(feature = "shell")]
pub type OptionalSharedValueConveyor = optional_2<
    SharedValueConveyor,
    __optional_move_base<SharedValueConveyor, __optional_destruct_base<SharedValueConveyor>>,
>;

#[cfg(feature = "shell")]
pub type OptionalUtf8Value =
    optional_2<Utf8Value, __optional_move_base<Utf8Value, __optional_destruct_base<Utf8Value>>>;

#[cfg(feature = "cctest")]
pub type OptionalTryCatch = optional_2<TryCatch, __optional_move_base<TryCatch, __optional_destruct_base<TryCatch>>>;

#[cfg(feature = "v8")]
pub type OptionalFnFunctionRef =
    optional_2<FunctionRef<unsafe fn(usize, *mut ValueNode) -> ReduceResult>, OptionalMoveBaseFnFunctionRef>;

#[cfg(feature = "v8")]
pub type OptionalFnFunctionRef_2 = optional_2<
    FunctionRef<unsafe fn(usize, *mut ValueNode, *mut ValueNode) -> ReduceResult>,
    OptionalMoveBaseFnFunctionRef_2,
>;

pub type OptionalMutexGuard =
    optional_2<MutexGuard, __optional_move_base<MutexGuard, __optional_destruct_base<MutexGuard>>>;

pub type OptionalRecursiveMutexGuard = optional_2<
    RecursiveMutexGuard,
    __optional_move_base<RecursiveMutexGuard, __optional_destruct_base<RecursiveMutexGuard>>,
>;

#[cfg(feature = "v8")]
pub type OptionalSideEffectCheckScope = optional_2<
    SideEffectCheckScope,
    __optional_move_base<SideEffectCheckScope, __optional_destruct_base<SideEffectCheckScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalSweepingOnMutatorThreadForGlobalHandlesScope = optional_2<
    SweepingOnMutatorThreadForGlobalHandlesScope,
    __optional_move_base<
        SweepingOnMutatorThreadForGlobalHandlesScope,
        __optional_destruct_base<SweepingOnMutatorThreadForGlobalHandlesScope>,
    >,
>;

#[cfg(feature = "v8")]
pub type OptionalWeakProcessingForGlobalHandlesScope = optional_2<
    WeakProcessingForGlobalHandlesScope,
    __optional_move_base<
        WeakProcessingForGlobalHandlesScope,
        __optional_destruct_base<WeakProcessingForGlobalHandlesScope>,
    >,
>;

#[cfg(feature = "v8")]
pub type OptionalAllocationCounter =
    optional_2<AllocationCounter, __optional_move_base<AllocationCounter, __optional_destruct_base<AllocationCounter>>>;

#[cfg(feature = "v8")]
pub type OptionalAllowReindexScope =
    optional_2<AllowReindexScope, __optional_move_base<AllowReindexScope, __optional_destruct_base<AllowReindexScope>>>;

#[cfg(feature = "v8")]
pub type OptionalBitVector =
    optional_2<BitVector, __optional_move_base<BitVector, OptionalDestructBaseTrue<BitVector>>>;

#[cfg(feature = "v8")]
pub type OptionalCFunctionWithSignature = optional_2<
    CFunctionWithSignature,
    OptionalMoveBaseTrue<CFunctionWithSignature, __optional_copy_base<CFunctionWithSignature>>,
>;

#[cfg(feature = "v8")]
pub type OptionalHeritageParsingScope = optional_2<
    HeritageParsingScope,
    __optional_move_base<HeritageParsingScope, __optional_destruct_base<HeritageParsingScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCompactionSpace =
    optional_2<CompactionSpace, __optional_move_base<CompactionSpace, __optional_destruct_base<CompactionSpace>>>;

#[cfg(feature = "v8")]
pub type OptionalCpuFeatureScope =
    optional_2<CpuFeatureScope, __optional_move_base<CpuFeatureScope, __optional_destruct_base<CpuFeatureScope>>>;

#[cfg(feature = "v8")]
pub type OptionalDisableTemporaryObjectTracking = optional_2<
    DisableTemporaryObjectTracking,
    __optional_move_base<DisableTemporaryObjectTracking, __optional_destruct_base<DisableTemporaryObjectTracking>>,
>;

#[cfg(feature = "v8")]
pub type OptionalDisallowJavascriptExecution = optional_2<
    DisallowJavascriptExecution,
    __optional_move_base<DisallowJavascriptExecution, __optional_destruct_base<DisallowJavascriptExecution>>,
>;

#[cfg(feature = "v8")]
pub type OptionalDisallowSideEffectsInInterruptHandler = optional_2<
    DisallowSideEffectsInInterruptHandler,
    __optional_move_base<
        DisallowSideEffectsInInterruptHandler,
        __optional_destruct_base<DisallowSideEffectsInInterruptHandler>,
    >,
>;

#[cfg(feature = "v8")]
pub type OptionalEmbedderStackStateScope = optional_2<
    EmbedderStackStateScope,
    __optional_move_base<EmbedderStackStateScope, __optional_destruct_base<EmbedderStackStateScope>>,
>;

#[cfg(feature = "cctest")]
pub type OptionalEntrySourceLocation = optional_2<
    EntrySourceLocation,
    OptionalMoveBaseTrue<EntrySourceLocation, __optional_copy_base<EntrySourceLocation>>,
>;

#[cfg(feature = "v8")]
pub type OptionalFeedbackNexus =
    optional_2<FeedbackNexus, OptionalMoveBaseTrue<FeedbackNexus, __optional_copy_base<FeedbackNexus>>>;

#[cfg(feature = "v8")]
pub type OptionalGlobalSafepointScope = optional_2<
    GlobalSafepointScope,
    __optional_move_base<GlobalSafepointScope, __optional_destruct_base<GlobalSafepointScope>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalHandleScope =
    optional_2<HandleScope, __optional_move_base<HandleScope, __optional_destruct_base<HandleScope>>>;

#[cfg(feature = "v8")]
pub type OptionalHandlerTable =
    optional_2<HandlerTable, OptionalMoveBaseTrue<HandlerTable, __optional_copy_base<HandlerTable>>>;

#[cfg(feature = "v8")]
pub type OptionalIgnoreLocalGCRequests = optional_2<
    IgnoreLocalGCRequests,
    __optional_move_base<IgnoreLocalGCRequests, __optional_destruct_base<IgnoreLocalGCRequests>>,
>;

#[cfg(feature = "v8")]
pub type OptionalExceptionScope =
    optional_2<ExceptionScope, __optional_move_base<ExceptionScope, __optional_destruct_base<ExceptionScope>>>;

#[cfg(feature = "v8")]
pub type OptionalIsolateSafepointScope = optional_2<
    IsolateSafepointScope,
    __optional_move_base<IsolateSafepointScope, __optional_destruct_base<IsolateSafepointScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalLinearAreaOriginalData = optional_2<
    LinearAreaOriginalData,
    __optional_move_base<LinearAreaOriginalData, __optional_destruct_base<LinearAreaOriginalData>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMainAllocator =
    optional_2<MainAllocator, __optional_move_base<MainAllocator, __optional_destruct_base<MainAllocator>>>;

#[cfg(feature = "v8")]
pub type OptionalMarkingWorklistsLocal = optional_2<
    MarkingWorklistsLocal,
    __optional_move_base<MarkingWorklistsLocal, __optional_destruct_base<MarkingWorklistsLocal>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMemoryChunkAllocationResult = optional_2<
    MemoryChunkAllocationResult,
    __optional_move_base<MemoryChunkAllocationResult, __optional_destruct_base<MemoryChunkAllocationResult>>,
>;

#[cfg(feature = "v8")]
pub type OptionalPooledVirtualMemory = optional_2<
    PooledVirtualMemory,
    __optional_move_base<PooledVirtualMemory, __optional_destruct_base<PooledVirtualMemory>>,
>;

#[cfg(feature = "v8")]
pub type OptionalOFStream = optional_2<OFStream, __optional_move_base<OFStream, __optional_destruct_base<OFStream>>>;

#[cfg(feature = "v8")]
pub type OptionalOptionalTimedHistogramScope = optional_2<
    counters_scopes::OptionalTimedHistogramScope,
    __optional_move_base<
        counters_scopes::OptionalTimedHistogramScope,
        __optional_destruct_base<counters_scopes::OptionalTimedHistogramScope>,
    >,
>;

#[cfg(feature = "v8")]
pub type OptionalParkedMutexGuard =
    optional_2<ParkedMutexGuard, __optional_move_base<ParkedMutexGuard, __optional_destruct_base<ParkedMutexGuard>>>;

#[cfg(feature = "unittests")]
pub type OptionalPersistentHandlesScope = optional_2<
    PersistentHandlesScope,
    __optional_move_base<PersistentHandlesScope, __optional_destruct_base<PersistentHandlesScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalPooledPage =
    optional_2<PooledPage, __optional_move_base<PooledPage, __optional_destruct_base<PooledPage>>>;

#[cfg(feature = "v8")]
pub type OptionalProfilingMigrationObserver = optional_2<
    ProfilingMigrationObserver,
    __optional_move_base<ProfilingMigrationObserver, __optional_destruct_base<ProfilingMigrationObserver>>,
>;

#[cfg(feature = "v8")]
pub type OptionalRwxMemoryWriteScope = optional_2<
    RwxMemoryWriteScope,
    __optional_move_base<RwxMemoryWriteScope, __optional_destruct_base<RwxMemoryWriteScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalSafepointScope =
    optional_2<SafepointScope, __optional_move_base<SafepointScope, __optional_destruct_base<SafepointScope>>>;

#[cfg(feature = "v8")]
pub type OptionalScriptDetails =
    optional_2<ScriptDetails, OptionalMoveBaseTrue<ScriptDetails, __optional_copy_base<ScriptDetails>>>;

#[cfg(feature = "v8")]
pub type OptionalSegmentBase = optional_2<
    SegmentedTableBaseSegmentBase,
    OptionalMoveBaseTrue<SegmentedTableBaseSegmentBase, __optional_copy_base<SegmentedTableBaseSegmentBase>>,
>;

#[cfg(feature = "v8")]
pub type OptionalSetCurrentIsolateScope = optional_2<
    SetCurrentIsolateScope,
    __optional_move_base<SetCurrentIsolateScope, __optional_destruct_base<SetCurrentIsolateScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalSharedObjectConditionalSafePublishGuard = optional_2<
    SharedObjectConditionalSafePublishGuard,
    __optional_move_base<
        SharedObjectConditionalSafePublishGuard,
        __optional_destruct_base<SharedObjectConditionalSafePublishGuard>,
    >,
>;

#[cfg(feature = "v8")]
pub type OptionalStdoutStream =
    optional_2<StdoutStream, __optional_move_base<StdoutStream, __optional_destruct_base<StdoutStream>>>;

#[cfg(feature = "v8")]
pub type OptionalFlatContent =
    optional_2<FlatContent, __optional_move_base<FlatContent, __optional_destruct_base<FlatContent>>>;

#[cfg(feature = "v8")]
pub type OptionalSuppressDebug =
    optional_2<SuppressDebug, __optional_move_base<SuppressDebug, __optional_destruct_base<SuppressDebug>>>;

#[cfg(feature = "v8")]
pub type OptionalJitPageReference =
    optional_2<JitPageReference, __optional_move_base<JitPageReference, __optional_destruct_base<JitPageReference>>>;

#[cfg(feature = "v8")]
pub type OptionalTimedHistogramScope = optional_2<
    TimedHistogramScope,
    __optional_move_base<TimedHistogramScope, __optional_destruct_base<TimedHistogramScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalUnparkedScope =
    optional_2<UnparkedScope, __optional_move_base<UnparkedScope, __optional_destruct_base<UnparkedScope>>>;

#[cfg(feature = "v8")]
pub type OptionalVirtualMemory =
    optional_2<VirtualMemory, __optional_move_base<VirtualMemory, __optional_destruct_base<VirtualMemory>>>;

#[cfg(feature = "v8")]
pub type OptionalZone = optional_2<Zone, __optional_move_base<Zone, __optional_destruct_base<Zone>>>;

#[cfg(feature = "v8")]
pub type OptionalVariable = optional_2<ZoneVector<pair<Variable, OpIndex>>, OptionalMoveBaseVariable>;

#[cfg(feature = "v8")]
pub type OptionalBytecodeOffsetIterator = optional_2<
    BytecodeOffsetIterator,
    __optional_move_base<BytecodeOffsetIterator, __optional_destruct_base<BytecodeOffsetIterator>>,
>;

#[cfg(feature = "v8")]
pub type OptionalBitfieldCheck =
    optional_2<BitfieldCheck, OptionalMoveBaseTrue<BitfieldCheck, __optional_copy_base<BitfieldCheck>>>;

#[cfg(feature = "v8")]
pub type OptionalTFDataAndPipeline =
    optional_2<TFDataAndPipeline, __optional_move_base<TFDataAndPipeline, __optional_destruct_base<TFDataAndPipeline>>>;

#[cfg(feature = "v8")]
pub type OptionalElementAccessInfo =
    optional_2<ElementAccessInfo, __optional_move_base<ElementAccessInfo, __optional_destruct_base<ElementAccessInfo>>>;

#[cfg(feature = "v8")]
pub type OptionalNodeOriginTable =
    optional_2<NodeOriginTable, __optional_move_base<NodeOriginTable, __optional_destruct_base<NodeOriginTable>>>;

#[cfg(feature = "v8")]
pub type OptionalPipelineState =
    optional_2<PipelineState, __optional_move_base<PipelineState, __optional_destruct_base<PipelineState>>>;

#[cfg(feature = "v8")]
pub type OptionalMemoryAnalyzer =
    optional_2<MemoryAnalyzer, __optional_move_base<MemoryAnalyzer, __optional_destruct_base<MemoryAnalyzer>>>;

#[cfg(feature = "v8")]
pub type OptionalPipelineData =
    optional_2<PipelineData, __optional_move_base<PipelineData, __optional_destruct_base<PipelineData>>>;

#[cfg(feature = "v8")]
pub type OptionalUseMap = optional_2<UseMap, __optional_move_base<UseMap, __optional_destruct_base<UseMap>>>;

#[cfg(feature = "v8")]
pub type OptionalBitfieldCheck_2 = optional_2<
    machine_optimization_reducer::BitfieldCheck,
    OptionalMoveBaseTrue<
        machine_optimization_reducer::BitfieldCheck,
        __optional_copy_base<machine_optimization_reducer::BitfieldCheck>,
    >,
>;

#[cfg(feature = "v8")]
pub type OptionalCodegenComponent =
    optional_2<CodegenComponent, __optional_move_base<CodegenComponent, __optional_destruct_base<CodegenComponent>>>;

#[cfg(feature = "v8")]
pub type OptionalGraphComponent =
    optional_2<GraphComponent, __optional_move_base<GraphComponent, __optional_destruct_base<GraphComponent>>>;

#[cfg(feature = "v8")]
pub type OptionalInstructionComponent = optional_2<
    InstructionComponent,
    __optional_move_base<InstructionComponent, __optional_destruct_base<InstructionComponent>>,
>;

#[cfg(feature = "v8")]
pub type OptionalRegisterComponent =
    optional_2<RegisterComponent, __optional_move_base<RegisterComponent, __optional_destruct_base<RegisterComponent>>>;

#[cfg(feature = "v8")]
pub type OptionalContextScope_2 = optional_2<
    BytecodeGeneratorContextScope,
    __optional_move_base<BytecodeGeneratorContextScope, __optional_destruct_base<BytecodeGeneratorContextScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCurrentScope = optional_2<
    BytecodeGeneratorCurrentScope,
    __optional_move_base<BytecodeGeneratorCurrentScope, __optional_destruct_base<BytecodeGeneratorCurrentScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalHoleCheckElisionScope = optional_2<
    HoleCheckElisionScope,
    __optional_move_base<HoleCheckElisionScope, __optional_destruct_base<HoleCheckElisionScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalLoopInvariantPropertyFilter = optional_2<
    LoopInvariantPropertyFilter,
    OptionalMoveBaseTrue<LoopInvariantPropertyFilter, __optional_copy_base<LoopInvariantPropertyFilter>>,
>;

#[cfg(feature = "v8")]
pub type OptionalBasicBlockRef =
    optional_2<BasicBlockRef, __optional_move_base<BasicBlockRef, OptionalDestructBaseTrue<BasicBlockRef>>>;

#[cfg(feature = "v8")]
pub type OptionalMaglevGraphLabellerScope = optional_2<
    MaglevGraphLabellerScope,
    __optional_move_base<MaglevGraphLabellerScope, __optional_destruct_base<MaglevGraphLabellerScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalLoopInfo = optional_2<
    MaglevLoopPeelerLoopInfo,
    __optional_move_base<MaglevLoopPeelerLoopInfo, __optional_destruct_base<MaglevLoopPeelerLoopInfo>>,
>;

#[cfg(feature = "v8")]
pub type OptionalOpProperties =
    optional_2<OpProperties, OptionalMoveBaseTrue<OpProperties, __optional_copy_base<OpProperties>>>;

#[cfg(feature = "unittests")]
pub type FakeH1Opt = optional<FakeH1>;

#[cfg(feature = "unittests")]
pub type FakeH2Opt = optional<FakeH2>;

#[cfg(feature = "torque_base")]
pub type OptionalAnnotationParameter = optional_2<
    AnnotationParameter,
    __optional_move_base<AnnotationParameter, __optional_destruct_base<AnnotationParameter>>,
>;

#[cfg(feature = "torque_base")]
pub type OptionalBitField = optional_2<BitField, __optional_move_base<BitField, __optional_destruct_base<BitField>>>;

#[cfg(feature = "torque_base")]
pub type OptionalCfgAssembler =
    optional_2<CfgAssembler, __optional_move_base<CfgAssembler, __optional_destruct_base<CfgAssembler>>>;

#[cfg(feature = "torque_base")]
pub type OptionalImplicitParameters = optional_2<
    ImplicitParameters,
    __optional_move_base<ImplicitParameters, __optional_destruct_base<ImplicitParameters>>,
>;

#[cfg(feature = "torque_base")]
pub type OptionalLocationReference =
    optional_2<LocationReference, __optional_move_base<LocationReference, __optional_destruct_base<LocationReference>>>;

#[cfg(feature = "torque_base")]
pub type OptionalNameAndType =
    optional_2<NameAndType, __optional_move_base<NameAndType, __optional_destruct_base<NameAndType>>>;

#[cfg(feature = "torque_base")]
pub type OptionalParseResult =
    optional_2<ParseResult, __optional_move_base<ParseResult, __optional_destruct_base<ParseResult>>>;

#[cfg(feature = "torque_base")]
pub type OptionalSourceFileMap =
    optional_2<SourceFileMap, __optional_move_base<SourceFileMap, __optional_destruct_base<SourceFileMap>>>;

#[cfg(feature = "torque_base")]
pub type MaybeSpecializationKey = optional_2<SpecializationKey<GenericType>, OptionalMoveBaseGenericType>;

#[cfg(feature = "torque_base")]
pub type OptionalTorqueMessage =
    optional_2<TorqueMessage, __optional_move_base<TorqueMessage, __optional_destruct_base<TorqueMessage>>>;

#[cfg(feature = "torque_base")]
pub type OptionalVisitResult =
    optional_2<VisitResult, __optional_move_base<VisitResult, __optional_destruct_base<VisitResult>>>;

#[cfg(feature = "torque_base")]
pub type OptionalIncludeGuardScope =
    optional_2<IncludeGuardScope, __optional_move_base<IncludeGuardScope, __optional_destruct_base<IncludeGuardScope>>>;

#[cfg(feature = "v8")]
pub type OptionalCompileLazyTimingScope = optional_2<
    CompileLazyTimingScope,
    __optional_move_base<CompileLazyTimingScope, __optional_destruct_base<CompileLazyTimingScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalTraceFunctionExit =
    optional_2<TraceFunctionExit, __optional_move_base<TraceFunctionExit, __optional_destruct_base<TraceFunctionExit>>>;

#[cfg(feature = "unittests")]
pub type OptionalCodeSpaceWriteScope = optional_2<
    CodeSpaceWriteScope,
    __optional_move_base<CodeSpaceWriteScope, __optional_destruct_base<CodeSpaceWriteScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCompilationEnv =
    optional_2<CompilationEnv, __optional_move_base<CompilationEnv, __optional_destruct_base<CompilationEnv>>>;

#[cfg(feature = "testing")]
pub type OptionalWasmCompilationResult = optional_2<
    WasmCompilationResult,
    __optional_move_base<WasmCompilationResult, __optional_destruct_base<WasmCompilationResult>>,
>;

#[cfg(feature = "v8")]
pub type OptionalGeneratorRecursionScope = optional_2<
    GeneratorRecursionScope,
    __optional_move_base<GeneratorRecursionScope, __optional_destruct_base<GeneratorRecursionScope>>,
>;

#[cfg(feature = "testing")]
pub type OptionalExecutionResult =
    optional_2<ExecutionResult, __optional_move_base<ExecutionResult, __optional_destruct_base<ExecutionResult>>>;

#[cfg(feature = "v8")]
pub type OptionalWasmModuleDecoded =
    optional_2<WasmModuleDecoded, OptionalMoveBaseTrue<WasmModuleDecoded, __optional_copy_base<WasmModuleDecoded>>>;

#[cfg(feature = "v8")]
pub type OptionalString16 = optional_2<String16, __optional_move_base<String16, __optional_destruct_base<String16>>>;

#[cfg(feature = "v8")]
pub type OptionalBinary = optional_2<Binary, __optional_move_base<Binary, __optional_destruct_base<Binary>>>;

impl<_Tp: Copy> Dtor<(), (), (), 0, 0, 0> for optional_2<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>
where
    _Tp: Dtor<(), (), (), 0, 0, 0>,
{
    #[inline(always)]
    unsafe fn dtor(this: *mut Self) {
        optional_2::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::destroy(this)
    }
}

impl optional<i32> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: __optional_move_assign_base::<i32>::new_2() } }

    #[inline]
    pub unsafe fn from_nullopt_t_nullopt_t(p1: nullopt_t) -> Self {
        Self { base: __optional_move_assign_base::<i32>::new_2() }
    }
}

impl optional<i8> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: __optional_move_assign_base::<i8>::new_2() } }

    #[inline]
    pub unsafe fn from_nullopt_t_nullopt_t(p1: nullopt_t) -> Self {
        Self { base: __optional_move_assign_base::<i8>::new_2() }
    }
}

impl<T: Copy> optional<*const T> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: __optional_move_assign_base::<*const T>::new_2() } }

    #[inline]
    pub unsafe fn from_nullopt_t_nullopt_t(p1: nullopt_t) -> Self {
        Self { base: __optional_move_assign_base::<*const T>::new_2() }
    }
}

impl<_Tp: Copy, T: Copy> optional_2<_Tp, T> {
    #[inline]
    pub unsafe fn new() -> Self
    where
        T: New,
    {
        Self { base: OptionalMoveAssignBaseFalse::<_Tp, T>::new(), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_nullopt_t(p1: nullopt_t) -> Self
    where
        T: New,
    {
        Self { base: OptionalMoveAssignBaseFalse::<_Tp, T>::new(), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_value_3(__v: _Tp) -> Self
    where
        T: NewWithInPlaceT<_Tp, *const _Tp>,
    {
        Self {
            base: OptionalMoveAssignBaseFalse::<_Tp, T>::with_in_place_t::<_Tp, *const _Tp>(IN_PLACE, __v),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn assign_optional(this: *mut Self, other: *const Self) -> *mut Self
    where
        OptionalCopyAssignBaseFalse<_Tp, T>: Assign,
    {
        OptionalMoveAssignBaseFalse::<_Tp, T>::assign(
            this as *mut OptionalMoveAssignBaseFalse<_Tp, T>,
            other as *const OptionalMoveAssignBaseFalse<_Tp, T>,
        );
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self
    where
        OptionalMoveAssignBaseFalse<_Tp, T>: AssignMove,
    {
        <OptionalMoveAssignBaseFalse<_Tp, T> as AssignMove>::assign_move(
            this as *mut OptionalMoveAssignBaseFalse<_Tp, T>,
            other as *mut OptionalMoveAssignBaseFalse<_Tp, T>,
        );
        this
    }
}

impl<_Tp: Copy> optional<_Tp> {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_assign_base::new() } }

    #[inline]
    pub unsafe fn from_nullopt_t(p1: nullopt_t) -> Self { Self { base: __optional_move_assign_base::new() } }

    #[inline]
    pub unsafe fn from_value(__v: _Tp) -> Self {
        Self { base: __optional_move_assign_base::with_in_place_t_and_::<_Tp>(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_value_ref(__v: _Tp) -> Self {
        Self { base: __optional_move_assign_base::with_in_place_t_and_::<*mut _Tp>(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_value_2(__v: _Tp) -> Self {
        Self { base: __optional_move_assign_base::with_in_place_t_and_::<*const _Tp>(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_value_6(__v: *const _Tp) -> Self {
        Self { base: __optional_move_assign_base::with_in_place_t_and__5(IN_PLACE, __v) }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn from_value_5(__v: u32) -> Self
    where
        _Tp: js_objects::New<u32>,
    {
        Self { base: __optional_move_assign_base::<_Tp>::with_in_place_t_and__2::<u32>(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_value_4(__v: *mut _Tp) -> Self {
        Self { base: __optional_move_assign_base::with_in_place_t_and__4(IN_PLACE, __v) }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn from_value_3<T: Copy, U: Copy>(__v: T) -> Self
    where
        _Tp: api::New<T, U>,
    {
        Self { base: __optional_move_assign_base::<_Tp>::with_in_place_t_and__3::<T, U>(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: nullopt_t) -> *mut Self {
        OptionalDestructBaseTrue::reset(&raw mut (*this).base.base.base.base.base.base);
        this
    }

    #[inline]
    pub unsafe fn assign_optional(this: *mut Self, other: *const Self) -> *mut Self {
        __optional_move_assign_base::assign(
            this as *mut __optional_move_assign_base<_Tp>,
            other as *const __optional_move_assign_base<_Tp>,
        );
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        __optional_move_assign_base::assign_move(
            this as *mut __optional_move_assign_base<_Tp>,
            other as *mut __optional_move_assign_base<_Tp>,
        );
        this
    }

    #[inline]
    pub unsafe fn assign_value(this: *mut Self, __v: _Tp) -> *mut Self {
        if (*this).base.base.base.base.base.has_value() {
            *__optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_mut(
                &raw mut (*this).base.base.base.base.base,
            ) = __v;
        } else {
            __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__construct_with_arg(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn assign_value_3(this: *mut Self, __v: *mut _Tp) -> *mut Self {
        if __optional_storage_base::has_value_2(&raw const (*this).base.base.base.base.base) {
            *__optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_mut(
                &raw mut (*this).base.base.base.base.base,
            ) = *__v;
        } else {
            __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__construct_with_arg_2(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn assign_value_2(this: *mut Self, __v: _Tp) -> *mut Self {
        if __optional_storage_base::has_value_2(&raw const (*this).base.base.base.base.base) {
            *__optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_mut(
                &raw mut (*this).base.base.base.base.base,
            ) = __v;
        } else {
            __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__construct_with_arg(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn assign_value_move<_Up: Copy>(this: *mut Self, __v: _Up) -> *mut Self
    where
        _Tp: api::New<_Up, String>,
    {
        if (*this).base.base.base.base.base.has_value() {
            *__optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_mut(
                &raw mut (*this).base.base.base.base.base,
            ) = <_Tp as api::New<_Up, String>>::new(__v);
        } else {
            __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__construct_2::<_Up>(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn emplace(this: *mut Self, __args: *mut _Tp) -> *mut _Tp {
        OptionalDestructBaseTrue::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__construct_with_arg(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn emplace_0_3(this: *mut Self) -> *mut _Tp
    where
        _Tp: v8_maybe::New,
    {
        OptionalDestructBaseTrue::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__construct(
            &raw mut (*this).base.base.base.base.base,
        );
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn emplace_0_2(this: *mut Self, __args: *const _Tp) -> *mut _Tp {
        OptionalDestructBaseTrue::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__construct_with_arg(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn emplace_2<_Args0: Copy, _Args1: Copy, T: Copy>(
        this: *mut Self,
        __args: *mut T,
        __args_2: *mut _Args1,
    ) -> *mut _Tp
    where
        *mut _Tp: memory::ConstructAt<T, _Args1, _Args0, _Args1>,
    {
        OptionalDestructBaseTrue::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__construct_with_2_args::<
            _Args0,
            _Args1,
            T,
            _Args1,
        >(&raw mut (*this).base.base.base.base.base, *__args, *__args_2);
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn emplace_0<T: Copy>(this: *mut Self, __args: *mut T) -> *mut _Tp
    where
        _Tp: NewWithZone<T, (), false, (), (), false>,
    {
        OptionalDestructBaseTrue::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__construct_with_arg_4::<T>(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn deref(this: *const Self) -> *const _Tp {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:499: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get(
            &raw const (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn deref_2(this: *const Self) -> *const _Tp {
        rt::check!(__optional_storage_base::has_value_2(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:499: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get(
            &raw const (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn deref_mut_2(this: *mut Self) -> *mut _Tp {
        rt::check!(__optional_storage_base::has_value_2(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn deref_mut(this: *mut Self) -> *mut _Tp {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn deref_move(this: *mut Self) -> *mut _Tp {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:509: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn deref_move_2(this: *mut Self) -> *mut _Tp {
        rt::check!(__optional_storage_base::has_value_2(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:509: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn arrow(this: *const Self) -> *const _Tp {
        rt::check!(__optional_storage_base::has_value_2(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:518: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get(
            &raw const (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn arrow_2(this: *const Self) -> *const _Tp {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:518: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get(
            &raw const (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn arrow_mut(this: *mut Self) -> *mut _Tp {
        rt::check!(__optional_storage_base::has_value_2(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:523: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn arrow_mut_2(this: *mut Self) -> *mut _Tp {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:523: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn value(this: *const Self) -> *const _Tp {
        if !(*this).base.base.base.base.base.has_value() {
            __throw_bad_optional_access_2();
        }
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get(
            &raw const (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn value_2(this: *const Self) -> *const _Tp {
        if !__optional_storage_base::has_value_2(&raw const (*this).base.base.base.base.base) {
            __throw_bad_optional_access_2();
        }
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get(
            &raw const (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn value_mut(this: *mut Self) -> *mut _Tp {
        if !(*this).base.base.base.base.base.has_value() {
            __throw_bad_optional_access_2();
        }
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn value_mut_2(this: *mut Self) -> *mut _Tp {
        if !__optional_storage_base::has_value_2(&raw const (*this).base.base.base.base.base) {
            __throw_bad_optional_access_2();
        }
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn value_move(this: *mut Self) -> *mut _Tp {
        if !(*this).base.base.base.base.base.has_value() {
            __throw_bad_optional_access_2();
        }
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn value_move_2(this: *mut Self) -> *mut _Tp {
        if !__optional_storage_base::has_value_2(&raw const (*this).base.base.base.base.base) {
            __throw_bad_optional_access_2();
        }
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.base.base.base.base.base.has_value() }

    #[inline]
    pub unsafe fn to_bool_2(this: *const Self) -> bool {
        __optional_storage_base::has_value_2(&raw const (*this).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn to_bool_3(this: *const Self) -> bool {
        __optional_storage_base::has_value_2(this as *const __optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>>)
    }

    #[inline]
    pub unsafe fn value_or(this: *const Self, __v: *mut _Tp) -> _Tp {
        if (*this).base.base.base.base.base.has_value() {
            *__optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get(
                &raw const (*this).base.base.base.base.base,
            )
        } else {
            *__v
        }
    }

    #[inline]
    pub unsafe fn value_or_move(this: *mut Self, __v: *mut _Tp) -> _Tp {
        if (*this).base.base.base.base.base.has_value() {
            *__optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_mut(
                &raw mut (*this).base.base.base.base.base,
            )
        } else {
            *__v
        }
    }
}

impl optional<usize> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: __optional_move_assign_base::<usize>::new_2() } }

    #[inline]
    pub unsafe fn from_nullopt_t_nullopt_t(p1: nullopt_t) -> Self {
        Self { base: __optional_move_assign_base::<usize>::new_2() }
    }

    #[inline]
    pub unsafe fn from_value_i32(__v: i32) -> Self {
        Self { base: __optional_move_assign_base::with_in_place_t_and__6(IN_PLACE, __v) }
    }
}

impl optional<u32> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: __optional_move_assign_base::<u32>::new_2() } }
}

impl optional<u8> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: __optional_move_assign_base::<u8>::new_2() } }

    #[inline]
    pub unsafe fn from_nullopt_t_nullopt_t(p1: nullopt_t) -> Self {
        Self { base: __optional_move_assign_base::<u8>::new_2() }
    }
}

impl optional<u16> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: __optional_move_assign_base::<u16>::new_2() } }
}

impl<T: Copy> optional<*mut T> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: __optional_move_assign_base::<*mut T>::new_2() } }

    #[inline]
    pub unsafe fn from_nullopt_t_nullopt_t(p1: nullopt_t) -> Self {
        Self { base: __optional_move_assign_base::<*mut T>::new_2() }
    }

    #[inline]
    pub unsafe fn from_value_ptr<U: Copy>(__v: *mut U) -> Self {
        Self { base: __optional_move_assign_base::with_in_place_t_and__ptr(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn assign_value_ptr<U: Copy>(this: *mut Self, __v: *mut U) -> *mut Self {
        if (*this).base.base.base.base.base.has_value() {
            *__optional_storage_base::<*mut T, OptionalDestructBaseTrue<*mut T>>::__get_mut(
                &raw mut (*this).base.base.base.base.base,
            ) = __v as *mut T;
        } else {
            __optional_storage_base::<*mut T, OptionalDestructBaseTrue<*mut T>>::__construct_ptr(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }
}

impl optional<MemoryRegion> {
    #[inline]
    pub unsafe fn construct_from_nullopt_t(this: *mut Self, p1: nullopt_t) {
        __optional_move_assign_base::construct(this as *mut __optional_move_assign_base<MemoryRegion>);
    }

    #[inline]
    pub unsafe fn construct_from_memory_region(this: *mut Self, __v: *mut MemoryRegion) {
        __optional_move_assign_base::<MemoryRegion>::construct_with_in_place_t(
            this as *mut __optional_move_assign_base<MemoryRegion>,
            IN_PLACE,
            __v,
        );
    }

    #[inline]
    pub unsafe fn deref_mut_memory_region(this: *mut Self) -> *mut MemoryRegion {
        rt::check!(__optional_storage_base::has_value_2(this as *const __optional_storage_base<MemoryRegion, OptionalDestructBaseTrue<MemoryRegion>>), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<MemoryRegion, OptionalDestructBaseTrue<MemoryRegion>>::__get_mut(
            this as *mut __optional_storage_base<MemoryRegion, OptionalDestructBaseTrue<MemoryRegion>>,
        )
    }

    #[inline]
    pub unsafe fn arrow_mut_memory_region(this: *mut Self) -> *mut MemoryRegion {
        rt::check!(__optional_storage_base::has_value_2(this as *const __optional_storage_base<MemoryRegion, OptionalDestructBaseTrue<MemoryRegion>>), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:523: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<MemoryRegion, OptionalDestructBaseTrue<MemoryRegion>>::__get_mut(
            this as *mut __optional_storage_base<MemoryRegion, OptionalDestructBaseTrue<MemoryRegion>>,
        )
    }
}

#[cfg(feature = "v8")]
impl OptionalZone {
    #[inline]
    pub unsafe fn construct_with_in_place_t<const N: usize>(
        this: *mut Self,
        p1: in_place_t,
        __args: *mut AccountingAllocator,
        __args_2: *const [i8; N],
    ) {
        OptionalMoveAssignBaseZone::construct_with_in_place_t_accounting_allocator(
            this as *mut OptionalMoveAssignBaseZone,
            IN_PLACE,
            __args,
            __args_2,
        );
    }
}

impl<_Tp: Copy> optional_2<_Tp, OptionalMoveBaseTrue<_Tp, __optional_copy_base<_Tp>>> {
    #[inline]
    pub unsafe fn from_value(__v: _Tp) -> Self {
        Self { base: OptionalMoveAssignBaseFalse::with_in_place_t::<_, _Tp>(IN_PLACE, __v), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_value_ref(__v: _Tp) -> Self {
        Self { base: OptionalMoveAssignBaseFalse::with_in_place_t::<_, *mut _Tp>(IN_PLACE, __v), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_value_2(__v: *mut _Tp) -> Self {
        Self { base: OptionalMoveAssignBaseFalse::with_in_place_t_in_place_t(IN_PLACE, __v), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn assign_value(this: *mut Self, __v: *mut _Tp) -> *mut Self
    where
        _Tp: AssignWithTuple,
    {
        if (*this).base.base.base.base.base.has_value() {
            <_Tp as AssignWithTuple>::assign(
                __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_mut(
                    &raw mut (*this).base.base.base.base.base,
                ),
                __v,
            );
        } else {
            __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__construct_with_arg(
                &raw mut (*this).base.base.base.base.base,
                *__v,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn emplace_ref<T: Copy, U: Copy, V: Copy>(this: *mut Self, __args: *mut T, __args_2: *mut U) -> *mut _Tp
    where
        *mut _Tp: memory::ConstructAt<T, U, *mut V, *mut U>,
    {
        OptionalDestructBaseTrue::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__construct_with_2_args::<*mut V, *mut U, T, U>(
            &raw mut (*this).base.base.base.base.base,
            *__args,
            *__args_2,
        );
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn emplace(this: *mut Self, __args: *mut _Tp) -> *mut _Tp {
        OptionalDestructBaseTrue::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__construct_with_arg_2(
            &raw mut (*this).base.base.base.base.base,
            __args,
        );
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn emplace_0(this: *mut Self, __args: *mut _Tp) -> *mut _Tp {
        OptionalDestructBaseTrue::reset(this as *mut OptionalDestructBaseTrue<_Tp>);
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__construct_with_arg_2(
            this as *mut __optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>>,
            __args,
        );
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_mut(
            this as *mut __optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>>,
        )
    }

    #[inline]
    pub unsafe fn emplace_in_place_index_t<_Args1: Copy, const N: usize>(
        this: *mut Self,
        __args: *const in_place_index_t<N>,
        __args_2: *mut _Args1,
    ) -> *mut _Tp
    where
        *mut _Tp: memory::ConstructAt<in_place_index_t<N>, _Args1, *const in_place_index_t<N>, _Args1>,
    {
        OptionalDestructBaseTrue::reset(this as *mut OptionalDestructBaseTrue<_Tp>);
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__construct_with_2_args::<
            *const in_place_index_t<N>,
            _Args1,
            in_place_index_t<N>,
            _Args1,
        >(this as *mut __optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>>, *__args, *__args_2);
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_mut(
            this as *mut __optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>>,
        )
    }

    #[inline]
    pub unsafe fn emplace_in_place_index_t_tuple<_Args1: Copy, const N: usize>(
        this: *mut Self,
        __args: *const in_place_index_t<N>,
        __args_2: *mut _Args1,
    ) -> *mut _Tp
    where
        *mut _Tp: memory::ConstructAt<in_place_index_t<N>, *mut _Args1, *const in_place_index_t<N>, _Args1>,
    {
        OptionalDestructBaseTrue::reset(this as *mut OptionalDestructBaseTrue<_Tp>);
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__construct_with_2_args::<
            *const in_place_index_t<N>,
            _Args1,
            in_place_index_t<N>,
            *mut _Args1,
        >(this as *mut __optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>>, *__args, __args_2);
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_mut(
            this as *mut __optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>>,
        )
    }

    #[inline]
    pub unsafe fn deref_mut(this: *mut Self) -> *mut _Tp {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn deref_mut_2(this: *mut Self) -> *mut _Tp {
        rt::check!(__optional_storage_base::has_value_2(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn deref_mut_3(this: *mut Self) -> *mut _Tp {
        rt::check!(__optional_storage_base::has_value_2(this as *const __optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>>), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_mut(
            this as *mut __optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>>,
        )
    }

    #[inline]
    pub unsafe fn deref_move_2(this: *mut Self) -> *mut _Tp {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:509: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn deref_move(this: *mut Self) -> *mut _Tp {
        rt::check!(__optional_storage_base::has_value_2(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:509: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn deref_move_3(this: *mut Self) -> *mut _Tp {
        rt::check!(__optional_storage_base::has_value_2(this as *const __optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>>), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:509: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_mut(
            this as *mut __optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>>,
        )
    }

    #[inline]
    pub unsafe fn arrow_mut_2(this: *mut Self) -> *mut _Tp {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:523: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn arrow_mut(this: *mut Self) -> *mut _Tp {
        rt::check!(__optional_storage_base::has_value_2(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:523: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn value_mut_2(this: *mut Self) -> *mut _Tp {
        if !(*this).base.base.base.base.base.has_value() {
            __throw_bad_optional_access_2();
        }
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn value_mut(this: *mut Self) -> *mut _Tp {
        if !__optional_storage_base::has_value_2(&raw const (*this).base.base.base.base.base) {
            __throw_bad_optional_access_2();
        }
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn to_bool_2(self) -> bool { self.base.base.base.base.base.has_value() }

    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool {
        __optional_storage_base::has_value_2(&raw const (*this).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn to_bool_3(this: *const Self) -> bool {
        __optional_storage_base::has_value_2(this as *const __optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>>)
    }
}

impl OptionalStringBasicString {
    #[inline]
    pub unsafe fn from_value_i8<const N: usize>(__v: *const [i8; N]) -> Self {
        Self {
            base: OptionalMoveAssignBaseStringBasicString::with_in_place_t_in_place_t_i8(IN_PLACE, __v),
            _of: PhantomData,
        }
    }
}

impl optional<string_view> {
    #[inline]
    pub unsafe fn from_value_i8<const N: usize>(__v: *const [i8; N]) -> Self {
        Self { base: __optional_move_assign_base::with_in_place_t_and__i8(IN_PLACE, __v) }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> optional_2<FunctionRef<T>, OptionalMoveBaseTrue<FunctionRef<T>, __optional_copy_base<FunctionRef<T>>>> {
    #[inline]
    pub unsafe fn from_value_try_reduce_array_map_closure<U: Copy>(__v: *mut U) -> Self
    where
        function_ref::FunctionRef<T>: function_ref::New<*const U, *const U>,
    {
        Self {
            base: OptionalMoveAssignBaseFalse::<
                FunctionRef<T>,
                OptionalMoveBaseTrue<FunctionRef<T>, __optional_copy_base<FunctionRef<T>>>,
            >::with_in_place_t_in_place_t_try_reduce_array_map_closure::<U>(IN_PLACE, __v),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn deref(this: *const Self) -> *const FunctionRef<T> {
        rt::check!(__optional_storage_base::has_value_2(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:499: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<FunctionRef<T>, OptionalDestructBaseTrue<FunctionRef<T>>>::__get(
            &raw const (*this).base.base.base.base.base,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> optional<MaybeDirectHandle<T>> {
    #[inline]
    pub unsafe fn from_value_null_maybe_type(__v: NullMaybeType) -> Self {
        Self { base: __optional_move_assign_base::with_in_place_t_and__2(IN_PLACE, __v) }
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy> optional<TNode<T>> {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn from_value_checked_node<U: Copy>(__v: *mut CodeAssemblerCheckedNode<U, true>) -> Self {
        Self { base: __optional_move_assign_base::with_in_place_t_and_checked_node(IN_PLACE, __v) }
    }
}

#[cfg(feature = "v8")]
impl optional<Type> {
    #[inline]
    pub unsafe fn from_value_word_type<const N: usize>(__v: *mut WordType<N>) -> Self {
        Self { base: __optional_move_assign_base::with_in_place_t_and__move(IN_PLACE, __v) }
    }

    /// LWG2756: conditionally explicit conversion from optional<_Up>&&
    #[inline]
    pub unsafe fn construct_from_optional<_Up: Copy>(this: *mut Self, __v: *mut optional<_Up>)
    where
        __optional_storage_base<Type, OptionalDestructBaseTrue<Type>>: ConstructFrom<_Up, optional<_Up>>,
    {
        let made = __optional_move_assign_base::<Type>::new();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made as *const u8,
            offset_of!(__optional_move_assign_base<Type>, base.base.base.base.base.__engaged) + size_of::<bool>(),
        );
        <__optional_storage_base<Type, OptionalDestructBaseTrue<Type>> as ConstructFrom<_Up, optional<_Up>>>::__construct_from(&raw mut (*this).base.base.base.base.base, __v);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> optional<InterpreterThread<T>> {
    #[inline]
    pub unsafe fn assign_value_interpreter_thread(this: *mut Self, __v: *mut InterpreterThread<T>) -> *mut Self {
        if __optional_storage_base::has_value_2(&raw const (*this).base.base.base.base.base) {
            InterpreterThread::assign(__optional_storage_base::<InterpreterThread<T>, OptionalDestructBaseTrue<InterpreterThread<T>>>::__get_mut(&raw mut (*this).base.base.base.base.base), __v);
        } else {
            __optional_storage_base::<InterpreterThread<T>, OptionalDestructBaseTrue<InterpreterThread<T>>>::__construct_with_arg_2(&raw mut (*this).base.base.base.base.base, __v);
        }
        this
    }
}

impl OptionalStream {
    #[inline]
    pub unsafe fn emplace_string(this: *mut Self, __args: *mut string) -> *mut Stream {
        __optional_destruct_base::reset(this as *mut __optional_destruct_base<Stream>);
        __optional_storage_base::<Stream, __optional_destruct_base<Stream>>::__construct_string_ref(
            this as *mut __optional_storage_base<Stream, __optional_destruct_base<Stream>>,
            __args,
        );
        __optional_storage_base::<Stream, __optional_destruct_base<Stream>>::__get_mut(
            this as *mut __optional_storage_base<Stream, __optional_destruct_base<Stream>>,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy> optional<variant_2<__traits<T, U>, V>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn emplace_in_place_index_t<_Args1: Copy, const N: usize>(
        this: *mut Self,
        __args: *const in_place_index_t<N>,
        __args_2: *mut _Args1,
    ) -> *mut variant_2<__traits<T, U>, V>
    where
        variant_2<__traits<T, U>, V>: NewWithInPlaceIndexTAndArgsI8<N, _Args1, _Args1>,
    {
        OptionalDestructBaseTrue::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<variant_2<__traits<T, U>, V>, OptionalDestructBaseTrue<variant_2<__traits<T, U>, V>>>::__construct_with_2_args::<*const in_place_index_t<N>, _Args1, in_place_index_t<N>, _Args1>(&raw mut (*this).base.base.base.base.base, *__args, *__args_2);
        __optional_storage_base::<variant_2<__traits<T, U>, V>, OptionalDestructBaseTrue<variant_2<__traits<T, U>, V>>>::__get_mut(&raw mut (*this).base.base.base.base.base)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    optional_2<
        variant<T, __copy_constructor<T, U>>,
        __optional_move_base<
            variant<T, __copy_constructor<T, U>>,
            __optional_destruct_base<variant<T, __copy_constructor<T, U>>>,
        >,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn emplace_in_place_index_t<_Args1: Copy, const N: usize>(
        this: *mut Self,
        __args: *const in_place_index_t<N>,
        __args_2: *mut _Args1,
    ) -> *mut variant<T, __copy_constructor<T, U>>
    where
        *mut variant<T, __copy_constructor<T, U>>:
            memory::ConstructAt<in_place_index_t<N>, *mut _Args1, *const in_place_index_t<N>, _Args1>,
        VisitationBase: VisitAlt<T, U, DestroyClosure<T>, *mut __dtor<T, U>>,
        U: Destroy,
    {
        __optional_destruct_base::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<
            variant<T, __copy_constructor<T, U>>,
            __optional_destruct_base<variant<T, __copy_constructor<T, U>>>,
        >::__construct_with_2_args::<*const in_place_index_t<N>, _Args1, in_place_index_t<N>, *mut _Args1>(
            &raw mut (*this).base.base.base.base.base,
            *__args,
            __args_2,
        );
        __optional_storage_base::<
            variant<T, __copy_constructor<T, U>>,
            __optional_destruct_base<variant<T, __copy_constructor<T, U>>>,
        >::__get_mut(&raw mut (*this).base.base.base.base.base)
    }
}

impl<_Tp: Copy, T: Copy> optional_2<_Tp, __optional_move_base<_Tp, T>> {
    #[inline]
    pub unsafe fn emplace_with_2_args<_Args0: Copy, _Args1: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        __args: *mut U,
        __args_2: *mut V,
    ) -> *mut _Tp
    where
        T: Reset,
        __optional_storage_base<_Tp, T>: ConstructWith2Args<U, V, _Args0, _Args1> + Get<_Tp>,
    {
        <T as Reset>::reset(&raw mut (*this).base.base.base.base.base.base);
        <__optional_storage_base<_Tp, T> as ConstructWith2Args<U, V, _Args0, _Args1>>::__construct(
            &raw mut (*this).base.base.base.base.base,
            *__args,
            *__args_2,
        );
        <__optional_storage_base<_Tp, T> as Get<_Tp>>::__get(&raw mut (*this).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn arrow(this: *const Self) -> *const _Tp
    where
        __optional_storage_base<_Tp, T>: HasValue + Get_2<_Tp>,
    {
        rt::check!(<__optional_storage_base<_Tp, T> as HasValue>::has_value(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:518: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        <__optional_storage_base<_Tp, T> as Get_2<_Tp>>::__get(&raw const (*this).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn arrow_mut_2(this: *mut Self) -> *mut _Tp
    where
        __optional_storage_base<_Tp, T>: HasValue + Get<_Tp>,
    {
        rt::check!(<__optional_storage_base<_Tp, T> as HasValue>::has_value(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:523: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        <__optional_storage_base<_Tp, T> as Get<_Tp>>::__get(&raw mut (*this).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn value(this: *const Self) -> *const _Tp
    where
        __optional_storage_base<_Tp, T>: HasValue + Get_2<_Tp>,
    {
        if !<__optional_storage_base<_Tp, T> as HasValue>::has_value(&raw const (*this).base.base.base.base.base) {
            __throw_bad_optional_access_2();
        }
        <__optional_storage_base<_Tp, T> as Get_2<_Tp>>::__get(&raw const (*this).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn value_mut(this: *mut Self) -> *mut _Tp
    where
        __optional_storage_base<_Tp, T>: HasValue + Get<_Tp>,
    {
        if !<__optional_storage_base<_Tp, T> as HasValue>::has_value(&raw const (*this).base.base.base.base.base) {
            __throw_bad_optional_access_2();
        }
        <__optional_storage_base<_Tp, T> as Get<_Tp>>::__get(&raw mut (*this).base.base.base.base.base)
    }
}

#[cfg(feature = "v8")]
impl OptionalMainAllocator {
    #[inline]
    pub unsafe fn emplace_ref_ptr<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        __args: *mut *mut T,
        __args_2: *mut *mut U,
        __args_3: *const V,
    ) -> *mut MainAllocator
    where
        __optional_storage_base<MainAllocator, __optional_destruct_base<MainAllocator>>:
            ConstructWith3Args<*mut T, *mut U, V, *mut *mut T, *mut U, *const V>,
    {
        __optional_destruct_base::reset(this as *mut __optional_destruct_base<MainAllocator>);
        <__optional_storage_base<MainAllocator, __optional_destruct_base<MainAllocator>> as ConstructWith3Args<
            *mut T,
            *mut U,
            V,
            *mut *mut T,
            *mut U,
            *const V,
        >>::__construct(
            this as *mut __optional_storage_base<MainAllocator, __optional_destruct_base<MainAllocator>>,
            *__args,
            *__args_2,
            *__args_3,
        );
        __optional_storage_base::<MainAllocator, __optional_destruct_base<MainAllocator>>::__get_mut(
            this as *mut __optional_storage_base<MainAllocator, __optional_destruct_base<MainAllocator>>,
        )
    }

    #[inline]
    pub unsafe fn emplace_local_heap<T: Copy>(
        this: *mut Self,
        __args: *mut *mut LocalHeap,
        __args_2: *mut *mut T,
        __args_3: *const StrongAlias<IsNewGenerationTag, bool>,
        __args_4: *const *mut LinearAllocationArea,
    ) -> *mut MainAllocator
    where
        __optional_storage_base<MainAllocator, __optional_destruct_base<MainAllocator>>: ConstructWith4Args<T, *mut T>,
    {
        __optional_destruct_base::reset(this as *mut __optional_destruct_base<MainAllocator>);
        <__optional_storage_base<MainAllocator, __optional_destruct_base<MainAllocator>> as ConstructWith4Args<
            T,
            *mut T,
        >>::__construct(
            this as *mut __optional_storage_base<MainAllocator, __optional_destruct_base<MainAllocator>>,
            *__args,
            *__args_2,
            *__args_3,
            *__args_4,
        );
        __optional_storage_base::<MainAllocator, __optional_destruct_base<MainAllocator>>::__get_mut(
            this as *mut __optional_storage_base<MainAllocator, __optional_destruct_base<MainAllocator>>,
        )
    }
}

#[cfg(feature = "v8")]
impl OptionalRwxMemoryWriteScope {
    #[inline]
    pub unsafe fn emplace_i8<const N: usize>(this: *mut Self, __args: *const [i8; N]) -> *mut RwxMemoryWriteScope {
        __optional_destruct_base::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<RwxMemoryWriteScope, __optional_destruct_base<RwxMemoryWriteScope>>::__construct_i8_array(&raw mut (*this).base.base.base.base.base, __args);
        __optional_storage_base::<RwxMemoryWriteScope, __optional_destruct_base<RwxMemoryWriteScope>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    optional_2<CatchScopeImpl<T>, __optional_move_base<CatchScopeImpl<T>, __optional_destruct_base<CatchScopeImpl<T>>>>
{
    #[inline]
    pub unsafe fn emplace_assembler<U: Copy>(
        this: *mut Self,
        __args: *mut T,
        __args_2: *mut *mut Block,
    ) -> *mut CatchScopeImpl<T>
    where
        CatchScopeImpl<T>: compiler::New<*mut T, *mut Block> + Dtor<(), (), (), 0, 0, 0>,
    {
        __optional_destruct_base::<CatchScopeImpl<T>>::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<CatchScopeImpl<T>, __optional_destruct_base<CatchScopeImpl<T>>>::__construct_with_2_args::<*mut T, *mut U, *mut T, *mut Block>(&raw mut (*this).base.base.base.base.base, __args, *__args_2);
        __optional_storage_base::<CatchScopeImpl<T>, __optional_destruct_base<CatchScopeImpl<T>>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<_Up: Copy>
    optional_2<ZoneVector<_Up>, __optional_move_base<ZoneVector<_Up>, __optional_destruct_base<ZoneVector<_Up>>>>
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn emplace_with_il(
        this: *mut Self,
        __il: initializer_list<_Up>,
        __args: *mut *mut Zone,
    ) -> *mut ZoneVector<_Up>
    where
        _Up: zone_containers::Destroy,
        *mut ZoneVector<_Up>:
            memory::ConstructAt<initializer_list<_Up>, *mut Zone, *mut initializer_list<_Up>, *mut Zone>,
    {
        __optional_destruct_base::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<ZoneVector<_Up>, __optional_destruct_base<ZoneVector<_Up>>>::__construct_with_2_args::<
            *mut initializer_list<_Up>,
            *mut Zone,
            initializer_list<_Up>,
            *mut Zone,
        >(&raw mut (*this).base.base.base.base.base, __il, *__args);
        __optional_storage_base::<ZoneVector<_Up>, __optional_destruct_base<ZoneVector<_Up>>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }
}

#[cfg(feature = "torque_base")]
impl<T: Copy> optional<*mut Binding<T>> {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __opt: *mut Self) {
        if (*this).base.base.base.base.base.has_value() == (*__opt).base.base.base.base.base.has_value() {
            if (*this).base.base.base.base.base.has_value() {
                swap_mut::<*mut Binding<T>>(
                    __optional_storage_base::<*mut Binding<T>, OptionalDestructBaseTrue<*mut Binding<T>>>::__get_mut(
                        &raw mut (*this).base.base.base.base.base,
                    ),
                    __optional_storage_base::<*mut Binding<T>, OptionalDestructBaseTrue<*mut Binding<T>>>::__get_mut(
                        &raw mut (*__opt).base.base.base.base.base,
                    ),
                );
            }
        } else if (*this).base.base.base.base.base.has_value() {
            __optional_storage_base::<*mut Binding<T>, OptionalDestructBaseTrue<*mut Binding<T>>>::__construct_with_arg_3(&raw mut (*__opt).base.base.base.base.base, *__optional_storage_base::<*mut Binding<T>, OptionalDestructBaseTrue<*mut Binding<T>>>::__get_mut(&raw mut (*this).base.base.base.base.base));
            OptionalDestructBaseTrue::reset(&raw mut (*this).base.base.base.base.base.base);
        } else {
            __optional_storage_base::<*mut Binding<T>, OptionalDestructBaseTrue<*mut Binding<T>>>::__construct_with_arg_3(&raw mut (*this).base.base.base.base.base, *__optional_storage_base::<*mut Binding<T>, OptionalDestructBaseTrue<*mut Binding<T>>>::__get_mut(&raw mut (*__opt).base.base.base.base.base));
            OptionalDestructBaseTrue::reset(&raw mut (*__opt).base.base.base.base.base.base);
        }
    }
}

impl optional<f64> {
    #[inline]
    pub unsafe fn value_or_2(this: *const Self, __v: *mut i32) -> f64 {
        if (*this).base.base.base.base.base.has_value() {
            *__optional_storage_base::<f64, OptionalDestructBaseTrue<f64>>::__get(
                &raw const (*this).base.base.base.base.base,
            )
        } else {
            *__v as f64
        }
    }
}

#[cfg(feature = "v8")]
impl OptionalString16 {
    #[inline]
    pub unsafe fn value_or<T: Copy>(ret: *mut String16, this: *const Self, __v: T)
    where
        String16: NewWithZone<T, (), false, (), (), false>,
    {
        *ret = if __optional_storage_base::<String16, __optional_destruct_base<String16>>::has_value(
            &raw const (*this).base.base.base.base.base,
        ) {
            String16::new_copy(__optional_storage_base::<String16, __optional_destruct_base<String16>>::__get(
                &raw const (*this).base.base.base.base.base,
            ))
        } else {
            <String16 as NewWithZone<T, (), false, (), (), false>>::new(__v)
        };
    }
}

impl rt::Destroy for OptionalCord {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCord) { OptionalCord::destroy(this) }
}

impl rt::Destroy for OptionalStringBasicString {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalStringBasicString) { OptionalStringBasicString::destroy(this) }
}

impl<_Tp: Copy, T: Copy> v8_maybe::New for optional_2<_Tp, T>
where
    T: New,
{
    #[inline(always)]
    unsafe fn new() -> Self { optional_2::<_Tp, T>::new() }
}

impl<_Tp: Copy> v8_maybe::New for optional<_Tp> {
    #[inline(always)]
    unsafe fn new() -> Self { optional::<_Tp>::new() }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    Ctor<
        *mut optional_2<
            DictionaryEntry<T>,
            __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
        >,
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
    >
    for optional_2<
        DictionaryEntry<T>,
        __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
    >
where
    T: NewWithZone<*mut T, (), false, (), (), false>,
{
    #[inline(always)]
    unsafe fn ctor(this: *mut Self, other: *mut Self) {
        optional_2::<
            DictionaryEntry<T>,
            __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
        >::construct_move(this, other)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy>
    Ctor<
        *mut optional_2<
            function<*mut vector<T, allocator<T>>>,
            __optional_move_base<
                function<*mut vector<T, allocator<T>>>,
                __optional_destruct_base<function<*mut vector<T, allocator<T>>>>,
            >,
        >,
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
    >
    for optional_2<
        function<*mut vector<T, allocator<T>>>,
        __optional_move_base<
            function<*mut vector<T, allocator<T>>>,
            __optional_destruct_base<function<*mut vector<T, allocator<T>>>>,
        >,
    >
where
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
{
    #[inline(always)]
    unsafe fn ctor(this: *mut Self, other: *mut Self) {
        optional_2::<
            function<*mut vector<T, allocator<T>>>,
            __optional_move_base<
                function<*mut vector<T, allocator<T>>>,
                __optional_destruct_base<function<*mut vector<T, allocator<T>>>>,
            >,
        >::construct_move(this, other)
    }
}

rt::forward!(OptionalStringBasicString as Ctor<*mut OptionalStringBasicString, 0, (), (), (), (), (), (), (), (), (), ()>: ctor(this: *mut Self, other: *mut Self) = Self::construct_move);

impl<T: Copy>
    Ctor<
        *mut optional_2<
            vector<T, allocator<T>>,
            __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
        >,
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
    >
    for optional_2<
        vector<T, allocator<T>>,
        __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
    >
{
    #[inline(always)]
    unsafe fn ctor(this: *mut Self, other: *mut Self) {
        optional_2::<
            vector<T, allocator<T>>,
            __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
        >::construct_move(this, other)
    }
}

#[cfg(feature = "v8")]
rt::forward!(optional_2<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule> as Ctor<*mut optional_2<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule>, 0, (), (), (), (), (), (), (), (), (), ()>: ctor(this: *mut Self, other: *mut Self) = Self::construct_move);
#[cfg(feature = "v8")]
rt::forward!(OptionalJitPageReference as Ctor<*mut OptionalJitPageReference, 0, (), (), (), (), (), (), (), (), (), ()>: ctor(this: *mut Self, other: *mut Self) = Self::construct_move);
#[cfg(feature = "v8")]
rt::forward!(OptionalString16 as Ctor<*mut OptionalString16, 0, (), (), (), (), (), (), (), (), (), ()>: ctor(this: *mut Self, other: *mut Self) = Self::construct_move);
#[cfg(feature = "unittests")]
rt::forward!(OptionalASTNode as Ctor<*mut OptionalASTNode, 0, (), (), (), (), (), (), (), (), (), ()>: ctor(this: *mut Self, other: *mut Self) = Self::construct_move_optional_move_2);
#[cfg(feature = "v8")]
rt::forward!(optional_2<ZoneMapLess<i32, i32>, OptionalMoveBaseI32ZoneMap> as Ctor<*mut optional_2<ZoneMapLess<i32, i32>, OptionalMoveBaseI32ZoneMap>, 0, (), (), (), (), (), (), (), (), (), ()>: ctor(this: *mut Self, other: *mut Self) = Self::construct_move_optional_move_2);
#[cfg(feature = "v8")]
rt::forward!(optional_2<PendingSplice<MaglevGraphOptimizer>, OptionalMoveBasePendingSplice_2> as Ctor<*mut optional_2<PendingSplice<MaglevGraphOptimizer>, OptionalMoveBasePendingSplice_2>, 0, (), (), (), (), (), (), (), (), (), ()>: ctor(this: *mut Self, other: *mut Self) = Self::construct_move_optional_move_2);
#[cfg(feature = "v8")]
rt::forward!(OptionalVariable as Ctor<*mut OptionalVariable, 0, (), (), (), (), (), (), (), (), (), ()>: ctor(this: *mut Self, other: *mut Self) = Self::construct_move_variable);

impl<_Tp: Copy, T: Copy> NewWithZone<nullopt_t, (), false, (), (), false> for optional_2<_Tp, T>
where
    T: New,
{
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional_2::<_Tp, T>::from_nullopt_t(p1) }
}

impl<_Tp: Copy> NewWithZone<nullopt_t, (), false, (), (), false> for optional<_Tp> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<_Tp>::from_nullopt_t(p1) }
}

impl<T: Copy> declarable::New for optional<*const T> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<*const T>::from_nullopt_t_nullopt_t(p1) }
}

impl<T: Copy> declarable::New for optional<*mut T> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<*mut T>::from_nullopt_t_nullopt_t(p1) }
}

impl<_Tp: Copy> NewWithValueUCollationResult<_Tp, *mut _Tp> for optional<_Tp> {
    #[inline(always)]
    unsafe fn new(__v: _Tp) -> Self { optional::<_Tp>::from_value_ref(__v) }
}

impl<_Tp: Copy> NewWithValueUCollationResult<_Tp, *mut _Tp>
    for optional_2<_Tp, OptionalMoveBaseTrue<_Tp, __optional_copy_base<_Tp>>>
{
    #[inline(always)]
    unsafe fn new(__v: _Tp) -> Self {
        optional_2::<_Tp, OptionalMoveBaseTrue<_Tp, __optional_copy_base<_Tp>>>::from_value_ref(__v)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(OptionalElementOfImplCorpusTypeTupleCopyableAny as NewWithValue<tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>, *mut tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>>: new(__v: *mut tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>) -> Self = Self::from_value_element_of_impl_corpus_type);
#[cfg(feature = "unittests")]
rt::forward!(OptionalI32TupleU8 as NewWithValue<TupleI32I32U8, *mut TupleI32I32U8>: new(__v: *mut TupleI32I32U8) -> Self = Self::from_value_i32_ref);

#[cfg(feature = "unittests")]
impl<T: Copy> NewWithValue<vector<T, allocator<T>>, *mut vector<T, allocator<T>>>
    for optional_2<
        vector<T, allocator<T>>,
        __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
    >
where
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn new(__v: *mut vector<T, allocator<T>>) -> Self {
        optional_2::<
            vector<T, allocator<T>>,
            __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
        >::from_value_vector_ref(__v)
    }
}

#[cfg(feature = "v8")]
rt::forward!(optional<u32> as NewWithDynamicImportData<*const optional<Unit>, Unit, (), ()>: new(__v: *const optional<Unit>) -> Self = Self::from_optional_copy);

#[cfg(feature = "v8")]
pub trait ConstructFrom<T, _That>: Sized {
    unsafe fn __construct_from(
        this: *mut __optional_storage_base<Type, OptionalDestructBaseTrue<Type>>,
        __opt: *mut _That,
    );
}

impl<_Tp: Copy> OpAssign<*const optional<_Tp>, (), (), ()> for optional<_Tp> {
    #[inline(always)]
    unsafe fn op_assign(this: *mut Self, other: *const Self) -> *mut Self {
        optional::<_Tp>::assign_optional(this, other)
    }
}

pub trait AssignMove: Sized {
    unsafe fn assign_move(this: *mut Self, __opt: *mut Self) -> *mut Self;
}

#[cfg(feature = "v8")]
rt::forward!(optional_2<PendingSplice<MaglevGraphOptimizer>, OptionalMoveBasePendingSplice_2> as utility::AssignMove: assign_move(this: *mut Self, other: *mut Self) -> *mut Self = Self::assign_move_pending_splice);

pub trait AssignMoveOperationStateLiveness: Sized {
    unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self;
}

pub trait AssignWithTuple: Sized {
    unsafe fn assign(this: *mut Self, __tuple: *const Self) -> *mut Self;
}

pub trait Reset: Sized {
    unsafe fn reset(this: *mut Self);
}

pub trait Get<_Tp>: Sized {
    unsafe fn __get(this: *mut Self) -> *mut _Tp;
}

pub trait ConstructWith2Args<T, U, _Args0, _Args1>: Sized {
    unsafe fn __construct(this: *mut Self, __args: T, __args_2: U);
}

pub trait ConstructWith3Args<T, U, V, _Args0, _Args1, _Args2>: Sized {
    unsafe fn __construct(this: *mut Self, __args: T, __args_2: U, __args_3: V);
}

pub trait Construct: Sized {
    unsafe fn __construct(this: *mut Self);
}

#[cfg(feature = "v8")]
pub trait ConstructWith4Args<T, _Args1>: Sized {
    unsafe fn __construct(
        this: *mut __optional_storage_base<MainAllocator, __optional_destruct_base<MainAllocator>>,
        __args: *mut LocalHeap,
        __args_2: _Args1,
        __args_3: StrongAlias<IsNewGenerationTag, bool>,
        __args_4: *mut LinearAllocationArea,
    );
}

impl<_Tp: Copy, T: Copy> Emplace<_Tp, T> for optional<_Tp> {
    #[inline(always)]
    unsafe fn emplace(this: *mut Self, __args: *mut _Tp) -> *mut _Tp { optional::<_Tp>::emplace(this, __args) }
}

#[cfg(feature = "unittests")]
rt::forward!(OptionalCopyableAny as Emplace<CopyableAny, CopyableAny>: emplace(this: *mut Self, __args: *mut CopyableAny) -> *mut CopyableAny = Self::emplace);
rt::forward!(OptionalStringBasicString as Emplace<string, string>: emplace(this: *mut Self, __args: *mut string) -> *mut string = Self::emplace);
#[cfg(feature = "unittests")]
rt::forward!(OptionalCopyableAnyTupleCopyableAny as Emplace<TupleCopyableAnyCopyableAny, TupleCopyableAnyCopyableAny>: emplace(this: *mut Self, __args: *mut TupleCopyableAnyCopyableAny) -> *mut TupleCopyableAnyCopyableAny = Self::emplace);
#[cfg(feature = "unittests")]
rt::forward!(OptionalCopyableAnyTuple as Emplace<TupleCopyableAny, TupleCopyableAny>: emplace(this: *mut Self, __args: *mut TupleCopyableAny) -> *mut TupleCopyableAny = Self::emplace);

impl<T: Copy> Emplace<vector<T, allocator<T>>, vector<T, allocator<T>>>
    for optional_2<
        vector<T, allocator<T>>,
        __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
    >
{
    #[inline(always)]
    unsafe fn emplace(this: *mut Self, __args: *mut vector<T, allocator<T>>) -> *mut vector<T, allocator<T>> {
        optional_2::<
            vector<T, allocator<T>>,
            __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
        >::emplace(this, __args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(optional_2<CppGCManagedPtr<NativeModule>, OptionalMoveBaseCppGCManagedPtr> as Emplace<CppGCManagedPtr<NativeModule>, CppGCManagedPtr<NativeModule>>: emplace(this: *mut Self, __args: *mut CppGCManagedPtr<NativeModule>) -> *mut CppGCManagedPtr<NativeModule> = Self::emplace);
#[cfg(feature = "v8")]
rt::forward!(OptionalCompilationEnv as Emplace<CompilationEnv, CompilationEnv>: emplace(this: *mut Self, __args: *mut CompilationEnv) -> *mut CompilationEnv = Self::emplace);
#[cfg(feature = "unittests")]
rt::forward!(OptionalASTNode as Emplace<ASTNode, ASTNode>: emplace(this: *mut Self, __args: *mut ASTNode) -> *mut ASTNode = Self::emplace_0);
#[cfg(feature = "shell")]
rt::forward!(OptionalSharedValueConveyor as Emplace<SharedValueConveyor, SharedValueConveyor>: emplace(this: *mut Self, __args: *mut SharedValueConveyor) -> *mut SharedValueConveyor = Self::emplace_0);
#[cfg(feature = "unittests")]
rt::forward!(OptionalCopyableAnyList as Emplace<list<CopyableAny, allocator<CopyableAny>>, list<CopyableAny, allocator<CopyableAny>>>: emplace(this: *mut Self, __args: *mut list<CopyableAny, allocator<CopyableAny>>) -> *mut list<CopyableAny, allocator<CopyableAny>> = Self::emplace_list_2);
#[cfg(feature = "unittests")]
rt::forward!(OptionalU8ListTuple as Emplace<list<TupleU8ListU8, allocator<TupleU8ListU8>>, list<TupleU8ListU8, allocator<TupleU8ListU8>>>: emplace(this: *mut Self, __args: *mut list<TupleU8ListU8, allocator<TupleU8ListU8>>) -> *mut list<TupleU8ListU8, allocator<TupleU8ListU8>> = Self::emplace_list_2);
#[cfg(feature = "unittests")]
rt::forward!(OptionalVariantTuple as Emplace<list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>, list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>>: emplace(this: *mut Self, __args: *mut list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>) -> *mut list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>> = Self::emplace_list_2);
#[cfg(feature = "unittests")]
rt::forward!(OptionalTupleVariantList as Emplace<list<VariantVariant, allocator<VariantVariant>>, list<VariantVariant, allocator<VariantVariant>>>: emplace(this: *mut Self, __args: *mut list<VariantVariant, allocator<VariantVariant>>) -> *mut list<VariantVariant, allocator<VariantVariant>> = Self::emplace_list_2);
rt::forward!(OptionalElementOfImplCorpusTypeList as Emplace<list<ElementOfImplCorpusType, allocator<usize>>, list<ElementOfImplCorpusType, allocator<usize>>>: emplace(this: *mut Self, __args: *mut list<ElementOfImplCorpusType, allocator<usize>>) -> *mut list<ElementOfImplCorpusType, allocator<usize>> = Self::emplace_list);
rt::forward!(OptionalI32List as Emplace<list<i32, allocator<i32>>, list<i32, allocator<i32>>>: emplace(this: *mut Self, __args: *mut list<i32, allocator<i32>>) -> *mut list<i32, allocator<i32>> = Self::emplace_list);
rt::forward!(OptionalElementOfImplCorpusTypeListElementOfImplCorpusType as Emplace<ListElementOfImplCorpusType, ListElementOfImplCorpusType>: emplace(this: *mut Self, __args: *mut ListElementOfImplCorpusType) -> *mut ListElementOfImplCorpusType = Self::emplace_list);
#[cfg(feature = "unittests")]
rt::forward!(OptionalElementOfImplCorpusTypeListU8 as Emplace<list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>, list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>>: emplace(this: *mut Self, __args: *mut list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>) -> *mut list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>> = Self::emplace_list);
#[cfg(feature = "unittests")]
rt::forward!(OptionalElementOfImplCorpusTypeVariant as Emplace<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>, list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>: emplace(this: *mut Self, __args: *mut list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>) -> *mut list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>> = Self::emplace_list);
#[cfg(feature = "unittests")]
rt::forward!(OptionalElementOfImplCorpusTypeVariantList as Emplace<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>, list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>: emplace(this: *mut Self, __args: *mut list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>) -> *mut list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>> = Self::emplace_list);
#[cfg(feature = "unittests")]
rt::forward!(OptionalU8List as Emplace<list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>, list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>>: emplace(this: *mut Self, __args: *mut list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>) -> *mut list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>> = Self::emplace_list);
#[cfg(feature = "unittests")]
rt::forward!(OptionalCopyableAnyTupleCopyableAnyCopyableAny_2 as Emplace<tuple<CopyableAny, CopyableAny, CopyableAny>, tuple<CopyableAny, CopyableAny, CopyableAny>>: emplace(this: *mut Self, __args: *mut tuple<CopyableAny, CopyableAny, CopyableAny>) -> *mut tuple<CopyableAny, CopyableAny, CopyableAny> = Self::emplace_copyable_any);

impl<_Tp: Copy> Deref_2<_Tp> for optional<_Tp> {
    #[inline(always)]
    unsafe fn deref(this: *mut Self) -> *mut _Tp { optional::<_Tp>::deref_mut(this) }
}

impl<_Tp: Copy> Deref_2<_Tp> for optional_2<_Tp, OptionalMoveBaseTrue<_Tp, __optional_copy_base<_Tp>>> {
    #[inline(always)]
    unsafe fn deref(this: *mut Self) -> *mut _Tp {
        optional_2::<_Tp, OptionalMoveBaseTrue<_Tp, __optional_copy_base<_Tp>>>::deref_mut(this)
    }
}

impl<_Tp: Copy> aggregate_of_impl::Deref_2<_Tp> for optional<_Tp> {
    #[inline(always)]
    unsafe fn deref(this: *mut Self) -> *mut _Tp { optional::<_Tp>::deref_move(this) }
}

impl<_Tp: Copy> aggregate_of_impl::Deref_2<_Tp>
    for optional_2<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>
{
    #[inline(always)]
    unsafe fn deref(this: *mut Self) -> *mut _Tp {
        optional_2::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::deref_move(this)
    }
}

impl<_Tp: Copy> aggregate_of_impl::Deref_2<_Tp>
    for optional_2<_Tp, OptionalMoveBaseTrue<_Tp, __optional_copy_base<_Tp>>>
{
    #[inline(always)]
    unsafe fn deref(this: *mut Self) -> *mut _Tp {
        optional_2::<_Tp, OptionalMoveBaseTrue<_Tp, __optional_copy_base<_Tp>>>::deref_move_2(this)
    }
}

pub trait HasValue: Sized {
    unsafe fn has_value(this: *const Self) -> bool;
}

pub trait Get_2<_Tp>: Sized {
    unsafe fn __get(this: *const Self) -> *const _Tp;
}

impl<_Tp: Copy> ToBool for optional<_Tp> {
    #[inline(always)]
    unsafe fn to_bool(this: Self) -> bool { optional::<_Tp>::to_bool(this) }
}

impl<_Tp: Copy> ToBool_2 for optional<_Tp> {
    #[inline(always)]
    unsafe fn to_bool(this: *const Self) -> bool { optional::<_Tp>::to_bool_2(this) }
}

impl<_Tp: Copy> ToBool_2 for optional_2<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>> {
    #[inline(always)]
    unsafe fn to_bool(this: *const Self) -> bool {
        optional_2::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::to_bool(this)
    }
}

impl<_Tp: Copy> ToBool for optional_2<_Tp, OptionalMoveBaseTrue<_Tp, __optional_copy_base<_Tp>>> {
    #[inline(always)]
    unsafe fn to_bool(this: Self) -> bool {
        optional_2::<_Tp, OptionalMoveBaseTrue<_Tp, __optional_copy_base<_Tp>>>::to_bool_2(this)
    }
}

impl<_Tp: Copy> ToBool_2 for optional_2<_Tp, OptionalMoveBaseTrue<_Tp, __optional_copy_base<_Tp>>> {
    #[inline(always)]
    unsafe fn to_bool(this: *const Self) -> bool {
        optional_2::<_Tp, OptionalMoveBaseTrue<_Tp, __optional_copy_base<_Tp>>>::to_bool(this)
    }
}

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn swap<T: Copy>(__x: *mut optional<*mut Binding<T>>, __y: *mut optional<*mut Binding<T>>) {
    optional::swap(__x, __y);
}

#[cfg(feature = "libv8.so")]
#[path = "../embed/lib/optional.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
