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
use crate::include::v8_maybe::{NewWithZone, NullMaybeType};
use crate::include::v8_platform::SharedMemoryHandle;
use crate::lib::{functional, tuple};
use crate::lib::absl::functional::function_ref;
use crate::lib::absl::strings::cord::Cord;
use crate::lib::array::array;
use crate::lib::exception::exception;
use crate::lib::fstream::ofstream;
use crate::lib::functional::{__policy_func, __policy_storage, function, function_7};
use crate::lib::initializer_list::initializer_list;
use crate::lib::list::{CreateNode, DeleteNode, ListElementOfImplCorpusType, __list_imp, list};
use crate::lib::locale_dir::locale;
use crate::lib::memory::{
    ConstructAt, ConstructAtChunkSourceChunk, ConstructAtCopyAssignable, ConstructAtF64, ConstructAtJsonObject,
    ConstructAtLoadOp, ConstructAtMicrotasksScope, ConstructAtStr, ConstructAtType, NewWithInPlaceIndexTAndArgsI8,
    OperatorDelete, __construct_at, __construct_at_3, __construct_at_ptr_2, __construct_at_variant_ptr,
    __construct_at_with_2_args, __construct_at_with_2_args_2, __construct_at_with_3_args, __construct_at_with_4_args,
    __construct_at_with_5_args, __construct_at_with_arg_4, allocator, default_delete, shared_ptr, unique_ptr, weak_ptr,
};
use crate::lib::set::SetI32AllocatorI32;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::tuple::{
    ConstructCopyUsize, ConstructMoveUsize, NewCopyUsize, NewMoveUsize, TupleArray, TupleI32I32U8,
    TupleI32I32U8Allocator, TupleImplUsize_2, TupleList, TupleListList, TupleTuple, TupleV, __tuple_impl_3, tuple_13,
    tuple_1_2, tuple_1_3, tuple_1_4, tuple_3, tuple_4,
};
use crate::lib::utility::{IN_PLACE, in_place_index_t, in_place_t, pair};
use crate::lib::vector::{VectorI32Vector, VectorU16Vector, VectorU8Vector, vector};
use crate::opaque::IsNewGenerationTag;
use crate::src::base::small_vector;
use crate::src::base::flags::Flags;
use crate::src::base::logging::EqWithValueMap;
use crate::src::base::platform::mutex::{LockGuard, MutexGuard, RecursiveMutexGuard};
use crate::src::base::platform::platform_linux::MemoryRegion;
use crate::src::base::small_vector::{NewWithObject, SmallVector};
use crate::src::common::globals::{AllocationSpace, AllocationType, GarbageCollector};
use crate::src::interpreter::bytecodes::Bytecode;
use crate::third_party::abseil_cpp::absl::status::status_builder::Stream;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    Deref, Deref_2, Emplace, NewWithDynamicImportData, ToBool,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    EqWithValue, EqWithValueAndValueAtomicMemoryOrder,
};
use rt::{Place as _, Ptr, Text as _, offset_of};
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
use crate::src::torque::declarable::{BuiltinKind, Callable, GenericType, TypeConstraint};
#[cfg(feature = "torque_base")]
use crate::src::torque::earley_parser::ParseResult;
#[cfg(feature = "torque_base")]
use crate::src::torque::implementation_visitor::{Binding, LocalLabel, LocalValue, LocationReference};
#[cfg(feature = "torque_base")]
use crate::src::torque::instructions::DefinitionLocation;
#[cfg(feature = "torque_base")]
use crate::src::torque::layout_loader::StorageCategory;
#[cfg(feature = "torque_base")]
use crate::src::torque::source_positions::SourceFileMap;
#[cfg(feature = "torque_base")]
use crate::src::torque::types::{BitField, NameAndType, ObjectSlotKind, SpecializationKey, VisitResult};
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
use crate::test_::unittests::copies::lib::optional::{eq_fake_h1, eq_fake_h2, eq_u32};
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
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::{container_of_impl, serialization_helpers};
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
use crate::include::v8_script::CompatibilityCheckResult;
#[cfg(feature = "v8")]
use crate::include::v8_unwinder::StateTag;
#[cfg(feature = "v8")]
use crate::lib::memory::{__construct_at_main_allocator, __construct_at_subgraph_base_label, __construct_at_with_2_args_6};
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::ucol::UCollationResult;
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
use crate::lib::utility::PairSegmentedTableSegment;
#[cfg(feature = "v8")]
use crate::lib::vector::VectorFn_3;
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
use crate::src::codegen::bailout_reason::BailoutReason;
#[cfg(feature = "v8")]
use crate::src::codegen::cpu_features::CpuFeature;
#[cfg(feature = "v8")]
use crate::src::codegen::handler_table::HandlerTable;
#[cfg(feature = "v8")]
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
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
use crate::src::common::message_template::MessageTemplate;
#[cfg(feature = "v8")]
use crate::src::compiler::access_info::ElementAccessInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction_codes::FlagsCondition;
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
use crate::src::compiler::pipeline_statistics::TurbofanPipelineStatistics;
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
use crate::src::compiler::turboshaft::types::{Type, WordType};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::use_map::UseMap;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_code_coverage_reducer::WasmCodeCoverageReducer;
#[cfg(feature = "v8")]
use crate::src::compiler::zone_stats::ZoneStats;
#[cfg(feature = "v8")]
use crate::src::copies::lib::optional::{eq_i32, eq_value_isolate_priority};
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
use crate::src::handles::handles::{DirectHandle, Handle_2};
#[cfg(feature = "v8")]
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeObjectHandle};
#[cfg(feature = "v8")]
use crate::src::heap::allocation_observer::AllocationCounter;
#[cfg(feature = "v8")]
use crate::src::heap::base::basic_slot_set::SlotCallbackResult;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_base::CheckedAllocationSampler;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_config::CollectionType;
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
use crate::src::heap::mark_compact::{ClearFlushedJsFunctionsClosure, ProfilingMigrationObserver};
#[cfg(feature = "v8")]
use crate::src::heap::marking::WorklistTarget;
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
use crate::src::maglev::maglev_reducer;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_code_generator::{GapMoveTargets, GapMoveTargetsRegister};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_builder::{MaglevGraphBuilder, MaglevSubGraphBuilder};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_labeller::MaglevGraphLabellerScope;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_optimizer::MaglevGraphOptimizer;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_processor::ProcessResult;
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
use crate::src::maglev::maglev_phase::MaglevPhase;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_phi_representation_selector::MaglevPhiRepresentationSelector;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_range_verification::MaglevRangeVerificationProcessor;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_reducer::{
    PendingSplice, ReduceResult, SubgraphBase, SubgraphBaseLabel, SubgraphBaseVariable,
};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_truncation::TruncationProcessor;
#[cfg(feature = "v8")]
use crate::src::objects::bigint::FreshlyAllocatedBigInt;
#[cfg(feature = "v8")]
use crate::src::objects::code::{Code, GcSafeCode};
#[cfg(feature = "v8")]
use crate::src::objects::code_kind::CodeKind;
#[cfg(feature = "v8")]
use crate::src::objects::compressed_slots::CompressedObjectSlot;
#[cfg(feature = "v8")]
use crate::src::objects::contexts::NativeContext;
#[cfg(feature = "v8")]
use crate::src::objects::debug_objects::DebugInfo;
#[cfg(feature = "v8")]
use crate::src::objects::elements_kind::ElementsKind;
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
use crate::src::objects::string::{ConsString, InternalizedString, SeqOneByteString, SeqTwoByteString, String};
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
use crate::src::parsing::pending_compilation_error_handler::PendingCompilationErrorHandler;
#[cfg(feature = "v8")]
use crate::src::parsing::preparser::PreParser;
#[cfg(feature = "v8")]
use crate::src::profiler::heap_snapshot_generator::HeapEntryType;
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_bytecodes;
#[cfg(feature = "v8")]
use crate::src::regexp::experimental::experimental_interpreter::{InterpreterThread, LookaroundInfo};
#[cfg(feature = "v8")]
use crate::src::roots::roots::RootIndex;
#[cfg(feature = "v8")]
use crate::src::runtime::runtime::FunctionId;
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
use crate::src::wasm::value_type::{ModuleTypeIndex, ValueKind};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_manager::NativeModule;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_module::AddressType;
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
use crate::src::zone::zone_containers::{ZoneAbslFlatHashMapInstructionSelectorSum, ZoneMapLess, ZoneVector};
#[cfg(feature = "v8")]
use crate::src::zone::zone_list::ZoneList;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::{algorithm, memory};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::absl::types::span::Span;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::algorithm::CopyN;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::ConstructInPlaceIndexTCopyableAny;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::utility::{__exception_guard_exceptions, swap_mut};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::vector::{VectorConstructTransaction, vector_destroy_vector};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::NewWithCopyableAny;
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
use crate::lib::variant::{
    CopyConstructorElementOfImplCorpusType, DestroyClosure, GenericConstructClosure, TraitsElementOfImplCorpusType,
    UnionAvailable, UnionElementOfImplCorpusTypeI32, UnionElementOfImplCorpusTypeU32, UnionFlag, UnionI8, VisitAlt,
    VisitAltAt, VisitAltAtCopyableAny, VisitationBase, __base, __copy_constructor, __dtor, __move_constructor,
    __traits, __traits_2, __union_1, variant, variant_2, variant_3,
};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::unique_array::UniqueArray;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::code_comments::CodeCommentsIterator;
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
use crate::src::handles::handles::{DirectHandleVector, Handle, HandleScope};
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
use crate::src::objects::oddball::Undefined;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::smi::Smi;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::tagged::ReadOnly;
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct bad_optional_access {
    pub base: exception,
}

rt::derives!(bad_optional_access, base: exception);

#[cfg(not(feature = "libv8.so"))]
impl bad_optional_access {
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: exception::new() };
        this.vptr = bad_optional_access_vtable.p().cast::<usize>().add(2).cast();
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
    *thrown.m() = bad_optional_access::new();
    rt::throw(thrown, &[rt::Kind(c"St19bad_optional_access", 0), rt::Kind(c"St9exception", 0)]);
    rt::uncaught()
}

#[inline]
pub unsafe fn __throw_bad_optional_access_2() -> ! {
    __libcpp_verbose_abort_2(c"bad_optional_access was thrown in -fno-exceptions mode".as_ptr())
}

// [optional.relops] Relational operators

#[inline]
pub unsafe fn eq(__x: Ptr<optional_2<i32>>, __y: Ptr<optional_2<i32>>) -> bool {
    if __x.to_bool() != __y.to_bool() {
        return false;
    }
    if !__x.to_bool() {
        return true;
    }
    *(*__x).deref() == *(*__y).deref()
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<FakeH1Opt> as EqWithValueMap<FakeH1Opt>: eq(__x: Self, __y: Self) -> bool = eq_fake_h1);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<FakeH2Opt> as EqWithValueMap<FakeH2Opt>: eq(__x: Self, __y: Self) -> bool = eq_fake_h2);

// [optional.nullops] Comparison with nullopt

#[inline]
pub unsafe fn eq_value<_Tp: Copy>(__x: optional_2<_Tp>, p2: nullopt_t) -> bool { !__x.to_bool() }

#[inline]
pub unsafe fn eq_value_2<_Tp: Copy, T: Copy>(__x: Ptr<optional<_Tp, T>>, p2: nullopt_t) -> bool
where
    optional<_Tp, T>: ToBool,
{
    !<optional<_Tp, T> as ToBool>::to_bool(&__x)
}

#[inline]
pub unsafe fn eq_value_3<_Tp: Copy>(__x: Ptr<optional_3<_Tp>>, p2: nullopt_t) -> bool { !__x.to_bool_2() }

// [optional.comp.with.t] Comparison with T

#[inline]
pub unsafe fn eq_value_value(__x: Ptr<optional_2<u8>>, __v: Ptr<u8>) -> bool {
    if __x.has_value() {
        return *(*__x).deref() == *__v;
    }
    false
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn eq_value_value_tagged<T: Copy>(__x: Ptr<optional_3<Tagged<T>>>, __v: Ptr<Tagged<T>>) -> bool {
    if __x.base.has_value() {
        return (*__x).deref().base.base.eq(__v.base.base);
    }
    false
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<optional_2<IsolatePriority>> as EqWithValueAndValueAtomicMemoryOrder<IsolatePriority>: eq(__x: Self, __v: Ptr<IsolatePriority>) -> bool = eq_value_isolate_priority);

impl EqWithValueAndValueAtomicMemoryOrder<u8> for Ptr<optional_2<u8>> {
    #[inline(always)]
    unsafe fn eq(__x: Self, __v: Ptr<u8>) -> bool { eq_value_value(__x, __v) }
}

#[cfg(feature = "v8")]
impl<T: Copy> EqWithValueMap<Tagged<T>> for Ptr<optional_3<Tagged<T>>> {
    #[inline(always)]
    unsafe fn eq(__x: Self, __v: Ptr<Tagged<T>>) -> bool { eq_value_value_tagged::<T>(__x, __v) }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<i32> as EqWithValue<i32>: eq(__v: Self, __x: Ptr<optional_2<i32>>) -> bool = eq_i32);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<u32> as EqWithValue<usize>: eq(__v: Self, __x: Ptr<optional_2<usize>>) -> bool = eq_u32);

#[inline]
pub unsafe fn make_optional<_Tp: Copy, T: Copy>(__v: _Tp) -> T
where
    T: NewWithMakeType<_Tp>,
{
    <T as NewWithMakeType<_Tp>>::new(__v)
}

#[inline]
pub unsafe fn make_optional_3<_Tp: Copy>(
    ret: Ptr<optional<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>>,
    __v: Ptr<_Tp>,
) where
    _Tp: NewWithZone<Ptr<_Tp>, false, (), (), (), false>,
{
    *ret.m() = optional::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::from_value(__v);
}

#[inline]
pub unsafe fn make_optional_2<_Tp: Copy>(__v: Ptr<_Tp>) -> optional_3<_Tp> { optional_3::from_value_4(__v) }

pub trait NewWithMakeType<_Tp>: Sized {
    unsafe fn new(__v: _Tp) -> Self;
}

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
    pub unsafe fn __null_state(&self) -> Ptr<i8> { Ptr::new(&raw const self.__val as *mut i8) }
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

pub type OptionalDestructBaseFnFunction_2 =
    __optional_destruct_base<function<*mut vector<SetI32AllocatorI32, allocator<SetI32AllocatorI32>>>>;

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

impl __optional_destruct_base<Cord> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn construct_with_in_place_t(&self, p1: in_place_t, __args: Ptr<Cord>) {
        self.__val.construct_copy(__args);
        self.m().__engaged = true;
    }
}

impl __optional_destruct_base<Stream> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_stream(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> __optional_destruct_base<DictionaryEntry<T>> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        DictionaryEntry<T>: memory::Destroy_2,
    {
        if self.__engaged {
            <DictionaryEntry<T> as memory::Destroy_2>::destroy(&self.__val);
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_dictionary_entry(p1: in_place_t, __args: Ptr<DictionaryEntry<T>>) -> Self
    where
        T: NewWithZone<Ptr<T>, false, (), (), (), false>,
    {
        Self { __val: DictionaryEntry::<T>::new_move(__args), __engaged: true }
    }

    #[inline]
    pub unsafe fn reset_2(&self)
    where
        DictionaryEntry<T>: memory::Destroy_2,
    {
        if self.__engaged {
            <DictionaryEntry<T> as memory::Destroy_2>::destroy(&self.__val);
            self.m().__engaged = false;
        }
    }
}

impl<T: Copy, U: Copy> __optional_destruct_base<function<T, U>> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        __policy_func<unsafe fn(T, U)>: functional::Destroy,
    {
        if self.__engaged {
            self.__val.destroy();
        }
    }
}

impl<T: Copy> __optional_destruct_base<list<T, allocator<T>>> {
    #[inline]
    pub unsafe fn destroy<U: Copy>(&self)
    where
        __list_imp<T, allocator<T>>: DeleteNode<T, U>,
    {
        if self.__engaged {
            self.__val.destroy::<U>();
        }
    }

    #[inline]
    pub unsafe fn construct_with_in_place_t(&self, p1: in_place_t, __args: Ptr<list<T, allocator<T>>>)
    where
        __list_imp<T, allocator<T>>: CreateNode<T, T, Ptr<T>>,
    {
        self.__val.construct_copy(__args);
        self.m().__engaged = true;
    }

    #[inline]
    pub unsafe fn construct_with_in_place_t_list(&self, p1: in_place_t, __args: Ptr<list<T, allocator<T>>>) {
        self.__val.construct_move(__args);
        self.m().__engaged = true;
    }

    #[inline]
    pub unsafe fn reset_2<U: Copy>(&self)
    where
        __list_imp<T, allocator<T>>: DeleteNode<T, U>,
    {
        if self.__engaged {
            self.__val.destroy::<U>();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<string> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> __optional_destruct_base<tuple_4<T, U, V, W>> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        TupleImplUsize_2<T, U, V, W>: tuple::Destroy_3,
    {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_tuple(p1: in_place_t, __args: Ptr<tuple_4<T, U, V, W>>) -> Self
    where
        TupleImplUsize_2<T, U, V, W>: NewMoveUsize,
    {
        Self { __val: tuple_4::<T, U, V, W>::new_move(__args), __engaged: true }
    }
}

impl<T: Copy, U: Copy, V: Copy> __optional_destruct_base<tuple::tuple<T, U, V>> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        __tuple_impl_3<T, U, V>: tuple::Destroy_2,
    {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_2(p1: in_place_t, __args: Ptr<tuple::tuple<T, U, V>>) -> Self
    where
        __tuple_impl_3<T, U, V>: NewCopyUsize,
    {
        Self { __val: tuple::tuple::<T, U, V>::new_copy(__args), __engaged: true }
    }

    #[inline]
    pub unsafe fn construct_with_in_place_t(&self, p1: in_place_t, __args: Ptr<tuple::tuple<T, U, V>>)
    where
        __tuple_impl_3<T, U, V>: ConstructCopyUsize,
    {
        self.__val.construct_copy(__args);
        self.m().__engaged = true;
    }

    #[inline]
    pub unsafe fn construct_with_in_place_t_tuple(&self, p1: in_place_t, __args: Ptr<tuple::tuple<T, U, V>>)
    where
        __tuple_impl_3<T, U, V>: ConstructMoveUsize,
    {
        self.__val.construct_move(__args);
        self.m().__engaged = true;
    }

    #[inline]
    pub unsafe fn reset_2(&self)
    where
        __tuple_impl_3<T, U, V>: tuple::Destroy_2,
    {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl<T: Copy> __optional_destruct_base<TupleList<list<T, allocator<T>>>> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        __list_imp<T, allocator<T>>: DeleteNode<T, ()>,
    {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn construct_with_in_place_t(&self, p1: in_place_t, __args: Ptr<TupleList<list<T, allocator<T>>>>)
    where
        __list_imp<T, allocator<T>>: CreateNode<T, T, Ptr<T>>,
    {
        self.__val.construct_copy(__args);
        self.m().__engaged = true;
    }

    #[inline]
    pub unsafe fn construct_with_in_place_t_list_tuple(
        &self,
        p1: in_place_t,
        __args: Ptr<TupleList<list<T, allocator<T>>>>,
    ) {
        self.__val.construct_move(__args);
        self.m().__engaged = true;
    }
}

impl<T: Copy> __optional_destruct_base<TupleListList<list<T, allocator<T>>>> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        __list_imp<T, allocator<T>>: DeleteNode<T, ()>,
    {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn construct_with_in_place_t(&self, p1: in_place_t, __args: Ptr<TupleListList<list<T, allocator<T>>>>)
    where
        __list_imp<T, allocator<T>>: CreateNode<T, T, Ptr<T>>,
    {
        self.__val.construct_copy(__args);
        self.m().__engaged = true;
    }

    #[inline]
    pub unsafe fn construct_with_in_place_t_list_tuple(
        &self,
        p1: in_place_t,
        __args: Ptr<TupleListList<list<T, allocator<T>>>>,
    ) {
        self.__val.construct_move(__args);
        self.m().__engaged = true;
    }
}

impl<T: Copy> __optional_destruct_base<unique_ptr<T, default_delete<T>>> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        T: OperatorDelete,
    {
        if self.__engaged {
            self.__val.destroy_3();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> __optional_destruct_base<variant<T, __copy_constructor<T, U>>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy(&self)
    where
        VisitationBase: VisitAlt<T, U, DestroyClosure<T>, Ptr<__dtor<T, U>>>,
        __base<U>: crate::lib::variant::Destroy,
    {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct_with_in_place_t(&self, p1: in_place_t, __args: Ptr<variant<T, __copy_constructor<T, U>>>)
    where
        U: crate::lib::variant::New,
        VisitationBase: VisitAlt<T, U, DestroyClosure<T>, Ptr<__dtor<T, U>>>
            + VisitAltAtCopyableAny<T, U, GenericConstructClosure<T, Ptr<__copy_constructor<T, U>>, U>>,
    {
        self.__val.construct_copy(__args);
        self.m().__engaged = true;
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct_with_in_place_t_variant(
        &self,
        p1: in_place_t,
        __args: Ptr<variant<T, __copy_constructor<T, U>>>,
    ) where
        U: crate::lib::variant::New,
        VisitationBase: VisitAlt<T, U, DestroyClosure<T>, Ptr<__dtor<T, U>>>
            + VisitAltAt<
                T,
                __move_constructor<T, U>,
                U,
                __move_constructor<T, U>,
                GenericConstructClosure<T, __move_constructor<T, U>, U>,
            >,
    {
        self.__val.construct_move(__args);
        self.m().__engaged = true;
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn reset_2(&self)
    where
        VisitationBase: VisitAlt<T, U, DestroyClosure<T>, Ptr<__dtor<T, U>>>,
        __base<U>: crate::lib::variant::Destroy,
    {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl<T: Copy> __optional_destruct_base<vector<T, allocator<T>>> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy_3();
        }
    }

    #[inline]
    pub unsafe fn destroy_3(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with_in_place_t_2(p1: in_place_t, __args: Ptr<vector<T, allocator<T>>>) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    {
        Self { __val: vector::new_copy(__args), __engaged: true }
    }

    #[inline]
    pub unsafe fn reset_2(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl<T: Copy> __optional_destruct_base<LockGuard<T>> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        LockGuard<T>: Destroy_3,
    {
        if self.__engaged {
            <LockGuard<T> as Destroy_3>::destroy(&self.__val);
        }
    }

    #[inline]
    pub unsafe fn reset_2(&self)
    where
        LockGuard<T>: Destroy_3,
    {
        if self.__engaged {
            <LockGuard<T> as Destroy_3>::destroy(&self.__val);
            self.m().__engaged = false;
        }
    }
}

impl<_Tp: Copy> __optional_destruct_base<_Tp> {
    #[inline]
    pub unsafe fn destroy_2(&self) {}

    #[inline]
    pub unsafe fn new() -> Self { Self { __val: rt::room::<_Tp>(), __engaged: false } }

    #[inline]
    pub unsafe fn construct(&self) {
        *self.__null_state().m() = 0;
        self.m().__engaged = false;
    }

    #[inline]
    pub unsafe fn with_in_place_t<T: Copy>(p1: in_place_t, __args: T) -> Self
    where
        _Tp: NewWithZone<T, false, (), (), (), false>,
    {
        Self { __val: <_Tp as NewWithZone<T, false, (), (), (), false>>::new(__args), __engaged: true }
    }

    #[inline]
    pub unsafe fn reset(&self) {
        if self.__engaged {
            self.m().__engaged = false;
        }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __optional_destruct_base<ParserBaseBlockState<T>> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_2(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

#[cfg(feature = "v8")]
impl<const N: u16> __optional_destruct_base<VMState<N>> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_2(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy> __optional_destruct_base<ZoneVector<T>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy(&self)
    where
        ZoneVector<T>: Destroy_4,
    {
        if self.__engaged {
            <ZoneVector<T> as Destroy_4>::destroy(&self.__val);
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn reset_2(&self)
    where
        ZoneVector<T>: Destroy_4,
    {
        if self.__engaged {
            <ZoneVector<T> as Destroy_4>::destroy(&self.__val);
            self.m().__engaged = false;
        }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __optional_destruct_base<CatchScopeImpl<T>> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        CatchScopeImpl<T>: Destroy_2,
    {
        if self.__engaged {
            <CatchScopeImpl<T> as Destroy_2>::destroy(&self.__val);
        }
    }

    #[inline]
    pub unsafe fn reset_2(&self)
    where
        CatchScopeImpl<T>: Destroy_2,
    {
        if self.__engaged {
            <CatchScopeImpl<T> as Destroy_2>::destroy(&self.__val);
            self.m().__engaged = false;
        }
    }
}

#[cfg(feature = "torque_base")]
impl<T: Copy> __optional_destruct_base<Stack<T>> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        Stack<T>: Destroy_5,
    {
        if self.__engaged {
            <Stack<T> as Destroy_5>::destroy(&self.__val);
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_stack(p1: in_place_t, __args: Ptr<Stack<T>>) -> Self {
        Self { __val: Stack::new_move(__args), __engaged: true }
    }
}

#[cfg(feature = "v8")]
impl __optional_destruct_base<function<*const __policy_storage, *mut Node>> {
    #[inline]
    pub unsafe fn construct_with_in_place_t<_Args0: Copy>(&self, p1: in_place_t, __args: Ptr<_Args0>)
    where
        __policy_func<unsafe fn(*const __policy_storage, *mut Node)>: functional::Construct<_Args0>,
    {
        self.__val.construct::<_Args0>(*__args);
        self.m().__engaged = true;
    }
}

impl __optional_destruct_base<string> {
    #[inline]
    pub unsafe fn with_in_place_t_i8<const N: usize>(p1: in_place_t, __args: Ptr<[i8; N]>) -> Self {
        Self { __val: string::with_value(__args.cast(), rt::zeroed!(allocator<i8>)), __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_2(p1: in_place_t, __args: Ptr<string>) -> Self {
        Self { __val: string::new_copy(__args), __engaged: true }
    }

    #[inline]
    pub unsafe fn reset_2(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

#[cfg(feature = "v8")]
impl __optional_destruct_base<Zone> {
    #[inline]
    pub unsafe fn construct_with_in_place_t<const N: usize>(
        &self,
        p1: in_place_t,
        __args: Ptr<AccountingAllocator>,
        __args_2: Ptr<[i8; N]>,
    ) {
        self.__val.construct(__args, __args_2.cast());
        self.m().__engaged = true;
    }
}

impl<T: Copy> __optional_destruct_base<function<*mut vector<T, allocator<T>>>> {
    #[inline]
    pub unsafe fn reset_2(&self)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
    {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl rt::Destroy for __optional_destruct_base<string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base<string>) {
        __optional_destruct_base::<string>::destroy(&*this)
    }
}

pub trait Destroy_3: Sized {
    unsafe fn destroy(&self);
}

pub trait Destroy_2: Sized {
    unsafe fn destroy(&self);
}

pub trait Destroy_5: Sized {
    unsafe fn destroy(&self);
}

pub trait Destroy_4: Sized {
    unsafe fn destroy(&self);
}

rt::forward!(__optional_destruct_base<Cord> as Destroy<()>: destroy(&self) = Self::destroy);
rt::forward!(__optional_destruct_base<Stream> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<StackStartScope> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<SweptPageState> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<CheckedAllocationSampler> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<InternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(__optional_destruct_base<CopyableAny> as Destroy<()>: destroy(&self) = Self::destroy);

#[cfg(feature = "unittests")]
impl<T: Copy> Destroy<()> for __optional_destruct_base<DictionaryEntry<T>>
where
    DictionaryEntry<T>: memory::Destroy_2,
{
    #[inline(always)]
    unsafe fn destroy(&self) { __optional_destruct_base::<DictionaryEntry<T>>::destroy(self) }
}

#[cfg(feature = "unittests")]
rt::forward!(__optional_destruct_base<FuzzTestFuzzerImplInput> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(__optional_destruct_base<ASTNode> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(__optional_destruct_base<IRObject> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<UnicodeString> as Destroy<()>: destroy(&self) = Self::destroy);

impl<T: Copy, U: Copy> Destroy<()> for __optional_destruct_base<function<T, U>>
where
    __policy_func<unsafe fn(T, U)>: functional::Destroy,
{
    #[inline(always)]
    unsafe fn destroy(&self) { __optional_destruct_base::<function<T, U>>::destroy(self) }
}

#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<function_7<*mut TaggedHeapObject, *mut CompressedObjectSlot, *mut TaggedHeapObject>> as Destroy<()>: destroy(&self) = Self::destroy);

impl<T: Copy, U: Copy> Destroy<U> for __optional_destruct_base<list<T, allocator<T>>>
where
    __list_imp<T, allocator<T>>: DeleteNode<T, U>,
{
    #[inline(always)]
    unsafe fn destroy(&self) { __optional_destruct_base::<list<T, allocator<T>>>::destroy::<U>(self) }
}

#[cfg(feature = "tests")]
rt::forward!(__optional_destruct_base<locale> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "testing")]
rt::forward!(__optional_destruct_base<ofstream> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<pair<JitPageReference, JitPageReference>> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<shared_ptr<WasmWrapperHandle>> as Destroy<()>: destroy(&self) = Self::destroy);
rt::forward!(__optional_destruct_base<string> as Destroy<()>: destroy(&self) = Self::destroy);

impl<T: Copy, U: Copy, V: Copy, W: Copy> Destroy<()> for __optional_destruct_base<tuple_4<T, U, V, W>>
where
    TupleImplUsize_2<T, U, V, W>: tuple::Destroy_3,
{
    #[inline(always)]
    unsafe fn destroy(&self) { __optional_destruct_base::<tuple_4<T, U, V, W>>::destroy(self) }
}

impl<T: Copy, U: Copy, V: Copy> Destroy<()> for __optional_destruct_base<tuple::tuple<T, U, V>>
where
    __tuple_impl_3<T, U, V>: tuple::Destroy_2,
{
    #[inline(always)]
    unsafe fn destroy(&self) { __optional_destruct_base::<tuple::tuple<T, U, V>>::destroy(self) }
}

#[cfg(feature = "unittests")]
rt::forward!(__optional_destruct_base<TupleCopyableAnyCopyableAny> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(__optional_destruct_base<TupleCopyableAny> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(__optional_destruct_base<TupleElementOfImplCorpusTypeCopyableAny> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(__optional_destruct_base<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(__optional_destruct_base<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2> as Destroy<()>: destroy(&self) = Self::destroy);

impl<T: Copy> Destroy<()> for __optional_destruct_base<TupleList<list<T, allocator<T>>>>
where
    __list_imp<T, allocator<T>>: DeleteNode<T, ()>,
{
    #[inline(always)]
    unsafe fn destroy(&self) { __optional_destruct_base::<TupleList<list<T, allocator<T>>>>::destroy(self) }
}

impl<T: Copy> Destroy<()> for __optional_destruct_base<TupleListList<list<T, allocator<T>>>>
where
    __list_imp<T, allocator<T>>: DeleteNode<T, ()>,
{
    #[inline(always)]
    unsafe fn destroy(&self) { __optional_destruct_base::<TupleListList<list<T, allocator<T>>>>::destroy(self) }
}

#[cfg(feature = "unittests")]
rt::forward!(__optional_destruct_base<TupleVariant> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(__optional_destruct_base<TupleU8ListU8> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(__optional_destruct_base<TupleStringBasicStringCopyableAny> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(__optional_destruct_base<TupleStringBasicStringString> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(__optional_destruct_base<TupleStringBasicStringI8> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(__optional_destruct_base<TupleTuple<TupleCopyableAny>> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(__optional_destruct_base<TupleU8Tuple> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(__optional_destruct_base<TupleI32VectorI32> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "torque_base")]
rt::forward!(__optional_destruct_base<TupleUsizeString> as Destroy<()>: destroy(&self) = Self::destroy);

impl<T: Copy> Destroy<()> for __optional_destruct_base<unique_ptr<T, default_delete<T>>>
where
    T: OperatorDelete,
{
    #[inline(always)]
    unsafe fn destroy(&self) { __optional_destruct_base::<unique_ptr<T, default_delete<T>>>::destroy(self) }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> Destroy<()> for __optional_destruct_base<variant<T, __copy_constructor<T, U>>>
where
    VisitationBase: VisitAlt<T, U, DestroyClosure<T>, Ptr<__dtor<T, U>>>,
    __base<U>: crate::lib::variant::Destroy,
{
    #[inline(always)]
    unsafe fn destroy(&self) { __optional_destruct_base::<variant<T, __copy_constructor<T, U>>>::destroy(self) }
}

#[cfg(feature = "unittests")]
rt::forward!(__optional_destruct_base<VariantElementOfImplCorpusType> as Destroy<()>: destroy(&self) = Self::destroy);

impl<T: Copy> Destroy<()> for __optional_destruct_base<vector<T, allocator<T>>> {
    #[inline(always)]
    unsafe fn destroy(&self) { __optional_destruct_base::<vector<T, allocator<T>>>::destroy_3(self) }
}

#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<weak_ptr<NativeModule>> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<OwnedRelativeTo> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "cctest")]
rt::forward!(__optional_destruct_base<BackupIncumbentScope> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "shell")]
rt::forward!(__optional_destruct_base<ContextScope> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(__optional_destruct_base<IsolateWrapper> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "testing")]
rt::forward!(__optional_destruct_base<Locker> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<MicrotasksScope> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "shell")]
rt::forward!(__optional_destruct_base<SharedValueConveyor> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "shell")]
rt::forward!(__optional_destruct_base<Utf8Value> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "cctest")]
rt::forward!(__optional_destruct_base<TryCatch> as Destroy<()>: destroy(&self) = Self::destroy);

impl<T: Copy> Destroy<()> for __optional_destruct_base<LockGuard<T>>
where
    LockGuard<T>: Destroy_3,
{
    #[inline(always)]
    unsafe fn destroy(&self) { __optional_destruct_base::<LockGuard<T>>::destroy(self) }
}

#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<SmallVector<Ptr<ValueNode>, 8>> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "shell")]
rt::forward!(__optional_destruct_base<UniqueArray<i8>> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<SideEffectCheckScope> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<SweepingOnMutatorThreadForGlobalHandlesScope> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<WeakProcessingForGlobalHandlesScope> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<AllocationCounter> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<AllowReindexScope> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<HeritageParsingScope> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<CompactionSpace> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(__optional_destruct_base<CppGCManagedPtr<NativeModule>> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "tests")]
rt::forward!(__optional_destruct_base<DirectHandleVector<JSFunction>> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<DisableTemporaryObjectTracking> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<DisallowJavascriptExecution> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<DisallowSideEffectsInInterruptHandler> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<EmbedderStackStateScope> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<FastJsonStringifier<u16>> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<GlobalSafepointScope> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(__optional_destruct_base<HandleScope> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<IgnoreLocalGCRequests> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<ExceptionScope> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<IsolateSafepointScope> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<LinearAreaOriginalData> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<MainAllocator> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<MarkingWorklistsLocal> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<MemoryChunkAllocationResult> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<PooledVirtualMemory> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<OFStream> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<counters_scopes::OptionalTimedHistogramScope> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<ParkedMutexGuard> as Destroy<()>: destroy(&self) = Self::destroy);

#[cfg(feature = "v8")]
impl<T: Copy> Destroy<()> for __optional_destruct_base<ParserBaseBlockState<T>> {
    #[inline(always)]
    unsafe fn destroy(&self) { __optional_destruct_base::<ParserBaseBlockState<T>>::destroy(self) }
}

#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<PendingCompilationErrorHandler> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(__optional_destruct_base<PersistentHandlesScope> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<PooledPage> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<PreParser> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<RwxMemoryWriteScope> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<SafepointScope> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<SetCurrentIsolateScope> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<SharedObjectConditionalSafePublishGuard> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<StdoutStream> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<SuppressDebug> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<JitPageReference> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<TimedHistogramScope> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<UnparkedScope> as Destroy<()>: destroy(&self) = Self::destroy);

#[cfg(feature = "v8")]
impl<const N: u16> Destroy<()> for __optional_destruct_base<VMState<N>> {
    #[inline(always)]
    unsafe fn destroy(&self) { __optional_destruct_base::<VMState<N>>::destroy(self) }
}

#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<VirtualMemory> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<Zone> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<ZoneAbslFlatHashMapInstructionSelectorSum> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<ZoneMapLess<i32, i32>> as Destroy<()>: destroy(&self) = Self::destroy);

#[cfg(feature = "unittests")]
impl<T: Copy> Destroy<()> for __optional_destruct_base<ZoneVector<T>>
where
    ZoneVector<T>: Destroy_4,
{
    #[inline(always)]
    unsafe fn destroy(&self) { __optional_destruct_base::<ZoneVector<T>>::destroy(self) }
}

#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<BytecodeOffsetIterator> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<TFDataAndPipeline> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<PipelineState> as Destroy<()>: destroy(&self) = Self::destroy);

#[cfg(feature = "v8")]
impl<T: Copy> Destroy<()> for __optional_destruct_base<CatchScopeImpl<T>>
where
    CatchScopeImpl<T>: Destroy_2,
{
    #[inline(always)]
    unsafe fn destroy(&self) { __optional_destruct_base::<CatchScopeImpl<T>>::destroy(self) }
}

#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<MemoryAnalyzer> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<PipelineData> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<CodegenComponent> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<GraphComponent> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<InstructionComponent> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<RegisterComponent> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<BytecodeGeneratorContextScope> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<BytecodeGeneratorCurrentScope> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<HoleCheckElisionScope> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<MaglevGraphLabellerScope> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<MaglevLoopPeelerLoopInfo> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<SubgraphBaseLabel<MaglevSubGraphBuilder, MaglevGraphBuilder>> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "torque_base")]
rt::forward!(__optional_destruct_base<AnnotationParameter> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "torque_base")]
rt::forward!(__optional_destruct_base<Binding<LocalLabel>> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "torque_base")]
rt::forward!(__optional_destruct_base<BitField> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "torque_base")]
rt::forward!(__optional_destruct_base<CfgAssembler> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "torque_base")]
rt::forward!(__optional_destruct_base<ImplicitParameters> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "torque_base")]
rt::forward!(__optional_destruct_base<LocationReference> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "torque_base")]
rt::forward!(__optional_destruct_base<NameAndType> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "torque_base")]
rt::forward!(__optional_destruct_base<ParseResult> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "torque_base")]
rt::forward!(__optional_destruct_base<SourceFileMap> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "torque_base")]
rt::forward!(__optional_destruct_base<SpecializationKey<GenericType>> as Destroy<()>: destroy(&self) = Self::destroy);

#[cfg(feature = "torque_base")]
impl<T: Copy> Destroy<()> for __optional_destruct_base<Stack<T>>
where
    Stack<T>: Destroy_5,
{
    #[inline(always)]
    unsafe fn destroy(&self) { __optional_destruct_base::<Stack<T>>::destroy(self) }
}

#[cfg(feature = "torque_base")]
rt::forward!(__optional_destruct_base<TorqueMessage> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "torque_base")]
rt::forward!(__optional_destruct_base<VisitResult> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "torque_base")]
rt::forward!(__optional_destruct_base<IncludeGuardScope> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<CompileLazyTimingScope> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<TraceFunctionExit> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(__optional_destruct_base<CodeSpaceWriteScope> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<CompilationEnv> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "testing")]
rt::forward!(__optional_destruct_base<WasmCompilationResult> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<GeneratorRecursionScope> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "testing")]
rt::forward!(__optional_destruct_base<ExecutionResult> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<String16> as Destroy<()>: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<Binary> as Destroy<()>: destroy(&self) = Self::destroy);

impl<_Tp: Copy> New_3 for __optional_destruct_base<_Tp> {
    #[inline(always)]
    unsafe fn new() -> Self { __optional_destruct_base::<_Tp>::new() }
}

rt::forward!(__optional_destruct_base<Cord> as Construct<Cord, Ptr<Cord>>: construct(&self, p1: in_place_t, __args: Ptr<Cord>) = Self::construct_with_in_place_t);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<SweptPageState> as Construct<SweptPageState, SweptPageState>: construct(&self, p1: in_place_t, __args: Ptr<SweptPageState>) = Self::construct_with_in_place_t);

impl<T: Copy, U: Copy, _Tp: Copy> NewWithInPlaceTAndArgs<T, U> for __optional_destruct_base<_Tp>
where
    _Tp: NewWithZone<T, false, (), (), (), false>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, __args: T) -> Self {
        __optional_destruct_base::<_Tp>::with_in_place_t::<T>(p1, __args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(__optional_destruct_base<ASTNode> as Construct<ASTNode, Ptr<ASTNode>>: construct(&self, p1: in_place_t, __args: Ptr<ASTNode>) = Self::construct_with_in_place_t);
#[cfg(feature = "unittests")]
rt::forward!(__optional_destruct_base<ASTNode> as Construct<ASTNode, ASTNode>: construct(&self, p1: in_place_t, __args: Ptr<ASTNode>) = Self::construct_with_in_place_t_ast_node);
#[cfg(feature = "unittests")]
rt::forward!(__optional_destruct_base<IRObject> as Construct<IRObject, IRObject>: construct(&self, p1: in_place_t, __args: Ptr<IRObject>) = Self::construct_with_in_place_t);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<UnicodeString> as Construct<UnicodeString, UnicodeString>: construct(&self, p1: in_place_t, __args: Ptr<UnicodeString>) = Self::construct_with_in_place_t);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<function_7<*mut TaggedHeapObject, *mut CompressedObjectSlot, *mut TaggedHeapObject>> as Construct<ClearFlushedJsFunctionsClosure, Ptr<ClearFlushedJsFunctionsClosure>>: construct(&self, p1: in_place_t, __args: Ptr<ClearFlushedJsFunctionsClosure>) = Self::construct_with_in_place_t);

#[cfg(feature = "v8")]
impl<_Args0: Copy> Construct<_Args0, _Args0> for __optional_destruct_base<function<*const __policy_storage, *mut Node>>
where
    __policy_func<unsafe fn(*const __policy_storage, *mut Node)>: functional::Construct<_Args0>,
{
    #[inline(always)]
    unsafe fn construct(&self, p1: in_place_t, __args: Ptr<_Args0>) {
        __optional_destruct_base::<function<*const __policy_storage, *mut Node>>::construct_with_in_place_t::<_Args0>(
            self, p1, __args,
        )
    }
}

impl<T: Copy> Construct<list<T, allocator<T>>, Ptr<list<T, allocator<T>>>>
    for __optional_destruct_base<list<T, allocator<T>>>
where
    __list_imp<T, allocator<T>>: CreateNode<T, T, Ptr<T>>,
{
    #[inline(always)]
    unsafe fn construct(&self, p1: in_place_t, __args: Ptr<list<T, allocator<T>>>) {
        __optional_destruct_base::<list<T, allocator<T>>>::construct_with_in_place_t(self, p1, __args)
    }
}

impl<T: Copy> Construct<list<T, allocator<T>>, list<T, allocator<T>>>
    for __optional_destruct_base<list<T, allocator<T>>>
{
    #[inline(always)]
    unsafe fn construct(&self, p1: in_place_t, __args: Ptr<list<T, allocator<T>>>) {
        __optional_destruct_base::<list<T, allocator<T>>>::construct_with_in_place_t_list(self, p1, __args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(__optional_destruct_base<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2> as Construct<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2, Ptr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>>: construct(&self, p1: in_place_t, __args: Ptr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>) = Self::construct_with_in_place_t);
#[cfg(feature = "unittests")]
rt::forward!(__optional_destruct_base<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2> as Construct<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>: construct(&self, p1: in_place_t, __args: Ptr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>) = Self::construct_with_in_place_t_element_of_impl_corpus_type);

impl<T: Copy, U: Copy, V: Copy> Construct<tuple::tuple<T, U, V>, Ptr<tuple::tuple<T, U, V>>>
    for __optional_destruct_base<tuple::tuple<T, U, V>>
where
    __tuple_impl_3<T, U, V>: ConstructCopyUsize,
{
    #[inline(always)]
    unsafe fn construct(&self, p1: in_place_t, __args: Ptr<tuple::tuple<T, U, V>>) {
        __optional_destruct_base::<tuple::tuple<T, U, V>>::construct_with_in_place_t(self, p1, __args)
    }
}

impl<T: Copy, U: Copy, V: Copy> Construct<tuple::tuple<T, U, V>, tuple::tuple<T, U, V>>
    for __optional_destruct_base<tuple::tuple<T, U, V>>
where
    __tuple_impl_3<T, U, V>: ConstructMoveUsize,
{
    #[inline(always)]
    unsafe fn construct(&self, p1: in_place_t, __args: Ptr<tuple::tuple<T, U, V>>) {
        __optional_destruct_base::<tuple::tuple<T, U, V>>::construct_with_in_place_t_tuple(self, p1, __args)
    }
}

impl<T: Copy> Construct<TupleList<list<T, allocator<T>>>, Ptr<TupleList<list<T, allocator<T>>>>>
    for __optional_destruct_base<TupleList<list<T, allocator<T>>>>
where
    __list_imp<T, allocator<T>>: CreateNode<T, T, Ptr<T>>,
{
    #[inline(always)]
    unsafe fn construct(&self, p1: in_place_t, __args: Ptr<TupleList<list<T, allocator<T>>>>) {
        __optional_destruct_base::<TupleList<list<T, allocator<T>>>>::construct_with_in_place_t(self, p1, __args)
    }
}

impl<T: Copy> Construct<TupleList<list<T, allocator<T>>>, TupleList<list<T, allocator<T>>>>
    for __optional_destruct_base<TupleList<list<T, allocator<T>>>>
{
    #[inline(always)]
    unsafe fn construct(&self, p1: in_place_t, __args: Ptr<TupleList<list<T, allocator<T>>>>) {
        __optional_destruct_base::<TupleList<list<T, allocator<T>>>>::construct_with_in_place_t_list_tuple(
            self, p1, __args,
        )
    }
}

impl<T: Copy> Construct<TupleListList<list<T, allocator<T>>>, Ptr<TupleListList<list<T, allocator<T>>>>>
    for __optional_destruct_base<TupleListList<list<T, allocator<T>>>>
where
    __list_imp<T, allocator<T>>: CreateNode<T, T, Ptr<T>>,
{
    #[inline(always)]
    unsafe fn construct(&self, p1: in_place_t, __args: Ptr<TupleListList<list<T, allocator<T>>>>) {
        __optional_destruct_base::<TupleListList<list<T, allocator<T>>>>::construct_with_in_place_t(self, p1, __args)
    }
}

impl<T: Copy> Construct<TupleListList<list<T, allocator<T>>>, TupleListList<list<T, allocator<T>>>>
    for __optional_destruct_base<TupleListList<list<T, allocator<T>>>>
{
    #[inline(always)]
    unsafe fn construct(&self, p1: in_place_t, __args: Ptr<TupleListList<list<T, allocator<T>>>>) {
        __optional_destruct_base::<TupleListList<list<T, allocator<T>>>>::construct_with_in_place_t_list_tuple(
            self, p1, __args,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(__optional_destruct_base<TupleVariant> as Construct<TupleVariant, Ptr<TupleVariant>>: construct(&self, p1: in_place_t, __args: Ptr<TupleVariant>) = Self::construct_with_in_place_t);
#[cfg(feature = "unittests")]
rt::forward!(__optional_destruct_base<TupleVariant> as Construct<TupleVariant, TupleVariant>: construct(&self, p1: in_place_t, __args: Ptr<TupleVariant>) = Self::construct_with_in_place_t_tuple);
#[cfg(feature = "unittests")]
rt::forward!(__optional_destruct_base<TupleU8ListU8> as Construct<TupleU8ListU8, Ptr<TupleU8ListU8>>: construct(&self, p1: in_place_t, __args: Ptr<TupleU8ListU8>) = Self::construct_with_in_place_t);
#[cfg(feature = "unittests")]
rt::forward!(__optional_destruct_base<TupleU8ListU8> as Construct<TupleU8ListU8, TupleU8ListU8>: construct(&self, p1: in_place_t, __args: Ptr<TupleU8ListU8>) = Self::construct_with_in_place_t_u8);
#[cfg(feature = "unittests")]
rt::forward!(__optional_destruct_base<TupleU8Tuple> as Construct<TupleU8Tuple, Ptr<TupleU8Tuple>>: construct(&self, p1: in_place_t, __args: Ptr<TupleU8Tuple>) = Self::construct_with_in_place_t);
#[cfg(feature = "unittests")]
rt::forward!(__optional_destruct_base<TupleU8Tuple> as Construct<TupleU8Tuple, TupleU8Tuple>: construct(&self, p1: in_place_t, __args: Ptr<TupleU8Tuple>) = Self::construct_with_in_place_t_u8_list);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> Construct<variant<T, __copy_constructor<T, U>>, Ptr<variant<T, __copy_constructor<T, U>>>>
    for __optional_destruct_base<variant<T, __copy_constructor<T, U>>>
where
    U: crate::lib::variant::New,
    VisitationBase: VisitAlt<T, U, DestroyClosure<T>, Ptr<__dtor<T, U>>>
        + VisitAltAtCopyableAny<T, U, GenericConstructClosure<T, Ptr<__copy_constructor<T, U>>, U>>,
{
    #[inline(always)]
    unsafe fn construct(&self, p1: in_place_t, __args: Ptr<variant<T, __copy_constructor<T, U>>>) {
        __optional_destruct_base::<variant<T, __copy_constructor<T, U>>>::construct_with_in_place_t(self, p1, __args)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> Construct<variant<T, __copy_constructor<T, U>>, variant<T, __copy_constructor<T, U>>>
    for __optional_destruct_base<variant<T, __copy_constructor<T, U>>>
where
    U: crate::lib::variant::New,
    VisitationBase: VisitAlt<T, U, DestroyClosure<T>, Ptr<__dtor<T, U>>>
        + VisitAltAt<
            T,
            __move_constructor<T, U>,
            U,
            __move_constructor<T, U>,
            GenericConstructClosure<T, __move_constructor<T, U>, U>,
        >,
{
    #[inline(always)]
    unsafe fn construct(&self, p1: in_place_t, __args: Ptr<variant<T, __copy_constructor<T, U>>>) {
        __optional_destruct_base::<variant<T, __copy_constructor<T, U>>>::construct_with_in_place_t_variant(
            self, p1, __args,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(__optional_destruct_base<VariantElementOfImplCorpusType> as Construct<VariantElementOfImplCorpusType, Ptr<VariantElementOfImplCorpusType>>: construct(&self, p1: in_place_t, __args: Ptr<VariantElementOfImplCorpusType>) = Self::construct_with_in_place_t);
#[cfg(feature = "unittests")]
rt::forward!(__optional_destruct_base<VariantElementOfImplCorpusType> as Construct<VariantElementOfImplCorpusType, VariantElementOfImplCorpusType>: construct(&self, p1: in_place_t, __args: Ptr<VariantElementOfImplCorpusType>) = Self::construct_with_in_place_t_element_of_impl_corpus_type_variant);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<SmallVector<Ptr<ValueNode>, 8>> as Construct<SmallVector<Ptr<ValueNode>, 8>, SmallVector<Ptr<ValueNode>, 8>>: construct(&self, p1: in_place_t, __args: Ptr<SmallVector<Ptr<ValueNode>, 8>>) = Self::construct_with_in_place_t);
#[cfg(feature = "shell")]
rt::forward!(__optional_destruct_base<UniqueArray<i8>> as Construct<UniqueArray<i8>, UniqueArray<i8>>: construct(&self, p1: in_place_t, __args: Ptr<UniqueArray<i8>>) = Self::construct_with_in_place_t);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<IsolateSafepointScope> as Construct<IsolateSafepointScope, IsolateSafepointScope>: construct(&self, p1: in_place_t, __args: Ptr<IsolateSafepointScope>) = Self::construct_with_in_place_t);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<MemoryChunkAllocationResult> as Construct<MemoryChunkAllocationResult, MemoryChunkAllocationResult>: construct(&self, p1: in_place_t, __args: Ptr<MemoryChunkAllocationResult>) = Self::construct_with_in_place_t);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<PooledVirtualMemory> as Construct<PooledVirtualMemory, PooledVirtualMemory>: construct(&self, p1: in_place_t, __args: Ptr<PooledVirtualMemory>) = Self::construct_with_in_place_t);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<PooledPage> as Construct<PooledPage, PooledPage>: construct(&self, p1: in_place_t, __args: Ptr<PooledPage>) = Self::construct_with_in_place_t);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<VirtualMemory> as Construct<VirtualMemory, VirtualMemory>: construct(&self, p1: in_place_t, __args: Ptr<VirtualMemory>) = Self::construct_with_in_place_t);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<ElementAccessInfo> as Construct<ElementAccessInfo, ElementAccessInfo>: construct(&self, p1: in_place_t, __args: Ptr<ElementAccessInfo>) = Self::construct_with_in_place_t);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<MaglevLoopPeelerLoopInfo> as Construct<MaglevLoopPeelerLoopInfo, MaglevLoopPeelerLoopInfo>: construct(&self, p1: in_place_t, __args: Ptr<MaglevLoopPeelerLoopInfo>) = Self::construct_with_in_place_t);
#[cfg(feature = "torque_base")]
rt::forward!(__optional_destruct_base<LocationReference> as Construct<LocationReference, Ptr<LocationReference>>: construct(&self, p1: in_place_t, __args: Ptr<LocationReference>) = Self::construct_with_in_place_t);
#[cfg(feature = "torque_base")]
rt::forward!(__optional_destruct_base<LocationReference> as Construct<LocationReference, LocationReference>: construct(&self, p1: in_place_t, __args: Ptr<LocationReference>) = Self::construct_with_in_place_t_location_reference);
rt::forward!(__optional_destruct_base<Stream> as Reset<()>: reset(&self) = Self::reset_stream);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<StackStartScope> as Reset<()>: reset(&self) = Self::reset_stack_start_scope);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<InternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>> as Reset<()>: reset(&self) = Self::reset_internal_scope);
#[cfg(feature = "unittests")]
rt::forward!(__optional_destruct_base<CopyableAny> as Reset<()>: reset(&self) = Self::reset_copyable_any);

#[cfg(feature = "unittests")]
impl<T: Copy> Reset<()> for __optional_destruct_base<DictionaryEntry<T>>
where
    DictionaryEntry<T>: memory::Destroy_2,
{
    #[inline(always)]
    unsafe fn reset(&self) { __optional_destruct_base::<DictionaryEntry<T>>::reset_2(self) }
}

#[cfg(feature = "unittests")]
rt::forward!(__optional_destruct_base<ASTNode> as Reset<()>: reset(&self) = Self::reset_ast_node);

impl<T: Copy> Reset<()> for __optional_destruct_base<function<*mut vector<T, allocator<T>>>>
where
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
{
    #[inline(always)]
    unsafe fn reset(&self) { __optional_destruct_base::<function<*mut vector<T, allocator<T>>>>::reset_2(self) }
}

impl<T: Copy, U: Copy> Reset<U> for __optional_destruct_base<list<T, allocator<T>>>
where
    __list_imp<T, allocator<T>>: DeleteNode<T, U>,
{
    #[inline(always)]
    unsafe fn reset(&self) { __optional_destruct_base::<list<T, allocator<T>>>::reset_2::<U>(self) }
}

#[cfg(feature = "testing")]
rt::forward!(__optional_destruct_base<ofstream> as Reset_2: reset(&self) = Self::reset_ofstream);

impl Reset<()> for __optional_destruct_base<string> {
    #[inline(always)]
    unsafe fn reset(&self) { __optional_destruct_base::<string>::reset_2(self) }
}

#[cfg(feature = "unittests")]
rt::forward!(OptionalDestructBaseCopyableAnyTuple as Reset<()>: reset(&self) = Self::reset_copyable_any_tuple);

impl<T: Copy, U: Copy, V: Copy> Reset<()> for __optional_destruct_base<tuple::tuple<T, U, V>>
where
    __tuple_impl_3<T, U, V>: tuple::Destroy_2,
{
    #[inline(always)]
    unsafe fn reset(&self) { __optional_destruct_base::<tuple::tuple<T, U, V>>::reset_2(self) }
}

#[cfg(feature = "unittests")]
rt::forward!(__optional_destruct_base<TupleCopyableAnyCopyableAny> as Reset<()>: reset(&self) = Self::reset_copyable_any_tuple);
#[cfg(feature = "unittests")]
rt::forward!(__optional_destruct_base<TupleCopyableAny> as Reset<()>: reset(&self) = Self::reset_copyable_any_tuple);

impl<T: Copy> Reset<()> for __optional_destruct_base<vector<T, allocator<T>>> {
    #[inline(always)]
    unsafe fn reset(&self) { __optional_destruct_base::<vector<T, allocator<T>>>::reset_2(self) }
}

#[cfg(feature = "cctest")]
rt::forward!(__optional_destruct_base<BackupIncumbentScope> as Reset<()>: reset(&self) = Self::reset_backup_incumbent_scope);
#[cfg(feature = "shell")]
rt::forward!(__optional_destruct_base<ContextScope> as Reset<()>: reset(&self) = Self::reset_context_scope);
#[cfg(feature = "unittests")]
rt::forward!(__optional_destruct_base<IsolateWrapper> as Reset<()>: reset(&self) = Self::reset_isolate_wrapper);
#[cfg(feature = "testing")]
rt::forward!(__optional_destruct_base<Locker> as Reset<()>: reset(&self) = Self::reset_locker);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<MicrotasksScope> as Reset<()>: reset(&self) = Self::reset_microtasks_scope);
#[cfg(feature = "shell")]
rt::forward!(__optional_destruct_base<SharedValueConveyor> as Reset<()>: reset(&self) = Self::reset_shared_value_conveyor);
#[cfg(feature = "cctest")]
rt::forward!(__optional_destruct_base<TryCatch> as Reset<()>: reset(&self) = Self::reset_try_catch);

impl<T: Copy> Reset<()> for __optional_destruct_base<LockGuard<T>>
where
    LockGuard<T>: Destroy_3,
{
    #[inline(always)]
    unsafe fn reset(&self) { __optional_destruct_base::<LockGuard<T>>::reset_2(self) }
}

#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<SideEffectCheckScope> as Reset<()>: reset(&self) = Self::reset_side_effect_check_scope);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<SweepingOnMutatorThreadForGlobalHandlesScope> as Reset<()>: reset(&self) = Self::reset_sweeping_on_mutator_thread_for_global_handles_scope);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<WeakProcessingForGlobalHandlesScope> as Reset<()>: reset(&self) = Self::reset_weak_processing_for_global_handles_scope);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<AllocationCounter> as Reset_5: reset(&self) = Self::reset_allocation_counter);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<AllowReindexScope> as Reset<()>: reset(&self) = Self::reset_allow_reindex_scope);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<HeritageParsingScope> as Reset<()>: reset(&self) = Self::reset_heritage_parsing_scope);
#[cfg(feature = "unittests")]
rt::forward!(__optional_destruct_base<CppGCManagedPtr<NativeModule>> as Reset<()>: reset(&self) = Self::reset_cpp_gc_managed_ptr);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<CpuFeatureScope> as Reset<()>: reset(&self) = Self::reset);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<ProfilingMigrationObserver> as Reset<()>: reset(&self) = Self::reset);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<ZoneVector<pair<Variable, OpIndex>>> as Reset<()>: reset(&self) = Self::reset);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<ZoneVector<u8>> as Reset<()>: reset(&self) = Self::reset);
#[cfg(feature = "unittests")]
rt::forward!(__optional_destruct_base<ZoneVector<Trivial>> as Reset<()>: reset(&self) = Self::reset);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<ZoneVector<ZoneVector<bool>>> as Reset<()>: reset(&self) = Self::reset);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<NodeOriginTable> as Reset<()>: reset(&self) = Self::reset);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<UseMap> as Reset<()>: reset(&self) = Self::reset);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<PendingSplice<MaglevGraphOptimizer>> as Reset<()>: reset(&self) = Self::reset);
#[cfg(feature = "tests")]
rt::forward!(__optional_destruct_base<DirectHandleVector<JSFunction>> as Reset<()>: reset(&self) = Self::reset_js_function);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<DisableTemporaryObjectTracking> as Reset<()>: reset(&self) = Self::reset_disable_temporary_object_tracking);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<DisallowJavascriptExecution> as Reset_3: reset(&self) = Self::reset_disallow_javascript_execution);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<DisallowSideEffectsInInterruptHandler> as Reset<()>: reset(&self) = Self::reset_disallow_side_effects_in_interrupt_handler);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<EmbedderStackStateScope> as Reset<()>: reset(&self) = Self::reset_embedder_stack_state_scope);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<FastJsonStringifier<u16>> as Reset<()>: reset(&self) = Self::reset_u16);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<GlobalSafepointScope> as Reset<()>: reset(&self) = Self::reset_global_safepoint_scope);
#[cfg(feature = "unittests")]
rt::forward!(__optional_destruct_base<HandleScope> as Reset<()>: reset(&self) = Self::reset_handle_scope);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<IgnoreLocalGCRequests> as Reset<()>: reset(&self) = Self::reset_ignore_local_gc_requests);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<ExceptionScope> as Reset<()>: reset(&self) = Self::reset_exception_scope);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<IsolateSafepointScope> as Reset<()>: reset(&self) = Self::reset_isolate_safepoint_scope);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<LinearAreaOriginalData> as Reset_3: reset(&self) = Self::reset_linear_area_original_data);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<MainAllocator> as Reset_6: reset(&self) = Self::reset_main_allocator);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<OFStream> as Reset<()>: reset(&self) = Self::reset_of_stream);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<counters_scopes::OptionalTimedHistogramScope> as Reset<()>: reset(&self) = Self::reset_optional_timed_histogram_scope);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<ParkedMutexGuard> as Reset_7: reset(&self) = Self::reset_parked_mutex_guard);

#[cfg(feature = "v8")]
impl<T: Copy> Reset<()> for __optional_destruct_base<ParserBaseBlockState<T>> {
    #[inline(always)]
    unsafe fn reset(&self) { __optional_destruct_base::<ParserBaseBlockState<T>>::reset_2(self) }
}

#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<PendingCompilationErrorHandler> as Reset_5: reset(&self) = Self::reset_pending_compilation_error_handler);
#[cfg(feature = "unittests")]
rt::forward!(__optional_destruct_base<PersistentHandlesScope> as Reset<()>: reset(&self) = Self::reset_persistent_handles_scope);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<RwxMemoryWriteScope> as Reset<()>: reset(&self) = Self::reset_rwx_memory_write_scope);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<SafepointScope> as Reset_7: reset(&self) = Self::reset_safepoint_scope);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<SetCurrentIsolateScope> as Reset<()>: reset(&self) = Self::reset_set_current_isolate_scope);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<SuppressDebug> as Reset<()>: reset(&self) = Self::reset_suppress_debug);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<TimedHistogramScope> as Reset<()>: reset(&self) = Self::reset_timed_histogram_scope);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<UnparkedScope> as Reset<()>: reset(&self) = Self::reset_unparked_scope);

#[cfg(feature = "v8")]
impl<const N: u16> Reset<()> for __optional_destruct_base<VMState<N>> {
    #[inline(always)]
    unsafe fn reset(&self) { __optional_destruct_base::<VMState<N>>::reset_2(self) }
}

#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<ZoneAbslFlatHashMapInstructionSelectorSum> as Reset<()>: reset(&self) = Self::reset_op_index);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<ZoneMapLess<i32, i32>> as Reset<()>: reset(&self) = Self::reset_i32);
#[cfg(feature = "unittests")]
rt::forward!(__optional_destruct_base<ZoneVector<CopyAssignable>> as Reset<()>: reset(&self) = Self::reset_2);
#[cfg(feature = "unittests")]
rt::forward!(__optional_destruct_base<ZoneVector<MoveAssignable>> as Reset<()>: reset(&self) = Self::reset_2);
#[cfg(feature = "unittests")]
rt::forward!(__optional_destruct_base<ZoneVector<NotAssignable>> as Reset<()>: reset(&self) = Self::reset_2);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<BytecodeOffsetIterator> as Reset_2: reset(&self) = Self::reset_bytecode_offset_iterator);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<TFDataAndPipeline> as Reset<()>: reset(&self) = Self::reset_tf_data_and_pipeline);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<PipelineState> as Reset_6: reset(&self) = Self::reset_pipeline_state);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<CodegenComponent> as Reset<()>: reset(&self) = Self::reset_codegen_component);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<GraphComponent> as Reset<()>: reset(&self) = Self::reset_graph_component);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<InstructionComponent> as Reset<()>: reset(&self) = Self::reset_instruction_component);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<RegisterComponent> as Reset<()>: reset(&self) = Self::reset_register_component);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<BytecodeGeneratorContextScope> as Reset<()>: reset(&self) = Self::reset_context_scope);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<BytecodeGeneratorCurrentScope> as Reset<()>: reset(&self) = Self::reset_current_scope);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<HoleCheckElisionScope> as Reset<()>: reset(&self) = Self::reset_hole_check_elision_scope);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<MaglevGraphLabellerScope> as Reset<()>: reset(&self) = Self::reset_maglev_graph_labeller_scope);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<SubgraphBaseLabel<MaglevSubGraphBuilder, MaglevGraphBuilder>> as Reset<()>: reset(&self) = Self::reset_subgraph_base_label);
#[cfg(feature = "torque_base")]
rt::forward!(__optional_destruct_base<CfgAssembler> as Reset_4: reset(&self) = Self::reset_cfg_assembler);
#[cfg(feature = "torque_base")]
rt::forward!(__optional_destruct_base<VisitResult> as Reset_4: reset(&self) = Self::reset_visit_result);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<CompileLazyTimingScope> as Reset<()>: reset(&self) = Self::reset_compile_lazy_timing_scope);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<TraceFunctionExit> as Reset_2: reset(&self) = Self::reset_trace_function_exit);
#[cfg(feature = "unittests")]
rt::forward!(__optional_destruct_base<CodeSpaceWriteScope> as Reset_3: reset(&self) = Self::reset_code_space_write_scope);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<CompilationEnv> as Reset<()>: reset(&self) = Self::reset_compilation_env);
#[cfg(feature = "testing")]
rt::forward!(__optional_destruct_base<WasmCompilationResult> as Reset<()>: reset(&self) = Self::reset_wasm_compilation_result);
#[cfg(feature = "v8")]
rt::forward!(__optional_destruct_base<GeneratorRecursionScope> as Reset<()>: reset(&self) = Self::reset_generator_recursion_scope);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalDestructBaseTrue<_Tp> {
    pub __val: _Tp,
    pub __engaged: bool,
}

impl<_Tp: Copy> OptionalDestructBaseTrue<_Tp> {
    #[inline(always)]
    pub unsafe fn __null_state(&self) -> Ptr<i8> { Ptr::new(&raw const self.__val as *mut i8) }
}

impl<_Tp: Copy> OptionalDestructBaseTrue<_Tp> {
    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        *self.__val.p().cast::<OptionalDestructBaseUnion<_Tp>>().m() =
            *other.__val.p().cast::<OptionalDestructBaseUnion<_Tp>>();
        self.m().__engaged = other.__engaged;
        self.p()
    }

    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        *self.__val.p().cast::<OptionalDestructBaseUnion<_Tp>>().m() =
            *other.__val.p().cast::<OptionalDestructBaseUnion<_Tp>>();
        self.m().__engaged = other.__engaged;
        self.p()
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { __val: rt::room::<_Tp>(), __engaged: false } }

    #[inline]
    pub unsafe fn construct(&self) {
        *self.__null_state().m() = 0;
        self.m().__engaged = false;
    }

    #[inline]
    pub unsafe fn with_in_place_t(p1: in_place_t, __args: _Tp) -> Self { Self { __val: __args, __engaged: true } }

    #[inline]
    pub unsafe fn with_in_place_t_2(p1: in_place_t, __args: Ptr<_Tp>) -> Self {
        Self { __val: *__args, __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_4<T: Copy>(p1: in_place_t, __args: T) -> Self
    where
        _Tp: NewWithNullMaybeType<T>,
    {
        Self { __val: <_Tp as NewWithNullMaybeType<T>>::new(__args), __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_3<T: Copy, U: Copy>(p1: in_place_t, __args: T) -> Self
    where
        _Tp: small_vector::New<T, U>,
    {
        Self { __val: <_Tp as small_vector::New<T, U>>::new(__args), __engaged: true }
    }

    #[inline]
    pub unsafe fn reset(&self) {
        if self.__engaged {
            self.m().__engaged = false;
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
pub type OptionalDestructBaseI8 = OptionalDestructBaseTrue<variant_3<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>>;

#[cfg(feature = "unittests")]
pub type OptionalDestructBaseElementOfImplCorpusTypeVariantI32 =
    OptionalDestructBaseTrue<variant_3<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>>;

#[cfg(feature = "unittests")]
pub type OptionalDestructBaseElementOfImplCorpusTypeVariantU32 =
    OptionalDestructBaseTrue<variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>>;

#[cfg(feature = "unittests")]
pub type OptionalDestructBaseFlag = OptionalDestructBaseTrue<variant_3<__traits_2<Flag, Flag>, UnionFlag>>;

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
    pub unsafe fn __null_state(&self) -> Ptr<i8> { Ptr::new(&raw const self.__val as *mut i8) }
}

impl OptionalDestructBaseTrue<i32> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { __val: 0, __engaged: false } }
}

impl OptionalDestructBaseTrue<i8> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { __val: 0, __engaged: false } }
}

impl<T: Copy> OptionalDestructBaseTrue<Ptr<T>> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { __val: Ptr::null(), __engaged: false } }

    #[inline]
    pub unsafe fn with_in_place_t_ptr<U: Copy>(p1: in_place_t, __args: Ptr<U>) -> Self {
        Self { __val: __args.cast(), __engaged: true }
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
    pub unsafe fn with_in_place_t_i8<const N: usize>(p1: in_place_t, __args: Ptr<[i8; N]>) -> Self {
        Self { __val: string_view::from_value(__args.cast()), __engaged: true }
    }
}

impl OptionalDestructBaseTrue<MemoryRegion> {
    #[inline]
    pub unsafe fn construct_with_in_place_t(&self, p1: in_place_t, __args: Ptr<MemoryRegion>) {
        self.m().__val = *__args;
        self.m().__engaged = true;
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> OptionalDestructBaseTrue<MaybeDirectHandle<T>> {
    #[inline]
    pub unsafe fn with_in_place_t_handle<U: Copy>(p1: in_place_t, __args: Handle_2<U>) -> Self {
        Self { __val: MaybeDirectHandle::from_handle::<U, _>(__args), __engaged: true }
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy> OptionalDestructBaseTrue<TNode<T>> {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn with_in_place_t_checked_node<U: Copy>(
        p1: in_place_t,
        __args: Ptr<CodeAssemblerCheckedNode<U, true>>,
    ) -> Self {
        Self { __val: __args.to_t_node::<T>(), __engaged: true }
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn with_in_place_t_5(p1: in_place_t, __args: TNode<ReadOnly<Undefined>>) -> Self {
        Self { __val: TNode::from_t_node_undefined_read_only(__args), __engaged: true }
    }
}

#[cfg(feature = "v8")]
impl OptionalDestructBaseTrue<Type> {
    #[inline]
    pub unsafe fn with_in_place_t_word_type<const N: usize>(p1: in_place_t, __args: Ptr<WordType<N>>) -> Self {
        Self { __val: __args.base, __engaged: true }
    }
}

impl<_Tp: Copy> New_3 for OptionalDestructBaseTrue<_Tp> {
    #[inline(always)]
    unsafe fn new() -> Self { OptionalDestructBaseTrue::<_Tp>::new() }
}

pub trait NewWithNullMaybeType<T>: Sized {
    unsafe fn new(p1: T) -> Self;
}

impl<_Tp: Copy, T: Copy> NewWithInPlaceTAndArgs<_Tp, T> for OptionalDestructBaseTrue<_Tp> {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, __args: _Tp) -> Self { OptionalDestructBaseTrue::<_Tp>::with_in_place_t(p1, __args) }
}

rt::forward!(OptionalDestructBaseTrue<MemoryRegion> as ConstructMemoryRegion<MemoryRegion, MemoryRegion>: construct(&self, p1: in_place_t, __args: Ptr<MemoryRegion>) = Self::construct_with_in_place_t);
#[cfg(feature = "v8")]
rt::forward!(OptionalDestructBaseTrue<BasicBlockRef> as ConstructMemoryRegion<BasicBlockRef, Ptr<Ptr<BasicBlockRef>>>: construct(&self, p1: in_place_t, __args: Ptr<BasicBlockRef>) = Self::construct_with_in_place_t);

pub trait Destroy<T>: Sized {
    unsafe fn destroy(&self);
}

pub trait New_3: Sized {
    unsafe fn new() -> Self;
}

pub trait Construct<T, _Args0>: Sized {
    unsafe fn construct(&self, p1: in_place_t, __args: Ptr<T>);
}

pub trait NewWithInPlaceTAndArgs<T, _Args0>: Sized {
    unsafe fn new(p1: in_place_t, __args: T) -> Self;
}

pub trait ConstructMemoryRegion<_Tp, _Args0>: Sized {
    unsafe fn construct(&self, p1: in_place_t, __args: Ptr<_Tp>);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base<_Tp, T> {
    pub base: T,
    pub _of: PhantomData<_Tp>,
}

rt::derives!([_Tp: Copy, T: Copy] __optional_storage_base<_Tp, T>, base: T);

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
        T: New_3,
    {
        Self { base: <T as New_3>::new(), _of: PhantomData }
    }
}

impl __optional_storage_base<i32, OptionalDestructBaseTrue<i32>> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: OptionalDestructBaseTrue::<i32>::new_2(), _of: PhantomData } }
}

impl<_Tp: Copy> __optional_storage_base<_Tp, __optional_destruct_base<_Tp>> {
    #[inline]
    pub unsafe fn construct_with_in_place_t<T: Copy, U: Copy>(&self, p1: in_place_t, p2: Ptr<T>)
    where
        __optional_destruct_base<_Tp>: Construct<T, U>,
    {
        <__optional_destruct_base<_Tp> as Construct<T, U>>::construct(self, p1, p2);
    }

    #[inline]
    pub unsafe fn destroy<T: Copy>(&self)
    where
        __optional_destruct_base<_Tp>: Destroy<T>,
    {
        <__optional_destruct_base<_Tp> as Destroy<T>>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self) { __optional_destruct_base::<_Tp>::construct(self); }

    #[inline]
    pub unsafe fn destroy_3(&self) { __optional_destruct_base::<_Tp>::destroy_2(self); }

    #[inline]
    pub unsafe fn has_value(&self) -> bool { self.__engaged }

    #[inline]
    pub unsafe fn __get_mut(&self) -> Ptr<_Tp> { self.__val.p() }

    #[inline]
    pub unsafe fn __get(&self) -> Ptr<_Tp> { self.__val.p() }

    #[inline]
    pub unsafe fn __get_move(&self) -> Ptr<_Tp> { self.__val.p() }

    #[inline]
    pub unsafe fn __construct<_Args0: Copy, T: Copy>(&self, __args: T)
    where
        Ptr<_Tp>: ConstructAtChunkSourceChunk<T, _Args0, 0, 0, false>,
    {
        <Ptr<_Tp> as ConstructAtChunkSourceChunk<T, _Args0, 0, 0, false>>::__construct_at(self.__val.p(), __args);
        self.m().__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_6<T: Copy, U: Copy>(&self, __args: T, __args_2: U)
    where
        _Tp: NewWithObject<T, U>,
    {
        __construct_at_with_2_args_2(self.__val.p(), __args, __args_2);
        self.m().__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_4<_Args0: Copy, T: Copy>(&self, __args: Ptr<T>)
    where
        Ptr<_Tp>: ConstructAtJsonObject<Ptr<T>, _Args0>,
    {
        __construct_at_with_arg_4::<_, _Args0, _>(self.__val.p(), __args);
        self.m().__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_7<T: Copy, U: Copy>(&self, __args: T, __args_2: U)
    where
        Ptr<_Tp>: ConstructAtCopyAssignable<T, U, (), ()>,
    {
        __construct_at_with_2_args::<_, _, _, (), ()>(self.__val.p(), __args, __args_2);
        self.m().__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_ref_2<T: Copy, U: Copy, V: Copy, W: Copy>(
        &self,
        __args: Ptr<T>,
        __args_2: Ptr<U>,
        __args_3: V,
    ) where
        Ptr<_Tp>: ConstructAtMicrotasksScope<T, W, V>,
    {
        __construct_at_ptr_2::<_, _, _, _, W>(self.__val.p(), __args, __args_2, __args_3);
        self.m().__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_3(&self)
    where
        _Tp: v8_maybe::New,
    {
        __construct_at(self.__val.p());
        self.m().__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_5<_Args1: Copy, _Args2: Copy, T: Copy, U: Copy, V: Copy>(
        &self,
        __args: Ptr<T>,
        __args_2: _Args1,
        __args_3: _Args2,
        __args_4: U,
        __args_5: V,
    ) where
        Ptr<_Tp>: ConstructAtLoadOp<Ptr<T>, _Args1, _Args2, U, V, (), ()>,
    {
        __construct_at_with_5_args::<_Tp, Ptr<T>, _Args1, _Args2, U, V, (), ()>(
            self.__val.p(),
            __args,
            __args_2,
            __args_3,
            __args_4,
            __args_5,
        );
        self.m().__engaged = true;
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __construct_8<T: Copy, U: Copy, V: Copy>(&self, __args: Ptr<T>, __args_2: U)
    where
        _Tp: maglev_reducer::New<V, U>,
    {
        __construct_at_with_2_args_6::<_, _, _, V>(self.__val.p(), __args, __args_2);
        self.m().__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_2(&self)
    where
        Ptr<_Tp>: ConstructAtType,
    {
        __construct_at_3(self.__val.p());
        self.m().__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_ref<T: Copy, U: Copy, V: Copy>(&self, __args: Ptr<T>, __args_2: U, __args_3: V)
    where
        Ptr<_Tp>: ConstructAtStr<Ptr<T>, U, V, (), (), (), false>,
    {
        __construct_at_with_3_args::<_, _, _, _, (), (), (), false>(self.__val.p(), __args, __args_2, __args_3);
        self.m().__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_ptr<T: Copy, U: Copy, V: Copy, W: Copy>(
        &self,
        __args: Ptr<T>,
        __args_2: Ptr<U>,
        __args_3: V,
        __args_4: Ptr<W>,
    ) where
        Ptr<_Tp>: ConstructAtF64<Ptr<T>, Ptr<U>, V, Ptr<W>, (), (), ()>,
    {
        __construct_at_with_4_args::<_Tp, Ptr<T>, Ptr<U>, V, Ptr<W>, (), (), ()>(
            self.__val.p(),
            __args,
            __args_2,
            __args_3,
            __args_4,
        );
        self.m().__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_from_optional_copy_base_2(
        &self,
        __opt: Ptr<OptionalCopyBaseFalse<_Tp, __optional_destruct_base<_Tp>>>,
    ) where
        Ptr<_Tp>: ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<_Tp>, 0, 0, false>,
    {
        if __opt.has_value() {
            self.__construct::<Ptr<_Tp>, Ptr<_Tp>>(__opt.__get());
        }
    }

    #[inline]
    pub unsafe fn __construct_from_optional_move_base(
        &self,
        __opt: Ptr<__optional_move_base<_Tp, __optional_destruct_base<_Tp>>>,
    ) where
        Ptr<_Tp>: ConstructAtChunkSourceChunk<Ptr<_Tp>, _Tp, 0, 0, false>,
    {
        if __opt.has_value() {
            self.__construct::<_Tp, Ptr<_Tp>>(__opt.__get_move());
        }
    }

    #[inline]
    pub unsafe fn __construct_from_optional_copy_base(
        &self,
        __opt: Ptr<OptionalCopyBaseFalse<_Tp, __optional_destruct_base<_Tp>>>,
    ) where
        Ptr<_Tp>: ConstructAtJsonObject<Ptr<_Tp>, Ptr<_Tp>>,
    {
        if __opt.has_value() {
            self.__construct_4::<Ptr<_Tp>, _Tp>(__opt.__get());
        }
    }

    #[inline]
    pub unsafe fn __construct_from(&self, __opt: Ptr<__optional_move_base<_Tp, __optional_destruct_base<_Tp>>>)
    where
        Ptr<_Tp>: ConstructAtJsonObject<Ptr<_Tp>, _Tp>,
    {
        if __opt.has_value() {
            self.__construct_4::<_Tp, _Tp>(__opt.__get_move());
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

impl<T: Copy> __optional_storage_base<Ptr<T>, OptionalDestructBaseTrue<Ptr<T>>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__ptr<U: Copy>(p1: in_place_t, p2: Ptr<U>) -> Self {
        Self { base: OptionalDestructBaseTrue::with_in_place_t_ptr(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: OptionalDestructBaseTrue::<Ptr<T>>::new_2(), _of: PhantomData } }
}

impl<_Tp: Copy> __optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>> {
    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        OptionalDestructBaseTrue::<_Tp>::assign_move(self, other.cast());
        self.p()
    }

    #[inline]
    pub unsafe fn construct(&self) { OptionalDestructBaseTrue::<_Tp>::construct(self); }

    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        OptionalDestructBaseTrue::<_Tp>::assign(self, other.cast());
        self.p()
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__2(p1: in_place_t, p2: Ptr<_Tp>) -> Self {
        Self { base: OptionalDestructBaseTrue::with_in_place_t_2(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__4<T: Copy>(p1: in_place_t, p2: T) -> Self
    where
        _Tp: NewWithNullMaybeType<T>,
    {
        Self { base: OptionalDestructBaseTrue::<_Tp>::with_in_place_t_4::<T>(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__3<T: Copy, U: Copy>(p1: in_place_t, p2: T) -> Self
    where
        _Tp: small_vector::New<T, U>,
    {
        Self { base: OptionalDestructBaseTrue::<_Tp>::with_in_place_t_3::<T, U>(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn construct_with_in_place_t<T: Copy>(&self, p1: in_place_t, p2: Ptr<_Tp>)
    where
        OptionalDestructBaseTrue<_Tp>: ConstructMemoryRegion<_Tp, T>,
    {
        <OptionalDestructBaseTrue<_Tp> as ConstructMemoryRegion<_Tp, T>>::construct(self, p1, p2);
    }

    #[inline]
    pub unsafe fn has_value(self) -> bool { self.__engaged }

    #[inline]
    pub unsafe fn has_value_2(&self) -> bool { self.__engaged }

    #[inline]
    pub unsafe fn __get_mut(&self) -> Ptr<_Tp> { self.__val.p() }

    #[inline]
    pub unsafe fn __get(&self) -> Ptr<_Tp> { self.__val.p() }

    #[inline]
    pub unsafe fn __get_move(&self) -> Ptr<_Tp> { self.__val.p() }

    #[inline]
    pub unsafe fn __construct_2(&self)
    where
        Ptr<_Tp>: ConstructAt,
    {
        <Ptr<_Tp> as ConstructAt>::__construct_at(self.__val.p());
        self.m().__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct<_Args0: Copy, T: Copy>(&self, __args: T)
    where
        Ptr<_Tp>: ConstructAtChunkSourceChunk<T, _Args0, 0, 0, false>,
    {
        <Ptr<_Tp> as ConstructAtChunkSourceChunk<T, _Args0, 0, 0, false>>::__construct_at(self.__val.p(), __args);
        self.m().__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_3<_Args0: Copy, T: Copy>(&self, __args: T)
    where
        Ptr<_Tp>: ConstructAtJsonObject<T, _Args0>,
    {
        __construct_at_with_arg_4::<_, _Args0, _>(self.__val.p(), __args);
        self.m().__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_move_2<_Args1: Copy, const N: usize, T: Copy>(
        &self,
        __args: in_place_index_t<N>,
        __args_2: T,
    ) where
        _Tp: NewWithInPlaceIndexTAndArgsI8<N, T, _Args1>,
    {
        __construct_at_variant_ptr::<_, _Args1, _, _>(self.__val.p(), __args, __args_2);
        self.m().__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_move<_Args0: Copy, T: Copy>(&self, __args: _Args0, __args_2: T)
    where
        Ptr<_Tp>: ConstructAtCopyAssignable<_Args0, T, (), ()>,
    {
        __construct_at_with_2_args::<_, _, _, (), ()>(self.__val.p(), __args, __args_2);
        self.m().__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_4<T: Copy, U: Copy>(&self, __args: T, __args_2: U)
    where
        _Tp: NewWithObject<T, U>,
    {
        __construct_at_with_2_args_2(self.__val.p(), __args, __args_2);
        self.m().__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_from<T: Copy>(&self, __opt: Ptr<optional_2<T>>)
    where
        Ptr<_Tp>: ConstructAtChunkSourceChunk<T, T, 0, 0, false>,
    {
        if __opt.has_value() {
            self.__construct::<T, T>(*__opt.__get_move());
        }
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
impl<T: Copy> __optional_storage_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>> {
    #[inline]
    pub unsafe fn with_in_place_t_and_dictionary_entry(p1: in_place_t, p2: Ptr<DictionaryEntry<T>>) -> Self
    where
        T: NewWithZone<Ptr<T>, false, (), (), (), false>,
    {
        Self {
            base: __optional_destruct_base::<DictionaryEntry<T>>::with_in_place_t_dictionary_entry(p1, p2),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __assign_from(
        &self,
        __opt: Ptr<
            OptionalMoveAssignBaseFalse<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >,
        >,
    ) where
        DictionaryEntry<T>: algorithm::AssignMove + memory::Destroy_2,
        T: NewWithZone<Ptr<T>, false, (), (), (), false>,
    {
        if self.__engaged == __opt.has_value() {
            if self.__engaged {
                <DictionaryEntry<T> as algorithm::AssignMove>::assign_move(&self.__val, __opt.__get_move());
            }
        } else if self.__engaged {
            self.reset_2();
        } else {
            self.__construct::<DictionaryEntry<T>, _>(__opt.__get_move());
        }
    }
}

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
    pub unsafe fn with_in_place_t_and__5(p1: in_place_t, p2: i32) -> Self {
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

pub type OptionalStorageBaseFnFunction_2 = __optional_storage_base<
    function<*mut vector<SetI32AllocatorI32, allocator<SetI32AllocatorI32>>>,
    OptionalDestructBaseFnFunction_2,
>;

pub type OptionalStorageBaseFnFunction_3 =
    __optional_storage_base<function<*mut vector<string, allocator<string>>>, OptionalDestructBaseFnFunction_3>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseFnFunction_4 = __optional_storage_base<
    function<*mut VectorValueVector>,
    __optional_destruct_base<function<*mut VectorValueVector>>,
>;

pub type OptionalStorageBaseFnFunction_5 =
    __optional_storage_base<function<*mut VectorI32Vector>, __optional_destruct_base<function<*mut VectorI32Vector>>>;

pub type OptionalStorageBaseFnFunction_6 =
    __optional_storage_base<function<*mut VectorU8Vector>, __optional_destruct_base<function<*mut VectorU8Vector>>>;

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

pub type OptionalStorageBaseUnitValue =
    __optional_storage_base<optional_2<u32>, OptionalDestructBaseTrue<optional_2<u32>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseUnit =
    __optional_storage_base<optional_3<Unit>, OptionalDestructBaseTrue<optional_3<Unit>>>;

pub type OptionalStorageBaseUsizeOptional =
    __optional_storage_base<optional_2<usize>, OptionalDestructBaseTrue<optional_2<usize>>>;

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
    __optional_storage_base<pair<Ptr<Node>, u32>, OptionalDestructBaseTrue<pair<Ptr<Node>, u32>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseNodeUsize =
    __optional_storage_base<pair<Ptr<Node>, usize>, OptionalDestructBaseTrue<pair<Ptr<Node>, usize>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseUseInterval =
    __optional_storage_base<pair<UseInterval, UseInterval>, OptionalDestructBaseTrue<pair<UseInterval, UseInterval>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseValueNodePair = __optional_storage_base<
    pair<Ptr<ValueNode>, Ptr<ValueNode>>,
    OptionalDestructBaseTrue<pair<Ptr<ValueNode>, Ptr<ValueNode>>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseModuleTypeIndex =
    __optional_storage_base<pair<ModuleTypeIndex, u32>, OptionalDestructBaseTrue<pair<ModuleTypeIndex, u32>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseWasmWrapperHandle =
    __optional_storage_base<shared_ptr<WasmWrapperHandle>, __optional_destruct_base<shared_ptr<WasmWrapperHandle>>>;

impl __optional_storage_base<string, __optional_destruct_base<string>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__2(p1: in_place_t, p2: Ptr<string>) -> Self {
        Self { base: __optional_destruct_base::<string>::with_in_place_t_2(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__i8<const N: usize>(p1: in_place_t, p2: Ptr<[i8; N]>) -> Self {
        Self { base: __optional_destruct_base::<string>::with_in_place_t_i8(p1, p2), _of: PhantomData }
    }
}

impl __optional_storage_base<string_view, OptionalDestructBaseTrue<string_view>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__i8<const N: usize>(p1: in_place_t, p2: Ptr<[i8; N]>) -> Self {
        Self { base: OptionalDestructBaseTrue::with_in_place_t_i8(p1, p2), _of: PhantomData }
    }
}

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseCopyableAnyTupleCopyableAny = __optional_storage_base<
    tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
    OptionalDestructBaseCopyableAnyTuple,
>;

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    __optional_storage_base<tuple_4<T, U, V, W>, __optional_destruct_base<tuple_4<T, U, V, W>>>
{
    #[inline]
    pub unsafe fn with_in_place_t_and__tuple(p1: in_place_t, p2: Ptr<tuple_4<T, U, V, W>>) -> Self
    where
        TupleImplUsize_2<T, U, V, W>: NewMoveUsize,
    {
        Self { base: __optional_destruct_base::<tuple_4<T, U, V, W>>::with_in_place_t_tuple(p1, p2), _of: PhantomData }
    }
}

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseCopyableAnyTuple = __optional_storage_base<
    tuple::tuple<CopyableAny, CopyableAny, CopyableAny>,
    __optional_destruct_base<tuple::tuple<CopyableAny, CopyableAny, CopyableAny>>,
>;

impl<T: Copy, U: Copy, V: Copy>
    __optional_storage_base<tuple::tuple<T, U, V>, __optional_destruct_base<tuple::tuple<T, U, V>>>
{
    #[inline]
    pub unsafe fn with_in_place_t_and__2(p1: in_place_t, p2: Ptr<tuple::tuple<T, U, V>>) -> Self
    where
        __tuple_impl_3<T, U, V>: NewCopyUsize,
    {
        Self { base: __optional_destruct_base::<tuple::tuple<T, U, V>>::with_in_place_t_2(p1, p2), _of: PhantomData }
    }
}

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseElementOfImplCorpusTypeTupleCopyableAnyCopyableAny = __optional_storage_base<
    tuple::tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
    __optional_destruct_base<tuple::tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>>,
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
    tuple::tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
    OptionalDestructBaseTrue<tuple::tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseASTNode = __optional_storage_base<
    tuple::tuple<ASTNode, CopyableAny, CopyableAny>,
    __optional_destruct_base<tuple::tuple<ASTNode, CopyableAny, CopyableAny>>,
>;

pub type OptionalStorageBaseI32TupleTuple = __optional_storage_base<
    tuple::tuple<i32, i32, tuple_1_2>,
    OptionalDestructBaseTrue<tuple::tuple<i32, i32, tuple_1_2>>,
>;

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
    __optional_storage_base<TupleTuple<tuple_1_3>, OptionalDestructBaseTrue<TupleTuple<tuple_1_3>>>;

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
    __optional_storage_base<variant_3<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>, OptionalDestructBaseI8>;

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
    variant_3<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
    OptionalDestructBaseElementOfImplCorpusTypeVariantI32,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseElementOfImplCorpusTypeVariantU32 = __optional_storage_base<
    variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
    OptionalDestructBaseElementOfImplCorpusTypeVariantU32,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseElementOfImplCorpusTypeVariant = __optional_storage_base<
    variant_2<8, CopyAssignmentElementOfImplCorpusType>,
    OptionalDestructBaseTrue<variant_2<8, CopyAssignmentElementOfImplCorpusType>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseElementOfImplCorpusTypeVariantVariant_2 = __optional_storage_base<
    variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
    OptionalDestructBaseTrue<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseFlag =
    __optional_storage_base<variant_3<__traits_2<Flag, Flag>, UnionFlag>, OptionalDestructBaseFlag>;

impl<T: Copy> __optional_storage_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>> {
    #[inline]
    pub unsafe fn destroy_2(&self) { __optional_destruct_base::<vector<T, allocator<T>>>::destroy(self); }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with_in_place_t_and__2(p1: in_place_t, p2: Ptr<vector<T, allocator<T>>>) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    {
        Self { base: __optional_destruct_base::<vector<T, allocator<T>>>::with_in_place_t_2(p1, p2), _of: PhantomData }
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
    vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>,
    __optional_destruct_base<vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>>,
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
pub type OptionalStorageBaseFnFunctionRef_2 = __optional_storage_base<
    FunctionRef<unsafe fn(usize, *mut ValueNode, *mut ValueNode) -> ReduceResult>,
    OptionalDestructBaseFnFunctionRef,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseValueNodeSmallVector =
    __optional_storage_base<SmallVector<Ptr<ValueNode>, 8>, __optional_destruct_base<SmallVector<Ptr<ValueNode>, 8>>>;

#[cfg(feature = "shell")]
pub type OptionalStorageBaseI8UniqueArray =
    __optional_storage_base<UniqueArray<i8>, __optional_destruct_base<UniqueArray<i8>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseUsizeVector_2 =
    __optional_storage_base<Vector<usize>, OptionalDestructBaseTrue<Vector<usize>>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseCppGCManagedPtr =
    __optional_storage_base<CppGCManagedPtr<NativeModule>, __optional_destruct_base<CppGCManagedPtr<NativeModule>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseInternalizedStringDirectHandle = __optional_storage_base<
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
pub type OptionalStorageBaseMapHandle = __optional_storage_base<Handle_2<Map>, OptionalDestructBaseTrue<Handle_2<Map>>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseObjectHandle =
    __optional_storage_base<Handle<Object>, OptionalDestructBaseTrue<Handle<Object>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseStringHandle =
    __optional_storage_base<Handle_2<String>, OptionalDestructBaseTrue<Handle_2<String>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseJSArrayMaybeDirectHandle =
    __optional_storage_base<MaybeDirectHandle<JSArray>, OptionalDestructBaseTrue<MaybeDirectHandle<JSArray>>>;

#[cfg(feature = "v8")]
impl<T: Copy> __optional_storage_base<MaybeDirectHandle<T>, OptionalDestructBaseTrue<MaybeDirectHandle<T>>> {
    #[inline]
    pub unsafe fn with_in_place_t_and_handle<U: Copy>(p1: in_place_t, p2: Handle_2<U>) -> Self {
        Self { base: OptionalDestructBaseTrue::with_in_place_t_handle(p1, p2), _of: PhantomData }
    }
}

#[cfg(feature = "v8")]
pub type OptionalStorageBaseObjectMaybeDirectHandle =
    __optional_storage_base<MaybeDirectHandle<Object>, OptionalDestructBaseTrue<MaybeDirectHandle<Object>>>;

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
        p2: Ptr<CodeAssemblerCheckedNode<U, true>>,
    ) -> Self {
        Self { base: OptionalDestructBaseTrue::with_in_place_t_checked_node(p1, p2), _of: PhantomData }
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn with_in_place_t_and__5(p1: in_place_t, p2: TNode<ReadOnly<Undefined>>) -> Self {
        Self { base: OptionalDestructBaseTrue::with_in_place_t_5(p1, p2), _of: PhantomData }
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
pub type OptionalStorageBaseInternalizedStringTagged =
    __optional_storage_base<Tagged<InternalizedString>, OptionalDestructBaseTrue<Tagged<InternalizedString>>>;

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
        &self,
        p1: in_place_t,
        p2: Ptr<AccountingAllocator>,
        p3: Ptr<[i8; N]>,
    ) {
        __optional_destruct_base::<Zone>::construct_with_in_place_t::<N>(self, p1, p2, p3);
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
    pub unsafe fn with_in_place_t_and__move<const N: usize>(p1: in_place_t, p2: Ptr<WordType<N>>) -> Self {
        Self { base: OptionalDestructBaseTrue::with_in_place_t_word_type(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn __construct_from_optional<T: Copy>(&self, __opt: Ptr<optional_3<T>>)
    where
        Ptr<Type>: ConstructAtChunkSourceChunk<Ptr<T>, T, 0, 0, false>,
    {
        if __opt.cast::<__optional_storage_base<T, OptionalDestructBaseTrue<T>>>().has_value_2() {
            self.__construct::<T, Ptr<T>>(
                __opt.cast::<__optional_storage_base<T, OptionalDestructBaseTrue<T>>>().__get_move(),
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
pub type OptionalStorageBaseJSFunctionV =
    __optional_storage_base<V<JSFunction>, OptionalDestructBaseTrue<V<JSFunction>>>;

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
    IgnoreListCursor<tuple_3<Ptr<ValueNode>>>,
    OptionalDestructBaseTrue<IgnoreListCursor<tuple_3<Ptr<ValueNode>>>>,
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
    __optional_storage_base<Ptr<Binding<LocalLabel>>, OptionalDestructBaseTrue<Ptr<Binding<LocalLabel>>>>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseLocalLabel =
    __optional_storage_base<Binding<LocalLabel>, __optional_destruct_base<Binding<LocalLabel>>>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseLocalValue =
    __optional_storage_base<Ptr<Binding<LocalValue>>, OptionalDestructBaseTrue<Ptr<Binding<LocalValue>>>>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseGenericType =
    __optional_storage_base<SpecializationKey<GenericType>, __optional_destruct_base<SpecializationKey<GenericType>>>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseTypePtr =
    __optional_storage_base<Stack<Ptr<types::Type>>, __optional_destruct_base<Stack<Ptr<types::Type>>>>;

#[cfg(feature = "torque_base")]
impl<T: Copy> __optional_storage_base<Stack<T>, __optional_destruct_base<Stack<T>>> {
    #[inline]
    pub unsafe fn with_in_place_t_and_stack(p1: in_place_t, p2: Ptr<Stack<T>>) -> Self {
        Self { base: __optional_destruct_base::with_in_place_t_stack(p1, p2), _of: PhantomData }
    }
}

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseStringStack =
    __optional_storage_base<Stack<string>, __optional_destruct_base<Stack<string>>>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseDefinitionLocation =
    __optional_storage_base<Stack<DefinitionLocation>, __optional_destruct_base<Stack<DefinitionLocation>>>;

impl<T: Copy, _Tp: Copy, U: Copy> ConstructCord<T, U> for __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>
where
    __optional_destruct_base<_Tp>: Construct<T, U>,
{
    #[inline(always)]
    unsafe fn construct(&self, p1: in_place_t, p2: Ptr<T>) {
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::construct_with_in_place_t::<T, U>(self, p1, p2)
    }
}

impl<_Tp: Copy, T: Copy> ConstructCord<_Tp, T> for __optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>>
where
    OptionalDestructBaseTrue<_Tp>: ConstructMemoryRegion<_Tp, T>,
{
    #[inline(always)]
    unsafe fn construct(&self, p1: in_place_t, p2: Ptr<_Tp>) {
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::construct_with_in_place_t::<T>(self, p1, p2)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    __optional_storage_base<
        variant<T, __copy_constructor<T, U>>,
        __optional_destruct_base<variant<T, __copy_constructor<T, U>>>,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __construct_move<_Args1: Copy, const N: usize, V: Copy>(
        &self,
        __args: in_place_index_t<N>,
        __args_2: V,
    ) where
        variant<T, __copy_constructor<T, U>>: NewWithInPlaceIndexTAndArgsI8<N, V, _Args1>,
    {
        __construct_at_variant_ptr::<_, _Args1, _, _>(self.__val.p(), __args, __args_2);
        self.m().__engaged = true;
    }
}

#[cfg(feature = "v8")]
impl __optional_storage_base<MainAllocator, __optional_destruct_base<MainAllocator>> {
    #[inline]
    pub unsafe fn __construct_local_heap<T: Copy>(
        &self,
        __args: Ptr<LocalHeap>,
        __args_2: Ptr<T>,
        __args_3: StrongAlias<IsNewGenerationTag, bool>,
    ) {
        __construct_at_main_allocator(self.__val.p(), __args, __args_2, __args_3);
        self.m().__engaged = true;
    }
}

#[cfg(feature = "v8")]
impl OptionalStorageBaseSubgraphBaseLabel {
    #[inline]
    pub unsafe fn __construct_maglev_sub_graph_builder(
        &self,
        __args: Ptr<MaglevSubGraphBuilder>,
        __args_2: i32,
        __args_3: initializer_list<Ptr<SubgraphBaseVariable<MaglevSubGraphBuilder, MaglevGraphBuilder>>>,
    ) {
        __construct_at_subgraph_base_label(self.__val.p(), __args, __args_2, __args_3);
        self.m().__engaged = true;
    }
}

impl<T: Copy, U: Copy> __optional_storage_base<pair<T, U>, OptionalDestructBaseTrue<pair<T, U>>> {
    #[inline]
    pub unsafe fn __assign_from(
        &self,
        __opt: Ptr<
            OptionalMoveAssignBaseFalse<pair<T, U>, OptionalMoveBaseTrue<pair<T, U>, __optional_copy_base<pair<T, U>>>>,
        >,
    ) {
        if self.__engaged == __opt.has_value_2() {
            if self.__engaged {
                self.__val.assign_move(__opt.__get_move());
            }
        } else if self.__engaged {
            self.reset();
        } else {
            self.__construct::<pair<T, U>, _>(*__opt.__get_move());
        }
    }
}

impl __optional_storage_base<string, __optional_destruct_base<string>> {
    #[inline]
    pub unsafe fn __assign_from_string_optional_move_assign_base_2(
        &self,
        __opt: Ptr<OptionalMoveAssignBaseStringBasicString>,
    ) {
        if self.__engaged == Self::has_value(&*__opt) {
            if self.__engaged {
                self.__val.assign_move(Self::__get_move(&*__opt));
            }
        } else if self.__engaged {
            self.reset_2();
        } else {
            self.__construct::<string, _>(Self::__get_move(&*__opt));
        }
    }
}

impl rt::Destroy for __optional_storage_base<string, __optional_destruct_base<string>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base<string, __optional_destruct_base<string>>) {
        __optional_storage_base::<string, __optional_destruct_base<string>>::destroy::<()>(&*this)
    }
}

impl<_Tp: Copy> HasValue for __optional_storage_base<_Tp, __optional_destruct_base<_Tp>> {
    #[inline(always)]
    unsafe fn has_value(&self) -> bool {
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::has_value(self)
    }
}

impl<_Tp: Copy> HasValue for __optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>> {
    #[inline(always)]
    unsafe fn has_value(&self) -> bool {
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::has_value_2(self)
    }
}

impl<_Tp: Copy> Get_2<_Tp> for __optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>> {
    #[inline(always)]
    unsafe fn __get(&self) -> Ptr<_Tp> {
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_mut(self)
    }
}

impl<_Tp: Copy> Get_2<_Tp> for __optional_storage_base<_Tp, __optional_destruct_base<_Tp>> {
    #[inline(always)]
    unsafe fn __get(&self) -> Ptr<_Tp> {
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get_mut(self)
    }
}

impl<_Tp: Copy> Get<_Tp> for __optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>> {
    #[inline(always)]
    unsafe fn __get(&self) -> Ptr<_Tp> { __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get(self) }
}

impl<_Tp: Copy> Get<_Tp> for __optional_storage_base<_Tp, __optional_destruct_base<_Tp>> {
    #[inline(always)]
    unsafe fn __get(&self) -> Ptr<_Tp> { __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get(self) }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> ConstructWithArgs<Ptr<T>, U, Ptr<V>, W>
    for __optional_storage_base<X, __optional_destruct_base<X>>
where
    X: NewWithObject<Ptr<T>, U>,
{
    #[inline(always)]
    unsafe fn __construct(&self, __args: Ptr<T>, __args_2: U) {
        __optional_storage_base::<X, __optional_destruct_base<X>>::__construct_6::<Ptr<T>, U>(self, __args, __args_2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(OptionalStorageBaseTrivial as ConstructWithArgs<initializer_list<Trivial>, Ptr<Zone>, Ptr<initializer_list<Trivial>>, Ptr<Zone>>: __construct(&self, __args: initializer_list<Trivial>, __args_2: Ptr<Zone>) = Self::__construct_6::<initializer_list<Trivial>, Ptr<Zone>>);

impl<const N: usize, T: Copy, _Args1: Copy, _Tp: Copy>
    ConstructWithArgsInPlaceIndexT<in_place_index_t<N>, T, Ptr<in_place_index_t<N>>, _Args1>
    for __optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>>
where
    _Tp: NewWithInPlaceIndexTAndArgsI8<N, T, _Args1>,
{
    #[inline(always)]
    unsafe fn __construct(&self, __args: in_place_index_t<N>, __args_2: T) {
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__construct_move_2::<_Args1, N, T>(
            self, __args, __args_2,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    ConstructWithArgsIsolate<
        Isolate,
        Ptr<MicrotaskQueue>,
        MicrotasksScopeType,
        Ptr<Ptr<Isolate>>,
        Ptr<T>,
        MicrotasksScopeType,
    > for __optional_storage_base<MicrotasksScope, __optional_destruct_base<MicrotasksScope>>
{
    #[inline(always)]
    unsafe fn __construct(&self, __args: Ptr<Isolate>, __args_2: Ptr<MicrotaskQueue>, __args_3: MicrotasksScopeType) {
        __optional_storage_base::<MicrotasksScope, __optional_destruct_base<MicrotasksScope>>::__construct_ref_2::<
            Isolate,
            MicrotaskQueue,
            MicrotasksScopeType,
            v8_microtask_queue::MicrotaskQueue,
        >(self, __args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> ConstructWithArgsIsolate<Heap, Ptr<T>, InGCTag, Ptr<Ptr<Heap>>, Ptr<U>, Ptr<InGCTag>>
    for __optional_storage_base<MainAllocator, __optional_destruct_base<MainAllocator>>
{
    #[inline(always)]
    unsafe fn __construct(&self, __args: Ptr<Heap>, __args_2: Ptr<T>, __args_3: InGCTag) {
        __optional_storage_base::<MainAllocator, __optional_destruct_base<MainAllocator>>::__construct_ref_2::<
            Heap,
            T,
            InGCTag,
            SpaceWithLinearArea,
        >(self, __args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__optional_storage_base<BitVector, OptionalDestructBaseTrue<BitVector>> as ConstructWithArgsInPlaceIndexT<i32, Ptr<Zone>, i32, Ptr<Ptr<Zone>>>: __construct(&self, __args: i32, __args_2: Ptr<Zone>) = Self::__construct_move::<i32, Ptr<Zone>>);
#[cfg(feature = "mksnapshot")]
rt::forward!(__optional_storage_base<CodeCommentsIterator, OptionalDestructBaseTrue<CodeCommentsIterator>> as ConstructWithArgsInPlaceIndexT<usize, u32, usize, u32>: __construct(&self, __args: usize, __args_2: u32) = Self::__construct_move::<usize, u32>);
#[cfg(feature = "v8")]
rt::forward!(__optional_storage_base<EmbedderStackStateScope, __optional_destruct_base<EmbedderStackStateScope>> as ConstructWithArgsIsolate<Heap, EmbedderStackStateOrigin, EmbedderStackState, Ptr<Heap>, EmbedderStackStateOrigin, Ptr<EmbedderStackState>>: __construct(&self, __args: Ptr<Heap>, __args_2: EmbedderStackStateOrigin, __args_3: EmbedderStackState) = Self::__construct_ref::<Heap, EmbedderStackStateOrigin, EmbedderStackState>);
#[cfg(feature = "v8")]
rt::forward!(__optional_storage_base<BytecodeGeneratorContextScope, __optional_destruct_base<BytecodeGeneratorContextScope>> as ConstructWithArgsIsolate<BytecodeGenerator, Ptr<Scope>, bytecode_register::Register, Ptr<Ptr<BytecodeGenerator>>, Ptr<Ptr<Scope>>, Ptr<bytecode_register::Register>>: __construct(&self, __args: Ptr<BytecodeGenerator>, __args_2: Ptr<Scope>, __args_3: bytecode_register::Register) = Self::__construct_ref::<BytecodeGenerator, Ptr<Scope>, bytecode_register::Register>);

#[cfg(feature = "v8")]
impl<T: Copy>
    ConstructWithArgsIsolate<
        LocalHeap,
        Ptr<T>,
        StrongAlias<IsNewGenerationTag, bool>,
        Ptr<Ptr<LocalHeap>>,
        Ptr<T>,
        Ptr<StrongAlias<IsNewGenerationTag, bool>>,
    > for __optional_storage_base<MainAllocator, __optional_destruct_base<MainAllocator>>
{
    #[inline(always)]
    unsafe fn __construct(
        &self,
        __args: Ptr<LocalHeap>,
        __args_2: Ptr<T>,
        __args_3: StrongAlias<IsNewGenerationTag, bool>,
    ) {
        __optional_storage_base::<MainAllocator, __optional_destruct_base<MainAllocator>>::__construct_local_heap::<T>(
            self, __args, __args_2, __args_3,
        )
    }
}

#[cfg(feature = "v8")]
rt::forward!(__optional_storage_base<MainAllocator, __optional_destruct_base<MainAllocator>> as ConstructWithArgsLocalHeap<LocalHeap, OldSpace, StrongAlias<IsNewGenerationTag, bool>, LinearAllocationArea, Ptr<Ptr<LocalHeap>>, Ptr<OldSpace>, Ptr<StrongAlias<IsNewGenerationTag, bool>>, Ptr<Ptr<LinearAllocationArea>>>: __construct(&self, __args: Ptr<LocalHeap>, __args_2: Ptr<OldSpace>, __args_3: StrongAlias<IsNewGenerationTag, bool>, __args_4: Ptr<LinearAllocationArea>) = Self::__construct_linear_allocation_area);
#[cfg(feature = "v8")]
rt::forward!(__optional_storage_base<MainAllocator, __optional_destruct_base<MainAllocator>> as ConstructWithArgsLocalHeap<LocalHeap, SpaceWithLinearArea, StrongAlias<IsNewGenerationTag, bool>, LinearAllocationArea, Ptr<Ptr<LocalHeap>>, Ptr<SpaceWithLinearArea>, Ptr<StrongAlias<IsNewGenerationTag, bool>>, Ptr<Ptr<LinearAllocationArea>>>: __construct(&self, __args: Ptr<LocalHeap>, __args_2: Ptr<SpaceWithLinearArea>, __args_3: StrongAlias<IsNewGenerationTag, bool>, __args_4: Ptr<LinearAllocationArea>) = Self::__construct_ptr::<LocalHeap, SpaceWithLinearArea, StrongAlias<IsNewGenerationTag, bool>, LinearAllocationArea>);
#[cfg(feature = "v8")]
rt::forward!(__optional_storage_base<PipelineState, __optional_destruct_base<PipelineState>> as ConstructWithArgsLocalHeap<isolate::Isolate, OptimizedCompilationInfo, Ptr<ZoneStats>, TurbofanPipelineStatistics, Ptr<isolate::Isolate>, Ptr<OptimizedCompilationInfo>, Ptr<ZoneStats>, Ptr<TurbofanPipelineStatistics>>: __construct(&self, __args: Ptr<isolate::Isolate>, __args_2: Ptr<OptimizedCompilationInfo>, __args_3: Ptr<ZoneStats>, __args_4: Ptr<TurbofanPipelineStatistics>) = Self::__construct_ptr::<isolate::Isolate, OptimizedCompilationInfo, Ptr<ZoneStats>, TurbofanPipelineStatistics>);
#[cfg(feature = "v8")]
rt::forward!(__optional_storage_base<counters_scopes::OptionalTimedHistogramScope, __optional_destruct_base<counters_scopes::OptionalTimedHistogramScope>> as ConstructWithArgsIsolate<TimedHistogram, Ptr<isolate::Isolate>, OptionalTimedHistogramScopeMode, Ptr<TimedHistogram>, Ptr<Ptr<isolate::Isolate>>, OptionalTimedHistogramScopeMode>: __construct(&self, __args: Ptr<TimedHistogram>, __args_2: Ptr<isolate::Isolate>, __args_3: OptionalTimedHistogramScopeMode) = Self::__construct_optional_timed_histogram_scope);
#[cfg(feature = "v8")]
rt::forward!(OptionalStorageBaseU8ZoneVector as ConstructWithArgsIsolate<u8, Ptr<u8>, Ptr<Zone>, Ptr<Ptr<u8>>, Ptr<u8>, Ptr<Ptr<Zone>>>: __construct(&self, __args: Ptr<u8>, __args_2: Ptr<u8>, __args_3: Ptr<Zone>) = Self::__construct_u8);
#[cfg(feature = "unittests")]
rt::forward!(OptionalStorageBaseCopyAssignable as ConstructWithArgs<initializer_list<CopyAssignable>, Ptr<Zone>, Ptr<initializer_list<CopyAssignable>>, Ptr<Zone>>: __construct(&self, __args: initializer_list<CopyAssignable>, __args_2: Ptr<Zone>) = Self::__construct_copy_assignable);
#[cfg(feature = "unittests")]
rt::forward!(OptionalStorageBaseMoveAssignable as ConstructWithArgs<initializer_list<MoveAssignable>, Ptr<Zone>, Ptr<initializer_list<MoveAssignable>>, Ptr<Zone>>: __construct(&self, __args: initializer_list<MoveAssignable>, __args_2: Ptr<Zone>) = Self::__construct_move_assignable);
#[cfg(feature = "unittests")]
rt::forward!(OptionalStorageBaseNotAssignable as ConstructWithArgs<initializer_list<NotAssignable>, Ptr<Zone>, Ptr<initializer_list<NotAssignable>>, Ptr<Zone>>: __construct(&self, __args: initializer_list<NotAssignable>, __args_2: Ptr<Zone>) = Self::__construct_not_assignable);

#[cfg(feature = "v8")]
impl<T: Copy>
    ConstructWithArgsIsolate<
        MaglevSubGraphBuilder,
        i32,
        initializer_list<Ptr<SubgraphBaseVariable<MaglevSubGraphBuilder, MaglevGraphBuilder>>>,
        Ptr<MaglevSubGraphBuilder>,
        T,
        initializer_list<Ptr<SubgraphBaseVariable<MaglevSubGraphBuilder, MaglevGraphBuilder>>>,
    > for OptionalStorageBaseSubgraphBaseLabel
{
    #[inline(always)]
    unsafe fn __construct(
        &self,
        __args: Ptr<MaglevSubGraphBuilder>,
        __args_2: i32,
        __args_3: initializer_list<Ptr<SubgraphBaseVariable<MaglevSubGraphBuilder, MaglevGraphBuilder>>>,
    ) {
        OptionalStorageBaseSubgraphBaseLabel::__construct_maglev_sub_graph_builder(self, __args, __args_2, __args_3)
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(__optional_storage_base<Ptr<Callable>, OptionalDestructBaseTrue<Ptr<Callable>>> as ConstructFrom<Ptr<Callable>, optional_2<Ptr<Callable>>>: __construct_from(&self, __opt: Ptr<optional_2<Ptr<Callable>>>) = Self::__construct_from_callable);
#[cfg(feature = "v8")]
rt::forward!(__optional_storage_base<i32, OptionalDestructBaseTrue<i32>> as ConstructFrom<UCollationResult, optional_2<i32>>: __construct_from(&self, __opt: Ptr<optional_2<i32>>) = Self::__construct_from::<UCollationResult>);
#[cfg(feature = "v8")]
rt::forward!(__optional_storage_base<usize, OptionalDestructBaseTrue<usize>> as ConstructFrom<u32, optional_2<u32>>: __construct_from(&self, __opt: Ptr<optional_2<u32>>) = Self::__construct_from::<u32>);

#[cfg(feature = "unittests")]
impl<T: Copy>
    AssignFrom<
        DictionaryEntry<T>,
        OptionalMoveAssignBaseFalse<
            DictionaryEntry<T>,
            __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
        >,
    > for __optional_storage_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>
where
    DictionaryEntry<T>: algorithm::AssignMove + memory::Destroy_2,
    T: NewWithZone<Ptr<T>, false, (), (), (), false>,
{
    #[inline(always)]
    unsafe fn __assign_from(
        &self,
        __opt: Ptr<
            OptionalMoveAssignBaseFalse<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >,
        >,
    ) {
        __optional_storage_base::<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>::__assign_from(
            self, __opt,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(__optional_storage_base<ASTNode, __optional_destruct_base<ASTNode>> as AssignFrom<ASTNode, OptionalMoveAssignBaseASTNode>: __assign_from(&self, __opt: Ptr<OptionalMoveAssignBaseASTNode>) = Self::__assign_from);
#[cfg(feature = "torque_base")]
rt::forward!(__optional_storage_base<string, __optional_destruct_base<string>> as AssignFrom<string, OptionalMoveAssignBaseStringBasicString>: __assign_from(&self, __opt: Ptr<OptionalMoveAssignBaseStringBasicString>) = Self::__assign_from_string_optional_move_assign_base);
#[cfg(feature = "torque_base")]
rt::forward!(__optional_storage_base<TypeVector, __optional_destruct_base<TypeVector>> as AssignFrom<TypeVector, OptionalMoveAssignBaseTypeVector>: __assign_from(&self, __opt: Ptr<OptionalMoveAssignBaseTypeVector>) = Self::__assign_from);
#[cfg(feature = "v8")]
rt::forward!(__optional_storage_base<MemoryChunkAllocationResult, __optional_destruct_base<MemoryChunkAllocationResult>> as AssignFromMemoryChunkAllocationResult<MemoryChunkAllocationResult, OptionalMoveAssignBaseMemoryChunkAllocationResult>: __assign_from(&self, __opt: Ptr<OptionalMoveAssignBaseMemoryChunkAllocationResult>) = Self::__assign_from);
#[cfg(feature = "v8")]
rt::forward!(OptionalStorageBasePendingSplice_2 as AssignFrom<PendingSplice<MaglevGraphOptimizer>, OptionalMoveAssignBaseFalse<PendingSplice<MaglevGraphOptimizer>, OptionalMoveBasePendingSplice_2>>: __assign_from(&self, __opt: Ptr<OptionalMoveAssignBaseFalse<PendingSplice<MaglevGraphOptimizer>, OptionalMoveBasePendingSplice_2>>) = Self::__assign_from);
#[cfg(feature = "torque_base")]
rt::forward!(__optional_storage_base<BitField, __optional_destruct_base<BitField>> as AssignFromMemoryChunkAllocationResult<BitField, OptionalMoveAssignBaseBitField>: __assign_from(&self, __opt: Ptr<OptionalMoveAssignBaseBitField>) = Self::__assign_from);
#[cfg(feature = "torque_base")]
rt::forward!(OptionalStorageBaseStringStack as AssignFrom<Stack<string>, OptionalMoveAssignBaseFalse<Stack<string>, OptionalMoveBaseStringStack>>: __assign_from(&self, __opt: Ptr<OptionalMoveAssignBaseFalse<Stack<string>, OptionalMoveBaseStringStack>>) = Self::__assign_from);
#[cfg(feature = "torque_base")]
rt::forward!(__optional_storage_base<VisitResult, __optional_destruct_base<VisitResult>> as AssignFromMemoryChunkAllocationResult<VisitResult, OptionalMoveAssignBaseVisitResult>: __assign_from(&self, __opt: Ptr<OptionalMoveAssignBaseVisitResult>) = Self::__assign_from);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base<_Tp> {
    pub base: __optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>>,
}

rt::derives!([_Tp: Copy] __optional_copy_base<_Tp>, base: __optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>>);

impl<_Tp: Copy> __optional_copy_base<_Tp> {
    #[inline]
    pub unsafe fn with_in_place_t_and_<T: Copy>(p1: in_place_t, p2: _Tp) -> Self {
        Self { base: __optional_storage_base::with_in_place_t_and_::<_, T>(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base::new() } }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::assign_move(self, other.cast());
        self.p()
    }

    #[inline]
    pub unsafe fn construct(&self) { __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::construct(self); }

    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::assign(self, other.cast());
        self.p()
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__2(p1: in_place_t, p2: Ptr<_Tp>) -> Self {
        Self { base: __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::with_in_place_t_and__2(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__4<T: Copy>(p1: in_place_t, p2: T) -> Self
    where
        _Tp: NewWithNullMaybeType<T>,
    {
        Self {
            base: __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::with_in_place_t_and__4::<T>(p1, p2),
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__3<T: Copy, U: Copy>(p1: in_place_t, p2: T) -> Self
    where
        _Tp: small_vector::New<T, U>,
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

impl<T: Copy> __optional_copy_base<Ptr<T>> {
    #[inline]
    pub unsafe fn new_2() -> Self {
        Self { base: __optional_storage_base::<Ptr<T>, OptionalDestructBaseTrue<Ptr<T>>>::new_2() }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__ptr<U: Copy>(p1: in_place_t, p2: Ptr<U>) -> Self {
        Self { base: __optional_storage_base::with_in_place_t_and__ptr(p1, p2) }
    }
}

impl __optional_copy_base<usize> {
    #[inline]
    pub unsafe fn new_2() -> Self {
        Self { base: __optional_storage_base::<usize, OptionalDestructBaseTrue<usize>>::new_2() }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__5(p1: in_place_t, p2: i32) -> Self {
        Self { base: __optional_storage_base::<usize, OptionalDestructBaseTrue<usize>>::with_in_place_t_and__5(p1, p2) }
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
    pub unsafe fn with_in_place_t_and__i8<const N: usize>(p1: in_place_t, p2: Ptr<[i8; N]>) -> Self {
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
pub type OptionalCopyBaseI8Variant = __optional_copy_base<variant_3<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseElementOfImplCorpusTypeVariantI32 =
    __optional_copy_base<variant_3<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseElementOfImplCorpusTypeVariantU32 =
    __optional_copy_base<variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseFlag = __optional_copy_base<variant_3<__traits_2<Flag, Flag>, UnionFlag>>;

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
pub type OptionalCopyBaseFnFunctionRef =
    __optional_copy_base<FunctionRef<unsafe fn(usize, *mut ValueNode, *mut ValueNode) -> ReduceResult>>;

impl __optional_copy_base<MemoryRegion> {
    #[inline]
    pub unsafe fn construct_with_in_place_t(&self, p1: in_place_t, p2: Ptr<MemoryRegion>) {
        __optional_storage_base::<MemoryRegion, OptionalDestructBaseTrue<MemoryRegion>>::construct_with_in_place_t::<
            MemoryRegion,
        >(self, p1, p2);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __optional_copy_base<MaybeDirectHandle<T>> {
    #[inline]
    pub unsafe fn with_in_place_t_and_handle<U: Copy>(p1: in_place_t, p2: Handle_2<U>) -> Self {
        Self { base: __optional_storage_base::with_in_place_t_and_handle(p1, p2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy> __optional_copy_base<TNode<T>> {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn with_in_place_t_and_checked_node<U: Copy>(
        p1: in_place_t,
        p2: Ptr<CodeAssemblerCheckedNode<U, true>>,
    ) -> Self {
        Self { base: __optional_storage_base::with_in_place_t_and_checked_node(p1, p2) }
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn with_in_place_t_and__5(p1: in_place_t, p2: TNode<ReadOnly<Undefined>>) -> Self {
        Self {
            base: __optional_storage_base::<TNode<T>, OptionalDestructBaseTrue<TNode<T>>>::with_in_place_t_and__5(
                p1, p2,
            ),
        }
    }
}

#[cfg(feature = "v8")]
impl __optional_copy_base<Type> {
    #[inline]
    pub unsafe fn with_in_place_t_and__move<const N: usize>(p1: in_place_t, p2: Ptr<WordType<N>>) -> Self {
        Self { base: __optional_storage_base::with_in_place_t_and__move(p1, p2) }
    }
}

impl<_Tp: Copy> New_4 for __optional_copy_base<_Tp> {
    #[inline(always)]
    unsafe fn new() -> Self { __optional_copy_base::<_Tp>::new() }
}

pub trait ConstructCord<T, U>: Sized {
    unsafe fn construct(&self, p1: in_place_t, p2: Ptr<T>);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalCopyBaseFalse<_Tp, T> {
    pub base: __optional_storage_base<_Tp, T>,
    pub _of: PhantomData<_Tp>,
}

rt::derives!([_Tp: Copy, T: Copy] OptionalCopyBaseFalse<_Tp, T>, base: __optional_storage_base<_Tp, T>);

impl<_Tp: Copy, T: Copy> OptionalCopyBaseFalse<_Tp, T> {
    #[inline]
    pub unsafe fn construct_with_in_place_t<U: Copy, V: Copy>(&self, p1: in_place_t, p2: Ptr<U>)
    where
        __optional_storage_base<_Tp, T>: ConstructCord<U, V>,
    {
        <__optional_storage_base<_Tp, T> as ConstructCord<U, V>>::construct(self, p1, p2);
    }

    #[inline]
    pub unsafe fn new() -> Self
    where
        T: New_3,
    {
        Self { base: __optional_storage_base::<_Tp, T>::new(), _of: PhantomData }
    }
}

impl<_Tp: Copy> OptionalCopyBaseFalse<_Tp, __optional_destruct_base<_Tp>> {
    #[inline]
    pub unsafe fn destroy<T: Copy>(&self)
    where
        __optional_destruct_base<_Tp>: Destroy<T>,
    {
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::destroy::<T>(self);
    }

    #[inline]
    pub unsafe fn with_in_place_t<T: Copy, U: Copy>(p1: in_place_t, p2: T) -> Self
    where
        _Tp: NewWithZone<T, false, (), (), (), false>,
    {
        Self { base: __optional_storage_base::with_in_place_t_and_::<_, U>(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn destroy_3(&self) { __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::destroy_3(self); }

    #[inline]
    pub unsafe fn construct(&self) { __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::construct(self); }

    #[inline]
    pub unsafe fn construct_copy(&self, __opt: Ptr<Self>)
    where
        Ptr<_Tp>: ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<_Tp>, 0, 0, false>,
    {
        let made = __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::new();
        rt::copy_bytes(
            self.p().cast::<u8>(),
            made.p().cast::<u8>(),
            core::mem::offset_of!(__optional_storage_base<_Tp, __optional_destruct_base<_Tp>>, base.__engaged)
                + size_of::<bool>(),
        );
        self.__construct_from_optional_copy_base_2(__opt);
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn construct_copy_optional_copy_base(&self, __opt: Ptr<Self>)
    where
        Ptr<_Tp>: ConstructAtJsonObject<Ptr<_Tp>, Ptr<_Tp>>,
    {
        let made = __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::new();
        rt::copy_bytes(
            self.p().cast::<u8>(),
            made.p().cast::<u8>(),
            core::mem::offset_of!(__optional_storage_base<_Tp, __optional_destruct_base<_Tp>>, base.__engaged)
                + size_of::<bool>(),
        );

        self.__construct_from_optional_copy_base(__opt);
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
impl<T: Copy> OptionalCopyBaseFalse<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>> {
    #[inline]
    pub unsafe fn with_in_place_t_in_place_t_dictionary_entry(p1: in_place_t, p2: Ptr<DictionaryEntry<T>>) -> Self
    where
        T: NewWithZone<Ptr<T>, false, (), (), (), false>,
    {
        Self { base: __optional_storage_base::<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>::with_in_place_t_and_dictionary_entry(p1, p2), _of: PhantomData }
    }
}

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

pub type OptionalCopyBaseFnFunction_2 = OptionalCopyBaseFalse<
    function<*mut vector<SetI32AllocatorI32, allocator<SetI32AllocatorI32>>>,
    OptionalDestructBaseFnFunction_2,
>;

pub type OptionalCopyBaseFnFunction_3 =
    OptionalCopyBaseFalse<function<*mut vector<string, allocator<string>>>, OptionalDestructBaseFnFunction_3>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseFnFunction_4 =
    OptionalCopyBaseFalse<function<*mut VectorValueVector>, __optional_destruct_base<function<*mut VectorValueVector>>>;

pub type OptionalCopyBaseFnFunction_5 =
    OptionalCopyBaseFalse<function<*mut VectorI32Vector>, __optional_destruct_base<function<*mut VectorI32Vector>>>;

pub type OptionalCopyBaseFnFunction_6 =
    OptionalCopyBaseFalse<function<*mut VectorU8Vector>, __optional_destruct_base<function<*mut VectorU8Vector>>>;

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
    pub unsafe fn with_in_place_t_in_place_t(p1: in_place_t, p2: Ptr<string>) -> Self {
        Self {
            base: __optional_storage_base::<string, __optional_destruct_base<string>>::with_in_place_t_and__2(p1, p2),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_in_place_t_i8<const N: usize>(p1: in_place_t, p2: Ptr<[i8; N]>) -> Self {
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

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    OptionalCopyBaseFalse<tuple_4<T, U, V, W>, __optional_destruct_base<tuple_4<T, U, V, W>>>
{
    #[inline]
    pub unsafe fn with_in_place_t_in_place_t_tuple(p1: in_place_t, p2: Ptr<tuple_4<T, U, V, W>>) -> Self
    where
        TupleImplUsize_2<T, U, V, W>: NewMoveUsize,
    {
        Self { base: __optional_storage_base::<tuple_4<T, U, V, W>, __optional_destruct_base<tuple_4<T, U, V, W>>>::with_in_place_t_and__tuple(p1, p2), _of: PhantomData }
    }
}

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseCopyableAnyTuple = OptionalCopyBaseFalse<
    tuple::tuple<CopyableAny, CopyableAny, CopyableAny>,
    __optional_destruct_base<tuple::tuple<CopyableAny, CopyableAny, CopyableAny>>,
>;

impl<T: Copy, U: Copy, V: Copy>
    OptionalCopyBaseFalse<tuple::tuple<T, U, V>, __optional_destruct_base<tuple::tuple<T, U, V>>>
{
    #[inline]
    pub unsafe fn with_in_place_t_in_place_t(p1: in_place_t, p2: Ptr<tuple::tuple<T, U, V>>) -> Self
    where
        __tuple_impl_3<T, U, V>: NewCopyUsize,
    {
        Self { base: __optional_storage_base::<tuple::tuple<T, U, V>, __optional_destruct_base<tuple::tuple<T, U, V>>>::with_in_place_t_and__2(p1, p2), _of: PhantomData }
    }
}

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseElementOfImplCorpusTypeTuple = OptionalCopyBaseFalse<
    tuple::tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
    __optional_destruct_base<tuple::tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseElementOfImplCorpusTypeTupleCopyableAny = OptionalCopyBaseFalse<
    tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>,
    OptionalDestructBaseElementOfImplCorpusTypeTupleFalse,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseASTNode = OptionalCopyBaseFalse<
    tuple::tuple<ASTNode, CopyableAny, CopyableAny>,
    __optional_destruct_base<tuple::tuple<ASTNode, CopyableAny, CopyableAny>>,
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
    pub unsafe fn destroy_2(&self) {
        __optional_storage_base::<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>::destroy_2(self);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with_in_place_t_in_place_t(p1: in_place_t, p2: Ptr<vector<T, allocator<T>>>) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    {
        Self { base: __optional_storage_base::<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>::with_in_place_t_and__2(p1, p2), _of: PhantomData }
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
    vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>,
    __optional_destruct_base<vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseNativeModule =
    OptionalCopyBaseFalse<weak_ptr<NativeModule>, __optional_destruct_base<weak_ptr<NativeModule>>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseValueNode =
    OptionalCopyBaseFalse<SmallVector<Ptr<ValueNode>, 8>, __optional_destruct_base<SmallVector<Ptr<ValueNode>, 8>>>;

#[cfg(feature = "shell")]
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
        &self,
        p1: in_place_t,
        p2: Ptr<AccountingAllocator>,
        p3: Ptr<[i8; N]>,
    ) {
        __optional_storage_base::<Zone, __optional_destruct_base<Zone>>::construct_with_in_place_t_accounting_allocator::<
            N,
        >(self, p1, p2, p3);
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
    OptionalCopyBaseFalse<Stack<Ptr<types::Type>>, __optional_destruct_base<Stack<Ptr<types::Type>>>>;

#[cfg(feature = "torque_base")]
impl<T: Copy> OptionalCopyBaseFalse<Stack<T>, __optional_destruct_base<Stack<T>>> {
    #[inline]
    pub unsafe fn with_in_place_t_in_place_t_stack(p1: in_place_t, p2: Ptr<Stack<T>>) -> Self {
        Self { base: __optional_storage_base::with_in_place_t_and_stack(p1, p2), _of: PhantomData }
    }
}

#[cfg(feature = "torque_base")]
pub type OptionalCopyBaseStringStack = OptionalCopyBaseFalse<Stack<string>, __optional_destruct_base<Stack<string>>>;

#[cfg(feature = "torque_base")]
pub type OptionalCopyBaseDefinitionLocation =
    OptionalCopyBaseFalse<Stack<DefinitionLocation>, __optional_destruct_base<Stack<DefinitionLocation>>>;

impl rt::Destroy for OptionalCopyBaseFalse<string, __optional_destruct_base<string>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyBaseFalse<string, __optional_destruct_base<string>>) {
        OptionalCopyBaseFalse::<string, __optional_destruct_base<string>>::destroy::<()>(&*this)
    }
}

impl<_Tp: Copy, T: Copy> New_4 for OptionalCopyBaseFalse<_Tp, T>
where
    T: New_3,
{
    #[inline(always)]
    unsafe fn new() -> Self { OptionalCopyBaseFalse::<_Tp, T>::new() }
}

pub trait New_4: Sized {
    unsafe fn new() -> Self;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalMoveBaseTrue<_Tp, T> {
    pub base: T,
    pub _of: PhantomData<_Tp>,
}

rt::derives!([_Tp: Copy, T: Copy] OptionalMoveBaseTrue<_Tp, T>, base: T);

impl<_Tp: Copy> OptionalMoveBaseTrue<_Tp, __optional_copy_base<_Tp>> {
    #[inline]
    pub unsafe fn with_in_place_t_and_<T: Copy>(p1: in_place_t, p2: _Tp) -> Self {
        Self { base: __optional_copy_base::with_in_place_t_and_::<T>(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        __optional_copy_base::<_Tp>::assign_move(self, other.cast());
        self.p()
    }

    #[inline]
    pub unsafe fn construct(&self) { __optional_copy_base::<_Tp>::construct(self); }

    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        __optional_copy_base::<_Tp>::assign(self, other.cast());
        self.p()
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__2(p1: in_place_t, p2: Ptr<_Tp>) -> Self {
        Self { base: __optional_copy_base::with_in_place_t_and__2(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__4<T: Copy>(p1: in_place_t, p2: T) -> Self
    where
        _Tp: NewWithNullMaybeType<T>,
    {
        Self { base: __optional_copy_base::<_Tp>::with_in_place_t_and__4::<T>(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__3<T: Copy, U: Copy>(p1: in_place_t, p2: T) -> Self
    where
        _Tp: small_vector::New<T, U>,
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
        T: New_4,
    {
        Self { base: <T as New_4>::new(), _of: PhantomData }
    }
}

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseIRObject = OptionalMoveBaseTrue<Span<IRObject>, __optional_copy_base<Span<IRObject>>>;

impl OptionalMoveBaseTrue<i8, __optional_copy_base<i8>> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: __optional_copy_base::<i8>::new_2(), _of: PhantomData } }
}

impl<T: Copy> OptionalMoveBaseTrue<Ptr<T>, __optional_copy_base<Ptr<T>>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__ptr<U: Copy>(p1: in_place_t, p2: Ptr<U>) -> Self {
        Self { base: __optional_copy_base::with_in_place_t_and__ptr(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: __optional_copy_base::<Ptr<T>>::new_2(), _of: PhantomData } }
}

impl OptionalMoveBaseTrue<usize, __optional_copy_base<usize>> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: __optional_copy_base::<usize>::new_2(), _of: PhantomData } }

    #[inline]
    pub unsafe fn with_in_place_t_and__5(p1: in_place_t, p2: i32) -> Self {
        Self { base: __optional_copy_base::<usize>::with_in_place_t_and__5(p1, p2), _of: PhantomData }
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

pub type OptionalMoveBaseUnitValue = OptionalMoveBaseTrue<optional_2<u32>, __optional_copy_base<optional_2<u32>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseUnit = OptionalMoveBaseTrue<optional_3<Unit>, __optional_copy_base<optional_3<Unit>>>;

pub type OptionalMoveBaseUsizeOptional =
    OptionalMoveBaseTrue<optional_2<usize>, __optional_copy_base<optional_2<usize>>>;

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
    OptionalMoveBaseTrue<pair<Ptr<Node>, u32>, __optional_copy_base<pair<Ptr<Node>, u32>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseNodeUsize =
    OptionalMoveBaseTrue<pair<Ptr<Node>, usize>, __optional_copy_base<pair<Ptr<Node>, usize>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseUseInterval =
    OptionalMoveBaseTrue<pair<UseInterval, UseInterval>, __optional_copy_base<pair<UseInterval, UseInterval>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseValueNodePair = OptionalMoveBaseTrue<
    pair<Ptr<ValueNode>, Ptr<ValueNode>>,
    __optional_copy_base<pair<Ptr<ValueNode>, Ptr<ValueNode>>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseModuleTypeIndex =
    OptionalMoveBaseTrue<pair<ModuleTypeIndex, u32>, __optional_copy_base<pair<ModuleTypeIndex, u32>>>;

impl OptionalMoveBaseTrue<string_view, __optional_copy_base<string_view>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__i8<const N: usize>(p1: in_place_t, p2: Ptr<[i8; N]>) -> Self {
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
    tuple::tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
    __optional_copy_base<tuple::tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>,
>;

pub type OptionalMoveBaseI32TupleTuple =
    OptionalMoveBaseTrue<tuple::tuple<i32, i32, tuple_1_2>, __optional_copy_base<tuple::tuple<i32, i32, tuple_1_2>>>;

pub type OptionalMoveBaseI32TupleArray =
    OptionalMoveBaseTrue<TupleArray<array<i32, 4>>, __optional_copy_base<TupleArray<array<i32, 4>>>>;

pub type OptionalMoveBaseElementOfImplCorpusTypeTuple =
    OptionalMoveBaseTrue<TupleTuple<tuple_1_3>, __optional_copy_base<TupleTuple<tuple_1_3>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseMapV = OptionalMoveBaseTrue<TupleV<V<Map>>, __optional_copy_base<TupleV<V<Map>>>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseWord32Tuple = OptionalMoveBaseTrue<TupleV<V<Word32>>, __optional_copy_base<TupleV<V<Word32>>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseWord64 = OptionalMoveBaseTrue<TupleV<V<Word64>>, __optional_copy_base<TupleV<V<Word64>>>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseI8Variant =
    OptionalMoveBaseTrue<variant_3<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>, OptionalCopyBaseI8Variant>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType = OptionalMoveBaseTrue<
    variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
    __optional_copy_base<variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseElementOfImplCorpusTypeVariantI32 = OptionalMoveBaseTrue<
    variant_3<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
    OptionalCopyBaseElementOfImplCorpusTypeVariantI32,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseElementOfImplCorpusTypeVariantU32 = OptionalMoveBaseTrue<
    variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
    OptionalCopyBaseElementOfImplCorpusTypeVariantU32,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseElementOfImplCorpusTypeVariant = OptionalMoveBaseTrue<
    variant_2<8, CopyAssignmentElementOfImplCorpusType>,
    __optional_copy_base<variant_2<8, CopyAssignmentElementOfImplCorpusType>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseElementOfImplCorpusTypeVariantVariant = OptionalMoveBaseTrue<
    variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
    __optional_copy_base<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseFlag =
    OptionalMoveBaseTrue<variant_3<__traits_2<Flag, Flag>, UnionFlag>, OptionalCopyBaseFlag>;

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
pub type OptionalMoveBaseFnFunctionRef_2 = OptionalMoveBaseTrue<
    FunctionRef<unsafe fn(usize, *mut ValueNode, *mut ValueNode) -> ReduceResult>,
    OptionalCopyBaseFnFunctionRef,
>;

impl OptionalMoveBaseTrue<MemoryRegion, __optional_copy_base<MemoryRegion>> {
    #[inline]
    pub unsafe fn construct_with_in_place_t(&self, p1: in_place_t, p2: Ptr<MemoryRegion>) {
        __optional_copy_base::<MemoryRegion>::construct_with_in_place_t(self, p1, p2);
    }
}

#[cfg(feature = "v8")]
pub type OptionalMoveBaseUsizeVector = OptionalMoveBaseTrue<Vector<usize>, __optional_copy_base<Vector<usize>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseInternalizedStringDirectHandle =
    OptionalMoveBaseTrue<DirectHandle<InternalizedString>, __optional_copy_base<DirectHandle<InternalizedString>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseMapDirectHandle =
    OptionalMoveBaseTrue<DirectHandle<Map>, __optional_copy_base<DirectHandle<Map>>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseMapHandle = OptionalMoveBaseTrue<Handle_2<Map>, __optional_copy_base<Handle_2<Map>>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseObjectHandle = OptionalMoveBaseTrue<Handle<Object>, __optional_copy_base<Handle<Object>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseStringHandle = OptionalMoveBaseTrue<Handle_2<String>, __optional_copy_base<Handle_2<String>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseWriteBarrierPromise = OptionalMoveBaseTrue<
    WriteBarrierPromise,
    OptionalCopyBaseFalse<WriteBarrierPromise, OptionalDestructBaseTrue<WriteBarrierPromise>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseJSArrayMaybeDirectHandle =
    OptionalMoveBaseTrue<MaybeDirectHandle<JSArray>, __optional_copy_base<MaybeDirectHandle<JSArray>>>;

#[cfg(feature = "v8")]
impl<T: Copy> OptionalMoveBaseTrue<MaybeDirectHandle<T>, __optional_copy_base<MaybeDirectHandle<T>>> {
    #[inline]
    pub unsafe fn with_in_place_t_and_handle<U: Copy>(p1: in_place_t, p2: Handle_2<U>) -> Self {
        Self { base: __optional_copy_base::with_in_place_t_and_handle(p1, p2), _of: PhantomData }
    }
}

#[cfg(feature = "v8")]
pub type OptionalMoveBaseObjectMaybeDirectHandle =
    OptionalMoveBaseTrue<MaybeDirectHandle<Object>, __optional_copy_base<MaybeDirectHandle<Object>>>;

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
        p2: Ptr<CodeAssemblerCheckedNode<U, true>>,
    ) -> Self {
        Self { base: __optional_copy_base::with_in_place_t_and_checked_node(p1, p2), _of: PhantomData }
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn with_in_place_t_and__5(p1: in_place_t, p2: TNode<ReadOnly<Undefined>>) -> Self {
        Self { base: __optional_copy_base::<TNode<T>>::with_in_place_t_and__5(p1, p2), _of: PhantomData }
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
pub type OptionalMoveBaseInternalizedStringTagged =
    OptionalMoveBaseTrue<Tagged<InternalizedString>, __optional_copy_base<Tagged<InternalizedString>>>;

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
    pub unsafe fn with_in_place_t_and__move<const N: usize>(p1: in_place_t, p2: Ptr<WordType<N>>) -> Self {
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
pub type OptionalMoveBaseJSFunctionV = OptionalMoveBaseTrue<V<JSFunction>, __optional_copy_base<V<JSFunction>>>;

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
pub type OptionalMoveBaseValueNodeTuple = OptionalMoveBaseTrue<
    IgnoreListCursor<tuple_3<Ptr<ValueNode>>>,
    __optional_copy_base<IgnoreListCursor<tuple_3<Ptr<ValueNode>>>>,
>;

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
    OptionalMoveBaseTrue<Ptr<Binding<LocalLabel>>, __optional_copy_base<Ptr<Binding<LocalLabel>>>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseLocalValue =
    OptionalMoveBaseTrue<Ptr<Binding<LocalValue>>, __optional_copy_base<Ptr<Binding<LocalValue>>>>;

impl<_Tp: Copy, T: Copy> NewWithInPlaceT<_Tp, T> for OptionalMoveBaseTrue<_Tp, __optional_copy_base<_Tp>> {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, p2: _Tp) -> Self {
        OptionalMoveBaseTrue::<_Tp, __optional_copy_base<_Tp>>::with_in_place_t_and_::<T>(p1, p2)
    }
}

impl<_Tp: Copy, T: Copy> New_2 for OptionalMoveBaseTrue<_Tp, T>
where
    T: New_4,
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

rt::derives!([_Tp: Copy, T: Copy] __optional_move_base<_Tp, T>, base: OptionalCopyBaseFalse<_Tp, T>);

impl<_Tp: Copy, T: Copy> __optional_move_base<_Tp, T> {
    #[inline]
    pub unsafe fn construct_with_in_place_t<U: Copy, V: Copy>(&self, p1: in_place_t, p2: Ptr<U>)
    where
        __optional_storage_base<_Tp, T>: ConstructCord<U, V>,
    {
        OptionalCopyBaseFalse::<_Tp, T>::construct_with_in_place_t::<U, V>(self, p1, p2);
    }

    #[inline]
    pub unsafe fn new() -> Self
    where
        T: New_3,
    {
        Self { base: OptionalCopyBaseFalse::<_Tp, T>::new(), _of: PhantomData }
    }
}

impl<_Tp: Copy> __optional_move_base<_Tp, __optional_destruct_base<_Tp>> {
    #[inline]
    pub unsafe fn destroy<T: Copy>(&self)
    where
        __optional_destruct_base<_Tp>: Destroy<T>,
    {
        OptionalCopyBaseFalse::<_Tp, __optional_destruct_base<_Tp>>::destroy::<T>(self);
    }

    #[inline]
    pub unsafe fn with_in_place_t<T: Copy, U: Copy>(p1: in_place_t, p2: T) -> Self
    where
        _Tp: NewWithZone<T, false, (), (), (), false>,
    {
        Self {
            base: OptionalCopyBaseFalse::<_Tp, __optional_destruct_base<_Tp>>::with_in_place_t::<T, U>(p1, p2),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy_3(&self) { OptionalCopyBaseFalse::<_Tp, __optional_destruct_base<_Tp>>::destroy_3(self); }

    #[inline]
    pub unsafe fn construct(&self) { OptionalCopyBaseFalse::<_Tp, __optional_destruct_base<_Tp>>::construct(self); }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>)
    where
        Ptr<_Tp>: ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<_Tp>, 0, 0, false>,
    {
        OptionalCopyBaseFalse::<_Tp, __optional_destruct_base<_Tp>>::construct_copy(self, other.cast());
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn construct_copy_optional_move_base(&self, other: Ptr<Self>)
    where
        Ptr<_Tp>: ConstructAtJsonObject<Ptr<_Tp>, Ptr<_Tp>>,
    {
        OptionalCopyBaseFalse::<_Tp, __optional_destruct_base<_Tp>>::construct_copy_optional_copy_base(
            self,
            other.cast(),
        );
    }

    #[inline]
    pub unsafe fn construct_move(&self, __opt: Ptr<Self>)
    where
        Ptr<_Tp>: ConstructAtChunkSourceChunk<Ptr<_Tp>, _Tp, 0, 0, false>,
    {
        let made = OptionalCopyBaseFalse::<_Tp, __optional_destruct_base<_Tp>>::new();
        rt::copy_bytes(
            self.p().cast::<u8>(),
            made.p().cast::<u8>(),
            core::mem::offset_of!(OptionalCopyBaseFalse<_Tp, __optional_destruct_base<_Tp>>, base.base.__engaged)
                + size_of::<bool>(),
        );
        self.__construct_from_optional_move_base(__opt);
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn construct_move_optional_move_base_move(&self, __opt: Ptr<Self>)
    where
        Ptr<_Tp>: ConstructAtJsonObject<Ptr<_Tp>, _Tp>,
    {
        let made = OptionalCopyBaseFalse::<_Tp, __optional_destruct_base<_Tp>>::new();
        rt::copy_bytes(
            self.p().cast::<u8>(),
            made.p().cast::<u8>(),
            core::mem::offset_of!(OptionalCopyBaseFalse<_Tp, __optional_destruct_base<_Tp>>, base.base.__engaged)
                + size_of::<bool>(),
        );
        self.__construct_from(__opt);
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn construct_move_optional_move_base_move_2(&self, __opt: Ptr<Self>)
    where
        Ptr<_Tp>: ConstructAtJsonObject<Ptr<_Tp>, _Tp>,
    {
        let made = OptionalCopyBaseFalse::<_Tp, __optional_destruct_base<_Tp>>::new();
        rt::copy_bytes(
            self.p().cast::<u8>(),
            made.p().cast::<u8>(),
            core::mem::offset_of!(OptionalCopyBaseFalse<_Tp, __optional_destruct_base<_Tp>>, base.base.__engaged)
                + size_of::<bool>(),
        );
        self.__construct_from(__opt);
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
impl<T: Copy> __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>> {
    #[inline]
    pub unsafe fn with_in_place_t_in_place_t_dictionary_entry(p1: in_place_t, p2: Ptr<DictionaryEntry<T>>) -> Self
    where
        T: NewWithZone<Ptr<T>, false, (), (), (), false>,
    {
        Self { base: OptionalCopyBaseFalse::<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>::with_in_place_t_in_place_t_dictionary_entry(p1, p2), _of: PhantomData }
    }
}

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

pub type OptionalMoveBaseFnFunction_2 = __optional_move_base<
    function<*mut vector<SetI32AllocatorI32, allocator<SetI32AllocatorI32>>>,
    OptionalDestructBaseFnFunction_2,
>;

pub type OptionalMoveBaseFnFunction_3 =
    __optional_move_base<function<*mut vector<string, allocator<string>>>, OptionalDestructBaseFnFunction_3>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseFnFunction_4 =
    __optional_move_base<function<*mut VectorValueVector>, __optional_destruct_base<function<*mut VectorValueVector>>>;

pub type OptionalMoveBaseFnFunction_5 =
    __optional_move_base<function<*mut VectorI32Vector>, __optional_destruct_base<function<*mut VectorI32Vector>>>;

pub type OptionalMoveBaseFnFunction_6 =
    __optional_move_base<function<*mut VectorU8Vector>, __optional_destruct_base<function<*mut VectorU8Vector>>>;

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
    pub unsafe fn with_in_place_t_in_place_t(p1: in_place_t, p2: Ptr<string>) -> Self {
        Self {
            base: OptionalCopyBaseFalse::<string, __optional_destruct_base<string>>::with_in_place_t_in_place_t(p1, p2),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_in_place_t_i8<const N: usize>(p1: in_place_t, p2: Ptr<[i8; N]>) -> Self {
        Self { base: OptionalCopyBaseFalse::with_in_place_t_in_place_t_i8(p1, p2), _of: PhantomData }
    }
}

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseCopyableAnyTupleCopyableAny = __optional_move_base<
    tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
    OptionalDestructBaseCopyableAnyTuple,
>;

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    __optional_move_base<tuple_4<T, U, V, W>, __optional_destruct_base<tuple_4<T, U, V, W>>>
{
    #[inline]
    pub unsafe fn with_in_place_t_in_place_t_tuple(p1: in_place_t, p2: Ptr<tuple_4<T, U, V, W>>) -> Self
    where
        TupleImplUsize_2<T, U, V, W>: NewMoveUsize,
    {
        Self { base: OptionalCopyBaseFalse::<tuple_4<T, U, V, W>, __optional_destruct_base<tuple_4<T, U, V, W>>>::with_in_place_t_in_place_t_tuple(p1, p2), _of: PhantomData }
    }
}

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseCopyableAnyTuple = __optional_move_base<
    tuple::tuple<CopyableAny, CopyableAny, CopyableAny>,
    __optional_destruct_base<tuple::tuple<CopyableAny, CopyableAny, CopyableAny>>,
>;

impl<T: Copy, U: Copy, V: Copy>
    __optional_move_base<tuple::tuple<T, U, V>, __optional_destruct_base<tuple::tuple<T, U, V>>>
{
    #[inline]
    pub unsafe fn with_in_place_t_in_place_t(p1: in_place_t, p2: Ptr<tuple::tuple<T, U, V>>) -> Self
    where
        __tuple_impl_3<T, U, V>: NewCopyUsize,
    {
        Self { base: OptionalCopyBaseFalse::<tuple::tuple<T, U, V>, __optional_destruct_base<tuple::tuple<T, U, V>>>::with_in_place_t_in_place_t(p1, p2), _of: PhantomData }
    }
}

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAnyCopyableAny = __optional_move_base<
    tuple::tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
    __optional_destruct_base<tuple::tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAnyElementOfImplCorpusType = __optional_move_base<
    tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>,
    OptionalDestructBaseElementOfImplCorpusTypeTupleFalse,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseASTNode = __optional_move_base<
    tuple::tuple<ASTNode, CopyableAny, CopyableAny>,
    __optional_destruct_base<tuple::tuple<ASTNode, CopyableAny, CopyableAny>>,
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
    pub unsafe fn destroy_2(&self) {
        OptionalCopyBaseFalse::<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>::destroy_2(
            self,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with_in_place_t_in_place_t(p1: in_place_t, p2: Ptr<vector<T, allocator<T>>>) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    {
        Self { base: OptionalCopyBaseFalse::<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>::with_in_place_t_in_place_t(p1, p2), _of: PhantomData }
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
    vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>,
    __optional_destruct_base<vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseNativeModule =
    __optional_move_base<weak_ptr<NativeModule>, __optional_destruct_base<weak_ptr<NativeModule>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseValueNodeSmallVector =
    __optional_move_base<SmallVector<Ptr<ValueNode>, 8>, __optional_destruct_base<SmallVector<Ptr<ValueNode>, 8>>>;

#[cfg(feature = "shell")]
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
        &self,
        p1: in_place_t,
        p2: Ptr<AccountingAllocator>,
        p3: Ptr<[i8; N]>,
    ) {
        OptionalCopyBaseFalse::<Zone, __optional_destruct_base<Zone>>::construct_with_in_place_t_accounting_allocator::<
            N,
        >(self, p1, p2, p3);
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
    __optional_move_base<Stack<Ptr<types::Type>>, __optional_destruct_base<Stack<Ptr<types::Type>>>>;

#[cfg(feature = "torque_base")]
impl<T: Copy> __optional_move_base<Stack<T>, __optional_destruct_base<Stack<T>>> {
    #[inline]
    pub unsafe fn with_in_place_t_in_place_t_stack(p1: in_place_t, p2: Ptr<Stack<T>>) -> Self {
        Self { base: OptionalCopyBaseFalse::with_in_place_t_in_place_t_stack(p1, p2), _of: PhantomData }
    }
}

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseStringStack = __optional_move_base<Stack<string>, __optional_destruct_base<Stack<string>>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseDefinitionLocation =
    __optional_move_base<Stack<DefinitionLocation>, __optional_destruct_base<Stack<DefinitionLocation>>>;

impl<T: Copy, _Tp: Copy, U: Copy> NewWithInPlaceT<T, U> for __optional_move_base<_Tp, __optional_destruct_base<_Tp>>
where
    _Tp: NewWithZone<T, false, (), (), (), false>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, p2: T) -> Self {
        __optional_move_base::<_Tp, __optional_destruct_base<_Tp>>::with_in_place_t::<T, U>(p1, p2)
    }
}

impl rt::Destroy for __optional_move_base<string, __optional_destruct_base<string>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base<string, __optional_destruct_base<string>>) {
        __optional_move_base::<string, __optional_destruct_base<string>>::destroy::<()>(&*this)
    }
}

impl<_Tp: Copy, T: Copy> New_2 for __optional_move_base<_Tp, T>
where
    T: New_3,
{
    #[inline(always)]
    unsafe fn new() -> Self { __optional_move_base::<_Tp, T>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base<_Tp> {
    pub base: OptionalMoveBaseTrue<_Tp, __optional_copy_base<_Tp>>,
}

rt::derives!([_Tp: Copy] __optional_copy_assign_base<_Tp>, base: OptionalMoveBaseTrue<_Tp, __optional_copy_base<_Tp>>);

impl<_Tp: Copy> __optional_copy_assign_base<_Tp> {
    #[inline]
    pub unsafe fn with_in_place_t_and_<T: Copy>(p1: in_place_t, p2: _Tp) -> Self {
        Self { base: OptionalMoveBaseTrue::with_in_place_t_and_::<T>(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: OptionalMoveBaseTrue::new() } }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        OptionalMoveBaseTrue::<_Tp, __optional_copy_base<_Tp>>::assign_move(self, other.cast());
        self.p()
    }

    #[inline]
    pub unsafe fn construct(&self) { OptionalMoveBaseTrue::<_Tp, __optional_copy_base<_Tp>>::construct(self); }

    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        OptionalMoveBaseTrue::<_Tp, __optional_copy_base<_Tp>>::assign(self, other.cast());
        self.p()
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__2(p1: in_place_t, p2: Ptr<_Tp>) -> Self {
        Self { base: OptionalMoveBaseTrue::with_in_place_t_and__2(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__4<T: Copy>(p1: in_place_t, p2: T) -> Self
    where
        _Tp: NewWithNullMaybeType<T>,
    {
        Self { base: OptionalMoveBaseTrue::<_Tp, __optional_copy_base<_Tp>>::with_in_place_t_and__4::<T>(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__3<T: Copy, U: Copy>(p1: in_place_t, p2: T) -> Self
    where
        _Tp: small_vector::New<T, U>,
    {
        Self { base: OptionalMoveBaseTrue::<_Tp, __optional_copy_base<_Tp>>::with_in_place_t_and__3::<T, U>(p1, p2) }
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

impl<T: Copy> __optional_copy_assign_base<Ptr<T>> {
    #[inline]
    pub unsafe fn new_2() -> Self {
        Self { base: OptionalMoveBaseTrue::<Ptr<T>, __optional_copy_base<Ptr<T>>>::new_2() }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__ptr<U: Copy>(p1: in_place_t, p2: Ptr<U>) -> Self {
        Self { base: OptionalMoveBaseTrue::with_in_place_t_and__ptr(p1, p2) }
    }
}

impl __optional_copy_assign_base<usize> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: OptionalMoveBaseTrue::<usize, __optional_copy_base<usize>>::new_2() } }

    #[inline]
    pub unsafe fn with_in_place_t_and__5(p1: in_place_t, p2: i32) -> Self {
        Self { base: OptionalMoveBaseTrue::<usize, __optional_copy_base<usize>>::with_in_place_t_and__5(p1, p2) }
    }
}

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseI32Pair = __optional_copy_assign_base<allocator<pair<i32, GapMoveTargets<Register>>>>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseI32Pair_2 =
    __optional_copy_assign_base<allocator<pair<i32, GapMoveTargets<XMMRegister>>>>;

impl __optional_copy_assign_base<string_view> {
    #[inline]
    pub unsafe fn with_in_place_t_and__i8<const N: usize>(p1: in_place_t, p2: Ptr<[i8; N]>) -> Self {
        Self { base: OptionalMoveBaseTrue::with_in_place_t_and__i8(p1, p2) }
    }
}

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseI8Variant =
    __optional_copy_assign_base<variant_3<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseElementOfImplCorpusTypeVariantI32 =
    __optional_copy_assign_base<variant_3<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseElementOfImplCorpusTypeVariantU32 =
    __optional_copy_assign_base<variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseFlag = __optional_copy_assign_base<variant_3<__traits_2<Flag, Flag>, UnionFlag>>;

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
    pub unsafe fn construct_with_in_place_t(&self, p1: in_place_t, p2: Ptr<MemoryRegion>) {
        OptionalMoveBaseTrue::<MemoryRegion, __optional_copy_base<MemoryRegion>>::construct_with_in_place_t(
            self, p1, p2,
        );
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __optional_copy_assign_base<MaybeDirectHandle<T>> {
    #[inline]
    pub unsafe fn with_in_place_t_and_handle<U: Copy>(p1: in_place_t, p2: Handle_2<U>) -> Self {
        Self { base: OptionalMoveBaseTrue::with_in_place_t_and_handle(p1, p2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy> __optional_copy_assign_base<TNode<T>> {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn with_in_place_t_and_checked_node<U: Copy>(
        p1: in_place_t,
        p2: Ptr<CodeAssemblerCheckedNode<U, true>>,
    ) -> Self {
        Self { base: OptionalMoveBaseTrue::with_in_place_t_and_checked_node(p1, p2) }
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn with_in_place_t_and__5(p1: in_place_t, p2: TNode<ReadOnly<Undefined>>) -> Self {
        Self { base: OptionalMoveBaseTrue::<TNode<T>, __optional_copy_base<TNode<T>>>::with_in_place_t_and__5(p1, p2) }
    }
}

#[cfg(feature = "v8")]
impl __optional_copy_assign_base<Type> {
    #[inline]
    pub unsafe fn with_in_place_t_and__move<const N: usize>(p1: in_place_t, p2: Ptr<WordType<N>>) -> Self {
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

rt::derives!([_Tp: Copy, T: Copy] OptionalCopyAssignBaseFalse<_Tp, T>, base: T);

pub type OptionalCopyAssignBaseCord =
    OptionalCopyAssignBaseFalse<Cord, __optional_move_base<Cord, __optional_destruct_base<Cord>>>;

impl<_Tp: Copy, T: Copy> OptionalCopyAssignBaseFalse<_Tp, __optional_move_base<_Tp, T>> {
    #[inline]
    pub unsafe fn construct_with_in_place_t<U: Copy, V: Copy>(&self, p1: in_place_t, p2: Ptr<U>)
    where
        __optional_storage_base<_Tp, T>: ConstructCord<U, V>,
    {
        __optional_move_base::<_Tp, T>::construct_with_in_place_t::<U, V>(self, p1, p2);
    }
}

impl<_Tp: Copy> OptionalCopyAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>> {
    #[inline]
    pub unsafe fn destroy<T: Copy>(&self)
    where
        __optional_destruct_base<_Tp>: Destroy<T>,
    {
        __optional_move_base::<_Tp, __optional_destruct_base<_Tp>>::destroy::<T>(self);
    }

    #[inline]
    pub unsafe fn destroy_3(&self) { __optional_move_base::<_Tp, __optional_destruct_base<_Tp>>::destroy_3(self); }

    #[inline]
    pub unsafe fn construct(&self) { __optional_move_base::<_Tp, __optional_destruct_base<_Tp>>::construct(self); }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>)
    where
        Ptr<_Tp>: ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<_Tp>, 0, 0, false>,
    {
        __optional_move_base::<_Tp, __optional_destruct_base<_Tp>>::construct_copy(self, other.cast());
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn construct_copy_optional_copy_assign_base(&self, other: Ptr<Self>)
    where
        Ptr<_Tp>: ConstructAtJsonObject<Ptr<_Tp>, Ptr<_Tp>>,
    {
        __optional_move_base::<_Tp, __optional_destruct_base<_Tp>>::construct_copy_optional_move_base(
            self,
            other.cast(),
        );
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>)
    where
        Ptr<_Tp>: ConstructAtChunkSourceChunk<Ptr<_Tp>, _Tp, 0, 0, false>,
    {
        __optional_move_base::<_Tp, __optional_destruct_base<_Tp>>::construct_move(self, other.cast());
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn construct_move_optional_copy_assign_base_move(&self, other: Ptr<Self>)
    where
        Ptr<_Tp>: ConstructAtJsonObject<Ptr<_Tp>, _Tp>,
    {
        __optional_move_base::<_Tp, __optional_destruct_base<_Tp>>::construct_move_optional_move_base_move(
            self,
            other.cast(),
        );
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn construct_move_optional_copy_assign_base_move_2(&self, other: Ptr<Self>)
    where
        Ptr<_Tp>: ConstructAtJsonObject<Ptr<_Tp>, _Tp>,
    {
        __optional_move_base::<_Tp, __optional_destruct_base<_Tp>>::construct_move_optional_move_base_move_2(
            self,
            other.cast(),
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
        T: New_2,
    {
        Self { base: <T as New_2>::new(), _of: PhantomData }
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    OptionalCopyAssignBaseFalse<
        DictionaryEntry<T>,
        __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
    >
{
    #[inline]
    pub unsafe fn with_in_place_t_in_place_t_dictionary_entry(p1: in_place_t, p2: Ptr<DictionaryEntry<T>>) -> Self
    where
        T: NewWithZone<Ptr<T>, false, (), (), (), false>,
    {
        Self { base: __optional_move_base::<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>::with_in_place_t_in_place_t_dictionary_entry(p1, p2), _of: PhantomData }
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

pub type OptionalCopyAssignBaseFnFunction_2 = OptionalCopyAssignBaseFalse<
    function<*mut vector<SetI32AllocatorI32, allocator<SetI32AllocatorI32>>>,
    OptionalMoveBaseFnFunction_2,
>;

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
pub type OptionalCopyAssignBaseSegmentedTableSegmentCompactionResult = OptionalCopyAssignBaseFalse<
    pair<SegmentedTableSegment<ExternalPointerTableEntry, 536870912>, CompactionResult>,
    OptionalMoveBaseSegmentedTableSegment,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseSegmentedTableSegmentFreelistHead = OptionalCopyAssignBaseFalse<
    PairSegmentedTableSegment,
    OptionalMoveBaseTrue<PairSegmentedTableSegment, __optional_copy_base<PairSegmentedTableSegment>>,
>;

pub type OptionalCopyAssignBaseStringBasicString =
    OptionalCopyAssignBaseFalse<string, __optional_move_base<string, __optional_destruct_base<string>>>;

impl OptionalCopyAssignBaseStringBasicString {
    #[inline]
    pub unsafe fn with_in_place_t_in_place_t(p1: in_place_t, p2: Ptr<string>) -> Self {
        Self {
            base: __optional_move_base::<string, __optional_destruct_base<string>>::with_in_place_t_in_place_t(p1, p2),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_in_place_t_i8<const N: usize>(p1: in_place_t, p2: Ptr<[i8; N]>) -> Self {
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

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    OptionalCopyAssignBaseFalse<
        tuple_4<T, U, V, W>,
        __optional_move_base<tuple_4<T, U, V, W>, __optional_destruct_base<tuple_4<T, U, V, W>>>,
    >
{
    #[inline]
    pub unsafe fn with_in_place_t_in_place_t_tuple(p1: in_place_t, p2: Ptr<tuple_4<T, U, V, W>>) -> Self
    where
        TupleImplUsize_2<T, U, V, W>: NewMoveUsize,
    {
        Self { base: __optional_move_base::<tuple_4<T, U, V, W>, __optional_destruct_base<tuple_4<T, U, V, W>>>::with_in_place_t_in_place_t_tuple(p1, p2), _of: PhantomData }
    }
}

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseCopyableAnyTupleCopyableAnyCopyableAny_2 =
    OptionalCopyAssignBaseFalse<tuple::tuple<CopyableAny, CopyableAny, CopyableAny>, OptionalMoveBaseCopyableAnyTuple>;

impl<T: Copy, U: Copy, V: Copy>
    OptionalCopyAssignBaseFalse<
        tuple::tuple<T, U, V>,
        __optional_move_base<tuple::tuple<T, U, V>, __optional_destruct_base<tuple::tuple<T, U, V>>>,
    >
{
    #[inline]
    pub unsafe fn with_in_place_t_in_place_t(p1: in_place_t, p2: Ptr<tuple::tuple<T, U, V>>) -> Self
    where
        __tuple_impl_3<T, U, V>: NewCopyUsize,
    {
        Self { base: __optional_move_base::<tuple::tuple<T, U, V>, __optional_destruct_base<tuple::tuple<T, U, V>>>::with_in_place_t_in_place_t(p1, p2), _of: PhantomData }
    }
}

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
    tuple::tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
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
    pub unsafe fn with_in_place_t_in_place_t(p1: in_place_t, p2: Ptr<_Tp>) -> Self {
        Self { base: OptionalMoveBaseTrue::with_in_place_t_and__2(p1, p2), _of: PhantomData }
    }
}

pub type OptionalCopyAssignBaseElementOfImplCorpusTypeTupleU8U8 = OptionalCopyAssignBaseFalse<
    tuple_13<ElementOfImplCorpusType, u8, bool>,
    OptionalMoveBaseElementOfImplCorpusTypeTupleU8U8,
>;

pub type OptionalCopyAssignBaseElementOfImplCorpusTypeTupleElementOfImplCorpusType_2 = OptionalCopyAssignBaseFalse<
    tuple::tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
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
    OptionalCopyAssignBaseFalse<tuple_1_3, OptionalMoveBaseTrue<tuple_1_3, __optional_copy_base<tuple_1_3>>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseASTNodeTuple =
    OptionalCopyAssignBaseFalse<tuple::tuple<ASTNode, CopyableAny, CopyableAny>, OptionalMoveBaseASTNode>;

pub type OptionalCopyAssignBaseI32TupleI32 =
    OptionalCopyAssignBaseFalse<tuple::tuple<i32, i32, tuple_1_2>, OptionalMoveBaseI32TupleTuple>;

pub type OptionalCopyAssignBaseI32TupleBool = OptionalCopyAssignBaseFalse<
    TupleI32I32U8Allocator,
    __optional_move_base<TupleI32I32U8Allocator, __optional_destruct_base<TupleI32I32U8Allocator>>,
>;

pub type OptionalCopyAssignBaseI32TupleU8 = OptionalCopyAssignBaseFalse<
    TupleI32I32U8,
    __optional_move_base<TupleI32I32U8, __optional_destruct_base<TupleI32I32U8>>,
>;

pub type OptionalCopyAssignBaseI32Tuple =
    OptionalCopyAssignBaseFalse<tuple_1_2, OptionalMoveBaseTrue<tuple_1_2, __optional_copy_base<tuple_1_2>>>;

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
    tuple::TupleElementOfImplCorpusTypeVariant,
    OptionalMoveBaseTrue<
        tuple::TupleElementOfImplCorpusTypeVariant,
        __optional_copy_base<tuple::TupleElementOfImplCorpusTypeVariant>,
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
    OptionalCopyAssignBaseFalse<tuple_1_4, OptionalMoveBaseTrue<tuple_1_4, __optional_copy_base<tuple_1_4>>>;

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
    pub unsafe fn destroy_2(&self) {
        __optional_move_base::<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>::destroy_2(
            self,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with_in_place_t_in_place_t(p1: in_place_t, p2: Ptr<vector<T, allocator<T>>>) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    {
        Self { base: __optional_move_base::<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>::with_in_place_t_in_place_t(p1, p2), _of: PhantomData }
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
    vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>,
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
    pub unsafe fn with_in_place_t_in_place_t_try_reduce_array_map_closure<U: Copy>(p1: in_place_t, p2: Ptr<U>) -> Self
    where
        function_ref::FunctionRef<T>: function_ref::New<U, Ptr<U>>,
    {
        Self { base: OptionalMoveBaseTrue::with_in_place_t_and__3::<_, U>(p1, p2), _of: PhantomData }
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

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBasePendingCompilationErrorHandler = OptionalCopyAssignBaseFalse<
    PendingCompilationErrorHandler,
    __optional_move_base<PendingCompilationErrorHandler, __optional_destruct_base<PendingCompilationErrorHandler>>,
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
pub type OptionalCopyAssignBasePreParser =
    OptionalCopyAssignBaseFalse<PreParser, __optional_move_base<PreParser, __optional_destruct_base<PreParser>>>;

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
        &self,
        p1: in_place_t,
        p2: Ptr<AccountingAllocator>,
        p3: Ptr<[i8; N]>,
    ) {
        __optional_move_base::<Zone, __optional_destruct_base<Zone>>::construct_with_in_place_t_accounting_allocator::<N>(
            self, p1, p2, p3,
        );
    }
}

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseOpIndex = OptionalCopyAssignBaseFalse<
    ZoneAbslFlatHashMapInstructionSelectorSum,
    __optional_move_base<
        ZoneAbslFlatHashMapInstructionSelectorSum,
        __optional_destruct_base<ZoneAbslFlatHashMapInstructionSelectorSum>,
    >,
>;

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
impl<T: Copy>
    OptionalCopyAssignBaseFalse<Stack<T>, __optional_move_base<Stack<T>, __optional_destruct_base<Stack<T>>>>
{
    #[inline]
    pub unsafe fn with_in_place_t_in_place_t_stack(p1: in_place_t, p2: Ptr<Stack<T>>) -> Self {
        Self { base: __optional_move_base::with_in_place_t_in_place_t_stack(p1, p2), _of: PhantomData }
    }
}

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
        OptionalCopyAssignBaseStringBasicString::destroy::<()>(&*this)
    }
}

pub trait New_2: Sized {
    unsafe fn new() -> Self;
}

#[cfg(feature = "torque_base")]
rt::forward!(OptionalCopyAssignBaseFalse<pair<i32, i32>, OptionalMoveBaseI32Pair> as Assign: assign(&self, __opt: Ptr<OptionalCopyAssignBaseFalse<pair<i32, i32>, OptionalMoveBaseI32Pair>>) -> Ptr<OptionalCopyAssignBaseFalse<pair<i32, i32>, OptionalMoveBaseI32Pair>> = Self::assign_i32);
#[cfg(feature = "torque_base")]
rt::forward!(OptionalCopyAssignBaseStringBasicString as Assign: assign(&self, __opt: Ptr<OptionalCopyAssignBaseStringBasicString>) -> Ptr<OptionalCopyAssignBaseStringBasicString> = Self::assign_string);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base<_Tp> {
    pub base: __optional_copy_assign_base<_Tp>,
}

rt::derives!([_Tp: Copy] __optional_move_assign_base<_Tp>, base: __optional_copy_assign_base<_Tp>);

impl<_Tp: Copy> __optional_move_assign_base<_Tp> {
    #[inline]
    pub unsafe fn with_in_place_t_and_<T: Copy>(p1: in_place_t, p2: _Tp) -> Self {
        Self { base: __optional_copy_assign_base::with_in_place_t_and_::<T>(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base::new() } }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        __optional_copy_assign_base::<_Tp>::assign_move(self, other.cast());
        self.p()
    }

    #[inline]
    pub unsafe fn construct(&self) { __optional_copy_assign_base::<_Tp>::construct(self); }

    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        __optional_copy_assign_base::<_Tp>::assign(self, other.cast());
        self.p()
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__3(p1: in_place_t, p2: Ptr<_Tp>) -> Self {
        Self { base: __optional_copy_assign_base::with_in_place_t_and__2(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__2<T: Copy>(p1: in_place_t, p2: T) -> Self
    where
        _Tp: NewWithNullMaybeType<T>,
    {
        Self { base: __optional_copy_assign_base::<_Tp>::with_in_place_t_and__4::<T>(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__4<T: Copy, U: Copy>(p1: in_place_t, p2: T) -> Self
    where
        _Tp: small_vector::New<T, U>,
    {
        Self { base: __optional_copy_assign_base::<_Tp>::with_in_place_t_and__3::<T, U>(p1, p2) }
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

impl<T: Copy> __optional_move_assign_base<Ptr<T>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__ptr<U: Copy>(p1: in_place_t, p2: Ptr<U>) -> Self {
        Self { base: __optional_copy_assign_base::with_in_place_t_and__ptr(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: __optional_copy_assign_base::<Ptr<T>>::new_2() } }
}

impl __optional_move_assign_base<usize> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: __optional_copy_assign_base::<usize>::new_2() } }

    #[inline]
    pub unsafe fn with_in_place_t_and__5(p1: in_place_t, p2: i32) -> Self {
        Self { base: __optional_copy_assign_base::<usize>::with_in_place_t_and__5(p1, p2) }
    }
}

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseI32Pair = __optional_move_assign_base<allocator<pair<i32, GapMoveTargets<Register>>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseI32Pair_2 =
    __optional_move_assign_base<allocator<pair<i32, GapMoveTargets<XMMRegister>>>>;

impl __optional_move_assign_base<string_view> {
    #[inline]
    pub unsafe fn with_in_place_t_and__i8<const N: usize>(p1: in_place_t, p2: Ptr<[i8; N]>) -> Self {
        Self { base: __optional_copy_assign_base::with_in_place_t_and__i8(p1, p2) }
    }
}

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseI8Variant =
    __optional_move_assign_base<variant_3<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseElementOfImplCorpusTypeVariantI32 =
    __optional_move_assign_base<variant_3<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseElementOfImplCorpusTypeVariantU32 =
    __optional_move_assign_base<variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseFlag = __optional_move_assign_base<variant_3<__traits_2<Flag, Flag>, UnionFlag>>;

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
    pub unsafe fn construct_with_in_place_t(&self, p1: in_place_t, p2: Ptr<MemoryRegion>) {
        __optional_copy_assign_base::<MemoryRegion>::construct_with_in_place_t(self, p1, p2);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __optional_move_assign_base<MaybeDirectHandle<T>> {
    #[inline]
    pub unsafe fn with_in_place_t_and_handle<U: Copy>(p1: in_place_t, p2: Handle_2<U>) -> Self {
        Self { base: __optional_copy_assign_base::with_in_place_t_and_handle(p1, p2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy> __optional_move_assign_base<TNode<T>> {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn with_in_place_t_and_checked_node<U: Copy>(
        p1: in_place_t,
        p2: Ptr<CodeAssemblerCheckedNode<U, true>>,
    ) -> Self {
        Self { base: __optional_copy_assign_base::with_in_place_t_and_checked_node(p1, p2) }
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn with_in_place_t_and__5(p1: in_place_t, p2: TNode<ReadOnly<Undefined>>) -> Self {
        Self { base: __optional_copy_assign_base::<TNode<T>>::with_in_place_t_and__5(p1, p2) }
    }
}

#[cfg(feature = "v8")]
impl __optional_move_assign_base<Type> {
    #[inline]
    pub unsafe fn with_in_place_t_and__move<const N: usize>(p1: in_place_t, p2: Ptr<WordType<N>>) -> Self {
        Self { base: __optional_copy_assign_base::with_in_place_t_and__move(p1, p2) }
    }
}

impl New for __optional_move_assign_base<i32> {
    #[inline(always)]
    unsafe fn new() -> Self { __optional_move_assign_base::<i32>::new_2() }
}

#[cfg(feature = "v8")]
rt::forward!(__optional_move_assign_base<bool> as New: new() -> Self = Self::new_bool);

impl New for __optional_move_assign_base<i8> {
    #[inline(always)]
    unsafe fn new() -> Self { __optional_move_assign_base::<i8>::new_2() }
}

impl<T: Copy> New for __optional_move_assign_base<Ptr<T>> {
    #[inline(always)]
    unsafe fn new() -> Self { __optional_move_assign_base::<Ptr<T>>::new_2() }
}

#[cfg(feature = "v8")]
rt::forward!(__optional_move_assign_base<EmbedderStackState> as New: new() -> Self = Self::new_embedder_stack_state);
#[cfg(feature = "v8")]
rt::forward!(__optional_move_assign_base<CollectionType> as New: new() -> Self = Self::new_collection_type);
#[cfg(feature = "v8")]
rt::forward!(__optional_move_assign_base<f64> as New: new() -> Self = Self::new_f64);
#[cfg(feature = "v8")]
rt::forward!(__optional_move_assign_base<f32> as New: new() -> Self = Self::new_f32);

impl New for __optional_move_assign_base<usize> {
    #[inline(always)]
    unsafe fn new() -> Self { __optional_move_assign_base::<usize>::new_2() }
}

#[cfg(feature = "v8")]
rt::forward!(__optional_move_assign_base<SlotCallbackResult> as New: new() -> Self = Self::new_slot_callback_result);
#[cfg(feature = "v8")]
rt::forward!(__optional_move_assign_base<isize> as New: new() -> Self = Self::new_isize);

impl New for __optional_move_assign_base<u32> {
    #[inline(always)]
    unsafe fn new() -> Self { __optional_move_assign_base::<u32>::new_2() }
}

impl New for __optional_move_assign_base<u8> {
    #[inline(always)]
    unsafe fn new() -> Self { __optional_move_assign_base::<u8>::new_2() }
}

impl New for __optional_move_assign_base<u16> {
    #[inline(always)]
    unsafe fn new() -> Self { __optional_move_assign_base::<u16>::new_2() }
}

#[cfg(feature = "v8")]
rt::forward!(__optional_move_assign_base<IsolatePriority> as New: new() -> Self = Self::new_isolate_priority);
#[cfg(feature = "v8")]
rt::forward!(__optional_move_assign_base<CompatibilityCheckResult> as New: new() -> Self = Self::new_compatibility_check_result);
#[cfg(feature = "v8")]
rt::forward!(__optional_move_assign_base<AllocationSpace> as New: new() -> Self = Self::new_allocation_space);
#[cfg(feature = "v8")]
rt::forward!(__optional_move_assign_base<AllocationType> as New: new() -> Self = Self::new_allocation_type);
#[cfg(feature = "v8")]
rt::forward!(__optional_move_assign_base<BailoutReason> as New: new() -> Self = Self::new_bailout_reason);
#[cfg(feature = "v8")]
rt::forward!(__optional_move_assign_base<CodeKind> as New: new() -> Self = Self::new_code_kind);
#[cfg(feature = "v8")]
rt::forward!(__optional_move_assign_base<CpuFeature> as New: new() -> Self = Self::new_cpu_feature);
#[cfg(feature = "v8")]
rt::forward!(__optional_move_assign_base<ElementsKind> as New: new() -> Self = Self::new_elements_kind);
#[cfg(feature = "v8")]
rt::forward!(__optional_move_assign_base<EmbedderStackStateOrigin> as New: new() -> Self = Self::new_embedder_stack_state_origin);
#[cfg(feature = "v8")]
rt::forward!(__optional_move_assign_base<GarbageCollector> as New: new() -> Self = Self::new_garbage_collector);
#[cfg(feature = "v8")]
rt::forward!(__optional_move_assign_base<HeapEntryType> as New: new() -> Self = Self::new_heap_entry_type);
#[cfg(feature = "v8")]
rt::forward!(__optional_move_assign_base<WorklistTarget> as New: new() -> Self = Self::new_worklist_target);
#[cfg(feature = "v8")]
rt::forward!(__optional_move_assign_base<MessageTemplate> as New: new() -> Self = Self::new_message_template);
#[cfg(feature = "v8")]
rt::forward!(__optional_move_assign_base<RootIndex> as New: new() -> Self = Self::new_root_index);
#[cfg(feature = "v8")]
rt::forward!(__optional_move_assign_base<FunctionId> as New: new() -> Self = Self::new_function_id);
#[cfg(feature = "v8")]
rt::forward!(__optional_move_assign_base<FlagsCondition> as New: new() -> Self = Self::new_flags_condition);
#[cfg(feature = "v8")]
rt::forward!(__optional_move_assign_base<Bytecode> as New: new() -> Self = Self::new_bytecode);
#[cfg(feature = "v8")]
rt::forward!(__optional_move_assign_base<MaglevPhase> as New: new() -> Self = Self::new_maglev_phase);
#[cfg(feature = "v8")]
rt::forward!(__optional_move_assign_base<ProcessResult> as New: new() -> Self = Self::new_process_result);
#[cfg(feature = "v8")]
rt::forward!(__optional_move_assign_base<regexp_bytecodes::Bytecode> as New: new() -> Self = Self::new_bytecode);
#[cfg(feature = "torque_base")]
rt::forward!(__optional_move_assign_base<StorageCategory> as New: new() -> Self = Self::new_storage_category);
#[cfg(feature = "torque_base")]
rt::forward!(__optional_move_assign_base<BuiltinKind> as New: new() -> Self = Self::new_builtin_kind);
#[cfg(feature = "torque_base")]
rt::forward!(__optional_move_assign_base<ObjectSlotKind> as New: new() -> Self = Self::new_object_slot_kind);
#[cfg(feature = "v8")]
rt::forward!(__optional_move_assign_base<AddressType> as New: new() -> Self = Self::new_address_type);
#[cfg(feature = "v8")]
rt::forward!(__optional_move_assign_base<ValueKind> as New: new() -> Self = Self::new_value_kind);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalMoveAssignBaseFalse<_Tp, T> {
    pub base: OptionalCopyAssignBaseFalse<_Tp, T>,
    pub _of: PhantomData<_Tp>,
}

rt::derives!([_Tp: Copy, T: Copy] OptionalMoveAssignBaseFalse<_Tp, T>, base: OptionalCopyAssignBaseFalse<_Tp, T>);

pub type OptionalMoveAssignBaseCord =
    OptionalMoveAssignBaseFalse<Cord, __optional_move_base<Cord, __optional_destruct_base<Cord>>>;

impl<_Tp: Copy, T: Copy> OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, T>> {
    #[inline]
    pub unsafe fn construct_with_in_place_t<U: Copy, V: Copy>(&self, p1: in_place_t, p2: Ptr<U>)
    where
        __optional_storage_base<_Tp, T>: ConstructCord<U, V>,
    {
        OptionalCopyAssignBaseFalse::<_Tp, __optional_move_base<_Tp, T>>::construct_with_in_place_t::<U, V>(
            self, p1, p2,
        );
    }
}

impl<_Tp: Copy> OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>> {
    #[inline]
    pub unsafe fn destroy<T: Copy>(&self)
    where
        __optional_destruct_base<_Tp>: Destroy<T>,
    {
        OptionalCopyAssignBaseFalse::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::destroy::<T>(
            self,
        );
    }

    #[inline]
    pub unsafe fn destroy_3(&self) {
        OptionalCopyAssignBaseFalse::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::destroy_3(self);
    }

    #[inline]
    pub unsafe fn construct(&self) {
        OptionalCopyAssignBaseFalse::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::construct(self);
    }

    #[inline]
    pub unsafe fn construct_copy(&self, __opt: Ptr<Self>)
    where
        Ptr<_Tp>: ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<_Tp>, 0, 0, false>,
    {
        OptionalCopyAssignBaseFalse::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::construct_copy(
            self,
            __opt.cast(),
        );
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn construct_copy_optional_move_assign_base(&self, __opt: Ptr<Self>)
    where
        Ptr<_Tp>: ConstructAtJsonObject<Ptr<_Tp>, Ptr<_Tp>>,
    {
        OptionalCopyAssignBaseFalse::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::construct_copy_optional_copy_assign_base(self, __opt.cast());
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>)
    where
        Ptr<_Tp>: ConstructAtChunkSourceChunk<Ptr<_Tp>, _Tp, 0, 0, false>,
    {
        OptionalCopyAssignBaseFalse::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::construct_move(
            self,
            other.cast(),
        );
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn construct_move_optional_move_assign_base_move(&self, other: Ptr<Self>)
    where
        Ptr<_Tp>: ConstructAtJsonObject<Ptr<_Tp>, _Tp>,
    {
        OptionalCopyAssignBaseFalse::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::construct_move_optional_copy_assign_base_move(self, other.cast());
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn construct_move_optional_move_assign_base_move_2(&self, other: Ptr<Self>)
    where
        Ptr<_Tp>: ConstructAtJsonObject<Ptr<_Tp>, _Tp>,
    {
        OptionalCopyAssignBaseFalse::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::construct_move_optional_copy_assign_base_move_2(self, other.cast());
    }

    #[inline]
    pub unsafe fn assign_move(&self, __opt: Ptr<Self>) -> Ptr<Self>
    where
        __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>: AssignFrom<_Tp, Self>,
    {
        <__optional_storage_base<_Tp, __optional_destruct_base<_Tp>> as AssignFrom<_Tp, Self>>::__assign_from(
            self, __opt,
        );
        self.p()
    }

    #[inline]
    pub unsafe fn assign_move_optional_move_assign_base_move(&self, __opt: Ptr<Self>) -> Ptr<Self>
    where
        __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>: AssignFromMemoryChunkAllocationResult<_Tp, Self>,
    {
        <__optional_storage_base<_Tp, __optional_destruct_base<_Tp>> as AssignFromMemoryChunkAllocationResult<
            _Tp,
            Self,
        >>::__assign_from(self, __opt);
        self.p()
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
        T: New_2,
    {
        Self { base: OptionalCopyAssignBaseFalse::<_Tp, T>::new(), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self>
    where
        OptionalCopyAssignBaseFalse<_Tp, T>: Assign,
    {
        <OptionalCopyAssignBaseFalse<_Tp, T> as Assign>::assign(self, other.cast());
        self.p()
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    OptionalMoveAssignBaseFalse<
        DictionaryEntry<T>,
        __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
    >
{
    #[inline]
    pub unsafe fn with_in_place_t_in_place_t_dictionary_entry(p1: in_place_t, p2: Ptr<DictionaryEntry<T>>) -> Self
    where
        T: NewWithZone<Ptr<T>, false, (), (), (), false>,
    {
        Self {
            base: OptionalCopyAssignBaseFalse::<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >::with_in_place_t_in_place_t_dictionary_entry(p1, p2),
            _of: PhantomData,
        }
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

pub type OptionalMoveAssignBaseFnFunction_2 = OptionalMoveAssignBaseFalse<
    function<*mut vector<SetI32AllocatorI32, allocator<SetI32AllocatorI32>>>,
    OptionalMoveBaseFnFunction_2,
>;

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
pub type OptionalMoveAssignBaseSegmentedTableSegmentCompactionResult = OptionalMoveAssignBaseFalse<
    pair<SegmentedTableSegment<ExternalPointerTableEntry, 536870912>, CompactionResult>,
    OptionalMoveBaseSegmentedTableSegment,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseSegmentedTableSegmentFreelistHead = OptionalMoveAssignBaseFalse<
    PairSegmentedTableSegment,
    OptionalMoveBaseTrue<PairSegmentedTableSegment, __optional_copy_base<PairSegmentedTableSegment>>,
>;

pub type OptionalMoveAssignBaseStringBasicString =
    OptionalMoveAssignBaseFalse<string, __optional_move_base<string, __optional_destruct_base<string>>>;

impl OptionalMoveAssignBaseStringBasicString {
    #[inline]
    pub unsafe fn with_in_place_t_in_place_t(p1: in_place_t, p2: Ptr<string>) -> Self {
        Self { base: OptionalCopyAssignBaseStringBasicString::with_in_place_t_in_place_t(p1, p2), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_in_place_t_i8<const N: usize>(p1: in_place_t, p2: Ptr<[i8; N]>) -> Self {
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

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    OptionalMoveAssignBaseFalse<
        tuple_4<T, U, V, W>,
        __optional_move_base<tuple_4<T, U, V, W>, __optional_destruct_base<tuple_4<T, U, V, W>>>,
    >
{
    #[inline]
    pub unsafe fn with_in_place_t_in_place_t_tuple(p1: in_place_t, p2: Ptr<tuple_4<T, U, V, W>>) -> Self
    where
        TupleImplUsize_2<T, U, V, W>: NewMoveUsize,
    {
        Self {
            base: OptionalCopyAssignBaseFalse::<
                tuple_4<T, U, V, W>,
                __optional_move_base<tuple_4<T, U, V, W>, __optional_destruct_base<tuple_4<T, U, V, W>>>,
            >::with_in_place_t_in_place_t_tuple(p1, p2),
            _of: PhantomData,
        }
    }
}

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseCopyableAnyTupleCopyableAnyCopyableAny_2 =
    OptionalMoveAssignBaseFalse<tuple::tuple<CopyableAny, CopyableAny, CopyableAny>, OptionalMoveBaseCopyableAnyTuple>;

impl<T: Copy, U: Copy, V: Copy>
    OptionalMoveAssignBaseFalse<
        tuple::tuple<T, U, V>,
        __optional_move_base<tuple::tuple<T, U, V>, __optional_destruct_base<tuple::tuple<T, U, V>>>,
    >
{
    #[inline]
    pub unsafe fn with_in_place_t_in_place_t(p1: in_place_t, p2: Ptr<tuple::tuple<T, U, V>>) -> Self
    where
        __tuple_impl_3<T, U, V>: NewCopyUsize,
    {
        Self {
            base: OptionalCopyAssignBaseFalse::<
                tuple::tuple<T, U, V>,
                __optional_move_base<tuple::tuple<T, U, V>, __optional_destruct_base<tuple::tuple<T, U, V>>>,
            >::with_in_place_t_in_place_t(p1, p2),
            _of: PhantomData,
        }
    }
}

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
    tuple::tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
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
    pub unsafe fn with_in_place_t_in_place_t(p1: in_place_t, p2: Ptr<_Tp>) -> Self {
        Self { base: OptionalCopyAssignBaseFalse::<_Tp, OptionalMoveBaseTrue<_Tp, __optional_copy_base<_Tp>>>::with_in_place_t_in_place_t(p1, p2), _of: PhantomData }
    }
}

pub type OptionalMoveAssignBaseElementOfImplCorpusTypeTupleU8U8 = OptionalMoveAssignBaseFalse<
    tuple_13<ElementOfImplCorpusType, u8, bool>,
    OptionalMoveBaseElementOfImplCorpusTypeTupleU8U8,
>;

pub type OptionalMoveAssignBaseElementOfImplCorpusTypeTupleElementOfImplCorpusType_2 = OptionalMoveAssignBaseFalse<
    tuple::tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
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
    OptionalMoveAssignBaseFalse<tuple_1_3, OptionalMoveBaseTrue<tuple_1_3, __optional_copy_base<tuple_1_3>>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseASTNodeTuple =
    OptionalMoveAssignBaseFalse<tuple::tuple<ASTNode, CopyableAny, CopyableAny>, OptionalMoveBaseASTNode>;

pub type OptionalMoveAssignBaseI32TupleI32 =
    OptionalMoveAssignBaseFalse<tuple::tuple<i32, i32, tuple_1_2>, OptionalMoveBaseI32TupleTuple>;

pub type OptionalMoveAssignBaseI32TupleBool = OptionalMoveAssignBaseFalse<
    TupleI32I32U8Allocator,
    __optional_move_base<TupleI32I32U8Allocator, __optional_destruct_base<TupleI32I32U8Allocator>>,
>;

pub type OptionalMoveAssignBaseI32TupleU8 = OptionalMoveAssignBaseFalse<
    TupleI32I32U8,
    __optional_move_base<TupleI32I32U8, __optional_destruct_base<TupleI32I32U8>>,
>;

pub type OptionalMoveAssignBaseI32Tuple =
    OptionalMoveAssignBaseFalse<tuple_1_2, OptionalMoveBaseTrue<tuple_1_2, __optional_copy_base<tuple_1_2>>>;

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
    tuple::TupleElementOfImplCorpusTypeVariant,
    OptionalMoveBaseTrue<
        tuple::TupleElementOfImplCorpusTypeVariant,
        __optional_copy_base<tuple::TupleElementOfImplCorpusTypeVariant>,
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
    OptionalMoveAssignBaseFalse<tuple_1_4, OptionalMoveBaseTrue<tuple_1_4, __optional_copy_base<tuple_1_4>>>;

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
    pub unsafe fn destroy_2(&self) {
        OptionalCopyAssignBaseFalse::<
            vector<T, allocator<T>>,
            __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
        >::destroy_2(self);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with_in_place_t_in_place_t(p1: in_place_t, p2: Ptr<vector<T, allocator<T>>>) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    {
        Self {
            base: OptionalCopyAssignBaseFalse::<
                vector<T, allocator<T>>,
                __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
            >::with_in_place_t_in_place_t(p1, p2),
            _of: PhantomData,
        }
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
    vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>,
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
    pub unsafe fn with_in_place_t_in_place_t_try_reduce_array_map_closure<U: Copy>(p1: in_place_t, p2: Ptr<U>) -> Self
    where
        function_ref::FunctionRef<T>: function_ref::New<U, Ptr<U>>,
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

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBasePendingCompilationErrorHandler = OptionalMoveAssignBaseFalse<
    PendingCompilationErrorHandler,
    __optional_move_base<PendingCompilationErrorHandler, __optional_destruct_base<PendingCompilationErrorHandler>>,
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
pub type OptionalMoveAssignBasePreParser =
    OptionalMoveAssignBaseFalse<PreParser, __optional_move_base<PreParser, __optional_destruct_base<PreParser>>>;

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
        &self,
        p1: in_place_t,
        p2: Ptr<AccountingAllocator>,
        p3: Ptr<[i8; N]>,
    ) {
        OptionalCopyAssignBaseZone::construct_with_in_place_t_accounting_allocator::<N>(self, p1, p2, p3);
    }
}

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseOpIndex = OptionalMoveAssignBaseFalse<
    ZoneAbslFlatHashMapInstructionSelectorSum,
    __optional_move_base<
        ZoneAbslFlatHashMapInstructionSelectorSum,
        __optional_destruct_base<ZoneAbslFlatHashMapInstructionSelectorSum>,
    >,
>;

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
impl<T: Copy>
    OptionalMoveAssignBaseFalse<Stack<T>, __optional_move_base<Stack<T>, __optional_destruct_base<Stack<T>>>>
{
    #[inline]
    pub unsafe fn with_in_place_t_in_place_t_stack(p1: in_place_t, p2: Ptr<Stack<T>>) -> Self {
        Self { base: OptionalCopyAssignBaseFalse::with_in_place_t_in_place_t_stack(p1, p2), _of: PhantomData }
    }
}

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
    pub unsafe fn assign_move(&self, __opt: Ptr<Self>) -> Ptr<Self> {
        self.__assign_from(__opt);
        self.p()
    }
}

impl OptionalMoveAssignBaseStringBasicString {
    #[inline]
    pub unsafe fn assign_move_string(&self, __opt: Ptr<Self>) -> Ptr<Self> {
        __optional_storage_base::<string, __optional_destruct_base<string>>::__assign_from_string_optional_move_assign_base_2(self, __opt);
        self.p()
    }
}

pub trait Assign: Sized {
    unsafe fn assign(&self, __opt: Ptr<Self>) -> Ptr<Self>;
}

pub trait AssignFrom<_Tp, _That>: Sized {
    unsafe fn __assign_from(&self, __opt: Ptr<_That>);
}

pub trait AssignFromMemoryChunkAllocationResult<_Tp, _That>: Sized {
    unsafe fn __assign_from(&self, __opt: Ptr<_That>);
}

impl<_Tp: Copy> AssignMove
    for OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>
where
    __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>: AssignFrom<_Tp, Self>,
{
    #[inline(always)]
    unsafe fn assign_move(
        &self,
        __opt: Ptr<OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>>,
    ) -> Ptr<OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>> {
        OptionalMoveAssignBaseFalse::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::assign_move(
            self, __opt,
        )
    }
}

impl<T: Copy, U: Copy> AssignMove
    for OptionalMoveAssignBaseFalse<pair<T, U>, OptionalMoveBaseTrue<pair<T, U>, __optional_copy_base<pair<T, U>>>>
{
    #[inline(always)]
    unsafe fn assign_move(
        &self,
        __opt: Ptr<
            OptionalMoveAssignBaseFalse<pair<T, U>, OptionalMoveBaseTrue<pair<T, U>, __optional_copy_base<pair<T, U>>>>,
        >,
    ) -> Ptr<OptionalMoveAssignBaseFalse<pair<T, U>, OptionalMoveBaseTrue<pair<T, U>, __optional_copy_base<pair<T, U>>>>>
    {
        OptionalMoveAssignBaseFalse::<pair<T, U>, OptionalMoveBaseTrue<pair<T, U>, __optional_copy_base<pair<T, U>>>>::assign_move(self, __opt)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_2<_Tp> {
    pub base: __optional_move_assign_base<_Tp>,
}

rt::derives!([_Tp: Copy] optional_2<_Tp>, base: __optional_move_assign_base<_Tp>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional<_Tp, T> {
    pub base: OptionalMoveAssignBaseFalse<_Tp, T>,
    pub _of: PhantomData<_Tp>,
}

pub type OptionalCord = optional<Cord, __optional_move_base<Cord, __optional_destruct_base<Cord>>>;

impl<_Tp: Copy> optional<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        __optional_destruct_base<_Tp>: Destroy<()>,
    {
        self.p()
            .cast::<OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>>()
            .destroy::<()>();
    }

    #[inline]
    pub unsafe fn destroy_2(&self) {
        self.p()
            .cast::<OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>>()
            .destroy_3();
    }

    #[inline]
    pub unsafe fn construct(&self) {
        self.p()
            .cast::<OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>>()
            .construct();
    }

    #[inline]
    pub unsafe fn construct_copy_optional(&self, other: Ptr<Self>)
    where
        Ptr<_Tp>: ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<_Tp>, 0, 0, false>,
    {
        self.p()
            .cast::<OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>>()
            .construct_copy(other.cast());
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>)
    where
        Ptr<_Tp>: ConstructAtJsonObject<Ptr<_Tp>, Ptr<_Tp>>,
    {
        self.p()
            .cast::<OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>>()
            .construct_copy_optional_move_assign_base(other.cast());
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>)
    where
        Ptr<_Tp>: ConstructAtChunkSourceChunk<Ptr<_Tp>, _Tp, 0, 0, false>,
    {
        self.p()
            .cast::<OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>>()
            .construct_move(other.cast());
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn construct_move_optional_move(&self, other: Ptr<Self>)
    where
        Ptr<_Tp>: ConstructAtJsonObject<Ptr<_Tp>, _Tp>,
    {
        self.p()
            .cast::<OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>>()
            .construct_move_optional_move_assign_base_move(other.cast());
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn construct_move_optional_move_2(&self, other: Ptr<Self>)
    where
        Ptr<_Tp>: ConstructAtJsonObject<Ptr<_Tp>, _Tp>,
    {
        self.p()
            .cast::<OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>>()
            .construct_move_optional_move_assign_base_move_2(other.cast());
    }

    #[inline]
    pub unsafe fn construct_from_nullopt_t(&self, p1: nullopt_t) {
        self.p()
            .cast::<OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>>()
            .construct();
    }

    #[inline]
    pub unsafe fn construct_from_value_ref(&self, __v: Ptr<_Tp>)
    where
        __optional_destruct_base<_Tp>: Construct<_Tp, Ptr<_Tp>>,
    {
        self.p()
            .cast::<OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>>()
            .construct_with_in_place_t::<_, Ptr<_Tp>>(IN_PLACE, __v);
    }

    #[inline]
    pub unsafe fn construct_from_value(&self, __v: Ptr<_Tp>)
    where
        __optional_destruct_base<_Tp>: Construct<_Tp, _Tp>,
    {
        self.p()
            .cast::<OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>>()
            .construct_with_in_place_t::<_, _Tp>(IN_PLACE, __v);
    }

    #[inline]
    pub unsafe fn from_value(__v: Ptr<_Tp>) -> Self
    where
        _Tp: NewWithZone<Ptr<_Tp>, false, (), (), (), false>,
    {
        Self { base: OptionalMoveAssignBaseFalse::with_in_place_t::<_, _Tp>(IN_PLACE, __v), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_value_2(__v: Ptr<_Tp>) -> Self
    where
        _Tp: NewWithZone<Ptr<_Tp>, false, (), (), (), false>,
    {
        Self { base: OptionalMoveAssignBaseFalse::with_in_place_t::<_, Ptr<_Tp>>(IN_PLACE, __v), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn assign(&self, p1: nullopt_t) -> Ptr<Self>
    where
        __optional_destruct_base<_Tp>: Reset<()>,
    {
        <__optional_destruct_base<_Tp> as Reset<()>>::reset(&self.base);
        self.p()
    }

    #[inline]
    pub unsafe fn assign_2(&self, p1: nullopt_t) -> Ptr<Self>
    where
        __optional_destruct_base<_Tp>: Reset_4,
    {
        <__optional_destruct_base<_Tp> as Reset_4>::reset(&self.p().cast::<__optional_destruct_base<_Tp>>());
        self.p()
    }

    #[inline]
    pub unsafe fn assign_move_optional_move(&self, other: Ptr<Self>) -> Ptr<Self>
    where
        __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>: AssignFromMemoryChunkAllocationResult<
                _Tp,
                OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>,
            >,
    {
        self.p()
            .cast::<OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>>()
            .assign_move_optional_move_assign_base_move(other.cast());
        self.p()
    }

    #[inline]
    pub unsafe fn emplace_with_arg_4<_Args0: Copy, T: Copy>(&self, __args: Ptr<T>) -> Ptr<_Tp>
    where
        __optional_destruct_base<_Tp>: Reset<()>,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<Ptr<T>, _Args0, 0, 0, false>,
    {
        <__optional_destruct_base<_Tp> as Reset<()>>::reset(&self.p().cast::<__optional_destruct_base<_Tp>>());
        self.p()
            .cast::<__optional_storage_base<_Tp, __optional_destruct_base<_Tp>>>()
            .__construct::<_Args0, Ptr<T>>(__args);
        self.p().cast::<__optional_storage_base<_Tp, __optional_destruct_base<_Tp>>>().__get_mut()
    }

    #[inline]
    pub unsafe fn emplace_with_arg_2<_Args0: Copy, T: Copy>(&self, __args: Ptr<T>) -> Ptr<_Tp>
    where
        __optional_destruct_base<_Tp>: Reset<()>,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<T, _Args0, 0, 0, false>,
    {
        <__optional_destruct_base<_Tp> as Reset<()>>::reset(&self.base);
        self.base.__construct::<_Args0, T>(*__args);
        self.base.__get_mut()
    }

    #[inline]
    pub unsafe fn emplace_with_2_args_2<T: Copy, U: Copy>(&self, __args: Ptr<Ptr<T>>, __args_2: Ptr<U>) -> Ptr<_Tp>
    where
        __optional_destruct_base<_Tp>: Reset<()>,
        _Tp: NewWithObject<Ptr<T>, U>,
    {
        <__optional_destruct_base<_Tp> as Reset<()>>::reset(&self.base);
        self.base.__construct_6::<Ptr<T>, U>(*__args, *__args_2);
        self.base.__get_mut()
    }

    #[inline]
    pub unsafe fn emplace_with_arg<_Args0: Copy, T: Copy, U: Copy>(&self, __args: Ptr<T>) -> Ptr<_Tp>
    where
        __optional_destruct_base<_Tp>: Reset<U>,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<Ptr<T>, _Args0, 0, 0, false>,
    {
        <__optional_destruct_base<_Tp> as Reset<U>>::reset(&self.base);
        self.base.__construct::<_Args0, Ptr<T>>(__args);
        self.base.__get_mut()
    }

    #[inline]
    pub unsafe fn emplace_with_2_args_3<T: Copy, U: Copy>(&self, __args: Ptr<T>, __args_2: Ptr<U>) -> Ptr<_Tp>
    where
        __optional_destruct_base<_Tp>: Reset_2,
        Ptr<_Tp>: ConstructAtCopyAssignable<T, U, (), ()>,
    {
        <__optional_destruct_base<_Tp> as Reset_2>::reset(&self.p().cast::<__optional_destruct_base<_Tp>>());
        self.p()
            .cast::<__optional_storage_base<_Tp, __optional_destruct_base<_Tp>>>()
            .__construct_7::<T, U>(*__args, *__args_2);
        self.p().cast::<__optional_storage_base<_Tp, __optional_destruct_base<_Tp>>>().__get_mut()
    }

    #[inline]
    pub unsafe fn emplace_with_3_args<_Args1: Copy, _Args2: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
        &self,
        __args: Ptr<Ptr<T>>,
        __args_2: Ptr<U>,
        __args_3: Ptr<V>,
    ) -> Ptr<_Tp>
    where
        __optional_destruct_base<_Tp>: Reset<()>,
        __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>:
            ConstructWithArgsIsolate<T, U, V, Ptr<W>, _Args1, _Args2>,
    {
        <__optional_destruct_base<_Tp> as Reset<()>>::reset(&self.base);
        <__optional_storage_base<_Tp, __optional_destruct_base<_Tp>> as ConstructWithArgsIsolate<
            T,
            U,
            V,
            Ptr<W>,
            _Args1,
            _Args2,
        >>::__construct(&self.base, *__args, *__args_2, *__args_3);
        self.base.__get_mut()
    }

    #[inline]
    pub unsafe fn emplace_0_2(&self) -> Ptr<_Tp>
    where
        __optional_destruct_base<_Tp>: Reset_5,
        _Tp: v8_maybe::New,
    {
        <__optional_destruct_base<_Tp> as Reset_5>::reset(&self.p().cast::<__optional_destruct_base<_Tp>>());
        self.p().cast::<__optional_storage_base<_Tp, __optional_destruct_base<_Tp>>>().__construct_3();
        self.p().cast::<__optional_storage_base<_Tp, __optional_destruct_base<_Tp>>>().__get_mut()
    }

    #[inline]
    pub unsafe fn emplace_0(&self) -> Ptr<_Tp>
    where
        __optional_destruct_base<_Tp>: Reset_3,
        Ptr<_Tp>: ConstructAtType,
    {
        <__optional_destruct_base<_Tp> as Reset_3>::reset(&self.base);
        self.base.__construct_2();
        self.base.__get_mut()
    }

    #[inline]
    pub unsafe fn emplace_with_arg_3<T: Copy, U: Copy>(&self, __args: Ptr<Ptr<T>>) -> Ptr<_Tp>
    where
        __optional_destruct_base<_Tp>: Reset<()>,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<Ptr<T>, Ptr<U>, 0, 0, false>,
    {
        <__optional_destruct_base<_Tp> as Reset<()>>::reset(&self.p().cast::<__optional_destruct_base<_Tp>>());
        self.p()
            .cast::<__optional_storage_base<_Tp, __optional_destruct_base<_Tp>>>()
            .__construct::<Ptr<U>, Ptr<T>>(*__args);
        self.p().cast::<__optional_storage_base<_Tp, __optional_destruct_base<_Tp>>>().__get_mut()
    }

    #[inline]
    pub unsafe fn emplace_2<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        &self,
        __args: Ptr<Ptr<T>>,
        __args_2: Ptr<Ptr<U>>,
        __args_3: Ptr<V>,
        __args_4: Ptr<Ptr<W>>,
    ) -> Ptr<_Tp>
    where
        __optional_destruct_base<_Tp>: Reset_6,
        __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>:
            ConstructWithArgsLocalHeap<T, U, V, W, Ptr<X>, Ptr<U>, Ptr<Y>, Ptr<Z>>,
    {
        <__optional_destruct_base<_Tp> as Reset_6>::reset(&self.p().cast::<__optional_destruct_base<_Tp>>());
        <__optional_storage_base<_Tp, __optional_destruct_base<_Tp>> as ConstructWithArgsLocalHeap<
            T,
            U,
            V,
            W,
            Ptr<X>,
            Ptr<U>,
            Ptr<Y>,
            Ptr<Z>,
        >>::__construct(
            &self.p().cast::<__optional_storage_base<_Tp, __optional_destruct_base<_Tp>>>(),
            *__args,
            *__args_2,
            *__args_3,
            *__args_4,
        );
        self.p().cast::<__optional_storage_base<_Tp, __optional_destruct_base<_Tp>>>().__get_mut()
    }

    #[inline]
    pub unsafe fn emplace_ptr<T: Copy, U: Copy>(&self, __args: Ptr<Ptr<T>>, __args_2: Ptr<U>) -> Ptr<_Tp>
    where
        __optional_destruct_base<_Tp>: Reset_7,
        Ptr<_Tp>: ConstructAtCopyAssignable<Ptr<T>, U, (), ()>,
    {
        <__optional_destruct_base<_Tp> as Reset_7>::reset(&self.base);
        self.base.__construct_7::<Ptr<T>, U>(*__args, *__args_2);
        self.base.__get_mut()
    }

    /// [optional.observe]
    #[inline]
    pub unsafe fn deref(&self) -> Ptr<_Tp> {
        rt::check!(self.base.has_value(), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:499: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr() as *mut i8));
        self.base.__get()
    }

    #[inline]
    pub unsafe fn deref_2(&self) -> Ptr<_Tp> {
        rt::check!(self.p().cast::<__optional_storage_base<_Tp, __optional_destruct_base<_Tp>>>().has_value(), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:499: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr() as *mut i8));
        self.p().cast::<__optional_storage_base<_Tp, __optional_destruct_base<_Tp>>>().__get()
    }

    #[inline]
    pub unsafe fn deref_mut_2(&self) -> Ptr<_Tp> {
        rt::check!(self.p().cast::<__optional_storage_base<_Tp, __optional_destruct_base<_Tp>>>().has_value(), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr() as *mut i8));
        self.p().cast::<__optional_storage_base<_Tp, __optional_destruct_base<_Tp>>>().__get_mut()
    }

    #[inline]
    pub unsafe fn deref_mut(&self) -> Ptr<_Tp> {
        rt::check!(self.base.has_value(), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr() as *mut i8));
        self.base.__get_mut()
    }

    #[inline]
    pub unsafe fn deref_move(&self) -> Ptr<_Tp> {
        rt::check!(self.base.has_value(), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:509: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr() as *mut i8));
        self.base.__get_mut()
    }

    #[inline]
    pub unsafe fn deref_move_2(&self) -> Ptr<_Tp> {
        rt::check!(self.p().cast::<__optional_storage_base<_Tp, __optional_destruct_base<_Tp>>>().has_value(), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:509: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr() as *mut i8));
        self.p().cast::<__optional_storage_base<_Tp, __optional_destruct_base<_Tp>>>().__get_mut()
    }

    #[inline]
    pub unsafe fn arrow_2(&self) -> Ptr<_Tp> {
        rt::check!(self.p().cast::<__optional_storage_base<_Tp, __optional_destruct_base<_Tp>>>().has_value(), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:518: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr() as *mut i8));
        self.p().cast::<__optional_storage_base<_Tp, __optional_destruct_base<_Tp>>>().__get()
    }

    #[inline]
    pub unsafe fn arrow_mut(&self) -> Ptr<_Tp> {
        rt::check!(self.p().cast::<__optional_storage_base<_Tp, __optional_destruct_base<_Tp>>>().has_value(), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:523: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr() as *mut i8));
        self.p().cast::<__optional_storage_base<_Tp, __optional_destruct_base<_Tp>>>().__get_mut()
    }

    #[inline]
    pub unsafe fn value_mut_2(&self) -> Ptr<_Tp> {
        if !self.p().cast::<__optional_storage_base<_Tp, __optional_destruct_base<_Tp>>>().has_value() {
            __throw_bad_optional_access_2();
        }
        self.p().cast::<__optional_storage_base<_Tp, __optional_destruct_base<_Tp>>>().__get_mut()
    }

    #[inline]
    pub unsafe fn value_move(&self) -> Ptr<_Tp> {
        if !self.base.has_value() {
            __throw_bad_optional_access_2();
        }
        self.base.__get_mut()
    }

    #[inline]
    pub unsafe fn to_bool_2(&self) -> bool {
        self.p().cast::<__optional_storage_base<_Tp, __optional_destruct_base<_Tp>>>().has_value()
    }

    #[inline]
    pub unsafe fn to_bool(&self) -> bool { self.base.has_value() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_3<_Tp> {
    pub base: __optional_move_assign_base<_Tp>,
}

#[cfg(feature = "unittests")]
pub type OptionalStringFlatHashMap =
    optional<FlatHashMapString, __optional_move_base<FlatHashMapString, __optional_destruct_base<FlatHashMapString>>>;

pub type OptionalStream = optional<Stream, __optional_move_base<Stream, __optional_destruct_base<Stream>>>;

#[cfg(feature = "v8")]
pub type OptionalStackStartScope =
    optional<StackStartScope, __optional_move_base<StackStartScope, __optional_destruct_base<StackStartScope>>>;

#[cfg(feature = "v8")]
pub type OptionalSweptPageState =
    optional<SweptPageState, __optional_move_base<SweptPageState, __optional_destruct_base<SweptPageState>>>;

#[cfg(feature = "v8")]
pub type OptionalCheckedAllocationSampler = optional<
    CheckedAllocationSampler,
    __optional_move_base<CheckedAllocationSampler, __optional_destruct_base<CheckedAllocationSampler>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyableAny =
    optional<CopyableAny, __optional_move_base<CopyableAny, __optional_destruct_base<CopyableAny>>>;

#[cfg(feature = "unittests")]
pub type OptionalI32VectorDictionaryEntry =
    optional<DictionaryEntry<vector<i32, allocator<i32>>>, OptionalMoveBaseI32DictionaryEntry>;

#[cfg(feature = "unittests")]
pub type OptionalU8DictionaryEntry =
    optional<DictionaryEntry<vector<u8, allocator<u8>>>, OptionalMoveBaseU8DictionaryEntry>;

#[cfg(feature = "unittests")]
pub type OptionalU16DictionaryEntry =
    optional<DictionaryEntry<vector<u16, allocator<u16>>>, OptionalMoveBaseU16DictionaryEntry>;

#[cfg(feature = "unittests")]
pub type OptionalFuzzTestFuzzerImplInput = optional<
    FuzzTestFuzzerImplInput,
    __optional_move_base<FuzzTestFuzzerImplInput, __optional_destruct_base<FuzzTestFuzzerImplInput>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalASTNode = optional<ASTNode, __optional_move_base<ASTNode, __optional_destruct_base<ASTNode>>>;

#[cfg(feature = "unittests")]
pub type OptionalIRObject = optional<IRObject, __optional_move_base<IRObject, __optional_destruct_base<IRObject>>>;

pub type OptionalUnicodeString =
    optional<UnicodeString, __optional_move_base<UnicodeString, __optional_destruct_base<UnicodeString>>>;

#[cfg(feature = "v8")]
pub type OptionalI32Pair = optional_3<allocator<pair<i32, GapMoveTargets<Register>>>>;

#[cfg(feature = "v8")]
pub type OptionalI32Pair_2 = optional_3<allocator<pair<i32, GapMoveTargets<XMMRegister>>>>;

#[cfg(feature = "unittests")]
pub type OptionalFnFunction =
    optional<function<*mut vector<MapValueString, allocator<MapValueString>>>, OptionalMoveBaseFnFunction>;

pub type OptionalFnFunction_2 =
    optional<function<*mut vector<SetI32AllocatorI32, allocator<SetI32AllocatorI32>>>, OptionalMoveBaseFnFunction_2>;

pub type OptionalFnFunction_3 =
    optional<function<*mut vector<string, allocator<string>>>, OptionalMoveBaseFnFunction_3>;

#[cfg(feature = "v8")]
pub type OptionalFnFunction_4 = optional<
    function_7<*mut TaggedHeapObject, *mut CompressedObjectSlot, *mut TaggedHeapObject>,
    OptionalMoveBaseFnFunction_20,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyableAnyList = optional<list<CopyableAny, allocator<CopyableAny>>, OptionalMoveBaseCopyableAnyList>;

pub type OptionalElementOfImplCorpusTypeList =
    optional<list<ElementOfImplCorpusType, allocator<usize>>, OptionalMoveBaseElementOfImplCorpusTypeList>;

pub type OptionalI32List = optional<list<i32, allocator<i32>>, OptionalMoveBaseI32List>;

#[cfg(feature = "unittests")]
pub type OptionalI8List = optional<list<TupleI8, allocator<TupleI8>>, OptionalMoveBaseI8Tuple>;

pub type OptionalElementOfImplCorpusTypeListElementOfImplCorpusType = optional<
    ListElementOfImplCorpusType,
    __optional_move_base<ListElementOfImplCorpusType, __optional_destruct_base<ListElementOfImplCorpusType>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalElementOfImplCorpusTypeListU8 = optional<
    list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>,
    OptionalMoveBaseElementOfImplCorpusTypeList_2,
>;

#[cfg(feature = "unittests")]
pub type OptionalU8ListTuple = optional<list<TupleU8ListU8, allocator<TupleU8ListU8>>, OptionalMoveBaseU8ListTuple>;

#[cfg(feature = "unittests")]
pub type OptionalStringList = optional<
    list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>,
    OptionalMoveBaseStringList,
>;

#[cfg(feature = "unittests")]
pub type OptionalI8TupleList =
    optional<list<TupleI8Variant, allocator<TupleI8Variant>>, OptionalMoveBaseI8VariantTuple>;

#[cfg(feature = "unittests")]
pub type OptionalElementOfImplCorpusTypeVariant = optional<
    list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
    OptionalMoveBaseElementOfImplCorpusTypeVariantList,
>;

#[cfg(feature = "unittests")]
pub type OptionalVariantTuple = optional<
    list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>,
    OptionalMoveBaseVariantTuple,
>;

#[cfg(feature = "unittests")]
pub type OptionalElementOfImplCorpusTypeVariantList = optional<
    list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
    OptionalMoveBaseElementOfImplCorpusTypeVariantVariant_2,
>;

#[cfg(feature = "unittests")]
pub type OptionalU8List =
    optional<list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>, OptionalMoveBaseU8List>;

#[cfg(feature = "unittests")]
pub type OptionalTupleVariantList =
    optional<list<VariantVariant, allocator<VariantVariant>>, OptionalMoveBaseTupleList>;

pub type OptionalLocale = optional<locale, __optional_move_base<locale, __optional_destruct_base<locale>>>;

pub type OptionalOfstream = optional<ofstream, __optional_move_base<ofstream, __optional_destruct_base<ofstream>>>;

#[cfg(feature = "v8")]
pub type OptionalSegmentedTableSegmentCompactionResult = optional<
    pair<SegmentedTableSegment<ExternalPointerTableEntry, 536870912>, CompactionResult>,
    OptionalMoveBaseSegmentedTableSegment,
>;

#[cfg(feature = "v8")]
pub type OptionalSegmentedTableSegmentFreelistHead = optional<
    PairSegmentedTableSegment,
    OptionalMoveBaseTrue<PairSegmentedTableSegment, __optional_copy_base<PairSegmentedTableSegment>>,
>;

pub type OptionalStringBasicString = optional<string, __optional_move_base<string, __optional_destruct_base<string>>>;

#[cfg(feature = "unittests")]
pub type OptionalBool = optional<TupleBool, OptionalMoveBaseTrue<TupleBool, __optional_copy_base<TupleBool>>>;

#[cfg(feature = "unittests")]
pub type OptionalI8Tuple = optional<TupleI8, OptionalMoveBaseTrue<TupleI8, __optional_copy_base<TupleI8>>>;

#[cfg(feature = "unittests")]
pub type OptionalF64Tuple = optional<TupleF64, OptionalMoveBaseTrue<TupleF64, __optional_copy_base<TupleF64>>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyableAnyTupleCopyableAnyCopyableAny =
    optional<tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>, OptionalMoveBaseCopyableAnyTupleCopyableAny>;

#[cfg(feature = "unittests")]
pub type OptionalCopyableAnyTupleCopyableAnyCopyableAny_2 =
    optional<tuple::tuple<CopyableAny, CopyableAny, CopyableAny>, OptionalMoveBaseCopyableAnyTuple>;

#[cfg(feature = "unittests")]
pub type OptionalCopyableAnyTupleCopyableAny = optional<
    TupleCopyableAnyCopyableAny,
    __optional_move_base<TupleCopyableAnyCopyableAny, __optional_destruct_base<TupleCopyableAnyCopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyableAnyTuple =
    optional<TupleCopyableAny, __optional_move_base<TupleCopyableAny, __optional_destruct_base<TupleCopyableAny>>>;

#[cfg(feature = "unittests")]
pub type OptionalElementOfImplCorpusTypeTupleCopyableAny = optional<
    tuple::tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
    OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAnyCopyableAny,
>;

#[cfg(feature = "unittests")]
pub type OptionalElementOfImplCorpusTypeTupleCopyableAny_2 = optional<
    TupleElementOfImplCorpusTypeCopyableAny,
    __optional_move_base<
        TupleElementOfImplCorpusTypeCopyableAny,
        __optional_destruct_base<TupleElementOfImplCorpusTypeCopyableAny>,
    >,
>;

#[cfg(feature = "unittests")]
pub type OptionalElementOfImplCorpusTypeTupleCopyableAny_3 = optional<
    tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>,
    OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAnyElementOfImplCorpusType,
>;

#[cfg(feature = "unittests")]
pub type OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType = optional<
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    __optional_move_base<
        TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
        __optional_destruct_base<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>,
    >,
>;

#[cfg(feature = "unittests")]
pub type OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple = optional<
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
    __optional_move_base<
        TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
        __optional_destruct_base<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>,
    >,
>;

pub type OptionalElementOfImplCorpusTypeTupleU8ElementOfImplCorpusType = optional<
    tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
    OptionalMoveBaseElementOfImplCorpusTypeTupleElementOfImplCorpusType,
>;

pub type OptionalElementOfImplCorpusTypeTupleU8U8 =
    optional<tuple_13<ElementOfImplCorpusType, u8, bool>, OptionalMoveBaseElementOfImplCorpusTypeTupleU8U8>;

pub type OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2 = optional<
    tuple::tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
    OptionalMoveBaseElementOfImplCorpusTypeTupleU8,
>;

#[cfg(feature = "unittests")]
pub type OptionalElementOfImplCorpusTypeTupleBool = optional<
    TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
    __optional_move_base<
        TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
        __optional_destruct_base<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
    >,
>;

#[cfg(feature = "unittests")]
pub type OptionalElementOfImplCorpusTypeTupleU8 = optional<
    TupleElementOfImplCorpusTypeU8,
    OptionalMoveBaseTrue<TupleElementOfImplCorpusTypeU8, __optional_copy_base<TupleElementOfImplCorpusTypeU8>>,
>;

pub type OptionalElementOfImplCorpusTypeTuple =
    optional<tuple_1_3, OptionalMoveBaseTrue<tuple_1_3, __optional_copy_base<tuple_1_3>>>;

#[cfg(feature = "unittests")]
pub type OptionalASTNodeTuple = optional<tuple::tuple<ASTNode, CopyableAny, CopyableAny>, OptionalMoveBaseASTNode>;

pub type OptionalI32TupleI32 = optional<tuple::tuple<i32, i32, tuple_1_2>, OptionalMoveBaseI32TupleTuple>;

pub type OptionalI32TupleBool = optional<
    TupleI32I32U8Allocator,
    __optional_move_base<TupleI32I32U8Allocator, __optional_destruct_base<TupleI32I32U8Allocator>>,
>;

pub type OptionalI32TupleU8 =
    optional<TupleI32I32U8, __optional_move_base<TupleI32I32U8, __optional_destruct_base<TupleI32I32U8>>>;

pub type OptionalI32Tuple = optional<tuple_1_2, OptionalMoveBaseTrue<tuple_1_2, __optional_copy_base<tuple_1_2>>>;

pub type OptionalI32Array = optional<TupleArray<array<i32, 4>>, OptionalMoveBaseI32TupleArray>;

#[cfg(feature = "unittests")]
pub type OptionalCopyableAnyListTuple =
    optional<TupleList<list<CopyableAny, allocator<CopyableAny>>>, OptionalMoveBaseCopyableAnyListTuple>;

pub type OptionalI32ListTuple = optional<TupleListList<list<i32, allocator<i32>>>, OptionalMoveBaseI32TupleList>;

#[cfg(feature = "unittests")]
pub type OptionalU8TupleList = optional<
    TupleU8ListTupleU8,
    __optional_move_base<TupleU8ListTupleU8, __optional_destruct_base<TupleU8ListTupleU8>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStringTupleList = optional<
    TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
    OptionalMoveBaseStringTuple,
>;

#[cfg(feature = "unittests")]
pub type OptionalElementOfImplCorpusTypeVariant_2 = optional<
    TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>,
    OptionalMoveBaseElementOfImplCorpusTypeVariantList_2,
>;

#[cfg(feature = "unittests")]
pub type OptionalTupleList =
    optional<TupleVariant, __optional_move_base<TupleVariant, __optional_destruct_base<TupleVariant>>>;

#[cfg(feature = "unittests")]
pub type OptionalTupleVariantVariant = optional<
    TupleList<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>,
    OptionalMoveBaseTupleVariant,
>;

#[cfg(feature = "unittests")]
pub type OptionalU8TupleList_2 =
    optional<TupleU8ListU8, __optional_move_base<TupleU8ListU8, __optional_destruct_base<TupleU8ListU8>>>;

#[cfg(feature = "unittests")]
pub type OptionalVariantList =
    optional<TupleList<list<VariantVariant, allocator<VariantVariant>>>, OptionalMoveBaseVariantList>;

#[cfg(feature = "unittests")]
pub type OptionalStringTupleCopyableAny = optional<
    TupleStringBasicStringCopyableAny,
    __optional_move_base<
        TupleStringBasicStringCopyableAny,
        __optional_destruct_base<TupleStringBasicStringCopyableAny>,
    >,
>;

#[cfg(feature = "unittests")]
pub type OptionalStringTupleString = optional<
    TupleStringBasicStringString,
    __optional_move_base<TupleStringBasicStringString, __optional_destruct_base<TupleStringBasicStringString>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStringTupleI8 = optional<
    TupleStringBasicStringI8,
    __optional_move_base<TupleStringBasicStringI8, __optional_destruct_base<TupleStringBasicStringI8>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyableAnyTupleTuple = optional<
    TupleCopyableAnyTupleCopyableAny,
    __optional_move_base<TupleCopyableAnyTupleCopyableAny, __optional_destruct_base<TupleCopyableAnyTupleCopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalU8TupleTuple =
    optional<TupleU8Tuple, __optional_move_base<TupleU8Tuple, __optional_destruct_base<TupleU8Tuple>>>;

#[cfg(feature = "unittests")]
pub type OptionalElementOfImplCorpusTypeVariantTuple = optional<
    TupleElementOfImplCorpusTypeTuple,
    OptionalMoveBaseTrue<TupleElementOfImplCorpusTypeTuple, __optional_copy_base<TupleElementOfImplCorpusTypeTuple>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalI8Tuple_2 =
    optional<TupleI8Variant, OptionalMoveBaseTrue<TupleI8Variant, __optional_copy_base<TupleI8Variant>>>;

#[cfg(feature = "unittests")]
pub type OptionalElementOfImplCorpusTypeTuple_2 = optional<
    tuple::TupleElementOfImplCorpusTypeVariant,
    OptionalMoveBaseTrue<
        tuple::TupleElementOfImplCorpusTypeVariant,
        __optional_copy_base<tuple::TupleElementOfImplCorpusTypeVariant>,
    >,
>;

#[cfg(feature = "unittests")]
pub type OptionalElementOfImplCorpusTypeVariant_3 = optional<
    TupleElementOfImplCorpusTypeVariant,
    OptionalMoveBaseTrue<
        TupleElementOfImplCorpusTypeVariant,
        __optional_copy_base<TupleElementOfImplCorpusTypeVariant>,
    >,
>;

#[cfg(feature = "unittests")]
pub type OptionalTupleVariantList_2 = optional<
    TupleElementOfImplCorpusTypeVariantList,
    __optional_move_base<
        TupleElementOfImplCorpusTypeVariantList,
        __optional_destruct_base<TupleElementOfImplCorpusTypeVariantList>,
    >,
>;

#[cfg(feature = "unittests")]
pub type OptionalElementOfImplCorpusTypeVariant_4 = optional<
    TupleElementOfImplCorpusTypeVariantVariant,
    OptionalMoveBaseTrue<
        TupleElementOfImplCorpusTypeVariantVariant,
        __optional_copy_base<TupleElementOfImplCorpusTypeVariantVariant>,
    >,
>;

#[cfg(feature = "unittests")]
pub type OptionalFlagTuple =
    optional<TupleFlagVariant, OptionalMoveBaseTrue<TupleFlagVariant, __optional_copy_base<TupleFlagVariant>>>;

#[cfg(feature = "unittests")]
pub type OptionalI32VectorTuple =
    optional<TupleI32VectorI32, __optional_move_base<TupleI32VectorI32, __optional_destruct_base<TupleI32VectorI32>>>;

#[cfg(feature = "unittests")]
pub type OptionalU8Tuple = optional<
    TupleU8ElementOfImplCorpusType,
    OptionalMoveBaseTrue<TupleU8ElementOfImplCorpusType, __optional_copy_base<TupleU8ElementOfImplCorpusType>>,
>;

pub type OptionalU32Tuple = optional<tuple_1_4, OptionalMoveBaseTrue<tuple_1_4, __optional_copy_base<tuple_1_4>>>;

#[cfg(feature = "torque_base")]
pub type OptionalUsizeTuple =
    optional<TupleUsizeString, __optional_move_base<TupleUsizeString, __optional_destruct_base<TupleUsizeString>>>;

#[cfg(feature = "v8")]
pub type OptionalObject =
    optional<TupleObjectWord32V, OptionalMoveBaseTrue<TupleObjectWord32V, __optional_copy_base<TupleObjectWord32V>>>;

#[cfg(feature = "v8")]
pub type OptionalDuration = optional<unique_ptr<Duration, default_delete<Duration>>, OptionalMoveBaseDuration>;

#[cfg(feature = "v8")]
pub type OptionalInstant = optional<unique_ptr<Instant, default_delete<Instant>>, OptionalMoveBaseInstant>;

#[cfg(feature = "v8")]
pub type OptionalParsedDate = optional<unique_ptr<ParsedDate, default_delete<ParsedDate>>, OptionalMoveBaseParsedDate>;

#[cfg(feature = "v8")]
pub type OptionalParsedDateTime =
    optional<unique_ptr<ParsedDateTime, default_delete<ParsedDateTime>>, OptionalMoveBaseParsedDateTime>;

#[cfg(feature = "v8")]
pub type OptionalParsedZonedDateTime =
    optional<unique_ptr<ParsedZonedDateTime, default_delete<ParsedZonedDateTime>>, OptionalMoveBaseParsedZonedDateTime>;

#[cfg(feature = "v8")]
pub type OptionalPlainDate = optional<unique_ptr<PlainDate, default_delete<PlainDate>>, OptionalMoveBasePlainDate>;

#[cfg(feature = "v8")]
pub type OptionalPlainDateTime =
    optional<unique_ptr<PlainDateTime, default_delete<PlainDateTime>>, OptionalMoveBasePlainDateTime>;

#[cfg(feature = "v8")]
pub type OptionalPlainMonthDay =
    optional<unique_ptr<PlainMonthDay, default_delete<PlainMonthDay>>, OptionalMoveBasePlainMonthDay>;

#[cfg(feature = "v8")]
pub type OptionalPlainTime = optional<unique_ptr<PlainTime, default_delete<PlainTime>>, OptionalMoveBasePlainTime>;

#[cfg(feature = "v8")]
pub type OptionalPlainYearMonth =
    optional<unique_ptr<PlainYearMonth, default_delete<PlainYearMonth>>, OptionalMoveBasePlainYearMonth>;

#[cfg(feature = "v8")]
pub type OptionalProvider = optional<unique_ptr<Provider, default_delete<Provider>>, OptionalMoveBaseProvider>;

#[cfg(feature = "v8")]
pub type OptionalZonedDateTime =
    optional<unique_ptr<ZonedDateTime, default_delete<ZonedDateTime>>, OptionalMoveBaseZonedDateTime>;

#[cfg(feature = "unittests")]
pub type OptionalI8Variant = optional_3<variant_3<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyableAnyVariant = optional<
    VariantCopyableAny,
    __optional_move_base<VariantCopyableAny, __optional_destruct_base<VariantCopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalElementOfImplCorpusTypeVariantI32 =
    optional_3<variant_3<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>>;

#[cfg(feature = "unittests")]
pub type OptionalElementOfImplCorpusTypeVariantI8U8 =
    optional<VariantI8TupleU8, __optional_move_base<VariantI8TupleU8, __optional_destruct_base<VariantI8TupleU8>>>;

#[cfg(feature = "unittests")]
pub type OptionalElementOfImplCorpusTypeVariantI8U16 =
    optional<VariantI8TupleU16, __optional_move_base<VariantI8TupleU16, __optional_destruct_base<VariantI8TupleU16>>>;

#[cfg(feature = "unittests")]
pub type OptionalElementOfImplCorpusTypeVariantU32 =
    optional_3<variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>>;

#[cfg(feature = "unittests")]
pub type OptionalElementOfImplCorpusTypeVariantVariant = optional<
    VariantElementOfImplCorpusType,
    __optional_move_base<VariantElementOfImplCorpusType, __optional_destruct_base<VariantElementOfImplCorpusType>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalList =
    optional<VariantVariant, __optional_move_base<VariantVariant, __optional_destruct_base<VariantVariant>>>;

#[cfg(feature = "unittests")]
pub type OptionalFlag = optional_3<variant_3<__traits_2<Flag, Flag>, UnionFlag>>;

#[cfg(feature = "torque_base")]
pub type OptionalTypeVector =
    optional<TypeVector, __optional_move_base<TypeVector, __optional_destruct_base<TypeVector>>>;

impl<T: Copy>
    optional<
        vector<T, allocator<T>>,
        __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
    >
{
    #[inline]
    pub unsafe fn destroy_3(&self) {
        self.p()
            .cast::<OptionalMoveAssignBaseFalse<
                vector<T, allocator<T>>,
                __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
            >>()
            .destroy_2();
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn from_value_3(__v: Ptr<vector<T, allocator<T>>>) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    {
        Self {
            base: OptionalMoveAssignBaseFalse::<
                vector<T, allocator<T>>,
                __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
            >::with_in_place_t_in_place_t(IN_PLACE, __v),
            _of: PhantomData,
        }
    }
}

pub type OptionalF64Vector = optional<vector<f64, allocator<f64>>, OptionalMoveBaseF64>;

pub type OptionalF32 = optional<vector<f32, allocator<f32>>, OptionalMoveBaseF32>;

#[cfg(feature = "unittests")]
pub type OptionalRegexpDFAEdge =
    optional<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>, OptionalMoveBaseRegexpDFAEdge>;

pub type OptionalI32Vector = optional<vector<i32, allocator<i32>>, OptionalMoveBaseI32Vector>;

#[cfg(feature = "v8")]
pub type OptionalFnPair = optional<VectorFn_3, __optional_move_base<VectorFn_3, __optional_destruct_base<VectorFn_3>>>;

pub type OptionalStringVector = optional<vector<string, allocator<string>>, OptionalMoveBaseStringVector>;

pub type OptionalU8Vector = optional<vector<u8, allocator<u8>>, OptionalMoveBaseU8Vector>;

pub type OptionalU32Vector = optional<vector<u32, allocator<u32>>, OptionalMoveBaseU32Vector>;

pub type OptionalUsizeVector = optional<vector<usize, allocator<usize>>, OptionalMoveBaseUsizeVector_2>;

pub type OptionalU16 = optional<vector<u16, allocator<u16>>, OptionalMoveBaseU16Vector>;

#[cfg(feature = "torque_base")]
pub type OptionalTypeConstraint =
    optional<vector<TypeConstraint, allocator<TypeConstraint>>, OptionalMoveBaseTypeConstraint>;

#[cfg(feature = "torque_base")]
pub type OptionalTypeExpression =
    optional<vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>, OptionalMoveBaseTypeExpression>;

#[cfg(feature = "v8")]
pub type OptionalOwnedRelativeTo =
    optional<OwnedRelativeTo, __optional_move_base<OwnedRelativeTo, __optional_destruct_base<OwnedRelativeTo>>>;

#[cfg(feature = "cctest")]
pub type OptionalBackupIncumbentScope = optional<
    BackupIncumbentScope,
    __optional_move_base<BackupIncumbentScope, __optional_destruct_base<BackupIncumbentScope>>,
>;

#[cfg(feature = "shell")]
pub type OptionalContextScope =
    optional<ContextScope, __optional_move_base<ContextScope, __optional_destruct_base<ContextScope>>>;

#[cfg(feature = "unittests")]
pub type OptionalIsolateWrapper =
    optional<IsolateWrapper, __optional_move_base<IsolateWrapper, __optional_destruct_base<IsolateWrapper>>>;

#[cfg(feature = "testing")]
pub type OptionalLocker = optional<Locker, __optional_move_base<Locker, __optional_destruct_base<Locker>>>;

#[cfg(feature = "v8")]
pub type OptionalMicrotasksScope =
    optional<MicrotasksScope, __optional_move_base<MicrotasksScope, __optional_destruct_base<MicrotasksScope>>>;

#[cfg(feature = "v8")]
pub type OptionalScriptOrigin =
    optional<ScriptOrigin, OptionalMoveBaseTrue<ScriptOrigin, __optional_copy_base<ScriptOrigin>>>;

pub type PlatformSharedMemoryHandle = optional_3<SharedMemoryHandle>;

#[cfg(feature = "shell")]
pub type OptionalSharedValueConveyor = optional<
    SharedValueConveyor,
    __optional_move_base<SharedValueConveyor, __optional_destruct_base<SharedValueConveyor>>,
>;

#[cfg(feature = "shell")]
pub type OptionalUtf8Value = optional<Utf8Value, __optional_move_base<Utf8Value, __optional_destruct_base<Utf8Value>>>;

#[cfg(feature = "cctest")]
pub type OptionalTryCatch = optional<TryCatch, __optional_move_base<TryCatch, __optional_destruct_base<TryCatch>>>;

#[cfg(feature = "v8")]
pub type OptionalFnFunctionRef =
    optional<FunctionRef<unsafe fn(usize, *mut ValueNode) -> ReduceResult>, OptionalMoveBaseFnFunctionRef>;

#[cfg(feature = "v8")]
pub type OptionalFnFunctionRef_2 = optional<
    FunctionRef<unsafe fn(usize, *mut ValueNode, *mut ValueNode) -> ReduceResult>,
    OptionalMoveBaseFnFunctionRef_2,
>;

pub type OptionalMutexGuard =
    optional<MutexGuard, __optional_move_base<MutexGuard, __optional_destruct_base<MutexGuard>>>;

pub type OptionalRecursiveMutexGuard = optional<
    RecursiveMutexGuard,
    __optional_move_base<RecursiveMutexGuard, __optional_destruct_base<RecursiveMutexGuard>>,
>;

#[cfg(feature = "v8")]
pub type OptionalSideEffectCheckScope = optional<
    SideEffectCheckScope,
    __optional_move_base<SideEffectCheckScope, __optional_destruct_base<SideEffectCheckScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalSweepingOnMutatorThreadForGlobalHandlesScope = optional<
    SweepingOnMutatorThreadForGlobalHandlesScope,
    __optional_move_base<
        SweepingOnMutatorThreadForGlobalHandlesScope,
        __optional_destruct_base<SweepingOnMutatorThreadForGlobalHandlesScope>,
    >,
>;

#[cfg(feature = "v8")]
pub type OptionalWeakProcessingForGlobalHandlesScope = optional<
    WeakProcessingForGlobalHandlesScope,
    __optional_move_base<
        WeakProcessingForGlobalHandlesScope,
        __optional_destruct_base<WeakProcessingForGlobalHandlesScope>,
    >,
>;

#[cfg(feature = "v8")]
pub type OptionalAllocationCounter =
    optional<AllocationCounter, __optional_move_base<AllocationCounter, __optional_destruct_base<AllocationCounter>>>;

#[cfg(feature = "v8")]
pub type OptionalAllowReindexScope =
    optional<AllowReindexScope, __optional_move_base<AllowReindexScope, __optional_destruct_base<AllowReindexScope>>>;

#[cfg(feature = "v8")]
pub type OptionalBitVector = optional<BitVector, __optional_move_base<BitVector, OptionalDestructBaseTrue<BitVector>>>;

#[cfg(feature = "v8")]
pub type OptionalCFunctionWithSignature = optional<
    CFunctionWithSignature,
    OptionalMoveBaseTrue<CFunctionWithSignature, __optional_copy_base<CFunctionWithSignature>>,
>;

#[cfg(feature = "v8")]
pub type OptionalHeritageParsingScope = optional<
    HeritageParsingScope,
    __optional_move_base<HeritageParsingScope, __optional_destruct_base<HeritageParsingScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCompactionSpace =
    optional<CompactionSpace, __optional_move_base<CompactionSpace, __optional_destruct_base<CompactionSpace>>>;

#[cfg(feature = "v8")]
pub type OptionalCpuFeatureScope =
    optional<CpuFeatureScope, __optional_move_base<CpuFeatureScope, __optional_destruct_base<CpuFeatureScope>>>;

#[cfg(feature = "v8")]
pub type OptionalDisableTemporaryObjectTracking = optional<
    DisableTemporaryObjectTracking,
    __optional_move_base<DisableTemporaryObjectTracking, __optional_destruct_base<DisableTemporaryObjectTracking>>,
>;

#[cfg(feature = "v8")]
pub type OptionalDisallowJavascriptExecution = optional<
    DisallowJavascriptExecution,
    __optional_move_base<DisallowJavascriptExecution, __optional_destruct_base<DisallowJavascriptExecution>>,
>;

#[cfg(feature = "v8")]
pub type OptionalDisallowSideEffectsInInterruptHandler = optional<
    DisallowSideEffectsInInterruptHandler,
    __optional_move_base<
        DisallowSideEffectsInInterruptHandler,
        __optional_destruct_base<DisallowSideEffectsInInterruptHandler>,
    >,
>;

#[cfg(feature = "v8")]
pub type OptionalEmbedderStackStateScope = optional<
    EmbedderStackStateScope,
    __optional_move_base<EmbedderStackStateScope, __optional_destruct_base<EmbedderStackStateScope>>,
>;

#[cfg(feature = "cctest")]
pub type OptionalEntrySourceLocation =
    optional<EntrySourceLocation, OptionalMoveBaseTrue<EntrySourceLocation, __optional_copy_base<EntrySourceLocation>>>;

#[cfg(feature = "v8")]
pub type OptionalFeedbackNexus =
    optional<FeedbackNexus, OptionalMoveBaseTrue<FeedbackNexus, __optional_copy_base<FeedbackNexus>>>;

#[cfg(feature = "v8")]
pub type OptionalGlobalSafepointScope = optional<
    GlobalSafepointScope,
    __optional_move_base<GlobalSafepointScope, __optional_destruct_base<GlobalSafepointScope>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalHandleScope =
    optional<HandleScope, __optional_move_base<HandleScope, __optional_destruct_base<HandleScope>>>;

#[cfg(feature = "v8")]
pub type OptionalHandlerTable =
    optional<HandlerTable, OptionalMoveBaseTrue<HandlerTable, __optional_copy_base<HandlerTable>>>;

#[cfg(feature = "v8")]
pub type OptionalIgnoreLocalGCRequests = optional<
    IgnoreLocalGCRequests,
    __optional_move_base<IgnoreLocalGCRequests, __optional_destruct_base<IgnoreLocalGCRequests>>,
>;

#[cfg(feature = "v8")]
pub type OptionalExceptionScope =
    optional<ExceptionScope, __optional_move_base<ExceptionScope, __optional_destruct_base<ExceptionScope>>>;

#[cfg(feature = "v8")]
pub type OptionalIsolateSafepointScope = optional<
    IsolateSafepointScope,
    __optional_move_base<IsolateSafepointScope, __optional_destruct_base<IsolateSafepointScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalLinearAreaOriginalData = optional<
    LinearAreaOriginalData,
    __optional_move_base<LinearAreaOriginalData, __optional_destruct_base<LinearAreaOriginalData>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMainAllocator =
    optional<MainAllocator, __optional_move_base<MainAllocator, __optional_destruct_base<MainAllocator>>>;

#[cfg(feature = "v8")]
pub type OptionalMarkingWorklistsLocal = optional<
    MarkingWorklistsLocal,
    __optional_move_base<MarkingWorklistsLocal, __optional_destruct_base<MarkingWorklistsLocal>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMemoryChunkAllocationResult = optional<
    MemoryChunkAllocationResult,
    __optional_move_base<MemoryChunkAllocationResult, __optional_destruct_base<MemoryChunkAllocationResult>>,
>;

#[cfg(feature = "v8")]
pub type OptionalPooledVirtualMemory = optional<
    PooledVirtualMemory,
    __optional_move_base<PooledVirtualMemory, __optional_destruct_base<PooledVirtualMemory>>,
>;

#[cfg(feature = "v8")]
pub type OptionalOFStream = optional<OFStream, __optional_move_base<OFStream, __optional_destruct_base<OFStream>>>;

#[cfg(feature = "v8")]
pub type OptionalOptionalTimedHistogramScope = optional<
    counters_scopes::OptionalTimedHistogramScope,
    __optional_move_base<
        counters_scopes::OptionalTimedHistogramScope,
        __optional_destruct_base<counters_scopes::OptionalTimedHistogramScope>,
    >,
>;

#[cfg(feature = "v8")]
pub type OptionalParkedMutexGuard =
    optional<ParkedMutexGuard, __optional_move_base<ParkedMutexGuard, __optional_destruct_base<ParkedMutexGuard>>>;

#[cfg(feature = "v8")]
pub type OptionalPendingCompilationErrorHandler = optional<
    PendingCompilationErrorHandler,
    __optional_move_base<PendingCompilationErrorHandler, __optional_destruct_base<PendingCompilationErrorHandler>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalPersistentHandlesScope = optional<
    PersistentHandlesScope,
    __optional_move_base<PersistentHandlesScope, __optional_destruct_base<PersistentHandlesScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalPooledPage =
    optional<PooledPage, __optional_move_base<PooledPage, __optional_destruct_base<PooledPage>>>;

#[cfg(feature = "v8")]
pub type OptionalPreParser = optional<PreParser, __optional_move_base<PreParser, __optional_destruct_base<PreParser>>>;

#[cfg(feature = "v8")]
pub type OptionalProfilingMigrationObserver = optional<
    ProfilingMigrationObserver,
    __optional_move_base<ProfilingMigrationObserver, __optional_destruct_base<ProfilingMigrationObserver>>,
>;

#[cfg(feature = "v8")]
pub type OptionalRwxMemoryWriteScope = optional<
    RwxMemoryWriteScope,
    __optional_move_base<RwxMemoryWriteScope, __optional_destruct_base<RwxMemoryWriteScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalSafepointScope =
    optional<SafepointScope, __optional_move_base<SafepointScope, __optional_destruct_base<SafepointScope>>>;

#[cfg(feature = "v8")]
pub type OptionalScriptDetails =
    optional<ScriptDetails, OptionalMoveBaseTrue<ScriptDetails, __optional_copy_base<ScriptDetails>>>;

#[cfg(feature = "v8")]
pub type OptionalSegmentBase = optional<
    SegmentedTableBaseSegmentBase,
    OptionalMoveBaseTrue<SegmentedTableBaseSegmentBase, __optional_copy_base<SegmentedTableBaseSegmentBase>>,
>;

#[cfg(feature = "v8")]
pub type OptionalSetCurrentIsolateScope = optional<
    SetCurrentIsolateScope,
    __optional_move_base<SetCurrentIsolateScope, __optional_destruct_base<SetCurrentIsolateScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalSharedObjectConditionalSafePublishGuard = optional<
    SharedObjectConditionalSafePublishGuard,
    __optional_move_base<
        SharedObjectConditionalSafePublishGuard,
        __optional_destruct_base<SharedObjectConditionalSafePublishGuard>,
    >,
>;

#[cfg(feature = "v8")]
pub type OptionalStdoutStream =
    optional<StdoutStream, __optional_move_base<StdoutStream, __optional_destruct_base<StdoutStream>>>;

#[cfg(feature = "v8")]
pub type OptionalSuppressDebug =
    optional<SuppressDebug, __optional_move_base<SuppressDebug, __optional_destruct_base<SuppressDebug>>>;

#[cfg(feature = "v8")]
pub type OptionalJitPageReference =
    optional<JitPageReference, __optional_move_base<JitPageReference, __optional_destruct_base<JitPageReference>>>;

#[cfg(feature = "v8")]
pub type OptionalTimedHistogramScope = optional<
    TimedHistogramScope,
    __optional_move_base<TimedHistogramScope, __optional_destruct_base<TimedHistogramScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalUnparkedScope =
    optional<UnparkedScope, __optional_move_base<UnparkedScope, __optional_destruct_base<UnparkedScope>>>;

#[cfg(feature = "v8")]
pub type OptionalVirtualMemory =
    optional<VirtualMemory, __optional_move_base<VirtualMemory, __optional_destruct_base<VirtualMemory>>>;

#[cfg(feature = "v8")]
pub type OptionalZone = optional<Zone, __optional_move_base<Zone, __optional_destruct_base<Zone>>>;

#[cfg(feature = "v8")]
pub type OptionalOpIndex = optional<
    ZoneAbslFlatHashMapInstructionSelectorSum,
    __optional_move_base<
        ZoneAbslFlatHashMapInstructionSelectorSum,
        __optional_destruct_base<ZoneAbslFlatHashMapInstructionSelectorSum>,
    >,
>;

#[cfg(feature = "v8")]
pub type OptionalVariable = optional<ZoneVector<pair<Variable, OpIndex>>, OptionalMoveBaseVariable>;

#[cfg(feature = "v8")]
pub type OptionalBytecodeOffsetIterator = optional<
    BytecodeOffsetIterator,
    __optional_move_base<BytecodeOffsetIterator, __optional_destruct_base<BytecodeOffsetIterator>>,
>;

#[cfg(feature = "v8")]
pub type OptionalBitfieldCheck =
    optional<BitfieldCheck, OptionalMoveBaseTrue<BitfieldCheck, __optional_copy_base<BitfieldCheck>>>;

#[cfg(feature = "v8")]
pub type OptionalTFDataAndPipeline =
    optional<TFDataAndPipeline, __optional_move_base<TFDataAndPipeline, __optional_destruct_base<TFDataAndPipeline>>>;

#[cfg(feature = "v8")]
pub type OptionalElementAccessInfo =
    optional<ElementAccessInfo, __optional_move_base<ElementAccessInfo, __optional_destruct_base<ElementAccessInfo>>>;

#[cfg(feature = "v8")]
pub type OptionalNodeOriginTable =
    optional<NodeOriginTable, __optional_move_base<NodeOriginTable, __optional_destruct_base<NodeOriginTable>>>;

#[cfg(feature = "v8")]
pub type OptionalPipelineState =
    optional<PipelineState, __optional_move_base<PipelineState, __optional_destruct_base<PipelineState>>>;

#[cfg(feature = "v8")]
pub type OptionalMemoryAnalyzer =
    optional<MemoryAnalyzer, __optional_move_base<MemoryAnalyzer, __optional_destruct_base<MemoryAnalyzer>>>;

#[cfg(feature = "v8")]
pub type OptionalPipelineData =
    optional<PipelineData, __optional_move_base<PipelineData, __optional_destruct_base<PipelineData>>>;

#[cfg(feature = "v8")]
pub type OptionalUseMap = optional<UseMap, __optional_move_base<UseMap, __optional_destruct_base<UseMap>>>;

#[cfg(feature = "v8")]
pub type OptionalBitfieldCheck_2 = optional<
    machine_optimization_reducer::BitfieldCheck,
    OptionalMoveBaseTrue<
        machine_optimization_reducer::BitfieldCheck,
        __optional_copy_base<machine_optimization_reducer::BitfieldCheck>,
    >,
>;

#[cfg(feature = "v8")]
pub type OptionalCodegenComponent =
    optional<CodegenComponent, __optional_move_base<CodegenComponent, __optional_destruct_base<CodegenComponent>>>;

#[cfg(feature = "v8")]
pub type OptionalGraphComponent =
    optional<GraphComponent, __optional_move_base<GraphComponent, __optional_destruct_base<GraphComponent>>>;

#[cfg(feature = "v8")]
pub type OptionalInstructionComponent = optional<
    InstructionComponent,
    __optional_move_base<InstructionComponent, __optional_destruct_base<InstructionComponent>>,
>;

#[cfg(feature = "v8")]
pub type OptionalRegisterComponent =
    optional<RegisterComponent, __optional_move_base<RegisterComponent, __optional_destruct_base<RegisterComponent>>>;

#[cfg(feature = "v8")]
pub type OptionalContextScope_2 = optional<
    BytecodeGeneratorContextScope,
    __optional_move_base<BytecodeGeneratorContextScope, __optional_destruct_base<BytecodeGeneratorContextScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCurrentScope = optional<
    BytecodeGeneratorCurrentScope,
    __optional_move_base<BytecodeGeneratorCurrentScope, __optional_destruct_base<BytecodeGeneratorCurrentScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalHoleCheckElisionScope = optional<
    HoleCheckElisionScope,
    __optional_move_base<HoleCheckElisionScope, __optional_destruct_base<HoleCheckElisionScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalLoopInvariantPropertyFilter = optional<
    LoopInvariantPropertyFilter,
    OptionalMoveBaseTrue<LoopInvariantPropertyFilter, __optional_copy_base<LoopInvariantPropertyFilter>>,
>;

#[cfg(feature = "v8")]
pub type OptionalBasicBlockRef =
    optional<BasicBlockRef, __optional_move_base<BasicBlockRef, OptionalDestructBaseTrue<BasicBlockRef>>>;

#[cfg(feature = "v8")]
pub type OptionalMaglevGraphLabellerScope = optional<
    MaglevGraphLabellerScope,
    __optional_move_base<MaglevGraphLabellerScope, __optional_destruct_base<MaglevGraphLabellerScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalLoopInfo = optional<
    MaglevLoopPeelerLoopInfo,
    __optional_move_base<MaglevLoopPeelerLoopInfo, __optional_destruct_base<MaglevLoopPeelerLoopInfo>>,
>;

#[cfg(feature = "v8")]
pub type OptionalOpProperties =
    optional<OpProperties, OptionalMoveBaseTrue<OpProperties, __optional_copy_base<OpProperties>>>;

#[cfg(feature = "unittests")]
pub type FakeH1Opt = optional_3<FakeH1>;

#[cfg(feature = "unittests")]
pub type FakeH2Opt = optional_3<FakeH2>;

#[cfg(feature = "torque_base")]
pub type OptionalAnnotationParameter = optional<
    AnnotationParameter,
    __optional_move_base<AnnotationParameter, __optional_destruct_base<AnnotationParameter>>,
>;

#[cfg(feature = "torque_base")]
pub type OptionalBitField = optional<BitField, __optional_move_base<BitField, __optional_destruct_base<BitField>>>;

#[cfg(feature = "torque_base")]
pub type OptionalCfgAssembler =
    optional<CfgAssembler, __optional_move_base<CfgAssembler, __optional_destruct_base<CfgAssembler>>>;

#[cfg(feature = "torque_base")]
pub type OptionalImplicitParameters = optional<
    ImplicitParameters,
    __optional_move_base<ImplicitParameters, __optional_destruct_base<ImplicitParameters>>,
>;

#[cfg(feature = "torque_base")]
pub type OptionalLocationReference =
    optional<LocationReference, __optional_move_base<LocationReference, __optional_destruct_base<LocationReference>>>;

#[cfg(feature = "torque_base")]
pub type OptionalNameAndType =
    optional<NameAndType, __optional_move_base<NameAndType, __optional_destruct_base<NameAndType>>>;

#[cfg(feature = "torque_base")]
pub type OptionalParseResult =
    optional<ParseResult, __optional_move_base<ParseResult, __optional_destruct_base<ParseResult>>>;

#[cfg(feature = "torque_base")]
pub type OptionalSourceFileMap =
    optional<SourceFileMap, __optional_move_base<SourceFileMap, __optional_destruct_base<SourceFileMap>>>;

#[cfg(feature = "torque_base")]
pub type MaybeSpecializationKey = optional<SpecializationKey<GenericType>, OptionalMoveBaseGenericType>;

#[cfg(feature = "torque_base")]
pub type OptionalTorqueMessage =
    optional<TorqueMessage, __optional_move_base<TorqueMessage, __optional_destruct_base<TorqueMessage>>>;

#[cfg(feature = "torque_base")]
pub type OptionalVisitResult =
    optional<VisitResult, __optional_move_base<VisitResult, __optional_destruct_base<VisitResult>>>;

#[cfg(feature = "torque_base")]
pub type OptionalIncludeGuardScope =
    optional<IncludeGuardScope, __optional_move_base<IncludeGuardScope, __optional_destruct_base<IncludeGuardScope>>>;

#[cfg(feature = "v8")]
pub type OptionalCompileLazyTimingScope = optional<
    CompileLazyTimingScope,
    __optional_move_base<CompileLazyTimingScope, __optional_destruct_base<CompileLazyTimingScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalTraceFunctionExit =
    optional<TraceFunctionExit, __optional_move_base<TraceFunctionExit, __optional_destruct_base<TraceFunctionExit>>>;

#[cfg(feature = "unittests")]
pub type OptionalCodeSpaceWriteScope = optional<
    CodeSpaceWriteScope,
    __optional_move_base<CodeSpaceWriteScope, __optional_destruct_base<CodeSpaceWriteScope>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCompilationEnv =
    optional<CompilationEnv, __optional_move_base<CompilationEnv, __optional_destruct_base<CompilationEnv>>>;

#[cfg(feature = "testing")]
pub type OptionalWasmCompilationResult = optional<
    WasmCompilationResult,
    __optional_move_base<WasmCompilationResult, __optional_destruct_base<WasmCompilationResult>>,
>;

#[cfg(feature = "v8")]
pub type OptionalGeneratorRecursionScope = optional<
    GeneratorRecursionScope,
    __optional_move_base<GeneratorRecursionScope, __optional_destruct_base<GeneratorRecursionScope>>,
>;

#[cfg(feature = "testing")]
pub type OptionalExecutionResult =
    optional<ExecutionResult, __optional_move_base<ExecutionResult, __optional_destruct_base<ExecutionResult>>>;

#[cfg(feature = "v8")]
pub type OptionalWasmModuleDecoded =
    optional<WasmModuleDecoded, OptionalMoveBaseTrue<WasmModuleDecoded, __optional_copy_base<WasmModuleDecoded>>>;

#[cfg(feature = "v8")]
pub type OptionalString16 = optional<String16, __optional_move_base<String16, __optional_destruct_base<String16>>>;

#[cfg(feature = "v8")]
pub type OptionalBinary = optional<Binary, __optional_move_base<Binary, __optional_destruct_base<Binary>>>;

impl<_Tp: Copy> optional_2<_Tp> {
    #[inline]
    pub unsafe fn new() -> Self
    where
        __optional_move_assign_base<_Tp>: New,
    {
        Self { base: <__optional_move_assign_base<_Tp> as New>::new() }
    }

    #[inline]
    pub unsafe fn from_nullopt_t(p1: nullopt_t) -> Self
    where
        __optional_move_assign_base<_Tp>: New,
    {
        Self { base: <__optional_move_assign_base<_Tp> as New>::new() }
    }

    #[inline]
    pub unsafe fn from_value(__v: _Tp) -> Self {
        Self { base: __optional_move_assign_base::with_in_place_t_and_::<_Tp>(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_value_2(__v: _Tp) -> Self {
        Self { base: __optional_move_assign_base::with_in_place_t_and_::<Ptr<_Tp>>(IN_PLACE, __v) }
    }

    /// LWG2756: conditionally explicit conversion from optional<_Up>&&
    #[inline]
    pub unsafe fn from_optional<_Up: Copy>(__v: Ptr<optional_2<_Up>>) -> Self
    where
        __optional_move_assign_base<_Tp>: New,
        __optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>>: ConstructFrom<_Up, optional_2<_Up>>,
    {
        let this = Self { base: <__optional_move_assign_base<_Tp> as New>::new() };
        <__optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>> as ConstructFrom<_Up, optional_2<_Up>>>::__construct_from(&this, __v);
        this
    }

    #[inline]
    pub unsafe fn assign(&self, p1: nullopt_t) -> Ptr<Self> {
        self.reset();
        self.p()
    }

    #[inline]
    pub unsafe fn assign_optional(&self, other: Ptr<Self>) -> Ptr<Self> {
        __optional_move_assign_base::<_Tp>::assign(self, other.cast());
        self.p()
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        __optional_move_assign_base::<_Tp>::assign_move(self, other.cast());
        self.p()
    }

    #[inline]
    pub unsafe fn emplace<_Args0: Copy>(&self, __args: Ptr<_Tp>) -> Ptr<_Tp>
    where
        Ptr<_Tp>: ConstructAtChunkSourceChunk<_Tp, _Args0, 0, 0, false>,
    {
        self.reset();
        self.__construct::<_Args0, _Tp>(*__args);
        self.__get_mut()
    }

    #[inline]
    pub unsafe fn deref(&self) -> Ptr<_Tp> {
        rt::check!(self.has_value(), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:499: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr() as *mut i8));
        self.__get()
    }

    #[inline]
    pub unsafe fn deref_mut(&self) -> Ptr<_Tp> {
        rt::check!(self.has_value(), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr() as *mut i8));
        self.__get_mut()
    }

    #[inline]
    pub unsafe fn deref_move(&self) -> Ptr<_Tp> {
        rt::check!(self.has_value(), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:509: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr() as *mut i8));
        self.__get_mut()
    }

    #[inline]
    pub unsafe fn value(&self) -> Ptr<_Tp> {
        if !self.has_value() {
            __throw_bad_optional_access_2();
        }
        self.__get()
    }

    #[inline]
    pub unsafe fn value_mut(&self) -> Ptr<_Tp> {
        if !self.has_value() {
            __throw_bad_optional_access_2();
        }
        self.__get_mut()
    }

    #[inline]
    pub unsafe fn value_move(&self) -> Ptr<_Tp> {
        if !self.has_value() {
            __throw_bad_optional_access_2();
        }
        self.__get_mut()
    }

    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.has_value() }

    #[inline]
    pub unsafe fn value_or(&self, __v: Ptr<_Tp>) -> _Tp { if self.has_value() { *self.__get() } else { *__v } }

    #[inline]
    pub unsafe fn value_or_move(&self, __v: Ptr<_Tp>) -> _Tp { if self.has_value() { *self.__get_mut() } else { *__v } }
}

impl<_Tp: Copy, T: Copy> optional<_Tp, T> {
    #[inline]
    pub unsafe fn new() -> Self
    where
        T: New_2,
    {
        Self { base: OptionalMoveAssignBaseFalse::<_Tp, T>::new(), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_nullopt_t(p1: nullopt_t) -> Self
    where
        T: New_2,
    {
        Self { base: OptionalMoveAssignBaseFalse::<_Tp, T>::new(), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_value_4(__v: _Tp) -> Self
    where
        T: NewWithInPlaceT<_Tp, Ptr<_Tp>>,
    {
        Self {
            base: OptionalMoveAssignBaseFalse::<_Tp, T>::with_in_place_t::<_Tp, Ptr<_Tp>>(IN_PLACE, __v),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn assign_optional(&self, other: Ptr<Self>) -> Ptr<Self>
    where
        OptionalCopyAssignBaseFalse<_Tp, T>: Assign,
    {
        self.p().cast::<OptionalMoveAssignBaseFalse<_Tp, T>>().assign(other.cast());
        self.p()
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self>
    where
        OptionalMoveAssignBaseFalse<_Tp, T>: AssignMove,
    {
        <OptionalMoveAssignBaseFalse<_Tp, T> as AssignMove>::assign_move(
            &self.p().cast::<OptionalMoveAssignBaseFalse<_Tp, T>>(),
            other.cast(),
        );
        self.p()
    }
}

impl<_Tp: Copy> optional_3<_Tp> {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_assign_base::new() } }

    #[inline]
    pub unsafe fn from_nullopt_t(p1: nullopt_t) -> Self { Self { base: __optional_move_assign_base::new() } }

    #[inline]
    pub unsafe fn from_value(__v: _Tp) -> Self {
        Self { base: __optional_move_assign_base::with_in_place_t_and_::<_Tp>(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_value_4(__v: Ptr<_Tp>) -> Self {
        Self { base: __optional_move_assign_base::with_in_place_t_and__3(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_value_2(__v: _Tp) -> Self {
        Self { base: __optional_move_assign_base::with_in_place_t_and_::<Ptr<_Tp>>(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_value_5(__v: u32) -> Self
    where
        _Tp: NewWithNullMaybeType<u32>,
    {
        Self { base: __optional_move_assign_base::<_Tp>::with_in_place_t_and__2::<u32>(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_value_3<T: Copy, U: Copy>(__v: T) -> Self
    where
        _Tp: small_vector::New<T, U>,
    {
        Self { base: __optional_move_assign_base::<_Tp>::with_in_place_t_and__4::<T, U>(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn assign(&self, p1: nullopt_t) -> Ptr<Self> {
        self.base.reset();
        self.p()
    }

    #[inline]
    pub unsafe fn assign_optional(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.p().cast::<__optional_move_assign_base<_Tp>>().assign(other.cast());
        self.p()
    }

    /// LWG2756
    #[inline]
    pub unsafe fn assign_value_3(&self, __v: _Tp) -> Ptr<Self>
    where
        Ptr<_Tp>: ConstructAtChunkSourceChunk<_Tp, Ptr<_Tp>, 0, 0, false>,
    {
        if self.base.has_value() {
            *self.base.__get_mut().m() = __v;
        } else {
            self.base.__construct::<Ptr<_Tp>, _Tp>(__v);
        }
        self.p()
    }

    #[inline]
    pub unsafe fn assign_value(&self, __v: _Tp) -> Ptr<Self>
    where
        Ptr<_Tp>: ConstructAtChunkSourceChunk<_Tp, _Tp, 0, 0, false>,
    {
        if self.base.has_value() {
            *self.base.__get_mut().m() = __v;
        } else {
            self.base.__construct::<_Tp, _Tp>(__v);
        }
        self.p()
    }

    #[inline]
    pub unsafe fn assign_value_4<_Up: Copy>(&self, __v: Ptr<_Tp>) -> Ptr<Self>
    where
        Ptr<_Tp>: ConstructAtChunkSourceChunk<Ptr<_Tp>, _Up, 0, 0, false>,
    {
        if self.base.has_value_2() {
            *self.base.__get_mut().m() = *__v;
        } else {
            self.base.__construct::<_Up, Ptr<_Tp>>(__v);
        }
        self.p()
    }

    #[inline]
    pub unsafe fn assign_value_2<_Up: Copy>(&self, __v: _Tp) -> Ptr<Self>
    where
        Ptr<_Tp>: ConstructAtChunkSourceChunk<_Tp, _Up, 0, 0, false>,
    {
        if self.base.has_value_2() {
            *self.base.__get_mut().m() = __v;
        } else {
            self.base.__construct::<_Up, _Tp>(__v);
        }
        self.p()
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn assign_value_move<_Up: Copy>(&self, __v: _Up) -> Ptr<Self>
    where
        _Tp: small_vector::New<_Up, String>,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<_Up, _Up, 0, 0, false>,
    {
        if self.base.has_value() {
            *self.base.__get_mut().m() = <_Tp as small_vector::New<_Up, String>>::new(__v);
        } else {
            self.base.__construct::<_Up, _Up>(__v);
        }
        self.p()
    }

    #[inline]
    pub unsafe fn emplace_2(&self) -> Ptr<_Tp>
    where
        Ptr<_Tp>: ConstructAt,
    {
        self.base.reset();
        self.base.__construct_2();
        self.base.__get_mut()
    }

    #[inline]
    pub unsafe fn emplace<_Args0: Copy, T: Copy>(&self, __args: Ptr<T>) -> Ptr<_Tp>
    where
        Ptr<_Tp>: ConstructAtChunkSourceChunk<T, _Args0, 0, 0, false>,
    {
        self.base.reset();
        self.base.__construct::<_Args0, T>(*__args);
        self.base.__get_mut()
    }

    #[inline]
    pub unsafe fn emplace_3<_Args0: Copy, _Args1: Copy, T: Copy>(
        &self,
        __args: Ptr<T>,
        __args_2: Ptr<_Args1>,
    ) -> Ptr<_Tp>
    where
        __optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>>:
            ConstructWithArgsInPlaceIndexT<T, _Args1, _Args0, _Args1>,
    {
        self.base.reset();
        <__optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>> as ConstructWithArgsInPlaceIndexT<
            T,
            _Args1,
            _Args0,
            _Args1,
        >>::__construct(&self.base, *__args, *__args_2);
        self.base.__get_mut()
    }

    #[inline]
    pub unsafe fn emplace_0<T: Copy>(&self, __args: Ptr<T>) -> Ptr<_Tp>
    where
        Ptr<_Tp>: ConstructAtChunkSourceChunk<Ptr<T>, Ptr<T>, 0, 0, false>,
    {
        self.base.reset();
        self.base.__construct::<Ptr<T>, Ptr<T>>(__args);
        self.base.__get_mut()
    }

    #[inline]
    pub unsafe fn emplace_4<_Args1: Copy, T: Copy>(&self, __args: Ptr<T>, __args_2: Ptr<_Args1>) -> Ptr<_Tp>
    where
        _Tp: NewWithObject<T, _Args1>,
    {
        self.base.reset();
        self.base.__construct_4::<T, _Args1>(*__args, *__args_2);
        self.base.__get_mut()
    }

    #[inline]
    pub unsafe fn deref(&self) -> Ptr<_Tp> {
        rt::check!(self.base.has_value(), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:499: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr() as *mut i8));
        self.base.__get()
    }

    #[inline]
    pub unsafe fn deref_2(&self) -> Ptr<_Tp> {
        rt::check!(self.base.has_value_2(), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:499: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr() as *mut i8));
        self.base.__get()
    }

    #[inline]
    pub unsafe fn deref_mut(&self) -> Ptr<_Tp> {
        rt::check!(self.base.has_value_2(), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr() as *mut i8));
        self.base.__get_mut()
    }

    #[inline]
    pub unsafe fn deref_mut_2(&self) -> Ptr<_Tp> {
        rt::check!(self.base.has_value(), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr() as *mut i8));
        self.base.__get_mut()
    }

    #[inline]
    pub unsafe fn deref_move(&self) -> Ptr<_Tp> {
        rt::check!(self.base.has_value_2(), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:509: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr() as *mut i8));
        self.base.__get_mut()
    }

    #[inline]
    pub unsafe fn deref_move_2(&self) -> Ptr<_Tp> {
        rt::check!(self.base.has_value(), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:509: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr() as *mut i8));
        self.base.__get_mut()
    }

    #[inline]
    pub unsafe fn arrow(&self) -> Ptr<_Tp> {
        rt::check!(self.base.has_value_2(), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:518: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr() as *mut i8));
        self.base.__get()
    }

    #[inline]
    pub unsafe fn arrow_2(&self) -> Ptr<_Tp> {
        rt::check!(self.base.has_value(), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:518: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr() as *mut i8));
        self.base.__get()
    }

    #[inline]
    pub unsafe fn arrow_mut_2(&self) -> Ptr<_Tp> {
        rt::check!(self.base.has_value_2(), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:523: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr() as *mut i8));
        self.base.__get_mut()
    }

    #[inline]
    pub unsafe fn arrow_mut(&self) -> Ptr<_Tp> {
        rt::check!(self.base.has_value(), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:523: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr() as *mut i8));
        self.base.__get_mut()
    }

    #[inline]
    pub unsafe fn value(&self) -> Ptr<_Tp> {
        if !self.base.has_value() {
            __throw_bad_optional_access_2();
        }
        self.base.__get()
    }

    #[inline]
    pub unsafe fn value_2(&self) -> Ptr<_Tp> {
        if !self.base.has_value_2() {
            __throw_bad_optional_access_2();
        }
        self.base.__get()
    }

    #[inline]
    pub unsafe fn value_mut(&self) -> Ptr<_Tp> {
        if !self.base.has_value() {
            __throw_bad_optional_access_2();
        }
        self.base.__get_mut()
    }

    #[inline]
    pub unsafe fn value_mut_2(&self) -> Ptr<_Tp> {
        if !self.base.has_value_2() {
            __throw_bad_optional_access_2();
        }
        self.base.__get_mut()
    }

    #[inline]
    pub unsafe fn value_move_2(&self) -> Ptr<_Tp> {
        if !self.base.has_value_2() {
            __throw_bad_optional_access_2();
        }
        self.base.__get_mut()
    }

    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.base.has_value() }

    #[inline]
    pub unsafe fn to_bool_2(&self) -> bool { self.base.has_value_2() }

    #[inline]
    pub unsafe fn to_bool_3(&self) -> bool {
        self.p().cast::<__optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>>>().has_value_2()
    }
}

impl optional_3<MemoryRegion> {
    #[inline]
    pub unsafe fn construct_from_nullopt_t(&self, p1: nullopt_t) {
        self.p().cast::<__optional_move_assign_base<MemoryRegion>>().construct();
    }

    #[inline]
    pub unsafe fn construct_from_memory_region(&self, __v: Ptr<MemoryRegion>) {
        self.p().cast::<__optional_move_assign_base<MemoryRegion>>().construct_with_in_place_t(IN_PLACE, __v);
    }

    #[inline]
    pub unsafe fn deref_mut_memory_region(&self) -> Ptr<MemoryRegion> {
        rt::check!(self.p().cast::<__optional_storage_base<MemoryRegion, OptionalDestructBaseTrue<MemoryRegion>>>().has_value_2(), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr() as *mut i8));
        self.p().cast::<__optional_storage_base<MemoryRegion, OptionalDestructBaseTrue<MemoryRegion>>>().__get_mut()
    }

    #[inline]
    pub unsafe fn arrow_mut_memory_region(&self) -> Ptr<MemoryRegion> {
        rt::check!(self.p().cast::<__optional_storage_base<MemoryRegion, OptionalDestructBaseTrue<MemoryRegion>>>().has_value_2(), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:523: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr() as *mut i8));
        self.p().cast::<__optional_storage_base<MemoryRegion, OptionalDestructBaseTrue<MemoryRegion>>>().__get_mut()
    }
}

#[cfg(feature = "v8")]
impl OptionalZone {
    #[inline]
    pub unsafe fn construct_with_in_place_t<const N: usize>(
        &self,
        p1: in_place_t,
        __args: Ptr<AccountingAllocator>,
        __args_2: Ptr<[i8; N]>,
    ) {
        self.p()
            .cast::<OptionalMoveAssignBaseZone>()
            .construct_with_in_place_t_accounting_allocator(IN_PLACE, __args, __args_2);
    }
}

impl<T: Copy> optional_2<Ptr<T>> {
    #[inline]
    pub unsafe fn from_value_ptr<U: Copy>(__v: Ptr<U>) -> Self {
        Self { base: __optional_move_assign_base::with_in_place_t_and__ptr(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn assign_value<U: Copy>(&self, __v: Ptr<U>) -> Ptr<Self>
    where
        Ptr<Ptr<T>>: ConstructAtJsonObject<Ptr<U>, Ptr<U>>,
    {
        if self.has_value() {
            *self.__get_mut().m() = __v.cast();
        } else {
            self.__construct_3::<Ptr<U>, Ptr<U>>(__v);
        }
        self.p()
    }

    #[inline]
    pub unsafe fn value_or_ptrrtcvoid(&self, __v: Ptr<Ptr<rt::c_void>>) -> Ptr<T> {
        if self.has_value() { *self.__get() } else { Ptr::null() }
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    optional<DictionaryEntry<T>, __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>>
{
    #[inline]
    pub unsafe fn from_value_dictionary_entry(__v: Ptr<DictionaryEntry<T>>) -> Self
    where
        T: NewWithZone<Ptr<T>, false, (), (), (), false>,
    {
        Self {
            base: OptionalMoveAssignBaseFalse::<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >::with_in_place_t_in_place_t_dictionary_entry(IN_PLACE, __v),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn assign_value(&self, __v: Ptr<DictionaryEntry<T>>) -> Ptr<Self>
    where
        DictionaryEntry<T>: algorithm::AssignMove,
        T: NewWithZone<Ptr<T>, false, (), (), (), false>,
    {
        if self.base.has_value() {
            <DictionaryEntry<T> as algorithm::AssignMove>::assign_move(&self.base.__get_mut(), __v);
        } else {
            self.base.__construct::<DictionaryEntry<T>, Ptr<DictionaryEntry<T>>>(__v);
        }
        self.p()
    }
}

impl<_Tp: Copy> optional<_Tp, OptionalMoveBaseTrue<_Tp, __optional_copy_base<_Tp>>> {
    #[inline]
    pub unsafe fn from_value(__v: _Tp) -> Self {
        Self { base: OptionalMoveAssignBaseFalse::with_in_place_t::<_, _Tp>(IN_PLACE, __v), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_value_2(__v: Ptr<_Tp>) -> Self {
        Self { base: OptionalMoveAssignBaseFalse::<_Tp, OptionalMoveBaseTrue<_Tp, __optional_copy_base<_Tp>>>::with_in_place_t_in_place_t(IN_PLACE, __v), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn emplace_with_arg<_Args0: Copy, T: Copy>(&self, __args: Ptr<T>) -> Ptr<_Tp>
    where
        Ptr<_Tp>: ConstructAtChunkSourceChunk<Ptr<T>, _Args0, 0, 0, false>,
    {
        self.base.reset();
        self.base.__construct::<_Args0, Ptr<T>>(__args);
        self.base.__get_mut()
    }

    #[inline]
    pub unsafe fn emplace_2(&self, __args: Ptr<_Tp>) -> Ptr<_Tp>
    where
        Ptr<_Tp>: ConstructAtChunkSourceChunk<Ptr<_Tp>, _Tp, 0, 0, false>,
    {
        self.p().cast::<OptionalDestructBaseTrue<_Tp>>().reset();
        self.p()
            .cast::<__optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>>>()
            .__construct::<_Tp, Ptr<_Tp>>(__args);
        self.p().cast::<__optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>>>().__get_mut()
    }

    #[inline]
    pub unsafe fn emplace<_Args1: Copy, const N: usize>(
        &self,
        __args: Ptr<in_place_index_t<N>>,
        __args_2: Ptr<_Args1>,
    ) -> Ptr<_Tp>
    where
        _Tp: NewWithInPlaceIndexTAndArgsI8<N, _Args1, _Args1>,
    {
        self.p().cast::<OptionalDestructBaseTrue<_Tp>>().reset();
        self.p()
            .cast::<__optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>>>()
            .__construct_move_2::<_Args1, N, _Args1>(*__args, *__args_2);
        self.p().cast::<__optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>>>().__get_mut()
    }

    #[inline]
    pub unsafe fn emplace_in_place_index_t_tuple<_Args1: Copy, const N: usize>(
        &self,
        __args: Ptr<in_place_index_t<N>>,
        __args_2: Ptr<_Args1>,
    ) -> Ptr<_Tp>
    where
        _Tp: NewWithInPlaceIndexTAndArgsI8<N, Ptr<_Args1>, _Args1>,
    {
        self.p().cast::<OptionalDestructBaseTrue<_Tp>>().reset();
        self.p()
            .cast::<__optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>>>()
            .__construct_move_2::<_Args1, N, Ptr<_Args1>>(*__args, __args_2);
        self.p().cast::<__optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>>>().__get_mut()
    }

    #[inline]
    pub unsafe fn deref_mut(&self) -> Ptr<_Tp> {
        rt::check!(self.base.has_value(), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr() as *mut i8));
        self.base.__get_mut()
    }

    #[inline]
    pub unsafe fn deref_mut_2(&self) -> Ptr<_Tp> {
        rt::check!(self.base.has_value_2(), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr() as *mut i8));
        self.base.__get_mut()
    }

    #[inline]
    pub unsafe fn deref_mut_3(&self) -> Ptr<_Tp> {
        rt::check!(self.p().cast::<__optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>>>().has_value_2(), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr() as *mut i8));
        self.p().cast::<__optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>>>().__get_mut()
    }

    #[inline]
    pub unsafe fn deref_move_2(&self) -> Ptr<_Tp> {
        rt::check!(self.base.has_value(), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:509: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr() as *mut i8));
        self.base.__get_mut()
    }

    #[inline]
    pub unsafe fn deref_move(&self) -> Ptr<_Tp> {
        rt::check!(self.base.has_value_2(), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:509: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr() as *mut i8));
        self.base.__get_mut()
    }

    #[inline]
    pub unsafe fn deref_move_3(&self) -> Ptr<_Tp> {
        rt::check!(self.p().cast::<__optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>>>().has_value_2(), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:509: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr() as *mut i8));
        self.p().cast::<__optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>>>().__get_mut()
    }

    #[inline]
    pub unsafe fn arrow_mut_2(&self) -> Ptr<_Tp> {
        rt::check!(self.base.has_value(), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:523: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr() as *mut i8));
        self.base.__get_mut()
    }

    #[inline]
    pub unsafe fn arrow_mut(&self) -> Ptr<_Tp> {
        rt::check!(self.base.has_value_2(), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:523: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr() as *mut i8));
        self.base.__get_mut()
    }

    #[inline]
    pub unsafe fn value_mut_2(&self) -> Ptr<_Tp> {
        if !self.base.has_value() {
            __throw_bad_optional_access_2();
        }
        self.base.__get_mut()
    }

    #[inline]
    pub unsafe fn value_mut(&self) -> Ptr<_Tp> {
        if !self.base.has_value_2() {
            __throw_bad_optional_access_2();
        }
        self.base.__get_mut()
    }

    #[inline]
    pub unsafe fn to_bool_2(self) -> bool { self.base.has_value() }

    #[inline]
    pub unsafe fn to_bool(&self) -> bool { self.base.has_value_2() }

    #[inline]
    pub unsafe fn to_bool_3(&self) -> bool {
        self.p().cast::<__optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>>>().has_value_2()
    }
}

impl OptionalStringBasicString {
    #[inline]
    pub unsafe fn from_value_i8<const N: usize>(__v: Ptr<[i8; N]>) -> Self {
        Self {
            base: OptionalMoveAssignBaseStringBasicString::with_in_place_t_in_place_t_i8(IN_PLACE, __v),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn from_value_3(__v: Ptr<string>) -> Self {
        Self {
            base: OptionalMoveAssignBaseStringBasicString::with_in_place_t_in_place_t(IN_PLACE, __v),
            _of: PhantomData,
        }
    }
}

impl optional_3<string_view> {
    #[inline]
    pub unsafe fn from_value_i8<const N: usize>(__v: Ptr<[i8; N]>) -> Self {
        Self { base: __optional_move_assign_base::with_in_place_t_and__i8(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn assign_value_5(&self, __v: Ptr<string>) -> Ptr<Self> {
        if self.base.has_value_2() {
            *self.base.__get_mut().m() = __v.to_basic_string_view();
        } else {
            self.base.__construct_3::<Ptr<string>, Ptr<string>>(__v);
        }
        self.p()
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    optional<
        tuple_4<T, U, V, W>,
        __optional_move_base<tuple_4<T, U, V, W>, __optional_destruct_base<tuple_4<T, U, V, W>>>,
    >
{
    #[inline]
    pub unsafe fn from_value_tuple(__v: Ptr<tuple_4<T, U, V, W>>) -> Self
    where
        TupleImplUsize_2<T, U, V, W>: NewMoveUsize,
    {
        Self {
            base: OptionalMoveAssignBaseFalse::<
                tuple_4<T, U, V, W>,
                __optional_move_base<tuple_4<T, U, V, W>, __optional_destruct_base<tuple_4<T, U, V, W>>>,
            >::with_in_place_t_in_place_t_tuple(IN_PLACE, __v),
            _of: PhantomData,
        }
    }
}

impl<T: Copy, U: Copy, V: Copy>
    optional<
        tuple::tuple<T, U, V>,
        __optional_move_base<tuple::tuple<T, U, V>, __optional_destruct_base<tuple::tuple<T, U, V>>>,
    >
{
    #[inline]
    pub unsafe fn from_value_3(__v: Ptr<tuple::tuple<T, U, V>>) -> Self
    where
        __tuple_impl_3<T, U, V>: NewCopyUsize,
    {
        Self {
            base: OptionalMoveAssignBaseFalse::<
                tuple::tuple<T, U, V>,
                __optional_move_base<tuple::tuple<T, U, V>, __optional_destruct_base<tuple::tuple<T, U, V>>>,
            >::with_in_place_t_in_place_t(IN_PLACE, __v),
            _of: PhantomData,
        }
    }
}

impl optional_2<usize> {
    #[inline]
    pub unsafe fn from_value_i32(__v: i32) -> Self {
        Self { base: __optional_move_assign_base::<usize>::with_in_place_t_and__5(IN_PLACE, __v) }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> optional<FunctionRef<T>, OptionalMoveBaseTrue<FunctionRef<T>, __optional_copy_base<FunctionRef<T>>>> {
    #[inline]
    pub unsafe fn from_value_try_reduce_array_map_closure<U: Copy>(__v: Ptr<U>) -> Self
    where
        function_ref::FunctionRef<T>: function_ref::New<U, Ptr<U>>,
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
    pub unsafe fn deref(&self) -> Ptr<FunctionRef<T>> {
        rt::check!(self.base.has_value_2(), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:499: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr() as *mut i8));
        self.base.__get()
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> optional_3<MaybeDirectHandle<T>> {
    #[inline]
    pub unsafe fn from_value_null_maybe_type(__v: NullMaybeType) -> Self {
        Self { base: __optional_move_assign_base::with_in_place_t_and__2(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_value_handle<U: Copy>(__v: Handle_2<U>) -> Self {
        Self { base: __optional_move_assign_base::with_in_place_t_and_handle(IN_PLACE, __v) }
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy> optional_3<TNode<T>> {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn from_value_checked_node<U: Copy>(__v: Ptr<CodeAssemblerCheckedNode<U, true>>) -> Self {
        Self { base: __optional_move_assign_base::with_in_place_t_and_checked_node(IN_PLACE, __v) }
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn from_value_6(__v: TNode<ReadOnly<Undefined>>) -> Self {
        Self { base: __optional_move_assign_base::<TNode<T>>::with_in_place_t_and__5(IN_PLACE, __v) }
    }
}

#[cfg(feature = "v8")]
impl optional_3<Type> {
    #[inline]
    pub unsafe fn from_value_word_type<const N: usize>(__v: Ptr<WordType<N>>) -> Self {
        Self { base: __optional_move_assign_base::with_in_place_t_and__move(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn construct_from_optional<_Up: Copy>(&self, __v: Ptr<optional_3<_Up>>)
    where
        Ptr<Type>: ConstructAtChunkSourceChunk<Ptr<_Up>, _Up, 0, 0, false>,
    {
        let made = __optional_move_assign_base::<Type>::new();
        rt::copy_bytes(
            self.p().cast::<u8>(),
            made.p().cast::<u8>(),
            offset_of!(__optional_move_assign_base<Type>, base.base.base.base.base.__engaged) + size_of::<bool>(),
        );
        self.base.__construct_from_optional::<_Up>(__v);
    }
}

#[cfg(feature = "torque_base")]
impl<T: Copy> optional<Stack<T>, __optional_move_base<Stack<T>, __optional_destruct_base<Stack<T>>>> {
    #[inline]
    pub unsafe fn from_value_stack(__v: Ptr<Stack<T>>) -> Self {
        Self { base: OptionalMoveAssignBaseFalse::with_in_place_t_in_place_t_stack(IN_PLACE, __v), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn assign_value(&self, __v: Ptr<Stack<T>>) -> Ptr<Self>
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        __exception_guard_exceptions<vector_destroy_vector<T, allocator<T>, vector<T, allocator<T>>>>: rt::Destroy,
    {
        if self.base.has_value() {
            self.base.__get_mut().assign(__v);
        } else {
            self.base.__construct_4::<Ptr<Stack<T>>, Stack<T>>(__v);
        }
        self.p()
    }
}

impl OptionalStringBasicString {
    #[inline]
    pub unsafe fn assign_move_string(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.p().cast::<OptionalMoveAssignBaseStringBasicString>().assign_move_string(other.cast());
        self.p()
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    optional<
        DictionaryEntry<vector<T, allocator<T>>>,
        __optional_move_base<
            DictionaryEntry<vector<T, allocator<T>>>,
            __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn assign_value_vector_dictionary_entry(
        &self,
        __v: Ptr<DictionaryEntry<vector<T, allocator<T>>>>,
    ) -> Ptr<Self>
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        Ptr<T>: CopyN<Ptr<T>, ()>,
    {
        if self.base.has_value() {
            self.base.__get_mut().assign(__v);
        } else {
            self.base.__construct::<Ptr<DictionaryEntry<vector<T, allocator<T>>>>, Ptr<DictionaryEntry<vector<T, allocator<T>>>>>(__v);
        }
        self.p()
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> optional<TupleV<V<T>>, OptionalMoveBaseTrue<TupleV<V<T>>, __optional_copy_base<TupleV<V<T>>>>> {
    #[inline]
    pub unsafe fn assign_value(&self, __v: Ptr<TupleV<V<T>>>) -> Ptr<Self> {
        if self.base.has_value() {
            self.base.__get_mut().assign(__v);
        } else {
            self.base.__construct::<Ptr<TupleV<V<T>>>, TupleV<V<T>>>(*__v);
        }
        self.p()
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> optional_3<InterpreterThread<T>> {
    #[inline]
    pub unsafe fn assign_value_interpreter_thread(&self, __v: Ptr<InterpreterThread<T>>) -> Ptr<Self> {
        if self.base.has_value_2() {
            self.base.__get_mut().assign(__v);
        } else {
            self.base.__construct::<Ptr<InterpreterThread<T>>, Ptr<InterpreterThread<T>>>(__v);
        }
        self.p()
    }
}

#[cfg(feature = "v8")]
impl OptionalString16 {
    #[inline]
    pub unsafe fn assign_value(&self, __v: Ptr<String16>) -> Ptr<Self> {
        if self.base.has_value() {
            self.base.__get_mut().assign(__v);
        } else {
            self.base.__construct::<Ptr<String16>, Ptr<String16>>(__v);
        }
        self.p()
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    optional<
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
        &self,
        __args: Ptr<in_place_index_t<N>>,
        __args_2: Ptr<_Args1>,
    ) -> Ptr<variant<T, __copy_constructor<T, U>>>
    where
        VisitationBase: VisitAlt<T, U, DestroyClosure<T>, Ptr<__dtor<T, U>>>,
        __base<U>: crate::lib::variant::Destroy,
        variant<T, __copy_constructor<T, U>>: NewWithInPlaceIndexTAndArgsI8<N, Ptr<_Args1>, _Args1>,
    {
        self.base.reset_2();
        self.base.__construct_move::<_Args1, N, Ptr<_Args1>>(*__args, __args_2);
        self.base.__get_mut()
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn emplace<_Args1: Copy, const N: usize>(
        &self,
        __args: Ptr<in_place_index_t<N>>,
        __args_2: Ptr<_Args1>,
    ) -> Ptr<variant<T, __copy_constructor<T, U>>>
    where
        VisitationBase: VisitAlt<T, U, DestroyClosure<T>, Ptr<__dtor<T, U>>>,
        __base<U>: crate::lib::variant::Destroy,
        variant<T, __copy_constructor<T, U>>: ConstructInPlaceIndexTCopyableAny<N, _Args1>,
    {
        self.base.reset_2();
        self.base.__construct_7::<in_place_index_t<N>, Ptr<_Args1>>(*__args, __args_2);
        self.base.__get_mut()
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    optional<
        variant<
            __traits<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                UnionAvailable<
                    __union_1<
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    0,
                >,
            >,
        >,
        __optional_move_base<
            variant<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    UnionAvailable<
                        __union_1<
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        0,
                    >,
                >,
            >,
            __optional_destruct_base<
                variant<
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        UnionAvailable<
                            __union_1<
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            0,
                        >,
                    >,
                >,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn emplace_in_place_index_t_element_of_impl_corpus_type(
        &self,
        __args: Ptr<in_place_index_t<0>>,
        __args_2: Ptr<ElementOfImplCorpusType>,
    ) -> Ptr<
        variant<
            __traits<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                UnionAvailable<
                    __union_1<
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    0,
                >,
            >,
        >,
    >
    where
        VisitationBase: VisitAlt<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                UnionAvailable<
                    __union_1<
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    0,
                >,
                DestroyClosure<
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                >,
                Ptr<
                    __dtor<
                        __traits<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        UnionAvailable<
                            __union_1<
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            0,
                        >,
                    >,
                >,
            >,
    {
        self.base.reset_2();
        self.base.__construct_move::<ElementOfImplCorpusType, 0, ElementOfImplCorpusType>(*__args, *__args_2);
        self.base.__get_mut()
    }
}

#[cfg(feature = "v8")]
impl OptionalMainAllocator {
    #[inline]
    pub unsafe fn emplace<T: Copy, U: Copy, V: Copy, W: Copy>(
        &self,
        __args: Ptr<Ptr<T>>,
        __args_2: Ptr<Ptr<U>>,
        __args_3: Ptr<V>,
    ) -> Ptr<MainAllocator>
    where
        __optional_storage_base<MainAllocator, __optional_destruct_base<MainAllocator>>:
            ConstructWithArgsIsolate<T, Ptr<U>, V, Ptr<Ptr<T>>, Ptr<W>, Ptr<V>>,
    {
        self.p().cast::<__optional_destruct_base<MainAllocator>>().reset_main_allocator();
        <__optional_storage_base<MainAllocator, __optional_destruct_base<MainAllocator>> as ConstructWithArgsIsolate<
            T,
            Ptr<U>,
            V,
            Ptr<Ptr<T>>,
            Ptr<W>,
            Ptr<V>,
        >>::__construct(
            &self.p().cast::<__optional_storage_base<MainAllocator, __optional_destruct_base<MainAllocator>>>(),
            *__args,
            *__args_2,
            *__args_3,
        );
        self.p().cast::<__optional_storage_base<MainAllocator, __optional_destruct_base<MainAllocator>>>().__get_mut()
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> optional<ZoneList<T>, __optional_move_base<ZoneList<T>, OptionalDestructBaseTrue<ZoneList<T>>>> {
    #[inline]
    pub unsafe fn emplace(&self, __args: Ptr<i32>, __args_2: Ptr<Ptr<Zone>>) -> Ptr<ZoneList<T>> {
        self.base.reset();
        self.base.__construct_4::<i32, Ptr<Zone>>(*__args, *__args_2);
        self.base.__get_mut()
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    optional<CatchScopeImpl<T>, __optional_move_base<CatchScopeImpl<T>, __optional_destruct_base<CatchScopeImpl<T>>>>
{
    #[inline]
    pub unsafe fn emplace(&self, __args: Ptr<T>, __args_2: Ptr<Ptr<Block>>) -> Ptr<CatchScopeImpl<T>>
    where
        CatchScopeImpl<T>: Destroy_2 + NewWithObject<Ptr<T>, Ptr<Block>>,
    {
        self.base.reset_2();
        self.base.__construct_6::<Ptr<T>, Ptr<Block>>(__args, *__args_2);
        self.base.__get_mut()
    }
}

#[cfg(feature = "v8")]
impl optional<SubgraphBaseLabel<MaglevSubGraphBuilder, MaglevGraphBuilder>, OptionalMoveBaseSubgraphBaseLabel> {
    #[inline]
    pub unsafe fn emplace_with_2_args(
        &self,
        __args: Ptr<Ptr<MaglevSubGraphBuilder>>,
        __args_2: Ptr<i32>,
    ) -> Ptr<SubgraphBaseLabel<MaglevSubGraphBuilder, MaglevGraphBuilder>> {
        self.base.reset_subgraph_base_label();
        self.base.__construct_8::<MaglevSubGraphBuilder, i32, SubgraphBase<MaglevSubGraphBuilder, MaglevGraphBuilder>>(
            *__args, *__args_2,
        );
        self.base.__get_mut()
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<_Up: Copy>
    optional<ZoneVector<_Up>, __optional_move_base<ZoneVector<_Up>, __optional_destruct_base<ZoneVector<_Up>>>>
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn emplace_with_il(&self, __il: initializer_list<_Up>, __args: Ptr<Ptr<Zone>>) -> Ptr<ZoneVector<_Up>>
    where
        __optional_destruct_base<ZoneVector<_Up>>: Reset<()>,
        __optional_storage_base<ZoneVector<_Up>, __optional_destruct_base<ZoneVector<_Up>>>:
            ConstructWithArgs<initializer_list<_Up>, Ptr<Zone>, Ptr<initializer_list<_Up>>, Ptr<Zone>>,
    {
        <__optional_destruct_base<ZoneVector<_Up>> as Reset<()>>::reset(&self.base);
        <__optional_storage_base<ZoneVector<_Up>, __optional_destruct_base<ZoneVector<_Up>>> as ConstructWithArgs<
            initializer_list<_Up>,
            Ptr<Zone>,
            Ptr<initializer_list<_Up>>,
            Ptr<Zone>,
        >>::__construct(&self.base, __il, *__args);
        self.base.__get_mut()
    }
}

#[cfg(feature = "torque_base")]
impl<T: Copy> optional_2<Ptr<Binding<T>>> {
    #[inline]
    pub unsafe fn swap(&self, __opt: Ptr<Self>) {
        if self.has_value() == __opt.has_value() {
            if self.has_value() {
                swap_mut::<Ptr<Binding<T>>>(self.__get_mut(), __opt.__get_mut());
            }
        } else if self.has_value() {
            __opt.__construct_3::<Ptr<Binding<T>>, Ptr<Binding<T>>>(*self.__get_mut());
            self.reset();
        } else {
            self.__construct_3::<Ptr<Binding<T>>, Ptr<Binding<T>>>(*__opt.__get_mut());
            __opt.reset();
        }
    }
}

impl<_Tp: Copy, T: Copy> optional<_Tp, __optional_move_base<_Tp, T>> {
    #[inline]
    pub unsafe fn arrow(&self) -> Ptr<_Tp>
    where
        __optional_storage_base<_Tp, T>: HasValue + Get<_Tp>,
    {
        rt::check!(<__optional_storage_base<_Tp, T> as HasValue>::has_value(&self.base, ), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:518: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr() as *mut i8));
        <__optional_storage_base<_Tp, T> as Get<_Tp>>::__get(&self.base)
    }

    #[inline]
    pub unsafe fn arrow_mut_2(&self) -> Ptr<_Tp>
    where
        __optional_storage_base<_Tp, T>: HasValue + Get_2<_Tp>,
    {
        rt::check!(<__optional_storage_base<_Tp, T> as HasValue>::has_value(&self.base, ), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:523: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr() as *mut i8));
        <__optional_storage_base<_Tp, T> as Get_2<_Tp>>::__get(&self.base)
    }

    #[inline]
    pub unsafe fn value(&self) -> Ptr<_Tp>
    where
        __optional_storage_base<_Tp, T>: HasValue + Get<_Tp>,
    {
        if !<__optional_storage_base<_Tp, T> as HasValue>::has_value(&self.base) {
            __throw_bad_optional_access_2();
        }
        <__optional_storage_base<_Tp, T> as Get<_Tp>>::__get(&self.base)
    }

    #[inline]
    pub unsafe fn value_mut(&self) -> Ptr<_Tp>
    where
        __optional_storage_base<_Tp, T>: HasValue + Get_2<_Tp>,
    {
        if !<__optional_storage_base<_Tp, T> as HasValue>::has_value(&self.base) {
            __throw_bad_optional_access_2();
        }
        <__optional_storage_base<_Tp, T> as Get_2<_Tp>>::__get(&self.base)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> optional_3<Tagged<T>> {
    #[inline]
    pub unsafe fn value_move(&self) -> Ptr<Tagged<T>> {
        if !self.base.has_value() {
            __throw_bad_optional_access_2();
        }
        self.base.__get_mut()
    }
}

impl optional_2<f64> {
    #[inline]
    pub unsafe fn value_or_2(&self, __v: Ptr<i32>) -> f64 { if self.has_value() { *self.__get() } else { *__v as f64 } }
}

impl rt::Destroy for OptionalCord {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCord) { OptionalCord::destroy(&*this) }
}

impl rt::Destroy for OptionalStringBasicString {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalStringBasicString) { OptionalStringBasicString::destroy(&*this) }
}

rt::leads!([_Tp: Copy] optional_3<_Tp> => _Tp, |this| this.arrow());

pub trait New: Sized {
    unsafe fn new() -> Self;
}

impl<_Tp: Copy> v8_maybe::New for optional_2<_Tp>
where
    __optional_move_assign_base<_Tp>: New,
{
    #[inline(always)]
    unsafe fn new() -> Self { optional_2::<_Tp>::new() }
}

impl<_Tp: Copy, T: Copy> v8_maybe::New for optional<_Tp, T>
where
    T: New_2,
{
    #[inline(always)]
    unsafe fn new() -> Self { optional::<_Tp, T>::new() }
}

impl<_Tp: Copy> v8_maybe::New for optional_3<_Tp> {
    #[inline(always)]
    unsafe fn new() -> Self { optional_3::<_Tp>::new() }
}

impl<_Tp: Copy, T: Copy> NewWithZone<nullopt_t, false, (), (), (), false> for optional<_Tp, T>
where
    T: New_2,
{
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<_Tp, T>::from_nullopt_t(p1) }
}

impl<_Tp: Copy> NewWithZone<nullopt_t, false, (), (), (), false> for optional_3<_Tp> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional_3::<_Tp>::from_nullopt_t(p1) }
}

impl<_Tp: Copy> NewWithZone<nullopt_t, false, (), (), (), false> for optional_2<_Tp>
where
    __optional_move_assign_base<_Tp>: New,
{
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional_2::<_Tp>::from_nullopt_t(p1) }
}

impl<_Tp: Copy> NewWithMakeType<_Tp> for optional_2<_Tp> {
    #[inline(always)]
    unsafe fn new(__v: _Tp) -> Self { optional_2::<_Tp>::from_value(__v) }
}

impl<_Tp: Copy> NewWithMakeType<_Tp> for optional_3<_Tp> {
    #[inline(always)]
    unsafe fn new(__v: _Tp) -> Self { optional_3::<_Tp>::from_value(__v) }
}

#[cfg(feature = "unittests")]
rt::forward!(OptionalCopyableAnyTupleCopyableAny as NewWithCopyableAny<TupleCopyableAnyCopyableAny>: new(__v: Ptr<TupleCopyableAnyCopyableAny>) -> Self = Self::from_value_copyable_any_tuple);
#[cfg(feature = "unittests")]
rt::forward!(OptionalCopyableAnyTuple as serialization_helpers::New<TupleCopyableAny>: new(__v: Ptr<TupleCopyableAny>) -> Self = Self::from_value_copyable_any_tuple);
#[cfg(feature = "unittests")]
rt::forward!(OptionalStringTupleCopyableAny as NewWithCopyableAny<TupleStringBasicStringCopyableAny>: new(__v: Ptr<TupleStringBasicStringCopyableAny>) -> Self = Self::from_value_string);
#[cfg(feature = "unittests")]
rt::forward!(OptionalStringTupleI8 as serialization_helpers::New<TupleStringBasicStringI8>: new(__v: Ptr<TupleStringBasicStringI8>) -> Self = Self::from_value_string);
#[cfg(feature = "unittests")]
rt::forward!(optional<TupleTuple<TupleCopyableAny>, OptionalMoveBaseCopyableAnyTupleTuple> as serialization_helpers::New<TupleTuple<TupleCopyableAny>>: new(__v: Ptr<TupleTuple<TupleCopyableAny>>) -> Self = Self::from_value_copyable_any_tuple_tuple);
#[cfg(feature = "v8")]
rt::forward!(optional_2<u32> as NewWithDynamicImportData<Ptr<optional_3<Unit>>, Unit, ()>: new(__v: Ptr<optional_3<Unit>>) -> Self = Self::from_unit);

pub trait ConstructFrom<T, _That>: Sized {
    unsafe fn __construct_from(&self, __opt: Ptr<_That>);
}

pub trait Reset<T>: Sized {
    unsafe fn reset(&self);
}

pub trait Reset_4: Sized {
    unsafe fn reset(&self);
}

pub trait AssignMove: Sized {
    unsafe fn assign_move(&self, __opt: Ptr<Self>) -> Ptr<Self>;
}

#[cfg(feature = "unittests")]
rt::forward!(optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry> as table_of_recent_compares::Assign<string, Ptr<DictionaryEntry<string>>>: assign(&self, __v: Ptr<DictionaryEntry<string>>) -> Ptr<optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>> = Self::assign_value_string_dictionary_entry);
#[cfg(feature = "unittests")]
rt::forward!(OptionalI32VectorDictionaryEntry as table_of_recent_compares::Assign<vector<i32, allocator<i32>>, Ptr<DictionaryEntry<vector<i32, allocator<i32>>>>>: assign(&self, __v: Ptr<DictionaryEntry<vector<i32, allocator<i32>>>>) -> Ptr<OptionalI32VectorDictionaryEntry> = Self::assign_value_vector_dictionary_entry);
#[cfg(feature = "unittests")]
rt::forward!(OptionalU16DictionaryEntry as table_of_recent_compares::Assign<vector<u16, allocator<u16>>, Ptr<DictionaryEntry<vector<u16, allocator<u16>>>>>: assign(&self, __v: Ptr<DictionaryEntry<vector<u16, allocator<u16>>>>) -> Ptr<OptionalU16DictionaryEntry> = Self::assign_value_vector_dictionary_entry);
#[cfg(feature = "unittests")]
rt::forward!(OptionalU8DictionaryEntry as table_of_recent_compares::Assign<vector<u8, allocator<u8>>, Ptr<DictionaryEntry<vector<u8, allocator<u8>>>>>: assign(&self, __v: Ptr<DictionaryEntry<vector<u8, allocator<u8>>>>) -> Ptr<OptionalU8DictionaryEntry> = Self::assign_value_u8);

pub trait Reset_2: Sized {
    unsafe fn reset(&self);
}

pub trait Reset_5: Sized {
    unsafe fn reset(&self);
}

pub trait Reset_3: Sized {
    unsafe fn reset(&self);
}

pub trait Reset_6: Sized {
    unsafe fn reset(&self);
}

pub trait Reset_7: Sized {
    unsafe fn reset(&self);
}

pub trait ConstructWithArgsInPlaceIndexT<T, U, _Args0, _Args1>: Sized {
    unsafe fn __construct(&self, __args: T, __args_2: U);
}

pub trait ConstructWithArgsIsolate<T, U, V, _Args0, _Args1, _Args2>: Sized {
    unsafe fn __construct(&self, __args: Ptr<T>, __args_2: U, __args_3: V);
}

pub trait ConstructWithArgsLocalHeap<T, U, V, W, _Args0, _Args1, _Args2, _Args3>: Sized {
    unsafe fn __construct(&self, __args: Ptr<T>, __args_2: _Args1, __args_3: V, __args_4: Ptr<W>);
}

impl<T: Copy, _Tp: Copy, _Args0: Copy, U: Copy> Emplace<T, _Tp, _Args0, U>
    for optional<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>
where
    __optional_destruct_base<_Tp>: Reset<U>,
    Ptr<_Tp>: ConstructAtChunkSourceChunk<Ptr<T>, _Args0, 0, 0, false>,
{
    #[inline(always)]
    unsafe fn emplace(&self, __args: Ptr<T>) -> Ptr<_Tp> {
        optional::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::emplace_with_arg::<_Args0, T, U>(
            self, __args,
        )
    }
}

impl<_Tp: Copy> Emplace<_Tp, _Tp, _Tp, ()> for optional<_Tp, OptionalMoveBaseTrue<_Tp, __optional_copy_base<_Tp>>>
where
    Ptr<_Tp>: ConstructAtChunkSourceChunk<Ptr<_Tp>, _Tp, 0, 0, false>,
{
    #[inline(always)]
    unsafe fn emplace(&self, __args: Ptr<_Tp>) -> Ptr<_Tp> {
        optional::<_Tp, OptionalMoveBaseTrue<_Tp, __optional_copy_base<_Tp>>>::emplace_2(self, __args)
    }
}

pub trait ConstructWithArgs<T, U, _Args0, _Args1>: Sized {
    unsafe fn __construct(&self, __args: T, __args_2: U);
}

#[cfg(feature = "v8")]
rt::forward!(OptionalSegmentedTableSegmentFreelistHead as Deref<PairSegmentedTableSegment>: deref(&self) -> Ptr<PairSegmentedTableSegment> = Self::deref_mut);
#[cfg(feature = "v8")]
rt::forward!(optional<pair<ModuleTypeIndex, u32>, OptionalMoveBaseModuleTypeIndex> as Deref<pair<ModuleTypeIndex, u32>>: deref(&self) -> Ptr<pair<ModuleTypeIndex, u32>> = Self::deref_mut);
#[cfg(feature = "unittests")]
rt::forward!(OptionalBool as Deref<TupleBool>: deref(&self) -> Ptr<TupleBool> = Self::deref_mut);
#[cfg(feature = "unittests")]
rt::forward!(OptionalI8Tuple as Deref<TupleI8>: deref(&self) -> Ptr<TupleI8> = Self::deref_mut);
#[cfg(feature = "unittests")]
rt::forward!(OptionalF64Tuple as Deref<TupleF64>: deref(&self) -> Ptr<TupleF64> = Self::deref_mut);
rt::forward!(OptionalElementOfImplCorpusTypeTuple as Deref<tuple_1_3>: deref(&self) -> Ptr<tuple_1_3> = Self::deref_mut);
rt::forward!(OptionalI32TupleI32 as Deref<tuple::tuple<i32, i32, tuple_1_2>>: deref(&self) -> Ptr<tuple::tuple<i32, i32, tuple_1_2>> = Self::deref_mut);
rt::forward!(OptionalI32Tuple as Deref<tuple_1_2>: deref(&self) -> Ptr<tuple_1_2> = Self::deref_mut);
rt::forward!(optional<TupleTuple<tuple_1_3>, OptionalMoveBaseElementOfImplCorpusTypeTuple> as Deref<TupleTuple<tuple_1_3>>: deref(&self) -> Ptr<TupleTuple<tuple_1_3>> = Self::deref_mut);
#[cfg(feature = "unittests")]
rt::forward!(OptionalFlagTuple as Deref<TupleFlagVariant>: deref(&self) -> Ptr<TupleFlagVariant> = Self::deref_mut);
rt::forward!(OptionalU32Tuple as Deref<tuple_1_4>: deref(&self) -> Ptr<tuple_1_4> = Self::deref_mut);

#[cfg(feature = "v8")]
impl<T: Copy> Deref<TupleV<V<T>>>
    for optional<TupleV<V<T>>, OptionalMoveBaseTrue<TupleV<V<T>>, __optional_copy_base<TupleV<V<T>>>>>
{
    #[inline(always)]
    unsafe fn deref(&self) -> Ptr<TupleV<V<T>>> {
        optional::<TupleV<V<T>>, OptionalMoveBaseTrue<TupleV<V<T>>, __optional_copy_base<TupleV<V<T>>>>>::deref_mut(
            self,
        )
    }
}

#[cfg(feature = "v8")]
rt::forward!(OptionalObject as Deref<TupleObjectWord32V>: deref(&self) -> Ptr<TupleObjectWord32V> = Self::deref_mut);
#[cfg(feature = "v8")]
rt::forward!(OptionalSegmentBase as Deref<SegmentedTableBaseSegmentBase>: deref(&self) -> Ptr<SegmentedTableBaseSegmentBase> = Self::deref_mut);
#[cfg(feature = "v8")]
rt::forward!(optional<pair<UseInterval, UseInterval>, OptionalMoveBaseUseInterval> as Deref<pair<UseInterval, UseInterval>>: deref(&self) -> Ptr<pair<UseInterval, UseInterval>> = Self::deref_mut_2);
rt::forward!(OptionalElementOfImplCorpusTypeTupleU8ElementOfImplCorpusType as Deref<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>: deref(&self) -> Ptr<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>> = Self::deref_mut_2);

impl<T: Copy, U: Copy> Deref<tuple::tuple<T, ElementOfImplCorpusType, U>>
    for optional<
        tuple::tuple<T, ElementOfImplCorpusType, U>,
        OptionalMoveBaseTrue<
            tuple::tuple<T, ElementOfImplCorpusType, U>,
            __optional_copy_base<tuple::tuple<T, ElementOfImplCorpusType, U>>,
        >,
    >
{
    #[inline(always)]
    unsafe fn deref(&self) -> Ptr<tuple::tuple<T, ElementOfImplCorpusType, U>> {
        optional::<
            tuple::tuple<T, ElementOfImplCorpusType, U>,
            OptionalMoveBaseTrue<
                tuple::tuple<T, ElementOfImplCorpusType, U>,
                __optional_copy_base<tuple::tuple<T, ElementOfImplCorpusType, U>>,
            >,
        >::deref_mut_2(self)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(OptionalElementOfImplCorpusTypeTupleU8 as Deref<TupleElementOfImplCorpusTypeU8>: deref(&self) -> Ptr<TupleElementOfImplCorpusTypeU8> = Self::deref_mut_2);
rt::forward!(OptionalI32Array as Deref<TupleArray<array<i32, 4>>>: deref(&self) -> Ptr<TupleArray<array<i32, 4>>> = Self::deref_mut_2);
#[cfg(feature = "unittests")]
rt::forward!(OptionalI8Tuple_2 as Deref<TupleI8Variant>: deref(&self) -> Ptr<TupleI8Variant> = Self::deref_mut_2);
#[cfg(feature = "unittests")]
rt::forward!(OptionalElementOfImplCorpusTypeVariant_3 as Deref<TupleElementOfImplCorpusTypeVariant>: deref(&self) -> Ptr<TupleElementOfImplCorpusTypeVariant> = Self::deref_mut_2);
#[cfg(feature = "unittests")]
rt::forward!(OptionalU8Tuple as Deref<TupleU8ElementOfImplCorpusType>: deref(&self) -> Ptr<TupleU8ElementOfImplCorpusType> = Self::deref_mut_2);
#[cfg(feature = "unittests")]
rt::forward!(optional<variant_2<8, CopyAssignmentElementOfImplCorpusType>, OptionalMoveBaseElementOfImplCorpusTypeVariant> as Deref<variant_2<8, CopyAssignmentElementOfImplCorpusType>>: deref(&self) -> Ptr<variant_2<8, CopyAssignmentElementOfImplCorpusType>> = Self::deref_mut_2);
#[cfg(feature = "v8")]
rt::forward!(OptionalBitfieldCheck as Deref<BitfieldCheck>: deref(&self) -> Ptr<BitfieldCheck> = Self::deref_mut_2);
#[cfg(feature = "v8")]
rt::forward!(OptionalBitfieldCheck_2 as Deref<machine_optimization_reducer::BitfieldCheck>: deref(&self) -> Ptr<machine_optimization_reducer::BitfieldCheck> = Self::deref_mut_2);
rt::forward!(OptionalElementOfImplCorpusTypeTupleU8U8 as Deref<tuple_13<ElementOfImplCorpusType, u8, bool>>: deref(&self) -> Ptr<tuple_13<ElementOfImplCorpusType, u8, bool>> = Self::deref_mut_3);
#[cfg(feature = "unittests")]
rt::forward!(OptionalElementOfImplCorpusTypeVariantTuple as Deref<TupleElementOfImplCorpusTypeTuple>: deref(&self) -> Ptr<TupleElementOfImplCorpusTypeTuple> = Self::deref_mut_3);
#[cfg(feature = "unittests")]
rt::forward!(OptionalElementOfImplCorpusTypeVariant_4 as Deref<TupleElementOfImplCorpusTypeVariantVariant>: deref(&self) -> Ptr<TupleElementOfImplCorpusTypeVariantVariant> = Self::deref_mut_3);
#[cfg(feature = "unittests")]
rt::forward!(optional<variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>, OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType> as Deref<variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>>: deref(&self) -> Ptr<variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>> = Self::deref_mut_3);
#[cfg(feature = "unittests")]
rt::forward!(optional<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>, OptionalMoveBaseElementOfImplCorpusTypeVariantVariant> as Deref<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>>: deref(&self) -> Ptr<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>> = Self::deref_mut_3);
#[cfg(feature = "unittests")]
rt::forward!(OptionalCopyableAny as Deref_2<CopyableAny>: deref(&self) -> Ptr<CopyableAny> = Self::deref_move);
#[cfg(feature = "unittests")]
rt::forward!(OptionalASTNode as Deref_2<ASTNode>: deref(&self) -> Ptr<ASTNode> = Self::deref_move);

impl<T: Copy> Deref_2<list<T, allocator<T>>>
    for optional<
        list<T, allocator<T>>,
        __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
    >
{
    #[inline(always)]
    unsafe fn deref(&self) -> Ptr<list<T, allocator<T>>> {
        optional::<
            list<T, allocator<T>>,
            __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
        >::deref_move(self)
    }
}

#[cfg(feature = "v8")]
rt::forward!(optional<shared_ptr<WasmWrapperHandle>, OptionalMoveBaseWasmWrapperHandle> as Deref_2<shared_ptr<WasmWrapperHandle>>: deref(&self) -> Ptr<shared_ptr<WasmWrapperHandle>> = Self::deref_move);

impl Deref_2<string> for OptionalStringBasicString {
    #[inline(always)]
    unsafe fn deref(&self) -> Ptr<string> { OptionalStringBasicString::deref_move(self) }
}

#[cfg(feature = "unittests")]
rt::forward!(OptionalCopyableAnyTupleCopyableAnyCopyableAny_2 as Deref_2<tuple::tuple<CopyableAny, CopyableAny, CopyableAny>>: deref(&self) -> Ptr<tuple::tuple<CopyableAny, CopyableAny, CopyableAny>> = Self::deref_move);
#[cfg(feature = "unittests")]
rt::forward!(OptionalCopyableAnyTupleCopyableAny as Deref_2<TupleCopyableAnyCopyableAny>: deref(&self) -> Ptr<TupleCopyableAnyCopyableAny> = Self::deref_move);
#[cfg(feature = "unittests")]
rt::forward!(OptionalCopyableAnyTuple as Deref_2<TupleCopyableAny>: deref(&self) -> Ptr<TupleCopyableAny> = Self::deref_move);
#[cfg(feature = "unittests")]
rt::forward!(OptionalElementOfImplCorpusTypeTupleCopyableAny as Deref_2<tuple::tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>>: deref(&self) -> Ptr<tuple::tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>> = Self::deref_move);
#[cfg(feature = "unittests")]
rt::forward!(OptionalElementOfImplCorpusTypeTupleCopyableAny_2 as Deref_2<TupleElementOfImplCorpusTypeCopyableAny>: deref(&self) -> Ptr<TupleElementOfImplCorpusTypeCopyableAny> = Self::deref_move);
#[cfg(feature = "unittests")]
rt::forward!(OptionalElementOfImplCorpusTypeTupleCopyableAny_3 as Deref_2<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>>: deref(&self) -> Ptr<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>> = Self::deref_move);
rt::forward!(OptionalI32TupleBool as Deref_2<TupleI32I32U8Allocator>: deref(&self) -> Ptr<TupleI32I32U8Allocator> = Self::deref_move);
rt::forward!(OptionalI32TupleU8 as Deref_2<TupleI32I32U8>: deref(&self) -> Ptr<TupleI32I32U8> = Self::deref_move);

impl<T: Copy> Deref_2<TupleList<list<T, allocator<T>>>>
    for optional<
        TupleList<list<T, allocator<T>>>,
        __optional_move_base<
            TupleList<list<T, allocator<T>>>,
            __optional_destruct_base<TupleList<list<T, allocator<T>>>>,
        >,
    >
{
    #[inline(always)]
    unsafe fn deref(&self) -> Ptr<TupleList<list<T, allocator<T>>>> {
        optional::<
            TupleList<list<T, allocator<T>>>,
            __optional_move_base<
                TupleList<list<T, allocator<T>>>,
                __optional_destruct_base<TupleList<list<T, allocator<T>>>>,
            >,
        >::deref_move(self)
    }
}

impl<T: Copy> Deref_2<TupleListList<list<T, allocator<T>>>>
    for optional<
        TupleListList<list<T, allocator<T>>>,
        __optional_move_base<
            TupleListList<list<T, allocator<T>>>,
            __optional_destruct_base<TupleListList<list<T, allocator<T>>>>,
        >,
    >
{
    #[inline(always)]
    unsafe fn deref(&self) -> Ptr<TupleListList<list<T, allocator<T>>>> {
        optional::<
            TupleListList<list<T, allocator<T>>>,
            __optional_move_base<
                TupleListList<list<T, allocator<T>>>,
                __optional_destruct_base<TupleListList<list<T, allocator<T>>>>,
            >,
        >::deref_move(self)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(OptionalTupleList as Deref_2<TupleVariant>: deref(&self) -> Ptr<TupleVariant> = Self::deref_move);
#[cfg(feature = "unittests")]
rt::forward!(OptionalStringTupleCopyableAny as Deref_2<TupleStringBasicStringCopyableAny>: deref(&self) -> Ptr<TupleStringBasicStringCopyableAny> = Self::deref_move);
#[cfg(feature = "unittests")]
rt::forward!(OptionalStringTupleString as Deref_2<TupleStringBasicStringString>: deref(&self) -> Ptr<TupleStringBasicStringString> = Self::deref_move);
#[cfg(feature = "unittests")]
rt::forward!(OptionalStringTupleI8 as Deref_2<TupleStringBasicStringI8>: deref(&self) -> Ptr<TupleStringBasicStringI8> = Self::deref_move);
#[cfg(feature = "unittests")]
rt::forward!(optional<TupleTuple<TupleCopyableAny>, OptionalMoveBaseCopyableAnyTupleTuple> as Deref_2<TupleTuple<TupleCopyableAny>>: deref(&self) -> Ptr<TupleTuple<TupleCopyableAny>> = Self::deref_move);
#[cfg(feature = "unittests")]
rt::forward!(OptionalI32VectorTuple as Deref_2<TupleI32VectorI32>: deref(&self) -> Ptr<TupleI32VectorI32> = Self::deref_move);
#[cfg(feature = "torque_base")]
rt::forward!(OptionalUsizeTuple as Deref_2<TupleUsizeString>: deref(&self) -> Ptr<TupleUsizeString> = Self::deref_move);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> Deref_2<variant<T, __copy_constructor<T, U>>>
    for optional<
        variant<T, __copy_constructor<T, U>>,
        __optional_move_base<
            variant<T, __copy_constructor<T, U>>,
            __optional_destruct_base<variant<T, __copy_constructor<T, U>>>,
        >,
    >
{
    #[inline(always)]
    unsafe fn deref(&self) -> Ptr<variant<T, __copy_constructor<T, U>>> {
        optional::<
            variant<T, __copy_constructor<T, U>>,
            __optional_move_base<
                variant<T, __copy_constructor<T, U>>,
                __optional_destruct_base<variant<T, __copy_constructor<T, U>>>,
            >,
        >::deref_move(self)
    }
}

impl<T: Copy> Deref_2<vector<T, allocator<T>>>
    for optional<
        vector<T, allocator<T>>,
        __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
    >
{
    #[inline(always)]
    unsafe fn deref(&self) -> Ptr<vector<T, allocator<T>>> {
        optional::<
            vector<T, allocator<T>>,
            __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
        >::deref_move(self)
    }
}

#[cfg(feature = "v8")]
rt::forward!(optional<PendingSplice<MaglevGraphOptimizer>, OptionalMoveBasePendingSplice_2> as Deref_2<PendingSplice<MaglevGraphOptimizer>>: deref(&self) -> Ptr<PendingSplice<MaglevGraphOptimizer>> = Self::deref_move);
#[cfg(feature = "torque_base")]
rt::forward!(OptionalParseResult as Deref_2<ParseResult>: deref(&self) -> Ptr<ParseResult> = Self::deref_move);
#[cfg(feature = "torque_base")]
rt::forward!(optional<Stack<string>, OptionalMoveBaseStringStack> as Deref_2<Stack<string>>: deref(&self) -> Ptr<Stack<string>> = Self::deref_move);
#[cfg(feature = "unittests")]
rt::forward!(OptionalBool as container_of_impl::Deref<TupleBool>: deref(&self) -> Ptr<TupleBool> = Self::deref_move_2);
#[cfg(feature = "unittests")]
rt::forward!(OptionalI8Tuple as container_of_impl::Deref<TupleI8>: deref(&self) -> Ptr<TupleI8> = Self::deref_move_2);
#[cfg(feature = "unittests")]
rt::forward!(OptionalF64Tuple as container_of_impl::Deref<TupleF64>: deref(&self) -> Ptr<TupleF64> = Self::deref_move_2);
#[cfg(feature = "unittests")]
rt::forward!(OptionalElementOfImplCorpusTypeTuple as container_of_impl::Deref<tuple_1_3>: deref(&self) -> Ptr<tuple_1_3> = Self::deref_move_2);
#[cfg(feature = "unittests")]
rt::forward!(OptionalI32TupleI32 as container_of_impl::Deref<tuple::tuple<i32, i32, tuple_1_2>>: deref(&self) -> Ptr<tuple::tuple<i32, i32, tuple_1_2>> = Self::deref_move_2);
#[cfg(feature = "unittests")]
rt::forward!(OptionalI32Tuple as container_of_impl::Deref<tuple_1_2>: deref(&self) -> Ptr<tuple_1_2> = Self::deref_move_2);
#[cfg(feature = "unittests")]
rt::forward!(optional<TupleTuple<tuple_1_3>, OptionalMoveBaseElementOfImplCorpusTypeTuple> as container_of_impl::Deref<TupleTuple<tuple_1_3>>: deref(&self) -> Ptr<TupleTuple<tuple_1_3>> = Self::deref_move_2);
#[cfg(feature = "unittests")]
rt::forward!(OptionalFlagTuple as container_of_impl::Deref<TupleFlagVariant>: deref(&self) -> Ptr<TupleFlagVariant> = Self::deref_move_2);
#[cfg(feature = "unittests")]
rt::forward!(OptionalU32Tuple as container_of_impl::Deref<tuple_1_4>: deref(&self) -> Ptr<tuple_1_4> = Self::deref_move_2);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy> Deref_2<tuple_4<T, CopyableAny, U, V>>
    for optional<
        tuple_4<T, CopyableAny, U, V>,
        __optional_move_base<tuple_4<T, CopyableAny, U, V>, __optional_destruct_base<tuple_4<T, CopyableAny, U, V>>>,
    >
{
    #[inline(always)]
    unsafe fn deref(&self) -> Ptr<tuple_4<T, CopyableAny, U, V>> {
        optional::<
            tuple_4<T, CopyableAny, U, V>,
            __optional_move_base<
                tuple_4<T, CopyableAny, U, V>,
                __optional_destruct_base<tuple_4<T, CopyableAny, U, V>>,
            >,
        >::deref_move_2(self)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType as Deref_2<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>: deref(&self) -> Ptr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny> = Self::deref_move_2);
#[cfg(feature = "unittests")]
rt::forward!(OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple as Deref_2<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>: deref(&self) -> Ptr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2> = Self::deref_move_2);
#[cfg(feature = "unittests")]
rt::forward!(OptionalElementOfImplCorpusTypeTupleBool as Deref_2<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>: deref(&self) -> Ptr<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny> = Self::deref_move_2);
#[cfg(feature = "unittests")]
rt::forward!(OptionalASTNodeTuple as Deref_2<tuple::tuple<ASTNode, CopyableAny, CopyableAny>>: deref(&self) -> Ptr<tuple::tuple<ASTNode, CopyableAny, CopyableAny>> = Self::deref_move_2);
#[cfg(feature = "unittests")]
rt::forward!(OptionalU8TupleList as Deref_2<TupleU8ListTupleU8>: deref(&self) -> Ptr<TupleU8ListTupleU8> = Self::deref_move_2);
#[cfg(feature = "unittests")]
rt::forward!(OptionalU8TupleList_2 as Deref_2<TupleU8ListU8>: deref(&self) -> Ptr<TupleU8ListU8> = Self::deref_move_2);
#[cfg(feature = "unittests")]
rt::forward!(OptionalU8TupleTuple as Deref_2<TupleU8Tuple>: deref(&self) -> Ptr<TupleU8Tuple> = Self::deref_move_2);
#[cfg(feature = "unittests")]
rt::forward!(OptionalTupleVariantList_2 as Deref_2<TupleElementOfImplCorpusTypeVariantList>: deref(&self) -> Ptr<TupleElementOfImplCorpusTypeVariantList> = Self::deref_move_2);
#[cfg(feature = "unittests")]
rt::forward!(OptionalElementOfImplCorpusTypeVariantVariant as Deref_2<VariantElementOfImplCorpusType>: deref(&self) -> Ptr<VariantElementOfImplCorpusType> = Self::deref_move_2);
#[cfg(feature = "unittests")]
rt::forward!(OptionalElementOfImplCorpusTypeTupleU8ElementOfImplCorpusType as container_of_impl::Deref<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>: deref(&self) -> Ptr<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>> = Self::deref_move);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> container_of_impl::Deref<tuple::tuple<T, ElementOfImplCorpusType, U>>
    for optional<
        tuple::tuple<T, ElementOfImplCorpusType, U>,
        OptionalMoveBaseTrue<
            tuple::tuple<T, ElementOfImplCorpusType, U>,
            __optional_copy_base<tuple::tuple<T, ElementOfImplCorpusType, U>>,
        >,
    >
{
    #[inline(always)]
    unsafe fn deref(&self) -> Ptr<tuple::tuple<T, ElementOfImplCorpusType, U>> {
        optional::<
            tuple::tuple<T, ElementOfImplCorpusType, U>,
            OptionalMoveBaseTrue<
                tuple::tuple<T, ElementOfImplCorpusType, U>,
                __optional_copy_base<tuple::tuple<T, ElementOfImplCorpusType, U>>,
            >,
        >::deref_move(self)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(OptionalElementOfImplCorpusTypeTupleU8 as container_of_impl::Deref<TupleElementOfImplCorpusTypeU8>: deref(&self) -> Ptr<TupleElementOfImplCorpusTypeU8> = Self::deref_move);
#[cfg(feature = "unittests")]
rt::forward!(OptionalI32Array as container_of_impl::Deref<TupleArray<array<i32, 4>>>: deref(&self) -> Ptr<TupleArray<array<i32, 4>>> = Self::deref_move);
#[cfg(feature = "unittests")]
rt::forward!(OptionalI8Tuple_2 as container_of_impl::Deref<TupleI8Variant>: deref(&self) -> Ptr<TupleI8Variant> = Self::deref_move);
#[cfg(feature = "unittests")]
rt::forward!(OptionalElementOfImplCorpusTypeVariant_3 as container_of_impl::Deref<TupleElementOfImplCorpusTypeVariant>: deref(&self) -> Ptr<TupleElementOfImplCorpusTypeVariant> = Self::deref_move);
#[cfg(feature = "unittests")]
rt::forward!(OptionalU8Tuple as container_of_impl::Deref<TupleU8ElementOfImplCorpusType>: deref(&self) -> Ptr<TupleU8ElementOfImplCorpusType> = Self::deref_move);
#[cfg(feature = "unittests")]
rt::forward!(optional<variant_2<8, CopyAssignmentElementOfImplCorpusType>, OptionalMoveBaseElementOfImplCorpusTypeVariant> as container_of_impl::Deref<variant_2<8, CopyAssignmentElementOfImplCorpusType>>: deref(&self) -> Ptr<variant_2<8, CopyAssignmentElementOfImplCorpusType>> = Self::deref_move);
#[cfg(feature = "unittests")]
rt::forward!(OptionalElementOfImplCorpusTypeTupleU8U8 as container_of_impl::Deref<tuple_13<ElementOfImplCorpusType, u8, bool>>: deref(&self) -> Ptr<tuple_13<ElementOfImplCorpusType, u8, bool>> = Self::deref_move_3);
#[cfg(feature = "unittests")]
rt::forward!(OptionalElementOfImplCorpusTypeVariantTuple as container_of_impl::Deref<TupleElementOfImplCorpusTypeTuple>: deref(&self) -> Ptr<TupleElementOfImplCorpusTypeTuple> = Self::deref_move_3);
#[cfg(feature = "unittests")]
rt::forward!(OptionalElementOfImplCorpusTypeVariant_4 as container_of_impl::Deref<TupleElementOfImplCorpusTypeVariantVariant>: deref(&self) -> Ptr<TupleElementOfImplCorpusTypeVariantVariant> = Self::deref_move_3);
#[cfg(feature = "unittests")]
rt::forward!(optional<variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>, OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType> as container_of_impl::Deref<variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>>: deref(&self) -> Ptr<variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>> = Self::deref_move_3);
#[cfg(feature = "unittests")]
rt::forward!(optional<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>, OptionalMoveBaseElementOfImplCorpusTypeVariantVariant> as container_of_impl::Deref<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>>: deref(&self) -> Ptr<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>> = Self::deref_move_3);

pub trait HasValue: Sized {
    unsafe fn has_value(&self) -> bool;
}

pub trait Get<_Tp>: Sized {
    unsafe fn __get(&self) -> Ptr<_Tp>;
}

pub trait Get_2<_Tp>: Sized {
    unsafe fn __get(&self) -> Ptr<_Tp>;
}

#[cfg(feature = "v8")]
rt::forward!(OptionalSweptPageState as ToBool: to_bool(&self) -> bool = Self::to_bool_2);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy> ToBool
    for optional<
        tuple_4<T, CopyableAny, U, V>,
        __optional_move_base<tuple_4<T, CopyableAny, U, V>, __optional_destruct_base<tuple_4<T, CopyableAny, U, V>>>,
    >
{
    #[inline(always)]
    unsafe fn to_bool(&self) -> bool {
        optional::<
            tuple_4<T, CopyableAny, U, V>,
            __optional_move_base<
                tuple_4<T, CopyableAny, U, V>,
                __optional_destruct_base<tuple_4<T, CopyableAny, U, V>>,
            >,
        >::to_bool_2(self)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType as ToBool: to_bool(&self) -> bool = Self::to_bool_2);
#[cfg(feature = "unittests")]
rt::forward!(OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple as ToBool: to_bool(&self) -> bool = Self::to_bool_2);
#[cfg(feature = "unittests")]
rt::forward!(OptionalElementOfImplCorpusTypeTupleBool as ToBool: to_bool(&self) -> bool = Self::to_bool_2);
#[cfg(feature = "unittests")]
rt::forward!(OptionalASTNodeTuple as ToBool: to_bool(&self) -> bool = Self::to_bool_2);
#[cfg(feature = "unittests")]
rt::forward!(OptionalU8TupleList as ToBool: to_bool(&self) -> bool = Self::to_bool_2);
#[cfg(feature = "unittests")]
rt::forward!(OptionalU8TupleList_2 as ToBool: to_bool(&self) -> bool = Self::to_bool_2);
#[cfg(feature = "unittests")]
rt::forward!(OptionalU8TupleTuple as ToBool: to_bool(&self) -> bool = Self::to_bool_2);
#[cfg(feature = "unittests")]
rt::forward!(OptionalTupleVariantList_2 as ToBool: to_bool(&self) -> bool = Self::to_bool_2);
#[cfg(feature = "unittests")]
rt::forward!(OptionalElementOfImplCorpusTypeVariantVariant as ToBool: to_bool(&self) -> bool = Self::to_bool_2);
#[cfg(feature = "v8")]
rt::forward!(OptionalMainAllocator as ToBool: to_bool(&self) -> bool = Self::to_bool_2);
#[cfg(feature = "v8")]
rt::forward!(OptionalMarkingWorklistsLocal as ToBool: to_bool(&self) -> bool = Self::to_bool_2);
#[cfg(feature = "v8")]
rt::forward!(OptionalMemoryChunkAllocationResult as ToBool: to_bool(&self) -> bool = Self::to_bool_2);
#[cfg(feature = "v8")]
rt::forward!(OptionalLoopInfo as ToBool: to_bool(&self) -> bool = Self::to_bool_2);
#[cfg(feature = "torque_base")]
rt::forward!(OptionalLocationReference as ToBool: to_bool(&self) -> bool = Self::to_bool_2);
#[cfg(feature = "v8")]
rt::forward!(OptionalCheckedAllocationSampler as ToBool: to_bool(&self) -> bool = Self::to_bool);
#[cfg(feature = "unittests")]
rt::forward!(OptionalCopyableAny as ToBool: to_bool(&self) -> bool = Self::to_bool);
#[cfg(feature = "unittests")]
rt::forward!(OptionalASTNode as ToBool: to_bool(&self) -> bool = Self::to_bool);
#[cfg(feature = "unittests")]
rt::forward!(OptionalIRObject as ToBool: to_bool(&self) -> bool = Self::to_bool);
#[cfg(feature = "torque_base")]
rt::forward!(optional<function<*mut LocationReference>, OptionalMoveBaseFnFunction_19> as ToBool: to_bool(&self) -> bool = Self::to_bool);
#[cfg(feature = "v8")]
rt::forward!(OptionalFnFunction_4 as ToBool: to_bool(&self) -> bool = Self::to_bool);

impl<T: Copy> ToBool
    for optional<
        list<T, allocator<T>>,
        __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
    >
{
    #[inline(always)]
    unsafe fn to_bool(&self) -> bool {
        optional::<
            list<T, allocator<T>>,
            __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
        >::to_bool(self)
    }
}

rt::forward!(OptionalLocale as ToBool: to_bool(&self) -> bool = Self::to_bool);
#[cfg(feature = "v8")]
rt::forward!(optional<shared_ptr<WasmWrapperHandle>, OptionalMoveBaseWasmWrapperHandle> as ToBool: to_bool(&self) -> bool = Self::to_bool);

impl ToBool for OptionalStringBasicString {
    #[inline(always)]
    unsafe fn to_bool(&self) -> bool { OptionalStringBasicString::to_bool(self) }
}

#[cfg(feature = "unittests")]
rt::forward!(OptionalCopyableAnyTupleCopyableAnyCopyableAny_2 as ToBool: to_bool(&self) -> bool = Self::to_bool);
#[cfg(feature = "unittests")]
rt::forward!(OptionalCopyableAnyTupleCopyableAny as ToBool: to_bool(&self) -> bool = Self::to_bool);
#[cfg(feature = "unittests")]
rt::forward!(OptionalCopyableAnyTuple as ToBool: to_bool(&self) -> bool = Self::to_bool);
#[cfg(feature = "unittests")]
rt::forward!(OptionalElementOfImplCorpusTypeTupleCopyableAny as ToBool: to_bool(&self) -> bool = Self::to_bool);
#[cfg(feature = "unittests")]
rt::forward!(OptionalElementOfImplCorpusTypeTupleCopyableAny_2 as ToBool: to_bool(&self) -> bool = Self::to_bool);
#[cfg(feature = "unittests")]
rt::forward!(OptionalElementOfImplCorpusTypeTupleCopyableAny_3 as ToBool: to_bool(&self) -> bool = Self::to_bool);
rt::forward!(OptionalI32TupleBool as ToBool: to_bool(&self) -> bool = Self::to_bool);
rt::forward!(OptionalI32TupleU8 as ToBool: to_bool(&self) -> bool = Self::to_bool);

impl<T: Copy> ToBool
    for optional<
        TupleList<list<T, allocator<T>>>,
        __optional_move_base<
            TupleList<list<T, allocator<T>>>,
            __optional_destruct_base<TupleList<list<T, allocator<T>>>>,
        >,
    >
{
    #[inline(always)]
    unsafe fn to_bool(&self) -> bool {
        optional::<
            TupleList<list<T, allocator<T>>>,
            __optional_move_base<
                TupleList<list<T, allocator<T>>>,
                __optional_destruct_base<TupleList<list<T, allocator<T>>>>,
            >,
        >::to_bool(self)
    }
}

impl<T: Copy> ToBool
    for optional<
        TupleListList<list<T, allocator<T>>>,
        __optional_move_base<
            TupleListList<list<T, allocator<T>>>,
            __optional_destruct_base<TupleListList<list<T, allocator<T>>>>,
        >,
    >
{
    #[inline(always)]
    unsafe fn to_bool(&self) -> bool {
        optional::<
            TupleListList<list<T, allocator<T>>>,
            __optional_move_base<
                TupleListList<list<T, allocator<T>>>,
                __optional_destruct_base<TupleListList<list<T, allocator<T>>>>,
            >,
        >::to_bool(self)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(OptionalTupleList as ToBool: to_bool(&self) -> bool = Self::to_bool);
#[cfg(feature = "unittests")]
rt::forward!(OptionalStringTupleCopyableAny as ToBool: to_bool(&self) -> bool = Self::to_bool);
#[cfg(feature = "unittests")]
rt::forward!(OptionalStringTupleString as ToBool: to_bool(&self) -> bool = Self::to_bool);
#[cfg(feature = "unittests")]
rt::forward!(OptionalStringTupleI8 as ToBool: to_bool(&self) -> bool = Self::to_bool);
#[cfg(feature = "unittests")]
rt::forward!(optional<TupleTuple<TupleCopyableAny>, OptionalMoveBaseCopyableAnyTupleTuple> as ToBool: to_bool(&self) -> bool = Self::to_bool);
#[cfg(feature = "unittests")]
rt::forward!(OptionalI32VectorTuple as ToBool: to_bool(&self) -> bool = Self::to_bool);
#[cfg(feature = "torque_base")]
rt::forward!(OptionalUsizeTuple as ToBool: to_bool(&self) -> bool = Self::to_bool);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> ToBool
    for optional<
        variant<T, __copy_constructor<T, U>>,
        __optional_move_base<
            variant<T, __copy_constructor<T, U>>,
            __optional_destruct_base<variant<T, __copy_constructor<T, U>>>,
        >,
    >
{
    #[inline(always)]
    unsafe fn to_bool(&self) -> bool {
        optional::<
            variant<T, __copy_constructor<T, U>>,
            __optional_move_base<
                variant<T, __copy_constructor<T, U>>,
                __optional_destruct_base<variant<T, __copy_constructor<T, U>>>,
            >,
        >::to_bool(self)
    }
}

impl<T: Copy> ToBool
    for optional<
        vector<T, allocator<T>>,
        __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
    >
{
    #[inline(always)]
    unsafe fn to_bool(&self) -> bool {
        optional::<
            vector<T, allocator<T>>,
            __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
        >::to_bool(self)
    }
}

#[cfg(feature = "shell")]
rt::forward!(OptionalSharedValueConveyor as ToBool: to_bool(&self) -> bool = Self::to_bool);
rt::forward!(OptionalMutexGuard as ToBool: to_bool(&self) -> bool = Self::to_bool);
#[cfg(feature = "shell")]
rt::forward!(optional<UniqueArray<i8>, OptionalMoveBaseI8UniqueArray> as ToBool: to_bool(&self) -> bool = Self::to_bool);
#[cfg(feature = "v8")]
rt::forward!(OptionalPooledVirtualMemory as ToBool: to_bool(&self) -> bool = Self::to_bool);
#[cfg(feature = "unittests")]
rt::forward!(OptionalPersistentHandlesScope as ToBool: to_bool(&self) -> bool = Self::to_bool);
#[cfg(feature = "v8")]
rt::forward!(OptionalPooledPage as ToBool: to_bool(&self) -> bool = Self::to_bool);
#[cfg(feature = "v8")]
rt::forward!(OptionalProfilingMigrationObserver as ToBool: to_bool(&self) -> bool = Self::to_bool);
#[cfg(feature = "v8")]
rt::forward!(OptionalJitPageReference as ToBool: to_bool(&self) -> bool = Self::to_bool);
#[cfg(feature = "v8")]
rt::forward!(OptionalVirtualMemory as ToBool: to_bool(&self) -> bool = Self::to_bool);
#[cfg(feature = "v8")]
rt::forward!(OptionalHoleCheckElisionScope as ToBool: to_bool(&self) -> bool = Self::to_bool);
#[cfg(feature = "torque_base")]
rt::forward!(OptionalImplicitParameters as ToBool: to_bool(&self) -> bool = Self::to_bool);
#[cfg(feature = "torque_base")]
rt::forward!(OptionalParseResult as ToBool: to_bool(&self) -> bool = Self::to_bool);
#[cfg(feature = "torque_base")]
rt::forward!(MaybeSpecializationKey as ToBool: to_bool(&self) -> bool = Self::to_bool);

#[cfg(feature = "torque_base")]
impl<T: Copy> ToBool for optional<Stack<T>, __optional_move_base<Stack<T>, __optional_destruct_base<Stack<T>>>> {
    #[inline(always)]
    unsafe fn to_bool(&self) -> bool {
        optional::<Stack<T>, __optional_move_base<Stack<T>, __optional_destruct_base<Stack<T>>>>::to_bool(self)
    }
}

#[cfg(feature = "testing")]
rt::forward!(OptionalExecutionResult as ToBool: to_bool(&self) -> bool = Self::to_bool);
#[cfg(feature = "v8")]
rt::forward!(OptionalString16 as ToBool: to_bool(&self) -> bool = Self::to_bool);
rt::forward!(optional<pair<i32, i32>, OptionalMoveBaseI32Pair> as ToBool: to_bool(self) -> bool = Self::to_bool_2);
rt::forward!(optional<pair<u32, u32>, OptionalMoveBaseU32Pair> as ToBool: to_bool(self) -> bool = Self::to_bool_2);

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize, U: Copy> ToBool
    for optional<
        pair<SegmentedTableSegment<T, N>, U>,
        OptionalMoveBaseTrue<
            pair<SegmentedTableSegment<T, N>, U>,
            __optional_copy_base<pair<SegmentedTableSegment<T, N>, U>>,
        >,
    >
{
    #[inline(always)]
    unsafe fn to_bool(&self) -> bool {
        optional::<
            pair<SegmentedTableSegment<T, N>, U>,
            OptionalMoveBaseTrue<
                pair<SegmentedTableSegment<T, N>, U>,
                __optional_copy_base<pair<SegmentedTableSegment<T, N>, U>>,
            >,
        >::to_bool_2(*self)
    }
}

#[cfg(feature = "v8")]
rt::forward!(optional<pair<ModuleTypeIndex, u32>, OptionalMoveBaseModuleTypeIndex> as ToBool: to_bool(self) -> bool = Self::to_bool_2);
#[cfg(feature = "unittests")]
rt::forward!(OptionalBool as ToBool: to_bool(self) -> bool = Self::to_bool_2);
#[cfg(feature = "unittests")]
rt::forward!(OptionalI8Tuple as ToBool: to_bool(self) -> bool = Self::to_bool_2);
#[cfg(feature = "unittests")]
rt::forward!(OptionalF64Tuple as ToBool: to_bool(self) -> bool = Self::to_bool_2);
rt::forward!(OptionalElementOfImplCorpusTypeTuple as ToBool: to_bool(self) -> bool = Self::to_bool_2);
rt::forward!(OptionalI32TupleI32 as ToBool: to_bool(self) -> bool = Self::to_bool_2);
rt::forward!(OptionalI32Tuple as ToBool: to_bool(self) -> bool = Self::to_bool_2);
rt::forward!(optional<TupleTuple<tuple_1_3>, OptionalMoveBaseElementOfImplCorpusTypeTuple> as ToBool: to_bool(self) -> bool = Self::to_bool_2);
#[cfg(feature = "unittests")]
rt::forward!(OptionalFlagTuple as ToBool: to_bool(self) -> bool = Self::to_bool_2);
rt::forward!(OptionalU32Tuple as ToBool: to_bool(self) -> bool = Self::to_bool_2);
#[cfg(feature = "v8")]
rt::forward!(OptionalSegmentBase as ToBool: to_bool(self) -> bool = Self::to_bool_2);
rt::forward!(optional<pair<usize, usize>, OptionalMoveBaseUsizePair> as ToBool: to_bool(&self) -> bool = Self::to_bool);
#[cfg(feature = "v8")]
rt::forward!(optional<pair<ContextRef, usize>, OptionalMoveBaseContextRef> as ToBool: to_bool(&self) -> bool = Self::to_bool);

impl<T: Copy, U: Copy> ToBool
    for optional<pair<Ptr<T>, U>, OptionalMoveBaseTrue<pair<Ptr<T>, U>, __optional_copy_base<pair<Ptr<T>, U>>>>
{
    #[inline(always)]
    unsafe fn to_bool(&self) -> bool {
        optional::<pair<Ptr<T>, U>, OptionalMoveBaseTrue<pair<Ptr<T>, U>, __optional_copy_base<pair<Ptr<T>, U>>>>::to_bool(self)
    }
}

#[cfg(feature = "v8")]
rt::forward!(optional<pair<UseInterval, UseInterval>, OptionalMoveBaseUseInterval> as ToBool: to_bool(&self) -> bool = Self::to_bool);
rt::forward!(OptionalElementOfImplCorpusTypeTupleU8ElementOfImplCorpusType as ToBool: to_bool(&self) -> bool = Self::to_bool);

impl<T: Copy, U: Copy> ToBool
    for optional<
        tuple::tuple<T, ElementOfImplCorpusType, U>,
        OptionalMoveBaseTrue<
            tuple::tuple<T, ElementOfImplCorpusType, U>,
            __optional_copy_base<tuple::tuple<T, ElementOfImplCorpusType, U>>,
        >,
    >
{
    #[inline(always)]
    unsafe fn to_bool(&self) -> bool {
        optional::<
            tuple::tuple<T, ElementOfImplCorpusType, U>,
            OptionalMoveBaseTrue<
                tuple::tuple<T, ElementOfImplCorpusType, U>,
                __optional_copy_base<tuple::tuple<T, ElementOfImplCorpusType, U>>,
            >,
        >::to_bool(self)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(OptionalElementOfImplCorpusTypeTupleU8 as ToBool: to_bool(&self) -> bool = Self::to_bool);
rt::forward!(OptionalI32Array as ToBool: to_bool(&self) -> bool = Self::to_bool);
#[cfg(feature = "unittests")]
rt::forward!(OptionalI8Tuple_2 as ToBool: to_bool(&self) -> bool = Self::to_bool);
#[cfg(feature = "unittests")]
rt::forward!(OptionalElementOfImplCorpusTypeVariant_3 as ToBool: to_bool(&self) -> bool = Self::to_bool);
#[cfg(feature = "unittests")]
rt::forward!(OptionalU8Tuple as ToBool: to_bool(&self) -> bool = Self::to_bool);
#[cfg(feature = "unittests")]
rt::forward!(optional<variant_2<8, CopyAssignmentElementOfImplCorpusType>, OptionalMoveBaseElementOfImplCorpusTypeVariant> as ToBool: to_bool(&self) -> bool = Self::to_bool);
#[cfg(feature = "v8")]
rt::forward!(OptionalScriptOrigin as ToBool: to_bool(&self) -> bool = Self::to_bool);

#[cfg(feature = "v8")]
impl<T: Copy> ToBool
    for optional<FunctionRef<T>, OptionalMoveBaseTrue<FunctionRef<T>, __optional_copy_base<FunctionRef<T>>>>
{
    #[inline(always)]
    unsafe fn to_bool(&self) -> bool {
        optional::<FunctionRef<T>, OptionalMoveBaseTrue<FunctionRef<T>, __optional_copy_base<FunctionRef<T>>>>::to_bool(
            self,
        )
    }
}

#[cfg(feature = "v8")]
rt::forward!(OptionalCFunctionWithSignature as ToBool: to_bool(&self) -> bool = Self::to_bool);
#[cfg(feature = "cctest")]
rt::forward!(OptionalEntrySourceLocation as ToBool: to_bool(&self) -> bool = Self::to_bool);
#[cfg(feature = "v8")]
rt::forward!(OptionalBitfieldCheck as ToBool: to_bool(&self) -> bool = Self::to_bool);
#[cfg(feature = "v8")]
rt::forward!(OptionalBitfieldCheck_2 as ToBool: to_bool(&self) -> bool = Self::to_bool);
#[cfg(feature = "v8")]
rt::forward!(OptionalLoopInvariantPropertyFilter as ToBool: to_bool(&self) -> bool = Self::to_bool);
rt::forward!(OptionalElementOfImplCorpusTypeTupleU8U8 as ToBool: to_bool(&self) -> bool = Self::to_bool_3);
#[cfg(feature = "unittests")]
rt::forward!(OptionalElementOfImplCorpusTypeVariantTuple as ToBool: to_bool(&self) -> bool = Self::to_bool_3);
#[cfg(feature = "unittests")]
rt::forward!(OptionalElementOfImplCorpusTypeVariant_4 as ToBool: to_bool(&self) -> bool = Self::to_bool_3);
#[cfg(feature = "unittests")]
rt::forward!(optional<variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>, OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType> as ToBool: to_bool(&self) -> bool = Self::to_bool_3);
#[cfg(feature = "unittests")]
rt::forward!(optional<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>, OptionalMoveBaseElementOfImplCorpusTypeVariantVariant> as ToBool: to_bool(&self) -> bool = Self::to_bool_3);
#[cfg(feature = "v8")]
rt::forward!(OptionalFeedbackNexus as ToBool: to_bool(&self) -> bool = Self::to_bool_3);

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn swap<T: Copy>(__x: Ptr<optional_2<Ptr<Binding<T>>>>, __y: Ptr<optional_2<Ptr<Binding<T>>>>) {
    __x.swap(__y);
}
