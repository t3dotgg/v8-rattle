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

use crate::experimental::fuzztests::modules_fuzztest;
use crate::experimental::redline::base::json_parser;
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::experimental::redline::core_::builder::KnownKey;
use crate::experimental::redline::fast::scope;
use crate::imports::{__libcpp_verbose_abort, __libcpp_verbose_abort_2};
use crate::include::v8_local_handle;
use crate::include::cppgc::cross_thread_persistent::ToBool;
use crate::include::v8_platform::SharedMemoryHandle;
use crate::lib::absl::functional::function_ref;
use crate::lib::absl::strings::cord::Cord;
use crate::lib::absl::time::time::Duration;
use crate::lib::absl::types::span::Span;
use crate::lib::array::array;
use crate::lib::exception::exception;
use crate::lib::fstream::basic_ofstream;
use crate::lib::functional::{Construct_13, NewCopy, NewMove, __policy_func, __policy_storage, function};
use crate::lib::initializer_list::initializer_list;
use crate::lib::list::{
    ListElementOfImplCorpusTypeAllocator, ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType,
    ListElementOfImplCorpusTypeTupleAllocatorU8, ListI32Allocator, ListI8TupleAllocator, ListU8TupleAllocator,
    ListU8TupleListTupleAllocator, list,
};
use crate::lib::locale_dir::locale;
use crate::lib::memory::{
    ConstructAt_11, ConstructAt_16, ConstructAt_8, __construct_at, __construct_at_4, __construct_at_i8,
    __construct_at_list, __construct_at_ptr_11, __construct_at_ptr_15, __construct_at_ptr_16, __construct_at_ptr_18,
    __construct_at_ptr_2, __construct_at_ptr_3, __construct_at_ptr_4, __construct_at_ptr_6, __construct_at_ptr_7,
    __construct_at_ptr_9, __construct_at_ptr_move, __construct_at_ptr_ptr, __construct_at_ptr_ptr_ptr_move,
    __construct_at_ref_ptr, __construct_at_string_ref, __construct_at_string_string_basic_string, allocator,
    default_delete, shared_ptr, unique_ptr, weak_ptr,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::tuple::{
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8, TupleElementOfImplCorpusTypeElementOfImplCorpusType_3,
    TupleElementOfImplCorpusTypeListU8, TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2,
    TupleElementOfImplCorpusTypeU8U8, TupleI32Array, TupleI32I32Tuple, TupleI32U8U8, TupleI32U8U8Allocator,
    TupleStringBasicStringString, TupleStringBasicStringUsize, tuple, tuple_2, tuple_5,
};
use crate::lib::utility::{IN_PLACE, in_place_index_t, in_place_t, pair, swap_ref};
use crate::lib::vector::{
    VectorDriverActionSpecVectorAllocator, VectorEdgeSpecVectorAllocator, VectorElementOfImplCorpusTypeAllocator,
    VectorF32Allocator, VectorF64Allocator, VectorI32Allocator, VectorI32SetAllocator, VectorI32VectorAllocator,
    VectorSourceModuleSpecVectorAllocator, VectorStmtSpecVectorAllocator, VectorStringAllocator,
    VectorSyntheticModuleKindVectorAllocator, VectorU16Allocator, VectorU16VectorAllocator, VectorU32Allocator,
    VectorU8VectorAllocator, VectorWasmType, vector,
};
use crate::opaque::{IsNewGenerationTag, JSDispatchHandleAliasTag, ResizableFlagTag};
use crate::src::base::address_region;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::flags::{Flags, FlagsPropertyHandlerFlags};
use crate::src::base::platform::mutex::{LockGuard, Mutex, RecursiveMutex};
use crate::src::base::platform::platform::{AddressSpaceReservation, OSMemoryRange};
use crate::src::base::platform::platform_linux::MemoryRegion;
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::codegen::handler_table::HandlerTable;
use crate::src::common::code_memory_access::{JitPageReference, RwxMemoryWriteScope};
use crate::src::common::globals::{AllocationSpace, AllocationType, GarbageCollector};
use crate::src::handles::handles::{DirectHandle, DirectHandleVector, Handle};
use crate::src::interpreter::bytecodes::Bytecode;
use crate::src::sandbox::segmented_table::{FreelistHead, SegmentedTableBaseSegmentBase, SegmentedTableSegment};
use crate::src::torque::instructions;
use crate::src::torque::instructions::DefinitionLocation;
use crate::src::zone::zone_containers::EmplaceAt;
use crate::third_party::abseil_cpp::absl::status::status_builder::Stream;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
#[cfg(feature = "builtins")]
use crate::src::codegen::code_stub_assembler::{CodeStubArguments, DescriptorIndexNameValue};
#[cfg(feature = "testing")]
use crate::test_::common::wasm::fuzzer_common::ExecutionResult;
#[cfg(feature = "torque_base")]
use crate::imports::{bad_optional_access_vtable, destroy_44};
#[cfg(feature = "torque_base")]
use crate::lib::vector::{VectorTypeConstraint, VectorTypeExpression, VectorTypePtrAllocator};
#[cfg(feature = "torque_base")]
use crate::src::torque::{cfg, types, utils};
#[cfg(feature = "torque_base")]
use crate::src::torque::ast::{
    AnnotationParameter, ClassBody, ClassFieldIndexInfo, Expression, Identifier, ImplicitParameters,
    SpecializationDeclaration, Statement, TypeDeclaration, TypeExpression, VarDeclarationStatement,
};
#[cfg(feature = "torque_base")]
use crate::src::torque::cfg::CfgAssembler;
#[cfg(feature = "torque_base")]
use crate::src::torque::cpp_builder::IncludeGuardScope;
#[cfg(feature = "torque_base")]
use crate::src::torque::declarable::{Builtin, BuiltinKind, Callable, GenericType};
#[cfg(feature = "torque_base")]
use crate::src::torque::earley_parser::{ParseResult, Symbol};
#[cfg(feature = "torque_base")]
use crate::src::torque::implementation_visitor::{Binding, LocalLabel, LocalValue, LocationReference};
#[cfg(feature = "torque_base")]
use crate::src::torque::layout_loader::StorageCategory;
#[cfg(feature = "torque_base")]
use crate::src::torque::source_positions::{SourceFileMap, SourceId, SourcePosition};
#[cfg(feature = "torque_base")]
use crate::src::torque::types::{
    AggregateType, BitField, ClassType, NameAndType, ObjectSlotKind, SpecializationKey, StructType, VisitResult,
};
#[cfg(feature = "torque_base")]
use crate::src::torque::utils::{Stack, StackRange, TorqueMessage};
#[cfg(feature = "unittests")]
use crate::lib::list::{
    ListCopyableAny, ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
    ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator, ListI8VariantTupleAllocator, ListString,
    ListVariant,
};
#[cfg(feature = "unittests")]
use crate::lib::memory::{
    __construct_at_in_place_index_t_variant_ptr, __construct_at_in_place_index_t_variant_ptr_2,
    __construct_at_initializer_list_ref,
};
#[cfg(feature = "unittests")]
use crate::lib::tuple::{
    TupleBoolElementOfImplCorpusType, TupleCopyableAnyASTNode_2, TupleCopyableAnyCopyableAnyCopyableAny_2,
    TupleCopyableAnyCopyableAnyTupleCopyableAny, TupleCopyableAnyCopyableAny_2,
    TupleCopyableAnyElementOfImplCorpusType_2, TupleCopyableAnyStringBasicString, TupleCopyableAnyTupleCopyableAny,
    TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny, TupleElementOfImplCorpusTypeCopyableAny_2,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant,
    TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
};
#[cfg(feature = "unittests")]
use crate::lib::variant::{
    VariantCopyableAny, VariantCopyableAnyListTuple, VariantI8U16, VariantI8U8,
    VariantTupleListTupleVariantTupleListTuple, VariantTupleVariantTupleVariantTupleListTuple,
};
#[cfg(feature = "unittests")]
use crate::lib::vector::{
    VectorFieldTypeVectorAllocator, VectorFuzzBinopOpVectorAllocator, VectorModuleVectorAllocator,
    VectorRecursionGroupVectorAllocator, VectorRegexpDFAEdgeAllocator, VectorStringMapAllocator,
    VectorSubTypeVectorAllocator, VectorValTypeVectorAllocator, VectorValueVectorAllocator,
};
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::assembler::{
    EmitProjectionReducerBranchEliminationReducerGraphVisitor,
    EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::list::ListTuple;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::optional::{
    OptionalMoveBaseList, OptionalStorageBaseList, eq_fake_h1, eq_fake_h2, eq_u32,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::variant::{
    VariantElementOfImplCorpusTypeTupleTuple, VariantElementOfImplCorpusTypeVariantTuple,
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
use crate::third_party::fuzztest::src::fuzztest::internal::coverage::ThreadStackInfo;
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
use crate::include::{v8_isolate, v8_locker, v8_microtask_queue, v8_primitive};
#[cfg(feature = "v8")]
use crate::include::cppgc::common::{EmbedderStackState, StackStartScope};
#[cfg(feature = "v8")]
use crate::include::cppgc::heap::StackStartMarker;
#[cfg(feature = "v8")]
use crate::include::v8_context::{BackupIncumbentScope, ContextScope};
#[cfg(feature = "v8")]
use crate::include::v8_exception::TryCatch;
#[cfg(feature = "v8")]
use crate::include::v8_isolate::IsolatePriority;
#[cfg(feature = "v8")]
use crate::include::v8_local_handle::Local;
#[cfg(feature = "v8")]
use crate::include::v8_locker::Locker;
#[cfg(feature = "v8")]
use crate::include::v8_maybe::NullMaybeType;
#[cfg(feature = "v8")]
use crate::include::v8_message::ScriptOrigin;
#[cfg(feature = "v8")]
use crate::include::v8_metrics::WasmModuleDecoded;
#[cfg(feature = "v8")]
use crate::include::v8_microtask_queue::{MicrotasksScope, MicrotasksScopeType};
#[cfg(feature = "v8")]
use crate::include::v8_primitive::Utf8Value;
#[cfg(feature = "v8")]
use crate::include::v8_script::CompatibilityCheckResult;
#[cfg(feature = "v8")]
use crate::include::v8_unwinder::StateTag;
#[cfg(feature = "v8")]
use crate::include::v8_value_serializer::SharedValueConveyor;
#[cfg(feature = "v8")]
use crate::lib::variant;
#[cfg(feature = "v8")]
use crate::lib::functional::function_106;
#[cfg(feature = "v8")]
use crate::lib::initializer_list::InitializerListSubgraphBaseVariable;
#[cfg(feature = "v8")]
use crate::lib::memory::{
    AllocatorI32PairGapMoveTargets, UniquePtrDuration, UniquePtrInstant, UniquePtrParsedDate, UniquePtrParsedDateTime,
    UniquePtrParsedZonedDateTime, UniquePtrPlainDate, UniquePtrPlainDateTime, UniquePtrPlainMonthDay,
    UniquePtrPlainTime, UniquePtrPlainYearMonth, UniquePtrProvider, UniquePtrZonedDateTime, __construct_at_float_type,
    __construct_at_local_heap, __construct_at_ptr_14, __construct_at_ptr_ptr_5, __construct_at_word_type,
};
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::AnyCalendarKind::AnyCalendarKind;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ArithmeticOverflow::ArithmeticOverflow;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Disambiguation::Disambiguation;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DisplayCalendar::DisplayCalendar;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DisplayOffset::DisplayOffset;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DisplayTimeZone::DisplayTimeZone;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::OffsetDisambiguation::OffsetDisambiguation;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::OwnedRelativeTo::OwnedRelativeTo;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialDate::PartialDate;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::RoundingMode::RoundingMode;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TemporalError::TemporalError;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TimeZone::TimeZone;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TransitionDirection::TransitionDirection;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Unit::Unit;
#[cfg(feature = "v8")]
use crate::lib::tuple::{TupleWord32, TupleWord32VObject, TupleWord64};
#[cfg(feature = "v8")]
use crate::lib::utility::{
    PairI32ConstGapMoveTargets, PairI32ConstGapMoveTargets_2, PairSegmentedTableSegmentCompactionResult,
    PairSegmentedTableSegmentFreelistHead, PairSegmentedTableSegmentFreelistHead_2,
    PairSegmentedTableSegmentFreelistHead_3, PairSegmentedTableSegmentFreelistHead_4,
    PairSegmentedTableSegmentFreelistHead_5,
};
#[cfg(feature = "v8")]
use crate::lib::variant::{
    VariantElementOfImplCorpusTypeElementOfImplCorpusType, VariantElementOfImplCorpusTypeI8, VariantFlag, VariantI32,
    VariantU32ElementOfImplCorpusType, __base_3, __copy_assignment, __copy_constructor, __traits, __union, variant_2,
    variant_3,
};
#[cfg(feature = "v8")]
use crate::lib::vector::VectorFnPairAllocator_4;
#[cfg(feature = "v8")]
use crate::src::api::api::ObjectVisitorDeepFreezerErrorInfo;
#[cfg(feature = "v8")]
use crate::src::ast::ast::VariableProxy;
#[cfg(feature = "v8")]
use crate::src::ast::ast_function_literal_id_reindexer::AllowReindexScope;
#[cfg(feature = "v8")]
use crate::src::ast::scopes::{HeritageParsingScope, Scope};
#[cfg(feature = "v8")]
use crate::src::base::functional::function_ref::{FunctionRef, FunctionRef_8, FunctionRef_9};
#[cfg(feature = "v8")]
use crate::src::base::strong_alias::StrongAlias;
#[cfg(feature = "v8")]
use crate::src::base::vector::Vector;
#[cfg(feature = "v8")]
use crate::src::baseline::baseline_compiler::CompareBranchCandidate;
#[cfg(feature = "v8")]
use crate::src::baseline::bytecode_offset_iterator::BytecodeOffsetIterator;
#[cfg(feature = "v8")]
use crate::src::codegen::assembler;
#[cfg(feature = "v8")]
use crate::src::codegen::assembler::{AssemblerBase, CpuFeatureScope};
#[cfg(feature = "v8")]
use crate::src::codegen::bailout_reason::BailoutReason;
#[cfg(feature = "v8")]
use crate::src::codegen::code_comments::CodeCommentsIterator;
#[cfg(feature = "v8")]
use crate::src::codegen::cpu_features::CpuFeature;
#[cfg(feature = "v8")]
use crate::src::codegen::machine_type::MachineType;
#[cfg(feature = "v8")]
use crate::src::codegen::script_details::ScriptDetails;
#[cfg(feature = "v8")]
use crate::src::codegen::tnode::{BoolT, Float64T, Int32T, IntPtrT, JSDispatchHandleT, TNode, Uint32T, UintPtrT};
#[cfg(feature = "v8")]
use crate::src::codegen::x64::macro_assembler_x64::SharedBaseTsanArgument;
#[cfg(feature = "v8")]
use crate::src::codegen::x64::register_x64::Register;
#[cfg(feature = "v8")]
use crate::src::common::assert_scope::{
    DisallowJavascriptExecution, DisallowSideEffectsInInterruptHandler, PerThreadAssertScopeEmpty,
    PerThreadAssertScopeEmptyCODEDEPENDENCYCHANGEASSERT, PerThreadAssertScopeEmpty_2, PerThreadAssertType,
};
#[cfg(feature = "v8")]
use crate::src::common::message_template::MessageTemplate;
#[cfg(feature = "v8")]
use crate::src::compiler::turbofan_types;
#[cfg(feature = "v8")]
use crate::src::compiler::access_info::ElementAccessInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction_codes::FlagsCondition;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction_selector_impl::CompareChainNode;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::register_allocator::UseInterval;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::x64::instruction_selector_x64::{
    BaseWithScaledIndexAndDisplacementMatch, ScaledIndexMatch,
};
#[cfg(feature = "v8")]
use crate::src::compiler::bytecode_liveness_map::BytecodeLivenessMap;
#[cfg(feature = "v8")]
use crate::src::compiler::code_assembler::CodeAssemblerCheckedNode;
#[cfg(feature = "v8")]
use crate::src::compiler::common_operator::FrameState;
#[cfg(feature = "v8")]
use crate::src::compiler::compilation_dependencies::CompilationDependency;
#[cfg(feature = "v8")]
use crate::src::compiler::feedback_source::FeedbackSource;
#[cfg(feature = "v8")]
use crate::src::compiler::graph_reducer::Reduction;
#[cfg(feature = "v8")]
use crate::src::compiler::heap_refs::{ContextRef, HolderLookupResult, MapRef};
#[cfg(feature = "v8")]
use crate::src::compiler::js_heap_broker::JSHeapBroker;
#[cfg(feature = "v8")]
use crate::src::compiler::js_native_context_specialization::ValueEffectControl;
#[cfg(feature = "v8")]
use crate::src::compiler::linkage::CallDescriptor;
#[cfg(feature = "v8")]
use crate::src::compiler::load_elimination::LoadEliminationFieldInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::machine_operator_reducer::{BitfieldCheck, SimplifiedCondition};
#[cfg(feature = "v8")]
use crate::src::compiler::node::Node;
#[cfg(feature = "v8")]
use crate::src::compiler::node_origin_table::NodeOriginTable;
#[cfg(feature = "v8")]
use crate::src::compiler::operator::Operator;
#[cfg(feature = "v8")]
use crate::src::compiler::osr::OsrHelper;
#[cfg(feature = "v8")]
use crate::src::compiler::pipeline::{PipelineState, TFDataAndPipeline};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::{instruction_selection_phase, machine_optimization_reducer};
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
    AssemblerSimplifiedOptimizationReducer, AssemblerTypedOptimizationsReducer, AssemblerWasmInJSInliningReducer,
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
use crate::src::compiler::turboshaft::index::{OpIndex, UntaggedUnionWord32, V, VFixedArray, WordWithBits};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{
    LateLoadEliminationAnalyzerSnapshot, LateLoadEliminationReducer_2,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::memory_optimization_reducer::{MemoryAnalyzer, MemoryAnalyzerBlockState};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::{OpEffects, Simd128ReplaceLaneOp, Simd128ShuffleOp, VariableData};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::phase::{
    BuiltinComponent, CodegenComponent, GraphComponent, InstructionComponent, PipelineData, RegisterComponent,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::sidetable::FixedOpIndexSidetable;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::snapshot_table::{
    NoKeyData, SnapshotTableKey, SnapshotTableKeyVariableData, SnapshotTableSnapshot,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::store_store_elimination_reducer::{MaybeRedundantStoresKeyData, StoreObservability};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::types::{FloatType, Type, WordType};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::use_map::UseMap;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::value_numbering_reducer::{
    ValueNumberingReducerLoopStackCheckElisionReducerLateLoadEliminationReducer,
    ValueNumberingReducerMachineOptimizationReducerBranchEliminationReducer,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_code_coverage_reducer::WasmCodeCoverageReducer;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::WasmLoadEliminationAnalyzerSnapshot;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_revec_reducer::{ExtendIntToF32x4Info, OffsetDiff};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::{
    DemandState, DotCandidate, NarrowShuffleCandidate, ShuffleWindows,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_wrappers::WasmInlinedFunctionData;
#[cfg(feature = "v8")]
use crate::src::compiler::zone_stats::ZoneStats;
#[cfg(feature = "v8")]
use crate::src::copies::lib::optional::{eq_i32, eq_v_isolate_priority};
#[cfg(feature = "v8")]
use crate::src::debug::debug::{DisableTemporaryObjectTracking, SuppressDebug};
#[cfg(feature = "v8")]
use crate::src::debug::debug_interface::SideEffectCheckScope;
#[cfg(feature = "v8")]
use crate::src::debug::debug_scope_info::DebugScriptScope;
#[cfg(feature = "v8")]
use crate::src::execution::isolate::{ExceptionScope, Isolate, SetCurrentIsolateScope};
#[cfg(feature = "v8")]
use crate::src::execution::local_isolate::LocalIsolate;
#[cfg(feature = "v8")]
use crate::src::execution::microtask_queue::MicrotaskQueue;
#[cfg(feature = "v8")]
use crate::src::execution::vm_state::VMState;
#[cfg(feature = "v8")]
use crate::src::handles::maybe_handles;
#[cfg(feature = "v8")]
use crate::src::handles::handles::HandleScope;
#[cfg(feature = "v8")]
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeObjectHandle};
#[cfg(feature = "v8")]
use crate::src::handles::persistent_handles::PersistentHandlesScope;
#[cfg(feature = "v8")]
use crate::src::heap::allocation_observer::AllocationCounter;
#[cfg(feature = "v8")]
use crate::src::heap::base::active_system_pages::ActiveSystemPages;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::page_memory;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_base::CheckedAllocationSampler;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_config::CollectionType;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_page::BasePage;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::metric_recorder::{GCCycle, MainThreadIncrementalMark};
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::stats_collector::{
    ScopeContext, StatsCollector, StatsCollectorInternalScope, StatsCollectorScopeId, TraceCategory,
};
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
use crate::src::heap::marking::WorklistTarget;
#[cfg(feature = "v8")]
use crate::src::heap::marking_worklist::MarkingWorklistsLocal;
#[cfg(feature = "v8")]
use crate::src::heap::memory_allocator::MemoryChunkAllocationResult;
#[cfg(feature = "v8")]
use crate::src::heap::memory_balancer::MemoryBalancerSmoothedBytesAndDuration;
#[cfg(feature = "v8")]
use crate::src::heap::memory_pool::{PooledPage, PooledPageResult, PooledVirtualMemory};
#[cfg(feature = "v8")]
use crate::src::heap::paged_spaces::{CompactionSpace, OldSpace};
#[cfg(feature = "v8")]
use crate::src::heap::parked_scope::{ParkedMutexGuard, UnparkedScope};
#[cfg(feature = "v8")]
use crate::src::heap::safepoint::{
    GlobalSafepointForSharedSpaceIsolateTag, GlobalSafepointScope, IsolateSafepointScope, SafepointScope,
};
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
use crate::src::interpreter::bytecode_source_info::BytecodeSourceInfo;
#[cfg(feature = "v8")]
use crate::src::interpreter::interpreter::BytecodeHandlerData;
#[cfg(feature = "v8")]
use crate::src::json::json_stringifier::FastJsonStringifier;
#[cfg(feature = "v8")]
use crate::src::logging::counters::TimedHistogram;
#[cfg(feature = "v8")]
use crate::src::logging::counters_scopes::{
    OptionalTimedHistogramScope, OptionalTimedHistogramScopeMode, TimedHistogramScope,
};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_code_generator;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_basic_block::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph::Graph;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_builder::{ContinuationOffsets, MaglevGraphBuilder, MaglevSubGraphBuilder};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_labeller::MaglevGraphLabellerScope;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_optimizer::MaglevGraphOptimizer;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_processor::ProcessResult;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_interpreter_frame_state::MergePointInterpreterFrameState;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{BasicBlockRef, OpProperties, ValueNode, VirtualObject};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_kna_processor::RecomputeKnownNodeAspectsProcessor;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_known_node_aspects::{IgnoreListCursorValueNode, LoopInvariantPropertyFilter};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_loop_peeler::MaglevLoopPeelerLoopInfo;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_map_inference::MapInference;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_phase::MaglevPhase;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_phi_representation_selector::MaglevPhiRepresentationSelector;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_range::Range;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_range_verification::MaglevRangeVerificationProcessor;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_reducer::{PendingSplice, SubgraphBase, SubgraphBaseLabel, SubgraphBaseVariable};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_truncation::TruncationProcessor;
#[cfg(feature = "v8")]
use crate::src::objects::{js_display_names, js_number_format};
#[cfg(feature = "v8")]
use crate::src::objects::allocation_site::AllocationSite;
#[cfg(feature = "v8")]
use crate::src::objects::bigint::FreshlyAllocatedBigInt;
#[cfg(feature = "v8")]
use crate::src::objects::bytecode_array::BytecodeArray;
#[cfg(feature = "v8")]
use crate::src::objects::code::{Code, GcSafeCode};
#[cfg(feature = "v8")]
use crate::src::objects::code_kind::CodeKind;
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
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
#[cfg(feature = "v8")]
use crate::src::objects::heap_number::HeapNumber;
#[cfg(feature = "v8")]
use crate::src::objects::heap_object::HeapObject;
#[cfg(feature = "v8")]
use crate::src::objects::instruction_stream::{InstructionStream, WriteBarrierPromise};
#[cfg(feature = "v8")]
use crate::src::objects::internal_index::InternalIndex;
#[cfg(feature = "v8")]
use crate::src::objects::intl_objects::{
    CompactDisplay, IntlNotation, IntlRoundingMode, MatcherOption, RoundingPriority, TrailingZeroDisplay,
};
#[cfg(feature = "v8")]
use crate::src::objects::js_array::JSArray;
#[cfg(feature = "v8")]
use crate::src::objects::js_break_iterator::MakeType;
#[cfg(feature = "v8")]
use crate::src::objects::js_collator::{CaseFirst, Sensitivity, Usage};
#[cfg(feature = "v8")]
use crate::src::objects::js_date_time_format::{DateTimeStyle, FormatMatcherOption, HourCycle};
#[cfg(feature = "v8")]
use crate::src::objects::js_display_names::{JSDisplayNamesFallback, JSDisplayNamesStyle, LanguageDisplay};
#[cfg(feature = "v8")]
use crate::src::objects::js_duration_format::{FieldStyle, JSDurationFormatDisplay, JSDurationFormatStyle};
#[cfg(feature = "v8")]
use crate::src::objects::js_function::JSFunction;
#[cfg(feature = "v8")]
use crate::src::objects::js_list_format::{JSListFormatStyle, JSListFormatType};
#[cfg(feature = "v8")]
use crate::src::objects::js_number_format::{CurrencyDisplay, CurrencySign, SignDisplay, UnitDisplay};
#[cfg(feature = "v8")]
use crate::src::objects::js_objects::JSReceiver;
#[cfg(feature = "v8")]
use crate::src::objects::js_plural_rules::JSPluralRulesType;
#[cfg(feature = "v8")]
use crate::src::objects::js_regexp::JSRegExpFlag;
#[cfg(feature = "v8")]
use crate::src::objects::js_relative_time_format::{JSRelativeTimeFormatNumeric, Style};
#[cfg(feature = "v8")]
use crate::src::objects::js_segmenter::JSSegmenterGranularity;
#[cfg(feature = "v8")]
use crate::src::objects::managed::CppGCManagedPtr;
#[cfg(feature = "v8")]
use crate::src::objects::map::Map;
#[cfg(feature = "v8")]
use crate::src::objects::name::Name;
#[cfg(feature = "v8")]
use crate::src::objects::objects::{Object, SharedObjectConditionalSafePublishGuard, WriteBarrierMode};
#[cfg(feature = "v8")]
use crate::src::objects::property_array::PropertyArray;
#[cfg(feature = "v8")]
use crate::src::objects::property_cell::PropertyCell;
#[cfg(feature = "v8")]
use crate::src::objects::property_details::PropertyDetails;
#[cfg(feature = "v8")]
use crate::src::objects::script::Script;
#[cfg(feature = "v8")]
use crate::src::objects::smi::Smi;
#[cfg(feature = "v8")]
use crate::src::objects::string::{ConsString, FlatContent, InternalizedString, SeqOneByteString, SeqTwoByteString, String};
#[cfg(feature = "v8")]
use crate::src::objects::string_forwarding_table::OperatorDelete;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedSmi, TaggedUnion};
#[cfg(feature = "v8")]
use crate::src::objects::templates::CFunctionWithSignature;
#[cfg(feature = "v8")]
use crate::src::objects::union::{UnionHeapNumberBigInt, UnionSwissNameDictionary};
#[cfg(feature = "v8")]
use crate::src::parsing::parser::Parser;
#[cfg(feature = "v8")]
use crate::src::parsing::parser_base::ParserBaseBlockState;
#[cfg(feature = "v8")]
use crate::src::parsing::preparser::PreParser;
#[cfg(feature = "v8")]
use crate::src::profiler::heap_snapshot_generator::{EntrySourceLocation, HeapEntryType};
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_bytecodes;
#[cfg(feature = "v8")]
use crate::src::regexp::experimental::experimental_interpreter::{InterpreterThread, LookaroundInfo};
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_nodes::EmitResult;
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
use crate::src::sandbox::hardware_support::DisallowSandboxAccess;
#[cfg(feature = "v8")]
use crate::src::sandbox::js_dispatch_table::JSDispatchEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::snapshot::read_only_serializer::UnmappedBody;
#[cfg(feature = "v8")]
use crate::src::utils::allocation::VirtualMemory;
#[cfg(feature = "v8")]
use crate::src::utils::bit_vector::BitVector;
#[cfg(feature = "v8")]
use crate::src::utils::boxed_float::{Float32, Float64};
#[cfg(feature = "v8")]
use crate::src::utils::ostreams::{OFStream, StdoutStream};
#[cfg(feature = "v8")]
use crate::src::utils::utils::BytecodeOffset;
#[cfg(feature = "v8")]
use crate::src::wasm::baseline::liftoff_assembler::{FreezeCacheState, LiftoffAssembler};
#[cfg(feature = "v8")]
use crate::src::wasm::baseline::liftoff_compiler::{LiftoffCompiler, OolTrapLabel, TraceFunctionExit};
#[cfg(feature = "v8")]
use crate::src::wasm::baseline::liftoff_register::LiftoffRegister;
#[cfg(feature = "v8")]
use crate::src::wasm::code_space_access::CodeSpaceWriteScope;
#[cfg(feature = "v8")]
use crate::src::wasm::compilation_environment::CompilationEnv;
#[cfg(feature = "v8")]
use crate::src::wasm::function_body_decoder_impl::WasmFullDecoderLiftoffCompiler;
#[cfg(feature = "v8")]
use crate::src::wasm::function_compiler::{WasmCompilationResult, WasmCompilationUnit};
#[cfg(feature = "v8")]
use crate::src::wasm::fuzzing::random_module_generation::GeneratorRecursionScope;
#[cfg(feature = "v8")]
use crate::src::wasm::module_compiler::CompileLazyTimingScope;
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::{ModuleTypeIndex, ValueKind, ValueType};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_manager::NativeModule;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_init_expr::WasmInitExpr;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_module::{AddressType, CompilationPriority, ModuleWireBytes};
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
use crate::src::zone::zone_containers::{ZoneMapLess, ZoneVector, ZoneVectorVariable};
#[cfg(feature = "v8")]
use crate::src::zone::zone_list::ZoneList;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct bad_optional_access {
    pub base: exception,
}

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
    unsafe fn destroy(this: *mut bad_optional_access) { destroy_44(this) }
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
pub unsafe fn eq(__x: *const optional<i32>, __y: *const optional<i32>) -> bool {
    if (*__x).to_bool() != (*__y).to_bool() {
        return false;
    }
    if !(*__x).to_bool() {
        return true;
    }
    *optional::<i32>::deref(__x) == *optional::<i32>::deref(__y)
}

pub trait Eq<T>: Sized {
    unsafe fn eq(__x: Self, __v: *const T) -> bool;
}

#[cfg(feature = "unittests")]
impl Eq<optional<FakeH1>> for *const optional<FakeH1> {
    #[inline(always)]
    unsafe fn eq(__x: Self, __y: Self) -> bool { eq_fake_h1(__x, __y) }
}

#[cfg(feature = "unittests")]
impl Eq<optional<FakeH2>> for *const optional<FakeH2> {
    #[inline(always)]
    unsafe fn eq(__x: Self, __y: Self) -> bool { eq_fake_h2(__x, __y) }
}

// [optional.nullops] Comparison with nullopt

#[inline]
pub unsafe fn eq_x_2<_Tp: Copy>(__x: optional<_Tp>, p2: nullopt_t) -> bool { !__x.to_bool() }

#[inline]
pub unsafe fn eq_x<T: Copy>(__x: *const T, p2: nullopt_t) -> bool
where
    T: ToBool,
{
    !<T as ToBool>::to_bool(__x)
}

pub trait Eq_2<_Tp>: Sized {
    unsafe fn eq(__x: Self, __v: *const _Tp) -> bool;
}

// [optional.comp.with.t] Comparison with T

#[inline]
pub unsafe fn eq_x_v(__x: *const optional<u8>, __v: *const u8) -> bool {
    if (*__x).base.base.base.base.base.has_value() {
        return *optional::<u8>::deref(__x) == *__v;
    }
    false
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn eq_x_v_tagged<T: Copy>(__x: *const optional<Tagged<T>>, __v: *const Tagged<T>) -> bool {
    if (*__x).base.base.base.base.base.has_value() {
        return (*optional::<Tagged<T>>::deref(__x)).base.base.eq((*__v).base.base);
    }
    false
}

#[cfg(feature = "v8")]
impl Eq_2<IsolatePriority> for *const optional<IsolatePriority> {
    #[inline(always)]
    unsafe fn eq(__x: Self, __v: *const IsolatePriority) -> bool { eq_v_isolate_priority(__x, __v) }
}

impl Eq_2<u8> for *const optional<u8> {
    #[inline(always)]
    unsafe fn eq(__x: Self, __v: *const u8) -> bool { eq_x_v(__x, __v) }
}

#[cfg(feature = "v8")]
impl<T: Copy> Eq<Tagged<T>> for *const optional<Tagged<T>> {
    #[inline(always)]
    unsafe fn eq(__x: Self, __v: *const Tagged<T>) -> bool { eq_x_v_tagged::<T>(__x, __v) }
}

pub trait Eq_3<_Up>: Sized {
    unsafe fn eq(__v: Self, __x: *const optional<_Up>) -> bool;
}

#[cfg(feature = "v8")]
impl Eq_3<i32> for *const i32 {
    #[inline(always)]
    unsafe fn eq(__v: Self, __x: *const optional<i32>) -> bool { eq_i32(__v, __x) }
}

#[cfg(feature = "unittests")]
impl Eq_3<usize> for *const u32 {
    #[inline(always)]
    unsafe fn eq(__v: Self, __x: *const optional<usize>) -> bool { eq_u32(__v, __x) }
}

#[inline]
pub unsafe fn make_optional<_Tp: Copy>(__v: _Tp) -> optional<_Tp> { optional::<_Tp>::from_v(__v) }

pub trait MakeOptional<_Tp>: Sized {
    unsafe fn make_optional(ret: Self, __v: *mut _Tp);
}

#[inline]
pub unsafe fn make_optional_2<_Tp: Copy>(
    ret: *mut optional_2<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>,
    __v: *mut _Tp,
) where
    _Tp: modules_fuzztest::New<*mut _Tp, false, (), (), (), false>,
{
    *ret = optional_2::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::from_v(__v);
}

#[inline]
pub unsafe fn make_optional_3<_Tp: Copy>(__v: *mut _Tp) -> optional<_Tp> { optional::<_Tp>::from_v_5(__v) }

#[cfg(feature = "v8")]
impl MakeOptional<basic_string<i8>> for *mut OptionalStringBasicString {
    #[inline(always)]
    unsafe fn make_optional(ret: Self, __v: *mut basic_string<i8>) {
        crate::src::copies::lib::optional::make_optional(ret, __v)
    }
}

impl<T: Copy> MakeOptional<unique_ptr<T, default_delete<T>>>
    for *mut optional_2<
        unique_ptr<T, default_delete<T>>,
        __optional_move_base<
            unique_ptr<T, default_delete<T>>,
            __optional_destruct_base<unique_ptr<T, default_delete<T>>>,
        >,
    >
{
    #[inline(always)]
    unsafe fn make_optional(ret: Self, __v: *mut unique_ptr<T, default_delete<T>>) {
        make_optional_2::<unique_ptr<T, default_delete<T>>>(ret, __v)
    }
}

#[cfg(feature = "v8")]
impl MakeOptional<OwnedRelativeTo> for *mut optional_2<OwnedRelativeTo, OptionalMoveBaseOwnedRelativeTo> {
    #[inline(always)]
    unsafe fn make_optional(ret: Self, __v: *mut OwnedRelativeTo) { make_optional_2::<OwnedRelativeTo>(ret, __v) }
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
    pub unsafe fn __null_state(&self) -> *mut i8 { &raw const self.__val as *mut i8 }
}

#[cfg(feature = "v8")]
pub type OptionalDestructBaseInternalScope = __optional_destruct_base<
    StatsCollectorInternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>,
>;

#[cfg(feature = "unittests")]
pub type OptionalDestructBaseStringDictionaryEntry = __optional_destruct_base<DictionaryEntry<basic_string<i8>>>;

#[cfg(feature = "v8")]
pub type OptionalDestructBaseFn = __optional_destruct_base<function<*const __policy_storage, *mut Node>>;

pub type OptionalDestructBaseJitPageReference = __optional_destruct_base<pair<JitPageReference, JitPageReference>>;

#[cfg(feature = "unittests")]
pub type OptionalDestructBaseCopyableAnyTuple = __optional_destruct_base<tuple_2<CopyableAny, CopyableAny>>;

#[cfg(feature = "unittests")]
pub type OptionalDestructBaseElementOfImplCorpusTypeTupleFalse =
    __optional_destruct_base<tuple_2<ElementOfImplCorpusType, CopyableAny>>;

pub type OptionalDestructBaseI32ListTuple = __optional_destruct_base<tuple_2<ListI32Allocator, ListI32Allocator>>;

#[cfg(feature = "unittests")]
pub type OptionalDestructBaseElementOfImplCorpusTypeTupleVariantTupleListTuple = __optional_destruct_base<
    tuple_2<
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
    >,
>;

#[cfg(feature = "unittests")]
pub type OptionalDestructBaseTuple = __optional_destruct_base<tuple_2<ListVariant, ElementOfImplCorpusType>>;

pub type OptionalDestructBaseStringTuple = __optional_destruct_base<tuple<basic_string<i8>>>;

#[cfg(feature = "unittests")]
pub type OptionalDestructBaseCopyableAnyTupleTuple = __optional_destruct_base<tuple<tuple<CopyableAny>>>;

pub type OptionalDestructBaseI32VectorTuple = __optional_destruct_base<tuple_2<VectorI32Allocator, i32>>;

#[cfg(feature = "v8")]
pub type OptionalDestructBaseValueNode = __optional_destruct_base<SmallVector<*mut ValueNode, 8>>;

#[cfg(feature = "v8")]
pub type OptionalDestructBaseI32ZoneMap = __optional_destruct_base<ZoneMapLess<i32, i32>>;

#[cfg(feature = "v8")]
pub type OptionalDestructBaseBoolZoneVectorZoneVector = __optional_destruct_base<ZoneVector<ZoneVector<bool>>>;

#[cfg(feature = "v8")]
pub type OptionalDestructBaseSubgraphBaseLabel =
    __optional_destruct_base<SubgraphBaseLabel<MaglevSubGraphBuilder, MaglevGraphBuilder>>;

#[cfg(feature = "torque_base")]
pub type OptionalDestructBaseStringStack = __optional_destruct_base<Stack<basic_string<i8>>>;

impl<_Tp: Copy> __optional_destruct_base<_Tp> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        _Tp: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        if (*this).__engaged {
            <_Tp as modules_fuzztest::Destroy<(), (), (), 0, 0, 0>>::destroy(&raw mut (*this).__val);
        }
    }

    #[inline]
    pub unsafe fn destroy_8(this: *mut Self) {}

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
        _Tp: ConstructCopy<*const _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        <_Tp as ConstructCopy<*const _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            &raw mut (*this).__val,
            __args,
        );
        (*this).__engaged = true;
    }

    #[inline]
    pub unsafe fn construct_with_in_place_t<T: Copy, const N: usize>(this: *mut Self, p1: in_place_t, __args: T)
    where
        _Tp: ConstructCopy<T, N, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        <_Tp as ConstructCopy<T, N, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            &raw mut (*this).__val,
            __args,
        );
        (*this).__engaged = true;
    }

    #[inline]
    pub unsafe fn with_in_place_t_ref(p1: in_place_t, __args: *mut _Tp) -> Self
    where
        _Tp: modules_fuzztest::New<*const _Tp, false, (), (), (), false>,
    {
        Self {
            __val: <_Tp as modules_fuzztest::New<*const _Tp, false, (), (), (), false>>::new(__args),
            __engaged: true,
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t<T: Copy>(p1: in_place_t, __args: T) -> Self
    where
        _Tp: modules_fuzztest::New<T, false, (), (), (), false>,
    {
        Self { __val: <_Tp as modules_fuzztest::New<T, false, (), (), (), false>>::new(__args), __engaged: true }
    }

    #[inline]
    pub unsafe fn construct_with_in_place_t_2<T: Copy>(this: *mut Self, p1: in_place_t, __args: *mut T)
    where
        _Tp: Construct_13<T>,
    {
        <_Tp as Construct_13<T>>::construct(&raw mut (*this).__val, *__args);
        (*this).__engaged = true;
    }

    #[inline]
    pub unsafe fn reset(this: *mut Self)
    where
        _Tp: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        if (*this).__engaged {
            <_Tp as modules_fuzztest::Destroy<(), (), (), 0, 0, 0>>::destroy(&raw mut (*this).__val);
            (*this).__engaged = false;
        }
    }

    #[inline]
    pub unsafe fn reset_3(this: *mut Self) {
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
    pub unsafe fn reset_2(this: *mut Self) {
        if (*this).__engaged {
            list::<T, allocator<T>>::destroy(&raw mut (*this).__val);
            (*this).__engaged = false;
        }
    }
}

impl<T: Copy> __optional_destruct_base<tuple_2<usize, T>> {
    #[inline]
    pub unsafe fn destroy_3(this: *mut Self)
    where
        T: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        if (*this).__engaged {
            tuple_2::<usize, T>::destroy_2(&raw mut (*this).__val);
        }
    }
}

impl<T: Copy> __optional_destruct_base<tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>> {
    #[inline]
    pub unsafe fn destroy_4(this: *mut Self) {
        if (*this).__engaged {
            tuple_2::<list<T, allocator<T>>, list<T, allocator<T>>>::destroy_3(&raw mut (*this).__val);
        }
    }
}

impl<T: Copy, U: Copy> __optional_destruct_base<tuple_2<T, U>> {
    #[inline]
    pub unsafe fn destroy_5(this: *mut Self)
    where
        T: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        if (*this).__engaged {
            tuple_2::<T, U>::destroy_4(&raw mut (*this).__val);
        }
    }
}

impl<T: Copy> __optional_destruct_base<unique_ptr<T, default_delete<T>>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn destroy_6(this: *mut Self)
    where
        T: OperatorDelete,
    {
        if (*this).__engaged {
            unique_ptr::<T, default_delete<T>>::destroy_7(&raw mut (*this).__val);
        }
    }
}

impl<T: Copy> __optional_destruct_base<vector<T, allocator<T>>> {
    #[inline]
    pub unsafe fn destroy_7(this: *mut Self) {
        if (*this).__engaged {
            vector::<T, allocator<T>>::destroy_3(&raw mut (*this).__val);
        }
    }
}

impl __optional_destruct_base<basic_string<i8>> {
    #[inline]
    pub unsafe fn construct_with_in_place_t_i8_array<const N: usize>(
        this: *mut Self,
        p1: in_place_t,
        __args: *const [i8; N],
    ) {
        <basic_string<i8>>::construct_with_s(&raw mut (*this).__val, __args as *const i8, rt::zeroed!(allocator<i8>));
        (*this).__engaged = true;
    }
}

#[cfg(feature = "v8")]
impl __optional_destruct_base<Zone> {
    #[inline]
    pub unsafe fn construct_with_in_place_t_accounting_allocator<const N: usize>(
        this: *mut Self,
        p1: in_place_t,
        __args: *mut AccountingAllocator,
        __args_3: *const [i8; N],
    ) {
        Zone::construct(&raw mut (*this).__val, __args, __args_3 as *const i8);
        (*this).__engaged = true;
    }
}

impl rt::Destroy for __optional_destruct_base<basic_string<i8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base<basic_string<i8>>) {
        __optional_destruct_base::<basic_string<i8>>::destroy(this)
    }
}

pub trait New_2: Sized {
    unsafe fn new() -> Self;
}

pub trait Construct_6: Sized {
    unsafe fn construct(this: *mut Self);
}

impl<_Tp: Copy> New_2 for __optional_destruct_base<_Tp> {
    #[inline(always)]
    unsafe fn new() -> Self { __optional_destruct_base::<_Tp>::new() }
}

impl<_Tp: Copy> Construct_6 for __optional_destruct_base<_Tp> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { __optional_destruct_base::<_Tp>::construct(this) }
}

pub trait Construct_3<T, _Args0, const N: usize>: Sized {
    unsafe fn construct(this: *mut Self, p1: in_place_t, __args: T);
}

pub trait New_5<T, _Args0>: Sized {
    unsafe fn new(p1: in_place_t, __args: T) -> Self;
}

impl<T: Copy, U: Copy, _Tp: Copy, const N: usize> Construct_3<T, U, N> for __optional_destruct_base<_Tp>
where
    _Tp: ConstructCopy<T, N, (), (), (), (), (), (), (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: in_place_t, __args: T) {
        __optional_destruct_base::<_Tp>::construct_with_in_place_t::<T, N>(this, p1, __args)
    }
}

impl<T: Copy, U: Copy, _Tp: Copy> New_5<T, U> for __optional_destruct_base<_Tp>
where
    _Tp: modules_fuzztest::New<T, false, (), (), (), false>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, __args: T) -> Self {
        __optional_destruct_base::<_Tp>::with_in_place_t::<T>(p1, __args)
    }
}

pub trait Reset: Sized {
    unsafe fn reset(this: *mut Self);
}

impl<_Tp: Copy> Reset for __optional_destruct_base<_Tp>
where
    _Tp: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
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
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        *(&raw mut (*this).__val as *mut OptionalDestructBaseUnion<_Tp>) =
            *(&raw mut (*p1).__val as *mut OptionalDestructBaseUnion<_Tp>);
        (*this).__engaged = (*p1).__engaged;
        this
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self {
        *(&raw mut (*this).__val as *mut OptionalDestructBaseUnion<_Tp>) =
            *(&raw const (*p1).__val as *const OptionalDestructBaseUnion<_Tp>);
        (*this).__engaged = (*p1).__engaged;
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
    pub unsafe fn with_in_place_t_2(p1: in_place_t, __args: *const _Tp) -> Self {
        Self { __val: *__args, __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_3(p1: in_place_t, __args: *mut _Tp) -> Self {
        Self { __val: *__args, __engaged: true }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn with_in_place_t_4<T: Copy>(p1: in_place_t, __args: T) -> Self
    where
        _Tp: maybe_handles::New<T>,
    {
        Self { __val: <_Tp as maybe_handles::New<T>>::new(__args), __engaged: true }
    }

    #[inline]
    pub unsafe fn with_in_place_t_5<T: Copy, U: Copy>(p1: in_place_t, __args: T) -> Self
    where
        _Tp: v8_local_handle::New<T, U>,
    {
        Self { __val: <_Tp as v8_local_handle::New<T, U>>::new(__args), __engaged: true }
    }

    #[inline]
    pub unsafe fn reset(this: *mut Self) {
        if (*this).__engaged {
            (*this).__engaged = false;
        }
    }
}

pub type OptionalDestructBaseI32Array = OptionalDestructBaseTrue<array<i32, 4>>;

pub type OptionalDestructBaseU8Array = OptionalDestructBaseTrue<array<u8, 16>>;

pub type OptionalDestructBaseI32Pair = OptionalDestructBaseTrue<pair<i32, i32>>;

pub type OptionalDestructBaseU32 = OptionalDestructBaseTrue<pair<u32, u32>>;

pub type OptionalDestructBaseUsize = OptionalDestructBaseTrue<pair<usize, usize>>;

#[cfg(feature = "v8")]
pub type OptionalDestructBaseMaybeObjectHandle = OptionalDestructBaseTrue<pair<MaybeObjectHandle, MaybeObjectHandle>>;

#[cfg(feature = "v8")]
pub type OptionalDestructBaseContextRef = OptionalDestructBaseTrue<pair<ContextRef, usize>>;

#[cfg(feature = "v8")]
pub type OptionalDestructBaseNodeU32 = OptionalDestructBaseTrue<pair<*mut Node, u32>>;

#[cfg(feature = "v8")]
pub type OptionalDestructBaseNodeUsize = OptionalDestructBaseTrue<pair<*mut Node, usize>>;

#[cfg(feature = "v8")]
pub type OptionalDestructBaseUseInterval = OptionalDestructBaseTrue<pair<UseInterval, UseInterval>>;

#[cfg(feature = "v8")]
pub type OptionalDestructBaseModuleTypeIndex = OptionalDestructBaseTrue<pair<ModuleTypeIndex, u32>>;

pub type OptionalDestructBaseStringView = OptionalDestructBaseTrue<basic_string_view<i8, CharTraitsI8>>;

pub type OptionalDestructBaseElementOfImplCorpusTypeTupleTrue =
    OptionalDestructBaseTrue<tuple_2<ElementOfImplCorpusType, u8>>;

pub type OptionalDestructBaseElementOfImplCorpusTypeTupleTuple = OptionalDestructBaseTrue<tuple<tuple<usize>>>;

#[cfg(feature = "unittests")]
pub type OptionalDestructBaseElementOfImplCorpusTypeTupleVariantTupleVariantTuple =
    OptionalDestructBaseTrue<tuple_2<VariantElementOfImplCorpusTypeTupleTuple, bool>>;

pub type OptionalDestructBaseU8Tuple = OptionalDestructBaseTrue<tuple_2<u8, ElementOfImplCorpusType>>;

#[cfg(feature = "v8")]
pub type OptionalDestructBaseMap = OptionalDestructBaseTrue<tuple<V<Map>>>;

#[cfg(feature = "v8")]
pub type OptionalDestructBaseJSRegExpFlag = OptionalDestructBaseTrue<Flags<JSRegExpFlag, u32>>;

#[cfg(feature = "v8")]
pub type OptionalDestructBaseJSDispatchHandle = OptionalDestructBaseTrue<StrongAlias<JSDispatchHandleAliasTag, u32>>;

#[cfg(feature = "v8")]
pub type OptionalDestructBaseResizableFlag = OptionalDestructBaseTrue<StrongAlias<ResizableFlagTag, bool>>;

#[cfg(feature = "v8")]
pub type OptionalDestructBaseAllowHandleDereference = OptionalDestructBaseTrue<
    PerThreadAssertScopeEmpty_2<true, { PerThreadAssertType::HANDLE_DEREFERENCE_ASSERT as u32 }>,
>;

#[cfg(feature = "v8")]
pub type OptionalDestructBaseFreelistHead = OptionalDestructBaseTrue<FreelistHead<CppHeapPointerTableEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type OptionalDestructBaseFreelistHead_2 =
    OptionalDestructBaseTrue<FreelistHead<ExternalPointerTableEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type OptionalDestructBaseFreelistHead_3 = OptionalDestructBaseTrue<FreelistHead<JSDispatchEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type OptionalDestructBaseFreelistHead_4 =
    OptionalDestructBaseTrue<FreelistHead<TrustedPointerTableEntry, 67108864>>;

#[cfg(feature = "v8")]
pub type OptionalDestructBaseSmi = OptionalDestructBaseTrue<TaggedUnion<UnionSwissNameDictionary, TaggedObject>>;

#[cfg(feature = "v8")]
pub type OptionalDestructBaseU8VectorZoneList = OptionalDestructBaseTrue<ZoneList<Vector<u8>>>;

#[cfg(feature = "v8")]
pub type OptionalDestructBaseU16 = OptionalDestructBaseTrue<ZoneList<Vector<u16>>>;

#[cfg(feature = "v8")]
pub type OptionalDestructBaseKnownCondition = OptionalDestructBaseTrue<
    KnownCondition<EmitProjectionReducer<ValueNumberingReducerLoopStackCheckElisionReducerLateLoadEliminationReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalDestructBaseKnownCondition_2 = OptionalDestructBaseTrue<
    KnownCondition<EmitProjectionReducer<ValueNumberingReducerMachineOptimizationReducerBranchEliminationReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalDestructBaseKnownCondition_3 =
    OptionalDestructBaseTrue<KnownCondition<LateLoadEliminationReducer_2<WasmCodeCoverageReducer>>>;

#[cfg(feature = "unittests")]
pub type OptionalDestructBaseKnownCondition_4 = OptionalDestructBaseTrue<
    KnownCondition<MachineOptimizationReducer<EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalDestructBaseSnapshotTableSnapshot =
    OptionalDestructBaseTrue<SnapshotTableSnapshot<OpIndex, VariableData>>;

#[cfg(feature = "v8")]
pub type OptionalDestructBaseSnapshotTableSnapshot_2 =
    OptionalDestructBaseTrue<SnapshotTableSnapshot<StoreObservability, MaybeRedundantStoresKeyData>>;

#[cfg(feature = "v8")]
pub type OptionalDestructBaseBoolSnapshotTableKey = OptionalDestructBaseTrue<SnapshotTableKey<bool, NoKeyData>>;

#[cfg(feature = "v8")]
pub type OptionalDestructBaseType = OptionalDestructBaseTrue<SnapshotTableKey<Type, NoKeyData>>;

#[cfg(feature = "v8")]
pub type OptionalDestructBaseWord32 = OptionalDestructBaseTrue<V<WordWithBits<32>>>;

#[cfg(feature = "v8")]
pub type OptionalDestructBaseSubgraphBaseVariable =
    OptionalDestructBaseTrue<SubgraphBaseVariable<MaglevSubGraphBuilder, MaglevGraphBuilder>>;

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
    pub unsafe fn new_3() -> Self { Self { __val: std::ptr::null::<T>(), __engaged: false } }
}

impl<T: Copy> OptionalDestructBaseTrue<*mut T> {
    #[inline]
    pub unsafe fn new_4() -> Self { Self { __val: std::ptr::null_mut::<T>(), __engaged: false } }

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

impl OptionalDestructBaseStringView {
    #[inline]
    pub unsafe fn with_in_place_t_i8<const N: usize>(p1: in_place_t, __args: *const [i8; N]) -> Self {
        Self { __val: basic_string_view::<i8, CharTraitsI8>::from_s(__args as *const i8), __engaged: true }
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

#[cfg(feature = "v8")]
impl OptionalDestructBaseTrue<TNode<JSReceiver>> {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn with_in_place_t_checked_node<T: Copy>(
        p1: in_place_t,
        __args: *mut CodeAssemblerCheckedNode<T, true>,
    ) -> Self {
        Self { __val: <CodeAssemblerCheckedNode<T, true>>::to_js_receiver_t_node(__args), __engaged: true }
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

impl<_Tp: Copy> Construct_6 for OptionalDestructBaseTrue<_Tp> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { OptionalDestructBaseTrue::<_Tp>::construct(this) }
}

impl<_Tp: Copy, T: Copy> New_5<_Tp, T> for OptionalDestructBaseTrue<_Tp> {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, __args: _Tp) -> Self { OptionalDestructBaseTrue::<_Tp>::with_in_place_t(p1, __args) }
}

impl Construct_3<*mut MemoryRegion, MemoryRegion, 0> for OptionalDestructBaseTrue<MemoryRegion> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: in_place_t, __args: *mut MemoryRegion) {
        OptionalDestructBaseTrue::<MemoryRegion>::construct_with_in_place_t(this, p1, __args)
    }
}

#[cfg(feature = "v8")]
impl Construct_3<*mut BasicBlockRef, *mut *mut BasicBlockRef, 0> for OptionalDestructBaseTrue<BasicBlockRef> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: in_place_t, __args: *mut BasicBlockRef) {
        OptionalDestructBaseTrue::<BasicBlockRef>::construct_with_in_place_t(this, p1, __args)
    }
}

impl<_Tp: Copy> Reset for OptionalDestructBaseTrue<_Tp> {
    #[inline(always)]
    unsafe fn reset(this: *mut Self) { OptionalDestructBaseTrue::<_Tp>::reset(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base<_Tp, T> {
    pub base: T,
    pub _of: std::marker::PhantomData<_Tp>,
}

#[cfg(feature = "v8")]
pub type OptionalStorageBaseMakeType = __optional_storage_base<MakeType, OptionalDestructBaseTrue<MakeType>>;

impl<_Tp: Copy, T: Copy> __optional_storage_base<_Tp, T> {
    #[inline]
    pub unsafe fn with_in_place_t_and_<U: Copy, V: Copy>(p1: in_place_t, p2: U) -> Self
    where
        T: New_5<U, V>,
    {
        Self { base: <T as New_5<U, V>>::new(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new() -> Self
    where
        T: New_2,
    {
        Self { base: <T as New_2>::new(), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self)
    where
        T: Construct_6,
    {
        <T as Construct_6>::construct(this as *mut T);
    }

    #[inline]
    pub unsafe fn construct_with_in_place_t<U: Copy, V: Copy, const N: usize>(this: *mut Self, p1: in_place_t, p2: U)
    where
        T: Construct_3<U, V, N>,
    {
        <T as Construct_3<U, V, N>>::construct(this as *mut T, p1, p2);
    }
}

pub type OptionalStorageBaseUCollationResult = __optional_storage_base<i32, OptionalDestructBaseTrue<i32>>;

impl OptionalStorageBaseUCollationResult {
    #[inline]
    pub unsafe fn new_2() -> Self {
        Self { base: OptionalDestructBaseTrue::<i32>::new_2(), _of: std::marker::PhantomData }
    }
}

pub type OptionalStorageBaseCord = __optional_storage_base<Cord, __optional_destruct_base<Cord>>;

impl<_Tp: Copy> __optional_storage_base<_Tp, __optional_destruct_base<_Tp>> {
    #[inline]
    pub unsafe fn construct_with_in_place_t_ref(this: *mut Self, p1: in_place_t, p2: *mut _Tp)
    where
        _Tp: ConstructCopy<*const _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0>,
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
        _Tp: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        __optional_destruct_base::<_Tp>::destroy(this as *mut __optional_destruct_base<_Tp>);
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__ref(p1: in_place_t, p2: *mut _Tp) -> Self
    where
        _Tp: modules_fuzztest::New<*const _Tp, false, (), (), (), false>,
    {
        Self { base: __optional_destruct_base::<_Tp>::with_in_place_t_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn construct_with_in_place_t_3<T: Copy>(this: *mut Self, p1: in_place_t, p2: *mut T)
    where
        _Tp: Construct_13<T>,
    {
        __optional_destruct_base::<_Tp>::construct_with_in_place_t_2::<T>(
            this as *mut __optional_destruct_base<_Tp>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn destroy_8(this: *mut Self) {
        __optional_destruct_base::<_Tp>::destroy_8(this as *mut __optional_destruct_base<_Tp>);
    }

    #[inline]
    pub unsafe fn has_value_2(this: *const Self) -> bool { (*this).base.__engaged }

    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut _Tp { &raw mut (*this).base.__val }

    #[inline]
    pub unsafe fn __get_const_2(this: *const Self) -> *const _Tp { &raw const (*this).base.__val }

    #[inline]
    pub unsafe fn __get_3(this: *mut Self) -> *mut _Tp { &raw mut (*this).base.__val }

    #[inline]
    pub unsafe fn __construct_5<T: Copy, U: Copy>(this: *mut Self, __args: T, __args_2: U)
    where
        _Tp: address_region::New<T, U>,
    {
        __construct_at_ptr_ptr::<_Tp, T, U>(&raw mut (*this).base.__val, __args, __args_2);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_8<T: Copy>(this: *mut Self, __args: T)
    where
        _Tp: modules_fuzztest::New<T, false, (), (), (), false>,
    {
        __construct_at_ptr_3::<_Tp, T, false>(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_9<T: Copy>(this: *mut Self, __args: T)
    where
        _Tp: ConstructCopy<T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        __construct_at_ptr_2::<_Tp, T, 0, 0>(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_10<T: Copy>(this: *mut Self, __args: T)
    where
        _Tp: modules_fuzztest::New<T, false, (), (), (), false>,
    {
        __construct_at_ptr_11::<_Tp, T>(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_list(this: *mut Self, __args: *mut _Tp)
    where
        _Tp: ConstructCopy<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        __construct_at_list::<_Tp, *mut _Tp>(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_13<T: Copy>(this: *mut Self, __args: T)
    where
        _Tp: ConstructCopy<T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        __construct_at_ptr_9::<_Tp, T>(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __construct_in_place_index_t_2<const N: usize, T: Copy, _Args1: Copy>(
        this: *mut Self,
        __args: in_place_index_t<N>,
        __args_2: T,
    ) where
        _Tp: variant::New_3<N, T, _Args1>,
    {
        __construct_at_in_place_index_t_variant_ptr::<_Tp, N, T, _Args1>(&raw mut (*this).base.__val, __args, __args_2);
        (*this).base.__engaged = true;
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __construct_in_place_index_t_3<const N: usize, _Args1: Copy>(
        this: *mut Self,
        __args: in_place_index_t<N>,
        __args_2: *mut _Args1,
    ) where
        _Tp: variant::Construct_3<N, _Args1>,
    {
        __construct_at_in_place_index_t_variant_ptr_2::<_Tp, N, _Args1>(&raw mut (*this).base.__val, __args, __args_2);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_ref(this: *mut Self, __args: *mut _Tp)
    where
        _Tp: ConstructCopy<*const _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        __construct_at_ref_ptr::<_Tp>(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __construct_14<T: Copy>(this: *mut Self, __args: *mut T)
    where
        _Tp: v8_locker::Construct<T>,
    {
        __construct_at_ptr_14::<_Tp, T>(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_4<T: Copy, U: Copy, V: Copy, _Args0: Copy, _Args1: Copy, _Args2: Copy, W: Copy>(
        this: *mut Self,
        __args: T,
        __args_2: U,
        __args_3: V,
    ) where
        *mut _Tp: ConstructAt_11<T, U, V, _Args0, _Args1, _Args2, W>,
    {
        <*mut _Tp as ConstructAt_11<T, U, V, _Args0, _Args1, _Args2, W>>::__construct_at(
            &raw mut (*this).base.__val,
            __args,
            __args_2,
            __args_3,
        );
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_ptr<T: Copy, _Args1: Copy, _Args2: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        __args: *mut T,
        __args_2: _Args1,
        __args_3: _Args2,
        __args_4: U,
        __args_5: V,
    ) where
        *mut _Tp: ConstructAt_8<*mut T, _Args1, _Args2, U, V, (), ()>,
    {
        __construct_at_4::<_Tp, *mut T, _Args1, _Args2, U, V, (), ()>(
            &raw mut (*this).base.__val,
            __args,
            __args_2,
            __args_3,
            __args_4,
            __args_5,
        );
        (*this).base.__engaged = true;
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __construct_6<T: Copy, U: Copy, V: Copy>(this: *mut Self, __args: *mut T, __args_2: U)
    where
        _Tp: assembler::New<V, U>,
    {
        __construct_at_ptr_ptr_5::<_Tp, T, U, V>(&raw mut (*this).base.__val, __args, __args_2);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_3(this: *mut Self)
    where
        _Tp: json_parser::Construct,
    {
        __construct_at_ptr_18::<_Tp>(&raw mut (*this).base.__val);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_move_2(this: *mut Self, __args: *mut _Tp)
    where
        _Tp: ConstructCopy<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        __construct_at_ptr_move::<_Tp>(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_ref_2(this: *mut Self, __args: *mut _Tp)
    where
        _Tp: ConstructCopy<*const _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        __construct_at_ptr_6::<_Tp>(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_from_optional_move_base(
        this: *mut Self,
        __opt: *mut __optional_move_base<_Tp, __optional_destruct_base<_Tp>>,
    ) where
        _Tp: ConstructCopy<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        if Self::has_value_2(__opt as *const Self) {
            Self::__construct_9::<*mut _Tp>(this, Self::__get_3(__opt as *mut Self));
        }
    }

    #[inline]
    pub unsafe fn __construct_from_optional_move_base_2(
        this: *mut Self,
        __opt: *mut __optional_move_base<_Tp, __optional_destruct_base<_Tp>>,
    ) where
        _Tp: modules_fuzztest::New<*mut _Tp, false, (), (), (), false>,
    {
        if Self::has_value_2(__opt as *const Self) {
            Self::__construct_8::<*mut _Tp>(this, Self::__get_3(__opt as *mut Self));
        }
    }

    #[inline]
    pub unsafe fn __construct_from_fn_fn_function___optional_copy_base(
        this: *mut Self,
        __opt: *const OptionalCopyBaseFalse<_Tp, __optional_destruct_base<_Tp>>,
    ) where
        _Tp: modules_fuzztest::New<*const _Tp, false, (), (), (), false>,
    {
        if Self::has_value_2(__opt as *const Self) {
            Self::__construct_8::<*const _Tp>(this, Self::__get_const_2(__opt as *const Self));
        }
    }

    #[inline]
    pub unsafe fn __construct_from_optional_move_base_3(
        this: *mut Self,
        __opt: *mut __optional_move_base<_Tp, __optional_destruct_base<_Tp>>,
    ) where
        _Tp: modules_fuzztest::New<*mut _Tp, false, (), (), (), false>,
    {
        if Self::has_value_2(__opt as *const Self) {
            Self::__construct_10::<*mut _Tp>(this, Self::__get_3(__opt as *mut Self));
        }
    }

    #[inline]
    pub unsafe fn __construct_from_optional_copy_base(
        this: *mut Self,
        __opt: *const OptionalCopyBaseFalse<_Tp, __optional_destruct_base<_Tp>>,
    ) where
        _Tp: ConstructCopy<*const _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        if Self::has_value_2(__opt as *const Self) {
            Self::__construct_13::<*const _Tp>(this, Self::__get_const_2(__opt as *const Self));
        }
    }

    #[inline]
    pub unsafe fn __construct_from(
        this: *mut Self,
        __opt: *mut __optional_move_base<_Tp, __optional_destruct_base<_Tp>>,
    ) where
        _Tp: ConstructCopy<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        if Self::has_value_2(__opt as *const Self) {
            Self::__construct_13::<*mut _Tp>(this, Self::__get_3(__opt as *mut Self));
        }
    }

    #[inline]
    pub unsafe fn __assign_from(
        this: *mut Self,
        __opt: *mut OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>,
    ) where
        _Tp: modules_fuzztest::AssignMove<*mut _Tp, (), ()>
            + ConstructCopy<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0>
            + modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        if (*this).base.__engaged == Self::has_value_2(__opt as *const Self) {
            if (*this).base.__engaged {
                <_Tp as modules_fuzztest::AssignMove<*mut _Tp, (), ()>>::assign_move(
                    &raw mut (*this).base.__val,
                    Self::__get_3(__opt as *mut Self),
                );
            }
        } else if (*this).base.__engaged {
            __optional_destruct_base::<_Tp>::reset(this as *mut __optional_destruct_base<_Tp>);
        } else {
            Self::__construct_9::<*mut _Tp>(this, Self::__get_3(__opt as *mut Self));
        }
    }

    #[inline]
    pub unsafe fn __assign_from_optional_move_assign_base(
        this: *mut Self,
        __opt: *mut OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>,
    ) where
        _Tp: modules_fuzztest::AssignMove<*mut _Tp, (), ()>
            + ConstructCopy<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0>
            + modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        if (*this).base.__engaged == Self::has_value_2(__opt as *const Self) {
            if (*this).base.__engaged {
                <_Tp as modules_fuzztest::AssignMove<*mut _Tp, (), ()>>::assign_move(
                    &raw mut (*this).base.__val,
                    Self::__get_3(__opt as *mut Self),
                );
            }
        } else if (*this).base.__engaged {
            __optional_destruct_base::<_Tp>::reset(this as *mut __optional_destruct_base<_Tp>);
        } else {
            Self::__construct_13::<*mut _Tp>(this, Self::__get_3(__opt as *mut Self));
        }
    }
}

pub type OptionalStorageBaseDuration = __optional_storage_base<Duration, OptionalDestructBaseTrue<Duration>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseIRObjectSpan =
    __optional_storage_base<Span<IRObject>, OptionalDestructBaseTrue<Span<IRObject>>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseStringFlatHashMap =
    __optional_storage_base<FlatHashMapString, __optional_destruct_base<FlatHashMapString>>;

pub type OptionalStorageBaseStream = __optional_storage_base<Stream, __optional_destruct_base<Stream>>;

pub type OptionalStorageBaseBool = __optional_storage_base<bool, OptionalDestructBaseTrue<bool>>;

pub type OptionalStorageBaseI8 = __optional_storage_base<i8, OptionalDestructBaseTrue<i8>>;

impl OptionalStorageBaseI8 {
    #[inline]
    pub unsafe fn new_2() -> Self {
        Self { base: OptionalDestructBaseTrue::<i8>::new_2(), _of: std::marker::PhantomData }
    }
}

#[cfg(feature = "v8")]
pub type OptionalStorageBaseCompilationDependency =
    __optional_storage_base<*const CompilationDependency, OptionalDestructBaseTrue<*const CompilationDependency>>;

impl<T: Copy> __optional_storage_base<*const T, OptionalDestructBaseTrue<*const T>> {
    #[inline]
    pub unsafe fn new_3() -> Self {
        Self { base: OptionalDestructBaseTrue::<*const T>::new_3(), _of: std::marker::PhantomData }
    }
}

#[cfg(feature = "v8")]
pub type OptionalStorageBaseFieldInfo =
    __optional_storage_base<*const LoadEliminationFieldInfo, OptionalDestructBaseTrue<*const LoadEliminationFieldInfo>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseOperator =
    __optional_storage_base<*const Operator, OptionalDestructBaseTrue<*const Operator>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseSimd128ReplaceLaneOp =
    __optional_storage_base<*const Simd128ReplaceLaneOp, OptionalDestructBaseTrue<*const Simd128ReplaceLaneOp>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseSimd128ShuffleOp =
    __optional_storage_base<*const Simd128ShuffleOp, OptionalDestructBaseTrue<*const Simd128ShuffleOp>>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseAggregateType =
    __optional_storage_base<*const AggregateType, OptionalDestructBaseTrue<*const AggregateType>>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseCallable =
    __optional_storage_base<*const Callable, OptionalDestructBaseTrue<*const Callable>>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseClassType =
    __optional_storage_base<*const ClassType, OptionalDestructBaseTrue<*const ClassType>>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseSpecializationDeclaration = __optional_storage_base<
    *const SpecializationDeclaration,
    OptionalDestructBaseTrue<*const SpecializationDeclaration>,
>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseStructType =
    __optional_storage_base<*const StructType, OptionalDestructBaseTrue<*const StructType>>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseTypePtr =
    __optional_storage_base<*const types::Type, OptionalDestructBaseTrue<*const types::Type>>;

impl<_Tp: Copy> __optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>> {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        OptionalDestructBaseTrue::<_Tp>::assign_move(
            this as *mut OptionalDestructBaseTrue<_Tp>,
            p1 as *mut OptionalDestructBaseTrue<_Tp>,
        );
        this
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self {
        OptionalDestructBaseTrue::<_Tp>::assign(
            this as *mut OptionalDestructBaseTrue<_Tp>,
            p1 as *const OptionalDestructBaseTrue<_Tp>,
        );
        this
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__2(p1: in_place_t, p2: *const _Tp) -> Self {
        Self { base: OptionalDestructBaseTrue::<_Tp>::with_in_place_t_2(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__3(p1: in_place_t, p2: *mut _Tp) -> Self {
        Self { base: OptionalDestructBaseTrue::<_Tp>::with_in_place_t_3(p1, p2), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn with_in_place_t_and__4<T: Copy>(p1: in_place_t, p2: T) -> Self
    where
        _Tp: maybe_handles::New<T>,
    {
        Self { base: OptionalDestructBaseTrue::<_Tp>::with_in_place_t_4::<T>(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__6<T: Copy, U: Copy>(p1: in_place_t, p2: T) -> Self
    where
        _Tp: v8_local_handle::New<T, U>,
    {
        Self { base: OptionalDestructBaseTrue::<_Tp>::with_in_place_t_5::<T, U>(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn has_value(self) -> bool { self.base.__engaged }

    #[inline]
    pub unsafe fn has_value_3(this: *const Self) -> bool { (*this).base.__engaged }

    #[inline]
    pub unsafe fn __get_2(this: *mut Self) -> *mut _Tp { &raw mut (*this).base.__val }

    #[inline]
    pub unsafe fn __get_const(this: *const Self) -> *const _Tp { &raw const (*this).base.__val }

    #[inline]
    pub unsafe fn __get_4(this: *mut Self) -> *mut _Tp { &raw mut (*this).base.__val }

    #[inline]
    pub unsafe fn __construct(this: *mut Self, __args: _Tp) {
        __construct_at::<_Tp>(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_2(this: *mut Self)
    where
        _Tp: scope::New,
    {
        __construct_at_ptr_16::<_Tp>(&raw mut (*this).base.__val);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_11(this: *mut Self, __args: _Tp) {
        __construct_at_ptr_7::<_Tp>(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_12(this: *mut Self, __args: *mut _Tp) {
        __construct_at_ptr_4::<_Tp>(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __construct_in_place_index_t<const N: usize, T: Copy, _Args1: Copy>(
        this: *mut Self,
        __args: in_place_index_t<N>,
        __args_2: T,
    ) where
        _Tp: variant::New_3<N, T, _Args1>,
    {
        __construct_at_in_place_index_t_variant_ptr::<_Tp, N, T, _Args1>(&raw mut (*this).base.__val, __args, __args_2);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_ptr_ref<T: Copy, _Args1: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        __args: T,
        __args_2: _Args1,
        __args_3: U,
    ) where
        *mut _Tp: ConstructAt_16<T, _Args1, U, *mut T, *mut V>,
    {
        <*mut _Tp as ConstructAt_16<T, _Args1, U, *mut T, *mut V>>::__construct_at(
            &raw mut (*this).base.__val,
            __args,
            __args_2,
            __args_3,
        );
        (*this).base.__engaged = true;
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __construct_move<_Args0: Copy>(this: *mut Self, __args: _Args0)
    where
        _Tp: v8_local_handle::New<_Args0, String>,
    {
        __construct_at_ptr_15::<_Tp, _Args0, String>(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_15<T: Copy>(this: *mut Self, __args: T)
    where
        _Tp: modules_fuzztest::New<T, false, (), (), (), false>,
    {
        __construct_at_ptr_3::<_Tp, T, false>(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_7<T: Copy, U: Copy>(this: *mut Self, __args: T, __args_2: U)
    where
        _Tp: address_region::New<T, U>,
    {
        __construct_at_ptr_ptr::<_Tp, T, U>(&raw mut (*this).base.__val, __args, __args_2);
        (*this).base.__engaged = true;
    }
}

pub type OptionalStorageBaseVoid =
    __optional_storage_base<*const rt::c_void, OptionalDestructBaseTrue<*const rt::c_void>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseEmbedderStackState =
    __optional_storage_base<EmbedderStackState, OptionalDestructBaseTrue<EmbedderStackState>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseStackStartMarker =
    __optional_storage_base<StackStartMarker, OptionalDestructBaseTrue<StackStartMarker>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseStackStartScope =
    __optional_storage_base<StackStartScope, __optional_destruct_base<StackStartScope>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseSweptPageState =
    __optional_storage_base<SweptPageState, __optional_destruct_base<SweptPageState>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseBasePage = __optional_storage_base<*mut BasePage, OptionalDestructBaseTrue<*mut BasePage>>;

impl<T: Copy> __optional_storage_base<*mut T, OptionalDestructBaseTrue<*mut T>> {
    #[inline]
    pub unsafe fn new_4() -> Self {
        Self { base: OptionalDestructBaseTrue::<*mut T>::new_4(), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__ptr_move<U: Copy>(p1: in_place_t, p2: *mut U) -> Self {
        Self {
            base: OptionalDestructBaseTrue::<*mut T>::with_in_place_t_ptr::<U>(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __construct_ptr_ptr_move<U: Copy>(this: *mut Self, __args: *mut U) {
        __construct_at_ptr_ptr_ptr_move::<T, U>(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

#[cfg(feature = "v8")]
pub type OptionalStorageBaseCheckedAllocationSampler =
    __optional_storage_base<CheckedAllocationSampler, __optional_destruct_base<CheckedAllocationSampler>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseCollectionType =
    __optional_storage_base<CollectionType, OptionalDestructBaseTrue<CollectionType>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseMemoryRegion =
    __optional_storage_base<page_memory::MemoryRegion, OptionalDestructBaseTrue<page_memory::MemoryRegion>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseGCCycle = __optional_storage_base<GCCycle, OptionalDestructBaseTrue<GCCycle>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseMainThreadIncrementalMark =
    __optional_storage_base<MainThreadIncrementalMark, OptionalDestructBaseTrue<MainThreadIncrementalMark>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseInternalScope = __optional_storage_base<
    StatsCollectorInternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>,
    OptionalDestructBaseInternalScope,
>;

pub type OptionalStorageBaseF64 = __optional_storage_base<f64, OptionalDestructBaseTrue<f64>>;

pub type OptionalStorageBaseF32 = __optional_storage_base<f32, OptionalDestructBaseTrue<f32>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseCopyableAny = __optional_storage_base<CopyableAny, __optional_destruct_base<CopyableAny>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseStringDictionaryEntry =
    __optional_storage_base<DictionaryEntry<basic_string<i8>>, OptionalDestructBaseStringDictionaryEntry>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseI32VectorDictionaryEntry = __optional_storage_base<
    DictionaryEntry<VectorI32Allocator>,
    __optional_destruct_base<DictionaryEntry<VectorI32Allocator>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseU8VectorDictionaryEntry =
    __optional_storage_base<DictionaryEntry<VectorWasmType>, __optional_destruct_base<DictionaryEntry<VectorWasmType>>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseU16VectorDictionaryEntry = __optional_storage_base<
    DictionaryEntry<VectorU16Allocator>,
    __optional_destruct_base<DictionaryEntry<VectorU16Allocator>>,
>;

pub type OptionalStorageBaseElementOfImplCorpusType = __optional_storage_base<usize, OptionalDestructBaseTrue<usize>>;

impl OptionalStorageBaseElementOfImplCorpusType {
    #[inline]
    pub unsafe fn new_2() -> Self {
        Self { base: OptionalDestructBaseTrue::<usize>::new_2(), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__5(p1: in_place_t, p2: i32) -> Self {
        Self { base: OptionalDestructBaseTrue::<usize>::with_in_place_t_i32(p1, p2), _of: std::marker::PhantomData }
    }
}

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseFuzzTestFuzzerImplInput =
    __optional_storage_base<FuzzTestFuzzerImplInput, __optional_destruct_base<FuzzTestFuzzerImplInput>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseRegexpDFAEdge =
    __optional_storage_base<RegexpDFAEdge, OptionalDestructBaseTrue<RegexpDFAEdge>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseThreadStackInfo =
    __optional_storage_base<ThreadStackInfo, OptionalDestructBaseTrue<ThreadStackInfo>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseASTNode = __optional_storage_base<ASTNode, __optional_destruct_base<ASTNode>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseIRObject = __optional_storage_base<IRObject, __optional_destruct_base<IRObject>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseActiveSystemPages =
    __optional_storage_base<ActiveSystemPages, OptionalDestructBaseTrue<ActiveSystemPages>>;

pub type OptionalStorageBaseUnicodeString =
    __optional_storage_base<UnicodeString, __optional_destruct_base<UnicodeString>>;

pub type OptionalStorageBaseIsize = __optional_storage_base<isize, OptionalDestructBaseTrue<isize>>;

pub type OptionalStorageBaseKnownKey = __optional_storage_base<KnownKey, OptionalDestructBaseTrue<KnownKey>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseI32PairAllocator = __optional_storage_base<
    allocator<PairI32ConstGapMoveTargets>,
    OptionalDestructBaseTrue<allocator<PairI32ConstGapMoveTargets>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseI32PairAllocator_2 =
    __optional_storage_base<AllocatorI32PairGapMoveTargets, OptionalDestructBaseTrue<AllocatorI32PairGapMoveTargets>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseI32PairAllocator_3 = __optional_storage_base<
    allocator<PairI32ConstGapMoveTargets_2>,
    OptionalDestructBaseTrue<allocator<PairI32ConstGapMoveTargets_2>>,
>;

pub type OptionalStorageBaseI32Array = __optional_storage_base<array<i32, 4>, OptionalDestructBaseI32Array>;

pub type OptionalStorageBaseU8Array = __optional_storage_base<array<u8, 16>, OptionalDestructBaseU8Array>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseFnFunction = __optional_storage_base<
    function<*mut VectorStringMapAllocator>,
    __optional_destruct_base<function<*mut VectorStringMapAllocator>>,
>;

pub type OptionalStorageBaseFnFunction_2 = __optional_storage_base<
    function<*mut VectorI32SetAllocator>,
    __optional_destruct_base<function<*mut VectorI32SetAllocator>>,
>;

pub type OptionalStorageBaseFnFunction_3 = __optional_storage_base<
    function<*mut VectorStringAllocator>,
    __optional_destruct_base<function<*mut VectorStringAllocator>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseFnFunction_4 = __optional_storage_base<
    function<*mut VectorValueVectorAllocator>,
    __optional_destruct_base<function<*mut VectorValueVectorAllocator>>,
>;

pub type OptionalStorageBaseFnFunction_5 = __optional_storage_base<
    function<*mut VectorI32VectorAllocator>,
    __optional_destruct_base<function<*mut VectorI32VectorAllocator>>,
>;

pub type OptionalStorageBaseFnFunction_6 = __optional_storage_base<
    function<*mut VectorU8VectorAllocator>,
    __optional_destruct_base<function<*mut VectorU8VectorAllocator>>,
>;

pub type OptionalStorageBaseFnFunction_7 = __optional_storage_base<
    function<*mut VectorU16VectorAllocator>,
    __optional_destruct_base<function<*mut VectorU16VectorAllocator>>,
>;

pub type OptionalStorageBaseFnFunction_8 = __optional_storage_base<
    function<*mut VectorDriverActionSpecVectorAllocator>,
    __optional_destruct_base<function<*mut VectorDriverActionSpecVectorAllocator>>,
>;

pub type OptionalStorageBaseFnFunction_9 = __optional_storage_base<
    function<*mut VectorEdgeSpecVectorAllocator>,
    __optional_destruct_base<function<*mut VectorEdgeSpecVectorAllocator>>,
>;

pub type OptionalStorageBaseFnFunction_10 = __optional_storage_base<
    function<*mut VectorSourceModuleSpecVectorAllocator>,
    __optional_destruct_base<function<*mut VectorSourceModuleSpecVectorAllocator>>,
>;

pub type OptionalStorageBaseFnFunction_11 = __optional_storage_base<
    function<*mut VectorStmtSpecVectorAllocator>,
    __optional_destruct_base<function<*mut VectorStmtSpecVectorAllocator>>,
>;

pub type OptionalStorageBaseFnFunction_12 = __optional_storage_base<
    function<*mut VectorSyntheticModuleKindVectorAllocator>,
    __optional_destruct_base<function<*mut VectorSyntheticModuleKindVectorAllocator>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseFnFunction_13 = __optional_storage_base<
    function<*mut VectorFuzzBinopOpVectorAllocator>,
    __optional_destruct_base<function<*mut VectorFuzzBinopOpVectorAllocator>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseFnFunction_14 = __optional_storage_base<
    function<*mut VectorFieldTypeVectorAllocator>,
    __optional_destruct_base<function<*mut VectorFieldTypeVectorAllocator>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseFnFunction_15 = __optional_storage_base<
    function<*mut VectorModuleVectorAllocator>,
    __optional_destruct_base<function<*mut VectorModuleVectorAllocator>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseFnFunction_16 = __optional_storage_base<
    function<*mut VectorRecursionGroupVectorAllocator>,
    __optional_destruct_base<function<*mut VectorRecursionGroupVectorAllocator>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseFnFunction_17 = __optional_storage_base<
    function<*mut VectorSubTypeVectorAllocator>,
    __optional_destruct_base<function<*mut VectorSubTypeVectorAllocator>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseFnFunction_18 = __optional_storage_base<
    function<*mut VectorValTypeVectorAllocator>,
    __optional_destruct_base<function<*mut VectorValTypeVectorAllocator>>,
>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseFnFunction_19 = __optional_storage_base<
    function<*mut LocationReference>,
    __optional_destruct_base<function<*mut LocationReference>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseFnFunction_20 =
    __optional_storage_base<function_106, __optional_destruct_base<function_106>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseFnFunction_21 =
    __optional_storage_base<function<*const __policy_storage, *mut Node>, OptionalDestructBaseFn>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseCopyableAnyList =
    __optional_storage_base<ListCopyableAny, __optional_destruct_base<ListCopyableAny>>;

pub type OptionalStorageBaseElementOfImplCorpusTypeList = __optional_storage_base<
    ListElementOfImplCorpusTypeAllocator,
    __optional_destruct_base<ListElementOfImplCorpusTypeAllocator>,
>;

impl<T: Copy> __optional_storage_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>> {
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self) {
        __optional_destruct_base::<list<T, allocator<T>>>::destroy_2(
            this as *mut __optional_destruct_base<list<T, allocator<T>>>,
        );
    }
}

pub type OptionalStorageBaseI32List =
    __optional_storage_base<ListI32Allocator, __optional_destruct_base<ListI32Allocator>>;

pub type OptionalStorageBaseI8TupleList =
    __optional_storage_base<ListI8TupleAllocator, __optional_destruct_base<ListI8TupleAllocator>>;

pub type OptionalStorageBaseElementOfImplCorpusTypeTupleListElementOfImplCorpusType = __optional_storage_base<
    ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType,
    __optional_destruct_base<ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType>,
>;

pub type OptionalStorageBaseElementOfImplCorpusTypeTupleListU8 = __optional_storage_base<
    ListElementOfImplCorpusTypeTupleAllocatorU8,
    __optional_destruct_base<ListElementOfImplCorpusTypeTupleAllocatorU8>,
>;

pub type OptionalStorageBaseU8TupleListTupleList =
    __optional_storage_base<ListU8TupleListTupleAllocator, __optional_destruct_base<ListU8TupleListTupleAllocator>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseStringTupleList = __optional_storage_base<ListString, __optional_destruct_base<ListString>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseI8VariantTupleList =
    __optional_storage_base<ListI8VariantTupleAllocator, __optional_destruct_base<ListI8VariantTupleAllocator>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseElementOfImplCorpusTypeTupleVariantTupleList = __optional_storage_base<
    ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
    __optional_destruct_base<ListElementOfImplCorpusTypeTupleVariantTupleAllocator>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseVariantTupleListTupleVariantTupleList =
    __optional_storage_base<ListVariant, __optional_destruct_base<ListVariant>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseElementOfImplCorpusTypeTupleVariantTupleVariantTupleList = __optional_storage_base<
    ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator,
    __optional_destruct_base<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
>;

pub type OptionalStorageBaseU8TupleList =
    __optional_storage_base<ListU8TupleAllocator, __optional_destruct_base<ListU8TupleAllocator>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseTupleVariantTupleListTupleVariantList =
    __optional_storage_base<ListTuple, __optional_destruct_base<ListTuple>>;

pub type OptionalStorageBaseLocale = __optional_storage_base<locale, __optional_destruct_base<locale>>;

pub type OptionalStorageBaseOfstream =
    __optional_storage_base<basic_ofstream, __optional_destruct_base<basic_ofstream>>;

pub type OptionalStorageBaseUnitValueOptional =
    __optional_storage_base<optional<u32>, OptionalDestructBaseTrue<optional<u32>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseUnitOptional =
    __optional_storage_base<optional<Unit>, OptionalDestructBaseTrue<optional<Unit>>>;

pub type OptionalStorageBaseUsizeOptional =
    __optional_storage_base<optional<usize>, OptionalDestructBaseTrue<optional<usize>>>;

pub type OptionalStorageBaseI32Pair = __optional_storage_base<pair<i32, i32>, OptionalDestructBaseI32Pair>;

pub type OptionalStorageBaseU32Pair = __optional_storage_base<pair<u32, u32>, OptionalDestructBaseU32>;

pub type OptionalStorageBaseUsizePair = __optional_storage_base<pair<usize, usize>, OptionalDestructBaseUsize>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseMaybeObjectHandle =
    __optional_storage_base<pair<MaybeObjectHandle, MaybeObjectHandle>, OptionalDestructBaseMaybeObjectHandle>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseSegmentedTableSegmentFreelistHead = __optional_storage_base<
    PairSegmentedTableSegmentFreelistHead,
    OptionalDestructBaseTrue<PairSegmentedTableSegmentFreelistHead>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseSegmentedTableSegmentCompactionResult = __optional_storage_base<
    PairSegmentedTableSegmentCompactionResult,
    OptionalDestructBaseTrue<PairSegmentedTableSegmentCompactionResult>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseSegmentedTableSegmentFreelistHead_2 = __optional_storage_base<
    PairSegmentedTableSegmentFreelistHead_2,
    OptionalDestructBaseTrue<PairSegmentedTableSegmentFreelistHead_2>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseSegmentedTableSegmentFreelistHead_3 = __optional_storage_base<
    PairSegmentedTableSegmentFreelistHead_3,
    OptionalDestructBaseTrue<PairSegmentedTableSegmentFreelistHead_3>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseSegmentedTableSegmentFreelistHead_4 = __optional_storage_base<
    PairSegmentedTableSegmentFreelistHead_4,
    OptionalDestructBaseTrue<PairSegmentedTableSegmentFreelistHead_4>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseSegmentedTableSegmentFreelistHead_5 = __optional_storage_base<
    PairSegmentedTableSegmentFreelistHead_5,
    OptionalDestructBaseTrue<PairSegmentedTableSegmentFreelistHead_5>,
>;

pub type OptionalStorageBaseJitPageReferencePair =
    __optional_storage_base<pair<JitPageReference, JitPageReference>, OptionalDestructBaseJitPageReference>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseContextRef =
    __optional_storage_base<pair<ContextRef, usize>, OptionalDestructBaseContextRef>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseNodePtrPairU32 = __optional_storage_base<pair<*mut Node, u32>, OptionalDestructBaseNodeU32>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseNodePtrPairUsize =
    __optional_storage_base<pair<*mut Node, usize>, OptionalDestructBaseNodeUsize>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseUseInterval =
    __optional_storage_base<pair<UseInterval, UseInterval>, OptionalDestructBaseUseInterval>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseModuleTypeIndexPair =
    __optional_storage_base<pair<ModuleTypeIndex, u32>, OptionalDestructBaseModuleTypeIndex>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseWasmWrapperHandle =
    __optional_storage_base<shared_ptr<WasmWrapperHandle>, __optional_destruct_base<shared_ptr<WasmWrapperHandle>>>;

pub type OptionalStorageBaseStringBasicString =
    __optional_storage_base<basic_string<i8>, __optional_destruct_base<basic_string<i8>>>;

impl OptionalStorageBaseStringBasicString {
    #[inline]
    pub unsafe fn construct_with_in_place_t_i8<const N: usize>(this: *mut Self, p1: in_place_t, p2: *const [i8; N]) {
        __optional_destruct_base::<basic_string<i8>>::construct_with_in_place_t_i8_array::<N>(
            this as *mut __optional_destruct_base<basic_string<i8>>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __construct_string<T: Copy>(this: *mut Self, __args: T)
    where
        basic_string<i8>: ConstructCopy<T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        __construct_at_string_string_basic_string::<T>(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

pub type OptionalStorageBaseStringView =
    __optional_storage_base<basic_string_view<i8, CharTraitsI8>, OptionalDestructBaseStringView>;

impl OptionalStorageBaseStringView {
    #[inline]
    pub unsafe fn with_in_place_t_and__i8<const N: usize>(p1: in_place_t, p2: *const [i8; N]) -> Self {
        Self { base: OptionalDestructBaseStringView::with_in_place_t_i8::<N>(p1, p2), _of: std::marker::PhantomData }
    }
}

pub type OptionalStorageBaseTuple = __optional_storage_base<tuple_5, OptionalDestructBaseTrue<tuple_5>>;

pub type OptionalStorageBaseBoolTuple = __optional_storage_base<tuple<bool>, OptionalDestructBaseTrue<tuple<bool>>>;

pub type OptionalStorageBaseI8Tuple = __optional_storage_base<tuple<i8>, OptionalDestructBaseTrue<tuple<i8>>>;

pub type OptionalStorageBaseF64Tuple = __optional_storage_base<tuple<f64>, OptionalDestructBaseTrue<tuple<f64>>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseCopyableAnyTupleCopyableAnyCopyableAny = __optional_storage_base<
    TupleCopyableAnyCopyableAnyCopyableAny_2,
    __optional_destruct_base<TupleCopyableAnyCopyableAnyCopyableAny_2>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseCopyableAnyTupleCopyableAnyCopyableAny_2 =
    __optional_storage_base<TupleCopyableAnyCopyableAny_2, __optional_destruct_base<TupleCopyableAnyCopyableAny_2>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseCopyableAnyTupleCopyableAny =
    __optional_storage_base<tuple_2<CopyableAny, CopyableAny>, OptionalDestructBaseCopyableAnyTuple>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseCopyableAnyTuple =
    __optional_storage_base<tuple<CopyableAny>, __optional_destruct_base<tuple<CopyableAny>>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseElementOfImplCorpusTypeTupleCopyableAny = __optional_storage_base<
    TupleCopyableAnyElementOfImplCorpusType_2,
    __optional_destruct_base<TupleCopyableAnyElementOfImplCorpusType_2>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseElementOfImplCorpusTypeTupleCopyableAny_2 = __optional_storage_base<
    tuple_2<ElementOfImplCorpusType, CopyableAny>,
    OptionalDestructBaseElementOfImplCorpusTypeTupleFalse,
>;

impl<T: Copy> __optional_storage_base<tuple_2<usize, T>, __optional_destruct_base<tuple_2<usize, T>>> {
    #[inline]
    pub unsafe fn destroy_3(this: *mut Self)
    where
        T: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        __optional_destruct_base::<tuple_2<usize, T>>::destroy_3(
            this as *mut __optional_destruct_base<tuple_2<usize, T>>,
        );
    }
}

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseElementOfImplCorpusTypeTupleCopyableAny_3 = __optional_storage_base<
    TupleElementOfImplCorpusTypeCopyableAny_2,
    __optional_destruct_base<TupleElementOfImplCorpusTypeCopyableAny_2>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseElementOfImplCorpusTypeTupleElementOfImplCorpusType = __optional_storage_base<
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    __optional_destruct_base<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseElementOfImplCorpusTypeTupleCopyableAnyTuple = __optional_storage_base<
    TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
    __optional_destruct_base<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
>;

pub type OptionalStorageBaseElementOfImplCorpusTypeTupleU8ElementOfImplCorpusType = __optional_storage_base<
    TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2,
    OptionalDestructBaseTrue<TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2>,
>;

pub type OptionalStorageBaseElementOfImplCorpusTypeTupleU8U8 = __optional_storage_base<
    TupleElementOfImplCorpusTypeU8U8,
    OptionalDestructBaseTrue<TupleElementOfImplCorpusTypeU8U8>,
>;

pub type OptionalStorageBaseElementOfImplCorpusTypeTupleElementOfImplCorpusType_2 = __optional_storage_base<
    TupleElementOfImplCorpusTypeElementOfImplCorpusType_3,
    OptionalDestructBaseTrue<TupleElementOfImplCorpusTypeElementOfImplCorpusType_3>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseElementOfImplCorpusTypeTupleBool = __optional_storage_base<
    TupleCopyableAnyTupleCopyableAny,
    __optional_destruct_base<TupleCopyableAnyTupleCopyableAny>,
>;

pub type OptionalStorageBaseElementOfImplCorpusTypeTupleU8 =
    __optional_storage_base<tuple_2<ElementOfImplCorpusType, u8>, OptionalDestructBaseElementOfImplCorpusTypeTupleTrue>;

pub type OptionalStorageBaseElementOfImplCorpusTypeTuple =
    __optional_storage_base<tuple<usize>, OptionalDestructBaseTrue<tuple<usize>>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseASTNodeTuple =
    __optional_storage_base<TupleCopyableAnyASTNode_2, __optional_destruct_base<TupleCopyableAnyASTNode_2>>;

pub type OptionalStorageBaseI32TupleI32 =
    __optional_storage_base<TupleI32I32Tuple, OptionalDestructBaseTrue<TupleI32I32Tuple>>;

pub type OptionalStorageBaseI32TupleBool =
    __optional_storage_base<TupleI32U8U8, __optional_destruct_base<TupleI32U8U8>>;

pub type OptionalStorageBaseI32TupleU8 =
    __optional_storage_base<TupleI32U8U8Allocator, __optional_destruct_base<TupleI32U8U8Allocator>>;

pub type OptionalStorageBaseI32Tuple = __optional_storage_base<tuple<i32>, OptionalDestructBaseTrue<tuple<i32>>>;

pub type OptionalStorageBaseI32ArrayTuple =
    __optional_storage_base<TupleI32Array, OptionalDestructBaseTrue<TupleI32Array>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseCopyableAnyListTuple =
    __optional_storage_base<tuple<ListCopyableAny>, __optional_destruct_base<tuple<ListCopyableAny>>>;

pub type OptionalStorageBaseI32ListTuple =
    __optional_storage_base<tuple_2<ListI32Allocator, ListI32Allocator>, OptionalDestructBaseI32ListTuple>;

impl<T: Copy>
    __optional_storage_base<
        tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>,
        __optional_destruct_base<tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>>,
    >
{
    #[inline]
    pub unsafe fn destroy_4(this: *mut Self) {
        __optional_destruct_base::<tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>>::destroy_4(
            this as *mut __optional_destruct_base<tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>>,
        );
    }
}

pub type OptionalStorageBaseU8TupleListTupleListTuple = __optional_storage_base<
    TupleElementOfImplCorpusTypeListU8,
    __optional_destruct_base<TupleElementOfImplCorpusTypeListU8>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseStringTupleListTuple =
    __optional_storage_base<tuple<ListString>, __optional_destruct_base<tuple<ListString>>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseElementOfImplCorpusTypeTupleVariantTupleListTuple = __optional_storage_base<
    tuple_2<
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
    >,
    OptionalDestructBaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseTupleListTupleVariantTupleListTuple =
    __optional_storage_base<tuple_2<ListVariant, ElementOfImplCorpusType>, OptionalDestructBaseTuple>;

impl<T: Copy, U: Copy> __optional_storage_base<tuple_2<T, U>, __optional_destruct_base<tuple_2<T, U>>> {
    #[inline]
    pub unsafe fn destroy_5(this: *mut Self)
    where
        T: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        __optional_destruct_base::<tuple_2<T, U>>::destroy_5(this as *mut __optional_destruct_base<tuple_2<T, U>>);
    }
}

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseTupleVariantTupleVariantTupleListTuple = __optional_storage_base<
    tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
    __optional_destruct_base<tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>>,
>;

pub type OptionalStorageBaseU8TupleListTuple = __optional_storage_base<
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8,
    __optional_destruct_base<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseVariantTupleListTupleVariantListTuple =
    __optional_storage_base<tuple<ListTuple>, __optional_destruct_base<tuple<ListTuple>>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseStringTupleCopyableAny = __optional_storage_base<
    TupleCopyableAnyStringBasicString,
    __optional_destruct_base<TupleCopyableAnyStringBasicString>,
>;

pub type OptionalStorageBaseStringTupleString =
    __optional_storage_base<TupleStringBasicStringString, __optional_destruct_base<TupleStringBasicStringString>>;

pub type OptionalStorageBaseStringTupleI8 =
    __optional_storage_base<tuple<basic_string<i8>>, OptionalDestructBaseStringTuple>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseCopyableAnyTupleTupleI32 = __optional_storage_base<
    TupleCopyableAnyCopyableAnyTupleCopyableAny,
    __optional_destruct_base<TupleCopyableAnyCopyableAnyTupleCopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseCopyableAnyTupleTuple =
    __optional_storage_base<tuple<tuple<CopyableAny>>, OptionalDestructBaseCopyableAnyTupleTuple>;

pub type OptionalStorageBaseElementOfImplCorpusTypeTupleTuple =
    __optional_storage_base<tuple<tuple<usize>>, OptionalDestructBaseElementOfImplCorpusTypeTupleTuple>;

pub type OptionalStorageBaseU8TupleListTupleListTupleTuple = __optional_storage_base<
    tuple<TupleElementOfImplCorpusTypeListU8>,
    __optional_destruct_base<tuple<TupleElementOfImplCorpusTypeListU8>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseElementOfImplCorpusTypeTupleVariantTupleVariantTupleTuple = __optional_storage_base<
    TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
    OptionalDestructBaseTrue<TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseI8VariantTuple = __optional_storage_base<
    tuple<VariantElementOfImplCorpusTypeI8>,
    OptionalDestructBaseTrue<tuple<VariantElementOfImplCorpusTypeI8>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseElementOfImplCorpusTypeVariantTuple = __optional_storage_base<
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant,
    OptionalDestructBaseTrue<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseElementOfImplCorpusTypeTupleVariantTuple = __optional_storage_base<
    tuple<VariantElementOfImplCorpusTypeVariantTuple>,
    OptionalDestructBaseTrue<tuple<VariantElementOfImplCorpusTypeVariantTuple>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseTupleVariantTupleListTupleVariantTuple = __optional_storage_base<
    TupleBoolElementOfImplCorpusType,
    __optional_destruct_base<TupleBoolElementOfImplCorpusType>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseElementOfImplCorpusTypeTupleVariantTupleVariantTuple = __optional_storage_base<
    tuple_2<VariantElementOfImplCorpusTypeTupleTuple, bool>,
    OptionalDestructBaseElementOfImplCorpusTypeTupleVariantTupleVariantTuple,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseFlagVariantTuple =
    __optional_storage_base<tuple<VariantFlag>, OptionalDestructBaseTrue<tuple<VariantFlag>>>;

pub type OptionalStorageBaseI32VectorTuple =
    __optional_storage_base<tuple_2<VectorI32Allocator, i32>, OptionalDestructBaseI32VectorTuple>;

pub type OptionalStorageBaseU8Tuple =
    __optional_storage_base<tuple_2<u8, ElementOfImplCorpusType>, OptionalDestructBaseU8Tuple>;

pub type OptionalStorageBaseU32Tuple = __optional_storage_base<tuple<u32>, OptionalDestructBaseTrue<tuple<u32>>>;

pub type OptionalStorageBaseUsizeTuple =
    __optional_storage_base<TupleStringBasicStringUsize, __optional_destruct_base<TupleStringBasicStringUsize>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseMapVTuple = __optional_storage_base<tuple<V<Map>>, OptionalDestructBaseMap>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseObjectVTuple =
    __optional_storage_base<TupleWord32VObject, OptionalDestructBaseTrue<TupleWord32VObject>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseWord32VTuple = __optional_storage_base<TupleWord32, OptionalDestructBaseTrue<TupleWord32>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseWord64 = __optional_storage_base<TupleWord64, OptionalDestructBaseTrue<TupleWord64>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseDurationUniquePtr =
    __optional_storage_base<UniquePtrDuration, __optional_destruct_base<UniquePtrDuration>>;

impl<T: Copy>
    __optional_storage_base<
        unique_ptr<T, default_delete<T>>,
        __optional_destruct_base<unique_ptr<T, default_delete<T>>>,
    >
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn destroy_6(this: *mut Self)
    where
        T: OperatorDelete,
    {
        __optional_destruct_base::<unique_ptr<T, default_delete<T>>>::destroy_6(
            this as *mut __optional_destruct_base<unique_ptr<T, default_delete<T>>>,
        );
    }
}

#[cfg(feature = "v8")]
pub type OptionalStorageBaseInstant =
    __optional_storage_base<UniquePtrInstant, __optional_destruct_base<UniquePtrInstant>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseParsedDate =
    __optional_storage_base<UniquePtrParsedDate, __optional_destruct_base<UniquePtrParsedDate>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseParsedDateTime =
    __optional_storage_base<UniquePtrParsedDateTime, __optional_destruct_base<UniquePtrParsedDateTime>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseParsedZonedDateTime =
    __optional_storage_base<UniquePtrParsedZonedDateTime, __optional_destruct_base<UniquePtrParsedZonedDateTime>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBasePlainDate =
    __optional_storage_base<UniquePtrPlainDate, __optional_destruct_base<UniquePtrPlainDate>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBasePlainDateTime =
    __optional_storage_base<UniquePtrPlainDateTime, __optional_destruct_base<UniquePtrPlainDateTime>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBasePlainMonthDay =
    __optional_storage_base<UniquePtrPlainMonthDay, __optional_destruct_base<UniquePtrPlainMonthDay>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBasePlainTime =
    __optional_storage_base<UniquePtrPlainTime, __optional_destruct_base<UniquePtrPlainTime>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBasePlainYearMonth =
    __optional_storage_base<UniquePtrPlainYearMonth, __optional_destruct_base<UniquePtrPlainYearMonth>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseProvider =
    __optional_storage_base<UniquePtrProvider, __optional_destruct_base<UniquePtrProvider>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseZonedDateTime =
    __optional_storage_base<UniquePtrZonedDateTime, __optional_destruct_base<UniquePtrZonedDateTime>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseI8Variant = __optional_storage_base<
    VariantElementOfImplCorpusTypeI8,
    OptionalDestructBaseTrue<VariantElementOfImplCorpusTypeI8>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseCopyableAnyVariantCopyableAny =
    __optional_storage_base<VariantCopyableAny, __optional_destruct_base<VariantCopyableAny>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseCopyableAnyVariantCopyableAnyListTuple =
    __optional_storage_base<VariantCopyableAnyListTuple, __optional_destruct_base<VariantCopyableAnyListTuple>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType = __optional_storage_base<
    VariantElementOfImplCorpusTypeElementOfImplCorpusType,
    OptionalDestructBaseTrue<VariantElementOfImplCorpusTypeElementOfImplCorpusType>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseElementOfImplCorpusTypeVariantI32 =
    __optional_storage_base<VariantI32, OptionalDestructBaseTrue<VariantI32>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseElementOfImplCorpusTypeVariantI8U8 =
    __optional_storage_base<VariantI8U8, __optional_destruct_base<VariantI8U8>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseElementOfImplCorpusTypeVariantI8U16 =
    __optional_storage_base<VariantI8U16, __optional_destruct_base<VariantI8U16>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseElementOfImplCorpusTypeVariantU32 = __optional_storage_base<
    VariantU32ElementOfImplCorpusType,
    OptionalDestructBaseTrue<VariantU32ElementOfImplCorpusType>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseElementOfImplCorpusTypeTupleVariant = __optional_storage_base<
    VariantElementOfImplCorpusTypeVariantTuple,
    OptionalDestructBaseTrue<VariantElementOfImplCorpusTypeVariantTuple>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseElementOfImplCorpusTypeTupleVariantTupleListTupleVariant = __optional_storage_base<
    VariantTupleVariantTupleVariantTupleListTuple,
    __optional_destruct_base<VariantTupleVariantTupleVariantTupleListTuple>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseElementOfImplCorpusTypeTupleVariantTupleVariant = __optional_storage_base<
    VariantElementOfImplCorpusTypeTupleTuple,
    OptionalDestructBaseTrue<VariantElementOfImplCorpusTypeTupleTuple>,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseFlagVariant = __optional_storage_base<VariantFlag, OptionalDestructBaseTrue<VariantFlag>>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseTypePtrVector =
    __optional_storage_base<VectorTypePtrAllocator, __optional_destruct_base<VectorTypePtrAllocator>>;

impl<T: Copy> __optional_storage_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>> {
    #[inline]
    pub unsafe fn destroy_7(this: *mut Self) {
        __optional_destruct_base::<vector<T, allocator<T>>>::destroy_7(
            this as *mut __optional_destruct_base<vector<T, allocator<T>>>,
        );
    }
}

pub type OptionalStorageBaseF64Vector =
    __optional_storage_base<VectorF64Allocator, __optional_destruct_base<VectorF64Allocator>>;

pub type OptionalStorageBaseF32Vector =
    __optional_storage_base<VectorF32Allocator, __optional_destruct_base<VectorF32Allocator>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseRegexpDFAEdgeVector =
    __optional_storage_base<VectorRegexpDFAEdgeAllocator, __optional_destruct_base<VectorRegexpDFAEdgeAllocator>>;

pub type OptionalStorageBaseI32Vector =
    __optional_storage_base<VectorI32Allocator, __optional_destruct_base<VectorI32Allocator>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseFnPairVector =
    __optional_storage_base<VectorFnPairAllocator_4, __optional_destruct_base<VectorFnPairAllocator_4>>;

pub type OptionalStorageBaseStringVector =
    __optional_storage_base<VectorStringAllocator, __optional_destruct_base<VectorStringAllocator>>;

pub type OptionalStorageBaseU8Vector =
    __optional_storage_base<VectorWasmType, __optional_destruct_base<VectorWasmType>>;

pub type OptionalStorageBaseU32Vector =
    __optional_storage_base<VectorU32Allocator, __optional_destruct_base<VectorU32Allocator>>;

pub type OptionalStorageBaseUsizeVector = __optional_storage_base<
    VectorElementOfImplCorpusTypeAllocator,
    __optional_destruct_base<VectorElementOfImplCorpusTypeAllocator>,
>;

pub type OptionalStorageBaseU16Vector =
    __optional_storage_base<VectorU16Allocator, __optional_destruct_base<VectorU16Allocator>>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseTypeConstraint =
    __optional_storage_base<VectorTypeConstraint, __optional_destruct_base<VectorTypeConstraint>>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseTypeExpressionPtrVector =
    __optional_storage_base<VectorTypeExpression, __optional_destruct_base<VectorTypeExpression>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseNativeModule =
    __optional_storage_base<weak_ptr<NativeModule>, __optional_destruct_base<weak_ptr<NativeModule>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseAnyCalendarKind =
    __optional_storage_base<AnyCalendarKind, OptionalDestructBaseTrue<AnyCalendarKind>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseArithmeticOverflow =
    __optional_storage_base<ArithmeticOverflow, OptionalDestructBaseTrue<ArithmeticOverflow>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseDisambiguation =
    __optional_storage_base<Disambiguation, OptionalDestructBaseTrue<Disambiguation>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseDisplayCalendar =
    __optional_storage_base<DisplayCalendar, OptionalDestructBaseTrue<DisplayCalendar>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseDisplayOffset =
    __optional_storage_base<DisplayOffset, OptionalDestructBaseTrue<DisplayOffset>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseDisplayTimeZone =
    __optional_storage_base<DisplayTimeZone, OptionalDestructBaseTrue<DisplayTimeZone>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseOffsetDisambiguation =
    __optional_storage_base<OffsetDisambiguation, OptionalDestructBaseTrue<OffsetDisambiguation>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseOwnedRelativeTo =
    __optional_storage_base<OwnedRelativeTo, __optional_destruct_base<OwnedRelativeTo>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBasePartialDate = __optional_storage_base<PartialDate, OptionalDestructBaseTrue<PartialDate>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseRoundingMode =
    __optional_storage_base<RoundingMode, OptionalDestructBaseTrue<RoundingMode>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseTemporalError =
    __optional_storage_base<TemporalError, OptionalDestructBaseTrue<TemporalError>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseTimeZone = __optional_storage_base<TimeZone, OptionalDestructBaseTrue<TimeZone>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseTransitionDirection =
    __optional_storage_base<TransitionDirection, OptionalDestructBaseTrue<TransitionDirection>>;

pub type OptionalStorageBaseUnitValue = __optional_storage_base<u32, OptionalDestructBaseTrue<u32>>;

impl OptionalStorageBaseUnitValue {
    #[inline]
    pub unsafe fn new_2() -> Self {
        Self { base: OptionalDestructBaseTrue::<u32>::new_2(), _of: std::marker::PhantomData }
    }
}

#[cfg(feature = "v8")]
pub type OptionalStorageBaseUnit = __optional_storage_base<Unit, OptionalDestructBaseTrue<Unit>>;

pub type OptionalStorageBaseU8 = __optional_storage_base<u8, OptionalDestructBaseTrue<u8>>;

impl OptionalStorageBaseU8 {
    #[inline]
    pub unsafe fn new_2() -> Self {
        Self { base: OptionalDestructBaseTrue::<u8>::new_2(), _of: std::marker::PhantomData }
    }
}

pub type OptionalStorageBaseU16 = __optional_storage_base<u16, OptionalDestructBaseTrue<u16>>;

impl OptionalStorageBaseU16 {
    #[inline]
    pub unsafe fn new_2() -> Self {
        Self { base: OptionalDestructBaseTrue::<u16>::new_2(), _of: std::marker::PhantomData }
    }
}

#[cfg(feature = "v8")]
pub type OptionalStorageBaseErrorInfo = __optional_storage_base<
    ObjectVisitorDeepFreezerErrorInfo,
    OptionalDestructBaseTrue<ObjectVisitorDeepFreezerErrorInfo>,
>;

#[cfg(feature = "cctest")]
pub type OptionalStorageBaseBackupIncumbentScope =
    __optional_storage_base<BackupIncumbentScope, __optional_destruct_base<BackupIncumbentScope>>;

#[cfg(feature = "shell")]
pub type OptionalStorageBaseContextScope =
    __optional_storage_base<ContextScope, __optional_destruct_base<ContextScope>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseIsolatePriority =
    __optional_storage_base<IsolatePriority, OptionalDestructBaseTrue<IsolatePriority>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseIsolateWrapper =
    __optional_storage_base<IsolateWrapper, __optional_destruct_base<IsolateWrapper>>;

#[cfg(feature = "testing")]
pub type OptionalStorageBaseLocker = __optional_storage_base<Locker, __optional_destruct_base<Locker>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseMicrotasksScope =
    __optional_storage_base<MicrotasksScope, __optional_destruct_base<MicrotasksScope>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseCompatibilityCheckResult =
    __optional_storage_base<CompatibilityCheckResult, OptionalDestructBaseTrue<CompatibilityCheckResult>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseScriptOrigin =
    __optional_storage_base<ScriptOrigin, OptionalDestructBaseTrue<ScriptOrigin>>;

pub type OptionalStorageBaseSharedMemoryHandle =
    __optional_storage_base<SharedMemoryHandle, OptionalDestructBaseTrue<SharedMemoryHandle>>;

#[cfg(feature = "shell")]
pub type OptionalStorageBaseSharedValueConveyor =
    __optional_storage_base<SharedValueConveyor, __optional_destruct_base<SharedValueConveyor>>;

#[cfg(feature = "shell")]
pub type OptionalStorageBaseUtf8Value = __optional_storage_base<Utf8Value, __optional_destruct_base<Utf8Value>>;

#[cfg(feature = "cctest")]
pub type OptionalStorageBaseTryCatch = __optional_storage_base<TryCatch, __optional_destruct_base<TryCatch>>;

pub type OptionalStorageBaseAddressRegion =
    __optional_storage_base<AddressRegion, OptionalDestructBaseTrue<AddressRegion>>;

pub type OptionalStorageBaseAddressSpaceReservation =
    __optional_storage_base<AddressSpaceReservation, OptionalDestructBaseTrue<AddressSpaceReservation>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseJSRegExpFlag =
    __optional_storage_base<Flags<JSRegExpFlag, u32>, OptionalDestructBaseJSRegExpFlag>;

pub type OptionalStorageBaseFlags =
    __optional_storage_base<FlagsPropertyHandlerFlags, OptionalDestructBaseTrue<FlagsPropertyHandlerFlags>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseFnFunctionRef =
    __optional_storage_base<FunctionRef_8, OptionalDestructBaseTrue<FunctionRef_8>>;

#[cfg(feature = "v8")]
impl<T: Copy> __optional_storage_base<FunctionRef<T>, OptionalDestructBaseTrue<FunctionRef<T>>> {
    #[inline]
    pub unsafe fn with_in_place_t_and_try_reduce_array_map_closure<U: Copy>(p1: in_place_t, p2: *mut U) -> Self
    where
        function_ref::FunctionRef<T>: function_ref::New<*const U, *const U>,
    {
        Self {
            base: OptionalDestructBaseTrue::<FunctionRef<T>>::with_in_place_t_try_reduce_array_map_closure::<U>(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
pub type OptionalStorageBaseFnFunctionRef_2 =
    __optional_storage_base<FunctionRef_9, OptionalDestructBaseTrue<FunctionRef_9>>;

pub type OptionalStorageBaseMutexGuard =
    __optional_storage_base<LockGuard<Mutex>, __optional_destruct_base<LockGuard<Mutex>>>;

pub type OptionalStorageBaseRecursiveMutexGuard =
    __optional_storage_base<LockGuard<RecursiveMutex>, __optional_destruct_base<LockGuard<RecursiveMutex>>>;

pub type OptionalStorageBaseMemoryRegion_2 =
    __optional_storage_base<MemoryRegion, OptionalDestructBaseTrue<MemoryRegion>>;

pub type OptionalStorageBaseMemoryRange =
    __optional_storage_base<OSMemoryRange, OptionalDestructBaseTrue<OSMemoryRange>>;

pub type OptionalStorageBaseRandomNumberGenerator =
    __optional_storage_base<RandomNumberGenerator, OptionalDestructBaseTrue<RandomNumberGenerator>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseValueNodePtrSmallVector =
    __optional_storage_base<SmallVector<*mut ValueNode, 8>, OptionalDestructBaseValueNode>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseJSDispatchHandle =
    __optional_storage_base<StrongAlias<JSDispatchHandleAliasTag, u32>, OptionalDestructBaseJSDispatchHandle>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseResizableFlag =
    __optional_storage_base<StrongAlias<ResizableFlagTag, bool>, OptionalDestructBaseResizableFlag>;

pub type OptionalStorageBaseTimeDelta = __optional_storage_base<TimeDelta, OptionalDestructBaseTrue<TimeDelta>>;

pub type OptionalStorageBaseTimeTicks = __optional_storage_base<TimeTicks, OptionalDestructBaseTrue<TimeTicks>>;

pub type OptionalStorageBaseI8UniqueArray =
    __optional_storage_base<UniqueArray<i8>, __optional_destruct_base<UniqueArray<i8>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseUsizeVector_2 =
    __optional_storage_base<Vector<usize>, OptionalDestructBaseTrue<Vector<usize>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseSideEffectCheckScope =
    __optional_storage_base<SideEffectCheckScope, __optional_destruct_base<SideEffectCheckScope>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseCaseFirst = __optional_storage_base<CaseFirst, OptionalDestructBaseTrue<CaseFirst>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseCurrencyDisplay =
    __optional_storage_base<CurrencyDisplay, OptionalDestructBaseTrue<CurrencyDisplay>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseCurrencySign =
    __optional_storage_base<CurrencySign, OptionalDestructBaseTrue<CurrencySign>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseUnmappedBody =
    __optional_storage_base<UnmappedBody, OptionalDestructBaseTrue<UnmappedBody>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseSensitivity = __optional_storage_base<Sensitivity, OptionalDestructBaseTrue<Sensitivity>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseSignDisplay = __optional_storage_base<SignDisplay, OptionalDestructBaseTrue<SignDisplay>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseStyle_2 = __optional_storage_base<Style, OptionalDestructBaseTrue<Style>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseStyle =
    __optional_storage_base<js_number_format::Style, OptionalDestructBaseTrue<js_number_format::Style>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseSweepingOnMutatorThreadForGlobalHandlesScope = __optional_storage_base<
    SweepingOnMutatorThreadForGlobalHandlesScope,
    __optional_destruct_base<SweepingOnMutatorThreadForGlobalHandlesScope>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseType =
    __optional_storage_base<js_display_names::Type, OptionalDestructBaseTrue<js_display_names::Type>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseUnitDisplay = __optional_storage_base<UnitDisplay, OptionalDestructBaseTrue<UnitDisplay>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseUsage = __optional_storage_base<Usage, OptionalDestructBaseTrue<Usage>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseWeakProcessingForGlobalHandlesScope = __optional_storage_base<
    WeakProcessingForGlobalHandlesScope,
    __optional_destruct_base<WeakProcessingForGlobalHandlesScope>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseAllocationCounter =
    __optional_storage_base<AllocationCounter, __optional_destruct_base<AllocationCounter>>;

pub type OptionalStorageBaseAllocationSpace =
    __optional_storage_base<AllocationSpace, OptionalDestructBaseTrue<AllocationSpace>>;

pub type OptionalStorageBaseAllocationType =
    __optional_storage_base<AllocationType, OptionalDestructBaseTrue<AllocationType>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseAllowReindexScope =
    __optional_storage_base<AllowReindexScope, __optional_destruct_base<AllowReindexScope>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseBailoutReason =
    __optional_storage_base<BailoutReason, OptionalDestructBaseTrue<BailoutReason>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseBitVector = __optional_storage_base<BitVector, OptionalDestructBaseTrue<BitVector>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseBytecodeOffset =
    __optional_storage_base<BytecodeOffset, OptionalDestructBaseTrue<BytecodeOffset>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseCFunctionWithSignature =
    __optional_storage_base<CFunctionWithSignature, OptionalDestructBaseTrue<CFunctionWithSignature>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseHeritageParsingScope =
    __optional_storage_base<HeritageParsingScope, __optional_destruct_base<HeritageParsingScope>>;

#[cfg(feature = "mksnapshot")]
pub type OptionalStorageBaseCodeCommentsIterator =
    __optional_storage_base<CodeCommentsIterator, OptionalDestructBaseTrue<CodeCommentsIterator>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseCodeKind = __optional_storage_base<CodeKind, OptionalDestructBaseTrue<CodeKind>>;

#[cfg(feature = "builtins")]
pub type OptionalStorageBaseCodeStubArguments =
    __optional_storage_base<CodeStubArguments, OptionalDestructBaseTrue<CodeStubArguments>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseCompactionSpace =
    __optional_storage_base<CompactionSpace, __optional_destruct_base<CompactionSpace>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseCppGCManagedPtr =
    __optional_storage_base<CppGCManagedPtr<NativeModule>, __optional_destruct_base<CppGCManagedPtr<NativeModule>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseCpuFeature = __optional_storage_base<CpuFeature, OptionalDestructBaseTrue<CpuFeature>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseCpuFeatureScope =
    __optional_storage_base<CpuFeatureScope, __optional_destruct_base<CpuFeatureScope>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseDebugScriptScope =
    __optional_storage_base<DebugScriptScope, OptionalDestructBaseTrue<DebugScriptScope>>;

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
pub type OptionalStorageBaseDisableTemporaryObjectTracking =
    __optional_storage_base<DisableTemporaryObjectTracking, __optional_destruct_base<DisableTemporaryObjectTracking>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseDisallowJavascriptExecution =
    __optional_storage_base<DisallowJavascriptExecution, __optional_destruct_base<DisallowJavascriptExecution>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseDisallowSandboxAccess =
    __optional_storage_base<DisallowSandboxAccess, OptionalDestructBaseTrue<DisallowSandboxAccess>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseDisallowSideEffectsInInterruptHandler = __optional_storage_base<
    DisallowSideEffectsInInterruptHandler,
    __optional_destruct_base<DisallowSideEffectsInInterruptHandler>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseElementsKind =
    __optional_storage_base<ElementsKind, OptionalDestructBaseTrue<ElementsKind>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseEmbedderStackStateOrigin =
    __optional_storage_base<EmbedderStackStateOrigin, OptionalDestructBaseTrue<EmbedderStackStateOrigin>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseEmbedderStackStateScope =
    __optional_storage_base<EmbedderStackStateScope, __optional_destruct_base<EmbedderStackStateScope>>;

#[cfg(feature = "cctest")]
pub type OptionalStorageBaseEntrySourceLocation =
    __optional_storage_base<EntrySourceLocation, OptionalDestructBaseTrue<EntrySourceLocation>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseU16FastJsonStringifier =
    __optional_storage_base<FastJsonStringifier<u16>, __optional_destruct_base<FastJsonStringifier<u16>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseFeedbackNexus =
    __optional_storage_base<FeedbackNexus, OptionalDestructBaseTrue<FeedbackNexus>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseFloat32 = __optional_storage_base<Float32, OptionalDestructBaseTrue<Float32>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseFloat64 = __optional_storage_base<Float64, OptionalDestructBaseTrue<Float64>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseFormatMatcherOption =
    __optional_storage_base<FormatMatcherOption, OptionalDestructBaseTrue<FormatMatcherOption>>;

pub type OptionalStorageBaseGarbageCollector =
    __optional_storage_base<GarbageCollector, OptionalDestructBaseTrue<GarbageCollector>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseGlobalSafepointScope =
    __optional_storage_base<GlobalSafepointScope, __optional_destruct_base<GlobalSafepointScope>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseMapHandle = __optional_storage_base<Handle<Map>, OptionalDestructBaseTrue<Handle<Map>>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseObjectHandle =
    __optional_storage_base<Handle<Object>, OptionalDestructBaseTrue<Handle<Object>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseStringHandle =
    __optional_storage_base<Handle<String>, OptionalDestructBaseTrue<Handle<String>>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseHandleScope = __optional_storage_base<HandleScope, __optional_destruct_base<HandleScope>>;

pub type OptionalStorageBaseHandlerTable =
    __optional_storage_base<HandlerTable, OptionalDestructBaseTrue<HandlerTable>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseHeapEntryType =
    __optional_storage_base<HeapEntryType, OptionalDestructBaseTrue<HeapEntryType>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseIgnoreLocalGCRequests =
    __optional_storage_base<IgnoreLocalGCRequests, __optional_destruct_base<IgnoreLocalGCRequests>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseWriteBarrierPromise =
    __optional_storage_base<WriteBarrierPromise, OptionalDestructBaseTrue<WriteBarrierPromise>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseInternalIndex =
    __optional_storage_base<InternalIndex, OptionalDestructBaseTrue<InternalIndex>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseCompactDisplay =
    __optional_storage_base<CompactDisplay, OptionalDestructBaseTrue<CompactDisplay>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseMatcherOption =
    __optional_storage_base<MatcherOption, OptionalDestructBaseTrue<MatcherOption>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseIntlNotation =
    __optional_storage_base<IntlNotation, OptionalDestructBaseTrue<IntlNotation>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseRoundingMode_2 =
    __optional_storage_base<IntlRoundingMode, OptionalDestructBaseTrue<IntlRoundingMode>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseRoundingPriority =
    __optional_storage_base<RoundingPriority, OptionalDestructBaseTrue<RoundingPriority>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseTrailingZeroDisplay =
    __optional_storage_base<TrailingZeroDisplay, OptionalDestructBaseTrue<TrailingZeroDisplay>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseIsolate = __optional_storage_base<*mut Isolate, OptionalDestructBaseTrue<*mut Isolate>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseExceptionScope =
    __optional_storage_base<ExceptionScope, __optional_destruct_base<ExceptionScope>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseIsolateSafepointScope =
    __optional_storage_base<IsolateSafepointScope, __optional_destruct_base<IsolateSafepointScope>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseDateTimeStyle =
    __optional_storage_base<DateTimeStyle, OptionalDestructBaseTrue<DateTimeStyle>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseHourCycle = __optional_storage_base<HourCycle, OptionalDestructBaseTrue<HourCycle>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseJSDisplayNamesFallback =
    __optional_storage_base<JSDisplayNamesFallback, OptionalDestructBaseTrue<JSDisplayNamesFallback>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseLanguageDisplay =
    __optional_storage_base<LanguageDisplay, OptionalDestructBaseTrue<LanguageDisplay>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseJSDisplayNamesStyle =
    __optional_storage_base<JSDisplayNamesStyle, OptionalDestructBaseTrue<JSDisplayNamesStyle>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseJSDurationFormatDisplay =
    __optional_storage_base<JSDurationFormatDisplay, OptionalDestructBaseTrue<JSDurationFormatDisplay>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseFieldStyle = __optional_storage_base<FieldStyle, OptionalDestructBaseTrue<FieldStyle>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseJSDurationFormatStyle =
    __optional_storage_base<JSDurationFormatStyle, OptionalDestructBaseTrue<JSDurationFormatStyle>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseJSListFormatStyle =
    __optional_storage_base<JSListFormatStyle, OptionalDestructBaseTrue<JSListFormatStyle>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseJSListFormatType =
    __optional_storage_base<JSListFormatType, OptionalDestructBaseTrue<JSListFormatType>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseJSPluralRulesType =
    __optional_storage_base<JSPluralRulesType, OptionalDestructBaseTrue<JSPluralRulesType>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseJSRelativeTimeFormatNumeric =
    __optional_storage_base<JSRelativeTimeFormatNumeric, OptionalDestructBaseTrue<JSRelativeTimeFormatNumeric>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseJSSegmenterGranularity =
    __optional_storage_base<JSSegmenterGranularity, OptionalDestructBaseTrue<JSSegmenterGranularity>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseLinearAreaOriginalData =
    __optional_storage_base<LinearAreaOriginalData, __optional_destruct_base<LinearAreaOriginalData>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseMachineType = __optional_storage_base<MachineType, OptionalDestructBaseTrue<MachineType>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseMainAllocator =
    __optional_storage_base<MainAllocator, __optional_destruct_base<MainAllocator>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseWorklistTarget =
    __optional_storage_base<WorklistTarget, OptionalDestructBaseTrue<WorklistTarget>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseMarkingWorklistsLocal =
    __optional_storage_base<MarkingWorklistsLocal, __optional_destruct_base<MarkingWorklistsLocal>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseJSArrayMaybeDirectHandle =
    __optional_storage_base<MaybeDirectHandle<JSArray>, OptionalDestructBaseTrue<MaybeDirectHandle<JSArray>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseStringMaybeDirectHandle =
    __optional_storage_base<MaybeDirectHandle<String>, OptionalDestructBaseTrue<MaybeDirectHandle<String>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseMemoryChunkAllocationResult =
    __optional_storage_base<MemoryChunkAllocationResult, __optional_destruct_base<MemoryChunkAllocationResult>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseSmoothedBytesAndDuration = __optional_storage_base<
    MemoryBalancerSmoothedBytesAndDuration,
    OptionalDestructBaseTrue<MemoryBalancerSmoothedBytesAndDuration>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBasePooledVirtualMemory =
    __optional_storage_base<PooledVirtualMemory, __optional_destruct_base<PooledVirtualMemory>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseMessageTemplate =
    __optional_storage_base<MessageTemplate, OptionalDestructBaseTrue<MessageTemplate>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseOFStream = __optional_storage_base<OFStream, __optional_destruct_base<OFStream>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseOptionalTimedHistogramScope =
    __optional_storage_base<OptionalTimedHistogramScope, __optional_destruct_base<OptionalTimedHistogramScope>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseParkedMutexGuard =
    __optional_storage_base<ParkedMutexGuard, __optional_destruct_base<ParkedMutexGuard>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseBlockState =
    __optional_storage_base<ParserBaseBlockState<Parser>, __optional_destruct_base<ParserBaseBlockState<Parser>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseBlockState_2 =
    __optional_storage_base<ParserBaseBlockState<PreParser>, __optional_destruct_base<ParserBaseBlockState<PreParser>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseDisallowHeapAccess = __optional_storage_base<
    PerThreadAssertScopeEmptyCODEDEPENDENCYCHANGEASSERT<false>,
    OptionalDestructBaseTrue<PerThreadAssertScopeEmptyCODEDEPENDENCYCHANGEASSERT<false>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseDisallowGarbageCollection = __optional_storage_base<
    PerThreadAssertScopeEmpty<false>,
    OptionalDestructBaseTrue<PerThreadAssertScopeEmpty<false>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseAllowHandleDereference = __optional_storage_base<
    PerThreadAssertScopeEmpty_2<true, { PerThreadAssertType::HANDLE_DEREFERENCE_ASSERT as u32 }>,
    OptionalDestructBaseAllowHandleDereference,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBasePersistentHandlesScope =
    __optional_storage_base<PersistentHandlesScope, __optional_destruct_base<PersistentHandlesScope>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBasePooledPageResult =
    __optional_storage_base<PooledPageResult, OptionalDestructBaseTrue<PooledPageResult>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBasePooledPage = __optional_storage_base<PooledPage, __optional_destruct_base<PooledPage>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseProfilingMigrationObserver =
    __optional_storage_base<ProfilingMigrationObserver, __optional_destruct_base<ProfilingMigrationObserver>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBasePropertyDetails =
    __optional_storage_base<PropertyDetails, OptionalDestructBaseTrue<PropertyDetails>>;

#[cfg(feature = "builtins")]
pub type OptionalStorageBaseDescriptorIndexNameValue =
    __optional_storage_base<DescriptorIndexNameValue, OptionalDestructBaseTrue<DescriptorIndexNameValue>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseI32RecyclingZoneAllocator =
    __optional_storage_base<RecyclingZoneAllocator<i32>, OptionalDestructBaseTrue<RecyclingZoneAllocator<i32>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseUsizeRecyclingZoneAllocator =
    __optional_storage_base<RecyclingZoneAllocator<usize>, OptionalDestructBaseTrue<RecyclingZoneAllocator<usize>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseRegister = __optional_storage_base<Register, OptionalDestructBaseTrue<Register>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseRootIndex = __optional_storage_base<RootIndex, OptionalDestructBaseTrue<RootIndex>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseFunctionId = __optional_storage_base<FunctionId, OptionalDestructBaseTrue<FunctionId>>;

pub type OptionalStorageBaseRwxMemoryWriteScope =
    __optional_storage_base<RwxMemoryWriteScope, __optional_destruct_base<RwxMemoryWriteScope>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseSafepointScope =
    __optional_storage_base<SafepointScope, __optional_destruct_base<SafepointScope>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseScriptDetails =
    __optional_storage_base<ScriptDetails, OptionalDestructBaseTrue<ScriptDetails>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseFreelistHead =
    __optional_storage_base<FreelistHead<CppHeapPointerTableEntry, 536870912>, OptionalDestructBaseFreelistHead>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseFreelistHead_2 =
    __optional_storage_base<FreelistHead<ExternalPointerTableEntry, 536870912>, OptionalDestructBaseFreelistHead_2>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseFreelistHead_3 =
    __optional_storage_base<FreelistHead<JSDispatchEntry, 536870912>, OptionalDestructBaseFreelistHead_3>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseFreelistHead_4 =
    __optional_storage_base<FreelistHead<TrustedPointerTableEntry, 67108864>, OptionalDestructBaseFreelistHead_4>;

pub type OptionalStorageBaseSegmentBase =
    __optional_storage_base<SegmentedTableBaseSegmentBase, OptionalDestructBaseTrue<SegmentedTableBaseSegmentBase>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseSetCurrentIsolateScope =
    __optional_storage_base<SetCurrentIsolateScope, __optional_destruct_base<SetCurrentIsolateScope>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseSharedBaseTsanArgument =
    __optional_storage_base<SharedBaseTsanArgument, OptionalDestructBaseTrue<SharedBaseTsanArgument>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseSharedObjectConditionalSafePublishGuard = __optional_storage_base<
    SharedObjectConditionalSafePublishGuard,
    __optional_destruct_base<SharedObjectConditionalSafePublishGuard>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseStdoutStream =
    __optional_storage_base<StdoutStream, __optional_destruct_base<StdoutStream>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseFlatContent = __optional_storage_base<FlatContent, __optional_destruct_base<FlatContent>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseSuppressDebug =
    __optional_storage_base<SuppressDebug, __optional_destruct_base<SuppressDebug>>;

#[cfg(feature = "builtins")]
pub type OptionalStorageBaseAllocationSite =
    __optional_storage_base<TNode<AllocationSite>, OptionalDestructBaseTrue<TNode<AllocationSite>>>;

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
impl OptionalStorageBaseJSReceiver {
    #[inline]
    pub unsafe fn with_in_place_t_and_checked_node_move<T: Copy>(
        p1: in_place_t,
        p2: *mut CodeAssemblerCheckedNode<T, true>,
    ) -> Self {
        Self {
            base: OptionalDestructBaseTrue::<TNode<JSReceiver>>::with_in_place_t_checked_node::<T>(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "builtins")]
pub type OptionalStorageBaseMapTNode = __optional_storage_base<TNode<Map>, OptionalDestructBaseTrue<TNode<Map>>>;

#[cfg(feature = "builtins")]
pub type OptionalStorageBaseNativeContextTNode =
    __optional_storage_base<TNode<NativeContext>, OptionalDestructBaseTrue<TNode<NativeContext>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseObjectTNode =
    __optional_storage_base<TNode<Object>, OptionalDestructBaseTrue<TNode<Object>>>;

#[cfg(feature = "builtins")]
pub type OptionalStorageBaseSmiTNode = __optional_storage_base<TNode<Smi>, OptionalDestructBaseTrue<TNode<Smi>>>;

#[cfg(feature = "builtins")]
pub type OptionalStorageBaseUint32T = __optional_storage_base<TNode<Uint32T>, OptionalDestructBaseTrue<TNode<Uint32T>>>;

#[cfg(feature = "builtins")]
pub type OptionalStorageBaseUintPtrT =
    __optional_storage_base<TNode<UintPtrT>, OptionalDestructBaseTrue<TNode<UintPtrT>>>;

#[cfg(feature = "builtins")]
pub type OptionalStorageBaseJSAny =
    __optional_storage_base<TNode<UnionHeapNumberBigInt>, OptionalDestructBaseTrue<TNode<UnionHeapNumberBigInt>>>;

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
pub type OptionalStorageBaseHeapObjectTagged =
    __optional_storage_base<TaggedHeapObject, OptionalDestructBaseTrue<TaggedHeapObject>>;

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
pub type OptionalStorageBaseObjectTagged =
    __optional_storage_base<TaggedObject, OptionalDestructBaseTrue<TaggedObject>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBasePropertyCell =
    __optional_storage_base<Tagged<PropertyCell>, OptionalDestructBaseTrue<Tagged<PropertyCell>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseScript = __optional_storage_base<Tagged<Script>, OptionalDestructBaseTrue<Tagged<Script>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseSmiTagged = __optional_storage_base<TaggedSmi, OptionalDestructBaseTrue<TaggedSmi>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseSmiUnionTagged =
    __optional_storage_base<TaggedUnion<UnionSwissNameDictionary, TaggedObject>, OptionalDestructBaseSmi>;

pub type OptionalStorageBaseJitPageReference =
    __optional_storage_base<JitPageReference, __optional_destruct_base<JitPageReference>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseTimedHistogramScope =
    __optional_storage_base<TimedHistogramScope, __optional_destruct_base<TimedHistogramScope>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseUnparkedScope =
    __optional_storage_base<UnparkedScope, __optional_destruct_base<UnparkedScope>>;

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
pub type OptionalStorageBaseVariableProxy =
    __optional_storage_base<*mut VariableProxy, OptionalDestructBaseTrue<*mut VariableProxy>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseVirtualMemory =
    __optional_storage_base<VirtualMemory, __optional_destruct_base<VirtualMemory>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseWriteBarrierMode =
    __optional_storage_base<WriteBarrierMode, OptionalDestructBaseTrue<WriteBarrierMode>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseZone = __optional_storage_base<Zone, __optional_destruct_base<Zone>>;

#[cfg(feature = "v8")]
impl OptionalStorageBaseZone {
    #[inline]
    pub unsafe fn construct_with_in_place_t_accounting_allocator<const N: usize>(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut AccountingAllocator,
        p3: *const [i8; N],
    ) {
        __optional_destruct_base::<Zone>::construct_with_in_place_t_accounting_allocator::<N>(
            this as *mut __optional_destruct_base<Zone>,
            p1,
            p2,
            p3,
        );
    }
}

#[cfg(feature = "v8")]
pub type OptionalStorageBaseMapRefZoneCompactSet =
    __optional_storage_base<ZoneCompactSet<MapRef>, OptionalDestructBaseTrue<ZoneCompactSet<MapRef>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseBoolZoneList =
    __optional_storage_base<ZoneList<bool>, OptionalDestructBaseTrue<ZoneList<bool>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseU8VectorZoneList =
    __optional_storage_base<ZoneList<Vector<u8>>, OptionalDestructBaseU8VectorZoneList>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseU16VectorZoneList = __optional_storage_base<ZoneList<Vector<u16>>, OptionalDestructBaseU16>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseI32ZoneMap = __optional_storage_base<ZoneMapLess<i32, i32>, OptionalDestructBaseI32ZoneMap>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseVariablePairZoneVector =
    __optional_storage_base<ZoneVectorVariable, __optional_destruct_base<ZoneVectorVariable>>;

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
pub type OptionalStorageBaseBoolZoneVectorZoneVector =
    __optional_storage_base<ZoneVector<ZoneVector<bool>>, OptionalDestructBaseBoolZoneVectorZoneVector>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseCompareBranchCandidate =
    __optional_storage_base<CompareBranchCandidate, OptionalDestructBaseTrue<CompareBranchCandidate>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseBytecodeOffsetIterator =
    __optional_storage_base<BytecodeOffsetIterator, __optional_destruct_base<BytecodeOffsetIterator>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseBitfieldCheck =
    __optional_storage_base<BitfieldCheck, OptionalDestructBaseTrue<BitfieldCheck>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseSimplifiedCondition =
    __optional_storage_base<SimplifiedCondition, OptionalDestructBaseTrue<SimplifiedCondition>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseBaseWithScaledIndexAndDisplacementMatch = __optional_storage_base<
    BaseWithScaledIndexAndDisplacementMatch,
    OptionalDestructBaseTrue<BaseWithScaledIndexAndDisplacementMatch>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseBytecodeLivenessMap =
    __optional_storage_base<BytecodeLivenessMap, OptionalDestructBaseTrue<BytecodeLivenessMap>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseTFDataAndPipeline =
    __optional_storage_base<TFDataAndPipeline, __optional_destruct_base<TFDataAndPipeline>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseElementAccessInfo =
    __optional_storage_base<ElementAccessInfo, __optional_destruct_base<ElementAccessInfo>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseFeedbackSource =
    __optional_storage_base<FeedbackSource, OptionalDestructBaseTrue<FeedbackSource>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseFlagsCondition =
    __optional_storage_base<FlagsCondition, OptionalDestructBaseTrue<FlagsCondition>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseFrameState = __optional_storage_base<FrameState, OptionalDestructBaseTrue<FrameState>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseHolderLookupResult =
    __optional_storage_base<HolderLookupResult, OptionalDestructBaseTrue<HolderLookupResult>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseJSHeapBroker =
    __optional_storage_base<*mut JSHeapBroker, OptionalDestructBaseTrue<*mut JSHeapBroker>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseValueEffectControl =
    __optional_storage_base<ValueEffectControl, OptionalDestructBaseTrue<ValueEffectControl>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseMapRef = __optional_storage_base<MapRef, OptionalDestructBaseTrue<MapRef>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseNodePtr = __optional_storage_base<*mut Node, OptionalDestructBaseTrue<*mut Node>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseNodeOriginTable =
    __optional_storage_base<NodeOriginTable, __optional_destruct_base<NodeOriginTable>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseOsrHelper = __optional_storage_base<OsrHelper, OptionalDestructBaseTrue<OsrHelper>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBasePipelineState =
    __optional_storage_base<PipelineState, __optional_destruct_base<PipelineState>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseReduction = __optional_storage_base<Reduction, OptionalDestructBaseTrue<Reduction>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseScaledIndexMatch =
    __optional_storage_base<ScaledIndexMatch, OptionalDestructBaseTrue<ScaledIndexMatch>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseType_2 =
    __optional_storage_base<turbofan_types::Type, OptionalDestructBaseTrue<turbofan_types::Type>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseCompareChainNode =
    __optional_storage_base<*mut CompareChainNode, OptionalDestructBaseTrue<*mut CompareChainNode>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseShuffleWindows =
    __optional_storage_base<ShuffleWindows, OptionalDestructBaseTrue<ShuffleWindows>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseBlock = __optional_storage_base<*mut Block, OptionalDestructBaseTrue<*mut Block>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseKnownCondition = __optional_storage_base<
    KnownCondition<EmitProjectionReducerBranchEliminationReducerGraphVisitor>,
    OptionalDestructBaseTrue<KnownCondition<EmitProjectionReducerBranchEliminationReducerGraphVisitor>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseKnownCondition_2 = __optional_storage_base<
    KnownCondition<EmitProjectionReducer<ValueNumberingReducerLoopStackCheckElisionReducerLateLoadEliminationReducer>>,
    OptionalDestructBaseKnownCondition,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseKnownCondition_3 = __optional_storage_base<
    KnownCondition<EmitProjectionReducer<ValueNumberingReducerMachineOptimizationReducerBranchEliminationReducer>>,
    OptionalDestructBaseKnownCondition_2,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseKnownCondition_4 = __optional_storage_base<
    KnownCondition<LateLoadEliminationReducer_2<WasmCodeCoverageReducer>>,
    OptionalDestructBaseKnownCondition_3,
>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseKnownCondition_5 = __optional_storage_base<
    KnownCondition<MachineOptimizationReducer<EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer>>,
    OptionalDestructBaseKnownCondition_4,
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
pub type OptionalStorageBaseDemandState = __optional_storage_base<DemandState, OptionalDestructBaseTrue<DemandState>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseOperationStateLiveness = __optional_storage_base<
    FixedOpIndexSidetable<OperationStateLiveness>,
    __optional_destruct_base<FixedOpIndexSidetable<OperationStateLiveness>>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseFloat32Type =
    __optional_storage_base<FloatType<32>, OptionalDestructBaseTrue<FloatType<32>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseFloat64Type =
    __optional_storage_base<FloatType<64>, OptionalDestructBaseTrue<FloatType<64>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseLateLoadEliminationAnalyzerSnapshot = __optional_storage_base<
    LateLoadEliminationAnalyzerSnapshot,
    OptionalDestructBaseTrue<LateLoadEliminationAnalyzerSnapshot>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseBlockState_3 =
    __optional_storage_base<MemoryAnalyzerBlockState, OptionalDestructBaseTrue<MemoryAnalyzerBlockState>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseMemoryAnalyzer =
    __optional_storage_base<MemoryAnalyzer, __optional_destruct_base<MemoryAnalyzer>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseOffsetDiff = __optional_storage_base<OffsetDiff, OptionalDestructBaseTrue<OffsetDiff>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseOpEffects = __optional_storage_base<OpEffects, OptionalDestructBaseTrue<OpEffects>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseOpIndex = __optional_storage_base<OpIndex, OptionalDestructBaseTrue<OpIndex>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBasePipelineData =
    __optional_storage_base<PipelineData, __optional_destruct_base<PipelineData>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseExtendIntToF32x4Info =
    __optional_storage_base<ExtendIntToF32x4Info, OptionalDestructBaseTrue<ExtendIntToF32x4Info>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseSnapshotTableSnapshot =
    __optional_storage_base<SnapshotTableSnapshot<OpIndex, VariableData>, OptionalDestructBaseSnapshotTableSnapshot>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseSnapshotTableSnapshot_2 = __optional_storage_base<
    SnapshotTableSnapshot<StoreObservability, MaybeRedundantStoresKeyData>,
    OptionalDestructBaseSnapshotTableSnapshot_2,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseSnapshotTableSnapshot_3 =
    __optional_storage_base<SnapshotTableSnapshot<Type>, OptionalDestructBaseTrue<SnapshotTableSnapshot<Type>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseBoolSnapshotTableKey =
    __optional_storage_base<SnapshotTableKey<bool, NoKeyData>, OptionalDestructBaseBoolSnapshotTableKey>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseVariableSnapshotTableKey =
    __optional_storage_base<SnapshotTableKeyVariableData, OptionalDestructBaseTrue<SnapshotTableKeyVariableData>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseTypeSnapshotTableKey =
    __optional_storage_base<SnapshotTableKey<Type, NoKeyData>, OptionalDestructBaseType>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseType_3 = __optional_storage_base<Type, OptionalDestructBaseTrue<Type>>;

#[cfg(feature = "v8")]
impl OptionalStorageBaseType_3 {
    #[inline]
    pub unsafe fn with_in_place_t_and__move<const N: usize>(p1: in_place_t, p2: *mut WordType<N>) -> Self {
        Self {
            base: OptionalDestructBaseTrue::<Type>::with_in_place_t_word_type::<N>(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __construct_float_type<const N: usize>(this: *mut Self, __args: *mut FloatType<N>) {
        __construct_at_float_type::<N>(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_word_type<const N: usize>(this: *mut Self, __args: *mut WordType<N>) {
        __construct_at_word_type::<N>(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_from_optional<const N: usize>(this: *mut Self, __opt: *mut optional<FloatType<N>>) {
        if __optional_storage_base::<FloatType<N>, OptionalDestructBaseTrue<FloatType<N>>>::has_value_3(
            __opt as *const __optional_storage_base<FloatType<N>, OptionalDestructBaseTrue<FloatType<N>>>,
        ) {
            Self::__construct_float_type::<N>(
                this,
                __optional_storage_base::<FloatType<N>, OptionalDestructBaseTrue<FloatType<N>>>::__get_4(
                    __opt as *mut __optional_storage_base<FloatType<N>, OptionalDestructBaseTrue<FloatType<N>>>,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn __construct_from_optional_2<const N: usize>(this: *mut Self, __opt: *mut optional<WordType<N>>) {
        if __optional_storage_base::<WordType<N>, OptionalDestructBaseTrue<WordType<N>>>::has_value_3(
            __opt as *const __optional_storage_base<WordType<N>, OptionalDestructBaseTrue<WordType<N>>>,
        ) {
            Self::__construct_word_type::<N>(
                this,
                __optional_storage_base::<WordType<N>, OptionalDestructBaseTrue<WordType<N>>>::__get_4(
                    __opt as *mut __optional_storage_base<WordType<N>, OptionalDestructBaseTrue<WordType<N>>>,
                ),
            );
        }
    }
}

#[cfg(feature = "v8")]
pub type OptionalStorageBaseUseMap = __optional_storage_base<UseMap, __optional_destruct_base<UseMap>>;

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
pub type OptionalStorageBaseFixedArrayUnionV =
    __optional_storage_base<VFixedArray, OptionalDestructBaseTrue<VFixedArray>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseWasmArray = __optional_storage_base<V<WasmArray>, OptionalDestructBaseTrue<V<WasmArray>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseWasmContinuationObject =
    __optional_storage_base<V<WasmContinuationObject>, OptionalDestructBaseTrue<V<WasmContinuationObject>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseWasmStruct =
    __optional_storage_base<V<WasmStruct>, OptionalDestructBaseTrue<V<WasmStruct>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseWord =
    __optional_storage_base<V<UntaggedUnionWord32>, OptionalDestructBaseTrue<V<UntaggedUnionWord32>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseWord32V = __optional_storage_base<V<WordWithBits<32>>, OptionalDestructBaseWord32>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseWasmInlinedFunctionData =
    __optional_storage_base<WasmInlinedFunctionData, OptionalDestructBaseTrue<WasmInlinedFunctionData>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseWasmLoadEliminationAnalyzerSnapshot = __optional_storage_base<
    WasmLoadEliminationAnalyzerSnapshot,
    OptionalDestructBaseTrue<WasmLoadEliminationAnalyzerSnapshot>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseDotCandidate =
    __optional_storage_base<DotCandidate, OptionalDestructBaseTrue<DotCandidate>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseNarrowShuffleCandidate =
    __optional_storage_base<NarrowShuffleCandidate, OptionalDestructBaseTrue<NarrowShuffleCandidate>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseWord32Type = __optional_storage_base<WordType<32>, OptionalDestructBaseTrue<WordType<32>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseWord64Type = __optional_storage_base<WordType<64>, OptionalDestructBaseTrue<WordType<64>>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseBitfieldCheck_2 = __optional_storage_base<
    machine_optimization_reducer::BitfieldCheck,
    OptionalDestructBaseTrue<machine_optimization_reducer::BitfieldCheck>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseBuiltinComponent =
    __optional_storage_base<BuiltinComponent, OptionalDestructBaseTrue<BuiltinComponent>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseCodegenComponent =
    __optional_storage_base<CodegenComponent, __optional_destruct_base<CodegenComponent>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseGraphComponent =
    __optional_storage_base<GraphComponent, __optional_destruct_base<GraphComponent>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseInstructionComponent =
    __optional_storage_base<InstructionComponent, __optional_destruct_base<InstructionComponent>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseRegisterComponent =
    __optional_storage_base<RegisterComponent, __optional_destruct_base<RegisterComponent>>;

pub type OptionalStorageBaseBytecode = __optional_storage_base<Bytecode, OptionalDestructBaseTrue<Bytecode>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseContextScope_2 =
    __optional_storage_base<BytecodeGeneratorContextScope, __optional_destruct_base<BytecodeGeneratorContextScope>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseCurrentScope =
    __optional_storage_base<BytecodeGeneratorCurrentScope, __optional_destruct_base<BytecodeGeneratorCurrentScope>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseHoleCheckElisionScope =
    __optional_storage_base<HoleCheckElisionScope, __optional_destruct_base<HoleCheckElisionScope>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseBytecodeHandlerData =
    __optional_storage_base<BytecodeHandlerData, OptionalDestructBaseTrue<BytecodeHandlerData>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseBytecodeSourceInfo =
    __optional_storage_base<BytecodeSourceInfo, OptionalDestructBaseTrue<BytecodeSourceInfo>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseValueNodePtrTupleIgnoreListCursor =
    __optional_storage_base<IgnoreListCursorValueNode, OptionalDestructBaseTrue<IgnoreListCursorValueNode>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseLoopInvariantPropertyFilter =
    __optional_storage_base<LoopInvariantPropertyFilter, OptionalDestructBaseTrue<LoopInvariantPropertyFilter>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseBasicBlock =
    __optional_storage_base<*mut BasicBlock, OptionalDestructBaseTrue<*mut BasicBlock>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseBasicBlockRef =
    __optional_storage_base<BasicBlockRef, OptionalDestructBaseTrue<BasicBlockRef>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseGraph = __optional_storage_base<*mut Graph, OptionalDestructBaseTrue<*mut Graph>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseContinuationOffsets =
    __optional_storage_base<ContinuationOffsets, OptionalDestructBaseTrue<ContinuationOffsets>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseMaglevGraphLabellerScope =
    __optional_storage_base<MaglevGraphLabellerScope, __optional_destruct_base<MaglevGraphLabellerScope>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseLoopInfo =
    __optional_storage_base<MaglevLoopPeelerLoopInfo, __optional_destruct_base<MaglevLoopPeelerLoopInfo>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseMaglevPhase = __optional_storage_base<MaglevPhase, OptionalDestructBaseTrue<MaglevPhase>>;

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
pub type OptionalStorageBaseMergePointInterpreterFrameState = __optional_storage_base<
    *mut MergePointInterpreterFrameState,
    OptionalDestructBaseTrue<*mut MergePointInterpreterFrameState>,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseOpProperties =
    __optional_storage_base<OpProperties, OptionalDestructBaseTrue<OpProperties>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseProcessResult =
    __optional_storage_base<ProcessResult, OptionalDestructBaseTrue<ProcessResult>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseRange = __optional_storage_base<Range, OptionalDestructBaseTrue<Range>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseSubgraphBaseLabel = __optional_storage_base<
    SubgraphBaseLabel<MaglevSubGraphBuilder, MaglevGraphBuilder>,
    OptionalDestructBaseSubgraphBaseLabel,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseSubgraphBaseVariable = __optional_storage_base<
    SubgraphBaseVariable<MaglevSubGraphBuilder, MaglevGraphBuilder>,
    OptionalDestructBaseSubgraphBaseVariable,
>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseValueNodePtr =
    __optional_storage_base<*mut ValueNode, OptionalDestructBaseTrue<*mut ValueNode>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseVirtualObject =
    __optional_storage_base<*mut VirtualObject, OptionalDestructBaseTrue<*mut VirtualObject>>;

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

#[cfg(feature = "v8")]
pub type OptionalStorageBaseBytecode_2 =
    __optional_storage_base<regexp_bytecodes::Bytecode, OptionalDestructBaseTrue<regexp_bytecodes::Bytecode>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseEmitResult = __optional_storage_base<EmitResult, OptionalDestructBaseTrue<EmitResult>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseFakeH1 = __optional_storage_base<FakeH1, OptionalDestructBaseTrue<FakeH1>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseFakeH2 = __optional_storage_base<FakeH2, OptionalDestructBaseTrue<FakeH2>>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseStorageCategory =
    __optional_storage_base<StorageCategory, OptionalDestructBaseTrue<StorageCategory>>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseAnnotationParameter =
    __optional_storage_base<AnnotationParameter, __optional_destruct_base<AnnotationParameter>>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseLocalLabelBindingPtr =
    __optional_storage_base<*mut Binding<LocalLabel>, OptionalDestructBaseTrue<*mut Binding<LocalLabel>>>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseLocalLabelBinding =
    __optional_storage_base<Binding<LocalLabel>, __optional_destruct_base<Binding<LocalLabel>>>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseLocalValue =
    __optional_storage_base<*mut Binding<LocalValue>, OptionalDestructBaseTrue<*mut Binding<LocalValue>>>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseBitField = __optional_storage_base<BitField, __optional_destruct_base<BitField>>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseBlock_2 =
    __optional_storage_base<*mut cfg::Block, OptionalDestructBaseTrue<*mut cfg::Block>>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseBuiltin = __optional_storage_base<*mut Builtin, OptionalDestructBaseTrue<*mut Builtin>>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseBuiltinKind = __optional_storage_base<BuiltinKind, OptionalDestructBaseTrue<BuiltinKind>>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseCallable_2 =
    __optional_storage_base<*mut Callable, OptionalDestructBaseTrue<*mut Callable>>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseCfgAssembler =
    __optional_storage_base<CfgAssembler, __optional_destruct_base<CfgAssembler>>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseClassBody =
    __optional_storage_base<*mut ClassBody, OptionalDestructBaseTrue<*mut ClassBody>>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseClassFieldIndexInfo =
    __optional_storage_base<ClassFieldIndexInfo, OptionalDestructBaseTrue<ClassFieldIndexInfo>>;

pub type OptionalStorageBaseDefinitionLocation =
    __optional_storage_base<DefinitionLocation, OptionalDestructBaseTrue<DefinitionLocation>>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseExpression =
    __optional_storage_base<*mut Expression, OptionalDestructBaseTrue<*mut Expression>>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseGenericTypePtr =
    __optional_storage_base<*mut GenericType, OptionalDestructBaseTrue<*mut GenericType>>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseIdentifier =
    __optional_storage_base<*mut Identifier, OptionalDestructBaseTrue<*mut Identifier>>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseImplicitParameters =
    __optional_storage_base<ImplicitParameters, __optional_destruct_base<ImplicitParameters>>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseLocationReference =
    __optional_storage_base<LocationReference, __optional_destruct_base<LocationReference>>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseNameAndType = __optional_storage_base<NameAndType, __optional_destruct_base<NameAndType>>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseObjectSlotKind =
    __optional_storage_base<ObjectSlotKind, OptionalDestructBaseTrue<ObjectSlotKind>>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseParseResult = __optional_storage_base<ParseResult, __optional_destruct_base<ParseResult>>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseSourceFileMap =
    __optional_storage_base<SourceFileMap, __optional_destruct_base<SourceFileMap>>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseSourceId = __optional_storage_base<SourceId, OptionalDestructBaseTrue<SourceId>>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseSourcePosition =
    __optional_storage_base<SourcePosition, OptionalDestructBaseTrue<SourcePosition>>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseGenericTypeSpecializationKey =
    __optional_storage_base<SpecializationKey<GenericType>, __optional_destruct_base<SpecializationKey<GenericType>>>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseTypePtrStack =
    __optional_storage_base<Stack<*const types::Type>, __optional_destruct_base<Stack<*const types::Type>>>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseStringStack =
    __optional_storage_base<Stack<basic_string<i8>>, OptionalDestructBaseStringStack>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseDefinitionLocationStack =
    __optional_storage_base<Stack<DefinitionLocation>, __optional_destruct_base<Stack<DefinitionLocation>>>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseStackRange = __optional_storage_base<StackRange, OptionalDestructBaseTrue<StackRange>>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseStatement =
    __optional_storage_base<*mut Statement, OptionalDestructBaseTrue<*mut Statement>>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseSymbol = __optional_storage_base<*mut Symbol, OptionalDestructBaseTrue<*mut Symbol>>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseTorqueMessage =
    __optional_storage_base<TorqueMessage, __optional_destruct_base<TorqueMessage>>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseTypeDeclaration =
    __optional_storage_base<*mut TypeDeclaration, OptionalDestructBaseTrue<*mut TypeDeclaration>>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseTypeExpressionPtr =
    __optional_storage_base<*mut TypeExpression, OptionalDestructBaseTrue<*mut TypeExpression>>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseVarDeclarationStatement =
    __optional_storage_base<*mut VarDeclarationStatement, OptionalDestructBaseTrue<*mut VarDeclarationStatement>>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseVisitResult = __optional_storage_base<VisitResult, __optional_destruct_base<VisitResult>>;

#[cfg(feature = "torque_base")]
pub type OptionalStorageBaseIncludeGuardScope =
    __optional_storage_base<IncludeGuardScope, __optional_destruct_base<IncludeGuardScope>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseCompileLazyTimingScope =
    __optional_storage_base<CompileLazyTimingScope, __optional_destruct_base<CompileLazyTimingScope>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseOolTrapLabel =
    __optional_storage_base<OolTrapLabel, OptionalDestructBaseTrue<OolTrapLabel>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseTraceFunctionExit =
    __optional_storage_base<TraceFunctionExit, __optional_destruct_base<TraceFunctionExit>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseAddressType = __optional_storage_base<AddressType, OptionalDestructBaseTrue<AddressType>>;

#[cfg(feature = "unittests")]
pub type OptionalStorageBaseCodeSpaceWriteScope =
    __optional_storage_base<CodeSpaceWriteScope, __optional_destruct_base<CodeSpaceWriteScope>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseCompilationEnv =
    __optional_storage_base<CompilationEnv, __optional_destruct_base<CompilationEnv>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseCompilationPriority =
    __optional_storage_base<CompilationPriority, OptionalDestructBaseTrue<CompilationPriority>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseFreezeCacheState =
    __optional_storage_base<FreezeCacheState, OptionalDestructBaseTrue<FreezeCacheState>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseLiftoffRegister =
    __optional_storage_base<LiftoffRegister, OptionalDestructBaseTrue<LiftoffRegister>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseModuleTypeIndex =
    __optional_storage_base<ModuleTypeIndex, OptionalDestructBaseTrue<ModuleTypeIndex>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseModuleWireBytes =
    __optional_storage_base<ModuleWireBytes, OptionalDestructBaseTrue<ModuleWireBytes>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseValueKind = __optional_storage_base<ValueKind, OptionalDestructBaseTrue<ValueKind>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseValueType = __optional_storage_base<ValueType, OptionalDestructBaseTrue<ValueType>>;

#[cfg(feature = "testing")]
pub type OptionalStorageBaseWasmCompilationResult =
    __optional_storage_base<WasmCompilationResult, __optional_destruct_base<WasmCompilationResult>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseWasmCompilationUnit =
    __optional_storage_base<WasmCompilationUnit, OptionalDestructBaseTrue<WasmCompilationUnit>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseWasmInitExpr =
    __optional_storage_base<WasmInitExpr, OptionalDestructBaseTrue<WasmInitExpr>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseGeneratorRecursionScope =
    __optional_storage_base<GeneratorRecursionScope, __optional_destruct_base<GeneratorRecursionScope>>;

#[cfg(feature = "testing")]
pub type OptionalStorageBaseExecutionResult =
    __optional_storage_base<ExecutionResult, __optional_destruct_base<ExecutionResult>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseWasmModuleDecoded =
    __optional_storage_base<WasmModuleDecoded, OptionalDestructBaseTrue<WasmModuleDecoded>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseString16 = __optional_storage_base<String16, __optional_destruct_base<String16>>;

#[cfg(feature = "v8")]
pub type OptionalStorageBaseBinary = __optional_storage_base<Binary, __optional_destruct_base<Binary>>;

pub type OptionalStorageBaseVoid_2 =
    __optional_storage_base<*mut rt::c_void, OptionalDestructBaseTrue<*mut rt::c_void>>;

impl OptionalStorageBaseStream {
    #[inline]
    pub unsafe fn __construct_string_ref(this: *mut Self, __args: *mut basic_string<i8>) {
        __construct_at_string_ref(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

#[cfg(feature = "unittests")]
impl OptionalStorageBaseList {
    #[inline]
    pub unsafe fn __construct<const N: usize>(
        this: *mut Self,
        __args: in_place_index_t<N>,
        __args_2: *mut tuple_2<ListVariant, ElementOfImplCorpusType>,
    ) where
        VariantTupleListTupleVariantTupleListTuple:
            variant::Construct_3<N, tuple_2<ListVariant, ElementOfImplCorpusType>>,
    {
        __construct_at_in_place_index_t_variant_ptr_2::<
            VariantTupleListTupleVariantTupleListTuple,
            N,
            tuple_2<ListVariant, ElementOfImplCorpusType>,
        >(&raw mut (*this).base.__val, __args, __args_2);
        (*this).base.__engaged = true;
    }
}

#[cfg(feature = "v8")]
impl OptionalStorageBaseMainAllocator {
    #[inline]
    pub unsafe fn __construct_local_heap_ptr<T: Copy>(
        this: *mut Self,
        __args: *mut LocalHeap,
        __args_2: *mut T,
        __args_3: StrongAlias<IsNewGenerationTag, bool>,
    ) {
        __construct_at_local_heap::<T>(&raw mut (*this).base.__val, __args, __args_2, __args_3);
        (*this).base.__engaged = true;
    }
}

impl OptionalStorageBaseRwxMemoryWriteScope {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __construct_i8_array<const N: usize>(this: *mut Self, __args: *const [i8; N]) {
        __construct_at_i8::<RwxMemoryWriteScope, N>(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __optional_storage_base<ZoneVector<T>, __optional_destruct_base<ZoneVector<T>>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __construct_initializer_list_ref(this: *mut Self, __args: initializer_list<T>, __args_2: *mut Zone)
    where
        ZoneVector<T>: EmplaceAt<T, *const T>,
    {
        __construct_at_initializer_list_ref::<T>(&raw mut (*this).base.__val, __args, __args_2);
        (*this).base.__engaged = true;
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> __optional_storage_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>> {
    #[inline]
    pub unsafe fn __construct_from_dictionary_entry_optional_copy_base(
        this: *mut Self,
        __opt: *const OptionalCopyBaseFalse<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
    ) where
        T: ConstructCopy<*const T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        if Self::has_value_2(__opt as *const Self) {
            Self::__construct_9::<*const DictionaryEntry<T>>(this, Self::__get_const_2(__opt as *const Self));
        }
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    __optional_storage_base<
        DictionaryEntry<vector<T, allocator<T>>>,
        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
    >
{
    #[inline]
    pub unsafe fn __assign_from_vector_dictionary_entry_optional_move_assign_base(
        this: *mut Self,
        __opt: *mut OptionalMoveAssignBaseFalse<
            DictionaryEntry<vector<T, allocator<T>>>,
            __optional_move_base<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
            >,
        >,
    ) {
        if (*this).base.__engaged == Self::has_value_2(__opt as *const Self) {
            if (*this).base.__engaged {
                DictionaryEntry::<vector<T, allocator<T>>>::assign_move(
                    &raw mut (*this).base.__val,
                    Self::__get_3(__opt as *mut Self),
                );
            }
        } else if (*this).base.__engaged {
            __optional_destruct_base::<DictionaryEntry<vector<T, allocator<T>>>>::reset(
                this as *mut __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
            );
        } else {
            Self::__construct_8::<*mut DictionaryEntry<vector<T, allocator<T>>>>(
                this,
                Self::__get_3(__opt as *mut Self),
            );
        }
    }
}

impl<T: Copy, U: Copy> __optional_storage_base<pair<T, U>, OptionalDestructBaseTrue<pair<T, U>>> {
    #[inline]
    pub unsafe fn __assign_from_pair___optional_move_assign_base(
        this: *mut Self,
        __opt: *mut OptionalMoveAssignBaseFalse<
            pair<T, U>,
            OptionalMoveBaseTrue<pair<T, U>, __optional_copy_base<pair<T, U>>>,
        >,
    ) {
        if (*this).base.__engaged == Self::has_value_3(__opt as *const Self) {
            if (*this).base.__engaged {
                pair::<T, U>::assign_move(&raw mut (*this).base.__val, Self::__get_4(__opt as *mut Self));
            }
        } else if (*this).base.__engaged {
            OptionalDestructBaseTrue::<pair<T, U>>::reset(this as *mut OptionalDestructBaseTrue<pair<T, U>>);
        } else {
            Self::__construct(this, *Self::__get_4(__opt as *mut Self));
        }
    }
}

impl OptionalStorageBaseStringBasicString {
    #[inline]
    pub unsafe fn __assign_from_string___optional_move_assign_base(
        this: *mut Self,
        __opt: *mut OptionalMoveAssignBaseStringBasicString,
    ) {
        if (*this).base.__engaged == Self::has_value_2(__opt as *const Self) {
            if (*this).base.__engaged {
                <basic_string<i8>>::assign_move(&raw mut (*this).base.__val, Self::__get_3(__opt as *mut Self));
            }
        } else if (*this).base.__engaged {
            __optional_destruct_base::<basic_string<i8>>::reset(
                this as *mut __optional_destruct_base<basic_string<i8>>,
            );
        } else {
            Self::__construct_string::<*mut basic_string<i8>>(this, Self::__get_3(__opt as *mut Self));
        }
    }
}

impl rt::Destroy for OptionalStorageBaseStringBasicString {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalStorageBaseStringBasicString) {
        OptionalStorageBaseStringBasicString::destroy(this)
    }
}

pub trait HasValue: Sized {
    unsafe fn has_value(this: *const Self) -> bool;
}

impl<_Tp: Copy> HasValue for __optional_storage_base<_Tp, __optional_destruct_base<_Tp>> {
    #[inline(always)]
    unsafe fn has_value(this: *const Self) -> bool {
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::has_value_2(this)
    }
}

impl<_Tp: Copy> HasValue for __optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>> {
    #[inline(always)]
    unsafe fn has_value(this: *const Self) -> bool {
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::has_value_3(this)
    }
}

pub trait Get<_Tp>: Sized {
    unsafe fn __get(this: *mut Self) -> *mut _Tp;
}

impl<_Tp: Copy> Get<_Tp> for __optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>> {
    #[inline(always)]
    unsafe fn __get(this: *mut Self) -> *mut _Tp {
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_2(this)
    }
}

impl<_Tp: Copy> Get<_Tp> for __optional_storage_base<_Tp, __optional_destruct_base<_Tp>> {
    #[inline(always)]
    unsafe fn __get(this: *mut Self) -> *mut _Tp {
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get(this)
    }
}

pub trait Get_2<_Tp>: Sized {
    unsafe fn __get(this: *const Self) -> *const _Tp;
}

impl<_Tp: Copy> Get_2<_Tp> for __optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>> {
    #[inline(always)]
    unsafe fn __get(this: *const Self) -> *const _Tp {
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_const(this)
    }
}

impl<_Tp: Copy> Get_2<_Tp> for __optional_storage_base<_Tp, __optional_destruct_base<_Tp>> {
    #[inline(always)]
    unsafe fn __get(this: *const Self) -> *const _Tp {
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get_const_2(this)
    }
}

pub trait Construct<T, U, _Args0, _Args1>: Sized {
    unsafe fn __construct(this: *mut Self, __args: T, __args_2: U);
}

pub trait Construct_4<T, U, _Args0, _Args1>: Sized {
    unsafe fn __construct(this: *mut Self, __args: T, __args_2: U);
}

pub trait Construct_2<T, U, V, _Args0, _Args1, _Args2>: Sized {
    unsafe fn __construct(this: *mut Self, __args: T, __args_2: U, __args_3: V);
}

#[cfg(feature = "v8")]
pub trait Construct_7<T, _Args1>: Sized {
    unsafe fn __construct(
        this: *mut OptionalStorageBaseMainAllocator,
        __args: *mut LocalHeap,
        __args_2: _Args1,
        __args_3: StrongAlias<IsNewGenerationTag, bool>,
        __args_4: *mut LinearAllocationArea,
    );
}

#[cfg(feature = "v8")]
impl Construct<*mut StatsCollector, StatsCollectorScopeId, *const *mut StatsCollector, StatsCollectorScopeId>
    for OptionalStorageBaseInternalScope
{
    #[inline(always)]
    unsafe fn __construct(this: *mut Self, __args: *mut StatsCollector, __args_2: StatsCollectorScopeId) {
        OptionalStorageBaseInternalScope::__construct_5::<*mut StatsCollector, StatsCollectorScopeId>(
            this, __args, __args_2,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> Construct<*mut *mut Scope, *mut Scope, *mut *mut Scope, *mut *mut Scope>
    for __optional_storage_base<ParserBaseBlockState<T>, __optional_destruct_base<ParserBaseBlockState<T>>>
{
    #[inline(always)]
    unsafe fn __construct(this: *mut Self, __args: *mut *mut Scope, __args_2: *mut Scope) {
        __optional_storage_base::<ParserBaseBlockState<T>, __optional_destruct_base<ParserBaseBlockState<T>>>::__construct_5::<*mut *mut Scope, *mut Scope>(this, __args, __args_2)
    }
}

#[cfg(feature = "unittests")]
impl Construct<initializer_list<Trivial>, *mut Zone, *mut initializer_list<Trivial>, *mut Zone>
    for OptionalStorageBaseTrivial
{
    #[inline(always)]
    unsafe fn __construct(this: *mut Self, __args: initializer_list<Trivial>, __args_2: *mut Zone) {
        OptionalStorageBaseTrivial::__construct_5::<initializer_list<Trivial>, *mut Zone>(this, __args, __args_2)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> Construct<*mut T, *mut Block, *mut T, *mut U>
    for __optional_storage_base<CatchScopeImpl<T>, __optional_destruct_base<CatchScopeImpl<T>>>
where
    CatchScopeImpl<T>: address_region::New<*mut T, *mut Block>,
{
    #[inline(always)]
    unsafe fn __construct(this: *mut Self, __args: *mut T, __args_2: *mut Block) {
        __optional_storage_base::<CatchScopeImpl<T>, __optional_destruct_base<CatchScopeImpl<T>>>::__construct_5::<
            *mut T,
            *mut Block,
        >(this, __args, __args_2)
    }
}

#[cfg(feature = "v8")]
impl Construct<*mut BytecodeGenerator, *mut Scope, *mut *mut BytecodeGenerator, *mut *mut Scope>
    for OptionalStorageBaseCurrentScope
{
    #[inline(always)]
    unsafe fn __construct(this: *mut Self, __args: *mut BytecodeGenerator, __args_2: *mut Scope) {
        OptionalStorageBaseCurrentScope::__construct_5::<*mut BytecodeGenerator, *mut Scope>(this, __args, __args_2)
    }
}

#[cfg(feature = "testing")]
impl Construct_4<*const i8, u32, *mut *const i8, u32> for OptionalStorageBaseOfstream {
    #[inline(always)]
    unsafe fn __construct(this: *mut Self, __args: *const i8, __args_2: u32) {
        OptionalStorageBaseOfstream::__construct_str(this, __args, __args_2)
    }
}

#[cfg(feature = "v8")]
impl
    Construct<
        SegmentedTableSegment<ExternalPointerTableEntry, 536870912>,
        CompactionResult,
        *mut SegmentedTableSegment<ExternalPointerTableEntry, 536870912>,
        *mut CompactionResult,
    > for OptionalStorageBaseSegmentedTableSegmentCompactionResult
{
    #[inline(always)]
    unsafe fn __construct(
        this: *mut Self,
        __args: SegmentedTableSegment<ExternalPointerTableEntry, 536870912>,
        __args_2: CompactionResult,
    ) {
        OptionalStorageBaseSegmentedTableSegmentCompactionResult::__construct_segmented_table_segment(
            this, __args, __args_2,
        )
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize> Construct<in_place_index_t<N>, *mut CopyableAny, *const in_place_index_t<N>, CopyableAny>
    for OptionalStorageBaseCopyableAnyVariantCopyableAny
where
    VariantCopyableAny: variant::New_3<N, *mut CopyableAny, CopyableAny>,
{
    #[inline(always)]
    unsafe fn __construct(this: *mut Self, __args: in_place_index_t<N>, __args_2: *mut CopyableAny) {
        OptionalStorageBaseCopyableAnyVariantCopyableAny::__construct_in_place_index_t_2::<
            N,
            *mut CopyableAny,
            CopyableAny,
        >(this, __args, __args_2)
    }
}

#[cfg(feature = "unittests")]
impl Construct<in_place_index_t<0>, *mut CopyableAny, *const in_place_index_t<0>, CopyableAny>
    for OptionalStorageBaseCopyableAnyVariantCopyableAnyListTuple
{
    #[inline(always)]
    unsafe fn __construct(this: *mut Self, __args: in_place_index_t<0>, __args_2: *mut CopyableAny) {
        OptionalStorageBaseCopyableAnyVariantCopyableAnyListTuple::__construct_in_place_index_t_2::<
            0,
            *mut CopyableAny,
            CopyableAny,
        >(this, __args, __args_2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    Construct<in_place_index_t<0>, ElementOfImplCorpusType, *const in_place_index_t<0>, ElementOfImplCorpusType>
    for __optional_storage_base<
        variant_3<
            ElementOfImplCorpusType,
            ListI8VariantTupleAllocator,
            ListI8TupleAllocator,
            vector<T, allocator<T>>,
            __copy_assignment<
                __traits<
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                    >,
                    __base_3<
                        1,
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                        __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                    >,
                >,
            >,
        >,
        __optional_destruct_base<
            variant_3<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
                __copy_assignment<
                    __traits<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits<
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                        >,
                        __base_3<
                            1,
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                            __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                        >,
                    >,
                >,
            >,
        >,
    >
{
    #[inline(always)]
    unsafe fn __construct(this: *mut Self, __args: in_place_index_t<0>, __args_2: ElementOfImplCorpusType) {
        __optional_storage_base::<
            variant_3<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
                __copy_assignment<
                    __traits<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits<
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                        >,
                        __base_3<
                            1,
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                            __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                        >,
                    >,
                >,
            >,
            __optional_destruct_base<
                variant_3<
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                    __copy_assignment<
                        __traits<
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits<
                                ElementOfImplCorpusType,
                                ListI8VariantTupleAllocator,
                                ListI8TupleAllocator,
                                vector<T, allocator<T>>,
                            >,
                            __base_3<
                                1,
                                ElementOfImplCorpusType,
                                ListI8VariantTupleAllocator,
                                ListI8TupleAllocator,
                                vector<T, allocator<T>>,
                                __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                            >,
                        >,
                    >,
                >,
            >,
        >::__construct_in_place_index_t_2::<0, ElementOfImplCorpusType, ElementOfImplCorpusType>(
            this, __args, __args_2
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    Construct<in_place_index_t<3>, *mut vector<T, allocator<T>>, *const in_place_index_t<3>, vector<T, allocator<T>>>
    for __optional_storage_base<
        variant_3<
            ElementOfImplCorpusType,
            ListI8VariantTupleAllocator,
            ListI8TupleAllocator,
            vector<T, allocator<T>>,
            __copy_assignment<
                __traits<
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                    >,
                    __base_3<
                        1,
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                        __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                    >,
                >,
            >,
        >,
        __optional_destruct_base<
            variant_3<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
                __copy_assignment<
                    __traits<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits<
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                        >,
                        __base_3<
                            1,
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                            __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                        >,
                    >,
                >,
            >,
        >,
    >
{
    #[inline(always)]
    unsafe fn __construct(this: *mut Self, __args: in_place_index_t<3>, __args_2: *mut vector<T, allocator<T>>) {
        __optional_storage_base::<
            variant_3<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<T, allocator<T>>,
                __copy_assignment<
                    __traits<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits<
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                        >,
                        __base_3<
                            1,
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                            __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                        >,
                    >,
                >,
            >,
            __optional_destruct_base<
                variant_3<
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                    __copy_assignment<
                        __traits<
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits<
                                ElementOfImplCorpusType,
                                ListI8VariantTupleAllocator,
                                ListI8TupleAllocator,
                                vector<T, allocator<T>>,
                            >,
                            __base_3<
                                1,
                                ElementOfImplCorpusType,
                                ListI8VariantTupleAllocator,
                                ListI8TupleAllocator,
                                vector<T, allocator<T>>,
                                __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                            >,
                        >,
                    >,
                >,
            >,
        >::__construct_in_place_index_t_2::<3, *mut vector<T, allocator<T>>, vector<T, allocator<T>>>(
            this, __args, __args_2,
        )
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize, T: Copy>
    Construct<
        in_place_index_t<N>,
        *mut tuple<list<T, allocator<T>>>,
        *const in_place_index_t<N>,
        tuple<list<T, allocator<T>>>,
    > for OptionalStorageBaseCopyableAnyVariantCopyableAnyListTuple
where
    VariantCopyableAnyListTuple: variant::Construct_3<N, tuple<list<T, allocator<T>>>>,
{
    #[inline(always)]
    unsafe fn __construct(this: *mut Self, __args: in_place_index_t<N>, __args_2: *mut tuple<list<T, allocator<T>>>) {
        OptionalStorageBaseCopyableAnyVariantCopyableAnyListTuple::__construct_in_place_index_t_3::<
            N,
            tuple<list<T, allocator<T>>>,
        >(this, __args, __args_2)
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize, T: Copy, U: Copy>
    Construct<
        in_place_index_t<N>,
        *mut list<tuple<T>, allocator<tuple<T>>>,
        *const in_place_index_t<N>,
        list<tuple<T>, allocator<tuple<T>>>,
    >
    for __optional_storage_base<
        variant_3<
            ElementOfImplCorpusType,
            ListI8VariantTupleAllocator,
            ListI8TupleAllocator,
            vector<U, allocator<U>>,
            __copy_assignment<
                __traits<
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<U, allocator<U>>,
                >,
                __copy_constructor<
                    __traits<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<U, allocator<U>>,
                    >,
                    __base_3<
                        1,
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<U, allocator<U>>,
                        __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<U, allocator<U>>>,
                    >,
                >,
            >,
        >,
        __optional_destruct_base<
            variant_3<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<U, allocator<U>>,
                __copy_assignment<
                    __traits<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<U, allocator<U>>,
                    >,
                    __copy_constructor<
                        __traits<
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<U, allocator<U>>,
                        >,
                        __base_3<
                            1,
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<U, allocator<U>>,
                            __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<U, allocator<U>>>,
                        >,
                    >,
                >,
            >,
        >,
    >
where
    variant_3<
        ElementOfImplCorpusType,
        ListI8VariantTupleAllocator,
        ListI8TupleAllocator,
        vector<U, allocator<U>>,
        __copy_assignment<
            __traits<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<U, allocator<U>>,
            >,
            __copy_constructor<
                __traits<
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<U, allocator<U>>,
                >,
                __base_3<
                    1,
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<U, allocator<U>>,
                    __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<U, allocator<U>>>,
                >,
            >,
        >,
    >: variant::Construct_3<N, list<tuple<T>, allocator<tuple<T>>>>,
{
    #[inline(always)]
    unsafe fn __construct(
        this: *mut Self,
        __args: in_place_index_t<N>,
        __args_2: *mut list<tuple<T>, allocator<tuple<T>>>,
    ) {
        __optional_storage_base::<
            variant_3<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                vector<U, allocator<U>>,
                __copy_assignment<
                    __traits<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<U, allocator<U>>,
                    >,
                    __copy_constructor<
                        __traits<
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<U, allocator<U>>,
                        >,
                        __base_3<
                            1,
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<U, allocator<U>>,
                            __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<U, allocator<U>>>,
                        >,
                    >,
                >,
            >,
            __optional_destruct_base<
                variant_3<
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<U, allocator<U>>,
                    __copy_assignment<
                        __traits<
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<U, allocator<U>>,
                        >,
                        __copy_constructor<
                            __traits<
                                ElementOfImplCorpusType,
                                ListI8VariantTupleAllocator,
                                ListI8TupleAllocator,
                                vector<U, allocator<U>>,
                            >,
                            __base_3<
                                1,
                                ElementOfImplCorpusType,
                                ListI8VariantTupleAllocator,
                                ListI8TupleAllocator,
                                vector<U, allocator<U>>,
                                __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<U, allocator<U>>>,
                            >,
                        >,
                    >,
                >,
            >,
        >::__construct_in_place_index_t_3::<N, list<tuple<T>, allocator<tuple<T>>>>(this, __args, __args_2)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    Construct_2<
        *mut v8_isolate::Isolate,
        *mut MicrotaskQueue,
        MicrotasksScopeType,
        *mut *mut v8_isolate::Isolate,
        *mut T,
        MicrotasksScopeType,
    > for OptionalStorageBaseMicrotasksScope
{
    #[inline(always)]
    unsafe fn __construct(
        this: *mut Self,
        __args: *mut v8_isolate::Isolate,
        __args_2: *mut MicrotaskQueue,
        __args_3: MicrotasksScopeType,
    ) {
        OptionalStorageBaseMicrotasksScope::__construct_4::<
            *mut v8_isolate::Isolate,
            *mut MicrotaskQueue,
            MicrotasksScopeType,
            *mut *mut v8_isolate::Isolate,
            *mut T,
            MicrotasksScopeType,
            v8_microtask_queue::MicrotaskQueue,
        >(this, __args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl
    Construct_2<
        *mut Heap,
        EmbedderStackStateOrigin,
        EmbedderStackState,
        *mut Heap,
        EmbedderStackStateOrigin,
        *mut EmbedderStackState,
    > for OptionalStorageBaseEmbedderStackStateScope
{
    #[inline(always)]
    unsafe fn __construct(
        this: *mut Self,
        __args: *mut Heap,
        __args_2: EmbedderStackStateOrigin,
        __args_3: EmbedderStackState,
    ) {
        OptionalStorageBaseEmbedderStackStateScope::__construct_4::<
            *mut Heap,
            EmbedderStackStateOrigin,
            EmbedderStackState,
            *mut Heap,
            EmbedderStackStateOrigin,
            *mut EmbedderStackState,
            (),
        >(this, __args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> Construct_2<*mut Heap, *mut T, InGCTag, *mut *mut Heap, U, *const InGCTag>
    for OptionalStorageBaseMainAllocator
{
    #[inline(always)]
    unsafe fn __construct(this: *mut Self, __args: *mut Heap, __args_2: *mut T, __args_3: InGCTag) {
        OptionalStorageBaseMainAllocator::__construct_4::<
            *mut Heap,
            *mut T,
            InGCTag,
            *mut *mut Heap,
            U,
            *const InGCTag,
            SpaceWithLinearArea,
        >(this, __args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl Construct_2<*const u8, *const u8, *mut Zone, *const *const u8, *const u8, *mut *mut Zone>
    for OptionalStorageBaseU8ZoneVector
{
    #[inline(always)]
    unsafe fn __construct(this: *mut Self, __args: *const u8, __args_2: *const u8, __args_3: *mut Zone) {
        OptionalStorageBaseU8ZoneVector::__construct_4::<
            *const u8,
            *const u8,
            *mut Zone,
            *const *const u8,
            *const u8,
            *mut *mut Zone,
            (),
        >(this, __args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    Construct_2<
        *mut MaglevSubGraphBuilder,
        i32,
        InitializerListSubgraphBaseVariable,
        *mut MaglevSubGraphBuilder,
        T,
        InitializerListSubgraphBaseVariable,
    > for OptionalStorageBaseSubgraphBaseLabel
{
    #[inline(always)]
    unsafe fn __construct(
        this: *mut Self,
        __args: *mut MaglevSubGraphBuilder,
        __args_2: i32,
        __args_3: InitializerListSubgraphBaseVariable,
    ) {
        OptionalStorageBaseSubgraphBaseLabel::__construct_4::<
            *mut MaglevSubGraphBuilder,
            i32,
            InitializerListSubgraphBaseVariable,
            *mut MaglevSubGraphBuilder,
            T,
            InitializerListSubgraphBaseVariable,
            (),
        >(this, __args, __args_2, __args_3)
    }
}

#[cfg(feature = "shell")]
impl
    Construct<
        *mut v8_isolate::Isolate,
        Local<v8_primitive::String>,
        *mut *mut v8_isolate::Isolate,
        *mut Local<v8_primitive::String>,
    > for OptionalStorageBaseUtf8Value
{
    #[inline(always)]
    unsafe fn __construct(this: *mut Self, __args: *mut v8_isolate::Isolate, __args_2: Local<v8_primitive::String>) {
        OptionalStorageBaseUtf8Value::__construct_isolate_ptr_ref(this, __args, __args_2)
    }
}

#[cfg(feature = "v8")]
impl Construct<i32, *mut Zone, i32, *mut *mut Zone> for OptionalStorageBaseBitVector {
    #[inline(always)]
    unsafe fn __construct(this: *mut Self, __args: i32, __args_2: *mut Zone) {
        OptionalStorageBaseBitVector::__construct_i32(this, __args, __args_2)
    }
}

#[cfg(feature = "mksnapshot")]
impl Construct<usize, u32, usize, u32> for OptionalStorageBaseCodeCommentsIterator {
    #[inline(always)]
    unsafe fn __construct(this: *mut Self, __args: usize, __args_2: u32) {
        OptionalStorageBaseCodeCommentsIterator::__construct_usize(this, __args, __args_2)
    }
}

#[cfg(feature = "v8")]
impl Construct<*mut LiftoffAssembler, CpuFeature, *mut *mut LiftoffAssembler, *mut CpuFeature>
    for OptionalStorageBaseCpuFeatureScope
{
    #[inline(always)]
    unsafe fn __construct(this: *mut Self, __args: *mut LiftoffAssembler, __args_2: CpuFeature) {
        OptionalStorageBaseCpuFeatureScope::__construct_6::<LiftoffAssembler, CpuFeature, AssemblerBase>(
            this, __args, __args_2,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> Construct<*mut MaglevSubGraphBuilder, i32, *mut T, U> for OptionalStorageBaseSubgraphBaseLabel {
    #[inline(always)]
    unsafe fn __construct(this: *mut Self, __args: *mut MaglevSubGraphBuilder, __args_2: i32) {
        OptionalStorageBaseSubgraphBaseLabel::__construct_6::<
            MaglevSubGraphBuilder,
            i32,
            SubgraphBase<MaglevSubGraphBuilder, MaglevGraphBuilder>,
        >(this, __args, __args_2)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    Construct_2<
        *mut LocalHeap,
        *mut T,
        StrongAlias<IsNewGenerationTag, bool>,
        *mut *mut LocalHeap,
        *mut T,
        *const StrongAlias<IsNewGenerationTag, bool>,
    > for OptionalStorageBaseMainAllocator
{
    #[inline(always)]
    unsafe fn __construct(
        this: *mut Self,
        __args: *mut LocalHeap,
        __args_2: *mut T,
        __args_3: StrongAlias<IsNewGenerationTag, bool>,
    ) {
        OptionalStorageBaseMainAllocator::__construct_local_heap_ptr::<T>(this, __args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl Construct_7<OldSpace, *mut OldSpace> for OptionalStorageBaseMainAllocator {
    #[inline(always)]
    unsafe fn __construct(
        this: *mut Self,
        __args: *mut LocalHeap,
        __args_2: *mut OldSpace,
        __args_3: StrongAlias<IsNewGenerationTag, bool>,
        __args_4: *mut LinearAllocationArea,
    ) {
        OptionalStorageBaseMainAllocator::__construct_local_heap_old_space(this, __args, __args_2, __args_3, __args_4)
    }
}

#[cfg(feature = "v8")]
impl Construct_7<SpaceWithLinearArea, *mut SpaceWithLinearArea> for OptionalStorageBaseMainAllocator {
    #[inline(always)]
    unsafe fn __construct(
        this: *mut Self,
        __args: *mut LocalHeap,
        __args_2: *mut SpaceWithLinearArea,
        __args_3: StrongAlias<IsNewGenerationTag, bool>,
        __args_4: *mut LinearAllocationArea,
    ) {
        OptionalStorageBaseMainAllocator::__construct_local_heap_space_with_linear_area(
            this, __args, __args_2, __args_3, __args_4,
        )
    }
}

#[cfg(feature = "v8")]
impl
    Construct_2<
        *mut TimedHistogram,
        *mut Isolate,
        OptionalTimedHistogramScopeMode,
        *mut TimedHistogram,
        *mut *mut Isolate,
        OptionalTimedHistogramScopeMode,
    > for OptionalStorageBaseOptionalTimedHistogramScope
{
    #[inline(always)]
    unsafe fn __construct(
        this: *mut Self,
        __args: *mut TimedHistogram,
        __args_2: *mut Isolate,
        __args_3: OptionalTimedHistogramScopeMode,
    ) {
        OptionalStorageBaseOptionalTimedHistogramScope::__construct_timed_histogram_optional_timed_histogram_scope_mode(
            this, __args, __args_2, __args_3,
        )
    }
}

#[cfg(feature = "v8")]
impl Construct<*mut LocalIsolate, *mut Mutex, *mut LocalIsolate, *mut Mutex> for OptionalStorageBaseParkedMutexGuard {
    #[inline(always)]
    unsafe fn __construct(this: *mut Self, __args: *mut LocalIsolate, __args_2: *mut Mutex) {
        OptionalStorageBaseParkedMutexGuard::__construct_local_isolate(this, __args, __args_2)
    }
}

#[cfg(feature = "v8")]
impl
    Construct<
        *mut Isolate,
        GlobalSafepointForSharedSpaceIsolateTag,
        *mut Isolate,
        *const GlobalSafepointForSharedSpaceIsolateTag,
    > for OptionalStorageBaseSafepointScope
{
    #[inline(always)]
    unsafe fn __construct(this: *mut Self, __args: *mut Isolate, __args_2: GlobalSafepointForSharedSpaceIsolateTag) {
        OptionalStorageBaseSafepointScope::__construct_isolate_ptr(this, __args, __args_2)
    }
}

#[cfg(feature = "v8")]
impl Construct<*mut HeapObject, AllocationType, *mut HeapObject, AllocationType>
    for OptionalStorageBaseSharedObjectConditionalSafePublishGuard
{
    #[inline(always)]
    unsafe fn __construct(this: *mut Self, __args: *mut HeapObject, __args_2: AllocationType) {
        OptionalStorageBaseSharedObjectConditionalSafePublishGuard::__construct_heap_object(this, __args, __args_2)
    }
}

#[cfg(feature = "v8")]
impl Construct<*mut TimedHistogram, *mut Isolate, *mut TimedHistogram, *mut *mut Isolate>
    for OptionalStorageBaseTimedHistogramScope
{
    #[inline(always)]
    unsafe fn __construct(this: *mut Self, __args: *mut TimedHistogram, __args_2: *mut Isolate) {
        OptionalStorageBaseTimedHistogramScope::__construct_timed_histogram_timed_histogram_scope(
            this, __args, __args_2,
        )
    }
}

#[cfg(feature = "v8")]
impl Construct<i32, *mut Zone, i32, *mut *mut Zone> for OptionalStorageBaseBoolZoneList {
    #[inline(always)]
    unsafe fn __construct(this: *mut Self, __args: i32, __args_2: *mut Zone) {
        OptionalStorageBaseBoolZoneList::__construct_i32(this, __args, __args_2)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> Construct<i32, *mut Zone, i32, *mut Zone>
    for __optional_storage_base<ZoneList<Vector<T>>, OptionalDestructBaseTrue<ZoneList<Vector<T>>>>
{
    #[inline(always)]
    unsafe fn __construct(this: *mut Self, __args: i32, __args_2: *mut Zone) {
        __optional_storage_base::<ZoneList<Vector<T>>, OptionalDestructBaseTrue<ZoneList<Vector<T>>>>::__construct_7::<
            i32,
            *mut Zone,
        >(this, __args, __args_2)
    }
}

#[cfg(feature = "v8")]
impl Construct<i32, *mut Zone, i32, *mut Zone> for OptionalStorageBaseBytecodeLivenessMap {
    #[inline(always)]
    unsafe fn __construct(this: *mut Self, __args: i32, __args_2: *mut Zone) {
        OptionalStorageBaseBytecodeLivenessMap::__construct_7::<i32, *mut Zone>(this, __args, __args_2)
    }
}

#[cfg(feature = "v8")]
impl
    Construct<
        *const CallDescriptor,
        optional<BytecodeHandlerData>,
        *mut *const CallDescriptor,
        optional<BytecodeHandlerData>,
    > for OptionalStorageBaseBuiltinComponent
{
    #[inline(always)]
    unsafe fn __construct(this: *mut Self, __args: *const CallDescriptor, __args_2: optional<BytecodeHandlerData>) {
        OptionalStorageBaseBuiltinComponent::__construct_7::<*const CallDescriptor, optional<BytecodeHandlerData>>(
            this, __args, __args_2,
        )
    }
}

#[cfg(feature = "v8")]
impl Construct<*mut MaglevGraphBuilder, *mut ValueNode, *mut MaglevGraphBuilder, *mut *mut ValueNode>
    for OptionalStorageBaseMaglevGraphBuilder
{
    #[inline(always)]
    unsafe fn __construct(this: *mut Self, __args: *mut MaglevGraphBuilder, __args_2: *mut ValueNode) {
        OptionalStorageBaseMaglevGraphBuilder::__construct_7::<*mut MaglevGraphBuilder, *mut ValueNode>(
            this, __args, __args_2,
        )
    }
}

#[cfg(feature = "v8")]
impl
    Construct_4<
        Handle<TrustedByteArray>,
        Handle<BytecodeArray>,
        *mut Handle<TrustedByteArray>,
        *mut Handle<BytecodeArray>,
    > for OptionalStorageBaseBytecodeOffsetIterator
{
    #[inline(always)]
    unsafe fn __construct(this: *mut Self, __args: Handle<TrustedByteArray>, __args_2: Handle<BytecodeArray>) {
        OptionalStorageBaseBytecodeOffsetIterator::__construct_trusted_byte_array(this, __args, __args_2)
    }
}

#[cfg(feature = "v8")]
impl
    Construct_2<
        *mut BytecodeGenerator,
        *mut Scope,
        bytecode_register::Register,
        *mut *mut BytecodeGenerator,
        *mut *mut Scope,
        *mut bytecode_register::Register,
    > for OptionalStorageBaseContextScope_2
{
    #[inline(always)]
    unsafe fn __construct(
        this: *mut Self,
        __args: *mut BytecodeGenerator,
        __args_2: *mut Scope,
        __args_3: bytecode_register::Register,
    ) {
        OptionalStorageBaseContextScope_2::__construct_bytecode_generator(this, __args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl
    Construct_4<
        *mut LiftoffCompiler,
        *mut WasmFullDecoderLiftoffCompiler,
        *mut LiftoffCompiler,
        *mut *mut WasmFullDecoderLiftoffCompiler,
    > for OptionalStorageBaseTraceFunctionExit
{
    #[inline(always)]
    unsafe fn __construct(
        this: *mut Self,
        __args: *mut LiftoffCompiler,
        __args_2: *mut WasmFullDecoderLiftoffCompiler,
    ) {
        OptionalStorageBaseTraceFunctionExit::__construct_liftoff_compiler(this, __args, __args_2)
    }
}

pub trait ConstructFrom<_Tp, _That>: Sized {
    unsafe fn __construct_from(this: *mut Self, __opt: _That);
}

#[cfg(feature = "v8")]
pub trait ConstructFrom_2<T, _That>: Sized {
    unsafe fn __construct_from(this: *mut OptionalStorageBaseType_3, __opt: *mut _That);
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    ConstructFrom<
        DictionaryEntry<T>,
        *const OptionalCopyBaseFalse<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
    > for __optional_storage_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>
where
    T: ConstructCopy<*const T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn __construct_from(
        this: *mut Self,
        __opt: *const OptionalCopyBaseFalse<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
    ) {
        __optional_storage_base::<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>::__construct_from_dictionary_entry_optional_copy_base(this, __opt)
    }
}

impl<T: Copy, U: Copy>
    ConstructFrom<
        function<T, U>,
        *const OptionalCopyBaseFalse<function<T, U>, __optional_destruct_base<function<T, U>>>,
    > for __optional_storage_base<function<T, U>, __optional_destruct_base<function<T, U>>>
where
    __policy_func<unsafe fn(T, U)>: NewCopy,
{
    #[inline(always)]
    unsafe fn __construct_from(
        this: *mut Self,
        __opt: *const OptionalCopyBaseFalse<function<T, U>, __optional_destruct_base<function<T, U>>>,
    ) {
        __optional_storage_base::<function<T, U>, __optional_destruct_base<function<T, U>>>::__construct_from_fn_fn_function___optional_copy_base(this, __opt)
    }
}

#[cfg(feature = "v8")]
impl ConstructFrom<function_106, *const OptionalCopyBaseFnFunction_20> for OptionalStorageBaseFnFunction_20 {
    #[inline(always)]
    unsafe fn __construct_from(this: *mut Self, __opt: *const OptionalCopyBaseFnFunction_20) {
        OptionalStorageBaseFnFunction_20::__construct_from_fn_fn_function___optional_copy_base(this, __opt)
    }
}

#[cfg(feature = "debug_helper")]
impl ConstructFrom<basic_string<i8>, *const OptionalCopyBaseStringBasicString>
    for OptionalStorageBaseStringBasicString
{
    #[inline(always)]
    unsafe fn __construct_from(this: *mut Self, __opt: *const OptionalCopyBaseStringBasicString) {
        OptionalStorageBaseStringBasicString::__construct_from_string___optional_copy_base(this, __opt)
    }
}

#[cfg(feature = "v8")]
impl<const N: usize> ConstructFrom_2<FloatType<N>, optional<FloatType<N>>> for OptionalStorageBaseType_3 {
    #[inline(always)]
    unsafe fn __construct_from(this: *mut Self, __opt: *mut optional<FloatType<N>>) {
        OptionalStorageBaseType_3::__construct_from_optional::<N>(this, __opt)
    }
}

#[cfg(feature = "v8")]
impl<const N: usize> ConstructFrom_2<WordType<N>, optional<WordType<N>>> for OptionalStorageBaseType_3 {
    #[inline(always)]
    unsafe fn __construct_from(this: *mut Self, __opt: *mut optional<WordType<N>>) {
        OptionalStorageBaseType_3::__construct_from_optional_2::<N>(this, __opt)
    }
}

pub trait AssignFrom<_Tp, _That>: Sized {
    unsafe fn __assign_from(this: *mut Self, __opt: *mut _That);
}

#[cfg(feature = "unittests")]
impl AssignFrom<DictionaryEntry<basic_string<i8>>, OptionalMoveAssignBaseStringDictionaryEntry>
    for OptionalStorageBaseStringDictionaryEntry
{
    #[inline(always)]
    unsafe fn __assign_from(this: *mut Self, __opt: *mut OptionalMoveAssignBaseStringDictionaryEntry) {
        OptionalStorageBaseStringDictionaryEntry::__assign_from(this, __opt)
    }
}

#[cfg(feature = "unittests")]
impl AssignFrom<ASTNode, OptionalMoveAssignBaseFalse<ASTNode, OptionalMoveBaseASTNode>> for OptionalStorageBaseASTNode {
    #[inline(always)]
    unsafe fn __assign_from(
        this: *mut Self,
        __opt: *mut OptionalMoveAssignBaseFalse<ASTNode, OptionalMoveBaseASTNode>,
    ) {
        OptionalStorageBaseASTNode::__assign_from(this, __opt)
    }
}

#[cfg(feature = "v8")]
impl
    AssignFrom<
        MemoryChunkAllocationResult,
        OptionalMoveAssignBaseFalse<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult>,
    > for OptionalStorageBaseMemoryChunkAllocationResult
{
    #[inline(always)]
    unsafe fn __assign_from(
        this: *mut Self,
        __opt: *mut OptionalMoveAssignBaseFalse<
            MemoryChunkAllocationResult,
            OptionalMoveBaseMemoryChunkAllocationResult,
        >,
    ) {
        OptionalStorageBaseMemoryChunkAllocationResult::__assign_from(this, __opt)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    AssignFrom<
        DictionaryEntry<vector<T, allocator<T>>>,
        OptionalMoveAssignBaseFalse<
            DictionaryEntry<vector<T, allocator<T>>>,
            __optional_move_base<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
            >,
        >,
    >
    for __optional_storage_base<
        DictionaryEntry<vector<T, allocator<T>>>,
        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
    >
{
    #[inline(always)]
    unsafe fn __assign_from(
        this: *mut Self,
        __opt: *mut OptionalMoveAssignBaseFalse<
            DictionaryEntry<vector<T, allocator<T>>>,
            __optional_move_base<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
            >,
        >,
    ) {
        __optional_storage_base::<
            DictionaryEntry<vector<T, allocator<T>>>,
            __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
        >::__assign_from_vector_dictionary_entry_optional_move_assign_base(this, __opt)
    }
}

impl AssignFrom<basic_string<i8>, OptionalMoveAssignBaseStringBasicString> for OptionalStorageBaseStringBasicString {
    #[inline(always)]
    unsafe fn __assign_from(this: *mut Self, __opt: *mut OptionalMoveAssignBaseStringBasicString) {
        OptionalStorageBaseStringBasicString::__assign_from_string___optional_move_assign_base(this, __opt)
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
        Self {
            base: __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::with_in_place_t_and_::<_Tp, T>(p1, p2),
        }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::new() } }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::assign_move(
            this as *mut __optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>>,
            p1 as *mut __optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>>,
        );
        this
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::construct(
            this as *mut __optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>>,
        );
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self {
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::assign(
            this as *mut __optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>>,
            p1 as *const __optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>>,
        );
        this
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__2(p1: in_place_t, p2: *const _Tp) -> Self {
        Self { base: __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::with_in_place_t_and__2(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__3(p1: in_place_t, p2: *mut _Tp) -> Self {
        Self { base: __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::with_in_place_t_and__3(p1, p2) }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn with_in_place_t_and__4<T: Copy>(p1: in_place_t, p2: T) -> Self
    where
        _Tp: maybe_handles::New<T>,
    {
        Self {
            base: __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::with_in_place_t_and__4::<T>(p1, p2),
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__6<T: Copy, U: Copy>(p1: in_place_t, p2: T) -> Self
    where
        _Tp: v8_local_handle::New<T, U>,
    {
        Self {
            base: __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::with_in_place_t_and__6::<T, U>(p1, p2),
        }
    }
}

impl __optional_copy_base<i32> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: OptionalStorageBaseUCollationResult::new_2() } }
}

pub trait New_4: Sized {
    unsafe fn new() -> Self;
}

impl __optional_copy_base<i8> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: OptionalStorageBaseI8::new_2() } }
}

impl<T: Copy> __optional_copy_base<*const T> {
    #[inline]
    pub unsafe fn new_3() -> Self {
        Self { base: __optional_storage_base::<*const T, OptionalDestructBaseTrue<*const T>>::new_3() }
    }
}

impl<T: Copy> __optional_copy_base<*mut T> {
    #[inline]
    pub unsafe fn new_4() -> Self {
        Self { base: __optional_storage_base::<*mut T, OptionalDestructBaseTrue<*mut T>>::new_4() }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__ptr_move<U: Copy>(p1: in_place_t, p2: *mut U) -> Self {
        Self {
            base: __optional_storage_base::<*mut T, OptionalDestructBaseTrue<*mut T>>::with_in_place_t_and__ptr_move::<U>(
                p1, p2,
            ),
        }
    }
}

impl __optional_copy_base<usize> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: OptionalStorageBaseElementOfImplCorpusType::new_2() } }

    #[inline]
    pub unsafe fn with_in_place_t_and__5(p1: in_place_t, p2: i32) -> Self {
        Self { base: OptionalStorageBaseElementOfImplCorpusType::with_in_place_t_and__5(p1, p2) }
    }
}

pub type OptionalCopyBaseI32Array = __optional_copy_base<array<i32, 4>>;

pub type OptionalCopyBaseU8Array = __optional_copy_base<array<u8, 16>>;

pub type OptionalCopyBaseI32Pair = __optional_copy_base<pair<i32, i32>>;

pub type OptionalCopyBaseU32Pair = __optional_copy_base<pair<u32, u32>>;

pub type OptionalCopyBaseUsizePair = __optional_copy_base<pair<usize, usize>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseMaybeObjectHandle = __optional_copy_base<pair<MaybeObjectHandle, MaybeObjectHandle>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseContextRef = __optional_copy_base<pair<ContextRef, usize>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseNodeU32 = __optional_copy_base<pair<*mut Node, u32>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseNodeUsize = __optional_copy_base<pair<*mut Node, usize>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseUseInterval = __optional_copy_base<pair<UseInterval, UseInterval>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseModuleTypeIndex = __optional_copy_base<pair<ModuleTypeIndex, u32>>;

pub type OptionalCopyBaseStringView = __optional_copy_base<basic_string_view<i8, CharTraitsI8>>;

impl OptionalCopyBaseStringView {
    #[inline]
    pub unsafe fn with_in_place_t_and__i8<const N: usize>(p1: in_place_t, p2: *const [i8; N]) -> Self {
        Self { base: OptionalStorageBaseStringView::with_in_place_t_and__i8::<N>(p1, p2) }
    }
}

pub type OptionalCopyBaseElementOfImplCorpusTypeTupleTrue = __optional_copy_base<tuple_2<ElementOfImplCorpusType, u8>>;

pub type OptionalCopyBaseElementOfImplCorpusTypeTupleTuple = __optional_copy_base<tuple<tuple<usize>>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseElementOfImplCorpusTypeTupleVariantTupleVariantTuple =
    __optional_copy_base<tuple_2<VariantElementOfImplCorpusTypeTupleTuple, bool>>;

pub type OptionalCopyBaseU8Tuple = __optional_copy_base<tuple_2<u8, ElementOfImplCorpusType>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseMap = __optional_copy_base<tuple<V<Map>>>;

impl __optional_copy_base<u32> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: OptionalStorageBaseUnitValue::new_2() } }
}

impl __optional_copy_base<u8> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: OptionalStorageBaseU8::new_2() } }
}

impl __optional_copy_base<u16> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: OptionalStorageBaseU16::new_2() } }
}

#[cfg(feature = "v8")]
pub type OptionalCopyBaseJSRegExpFlag = __optional_copy_base<Flags<JSRegExpFlag, u32>>;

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

impl __optional_copy_base<MemoryRegion> {
    #[inline]
    pub unsafe fn construct_with_in_place_t(this: *mut Self, p1: in_place_t, p2: *mut MemoryRegion) {
        OptionalStorageBaseMemoryRegion_2::construct_with_in_place_t::<*mut MemoryRegion, MemoryRegion, 0>(
            this as *mut OptionalStorageBaseMemoryRegion_2,
            p1,
            p2,
        );
    }
}

#[cfg(feature = "v8")]
pub type OptionalCopyBaseJSDispatchHandle = __optional_copy_base<StrongAlias<JSDispatchHandleAliasTag, u32>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseResizableFlag = __optional_copy_base<StrongAlias<ResizableFlagTag, bool>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseAllowHandleDereference =
    __optional_copy_base<PerThreadAssertScopeEmpty_2<true, { PerThreadAssertType::HANDLE_DEREFERENCE_ASSERT as u32 }>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseFreelistHead = __optional_copy_base<FreelistHead<CppHeapPointerTableEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseFreelistHead_2 = __optional_copy_base<FreelistHead<ExternalPointerTableEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseFreelistHead_3 = __optional_copy_base<FreelistHead<JSDispatchEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseFreelistHead_4 = __optional_copy_base<FreelistHead<TrustedPointerTableEntry, 67108864>>;

#[cfg(feature = "v8")]
impl __optional_copy_base<TNode<JSReceiver>> {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn with_in_place_t_and_checked_node_move<T: Copy>(
        p1: in_place_t,
        p2: *mut CodeAssemblerCheckedNode<T, true>,
    ) -> Self {
        Self { base: OptionalStorageBaseJSReceiver::with_in_place_t_and_checked_node_move::<T>(p1, p2) }
    }
}

#[cfg(feature = "v8")]
pub type OptionalCopyBaseSmi = __optional_copy_base<TaggedUnion<UnionSwissNameDictionary, TaggedObject>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseKnownCondition = __optional_copy_base<
    KnownCondition<EmitProjectionReducer<ValueNumberingReducerLoopStackCheckElisionReducerLateLoadEliminationReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseKnownCondition_2 = __optional_copy_base<
    KnownCondition<EmitProjectionReducer<ValueNumberingReducerMachineOptimizationReducerBranchEliminationReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseKnownCondition_3 =
    __optional_copy_base<KnownCondition<LateLoadEliminationReducer_2<WasmCodeCoverageReducer>>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseKnownCondition_4 = __optional_copy_base<
    KnownCondition<MachineOptimizationReducer<EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseSnapshotTableSnapshot = __optional_copy_base<SnapshotTableSnapshot<OpIndex, VariableData>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseSnapshotTableSnapshot_2 =
    __optional_copy_base<SnapshotTableSnapshot<StoreObservability, MaybeRedundantStoresKeyData>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseBoolSnapshotTableKey = __optional_copy_base<SnapshotTableKey<bool, NoKeyData>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseTypeSnapshotTableKey = __optional_copy_base<SnapshotTableKey<Type, NoKeyData>>;

#[cfg(feature = "v8")]
impl __optional_copy_base<Type> {
    #[inline]
    pub unsafe fn with_in_place_t_and__move<const N: usize>(p1: in_place_t, p2: *mut WordType<N>) -> Self {
        Self { base: OptionalStorageBaseType_3::with_in_place_t_and__move::<N>(p1, p2) }
    }
}

#[cfg(feature = "v8")]
pub type OptionalCopyBaseWord32 = __optional_copy_base<V<WordWithBits<32>>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseSubgraphBaseVariable =
    __optional_copy_base<SubgraphBaseVariable<MaglevSubGraphBuilder, MaglevGraphBuilder>>;

impl<_Tp: Copy> New_4 for __optional_copy_base<_Tp> {
    #[inline(always)]
    unsafe fn new() -> Self { __optional_copy_base::<_Tp>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalCopyBaseFalse<_Tp, T> {
    pub base: __optional_storage_base<_Tp, T>,
    pub _of: std::marker::PhantomData<_Tp>,
}

pub type OptionalCopyBaseCord = OptionalCopyBaseFalse<Cord, __optional_destruct_base<Cord>>;

impl<_Tp: Copy> OptionalCopyBaseFalse<_Tp, __optional_destruct_base<_Tp>> {
    #[inline]
    pub unsafe fn construct_with_in_place_t_ref(this: *mut Self, p1: in_place_t, p2: *mut _Tp)
    where
        _Tp: ConstructCopy<*const _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0>,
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
        _Tp: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::destroy(
            this as *mut __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>,
        );
    }

    #[inline]
    pub unsafe fn with_in_place_t<T: Copy, U: Copy>(p1: in_place_t, p2: T) -> Self
    where
        _Tp: modules_fuzztest::New<T, false, (), (), (), false>,
    {
        Self {
            base: __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::with_in_place_t_and_::<T, U>(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_in_place_t(p1: in_place_t, p2: *mut _Tp) -> Self
    where
        _Tp: modules_fuzztest::New<*const _Tp, false, (), (), (), false>,
    {
        Self {
            base: __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::with_in_place_t_and__ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn construct_with_in_place_t_2<T: Copy>(this: *mut Self, p1: in_place_t, p2: *mut T)
    where
        _Tp: Construct_13<T>,
    {
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::construct_with_in_place_t_3::<T>(
            this as *mut __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn destroy_8(this: *mut Self) {
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::destroy_8(
            this as *mut __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::construct(
            this as *mut __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>,
        );
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, __opt: *const Self)
    where
        __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>: ConstructFrom<_Tp, *const Self>,
    {
        let made = __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::new();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made as *const u8,
            core::mem::offset_of!(__optional_storage_base<_Tp, __optional_destruct_base<_Tp>>, base.__engaged)
                + size_of::<bool>(),
        );
        <__optional_storage_base<_Tp, __optional_destruct_base<_Tp>> as ConstructFrom<_Tp, *const Self>>::__construct_from(this as *mut __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>, __opt);
    }

    #[inline]
    pub unsafe fn construct_copy_optional_copy_base(this: *mut Self, __opt: *const Self)
    where
        _Tp: ConstructCopy<*const _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        let made = __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::new();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made as *const u8,
            core::mem::offset_of!(__optional_storage_base<_Tp, __optional_destruct_base<_Tp>>, base.__engaged)
                + size_of::<bool>(),
        );

        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__construct_from_optional_copy_base(
            this as *mut __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>,
            __opt,
        );
    }
}

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseStringFlatHashMap =
    OptionalCopyBaseFalse<FlatHashMapString, __optional_destruct_base<FlatHashMapString>>;

pub type OptionalCopyBaseStream = OptionalCopyBaseFalse<Stream, __optional_destruct_base<Stream>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseStackStartScope =
    OptionalCopyBaseFalse<StackStartScope, __optional_destruct_base<StackStartScope>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseSweptPageState =
    OptionalCopyBaseFalse<SweptPageState, __optional_destruct_base<SweptPageState>>;

impl<_Tp: Copy, T: Copy> OptionalCopyBaseFalse<_Tp, T> {
    #[inline]
    pub unsafe fn construct_with_in_place_t<U: Copy, V: Copy, const N: usize>(this: *mut Self, p1: in_place_t, p2: U)
    where
        T: Construct_3<U, V, N>,
    {
        __optional_storage_base::<_Tp, T>::construct_with_in_place_t::<U, V, N>(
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
        Self { base: __optional_storage_base::<_Tp, T>::new(), _of: std::marker::PhantomData }
    }
}

#[cfg(feature = "v8")]
pub type OptionalCopyBaseCheckedAllocationSampler =
    OptionalCopyBaseFalse<CheckedAllocationSampler, __optional_destruct_base<CheckedAllocationSampler>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseInternalScope = OptionalCopyBaseFalse<
    StatsCollectorInternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>,
    OptionalDestructBaseInternalScope,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseCopyableAny = OptionalCopyBaseFalse<CopyableAny, __optional_destruct_base<CopyableAny>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseStringDictionaryEntry =
    OptionalCopyBaseFalse<DictionaryEntry<basic_string<i8>>, OptionalDestructBaseStringDictionaryEntry>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseI32VectorDictionaryEntry = OptionalCopyBaseFalse<
    DictionaryEntry<VectorI32Allocator>,
    __optional_destruct_base<DictionaryEntry<VectorI32Allocator>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseU8VectorDictionaryEntry =
    OptionalCopyBaseFalse<DictionaryEntry<VectorWasmType>, __optional_destruct_base<DictionaryEntry<VectorWasmType>>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseU16VectorDictionaryEntry = OptionalCopyBaseFalse<
    DictionaryEntry<VectorU16Allocator>,
    __optional_destruct_base<DictionaryEntry<VectorU16Allocator>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseFuzzTestFuzzerImplInput =
    OptionalCopyBaseFalse<FuzzTestFuzzerImplInput, __optional_destruct_base<FuzzTestFuzzerImplInput>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseASTNode = OptionalCopyBaseFalse<ASTNode, __optional_destruct_base<ASTNode>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseIRObject = OptionalCopyBaseFalse<IRObject, __optional_destruct_base<IRObject>>;

pub type OptionalCopyBaseUnicodeString = OptionalCopyBaseFalse<UnicodeString, __optional_destruct_base<UnicodeString>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseFnFunction = OptionalCopyBaseFalse<
    function<*mut VectorStringMapAllocator>,
    __optional_destruct_base<function<*mut VectorStringMapAllocator>>,
>;

pub type OptionalCopyBaseFnFunction_2 = OptionalCopyBaseFalse<
    function<*mut VectorI32SetAllocator>,
    __optional_destruct_base<function<*mut VectorI32SetAllocator>>,
>;

pub type OptionalCopyBaseFnFunction_3 = OptionalCopyBaseFalse<
    function<*mut VectorStringAllocator>,
    __optional_destruct_base<function<*mut VectorStringAllocator>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseFnFunction_4 = OptionalCopyBaseFalse<
    function<*mut VectorValueVectorAllocator>,
    __optional_destruct_base<function<*mut VectorValueVectorAllocator>>,
>;

pub type OptionalCopyBaseFnFunction_5 = OptionalCopyBaseFalse<
    function<*mut VectorI32VectorAllocator>,
    __optional_destruct_base<function<*mut VectorI32VectorAllocator>>,
>;

pub type OptionalCopyBaseFnFunction_6 = OptionalCopyBaseFalse<
    function<*mut VectorU8VectorAllocator>,
    __optional_destruct_base<function<*mut VectorU8VectorAllocator>>,
>;

pub type OptionalCopyBaseFnFunction_7 = OptionalCopyBaseFalse<
    function<*mut VectorU16VectorAllocator>,
    __optional_destruct_base<function<*mut VectorU16VectorAllocator>>,
>;

pub type OptionalCopyBaseFnFunction_8 = OptionalCopyBaseFalse<
    function<*mut VectorDriverActionSpecVectorAllocator>,
    __optional_destruct_base<function<*mut VectorDriverActionSpecVectorAllocator>>,
>;

pub type OptionalCopyBaseFnFunction_9 = OptionalCopyBaseFalse<
    function<*mut VectorEdgeSpecVectorAllocator>,
    __optional_destruct_base<function<*mut VectorEdgeSpecVectorAllocator>>,
>;

pub type OptionalCopyBaseFnFunction_10 = OptionalCopyBaseFalse<
    function<*mut VectorSourceModuleSpecVectorAllocator>,
    __optional_destruct_base<function<*mut VectorSourceModuleSpecVectorAllocator>>,
>;

pub type OptionalCopyBaseFnFunction_11 = OptionalCopyBaseFalse<
    function<*mut VectorStmtSpecVectorAllocator>,
    __optional_destruct_base<function<*mut VectorStmtSpecVectorAllocator>>,
>;

pub type OptionalCopyBaseFnFunction_12 = OptionalCopyBaseFalse<
    function<*mut VectorSyntheticModuleKindVectorAllocator>,
    __optional_destruct_base<function<*mut VectorSyntheticModuleKindVectorAllocator>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseFnFunction_13 = OptionalCopyBaseFalse<
    function<*mut VectorFuzzBinopOpVectorAllocator>,
    __optional_destruct_base<function<*mut VectorFuzzBinopOpVectorAllocator>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseFnFunction_14 = OptionalCopyBaseFalse<
    function<*mut VectorFieldTypeVectorAllocator>,
    __optional_destruct_base<function<*mut VectorFieldTypeVectorAllocator>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseFnFunction_15 = OptionalCopyBaseFalse<
    function<*mut VectorModuleVectorAllocator>,
    __optional_destruct_base<function<*mut VectorModuleVectorAllocator>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseFnFunction_16 = OptionalCopyBaseFalse<
    function<*mut VectorRecursionGroupVectorAllocator>,
    __optional_destruct_base<function<*mut VectorRecursionGroupVectorAllocator>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseFnFunction_17 = OptionalCopyBaseFalse<
    function<*mut VectorSubTypeVectorAllocator>,
    __optional_destruct_base<function<*mut VectorSubTypeVectorAllocator>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseFnFunction_18 = OptionalCopyBaseFalse<
    function<*mut VectorValTypeVectorAllocator>,
    __optional_destruct_base<function<*mut VectorValTypeVectorAllocator>>,
>;

#[cfg(feature = "torque_base")]
pub type OptionalCopyBaseFnFunction_19 =
    OptionalCopyBaseFalse<function<*mut LocationReference>, __optional_destruct_base<function<*mut LocationReference>>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseFnFunction_20 = OptionalCopyBaseFalse<function_106, __optional_destruct_base<function_106>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseFnFunction_21 =
    OptionalCopyBaseFalse<function<*const __policy_storage, *mut Node>, OptionalDestructBaseFn>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseCopyableAnyList =
    OptionalCopyBaseFalse<ListCopyableAny, __optional_destruct_base<ListCopyableAny>>;

pub type OptionalCopyBaseElementOfImplCorpusTypeList = OptionalCopyBaseFalse<
    ListElementOfImplCorpusTypeAllocator,
    __optional_destruct_base<ListElementOfImplCorpusTypeAllocator>,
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

pub type OptionalCopyBaseI32List = OptionalCopyBaseFalse<ListI32Allocator, __optional_destruct_base<ListI32Allocator>>;

pub type OptionalCopyBaseI8TupleList =
    OptionalCopyBaseFalse<ListI8TupleAllocator, __optional_destruct_base<ListI8TupleAllocator>>;

pub type OptionalCopyBaseElementOfImplCorpusTypeTupleListElementOfImplCorpusType = OptionalCopyBaseFalse<
    ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType,
    __optional_destruct_base<ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType>,
>;

pub type OptionalCopyBaseElementOfImplCorpusTypeTupleListU8 = OptionalCopyBaseFalse<
    ListElementOfImplCorpusTypeTupleAllocatorU8,
    __optional_destruct_base<ListElementOfImplCorpusTypeTupleAllocatorU8>,
>;

pub type OptionalCopyBaseU8TupleListTupleList =
    OptionalCopyBaseFalse<ListU8TupleListTupleAllocator, __optional_destruct_base<ListU8TupleListTupleAllocator>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseStringTupleList = OptionalCopyBaseFalse<ListString, __optional_destruct_base<ListString>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseI8VariantTupleList =
    OptionalCopyBaseFalse<ListI8VariantTupleAllocator, __optional_destruct_base<ListI8VariantTupleAllocator>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseElementOfImplCorpusTypeTupleVariantTupleList = OptionalCopyBaseFalse<
    ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
    __optional_destruct_base<ListElementOfImplCorpusTypeTupleVariantTupleAllocator>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseVariantTupleListTupleVariantTupleList =
    OptionalCopyBaseFalse<ListVariant, __optional_destruct_base<ListVariant>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseElementOfImplCorpusTypeTupleVariantTupleVariantTupleList = OptionalCopyBaseFalse<
    ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator,
    __optional_destruct_base<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
>;

pub type OptionalCopyBaseU8TupleList =
    OptionalCopyBaseFalse<ListU8TupleAllocator, __optional_destruct_base<ListU8TupleAllocator>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseTupleVariantTupleListTupleVariantList =
    OptionalCopyBaseFalse<ListTuple, __optional_destruct_base<ListTuple>>;

pub type OptionalCopyBaseLocale = OptionalCopyBaseFalse<locale, __optional_destruct_base<locale>>;

pub type OptionalCopyBaseOfstream = OptionalCopyBaseFalse<basic_ofstream, __optional_destruct_base<basic_ofstream>>;

pub type OptionalCopyBaseJitPageReferencePair =
    OptionalCopyBaseFalse<pair<JitPageReference, JitPageReference>, OptionalDestructBaseJitPageReference>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseWasmWrapperHandle =
    OptionalCopyBaseFalse<shared_ptr<WasmWrapperHandle>, __optional_destruct_base<shared_ptr<WasmWrapperHandle>>>;

pub type OptionalCopyBaseStringBasicString =
    OptionalCopyBaseFalse<basic_string<i8>, __optional_destruct_base<basic_string<i8>>>;

impl OptionalCopyBaseStringBasicString {
    #[inline]
    pub unsafe fn construct_with_in_place_t_i8<const N: usize>(this: *mut Self, p1: in_place_t, p2: *const [i8; N]) {
        OptionalStorageBaseStringBasicString::construct_with_in_place_t_i8::<N>(
            this as *mut OptionalStorageBaseStringBasicString,
            p1,
            p2,
        );
    }
}

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseCopyableAnyTupleCopyableAnyCopyableAny = OptionalCopyBaseFalse<
    TupleCopyableAnyCopyableAnyCopyableAny_2,
    __optional_destruct_base<TupleCopyableAnyCopyableAnyCopyableAny_2>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseCopyableAnyTupleCopyableAnyCopyableAny_2 =
    OptionalCopyBaseFalse<TupleCopyableAnyCopyableAny_2, __optional_destruct_base<TupleCopyableAnyCopyableAny_2>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseCopyableAnyTupleCopyableAny =
    OptionalCopyBaseFalse<tuple_2<CopyableAny, CopyableAny>, OptionalDestructBaseCopyableAnyTuple>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseCopyableAnyTuple =
    OptionalCopyBaseFalse<tuple<CopyableAny>, __optional_destruct_base<tuple<CopyableAny>>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseElementOfImplCorpusTypeTupleFalse = OptionalCopyBaseFalse<
    TupleCopyableAnyElementOfImplCorpusType_2,
    __optional_destruct_base<TupleCopyableAnyElementOfImplCorpusType_2>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseElementOfImplCorpusTypeTupleFalse_2 = OptionalCopyBaseFalse<
    tuple_2<ElementOfImplCorpusType, CopyableAny>,
    OptionalDestructBaseElementOfImplCorpusTypeTupleFalse,
>;

impl<T: Copy> OptionalCopyBaseFalse<tuple_2<usize, T>, __optional_destruct_base<tuple_2<usize, T>>> {
    #[inline]
    pub unsafe fn destroy_3(this: *mut Self)
    where
        T: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        __optional_storage_base::<tuple_2<usize, T>, __optional_destruct_base<tuple_2<usize, T>>>::destroy_3(
            this as *mut __optional_storage_base<tuple_2<usize, T>, __optional_destruct_base<tuple_2<usize, T>>>,
        );
    }
}

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseElementOfImplCorpusTypeTupleCopyableAny = OptionalCopyBaseFalse<
    TupleElementOfImplCorpusTypeCopyableAny_2,
    __optional_destruct_base<TupleElementOfImplCorpusTypeCopyableAny_2>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseElementOfImplCorpusTypeTupleElementOfImplCorpusType = OptionalCopyBaseFalse<
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    __optional_destruct_base<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseElementOfImplCorpusTypeTupleCopyableAnyTuple = OptionalCopyBaseFalse<
    TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
    __optional_destruct_base<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseElementOfImplCorpusTypeTupleBool =
    OptionalCopyBaseFalse<TupleCopyableAnyTupleCopyableAny, __optional_destruct_base<TupleCopyableAnyTupleCopyableAny>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseASTNodeTuple =
    OptionalCopyBaseFalse<TupleCopyableAnyASTNode_2, __optional_destruct_base<TupleCopyableAnyASTNode_2>>;

pub type OptionalCopyBaseI32TupleBool = OptionalCopyBaseFalse<TupleI32U8U8, __optional_destruct_base<TupleI32U8U8>>;

pub type OptionalCopyBaseI32TupleU8 =
    OptionalCopyBaseFalse<TupleI32U8U8Allocator, __optional_destruct_base<TupleI32U8U8Allocator>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseCopyableAnyListTuple =
    OptionalCopyBaseFalse<tuple<ListCopyableAny>, __optional_destruct_base<tuple<ListCopyableAny>>>;

pub type OptionalCopyBaseI32ListTuple =
    OptionalCopyBaseFalse<tuple_2<ListI32Allocator, ListI32Allocator>, OptionalDestructBaseI32ListTuple>;

impl<T: Copy>
    OptionalCopyBaseFalse<
        tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>,
        __optional_destruct_base<tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>>,
    >
{
    #[inline]
    pub unsafe fn destroy_4(this: *mut Self) {
        __optional_storage_base::<
            tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>,
            __optional_destruct_base<tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>>,
        >::destroy_4(
            this as *mut __optional_storage_base<
                tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>,
                __optional_destruct_base<tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>>,
            >,
        );
    }
}

pub type OptionalCopyBaseU8TupleListTupleListTuple = OptionalCopyBaseFalse<
    TupleElementOfImplCorpusTypeListU8,
    __optional_destruct_base<TupleElementOfImplCorpusTypeListU8>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseStringTupleListTuple =
    OptionalCopyBaseFalse<tuple<ListString>, __optional_destruct_base<tuple<ListString>>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseElementOfImplCorpusTypeTupleVariantTupleListTuple = OptionalCopyBaseFalse<
    tuple_2<
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
    >,
    OptionalDestructBaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseTupleListTupleVariantTupleListTuple =
    OptionalCopyBaseFalse<tuple_2<ListVariant, ElementOfImplCorpusType>, OptionalDestructBaseTuple>;

impl<T: Copy, U: Copy> OptionalCopyBaseFalse<tuple_2<T, U>, __optional_destruct_base<tuple_2<T, U>>> {
    #[inline]
    pub unsafe fn destroy_5(this: *mut Self)
    where
        T: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        __optional_storage_base::<tuple_2<T, U>, __optional_destruct_base<tuple_2<T, U>>>::destroy_5(
            this as *mut __optional_storage_base<tuple_2<T, U>, __optional_destruct_base<tuple_2<T, U>>>,
        );
    }
}

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseTupleVariantTupleVariantTupleListTuple = OptionalCopyBaseFalse<
    tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
    __optional_destruct_base<tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>>,
>;

pub type OptionalCopyBaseU8TupleListTuple = OptionalCopyBaseFalse<
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8,
    __optional_destruct_base<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseVariantTupleListTupleVariantListTuple =
    OptionalCopyBaseFalse<tuple<ListTuple>, __optional_destruct_base<tuple<ListTuple>>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseStringTupleCopyableAny = OptionalCopyBaseFalse<
    TupleCopyableAnyStringBasicString,
    __optional_destruct_base<TupleCopyableAnyStringBasicString>,
>;

pub type OptionalCopyBaseStringTupleString =
    OptionalCopyBaseFalse<TupleStringBasicStringString, __optional_destruct_base<TupleStringBasicStringString>>;

pub type OptionalCopyBaseStringTupleI8 =
    OptionalCopyBaseFalse<tuple<basic_string<i8>>, OptionalDestructBaseStringTuple>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseCopyableAnyTupleTupleI32 = OptionalCopyBaseFalse<
    TupleCopyableAnyCopyableAnyTupleCopyableAny,
    __optional_destruct_base<TupleCopyableAnyCopyableAnyTupleCopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseCopyableAnyTupleTuple =
    OptionalCopyBaseFalse<tuple<tuple<CopyableAny>>, OptionalDestructBaseCopyableAnyTupleTuple>;

pub type OptionalCopyBaseU8TupleListTupleListTupleTuple = OptionalCopyBaseFalse<
    tuple<TupleElementOfImplCorpusTypeListU8>,
    __optional_destruct_base<tuple<TupleElementOfImplCorpusTypeListU8>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseTupleVariantTupleListTupleVariantTuple =
    OptionalCopyBaseFalse<TupleBoolElementOfImplCorpusType, __optional_destruct_base<TupleBoolElementOfImplCorpusType>>;

pub type OptionalCopyBaseI32VectorTuple =
    OptionalCopyBaseFalse<tuple_2<VectorI32Allocator, i32>, OptionalDestructBaseI32VectorTuple>;

pub type OptionalCopyBaseUsizeTuple =
    OptionalCopyBaseFalse<TupleStringBasicStringUsize, __optional_destruct_base<TupleStringBasicStringUsize>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseDuration =
    OptionalCopyBaseFalse<UniquePtrDuration, __optional_destruct_base<UniquePtrDuration>>;

impl<T: Copy>
    OptionalCopyBaseFalse<unique_ptr<T, default_delete<T>>, __optional_destruct_base<unique_ptr<T, default_delete<T>>>>
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn destroy_6(this: *mut Self)
    where
        T: OperatorDelete,
    {
        __optional_storage_base::<
            unique_ptr<T, default_delete<T>>,
            __optional_destruct_base<unique_ptr<T, default_delete<T>>>,
        >::destroy_6(
            this as *mut __optional_storage_base<
                unique_ptr<T, default_delete<T>>,
                __optional_destruct_base<unique_ptr<T, default_delete<T>>>,
            >,
        );
    }
}

#[cfg(feature = "v8")]
pub type OptionalCopyBaseInstant = OptionalCopyBaseFalse<UniquePtrInstant, __optional_destruct_base<UniquePtrInstant>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseParsedDate =
    OptionalCopyBaseFalse<UniquePtrParsedDate, __optional_destruct_base<UniquePtrParsedDate>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseParsedDateTime =
    OptionalCopyBaseFalse<UniquePtrParsedDateTime, __optional_destruct_base<UniquePtrParsedDateTime>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseParsedZonedDateTime =
    OptionalCopyBaseFalse<UniquePtrParsedZonedDateTime, __optional_destruct_base<UniquePtrParsedZonedDateTime>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBasePlainDate =
    OptionalCopyBaseFalse<UniquePtrPlainDate, __optional_destruct_base<UniquePtrPlainDate>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBasePlainDateTime =
    OptionalCopyBaseFalse<UniquePtrPlainDateTime, __optional_destruct_base<UniquePtrPlainDateTime>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBasePlainMonthDay =
    OptionalCopyBaseFalse<UniquePtrPlainMonthDay, __optional_destruct_base<UniquePtrPlainMonthDay>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBasePlainTime =
    OptionalCopyBaseFalse<UniquePtrPlainTime, __optional_destruct_base<UniquePtrPlainTime>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBasePlainYearMonth =
    OptionalCopyBaseFalse<UniquePtrPlainYearMonth, __optional_destruct_base<UniquePtrPlainYearMonth>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseProvider =
    OptionalCopyBaseFalse<UniquePtrProvider, __optional_destruct_base<UniquePtrProvider>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseZonedDateTime =
    OptionalCopyBaseFalse<UniquePtrZonedDateTime, __optional_destruct_base<UniquePtrZonedDateTime>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseCopyableAnyVariantCopyableAny =
    OptionalCopyBaseFalse<VariantCopyableAny, __optional_destruct_base<VariantCopyableAny>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseCopyableAnyVariantCopyableAnyListTuple =
    OptionalCopyBaseFalse<VariantCopyableAnyListTuple, __optional_destruct_base<VariantCopyableAnyListTuple>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseElementOfImplCorpusTypeVariantU8 =
    OptionalCopyBaseFalse<VariantI8U8, __optional_destruct_base<VariantI8U8>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseElementOfImplCorpusTypeVariantU16 =
    OptionalCopyBaseFalse<VariantI8U16, __optional_destruct_base<VariantI8U16>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseElementOfImplCorpusTypeTupleVariantTupleListTupleVariant = OptionalCopyBaseFalse<
    VariantTupleVariantTupleVariantTupleListTuple,
    __optional_destruct_base<VariantTupleVariantTupleVariantTupleListTuple>,
>;

#[cfg(feature = "torque_base")]
pub type OptionalCopyBaseTypePtrVector =
    OptionalCopyBaseFalse<VectorTypePtrAllocator, __optional_destruct_base<VectorTypePtrAllocator>>;

impl<T: Copy> OptionalCopyBaseFalse<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>> {
    #[inline]
    pub unsafe fn destroy_7(this: *mut Self) {
        __optional_storage_base::<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>::destroy_7(this as *mut __optional_storage_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>);
    }
}

pub type OptionalCopyBaseF64 = OptionalCopyBaseFalse<VectorF64Allocator, __optional_destruct_base<VectorF64Allocator>>;

pub type OptionalCopyBaseF32 = OptionalCopyBaseFalse<VectorF32Allocator, __optional_destruct_base<VectorF32Allocator>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseRegexpDFAEdge =
    OptionalCopyBaseFalse<VectorRegexpDFAEdgeAllocator, __optional_destruct_base<VectorRegexpDFAEdgeAllocator>>;

pub type OptionalCopyBaseI32Vector =
    OptionalCopyBaseFalse<VectorI32Allocator, __optional_destruct_base<VectorI32Allocator>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseFnPairVector =
    OptionalCopyBaseFalse<VectorFnPairAllocator_4, __optional_destruct_base<VectorFnPairAllocator_4>>;

pub type OptionalCopyBaseStringVector =
    OptionalCopyBaseFalse<VectorStringAllocator, __optional_destruct_base<VectorStringAllocator>>;

pub type OptionalCopyBaseU8Vector = OptionalCopyBaseFalse<VectorWasmType, __optional_destruct_base<VectorWasmType>>;

pub type OptionalCopyBaseU32Vector =
    OptionalCopyBaseFalse<VectorU32Allocator, __optional_destruct_base<VectorU32Allocator>>;

pub type OptionalCopyBaseUsizeVector = OptionalCopyBaseFalse<
    VectorElementOfImplCorpusTypeAllocator,
    __optional_destruct_base<VectorElementOfImplCorpusTypeAllocator>,
>;

pub type OptionalCopyBaseU16Vector =
    OptionalCopyBaseFalse<VectorU16Allocator, __optional_destruct_base<VectorU16Allocator>>;

#[cfg(feature = "torque_base")]
pub type OptionalCopyBaseTypeConstraint =
    OptionalCopyBaseFalse<VectorTypeConstraint, __optional_destruct_base<VectorTypeConstraint>>;

#[cfg(feature = "torque_base")]
pub type OptionalCopyBaseTypeExpression =
    OptionalCopyBaseFalse<VectorTypeExpression, __optional_destruct_base<VectorTypeExpression>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseNativeModule =
    OptionalCopyBaseFalse<weak_ptr<NativeModule>, __optional_destruct_base<weak_ptr<NativeModule>>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseOwnedRelativeTo =
    OptionalCopyBaseFalse<OwnedRelativeTo, __optional_destruct_base<OwnedRelativeTo>>;

#[cfg(feature = "cctest")]
pub type OptionalCopyBaseBackupIncumbentScope =
    OptionalCopyBaseFalse<BackupIncumbentScope, __optional_destruct_base<BackupIncumbentScope>>;

#[cfg(feature = "shell")]
pub type OptionalCopyBaseContextScope = OptionalCopyBaseFalse<ContextScope, __optional_destruct_base<ContextScope>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseIsolateWrapper =
    OptionalCopyBaseFalse<IsolateWrapper, __optional_destruct_base<IsolateWrapper>>;

#[cfg(feature = "testing")]
pub type OptionalCopyBaseLocker = OptionalCopyBaseFalse<Locker, __optional_destruct_base<Locker>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseMicrotasksScope =
    OptionalCopyBaseFalse<MicrotasksScope, __optional_destruct_base<MicrotasksScope>>;

#[cfg(feature = "shell")]
pub type OptionalCopyBaseSharedValueConveyor =
    OptionalCopyBaseFalse<SharedValueConveyor, __optional_destruct_base<SharedValueConveyor>>;

#[cfg(feature = "shell")]
pub type OptionalCopyBaseUtf8Value = OptionalCopyBaseFalse<Utf8Value, __optional_destruct_base<Utf8Value>>;

#[cfg(feature = "cctest")]
pub type OptionalCopyBaseTryCatch = OptionalCopyBaseFalse<TryCatch, __optional_destruct_base<TryCatch>>;

pub type OptionalCopyBaseMutexGuard =
    OptionalCopyBaseFalse<LockGuard<Mutex>, __optional_destruct_base<LockGuard<Mutex>>>;

pub type OptionalCopyBaseRecursiveMutexGuard =
    OptionalCopyBaseFalse<LockGuard<RecursiveMutex>, __optional_destruct_base<LockGuard<RecursiveMutex>>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseValueNode =
    OptionalCopyBaseFalse<SmallVector<*mut ValueNode, 8>, OptionalDestructBaseValueNode>;

pub type OptionalCopyBaseI8UniqueArray =
    OptionalCopyBaseFalse<UniqueArray<i8>, __optional_destruct_base<UniqueArray<i8>>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseSideEffectCheckScope =
    OptionalCopyBaseFalse<SideEffectCheckScope, __optional_destruct_base<SideEffectCheckScope>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseSweepingOnMutatorThreadForGlobalHandlesScope = OptionalCopyBaseFalse<
    SweepingOnMutatorThreadForGlobalHandlesScope,
    __optional_destruct_base<SweepingOnMutatorThreadForGlobalHandlesScope>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseWeakProcessingForGlobalHandlesScope = OptionalCopyBaseFalse<
    WeakProcessingForGlobalHandlesScope,
    __optional_destruct_base<WeakProcessingForGlobalHandlesScope>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseAllocationCounter =
    OptionalCopyBaseFalse<AllocationCounter, __optional_destruct_base<AllocationCounter>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseAllowReindexScope =
    OptionalCopyBaseFalse<AllowReindexScope, __optional_destruct_base<AllowReindexScope>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseBitVector = OptionalCopyBaseFalse<BitVector, OptionalDestructBaseTrue<BitVector>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseHeritageParsingScope =
    OptionalCopyBaseFalse<HeritageParsingScope, __optional_destruct_base<HeritageParsingScope>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseCompactionSpace =
    OptionalCopyBaseFalse<CompactionSpace, __optional_destruct_base<CompactionSpace>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseCppGCManagedPtr =
    OptionalCopyBaseFalse<CppGCManagedPtr<NativeModule>, __optional_destruct_base<CppGCManagedPtr<NativeModule>>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseCpuFeatureScope =
    OptionalCopyBaseFalse<CpuFeatureScope, __optional_destruct_base<CpuFeatureScope>>;

#[cfg(feature = "testing")]
pub type OptionalCopyBaseJSFunction =
    OptionalCopyBaseFalse<DirectHandleVector<JSFunction>, __optional_destruct_base<DirectHandleVector<JSFunction>>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseDisableTemporaryObjectTracking =
    OptionalCopyBaseFalse<DisableTemporaryObjectTracking, __optional_destruct_base<DisableTemporaryObjectTracking>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseDisallowJavascriptExecution =
    OptionalCopyBaseFalse<DisallowJavascriptExecution, __optional_destruct_base<DisallowJavascriptExecution>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseDisallowSideEffectsInInterruptHandler = OptionalCopyBaseFalse<
    DisallowSideEffectsInInterruptHandler,
    __optional_destruct_base<DisallowSideEffectsInInterruptHandler>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseEmbedderStackStateScope =
    OptionalCopyBaseFalse<EmbedderStackStateScope, __optional_destruct_base<EmbedderStackStateScope>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseU16FastJsonStringifier =
    OptionalCopyBaseFalse<FastJsonStringifier<u16>, __optional_destruct_base<FastJsonStringifier<u16>>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseGlobalSafepointScope =
    OptionalCopyBaseFalse<GlobalSafepointScope, __optional_destruct_base<GlobalSafepointScope>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseHandleScope = OptionalCopyBaseFalse<HandleScope, __optional_destruct_base<HandleScope>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseIgnoreLocalGCRequests =
    OptionalCopyBaseFalse<IgnoreLocalGCRequests, __optional_destruct_base<IgnoreLocalGCRequests>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseWriteBarrierPromise =
    OptionalCopyBaseFalse<WriteBarrierPromise, OptionalDestructBaseTrue<WriteBarrierPromise>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseExceptionScope =
    OptionalCopyBaseFalse<ExceptionScope, __optional_destruct_base<ExceptionScope>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseIsolateSafepointScope =
    OptionalCopyBaseFalse<IsolateSafepointScope, __optional_destruct_base<IsolateSafepointScope>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseLinearAreaOriginalData =
    OptionalCopyBaseFalse<LinearAreaOriginalData, __optional_destruct_base<LinearAreaOriginalData>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseMainAllocator = OptionalCopyBaseFalse<MainAllocator, __optional_destruct_base<MainAllocator>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseMarkingWorklistsLocal =
    OptionalCopyBaseFalse<MarkingWorklistsLocal, __optional_destruct_base<MarkingWorklistsLocal>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseMemoryChunkAllocationResult =
    OptionalCopyBaseFalse<MemoryChunkAllocationResult, __optional_destruct_base<MemoryChunkAllocationResult>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBasePooledVirtualMemory =
    OptionalCopyBaseFalse<PooledVirtualMemory, __optional_destruct_base<PooledVirtualMemory>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseOFStream = OptionalCopyBaseFalse<OFStream, __optional_destruct_base<OFStream>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseOptionalTimedHistogramScope =
    OptionalCopyBaseFalse<OptionalTimedHistogramScope, __optional_destruct_base<OptionalTimedHistogramScope>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseParkedMutexGuard =
    OptionalCopyBaseFalse<ParkedMutexGuard, __optional_destruct_base<ParkedMutexGuard>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseBlockState =
    OptionalCopyBaseFalse<ParserBaseBlockState<Parser>, __optional_destruct_base<ParserBaseBlockState<Parser>>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseBlockState_2 =
    OptionalCopyBaseFalse<ParserBaseBlockState<PreParser>, __optional_destruct_base<ParserBaseBlockState<PreParser>>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBasePersistentHandlesScope =
    OptionalCopyBaseFalse<PersistentHandlesScope, __optional_destruct_base<PersistentHandlesScope>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBasePooledPage = OptionalCopyBaseFalse<PooledPage, __optional_destruct_base<PooledPage>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseProfilingMigrationObserver =
    OptionalCopyBaseFalse<ProfilingMigrationObserver, __optional_destruct_base<ProfilingMigrationObserver>>;

pub type OptionalCopyBaseRwxMemoryWriteScope =
    OptionalCopyBaseFalse<RwxMemoryWriteScope, __optional_destruct_base<RwxMemoryWriteScope>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseSafepointScope =
    OptionalCopyBaseFalse<SafepointScope, __optional_destruct_base<SafepointScope>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseSetCurrentIsolateScope =
    OptionalCopyBaseFalse<SetCurrentIsolateScope, __optional_destruct_base<SetCurrentIsolateScope>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseSharedObjectConditionalSafePublishGuard = OptionalCopyBaseFalse<
    SharedObjectConditionalSafePublishGuard,
    __optional_destruct_base<SharedObjectConditionalSafePublishGuard>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseStdoutStream = OptionalCopyBaseFalse<StdoutStream, __optional_destruct_base<StdoutStream>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseFlatContent = OptionalCopyBaseFalse<FlatContent, __optional_destruct_base<FlatContent>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseSuppressDebug = OptionalCopyBaseFalse<SuppressDebug, __optional_destruct_base<SuppressDebug>>;

pub type OptionalCopyBaseJitPageReference =
    OptionalCopyBaseFalse<JitPageReference, __optional_destruct_base<JitPageReference>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseTimedHistogramScope =
    OptionalCopyBaseFalse<TimedHistogramScope, __optional_destruct_base<TimedHistogramScope>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseUnparkedScope = OptionalCopyBaseFalse<UnparkedScope, __optional_destruct_base<UnparkedScope>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseVMStateGC =
    OptionalCopyBaseFalse<VMState<{ StateTag::GC as u16 }>, __optional_destruct_base<VMState<{ StateTag::GC as u16 }>>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseVMStateLOGGING = OptionalCopyBaseFalse<
    VMState<{ StateTag::LOGGING as u16 }>,
    __optional_destruct_base<VMState<{ StateTag::LOGGING as u16 }>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseVirtualMemory = OptionalCopyBaseFalse<VirtualMemory, __optional_destruct_base<VirtualMemory>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseZone = OptionalCopyBaseFalse<Zone, __optional_destruct_base<Zone>>;

#[cfg(feature = "v8")]
impl OptionalCopyBaseZone {
    #[inline]
    pub unsafe fn construct_with_in_place_t_accounting_allocator<const N: usize>(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut AccountingAllocator,
        p3: *const [i8; N],
    ) {
        OptionalStorageBaseZone::construct_with_in_place_t_accounting_allocator::<N>(
            this as *mut OptionalStorageBaseZone,
            p1,
            p2,
            p3,
        );
    }
}

#[cfg(feature = "v8")]
pub type OptionalCopyBaseBoolZoneList = OptionalCopyBaseFalse<ZoneList<bool>, OptionalDestructBaseTrue<ZoneList<bool>>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseU8VectorZoneList =
    OptionalCopyBaseFalse<ZoneList<Vector<u8>>, OptionalDestructBaseU8VectorZoneList>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseU16VectorZoneList = OptionalCopyBaseFalse<ZoneList<Vector<u16>>, OptionalDestructBaseU16>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseI32ZoneMap = OptionalCopyBaseFalse<ZoneMapLess<i32, i32>, OptionalDestructBaseI32ZoneMap>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseVariable =
    OptionalCopyBaseFalse<ZoneVectorVariable, __optional_destruct_base<ZoneVectorVariable>>;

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
pub type OptionalCopyBaseBoolZoneVectorZoneVector =
    OptionalCopyBaseFalse<ZoneVector<ZoneVector<bool>>, OptionalDestructBaseBoolZoneVectorZoneVector>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseBytecodeOffsetIterator =
    OptionalCopyBaseFalse<BytecodeOffsetIterator, __optional_destruct_base<BytecodeOffsetIterator>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseTFDataAndPipeline =
    OptionalCopyBaseFalse<TFDataAndPipeline, __optional_destruct_base<TFDataAndPipeline>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseElementAccessInfo =
    OptionalCopyBaseFalse<ElementAccessInfo, __optional_destruct_base<ElementAccessInfo>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseNodeOriginTable =
    OptionalCopyBaseFalse<NodeOriginTable, __optional_destruct_base<NodeOriginTable>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBasePipelineState = OptionalCopyBaseFalse<PipelineState, __optional_destruct_base<PipelineState>>;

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
pub type OptionalCopyBaseMemoryAnalyzer =
    OptionalCopyBaseFalse<MemoryAnalyzer, __optional_destruct_base<MemoryAnalyzer>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBasePipelineData = OptionalCopyBaseFalse<PipelineData, __optional_destruct_base<PipelineData>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseUseMap = OptionalCopyBaseFalse<UseMap, __optional_destruct_base<UseMap>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseCodegenComponent =
    OptionalCopyBaseFalse<CodegenComponent, __optional_destruct_base<CodegenComponent>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseGraphComponent =
    OptionalCopyBaseFalse<GraphComponent, __optional_destruct_base<GraphComponent>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseInstructionComponent =
    OptionalCopyBaseFalse<InstructionComponent, __optional_destruct_base<InstructionComponent>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseRegisterComponent =
    OptionalCopyBaseFalse<RegisterComponent, __optional_destruct_base<RegisterComponent>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseContextScope_2 =
    OptionalCopyBaseFalse<BytecodeGeneratorContextScope, __optional_destruct_base<BytecodeGeneratorContextScope>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseCurrentScope =
    OptionalCopyBaseFalse<BytecodeGeneratorCurrentScope, __optional_destruct_base<BytecodeGeneratorCurrentScope>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseHoleCheckElisionScope =
    OptionalCopyBaseFalse<HoleCheckElisionScope, __optional_destruct_base<HoleCheckElisionScope>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseBasicBlockRef = OptionalCopyBaseFalse<BasicBlockRef, OptionalDestructBaseTrue<BasicBlockRef>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseMaglevGraphLabellerScope =
    OptionalCopyBaseFalse<MaglevGraphLabellerScope, __optional_destruct_base<MaglevGraphLabellerScope>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseLoopInfo =
    OptionalCopyBaseFalse<MaglevLoopPeelerLoopInfo, __optional_destruct_base<MaglevLoopPeelerLoopInfo>>;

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
    OptionalDestructBaseSubgraphBaseLabel,
>;

#[cfg(feature = "torque_base")]
pub type OptionalCopyBaseAnnotationParameter =
    OptionalCopyBaseFalse<AnnotationParameter, __optional_destruct_base<AnnotationParameter>>;

#[cfg(feature = "torque_base")]
pub type OptionalCopyBaseLocalLabel =
    OptionalCopyBaseFalse<Binding<LocalLabel>, __optional_destruct_base<Binding<LocalLabel>>>;

#[cfg(feature = "torque_base")]
pub type OptionalCopyBaseBitField = OptionalCopyBaseFalse<BitField, __optional_destruct_base<BitField>>;

#[cfg(feature = "torque_base")]
pub type OptionalCopyBaseCfgAssembler = OptionalCopyBaseFalse<CfgAssembler, __optional_destruct_base<CfgAssembler>>;

#[cfg(feature = "torque_base")]
pub type OptionalCopyBaseImplicitParameters =
    OptionalCopyBaseFalse<ImplicitParameters, __optional_destruct_base<ImplicitParameters>>;

#[cfg(feature = "torque_base")]
pub type OptionalCopyBaseLocationReference =
    OptionalCopyBaseFalse<LocationReference, __optional_destruct_base<LocationReference>>;

#[cfg(feature = "torque_base")]
pub type OptionalCopyBaseNameAndType = OptionalCopyBaseFalse<NameAndType, __optional_destruct_base<NameAndType>>;

#[cfg(feature = "torque_base")]
pub type OptionalCopyBaseParseResult = OptionalCopyBaseFalse<ParseResult, __optional_destruct_base<ParseResult>>;

#[cfg(feature = "torque_base")]
pub type OptionalCopyBaseSourceFileMap = OptionalCopyBaseFalse<SourceFileMap, __optional_destruct_base<SourceFileMap>>;

#[cfg(feature = "torque_base")]
pub type OptionalCopyBaseGenericType =
    OptionalCopyBaseFalse<SpecializationKey<GenericType>, __optional_destruct_base<SpecializationKey<GenericType>>>;

#[cfg(feature = "torque_base")]
pub type OptionalCopyBaseTypePtrStack =
    OptionalCopyBaseFalse<Stack<*const types::Type>, __optional_destruct_base<Stack<*const types::Type>>>;

#[cfg(feature = "torque_base")]
pub type OptionalCopyBaseStringStack = OptionalCopyBaseFalse<Stack<basic_string<i8>>, OptionalDestructBaseStringStack>;

#[cfg(feature = "torque_base")]
pub type OptionalCopyBaseDefinitionLocation =
    OptionalCopyBaseFalse<Stack<DefinitionLocation>, __optional_destruct_base<Stack<DefinitionLocation>>>;

#[cfg(feature = "torque_base")]
pub type OptionalCopyBaseTorqueMessage = OptionalCopyBaseFalse<TorqueMessage, __optional_destruct_base<TorqueMessage>>;

#[cfg(feature = "torque_base")]
pub type OptionalCopyBaseVisitResult = OptionalCopyBaseFalse<VisitResult, __optional_destruct_base<VisitResult>>;

#[cfg(feature = "torque_base")]
pub type OptionalCopyBaseIncludeGuardScope =
    OptionalCopyBaseFalse<IncludeGuardScope, __optional_destruct_base<IncludeGuardScope>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseCompileLazyTimingScope =
    OptionalCopyBaseFalse<CompileLazyTimingScope, __optional_destruct_base<CompileLazyTimingScope>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseTraceFunctionExit =
    OptionalCopyBaseFalse<TraceFunctionExit, __optional_destruct_base<TraceFunctionExit>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyBaseCodeSpaceWriteScope =
    OptionalCopyBaseFalse<CodeSpaceWriteScope, __optional_destruct_base<CodeSpaceWriteScope>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseCompilationEnv =
    OptionalCopyBaseFalse<CompilationEnv, __optional_destruct_base<CompilationEnv>>;

#[cfg(feature = "testing")]
pub type OptionalCopyBaseWasmCompilationResult =
    OptionalCopyBaseFalse<WasmCompilationResult, __optional_destruct_base<WasmCompilationResult>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseGeneratorRecursionScope =
    OptionalCopyBaseFalse<GeneratorRecursionScope, __optional_destruct_base<GeneratorRecursionScope>>;

#[cfg(feature = "testing")]
pub type OptionalCopyBaseExecutionResult =
    OptionalCopyBaseFalse<ExecutionResult, __optional_destruct_base<ExecutionResult>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseString16 = OptionalCopyBaseFalse<String16, __optional_destruct_base<String16>>;

#[cfg(feature = "v8")]
pub type OptionalCopyBaseBinary = OptionalCopyBaseFalse<Binary, __optional_destruct_base<Binary>>;

impl rt::Destroy for OptionalCopyBaseStringBasicString {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyBaseStringBasicString) { OptionalCopyBaseStringBasicString::destroy(this) }
}

impl<_Tp: Copy, T: Copy> New_4 for OptionalCopyBaseFalse<_Tp, T>
where
    T: New_2,
{
    #[inline(always)]
    unsafe fn new() -> Self { OptionalCopyBaseFalse::<_Tp, T>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalMoveBaseTrue<_Tp, T> {
    pub base: T,
    pub _of: std::marker::PhantomData<_Tp>,
}

#[cfg(feature = "v8")]
pub type OptionalMoveBaseMakeType = OptionalMoveBaseTrue<MakeType, __optional_copy_base<MakeType>>;

impl<_Tp: Copy> OptionalMoveBaseTrue<_Tp, __optional_copy_base<_Tp>> {
    #[inline]
    pub unsafe fn with_in_place_t_and_<T: Copy>(p1: in_place_t, p2: _Tp) -> Self {
        Self { base: __optional_copy_base::<_Tp>::with_in_place_t_and_::<T>(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        __optional_copy_base::<_Tp>::assign_move(
            this as *mut __optional_copy_base<_Tp>,
            p1 as *mut __optional_copy_base<_Tp>,
        );
        this
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        __optional_copy_base::<_Tp>::construct(this as *mut __optional_copy_base<_Tp>);
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self {
        __optional_copy_base::<_Tp>::assign(
            this as *mut __optional_copy_base<_Tp>,
            p1 as *const __optional_copy_base<_Tp>,
        );
        this
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__2(p1: in_place_t, p2: *const _Tp) -> Self {
        Self { base: __optional_copy_base::<_Tp>::with_in_place_t_and__2(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__3(p1: in_place_t, p2: *mut _Tp) -> Self {
        Self { base: __optional_copy_base::<_Tp>::with_in_place_t_and__3(p1, p2), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn with_in_place_t_and__4<T: Copy>(p1: in_place_t, p2: T) -> Self
    where
        _Tp: maybe_handles::New<T>,
    {
        Self { base: __optional_copy_base::<_Tp>::with_in_place_t_and__4::<T>(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__6<T: Copy, U: Copy>(p1: in_place_t, p2: T) -> Self
    where
        _Tp: v8_local_handle::New<T, U>,
    {
        Self {
            base: __optional_copy_base::<_Tp>::with_in_place_t_and__6::<T, U>(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub trait New_3<T, U>: Sized {
    unsafe fn new(p1: in_place_t, p2: T) -> Self;
}

pub type OptionalMoveBaseUCollationResult = OptionalMoveBaseTrue<i32, __optional_copy_base<i32>>;

impl OptionalMoveBaseUCollationResult {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: __optional_copy_base::<i32>::new_2(), _of: std::marker::PhantomData } }
}

pub type OptionalMoveBaseDuration = OptionalMoveBaseTrue<Duration, __optional_copy_base<Duration>>;

impl<_Tp: Copy, T: Copy> OptionalMoveBaseTrue<_Tp, T> {
    #[inline]
    pub unsafe fn new() -> Self
    where
        T: New_4,
    {
        Self { base: <T as New_4>::new(), _of: std::marker::PhantomData }
    }
}

pub trait New: Sized {
    unsafe fn new() -> Self;
}

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseIRObjectSpan = OptionalMoveBaseTrue<Span<IRObject>, __optional_copy_base<Span<IRObject>>>;

pub type OptionalMoveBaseBool = OptionalMoveBaseTrue<bool, __optional_copy_base<bool>>;

pub type OptionalMoveBaseI8 = OptionalMoveBaseTrue<i8, __optional_copy_base<i8>>;

impl OptionalMoveBaseI8 {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: __optional_copy_base::<i8>::new_2(), _of: std::marker::PhantomData } }
}

#[cfg(feature = "v8")]
pub type OptionalMoveBaseCompilationDependency =
    OptionalMoveBaseTrue<*const CompilationDependency, __optional_copy_base<*const CompilationDependency>>;

impl<T: Copy> OptionalMoveBaseTrue<*const T, __optional_copy_base<*const T>> {
    #[inline]
    pub unsafe fn new_3() -> Self {
        Self { base: __optional_copy_base::<*const T>::new_3(), _of: std::marker::PhantomData }
    }
}

#[cfg(feature = "v8")]
pub type OptionalMoveBaseFieldInfo =
    OptionalMoveBaseTrue<*const LoadEliminationFieldInfo, __optional_copy_base<*const LoadEliminationFieldInfo>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseOperator = OptionalMoveBaseTrue<*const Operator, __optional_copy_base<*const Operator>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseSimd128ReplaceLaneOp =
    OptionalMoveBaseTrue<*const Simd128ReplaceLaneOp, __optional_copy_base<*const Simd128ReplaceLaneOp>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseSimd128ShuffleOp =
    OptionalMoveBaseTrue<*const Simd128ShuffleOp, __optional_copy_base<*const Simd128ShuffleOp>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseAggregateType =
    OptionalMoveBaseTrue<*const AggregateType, __optional_copy_base<*const AggregateType>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseCallable = OptionalMoveBaseTrue<*const Callable, __optional_copy_base<*const Callable>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseClassType = OptionalMoveBaseTrue<*const ClassType, __optional_copy_base<*const ClassType>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseSpecializationDeclaration =
    OptionalMoveBaseTrue<*const SpecializationDeclaration, __optional_copy_base<*const SpecializationDeclaration>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseStructType = OptionalMoveBaseTrue<*const StructType, __optional_copy_base<*const StructType>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseTypePtr = OptionalMoveBaseTrue<*const types::Type, __optional_copy_base<*const types::Type>>;

pub type OptionalMoveBaseVoid = OptionalMoveBaseTrue<*const rt::c_void, __optional_copy_base<*const rt::c_void>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseEmbedderStackState =
    OptionalMoveBaseTrue<EmbedderStackState, __optional_copy_base<EmbedderStackState>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseStackStartMarker =
    OptionalMoveBaseTrue<StackStartMarker, __optional_copy_base<StackStartMarker>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseBasePage = OptionalMoveBaseTrue<*mut BasePage, __optional_copy_base<*mut BasePage>>;

impl<T: Copy> OptionalMoveBaseTrue<*mut T, __optional_copy_base<*mut T>> {
    #[inline]
    pub unsafe fn new_4() -> Self {
        Self { base: __optional_copy_base::<*mut T>::new_4(), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__ptr_move<U: Copy>(p1: in_place_t, p2: *mut U) -> Self {
        Self {
            base: __optional_copy_base::<*mut T>::with_in_place_t_and__ptr_move::<U>(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
pub type OptionalMoveBaseCollectionType = OptionalMoveBaseTrue<CollectionType, __optional_copy_base<CollectionType>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseMemoryRegion =
    OptionalMoveBaseTrue<page_memory::MemoryRegion, __optional_copy_base<page_memory::MemoryRegion>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseGCCycle = OptionalMoveBaseTrue<GCCycle, __optional_copy_base<GCCycle>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseMainThreadIncrementalMark =
    OptionalMoveBaseTrue<MainThreadIncrementalMark, __optional_copy_base<MainThreadIncrementalMark>>;

pub type OptionalMoveBaseF64 = OptionalMoveBaseTrue<f64, __optional_copy_base<f64>>;

pub type OptionalMoveBaseF32 = OptionalMoveBaseTrue<f32, __optional_copy_base<f32>>;

pub type OptionalMoveBaseElementOfImplCorpusType = OptionalMoveBaseTrue<usize, __optional_copy_base<usize>>;

impl OptionalMoveBaseElementOfImplCorpusType {
    #[inline]
    pub unsafe fn new_2() -> Self {
        Self { base: __optional_copy_base::<usize>::new_2(), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__5(p1: in_place_t, p2: i32) -> Self {
        Self { base: __optional_copy_base::<usize>::with_in_place_t_and__5(p1, p2), _of: std::marker::PhantomData }
    }
}

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseRegexpDFAEdge = OptionalMoveBaseTrue<RegexpDFAEdge, __optional_copy_base<RegexpDFAEdge>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseThreadStackInfo = OptionalMoveBaseTrue<ThreadStackInfo, __optional_copy_base<ThreadStackInfo>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseActiveSystemPages =
    OptionalMoveBaseTrue<ActiveSystemPages, __optional_copy_base<ActiveSystemPages>>;

pub type OptionalMoveBaseIsize = OptionalMoveBaseTrue<isize, __optional_copy_base<isize>>;

pub type OptionalMoveBaseKnownKey = OptionalMoveBaseTrue<KnownKey, __optional_copy_base<KnownKey>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseI32PairAllocator = OptionalMoveBaseTrue<
    allocator<PairI32ConstGapMoveTargets>,
    __optional_copy_base<allocator<PairI32ConstGapMoveTargets>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseI32PairAllocator_2 =
    OptionalMoveBaseTrue<AllocatorI32PairGapMoveTargets, __optional_copy_base<AllocatorI32PairGapMoveTargets>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseI32PairAllocator_3 = OptionalMoveBaseTrue<
    allocator<PairI32ConstGapMoveTargets_2>,
    __optional_copy_base<allocator<PairI32ConstGapMoveTargets_2>>,
>;

pub type OptionalMoveBaseI32Array = OptionalMoveBaseTrue<array<i32, 4>, OptionalCopyBaseI32Array>;

pub type OptionalMoveBaseU8Array = OptionalMoveBaseTrue<array<u8, 16>, OptionalCopyBaseU8Array>;

pub type OptionalMoveBaseUnitValueOptional = OptionalMoveBaseTrue<optional<u32>, __optional_copy_base<optional<u32>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseUnitOptional = OptionalMoveBaseTrue<optional<Unit>, __optional_copy_base<optional<Unit>>>;

pub type OptionalMoveBaseUsizeOptional = OptionalMoveBaseTrue<optional<usize>, __optional_copy_base<optional<usize>>>;

pub type OptionalMoveBaseI32Pair = OptionalMoveBaseTrue<pair<i32, i32>, OptionalCopyBaseI32Pair>;

pub type OptionalMoveBaseU32Pair = OptionalMoveBaseTrue<pair<u32, u32>, OptionalCopyBaseU32Pair>;

pub type OptionalMoveBaseUsizePair = OptionalMoveBaseTrue<pair<usize, usize>, OptionalCopyBaseUsizePair>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseMaybeObjectHandle =
    OptionalMoveBaseTrue<pair<MaybeObjectHandle, MaybeObjectHandle>, OptionalCopyBaseMaybeObjectHandle>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseSegmentedTableSegmentFreelistHead = OptionalMoveBaseTrue<
    PairSegmentedTableSegmentFreelistHead,
    __optional_copy_base<PairSegmentedTableSegmentFreelistHead>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseSegmentedTableSegmentCompactionResult = OptionalMoveBaseTrue<
    PairSegmentedTableSegmentCompactionResult,
    __optional_copy_base<PairSegmentedTableSegmentCompactionResult>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseSegmentedTableSegmentFreelistHead_2 = OptionalMoveBaseTrue<
    PairSegmentedTableSegmentFreelistHead_2,
    __optional_copy_base<PairSegmentedTableSegmentFreelistHead_2>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseSegmentedTableSegmentFreelistHead_3 = OptionalMoveBaseTrue<
    PairSegmentedTableSegmentFreelistHead_3,
    __optional_copy_base<PairSegmentedTableSegmentFreelistHead_3>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseSegmentedTableSegmentFreelistHead_4 = OptionalMoveBaseTrue<
    PairSegmentedTableSegmentFreelistHead_4,
    __optional_copy_base<PairSegmentedTableSegmentFreelistHead_4>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseSegmentedTableSegmentFreelistHead_5 = OptionalMoveBaseTrue<
    PairSegmentedTableSegmentFreelistHead_5,
    __optional_copy_base<PairSegmentedTableSegmentFreelistHead_5>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseContextRef = OptionalMoveBaseTrue<pair<ContextRef, usize>, OptionalCopyBaseContextRef>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseNodePtrPairU32 = OptionalMoveBaseTrue<pair<*mut Node, u32>, OptionalCopyBaseNodeU32>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseNodePtrPairUsize = OptionalMoveBaseTrue<pair<*mut Node, usize>, OptionalCopyBaseNodeUsize>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseUseInterval =
    OptionalMoveBaseTrue<pair<UseInterval, UseInterval>, OptionalCopyBaseUseInterval>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseModuleTypeIndexPair =
    OptionalMoveBaseTrue<pair<ModuleTypeIndex, u32>, OptionalCopyBaseModuleTypeIndex>;

pub type OptionalMoveBaseStringView =
    OptionalMoveBaseTrue<basic_string_view<i8, CharTraitsI8>, OptionalCopyBaseStringView>;

impl OptionalMoveBaseStringView {
    #[inline]
    pub unsafe fn with_in_place_t_and__i8<const N: usize>(p1: in_place_t, p2: *const [i8; N]) -> Self {
        Self { base: OptionalCopyBaseStringView::with_in_place_t_and__i8::<N>(p1, p2), _of: std::marker::PhantomData }
    }
}

pub type OptionalMoveBaseTuple = OptionalMoveBaseTrue<tuple_5, __optional_copy_base<tuple_5>>;

pub type OptionalMoveBaseBoolTuple = OptionalMoveBaseTrue<tuple<bool>, __optional_copy_base<tuple<bool>>>;

pub type OptionalMoveBaseI8Tuple = OptionalMoveBaseTrue<tuple<i8>, __optional_copy_base<tuple<i8>>>;

pub type OptionalMoveBaseF64Tuple = OptionalMoveBaseTrue<tuple<f64>, __optional_copy_base<tuple<f64>>>;

pub type OptionalMoveBaseElementOfImplCorpusTypeTupleU8ElementOfImplCorpusType = OptionalMoveBaseTrue<
    TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2,
    __optional_copy_base<TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2>,
>;

pub type OptionalMoveBaseElementOfImplCorpusTypeTupleU8U8 =
    OptionalMoveBaseTrue<TupleElementOfImplCorpusTypeU8U8, __optional_copy_base<TupleElementOfImplCorpusTypeU8U8>>;

pub type OptionalMoveBaseElementOfImplCorpusTypeTupleElementOfImplCorpusType = OptionalMoveBaseTrue<
    TupleElementOfImplCorpusTypeElementOfImplCorpusType_3,
    __optional_copy_base<TupleElementOfImplCorpusTypeElementOfImplCorpusType_3>,
>;

pub type OptionalMoveBaseElementOfImplCorpusTypeTupleU8 =
    OptionalMoveBaseTrue<tuple_2<ElementOfImplCorpusType, u8>, OptionalCopyBaseElementOfImplCorpusTypeTupleTrue>;

pub type OptionalMoveBaseElementOfImplCorpusTypeTuple =
    OptionalMoveBaseTrue<tuple<usize>, __optional_copy_base<tuple<usize>>>;

pub type OptionalMoveBaseI32TupleI32 = OptionalMoveBaseTrue<TupleI32I32Tuple, __optional_copy_base<TupleI32I32Tuple>>;

pub type OptionalMoveBaseI32Tuple = OptionalMoveBaseTrue<tuple<i32>, __optional_copy_base<tuple<i32>>>;

pub type OptionalMoveBaseI32ArrayTuple = OptionalMoveBaseTrue<TupleI32Array, __optional_copy_base<TupleI32Array>>;

pub type OptionalMoveBaseElementOfImplCorpusTypeTupleTuple =
    OptionalMoveBaseTrue<tuple<tuple<usize>>, OptionalCopyBaseElementOfImplCorpusTypeTupleTuple>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleVariantTupleTuple = OptionalMoveBaseTrue<
    TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
    __optional_copy_base<TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseI8VariantTuple = OptionalMoveBaseTrue<
    tuple<VariantElementOfImplCorpusTypeI8>,
    __optional_copy_base<tuple<VariantElementOfImplCorpusTypeI8>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseElementOfImplCorpusTypeVariantTuple = OptionalMoveBaseTrue<
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant,
    __optional_copy_base<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTuple = OptionalMoveBaseTrue<
    tuple<VariantElementOfImplCorpusTypeVariantTuple>,
    __optional_copy_base<tuple<VariantElementOfImplCorpusTypeVariantTuple>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleVariantTuple = OptionalMoveBaseTrue<
    tuple_2<VariantElementOfImplCorpusTypeTupleTuple, bool>,
    OptionalCopyBaseElementOfImplCorpusTypeTupleVariantTupleVariantTuple,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseFlagVariantTuple =
    OptionalMoveBaseTrue<tuple<VariantFlag>, __optional_copy_base<tuple<VariantFlag>>>;

pub type OptionalMoveBaseU8Tuple = OptionalMoveBaseTrue<tuple_2<u8, ElementOfImplCorpusType>, OptionalCopyBaseU8Tuple>;

pub type OptionalMoveBaseU32Tuple = OptionalMoveBaseTrue<tuple<u32>, __optional_copy_base<tuple<u32>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseMapVTuple = OptionalMoveBaseTrue<tuple<V<Map>>, OptionalCopyBaseMap>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseObjectVTuple =
    OptionalMoveBaseTrue<TupleWord32VObject, __optional_copy_base<TupleWord32VObject>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseWord32VTuple = OptionalMoveBaseTrue<TupleWord32, __optional_copy_base<TupleWord32>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseWord64 = OptionalMoveBaseTrue<TupleWord64, __optional_copy_base<TupleWord64>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseI8Variant =
    OptionalMoveBaseTrue<VariantElementOfImplCorpusTypeI8, __optional_copy_base<VariantElementOfImplCorpusTypeI8>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType = OptionalMoveBaseTrue<
    VariantElementOfImplCorpusTypeElementOfImplCorpusType,
    __optional_copy_base<VariantElementOfImplCorpusTypeElementOfImplCorpusType>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseElementOfImplCorpusTypeVariantI32 =
    OptionalMoveBaseTrue<VariantI32, __optional_copy_base<VariantI32>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseElementOfImplCorpusTypeVariantU32 =
    OptionalMoveBaseTrue<VariantU32ElementOfImplCorpusType, __optional_copy_base<VariantU32ElementOfImplCorpusType>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseElementOfImplCorpusTypeTupleVariant = OptionalMoveBaseTrue<
    VariantElementOfImplCorpusTypeVariantTuple,
    __optional_copy_base<VariantElementOfImplCorpusTypeVariantTuple>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleVariant = OptionalMoveBaseTrue<
    VariantElementOfImplCorpusTypeTupleTuple,
    __optional_copy_base<VariantElementOfImplCorpusTypeTupleTuple>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseFlagVariant = OptionalMoveBaseTrue<VariantFlag, __optional_copy_base<VariantFlag>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseAnyCalendarKind = OptionalMoveBaseTrue<AnyCalendarKind, __optional_copy_base<AnyCalendarKind>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseArithmeticOverflow =
    OptionalMoveBaseTrue<ArithmeticOverflow, __optional_copy_base<ArithmeticOverflow>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseDisambiguation = OptionalMoveBaseTrue<Disambiguation, __optional_copy_base<Disambiguation>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseDisplayCalendar = OptionalMoveBaseTrue<DisplayCalendar, __optional_copy_base<DisplayCalendar>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseDisplayOffset = OptionalMoveBaseTrue<DisplayOffset, __optional_copy_base<DisplayOffset>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseDisplayTimeZone = OptionalMoveBaseTrue<DisplayTimeZone, __optional_copy_base<DisplayTimeZone>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseOffsetDisambiguation =
    OptionalMoveBaseTrue<OffsetDisambiguation, __optional_copy_base<OffsetDisambiguation>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBasePartialDate = OptionalMoveBaseTrue<PartialDate, __optional_copy_base<PartialDate>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseRoundingMode = OptionalMoveBaseTrue<RoundingMode, __optional_copy_base<RoundingMode>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseTemporalError = OptionalMoveBaseTrue<TemporalError, __optional_copy_base<TemporalError>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseTimeZone = OptionalMoveBaseTrue<TimeZone, __optional_copy_base<TimeZone>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseTransitionDirection =
    OptionalMoveBaseTrue<TransitionDirection, __optional_copy_base<TransitionDirection>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseUnit = OptionalMoveBaseTrue<Unit, __optional_copy_base<Unit>>;

pub type OptionalMoveBaseUnitValue = OptionalMoveBaseTrue<u32, __optional_copy_base<u32>>;

impl OptionalMoveBaseUnitValue {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: __optional_copy_base::<u32>::new_2(), _of: std::marker::PhantomData } }
}

pub type OptionalMoveBaseU8 = OptionalMoveBaseTrue<u8, __optional_copy_base<u8>>;

impl OptionalMoveBaseU8 {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: __optional_copy_base::<u8>::new_2(), _of: std::marker::PhantomData } }
}

pub type OptionalMoveBaseU16 = OptionalMoveBaseTrue<u16, __optional_copy_base<u16>>;

impl OptionalMoveBaseU16 {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: __optional_copy_base::<u16>::new_2(), _of: std::marker::PhantomData } }
}

#[cfg(feature = "v8")]
pub type OptionalMoveBaseErrorInfo =
    OptionalMoveBaseTrue<ObjectVisitorDeepFreezerErrorInfo, __optional_copy_base<ObjectVisitorDeepFreezerErrorInfo>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseIsolatePriority = OptionalMoveBaseTrue<IsolatePriority, __optional_copy_base<IsolatePriority>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseCompatibilityCheckResult =
    OptionalMoveBaseTrue<CompatibilityCheckResult, __optional_copy_base<CompatibilityCheckResult>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseScriptOrigin = OptionalMoveBaseTrue<ScriptOrigin, __optional_copy_base<ScriptOrigin>>;

pub type OptionalMoveBaseSharedMemoryHandle =
    OptionalMoveBaseTrue<SharedMemoryHandle, __optional_copy_base<SharedMemoryHandle>>;

pub type OptionalMoveBaseAddressRegion = OptionalMoveBaseTrue<AddressRegion, __optional_copy_base<AddressRegion>>;

pub type OptionalMoveBaseAddressSpaceReservation =
    OptionalMoveBaseTrue<AddressSpaceReservation, __optional_copy_base<AddressSpaceReservation>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseJSRegExpFlag = OptionalMoveBaseTrue<Flags<JSRegExpFlag, u32>, OptionalCopyBaseJSRegExpFlag>;

pub type OptionalMoveBaseFlags =
    OptionalMoveBaseTrue<FlagsPropertyHandlerFlags, __optional_copy_base<FlagsPropertyHandlerFlags>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseFnFunctionRef = OptionalMoveBaseTrue<FunctionRef_8, __optional_copy_base<FunctionRef_8>>;

#[cfg(feature = "v8")]
impl<T: Copy> OptionalMoveBaseTrue<FunctionRef<T>, __optional_copy_base<FunctionRef<T>>> {
    #[inline]
    pub unsafe fn with_in_place_t_and_try_reduce_array_map_closure<U: Copy>(p1: in_place_t, p2: *mut U) -> Self
    where
        function_ref::FunctionRef<T>: function_ref::New<*const U, *const U>,
    {
        Self {
            base: __optional_copy_base::<FunctionRef<T>>::with_in_place_t_and_try_reduce_array_map_closure::<U>(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
pub type OptionalMoveBaseFnFunctionRef_2 = OptionalMoveBaseTrue<FunctionRef_9, __optional_copy_base<FunctionRef_9>>;

pub type OptionalMoveBaseMemoryRegion_2 = OptionalMoveBaseTrue<MemoryRegion, __optional_copy_base<MemoryRegion>>;

impl OptionalMoveBaseMemoryRegion_2 {
    #[inline]
    pub unsafe fn construct_with_in_place_t(this: *mut Self, p1: in_place_t, p2: *mut MemoryRegion) {
        __optional_copy_base::<MemoryRegion>::construct_with_in_place_t(
            this as *mut __optional_copy_base<MemoryRegion>,
            p1,
            p2,
        );
    }
}

pub type OptionalMoveBaseMemoryRange = OptionalMoveBaseTrue<OSMemoryRange, __optional_copy_base<OSMemoryRange>>;

pub type OptionalMoveBaseRandomNumberGenerator =
    OptionalMoveBaseTrue<RandomNumberGenerator, __optional_copy_base<RandomNumberGenerator>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseJSDispatchHandle =
    OptionalMoveBaseTrue<StrongAlias<JSDispatchHandleAliasTag, u32>, OptionalCopyBaseJSDispatchHandle>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseResizableFlag =
    OptionalMoveBaseTrue<StrongAlias<ResizableFlagTag, bool>, OptionalCopyBaseResizableFlag>;

pub type OptionalMoveBaseTimeDelta = OptionalMoveBaseTrue<TimeDelta, __optional_copy_base<TimeDelta>>;

pub type OptionalMoveBaseTimeTicks = OptionalMoveBaseTrue<TimeTicks, __optional_copy_base<TimeTicks>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseUsizeVector = OptionalMoveBaseTrue<Vector<usize>, __optional_copy_base<Vector<usize>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseCaseFirst = OptionalMoveBaseTrue<CaseFirst, __optional_copy_base<CaseFirst>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseCurrencyDisplay = OptionalMoveBaseTrue<CurrencyDisplay, __optional_copy_base<CurrencyDisplay>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseCurrencySign = OptionalMoveBaseTrue<CurrencySign, __optional_copy_base<CurrencySign>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseUnmappedBody = OptionalMoveBaseTrue<UnmappedBody, __optional_copy_base<UnmappedBody>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseSensitivity = OptionalMoveBaseTrue<Sensitivity, __optional_copy_base<Sensitivity>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseSignDisplay = OptionalMoveBaseTrue<SignDisplay, __optional_copy_base<SignDisplay>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseStyle = OptionalMoveBaseTrue<Style, __optional_copy_base<Style>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseStyle_2 =
    OptionalMoveBaseTrue<js_number_format::Style, __optional_copy_base<js_number_format::Style>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseType =
    OptionalMoveBaseTrue<js_display_names::Type, __optional_copy_base<js_display_names::Type>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseUnitDisplay = OptionalMoveBaseTrue<UnitDisplay, __optional_copy_base<UnitDisplay>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseUsage = OptionalMoveBaseTrue<Usage, __optional_copy_base<Usage>>;

pub type OptionalMoveBaseAllocationSpace = OptionalMoveBaseTrue<AllocationSpace, __optional_copy_base<AllocationSpace>>;

pub type OptionalMoveBaseAllocationType = OptionalMoveBaseTrue<AllocationType, __optional_copy_base<AllocationType>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseBailoutReason = OptionalMoveBaseTrue<BailoutReason, __optional_copy_base<BailoutReason>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseBytecodeOffset = OptionalMoveBaseTrue<BytecodeOffset, __optional_copy_base<BytecodeOffset>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseCFunctionWithSignature =
    OptionalMoveBaseTrue<CFunctionWithSignature, __optional_copy_base<CFunctionWithSignature>>;

#[cfg(feature = "mksnapshot")]
pub type OptionalMoveBaseCodeCommentsIterator =
    OptionalMoveBaseTrue<CodeCommentsIterator, __optional_copy_base<CodeCommentsIterator>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseCodeKind = OptionalMoveBaseTrue<CodeKind, __optional_copy_base<CodeKind>>;

#[cfg(feature = "builtins")]
pub type OptionalMoveBaseCodeStubArguments =
    OptionalMoveBaseTrue<CodeStubArguments, __optional_copy_base<CodeStubArguments>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseCpuFeature = OptionalMoveBaseTrue<CpuFeature, __optional_copy_base<CpuFeature>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseDebugScriptScope =
    OptionalMoveBaseTrue<DebugScriptScope, __optional_copy_base<DebugScriptScope>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseInternalizedString =
    OptionalMoveBaseTrue<DirectHandle<InternalizedString>, __optional_copy_base<DirectHandle<InternalizedString>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseMapDirectHandle =
    OptionalMoveBaseTrue<DirectHandle<Map>, __optional_copy_base<DirectHandle<Map>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseDisallowSandboxAccess =
    OptionalMoveBaseTrue<DisallowSandboxAccess, __optional_copy_base<DisallowSandboxAccess>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseElementsKind = OptionalMoveBaseTrue<ElementsKind, __optional_copy_base<ElementsKind>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseEmbedderStackStateOrigin =
    OptionalMoveBaseTrue<EmbedderStackStateOrigin, __optional_copy_base<EmbedderStackStateOrigin>>;

#[cfg(feature = "cctest")]
pub type OptionalMoveBaseEntrySourceLocation =
    OptionalMoveBaseTrue<EntrySourceLocation, __optional_copy_base<EntrySourceLocation>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseFeedbackNexus = OptionalMoveBaseTrue<FeedbackNexus, __optional_copy_base<FeedbackNexus>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseFloat32 = OptionalMoveBaseTrue<Float32, __optional_copy_base<Float32>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseFloat64 = OptionalMoveBaseTrue<Float64, __optional_copy_base<Float64>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseFormatMatcherOption =
    OptionalMoveBaseTrue<FormatMatcherOption, __optional_copy_base<FormatMatcherOption>>;

pub type OptionalMoveBaseGarbageCollector =
    OptionalMoveBaseTrue<GarbageCollector, __optional_copy_base<GarbageCollector>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseMapHandle = OptionalMoveBaseTrue<Handle<Map>, __optional_copy_base<Handle<Map>>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseObjectHandle = OptionalMoveBaseTrue<Handle<Object>, __optional_copy_base<Handle<Object>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseStringHandle = OptionalMoveBaseTrue<Handle<String>, __optional_copy_base<Handle<String>>>;

pub type OptionalMoveBaseHandlerTable = OptionalMoveBaseTrue<HandlerTable, __optional_copy_base<HandlerTable>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseHeapEntryType = OptionalMoveBaseTrue<HeapEntryType, __optional_copy_base<HeapEntryType>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseInternalIndex = OptionalMoveBaseTrue<InternalIndex, __optional_copy_base<InternalIndex>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseCompactDisplay = OptionalMoveBaseTrue<CompactDisplay, __optional_copy_base<CompactDisplay>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseMatcherOption = OptionalMoveBaseTrue<MatcherOption, __optional_copy_base<MatcherOption>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseIntlNotation = OptionalMoveBaseTrue<IntlNotation, __optional_copy_base<IntlNotation>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseRoundingMode_2 =
    OptionalMoveBaseTrue<IntlRoundingMode, __optional_copy_base<IntlRoundingMode>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseRoundingPriority =
    OptionalMoveBaseTrue<RoundingPriority, __optional_copy_base<RoundingPriority>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseTrailingZeroDisplay =
    OptionalMoveBaseTrue<TrailingZeroDisplay, __optional_copy_base<TrailingZeroDisplay>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseIsolate = OptionalMoveBaseTrue<*mut Isolate, __optional_copy_base<*mut Isolate>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseDateTimeStyle = OptionalMoveBaseTrue<DateTimeStyle, __optional_copy_base<DateTimeStyle>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseHourCycle = OptionalMoveBaseTrue<HourCycle, __optional_copy_base<HourCycle>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseJSDisplayNamesFallback =
    OptionalMoveBaseTrue<JSDisplayNamesFallback, __optional_copy_base<JSDisplayNamesFallback>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseLanguageDisplay = OptionalMoveBaseTrue<LanguageDisplay, __optional_copy_base<LanguageDisplay>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseJSDisplayNamesStyle =
    OptionalMoveBaseTrue<JSDisplayNamesStyle, __optional_copy_base<JSDisplayNamesStyle>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseJSDurationFormatDisplay =
    OptionalMoveBaseTrue<JSDurationFormatDisplay, __optional_copy_base<JSDurationFormatDisplay>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseFieldStyle = OptionalMoveBaseTrue<FieldStyle, __optional_copy_base<FieldStyle>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseJSDurationFormatStyle =
    OptionalMoveBaseTrue<JSDurationFormatStyle, __optional_copy_base<JSDurationFormatStyle>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseJSListFormatStyle =
    OptionalMoveBaseTrue<JSListFormatStyle, __optional_copy_base<JSListFormatStyle>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseJSListFormatType =
    OptionalMoveBaseTrue<JSListFormatType, __optional_copy_base<JSListFormatType>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseJSPluralRulesType =
    OptionalMoveBaseTrue<JSPluralRulesType, __optional_copy_base<JSPluralRulesType>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseJSRelativeTimeFormatNumeric =
    OptionalMoveBaseTrue<JSRelativeTimeFormatNumeric, __optional_copy_base<JSRelativeTimeFormatNumeric>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseJSSegmenterGranularity =
    OptionalMoveBaseTrue<JSSegmenterGranularity, __optional_copy_base<JSSegmenterGranularity>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseMachineType = OptionalMoveBaseTrue<MachineType, __optional_copy_base<MachineType>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseWorklistTarget = OptionalMoveBaseTrue<WorklistTarget, __optional_copy_base<WorklistTarget>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseJSArrayMaybeDirectHandle =
    OptionalMoveBaseTrue<MaybeDirectHandle<JSArray>, __optional_copy_base<MaybeDirectHandle<JSArray>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseStringMaybeDirectHandle =
    OptionalMoveBaseTrue<MaybeDirectHandle<String>, __optional_copy_base<MaybeDirectHandle<String>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseSmoothedBytesAndDuration = OptionalMoveBaseTrue<
    MemoryBalancerSmoothedBytesAndDuration,
    __optional_copy_base<MemoryBalancerSmoothedBytesAndDuration>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseMessageTemplate = OptionalMoveBaseTrue<MessageTemplate, __optional_copy_base<MessageTemplate>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseDisallowHeapAccess = OptionalMoveBaseTrue<
    PerThreadAssertScopeEmptyCODEDEPENDENCYCHANGEASSERT<false>,
    __optional_copy_base<PerThreadAssertScopeEmptyCODEDEPENDENCYCHANGEASSERT<false>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseDisallowGarbageCollection =
    OptionalMoveBaseTrue<PerThreadAssertScopeEmpty<false>, __optional_copy_base<PerThreadAssertScopeEmpty<false>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseAllowHandleDereference = OptionalMoveBaseTrue<
    PerThreadAssertScopeEmpty_2<true, { PerThreadAssertType::HANDLE_DEREFERENCE_ASSERT as u32 }>,
    OptionalCopyBaseAllowHandleDereference,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBasePooledPageResult =
    OptionalMoveBaseTrue<PooledPageResult, __optional_copy_base<PooledPageResult>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBasePropertyDetails = OptionalMoveBaseTrue<PropertyDetails, __optional_copy_base<PropertyDetails>>;

#[cfg(feature = "builtins")]
pub type OptionalMoveBaseDescriptorIndexNameValue =
    OptionalMoveBaseTrue<DescriptorIndexNameValue, __optional_copy_base<DescriptorIndexNameValue>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseI32RecyclingZoneAllocator =
    OptionalMoveBaseTrue<RecyclingZoneAllocator<i32>, __optional_copy_base<RecyclingZoneAllocator<i32>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseUsizeRecyclingZoneAllocator =
    OptionalMoveBaseTrue<RecyclingZoneAllocator<usize>, __optional_copy_base<RecyclingZoneAllocator<usize>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseRegister = OptionalMoveBaseTrue<Register, __optional_copy_base<Register>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseRootIndex = OptionalMoveBaseTrue<RootIndex, __optional_copy_base<RootIndex>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseFunctionId = OptionalMoveBaseTrue<FunctionId, __optional_copy_base<FunctionId>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseScriptDetails = OptionalMoveBaseTrue<ScriptDetails, __optional_copy_base<ScriptDetails>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseFreelistHead =
    OptionalMoveBaseTrue<FreelistHead<CppHeapPointerTableEntry, 536870912>, OptionalCopyBaseFreelistHead>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseFreelistHead_2 =
    OptionalMoveBaseTrue<FreelistHead<ExternalPointerTableEntry, 536870912>, OptionalCopyBaseFreelistHead_2>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseFreelistHead_3 =
    OptionalMoveBaseTrue<FreelistHead<JSDispatchEntry, 536870912>, OptionalCopyBaseFreelistHead_3>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseFreelistHead_4 =
    OptionalMoveBaseTrue<FreelistHead<TrustedPointerTableEntry, 67108864>, OptionalCopyBaseFreelistHead_4>;

pub type OptionalMoveBaseSegmentBase =
    OptionalMoveBaseTrue<SegmentedTableBaseSegmentBase, __optional_copy_base<SegmentedTableBaseSegmentBase>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseSharedBaseTsanArgument =
    OptionalMoveBaseTrue<SharedBaseTsanArgument, __optional_copy_base<SharedBaseTsanArgument>>;

#[cfg(feature = "builtins")]
pub type OptionalMoveBaseAllocationSite =
    OptionalMoveBaseTrue<TNode<AllocationSite>, __optional_copy_base<TNode<AllocationSite>>>;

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
impl OptionalMoveBaseJSReceiver {
    #[inline]
    pub unsafe fn with_in_place_t_and_checked_node_move<T: Copy>(
        p1: in_place_t,
        p2: *mut CodeAssemblerCheckedNode<T, true>,
    ) -> Self {
        Self {
            base: __optional_copy_base::<TNode<JSReceiver>>::with_in_place_t_and_checked_node_move::<T>(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "builtins")]
pub type OptionalMoveBaseMapTNode = OptionalMoveBaseTrue<TNode<Map>, __optional_copy_base<TNode<Map>>>;

#[cfg(feature = "builtins")]
pub type OptionalMoveBaseNativeContextTNode =
    OptionalMoveBaseTrue<TNode<NativeContext>, __optional_copy_base<TNode<NativeContext>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseObjectTNode = OptionalMoveBaseTrue<TNode<Object>, __optional_copy_base<TNode<Object>>>;

#[cfg(feature = "builtins")]
pub type OptionalMoveBaseSmiTNode = OptionalMoveBaseTrue<TNode<Smi>, __optional_copy_base<TNode<Smi>>>;

#[cfg(feature = "builtins")]
pub type OptionalMoveBaseUint32T = OptionalMoveBaseTrue<TNode<Uint32T>, __optional_copy_base<TNode<Uint32T>>>;

#[cfg(feature = "builtins")]
pub type OptionalMoveBaseUintPtrT = OptionalMoveBaseTrue<TNode<UintPtrT>, __optional_copy_base<TNode<UintPtrT>>>;

#[cfg(feature = "builtins")]
pub type OptionalMoveBaseJSAny =
    OptionalMoveBaseTrue<TNode<UnionHeapNumberBigInt>, __optional_copy_base<TNode<UnionHeapNumberBigInt>>>;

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
pub type OptionalMoveBaseHeapObjectTagged =
    OptionalMoveBaseTrue<TaggedHeapObject, __optional_copy_base<TaggedHeapObject>>;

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
pub type OptionalMoveBaseObjectTagged = OptionalMoveBaseTrue<TaggedObject, __optional_copy_base<TaggedObject>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBasePropertyCell =
    OptionalMoveBaseTrue<Tagged<PropertyCell>, __optional_copy_base<Tagged<PropertyCell>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseScript = OptionalMoveBaseTrue<Tagged<Script>, __optional_copy_base<Tagged<Script>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseSmiTagged = OptionalMoveBaseTrue<TaggedSmi, __optional_copy_base<TaggedSmi>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseSmiUnionTagged =
    OptionalMoveBaseTrue<TaggedUnion<UnionSwissNameDictionary, TaggedObject>, OptionalCopyBaseSmi>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseVariableProxy =
    OptionalMoveBaseTrue<*mut VariableProxy, __optional_copy_base<*mut VariableProxy>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseWriteBarrierMode =
    OptionalMoveBaseTrue<WriteBarrierMode, __optional_copy_base<WriteBarrierMode>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseMapRefZoneCompactSet =
    OptionalMoveBaseTrue<ZoneCompactSet<MapRef>, __optional_copy_base<ZoneCompactSet<MapRef>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseCompareBranchCandidate =
    OptionalMoveBaseTrue<CompareBranchCandidate, __optional_copy_base<CompareBranchCandidate>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseBitfieldCheck = OptionalMoveBaseTrue<BitfieldCheck, __optional_copy_base<BitfieldCheck>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseSimplifiedCondition =
    OptionalMoveBaseTrue<SimplifiedCondition, __optional_copy_base<SimplifiedCondition>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseBaseWithScaledIndexAndDisplacementMatch = OptionalMoveBaseTrue<
    BaseWithScaledIndexAndDisplacementMatch,
    __optional_copy_base<BaseWithScaledIndexAndDisplacementMatch>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseBytecodeLivenessMap =
    OptionalMoveBaseTrue<BytecodeLivenessMap, __optional_copy_base<BytecodeLivenessMap>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseFeedbackSource = OptionalMoveBaseTrue<FeedbackSource, __optional_copy_base<FeedbackSource>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseFlagsCondition = OptionalMoveBaseTrue<FlagsCondition, __optional_copy_base<FlagsCondition>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseFrameState = OptionalMoveBaseTrue<FrameState, __optional_copy_base<FrameState>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseHolderLookupResult =
    OptionalMoveBaseTrue<HolderLookupResult, __optional_copy_base<HolderLookupResult>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseJSHeapBroker =
    OptionalMoveBaseTrue<*mut JSHeapBroker, __optional_copy_base<*mut JSHeapBroker>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseValueEffectControl =
    OptionalMoveBaseTrue<ValueEffectControl, __optional_copy_base<ValueEffectControl>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseMapRef = OptionalMoveBaseTrue<MapRef, __optional_copy_base<MapRef>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseNodePtr = OptionalMoveBaseTrue<*mut Node, __optional_copy_base<*mut Node>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseOsrHelper = OptionalMoveBaseTrue<OsrHelper, __optional_copy_base<OsrHelper>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseReduction = OptionalMoveBaseTrue<Reduction, __optional_copy_base<Reduction>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseScaledIndexMatch =
    OptionalMoveBaseTrue<ScaledIndexMatch, __optional_copy_base<ScaledIndexMatch>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseType_2 =
    OptionalMoveBaseTrue<turbofan_types::Type, __optional_copy_base<turbofan_types::Type>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseCompareChainNode =
    OptionalMoveBaseTrue<*mut CompareChainNode, __optional_copy_base<*mut CompareChainNode>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseShuffleWindows = OptionalMoveBaseTrue<ShuffleWindows, __optional_copy_base<ShuffleWindows>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseBlock = OptionalMoveBaseTrue<*mut Block, __optional_copy_base<*mut Block>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseKnownCondition = OptionalMoveBaseTrue<
    KnownCondition<EmitProjectionReducerBranchEliminationReducerGraphVisitor>,
    __optional_copy_base<KnownCondition<EmitProjectionReducerBranchEliminationReducerGraphVisitor>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseKnownCondition_2 = OptionalMoveBaseTrue<
    KnownCondition<EmitProjectionReducer<ValueNumberingReducerLoopStackCheckElisionReducerLateLoadEliminationReducer>>,
    OptionalCopyBaseKnownCondition,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseKnownCondition_3 = OptionalMoveBaseTrue<
    KnownCondition<EmitProjectionReducer<ValueNumberingReducerMachineOptimizationReducerBranchEliminationReducer>>,
    OptionalCopyBaseKnownCondition_2,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseKnownCondition_4 = OptionalMoveBaseTrue<
    KnownCondition<LateLoadEliminationReducer_2<WasmCodeCoverageReducer>>,
    OptionalCopyBaseKnownCondition_3,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseKnownCondition_5 = OptionalMoveBaseTrue<
    KnownCondition<MachineOptimizationReducer<EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer>>,
    OptionalCopyBaseKnownCondition_4,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseDemandState = OptionalMoveBaseTrue<DemandState, __optional_copy_base<DemandState>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseFloat32Type = OptionalMoveBaseTrue<FloatType<32>, __optional_copy_base<FloatType<32>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseFloat64Type = OptionalMoveBaseTrue<FloatType<64>, __optional_copy_base<FloatType<64>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseLateLoadEliminationAnalyzerSnapshot = OptionalMoveBaseTrue<
    LateLoadEliminationAnalyzerSnapshot,
    __optional_copy_base<LateLoadEliminationAnalyzerSnapshot>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseBlockStateTrue =
    OptionalMoveBaseTrue<MemoryAnalyzerBlockState, __optional_copy_base<MemoryAnalyzerBlockState>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseOffsetDiff = OptionalMoveBaseTrue<OffsetDiff, __optional_copy_base<OffsetDiff>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseOpEffects = OptionalMoveBaseTrue<OpEffects, __optional_copy_base<OpEffects>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseOpIndex = OptionalMoveBaseTrue<OpIndex, __optional_copy_base<OpIndex>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseExtendIntToF32x4Info =
    OptionalMoveBaseTrue<ExtendIntToF32x4Info, __optional_copy_base<ExtendIntToF32x4Info>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseSnapshotTableSnapshot =
    OptionalMoveBaseTrue<SnapshotTableSnapshot<OpIndex, VariableData>, OptionalCopyBaseSnapshotTableSnapshot>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseSnapshotTableSnapshot_2 = OptionalMoveBaseTrue<
    SnapshotTableSnapshot<StoreObservability, MaybeRedundantStoresKeyData>,
    OptionalCopyBaseSnapshotTableSnapshot_2,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseSnapshotTableSnapshot_3 =
    OptionalMoveBaseTrue<SnapshotTableSnapshot<Type>, __optional_copy_base<SnapshotTableSnapshot<Type>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseBoolSnapshotTableKey =
    OptionalMoveBaseTrue<SnapshotTableKey<bool, NoKeyData>, OptionalCopyBaseBoolSnapshotTableKey>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseVariableSnapshotTableKey =
    OptionalMoveBaseTrue<SnapshotTableKeyVariableData, __optional_copy_base<SnapshotTableKeyVariableData>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseTypeSnapshotTableKey =
    OptionalMoveBaseTrue<SnapshotTableKey<Type, NoKeyData>, OptionalCopyBaseTypeSnapshotTableKey>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseType_3 = OptionalMoveBaseTrue<Type, __optional_copy_base<Type>>;

#[cfg(feature = "v8")]
impl OptionalMoveBaseType_3 {
    #[inline]
    pub unsafe fn with_in_place_t_and__move<const N: usize>(p1: in_place_t, p2: *mut WordType<N>) -> Self {
        Self {
            base: __optional_copy_base::<Type>::with_in_place_t_and__move::<N>(p1, p2),
            _of: std::marker::PhantomData,
        }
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
pub type OptionalMoveBaseFixedArrayUnionV = OptionalMoveBaseTrue<VFixedArray, __optional_copy_base<VFixedArray>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseWasmArray = OptionalMoveBaseTrue<V<WasmArray>, __optional_copy_base<V<WasmArray>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseWasmContinuationObject =
    OptionalMoveBaseTrue<V<WasmContinuationObject>, __optional_copy_base<V<WasmContinuationObject>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseWasmStruct = OptionalMoveBaseTrue<V<WasmStruct>, __optional_copy_base<V<WasmStruct>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseWord =
    OptionalMoveBaseTrue<V<UntaggedUnionWord32>, __optional_copy_base<V<UntaggedUnionWord32>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseWord32V = OptionalMoveBaseTrue<V<WordWithBits<32>>, OptionalCopyBaseWord32>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseWasmInlinedFunctionData =
    OptionalMoveBaseTrue<WasmInlinedFunctionData, __optional_copy_base<WasmInlinedFunctionData>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseWasmLoadEliminationAnalyzerSnapshot = OptionalMoveBaseTrue<
    WasmLoadEliminationAnalyzerSnapshot,
    __optional_copy_base<WasmLoadEliminationAnalyzerSnapshot>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseDotCandidate = OptionalMoveBaseTrue<DotCandidate, __optional_copy_base<DotCandidate>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseNarrowShuffleCandidate =
    OptionalMoveBaseTrue<NarrowShuffleCandidate, __optional_copy_base<NarrowShuffleCandidate>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseWord32Type = OptionalMoveBaseTrue<WordType<32>, __optional_copy_base<WordType<32>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseWord64Type = OptionalMoveBaseTrue<WordType<64>, __optional_copy_base<WordType<64>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseBitfieldCheck_2 = OptionalMoveBaseTrue<
    machine_optimization_reducer::BitfieldCheck,
    __optional_copy_base<machine_optimization_reducer::BitfieldCheck>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseBuiltinComponent =
    OptionalMoveBaseTrue<BuiltinComponent, __optional_copy_base<BuiltinComponent>>;

pub type OptionalMoveBaseBytecode = OptionalMoveBaseTrue<Bytecode, __optional_copy_base<Bytecode>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseBytecodeHandlerData =
    OptionalMoveBaseTrue<BytecodeHandlerData, __optional_copy_base<BytecodeHandlerData>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseBytecodeSourceInfo =
    OptionalMoveBaseTrue<BytecodeSourceInfo, __optional_copy_base<BytecodeSourceInfo>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseValueNodePtrTupleIgnoreListCursor =
    OptionalMoveBaseTrue<IgnoreListCursorValueNode, __optional_copy_base<IgnoreListCursorValueNode>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseLoopInvariantPropertyFilter =
    OptionalMoveBaseTrue<LoopInvariantPropertyFilter, __optional_copy_base<LoopInvariantPropertyFilter>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseBasicBlock = OptionalMoveBaseTrue<*mut BasicBlock, __optional_copy_base<*mut BasicBlock>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseGraph = OptionalMoveBaseTrue<*mut Graph, __optional_copy_base<*mut Graph>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseContinuationOffsets =
    OptionalMoveBaseTrue<ContinuationOffsets, __optional_copy_base<ContinuationOffsets>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseMaglevPhase = OptionalMoveBaseTrue<MaglevPhase, __optional_copy_base<MaglevPhase>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseMaglevGraphBuilder =
    OptionalMoveBaseTrue<MapInference<MaglevGraphBuilder>, __optional_copy_base<MapInference<MaglevGraphBuilder>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseMergePointInterpreterFrameState = OptionalMoveBaseTrue<
    *mut MergePointInterpreterFrameState,
    __optional_copy_base<*mut MergePointInterpreterFrameState>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseOpProperties = OptionalMoveBaseTrue<OpProperties, __optional_copy_base<OpProperties>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseProcessResult = OptionalMoveBaseTrue<ProcessResult, __optional_copy_base<ProcessResult>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseRange = OptionalMoveBaseTrue<Range, __optional_copy_base<Range>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseSubgraphBaseVariable = OptionalMoveBaseTrue<
    SubgraphBaseVariable<MaglevSubGraphBuilder, MaglevGraphBuilder>,
    OptionalCopyBaseSubgraphBaseVariable,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseValueNodePtr = OptionalMoveBaseTrue<*mut ValueNode, __optional_copy_base<*mut ValueNode>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseVirtualObject =
    OptionalMoveBaseTrue<*mut VirtualObject, __optional_copy_base<*mut VirtualObject>>;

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

#[cfg(feature = "v8")]
pub type OptionalMoveBaseBytecode_2 =
    OptionalMoveBaseTrue<regexp_bytecodes::Bytecode, __optional_copy_base<regexp_bytecodes::Bytecode>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseEmitResult = OptionalMoveBaseTrue<EmitResult, __optional_copy_base<EmitResult>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseFakeH1 = OptionalMoveBaseTrue<FakeH1, __optional_copy_base<FakeH1>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseFakeH2 = OptionalMoveBaseTrue<FakeH2, __optional_copy_base<FakeH2>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseStorageCategory = OptionalMoveBaseTrue<StorageCategory, __optional_copy_base<StorageCategory>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseLocalLabelBindingPtr =
    OptionalMoveBaseTrue<*mut Binding<LocalLabel>, __optional_copy_base<*mut Binding<LocalLabel>>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseLocalValue =
    OptionalMoveBaseTrue<*mut Binding<LocalValue>, __optional_copy_base<*mut Binding<LocalValue>>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseBlock_2 = OptionalMoveBaseTrue<*mut cfg::Block, __optional_copy_base<*mut cfg::Block>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseBuiltin = OptionalMoveBaseTrue<*mut Builtin, __optional_copy_base<*mut Builtin>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseBuiltinKind = OptionalMoveBaseTrue<BuiltinKind, __optional_copy_base<BuiltinKind>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseCallable_2 = OptionalMoveBaseTrue<*mut Callable, __optional_copy_base<*mut Callable>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseClassBody = OptionalMoveBaseTrue<*mut ClassBody, __optional_copy_base<*mut ClassBody>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseClassFieldIndexInfo =
    OptionalMoveBaseTrue<ClassFieldIndexInfo, __optional_copy_base<ClassFieldIndexInfo>>;

pub type OptionalMoveBaseDefinitionLocation =
    OptionalMoveBaseTrue<DefinitionLocation, __optional_copy_base<DefinitionLocation>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseExpression = OptionalMoveBaseTrue<*mut Expression, __optional_copy_base<*mut Expression>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseGenericTypePtr =
    OptionalMoveBaseTrue<*mut GenericType, __optional_copy_base<*mut GenericType>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseIdentifier = OptionalMoveBaseTrue<*mut Identifier, __optional_copy_base<*mut Identifier>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseObjectSlotKind = OptionalMoveBaseTrue<ObjectSlotKind, __optional_copy_base<ObjectSlotKind>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseSourceId = OptionalMoveBaseTrue<SourceId, __optional_copy_base<SourceId>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseSourcePosition = OptionalMoveBaseTrue<SourcePosition, __optional_copy_base<SourcePosition>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseStackRange = OptionalMoveBaseTrue<StackRange, __optional_copy_base<StackRange>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseStatement = OptionalMoveBaseTrue<*mut Statement, __optional_copy_base<*mut Statement>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseSymbol = OptionalMoveBaseTrue<*mut Symbol, __optional_copy_base<*mut Symbol>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseTypeDeclaration =
    OptionalMoveBaseTrue<*mut TypeDeclaration, __optional_copy_base<*mut TypeDeclaration>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseTypeExpressionPtr =
    OptionalMoveBaseTrue<*mut TypeExpression, __optional_copy_base<*mut TypeExpression>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseVarDeclarationStatement =
    OptionalMoveBaseTrue<*mut VarDeclarationStatement, __optional_copy_base<*mut VarDeclarationStatement>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseOolTrapLabel = OptionalMoveBaseTrue<OolTrapLabel, __optional_copy_base<OolTrapLabel>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseAddressType = OptionalMoveBaseTrue<AddressType, __optional_copy_base<AddressType>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseCompilationPriority =
    OptionalMoveBaseTrue<CompilationPriority, __optional_copy_base<CompilationPriority>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseFreezeCacheState =
    OptionalMoveBaseTrue<FreezeCacheState, __optional_copy_base<FreezeCacheState>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseLiftoffRegister = OptionalMoveBaseTrue<LiftoffRegister, __optional_copy_base<LiftoffRegister>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseModuleTypeIndex = OptionalMoveBaseTrue<ModuleTypeIndex, __optional_copy_base<ModuleTypeIndex>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseModuleWireBytes = OptionalMoveBaseTrue<ModuleWireBytes, __optional_copy_base<ModuleWireBytes>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseValueKind = OptionalMoveBaseTrue<ValueKind, __optional_copy_base<ValueKind>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseValueType = OptionalMoveBaseTrue<ValueType, __optional_copy_base<ValueType>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseWasmCompilationUnit =
    OptionalMoveBaseTrue<WasmCompilationUnit, __optional_copy_base<WasmCompilationUnit>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseWasmInitExpr = OptionalMoveBaseTrue<WasmInitExpr, __optional_copy_base<WasmInitExpr>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseWasmModuleDecoded =
    OptionalMoveBaseTrue<WasmModuleDecoded, __optional_copy_base<WasmModuleDecoded>>;

pub type OptionalMoveBaseVoid_2 = OptionalMoveBaseTrue<*mut rt::c_void, __optional_copy_base<*mut rt::c_void>>;

impl<_Tp: Copy, T: Copy> New_3<_Tp, T> for OptionalMoveBaseTrue<_Tp, __optional_copy_base<_Tp>> {
    #[inline(always)]
    unsafe fn new(p1: in_place_t, p2: _Tp) -> Self {
        OptionalMoveBaseTrue::<_Tp, __optional_copy_base<_Tp>>::with_in_place_t_and_::<T>(p1, p2)
    }
}

impl<_Tp: Copy, T: Copy> New for OptionalMoveBaseTrue<_Tp, T>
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
    pub _of: std::marker::PhantomData<_Tp>,
}

pub type OptionalMoveBaseCord = __optional_move_base<Cord, __optional_destruct_base<Cord>>;

impl<_Tp: Copy> __optional_move_base<_Tp, __optional_destruct_base<_Tp>> {
    #[inline]
    pub unsafe fn construct_with_in_place_t_ref(this: *mut Self, p1: in_place_t, p2: *mut _Tp)
    where
        _Tp: ConstructCopy<*const _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        OptionalCopyBaseFalse::<_Tp, __optional_destruct_base<_Tp>>::construct_with_in_place_t_ref(
            this as *mut OptionalCopyBaseFalse<_Tp, __optional_destruct_base<_Tp>>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        _Tp: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        OptionalCopyBaseFalse::<_Tp, __optional_destruct_base<_Tp>>::destroy(
            this as *mut OptionalCopyBaseFalse<_Tp, __optional_destruct_base<_Tp>>,
        );
    }

    #[inline]
    pub unsafe fn with_in_place_t<T: Copy, U: Copy>(p1: in_place_t, p2: T) -> Self
    where
        _Tp: modules_fuzztest::New<T, false, (), (), (), false>,
    {
        Self {
            base: OptionalCopyBaseFalse::<_Tp, __optional_destruct_base<_Tp>>::with_in_place_t::<T, U>(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn with_in_place_t_in_place_t(p1: in_place_t, p2: *mut _Tp) -> Self
    where
        _Tp: modules_fuzztest::New<*const _Tp, false, (), (), (), false>,
    {
        Self {
            base: OptionalCopyBaseFalse::<_Tp, __optional_destruct_base<_Tp>>::with_in_place_t_in_place_t(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn construct_with_in_place_t_2<T: Copy>(this: *mut Self, p1: in_place_t, p2: *mut T)
    where
        _Tp: Construct_13<T>,
    {
        OptionalCopyBaseFalse::<_Tp, __optional_destruct_base<_Tp>>::construct_with_in_place_t_2::<T>(
            this as *mut OptionalCopyBaseFalse<_Tp, __optional_destruct_base<_Tp>>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn destroy_8(this: *mut Self) {
        OptionalCopyBaseFalse::<_Tp, __optional_destruct_base<_Tp>>::destroy_8(
            this as *mut OptionalCopyBaseFalse<_Tp, __optional_destruct_base<_Tp>>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        OptionalCopyBaseFalse::<_Tp, __optional_destruct_base<_Tp>>::construct(
            this as *mut OptionalCopyBaseFalse<_Tp, __optional_destruct_base<_Tp>>,
        );
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self)
    where
        __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>:
            ConstructFrom<_Tp, *const OptionalCopyBaseFalse<_Tp, __optional_destruct_base<_Tp>>>,
    {
        OptionalCopyBaseFalse::<_Tp, __optional_destruct_base<_Tp>>::construct_copy(
            this as *mut OptionalCopyBaseFalse<_Tp, __optional_destruct_base<_Tp>>,
            p1 as *const OptionalCopyBaseFalse<_Tp, __optional_destruct_base<_Tp>>,
        );
    }

    #[inline]
    pub unsafe fn construct_copy_optional_move_base(this: *mut Self, p1: *const Self)
    where
        _Tp: ConstructCopy<*const _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        OptionalCopyBaseFalse::<_Tp, __optional_destruct_base<_Tp>>::construct_copy_optional_copy_base(
            this as *mut OptionalCopyBaseFalse<_Tp, __optional_destruct_base<_Tp>>,
            p1 as *const OptionalCopyBaseFalse<_Tp, __optional_destruct_base<_Tp>>,
        );
    }

    #[inline]
    pub unsafe fn construct_move_optional_move_base_move(this: *mut Self, __opt: *mut Self)
    where
        _Tp: ConstructCopy<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        let made = OptionalCopyBaseFalse::<_Tp, __optional_destruct_base<_Tp>>::new();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made as *const u8,
            core::mem::offset_of!(OptionalCopyBaseFalse<_Tp, __optional_destruct_base<_Tp>>, base.base.__engaged)
                + size_of::<bool>(),
        );
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__construct_from_optional_move_base(
            &raw mut (*this).base.base,
            __opt,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, __opt: *mut Self)
    where
        _Tp: modules_fuzztest::New<*mut _Tp, false, (), (), (), false>,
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

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn construct_move_optional_move_base_move_2(this: *mut Self, __opt: *mut Self)
    where
        _Tp: modules_fuzztest::New<*mut _Tp, false, (), (), (), false>,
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

    #[inline]
    pub unsafe fn construct_move_optional_move_base_move_3(this: *mut Self, __opt: *mut Self)
    where
        _Tp: ConstructCopy<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0>,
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

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn construct_move_optional_move_base_move_4(this: *mut Self, __opt: *mut Self)
    where
        _Tp: ConstructCopy<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        let made = OptionalCopyBaseFalse::<_Tp, __optional_destruct_base<_Tp>>::new();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made as *const u8,
            core::mem::offset_of!(OptionalCopyBaseFalse<_Tp, __optional_destruct_base<_Tp>>, base.base.__engaged)
                + size_of::<bool>(),
        );
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__construct_from(
            this as *mut __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>,
            __opt,
        );
    }
}

pub trait Destroy: Sized {
    unsafe fn destroy(this: *mut Self);
}

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseStringFlatHashMap =
    __optional_move_base<FlatHashMapString, __optional_destruct_base<FlatHashMapString>>;

pub type OptionalMoveBaseStream = __optional_move_base<Stream, __optional_destruct_base<Stream>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseStackStartScope =
    __optional_move_base<StackStartScope, __optional_destruct_base<StackStartScope>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseSweptPageState =
    __optional_move_base<SweptPageState, __optional_destruct_base<SweptPageState>>;

impl<_Tp: Copy, T: Copy> __optional_move_base<_Tp, T> {
    #[inline]
    pub unsafe fn construct_with_in_place_t<U: Copy, V: Copy, const N: usize>(this: *mut Self, p1: in_place_t, p2: U)
    where
        T: Construct_3<U, V, N>,
    {
        OptionalCopyBaseFalse::<_Tp, T>::construct_with_in_place_t::<U, V, N>(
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
        Self { base: OptionalCopyBaseFalse::<_Tp, T>::new(), _of: std::marker::PhantomData }
    }
}

pub trait Construct_5<T, U, const N: usize>: Sized {
    unsafe fn construct(this: *mut Self, p1: in_place_t, p2: T);
}

#[cfg(feature = "v8")]
pub type OptionalMoveBaseCheckedAllocationSampler =
    __optional_move_base<CheckedAllocationSampler, __optional_destruct_base<CheckedAllocationSampler>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseInternalScope = __optional_move_base<
    StatsCollectorInternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>,
    OptionalDestructBaseInternalScope,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseCopyableAny = __optional_move_base<CopyableAny, __optional_destruct_base<CopyableAny>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseStringDictionaryEntry =
    __optional_move_base<DictionaryEntry<basic_string<i8>>, OptionalDestructBaseStringDictionaryEntry>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseI32VectorDictionaryEntry = __optional_move_base<
    DictionaryEntry<VectorI32Allocator>,
    __optional_destruct_base<DictionaryEntry<VectorI32Allocator>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseU8VectorDictionaryEntry =
    __optional_move_base<DictionaryEntry<VectorWasmType>, __optional_destruct_base<DictionaryEntry<VectorWasmType>>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseU16VectorDictionaryEntry = __optional_move_base<
    DictionaryEntry<VectorU16Allocator>,
    __optional_destruct_base<DictionaryEntry<VectorU16Allocator>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseFuzzTestFuzzerImplInput =
    __optional_move_base<FuzzTestFuzzerImplInput, __optional_destruct_base<FuzzTestFuzzerImplInput>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseASTNode = __optional_move_base<ASTNode, __optional_destruct_base<ASTNode>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseIRObject = __optional_move_base<IRObject, __optional_destruct_base<IRObject>>;

pub type OptionalMoveBaseUnicodeString = __optional_move_base<UnicodeString, __optional_destruct_base<UnicodeString>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseFnFunction = __optional_move_base<
    function<*mut VectorStringMapAllocator>,
    __optional_destruct_base<function<*mut VectorStringMapAllocator>>,
>;

pub type OptionalMoveBaseFnFunction_2 = __optional_move_base<
    function<*mut VectorI32SetAllocator>,
    __optional_destruct_base<function<*mut VectorI32SetAllocator>>,
>;

pub type OptionalMoveBaseFnFunction_3 = __optional_move_base<
    function<*mut VectorStringAllocator>,
    __optional_destruct_base<function<*mut VectorStringAllocator>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseFnFunction_4 = __optional_move_base<
    function<*mut VectorValueVectorAllocator>,
    __optional_destruct_base<function<*mut VectorValueVectorAllocator>>,
>;

pub type OptionalMoveBaseFnFunction_5 = __optional_move_base<
    function<*mut VectorI32VectorAllocator>,
    __optional_destruct_base<function<*mut VectorI32VectorAllocator>>,
>;

pub type OptionalMoveBaseFnFunction_6 = __optional_move_base<
    function<*mut VectorU8VectorAllocator>,
    __optional_destruct_base<function<*mut VectorU8VectorAllocator>>,
>;

pub type OptionalMoveBaseFnFunction_7 = __optional_move_base<
    function<*mut VectorU16VectorAllocator>,
    __optional_destruct_base<function<*mut VectorU16VectorAllocator>>,
>;

pub type OptionalMoveBaseFnFunction_8 = __optional_move_base<
    function<*mut VectorDriverActionSpecVectorAllocator>,
    __optional_destruct_base<function<*mut VectorDriverActionSpecVectorAllocator>>,
>;

pub type OptionalMoveBaseFnFunction_9 = __optional_move_base<
    function<*mut VectorEdgeSpecVectorAllocator>,
    __optional_destruct_base<function<*mut VectorEdgeSpecVectorAllocator>>,
>;

pub type OptionalMoveBaseFnFunction_10 = __optional_move_base<
    function<*mut VectorSourceModuleSpecVectorAllocator>,
    __optional_destruct_base<function<*mut VectorSourceModuleSpecVectorAllocator>>,
>;

pub type OptionalMoveBaseFnFunction_11 = __optional_move_base<
    function<*mut VectorStmtSpecVectorAllocator>,
    __optional_destruct_base<function<*mut VectorStmtSpecVectorAllocator>>,
>;

pub type OptionalMoveBaseFnFunction_12 = __optional_move_base<
    function<*mut VectorSyntheticModuleKindVectorAllocator>,
    __optional_destruct_base<function<*mut VectorSyntheticModuleKindVectorAllocator>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseFnFunction_13 = __optional_move_base<
    function<*mut VectorFuzzBinopOpVectorAllocator>,
    __optional_destruct_base<function<*mut VectorFuzzBinopOpVectorAllocator>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseFnFunction_14 = __optional_move_base<
    function<*mut VectorFieldTypeVectorAllocator>,
    __optional_destruct_base<function<*mut VectorFieldTypeVectorAllocator>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseFnFunction_15 = __optional_move_base<
    function<*mut VectorModuleVectorAllocator>,
    __optional_destruct_base<function<*mut VectorModuleVectorAllocator>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseFnFunction_16 = __optional_move_base<
    function<*mut VectorRecursionGroupVectorAllocator>,
    __optional_destruct_base<function<*mut VectorRecursionGroupVectorAllocator>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseFnFunction_17 = __optional_move_base<
    function<*mut VectorSubTypeVectorAllocator>,
    __optional_destruct_base<function<*mut VectorSubTypeVectorAllocator>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseFnFunction_18 = __optional_move_base<
    function<*mut VectorValTypeVectorAllocator>,
    __optional_destruct_base<function<*mut VectorValTypeVectorAllocator>>,
>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseFnFunction_19 =
    __optional_move_base<function<*mut LocationReference>, __optional_destruct_base<function<*mut LocationReference>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseFnFunction_20 = __optional_move_base<function_106, __optional_destruct_base<function_106>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseFnFunction_21 =
    __optional_move_base<function<*const __policy_storage, *mut Node>, OptionalDestructBaseFn>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseCopyableAnyList =
    __optional_move_base<ListCopyableAny, __optional_destruct_base<ListCopyableAny>>;

pub type OptionalMoveBaseElementOfImplCorpusTypeList = __optional_move_base<
    ListElementOfImplCorpusTypeAllocator,
    __optional_destruct_base<ListElementOfImplCorpusTypeAllocator>,
>;

impl<T: Copy> __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>> {
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self) {
        OptionalCopyBaseFalse::<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>::destroy_2(
            this as *mut OptionalCopyBaseFalse<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
        );
    }
}

pub type OptionalMoveBaseI32List = __optional_move_base<ListI32Allocator, __optional_destruct_base<ListI32Allocator>>;

pub type OptionalMoveBaseI8TupleList =
    __optional_move_base<ListI8TupleAllocator, __optional_destruct_base<ListI8TupleAllocator>>;

pub type OptionalMoveBaseElementOfImplCorpusTypeTupleListElementOfImplCorpusType = __optional_move_base<
    ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType,
    __optional_destruct_base<ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType>,
>;

pub type OptionalMoveBaseElementOfImplCorpusTypeTupleListU8 = __optional_move_base<
    ListElementOfImplCorpusTypeTupleAllocatorU8,
    __optional_destruct_base<ListElementOfImplCorpusTypeTupleAllocatorU8>,
>;

pub type OptionalMoveBaseU8TupleListTupleList =
    __optional_move_base<ListU8TupleListTupleAllocator, __optional_destruct_base<ListU8TupleListTupleAllocator>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseStringTupleList = __optional_move_base<ListString, __optional_destruct_base<ListString>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseI8VariantTupleList =
    __optional_move_base<ListI8VariantTupleAllocator, __optional_destruct_base<ListI8VariantTupleAllocator>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleList = __optional_move_base<
    ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
    __optional_destruct_base<ListElementOfImplCorpusTypeTupleVariantTupleAllocator>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseVariantTupleListTupleVariantTupleList =
    __optional_move_base<ListVariant, __optional_destruct_base<ListVariant>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleVariantTupleList = __optional_move_base<
    ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator,
    __optional_destruct_base<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
>;

pub type OptionalMoveBaseU8TupleList =
    __optional_move_base<ListU8TupleAllocator, __optional_destruct_base<ListU8TupleAllocator>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseTupleVariantTupleListTupleVariantList =
    __optional_move_base<ListTuple, __optional_destruct_base<ListTuple>>;

pub type OptionalMoveBaseLocale = __optional_move_base<locale, __optional_destruct_base<locale>>;

pub type OptionalMoveBaseOfstream = __optional_move_base<basic_ofstream, __optional_destruct_base<basic_ofstream>>;

pub type OptionalMoveBaseJitPageReferencePair =
    __optional_move_base<pair<JitPageReference, JitPageReference>, OptionalDestructBaseJitPageReference>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseWasmWrapperHandle =
    __optional_move_base<shared_ptr<WasmWrapperHandle>, __optional_destruct_base<shared_ptr<WasmWrapperHandle>>>;

pub type OptionalMoveBaseStringBasicString =
    __optional_move_base<basic_string<i8>, __optional_destruct_base<basic_string<i8>>>;

impl OptionalMoveBaseStringBasicString {
    #[inline]
    pub unsafe fn construct_with_in_place_t_i8<const N: usize>(this: *mut Self, p1: in_place_t, p2: *const [i8; N]) {
        OptionalCopyBaseStringBasicString::construct_with_in_place_t_i8::<N>(
            this as *mut OptionalCopyBaseStringBasicString,
            p1,
            p2,
        );
    }
}

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseCopyableAnyTupleCopyableAnyCopyableAny = __optional_move_base<
    TupleCopyableAnyCopyableAnyCopyableAny_2,
    __optional_destruct_base<TupleCopyableAnyCopyableAnyCopyableAny_2>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseCopyableAnyTupleCopyableAnyCopyableAny_2 =
    __optional_move_base<TupleCopyableAnyCopyableAny_2, __optional_destruct_base<TupleCopyableAnyCopyableAny_2>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseCopyableAnyTupleCopyableAny =
    __optional_move_base<tuple_2<CopyableAny, CopyableAny>, OptionalDestructBaseCopyableAnyTuple>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseCopyableAnyTuple =
    __optional_move_base<tuple<CopyableAny>, __optional_destruct_base<tuple<CopyableAny>>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAny = __optional_move_base<
    TupleCopyableAnyElementOfImplCorpusType_2,
    __optional_destruct_base<TupleCopyableAnyElementOfImplCorpusType_2>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAny_2 = __optional_move_base<
    tuple_2<ElementOfImplCorpusType, CopyableAny>,
    OptionalDestructBaseElementOfImplCorpusTypeTupleFalse,
>;

impl<T: Copy> __optional_move_base<tuple_2<usize, T>, __optional_destruct_base<tuple_2<usize, T>>> {
    #[inline]
    pub unsafe fn destroy_3(this: *mut Self)
    where
        T: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        OptionalCopyBaseFalse::<tuple_2<usize, T>, __optional_destruct_base<tuple_2<usize, T>>>::destroy_3(
            this as *mut OptionalCopyBaseFalse<tuple_2<usize, T>, __optional_destruct_base<tuple_2<usize, T>>>,
        );
    }
}

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAny_3 = __optional_move_base<
    TupleElementOfImplCorpusTypeCopyableAny_2,
    __optional_destruct_base<TupleElementOfImplCorpusTypeCopyableAny_2>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseElementOfImplCorpusTypeTupleElementOfImplCorpusType_2 = __optional_move_base<
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    __optional_destruct_base<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAnyTuple = __optional_move_base<
    TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
    __optional_destruct_base<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseElementOfImplCorpusTypeTupleBool =
    __optional_move_base<TupleCopyableAnyTupleCopyableAny, __optional_destruct_base<TupleCopyableAnyTupleCopyableAny>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseASTNodeTuple =
    __optional_move_base<TupleCopyableAnyASTNode_2, __optional_destruct_base<TupleCopyableAnyASTNode_2>>;

pub type OptionalMoveBaseI32TupleBool = __optional_move_base<TupleI32U8U8, __optional_destruct_base<TupleI32U8U8>>;

pub type OptionalMoveBaseI32TupleU8 =
    __optional_move_base<TupleI32U8U8Allocator, __optional_destruct_base<TupleI32U8U8Allocator>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseCopyableAnyListTuple =
    __optional_move_base<tuple<ListCopyableAny>, __optional_destruct_base<tuple<ListCopyableAny>>>;

pub type OptionalMoveBaseI32ListTuple =
    __optional_move_base<tuple_2<ListI32Allocator, ListI32Allocator>, OptionalDestructBaseI32ListTuple>;

impl<T: Copy>
    __optional_move_base<
        tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>,
        __optional_destruct_base<tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>>,
    >
{
    #[inline]
    pub unsafe fn destroy_4(this: *mut Self) {
        OptionalCopyBaseFalse::<
            tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>,
            __optional_destruct_base<tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>>,
        >::destroy_4(
            this as *mut OptionalCopyBaseFalse<
                tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>,
                __optional_destruct_base<tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>>,
            >,
        );
    }
}

pub type OptionalMoveBaseU8TupleListTupleListTuple = __optional_move_base<
    TupleElementOfImplCorpusTypeListU8,
    __optional_destruct_base<TupleElementOfImplCorpusTypeListU8>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseStringTupleListTuple =
    __optional_move_base<tuple<ListString>, __optional_destruct_base<tuple<ListString>>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleListTuple = __optional_move_base<
    tuple_2<
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
    >,
    OptionalDestructBaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseTupleListTupleVariantTupleListTuple =
    __optional_move_base<tuple_2<ListVariant, ElementOfImplCorpusType>, OptionalDestructBaseTuple>;

impl<T: Copy, U: Copy> __optional_move_base<tuple_2<T, U>, __optional_destruct_base<tuple_2<T, U>>> {
    #[inline]
    pub unsafe fn destroy_5(this: *mut Self)
    where
        T: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        OptionalCopyBaseFalse::<tuple_2<T, U>, __optional_destruct_base<tuple_2<T, U>>>::destroy_5(
            this as *mut OptionalCopyBaseFalse<tuple_2<T, U>, __optional_destruct_base<tuple_2<T, U>>>,
        );
    }
}

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseTupleVariantTupleVariantTupleListTuple = __optional_move_base<
    tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
    __optional_destruct_base<tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>>,
>;

pub type OptionalMoveBaseU8TupleListTuple = __optional_move_base<
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8,
    __optional_destruct_base<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseVariantTupleListTupleVariantListTuple =
    __optional_move_base<tuple<ListTuple>, __optional_destruct_base<tuple<ListTuple>>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseStringTupleCopyableAny = __optional_move_base<
    TupleCopyableAnyStringBasicString,
    __optional_destruct_base<TupleCopyableAnyStringBasicString>,
>;

pub type OptionalMoveBaseStringTupleString =
    __optional_move_base<TupleStringBasicStringString, __optional_destruct_base<TupleStringBasicStringString>>;

pub type OptionalMoveBaseStringTupleI8 = __optional_move_base<tuple<basic_string<i8>>, OptionalDestructBaseStringTuple>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseCopyableAnyTupleTupleI32 = __optional_move_base<
    TupleCopyableAnyCopyableAnyTupleCopyableAny,
    __optional_destruct_base<TupleCopyableAnyCopyableAnyTupleCopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseCopyableAnyTupleTuple =
    __optional_move_base<tuple<tuple<CopyableAny>>, OptionalDestructBaseCopyableAnyTupleTuple>;

pub type OptionalMoveBaseU8TupleListTupleListTupleTuple = __optional_move_base<
    tuple<TupleElementOfImplCorpusTypeListU8>,
    __optional_destruct_base<tuple<TupleElementOfImplCorpusTypeListU8>>,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseTupleVariantTupleListTupleVariantTuple =
    __optional_move_base<TupleBoolElementOfImplCorpusType, __optional_destruct_base<TupleBoolElementOfImplCorpusType>>;

pub type OptionalMoveBaseI32VectorTuple =
    __optional_move_base<tuple_2<VectorI32Allocator, i32>, OptionalDestructBaseI32VectorTuple>;

pub type OptionalMoveBaseUsizeTuple =
    __optional_move_base<TupleStringBasicStringUsize, __optional_destruct_base<TupleStringBasicStringUsize>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseDurationUniquePtr =
    __optional_move_base<UniquePtrDuration, __optional_destruct_base<UniquePtrDuration>>;

impl<T: Copy>
    __optional_move_base<unique_ptr<T, default_delete<T>>, __optional_destruct_base<unique_ptr<T, default_delete<T>>>>
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn destroy_6(this: *mut Self)
    where
        T: OperatorDelete,
    {
        OptionalCopyBaseFalse::<
            unique_ptr<T, default_delete<T>>,
            __optional_destruct_base<unique_ptr<T, default_delete<T>>>,
        >::destroy_6(
            this as *mut OptionalCopyBaseFalse<
                unique_ptr<T, default_delete<T>>,
                __optional_destruct_base<unique_ptr<T, default_delete<T>>>,
            >,
        );
    }
}

#[cfg(feature = "v8")]
pub type OptionalMoveBaseInstant = __optional_move_base<UniquePtrInstant, __optional_destruct_base<UniquePtrInstant>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseParsedDate =
    __optional_move_base<UniquePtrParsedDate, __optional_destruct_base<UniquePtrParsedDate>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseParsedDateTime =
    __optional_move_base<UniquePtrParsedDateTime, __optional_destruct_base<UniquePtrParsedDateTime>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseParsedZonedDateTime =
    __optional_move_base<UniquePtrParsedZonedDateTime, __optional_destruct_base<UniquePtrParsedZonedDateTime>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBasePlainDate =
    __optional_move_base<UniquePtrPlainDate, __optional_destruct_base<UniquePtrPlainDate>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBasePlainDateTime =
    __optional_move_base<UniquePtrPlainDateTime, __optional_destruct_base<UniquePtrPlainDateTime>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBasePlainMonthDay =
    __optional_move_base<UniquePtrPlainMonthDay, __optional_destruct_base<UniquePtrPlainMonthDay>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBasePlainTime =
    __optional_move_base<UniquePtrPlainTime, __optional_destruct_base<UniquePtrPlainTime>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBasePlainYearMonth =
    __optional_move_base<UniquePtrPlainYearMonth, __optional_destruct_base<UniquePtrPlainYearMonth>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseProvider =
    __optional_move_base<UniquePtrProvider, __optional_destruct_base<UniquePtrProvider>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseZonedDateTime =
    __optional_move_base<UniquePtrZonedDateTime, __optional_destruct_base<UniquePtrZonedDateTime>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseCopyableAnyVariantCopyableAny =
    __optional_move_base<VariantCopyableAny, __optional_destruct_base<VariantCopyableAny>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseCopyableAnyVariantCopyableAnyListTuple =
    __optional_move_base<VariantCopyableAnyListTuple, __optional_destruct_base<VariantCopyableAnyListTuple>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseElementOfImplCorpusTypeVariantI8U8 =
    __optional_move_base<VariantI8U8, __optional_destruct_base<VariantI8U8>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseElementOfImplCorpusTypeVariantI8U16 =
    __optional_move_base<VariantI8U16, __optional_destruct_base<VariantI8U16>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleListTupleVariant = __optional_move_base<
    VariantTupleVariantTupleVariantTupleListTuple,
    __optional_destruct_base<VariantTupleVariantTupleVariantTupleListTuple>,
>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseTypePtrVector =
    __optional_move_base<VectorTypePtrAllocator, __optional_destruct_base<VectorTypePtrAllocator>>;

impl<T: Copy> __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>> {
    #[inline]
    pub unsafe fn destroy_7(this: *mut Self) {
        OptionalCopyBaseFalse::<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>::destroy_7(
            this as *mut OptionalCopyBaseFalse<
                vector<T, allocator<T>>,
                __optional_destruct_base<vector<T, allocator<T>>>,
            >,
        );
    }
}

pub type OptionalMoveBaseF64Vector =
    __optional_move_base<VectorF64Allocator, __optional_destruct_base<VectorF64Allocator>>;

pub type OptionalMoveBaseF32Vector =
    __optional_move_base<VectorF32Allocator, __optional_destruct_base<VectorF32Allocator>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseRegexpDFAEdgeVector =
    __optional_move_base<VectorRegexpDFAEdgeAllocator, __optional_destruct_base<VectorRegexpDFAEdgeAllocator>>;

pub type OptionalMoveBaseI32Vector =
    __optional_move_base<VectorI32Allocator, __optional_destruct_base<VectorI32Allocator>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseFnPairVector =
    __optional_move_base<VectorFnPairAllocator_4, __optional_destruct_base<VectorFnPairAllocator_4>>;

pub type OptionalMoveBaseStringVector =
    __optional_move_base<VectorStringAllocator, __optional_destruct_base<VectorStringAllocator>>;

pub type OptionalMoveBaseU8Vector = __optional_move_base<VectorWasmType, __optional_destruct_base<VectorWasmType>>;

pub type OptionalMoveBaseU32Vector =
    __optional_move_base<VectorU32Allocator, __optional_destruct_base<VectorU32Allocator>>;

pub type OptionalMoveBaseUsizeVector_2 = __optional_move_base<
    VectorElementOfImplCorpusTypeAllocator,
    __optional_destruct_base<VectorElementOfImplCorpusTypeAllocator>,
>;

pub type OptionalMoveBaseU16Vector =
    __optional_move_base<VectorU16Allocator, __optional_destruct_base<VectorU16Allocator>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseTypeConstraint =
    __optional_move_base<VectorTypeConstraint, __optional_destruct_base<VectorTypeConstraint>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseTypeExpressionPtrVector =
    __optional_move_base<VectorTypeExpression, __optional_destruct_base<VectorTypeExpression>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseNativeModule =
    __optional_move_base<weak_ptr<NativeModule>, __optional_destruct_base<weak_ptr<NativeModule>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseOwnedRelativeTo =
    __optional_move_base<OwnedRelativeTo, __optional_destruct_base<OwnedRelativeTo>>;

#[cfg(feature = "cctest")]
pub type OptionalMoveBaseBackupIncumbentScope =
    __optional_move_base<BackupIncumbentScope, __optional_destruct_base<BackupIncumbentScope>>;

#[cfg(feature = "shell")]
pub type OptionalMoveBaseContextScope = __optional_move_base<ContextScope, __optional_destruct_base<ContextScope>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseIsolateWrapper =
    __optional_move_base<IsolateWrapper, __optional_destruct_base<IsolateWrapper>>;

#[cfg(feature = "testing")]
pub type OptionalMoveBaseLocker = __optional_move_base<Locker, __optional_destruct_base<Locker>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseMicrotasksScope =
    __optional_move_base<MicrotasksScope, __optional_destruct_base<MicrotasksScope>>;

#[cfg(feature = "shell")]
pub type OptionalMoveBaseSharedValueConveyor =
    __optional_move_base<SharedValueConveyor, __optional_destruct_base<SharedValueConveyor>>;

#[cfg(feature = "shell")]
pub type OptionalMoveBaseUtf8Value = __optional_move_base<Utf8Value, __optional_destruct_base<Utf8Value>>;

#[cfg(feature = "cctest")]
pub type OptionalMoveBaseTryCatch = __optional_move_base<TryCatch, __optional_destruct_base<TryCatch>>;

pub type OptionalMoveBaseMutexGuard =
    __optional_move_base<LockGuard<Mutex>, __optional_destruct_base<LockGuard<Mutex>>>;

pub type OptionalMoveBaseRecursiveMutexGuard =
    __optional_move_base<LockGuard<RecursiveMutex>, __optional_destruct_base<LockGuard<RecursiveMutex>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseValueNodePtrSmallVector =
    __optional_move_base<SmallVector<*mut ValueNode, 8>, OptionalDestructBaseValueNode>;

pub type OptionalMoveBaseI8UniqueArray =
    __optional_move_base<UniqueArray<i8>, __optional_destruct_base<UniqueArray<i8>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseSideEffectCheckScope =
    __optional_move_base<SideEffectCheckScope, __optional_destruct_base<SideEffectCheckScope>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseSweepingOnMutatorThreadForGlobalHandlesScope = __optional_move_base<
    SweepingOnMutatorThreadForGlobalHandlesScope,
    __optional_destruct_base<SweepingOnMutatorThreadForGlobalHandlesScope>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseWeakProcessingForGlobalHandlesScope = __optional_move_base<
    WeakProcessingForGlobalHandlesScope,
    __optional_destruct_base<WeakProcessingForGlobalHandlesScope>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseAllocationCounter =
    __optional_move_base<AllocationCounter, __optional_destruct_base<AllocationCounter>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseAllowReindexScope =
    __optional_move_base<AllowReindexScope, __optional_destruct_base<AllowReindexScope>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseBitVector = __optional_move_base<BitVector, OptionalDestructBaseTrue<BitVector>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseHeritageParsingScope =
    __optional_move_base<HeritageParsingScope, __optional_destruct_base<HeritageParsingScope>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseCompactionSpace =
    __optional_move_base<CompactionSpace, __optional_destruct_base<CompactionSpace>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseCppGCManagedPtr =
    __optional_move_base<CppGCManagedPtr<NativeModule>, __optional_destruct_base<CppGCManagedPtr<NativeModule>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseCpuFeatureScope =
    __optional_move_base<CpuFeatureScope, __optional_destruct_base<CpuFeatureScope>>;

#[cfg(feature = "testing")]
pub type OptionalMoveBaseJSFunctionDirectHandleVector =
    __optional_move_base<DirectHandleVector<JSFunction>, __optional_destruct_base<DirectHandleVector<JSFunction>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseDisableTemporaryObjectTracking =
    __optional_move_base<DisableTemporaryObjectTracking, __optional_destruct_base<DisableTemporaryObjectTracking>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseDisallowJavascriptExecution =
    __optional_move_base<DisallowJavascriptExecution, __optional_destruct_base<DisallowJavascriptExecution>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseDisallowSideEffectsInInterruptHandler = __optional_move_base<
    DisallowSideEffectsInInterruptHandler,
    __optional_destruct_base<DisallowSideEffectsInInterruptHandler>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseEmbedderStackStateScope =
    __optional_move_base<EmbedderStackStateScope, __optional_destruct_base<EmbedderStackStateScope>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseU16FastJsonStringifier =
    __optional_move_base<FastJsonStringifier<u16>, __optional_destruct_base<FastJsonStringifier<u16>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseGlobalSafepointScope =
    __optional_move_base<GlobalSafepointScope, __optional_destruct_base<GlobalSafepointScope>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseHandleScope = __optional_move_base<HandleScope, __optional_destruct_base<HandleScope>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseIgnoreLocalGCRequests =
    __optional_move_base<IgnoreLocalGCRequests, __optional_destruct_base<IgnoreLocalGCRequests>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseExceptionScope =
    __optional_move_base<ExceptionScope, __optional_destruct_base<ExceptionScope>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseIsolateSafepointScope =
    __optional_move_base<IsolateSafepointScope, __optional_destruct_base<IsolateSafepointScope>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseLinearAreaOriginalData =
    __optional_move_base<LinearAreaOriginalData, __optional_destruct_base<LinearAreaOriginalData>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseMainAllocator = __optional_move_base<MainAllocator, __optional_destruct_base<MainAllocator>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseMarkingWorklistsLocal =
    __optional_move_base<MarkingWorklistsLocal, __optional_destruct_base<MarkingWorklistsLocal>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseMemoryChunkAllocationResult =
    __optional_move_base<MemoryChunkAllocationResult, __optional_destruct_base<MemoryChunkAllocationResult>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBasePooledVirtualMemory =
    __optional_move_base<PooledVirtualMemory, __optional_destruct_base<PooledVirtualMemory>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseOFStream = __optional_move_base<OFStream, __optional_destruct_base<OFStream>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseOptionalTimedHistogramScope =
    __optional_move_base<OptionalTimedHistogramScope, __optional_destruct_base<OptionalTimedHistogramScope>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseParkedMutexGuard =
    __optional_move_base<ParkedMutexGuard, __optional_destruct_base<ParkedMutexGuard>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseBlockStateFalse =
    __optional_move_base<ParserBaseBlockState<Parser>, __optional_destruct_base<ParserBaseBlockState<Parser>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseBlockStateFalse_2 =
    __optional_move_base<ParserBaseBlockState<PreParser>, __optional_destruct_base<ParserBaseBlockState<PreParser>>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBasePersistentHandlesScope =
    __optional_move_base<PersistentHandlesScope, __optional_destruct_base<PersistentHandlesScope>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBasePooledPage = __optional_move_base<PooledPage, __optional_destruct_base<PooledPage>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseProfilingMigrationObserver =
    __optional_move_base<ProfilingMigrationObserver, __optional_destruct_base<ProfilingMigrationObserver>>;

pub type OptionalMoveBaseRwxMemoryWriteScope =
    __optional_move_base<RwxMemoryWriteScope, __optional_destruct_base<RwxMemoryWriteScope>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseSafepointScope =
    __optional_move_base<SafepointScope, __optional_destruct_base<SafepointScope>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseSetCurrentIsolateScope =
    __optional_move_base<SetCurrentIsolateScope, __optional_destruct_base<SetCurrentIsolateScope>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseSharedObjectConditionalSafePublishGuard = __optional_move_base<
    SharedObjectConditionalSafePublishGuard,
    __optional_destruct_base<SharedObjectConditionalSafePublishGuard>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseStdoutStream = __optional_move_base<StdoutStream, __optional_destruct_base<StdoutStream>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseFlatContent = __optional_move_base<FlatContent, __optional_destruct_base<FlatContent>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseSuppressDebug = __optional_move_base<SuppressDebug, __optional_destruct_base<SuppressDebug>>;

pub type OptionalMoveBaseJitPageReference =
    __optional_move_base<JitPageReference, __optional_destruct_base<JitPageReference>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseTimedHistogramScope =
    __optional_move_base<TimedHistogramScope, __optional_destruct_base<TimedHistogramScope>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseUnparkedScope = __optional_move_base<UnparkedScope, __optional_destruct_base<UnparkedScope>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseVMStateGC =
    __optional_move_base<VMState<{ StateTag::GC as u16 }>, __optional_destruct_base<VMState<{ StateTag::GC as u16 }>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseVMStateLOGGING = __optional_move_base<
    VMState<{ StateTag::LOGGING as u16 }>,
    __optional_destruct_base<VMState<{ StateTag::LOGGING as u16 }>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseVirtualMemory = __optional_move_base<VirtualMemory, __optional_destruct_base<VirtualMemory>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseZone = __optional_move_base<Zone, __optional_destruct_base<Zone>>;

#[cfg(feature = "v8")]
impl OptionalMoveBaseZone {
    #[inline]
    pub unsafe fn construct_with_in_place_t_accounting_allocator<const N: usize>(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut AccountingAllocator,
        p3: *const [i8; N],
    ) {
        OptionalCopyBaseZone::construct_with_in_place_t_accounting_allocator::<N>(
            this as *mut OptionalCopyBaseZone,
            p1,
            p2,
            p3,
        );
    }
}

#[cfg(feature = "v8")]
pub type OptionalMoveBaseBoolZoneList = __optional_move_base<ZoneList<bool>, OptionalDestructBaseTrue<ZoneList<bool>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseU8VectorZoneList =
    __optional_move_base<ZoneList<Vector<u8>>, OptionalDestructBaseU8VectorZoneList>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseU16VectorZoneList = __optional_move_base<ZoneList<Vector<u16>>, OptionalDestructBaseU16>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseI32ZoneMap = __optional_move_base<ZoneMapLess<i32, i32>, OptionalDestructBaseI32ZoneMap>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseVariablePairZoneVector =
    __optional_move_base<ZoneVectorVariable, __optional_destruct_base<ZoneVectorVariable>>;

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
pub type OptionalMoveBaseBoolZoneVectorZoneVector =
    __optional_move_base<ZoneVector<ZoneVector<bool>>, OptionalDestructBaseBoolZoneVectorZoneVector>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseBytecodeOffsetIterator =
    __optional_move_base<BytecodeOffsetIterator, __optional_destruct_base<BytecodeOffsetIterator>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseTFDataAndPipeline =
    __optional_move_base<TFDataAndPipeline, __optional_destruct_base<TFDataAndPipeline>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseElementAccessInfo =
    __optional_move_base<ElementAccessInfo, __optional_destruct_base<ElementAccessInfo>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseNodeOriginTable =
    __optional_move_base<NodeOriginTable, __optional_destruct_base<NodeOriginTable>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBasePipelineState = __optional_move_base<PipelineState, __optional_destruct_base<PipelineState>>;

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
pub type OptionalMoveBaseMemoryAnalyzer =
    __optional_move_base<MemoryAnalyzer, __optional_destruct_base<MemoryAnalyzer>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBasePipelineData = __optional_move_base<PipelineData, __optional_destruct_base<PipelineData>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseUseMap = __optional_move_base<UseMap, __optional_destruct_base<UseMap>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseCodegenComponent =
    __optional_move_base<CodegenComponent, __optional_destruct_base<CodegenComponent>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseGraphComponent =
    __optional_move_base<GraphComponent, __optional_destruct_base<GraphComponent>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseInstructionComponent =
    __optional_move_base<InstructionComponent, __optional_destruct_base<InstructionComponent>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseRegisterComponent =
    __optional_move_base<RegisterComponent, __optional_destruct_base<RegisterComponent>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseContextScope_2 =
    __optional_move_base<BytecodeGeneratorContextScope, __optional_destruct_base<BytecodeGeneratorContextScope>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseCurrentScope =
    __optional_move_base<BytecodeGeneratorCurrentScope, __optional_destruct_base<BytecodeGeneratorCurrentScope>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseHoleCheckElisionScope =
    __optional_move_base<HoleCheckElisionScope, __optional_destruct_base<HoleCheckElisionScope>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseBasicBlockRef = __optional_move_base<BasicBlockRef, OptionalDestructBaseTrue<BasicBlockRef>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseMaglevGraphLabellerScope =
    __optional_move_base<MaglevGraphLabellerScope, __optional_destruct_base<MaglevGraphLabellerScope>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseLoopInfo =
    __optional_move_base<MaglevLoopPeelerLoopInfo, __optional_destruct_base<MaglevLoopPeelerLoopInfo>>;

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
    OptionalDestructBaseSubgraphBaseLabel,
>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseAnnotationParameter =
    __optional_move_base<AnnotationParameter, __optional_destruct_base<AnnotationParameter>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseLocalLabelBinding =
    __optional_move_base<Binding<LocalLabel>, __optional_destruct_base<Binding<LocalLabel>>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseBitField = __optional_move_base<BitField, __optional_destruct_base<BitField>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseCfgAssembler = __optional_move_base<CfgAssembler, __optional_destruct_base<CfgAssembler>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseImplicitParameters =
    __optional_move_base<ImplicitParameters, __optional_destruct_base<ImplicitParameters>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseLocationReference =
    __optional_move_base<LocationReference, __optional_destruct_base<LocationReference>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseNameAndType = __optional_move_base<NameAndType, __optional_destruct_base<NameAndType>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseParseResult = __optional_move_base<ParseResult, __optional_destruct_base<ParseResult>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseSourceFileMap = __optional_move_base<SourceFileMap, __optional_destruct_base<SourceFileMap>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseGenericTypeSpecializationKey =
    __optional_move_base<SpecializationKey<GenericType>, __optional_destruct_base<SpecializationKey<GenericType>>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseTypePtrStack =
    __optional_move_base<Stack<*const types::Type>, __optional_destruct_base<Stack<*const types::Type>>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseStringStack = __optional_move_base<Stack<basic_string<i8>>, OptionalDestructBaseStringStack>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseDefinitionLocationStack =
    __optional_move_base<Stack<DefinitionLocation>, __optional_destruct_base<Stack<DefinitionLocation>>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseTorqueMessage = __optional_move_base<TorqueMessage, __optional_destruct_base<TorqueMessage>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseVisitResult = __optional_move_base<VisitResult, __optional_destruct_base<VisitResult>>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveBaseIncludeGuardScope =
    __optional_move_base<IncludeGuardScope, __optional_destruct_base<IncludeGuardScope>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseCompileLazyTimingScope =
    __optional_move_base<CompileLazyTimingScope, __optional_destruct_base<CompileLazyTimingScope>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseTraceFunctionExit =
    __optional_move_base<TraceFunctionExit, __optional_destruct_base<TraceFunctionExit>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveBaseCodeSpaceWriteScope =
    __optional_move_base<CodeSpaceWriteScope, __optional_destruct_base<CodeSpaceWriteScope>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseCompilationEnv =
    __optional_move_base<CompilationEnv, __optional_destruct_base<CompilationEnv>>;

#[cfg(feature = "testing")]
pub type OptionalMoveBaseWasmCompilationResult =
    __optional_move_base<WasmCompilationResult, __optional_destruct_base<WasmCompilationResult>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseGeneratorRecursionScope =
    __optional_move_base<GeneratorRecursionScope, __optional_destruct_base<GeneratorRecursionScope>>;

#[cfg(feature = "testing")]
pub type OptionalMoveBaseExecutionResult =
    __optional_move_base<ExecutionResult, __optional_destruct_base<ExecutionResult>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseString16 = __optional_move_base<String16, __optional_destruct_base<String16>>;

#[cfg(feature = "v8")]
pub type OptionalMoveBaseBinary = __optional_move_base<Binary, __optional_destruct_base<Binary>>;

impl<_Tp: Copy> Destroy for __optional_move_base<_Tp, __optional_destruct_base<_Tp>>
where
    _Tp: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { __optional_move_base::<_Tp, __optional_destruct_base<_Tp>>::destroy(this) }
}

impl<U: Copy, _Tp: Copy, T: Copy, V: Copy, const N: usize> Construct_5<U, V, N> for __optional_move_base<_Tp, T>
where
    T: Construct_3<U, V, N>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: in_place_t, p2: U) {
        __optional_move_base::<_Tp, T>::construct_with_in_place_t::<U, V, N>(this, p1, p2)
    }
}

impl<T: Copy, _Tp: Copy, U: Copy> New_3<T, U> for __optional_move_base<_Tp, __optional_destruct_base<_Tp>>
where
    _Tp: modules_fuzztest::New<T, false, (), (), (), false>,
{
    #[inline(always)]
    unsafe fn new(p1: in_place_t, p2: T) -> Self {
        __optional_move_base::<_Tp, __optional_destruct_base<_Tp>>::with_in_place_t::<T, U>(p1, p2)
    }
}

#[cfg(feature = "unittests")]
impl Construct_5<*mut VariantTupleListTupleVariantTupleListTuple, (), 0> for OptionalMoveBaseList {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: in_place_t, p2: *mut VariantTupleListTupleVariantTupleListTuple) {
        OptionalMoveBaseList::construct_tuple_variant_tuple_list_tuple_variant_move(this, p1, p2)
    }
}

#[cfg(feature = "unittests")]
impl Destroy for OptionalMoveBaseList {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { OptionalMoveBaseList::destroy(this) }
}

impl rt::Destroy for OptionalMoveBaseStringBasicString {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalMoveBaseStringBasicString) { OptionalMoveBaseStringBasicString::destroy(this) }
}

impl<_Tp: Copy, T: Copy> New for __optional_move_base<_Tp, T>
where
    T: New_2,
{
    #[inline(always)]
    unsafe fn new() -> Self { __optional_move_base::<_Tp, T>::new() }
}

#[cfg(feature = "unittests")]
impl New for OptionalMoveBaseList {
    #[inline(always)]
    unsafe fn new() -> Self { OptionalMoveBaseList::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base<_Tp> {
    pub base: OptionalMoveBaseTrue<_Tp, __optional_copy_base<_Tp>>,
}

impl<_Tp: Copy> __optional_copy_assign_base<_Tp> {
    #[inline]
    pub unsafe fn with_in_place_t_and_<T: Copy>(p1: in_place_t, p2: _Tp) -> Self {
        Self { base: OptionalMoveBaseTrue::<_Tp, __optional_copy_base<_Tp>>::with_in_place_t_and_::<T>(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: OptionalMoveBaseTrue::<_Tp, __optional_copy_base<_Tp>>::new() } }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        OptionalMoveBaseTrue::<_Tp, __optional_copy_base<_Tp>>::assign_move(
            this as *mut OptionalMoveBaseTrue<_Tp, __optional_copy_base<_Tp>>,
            p1 as *mut OptionalMoveBaseTrue<_Tp, __optional_copy_base<_Tp>>,
        );
        this
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        OptionalMoveBaseTrue::<_Tp, __optional_copy_base<_Tp>>::construct(
            this as *mut OptionalMoveBaseTrue<_Tp, __optional_copy_base<_Tp>>,
        );
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self {
        OptionalMoveBaseTrue::<_Tp, __optional_copy_base<_Tp>>::assign(
            this as *mut OptionalMoveBaseTrue<_Tp, __optional_copy_base<_Tp>>,
            p1 as *const OptionalMoveBaseTrue<_Tp, __optional_copy_base<_Tp>>,
        );
        this
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__2(p1: in_place_t, p2: *const _Tp) -> Self {
        Self { base: OptionalMoveBaseTrue::<_Tp, __optional_copy_base<_Tp>>::with_in_place_t_and__2(p1, p2) }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn with_in_place_t_and__3<T: Copy>(p1: in_place_t, p2: T) -> Self
    where
        _Tp: maybe_handles::New<T>,
    {
        Self { base: OptionalMoveBaseTrue::<_Tp, __optional_copy_base<_Tp>>::with_in_place_t_and__4::<T>(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__4(p1: in_place_t, p2: *mut _Tp) -> Self {
        Self { base: OptionalMoveBaseTrue::<_Tp, __optional_copy_base<_Tp>>::with_in_place_t_and__3(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__6<T: Copy, U: Copy>(p1: in_place_t, p2: T) -> Self
    where
        _Tp: v8_local_handle::New<T, U>,
    {
        Self { base: OptionalMoveBaseTrue::<_Tp, __optional_copy_base<_Tp>>::with_in_place_t_and__6::<T, U>(p1, p2) }
    }
}

impl __optional_copy_assign_base<i32> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: OptionalMoveBaseUCollationResult::new_2() } }
}

impl __optional_copy_assign_base<i8> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: OptionalMoveBaseI8::new_2() } }
}

impl<T: Copy> __optional_copy_assign_base<*const T> {
    #[inline]
    pub unsafe fn new_3() -> Self {
        Self { base: OptionalMoveBaseTrue::<*const T, __optional_copy_base<*const T>>::new_3() }
    }
}

impl<T: Copy> __optional_copy_assign_base<*mut T> {
    #[inline]
    pub unsafe fn new_4() -> Self {
        Self { base: OptionalMoveBaseTrue::<*mut T, __optional_copy_base<*mut T>>::new_4() }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__ptr_move<U: Copy>(p1: in_place_t, p2: *mut U) -> Self {
        Self {
            base: OptionalMoveBaseTrue::<*mut T, __optional_copy_base<*mut T>>::with_in_place_t_and__ptr_move::<U>(
                p1, p2,
            ),
        }
    }
}

impl __optional_copy_assign_base<usize> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: OptionalMoveBaseElementOfImplCorpusType::new_2() } }

    #[inline]
    pub unsafe fn with_in_place_t_and__5(p1: in_place_t, p2: i32) -> Self {
        Self { base: OptionalMoveBaseElementOfImplCorpusType::with_in_place_t_and__5(p1, p2) }
    }
}

pub type OptionalCopyAssignBaseI32Array = __optional_copy_assign_base<array<i32, 4>>;

pub type OptionalCopyAssignBaseU8Array = __optional_copy_assign_base<array<u8, 16>>;

pub type OptionalCopyAssignBaseStringView = __optional_copy_assign_base<basic_string_view<i8, CharTraitsI8>>;

impl OptionalCopyAssignBaseStringView {
    #[inline]
    pub unsafe fn with_in_place_t_and__i8<const N: usize>(p1: in_place_t, p2: *const [i8; N]) -> Self {
        Self { base: OptionalMoveBaseStringView::with_in_place_t_and__i8::<N>(p1, p2) }
    }
}

impl __optional_copy_assign_base<u32> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: OptionalMoveBaseUnitValue::new_2() } }
}

impl __optional_copy_assign_base<u8> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: OptionalMoveBaseU8::new_2() } }
}

impl __optional_copy_assign_base<u16> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: OptionalMoveBaseU16::new_2() } }
}

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseJSRegExpFlag = __optional_copy_assign_base<Flags<JSRegExpFlag, u32>>;

impl __optional_copy_assign_base<MemoryRegion> {
    #[inline]
    pub unsafe fn construct_with_in_place_t(this: *mut Self, p1: in_place_t, p2: *mut MemoryRegion) {
        OptionalMoveBaseMemoryRegion_2::construct_with_in_place_t(this as *mut OptionalMoveBaseMemoryRegion_2, p1, p2);
    }
}

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseJSDispatchHandle =
    __optional_copy_assign_base<StrongAlias<JSDispatchHandleAliasTag, u32>>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseResizableFlag = __optional_copy_assign_base<StrongAlias<ResizableFlagTag, bool>>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseAllowHandleDereference = __optional_copy_assign_base<
    PerThreadAssertScopeEmpty_2<true, { PerThreadAssertType::HANDLE_DEREFERENCE_ASSERT as u32 }>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseFreelistHead =
    __optional_copy_assign_base<FreelistHead<CppHeapPointerTableEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseFreelistHead_2 =
    __optional_copy_assign_base<FreelistHead<ExternalPointerTableEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseFreelistHead_3 = __optional_copy_assign_base<FreelistHead<JSDispatchEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseFreelistHead_4 =
    __optional_copy_assign_base<FreelistHead<TrustedPointerTableEntry, 67108864>>;

#[cfg(feature = "v8")]
impl __optional_copy_assign_base<TNode<JSReceiver>> {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn with_in_place_t_and_checked_node_move<T: Copy>(
        p1: in_place_t,
        p2: *mut CodeAssemblerCheckedNode<T, true>,
    ) -> Self {
        Self { base: OptionalMoveBaseJSReceiver::with_in_place_t_and_checked_node_move::<T>(p1, p2) }
    }
}

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseSmi = __optional_copy_assign_base<TaggedUnion<UnionSwissNameDictionary, TaggedObject>>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseKnownCondition = __optional_copy_assign_base<
    KnownCondition<EmitProjectionReducer<ValueNumberingReducerLoopStackCheckElisionReducerLateLoadEliminationReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseKnownCondition_2 = __optional_copy_assign_base<
    KnownCondition<EmitProjectionReducer<ValueNumberingReducerMachineOptimizationReducerBranchEliminationReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseKnownCondition_3 =
    __optional_copy_assign_base<KnownCondition<LateLoadEliminationReducer_2<WasmCodeCoverageReducer>>>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseKnownCondition_4 = __optional_copy_assign_base<
    KnownCondition<MachineOptimizationReducer<EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseSnapshotTableSnapshot =
    __optional_copy_assign_base<SnapshotTableSnapshot<OpIndex, VariableData>>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseSnapshotTableSnapshot_2 =
    __optional_copy_assign_base<SnapshotTableSnapshot<StoreObservability, MaybeRedundantStoresKeyData>>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseBoolSnapshotTableKey = __optional_copy_assign_base<SnapshotTableKey<bool, NoKeyData>>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseTypeSnapshotTableKey = __optional_copy_assign_base<SnapshotTableKey<Type, NoKeyData>>;

#[cfg(feature = "v8")]
impl __optional_copy_assign_base<Type> {
    #[inline]
    pub unsafe fn with_in_place_t_and__move<const N: usize>(p1: in_place_t, p2: *mut WordType<N>) -> Self {
        Self { base: OptionalMoveBaseType_3::with_in_place_t_and__move::<N>(p1, p2) }
    }
}

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseWord32 = __optional_copy_assign_base<V<WordWithBits<32>>>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseSubgraphBaseVariable =
    __optional_copy_assign_base<SubgraphBaseVariable<MaglevSubGraphBuilder, MaglevGraphBuilder>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalCopyAssignBaseFalse<_Tp, T> {
    pub base: T,
    pub _of: std::marker::PhantomData<_Tp>,
}

impl<_Tp: Copy> OptionalCopyAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>> {
    #[inline]
    pub unsafe fn construct_with_in_place_t_in_place_t_ref(this: *mut Self, p1: in_place_t, p2: *mut _Tp)
    where
        _Tp: ConstructCopy<*const _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        __optional_move_base::<_Tp, __optional_destruct_base<_Tp>>::construct_with_in_place_t_ref(
            this as *mut __optional_move_base<_Tp, __optional_destruct_base<_Tp>>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn with_in_place_t_in_place_t_ref(p1: in_place_t, p2: *mut _Tp) -> Self
    where
        _Tp: modules_fuzztest::New<*const _Tp, false, (), (), (), false>,
    {
        Self {
            base: __optional_move_base::<_Tp, __optional_destruct_base<_Tp>>::with_in_place_t_in_place_t(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn construct_with_in_place_t_in_place_t<T: Copy>(this: *mut Self, p1: in_place_t, p2: *mut T)
    where
        _Tp: Construct_13<T>,
    {
        __optional_move_base::<_Tp, __optional_destruct_base<_Tp>>::construct_with_in_place_t_2::<T>(
            this as *mut __optional_move_base<_Tp, __optional_destruct_base<_Tp>>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn destroy_8(this: *mut Self) {
        __optional_move_base::<_Tp, __optional_destruct_base<_Tp>>::destroy_8(
            this as *mut __optional_move_base<_Tp, __optional_destruct_base<_Tp>>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        __optional_move_base::<_Tp, __optional_destruct_base<_Tp>>::construct(
            this as *mut __optional_move_base<_Tp, __optional_destruct_base<_Tp>>,
        );
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self)
    where
        __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>:
            ConstructFrom<_Tp, *const OptionalCopyBaseFalse<_Tp, __optional_destruct_base<_Tp>>>,
    {
        __optional_move_base::<_Tp, __optional_destruct_base<_Tp>>::construct_copy(
            this as *mut __optional_move_base<_Tp, __optional_destruct_base<_Tp>>,
            p1 as *const __optional_move_base<_Tp, __optional_destruct_base<_Tp>>,
        );
    }

    #[inline]
    pub unsafe fn construct_copy_optional_copy_assign_base(this: *mut Self, p1: *const Self)
    where
        _Tp: ConstructCopy<*const _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        __optional_move_base::<_Tp, __optional_destruct_base<_Tp>>::construct_copy_optional_move_base(
            this as *mut __optional_move_base<_Tp, __optional_destruct_base<_Tp>>,
            p1 as *const __optional_move_base<_Tp, __optional_destruct_base<_Tp>>,
        );
    }

    #[inline]
    pub unsafe fn construct_move_optional_copy_assign_base_move(this: *mut Self, p1: *mut Self)
    where
        _Tp: ConstructCopy<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        __optional_move_base::<_Tp, __optional_destruct_base<_Tp>>::construct_move_optional_move_base_move(
            this as *mut __optional_move_base<_Tp, __optional_destruct_base<_Tp>>,
            p1 as *mut __optional_move_base<_Tp, __optional_destruct_base<_Tp>>,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self)
    where
        _Tp: modules_fuzztest::New<*mut _Tp, false, (), (), (), false>,
    {
        __optional_move_base::<_Tp, __optional_destruct_base<_Tp>>::construct_move(
            this as *mut __optional_move_base<_Tp, __optional_destruct_base<_Tp>>,
            p1 as *mut __optional_move_base<_Tp, __optional_destruct_base<_Tp>>,
        );
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn construct_move_optional_copy_assign_base_move_2(this: *mut Self, p1: *mut Self)
    where
        _Tp: modules_fuzztest::New<*mut _Tp, false, (), (), (), false>,
    {
        __optional_move_base::<_Tp, __optional_destruct_base<_Tp>>::construct_move_optional_move_base_move_2(
            this as *mut __optional_move_base<_Tp, __optional_destruct_base<_Tp>>,
            p1 as *mut __optional_move_base<_Tp, __optional_destruct_base<_Tp>>,
        );
    }

    #[inline]
    pub unsafe fn construct_move_optional_copy_assign_base_move_3(this: *mut Self, p1: *mut Self)
    where
        _Tp: ConstructCopy<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        __optional_move_base::<_Tp, __optional_destruct_base<_Tp>>::construct_move_optional_move_base_move_3(
            this as *mut __optional_move_base<_Tp, __optional_destruct_base<_Tp>>,
            p1 as *mut __optional_move_base<_Tp, __optional_destruct_base<_Tp>>,
        );
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn construct_move_optional_copy_assign_base_move_4(this: *mut Self, p1: *mut Self)
    where
        _Tp: ConstructCopy<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        __optional_move_base::<_Tp, __optional_destruct_base<_Tp>>::construct_move_optional_move_base_move_4(
            this as *mut __optional_move_base<_Tp, __optional_destruct_base<_Tp>>,
            p1 as *mut __optional_move_base<_Tp, __optional_destruct_base<_Tp>>,
        );
    }
}

impl<_Tp: Copy, T: Copy> OptionalCopyAssignBaseFalse<_Tp, T> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        T: Destroy,
    {
        <T as Destroy>::destroy(this as *mut T);
    }

    #[inline]
    pub unsafe fn construct_with_in_place_t<U: Copy, V: Copy, const N: usize>(this: *mut Self, p1: in_place_t, p2: U)
    where
        T: Construct_5<U, V, N>,
    {
        <T as Construct_5<U, V, N>>::construct(this as *mut T, p1, p2);
    }

    #[inline]
    pub unsafe fn with_in_place_t<U: Copy, V: Copy>(p1: in_place_t, p2: U) -> Self
    where
        T: New_3<U, V>,
    {
        Self { base: <T as New_3<U, V>>::new(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new() -> Self
    where
        T: New,
    {
        Self { base: <T as New>::new(), _of: std::marker::PhantomData }
    }
}

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseInternalScope = OptionalCopyAssignBaseFalse<
    StatsCollectorInternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>,
    OptionalMoveBaseInternalScope,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseStringDictionaryEntry =
    OptionalCopyAssignBaseFalse<DictionaryEntry<basic_string<i8>>, OptionalMoveBaseStringDictionaryEntry>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseI32VectorDictionaryEntry =
    OptionalCopyAssignBaseFalse<DictionaryEntry<VectorI32Allocator>, OptionalMoveBaseI32VectorDictionaryEntry>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseU8VectorDictionaryEntry =
    OptionalCopyAssignBaseFalse<DictionaryEntry<VectorWasmType>, OptionalMoveBaseU8VectorDictionaryEntry>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseU16VectorDictionaryEntry =
    OptionalCopyAssignBaseFalse<DictionaryEntry<VectorU16Allocator>, OptionalMoveBaseU16VectorDictionaryEntry>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseFn =
    OptionalCopyAssignBaseFalse<function<*mut VectorStringMapAllocator>, OptionalMoveBaseFnFunction>;

pub type OptionalCopyAssignBaseFn_2 =
    OptionalCopyAssignBaseFalse<function<*mut VectorI32SetAllocator>, OptionalMoveBaseFnFunction_2>;

pub type OptionalCopyAssignBaseFn_3 =
    OptionalCopyAssignBaseFalse<function<*mut VectorStringAllocator>, OptionalMoveBaseFnFunction_3>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseFn_4 =
    OptionalCopyAssignBaseFalse<function<*mut VectorValueVectorAllocator>, OptionalMoveBaseFnFunction_4>;

pub type OptionalCopyAssignBaseFn_5 =
    OptionalCopyAssignBaseFalse<function<*mut VectorI32VectorAllocator>, OptionalMoveBaseFnFunction_5>;

pub type OptionalCopyAssignBaseFn_6 =
    OptionalCopyAssignBaseFalse<function<*mut VectorU8VectorAllocator>, OptionalMoveBaseFnFunction_6>;

pub type OptionalCopyAssignBaseFn_7 =
    OptionalCopyAssignBaseFalse<function<*mut VectorU16VectorAllocator>, OptionalMoveBaseFnFunction_7>;

pub type OptionalCopyAssignBaseFn_8 =
    OptionalCopyAssignBaseFalse<function<*mut VectorDriverActionSpecVectorAllocator>, OptionalMoveBaseFnFunction_8>;

pub type OptionalCopyAssignBaseFn_9 =
    OptionalCopyAssignBaseFalse<function<*mut VectorEdgeSpecVectorAllocator>, OptionalMoveBaseFnFunction_9>;

pub type OptionalCopyAssignBaseFn_10 =
    OptionalCopyAssignBaseFalse<function<*mut VectorSourceModuleSpecVectorAllocator>, OptionalMoveBaseFnFunction_10>;

pub type OptionalCopyAssignBaseFn_11 =
    OptionalCopyAssignBaseFalse<function<*mut VectorStmtSpecVectorAllocator>, OptionalMoveBaseFnFunction_11>;

pub type OptionalCopyAssignBaseFn_12 =
    OptionalCopyAssignBaseFalse<function<*mut VectorSyntheticModuleKindVectorAllocator>, OptionalMoveBaseFnFunction_12>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseFn_13 =
    OptionalCopyAssignBaseFalse<function<*mut VectorFuzzBinopOpVectorAllocator>, OptionalMoveBaseFnFunction_13>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseFn_14 =
    OptionalCopyAssignBaseFalse<function<*mut VectorFieldTypeVectorAllocator>, OptionalMoveBaseFnFunction_14>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseFn_15 =
    OptionalCopyAssignBaseFalse<function<*mut VectorModuleVectorAllocator>, OptionalMoveBaseFnFunction_15>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseFn_16 =
    OptionalCopyAssignBaseFalse<function<*mut VectorRecursionGroupVectorAllocator>, OptionalMoveBaseFnFunction_16>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseFn_17 =
    OptionalCopyAssignBaseFalse<function<*mut VectorSubTypeVectorAllocator>, OptionalMoveBaseFnFunction_17>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseFn_18 =
    OptionalCopyAssignBaseFalse<function<*mut VectorValTypeVectorAllocator>, OptionalMoveBaseFnFunction_18>;

#[cfg(feature = "torque_base")]
pub type OptionalCopyAssignBaseFn_19 =
    OptionalCopyAssignBaseFalse<function<*mut LocationReference>, OptionalMoveBaseFnFunction_19>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseFn_20 =
    OptionalCopyAssignBaseFalse<function<*const __policy_storage, *mut Node>, OptionalMoveBaseFnFunction_21>;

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

pub type OptionalCopyAssignBaseI32Pair = OptionalCopyAssignBaseFalse<pair<i32, i32>, OptionalMoveBaseI32Pair>;

pub type OptionalCopyAssignBaseU32Pair = OptionalCopyAssignBaseFalse<pair<u32, u32>, OptionalMoveBaseU32Pair>;

pub type OptionalCopyAssignBaseUsize = OptionalCopyAssignBaseFalse<pair<usize, usize>, OptionalMoveBaseUsizePair>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseMaybeObjectHandle =
    OptionalCopyAssignBaseFalse<pair<MaybeObjectHandle, MaybeObjectHandle>, OptionalMoveBaseMaybeObjectHandle>;

pub type OptionalCopyAssignBaseJitPageReference =
    OptionalCopyAssignBaseFalse<pair<JitPageReference, JitPageReference>, OptionalMoveBaseJitPageReferencePair>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseContextRef =
    OptionalCopyAssignBaseFalse<pair<ContextRef, usize>, OptionalMoveBaseContextRef>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseNodeU32 =
    OptionalCopyAssignBaseFalse<pair<*mut Node, u32>, OptionalMoveBaseNodePtrPairU32>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseNodeUsize =
    OptionalCopyAssignBaseFalse<pair<*mut Node, usize>, OptionalMoveBaseNodePtrPairUsize>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseUseInterval =
    OptionalCopyAssignBaseFalse<pair<UseInterval, UseInterval>, OptionalMoveBaseUseInterval>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseModuleTypeIndex =
    OptionalCopyAssignBaseFalse<pair<ModuleTypeIndex, u32>, OptionalMoveBaseModuleTypeIndexPair>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseWasmWrapperHandle =
    OptionalCopyAssignBaseFalse<shared_ptr<WasmWrapperHandle>, OptionalMoveBaseWasmWrapperHandle>;

pub type OptionalCopyAssignBaseStringBasicString =
    OptionalCopyAssignBaseFalse<basic_string<i8>, OptionalMoveBaseStringBasicString>;

impl OptionalCopyAssignBaseStringBasicString {
    #[inline]
    pub unsafe fn construct_with_in_place_t_in_place_t_i8<const N: usize>(
        this: *mut Self,
        p1: in_place_t,
        p2: *const [i8; N],
    ) {
        OptionalMoveBaseStringBasicString::construct_with_in_place_t_i8::<N>(
            this as *mut OptionalMoveBaseStringBasicString,
            p1,
            p2,
        );
    }
}

pub type OptionalCopyAssignBaseBoolTuple = OptionalCopyAssignBaseFalse<tuple<bool>, OptionalMoveBaseBoolTuple>;

pub type OptionalCopyAssignBaseI8Tuple = OptionalCopyAssignBaseFalse<tuple<i8>, OptionalMoveBaseI8Tuple>;

pub type OptionalCopyAssignBaseF64 = OptionalCopyAssignBaseFalse<tuple<f64>, OptionalMoveBaseF64Tuple>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseCopyableAnyTupleCopyableAny =
    OptionalCopyAssignBaseFalse<tuple_2<CopyableAny, CopyableAny>, OptionalMoveBaseCopyableAnyTupleCopyableAny>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseCopyableAnyTuple =
    OptionalCopyAssignBaseFalse<tuple<CopyableAny>, OptionalMoveBaseCopyableAnyTuple>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseElementOfImplCorpusTypeTupleCopyableAny = OptionalCopyAssignBaseFalse<
    tuple_2<ElementOfImplCorpusType, CopyableAny>,
    OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAny_2,
>;

impl<T: Copy>
    OptionalCopyAssignBaseFalse<
        tuple_2<usize, T>,
        __optional_move_base<tuple_2<usize, T>, __optional_destruct_base<tuple_2<usize, T>>>,
    >
{
    #[inline]
    pub unsafe fn destroy_3(this: *mut Self)
    where
        T: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        __optional_move_base::<tuple_2<usize, T>, __optional_destruct_base<tuple_2<usize, T>>>::destroy_3(
            this as *mut __optional_move_base<tuple_2<usize, T>, __optional_destruct_base<tuple_2<usize, T>>>,
        );
    }
}

impl<_Tp: Copy> OptionalCopyAssignBaseFalse<_Tp, OptionalMoveBaseTrue<_Tp, __optional_copy_base<_Tp>>> {
    #[inline]
    pub unsafe fn with_in_place_t_in_place_t(p1: in_place_t, p2: *mut _Tp) -> Self {
        Self {
            base: OptionalMoveBaseTrue::<_Tp, __optional_copy_base<_Tp>>::with_in_place_t_and__3(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type OptionalCopyAssignBaseElementOfImplCorpusTypeTupleU8 =
    OptionalCopyAssignBaseFalse<tuple_2<ElementOfImplCorpusType, u8>, OptionalMoveBaseElementOfImplCorpusTypeTupleU8>;

pub type OptionalCopyAssignBaseElementOfImplCorpusTypeTuple =
    OptionalCopyAssignBaseFalse<tuple<usize>, OptionalMoveBaseElementOfImplCorpusTypeTuple>;

pub type OptionalCopyAssignBaseI32Tuple = OptionalCopyAssignBaseFalse<tuple<i32>, OptionalMoveBaseI32Tuple>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseCopyableAnyListTuple =
    OptionalCopyAssignBaseFalse<tuple<ListCopyableAny>, OptionalMoveBaseCopyableAnyListTuple>;

pub type OptionalCopyAssignBaseI32ListTuple =
    OptionalCopyAssignBaseFalse<tuple_2<ListI32Allocator, ListI32Allocator>, OptionalMoveBaseI32ListTuple>;

impl<T: Copy>
    OptionalCopyAssignBaseFalse<
        tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>,
        __optional_move_base<
            tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>,
            __optional_destruct_base<tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn destroy_4(this: *mut Self) {
        __optional_move_base::<
            tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>,
            __optional_destruct_base<tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>>,
        >::destroy_4(
            this as *mut __optional_move_base<
                tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>,
                __optional_destruct_base<tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>>,
            >,
        );
    }
}

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseStringTupleListTuple =
    OptionalCopyAssignBaseFalse<tuple<ListString>, OptionalMoveBaseStringTupleListTuple>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseElementOfImplCorpusTypeTupleVariantTupleListTuple = OptionalCopyAssignBaseFalse<
    tuple_2<
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
    >,
    OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseTupleListTupleVariantTupleListTuple = OptionalCopyAssignBaseFalse<
    tuple_2<ListVariant, ElementOfImplCorpusType>,
    OptionalMoveBaseTupleListTupleVariantTupleListTuple,
>;

impl<T: Copy, U: Copy>
    OptionalCopyAssignBaseFalse<
        tuple_2<T, U>,
        __optional_move_base<tuple_2<T, U>, __optional_destruct_base<tuple_2<T, U>>>,
    >
{
    #[inline]
    pub unsafe fn destroy_5(this: *mut Self)
    where
        T: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        __optional_move_base::<tuple_2<T, U>, __optional_destruct_base<tuple_2<T, U>>>::destroy_5(
            this as *mut __optional_move_base<tuple_2<T, U>, __optional_destruct_base<tuple_2<T, U>>>,
        );
    }
}

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseTupleVariantTupleVariantTupleListTuple = OptionalCopyAssignBaseFalse<
    tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
    OptionalMoveBaseTupleVariantTupleVariantTupleListTuple,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseVariant =
    OptionalCopyAssignBaseFalse<tuple<ListTuple>, OptionalMoveBaseVariantTupleListTupleVariantListTuple>;

pub type OptionalCopyAssignBaseStringTuple =
    OptionalCopyAssignBaseFalse<tuple<basic_string<i8>>, OptionalMoveBaseStringTupleI8>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseCopyableAnyTupleTuple =
    OptionalCopyAssignBaseFalse<tuple<tuple<CopyableAny>>, OptionalMoveBaseCopyableAnyTupleTuple>;

pub type OptionalCopyAssignBaseElementOfImplCorpusTypeTupleTuple =
    OptionalCopyAssignBaseFalse<tuple<tuple<usize>>, OptionalMoveBaseElementOfImplCorpusTypeTupleTuple>;

pub type OptionalCopyAssignBaseU8TupleListTupleListTupleTuple = OptionalCopyAssignBaseFalse<
    tuple<TupleElementOfImplCorpusTypeListU8>,
    OptionalMoveBaseU8TupleListTupleListTupleTuple,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseI8VariantTuple =
    OptionalCopyAssignBaseFalse<tuple<VariantElementOfImplCorpusTypeI8>, OptionalMoveBaseI8VariantTuple>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseElementOfImplCorpusTypeTupleVariantTuple = OptionalCopyAssignBaseFalse<
    tuple<VariantElementOfImplCorpusTypeVariantTuple>,
    OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTuple,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseElementOfImplCorpusTypeTupleVariantTupleVariantTuple = OptionalCopyAssignBaseFalse<
    tuple_2<VariantElementOfImplCorpusTypeTupleTuple, bool>,
    OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleVariantTuple,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseFlag = OptionalCopyAssignBaseFalse<tuple<VariantFlag>, OptionalMoveBaseFlagVariantTuple>;

pub type OptionalCopyAssignBaseI32VectorTuple =
    OptionalCopyAssignBaseFalse<tuple_2<VectorI32Allocator, i32>, OptionalMoveBaseI32VectorTuple>;

pub type OptionalCopyAssignBaseU8Tuple =
    OptionalCopyAssignBaseFalse<tuple_2<u8, ElementOfImplCorpusType>, OptionalMoveBaseU8Tuple>;

pub type OptionalCopyAssignBaseU32Tuple = OptionalCopyAssignBaseFalse<tuple<u32>, OptionalMoveBaseU32Tuple>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseMap = OptionalCopyAssignBaseFalse<tuple<V<Map>>, OptionalMoveBaseMapVTuple>;

impl<T: Copy>
    OptionalCopyAssignBaseFalse<
        unique_ptr<T, default_delete<T>>,
        __optional_move_base<
            unique_ptr<T, default_delete<T>>,
            __optional_destruct_base<unique_ptr<T, default_delete<T>>>,
        >,
    >
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn destroy_6(this: *mut Self)
    where
        T: OperatorDelete,
    {
        __optional_move_base::<
            unique_ptr<T, default_delete<T>>,
            __optional_destruct_base<unique_ptr<T, default_delete<T>>>,
        >::destroy_6(
            this as *mut __optional_move_base<
                unique_ptr<T, default_delete<T>>,
                __optional_destruct_base<unique_ptr<T, default_delete<T>>>,
            >,
        );
    }
}

impl<T: Copy>
    OptionalCopyAssignBaseFalse<
        vector<T, allocator<T>>,
        __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
    >
{
    #[inline]
    pub unsafe fn destroy_7(this: *mut Self) {
        __optional_move_base::<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>::destroy_7(
            this as *mut __optional_move_base<
                vector<T, allocator<T>>,
                __optional_destruct_base<vector<T, allocator<T>>>,
            >,
        );
    }
}

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseNativeModule =
    OptionalCopyAssignBaseFalse<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule>;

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
        Self { base: OptionalMoveBaseTrue::<FunctionRef<T>, __optional_copy_base<FunctionRef<T>>>::with_in_place_t_and_try_reduce_array_map_closure::<U>(p1, p2), _of: std::marker::PhantomData }
    }
}

pub type OptionalCopyAssignBaseMutexGuard = OptionalCopyAssignBaseFalse<LockGuard<Mutex>, OptionalMoveBaseMutexGuard>;

pub type OptionalCopyAssignBaseRecursiveMutexGuard =
    OptionalCopyAssignBaseFalse<LockGuard<RecursiveMutex>, OptionalMoveBaseRecursiveMutexGuard>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseValueNode =
    OptionalCopyAssignBaseFalse<SmallVector<*mut ValueNode, 8>, OptionalMoveBaseValueNodePtrSmallVector>;

pub type OptionalCopyAssignBaseI8UniqueArray =
    OptionalCopyAssignBaseFalse<UniqueArray<i8>, OptionalMoveBaseI8UniqueArray>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseCppGCManagedPtr =
    OptionalCopyAssignBaseFalse<CppGCManagedPtr<NativeModule>, OptionalMoveBaseCppGCManagedPtr>;

#[cfg(feature = "testing")]
pub type OptionalCopyAssignBaseJSFunction =
    OptionalCopyAssignBaseFalse<DirectHandleVector<JSFunction>, OptionalMoveBaseJSFunctionDirectHandleVector>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseU16FastJsonStringifier =
    OptionalCopyAssignBaseFalse<FastJsonStringifier<u16>, OptionalMoveBaseU16FastJsonStringifier>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseWriteBarrierPromise = OptionalCopyAssignBaseFalse<
    WriteBarrierPromise,
    OptionalMoveBaseTrue<WriteBarrierPromise, OptionalCopyBaseWriteBarrierPromise>,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseBlockState =
    OptionalCopyAssignBaseFalse<ParserBaseBlockState<Parser>, OptionalMoveBaseBlockStateFalse>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseBlockState_2 =
    OptionalCopyAssignBaseFalse<ParserBaseBlockState<PreParser>, OptionalMoveBaseBlockStateFalse_2>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseVMStateGC =
    OptionalCopyAssignBaseFalse<VMState<{ StateTag::GC as u16 }>, OptionalMoveBaseVMStateGC>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseVMStateLOGGING =
    OptionalCopyAssignBaseFalse<VMState<{ StateTag::LOGGING as u16 }>, OptionalMoveBaseVMStateLOGGING>;

#[cfg(feature = "v8")]
impl OptionalCopyAssignBaseFalse<Zone, OptionalMoveBaseZone> {
    #[inline]
    pub unsafe fn construct_with_in_place_t_accounting_allocator<const N: usize>(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut AccountingAllocator,
        p3: *const [i8; N],
    ) {
        OptionalMoveBaseZone::construct_with_in_place_t_accounting_allocator::<N>(
            this as *mut OptionalMoveBaseZone,
            p1,
            p2,
            p3,
        );
    }
}

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseBoolZoneList = OptionalCopyAssignBaseFalse<ZoneList<bool>, OptionalMoveBaseBoolZoneList>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseU8VectorZoneList =
    OptionalCopyAssignBaseFalse<ZoneList<Vector<u8>>, OptionalMoveBaseU8VectorZoneList>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseU16VectorZoneList =
    OptionalCopyAssignBaseFalse<ZoneList<Vector<u16>>, OptionalMoveBaseU16VectorZoneList>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseI32ZoneMap =
    OptionalCopyAssignBaseFalse<ZoneMapLess<i32, i32>, OptionalMoveBaseI32ZoneMap>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseU8ZoneVector = OptionalCopyAssignBaseFalse<ZoneVector<u8>, OptionalMoveBaseU8ZoneVector>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseCopyAssignable =
    OptionalCopyAssignBaseFalse<ZoneVector<CopyAssignable>, OptionalMoveBaseCopyAssignable>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseMoveAssignable =
    OptionalCopyAssignBaseFalse<ZoneVector<MoveAssignable>, OptionalMoveBaseMoveAssignable>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseNotAssignable =
    OptionalCopyAssignBaseFalse<ZoneVector<NotAssignable>, OptionalMoveBaseNotAssignable>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseTrivial = OptionalCopyAssignBaseFalse<ZoneVector<Trivial>, OptionalMoveBaseTrivial>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseBoolZoneVectorZoneVector =
    OptionalCopyAssignBaseFalse<ZoneVector<ZoneVector<bool>>, OptionalMoveBaseBoolZoneVectorZoneVector>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseAssemblerSimplifiedOptimizationReducer = OptionalCopyAssignBaseFalse<
    CatchScopeImpl<AssemblerSimplifiedOptimizationReducer>,
    OptionalMoveBaseAssemblerSimplifiedOptimizationReducer,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseAssemblerAssertTypesReducer = OptionalCopyAssignBaseFalse<
    CatchScopeImpl<AssemblerAssertTypesReducer>,
    OptionalMoveBaseAssemblerAssertTypesReducer,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseAssemblerBlockInstrumentationReducer = OptionalCopyAssignBaseFalse<
    CatchScopeImpl<AssemblerBlockInstrumentationReducer>,
    OptionalMoveBaseAssemblerBlockInstrumentationReducer,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseAssemblerBranchEliminationReducerMachineOptimizationReducer =
    OptionalCopyAssignBaseFalse<
        CatchScopeImpl<AssemblerBranchEliminationReducerMachineOptimizationReducer>,
        OptionalMoveBaseAssemblerBranchEliminationReducerMachineOptimizationReducer,
    >;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseAssemblerBranchEliminationReducer = OptionalCopyAssignBaseFalse<
    CatchScopeImpl<AssemblerBranchEliminationReducer>,
    OptionalMoveBaseAssemblerBranchEliminationReducer,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseAssemblerDeadCodeEliminationReducerStackCheckLoweringReducer =
    OptionalCopyAssignBaseFalse<
        CatchScopeImpl<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>,
        OptionalMoveBaseAssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
    >;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseAssemblerDeadCodeEliminationReducer = OptionalCopyAssignBaseFalse<
    CatchScopeImpl<AssemblerDeadCodeEliminationReducer>,
    OptionalMoveBaseAssemblerDeadCodeEliminationReducer,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseAssemblerDuplicationOptimizationReducer = OptionalCopyAssignBaseFalse<
    CatchScopeImpl<AssemblerDuplicationOptimizationReducer>,
    OptionalMoveBaseAssemblerDuplicationOptimizationReducer,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseAssemblerIfElseCascadeToSwitchReducer = OptionalCopyAssignBaseFalse<
    CatchScopeImpl<AssemblerIfElseCascadeToSwitchReducer>,
    OptionalMoveBaseAssemblerIfElseCascadeToSwitchReducer,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseAssemblerInstructionSelectionNormalizationReducer = OptionalCopyAssignBaseFalse<
    CatchScopeImpl<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>,
    OptionalMoveBaseAssemblerInstructionSelectionNormalizationReducer,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseAssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer =
    OptionalCopyAssignBaseFalse<
        CatchScopeImpl<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>,
        OptionalMoveBaseAssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
    >;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseAssemblerLateEscapeAnalysisReducerValueNumberingReducer = OptionalCopyAssignBaseFalse<
    CatchScopeImpl<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>,
    OptionalMoveBaseAssemblerLateEscapeAnalysisReducerValueNumberingReducer,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseAssemblerLateLoadEliminationReducerMachineOptimizationReducer =
    OptionalCopyAssignBaseFalse<
        CatchScopeImpl<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>,
        OptionalMoveBaseAssemblerLateLoadEliminationReducerMachineOptimizationReducer,
    >;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseAssemblerLateLoadEliminationReducer = OptionalCopyAssignBaseFalse<
    CatchScopeImpl<AssemblerLateLoadEliminationReducer>,
    OptionalMoveBaseAssemblerLateLoadEliminationReducer,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseAssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer =
    OptionalCopyAssignBaseFalse<
        CatchScopeImpl<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>,
        OptionalMoveBaseAssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
    >;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseAssemblerLoadStoreSimplificationReducer = OptionalCopyAssignBaseFalse<
    CatchScopeImpl<AssemblerLoadStoreSimplificationReducer>,
    OptionalMoveBaseAssemblerLoadStoreSimplificationReducer,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseAssemblerLoopOptimizationReducer = OptionalCopyAssignBaseFalse<
    CatchScopeImpl<AssemblerLoopOptimizationReducer>,
    OptionalMoveBaseAssemblerLoopOptimizationReducer,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseAssemblerLoopPeelingReducerMachineOptimizationReducer = OptionalCopyAssignBaseFalse<
    CatchScopeImpl<AssemblerLoopPeelingReducerMachineOptimizationReducer>,
    OptionalMoveBaseAssemblerLoopPeelingReducerMachineOptimizationReducer,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseAssemblerLoopPeelingReducer = OptionalCopyAssignBaseFalse<
    CatchScopeImpl<AssemblerLoopPeelingReducer>,
    OptionalMoveBaseAssemblerLoopPeelingReducer,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseAssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer =
    OptionalCopyAssignBaseFalse<
        CatchScopeImpl<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>,
        OptionalMoveBaseAssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
    >;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseAssemblerLoopStackCheckElisionReducerLoopUnrollingReducer = OptionalCopyAssignBaseFalse<
    CatchScopeImpl<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>,
    OptionalMoveBaseAssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseAssemblerMachineLoweringReducer = OptionalCopyAssignBaseFalse<
    CatchScopeImpl<AssemblerMachineLoweringReducer>,
    OptionalMoveBaseAssemblerMachineLoweringReducer,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseAssemblerMachineOptimizationReducerBranchEliminationReducer =
    OptionalCopyAssignBaseFalse<
        CatchScopeImpl<AssemblerMachineOptimizationReducerBranchEliminationReducer>,
        OptionalMoveBaseAssemblerMachineOptimizationReducerBranchEliminationReducer,
    >;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseAssemblerMachineOptimizationReducerMemoryOptimizationReducer =
    OptionalCopyAssignBaseFalse<
        CatchScopeImpl<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>,
        OptionalMoveBaseAssemblerMachineOptimizationReducerMemoryOptimizationReducer,
    >;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseAssemblerMachineOptimizationReducerValueNumberingReducer = OptionalCopyAssignBaseFalse<
    CatchScopeImpl<AssemblerMachineOptimizationReducerValueNumberingReducer>,
    OptionalMoveBaseAssemblerMachineOptimizationReducerValueNumberingReducer,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseAssemblerMachineOptimizationReducer = OptionalCopyAssignBaseFalse<
    CatchScopeImpl<AssemblerMachineOptimizationReducer>,
    OptionalMoveBaseAssemblerMachineOptimizationReducer,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseAssemblerMaglevAssertTypesReducer = OptionalCopyAssignBaseFalse<
    CatchScopeImpl<AssemblerMaglevAssertTypesReducer>,
    OptionalMoveBaseAssemblerMaglevAssertTypesReducer,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseAssemblerSelectLoweringReducer = OptionalCopyAssignBaseFalse<
    CatchScopeImpl<AssemblerSelectLoweringReducer>,
    OptionalMoveBaseAssemblerSelectLoweringReducer,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseAssemblerStoreStoreEliminationReducer = OptionalCopyAssignBaseFalse<
    CatchScopeImpl<AssemblerStoreStoreEliminationReducer>,
    OptionalMoveBaseAssemblerStoreStoreEliminationReducer,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseAssemblerTypedOptimizationsReducer = OptionalCopyAssignBaseFalse<
    CatchScopeImpl<AssemblerTypedOptimizationsReducer>,
    OptionalMoveBaseAssemblerTypedOptimizationsReducer,
>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseAssemblerValueNumberingReducer = OptionalCopyAssignBaseFalse<
    CatchScopeImpl<AssemblerValueNumberingReducer>,
    OptionalMoveBaseAssemblerValueNumberingReducer,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseAssemblerWasmInJSInliningReducer = OptionalCopyAssignBaseFalse<
    CatchScopeImpl<AssemblerWasmInJSInliningReducer>,
    OptionalMoveBaseAssemblerWasmInJSInliningReducer,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseAssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer =
    OptionalCopyAssignBaseFalse<
        CatchScopeImpl<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
        OptionalMoveBaseAssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
    >;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignBaseAssemblerWasmLoadEliminationReducer = OptionalCopyAssignBaseFalse<
    CatchScopeImpl<AssemblerWasmLoadEliminationReducer>,
    OptionalMoveBaseAssemblerWasmLoadEliminationReducer,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseAssemblerWasmLoweringReducerMachineOptimizationReducer = OptionalCopyAssignBaseFalse<
    CatchScopeImpl<AssemblerWasmLoweringReducerMachineOptimizationReducer>,
    OptionalMoveBaseAssemblerWasmLoweringReducerMachineOptimizationReducer,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseAssemblerWasmLoweringReducerStringEscapeAnalysisReducer = OptionalCopyAssignBaseFalse<
    CatchScopeImpl<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
    OptionalMoveBaseAssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseAssemblerWasmRevecReducer =
    OptionalCopyAssignBaseFalse<CatchScopeImpl<AssemblerWasmRevecReducer>, OptionalMoveBaseAssemblerWasmRevecReducer>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseAssemblerWasmShuffleReducer = OptionalCopyAssignBaseFalse<
    CatchScopeImpl<AssemblerWasmShuffleReducer>,
    OptionalMoveBaseAssemblerWasmShuffleReducer,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseAssembler =
    OptionalCopyAssignBaseFalse<CatchScopeImpl<AssemblerGraphVisitor>, OptionalMoveBaseAssembler>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseAssemblerGraphVisitor =
    OptionalCopyAssignBaseFalse<CatchScopeImpl<AssemblerGraphVisitor_2>, OptionalMoveBaseAssemblerGraphVisitor>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseAssemblerDataViewLoweringReducer = OptionalCopyAssignBaseFalse<
    CatchScopeImpl<AssemblerDataViewLoweringReducerVariableReducer>,
    OptionalMoveBaseAssemblerDataViewLoweringReducer,
>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseOperationStateLiveness =
    OptionalCopyAssignBaseFalse<FixedOpIndexSidetable<OperationStateLiveness>, OptionalMoveBaseOperationStateLiveness>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBasePendingSplice =
    OptionalCopyAssignBaseFalse<PendingSplice<MaglevGraphBuilder>, OptionalMoveBasePendingSplice>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBasePendingSplice_2 =
    OptionalCopyAssignBaseFalse<PendingSplice<MaglevGraphOptimizer>, OptionalMoveBasePendingSplice_2>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBasePendingSplice_3 =
    OptionalCopyAssignBaseFalse<PendingSplice<MaglevPhiRepresentationSelector>, OptionalMoveBasePendingSplice_3>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBasePendingSplice_4 =
    OptionalCopyAssignBaseFalse<PendingSplice<MaglevRangeVerificationProcessor>, OptionalMoveBasePendingSplice_4>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBasePendingSplice_5 =
    OptionalCopyAssignBaseFalse<PendingSplice<RecomputeKnownNodeAspectsProcessor>, OptionalMoveBasePendingSplice_5>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBasePendingSplice_6 =
    OptionalCopyAssignBaseFalse<PendingSplice<TruncationProcessor>, OptionalMoveBasePendingSplice_6>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseMaglevGraphBuilder =
    OptionalCopyAssignBaseFalse<MapInference<MaglevGraphBuilder>, OptionalMoveBaseMaglevGraphBuilder>;

#[cfg(feature = "v8")]
pub type OptionalCopyAssignBaseSubgraphBaseLabel = OptionalCopyAssignBaseFalse<
    SubgraphBaseLabel<MaglevSubGraphBuilder, MaglevGraphBuilder>,
    OptionalMoveBaseSubgraphBaseLabel,
>;

#[cfg(feature = "torque_base")]
pub type OptionalCopyAssignBaseLocalLabel =
    OptionalCopyAssignBaseFalse<Binding<LocalLabel>, OptionalMoveBaseLocalLabelBinding>;

#[cfg(feature = "torque_base")]
pub type OptionalCopyAssignBaseGenericType =
    OptionalCopyAssignBaseFalse<SpecializationKey<GenericType>, OptionalMoveBaseGenericTypeSpecializationKey>;

#[cfg(feature = "torque_base")]
pub type OptionalCopyAssignBaseTypePtrStack =
    OptionalCopyAssignBaseFalse<Stack<*const types::Type>, OptionalMoveBaseTypePtrStack>;

#[cfg(feature = "torque_base")]
pub type OptionalCopyAssignBaseStringStack =
    OptionalCopyAssignBaseFalse<Stack<basic_string<i8>>, OptionalMoveBaseStringStack>;

#[cfg(feature = "torque_base")]
pub type OptionalCopyAssignBaseDefinitionLocation =
    OptionalCopyAssignBaseFalse<Stack<DefinitionLocation>, OptionalMoveBaseDefinitionLocationStack>;

impl rt::Destroy for OptionalCopyAssignBaseStringBasicString {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalCopyAssignBaseStringBasicString) {
        OptionalCopyAssignBaseStringBasicString::destroy(this)
    }
}

pub trait Assign_2: Sized {
    unsafe fn assign(this: *mut Self, __opt: *const Self) -> *mut Self;
}

#[cfg(feature = "torque_base")]
impl Assign_2 for OptionalCopyAssignBaseI32Pair {
    #[inline(always)]
    unsafe fn assign(this: *mut Self, __opt: *const Self) -> *mut Self {
        OptionalCopyAssignBaseI32Pair::assign_i32(this, __opt)
    }
}

#[cfg(feature = "unittests")]
impl Assign_2 for OptionalCopyAssignBaseStringBasicString {
    #[inline(always)]
    unsafe fn assign(this: *mut Self, __opt: *const Self) -> *mut Self {
        OptionalCopyAssignBaseStringBasicString::assign_string_2(this, __opt)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base<_Tp> {
    pub base: __optional_copy_assign_base<_Tp>,
}

impl<_Tp: Copy> __optional_move_assign_base<_Tp> {
    #[inline]
    pub unsafe fn with_in_place_t_and_<T: Copy>(p1: in_place_t, p2: _Tp) -> Self {
        Self { base: __optional_copy_assign_base::<_Tp>::with_in_place_t_and_::<T>(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base::<_Tp>::new() } }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        __optional_copy_assign_base::<_Tp>::assign_move(
            this as *mut __optional_copy_assign_base<_Tp>,
            p1 as *mut __optional_copy_assign_base<_Tp>,
        );
        this
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        __optional_copy_assign_base::<_Tp>::construct(this as *mut __optional_copy_assign_base<_Tp>);
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self {
        __optional_copy_assign_base::<_Tp>::assign(
            this as *mut __optional_copy_assign_base<_Tp>,
            p1 as *const __optional_copy_assign_base<_Tp>,
        );
        this
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__2(p1: in_place_t, p2: *const _Tp) -> Self {
        Self { base: __optional_copy_assign_base::<_Tp>::with_in_place_t_and__2(p1, p2) }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn with_in_place_t_and__3<T: Copy>(p1: in_place_t, p2: T) -> Self
    where
        _Tp: maybe_handles::New<T>,
    {
        Self { base: __optional_copy_assign_base::<_Tp>::with_in_place_t_and__3::<T>(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__4(p1: in_place_t, p2: *mut _Tp) -> Self {
        Self { base: __optional_copy_assign_base::<_Tp>::with_in_place_t_and__4(p1, p2) }
    }

    #[inline]
    pub unsafe fn with_in_place_t_and__6<T: Copy, U: Copy>(p1: in_place_t, p2: T) -> Self
    where
        _Tp: v8_local_handle::New<T, U>,
    {
        Self { base: __optional_copy_assign_base::<_Tp>::with_in_place_t_and__6::<T, U>(p1, p2) }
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
    pub unsafe fn new_3() -> Self { Self { base: __optional_copy_assign_base::<*const T>::new_3() } }
}

impl<T: Copy> __optional_move_assign_base<*mut T> {
    #[inline]
    pub unsafe fn new_4() -> Self { Self { base: __optional_copy_assign_base::<*mut T>::new_4() } }

    #[inline]
    pub unsafe fn with_in_place_t_and__ptr_move<U: Copy>(p1: in_place_t, p2: *mut U) -> Self {
        Self { base: __optional_copy_assign_base::<*mut T>::with_in_place_t_and__ptr_move::<U>(p1, p2) }
    }
}

impl __optional_move_assign_base<usize> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { base: __optional_copy_assign_base::<usize>::new_2() } }

    #[inline]
    pub unsafe fn with_in_place_t_and__5(p1: in_place_t, p2: i32) -> Self {
        Self { base: __optional_copy_assign_base::<usize>::with_in_place_t_and__5(p1, p2) }
    }
}

pub type OptionalMoveAssignBaseI32Array = __optional_move_assign_base<array<i32, 4>>;

pub type OptionalMoveAssignBaseU8Array = __optional_move_assign_base<array<u8, 16>>;

pub type OptionalMoveAssignBaseStringView = __optional_move_assign_base<basic_string_view<i8, CharTraitsI8>>;

impl OptionalMoveAssignBaseStringView {
    #[inline]
    pub unsafe fn with_in_place_t_and__i8<const N: usize>(p1: in_place_t, p2: *const [i8; N]) -> Self {
        Self { base: OptionalCopyAssignBaseStringView::with_in_place_t_and__i8::<N>(p1, p2) }
    }
}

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

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseJSRegExpFlag = __optional_move_assign_base<Flags<JSRegExpFlag, u32>>;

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

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseJSDispatchHandle =
    __optional_move_assign_base<StrongAlias<JSDispatchHandleAliasTag, u32>>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseResizableFlag = __optional_move_assign_base<StrongAlias<ResizableFlagTag, bool>>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseAllowHandleDereference = __optional_move_assign_base<
    PerThreadAssertScopeEmpty_2<true, { PerThreadAssertType::HANDLE_DEREFERENCE_ASSERT as u32 }>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseFreelistHead =
    __optional_move_assign_base<FreelistHead<CppHeapPointerTableEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseFreelistHead_2 =
    __optional_move_assign_base<FreelistHead<ExternalPointerTableEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseFreelistHead_3 = __optional_move_assign_base<FreelistHead<JSDispatchEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseFreelistHead_4 =
    __optional_move_assign_base<FreelistHead<TrustedPointerTableEntry, 67108864>>;

#[cfg(feature = "v8")]
impl __optional_move_assign_base<TNode<JSReceiver>> {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn with_in_place_t_and_checked_node_move<T: Copy>(
        p1: in_place_t,
        p2: *mut CodeAssemblerCheckedNode<T, true>,
    ) -> Self {
        Self {
            base: __optional_copy_assign_base::<TNode<JSReceiver>>::with_in_place_t_and_checked_node_move::<T>(p1, p2),
        }
    }
}

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseSmi = __optional_move_assign_base<TaggedUnion<UnionSwissNameDictionary, TaggedObject>>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseKnownCondition = __optional_move_assign_base<
    KnownCondition<EmitProjectionReducer<ValueNumberingReducerLoopStackCheckElisionReducerLateLoadEliminationReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseKnownCondition_2 = __optional_move_assign_base<
    KnownCondition<EmitProjectionReducer<ValueNumberingReducerMachineOptimizationReducerBranchEliminationReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseKnownCondition_3 =
    __optional_move_assign_base<KnownCondition<LateLoadEliminationReducer_2<WasmCodeCoverageReducer>>>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseKnownCondition_4 = __optional_move_assign_base<
    KnownCondition<MachineOptimizationReducer<EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseSnapshotTableSnapshot =
    __optional_move_assign_base<SnapshotTableSnapshot<OpIndex, VariableData>>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseSnapshotTableSnapshot_2 =
    __optional_move_assign_base<SnapshotTableSnapshot<StoreObservability, MaybeRedundantStoresKeyData>>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseBoolSnapshotTableKey = __optional_move_assign_base<SnapshotTableKey<bool, NoKeyData>>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseTypeSnapshotTableKey = __optional_move_assign_base<SnapshotTableKey<Type, NoKeyData>>;

#[cfg(feature = "v8")]
impl __optional_move_assign_base<Type> {
    #[inline]
    pub unsafe fn with_in_place_t_and__move<const N: usize>(p1: in_place_t, p2: *mut WordType<N>) -> Self {
        Self { base: __optional_copy_assign_base::<Type>::with_in_place_t_and__move::<N>(p1, p2) }
    }
}

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseWord32 = __optional_move_assign_base<V<WordWithBits<32>>>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseSubgraphBaseVariable =
    __optional_move_assign_base<SubgraphBaseVariable<MaglevSubGraphBuilder, MaglevGraphBuilder>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalMoveAssignBaseFalse<_Tp, T> {
    pub base: OptionalCopyAssignBaseFalse<_Tp, T>,
    pub _of: std::marker::PhantomData<_Tp>,
}

impl<_Tp: Copy> OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>> {
    #[inline]
    pub unsafe fn construct_with_in_place_t_in_place_t_ref(this: *mut Self, p1: in_place_t, p2: *mut _Tp)
    where
        _Tp: ConstructCopy<*const _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        OptionalCopyAssignBaseFalse::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::construct_with_in_place_t_in_place_t_ref(this as *mut OptionalCopyAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>, p1, p2);
    }

    #[inline]
    pub unsafe fn with_in_place_t_in_place_t_ref(p1: in_place_t, p2: *mut _Tp) -> Self
    where
        _Tp: modules_fuzztest::New<*const _Tp, false, (), (), (), false>,
    {
        Self { base: OptionalCopyAssignBaseFalse::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::with_in_place_t_in_place_t_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn construct_with_in_place_t_in_place_t<T: Copy>(this: *mut Self, p1: in_place_t, p2: *mut T)
    where
        _Tp: Construct_13<T>,
    {
        OptionalCopyAssignBaseFalse::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::construct_with_in_place_t_in_place_t::<T>(this as *mut OptionalCopyAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>, p1, p2);
    }

    #[inline]
    pub unsafe fn destroy_8(this: *mut Self) {
        OptionalCopyAssignBaseFalse::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::destroy_8(
            this as *mut OptionalCopyAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        OptionalCopyAssignBaseFalse::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::construct(
            this as *mut OptionalCopyAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>,
        );
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, __opt: *const Self)
    where
        __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>:
            ConstructFrom<_Tp, *const OptionalCopyBaseFalse<_Tp, __optional_destruct_base<_Tp>>>,
    {
        OptionalCopyAssignBaseFalse::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::construct_copy(
            this as *mut OptionalCopyAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>,
            __opt as *const OptionalCopyAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>,
        );
    }

    #[inline]
    pub unsafe fn construct_copy_optional_move_assign_base(this: *mut Self, __opt: *const Self)
    where
        _Tp: ConstructCopy<*const _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        OptionalCopyAssignBaseFalse::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::construct_copy_optional_copy_assign_base(this as *mut OptionalCopyAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>, __opt as *const OptionalCopyAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>);
    }

    #[inline]
    pub unsafe fn construct_move_optional_move_assign_base_move(this: *mut Self, p1: *mut Self)
    where
        _Tp: ConstructCopy<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        OptionalCopyAssignBaseFalse::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::construct_move_optional_copy_assign_base_move(this as *mut OptionalCopyAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>, p1 as *mut OptionalCopyAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self)
    where
        _Tp: modules_fuzztest::New<*mut _Tp, false, (), (), (), false>,
    {
        OptionalCopyAssignBaseFalse::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::construct_move(
            this as *mut OptionalCopyAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>,
            p1 as *mut OptionalCopyAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>,
        );
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn construct_move_optional_move_assign_base_move_2(this: *mut Self, p1: *mut Self)
    where
        _Tp: modules_fuzztest::New<*mut _Tp, false, (), (), (), false>,
    {
        OptionalCopyAssignBaseFalse::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::construct_move_optional_copy_assign_base_move_2(this as *mut OptionalCopyAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>, p1 as *mut OptionalCopyAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>);
    }

    #[inline]
    pub unsafe fn construct_move_optional_move_assign_base_move_3(this: *mut Self, p1: *mut Self)
    where
        _Tp: ConstructCopy<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        OptionalCopyAssignBaseFalse::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::construct_move_optional_copy_assign_base_move_3(this as *mut OptionalCopyAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>, p1 as *mut OptionalCopyAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>);
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn construct_move_optional_move_assign_base_move_4(this: *mut Self, p1: *mut Self)
    where
        _Tp: ConstructCopy<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        OptionalCopyAssignBaseFalse::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::construct_move_optional_copy_assign_base_move_4(this as *mut OptionalCopyAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>, p1 as *mut OptionalCopyAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>);
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, __opt: *mut Self) -> *mut Self
    where
        __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>: AssignFrom<_Tp, Self>,
    {
        <__optional_storage_base<_Tp, __optional_destruct_base<_Tp>> as AssignFrom<_Tp, Self>>::__assign_from(
            &raw mut (*this).base.base.base.base,
            __opt,
        );
        this
    }

    #[inline]
    pub unsafe fn assign_move_optional_move_assign_base_move(this: *mut Self, __opt: *mut Self) -> *mut Self
    where
        _Tp: modules_fuzztest::AssignMove<*mut _Tp, (), ()>
            + ConstructCopy<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0>
            + modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__assign_from_optional_move_assign_base(
            this as *mut __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>,
            __opt,
        );
        this
    }
}

impl<_Tp: Copy, T: Copy> OptionalMoveAssignBaseFalse<_Tp, T> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        T: Destroy,
    {
        OptionalCopyAssignBaseFalse::<_Tp, T>::destroy(this as *mut OptionalCopyAssignBaseFalse<_Tp, T>);
    }

    #[inline]
    pub unsafe fn construct_with_in_place_t<U: Copy, V: Copy, const N: usize>(this: *mut Self, p1: in_place_t, p2: U)
    where
        T: Construct_5<U, V, N>,
    {
        OptionalCopyAssignBaseFalse::<_Tp, T>::construct_with_in_place_t::<U, V, N>(
            this as *mut OptionalCopyAssignBaseFalse<_Tp, T>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn with_in_place_t<U: Copy, V: Copy>(p1: in_place_t, p2: U) -> Self
    where
        T: New_3<U, V>,
    {
        Self {
            base: OptionalCopyAssignBaseFalse::<_Tp, T>::with_in_place_t::<U, V>(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new() -> Self
    where
        T: New,
    {
        Self { base: OptionalCopyAssignBaseFalse::<_Tp, T>::new(), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self
    where
        OptionalCopyAssignBaseFalse<_Tp, T>: Assign_2,
    {
        <OptionalCopyAssignBaseFalse<_Tp, T> as Assign_2>::assign(
            this as *mut OptionalCopyAssignBaseFalse<_Tp, T>,
            p1 as *const OptionalCopyAssignBaseFalse<_Tp, T>,
        );
        this
    }
}

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseInternalScope = OptionalMoveAssignBaseFalse<
    StatsCollectorInternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>,
    OptionalMoveBaseInternalScope,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseStringDictionaryEntry =
    OptionalMoveAssignBaseFalse<DictionaryEntry<basic_string<i8>>, OptionalMoveBaseStringDictionaryEntry>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseI32VectorDictionaryEntry =
    OptionalMoveAssignBaseFalse<DictionaryEntry<VectorI32Allocator>, OptionalMoveBaseI32VectorDictionaryEntry>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseU8VectorDictionaryEntry =
    OptionalMoveAssignBaseFalse<DictionaryEntry<VectorWasmType>, OptionalMoveBaseU8VectorDictionaryEntry>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseU16VectorDictionaryEntry =
    OptionalMoveAssignBaseFalse<DictionaryEntry<VectorU16Allocator>, OptionalMoveBaseU16VectorDictionaryEntry>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseFn =
    OptionalMoveAssignBaseFalse<function<*mut VectorStringMapAllocator>, OptionalMoveBaseFnFunction>;

pub type OptionalMoveAssignBaseFn_2 =
    OptionalMoveAssignBaseFalse<function<*mut VectorI32SetAllocator>, OptionalMoveBaseFnFunction_2>;

pub type OptionalMoveAssignBaseFn_3 =
    OptionalMoveAssignBaseFalse<function<*mut VectorStringAllocator>, OptionalMoveBaseFnFunction_3>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseFn_4 =
    OptionalMoveAssignBaseFalse<function<*mut VectorValueVectorAllocator>, OptionalMoveBaseFnFunction_4>;

pub type OptionalMoveAssignBaseFn_5 =
    OptionalMoveAssignBaseFalse<function<*mut VectorI32VectorAllocator>, OptionalMoveBaseFnFunction_5>;

pub type OptionalMoveAssignBaseFn_6 =
    OptionalMoveAssignBaseFalse<function<*mut VectorU8VectorAllocator>, OptionalMoveBaseFnFunction_6>;

pub type OptionalMoveAssignBaseFn_7 =
    OptionalMoveAssignBaseFalse<function<*mut VectorU16VectorAllocator>, OptionalMoveBaseFnFunction_7>;

pub type OptionalMoveAssignBaseFn_8 =
    OptionalMoveAssignBaseFalse<function<*mut VectorDriverActionSpecVectorAllocator>, OptionalMoveBaseFnFunction_8>;

pub type OptionalMoveAssignBaseFn_9 =
    OptionalMoveAssignBaseFalse<function<*mut VectorEdgeSpecVectorAllocator>, OptionalMoveBaseFnFunction_9>;

pub type OptionalMoveAssignBaseFn_10 =
    OptionalMoveAssignBaseFalse<function<*mut VectorSourceModuleSpecVectorAllocator>, OptionalMoveBaseFnFunction_10>;

pub type OptionalMoveAssignBaseFn_11 =
    OptionalMoveAssignBaseFalse<function<*mut VectorStmtSpecVectorAllocator>, OptionalMoveBaseFnFunction_11>;

pub type OptionalMoveAssignBaseFn_12 =
    OptionalMoveAssignBaseFalse<function<*mut VectorSyntheticModuleKindVectorAllocator>, OptionalMoveBaseFnFunction_12>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseFn_13 =
    OptionalMoveAssignBaseFalse<function<*mut VectorFuzzBinopOpVectorAllocator>, OptionalMoveBaseFnFunction_13>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseFn_14 =
    OptionalMoveAssignBaseFalse<function<*mut VectorFieldTypeVectorAllocator>, OptionalMoveBaseFnFunction_14>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseFn_15 =
    OptionalMoveAssignBaseFalse<function<*mut VectorModuleVectorAllocator>, OptionalMoveBaseFnFunction_15>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseFn_16 =
    OptionalMoveAssignBaseFalse<function<*mut VectorRecursionGroupVectorAllocator>, OptionalMoveBaseFnFunction_16>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseFn_17 =
    OptionalMoveAssignBaseFalse<function<*mut VectorSubTypeVectorAllocator>, OptionalMoveBaseFnFunction_17>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseFn_18 =
    OptionalMoveAssignBaseFalse<function<*mut VectorValTypeVectorAllocator>, OptionalMoveBaseFnFunction_18>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveAssignBaseFn_19 =
    OptionalMoveAssignBaseFalse<function<*mut LocationReference>, OptionalMoveBaseFnFunction_19>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseFn_20 =
    OptionalMoveAssignBaseFalse<function<*const __policy_storage, *mut Node>, OptionalMoveBaseFnFunction_21>;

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

pub type OptionalMoveAssignBaseI32Pair = OptionalMoveAssignBaseFalse<pair<i32, i32>, OptionalMoveBaseI32Pair>;

pub type OptionalMoveAssignBaseU32Pair = OptionalMoveAssignBaseFalse<pair<u32, u32>, OptionalMoveBaseU32Pair>;

pub type OptionalMoveAssignBaseUsize = OptionalMoveAssignBaseFalse<pair<usize, usize>, OptionalMoveBaseUsizePair>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseMaybeObjectHandle =
    OptionalMoveAssignBaseFalse<pair<MaybeObjectHandle, MaybeObjectHandle>, OptionalMoveBaseMaybeObjectHandle>;

pub type OptionalMoveAssignBaseJitPageReference =
    OptionalMoveAssignBaseFalse<pair<JitPageReference, JitPageReference>, OptionalMoveBaseJitPageReferencePair>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseContextRef =
    OptionalMoveAssignBaseFalse<pair<ContextRef, usize>, OptionalMoveBaseContextRef>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseNodeU32 =
    OptionalMoveAssignBaseFalse<pair<*mut Node, u32>, OptionalMoveBaseNodePtrPairU32>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseNodeUsize =
    OptionalMoveAssignBaseFalse<pair<*mut Node, usize>, OptionalMoveBaseNodePtrPairUsize>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseUseInterval =
    OptionalMoveAssignBaseFalse<pair<UseInterval, UseInterval>, OptionalMoveBaseUseInterval>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseModuleTypeIndex =
    OptionalMoveAssignBaseFalse<pair<ModuleTypeIndex, u32>, OptionalMoveBaseModuleTypeIndexPair>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseWasmWrapperHandle =
    OptionalMoveAssignBaseFalse<shared_ptr<WasmWrapperHandle>, OptionalMoveBaseWasmWrapperHandle>;

pub type OptionalMoveAssignBaseStringBasicString =
    OptionalMoveAssignBaseFalse<basic_string<i8>, OptionalMoveBaseStringBasicString>;

impl OptionalMoveAssignBaseStringBasicString {
    #[inline]
    pub unsafe fn construct_with_in_place_t_in_place_t_i8<const N: usize>(
        this: *mut Self,
        p1: in_place_t,
        p2: *const [i8; N],
    ) {
        OptionalCopyAssignBaseStringBasicString::construct_with_in_place_t_in_place_t_i8::<N>(
            this as *mut OptionalCopyAssignBaseStringBasicString,
            p1,
            p2,
        );
    }
}

pub type OptionalMoveAssignBaseBoolTuple = OptionalMoveAssignBaseFalse<tuple<bool>, OptionalMoveBaseBoolTuple>;

pub type OptionalMoveAssignBaseI8Tuple = OptionalMoveAssignBaseFalse<tuple<i8>, OptionalMoveBaseI8Tuple>;

pub type OptionalMoveAssignBaseF64 = OptionalMoveAssignBaseFalse<tuple<f64>, OptionalMoveBaseF64Tuple>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseCopyableAnyTupleCopyableAny =
    OptionalMoveAssignBaseFalse<tuple_2<CopyableAny, CopyableAny>, OptionalMoveBaseCopyableAnyTupleCopyableAny>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseCopyableAnyTuple =
    OptionalMoveAssignBaseFalse<tuple<CopyableAny>, OptionalMoveBaseCopyableAnyTuple>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseElementOfImplCorpusTypeTupleCopyableAny = OptionalMoveAssignBaseFalse<
    tuple_2<ElementOfImplCorpusType, CopyableAny>,
    OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAny_2,
>;

impl<T: Copy>
    OptionalMoveAssignBaseFalse<
        tuple_2<usize, T>,
        __optional_move_base<tuple_2<usize, T>, __optional_destruct_base<tuple_2<usize, T>>>,
    >
{
    #[inline]
    pub unsafe fn destroy_3(this: *mut Self)
    where
        T: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        OptionalCopyAssignBaseFalse::<
            tuple_2<usize, T>,
            __optional_move_base<tuple_2<usize, T>, __optional_destruct_base<tuple_2<usize, T>>>,
        >::destroy_3(
            this as *mut OptionalCopyAssignBaseFalse<
                tuple_2<usize, T>,
                __optional_move_base<tuple_2<usize, T>, __optional_destruct_base<tuple_2<usize, T>>>,
            >,
        );
    }
}

impl<_Tp: Copy> OptionalMoveAssignBaseFalse<_Tp, OptionalMoveBaseTrue<_Tp, __optional_copy_base<_Tp>>> {
    #[inline]
    pub unsafe fn with_in_place_t_in_place_t(p1: in_place_t, p2: *mut _Tp) -> Self {
        Self { base: OptionalCopyAssignBaseFalse::<_Tp, OptionalMoveBaseTrue<_Tp, __optional_copy_base<_Tp>>>::with_in_place_t_in_place_t(p1, p2), _of: std::marker::PhantomData }
    }
}

pub type OptionalMoveAssignBaseElementOfImplCorpusTypeTupleU8 =
    OptionalMoveAssignBaseFalse<tuple_2<ElementOfImplCorpusType, u8>, OptionalMoveBaseElementOfImplCorpusTypeTupleU8>;

pub type OptionalMoveAssignBaseElementOfImplCorpusTypeTuple =
    OptionalMoveAssignBaseFalse<tuple<usize>, OptionalMoveBaseElementOfImplCorpusTypeTuple>;

pub type OptionalMoveAssignBaseI32Tuple = OptionalMoveAssignBaseFalse<tuple<i32>, OptionalMoveBaseI32Tuple>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseCopyableAnyListTuple =
    OptionalMoveAssignBaseFalse<tuple<ListCopyableAny>, OptionalMoveBaseCopyableAnyListTuple>;

pub type OptionalMoveAssignBaseI32ListTuple =
    OptionalMoveAssignBaseFalse<tuple_2<ListI32Allocator, ListI32Allocator>, OptionalMoveBaseI32ListTuple>;

impl<T: Copy>
    OptionalMoveAssignBaseFalse<
        tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>,
        __optional_move_base<
            tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>,
            __optional_destruct_base<tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn destroy_4(this: *mut Self) {
        OptionalCopyAssignBaseFalse::<
            tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>,
            __optional_move_base<
                tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>,
                __optional_destruct_base<tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>>,
            >,
        >::destroy_4(
            this as *mut OptionalCopyAssignBaseFalse<
                tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>,
                __optional_move_base<
                    tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>,
                    __optional_destruct_base<tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>>,
                >,
            >,
        );
    }
}

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseStringTupleListTuple =
    OptionalMoveAssignBaseFalse<tuple<ListString>, OptionalMoveBaseStringTupleListTuple>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseElementOfImplCorpusTypeTupleVariantTupleListTuple = OptionalMoveAssignBaseFalse<
    tuple_2<
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
    >,
    OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseTupleListTupleVariantTupleListTuple = OptionalMoveAssignBaseFalse<
    tuple_2<ListVariant, ElementOfImplCorpusType>,
    OptionalMoveBaseTupleListTupleVariantTupleListTuple,
>;

impl<T: Copy, U: Copy>
    OptionalMoveAssignBaseFalse<
        tuple_2<T, U>,
        __optional_move_base<tuple_2<T, U>, __optional_destruct_base<tuple_2<T, U>>>,
    >
{
    #[inline]
    pub unsafe fn destroy_5(this: *mut Self)
    where
        T: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        OptionalCopyAssignBaseFalse::<
            tuple_2<T, U>,
            __optional_move_base<tuple_2<T, U>, __optional_destruct_base<tuple_2<T, U>>>,
        >::destroy_5(
            this as *mut OptionalCopyAssignBaseFalse<
                tuple_2<T, U>,
                __optional_move_base<tuple_2<T, U>, __optional_destruct_base<tuple_2<T, U>>>,
            >,
        );
    }
}

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseTupleVariantTupleVariantTupleListTuple = OptionalMoveAssignBaseFalse<
    tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
    OptionalMoveBaseTupleVariantTupleVariantTupleListTuple,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseVariant =
    OptionalMoveAssignBaseFalse<tuple<ListTuple>, OptionalMoveBaseVariantTupleListTupleVariantListTuple>;

pub type OptionalMoveAssignBaseStringTuple =
    OptionalMoveAssignBaseFalse<tuple<basic_string<i8>>, OptionalMoveBaseStringTupleI8>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseCopyableAnyTupleTuple =
    OptionalMoveAssignBaseFalse<tuple<tuple<CopyableAny>>, OptionalMoveBaseCopyableAnyTupleTuple>;

pub type OptionalMoveAssignBaseElementOfImplCorpusTypeTupleTuple =
    OptionalMoveAssignBaseFalse<tuple<tuple<usize>>, OptionalMoveBaseElementOfImplCorpusTypeTupleTuple>;

pub type OptionalMoveAssignBaseU8TupleListTupleListTupleTuple = OptionalMoveAssignBaseFalse<
    tuple<TupleElementOfImplCorpusTypeListU8>,
    OptionalMoveBaseU8TupleListTupleListTupleTuple,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseI8VariantTuple =
    OptionalMoveAssignBaseFalse<tuple<VariantElementOfImplCorpusTypeI8>, OptionalMoveBaseI8VariantTuple>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseElementOfImplCorpusTypeTupleVariantTuple = OptionalMoveAssignBaseFalse<
    tuple<VariantElementOfImplCorpusTypeVariantTuple>,
    OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTuple,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseElementOfImplCorpusTypeTupleVariantTupleVariantTuple = OptionalMoveAssignBaseFalse<
    tuple_2<VariantElementOfImplCorpusTypeTupleTuple, bool>,
    OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleVariantTuple,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseFlag = OptionalMoveAssignBaseFalse<tuple<VariantFlag>, OptionalMoveBaseFlagVariantTuple>;

pub type OptionalMoveAssignBaseI32VectorTuple =
    OptionalMoveAssignBaseFalse<tuple_2<VectorI32Allocator, i32>, OptionalMoveBaseI32VectorTuple>;

pub type OptionalMoveAssignBaseU8Tuple =
    OptionalMoveAssignBaseFalse<tuple_2<u8, ElementOfImplCorpusType>, OptionalMoveBaseU8Tuple>;

pub type OptionalMoveAssignBaseU32Tuple = OptionalMoveAssignBaseFalse<tuple<u32>, OptionalMoveBaseU32Tuple>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseMap = OptionalMoveAssignBaseFalse<tuple<V<Map>>, OptionalMoveBaseMapVTuple>;

impl<T: Copy>
    OptionalMoveAssignBaseFalse<
        unique_ptr<T, default_delete<T>>,
        __optional_move_base<
            unique_ptr<T, default_delete<T>>,
            __optional_destruct_base<unique_ptr<T, default_delete<T>>>,
        >,
    >
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn destroy_6(this: *mut Self)
    where
        T: OperatorDelete,
    {
        OptionalCopyAssignBaseFalse::<
            unique_ptr<T, default_delete<T>>,
            __optional_move_base<
                unique_ptr<T, default_delete<T>>,
                __optional_destruct_base<unique_ptr<T, default_delete<T>>>,
            >,
        >::destroy_6(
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

impl<T: Copy>
    OptionalMoveAssignBaseFalse<
        vector<T, allocator<T>>,
        __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
    >
{
    #[inline]
    pub unsafe fn destroy_7(this: *mut Self) {
        OptionalCopyAssignBaseFalse::<
            vector<T, allocator<T>>,
            __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
        >::destroy_7(
            this as *mut OptionalCopyAssignBaseFalse<
                vector<T, allocator<T>>,
                __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
            >,
        );
    }
}

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseNativeModule =
    OptionalMoveAssignBaseFalse<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule>;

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
            _of: std::marker::PhantomData,
        }
    }
}

pub type OptionalMoveAssignBaseMutexGuard = OptionalMoveAssignBaseFalse<LockGuard<Mutex>, OptionalMoveBaseMutexGuard>;

pub type OptionalMoveAssignBaseRecursiveMutexGuard =
    OptionalMoveAssignBaseFalse<LockGuard<RecursiveMutex>, OptionalMoveBaseRecursiveMutexGuard>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseValueNode =
    OptionalMoveAssignBaseFalse<SmallVector<*mut ValueNode, 8>, OptionalMoveBaseValueNodePtrSmallVector>;

pub type OptionalMoveAssignBaseI8UniqueArray =
    OptionalMoveAssignBaseFalse<UniqueArray<i8>, OptionalMoveBaseI8UniqueArray>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseCppGCManagedPtr =
    OptionalMoveAssignBaseFalse<CppGCManagedPtr<NativeModule>, OptionalMoveBaseCppGCManagedPtr>;

#[cfg(feature = "testing")]
pub type OptionalMoveAssignBaseJSFunction =
    OptionalMoveAssignBaseFalse<DirectHandleVector<JSFunction>, OptionalMoveBaseJSFunctionDirectHandleVector>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseU16FastJsonStringifier =
    OptionalMoveAssignBaseFalse<FastJsonStringifier<u16>, OptionalMoveBaseU16FastJsonStringifier>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseWriteBarrierPromise = OptionalMoveAssignBaseFalse<
    WriteBarrierPromise,
    OptionalMoveBaseTrue<WriteBarrierPromise, OptionalCopyBaseWriteBarrierPromise>,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseBlockState =
    OptionalMoveAssignBaseFalse<ParserBaseBlockState<Parser>, OptionalMoveBaseBlockStateFalse>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseBlockState_2 =
    OptionalMoveAssignBaseFalse<ParserBaseBlockState<PreParser>, OptionalMoveBaseBlockStateFalse_2>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseVMStateGC =
    OptionalMoveAssignBaseFalse<VMState<{ StateTag::GC as u16 }>, OptionalMoveBaseVMStateGC>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseVMStateLOGGING =
    OptionalMoveAssignBaseFalse<VMState<{ StateTag::LOGGING as u16 }>, OptionalMoveBaseVMStateLOGGING>;

#[cfg(feature = "v8")]
impl OptionalMoveAssignBaseFalse<Zone, OptionalMoveBaseZone> {
    #[inline]
    pub unsafe fn construct_with_in_place_t_accounting_allocator<const N: usize>(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut AccountingAllocator,
        p3: *const [i8; N],
    ) {
        OptionalCopyAssignBaseFalse::<Zone, OptionalMoveBaseZone>::construct_with_in_place_t_accounting_allocator::<N>(
            this as *mut OptionalCopyAssignBaseFalse<Zone, OptionalMoveBaseZone>,
            p1,
            p2,
            p3,
        );
    }
}

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseBoolZoneList = OptionalMoveAssignBaseFalse<ZoneList<bool>, OptionalMoveBaseBoolZoneList>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseU8VectorZoneList =
    OptionalMoveAssignBaseFalse<ZoneList<Vector<u8>>, OptionalMoveBaseU8VectorZoneList>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseU16VectorZoneList =
    OptionalMoveAssignBaseFalse<ZoneList<Vector<u16>>, OptionalMoveBaseU16VectorZoneList>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseI32ZoneMap =
    OptionalMoveAssignBaseFalse<ZoneMapLess<i32, i32>, OptionalMoveBaseI32ZoneMap>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseU8ZoneVector = OptionalMoveAssignBaseFalse<ZoneVector<u8>, OptionalMoveBaseU8ZoneVector>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseCopyAssignable =
    OptionalMoveAssignBaseFalse<ZoneVector<CopyAssignable>, OptionalMoveBaseCopyAssignable>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseMoveAssignable =
    OptionalMoveAssignBaseFalse<ZoneVector<MoveAssignable>, OptionalMoveBaseMoveAssignable>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseNotAssignable =
    OptionalMoveAssignBaseFalse<ZoneVector<NotAssignable>, OptionalMoveBaseNotAssignable>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseTrivial = OptionalMoveAssignBaseFalse<ZoneVector<Trivial>, OptionalMoveBaseTrivial>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseBoolZoneVectorZoneVector =
    OptionalMoveAssignBaseFalse<ZoneVector<ZoneVector<bool>>, OptionalMoveBaseBoolZoneVectorZoneVector>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseAssemblerSimplifiedOptimizationReducer = OptionalMoveAssignBaseFalse<
    CatchScopeImpl<AssemblerSimplifiedOptimizationReducer>,
    OptionalMoveBaseAssemblerSimplifiedOptimizationReducer,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseAssemblerAssertTypesReducer = OptionalMoveAssignBaseFalse<
    CatchScopeImpl<AssemblerAssertTypesReducer>,
    OptionalMoveBaseAssemblerAssertTypesReducer,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseAssemblerBlockInstrumentationReducer = OptionalMoveAssignBaseFalse<
    CatchScopeImpl<AssemblerBlockInstrumentationReducer>,
    OptionalMoveBaseAssemblerBlockInstrumentationReducer,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseAssemblerBranchEliminationReducerMachineOptimizationReducer =
    OptionalMoveAssignBaseFalse<
        CatchScopeImpl<AssemblerBranchEliminationReducerMachineOptimizationReducer>,
        OptionalMoveBaseAssemblerBranchEliminationReducerMachineOptimizationReducer,
    >;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseAssemblerBranchEliminationReducer = OptionalMoveAssignBaseFalse<
    CatchScopeImpl<AssemblerBranchEliminationReducer>,
    OptionalMoveBaseAssemblerBranchEliminationReducer,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseAssemblerDeadCodeEliminationReducerStackCheckLoweringReducer =
    OptionalMoveAssignBaseFalse<
        CatchScopeImpl<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>,
        OptionalMoveBaseAssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
    >;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseAssemblerDeadCodeEliminationReducer = OptionalMoveAssignBaseFalse<
    CatchScopeImpl<AssemblerDeadCodeEliminationReducer>,
    OptionalMoveBaseAssemblerDeadCodeEliminationReducer,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseAssemblerDuplicationOptimizationReducer = OptionalMoveAssignBaseFalse<
    CatchScopeImpl<AssemblerDuplicationOptimizationReducer>,
    OptionalMoveBaseAssemblerDuplicationOptimizationReducer,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseAssemblerIfElseCascadeToSwitchReducer = OptionalMoveAssignBaseFalse<
    CatchScopeImpl<AssemblerIfElseCascadeToSwitchReducer>,
    OptionalMoveBaseAssemblerIfElseCascadeToSwitchReducer,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseAssemblerInstructionSelectionNormalizationReducer = OptionalMoveAssignBaseFalse<
    CatchScopeImpl<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>,
    OptionalMoveBaseAssemblerInstructionSelectionNormalizationReducer,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseAssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer =
    OptionalMoveAssignBaseFalse<
        CatchScopeImpl<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>,
        OptionalMoveBaseAssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
    >;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseAssemblerLateEscapeAnalysisReducerValueNumberingReducer = OptionalMoveAssignBaseFalse<
    CatchScopeImpl<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>,
    OptionalMoveBaseAssemblerLateEscapeAnalysisReducerValueNumberingReducer,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseAssemblerLateLoadEliminationReducerMachineOptimizationReducer =
    OptionalMoveAssignBaseFalse<
        CatchScopeImpl<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>,
        OptionalMoveBaseAssemblerLateLoadEliminationReducerMachineOptimizationReducer,
    >;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseAssemblerLateLoadEliminationReducer = OptionalMoveAssignBaseFalse<
    CatchScopeImpl<AssemblerLateLoadEliminationReducer>,
    OptionalMoveBaseAssemblerLateLoadEliminationReducer,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseAssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer =
    OptionalMoveAssignBaseFalse<
        CatchScopeImpl<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>,
        OptionalMoveBaseAssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
    >;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseAssemblerLoadStoreSimplificationReducer = OptionalMoveAssignBaseFalse<
    CatchScopeImpl<AssemblerLoadStoreSimplificationReducer>,
    OptionalMoveBaseAssemblerLoadStoreSimplificationReducer,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseAssemblerLoopOptimizationReducer = OptionalMoveAssignBaseFalse<
    CatchScopeImpl<AssemblerLoopOptimizationReducer>,
    OptionalMoveBaseAssemblerLoopOptimizationReducer,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseAssemblerLoopPeelingReducerMachineOptimizationReducer = OptionalMoveAssignBaseFalse<
    CatchScopeImpl<AssemblerLoopPeelingReducerMachineOptimizationReducer>,
    OptionalMoveBaseAssemblerLoopPeelingReducerMachineOptimizationReducer,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseAssemblerLoopPeelingReducer = OptionalMoveAssignBaseFalse<
    CatchScopeImpl<AssemblerLoopPeelingReducer>,
    OptionalMoveBaseAssemblerLoopPeelingReducer,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseAssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer =
    OptionalMoveAssignBaseFalse<
        CatchScopeImpl<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>,
        OptionalMoveBaseAssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
    >;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseAssemblerLoopStackCheckElisionReducerLoopUnrollingReducer = OptionalMoveAssignBaseFalse<
    CatchScopeImpl<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>,
    OptionalMoveBaseAssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseAssemblerMachineLoweringReducer = OptionalMoveAssignBaseFalse<
    CatchScopeImpl<AssemblerMachineLoweringReducer>,
    OptionalMoveBaseAssemblerMachineLoweringReducer,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseAssemblerMachineOptimizationReducerBranchEliminationReducer =
    OptionalMoveAssignBaseFalse<
        CatchScopeImpl<AssemblerMachineOptimizationReducerBranchEliminationReducer>,
        OptionalMoveBaseAssemblerMachineOptimizationReducerBranchEliminationReducer,
    >;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseAssemblerMachineOptimizationReducerMemoryOptimizationReducer =
    OptionalMoveAssignBaseFalse<
        CatchScopeImpl<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>,
        OptionalMoveBaseAssemblerMachineOptimizationReducerMemoryOptimizationReducer,
    >;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseAssemblerMachineOptimizationReducerValueNumberingReducer = OptionalMoveAssignBaseFalse<
    CatchScopeImpl<AssemblerMachineOptimizationReducerValueNumberingReducer>,
    OptionalMoveBaseAssemblerMachineOptimizationReducerValueNumberingReducer,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseAssemblerMachineOptimizationReducer = OptionalMoveAssignBaseFalse<
    CatchScopeImpl<AssemblerMachineOptimizationReducer>,
    OptionalMoveBaseAssemblerMachineOptimizationReducer,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseAssemblerMaglevAssertTypesReducer = OptionalMoveAssignBaseFalse<
    CatchScopeImpl<AssemblerMaglevAssertTypesReducer>,
    OptionalMoveBaseAssemblerMaglevAssertTypesReducer,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseAssemblerSelectLoweringReducer = OptionalMoveAssignBaseFalse<
    CatchScopeImpl<AssemblerSelectLoweringReducer>,
    OptionalMoveBaseAssemblerSelectLoweringReducer,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseAssemblerStoreStoreEliminationReducer = OptionalMoveAssignBaseFalse<
    CatchScopeImpl<AssemblerStoreStoreEliminationReducer>,
    OptionalMoveBaseAssemblerStoreStoreEliminationReducer,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseAssemblerTypedOptimizationsReducer = OptionalMoveAssignBaseFalse<
    CatchScopeImpl<AssemblerTypedOptimizationsReducer>,
    OptionalMoveBaseAssemblerTypedOptimizationsReducer,
>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseAssemblerValueNumberingReducer = OptionalMoveAssignBaseFalse<
    CatchScopeImpl<AssemblerValueNumberingReducer>,
    OptionalMoveBaseAssemblerValueNumberingReducer,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseAssemblerWasmInJSInliningReducer = OptionalMoveAssignBaseFalse<
    CatchScopeImpl<AssemblerWasmInJSInliningReducer>,
    OptionalMoveBaseAssemblerWasmInJSInliningReducer,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseAssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer =
    OptionalMoveAssignBaseFalse<
        CatchScopeImpl<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
        OptionalMoveBaseAssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
    >;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignBaseAssemblerWasmLoadEliminationReducer = OptionalMoveAssignBaseFalse<
    CatchScopeImpl<AssemblerWasmLoadEliminationReducer>,
    OptionalMoveBaseAssemblerWasmLoadEliminationReducer,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseAssemblerWasmLoweringReducerMachineOptimizationReducer = OptionalMoveAssignBaseFalse<
    CatchScopeImpl<AssemblerWasmLoweringReducerMachineOptimizationReducer>,
    OptionalMoveBaseAssemblerWasmLoweringReducerMachineOptimizationReducer,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseAssemblerWasmLoweringReducerStringEscapeAnalysisReducer = OptionalMoveAssignBaseFalse<
    CatchScopeImpl<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
    OptionalMoveBaseAssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseAssemblerWasmRevecReducer =
    OptionalMoveAssignBaseFalse<CatchScopeImpl<AssemblerWasmRevecReducer>, OptionalMoveBaseAssemblerWasmRevecReducer>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseAssemblerWasmShuffleReducer = OptionalMoveAssignBaseFalse<
    CatchScopeImpl<AssemblerWasmShuffleReducer>,
    OptionalMoveBaseAssemblerWasmShuffleReducer,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseAssembler =
    OptionalMoveAssignBaseFalse<CatchScopeImpl<AssemblerGraphVisitor>, OptionalMoveBaseAssembler>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseAssemblerGraphVisitor =
    OptionalMoveAssignBaseFalse<CatchScopeImpl<AssemblerGraphVisitor_2>, OptionalMoveBaseAssemblerGraphVisitor>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseAssemblerDataViewLoweringReducer = OptionalMoveAssignBaseFalse<
    CatchScopeImpl<AssemblerDataViewLoweringReducerVariableReducer>,
    OptionalMoveBaseAssemblerDataViewLoweringReducer,
>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseOperationStateLiveness =
    OptionalMoveAssignBaseFalse<FixedOpIndexSidetable<OperationStateLiveness>, OptionalMoveBaseOperationStateLiveness>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBasePendingSplice =
    OptionalMoveAssignBaseFalse<PendingSplice<MaglevGraphBuilder>, OptionalMoveBasePendingSplice>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBasePendingSplice_2 =
    OptionalMoveAssignBaseFalse<PendingSplice<MaglevGraphOptimizer>, OptionalMoveBasePendingSplice_2>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBasePendingSplice_3 =
    OptionalMoveAssignBaseFalse<PendingSplice<MaglevPhiRepresentationSelector>, OptionalMoveBasePendingSplice_3>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBasePendingSplice_4 =
    OptionalMoveAssignBaseFalse<PendingSplice<MaglevRangeVerificationProcessor>, OptionalMoveBasePendingSplice_4>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBasePendingSplice_5 =
    OptionalMoveAssignBaseFalse<PendingSplice<RecomputeKnownNodeAspectsProcessor>, OptionalMoveBasePendingSplice_5>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBasePendingSplice_6 =
    OptionalMoveAssignBaseFalse<PendingSplice<TruncationProcessor>, OptionalMoveBasePendingSplice_6>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseMaglevGraphBuilder =
    OptionalMoveAssignBaseFalse<MapInference<MaglevGraphBuilder>, OptionalMoveBaseMaglevGraphBuilder>;

#[cfg(feature = "v8")]
pub type OptionalMoveAssignBaseSubgraphBaseLabel = OptionalMoveAssignBaseFalse<
    SubgraphBaseLabel<MaglevSubGraphBuilder, MaglevGraphBuilder>,
    OptionalMoveBaseSubgraphBaseLabel,
>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveAssignBaseLocalLabel =
    OptionalMoveAssignBaseFalse<Binding<LocalLabel>, OptionalMoveBaseLocalLabelBinding>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveAssignBaseGenericType =
    OptionalMoveAssignBaseFalse<SpecializationKey<GenericType>, OptionalMoveBaseGenericTypeSpecializationKey>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveAssignBaseTypePtrStack =
    OptionalMoveAssignBaseFalse<Stack<*const types::Type>, OptionalMoveBaseTypePtrStack>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveAssignBaseStringStack =
    OptionalMoveAssignBaseFalse<Stack<basic_string<i8>>, OptionalMoveBaseStringStack>;

#[cfg(feature = "torque_base")]
pub type OptionalMoveAssignBaseDefinitionLocation =
    OptionalMoveAssignBaseFalse<Stack<DefinitionLocation>, OptionalMoveBaseDefinitionLocationStack>;

impl<T: Copy, U: Copy>
    OptionalMoveAssignBaseFalse<pair<T, U>, OptionalMoveBaseTrue<pair<T, U>, __optional_copy_base<pair<T, U>>>>
{
    #[inline]
    pub unsafe fn assign_move_pair___optional_move_assign_base_move(this: *mut Self, __opt: *mut Self) -> *mut Self {
        __optional_storage_base::<pair<T, U>, OptionalDestructBaseTrue<pair<T, U>>>::__assign_from_pair___optional_move_assign_base(&raw mut (*this).base.base.base.base, __opt);
        this
    }
}

pub trait AssignMove: Sized {
    unsafe fn assign_move(this: *mut Self, __opt: *mut Self) -> *mut Self;
}

impl<_Tp: Copy> AssignMove
    for OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>
where
    __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>: AssignFrom<_Tp, Self>,
{
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, __opt: *mut Self) -> *mut Self {
        OptionalMoveAssignBaseFalse::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::assign_move(
            this, __opt,
        )
    }
}

impl<T: Copy, U: Copy> AssignMove
    for OptionalMoveAssignBaseFalse<pair<T, U>, OptionalMoveBaseTrue<pair<T, U>, __optional_copy_base<pair<T, U>>>>
{
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, __opt: *mut Self) -> *mut Self {
        OptionalMoveAssignBaseFalse::<pair<T, U>, OptionalMoveBaseTrue<pair<T, U>, __optional_copy_base<pair<T, U>>>>::assign_move_pair___optional_move_assign_base_move(this, __opt)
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
    pub _of: std::marker::PhantomData<_Tp>,
}

impl<_Tp: Copy, T: Copy> optional_2<_Tp, T> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        T: Destroy,
    {
        OptionalMoveAssignBaseFalse::<_Tp, T>::destroy(this as *mut OptionalMoveAssignBaseFalse<_Tp, T>);
    }

    #[inline]
    pub unsafe fn new() -> Self
    where
        T: New,
    {
        Self { base: OptionalMoveAssignBaseFalse::<_Tp, T>::new(), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_nullopt_t(p1: nullopt_t) -> Self
    where
        T: New,
    {
        Self { base: OptionalMoveAssignBaseFalse::<_Tp, T>::new(), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_2(__v: _Tp) -> Self
    where
        T: New_3<_Tp, *const _Tp>,
    {
        Self {
            base: OptionalMoveAssignBaseFalse::<_Tp, T>::with_in_place_t::<_Tp, *const _Tp>(IN_PLACE, __v),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn assign_optional(this: *mut Self, p1: *const Self) -> *mut Self
    where
        OptionalCopyAssignBaseFalse<_Tp, T>: Assign_2,
    {
        OptionalMoveAssignBaseFalse::<_Tp, T>::assign(
            this as *mut OptionalMoveAssignBaseFalse<_Tp, T>,
            p1 as *const OptionalMoveAssignBaseFalse<_Tp, T>,
        );
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self
    where
        OptionalMoveAssignBaseFalse<_Tp, T>: AssignMove,
    {
        <OptionalMoveAssignBaseFalse<_Tp, T> as AssignMove>::assign_move(
            this as *mut OptionalMoveAssignBaseFalse<_Tp, T>,
            p1 as *mut OptionalMoveAssignBaseFalse<_Tp, T>,
        );
        this
    }
}

#[cfg(feature = "v8")]
pub type OptionalInternalScope = optional_2<
    StatsCollectorInternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>,
    OptionalMoveBaseInternalScope,
>;

#[cfg(feature = "unittests")]
pub type OptionalStringDictionaryEntry =
    optional_2<DictionaryEntry<basic_string<i8>>, OptionalMoveBaseStringDictionaryEntry>;

#[cfg(feature = "unittests")]
pub type OptionalI32VectorDictionaryEntry =
    optional_2<DictionaryEntry<VectorI32Allocator>, OptionalMoveBaseI32VectorDictionaryEntry>;

#[cfg(feature = "unittests")]
pub type OptionalU8VectorDictionaryEntry =
    optional_2<DictionaryEntry<VectorWasmType>, OptionalMoveBaseU8VectorDictionaryEntry>;

#[cfg(feature = "unittests")]
pub type OptionalU16VectorDictionaryEntry =
    optional_2<DictionaryEntry<VectorU16Allocator>, OptionalMoveBaseU16VectorDictionaryEntry>;

pub type OptionalI32Array = optional<array<i32, 4>>;

pub type OptionalU8Array = optional<array<u8, 16>>;

#[cfg(feature = "unittests")]
pub type OptionalFn = optional_2<function<*mut VectorStringMapAllocator>, OptionalMoveBaseFnFunction>;

pub type OptionalFn_2 = optional_2<function<*mut VectorI32SetAllocator>, OptionalMoveBaseFnFunction_2>;

pub type OptionalFn_3 = optional_2<function<*mut VectorStringAllocator>, OptionalMoveBaseFnFunction_3>;

#[cfg(feature = "unittests")]
pub type OptionalFn_4 = optional_2<function<*mut VectorValueVectorAllocator>, OptionalMoveBaseFnFunction_4>;

pub type OptionalFn_5 = optional_2<function<*mut VectorI32VectorAllocator>, OptionalMoveBaseFnFunction_5>;

pub type OptionalFn_6 = optional_2<function<*mut VectorU8VectorAllocator>, OptionalMoveBaseFnFunction_6>;

pub type OptionalFn_7 = optional_2<function<*mut VectorU16VectorAllocator>, OptionalMoveBaseFnFunction_7>;

pub type OptionalFn_8 = optional_2<function<*mut VectorDriverActionSpecVectorAllocator>, OptionalMoveBaseFnFunction_8>;

pub type OptionalFn_9 = optional_2<function<*mut VectorEdgeSpecVectorAllocator>, OptionalMoveBaseFnFunction_9>;

pub type OptionalFn_10 =
    optional_2<function<*mut VectorSourceModuleSpecVectorAllocator>, OptionalMoveBaseFnFunction_10>;

pub type OptionalFn_11 = optional_2<function<*mut VectorStmtSpecVectorAllocator>, OptionalMoveBaseFnFunction_11>;

pub type OptionalFn_12 =
    optional_2<function<*mut VectorSyntheticModuleKindVectorAllocator>, OptionalMoveBaseFnFunction_12>;

#[cfg(feature = "unittests")]
pub type OptionalFn_13 = optional_2<function<*mut VectorFuzzBinopOpVectorAllocator>, OptionalMoveBaseFnFunction_13>;

#[cfg(feature = "unittests")]
pub type OptionalFn_14 = optional_2<function<*mut VectorFieldTypeVectorAllocator>, OptionalMoveBaseFnFunction_14>;

#[cfg(feature = "unittests")]
pub type OptionalFn_15 = optional_2<function<*mut VectorModuleVectorAllocator>, OptionalMoveBaseFnFunction_15>;

#[cfg(feature = "unittests")]
pub type OptionalFn_16 = optional_2<function<*mut VectorRecursionGroupVectorAllocator>, OptionalMoveBaseFnFunction_16>;

#[cfg(feature = "unittests")]
pub type OptionalFn_17 = optional_2<function<*mut VectorSubTypeVectorAllocator>, OptionalMoveBaseFnFunction_17>;

#[cfg(feature = "unittests")]
pub type OptionalFn_18 = optional_2<function<*mut VectorValTypeVectorAllocator>, OptionalMoveBaseFnFunction_18>;

#[cfg(feature = "torque_base")]
pub type OptionalFn_19 = optional_2<function<*mut LocationReference>, OptionalMoveBaseFnFunction_19>;

#[cfg(feature = "v8")]
pub type OptionalFn_20 = optional_2<function<*const __policy_storage, *mut Node>, OptionalMoveBaseFnFunction_21>;

impl<T: Copy>
    optional_2<
        list<T, allocator<T>>,
        __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
    >
{
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self) {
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
    pub unsafe fn emplace_list_2(this: *mut Self, __args: *mut list<T, allocator<T>>) -> *mut list<T, allocator<T>> {
        __optional_destruct_base::<list<T, allocator<T>>>::reset_2(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>::__construct_list(&raw mut (*this).base.base.base.base.base, __args);
        __optional_storage_base::<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>::__get(
            &raw mut (*this).base.base.base.base.base,
        )
    }
}

pub type OptionalI32Pair = optional_2<pair<i32, i32>, OptionalMoveBaseI32Pair>;

pub type OptionalU32Pair = optional_2<pair<u32, u32>, OptionalMoveBaseU32Pair>;

pub type OptionalUsize = optional_2<pair<usize, usize>, OptionalMoveBaseUsizePair>;

#[cfg(feature = "v8")]
pub type OptionalMaybeObjectHandle =
    optional_2<pair<MaybeObjectHandle, MaybeObjectHandle>, OptionalMoveBaseMaybeObjectHandle>;

pub type OptionalJitPageReference =
    optional_2<pair<JitPageReference, JitPageReference>, OptionalMoveBaseJitPageReferencePair>;

#[cfg(feature = "v8")]
pub type OptionalContextRef = optional_2<pair<ContextRef, usize>, OptionalMoveBaseContextRef>;

#[cfg(feature = "v8")]
pub type OptionalNodeU32 = optional_2<pair<*mut Node, u32>, OptionalMoveBaseNodePtrPairU32>;

#[cfg(feature = "v8")]
pub type OptionalNodeUsize = optional_2<pair<*mut Node, usize>, OptionalMoveBaseNodePtrPairUsize>;

#[cfg(feature = "v8")]
pub type OptionalUseInterval = optional_2<pair<UseInterval, UseInterval>, OptionalMoveBaseUseInterval>;

#[cfg(feature = "v8")]
pub type OptionalModuleTypeIndex = optional_2<pair<ModuleTypeIndex, u32>, OptionalMoveBaseModuleTypeIndexPair>;

#[cfg(feature = "v8")]
pub type OptionalWasmWrapperHandle = optional_2<shared_ptr<WasmWrapperHandle>, OptionalMoveBaseWasmWrapperHandle>;

pub type OptionalStringBasicString = optional_2<basic_string<i8>, OptionalMoveBaseStringBasicString>;

pub type OptionalStringView = optional<basic_string_view<i8, CharTraitsI8>>;

pub type OptionalBoolTuple = optional_2<tuple<bool>, OptionalMoveBaseBoolTuple>;

pub type OptionalI8Tuple = optional_2<tuple<i8>, OptionalMoveBaseI8Tuple>;

pub type OptionalF64 = optional_2<tuple<f64>, OptionalMoveBaseF64Tuple>;

#[cfg(feature = "unittests")]
pub type OptionalCopyableAnyTupleCopyableAny =
    optional_2<tuple_2<CopyableAny, CopyableAny>, OptionalMoveBaseCopyableAnyTupleCopyableAny>;

#[cfg(feature = "unittests")]
pub type OptionalCopyableAnyTuple = optional_2<tuple<CopyableAny>, OptionalMoveBaseCopyableAnyTuple>;

#[cfg(feature = "unittests")]
pub type OptionalElementOfImplCorpusTypeTupleCopyableAny = optional_2<
    tuple_2<ElementOfImplCorpusType, CopyableAny>,
    OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAny_2,
>;

impl<T: Copy>
    optional_2<tuple_2<usize, T>, __optional_move_base<tuple_2<usize, T>, __optional_destruct_base<tuple_2<usize, T>>>>
{
    #[inline]
    pub unsafe fn destroy_3(this: *mut Self)
    where
        T: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        OptionalMoveAssignBaseFalse::<
            tuple_2<usize, T>,
            __optional_move_base<tuple_2<usize, T>, __optional_destruct_base<tuple_2<usize, T>>>,
        >::destroy_3(
            this as *mut OptionalMoveAssignBaseFalse<
                tuple_2<usize, T>,
                __optional_move_base<tuple_2<usize, T>, __optional_destruct_base<tuple_2<usize, T>>>,
            >,
        );
    }
}

pub type OptionalElementOfImplCorpusTypeTupleU8 =
    optional_2<tuple_2<ElementOfImplCorpusType, u8>, OptionalMoveBaseElementOfImplCorpusTypeTupleU8>;

pub type OptionalElementOfImplCorpusTypeTuple = optional_2<tuple<usize>, OptionalMoveBaseElementOfImplCorpusTypeTuple>;

pub type OptionalI32Tuple = optional_2<tuple<i32>, OptionalMoveBaseI32Tuple>;

#[cfg(feature = "unittests")]
pub type OptionalCopyableAnyListTuple = optional_2<tuple<ListCopyableAny>, OptionalMoveBaseCopyableAnyListTuple>;

pub type OptionalI32ListTuple = optional_2<tuple_2<ListI32Allocator, ListI32Allocator>, OptionalMoveBaseI32ListTuple>;

impl<T: Copy>
    optional_2<
        tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>,
        __optional_move_base<
            tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>,
            __optional_destruct_base<tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn destroy_4(this: *mut Self) {
        OptionalMoveAssignBaseFalse::<
            tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>,
            __optional_move_base<
                tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>,
                __optional_destruct_base<tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>>,
            >,
        >::destroy_4(
            this as *mut OptionalMoveAssignBaseFalse<
                tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>,
                __optional_move_base<
                    tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>,
                    __optional_destruct_base<tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>>,
                >,
            >,
        );
    }
}

#[cfg(feature = "unittests")]
pub type OptionalStringTupleListTuple = optional_2<tuple<ListString>, OptionalMoveBaseStringTupleListTuple>;

#[cfg(feature = "unittests")]
pub type OptionalElementOfImplCorpusTypeTupleVariantTupleListTuple = optional_2<
    tuple_2<
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
    >,
    OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleListTuple,
>;

#[cfg(feature = "unittests")]
pub type OptionalTupleListTupleVariantTupleListTuple =
    optional_2<tuple_2<ListVariant, ElementOfImplCorpusType>, OptionalMoveBaseTupleListTupleVariantTupleListTuple>;

impl<T: Copy, U: Copy>
    optional_2<tuple_2<T, U>, __optional_move_base<tuple_2<T, U>, __optional_destruct_base<tuple_2<T, U>>>>
{
    #[inline]
    pub unsafe fn destroy_5(this: *mut Self)
    where
        T: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        OptionalMoveAssignBaseFalse::<
            tuple_2<T, U>,
            __optional_move_base<tuple_2<T, U>, __optional_destruct_base<tuple_2<T, U>>>,
        >::destroy_5(
            this as *mut OptionalMoveAssignBaseFalse<
                tuple_2<T, U>,
                __optional_move_base<tuple_2<T, U>, __optional_destruct_base<tuple_2<T, U>>>,
            >,
        );
    }
}

#[cfg(feature = "unittests")]
pub type OptionalTupleVariantTupleVariantTupleListTuple = optional_2<
    tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
    OptionalMoveBaseTupleVariantTupleVariantTupleListTuple,
>;

#[cfg(feature = "unittests")]
pub type OptionalVariant = optional_2<tuple<ListTuple>, OptionalMoveBaseVariantTupleListTupleVariantListTuple>;

pub type OptionalStringTuple = optional_2<tuple<basic_string<i8>>, OptionalMoveBaseStringTupleI8>;

#[cfg(feature = "unittests")]
pub type OptionalCopyableAnyTupleTuple = optional_2<tuple<tuple<CopyableAny>>, OptionalMoveBaseCopyableAnyTupleTuple>;

pub type OptionalElementOfImplCorpusTypeTupleTuple =
    optional_2<tuple<tuple<usize>>, OptionalMoveBaseElementOfImplCorpusTypeTupleTuple>;

pub type OptionalU8TupleListTupleListTupleTuple =
    optional_2<tuple<TupleElementOfImplCorpusTypeListU8>, OptionalMoveBaseU8TupleListTupleListTupleTuple>;

#[cfg(feature = "unittests")]
pub type OptionalI8VariantTuple = optional_2<tuple<VariantElementOfImplCorpusTypeI8>, OptionalMoveBaseI8VariantTuple>;

#[cfg(feature = "unittests")]
pub type OptionalElementOfImplCorpusTypeTupleVariantTuple = optional_2<
    tuple<VariantElementOfImplCorpusTypeVariantTuple>,
    OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTuple,
>;

#[cfg(feature = "unittests")]
pub type OptionalElementOfImplCorpusTypeTupleVariantTupleVariantTuple = optional_2<
    tuple_2<VariantElementOfImplCorpusTypeTupleTuple, bool>,
    OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleVariantTuple,
>;

#[cfg(feature = "unittests")]
pub type OptionalFlag = optional_2<tuple<VariantFlag>, OptionalMoveBaseFlagVariantTuple>;

pub type OptionalI32VectorTuple = optional_2<tuple_2<VectorI32Allocator, i32>, OptionalMoveBaseI32VectorTuple>;

pub type OptionalU8Tuple = optional_2<tuple_2<u8, ElementOfImplCorpusType>, OptionalMoveBaseU8Tuple>;

pub type OptionalU32Tuple = optional_2<tuple<u32>, OptionalMoveBaseU32Tuple>;

#[cfg(feature = "v8")]
pub type OptionalMap = optional_2<tuple<V<Map>>, OptionalMoveBaseMapVTuple>;

impl<T: Copy>
    optional_2<
        unique_ptr<T, default_delete<T>>,
        __optional_move_base<
            unique_ptr<T, default_delete<T>>,
            __optional_destruct_base<unique_ptr<T, default_delete<T>>>,
        >,
    >
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn destroy_6(this: *mut Self)
    where
        T: OperatorDelete,
    {
        OptionalMoveAssignBaseFalse::<
            unique_ptr<T, default_delete<T>>,
            __optional_move_base<
                unique_ptr<T, default_delete<T>>,
                __optional_destruct_base<unique_ptr<T, default_delete<T>>>,
            >,
        >::destroy_6(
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

impl<T: Copy>
    optional_2<
        vector<T, allocator<T>>,
        __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
    >
{
    #[inline]
    pub unsafe fn destroy_7(this: *mut Self) {
        OptionalMoveAssignBaseFalse::<
            vector<T, allocator<T>>,
            __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
        >::destroy_7(
            this as *mut OptionalMoveAssignBaseFalse<
                vector<T, allocator<T>>,
                __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
            >,
        );
    }
}

#[cfg(feature = "v8")]
pub type OptionalNativeModule = optional_2<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule>;

#[cfg(feature = "v8")]
pub type OptionalJSRegExpFlag = optional<Flags<JSRegExpFlag, u32>>;

pub type OptionalMutexGuard = optional_2<LockGuard<Mutex>, OptionalMoveBaseMutexGuard>;

pub type OptionalRecursiveMutexGuard = optional_2<LockGuard<RecursiveMutex>, OptionalMoveBaseRecursiveMutexGuard>;

#[cfg(feature = "v8")]
pub type OptionalValueNode = optional_2<SmallVector<*mut ValueNode, 8>, OptionalMoveBaseValueNodePtrSmallVector>;

#[cfg(feature = "v8")]
pub type OptionalJSDispatchHandle = optional<StrongAlias<JSDispatchHandleAliasTag, u32>>;

#[cfg(feature = "v8")]
pub type OptionalResizableFlag = optional<StrongAlias<ResizableFlagTag, bool>>;

pub type OptionalI8UniqueArray = optional_2<UniqueArray<i8>, OptionalMoveBaseI8UniqueArray>;

#[cfg(feature = "unittests")]
pub type OptionalCppGCManagedPtr = optional_2<CppGCManagedPtr<NativeModule>, OptionalMoveBaseCppGCManagedPtr>;

impl<_Tp: Copy> optional_2<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>> {
    #[inline]
    pub unsafe fn destroy_8(this: *mut Self) {
        OptionalMoveAssignBaseFalse::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::destroy_8(
            this as *mut OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        OptionalMoveAssignBaseFalse::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::construct(
            this as *mut OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>,
        );
    }

    #[inline]
    pub unsafe fn construct_copy_optional(this: *mut Self, p1: *const Self)
    where
        __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>:
            ConstructFrom<_Tp, *const OptionalCopyBaseFalse<_Tp, __optional_destruct_base<_Tp>>>,
    {
        OptionalMoveAssignBaseFalse::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::construct_copy(
            this as *mut OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>,
            p1 as *const OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>,
        );
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self)
    where
        _Tp: ConstructCopy<*const _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        OptionalMoveAssignBaseFalse::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::construct_copy_optional_move_assign_base(this as *mut OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>, p1 as *const OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>);
    }

    #[inline]
    pub unsafe fn construct_move_optional_move(this: *mut Self, p1: *mut Self)
    where
        _Tp: ConstructCopy<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        OptionalMoveAssignBaseFalse::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::construct_move_optional_move_assign_base_move(this as *mut OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>, p1 as *mut OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>);
    }

    #[inline]
    pub unsafe fn construct_move_optional_move_2(this: *mut Self, p1: *mut Self)
    where
        _Tp: modules_fuzztest::New<*mut _Tp, false, (), (), (), false>,
    {
        OptionalMoveAssignBaseFalse::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::construct_move(
            this as *mut OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>,
            p1 as *mut OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>,
        );
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn construct_move_optional_move_3(this: *mut Self, p1: *mut Self)
    where
        _Tp: modules_fuzztest::New<*mut _Tp, false, (), (), (), false>,
    {
        OptionalMoveAssignBaseFalse::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::construct_move_optional_move_assign_base_move_2(this as *mut OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>, p1 as *mut OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>);
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self)
    where
        _Tp: ConstructCopy<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        OptionalMoveAssignBaseFalse::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::construct_move_optional_move_assign_base_move_3(this as *mut OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>, p1 as *mut OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>);
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn construct_move_optional_move_4(this: *mut Self, p1: *mut Self)
    where
        _Tp: ConstructCopy<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        OptionalMoveAssignBaseFalse::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::construct_move_optional_move_assign_base_move_4(this as *mut OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>, p1 as *mut OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>);
    }

    #[inline]
    pub unsafe fn construct_from_nullopt_t(this: *mut Self, p1: nullopt_t) {
        OptionalMoveAssignBaseFalse::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::construct(
            this as *mut OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>,
        );
    }

    #[inline]
    pub unsafe fn construct_from_v_ref(this: *mut Self, __v: *mut _Tp)
    where
        _Tp: ConstructCopy<*const _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        OptionalMoveAssignBaseFalse::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::construct_with_in_place_t_in_place_t_ref(this as *mut OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>, IN_PLACE, __v);
    }

    #[inline]
    pub unsafe fn construct_from_v(this: *mut Self, __v: *mut _Tp)
    where
        _Tp: ConstructCopy<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        OptionalMoveAssignBaseFalse::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::construct_with_in_place_t::<*mut _Tp, _Tp, 0>(this as *mut OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>, IN_PLACE, __v);
    }

    #[inline]
    pub unsafe fn from_v_ref(__v: *mut _Tp) -> Self
    where
        _Tp: modules_fuzztest::New<*const _Tp, false, (), (), (), false>,
    {
        Self { base: OptionalMoveAssignBaseFalse::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::with_in_place_t_in_place_t_ref(IN_PLACE, __v), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v(__v: *mut _Tp) -> Self
    where
        _Tp: modules_fuzztest::New<*mut _Tp, false, (), (), (), false>,
    {
        Self { base: OptionalMoveAssignBaseFalse::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::with_in_place_t::<*mut _Tp, _Tp>(IN_PLACE, __v), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn construct_from_v_2<T: Copy>(this: *mut Self, __v: *mut T)
    where
        _Tp: Construct_13<T>,
    {
        OptionalMoveAssignBaseFalse::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::construct_with_in_place_t_in_place_t::<T>(this as *mut OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>, IN_PLACE, __v);
    }

    #[inline]
    pub unsafe fn construct_from_v_3(this: *mut Self, __v: *const _Tp)
    where
        _Tp: ConstructCopy<*const _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        OptionalMoveAssignBaseFalse::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::construct_with_in_place_t::<*const _Tp, *const _Tp, 0>(this as *mut OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>, IN_PLACE, __v);
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: nullopt_t) -> *mut Self
    where
        _Tp: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        __optional_destruct_base::<_Tp>::reset(&raw mut (*this).base.base.base.base.base.base);
        this
    }

    #[inline]
    pub unsafe fn assign_2(this: *mut Self, p1: nullopt_t) -> *mut Self
    where
        _Tp: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        __optional_destruct_base::<_Tp>::reset(this as *mut __optional_destruct_base<_Tp>);
        this
    }

    #[inline]
    pub unsafe fn assign_move_optional_move(this: *mut Self, p1: *mut Self) -> *mut Self
    where
        _Tp: modules_fuzztest::AssignMove<*mut _Tp, (), ()>
            + ConstructCopy<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0>
            + modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        OptionalMoveAssignBaseFalse::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::assign_move_optional_move_assign_base_move(this as *mut OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>, p1 as *mut OptionalMoveAssignBaseFalse<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>);
        this
    }

    /// LWG2756
    #[inline]
    pub unsafe fn assign_v_2<T: Copy>(this: *mut Self, __v: T) -> *mut Self
    where
        _Tp: modules_fuzztest::AssignMove<T, (), ()> + modules_fuzztest::New<T, false, (), (), (), false>,
    {
        if __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::has_value_2(
            &raw const (*this).base.base.base.base.base,
        ) {
            <_Tp as modules_fuzztest::AssignMove<T, (), ()>>::assign_move(
                __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get(
                    &raw mut (*this).base.base.base.base.base,
                ),
                __v,
            );
        } else {
            __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__construct_8::<T>(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn assign_v<T: Copy>(this: *mut Self, __v: T) -> *mut Self
    where
        _Tp: modules_fuzztest::AssignMove<T, (), ()> + ConstructCopy<T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        if __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::has_value_2(
            &raw const (*this).base.base.base.base.base,
        ) {
            <_Tp as modules_fuzztest::AssignMove<T, (), ()>>::assign_move(
                __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get(
                    &raw mut (*this).base.base.base.base.base,
                ),
                __v,
            );
        } else {
            __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__construct_9::<T>(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn assign_v_3<T: Copy>(this: *mut Self, __v: T) -> *mut Self
    where
        _Tp: modules_fuzztest::AssignMove<T, (), ()> + ConstructCopy<T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        if __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::has_value_2(
            &raw const (*this).base.base.base.base.base,
        ) {
            <_Tp as modules_fuzztest::AssignMove<T, (), ()>>::assign_move(
                __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get(
                    &raw mut (*this).base.base.base.base.base,
                ),
                __v,
            );
        } else {
            __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__construct_13::<T>(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn assign_v_move(this: *mut Self, __v: *mut _Tp) -> *mut Self
    where
        _Tp: utils::AssignMove + modules_fuzztest::New<*mut _Tp, false, (), (), (), false>,
    {
        if __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::has_value_2(
            &raw const (*this).base.base.base.base.base,
        ) {
            <_Tp as utils::AssignMove>::assign_move(
                __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get(
                    &raw mut (*this).base.base.base.base.base,
                ),
                __v,
            );
        } else {
            __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__construct_10::<*mut _Tp>(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn assign_v_move_2(this: *mut Self, __v: *mut _Tp) -> *mut Self
    where
        _Tp: modules_fuzztest::AssignMove<*mut _Tp, (), ()>
            + ConstructCopy<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        if __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::has_value_2(
            this as *const __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>,
        ) {
            <_Tp as modules_fuzztest::AssignMove<*mut _Tp, (), ()>>::assign_move(
                __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get(
                    this as *mut __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>,
                ),
                __v,
            );
        } else {
            __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__construct_13::<*mut _Tp>(
                this as *mut __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>,
                __v,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn assign_v_ref_2(this: *mut Self, __v: *mut _Tp) -> *mut Self
    where
        _Tp: modules_fuzztest::AssignMove<*const _Tp, (), ()>
            + ConstructCopy<*const _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        if __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::has_value_2(
            &raw const (*this).base.base.base.base.base,
        ) {
            <_Tp as modules_fuzztest::AssignMove<*const _Tp, (), ()>>::assign_move(
                __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get(
                    &raw mut (*this).base.base.base.base.base,
                ),
                __v,
            );
        } else {
            __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__construct_ref_2(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn assign_v_ref(this: *mut Self, __v: *mut _Tp) -> *mut Self
    where
        _Tp: modules_fuzztest::AssignMove<*const _Tp, (), ()>
            + ConstructCopy<*const _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        if __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::has_value_2(
            &raw const (*this).base.base.base.base.base,
        ) {
            <_Tp as modules_fuzztest::AssignMove<*const _Tp, (), ()>>::assign_move(
                __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get(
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
    pub unsafe fn assign_v_ref_3(this: *mut Self, __v: *mut _Tp) -> *mut Self
    where
        _Tp: modules_fuzztest::AssignMove<*const _Tp, (), ()>
            + ConstructCopy<*const _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        if __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::has_value_2(
            this as *const __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>,
        ) {
            <_Tp as modules_fuzztest::AssignMove<*const _Tp, (), ()>>::assign_move(
                __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get(
                    this as *mut __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>,
                ),
                __v,
            );
        } else {
            __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__construct_ref(
                this as *mut __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>,
                __v,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn emplace_0_move<T: Copy, _Args1: Copy>(
        this: *mut Self,
        __args: *const T,
        __args_2: *mut _Args1,
    ) -> *mut _Tp
    where
        __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>: Construct<T, _Args1, *const T, _Args1>,
        _Tp: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        __optional_destruct_base::<_Tp>::reset(&raw mut (*this).base.base.base.base.base.base);
        <__optional_storage_base<_Tp, __optional_destruct_base<_Tp>> as Construct<T, _Args1, *const T, _Args1>>::__construct(&raw mut (*this).base.base.base.base.base, *__args, *__args_2);
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get(&raw mut (*this).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn emplace_move(this: *mut Self, __args: *mut _Tp) -> *mut _Tp
    where
        _Tp: modules_fuzztest::New<*mut _Tp, false, (), (), (), false> + modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        __optional_destruct_base::<_Tp>::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__construct_8::<*mut _Tp>(
            &raw mut (*this).base.base.base.base.base,
            __args,
        );
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get(&raw mut (*this).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn emplace_move_2(this: *mut Self, __args: *mut _Tp) -> *mut _Tp
    where
        _Tp: ConstructCopy<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0>
            + modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        __optional_destruct_base::<_Tp>::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__construct_9::<*mut _Tp>(
            &raw mut (*this).base.base.base.base.base,
            __args,
        );
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get(&raw mut (*this).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn emplace_list(this: *mut Self, __args: *mut _Tp) -> *mut _Tp
    where
        _Tp: ConstructCopy<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0>
            + modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        __optional_destruct_base::<_Tp>::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__construct_list(
            &raw mut (*this).base.base.base.base.base,
            __args,
        );
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get(&raw mut (*this).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn emplace_0<T: Copy, U: Copy, V: Copy, _Args1: Copy>(
        this: *mut Self,
        __args: *mut T,
        __args_2: *mut U,
    ) -> *mut _Tp
    where
        _Tp: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
        __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>: Construct_4<T, U, *mut V, _Args1>,
    {
        __optional_destruct_base::<_Tp>::reset(this as *mut __optional_destruct_base<_Tp>);
        <__optional_storage_base<_Tp, __optional_destruct_base<_Tp>> as Construct_4<T, U, *mut V, _Args1>>::__construct(
            this as *mut __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>,
            *__args,
            *__args_2,
        );
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get(
            this as *mut __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>,
        )
    }

    #[inline]
    pub unsafe fn emplace_in_place_index_t<const N: usize, _Args1: Copy>(
        this: *mut Self,
        __args: *const in_place_index_t<N>,
        __args_2: *mut _Args1,
    ) -> *mut _Tp
    where
        __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>:
            Construct<in_place_index_t<N>, *mut _Args1, *const in_place_index_t<N>, _Args1>,
        _Tp: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        __optional_destruct_base::<_Tp>::reset(&raw mut (*this).base.base.base.base.base.base);
        <__optional_storage_base<_Tp, __optional_destruct_base<_Tp>> as Construct<
            in_place_index_t<N>,
            *mut _Args1,
            *const in_place_index_t<N>,
            _Args1,
        >>::__construct(&raw mut (*this).base.base.base.base.base, *__args, __args_2);
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get(&raw mut (*this).base.base.base.base.base)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_3<T: Copy>(this: *mut Self, __args: *mut *mut T) -> *mut _Tp
    where
        _Tp: modules_fuzztest::Destroy<(), (), (), 0, 0, 0> + v8_locker::Construct<T>,
    {
        __optional_destruct_base::<_Tp>::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__construct_14::<T>(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get(&raw mut (*this).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn emplace_2<T: Copy, U: Copy, V: Copy, W: Copy, _Args1: Copy, _Args2: Copy>(
        this: *mut Self,
        __args: *mut *mut T,
        __args_2: *mut U,
        __args_3: *mut V,
    ) -> *mut _Tp
    where
        __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>: Construct_2<*mut T, U, V, *mut W, _Args1, _Args2>,
        _Tp: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        __optional_destruct_base::<_Tp>::reset(&raw mut (*this).base.base.base.base.base.base);
        <__optional_storage_base<_Tp, __optional_destruct_base<_Tp>> as Construct_2<
            *mut T,
            U,
            V,
            *mut W,
            _Args1,
            _Args2,
        >>::__construct(&raw mut (*this).base.base.base.base.base, *__args, *__args_2, *__args_3);
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get(&raw mut (*this).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn emplace<T: Copy>(this: *mut Self, __args: *mut *mut T) -> *mut _Tp
    where
        _Tp: modules_fuzztest::Destroy<(), (), (), 0, 0, 0> + modules_fuzztest::New<*mut T, false, (), (), (), false>,
    {
        __optional_destruct_base::<_Tp>::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__construct_8::<*mut T>(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get(&raw mut (*this).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn emplace_0_3(this: *mut Self) -> *mut _Tp
    where
        _Tp: modules_fuzztest::Destroy<(), (), (), 0, 0, 0> + json_parser::Construct,
    {
        __optional_destruct_base::<_Tp>::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__construct_3(
            &raw mut (*this).base.base.base.base.base,
        );
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get(&raw mut (*this).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn emplace_ptr_ref_0<T: Copy>(this: *mut Self, __args: *mut *mut T) -> *mut _Tp
    where
        _Tp: modules_fuzztest::New<*mut T, false, (), (), (), false>,
    {
        __optional_destruct_base::<_Tp>::reset_3(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__construct_8::<*mut T>(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get(&raw mut (*this).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn emplace_ptr<T: Copy, U: Copy>(this: *mut Self, __args: *mut *mut T, __args_2: *const U) -> *mut _Tp
    where
        _Tp: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
        __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>: Construct<*mut T, U, *mut T, *const U>,
    {
        __optional_destruct_base::<_Tp>::reset(&raw mut (*this).base.base.base.base.base.base);
        <__optional_storage_base<_Tp, __optional_destruct_base<_Tp>> as Construct<*mut T, U, *mut T, *const U>>::__construct(&raw mut (*this).base.base.base.base.base, *__args, *__args_2);
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get(&raw mut (*this).base.base.base.base.base)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_zone_stats_ptr_ref(this: *mut Self, __args: *mut *mut ZoneStats) -> *mut _Tp
    where
        _Tp: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>
            + modules_fuzztest::New<*mut ZoneStats, false, (), (), (), false>,
    {
        __optional_destruct_base::<_Tp>::reset(this as *mut __optional_destruct_base<_Tp>);
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__construct_8::<*mut ZoneStats>(
            this as *mut __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>,
            *__args,
        );
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get(
            this as *mut __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>,
        )
    }

    /// [optional.observe]
    #[inline]
    pub unsafe fn deref(this: *const Self) -> *const _Tp {
        rt::check!(__optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::has_value_2(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:499: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get_const_2(
            &raw const (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn deref_3(this: *const Self) -> *const _Tp {
        rt::check!(__optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::has_value_2(this as *const __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:499: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get_const_2(
            this as *const __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>,
        )
    }

    #[inline]
    pub unsafe fn deref_mut_2(this: *mut Self) -> *mut _Tp {
        rt::check!(__optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::has_value_2(this as *const __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get(
            this as *mut __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>,
        )
    }

    #[inline]
    pub unsafe fn deref_mut(this: *mut Self) -> *mut _Tp {
        rt::check!(__optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::has_value_2(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get(&raw mut (*this).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn deref_mut_6(this: *mut Self) -> *mut _Tp {
        rt::check!(__optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::has_value_2(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:509: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get(&raw mut (*this).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn deref_mut_8(this: *mut Self) -> *mut _Tp {
        rt::check!(__optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::has_value_2(this as *const __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:509: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get(
            this as *mut __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>,
        )
    }

    #[inline]
    pub unsafe fn arrow_2(this: *const Self) -> *const _Tp {
        rt::check!(__optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::has_value_2(this as *const __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:518: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get_const_2(
            this as *const __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>,
        )
    }

    #[inline]
    pub unsafe fn arrow_mut(this: *mut Self) -> *mut _Tp {
        rt::check!(__optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::has_value_2(this as *const __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:523: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get(
            this as *mut __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>,
        )
    }

    #[inline]
    pub unsafe fn value_mut_2(this: *mut Self) -> *mut _Tp {
        if !__optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::has_value_2(
            this as *const __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>,
        ) {
            __throw_bad_optional_access_2();
        }
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get(
            this as *mut __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>,
        )
    }

    #[inline]
    pub unsafe fn value_mut_5(this: *mut Self) -> *mut _Tp {
        if !__optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::has_value_2(
            &raw const (*this).base.base.base.base.base,
        ) {
            __throw_bad_optional_access_2();
        }
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::__get(&raw mut (*this).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn to_bool_2(this: *const Self) -> bool {
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::has_value_2(
            this as *const __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>,
        )
    }

    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool {
        __optional_storage_base::<_Tp, __optional_destruct_base<_Tp>>::has_value_2(
            &raw const (*this).base.base.base.base.base,
        )
    }
}

#[cfg(feature = "testing")]
pub type OptionalJSFunction = optional_2<DirectHandleVector<JSFunction>, OptionalMoveBaseJSFunctionDirectHandleVector>;

#[cfg(feature = "v8")]
pub type OptionalU16FastJsonStringifier = optional_2<FastJsonStringifier<u16>, OptionalMoveBaseU16FastJsonStringifier>;

#[cfg(feature = "v8")]
pub type OptionalWriteBarrierPromise =
    optional_2<WriteBarrierPromise, OptionalMoveBaseTrue<WriteBarrierPromise, OptionalCopyBaseWriteBarrierPromise>>;

#[cfg(feature = "v8")]
pub type OptionalBlockState = optional_2<ParserBaseBlockState<Parser>, OptionalMoveBaseBlockStateFalse>;

#[cfg(feature = "v8")]
pub type OptionalBlockState_2 = optional_2<ParserBaseBlockState<PreParser>, OptionalMoveBaseBlockStateFalse_2>;

#[cfg(feature = "v8")]
pub type OptionalAllowHandleDereference =
    optional<PerThreadAssertScopeEmpty_2<true, { PerThreadAssertType::HANDLE_DEREFERENCE_ASSERT as u32 }>>;

#[cfg(feature = "v8")]
pub type OptionalFreelistHead = optional<FreelistHead<CppHeapPointerTableEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type OptionalFreelistHead_2 = optional<FreelistHead<ExternalPointerTableEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type OptionalFreelistHead_3 = optional<FreelistHead<JSDispatchEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type OptionalFreelistHead_4 = optional<FreelistHead<TrustedPointerTableEntry, 67108864>>;

#[cfg(feature = "v8")]
pub type OptionalSmi = optional<TaggedUnion<UnionSwissNameDictionary, TaggedObject>>;

#[cfg(feature = "v8")]
pub type OptionalVMStateGC = optional_2<VMState<{ StateTag::GC as u16 }>, OptionalMoveBaseVMStateGC>;

#[cfg(feature = "v8")]
pub type OptionalVMStateLOGGING = optional_2<VMState<{ StateTag::LOGGING as u16 }>, OptionalMoveBaseVMStateLOGGING>;

#[cfg(feature = "v8")]
pub type OptionalBoolZoneList = optional_2<ZoneList<bool>, OptionalMoveBaseBoolZoneList>;

#[cfg(feature = "v8")]
pub type OptionalU8VectorZoneList = optional_2<ZoneList<Vector<u8>>, OptionalMoveBaseU8VectorZoneList>;

#[cfg(feature = "v8")]
pub type OptionalU16VectorZoneList = optional_2<ZoneList<Vector<u16>>, OptionalMoveBaseU16VectorZoneList>;

#[cfg(feature = "v8")]
pub type OptionalI32ZoneMap = optional_2<ZoneMapLess<i32, i32>, OptionalMoveBaseI32ZoneMap>;

#[cfg(feature = "v8")]
pub type OptionalU8ZoneVector = optional_2<ZoneVector<u8>, OptionalMoveBaseU8ZoneVector>;

#[cfg(feature = "unittests")]
pub type OptionalCopyAssignable = optional_2<ZoneVector<CopyAssignable>, OptionalMoveBaseCopyAssignable>;

#[cfg(feature = "unittests")]
pub type OptionalMoveAssignable = optional_2<ZoneVector<MoveAssignable>, OptionalMoveBaseMoveAssignable>;

#[cfg(feature = "unittests")]
pub type OptionalNotAssignable = optional_2<ZoneVector<NotAssignable>, OptionalMoveBaseNotAssignable>;

#[cfg(feature = "unittests")]
pub type OptionalTrivial = optional_2<ZoneVector<Trivial>, OptionalMoveBaseTrivial>;

#[cfg(feature = "v8")]
pub type OptionalBoolZoneVectorZoneVector =
    optional_2<ZoneVector<ZoneVector<bool>>, OptionalMoveBaseBoolZoneVectorZoneVector>;

#[cfg(feature = "v8")]
pub type OptionalKnownCondition = optional<
    KnownCondition<EmitProjectionReducer<ValueNumberingReducerLoopStackCheckElisionReducerLateLoadEliminationReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalKnownCondition_2 = optional<
    KnownCondition<EmitProjectionReducer<ValueNumberingReducerMachineOptimizationReducerBranchEliminationReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalKnownCondition_3 = optional<KnownCondition<LateLoadEliminationReducer_2<WasmCodeCoverageReducer>>>;

#[cfg(feature = "unittests")]
pub type OptionalKnownCondition_4 = optional<
    KnownCondition<MachineOptimizationReducer<EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer>>,
>;

#[cfg(feature = "v8")]
pub type OptionalAssemblerSimplifiedOptimizationReducer = optional_2<
    CatchScopeImpl<AssemblerSimplifiedOptimizationReducer>,
    OptionalMoveBaseAssemblerSimplifiedOptimizationReducer,
>;

#[cfg(feature = "v8")]
pub type OptionalAssemblerAssertTypesReducer =
    optional_2<CatchScopeImpl<AssemblerAssertTypesReducer>, OptionalMoveBaseAssemblerAssertTypesReducer>;

#[cfg(feature = "v8")]
pub type OptionalAssemblerBlockInstrumentationReducer = optional_2<
    CatchScopeImpl<AssemblerBlockInstrumentationReducer>,
    OptionalMoveBaseAssemblerBlockInstrumentationReducer,
>;

#[cfg(feature = "unittests")]
pub type OptionalAssemblerBranchEliminationReducerMachineOptimizationReducer = optional_2<
    CatchScopeImpl<AssemblerBranchEliminationReducerMachineOptimizationReducer>,
    OptionalMoveBaseAssemblerBranchEliminationReducerMachineOptimizationReducer,
>;

#[cfg(feature = "unittests")]
pub type OptionalAssemblerBranchEliminationReducer =
    optional_2<CatchScopeImpl<AssemblerBranchEliminationReducer>, OptionalMoveBaseAssemblerBranchEliminationReducer>;

#[cfg(feature = "v8")]
pub type OptionalAssemblerDeadCodeEliminationReducerStackCheckLoweringReducer = optional_2<
    CatchScopeImpl<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>,
    OptionalMoveBaseAssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
>;

#[cfg(feature = "unittests")]
pub type OptionalAssemblerDeadCodeEliminationReducer = optional_2<
    CatchScopeImpl<AssemblerDeadCodeEliminationReducer>,
    OptionalMoveBaseAssemblerDeadCodeEliminationReducer,
>;

#[cfg(feature = "unittests")]
pub type OptionalAssemblerDuplicationOptimizationReducer = optional_2<
    CatchScopeImpl<AssemblerDuplicationOptimizationReducer>,
    OptionalMoveBaseAssemblerDuplicationOptimizationReducer,
>;

#[cfg(feature = "v8")]
pub type OptionalAssemblerIfElseCascadeToSwitchReducer = optional_2<
    CatchScopeImpl<AssemblerIfElseCascadeToSwitchReducer>,
    OptionalMoveBaseAssemblerIfElseCascadeToSwitchReducer,
>;

#[cfg(feature = "unittests")]
pub type OptionalAssemblerInstructionSelectionNormalizationReducer = optional_2<
    CatchScopeImpl<AssemblerInstructionSelectionNormalizationReducerGraphVisitor>,
    OptionalMoveBaseAssemblerInstructionSelectionNormalizationReducer,
>;

#[cfg(feature = "v8")]
pub type OptionalAssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer = optional_2<
    CatchScopeImpl<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>,
    OptionalMoveBaseAssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
>;

#[cfg(feature = "v8")]
pub type OptionalAssemblerLateEscapeAnalysisReducerValueNumberingReducer = optional_2<
    CatchScopeImpl<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>,
    OptionalMoveBaseAssemblerLateEscapeAnalysisReducerValueNumberingReducer,
>;

#[cfg(feature = "v8")]
pub type OptionalAssemblerLateLoadEliminationReducerMachineOptimizationReducer = optional_2<
    CatchScopeImpl<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>,
    OptionalMoveBaseAssemblerLateLoadEliminationReducerMachineOptimizationReducer,
>;

#[cfg(feature = "unittests")]
pub type OptionalAssemblerLateLoadEliminationReducer = optional_2<
    CatchScopeImpl<AssemblerLateLoadEliminationReducer>,
    OptionalMoveBaseAssemblerLateLoadEliminationReducer,
>;

#[cfg(feature = "v8")]
pub type OptionalAssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer = optional_2<
    CatchScopeImpl<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>,
    OptionalMoveBaseAssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
>;

#[cfg(feature = "unittests")]
pub type OptionalAssemblerLoadStoreSimplificationReducer = optional_2<
    CatchScopeImpl<AssemblerLoadStoreSimplificationReducer>,
    OptionalMoveBaseAssemblerLoadStoreSimplificationReducer,
>;

#[cfg(feature = "v8")]
pub type OptionalAssemblerLoopOptimizationReducer =
    optional_2<CatchScopeImpl<AssemblerLoopOptimizationReducer>, OptionalMoveBaseAssemblerLoopOptimizationReducer>;

#[cfg(feature = "v8")]
pub type OptionalAssemblerLoopPeelingReducerMachineOptimizationReducer = optional_2<
    CatchScopeImpl<AssemblerLoopPeelingReducerMachineOptimizationReducer>,
    OptionalMoveBaseAssemblerLoopPeelingReducerMachineOptimizationReducer,
>;

#[cfg(feature = "unittests")]
pub type OptionalAssemblerLoopPeelingReducer =
    optional_2<CatchScopeImpl<AssemblerLoopPeelingReducer>, OptionalMoveBaseAssemblerLoopPeelingReducer>;

#[cfg(feature = "v8")]
pub type OptionalAssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer = optional_2<
    CatchScopeImpl<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>,
    OptionalMoveBaseAssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
>;

#[cfg(feature = "v8")]
pub type OptionalAssemblerLoopStackCheckElisionReducerLoopUnrollingReducer = optional_2<
    CatchScopeImpl<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>,
    OptionalMoveBaseAssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
>;

#[cfg(feature = "unittests")]
pub type OptionalAssemblerMachineLoweringReducer =
    optional_2<CatchScopeImpl<AssemblerMachineLoweringReducer>, OptionalMoveBaseAssemblerMachineLoweringReducer>;

#[cfg(feature = "v8")]
pub type OptionalAssemblerMachineOptimizationReducerBranchEliminationReducer = optional_2<
    CatchScopeImpl<AssemblerMachineOptimizationReducerBranchEliminationReducer>,
    OptionalMoveBaseAssemblerMachineOptimizationReducerBranchEliminationReducer,
>;

#[cfg(feature = "v8")]
pub type OptionalAssemblerMachineOptimizationReducerMemoryOptimizationReducer = optional_2<
    CatchScopeImpl<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>,
    OptionalMoveBaseAssemblerMachineOptimizationReducerMemoryOptimizationReducer,
>;

#[cfg(feature = "v8")]
pub type OptionalAssemblerMachineOptimizationReducerValueNumberingReducer = optional_2<
    CatchScopeImpl<AssemblerMachineOptimizationReducerValueNumberingReducer>,
    OptionalMoveBaseAssemblerMachineOptimizationReducerValueNumberingReducer,
>;

#[cfg(feature = "unittests")]
pub type OptionalAssemblerMachineOptimizationReducer = optional_2<
    CatchScopeImpl<AssemblerMachineOptimizationReducer>,
    OptionalMoveBaseAssemblerMachineOptimizationReducer,
>;

#[cfg(feature = "v8")]
pub type OptionalAssemblerMaglevAssertTypesReducer =
    optional_2<CatchScopeImpl<AssemblerMaglevAssertTypesReducer>, OptionalMoveBaseAssemblerMaglevAssertTypesReducer>;

#[cfg(feature = "unittests")]
pub type OptionalAssemblerSelectLoweringReducer =
    optional_2<CatchScopeImpl<AssemblerSelectLoweringReducer>, OptionalMoveBaseAssemblerSelectLoweringReducer>;

#[cfg(feature = "unittests")]
pub type OptionalAssemblerStoreStoreEliminationReducer = optional_2<
    CatchScopeImpl<AssemblerStoreStoreEliminationReducer>,
    OptionalMoveBaseAssemblerStoreStoreEliminationReducer,
>;

#[cfg(feature = "v8")]
pub type OptionalAssemblerTypedOptimizationsReducer =
    optional_2<CatchScopeImpl<AssemblerTypedOptimizationsReducer>, OptionalMoveBaseAssemblerTypedOptimizationsReducer>;

#[cfg(feature = "unittests")]
pub type OptionalAssemblerValueNumberingReducer =
    optional_2<CatchScopeImpl<AssemblerValueNumberingReducer>, OptionalMoveBaseAssemblerValueNumberingReducer>;

#[cfg(feature = "v8")]
pub type OptionalAssemblerWasmInJSInliningReducer =
    optional_2<CatchScopeImpl<AssemblerWasmInJSInliningReducer>, OptionalMoveBaseAssemblerWasmInJSInliningReducer>;

#[cfg(feature = "v8")]
pub type OptionalAssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer = optional_2<
    CatchScopeImpl<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
    OptionalMoveBaseAssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
>;

#[cfg(feature = "unittests")]
pub type OptionalAssemblerWasmLoadEliminationReducer = optional_2<
    CatchScopeImpl<AssemblerWasmLoadEliminationReducer>,
    OptionalMoveBaseAssemblerWasmLoadEliminationReducer,
>;

#[cfg(feature = "v8")]
pub type OptionalAssemblerWasmLoweringReducerMachineOptimizationReducer = optional_2<
    CatchScopeImpl<AssemblerWasmLoweringReducerMachineOptimizationReducer>,
    OptionalMoveBaseAssemblerWasmLoweringReducerMachineOptimizationReducer,
>;

#[cfg(feature = "v8")]
pub type OptionalAssemblerWasmLoweringReducerStringEscapeAnalysisReducer = optional_2<
    CatchScopeImpl<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
    OptionalMoveBaseAssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
>;

#[cfg(feature = "v8")]
pub type OptionalAssemblerWasmRevecReducer =
    optional_2<CatchScopeImpl<AssemblerWasmRevecReducer>, OptionalMoveBaseAssemblerWasmRevecReducer>;

#[cfg(feature = "v8")]
pub type OptionalAssemblerWasmShuffleReducer =
    optional_2<CatchScopeImpl<AssemblerWasmShuffleReducer>, OptionalMoveBaseAssemblerWasmShuffleReducer>;

#[cfg(feature = "v8")]
pub type OptionalAssembler = optional_2<CatchScopeImpl<AssemblerGraphVisitor>, OptionalMoveBaseAssembler>;

#[cfg(feature = "v8")]
pub type OptionalAssemblerGraphVisitor =
    optional_2<CatchScopeImpl<AssemblerGraphVisitor_2>, OptionalMoveBaseAssemblerGraphVisitor>;

#[cfg(feature = "v8")]
pub type OptionalAssemblerDataViewLoweringReducer = optional_2<
    CatchScopeImpl<AssemblerDataViewLoweringReducerVariableReducer>,
    OptionalMoveBaseAssemblerDataViewLoweringReducer,
>;

#[cfg(feature = "v8")]
pub type OptionalOperationStateLiveness =
    optional_2<FixedOpIndexSidetable<OperationStateLiveness>, OptionalMoveBaseOperationStateLiveness>;

#[cfg(feature = "v8")]
pub type OptionalSnapshotTableSnapshot = optional<SnapshotTableSnapshot<OpIndex, VariableData>>;

#[cfg(feature = "v8")]
pub type OptionalSnapshotTableSnapshot_2 =
    optional<SnapshotTableSnapshot<StoreObservability, MaybeRedundantStoresKeyData>>;

#[cfg(feature = "v8")]
pub type OptionalBoolSnapshotTableKey = optional<SnapshotTableKey<bool, NoKeyData>>;

#[cfg(feature = "v8")]
pub type OptionalTypeSnapshotTableKey = optional<SnapshotTableKey<Type, NoKeyData>>;

#[cfg(feature = "v8")]
pub type OptionalWord32 = optional<V<WordWithBits<32>>>;

#[cfg(feature = "v8")]
pub type OptionalPendingSplice = optional_2<PendingSplice<MaglevGraphBuilder>, OptionalMoveBasePendingSplice>;

#[cfg(feature = "v8")]
pub type OptionalPendingSplice_2 = optional_2<PendingSplice<MaglevGraphOptimizer>, OptionalMoveBasePendingSplice_2>;

#[cfg(feature = "v8")]
pub type OptionalPendingSplice_3 =
    optional_2<PendingSplice<MaglevPhiRepresentationSelector>, OptionalMoveBasePendingSplice_3>;

#[cfg(feature = "v8")]
pub type OptionalPendingSplice_4 =
    optional_2<PendingSplice<MaglevRangeVerificationProcessor>, OptionalMoveBasePendingSplice_4>;

#[cfg(feature = "v8")]
pub type OptionalPendingSplice_5 =
    optional_2<PendingSplice<RecomputeKnownNodeAspectsProcessor>, OptionalMoveBasePendingSplice_5>;

#[cfg(feature = "v8")]
pub type OptionalPendingSplice_6 = optional_2<PendingSplice<TruncationProcessor>, OptionalMoveBasePendingSplice_6>;

#[cfg(feature = "v8")]
pub type OptionalMaglevGraphBuilder = optional_2<MapInference<MaglevGraphBuilder>, OptionalMoveBaseMaglevGraphBuilder>;

#[cfg(feature = "v8")]
pub type OptionalSubgraphBaseLabel =
    optional_2<SubgraphBaseLabel<MaglevSubGraphBuilder, MaglevGraphBuilder>, OptionalMoveBaseSubgraphBaseLabel>;

#[cfg(feature = "v8")]
pub type OptionalSubgraphBaseVariable = optional<SubgraphBaseVariable<MaglevSubGraphBuilder, MaglevGraphBuilder>>;

#[cfg(feature = "torque_base")]
pub type OptionalLocalLabel = optional_2<Binding<LocalLabel>, OptionalMoveBaseLocalLabelBinding>;

#[cfg(feature = "torque_base")]
pub type OptionalGenericType = optional_2<SpecializationKey<GenericType>, OptionalMoveBaseGenericTypeSpecializationKey>;

#[cfg(feature = "torque_base")]
pub type OptionalTypePtrStack = optional_2<Stack<*const types::Type>, OptionalMoveBaseTypePtrStack>;

#[cfg(feature = "torque_base")]
pub type OptionalStringStack = optional_2<Stack<basic_string<i8>>, OptionalMoveBaseStringStack>;

#[cfg(feature = "torque_base")]
pub type OptionalDefinitionLocation = optional_2<Stack<DefinitionLocation>, OptionalMoveBaseDefinitionLocationStack>;

impl<_Tp: Copy, T: Copy> modules_fuzztest::Destroy<(), (), (), 0, 0, 0> for optional_2<_Tp, T>
where
    T: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { optional_2::<_Tp, T>::destroy(this) }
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
    pub unsafe fn new_3() -> Self { Self { base: __optional_move_assign_base::<*const T>::new_3() } }

    #[inline]
    pub unsafe fn from_nullopt_t_nullopt_t_2(p1: nullopt_t) -> Self {
        Self { base: __optional_move_assign_base::<*const T>::new_3() }
    }
}

impl<_Tp: Copy> optional<_Tp> {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_assign_base::<_Tp>::new() } }

    #[inline]
    pub unsafe fn from_nullopt_t(p1: nullopt_t) -> Self { Self { base: __optional_move_assign_base::<_Tp>::new() } }

    #[inline]
    pub unsafe fn from_v(__v: _Tp) -> Self {
        Self { base: __optional_move_assign_base::<_Tp>::with_in_place_t_and_::<_Tp>(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_ref(__v: _Tp) -> Self {
        Self { base: __optional_move_assign_base::<_Tp>::with_in_place_t_and_::<*mut _Tp>(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_2(__v: _Tp) -> Self {
        Self { base: __optional_move_assign_base::<_Tp>::with_in_place_t_and_::<*const _Tp>(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_3(__v: *const _Tp) -> Self {
        Self { base: __optional_move_assign_base::<_Tp>::with_in_place_t_and__2(IN_PLACE, __v) }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn from_v_4(__v: u32) -> Self
    where
        _Tp: maybe_handles::New<u32>,
    {
        Self { base: __optional_move_assign_base::<_Tp>::with_in_place_t_and__3::<u32>(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_5(__v: *mut _Tp) -> Self {
        Self { base: __optional_move_assign_base::<_Tp>::with_in_place_t_and__4(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn from_v_6<T: Copy, U: Copy>(__v: T) -> Self
    where
        _Tp: v8_local_handle::New<T, U>,
    {
        Self { base: __optional_move_assign_base::<_Tp>::with_in_place_t_and__6::<T, U>(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: nullopt_t) -> *mut Self {
        OptionalDestructBaseTrue::<_Tp>::reset(&raw mut (*this).base.base.base.base.base.base);
        this
    }

    #[inline]
    pub unsafe fn assign_optional(this: *mut Self, p1: *const Self) -> *mut Self {
        __optional_move_assign_base::<_Tp>::assign(
            this as *mut __optional_move_assign_base<_Tp>,
            p1 as *const __optional_move_assign_base<_Tp>,
        );
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        __optional_move_assign_base::<_Tp>::assign_move(
            this as *mut __optional_move_assign_base<_Tp>,
            p1 as *mut __optional_move_assign_base<_Tp>,
        );
        this
    }

    #[inline]
    pub unsafe fn assign_v(this: *mut Self, __v: _Tp) -> *mut Self {
        if (*this).base.base.base.base.base.has_value() {
            *__optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_2(
                &raw mut (*this).base.base.base.base.base,
            ) = __v;
        } else {
            __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__construct(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn assign_v_2(this: *mut Self, __v: *mut _Tp) -> *mut Self {
        if __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::has_value_3(
            &raw const (*this).base.base.base.base.base,
        ) {
            *__optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_2(
                &raw mut (*this).base.base.base.base.base,
            ) = *__v;
        } else {
            __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__construct_12(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn assign_v_3(this: *mut Self, __v: _Tp) -> *mut Self {
        if __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::has_value_3(
            &raw const (*this).base.base.base.base.base,
        ) {
            *__optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_2(
                &raw mut (*this).base.base.base.base.base,
            ) = __v;
        } else {
            __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__construct(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn assign_v_move<_Up: Copy>(this: *mut Self, __v: _Up) -> *mut Self
    where
        _Tp: v8_local_handle::New<_Up, String>,
    {
        if (*this).base.base.base.base.base.has_value() {
            *__optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_2(
                &raw mut (*this).base.base.base.base.base,
            ) = <_Tp as v8_local_handle::New<_Up, String>>::new(__v);
        } else {
            __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__construct_move::<_Up>(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn emplace(this: *mut Self, __args: *mut _Tp) -> *mut _Tp {
        OptionalDestructBaseTrue::<_Tp>::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__construct(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_2(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn emplace_0_3(this: *mut Self) -> *mut _Tp
    where
        _Tp: scope::New,
    {
        OptionalDestructBaseTrue::<_Tp>::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__construct_2(
            &raw mut (*this).base.base.base.base.base,
        );
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_2(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn emplace_0(this: *mut Self, __args: *const _Tp) -> *mut _Tp {
        OptionalDestructBaseTrue::<_Tp>::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__construct(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_2(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn emplace_2<T: Copy, _Args1: Copy, _Args0: Copy>(
        this: *mut Self,
        __args: *mut T,
        __args_2: *mut _Args1,
    ) -> *mut _Tp
    where
        __optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>>: Construct<T, _Args1, _Args0, _Args1>,
    {
        OptionalDestructBaseTrue::<_Tp>::reset(&raw mut (*this).base.base.base.base.base.base);
        <__optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>> as Construct<T, _Args1, _Args0, _Args1>>::__construct(&raw mut (*this).base.base.base.base.base, *__args, *__args_2);
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_2(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn emplace_0_2<T: Copy>(this: *mut Self, __args: *mut T) -> *mut _Tp
    where
        _Tp: modules_fuzztest::New<T, false, (), (), (), false>,
    {
        OptionalDestructBaseTrue::<_Tp>::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__construct_15::<T>(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_2(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn deref(this: *const Self) -> *const _Tp {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:499: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_const(
            &raw const (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn deref_2(this: *const Self) -> *const _Tp {
        rt::check!(__optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::has_value_3(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:499: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_const(
            &raw const (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn deref_mut_2(this: *mut Self) -> *mut _Tp {
        rt::check!(__optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::has_value_3(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_2(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn deref_mut(this: *mut Self) -> *mut _Tp {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_2(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn deref_mut_3(this: *mut Self) -> *mut _Tp {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:509: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_2(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn deref_mut_4(this: *mut Self) -> *mut _Tp {
        rt::check!(__optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::has_value_3(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:509: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_2(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn arrow(this: *const Self) -> *const _Tp {
        rt::check!(__optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::has_value_3(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:518: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_const(
            &raw const (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn arrow_2(this: *const Self) -> *const _Tp {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:518: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_const(
            &raw const (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn arrow_mut(this: *mut Self) -> *mut _Tp {
        rt::check!(__optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::has_value_3(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:523: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_2(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn arrow_mut_2(this: *mut Self) -> *mut _Tp {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:523: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_2(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn value(this: *const Self) -> *const _Tp {
        if !(*this).base.base.base.base.base.has_value() {
            __throw_bad_optional_access_2();
        }
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_const(
            &raw const (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn value_2(this: *const Self) -> *const _Tp {
        if !__optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::has_value_3(
            &raw const (*this).base.base.base.base.base,
        ) {
            __throw_bad_optional_access_2();
        }
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_const(
            &raw const (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn value_mut(this: *mut Self) -> *mut _Tp {
        if !(*this).base.base.base.base.base.has_value() {
            __throw_bad_optional_access_2();
        }
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_2(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn value_mut_2(this: *mut Self) -> *mut _Tp {
        if !__optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::has_value_3(
            &raw const (*this).base.base.base.base.base,
        ) {
            __throw_bad_optional_access_2();
        }
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_2(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn value_mut_3(this: *mut Self) -> *mut _Tp {
        if !(*this).base.base.base.base.base.has_value() {
            __throw_bad_optional_access_2();
        }
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_2(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn value_mut_4(this: *mut Self) -> *mut _Tp {
        if !__optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::has_value_3(
            &raw const (*this).base.base.base.base.base,
        ) {
            __throw_bad_optional_access_2();
        }
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_2(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.base.base.base.base.base.has_value() }

    #[inline]
    pub unsafe fn to_bool_2(this: *const Self) -> bool {
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::has_value_3(
            &raw const (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn to_bool_3(this: *const Self) -> bool {
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::has_value_3(
            this as *const __optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>>,
        )
    }

    #[inline]
    pub unsafe fn value_or(this: *const Self, __v: *mut _Tp) -> _Tp {
        if (*this).base.base.base.base.base.has_value() {
            *__optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_const(
                &raw const (*this).base.base.base.base.base,
            )
        } else {
            *__v
        }
    }

    #[inline]
    pub unsafe fn value_or_mut(this: *mut Self, __v: *mut _Tp) -> _Tp {
        if (*this).base.base.base.base.base.has_value() {
            *__optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_2(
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
    pub unsafe fn from_v_i32(__v: i32) -> Self {
        Self { base: __optional_move_assign_base::<usize>::with_in_place_t_and__5(IN_PLACE, __v) }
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
    pub unsafe fn new_4() -> Self { Self { base: __optional_move_assign_base::<*mut T>::new_4() } }

    #[inline]
    pub unsafe fn from_nullopt_t_nullopt_t_3(p1: nullopt_t) -> Self {
        Self { base: __optional_move_assign_base::<*mut T>::new_4() }
    }

    #[inline]
    pub unsafe fn from_v_ptr<U: Copy>(__v: *mut U) -> Self {
        Self { base: __optional_move_assign_base::<*mut T>::with_in_place_t_and__ptr_move::<U>(IN_PLACE, __v) }
    }

    #[inline]
    pub unsafe fn assign_v_ptr_move<U: Copy>(this: *mut Self, __v: *mut U) -> *mut Self {
        if (*this).base.base.base.base.base.has_value() {
            *__optional_storage_base::<*mut T, OptionalDestructBaseTrue<*mut T>>::__get_2(
                &raw mut (*this).base.base.base.base.base,
            ) = __v as *mut T;
        } else {
            __optional_storage_base::<*mut T, OptionalDestructBaseTrue<*mut T>>::__construct_ptr_ptr_move::<U>(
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
        __optional_move_assign_base::<MemoryRegion>::construct(this as *mut __optional_move_assign_base<MemoryRegion>);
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
        rt::check!(OptionalStorageBaseMemoryRegion_2::has_value_3(this as *const OptionalStorageBaseMemoryRegion_2), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        OptionalStorageBaseMemoryRegion_2::__get_2(this as *mut OptionalStorageBaseMemoryRegion_2)
    }

    #[inline]
    pub unsafe fn arrow_mut_memory_region(this: *mut Self) -> *mut MemoryRegion {
        rt::check!(OptionalStorageBaseMemoryRegion_2::has_value_3(this as *const OptionalStorageBaseMemoryRegion_2), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:523: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        OptionalStorageBaseMemoryRegion_2::__get_2(this as *mut OptionalStorageBaseMemoryRegion_2)
    }
}

#[cfg(feature = "v8")]
impl optional_2<Zone, OptionalMoveBaseZone> {
    #[inline]
    pub unsafe fn construct_with_in_place_t<const N: usize>(
        this: *mut Self,
        p1: in_place_t,
        __args: *mut AccountingAllocator,
        __args_3: *const [i8; N],
    ) {
        OptionalMoveAssignBaseFalse::<Zone, OptionalMoveBaseZone>::construct_with_in_place_t_accounting_allocator::<N>(
            this as *mut OptionalMoveAssignBaseFalse<Zone, OptionalMoveBaseZone>,
            IN_PLACE,
            __args,
            __args_3,
        );
    }
}

impl<_Tp: Copy> optional_2<_Tp, OptionalMoveBaseTrue<_Tp, __optional_copy_base<_Tp>>> {
    #[inline]
    pub unsafe fn from_v_move(__v: _Tp) -> Self {
        Self { base: OptionalMoveAssignBaseFalse::<_Tp, OptionalMoveBaseTrue<_Tp, __optional_copy_base<_Tp>>>::with_in_place_t::<_Tp, _Tp>(IN_PLACE, __v), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_ref_2(__v: _Tp) -> Self {
        Self { base: OptionalMoveAssignBaseFalse::<_Tp, OptionalMoveBaseTrue<_Tp, __optional_copy_base<_Tp>>>::with_in_place_t::<_Tp, *mut _Tp>(IN_PLACE, __v), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_v_3(__v: *mut _Tp) -> Self {
        Self { base: OptionalMoveAssignBaseFalse::<_Tp, OptionalMoveBaseTrue<_Tp, __optional_copy_base<_Tp>>>::with_in_place_t_in_place_t(IN_PLACE, __v), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn assign_v_v_tuple_ref(this: *mut Self, __v: *mut _Tp) -> *mut Self
    where
        _Tp: crate::lib::tuple::Assign,
    {
        if (*this).base.base.base.base.base.has_value() {
            <_Tp as crate::lib::tuple::Assign>::assign(
                __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_2(
                    &raw mut (*this).base.base.base.base.base,
                ),
                __v,
            );
        } else {
            __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__construct(
                &raw mut (*this).base.base.base.base.base,
                *__v,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn emplace_0_ref<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        __args: *mut T,
        __args_2: *mut U,
    ) -> *mut _Tp
    where
        __optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>>: Construct<T, U, *mut V, *mut U>,
    {
        OptionalDestructBaseTrue::<_Tp>::reset(&raw mut (*this).base.base.base.base.base.base);
        <__optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>> as Construct<T, U, *mut V, *mut U>>::__construct(
            &raw mut (*this).base.base.base.base.base,
            *__args,
            *__args_2,
        );
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_2(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn emplace_move_3(this: *mut Self, __args: *mut _Tp) -> *mut _Tp {
        OptionalDestructBaseTrue::<_Tp>::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__construct_12(
            &raw mut (*this).base.base.base.base.base,
            __args,
        );
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_2(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn emplace_move_4(this: *mut Self, __args: *mut _Tp) -> *mut _Tp {
        OptionalDestructBaseTrue::<_Tp>::reset(this as *mut OptionalDestructBaseTrue<_Tp>);
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__construct_12(
            this as *mut __optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>>,
            __args,
        );
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_2(
            this as *mut __optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>>,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn emplace_in_place_index_t_2<const N: usize, _Args1: Copy>(
        this: *mut Self,
        __args: *const in_place_index_t<N>,
        __args_2: *mut _Args1,
    ) -> *mut _Tp
    where
        _Tp: variant::New_3<N, _Args1, _Args1>,
    {
        OptionalDestructBaseTrue::<_Tp>::reset(this as *mut OptionalDestructBaseTrue<_Tp>);
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__construct_in_place_index_t::<N, _Args1, _Args1>(
            this as *mut __optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>>,
            *__args,
            *__args_2,
        );
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_2(
            this as *mut __optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>>,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn emplace_in_place_index_t_tuple<const N: usize, _Args1: Copy>(
        this: *mut Self,
        __args: *const in_place_index_t<N>,
        __args_2: *mut _Args1,
    ) -> *mut _Tp
    where
        _Tp: variant::New_3<N, *mut _Args1, _Args1>,
    {
        OptionalDestructBaseTrue::<_Tp>::reset(this as *mut OptionalDestructBaseTrue<_Tp>);
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__construct_in_place_index_t::<
            N,
            *mut _Args1,
            _Args1,
        >(this as *mut __optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>>, *__args, __args_2);
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_2(
            this as *mut __optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>>,
        )
    }

    #[inline]
    pub unsafe fn deref_mut_3(this: *mut Self) -> *mut _Tp {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_2(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn deref_mut_4(this: *mut Self) -> *mut _Tp {
        rt::check!(__optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::has_value_3(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_2(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn deref_mut_5(this: *mut Self) -> *mut _Tp {
        rt::check!(__optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::has_value_3(this as *const __optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>>), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_2(
            this as *mut __optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>>,
        )
    }

    #[inline]
    pub unsafe fn deref_mut_7(this: *mut Self) -> *mut _Tp {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:509: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_2(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn deref_mut_9(this: *mut Self) -> *mut _Tp {
        rt::check!(__optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::has_value_3(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:509: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_2(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn deref_mut_10(this: *mut Self) -> *mut _Tp {
        rt::check!(__optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::has_value_3(this as *const __optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>>), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:509: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_2(
            this as *mut __optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>>,
        )
    }

    #[inline]
    pub unsafe fn arrow_mut_3(this: *mut Self) -> *mut _Tp {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:523: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_2(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn arrow_mut_4(this: *mut Self) -> *mut _Tp {
        rt::check!(__optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::has_value_3(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:523: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_2(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn value_mut_3(this: *mut Self) -> *mut _Tp {
        if !(*this).base.base.base.base.base.has_value() {
            __throw_bad_optional_access_2();
        }
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_2(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn value_mut_4(this: *mut Self) -> *mut _Tp {
        if !__optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::has_value_3(
            &raw const (*this).base.base.base.base.base,
        ) {
            __throw_bad_optional_access_2();
        }
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::__get_2(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn to_bool_3(self) -> bool { self.base.base.base.base.base.has_value() }

    #[inline]
    pub unsafe fn to_bool_4(this: *const Self) -> bool {
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::has_value_3(
            &raw const (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn to_bool_5(this: *const Self) -> bool {
        __optional_storage_base::<_Tp, OptionalDestructBaseTrue<_Tp>>::has_value_3(
            this as *const __optional_storage_base<_Tp, OptionalDestructBaseTrue<_Tp>>,
        )
    }
}

impl OptionalStringBasicString {
    #[inline]
    pub unsafe fn construct_from_v_i8_array<const N: usize>(this: *mut Self, __v: *const [i8; N]) {
        OptionalMoveAssignBaseStringBasicString::construct_with_in_place_t_in_place_t_i8::<N>(
            this as *mut OptionalMoveAssignBaseStringBasicString,
            IN_PLACE,
            __v,
        );
    }

    #[inline]
    pub unsafe fn assign_v_string<T: Copy>(this: *mut Self, __v: T) -> *mut Self
    where
        basic_string<i8>:
            modules_fuzztest::AssignMove<T, (), ()> + ConstructCopy<T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        if OptionalStorageBaseStringBasicString::has_value_2(&raw const (*this).base.base.base.base.base) {
            <basic_string<i8> as modules_fuzztest::AssignMove<T, (), ()>>::assign_move(
                OptionalStorageBaseStringBasicString::__get(&raw mut (*this).base.base.base.base.base),
                __v,
            );
        } else {
            OptionalStorageBaseStringBasicString::__construct_string::<T>(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }
}

impl OptionalStringView {
    #[inline]
    pub unsafe fn from_v_i8<const N: usize>(__v: *const [i8; N]) -> Self {
        Self { base: OptionalMoveAssignBaseStringView::with_in_place_t_and__i8::<N>(IN_PLACE, __v) }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> optional_2<FunctionRef<T>, OptionalMoveBaseTrue<FunctionRef<T>, __optional_copy_base<FunctionRef<T>>>> {
    #[inline]
    pub unsafe fn from_v_try_reduce_array_map_closure<U: Copy>(__v: *mut U) -> Self
    where
        function_ref::FunctionRef<T>: function_ref::New<*const U, *const U>,
    {
        Self {
            base: OptionalMoveAssignBaseFalse::<
                FunctionRef<T>,
                OptionalMoveBaseTrue<FunctionRef<T>, __optional_copy_base<FunctionRef<T>>>,
            >::with_in_place_t_in_place_t_try_reduce_array_map_closure::<U>(IN_PLACE, __v),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn deref_2(this: *const Self) -> *const FunctionRef<T> {
        rt::check!(__optional_storage_base::<FunctionRef<T>, OptionalDestructBaseTrue<FunctionRef<T>>>::has_value_3(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort(c"%s".as_ptr(), c"optional.h:499: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<FunctionRef<T>, OptionalDestructBaseTrue<FunctionRef<T>>>::__get_const(
            &raw const (*this).base.base.base.base.base,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> optional<MaybeDirectHandle<T>> {
    #[inline]
    pub unsafe fn from_v_null_maybe_type(__v: NullMaybeType) -> Self {
        Self {
            base: __optional_move_assign_base::<MaybeDirectHandle<T>>::with_in_place_t_and__3::<NullMaybeType>(
                IN_PLACE, __v,
            ),
        }
    }
}

#[cfg(feature = "v8")]
impl optional<TNode<JSReceiver>> {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn from_v_checked_node<T: Copy>(__v: *mut CodeAssemblerCheckedNode<T, true>) -> Self {
        Self {
            base: __optional_move_assign_base::<TNode<JSReceiver>>::with_in_place_t_and_checked_node_move::<T>(
                IN_PLACE, __v,
            ),
        }
    }
}

#[cfg(feature = "v8")]
impl optional<Type> {
    #[inline]
    pub unsafe fn from_v_word_type<const N: usize>(__v: *mut WordType<N>) -> Self {
        Self { base: __optional_move_assign_base::<Type>::with_in_place_t_and__move::<N>(IN_PLACE, __v) }
    }

    /// LWG2756: conditionally explicit conversion from optional<_Up>&&
    #[inline]
    pub unsafe fn construct_from_optional_move<_Up: Copy>(this: *mut Self, __v: *mut optional<_Up>)
    where
        OptionalStorageBaseType_3: ConstructFrom_2<_Up, optional<_Up>>,
    {
        let made = __optional_move_assign_base::<Type>::new();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made as *const u8,
            offset_of!(__optional_move_assign_base<Type>, base.base.base.base.base.__engaged) + size_of::<bool>(),
        );
        <OptionalStorageBaseType_3 as ConstructFrom_2<_Up, optional<_Up>>>::__construct_from(
            &raw mut (*this).base.base.base.base.base,
            __v,
        );
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> optional<InterpreterThread<T>> {
    #[inline]
    pub unsafe fn assign_v_interpreter_thread(this: *mut Self, __v: *mut InterpreterThread<T>) -> *mut Self {
        if __optional_storage_base::<InterpreterThread<T>, OptionalDestructBaseTrue<InterpreterThread<T>>>::has_value_3(
            &raw const (*this).base.base.base.base.base,
        ) {
            InterpreterThread::<T>::assign(__optional_storage_base::<InterpreterThread<T>, OptionalDestructBaseTrue<InterpreterThread<T>>>::__get_2(&raw mut (*this).base.base.base.base.base), __v);
        } else {
            __optional_storage_base::<InterpreterThread<T>, OptionalDestructBaseTrue<InterpreterThread<T>>>::__construct_12(&raw mut (*this).base.base.base.base.base, __v);
        }
        this
    }
}

impl optional_2<Stream, OptionalMoveBaseStream> {
    #[inline]
    pub unsafe fn emplace_string_ref(this: *mut Self, __args: *mut basic_string<i8>) -> *mut Stream {
        __optional_destruct_base::<Stream>::reset(this as *mut __optional_destruct_base<Stream>);
        OptionalStorageBaseStream::__construct_string_ref(this as *mut OptionalStorageBaseStream, __args);
        OptionalStorageBaseStream::__get(this as *mut OptionalStorageBaseStream)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy> optional<variant_2<T, U, V>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn emplace_in_place_index_t<const N: usize, _Args1: Copy>(
        this: *mut Self,
        __args: *const in_place_index_t<N>,
        __args_2: *mut _Args1,
    ) -> *mut variant_2<T, U, V>
    where
        variant_2<T, U, V>: variant::New_3<N, _Args1, _Args1>,
    {
        OptionalDestructBaseTrue::<variant_2<T, U, V>>::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<variant_2<T, U, V>, OptionalDestructBaseTrue<variant_2<T, U, V>>>::__construct_in_place_index_t::<N, _Args1, _Args1>(&raw mut (*this).base.base.base.base.base, *__args, *__args_2);
        __optional_storage_base::<variant_2<T, U, V>, OptionalDestructBaseTrue<variant_2<T, U, V>>>::__get_2(
            &raw mut (*this).base.base.base.base.base,
        )
    }
}

#[cfg(feature = "unittests")]
impl optional_2<VariantTupleListTupleVariantTupleListTuple, OptionalMoveBaseList> {
    #[inline]
    pub unsafe fn emplace_in_place_index_t_tuple_2<const N: usize>(
        this: *mut Self,
        __args: *const in_place_index_t<N>,
        __args_2: *mut tuple_2<ListVariant, ElementOfImplCorpusType>,
    ) -> *mut VariantTupleListTupleVariantTupleListTuple
    where
        VariantTupleListTupleVariantTupleListTuple:
            variant::Construct_3<N, tuple_2<ListVariant, ElementOfImplCorpusType>>,
    {
        __optional_destruct_base::<VariantTupleListTupleVariantTupleListTuple>::reset(
            &raw mut (*this).base.base.base.base.base.base,
        );
        OptionalStorageBaseList::__construct::<N>(&raw mut (*this).base.base.base.base.base, *__args, __args_2);
        OptionalStorageBaseList::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl<_Tp: Copy, T: Copy> optional_2<_Tp, __optional_move_base<_Tp, T>> {
    #[inline]
    pub unsafe fn emplace_0_2<U: Copy, V: Copy, _Args0: Copy, _Args1: Copy>(
        this: *mut Self,
        __args: *mut U,
        __args_2: *mut V,
    ) -> *mut _Tp
    where
        T: Reset,
        __optional_storage_base<_Tp, T>: Construct<U, V, _Args0, _Args1> + Get<_Tp>,
    {
        <T as Reset>::reset(&raw mut (*this).base.base.base.base.base.base);
        <__optional_storage_base<_Tp, T> as Construct<U, V, _Args0, _Args1>>::__construct(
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
impl optional_2<MainAllocator, OptionalMoveBaseMainAllocator> {
    #[inline]
    pub unsafe fn emplace_ptr_ref_ptr<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        __args: *mut *mut T,
        __args_2: *mut *mut U,
        __args_3: *const V,
    ) -> *mut MainAllocator
    where
        OptionalStorageBaseMainAllocator: Construct_2<*mut T, *mut U, V, *mut *mut T, *mut U, *const V>,
    {
        __optional_destruct_base::<MainAllocator>::reset(this as *mut __optional_destruct_base<MainAllocator>);
        <OptionalStorageBaseMainAllocator as Construct_2<*mut T, *mut U, V, *mut *mut T, *mut U, *const V>>::__construct(this as *mut OptionalStorageBaseMainAllocator, *__args, *__args_2, *__args_3);
        OptionalStorageBaseMainAllocator::__get(this as *mut OptionalStorageBaseMainAllocator)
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
        OptionalStorageBaseMainAllocator: Construct_7<T, *mut T>,
    {
        __optional_destruct_base::<MainAllocator>::reset(this as *mut __optional_destruct_base<MainAllocator>);
        <OptionalStorageBaseMainAllocator as Construct_7<T, *mut T>>::__construct(
            this as *mut OptionalStorageBaseMainAllocator,
            *__args,
            *__args_2,
            *__args_3,
            *__args_4,
        );
        OptionalStorageBaseMainAllocator::__get(this as *mut OptionalStorageBaseMainAllocator)
    }
}

impl optional_2<RwxMemoryWriteScope, OptionalMoveBaseRwxMemoryWriteScope> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_i8<const N: usize>(this: *mut Self, __args: *const [i8; N]) -> *mut RwxMemoryWriteScope {
        __optional_destruct_base::<RwxMemoryWriteScope>::reset(&raw mut (*this).base.base.base.base.base.base);
        OptionalStorageBaseRwxMemoryWriteScope::__construct_i8_array::<N>(
            &raw mut (*this).base.base.base.base.base,
            __args,
        );
        OptionalStorageBaseRwxMemoryWriteScope::__get(&raw mut (*this).base.base.base.base.base)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    optional_2<CatchScopeImpl<T>, __optional_move_base<CatchScopeImpl<T>, __optional_destruct_base<CatchScopeImpl<T>>>>
{
    #[inline]
    pub unsafe fn emplace_assembler(
        this: *mut Self,
        __args: *mut T,
        __args_2: *mut *mut Block,
    ) -> *mut CatchScopeImpl<T>
    where
        CatchScopeImpl<T>: address_region::New<*mut T, *mut Block> + modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        __optional_destruct_base::<CatchScopeImpl<T>>::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<CatchScopeImpl<T>, __optional_destruct_base<CatchScopeImpl<T>>>::__construct_5::<
            *mut T,
            *mut Block,
        >(&raw mut (*this).base.base.base.base.base, __args, *__args_2);
        __optional_storage_base::<CatchScopeImpl<T>, __optional_destruct_base<CatchScopeImpl<T>>>::__get(
            &raw mut (*this).base.base.base.base.base,
        )
    }
}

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
        _Up: instruction_selection_phase::Destroy,
        ZoneVector<_Up>: EmplaceAt<_Up, *const _Up>,
    {
        __optional_destruct_base::<ZoneVector<_Up>>::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<ZoneVector<_Up>, __optional_destruct_base<ZoneVector<_Up>>>::__construct_initializer_list_ref(&raw mut (*this).base.base.base.base.base, __il, *__args);
        __optional_storage_base::<ZoneVector<_Up>, __optional_destruct_base<ZoneVector<_Up>>>::__get(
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
                swap_ref::<*mut Binding<T>>(
                    __optional_storage_base::<*mut Binding<T>, OptionalDestructBaseTrue<*mut Binding<T>>>::__get_2(
                        &raw mut (*this).base.base.base.base.base,
                    ),
                    __optional_storage_base::<*mut Binding<T>, OptionalDestructBaseTrue<*mut Binding<T>>>::__get_2(
                        &raw mut (*__opt).base.base.base.base.base,
                    ),
                );
            }
        } else if (*this).base.base.base.base.base.has_value() {
            __optional_storage_base::<*mut Binding<T>, OptionalDestructBaseTrue<*mut Binding<T>>>::__construct_11(
                &raw mut (*__opt).base.base.base.base.base,
                *__optional_storage_base::<*mut Binding<T>, OptionalDestructBaseTrue<*mut Binding<T>>>::__get_2(
                    &raw mut (*this).base.base.base.base.base,
                ),
            );
            OptionalDestructBaseTrue::<*mut Binding<T>>::reset(&raw mut (*this).base.base.base.base.base.base);
        } else {
            __optional_storage_base::<*mut Binding<T>, OptionalDestructBaseTrue<*mut Binding<T>>>::__construct_11(
                &raw mut (*this).base.base.base.base.base,
                *__optional_storage_base::<*mut Binding<T>, OptionalDestructBaseTrue<*mut Binding<T>>>::__get_2(
                    &raw mut (*__opt).base.base.base.base.base,
                ),
            );
            OptionalDestructBaseTrue::<*mut Binding<T>>::reset(&raw mut (*__opt).base.base.base.base.base.base);
        }
    }
}

impl optional<f64> {
    #[inline]
    pub unsafe fn value_or_2(this: *const Self, __v: *mut i32) -> f64 {
        if (*this).base.base.base.base.base.has_value() {
            *OptionalStorageBaseF64::__get_const(&raw const (*this).base.base.base.base.base)
        } else {
            *__v as f64
        }
    }
}

#[cfg(feature = "v8")]
impl optional_2<String16, OptionalMoveBaseString16> {
    #[inline]
    pub unsafe fn value_or<T: Copy>(ret: *mut String16, this: *const Self, __v: T)
    where
        String16: ConstructCopy<T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        if OptionalStorageBaseString16::has_value_2(&raw const (*this).base.base.base.base.base) {
            String16::construct_copy(
                ret,
                OptionalStorageBaseString16::__get_const_2(&raw const (*this).base.base.base.base.base),
            );
        } else {
            <String16 as ConstructCopy<T, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(ret, __v);
        }
    }
}

impl rt::Destroy for optional_2<Cord, OptionalMoveBaseCord> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<Cord, OptionalMoveBaseCord>) {
        optional_2::<Cord, OptionalMoveBaseCord>::destroy(this)
    }
}

impl rt::Destroy for OptionalStringBasicString {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalStringBasicString) { OptionalStringBasicString::destroy(this) }
}

impl<T: Copy> instructions::New for optional<*const T> {
    #[inline(always)]
    unsafe fn new() -> Self { optional::<*const T>::new_3() }
}

impl<_Tp: Copy, T: Copy> scope::New for optional_2<_Tp, T>
where
    T: New,
{
    #[inline(always)]
    unsafe fn new() -> Self { optional_2::<_Tp, T>::new() }
}

impl<_Tp: Copy> scope::New for optional<_Tp> {
    #[inline(always)]
    unsafe fn new() -> Self { optional::<_Tp>::new() }
}

impl<_Tp: Copy>
    ConstructCopy<
        *const optional_2<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>,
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
    > for optional_2<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>
where
    __optional_storage_base<_Tp, __optional_destruct_base<_Tp>>:
        ConstructFrom<_Tp, *const OptionalCopyBaseFalse<_Tp, __optional_destruct_base<_Tp>>>,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        optional_2::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::construct_copy_optional(this, p1)
    }
}

#[cfg(feature = "unittests")]
impl ConstructCopy<*mut OptionalStringDictionaryEntry, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for OptionalStringDictionaryEntry
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        OptionalStringDictionaryEntry::construct_move_optional_move(this, p1)
    }
}

#[cfg(feature = "unittests")]
impl ConstructCopy<*mut optional_2<ASTNode, OptionalMoveBaseASTNode>, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for optional_2<ASTNode, OptionalMoveBaseASTNode>
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        optional_2::<ASTNode, OptionalMoveBaseASTNode>::construct_move_optional_move(this, p1)
    }
}

#[cfg(feature = "v8")]
impl ConstructCopy<*mut OptionalI32ZoneMap, 0, (), (), (), (), (), (), (), (), (), (), 0> for OptionalI32ZoneMap {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        OptionalI32ZoneMap::construct_move_optional_move(this, p1)
    }
}

#[cfg(feature = "v8")]
impl ConstructCopy<*mut OptionalPendingSplice_2, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for OptionalPendingSplice_2
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        OptionalPendingSplice_2::construct_move_optional_move(this, p1)
    }
}

#[cfg(feature = "v8")]
impl ConstructCopy<*mut optional_2<String16, OptionalMoveBaseString16>, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for optional_2<String16, OptionalMoveBaseString16>
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        optional_2::<String16, OptionalMoveBaseString16>::construct_move_optional_move(this, p1)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    ConstructCopy<
        *mut optional_2<
            DictionaryEntry<vector<T, allocator<T>>>,
            __optional_move_base<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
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
        0,
    >
    for optional_2<
        DictionaryEntry<vector<T, allocator<T>>>,
        __optional_move_base<
            DictionaryEntry<vector<T, allocator<T>>>,
            __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
        >,
    >
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        optional_2::<
            DictionaryEntry<vector<T, allocator<T>>>,
            __optional_move_base<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
            >,
        >::construct_move_optional_move_2(this, p1)
    }
}

impl<T: Copy>
    ConstructCopy<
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
        0,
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
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        optional_2::<
            function<*mut vector<T, allocator<T>>>,
            __optional_move_base<
                function<*mut vector<T, allocator<T>>>,
                __optional_destruct_base<function<*mut vector<T, allocator<T>>>>,
            >,
        >::construct_move_optional_move_2(this, p1)
    }
}

impl
    ConstructCopy<
        *mut optional_2<VectorI32Allocator, OptionalMoveBaseI32Vector>,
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
    > for optional_2<VectorI32Allocator, OptionalMoveBaseI32Vector>
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        optional_2::<VectorI32Allocator, OptionalMoveBaseI32Vector>::construct_move_optional_move_2(this, p1)
    }
}

impl
    ConstructCopy<
        *mut optional_2<VectorWasmType, OptionalMoveBaseU8Vector>,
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
    > for optional_2<VectorWasmType, OptionalMoveBaseU8Vector>
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        optional_2::<VectorWasmType, OptionalMoveBaseU8Vector>::construct_move_optional_move_2(this, p1)
    }
}

#[cfg(feature = "v8")]
impl ConstructCopy<*mut OptionalNativeModule, 0, (), (), (), (), (), (), (), (), (), (), 0> for OptionalNativeModule {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        OptionalNativeModule::construct_move_optional_move_2(this, p1)
    }
}

#[cfg(feature = "v8")]
impl
    ConstructCopy<
        *mut optional_2<JitPageReference, OptionalMoveBaseJitPageReference>,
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
    > for optional_2<JitPageReference, OptionalMoveBaseJitPageReference>
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        optional_2::<JitPageReference, OptionalMoveBaseJitPageReference>::construct_move_optional_move_2(this, p1)
    }
}

#[cfg(feature = "torque_base")]
impl ConstructCopy<*mut OptionalFn_19, 0, (), (), (), (), (), (), (), (), (), (), 0> for OptionalFn_19 {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { OptionalFn_19::construct_move_optional_move_3(this, p1) }
}

#[cfg(feature = "torque_base")]
impl
    ConstructCopy<
        *mut optional_2<VectorTypePtrAllocator, OptionalMoveBaseTypePtrVector>,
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
    > for optional_2<VectorTypePtrAllocator, OptionalMoveBaseTypePtrVector>
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        optional_2::<VectorTypePtrAllocator, OptionalMoveBaseTypePtrVector>::construct_move_optional_move_3(this, p1)
    }
}

#[cfg(feature = "torque_base")]
impl
    ConstructCopy<
        *mut optional_2<VectorTypeExpression, OptionalMoveBaseTypeExpressionPtrVector>,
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
    > for optional_2<VectorTypeExpression, OptionalMoveBaseTypeExpressionPtrVector>
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        optional_2::<VectorTypeExpression, OptionalMoveBaseTypeExpressionPtrVector>::construct_move_optional_move_3(
            this, p1,
        )
    }
}

#[cfg(feature = "torque_base")]
impl
    ConstructCopy<
        *mut optional_2<ImplicitParameters, OptionalMoveBaseImplicitParameters>,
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
    > for optional_2<ImplicitParameters, OptionalMoveBaseImplicitParameters>
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        optional_2::<ImplicitParameters, OptionalMoveBaseImplicitParameters>::construct_move_optional_move_3(this, p1)
    }
}

#[cfg(feature = "torque_base")]
impl
    ConstructCopy<
        *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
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
    > for optional_2<ParseResult, OptionalMoveBaseParseResult>
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::construct_move_optional_move_3(this, p1)
    }
}

#[cfg(feature = "torque_base")]
impl ConstructCopy<*mut OptionalTypePtrStack, 0, (), (), (), (), (), (), (), (), (), (), 0> for OptionalTypePtrStack {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        OptionalTypePtrStack::construct_move_optional_move_3(this, p1)
    }
}

#[cfg(feature = "v8")]
impl ConstructCopy<*mut OptionalStringBasicString, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for OptionalStringBasicString
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        OptionalStringBasicString::construct_move_string(this, p1)
    }
}

#[cfg(feature = "v8")]
impl
    ConstructCopy<
        *mut optional_2<ZoneVectorVariable, OptionalMoveBaseVariablePairZoneVector>,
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
    > for optional_2<ZoneVectorVariable, OptionalMoveBaseVariablePairZoneVector>
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        optional_2::<ZoneVectorVariable, OptionalMoveBaseVariablePairZoneVector>::construct_move_variable(this, p1)
    }
}

pub trait New_6: Sized {
    unsafe fn new(p1: nullopt_t) -> Self;
}

impl<_Tp: Copy, T: Copy> modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional_2<_Tp, T>
where
    T: New,
{
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional_2::<_Tp, T>::from_nullopt_t(p1) }
}

impl modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<Duration> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<Duration>::from_nullopt_t(p1) }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<Span<IRObject>> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<Span<IRObject>>::from_nullopt_t(p1) }
}

#[cfg(feature = "v8")]
impl modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<StackStartMarker> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<StackStartMarker>::from_nullopt_t(p1) }
}

#[cfg(feature = "v8")]
impl modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<page_memory::MemoryRegion> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<page_memory::MemoryRegion>::from_nullopt_t(p1) }
}

impl modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<KnownKey> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<KnownKey>::from_nullopt_t(p1) }
}

impl<T: Copy, const N: usize> modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<array<T, N>> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<array<T, N>>::from_nullopt_t(p1) }
}

impl<T: Copy> modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<optional<T>> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<optional<T>>::from_nullopt_t(p1) }
}

impl modules_fuzztest::New<nullopt_t, false, (), (), (), false> for OptionalStringView {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { OptionalStringView::from_nullopt_t(p1) }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy> modules_fuzztest::New<nullopt_t, false, (), (), (), false>
    for optional<variant_2<T, U, V>>
{
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<variant_2<T, U, V>>::from_nullopt_t(p1) }
}

#[cfg(feature = "v8")]
impl modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<AnyCalendarKind> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<AnyCalendarKind>::from_nullopt_t(p1) }
}

#[cfg(feature = "v8")]
impl modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<ArithmeticOverflow> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<ArithmeticOverflow>::from_nullopt_t(p1) }
}

#[cfg(feature = "v8")]
impl modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<RoundingMode> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<RoundingMode>::from_nullopt_t(p1) }
}

#[cfg(feature = "v8")]
impl modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<TemporalError> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<TemporalError>::from_nullopt_t(p1) }
}

#[cfg(feature = "v8")]
impl modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<TimeZone> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<TimeZone>::from_nullopt_t(p1) }
}

#[cfg(feature = "v8")]
impl modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<TransitionDirection> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<TransitionDirection>::from_nullopt_t(p1) }
}

#[cfg(feature = "v8")]
impl modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<Unit> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<Unit>::from_nullopt_t(p1) }
}

impl modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<SharedMemoryHandle> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<SharedMemoryHandle>::from_nullopt_t(p1) }
}

impl modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<TimeDelta> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<TimeDelta>::from_nullopt_t(p1) }
}

#[cfg(feature = "v8")]
impl modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<Vector<usize>> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<Vector<usize>>::from_nullopt_t(p1) }
}

#[cfg(feature = "v8")]
impl modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<DebugScriptScope> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<DebugScriptScope>::from_nullopt_t(p1) }
}

#[cfg(feature = "v8")]
impl modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<DirectHandle<InternalizedString>> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<DirectHandle<InternalizedString>>::from_nullopt_t(p1) }
}

impl<T: Copy> modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<Handle<T>> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<Handle<T>>::from_nullopt_t(p1) }
}

#[cfg(feature = "builtins")]
impl modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<MachineType> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<MachineType>::from_nullopt_t(p1) }
}

#[cfg(feature = "v8")]
impl<T: Copy> modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<MaybeDirectHandle<T>> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<MaybeDirectHandle<T>>::from_nullopt_t(p1) }
}

#[cfg(feature = "v8")]
impl modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<PooledPageResult> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<PooledPageResult>::from_nullopt_t(p1) }
}

#[cfg(feature = "builtins")]
impl modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<DescriptorIndexNameValue> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<DescriptorIndexNameValue>::from_nullopt_t(p1) }
}

#[cfg(feature = "v8")]
impl<T: Copy> modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<RecyclingZoneAllocator<T>> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<RecyclingZoneAllocator<T>>::from_nullopt_t(p1) }
}

#[cfg(feature = "builtins")]
impl<T: Copy> modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<TNode<T>> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<TNode<T>>::from_nullopt_t(p1) }
}

#[cfg(feature = "v8")]
impl<T: Copy> modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<Tagged<T>> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<Tagged<T>>::from_nullopt_t(p1) }
}

#[cfg(feature = "v8")]
impl modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<TaggedHeapObject> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<TaggedHeapObject>::from_nullopt_t(p1) }
}

#[cfg(feature = "v8")]
impl modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<TaggedObject> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<TaggedObject>::from_nullopt_t(p1) }
}

#[cfg(feature = "v8")]
impl modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<TaggedSmi> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<TaggedSmi>::from_nullopt_t(p1) }
}

#[cfg(feature = "v8")]
impl modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<CompareBranchCandidate> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<CompareBranchCandidate>::from_nullopt_t(p1) }
}

#[cfg(feature = "v8")]
impl modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<BaseWithScaledIndexAndDisplacementMatch> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<BaseWithScaledIndexAndDisplacementMatch>::from_nullopt_t(p1) }
}

#[cfg(feature = "v8")]
impl modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<FrameState> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<FrameState>::from_nullopt_t(p1) }
}

#[cfg(feature = "v8")]
impl modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<HolderLookupResult> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<HolderLookupResult>::from_nullopt_t(p1) }
}

#[cfg(feature = "v8")]
impl modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<ValueEffectControl> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<ValueEffectControl>::from_nullopt_t(p1) }
}

#[cfg(feature = "v8")]
impl modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<Reduction> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<Reduction>::from_nullopt_t(p1) }
}

#[cfg(feature = "v8")]
impl modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<ScaledIndexMatch> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<ScaledIndexMatch>::from_nullopt_t(p1) }
}

#[cfg(feature = "v8")]
impl modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<turbofan_types::Type> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<turbofan_types::Type>::from_nullopt_t(p1) }
}

#[cfg(feature = "v8")]
impl<T: Copy> modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<KnownCondition<T>> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<KnownCondition<T>>::from_nullopt_t(p1) }
}

#[cfg(feature = "v8")]
impl<const N: usize> modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<FloatType<N>> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<FloatType<N>>::from_nullopt_t(p1) }
}

#[cfg(feature = "v8")]
impl modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<OpEffects> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<OpEffects>::from_nullopt_t(p1) }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> modules_fuzztest::New<nullopt_t, false, (), (), (), false>
    for optional<SnapshotTableSnapshot<T, U>>
{
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<SnapshotTableSnapshot<T, U>>::from_nullopt_t(p1) }
}

#[cfg(feature = "v8")]
impl modules_fuzztest::New<nullopt_t, false, (), (), (), false> for OptionalBoolSnapshotTableKey {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { OptionalBoolSnapshotTableKey::from_nullopt_t(p1) }
}

#[cfg(feature = "v8")]
impl modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<Type> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<Type>::from_nullopt_t(p1) }
}

#[cfg(feature = "v8")]
impl modules_fuzztest::New<nullopt_t, false, (), (), (), false> for OptionalWord32 {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { OptionalWord32::from_nullopt_t(p1) }
}

#[cfg(feature = "v8")]
impl<const N: usize> modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<WordType<N>> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<WordType<N>>::from_nullopt_t(p1) }
}

#[cfg(feature = "v8")]
impl modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<BytecodeSourceInfo> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<BytecodeSourceInfo>::from_nullopt_t(p1) }
}

#[cfg(feature = "v8")]
impl<T: Copy> modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<InterpreterThread<T>> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<InterpreterThread<T>>::from_nullopt_t(p1) }
}

#[cfg(feature = "v8")]
impl modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<EmitResult> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<EmitResult>::from_nullopt_t(p1) }
}

#[cfg(feature = "torque_base")]
impl modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<ClassFieldIndexInfo> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<ClassFieldIndexInfo>::from_nullopt_t(p1) }
}

impl modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<DefinitionLocation> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<DefinitionLocation>::from_nullopt_t(p1) }
}

#[cfg(feature = "torque_base")]
impl modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<SourcePosition> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<SourcePosition>::from_nullopt_t(p1) }
}

#[cfg(feature = "v8")]
impl modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<ModuleTypeIndex> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<ModuleTypeIndex>::from_nullopt_t(p1) }
}

#[cfg(feature = "v8")]
impl modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<ValueType> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<ValueType>::from_nullopt_t(p1) }
}

#[cfg(feature = "v8")]
impl modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<bool> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<bool>::from_nullopt_t_bool(p1) }
}

impl modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<i8> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<i8>::from_nullopt_t_nullopt_t(p1) }
}

impl<T: Copy> New_6 for optional<*const T> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<*const T>::from_nullopt_t_nullopt_t_2(p1) }
}

impl<T: Copy> New_6 for optional<*mut T> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<*mut T>::from_nullopt_t_nullopt_t_3(p1) }
}

#[cfg(feature = "v8")]
impl modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<f64> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<f64>::from_nullopt_t_f64(p1) }
}

#[cfg(feature = "v8")]
impl modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<f32> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<f32>::from_nullopt_t_f32(p1) }
}

impl modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<usize> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<usize>::from_nullopt_t_nullopt_t(p1) }
}

impl modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<i32> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<i32>::from_nullopt_t_nullopt_t(p1) }
}

#[cfg(feature = "v8")]
impl modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<isize> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<isize>::from_nullopt_t_isize(p1) }
}

impl modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<u8> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<u8>::from_nullopt_t_nullopt_t(p1) }
}

#[cfg(feature = "v8")]
impl modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<u32> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<u32>::from_nullopt_t_u32(p1) }
}

#[cfg(feature = "v8")]
impl modules_fuzztest::New<nullopt_t, false, (), (), (), false> for optional<u16> {
    #[inline(always)]
    unsafe fn new(p1: nullopt_t) -> Self { optional::<u16>::from_nullopt_t_u16(p1) }
}

pub trait New_7<_Tp, _Up>: Sized {
    unsafe fn new(__v: _Tp) -> Self;
}

impl<_Tp: Copy> New_7<_Tp, *mut _Tp> for optional<_Tp> {
    #[inline(always)]
    unsafe fn new(__v: _Tp) -> Self { optional::<_Tp>::from_v_ref(__v) }
}

impl<_Tp: Copy> New_7<_Tp, *mut _Tp> for optional_2<_Tp, OptionalMoveBaseTrue<_Tp, __optional_copy_base<_Tp>>> {
    #[inline(always)]
    unsafe fn new(__v: _Tp) -> Self {
        optional_2::<_Tp, OptionalMoveBaseTrue<_Tp, __optional_copy_base<_Tp>>>::from_v_ref_2(__v)
    }
}

impl<_Tp: Copy> modules_fuzztest::AssignMove<*const optional<_Tp>, (), ()> for optional<_Tp> {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *const Self) -> *mut Self { optional::<_Tp>::assign_optional(this, p1) }
}

#[cfg(feature = "v8")]
impl maglev_code_generator::AssignMove for OptionalPendingSplice_2 {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        OptionalPendingSplice_2::assign_move_pending_splice(this, p1)
    }
}

pub trait Assign<T, _Up>: Sized {
    unsafe fn assign(this: *mut Self, __v: T) -> *mut Self;
}

#[cfg(feature = "unittests")]
impl Assign<*mut CopyableAny, CopyableAny> for optional_2<CopyableAny, OptionalMoveBaseCopyableAny> {
    #[inline(always)]
    unsafe fn assign(this: *mut Self, __v: *mut CopyableAny) -> *mut Self {
        optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::assign_v_2::<*mut CopyableAny>(this, __v)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> Assign<*mut DictionaryEntry<vector<T, allocator<T>>>, DictionaryEntry<vector<T, allocator<T>>>>
    for optional_2<
        DictionaryEntry<vector<T, allocator<T>>>,
        __optional_move_base<
            DictionaryEntry<vector<T, allocator<T>>>,
            __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
        >,
    >
{
    #[inline(always)]
    unsafe fn assign(this: *mut Self, __v: *mut DictionaryEntry<vector<T, allocator<T>>>) -> *mut Self {
        optional_2::<
            DictionaryEntry<vector<T, allocator<T>>>,
            __optional_move_base<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
            >,
        >::assign_v_2::<*mut DictionaryEntry<vector<T, allocator<T>>>>(this, __v)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> Assign<T, U> for optional_2<FuzzTestFuzzerImplInput, OptionalMoveBaseFuzzTestFuzzerImplInput>
where
    FuzzTestFuzzerImplInput:
        modules_fuzztest::AssignMove<T, (), ()> + modules_fuzztest::New<T, false, (), (), (), false>,
{
    #[inline(always)]
    unsafe fn assign(this: *mut Self, __v: T) -> *mut Self {
        optional_2::<FuzzTestFuzzerImplInput, OptionalMoveBaseFuzzTestFuzzerImplInput>::assign_v_2::<T>(this, __v)
    }
}

#[cfg(feature = "v8")]
impl Assign<*mut Binary, Binary> for optional_2<Binary, OptionalMoveBaseBinary> {
    #[inline(always)]
    unsafe fn assign(this: *mut Self, __v: *mut Binary) -> *mut Self {
        optional_2::<Binary, OptionalMoveBaseBinary>::assign_v_2::<*mut Binary>(this, __v)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> Assign<*const DictionaryEntry<T>, *const DictionaryEntry<T>>
    for optional_2<
        DictionaryEntry<T>,
        __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
    >
where
    DictionaryEntry<T>: modules_fuzztest::AssignMove<*const DictionaryEntry<T>, (), ()>,
    T: ConstructCopy<*const T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn assign(this: *mut Self, __v: *const DictionaryEntry<T>) -> *mut Self {
        optional_2::<
            DictionaryEntry<T>,
            __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
        >::assign_v::<*const DictionaryEntry<T>>(this, __v)
    }
}

#[cfg(feature = "unittests")]
impl Assign<*mut DictionaryEntry<basic_string<i8>>, DictionaryEntry<basic_string<i8>>>
    for OptionalStringDictionaryEntry
{
    #[inline(always)]
    unsafe fn assign(this: *mut Self, __v: *mut DictionaryEntry<basic_string<i8>>) -> *mut Self {
        OptionalStringDictionaryEntry::assign_v::<*mut DictionaryEntry<basic_string<i8>>>(this, __v)
    }
}

#[cfg(feature = "v8")]
impl Assign<*mut FixedOpIndexSidetable<OperationStateLiveness>, FixedOpIndexSidetable<OperationStateLiveness>>
    for OptionalOperationStateLiveness
{
    #[inline(always)]
    unsafe fn assign(this: *mut Self, __v: *mut FixedOpIndexSidetable<OperationStateLiveness>) -> *mut Self {
        OptionalOperationStateLiveness::assign_v::<*mut FixedOpIndexSidetable<OperationStateLiveness>>(this, __v)
    }
}

#[cfg(feature = "v8")]
impl Assign<*mut PendingSplice<MaglevGraphOptimizer>, PendingSplice<MaglevGraphOptimizer>> for OptionalPendingSplice_2 {
    #[inline(always)]
    unsafe fn assign(this: *mut Self, __v: *mut PendingSplice<MaglevGraphOptimizer>) -> *mut Self {
        OptionalPendingSplice_2::assign_v::<*mut PendingSplice<MaglevGraphOptimizer>>(this, __v)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> Assign<T, U> for optional_2<String16, OptionalMoveBaseString16>
where
    String16: modules_fuzztest::AssignMove<T, (), ()> + ConstructCopy<T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn assign(this: *mut Self, __v: T) -> *mut Self {
        optional_2::<String16, OptionalMoveBaseString16>::assign_v::<T>(this, __v)
    }
}

pub trait Emplace<_Tp, _Args0>: Sized {
    unsafe fn emplace(this: *mut Self, __args: *mut _Tp) -> *mut _Tp;
}

impl<_Tp: Copy, T: Copy> Emplace<_Tp, T> for optional<_Tp> {
    #[inline(always)]
    unsafe fn emplace(this: *mut Self, __args: *mut _Tp) -> *mut _Tp { optional::<_Tp>::emplace(this, __args) }
}

#[cfg(feature = "unittests")]
impl Emplace<CopyableAny, CopyableAny> for optional_2<CopyableAny, OptionalMoveBaseCopyableAny> {
    #[inline(always)]
    unsafe fn emplace(this: *mut Self, __args: *mut CopyableAny) -> *mut CopyableAny {
        optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::emplace_move(this, __args)
    }
}

#[cfg(feature = "unittests")]
impl Emplace<TupleCopyableAnyCopyableAny_2, TupleCopyableAnyCopyableAny_2>
    for optional_2<TupleCopyableAnyCopyableAny_2, OptionalMoveBaseCopyableAnyTupleCopyableAnyCopyableAny_2>
{
    #[inline(always)]
    unsafe fn emplace(
        this: *mut Self,
        __args: *mut TupleCopyableAnyCopyableAny_2,
    ) -> *mut TupleCopyableAnyCopyableAny_2 {
        optional_2::<TupleCopyableAnyCopyableAny_2, OptionalMoveBaseCopyableAnyTupleCopyableAnyCopyableAny_2>::emplace_move(this, __args)
    }
}

#[cfg(feature = "unittests")]
impl Emplace<tuple_2<CopyableAny, CopyableAny>, tuple_2<CopyableAny, CopyableAny>>
    for OptionalCopyableAnyTupleCopyableAny
{
    #[inline(always)]
    unsafe fn emplace(
        this: *mut Self,
        __args: *mut tuple_2<CopyableAny, CopyableAny>,
    ) -> *mut tuple_2<CopyableAny, CopyableAny> {
        OptionalCopyableAnyTupleCopyableAny::emplace_move(this, __args)
    }
}

#[cfg(feature = "unittests")]
impl Emplace<tuple<CopyableAny>, tuple<CopyableAny>> for OptionalCopyableAnyTuple {
    #[inline(always)]
    unsafe fn emplace(this: *mut Self, __args: *mut tuple<CopyableAny>) -> *mut tuple<CopyableAny> {
        OptionalCopyableAnyTuple::emplace_move(this, __args)
    }
}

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
        >::emplace_move(this, __args)
    }
}

#[cfg(feature = "unittests")]
impl Emplace<CppGCManagedPtr<NativeModule>, CppGCManagedPtr<NativeModule>> for OptionalCppGCManagedPtr {
    #[inline(always)]
    unsafe fn emplace(
        this: *mut Self,
        __args: *mut CppGCManagedPtr<NativeModule>,
    ) -> *mut CppGCManagedPtr<NativeModule> {
        OptionalCppGCManagedPtr::emplace_move(this, __args)
    }
}

#[cfg(feature = "v8")]
impl Emplace<CompilationEnv, CompilationEnv> for optional_2<CompilationEnv, OptionalMoveBaseCompilationEnv> {
    #[inline(always)]
    unsafe fn emplace(this: *mut Self, __args: *mut CompilationEnv) -> *mut CompilationEnv {
        optional_2::<CompilationEnv, OptionalMoveBaseCompilationEnv>::emplace_move(this, __args)
    }
}

#[cfg(feature = "unittests")]
impl Emplace<ASTNode, ASTNode> for optional_2<ASTNode, OptionalMoveBaseASTNode> {
    #[inline(always)]
    unsafe fn emplace(this: *mut Self, __args: *mut ASTNode) -> *mut ASTNode {
        optional_2::<ASTNode, OptionalMoveBaseASTNode>::emplace_move_2(this, __args)
    }
}

#[cfg(feature = "shell")]
impl Emplace<SharedValueConveyor, SharedValueConveyor>
    for optional_2<SharedValueConveyor, OptionalMoveBaseSharedValueConveyor>
{
    #[inline(always)]
    unsafe fn emplace(this: *mut Self, __args: *mut SharedValueConveyor) -> *mut SharedValueConveyor {
        optional_2::<SharedValueConveyor, OptionalMoveBaseSharedValueConveyor>::emplace_move_2(this, __args)
    }
}

#[cfg(feature = "unittests")]
impl Emplace<ListCopyableAny, ListCopyableAny> for optional_2<ListCopyableAny, OptionalMoveBaseCopyableAnyList> {
    #[inline(always)]
    unsafe fn emplace(this: *mut Self, __args: *mut ListCopyableAny) -> *mut ListCopyableAny {
        optional_2::<ListCopyableAny, OptionalMoveBaseCopyableAnyList>::emplace_list(this, __args)
    }
}

#[cfg(feature = "unittests")]
impl Emplace<ListU8TupleListTupleAllocator, ListU8TupleListTupleAllocator>
    for optional_2<ListU8TupleListTupleAllocator, OptionalMoveBaseU8TupleListTupleList>
{
    #[inline(always)]
    unsafe fn emplace(
        this: *mut Self,
        __args: *mut ListU8TupleListTupleAllocator,
    ) -> *mut ListU8TupleListTupleAllocator {
        optional_2::<ListU8TupleListTupleAllocator, OptionalMoveBaseU8TupleListTupleList>::emplace_list(this, __args)
    }
}

#[cfg(feature = "unittests")]
impl Emplace<ListVariant, ListVariant>
    for optional_2<ListVariant, OptionalMoveBaseVariantTupleListTupleVariantTupleList>
{
    #[inline(always)]
    unsafe fn emplace(this: *mut Self, __args: *mut ListVariant) -> *mut ListVariant {
        optional_2::<ListVariant, OptionalMoveBaseVariantTupleListTupleVariantTupleList>::emplace_list(this, __args)
    }
}

#[cfg(feature = "unittests")]
impl Emplace<ListTuple, ListTuple> for optional_2<ListTuple, OptionalMoveBaseTupleVariantTupleListTupleVariantList> {
    #[inline(always)]
    unsafe fn emplace(this: *mut Self, __args: *mut ListTuple) -> *mut ListTuple {
        optional_2::<ListTuple, OptionalMoveBaseTupleVariantTupleListTupleVariantList>::emplace_list(this, __args)
    }
}

impl Emplace<ListElementOfImplCorpusTypeAllocator, ListElementOfImplCorpusTypeAllocator>
    for optional_2<ListElementOfImplCorpusTypeAllocator, OptionalMoveBaseElementOfImplCorpusTypeList>
{
    #[inline(always)]
    unsafe fn emplace(
        this: *mut Self,
        __args: *mut ListElementOfImplCorpusTypeAllocator,
    ) -> *mut ListElementOfImplCorpusTypeAllocator {
        optional_2::<ListElementOfImplCorpusTypeAllocator, OptionalMoveBaseElementOfImplCorpusTypeList>::emplace_list_2(
            this, __args,
        )
    }
}

impl Emplace<ListI32Allocator, ListI32Allocator> for optional_2<ListI32Allocator, OptionalMoveBaseI32List> {
    #[inline(always)]
    unsafe fn emplace(this: *mut Self, __args: *mut ListI32Allocator) -> *mut ListI32Allocator {
        optional_2::<ListI32Allocator, OptionalMoveBaseI32List>::emplace_list_2(this, __args)
    }
}

impl
    Emplace<
        ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType,
        ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType,
    >
    for optional_2<
        ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType,
        OptionalMoveBaseElementOfImplCorpusTypeTupleListElementOfImplCorpusType,
    >
{
    #[inline(always)]
    unsafe fn emplace(
        this: *mut Self,
        __args: *mut ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType,
    ) -> *mut ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType {
        optional_2::<
            ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType,
            OptionalMoveBaseElementOfImplCorpusTypeTupleListElementOfImplCorpusType,
        >::emplace_list_2(this, __args)
    }
}

impl<T: Copy, U: Copy>
    Emplace<list<tuple_2<T, U>, allocator<tuple_2<T, U>>>, list<tuple_2<T, U>, allocator<tuple_2<T, U>>>>
    for optional_2<
        list<tuple_2<T, U>, allocator<tuple_2<T, U>>>,
        __optional_move_base<
            list<tuple_2<T, U>, allocator<tuple_2<T, U>>>,
            __optional_destruct_base<list<tuple_2<T, U>, allocator<tuple_2<T, U>>>>,
        >,
    >
{
    #[inline(always)]
    unsafe fn emplace(
        this: *mut Self,
        __args: *mut list<tuple_2<T, U>, allocator<tuple_2<T, U>>>,
    ) -> *mut list<tuple_2<T, U>, allocator<tuple_2<T, U>>> {
        optional_2::<
            list<tuple_2<T, U>, allocator<tuple_2<T, U>>>,
            __optional_move_base<
                list<tuple_2<T, U>, allocator<tuple_2<T, U>>>,
                __optional_destruct_base<list<tuple_2<T, U>, allocator<tuple_2<T, U>>>>,
            >,
        >::emplace_list_2(this, __args)
    }
}

#[cfg(feature = "unittests")]
impl
    Emplace<
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
    >
    for optional_2<
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
        OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleList,
    >
{
    #[inline(always)]
    unsafe fn emplace(
        this: *mut Self,
        __args: *mut ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
    ) -> *mut ListElementOfImplCorpusTypeTupleVariantTupleAllocator {
        optional_2::<
            ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
            OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleList,
        >::emplace_list_2(this, __args)
    }
}

#[cfg(feature = "unittests")]
impl Emplace<basic_string<i8>, basic_string<i8>> for OptionalStringBasicString {
    #[inline(always)]
    unsafe fn emplace(this: *mut Self, __args: *mut basic_string<i8>) -> *mut basic_string<i8> {
        OptionalStringBasicString::emplace_string_basic_string(this, __args)
    }
}

pub trait Deref<_Tp>: Sized {
    unsafe fn deref(this: *mut Self) -> *mut _Tp;
}

impl<_Tp: Copy> Deref<_Tp> for optional_2<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>> {
    #[inline(always)]
    unsafe fn deref(this: *mut Self) -> *mut _Tp {
        optional_2::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::deref_mut(this)
    }
}

#[cfg(feature = "unittests")]
impl Deref<VariantTupleListTupleVariantTupleListTuple>
    for optional_2<VariantTupleListTupleVariantTupleListTuple, OptionalMoveBaseList>
{
    #[inline(always)]
    unsafe fn deref(this: *mut Self) -> *mut VariantTupleListTupleVariantTupleListTuple {
        optional_2::<VariantTupleListTupleVariantTupleListTuple, OptionalMoveBaseList>::deref_mut_list(this)
    }
}

pub trait Deref_2<_Tp>: Sized {
    unsafe fn deref(this: *mut Self) -> *mut _Tp;
}

impl<_Tp: Copy> Deref_2<_Tp> for optional_2<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>> {
    #[inline(always)]
    unsafe fn deref(this: *mut Self) -> *mut _Tp {
        optional_2::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::deref_mut_6(this)
    }
}

#[cfg(feature = "unittests")]
impl Deref_2<VariantTupleListTupleVariantTupleListTuple>
    for optional_2<VariantTupleListTupleVariantTupleListTuple, OptionalMoveBaseList>
{
    #[inline(always)]
    unsafe fn deref(this: *mut Self) -> *mut VariantTupleListTupleVariantTupleListTuple {
        optional_2::<VariantTupleListTupleVariantTupleListTuple, OptionalMoveBaseList>::deref_mut_list_2(this)
    }
}

impl<_Tp: Copy> ToBool for optional<_Tp> {
    #[inline(always)]
    unsafe fn to_bool(this: *const Self) -> bool { optional::<_Tp>::to_bool_2(this) }
}

impl<_Tp: Copy> ToBool for optional_2<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>> {
    #[inline(always)]
    unsafe fn to_bool(this: *const Self) -> bool {
        optional_2::<_Tp, __optional_move_base<_Tp, __optional_destruct_base<_Tp>>>::to_bool(this)
    }
}

impl<_Tp: Copy> ToBool for optional_2<_Tp, OptionalMoveBaseTrue<_Tp, __optional_copy_base<_Tp>>> {
    #[inline(always)]
    unsafe fn to_bool(this: *const Self) -> bool {
        optional_2::<_Tp, OptionalMoveBaseTrue<_Tp, __optional_copy_base<_Tp>>>::to_bool_4(this)
    }
}

#[cfg(feature = "unittests")]
impl ToBool for optional_2<VariantTupleListTupleVariantTupleListTuple, OptionalMoveBaseList> {
    #[inline(always)]
    unsafe fn to_bool(this: *const Self) -> bool {
        optional_2::<VariantTupleListTupleVariantTupleListTuple, OptionalMoveBaseList>::to_bool_list(this)
    }
}

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn swap<T: Copy>(__x: *mut optional<*mut Binding<T>>, __y: *mut optional<*mut Binding<T>>) {
    optional::<*mut Binding<T>>::swap(__x, __y);
}
