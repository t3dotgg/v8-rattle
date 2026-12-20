//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__optional/optional.h

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::include::v8_platform::SharedMemoryHandle;
use crate::lib::__functional::function::{__Cr_function_703b7, __policy_storage};
use crate::lib::__locale_dir::locale::locale;
use crate::lib::__memory::allocation_guard::__allocation_guard;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::construct_at::{
    __Cr___construct_at_T_T_43_03aab, __Cr___construct_at_T_T_43_0f5c5, __Cr___construct_at_T_T_43_39fcf,
    __Cr___construct_at_T_T_43_58845, __Cr___construct_at_T_T_43_5e1af, __Cr___construct_at_T_T_43_91163,
    __Cr___construct_at_T_T_43_c9425, __construct_at_MutexGuard_ptr, __construct_at_Stream_string_ref_Stream_ptr,
    __construct_at_string_string_string_ptr,
};
use crate::lib::__memory::shared_ptr::{shared_ptr, weak_ptr};
use crate::lib::__memory::unique_ptr::{__Cr_default_delete_b7b17, __Cr_unique_ptr_3dab3};
use crate::lib::__optional::common::__Cr___throw_bad_optional_access_57131;
use crate::lib::__optional::nullopt_t::nullopt_t;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::exception_guard::__exception_guard_exceptions;
use crate::lib::__utility::in_place::{in_place, in_place_index_t, in_place_t};
use crate::lib::__utility::pair::pair;
use crate::lib::__utility::swap::__Cr_swap_T_T_41_4e003;
use crate::lib::__vector::vector::{
    __Cr_vector_a38e9, vector_BigO, vector_ElementOfImplCorpusType, vector_JsType, vector__ConstructTransaction,
    vector___destroy_vector, vector_f32, vector_f64, vector_i32, vector_set_i32, vector_string, vector_u16,
    vector_vector_i32, vector_vector_u16, vector_vector_u8,
};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::fstream::ofstream;
use crate::lib::list::{__Cr_list_f801f, __list_node, list_ElementOfImplCorpusType, list_i32, list_tuple_i8};
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::strings::cord::Cord;
use crate::lib::third_party::abseil_cpp::absl::time::time::Duration;
use crate::lib::third_party::abseil_cpp::absl::types::span::Span;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::tuple::{__Cr_tuple_273e7, __Cr_tuple_39ed7, __Cr_tuple_ae173, tuple_array_i32_4};
use crate::opaque::{IsNewGenerationTag, JSDispatchHandleAliasTag, ResizableFlagTag};
use crate::src::base::address_region::AddressRegion;
use crate::src::base::flags::Flags;
use crate::src::base::platform::mutex::{LockGuard, Mutex, RecursiveMutex};
use crate::src::base::platform::platform::{AddressSpaceReservation, OS_MemoryRange};
use crate::src::base::platform::platform_linux::MemoryRegion;
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::third_party::abseil_cpp::absl::status::status_builder::Stream;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
#[cfg(feature = "builtins")]
use crate::src::codegen::code_stub_assembler::{CodeStubArguments, PrototypeCheckAssembler_DescriptorIndexNameValue};
#[cfg(feature = "testing")]
use crate::test_::common::wasm::fuzzer_common::ExecutionResult;
#[cfg(feature = "torque_base")]
use crate::lib::__memory::construct_at::{__Cr___construct_at_T_T_43_85fed, __Cr___construct_at_T_T_43_911bf};
#[cfg(feature = "torque_base")]
use crate::lib::__vector::vector::{vector_TypeConstraint, vector_TypeExpression_ptr, vector_const_Type_ptr};
#[cfg(feature = "torque_base")]
use crate::lib::tuple::tuple_usize_string;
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
use crate::src::torque::declarable::{Builtin, Callable, GenericType};
#[cfg(feature = "torque_base")]
use crate::src::torque::earley_parser::{ParseResult, Symbol};
#[cfg(feature = "torque_base")]
use crate::src::torque::implementation_visitor::{Binding, LocalLabel, LocalValue, LocationReference};
#[cfg(feature = "torque_base")]
use crate::src::torque::instructions::DefinitionLocation;
#[cfg(feature = "torque_base")]
use crate::src::torque::source_positions::{SourceFileMap, SourceId, SourcePosition};
#[cfg(feature = "torque_base")]
use crate::src::torque::types::{
    AggregateType, BitField, ClassType, NameAndType, SpecializationKey, StructType, VisitResult,
};
#[cfg(feature = "torque_base")]
use crate::src::torque::utils::{Stack, StackRange, TorqueMessage};
#[cfg(feature = "unittests")]
use crate::lib::__memory::construct_at::{
    __Cr___construct_at_T_T_43_099d1, __Cr___construct_at_T_T_43_3ab97,
    __Cr___construct_at_T_in_place_index_t_0_ref_ElementOfImplCorpusTyp_dbdbd,
    __Cr___construct_at_T_in_place_index_t_0_ref_T_43_3edb1, __Cr___construct_at_T_in_place_index_t_1_ref_T_43_a61c3,
    __Cr___construct_at_T_in_place_index_t_1_ref_list_ff33_ref_43_e9a9d,
    __Cr___construct_at_T_in_place_index_t_2_ref_list_tuple_i8_ref_43_4c245,
    __Cr___construct_at_T_in_place_index_t_3_ref_T_43_71765, __construct_at_PersistentHandlesScope_ptr,
};
#[cfg(feature = "unittests")]
use crate::lib::__vector::vector::{
    __Cr_vector_Edge_d92ad, vector_map_string_Value, vector_vector_DriverActionSpec, vector_vector_EdgeSpec,
    vector_vector_FieldType, vector_vector_FuzzBinopOp, vector_vector_Module, vector_vector_RecursionGroup,
    vector_vector_SourceModuleSpec, vector_vector_StmtSpec, vector_vector_SubType, vector_vector_ValType,
    vector_vector_Value,
};
#[cfg(feature = "unittests")]
use crate::lib::list::{
    list_6dd3, list_98dd, list_CopyableAny, list_c7b7, list_c801, list_db77, list_ff33,
    list_tuple_ElementOfImplCorpusType_u8, list_tuple_string_CopyableAny, list_tuple_u8_ElementOfImplCorpusType,
};
#[cfg(feature = "unittests")]
use crate::lib::tuple::{
    tuple_1705, tuple_225c, tuple_292b, tuple_4b37, tuple_59c5, tuple_5abf, tuple_5bd2, tuple_7018, tuple_7caf,
    tuple_8356, tuple_8723, tuple_ASTNode_CopyableAny_CopyableAny, tuple_CopyableAny_7dda, tuple_CopyableAny_aefe,
    tuple_ElementOfImplCorpusType_u8, tuple_b38f, tuple_c20e, tuple_cefd, tuple_d73d, tuple_f893, tuple_fff1,
    tuple_i32_i32_tuple_i32, tuple_i32_i32_vector_u8, tuple_i32_i32_vector_u8_bool, tuple_list_i32_list_i32,
    tuple_string_CopyableAny, tuple_string_string, tuple_vector_i32_i32,
};
#[cfg(feature = "unittests")]
use crate::lib::variant::{
    variant_00fe, variant_CopyableAny_dc04, variant_CopyableAny_f486, variant_d3fa, variant_e1d0, variant_ede0,
};
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::assembler::{EmitProjectionReducer_2ea3, EmitProjectionReducer_a72d};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::list::list_24c3;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::tuple::{__tuple_impl_2842, __tuple_impl_d752};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::variant::{variant_09ab, variant_1f78};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{
    Assembler_GraphVisitor_01e4, Assembler_GraphVisitor_04bb, Assembler_GraphVisitor_1320, Assembler_GraphVisitor_4f84,
    Assembler_GraphVisitor_79d5, Assembler_GraphVisitor_7f3a, Assembler_GraphVisitor_LoopPeelingReducer,
    Assembler_GraphVisitor_accf, Assembler_GraphVisitor_d259, Assembler_GraphVisitor_d67f, Assembler_GraphVisitor_edd0,
    Assembler_GraphVisitor_f472, Assembler_GraphVisitor_f4d1, Assembler_GraphVisitor_fe30,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::objects::swiss_name_dictionary_infra::{FakeH1, FakeH2};
#[cfg(feature = "unittests")]
use crate::test_::unittests::test_utils::IsolateWrapper;
#[cfg(feature = "unittests")]
use crate::test_::unittests::zone::zone_vector_unittest::{CopyAssignable, MoveAssignable, NotAssignable, Trivial};
#[cfg(feature = "unittests")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::flat_hash_map_string_string_e516;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::coverage::ThreadStackInfo;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::RegexpDFA_Edge;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::FuzzTestFuzzerImpl_Input;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;
#[cfg(feature = "v8")]
use crate::experimental::redline::core_::builder::KnownKey;
#[cfg(feature = "v8")]
use crate::include::cppgc::common::StackStartScope;
#[cfg(feature = "v8")]
use crate::include::cppgc::heap::StackStartMarker;
#[cfg(feature = "v8")]
use crate::include::v8_context::{Context_BackupIncumbentScope, Context_Scope};
#[cfg(feature = "v8")]
use crate::include::v8_exception::TryCatch;
#[cfg(feature = "v8")]
use crate::include::v8_locker::Locker;
#[cfg(feature = "v8")]
use crate::include::v8_maybe::NullMaybeType;
#[cfg(feature = "v8")]
use crate::include::v8_message::ScriptOrigin;
#[cfg(feature = "v8")]
use crate::include::v8_metrics::WasmModuleDecoded;
#[cfg(feature = "v8")]
use crate::include::v8_microtask_queue::{MicrotasksScope, MicrotasksScope_Type};
#[cfg(feature = "v8")]
use crate::include::v8_primitive::String__Utf8Value;
#[cfg(feature = "v8")]
use crate::include::v8_value_serializer::SharedValueConveyor;
#[cfg(feature = "v8")]
use crate::lib::__functional::function::__Cr_function_fn_667c0;
#[cfg(feature = "v8")]
use crate::lib::__memory::allocator::allocator_pair_const_i32_GapMoveTargets;
#[cfg(feature = "v8")]
use crate::lib::__memory::construct_at::{
    __Cr___construct_at_Label_ptr_MaglevSubGraphBuilder_ptr_ref_i32_ref_31b2b,
    __Cr___construct_at_Label_ptr_MaglevSubGraphBuilder_ptr_ref_i32_ref_c55db, __Cr___construct_at_Type_ptr_T_43_4e191,
    __Cr___construct_at_Type_ptr_T_43_6e637, __construct_at_BlockState_ptr,
    __construct_at_MainAllocator_ptr_Heap_ptr_ref_T_InGCTag_ref_43,
    __construct_at_MainAllocator_ptr_LocalHeap_ptr_ref_T_StrongAli, __construct_at_MicrotasksScope_ptr,
    __construct_at_RwxMemoryWriteScope_ptr, __construct_at_T_Isolate_ptr_ref_43,
    __construct_at_T_i32_ref_Zone_ptr_ref_43, __construct_at_UnparkedScope_ptr, __construct_at_Zone_ptr_ref,
};
#[cfg(feature = "v8")]
use crate::lib::__memory::unique_ptr::{
    unique_ptr_Duration, unique_ptr_Instant, unique_ptr_ParsedDate, unique_ptr_ParsedDateTime,
    unique_ptr_ParsedZonedDateTime, unique_ptr_PlainDate, unique_ptr_PlainDateTime, unique_ptr_PlainMonthDay,
    unique_ptr_PlainTime, unique_ptr_PlainYearMonth, unique_ptr_Provider, unique_ptr_ZonedDateTime,
};
#[cfg(feature = "v8")]
use crate::lib::__utility::pair::{
    __Cr_pair_Segment_FreelistHead_150a1, __Cr_pair_Segment_FreelistHead_6d28f, __Cr_pair_Segment_FreelistHead_82fbf,
    __Cr_pair_Segment_FreelistHead_a23c3, __Cr_pair_Segment_FreelistHead_c558a,
    __Cr_pair_const_i32_GapMoveTargets_11e30, __Cr_pair_const_i32_GapMoveTargets_a75c9, pair_Segment_CompactionResult,
    pair_Variable_OpIndex,
};
#[cfg(feature = "v8")]
use crate::lib::__vector::vector::__Cr_vector_pair_fn_void_ptr_13e9a;
#[cfg(feature = "v8")]
use crate::lib::initializer_list::std__initializer_list_Variable_ptr_efc17;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::AnyCalendarKind::temporal_rs_AnyCalendarKind;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ArithmeticOverflow::{ArithmeticOverflow_Value,
temporal_rs_ArithmeticOverflow};
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Disambiguation::temporal_rs_Disambiguation;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DisplayCalendar::temporal_rs_DisplayCalendar;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DisplayOffset::temporal_rs_DisplayOffset;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DisplayTimeZone::temporal_rs_DisplayTimeZone;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::OffsetDisambiguation::temporal_rs_OffsetDisambiguation;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::OwnedRelativeTo::temporal_rs_OwnedRelativeTo;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialDate::temporal_rs_PartialDate;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::RoundingMode::temporal_rs_RoundingMode;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TemporalError::temporal_rs_TemporalError;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TimeZone::temporal_rs_TimeZone;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TransitionDirection::temporal_rs_TransitionDirection;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Unit::temporal_rs_Unit;
#[cfg(feature = "v8")]
use crate::lib::tuple::{tuple_V_Object_V_Word32_V_Word32, tuple_V_Word32, tuple_V_Word64, tuple_ValueNode_ptr_i32};
#[cfg(feature = "v8")]
use crate::lib::variant::{
    __Cr_variant_38731, __Cr_variant_f03ad, __union_0_0_ElementOfImplCorpusType_i32, __variant_detail___base_0c6d9,
    __variant_detail___copy_assignment_c92f9, __variant_detail___copy_constructor_f4995,
    __variant_detail___traits_3951b, __variant_detail___union_39f7b, __variant_detail___union_79a2d,
    __variant_detail___union_8360d, __variant_detail___union_c1de9, __variant_detail___union_d70fb,
    variant_ElementOfImplCorpusType_u32, variant_ExitCodeT_SignalT, variant_i8_ElementOfImplCorpusType,
};
#[cfg(feature = "v8")]
use crate::src::api::api::ObjectVisitorDeepFreezer_ErrorInfo;
#[cfg(feature = "v8")]
use crate::src::ast::ast::VariableProxy;
#[cfg(feature = "v8")]
use crate::src::ast::ast_function_literal_id_reindexer::AllowReindexScope;
#[cfg(feature = "v8")]
use crate::src::ast::scopes::{ClassScope_HeritageParsingScope, Scope};
#[cfg(feature = "v8")]
use crate::src::base::functional::function_ref::{FunctionRef, base_FunctionRef_fn_4e4b8, base_FunctionRef_fn_84929};
#[cfg(feature = "v8")]
use crate::src::base::small_vector::SmallVector_ValueNode_ptr_8;
#[cfg(feature = "v8")]
use crate::src::base::strong_alias::StrongAlias;
#[cfg(feature = "v8")]
use crate::src::base::unique_array::UniqueArray;
#[cfg(feature = "v8")]
use crate::src::base::vector::base_Vector_02473;
#[cfg(feature = "v8")]
use crate::src::baseline::baseline_compiler::BaselineCompiler_CompareBranchCandidate;
#[cfg(feature = "v8")]
use crate::src::baseline::bytecode_offset_iterator::BytecodeOffsetIterator;
#[cfg(feature = "v8")]
use crate::src::codegen::assembler::CpuFeatureScope;
#[cfg(feature = "v8")]
use crate::src::codegen::code_comments::CodeCommentsIterator;
#[cfg(feature = "v8")]
use crate::src::codegen::handler_table::HandlerTable;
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
    DisallowJavascriptExecution, DisallowSideEffectsInInterruptHandler, internal_PerThreadAssertScopeEmpty_4cc17,
    internal_PerThreadAssertScopeEmpty_a2f5d, internal_PerThreadAssertScopeEmpty_b2a27,
};
#[cfg(feature = "v8")]
use crate::src::common::code_memory_access::{RwxMemoryWriteScope, ThreadIsolation_JitPageReference};
#[cfg(feature = "v8")]
use crate::src::compiler::access_info::ElementAccessInfo;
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
use crate::src::compiler::code_assembler::CodeAssembler_CheckedNode;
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
use crate::src::compiler::js_native_context_specialization::JSNativeContextSpecialization_ValueEffectControl;
#[cfg(feature = "v8")]
use crate::src::compiler::load_elimination::LoadElimination_FieldInfo;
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
use crate::src::compiler::pipeline::{CodeAssemblerCompilationJob_TFDataAndPipeline, PipelineCompilationJob_PipelineState};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::assembler::{
    Assembler_9a5c, Assembler_GraphVisitor, Assembler_GraphVisitor_0103, Assembler_GraphVisitor_0a00,
    Assembler_GraphVisitor_1865, Assembler_GraphVisitor_18f2, Assembler_GraphVisitor_23d7, Assembler_GraphVisitor_242c,
    Assembler_GraphVisitor_46d9, Assembler_GraphVisitor_5b86, Assembler_GraphVisitor_7bc5, Assembler_GraphVisitor_8128,
    Assembler_GraphVisitor_81c9, Assembler_GraphVisitor_83cf, Assembler_GraphVisitor_9720, Assembler_GraphVisitor_9ab6,
    Assembler_GraphVisitor_WasmRevecReducer, Assembler_GraphVisitor_WasmShuffleReducer, Assembler_GraphVisitor_a13d,
    Assembler_GraphVisitor_a18e, Assembler_GraphVisitor_ba3d, Assembler_GraphVisitor_bef9, Assembler_GraphVisitor_c1bf,
    Assembler_GraphVisitor_c47c, Assembler_GraphVisitor_e513, Assembler_ReschedulingReducer_GraphVisitor,
    Assembler_ee4f, CatchScopeImpl, EmitProjectionReducer,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::branch_elimination_reducer::BranchEliminationReducer_KnownCondition;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::graph::Block;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::{OpIndex, V, V_4d42, Word, WordWithBits};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{
    LateLoadEliminationAnalyzer_Snapshot, turboshaft_LateLoadEliminationReducer_5058f,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::memory_optimization_reducer::{MemoryAnalyzer, MemoryAnalyzer_BlockState};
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
    NoKeyData, SnapshotTableKey, SnapshotTableKey_Type_NoKeyData, SnapshotTableKey_bool_NoKeyData,
    SnapshotTable_Snapshot, turboshaft_SnapshotTableEntry_13633,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::store_store_elimination_reducer::{MaybeRedundantStoresKeyData, StoreObservability};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::types::{FloatType, Type, WordType};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::use_map::UseMap;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::value_numbering_reducer::{ValueNumberingReducer_dc90, ValueNumberingReducer_eec5};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_code_coverage_reducer::WasmCodeCoverageReducer_4963;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::WasmLoadEliminationAnalyzer_Snapshot;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_revec_reducer::{OffsetDiff, SLPTree_ExtendIntToF32x4Info};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::{
    DemandedByteAnalysis_DemandState, ShuffleWindows, WasmShuffleAnalyzer_DotCandidate,
    WasmShuffleAnalyzer_NarrowShuffleCandidate,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_wrappers::WasmInlinedFunctionData;
#[cfg(feature = "v8")]
use crate::src::debug::debug::{DisableTemporaryObjectTracking, SuppressDebug};
#[cfg(feature = "v8")]
use crate::src::debug::debug_interface::SideEffectCheckScope;
#[cfg(feature = "v8")]
use crate::src::debug::debug_scope_info::DebugScriptScope;
#[cfg(feature = "v8")]
use crate::src::execution::isolate::{Isolate, Isolate_ExceptionScope, SetCurrentIsolateScope};
#[cfg(feature = "v8")]
use crate::src::execution::microtask_queue::MicrotaskQueue;
#[cfg(feature = "v8")]
use crate::src::execution::vm_state::VMState;
#[cfg(feature = "v8")]
use crate::src::handles::handles::{DirectHandle, DirectHandleVector, Handle, HandleScope};
#[cfg(feature = "v8")]
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeObjectHandle};
#[cfg(feature = "v8")]
use crate::src::handles::persistent_handles::PersistentHandlesScope;
#[cfg(feature = "v8")]
use crate::src::heap::allocation_observer::AllocationCounter;
#[cfg(feature = "v8")]
use crate::src::heap::base::active_system_pages::ActiveSystemPages;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_base::CheckedAllocationSampler;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_page::BasePage;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::metric_recorder::{MetricRecorder_GCCycle, MetricRecorder_MainThreadIncrementalMark};
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::stats_collector::StatsCollector_InternalScope;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::sweeper::SweepingState_SweptPageState;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_js::cpp_heap::{
    SweepingOnMutatorThreadForGlobalHandlesScope, WeakProcessingForGlobalHandlesScope,
};
#[cfg(feature = "v8")]
use crate::src::heap::heap::{EmbedderStackStateScope, Heap, IgnoreLocalGCRequests};
#[cfg(feature = "v8")]
use crate::src::heap::local_heap::LocalHeap;
#[cfg(feature = "v8")]
use crate::src::heap::main_allocator::{LinearAreaOriginalData, MainAllocator, MainAllocator_InGCTag};
#[cfg(feature = "v8")]
use crate::src::heap::mark_compact::ProfilingMigrationObserver;
#[cfg(feature = "v8")]
use crate::src::heap::marking_worklist::MarkingWorklists_Local;
#[cfg(feature = "v8")]
use crate::src::heap::memory_allocator::MemoryAllocator_MemoryChunkAllocationResult;
#[cfg(feature = "v8")]
use crate::src::heap::memory_balancer::MemoryBalancer_SmoothedBytesAndDuration;
#[cfg(feature = "v8")]
use crate::src::heap::memory_pool::{MemoryPool_PooledVirtualMemory, PooledPage, PooledPage_Result_};
#[cfg(feature = "v8")]
use crate::src::heap::paged_spaces::CompactionSpace;
#[cfg(feature = "v8")]
use crate::src::heap::parked_scope::{ParkedMutexGuard, UnparkedScope};
#[cfg(feature = "v8")]
use crate::src::heap::safepoint::{GlobalSafepointScope, IsolateSafepointScope, SafepointScope};
#[cfg(feature = "v8")]
use crate::src::inspector::string_16::String16;
#[cfg(feature = "v8")]
use crate::src::inspector::string_util::Binary;
#[cfg(feature = "v8")]
use crate::src::interpreter::bytecode_generator::{
    BytecodeGenerator_ContextScope, BytecodeGenerator_CurrentScope, BytecodeGenerator_HoleCheckElisionScope,
};
#[cfg(feature = "v8")]
use crate::src::interpreter::bytecode_source_info::BytecodeSourceInfo;
#[cfg(feature = "v8")]
use crate::src::interpreter::interpreter::BytecodeHandlerData;
#[cfg(feature = "v8")]
use crate::src::json::json_stringifier::FastJsonStringifier;
#[cfg(feature = "v8")]
use crate::src::logging::counters_scopes::{OptionalTimedHistogramScope, TimedHistogramScope};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_basic_block::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph::Graph;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_builder::{
    MaglevGraphBuilder, MaglevGraphBuilder_ContinuationOffsets, MaglevGraphBuilder_MaglevSubGraphBuilder,
};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_labeller::MaglevGraphLabellerScope;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_optimizer::MaglevGraphOptimizer;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_interpreter_frame_state::MergePointInterpreterFrameState;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{BasicBlockRef, OpProperties, ValueNode, VirtualObject};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_kna_processor::RecomputeKnownNodeAspectsProcessor;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_known_node_aspects::{IgnoreListCursor, LoopInvariantPropertyFilter};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_loop_peeler::MaglevLoopPeeler_LoopInfo;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_map_inference::MapInference;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_phi_representation_selector::MaglevPhiRepresentationSelector;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_range::Range;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_range_verification::MaglevRangeVerificationProcessor;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_reducer::{MaglevReducer_PendingSplice, SubgraphBase_Label, SubgraphBase_Variable};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_truncation::TruncationProcessor;
#[cfg(feature = "v8")]
use crate::src::objects::allocation_site::AllocationSite;
#[cfg(feature = "v8")]
use crate::src::objects::bigint::FreshlyAllocatedBigInt;
#[cfg(feature = "v8")]
use crate::src::objects::code::{Code, GcSafeCode};
#[cfg(feature = "v8")]
use crate::src::objects::contexts::NativeContext;
#[cfg(feature = "v8")]
use crate::src::objects::debug_objects::DebugInfo;
#[cfg(feature = "v8")]
use crate::src::objects::feedback_vector::FeedbackNexus;
#[cfg(feature = "v8")]
use crate::src::objects::fixed_array::FixedArray;
#[cfg(feature = "v8")]
use crate::src::objects::heap_number::HeapNumber;
#[cfg(feature = "v8")]
use crate::src::objects::heap_object::HeapObject;
#[cfg(feature = "v8")]
use crate::src::objects::instruction_stream::{InstructionStream, InstructionStream_WriteBarrierPromise};
#[cfg(feature = "v8")]
use crate::src::objects::internal_index::InternalIndex;
#[cfg(feature = "v8")]
use crate::src::objects::js_array::JSArray;
#[cfg(feature = "v8")]
use crate::src::objects::js_function::JSFunction;
#[cfg(feature = "v8")]
use crate::src::objects::js_objects::JSReceiver;
#[cfg(feature = "v8")]
use crate::src::objects::managed::CppGCManaged_Ptr;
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
use crate::src::objects::property_details::PropertyDetails;
#[cfg(feature = "v8")]
use crate::src::objects::script::Script;
#[cfg(feature = "v8")]
use crate::src::objects::smi::Smi;
#[cfg(feature = "v8")]
use crate::src::objects::string::{
    ConsString, InternalizedString, SeqOneByteString, SeqTwoByteString, String_, String__FlatContent,
};
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{
    Tagged_HeapObject, Tagged_Object, Tagged_Smi, internal_Tagged_351e1, internal_Tagged_c3d49,
};
#[cfg(feature = "v8")]
use crate::src::objects::templates::CFunctionWithSignature;
#[cfg(feature = "v8")]
use crate::src::objects::union::{JSAny, Union_Smi_b316};
#[cfg(feature = "v8")]
use crate::src::parsing::parser::Parser;
#[cfg(feature = "v8")]
use crate::src::parsing::parser_base::ParserBase_BlockState;
#[cfg(feature = "v8")]
use crate::src::parsing::preparser::PreParser;
#[cfg(feature = "v8")]
use crate::src::profiler::heap_snapshot_generator::EntrySourceLocation;
#[cfg(feature = "v8")]
use crate::src::regexp::experimental::experimental_interpreter::{
    NfaInterpreter_InterpreterThread, NfaInterpreter_LookaroundInfo,
};
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_nodes::EmitResult;
#[cfg(feature = "v8")]
use crate::src::sandbox::cppheap_pointer_table::CppHeapPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::external_pointer_table::ExternalPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::hardware_support::DisallowSandboxAccess;
#[cfg(feature = "v8")]
use crate::src::sandbox::js_dispatch_table::JSDispatchEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::segmented_table::{SegmentedTableBase_SegmentBase, SegmentedTable_FreelistHead};
#[cfg(feature = "v8")]
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::snapshot::read_only_serializer::ReadOnlyHeapImageSerializer_UnmappedBody;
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
use crate::src::wasm::baseline::liftoff_assembler::FreezeCacheState;
#[cfg(feature = "v8")]
use crate::src::wasm::baseline::liftoff_compiler::{LiftoffCompiler_OolTrapLabel, LiftoffCompiler_TraceFunctionExit};
#[cfg(feature = "v8")]
use crate::src::wasm::baseline::liftoff_register::LiftoffRegister;
#[cfg(feature = "v8")]
use crate::src::wasm::code_space_access::CodeSpaceWriteScope;
#[cfg(feature = "v8")]
use crate::src::wasm::compilation_environment::CompilationEnv;
#[cfg(feature = "v8")]
use crate::src::wasm::function_compiler::{WasmCompilationResult, WasmCompilationUnit};
#[cfg(feature = "v8")]
use crate::src::wasm::fuzzing::random_module_generation::BodyGen_GeneratorRecursionScope;
#[cfg(feature = "v8")]
use crate::src::wasm::module_compiler::CompileLazyTimingScope;
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::{ModuleTypeIndex, ValueType};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_manager::NativeModule;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_init_expr::WasmInitExpr;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_module::{CompilationPriority, ModuleWireBytes};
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
use crate::src::zone::zone_containers::{ZoneVector, internal_ZoneMap_10317};
#[cfg(feature = "v8")]
use crate::src::zone::zone_list::ZoneList;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___optional_destruct_base_85709<_Tp> {
    pub __val_: _Tp,
    pub __engaged_: bool,
}

impl<_Tp: Copy> __Cr___optional_destruct_base_85709<_Tp> {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[cfg(feature = "v8")]
pub type __optional_destruct_base_InternalScope_0_0_0 =
    __Cr___optional_destruct_base_85709<StatsCollector_InternalScope<0, 0>>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_destruct_base_function_fn_0_90999 =
    __Cr___optional_destruct_base_85709<__Cr_function_703b7<*mut vector_map_string_Value, *const __policy_storage>>;

pub type __Cr___optional_destruct_base_function_fn_0_7bc59 =
    __Cr___optional_destruct_base_85709<__Cr_function_703b7<*mut vector_set_i32, *const __policy_storage>>;

pub type __Cr___optional_destruct_base_function_fn_0_60c72 =
    __Cr___optional_destruct_base_85709<__Cr_function_703b7<*mut vector_string, *const __policy_storage>>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_destruct_base_function_fn_0_72a52 =
    __Cr___optional_destruct_base_85709<__Cr_function_703b7<*mut vector_vector_Value, *const __policy_storage>>;

pub type __Cr___optional_destruct_base_function_fn_0_10e4f =
    __Cr___optional_destruct_base_85709<__Cr_function_703b7<*mut vector_vector_i32, *const __policy_storage>>;

pub type __Cr___optional_destruct_base_function_fn_0_95980 =
    __Cr___optional_destruct_base_85709<__Cr_function_703b7<*mut vector_vector_u8, *const __policy_storage>>;

pub type __Cr___optional_destruct_base_function_fn_0_01867 =
    __Cr___optional_destruct_base_85709<__Cr_function_703b7<*mut vector_vector_u16, *const __policy_storage>>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_destruct_base_function_fn_0_cfcf6 = __Cr___optional_destruct_base_85709<
    __Cr_function_703b7<*mut vector_vector_DriverActionSpec, *const __policy_storage>,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_destruct_base_function_fn_0_902a8 =
    __Cr___optional_destruct_base_85709<__Cr_function_703b7<*mut vector_vector_EdgeSpec, *const __policy_storage>>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_destruct_base_function_fn_0_1b078 = __Cr___optional_destruct_base_85709<
    __Cr_function_703b7<*mut vector_vector_SourceModuleSpec, *const __policy_storage>,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_destruct_base_function_fn_0_512b5 =
    __Cr___optional_destruct_base_85709<__Cr_function_703b7<*mut vector_vector_StmtSpec, *const __policy_storage>>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_destruct_base_function_fn_0_9752c =
    __Cr___optional_destruct_base_85709<__Cr_function_703b7<*mut vector_vector_FuzzBinopOp, *const __policy_storage>>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_destruct_base_function_fn_0_98120 =
    __Cr___optional_destruct_base_85709<__Cr_function_703b7<*mut vector_vector_FieldType, *const __policy_storage>>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_destruct_base_function_fn_0_70bc2 =
    __Cr___optional_destruct_base_85709<__Cr_function_703b7<*mut vector_vector_Module, *const __policy_storage>>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_destruct_base_function_fn_0_c7ede = __Cr___optional_destruct_base_85709<
    __Cr_function_703b7<*mut vector_vector_RecursionGroup, *const __policy_storage>,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_destruct_base_function_fn_0_3c390 =
    __Cr___optional_destruct_base_85709<__Cr_function_703b7<*mut vector_vector_SubType, *const __policy_storage>>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_destruct_base_function_fn_0_a677e =
    __Cr___optional_destruct_base_85709<__Cr_function_703b7<*mut vector_vector_ValType, *const __policy_storage>>;

#[cfg(feature = "torque_base")]
pub type __Cr___optional_destruct_base_function_fn_0_9da27 =
    __Cr___optional_destruct_base_85709<__Cr_function_703b7<*mut LocationReference, *const __policy_storage>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_destruct_base_function_fn_0_8a027 =
    __Cr___optional_destruct_base_85709<__Cr_function_703b7<*const __policy_storage, *mut Node>>;

#[cfg(feature = "v8")]
pub type __optional_destruct_base_64d8 =
    __Cr___optional_destruct_base_85709<pair<ThreadIsolation_JitPageReference, ThreadIsolation_JitPageReference>>;

#[cfg(feature = "v8")]
pub type __optional_destruct_base_shared_ptr_WasmWrapperHandle_0 =
    __Cr___optional_destruct_base_85709<shared_ptr<WasmWrapperHandle, *mut WasmWrapperHandle>>;

impl rt::Destroy for __Cr___optional_destruct_base_85709<string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___optional_destruct_base_85709<string>) {
        __Cr___optional_destruct_base_85709::<string>::__Cr_dtor_1c132(this)
    }
}

#[cfg(feature = "unittests")]
pub type __optional_destruct_base_tuple_CopyableAny_CopyableAny_0 =
    __Cr___optional_destruct_base_85709<__Cr_tuple_273e7<CopyableAny, CopyableAny, __tuple_impl_d752>>;

#[cfg(feature = "unittests")]
pub type __optional_destruct_base_tuple_tuple_CopyableAny_0 =
    __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>>;

#[cfg(feature = "shell")]
pub type __optional_destruct_base_UniqueArray_i8_0 = __Cr___optional_destruct_base_85709<UniqueArray<i8, *mut i8>>;

#[cfg(feature = "v8")]
pub type __optional_destruct_base_ZoneMap_i32_i32_0 =
    __Cr___optional_destruct_base_85709<internal_ZoneMap_10317<i32, i32>>;

#[cfg(feature = "v8")]
pub type __optional_destruct_base_ZoneVector_ZoneVector_bool_0 =
    __Cr___optional_destruct_base_85709<ZoneVector<ZoneVector<bool>>>;

#[cfg(feature = "v8")]
pub type __optional_destruct_base_Label_0 = __Cr___optional_destruct_base_85709<
    SubgraphBase_Label<MaglevGraphBuilder_MaglevSubGraphBuilder, MaglevGraphBuilder>,
>;

impl __Cr___optional_destruct_base_85709<Cord> {
    #[inline]
    pub unsafe fn __Cr_dtor_edfe7(this: *mut Self) {
        if (*this).__engaged_ {
            Cord::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn ctor_Cord_ref(this: *mut Self, p1: in_place_t, __args: *mut Cord) {
        Cord::ctor(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }
}

impl __Cr___optional_destruct_base_85709<Stream> {
    #[inline]
    pub unsafe fn __Cr_dtor_19eb3(this: *mut Self) {
        if (*this).__engaged_ {
            Stream::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_0b7b8(this: *mut Self) {
        if (*this).__engaged_ {
            Stream::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>> {
    #[inline]
    pub unsafe fn __Cr_dtor_3285f(this: *mut Self) {
        if (*this).__engaged_ {
            DictionaryEntry::<__Cr_vector_a38e9<T, allocator<T>>>::internal_dtor_bced5(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_96_89823(
        p1: in_place_t,
        __args: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    ) -> Self {
        Self { __val_: DictionaryEntry::<__Cr_vector_a38e9<T, allocator<T>>>::new(__args), __engaged_: true }
    }

    #[inline]
    pub unsafe fn __Cr_reset_a0807(this: *mut Self) {
        if (*this).__engaged_ {
            DictionaryEntry::<__Cr_vector_a38e9<T, allocator<T>>>::internal_dtor_bced5(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl<T: Copy> __Cr___optional_destruct_base_85709<__Cr_list_f801f<T, allocator<T>>> {
    #[inline]
    pub unsafe fn __Cr_dtor_41fe3(this: *mut Self) {
        if (*this).__engaged_ {
            __Cr_list_f801f::<T, allocator<T>>::__Cr_dtor_abdb5(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_T_96_4fa55(
        this: *mut Self,
        p1: in_place_t,
        __args: *mut __Cr_list_f801f<T, allocator<T>>,
    ) {
        __Cr_list_f801f::<T, allocator<T>>::__Cr_ctor_T_4486f(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_T_96_5b073(
        this: *mut Self,
        p1: in_place_t,
        __args: *mut __Cr_list_f801f<T, allocator<T>>,
    ) where
        __allocation_guard<allocator<__list_node<T>>, __list_node<T>>: rt::Destroy,
    {
        __Cr_list_f801f::<T, allocator<T>>::__Cr_ctor_T_f7d39(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_T_96_72e75(
        this: *mut Self,
        p1: in_place_t,
        __args: *mut __Cr_list_f801f<T, allocator<T>>,
    ) where
        __allocation_guard<allocator<__list_node<T>>, __list_node<T>>: rt::Destroy,
    {
        __Cr_list_f801f::<T, allocator<T>>::__Cr_ctor_T_c76db(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr_reset_72e67(this: *mut Self) {
        if (*this).__engaged_ {
            __Cr_list_f801f::<T, allocator<T>>::__Cr_dtor_abdb5(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<string> {
    #[inline]
    pub unsafe fn __Cr_dtor_1c132(this: *mut Self) {
        if (*this).__engaged_ {
            string::__Cr_dtor_8796b(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn ctor_string(this: *mut Self, p1: in_place_t, __args: *mut string) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }
}

impl<T: Copy> __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>> {
    #[inline]
    pub unsafe fn __Cr_dtor_ceaeb(this: *mut Self) {
        if (*this).__engaged_ {
            __Cr_vector_a38e9::<T, allocator<T>>::__Cr_dtor_29b11(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_af8cd(this: *mut Self) {
        if (*this).__engaged_ {
            __Cr_vector_a38e9::<T, allocator<T>>::__Cr_dtor_6810b(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_96_61585(
        p1: in_place_t,
        __args: *mut __Cr_vector_a38e9<T, allocator<T>>,
    ) -> Self {
        Self { __val_: __Cr_vector_a38e9::<T, allocator<T>>::__Cr_new_T_8c437(__args), __engaged_: true }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_T_96_f95b1(
        this: *mut Self,
        p1: in_place_t,
        __args: *mut __Cr_vector_a38e9<T, allocator<T>>,
    ) where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        __Cr_vector_a38e9::<T, allocator<T>>::__Cr_ctor_T_b7b0f(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_T_96_ba3c9(
        this: *mut Self,
        p1: in_place_t,
        __args: *const __Cr_vector_a38e9<T, allocator<T>>,
    ) where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        __Cr_vector_a38e9::<T, allocator<T>>::__Cr_ctor_T_b7b0f(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr_reset_54809(this: *mut Self) {
        if (*this).__engaged_ {
            __Cr_vector_a38e9::<T, allocator<T>>::__Cr_dtor_6810b(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl<_Tp: Copy> __Cr___optional_destruct_base_85709<_Tp> {
    #[inline]
    pub unsafe fn __Cr_dtor_c41a1(this: *mut Self) {}

    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room::<_Tp>(), __engaged_: false } }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(*this).__null_state_() = 0;
        (*this).__engaged_ = false;
    }

    #[inline]
    pub unsafe fn __Cr_reset_b960d(this: *mut Self) {
        if (*this).__engaged_ {
            (*this).__engaged_ = false;
        }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __Cr___optional_destruct_base_85709<ParserBase_BlockState<T>> {
    #[inline]
    pub unsafe fn __Cr_dtor_e04a9(this: *mut Self) {
        if (*this).__engaged_ {
            ParserBase_BlockState::<T>::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_c8bed(this: *mut Self) {
        if (*this).__engaged_ {
            ParserBase_BlockState::<T>::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

#[cfg(feature = "v8")]
impl<const N: u16> __Cr___optional_destruct_base_85709<VMState<N>> {
    #[inline]
    pub unsafe fn __Cr_dtor_16ca7(this: *mut Self) {
        if (*this).__engaged_ {
            VMState::<N>::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_6773f(this: *mut Self) {
        if (*this).__engaged_ {
            VMState::<N>::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

#[cfg(feature = "torque_base")]
impl<T: Copy> __Cr___optional_destruct_base_85709<Stack<T>> {
    #[inline]
    pub unsafe fn __Cr_dtor_71f3d(this: *mut Self) {
        if (*this).__engaged_ {
            Stack::<T>::torque_dtor_5c787(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_96_20243(p1: in_place_t, __args: *mut Stack<T>) -> Self {
        Self { __val_: Stack::<T>::new_T(__args), __engaged_: true }
    }
}

impl __Cr___optional_destruct_base_85709<string> {
    #[inline]
    pub unsafe fn ctor_in_place_t_i8_array_ref_96<const N: usize>(
        this: *mut Self,
        p1: in_place_t,
        __args: *const [i8; N],
    ) {
        string::ctor_0(&raw mut (*this).__val_, __args as *const i8, rt::zeroed!(allocator<i8>));
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn ctor_in_place_t_string_ref_96(this: *mut Self, p1: in_place_t, __args: *const string) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr_reset_7b03d(this: *mut Self) {
        if (*this).__engaged_ {
            string::__Cr_dtor_8796b(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl<T: Copy> __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>> {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_T_96_8dcf3(
        this: *mut Self,
        p1: in_place_t,
        __args: *mut __Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>,
    ) {
        __Cr_tuple_39ed7::<__Cr_list_f801f<T, allocator<T>>>::ctor(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }
}

impl<T: Copy> __Cr___optional_destruct_base_85709<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_96_2e8b5(
        p1: in_place_t,
        __args: *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
    ) -> Self {
        Self { __val_: __Cr_unique_ptr_3dab3::<T, __Cr_default_delete_b7b17<T>>::new(__args), __engaged_: true }
    }
}

#[cfg(feature = "v8")]
impl __Cr___optional_destruct_base_85709<Zone> {
    #[inline]
    pub unsafe fn ctor_in_place_t_AccountingAllocator_ptr_ref_i8_array<const N: usize>(
        this: *mut Self,
        p1: in_place_t,
        __args: *mut AccountingAllocator,
        __args_3: *const [i8; N],
    ) {
        Zone::ctor(&raw mut (*this).__val_, __args, __args_3 as *const i8);
        (*this).__engaged_ = true;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___optional_destruct_base_48189<_Tp> {
    pub __val_: _Tp,
    pub __engaged_: bool,
}

impl<_Tp: Copy> __Cr___optional_destruct_base_48189<_Tp> {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

impl<_Tp: Copy> __Cr___optional_destruct_base_48189<_Tp> {
    #[inline]
    pub unsafe fn __Cr_op_assign_T_69acd(this: *mut Self, p1: *mut Self) -> *mut Self {
        *(this as *mut __optional_destruct_base_Union<_Tp>) = *(p1 as *mut __optional_destruct_base_Union<_Tp>);
        (*this).__engaged_ = (*p1).__engaged_;
        this
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_T_8506b(this: *mut Self, p1: *const Self) -> *mut Self {
        *(this as *mut __optional_destruct_base_Union<_Tp>) = *(p1 as *const __optional_destruct_base_Union<_Tp>);
        (*this).__engaged_ = (*p1).__engaged_;
        this
    }

    #[inline]
    pub unsafe fn __Cr_new_1cf99() -> Self { Self { __val_: rt::room::<_Tp>(), __engaged_: false } }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(*this).__null_state_() = 0;
        (*this).__engaged_ = false;
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_132_e9223(p1: in_place_t, __args: _Tp) -> Self {
        Self { __val_: __args, __engaged_: true }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_132_2e335(p1: in_place_t, __args: *const _Tp) -> Self {
        Self { __val_: *__args, __engaged_: true }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_132_e612d(p1: in_place_t, __args: *mut _Tp) -> Self {
        Self { __val_: *__args, __engaged_: true }
    }

    #[inline]
    pub unsafe fn reset(this: *mut Self) {
        if (*this).__engaged_ {
            (*this).__engaged_ = false;
        }
    }
}

pub type __optional_destruct_base_array_i32_4_1 = __Cr___optional_destruct_base_48189<__Cr_array_b7f31<i32, 4>>;

pub type __optional_destruct_base_array_u8_16_1 = __Cr___optional_destruct_base_48189<__Cr_array_b7f31<u8, 16>>;

pub type __optional_destruct_base_pair_i32_i32_1 = __Cr___optional_destruct_base_48189<pair<i32, i32>>;

pub type __optional_destruct_base_pair_u32_u32_1 = __Cr___optional_destruct_base_48189<pair<u32, u32>>;

pub type __optional_destruct_base_pair_usize_usize_1 = __Cr___optional_destruct_base_48189<pair<usize, usize>>;

#[cfg(feature = "v8")]
pub type __optional_destruct_base_2ac1 =
    __Cr___optional_destruct_base_48189<pair<MaybeObjectHandle, MaybeObjectHandle>>;

#[cfg(feature = "v8")]
pub type __optional_destruct_base_pair_ContextRef_usize_1 =
    __Cr___optional_destruct_base_48189<pair<ContextRef, usize>>;

#[cfg(feature = "v8")]
pub type __optional_destruct_base_pair_Node_ptr_u32_1 = __Cr___optional_destruct_base_48189<pair<*mut Node, u32>>;

#[cfg(feature = "v8")]
pub type __optional_destruct_base_pair_Node_ptr_usize_1 = __Cr___optional_destruct_base_48189<pair<*mut Node, usize>>;

#[cfg(feature = "v8")]
pub type __optional_destruct_base_pair_UseInterval_UseInterval_1 =
    __Cr___optional_destruct_base_48189<pair<UseInterval, UseInterval>>;

#[cfg(feature = "v8")]
pub type __optional_destruct_base_pair_ModuleTypeIndex_u32_1 =
    __Cr___optional_destruct_base_48189<pair<ModuleTypeIndex, u32>>;

pub type __optional_destruct_base_string_view_1 =
    __Cr___optional_destruct_base_48189<basic_string_view<i8, char_traits_i8>>;

pub type __optional_destruct_base_632e = __Cr___optional_destruct_base_48189<__Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>>;

#[cfg(feature = "unittests")]
pub type __optional_destruct_base_8f04 =
    __Cr___optional_destruct_base_48189<__Cr_tuple_273e7<u8, ElementOfImplCorpusType, __tuple_impl_2842>>;

#[cfg(feature = "v8")]
pub type __optional_destruct_base_tuple_V_Map_1 = __Cr___optional_destruct_base_48189<__Cr_tuple_39ed7<V<Map>>>;

#[cfg(feature = "unittests")]
pub type __optional_destruct_base_0ec7 = __Cr___optional_destruct_base_48189<
    __Cr_variant_38731<ElementOfImplCorpusType, i32, __union_0_0_ElementOfImplCorpusType_i32>,
>;

pub type __optional_destruct_base_Flags_Flag_u32_1 = __Cr___optional_destruct_base_48189<Flags<u32, u32>>;

pub type __optional_destruct_base_Flags_1 = __Cr___optional_destruct_base_48189<Flags<i32, i32>>;

#[cfg(feature = "v8")]
pub type __optional_destruct_base_JSDispatchHandle_1 =
    __Cr___optional_destruct_base_48189<StrongAlias<JSDispatchHandleAliasTag, u32>>;

#[cfg(feature = "v8")]
pub type __optional_destruct_base_ResizableFlag_1 =
    __Cr___optional_destruct_base_48189<StrongAlias<ResizableFlagTag, bool>>;

#[cfg(feature = "v8")]
pub type __optional_destruct_base_AllowHandleDereference_1 =
    __Cr___optional_destruct_base_48189<internal_PerThreadAssertScopeEmpty_b2a27<true, 4>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_destruct_base_FreelistHead_1_bc83f =
    __Cr___optional_destruct_base_48189<SegmentedTable_FreelistHead<CppHeapPointerTableEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_destruct_base_FreelistHead_1_d2c1c =
    __Cr___optional_destruct_base_48189<SegmentedTable_FreelistHead<ExternalPointerTableEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_destruct_base_FreelistHead_1_6ef36 =
    __Cr___optional_destruct_base_48189<SegmentedTable_FreelistHead<JSDispatchEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_destruct_base_FreelistHead_1_99717 =
    __Cr___optional_destruct_base_48189<SegmentedTable_FreelistHead<TrustedPointerTableEntry, 67108864>>;

#[cfg(feature = "v8")]
pub type __optional_destruct_base_Tagged_Code_1 =
    __Cr___optional_destruct_base_48189<internal_Tagged_c3d49<Code, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type __optional_destruct_base_Tagged_ConsString_1 =
    __Cr___optional_destruct_base_48189<internal_Tagged_c3d49<ConsString, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type __optional_destruct_base_Tagged_DebugInfo_1 =
    __Cr___optional_destruct_base_48189<internal_Tagged_c3d49<DebugInfo, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type __optional_destruct_base_Tagged_GcSafeCode_1 =
    __Cr___optional_destruct_base_48189<internal_Tagged_c3d49<GcSafeCode, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type __optional_destruct_base_Tagged_InstructionStream_1 =
    __Cr___optional_destruct_base_48189<internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type __optional_destruct_base_Tagged_JSFunction_1 =
    __Cr___optional_destruct_base_48189<internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type __optional_destruct_base_Tagged_NativeContext_1 =
    __Cr___optional_destruct_base_48189<internal_Tagged_c3d49<NativeContext, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type __optional_destruct_base_Tagged_PropertyCell_1 =
    __Cr___optional_destruct_base_48189<internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type __optional_destruct_base_Tagged_Script_1 =
    __Cr___optional_destruct_base_48189<internal_Tagged_c3d49<Script, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type __optional_destruct_base_f98b =
    __Cr___optional_destruct_base_48189<internal_Tagged_351e1<Union_Smi_b316, Tagged_Object>>;

#[cfg(feature = "v8")]
pub type __optional_destruct_base_ZoneList_Vector_u8_1 =
    __Cr___optional_destruct_base_48189<ZoneList<base_Vector_02473<u8>>>;

#[cfg(feature = "v8")]
pub type __optional_destruct_base_ZoneList_Vector_u16_1 =
    __Cr___optional_destruct_base_48189<ZoneList<base_Vector_02473<u16>>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_destruct_base_KnownCondition_1_1e678 = __Cr___optional_destruct_base_48189<
    BranchEliminationReducer_KnownCondition<EmitProjectionReducer<ValueNumberingReducer_dc90>>,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_destruct_base_KnownCondition_1_4110d = __Cr___optional_destruct_base_48189<
    BranchEliminationReducer_KnownCondition<EmitProjectionReducer<ValueNumberingReducer_eec5>>,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_destruct_base_KnownCondition_1_334ad = __Cr___optional_destruct_base_48189<
    BranchEliminationReducer_KnownCondition<turboshaft_LateLoadEliminationReducer_5058f<WasmCodeCoverageReducer_4963>>,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_destruct_base_KnownCondition_1_4b2d6 = __Cr___optional_destruct_base_48189<
    BranchEliminationReducer_KnownCondition<MachineOptimizationReducer<EmitProjectionReducer_2ea3>>,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_destruct_base_Snapshot_1_8dfb2 =
    __Cr___optional_destruct_base_48189<SnapshotTable_Snapshot<OpIndex, VariableData>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_destruct_base_Snapshot_1_2f2b5 =
    __Cr___optional_destruct_base_48189<SnapshotTable_Snapshot<StoreObservability, MaybeRedundantStoresKeyData>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_destruct_base_Snapshot_1_8c91c =
    __Cr___optional_destruct_base_48189<SnapshotTable_Snapshot<Type, NoKeyData>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_destruct_base_Variable_1_c2b76 = __Cr___optional_destruct_base_48189<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
>;

#[cfg(feature = "v8")]
pub type __optional_destruct_base_V_Word32_1 = __Cr___optional_destruct_base_48189<V<WordWithBits<32>>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_destruct_base_Variable_1_07508 = __Cr___optional_destruct_base_48189<
    SubgraphBase_Variable<MaglevGraphBuilder_MaglevSubGraphBuilder, MaglevGraphBuilder>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_Union<_Tp> {
    pub __val_: _Tp,
}

impl<_Tp: Copy> __optional_destruct_base_Union<_Tp> {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[cfg(feature = "v8")]
pub type __optional_destruct_base_Variable_1_Union = __optional_destruct_base_Union<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
>;

impl __Cr___optional_destruct_base_48189<i32> {
    #[inline]
    pub unsafe fn __Cr_new_8dd51() -> Self { Self { __val_: 0, __engaged_: false } }
}

impl __Cr___optional_destruct_base_48189<i8> {
    #[inline]
    pub unsafe fn __Cr_new_65c23() -> Self { Self { __val_: 0, __engaged_: false } }
}

impl<T: Copy> __Cr___optional_destruct_base_48189<*const T> {
    #[inline]
    pub unsafe fn __Cr_new_a79f5() -> Self { Self { __val_: std::ptr::null::<T>(), __engaged_: false } }
}

impl<T: Copy> __Cr___optional_destruct_base_48189<*mut T> {
    #[inline]
    pub unsafe fn __Cr_new_4b355() -> Self { Self { __val_: std::ptr::null_mut::<T>(), __engaged_: false } }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_132_bbbcb<U: Copy>(p1: in_place_t, __args: *mut U) -> Self {
        Self { __val_: __args as *mut T, __engaged_: true }
    }
}

impl __Cr___optional_destruct_base_48189<u8> {
    #[inline]
    pub unsafe fn __Cr_new_353ed() -> Self { Self { __val_: 0, __engaged_: false } }
}

impl __Cr___optional_destruct_base_48189<usize> {
    #[inline]
    pub unsafe fn __Cr_new_a9a87() -> Self { Self { __val_: 0, __engaged_: false } }

    #[inline]
    pub unsafe fn new_in_place_t_i32_ref_132(p1: in_place_t, __args: i32) -> Self {
        Self { __val_: __args as usize, __engaged_: true }
    }
}

impl __Cr___optional_destruct_base_48189<u32> {
    #[inline]
    pub unsafe fn __Cr_new_aec91() -> Self { Self { __val_: 0, __engaged_: false } }
}

impl __Cr___optional_destruct_base_48189<u16> {
    #[inline]
    pub unsafe fn __Cr_new_13fc3() -> Self { Self { __val_: 0, __engaged_: false } }
}

impl __optional_destruct_base_string_view_1 {
    #[inline]
    pub unsafe fn new_in_place_t_i8_array_ref_132<const N: usize>(p1: in_place_t, __args: *const [i8; N]) -> Self {
        Self {
            __val_: basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(__args as *const i8),
            __engaged_: true,
        }
    }
}

#[cfg(feature = "v8")]
impl __Cr___optional_destruct_base_48189<temporal_rs_ArithmeticOverflow> {
    #[inline]
    pub unsafe fn new_in_place_t_Value_ref_132(p1: in_place_t, __args: ArithmeticOverflow_Value) -> Self {
        Self { __val_: temporal_rs_ArithmeticOverflow::new_Value(__args), __engaged_: true }
    }
}

impl __Cr___optional_destruct_base_48189<MemoryRegion> {
    #[inline]
    pub unsafe fn ctor_MemoryRegion(this: *mut Self, p1: in_place_t, __args: *mut MemoryRegion) {
        (*this).__val_ = *__args;
        (*this).__engaged_ = true;
    }
}

#[cfg(feature = "v8")]
impl __Cr___optional_destruct_base_48189<Handle<Object>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_132_4ad13<T: Copy>(p1: in_place_t, __args: Handle<T>) -> Self {
        Self { __val_: Handle::<Object>::new_T_172::<T>(__args), __engaged_: true }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __Cr___optional_destruct_base_48189<MaybeDirectHandle<T>> {
    #[inline]
    pub unsafe fn new_in_place_t_NullMaybeType_ref_132(p1: in_place_t, __args: NullMaybeType) -> Self {
        Self { __val_: MaybeDirectHandle::<T>::new_NullMaybeType(__args), __engaged_: true }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __Cr___optional_destruct_base_48189<TNode<T>> {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_132_a3725<U: Copy>(p1: in_place_t, __args: TNode<U>) -> Self {
        Self { __val_: TNode::<T>::new_T::<U>(__args), __engaged_: true }
    }
}

#[cfg(feature = "v8")]
impl __Cr___optional_destruct_base_48189<TNode<JSReceiver>> {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_132_46c75<T: Copy>(
        p1: in_place_t,
        __args: *mut CodeAssembler_CheckedNode<T, true, false>,
    ) -> Self {
        Self { __val_: CodeAssembler_CheckedNode::<T, true, false>::to_TNode_JSReceiver(__args), __engaged_: true }
    }
}

#[cfg(feature = "v8")]
impl __Cr___optional_destruct_base_48189<Type> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_132_f01ff<const N: usize>(p1: in_place_t, __args: *mut WordType<N>) -> Self {
        Self { __val_: (*__args).base, __engaged_: true }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base<_Tp, T> {
    pub base: T,
    pub _of: std::marker::PhantomData<_Tp>,
}

pub type __Cr___optional_storage_base_Type_ba89e =
    __optional_storage_base<i32, __Cr___optional_destruct_base_48189<i32>>;

impl<_Tp: Copy> __optional_storage_base<_Tp, __Cr___optional_destruct_base_48189<_Tp>> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_38d71(p1: in_place_t, p2: _Tp) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<_Tp>::__Cr_new_in_place_t_T_132_e9223(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_fc631() -> Self {
        Self { base: __Cr___optional_destruct_base_48189::<_Tp>::__Cr_new_1cf99(), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_T_f2d1d(this: *mut Self, p1: *mut Self) -> *mut Self {
        __Cr___optional_destruct_base_48189::<_Tp>::__Cr_op_assign_T_69acd(
            this as *mut __Cr___optional_destruct_base_48189<_Tp>,
            p1 as *mut __Cr___optional_destruct_base_48189<_Tp>,
        );
        this
    }

    #[inline]
    pub unsafe fn __Cr_ctor_39523(this: *mut Self) {
        __Cr___optional_destruct_base_48189::<_Tp>::ctor(this as *mut __Cr___optional_destruct_base_48189<_Tp>);
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_T_1309d(this: *mut Self, p1: *const Self) -> *mut Self {
        __Cr___optional_destruct_base_48189::<_Tp>::__Cr_op_assign_T_8506b(
            this as *mut __Cr___optional_destruct_base_48189<_Tp>,
            p1 as *const __Cr___optional_destruct_base_48189<_Tp>,
        );
        this
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_68015(p1: in_place_t, p2: *const _Tp) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<_Tp>::__Cr_new_in_place_t_T_132_2e335(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_d5a73(p1: in_place_t, p2: *mut _Tp) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<_Tp>::__Cr_new_in_place_t_T_132_e612d(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_has_value_const_bef97(self) -> bool { self.base.__engaged_ }

    #[inline]
    pub unsafe fn __Cr_has_value_const_8f61d(this: *const Self) -> bool { (*this).base.__engaged_ }

    #[inline]
    pub unsafe fn __Cr___get_96e0b(this: *mut Self) -> *mut _Tp { &raw mut (*this).base.__val_ }

    #[inline]
    pub unsafe fn __Cr___get_const_c6d5b(this: *const Self) -> *const _Tp { &raw const (*this).base.__val_ }

    #[inline]
    pub unsafe fn __Cr___get_cdaef(this: *mut Self) -> *mut _Tp { &raw mut (*this).base.__val_ }

    #[inline]
    pub unsafe fn __Cr___construct_T_163_bb325(this: *mut Self, __args: _Tp) {
        __Cr___construct_at_T_T_43_58845::<_Tp>(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr___construct_T_163_2ad53(this: *mut Self, __args: _Tp) {
        __Cr___construct_at_T_T_43_39fcf::<_Tp>(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr___construct_T_163_713a5(this: *mut Self, __args: *mut _Tp) {
        __Cr___construct_at_T_T_43_03aab::<_Tp>(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __Cr___optional_storage_base_Type_ba89e {
    #[inline]
    pub unsafe fn __Cr_new_16385() -> Self {
        Self { base: __Cr___optional_destruct_base_48189::<i32>::__Cr_new_8dd51(), _of: std::marker::PhantomData }
    }
}

pub type __optional_storage_base_Cord = __optional_storage_base<Cord, __Cr___optional_destruct_base_85709<Cord>>;

impl __optional_storage_base_Cord {
    #[inline]
    pub unsafe fn ctor_in_place_t_Cord_ref(this: *mut Self, p1: in_place_t, p2: *mut Cord) {
        __Cr___optional_destruct_base_85709::<Cord>::ctor_Cord_ref(
            this as *mut __Cr___optional_destruct_base_85709<Cord>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_8f3a0(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<Cord>::__Cr_dtor_edfe7(
            this as *mut __Cr___optional_destruct_base_85709<Cord>,
        );
    }
}

impl<_Tp: Copy> __optional_storage_base<_Tp, __Cr___optional_destruct_base_85709<_Tp>> {
    #[inline]
    pub unsafe fn __Cr_new_0e901() -> Self {
        Self { base: __Cr___optional_destruct_base_85709::<_Tp>::new(), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_95bcf(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<_Tp>::ctor(this as *mut __Cr___optional_destruct_base_85709<_Tp>);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a883f(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<_Tp>::__Cr_dtor_c41a1(
            this as *mut __Cr___optional_destruct_base_85709<_Tp>,
        );
    }

    #[inline]
    pub unsafe fn __Cr_has_value_const_c7ad7(this: *const Self) -> bool { (*this).base.__engaged_ }

    #[inline]
    pub unsafe fn __Cr___get_724cd(this: *mut Self) -> *mut _Tp { &raw mut (*this).base.__val_ }

    #[inline]
    pub unsafe fn __Cr___get_const_24041(this: *const Self) -> *const _Tp { &raw const (*this).base.__val_ }

    #[inline]
    pub unsafe fn __Cr___get_7d6cb(this: *mut Self) -> *mut _Tp { &raw mut (*this).base.__val_ }
}

pub type __optional_storage_base_Duration =
    __optional_storage_base<Duration, __Cr___optional_destruct_base_48189<Duration>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_Span_const_IRObject = __optional_storage_base<
    Span<IRObject, *const IRObject>,
    __Cr___optional_destruct_base_48189<Span<IRObject, *const IRObject>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_380b = __optional_storage_base<
    flat_hash_map_string_string_e516,
    __Cr___optional_destruct_base_85709<flat_hash_map_string_string_e516>,
>;

pub type __optional_storage_base_Stream = __optional_storage_base<Stream, __Cr___optional_destruct_base_85709<Stream>>;

impl __optional_storage_base_Stream {
    #[inline]
    pub unsafe fn __Cr_dtor_c63ac(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<Stream>::__Cr_dtor_19eb3(
            this as *mut __Cr___optional_destruct_base_85709<Stream>,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_string_ref_string_ref_163_62579(this: *mut Self, __args: *mut string) {
        __construct_at_Stream_string_ref_Stream_ptr(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

pub type __optional_storage_base_bool = __optional_storage_base<bool, __Cr___optional_destruct_base_48189<bool>>;

pub type __optional_storage_base_i8 = __optional_storage_base<i8, __Cr___optional_destruct_base_48189<i8>>;

impl __optional_storage_base_i8 {
    #[inline]
    pub unsafe fn __Cr_new_05f11() -> Self {
        Self { base: __Cr___optional_destruct_base_48189::<i8>::__Cr_new_65c23(), _of: std::marker::PhantomData }
    }
}

#[cfg(feature = "v8")]
pub type __optional_storage_base_const_CompilationDependency_ptr = __optional_storage_base<
    *const CompilationDependency,
    __Cr___optional_destruct_base_48189<*const CompilationDependency>,
>;

impl<T: Copy> __optional_storage_base<*const T, __Cr___optional_destruct_base_48189<*const T>> {
    #[inline]
    pub unsafe fn __Cr_new_d70cb() -> Self {
        Self { base: __Cr___optional_destruct_base_48189::<*const T>::__Cr_new_a79f5(), _of: std::marker::PhantomData }
    }
}

#[cfg(feature = "v8")]
pub type __optional_storage_base_const_FieldInfo_ptr = __optional_storage_base<
    *const LoadElimination_FieldInfo,
    __Cr___optional_destruct_base_48189<*const LoadElimination_FieldInfo>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_const_Operator_ptr =
    __optional_storage_base<*const Operator, __Cr___optional_destruct_base_48189<*const Operator>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_const_Simd128ReplaceLaneOp_ptr = __optional_storage_base<
    *const Simd128ReplaceLaneOp,
    __Cr___optional_destruct_base_48189<*const Simd128ReplaceLaneOp>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_const_Simd128ShuffleOp_ptr =
    __optional_storage_base<*const Simd128ShuffleOp, __Cr___optional_destruct_base_48189<*const Simd128ShuffleOp>>;

#[cfg(feature = "torque_base")]
pub type __optional_storage_base_const_AggregateType_ptr =
    __optional_storage_base<*const AggregateType, __Cr___optional_destruct_base_48189<*const AggregateType>>;

#[cfg(feature = "torque_base")]
pub type __optional_storage_base_const_Callable_ptr =
    __optional_storage_base<*const Callable, __Cr___optional_destruct_base_48189<*const Callable>>;

#[cfg(feature = "torque_base")]
pub type __optional_storage_base_const_ClassType_ptr =
    __optional_storage_base<*const ClassType, __Cr___optional_destruct_base_48189<*const ClassType>>;

#[cfg(feature = "torque_base")]
pub type __optional_storage_base_0d08 = __optional_storage_base<
    *const SpecializationDeclaration,
    __Cr___optional_destruct_base_48189<*const SpecializationDeclaration>,
>;

#[cfg(feature = "torque_base")]
pub type __optional_storage_base_const_StructType_ptr =
    __optional_storage_base<*const StructType, __Cr___optional_destruct_base_48189<*const StructType>>;

#[cfg(feature = "torque_base")]
pub type __optional_storage_base_const_Type_ptr = __optional_storage_base<
    *const crate::src::torque::types::Type,
    __Cr___optional_destruct_base_48189<*const crate::src::torque::types::Type>,
>;

pub type __optional_storage_base_const_void_ptr =
    __optional_storage_base<*const rt::c_void, __Cr___optional_destruct_base_48189<*const rt::c_void>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_StackStartMarker =
    __optional_storage_base<StackStartMarker, __Cr___optional_destruct_base_48189<StackStartMarker>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_StackStartScope =
    __optional_storage_base<StackStartScope, __Cr___optional_destruct_base_85709<StackStartScope>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_SweptPageState = __optional_storage_base<
    SweepingState_SweptPageState,
    __Cr___optional_destruct_base_85709<SweepingState_SweptPageState>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_BasePage_ptr =
    __optional_storage_base<*mut BasePage, __Cr___optional_destruct_base_48189<*mut BasePage>>;

impl<T: Copy> __optional_storage_base<*mut T, __Cr___optional_destruct_base_48189<*mut T>> {
    #[inline]
    pub unsafe fn __Cr_new_d18f7() -> Self {
        Self { base: __Cr___optional_destruct_base_48189::<*mut T>::__Cr_new_4b355(), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_4e3d7<U: Copy>(p1: in_place_t, p2: *mut U) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<*mut T>::__Cr_new_in_place_t_T_132_bbbcb::<U>(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr___construct_T_163_638b1<U: Copy>(this: *mut Self, __args: *mut U) {
        __Cr___construct_at_T_T_43_5e1af::<T, U>(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

#[cfg(feature = "v8")]
pub type __optional_storage_base_CheckedAllocationSampler =
    __optional_storage_base<CheckedAllocationSampler, __Cr___optional_destruct_base_85709<CheckedAllocationSampler>>;

pub type __optional_storage_base_CollectionType = __optional_storage_base<u8, __Cr___optional_destruct_base_48189<u8>>;

impl __optional_storage_base_CollectionType {
    #[inline]
    pub unsafe fn __Cr_new_2bc51() -> Self {
        Self { base: __Cr___optional_destruct_base_48189::<u8>::__Cr_new_353ed(), _of: std::marker::PhantomData }
    }
}

#[cfg(feature = "v8")]
pub type __Cr___optional_storage_base_MemoryRegion_70637 = __optional_storage_base<
    crate::src::heap::cppgc_internal::page_memory::MemoryRegion,
    __Cr___optional_destruct_base_48189<crate::src::heap::cppgc_internal::page_memory::MemoryRegion>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_GCCycle =
    __optional_storage_base<MetricRecorder_GCCycle, __Cr___optional_destruct_base_48189<MetricRecorder_GCCycle>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_MainThreadIncrementalMark = __optional_storage_base<
    MetricRecorder_MainThreadIncrementalMark,
    __Cr___optional_destruct_base_48189<MetricRecorder_MainThreadIncrementalMark>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_InternalScope_0_0 =
    __optional_storage_base<StatsCollector_InternalScope<0, 0>, __optional_destruct_base_InternalScope_0_0_0>;

pub type __optional_storage_base_f64 = __optional_storage_base<f64, __Cr___optional_destruct_base_48189<f64>>;

pub type __optional_storage_base_f32 = __optional_storage_base<f32, __Cr___optional_destruct_base_48189<f32>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_CopyableAny =
    __optional_storage_base<CopyableAny, __Cr___optional_destruct_base_85709<CopyableAny>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_DictionaryEntry_string =
    __optional_storage_base<DictionaryEntry<string>, __Cr___optional_destruct_base_85709<DictionaryEntry<string>>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_DictionaryEntry_vector_i32 = __optional_storage_base<
    DictionaryEntry<vector_i32>,
    __Cr___optional_destruct_base_85709<DictionaryEntry<vector_i32>>,
>;

#[cfg(feature = "unittests")]
impl<T: Copy>
    __optional_storage_base<
        DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_d4313(
        p1: in_place_t,
        p2: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    ) -> Self {
        Self { base: __Cr___optional_destruct_base_85709::<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>::__Cr_new_in_place_t_T_96_89823(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_860ab(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>::__Cr_dtor_3285f(
            this as *mut __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_T_163_0c157(
        this: *mut Self,
        __args: *const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    ) where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        __Cr___construct_at_T_T_43_3ab97::<T>(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr___construct_T_163_01863(
        this: *mut Self,
        __args: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    ) {
        __Cr___construct_at_T_T_43_099d1::<T>(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr___construct_from_T_170_4fad7(
        this: *mut Self,
        __opt: *const __Cr___optional_copy_base_8e90d<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        >,
    ) where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__Cr___construct_T_163_0c157(this, Self::__Cr___get_const_24041(__opt as *const Self));
        }
    }

    #[inline]
    pub unsafe fn __Cr___construct_from_T_170_48e25(
        this: *mut Self,
        __opt: *mut __Cr___optional_move_base_b371d<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        >,
    ) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__Cr___construct_T_163_01863(this, Self::__Cr___get_7d6cb(__opt as *mut Self));
        }
    }

    #[inline]
    pub unsafe fn __Cr___assign_from_T_176_2de59(
        this: *mut Self,
        __opt: *mut __Cr___optional_move_assign_base_a32dd<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr___optional_move_base_b371d<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            >,
        >,
    ) {
        if (*this).base.__engaged_ == Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            if (*this).base.__engaged_ {
                DictionaryEntry::<__Cr_vector_a38e9<T, allocator<T>>>::internal_op_assign_T_03acb(
                    &raw mut (*this).base.__val_,
                    Self::__Cr___get_7d6cb(__opt as *mut Self),
                );
            }
        } else if (*this).base.__engaged_ {
            __Cr___optional_destruct_base_85709::<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>::__Cr_reset_a0807(this as *mut __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>);
        } else {
            Self::__Cr___construct_T_163_01863(this, Self::__Cr___get_7d6cb(__opt as *mut Self));
        }
    }
}

#[cfg(feature = "unittests")]
pub type __optional_storage_base_DictionaryEntry_vector_u8 = __optional_storage_base<
    DictionaryEntry<vector_JsType>,
    __Cr___optional_destruct_base_85709<DictionaryEntry<vector_JsType>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_DictionaryEntry_vector_u16 = __optional_storage_base<
    DictionaryEntry<vector_u16>,
    __Cr___optional_destruct_base_85709<DictionaryEntry<vector_u16>>,
>;

pub type __optional_storage_base_ElementOfImplCorpusType =
    __optional_storage_base<usize, __Cr___optional_destruct_base_48189<usize>>;

impl __optional_storage_base_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn __Cr_new_2e8d1() -> Self {
        Self { base: __Cr___optional_destruct_base_48189::<usize>::__Cr_new_a9a87(), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_i32_ref_826bd(p1: in_place_t, p2: i32) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<usize>::new_in_place_t_i32_ref_132(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "unittests")]
pub type __optional_storage_base_Input =
    __optional_storage_base<FuzzTestFuzzerImpl_Input, __Cr___optional_destruct_base_85709<FuzzTestFuzzerImpl_Input>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_Edge =
    __optional_storage_base<RegexpDFA_Edge, __Cr___optional_destruct_base_48189<RegexpDFA_Edge>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_ThreadStackInfo =
    __optional_storage_base<ThreadStackInfo, __Cr___optional_destruct_base_48189<ThreadStackInfo>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_ASTNode =
    __optional_storage_base<ASTNode, __Cr___optional_destruct_base_85709<ASTNode>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_IRObject =
    __optional_storage_base<IRObject, __Cr___optional_destruct_base_85709<IRObject>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_ActiveSystemPages =
    __optional_storage_base<ActiveSystemPages, __Cr___optional_destruct_base_48189<ActiveSystemPages>>;

pub type __optional_storage_base_UnicodeString =
    __optional_storage_base<UnicodeString, __Cr___optional_destruct_base_85709<UnicodeString>>;

pub type __optional_storage_base_isize = __optional_storage_base<isize, __Cr___optional_destruct_base_48189<isize>>;

#[cfg(feature = "redline")]
pub type __optional_storage_base_KnownKey =
    __optional_storage_base<KnownKey, __Cr___optional_destruct_base_48189<KnownKey>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_af01 = __optional_storage_base<
    allocator<__Cr_pair_const_i32_GapMoveTargets_a75c9>,
    __Cr___optional_destruct_base_48189<allocator<__Cr_pair_const_i32_GapMoveTargets_a75c9>>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_4f44 = __optional_storage_base<
    allocator_pair_const_i32_GapMoveTargets,
    __Cr___optional_destruct_base_48189<allocator_pair_const_i32_GapMoveTargets>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_ae9b = __optional_storage_base<
    allocator<__Cr_pair_const_i32_GapMoveTargets_11e30>,
    __Cr___optional_destruct_base_48189<allocator<__Cr_pair_const_i32_GapMoveTargets_11e30>>,
>;

pub type __optional_storage_base_array_i32_4 =
    __optional_storage_base<__Cr_array_b7f31<i32, 4>, __optional_destruct_base_array_i32_4_1>;

pub type __optional_storage_base_array_u8_16 =
    __optional_storage_base<__Cr_array_b7f31<u8, 16>, __optional_destruct_base_array_u8_16_1>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_storage_base_function_fn_e6a00 = __optional_storage_base<
    __Cr_function_703b7<*mut vector_map_string_Value, *const __policy_storage>,
    __Cr___optional_destruct_base_function_fn_0_90999,
>;

pub type __Cr___optional_storage_base_function_fn_5697c = __optional_storage_base<
    __Cr_function_703b7<*mut vector_set_i32, *const __policy_storage>,
    __Cr___optional_destruct_base_function_fn_0_7bc59,
>;

pub type __Cr___optional_storage_base_function_fn_3a3a3 = __optional_storage_base<
    __Cr_function_703b7<*mut vector_string, *const __policy_storage>,
    __Cr___optional_destruct_base_function_fn_0_60c72,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_storage_base_function_fn_21f0c = __optional_storage_base<
    __Cr_function_703b7<*mut vector_vector_Value, *const __policy_storage>,
    __Cr___optional_destruct_base_function_fn_0_72a52,
>;

pub type __Cr___optional_storage_base_function_fn_f2428 = __optional_storage_base<
    __Cr_function_703b7<*mut vector_vector_i32, *const __policy_storage>,
    __Cr___optional_destruct_base_function_fn_0_10e4f,
>;

pub type __Cr___optional_storage_base_function_fn_ffc03 = __optional_storage_base<
    __Cr_function_703b7<*mut vector_vector_u8, *const __policy_storage>,
    __Cr___optional_destruct_base_function_fn_0_95980,
>;

pub type __Cr___optional_storage_base_function_fn_eb569 = __optional_storage_base<
    __Cr_function_703b7<*mut vector_vector_u16, *const __policy_storage>,
    __Cr___optional_destruct_base_function_fn_0_01867,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_storage_base_function_fn_d8adc = __optional_storage_base<
    __Cr_function_703b7<*mut vector_vector_DriverActionSpec, *const __policy_storage>,
    __Cr___optional_destruct_base_function_fn_0_cfcf6,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_storage_base_function_fn_7f817 = __optional_storage_base<
    __Cr_function_703b7<*mut vector_vector_EdgeSpec, *const __policy_storage>,
    __Cr___optional_destruct_base_function_fn_0_902a8,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_storage_base_function_fn_09bb6 = __optional_storage_base<
    __Cr_function_703b7<*mut vector_vector_SourceModuleSpec, *const __policy_storage>,
    __Cr___optional_destruct_base_function_fn_0_1b078,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_storage_base_function_fn_7e4cb = __optional_storage_base<
    __Cr_function_703b7<*mut vector_vector_StmtSpec, *const __policy_storage>,
    __Cr___optional_destruct_base_function_fn_0_512b5,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_storage_base_function_fn_7d85a = __optional_storage_base<
    __Cr_function_703b7<*mut vector_vector_FuzzBinopOp, *const __policy_storage>,
    __Cr___optional_destruct_base_function_fn_0_9752c,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_storage_base_function_fn_ac99f = __optional_storage_base<
    __Cr_function_703b7<*mut vector_vector_FieldType, *const __policy_storage>,
    __Cr___optional_destruct_base_function_fn_0_98120,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_storage_base_function_fn_1fc40 = __optional_storage_base<
    __Cr_function_703b7<*mut vector_vector_Module, *const __policy_storage>,
    __Cr___optional_destruct_base_function_fn_0_70bc2,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_storage_base_function_fn_f4eef = __optional_storage_base<
    __Cr_function_703b7<*mut vector_vector_RecursionGroup, *const __policy_storage>,
    __Cr___optional_destruct_base_function_fn_0_c7ede,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_storage_base_function_fn_15532 = __optional_storage_base<
    __Cr_function_703b7<*mut vector_vector_SubType, *const __policy_storage>,
    __Cr___optional_destruct_base_function_fn_0_3c390,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_storage_base_function_fn_4f020 = __optional_storage_base<
    __Cr_function_703b7<*mut vector_vector_ValType, *const __policy_storage>,
    __Cr___optional_destruct_base_function_fn_0_a677e,
>;

#[cfg(feature = "torque_base")]
pub type __Cr___optional_storage_base_function_fn_a83b7 = __optional_storage_base<
    __Cr_function_703b7<*mut LocationReference, *const __policy_storage>,
    __Cr___optional_destruct_base_function_fn_0_9da27,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_storage_base_function_fn_02044 =
    __optional_storage_base<__Cr_function_fn_667c0, __Cr___optional_destruct_base_85709<__Cr_function_fn_667c0>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_storage_base_function_fn_aa79f = __optional_storage_base<
    __Cr_function_703b7<*const __policy_storage, *mut Node>,
    __Cr___optional_destruct_base_function_fn_0_8a027,
>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_list_CopyableAny =
    __optional_storage_base<list_CopyableAny, __Cr___optional_destruct_base_85709<list_CopyableAny>>;

impl<T: Copy>
    __optional_storage_base<
        __Cr_list_f801f<T, allocator<T>>,
        __Cr___optional_destruct_base_85709<__Cr_list_f801f<T, allocator<T>>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_T_3b1fd(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_list_f801f<T, allocator<T>>,
    ) {
        __Cr___optional_destruct_base_85709::<__Cr_list_f801f<T, allocator<T>>>::__Cr_ctor_in_place_t_T_96_4fa55(
            this as *mut __Cr___optional_destruct_base_85709<__Cr_list_f801f<T, allocator<T>>>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_02b11(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<__Cr_list_f801f<T, allocator<T>>>::__Cr_dtor_41fe3(
            this as *mut __Cr___optional_destruct_base_85709<__Cr_list_f801f<T, allocator<T>>>,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_T_69def(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_list_f801f<T, allocator<T>>,
    ) where
        __allocation_guard<allocator<__list_node<T>>, __list_node<T>>: rt::Destroy,
    {
        __Cr___optional_destruct_base_85709::<__Cr_list_f801f<T, allocator<T>>>::__Cr_ctor_in_place_t_T_96_5b073(
            this as *mut __Cr___optional_destruct_base_85709<__Cr_list_f801f<T, allocator<T>>>,
            p1,
            p2,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_T_abc0b(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_list_f801f<T, allocator<T>>,
    ) where
        __allocation_guard<allocator<__list_node<T>>, __list_node<T>>: rt::Destroy,
    {
        __Cr___optional_destruct_base_85709::<__Cr_list_f801f<T, allocator<T>>>::__Cr_ctor_in_place_t_T_96_72e75(
            this as *mut __Cr___optional_destruct_base_85709<__Cr_list_f801f<T, allocator<T>>>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_T_163_d8813(this: *mut Self, __args: *mut __Cr_list_f801f<T, allocator<T>>) {
        __Cr___construct_at_T_T_43_c9425::<T>(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

pub type __optional_storage_base_list_ElementOfImplCorpusType = __optional_storage_base<
    list_ElementOfImplCorpusType,
    __Cr___optional_destruct_base_85709<list_ElementOfImplCorpusType>,
>;

pub type __optional_storage_base_list_i32 =
    __optional_storage_base<list_i32, __Cr___optional_destruct_base_85709<list_i32>>;

pub type __optional_storage_base_list_tuple_i8 =
    __optional_storage_base<list_tuple_i8, __Cr___optional_destruct_base_85709<list_tuple_i8>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_5eab =
    __optional_storage_base<list_db77, __Cr___optional_destruct_base_85709<list_db77>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_383c = __optional_storage_base<
    list_tuple_ElementOfImplCorpusType_u8,
    __Cr___optional_destruct_base_85709<list_tuple_ElementOfImplCorpusType_u8>,
>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_3141 =
    __optional_storage_base<list_6dd3, __Cr___optional_destruct_base_85709<list_6dd3>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_list_tuple_string_CopyableAny = __optional_storage_base<
    list_tuple_string_CopyableAny,
    __Cr___optional_destruct_base_85709<list_tuple_string_CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_9345 =
    __optional_storage_base<list_ff33, __Cr___optional_destruct_base_85709<list_ff33>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_feea =
    __optional_storage_base<list_98dd, __Cr___optional_destruct_base_85709<list_98dd>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_e7a6 =
    __optional_storage_base<list_c7b7, __Cr___optional_destruct_base_85709<list_c7b7>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_3c22 =
    __optional_storage_base<list_c801, __Cr___optional_destruct_base_85709<list_c801>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_cc02 = __optional_storage_base<
    list_tuple_u8_ElementOfImplCorpusType,
    __Cr___optional_destruct_base_85709<list_tuple_u8_ElementOfImplCorpusType>,
>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_ac42 =
    __optional_storage_base<list_24c3, __Cr___optional_destruct_base_85709<list_24c3>>;

pub type __optional_storage_base_locale = __optional_storage_base<locale, __Cr___optional_destruct_base_85709<locale>>;

pub type __optional_storage_base_ofstream =
    __optional_storage_base<ofstream, __Cr___optional_destruct_base_85709<ofstream>>;

pub type __optional_storage_base_optional_Value =
    __optional_storage_base<__Cr_optional_15d95<u32>, __Cr___optional_destruct_base_48189<__Cr_optional_15d95<u32>>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_optional_Unit = __optional_storage_base<
    __Cr_optional_15d95<temporal_rs_Unit>,
    __Cr___optional_destruct_base_48189<__Cr_optional_15d95<temporal_rs_Unit>>,
>;

pub type __optional_storage_base_optional_usize = __optional_storage_base<
    __Cr_optional_15d95<usize>,
    __Cr___optional_destruct_base_48189<__Cr_optional_15d95<usize>>,
>;

pub type __optional_storage_base_pair_i32_i32 =
    __optional_storage_base<pair<i32, i32>, __optional_destruct_base_pair_i32_i32_1>;

pub type __optional_storage_base_pair_u32_u32 =
    __optional_storage_base<pair<u32, u32>, __optional_destruct_base_pair_u32_u32_1>;

pub type __optional_storage_base_pair_usize_usize =
    __optional_storage_base<pair<usize, usize>, __optional_destruct_base_pair_usize_usize_1>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_da23 =
    __optional_storage_base<pair<MaybeObjectHandle, MaybeObjectHandle>, __optional_destruct_base_2ac1>;

#[cfg(feature = "v8")]
pub type __Cr___optional_storage_base_pair_Segment_FreelistHead_58c31 = __optional_storage_base<
    __Cr_pair_Segment_FreelistHead_6d28f,
    __Cr___optional_destruct_base_48189<__Cr_pair_Segment_FreelistHead_6d28f>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_pair_Segment_CompactionResult = __optional_storage_base<
    pair_Segment_CompactionResult,
    __Cr___optional_destruct_base_48189<pair_Segment_CompactionResult>,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_storage_base_pair_Segment_FreelistHead_d65c6 = __optional_storage_base<
    __Cr_pair_Segment_FreelistHead_a23c3,
    __Cr___optional_destruct_base_48189<__Cr_pair_Segment_FreelistHead_a23c3>,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_storage_base_pair_Segment_FreelistHead_99473 = __optional_storage_base<
    __Cr_pair_Segment_FreelistHead_82fbf,
    __Cr___optional_destruct_base_48189<__Cr_pair_Segment_FreelistHead_82fbf>,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_storage_base_pair_Segment_FreelistHead_adeec = __optional_storage_base<
    __Cr_pair_Segment_FreelistHead_c558a,
    __Cr___optional_destruct_base_48189<__Cr_pair_Segment_FreelistHead_c558a>,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_storage_base_pair_Segment_FreelistHead_e9f14 = __optional_storage_base<
    __Cr_pair_Segment_FreelistHead_150a1,
    __Cr___optional_destruct_base_48189<__Cr_pair_Segment_FreelistHead_150a1>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_567f = __optional_storage_base<
    pair<ThreadIsolation_JitPageReference, ThreadIsolation_JitPageReference>,
    __optional_destruct_base_64d8,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_pair_ContextRef_usize =
    __optional_storage_base<pair<ContextRef, usize>, __optional_destruct_base_pair_ContextRef_usize_1>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_pair_Node_ptr_u32 =
    __optional_storage_base<pair<*mut Node, u32>, __optional_destruct_base_pair_Node_ptr_u32_1>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_pair_Node_ptr_usize =
    __optional_storage_base<pair<*mut Node, usize>, __optional_destruct_base_pair_Node_ptr_usize_1>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_pair_UseInterval_UseInterval =
    __optional_storage_base<pair<UseInterval, UseInterval>, __optional_destruct_base_pair_UseInterval_UseInterval_1>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_pair_ModuleTypeIndex_u32 =
    __optional_storage_base<pair<ModuleTypeIndex, u32>, __optional_destruct_base_pair_ModuleTypeIndex_u32_1>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_shared_ptr_WasmWrapperHandle = __optional_storage_base<
    shared_ptr<WasmWrapperHandle, *mut WasmWrapperHandle>,
    __optional_destruct_base_shared_ptr_WasmWrapperHandle_0,
>;

pub type __optional_storage_base_string = __optional_storage_base<string, __Cr___optional_destruct_base_85709<string>>;

impl rt::Destroy for __optional_storage_base_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base_string) {
        __optional_storage_base_string::__Cr_dtor_4f52f(this)
    }
}

impl __optional_storage_base_string {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_string_ref_c4c3d(this: *mut Self, p1: in_place_t, p2: *const string) {
        __Cr___optional_destruct_base_85709::<string>::ctor_in_place_t_string_ref_96(
            this as *mut __Cr___optional_destruct_base_85709<string>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn ctor_in_place_t_i8_array_ref<const N: usize>(this: *mut Self, p1: in_place_t, p2: *const [i8; N]) {
        __Cr___optional_destruct_base_85709::<string>::ctor_in_place_t_i8_array_ref_96::<N>(
            this as *mut __Cr___optional_destruct_base_85709<string>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_string_ref_7b603(this: *mut Self, p1: in_place_t, p2: *mut string) {
        __Cr___optional_destruct_base_85709::<string>::ctor_string(
            this as *mut __Cr___optional_destruct_base_85709<string>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_4f52f(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<string>::__Cr_dtor_1c132(
            this as *mut __Cr___optional_destruct_base_85709<string>,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_string_string_ref_163_52ee5(this: *mut Self, __args: *mut string) {
        __construct_at_string_string_string_ptr(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __assign_from_c67d(
        this: *mut Self,
        __opt: *mut __Cr___optional_move_assign_base_a32dd<string, __optional_move_base_string_0>,
    ) {
        if (*this).base.__engaged_ == Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            if (*this).base.__engaged_ {
                string::__Cr_op_assign_string_ref_7549b(
                    &raw mut (*this).base.__val_,
                    Self::__Cr___get_7d6cb(__opt as *mut Self),
                );
            }
        } else if (*this).base.__engaged_ {
            __Cr___optional_destruct_base_85709::<string>::__Cr_reset_7b03d(
                this as *mut __Cr___optional_destruct_base_85709<string>,
            );
        } else {
            Self::__Cr___construct_string_string_ref_163_52ee5(this, Self::__Cr___get_7d6cb(__opt as *mut Self));
        }
    }
}

pub type __optional_storage_base_string_view =
    __optional_storage_base<basic_string_view<i8, char_traits_i8>, __optional_destruct_base_string_view_1>;

impl __optional_storage_base_string_view {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_i8_array_ref_a97c7<const N: usize>(p1: in_place_t, p2: *const [i8; N]) -> Self {
        Self {
            base: __optional_destruct_base_string_view_1::new_in_place_t_i8_array_ref_132::<N>(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type __optional_storage_base_tuple =
    __optional_storage_base<__Cr_tuple_ae173, __Cr___optional_destruct_base_48189<__Cr_tuple_ae173>>;

pub type __optional_storage_base_tuple_bool =
    __optional_storage_base<__Cr_tuple_39ed7<bool>, __Cr___optional_destruct_base_48189<__Cr_tuple_39ed7<bool>>>;

pub type __optional_storage_base_tuple_i8 =
    __optional_storage_base<__Cr_tuple_39ed7<i8>, __Cr___optional_destruct_base_48189<__Cr_tuple_39ed7<i8>>>;

pub type __optional_storage_base_tuple_f64 =
    __optional_storage_base<__Cr_tuple_39ed7<f64>, __Cr___optional_destruct_base_48189<__Cr_tuple_39ed7<f64>>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_48e0 =
    __optional_storage_base<tuple_CopyableAny_7dda, __Cr___optional_destruct_base_85709<tuple_CopyableAny_7dda>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_de59 =
    __optional_storage_base<tuple_CopyableAny_aefe, __Cr___optional_destruct_base_85709<tuple_CopyableAny_aefe>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_tuple_CopyableAny_CopyableAny = __optional_storage_base<
    __Cr_tuple_273e7<CopyableAny, CopyableAny, __tuple_impl_d752>,
    __optional_destruct_base_tuple_CopyableAny_CopyableAny_0,
>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_tuple_CopyableAny = __optional_storage_base<
    __Cr_tuple_39ed7<CopyableAny>,
    __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<CopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_9c54 =
    __optional_storage_base<tuple_b38f, __Cr___optional_destruct_base_85709<tuple_b38f>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_e273 =
    __optional_storage_base<tuple_1705, __Cr___optional_destruct_base_85709<tuple_1705>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_8259 =
    __optional_storage_base<tuple_c20e, __Cr___optional_destruct_base_85709<tuple_c20e>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_671f =
    __optional_storage_base<tuple_5abf, __Cr___optional_destruct_base_85709<tuple_5abf>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_fd9a =
    __optional_storage_base<tuple_8723, __Cr___optional_destruct_base_85709<tuple_8723>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_75ae =
    __optional_storage_base<tuple_59c5, __Cr___optional_destruct_base_48189<tuple_59c5>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_65c1 =
    __optional_storage_base<tuple_cefd, __Cr___optional_destruct_base_48189<tuple_cefd>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_2af3 =
    __optional_storage_base<tuple_225c, __Cr___optional_destruct_base_48189<tuple_225c>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_5af7 =
    __optional_storage_base<tuple_292b, __Cr___optional_destruct_base_85709<tuple_292b>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_tuple_ElementOfImplCorpusType_u8 = __optional_storage_base<
    tuple_ElementOfImplCorpusType_u8,
    __Cr___optional_destruct_base_48189<tuple_ElementOfImplCorpusType_u8>,
>;

pub type __optional_storage_base_tuple_ElementOfImplCorpusType =
    __optional_storage_base<__Cr_tuple_39ed7<usize>, __Cr___optional_destruct_base_48189<__Cr_tuple_39ed7<usize>>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_3e12 = __optional_storage_base<
    tuple_ASTNode_CopyableAny_CopyableAny,
    __Cr___optional_destruct_base_85709<tuple_ASTNode_CopyableAny_CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_tuple_i32_i32_tuple_i32 =
    __optional_storage_base<tuple_i32_i32_tuple_i32, __Cr___optional_destruct_base_48189<tuple_i32_i32_tuple_i32>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_tuple_i32_i32_vector_u8_bool = __optional_storage_base<
    tuple_i32_i32_vector_u8_bool,
    __Cr___optional_destruct_base_85709<tuple_i32_i32_vector_u8_bool>,
>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_tuple_i32_i32_vector_u8 =
    __optional_storage_base<tuple_i32_i32_vector_u8, __Cr___optional_destruct_base_85709<tuple_i32_i32_vector_u8>>;

pub type __optional_storage_base_tuple_i32 =
    __optional_storage_base<__Cr_tuple_39ed7<i32>, __Cr___optional_destruct_base_48189<__Cr_tuple_39ed7<i32>>>;

pub type __optional_storage_base_tuple_array_i32_4 =
    __optional_storage_base<tuple_array_i32_4, __Cr___optional_destruct_base_48189<tuple_array_i32_4>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_tuple_list_CopyableAny = __optional_storage_base<
    __Cr_tuple_39ed7<list_CopyableAny>,
    __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<list_CopyableAny>>,
>;

impl<T: Copy>
    __optional_storage_base<
        __Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>,
        __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_T_433a1(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>,
    ) {
        __Cr___optional_destruct_base_85709::<__Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>>::__Cr_ctor_in_place_t_T_96_8dcf3(this as *mut __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>>, p1, p2);
    }
}

#[cfg(feature = "unittests")]
pub type __optional_storage_base_tuple_list_i32_list_i32 =
    __optional_storage_base<tuple_list_i32_list_i32, __Cr___optional_destruct_base_85709<tuple_list_i32_list_i32>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_977b =
    __optional_storage_base<tuple_fff1, __Cr___optional_destruct_base_85709<tuple_fff1>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_99a1 = __optional_storage_base<
    __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<list_tuple_string_CopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_a19d =
    __optional_storage_base<tuple_4b37, __Cr___optional_destruct_base_85709<tuple_4b37>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_f747 =
    __optional_storage_base<tuple_7018, __Cr___optional_destruct_base_85709<tuple_7018>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_d215 = __optional_storage_base<
    __Cr_tuple_39ed7<list_c801>,
    __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<list_c801>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_cf88 =
    __optional_storage_base<tuple_5bd2, __Cr___optional_destruct_base_85709<tuple_5bd2>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_0aaf = __optional_storage_base<
    __Cr_tuple_39ed7<list_24c3>,
    __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<list_24c3>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_tuple_string_CopyableAny =
    __optional_storage_base<tuple_string_CopyableAny, __Cr___optional_destruct_base_85709<tuple_string_CopyableAny>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_tuple_string_string =
    __optional_storage_base<tuple_string_string, __Cr___optional_destruct_base_85709<tuple_string_string>>;

pub type __optional_storage_base_tuple_string =
    __optional_storage_base<__Cr_tuple_39ed7<string>, __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<string>>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_2626 =
    __optional_storage_base<tuple_8356, __Cr___optional_destruct_base_85709<tuple_8356>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_tuple_tuple_CopyableAny = __optional_storage_base<
    __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
    __optional_destruct_base_tuple_tuple_CopyableAny_0,
>;

pub type __optional_storage_base_a869 =
    __optional_storage_base<__Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>, __optional_destruct_base_632e>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_1884 = __optional_storage_base<
    __Cr_tuple_39ed7<tuple_fff1>,
    __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<tuple_fff1>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_91fb = __optional_storage_base<
    __Cr_tuple_39ed7<tuple_f893>,
    __Cr___optional_destruct_base_48189<__Cr_tuple_39ed7<tuple_f893>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_3bfe = __optional_storage_base<
    __Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>,
    __Cr___optional_destruct_base_48189<__Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_a604 =
    __optional_storage_base<tuple_7caf, __Cr___optional_destruct_base_48189<tuple_7caf>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_e2d3 = __optional_storage_base<
    __Cr_tuple_39ed7<variant_09ab>,
    __Cr___optional_destruct_base_48189<__Cr_tuple_39ed7<variant_09ab>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_5ded =
    __optional_storage_base<tuple_d73d, __Cr___optional_destruct_base_85709<tuple_d73d>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_91fa =
    __optional_storage_base<tuple_f893, __Cr___optional_destruct_base_48189<tuple_f893>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_tuple_variant_Flag_Flag = __optional_storage_base<
    __Cr_tuple_39ed7<variant_ExitCodeT_SignalT>,
    __Cr___optional_destruct_base_48189<__Cr_tuple_39ed7<variant_ExitCodeT_SignalT>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_tuple_vector_i32_i32 =
    __optional_storage_base<tuple_vector_i32_i32, __Cr___optional_destruct_base_85709<tuple_vector_i32_i32>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_tuple_u8_ElementOfImplCorpusType = __optional_storage_base<
    __Cr_tuple_273e7<u8, ElementOfImplCorpusType, __tuple_impl_2842>,
    __optional_destruct_base_8f04,
>;

pub type __optional_storage_base_tuple_u32 =
    __optional_storage_base<__Cr_tuple_39ed7<u32>, __Cr___optional_destruct_base_48189<__Cr_tuple_39ed7<u32>>>;

#[cfg(feature = "torque_base")]
pub type __optional_storage_base_tuple_usize_string =
    __optional_storage_base<tuple_usize_string, __Cr___optional_destruct_base_85709<tuple_usize_string>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_tuple_V_Map =
    __optional_storage_base<__Cr_tuple_39ed7<V<Map>>, __optional_destruct_base_tuple_V_Map_1>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_tuple_V_Object_V_Word32_V_Word32 = __optional_storage_base<
    tuple_V_Object_V_Word32_V_Word32,
    __Cr___optional_destruct_base_48189<tuple_V_Object_V_Word32_V_Word32>,
>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_tuple_V_Word32 =
    __optional_storage_base<tuple_V_Word32, __Cr___optional_destruct_base_48189<tuple_V_Word32>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_tuple_V_Word64 =
    __optional_storage_base<tuple_V_Word64, __Cr___optional_destruct_base_48189<tuple_V_Word64>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_unique_ptr_Duration =
    __optional_storage_base<unique_ptr_Duration, __Cr___optional_destruct_base_85709<unique_ptr_Duration>>;

impl<T: Copy>
    __optional_storage_base<
        __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
        __Cr___optional_destruct_base_85709<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_5764d(
        p1: in_place_t,
        p2: *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
    ) -> Self {
        Self { base: __Cr___optional_destruct_base_85709::<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>::__Cr_new_in_place_t_T_96_2e8b5(p1, p2), _of: std::marker::PhantomData }
    }
}

#[cfg(feature = "v8")]
pub type __optional_storage_base_unique_ptr_Instant =
    __optional_storage_base<unique_ptr_Instant, __Cr___optional_destruct_base_85709<unique_ptr_Instant>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_unique_ptr_ParsedDate =
    __optional_storage_base<unique_ptr_ParsedDate, __Cr___optional_destruct_base_85709<unique_ptr_ParsedDate>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_unique_ptr_ParsedDateTime =
    __optional_storage_base<unique_ptr_ParsedDateTime, __Cr___optional_destruct_base_85709<unique_ptr_ParsedDateTime>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_unique_ptr_ParsedZonedDateTime = __optional_storage_base<
    unique_ptr_ParsedZonedDateTime,
    __Cr___optional_destruct_base_85709<unique_ptr_ParsedZonedDateTime>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_unique_ptr_PlainDate =
    __optional_storage_base<unique_ptr_PlainDate, __Cr___optional_destruct_base_85709<unique_ptr_PlainDate>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_unique_ptr_PlainDateTime =
    __optional_storage_base<unique_ptr_PlainDateTime, __Cr___optional_destruct_base_85709<unique_ptr_PlainDateTime>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_unique_ptr_PlainMonthDay =
    __optional_storage_base<unique_ptr_PlainMonthDay, __Cr___optional_destruct_base_85709<unique_ptr_PlainMonthDay>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_unique_ptr_PlainTime =
    __optional_storage_base<unique_ptr_PlainTime, __Cr___optional_destruct_base_85709<unique_ptr_PlainTime>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_unique_ptr_PlainYearMonth =
    __optional_storage_base<unique_ptr_PlainYearMonth, __Cr___optional_destruct_base_85709<unique_ptr_PlainYearMonth>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_unique_ptr_Provider =
    __optional_storage_base<unique_ptr_Provider, __Cr___optional_destruct_base_85709<unique_ptr_Provider>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_unique_ptr_ZonedDateTime =
    __optional_storage_base<unique_ptr_ZonedDateTime, __Cr___optional_destruct_base_85709<unique_ptr_ZonedDateTime>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_f9ff = __optional_storage_base<
    variant_i8_ElementOfImplCorpusType,
    __Cr___optional_destruct_base_48189<variant_i8_ElementOfImplCorpusType>,
>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_8018 =
    __optional_storage_base<variant_CopyableAny_dc04, __Cr___optional_destruct_base_85709<variant_CopyableAny_dc04>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_0265 =
    __optional_storage_base<variant_CopyableAny_f486, __Cr___optional_destruct_base_85709<variant_CopyableAny_f486>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_624d =
    __optional_storage_base<variant_ede0, __Cr___optional_destruct_base_48189<variant_ede0>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_6ae8 = __optional_storage_base<
    __Cr_variant_38731<ElementOfImplCorpusType, i32, __union_0_0_ElementOfImplCorpusType_i32>,
    __optional_destruct_base_0ec7,
>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_2588 =
    __optional_storage_base<variant_d3fa, __Cr___optional_destruct_base_85709<variant_d3fa>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_58c0 =
    __optional_storage_base<variant_e1d0, __Cr___optional_destruct_base_85709<variant_e1d0>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_63d2 = __optional_storage_base<
    variant_ElementOfImplCorpusType_u32,
    __Cr___optional_destruct_base_48189<variant_ElementOfImplCorpusType_u32>,
>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_bae4 =
    __optional_storage_base<variant_09ab, __Cr___optional_destruct_base_48189<variant_09ab>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_d835 =
    __optional_storage_base<variant_00fe, __Cr___optional_destruct_base_85709<variant_00fe>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_5d93 =
    __optional_storage_base<variant_1f78, __Cr___optional_destruct_base_48189<variant_1f78>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_variant_Flag_Flag =
    __optional_storage_base<variant_ExitCodeT_SignalT, __Cr___optional_destruct_base_48189<variant_ExitCodeT_SignalT>>;

#[cfg(feature = "torque_base")]
pub type __optional_storage_base_vector_const_Type_ptr =
    __optional_storage_base<vector_const_Type_ptr, __Cr___optional_destruct_base_85709<vector_const_Type_ptr>>;

impl<T: Copy>
    __optional_storage_base<
        __Cr_vector_a38e9<T, allocator<T>>,
        __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_dtor_0a0a9(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<__Cr_vector_a38e9<T, allocator<T>>>::__Cr_dtor_ceaeb(
            this as *mut __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
        );
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_8bdd7(p1: in_place_t, p2: *mut __Cr_vector_a38e9<T, allocator<T>>) -> Self {
        Self { base: __Cr___optional_destruct_base_85709::<__Cr_vector_a38e9<T, allocator<T>>>::__Cr_new_in_place_t_T_96_61585(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_73841(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<__Cr_vector_a38e9<T, allocator<T>>>::__Cr_dtor_af8cd(
            this as *mut __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_T_8dc03(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_vector_a38e9<T, allocator<T>>,
    ) where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        __Cr___optional_destruct_base_85709::<__Cr_vector_a38e9<T, allocator<T>>>::__Cr_ctor_in_place_t_T_96_f95b1(
            this as *mut __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
            p1,
            p2,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_T_35a03(
        this: *mut Self,
        p1: in_place_t,
        p2: *const __Cr_vector_a38e9<T, allocator<T>>,
    ) where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        __Cr___optional_destruct_base_85709::<__Cr_vector_a38e9<T, allocator<T>>>::__Cr_ctor_in_place_t_T_96_ba3c9(
            this as *mut __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_T_163_93e79(this: *mut Self, __args: *mut __Cr_vector_a38e9<T, allocator<T>>) {
        __Cr___construct_at_T_T_43_0f5c5::<T>(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr___construct_T_163_71b0b(this: *mut Self, __args: *mut __Cr_vector_a38e9<T, allocator<T>>) {
        __Cr___construct_at_T_T_43_91163::<T>(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr___construct_from_T_170_92569(
        this: *mut Self,
        __opt: *mut __Cr___optional_move_base_b371d<
            __Cr_vector_a38e9<T, allocator<T>>,
            __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
        >,
    ) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__Cr___construct_T_163_93e79(this, Self::__Cr___get_7d6cb(__opt as *mut Self));
        }
    }

    #[inline]
    pub unsafe fn __Cr___construct_from_T_170_f3201(
        this: *mut Self,
        __opt: *mut __Cr___optional_move_base_b371d<
            __Cr_vector_a38e9<T, allocator<T>>,
            __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
        >,
    ) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__Cr___construct_T_163_71b0b(this, Self::__Cr___get_7d6cb(__opt as *mut Self));
        }
    }
}

pub type __optional_storage_base_vector_f64 =
    __optional_storage_base<vector_f64, __Cr___optional_destruct_base_85709<vector_f64>>;

pub type __optional_storage_base_vector_f32 =
    __optional_storage_base<vector_f32, __Cr___optional_destruct_base_85709<vector_f32>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_vector_Edge =
    __optional_storage_base<__Cr_vector_Edge_d92ad, __Cr___optional_destruct_base_85709<__Cr_vector_Edge_d92ad>>;

pub type __optional_storage_base_vector_i32 =
    __optional_storage_base<vector_i32, __Cr___optional_destruct_base_85709<vector_i32>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_vector_pair_fn_void_ptr = __optional_storage_base<
    __Cr_vector_pair_fn_void_ptr_13e9a,
    __Cr___optional_destruct_base_85709<__Cr_vector_pair_fn_void_ptr_13e9a>,
>;

pub type __optional_storage_base_vector_string =
    __optional_storage_base<vector_string, __Cr___optional_destruct_base_85709<vector_string>>;

pub type __optional_storage_base_vector_u8 =
    __optional_storage_base<vector_JsType, __Cr___optional_destruct_base_85709<vector_JsType>>;

pub type __optional_storage_base_vector_u32 =
    __optional_storage_base<vector_BigO, __Cr___optional_destruct_base_85709<vector_BigO>>;

pub type __optional_storage_base_vector_usize = __optional_storage_base<
    vector_ElementOfImplCorpusType,
    __Cr___optional_destruct_base_85709<vector_ElementOfImplCorpusType>,
>;

pub type __optional_storage_base_vector_u16 =
    __optional_storage_base<vector_u16, __Cr___optional_destruct_base_85709<vector_u16>>;

#[cfg(feature = "torque_base")]
pub type __optional_storage_base_vector_TypeConstraint =
    __optional_storage_base<vector_TypeConstraint, __Cr___optional_destruct_base_85709<vector_TypeConstraint>>;

#[cfg(feature = "torque_base")]
pub type __optional_storage_base_vector_TypeExpression_ptr =
    __optional_storage_base<vector_TypeExpression_ptr, __Cr___optional_destruct_base_85709<vector_TypeExpression_ptr>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_weak_ptr_NativeModule =
    __optional_storage_base<weak_ptr<NativeModule>, __Cr___optional_destruct_base_85709<weak_ptr<NativeModule>>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_AnyCalendarKind = __optional_storage_base<
    temporal_rs_AnyCalendarKind,
    __Cr___optional_destruct_base_48189<temporal_rs_AnyCalendarKind>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_ArithmeticOverflow = __optional_storage_base<
    temporal_rs_ArithmeticOverflow,
    __Cr___optional_destruct_base_48189<temporal_rs_ArithmeticOverflow>,
>;

#[cfg(feature = "v8")]
impl __optional_storage_base_ArithmeticOverflow {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Value_ref_4f971(p1: in_place_t, p2: ArithmeticOverflow_Value) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<temporal_rs_ArithmeticOverflow>::new_in_place_t_Value_ref_132(
                p1, p2,
            ),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
pub type __optional_storage_base_Disambiguation = __optional_storage_base<
    temporal_rs_Disambiguation,
    __Cr___optional_destruct_base_48189<temporal_rs_Disambiguation>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_DisplayCalendar = __optional_storage_base<
    temporal_rs_DisplayCalendar,
    __Cr___optional_destruct_base_48189<temporal_rs_DisplayCalendar>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_DisplayOffset =
    __optional_storage_base<temporal_rs_DisplayOffset, __Cr___optional_destruct_base_48189<temporal_rs_DisplayOffset>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_DisplayTimeZone = __optional_storage_base<
    temporal_rs_DisplayTimeZone,
    __Cr___optional_destruct_base_48189<temporal_rs_DisplayTimeZone>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_OffsetDisambiguation = __optional_storage_base<
    temporal_rs_OffsetDisambiguation,
    __Cr___optional_destruct_base_48189<temporal_rs_OffsetDisambiguation>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_OwnedRelativeTo = __optional_storage_base<
    temporal_rs_OwnedRelativeTo,
    __Cr___optional_destruct_base_85709<temporal_rs_OwnedRelativeTo>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_PartialDate =
    __optional_storage_base<temporal_rs_PartialDate, __Cr___optional_destruct_base_48189<temporal_rs_PartialDate>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_RoundingMode =
    __optional_storage_base<temporal_rs_RoundingMode, __Cr___optional_destruct_base_48189<temporal_rs_RoundingMode>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_TemporalError =
    __optional_storage_base<temporal_rs_TemporalError, __Cr___optional_destruct_base_48189<temporal_rs_TemporalError>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_TimeZone =
    __optional_storage_base<temporal_rs_TimeZone, __Cr___optional_destruct_base_48189<temporal_rs_TimeZone>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_TransitionDirection = __optional_storage_base<
    temporal_rs_TransitionDirection,
    __Cr___optional_destruct_base_48189<temporal_rs_TransitionDirection>,
>;

pub type __optional_storage_base_Value = __optional_storage_base<u32, __Cr___optional_destruct_base_48189<u32>>;

impl __optional_storage_base_Value {
    #[inline]
    pub unsafe fn __Cr_new_cf1e1() -> Self {
        Self { base: __Cr___optional_destruct_base_48189::<u32>::__Cr_new_aec91(), _of: std::marker::PhantomData }
    }
}

#[cfg(feature = "v8")]
pub type __optional_storage_base_Unit =
    __optional_storage_base<temporal_rs_Unit, __Cr___optional_destruct_base_48189<temporal_rs_Unit>>;

pub type __optional_storage_base_u16 = __optional_storage_base<u16, __Cr___optional_destruct_base_48189<u16>>;

impl __optional_storage_base_u16 {
    #[inline]
    pub unsafe fn __Cr_new_e845f() -> Self {
        Self { base: __Cr___optional_destruct_base_48189::<u16>::__Cr_new_13fc3(), _of: std::marker::PhantomData }
    }
}

#[cfg(feature = "v8")]
pub type __optional_storage_base_ErrorInfo = __optional_storage_base<
    ObjectVisitorDeepFreezer_ErrorInfo,
    __Cr___optional_destruct_base_48189<ObjectVisitorDeepFreezer_ErrorInfo>,
>;

#[cfg(feature = "cctest")]
pub type __optional_storage_base_BackupIncumbentScope = __optional_storage_base<
    Context_BackupIncumbentScope,
    __Cr___optional_destruct_base_85709<Context_BackupIncumbentScope>,
>;

#[cfg(feature = "shell")]
pub type __optional_storage_base_Scope =
    __optional_storage_base<Context_Scope, __Cr___optional_destruct_base_85709<Context_Scope>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_IsolateWrapper =
    __optional_storage_base<IsolateWrapper, __Cr___optional_destruct_base_85709<IsolateWrapper>>;

#[cfg(feature = "testing")]
pub type __optional_storage_base_Locker = __optional_storage_base<Locker, __Cr___optional_destruct_base_85709<Locker>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_MicrotasksScope =
    __optional_storage_base<MicrotasksScope, __Cr___optional_destruct_base_85709<MicrotasksScope>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_ScriptOrigin =
    __optional_storage_base<ScriptOrigin, __Cr___optional_destruct_base_48189<ScriptOrigin>>;

pub type __optional_storage_base_SharedMemoryHandle =
    __optional_storage_base<SharedMemoryHandle, __Cr___optional_destruct_base_48189<SharedMemoryHandle>>;

#[cfg(feature = "shell")]
pub type __optional_storage_base_SharedValueConveyor =
    __optional_storage_base<SharedValueConveyor, __Cr___optional_destruct_base_85709<SharedValueConveyor>>;

#[cfg(feature = "shell")]
pub type __optional_storage_base_Utf8Value =
    __optional_storage_base<String__Utf8Value, __Cr___optional_destruct_base_85709<String__Utf8Value>>;

#[cfg(feature = "cctest")]
pub type __optional_storage_base_TryCatch =
    __optional_storage_base<TryCatch, __Cr___optional_destruct_base_85709<TryCatch>>;

pub type __optional_storage_base_AddressRegion =
    __optional_storage_base<AddressRegion, __Cr___optional_destruct_base_48189<AddressRegion>>;

pub type __optional_storage_base_AddressSpaceReservation =
    __optional_storage_base<AddressSpaceReservation, __Cr___optional_destruct_base_48189<AddressSpaceReservation>>;

pub type __optional_storage_base_Flags_Flag_u32 =
    __optional_storage_base<Flags<u32, u32>, __optional_destruct_base_Flags_Flag_u32_1>;

pub type __optional_storage_base_Flags = __optional_storage_base<Flags<i32, i32>, __optional_destruct_base_Flags_1>;

#[cfg(feature = "v8")]
pub type __Cr___optional_storage_base_FunctionRef_fn_6a5e4 =
    __optional_storage_base<base_FunctionRef_fn_4e4b8, __Cr___optional_destruct_base_48189<base_FunctionRef_fn_4e4b8>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_storage_base_FunctionRef_fn_38946 =
    __optional_storage_base<base_FunctionRef_fn_84929, __Cr___optional_destruct_base_48189<base_FunctionRef_fn_84929>>;

pub type __optional_storage_base_MutexGuard =
    __optional_storage_base<LockGuard<Mutex>, __Cr___optional_destruct_base_85709<LockGuard<Mutex>>>;

pub type __optional_storage_base_RecursiveMutexGuard =
    __optional_storage_base<LockGuard<RecursiveMutex>, __Cr___optional_destruct_base_85709<LockGuard<RecursiveMutex>>>;

pub type __Cr___optional_storage_base_MemoryRegion_42da5 =
    __optional_storage_base<MemoryRegion, __Cr___optional_destruct_base_48189<MemoryRegion>>;

impl __Cr___optional_storage_base_MemoryRegion_42da5 {
    #[inline]
    pub unsafe fn ctor_in_place_t_MemoryRegion_ref(this: *mut Self, p1: in_place_t, p2: *mut MemoryRegion) {
        __Cr___optional_destruct_base_48189::<MemoryRegion>::ctor_MemoryRegion(
            this as *mut __Cr___optional_destruct_base_48189<MemoryRegion>,
            p1,
            p2,
        );
    }
}

pub type __optional_storage_base_MemoryRange =
    __optional_storage_base<OS_MemoryRange, __Cr___optional_destruct_base_48189<OS_MemoryRange>>;

pub type __optional_storage_base_RandomNumberGenerator =
    __optional_storage_base<RandomNumberGenerator, __Cr___optional_destruct_base_48189<RandomNumberGenerator>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_SmallVector_ValueNode_ptr_8 = __optional_storage_base<
    SmallVector_ValueNode_ptr_8,
    __Cr___optional_destruct_base_85709<SmallVector_ValueNode_ptr_8>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_JSDispatchHandle =
    __optional_storage_base<StrongAlias<JSDispatchHandleAliasTag, u32>, __optional_destruct_base_JSDispatchHandle_1>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_ResizableFlag =
    __optional_storage_base<StrongAlias<ResizableFlagTag, bool>, __optional_destruct_base_ResizableFlag_1>;

pub type __optional_storage_base_TimeDelta =
    __optional_storage_base<TimeDelta, __Cr___optional_destruct_base_48189<TimeDelta>>;

pub type __optional_storage_base_TimeTicks =
    __optional_storage_base<TimeTicks, __Cr___optional_destruct_base_48189<TimeTicks>>;

#[cfg(feature = "shell")]
pub type __optional_storage_base_UniqueArray_i8 =
    __optional_storage_base<UniqueArray<i8, *mut i8>, __optional_destruct_base_UniqueArray_i8_0>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_Vector_usize =
    __optional_storage_base<base_Vector_02473<usize>, __Cr___optional_destruct_base_48189<base_Vector_02473<usize>>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_SideEffectCheckScope =
    __optional_storage_base<SideEffectCheckScope, __Cr___optional_destruct_base_85709<SideEffectCheckScope>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_UnmappedBody = __optional_storage_base<
    ReadOnlyHeapImageSerializer_UnmappedBody,
    __Cr___optional_destruct_base_48189<ReadOnlyHeapImageSerializer_UnmappedBody>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_258e = __optional_storage_base<
    SweepingOnMutatorThreadForGlobalHandlesScope,
    __Cr___optional_destruct_base_85709<SweepingOnMutatorThreadForGlobalHandlesScope>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_ae9d = __optional_storage_base<
    WeakProcessingForGlobalHandlesScope,
    __Cr___optional_destruct_base_85709<WeakProcessingForGlobalHandlesScope>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_AllocationCounter =
    __optional_storage_base<AllocationCounter, __Cr___optional_destruct_base_85709<AllocationCounter>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_AllowReindexScope =
    __optional_storage_base<AllowReindexScope, __Cr___optional_destruct_base_85709<AllowReindexScope>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_BitVector =
    __optional_storage_base<BitVector, __Cr___optional_destruct_base_48189<BitVector>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_BytecodeOffset =
    __optional_storage_base<BytecodeOffset, __Cr___optional_destruct_base_48189<BytecodeOffset>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_CFunctionWithSignature =
    __optional_storage_base<CFunctionWithSignature, __Cr___optional_destruct_base_48189<CFunctionWithSignature>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_HeritageParsingScope = __optional_storage_base<
    ClassScope_HeritageParsingScope,
    __Cr___optional_destruct_base_85709<ClassScope_HeritageParsingScope>,
>;

#[cfg(feature = "mksnapshot")]
pub type __optional_storage_base_CodeCommentsIterator =
    __optional_storage_base<CodeCommentsIterator, __Cr___optional_destruct_base_48189<CodeCommentsIterator>>;

#[cfg(feature = "builtins")]
pub type __optional_storage_base_CodeStubArguments =
    __optional_storage_base<CodeStubArguments, __Cr___optional_destruct_base_48189<CodeStubArguments>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_CompactionSpace =
    __optional_storage_base<CompactionSpace, __Cr___optional_destruct_base_85709<CompactionSpace>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_Ptr = __optional_storage_base<
    CppGCManaged_Ptr<NativeModule>,
    __Cr___optional_destruct_base_85709<CppGCManaged_Ptr<NativeModule>>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_CpuFeatureScope =
    __optional_storage_base<CpuFeatureScope, __Cr___optional_destruct_base_85709<CpuFeatureScope>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_DebugScriptScope =
    __optional_storage_base<DebugScriptScope, __Cr___optional_destruct_base_48189<DebugScriptScope>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_DirectHandle_InternalizedString = __optional_storage_base<
    DirectHandle<InternalizedString>,
    __Cr___optional_destruct_base_48189<DirectHandle<InternalizedString>>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_DirectHandle_Map =
    __optional_storage_base<DirectHandle<Map>, __Cr___optional_destruct_base_48189<DirectHandle<Map>>>;

#[cfg(feature = "testing")]
pub type __optional_storage_base_DirectHandleVector_JSFunction = __optional_storage_base<
    DirectHandleVector<JSFunction>,
    __Cr___optional_destruct_base_85709<DirectHandleVector<JSFunction>>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_DisableTemporaryObjectTracking = __optional_storage_base<
    DisableTemporaryObjectTracking,
    __Cr___optional_destruct_base_85709<DisableTemporaryObjectTracking>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_DisallowJavascriptExecution = __optional_storage_base<
    DisallowJavascriptExecution,
    __Cr___optional_destruct_base_85709<DisallowJavascriptExecution>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_DisallowSandboxAccess =
    __optional_storage_base<DisallowSandboxAccess, __Cr___optional_destruct_base_48189<DisallowSandboxAccess>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_4047 = __optional_storage_base<
    DisallowSideEffectsInInterruptHandler,
    __Cr___optional_destruct_base_85709<DisallowSideEffectsInInterruptHandler>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_EmbedderStackStateScope =
    __optional_storage_base<EmbedderStackStateScope, __Cr___optional_destruct_base_85709<EmbedderStackStateScope>>;

#[cfg(feature = "cctest")]
pub type __optional_storage_base_EntrySourceLocation =
    __optional_storage_base<EntrySourceLocation, __Cr___optional_destruct_base_48189<EntrySourceLocation>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_FastJsonStringifier_u16 =
    __optional_storage_base<FastJsonStringifier<u16>, __Cr___optional_destruct_base_85709<FastJsonStringifier<u16>>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_FeedbackNexus =
    __optional_storage_base<FeedbackNexus, __Cr___optional_destruct_base_48189<FeedbackNexus>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_Float32 =
    __optional_storage_base<Float32, __Cr___optional_destruct_base_48189<Float32>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_Float64 =
    __optional_storage_base<Float64, __Cr___optional_destruct_base_48189<Float64>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_GlobalSafepointScope =
    __optional_storage_base<GlobalSafepointScope, __Cr___optional_destruct_base_85709<GlobalSafepointScope>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_Handle_Map =
    __optional_storage_base<Handle<Map>, __Cr___optional_destruct_base_48189<Handle<Map>>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_Handle_Object =
    __optional_storage_base<Handle<Object>, __Cr___optional_destruct_base_48189<Handle<Object>>>;

#[cfg(feature = "unittests")]
impl __optional_storage_base_Handle_Object {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_fdbfd<T: Copy>(p1: in_place_t, p2: Handle<T>) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<Handle<Object>>::__Cr_new_in_place_t_T_132_4ad13::<T>(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
pub type __optional_storage_base_Handle_String_ =
    __optional_storage_base<Handle<String_>, __Cr___optional_destruct_base_48189<Handle<String_>>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_HandleScope =
    __optional_storage_base<HandleScope, __Cr___optional_destruct_base_85709<HandleScope>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_HandlerTable =
    __optional_storage_base<HandlerTable, __Cr___optional_destruct_base_48189<HandlerTable>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_IgnoreLocalGCRequests =
    __optional_storage_base<IgnoreLocalGCRequests, __Cr___optional_destruct_base_85709<IgnoreLocalGCRequests>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_WriteBarrierPromise = __optional_storage_base<
    InstructionStream_WriteBarrierPromise,
    __Cr___optional_destruct_base_48189<InstructionStream_WriteBarrierPromise>,
>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_InternalIndex =
    __optional_storage_base<InternalIndex, __Cr___optional_destruct_base_48189<InternalIndex>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_Isolate_ptr =
    __optional_storage_base<*mut Isolate, __Cr___optional_destruct_base_48189<*mut Isolate>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_ExceptionScope =
    __optional_storage_base<Isolate_ExceptionScope, __Cr___optional_destruct_base_85709<Isolate_ExceptionScope>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_IsolateSafepointScope =
    __optional_storage_base<IsolateSafepointScope, __Cr___optional_destruct_base_85709<IsolateSafepointScope>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_LinearAreaOriginalData =
    __optional_storage_base<LinearAreaOriginalData, __Cr___optional_destruct_base_85709<LinearAreaOriginalData>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_MachineType =
    __optional_storage_base<MachineType, __Cr___optional_destruct_base_48189<MachineType>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_MainAllocator =
    __optional_storage_base<MainAllocator, __Cr___optional_destruct_base_85709<MainAllocator>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_Local =
    __optional_storage_base<MarkingWorklists_Local, __Cr___optional_destruct_base_85709<MarkingWorklists_Local>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_MaybeDirectHandle_JSArray = __optional_storage_base<
    MaybeDirectHandle<JSArray>,
    __Cr___optional_destruct_base_48189<MaybeDirectHandle<JSArray>>,
>;

#[cfg(feature = "v8")]
impl<T: Copy> __optional_storage_base<MaybeDirectHandle<T>, __Cr___optional_destruct_base_48189<MaybeDirectHandle<T>>> {
    #[inline]
    pub unsafe fn new_in_place_t_NullMaybeType_ref(p1: in_place_t, p2: NullMaybeType) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<MaybeDirectHandle<T>>::new_in_place_t_NullMaybeType_ref_132(
                p1, p2,
            ),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
pub type __optional_storage_base_MaybeDirectHandle_String_ = __optional_storage_base<
    MaybeDirectHandle<String_>,
    __Cr___optional_destruct_base_48189<MaybeDirectHandle<String_>>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_MemoryChunkAllocationResult = __optional_storage_base<
    MemoryAllocator_MemoryChunkAllocationResult,
    __Cr___optional_destruct_base_85709<MemoryAllocator_MemoryChunkAllocationResult>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_SmoothedBytesAndDuration = __optional_storage_base<
    MemoryBalancer_SmoothedBytesAndDuration,
    __Cr___optional_destruct_base_48189<MemoryBalancer_SmoothedBytesAndDuration>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_PooledVirtualMemory = __optional_storage_base<
    MemoryPool_PooledVirtualMemory,
    __Cr___optional_destruct_base_85709<MemoryPool_PooledVirtualMemory>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_OFStream =
    __optional_storage_base<OFStream, __Cr___optional_destruct_base_85709<OFStream>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_OptionalTimedHistogramScope = __optional_storage_base<
    OptionalTimedHistogramScope,
    __Cr___optional_destruct_base_85709<OptionalTimedHistogramScope>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_ParkedMutexGuard =
    __optional_storage_base<ParkedMutexGuard, __Cr___optional_destruct_base_85709<ParkedMutexGuard>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_storage_base_BlockState_0ab90 = __optional_storage_base<
    ParserBase_BlockState<Parser>,
    __Cr___optional_destruct_base_85709<ParserBase_BlockState<Parser>>,
>;

#[cfg(feature = "v8")]
impl<T: Copy>
    __optional_storage_base<ParserBase_BlockState<T>, __Cr___optional_destruct_base_85709<ParserBase_BlockState<T>>>
{
    #[inline]
    pub unsafe fn __Cr_dtor_fbe85(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<ParserBase_BlockState<T>>::__Cr_dtor_e04a9(
            this as *mut __Cr___optional_destruct_base_85709<ParserBase_BlockState<T>>,
        );
    }

    #[inline]
    pub unsafe fn __construct_Scope_ptr_ptr_ref(this: *mut Self, __args: *mut *mut Scope, __args_2: *mut Scope) {
        __construct_at_BlockState_ptr::<T>(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

#[cfg(feature = "v8")]
pub type __Cr___optional_storage_base_BlockState_d081a = __optional_storage_base<
    ParserBase_BlockState<PreParser>,
    __Cr___optional_destruct_base_85709<ParserBase_BlockState<PreParser>>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_DisallowHeapAccess = __optional_storage_base<
    internal_PerThreadAssertScopeEmpty_4cc17<false>,
    __Cr___optional_destruct_base_48189<internal_PerThreadAssertScopeEmpty_4cc17<false>>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_DisallowGarbageCollection = __optional_storage_base<
    internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    __Cr___optional_destruct_base_48189<internal_PerThreadAssertScopeEmpty_a2f5d<false>>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_AllowHandleDereference = __optional_storage_base<
    internal_PerThreadAssertScopeEmpty_b2a27<true, 4>,
    __optional_destruct_base_AllowHandleDereference_1,
>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_PersistentHandlesScope =
    __optional_storage_base<PersistentHandlesScope, __Cr___optional_destruct_base_85709<PersistentHandlesScope>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_Result_ =
    __optional_storage_base<PooledPage_Result_, __Cr___optional_destruct_base_48189<PooledPage_Result_>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_PooledPage =
    __optional_storage_base<PooledPage, __Cr___optional_destruct_base_85709<PooledPage>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_ProfilingMigrationObserver = __optional_storage_base<
    ProfilingMigrationObserver,
    __Cr___optional_destruct_base_85709<ProfilingMigrationObserver>,
>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_PropertyDetails =
    __optional_storage_base<PropertyDetails, __Cr___optional_destruct_base_48189<PropertyDetails>>;

#[cfg(feature = "builtins")]
pub type __optional_storage_base_DescriptorIndexNameValue = __optional_storage_base<
    PrototypeCheckAssembler_DescriptorIndexNameValue,
    __Cr___optional_destruct_base_48189<PrototypeCheckAssembler_DescriptorIndexNameValue>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_RecyclingZoneAllocator_i32 = __optional_storage_base<
    RecyclingZoneAllocator<i32>,
    __Cr___optional_destruct_base_48189<RecyclingZoneAllocator<i32>>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_RecyclingZoneAllocator_usize = __optional_storage_base<
    RecyclingZoneAllocator<usize>,
    __Cr___optional_destruct_base_48189<RecyclingZoneAllocator<usize>>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_Register =
    __optional_storage_base<Register, __Cr___optional_destruct_base_48189<Register>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_RwxMemoryWriteScope =
    __optional_storage_base<RwxMemoryWriteScope, __Cr___optional_destruct_base_85709<RwxMemoryWriteScope>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_SafepointScope =
    __optional_storage_base<SafepointScope, __Cr___optional_destruct_base_85709<SafepointScope>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_ScriptDetails =
    __optional_storage_base<ScriptDetails, __Cr___optional_destruct_base_48189<ScriptDetails>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_storage_base_FreelistHead_37a96 = __optional_storage_base<
    SegmentedTable_FreelistHead<CppHeapPointerTableEntry, 536870912>,
    __Cr___optional_destruct_base_FreelistHead_1_bc83f,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_storage_base_FreelistHead_d65b3 = __optional_storage_base<
    SegmentedTable_FreelistHead<ExternalPointerTableEntry, 536870912>,
    __Cr___optional_destruct_base_FreelistHead_1_d2c1c,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_storage_base_FreelistHead_2ce8d = __optional_storage_base<
    SegmentedTable_FreelistHead<JSDispatchEntry, 536870912>,
    __Cr___optional_destruct_base_FreelistHead_1_6ef36,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_storage_base_FreelistHead_973ca = __optional_storage_base<
    SegmentedTable_FreelistHead<TrustedPointerTableEntry, 67108864>,
    __Cr___optional_destruct_base_FreelistHead_1_99717,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_SegmentBase = __optional_storage_base<
    SegmentedTableBase_SegmentBase,
    __Cr___optional_destruct_base_48189<SegmentedTableBase_SegmentBase>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_SetCurrentIsolateScope =
    __optional_storage_base<SetCurrentIsolateScope, __Cr___optional_destruct_base_85709<SetCurrentIsolateScope>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_SharedBaseTsanArgument =
    __optional_storage_base<SharedBaseTsanArgument, __Cr___optional_destruct_base_48189<SharedBaseTsanArgument>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_099c = __optional_storage_base<
    SharedObjectConditionalSafePublishGuard,
    __Cr___optional_destruct_base_85709<SharedObjectConditionalSafePublishGuard>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_StdoutStream =
    __optional_storage_base<StdoutStream, __Cr___optional_destruct_base_85709<StdoutStream>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_FlatContent =
    __optional_storage_base<String__FlatContent, __Cr___optional_destruct_base_85709<String__FlatContent>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_SuppressDebug =
    __optional_storage_base<SuppressDebug, __Cr___optional_destruct_base_85709<SuppressDebug>>;

#[cfg(feature = "builtins")]
pub type __optional_storage_base_TNode_AllocationSite =
    __optional_storage_base<TNode<AllocationSite>, __Cr___optional_destruct_base_48189<TNode<AllocationSite>>>;

#[cfg(feature = "builtins")]
pub type __optional_storage_base_TNode_BoolT =
    __optional_storage_base<TNode<BoolT>, __Cr___optional_destruct_base_48189<TNode<BoolT>>>;

#[cfg(feature = "builtins")]
pub type __optional_storage_base_TNode_FixedArray =
    __optional_storage_base<TNode<FixedArray>, __Cr___optional_destruct_base_48189<TNode<FixedArray>>>;

#[cfg(feature = "builtins")]
pub type __optional_storage_base_TNode_Float64T =
    __optional_storage_base<TNode<Float64T>, __Cr___optional_destruct_base_48189<TNode<Float64T>>>;

#[cfg(feature = "builtins")]
pub type __optional_storage_base_TNode_HeapObject =
    __optional_storage_base<TNode<HeapObject>, __Cr___optional_destruct_base_48189<TNode<HeapObject>>>;

#[cfg(feature = "v8")]
impl<T: Copy> __optional_storage_base<TNode<T>, __Cr___optional_destruct_base_48189<TNode<T>>> {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_7e68f<U: Copy>(p1: in_place_t, p2: TNode<U>) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<TNode<T>>::__Cr_new_in_place_t_T_132_a3725::<U>(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "builtins")]
pub type __optional_storage_base_TNode_Int32T =
    __optional_storage_base<TNode<Int32T>, __Cr___optional_destruct_base_48189<TNode<Int32T>>>;

#[cfg(feature = "builtins")]
pub type __optional_storage_base_TNode_IntPtrT =
    __optional_storage_base<TNode<IntPtrT>, __Cr___optional_destruct_base_48189<TNode<IntPtrT>>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_TNode_JSArray =
    __optional_storage_base<TNode<JSArray>, __Cr___optional_destruct_base_48189<TNode<JSArray>>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_TNode_JSDispatchHandleT =
    __optional_storage_base<TNode<JSDispatchHandleT>, __Cr___optional_destruct_base_48189<TNode<JSDispatchHandleT>>>;

#[cfg(feature = "builtins")]
pub type __optional_storage_base_TNode_JSReceiver =
    __optional_storage_base<TNode<JSReceiver>, __Cr___optional_destruct_base_48189<TNode<JSReceiver>>>;

#[cfg(feature = "builtins")]
impl __optional_storage_base_TNode_JSReceiver {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_f4dc5<T: Copy>(
        p1: in_place_t,
        p2: *mut CodeAssembler_CheckedNode<T, true, false>,
    ) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<TNode<JSReceiver>>::__Cr_new_in_place_t_T_132_46c75::<T>(
                p1, p2,
            ),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "builtins")]
pub type __optional_storage_base_TNode_Map =
    __optional_storage_base<TNode<Map>, __Cr___optional_destruct_base_48189<TNode<Map>>>;

#[cfg(feature = "builtins")]
pub type __optional_storage_base_TNode_NativeContext =
    __optional_storage_base<TNode<NativeContext>, __Cr___optional_destruct_base_48189<TNode<NativeContext>>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_TNode_Object =
    __optional_storage_base<TNode<Object>, __Cr___optional_destruct_base_48189<TNode<Object>>>;

#[cfg(feature = "builtins")]
pub type __optional_storage_base_TNode_Smi =
    __optional_storage_base<TNode<Smi>, __Cr___optional_destruct_base_48189<TNode<Smi>>>;

#[cfg(feature = "builtins")]
pub type __optional_storage_base_TNode_Uint32T =
    __optional_storage_base<TNode<Uint32T>, __Cr___optional_destruct_base_48189<TNode<Uint32T>>>;

#[cfg(feature = "builtins")]
pub type __optional_storage_base_TNode_UintPtrT =
    __optional_storage_base<TNode<UintPtrT>, __Cr___optional_destruct_base_48189<TNode<UintPtrT>>>;

#[cfg(feature = "builtins")]
pub type __optional_storage_base_TNode_JSAny =
    __optional_storage_base<TNode<JSAny>, __Cr___optional_destruct_base_48189<TNode<JSAny>>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_Tagged_Code =
    __optional_storage_base<internal_Tagged_c3d49<Code, Tagged_HeapObject>, __optional_destruct_base_Tagged_Code_1>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_Tagged_ConsString = __optional_storage_base<
    internal_Tagged_c3d49<ConsString, Tagged_HeapObject>,
    __optional_destruct_base_Tagged_ConsString_1,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_Tagged_DebugInfo = __optional_storage_base<
    internal_Tagged_c3d49<DebugInfo, Tagged_HeapObject>,
    __optional_destruct_base_Tagged_DebugInfo_1,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_Tagged_GcSafeCode = __optional_storage_base<
    internal_Tagged_c3d49<GcSafeCode, Tagged_HeapObject>,
    __optional_destruct_base_Tagged_GcSafeCode_1,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_Tagged_HeapObject =
    __optional_storage_base<Tagged_HeapObject, __Cr___optional_destruct_base_48189<Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_Tagged_InstructionStream = __optional_storage_base<
    internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
    __optional_destruct_base_Tagged_InstructionStream_1,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_Tagged_JSFunction = __optional_storage_base<
    internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
    __optional_destruct_base_Tagged_JSFunction_1,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_Tagged_Map = __optional_storage_base<
    internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    __Cr___optional_destruct_base_48189<internal_Tagged_c3d49<Map, Tagged_HeapObject>>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_Tagged_Name = __optional_storage_base<
    internal_Tagged_c3d49<Name, Tagged_HeapObject>,
    __Cr___optional_destruct_base_48189<internal_Tagged_c3d49<Name, Tagged_HeapObject>>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_Tagged_NativeContext = __optional_storage_base<
    internal_Tagged_c3d49<NativeContext, Tagged_HeapObject>,
    __optional_destruct_base_Tagged_NativeContext_1,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_Tagged_Object =
    __optional_storage_base<Tagged_Object, __Cr___optional_destruct_base_48189<Tagged_Object>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_Tagged_PropertyCell = __optional_storage_base<
    internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject>,
    __optional_destruct_base_Tagged_PropertyCell_1,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_Tagged_Script =
    __optional_storage_base<internal_Tagged_c3d49<Script, Tagged_HeapObject>, __optional_destruct_base_Tagged_Script_1>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_Tagged_Smi =
    __optional_storage_base<Tagged_Smi, __Cr___optional_destruct_base_48189<Tagged_Smi>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_20db =
    __optional_storage_base<internal_Tagged_351e1<Union_Smi_b316, Tagged_Object>, __optional_destruct_base_f98b>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_JitPageReference = __optional_storage_base<
    ThreadIsolation_JitPageReference,
    __Cr___optional_destruct_base_85709<ThreadIsolation_JitPageReference>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_TimedHistogramScope =
    __optional_storage_base<TimedHistogramScope, __Cr___optional_destruct_base_85709<TimedHistogramScope>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_UnparkedScope =
    __optional_storage_base<UnparkedScope, __Cr___optional_destruct_base_85709<UnparkedScope>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_VMState_1 =
    __optional_storage_base<VMState<1>, __Cr___optional_destruct_base_85709<VMState<1>>>;

#[cfg(feature = "v8")]
impl<const N: u16> __optional_storage_base<VMState<N>, __Cr___optional_destruct_base_85709<VMState<N>>> {
    #[inline]
    pub unsafe fn __Cr_dtor_effd7(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<VMState<N>>::__Cr_dtor_16ca7(
            this as *mut __Cr___optional_destruct_base_85709<VMState<N>>,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_Isolate_ptr_ref_163_4e11f(this: *mut Self, __args: *mut Isolate) {
        __construct_at_T_Isolate_ptr_ref_43::<N>(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

#[cfg(feature = "v8")]
pub type __optional_storage_base_VMState_9 =
    __optional_storage_base<VMState<9>, __Cr___optional_destruct_base_85709<VMState<9>>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_VariableProxy_ptr =
    __optional_storage_base<*mut VariableProxy, __Cr___optional_destruct_base_48189<*mut VariableProxy>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_VirtualMemory =
    __optional_storage_base<VirtualMemory, __Cr___optional_destruct_base_85709<VirtualMemory>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_Zone = __optional_storage_base<Zone, __Cr___optional_destruct_base_85709<Zone>>;

#[cfg(feature = "v8")]
impl __optional_storage_base_Zone {
    #[inline]
    pub unsafe fn ctor_in_place_t_AccountingAllocator_ptr_ref_i8_array<const N: usize>(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut AccountingAllocator,
        p3: *const [i8; N],
    ) {
        __Cr___optional_destruct_base_85709::<Zone>::ctor_in_place_t_AccountingAllocator_ptr_ref_i8_array::<N>(
            this as *mut __Cr___optional_destruct_base_85709<Zone>,
            p1,
            p2,
            p3,
        );
    }
}

#[cfg(feature = "v8")]
pub type __optional_storage_base_ZoneCompactSet_MapRef =
    __optional_storage_base<ZoneCompactSet<MapRef>, __Cr___optional_destruct_base_48189<ZoneCompactSet<MapRef>>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_ZoneList_bool =
    __optional_storage_base<ZoneList<bool>, __Cr___optional_destruct_base_48189<ZoneList<bool>>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_ZoneList_Vector_u8 =
    __optional_storage_base<ZoneList<base_Vector_02473<u8>>, __optional_destruct_base_ZoneList_Vector_u8_1>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_ZoneList_Vector_u16 =
    __optional_storage_base<ZoneList<base_Vector_02473<u16>>, __optional_destruct_base_ZoneList_Vector_u16_1>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_ZoneMap_i32_i32 =
    __optional_storage_base<internal_ZoneMap_10317<i32, i32>, __optional_destruct_base_ZoneMap_i32_i32_0>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_ZoneVector_pair_Variable_OpIndex = __optional_storage_base<
    ZoneVector<pair_Variable_OpIndex>,
    __Cr___optional_destruct_base_85709<ZoneVector<pair_Variable_OpIndex>>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_ZoneVector_u8 =
    __optional_storage_base<ZoneVector<u8>, __Cr___optional_destruct_base_85709<ZoneVector<u8>>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_ZoneVector_CopyAssignable = __optional_storage_base<
    ZoneVector<CopyAssignable>,
    __Cr___optional_destruct_base_85709<ZoneVector<CopyAssignable>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_ZoneVector_MoveAssignable = __optional_storage_base<
    ZoneVector<MoveAssignable>,
    __Cr___optional_destruct_base_85709<ZoneVector<MoveAssignable>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_ZoneVector_NotAssignable =
    __optional_storage_base<ZoneVector<NotAssignable>, __Cr___optional_destruct_base_85709<ZoneVector<NotAssignable>>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_ZoneVector_Trivial =
    __optional_storage_base<ZoneVector<Trivial>, __Cr___optional_destruct_base_85709<ZoneVector<Trivial>>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_ZoneVector_ZoneVector_bool =
    __optional_storage_base<ZoneVector<ZoneVector<bool>>, __optional_destruct_base_ZoneVector_ZoneVector_bool_0>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_CompareBranchCandidate = __optional_storage_base<
    BaselineCompiler_CompareBranchCandidate,
    __Cr___optional_destruct_base_48189<BaselineCompiler_CompareBranchCandidate>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_BytecodeOffsetIterator =
    __optional_storage_base<BytecodeOffsetIterator, __Cr___optional_destruct_base_85709<BytecodeOffsetIterator>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_storage_base_BitfieldCheck_f1d27 =
    __optional_storage_base<BitfieldCheck, __Cr___optional_destruct_base_48189<BitfieldCheck>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_SimplifiedCondition =
    __optional_storage_base<SimplifiedCondition, __Cr___optional_destruct_base_48189<SimplifiedCondition>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_7d5e = __optional_storage_base<
    BaseWithScaledIndexAndDisplacementMatch,
    __Cr___optional_destruct_base_48189<BaseWithScaledIndexAndDisplacementMatch>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_BytecodeLivenessMap =
    __optional_storage_base<BytecodeLivenessMap, __Cr___optional_destruct_base_48189<BytecodeLivenessMap>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_TFDataAndPipeline = __optional_storage_base<
    CodeAssemblerCompilationJob_TFDataAndPipeline,
    __Cr___optional_destruct_base_85709<CodeAssemblerCompilationJob_TFDataAndPipeline>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_ElementAccessInfo =
    __optional_storage_base<ElementAccessInfo, __Cr___optional_destruct_base_85709<ElementAccessInfo>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_FeedbackSource =
    __optional_storage_base<FeedbackSource, __Cr___optional_destruct_base_48189<FeedbackSource>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_FrameState =
    __optional_storage_base<FrameState, __Cr___optional_destruct_base_48189<FrameState>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_HolderLookupResult =
    __optional_storage_base<HolderLookupResult, __Cr___optional_destruct_base_48189<HolderLookupResult>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_JSHeapBroker_ptr =
    __optional_storage_base<*mut JSHeapBroker, __Cr___optional_destruct_base_48189<*mut JSHeapBroker>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_ValueEffectControl = __optional_storage_base<
    JSNativeContextSpecialization_ValueEffectControl,
    __Cr___optional_destruct_base_48189<JSNativeContextSpecialization_ValueEffectControl>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_MapRef = __optional_storage_base<MapRef, __Cr___optional_destruct_base_48189<MapRef>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_Node_ptr =
    __optional_storage_base<*mut Node, __Cr___optional_destruct_base_48189<*mut Node>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_NodeOriginTable =
    __optional_storage_base<NodeOriginTable, __Cr___optional_destruct_base_85709<NodeOriginTable>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_OsrHelper =
    __optional_storage_base<OsrHelper, __Cr___optional_destruct_base_48189<OsrHelper>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_PipelineState = __optional_storage_base<
    PipelineCompilationJob_PipelineState,
    __Cr___optional_destruct_base_85709<PipelineCompilationJob_PipelineState>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_Reduction =
    __optional_storage_base<Reduction, __Cr___optional_destruct_base_48189<Reduction>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_ScaledIndexMatch =
    __optional_storage_base<ScaledIndexMatch, __Cr___optional_destruct_base_48189<ScaledIndexMatch>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_storage_base_Type_0c15e = __optional_storage_base<
    crate::src::compiler::turbofan_types::Type,
    __Cr___optional_destruct_base_48189<crate::src::compiler::turbofan_types::Type>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_CompareChainNode_ptr =
    __optional_storage_base<*mut CompareChainNode, __Cr___optional_destruct_base_48189<*mut CompareChainNode>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_ShuffleWindows =
    __optional_storage_base<ShuffleWindows, __Cr___optional_destruct_base_48189<ShuffleWindows>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_storage_base_Block_ptr_61d2b =
    __optional_storage_base<*mut Block, __Cr___optional_destruct_base_48189<*mut Block>>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_storage_base_KnownCondition_4d7f7 = __optional_storage_base<
    BranchEliminationReducer_KnownCondition<EmitProjectionReducer_a72d>,
    __Cr___optional_destruct_base_48189<BranchEliminationReducer_KnownCondition<EmitProjectionReducer_a72d>>,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_storage_base_KnownCondition_65e95 = __optional_storage_base<
    BranchEliminationReducer_KnownCondition<EmitProjectionReducer<ValueNumberingReducer_dc90>>,
    __Cr___optional_destruct_base_KnownCondition_1_1e678,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_storage_base_KnownCondition_04d06 = __optional_storage_base<
    BranchEliminationReducer_KnownCondition<EmitProjectionReducer<ValueNumberingReducer_eec5>>,
    __Cr___optional_destruct_base_KnownCondition_1_4110d,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_storage_base_KnownCondition_f59be = __optional_storage_base<
    BranchEliminationReducer_KnownCondition<turboshaft_LateLoadEliminationReducer_5058f<WasmCodeCoverageReducer_4963>>,
    __Cr___optional_destruct_base_KnownCondition_1_334ad,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_storage_base_KnownCondition_fe347 = __optional_storage_base<
    BranchEliminationReducer_KnownCondition<MachineOptimizationReducer<EmitProjectionReducer_2ea3>>,
    __Cr___optional_destruct_base_KnownCondition_1_4b2d6,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_2587 = __optional_storage_base<
    CatchScopeImpl<Assembler_ee4f>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_ee4f>>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_493c = __optional_storage_base<
    CatchScopeImpl<Assembler_GraphVisitor_18f2>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_18f2>>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_aa5e = __optional_storage_base<
    CatchScopeImpl<Assembler_GraphVisitor_a18e>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_a18e>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_bdab = __optional_storage_base<
    CatchScopeImpl<Assembler_GraphVisitor_edd0>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_edd0>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_c970 = __optional_storage_base<
    CatchScopeImpl<Assembler_GraphVisitor_d67f>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_d67f>>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_56c2 = __optional_storage_base<
    CatchScopeImpl<Assembler_GraphVisitor_81c9>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_81c9>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_5eee = __optional_storage_base<
    CatchScopeImpl<Assembler_GraphVisitor_1320>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_1320>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_2c9d = __optional_storage_base<
    CatchScopeImpl<Assembler_GraphVisitor_7f3a>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_7f3a>>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_180a = __optional_storage_base<
    CatchScopeImpl<Assembler_GraphVisitor_83cf>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_83cf>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_bb49 = __optional_storage_base<
    CatchScopeImpl<Assembler_GraphVisitor_f472>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_f472>>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_e8b9 = __optional_storage_base<
    CatchScopeImpl<Assembler_GraphVisitor_0103>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_0103>>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_ede1 = __optional_storage_base<
    CatchScopeImpl<Assembler_GraphVisitor_ba3d>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_ba3d>>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_14f6 = __optional_storage_base<
    CatchScopeImpl<Assembler_GraphVisitor_23d7>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_23d7>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_a543 = __optional_storage_base<
    CatchScopeImpl<Assembler_GraphVisitor_accf>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_accf>>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_19db = __optional_storage_base<
    CatchScopeImpl<Assembler_GraphVisitor_e513>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_e513>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_94cd = __optional_storage_base<
    CatchScopeImpl<Assembler_GraphVisitor_fe30>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_fe30>>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_1ff5 = __optional_storage_base<
    CatchScopeImpl<Assembler_GraphVisitor_8128>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_8128>>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_5e5b = __optional_storage_base<
    CatchScopeImpl<Assembler_GraphVisitor_9720>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_9720>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_cb9a = __optional_storage_base<
    CatchScopeImpl<Assembler_GraphVisitor_LoopPeelingReducer>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_LoopPeelingReducer>>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_04ff = __optional_storage_base<
    CatchScopeImpl<Assembler_GraphVisitor_0a00>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_0a00>>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_c663 = __optional_storage_base<
    CatchScopeImpl<Assembler_GraphVisitor_5b86>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_5b86>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_f2ae = __optional_storage_base<
    CatchScopeImpl<Assembler_GraphVisitor_04bb>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_04bb>>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_b01d = __optional_storage_base<
    CatchScopeImpl<Assembler_GraphVisitor_9ab6>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_9ab6>>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_199b = __optional_storage_base<
    CatchScopeImpl<Assembler_GraphVisitor_1865>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_1865>>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_342b = __optional_storage_base<
    CatchScopeImpl<Assembler_GraphVisitor_7bc5>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_7bc5>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_5e5a = __optional_storage_base<
    CatchScopeImpl<Assembler_GraphVisitor_01e4>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_01e4>>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_b777 = __optional_storage_base<
    CatchScopeImpl<Assembler_GraphVisitor_46d9>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_46d9>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_9025 = __optional_storage_base<
    CatchScopeImpl<Assembler_GraphVisitor_4f84>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_4f84>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_4445 = __optional_storage_base<
    CatchScopeImpl<Assembler_GraphVisitor_79d5>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_79d5>>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_14db = __optional_storage_base<
    CatchScopeImpl<Assembler_GraphVisitor_c1bf>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_c1bf>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_08e8 = __optional_storage_base<
    CatchScopeImpl<Assembler_GraphVisitor_f4d1>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_f4d1>>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_b4dd = __optional_storage_base<
    CatchScopeImpl<Assembler_GraphVisitor_242c>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_242c>>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_8566 = __optional_storage_base<
    CatchScopeImpl<Assembler_GraphVisitor_a13d>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_a13d>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_8493 = __optional_storage_base<
    CatchScopeImpl<Assembler_GraphVisitor_d259>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_d259>>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_291d = __optional_storage_base<
    CatchScopeImpl<Assembler_GraphVisitor_c47c>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_c47c>>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_34d3 = __optional_storage_base<
    CatchScopeImpl<Assembler_GraphVisitor_bef9>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_bef9>>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_98fc = __optional_storage_base<
    CatchScopeImpl<Assembler_GraphVisitor_WasmRevecReducer>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_WasmRevecReducer>>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_522f = __optional_storage_base<
    CatchScopeImpl<Assembler_GraphVisitor_WasmShuffleReducer>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_WasmShuffleReducer>>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_c5ad = __optional_storage_base<
    CatchScopeImpl<Assembler_GraphVisitor>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor>>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_287a = __optional_storage_base<
    CatchScopeImpl<Assembler_ReschedulingReducer_GraphVisitor>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_ReschedulingReducer_GraphVisitor>>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_1648 = __optional_storage_base<
    CatchScopeImpl<Assembler_9a5c>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_9a5c>>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_DemandState = __optional_storage_base<
    DemandedByteAnalysis_DemandState,
    __Cr___optional_destruct_base_48189<DemandedByteAnalysis_DemandState>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_FixedOpIndexSidetable_Liveness =
    __optional_storage_base<FixedOpIndexSidetable<u8>, __Cr___optional_destruct_base_85709<FixedOpIndexSidetable<u8>>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_Float32Type =
    __optional_storage_base<FloatType<32>, __Cr___optional_destruct_base_48189<FloatType<32>>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_Float64Type =
    __optional_storage_base<FloatType<64>, __Cr___optional_destruct_base_48189<FloatType<64>>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_storage_base_Snapshot_90d5f = __optional_storage_base<
    LateLoadEliminationAnalyzer_Snapshot,
    __Cr___optional_destruct_base_48189<LateLoadEliminationAnalyzer_Snapshot>,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_storage_base_BlockState_3a359 =
    __optional_storage_base<MemoryAnalyzer_BlockState, __Cr___optional_destruct_base_48189<MemoryAnalyzer_BlockState>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_MemoryAnalyzer =
    __optional_storage_base<MemoryAnalyzer, __Cr___optional_destruct_base_85709<MemoryAnalyzer>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_OffsetDiff =
    __optional_storage_base<OffsetDiff, __Cr___optional_destruct_base_48189<OffsetDiff>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_OpEffects =
    __optional_storage_base<OpEffects, __Cr___optional_destruct_base_48189<OpEffects>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_OpIndex =
    __optional_storage_base<OpIndex, __Cr___optional_destruct_base_48189<OpIndex>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_PipelineData =
    __optional_storage_base<PipelineData, __Cr___optional_destruct_base_85709<PipelineData>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_ExtendIntToF32x4Info = __optional_storage_base<
    SLPTree_ExtendIntToF32x4Info,
    __Cr___optional_destruct_base_48189<SLPTree_ExtendIntToF32x4Info>,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_storage_base_Snapshot_de9e0 = __optional_storage_base<
    SnapshotTable_Snapshot<OpIndex, VariableData>,
    __Cr___optional_destruct_base_Snapshot_1_8dfb2,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_storage_base_Snapshot_a0709 = __optional_storage_base<
    SnapshotTable_Snapshot<StoreObservability, MaybeRedundantStoresKeyData>,
    __Cr___optional_destruct_base_Snapshot_1_2f2b5,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_storage_base_Snapshot_4e2b3 =
    __optional_storage_base<SnapshotTable_Snapshot<Type, NoKeyData>, __Cr___optional_destruct_base_Snapshot_1_8c91c>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_SnapshotTableKey_bool_NoKeyData = __optional_storage_base<
    SnapshotTableKey_bool_NoKeyData,
    __Cr___optional_destruct_base_48189<SnapshotTableKey_bool_NoKeyData>,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_storage_base_Variable_a3a48 = __optional_storage_base<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    __Cr___optional_destruct_base_Variable_1_c2b76,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_SnapshotTableKey_Type_NoKeyData = __optional_storage_base<
    SnapshotTableKey_Type_NoKeyData,
    __Cr___optional_destruct_base_48189<SnapshotTableKey_Type_NoKeyData>,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_storage_base_Type_34614 =
    __optional_storage_base<Type, __Cr___optional_destruct_base_48189<Type>>;

#[cfg(feature = "v8")]
impl __Cr___optional_storage_base_Type_34614 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_31943<const N: usize>(p1: in_place_t, p2: *mut WordType<N>) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<Type>::__Cr_new_in_place_t_T_132_f01ff::<N>(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr___construct_T_163_1b163<const N: usize>(this: *mut Self, __args: *mut FloatType<N>) {
        __Cr___construct_at_Type_ptr_T_43_6e637::<N>(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr___construct_T_163_5fa57<const N: usize>(this: *mut Self, __args: *mut WordType<N>) {
        __Cr___construct_at_Type_ptr_T_43_4e191::<N>(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr___construct_from_T_170_9eb55<const N: usize>(
        this: *mut Self,
        __opt: *mut __Cr_optional_15d95<FloatType<N>>,
    ) {
        if __optional_storage_base::<FloatType<N>, __Cr___optional_destruct_base_48189<FloatType<N>>>::__Cr_has_value_const_8f61d(__opt as *const __optional_storage_base<FloatType<N>, __Cr___optional_destruct_base_48189<FloatType<N>>>) {
            Self::__Cr___construct_T_163_1b163::<N>(this, __optional_storage_base::<FloatType<N>, __Cr___optional_destruct_base_48189<FloatType<N>>>::__Cr___get_cdaef(__opt as *mut __optional_storage_base<FloatType<N>, __Cr___optional_destruct_base_48189<FloatType<N>>>));
        }
    }

    #[inline]
    pub unsafe fn __Cr___construct_from_T_170_ca1b5<const N: usize>(
        this: *mut Self,
        __opt: *mut __Cr_optional_15d95<WordType<N>>,
    ) {
        if __optional_storage_base::<WordType<N>, __Cr___optional_destruct_base_48189<WordType<N>>>::__Cr_has_value_const_8f61d(__opt as *const __optional_storage_base<WordType<N>, __Cr___optional_destruct_base_48189<WordType<N>>>) {
            Self::__Cr___construct_T_163_5fa57::<N>(this, __optional_storage_base::<WordType<N>, __Cr___optional_destruct_base_48189<WordType<N>>>::__Cr___get_cdaef(__opt as *mut __optional_storage_base<WordType<N>, __Cr___optional_destruct_base_48189<WordType<N>>>));
        }
    }
}

#[cfg(feature = "v8")]
pub type __optional_storage_base_UseMap = __optional_storage_base<UseMap, __Cr___optional_destruct_base_85709<UseMap>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_V_ConsString =
    __optional_storage_base<V<ConsString>, __Cr___optional_destruct_base_48189<V<ConsString>>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_V_FreshlyAllocatedBigInt =
    __optional_storage_base<V<FreshlyAllocatedBigInt>, __Cr___optional_destruct_base_48189<V<FreshlyAllocatedBigInt>>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_V_HeapNumber =
    __optional_storage_base<V<HeapNumber>, __Cr___optional_destruct_base_48189<V<HeapNumber>>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_V_HeapObject =
    __optional_storage_base<V<HeapObject>, __Cr___optional_destruct_base_48189<V<HeapObject>>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_V_PropertyArray =
    __optional_storage_base<V<PropertyArray>, __Cr___optional_destruct_base_48189<V<PropertyArray>>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_V_SeqOneByteString =
    __optional_storage_base<V<SeqOneByteString>, __Cr___optional_destruct_base_48189<V<SeqOneByteString>>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_V_SeqTwoByteString =
    __optional_storage_base<V<SeqTwoByteString>, __Cr___optional_destruct_base_48189<V<SeqTwoByteString>>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_a2e7 = __optional_storage_base<V_4d42, __Cr___optional_destruct_base_48189<V_4d42>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_V_WasmArray =
    __optional_storage_base<V<WasmArray>, __Cr___optional_destruct_base_48189<V<WasmArray>>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_V_WasmContinuationObject =
    __optional_storage_base<V<WasmContinuationObject>, __Cr___optional_destruct_base_48189<V<WasmContinuationObject>>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_V_WasmStruct =
    __optional_storage_base<V<WasmStruct>, __Cr___optional_destruct_base_48189<V<WasmStruct>>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_V_Word =
    __optional_storage_base<V<Word>, __Cr___optional_destruct_base_48189<V<Word>>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_V_Word32 =
    __optional_storage_base<V<WordWithBits<32>>, __optional_destruct_base_V_Word32_1>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_WasmInlinedFunctionData =
    __optional_storage_base<WasmInlinedFunctionData, __Cr___optional_destruct_base_48189<WasmInlinedFunctionData>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_storage_base_Snapshot_ee4aa = __optional_storage_base<
    WasmLoadEliminationAnalyzer_Snapshot,
    __Cr___optional_destruct_base_48189<WasmLoadEliminationAnalyzer_Snapshot>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_DotCandidate = __optional_storage_base<
    WasmShuffleAnalyzer_DotCandidate,
    __Cr___optional_destruct_base_48189<WasmShuffleAnalyzer_DotCandidate>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_NarrowShuffleCandidate = __optional_storage_base<
    WasmShuffleAnalyzer_NarrowShuffleCandidate,
    __Cr___optional_destruct_base_48189<WasmShuffleAnalyzer_NarrowShuffleCandidate>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_Word32Type =
    __optional_storage_base<WordType<32>, __Cr___optional_destruct_base_48189<WordType<32>>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_Word64Type =
    __optional_storage_base<WordType<64>, __Cr___optional_destruct_base_48189<WordType<64>>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_storage_base_BitfieldCheck_32f0a = __optional_storage_base<
    crate::src::compiler::turboshaft::machine_optimization_reducer::BitfieldCheck,
    __Cr___optional_destruct_base_48189<crate::src::compiler::turboshaft::machine_optimization_reducer::BitfieldCheck>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_BuiltinComponent =
    __optional_storage_base<BuiltinComponent, __Cr___optional_destruct_base_48189<BuiltinComponent>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_CodegenComponent =
    __optional_storage_base<CodegenComponent, __Cr___optional_destruct_base_85709<CodegenComponent>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_GraphComponent =
    __optional_storage_base<GraphComponent, __Cr___optional_destruct_base_85709<GraphComponent>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_InstructionComponent =
    __optional_storage_base<InstructionComponent, __Cr___optional_destruct_base_85709<InstructionComponent>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_RegisterComponent =
    __optional_storage_base<RegisterComponent, __Cr___optional_destruct_base_85709<RegisterComponent>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_ContextScope = __optional_storage_base<
    BytecodeGenerator_ContextScope,
    __Cr___optional_destruct_base_85709<BytecodeGenerator_ContextScope>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_CurrentScope = __optional_storage_base<
    BytecodeGenerator_CurrentScope,
    __Cr___optional_destruct_base_85709<BytecodeGenerator_CurrentScope>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_HoleCheckElisionScope = __optional_storage_base<
    BytecodeGenerator_HoleCheckElisionScope,
    __Cr___optional_destruct_base_85709<BytecodeGenerator_HoleCheckElisionScope>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_BytecodeHandlerData =
    __optional_storage_base<BytecodeHandlerData, __Cr___optional_destruct_base_48189<BytecodeHandlerData>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_BytecodeSourceInfo =
    __optional_storage_base<BytecodeSourceInfo, __Cr___optional_destruct_base_48189<BytecodeSourceInfo>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_b722 = __optional_storage_base<
    IgnoreListCursor<tuple_ValueNode_ptr_i32>,
    __Cr___optional_destruct_base_48189<IgnoreListCursor<tuple_ValueNode_ptr_i32>>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_LoopInvariantPropertyFilter = __optional_storage_base<
    LoopInvariantPropertyFilter,
    __Cr___optional_destruct_base_48189<LoopInvariantPropertyFilter>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_BasicBlock_ptr =
    __optional_storage_base<*mut BasicBlock, __Cr___optional_destruct_base_48189<*mut BasicBlock>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_BasicBlockRef =
    __optional_storage_base<BasicBlockRef, __Cr___optional_destruct_base_48189<BasicBlockRef>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_Graph_ptr =
    __optional_storage_base<*mut Graph, __Cr___optional_destruct_base_48189<*mut Graph>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_ContinuationOffsets = __optional_storage_base<
    MaglevGraphBuilder_ContinuationOffsets,
    __Cr___optional_destruct_base_48189<MaglevGraphBuilder_ContinuationOffsets>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_MaglevGraphLabellerScope =
    __optional_storage_base<MaglevGraphLabellerScope, __Cr___optional_destruct_base_85709<MaglevGraphLabellerScope>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_LoopInfo =
    __optional_storage_base<MaglevLoopPeeler_LoopInfo, __Cr___optional_destruct_base_85709<MaglevLoopPeeler_LoopInfo>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_storage_base_PendingSplice_5decf = __optional_storage_base<
    MaglevReducer_PendingSplice<MaglevGraphBuilder>,
    __Cr___optional_destruct_base_85709<MaglevReducer_PendingSplice<MaglevGraphBuilder>>,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_storage_base_PendingSplice_a3966 = __optional_storage_base<
    MaglevReducer_PendingSplice<MaglevGraphOptimizer>,
    __Cr___optional_destruct_base_85709<MaglevReducer_PendingSplice<MaglevGraphOptimizer>>,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_storage_base_PendingSplice_3c852 = __optional_storage_base<
    MaglevReducer_PendingSplice<MaglevPhiRepresentationSelector>,
    __Cr___optional_destruct_base_85709<MaglevReducer_PendingSplice<MaglevPhiRepresentationSelector>>,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_storage_base_PendingSplice_be791 = __optional_storage_base<
    MaglevReducer_PendingSplice<MaglevRangeVerificationProcessor>,
    __Cr___optional_destruct_base_85709<MaglevReducer_PendingSplice<MaglevRangeVerificationProcessor>>,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_storage_base_PendingSplice_a836c = __optional_storage_base<
    MaglevReducer_PendingSplice<RecomputeKnownNodeAspectsProcessor>,
    __Cr___optional_destruct_base_85709<MaglevReducer_PendingSplice<RecomputeKnownNodeAspectsProcessor>>,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_storage_base_PendingSplice_fd705 = __optional_storage_base<
    MaglevReducer_PendingSplice<TruncationProcessor>,
    __Cr___optional_destruct_base_85709<MaglevReducer_PendingSplice<TruncationProcessor>>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_MapInference_MaglevGraphBuilder = __optional_storage_base<
    MapInference<MaglevGraphBuilder>,
    __Cr___optional_destruct_base_48189<MapInference<MaglevGraphBuilder>>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_4eeb = __optional_storage_base<
    *mut MergePointInterpreterFrameState,
    __Cr___optional_destruct_base_48189<*mut MergePointInterpreterFrameState>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_OpProperties =
    __optional_storage_base<OpProperties, __Cr___optional_destruct_base_48189<OpProperties>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_Range = __optional_storage_base<Range, __Cr___optional_destruct_base_48189<Range>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_Label = __optional_storage_base<
    SubgraphBase_Label<MaglevGraphBuilder_MaglevSubGraphBuilder, MaglevGraphBuilder>,
    __optional_destruct_base_Label_0,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_storage_base_Variable_cf16b = __optional_storage_base<
    SubgraphBase_Variable<MaglevGraphBuilder_MaglevSubGraphBuilder, MaglevGraphBuilder>,
    __Cr___optional_destruct_base_Variable_1_07508,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_ValueNode_ptr =
    __optional_storage_base<*mut ValueNode, __Cr___optional_destruct_base_48189<*mut ValueNode>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_VirtualObject_ptr =
    __optional_storage_base<*mut VirtualObject, __Cr___optional_destruct_base_48189<*mut VirtualObject>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_storage_base_InterpreterThread_c42cc = __optional_storage_base<
    NfaInterpreter_InterpreterThread<u8>,
    __Cr___optional_destruct_base_48189<NfaInterpreter_InterpreterThread<u8>>,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_storage_base_LookaroundInfo_33cfb = __optional_storage_base<
    NfaInterpreter_LookaroundInfo<u8>,
    __Cr___optional_destruct_base_48189<NfaInterpreter_LookaroundInfo<u8>>,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_storage_base_InterpreterThread_cefc9 = __optional_storage_base<
    NfaInterpreter_InterpreterThread<u16>,
    __Cr___optional_destruct_base_48189<NfaInterpreter_InterpreterThread<u16>>,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_storage_base_LookaroundInfo_48d8d = __optional_storage_base<
    NfaInterpreter_LookaroundInfo<u16>,
    __Cr___optional_destruct_base_48189<NfaInterpreter_LookaroundInfo<u16>>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_EmitResult =
    __optional_storage_base<EmitResult, __Cr___optional_destruct_base_48189<EmitResult>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_FakeH1 = __optional_storage_base<FakeH1, __Cr___optional_destruct_base_48189<FakeH1>>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_FakeH2 = __optional_storage_base<FakeH2, __Cr___optional_destruct_base_48189<FakeH2>>;

#[cfg(feature = "torque_base")]
pub type __optional_storage_base_AnnotationParameter =
    __optional_storage_base<AnnotationParameter, __Cr___optional_destruct_base_85709<AnnotationParameter>>;

#[cfg(feature = "torque_base")]
pub type __optional_storage_base_Binding_LocalLabel_ptr =
    __optional_storage_base<*mut Binding<LocalLabel>, __Cr___optional_destruct_base_48189<*mut Binding<LocalLabel>>>;

#[cfg(feature = "torque_base")]
pub type __optional_storage_base_Binding_LocalLabel =
    __optional_storage_base<Binding<LocalLabel>, __Cr___optional_destruct_base_85709<Binding<LocalLabel>>>;

#[cfg(feature = "torque_base")]
pub type __optional_storage_base_Binding_LocalValue_ptr =
    __optional_storage_base<*mut Binding<LocalValue>, __Cr___optional_destruct_base_48189<*mut Binding<LocalValue>>>;

#[cfg(feature = "torque_base")]
pub type __optional_storage_base_BitField =
    __optional_storage_base<BitField, __Cr___optional_destruct_base_85709<BitField>>;

#[cfg(feature = "torque_base")]
pub type __Cr___optional_storage_base_Block_ptr_6f117 = __optional_storage_base<
    *mut crate::src::torque::cfg::Block,
    __Cr___optional_destruct_base_48189<*mut crate::src::torque::cfg::Block>,
>;

#[cfg(feature = "torque_base")]
pub type __optional_storage_base_Builtin_ptr =
    __optional_storage_base<*mut Builtin, __Cr___optional_destruct_base_48189<*mut Builtin>>;

#[cfg(feature = "torque_base")]
pub type __optional_storage_base_Callable_ptr =
    __optional_storage_base<*mut Callable, __Cr___optional_destruct_base_48189<*mut Callable>>;

#[cfg(feature = "torque_base")]
pub type __optional_storage_base_CfgAssembler =
    __optional_storage_base<CfgAssembler, __Cr___optional_destruct_base_85709<CfgAssembler>>;

#[cfg(feature = "torque_base")]
pub type __optional_storage_base_ClassBody_ptr =
    __optional_storage_base<*mut ClassBody, __Cr___optional_destruct_base_48189<*mut ClassBody>>;

#[cfg(feature = "torque_base")]
pub type __optional_storage_base_ClassFieldIndexInfo =
    __optional_storage_base<ClassFieldIndexInfo, __Cr___optional_destruct_base_48189<ClassFieldIndexInfo>>;

#[cfg(feature = "torque_base")]
pub type __optional_storage_base_DefinitionLocation =
    __optional_storage_base<DefinitionLocation, __Cr___optional_destruct_base_48189<DefinitionLocation>>;

#[cfg(feature = "torque_base")]
pub type __optional_storage_base_Expression_ptr =
    __optional_storage_base<*mut Expression, __Cr___optional_destruct_base_48189<*mut Expression>>;

#[cfg(feature = "torque_base")]
pub type __optional_storage_base_GenericType_ptr =
    __optional_storage_base<*mut GenericType, __Cr___optional_destruct_base_48189<*mut GenericType>>;

#[cfg(feature = "torque_base")]
pub type __optional_storage_base_Identifier_ptr =
    __optional_storage_base<*mut Identifier, __Cr___optional_destruct_base_48189<*mut Identifier>>;

#[cfg(feature = "torque_base")]
pub type __optional_storage_base_ImplicitParameters =
    __optional_storage_base<ImplicitParameters, __Cr___optional_destruct_base_85709<ImplicitParameters>>;

#[cfg(feature = "torque_base")]
pub type __optional_storage_base_LocationReference =
    __optional_storage_base<LocationReference, __Cr___optional_destruct_base_85709<LocationReference>>;

#[cfg(feature = "torque_base")]
pub type __optional_storage_base_NameAndType =
    __optional_storage_base<NameAndType, __Cr___optional_destruct_base_85709<NameAndType>>;

#[cfg(feature = "torque_base")]
pub type __optional_storage_base_ParseResult =
    __optional_storage_base<ParseResult, __Cr___optional_destruct_base_85709<ParseResult>>;

#[cfg(feature = "torque_base")]
pub type __optional_storage_base_SourceFileMap =
    __optional_storage_base<SourceFileMap, __Cr___optional_destruct_base_85709<SourceFileMap>>;

#[cfg(feature = "torque_base")]
pub type __optional_storage_base_SourceId =
    __optional_storage_base<SourceId, __Cr___optional_destruct_base_48189<SourceId>>;

#[cfg(feature = "torque_base")]
pub type __optional_storage_base_SourcePosition =
    __optional_storage_base<SourcePosition, __Cr___optional_destruct_base_48189<SourcePosition>>;

#[cfg(feature = "torque_base")]
pub type __optional_storage_base_SpecializationKey_GenericType = __optional_storage_base<
    SpecializationKey<GenericType>,
    __Cr___optional_destruct_base_85709<SpecializationKey<GenericType>>,
>;

#[cfg(feature = "torque_base")]
pub type __optional_storage_base_Stack_const_Type_ptr = __optional_storage_base<
    Stack<*const crate::src::torque::types::Type>,
    __Cr___optional_destruct_base_85709<Stack<*const crate::src::torque::types::Type>>,
>;

#[cfg(feature = "torque_base")]
impl<T: Copy> __optional_storage_base<Stack<T>, __Cr___optional_destruct_base_85709<Stack<T>>> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_6b375(p1: in_place_t, p2: *mut Stack<T>) -> Self {
        Self {
            base: __Cr___optional_destruct_base_85709::<Stack<T>>::__Cr_new_in_place_t_T_96_20243(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_8c5d1(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<Stack<T>>::__Cr_dtor_71f3d(
            this as *mut __Cr___optional_destruct_base_85709<Stack<T>>,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_T_163_6fe81(this: *mut Self, __args: *const Stack<T>)
    where
        __exception_guard_exceptions<vector___destroy_vector<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>>:
            rt::Destroy,
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        __Cr___construct_at_T_T_43_911bf::<T>(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __Cr___construct_T_163_7e2a3(this: *mut Self, __args: *mut Stack<T>) {
        __Cr___construct_at_T_T_43_85fed::<T>(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

#[cfg(feature = "torque_base")]
pub type __optional_storage_base_Stack_string =
    __optional_storage_base<Stack<string>, __Cr___optional_destruct_base_85709<Stack<string>>>;

#[cfg(feature = "torque_base")]
pub type __optional_storage_base_Stack_DefinitionLocation =
    __optional_storage_base<Stack<DefinitionLocation>, __Cr___optional_destruct_base_85709<Stack<DefinitionLocation>>>;

#[cfg(feature = "torque_base")]
pub type __optional_storage_base_StackRange =
    __optional_storage_base<StackRange, __Cr___optional_destruct_base_48189<StackRange>>;

#[cfg(feature = "torque_base")]
pub type __optional_storage_base_Statement_ptr =
    __optional_storage_base<*mut Statement, __Cr___optional_destruct_base_48189<*mut Statement>>;

#[cfg(feature = "torque_base")]
pub type __optional_storage_base_Symbol_ptr =
    __optional_storage_base<*mut Symbol, __Cr___optional_destruct_base_48189<*mut Symbol>>;

#[cfg(feature = "torque_base")]
pub type __optional_storage_base_TorqueMessage =
    __optional_storage_base<TorqueMessage, __Cr___optional_destruct_base_85709<TorqueMessage>>;

#[cfg(feature = "torque_base")]
pub type __optional_storage_base_TypeDeclaration_ptr =
    __optional_storage_base<*mut TypeDeclaration, __Cr___optional_destruct_base_48189<*mut TypeDeclaration>>;

#[cfg(feature = "torque_base")]
pub type __optional_storage_base_TypeExpression_ptr =
    __optional_storage_base<*mut TypeExpression, __Cr___optional_destruct_base_48189<*mut TypeExpression>>;

#[cfg(feature = "torque_base")]
pub type __optional_storage_base_VarDeclarationStatement_ptr = __optional_storage_base<
    *mut VarDeclarationStatement,
    __Cr___optional_destruct_base_48189<*mut VarDeclarationStatement>,
>;

#[cfg(feature = "torque_base")]
pub type __optional_storage_base_VisitResult =
    __optional_storage_base<VisitResult, __Cr___optional_destruct_base_85709<VisitResult>>;

#[cfg(feature = "torque_base")]
pub type __optional_storage_base_IncludeGuardScope =
    __optional_storage_base<IncludeGuardScope, __Cr___optional_destruct_base_85709<IncludeGuardScope>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_CompileLazyTimingScope =
    __optional_storage_base<CompileLazyTimingScope, __Cr___optional_destruct_base_85709<CompileLazyTimingScope>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_OolTrapLabel = __optional_storage_base<
    LiftoffCompiler_OolTrapLabel,
    __Cr___optional_destruct_base_48189<LiftoffCompiler_OolTrapLabel>,
>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_TraceFunctionExit = __optional_storage_base<
    LiftoffCompiler_TraceFunctionExit,
    __Cr___optional_destruct_base_85709<LiftoffCompiler_TraceFunctionExit>,
>;

#[cfg(feature = "unittests")]
pub type __optional_storage_base_CodeSpaceWriteScope =
    __optional_storage_base<CodeSpaceWriteScope, __Cr___optional_destruct_base_85709<CodeSpaceWriteScope>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_CompilationEnv =
    __optional_storage_base<CompilationEnv, __Cr___optional_destruct_base_85709<CompilationEnv>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_CompilationPriority =
    __optional_storage_base<CompilationPriority, __Cr___optional_destruct_base_48189<CompilationPriority>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_FreezeCacheState =
    __optional_storage_base<FreezeCacheState, __Cr___optional_destruct_base_48189<FreezeCacheState>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_LiftoffRegister =
    __optional_storage_base<LiftoffRegister, __Cr___optional_destruct_base_48189<LiftoffRegister>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_ModuleTypeIndex =
    __optional_storage_base<ModuleTypeIndex, __Cr___optional_destruct_base_48189<ModuleTypeIndex>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_ModuleWireBytes =
    __optional_storage_base<ModuleWireBytes, __Cr___optional_destruct_base_48189<ModuleWireBytes>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_ValueType =
    __optional_storage_base<ValueType, __Cr___optional_destruct_base_48189<ValueType>>;

#[cfg(feature = "testing")]
pub type __optional_storage_base_WasmCompilationResult =
    __optional_storage_base<WasmCompilationResult, __Cr___optional_destruct_base_85709<WasmCompilationResult>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_WasmCompilationUnit =
    __optional_storage_base<WasmCompilationUnit, __Cr___optional_destruct_base_48189<WasmCompilationUnit>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_WasmInitExpr =
    __optional_storage_base<WasmInitExpr, __Cr___optional_destruct_base_48189<WasmInitExpr>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_GeneratorRecursionScope = __optional_storage_base<
    BodyGen_GeneratorRecursionScope,
    __Cr___optional_destruct_base_85709<BodyGen_GeneratorRecursionScope>,
>;

#[cfg(feature = "testing")]
pub type __optional_storage_base_ExecutionResult =
    __optional_storage_base<ExecutionResult, __Cr___optional_destruct_base_85709<ExecutionResult>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_WasmModuleDecoded =
    __optional_storage_base<WasmModuleDecoded, __Cr___optional_destruct_base_48189<WasmModuleDecoded>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_String16 =
    __optional_storage_base<String16, __Cr___optional_destruct_base_85709<String16>>;

#[cfg(feature = "v8")]
pub type __optional_storage_base_Binary = __optional_storage_base<Binary, __Cr___optional_destruct_base_85709<Binary>>;

pub type __optional_storage_base_void_ptr =
    __optional_storage_base<*mut rt::c_void, __Cr___optional_destruct_base_48189<*mut rt::c_void>>;

#[cfg(feature = "v8")]
impl<_Args1: Copy, T: Copy>
    __optional_storage_base<
        __Cr_variant_38731<_Args1, T, __variant_detail___union_39f7b<0, _Args1, T, 1, 2>>,
        __Cr___optional_destruct_base_48189<
            __Cr_variant_38731<_Args1, T, __variant_detail___union_39f7b<0, _Args1, T, 1, 2>>,
        >,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __construct_in_place_index_t_0_ref_T_163(
        this: *mut Self,
        __args: in_place_index_t<0>,
        __args_2: _Args1,
    ) {
        __Cr___construct_at_T_in_place_index_t_0_ref_T_43_3edb1::<_Args1, T>(
            &raw mut (*this).base.__val_,
            __args,
            __args_2,
        );
        (*this).base.__engaged_ = true;
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, _Args1: Copy>
    __optional_storage_base<
        __Cr_variant_38731<T, _Args1, __variant_detail___union_39f7b<0, T, _Args1, 1, 2>>,
        __Cr___optional_destruct_base_48189<
            __Cr_variant_38731<T, _Args1, __variant_detail___union_39f7b<0, T, _Args1, 1, 2>>,
        >,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __construct_in_place_index_t_1_ref_T_163(
        this: *mut Self,
        __args: in_place_index_t<1>,
        __args_2: _Args1,
    ) {
        __Cr___construct_at_T_in_place_index_t_1_ref_T_43_a61c3::<T, _Args1>(
            &raw mut (*this).base.__val_,
            __args,
            __args_2,
        );
        (*this).base.__engaged_ = true;
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    __optional_storage_base<
        __Cr_variant_f03ad<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___copy_assignment_c92f9<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_3951b<
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                    >,
                    __variant_detail___base_0c6d9<
                        1,
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_d70fb<
                            0,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_c1de9<
                                1,
                                list_ff33,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_8360d<
                                    2,
                                    list_tuple_i8,
                                    __Cr_vector_a38e9<T, allocator<T>>,
                                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                                >,
                            >,
                        >,
                    >,
                >,
            >,
        >,
        __Cr___optional_destruct_base_85709<
            __Cr_variant_f03ad<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___copy_assignment_c92f9<
                    __variant_detail___traits_3951b<
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                    >,
                    __variant_detail___copy_constructor_f4995<
                        __variant_detail___traits_3951b<
                            ElementOfImplCorpusType,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                        >,
                        __variant_detail___base_0c6d9<
                            1,
                            ElementOfImplCorpusType,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_d70fb<
                                0,
                                list_ff33,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_c1de9<
                                    1,
                                    list_ff33,
                                    list_tuple_i8,
                                    __Cr_vector_a38e9<T, allocator<T>>,
                                    __variant_detail___union_8360d<
                                        2,
                                        list_tuple_i8,
                                        __Cr_vector_a38e9<T, allocator<T>>,
                                        __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                                    >,
                                >,
                            >,
                        >,
                    >,
                >,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn __construct_in_place_index_t_0_ref_ElementOfImplCorpusType_(
        this: *mut Self,
        __args: in_place_index_t<0>,
        __args_2: ElementOfImplCorpusType,
    ) {
        __Cr___construct_at_T_in_place_index_t_0_ref_ElementOfImplCorpusTyp_dbdbd::<T>(
            &raw mut (*this).base.__val_,
            __args,
            __args_2,
        );
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_in_place_index_t_1_ref_list_ff33_ref_163(
        this: *mut Self,
        __args: in_place_index_t<1>,
        __args_2: *mut list_ff33,
    ) {
        __Cr___construct_at_T_in_place_index_t_1_ref_list_ff33_ref_43_e9a9d::<T>(
            &raw mut (*this).base.__val_,
            __args,
            __args_2,
        );
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_in_place_index_t_2_ref(
        this: *mut Self,
        __args: in_place_index_t<2>,
        __args_2: *mut list_tuple_i8,
    ) {
        __Cr___construct_at_T_in_place_index_t_2_ref_list_tuple_i8_ref_43_4c245::<T>(
            &raw mut (*this).base.__val_,
            __args,
            __args_2,
        );
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_in_place_index_t_3_ref(
        this: *mut Self,
        __args: in_place_index_t<3>,
        __args_2: *mut __Cr_vector_a38e9<T, allocator<T>>,
    ) {
        __Cr___construct_at_T_in_place_index_t_3_ref_T_43_71765::<T>(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

#[cfg(feature = "v8")]
impl __optional_storage_base_MicrotasksScope {
    #[inline]
    pub unsafe fn __construct_Isolate_ptr_ref_MicrotaskQueue_ptr_ref_Type_ref(
        this: *mut Self,
        __args: *mut crate::include::v8_isolate::Isolate,
        __args_2: *mut MicrotaskQueue,
        __args_3: MicrotasksScope_Type,
    ) {
        __construct_at_MicrotasksScope_ptr(&raw mut (*this).base.__val_, __args, __args_2, __args_3);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_MutexGuard {
    #[inline]
    pub unsafe fn __construct_Mutex_ptr_ref(this: *mut Self, __args: *mut Mutex) {
        __construct_at_MutexGuard_ptr(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

#[cfg(feature = "v8")]
impl __optional_storage_base_MainAllocator {
    #[inline]
    pub unsafe fn __construct_Heap_ptr_ref_T_InGCTag_ref_163<T: Copy>(
        this: *mut Self,
        __args: *mut Heap,
        __args_2: *mut T,
        __args_3: MainAllocator_InGCTag,
    ) {
        __construct_at_MainAllocator_ptr_Heap_ptr_ref_T_InGCTag_ref_43::<T>(
            &raw mut (*this).base.__val_,
            __args,
            __args_2,
            __args_3,
        );
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_LocalHeap_ptr_ref_T_StrongAlias_IsNewGeneration<T: Copy>(
        this: *mut Self,
        __args: *mut LocalHeap,
        __args_2: *mut T,
        __args_3: StrongAlias<IsNewGenerationTag, bool>,
    ) {
        __construct_at_MainAllocator_ptr_LocalHeap_ptr_ref_T_StrongAli::<T>(
            &raw mut (*this).base.__val_,
            __args,
            __args_2,
            __args_3,
        );
        (*this).base.__engaged_ = true;
    }
}

#[cfg(feature = "unittests")]
impl __optional_storage_base_PersistentHandlesScope {
    #[inline]
    pub unsafe fn __Cr___construct_Isolate_ptr_ref_163_e3639(this: *mut Self, __args: *mut Isolate) {
        __construct_at_PersistentHandlesScope_ptr(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    __optional_storage_base<RecyclingZoneAllocator<T>, __Cr___optional_destruct_base_48189<RecyclingZoneAllocator<T>>>
{
    #[inline]
    pub unsafe fn __construct_Zone_ptr_ref_163(this: *mut Self, __args: *mut Zone) {
        __construct_at_Zone_ptr_ref::<T>(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

#[cfg(feature = "v8")]
impl __optional_storage_base_RwxMemoryWriteScope {
    #[inline]
    pub unsafe fn __construct_i8_array_ref_163<const N: usize>(this: *mut Self, __args: *const [i8; N]) {
        __construct_at_RwxMemoryWriteScope_ptr::<N>(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

#[cfg(feature = "v8")]
impl __optional_storage_base_UnparkedScope {
    #[inline]
    pub unsafe fn __construct_LocalHeap_ptr_ref_163(this: *mut Self, __args: *mut LocalHeap) {
        __construct_at_UnparkedScope_ptr(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __optional_storage_base<ZoneList<T>, __Cr___optional_destruct_base_48189<ZoneList<T>>> {
    #[inline]
    pub unsafe fn __construct_i32_ref(this: *mut Self, __args: i32, __args_2: *mut Zone) {
        __construct_at_T_i32_ref_Zone_ptr_ref_43::<T>(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

#[cfg(feature = "v8")]
impl __optional_storage_base_Label {
    #[inline]
    pub unsafe fn __construct_MaglevSubGraphBuilder_ptr_ref_i32_ref_163(
        this: *mut Self,
        __args: *mut MaglevGraphBuilder_MaglevSubGraphBuilder,
        __args_2: i32,
    ) {
        __Cr___construct_at_Label_ptr_MaglevSubGraphBuilder_ptr_ref_i32_ref_c55db(
            &raw mut (*this).base.__val_,
            __args,
            __args_2,
        );
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_MaglevSubGraphBuilder_ptr_ref_i32_ref_initializ(
        this: *mut Self,
        __args: *mut MaglevGraphBuilder_MaglevSubGraphBuilder,
        __args_2: i32,
        __args_3: std__initializer_list_Variable_ptr_efc17,
    ) {
        __Cr___construct_at_Label_ptr_MaglevSubGraphBuilder_ptr_ref_i32_ref_31b2b(
            &raw mut (*this).base.__val_,
            __args,
            __args_2,
            __args_3,
        );
        (*this).base.__engaged_ = true;
    }
}

impl<T: Copy, U: Copy> __optional_storage_base<pair<T, U>, __Cr___optional_destruct_base_48189<pair<T, U>>> {
    #[inline]
    pub unsafe fn __Cr___assign_from_T_176_6de11(
        this: *mut Self,
        __opt: *mut __Cr___optional_move_assign_base_a32dd<
            pair<T, U>,
            __Cr___optional_move_base_2a4f5<pair<T, U>, __Cr___optional_copy_base_def05<pair<T, U>>>,
        >,
    ) {
        if (*this).base.__engaged_ == Self::__Cr_has_value_const_8f61d(__opt as *const Self) {
            if (*this).base.__engaged_ {
                pair::<T, U>::__Cr_op_assign_T_a1b69(
                    &raw mut (*this).base.__val_,
                    Self::__Cr___get_cdaef(__opt as *mut Self),
                );
            }
        } else if (*this).base.__engaged_ {
            __Cr___optional_destruct_base_48189::<pair<T, U>>::reset(
                this as *mut __Cr___optional_destruct_base_48189<pair<T, U>>,
            );
        } else {
            Self::__Cr___construct_T_163_bb325(this, *Self::__Cr___get_cdaef(__opt as *mut Self));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___optional_copy_base_def05<_Tp> {
    pub base: __optional_storage_base<_Tp, __Cr___optional_destruct_base_48189<_Tp>>,
}

impl<_Tp: Copy> __Cr___optional_copy_base_def05<_Tp> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_80801(p1: in_place_t, p2: _Tp) -> Self {
        Self {
            base: __optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr_new_in_place_t_T_38d71(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_c4827() -> Self {
        Self { base: __optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr_new_fc631() }
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_T_55be5(this: *mut Self, p1: *mut Self) -> *mut Self {
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr_op_assign_T_f2d1d(
            this as *mut __optional_storage_base<_Tp, __Cr___optional_destruct_base_48189<_Tp>>,
            p1 as *mut __optional_storage_base<_Tp, __Cr___optional_destruct_base_48189<_Tp>>,
        );
        this
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr_ctor_39523(
            this as *mut __optional_storage_base<_Tp, __Cr___optional_destruct_base_48189<_Tp>>,
        );
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_T_8243f(this: *mut Self, p1: *const Self) -> *mut Self {
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr_op_assign_T_1309d(
            this as *mut __optional_storage_base<_Tp, __Cr___optional_destruct_base_48189<_Tp>>,
            p1 as *const __optional_storage_base<_Tp, __Cr___optional_destruct_base_48189<_Tp>>,
        );
        this
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_e2a03(p1: in_place_t, p2: *const _Tp) -> Self {
        Self {
            base: __optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr_new_in_place_t_T_68015(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_c0b7d(p1: in_place_t, p2: *mut _Tp) -> Self {
        Self {
            base: __optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr_new_in_place_t_T_d5a73(
                p1, p2,
            ),
        }
    }
}

impl __Cr___optional_copy_base_def05<i32> {
    #[inline]
    pub unsafe fn __Cr_new_7aca9() -> Self { Self { base: __Cr___optional_storage_base_Type_ba89e::__Cr_new_16385() } }
}

impl __Cr___optional_copy_base_def05<i8> {
    #[inline]
    pub unsafe fn __Cr_new_0ddf3() -> Self { Self { base: __optional_storage_base_i8::__Cr_new_05f11() } }
}

impl<T: Copy> __Cr___optional_copy_base_def05<*const T> {
    #[inline]
    pub unsafe fn __Cr_new_ced2f() -> Self {
        Self {
            base: __optional_storage_base::<*const T, __Cr___optional_destruct_base_48189<*const T>>::__Cr_new_d70cb(),
        }
    }
}

impl<T: Copy> __Cr___optional_copy_base_def05<*mut T> {
    #[inline]
    pub unsafe fn __Cr_new_a7e81() -> Self {
        Self { base: __optional_storage_base::<*mut T, __Cr___optional_destruct_base_48189<*mut T>>::__Cr_new_d18f7() }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_54ccd<U: Copy>(p1: in_place_t, p2: *mut U) -> Self {
        Self { base: __optional_storage_base::<*mut T, __Cr___optional_destruct_base_48189<*mut T>>::__Cr_new_in_place_t_T_4e3d7::<U>(p1, p2) }
    }
}

impl __Cr___optional_copy_base_def05<u8> {
    #[inline]
    pub unsafe fn __Cr_new_092d5() -> Self { Self { base: __optional_storage_base_CollectionType::__Cr_new_2bc51() } }
}

impl __Cr___optional_copy_base_def05<usize> {
    #[inline]
    pub unsafe fn __Cr_new_39eeb() -> Self {
        Self { base: __optional_storage_base_ElementOfImplCorpusType::__Cr_new_2e8d1() }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_i32_ref_f8f7b(p1: in_place_t, p2: i32) -> Self {
        Self { base: __optional_storage_base_ElementOfImplCorpusType::__Cr_new_in_place_t_i32_ref_826bd(p1, p2) }
    }
}

pub type __optional_copy_base_array_i32_4_1 = __Cr___optional_copy_base_def05<__Cr_array_b7f31<i32, 4>>;

pub type __optional_copy_base_array_u8_16_1 = __Cr___optional_copy_base_def05<__Cr_array_b7f31<u8, 16>>;

pub type __optional_copy_base_pair_i32_i32_1 = __Cr___optional_copy_base_def05<pair<i32, i32>>;

pub type __optional_copy_base_pair_u32_u32_1 = __Cr___optional_copy_base_def05<pair<u32, u32>>;

pub type __optional_copy_base_pair_usize_usize_1 = __Cr___optional_copy_base_def05<pair<usize, usize>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_19c8 = __Cr___optional_copy_base_def05<pair<MaybeObjectHandle, MaybeObjectHandle>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_pair_ContextRef_usize_1 = __Cr___optional_copy_base_def05<pair<ContextRef, usize>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_pair_Node_ptr_u32_1 = __Cr___optional_copy_base_def05<pair<*mut Node, u32>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_pair_Node_ptr_usize_1 = __Cr___optional_copy_base_def05<pair<*mut Node, usize>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_pair_UseInterval_UseInterval_1 =
    __Cr___optional_copy_base_def05<pair<UseInterval, UseInterval>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_pair_ModuleTypeIndex_u32_1 = __Cr___optional_copy_base_def05<pair<ModuleTypeIndex, u32>>;

pub type __optional_copy_base_string_view_1 = __Cr___optional_copy_base_def05<basic_string_view<i8, char_traits_i8>>;

impl __optional_copy_base_string_view_1 {
    #[inline]
    pub unsafe fn new_in_place_t_i8_array_ref<const N: usize>(p1: in_place_t, p2: *const [i8; N]) -> Self {
        Self { base: __optional_storage_base_string_view::__Cr_new_in_place_t_i8_array_ref_a97c7::<N>(p1, p2) }
    }
}

pub type __optional_copy_base_405f = __Cr___optional_copy_base_def05<__Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_a83e =
    __Cr___optional_copy_base_def05<__Cr_tuple_273e7<u8, ElementOfImplCorpusType, __tuple_impl_2842>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_tuple_V_Map_1 = __Cr___optional_copy_base_def05<__Cr_tuple_39ed7<V<Map>>>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_5008 = __Cr___optional_copy_base_def05<
    __Cr_variant_38731<ElementOfImplCorpusType, i32, __union_0_0_ElementOfImplCorpusType_i32>,
>;

#[cfg(feature = "v8")]
impl __Cr___optional_copy_base_def05<temporal_rs_ArithmeticOverflow> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Value_ref_27f03(p1: in_place_t, p2: ArithmeticOverflow_Value) -> Self {
        Self { base: __optional_storage_base_ArithmeticOverflow::__Cr_new_in_place_t_Value_ref_4f971(p1, p2) }
    }
}

impl __Cr___optional_copy_base_def05<u32> {
    #[inline]
    pub unsafe fn __Cr_new_f6451() -> Self { Self { base: __optional_storage_base_Value::__Cr_new_cf1e1() } }
}

impl __Cr___optional_copy_base_def05<u16> {
    #[inline]
    pub unsafe fn __Cr_new_5c0bf() -> Self { Self { base: __optional_storage_base_u16::__Cr_new_e845f() } }
}

pub type __optional_copy_base_Flags_Flag_u32_1 = __Cr___optional_copy_base_def05<Flags<u32, u32>>;

pub type __optional_copy_base_Flags_1 = __Cr___optional_copy_base_def05<Flags<i32, i32>>;

impl __Cr___optional_copy_base_def05<MemoryRegion> {
    #[inline]
    pub unsafe fn ctor_in_place_t(this: *mut Self, p1: in_place_t, p2: *mut MemoryRegion) {
        __Cr___optional_storage_base_MemoryRegion_42da5::ctor_in_place_t_MemoryRegion_ref(
            this as *mut __Cr___optional_storage_base_MemoryRegion_42da5,
            p1,
            p2,
        );
    }
}

#[cfg(feature = "v8")]
pub type __optional_copy_base_JSDispatchHandle_1 =
    __Cr___optional_copy_base_def05<StrongAlias<JSDispatchHandleAliasTag, u32>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_ResizableFlag_1 = __Cr___optional_copy_base_def05<StrongAlias<ResizableFlagTag, bool>>;

#[cfg(feature = "v8")]
impl __Cr___optional_copy_base_def05<Handle<Object>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_f4cb5<T: Copy>(p1: in_place_t, p2: Handle<T>) -> Self {
        Self { base: __optional_storage_base_Handle_Object::__Cr_new_in_place_t_T_fdbfd::<T>(p1, p2) }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __Cr___optional_copy_base_def05<MaybeDirectHandle<T>> {
    #[inline]
    pub unsafe fn new_in_place_t_NullMaybeType_ref(p1: in_place_t, p2: NullMaybeType) -> Self {
        Self {
            base: __optional_storage_base::<
                MaybeDirectHandle<T>,
                __Cr___optional_destruct_base_48189<MaybeDirectHandle<T>>,
            >::new_in_place_t_NullMaybeType_ref(p1, p2),
        }
    }
}

#[cfg(feature = "v8")]
pub type __optional_copy_base_AllowHandleDereference_1 =
    __Cr___optional_copy_base_def05<internal_PerThreadAssertScopeEmpty_b2a27<true, 4>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_copy_base_FreelistHead_1_37c96 =
    __Cr___optional_copy_base_def05<SegmentedTable_FreelistHead<CppHeapPointerTableEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_copy_base_FreelistHead_1_57a50 =
    __Cr___optional_copy_base_def05<SegmentedTable_FreelistHead<ExternalPointerTableEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_copy_base_FreelistHead_1_6d702 =
    __Cr___optional_copy_base_def05<SegmentedTable_FreelistHead<JSDispatchEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_copy_base_FreelistHead_1_42b8c =
    __Cr___optional_copy_base_def05<SegmentedTable_FreelistHead<TrustedPointerTableEntry, 67108864>>;

#[cfg(feature = "v8")]
impl<T: Copy> __Cr___optional_copy_base_def05<TNode<T>> {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_d1ed5<U: Copy>(p1: in_place_t, p2: TNode<U>) -> Self {
        Self { base: __optional_storage_base::<TNode<T>, __Cr___optional_destruct_base_48189<TNode<T>>>::__Cr_new_in_place_t_T_7e68f::<U>(p1, p2) }
    }
}

#[cfg(feature = "v8")]
impl __Cr___optional_copy_base_def05<TNode<JSReceiver>> {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_7830f<T: Copy>(
        p1: in_place_t,
        p2: *mut CodeAssembler_CheckedNode<T, true, false>,
    ) -> Self {
        Self { base: __optional_storage_base_TNode_JSReceiver::__Cr_new_in_place_t_T_f4dc5::<T>(p1, p2) }
    }
}

#[cfg(feature = "v8")]
pub type __optional_copy_base_Tagged_Code_1 =
    __Cr___optional_copy_base_def05<internal_Tagged_c3d49<Code, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_Tagged_ConsString_1 =
    __Cr___optional_copy_base_def05<internal_Tagged_c3d49<ConsString, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_Tagged_DebugInfo_1 =
    __Cr___optional_copy_base_def05<internal_Tagged_c3d49<DebugInfo, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_Tagged_GcSafeCode_1 =
    __Cr___optional_copy_base_def05<internal_Tagged_c3d49<GcSafeCode, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_Tagged_InstructionStream_1 =
    __Cr___optional_copy_base_def05<internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_Tagged_JSFunction_1 =
    __Cr___optional_copy_base_def05<internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_Tagged_NativeContext_1 =
    __Cr___optional_copy_base_def05<internal_Tagged_c3d49<NativeContext, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_Tagged_PropertyCell_1 =
    __Cr___optional_copy_base_def05<internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_Tagged_Script_1 =
    __Cr___optional_copy_base_def05<internal_Tagged_c3d49<Script, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_1fd9 =
    __Cr___optional_copy_base_def05<internal_Tagged_351e1<Union_Smi_b316, Tagged_Object>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_copy_base_KnownCondition_1_63823 = __Cr___optional_copy_base_def05<
    BranchEliminationReducer_KnownCondition<EmitProjectionReducer<ValueNumberingReducer_dc90>>,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_copy_base_KnownCondition_1_e5dfe = __Cr___optional_copy_base_def05<
    BranchEliminationReducer_KnownCondition<EmitProjectionReducer<ValueNumberingReducer_eec5>>,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_copy_base_KnownCondition_1_c751b = __Cr___optional_copy_base_def05<
    BranchEliminationReducer_KnownCondition<turboshaft_LateLoadEliminationReducer_5058f<WasmCodeCoverageReducer_4963>>,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_copy_base_KnownCondition_1_747dc = __Cr___optional_copy_base_def05<
    BranchEliminationReducer_KnownCondition<MachineOptimizationReducer<EmitProjectionReducer_2ea3>>,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_copy_base_Snapshot_1_53713 =
    __Cr___optional_copy_base_def05<SnapshotTable_Snapshot<OpIndex, VariableData>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_copy_base_Snapshot_1_3d12d =
    __Cr___optional_copy_base_def05<SnapshotTable_Snapshot<StoreObservability, MaybeRedundantStoresKeyData>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_copy_base_Snapshot_1_55906 =
    __Cr___optional_copy_base_def05<SnapshotTable_Snapshot<Type, NoKeyData>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_copy_base_Variable_1_3b0d6 = __Cr___optional_copy_base_def05<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
>;

#[cfg(feature = "v8")]
impl __Cr___optional_copy_base_def05<Type> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_f655d<const N: usize>(p1: in_place_t, p2: *mut WordType<N>) -> Self {
        Self { base: __Cr___optional_storage_base_Type_34614::__Cr_new_in_place_t_T_31943::<N>(p1, p2) }
    }
}

#[cfg(feature = "v8")]
pub type __optional_copy_base_V_Word32_1 = __Cr___optional_copy_base_def05<V<WordWithBits<32>>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_copy_base_Variable_1_11e0d = __Cr___optional_copy_base_def05<
    SubgraphBase_Variable<MaglevGraphBuilder_MaglevSubGraphBuilder, MaglevGraphBuilder>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___optional_copy_base_8e90d<_Tp, T> {
    pub base: __optional_storage_base<_Tp, T>,
    pub _of: std::marker::PhantomData<_Tp>,
}

pub type __optional_copy_base_Cord_0 = __Cr___optional_copy_base_8e90d<Cord, __Cr___optional_destruct_base_85709<Cord>>;

impl __optional_copy_base_Cord_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t_Cord_ref(this: *mut Self, p1: in_place_t, p2: *mut Cord) {
        __optional_storage_base_Cord::ctor_in_place_t_Cord_ref(this as *mut __optional_storage_base_Cord, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_9ac39(this: *mut Self) {
        __optional_storage_base_Cord::__Cr_dtor_8f3a0(this as *mut __optional_storage_base_Cord);
    }
}

#[cfg(feature = "unittests")]
pub type __optional_copy_base_89ba = __Cr___optional_copy_base_8e90d<
    flat_hash_map_string_string_e516,
    __Cr___optional_destruct_base_85709<flat_hash_map_string_string_e516>,
>;

pub type __optional_copy_base_Stream_0 =
    __Cr___optional_copy_base_8e90d<Stream, __Cr___optional_destruct_base_85709<Stream>>;

impl __optional_copy_base_Stream_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_47951(this: *mut Self) {
        __optional_storage_base_Stream::__Cr_dtor_c63ac(this as *mut __optional_storage_base_Stream);
    }
}

#[cfg(feature = "v8")]
pub type __optional_copy_base_StackStartScope_0 =
    __Cr___optional_copy_base_8e90d<StackStartScope, __Cr___optional_destruct_base_85709<StackStartScope>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_SweptPageState_0 = __Cr___optional_copy_base_8e90d<
    SweepingState_SweptPageState,
    __Cr___optional_destruct_base_85709<SweepingState_SweptPageState>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_CheckedAllocationSampler_0 = __Cr___optional_copy_base_8e90d<
    CheckedAllocationSampler,
    __Cr___optional_destruct_base_85709<CheckedAllocationSampler>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_InternalScope_0_0_0 =
    __Cr___optional_copy_base_8e90d<StatsCollector_InternalScope<0, 0>, __optional_destruct_base_InternalScope_0_0_0>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_CopyableAny_0 =
    __Cr___optional_copy_base_8e90d<CopyableAny, __Cr___optional_destruct_base_85709<CopyableAny>>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_DictionaryEntry_string_0 = __Cr___optional_copy_base_8e90d<
    DictionaryEntry<string>,
    __Cr___optional_destruct_base_85709<DictionaryEntry<string>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_DictionaryEntry_vector_i32_0 = __Cr___optional_copy_base_8e90d<
    DictionaryEntry<vector_i32>,
    __Cr___optional_destruct_base_85709<DictionaryEntry<vector_i32>>,
>;

#[cfg(feature = "unittests")]
impl<T: Copy>
    __Cr___optional_copy_base_8e90d<
        DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_334b7(
        p1: in_place_t,
        p2: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    ) -> Self {
        Self {
            base: __optional_storage_base::<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            >::__Cr_new_in_place_t_T_d4313(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_c07e7(this: *mut Self) {
        __optional_storage_base::<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        >::__Cr_dtor_860ab(
            this as *mut __optional_storage_base<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            >,
        );
    }

    #[inline]
    pub unsafe fn ctor_T(this: *mut Self, __opt: *const Self)
    where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        let made_1 = __optional_storage_base::<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        >::__Cr_new_0e901();
        rt::copy_bytes(this as *mut u8, &raw const made_1 as *const u8, 41usize);
        __optional_storage_base::<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        >::__Cr___construct_from_T_170_4fad7(
            this as *mut __optional_storage_base<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            >,
            __opt,
        );
    }
}

#[cfg(feature = "unittests")]
pub type __optional_copy_base_DictionaryEntry_vector_u8_0 = __Cr___optional_copy_base_8e90d<
    DictionaryEntry<vector_JsType>,
    __Cr___optional_destruct_base_85709<DictionaryEntry<vector_JsType>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_DictionaryEntry_vector_u16_0 = __Cr___optional_copy_base_8e90d<
    DictionaryEntry<vector_u16>,
    __Cr___optional_destruct_base_85709<DictionaryEntry<vector_u16>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_Input_0 = __Cr___optional_copy_base_8e90d<
    FuzzTestFuzzerImpl_Input,
    __Cr___optional_destruct_base_85709<FuzzTestFuzzerImpl_Input>,
>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_ASTNode_0 =
    __Cr___optional_copy_base_8e90d<ASTNode, __Cr___optional_destruct_base_85709<ASTNode>>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_IRObject_0 =
    __Cr___optional_copy_base_8e90d<IRObject, __Cr___optional_destruct_base_85709<IRObject>>;

pub type __optional_copy_base_UnicodeString_0 =
    __Cr___optional_copy_base_8e90d<UnicodeString, __Cr___optional_destruct_base_85709<UnicodeString>>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_copy_base_function_fn_0_98950 = __Cr___optional_copy_base_8e90d<
    __Cr_function_703b7<*mut vector_map_string_Value, *const __policy_storage>,
    __Cr___optional_destruct_base_function_fn_0_90999,
>;

pub type __Cr___optional_copy_base_function_fn_0_ed126 = __Cr___optional_copy_base_8e90d<
    __Cr_function_703b7<*mut vector_set_i32, *const __policy_storage>,
    __Cr___optional_destruct_base_function_fn_0_7bc59,
>;

pub type __Cr___optional_copy_base_function_fn_0_333c5 = __Cr___optional_copy_base_8e90d<
    __Cr_function_703b7<*mut vector_string, *const __policy_storage>,
    __Cr___optional_destruct_base_function_fn_0_60c72,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_copy_base_function_fn_0_4626c = __Cr___optional_copy_base_8e90d<
    __Cr_function_703b7<*mut vector_vector_Value, *const __policy_storage>,
    __Cr___optional_destruct_base_function_fn_0_72a52,
>;

pub type __Cr___optional_copy_base_function_fn_0_fdce0 = __Cr___optional_copy_base_8e90d<
    __Cr_function_703b7<*mut vector_vector_i32, *const __policy_storage>,
    __Cr___optional_destruct_base_function_fn_0_10e4f,
>;

pub type __Cr___optional_copy_base_function_fn_0_158eb = __Cr___optional_copy_base_8e90d<
    __Cr_function_703b7<*mut vector_vector_u8, *const __policy_storage>,
    __Cr___optional_destruct_base_function_fn_0_95980,
>;

pub type __Cr___optional_copy_base_function_fn_0_e64a1 = __Cr___optional_copy_base_8e90d<
    __Cr_function_703b7<*mut vector_vector_u16, *const __policy_storage>,
    __Cr___optional_destruct_base_function_fn_0_01867,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_copy_base_function_fn_0_c2227 = __Cr___optional_copy_base_8e90d<
    __Cr_function_703b7<*mut vector_vector_DriverActionSpec, *const __policy_storage>,
    __Cr___optional_destruct_base_function_fn_0_cfcf6,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_copy_base_function_fn_0_2f09f = __Cr___optional_copy_base_8e90d<
    __Cr_function_703b7<*mut vector_vector_EdgeSpec, *const __policy_storage>,
    __Cr___optional_destruct_base_function_fn_0_902a8,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_copy_base_function_fn_0_4c10d = __Cr___optional_copy_base_8e90d<
    __Cr_function_703b7<*mut vector_vector_SourceModuleSpec, *const __policy_storage>,
    __Cr___optional_destruct_base_function_fn_0_1b078,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_copy_base_function_fn_0_93c9a = __Cr___optional_copy_base_8e90d<
    __Cr_function_703b7<*mut vector_vector_StmtSpec, *const __policy_storage>,
    __Cr___optional_destruct_base_function_fn_0_512b5,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_copy_base_function_fn_0_929c3 = __Cr___optional_copy_base_8e90d<
    __Cr_function_703b7<*mut vector_vector_FuzzBinopOp, *const __policy_storage>,
    __Cr___optional_destruct_base_function_fn_0_9752c,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_copy_base_function_fn_0_bc7b8 = __Cr___optional_copy_base_8e90d<
    __Cr_function_703b7<*mut vector_vector_FieldType, *const __policy_storage>,
    __Cr___optional_destruct_base_function_fn_0_98120,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_copy_base_function_fn_0_6a44d = __Cr___optional_copy_base_8e90d<
    __Cr_function_703b7<*mut vector_vector_Module, *const __policy_storage>,
    __Cr___optional_destruct_base_function_fn_0_70bc2,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_copy_base_function_fn_0_930d2 = __Cr___optional_copy_base_8e90d<
    __Cr_function_703b7<*mut vector_vector_RecursionGroup, *const __policy_storage>,
    __Cr___optional_destruct_base_function_fn_0_c7ede,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_copy_base_function_fn_0_25bed = __Cr___optional_copy_base_8e90d<
    __Cr_function_703b7<*mut vector_vector_SubType, *const __policy_storage>,
    __Cr___optional_destruct_base_function_fn_0_3c390,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_copy_base_function_fn_0_9475f = __Cr___optional_copy_base_8e90d<
    __Cr_function_703b7<*mut vector_vector_ValType, *const __policy_storage>,
    __Cr___optional_destruct_base_function_fn_0_a677e,
>;

#[cfg(feature = "torque_base")]
pub type __Cr___optional_copy_base_function_fn_0_0794e = __Cr___optional_copy_base_8e90d<
    __Cr_function_703b7<*mut LocationReference, *const __policy_storage>,
    __Cr___optional_destruct_base_function_fn_0_9da27,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_copy_base_function_fn_0_50e22 = __Cr___optional_copy_base_8e90d<
    __Cr_function_fn_667c0,
    __Cr___optional_destruct_base_85709<__Cr_function_fn_667c0>,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_copy_base_function_fn_0_3e189 = __Cr___optional_copy_base_8e90d<
    __Cr_function_703b7<*const __policy_storage, *mut Node>,
    __Cr___optional_destruct_base_function_fn_0_8a027,
>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_list_CopyableAny_0 =
    __Cr___optional_copy_base_8e90d<list_CopyableAny, __Cr___optional_destruct_base_85709<list_CopyableAny>>;

impl<T: Copy>
    __Cr___optional_copy_base_8e90d<
        __Cr_list_f801f<T, allocator<T>>,
        __Cr___optional_destruct_base_85709<__Cr_list_f801f<T, allocator<T>>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_T_df557(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_list_f801f<T, allocator<T>>,
    ) {
        __optional_storage_base::<
            __Cr_list_f801f<T, allocator<T>>,
            __Cr___optional_destruct_base_85709<__Cr_list_f801f<T, allocator<T>>>,
        >::__Cr_ctor_in_place_t_T_3b1fd(
            this as *mut __optional_storage_base<
                __Cr_list_f801f<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_list_f801f<T, allocator<T>>>,
            >,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_711b7(this: *mut Self) {
        __optional_storage_base::<
            __Cr_list_f801f<T, allocator<T>>,
            __Cr___optional_destruct_base_85709<__Cr_list_f801f<T, allocator<T>>>,
        >::__Cr_dtor_02b11(
            this as *mut __optional_storage_base<
                __Cr_list_f801f<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_list_f801f<T, allocator<T>>>,
            >,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_T_89af9(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_list_f801f<T, allocator<T>>,
    ) where
        __allocation_guard<allocator<__list_node<T>>, __list_node<T>>: rt::Destroy,
    {
        __optional_storage_base::<
            __Cr_list_f801f<T, allocator<T>>,
            __Cr___optional_destruct_base_85709<__Cr_list_f801f<T, allocator<T>>>,
        >::__Cr_ctor_in_place_t_T_69def(
            this as *mut __optional_storage_base<
                __Cr_list_f801f<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_list_f801f<T, allocator<T>>>,
            >,
            p1,
            p2,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_T_19555(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_list_f801f<T, allocator<T>>,
    ) where
        __allocation_guard<allocator<__list_node<T>>, __list_node<T>>: rt::Destroy,
    {
        __optional_storage_base::<
            __Cr_list_f801f<T, allocator<T>>,
            __Cr___optional_destruct_base_85709<__Cr_list_f801f<T, allocator<T>>>,
        >::__Cr_ctor_in_place_t_T_abc0b(
            this as *mut __optional_storage_base<
                __Cr_list_f801f<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_list_f801f<T, allocator<T>>>,
            >,
            p1,
            p2,
        );
    }
}

pub type __optional_copy_base_list_ElementOfImplCorpusType_0 = __Cr___optional_copy_base_8e90d<
    list_ElementOfImplCorpusType,
    __Cr___optional_destruct_base_85709<list_ElementOfImplCorpusType>,
>;

pub type __optional_copy_base_list_i32_0 =
    __Cr___optional_copy_base_8e90d<list_i32, __Cr___optional_destruct_base_85709<list_i32>>;

pub type __optional_copy_base_list_tuple_i8_0 =
    __Cr___optional_copy_base_8e90d<list_tuple_i8, __Cr___optional_destruct_base_85709<list_tuple_i8>>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_dd1a =
    __Cr___optional_copy_base_8e90d<list_db77, __Cr___optional_destruct_base_85709<list_db77>>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_d227 = __Cr___optional_copy_base_8e90d<
    list_tuple_ElementOfImplCorpusType_u8,
    __Cr___optional_destruct_base_85709<list_tuple_ElementOfImplCorpusType_u8>,
>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_6437 =
    __Cr___optional_copy_base_8e90d<list_6dd3, __Cr___optional_destruct_base_85709<list_6dd3>>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_list_tuple_string_CopyableAny_0 = __Cr___optional_copy_base_8e90d<
    list_tuple_string_CopyableAny,
    __Cr___optional_destruct_base_85709<list_tuple_string_CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_6831 =
    __Cr___optional_copy_base_8e90d<list_ff33, __Cr___optional_destruct_base_85709<list_ff33>>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_3c90 =
    __Cr___optional_copy_base_8e90d<list_98dd, __Cr___optional_destruct_base_85709<list_98dd>>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_f52b =
    __Cr___optional_copy_base_8e90d<list_c7b7, __Cr___optional_destruct_base_85709<list_c7b7>>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_7edd =
    __Cr___optional_copy_base_8e90d<list_c801, __Cr___optional_destruct_base_85709<list_c801>>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_79be = __Cr___optional_copy_base_8e90d<
    list_tuple_u8_ElementOfImplCorpusType,
    __Cr___optional_destruct_base_85709<list_tuple_u8_ElementOfImplCorpusType>,
>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_60df =
    __Cr___optional_copy_base_8e90d<list_24c3, __Cr___optional_destruct_base_85709<list_24c3>>;

pub type __optional_copy_base_locale_0 =
    __Cr___optional_copy_base_8e90d<locale, __Cr___optional_destruct_base_85709<locale>>;

pub type __optional_copy_base_ofstream_0 =
    __Cr___optional_copy_base_8e90d<ofstream, __Cr___optional_destruct_base_85709<ofstream>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_5e9f = __Cr___optional_copy_base_8e90d<
    pair<ThreadIsolation_JitPageReference, ThreadIsolation_JitPageReference>,
    __optional_destruct_base_64d8,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_shared_ptr_WasmWrapperHandle_0 = __Cr___optional_copy_base_8e90d<
    shared_ptr<WasmWrapperHandle, *mut WasmWrapperHandle>,
    __optional_destruct_base_shared_ptr_WasmWrapperHandle_0,
>;

pub type __optional_copy_base_string_0 =
    __Cr___optional_copy_base_8e90d<string, __Cr___optional_destruct_base_85709<string>>;

impl rt::Destroy for __optional_copy_base_string_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_base_string_0) { __optional_copy_base_string_0::__Cr_dtor_c4d31(this) }
}

impl __optional_copy_base_string_0 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_string_ref_28567(this: *mut Self, p1: in_place_t, p2: *const string) {
        __optional_storage_base_string::__Cr_ctor_in_place_t_string_ref_c4c3d(
            this as *mut __optional_storage_base_string,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn ctor_in_place_t_i8_array_ref<const N: usize>(this: *mut Self, p1: in_place_t, p2: *const [i8; N]) {
        __optional_storage_base_string::ctor_in_place_t_i8_array_ref::<N>(
            this as *mut __optional_storage_base_string,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_string_ref_9e946(this: *mut Self, p1: in_place_t, p2: *mut string) {
        __optional_storage_base_string::__Cr_ctor_in_place_t_string_ref_7b603(
            this as *mut __optional_storage_base_string,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_c4d31(this: *mut Self) {
        __optional_storage_base_string::__Cr_dtor_4f52f(this as *mut __optional_storage_base_string);
    }
}

#[cfg(feature = "unittests")]
pub type __optional_copy_base_11c0 = __Cr___optional_copy_base_8e90d<
    tuple_CopyableAny_7dda,
    __Cr___optional_destruct_base_85709<tuple_CopyableAny_7dda>,
>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_2377 = __Cr___optional_copy_base_8e90d<
    tuple_CopyableAny_aefe,
    __Cr___optional_destruct_base_85709<tuple_CopyableAny_aefe>,
>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_tuple_CopyableAny_CopyableAny_0 = __Cr___optional_copy_base_8e90d<
    __Cr_tuple_273e7<CopyableAny, CopyableAny, __tuple_impl_d752>,
    __optional_destruct_base_tuple_CopyableAny_CopyableAny_0,
>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_tuple_CopyableAny_0 = __Cr___optional_copy_base_8e90d<
    __Cr_tuple_39ed7<CopyableAny>,
    __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<CopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_1235 =
    __Cr___optional_copy_base_8e90d<tuple_b38f, __Cr___optional_destruct_base_85709<tuple_b38f>>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_96f0 =
    __Cr___optional_copy_base_8e90d<tuple_1705, __Cr___optional_destruct_base_85709<tuple_1705>>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_058c =
    __Cr___optional_copy_base_8e90d<tuple_c20e, __Cr___optional_destruct_base_85709<tuple_c20e>>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_e344 =
    __Cr___optional_copy_base_8e90d<tuple_5abf, __Cr___optional_destruct_base_85709<tuple_5abf>>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_d8a0 =
    __Cr___optional_copy_base_8e90d<tuple_8723, __Cr___optional_destruct_base_85709<tuple_8723>>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_9b7d =
    __Cr___optional_copy_base_8e90d<tuple_292b, __Cr___optional_destruct_base_85709<tuple_292b>>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_7656 = __Cr___optional_copy_base_8e90d<
    tuple_ASTNode_CopyableAny_CopyableAny,
    __Cr___optional_destruct_base_85709<tuple_ASTNode_CopyableAny_CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_tuple_i32_i32_vector_u8_bool_0 = __Cr___optional_copy_base_8e90d<
    tuple_i32_i32_vector_u8_bool,
    __Cr___optional_destruct_base_85709<tuple_i32_i32_vector_u8_bool>,
>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_tuple_i32_i32_vector_u8_0 = __Cr___optional_copy_base_8e90d<
    tuple_i32_i32_vector_u8,
    __Cr___optional_destruct_base_85709<tuple_i32_i32_vector_u8>,
>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_tuple_list_CopyableAny_0 = __Cr___optional_copy_base_8e90d<
    __Cr_tuple_39ed7<list_CopyableAny>,
    __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<list_CopyableAny>>,
>;

impl<T: Copy>
    __Cr___optional_copy_base_8e90d<
        __Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>,
        __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_T_752d3(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>,
    ) {
        __optional_storage_base::<
            __Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>,
            __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>>,
        >::__Cr_ctor_in_place_t_T_433a1(
            this as *mut __optional_storage_base<
                __Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>,
                __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>>,
            >,
            p1,
            p2,
        );
    }
}

#[cfg(feature = "unittests")]
pub type __optional_copy_base_tuple_list_i32_list_i32_0 = __Cr___optional_copy_base_8e90d<
    tuple_list_i32_list_i32,
    __Cr___optional_destruct_base_85709<tuple_list_i32_list_i32>,
>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_0b8a =
    __Cr___optional_copy_base_8e90d<tuple_fff1, __Cr___optional_destruct_base_85709<tuple_fff1>>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_e828 = __Cr___optional_copy_base_8e90d<
    __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<list_tuple_string_CopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_e3ee =
    __Cr___optional_copy_base_8e90d<tuple_4b37, __Cr___optional_destruct_base_85709<tuple_4b37>>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_feda =
    __Cr___optional_copy_base_8e90d<tuple_7018, __Cr___optional_destruct_base_85709<tuple_7018>>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_23fc = __Cr___optional_copy_base_8e90d<
    __Cr_tuple_39ed7<list_c801>,
    __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<list_c801>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_70a9 =
    __Cr___optional_copy_base_8e90d<tuple_5bd2, __Cr___optional_destruct_base_85709<tuple_5bd2>>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_32d3 = __Cr___optional_copy_base_8e90d<
    __Cr_tuple_39ed7<list_24c3>,
    __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<list_24c3>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_tuple_string_CopyableAny_0 = __Cr___optional_copy_base_8e90d<
    tuple_string_CopyableAny,
    __Cr___optional_destruct_base_85709<tuple_string_CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_tuple_string_string_0 =
    __Cr___optional_copy_base_8e90d<tuple_string_string, __Cr___optional_destruct_base_85709<tuple_string_string>>;

pub type __optional_copy_base_tuple_string_0 = __Cr___optional_copy_base_8e90d<
    __Cr_tuple_39ed7<string>,
    __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<string>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_b640 =
    __Cr___optional_copy_base_8e90d<tuple_8356, __Cr___optional_destruct_base_85709<tuple_8356>>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_tuple_tuple_CopyableAny_0 = __Cr___optional_copy_base_8e90d<
    __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
    __optional_destruct_base_tuple_tuple_CopyableAny_0,
>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_a803 = __Cr___optional_copy_base_8e90d<
    __Cr_tuple_39ed7<tuple_fff1>,
    __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<tuple_fff1>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_fe81 =
    __Cr___optional_copy_base_8e90d<tuple_d73d, __Cr___optional_destruct_base_85709<tuple_d73d>>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_tuple_vector_i32_i32_0 =
    __Cr___optional_copy_base_8e90d<tuple_vector_i32_i32, __Cr___optional_destruct_base_85709<tuple_vector_i32_i32>>;

#[cfg(feature = "torque_base")]
pub type __optional_copy_base_tuple_usize_string_0 =
    __Cr___optional_copy_base_8e90d<tuple_usize_string, __Cr___optional_destruct_base_85709<tuple_usize_string>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_unique_ptr_Duration_0 =
    __Cr___optional_copy_base_8e90d<unique_ptr_Duration, __Cr___optional_destruct_base_85709<unique_ptr_Duration>>;

impl<T: Copy>
    __Cr___optional_copy_base_8e90d<
        __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
        __Cr___optional_destruct_base_85709<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_82f97(
        p1: in_place_t,
        p2: *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
    ) -> Self {
        Self {
            base: __optional_storage_base::<
                __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
                __Cr___optional_destruct_base_85709<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            >::__Cr_new_in_place_t_T_5764d(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
pub type __optional_copy_base_unique_ptr_Instant_0 =
    __Cr___optional_copy_base_8e90d<unique_ptr_Instant, __Cr___optional_destruct_base_85709<unique_ptr_Instant>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_unique_ptr_ParsedDate_0 =
    __Cr___optional_copy_base_8e90d<unique_ptr_ParsedDate, __Cr___optional_destruct_base_85709<unique_ptr_ParsedDate>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_unique_ptr_ParsedDateTime_0 = __Cr___optional_copy_base_8e90d<
    unique_ptr_ParsedDateTime,
    __Cr___optional_destruct_base_85709<unique_ptr_ParsedDateTime>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_unique_ptr_ParsedZonedDateTime_0 = __Cr___optional_copy_base_8e90d<
    unique_ptr_ParsedZonedDateTime,
    __Cr___optional_destruct_base_85709<unique_ptr_ParsedZonedDateTime>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_unique_ptr_PlainDate_0 =
    __Cr___optional_copy_base_8e90d<unique_ptr_PlainDate, __Cr___optional_destruct_base_85709<unique_ptr_PlainDate>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_unique_ptr_PlainDateTime_0 = __Cr___optional_copy_base_8e90d<
    unique_ptr_PlainDateTime,
    __Cr___optional_destruct_base_85709<unique_ptr_PlainDateTime>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_unique_ptr_PlainMonthDay_0 = __Cr___optional_copy_base_8e90d<
    unique_ptr_PlainMonthDay,
    __Cr___optional_destruct_base_85709<unique_ptr_PlainMonthDay>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_unique_ptr_PlainTime_0 =
    __Cr___optional_copy_base_8e90d<unique_ptr_PlainTime, __Cr___optional_destruct_base_85709<unique_ptr_PlainTime>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_unique_ptr_PlainYearMonth_0 = __Cr___optional_copy_base_8e90d<
    unique_ptr_PlainYearMonth,
    __Cr___optional_destruct_base_85709<unique_ptr_PlainYearMonth>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_unique_ptr_Provider_0 =
    __Cr___optional_copy_base_8e90d<unique_ptr_Provider, __Cr___optional_destruct_base_85709<unique_ptr_Provider>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_unique_ptr_ZonedDateTime_0 = __Cr___optional_copy_base_8e90d<
    unique_ptr_ZonedDateTime,
    __Cr___optional_destruct_base_85709<unique_ptr_ZonedDateTime>,
>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_73cb = __Cr___optional_copy_base_8e90d<
    variant_CopyableAny_dc04,
    __Cr___optional_destruct_base_85709<variant_CopyableAny_dc04>,
>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_ce78 = __Cr___optional_copy_base_8e90d<
    variant_CopyableAny_f486,
    __Cr___optional_destruct_base_85709<variant_CopyableAny_f486>,
>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_7713 =
    __Cr___optional_copy_base_8e90d<variant_d3fa, __Cr___optional_destruct_base_85709<variant_d3fa>>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_1867 =
    __Cr___optional_copy_base_8e90d<variant_e1d0, __Cr___optional_destruct_base_85709<variant_e1d0>>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_cc07 =
    __Cr___optional_copy_base_8e90d<variant_00fe, __Cr___optional_destruct_base_85709<variant_00fe>>;

#[cfg(feature = "torque_base")]
pub type __optional_copy_base_vector_const_Type_ptr_0 =
    __Cr___optional_copy_base_8e90d<vector_const_Type_ptr, __Cr___optional_destruct_base_85709<vector_const_Type_ptr>>;

impl<T: Copy>
    __Cr___optional_copy_base_8e90d<
        __Cr_vector_a38e9<T, allocator<T>>,
        __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_dtor_d83db(this: *mut Self) {
        __optional_storage_base::<
            __Cr_vector_a38e9<T, allocator<T>>,
            __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
        >::__Cr_dtor_0a0a9(
            this as *mut __optional_storage_base<
                __Cr_vector_a38e9<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
            >,
        );
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_bd9f9(p1: in_place_t, p2: *mut __Cr_vector_a38e9<T, allocator<T>>) -> Self {
        Self {
            base: __optional_storage_base::<
                __Cr_vector_a38e9<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
            >::__Cr_new_in_place_t_T_8bdd7(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_06445(this: *mut Self) {
        __optional_storage_base::<
            __Cr_vector_a38e9<T, allocator<T>>,
            __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
        >::__Cr_dtor_73841(
            this as *mut __optional_storage_base<
                __Cr_vector_a38e9<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
            >,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_T_a2067(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_vector_a38e9<T, allocator<T>>,
    ) where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        __optional_storage_base::<
            __Cr_vector_a38e9<T, allocator<T>>,
            __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
        >::__Cr_ctor_in_place_t_T_8dc03(
            this as *mut __optional_storage_base<
                __Cr_vector_a38e9<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
            >,
            p1,
            p2,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_T_55563(
        this: *mut Self,
        p1: in_place_t,
        p2: *const __Cr_vector_a38e9<T, allocator<T>>,
    ) where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        __optional_storage_base::<
            __Cr_vector_a38e9<T, allocator<T>>,
            __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
        >::__Cr_ctor_in_place_t_T_35a03(
            this as *mut __optional_storage_base<
                __Cr_vector_a38e9<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
            >,
            p1,
            p2,
        );
    }
}

pub type __optional_copy_base_vector_f64_0 =
    __Cr___optional_copy_base_8e90d<vector_f64, __Cr___optional_destruct_base_85709<vector_f64>>;

pub type __optional_copy_base_vector_f32_0 =
    __Cr___optional_copy_base_8e90d<vector_f32, __Cr___optional_destruct_base_85709<vector_f32>>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_vector_Edge_0 = __Cr___optional_copy_base_8e90d<
    __Cr_vector_Edge_d92ad,
    __Cr___optional_destruct_base_85709<__Cr_vector_Edge_d92ad>,
>;

pub type __optional_copy_base_vector_i32_0 =
    __Cr___optional_copy_base_8e90d<vector_i32, __Cr___optional_destruct_base_85709<vector_i32>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_vector_pair_fn_void_ptr_0 = __Cr___optional_copy_base_8e90d<
    __Cr_vector_pair_fn_void_ptr_13e9a,
    __Cr___optional_destruct_base_85709<__Cr_vector_pair_fn_void_ptr_13e9a>,
>;

pub type __optional_copy_base_vector_string_0 =
    __Cr___optional_copy_base_8e90d<vector_string, __Cr___optional_destruct_base_85709<vector_string>>;

pub type __optional_copy_base_vector_u8_0 =
    __Cr___optional_copy_base_8e90d<vector_JsType, __Cr___optional_destruct_base_85709<vector_JsType>>;

pub type __optional_copy_base_vector_u32_0 =
    __Cr___optional_copy_base_8e90d<vector_BigO, __Cr___optional_destruct_base_85709<vector_BigO>>;

pub type __optional_copy_base_vector_usize_0 = __Cr___optional_copy_base_8e90d<
    vector_ElementOfImplCorpusType,
    __Cr___optional_destruct_base_85709<vector_ElementOfImplCorpusType>,
>;

pub type __optional_copy_base_vector_u16_0 =
    __Cr___optional_copy_base_8e90d<vector_u16, __Cr___optional_destruct_base_85709<vector_u16>>;

#[cfg(feature = "torque_base")]
pub type __optional_copy_base_vector_TypeConstraint_0 =
    __Cr___optional_copy_base_8e90d<vector_TypeConstraint, __Cr___optional_destruct_base_85709<vector_TypeConstraint>>;

#[cfg(feature = "torque_base")]
pub type __optional_copy_base_vector_TypeExpression_ptr_0 = __Cr___optional_copy_base_8e90d<
    vector_TypeExpression_ptr,
    __Cr___optional_destruct_base_85709<vector_TypeExpression_ptr>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_weak_ptr_NativeModule_0 = __Cr___optional_copy_base_8e90d<
    weak_ptr<NativeModule>,
    __Cr___optional_destruct_base_85709<weak_ptr<NativeModule>>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_OwnedRelativeTo_0 = __Cr___optional_copy_base_8e90d<
    temporal_rs_OwnedRelativeTo,
    __Cr___optional_destruct_base_85709<temporal_rs_OwnedRelativeTo>,
>;

#[cfg(feature = "cctest")]
pub type __optional_copy_base_BackupIncumbentScope_0 = __Cr___optional_copy_base_8e90d<
    Context_BackupIncumbentScope,
    __Cr___optional_destruct_base_85709<Context_BackupIncumbentScope>,
>;

#[cfg(feature = "shell")]
pub type __optional_copy_base_Scope_0 =
    __Cr___optional_copy_base_8e90d<Context_Scope, __Cr___optional_destruct_base_85709<Context_Scope>>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_IsolateWrapper_0 =
    __Cr___optional_copy_base_8e90d<IsolateWrapper, __Cr___optional_destruct_base_85709<IsolateWrapper>>;

#[cfg(feature = "testing")]
pub type __optional_copy_base_Locker_0 =
    __Cr___optional_copy_base_8e90d<Locker, __Cr___optional_destruct_base_85709<Locker>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_MicrotasksScope_0 =
    __Cr___optional_copy_base_8e90d<MicrotasksScope, __Cr___optional_destruct_base_85709<MicrotasksScope>>;

#[cfg(feature = "shell")]
pub type __optional_copy_base_SharedValueConveyor_0 =
    __Cr___optional_copy_base_8e90d<SharedValueConveyor, __Cr___optional_destruct_base_85709<SharedValueConveyor>>;

#[cfg(feature = "shell")]
pub type __optional_copy_base_Utf8Value_0 =
    __Cr___optional_copy_base_8e90d<String__Utf8Value, __Cr___optional_destruct_base_85709<String__Utf8Value>>;

#[cfg(feature = "cctest")]
pub type __optional_copy_base_TryCatch_0 =
    __Cr___optional_copy_base_8e90d<TryCatch, __Cr___optional_destruct_base_85709<TryCatch>>;

pub type __optional_copy_base_MutexGuard_0 =
    __Cr___optional_copy_base_8e90d<LockGuard<Mutex>, __Cr___optional_destruct_base_85709<LockGuard<Mutex>>>;

pub type __optional_copy_base_RecursiveMutexGuard_0 = __Cr___optional_copy_base_8e90d<
    LockGuard<RecursiveMutex>,
    __Cr___optional_destruct_base_85709<LockGuard<RecursiveMutex>>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_SmallVector_ValueNode_ptr_8_0 = __Cr___optional_copy_base_8e90d<
    SmallVector_ValueNode_ptr_8,
    __Cr___optional_destruct_base_85709<SmallVector_ValueNode_ptr_8>,
>;

#[cfg(feature = "shell")]
pub type __optional_copy_base_UniqueArray_i8_0 =
    __Cr___optional_copy_base_8e90d<UniqueArray<i8, *mut i8>, __optional_destruct_base_UniqueArray_i8_0>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_SideEffectCheckScope_0 =
    __Cr___optional_copy_base_8e90d<SideEffectCheckScope, __Cr___optional_destruct_base_85709<SideEffectCheckScope>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_b832 = __Cr___optional_copy_base_8e90d<
    SweepingOnMutatorThreadForGlobalHandlesScope,
    __Cr___optional_destruct_base_85709<SweepingOnMutatorThreadForGlobalHandlesScope>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_6f17 = __Cr___optional_copy_base_8e90d<
    WeakProcessingForGlobalHandlesScope,
    __Cr___optional_destruct_base_85709<WeakProcessingForGlobalHandlesScope>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_AllocationCounter_0 =
    __Cr___optional_copy_base_8e90d<AllocationCounter, __Cr___optional_destruct_base_85709<AllocationCounter>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_AllowReindexScope_0 =
    __Cr___optional_copy_base_8e90d<AllowReindexScope, __Cr___optional_destruct_base_85709<AllowReindexScope>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_BitVector_0 =
    __Cr___optional_copy_base_8e90d<BitVector, __Cr___optional_destruct_base_48189<BitVector>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_HeritageParsingScope_0 = __Cr___optional_copy_base_8e90d<
    ClassScope_HeritageParsingScope,
    __Cr___optional_destruct_base_85709<ClassScope_HeritageParsingScope>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_CompactionSpace_0 =
    __Cr___optional_copy_base_8e90d<CompactionSpace, __Cr___optional_destruct_base_85709<CompactionSpace>>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_Ptr_0 = __Cr___optional_copy_base_8e90d<
    CppGCManaged_Ptr<NativeModule>,
    __Cr___optional_destruct_base_85709<CppGCManaged_Ptr<NativeModule>>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_CpuFeatureScope_0 =
    __Cr___optional_copy_base_8e90d<CpuFeatureScope, __Cr___optional_destruct_base_85709<CpuFeatureScope>>;

impl<_Tp: Copy> __Cr___optional_copy_base_8e90d<_Tp, __Cr___optional_destruct_base_85709<_Tp>> {
    #[inline]
    pub unsafe fn __Cr_dtor_d1a89(this: *mut Self) {
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_85709<_Tp>>::__Cr_dtor_a883f(
            this as *mut __optional_storage_base<_Tp, __Cr___optional_destruct_base_85709<_Tp>>,
        );
    }

    #[inline]
    pub unsafe fn __Cr_new_9ed1d() -> Self {
        Self {
            base: __optional_storage_base::<_Tp, __Cr___optional_destruct_base_85709<_Tp>>::__Cr_new_0e901(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_85709<_Tp>>::__Cr_ctor_95bcf(
            this as *mut __optional_storage_base<_Tp, __Cr___optional_destruct_base_85709<_Tp>>,
        );
    }
}

#[cfg(feature = "testing")]
pub type __optional_copy_base_DirectHandleVector_JSFunction_0 = __Cr___optional_copy_base_8e90d<
    DirectHandleVector<JSFunction>,
    __Cr___optional_destruct_base_85709<DirectHandleVector<JSFunction>>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_DisableTemporaryObjectTracking_0 = __Cr___optional_copy_base_8e90d<
    DisableTemporaryObjectTracking,
    __Cr___optional_destruct_base_85709<DisableTemporaryObjectTracking>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_DisallowJavascriptExecution_0 = __Cr___optional_copy_base_8e90d<
    DisallowJavascriptExecution,
    __Cr___optional_destruct_base_85709<DisallowJavascriptExecution>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_2ab9 = __Cr___optional_copy_base_8e90d<
    DisallowSideEffectsInInterruptHandler,
    __Cr___optional_destruct_base_85709<DisallowSideEffectsInInterruptHandler>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_EmbedderStackStateScope_0 = __Cr___optional_copy_base_8e90d<
    EmbedderStackStateScope,
    __Cr___optional_destruct_base_85709<EmbedderStackStateScope>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_FastJsonStringifier_u16_0 = __Cr___optional_copy_base_8e90d<
    FastJsonStringifier<u16>,
    __Cr___optional_destruct_base_85709<FastJsonStringifier<u16>>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_GlobalSafepointScope_0 =
    __Cr___optional_copy_base_8e90d<GlobalSafepointScope, __Cr___optional_destruct_base_85709<GlobalSafepointScope>>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_HandleScope_0 =
    __Cr___optional_copy_base_8e90d<HandleScope, __Cr___optional_destruct_base_85709<HandleScope>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_IgnoreLocalGCRequests_0 =
    __Cr___optional_copy_base_8e90d<IgnoreLocalGCRequests, __Cr___optional_destruct_base_85709<IgnoreLocalGCRequests>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_WriteBarrierPromise_0 = __Cr___optional_copy_base_8e90d<
    InstructionStream_WriteBarrierPromise,
    __Cr___optional_destruct_base_48189<InstructionStream_WriteBarrierPromise>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_ExceptionScope_0 = __Cr___optional_copy_base_8e90d<
    Isolate_ExceptionScope,
    __Cr___optional_destruct_base_85709<Isolate_ExceptionScope>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_IsolateSafepointScope_0 =
    __Cr___optional_copy_base_8e90d<IsolateSafepointScope, __Cr___optional_destruct_base_85709<IsolateSafepointScope>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_LinearAreaOriginalData_0 = __Cr___optional_copy_base_8e90d<
    LinearAreaOriginalData,
    __Cr___optional_destruct_base_85709<LinearAreaOriginalData>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_MainAllocator_0 =
    __Cr___optional_copy_base_8e90d<MainAllocator, __Cr___optional_destruct_base_85709<MainAllocator>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_Local_0 = __Cr___optional_copy_base_8e90d<
    MarkingWorklists_Local,
    __Cr___optional_destruct_base_85709<MarkingWorklists_Local>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_MemoryChunkAllocationResult_0 = __Cr___optional_copy_base_8e90d<
    MemoryAllocator_MemoryChunkAllocationResult,
    __Cr___optional_destruct_base_85709<MemoryAllocator_MemoryChunkAllocationResult>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_PooledVirtualMemory_0 = __Cr___optional_copy_base_8e90d<
    MemoryPool_PooledVirtualMemory,
    __Cr___optional_destruct_base_85709<MemoryPool_PooledVirtualMemory>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_OFStream_0 =
    __Cr___optional_copy_base_8e90d<OFStream, __Cr___optional_destruct_base_85709<OFStream>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_OptionalTimedHistogramScope_0 = __Cr___optional_copy_base_8e90d<
    OptionalTimedHistogramScope,
    __Cr___optional_destruct_base_85709<OptionalTimedHistogramScope>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_ParkedMutexGuard_0 =
    __Cr___optional_copy_base_8e90d<ParkedMutexGuard, __Cr___optional_destruct_base_85709<ParkedMutexGuard>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_copy_base_BlockState_0_b8e0c = __Cr___optional_copy_base_8e90d<
    ParserBase_BlockState<Parser>,
    __Cr___optional_destruct_base_85709<ParserBase_BlockState<Parser>>,
>;

#[cfg(feature = "v8")]
impl<T: Copy>
    __Cr___optional_copy_base_8e90d<
        ParserBase_BlockState<T>,
        __Cr___optional_destruct_base_85709<ParserBase_BlockState<T>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_dtor_b3f59(this: *mut Self) {
        __optional_storage_base::<
            ParserBase_BlockState<T>,
            __Cr___optional_destruct_base_85709<ParserBase_BlockState<T>>,
        >::__Cr_dtor_fbe85(
            this as *mut __optional_storage_base<
                ParserBase_BlockState<T>,
                __Cr___optional_destruct_base_85709<ParserBase_BlockState<T>>,
            >,
        );
    }
}

#[cfg(feature = "v8")]
pub type __Cr___optional_copy_base_BlockState_0_ecdd6 = __Cr___optional_copy_base_8e90d<
    ParserBase_BlockState<PreParser>,
    __Cr___optional_destruct_base_85709<ParserBase_BlockState<PreParser>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_PersistentHandlesScope_0 = __Cr___optional_copy_base_8e90d<
    PersistentHandlesScope,
    __Cr___optional_destruct_base_85709<PersistentHandlesScope>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_PooledPage_0 =
    __Cr___optional_copy_base_8e90d<PooledPage, __Cr___optional_destruct_base_85709<PooledPage>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_ProfilingMigrationObserver_0 = __Cr___optional_copy_base_8e90d<
    ProfilingMigrationObserver,
    __Cr___optional_destruct_base_85709<ProfilingMigrationObserver>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_RwxMemoryWriteScope_0 =
    __Cr___optional_copy_base_8e90d<RwxMemoryWriteScope, __Cr___optional_destruct_base_85709<RwxMemoryWriteScope>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_SafepointScope_0 =
    __Cr___optional_copy_base_8e90d<SafepointScope, __Cr___optional_destruct_base_85709<SafepointScope>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_SetCurrentIsolateScope_0 = __Cr___optional_copy_base_8e90d<
    SetCurrentIsolateScope,
    __Cr___optional_destruct_base_85709<SetCurrentIsolateScope>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_dfde = __Cr___optional_copy_base_8e90d<
    SharedObjectConditionalSafePublishGuard,
    __Cr___optional_destruct_base_85709<SharedObjectConditionalSafePublishGuard>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_StdoutStream_0 =
    __Cr___optional_copy_base_8e90d<StdoutStream, __Cr___optional_destruct_base_85709<StdoutStream>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_FlatContent_0 =
    __Cr___optional_copy_base_8e90d<String__FlatContent, __Cr___optional_destruct_base_85709<String__FlatContent>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_SuppressDebug_0 =
    __Cr___optional_copy_base_8e90d<SuppressDebug, __Cr___optional_destruct_base_85709<SuppressDebug>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_JitPageReference_0 = __Cr___optional_copy_base_8e90d<
    ThreadIsolation_JitPageReference,
    __Cr___optional_destruct_base_85709<ThreadIsolation_JitPageReference>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_TimedHistogramScope_0 =
    __Cr___optional_copy_base_8e90d<TimedHistogramScope, __Cr___optional_destruct_base_85709<TimedHistogramScope>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_UnparkedScope_0 =
    __Cr___optional_copy_base_8e90d<UnparkedScope, __Cr___optional_destruct_base_85709<UnparkedScope>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_VMState_1_0 =
    __Cr___optional_copy_base_8e90d<VMState<1>, __Cr___optional_destruct_base_85709<VMState<1>>>;

#[cfg(feature = "v8")]
impl<const N: u16> __Cr___optional_copy_base_8e90d<VMState<N>, __Cr___optional_destruct_base_85709<VMState<N>>> {
    #[inline]
    pub unsafe fn __Cr_dtor_06deb(this: *mut Self) {
        __optional_storage_base::<VMState<N>, __Cr___optional_destruct_base_85709<VMState<N>>>::__Cr_dtor_effd7(
            this as *mut __optional_storage_base<VMState<N>, __Cr___optional_destruct_base_85709<VMState<N>>>,
        );
    }
}

#[cfg(feature = "v8")]
pub type __optional_copy_base_VMState_9_0 =
    __Cr___optional_copy_base_8e90d<VMState<9>, __Cr___optional_destruct_base_85709<VMState<9>>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_VirtualMemory_0 =
    __Cr___optional_copy_base_8e90d<VirtualMemory, __Cr___optional_destruct_base_85709<VirtualMemory>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_Zone_0 = __Cr___optional_copy_base_8e90d<Zone, __Cr___optional_destruct_base_85709<Zone>>;

#[cfg(feature = "v8")]
impl __optional_copy_base_Zone_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t_AccountingAllocator_ptr_ref_i8_array<const N: usize>(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut AccountingAllocator,
        p3: *const [i8; N],
    ) {
        __optional_storage_base_Zone::ctor_in_place_t_AccountingAllocator_ptr_ref_i8_array::<N>(
            this as *mut __optional_storage_base_Zone,
            p1,
            p2,
            p3,
        );
    }
}

#[cfg(feature = "v8")]
pub type __optional_copy_base_ZoneList_bool_0 =
    __Cr___optional_copy_base_8e90d<ZoneList<bool>, __Cr___optional_destruct_base_48189<ZoneList<bool>>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_ZoneList_Vector_u8_0 =
    __Cr___optional_copy_base_8e90d<ZoneList<base_Vector_02473<u8>>, __optional_destruct_base_ZoneList_Vector_u8_1>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_ZoneList_Vector_u16_0 =
    __Cr___optional_copy_base_8e90d<ZoneList<base_Vector_02473<u16>>, __optional_destruct_base_ZoneList_Vector_u16_1>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_ZoneMap_i32_i32_0 =
    __Cr___optional_copy_base_8e90d<internal_ZoneMap_10317<i32, i32>, __optional_destruct_base_ZoneMap_i32_i32_0>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_caf3 = __Cr___optional_copy_base_8e90d<
    ZoneVector<pair_Variable_OpIndex>,
    __Cr___optional_destruct_base_85709<ZoneVector<pair_Variable_OpIndex>>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_ZoneVector_u8_0 =
    __Cr___optional_copy_base_8e90d<ZoneVector<u8>, __Cr___optional_destruct_base_85709<ZoneVector<u8>>>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_ZoneVector_CopyAssignable_0 = __Cr___optional_copy_base_8e90d<
    ZoneVector<CopyAssignable>,
    __Cr___optional_destruct_base_85709<ZoneVector<CopyAssignable>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_ZoneVector_MoveAssignable_0 = __Cr___optional_copy_base_8e90d<
    ZoneVector<MoveAssignable>,
    __Cr___optional_destruct_base_85709<ZoneVector<MoveAssignable>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_ZoneVector_NotAssignable_0 = __Cr___optional_copy_base_8e90d<
    ZoneVector<NotAssignable>,
    __Cr___optional_destruct_base_85709<ZoneVector<NotAssignable>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_ZoneVector_Trivial_0 =
    __Cr___optional_copy_base_8e90d<ZoneVector<Trivial>, __Cr___optional_destruct_base_85709<ZoneVector<Trivial>>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_ZoneVector_ZoneVector_bool_0 = __Cr___optional_copy_base_8e90d<
    ZoneVector<ZoneVector<bool>>,
    __optional_destruct_base_ZoneVector_ZoneVector_bool_0,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_BytecodeOffsetIterator_0 = __Cr___optional_copy_base_8e90d<
    BytecodeOffsetIterator,
    __Cr___optional_destruct_base_85709<BytecodeOffsetIterator>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_TFDataAndPipeline_0 = __Cr___optional_copy_base_8e90d<
    CodeAssemblerCompilationJob_TFDataAndPipeline,
    __Cr___optional_destruct_base_85709<CodeAssemblerCompilationJob_TFDataAndPipeline>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_ElementAccessInfo_0 =
    __Cr___optional_copy_base_8e90d<ElementAccessInfo, __Cr___optional_destruct_base_85709<ElementAccessInfo>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_NodeOriginTable_0 =
    __Cr___optional_copy_base_8e90d<NodeOriginTable, __Cr___optional_destruct_base_85709<NodeOriginTable>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_PipelineState_0 = __Cr___optional_copy_base_8e90d<
    PipelineCompilationJob_PipelineState,
    __Cr___optional_destruct_base_85709<PipelineCompilationJob_PipelineState>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_83a6 = __Cr___optional_copy_base_8e90d<
    CatchScopeImpl<Assembler_ee4f>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_ee4f>>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_11af = __Cr___optional_copy_base_8e90d<
    CatchScopeImpl<Assembler_GraphVisitor_18f2>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_18f2>>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_114e = __Cr___optional_copy_base_8e90d<
    CatchScopeImpl<Assembler_GraphVisitor_a18e>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_a18e>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_7740 = __Cr___optional_copy_base_8e90d<
    CatchScopeImpl<Assembler_GraphVisitor_edd0>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_edd0>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_52dd = __Cr___optional_copy_base_8e90d<
    CatchScopeImpl<Assembler_GraphVisitor_d67f>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_d67f>>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_7bcc = __Cr___optional_copy_base_8e90d<
    CatchScopeImpl<Assembler_GraphVisitor_81c9>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_81c9>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_8c96 = __Cr___optional_copy_base_8e90d<
    CatchScopeImpl<Assembler_GraphVisitor_1320>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_1320>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_c278 = __Cr___optional_copy_base_8e90d<
    CatchScopeImpl<Assembler_GraphVisitor_7f3a>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_7f3a>>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_ce1d = __Cr___optional_copy_base_8e90d<
    CatchScopeImpl<Assembler_GraphVisitor_83cf>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_83cf>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_0771 = __Cr___optional_copy_base_8e90d<
    CatchScopeImpl<Assembler_GraphVisitor_f472>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_f472>>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_471e = __Cr___optional_copy_base_8e90d<
    CatchScopeImpl<Assembler_GraphVisitor_0103>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_0103>>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_dcf0 = __Cr___optional_copy_base_8e90d<
    CatchScopeImpl<Assembler_GraphVisitor_ba3d>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_ba3d>>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_e754 = __Cr___optional_copy_base_8e90d<
    CatchScopeImpl<Assembler_GraphVisitor_23d7>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_23d7>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_7cef = __Cr___optional_copy_base_8e90d<
    CatchScopeImpl<Assembler_GraphVisitor_accf>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_accf>>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_e4df = __Cr___optional_copy_base_8e90d<
    CatchScopeImpl<Assembler_GraphVisitor_e513>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_e513>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_e86d = __Cr___optional_copy_base_8e90d<
    CatchScopeImpl<Assembler_GraphVisitor_fe30>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_fe30>>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_ade0 = __Cr___optional_copy_base_8e90d<
    CatchScopeImpl<Assembler_GraphVisitor_8128>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_8128>>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_9026 = __Cr___optional_copy_base_8e90d<
    CatchScopeImpl<Assembler_GraphVisitor_9720>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_9720>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_3c76 = __Cr___optional_copy_base_8e90d<
    CatchScopeImpl<Assembler_GraphVisitor_LoopPeelingReducer>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_LoopPeelingReducer>>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_7ca4 = __Cr___optional_copy_base_8e90d<
    CatchScopeImpl<Assembler_GraphVisitor_0a00>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_0a00>>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_facc = __Cr___optional_copy_base_8e90d<
    CatchScopeImpl<Assembler_GraphVisitor_5b86>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_5b86>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_6a1d = __Cr___optional_copy_base_8e90d<
    CatchScopeImpl<Assembler_GraphVisitor_04bb>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_04bb>>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_c03c = __Cr___optional_copy_base_8e90d<
    CatchScopeImpl<Assembler_GraphVisitor_9ab6>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_9ab6>>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_e567 = __Cr___optional_copy_base_8e90d<
    CatchScopeImpl<Assembler_GraphVisitor_1865>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_1865>>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_c079 = __Cr___optional_copy_base_8e90d<
    CatchScopeImpl<Assembler_GraphVisitor_7bc5>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_7bc5>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_ddce = __Cr___optional_copy_base_8e90d<
    CatchScopeImpl<Assembler_GraphVisitor_01e4>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_01e4>>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_a415 = __Cr___optional_copy_base_8e90d<
    CatchScopeImpl<Assembler_GraphVisitor_46d9>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_46d9>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_e144 = __Cr___optional_copy_base_8e90d<
    CatchScopeImpl<Assembler_GraphVisitor_4f84>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_4f84>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_fc64 = __Cr___optional_copy_base_8e90d<
    CatchScopeImpl<Assembler_GraphVisitor_79d5>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_79d5>>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_ea46 = __Cr___optional_copy_base_8e90d<
    CatchScopeImpl<Assembler_GraphVisitor_c1bf>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_c1bf>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_216e = __Cr___optional_copy_base_8e90d<
    CatchScopeImpl<Assembler_GraphVisitor_f4d1>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_f4d1>>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_09bc = __Cr___optional_copy_base_8e90d<
    CatchScopeImpl<Assembler_GraphVisitor_242c>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_242c>>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_8ac0 = __Cr___optional_copy_base_8e90d<
    CatchScopeImpl<Assembler_GraphVisitor_a13d>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_a13d>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_4d1c = __Cr___optional_copy_base_8e90d<
    CatchScopeImpl<Assembler_GraphVisitor_d259>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_d259>>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_c910 = __Cr___optional_copy_base_8e90d<
    CatchScopeImpl<Assembler_GraphVisitor_c47c>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_c47c>>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_0279 = __Cr___optional_copy_base_8e90d<
    CatchScopeImpl<Assembler_GraphVisitor_bef9>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_bef9>>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_55e2 = __Cr___optional_copy_base_8e90d<
    CatchScopeImpl<Assembler_GraphVisitor_WasmRevecReducer>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_WasmRevecReducer>>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_3805 = __Cr___optional_copy_base_8e90d<
    CatchScopeImpl<Assembler_GraphVisitor_WasmShuffleReducer>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_WasmShuffleReducer>>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_a89c = __Cr___optional_copy_base_8e90d<
    CatchScopeImpl<Assembler_GraphVisitor>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor>>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_9778 = __Cr___optional_copy_base_8e90d<
    CatchScopeImpl<Assembler_ReschedulingReducer_GraphVisitor>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_ReschedulingReducer_GraphVisitor>>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_ecdd = __Cr___optional_copy_base_8e90d<
    CatchScopeImpl<Assembler_9a5c>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_9a5c>>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_FixedOpIndexSidetable_Liveness_0 = __Cr___optional_copy_base_8e90d<
    FixedOpIndexSidetable<u8>,
    __Cr___optional_destruct_base_85709<FixedOpIndexSidetable<u8>>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_MemoryAnalyzer_0 =
    __Cr___optional_copy_base_8e90d<MemoryAnalyzer, __Cr___optional_destruct_base_85709<MemoryAnalyzer>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_PipelineData_0 =
    __Cr___optional_copy_base_8e90d<PipelineData, __Cr___optional_destruct_base_85709<PipelineData>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_UseMap_0 =
    __Cr___optional_copy_base_8e90d<UseMap, __Cr___optional_destruct_base_85709<UseMap>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_CodegenComponent_0 =
    __Cr___optional_copy_base_8e90d<CodegenComponent, __Cr___optional_destruct_base_85709<CodegenComponent>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_GraphComponent_0 =
    __Cr___optional_copy_base_8e90d<GraphComponent, __Cr___optional_destruct_base_85709<GraphComponent>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_InstructionComponent_0 =
    __Cr___optional_copy_base_8e90d<InstructionComponent, __Cr___optional_destruct_base_85709<InstructionComponent>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_RegisterComponent_0 =
    __Cr___optional_copy_base_8e90d<RegisterComponent, __Cr___optional_destruct_base_85709<RegisterComponent>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_ContextScope_0 = __Cr___optional_copy_base_8e90d<
    BytecodeGenerator_ContextScope,
    __Cr___optional_destruct_base_85709<BytecodeGenerator_ContextScope>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_CurrentScope_0 = __Cr___optional_copy_base_8e90d<
    BytecodeGenerator_CurrentScope,
    __Cr___optional_destruct_base_85709<BytecodeGenerator_CurrentScope>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_HoleCheckElisionScope_0 = __Cr___optional_copy_base_8e90d<
    BytecodeGenerator_HoleCheckElisionScope,
    __Cr___optional_destruct_base_85709<BytecodeGenerator_HoleCheckElisionScope>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_BasicBlockRef_0 =
    __Cr___optional_copy_base_8e90d<BasicBlockRef, __Cr___optional_destruct_base_48189<BasicBlockRef>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_MaglevGraphLabellerScope_0 = __Cr___optional_copy_base_8e90d<
    MaglevGraphLabellerScope,
    __Cr___optional_destruct_base_85709<MaglevGraphLabellerScope>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_LoopInfo_0 = __Cr___optional_copy_base_8e90d<
    MaglevLoopPeeler_LoopInfo,
    __Cr___optional_destruct_base_85709<MaglevLoopPeeler_LoopInfo>,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_copy_base_PendingSplice_0_23e11 = __Cr___optional_copy_base_8e90d<
    MaglevReducer_PendingSplice<MaglevGraphBuilder>,
    __Cr___optional_destruct_base_85709<MaglevReducer_PendingSplice<MaglevGraphBuilder>>,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_copy_base_PendingSplice_0_f4889 = __Cr___optional_copy_base_8e90d<
    MaglevReducer_PendingSplice<MaglevGraphOptimizer>,
    __Cr___optional_destruct_base_85709<MaglevReducer_PendingSplice<MaglevGraphOptimizer>>,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_copy_base_PendingSplice_0_387b6 = __Cr___optional_copy_base_8e90d<
    MaglevReducer_PendingSplice<MaglevPhiRepresentationSelector>,
    __Cr___optional_destruct_base_85709<MaglevReducer_PendingSplice<MaglevPhiRepresentationSelector>>,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_copy_base_PendingSplice_0_feb5c = __Cr___optional_copy_base_8e90d<
    MaglevReducer_PendingSplice<MaglevRangeVerificationProcessor>,
    __Cr___optional_destruct_base_85709<MaglevReducer_PendingSplice<MaglevRangeVerificationProcessor>>,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_copy_base_PendingSplice_0_4940a = __Cr___optional_copy_base_8e90d<
    MaglevReducer_PendingSplice<RecomputeKnownNodeAspectsProcessor>,
    __Cr___optional_destruct_base_85709<MaglevReducer_PendingSplice<RecomputeKnownNodeAspectsProcessor>>,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_copy_base_PendingSplice_0_5bcab = __Cr___optional_copy_base_8e90d<
    MaglevReducer_PendingSplice<TruncationProcessor>,
    __Cr___optional_destruct_base_85709<MaglevReducer_PendingSplice<TruncationProcessor>>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_Label_0 = __Cr___optional_copy_base_8e90d<
    SubgraphBase_Label<MaglevGraphBuilder_MaglevSubGraphBuilder, MaglevGraphBuilder>,
    __optional_destruct_base_Label_0,
>;

#[cfg(feature = "torque_base")]
pub type __optional_copy_base_AnnotationParameter_0 =
    __Cr___optional_copy_base_8e90d<AnnotationParameter, __Cr___optional_destruct_base_85709<AnnotationParameter>>;

#[cfg(feature = "torque_base")]
pub type __optional_copy_base_Binding_LocalLabel_0 =
    __Cr___optional_copy_base_8e90d<Binding<LocalLabel>, __Cr___optional_destruct_base_85709<Binding<LocalLabel>>>;

#[cfg(feature = "torque_base")]
pub type __optional_copy_base_BitField_0 =
    __Cr___optional_copy_base_8e90d<BitField, __Cr___optional_destruct_base_85709<BitField>>;

#[cfg(feature = "torque_base")]
pub type __optional_copy_base_CfgAssembler_0 =
    __Cr___optional_copy_base_8e90d<CfgAssembler, __Cr___optional_destruct_base_85709<CfgAssembler>>;

#[cfg(feature = "torque_base")]
pub type __optional_copy_base_ImplicitParameters_0 =
    __Cr___optional_copy_base_8e90d<ImplicitParameters, __Cr___optional_destruct_base_85709<ImplicitParameters>>;

#[cfg(feature = "torque_base")]
pub type __optional_copy_base_LocationReference_0 =
    __Cr___optional_copy_base_8e90d<LocationReference, __Cr___optional_destruct_base_85709<LocationReference>>;

#[cfg(feature = "torque_base")]
pub type __optional_copy_base_NameAndType_0 =
    __Cr___optional_copy_base_8e90d<NameAndType, __Cr___optional_destruct_base_85709<NameAndType>>;

#[cfg(feature = "torque_base")]
pub type __optional_copy_base_ParseResult_0 =
    __Cr___optional_copy_base_8e90d<ParseResult, __Cr___optional_destruct_base_85709<ParseResult>>;

#[cfg(feature = "torque_base")]
pub type __optional_copy_base_SourceFileMap_0 =
    __Cr___optional_copy_base_8e90d<SourceFileMap, __Cr___optional_destruct_base_85709<SourceFileMap>>;

#[cfg(feature = "torque_base")]
pub type __optional_copy_base_SpecializationKey_GenericType_0 = __Cr___optional_copy_base_8e90d<
    SpecializationKey<GenericType>,
    __Cr___optional_destruct_base_85709<SpecializationKey<GenericType>>,
>;

#[cfg(feature = "torque_base")]
pub type __optional_copy_base_Stack_const_Type_ptr_0 = __Cr___optional_copy_base_8e90d<
    Stack<*const crate::src::torque::types::Type>,
    __Cr___optional_destruct_base_85709<Stack<*const crate::src::torque::types::Type>>,
>;

#[cfg(feature = "torque_base")]
impl<T: Copy> __Cr___optional_copy_base_8e90d<Stack<T>, __Cr___optional_destruct_base_85709<Stack<T>>> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_297c7(p1: in_place_t, p2: *mut Stack<T>) -> Self {
        Self { base: __optional_storage_base::<Stack<T>, __Cr___optional_destruct_base_85709<Stack<T>>>::__Cr_new_in_place_t_T_6b375(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_d6d1b(this: *mut Self) {
        __optional_storage_base::<Stack<T>, __Cr___optional_destruct_base_85709<Stack<T>>>::__Cr_dtor_8c5d1(
            this as *mut __optional_storage_base<Stack<T>, __Cr___optional_destruct_base_85709<Stack<T>>>,
        );
    }
}

#[cfg(feature = "torque_base")]
pub type __optional_copy_base_Stack_string_0 =
    __Cr___optional_copy_base_8e90d<Stack<string>, __Cr___optional_destruct_base_85709<Stack<string>>>;

#[cfg(feature = "torque_base")]
pub type __optional_copy_base_Stack_DefinitionLocation_0 = __Cr___optional_copy_base_8e90d<
    Stack<DefinitionLocation>,
    __Cr___optional_destruct_base_85709<Stack<DefinitionLocation>>,
>;

#[cfg(feature = "torque_base")]
pub type __optional_copy_base_TorqueMessage_0 =
    __Cr___optional_copy_base_8e90d<TorqueMessage, __Cr___optional_destruct_base_85709<TorqueMessage>>;

#[cfg(feature = "torque_base")]
pub type __optional_copy_base_VisitResult_0 =
    __Cr___optional_copy_base_8e90d<VisitResult, __Cr___optional_destruct_base_85709<VisitResult>>;

#[cfg(feature = "torque_base")]
pub type __optional_copy_base_IncludeGuardScope_0 =
    __Cr___optional_copy_base_8e90d<IncludeGuardScope, __Cr___optional_destruct_base_85709<IncludeGuardScope>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_CompileLazyTimingScope_0 = __Cr___optional_copy_base_8e90d<
    CompileLazyTimingScope,
    __Cr___optional_destruct_base_85709<CompileLazyTimingScope>,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_TraceFunctionExit_0 = __Cr___optional_copy_base_8e90d<
    LiftoffCompiler_TraceFunctionExit,
    __Cr___optional_destruct_base_85709<LiftoffCompiler_TraceFunctionExit>,
>;

#[cfg(feature = "unittests")]
pub type __optional_copy_base_CodeSpaceWriteScope_0 =
    __Cr___optional_copy_base_8e90d<CodeSpaceWriteScope, __Cr___optional_destruct_base_85709<CodeSpaceWriteScope>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_CompilationEnv_0 =
    __Cr___optional_copy_base_8e90d<CompilationEnv, __Cr___optional_destruct_base_85709<CompilationEnv>>;

#[cfg(feature = "testing")]
pub type __optional_copy_base_WasmCompilationResult_0 =
    __Cr___optional_copy_base_8e90d<WasmCompilationResult, __Cr___optional_destruct_base_85709<WasmCompilationResult>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_GeneratorRecursionScope_0 = __Cr___optional_copy_base_8e90d<
    BodyGen_GeneratorRecursionScope,
    __Cr___optional_destruct_base_85709<BodyGen_GeneratorRecursionScope>,
>;

#[cfg(feature = "testing")]
pub type __optional_copy_base_ExecutionResult_0 =
    __Cr___optional_copy_base_8e90d<ExecutionResult, __Cr___optional_destruct_base_85709<ExecutionResult>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_String16_0 =
    __Cr___optional_copy_base_8e90d<String16, __Cr___optional_destruct_base_85709<String16>>;

#[cfg(feature = "v8")]
pub type __optional_copy_base_Binary_0 =
    __Cr___optional_copy_base_8e90d<Binary, __Cr___optional_destruct_base_85709<Binary>>;

impl<_Tp: Copy> __Cr___optional_copy_base_8e90d<_Tp, __Cr___optional_destruct_base_48189<_Tp>> {
    #[inline]
    pub unsafe fn __Cr_new_80daf() -> Self {
        Self {
            base: __optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr_new_fc631(),
            _of: std::marker::PhantomData,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___optional_move_base_2a4f5<_Tp, T> {
    pub base: T,
    pub _of: std::marker::PhantomData<_Tp>,
}

pub type __Cr___optional_move_base_Type_1_0381d =
    __Cr___optional_move_base_2a4f5<i32, __Cr___optional_copy_base_def05<i32>>;

impl<_Tp: Copy> __Cr___optional_move_base_2a4f5<_Tp, __Cr___optional_copy_base_def05<_Tp>> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_f76c5(p1: in_place_t, p2: _Tp) -> Self {
        Self {
            base: __Cr___optional_copy_base_def05::<_Tp>::__Cr_new_in_place_t_T_80801(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_8fe6b() -> Self {
        Self { base: __Cr___optional_copy_base_def05::<_Tp>::__Cr_new_c4827(), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_T_720f9(this: *mut Self, p1: *mut Self) -> *mut Self {
        __Cr___optional_copy_base_def05::<_Tp>::__Cr_op_assign_T_55be5(
            this as *mut __Cr___optional_copy_base_def05<_Tp>,
            p1 as *mut __Cr___optional_copy_base_def05<_Tp>,
        );
        this
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __Cr___optional_copy_base_def05::<_Tp>::ctor(this as *mut __Cr___optional_copy_base_def05<_Tp>);
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_T_fed2f(this: *mut Self, p1: *const Self) -> *mut Self {
        __Cr___optional_copy_base_def05::<_Tp>::__Cr_op_assign_T_8243f(
            this as *mut __Cr___optional_copy_base_def05<_Tp>,
            p1 as *const __Cr___optional_copy_base_def05<_Tp>,
        );
        this
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_38bb7(p1: in_place_t, p2: *const _Tp) -> Self {
        Self {
            base: __Cr___optional_copy_base_def05::<_Tp>::__Cr_new_in_place_t_T_e2a03(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_6025b(p1: in_place_t, p2: *mut _Tp) -> Self {
        Self {
            base: __Cr___optional_copy_base_def05::<_Tp>::__Cr_new_in_place_t_T_c0b7d(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __Cr___optional_move_base_Type_1_0381d {
    #[inline]
    pub unsafe fn __Cr_new_0ca37() -> Self {
        Self { base: __Cr___optional_copy_base_def05::<i32>::__Cr_new_7aca9(), _of: std::marker::PhantomData }
    }
}

pub type __optional_move_base_Duration_1 =
    __Cr___optional_move_base_2a4f5<Duration, __Cr___optional_copy_base_def05<Duration>>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_Span_const_IRObject_1 = __Cr___optional_move_base_2a4f5<
    Span<IRObject, *const IRObject>,
    __Cr___optional_copy_base_def05<Span<IRObject, *const IRObject>>,
>;

pub type __optional_move_base_bool_1 = __Cr___optional_move_base_2a4f5<bool, __Cr___optional_copy_base_def05<bool>>;

pub type __optional_move_base_i8_1 = __Cr___optional_move_base_2a4f5<i8, __Cr___optional_copy_base_def05<i8>>;

impl __optional_move_base_i8_1 {
    #[inline]
    pub unsafe fn __Cr_new_6669d() -> Self {
        Self { base: __Cr___optional_copy_base_def05::<i8>::__Cr_new_0ddf3(), _of: std::marker::PhantomData }
    }
}

#[cfg(feature = "v8")]
pub type __optional_move_base_6103 = __Cr___optional_move_base_2a4f5<
    *const CompilationDependency,
    __Cr___optional_copy_base_def05<*const CompilationDependency>,
>;

impl<T: Copy> __Cr___optional_move_base_2a4f5<*const T, __Cr___optional_copy_base_def05<*const T>> {
    #[inline]
    pub unsafe fn __Cr_new_3349b() -> Self {
        Self { base: __Cr___optional_copy_base_def05::<*const T>::__Cr_new_ced2f(), _of: std::marker::PhantomData }
    }
}

#[cfg(feature = "v8")]
pub type __optional_move_base_const_FieldInfo_ptr_1 = __Cr___optional_move_base_2a4f5<
    *const LoadElimination_FieldInfo,
    __Cr___optional_copy_base_def05<*const LoadElimination_FieldInfo>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_const_Operator_ptr_1 =
    __Cr___optional_move_base_2a4f5<*const Operator, __Cr___optional_copy_base_def05<*const Operator>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_const_Simd128ReplaceLaneOp_ptr_1 = __Cr___optional_move_base_2a4f5<
    *const Simd128ReplaceLaneOp,
    __Cr___optional_copy_base_def05<*const Simd128ReplaceLaneOp>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_const_Simd128ShuffleOp_ptr_1 =
    __Cr___optional_move_base_2a4f5<*const Simd128ShuffleOp, __Cr___optional_copy_base_def05<*const Simd128ShuffleOp>>;

#[cfg(feature = "torque_base")]
pub type __optional_move_base_const_AggregateType_ptr_1 =
    __Cr___optional_move_base_2a4f5<*const AggregateType, __Cr___optional_copy_base_def05<*const AggregateType>>;

#[cfg(feature = "torque_base")]
pub type __optional_move_base_const_Callable_ptr_1 =
    __Cr___optional_move_base_2a4f5<*const Callable, __Cr___optional_copy_base_def05<*const Callable>>;

#[cfg(feature = "torque_base")]
pub type __optional_move_base_const_ClassType_ptr_1 =
    __Cr___optional_move_base_2a4f5<*const ClassType, __Cr___optional_copy_base_def05<*const ClassType>>;

#[cfg(feature = "torque_base")]
pub type __optional_move_base_252d = __Cr___optional_move_base_2a4f5<
    *const SpecializationDeclaration,
    __Cr___optional_copy_base_def05<*const SpecializationDeclaration>,
>;

#[cfg(feature = "torque_base")]
pub type __optional_move_base_const_StructType_ptr_1 =
    __Cr___optional_move_base_2a4f5<*const StructType, __Cr___optional_copy_base_def05<*const StructType>>;

#[cfg(feature = "torque_base")]
pub type __optional_move_base_const_Type_ptr_1 = __Cr___optional_move_base_2a4f5<
    *const crate::src::torque::types::Type,
    __Cr___optional_copy_base_def05<*const crate::src::torque::types::Type>,
>;

pub type __optional_move_base_const_void_ptr_1 =
    __Cr___optional_move_base_2a4f5<*const rt::c_void, __Cr___optional_copy_base_def05<*const rt::c_void>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_StackStartMarker_1 =
    __Cr___optional_move_base_2a4f5<StackStartMarker, __Cr___optional_copy_base_def05<StackStartMarker>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_BasePage_ptr_1 =
    __Cr___optional_move_base_2a4f5<*mut BasePage, __Cr___optional_copy_base_def05<*mut BasePage>>;

impl<T: Copy> __Cr___optional_move_base_2a4f5<*mut T, __Cr___optional_copy_base_def05<*mut T>> {
    #[inline]
    pub unsafe fn __Cr_new_5c8a9() -> Self {
        Self { base: __Cr___optional_copy_base_def05::<*mut T>::__Cr_new_a7e81(), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_9e069<U: Copy>(p1: in_place_t, p2: *mut U) -> Self {
        Self {
            base: __Cr___optional_copy_base_def05::<*mut T>::__Cr_new_in_place_t_T_54ccd::<U>(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type __optional_move_base_CollectionType_1 =
    __Cr___optional_move_base_2a4f5<u8, __Cr___optional_copy_base_def05<u8>>;

impl __optional_move_base_CollectionType_1 {
    #[inline]
    pub unsafe fn __Cr_new_43809() -> Self {
        Self { base: __Cr___optional_copy_base_def05::<u8>::__Cr_new_092d5(), _of: std::marker::PhantomData }
    }
}

#[cfg(feature = "v8")]
pub type __Cr___optional_move_base_MemoryRegion_1_82947 = __Cr___optional_move_base_2a4f5<
    crate::src::heap::cppgc_internal::page_memory::MemoryRegion,
    __Cr___optional_copy_base_def05<crate::src::heap::cppgc_internal::page_memory::MemoryRegion>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_GCCycle_1 =
    __Cr___optional_move_base_2a4f5<MetricRecorder_GCCycle, __Cr___optional_copy_base_def05<MetricRecorder_GCCycle>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_MainThreadIncrementalMark_1 = __Cr___optional_move_base_2a4f5<
    MetricRecorder_MainThreadIncrementalMark,
    __Cr___optional_copy_base_def05<MetricRecorder_MainThreadIncrementalMark>,
>;

pub type __optional_move_base_f64_1 = __Cr___optional_move_base_2a4f5<f64, __Cr___optional_copy_base_def05<f64>>;

pub type __optional_move_base_f32_1 = __Cr___optional_move_base_2a4f5<f32, __Cr___optional_copy_base_def05<f32>>;

pub type __optional_move_base_ElementOfImplCorpusType_1 =
    __Cr___optional_move_base_2a4f5<usize, __Cr___optional_copy_base_def05<usize>>;

impl __optional_move_base_ElementOfImplCorpusType_1 {
    #[inline]
    pub unsafe fn __Cr_new_44cf9() -> Self {
        Self { base: __Cr___optional_copy_base_def05::<usize>::__Cr_new_39eeb(), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_i32_ref_f60bd(p1: in_place_t, p2: i32) -> Self {
        Self {
            base: __Cr___optional_copy_base_def05::<usize>::__Cr_new_in_place_t_i32_ref_f8f7b(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "unittests")]
pub type __optional_move_base_Edge_1 =
    __Cr___optional_move_base_2a4f5<RegexpDFA_Edge, __Cr___optional_copy_base_def05<RegexpDFA_Edge>>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_ThreadStackInfo_1 =
    __Cr___optional_move_base_2a4f5<ThreadStackInfo, __Cr___optional_copy_base_def05<ThreadStackInfo>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_ActiveSystemPages_1 =
    __Cr___optional_move_base_2a4f5<ActiveSystemPages, __Cr___optional_copy_base_def05<ActiveSystemPages>>;

pub type __optional_move_base_isize_1 = __Cr___optional_move_base_2a4f5<isize, __Cr___optional_copy_base_def05<isize>>;

#[cfg(feature = "redline")]
pub type __optional_move_base_KnownKey_1 =
    __Cr___optional_move_base_2a4f5<KnownKey, __Cr___optional_copy_base_def05<KnownKey>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_344b = __Cr___optional_move_base_2a4f5<
    allocator<__Cr_pair_const_i32_GapMoveTargets_a75c9>,
    __Cr___optional_copy_base_def05<allocator<__Cr_pair_const_i32_GapMoveTargets_a75c9>>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_ce3b = __Cr___optional_move_base_2a4f5<
    allocator_pair_const_i32_GapMoveTargets,
    __Cr___optional_copy_base_def05<allocator_pair_const_i32_GapMoveTargets>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_302d = __Cr___optional_move_base_2a4f5<
    allocator<__Cr_pair_const_i32_GapMoveTargets_11e30>,
    __Cr___optional_copy_base_def05<allocator<__Cr_pair_const_i32_GapMoveTargets_11e30>>,
>;

pub type __optional_move_base_array_i32_4_1 =
    __Cr___optional_move_base_2a4f5<__Cr_array_b7f31<i32, 4>, __optional_copy_base_array_i32_4_1>;

pub type __optional_move_base_array_u8_16_1 =
    __Cr___optional_move_base_2a4f5<__Cr_array_b7f31<u8, 16>, __optional_copy_base_array_u8_16_1>;

pub type __optional_move_base_optional_Value_1 = __Cr___optional_move_base_2a4f5<
    __Cr_optional_15d95<u32>,
    __Cr___optional_copy_base_def05<__Cr_optional_15d95<u32>>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_optional_Unit_1 = __Cr___optional_move_base_2a4f5<
    __Cr_optional_15d95<temporal_rs_Unit>,
    __Cr___optional_copy_base_def05<__Cr_optional_15d95<temporal_rs_Unit>>,
>;

pub type __optional_move_base_optional_usize_1 = __Cr___optional_move_base_2a4f5<
    __Cr_optional_15d95<usize>,
    __Cr___optional_copy_base_def05<__Cr_optional_15d95<usize>>,
>;

pub type __optional_move_base_pair_i32_i32_1 =
    __Cr___optional_move_base_2a4f5<pair<i32, i32>, __optional_copy_base_pair_i32_i32_1>;

pub type __optional_move_base_pair_u32_u32_1 =
    __Cr___optional_move_base_2a4f5<pair<u32, u32>, __optional_copy_base_pair_u32_u32_1>;

pub type __optional_move_base_pair_usize_usize_1 =
    __Cr___optional_move_base_2a4f5<pair<usize, usize>, __optional_copy_base_pair_usize_usize_1>;

#[cfg(feature = "v8")]
pub type __optional_move_base_4196 =
    __Cr___optional_move_base_2a4f5<pair<MaybeObjectHandle, MaybeObjectHandle>, __optional_copy_base_19c8>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_base_pair_Segment_FreelistHead_1_c011c = __Cr___optional_move_base_2a4f5<
    __Cr_pair_Segment_FreelistHead_6d28f,
    __Cr___optional_copy_base_def05<__Cr_pair_Segment_FreelistHead_6d28f>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_pair_Segment_CompactionResult_1 = __Cr___optional_move_base_2a4f5<
    pair_Segment_CompactionResult,
    __Cr___optional_copy_base_def05<pair_Segment_CompactionResult>,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_base_pair_Segment_FreelistHead_1_c5ff6 = __Cr___optional_move_base_2a4f5<
    __Cr_pair_Segment_FreelistHead_a23c3,
    __Cr___optional_copy_base_def05<__Cr_pair_Segment_FreelistHead_a23c3>,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_base_pair_Segment_FreelistHead_1_45310 = __Cr___optional_move_base_2a4f5<
    __Cr_pair_Segment_FreelistHead_82fbf,
    __Cr___optional_copy_base_def05<__Cr_pair_Segment_FreelistHead_82fbf>,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_base_pair_Segment_FreelistHead_1_724e3 = __Cr___optional_move_base_2a4f5<
    __Cr_pair_Segment_FreelistHead_c558a,
    __Cr___optional_copy_base_def05<__Cr_pair_Segment_FreelistHead_c558a>,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_base_pair_Segment_FreelistHead_1_f0d8e = __Cr___optional_move_base_2a4f5<
    __Cr_pair_Segment_FreelistHead_150a1,
    __Cr___optional_copy_base_def05<__Cr_pair_Segment_FreelistHead_150a1>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_pair_ContextRef_usize_1 =
    __Cr___optional_move_base_2a4f5<pair<ContextRef, usize>, __optional_copy_base_pair_ContextRef_usize_1>;

#[cfg(feature = "v8")]
pub type __optional_move_base_pair_Node_ptr_u32_1 =
    __Cr___optional_move_base_2a4f5<pair<*mut Node, u32>, __optional_copy_base_pair_Node_ptr_u32_1>;

#[cfg(feature = "v8")]
pub type __optional_move_base_pair_Node_ptr_usize_1 =
    __Cr___optional_move_base_2a4f5<pair<*mut Node, usize>, __optional_copy_base_pair_Node_ptr_usize_1>;

#[cfg(feature = "v8")]
pub type __optional_move_base_pair_UseInterval_UseInterval_1 = __Cr___optional_move_base_2a4f5<
    pair<UseInterval, UseInterval>,
    __optional_copy_base_pair_UseInterval_UseInterval_1,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_pair_ModuleTypeIndex_u32_1 =
    __Cr___optional_move_base_2a4f5<pair<ModuleTypeIndex, u32>, __optional_copy_base_pair_ModuleTypeIndex_u32_1>;

pub type __optional_move_base_string_view_1 =
    __Cr___optional_move_base_2a4f5<basic_string_view<i8, char_traits_i8>, __optional_copy_base_string_view_1>;

impl __optional_move_base_string_view_1 {
    #[inline]
    pub unsafe fn new_in_place_t_i8_array_ref<const N: usize>(p1: in_place_t, p2: *const [i8; N]) -> Self {
        Self {
            base: __optional_copy_base_string_view_1::new_in_place_t_i8_array_ref::<N>(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

pub type __optional_move_base_tuple_1 =
    __Cr___optional_move_base_2a4f5<__Cr_tuple_ae173, __Cr___optional_copy_base_def05<__Cr_tuple_ae173>>;

pub type __optional_move_base_tuple_bool_1 =
    __Cr___optional_move_base_2a4f5<__Cr_tuple_39ed7<bool>, __Cr___optional_copy_base_def05<__Cr_tuple_39ed7<bool>>>;

pub type __optional_move_base_tuple_i8_1 =
    __Cr___optional_move_base_2a4f5<__Cr_tuple_39ed7<i8>, __Cr___optional_copy_base_def05<__Cr_tuple_39ed7<i8>>>;

pub type __optional_move_base_tuple_f64_1 =
    __Cr___optional_move_base_2a4f5<__Cr_tuple_39ed7<f64>, __Cr___optional_copy_base_def05<__Cr_tuple_39ed7<f64>>>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_0bb5 =
    __Cr___optional_move_base_2a4f5<tuple_59c5, __Cr___optional_copy_base_def05<tuple_59c5>>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_2b07 =
    __Cr___optional_move_base_2a4f5<tuple_cefd, __Cr___optional_copy_base_def05<tuple_cefd>>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_6f27 =
    __Cr___optional_move_base_2a4f5<tuple_225c, __Cr___optional_copy_base_def05<tuple_225c>>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_19ee = __Cr___optional_move_base_2a4f5<
    tuple_ElementOfImplCorpusType_u8,
    __Cr___optional_copy_base_def05<tuple_ElementOfImplCorpusType_u8>,
>;

pub type __optional_move_base_tuple_ElementOfImplCorpusType_1 =
    __Cr___optional_move_base_2a4f5<__Cr_tuple_39ed7<usize>, __Cr___optional_copy_base_def05<__Cr_tuple_39ed7<usize>>>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_tuple_i32_i32_tuple_i32_1 =
    __Cr___optional_move_base_2a4f5<tuple_i32_i32_tuple_i32, __Cr___optional_copy_base_def05<tuple_i32_i32_tuple_i32>>;

pub type __optional_move_base_tuple_i32_1 =
    __Cr___optional_move_base_2a4f5<__Cr_tuple_39ed7<i32>, __Cr___optional_copy_base_def05<__Cr_tuple_39ed7<i32>>>;

pub type __optional_move_base_tuple_array_i32_4_1 =
    __Cr___optional_move_base_2a4f5<tuple_array_i32_4, __Cr___optional_copy_base_def05<tuple_array_i32_4>>;

pub type __optional_move_base_4878 =
    __Cr___optional_move_base_2a4f5<__Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>, __optional_copy_base_405f>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_d340 = __Cr___optional_move_base_2a4f5<
    __Cr_tuple_39ed7<tuple_f893>,
    __Cr___optional_copy_base_def05<__Cr_tuple_39ed7<tuple_f893>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_8890 = __Cr___optional_move_base_2a4f5<
    __Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>,
    __Cr___optional_copy_base_def05<__Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_1756 =
    __Cr___optional_move_base_2a4f5<tuple_7caf, __Cr___optional_copy_base_def05<tuple_7caf>>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_b92c = __Cr___optional_move_base_2a4f5<
    __Cr_tuple_39ed7<variant_09ab>,
    __Cr___optional_copy_base_def05<__Cr_tuple_39ed7<variant_09ab>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_8706 =
    __Cr___optional_move_base_2a4f5<tuple_f893, __Cr___optional_copy_base_def05<tuple_f893>>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_tuple_variant_Flag_Flag_1 = __Cr___optional_move_base_2a4f5<
    __Cr_tuple_39ed7<variant_ExitCodeT_SignalT>,
    __Cr___optional_copy_base_def05<__Cr_tuple_39ed7<variant_ExitCodeT_SignalT>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_a7a2 = __Cr___optional_move_base_2a4f5<
    __Cr_tuple_273e7<u8, ElementOfImplCorpusType, __tuple_impl_2842>,
    __optional_copy_base_a83e,
>;

pub type __optional_move_base_tuple_u32_1 =
    __Cr___optional_move_base_2a4f5<__Cr_tuple_39ed7<u32>, __Cr___optional_copy_base_def05<__Cr_tuple_39ed7<u32>>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_tuple_V_Map_1 =
    __Cr___optional_move_base_2a4f5<__Cr_tuple_39ed7<V<Map>>, __optional_copy_base_tuple_V_Map_1>;

#[cfg(feature = "v8")]
pub type __optional_move_base_fe24 = __Cr___optional_move_base_2a4f5<
    tuple_V_Object_V_Word32_V_Word32,
    __Cr___optional_copy_base_def05<tuple_V_Object_V_Word32_V_Word32>,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_tuple_V_Word32_1 =
    __Cr___optional_move_base_2a4f5<tuple_V_Word32, __Cr___optional_copy_base_def05<tuple_V_Word32>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_tuple_V_Word64_1 =
    __Cr___optional_move_base_2a4f5<tuple_V_Word64, __Cr___optional_copy_base_def05<tuple_V_Word64>>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_34f8 = __Cr___optional_move_base_2a4f5<
    variant_i8_ElementOfImplCorpusType,
    __Cr___optional_copy_base_def05<variant_i8_ElementOfImplCorpusType>,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_e052 =
    __Cr___optional_move_base_2a4f5<variant_ede0, __Cr___optional_copy_base_def05<variant_ede0>>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_953e = __Cr___optional_move_base_2a4f5<
    __Cr_variant_38731<ElementOfImplCorpusType, i32, __union_0_0_ElementOfImplCorpusType_i32>,
    __optional_copy_base_5008,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_9c06 = __Cr___optional_move_base_2a4f5<
    variant_ElementOfImplCorpusType_u32,
    __Cr___optional_copy_base_def05<variant_ElementOfImplCorpusType_u32>,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_0f76 =
    __Cr___optional_move_base_2a4f5<variant_09ab, __Cr___optional_copy_base_def05<variant_09ab>>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_712c =
    __Cr___optional_move_base_2a4f5<variant_1f78, __Cr___optional_copy_base_def05<variant_1f78>>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_variant_Flag_Flag_1 = __Cr___optional_move_base_2a4f5<
    variant_ExitCodeT_SignalT,
    __Cr___optional_copy_base_def05<variant_ExitCodeT_SignalT>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_AnyCalendarKind_1 = __Cr___optional_move_base_2a4f5<
    temporal_rs_AnyCalendarKind,
    __Cr___optional_copy_base_def05<temporal_rs_AnyCalendarKind>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_ArithmeticOverflow_1 = __Cr___optional_move_base_2a4f5<
    temporal_rs_ArithmeticOverflow,
    __Cr___optional_copy_base_def05<temporal_rs_ArithmeticOverflow>,
>;

#[cfg(feature = "v8")]
impl __optional_move_base_ArithmeticOverflow_1 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Value_ref_b43d5(p1: in_place_t, p2: ArithmeticOverflow_Value) -> Self {
        Self {
            base:
                __Cr___optional_copy_base_def05::<temporal_rs_ArithmeticOverflow>::__Cr_new_in_place_t_Value_ref_27f03(
                    p1, p2,
                ),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
pub type __optional_move_base_Disambiguation_1 = __Cr___optional_move_base_2a4f5<
    temporal_rs_Disambiguation,
    __Cr___optional_copy_base_def05<temporal_rs_Disambiguation>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_DisplayCalendar_1 = __Cr___optional_move_base_2a4f5<
    temporal_rs_DisplayCalendar,
    __Cr___optional_copy_base_def05<temporal_rs_DisplayCalendar>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_DisplayOffset_1 = __Cr___optional_move_base_2a4f5<
    temporal_rs_DisplayOffset,
    __Cr___optional_copy_base_def05<temporal_rs_DisplayOffset>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_DisplayTimeZone_1 = __Cr___optional_move_base_2a4f5<
    temporal_rs_DisplayTimeZone,
    __Cr___optional_copy_base_def05<temporal_rs_DisplayTimeZone>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_OffsetDisambiguation_1 = __Cr___optional_move_base_2a4f5<
    temporal_rs_OffsetDisambiguation,
    __Cr___optional_copy_base_def05<temporal_rs_OffsetDisambiguation>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_PartialDate_1 =
    __Cr___optional_move_base_2a4f5<temporal_rs_PartialDate, __Cr___optional_copy_base_def05<temporal_rs_PartialDate>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_RoundingMode_1 = __Cr___optional_move_base_2a4f5<
    temporal_rs_RoundingMode,
    __Cr___optional_copy_base_def05<temporal_rs_RoundingMode>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_TemporalError_1 = __Cr___optional_move_base_2a4f5<
    temporal_rs_TemporalError,
    __Cr___optional_copy_base_def05<temporal_rs_TemporalError>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_TimeZone_1 =
    __Cr___optional_move_base_2a4f5<temporal_rs_TimeZone, __Cr___optional_copy_base_def05<temporal_rs_TimeZone>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_TransitionDirection_1 = __Cr___optional_move_base_2a4f5<
    temporal_rs_TransitionDirection,
    __Cr___optional_copy_base_def05<temporal_rs_TransitionDirection>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_Unit_1 =
    __Cr___optional_move_base_2a4f5<temporal_rs_Unit, __Cr___optional_copy_base_def05<temporal_rs_Unit>>;

pub type __optional_move_base_Value_1 = __Cr___optional_move_base_2a4f5<u32, __Cr___optional_copy_base_def05<u32>>;

impl __optional_move_base_Value_1 {
    #[inline]
    pub unsafe fn __Cr_new_eb7bd() -> Self {
        Self { base: __Cr___optional_copy_base_def05::<u32>::__Cr_new_f6451(), _of: std::marker::PhantomData }
    }
}

pub type __optional_move_base_u16_1 = __Cr___optional_move_base_2a4f5<u16, __Cr___optional_copy_base_def05<u16>>;

impl __optional_move_base_u16_1 {
    #[inline]
    pub unsafe fn __Cr_new_31029() -> Self {
        Self { base: __Cr___optional_copy_base_def05::<u16>::__Cr_new_5c0bf(), _of: std::marker::PhantomData }
    }
}

#[cfg(feature = "v8")]
pub type __optional_move_base_ErrorInfo_1 = __Cr___optional_move_base_2a4f5<
    ObjectVisitorDeepFreezer_ErrorInfo,
    __Cr___optional_copy_base_def05<ObjectVisitorDeepFreezer_ErrorInfo>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_ScriptOrigin_1 =
    __Cr___optional_move_base_2a4f5<ScriptOrigin, __Cr___optional_copy_base_def05<ScriptOrigin>>;

pub type __optional_move_base_SharedMemoryHandle_1 =
    __Cr___optional_move_base_2a4f5<SharedMemoryHandle, __Cr___optional_copy_base_def05<SharedMemoryHandle>>;

pub type __optional_move_base_AddressRegion_1 =
    __Cr___optional_move_base_2a4f5<AddressRegion, __Cr___optional_copy_base_def05<AddressRegion>>;

pub type __optional_move_base_AddressSpaceReservation_1 =
    __Cr___optional_move_base_2a4f5<AddressSpaceReservation, __Cr___optional_copy_base_def05<AddressSpaceReservation>>;

pub type __optional_move_base_Flags_Flag_u32_1 =
    __Cr___optional_move_base_2a4f5<Flags<u32, u32>, __optional_copy_base_Flags_Flag_u32_1>;

pub type __optional_move_base_Flags_1 = __Cr___optional_move_base_2a4f5<Flags<i32, i32>, __optional_copy_base_Flags_1>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_base_FunctionRef_fn_1_ff5f8 = __Cr___optional_move_base_2a4f5<
    base_FunctionRef_fn_4e4b8,
    __Cr___optional_copy_base_def05<base_FunctionRef_fn_4e4b8>,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_base_FunctionRef_fn_1_d0d90 = __Cr___optional_move_base_2a4f5<
    base_FunctionRef_fn_84929,
    __Cr___optional_copy_base_def05<base_FunctionRef_fn_84929>,
>;

pub type __Cr___optional_move_base_MemoryRegion_1_b8ca4 =
    __Cr___optional_move_base_2a4f5<MemoryRegion, __Cr___optional_copy_base_def05<MemoryRegion>>;

impl __Cr___optional_move_base_MemoryRegion_1_b8ca4 {
    #[inline]
    pub unsafe fn ctor_in_place_t(this: *mut Self, p1: in_place_t, p2: *mut MemoryRegion) {
        __Cr___optional_copy_base_def05::<MemoryRegion>::ctor_in_place_t(
            this as *mut __Cr___optional_copy_base_def05<MemoryRegion>,
            p1,
            p2,
        );
    }
}

pub type __optional_move_base_MemoryRange_1 =
    __Cr___optional_move_base_2a4f5<OS_MemoryRange, __Cr___optional_copy_base_def05<OS_MemoryRange>>;

pub type __optional_move_base_RandomNumberGenerator_1 =
    __Cr___optional_move_base_2a4f5<RandomNumberGenerator, __Cr___optional_copy_base_def05<RandomNumberGenerator>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_JSDispatchHandle_1 = __Cr___optional_move_base_2a4f5<
    StrongAlias<JSDispatchHandleAliasTag, u32>,
    __optional_copy_base_JSDispatchHandle_1,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_ResizableFlag_1 =
    __Cr___optional_move_base_2a4f5<StrongAlias<ResizableFlagTag, bool>, __optional_copy_base_ResizableFlag_1>;

pub type __optional_move_base_TimeDelta_1 =
    __Cr___optional_move_base_2a4f5<TimeDelta, __Cr___optional_copy_base_def05<TimeDelta>>;

pub type __optional_move_base_TimeTicks_1 =
    __Cr___optional_move_base_2a4f5<TimeTicks, __Cr___optional_copy_base_def05<TimeTicks>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_Vector_usize_1 = __Cr___optional_move_base_2a4f5<
    base_Vector_02473<usize>,
    __Cr___optional_copy_base_def05<base_Vector_02473<usize>>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_UnmappedBody_1 = __Cr___optional_move_base_2a4f5<
    ReadOnlyHeapImageSerializer_UnmappedBody,
    __Cr___optional_copy_base_def05<ReadOnlyHeapImageSerializer_UnmappedBody>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_BytecodeOffset_1 =
    __Cr___optional_move_base_2a4f5<BytecodeOffset, __Cr___optional_copy_base_def05<BytecodeOffset>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_CFunctionWithSignature_1 =
    __Cr___optional_move_base_2a4f5<CFunctionWithSignature, __Cr___optional_copy_base_def05<CFunctionWithSignature>>;

#[cfg(feature = "mksnapshot")]
pub type __optional_move_base_CodeCommentsIterator_1 =
    __Cr___optional_move_base_2a4f5<CodeCommentsIterator, __Cr___optional_copy_base_def05<CodeCommentsIterator>>;

#[cfg(feature = "builtins")]
pub type __optional_move_base_CodeStubArguments_1 =
    __Cr___optional_move_base_2a4f5<CodeStubArguments, __Cr___optional_copy_base_def05<CodeStubArguments>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_DebugScriptScope_1 =
    __Cr___optional_move_base_2a4f5<DebugScriptScope, __Cr___optional_copy_base_def05<DebugScriptScope>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_c724 = __Cr___optional_move_base_2a4f5<
    DirectHandle<InternalizedString>,
    __Cr___optional_copy_base_def05<DirectHandle<InternalizedString>>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_DirectHandle_Map_1 =
    __Cr___optional_move_base_2a4f5<DirectHandle<Map>, __Cr___optional_copy_base_def05<DirectHandle<Map>>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_DisallowSandboxAccess_1 =
    __Cr___optional_move_base_2a4f5<DisallowSandboxAccess, __Cr___optional_copy_base_def05<DisallowSandboxAccess>>;

#[cfg(feature = "cctest")]
pub type __optional_move_base_EntrySourceLocation_1 =
    __Cr___optional_move_base_2a4f5<EntrySourceLocation, __Cr___optional_copy_base_def05<EntrySourceLocation>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_FeedbackNexus_1 =
    __Cr___optional_move_base_2a4f5<FeedbackNexus, __Cr___optional_copy_base_def05<FeedbackNexus>>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_Float32_1 =
    __Cr___optional_move_base_2a4f5<Float32, __Cr___optional_copy_base_def05<Float32>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_Float64_1 =
    __Cr___optional_move_base_2a4f5<Float64, __Cr___optional_copy_base_def05<Float64>>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_Handle_Map_1 =
    __Cr___optional_move_base_2a4f5<Handle<Map>, __Cr___optional_copy_base_def05<Handle<Map>>>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_Handle_Object_1 =
    __Cr___optional_move_base_2a4f5<Handle<Object>, __Cr___optional_copy_base_def05<Handle<Object>>>;

#[cfg(feature = "unittests")]
impl __optional_move_base_Handle_Object_1 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_d24b1<T: Copy>(p1: in_place_t, p2: Handle<T>) -> Self {
        Self {
            base: __Cr___optional_copy_base_def05::<Handle<Object>>::__Cr_new_in_place_t_T_f4cb5::<T>(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
pub type __optional_move_base_Handle_String__1 =
    __Cr___optional_move_base_2a4f5<Handle<String_>, __Cr___optional_copy_base_def05<Handle<String_>>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_HandlerTable_1 =
    __Cr___optional_move_base_2a4f5<HandlerTable, __Cr___optional_copy_base_def05<HandlerTable>>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_InternalIndex_1 =
    __Cr___optional_move_base_2a4f5<InternalIndex, __Cr___optional_copy_base_def05<InternalIndex>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_Isolate_ptr_1 =
    __Cr___optional_move_base_2a4f5<*mut Isolate, __Cr___optional_copy_base_def05<*mut Isolate>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_MachineType_1 =
    __Cr___optional_move_base_2a4f5<MachineType, __Cr___optional_copy_base_def05<MachineType>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_MaybeDirectHandle_JSArray_1 = __Cr___optional_move_base_2a4f5<
    MaybeDirectHandle<JSArray>,
    __Cr___optional_copy_base_def05<MaybeDirectHandle<JSArray>>,
>;

#[cfg(feature = "v8")]
impl<T: Copy>
    __Cr___optional_move_base_2a4f5<MaybeDirectHandle<T>, __Cr___optional_copy_base_def05<MaybeDirectHandle<T>>>
{
    #[inline]
    pub unsafe fn new_in_place_t_NullMaybeType_ref(p1: in_place_t, p2: NullMaybeType) -> Self {
        Self {
            base: __Cr___optional_copy_base_def05::<MaybeDirectHandle<T>>::new_in_place_t_NullMaybeType_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
pub type __optional_move_base_MaybeDirectHandle_String__1 = __Cr___optional_move_base_2a4f5<
    MaybeDirectHandle<String_>,
    __Cr___optional_copy_base_def05<MaybeDirectHandle<String_>>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_SmoothedBytesAndDuration_1 = __Cr___optional_move_base_2a4f5<
    MemoryBalancer_SmoothedBytesAndDuration,
    __Cr___optional_copy_base_def05<MemoryBalancer_SmoothedBytesAndDuration>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_DisallowHeapAccess_1 = __Cr___optional_move_base_2a4f5<
    internal_PerThreadAssertScopeEmpty_4cc17<false>,
    __Cr___optional_copy_base_def05<internal_PerThreadAssertScopeEmpty_4cc17<false>>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_DisallowGarbageCollection_1 = __Cr___optional_move_base_2a4f5<
    internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    __Cr___optional_copy_base_def05<internal_PerThreadAssertScopeEmpty_a2f5d<false>>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_AllowHandleDereference_1 = __Cr___optional_move_base_2a4f5<
    internal_PerThreadAssertScopeEmpty_b2a27<true, 4>,
    __optional_copy_base_AllowHandleDereference_1,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_Result__1 =
    __Cr___optional_move_base_2a4f5<PooledPage_Result_, __Cr___optional_copy_base_def05<PooledPage_Result_>>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_PropertyDetails_1 =
    __Cr___optional_move_base_2a4f5<PropertyDetails, __Cr___optional_copy_base_def05<PropertyDetails>>;

#[cfg(feature = "builtins")]
pub type __optional_move_base_DescriptorIndexNameValue_1 = __Cr___optional_move_base_2a4f5<
    PrototypeCheckAssembler_DescriptorIndexNameValue,
    __Cr___optional_copy_base_def05<PrototypeCheckAssembler_DescriptorIndexNameValue>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_RecyclingZoneAllocator_i32_1 = __Cr___optional_move_base_2a4f5<
    RecyclingZoneAllocator<i32>,
    __Cr___optional_copy_base_def05<RecyclingZoneAllocator<i32>>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_RecyclingZoneAllocator_usize_1 = __Cr___optional_move_base_2a4f5<
    RecyclingZoneAllocator<usize>,
    __Cr___optional_copy_base_def05<RecyclingZoneAllocator<usize>>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_Register_1 =
    __Cr___optional_move_base_2a4f5<Register, __Cr___optional_copy_base_def05<Register>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_ScriptDetails_1 =
    __Cr___optional_move_base_2a4f5<ScriptDetails, __Cr___optional_copy_base_def05<ScriptDetails>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_base_FreelistHead_1_e33fb = __Cr___optional_move_base_2a4f5<
    SegmentedTable_FreelistHead<CppHeapPointerTableEntry, 536870912>,
    __Cr___optional_copy_base_FreelistHead_1_37c96,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_base_FreelistHead_1_0f112 = __Cr___optional_move_base_2a4f5<
    SegmentedTable_FreelistHead<ExternalPointerTableEntry, 536870912>,
    __Cr___optional_copy_base_FreelistHead_1_57a50,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_base_FreelistHead_1_bcd02 = __Cr___optional_move_base_2a4f5<
    SegmentedTable_FreelistHead<JSDispatchEntry, 536870912>,
    __Cr___optional_copy_base_FreelistHead_1_6d702,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_base_FreelistHead_1_32d8a = __Cr___optional_move_base_2a4f5<
    SegmentedTable_FreelistHead<TrustedPointerTableEntry, 67108864>,
    __Cr___optional_copy_base_FreelistHead_1_42b8c,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_SegmentBase_1 = __Cr___optional_move_base_2a4f5<
    SegmentedTableBase_SegmentBase,
    __Cr___optional_copy_base_def05<SegmentedTableBase_SegmentBase>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_SharedBaseTsanArgument_1 =
    __Cr___optional_move_base_2a4f5<SharedBaseTsanArgument, __Cr___optional_copy_base_def05<SharedBaseTsanArgument>>;

#[cfg(feature = "builtins")]
pub type __optional_move_base_TNode_AllocationSite_1 =
    __Cr___optional_move_base_2a4f5<TNode<AllocationSite>, __Cr___optional_copy_base_def05<TNode<AllocationSite>>>;

#[cfg(feature = "builtins")]
pub type __optional_move_base_TNode_BoolT_1 =
    __Cr___optional_move_base_2a4f5<TNode<BoolT>, __Cr___optional_copy_base_def05<TNode<BoolT>>>;

#[cfg(feature = "builtins")]
pub type __optional_move_base_TNode_FixedArray_1 =
    __Cr___optional_move_base_2a4f5<TNode<FixedArray>, __Cr___optional_copy_base_def05<TNode<FixedArray>>>;

#[cfg(feature = "builtins")]
pub type __optional_move_base_TNode_Float64T_1 =
    __Cr___optional_move_base_2a4f5<TNode<Float64T>, __Cr___optional_copy_base_def05<TNode<Float64T>>>;

#[cfg(feature = "builtins")]
pub type __optional_move_base_TNode_HeapObject_1 =
    __Cr___optional_move_base_2a4f5<TNode<HeapObject>, __Cr___optional_copy_base_def05<TNode<HeapObject>>>;

#[cfg(feature = "v8")]
impl<T: Copy> __Cr___optional_move_base_2a4f5<TNode<T>, __Cr___optional_copy_base_def05<TNode<T>>> {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_8c603<U: Copy>(p1: in_place_t, p2: TNode<U>) -> Self {
        Self {
            base: __Cr___optional_copy_base_def05::<TNode<T>>::__Cr_new_in_place_t_T_d1ed5::<U>(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "builtins")]
pub type __optional_move_base_TNode_Int32T_1 =
    __Cr___optional_move_base_2a4f5<TNode<Int32T>, __Cr___optional_copy_base_def05<TNode<Int32T>>>;

#[cfg(feature = "builtins")]
pub type __optional_move_base_TNode_IntPtrT_1 =
    __Cr___optional_move_base_2a4f5<TNode<IntPtrT>, __Cr___optional_copy_base_def05<TNode<IntPtrT>>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_TNode_JSArray_1 =
    __Cr___optional_move_base_2a4f5<TNode<JSArray>, __Cr___optional_copy_base_def05<TNode<JSArray>>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_TNode_JSDispatchHandleT_1 = __Cr___optional_move_base_2a4f5<
    TNode<JSDispatchHandleT>,
    __Cr___optional_copy_base_def05<TNode<JSDispatchHandleT>>,
>;

#[cfg(feature = "builtins")]
pub type __optional_move_base_TNode_JSReceiver_1 =
    __Cr___optional_move_base_2a4f5<TNode<JSReceiver>, __Cr___optional_copy_base_def05<TNode<JSReceiver>>>;

#[cfg(feature = "builtins")]
impl __optional_move_base_TNode_JSReceiver_1 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_a8c0d<T: Copy>(
        p1: in_place_t,
        p2: *mut CodeAssembler_CheckedNode<T, true, false>,
    ) -> Self {
        Self {
            base: __Cr___optional_copy_base_def05::<TNode<JSReceiver>>::__Cr_new_in_place_t_T_7830f::<T>(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "builtins")]
pub type __optional_move_base_TNode_Map_1 =
    __Cr___optional_move_base_2a4f5<TNode<Map>, __Cr___optional_copy_base_def05<TNode<Map>>>;

#[cfg(feature = "builtins")]
pub type __optional_move_base_TNode_NativeContext_1 =
    __Cr___optional_move_base_2a4f5<TNode<NativeContext>, __Cr___optional_copy_base_def05<TNode<NativeContext>>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_TNode_Object_1 =
    __Cr___optional_move_base_2a4f5<TNode<Object>, __Cr___optional_copy_base_def05<TNode<Object>>>;

#[cfg(feature = "builtins")]
pub type __optional_move_base_TNode_Smi_1 =
    __Cr___optional_move_base_2a4f5<TNode<Smi>, __Cr___optional_copy_base_def05<TNode<Smi>>>;

#[cfg(feature = "builtins")]
pub type __optional_move_base_TNode_Uint32T_1 =
    __Cr___optional_move_base_2a4f5<TNode<Uint32T>, __Cr___optional_copy_base_def05<TNode<Uint32T>>>;

#[cfg(feature = "builtins")]
pub type __optional_move_base_TNode_UintPtrT_1 =
    __Cr___optional_move_base_2a4f5<TNode<UintPtrT>, __Cr___optional_copy_base_def05<TNode<UintPtrT>>>;

#[cfg(feature = "builtins")]
pub type __optional_move_base_TNode_JSAny_1 =
    __Cr___optional_move_base_2a4f5<TNode<JSAny>, __Cr___optional_copy_base_def05<TNode<JSAny>>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_Tagged_Code_1 =
    __Cr___optional_move_base_2a4f5<internal_Tagged_c3d49<Code, Tagged_HeapObject>, __optional_copy_base_Tagged_Code_1>;

#[cfg(feature = "v8")]
pub type __optional_move_base_Tagged_ConsString_1 = __Cr___optional_move_base_2a4f5<
    internal_Tagged_c3d49<ConsString, Tagged_HeapObject>,
    __optional_copy_base_Tagged_ConsString_1,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_Tagged_DebugInfo_1 = __Cr___optional_move_base_2a4f5<
    internal_Tagged_c3d49<DebugInfo, Tagged_HeapObject>,
    __optional_copy_base_Tagged_DebugInfo_1,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_Tagged_GcSafeCode_1 = __Cr___optional_move_base_2a4f5<
    internal_Tagged_c3d49<GcSafeCode, Tagged_HeapObject>,
    __optional_copy_base_Tagged_GcSafeCode_1,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_Tagged_HeapObject_1 =
    __Cr___optional_move_base_2a4f5<Tagged_HeapObject, __Cr___optional_copy_base_def05<Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_Tagged_InstructionStream_1 = __Cr___optional_move_base_2a4f5<
    internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
    __optional_copy_base_Tagged_InstructionStream_1,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_Tagged_JSFunction_1 = __Cr___optional_move_base_2a4f5<
    internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
    __optional_copy_base_Tagged_JSFunction_1,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_Tagged_Map_1 = __Cr___optional_move_base_2a4f5<
    internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    __Cr___optional_copy_base_def05<internal_Tagged_c3d49<Map, Tagged_HeapObject>>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_Tagged_Name_1 = __Cr___optional_move_base_2a4f5<
    internal_Tagged_c3d49<Name, Tagged_HeapObject>,
    __Cr___optional_copy_base_def05<internal_Tagged_c3d49<Name, Tagged_HeapObject>>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_Tagged_NativeContext_1 = __Cr___optional_move_base_2a4f5<
    internal_Tagged_c3d49<NativeContext, Tagged_HeapObject>,
    __optional_copy_base_Tagged_NativeContext_1,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_Tagged_Object_1 =
    __Cr___optional_move_base_2a4f5<Tagged_Object, __Cr___optional_copy_base_def05<Tagged_Object>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_Tagged_PropertyCell_1 = __Cr___optional_move_base_2a4f5<
    internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject>,
    __optional_copy_base_Tagged_PropertyCell_1,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_Tagged_Script_1 = __Cr___optional_move_base_2a4f5<
    internal_Tagged_c3d49<Script, Tagged_HeapObject>,
    __optional_copy_base_Tagged_Script_1,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_Tagged_Smi_1 =
    __Cr___optional_move_base_2a4f5<Tagged_Smi, __Cr___optional_copy_base_def05<Tagged_Smi>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_7688 =
    __Cr___optional_move_base_2a4f5<internal_Tagged_351e1<Union_Smi_b316, Tagged_Object>, __optional_copy_base_1fd9>;

#[cfg(feature = "v8")]
pub type __optional_move_base_VariableProxy_ptr_1 =
    __Cr___optional_move_base_2a4f5<*mut VariableProxy, __Cr___optional_copy_base_def05<*mut VariableProxy>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_ZoneCompactSet_MapRef_1 =
    __Cr___optional_move_base_2a4f5<ZoneCompactSet<MapRef>, __Cr___optional_copy_base_def05<ZoneCompactSet<MapRef>>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_CompareBranchCandidate_1 = __Cr___optional_move_base_2a4f5<
    BaselineCompiler_CompareBranchCandidate,
    __Cr___optional_copy_base_def05<BaselineCompiler_CompareBranchCandidate>,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_base_BitfieldCheck_1_b1250 =
    __Cr___optional_move_base_2a4f5<BitfieldCheck, __Cr___optional_copy_base_def05<BitfieldCheck>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_SimplifiedCondition_1 =
    __Cr___optional_move_base_2a4f5<SimplifiedCondition, __Cr___optional_copy_base_def05<SimplifiedCondition>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_390b = __Cr___optional_move_base_2a4f5<
    BaseWithScaledIndexAndDisplacementMatch,
    __Cr___optional_copy_base_def05<BaseWithScaledIndexAndDisplacementMatch>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_BytecodeLivenessMap_1 =
    __Cr___optional_move_base_2a4f5<BytecodeLivenessMap, __Cr___optional_copy_base_def05<BytecodeLivenessMap>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_FeedbackSource_1 =
    __Cr___optional_move_base_2a4f5<FeedbackSource, __Cr___optional_copy_base_def05<FeedbackSource>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_FrameState_1 =
    __Cr___optional_move_base_2a4f5<FrameState, __Cr___optional_copy_base_def05<FrameState>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_HolderLookupResult_1 =
    __Cr___optional_move_base_2a4f5<HolderLookupResult, __Cr___optional_copy_base_def05<HolderLookupResult>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_JSHeapBroker_ptr_1 =
    __Cr___optional_move_base_2a4f5<*mut JSHeapBroker, __Cr___optional_copy_base_def05<*mut JSHeapBroker>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_ValueEffectControl_1 = __Cr___optional_move_base_2a4f5<
    JSNativeContextSpecialization_ValueEffectControl,
    __Cr___optional_copy_base_def05<JSNativeContextSpecialization_ValueEffectControl>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_MapRef_1 =
    __Cr___optional_move_base_2a4f5<MapRef, __Cr___optional_copy_base_def05<MapRef>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_Node_ptr_1 =
    __Cr___optional_move_base_2a4f5<*mut Node, __Cr___optional_copy_base_def05<*mut Node>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_OsrHelper_1 =
    __Cr___optional_move_base_2a4f5<OsrHelper, __Cr___optional_copy_base_def05<OsrHelper>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_Reduction_1 =
    __Cr___optional_move_base_2a4f5<Reduction, __Cr___optional_copy_base_def05<Reduction>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_ScaledIndexMatch_1 =
    __Cr___optional_move_base_2a4f5<ScaledIndexMatch, __Cr___optional_copy_base_def05<ScaledIndexMatch>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_base_Type_1_87ec7 = __Cr___optional_move_base_2a4f5<
    crate::src::compiler::turbofan_types::Type,
    __Cr___optional_copy_base_def05<crate::src::compiler::turbofan_types::Type>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_CompareChainNode_ptr_1 =
    __Cr___optional_move_base_2a4f5<*mut CompareChainNode, __Cr___optional_copy_base_def05<*mut CompareChainNode>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_ShuffleWindows_1 =
    __Cr___optional_move_base_2a4f5<ShuffleWindows, __Cr___optional_copy_base_def05<ShuffleWindows>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_base_Block_ptr_1_ab066 =
    __Cr___optional_move_base_2a4f5<*mut Block, __Cr___optional_copy_base_def05<*mut Block>>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_move_base_KnownCondition_1_cbbba = __Cr___optional_move_base_2a4f5<
    BranchEliminationReducer_KnownCondition<EmitProjectionReducer_a72d>,
    __Cr___optional_copy_base_def05<BranchEliminationReducer_KnownCondition<EmitProjectionReducer_a72d>>,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_base_KnownCondition_1_c0214 = __Cr___optional_move_base_2a4f5<
    BranchEliminationReducer_KnownCondition<EmitProjectionReducer<ValueNumberingReducer_dc90>>,
    __Cr___optional_copy_base_KnownCondition_1_63823,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_base_KnownCondition_1_10465 = __Cr___optional_move_base_2a4f5<
    BranchEliminationReducer_KnownCondition<EmitProjectionReducer<ValueNumberingReducer_eec5>>,
    __Cr___optional_copy_base_KnownCondition_1_e5dfe,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_base_KnownCondition_1_4e5bd = __Cr___optional_move_base_2a4f5<
    BranchEliminationReducer_KnownCondition<turboshaft_LateLoadEliminationReducer_5058f<WasmCodeCoverageReducer_4963>>,
    __Cr___optional_copy_base_KnownCondition_1_c751b,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_move_base_KnownCondition_1_62dba = __Cr___optional_move_base_2a4f5<
    BranchEliminationReducer_KnownCondition<MachineOptimizationReducer<EmitProjectionReducer_2ea3>>,
    __Cr___optional_copy_base_KnownCondition_1_747dc,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_DemandState_1 = __Cr___optional_move_base_2a4f5<
    DemandedByteAnalysis_DemandState,
    __Cr___optional_copy_base_def05<DemandedByteAnalysis_DemandState>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_Float32Type_1 =
    __Cr___optional_move_base_2a4f5<FloatType<32>, __Cr___optional_copy_base_def05<FloatType<32>>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_Float64Type_1 =
    __Cr___optional_move_base_2a4f5<FloatType<64>, __Cr___optional_copy_base_def05<FloatType<64>>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_base_Snapshot_1_de7ae = __Cr___optional_move_base_2a4f5<
    LateLoadEliminationAnalyzer_Snapshot,
    __Cr___optional_copy_base_def05<LateLoadEliminationAnalyzer_Snapshot>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_BlockState_1 = __Cr___optional_move_base_2a4f5<
    MemoryAnalyzer_BlockState,
    __Cr___optional_copy_base_def05<MemoryAnalyzer_BlockState>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_OffsetDiff_1 =
    __Cr___optional_move_base_2a4f5<OffsetDiff, __Cr___optional_copy_base_def05<OffsetDiff>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_OpEffects_1 =
    __Cr___optional_move_base_2a4f5<OpEffects, __Cr___optional_copy_base_def05<OpEffects>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_OpIndex_1 =
    __Cr___optional_move_base_2a4f5<OpIndex, __Cr___optional_copy_base_def05<OpIndex>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_ExtendIntToF32x4Info_1 = __Cr___optional_move_base_2a4f5<
    SLPTree_ExtendIntToF32x4Info,
    __Cr___optional_copy_base_def05<SLPTree_ExtendIntToF32x4Info>,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_base_Snapshot_1_98610 = __Cr___optional_move_base_2a4f5<
    SnapshotTable_Snapshot<OpIndex, VariableData>,
    __Cr___optional_copy_base_Snapshot_1_53713,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_base_Snapshot_1_b2c53 = __Cr___optional_move_base_2a4f5<
    SnapshotTable_Snapshot<StoreObservability, MaybeRedundantStoresKeyData>,
    __Cr___optional_copy_base_Snapshot_1_3d12d,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_base_Snapshot_1_1d99d = __Cr___optional_move_base_2a4f5<
    SnapshotTable_Snapshot<Type, NoKeyData>,
    __Cr___optional_copy_base_Snapshot_1_55906,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_9387 = __Cr___optional_move_base_2a4f5<
    SnapshotTableKey_bool_NoKeyData,
    __Cr___optional_copy_base_def05<SnapshotTableKey_bool_NoKeyData>,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_base_Variable_1_2de3c = __Cr___optional_move_base_2a4f5<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    __Cr___optional_copy_base_Variable_1_3b0d6,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_7c27 = __Cr___optional_move_base_2a4f5<
    SnapshotTableKey_Type_NoKeyData,
    __Cr___optional_copy_base_def05<SnapshotTableKey_Type_NoKeyData>,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_base_Type_1_cb762 =
    __Cr___optional_move_base_2a4f5<Type, __Cr___optional_copy_base_def05<Type>>;

#[cfg(feature = "v8")]
impl __Cr___optional_move_base_Type_1_cb762 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_95b0b<const N: usize>(p1: in_place_t, p2: *mut WordType<N>) -> Self {
        Self {
            base: __Cr___optional_copy_base_def05::<Type>::__Cr_new_in_place_t_T_f655d::<N>(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
pub type __optional_move_base_V_ConsString_1 =
    __Cr___optional_move_base_2a4f5<V<ConsString>, __Cr___optional_copy_base_def05<V<ConsString>>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_V_FreshlyAllocatedBigInt_1 = __Cr___optional_move_base_2a4f5<
    V<FreshlyAllocatedBigInt>,
    __Cr___optional_copy_base_def05<V<FreshlyAllocatedBigInt>>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_V_HeapNumber_1 =
    __Cr___optional_move_base_2a4f5<V<HeapNumber>, __Cr___optional_copy_base_def05<V<HeapNumber>>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_V_HeapObject_1 =
    __Cr___optional_move_base_2a4f5<V<HeapObject>, __Cr___optional_copy_base_def05<V<HeapObject>>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_V_PropertyArray_1 =
    __Cr___optional_move_base_2a4f5<V<PropertyArray>, __Cr___optional_copy_base_def05<V<PropertyArray>>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_V_SeqOneByteString_1 =
    __Cr___optional_move_base_2a4f5<V<SeqOneByteString>, __Cr___optional_copy_base_def05<V<SeqOneByteString>>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_V_SeqTwoByteString_1 =
    __Cr___optional_move_base_2a4f5<V<SeqTwoByteString>, __Cr___optional_copy_base_def05<V<SeqTwoByteString>>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_29b5 = __Cr___optional_move_base_2a4f5<V_4d42, __Cr___optional_copy_base_def05<V_4d42>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_V_WasmArray_1 =
    __Cr___optional_move_base_2a4f5<V<WasmArray>, __Cr___optional_copy_base_def05<V<WasmArray>>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_V_WasmContinuationObject_1 = __Cr___optional_move_base_2a4f5<
    V<WasmContinuationObject>,
    __Cr___optional_copy_base_def05<V<WasmContinuationObject>>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_V_WasmStruct_1 =
    __Cr___optional_move_base_2a4f5<V<WasmStruct>, __Cr___optional_copy_base_def05<V<WasmStruct>>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_V_Word_1 =
    __Cr___optional_move_base_2a4f5<V<Word>, __Cr___optional_copy_base_def05<V<Word>>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_V_Word32_1 =
    __Cr___optional_move_base_2a4f5<V<WordWithBits<32>>, __optional_copy_base_V_Word32_1>;

#[cfg(feature = "v8")]
pub type __optional_move_base_WasmInlinedFunctionData_1 =
    __Cr___optional_move_base_2a4f5<WasmInlinedFunctionData, __Cr___optional_copy_base_def05<WasmInlinedFunctionData>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_base_Snapshot_1_32375 = __Cr___optional_move_base_2a4f5<
    WasmLoadEliminationAnalyzer_Snapshot,
    __Cr___optional_copy_base_def05<WasmLoadEliminationAnalyzer_Snapshot>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_DotCandidate_1 = __Cr___optional_move_base_2a4f5<
    WasmShuffleAnalyzer_DotCandidate,
    __Cr___optional_copy_base_def05<WasmShuffleAnalyzer_DotCandidate>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_NarrowShuffleCandidate_1 = __Cr___optional_move_base_2a4f5<
    WasmShuffleAnalyzer_NarrowShuffleCandidate,
    __Cr___optional_copy_base_def05<WasmShuffleAnalyzer_NarrowShuffleCandidate>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_Word32Type_1 =
    __Cr___optional_move_base_2a4f5<WordType<32>, __Cr___optional_copy_base_def05<WordType<32>>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_Word64Type_1 =
    __Cr___optional_move_base_2a4f5<WordType<64>, __Cr___optional_copy_base_def05<WordType<64>>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_base_BitfieldCheck_1_a8b03 = __Cr___optional_move_base_2a4f5<
    crate::src::compiler::turboshaft::machine_optimization_reducer::BitfieldCheck,
    __Cr___optional_copy_base_def05<crate::src::compiler::turboshaft::machine_optimization_reducer::BitfieldCheck>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_BuiltinComponent_1 =
    __Cr___optional_move_base_2a4f5<BuiltinComponent, __Cr___optional_copy_base_def05<BuiltinComponent>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_BytecodeHandlerData_1 =
    __Cr___optional_move_base_2a4f5<BytecodeHandlerData, __Cr___optional_copy_base_def05<BytecodeHandlerData>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_BytecodeSourceInfo_1 =
    __Cr___optional_move_base_2a4f5<BytecodeSourceInfo, __Cr___optional_copy_base_def05<BytecodeSourceInfo>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_3118 = __Cr___optional_move_base_2a4f5<
    IgnoreListCursor<tuple_ValueNode_ptr_i32>,
    __Cr___optional_copy_base_def05<IgnoreListCursor<tuple_ValueNode_ptr_i32>>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_LoopInvariantPropertyFilter_1 = __Cr___optional_move_base_2a4f5<
    LoopInvariantPropertyFilter,
    __Cr___optional_copy_base_def05<LoopInvariantPropertyFilter>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_BasicBlock_ptr_1 =
    __Cr___optional_move_base_2a4f5<*mut BasicBlock, __Cr___optional_copy_base_def05<*mut BasicBlock>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_Graph_ptr_1 =
    __Cr___optional_move_base_2a4f5<*mut Graph, __Cr___optional_copy_base_def05<*mut Graph>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_ContinuationOffsets_1 = __Cr___optional_move_base_2a4f5<
    MaglevGraphBuilder_ContinuationOffsets,
    __Cr___optional_copy_base_def05<MaglevGraphBuilder_ContinuationOffsets>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_8d6d = __Cr___optional_move_base_2a4f5<
    MapInference<MaglevGraphBuilder>,
    __Cr___optional_copy_base_def05<MapInference<MaglevGraphBuilder>>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_1f14 = __Cr___optional_move_base_2a4f5<
    *mut MergePointInterpreterFrameState,
    __Cr___optional_copy_base_def05<*mut MergePointInterpreterFrameState>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_OpProperties_1 =
    __Cr___optional_move_base_2a4f5<OpProperties, __Cr___optional_copy_base_def05<OpProperties>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_Range_1 = __Cr___optional_move_base_2a4f5<Range, __Cr___optional_copy_base_def05<Range>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_base_Variable_1_bd59d = __Cr___optional_move_base_2a4f5<
    SubgraphBase_Variable<MaglevGraphBuilder_MaglevSubGraphBuilder, MaglevGraphBuilder>,
    __Cr___optional_copy_base_Variable_1_11e0d,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_ValueNode_ptr_1 =
    __Cr___optional_move_base_2a4f5<*mut ValueNode, __Cr___optional_copy_base_def05<*mut ValueNode>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_VirtualObject_ptr_1 =
    __Cr___optional_move_base_2a4f5<*mut VirtualObject, __Cr___optional_copy_base_def05<*mut VirtualObject>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_base_InterpreterThread_1_27e9b = __Cr___optional_move_base_2a4f5<
    NfaInterpreter_InterpreterThread<u8>,
    __Cr___optional_copy_base_def05<NfaInterpreter_InterpreterThread<u8>>,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_base_LookaroundInfo_1_d4565 = __Cr___optional_move_base_2a4f5<
    NfaInterpreter_LookaroundInfo<u8>,
    __Cr___optional_copy_base_def05<NfaInterpreter_LookaroundInfo<u8>>,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_base_InterpreterThread_1_0a3ce = __Cr___optional_move_base_2a4f5<
    NfaInterpreter_InterpreterThread<u16>,
    __Cr___optional_copy_base_def05<NfaInterpreter_InterpreterThread<u16>>,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_base_LookaroundInfo_1_01130 = __Cr___optional_move_base_2a4f5<
    NfaInterpreter_LookaroundInfo<u16>,
    __Cr___optional_copy_base_def05<NfaInterpreter_LookaroundInfo<u16>>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_EmitResult_1 =
    __Cr___optional_move_base_2a4f5<EmitResult, __Cr___optional_copy_base_def05<EmitResult>>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_FakeH1_1 =
    __Cr___optional_move_base_2a4f5<FakeH1, __Cr___optional_copy_base_def05<FakeH1>>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_FakeH2_1 =
    __Cr___optional_move_base_2a4f5<FakeH2, __Cr___optional_copy_base_def05<FakeH2>>;

#[cfg(feature = "torque_base")]
pub type __optional_move_base_Binding_LocalLabel_ptr_1 = __Cr___optional_move_base_2a4f5<
    *mut Binding<LocalLabel>,
    __Cr___optional_copy_base_def05<*mut Binding<LocalLabel>>,
>;

#[cfg(feature = "torque_base")]
pub type __optional_move_base_Binding_LocalValue_ptr_1 = __Cr___optional_move_base_2a4f5<
    *mut Binding<LocalValue>,
    __Cr___optional_copy_base_def05<*mut Binding<LocalValue>>,
>;

#[cfg(feature = "torque_base")]
pub type __Cr___optional_move_base_Block_ptr_1_7048f = __Cr___optional_move_base_2a4f5<
    *mut crate::src::torque::cfg::Block,
    __Cr___optional_copy_base_def05<*mut crate::src::torque::cfg::Block>,
>;

#[cfg(feature = "torque_base")]
pub type __optional_move_base_Builtin_ptr_1 =
    __Cr___optional_move_base_2a4f5<*mut Builtin, __Cr___optional_copy_base_def05<*mut Builtin>>;

#[cfg(feature = "torque_base")]
pub type __optional_move_base_Callable_ptr_1 =
    __Cr___optional_move_base_2a4f5<*mut Callable, __Cr___optional_copy_base_def05<*mut Callable>>;

#[cfg(feature = "torque_base")]
pub type __optional_move_base_ClassBody_ptr_1 =
    __Cr___optional_move_base_2a4f5<*mut ClassBody, __Cr___optional_copy_base_def05<*mut ClassBody>>;

#[cfg(feature = "torque_base")]
pub type __optional_move_base_ClassFieldIndexInfo_1 =
    __Cr___optional_move_base_2a4f5<ClassFieldIndexInfo, __Cr___optional_copy_base_def05<ClassFieldIndexInfo>>;

#[cfg(feature = "torque_base")]
pub type __optional_move_base_DefinitionLocation_1 =
    __Cr___optional_move_base_2a4f5<DefinitionLocation, __Cr___optional_copy_base_def05<DefinitionLocation>>;

#[cfg(feature = "torque_base")]
pub type __optional_move_base_Expression_ptr_1 =
    __Cr___optional_move_base_2a4f5<*mut Expression, __Cr___optional_copy_base_def05<*mut Expression>>;

#[cfg(feature = "torque_base")]
pub type __optional_move_base_GenericType_ptr_1 =
    __Cr___optional_move_base_2a4f5<*mut GenericType, __Cr___optional_copy_base_def05<*mut GenericType>>;

#[cfg(feature = "torque_base")]
pub type __optional_move_base_Identifier_ptr_1 =
    __Cr___optional_move_base_2a4f5<*mut Identifier, __Cr___optional_copy_base_def05<*mut Identifier>>;

#[cfg(feature = "torque_base")]
pub type __optional_move_base_SourceId_1 =
    __Cr___optional_move_base_2a4f5<SourceId, __Cr___optional_copy_base_def05<SourceId>>;

#[cfg(feature = "torque_base")]
pub type __optional_move_base_SourcePosition_1 =
    __Cr___optional_move_base_2a4f5<SourcePosition, __Cr___optional_copy_base_def05<SourcePosition>>;

#[cfg(feature = "torque_base")]
pub type __optional_move_base_StackRange_1 =
    __Cr___optional_move_base_2a4f5<StackRange, __Cr___optional_copy_base_def05<StackRange>>;

#[cfg(feature = "torque_base")]
pub type __optional_move_base_Statement_ptr_1 =
    __Cr___optional_move_base_2a4f5<*mut Statement, __Cr___optional_copy_base_def05<*mut Statement>>;

#[cfg(feature = "torque_base")]
pub type __optional_move_base_Symbol_ptr_1 =
    __Cr___optional_move_base_2a4f5<*mut Symbol, __Cr___optional_copy_base_def05<*mut Symbol>>;

#[cfg(feature = "torque_base")]
pub type __optional_move_base_TypeDeclaration_ptr_1 =
    __Cr___optional_move_base_2a4f5<*mut TypeDeclaration, __Cr___optional_copy_base_def05<*mut TypeDeclaration>>;

#[cfg(feature = "torque_base")]
pub type __optional_move_base_TypeExpression_ptr_1 =
    __Cr___optional_move_base_2a4f5<*mut TypeExpression, __Cr___optional_copy_base_def05<*mut TypeExpression>>;

#[cfg(feature = "torque_base")]
pub type __optional_move_base_VarDeclarationStatement_ptr_1 = __Cr___optional_move_base_2a4f5<
    *mut VarDeclarationStatement,
    __Cr___optional_copy_base_def05<*mut VarDeclarationStatement>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_OolTrapLabel_1 = __Cr___optional_move_base_2a4f5<
    LiftoffCompiler_OolTrapLabel,
    __Cr___optional_copy_base_def05<LiftoffCompiler_OolTrapLabel>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_CompilationPriority_1 =
    __Cr___optional_move_base_2a4f5<CompilationPriority, __Cr___optional_copy_base_def05<CompilationPriority>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_FreezeCacheState_1 =
    __Cr___optional_move_base_2a4f5<FreezeCacheState, __Cr___optional_copy_base_def05<FreezeCacheState>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_LiftoffRegister_1 =
    __Cr___optional_move_base_2a4f5<LiftoffRegister, __Cr___optional_copy_base_def05<LiftoffRegister>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_ModuleTypeIndex_1 =
    __Cr___optional_move_base_2a4f5<ModuleTypeIndex, __Cr___optional_copy_base_def05<ModuleTypeIndex>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_ModuleWireBytes_1 =
    __Cr___optional_move_base_2a4f5<ModuleWireBytes, __Cr___optional_copy_base_def05<ModuleWireBytes>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_ValueType_1 =
    __Cr___optional_move_base_2a4f5<ValueType, __Cr___optional_copy_base_def05<ValueType>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_WasmCompilationUnit_1 =
    __Cr___optional_move_base_2a4f5<WasmCompilationUnit, __Cr___optional_copy_base_def05<WasmCompilationUnit>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_WasmInitExpr_1 =
    __Cr___optional_move_base_2a4f5<WasmInitExpr, __Cr___optional_copy_base_def05<WasmInitExpr>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_WasmModuleDecoded_1 =
    __Cr___optional_move_base_2a4f5<WasmModuleDecoded, __Cr___optional_copy_base_def05<WasmModuleDecoded>>;

pub type __optional_move_base_void_ptr_1 =
    __Cr___optional_move_base_2a4f5<*mut rt::c_void, __Cr___optional_copy_base_def05<*mut rt::c_void>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___optional_move_base_b371d<_Tp, T> {
    pub base: __Cr___optional_copy_base_8e90d<_Tp, T>,
    pub _of: std::marker::PhantomData<_Tp>,
}

pub type __optional_move_base_Cord_0 = __Cr___optional_move_base_b371d<Cord, __Cr___optional_destruct_base_85709<Cord>>;

impl __optional_move_base_Cord_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t_Cord_ref(this: *mut Self, p1: in_place_t, p2: *mut Cord) {
        __optional_copy_base_Cord_0::ctor_in_place_t_Cord_ref(this as *mut __optional_copy_base_Cord_0, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_78325(this: *mut Self) {
        __optional_copy_base_Cord_0::__Cr_dtor_9ac39(this as *mut __optional_copy_base_Cord_0);
    }
}

#[cfg(feature = "unittests")]
pub type __optional_move_base_0a2f = __Cr___optional_move_base_b371d<
    flat_hash_map_string_string_e516,
    __Cr___optional_destruct_base_85709<flat_hash_map_string_string_e516>,
>;

pub type __optional_move_base_Stream_0 =
    __Cr___optional_move_base_b371d<Stream, __Cr___optional_destruct_base_85709<Stream>>;

impl __optional_move_base_Stream_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_42c65(this: *mut Self) {
        __optional_copy_base_Stream_0::__Cr_dtor_47951(this as *mut __optional_copy_base_Stream_0);
    }
}

#[cfg(feature = "v8")]
pub type __optional_move_base_StackStartScope_0 =
    __Cr___optional_move_base_b371d<StackStartScope, __Cr___optional_destruct_base_85709<StackStartScope>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_SweptPageState_0 = __Cr___optional_move_base_b371d<
    SweepingState_SweptPageState,
    __Cr___optional_destruct_base_85709<SweepingState_SweptPageState>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_CheckedAllocationSampler_0 = __Cr___optional_move_base_b371d<
    CheckedAllocationSampler,
    __Cr___optional_destruct_base_85709<CheckedAllocationSampler>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_InternalScope_0_0_0 =
    __Cr___optional_move_base_b371d<StatsCollector_InternalScope<0, 0>, __optional_destruct_base_InternalScope_0_0_0>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_CopyableAny_0 =
    __Cr___optional_move_base_b371d<CopyableAny, __Cr___optional_destruct_base_85709<CopyableAny>>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_DictionaryEntry_string_0 = __Cr___optional_move_base_b371d<
    DictionaryEntry<string>,
    __Cr___optional_destruct_base_85709<DictionaryEntry<string>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_DictionaryEntry_vector_i32_0 = __Cr___optional_move_base_b371d<
    DictionaryEntry<vector_i32>,
    __Cr___optional_destruct_base_85709<DictionaryEntry<vector_i32>>,
>;

#[cfg(feature = "unittests")]
impl<T: Copy>
    __Cr___optional_move_base_b371d<
        DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_2cf97(
        p1: in_place_t,
        p2: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    ) -> Self {
        Self {
            base: __Cr___optional_copy_base_8e90d::<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            >::__Cr_new_in_place_t_T_334b7(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_daa79(this: *mut Self) {
        __Cr___optional_copy_base_8e90d::<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        >::__Cr_dtor_c07e7(
            this as *mut __Cr___optional_copy_base_8e90d<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            >,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_1fe8d(this: *mut Self, p1: *const Self)
    where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        __Cr___optional_copy_base_8e90d::<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        >::ctor_T(
            this as *mut __Cr___optional_copy_base_8e90d<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            >,
            p1 as *const __Cr___optional_copy_base_8e90d<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            >,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_341f9(this: *mut Self, __opt: *mut Self) {
        let made_1 = __Cr___optional_copy_base_8e90d::<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        >::__Cr_new_9ed1d();
        rt::copy_bytes(this as *mut u8, &raw const made_1 as *const u8, 41usize);
        __optional_storage_base::<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        >::__Cr___construct_from_T_170_48e25(&raw mut (*this).base.base, __opt);
    }
}

#[cfg(feature = "unittests")]
pub type __optional_move_base_DictionaryEntry_vector_u8_0 = __Cr___optional_move_base_b371d<
    DictionaryEntry<vector_JsType>,
    __Cr___optional_destruct_base_85709<DictionaryEntry<vector_JsType>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_DictionaryEntry_vector_u16_0 = __Cr___optional_move_base_b371d<
    DictionaryEntry<vector_u16>,
    __Cr___optional_destruct_base_85709<DictionaryEntry<vector_u16>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_Input_0 = __Cr___optional_move_base_b371d<
    FuzzTestFuzzerImpl_Input,
    __Cr___optional_destruct_base_85709<FuzzTestFuzzerImpl_Input>,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_ASTNode_0 =
    __Cr___optional_move_base_b371d<ASTNode, __Cr___optional_destruct_base_85709<ASTNode>>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_IRObject_0 =
    __Cr___optional_move_base_b371d<IRObject, __Cr___optional_destruct_base_85709<IRObject>>;

pub type __optional_move_base_UnicodeString_0 =
    __Cr___optional_move_base_b371d<UnicodeString, __Cr___optional_destruct_base_85709<UnicodeString>>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_move_base_function_fn_0_aeb64 = __Cr___optional_move_base_b371d<
    __Cr_function_703b7<*mut vector_map_string_Value, *const __policy_storage>,
    __Cr___optional_destruct_base_function_fn_0_90999,
>;

pub type __Cr___optional_move_base_function_fn_0_d61fb = __Cr___optional_move_base_b371d<
    __Cr_function_703b7<*mut vector_set_i32, *const __policy_storage>,
    __Cr___optional_destruct_base_function_fn_0_7bc59,
>;

pub type __Cr___optional_move_base_function_fn_0_05980 = __Cr___optional_move_base_b371d<
    __Cr_function_703b7<*mut vector_string, *const __policy_storage>,
    __Cr___optional_destruct_base_function_fn_0_60c72,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_move_base_function_fn_0_05c26 = __Cr___optional_move_base_b371d<
    __Cr_function_703b7<*mut vector_vector_Value, *const __policy_storage>,
    __Cr___optional_destruct_base_function_fn_0_72a52,
>;

pub type __Cr___optional_move_base_function_fn_0_041b3 = __Cr___optional_move_base_b371d<
    __Cr_function_703b7<*mut vector_vector_i32, *const __policy_storage>,
    __Cr___optional_destruct_base_function_fn_0_10e4f,
>;

pub type __Cr___optional_move_base_function_fn_0_59743 = __Cr___optional_move_base_b371d<
    __Cr_function_703b7<*mut vector_vector_u8, *const __policy_storage>,
    __Cr___optional_destruct_base_function_fn_0_95980,
>;

pub type __Cr___optional_move_base_function_fn_0_5708a = __Cr___optional_move_base_b371d<
    __Cr_function_703b7<*mut vector_vector_u16, *const __policy_storage>,
    __Cr___optional_destruct_base_function_fn_0_01867,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_move_base_function_fn_0_61f0d = __Cr___optional_move_base_b371d<
    __Cr_function_703b7<*mut vector_vector_DriverActionSpec, *const __policy_storage>,
    __Cr___optional_destruct_base_function_fn_0_cfcf6,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_move_base_function_fn_0_4254d = __Cr___optional_move_base_b371d<
    __Cr_function_703b7<*mut vector_vector_EdgeSpec, *const __policy_storage>,
    __Cr___optional_destruct_base_function_fn_0_902a8,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_move_base_function_fn_0_8f57a = __Cr___optional_move_base_b371d<
    __Cr_function_703b7<*mut vector_vector_SourceModuleSpec, *const __policy_storage>,
    __Cr___optional_destruct_base_function_fn_0_1b078,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_move_base_function_fn_0_daac4 = __Cr___optional_move_base_b371d<
    __Cr_function_703b7<*mut vector_vector_StmtSpec, *const __policy_storage>,
    __Cr___optional_destruct_base_function_fn_0_512b5,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_move_base_function_fn_0_c7c1e = __Cr___optional_move_base_b371d<
    __Cr_function_703b7<*mut vector_vector_FuzzBinopOp, *const __policy_storage>,
    __Cr___optional_destruct_base_function_fn_0_9752c,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_move_base_function_fn_0_3b50f = __Cr___optional_move_base_b371d<
    __Cr_function_703b7<*mut vector_vector_FieldType, *const __policy_storage>,
    __Cr___optional_destruct_base_function_fn_0_98120,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_move_base_function_fn_0_5dff5 = __Cr___optional_move_base_b371d<
    __Cr_function_703b7<*mut vector_vector_Module, *const __policy_storage>,
    __Cr___optional_destruct_base_function_fn_0_70bc2,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_move_base_function_fn_0_02ecb = __Cr___optional_move_base_b371d<
    __Cr_function_703b7<*mut vector_vector_RecursionGroup, *const __policy_storage>,
    __Cr___optional_destruct_base_function_fn_0_c7ede,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_move_base_function_fn_0_af260 = __Cr___optional_move_base_b371d<
    __Cr_function_703b7<*mut vector_vector_SubType, *const __policy_storage>,
    __Cr___optional_destruct_base_function_fn_0_3c390,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_move_base_function_fn_0_5ce75 = __Cr___optional_move_base_b371d<
    __Cr_function_703b7<*mut vector_vector_ValType, *const __policy_storage>,
    __Cr___optional_destruct_base_function_fn_0_a677e,
>;

#[cfg(feature = "torque_base")]
pub type __Cr___optional_move_base_function_fn_0_70ab8 = __Cr___optional_move_base_b371d<
    __Cr_function_703b7<*mut LocationReference, *const __policy_storage>,
    __Cr___optional_destruct_base_function_fn_0_9da27,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_base_function_fn_0_1039c = __Cr___optional_move_base_b371d<
    __Cr_function_fn_667c0,
    __Cr___optional_destruct_base_85709<__Cr_function_fn_667c0>,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_base_function_fn_0_8ffec = __Cr___optional_move_base_b371d<
    __Cr_function_703b7<*const __policy_storage, *mut Node>,
    __Cr___optional_destruct_base_function_fn_0_8a027,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_list_CopyableAny_0 =
    __Cr___optional_move_base_b371d<list_CopyableAny, __Cr___optional_destruct_base_85709<list_CopyableAny>>;

impl<T: Copy>
    __Cr___optional_move_base_b371d<
        __Cr_list_f801f<T, allocator<T>>,
        __Cr___optional_destruct_base_85709<__Cr_list_f801f<T, allocator<T>>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_T_9f505(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_list_f801f<T, allocator<T>>,
    ) {
        __Cr___optional_copy_base_8e90d::<
            __Cr_list_f801f<T, allocator<T>>,
            __Cr___optional_destruct_base_85709<__Cr_list_f801f<T, allocator<T>>>,
        >::__Cr_ctor_in_place_t_T_df557(
            this as *mut __Cr___optional_copy_base_8e90d<
                __Cr_list_f801f<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_list_f801f<T, allocator<T>>>,
            >,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_d34e7(this: *mut Self) {
        __Cr___optional_copy_base_8e90d::<
            __Cr_list_f801f<T, allocator<T>>,
            __Cr___optional_destruct_base_85709<__Cr_list_f801f<T, allocator<T>>>,
        >::__Cr_dtor_711b7(
            this as *mut __Cr___optional_copy_base_8e90d<
                __Cr_list_f801f<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_list_f801f<T, allocator<T>>>,
            >,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_T_94a6d(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_list_f801f<T, allocator<T>>,
    ) where
        __allocation_guard<allocator<__list_node<T>>, __list_node<T>>: rt::Destroy,
    {
        __Cr___optional_copy_base_8e90d::<
            __Cr_list_f801f<T, allocator<T>>,
            __Cr___optional_destruct_base_85709<__Cr_list_f801f<T, allocator<T>>>,
        >::__Cr_ctor_in_place_t_T_89af9(
            this as *mut __Cr___optional_copy_base_8e90d<
                __Cr_list_f801f<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_list_f801f<T, allocator<T>>>,
            >,
            p1,
            p2,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_T_ba207(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_list_f801f<T, allocator<T>>,
    ) where
        __allocation_guard<allocator<__list_node<T>>, __list_node<T>>: rt::Destroy,
    {
        __Cr___optional_copy_base_8e90d::<
            __Cr_list_f801f<T, allocator<T>>,
            __Cr___optional_destruct_base_85709<__Cr_list_f801f<T, allocator<T>>>,
        >::__Cr_ctor_in_place_t_T_19555(
            this as *mut __Cr___optional_copy_base_8e90d<
                __Cr_list_f801f<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_list_f801f<T, allocator<T>>>,
            >,
            p1,
            p2,
        );
    }
}

pub type __optional_move_base_list_ElementOfImplCorpusType_0 = __Cr___optional_move_base_b371d<
    list_ElementOfImplCorpusType,
    __Cr___optional_destruct_base_85709<list_ElementOfImplCorpusType>,
>;

pub type __optional_move_base_list_i32_0 =
    __Cr___optional_move_base_b371d<list_i32, __Cr___optional_destruct_base_85709<list_i32>>;

pub type __optional_move_base_list_tuple_i8_0 =
    __Cr___optional_move_base_b371d<list_tuple_i8, __Cr___optional_destruct_base_85709<list_tuple_i8>>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_a606 =
    __Cr___optional_move_base_b371d<list_db77, __Cr___optional_destruct_base_85709<list_db77>>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_a115 = __Cr___optional_move_base_b371d<
    list_tuple_ElementOfImplCorpusType_u8,
    __Cr___optional_destruct_base_85709<list_tuple_ElementOfImplCorpusType_u8>,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_193f =
    __Cr___optional_move_base_b371d<list_6dd3, __Cr___optional_destruct_base_85709<list_6dd3>>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_list_tuple_string_CopyableAny_0 = __Cr___optional_move_base_b371d<
    list_tuple_string_CopyableAny,
    __Cr___optional_destruct_base_85709<list_tuple_string_CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_8618 =
    __Cr___optional_move_base_b371d<list_ff33, __Cr___optional_destruct_base_85709<list_ff33>>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_e6bd =
    __Cr___optional_move_base_b371d<list_98dd, __Cr___optional_destruct_base_85709<list_98dd>>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_a676 =
    __Cr___optional_move_base_b371d<list_c7b7, __Cr___optional_destruct_base_85709<list_c7b7>>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_6a5a =
    __Cr___optional_move_base_b371d<list_c801, __Cr___optional_destruct_base_85709<list_c801>>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_ea11 = __Cr___optional_move_base_b371d<
    list_tuple_u8_ElementOfImplCorpusType,
    __Cr___optional_destruct_base_85709<list_tuple_u8_ElementOfImplCorpusType>,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_7014 =
    __Cr___optional_move_base_b371d<list_24c3, __Cr___optional_destruct_base_85709<list_24c3>>;

pub type __optional_move_base_locale_0 =
    __Cr___optional_move_base_b371d<locale, __Cr___optional_destruct_base_85709<locale>>;

pub type __optional_move_base_ofstream_0 =
    __Cr___optional_move_base_b371d<ofstream, __Cr___optional_destruct_base_85709<ofstream>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_f124 = __Cr___optional_move_base_b371d<
    pair<ThreadIsolation_JitPageReference, ThreadIsolation_JitPageReference>,
    __optional_destruct_base_64d8,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_shared_ptr_WasmWrapperHandle_0 = __Cr___optional_move_base_b371d<
    shared_ptr<WasmWrapperHandle, *mut WasmWrapperHandle>,
    __optional_destruct_base_shared_ptr_WasmWrapperHandle_0,
>;

pub type __optional_move_base_string_0 =
    __Cr___optional_move_base_b371d<string, __Cr___optional_destruct_base_85709<string>>;

impl rt::Destroy for __optional_move_base_string_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base_string_0) { __optional_move_base_string_0::__Cr_dtor_71574(this) }
}

impl __optional_move_base_string_0 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_string_ref_09eef(this: *mut Self, p1: in_place_t, p2: *const string) {
        __optional_copy_base_string_0::__Cr_ctor_in_place_t_string_ref_28567(
            this as *mut __optional_copy_base_string_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn ctor_in_place_t_i8_array_ref<const N: usize>(this: *mut Self, p1: in_place_t, p2: *const [i8; N]) {
        __optional_copy_base_string_0::ctor_in_place_t_i8_array_ref::<N>(
            this as *mut __optional_copy_base_string_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_string_ref_1ccd2(this: *mut Self, p1: in_place_t, p2: *mut string) {
        __optional_copy_base_string_0::__Cr_ctor_in_place_t_string_ref_9e946(
            this as *mut __optional_copy_base_string_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_71574(this: *mut Self) {
        __optional_copy_base_string_0::__Cr_dtor_c4d31(this as *mut __optional_copy_base_string_0);
    }
}

#[cfg(feature = "unittests")]
pub type __optional_move_base_20a9 = __Cr___optional_move_base_b371d<
    tuple_CopyableAny_7dda,
    __Cr___optional_destruct_base_85709<tuple_CopyableAny_7dda>,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_5ba3 = __Cr___optional_move_base_b371d<
    tuple_CopyableAny_aefe,
    __Cr___optional_destruct_base_85709<tuple_CopyableAny_aefe>,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_tuple_CopyableAny_CopyableAny_0 = __Cr___optional_move_base_b371d<
    __Cr_tuple_273e7<CopyableAny, CopyableAny, __tuple_impl_d752>,
    __optional_destruct_base_tuple_CopyableAny_CopyableAny_0,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_tuple_CopyableAny_0 = __Cr___optional_move_base_b371d<
    __Cr_tuple_39ed7<CopyableAny>,
    __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<CopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_df00 =
    __Cr___optional_move_base_b371d<tuple_b38f, __Cr___optional_destruct_base_85709<tuple_b38f>>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_b5c6 =
    __Cr___optional_move_base_b371d<tuple_1705, __Cr___optional_destruct_base_85709<tuple_1705>>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_0b0c =
    __Cr___optional_move_base_b371d<tuple_c20e, __Cr___optional_destruct_base_85709<tuple_c20e>>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_97d7 =
    __Cr___optional_move_base_b371d<tuple_5abf, __Cr___optional_destruct_base_85709<tuple_5abf>>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_c03d =
    __Cr___optional_move_base_b371d<tuple_8723, __Cr___optional_destruct_base_85709<tuple_8723>>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_df65 =
    __Cr___optional_move_base_b371d<tuple_292b, __Cr___optional_destruct_base_85709<tuple_292b>>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_5783 = __Cr___optional_move_base_b371d<
    tuple_ASTNode_CopyableAny_CopyableAny,
    __Cr___optional_destruct_base_85709<tuple_ASTNode_CopyableAny_CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_tuple_i32_i32_vector_u8_bool_0 = __Cr___optional_move_base_b371d<
    tuple_i32_i32_vector_u8_bool,
    __Cr___optional_destruct_base_85709<tuple_i32_i32_vector_u8_bool>,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_tuple_i32_i32_vector_u8_0 = __Cr___optional_move_base_b371d<
    tuple_i32_i32_vector_u8,
    __Cr___optional_destruct_base_85709<tuple_i32_i32_vector_u8>,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_tuple_list_CopyableAny_0 = __Cr___optional_move_base_b371d<
    __Cr_tuple_39ed7<list_CopyableAny>,
    __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<list_CopyableAny>>,
>;

impl<T: Copy>
    __Cr___optional_move_base_b371d<
        __Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>,
        __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_T_ce4d5(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>,
    ) {
        __Cr___optional_copy_base_8e90d::<
            __Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>,
            __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>>,
        >::__Cr_ctor_in_place_t_T_752d3(
            this as *mut __Cr___optional_copy_base_8e90d<
                __Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>,
                __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>>,
            >,
            p1,
            p2,
        );
    }
}

#[cfg(feature = "unittests")]
pub type __optional_move_base_tuple_list_i32_list_i32_0 = __Cr___optional_move_base_b371d<
    tuple_list_i32_list_i32,
    __Cr___optional_destruct_base_85709<tuple_list_i32_list_i32>,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_4f15 =
    __Cr___optional_move_base_b371d<tuple_fff1, __Cr___optional_destruct_base_85709<tuple_fff1>>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_6d39 = __Cr___optional_move_base_b371d<
    __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<list_tuple_string_CopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_68d2 =
    __Cr___optional_move_base_b371d<tuple_4b37, __Cr___optional_destruct_base_85709<tuple_4b37>>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_ef52 =
    __Cr___optional_move_base_b371d<tuple_7018, __Cr___optional_destruct_base_85709<tuple_7018>>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_6426 = __Cr___optional_move_base_b371d<
    __Cr_tuple_39ed7<list_c801>,
    __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<list_c801>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_c725 =
    __Cr___optional_move_base_b371d<tuple_5bd2, __Cr___optional_destruct_base_85709<tuple_5bd2>>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_dc08 = __Cr___optional_move_base_b371d<
    __Cr_tuple_39ed7<list_24c3>,
    __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<list_24c3>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_tuple_string_CopyableAny_0 = __Cr___optional_move_base_b371d<
    tuple_string_CopyableAny,
    __Cr___optional_destruct_base_85709<tuple_string_CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_tuple_string_string_0 =
    __Cr___optional_move_base_b371d<tuple_string_string, __Cr___optional_destruct_base_85709<tuple_string_string>>;

pub type __optional_move_base_tuple_string_0 = __Cr___optional_move_base_b371d<
    __Cr_tuple_39ed7<string>,
    __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<string>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_5320 =
    __Cr___optional_move_base_b371d<tuple_8356, __Cr___optional_destruct_base_85709<tuple_8356>>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_tuple_tuple_CopyableAny_0 = __Cr___optional_move_base_b371d<
    __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
    __optional_destruct_base_tuple_tuple_CopyableAny_0,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_1f8a = __Cr___optional_move_base_b371d<
    __Cr_tuple_39ed7<tuple_fff1>,
    __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<tuple_fff1>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_0cf0 =
    __Cr___optional_move_base_b371d<tuple_d73d, __Cr___optional_destruct_base_85709<tuple_d73d>>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_tuple_vector_i32_i32_0 =
    __Cr___optional_move_base_b371d<tuple_vector_i32_i32, __Cr___optional_destruct_base_85709<tuple_vector_i32_i32>>;

#[cfg(feature = "torque_base")]
pub type __optional_move_base_tuple_usize_string_0 =
    __Cr___optional_move_base_b371d<tuple_usize_string, __Cr___optional_destruct_base_85709<tuple_usize_string>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_unique_ptr_Duration_0 =
    __Cr___optional_move_base_b371d<unique_ptr_Duration, __Cr___optional_destruct_base_85709<unique_ptr_Duration>>;

impl<T: Copy>
    __Cr___optional_move_base_b371d<
        __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
        __Cr___optional_destruct_base_85709<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_afdb5(
        p1: in_place_t,
        p2: *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
    ) -> Self {
        Self {
            base: __Cr___optional_copy_base_8e90d::<
                __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
                __Cr___optional_destruct_base_85709<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            >::__Cr_new_in_place_t_T_82f97(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
pub type __optional_move_base_unique_ptr_Instant_0 =
    __Cr___optional_move_base_b371d<unique_ptr_Instant, __Cr___optional_destruct_base_85709<unique_ptr_Instant>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_unique_ptr_ParsedDate_0 =
    __Cr___optional_move_base_b371d<unique_ptr_ParsedDate, __Cr___optional_destruct_base_85709<unique_ptr_ParsedDate>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_unique_ptr_ParsedDateTime_0 = __Cr___optional_move_base_b371d<
    unique_ptr_ParsedDateTime,
    __Cr___optional_destruct_base_85709<unique_ptr_ParsedDateTime>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_unique_ptr_ParsedZonedDateTime_0 = __Cr___optional_move_base_b371d<
    unique_ptr_ParsedZonedDateTime,
    __Cr___optional_destruct_base_85709<unique_ptr_ParsedZonedDateTime>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_unique_ptr_PlainDate_0 =
    __Cr___optional_move_base_b371d<unique_ptr_PlainDate, __Cr___optional_destruct_base_85709<unique_ptr_PlainDate>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_unique_ptr_PlainDateTime_0 = __Cr___optional_move_base_b371d<
    unique_ptr_PlainDateTime,
    __Cr___optional_destruct_base_85709<unique_ptr_PlainDateTime>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_unique_ptr_PlainMonthDay_0 = __Cr___optional_move_base_b371d<
    unique_ptr_PlainMonthDay,
    __Cr___optional_destruct_base_85709<unique_ptr_PlainMonthDay>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_unique_ptr_PlainTime_0 =
    __Cr___optional_move_base_b371d<unique_ptr_PlainTime, __Cr___optional_destruct_base_85709<unique_ptr_PlainTime>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_unique_ptr_PlainYearMonth_0 = __Cr___optional_move_base_b371d<
    unique_ptr_PlainYearMonth,
    __Cr___optional_destruct_base_85709<unique_ptr_PlainYearMonth>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_unique_ptr_Provider_0 =
    __Cr___optional_move_base_b371d<unique_ptr_Provider, __Cr___optional_destruct_base_85709<unique_ptr_Provider>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_unique_ptr_ZonedDateTime_0 = __Cr___optional_move_base_b371d<
    unique_ptr_ZonedDateTime,
    __Cr___optional_destruct_base_85709<unique_ptr_ZonedDateTime>,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_ba1d = __Cr___optional_move_base_b371d<
    variant_CopyableAny_dc04,
    __Cr___optional_destruct_base_85709<variant_CopyableAny_dc04>,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_e903 = __Cr___optional_move_base_b371d<
    variant_CopyableAny_f486,
    __Cr___optional_destruct_base_85709<variant_CopyableAny_f486>,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_6f69 =
    __Cr___optional_move_base_b371d<variant_d3fa, __Cr___optional_destruct_base_85709<variant_d3fa>>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_0988 =
    __Cr___optional_move_base_b371d<variant_e1d0, __Cr___optional_destruct_base_85709<variant_e1d0>>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_d603 =
    __Cr___optional_move_base_b371d<variant_00fe, __Cr___optional_destruct_base_85709<variant_00fe>>;

#[cfg(feature = "torque_base")]
pub type __optional_move_base_vector_const_Type_ptr_0 =
    __Cr___optional_move_base_b371d<vector_const_Type_ptr, __Cr___optional_destruct_base_85709<vector_const_Type_ptr>>;

impl<T: Copy>
    __Cr___optional_move_base_b371d<
        __Cr_vector_a38e9<T, allocator<T>>,
        __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_dtor_408bd(this: *mut Self) {
        __Cr___optional_copy_base_8e90d::<
            __Cr_vector_a38e9<T, allocator<T>>,
            __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
        >::__Cr_dtor_d83db(
            this as *mut __Cr___optional_copy_base_8e90d<
                __Cr_vector_a38e9<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
            >,
        );
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_26d51(p1: in_place_t, p2: *mut __Cr_vector_a38e9<T, allocator<T>>) -> Self {
        Self {
            base: __Cr___optional_copy_base_8e90d::<
                __Cr_vector_a38e9<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
            >::__Cr_new_in_place_t_T_bd9f9(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_24cf9(this: *mut Self) {
        __Cr___optional_copy_base_8e90d::<
            __Cr_vector_a38e9<T, allocator<T>>,
            __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
        >::__Cr_dtor_06445(
            this as *mut __Cr___optional_copy_base_8e90d<
                __Cr_vector_a38e9<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
            >,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_T_df4d7(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_vector_a38e9<T, allocator<T>>,
    ) where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        __Cr___optional_copy_base_8e90d::<
            __Cr_vector_a38e9<T, allocator<T>>,
            __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
        >::__Cr_ctor_in_place_t_T_a2067(
            this as *mut __Cr___optional_copy_base_8e90d<
                __Cr_vector_a38e9<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
            >,
            p1,
            p2,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_T_071c1(
        this: *mut Self,
        p1: in_place_t,
        p2: *const __Cr_vector_a38e9<T, allocator<T>>,
    ) where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        __Cr___optional_copy_base_8e90d::<
            __Cr_vector_a38e9<T, allocator<T>>,
            __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
        >::__Cr_ctor_in_place_t_T_55563(
            this as *mut __Cr___optional_copy_base_8e90d<
                __Cr_vector_a38e9<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
            >,
            p1,
            p2,
        );
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __Cr_ctor_T_f8e33(this: *mut Self, __opt: *mut Self) {
        let made_1 = __Cr___optional_copy_base_8e90d::<
            __Cr_vector_a38e9<T, allocator<T>>,
            __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
        >::__Cr_new_9ed1d();
        rt::copy_bytes(this as *mut u8, &raw const made_1 as *const u8, 25usize);
        __optional_storage_base::<
            __Cr_vector_a38e9<T, allocator<T>>,
            __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
        >::__Cr___construct_from_T_170_92569(&raw mut (*this).base.base, __opt);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_77663(this: *mut Self, __opt: *mut Self) {
        let made_1 = __Cr___optional_copy_base_8e90d::<
            __Cr_vector_a38e9<T, allocator<T>>,
            __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
        >::__Cr_new_9ed1d();
        rt::copy_bytes(this as *mut u8, &raw const made_1 as *const u8, 25usize);
        __optional_storage_base::<
            __Cr_vector_a38e9<T, allocator<T>>,
            __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
        >::__Cr___construct_from_T_170_f3201(&raw mut (*this).base.base, __opt);
    }
}

pub type __optional_move_base_vector_f64_0 =
    __Cr___optional_move_base_b371d<vector_f64, __Cr___optional_destruct_base_85709<vector_f64>>;

pub type __optional_move_base_vector_f32_0 =
    __Cr___optional_move_base_b371d<vector_f32, __Cr___optional_destruct_base_85709<vector_f32>>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_vector_Edge_0 = __Cr___optional_move_base_b371d<
    __Cr_vector_Edge_d92ad,
    __Cr___optional_destruct_base_85709<__Cr_vector_Edge_d92ad>,
>;

pub type __optional_move_base_vector_i32_0 =
    __Cr___optional_move_base_b371d<vector_i32, __Cr___optional_destruct_base_85709<vector_i32>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_vector_pair_fn_void_ptr_0 = __Cr___optional_move_base_b371d<
    __Cr_vector_pair_fn_void_ptr_13e9a,
    __Cr___optional_destruct_base_85709<__Cr_vector_pair_fn_void_ptr_13e9a>,
>;

pub type __optional_move_base_vector_string_0 =
    __Cr___optional_move_base_b371d<vector_string, __Cr___optional_destruct_base_85709<vector_string>>;

pub type __optional_move_base_vector_u8_0 =
    __Cr___optional_move_base_b371d<vector_JsType, __Cr___optional_destruct_base_85709<vector_JsType>>;

pub type __optional_move_base_vector_u32_0 =
    __Cr___optional_move_base_b371d<vector_BigO, __Cr___optional_destruct_base_85709<vector_BigO>>;

pub type __optional_move_base_vector_usize_0 = __Cr___optional_move_base_b371d<
    vector_ElementOfImplCorpusType,
    __Cr___optional_destruct_base_85709<vector_ElementOfImplCorpusType>,
>;

pub type __optional_move_base_vector_u16_0 =
    __Cr___optional_move_base_b371d<vector_u16, __Cr___optional_destruct_base_85709<vector_u16>>;

#[cfg(feature = "torque_base")]
pub type __optional_move_base_vector_TypeConstraint_0 =
    __Cr___optional_move_base_b371d<vector_TypeConstraint, __Cr___optional_destruct_base_85709<vector_TypeConstraint>>;

#[cfg(feature = "torque_base")]
pub type __optional_move_base_vector_TypeExpression_ptr_0 = __Cr___optional_move_base_b371d<
    vector_TypeExpression_ptr,
    __Cr___optional_destruct_base_85709<vector_TypeExpression_ptr>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_weak_ptr_NativeModule_0 = __Cr___optional_move_base_b371d<
    weak_ptr<NativeModule>,
    __Cr___optional_destruct_base_85709<weak_ptr<NativeModule>>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_OwnedRelativeTo_0 = __Cr___optional_move_base_b371d<
    temporal_rs_OwnedRelativeTo,
    __Cr___optional_destruct_base_85709<temporal_rs_OwnedRelativeTo>,
>;

#[cfg(feature = "cctest")]
pub type __optional_move_base_BackupIncumbentScope_0 = __Cr___optional_move_base_b371d<
    Context_BackupIncumbentScope,
    __Cr___optional_destruct_base_85709<Context_BackupIncumbentScope>,
>;

#[cfg(feature = "shell")]
pub type __optional_move_base_Scope_0 =
    __Cr___optional_move_base_b371d<Context_Scope, __Cr___optional_destruct_base_85709<Context_Scope>>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_IsolateWrapper_0 =
    __Cr___optional_move_base_b371d<IsolateWrapper, __Cr___optional_destruct_base_85709<IsolateWrapper>>;

#[cfg(feature = "testing")]
pub type __optional_move_base_Locker_0 =
    __Cr___optional_move_base_b371d<Locker, __Cr___optional_destruct_base_85709<Locker>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_MicrotasksScope_0 =
    __Cr___optional_move_base_b371d<MicrotasksScope, __Cr___optional_destruct_base_85709<MicrotasksScope>>;

#[cfg(feature = "shell")]
pub type __optional_move_base_SharedValueConveyor_0 =
    __Cr___optional_move_base_b371d<SharedValueConveyor, __Cr___optional_destruct_base_85709<SharedValueConveyor>>;

#[cfg(feature = "shell")]
pub type __optional_move_base_Utf8Value_0 =
    __Cr___optional_move_base_b371d<String__Utf8Value, __Cr___optional_destruct_base_85709<String__Utf8Value>>;

#[cfg(feature = "cctest")]
pub type __optional_move_base_TryCatch_0 =
    __Cr___optional_move_base_b371d<TryCatch, __Cr___optional_destruct_base_85709<TryCatch>>;

pub type __optional_move_base_MutexGuard_0 =
    __Cr___optional_move_base_b371d<LockGuard<Mutex>, __Cr___optional_destruct_base_85709<LockGuard<Mutex>>>;

pub type __optional_move_base_RecursiveMutexGuard_0 = __Cr___optional_move_base_b371d<
    LockGuard<RecursiveMutex>,
    __Cr___optional_destruct_base_85709<LockGuard<RecursiveMutex>>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_SmallVector_ValueNode_ptr_8_0 = __Cr___optional_move_base_b371d<
    SmallVector_ValueNode_ptr_8,
    __Cr___optional_destruct_base_85709<SmallVector_ValueNode_ptr_8>,
>;

#[cfg(feature = "shell")]
pub type __optional_move_base_UniqueArray_i8_0 =
    __Cr___optional_move_base_b371d<UniqueArray<i8, *mut i8>, __optional_destruct_base_UniqueArray_i8_0>;

#[cfg(feature = "v8")]
pub type __optional_move_base_SideEffectCheckScope_0 =
    __Cr___optional_move_base_b371d<SideEffectCheckScope, __Cr___optional_destruct_base_85709<SideEffectCheckScope>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_84da = __Cr___optional_move_base_b371d<
    SweepingOnMutatorThreadForGlobalHandlesScope,
    __Cr___optional_destruct_base_85709<SweepingOnMutatorThreadForGlobalHandlesScope>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_38bf = __Cr___optional_move_base_b371d<
    WeakProcessingForGlobalHandlesScope,
    __Cr___optional_destruct_base_85709<WeakProcessingForGlobalHandlesScope>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_AllocationCounter_0 =
    __Cr___optional_move_base_b371d<AllocationCounter, __Cr___optional_destruct_base_85709<AllocationCounter>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_AllowReindexScope_0 =
    __Cr___optional_move_base_b371d<AllowReindexScope, __Cr___optional_destruct_base_85709<AllowReindexScope>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_BitVector_0 =
    __Cr___optional_move_base_b371d<BitVector, __Cr___optional_destruct_base_48189<BitVector>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_HeritageParsingScope_0 = __Cr___optional_move_base_b371d<
    ClassScope_HeritageParsingScope,
    __Cr___optional_destruct_base_85709<ClassScope_HeritageParsingScope>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_CompactionSpace_0 =
    __Cr___optional_move_base_b371d<CompactionSpace, __Cr___optional_destruct_base_85709<CompactionSpace>>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_Ptr_0 = __Cr___optional_move_base_b371d<
    CppGCManaged_Ptr<NativeModule>,
    __Cr___optional_destruct_base_85709<CppGCManaged_Ptr<NativeModule>>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_CpuFeatureScope_0 =
    __Cr___optional_move_base_b371d<CpuFeatureScope, __Cr___optional_destruct_base_85709<CpuFeatureScope>>;

impl<_Tp: Copy> __Cr___optional_move_base_b371d<_Tp, __Cr___optional_destruct_base_85709<_Tp>> {
    #[inline]
    pub unsafe fn __Cr_dtor_6ffdf(this: *mut Self) {
        __Cr___optional_copy_base_8e90d::<_Tp, __Cr___optional_destruct_base_85709<_Tp>>::__Cr_dtor_d1a89(
            this as *mut __Cr___optional_copy_base_8e90d<_Tp, __Cr___optional_destruct_base_85709<_Tp>>,
        );
    }

    #[inline]
    pub unsafe fn __Cr_new_c12d1() -> Self {
        Self {
            base: __Cr___optional_copy_base_8e90d::<_Tp, __Cr___optional_destruct_base_85709<_Tp>>::__Cr_new_9ed1d(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __Cr___optional_copy_base_8e90d::<_Tp, __Cr___optional_destruct_base_85709<_Tp>>::ctor(
            this as *mut __Cr___optional_copy_base_8e90d<_Tp, __Cr___optional_destruct_base_85709<_Tp>>,
        );
    }
}

#[cfg(feature = "testing")]
pub type __optional_move_base_DirectHandleVector_JSFunction_0 = __Cr___optional_move_base_b371d<
    DirectHandleVector<JSFunction>,
    __Cr___optional_destruct_base_85709<DirectHandleVector<JSFunction>>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_DisableTemporaryObjectTracking_0 = __Cr___optional_move_base_b371d<
    DisableTemporaryObjectTracking,
    __Cr___optional_destruct_base_85709<DisableTemporaryObjectTracking>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_DisallowJavascriptExecution_0 = __Cr___optional_move_base_b371d<
    DisallowJavascriptExecution,
    __Cr___optional_destruct_base_85709<DisallowJavascriptExecution>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_6013 = __Cr___optional_move_base_b371d<
    DisallowSideEffectsInInterruptHandler,
    __Cr___optional_destruct_base_85709<DisallowSideEffectsInInterruptHandler>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_EmbedderStackStateScope_0 = __Cr___optional_move_base_b371d<
    EmbedderStackStateScope,
    __Cr___optional_destruct_base_85709<EmbedderStackStateScope>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_FastJsonStringifier_u16_0 = __Cr___optional_move_base_b371d<
    FastJsonStringifier<u16>,
    __Cr___optional_destruct_base_85709<FastJsonStringifier<u16>>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_GlobalSafepointScope_0 =
    __Cr___optional_move_base_b371d<GlobalSafepointScope, __Cr___optional_destruct_base_85709<GlobalSafepointScope>>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_HandleScope_0 =
    __Cr___optional_move_base_b371d<HandleScope, __Cr___optional_destruct_base_85709<HandleScope>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_IgnoreLocalGCRequests_0 =
    __Cr___optional_move_base_b371d<IgnoreLocalGCRequests, __Cr___optional_destruct_base_85709<IgnoreLocalGCRequests>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_ExceptionScope_0 = __Cr___optional_move_base_b371d<
    Isolate_ExceptionScope,
    __Cr___optional_destruct_base_85709<Isolate_ExceptionScope>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_IsolateSafepointScope_0 =
    __Cr___optional_move_base_b371d<IsolateSafepointScope, __Cr___optional_destruct_base_85709<IsolateSafepointScope>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_LinearAreaOriginalData_0 = __Cr___optional_move_base_b371d<
    LinearAreaOriginalData,
    __Cr___optional_destruct_base_85709<LinearAreaOriginalData>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_MainAllocator_0 =
    __Cr___optional_move_base_b371d<MainAllocator, __Cr___optional_destruct_base_85709<MainAllocator>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_Local_0 = __Cr___optional_move_base_b371d<
    MarkingWorklists_Local,
    __Cr___optional_destruct_base_85709<MarkingWorklists_Local>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_MemoryChunkAllocationResult_0 = __Cr___optional_move_base_b371d<
    MemoryAllocator_MemoryChunkAllocationResult,
    __Cr___optional_destruct_base_85709<MemoryAllocator_MemoryChunkAllocationResult>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_PooledVirtualMemory_0 = __Cr___optional_move_base_b371d<
    MemoryPool_PooledVirtualMemory,
    __Cr___optional_destruct_base_85709<MemoryPool_PooledVirtualMemory>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_OFStream_0 =
    __Cr___optional_move_base_b371d<OFStream, __Cr___optional_destruct_base_85709<OFStream>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_OptionalTimedHistogramScope_0 = __Cr___optional_move_base_b371d<
    OptionalTimedHistogramScope,
    __Cr___optional_destruct_base_85709<OptionalTimedHistogramScope>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_ParkedMutexGuard_0 =
    __Cr___optional_move_base_b371d<ParkedMutexGuard, __Cr___optional_destruct_base_85709<ParkedMutexGuard>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_base_BlockState_0_832b5 = __Cr___optional_move_base_b371d<
    ParserBase_BlockState<Parser>,
    __Cr___optional_destruct_base_85709<ParserBase_BlockState<Parser>>,
>;

#[cfg(feature = "v8")]
impl<T: Copy>
    __Cr___optional_move_base_b371d<
        ParserBase_BlockState<T>,
        __Cr___optional_destruct_base_85709<ParserBase_BlockState<T>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_dtor_e4ebb(this: *mut Self) {
        __Cr___optional_copy_base_8e90d::<
            ParserBase_BlockState<T>,
            __Cr___optional_destruct_base_85709<ParserBase_BlockState<T>>,
        >::__Cr_dtor_b3f59(
            this as *mut __Cr___optional_copy_base_8e90d<
                ParserBase_BlockState<T>,
                __Cr___optional_destruct_base_85709<ParserBase_BlockState<T>>,
            >,
        );
    }
}

#[cfg(feature = "v8")]
pub type __Cr___optional_move_base_BlockState_0_ab803 = __Cr___optional_move_base_b371d<
    ParserBase_BlockState<PreParser>,
    __Cr___optional_destruct_base_85709<ParserBase_BlockState<PreParser>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_PersistentHandlesScope_0 = __Cr___optional_move_base_b371d<
    PersistentHandlesScope,
    __Cr___optional_destruct_base_85709<PersistentHandlesScope>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_PooledPage_0 =
    __Cr___optional_move_base_b371d<PooledPage, __Cr___optional_destruct_base_85709<PooledPage>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_ProfilingMigrationObserver_0 = __Cr___optional_move_base_b371d<
    ProfilingMigrationObserver,
    __Cr___optional_destruct_base_85709<ProfilingMigrationObserver>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_RwxMemoryWriteScope_0 =
    __Cr___optional_move_base_b371d<RwxMemoryWriteScope, __Cr___optional_destruct_base_85709<RwxMemoryWriteScope>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_SafepointScope_0 =
    __Cr___optional_move_base_b371d<SafepointScope, __Cr___optional_destruct_base_85709<SafepointScope>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_SetCurrentIsolateScope_0 = __Cr___optional_move_base_b371d<
    SetCurrentIsolateScope,
    __Cr___optional_destruct_base_85709<SetCurrentIsolateScope>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_18f8 = __Cr___optional_move_base_b371d<
    SharedObjectConditionalSafePublishGuard,
    __Cr___optional_destruct_base_85709<SharedObjectConditionalSafePublishGuard>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_StdoutStream_0 =
    __Cr___optional_move_base_b371d<StdoutStream, __Cr___optional_destruct_base_85709<StdoutStream>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_FlatContent_0 =
    __Cr___optional_move_base_b371d<String__FlatContent, __Cr___optional_destruct_base_85709<String__FlatContent>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_SuppressDebug_0 =
    __Cr___optional_move_base_b371d<SuppressDebug, __Cr___optional_destruct_base_85709<SuppressDebug>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_JitPageReference_0 = __Cr___optional_move_base_b371d<
    ThreadIsolation_JitPageReference,
    __Cr___optional_destruct_base_85709<ThreadIsolation_JitPageReference>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_TimedHistogramScope_0 =
    __Cr___optional_move_base_b371d<TimedHistogramScope, __Cr___optional_destruct_base_85709<TimedHistogramScope>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_UnparkedScope_0 =
    __Cr___optional_move_base_b371d<UnparkedScope, __Cr___optional_destruct_base_85709<UnparkedScope>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_VMState_1_0 =
    __Cr___optional_move_base_b371d<VMState<1>, __Cr___optional_destruct_base_85709<VMState<1>>>;

#[cfg(feature = "v8")]
impl<const N: u16> __Cr___optional_move_base_b371d<VMState<N>, __Cr___optional_destruct_base_85709<VMState<N>>> {
    #[inline]
    pub unsafe fn __Cr_dtor_3cfd9(this: *mut Self) {
        __Cr___optional_copy_base_8e90d::<VMState<N>, __Cr___optional_destruct_base_85709<VMState<N>>>::__Cr_dtor_06deb(
            this as *mut __Cr___optional_copy_base_8e90d<VMState<N>, __Cr___optional_destruct_base_85709<VMState<N>>>,
        );
    }
}

#[cfg(feature = "v8")]
pub type __optional_move_base_VMState_9_0 =
    __Cr___optional_move_base_b371d<VMState<9>, __Cr___optional_destruct_base_85709<VMState<9>>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_VirtualMemory_0 =
    __Cr___optional_move_base_b371d<VirtualMemory, __Cr___optional_destruct_base_85709<VirtualMemory>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_Zone_0 = __Cr___optional_move_base_b371d<Zone, __Cr___optional_destruct_base_85709<Zone>>;

#[cfg(feature = "v8")]
impl __optional_move_base_Zone_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t_AccountingAllocator_ptr_ref_i8_array<const N: usize>(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut AccountingAllocator,
        p3: *const [i8; N],
    ) {
        __optional_copy_base_Zone_0::ctor_in_place_t_AccountingAllocator_ptr_ref_i8_array::<N>(
            this as *mut __optional_copy_base_Zone_0,
            p1,
            p2,
            p3,
        );
    }
}

#[cfg(feature = "v8")]
pub type __optional_move_base_ZoneList_bool_0 =
    __Cr___optional_move_base_b371d<ZoneList<bool>, __Cr___optional_destruct_base_48189<ZoneList<bool>>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_ZoneList_Vector_u8_0 =
    __Cr___optional_move_base_b371d<ZoneList<base_Vector_02473<u8>>, __optional_destruct_base_ZoneList_Vector_u8_1>;

#[cfg(feature = "v8")]
pub type __optional_move_base_ZoneList_Vector_u16_0 =
    __Cr___optional_move_base_b371d<ZoneList<base_Vector_02473<u16>>, __optional_destruct_base_ZoneList_Vector_u16_1>;

#[cfg(feature = "v8")]
pub type __optional_move_base_ZoneMap_i32_i32_0 =
    __Cr___optional_move_base_b371d<internal_ZoneMap_10317<i32, i32>, __optional_destruct_base_ZoneMap_i32_i32_0>;

#[cfg(feature = "v8")]
pub type __optional_move_base_4c2e = __Cr___optional_move_base_b371d<
    ZoneVector<pair_Variable_OpIndex>,
    __Cr___optional_destruct_base_85709<ZoneVector<pair_Variable_OpIndex>>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_ZoneVector_u8_0 =
    __Cr___optional_move_base_b371d<ZoneVector<u8>, __Cr___optional_destruct_base_85709<ZoneVector<u8>>>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_ZoneVector_CopyAssignable_0 = __Cr___optional_move_base_b371d<
    ZoneVector<CopyAssignable>,
    __Cr___optional_destruct_base_85709<ZoneVector<CopyAssignable>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_ZoneVector_MoveAssignable_0 = __Cr___optional_move_base_b371d<
    ZoneVector<MoveAssignable>,
    __Cr___optional_destruct_base_85709<ZoneVector<MoveAssignable>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_ZoneVector_NotAssignable_0 = __Cr___optional_move_base_b371d<
    ZoneVector<NotAssignable>,
    __Cr___optional_destruct_base_85709<ZoneVector<NotAssignable>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_ZoneVector_Trivial_0 =
    __Cr___optional_move_base_b371d<ZoneVector<Trivial>, __Cr___optional_destruct_base_85709<ZoneVector<Trivial>>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_ZoneVector_ZoneVector_bool_0 = __Cr___optional_move_base_b371d<
    ZoneVector<ZoneVector<bool>>,
    __optional_destruct_base_ZoneVector_ZoneVector_bool_0,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_BytecodeOffsetIterator_0 = __Cr___optional_move_base_b371d<
    BytecodeOffsetIterator,
    __Cr___optional_destruct_base_85709<BytecodeOffsetIterator>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_TFDataAndPipeline_0 = __Cr___optional_move_base_b371d<
    CodeAssemblerCompilationJob_TFDataAndPipeline,
    __Cr___optional_destruct_base_85709<CodeAssemblerCompilationJob_TFDataAndPipeline>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_ElementAccessInfo_0 =
    __Cr___optional_move_base_b371d<ElementAccessInfo, __Cr___optional_destruct_base_85709<ElementAccessInfo>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_NodeOriginTable_0 =
    __Cr___optional_move_base_b371d<NodeOriginTable, __Cr___optional_destruct_base_85709<NodeOriginTable>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_PipelineState_0 = __Cr___optional_move_base_b371d<
    PipelineCompilationJob_PipelineState,
    __Cr___optional_destruct_base_85709<PipelineCompilationJob_PipelineState>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_6cae = __Cr___optional_move_base_b371d<
    CatchScopeImpl<Assembler_ee4f>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_ee4f>>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_aeba = __Cr___optional_move_base_b371d<
    CatchScopeImpl<Assembler_GraphVisitor_18f2>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_18f2>>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_9bb3 = __Cr___optional_move_base_b371d<
    CatchScopeImpl<Assembler_GraphVisitor_a18e>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_a18e>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_ef49 = __Cr___optional_move_base_b371d<
    CatchScopeImpl<Assembler_GraphVisitor_edd0>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_edd0>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_9708 = __Cr___optional_move_base_b371d<
    CatchScopeImpl<Assembler_GraphVisitor_d67f>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_d67f>>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_d24b = __Cr___optional_move_base_b371d<
    CatchScopeImpl<Assembler_GraphVisitor_81c9>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_81c9>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_ce21 = __Cr___optional_move_base_b371d<
    CatchScopeImpl<Assembler_GraphVisitor_1320>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_1320>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_5184 = __Cr___optional_move_base_b371d<
    CatchScopeImpl<Assembler_GraphVisitor_7f3a>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_7f3a>>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_029f = __Cr___optional_move_base_b371d<
    CatchScopeImpl<Assembler_GraphVisitor_83cf>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_83cf>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_d134 = __Cr___optional_move_base_b371d<
    CatchScopeImpl<Assembler_GraphVisitor_f472>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_f472>>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_14d8 = __Cr___optional_move_base_b371d<
    CatchScopeImpl<Assembler_GraphVisitor_0103>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_0103>>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_5175 = __Cr___optional_move_base_b371d<
    CatchScopeImpl<Assembler_GraphVisitor_ba3d>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_ba3d>>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_8d79 = __Cr___optional_move_base_b371d<
    CatchScopeImpl<Assembler_GraphVisitor_23d7>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_23d7>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_d23c = __Cr___optional_move_base_b371d<
    CatchScopeImpl<Assembler_GraphVisitor_accf>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_accf>>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_ac87 = __Cr___optional_move_base_b371d<
    CatchScopeImpl<Assembler_GraphVisitor_e513>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_e513>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_ed0a = __Cr___optional_move_base_b371d<
    CatchScopeImpl<Assembler_GraphVisitor_fe30>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_fe30>>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_149f = __Cr___optional_move_base_b371d<
    CatchScopeImpl<Assembler_GraphVisitor_8128>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_8128>>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_3427 = __Cr___optional_move_base_b371d<
    CatchScopeImpl<Assembler_GraphVisitor_9720>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_9720>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_450b = __Cr___optional_move_base_b371d<
    CatchScopeImpl<Assembler_GraphVisitor_LoopPeelingReducer>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_LoopPeelingReducer>>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_cfdb = __Cr___optional_move_base_b371d<
    CatchScopeImpl<Assembler_GraphVisitor_0a00>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_0a00>>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_22f9 = __Cr___optional_move_base_b371d<
    CatchScopeImpl<Assembler_GraphVisitor_5b86>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_5b86>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_a36b = __Cr___optional_move_base_b371d<
    CatchScopeImpl<Assembler_GraphVisitor_04bb>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_04bb>>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_97a3 = __Cr___optional_move_base_b371d<
    CatchScopeImpl<Assembler_GraphVisitor_9ab6>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_9ab6>>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_a5e4 = __Cr___optional_move_base_b371d<
    CatchScopeImpl<Assembler_GraphVisitor_1865>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_1865>>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_f210 = __Cr___optional_move_base_b371d<
    CatchScopeImpl<Assembler_GraphVisitor_7bc5>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_7bc5>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_033c = __Cr___optional_move_base_b371d<
    CatchScopeImpl<Assembler_GraphVisitor_01e4>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_01e4>>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_f744 = __Cr___optional_move_base_b371d<
    CatchScopeImpl<Assembler_GraphVisitor_46d9>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_46d9>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_e83e = __Cr___optional_move_base_b371d<
    CatchScopeImpl<Assembler_GraphVisitor_4f84>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_4f84>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_47c2 = __Cr___optional_move_base_b371d<
    CatchScopeImpl<Assembler_GraphVisitor_79d5>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_79d5>>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_4e1f = __Cr___optional_move_base_b371d<
    CatchScopeImpl<Assembler_GraphVisitor_c1bf>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_c1bf>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_05eb = __Cr___optional_move_base_b371d<
    CatchScopeImpl<Assembler_GraphVisitor_f4d1>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_f4d1>>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_5fd5 = __Cr___optional_move_base_b371d<
    CatchScopeImpl<Assembler_GraphVisitor_242c>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_242c>>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_ae27 = __Cr___optional_move_base_b371d<
    CatchScopeImpl<Assembler_GraphVisitor_a13d>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_a13d>>,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_4ef6 = __Cr___optional_move_base_b371d<
    CatchScopeImpl<Assembler_GraphVisitor_d259>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_d259>>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_651b = __Cr___optional_move_base_b371d<
    CatchScopeImpl<Assembler_GraphVisitor_c47c>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_c47c>>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_1201 = __Cr___optional_move_base_b371d<
    CatchScopeImpl<Assembler_GraphVisitor_bef9>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_bef9>>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_4a47 = __Cr___optional_move_base_b371d<
    CatchScopeImpl<Assembler_GraphVisitor_WasmRevecReducer>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_WasmRevecReducer>>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_1efc = __Cr___optional_move_base_b371d<
    CatchScopeImpl<Assembler_GraphVisitor_WasmShuffleReducer>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor_WasmShuffleReducer>>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_e5b8 = __Cr___optional_move_base_b371d<
    CatchScopeImpl<Assembler_GraphVisitor>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_GraphVisitor>>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_f360 = __Cr___optional_move_base_b371d<
    CatchScopeImpl<Assembler_ReschedulingReducer_GraphVisitor>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_ReschedulingReducer_GraphVisitor>>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_d46b = __Cr___optional_move_base_b371d<
    CatchScopeImpl<Assembler_9a5c>,
    __Cr___optional_destruct_base_85709<CatchScopeImpl<Assembler_9a5c>>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_FixedOpIndexSidetable_Liveness_0 = __Cr___optional_move_base_b371d<
    FixedOpIndexSidetable<u8>,
    __Cr___optional_destruct_base_85709<FixedOpIndexSidetable<u8>>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_MemoryAnalyzer_0 =
    __Cr___optional_move_base_b371d<MemoryAnalyzer, __Cr___optional_destruct_base_85709<MemoryAnalyzer>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_PipelineData_0 =
    __Cr___optional_move_base_b371d<PipelineData, __Cr___optional_destruct_base_85709<PipelineData>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_UseMap_0 =
    __Cr___optional_move_base_b371d<UseMap, __Cr___optional_destruct_base_85709<UseMap>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_CodegenComponent_0 =
    __Cr___optional_move_base_b371d<CodegenComponent, __Cr___optional_destruct_base_85709<CodegenComponent>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_GraphComponent_0 =
    __Cr___optional_move_base_b371d<GraphComponent, __Cr___optional_destruct_base_85709<GraphComponent>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_InstructionComponent_0 =
    __Cr___optional_move_base_b371d<InstructionComponent, __Cr___optional_destruct_base_85709<InstructionComponent>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_RegisterComponent_0 =
    __Cr___optional_move_base_b371d<RegisterComponent, __Cr___optional_destruct_base_85709<RegisterComponent>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_ContextScope_0 = __Cr___optional_move_base_b371d<
    BytecodeGenerator_ContextScope,
    __Cr___optional_destruct_base_85709<BytecodeGenerator_ContextScope>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_CurrentScope_0 = __Cr___optional_move_base_b371d<
    BytecodeGenerator_CurrentScope,
    __Cr___optional_destruct_base_85709<BytecodeGenerator_CurrentScope>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_HoleCheckElisionScope_0 = __Cr___optional_move_base_b371d<
    BytecodeGenerator_HoleCheckElisionScope,
    __Cr___optional_destruct_base_85709<BytecodeGenerator_HoleCheckElisionScope>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_BasicBlockRef_0 =
    __Cr___optional_move_base_b371d<BasicBlockRef, __Cr___optional_destruct_base_48189<BasicBlockRef>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_MaglevGraphLabellerScope_0 = __Cr___optional_move_base_b371d<
    MaglevGraphLabellerScope,
    __Cr___optional_destruct_base_85709<MaglevGraphLabellerScope>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_LoopInfo_0 = __Cr___optional_move_base_b371d<
    MaglevLoopPeeler_LoopInfo,
    __Cr___optional_destruct_base_85709<MaglevLoopPeeler_LoopInfo>,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_base_PendingSplice_0_670c9 = __Cr___optional_move_base_b371d<
    MaglevReducer_PendingSplice<MaglevGraphBuilder>,
    __Cr___optional_destruct_base_85709<MaglevReducer_PendingSplice<MaglevGraphBuilder>>,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_base_PendingSplice_0_1318e = __Cr___optional_move_base_b371d<
    MaglevReducer_PendingSplice<MaglevGraphOptimizer>,
    __Cr___optional_destruct_base_85709<MaglevReducer_PendingSplice<MaglevGraphOptimizer>>,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_base_PendingSplice_0_12106 = __Cr___optional_move_base_b371d<
    MaglevReducer_PendingSplice<MaglevPhiRepresentationSelector>,
    __Cr___optional_destruct_base_85709<MaglevReducer_PendingSplice<MaglevPhiRepresentationSelector>>,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_base_PendingSplice_0_8c5ac = __Cr___optional_move_base_b371d<
    MaglevReducer_PendingSplice<MaglevRangeVerificationProcessor>,
    __Cr___optional_destruct_base_85709<MaglevReducer_PendingSplice<MaglevRangeVerificationProcessor>>,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_base_PendingSplice_0_a443e = __Cr___optional_move_base_b371d<
    MaglevReducer_PendingSplice<RecomputeKnownNodeAspectsProcessor>,
    __Cr___optional_destruct_base_85709<MaglevReducer_PendingSplice<RecomputeKnownNodeAspectsProcessor>>,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_base_PendingSplice_0_1a150 = __Cr___optional_move_base_b371d<
    MaglevReducer_PendingSplice<TruncationProcessor>,
    __Cr___optional_destruct_base_85709<MaglevReducer_PendingSplice<TruncationProcessor>>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_Label_0 = __Cr___optional_move_base_b371d<
    SubgraphBase_Label<MaglevGraphBuilder_MaglevSubGraphBuilder, MaglevGraphBuilder>,
    __optional_destruct_base_Label_0,
>;

#[cfg(feature = "torque_base")]
pub type __optional_move_base_AnnotationParameter_0 =
    __Cr___optional_move_base_b371d<AnnotationParameter, __Cr___optional_destruct_base_85709<AnnotationParameter>>;

#[cfg(feature = "torque_base")]
pub type __optional_move_base_Binding_LocalLabel_0 =
    __Cr___optional_move_base_b371d<Binding<LocalLabel>, __Cr___optional_destruct_base_85709<Binding<LocalLabel>>>;

#[cfg(feature = "torque_base")]
pub type __optional_move_base_BitField_0 =
    __Cr___optional_move_base_b371d<BitField, __Cr___optional_destruct_base_85709<BitField>>;

#[cfg(feature = "torque_base")]
pub type __optional_move_base_CfgAssembler_0 =
    __Cr___optional_move_base_b371d<CfgAssembler, __Cr___optional_destruct_base_85709<CfgAssembler>>;

#[cfg(feature = "torque_base")]
pub type __optional_move_base_ImplicitParameters_0 =
    __Cr___optional_move_base_b371d<ImplicitParameters, __Cr___optional_destruct_base_85709<ImplicitParameters>>;

#[cfg(feature = "torque_base")]
pub type __optional_move_base_LocationReference_0 =
    __Cr___optional_move_base_b371d<LocationReference, __Cr___optional_destruct_base_85709<LocationReference>>;

#[cfg(feature = "torque_base")]
pub type __optional_move_base_NameAndType_0 =
    __Cr___optional_move_base_b371d<NameAndType, __Cr___optional_destruct_base_85709<NameAndType>>;

#[cfg(feature = "torque_base")]
pub type __optional_move_base_ParseResult_0 =
    __Cr___optional_move_base_b371d<ParseResult, __Cr___optional_destruct_base_85709<ParseResult>>;

#[cfg(feature = "torque_base")]
pub type __optional_move_base_SourceFileMap_0 =
    __Cr___optional_move_base_b371d<SourceFileMap, __Cr___optional_destruct_base_85709<SourceFileMap>>;

#[cfg(feature = "torque_base")]
pub type __optional_move_base_SpecializationKey_GenericType_0 = __Cr___optional_move_base_b371d<
    SpecializationKey<GenericType>,
    __Cr___optional_destruct_base_85709<SpecializationKey<GenericType>>,
>;

#[cfg(feature = "torque_base")]
pub type __optional_move_base_Stack_const_Type_ptr_0 = __Cr___optional_move_base_b371d<
    Stack<*const crate::src::torque::types::Type>,
    __Cr___optional_destruct_base_85709<Stack<*const crate::src::torque::types::Type>>,
>;

#[cfg(feature = "torque_base")]
impl<T: Copy> __Cr___optional_move_base_b371d<Stack<T>, __Cr___optional_destruct_base_85709<Stack<T>>> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_d42f9(p1: in_place_t, p2: *mut Stack<T>) -> Self {
        Self { base: __Cr___optional_copy_base_8e90d::<Stack<T>, __Cr___optional_destruct_base_85709<Stack<T>>>::__Cr_new_in_place_t_T_297c7(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_f9e5d(this: *mut Self) {
        __Cr___optional_copy_base_8e90d::<Stack<T>, __Cr___optional_destruct_base_85709<Stack<T>>>::__Cr_dtor_d6d1b(
            this as *mut __Cr___optional_copy_base_8e90d<Stack<T>, __Cr___optional_destruct_base_85709<Stack<T>>>,
        );
    }
}

#[cfg(feature = "torque_base")]
pub type __optional_move_base_Stack_string_0 =
    __Cr___optional_move_base_b371d<Stack<string>, __Cr___optional_destruct_base_85709<Stack<string>>>;

#[cfg(feature = "torque_base")]
pub type __optional_move_base_Stack_DefinitionLocation_0 = __Cr___optional_move_base_b371d<
    Stack<DefinitionLocation>,
    __Cr___optional_destruct_base_85709<Stack<DefinitionLocation>>,
>;

#[cfg(feature = "torque_base")]
pub type __optional_move_base_TorqueMessage_0 =
    __Cr___optional_move_base_b371d<TorqueMessage, __Cr___optional_destruct_base_85709<TorqueMessage>>;

#[cfg(feature = "torque_base")]
pub type __optional_move_base_VisitResult_0 =
    __Cr___optional_move_base_b371d<VisitResult, __Cr___optional_destruct_base_85709<VisitResult>>;

#[cfg(feature = "torque_base")]
pub type __optional_move_base_IncludeGuardScope_0 =
    __Cr___optional_move_base_b371d<IncludeGuardScope, __Cr___optional_destruct_base_85709<IncludeGuardScope>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_CompileLazyTimingScope_0 = __Cr___optional_move_base_b371d<
    CompileLazyTimingScope,
    __Cr___optional_destruct_base_85709<CompileLazyTimingScope>,
>;

#[cfg(feature = "v8")]
pub type __optional_move_base_TraceFunctionExit_0 = __Cr___optional_move_base_b371d<
    LiftoffCompiler_TraceFunctionExit,
    __Cr___optional_destruct_base_85709<LiftoffCompiler_TraceFunctionExit>,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_base_CodeSpaceWriteScope_0 =
    __Cr___optional_move_base_b371d<CodeSpaceWriteScope, __Cr___optional_destruct_base_85709<CodeSpaceWriteScope>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_CompilationEnv_0 =
    __Cr___optional_move_base_b371d<CompilationEnv, __Cr___optional_destruct_base_85709<CompilationEnv>>;

#[cfg(feature = "testing")]
pub type __optional_move_base_WasmCompilationResult_0 =
    __Cr___optional_move_base_b371d<WasmCompilationResult, __Cr___optional_destruct_base_85709<WasmCompilationResult>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_GeneratorRecursionScope_0 = __Cr___optional_move_base_b371d<
    BodyGen_GeneratorRecursionScope,
    __Cr___optional_destruct_base_85709<BodyGen_GeneratorRecursionScope>,
>;

#[cfg(feature = "testing")]
pub type __optional_move_base_ExecutionResult_0 =
    __Cr___optional_move_base_b371d<ExecutionResult, __Cr___optional_destruct_base_85709<ExecutionResult>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_String16_0 =
    __Cr___optional_move_base_b371d<String16, __Cr___optional_destruct_base_85709<String16>>;

#[cfg(feature = "v8")]
pub type __optional_move_base_Binary_0 =
    __Cr___optional_move_base_b371d<Binary, __Cr___optional_destruct_base_85709<Binary>>;

impl<_Tp: Copy> __Cr___optional_move_base_b371d<_Tp, __Cr___optional_destruct_base_48189<_Tp>> {
    #[inline]
    pub unsafe fn __Cr_new_c79f9() -> Self {
        Self {
            base: __Cr___optional_copy_base_8e90d::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr_new_80daf(),
            _of: std::marker::PhantomData,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___optional_copy_assign_base_754c9<_Tp> {
    pub base: __Cr___optional_move_base_2a4f5<_Tp, __Cr___optional_copy_base_def05<_Tp>>,
}

impl<_Tp: Copy> __Cr___optional_copy_assign_base_754c9<_Tp> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_1be15(p1: in_place_t, p2: _Tp) -> Self {
        Self { base: __Cr___optional_move_base_2a4f5::<_Tp, __Cr___optional_copy_base_def05<_Tp>>::__Cr_new_in_place_t_T_f76c5(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_fd653() -> Self {
        Self { base: __Cr___optional_move_base_2a4f5::<_Tp, __Cr___optional_copy_base_def05<_Tp>>::__Cr_new_8fe6b() }
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_T_890cb(this: *mut Self, p1: *mut Self) -> *mut Self {
        __Cr___optional_move_base_2a4f5::<_Tp, __Cr___optional_copy_base_def05<_Tp>>::__Cr_op_assign_T_720f9(
            this as *mut __Cr___optional_move_base_2a4f5<_Tp, __Cr___optional_copy_base_def05<_Tp>>,
            p1 as *mut __Cr___optional_move_base_2a4f5<_Tp, __Cr___optional_copy_base_def05<_Tp>>,
        );
        this
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __Cr___optional_move_base_2a4f5::<_Tp, __Cr___optional_copy_base_def05<_Tp>>::ctor(
            this as *mut __Cr___optional_move_base_2a4f5<_Tp, __Cr___optional_copy_base_def05<_Tp>>,
        );
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_T_9f919(this: *mut Self, p1: *const Self) -> *mut Self {
        __Cr___optional_move_base_2a4f5::<_Tp, __Cr___optional_copy_base_def05<_Tp>>::__Cr_op_assign_T_fed2f(
            this as *mut __Cr___optional_move_base_2a4f5<_Tp, __Cr___optional_copy_base_def05<_Tp>>,
            p1 as *const __Cr___optional_move_base_2a4f5<_Tp, __Cr___optional_copy_base_def05<_Tp>>,
        );
        this
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_5a25f(p1: in_place_t, p2: *const _Tp) -> Self {
        Self { base: __Cr___optional_move_base_2a4f5::<_Tp, __Cr___optional_copy_base_def05<_Tp>>::__Cr_new_in_place_t_T_38bb7(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_c1c93(p1: in_place_t, p2: *mut _Tp) -> Self {
        Self { base: __Cr___optional_move_base_2a4f5::<_Tp, __Cr___optional_copy_base_def05<_Tp>>::__Cr_new_in_place_t_T_6025b(p1, p2) }
    }
}

impl __Cr___optional_copy_assign_base_754c9<i32> {
    #[inline]
    pub unsafe fn __Cr_new_9e945() -> Self { Self { base: __Cr___optional_move_base_Type_1_0381d::__Cr_new_0ca37() } }
}

impl __Cr___optional_copy_assign_base_754c9<i8> {
    #[inline]
    pub unsafe fn __Cr_new_4c385() -> Self { Self { base: __optional_move_base_i8_1::__Cr_new_6669d() } }
}

impl<T: Copy> __Cr___optional_copy_assign_base_754c9<*const T> {
    #[inline]
    pub unsafe fn __Cr_new_cfdf1() -> Self {
        Self {
            base:
                __Cr___optional_move_base_2a4f5::<*const T, __Cr___optional_copy_base_def05<*const T>>::__Cr_new_3349b(),
        }
    }
}

impl<T: Copy> __Cr___optional_copy_assign_base_754c9<*mut T> {
    #[inline]
    pub unsafe fn __Cr_new_63a0b() -> Self {
        Self {
            base: __Cr___optional_move_base_2a4f5::<*mut T, __Cr___optional_copy_base_def05<*mut T>>::__Cr_new_5c8a9(),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_fb487<U: Copy>(p1: in_place_t, p2: *mut U) -> Self {
        Self { base: __Cr___optional_move_base_2a4f5::<*mut T, __Cr___optional_copy_base_def05<*mut T>>::__Cr_new_in_place_t_T_9e069::<U>(p1, p2) }
    }
}

impl __Cr___optional_copy_assign_base_754c9<u8> {
    #[inline]
    pub unsafe fn __Cr_new_6d691() -> Self { Self { base: __optional_move_base_CollectionType_1::__Cr_new_43809() } }
}

impl __Cr___optional_copy_assign_base_754c9<usize> {
    #[inline]
    pub unsafe fn __Cr_new_46a33() -> Self {
        Self { base: __optional_move_base_ElementOfImplCorpusType_1::__Cr_new_44cf9() }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_i32_ref_adf9b(p1: in_place_t, p2: i32) -> Self {
        Self { base: __optional_move_base_ElementOfImplCorpusType_1::__Cr_new_in_place_t_i32_ref_f60bd(p1, p2) }
    }
}

pub type __optional_copy_assign_base_array_i32_4_1 = __Cr___optional_copy_assign_base_754c9<__Cr_array_b7f31<i32, 4>>;

pub type __optional_copy_assign_base_array_u8_16_1 = __Cr___optional_copy_assign_base_754c9<__Cr_array_b7f31<u8, 16>>;

pub type __optional_copy_assign_base_string_view_1 =
    __Cr___optional_copy_assign_base_754c9<basic_string_view<i8, char_traits_i8>>;

impl __optional_copy_assign_base_string_view_1 {
    #[inline]
    pub unsafe fn new_in_place_t_i8_array_ref<const N: usize>(p1: in_place_t, p2: *const [i8; N]) -> Self {
        Self { base: __optional_move_base_string_view_1::new_in_place_t_i8_array_ref::<N>(p1, p2) }
    }
}

#[cfg(feature = "unittests")]
pub type __optional_copy_assign_base_59bc = __Cr___optional_copy_assign_base_754c9<
    __Cr_variant_38731<ElementOfImplCorpusType, i32, __union_0_0_ElementOfImplCorpusType_i32>,
>;

#[cfg(feature = "v8")]
impl __Cr___optional_copy_assign_base_754c9<temporal_rs_ArithmeticOverflow> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Value_ref_eaa7b(p1: in_place_t, p2: ArithmeticOverflow_Value) -> Self {
        Self { base: __optional_move_base_ArithmeticOverflow_1::__Cr_new_in_place_t_Value_ref_b43d5(p1, p2) }
    }
}

impl __Cr___optional_copy_assign_base_754c9<u32> {
    #[inline]
    pub unsafe fn __Cr_new_84547() -> Self { Self { base: __optional_move_base_Value_1::__Cr_new_eb7bd() } }
}

impl __Cr___optional_copy_assign_base_754c9<u16> {
    #[inline]
    pub unsafe fn __Cr_new_bf53b() -> Self { Self { base: __optional_move_base_u16_1::__Cr_new_31029() } }
}

pub type __optional_copy_assign_base_Flags_Flag_u32_1 = __Cr___optional_copy_assign_base_754c9<Flags<u32, u32>>;

pub type __optional_copy_assign_base_Flags_1 = __Cr___optional_copy_assign_base_754c9<Flags<i32, i32>>;

impl __Cr___optional_copy_assign_base_754c9<MemoryRegion> {
    #[inline]
    pub unsafe fn ctor_in_place_t(this: *mut Self, p1: in_place_t, p2: *mut MemoryRegion) {
        __Cr___optional_move_base_MemoryRegion_1_b8ca4::ctor_in_place_t(
            this as *mut __Cr___optional_move_base_MemoryRegion_1_b8ca4,
            p1,
            p2,
        );
    }
}

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_JSDispatchHandle_1 =
    __Cr___optional_copy_assign_base_754c9<StrongAlias<JSDispatchHandleAliasTag, u32>>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_ResizableFlag_1 =
    __Cr___optional_copy_assign_base_754c9<StrongAlias<ResizableFlagTag, bool>>;

#[cfg(feature = "v8")]
impl __Cr___optional_copy_assign_base_754c9<Handle<Object>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_87175<T: Copy>(p1: in_place_t, p2: Handle<T>) -> Self {
        Self { base: __optional_move_base_Handle_Object_1::__Cr_new_in_place_t_T_d24b1::<T>(p1, p2) }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __Cr___optional_copy_assign_base_754c9<MaybeDirectHandle<T>> {
    #[inline]
    pub unsafe fn new_in_place_t_NullMaybeType_ref(p1: in_place_t, p2: NullMaybeType) -> Self {
        Self {
            base: __Cr___optional_move_base_2a4f5::<
                MaybeDirectHandle<T>,
                __Cr___optional_copy_base_def05<MaybeDirectHandle<T>>,
            >::new_in_place_t_NullMaybeType_ref(p1, p2),
        }
    }
}

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_AllowHandleDereference_1 =
    __Cr___optional_copy_assign_base_754c9<internal_PerThreadAssertScopeEmpty_b2a27<true, 4>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_copy_assign_base_FreelistHead_1_1ccfb =
    __Cr___optional_copy_assign_base_754c9<SegmentedTable_FreelistHead<CppHeapPointerTableEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_copy_assign_base_FreelistHead_1_27a74 =
    __Cr___optional_copy_assign_base_754c9<SegmentedTable_FreelistHead<ExternalPointerTableEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_copy_assign_base_FreelistHead_1_ed121 =
    __Cr___optional_copy_assign_base_754c9<SegmentedTable_FreelistHead<JSDispatchEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_copy_assign_base_FreelistHead_1_2ba4b =
    __Cr___optional_copy_assign_base_754c9<SegmentedTable_FreelistHead<TrustedPointerTableEntry, 67108864>>;

#[cfg(feature = "v8")]
impl<T: Copy> __Cr___optional_copy_assign_base_754c9<TNode<T>> {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_b0b15<U: Copy>(p1: in_place_t, p2: TNode<U>) -> Self {
        Self { base: __Cr___optional_move_base_2a4f5::<TNode<T>, __Cr___optional_copy_base_def05<TNode<T>>>::__Cr_new_in_place_t_T_8c603::<U>(p1, p2) }
    }
}

#[cfg(feature = "v8")]
impl __Cr___optional_copy_assign_base_754c9<TNode<JSReceiver>> {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_c76cd<T: Copy>(
        p1: in_place_t,
        p2: *mut CodeAssembler_CheckedNode<T, true, false>,
    ) -> Self {
        Self { base: __optional_move_base_TNode_JSReceiver_1::__Cr_new_in_place_t_T_a8c0d::<T>(p1, p2) }
    }
}

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_Tagged_Code_1 =
    __Cr___optional_copy_assign_base_754c9<internal_Tagged_c3d49<Code, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_Tagged_ConsString_1 =
    __Cr___optional_copy_assign_base_754c9<internal_Tagged_c3d49<ConsString, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_Tagged_DebugInfo_1 =
    __Cr___optional_copy_assign_base_754c9<internal_Tagged_c3d49<DebugInfo, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_Tagged_GcSafeCode_1 =
    __Cr___optional_copy_assign_base_754c9<internal_Tagged_c3d49<GcSafeCode, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_Tagged_InstructionStream_1 =
    __Cr___optional_copy_assign_base_754c9<internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_Tagged_JSFunction_1 =
    __Cr___optional_copy_assign_base_754c9<internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_Tagged_NativeContext_1 =
    __Cr___optional_copy_assign_base_754c9<internal_Tagged_c3d49<NativeContext, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_Tagged_PropertyCell_1 =
    __Cr___optional_copy_assign_base_754c9<internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_Tagged_Script_1 =
    __Cr___optional_copy_assign_base_754c9<internal_Tagged_c3d49<Script, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_ed80 =
    __Cr___optional_copy_assign_base_754c9<internal_Tagged_351e1<Union_Smi_b316, Tagged_Object>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_copy_assign_base_KnownCondition_1_a23bb = __Cr___optional_copy_assign_base_754c9<
    BranchEliminationReducer_KnownCondition<EmitProjectionReducer<ValueNumberingReducer_dc90>>,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_copy_assign_base_KnownCondition_1_4bf30 = __Cr___optional_copy_assign_base_754c9<
    BranchEliminationReducer_KnownCondition<EmitProjectionReducer<ValueNumberingReducer_eec5>>,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_copy_assign_base_KnownCondition_1_c41eb = __Cr___optional_copy_assign_base_754c9<
    BranchEliminationReducer_KnownCondition<turboshaft_LateLoadEliminationReducer_5058f<WasmCodeCoverageReducer_4963>>,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_copy_assign_base_KnownCondition_1_036fd = __Cr___optional_copy_assign_base_754c9<
    BranchEliminationReducer_KnownCondition<MachineOptimizationReducer<EmitProjectionReducer_2ea3>>,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_copy_assign_base_Snapshot_1_ccffc =
    __Cr___optional_copy_assign_base_754c9<SnapshotTable_Snapshot<OpIndex, VariableData>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_copy_assign_base_Snapshot_1_99955 =
    __Cr___optional_copy_assign_base_754c9<SnapshotTable_Snapshot<StoreObservability, MaybeRedundantStoresKeyData>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_copy_assign_base_Snapshot_1_19222 =
    __Cr___optional_copy_assign_base_754c9<SnapshotTable_Snapshot<Type, NoKeyData>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_copy_assign_base_Variable_1_079fb = __Cr___optional_copy_assign_base_754c9<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
>;

#[cfg(feature = "v8")]
impl __Cr___optional_copy_assign_base_754c9<Type> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_6918d<const N: usize>(p1: in_place_t, p2: *mut WordType<N>) -> Self {
        Self { base: __Cr___optional_move_base_Type_1_cb762::__Cr_new_in_place_t_T_95b0b::<N>(p1, p2) }
    }
}

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_V_Word32_1 = __Cr___optional_copy_assign_base_754c9<V<WordWithBits<32>>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_copy_assign_base_Variable_1_ff443 = __Cr___optional_copy_assign_base_754c9<
    SubgraphBase_Variable<MaglevGraphBuilder_MaglevSubGraphBuilder, MaglevGraphBuilder>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___optional_copy_assign_base_bbc01<_Tp, T> {
    pub base: T,
    pub _of: std::marker::PhantomData<_Tp>,
}

impl __Cr___optional_copy_assign_base_bbc01<Cord, __optional_move_base_Cord_0> {
    #[inline]
    pub unsafe fn ctor_in_place_t_Cord_ref(this: *mut Self, p1: in_place_t, p2: *mut Cord) {
        __optional_move_base_Cord_0::ctor_in_place_t_Cord_ref(this as *mut __optional_move_base_Cord_0, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_ca831(this: *mut Self) {
        __optional_move_base_Cord_0::__Cr_dtor_78325(this as *mut __optional_move_base_Cord_0);
    }
}

impl __Cr___optional_copy_assign_base_bbc01<Stream, __optional_move_base_Stream_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_7cf21(this: *mut Self) {
        __optional_move_base_Stream_0::__Cr_dtor_42c65(this as *mut __optional_move_base_Stream_0);
    }
}

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_InternalScope_0_0_0 = __Cr___optional_copy_assign_base_bbc01<
    StatsCollector_InternalScope<0, 0>,
    __optional_move_base_InternalScope_0_0_0,
>;

#[cfg(feature = "unittests")]
pub type __optional_copy_assign_base_DictionaryEntry_string_0 =
    __Cr___optional_copy_assign_base_bbc01<DictionaryEntry<string>, __optional_move_base_DictionaryEntry_string_0>;

#[cfg(feature = "unittests")]
pub type __optional_copy_assign_base_DictionaryEntry_vector_i32_0 = __Cr___optional_copy_assign_base_bbc01<
    DictionaryEntry<vector_i32>,
    __optional_move_base_DictionaryEntry_vector_i32_0,
>;

#[cfg(feature = "unittests")]
impl<T: Copy>
    __Cr___optional_copy_assign_base_bbc01<
        DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        __Cr___optional_move_base_b371d<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_857c7(
        p1: in_place_t,
        p2: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    ) -> Self {
        Self {
            base: __Cr___optional_move_base_b371d::<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            >::__Cr_new_in_place_t_T_2cf97(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_3e17d(this: *mut Self) {
        __Cr___optional_move_base_b371d::<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        >::__Cr_dtor_daa79(
            this as *mut __Cr___optional_move_base_b371d<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            >,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_ca113(this: *mut Self, p1: *const Self)
    where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        __Cr___optional_move_base_b371d::<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        >::__Cr_ctor_T_1fe8d(
            this as *mut __Cr___optional_move_base_b371d<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            >,
            p1 as *const __Cr___optional_move_base_b371d<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            >,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_72467(this: *mut Self, p1: *mut Self) {
        __Cr___optional_move_base_b371d::<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        >::__Cr_ctor_T_341f9(
            this as *mut __Cr___optional_move_base_b371d<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            >,
            p1 as *mut __Cr___optional_move_base_b371d<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            >,
        );
    }
}

#[cfg(feature = "unittests")]
pub type __optional_copy_assign_base_DictionaryEntry_vector_u8_0 = __Cr___optional_copy_assign_base_bbc01<
    DictionaryEntry<vector_JsType>,
    __optional_move_base_DictionaryEntry_vector_u8_0,
>;

#[cfg(feature = "unittests")]
pub type __optional_copy_assign_base_DictionaryEntry_vector_u16_0 = __Cr___optional_copy_assign_base_bbc01<
    DictionaryEntry<vector_u16>,
    __optional_move_base_DictionaryEntry_vector_u16_0,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_copy_assign_base_function_fn_0_ae08d = __Cr___optional_copy_assign_base_bbc01<
    __Cr_function_703b7<*mut vector_map_string_Value, *const __policy_storage>,
    __Cr___optional_move_base_function_fn_0_aeb64,
>;

pub type __Cr___optional_copy_assign_base_function_fn_0_4d34e = __Cr___optional_copy_assign_base_bbc01<
    __Cr_function_703b7<*mut vector_set_i32, *const __policy_storage>,
    __Cr___optional_move_base_function_fn_0_d61fb,
>;

pub type __Cr___optional_copy_assign_base_function_fn_0_16899 = __Cr___optional_copy_assign_base_bbc01<
    __Cr_function_703b7<*mut vector_string, *const __policy_storage>,
    __Cr___optional_move_base_function_fn_0_05980,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_copy_assign_base_function_fn_0_14fa7 = __Cr___optional_copy_assign_base_bbc01<
    __Cr_function_703b7<*mut vector_vector_Value, *const __policy_storage>,
    __Cr___optional_move_base_function_fn_0_05c26,
>;

pub type __Cr___optional_copy_assign_base_function_fn_0_73c8a = __Cr___optional_copy_assign_base_bbc01<
    __Cr_function_703b7<*mut vector_vector_i32, *const __policy_storage>,
    __Cr___optional_move_base_function_fn_0_041b3,
>;

pub type __Cr___optional_copy_assign_base_function_fn_0_c8f16 = __Cr___optional_copy_assign_base_bbc01<
    __Cr_function_703b7<*mut vector_vector_u8, *const __policy_storage>,
    __Cr___optional_move_base_function_fn_0_59743,
>;

pub type __Cr___optional_copy_assign_base_function_fn_0_7faa4 = __Cr___optional_copy_assign_base_bbc01<
    __Cr_function_703b7<*mut vector_vector_u16, *const __policy_storage>,
    __Cr___optional_move_base_function_fn_0_5708a,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_copy_assign_base_function_fn_0_91c0d = __Cr___optional_copy_assign_base_bbc01<
    __Cr_function_703b7<*mut vector_vector_DriverActionSpec, *const __policy_storage>,
    __Cr___optional_move_base_function_fn_0_61f0d,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_copy_assign_base_function_fn_0_dc125 = __Cr___optional_copy_assign_base_bbc01<
    __Cr_function_703b7<*mut vector_vector_EdgeSpec, *const __policy_storage>,
    __Cr___optional_move_base_function_fn_0_4254d,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_copy_assign_base_function_fn_0_aeb3a = __Cr___optional_copy_assign_base_bbc01<
    __Cr_function_703b7<*mut vector_vector_SourceModuleSpec, *const __policy_storage>,
    __Cr___optional_move_base_function_fn_0_8f57a,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_copy_assign_base_function_fn_0_9535a = __Cr___optional_copy_assign_base_bbc01<
    __Cr_function_703b7<*mut vector_vector_StmtSpec, *const __policy_storage>,
    __Cr___optional_move_base_function_fn_0_daac4,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_copy_assign_base_function_fn_0_aa552 = __Cr___optional_copy_assign_base_bbc01<
    __Cr_function_703b7<*mut vector_vector_FuzzBinopOp, *const __policy_storage>,
    __Cr___optional_move_base_function_fn_0_c7c1e,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_copy_assign_base_function_fn_0_3f3b3 = __Cr___optional_copy_assign_base_bbc01<
    __Cr_function_703b7<*mut vector_vector_FieldType, *const __policy_storage>,
    __Cr___optional_move_base_function_fn_0_3b50f,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_copy_assign_base_function_fn_0_91ed4 = __Cr___optional_copy_assign_base_bbc01<
    __Cr_function_703b7<*mut vector_vector_Module, *const __policy_storage>,
    __Cr___optional_move_base_function_fn_0_5dff5,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_copy_assign_base_function_fn_0_8c910 = __Cr___optional_copy_assign_base_bbc01<
    __Cr_function_703b7<*mut vector_vector_RecursionGroup, *const __policy_storage>,
    __Cr___optional_move_base_function_fn_0_02ecb,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_copy_assign_base_function_fn_0_15918 = __Cr___optional_copy_assign_base_bbc01<
    __Cr_function_703b7<*mut vector_vector_SubType, *const __policy_storage>,
    __Cr___optional_move_base_function_fn_0_af260,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_copy_assign_base_function_fn_0_434d5 = __Cr___optional_copy_assign_base_bbc01<
    __Cr_function_703b7<*mut vector_vector_ValType, *const __policy_storage>,
    __Cr___optional_move_base_function_fn_0_5ce75,
>;

#[cfg(feature = "torque_base")]
pub type __Cr___optional_copy_assign_base_function_fn_0_414b2 = __Cr___optional_copy_assign_base_bbc01<
    __Cr_function_703b7<*mut LocationReference, *const __policy_storage>,
    __Cr___optional_move_base_function_fn_0_70ab8,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_copy_assign_base_function_fn_0_ea88f = __Cr___optional_copy_assign_base_bbc01<
    __Cr_function_703b7<*const __policy_storage, *mut Node>,
    __Cr___optional_move_base_function_fn_0_8ffec,
>;

impl<T: Copy>
    __Cr___optional_copy_assign_base_bbc01<
        __Cr_list_f801f<T, allocator<T>>,
        __Cr___optional_move_base_b371d<
            __Cr_list_f801f<T, allocator<T>>,
            __Cr___optional_destruct_base_85709<__Cr_list_f801f<T, allocator<T>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_T_610bf(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_list_f801f<T, allocator<T>>,
    ) {
        __Cr___optional_move_base_b371d::<
            __Cr_list_f801f<T, allocator<T>>,
            __Cr___optional_destruct_base_85709<__Cr_list_f801f<T, allocator<T>>>,
        >::__Cr_ctor_in_place_t_T_9f505(
            this as *mut __Cr___optional_move_base_b371d<
                __Cr_list_f801f<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_list_f801f<T, allocator<T>>>,
            >,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_4e9cf(this: *mut Self) {
        __Cr___optional_move_base_b371d::<
            __Cr_list_f801f<T, allocator<T>>,
            __Cr___optional_destruct_base_85709<__Cr_list_f801f<T, allocator<T>>>,
        >::__Cr_dtor_d34e7(
            this as *mut __Cr___optional_move_base_b371d<
                __Cr_list_f801f<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_list_f801f<T, allocator<T>>>,
            >,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_T_0bfc7(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_list_f801f<T, allocator<T>>,
    ) where
        __allocation_guard<allocator<__list_node<T>>, __list_node<T>>: rt::Destroy,
    {
        __Cr___optional_move_base_b371d::<
            __Cr_list_f801f<T, allocator<T>>,
            __Cr___optional_destruct_base_85709<__Cr_list_f801f<T, allocator<T>>>,
        >::__Cr_ctor_in_place_t_T_94a6d(
            this as *mut __Cr___optional_move_base_b371d<
                __Cr_list_f801f<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_list_f801f<T, allocator<T>>>,
            >,
            p1,
            p2,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_T_0881f(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_list_f801f<T, allocator<T>>,
    ) where
        __allocation_guard<allocator<__list_node<T>>, __list_node<T>>: rt::Destroy,
    {
        __Cr___optional_move_base_b371d::<
            __Cr_list_f801f<T, allocator<T>>,
            __Cr___optional_destruct_base_85709<__Cr_list_f801f<T, allocator<T>>>,
        >::__Cr_ctor_in_place_t_T_ba207(
            this as *mut __Cr___optional_move_base_b371d<
                __Cr_list_f801f<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_list_f801f<T, allocator<T>>>,
            >,
            p1,
            p2,
        );
    }
}

pub type __optional_copy_assign_base_pair_i32_i32_0 =
    __Cr___optional_copy_assign_base_bbc01<pair<i32, i32>, __optional_move_base_pair_i32_i32_1>;

impl<_Tp: Copy>
    __Cr___optional_copy_assign_base_bbc01<
        _Tp,
        __Cr___optional_move_base_2a4f5<_Tp, __Cr___optional_copy_base_def05<_Tp>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_7bceb(p1: in_place_t, p2: _Tp) -> Self {
        Self { base: __Cr___optional_move_base_2a4f5::<_Tp, __Cr___optional_copy_base_def05<_Tp>>::__Cr_new_in_place_t_T_f76c5(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_175a9(p1: in_place_t, p2: *mut _Tp) -> Self {
        Self { base: __Cr___optional_move_base_2a4f5::<_Tp, __Cr___optional_copy_base_def05<_Tp>>::__Cr_new_in_place_t_T_6025b(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_new_3a539() -> Self {
        Self {
            base: __Cr___optional_move_base_2a4f5::<_Tp, __Cr___optional_copy_base_def05<_Tp>>::__Cr_new_8fe6b(),
            _of: std::marker::PhantomData,
        }
    }
}

pub type __optional_copy_assign_base_pair_u32_u32_0 =
    __Cr___optional_copy_assign_base_bbc01<pair<u32, u32>, __optional_move_base_pair_u32_u32_1>;

pub type __optional_copy_assign_base_pair_usize_usize_0 =
    __Cr___optional_copy_assign_base_bbc01<pair<usize, usize>, __optional_move_base_pair_usize_usize_1>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_f120 =
    __Cr___optional_copy_assign_base_bbc01<pair<MaybeObjectHandle, MaybeObjectHandle>, __optional_move_base_4196>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_6a71 = __Cr___optional_copy_assign_base_bbc01<
    pair<ThreadIsolation_JitPageReference, ThreadIsolation_JitPageReference>,
    __optional_move_base_f124,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_pair_ContextRef_usize_0 =
    __Cr___optional_copy_assign_base_bbc01<pair<ContextRef, usize>, __optional_move_base_pair_ContextRef_usize_1>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_pair_Node_ptr_u32_0 =
    __Cr___optional_copy_assign_base_bbc01<pair<*mut Node, u32>, __optional_move_base_pair_Node_ptr_u32_1>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_pair_Node_ptr_usize_0 =
    __Cr___optional_copy_assign_base_bbc01<pair<*mut Node, usize>, __optional_move_base_pair_Node_ptr_usize_1>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_pair_UseInterval_UseInterval_0 = __Cr___optional_copy_assign_base_bbc01<
    pair<UseInterval, UseInterval>,
    __optional_move_base_pair_UseInterval_UseInterval_1,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_pair_ModuleTypeIndex_u32_0 =
    __Cr___optional_copy_assign_base_bbc01<pair<ModuleTypeIndex, u32>, __optional_move_base_pair_ModuleTypeIndex_u32_1>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_shared_ptr_WasmWrapperHandle_0 = __Cr___optional_copy_assign_base_bbc01<
    shared_ptr<WasmWrapperHandle, *mut WasmWrapperHandle>,
    __optional_move_base_shared_ptr_WasmWrapperHandle_0,
>;

impl rt::Destroy for __Cr___optional_copy_assign_base_bbc01<string, __optional_move_base_string_0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___optional_copy_assign_base_bbc01<string, __optional_move_base_string_0>) {
        __Cr___optional_copy_assign_base_bbc01::<string, __optional_move_base_string_0>::__Cr_dtor_aaccb(this)
    }
}

impl __Cr___optional_copy_assign_base_bbc01<string, __optional_move_base_string_0> {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_string_ref_5a4e3(this: *mut Self, p1: in_place_t, p2: *const string) {
        __optional_move_base_string_0::__Cr_ctor_in_place_t_string_ref_09eef(
            this as *mut __optional_move_base_string_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn ctor_in_place_t_i8_array_ref<const N: usize>(this: *mut Self, p1: in_place_t, p2: *const [i8; N]) {
        __optional_move_base_string_0::ctor_in_place_t_i8_array_ref::<N>(
            this as *mut __optional_move_base_string_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_string_ref_11960(this: *mut Self, p1: in_place_t, p2: *mut string) {
        __optional_move_base_string_0::__Cr_ctor_in_place_t_string_ref_1ccd2(
            this as *mut __optional_move_base_string_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_aaccb(this: *mut Self) {
        __optional_move_base_string_0::__Cr_dtor_71574(this as *mut __optional_move_base_string_0);
    }
}

pub type __optional_copy_assign_base_tuple_bool_0 =
    __Cr___optional_copy_assign_base_bbc01<__Cr_tuple_39ed7<bool>, __optional_move_base_tuple_bool_1>;

pub type __optional_copy_assign_base_tuple_i8_0 =
    __Cr___optional_copy_assign_base_bbc01<__Cr_tuple_39ed7<i8>, __optional_move_base_tuple_i8_1>;

pub type __optional_copy_assign_base_tuple_f64_0 =
    __Cr___optional_copy_assign_base_bbc01<__Cr_tuple_39ed7<f64>, __optional_move_base_tuple_f64_1>;

#[cfg(feature = "unittests")]
pub type __optional_copy_assign_base_tuple_CopyableAny_CopyableAny_0 = __Cr___optional_copy_assign_base_bbc01<
    __Cr_tuple_273e7<CopyableAny, CopyableAny, __tuple_impl_d752>,
    __optional_move_base_tuple_CopyableAny_CopyableAny_0,
>;

#[cfg(feature = "unittests")]
pub type __optional_copy_assign_base_tuple_CopyableAny_0 =
    __Cr___optional_copy_assign_base_bbc01<__Cr_tuple_39ed7<CopyableAny>, __optional_move_base_tuple_CopyableAny_0>;

pub type __optional_copy_assign_base_tuple_ElementOfImplCorpusType_0 = __Cr___optional_copy_assign_base_bbc01<
    __Cr_tuple_39ed7<usize>,
    __optional_move_base_tuple_ElementOfImplCorpusType_1,
>;

pub type __optional_copy_assign_base_tuple_i32_0 =
    __Cr___optional_copy_assign_base_bbc01<__Cr_tuple_39ed7<i32>, __optional_move_base_tuple_i32_1>;

#[cfg(feature = "unittests")]
pub type __optional_copy_assign_base_tuple_list_CopyableAny_0 = __Cr___optional_copy_assign_base_bbc01<
    __Cr_tuple_39ed7<list_CopyableAny>,
    __optional_move_base_tuple_list_CopyableAny_0,
>;

impl<T: Copy>
    __Cr___optional_copy_assign_base_bbc01<
        __Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>,
        __Cr___optional_move_base_b371d<
            __Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>,
            __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_T_7269b(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>,
    ) {
        __Cr___optional_move_base_b371d::<
            __Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>,
            __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>>,
        >::__Cr_ctor_in_place_t_T_ce4d5(
            this as *mut __Cr___optional_move_base_b371d<
                __Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>,
                __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>>,
            >,
            p1,
            p2,
        );
    }
}

#[cfg(feature = "unittests")]
pub type __optional_copy_assign_base_7178 =
    __Cr___optional_copy_assign_base_bbc01<__Cr_tuple_39ed7<list_tuple_string_CopyableAny>, __optional_move_base_6d39>;

#[cfg(feature = "unittests")]
pub type __optional_copy_assign_base_7f57 =
    __Cr___optional_copy_assign_base_bbc01<__Cr_tuple_39ed7<list_c801>, __optional_move_base_6426>;

#[cfg(feature = "unittests")]
pub type __optional_copy_assign_base_5281 =
    __Cr___optional_copy_assign_base_bbc01<__Cr_tuple_39ed7<list_24c3>, __optional_move_base_dc08>;

pub type __optional_copy_assign_base_tuple_string_0 =
    __Cr___optional_copy_assign_base_bbc01<__Cr_tuple_39ed7<string>, __optional_move_base_tuple_string_0>;

#[cfg(feature = "unittests")]
pub type __optional_copy_assign_base_tuple_tuple_CopyableAny_0 = __Cr___optional_copy_assign_base_bbc01<
    __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
    __optional_move_base_tuple_tuple_CopyableAny_0,
>;

pub type __optional_copy_assign_base_4370 =
    __Cr___optional_copy_assign_base_bbc01<__Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>, __optional_move_base_4878>;

#[cfg(feature = "unittests")]
pub type __optional_copy_assign_base_f0f6 =
    __Cr___optional_copy_assign_base_bbc01<__Cr_tuple_39ed7<tuple_fff1>, __optional_move_base_1f8a>;

#[cfg(feature = "unittests")]
pub type __optional_copy_assign_base_f7a1 =
    __Cr___optional_copy_assign_base_bbc01<__Cr_tuple_39ed7<tuple_f893>, __optional_move_base_d340>;

#[cfg(feature = "unittests")]
pub type __optional_copy_assign_base_1053 = __Cr___optional_copy_assign_base_bbc01<
    __Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>,
    __optional_move_base_8890,
>;

#[cfg(feature = "unittests")]
pub type __optional_copy_assign_base_52e4 =
    __Cr___optional_copy_assign_base_bbc01<__Cr_tuple_39ed7<variant_09ab>, __optional_move_base_b92c>;

#[cfg(feature = "unittests")]
pub type __optional_copy_assign_base_tuple_variant_Flag_Flag_0 = __Cr___optional_copy_assign_base_bbc01<
    __Cr_tuple_39ed7<variant_ExitCodeT_SignalT>,
    __optional_move_base_tuple_variant_Flag_Flag_1,
>;

#[cfg(feature = "unittests")]
pub type __optional_copy_assign_base_3fdf = __Cr___optional_copy_assign_base_bbc01<
    __Cr_tuple_273e7<u8, ElementOfImplCorpusType, __tuple_impl_2842>,
    __optional_move_base_a7a2,
>;

pub type __optional_copy_assign_base_tuple_u32_0 =
    __Cr___optional_copy_assign_base_bbc01<__Cr_tuple_39ed7<u32>, __optional_move_base_tuple_u32_1>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_tuple_V_Map_0 =
    __Cr___optional_copy_assign_base_bbc01<__Cr_tuple_39ed7<V<Map>>, __optional_move_base_tuple_V_Map_1>;

impl<T: Copy>
    __Cr___optional_copy_assign_base_bbc01<
        __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
        __Cr___optional_move_base_b371d<
            __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
            __Cr___optional_destruct_base_85709<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_cbf45(
        p1: in_place_t,
        p2: *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
    ) -> Self {
        Self {
            base: __Cr___optional_move_base_b371d::<
                __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
                __Cr___optional_destruct_base_85709<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            >::__Cr_new_in_place_t_T_afdb5(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy>
    __Cr___optional_copy_assign_base_bbc01<
        __Cr_vector_a38e9<T, allocator<T>>,
        __Cr___optional_move_base_b371d<
            __Cr_vector_a38e9<T, allocator<T>>,
            __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn __Cr_dtor_82285(this: *mut Self) {
        __Cr___optional_move_base_b371d::<
            __Cr_vector_a38e9<T, allocator<T>>,
            __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
        >::__Cr_dtor_408bd(
            this as *mut __Cr___optional_move_base_b371d<
                __Cr_vector_a38e9<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
            >,
        );
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_ad475(p1: in_place_t, p2: *mut __Cr_vector_a38e9<T, allocator<T>>) -> Self {
        Self {
            base: __Cr___optional_move_base_b371d::<
                __Cr_vector_a38e9<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
            >::__Cr_new_in_place_t_T_26d51(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_d7c8d(this: *mut Self) {
        __Cr___optional_move_base_b371d::<
            __Cr_vector_a38e9<T, allocator<T>>,
            __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
        >::__Cr_dtor_24cf9(
            this as *mut __Cr___optional_move_base_b371d<
                __Cr_vector_a38e9<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
            >,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_T_16fb1(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_vector_a38e9<T, allocator<T>>,
    ) where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        __Cr___optional_move_base_b371d::<
            __Cr_vector_a38e9<T, allocator<T>>,
            __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
        >::__Cr_ctor_in_place_t_T_df4d7(
            this as *mut __Cr___optional_move_base_b371d<
                __Cr_vector_a38e9<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
            >,
            p1,
            p2,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_T_4a7ad(
        this: *mut Self,
        p1: in_place_t,
        p2: *const __Cr_vector_a38e9<T, allocator<T>>,
    ) where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        __Cr___optional_move_base_b371d::<
            __Cr_vector_a38e9<T, allocator<T>>,
            __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
        >::__Cr_ctor_in_place_t_T_071c1(
            this as *mut __Cr___optional_move_base_b371d<
                __Cr_vector_a38e9<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
            >,
            p1,
            p2,
        );
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __Cr_ctor_T_1f39d(this: *mut Self, p1: *mut Self) {
        __Cr___optional_move_base_b371d::<
            __Cr_vector_a38e9<T, allocator<T>>,
            __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
        >::__Cr_ctor_T_f8e33(
            this as *mut __Cr___optional_move_base_b371d<
                __Cr_vector_a38e9<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
            >,
            p1 as *mut __Cr___optional_move_base_b371d<
                __Cr_vector_a38e9<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
            >,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_bb38d(this: *mut Self, p1: *mut Self) {
        __Cr___optional_move_base_b371d::<
            __Cr_vector_a38e9<T, allocator<T>>,
            __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
        >::__Cr_ctor_T_77663(
            this as *mut __Cr___optional_move_base_b371d<
                __Cr_vector_a38e9<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
            >,
            p1 as *mut __Cr___optional_move_base_b371d<
                __Cr_vector_a38e9<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
            >,
        );
    }
}

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_weak_ptr_NativeModule_0 =
    __Cr___optional_copy_assign_base_bbc01<weak_ptr<NativeModule>, __optional_move_base_weak_ptr_NativeModule_0>;

pub type __optional_copy_assign_base_MutexGuard_0 =
    __Cr___optional_copy_assign_base_bbc01<LockGuard<Mutex>, __optional_move_base_MutexGuard_0>;

pub type __optional_copy_assign_base_RecursiveMutexGuard_0 =
    __Cr___optional_copy_assign_base_bbc01<LockGuard<RecursiveMutex>, __optional_move_base_RecursiveMutexGuard_0>;

#[cfg(feature = "shell")]
pub type __optional_copy_assign_base_UniqueArray_i8_0 =
    __Cr___optional_copy_assign_base_bbc01<UniqueArray<i8, *mut i8>, __optional_move_base_UniqueArray_i8_0>;

#[cfg(feature = "unittests")]
pub type __optional_copy_assign_base_Ptr_0 =
    __Cr___optional_copy_assign_base_bbc01<CppGCManaged_Ptr<NativeModule>, __optional_move_base_Ptr_0>;

impl<_Tp: Copy>
    __Cr___optional_copy_assign_base_bbc01<
        _Tp,
        __Cr___optional_move_base_b371d<_Tp, __Cr___optional_destruct_base_85709<_Tp>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_dtor_04c39(this: *mut Self) {
        __Cr___optional_move_base_b371d::<_Tp, __Cr___optional_destruct_base_85709<_Tp>>::__Cr_dtor_6ffdf(
            this as *mut __Cr___optional_move_base_b371d<_Tp, __Cr___optional_destruct_base_85709<_Tp>>,
        );
    }

    #[inline]
    pub unsafe fn __Cr_new_2142f() -> Self {
        Self {
            base: __Cr___optional_move_base_b371d::<_Tp, __Cr___optional_destruct_base_85709<_Tp>>::__Cr_new_c12d1(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __Cr___optional_move_base_b371d::<_Tp, __Cr___optional_destruct_base_85709<_Tp>>::ctor(
            this as *mut __Cr___optional_move_base_b371d<_Tp, __Cr___optional_destruct_base_85709<_Tp>>,
        );
    }
}

#[cfg(feature = "testing")]
pub type __optional_copy_assign_base_DirectHandleVector_JSFunction_0 = __Cr___optional_copy_assign_base_bbc01<
    DirectHandleVector<JSFunction>,
    __optional_move_base_DirectHandleVector_JSFunction_0,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_FastJsonStringifier_u16_0 =
    __Cr___optional_copy_assign_base_bbc01<FastJsonStringifier<u16>, __optional_move_base_FastJsonStringifier_u16_0>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_WriteBarrierPromise_0 = __Cr___optional_copy_assign_base_bbc01<
    InstructionStream_WriteBarrierPromise,
    __Cr___optional_move_base_2a4f5<InstructionStream_WriteBarrierPromise, __optional_copy_base_WriteBarrierPromise_0>,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_copy_assign_base_BlockState_0_b2556 =
    __Cr___optional_copy_assign_base_bbc01<ParserBase_BlockState<Parser>, __Cr___optional_move_base_BlockState_0_832b5>;

#[cfg(feature = "v8")]
impl<T: Copy>
    __Cr___optional_copy_assign_base_bbc01<
        ParserBase_BlockState<T>,
        __Cr___optional_move_base_b371d<
            ParserBase_BlockState<T>,
            __Cr___optional_destruct_base_85709<ParserBase_BlockState<T>>,
        >,
    >
{
    #[inline]
    pub unsafe fn __Cr_dtor_b8339(this: *mut Self) {
        __Cr___optional_move_base_b371d::<
            ParserBase_BlockState<T>,
            __Cr___optional_destruct_base_85709<ParserBase_BlockState<T>>,
        >::__Cr_dtor_e4ebb(
            this as *mut __Cr___optional_move_base_b371d<
                ParserBase_BlockState<T>,
                __Cr___optional_destruct_base_85709<ParserBase_BlockState<T>>,
            >,
        );
    }
}

#[cfg(feature = "v8")]
pub type __Cr___optional_copy_assign_base_BlockState_0_3c4f7 = __Cr___optional_copy_assign_base_bbc01<
    ParserBase_BlockState<PreParser>,
    __Cr___optional_move_base_BlockState_0_ab803,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_VMState_1_0 =
    __Cr___optional_copy_assign_base_bbc01<VMState<1>, __optional_move_base_VMState_1_0>;

#[cfg(feature = "v8")]
impl<const N: u16>
    __Cr___optional_copy_assign_base_bbc01<
        VMState<N>,
        __Cr___optional_move_base_b371d<VMState<N>, __Cr___optional_destruct_base_85709<VMState<N>>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_dtor_7b3b3(this: *mut Self) {
        __Cr___optional_move_base_b371d::<VMState<N>, __Cr___optional_destruct_base_85709<VMState<N>>>::__Cr_dtor_3cfd9(
            this as *mut __Cr___optional_move_base_b371d<VMState<N>, __Cr___optional_destruct_base_85709<VMState<N>>>,
        );
    }
}

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_VMState_9_0 =
    __Cr___optional_copy_assign_base_bbc01<VMState<9>, __optional_move_base_VMState_9_0>;

#[cfg(feature = "v8")]
impl __Cr___optional_copy_assign_base_bbc01<Zone, __optional_move_base_Zone_0> {
    #[inline]
    pub unsafe fn ctor_in_place_t_AccountingAllocator_ptr_ref_i8_array<const N: usize>(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut AccountingAllocator,
        p3: *const [i8; N],
    ) {
        __optional_move_base_Zone_0::ctor_in_place_t_AccountingAllocator_ptr_ref_i8_array::<N>(
            this as *mut __optional_move_base_Zone_0,
            p1,
            p2,
            p3,
        );
    }
}

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_ZoneList_bool_0 =
    __Cr___optional_copy_assign_base_bbc01<ZoneList<bool>, __optional_move_base_ZoneList_bool_0>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_ZoneList_Vector_u8_0 =
    __Cr___optional_copy_assign_base_bbc01<ZoneList<base_Vector_02473<u8>>, __optional_move_base_ZoneList_Vector_u8_0>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_ZoneList_Vector_u16_0 = __Cr___optional_copy_assign_base_bbc01<
    ZoneList<base_Vector_02473<u16>>,
    __optional_move_base_ZoneList_Vector_u16_0,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_ZoneMap_i32_i32_0 =
    __Cr___optional_copy_assign_base_bbc01<internal_ZoneMap_10317<i32, i32>, __optional_move_base_ZoneMap_i32_i32_0>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_b780 =
    __Cr___optional_copy_assign_base_bbc01<ZoneVector<pair_Variable_OpIndex>, __optional_move_base_4c2e>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_ZoneVector_u8_0 =
    __Cr___optional_copy_assign_base_bbc01<ZoneVector<u8>, __optional_move_base_ZoneVector_u8_0>;

#[cfg(feature = "unittests")]
pub type __optional_copy_assign_base_ZoneVector_CopyAssignable_0 = __Cr___optional_copy_assign_base_bbc01<
    ZoneVector<CopyAssignable>,
    __optional_move_base_ZoneVector_CopyAssignable_0,
>;

#[cfg(feature = "unittests")]
pub type __optional_copy_assign_base_ZoneVector_MoveAssignable_0 = __Cr___optional_copy_assign_base_bbc01<
    ZoneVector<MoveAssignable>,
    __optional_move_base_ZoneVector_MoveAssignable_0,
>;

#[cfg(feature = "unittests")]
pub type __optional_copy_assign_base_ZoneVector_NotAssignable_0 =
    __Cr___optional_copy_assign_base_bbc01<ZoneVector<NotAssignable>, __optional_move_base_ZoneVector_NotAssignable_0>;

#[cfg(feature = "unittests")]
pub type __optional_copy_assign_base_ZoneVector_Trivial_0 =
    __Cr___optional_copy_assign_base_bbc01<ZoneVector<Trivial>, __optional_move_base_ZoneVector_Trivial_0>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_ZoneVector_ZoneVector_bool_0 = __Cr___optional_copy_assign_base_bbc01<
    ZoneVector<ZoneVector<bool>>,
    __optional_move_base_ZoneVector_ZoneVector_bool_0,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_0902 =
    __Cr___optional_copy_assign_base_bbc01<CatchScopeImpl<Assembler_ee4f>, __optional_move_base_6cae>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_8362 =
    __Cr___optional_copy_assign_base_bbc01<CatchScopeImpl<Assembler_GraphVisitor_18f2>, __optional_move_base_aeba>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_fb7c =
    __Cr___optional_copy_assign_base_bbc01<CatchScopeImpl<Assembler_GraphVisitor_a18e>, __optional_move_base_9bb3>;

#[cfg(feature = "unittests")]
pub type __optional_copy_assign_base_c209 =
    __Cr___optional_copy_assign_base_bbc01<CatchScopeImpl<Assembler_GraphVisitor_edd0>, __optional_move_base_ef49>;

#[cfg(feature = "unittests")]
pub type __optional_copy_assign_base_1bfb =
    __Cr___optional_copy_assign_base_bbc01<CatchScopeImpl<Assembler_GraphVisitor_d67f>, __optional_move_base_9708>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_673a =
    __Cr___optional_copy_assign_base_bbc01<CatchScopeImpl<Assembler_GraphVisitor_81c9>, __optional_move_base_d24b>;

#[cfg(feature = "unittests")]
pub type __optional_copy_assign_base_23bd =
    __Cr___optional_copy_assign_base_bbc01<CatchScopeImpl<Assembler_GraphVisitor_1320>, __optional_move_base_ce21>;

#[cfg(feature = "unittests")]
pub type __optional_copy_assign_base_04ad =
    __Cr___optional_copy_assign_base_bbc01<CatchScopeImpl<Assembler_GraphVisitor_7f3a>, __optional_move_base_5184>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_7d9c =
    __Cr___optional_copy_assign_base_bbc01<CatchScopeImpl<Assembler_GraphVisitor_83cf>, __optional_move_base_029f>;

#[cfg(feature = "unittests")]
pub type __optional_copy_assign_base_920b =
    __Cr___optional_copy_assign_base_bbc01<CatchScopeImpl<Assembler_GraphVisitor_f472>, __optional_move_base_d134>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_d2be =
    __Cr___optional_copy_assign_base_bbc01<CatchScopeImpl<Assembler_GraphVisitor_0103>, __optional_move_base_14d8>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_9f22 =
    __Cr___optional_copy_assign_base_bbc01<CatchScopeImpl<Assembler_GraphVisitor_ba3d>, __optional_move_base_5175>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_7bdd =
    __Cr___optional_copy_assign_base_bbc01<CatchScopeImpl<Assembler_GraphVisitor_23d7>, __optional_move_base_8d79>;

#[cfg(feature = "unittests")]
pub type __optional_copy_assign_base_1a6c =
    __Cr___optional_copy_assign_base_bbc01<CatchScopeImpl<Assembler_GraphVisitor_accf>, __optional_move_base_d23c>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_368c =
    __Cr___optional_copy_assign_base_bbc01<CatchScopeImpl<Assembler_GraphVisitor_e513>, __optional_move_base_ac87>;

#[cfg(feature = "unittests")]
pub type __optional_copy_assign_base_243e =
    __Cr___optional_copy_assign_base_bbc01<CatchScopeImpl<Assembler_GraphVisitor_fe30>, __optional_move_base_ed0a>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_3f60 =
    __Cr___optional_copy_assign_base_bbc01<CatchScopeImpl<Assembler_GraphVisitor_8128>, __optional_move_base_149f>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_ee70 =
    __Cr___optional_copy_assign_base_bbc01<CatchScopeImpl<Assembler_GraphVisitor_9720>, __optional_move_base_3427>;

#[cfg(feature = "unittests")]
pub type __optional_copy_assign_base_c2d9 = __Cr___optional_copy_assign_base_bbc01<
    CatchScopeImpl<Assembler_GraphVisitor_LoopPeelingReducer>,
    __optional_move_base_450b,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_da4a =
    __Cr___optional_copy_assign_base_bbc01<CatchScopeImpl<Assembler_GraphVisitor_0a00>, __optional_move_base_cfdb>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_c9cd =
    __Cr___optional_copy_assign_base_bbc01<CatchScopeImpl<Assembler_GraphVisitor_5b86>, __optional_move_base_22f9>;

#[cfg(feature = "unittests")]
pub type __optional_copy_assign_base_5474 =
    __Cr___optional_copy_assign_base_bbc01<CatchScopeImpl<Assembler_GraphVisitor_04bb>, __optional_move_base_a36b>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_f2e3 =
    __Cr___optional_copy_assign_base_bbc01<CatchScopeImpl<Assembler_GraphVisitor_9ab6>, __optional_move_base_97a3>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_ff29 =
    __Cr___optional_copy_assign_base_bbc01<CatchScopeImpl<Assembler_GraphVisitor_1865>, __optional_move_base_a5e4>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_3c78 =
    __Cr___optional_copy_assign_base_bbc01<CatchScopeImpl<Assembler_GraphVisitor_7bc5>, __optional_move_base_f210>;

#[cfg(feature = "unittests")]
pub type __optional_copy_assign_base_1cc7 =
    __Cr___optional_copy_assign_base_bbc01<CatchScopeImpl<Assembler_GraphVisitor_01e4>, __optional_move_base_033c>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_fd6b =
    __Cr___optional_copy_assign_base_bbc01<CatchScopeImpl<Assembler_GraphVisitor_46d9>, __optional_move_base_f744>;

#[cfg(feature = "unittests")]
pub type __optional_copy_assign_base_dd19 =
    __Cr___optional_copy_assign_base_bbc01<CatchScopeImpl<Assembler_GraphVisitor_4f84>, __optional_move_base_e83e>;

#[cfg(feature = "unittests")]
pub type __optional_copy_assign_base_f6b0 =
    __Cr___optional_copy_assign_base_bbc01<CatchScopeImpl<Assembler_GraphVisitor_79d5>, __optional_move_base_47c2>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_f4d9 =
    __Cr___optional_copy_assign_base_bbc01<CatchScopeImpl<Assembler_GraphVisitor_c1bf>, __optional_move_base_4e1f>;

#[cfg(feature = "unittests")]
pub type __optional_copy_assign_base_a816 =
    __Cr___optional_copy_assign_base_bbc01<CatchScopeImpl<Assembler_GraphVisitor_f4d1>, __optional_move_base_05eb>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_5d77 =
    __Cr___optional_copy_assign_base_bbc01<CatchScopeImpl<Assembler_GraphVisitor_242c>, __optional_move_base_5fd5>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_7650 =
    __Cr___optional_copy_assign_base_bbc01<CatchScopeImpl<Assembler_GraphVisitor_a13d>, __optional_move_base_ae27>;

#[cfg(feature = "unittests")]
pub type __optional_copy_assign_base_acca =
    __Cr___optional_copy_assign_base_bbc01<CatchScopeImpl<Assembler_GraphVisitor_d259>, __optional_move_base_4ef6>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_829c =
    __Cr___optional_copy_assign_base_bbc01<CatchScopeImpl<Assembler_GraphVisitor_c47c>, __optional_move_base_651b>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_7f76 =
    __Cr___optional_copy_assign_base_bbc01<CatchScopeImpl<Assembler_GraphVisitor_bef9>, __optional_move_base_1201>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_18b4 = __Cr___optional_copy_assign_base_bbc01<
    CatchScopeImpl<Assembler_GraphVisitor_WasmRevecReducer>,
    __optional_move_base_4a47,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_3f5a = __Cr___optional_copy_assign_base_bbc01<
    CatchScopeImpl<Assembler_GraphVisitor_WasmShuffleReducer>,
    __optional_move_base_1efc,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_6700 =
    __Cr___optional_copy_assign_base_bbc01<CatchScopeImpl<Assembler_GraphVisitor>, __optional_move_base_e5b8>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_31e3 = __Cr___optional_copy_assign_base_bbc01<
    CatchScopeImpl<Assembler_ReschedulingReducer_GraphVisitor>,
    __optional_move_base_f360,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_c3c9 =
    __Cr___optional_copy_assign_base_bbc01<CatchScopeImpl<Assembler_9a5c>, __optional_move_base_d46b>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_FixedOpIndexSidetable_Liveness_0 = __Cr___optional_copy_assign_base_bbc01<
    FixedOpIndexSidetable<u8>,
    __optional_move_base_FixedOpIndexSidetable_Liveness_0,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_8b5d =
    __Cr___optional_copy_assign_base_bbc01<IgnoreListCursor<tuple_ValueNode_ptr_i32>, __optional_move_base_3118>;

#[cfg(feature = "v8")]
pub type __Cr___optional_copy_assign_base_PendingSplice_0_5b3ef = __Cr___optional_copy_assign_base_bbc01<
    MaglevReducer_PendingSplice<MaglevGraphBuilder>,
    __Cr___optional_move_base_PendingSplice_0_670c9,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_copy_assign_base_PendingSplice_0_8ac0b = __Cr___optional_copy_assign_base_bbc01<
    MaglevReducer_PendingSplice<MaglevGraphOptimizer>,
    __Cr___optional_move_base_PendingSplice_0_1318e,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_copy_assign_base_PendingSplice_0_4f98e = __Cr___optional_copy_assign_base_bbc01<
    MaglevReducer_PendingSplice<MaglevPhiRepresentationSelector>,
    __Cr___optional_move_base_PendingSplice_0_12106,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_copy_assign_base_PendingSplice_0_fe723 = __Cr___optional_copy_assign_base_bbc01<
    MaglevReducer_PendingSplice<MaglevRangeVerificationProcessor>,
    __Cr___optional_move_base_PendingSplice_0_8c5ac,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_copy_assign_base_PendingSplice_0_5f72a = __Cr___optional_copy_assign_base_bbc01<
    MaglevReducer_PendingSplice<RecomputeKnownNodeAspectsProcessor>,
    __Cr___optional_move_base_PendingSplice_0_a443e,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_copy_assign_base_PendingSplice_0_e5500 = __Cr___optional_copy_assign_base_bbc01<
    MaglevReducer_PendingSplice<TruncationProcessor>,
    __Cr___optional_move_base_PendingSplice_0_1a150,
>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_daab =
    __Cr___optional_copy_assign_base_bbc01<MapInference<MaglevGraphBuilder>, __optional_move_base_8d6d>;

#[cfg(feature = "v8")]
pub type __optional_copy_assign_base_Label_0 = __Cr___optional_copy_assign_base_bbc01<
    SubgraphBase_Label<MaglevGraphBuilder_MaglevSubGraphBuilder, MaglevGraphBuilder>,
    __optional_move_base_Label_0,
>;

#[cfg(feature = "torque_base")]
pub type __optional_copy_assign_base_Binding_LocalLabel_0 =
    __Cr___optional_copy_assign_base_bbc01<Binding<LocalLabel>, __optional_move_base_Binding_LocalLabel_0>;

#[cfg(feature = "torque_base")]
pub type __optional_copy_assign_base_SpecializationKey_GenericType_0 = __Cr___optional_copy_assign_base_bbc01<
    SpecializationKey<GenericType>,
    __optional_move_base_SpecializationKey_GenericType_0,
>;

#[cfg(feature = "torque_base")]
pub type __optional_copy_assign_base_Stack_const_Type_ptr_0 = __Cr___optional_copy_assign_base_bbc01<
    Stack<*const crate::src::torque::types::Type>,
    __optional_move_base_Stack_const_Type_ptr_0,
>;

#[cfg(feature = "torque_base")]
impl<T: Copy>
    __Cr___optional_copy_assign_base_bbc01<
        Stack<T>,
        __Cr___optional_move_base_b371d<Stack<T>, __Cr___optional_destruct_base_85709<Stack<T>>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_17d47(p1: in_place_t, p2: *mut Stack<T>) -> Self {
        Self { base: __Cr___optional_move_base_b371d::<Stack<T>, __Cr___optional_destruct_base_85709<Stack<T>>>::__Cr_new_in_place_t_T_d42f9(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_b80b7(this: *mut Self) {
        __Cr___optional_move_base_b371d::<Stack<T>, __Cr___optional_destruct_base_85709<Stack<T>>>::__Cr_dtor_f9e5d(
            this as *mut __Cr___optional_move_base_b371d<Stack<T>, __Cr___optional_destruct_base_85709<Stack<T>>>,
        );
    }
}

#[cfg(feature = "torque_base")]
pub type __optional_copy_assign_base_Stack_string_0 =
    __Cr___optional_copy_assign_base_bbc01<Stack<string>, __optional_move_base_Stack_string_0>;

#[cfg(feature = "torque_base")]
pub type __optional_copy_assign_base_Stack_DefinitionLocation_0 =
    __Cr___optional_copy_assign_base_bbc01<Stack<DefinitionLocation>, __optional_move_base_Stack_DefinitionLocation_0>;

impl<_Tp: Copy>
    __Cr___optional_copy_assign_base_bbc01<
        _Tp,
        __Cr___optional_move_base_b371d<_Tp, __Cr___optional_destruct_base_48189<_Tp>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_new_496b3() -> Self {
        Self {
            base: __Cr___optional_move_base_b371d::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr_new_c79f9(),
            _of: std::marker::PhantomData,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___optional_move_assign_base_0df29<_Tp> {
    pub base: __Cr___optional_copy_assign_base_754c9<_Tp>,
}

impl<_Tp: Copy> __Cr___optional_move_assign_base_0df29<_Tp> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_c3eaf(p1: in_place_t, p2: _Tp) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<_Tp>::__Cr_new_in_place_t_T_1be15(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_7d047() -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<_Tp>::__Cr_new_fd653() }
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_T_27beb(this: *mut Self, p1: *mut Self) -> *mut Self {
        __Cr___optional_copy_assign_base_754c9::<_Tp>::__Cr_op_assign_T_890cb(
            this as *mut __Cr___optional_copy_assign_base_754c9<_Tp>,
            p1 as *mut __Cr___optional_copy_assign_base_754c9<_Tp>,
        );
        this
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __Cr___optional_copy_assign_base_754c9::<_Tp>::ctor(this as *mut __Cr___optional_copy_assign_base_754c9<_Tp>);
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_T_b2af7(this: *mut Self, p1: *const Self) -> *mut Self {
        __Cr___optional_copy_assign_base_754c9::<_Tp>::__Cr_op_assign_T_9f919(
            this as *mut __Cr___optional_copy_assign_base_754c9<_Tp>,
            p1 as *const __Cr___optional_copy_assign_base_754c9<_Tp>,
        );
        this
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_1b515(p1: in_place_t, p2: *const _Tp) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<_Tp>::__Cr_new_in_place_t_T_5a25f(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_4dce5(p1: in_place_t, p2: *mut _Tp) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<_Tp>::__Cr_new_in_place_t_T_c1c93(p1, p2) }
    }
}

impl __Cr___optional_move_assign_base_0df29<i32> {
    #[inline]
    pub unsafe fn __Cr_new_3f259() -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<i32>::__Cr_new_9e945() }
    }
}

impl __Cr___optional_move_assign_base_0df29<i8> {
    #[inline]
    pub unsafe fn __Cr_new_70c49() -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<i8>::__Cr_new_4c385() }
    }
}

impl<T: Copy> __Cr___optional_move_assign_base_0df29<*const T> {
    #[inline]
    pub unsafe fn __Cr_new_51559() -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<*const T>::__Cr_new_cfdf1() }
    }
}

impl<T: Copy> __Cr___optional_move_assign_base_0df29<*mut T> {
    #[inline]
    pub unsafe fn __Cr_new_4b297() -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<*mut T>::__Cr_new_63a0b() }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_551db<U: Copy>(p1: in_place_t, p2: *mut U) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<*mut T>::__Cr_new_in_place_t_T_fb487::<U>(p1, p2) }
    }
}

impl __Cr___optional_move_assign_base_0df29<u8> {
    #[inline]
    pub unsafe fn __Cr_new_d9403() -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<u8>::__Cr_new_6d691() }
    }
}

impl __Cr___optional_move_assign_base_0df29<usize> {
    #[inline]
    pub unsafe fn __Cr_new_c2399() -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<usize>::__Cr_new_46a33() }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_i32_ref_8398d(p1: in_place_t, p2: i32) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<usize>::__Cr_new_in_place_t_i32_ref_adf9b(p1, p2) }
    }
}

pub type __optional_move_assign_base_array_i32_4_1 = __Cr___optional_move_assign_base_0df29<__Cr_array_b7f31<i32, 4>>;

pub type __optional_move_assign_base_array_u8_16_1 = __Cr___optional_move_assign_base_0df29<__Cr_array_b7f31<u8, 16>>;

pub type __optional_move_assign_base_string_view_1 =
    __Cr___optional_move_assign_base_0df29<basic_string_view<i8, char_traits_i8>>;

impl __optional_move_assign_base_string_view_1 {
    #[inline]
    pub unsafe fn new_in_place_t_i8_array_ref<const N: usize>(p1: in_place_t, p2: *const [i8; N]) -> Self {
        Self { base: __optional_copy_assign_base_string_view_1::new_in_place_t_i8_array_ref::<N>(p1, p2) }
    }
}

#[cfg(feature = "unittests")]
pub type __optional_move_assign_base_eb21 = __Cr___optional_move_assign_base_0df29<
    __Cr_variant_38731<ElementOfImplCorpusType, i32, __union_0_0_ElementOfImplCorpusType_i32>,
>;

#[cfg(feature = "v8")]
impl __Cr___optional_move_assign_base_0df29<temporal_rs_ArithmeticOverflow> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_Value_ref_6ae07(p1: in_place_t, p2: ArithmeticOverflow_Value) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<temporal_rs_ArithmeticOverflow>::__Cr_new_in_place_t_Value_ref_eaa7b(p1, p2) }
    }
}

impl __Cr___optional_move_assign_base_0df29<u32> {
    #[inline]
    pub unsafe fn __Cr_new_ffd57() -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<u32>::__Cr_new_84547() }
    }
}

impl __Cr___optional_move_assign_base_0df29<u16> {
    #[inline]
    pub unsafe fn __Cr_new_44a65() -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<u16>::__Cr_new_bf53b() }
    }
}

pub type __optional_move_assign_base_Flags_Flag_u32_1 = __Cr___optional_move_assign_base_0df29<Flags<u32, u32>>;

pub type __optional_move_assign_base_Flags_1 = __Cr___optional_move_assign_base_0df29<Flags<i32, i32>>;

impl __Cr___optional_move_assign_base_0df29<MemoryRegion> {
    #[inline]
    pub unsafe fn ctor_in_place_t(this: *mut Self, p1: in_place_t, p2: *mut MemoryRegion) {
        __Cr___optional_copy_assign_base_754c9::<MemoryRegion>::ctor_in_place_t(
            this as *mut __Cr___optional_copy_assign_base_754c9<MemoryRegion>,
            p1,
            p2,
        );
    }
}

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_JSDispatchHandle_1 =
    __Cr___optional_move_assign_base_0df29<StrongAlias<JSDispatchHandleAliasTag, u32>>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_ResizableFlag_1 =
    __Cr___optional_move_assign_base_0df29<StrongAlias<ResizableFlagTag, bool>>;

#[cfg(feature = "v8")]
impl __Cr___optional_move_assign_base_0df29<Handle<Object>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_c19a7<T: Copy>(p1: in_place_t, p2: Handle<T>) -> Self {
        Self {
            base: __Cr___optional_copy_assign_base_754c9::<Handle<Object>>::__Cr_new_in_place_t_T_87175::<T>(p1, p2),
        }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __Cr___optional_move_assign_base_0df29<MaybeDirectHandle<T>> {
    #[inline]
    pub unsafe fn new_in_place_t_NullMaybeType_ref(p1: in_place_t, p2: NullMaybeType) -> Self {
        Self {
            base: __Cr___optional_copy_assign_base_754c9::<MaybeDirectHandle<T>>::new_in_place_t_NullMaybeType_ref(
                p1, p2,
            ),
        }
    }
}

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_AllowHandleDereference_1 =
    __Cr___optional_move_assign_base_0df29<internal_PerThreadAssertScopeEmpty_b2a27<true, 4>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_assign_base_FreelistHead_1_01426 =
    __Cr___optional_move_assign_base_0df29<SegmentedTable_FreelistHead<CppHeapPointerTableEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_assign_base_FreelistHead_1_2a948 =
    __Cr___optional_move_assign_base_0df29<SegmentedTable_FreelistHead<ExternalPointerTableEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_assign_base_FreelistHead_1_6b61a =
    __Cr___optional_move_assign_base_0df29<SegmentedTable_FreelistHead<JSDispatchEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_assign_base_FreelistHead_1_85c5f =
    __Cr___optional_move_assign_base_0df29<SegmentedTable_FreelistHead<TrustedPointerTableEntry, 67108864>>;

#[cfg(feature = "v8")]
impl<T: Copy> __Cr___optional_move_assign_base_0df29<TNode<T>> {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_9a593<U: Copy>(p1: in_place_t, p2: TNode<U>) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<TNode<T>>::__Cr_new_in_place_t_T_b0b15::<U>(p1, p2) }
    }
}

#[cfg(feature = "v8")]
impl __Cr___optional_move_assign_base_0df29<TNode<JSReceiver>> {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_d7a85<T: Copy>(
        p1: in_place_t,
        p2: *mut CodeAssembler_CheckedNode<T, true, false>,
    ) -> Self {
        Self {
            base: __Cr___optional_copy_assign_base_754c9::<TNode<JSReceiver>>::__Cr_new_in_place_t_T_c76cd::<T>(p1, p2),
        }
    }
}

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_Tagged_Code_1 =
    __Cr___optional_move_assign_base_0df29<internal_Tagged_c3d49<Code, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_Tagged_ConsString_1 =
    __Cr___optional_move_assign_base_0df29<internal_Tagged_c3d49<ConsString, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_Tagged_DebugInfo_1 =
    __Cr___optional_move_assign_base_0df29<internal_Tagged_c3d49<DebugInfo, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_Tagged_GcSafeCode_1 =
    __Cr___optional_move_assign_base_0df29<internal_Tagged_c3d49<GcSafeCode, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_Tagged_InstructionStream_1 =
    __Cr___optional_move_assign_base_0df29<internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_Tagged_JSFunction_1 =
    __Cr___optional_move_assign_base_0df29<internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_Tagged_NativeContext_1 =
    __Cr___optional_move_assign_base_0df29<internal_Tagged_c3d49<NativeContext, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_Tagged_PropertyCell_1 =
    __Cr___optional_move_assign_base_0df29<internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_Tagged_Script_1 =
    __Cr___optional_move_assign_base_0df29<internal_Tagged_c3d49<Script, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_5a20 =
    __Cr___optional_move_assign_base_0df29<internal_Tagged_351e1<Union_Smi_b316, Tagged_Object>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_assign_base_KnownCondition_1_76bba = __Cr___optional_move_assign_base_0df29<
    BranchEliminationReducer_KnownCondition<EmitProjectionReducer<ValueNumberingReducer_dc90>>,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_assign_base_KnownCondition_1_4a45f = __Cr___optional_move_assign_base_0df29<
    BranchEliminationReducer_KnownCondition<EmitProjectionReducer<ValueNumberingReducer_eec5>>,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_assign_base_KnownCondition_1_88dfc = __Cr___optional_move_assign_base_0df29<
    BranchEliminationReducer_KnownCondition<turboshaft_LateLoadEliminationReducer_5058f<WasmCodeCoverageReducer_4963>>,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_move_assign_base_KnownCondition_1_2b7b9 = __Cr___optional_move_assign_base_0df29<
    BranchEliminationReducer_KnownCondition<MachineOptimizationReducer<EmitProjectionReducer_2ea3>>,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_assign_base_Snapshot_1_efacf =
    __Cr___optional_move_assign_base_0df29<SnapshotTable_Snapshot<OpIndex, VariableData>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_assign_base_Snapshot_1_72f30 =
    __Cr___optional_move_assign_base_0df29<SnapshotTable_Snapshot<StoreObservability, MaybeRedundantStoresKeyData>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_assign_base_Snapshot_1_913fa =
    __Cr___optional_move_assign_base_0df29<SnapshotTable_Snapshot<Type, NoKeyData>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_assign_base_Variable_1_ac06a = __Cr___optional_move_assign_base_0df29<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
>;

#[cfg(feature = "v8")]
impl __Cr___optional_move_assign_base_0df29<Type> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_8ba45<const N: usize>(p1: in_place_t, p2: *mut WordType<N>) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<Type>::__Cr_new_in_place_t_T_6918d::<N>(p1, p2) }
    }
}

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_V_Word32_1 = __Cr___optional_move_assign_base_0df29<V<WordWithBits<32>>>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_assign_base_Variable_1_20c9d = __Cr___optional_move_assign_base_0df29<
    SubgraphBase_Variable<MaglevGraphBuilder_MaglevSubGraphBuilder, MaglevGraphBuilder>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___optional_move_assign_base_a32dd<_Tp, T> {
    pub base: __Cr___optional_copy_assign_base_bbc01<_Tp, T>,
    pub _of: std::marker::PhantomData<_Tp>,
}

impl __Cr___optional_move_assign_base_a32dd<Cord, __optional_move_base_Cord_0> {
    #[inline]
    pub unsafe fn ctor_in_place_t_Cord_ref(this: *mut Self, p1: in_place_t, p2: *mut Cord) {
        __Cr___optional_copy_assign_base_bbc01::<Cord, __optional_move_base_Cord_0>::ctor_in_place_t_Cord_ref(
            this as *mut __Cr___optional_copy_assign_base_bbc01<Cord, __optional_move_base_Cord_0>,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a7686(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<Cord, __optional_move_base_Cord_0>::__Cr_dtor_ca831(
            this as *mut __Cr___optional_copy_assign_base_bbc01<Cord, __optional_move_base_Cord_0>,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<Stream, __optional_move_base_Stream_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_32783(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<Stream, __optional_move_base_Stream_0>::__Cr_dtor_7cf21(
            this as *mut __Cr___optional_copy_assign_base_bbc01<Stream, __optional_move_base_Stream_0>,
        );
    }
}

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_InternalScope_0_0_0 = __Cr___optional_move_assign_base_a32dd<
    StatsCollector_InternalScope<0, 0>,
    __optional_move_base_InternalScope_0_0_0,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_assign_base_DictionaryEntry_string_0 =
    __Cr___optional_move_assign_base_a32dd<DictionaryEntry<string>, __optional_move_base_DictionaryEntry_string_0>;

#[cfg(feature = "unittests")]
pub type __optional_move_assign_base_DictionaryEntry_vector_i32_0 = __Cr___optional_move_assign_base_a32dd<
    DictionaryEntry<vector_i32>,
    __optional_move_base_DictionaryEntry_vector_i32_0,
>;

#[cfg(feature = "unittests")]
impl<T: Copy>
    __Cr___optional_move_assign_base_a32dd<
        DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        __Cr___optional_move_base_b371d<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_f6c17(
        p1: in_place_t,
        p2: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    ) -> Self {
        Self {
            base: __Cr___optional_copy_assign_base_bbc01::<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr___optional_move_base_b371d<
                    DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                    __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
                >,
            >::__Cr_new_in_place_t_T_857c7(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_ef803(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr___optional_move_base_b371d<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            >,
        >::__Cr_dtor_3e17d(
            this as *mut __Cr___optional_copy_assign_base_bbc01<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr___optional_move_base_b371d<
                    DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                    __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
                >,
            >,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_6e25f(this: *mut Self, __opt: *const Self)
    where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        __Cr___optional_copy_assign_base_bbc01::<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr___optional_move_base_b371d<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            >,
        >::__Cr_ctor_T_ca113(
            this as *mut __Cr___optional_copy_assign_base_bbc01<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr___optional_move_base_b371d<
                    DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                    __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
                >,
            >,
            __opt
                as *const __Cr___optional_copy_assign_base_bbc01<
                    DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                    __Cr___optional_move_base_b371d<
                        DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                        __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
                    >,
                >,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_fd7f1(this: *mut Self, p1: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr___optional_move_base_b371d<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            >,
        >::__Cr_ctor_T_72467(
            this as *mut __Cr___optional_copy_assign_base_bbc01<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr___optional_move_base_b371d<
                    DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                    __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
                >,
            >,
            p1 as *mut __Cr___optional_copy_assign_base_bbc01<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr___optional_move_base_b371d<
                    DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                    __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
                >,
            >,
        );
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_T_cd68d(this: *mut Self, __opt: *mut Self) -> *mut Self {
        __optional_storage_base::<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        >::__Cr___assign_from_T_176_2de59(&raw mut (*this).base.base.base.base, __opt);
        this
    }
}

#[cfg(feature = "unittests")]
pub type __optional_move_assign_base_DictionaryEntry_vector_u8_0 = __Cr___optional_move_assign_base_a32dd<
    DictionaryEntry<vector_JsType>,
    __optional_move_base_DictionaryEntry_vector_u8_0,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_assign_base_DictionaryEntry_vector_u16_0 = __Cr___optional_move_assign_base_a32dd<
    DictionaryEntry<vector_u16>,
    __optional_move_base_DictionaryEntry_vector_u16_0,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_move_assign_base_function_fn_0_9dd51 = __Cr___optional_move_assign_base_a32dd<
    __Cr_function_703b7<*mut vector_map_string_Value, *const __policy_storage>,
    __Cr___optional_move_base_function_fn_0_aeb64,
>;

pub type __Cr___optional_move_assign_base_function_fn_0_6b195 = __Cr___optional_move_assign_base_a32dd<
    __Cr_function_703b7<*mut vector_set_i32, *const __policy_storage>,
    __Cr___optional_move_base_function_fn_0_d61fb,
>;

pub type __Cr___optional_move_assign_base_function_fn_0_126d3 = __Cr___optional_move_assign_base_a32dd<
    __Cr_function_703b7<*mut vector_string, *const __policy_storage>,
    __Cr___optional_move_base_function_fn_0_05980,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_move_assign_base_function_fn_0_edbc4 = __Cr___optional_move_assign_base_a32dd<
    __Cr_function_703b7<*mut vector_vector_Value, *const __policy_storage>,
    __Cr___optional_move_base_function_fn_0_05c26,
>;

pub type __Cr___optional_move_assign_base_function_fn_0_f25de = __Cr___optional_move_assign_base_a32dd<
    __Cr_function_703b7<*mut vector_vector_i32, *const __policy_storage>,
    __Cr___optional_move_base_function_fn_0_041b3,
>;

pub type __Cr___optional_move_assign_base_function_fn_0_0094f = __Cr___optional_move_assign_base_a32dd<
    __Cr_function_703b7<*mut vector_vector_u8, *const __policy_storage>,
    __Cr___optional_move_base_function_fn_0_59743,
>;

pub type __Cr___optional_move_assign_base_function_fn_0_7cd99 = __Cr___optional_move_assign_base_a32dd<
    __Cr_function_703b7<*mut vector_vector_u16, *const __policy_storage>,
    __Cr___optional_move_base_function_fn_0_5708a,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_move_assign_base_function_fn_0_f40e3 = __Cr___optional_move_assign_base_a32dd<
    __Cr_function_703b7<*mut vector_vector_DriverActionSpec, *const __policy_storage>,
    __Cr___optional_move_base_function_fn_0_61f0d,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_move_assign_base_function_fn_0_1c2aa = __Cr___optional_move_assign_base_a32dd<
    __Cr_function_703b7<*mut vector_vector_EdgeSpec, *const __policy_storage>,
    __Cr___optional_move_base_function_fn_0_4254d,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_move_assign_base_function_fn_0_bec74 = __Cr___optional_move_assign_base_a32dd<
    __Cr_function_703b7<*mut vector_vector_SourceModuleSpec, *const __policy_storage>,
    __Cr___optional_move_base_function_fn_0_8f57a,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_move_assign_base_function_fn_0_80680 = __Cr___optional_move_assign_base_a32dd<
    __Cr_function_703b7<*mut vector_vector_StmtSpec, *const __policy_storage>,
    __Cr___optional_move_base_function_fn_0_daac4,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_move_assign_base_function_fn_0_f07ac = __Cr___optional_move_assign_base_a32dd<
    __Cr_function_703b7<*mut vector_vector_FuzzBinopOp, *const __policy_storage>,
    __Cr___optional_move_base_function_fn_0_c7c1e,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_move_assign_base_function_fn_0_49beb = __Cr___optional_move_assign_base_a32dd<
    __Cr_function_703b7<*mut vector_vector_FieldType, *const __policy_storage>,
    __Cr___optional_move_base_function_fn_0_3b50f,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_move_assign_base_function_fn_0_fd59c = __Cr___optional_move_assign_base_a32dd<
    __Cr_function_703b7<*mut vector_vector_Module, *const __policy_storage>,
    __Cr___optional_move_base_function_fn_0_5dff5,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_move_assign_base_function_fn_0_a6278 = __Cr___optional_move_assign_base_a32dd<
    __Cr_function_703b7<*mut vector_vector_RecursionGroup, *const __policy_storage>,
    __Cr___optional_move_base_function_fn_0_02ecb,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_move_assign_base_function_fn_0_a66d8 = __Cr___optional_move_assign_base_a32dd<
    __Cr_function_703b7<*mut vector_vector_SubType, *const __policy_storage>,
    __Cr___optional_move_base_function_fn_0_af260,
>;

#[cfg(feature = "unittests")]
pub type __Cr___optional_move_assign_base_function_fn_0_412e9 = __Cr___optional_move_assign_base_a32dd<
    __Cr_function_703b7<*mut vector_vector_ValType, *const __policy_storage>,
    __Cr___optional_move_base_function_fn_0_5ce75,
>;

#[cfg(feature = "torque_base")]
pub type __Cr___optional_move_assign_base_function_fn_0_73532 = __Cr___optional_move_assign_base_a32dd<
    __Cr_function_703b7<*mut LocationReference, *const __policy_storage>,
    __Cr___optional_move_base_function_fn_0_70ab8,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_assign_base_function_fn_0_5090a = __Cr___optional_move_assign_base_a32dd<
    __Cr_function_703b7<*const __policy_storage, *mut Node>,
    __Cr___optional_move_base_function_fn_0_8ffec,
>;

impl<T: Copy>
    __Cr___optional_move_assign_base_a32dd<
        __Cr_list_f801f<T, allocator<T>>,
        __Cr___optional_move_base_b371d<
            __Cr_list_f801f<T, allocator<T>>,
            __Cr___optional_destruct_base_85709<__Cr_list_f801f<T, allocator<T>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_T_3a49d(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_list_f801f<T, allocator<T>>,
    ) {
        __Cr___optional_copy_assign_base_bbc01::<
            __Cr_list_f801f<T, allocator<T>>,
            __Cr___optional_move_base_b371d<
                __Cr_list_f801f<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_list_f801f<T, allocator<T>>>,
            >,
        >::__Cr_ctor_in_place_t_T_610bf(
            this as *mut __Cr___optional_copy_assign_base_bbc01<
                __Cr_list_f801f<T, allocator<T>>,
                __Cr___optional_move_base_b371d<
                    __Cr_list_f801f<T, allocator<T>>,
                    __Cr___optional_destruct_base_85709<__Cr_list_f801f<T, allocator<T>>>,
                >,
            >,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_f0677(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<
            __Cr_list_f801f<T, allocator<T>>,
            __Cr___optional_move_base_b371d<
                __Cr_list_f801f<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_list_f801f<T, allocator<T>>>,
            >,
        >::__Cr_dtor_4e9cf(
            this as *mut __Cr___optional_copy_assign_base_bbc01<
                __Cr_list_f801f<T, allocator<T>>,
                __Cr___optional_move_base_b371d<
                    __Cr_list_f801f<T, allocator<T>>,
                    __Cr___optional_destruct_base_85709<__Cr_list_f801f<T, allocator<T>>>,
                >,
            >,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_T_b8329(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_list_f801f<T, allocator<T>>,
    ) where
        __allocation_guard<allocator<__list_node<T>>, __list_node<T>>: rt::Destroy,
    {
        __Cr___optional_copy_assign_base_bbc01::<
            __Cr_list_f801f<T, allocator<T>>,
            __Cr___optional_move_base_b371d<
                __Cr_list_f801f<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_list_f801f<T, allocator<T>>>,
            >,
        >::__Cr_ctor_in_place_t_T_0bfc7(
            this as *mut __Cr___optional_copy_assign_base_bbc01<
                __Cr_list_f801f<T, allocator<T>>,
                __Cr___optional_move_base_b371d<
                    __Cr_list_f801f<T, allocator<T>>,
                    __Cr___optional_destruct_base_85709<__Cr_list_f801f<T, allocator<T>>>,
                >,
            >,
            p1,
            p2,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_T_b2075(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_list_f801f<T, allocator<T>>,
    ) where
        __allocation_guard<allocator<__list_node<T>>, __list_node<T>>: rt::Destroy,
    {
        __Cr___optional_copy_assign_base_bbc01::<
            __Cr_list_f801f<T, allocator<T>>,
            __Cr___optional_move_base_b371d<
                __Cr_list_f801f<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_list_f801f<T, allocator<T>>>,
            >,
        >::__Cr_ctor_in_place_t_T_0881f(
            this as *mut __Cr___optional_copy_assign_base_bbc01<
                __Cr_list_f801f<T, allocator<T>>,
                __Cr___optional_move_base_b371d<
                    __Cr_list_f801f<T, allocator<T>>,
                    __Cr___optional_destruct_base_85709<__Cr_list_f801f<T, allocator<T>>>,
                >,
            >,
            p1,
            p2,
        );
    }
}

pub type __optional_move_assign_base_pair_i32_i32_0 =
    __Cr___optional_move_assign_base_a32dd<pair<i32, i32>, __optional_move_base_pair_i32_i32_1>;

impl<_Tp: Copy>
    __Cr___optional_move_assign_base_a32dd<
        _Tp,
        __Cr___optional_move_base_2a4f5<_Tp, __Cr___optional_copy_base_def05<_Tp>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_449ad(p1: in_place_t, p2: _Tp) -> Self {
        Self {
            base: __Cr___optional_copy_assign_base_bbc01::<
                _Tp,
                __Cr___optional_move_base_2a4f5<_Tp, __Cr___optional_copy_base_def05<_Tp>>,
            >::__Cr_new_in_place_t_T_7bceb(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_29b3d(p1: in_place_t, p2: *mut _Tp) -> Self {
        Self {
            base: __Cr___optional_copy_assign_base_bbc01::<
                _Tp,
                __Cr___optional_move_base_2a4f5<_Tp, __Cr___optional_copy_base_def05<_Tp>>,
            >::__Cr_new_in_place_t_T_175a9(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_e429d() -> Self {
        Self {
            base: __Cr___optional_copy_assign_base_bbc01::<
                _Tp,
                __Cr___optional_move_base_2a4f5<_Tp, __Cr___optional_copy_base_def05<_Tp>>,
            >::__Cr_new_3a539(),
            _of: std::marker::PhantomData,
        }
    }
}

pub type __optional_move_assign_base_pair_u32_u32_0 =
    __Cr___optional_move_assign_base_a32dd<pair<u32, u32>, __optional_move_base_pair_u32_u32_1>;

pub type __optional_move_assign_base_pair_usize_usize_0 =
    __Cr___optional_move_assign_base_a32dd<pair<usize, usize>, __optional_move_base_pair_usize_usize_1>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_40b3 =
    __Cr___optional_move_assign_base_a32dd<pair<MaybeObjectHandle, MaybeObjectHandle>, __optional_move_base_4196>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_58b8 = __Cr___optional_move_assign_base_a32dd<
    pair<ThreadIsolation_JitPageReference, ThreadIsolation_JitPageReference>,
    __optional_move_base_f124,
>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_pair_ContextRef_usize_0 =
    __Cr___optional_move_assign_base_a32dd<pair<ContextRef, usize>, __optional_move_base_pair_ContextRef_usize_1>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_pair_Node_ptr_u32_0 =
    __Cr___optional_move_assign_base_a32dd<pair<*mut Node, u32>, __optional_move_base_pair_Node_ptr_u32_1>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_pair_Node_ptr_usize_0 =
    __Cr___optional_move_assign_base_a32dd<pair<*mut Node, usize>, __optional_move_base_pair_Node_ptr_usize_1>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_pair_UseInterval_UseInterval_0 = __Cr___optional_move_assign_base_a32dd<
    pair<UseInterval, UseInterval>,
    __optional_move_base_pair_UseInterval_UseInterval_1,
>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_pair_ModuleTypeIndex_u32_0 =
    __Cr___optional_move_assign_base_a32dd<pair<ModuleTypeIndex, u32>, __optional_move_base_pair_ModuleTypeIndex_u32_1>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_shared_ptr_WasmWrapperHandle_0 = __Cr___optional_move_assign_base_a32dd<
    shared_ptr<WasmWrapperHandle, *mut WasmWrapperHandle>,
    __optional_move_base_shared_ptr_WasmWrapperHandle_0,
>;

impl __Cr___optional_move_assign_base_a32dd<string, __optional_move_base_string_0> {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_string_ref_cd2df(this: *mut Self, p1: in_place_t, p2: *const string) {
        __Cr___optional_copy_assign_base_bbc01::<string, __optional_move_base_string_0>::__Cr_ctor_in_place_t_string_ref_5a4e3(this as *mut __Cr___optional_copy_assign_base_bbc01<string, __optional_move_base_string_0>, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor_in_place_t_i8_array_ref<const N: usize>(this: *mut Self, p1: in_place_t, p2: *const [i8; N]) {
        __Cr___optional_copy_assign_base_bbc01::<string, __optional_move_base_string_0>::ctor_in_place_t_i8_array_ref::<
            N,
        >(this as *mut __Cr___optional_copy_assign_base_bbc01<string, __optional_move_base_string_0>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_string_ref_0e1ad(this: *mut Self, p1: in_place_t, p2: *mut string) {
        __Cr___optional_copy_assign_base_bbc01::<string, __optional_move_base_string_0>::__Cr_ctor_in_place_t_string_ref_11960(this as *mut __Cr___optional_copy_assign_base_bbc01<string, __optional_move_base_string_0>, p1, p2);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_76160(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<string, __optional_move_base_string_0>::__Cr_dtor_aaccb(
            this as *mut __Cr___optional_copy_assign_base_bbc01<string, __optional_move_base_string_0>,
        );
    }

    #[inline]
    pub unsafe fn __Cr_op_assign___optional_move_assign_base_string_0_ref_657db(
        this: *mut Self,
        __opt: *mut Self,
    ) -> *mut Self {
        __optional_storage_base_string::__assign_from_c67d(&raw mut (*this).base.base.base.base, __opt);
        this
    }
}

pub type __optional_move_assign_base_tuple_bool_0 =
    __Cr___optional_move_assign_base_a32dd<__Cr_tuple_39ed7<bool>, __optional_move_base_tuple_bool_1>;

pub type __optional_move_assign_base_tuple_i8_0 =
    __Cr___optional_move_assign_base_a32dd<__Cr_tuple_39ed7<i8>, __optional_move_base_tuple_i8_1>;

pub type __optional_move_assign_base_tuple_f64_0 =
    __Cr___optional_move_assign_base_a32dd<__Cr_tuple_39ed7<f64>, __optional_move_base_tuple_f64_1>;

#[cfg(feature = "unittests")]
pub type __optional_move_assign_base_tuple_CopyableAny_CopyableAny_0 = __Cr___optional_move_assign_base_a32dd<
    __Cr_tuple_273e7<CopyableAny, CopyableAny, __tuple_impl_d752>,
    __optional_move_base_tuple_CopyableAny_CopyableAny_0,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_assign_base_tuple_CopyableAny_0 =
    __Cr___optional_move_assign_base_a32dd<__Cr_tuple_39ed7<CopyableAny>, __optional_move_base_tuple_CopyableAny_0>;

pub type __optional_move_assign_base_tuple_ElementOfImplCorpusType_0 = __Cr___optional_move_assign_base_a32dd<
    __Cr_tuple_39ed7<usize>,
    __optional_move_base_tuple_ElementOfImplCorpusType_1,
>;

pub type __optional_move_assign_base_tuple_i32_0 =
    __Cr___optional_move_assign_base_a32dd<__Cr_tuple_39ed7<i32>, __optional_move_base_tuple_i32_1>;

#[cfg(feature = "unittests")]
pub type __optional_move_assign_base_tuple_list_CopyableAny_0 = __Cr___optional_move_assign_base_a32dd<
    __Cr_tuple_39ed7<list_CopyableAny>,
    __optional_move_base_tuple_list_CopyableAny_0,
>;

impl<T: Copy>
    __Cr___optional_move_assign_base_a32dd<
        __Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>,
        __Cr___optional_move_base_b371d<
            __Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>,
            __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_T_a7853(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>,
    ) {
        __Cr___optional_copy_assign_base_bbc01::<
            __Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>,
            __Cr___optional_move_base_b371d<
                __Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>,
                __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>>,
            >,
        >::__Cr_ctor_in_place_t_T_7269b(
            this as *mut __Cr___optional_copy_assign_base_bbc01<
                __Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>,
                __Cr___optional_move_base_b371d<
                    __Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>,
                    __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>>,
                >,
            >,
            p1,
            p2,
        );
    }
}

#[cfg(feature = "unittests")]
pub type __optional_move_assign_base_ad9a =
    __Cr___optional_move_assign_base_a32dd<__Cr_tuple_39ed7<list_tuple_string_CopyableAny>, __optional_move_base_6d39>;

#[cfg(feature = "unittests")]
pub type __optional_move_assign_base_7667 =
    __Cr___optional_move_assign_base_a32dd<__Cr_tuple_39ed7<list_c801>, __optional_move_base_6426>;

#[cfg(feature = "unittests")]
pub type __optional_move_assign_base_adb3 =
    __Cr___optional_move_assign_base_a32dd<__Cr_tuple_39ed7<list_24c3>, __optional_move_base_dc08>;

pub type __optional_move_assign_base_tuple_string_0 =
    __Cr___optional_move_assign_base_a32dd<__Cr_tuple_39ed7<string>, __optional_move_base_tuple_string_0>;

#[cfg(feature = "unittests")]
pub type __optional_move_assign_base_tuple_tuple_CopyableAny_0 = __Cr___optional_move_assign_base_a32dd<
    __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
    __optional_move_base_tuple_tuple_CopyableAny_0,
>;

pub type __optional_move_assign_base_5735 =
    __Cr___optional_move_assign_base_a32dd<__Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>, __optional_move_base_4878>;

#[cfg(feature = "unittests")]
pub type __optional_move_assign_base_3fb8 =
    __Cr___optional_move_assign_base_a32dd<__Cr_tuple_39ed7<tuple_fff1>, __optional_move_base_1f8a>;

#[cfg(feature = "unittests")]
pub type __optional_move_assign_base_951e =
    __Cr___optional_move_assign_base_a32dd<__Cr_tuple_39ed7<tuple_f893>, __optional_move_base_d340>;

#[cfg(feature = "unittests")]
pub type __optional_move_assign_base_f5ee = __Cr___optional_move_assign_base_a32dd<
    __Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>,
    __optional_move_base_8890,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_assign_base_61c0 =
    __Cr___optional_move_assign_base_a32dd<__Cr_tuple_39ed7<variant_09ab>, __optional_move_base_b92c>;

#[cfg(feature = "unittests")]
pub type __optional_move_assign_base_tuple_variant_Flag_Flag_0 = __Cr___optional_move_assign_base_a32dd<
    __Cr_tuple_39ed7<variant_ExitCodeT_SignalT>,
    __optional_move_base_tuple_variant_Flag_Flag_1,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_assign_base_0c5a = __Cr___optional_move_assign_base_a32dd<
    __Cr_tuple_273e7<u8, ElementOfImplCorpusType, __tuple_impl_2842>,
    __optional_move_base_a7a2,
>;

pub type __optional_move_assign_base_tuple_u32_0 =
    __Cr___optional_move_assign_base_a32dd<__Cr_tuple_39ed7<u32>, __optional_move_base_tuple_u32_1>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_tuple_V_Map_0 =
    __Cr___optional_move_assign_base_a32dd<__Cr_tuple_39ed7<V<Map>>, __optional_move_base_tuple_V_Map_1>;

impl<T: Copy>
    __Cr___optional_move_assign_base_a32dd<
        __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
        __Cr___optional_move_base_b371d<
            __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
            __Cr___optional_destruct_base_85709<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_42c91(
        p1: in_place_t,
        p2: *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
    ) -> Self {
        Self {
            base: __Cr___optional_copy_assign_base_bbc01::<
                __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
                __Cr___optional_move_base_b371d<
                    __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
                    __Cr___optional_destruct_base_85709<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                >,
            >::__Cr_new_in_place_t_T_cbf45(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy>
    __Cr___optional_move_assign_base_a32dd<
        __Cr_vector_a38e9<T, allocator<T>>,
        __Cr___optional_move_base_b371d<
            __Cr_vector_a38e9<T, allocator<T>>,
            __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn __Cr_dtor_5dd65(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<
            __Cr_vector_a38e9<T, allocator<T>>,
            __Cr___optional_move_base_b371d<
                __Cr_vector_a38e9<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
            >,
        >::__Cr_dtor_82285(
            this as *mut __Cr___optional_copy_assign_base_bbc01<
                __Cr_vector_a38e9<T, allocator<T>>,
                __Cr___optional_move_base_b371d<
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
                >,
            >,
        );
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_3b22f(p1: in_place_t, p2: *mut __Cr_vector_a38e9<T, allocator<T>>) -> Self {
        Self {
            base: __Cr___optional_copy_assign_base_bbc01::<
                __Cr_vector_a38e9<T, allocator<T>>,
                __Cr___optional_move_base_b371d<
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
                >,
            >::__Cr_new_in_place_t_T_ad475(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_8c2b1(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<
            __Cr_vector_a38e9<T, allocator<T>>,
            __Cr___optional_move_base_b371d<
                __Cr_vector_a38e9<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
            >,
        >::__Cr_dtor_d7c8d(
            this as *mut __Cr___optional_copy_assign_base_bbc01<
                __Cr_vector_a38e9<T, allocator<T>>,
                __Cr___optional_move_base_b371d<
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
                >,
            >,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_T_2ec0f(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut __Cr_vector_a38e9<T, allocator<T>>,
    ) where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        __Cr___optional_copy_assign_base_bbc01::<
            __Cr_vector_a38e9<T, allocator<T>>,
            __Cr___optional_move_base_b371d<
                __Cr_vector_a38e9<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
            >,
        >::__Cr_ctor_in_place_t_T_16fb1(
            this as *mut __Cr___optional_copy_assign_base_bbc01<
                __Cr_vector_a38e9<T, allocator<T>>,
                __Cr___optional_move_base_b371d<
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
                >,
            >,
            p1,
            p2,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_T_a2d67(
        this: *mut Self,
        p1: in_place_t,
        p2: *const __Cr_vector_a38e9<T, allocator<T>>,
    ) where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        __Cr___optional_copy_assign_base_bbc01::<
            __Cr_vector_a38e9<T, allocator<T>>,
            __Cr___optional_move_base_b371d<
                __Cr_vector_a38e9<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
            >,
        >::__Cr_ctor_in_place_t_T_4a7ad(
            this as *mut __Cr___optional_copy_assign_base_bbc01<
                __Cr_vector_a38e9<T, allocator<T>>,
                __Cr___optional_move_base_b371d<
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
                >,
            >,
            p1,
            p2,
        );
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __Cr_ctor_T_4eddf(this: *mut Self, p1: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<
            __Cr_vector_a38e9<T, allocator<T>>,
            __Cr___optional_move_base_b371d<
                __Cr_vector_a38e9<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
            >,
        >::__Cr_ctor_T_1f39d(
            this as *mut __Cr___optional_copy_assign_base_bbc01<
                __Cr_vector_a38e9<T, allocator<T>>,
                __Cr___optional_move_base_b371d<
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
                >,
            >,
            p1 as *mut __Cr___optional_copy_assign_base_bbc01<
                __Cr_vector_a38e9<T, allocator<T>>,
                __Cr___optional_move_base_b371d<
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
                >,
            >,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_d689b(this: *mut Self, p1: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<
            __Cr_vector_a38e9<T, allocator<T>>,
            __Cr___optional_move_base_b371d<
                __Cr_vector_a38e9<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
            >,
        >::__Cr_ctor_T_bb38d(
            this as *mut __Cr___optional_copy_assign_base_bbc01<
                __Cr_vector_a38e9<T, allocator<T>>,
                __Cr___optional_move_base_b371d<
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
                >,
            >,
            p1 as *mut __Cr___optional_copy_assign_base_bbc01<
                __Cr_vector_a38e9<T, allocator<T>>,
                __Cr___optional_move_base_b371d<
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
                >,
            >,
        );
    }
}

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_weak_ptr_NativeModule_0 =
    __Cr___optional_move_assign_base_a32dd<weak_ptr<NativeModule>, __optional_move_base_weak_ptr_NativeModule_0>;

pub type __optional_move_assign_base_MutexGuard_0 =
    __Cr___optional_move_assign_base_a32dd<LockGuard<Mutex>, __optional_move_base_MutexGuard_0>;

pub type __optional_move_assign_base_RecursiveMutexGuard_0 =
    __Cr___optional_move_assign_base_a32dd<LockGuard<RecursiveMutex>, __optional_move_base_RecursiveMutexGuard_0>;

#[cfg(feature = "shell")]
pub type __optional_move_assign_base_UniqueArray_i8_0 =
    __Cr___optional_move_assign_base_a32dd<UniqueArray<i8, *mut i8>, __optional_move_base_UniqueArray_i8_0>;

#[cfg(feature = "unittests")]
pub type __optional_move_assign_base_Ptr_0 =
    __Cr___optional_move_assign_base_a32dd<CppGCManaged_Ptr<NativeModule>, __optional_move_base_Ptr_0>;

impl<_Tp: Copy>
    __Cr___optional_move_assign_base_a32dd<
        _Tp,
        __Cr___optional_move_base_b371d<_Tp, __Cr___optional_destruct_base_85709<_Tp>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_dtor_e6af1(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<
            _Tp,
            __Cr___optional_move_base_b371d<_Tp, __Cr___optional_destruct_base_85709<_Tp>>,
        >::__Cr_dtor_04c39(
            this as *mut __Cr___optional_copy_assign_base_bbc01<
                _Tp,
                __Cr___optional_move_base_b371d<_Tp, __Cr___optional_destruct_base_85709<_Tp>>,
            >,
        );
    }

    #[inline]
    pub unsafe fn __Cr_new_8f587() -> Self {
        Self {
            base: __Cr___optional_copy_assign_base_bbc01::<
                _Tp,
                __Cr___optional_move_base_b371d<_Tp, __Cr___optional_destruct_base_85709<_Tp>>,
            >::__Cr_new_2142f(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<
            _Tp,
            __Cr___optional_move_base_b371d<_Tp, __Cr___optional_destruct_base_85709<_Tp>>,
        >::ctor(
            this as *mut __Cr___optional_copy_assign_base_bbc01<
                _Tp,
                __Cr___optional_move_base_b371d<_Tp, __Cr___optional_destruct_base_85709<_Tp>>,
            >,
        );
    }
}

#[cfg(feature = "testing")]
pub type __optional_move_assign_base_DirectHandleVector_JSFunction_0 = __Cr___optional_move_assign_base_a32dd<
    DirectHandleVector<JSFunction>,
    __optional_move_base_DirectHandleVector_JSFunction_0,
>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_FastJsonStringifier_u16_0 =
    __Cr___optional_move_assign_base_a32dd<FastJsonStringifier<u16>, __optional_move_base_FastJsonStringifier_u16_0>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_WriteBarrierPromise_0 = __Cr___optional_move_assign_base_a32dd<
    InstructionStream_WriteBarrierPromise,
    __Cr___optional_move_base_2a4f5<InstructionStream_WriteBarrierPromise, __optional_copy_base_WriteBarrierPromise_0>,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_assign_base_BlockState_0_63b39 =
    __Cr___optional_move_assign_base_a32dd<ParserBase_BlockState<Parser>, __Cr___optional_move_base_BlockState_0_832b5>;

#[cfg(feature = "v8")]
impl<T: Copy>
    __Cr___optional_move_assign_base_a32dd<
        ParserBase_BlockState<T>,
        __Cr___optional_move_base_b371d<
            ParserBase_BlockState<T>,
            __Cr___optional_destruct_base_85709<ParserBase_BlockState<T>>,
        >,
    >
{
    #[inline]
    pub unsafe fn __Cr_dtor_da327(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<
            ParserBase_BlockState<T>,
            __Cr___optional_move_base_b371d<
                ParserBase_BlockState<T>,
                __Cr___optional_destruct_base_85709<ParserBase_BlockState<T>>,
            >,
        >::__Cr_dtor_b8339(
            this as *mut __Cr___optional_copy_assign_base_bbc01<
                ParserBase_BlockState<T>,
                __Cr___optional_move_base_b371d<
                    ParserBase_BlockState<T>,
                    __Cr___optional_destruct_base_85709<ParserBase_BlockState<T>>,
                >,
            >,
        );
    }
}

#[cfg(feature = "v8")]
pub type __Cr___optional_move_assign_base_BlockState_0_e156e = __Cr___optional_move_assign_base_a32dd<
    ParserBase_BlockState<PreParser>,
    __Cr___optional_move_base_BlockState_0_ab803,
>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_VMState_1_0 =
    __Cr___optional_move_assign_base_a32dd<VMState<1>, __optional_move_base_VMState_1_0>;

#[cfg(feature = "v8")]
impl<const N: u16>
    __Cr___optional_move_assign_base_a32dd<
        VMState<N>,
        __Cr___optional_move_base_b371d<VMState<N>, __Cr___optional_destruct_base_85709<VMState<N>>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_dtor_64a53(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<
            VMState<N>,
            __Cr___optional_move_base_b371d<VMState<N>, __Cr___optional_destruct_base_85709<VMState<N>>>,
        >::__Cr_dtor_7b3b3(
            this as *mut __Cr___optional_copy_assign_base_bbc01<
                VMState<N>,
                __Cr___optional_move_base_b371d<VMState<N>, __Cr___optional_destruct_base_85709<VMState<N>>>,
            >,
        );
    }
}

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_VMState_9_0 =
    __Cr___optional_move_assign_base_a32dd<VMState<9>, __optional_move_base_VMState_9_0>;

#[cfg(feature = "v8")]
impl __Cr___optional_move_assign_base_a32dd<Zone, __optional_move_base_Zone_0> {
    #[inline]
    pub unsafe fn ctor_in_place_t_AccountingAllocator_ptr_ref_i8_array<const N: usize>(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut AccountingAllocator,
        p3: *const [i8; N],
    ) {
        __Cr___optional_copy_assign_base_bbc01::<Zone, __optional_move_base_Zone_0>::ctor_in_place_t_AccountingAllocator_ptr_ref_i8_array::<N>(this as *mut __Cr___optional_copy_assign_base_bbc01<Zone, __optional_move_base_Zone_0>, p1, p2, p3);
    }
}

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_ZoneList_bool_0 =
    __Cr___optional_move_assign_base_a32dd<ZoneList<bool>, __optional_move_base_ZoneList_bool_0>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_ZoneList_Vector_u8_0 =
    __Cr___optional_move_assign_base_a32dd<ZoneList<base_Vector_02473<u8>>, __optional_move_base_ZoneList_Vector_u8_0>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_ZoneList_Vector_u16_0 = __Cr___optional_move_assign_base_a32dd<
    ZoneList<base_Vector_02473<u16>>,
    __optional_move_base_ZoneList_Vector_u16_0,
>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_ZoneMap_i32_i32_0 =
    __Cr___optional_move_assign_base_a32dd<internal_ZoneMap_10317<i32, i32>, __optional_move_base_ZoneMap_i32_i32_0>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_6b0c =
    __Cr___optional_move_assign_base_a32dd<ZoneVector<pair_Variable_OpIndex>, __optional_move_base_4c2e>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_ZoneVector_u8_0 =
    __Cr___optional_move_assign_base_a32dd<ZoneVector<u8>, __optional_move_base_ZoneVector_u8_0>;

#[cfg(feature = "unittests")]
pub type __optional_move_assign_base_ZoneVector_CopyAssignable_0 = __Cr___optional_move_assign_base_a32dd<
    ZoneVector<CopyAssignable>,
    __optional_move_base_ZoneVector_CopyAssignable_0,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_assign_base_ZoneVector_MoveAssignable_0 = __Cr___optional_move_assign_base_a32dd<
    ZoneVector<MoveAssignable>,
    __optional_move_base_ZoneVector_MoveAssignable_0,
>;

#[cfg(feature = "unittests")]
pub type __optional_move_assign_base_ZoneVector_NotAssignable_0 =
    __Cr___optional_move_assign_base_a32dd<ZoneVector<NotAssignable>, __optional_move_base_ZoneVector_NotAssignable_0>;

#[cfg(feature = "unittests")]
pub type __optional_move_assign_base_ZoneVector_Trivial_0 =
    __Cr___optional_move_assign_base_a32dd<ZoneVector<Trivial>, __optional_move_base_ZoneVector_Trivial_0>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_ZoneVector_ZoneVector_bool_0 = __Cr___optional_move_assign_base_a32dd<
    ZoneVector<ZoneVector<bool>>,
    __optional_move_base_ZoneVector_ZoneVector_bool_0,
>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_385e =
    __Cr___optional_move_assign_base_a32dd<CatchScopeImpl<Assembler_ee4f>, __optional_move_base_6cae>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_5b5e =
    __Cr___optional_move_assign_base_a32dd<CatchScopeImpl<Assembler_GraphVisitor_18f2>, __optional_move_base_aeba>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_a11d =
    __Cr___optional_move_assign_base_a32dd<CatchScopeImpl<Assembler_GraphVisitor_a18e>, __optional_move_base_9bb3>;

#[cfg(feature = "unittests")]
pub type __optional_move_assign_base_cb29 =
    __Cr___optional_move_assign_base_a32dd<CatchScopeImpl<Assembler_GraphVisitor_edd0>, __optional_move_base_ef49>;

#[cfg(feature = "unittests")]
pub type __optional_move_assign_base_76bf =
    __Cr___optional_move_assign_base_a32dd<CatchScopeImpl<Assembler_GraphVisitor_d67f>, __optional_move_base_9708>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_b595 =
    __Cr___optional_move_assign_base_a32dd<CatchScopeImpl<Assembler_GraphVisitor_81c9>, __optional_move_base_d24b>;

#[cfg(feature = "unittests")]
pub type __optional_move_assign_base_df90 =
    __Cr___optional_move_assign_base_a32dd<CatchScopeImpl<Assembler_GraphVisitor_1320>, __optional_move_base_ce21>;

#[cfg(feature = "unittests")]
pub type __optional_move_assign_base_01dc =
    __Cr___optional_move_assign_base_a32dd<CatchScopeImpl<Assembler_GraphVisitor_7f3a>, __optional_move_base_5184>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_dffe =
    __Cr___optional_move_assign_base_a32dd<CatchScopeImpl<Assembler_GraphVisitor_83cf>, __optional_move_base_029f>;

#[cfg(feature = "unittests")]
pub type __optional_move_assign_base_e2f4 =
    __Cr___optional_move_assign_base_a32dd<CatchScopeImpl<Assembler_GraphVisitor_f472>, __optional_move_base_d134>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_5abe =
    __Cr___optional_move_assign_base_a32dd<CatchScopeImpl<Assembler_GraphVisitor_0103>, __optional_move_base_14d8>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_90cb =
    __Cr___optional_move_assign_base_a32dd<CatchScopeImpl<Assembler_GraphVisitor_ba3d>, __optional_move_base_5175>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_97ad =
    __Cr___optional_move_assign_base_a32dd<CatchScopeImpl<Assembler_GraphVisitor_23d7>, __optional_move_base_8d79>;

#[cfg(feature = "unittests")]
pub type __optional_move_assign_base_d263 =
    __Cr___optional_move_assign_base_a32dd<CatchScopeImpl<Assembler_GraphVisitor_accf>, __optional_move_base_d23c>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_4ad8 =
    __Cr___optional_move_assign_base_a32dd<CatchScopeImpl<Assembler_GraphVisitor_e513>, __optional_move_base_ac87>;

#[cfg(feature = "unittests")]
pub type __optional_move_assign_base_1a10 =
    __Cr___optional_move_assign_base_a32dd<CatchScopeImpl<Assembler_GraphVisitor_fe30>, __optional_move_base_ed0a>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_0c33 =
    __Cr___optional_move_assign_base_a32dd<CatchScopeImpl<Assembler_GraphVisitor_8128>, __optional_move_base_149f>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_cff1 =
    __Cr___optional_move_assign_base_a32dd<CatchScopeImpl<Assembler_GraphVisitor_9720>, __optional_move_base_3427>;

#[cfg(feature = "unittests")]
pub type __optional_move_assign_base_709d = __Cr___optional_move_assign_base_a32dd<
    CatchScopeImpl<Assembler_GraphVisitor_LoopPeelingReducer>,
    __optional_move_base_450b,
>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_71b1 =
    __Cr___optional_move_assign_base_a32dd<CatchScopeImpl<Assembler_GraphVisitor_0a00>, __optional_move_base_cfdb>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_e7c2 =
    __Cr___optional_move_assign_base_a32dd<CatchScopeImpl<Assembler_GraphVisitor_5b86>, __optional_move_base_22f9>;

#[cfg(feature = "unittests")]
pub type __optional_move_assign_base_30da =
    __Cr___optional_move_assign_base_a32dd<CatchScopeImpl<Assembler_GraphVisitor_04bb>, __optional_move_base_a36b>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_44bd =
    __Cr___optional_move_assign_base_a32dd<CatchScopeImpl<Assembler_GraphVisitor_9ab6>, __optional_move_base_97a3>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_6594 =
    __Cr___optional_move_assign_base_a32dd<CatchScopeImpl<Assembler_GraphVisitor_1865>, __optional_move_base_a5e4>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_41a5 =
    __Cr___optional_move_assign_base_a32dd<CatchScopeImpl<Assembler_GraphVisitor_7bc5>, __optional_move_base_f210>;

#[cfg(feature = "unittests")]
pub type __optional_move_assign_base_49fb =
    __Cr___optional_move_assign_base_a32dd<CatchScopeImpl<Assembler_GraphVisitor_01e4>, __optional_move_base_033c>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_fc4e =
    __Cr___optional_move_assign_base_a32dd<CatchScopeImpl<Assembler_GraphVisitor_46d9>, __optional_move_base_f744>;

#[cfg(feature = "unittests")]
pub type __optional_move_assign_base_55de =
    __Cr___optional_move_assign_base_a32dd<CatchScopeImpl<Assembler_GraphVisitor_4f84>, __optional_move_base_e83e>;

#[cfg(feature = "unittests")]
pub type __optional_move_assign_base_6b1f =
    __Cr___optional_move_assign_base_a32dd<CatchScopeImpl<Assembler_GraphVisitor_79d5>, __optional_move_base_47c2>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_ae87 =
    __Cr___optional_move_assign_base_a32dd<CatchScopeImpl<Assembler_GraphVisitor_c1bf>, __optional_move_base_4e1f>;

#[cfg(feature = "unittests")]
pub type __optional_move_assign_base_dafe =
    __Cr___optional_move_assign_base_a32dd<CatchScopeImpl<Assembler_GraphVisitor_f4d1>, __optional_move_base_05eb>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_f786 =
    __Cr___optional_move_assign_base_a32dd<CatchScopeImpl<Assembler_GraphVisitor_242c>, __optional_move_base_5fd5>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_d0f6 =
    __Cr___optional_move_assign_base_a32dd<CatchScopeImpl<Assembler_GraphVisitor_a13d>, __optional_move_base_ae27>;

#[cfg(feature = "unittests")]
pub type __optional_move_assign_base_97b9 =
    __Cr___optional_move_assign_base_a32dd<CatchScopeImpl<Assembler_GraphVisitor_d259>, __optional_move_base_4ef6>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_cff2 =
    __Cr___optional_move_assign_base_a32dd<CatchScopeImpl<Assembler_GraphVisitor_c47c>, __optional_move_base_651b>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_0bb8 =
    __Cr___optional_move_assign_base_a32dd<CatchScopeImpl<Assembler_GraphVisitor_bef9>, __optional_move_base_1201>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_a287 = __Cr___optional_move_assign_base_a32dd<
    CatchScopeImpl<Assembler_GraphVisitor_WasmRevecReducer>,
    __optional_move_base_4a47,
>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_8185 = __Cr___optional_move_assign_base_a32dd<
    CatchScopeImpl<Assembler_GraphVisitor_WasmShuffleReducer>,
    __optional_move_base_1efc,
>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_6f36 =
    __Cr___optional_move_assign_base_a32dd<CatchScopeImpl<Assembler_GraphVisitor>, __optional_move_base_e5b8>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_688e = __Cr___optional_move_assign_base_a32dd<
    CatchScopeImpl<Assembler_ReschedulingReducer_GraphVisitor>,
    __optional_move_base_f360,
>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_36e7 =
    __Cr___optional_move_assign_base_a32dd<CatchScopeImpl<Assembler_9a5c>, __optional_move_base_d46b>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_FixedOpIndexSidetable_Liveness_0 = __Cr___optional_move_assign_base_a32dd<
    FixedOpIndexSidetable<u8>,
    __optional_move_base_FixedOpIndexSidetable_Liveness_0,
>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_832e =
    __Cr___optional_move_assign_base_a32dd<IgnoreListCursor<tuple_ValueNode_ptr_i32>, __optional_move_base_3118>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_assign_base_PendingSplice_0_c9590 = __Cr___optional_move_assign_base_a32dd<
    MaglevReducer_PendingSplice<MaglevGraphBuilder>,
    __Cr___optional_move_base_PendingSplice_0_670c9,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_assign_base_PendingSplice_0_255c0 = __Cr___optional_move_assign_base_a32dd<
    MaglevReducer_PendingSplice<MaglevGraphOptimizer>,
    __Cr___optional_move_base_PendingSplice_0_1318e,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_assign_base_PendingSplice_0_ee2f6 = __Cr___optional_move_assign_base_a32dd<
    MaglevReducer_PendingSplice<MaglevPhiRepresentationSelector>,
    __Cr___optional_move_base_PendingSplice_0_12106,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_assign_base_PendingSplice_0_0abc2 = __Cr___optional_move_assign_base_a32dd<
    MaglevReducer_PendingSplice<MaglevRangeVerificationProcessor>,
    __Cr___optional_move_base_PendingSplice_0_8c5ac,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_assign_base_PendingSplice_0_bc8a0 = __Cr___optional_move_assign_base_a32dd<
    MaglevReducer_PendingSplice<RecomputeKnownNodeAspectsProcessor>,
    __Cr___optional_move_base_PendingSplice_0_a443e,
>;

#[cfg(feature = "v8")]
pub type __Cr___optional_move_assign_base_PendingSplice_0_1fd30 = __Cr___optional_move_assign_base_a32dd<
    MaglevReducer_PendingSplice<TruncationProcessor>,
    __Cr___optional_move_base_PendingSplice_0_1a150,
>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_7558 =
    __Cr___optional_move_assign_base_a32dd<MapInference<MaglevGraphBuilder>, __optional_move_base_8d6d>;

#[cfg(feature = "v8")]
pub type __optional_move_assign_base_Label_0 = __Cr___optional_move_assign_base_a32dd<
    SubgraphBase_Label<MaglevGraphBuilder_MaglevSubGraphBuilder, MaglevGraphBuilder>,
    __optional_move_base_Label_0,
>;

#[cfg(feature = "torque_base")]
pub type __optional_move_assign_base_Binding_LocalLabel_0 =
    __Cr___optional_move_assign_base_a32dd<Binding<LocalLabel>, __optional_move_base_Binding_LocalLabel_0>;

#[cfg(feature = "torque_base")]
pub type __optional_move_assign_base_SpecializationKey_GenericType_0 = __Cr___optional_move_assign_base_a32dd<
    SpecializationKey<GenericType>,
    __optional_move_base_SpecializationKey_GenericType_0,
>;

#[cfg(feature = "torque_base")]
pub type __optional_move_assign_base_Stack_const_Type_ptr_0 = __Cr___optional_move_assign_base_a32dd<
    Stack<*const crate::src::torque::types::Type>,
    __optional_move_base_Stack_const_Type_ptr_0,
>;

#[cfg(feature = "torque_base")]
impl<T: Copy>
    __Cr___optional_move_assign_base_a32dd<
        Stack<T>,
        __Cr___optional_move_base_b371d<Stack<T>, __Cr___optional_destruct_base_85709<Stack<T>>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_T_cd257(p1: in_place_t, p2: *mut Stack<T>) -> Self {
        Self {
            base: __Cr___optional_copy_assign_base_bbc01::<
                Stack<T>,
                __Cr___optional_move_base_b371d<Stack<T>, __Cr___optional_destruct_base_85709<Stack<T>>>,
            >::__Cr_new_in_place_t_T_17d47(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_82439(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<
            Stack<T>,
            __Cr___optional_move_base_b371d<Stack<T>, __Cr___optional_destruct_base_85709<Stack<T>>>,
        >::__Cr_dtor_b80b7(
            this as *mut __Cr___optional_copy_assign_base_bbc01<
                Stack<T>,
                __Cr___optional_move_base_b371d<Stack<T>, __Cr___optional_destruct_base_85709<Stack<T>>>,
            >,
        );
    }
}

#[cfg(feature = "torque_base")]
pub type __optional_move_assign_base_Stack_string_0 =
    __Cr___optional_move_assign_base_a32dd<Stack<string>, __optional_move_base_Stack_string_0>;

#[cfg(feature = "torque_base")]
pub type __optional_move_assign_base_Stack_DefinitionLocation_0 =
    __Cr___optional_move_assign_base_a32dd<Stack<DefinitionLocation>, __optional_move_base_Stack_DefinitionLocation_0>;

impl<_Tp: Copy>
    __Cr___optional_move_assign_base_a32dd<
        _Tp,
        __Cr___optional_move_base_b371d<_Tp, __Cr___optional_destruct_base_48189<_Tp>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_new_7325d() -> Self {
        Self {
            base: __Cr___optional_copy_assign_base_bbc01::<
                _Tp,
                __Cr___optional_move_base_b371d<_Tp, __Cr___optional_destruct_base_48189<_Tp>>,
            >::__Cr_new_496b3(),
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy, U: Copy>
    __Cr___optional_move_assign_base_a32dd<
        pair<T, U>,
        __Cr___optional_move_base_2a4f5<pair<T, U>, __Cr___optional_copy_base_def05<pair<T, U>>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_op_assign_T_94b2f(this: *mut Self, __opt: *mut Self) -> *mut Self {
        __optional_storage_base::<pair<T, U>, __Cr___optional_destruct_base_48189<pair<T, U>>>::__Cr___assign_from_T_176_6de11(&raw mut (*this).base.base.base.base, __opt);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_optional_15d95<_Tp> {
    pub base: __Cr___optional_move_assign_base_0df29<_Tp>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_optional_695cf<_Tp, T> {
    pub base: __Cr___optional_move_assign_base_a32dd<_Tp, T>,
    pub _of: std::marker::PhantomData<_Tp>,
}

impl rt::Destroy for __Cr_optional_695cf<Cord, __optional_move_base_Cord_0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<Cord, __optional_move_base_Cord_0>) {
        __Cr_optional_695cf::<Cord, __optional_move_base_Cord_0>::__Cr_dtor_74ed6(this)
    }
}

impl __Cr_optional_695cf<Cord, __optional_move_base_Cord_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_74ed6(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<Cord, __optional_move_base_Cord_0>::__Cr_dtor_a7686(
            this as *mut __Cr___optional_move_assign_base_a32dd<Cord, __optional_move_base_Cord_0>,
        );
    }

    #[inline]
    pub unsafe fn ctor_Cord_ref_0(this: *mut Self, __v: *mut Cord) {
        __Cr___optional_move_assign_base_a32dd::<Cord, __optional_move_base_Cord_0>::ctor_in_place_t_Cord_ref(
            this as *mut __Cr___optional_move_assign_base_a32dd<Cord, __optional_move_base_Cord_0>,
            in_place,
            __v,
        );
    }
}

impl __Cr_optional_695cf<Stream, __optional_move_base_Stream_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_a5aea(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<Stream, __optional_move_base_Stream_0>::__Cr_dtor_32783(
            this as *mut __Cr___optional_move_assign_base_a32dd<Stream, __optional_move_base_Stream_0>,
        );
    }

    #[inline]
    pub unsafe fn emplace_string_ref_0(this: *mut Self, __args: *mut string) -> *mut Stream {
        __Cr___optional_destruct_base_85709::<Stream>::__Cr_reset_0b7b8(
            this as *mut __Cr___optional_destruct_base_85709<Stream>,
        );
        __optional_storage_base_Stream::__Cr___construct_string_ref_string_ref_163_62579(
            this as *mut __optional_storage_base_Stream,
            __args,
        );
        __optional_storage_base_Stream::__Cr___get_724cd(this as *mut __optional_storage_base_Stream)
    }
}

#[cfg(feature = "v8")]
pub type optional_InternalScope_0_0 =
    __Cr_optional_695cf<StatsCollector_InternalScope<0, 0>, __optional_move_base_InternalScope_0_0_0>;

#[cfg(feature = "unittests")]
pub type optional_DictionaryEntry_string =
    __Cr_optional_695cf<DictionaryEntry<string>, __optional_move_base_DictionaryEntry_string_0>;

#[cfg(feature = "unittests")]
pub type optional_DictionaryEntry_vector_i32 =
    __Cr_optional_695cf<DictionaryEntry<vector_i32>, __optional_move_base_DictionaryEntry_vector_i32_0>;

#[cfg(feature = "unittests")]
impl<T: Copy>
    __Cr_optional_695cf<
        DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        __Cr___optional_move_base_b371d<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn __Cr_dtor_73f19(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr___optional_move_base_b371d<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            >,
        >::__Cr_dtor_ef803(
            this as *mut __Cr___optional_move_assign_base_a32dd<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr___optional_move_base_b371d<
                    DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                    __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
                >,
            >,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_a4283(this: *mut Self, p1: *const Self)
    where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        __Cr___optional_move_assign_base_a32dd::<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr___optional_move_base_b371d<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            >,
        >::__Cr_ctor_T_6e25f(
            this as *mut __Cr___optional_move_assign_base_a32dd<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr___optional_move_base_b371d<
                    DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                    __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
                >,
            >,
            p1 as *const __Cr___optional_move_assign_base_a32dd<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr___optional_move_base_b371d<
                    DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                    __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
                >,
            >,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_df635(this: *mut Self, p1: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr___optional_move_base_b371d<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            >,
        >::__Cr_ctor_T_fd7f1(
            this as *mut __Cr___optional_move_assign_base_a32dd<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr___optional_move_base_b371d<
                    DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                    __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
                >,
            >,
            p1 as *mut __Cr___optional_move_assign_base_a32dd<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr___optional_move_base_b371d<
                    DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                    __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
                >,
            >,
        );
    }

    #[inline]
    pub unsafe fn __Cr_new_T_389_3066f(__v: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>) -> Self {
        Self {
            base: __Cr___optional_move_assign_base_a32dd::<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr___optional_move_base_b371d<
                    DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                    __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
                >,
            >::__Cr_new_in_place_t_T_f6c17(in_place, __v),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_nullopt_t_d51e9(this: *mut Self, p1: nullopt_t) -> *mut Self {
        __Cr___optional_destruct_base_85709::<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>::__Cr_reset_a0807(
            &raw mut (*this).base.base.base.base.base.base,
        );
        this
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_T_95e0b(this: *mut Self, p1: *mut Self) -> *mut Self {
        __Cr___optional_move_assign_base_a32dd::<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr___optional_move_base_b371d<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            >,
        >::__Cr_op_assign_T_cd68d(
            this as *mut __Cr___optional_move_assign_base_a32dd<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr___optional_move_base_b371d<
                    DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                    __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
                >,
            >,
            p1 as *mut __Cr___optional_move_assign_base_a32dd<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr___optional_move_base_b371d<
                    DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                    __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
                >,
            >,
        );
        this
    }

    /// LWG2756
    #[inline]
    pub unsafe fn __Cr_op_assign_T_444_7d38f(
        this: *mut Self,
        __v: *const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    ) -> *mut Self
    where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        if __optional_storage_base::<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        >::__Cr_has_value_const_c7ad7(&raw const (*this).base.base.base.base.base)
        {
            DictionaryEntry::<__Cr_vector_a38e9<T, allocator<T>>>::internal_op_assign_T_fefcd(
                __optional_storage_base::<
                    DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                    __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
                >::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base),
                __v,
            );
        } else {
            __optional_storage_base::<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            >::__Cr___construct_T_163_0c157(&raw mut (*this).base.base.base.base.base, __v);
        }
        this
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_T_444_36dcf(
        this: *mut Self,
        __v: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    ) -> *mut Self {
        if __optional_storage_base::<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        >::__Cr_has_value_const_c7ad7(&raw const (*this).base.base.base.base.base)
        {
            DictionaryEntry::<__Cr_vector_a38e9<T, allocator<T>>>::internal_op_assign_T_03acb(
                __optional_storage_base::<
                    DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                    __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
                >::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base),
                __v,
            );
        } else {
            __optional_storage_base::<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr___optional_destruct_base_85709<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            >::__Cr___construct_T_163_01863(&raw mut (*this).base.base.base.base.base, __v);
        }
        this
    }
}

#[cfg(feature = "unittests")]
pub type optional_DictionaryEntry_vector_u8 =
    __Cr_optional_695cf<DictionaryEntry<vector_JsType>, __optional_move_base_DictionaryEntry_vector_u8_0>;

#[cfg(feature = "unittests")]
pub type optional_DictionaryEntry_vector_u16 =
    __Cr_optional_695cf<DictionaryEntry<vector_u16>, __optional_move_base_DictionaryEntry_vector_u16_0>;

pub type optional_array_i32_4 = __Cr_optional_15d95<__Cr_array_b7f31<i32, 4>>;

pub type optional_array_u8_16 = __Cr_optional_15d95<__Cr_array_b7f31<u8, 16>>;

#[cfg(feature = "unittests")]
pub type __Cr_optional_function_fn_67f72 = __Cr_optional_695cf<
    __Cr_function_703b7<*mut vector_map_string_Value, *const __policy_storage>,
    __Cr___optional_move_base_function_fn_0_aeb64,
>;

pub type __Cr_optional_function_fn_69778 = __Cr_optional_695cf<
    __Cr_function_703b7<*mut vector_set_i32, *const __policy_storage>,
    __Cr___optional_move_base_function_fn_0_d61fb,
>;

pub type __Cr_optional_function_fn_77e64 = __Cr_optional_695cf<
    __Cr_function_703b7<*mut vector_string, *const __policy_storage>,
    __Cr___optional_move_base_function_fn_0_05980,
>;

#[cfg(feature = "unittests")]
pub type __Cr_optional_function_fn_dd1ea = __Cr_optional_695cf<
    __Cr_function_703b7<*mut vector_vector_Value, *const __policy_storage>,
    __Cr___optional_move_base_function_fn_0_05c26,
>;

pub type __Cr_optional_function_fn_ecb0b = __Cr_optional_695cf<
    __Cr_function_703b7<*mut vector_vector_i32, *const __policy_storage>,
    __Cr___optional_move_base_function_fn_0_041b3,
>;

pub type __Cr_optional_function_fn_ec40c = __Cr_optional_695cf<
    __Cr_function_703b7<*mut vector_vector_u8, *const __policy_storage>,
    __Cr___optional_move_base_function_fn_0_59743,
>;

pub type __Cr_optional_function_fn_75944 = __Cr_optional_695cf<
    __Cr_function_703b7<*mut vector_vector_u16, *const __policy_storage>,
    __Cr___optional_move_base_function_fn_0_5708a,
>;

#[cfg(feature = "unittests")]
pub type __Cr_optional_function_fn_bfe17 = __Cr_optional_695cf<
    __Cr_function_703b7<*mut vector_vector_DriverActionSpec, *const __policy_storage>,
    __Cr___optional_move_base_function_fn_0_61f0d,
>;

#[cfg(feature = "unittests")]
pub type __Cr_optional_function_fn_4b1fc = __Cr_optional_695cf<
    __Cr_function_703b7<*mut vector_vector_EdgeSpec, *const __policy_storage>,
    __Cr___optional_move_base_function_fn_0_4254d,
>;

#[cfg(feature = "unittests")]
pub type __Cr_optional_function_fn_cc838 = __Cr_optional_695cf<
    __Cr_function_703b7<*mut vector_vector_SourceModuleSpec, *const __policy_storage>,
    __Cr___optional_move_base_function_fn_0_8f57a,
>;

#[cfg(feature = "unittests")]
pub type __Cr_optional_function_fn_b643f = __Cr_optional_695cf<
    __Cr_function_703b7<*mut vector_vector_StmtSpec, *const __policy_storage>,
    __Cr___optional_move_base_function_fn_0_daac4,
>;

#[cfg(feature = "unittests")]
pub type __Cr_optional_function_fn_968e4 = __Cr_optional_695cf<
    __Cr_function_703b7<*mut vector_vector_FuzzBinopOp, *const __policy_storage>,
    __Cr___optional_move_base_function_fn_0_c7c1e,
>;

#[cfg(feature = "unittests")]
pub type __Cr_optional_function_fn_2e6a5 = __Cr_optional_695cf<
    __Cr_function_703b7<*mut vector_vector_FieldType, *const __policy_storage>,
    __Cr___optional_move_base_function_fn_0_3b50f,
>;

#[cfg(feature = "unittests")]
pub type __Cr_optional_function_fn_c97fa = __Cr_optional_695cf<
    __Cr_function_703b7<*mut vector_vector_Module, *const __policy_storage>,
    __Cr___optional_move_base_function_fn_0_5dff5,
>;

#[cfg(feature = "unittests")]
pub type __Cr_optional_function_fn_4377c = __Cr_optional_695cf<
    __Cr_function_703b7<*mut vector_vector_RecursionGroup, *const __policy_storage>,
    __Cr___optional_move_base_function_fn_0_02ecb,
>;

#[cfg(feature = "unittests")]
pub type __Cr_optional_function_fn_50f3d = __Cr_optional_695cf<
    __Cr_function_703b7<*mut vector_vector_SubType, *const __policy_storage>,
    __Cr___optional_move_base_function_fn_0_af260,
>;

#[cfg(feature = "unittests")]
pub type __Cr_optional_function_fn_d5dcc = __Cr_optional_695cf<
    __Cr_function_703b7<*mut vector_vector_ValType, *const __policy_storage>,
    __Cr___optional_move_base_function_fn_0_5ce75,
>;

#[cfg(feature = "torque_base")]
pub type __Cr_optional_function_fn_dc3e4 = __Cr_optional_695cf<
    __Cr_function_703b7<*mut LocationReference, *const __policy_storage>,
    __Cr___optional_move_base_function_fn_0_70ab8,
>;

#[cfg(feature = "v8")]
pub type __Cr_optional_function_fn_e5b47 = __Cr_optional_695cf<
    __Cr_function_703b7<*const __policy_storage, *mut Node>,
    __Cr___optional_move_base_function_fn_0_8ffec,
>;

impl<T: Copy>
    __Cr_optional_695cf<
        __Cr_list_f801f<T, allocator<T>>,
        __Cr___optional_move_base_b371d<
            __Cr_list_f801f<T, allocator<T>>,
            __Cr___optional_destruct_base_85709<__Cr_list_f801f<T, allocator<T>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn __Cr_dtor_7e94d(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<
            __Cr_list_f801f<T, allocator<T>>,
            __Cr___optional_move_base_b371d<
                __Cr_list_f801f<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_list_f801f<T, allocator<T>>>,
            >,
        >::__Cr_dtor_f0677(
            this as *mut __Cr___optional_move_assign_base_a32dd<
                __Cr_list_f801f<T, allocator<T>>,
                __Cr___optional_move_base_b371d<
                    __Cr_list_f801f<T, allocator<T>>,
                    __Cr___optional_destruct_base_85709<__Cr_list_f801f<T, allocator<T>>>,
                >,
            >,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_389_48c77(this: *mut Self, __v: *mut __Cr_list_f801f<T, allocator<T>>) {
        __Cr___optional_move_assign_base_a32dd::<
            __Cr_list_f801f<T, allocator<T>>,
            __Cr___optional_move_base_b371d<
                __Cr_list_f801f<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_list_f801f<T, allocator<T>>>,
            >,
        >::__Cr_ctor_in_place_t_T_3a49d(
            this as *mut __Cr___optional_move_assign_base_a32dd<
                __Cr_list_f801f<T, allocator<T>>,
                __Cr___optional_move_base_b371d<
                    __Cr_list_f801f<T, allocator<T>>,
                    __Cr___optional_destruct_base_85709<__Cr_list_f801f<T, allocator<T>>>,
                >,
            >,
            in_place,
            __v,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_ctor_T_389_4cb6b(this: *mut Self, __v: *mut __Cr_list_f801f<T, allocator<T>>)
    where
        __allocation_guard<allocator<__list_node<T>>, __list_node<T>>: rt::Destroy,
    {
        __Cr___optional_move_assign_base_a32dd::<
            __Cr_list_f801f<T, allocator<T>>,
            __Cr___optional_move_base_b371d<
                __Cr_list_f801f<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_list_f801f<T, allocator<T>>>,
            >,
        >::__Cr_ctor_in_place_t_T_b8329(
            this as *mut __Cr___optional_move_assign_base_a32dd<
                __Cr_list_f801f<T, allocator<T>>,
                __Cr___optional_move_base_b371d<
                    __Cr_list_f801f<T, allocator<T>>,
                    __Cr___optional_destruct_base_85709<__Cr_list_f801f<T, allocator<T>>>,
                >,
            >,
            in_place,
            __v,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_ctor_T_389_caec9(this: *mut Self, __v: *mut __Cr_list_f801f<T, allocator<T>>)
    where
        __allocation_guard<allocator<__list_node<T>>, __list_node<T>>: rt::Destroy,
    {
        __Cr___optional_move_assign_base_a32dd::<
            __Cr_list_f801f<T, allocator<T>>,
            __Cr___optional_move_base_b371d<
                __Cr_list_f801f<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_list_f801f<T, allocator<T>>>,
            >,
        >::__Cr_ctor_in_place_t_T_b2075(
            this as *mut __Cr___optional_move_assign_base_a32dd<
                __Cr_list_f801f<T, allocator<T>>,
                __Cr___optional_move_base_b371d<
                    __Cr_list_f801f<T, allocator<T>>,
                    __Cr___optional_destruct_base_85709<__Cr_list_f801f<T, allocator<T>>>,
                >,
            >,
            in_place,
            __v,
        );
    }

    #[inline]
    pub unsafe fn __Cr_emplace_T_467_b5597(
        this: *mut Self,
        __args: *mut __Cr_list_f801f<T, allocator<T>>,
    ) -> *mut __Cr_list_f801f<T, allocator<T>> {
        __Cr___optional_destruct_base_85709::<__Cr_list_f801f<T, allocator<T>>>::__Cr_reset_72e67(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base::<
            __Cr_list_f801f<T, allocator<T>>,
            __Cr___optional_destruct_base_85709<__Cr_list_f801f<T, allocator<T>>>,
        >::__Cr___construct_T_163_d8813(&raw mut (*this).base.base.base.base.base, __args);
        __optional_storage_base::<
            __Cr_list_f801f<T, allocator<T>>,
            __Cr___optional_destruct_base_85709<__Cr_list_f801f<T, allocator<T>>>,
        >::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

pub type optional_pair_i32_i32 = __Cr_optional_695cf<pair<i32, i32>, __optional_move_base_pair_i32_i32_1>;

pub type optional_pair_u32_u32 = __Cr_optional_695cf<pair<u32, u32>, __optional_move_base_pair_u32_u32_1>;

pub type optional_pair_usize_usize = __Cr_optional_695cf<pair<usize, usize>, __optional_move_base_pair_usize_usize_1>;

#[cfg(feature = "v8")]
pub type optional_209d = __Cr_optional_695cf<pair<MaybeObjectHandle, MaybeObjectHandle>, __optional_move_base_4196>;

#[cfg(feature = "v8")]
pub type optional_43c3 = __Cr_optional_695cf<
    pair<ThreadIsolation_JitPageReference, ThreadIsolation_JitPageReference>,
    __optional_move_base_f124,
>;

#[cfg(feature = "v8")]
pub type optional_pair_ContextRef_usize =
    __Cr_optional_695cf<pair<ContextRef, usize>, __optional_move_base_pair_ContextRef_usize_1>;

#[cfg(feature = "v8")]
pub type optional_pair_Node_ptr_u32 =
    __Cr_optional_695cf<pair<*mut Node, u32>, __optional_move_base_pair_Node_ptr_u32_1>;

#[cfg(feature = "v8")]
pub type optional_pair_Node_ptr_usize =
    __Cr_optional_695cf<pair<*mut Node, usize>, __optional_move_base_pair_Node_ptr_usize_1>;

#[cfg(feature = "v8")]
pub type optional_pair_UseInterval_UseInterval =
    __Cr_optional_695cf<pair<UseInterval, UseInterval>, __optional_move_base_pair_UseInterval_UseInterval_1>;

#[cfg(feature = "v8")]
pub type optional_pair_ModuleTypeIndex_u32 =
    __Cr_optional_695cf<pair<ModuleTypeIndex, u32>, __optional_move_base_pair_ModuleTypeIndex_u32_1>;

#[cfg(feature = "v8")]
pub type optional_shared_ptr_WasmWrapperHandle = __Cr_optional_695cf<
    shared_ptr<WasmWrapperHandle, *mut WasmWrapperHandle>,
    __optional_move_base_shared_ptr_WasmWrapperHandle_0,
>;

impl rt::Destroy for __Cr_optional_695cf<string, __optional_move_base_string_0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<string, __optional_move_base_string_0>) {
        __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_dtor_32709(this)
    }
}

impl __Cr_optional_695cf<string, __optional_move_base_string_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_32709(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<string, __optional_move_base_string_0>::__Cr_dtor_76160(
            this as *mut __Cr___optional_move_assign_base_a32dd<string, __optional_move_base_string_0>,
        );
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_optional_string_ref_da719(this: *mut Self, p1: *mut Self) -> *mut Self {
        __Cr___optional_move_assign_base_a32dd::<string, __optional_move_base_string_0>::__Cr_op_assign___optional_move_assign_base_string_0_ref_657db(this as *mut __Cr___optional_move_assign_base_a32dd<string, __optional_move_base_string_0>, p1 as *mut __Cr___optional_move_assign_base_a32dd<string, __optional_move_base_string_0>);
        this
    }
}

pub type optional_string_view = __Cr_optional_15d95<basic_string_view<i8, char_traits_i8>>;

pub type optional_tuple_bool = __Cr_optional_695cf<__Cr_tuple_39ed7<bool>, __optional_move_base_tuple_bool_1>;

pub type optional_tuple_i8 = __Cr_optional_695cf<__Cr_tuple_39ed7<i8>, __optional_move_base_tuple_i8_1>;

pub type optional_tuple_f64 = __Cr_optional_695cf<__Cr_tuple_39ed7<f64>, __optional_move_base_tuple_f64_1>;

#[cfg(feature = "unittests")]
pub type optional_tuple_CopyableAny_CopyableAny = __Cr_optional_695cf<
    __Cr_tuple_273e7<CopyableAny, CopyableAny, __tuple_impl_d752>,
    __optional_move_base_tuple_CopyableAny_CopyableAny_0,
>;

#[cfg(feature = "unittests")]
pub type optional_tuple_CopyableAny =
    __Cr_optional_695cf<__Cr_tuple_39ed7<CopyableAny>, __optional_move_base_tuple_CopyableAny_0>;

pub type optional_tuple_ElementOfImplCorpusType =
    __Cr_optional_695cf<__Cr_tuple_39ed7<usize>, __optional_move_base_tuple_ElementOfImplCorpusType_1>;

pub type optional_tuple_i32 = __Cr_optional_695cf<__Cr_tuple_39ed7<i32>, __optional_move_base_tuple_i32_1>;

#[cfg(feature = "unittests")]
pub type optional_tuple_list_CopyableAny =
    __Cr_optional_695cf<__Cr_tuple_39ed7<list_CopyableAny>, __optional_move_base_tuple_list_CopyableAny_0>;

#[cfg(feature = "unittests")]
pub type optional_720b =
    __Cr_optional_695cf<__Cr_tuple_39ed7<list_tuple_string_CopyableAny>, __optional_move_base_6d39>;

#[cfg(feature = "unittests")]
pub type optional_2a9b = __Cr_optional_695cf<__Cr_tuple_39ed7<list_c801>, __optional_move_base_6426>;

#[cfg(feature = "unittests")]
pub type optional_c6bf = __Cr_optional_695cf<__Cr_tuple_39ed7<list_24c3>, __optional_move_base_dc08>;

pub type optional_tuple_string = __Cr_optional_695cf<__Cr_tuple_39ed7<string>, __optional_move_base_tuple_string_0>;

#[cfg(feature = "unittests")]
pub type optional_tuple_tuple_CopyableAny = __Cr_optional_695cf<
    __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
    __optional_move_base_tuple_tuple_CopyableAny_0,
>;

pub type optional_581d = __Cr_optional_695cf<__Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>, __optional_move_base_4878>;

#[cfg(feature = "unittests")]
pub type optional_59f0 = __Cr_optional_695cf<__Cr_tuple_39ed7<tuple_fff1>, __optional_move_base_1f8a>;

#[cfg(feature = "unittests")]
pub type optional_de5d = __Cr_optional_695cf<__Cr_tuple_39ed7<tuple_f893>, __optional_move_base_d340>;

#[cfg(feature = "unittests")]
pub type optional_f4fa =
    __Cr_optional_695cf<__Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>, __optional_move_base_8890>;

#[cfg(feature = "unittests")]
pub type optional_a48c = __Cr_optional_695cf<__Cr_tuple_39ed7<variant_09ab>, __optional_move_base_b92c>;

#[cfg(feature = "unittests")]
pub type optional_tuple_variant_Flag_Flag =
    __Cr_optional_695cf<__Cr_tuple_39ed7<variant_ExitCodeT_SignalT>, __optional_move_base_tuple_variant_Flag_Flag_1>;

#[cfg(feature = "unittests")]
pub type optional_tuple_u8_ElementOfImplCorpusType =
    __Cr_optional_695cf<__Cr_tuple_273e7<u8, ElementOfImplCorpusType, __tuple_impl_2842>, __optional_move_base_a7a2>;

pub type optional_tuple_u32 = __Cr_optional_695cf<__Cr_tuple_39ed7<u32>, __optional_move_base_tuple_u32_1>;

#[cfg(feature = "v8")]
pub type optional_tuple_V_Map = __Cr_optional_695cf<__Cr_tuple_39ed7<V<Map>>, __optional_move_base_tuple_V_Map_1>;

#[cfg(feature = "unittests")]
pub type optional_a58a =
    __Cr_optional_15d95<__Cr_variant_38731<ElementOfImplCorpusType, i32, __union_0_0_ElementOfImplCorpusType_i32>>;

impl<T: Copy>
    __Cr_optional_695cf<
        __Cr_vector_a38e9<T, allocator<T>>,
        __Cr___optional_move_base_b371d<
            __Cr_vector_a38e9<T, allocator<T>>,
            __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn __Cr_dtor_79b1d(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<
            __Cr_vector_a38e9<T, allocator<T>>,
            __Cr___optional_move_base_b371d<
                __Cr_vector_a38e9<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
            >,
        >::__Cr_dtor_5dd65(
            this as *mut __Cr___optional_move_assign_base_a32dd<
                __Cr_vector_a38e9<T, allocator<T>>,
                __Cr___optional_move_base_b371d<
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
                >,
            >,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_baffd(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<
            __Cr_vector_a38e9<T, allocator<T>>,
            __Cr___optional_move_base_b371d<
                __Cr_vector_a38e9<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
            >,
        >::__Cr_dtor_8c2b1(
            this as *mut __Cr___optional_move_assign_base_a32dd<
                __Cr_vector_a38e9<T, allocator<T>>,
                __Cr___optional_move_base_b371d<
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
                >,
            >,
        );
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __Cr_ctor_T_bdea5(this: *mut Self, p1: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<
            __Cr_vector_a38e9<T, allocator<T>>,
            __Cr___optional_move_base_b371d<
                __Cr_vector_a38e9<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
            >,
        >::__Cr_ctor_T_4eddf(
            this as *mut __Cr___optional_move_assign_base_a32dd<
                __Cr_vector_a38e9<T, allocator<T>>,
                __Cr___optional_move_base_b371d<
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
                >,
            >,
            p1 as *mut __Cr___optional_move_assign_base_a32dd<
                __Cr_vector_a38e9<T, allocator<T>>,
                __Cr___optional_move_base_b371d<
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
                >,
            >,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_c768d(this: *mut Self, p1: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<
            __Cr_vector_a38e9<T, allocator<T>>,
            __Cr___optional_move_base_b371d<
                __Cr_vector_a38e9<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
            >,
        >::__Cr_ctor_T_d689b(
            this as *mut __Cr___optional_move_assign_base_a32dd<
                __Cr_vector_a38e9<T, allocator<T>>,
                __Cr___optional_move_base_b371d<
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
                >,
            >,
            p1 as *mut __Cr___optional_move_assign_base_a32dd<
                __Cr_vector_a38e9<T, allocator<T>>,
                __Cr___optional_move_base_b371d<
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
                >,
            >,
        );
    }

    #[inline]
    pub unsafe fn __Cr_new_T_389_1142f(__v: *mut __Cr_vector_a38e9<T, allocator<T>>) -> Self {
        Self {
            base: __Cr___optional_move_assign_base_a32dd::<
                __Cr_vector_a38e9<T, allocator<T>>,
                __Cr___optional_move_base_b371d<
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
                >,
            >::__Cr_new_in_place_t_T_3b22f(in_place, __v),
            _of: std::marker::PhantomData,
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_ctor_T_389_dab4d(this: *mut Self, __v: *mut __Cr_vector_a38e9<T, allocator<T>>)
    where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        __Cr___optional_move_assign_base_a32dd::<
            __Cr_vector_a38e9<T, allocator<T>>,
            __Cr___optional_move_base_b371d<
                __Cr_vector_a38e9<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
            >,
        >::__Cr_ctor_in_place_t_T_2ec0f(
            this as *mut __Cr___optional_move_assign_base_a32dd<
                __Cr_vector_a38e9<T, allocator<T>>,
                __Cr___optional_move_base_b371d<
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
                >,
            >,
            in_place,
            __v,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_ctor_T_389_21b91(this: *mut Self, __v: *const __Cr_vector_a38e9<T, allocator<T>>)
    where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        __Cr___optional_move_assign_base_a32dd::<
            __Cr_vector_a38e9<T, allocator<T>>,
            __Cr___optional_move_base_b371d<
                __Cr_vector_a38e9<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
            >,
        >::__Cr_ctor_in_place_t_T_a2d67(
            this as *mut __Cr___optional_move_assign_base_a32dd<
                __Cr_vector_a38e9<T, allocator<T>>,
                __Cr___optional_move_base_b371d<
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
                >,
            >,
            in_place,
            __v,
        );
    }

    #[inline]
    pub unsafe fn __Cr_emplace_T_467_3a32d(
        this: *mut Self,
        __args: *mut __Cr_vector_a38e9<T, allocator<T>>,
    ) -> *mut __Cr_vector_a38e9<T, allocator<T>> {
        __Cr___optional_destruct_base_85709::<__Cr_vector_a38e9<T, allocator<T>>>::__Cr_reset_54809(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base::<
            __Cr_vector_a38e9<T, allocator<T>>,
            __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
        >::__Cr___construct_T_163_71b0b(&raw mut (*this).base.base.base.base.base, __args);
        __optional_storage_base::<
            __Cr_vector_a38e9<T, allocator<T>>,
            __Cr___optional_destruct_base_85709<__Cr_vector_a38e9<T, allocator<T>>>,
        >::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

#[cfg(feature = "v8")]
pub type optional_weak_ptr_NativeModule =
    __Cr_optional_695cf<weak_ptr<NativeModule>, __optional_move_base_weak_ptr_NativeModule_0>;

pub type optional_Flags_Flag_u32 = __Cr_optional_15d95<Flags<u32, u32>>;

pub type optional_Flags = __Cr_optional_15d95<Flags<i32, i32>>;

pub type optional_MutexGuard = __Cr_optional_695cf<LockGuard<Mutex>, __optional_move_base_MutexGuard_0>;

pub type optional_RecursiveMutexGuard =
    __Cr_optional_695cf<LockGuard<RecursiveMutex>, __optional_move_base_RecursiveMutexGuard_0>;

#[cfg(feature = "v8")]
pub type optional_JSDispatchHandle = __Cr_optional_15d95<StrongAlias<JSDispatchHandleAliasTag, u32>>;

#[cfg(feature = "v8")]
pub type optional_ResizableFlag = __Cr_optional_15d95<StrongAlias<ResizableFlagTag, bool>>;

#[cfg(feature = "shell")]
pub type optional_UniqueArray_i8 = __Cr_optional_695cf<UniqueArray<i8, *mut i8>, __optional_move_base_UniqueArray_i8_0>;

#[cfg(feature = "unittests")]
pub type optional_Ptr = __Cr_optional_695cf<CppGCManaged_Ptr<NativeModule>, __optional_move_base_Ptr_0>;

impl<_Tp: Copy>
    __Cr_optional_695cf<_Tp, __Cr___optional_move_base_b371d<_Tp, __Cr___optional_destruct_base_85709<_Tp>>>
{
    #[inline]
    pub unsafe fn __Cr_dtor_c5995(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<
            _Tp,
            __Cr___optional_move_base_b371d<_Tp, __Cr___optional_destruct_base_85709<_Tp>>,
        >::__Cr_dtor_e6af1(
            this as *mut __Cr___optional_move_assign_base_a32dd<
                _Tp,
                __Cr___optional_move_base_b371d<_Tp, __Cr___optional_destruct_base_85709<_Tp>>,
            >,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<
            _Tp,
            __Cr___optional_move_base_b371d<_Tp, __Cr___optional_destruct_base_85709<_Tp>>,
        >::ctor(
            this as *mut __Cr___optional_move_assign_base_a32dd<
                _Tp,
                __Cr___optional_move_base_b371d<_Tp, __Cr___optional_destruct_base_85709<_Tp>>,
            >,
        );
    }

    #[inline]
    pub unsafe fn __Cr_new_5e35f() -> Self {
        Self {
            base: __Cr___optional_move_assign_base_a32dd::<
                _Tp,
                __Cr___optional_move_base_b371d<_Tp, __Cr___optional_destruct_base_85709<_Tp>>,
            >::__Cr_new_8f587(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_nullopt_t_77985(p1: nullopt_t) -> Self {
        Self {
            base: __Cr___optional_move_assign_base_a32dd::<
                _Tp,
                __Cr___optional_move_base_b371d<_Tp, __Cr___optional_destruct_base_85709<_Tp>>,
            >::__Cr_new_8f587(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor_nullopt_t(this: *mut Self, p1: nullopt_t) {
        __Cr___optional_move_assign_base_a32dd::<
            _Tp,
            __Cr___optional_move_base_b371d<_Tp, __Cr___optional_destruct_base_85709<_Tp>>,
        >::ctor(
            this as *mut __Cr___optional_move_assign_base_a32dd<
                _Tp,
                __Cr___optional_move_base_b371d<_Tp, __Cr___optional_destruct_base_85709<_Tp>>,
            >,
        );
    }

    /// [optional.observe]
    #[inline]
    pub unsafe fn __Cr_op_deref_const_09ebd(this: *const Self) -> *const _Tp {
        rt::check!(__optional_storage_base::<_Tp, __Cr___optional_destruct_base_85709<_Tp>>::__Cr_has_value_const_c7ad7(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:499: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_85709<_Tp>>::__Cr___get_const_24041(
            &raw const (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn __Cr_op_deref_const_88cb7(this: *const Self) -> *const _Tp {
        rt::check!(__optional_storage_base::<_Tp, __Cr___optional_destruct_base_85709<_Tp>>::__Cr_has_value_const_c7ad7(this as *const __optional_storage_base<_Tp, __Cr___optional_destruct_base_85709<_Tp>>), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:499: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_85709<_Tp>>::__Cr___get_const_24041(
            this as *const __optional_storage_base<_Tp, __Cr___optional_destruct_base_85709<_Tp>>,
        )
    }

    #[inline]
    pub unsafe fn __Cr_op_deref_3969b(this: *mut Self) -> *mut _Tp {
        rt::check!(__optional_storage_base::<_Tp, __Cr___optional_destruct_base_85709<_Tp>>::__Cr_has_value_const_c7ad7(this as *const __optional_storage_base<_Tp, __Cr___optional_destruct_base_85709<_Tp>>), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_85709<_Tp>>::__Cr___get_724cd(
            this as *mut __optional_storage_base<_Tp, __Cr___optional_destruct_base_85709<_Tp>>,
        )
    }

    #[inline]
    pub unsafe fn __Cr_op_deref_6c06b(this: *mut Self) -> *mut _Tp {
        rt::check!(__optional_storage_base::<_Tp, __Cr___optional_destruct_base_85709<_Tp>>::__Cr_has_value_const_c7ad7(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_85709<_Tp>>::__Cr___get_724cd(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn __Cr_op_deref_a3bed(this: *mut Self) -> *mut _Tp {
        rt::check!(__optional_storage_base::<_Tp, __Cr___optional_destruct_base_85709<_Tp>>::__Cr_has_value_const_c7ad7(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:509: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_85709<_Tp>>::__Cr___get_724cd(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn __Cr_op_deref_1fa05(this: *mut Self) -> *mut _Tp {
        rt::check!(__optional_storage_base::<_Tp, __Cr___optional_destruct_base_85709<_Tp>>::__Cr_has_value_const_c7ad7(this as *const __optional_storage_base<_Tp, __Cr___optional_destruct_base_85709<_Tp>>), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:509: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_85709<_Tp>>::__Cr___get_724cd(
            this as *mut __optional_storage_base<_Tp, __Cr___optional_destruct_base_85709<_Tp>>,
        )
    }

    #[inline]
    pub unsafe fn __Cr_op_arrow_const_f305d(this: *const Self) -> *const _Tp {
        rt::check!(__optional_storage_base::<_Tp, __Cr___optional_destruct_base_85709<_Tp>>::__Cr_has_value_const_c7ad7(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:518: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_85709<_Tp>>::__Cr___get_const_24041(
            &raw const (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn __Cr_op_arrow_const_70623(this: *const Self) -> *const _Tp {
        rt::check!(__optional_storage_base::<_Tp, __Cr___optional_destruct_base_85709<_Tp>>::__Cr_has_value_const_c7ad7(this as *const __optional_storage_base<_Tp, __Cr___optional_destruct_base_85709<_Tp>>), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:518: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_85709<_Tp>>::__Cr___get_const_24041(
            this as *const __optional_storage_base<_Tp, __Cr___optional_destruct_base_85709<_Tp>>,
        )
    }

    #[inline]
    pub unsafe fn __Cr_op_arrow_85e75(this: *mut Self) -> *mut _Tp {
        rt::check!(__optional_storage_base::<_Tp, __Cr___optional_destruct_base_85709<_Tp>>::__Cr_has_value_const_c7ad7(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:523: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_85709<_Tp>>::__Cr___get_724cd(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn __Cr_op_arrow_f3827(this: *mut Self) -> *mut _Tp {
        rt::check!(__optional_storage_base::<_Tp, __Cr___optional_destruct_base_85709<_Tp>>::__Cr_has_value_const_c7ad7(this as *const __optional_storage_base<_Tp, __Cr___optional_destruct_base_85709<_Tp>>), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:523: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_85709<_Tp>>::__Cr___get_724cd(
            this as *mut __optional_storage_base<_Tp, __Cr___optional_destruct_base_85709<_Tp>>,
        )
    }

    #[inline]
    pub unsafe fn __Cr_value_const_0d669(this: *const Self) -> *const _Tp {
        if !__optional_storage_base::<_Tp, __Cr___optional_destruct_base_85709<_Tp>>::__Cr_has_value_const_c7ad7(
            &raw const (*this).base.base.base.base.base,
        ) {
            __Cr___throw_bad_optional_access_57131();
        }
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_85709<_Tp>>::__Cr___get_const_24041(
            &raw const (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn __Cr_value_cdb01(this: *mut Self) -> *mut _Tp {
        if !__optional_storage_base::<_Tp, __Cr___optional_destruct_base_85709<_Tp>>::__Cr_has_value_const_c7ad7(
            &raw const (*this).base.base.base.base.base,
        ) {
            __Cr___throw_bad_optional_access_57131();
        }
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_85709<_Tp>>::__Cr___get_724cd(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn __Cr_value_cbd4b(this: *mut Self) -> *mut _Tp {
        if !__optional_storage_base::<_Tp, __Cr___optional_destruct_base_85709<_Tp>>::__Cr_has_value_const_c7ad7(
            this as *const __optional_storage_base<_Tp, __Cr___optional_destruct_base_85709<_Tp>>,
        ) {
            __Cr___throw_bad_optional_access_57131();
        }
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_85709<_Tp>>::__Cr___get_724cd(
            this as *mut __optional_storage_base<_Tp, __Cr___optional_destruct_base_85709<_Tp>>,
        )
    }

    #[inline]
    pub unsafe fn __Cr_value_afa9d(this: *mut Self) -> *mut _Tp {
        if !__optional_storage_base::<_Tp, __Cr___optional_destruct_base_85709<_Tp>>::__Cr_has_value_const_c7ad7(
            &raw const (*this).base.base.base.base.base,
        ) {
            __Cr___throw_bad_optional_access_57131();
        }
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_85709<_Tp>>::__Cr___get_724cd(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn __Cr_to_bool_const_a816d(this: *const Self) -> bool {
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_85709<_Tp>>::__Cr_has_value_const_c7ad7(
            this as *const __optional_storage_base<_Tp, __Cr___optional_destruct_base_85709<_Tp>>,
        )
    }

    #[inline]
    pub unsafe fn __Cr_to_bool_const_a5a8d(this: *const Self) -> bool {
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_85709<_Tp>>::__Cr_has_value_const_c7ad7(
            &raw const (*this).base.base.base.base.base,
        )
    }
}

#[cfg(feature = "testing")]
pub type optional_DirectHandleVector_JSFunction =
    __Cr_optional_695cf<DirectHandleVector<JSFunction>, __optional_move_base_DirectHandleVector_JSFunction_0>;

#[cfg(feature = "v8")]
pub type optional_FastJsonStringifier_u16 =
    __Cr_optional_695cf<FastJsonStringifier<u16>, __optional_move_base_FastJsonStringifier_u16_0>;

#[cfg(feature = "v8")]
pub type optional_WriteBarrierPromise = __Cr_optional_695cf<
    InstructionStream_WriteBarrierPromise,
    __Cr___optional_move_base_2a4f5<InstructionStream_WriteBarrierPromise, __optional_copy_base_WriteBarrierPromise_0>,
>;

#[cfg(feature = "v8")]
pub type __Cr_optional_BlockState_871df =
    __Cr_optional_695cf<ParserBase_BlockState<Parser>, __Cr___optional_move_base_BlockState_0_832b5>;

#[cfg(feature = "v8")]
impl<T: Copy>
    __Cr_optional_695cf<
        ParserBase_BlockState<T>,
        __Cr___optional_move_base_b371d<
            ParserBase_BlockState<T>,
            __Cr___optional_destruct_base_85709<ParserBase_BlockState<T>>,
        >,
    >
{
    #[inline]
    pub unsafe fn __Cr_dtor_f3155(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<
            ParserBase_BlockState<T>,
            __Cr___optional_move_base_b371d<
                ParserBase_BlockState<T>,
                __Cr___optional_destruct_base_85709<ParserBase_BlockState<T>>,
            >,
        >::__Cr_dtor_da327(
            this as *mut __Cr___optional_move_assign_base_a32dd<
                ParserBase_BlockState<T>,
                __Cr___optional_move_base_b371d<
                    ParserBase_BlockState<T>,
                    __Cr___optional_destruct_base_85709<ParserBase_BlockState<T>>,
                >,
            >,
        );
    }

    #[inline]
    pub unsafe fn emplace_Scope_ptr_ptr_ref(
        this: *mut Self,
        __args: *mut *mut *mut Scope,
        __args_2: *mut *mut Scope,
    ) -> *mut ParserBase_BlockState<T> {
        __Cr___optional_destruct_base_85709::<ParserBase_BlockState<T>>::__Cr_reset_c8bed(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base::<
            ParserBase_BlockState<T>,
            __Cr___optional_destruct_base_85709<ParserBase_BlockState<T>>,
        >::__construct_Scope_ptr_ptr_ref(&raw mut (*this).base.base.base.base.base, *__args, *__args_2);
        __optional_storage_base::<ParserBase_BlockState<T>, __Cr___optional_destruct_base_85709<ParserBase_BlockState<T>>>::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

#[cfg(feature = "v8")]
pub type __Cr_optional_BlockState_32e4b =
    __Cr_optional_695cf<ParserBase_BlockState<PreParser>, __Cr___optional_move_base_BlockState_0_ab803>;

#[cfg(feature = "v8")]
pub type optional_AllowHandleDereference = __Cr_optional_15d95<internal_PerThreadAssertScopeEmpty_b2a27<true, 4>>;

#[cfg(feature = "v8")]
pub type __Cr_optional_FreelistHead_95c3c =
    __Cr_optional_15d95<SegmentedTable_FreelistHead<CppHeapPointerTableEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type __Cr_optional_FreelistHead_47de7 =
    __Cr_optional_15d95<SegmentedTable_FreelistHead<ExternalPointerTableEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type __Cr_optional_FreelistHead_7a438 =
    __Cr_optional_15d95<SegmentedTable_FreelistHead<JSDispatchEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type __Cr_optional_FreelistHead_13bc8 =
    __Cr_optional_15d95<SegmentedTable_FreelistHead<TrustedPointerTableEntry, 67108864>>;

#[cfg(feature = "v8")]
pub type optional_Tagged_Code = __Cr_optional_15d95<internal_Tagged_c3d49<Code, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type optional_Tagged_ConsString = __Cr_optional_15d95<internal_Tagged_c3d49<ConsString, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type optional_Tagged_DebugInfo = __Cr_optional_15d95<internal_Tagged_c3d49<DebugInfo, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type optional_Tagged_GcSafeCode = __Cr_optional_15d95<internal_Tagged_c3d49<GcSafeCode, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type optional_Tagged_InstructionStream =
    __Cr_optional_15d95<internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type optional_Tagged_JSFunction = __Cr_optional_15d95<internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type optional_Tagged_NativeContext = __Cr_optional_15d95<internal_Tagged_c3d49<NativeContext, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type optional_Tagged_PropertyCell = __Cr_optional_15d95<internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type optional_Tagged_Script = __Cr_optional_15d95<internal_Tagged_c3d49<Script, Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type optional_cd02 = __Cr_optional_15d95<internal_Tagged_351e1<Union_Smi_b316, Tagged_Object>>;

#[cfg(feature = "v8")]
pub type optional_VMState_1 = __Cr_optional_695cf<VMState<1>, __optional_move_base_VMState_1_0>;

#[cfg(feature = "v8")]
impl<const N: u16>
    __Cr_optional_695cf<
        VMState<N>,
        __Cr___optional_move_base_b371d<VMState<N>, __Cr___optional_destruct_base_85709<VMState<N>>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_dtor_6dfd3(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<
            VMState<N>,
            __Cr___optional_move_base_b371d<VMState<N>, __Cr___optional_destruct_base_85709<VMState<N>>>,
        >::__Cr_dtor_64a53(
            this as *mut __Cr___optional_move_assign_base_a32dd<
                VMState<N>,
                __Cr___optional_move_base_b371d<VMState<N>, __Cr___optional_destruct_base_85709<VMState<N>>>,
            >,
        );
    }

    #[inline]
    pub unsafe fn __Cr_emplace_Isolate_ptr_ref_467_47113(
        this: *mut Self,
        __args: *mut *mut Isolate,
    ) -> *mut VMState<N> {
        __Cr___optional_destruct_base_85709::<VMState<N>>::__Cr_reset_6773f(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base::<VMState<N>, __Cr___optional_destruct_base_85709<VMState<N>>>::__Cr___construct_Isolate_ptr_ref_163_4e11f(&raw mut (*this).base.base.base.base.base, *__args);
        __optional_storage_base::<VMState<N>, __Cr___optional_destruct_base_85709<VMState<N>>>::__Cr___get_724cd(
            &raw mut (*this).base.base.base.base.base,
        )
    }
}

#[cfg(feature = "v8")]
pub type optional_VMState_9 = __Cr_optional_695cf<VMState<9>, __optional_move_base_VMState_9_0>;

#[cfg(feature = "v8")]
pub type optional_ZoneList_Vector_u8 =
    __Cr_optional_695cf<ZoneList<base_Vector_02473<u8>>, __optional_move_base_ZoneList_Vector_u8_0>;

#[cfg(feature = "v8")]
pub type optional_ZoneList_Vector_u16 =
    __Cr_optional_695cf<ZoneList<base_Vector_02473<u16>>, __optional_move_base_ZoneList_Vector_u16_0>;

#[cfg(feature = "v8")]
pub type optional_ZoneMap_i32_i32 =
    __Cr_optional_695cf<internal_ZoneMap_10317<i32, i32>, __optional_move_base_ZoneMap_i32_i32_0>;

#[cfg(feature = "v8")]
pub type optional_ZoneVector_u8 = __Cr_optional_695cf<ZoneVector<u8>, __optional_move_base_ZoneVector_u8_0>;

#[cfg(feature = "unittests")]
pub type optional_ZoneVector_CopyAssignable =
    __Cr_optional_695cf<ZoneVector<CopyAssignable>, __optional_move_base_ZoneVector_CopyAssignable_0>;

#[cfg(feature = "unittests")]
pub type optional_ZoneVector_MoveAssignable =
    __Cr_optional_695cf<ZoneVector<MoveAssignable>, __optional_move_base_ZoneVector_MoveAssignable_0>;

#[cfg(feature = "unittests")]
pub type optional_ZoneVector_NotAssignable =
    __Cr_optional_695cf<ZoneVector<NotAssignable>, __optional_move_base_ZoneVector_NotAssignable_0>;

#[cfg(feature = "unittests")]
pub type optional_ZoneVector_Trivial =
    __Cr_optional_695cf<ZoneVector<Trivial>, __optional_move_base_ZoneVector_Trivial_0>;

#[cfg(feature = "v8")]
pub type optional_ZoneVector_ZoneVector_bool =
    __Cr_optional_695cf<ZoneVector<ZoneVector<bool>>, __optional_move_base_ZoneVector_ZoneVector_bool_0>;

#[cfg(feature = "v8")]
pub type __Cr_optional_KnownCondition_99bd8 =
    __Cr_optional_15d95<BranchEliminationReducer_KnownCondition<EmitProjectionReducer<ValueNumberingReducer_dc90>>>;

#[cfg(feature = "v8")]
pub type __Cr_optional_KnownCondition_05f84 =
    __Cr_optional_15d95<BranchEliminationReducer_KnownCondition<EmitProjectionReducer<ValueNumberingReducer_eec5>>>;

#[cfg(feature = "v8")]
pub type __Cr_optional_KnownCondition_66e1f = __Cr_optional_15d95<
    BranchEliminationReducer_KnownCondition<turboshaft_LateLoadEliminationReducer_5058f<WasmCodeCoverageReducer_4963>>,
>;

#[cfg(feature = "unittests")]
pub type __Cr_optional_KnownCondition_332b2 = __Cr_optional_15d95<
    BranchEliminationReducer_KnownCondition<MachineOptimizationReducer<EmitProjectionReducer_2ea3>>,
>;

#[cfg(feature = "v8")]
pub type optional_d7a1 = __Cr_optional_695cf<CatchScopeImpl<Assembler_ee4f>, __optional_move_base_6cae>;

#[cfg(feature = "v8")]
pub type optional_8909 = __Cr_optional_695cf<CatchScopeImpl<Assembler_GraphVisitor_18f2>, __optional_move_base_aeba>;

#[cfg(feature = "v8")]
pub type optional_0d0b = __Cr_optional_695cf<CatchScopeImpl<Assembler_GraphVisitor_a18e>, __optional_move_base_9bb3>;

#[cfg(feature = "unittests")]
pub type optional_9d66 = __Cr_optional_695cf<CatchScopeImpl<Assembler_GraphVisitor_edd0>, __optional_move_base_ef49>;

#[cfg(feature = "unittests")]
pub type optional_3bdb = __Cr_optional_695cf<CatchScopeImpl<Assembler_GraphVisitor_d67f>, __optional_move_base_9708>;

#[cfg(feature = "v8")]
pub type optional_8ffe = __Cr_optional_695cf<CatchScopeImpl<Assembler_GraphVisitor_81c9>, __optional_move_base_d24b>;

#[cfg(feature = "unittests")]
pub type optional_e311 = __Cr_optional_695cf<CatchScopeImpl<Assembler_GraphVisitor_1320>, __optional_move_base_ce21>;

#[cfg(feature = "unittests")]
pub type optional_5e01 = __Cr_optional_695cf<CatchScopeImpl<Assembler_GraphVisitor_7f3a>, __optional_move_base_5184>;

#[cfg(feature = "v8")]
pub type optional_7c18 = __Cr_optional_695cf<CatchScopeImpl<Assembler_GraphVisitor_83cf>, __optional_move_base_029f>;

#[cfg(feature = "unittests")]
pub type optional_d6a1 = __Cr_optional_695cf<CatchScopeImpl<Assembler_GraphVisitor_f472>, __optional_move_base_d134>;

#[cfg(feature = "v8")]
pub type optional_381f = __Cr_optional_695cf<CatchScopeImpl<Assembler_GraphVisitor_0103>, __optional_move_base_14d8>;

#[cfg(feature = "v8")]
pub type optional_00e0 = __Cr_optional_695cf<CatchScopeImpl<Assembler_GraphVisitor_ba3d>, __optional_move_base_5175>;

#[cfg(feature = "v8")]
pub type optional_77dc = __Cr_optional_695cf<CatchScopeImpl<Assembler_GraphVisitor_23d7>, __optional_move_base_8d79>;

#[cfg(feature = "unittests")]
pub type optional_a01f = __Cr_optional_695cf<CatchScopeImpl<Assembler_GraphVisitor_accf>, __optional_move_base_d23c>;

#[cfg(feature = "v8")]
pub type optional_985c = __Cr_optional_695cf<CatchScopeImpl<Assembler_GraphVisitor_e513>, __optional_move_base_ac87>;

#[cfg(feature = "unittests")]
pub type optional_62c6 = __Cr_optional_695cf<CatchScopeImpl<Assembler_GraphVisitor_fe30>, __optional_move_base_ed0a>;

#[cfg(feature = "v8")]
pub type optional_4703 = __Cr_optional_695cf<CatchScopeImpl<Assembler_GraphVisitor_8128>, __optional_move_base_149f>;

#[cfg(feature = "v8")]
pub type optional_252e = __Cr_optional_695cf<CatchScopeImpl<Assembler_GraphVisitor_9720>, __optional_move_base_3427>;

#[cfg(feature = "unittests")]
pub type optional_ef67 =
    __Cr_optional_695cf<CatchScopeImpl<Assembler_GraphVisitor_LoopPeelingReducer>, __optional_move_base_450b>;

#[cfg(feature = "v8")]
pub type optional_19b0 = __Cr_optional_695cf<CatchScopeImpl<Assembler_GraphVisitor_0a00>, __optional_move_base_cfdb>;

#[cfg(feature = "v8")]
pub type optional_2183 = __Cr_optional_695cf<CatchScopeImpl<Assembler_GraphVisitor_5b86>, __optional_move_base_22f9>;

#[cfg(feature = "unittests")]
pub type optional_cdad = __Cr_optional_695cf<CatchScopeImpl<Assembler_GraphVisitor_04bb>, __optional_move_base_a36b>;

#[cfg(feature = "v8")]
pub type optional_e447 = __Cr_optional_695cf<CatchScopeImpl<Assembler_GraphVisitor_9ab6>, __optional_move_base_97a3>;

#[cfg(feature = "v8")]
pub type optional_d5d3 = __Cr_optional_695cf<CatchScopeImpl<Assembler_GraphVisitor_1865>, __optional_move_base_a5e4>;

#[cfg(feature = "v8")]
pub type optional_5b5c = __Cr_optional_695cf<CatchScopeImpl<Assembler_GraphVisitor_7bc5>, __optional_move_base_f210>;

#[cfg(feature = "unittests")]
pub type optional_4b5b = __Cr_optional_695cf<CatchScopeImpl<Assembler_GraphVisitor_01e4>, __optional_move_base_033c>;

#[cfg(feature = "v8")]
pub type optional_7ba1 = __Cr_optional_695cf<CatchScopeImpl<Assembler_GraphVisitor_46d9>, __optional_move_base_f744>;

#[cfg(feature = "unittests")]
pub type optional_74a2 = __Cr_optional_695cf<CatchScopeImpl<Assembler_GraphVisitor_4f84>, __optional_move_base_e83e>;

#[cfg(feature = "unittests")]
pub type optional_724d = __Cr_optional_695cf<CatchScopeImpl<Assembler_GraphVisitor_79d5>, __optional_move_base_47c2>;

#[cfg(feature = "v8")]
pub type optional_183a = __Cr_optional_695cf<CatchScopeImpl<Assembler_GraphVisitor_c1bf>, __optional_move_base_4e1f>;

#[cfg(feature = "unittests")]
pub type optional_4a45 = __Cr_optional_695cf<CatchScopeImpl<Assembler_GraphVisitor_f4d1>, __optional_move_base_05eb>;

#[cfg(feature = "v8")]
pub type optional_b1c9 = __Cr_optional_695cf<CatchScopeImpl<Assembler_GraphVisitor_242c>, __optional_move_base_5fd5>;

#[cfg(feature = "v8")]
pub type optional_d4e0 = __Cr_optional_695cf<CatchScopeImpl<Assembler_GraphVisitor_a13d>, __optional_move_base_ae27>;

#[cfg(feature = "unittests")]
pub type optional_b87e = __Cr_optional_695cf<CatchScopeImpl<Assembler_GraphVisitor_d259>, __optional_move_base_4ef6>;

#[cfg(feature = "v8")]
pub type optional_24a9 = __Cr_optional_695cf<CatchScopeImpl<Assembler_GraphVisitor_c47c>, __optional_move_base_651b>;

#[cfg(feature = "v8")]
pub type optional_bbc4 = __Cr_optional_695cf<CatchScopeImpl<Assembler_GraphVisitor_bef9>, __optional_move_base_1201>;

#[cfg(feature = "v8")]
pub type optional_88a9 =
    __Cr_optional_695cf<CatchScopeImpl<Assembler_GraphVisitor_WasmRevecReducer>, __optional_move_base_4a47>;

#[cfg(feature = "v8")]
pub type optional_2af2 =
    __Cr_optional_695cf<CatchScopeImpl<Assembler_GraphVisitor_WasmShuffleReducer>, __optional_move_base_1efc>;

#[cfg(feature = "v8")]
pub type optional_4202 = __Cr_optional_695cf<CatchScopeImpl<Assembler_GraphVisitor>, __optional_move_base_e5b8>;

#[cfg(feature = "v8")]
pub type optional_54ef =
    __Cr_optional_695cf<CatchScopeImpl<Assembler_ReschedulingReducer_GraphVisitor>, __optional_move_base_f360>;

#[cfg(feature = "v8")]
pub type optional_7f49 = __Cr_optional_695cf<CatchScopeImpl<Assembler_9a5c>, __optional_move_base_d46b>;

#[cfg(feature = "v8")]
pub type __Cr_optional_Snapshot_1e592 = __Cr_optional_15d95<SnapshotTable_Snapshot<OpIndex, VariableData>>;

#[cfg(feature = "v8")]
pub type __Cr_optional_Snapshot_e77b4 =
    __Cr_optional_15d95<SnapshotTable_Snapshot<StoreObservability, MaybeRedundantStoresKeyData>>;

#[cfg(feature = "v8")]
pub type __Cr_optional_Snapshot_bb3db = __Cr_optional_15d95<SnapshotTable_Snapshot<Type, NoKeyData>>;

#[cfg(feature = "v8")]
pub type __Cr_optional_Variable_574c0 = __Cr_optional_15d95<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
>;

#[cfg(feature = "v8")]
pub type optional_V_Word32 = __Cr_optional_15d95<V<WordWithBits<32>>>;

#[cfg(feature = "v8")]
pub type optional_c414 = __Cr_optional_695cf<IgnoreListCursor<tuple_ValueNode_ptr_i32>, __optional_move_base_3118>;

#[cfg(feature = "v8")]
pub type __Cr_optional_PendingSplice_d79da = __Cr_optional_695cf<
    MaglevReducer_PendingSplice<MaglevGraphBuilder>,
    __Cr___optional_move_base_PendingSplice_0_670c9,
>;

#[cfg(feature = "v8")]
pub type __Cr_optional_PendingSplice_15152 = __Cr_optional_695cf<
    MaglevReducer_PendingSplice<MaglevGraphOptimizer>,
    __Cr___optional_move_base_PendingSplice_0_1318e,
>;

#[cfg(feature = "v8")]
pub type __Cr_optional_PendingSplice_74688 = __Cr_optional_695cf<
    MaglevReducer_PendingSplice<MaglevPhiRepresentationSelector>,
    __Cr___optional_move_base_PendingSplice_0_12106,
>;

#[cfg(feature = "v8")]
pub type __Cr_optional_PendingSplice_c2e8f = __Cr_optional_695cf<
    MaglevReducer_PendingSplice<MaglevRangeVerificationProcessor>,
    __Cr___optional_move_base_PendingSplice_0_8c5ac,
>;

#[cfg(feature = "v8")]
pub type __Cr_optional_PendingSplice_f61df = __Cr_optional_695cf<
    MaglevReducer_PendingSplice<RecomputeKnownNodeAspectsProcessor>,
    __Cr___optional_move_base_PendingSplice_0_a443e,
>;

#[cfg(feature = "v8")]
pub type __Cr_optional_PendingSplice_72327 = __Cr_optional_695cf<
    MaglevReducer_PendingSplice<TruncationProcessor>,
    __Cr___optional_move_base_PendingSplice_0_1a150,
>;

#[cfg(feature = "v8")]
pub type optional_MapInference_MaglevGraphBuilder =
    __Cr_optional_695cf<MapInference<MaglevGraphBuilder>, __optional_move_base_8d6d>;

#[cfg(feature = "v8")]
pub type optional_Label = __Cr_optional_695cf<
    SubgraphBase_Label<MaglevGraphBuilder_MaglevSubGraphBuilder, MaglevGraphBuilder>,
    __optional_move_base_Label_0,
>;

#[cfg(feature = "v8")]
pub type __Cr_optional_Variable_0b236 =
    __Cr_optional_15d95<SubgraphBase_Variable<MaglevGraphBuilder_MaglevSubGraphBuilder, MaglevGraphBuilder>>;

#[cfg(feature = "torque_base")]
pub type optional_Binding_LocalLabel =
    __Cr_optional_695cf<Binding<LocalLabel>, __optional_move_base_Binding_LocalLabel_0>;

#[cfg(feature = "torque_base")]
pub type MaybeSpecializationKey =
    __Cr_optional_695cf<SpecializationKey<GenericType>, __optional_move_base_SpecializationKey_GenericType_0>;

#[cfg(feature = "torque_base")]
pub type optional_Stack_const_Type_ptr =
    __Cr_optional_695cf<Stack<*const crate::src::torque::types::Type>, __optional_move_base_Stack_const_Type_ptr_0>;

#[cfg(feature = "torque_base")]
impl<T: Copy>
    __Cr_optional_695cf<
        Stack<T>,
        __Cr___optional_move_base_b371d<Stack<T>, __Cr___optional_destruct_base_85709<Stack<T>>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_dtor_e3323(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<
            Stack<T>,
            __Cr___optional_move_base_b371d<Stack<T>, __Cr___optional_destruct_base_85709<Stack<T>>>,
        >::__Cr_dtor_82439(
            this as *mut __Cr___optional_move_assign_base_a32dd<
                Stack<T>,
                __Cr___optional_move_base_b371d<Stack<T>, __Cr___optional_destruct_base_85709<Stack<T>>>,
            >,
        );
    }

    #[inline]
    pub unsafe fn __Cr_new_T_389_860bb(__v: *mut Stack<T>) -> Self {
        Self {
            base: __Cr___optional_move_assign_base_a32dd::<
                Stack<T>,
                __Cr___optional_move_base_b371d<Stack<T>, __Cr___optional_destruct_base_85709<Stack<T>>>,
            >::__Cr_new_in_place_t_T_cd257(in_place, __v),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_T_444_4c70f(this: *mut Self, __v: *const Stack<T>) -> *mut Self
    where
        __exception_guard_exceptions<vector___destroy_vector<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>>:
            rt::Destroy,
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        if __optional_storage_base::<Stack<T>, __Cr___optional_destruct_base_85709<Stack<T>>>::__Cr_has_value_const_c7ad7(&raw const (*this).base.base.base.base.base) {
            Stack::<T>::op_assign(__optional_storage_base::<Stack<T>, __Cr___optional_destruct_base_85709<Stack<T>>>::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base), __v);
        } else {
            __optional_storage_base::<Stack<T>, __Cr___optional_destruct_base_85709<Stack<T>>>::__Cr___construct_T_163_6fe81(&raw mut (*this).base.base.base.base.base, __v);
        }
        this
    }
}

#[cfg(feature = "torque_base")]
pub type optional_Stack_string = __Cr_optional_695cf<Stack<string>, __optional_move_base_Stack_string_0>;

#[cfg(feature = "torque_base")]
pub type optional_Stack_DefinitionLocation =
    __Cr_optional_695cf<Stack<DefinitionLocation>, __optional_move_base_Stack_DefinitionLocation_0>;

impl __Cr_optional_15d95<i32> {
    #[inline]
    pub unsafe fn __Cr_new_fc009() -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<i32>::__Cr_new_3f259() }
    }

    #[inline]
    pub unsafe fn __Cr_new_nullopt_t_f52e7(p1: nullopt_t) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<i32>::__Cr_new_3f259() }
    }
}

impl __Cr_optional_15d95<i8> {
    #[inline]
    pub unsafe fn __Cr_new_4e537() -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<i8>::__Cr_new_70c49() }
    }

    #[inline]
    pub unsafe fn __Cr_new_nullopt_t_06fbd(p1: nullopt_t) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<i8>::__Cr_new_70c49() }
    }
}

impl<T: Copy> __Cr_optional_15d95<*const T> {
    #[inline]
    pub unsafe fn __Cr_new_686c3() -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<*const T>::__Cr_new_51559() }
    }

    #[inline]
    pub unsafe fn __Cr_new_nullopt_t_f9edb(p1: nullopt_t) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<*const T>::__Cr_new_51559() }
    }
}

impl __Cr_optional_15d95<u8> {
    #[inline]
    pub unsafe fn __Cr_new_7944d() -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<u8>::__Cr_new_d9403() }
    }

    #[inline]
    pub unsafe fn __Cr_new_nullopt_t_f03a1(p1: nullopt_t) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<u8>::__Cr_new_d9403() }
    }
}

impl<_Tp: Copy> __Cr_optional_15d95<_Tp> {
    #[inline]
    pub unsafe fn __Cr_new_0c043() -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<_Tp>::__Cr_new_7d047() }
    }

    #[inline]
    pub unsafe fn __Cr_new_nullopt_t_7c9c5(p1: nullopt_t) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<_Tp>::__Cr_new_7d047() }
    }

    #[inline]
    pub unsafe fn __Cr_new_T_389_124fd(__v: _Tp) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<_Tp>::__Cr_new_in_place_t_T_c3eaf(in_place, __v) }
    }

    #[inline]
    pub unsafe fn __Cr_new_T_389_bd653(__v: *const _Tp) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<_Tp>::__Cr_new_in_place_t_T_1b515(in_place, __v) }
    }

    #[inline]
    pub unsafe fn __Cr_new_T_389_566ab(__v: *mut _Tp) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<_Tp>::__Cr_new_in_place_t_T_4dce5(in_place, __v) }
    }

    #[inline]
    pub unsafe fn op_assign_nullopt_t(this: *mut Self, p1: nullopt_t) -> *mut Self {
        __Cr___optional_destruct_base_48189::<_Tp>::reset(&raw mut (*this).base.base.base.base.base.base);
        this
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_T_def2d(this: *mut Self, p1: *const Self) -> *mut Self {
        __Cr___optional_move_assign_base_0df29::<_Tp>::__Cr_op_assign_T_b2af7(
            this as *mut __Cr___optional_move_assign_base_0df29<_Tp>,
            p1 as *const __Cr___optional_move_assign_base_0df29<_Tp>,
        );
        this
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_T_23e35(this: *mut Self, p1: *mut Self) -> *mut Self {
        __Cr___optional_move_assign_base_0df29::<_Tp>::__Cr_op_assign_T_27beb(
            this as *mut __Cr___optional_move_assign_base_0df29<_Tp>,
            p1 as *mut __Cr___optional_move_assign_base_0df29<_Tp>,
        );
        this
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_T_444_1bbeb(this: *mut Self, __v: _Tp) -> *mut Self {
        if (*this).base.base.base.base.base.__Cr_has_value_const_bef97() {
            *__optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr___get_96e0b(
                &raw mut (*this).base.base.base.base.base,
            ) = __v;
        } else {
            __optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr___construct_T_163_bb325(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_T_444_0ee33(this: *mut Self, __v: *mut _Tp) -> *mut Self {
        if __optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr_has_value_const_8f61d(
            &raw const (*this).base.base.base.base.base,
        ) {
            *__optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr___get_96e0b(
                &raw mut (*this).base.base.base.base.base,
            ) = *__v;
        } else {
            __optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr___construct_T_163_713a5(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_T_444_c0b3f(this: *mut Self, __v: _Tp) -> *mut Self {
        if __optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr_has_value_const_8f61d(
            &raw const (*this).base.base.base.base.base,
        ) {
            *__optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr___get_96e0b(
                &raw mut (*this).base.base.base.base.base,
            ) = __v;
        } else {
            __optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr___construct_T_163_bb325(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn __Cr_emplace_T_467_7cb11(this: *mut Self, __args: *mut _Tp) -> *mut _Tp {
        __Cr___optional_destruct_base_48189::<_Tp>::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr___construct_T_163_bb325(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr___get_96e0b(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn __Cr_emplace_T_467_d6367(this: *mut Self, __args: *const _Tp) -> *mut _Tp {
        __Cr___optional_destruct_base_48189::<_Tp>::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr___construct_T_163_bb325(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr___get_96e0b(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn __Cr_op_deref_const_d5249(this: *const Self) -> *const _Tp {
        rt::check!((*this).base.base.base.base.base.__Cr_has_value_const_bef97(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:499: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr___get_const_c6d5b(
            &raw const (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn __Cr_op_deref_const_b74bd(this: *const Self) -> *const _Tp {
        rt::check!(__optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr_has_value_const_8f61d(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:499: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr___get_const_c6d5b(
            &raw const (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn __Cr_op_deref_c7901(this: *mut Self) -> *mut _Tp {
        rt::check!(__optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr_has_value_const_8f61d(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr___get_96e0b(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn __Cr_op_deref_67575(this: *mut Self) -> *mut _Tp {
        rt::check!((*this).base.base.base.base.base.__Cr_has_value_const_bef97(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr___get_96e0b(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn __Cr_op_deref_cb595(this: *mut Self) -> *mut _Tp {
        rt::check!((*this).base.base.base.base.base.__Cr_has_value_const_bef97(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:509: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr___get_96e0b(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn __Cr_op_deref_de791(this: *mut Self) -> *mut _Tp {
        rt::check!(__optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr_has_value_const_8f61d(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:509: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr___get_96e0b(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn __Cr_op_arrow_const_ae4a1(this: *const Self) -> *const _Tp {
        rt::check!(__optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr_has_value_const_8f61d(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:518: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr___get_const_c6d5b(
            &raw const (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn __Cr_op_arrow_const_0b061(this: *const Self) -> *const _Tp {
        rt::check!((*this).base.base.base.base.base.__Cr_has_value_const_bef97(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:518: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr___get_const_c6d5b(
            &raw const (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn __Cr_op_arrow_35013(this: *mut Self) -> *mut _Tp {
        rt::check!(__optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr_has_value_const_8f61d(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:523: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr___get_96e0b(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn __Cr_op_arrow_020a9(this: *mut Self) -> *mut _Tp {
        rt::check!((*this).base.base.base.base.base.__Cr_has_value_const_bef97(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:523: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr___get_96e0b(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn __Cr_value_const_f94f7(this: *const Self) -> *const _Tp {
        if !(*this).base.base.base.base.base.__Cr_has_value_const_bef97() {
            __Cr___throw_bad_optional_access_57131();
        }
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr___get_const_c6d5b(
            &raw const (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn __Cr_value_const_80a6b(this: *const Self) -> *const _Tp {
        if !__optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr_has_value_const_8f61d(
            &raw const (*this).base.base.base.base.base,
        ) {
            __Cr___throw_bad_optional_access_57131();
        }
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr___get_const_c6d5b(
            &raw const (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn __Cr_value_f7c19(this: *mut Self) -> *mut _Tp {
        if !(*this).base.base.base.base.base.__Cr_has_value_const_bef97() {
            __Cr___throw_bad_optional_access_57131();
        }
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr___get_96e0b(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn __Cr_value_8f9cf(this: *mut Self) -> *mut _Tp {
        if !__optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr_has_value_const_8f61d(
            &raw const (*this).base.base.base.base.base,
        ) {
            __Cr___throw_bad_optional_access_57131();
        }
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr___get_96e0b(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn __Cr_value_35947(this: *mut Self) -> *mut _Tp {
        if !(*this).base.base.base.base.base.__Cr_has_value_const_bef97() {
            __Cr___throw_bad_optional_access_57131();
        }
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr___get_96e0b(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn __Cr_value_7baf9(this: *mut Self) -> *mut _Tp {
        if !__optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr_has_value_const_8f61d(
            &raw const (*this).base.base.base.base.base,
        ) {
            __Cr___throw_bad_optional_access_57131();
        }
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr___get_96e0b(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn __Cr_to_bool_const_b2e93(self) -> bool { self.base.base.base.base.base.__Cr_has_value_const_bef97() }

    #[inline]
    pub unsafe fn __Cr_to_bool_const_7821f(this: *const Self) -> bool {
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr_has_value_const_8f61d(
            &raw const (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn __Cr_to_bool_const_58295(this: *const Self) -> bool {
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr_has_value_const_8f61d(
            this as *const __optional_storage_base<_Tp, __Cr___optional_destruct_base_48189<_Tp>>,
        )
    }

    #[inline]
    pub unsafe fn value_or_const(this: *const Self, __v: *mut _Tp) -> _Tp {
        if (*this).base.base.base.base.base.__Cr_has_value_const_bef97() {
            *__optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr___get_const_c6d5b(
                &raw const (*this).base.base.base.base.base,
            )
        } else {
            *__v
        }
    }

    #[inline]
    pub unsafe fn value_or(this: *mut Self, __v: *mut _Tp) -> _Tp {
        if (*this).base.base.base.base.base.__Cr_has_value_const_bef97() {
            *__optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr___get_96e0b(
                &raw mut (*this).base.base.base.base.base,
            )
        } else {
            *__v
        }
    }
}

impl __Cr_optional_15d95<usize> {
    #[inline]
    pub unsafe fn __Cr_new_2e22f() -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<usize>::__Cr_new_c2399() }
    }

    #[inline]
    pub unsafe fn __Cr_new_nullopt_t_17fdb(p1: nullopt_t) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<usize>::__Cr_new_c2399() }
    }

    #[inline]
    pub unsafe fn new_i32_ref(__v: i32) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<usize>::__Cr_new_in_place_t_i32_ref_8398d(in_place, __v) }
    }
}

impl<_Tp: Copy> __Cr_optional_695cf<_Tp, __Cr___optional_move_base_2a4f5<_Tp, __Cr___optional_copy_base_def05<_Tp>>> {
    #[inline]
    pub unsafe fn __Cr_new_9b70d() -> Self {
        Self {
            base: __Cr___optional_move_assign_base_a32dd::<
                _Tp,
                __Cr___optional_move_base_2a4f5<_Tp, __Cr___optional_copy_base_def05<_Tp>>,
            >::__Cr_new_e429d(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_nullopt_t_5c5bd(p1: nullopt_t) -> Self {
        Self {
            base: __Cr___optional_move_assign_base_a32dd::<
                _Tp,
                __Cr___optional_move_base_2a4f5<_Tp, __Cr___optional_copy_base_def05<_Tp>>,
            >::__Cr_new_e429d(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_T_389_979e9(__v: _Tp) -> Self {
        Self {
            base: __Cr___optional_move_assign_base_a32dd::<
                _Tp,
                __Cr___optional_move_base_2a4f5<_Tp, __Cr___optional_copy_base_def05<_Tp>>,
            >::__Cr_new_in_place_t_T_449ad(in_place, __v),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_T_389_cfb17(__v: *mut _Tp) -> Self {
        Self {
            base: __Cr___optional_move_assign_base_a32dd::<
                _Tp,
                __Cr___optional_move_base_2a4f5<_Tp, __Cr___optional_copy_base_def05<_Tp>>,
            >::__Cr_new_in_place_t_T_29b3d(in_place, __v),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_emplace_T_467_86e45(this: *mut Self, __args: *mut _Tp) -> *mut _Tp {
        __Cr___optional_destruct_base_48189::<_Tp>::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr___construct_T_163_713a5(
            &raw mut (*this).base.base.base.base.base,
            __args,
        );
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr___get_96e0b(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn __Cr_emplace_T_467_7095d(this: *mut Self, __args: *mut _Tp) -> *mut _Tp {
        __Cr___optional_destruct_base_48189::<_Tp>::reset(this as *mut __Cr___optional_destruct_base_48189<_Tp>);
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr___construct_T_163_713a5(
            this as *mut __optional_storage_base<_Tp, __Cr___optional_destruct_base_48189<_Tp>>,
            __args,
        );
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr___get_96e0b(
            this as *mut __optional_storage_base<_Tp, __Cr___optional_destruct_base_48189<_Tp>>,
        )
    }

    #[inline]
    pub unsafe fn __Cr_op_deref_6bdcb(this: *mut Self) -> *mut _Tp {
        rt::check!((*this).base.base.base.base.base.__Cr_has_value_const_bef97(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr___get_96e0b(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn __Cr_op_deref_6b635(this: *mut Self) -> *mut _Tp {
        rt::check!(__optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr_has_value_const_8f61d(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr___get_96e0b(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn __Cr_op_deref_0e987(this: *mut Self) -> *mut _Tp {
        rt::check!(__optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr_has_value_const_8f61d(this as *const __optional_storage_base<_Tp, __Cr___optional_destruct_base_48189<_Tp>>), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr___get_96e0b(
            this as *mut __optional_storage_base<_Tp, __Cr___optional_destruct_base_48189<_Tp>>,
        )
    }

    #[inline]
    pub unsafe fn __Cr_op_deref_5f06d(this: *mut Self) -> *mut _Tp {
        rt::check!((*this).base.base.base.base.base.__Cr_has_value_const_bef97(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:509: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr___get_96e0b(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn __Cr_op_deref_b3fa7(this: *mut Self) -> *mut _Tp {
        rt::check!(__optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr_has_value_const_8f61d(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:509: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr___get_96e0b(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn __Cr_op_deref_0ee0b(this: *mut Self) -> *mut _Tp {
        rt::check!(__optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr_has_value_const_8f61d(this as *const __optional_storage_base<_Tp, __Cr___optional_destruct_base_48189<_Tp>>), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:509: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr___get_96e0b(
            this as *mut __optional_storage_base<_Tp, __Cr___optional_destruct_base_48189<_Tp>>,
        )
    }

    #[inline]
    pub unsafe fn __Cr_op_arrow_ac7cb(this: *mut Self) -> *mut _Tp {
        rt::check!((*this).base.base.base.base.base.__Cr_has_value_const_bef97(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:523: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr___get_96e0b(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn __Cr_op_arrow_27cff(this: *mut Self) -> *mut _Tp {
        rt::check!(__optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr_has_value_const_8f61d(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:523: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr___get_96e0b(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn __Cr_value_06611(this: *mut Self) -> *mut _Tp {
        if !(*this).base.base.base.base.base.__Cr_has_value_const_bef97() {
            __Cr___throw_bad_optional_access_57131();
        }
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr___get_96e0b(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn __Cr_value_5a4c3(this: *mut Self) -> *mut _Tp {
        if !__optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr_has_value_const_8f61d(
            &raw const (*this).base.base.base.base.base,
        ) {
            __Cr___throw_bad_optional_access_57131();
        }
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr___get_96e0b(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn __Cr_to_bool_const_d0cc5(self) -> bool { self.base.base.base.base.base.__Cr_has_value_const_bef97() }

    #[inline]
    pub unsafe fn __Cr_to_bool_const_f2ef7(this: *const Self) -> bool {
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr_has_value_const_8f61d(
            &raw const (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn __Cr_to_bool_const_47481(this: *const Self) -> bool {
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr_has_value_const_8f61d(
            this as *const __optional_storage_base<_Tp, __Cr___optional_destruct_base_48189<_Tp>>,
        )
    }
}

impl __Cr_optional_15d95<u32> {
    #[inline]
    pub unsafe fn __Cr_new_dfa05() -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<u32>::__Cr_new_ffd57() }
    }

    #[inline]
    pub unsafe fn __Cr_new_nullopt_t_2fc9b(p1: nullopt_t) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<u32>::__Cr_new_ffd57() }
    }
}

impl __Cr_optional_15d95<u16> {
    #[inline]
    pub unsafe fn __Cr_new_35b25() -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<u16>::__Cr_new_44a65() }
    }

    #[inline]
    pub unsafe fn __Cr_new_nullopt_t_10467(p1: nullopt_t) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<u16>::__Cr_new_44a65() }
    }
}

impl<_Tp: Copy>
    __Cr_optional_695cf<_Tp, __Cr___optional_move_base_b371d<_Tp, __Cr___optional_destruct_base_48189<_Tp>>>
{
    #[inline]
    pub unsafe fn __Cr_new_c98c5() -> Self {
        Self {
            base: __Cr___optional_move_assign_base_a32dd::<
                _Tp,
                __Cr___optional_move_base_b371d<_Tp, __Cr___optional_destruct_base_48189<_Tp>>,
            >::__Cr_new_7325d(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_op_arrow_92809(this: *mut Self) -> *mut _Tp {
        rt::check!(__optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr_has_value_const_8f61d(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:523: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr___get_96e0b(
            &raw mut (*this).base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn __Cr_value_7abb7(this: *mut Self) -> *mut _Tp {
        if !__optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr_has_value_const_8f61d(
            &raw const (*this).base.base.base.base.base,
        ) {
            __Cr___throw_bad_optional_access_57131();
        }
        __optional_storage_base::<_Tp, __Cr___optional_destruct_base_48189<_Tp>>::__Cr___get_96e0b(
            &raw mut (*this).base.base.base.base.base,
        )
    }
}

impl<T: Copy> __Cr_optional_15d95<*mut T> {
    #[inline]
    pub unsafe fn __Cr_new_192e9() -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<*mut T>::__Cr_new_4b297() }
    }

    #[inline]
    pub unsafe fn __Cr_new_nullopt_t_f4201(p1: nullopt_t) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<*mut T>::__Cr_new_4b297() }
    }

    #[inline]
    pub unsafe fn __Cr_new_T_389_e4cf7<U: Copy>(__v: *mut U) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<*mut T>::__Cr_new_in_place_t_T_551db::<U>(in_place, __v) }
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_T_444_d9cbf<U: Copy>(this: *mut Self, __v: *mut U) -> *mut Self {
        if (*this).base.base.base.base.base.__Cr_has_value_const_bef97() {
            *__optional_storage_base::<*mut T, __Cr___optional_destruct_base_48189<*mut T>>::__Cr___get_96e0b(
                &raw mut (*this).base.base.base.base.base,
            ) = __v as *mut T;
        } else {
            __optional_storage_base::<*mut T, __Cr___optional_destruct_base_48189<*mut T>>::__Cr___construct_T_163_638b1::<U>(&raw mut (*this).base.base.base.base.base, __v);
        }
        this
    }
}

impl __Cr_optional_15d95<MemoryRegion> {
    #[inline]
    pub unsafe fn ctor_nullopt_t(this: *mut Self, p1: nullopt_t) {
        __Cr___optional_move_assign_base_0df29::<MemoryRegion>::ctor(
            this as *mut __Cr___optional_move_assign_base_0df29<MemoryRegion>,
        );
    }

    #[inline]
    pub unsafe fn ctor_MemoryRegion_0(this: *mut Self, __v: *mut MemoryRegion) {
        __Cr___optional_move_assign_base_0df29::<MemoryRegion>::ctor_in_place_t(
            this as *mut __Cr___optional_move_assign_base_0df29<MemoryRegion>,
            in_place,
            __v,
        );
    }

    #[inline]
    pub unsafe fn __Cr_op_deref_79d14(this: *mut Self) -> *mut MemoryRegion {
        rt::check!(__Cr___optional_storage_base_MemoryRegion_42da5::__Cr_has_value_const_8f61d(this as *const __Cr___optional_storage_base_MemoryRegion_42da5), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __Cr___optional_storage_base_MemoryRegion_42da5::__Cr___get_96e0b(
            this as *mut __Cr___optional_storage_base_MemoryRegion_42da5,
        )
    }

    #[inline]
    pub unsafe fn __Cr_op_arrow_757ff(this: *mut Self) -> *mut MemoryRegion {
        rt::check!(__Cr___optional_storage_base_MemoryRegion_42da5::__Cr_has_value_const_8f61d(this as *const __Cr___optional_storage_base_MemoryRegion_42da5), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:523: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        __Cr___optional_storage_base_MemoryRegion_42da5::__Cr___get_96e0b(
            this as *mut __Cr___optional_storage_base_MemoryRegion_42da5,
        )
    }
}

#[cfg(feature = "v8")]
impl __Cr_optional_695cf<Zone, __optional_move_base_Zone_0> {
    #[inline]
    pub unsafe fn ctor_in_place_t<const N: usize>(
        this: *mut Self,
        p1: in_place_t,
        __args: *mut AccountingAllocator,
        __args_3: *const [i8; N],
    ) {
        __Cr___optional_move_assign_base_a32dd::<Zone, __optional_move_base_Zone_0>::ctor_in_place_t_AccountingAllocator_ptr_ref_i8_array::<N>(this as *mut __Cr___optional_move_assign_base_a32dd<Zone, __optional_move_base_Zone_0>, in_place, __args, __args_3);
    }
}

impl __Cr_optional_695cf<string, __optional_move_base_string_0> {
    #[inline]
    pub unsafe fn ctor_i8_array_ref<const N: usize>(this: *mut Self, __v: *const [i8; N]) {
        __Cr___optional_move_assign_base_a32dd::<string, __optional_move_base_string_0>::ctor_in_place_t_i8_array_ref::<
            N,
        >(
            this as *mut __Cr___optional_move_assign_base_a32dd<string, __optional_move_base_string_0>, in_place, __v
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_389_bcf1b(this: *mut Self, __v: *const string) {
        __Cr___optional_move_assign_base_a32dd::<string, __optional_move_base_string_0>::__Cr_ctor_in_place_t_string_ref_cd2df(this as *mut __Cr___optional_move_assign_base_a32dd<string, __optional_move_base_string_0>, in_place, __v);
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_389_57ad3(this: *mut Self, __v: *mut string) {
        __Cr___optional_move_assign_base_a32dd::<string, __optional_move_base_string_0>::__Cr_ctor_in_place_t_string_ref_44cef(this as *mut __Cr___optional_move_assign_base_a32dd<string, __optional_move_base_string_0>, in_place, __v);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_389_f6363(this: *mut Self, __v: *mut string) {
        __Cr___optional_move_assign_base_a32dd::<string, __optional_move_base_string_0>::__Cr_ctor_in_place_t_string_ref_0e1ad(this as *mut __Cr___optional_move_assign_base_a32dd<string, __optional_move_base_string_0>, in_place, __v);
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_nullopt_t_8daeb(this: *mut Self, p1: nullopt_t) -> *mut Self {
        __Cr___optional_destruct_base_85709::<string>::__Cr_reset_7b03d(&raw mut (*this).base.base.base.base.base.base);
        this
    }
}

impl optional_string_view {
    #[inline]
    pub unsafe fn new_i8_array_ref<const N: usize>(__v: *const [i8; N]) -> Self {
        Self { base: __optional_move_assign_base_string_view_1::new_in_place_t_i8_array_ref::<N>(in_place, __v) }
    }
}

impl<T: Copy>
    __Cr_optional_695cf<
        __Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>,
        __Cr___optional_move_base_b371d<
            __Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>,
            __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn __Cr_ctor_T_389_632e9(this: *mut Self, __v: *mut __Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>) {
        __Cr___optional_move_assign_base_a32dd::<
            __Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>,
            __Cr___optional_move_base_b371d<
                __Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>,
                __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>>,
            >,
        >::__Cr_ctor_in_place_t_T_a7853(
            this as *mut __Cr___optional_move_assign_base_a32dd<
                __Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>,
                __Cr___optional_move_base_b371d<
                    __Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>,
                    __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>>,
                >,
            >,
            in_place,
            __v,
        );
    }
}

impl<T: Copy>
    __Cr_optional_695cf<
        __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
        __Cr___optional_move_base_b371d<
            __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
            __Cr___optional_destruct_base_85709<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn __Cr_new_T_389_a04d9(__v: *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>) -> Self {
        Self {
            base: __Cr___optional_move_assign_base_a32dd::<
                __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
                __Cr___optional_move_base_b371d<
                    __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
                    __Cr___optional_destruct_base_85709<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                >,
            >::__Cr_new_in_place_t_T_42c91(in_place, __v),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
impl __Cr_optional_15d95<temporal_rs_ArithmeticOverflow> {
    #[inline]
    pub unsafe fn new_Value_ref(__v: ArithmeticOverflow_Value) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<temporal_rs_ArithmeticOverflow>::__Cr_new_in_place_t_Value_ref_6ae07(in_place, __v) }
    }
}

#[cfg(feature = "v8")]
impl __Cr_optional_15d95<Handle<Object>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_new_T_389_13119<T: Copy>(__v: Handle<T>) -> Self {
        Self {
            base: __Cr___optional_move_assign_base_0df29::<Handle<Object>>::__Cr_new_in_place_t_T_c19a7::<T>(
                in_place, __v,
            ),
        }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __Cr_optional_15d95<MaybeDirectHandle<T>> {
    #[inline]
    pub unsafe fn new_NullMaybeType_ref(__v: NullMaybeType) -> Self {
        Self {
            base: __Cr___optional_move_assign_base_0df29::<MaybeDirectHandle<T>>::new_in_place_t_NullMaybeType_ref(
                in_place, __v,
            ),
        }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __Cr_optional_15d95<TNode<T>> {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __Cr_new_T_389_224b1<U: Copy>(__v: TNode<U>) -> Self {
        Self {
            base: __Cr___optional_move_assign_base_0df29::<TNode<T>>::__Cr_new_in_place_t_T_9a593::<U>(in_place, __v),
        }
    }
}

#[cfg(feature = "v8")]
impl __Cr_optional_15d95<TNode<JSReceiver>> {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __Cr_new_T_389_ccc6f<T: Copy>(__v: *mut CodeAssembler_CheckedNode<T, true, false>) -> Self {
        Self {
            base: __Cr___optional_move_assign_base_0df29::<TNode<JSReceiver>>::__Cr_new_in_place_t_T_d7a85::<T>(
                in_place, __v,
            ),
        }
    }
}

#[cfg(feature = "v8")]
impl __Cr_optional_15d95<Type> {
    #[inline]
    pub unsafe fn __Cr_new_T_389_9018d<const N: usize>(__v: *mut WordType<N>) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<Type>::__Cr_new_in_place_t_T_8ba45::<N>(in_place, __v) }
    }

    /// LWG2756: conditionally explicit conversion from optional<_Up>&&
    #[inline]
    pub unsafe fn __Cr_ctor_T_411_427ab<const N: usize>(this: *mut Self, __v: *mut __Cr_optional_15d95<FloatType<N>>) {
        let made_1 = __Cr___optional_move_assign_base_0df29::<Type>::__Cr_new_7d047();
        rt::copy_bytes(this as *mut u8, &raw const made_1 as *const u8, 25usize);
        __Cr___optional_storage_base_Type_34614::__Cr___construct_from_T_170_9eb55::<N>(
            &raw mut (*this).base.base.base.base.base,
            __v,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_411_7a581<const N: usize>(this: *mut Self, __v: *mut __Cr_optional_15d95<WordType<N>>) {
        let made_1 = __Cr___optional_move_assign_base_0df29::<Type>::__Cr_new_7d047();
        rt::copy_bytes(this as *mut u8, &raw const made_1 as *const u8, 25usize);
        __Cr___optional_storage_base_Type_34614::__Cr___construct_from_T_170_ca1b5::<N>(
            &raw mut (*this).base.base.base.base.base,
            __v,
        );
    }
}

#[cfg(feature = "torque_base")]
impl __Cr_optional_695cf<ParseResult, __optional_move_base_ParseResult_0> {
    #[inline]
    pub unsafe fn new_ParseResult_ref(__v: *mut ParseResult) -> Self {
        Self { base: __Cr___optional_move_assign_base_a32dd::<ParseResult, __optional_move_base_ParseResult_0>::new_in_place_t_ParseResult_ref(in_place, __v), _of: std::marker::PhantomData }
    }
}

impl<T: Copy, U: Copy>
    __Cr_optional_695cf<
        pair<T, U>,
        __Cr___optional_move_base_2a4f5<pair<T, U>, __Cr___optional_copy_base_def05<pair<T, U>>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_op_assign_T_ade19(this: *mut Self, p1: *mut Self) -> *mut Self {
        __Cr___optional_move_assign_base_a32dd::<
            pair<T, U>,
            __Cr___optional_move_base_2a4f5<pair<T, U>, __Cr___optional_copy_base_def05<pair<T, U>>>,
        >::__Cr_op_assign_T_94b2f(
            this as *mut __Cr___optional_move_assign_base_a32dd<
                pair<T, U>,
                __Cr___optional_move_base_2a4f5<pair<T, U>, __Cr___optional_copy_base_def05<pair<T, U>>>,
            >,
            p1 as *mut __Cr___optional_move_assign_base_a32dd<
                pair<T, U>,
                __Cr___optional_move_base_2a4f5<pair<T, U>, __Cr___optional_copy_base_def05<pair<T, U>>>,
            >,
        );
        this
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    __Cr_optional_695cf<
        __Cr_tuple_39ed7<V<T>>,
        __Cr___optional_move_base_2a4f5<
            __Cr_tuple_39ed7<V<T>>,
            __Cr___optional_copy_base_def05<__Cr_tuple_39ed7<V<T>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn __Cr_op_assign_T_444_ecec9(this: *mut Self, __v: *mut __Cr_tuple_39ed7<V<T>>) -> *mut Self {
        if (*this).base.base.base.base.base.__Cr_has_value_const_bef97() {
            __Cr_tuple_39ed7::<V<T>>::op_assign(
                __optional_storage_base::<
                    __Cr_tuple_39ed7<V<T>>,
                    __Cr___optional_destruct_base_48189<__Cr_tuple_39ed7<V<T>>>,
                >::__Cr___get_96e0b(&raw mut (*this).base.base.base.base.base),
                __v,
            );
        } else {
            __optional_storage_base::<
                __Cr_tuple_39ed7<V<T>>,
                __Cr___optional_destruct_base_48189<__Cr_tuple_39ed7<V<T>>>,
            >::__Cr___construct_T_163_bb325(&raw mut (*this).base.base.base.base.base, *__v);
        }
        this
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __Cr_optional_15d95<NfaInterpreter_InterpreterThread<T>> {
    #[inline]
    pub unsafe fn op_assign_InterpreterThread_ref(
        this: *mut Self,
        __v: *mut NfaInterpreter_InterpreterThread<T>,
    ) -> *mut Self {
        if __optional_storage_base::<
            NfaInterpreter_InterpreterThread<T>,
            __Cr___optional_destruct_base_48189<NfaInterpreter_InterpreterThread<T>>,
        >::__Cr_has_value_const_8f61d(&raw const (*this).base.base.base.base.base)
        {
            NfaInterpreter_InterpreterThread::<T>::op_assign(
                __optional_storage_base::<
                    NfaInterpreter_InterpreterThread<T>,
                    __Cr___optional_destruct_base_48189<NfaInterpreter_InterpreterThread<T>>,
                >::__Cr___get_96e0b(&raw mut (*this).base.base.base.base.base),
                __v,
            );
        } else {
            __optional_storage_base::<
                NfaInterpreter_InterpreterThread<T>,
                __Cr___optional_destruct_base_48189<NfaInterpreter_InterpreterThread<T>>,
            >::__Cr___construct_T_163_713a5(&raw mut (*this).base.base.base.base.base, __v);
        }
        this
    }
}

#[cfg(feature = "v8")]
impl<_Args1: Copy, T: Copy>
    __Cr_optional_15d95<__Cr_variant_38731<_Args1, T, __variant_detail___union_39f7b<0, _Args1, T, 1, 2>>>
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn emplace_in_place_index_t_0_ref(
        this: *mut Self,
        __args: *const in_place_index_t<0>,
        __args_2: *mut _Args1,
    ) -> *mut __Cr_variant_38731<_Args1, T, __variant_detail___union_39f7b<0, _Args1, T, 1, 2>> {
        __Cr___optional_destruct_base_48189::<
            __Cr_variant_38731<_Args1, T, __variant_detail___union_39f7b<0, _Args1, T, 1, 2>>,
        >::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<
            __Cr_variant_38731<_Args1, T, __variant_detail___union_39f7b<0, _Args1, T, 1, 2>>,
            __Cr___optional_destruct_base_48189<
                __Cr_variant_38731<_Args1, T, __variant_detail___union_39f7b<0, _Args1, T, 1, 2>>,
            >,
        >::__construct_in_place_index_t_0_ref_T_163(
            &raw mut (*this).base.base.base.base.base, *__args, *__args_2
        );
        __optional_storage_base::<
            __Cr_variant_38731<_Args1, T, __variant_detail___union_39f7b<0, _Args1, T, 1, 2>>,
            __Cr___optional_destruct_base_48189<
                __Cr_variant_38731<_Args1, T, __variant_detail___union_39f7b<0, _Args1, T, 1, 2>>,
            >,
        >::__Cr___get_96e0b(&raw mut (*this).base.base.base.base.base)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, _Args1: Copy>
    __Cr_optional_15d95<__Cr_variant_38731<T, _Args1, __variant_detail___union_39f7b<0, T, _Args1, 1, 2>>>
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn emplace_in_place_index_t_1_ref(
        this: *mut Self,
        __args: *const in_place_index_t<1>,
        __args_2: *mut _Args1,
    ) -> *mut __Cr_variant_38731<T, _Args1, __variant_detail___union_39f7b<0, T, _Args1, 1, 2>> {
        __Cr___optional_destruct_base_48189::<
            __Cr_variant_38731<T, _Args1, __variant_detail___union_39f7b<0, T, _Args1, 1, 2>>,
        >::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<
            __Cr_variant_38731<T, _Args1, __variant_detail___union_39f7b<0, T, _Args1, 1, 2>>,
            __Cr___optional_destruct_base_48189<
                __Cr_variant_38731<T, _Args1, __variant_detail___union_39f7b<0, T, _Args1, 1, 2>>,
            >,
        >::__construct_in_place_index_t_1_ref_T_163(
            &raw mut (*this).base.base.base.base.base, *__args, *__args_2
        );
        __optional_storage_base::<
            __Cr_variant_38731<T, _Args1, __variant_detail___union_39f7b<0, T, _Args1, 1, 2>>,
            __Cr___optional_destruct_base_48189<
                __Cr_variant_38731<T, _Args1, __variant_detail___union_39f7b<0, T, _Args1, 1, 2>>,
            >,
        >::__Cr___get_96e0b(&raw mut (*this).base.base.base.base.base)
    }
}

#[cfg(feature = "v8")]
impl __Cr_optional_695cf<MicrotasksScope, __optional_move_base_MicrotasksScope_0> {
    #[inline]
    pub unsafe fn emplace_Isolate_ptr_ref_MicrotaskQueue_ptr_ref_Type_ref(
        this: *mut Self,
        __args: *mut *mut crate::include::v8_isolate::Isolate,
        __args_2: *mut *mut MicrotaskQueue,
        __args_3: *mut MicrotasksScope_Type,
    ) -> *mut MicrotasksScope {
        __Cr___optional_destruct_base_85709::<MicrotasksScope>::__Cr_reset_d8b33(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_MicrotasksScope::__construct_Isolate_ptr_ref_MicrotaskQueue_ptr_ref_Type_ref(
            &raw mut (*this).base.base.base.base.base,
            *__args,
            *__args_2,
            *__args_3,
        );
        __optional_storage_base_MicrotasksScope::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_MutexGuard {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_Mutex_ptr_ref(this: *mut Self, __args: *mut *mut Mutex) -> *mut LockGuard<Mutex> {
        __Cr___optional_destruct_base_85709::<LockGuard<Mutex>>::__Cr_reset_20083(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_MutexGuard::__construct_Mutex_ptr_ref(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base_MutexGuard::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

#[cfg(feature = "v8")]
impl __Cr_optional_695cf<MainAllocator, __optional_move_base_MainAllocator_0> {
    #[inline]
    pub unsafe fn emplace_LocalHeap_ptr_ref_T_StrongAlias_IsNewGeneration<T: Copy>(
        this: *mut Self,
        __args: *mut *mut LocalHeap,
        __args_2: *mut *mut T,
        __args_3: *const StrongAlias<IsNewGenerationTag, bool>,
    ) -> *mut MainAllocator {
        __Cr___optional_destruct_base_85709::<MainAllocator>::__Cr_reset_76b0f(
            this as *mut __Cr___optional_destruct_base_85709<MainAllocator>,
        );
        __optional_storage_base_MainAllocator::__construct_LocalHeap_ptr_ref_T_StrongAlias_IsNewGeneration::<T>(
            this as *mut __optional_storage_base_MainAllocator,
            *__args,
            *__args_2,
            *__args_3,
        );
        __optional_storage_base_MainAllocator::__Cr___get_724cd(this as *mut __optional_storage_base_MainAllocator)
    }
}

#[cfg(feature = "unittests")]
impl __Cr_optional_695cf<PersistentHandlesScope, __optional_move_base_PersistentHandlesScope_0> {
    #[inline]
    pub unsafe fn __Cr_emplace_Isolate_ptr_ref_467_c744d(
        this: *mut Self,
        __args: *mut *mut Isolate,
    ) -> *mut PersistentHandlesScope {
        __Cr___optional_destruct_base_85709::<PersistentHandlesScope>::__Cr_reset_481df(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_PersistentHandlesScope::__Cr___construct_Isolate_ptr_ref_163_e3639(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base_PersistentHandlesScope::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __Cr_optional_15d95<RecyclingZoneAllocator<T>> {
    #[inline]
    pub unsafe fn emplace_Zone_ptr_ref(this: *mut Self, __args: *mut *mut Zone) -> *mut RecyclingZoneAllocator<T> {
        __Cr___optional_destruct_base_48189::<RecyclingZoneAllocator<T>>::reset(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base::<
            RecyclingZoneAllocator<T>,
            __Cr___optional_destruct_base_48189<RecyclingZoneAllocator<T>>,
        >::__construct_Zone_ptr_ref_163(&raw mut (*this).base.base.base.base.base, *__args);
        __optional_storage_base::<
            RecyclingZoneAllocator<T>,
            __Cr___optional_destruct_base_48189<RecyclingZoneAllocator<T>>,
        >::__Cr___get_96e0b(&raw mut (*this).base.base.base.base.base)
    }
}

#[cfg(feature = "v8")]
impl __Cr_optional_695cf<RwxMemoryWriteScope, __optional_move_base_RwxMemoryWriteScope_0> {
    #[inline]
    pub unsafe fn emplace_i8_array_ref<const N: usize>(
        this: *mut Self,
        __args: *const [i8; N],
    ) -> *mut RwxMemoryWriteScope {
        __Cr___optional_destruct_base_85709::<RwxMemoryWriteScope>::__Cr_reset_aa3cb(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_RwxMemoryWriteScope::__construct_i8_array_ref_163::<N>(
            &raw mut (*this).base.base.base.base.base,
            __args,
        );
        __optional_storage_base_RwxMemoryWriteScope::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

#[cfg(feature = "v8")]
impl __Cr_optional_695cf<UnparkedScope, __optional_move_base_UnparkedScope_0> {
    #[inline]
    pub unsafe fn emplace_LocalHeap_ptr_ref_467(this: *mut Self, __args: *mut *mut LocalHeap) -> *mut UnparkedScope {
        __Cr___optional_destruct_base_85709::<UnparkedScope>::__Cr_reset_c120d(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_UnparkedScope::__construct_LocalHeap_ptr_ref_163(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base_UnparkedScope::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    __Cr_optional_695cf<
        ZoneList<T>,
        __Cr___optional_move_base_b371d<ZoneList<T>, __Cr___optional_destruct_base_48189<ZoneList<T>>>,
    >
{
    #[inline]
    pub unsafe fn emplace_i32_ref(this: *mut Self, __args: *mut i32, __args_2: *mut *mut Zone) -> *mut ZoneList<T> {
        __Cr___optional_destruct_base_48189::<ZoneList<T>>::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<ZoneList<T>, __Cr___optional_destruct_base_48189<ZoneList<T>>>::__construct_i32_ref(
            &raw mut (*this).base.base.base.base.base,
            *__args,
            *__args_2,
        );
        __optional_storage_base::<ZoneList<T>, __Cr___optional_destruct_base_48189<ZoneList<T>>>::__Cr___get_96e0b(
            &raw mut (*this).base.base.base.base.base,
        )
    }
}

#[cfg(feature = "v8")]
impl optional_Label {
    #[inline]
    pub unsafe fn emplace_MaglevSubGraphBuilder_ptr_ref_i32_ref_467(
        this: *mut Self,
        __args: *mut *mut MaglevGraphBuilder_MaglevSubGraphBuilder,
        __args_2: *mut i32,
    ) -> *mut SubgraphBase_Label<MaglevGraphBuilder_MaglevSubGraphBuilder, MaglevGraphBuilder> {
        __optional_destruct_base_Label_0::__Cr_reset_c21af(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base_Label::__construct_MaglevSubGraphBuilder_ptr_ref_i32_ref_163(
            &raw mut (*this).base.base.base.base.base,
            *__args,
            *__args_2,
        );
        __optional_storage_base_Label::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn emplace_MaglevSubGraphBuilder_ptr_ref_i32_ref_initializ(
        this: *mut Self,
        __args: *mut *mut MaglevGraphBuilder_MaglevSubGraphBuilder,
        __args_2: *mut i32,
        __args_3: *mut std__initializer_list_Variable_ptr_efc17,
    ) -> *mut SubgraphBase_Label<MaglevGraphBuilder_MaglevSubGraphBuilder, MaglevGraphBuilder> {
        __optional_destruct_base_Label_0::__Cr_reset_c21af(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base_Label::__construct_MaglevSubGraphBuilder_ptr_ref_i32_ref_initializ(
            &raw mut (*this).base.base.base.base.base,
            *__args,
            *__args_2,
            *__args_3,
        );
        __optional_storage_base_Label::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

#[cfg(feature = "torque_base")]
impl<T: Copy> __Cr_optional_15d95<*mut Binding<T>> {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __opt: *mut Self) {
        if (*this).base.base.base.base.base.__Cr_has_value_const_bef97()
            == (*__opt).base.base.base.base.base.__Cr_has_value_const_bef97()
        {
            if (*this).base.base.base.base.base.__Cr_has_value_const_bef97() {
                __Cr_swap_T_T_41_4e003::<*mut Binding<T>>(__optional_storage_base::<*mut Binding<T>, __Cr___optional_destruct_base_48189<*mut Binding<T>>>::__Cr___get_96e0b(&raw mut (*this).base.base.base.base.base), __optional_storage_base::<*mut Binding<T>, __Cr___optional_destruct_base_48189<*mut Binding<T>>>::__Cr___get_96e0b(&raw mut (*__opt).base.base.base.base.base));
            }
        } else if (*this).base.base.base.base.base.__Cr_has_value_const_bef97() {
            __optional_storage_base::<*mut Binding<T>, __Cr___optional_destruct_base_48189<*mut Binding<T>>>::__Cr___construct_T_163_2ad53(&raw mut (*__opt).base.base.base.base.base, *__optional_storage_base::<*mut Binding<T>, __Cr___optional_destruct_base_48189<*mut Binding<T>>>::__Cr___get_96e0b(&raw mut (*this).base.base.base.base.base));
            __Cr___optional_destruct_base_48189::<*mut Binding<T>>::reset(
                &raw mut (*this).base.base.base.base.base.base,
            );
        } else {
            __optional_storage_base::<*mut Binding<T>, __Cr___optional_destruct_base_48189<*mut Binding<T>>>::__Cr___construct_T_163_2ad53(&raw mut (*this).base.base.base.base.base, *__optional_storage_base::<*mut Binding<T>, __Cr___optional_destruct_base_48189<*mut Binding<T>>>::__Cr___get_96e0b(&raw mut (*__opt).base.base.base.base.base));
            __Cr___optional_destruct_base_48189::<*mut Binding<T>>::reset(
                &raw mut (*__opt).base.base.base.base.base.base,
            );
        }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    __Cr_optional_695cf<
        FunctionRef<T>,
        __Cr___optional_move_base_2a4f5<FunctionRef<T>, __Cr___optional_copy_base_def05<FunctionRef<T>>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_op_deref_const_85ed5(this: *const Self) -> *const FunctionRef<T> {
        rt::check!(__optional_storage_base::<FunctionRef<T>, __Cr___optional_destruct_base_48189<FunctionRef<T>>>::__Cr_has_value_const_8f61d(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:499: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<FunctionRef<T>, __Cr___optional_destruct_base_48189<FunctionRef<T>>>::__Cr___get_const_c6d5b(&raw const (*this).base.base.base.base.base)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    __Cr_optional_695cf<
        ZoneList<base_Vector_02473<T>>,
        __Cr___optional_move_base_b371d<
            ZoneList<base_Vector_02473<T>>,
            __Cr___optional_destruct_base_48189<ZoneList<base_Vector_02473<T>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn __Cr_op_arrow_const_9997b(this: *const Self) -> *const ZoneList<base_Vector_02473<T>> {
        rt::check!(__optional_storage_base::<ZoneList<base_Vector_02473<T>>, __Cr___optional_destruct_base_48189<ZoneList<base_Vector_02473<T>>>>::__Cr_has_value_const_8f61d(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:518: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        __optional_storage_base::<
            ZoneList<base_Vector_02473<T>>,
            __Cr___optional_destruct_base_48189<ZoneList<base_Vector_02473<T>>>,
        >::__Cr___get_const_c6d5b(&raw const (*this).base.base.base.base.base)
    }
}

impl __Cr_optional_15d95<f64> {
    #[inline]
    pub unsafe fn value_or_i32_ref_const_557(this: *const Self, __v: *mut i32) -> f64 {
        if (*this).base.base.base.base.base.__Cr_has_value_const_bef97() {
            *__optional_storage_base_f64::__Cr___get_const_c6d5b(&raw const (*this).base.base.base.base.base)
        } else {
            *__v as f64
        }
    }
}
