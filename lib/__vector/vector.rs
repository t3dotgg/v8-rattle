//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/vector.h

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::include::v8_internal::StrongRootAllocator;
use crate::lib::__algorithm::copy::{
    __Cr___copy_T_T_T_122_18303, __Cr___copy_T_T_T_122_54d8b, __Cr___copy_T_T_T_122_79495, __Cr___copy_T_T_T_122_99031,
    __Cr___copy_T_T_T_122_a923d, __Cr___copy_T_T_T_122_ea8e7, __Cr___copy_T_T_T_122_f8cc5,
};
use crate::lib::__algorithm::copy_n::{
    __Cr___copy_n_T_isize_T_35_135c9, __Cr___copy_n_T_isize_T_35_39715, __Cr___copy_n_T_isize_T_35_40b45,
    __Cr___copy_n_T_isize_T_35_7baa3, __Cr___copy_n_T_isize_T_35_9bd7d, __Cr___copy_n_T_isize_T_35_a363f,
    __Cr___copy_n_T_isize_T_35_a3d21, __Cr___copy_n_T_isize_T_35_add29, __Cr___copy_n_T_isize_T_35_d0743,
};
use crate::lib::__algorithm::fill_n::fill_n_T_usize_T_67;
use crate::lib::__algorithm::move_::{__Cr_move__T_T_T_118_aa873, __Cr_move__T_T_T_118_c728d, __Cr_move__T_T_T_118_e2d17};
use crate::lib::__algorithm::move_backward::{
    __Cr_move_backward_T_T_T_128_1c0af, __Cr_move_backward_T_T_T_128_95c83, __Cr_move_backward_T_T_T_128_c8c41,
    __Cr_move_backward_T_T_T_128_cd9cb,
};
use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, __Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143};
use crate::lib::__hash_table::{__hash_const_iterator, __hash_node};
use crate::lib::__iterator::distance::{
    __Cr_distance_T_T_73_8171f, __Cr_distance_T_T_73_c1179, __Cr_distance_T_T_73_ce009, __Cr_distance_T_T_73_d2a2d,
    __Cr_distance_T_T_73_f178b,
};
use crate::lib::__iterator::next::{__Cr_next_T_isize_28_0b063, __Cr_next_T_isize_28_92ef5, __Cr_next_T_isize_28_989f9};
use crate::lib::__iterator::reverse_iterator::reverse_iterator;
use crate::lib::__iterator::wrap_iter::{
    __Cr_op_cmp_T_T_200_6820b, __Cr_op_eq_T_T_1f82b, __Cr_op_sub_T_T_218_d2053, __Cr_op_sub_T_T_218_e6543, __wrap_iter,
    op_eq_194,
};
use crate::lib::__memory::allocate_at_least::{
    __Cr___allocate_at_least_T_usize_45_7b1e9, __Cr___allocate_at_least_T_usize_45_a23df,
    __Cr___allocate_at_least_T_usize_45_d375d, __allocation_result,
};
use crate::lib::__memory::allocation_guard::__allocation_guard;
use crate::lib::__memory::allocator::{
    allocator, allocator_1e21, allocator_419f, allocator_array_f32_16, allocator_array_f32_8, allocator_array_f64_8,
    allocator_array_i16_16, allocator_array_i32_4, allocator_array_i8_16, allocator_array_i8_32,
    allocator_array_u16_16, allocator_array_u8_16, allocator_array_u8_32, allocator_array_usize_12,
    allocator_array_usize_4, allocator_array_usize_8, allocator_pair_const_UseCounterFeature_i32,
    allocator_pair_const_i32_i32, allocator_pair_const_i8_ptr_const_i8_ptr, allocator_pair_const_i8_ptr_i32,
    allocator_pair_const_usize_i32, allocator_pair_f64_usize, allocator_pair_i32_usize, allocator_pair_i8_i8,
    allocator_pair_isize_isize, allocator_pair_u32_f64, allocator_pair_u32_u32, allocator_pair_u32_u8,
    allocator_pair_usize_const_i8_ptr, allocator_pair_usize_u32, allocator_pair_usize_usize,
    allocator_pair_vector_i32_vector_i32, allocator_span_const_i8, allocator_string_view, allocator_tuple_string,
    op_eq,
};
use crate::lib::__memory::allocator_traits::{allocator_traits, allocator_traits_allocator_string};
use crate::lib::__memory::shared_ptr::{shared_ptr, weak_ptr};
use crate::lib::__memory::temp_value::__temp_value;
use crate::lib::__memory::uninitialized_algorithms::{
    __Cr___uninitialized_allocator_copy_T_T_T_T_370_02f2f, __Cr___uninitialized_allocator_copy_T_T_T_T_370_08dd9,
    __Cr___uninitialized_allocator_copy_T_T_T_T_370_19faf, __Cr___uninitialized_allocator_copy_T_T_T_T_370_39eed,
    __Cr___uninitialized_allocator_copy_T_T_T_T_370_3dee3, __Cr___uninitialized_allocator_copy_T_T_T_T_370_435e3,
    __Cr___uninitialized_allocator_copy_T_T_T_T_370_4c5fd, __Cr___uninitialized_allocator_copy_T_T_T_T_370_58785,
    __Cr___uninitialized_allocator_copy_T_T_T_T_370_652e5, __Cr___uninitialized_allocator_copy_T_T_T_T_370_6eba7,
    __Cr___uninitialized_allocator_copy_T_T_T_T_370_b5289, __Cr___uninitialized_allocator_copy_T_T_T_T_370_ca7af,
    __Cr___uninitialized_allocator_copy_T_T_T_T_370_ec447, __Cr___uninitialized_allocator_copy_T_T_T_T_370_eca37,
};
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, __Cr_unique_ptr_3dab3, __Cr_unique_ptr_80a71, __Cr_unique_ptr_Task_abff1,
    unique_ptr_i8_array, unique_ptr_u32, unique_ptr_u8_array,
};
use crate::lib::__optional::optional::{__Cr_optional_15d95, __Cr_optional_695cf};
use crate::lib::__split_buffer::{
    __Cr___split_buffer_03b59, __Cr___split_buffer_size_layout_1e79_b1e79, __Cr___split_buffer_size_layout_1fc79,
    __split_buffer__ConstructTransaction, __split_buffer_size_layout_409a, __split_buffer_size_layout_4cbd,
    __split_buffer_size_layout_a64d, __split_buffer_size_layout_fe78, __split_buffer_usize_3b9e,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{__Cr___tree_node_c55ed, __tree_const_iterator};
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__utility::exception_guard::{
    __Cr___make_exception_guard_T_135_366b1, __Cr___make_exception_guard_T_135_f6fbb, __exception_guard_exceptions,
    __exception_guard_noexceptions,
};
use crate::lib::__utility::pair::{
    __Cr_pair_fn_void_ptr_0232b, pair, pair_const_string_const_string, pair_const_string_f64, pair_const_string_usize,
    pair_const_string_view_i32, pair_const_u32_string, pair_span_const_u8_member, pair_span_const_u8_span_const_u8,
    pair_string_view_bool, pair_string_view_string_view,
};
use crate::lib::__vector::layout::{
    __Cr___vector_layout_98835, __Cr___vector_layout_a0653, __Cr___vector_layout_b587_cb587, __vector_layout_0051,
    __vector_layout_3c0c, __vector_layout_BigO_allocator_BigO, __vector_layout_JsType_allocator_JsType,
    __vector_layout_MemoryRegion_e210, __vector_layout_i32_allocator_i32, __vector_layout_string_allocator_string,
    __vector_layout_u16_allocator_u16,
};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::initializer_list::initializer_list;
use crate::lib::list::{__Cr_list_f801f, __list_node, list_ElementOfImplCorpusType, list_i32, list_tuple_i8};
use crate::lib::map::{__map_const_iterator, __map_iterator, map_i32_i32};
use crate::lib::set::set_i32;
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::stdexcept::{
    __Cr___throw_length_error_i8_ptr_ab1ed, __Cr___throw_length_error_i8_ptr_f58eb,
    __Cr___throw_out_of_range_i8_ptr_10fbe, __Cr___throw_out_of_range_i8_ptr_e8486,
};
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::tuple::{__Cr_tuple_39ed7, tuple_array_i32_4};
use crate::opaque::{JSDispatchHandleAliasTag, SharedFlagTag, __value_type};
use crate::src::base::address_region::AddressRegion;
use crate::src::base::flags::Flags;
use crate::src::base::platform::platform::OS_SharedLibraryAddress;
use crate::src::base::platform::platform_linux::MemoryRegion;
use crate::src::base::thread_id::ThreadId;
use crate::src::common::globals::WasmCodePointer;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::container_internal_raw_hash_set_iterator_4711d;
#[cfg(feature = "benchmarks")]
use crate::lib::__memory::unique_ptr::unique_ptr_Benchmark;
#[cfg(feature = "benchmarks")]
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::BenchmarkReporter_Run;
#[cfg(feature = "benchmarks")]
use crate::third_party::google_benchmark_chrome::src::include::benchmark::sysinfo::CPUInfo_CacheInfo;
#[cfg(feature = "benchmarks")]
use crate::third_party::google_benchmark_chrome::src::src::benchmark_api_internal::BenchmarkInstance;
#[cfg(feature = "benchmarks")]
use crate::third_party::google_benchmark_chrome::src::src::benchmark_runner::BenchmarkRunner;
#[cfg(feature = "builtins")]
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_Block_484a5, unique_ptr_CodeAssemblerLabel, unique_ptr_Handler};
#[cfg(feature = "cctest")]
use crate::lib::__memory::unique_ptr::{unique_ptr_ApiTestFuzzer, unique_ptr_MockTraceObject};
#[cfg(feature = "cctest")]
use crate::test_::cctest::cctest::RegisterThreadedTest;
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_api_interceptors::DefineNamedOwnICInterceptorConfig;
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_api_stack_traces::{DynamicScriptCompiledEvent, PersistentScriptData};
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_disasm_regex_helper::RegexParser_SymbolVectorElem;
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_lockers::JoinableThread;
#[cfg(feature = "debug_helper")]
use crate::lib::__memory::unique_ptr::{unique_ptr_ObjectProperty, unique_ptr_StructProperty};
#[cfg(feature = "debug_helper")]
use crate::tools::debug_helper::debug_helper::{ObjectProperty, StructProperty};
#[cfg(feature = "debug_helper")]
use crate::tools::debug_helper::get_object_properties::TypedObject;
#[cfg(feature = "redline")]
use crate::experimental::redline::base::json_parser::JsonValue;
#[cfg(feature = "redline")]
use crate::experimental::redline::commands::roundtrip_command::FileResult;
#[cfg(feature = "redline")]
use crate::experimental::redline::commands::selftest_selection::FakeComponent;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::builder::{Builder_MemberSlot, Builder_Slot, Variable};
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::component::Component;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::environment::{
    ArgSpec, BuiltinFunction, BuiltinGlobal, BuiltinType, DiscoveredApi, DiscoveredMember, EnumList,
    Environment_DiscoveredSignatureEntry, NativeFunction, OptionKey, OptionsBag,
};
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::program::Program;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::selection::ParamSpec;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::tunable::Tunable;
#[cfg(feature = "redline")]
use crate::experimental::redline::corpus::corpus::RarityState_Entry;
#[cfg(feature = "redline")]
use crate::experimental::redline::engine::amplifier::{AmplifyStrategyInfo, Rule};
#[cfg(feature = "redline")]
use crate::experimental::redline::engine::fuzzer::Fuzzer_TargetFlagEntry;
#[cfg(feature = "redline")]
use crate::experimental::redline::exec::coverage::{CoverageMap_Region, CoverageMap_WatchRun};
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::arena::{Arena_Destructor, Arena_Segment};
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::{
    Expression, Identifier, Node, Statement, SwitchCase, TemplateElement, VariableDeclarator,
};
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::parser::Parser_FunctionState;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::printer::NodeSpan;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::scope::{
    Binding, Scope, ScopeBuilder_AnnexBFunction, ScopeBuilder_PendingReference,
};
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::api_generators::{ApiGenerator, HostObject, Param};
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::codegen::CodeGen_BooleanMethodCall_Candidate;
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::generator::{GenContext, Generator};
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::generators::{GenReturnOverride_Accessor, GenReturnOverride_Receiver};
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::members::ClassMemberPlan_Member;
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::shapes_generators::ShapesGenerator;
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::values_generators::ViewInfo;
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::wasm_module::{WasmBuilder_Global, WasmSignature};
#[cfg(feature = "redline")]
use crate::experimental::redline::minimizer::minimizer::{ExpressionSimplifier_Slot, Reducer};
#[cfg(feature = "redline")]
use crate::experimental::redline::mutators::explore::{ExploreArg, ExploreProbe};
#[cfg(feature = "redline")]
use crate::experimental::redline::mutators::mutator::Mutator;
#[cfg(feature = "redline")]
use crate::experimental::redline::mutators::probing::Hit;
#[cfg(feature = "redline")]
use crate::lib::__memory::allocator::{allocator_ProgramPtr, allocator_ab0e, allocator_pair_Slot_Statement_ptr};
#[cfg(feature = "redline")]
use crate::lib::__memory::unique_ptr::{unique_ptr_Generator, unique_ptr_Mutator, unique_ptr_Reducer, unique_ptr_Worker};
#[cfg(feature = "redline")]
use crate::lib::__split_buffer::{__split_buffer_51ae, __split_buffer_size_layout_7087};
#[cfg(feature = "redline")]
use crate::lib::__utility::pair::{pair_string_JsonValue, pair_string_view_Expression_ptr};
#[cfg(feature = "redline")]
use crate::lib::__vector::layout::__vector_layout_27ac;
#[cfg(feature = "shell")]
use crate::lib::__memory::unique_ptr::unique_ptr_SerializationData;
#[cfg(feature = "shell")]
use crate::lib::__tree::__tree_iterator_c53f;
#[cfg(feature = "shell")]
use crate::lib::__utility::pair::{pair_Global_String__Global_Module, pair_const_string_Counter_ptr};
#[cfg(feature = "shell")]
use crate::lib::third_party::partition_alloc::src::partition_alloc::internal_allocator_forward::InternalAllocator;
#[cfg(feature = "shell")]
use crate::lib::third_party::partition_alloc::src::partition_alloc::scheduler_loop_quarantine::SchedulerLoopQuarantineBranch_QuarantineSlot;
#[cfg(feature = "shell")]
use crate::lib::tuple::tuple_Global_Promise_67ea;
#[cfg(feature = "shell")]
use crate::src::d8::async_hooks_wrapper::AsyncHooksWrap;
#[cfg(feature = "shell")]
use crate::src::d8::d8::{BundlePart, Realm, TryExecuteBundle_ExecutionItem};
#[cfg(feature = "testing")]
use crate::lib::__filesystem::path::path;
#[cfg(feature = "testing")]
use crate::lib::__memory::allocator::allocator_pair_WasmValue_WasmValue;
#[cfg(feature = "testing")]
use crate::lib::__memory::unique_ptr::{unique_ptr_SetupGlobalTask, unique_ptr_WasmFunctionCompiler};
#[cfg(feature = "testing")]
use crate::lib::__split_buffer::__split_buffer_size_layout_1cef;
#[cfg(feature = "testing")]
use crate::lib::__vector::layout::__vector_layout_0ef9;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::ExpectationBase;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Environment, TestEventListener, TestInfo, TestProperty, TestSuite,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    Matcher, MatcherDescriberInterface, Matcher_f37d, Matcher_string_ref,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    ParamGenerator, ParameterizedTestSuiteInfoBase, ParameterizedTestSuiteInfo_InstantiationInfo, TestParamInfo,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::src::gtest_internal::TraceInfo;
#[cfg(feature = "testing")]
use crate::tools::wasm::module_inspector::InstructionStatistics_Entry;
#[cfg(feature = "tests")]
use crate::test_::common::collector::Collector_Chunk;
#[cfg(feature = "torque_base")]
use crate::lib::__memory::allocator::{allocator_6962, allocator_pair_TorqueMacro_ptr_SourceId};
#[cfg(feature = "torque_base")]
use crate::lib::__memory::unique_ptr::{
    unique_ptr_AggregateType, unique_ptr_AstNode, unique_ptr_Binding_LocalLabel, unique_ptr_Binding_LocalValue,
    unique_ptr_BitFieldStructType, unique_ptr_Declarable, unique_ptr_InstanceTypeTree, unique_ptr_Namespace,
    unique_ptr_Rule, unique_ptr_Symbol, unique_ptr_Type,
};
#[cfg(feature = "torque_base")]
use crate::lib::__utility::pair::{pair_GenericCallable_ptr_string, pair_const_string_JsonValue};
#[cfg(feature = "torque_base")]
use crate::lib::map::JsonObject;
#[cfg(feature = "torque_base")]
use crate::src::torque::ast::{
    Annotation, BitFieldDeclaration, ClassFieldExpression, ConditionalAnnotation, Declaration, EnumDescription,
    EnumDescription_Entry, GenericParameter, LabelAndTypes, NameAndExpression, NameAndTypeExpression,
    StructFieldExpression, TryHandler, TypeExpression, TypeswitchCase,
};
#[cfg(feature = "torque_base")]
use crate::src::torque::copies::lib::__vector::vector::vector_ObjectSlotKind;
#[cfg(feature = "torque_base")]
use crate::src::torque::cpp_builder::{Function_Parameter, TemplateParameter};
#[cfg(feature = "torque_base")]
use crate::src::torque::declarable::{
    Builtin, Declarable, ExternMacro, GenericCallable, GenericType, Macro, Method, Namespace, RuntimeFunction,
    TorqueMacro, TypeAlias, TypeConstraint,
};
#[cfg(feature = "torque_base")]
use crate::src::torque::earley_parser::{Item, MatchedInput, ParseResult, Symbol};
#[cfg(feature = "torque_base")]
use crate::src::torque::global_context::GlobalContext_KytheInlineMetadata;
#[cfg(feature = "torque_base")]
use crate::src::torque::implementation_visitor::LocalLabel;
#[cfg(feature = "torque_base")]
use crate::src::torque::instructions::{DefinitionLocation, Instruction};
#[cfg(feature = "torque_base")]
use crate::src::torque::source_positions::{SourceId, SourcePosition};
#[cfg(feature = "torque_base")]
use crate::src::torque::torque_compiler::TorqueCompilationUnit;
#[cfg(feature = "torque_base")]
use crate::src::torque::torque_parser::EnumEntry;
#[cfg(feature = "torque_base")]
use crate::src::torque::types::{
    AggregateType, BitField, BuiltinPointerType, ClassType, Field, LabelDeclaration, ObjectSlotKind, Signature, Type,
    TypeChecker, VisitResult,
};
#[cfg(feature = "torque_base")]
use crate::src::torque::utils::TorqueMessage;
#[cfg(feature = "unittests")]
use crate::experimental::fuzztests::modules_fuzztest::{
    DriverActionSpec, EdgeSpec, ModuleGraphSpec, SourceModuleSpec, StmtSpec, ThenExportSpec,
};
#[cfg(feature = "unittests")]
use crate::include::cppgc::member::BasicMember_const_GCed_a77d;
#[cfg(feature = "unittests")]
use crate::include::cppgc::persistent::{
    BasicPersistent_GCed_131072_161b, BasicPersistent_GCed_240_StrongPersistentPolicy,
    BasicPersistent_GCed_8_StrongPersistentPolicy,
};
#[cfg(feature = "unittests")]
use crate::lib::__algorithm::copy_n::__Cr___copy_n_T_isize_T_35_ee383;
#[cfg(feature = "unittests")]
use crate::lib::__algorithm::move_backward::__Cr_move_backward_T_T_T_128_7798d;
#[cfg(feature = "unittests")]
use crate::lib::__iterator::distance::distance_iterator;
#[cfg(feature = "unittests")]
use crate::lib::__memory::allocator::{
    __Cr_allocator_InstantiationInfo_1058b, __Cr_allocator_InstantiationInfo_1c79e,
    __Cr_allocator_InstantiationInfo_2600a, __Cr_allocator_InstantiationInfo_272bc,
    __Cr_allocator_InstantiationInfo_2ca35, __Cr_allocator_InstantiationInfo_43040,
    __Cr_allocator_InstantiationInfo_4a470, __Cr_allocator_InstantiationInfo_4c001,
    __Cr_allocator_InstantiationInfo_4c1fc, __Cr_allocator_InstantiationInfo_4cebd,
    __Cr_allocator_InstantiationInfo_4d724, __Cr_allocator_InstantiationInfo_4e9d8,
    __Cr_allocator_InstantiationInfo_57bc6, __Cr_allocator_InstantiationInfo_60d85,
    __Cr_allocator_InstantiationInfo_6e622, __Cr_allocator_InstantiationInfo_6feea,
    __Cr_allocator_InstantiationInfo_77d43, __Cr_allocator_InstantiationInfo_8782a,
    __Cr_allocator_InstantiationInfo_9bea0, __Cr_allocator_InstantiationInfo_a0773,
    __Cr_allocator_InstantiationInfo_b09ba, __Cr_allocator_InstantiationInfo_b4e96,
    __Cr_allocator_InstantiationInfo_c0681, __Cr_allocator_InstantiationInfo_c19dc,
    __Cr_allocator_InstantiationInfo_c37ff, __Cr_allocator_InstantiationInfo_c462e,
    __Cr_allocator_InstantiationInfo_c6a93, __Cr_allocator_InstantiationInfo_ccda7,
    __Cr_allocator_InstantiationInfo_d04da, __Cr_allocator_InstantiationInfo_d342d,
    __Cr_allocator_InstantiationInfo_e6f6c, __Cr_allocator_InstantiationInfo_e7b66,
    __Cr_allocator_InstantiationInfo_f7089, __Cr_allocator_StackEntry_3462a, allocator_0420, allocator_375c,
    allocator_3db1, allocator_75ea, allocator_77ff, allocator_AnyInvocable_fn, allocator_DictionaryEntry_string,
    allocator_Matcher_BasicBlock_ptr_ref, allocator_Matcher_Node_ptr_ref, allocator_Matcher_u16_ref,
    allocator_Matcher_u32_ref, allocator_Matcher_u8_ref, allocator_SharedFlag, allocator_array_Simd128_2,
    allocator_array_Simd128_3, allocator_array_Simd128_4, allocator_ce71, allocator_optional_ASTNode,
    allocator_pair_HeapObjectHeader_ptr_bool, allocator_tuple_tuple_CopyableAny,
};
#[cfg(feature = "unittests")]
use crate::lib::__memory::shared_ptr::{
    __Cr_shared_ptr_TestInfo_012c5, __Cr_shared_ptr_TestInfo_01db1, __Cr_shared_ptr_TestInfo_03b8b,
    __Cr_shared_ptr_TestInfo_22a01, __Cr_shared_ptr_TestInfo_26190, __Cr_shared_ptr_TestInfo_292c7,
    __Cr_shared_ptr_TestInfo_32115, __Cr_shared_ptr_TestInfo_36875, __Cr_shared_ptr_TestInfo_42626,
    __Cr_shared_ptr_TestInfo_47978, __Cr_shared_ptr_TestInfo_48e9b, __Cr_shared_ptr_TestInfo_4a05c,
    __Cr_shared_ptr_TestInfo_58c94, __Cr_shared_ptr_TestInfo_70141, __Cr_shared_ptr_TestInfo_89a4d,
    __Cr_shared_ptr_TestInfo_8fbc1, __Cr_shared_ptr_TestInfo_906d9, __Cr_shared_ptr_TestInfo_99cfa,
    __Cr_shared_ptr_TestInfo_9a36f, __Cr_shared_ptr_TestInfo_a4087, __Cr_shared_ptr_TestInfo_a4fb9,
    __Cr_shared_ptr_TestInfo_ac99e, __Cr_shared_ptr_TestInfo_ace03, __Cr_shared_ptr_TestInfo_acf37,
    __Cr_shared_ptr_TestInfo_b1149, __Cr_shared_ptr_TestInfo_b693c, __Cr_shared_ptr_TestInfo_d00de,
    __Cr_shared_ptr_TestInfo_d1edd, __Cr_shared_ptr_TestInfo_dd7a5, __Cr_shared_ptr_TestInfo_e090a,
    __Cr_shared_ptr_TestInfo_e1c50, __Cr_shared_ptr_TestInfo_e733f, __Cr_shared_ptr_TestInfo_f29e3,
};
#[cfg(feature = "unittests")]
use crate::lib::__memory::uninitialized_algorithms::{
    __Cr___uninitialized_allocator_copy_T_T_T_T_370_50ef7, __Cr___uninitialized_allocator_copy_T_T_T_T_370_7b045,
    __Cr___uninitialized_allocator_copy_T_T_T_T_370_7b49b, __Cr___uninitialized_allocator_copy_T_T_T_T_370_bab19,
    __Cr___uninitialized_allocator_copy_T_iterator_iterator_T_370_4426f,
    __Cr___uninitialized_allocator_copy_T_iterator_iterator_T_370_8f58f,
};
#[cfg(feature = "unittests")]
use crate::lib::__memory::unique_ptr::{
    unique_ptr_6b6d, unique_ptr_9903, unique_ptr_ConcurrentAllocationThread, unique_ptr_DeserializeThread,
    unique_ptr_IdentityMapOnClientThread, unique_ptr_InfiniteLooperThread, unique_ptr_IsolateAllocatingThread,
    unique_ptr_MergeThread, unique_ptr_MutexTestThread, unique_ptr_SharedFixedArrayAllocationThread,
    unique_ptr_SharedMapSpaceAllocationThread, unique_ptr_SharedOldSpaceAllocationThread,
    unique_ptr_TestingAssemblerBuffer, unique_ptr_b3bc, unique_ptr_c1d7, unique_ptr_c5fa,
};
#[cfg(feature = "unittests")]
use crate::lib::__optional::optional::__optional_move_base_ASTNode_0;
#[cfg(feature = "unittests")]
use crate::lib::__utility::pair::{
    pair_3bd7, pair_const_string_Value, pair_fn_const_void_ptr, pair_span_const_u8_9d38, pair_string_ByteSize,
    pair_string_Regexp_ptr,
};
#[cfg(feature = "unittests")]
use crate::lib::json::value::Value;
#[cfg(feature = "unittests")]
use crate::lib::list::{
    list_6dd3, list_98dd, list_CopyableAny, list_c7b7, list_c801, list_db77, list_ff33,
    list_tuple_ElementOfImplCorpusType_u8, list_tuple_string_CopyableAny, list_tuple_u8_ElementOfImplCorpusType,
};
#[cfg(feature = "unittests")]
use crate::lib::map::map_string_Value;
#[cfg(feature = "unittests")]
use crate::lib::third_party::abseil_cpp::absl::flags::parse::UnrecognizedFlag;
#[cfg(feature = "unittests")]
use crate::lib::third_party::abseil_cpp::absl::functional::any_invocable::AnyInvocable;
#[cfg(feature = "unittests")]
use crate::lib::third_party::abseil_cpp::absl::functional::internal::any_invocable::{CoreImpl_0_void_ce91, Impl};
#[cfg(feature = "unittests")]
use crate::lib::tuple::{
    tuple_1705, tuple_225c, tuple_292b, tuple_4b37, tuple_59c5, tuple_5abf, tuple_5bd2, tuple_7018, tuple_7caf,
    tuple_8356, tuple_8723, tuple_ASTNode_CopyableAny_CopyableAny, tuple_CopyableAny_7dda,
    tuple_CopyableAny_CopyableAny, tuple_CopyableAny_aefe, tuple_ElementOfImplCorpusType_u8, tuple_ParameterType_i32,
    tuple_ValueType_SharedFlag, tuple_ValueType_bool_SharedFlag, tuple_WasmOpcode_25df, tuple_WasmOpcode_7741,
    tuple_WasmOpcode_913c, tuple_WasmOpcode_Float32, tuple_WasmOpcode_Float32_Float32, tuple_WasmOpcode_ca5a,
    tuple_array_Simd128_4_a123, tuple_b38f, tuple_bool_bool, tuple_c20e, tuple_ce01, tuple_cefd,
    tuple_const_i8_ptr_i32, tuple_d5eb, tuple_d73d, tuple_f893, tuple_fff1, tuple_i32_TestCaseData,
    tuple_i32_i32_tuple_i32, tuple_i32_i32_vector_u8, tuple_i32_i32_vector_u8_bool, tuple_list_i32_list_i32,
    tuple_set_i32_set_i32, tuple_string_CopyableAny, tuple_string_Flags_vector_u16, tuple_string_Flags_vector_u8,
    tuple_string_string, tuple_u8_ElementOfImplCorpusType, tuple_vector_i32_i32,
};
#[cfg(feature = "unittests")]
use crate::lib::variant::{
    variant_00fe, variant_CopyableAny_dc04, variant_CopyableAny_f486, variant_FunctionType_a37b, variant_d3fa,
    variant_e1d0, variant_ede0,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::logging_unittest::TestClass1;
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::utils::random_number_generator_unittest::RandomNumberGeneratorTest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::backend::instruction_sequence_unittest::{
    InstructionSequenceTest_BlockCompletion, InstructionSequenceTest_LoopData,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::backend::turboshaft_instruction_selector_unittest::{
    TurboshaftInstructionSelectorAddSub128Test, TurboshaftInstructionSelectorBranchIfOverflowTest,
    TurboshaftInstructionSelectorChangeInt32ToInt64Test, TurboshaftInstructionSelectorChangeUint32ToUint64Test,
    TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test, TurboshaftInstructionSelectorMemoryAccessTest,
    TurboshaftInstructionSelectorSIMDArchShuffleTest, TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
    TurboshaftInstructionSelectorSIMDSwizzleConstantTest, TurboshaftInstructionSelectorTestWithParam_MachineType,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::common_operator_unittest::{CommonSharedOperatorTest, SharedOperator};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::js_operator_unittest::JSSharedOperatorTest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::machine_operator_unittest::{MachineLoadOperatorTest, MachineStoreOperatorTest};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::regalloc::register_allocator_unittest::SlotConstraintTest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::simplified_operator_unittest::{
    PureOperator, SimplifiedElementAccessOperatorTest, SimplifiedPureOperatorTest,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::loop_unrolling_analyzer_unittest::{
    BoundedLoop, BoundedPartialLoop, LoopUnrollingAnalyzerPartialUnrollTest, LoopUnrollingAnalyzerSmallLoopTest,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::x64::turboshaft_instruction_selector_x64_unittest::{
    AddOrSub128, ArchShuffle, BinaryOperation, LoadWithToInt64Extension, MachInst2, MemoryAccess, OverflowBinopOp,
    ShuffleWithZeroInput, SwizzleConstants,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::list::list_24c3;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::variant::{variant_09ab, variant_1f78, variant_NumType_RefType};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    Matcher_TryAbortResult_ref, Matcher_i32_ref,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::execution::microtask_queue_unittest::{MicrotaskQueueTest, MicrotaskQueueTestConfig};
#[cfg(feature = "unittests")]
use crate::test_::unittests::flags::flag_definitions_unittest::{ExperimentalFlagImplicationTest, FlagAndName};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::allocation_unittest::TestAllocationSampler_Allocation;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::free_list_unittest::Block;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::EphemeronKey;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::global_handles_unittest::TracedReferenceWrapper;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::heap_unittest::{
    HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
    HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
    Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::inner_pointer_resolution_unittest::InnerPointerResolutionTest_ObjectRequest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::safepoint_unittest::{ParkedThread, RunningThread};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::strong_root_allocator_unittest::StrongRootAllocatorTest_VectorOfStructNotRetained_Test_TestBody_Wrapped;
#[cfg(feature = "unittests")]
use crate::test_::unittests::interpreter::bytecode_generator_unittest::{BytecodeGeneratorTest, GoldenCase};
#[cfg(feature = "unittests")]
use crate::test_::unittests::interpreter::bytecode_register_optimizer_unittest::BytecodeRegisterOptimizerTest_RegisterTransfer;
#[cfg(feature = "unittests")]
use crate::test_::unittests::interpreter::source_positions_unittest::{SourcePositionTest, TestCaseData};
#[cfg(feature = "unittests")]
use crate::test_::unittests::parser::scanner_streams_unittest::ChunkSource_Chunk;
#[cfg(feature = "unittests")]
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::{
    SnapshotScopeId, SnapshotSourceScopeData, VariableDefinition,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::sandbox::bytecode_verifier_unittest::BytecodeVerifierForbiddenRuntimeFunctionTest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::snapshot::serialize_unittest::InternalFieldData;
#[cfg(feature = "unittests")]
use crate::test_::unittests::strings::shared_strings_unittest::{OneByteResource, TwoByteResource};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::function_body_decoder_unittest::{
    FunctionBodyDecoderTestAtomicInvalid, FunctionBodyDecoderTestAtomicInvalidPacked,
    FunctionBodyDecoderTestAtomicRMWInvalid, FunctionBodyDecoderTestOnBothMemoryTypes, FunctionBodyDecoderTestTable64,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::liftoff_inspection_unittest::DebugSideTableEntry;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::memory_protection_unittest::ParameterizedMemoryProtectionTestWithSignalHandling;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{FuzzBinopOp, FuzzExtMulPairwiseTree};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::trap_handler_native_unittest::{TrapHandlerStyle, TrapHandlerTest};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{
    ArrayType, FieldType, FunctionType, NumType, RecursionGroup, RefType, StructType, SubType, ValType,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::wasm_breakpoints_unittest::{
    BreakHandler_BreakPoint, CollectValuesBreakHandler_BreakpointValues,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::wasm_usecounters::{CompileType, WasmUseCounterTest};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::{
    RegexpDFA_Edge, RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter, RegexpDFA_State,
    RegexpDFA_State_StateTransition,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::io::FilePathAndData;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::FuzzTestFuzzerImpl_Input;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;
#[cfg(feature = "unittests")]
use crate::third_party::inspector_protocol::crdtp::cbor_test::{
    EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
    EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
    EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
    EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
};
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::parse::{Frame, Splice};
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::prefilter::Prefilter;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::prefilter_tree::PrefilterTree_Entry;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::prog::Prog_Inst;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::re2::RE2;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::regexp::{Regexp, RuneRange};
#[cfg(feature = "v8")]
use crate::experimental::redline::core_::builder::{KnownKey, PrivateName};
#[cfg(feature = "v8")]
use crate::gen_::src::inspector::protocol::Protocol::{DictionaryValue, ValueParserHandler_ContainerState};
#[cfg(feature = "v8")]
use crate::include::cppgc::cross_thread_persistent::BasicCrossThreadPersistent;
#[cfg(feature = "v8")]
use crate::include::cppgc::custom_space::CustomSpaceIndex;
#[cfg(feature = "v8")]
use crate::include::cppgc::heap_statistics::{
    HeapStatistics_ObjectStatsEntry, HeapStatistics_PageStatistics, HeapStatistics_SpaceStatistics,
};
#[cfg(feature = "v8")]
use crate::include::cppgc::internal::pointer_policies::{
    StrongCrossThreadPersistentPolicy, StrongPersistentPolicy, WeakCrossThreadPersistentPolicy, WeakPersistentPolicy,
};
#[cfg(feature = "v8")]
use crate::include::cppgc::persistent::BasicPersistent;
#[cfg(feature = "v8")]
use crate::include::v8_array_buffer::{ArrayBuffer, BackingStore, SharedArrayBuffer};
#[cfg(feature = "v8")]
use crate::include::v8_callbacks::JitCodeEvent_line_info_t;
#[cfg(feature = "v8")]
use crate::include::v8_container::Array;
#[cfg(feature = "v8")]
use crate::include::v8_context::Context;
#[cfg(feature = "v8")]
use crate::include::v8_debug::{StackTrace_ScriptData, StackTrace_ScriptIdAndContext};
#[cfg(feature = "v8")]
use crate::include::v8_function::Function;
#[cfg(feature = "v8")]
use crate::include::v8_inspector::{V8StackFrame, V8StackTraceId, V8URLBreakpoint};
#[cfg(feature = "v8")]
use crate::include::v8_local_handle::{Local, LocalUnchecked};
#[cfg(feature = "v8")]
use crate::include::v8_message::Message;
#[cfg(feature = "v8")]
use crate::include::v8_metrics::{
    GarbageCollectionFullMainThreadIncrementalMark, GarbageCollectionFullMainThreadIncrementalSweep,
    Recorder_ContextId, WasmModuleCompiled, WasmModuleDecoded, WasmModuleInstantiated,
};
#[cfg(feature = "v8")]
use crate::include::v8_object::Object;
#[cfg(feature = "v8")]
use crate::include::v8_persistent_handle::Global;
#[cfg(feature = "v8")]
use crate::include::v8_primitive::String_;
#[cfg(feature = "v8")]
use crate::include::v8_profiler::{
    AllocationProfile_Allocation, AllocationProfile_Node, AllocationProfile_Sample, CpuProfileDeoptFrame,
    CpuProfileDeoptInfo, CpuProfileNode, CpuProfileNode_LineTick, HeapStatsUpdate,
};
#[cfg(feature = "v8")]
use crate::include::v8_script::{Module, ScriptCompiler_FlexibleExternalSourceStream_Chunk};
#[cfg(feature = "v8")]
use crate::include::v8_snapshot::StartupData;
#[cfg(feature = "v8")]
use crate::include::v8_traced_handle::TracedReference;
#[cfg(feature = "v8")]
use crate::include::v8_unwinder::MemoryRange;
#[cfg(feature = "v8")]
use crate::include::v8_wasm::{CompiledWasmModule, WasmModuleObject};
#[cfg(feature = "v8")]
use crate::lib::__memory::allocator::{
    __Cr_allocator_Segment_030b8, __Cr_allocator_Segment_15938, __Cr_allocator_Segment_396e8,
    __Cr_allocator_Segment_87a5c, __Cr_allocator_StackEntry_e0a67, allocator_1ee2, allocator_772a, allocator_9892,
    allocator_Declaration, allocator_JSDispatchHandle, allocator_Local, allocator_SmallVector_OpIndex_2,
    allocator_TaggedImpl_1_usize, allocator_Variable_ptr, allocator_a281, allocator_pair_OpIndex_Type,
    allocator_pair_VariableProxy_ptr_i32, allocator_pair_Variable_ptr_Variable_ptr, allocator_pair_i32_Label_ptr,
    allocator_pair_i32_String16, allocator_pair_i32_ValueNode_ptr, allocator_pair_usize_NormalPage_ptr,
    allocator_shared_ptr_Global_Value, allocator_ssub_match,
};
#[cfg(feature = "v8")]
use crate::lib::__memory::uninitialized_algorithms::__Cr___uninitialized_allocator_copy_T_T_T_T_370_09ec1;
#[cfg(feature = "v8")]
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_CallFrame_2b440, __Cr_unique_ptr_CallFrame_bd9ae, __Cr_unique_ptr_Domain_886c1,
    __Cr_unique_ptr_Domain_c2cac, __Cr_unique_ptr_Inspectable_231ba, __Cr_unique_ptr_PropertyDescriptor_dfb65,
    __Cr_unique_ptr_RemoteObject_46b3c, __Cr_unique_ptr_SearchMatch_25ae3, __Cr_unique_ptr_SearchMatch_f5056,
    unique_ptr_AsyncCompileJob, unique_ptr_BaseSpace, unique_ptr_BlockVector, unique_ptr_BreakLocation,
    unique_ptr_CachedData, unique_ptr_CallArgument, unique_ptr_CollectGarbageCallback,
    unique_ptr_CompilationEventCallback, unique_ptr_ConsumeCodeCacheTask, unique_ptr_CoverageRange,
    unique_ptr_CpuProfile, unique_ptr_CustomSpaceBase, unique_ptr_DebugSymbols, unique_ptr_DictionaryValue,
    unique_ptr_EntryPreview, unique_ptr_Evacuator, unique_ptr_FunctionCoverage, unique_ptr_HeapSnapshot,
    unique_ptr_InternalPropertyDescriptor, unique_ptr_Location, unique_ptr_LocationRange, unique_ptr_Node,
    unique_ptr_ParallelItem, unique_ptr_PositionTickInfo, unique_ptr_PrivatePropertyDescriptor, unique_ptr_ProfileNode,
    unique_ptr_PropertyPreview, unique_ptr_QueueImpl, unique_ptr_ResolvedBreakpoint,
    unique_ptr_SamplingHeapProfileNode, unique_ptr_SamplingHeapProfileSample, unique_ptr_Scavenger, unique_ptr_Scope,
    unique_ptr_ScriptCoverage, unique_ptr_ScriptPosition, unique_ptr_StackMemory, unique_ptr_TaskState,
    unique_ptr_TraceBufferChunk, unique_ptr_TurbofanCompilationJob, unique_ptr_UpdatingItem,
    unique_ptr_V8DebuggerScript, unique_ptr_Value, unique_ptr_WasmCode, unique_ptr_WorkerThread,
    unique_ptr_array_PersistentNode_256,
};
#[cfg(feature = "v8")]
use crate::lib::__split_buffer::{
    __split_buffer_5486, __split_buffer_size_layout_031f, __split_buffer_size_layout_2531,
    __split_buffer_size_layout_4428, __split_buffer_size_layout_5f93, __split_buffer_size_layout_794f,
    __split_buffer_size_layout_97c0, __split_buffer_size_layout_9810, __split_buffer_size_layout_c7cd,
};
#[cfg(feature = "v8")]
use crate::lib::__thread::thread::thread;
#[cfg(feature = "v8")]
use crate::lib::__tree::{__tree_const_iterator_19bc, __tree_const_iterator_d5e7};
#[cfg(feature = "v8")]
use crate::lib::__utility::pair::{
    __Cr_pair_fn_void_ptr_77475, __Cr_pair_fn_void_ptr_b2c61, __Cr_pair_u32_UnresolvedForwardRef_55b09,
    __Cr_pair_u32_UnresolvedForwardRef_a616e, pair_1640, pair_41d9, pair_9527, pair_Global_Context_const_i8_ptr,
    pair_Handle_Object_Handle_Object, pair_JSDispatchHandle_u16, pair_Literal_ptr_7e99, pair_Literal_ptr_f5fa,
    pair_a11d, pair_shared_ptr_NativeModule_bool, pair_span_const_u8_f2cd, pair_u32_CallTargetVector,
};
#[cfg(feature = "v8")]
use crate::lib::__vector::layout::{
    __vector_layout_759e, __vector_layout_8292, __vector_layout_CoverageBlock_ddf2,
    __vector_layout_CoverageScript_bc35, __vector_layout_Position_allocator_Position,
    __vector_layout_SpillSlotInfo_b428, __vector_layout_String16_allocator_String16,
    __vector_layout_WasmTag_allocator_WasmTag,
};
#[cfg(feature = "v8")]
use crate::lib::__vector::vector_bool::vector_bool;
#[cfg(feature = "v8")]
use crate::lib::regex::{__state_i8, sub_match};
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::measunit::MeasureUnit;
#[cfg(feature = "v8")]
use crate::lib::tuple::{
    tuple_Flag_ptr_Flag_ptr, tuple_Tagged_HeapObject_SlotType_usize, tuple_const_i8_ptr_0dbc, tuple_const_i8_ptr_601b,
    tuple_u32_u32_u32,
};
#[cfg(feature = "v8")]
use crate::lib::unordered_map::unordered_map_9342;
#[cfg(feature = "v8")]
use crate::lib::variant::{
    variant_ElementOfImplCorpusType_i32, variant_ElementOfImplCorpusType_u32, variant_ExitCodeT_SignalT,
    variant_GenericKind_u32, variant_HistogramUpdate_4b84, variant_WasmValue_PrintSymbol, variant_i32_string,
    variant_i8_ElementOfImplCorpusType,
};
#[cfg(feature = "v8")]
use crate::src::api::api::FastIterateArray_Entry;
#[cfg(feature = "v8")]
use crate::src::ast::ast::{FunctionLiteral, VariableProxy};
#[cfg(feature = "v8")]
use crate::src::base::discriminated_union::DiscriminatedUnion_f0d8;
#[cfg(feature = "v8")]
use crate::src::base::hashmap_entry::TemplateHashMapEntry_d008;
#[cfg(feature = "v8")]
use crate::src::base::small_vector::base_SmallVector_fb147;
#[cfg(feature = "v8")]
use crate::src::base::strong_alias::StrongAlias;
#[cfg(feature = "v8")]
use crate::src::base::unique_array::UniqueArray;
#[cfg(feature = "v8")]
use crate::src::base::vector::base_Vector_d161b;
#[cfg(feature = "v8")]
use crate::src::baseline::baseline_batch_compiler::BaselineCompilerTask;
#[cfg(feature = "v8")]
use crate::src::codegen::assembler::JumpOptimizationInfo_JumpInfo;
#[cfg(feature = "v8")]
use crate::src::codegen::background_merge_task::BackgroundMergeTask_NewCompiledDataForCachedSfi;
#[cfg(feature = "v8")]
use crate::src::codegen::code_comments::CodeCommentEntry;
#[cfg(feature = "v8")]
use crate::src::codegen::compiler::{DeferredFinalizationJobData, FinalizeUnoptimizedCompilationData};
#[cfg(feature = "v8")]
use crate::src::codegen::jump_table_info::JumpTableInfoEntry;
#[cfg(feature = "v8")]
use crate::src::codegen::label::Label;
#[cfg(feature = "v8")]
use crate::src::codegen::machine_type::MachineType;
#[cfg(feature = "v8")]
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo_InlinedFunctionHolder;
#[cfg(feature = "v8")]
use crate::src::codegen::source_position::SourcePositionInfo;
#[cfg(feature = "v8")]
use crate::src::codegen::source_position_table::PositionTableEntry;
#[cfg(feature = "v8")]
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
#[cfg(feature = "v8")]
use crate::src::common::simd128::Simd128;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, ConstantOperand, InstructionOperand, LocationOperand, MoveOperands,
};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction_selector_impl::CaseInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::code_assembler::{CodeAssemblerExceptionHandlerLabel, CodeAssemblerLabel};
#[cfg(feature = "v8")]
use crate::src::compiler::compilation_dependencies::CompilationDependency;
#[cfg(feature = "v8")]
use crate::src::compiler::feedback_source::FeedbackSource;
#[cfg(feature = "v8")]
use crate::src::compiler::node::Edge;
#[cfg(feature = "v8")]
use crate::src::compiler::operator::Operator;
#[cfg(feature = "v8")]
use crate::src::compiler::persistent_map::compiler_PersistentMap_7814f;
#[cfg(feature = "v8")]
use crate::src::compiler::raw_machine_assembler::RawMachineAssembler_MakeReschedulable_LoopHeader;
#[cfg(feature = "v8")]
use crate::src::compiler::schedule::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::compiler::simplified_operator::ElementAccess;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::OpIndex;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::turbolev_graph_builder::GraphBuildingNodeProcessor_GeneratorSplitEdge;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::types::{FloatType, WordType};
#[cfg(feature = "v8")]
use crate::src::compiler::zone_stats::ZoneStats_StatsScope;
#[cfg(feature = "v8")]
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::LazyCompileDispatcher_Job;
#[cfg(feature = "v8")]
use crate::src::debug::debug_coverage::{CoverageBlock, CoverageFunction, CoverageScript, SharedFunctionInfoAndCount};
#[cfg(feature = "v8")]
use crate::src::debug::debug_evaluate::DebugEvaluate_ContextBuilder_ContextChainElement;
#[cfg(feature = "v8")]
use crate::src::debug::debug_interface::{Script, WasmScript_DebugSymbols};
#[cfg(feature = "v8")]
use crate::src::debug::interface_types::{BreakLocation, Location};
#[cfg(feature = "v8")]
use crate::src::deoptimizer::deoptimizer::Deoptimizer_ValueToMaterialize;
#[cfg(feature = "v8")]
use crate::src::deoptimizer::translated_state::{TranslatedFrame_iterator, TranslatedState_ObjectPosition};
#[cfg(feature = "v8")]
use crate::src::diagnostics::gdb_jit::MaglevVariableInfo;
#[cfg(feature = "v8")]
use crate::src::diagnostics::objects_printer::StackTraceDebugDetails;
#[cfg(feature = "v8")]
use crate::src::execution::isolate::Isolate;
#[cfg(feature = "v8")]
use crate::src::execution::local_isolate::LocalIsolate;
#[cfg(feature = "v8")]
use crate::src::execution::microtask_queue::MicrotaskQueue;
#[cfg(feature = "v8")]
use crate::src::flags::flags_impl::Flag;
#[cfg(feature = "v8")]
use crate::src::handles::global_handles::{GlobalHandles_Node, GlobalHandles_PendingPhantomCallback};
#[cfg(feature = "v8")]
use crate::src::handles::handles::{DirectHandleUnchecked, Handle};
#[cfg(feature = "v8")]
use crate::src::handles::maybe_handles::MaybeObjectHandle;
#[cfg(feature = "v8")]
use crate::src::handles::traced_handles::TracedNodeBlock;
#[cfg(feature = "v8")]
use crate::src::heap::allocation_observer::AllocationCounter_AllocationObserverCounter;
#[cfg(feature = "v8")]
use crate::src::heap::base::worklist::Worklist_Local;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::free_list::FreeList_Block;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_base::{HeapBase, MoveListener};
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_page::{BasePage, NormalPage};
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_space::NormalPageSpace;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::page_memory::PageMemoryRegion;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::prefinalizer_handler::PreFinalizer;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::stats_collector::StatsCollector_AllocationObserver;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::sweeper::{
    Sweeper_SweepingOnMutatorThreadObserver, SweepingState, SweepingState_SweptPageState,
};
#[cfg(feature = "v8")]
use crate::src::heap::gc_callbacks::{GCCallbacksInSafepoint_CallbackData, GCCallbacks_CallbackData};
#[cfg(feature = "v8")]
use crate::src::heap::heap::{HeapObjectAllocationTracker, StrongRootAllocator_usize};
#[cfg(feature = "v8")]
use crate::src::heap::large_page::LargePage;
#[cfg(feature = "v8")]
use crate::src::heap::mark_compact::{MigrationObserver, ParallelItem};
#[cfg(feature = "v8")]
use crate::src::heap::marking_worklist::ContextWorklistPair;
#[cfg(feature = "v8")]
use crate::src::heap::memory_pool::{MemoryPool_PooledVirtualMemory, PooledPage};
#[cfg(feature = "v8")]
use crate::src::heap::minor_mark_sweep::YoungGenerationRememberedSetsMarkingWorklist_MarkingItem;
#[cfg(feature = "v8")]
use crate::src::heap::mutable_page::MutablePage;
#[cfg(feature = "v8")]
use crate::src::heap::object_stats::ObjectStats_ObjectData;
#[cfg(feature = "v8")]
use crate::src::heap::parallel_work_item::ParallelWorkItem;
#[cfg(feature = "v8")]
use crate::src::heap::read_only_spaces::{
    ReadOnlyArtifacts_ExternalPointerRegistryEntry, ReadOnlyArtifacts_TrustedPointerRegistryEntry, ReadOnlyPage,
};
#[cfg(feature = "v8")]
use crate::src::heap::safepoint::PerClientSafepointData;
#[cfg(feature = "v8")]
use crate::src::heap::scavenger::PinnedObjectEntry;
#[cfg(feature = "v8")]
use crate::src::heap::slot_set::TypedSlots_TypedSlot;
#[cfg(feature = "v8")]
use crate::src::heap::sweeper::{Sweeper_ConcurrentMajorSweeper, Sweeper_ConcurrentMinorSweeper};
#[cfg(feature = "v8")]
use crate::src::ic::ic_stats::ICInfo;
#[cfg(feature = "v8")]
use crate::src::inspector::string_16::String16;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger_agent_impl::DisassemblyChunk;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger_script::V8DebuggerScript;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_heap_profiler_agent_impl::V8HeapProfilerAgentImpl_HeapSnapshotTask;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_profiler_agent_impl::V8ProfilerAgentImpl_ProfileDescriptor;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_stack_trace_impl::{AsyncStackTrace, StackFrame};
#[cfg(feature = "v8")]
use crate::src::inspector::value_mirror::{EntryMirror, InternalPropertyMirror, PrivatePropertyMirror, PropertyMirror};
#[cfg(feature = "v8")]
use crate::src::json::json_parser::JsonParser_JsonContinuation;
#[cfg(feature = "v8")]
use crate::src::libplatform::default_foreground_task_runner::DefaultForegroundTaskRunner_DelayedEntry;
#[cfg(feature = "v8")]
use crate::src::libplatform::default_worker_threads_task_runner::DefaultWorkerThreadsTaskRunner_WorkerThread;
#[cfg(feature = "v8")]
use crate::src::libsampler::sampler::Sampler;
#[cfg(feature = "v8")]
use crate::src::logging::code_events::LogEventListener;
#[cfg(feature = "v8")]
use crate::src::maglev::hamt::HAMT_Iterator__StackEntry;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_code_gen_state::DeferredCodeInfo;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_builder::{MaglevGraphBuilder, MaglevGraphBuilder_MaglevSubGraphBuilder};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{EagerDeoptInfo, LazyDeoptInfo, NodeBase, ValueNode, VirtualObject};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_pre_regalloc_codegen_processors::LiveRangeAndNextUseProcessor_LoopUsedNodes;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_range::Range;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_reducer::SubgraphBase_Variable;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_regalloc::StraightForwardRegisterAllocator_SpillSlotInfo;
#[cfg(feature = "v8")]
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
#[cfg(feature = "v8")]
use crate::src::objects::bigint::BigInt;
#[cfg(feature = "v8")]
use crate::src::objects::bytecode_array::BytecodeArray;
#[cfg(feature = "v8")]
use crate::src::objects::code::Code;
#[cfg(feature = "v8")]
use crate::src::objects::contexts::NativeContext;
#[cfg(feature = "v8")]
use crate::src::objects::deoptimization_data::DeoptimizationLiteral;
#[cfg(feature = "v8")]
use crate::src::objects::feedback_cell::FeedbackCell;
#[cfg(feature = "v8")]
use crate::src::objects::feedback_vector::FeedbackVector;
#[cfg(feature = "v8")]
use crate::src::objects::fixed_array::{FixedArray, WeakArrayList};
#[cfg(feature = "v8")]
use crate::src::objects::heap_number::HeapNumber;
#[cfg(feature = "v8")]
use crate::src::objects::heap_object::HeapObject;
#[cfg(feature = "v8")]
use crate::src::objects::instruction_stream::InstructionStream;
#[cfg(feature = "v8")]
use crate::src::objects::intl_objects::NumberFormatSpan;
#[cfg(feature = "v8")]
use crate::src::objects::js_array::JSArray;
#[cfg(feature = "v8")]
use crate::src::objects::js_array_buffer::JSTypedArray;
#[cfg(feature = "v8")]
use crate::src::objects::js_date_time_format::{PatternData, PatternItem, PatternMap};
#[cfg(feature = "v8")]
use crate::src::objects::js_duration_format::Part;
#[cfg(feature = "v8")]
use crate::src::objects::js_function::JSFunction;
#[cfg(feature = "v8")]
use crate::src::objects::js_objects::{JSMessageObject, JSObject, JSReceiver};
#[cfg(feature = "v8")]
use crate::src::objects::js_promise::JSPromise;
#[cfg(feature = "v8")]
use crate::src::objects::map::Map;
#[cfg(feature = "v8")]
use crate::src::objects::name::Name;
#[cfg(feature = "v8")]
use crate::src::objects::property_descriptor::PropertyDescriptor;
#[cfg(feature = "v8")]
use crate::src::objects::property_details::PropertyDetails;
#[cfg(feature = "v8")]
use crate::src::objects::prototype_info::PrototypeInfo;
#[cfg(feature = "v8")]
use crate::src::objects::scope_info::ScopeInfo;
#[cfg(feature = "v8")]
use crate::src::objects::shared_function_info::{IsCompiledScope, SharedFunctionInfo};
#[cfg(feature = "v8")]
use crate::src::objects::slots::ExternalPointerSlot;
#[cfg(feature = "v8")]
use crate::src::objects::source_text_module::SourceTextModule;
#[cfg(feature = "v8")]
use crate::src::objects::string::InternalizedString;
#[cfg(feature = "v8")]
use crate::src::objects::struct_::AccessorPair;
#[cfg(feature = "v8")]
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary_Rehash_Entry;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
#[cfg(feature = "v8")]
use crate::src::objects::tagged_impl::TaggedImpl;
#[cfg(feature = "v8")]
use crate::src::objects::templates::FunctionTemplateInfo;
#[cfg(feature = "v8")]
use crate::src::objects::trusted_object::ExposedTrustedObject;
#[cfg(feature = "v8")]
use crate::src::objects::union::Union_JSObject_bc8a;
#[cfg(feature = "v8")]
use crate::src::parsing::parser::Parser;
#[cfg(feature = "v8")]
use crate::src::parsing::parser_base::ParserBase_DeclarationParsingResult_Declaration;
#[cfg(feature = "v8")]
use crate::src::parsing::preparser::PreParser;
#[cfg(feature = "v8")]
use crate::src::parsing::scanner_character_streams::{ChunkedStream_Chunk, Utf8ExternalStreamingStream_Chunk};
#[cfg(feature = "v8")]
use crate::src::profiler::allocation_tracker::{AllocationTraceNode, AllocationTracker_FunctionInfo};
#[cfg(feature = "v8")]
use crate::src::profiler::heap_snapshot_generator::{
    EmbedderGraphImpl_Edge, EntrySourceLocation, HeapEntry, HeapGraphEdge, HeapObjectsMap_EntryInfo,
    HeapObjectsMap_TimeInterval, SourceScopeInfo, SourceScopeUse,
};
#[cfg(feature = "v8")]
use crate::src::profiler::profile_generator::{
    CodeEntry, CodeEntryAndPosition, Position, ProfileNode, SourcePositionTable_SourcePositionTuple,
};
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_bytecode_peephole::{BytecodeArgument, BytecodeArgumentCheck, BytecodeArgumentMapping};
#[cfg(feature = "v8")]
use crate::src::runtime::runtime::Runtime_FunctionId;
#[cfg(feature = "v8")]
use crate::src::runtime::runtime_object::PrivateMember;
#[cfg(feature = "v8")]
use crate::src::sandbox::cppheap_pointer_table::CppHeapPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::external_pointer_table::{
    ExternalPointerTableEntry, SegmentsIterator_Segment_CompactionResult_Stream,
};
#[cfg(feature = "v8")]
use crate::src::sandbox::js_dispatch_table::JSDispatchEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::segmented_table::{SegmentedTableBase_SegmentBase, SegmentedTable_Segment};
#[cfg(feature = "v8")]
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::snapshot::deserializer::{Deserializer_ReferenceDescriptor, Deserializer_UnresolvedForwardRef};
#[cfg(feature = "v8")]
use crate::src::snapshot::embedded::embedded_data::{EmbeddedData_BuiltinLookupEntry, EmbeddedData_LayoutDescription};
#[cfg(feature = "v8")]
use crate::src::snapshot::embedded::embedded_file_writer_interface::LabelInfo;
#[cfg(feature = "v8")]
use crate::src::snapshot::serializer::Serializer_BackrefLocation;
#[cfg(feature = "v8")]
use crate::src::snapshot::serializer_deserializer::SerializeEmbedderFieldsCallback;
#[cfg(feature = "v8")]
use crate::src::snapshot::snapshot::SnapshotCreatorImpl_SerializableContext;
#[cfg(feature = "v8")]
use crate::src::snapshot::snapshot_data::SnapshotData;
#[cfg(feature = "v8")]
use crate::src::snapshot::sort_builtins::{BuiltinsSorter_BuiltinDensitySlot, Cluster};
#[cfg(feature = "v8")]
use crate::src::utils::allocation::VirtualMemory;
#[cfg(feature = "v8")]
use crate::src::utils::boxed_float::Float32;
#[cfg(feature = "v8")]
use crate::src::utils::utils::FeedbackSlot;
#[cfg(feature = "v8")]
use crate::src::wasm::baseline::liftoff_compiler::DebugSideTableBuilder_EntryBuilder;
#[cfg(feature = "v8")]
use crate::src::wasm::baseline::liftoff_varstate::LiftoffVarState;
#[cfg(feature = "v8")]
use crate::src::wasm::function_compiler::{WasmCompilationResult, WasmCompilationUnit};
#[cfg(feature = "v8")]
use crate::src::wasm::fuzzing::random_module_generation::ExportData;
#[cfg(feature = "v8")]
use crate::src::wasm::inlining_tree::InliningTree;
#[cfg(feature = "v8")]
use crate::src::wasm::module_compiler::{CompilationUnitQueues_BigUnit, CompilationUnitQueues_NonblockingPriorityUnit};
#[cfg(feature = "v8")]
use crate::src::wasm::module_decoder::CustomSectionOffset;
#[cfg(feature = "v8")]
use crate::src::wasm::streaming_decoder::StreamingDecoder_SectionBuffer;
#[cfg(feature = "v8")]
use crate::src::wasm::string_builder_multiline::MultiLineStringBuilder_Line;
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::{CanonicalTypeIndex, ModuleTypeIndex, Nullability, ValueType};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_coverage::WasmCodeRange;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_manager::{NativeModule, NativeModule_CodeSpaceData, UnpublishedWasmCode, WasmCode};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_debug::{DebugInfoImpl_CachedDebuggingCode, DebugSideTable_Entry, DebugSideTable_Entry_Value};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_disassembler_impl::OffsetsProvider_RecGroup;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_engine::WeakScriptHandle;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_init_expr::WasmInitExpr;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_module::{
    AdaptiveMap, AddressType, TypeDefinition, WasmDataSegment, WasmElemSegment, WasmExport, WasmFunction, WasmGlobal,
    WasmImport, WasmMemory, WasmStringRefLiteral, WasmTable, WasmTag, WireBytesRef,
};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_module_builder::WasmFunctionBuilder;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_objects::{WasmExportedFunction, WasmTagObject};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_serialization::DeserializationUnit;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_tracing::{GlobalTraceEntry, MemoryTraceEntry};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_value::WasmValue;
#[cfg(feature = "v8")]
use crate::src::zone::zone::Zone;
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::{RecyclingZoneAllocator, ZoneAllocator};
#[cfg(feature = "v8")]
use crate::src::zone::zone_segment::Segment;
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetPolicy;
#[cfg(feature = "v8")]
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::Statistics;
#[cfg(feature = "v8")]
use crate::third_party::inspector_protocol::crdtp::cbor::EnvelopeEncoder;
#[cfg(feature = "v8")]
use crate::third_party::inspector_protocol::crdtp::error_support::ErrorSupport_Segment;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_vector_a38e9<_Tp, _Allocator> {
    pub __layout_: __Cr___vector_layout_98835<_Tp, _Allocator>,
    pub _of: std::marker::PhantomData<_Allocator>,
}

#[cfg(feature = "unittests")]
pub type __Cr_vector_Chunk_1a623 = __Cr_vector_a38e9<ChunkSource_Chunk, allocator<ChunkSource_Chunk>>;

#[cfg(feature = "cctest")]
pub type vector_4d61 =
    __Cr_vector_a38e9<DefineNamedOwnICInterceptorConfig, allocator<DefineNamedOwnICInterceptorConfig>>;

#[cfg(feature = "redline")]
pub type vector_Accessor = __Cr_vector_a38e9<GenReturnOverride_Accessor, allocator<GenReturnOverride_Accessor>>;

#[cfg(feature = "redline")]
pub type vector_Candidate =
    __Cr_vector_a38e9<CodeGen_BooleanMethodCall_Candidate, allocator<CodeGen_BooleanMethodCall_Candidate>>;

#[cfg(feature = "cctest")]
pub type vector_DynamicScriptCompiledEvent =
    __Cr_vector_a38e9<DynamicScriptCompiledEvent, allocator<DynamicScriptCompiledEvent>>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Entry_489b9 = __Cr_vector_a38e9<
    SwissNameDictionary_Rehash_Entry<LocalIsolate>,
    allocator<SwissNameDictionary_Rehash_Entry<LocalIsolate>>,
>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Entry_7506d = __Cr_vector_a38e9<FastIterateArray_Entry, allocator<FastIterateArray_Entry>>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Entry_ee66f =
    __Cr_vector_a38e9<SwissNameDictionary_Rehash_Entry<Isolate>, allocator<SwissNameDictionary_Rehash_Entry<Isolate>>>;

#[cfg(feature = "shell")]
pub type vector_ExecutionItem =
    __Cr_vector_a38e9<TryExecuteBundle_ExecutionItem, allocator<TryExecuteBundle_ExecutionItem>>;

#[cfg(feature = "unittests")]
pub type vector_GenerationLimit = __Cr_vector_a38e9<
    Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
    allocator<Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit>,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_Value_e452e = __Cr_vector_a38e9<Value, allocator<Value>>;

#[cfg(feature = "unittests")]
pub type vector_LastEdgeAndCounter = __Cr_vector_a38e9<
    RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
    allocator<RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter>,
>;

#[cfg(feature = "v8")]
pub type vector_LoopHeader = __Cr_vector_a38e9<
    RawMachineAssembler_MakeReschedulable_LoopHeader,
    allocator<RawMachineAssembler_MakeReschedulable_LoopHeader>,
>;

#[cfg(feature = "unittests")]
pub type vector_OldLimit = __Cr_vector_a38e9<
    HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
    allocator<HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit>,
>;

#[cfg(feature = "cctest")]
pub type vector_PersistentScriptData = __Cr_vector_a38e9<PersistentScriptData, allocator<PersistentScriptData>>;

#[cfg(feature = "redline")]
pub type vector_Receiver = __Cr_vector_a38e9<GenReturnOverride_Receiver, allocator<GenReturnOverride_Receiver>>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_TestCase_af2b2 = __Cr_vector_a38e9<
    EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
    allocator<EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase>,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_TestCase_dd348 = __Cr_vector_a38e9<
    EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
    allocator<EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase>,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_TestCase_a292e = __Cr_vector_a38e9<
    EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
    allocator<EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase>,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_TestCase_9bb8e = __Cr_vector_a38e9<
    EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
    allocator<EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase>,
>;

#[cfg(feature = "unittests")]
pub type vector_Wrapped_574a = __Cr_vector_a38e9<
    StrongRootAllocatorTest_VectorOfStructNotRetained_Test_TestBody_Wrapped,
    StrongRootAllocator<StrongRootAllocatorTest_VectorOfStructNotRetained_Test_TestBody_Wrapped>,
>;

#[cfg(feature = "unittests")]
pub type vector_YoungLimit = __Cr_vector_a38e9<
    HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
    allocator<HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit>,
>;

#[cfg(feature = "v8")]
pub type vector_StackTraceDebugDetails = __Cr_vector_a38e9<StackTraceDebugDetails, allocator<StackTraceDebugDetails>>;

#[cfg(feature = "unittests")]
pub type vector_AnyInvocable_fn =
    __Cr_vector_a38e9<AnyInvocable<Impl<CoreImpl_0_void_ce91>>, allocator_AnyInvocable_fn>;

#[cfg(feature = "unittests")]
pub type vector_UnrecognizedFlag = __Cr_vector_a38e9<UnrecognizedFlag, allocator<UnrecognizedFlag>>;

#[cfg(feature = "benchmarks")]
pub type vector_Run = __Cr_vector_a38e9<BenchmarkReporter_Run, allocator<BenchmarkReporter_Run>>;

pub type vector_BigO = __Cr_vector_a38e9<u32, allocator<u32>>;

#[cfg(feature = "benchmarks")]
pub type vector_CacheInfo = __Cr_vector_a38e9<CPUInfo_CacheInfo, allocator<CPUInfo_CacheInfo>>;

#[cfg(feature = "benchmarks")]
pub type vector_BenchmarkInstance = __Cr_vector_a38e9<BenchmarkInstance, allocator<BenchmarkInstance>>;

#[cfg(feature = "benchmarks")]
pub type vector_BenchmarkRunner = __Cr_vector_a38e9<BenchmarkRunner, allocator<BenchmarkRunner>>;

#[cfg(feature = "benchmarks")]
pub type vector_Statistics = __Cr_vector_a38e9<Statistics, allocator<Statistics>>;

pub type vector_i8_ptr = __Cr_vector_a38e9<*mut i8, allocator<*mut i8>>;

pub type vector_i8 = __Cr_vector_a38e9<i8, allocator<i8>>;

pub type vector_u16 = __Cr_vector_a38e9<u16, allocator<u16>>;

#[cfg(feature = "cctest")]
pub type vector_const_RegisterThreadedTest_ptr =
    __Cr_vector_a38e9<*const RegisterThreadedTest, allocator<*const RegisterThreadedTest>>;

pub type vector_const_i8_ptr = __Cr_vector_a38e9<*const i8, allocator<*const i8>>;

#[cfg(feature = "v8")]
pub type vector_const_HeapObjectHeader_ptr =
    __Cr_vector_a38e9<*const HeapObjectHeader, allocator<*const HeapObjectHeader>>;

#[cfg(feature = "redline")]
pub type vector_const_ViewInfo_ptr = __Cr_vector_a38e9<*const ViewInfo, allocator<*const ViewInfo>>;

#[cfg(feature = "redline")]
pub type vector_const_BuiltinGlobal_ptr = __Cr_vector_a38e9<*const BuiltinGlobal, allocator<*const BuiltinGlobal>>;

#[cfg(feature = "redline")]
pub type vector_const_Component_ptr = __Cr_vector_a38e9<*const Component, allocator<*const Component>>;

#[cfg(feature = "redline")]
pub type vector_const_KnownKey_ptr = __Cr_vector_a38e9<*const KnownKey, allocator<*const KnownKey>>;

#[cfg(feature = "redline")]
pub type vector_const_PrivateName_ptr = __Cr_vector_a38e9<*const PrivateName, allocator<*const PrivateName>>;

#[cfg(feature = "redline")]
pub type vector_const_Program_ptr = __Cr_vector_a38e9<*const Program, allocator<*const Program>>;

#[cfg(feature = "redline")]
pub type vector_const_Tunable_ptr = __Cr_vector_a38e9<*const Tunable, allocator<*const Tunable>>;

#[cfg(feature = "redline")]
pub type vector_const_Variable_ptr = __Cr_vector_a38e9<*const Variable, allocator<*const Variable>>;

#[cfg(feature = "torque_base")]
pub type vector_const_JsonObject_ptr = __Cr_vector_a38e9<*const JsonObject, allocator<*const JsonObject>>;

pub type vector_const_string_ptr = __Cr_vector_a38e9<*const basic_string<i8>, allocator<*const basic_string<i8>>>;

#[cfg(feature = "testing")]
pub type vector_b99f = __Cr_vector_a38e9<*const MatcherDescriberInterface, allocator<*const MatcherDescriberInterface>>;

#[cfg(feature = "unittests")]
pub type vector_const_TestInfo_ptr = __Cr_vector_a38e9<*const TestInfo, allocator<*const TestInfo>>;

#[cfg(feature = "testing")]
pub type vector_const_ExpectationBase_ptr =
    __Cr_vector_a38e9<*const ExpectationBase, allocator<*const ExpectationBase>>;

#[cfg(feature = "v8")]
pub type vector_const_CpuProfileNode_ptr = __Cr_vector_a38e9<*const CpuProfileNode, allocator<*const CpuProfileNode>>;

#[cfg(feature = "v8")]
pub type vector_1de1 = __Cr_vector_a38e9<*const TemplateHashMapEntry_d008, allocator<*const TemplateHashMapEntry_d008>>;

#[cfg(feature = "unittests")]
pub type vector_d269 = __Cr_vector_a38e9<*const SnapshotSourceScopeData, allocator<*const SnapshotSourceScopeData>>;

#[cfg(feature = "unittests")]
pub type vector_const_HeapGraphEdge_ptr = __Cr_vector_a38e9<*const HeapGraphEdge, allocator<*const HeapGraphEdge>>;

#[cfg(feature = "v8")]
pub type vector_const_ProfileNode_ptr = __Cr_vector_a38e9<*const ProfileNode, allocator<*const ProfileNode>>;

#[cfg(feature = "v8")]
pub type vector_const_CompilationDependency_ptr =
    __Cr_vector_a38e9<*const CompilationDependency, allocator<*const CompilationDependency>>;

#[cfg(feature = "unittests")]
pub type vector_const_Operator_ptr = __Cr_vector_a38e9<*const Operator, allocator<*const Operator>>;

#[cfg(feature = "v8")]
pub type vector_const_NodeBase_ptr = __Cr_vector_a38e9<*const NodeBase, allocator<*const NodeBase>>;

#[cfg(feature = "v8")]
pub type vector_const_VirtualObject_ptr = __Cr_vector_a38e9<*const VirtualObject, allocator<*const VirtualObject>>;

#[cfg(feature = "torque_base")]
pub type vector_const_AggregateType_ptr = __Cr_vector_a38e9<*const AggregateType, allocator<*const AggregateType>>;

#[cfg(feature = "torque_base")]
pub type vector_const_BuiltinPointerType_ptr =
    __Cr_vector_a38e9<*const BuiltinPointerType, allocator<*const BuiltinPointerType>>;

#[cfg(feature = "torque_base")]
pub type vector_const_ClassType_ptr = __Cr_vector_a38e9<*const ClassType, allocator<*const ClassType>>;

#[cfg(feature = "torque_base")]
pub type vector_const_ExternMacro_ptr = __Cr_vector_a38e9<*const ExternMacro, allocator<*const ExternMacro>>;

#[cfg(feature = "torque_base")]
pub type vector_const_Item_ptr = __Cr_vector_a38e9<*const Item, allocator<*const Item>>;

#[cfg(feature = "torque_base")]
pub type vector_const_Type_ptr = __Cr_vector_a38e9<*const Type, allocator<*const Type>>;

#[cfg(feature = "unittests")]
pub type vector_const_SubType_ptr = __Cr_vector_a38e9<*const SubType, allocator<*const SubType>>;

pub type vector_const_void_ptr = __Cr_vector_a38e9<*const rt::c_void, allocator<*const rt::c_void>>;

#[cfg(feature = "v8")]
pub type vector_CustomSpaceIndex = __Cr_vector_a38e9<CustomSpaceIndex, allocator<CustomSpaceIndex>>;

#[cfg(feature = "v8")]
pub type vector_ObjectStatsEntry =
    __Cr_vector_a38e9<HeapStatistics_ObjectStatsEntry, allocator<HeapStatistics_ObjectStatsEntry>>;

#[cfg(feature = "v8")]
pub type vector_PageStatistics =
    __Cr_vector_a38e9<HeapStatistics_PageStatistics, allocator<HeapStatistics_PageStatistics>>;

#[cfg(feature = "v8")]
pub type vector_SpaceStatistics =
    __Cr_vector_a38e9<HeapStatistics_SpaceStatistics, allocator<HeapStatistics_SpaceStatistics>>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_Block_04348 = __Cr_vector_a38e9<Block, allocator<Block>>;

#[cfg(feature = "v8")]
pub type SpaceStates = __Cr_vector_a38e9<SweepingState, allocator<SweepingState>>;

#[cfg(feature = "v8")]
pub type vector_SweptPageState =
    __Cr_vector_a38e9<SweepingState_SweptPageState, allocator<SweepingState_SweptPageState>>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_Allocation_f5873 =
    __Cr_vector_a38e9<TestAllocationSampler_Allocation, allocator<TestAllocationSampler_Allocation>>;

#[cfg(feature = "v8")]
pub type vector_BasePage_ptr = __Cr_vector_a38e9<*mut BasePage, allocator<*mut BasePage>>;

#[cfg(feature = "unittests")]
pub type vector_2e1d =
    __Cr_vector_a38e9<BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>, allocator_375c>;

#[cfg(feature = "unittests")]
pub type vector_9c23 =
    __Cr_vector_a38e9<BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>, allocator_3db1>;

#[cfg(feature = "unittests")]
pub type vector_646c = __Cr_vector_a38e9<BasicMember_const_GCed_a77d, allocator<BasicMember_const_GCed_a77d>>;

#[cfg(feature = "unittests")]
pub type vector_f5f1 = __Cr_vector_a38e9<BasicPersistent<GCed, StrongPersistentPolicy>, allocator_ce71>;

#[cfg(feature = "unittests")]
pub type vector_00e3 = __Cr_vector_a38e9<BasicPersistent<GCed, WeakPersistentPolicy>, allocator_75ea>;

#[cfg(feature = "unittests")]
pub type vector_f70f = __Cr_vector_a38e9<BasicPersistent_GCed_131072_161b, allocator<BasicPersistent_GCed_131072_161b>>;

#[cfg(feature = "unittests")]
pub type vector_8f3c = __Cr_vector_a38e9<
    BasicPersistent_GCed_240_StrongPersistentPolicy,
    allocator<BasicPersistent_GCed_240_StrongPersistentPolicy>,
>;

#[cfg(feature = "unittests")]
pub type vector_f974 = __Cr_vector_a38e9<
    BasicPersistent_GCed_8_StrongPersistentPolicy,
    allocator<BasicPersistent_GCed_8_StrongPersistentPolicy>,
>;

#[cfg(feature = "unittests")]
pub type vector_c9e5 = __Cr_vector_a38e9<BasicPersistent<EphemeronKey, StrongPersistentPolicy>, allocator_77ff>;

#[cfg(feature = "v8")]
pub type vector_fc75 = __Cr_vector_a38e9<BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>, allocator_1ee2>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Block_6f0df = __Cr_vector_a38e9<FreeList_Block, allocator<FreeList_Block>>;

#[cfg(feature = "v8")]
pub type vector_HeapBase_ptr = __Cr_vector_a38e9<*mut HeapBase, allocator<*mut HeapBase>>;

#[cfg(feature = "unittests")]
pub type vector_HeapObjectHeader_ptr = __Cr_vector_a38e9<*mut HeapObjectHeader, allocator<*mut HeapObjectHeader>>;

#[cfg(feature = "v8")]
pub type vector_MoveListener_ptr = __Cr_vector_a38e9<*mut MoveListener, allocator<*mut MoveListener>>;

#[cfg(feature = "v8")]
pub type __Cr_vector_NormalPage_ptr_9e04b = __Cr_vector_a38e9<*mut NormalPage, allocator<*mut NormalPage>>;

#[cfg(feature = "v8")]
pub type vector_NormalPageSpace_ptr = __Cr_vector_a38e9<*mut NormalPageSpace, allocator<*mut NormalPageSpace>>;

#[cfg(feature = "v8")]
pub type vector_PageMemoryRegion_ptr = __Cr_vector_a38e9<*mut PageMemoryRegion, allocator<*mut PageMemoryRegion>>;

#[cfg(feature = "v8")]
pub type vector_PreFinalizer = __Cr_vector_a38e9<PreFinalizer, allocator<PreFinalizer>>;

#[cfg(feature = "v8")]
pub type vector_AllocationObserver_ptr =
    __Cr_vector_a38e9<*mut StatsCollector_AllocationObserver, allocator<*mut StatsCollector_AllocationObserver>>;

#[cfg(feature = "v8")]
pub type vector_064c = __Cr_vector_a38e9<
    *mut Sweeper_SweepingOnMutatorThreadObserver,
    allocator<*mut Sweeper_SweepingOnMutatorThreadObserver>,
>;

pub type vector_f64 = __Cr_vector_a38e9<f64, allocator<f64>>;

pub type vector_f32 = __Cr_vector_a38e9<f32, allocator<f32>>;

#[cfg(feature = "unittests")]
pub type vector_CopyableAny = __Cr_vector_a38e9<CopyableAny, allocator<CopyableAny>>;

#[cfg(feature = "unittests")]
pub type vector_DictionaryEntry_string =
    __Cr_vector_a38e9<DictionaryEntry<basic_string<i8>>, allocator_DictionaryEntry_string>;

#[cfg(feature = "unittests")]
pub type vector_DictionaryEntry_vector_i32 =
    __Cr_vector_a38e9<DictionaryEntry<vector_i32>, allocator<DictionaryEntry<vector_i32>>>;

#[cfg(feature = "unittests")]
pub type vector_DictionaryEntry_vector_u8 =
    __Cr_vector_a38e9<DictionaryEntry<vector_JsType>, allocator<DictionaryEntry<vector_JsType>>>;

#[cfg(feature = "unittests")]
pub type vector_DictionaryEntry_vector_u16 =
    __Cr_vector_a38e9<DictionaryEntry<vector_u16>, allocator<DictionaryEntry<vector_u16>>>;

pub type vector_ElementOfImplCorpusType = __Cr_vector_a38e9<usize, allocator<usize>>;

#[cfg(feature = "unittests")]
pub type vector_FilePathAndData = __Cr_vector_a38e9<FilePathAndData, allocator<FilePathAndData>>;

#[cfg(feature = "unittests")]
pub type vector_Input = __Cr_vector_a38e9<FuzzTestFuzzerImpl_Input, allocator<FuzzTestFuzzerImpl_Input>>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_Edge_d92ad = __Cr_vector_a38e9<RegexpDFA_Edge, allocator<RegexpDFA_Edge>>;

#[cfg(feature = "unittests")]
pub type vector_State = __Cr_vector_a38e9<RegexpDFA_State, allocator<RegexpDFA_State>>;

#[cfg(feature = "unittests")]
pub type vector_StateTransition =
    __Cr_vector_a38e9<RegexpDFA_State_StateTransition, allocator<RegexpDFA_State_StateTransition>>;

#[cfg(feature = "unittests")]
pub type vector_ASTNode_ptr = __Cr_vector_a38e9<*mut ASTNode, allocator<*mut ASTNode>>;

#[cfg(feature = "unittests")]
pub type vector_ASTNode = __Cr_vector_a38e9<ASTNode, allocator<ASTNode>>;

#[cfg(feature = "unittests")]
pub type vector_IRObject = __Cr_vector_a38e9<IRObject, allocator<IRObject>>;

#[cfg(feature = "v8")]
pub type vector_Local = __Cr_vector_a38e9<Worklist_Local<Tagged_HeapObject, 64>, allocator_Local>;

pub type vector_Locale = __Cr_vector_a38e9<Locale, allocator<Locale>>;

#[cfg(feature = "v8")]
pub type vector_MeasureUnit = __Cr_vector_a38e9<MeasureUnit, allocator<MeasureUnit>>;

pub type vector_UnicodeString = __Cr_vector_a38e9<UnicodeString, allocator<UnicodeString>>;

pub type vector_i32 = __Cr_vector_a38e9<i32, allocator<i32>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_vector_e8887<_Tp, _Allocator> {
    pub __layout_: __Cr___vector_layout_a0653<_Tp, _Allocator>,
}

#[cfg(feature = "unittests")]
pub type vector_i32_RecyclingZoneAllocator_i32 = __Cr_vector_e8887<i32, RecyclingZoneAllocator<i32>>;

#[cfg(feature = "unittests")]
pub type vector_i32_ZoneIntAllocator = __Cr_vector_e8887<i32, ZoneAllocator<i32>>;

pub type vector_isize = __Cr_vector_a38e9<isize, allocator<isize>>;

#[cfg(feature = "shell")]
pub type vector_QuarantineSlot_629a = __Cr_vector_a38e9<
    SchedulerLoopQuarantineBranch_QuarantineSlot<0>,
    InternalAllocator<SchedulerLoopQuarantineBranch_QuarantineSlot<0>>,
>;

#[cfg(feature = "shell")]
pub type vector_QuarantineSlot_c04c = __Cr_vector_a38e9<
    SchedulerLoopQuarantineBranch_QuarantineSlot<1>,
    InternalAllocator<SchedulerLoopQuarantineBranch_QuarantineSlot<1>>,
>;

#[cfg(feature = "unittests")]
pub type vector_Frame = __Cr_vector_a38e9<Frame, allocator<Frame>>;

#[cfg(feature = "unittests")]
pub type vector_Prefilter_ptr = __Cr_vector_a38e9<*mut Prefilter, allocator<*mut Prefilter>>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_Entry_53c04 = __Cr_vector_a38e9<PrefilterTree_Entry, allocator<PrefilterTree_Entry>>;

#[cfg(feature = "unittests")]
pub type vector_Inst = __Cr_vector_a38e9<Prog_Inst, allocator<Prog_Inst>>;

#[cfg(feature = "unittests")]
pub type vector_RE2_ptr = __Cr_vector_a38e9<*mut RE2, allocator<*mut RE2>>;

#[cfg(feature = "unittests")]
pub type vector_Regexp_ptr = __Cr_vector_a38e9<*mut Regexp, allocator<*mut Regexp>>;

#[cfg(feature = "unittests")]
pub type vector_RuneRange = __Cr_vector_a38e9<RuneRange, allocator<RuneRange>>;

#[cfg(feature = "unittests")]
pub type vector_Splice = __Cr_vector_a38e9<Splice, allocator<Splice>>;

#[cfg(feature = "redline")]
pub type __Cr_vector_Slot_9e558 = __Cr_vector_a38e9<ExpressionSimplifier_Slot, allocator<ExpressionSimplifier_Slot>>;

#[cfg(feature = "redline")]
pub type vector_FakeComponent_ptr = __Cr_vector_a38e9<*mut FakeComponent, allocator<*mut FakeComponent>>;

#[cfg(feature = "redline")]
pub type vector_FileResult = __Cr_vector_a38e9<FileResult, allocator<FileResult>>;

#[cfg(feature = "redline")]
pub type vector_Hit = __Cr_vector_a38e9<Hit, allocator<Hit>>;

#[cfg(feature = "redline")]
pub type vector_HostObject = __Cr_vector_a38e9<HostObject, allocator<HostObject>>;

#[cfg(feature = "redline")]
pub type vector_Param = __Cr_vector_a38e9<Param, allocator<Param>>;

#[cfg(feature = "redline")]
pub type __Cr_vector_Entry_ac739 = __Cr_vector_a38e9<RarityState_Entry, allocator<RarityState_Entry>>;

#[cfg(feature = "redline")]
pub type vector_Rule = __Cr_vector_a38e9<Rule, allocator<Rule>>;

#[cfg(feature = "redline")]
pub type vector_ViewInfo = __Cr_vector_a38e9<ViewInfo, allocator<ViewInfo>>;

#[cfg(feature = "redline")]
pub type vector_Global = __Cr_vector_a38e9<WasmBuilder_Global, allocator<WasmBuilder_Global>>;

#[cfg(feature = "redline")]
pub type vector_AmplifyStrategyInfo = __Cr_vector_a38e9<AmplifyStrategyInfo, allocator<AmplifyStrategyInfo>>;

#[cfg(feature = "redline")]
pub type vector_ApiGenerator = __Cr_vector_a38e9<ApiGenerator, allocator<ApiGenerator>>;

#[cfg(feature = "redline")]
pub type vector_ArgSpec = __Cr_vector_a38e9<ArgSpec, allocator<ArgSpec>>;

#[cfg(feature = "redline")]
pub type vector_MemberSlot = __Cr_vector_a38e9<Builder_MemberSlot, allocator<Builder_MemberSlot>>;

#[cfg(feature = "redline")]
pub type __Cr_vector_Slot_60d2d = __Cr_vector_a38e9<Builder_Slot, allocator<Builder_Slot>>;

#[cfg(feature = "redline")]
pub type vector_BuiltinFunction = __Cr_vector_a38e9<BuiltinFunction, allocator<BuiltinFunction>>;

#[cfg(feature = "redline")]
pub type vector_BuiltinGlobal = __Cr_vector_a38e9<BuiltinGlobal, allocator<BuiltinGlobal>>;

#[cfg(feature = "redline")]
pub type vector_BuiltinType = __Cr_vector_a38e9<BuiltinType, allocator<BuiltinType>>;

#[cfg(feature = "redline")]
pub type vector_Member = __Cr_vector_a38e9<ClassMemberPlan_Member, allocator<ClassMemberPlan_Member>>;

#[cfg(feature = "redline")]
pub type vector_Region = __Cr_vector_a38e9<CoverageMap_Region, allocator<CoverageMap_Region>>;

#[cfg(feature = "redline")]
pub type vector_WatchRun = __Cr_vector_a38e9<CoverageMap_WatchRun, allocator<CoverageMap_WatchRun>>;

#[cfg(feature = "redline")]
pub type vector_DiscoveredApi = __Cr_vector_a38e9<DiscoveredApi, allocator<DiscoveredApi>>;

#[cfg(feature = "redline")]
pub type vector_DiscoveredMember = __Cr_vector_a38e9<DiscoveredMember, allocator<DiscoveredMember>>;

#[cfg(feature = "redline")]
pub type vector_EnumList = __Cr_vector_a38e9<EnumList, allocator<EnumList>>;

#[cfg(feature = "redline")]
pub type vector_DiscoveredSignatureEntry =
    __Cr_vector_a38e9<Environment_DiscoveredSignatureEntry, allocator<Environment_DiscoveredSignatureEntry>>;

#[cfg(feature = "redline")]
pub type vector_ExploreArg = __Cr_vector_a38e9<ExploreArg, allocator<ExploreArg>>;

#[cfg(feature = "redline")]
pub type vector_ExploreProbe = __Cr_vector_a38e9<ExploreProbe, allocator<ExploreProbe>>;

#[cfg(feature = "redline")]
pub type vector_TargetFlagEntry = __Cr_vector_a38e9<Fuzzer_TargetFlagEntry, allocator<Fuzzer_TargetFlagEntry>>;

#[cfg(feature = "redline")]
pub type vector_GenContext = __Cr_vector_a38e9<GenContext, allocator<GenContext>>;

#[cfg(feature = "redline")]
pub type vector_Generator_ptr = __Cr_vector_a38e9<*mut Generator, allocator<*mut Generator>>;

pub type vector_JsType = __Cr_vector_a38e9<u8, allocator<u8>>;

#[cfg(feature = "redline")]
pub type vector_JsonValue = __Cr_vector_a38e9<JsonValue, allocator<JsonValue>>;

#[cfg(feature = "redline")]
pub type vector_KnownKey = __Cr_vector_a38e9<KnownKey, allocator<KnownKey>>;

#[cfg(feature = "redline")]
pub type vector_Mutator_ptr = __Cr_vector_a38e9<*mut Mutator, allocator<*mut Mutator>>;

#[cfg(feature = "redline")]
pub type vector_NativeFunction = __Cr_vector_a38e9<NativeFunction, allocator<NativeFunction>>;

#[cfg(feature = "redline")]
pub type vector_OptionKey = __Cr_vector_a38e9<OptionKey, allocator<OptionKey>>;

#[cfg(feature = "redline")]
pub type vector_OptionsBag = __Cr_vector_a38e9<OptionsBag, allocator<OptionsBag>>;

#[cfg(feature = "redline")]
pub type vector_ParamSpec = __Cr_vector_a38e9<ParamSpec, allocator<ParamSpec>>;

#[cfg(feature = "redline")]
pub type vector_PrivateName = __Cr_vector_a38e9<PrivateName, allocator<PrivateName>>;

#[cfg(feature = "redline")]
pub type vector_Reducer_ptr = __Cr_vector_a38e9<*mut Reducer, allocator<*mut Reducer>>;

#[cfg(feature = "redline")]
pub type vector_ShapesGenerator = __Cr_vector_a38e9<ShapesGenerator, allocator<ShapesGenerator>>;

#[cfg(feature = "redline")]
pub type vector_Tunable_ptr = __Cr_vector_a38e9<*mut Tunable, allocator<*mut Tunable>>;

#[cfg(feature = "redline")]
pub type vector_Variable = __Cr_vector_a38e9<Variable, allocator<Variable>>;

#[cfg(feature = "redline")]
pub type vector_WasmSignature = __Cr_vector_a38e9<WasmSignature, allocator<WasmSignature>>;

#[cfg(feature = "redline")]
pub type vector_Destructor = __Cr_vector_a38e9<Arena_Destructor, allocator<Arena_Destructor>>;

#[cfg(feature = "redline")]
pub type __Cr_vector_Segment_1b17d = __Cr_vector_a38e9<Arena_Segment, allocator<Arena_Segment>>;

#[cfg(feature = "redline")]
pub type vector_Binding_ptr = __Cr_vector_a38e9<*mut Binding, allocator<*mut Binding>>;

#[cfg(feature = "redline")]
pub type __Cr_vector_Expression_ptr_1a37f = __Cr_vector_a38e9<*mut Expression, allocator<*mut Expression>>;

#[cfg(feature = "redline")]
pub type __Cr_vector_Identifier_ptr_0287e = __Cr_vector_a38e9<*mut Identifier, allocator<*mut Identifier>>;

#[cfg(feature = "redline")]
pub type __Cr_vector_Node_ptr_bfb49 = __Cr_vector_a38e9<*mut Node, allocator<*mut Node>>;

#[cfg(feature = "redline")]
pub type vector_NodeSpan = __Cr_vector_a38e9<NodeSpan, allocator<NodeSpan>>;

#[cfg(feature = "redline")]
pub type vector_FunctionState = __Cr_vector_a38e9<Parser_FunctionState, allocator<Parser_FunctionState>>;

#[cfg(feature = "redline")]
pub type __Cr_vector_Scope_ptr_89828 = __Cr_vector_a38e9<*mut Scope, allocator<*mut Scope>>;

#[cfg(feature = "redline")]
pub type vector_AnnexBFunction = __Cr_vector_a38e9<ScopeBuilder_AnnexBFunction, allocator<ScopeBuilder_AnnexBFunction>>;

#[cfg(feature = "redline")]
pub type vector_PendingReference =
    __Cr_vector_a38e9<ScopeBuilder_PendingReference, allocator<ScopeBuilder_PendingReference>>;

#[cfg(feature = "redline")]
pub type __Cr_vector_Statement_ptr_35b77 = __Cr_vector_a38e9<*mut Statement, allocator<*mut Statement>>;

#[cfg(feature = "redline")]
pub type vector_SwitchCase_ptr = __Cr_vector_a38e9<*mut SwitchCase, allocator<*mut SwitchCase>>;

#[cfg(feature = "redline")]
pub type vector_TemplateElement_ptr = __Cr_vector_a38e9<*mut TemplateElement, allocator<*mut TemplateElement>>;

#[cfg(feature = "redline")]
pub type vector_VariableDeclarator_ptr = __Cr_vector_a38e9<*mut VariableDeclarator, allocator<*mut VariableDeclarator>>;

pub type vector_i16 = __Cr_vector_a38e9<i16, allocator<i16>>;

#[cfg(feature = "v8")]
pub type vector_e9c6 = __Cr_vector_a38e9<
    __map_const_iterator<__tree_const_iterator_19bc>,
    allocator<__map_const_iterator<__tree_const_iterator_19bc>>,
>;

#[cfg(feature = "v8")]
pub type vector_87f0 = __Cr_vector_a38e9<
    __map_const_iterator<__tree_const_iterator_d5e7>,
    allocator<__map_const_iterator<__tree_const_iterator_d5e7>>,
>;

#[cfg(feature = "shell")]
pub type vector_3d68 =
    __Cr_vector_a38e9<__map_iterator<__tree_iterator_c53f>, allocator<__map_iterator<__tree_iterator_c53f>>>;

#[cfg(feature = "v8")]
pub type vector___state_i8 = __Cr_vector_a38e9<__state_i8, allocator<__state_i8>>;

pub type vector_array_f64_8 = __Cr_vector_a38e9<__Cr_array_b7f31<f64, 8>, allocator_array_f64_8>;

pub type vector_array_f32_16 = __Cr_vector_a38e9<__Cr_array_b7f31<f32, 16>, allocator_array_f32_16>;

pub type vector_array_f32_8 = __Cr_vector_a38e9<__Cr_array_b7f31<f32, 8>, allocator_array_f32_8>;

pub type vector_array_i32_4 = __Cr_vector_a38e9<__Cr_array_b7f31<i32, 4>, allocator_array_i32_4>;

pub type vector_array_i16_16 = __Cr_vector_a38e9<__Cr_array_b7f31<i16, 16>, allocator_array_i16_16>;

pub type vector_array_i8_16 = __Cr_vector_a38e9<__Cr_array_b7f31<i8, 16>, allocator_array_i8_16>;

pub type vector_array_i8_32 = __Cr_vector_a38e9<__Cr_array_b7f31<i8, 32>, allocator_array_i8_32>;

pub type vector_array_u8_16 = __Cr_vector_a38e9<__Cr_array_b7f31<u8, 16>, allocator_array_u8_16>;

pub type vector_array_u8_32 = __Cr_vector_a38e9<__Cr_array_b7f31<u8, 32>, allocator_array_u8_32>;

pub type vector_array_usize_12 = __Cr_vector_a38e9<__Cr_array_b7f31<usize, 12>, allocator_array_usize_12>;

pub type vector_array_usize_4 = __Cr_vector_a38e9<__Cr_array_b7f31<usize, 4>, allocator_array_usize_4>;

pub type vector_array_usize_8 = __Cr_vector_a38e9<__Cr_array_b7f31<usize, 8>, allocator_array_usize_8>;

pub type vector_array_u16_16 = __Cr_vector_a38e9<__Cr_array_b7f31<u16, 16>, allocator_array_u16_16>;

#[cfg(feature = "unittests")]
pub type vector_array_Simd128_2 = __Cr_vector_a38e9<__Cr_array_b7f31<Simd128, 2>, allocator_array_Simd128_2>;

#[cfg(feature = "unittests")]
pub type vector_array_Simd128_3 = __Cr_vector_a38e9<__Cr_array_b7f31<Simd128, 3>, allocator_array_Simd128_3>;

#[cfg(feature = "unittests")]
pub type vector_array_Simd128_4 = __Cr_vector_a38e9<__Cr_array_b7f31<Simd128, 4>, allocator_array_Simd128_4>;

#[cfg(feature = "v8")]
pub type vector_csub_match = __Cr_vector_a38e9<sub_match<*const i8>, allocator<sub_match<*const i8>>>;

#[cfg(feature = "testing")]
pub type vector_path = __Cr_vector_a38e9<path, allocator<path>>;

#[cfg(feature = "unittests")]
pub type vector_list_CopyableAny = __Cr_vector_a38e9<list_CopyableAny, allocator<list_CopyableAny>>;

pub type vector_list_ElementOfImplCorpusType =
    __Cr_vector_a38e9<list_ElementOfImplCorpusType, allocator<list_ElementOfImplCorpusType>>;

pub type vector_list_i32 = __Cr_vector_a38e9<list_i32, allocator<list_i32>>;

pub type vector_list_tuple_i8 = __Cr_vector_a38e9<list_tuple_i8, allocator<list_tuple_i8>>;

#[cfg(feature = "unittests")]
pub type vector_a928 = __Cr_vector_a38e9<list_db77, allocator<list_db77>>;

#[cfg(feature = "unittests")]
pub type vector_ff05 =
    __Cr_vector_a38e9<list_tuple_ElementOfImplCorpusType_u8, allocator<list_tuple_ElementOfImplCorpusType_u8>>;

#[cfg(feature = "unittests")]
pub type vector_e717 = __Cr_vector_a38e9<list_6dd3, allocator<list_6dd3>>;

#[cfg(feature = "unittests")]
pub type vector_list_tuple_string_CopyableAny =
    __Cr_vector_a38e9<list_tuple_string_CopyableAny, allocator<list_tuple_string_CopyableAny>>;

#[cfg(feature = "unittests")]
pub type vector_479f = __Cr_vector_a38e9<list_ff33, allocator<list_ff33>>;

#[cfg(feature = "unittests")]
pub type vector_7d62 = __Cr_vector_a38e9<list_98dd, allocator<list_98dd>>;

#[cfg(feature = "unittests")]
pub type vector_957a = __Cr_vector_a38e9<list_c7b7, allocator<list_c7b7>>;

#[cfg(feature = "unittests")]
pub type vector_4e46 = __Cr_vector_a38e9<list_c801, allocator<list_c801>>;

#[cfg(feature = "unittests")]
pub type vector_e374 =
    __Cr_vector_a38e9<list_tuple_u8_ElementOfImplCorpusType, allocator<list_tuple_u8_ElementOfImplCorpusType>>;

#[cfg(feature = "unittests")]
pub type vector_358e = __Cr_vector_a38e9<list_24c3, allocator<list_24c3>>;

pub type vector_map_i32_i32 = __Cr_vector_a38e9<map_i32_i32, allocator<map_i32_i32>>;

#[cfg(feature = "unittests")]
pub type vector_map_string_Value = __Cr_vector_a38e9<map_string_Value, allocator<map_string_Value>>;

#[cfg(feature = "torque_base")]
pub type vector_optional_const_Type_ptr =
    __Cr_vector_a38e9<__Cr_optional_15d95<*const Type>, allocator<__Cr_optional_15d95<*const Type>>>;

#[cfg(feature = "unittests")]
pub type vector_optional_ASTNode =
    __Cr_vector_a38e9<__Cr_optional_695cf<ASTNode, __optional_move_base_ASTNode_0>, allocator_optional_ASTNode>;

pub type vector_optional_i32 = __Cr_vector_a38e9<__Cr_optional_15d95<i32>, allocator<__Cr_optional_15d95<i32>>>;

pub type vector_pair_i8_i8 = __Cr_vector_a38e9<pair<i8, i8>, allocator_pair_i8_i8>;

pub type vector_pair_const_i8_ptr_const_i8_ptr =
    __Cr_vector_a38e9<pair<*const i8, *const i8>, allocator_pair_const_i8_ptr_const_i8_ptr>;

pub type vector_pair_const_i8_ptr_i32 = __Cr_vector_a38e9<pair<*const i8, i32>, allocator_pair_const_i8_ptr_i32>;

#[cfg(feature = "redline")]
pub type vector_8dc0 = __Cr_vector_a38e9<pair<*const BuiltinGlobal, *const BuiltinFunction>, allocator_ab0e>;

pub type vector_pair_const_UseCounterFeature_i32 =
    __Cr_vector_a38e9<pair<u32, i32>, allocator_pair_const_UseCounterFeature_i32>;

pub type vector_035c = __Cr_vector_a38e9<pair<*const rt::c_void, *const rt::c_void>, allocator_1e21>;

#[cfg(feature = "unittests")]
pub type vector_pair_HeapObjectHeader_ptr_bool =
    __Cr_vector_a38e9<pair<*mut HeapObjectHeader, bool>, allocator_pair_HeapObjectHeader_ptr_bool>;

pub type vector_pair_f64_usize = __Cr_vector_a38e9<pair<f64, usize>, allocator_pair_f64_usize>;

pub type vector_pair_i32_i32 = __Cr_vector_a38e9<pair<i32, i32>, allocator_pair_const_i32_i32>;

pub type vector_pair_i32_usize = __Cr_vector_a38e9<pair<i32, usize>, allocator_pair_i32_usize>;

#[cfg(feature = "v8")]
pub type vector_pair_i32_Label_ptr = __Cr_vector_a38e9<pair<i32, *mut Label>, allocator_pair_i32_Label_ptr>;

#[cfg(feature = "v8")]
pub type vector_pair_i32_ValueNode_ptr = __Cr_vector_a38e9<pair<i32, *mut ValueNode>, allocator_pair_i32_ValueNode_ptr>;

#[cfg(feature = "v8")]
pub type vector_pair_i32_String16 = __Cr_vector_a38e9<pair<i32, String16>, allocator_pair_i32_String16>;

pub type vector_pair_isize_isize = __Cr_vector_a38e9<pair<isize, isize>, allocator_pair_isize_isize>;

#[cfg(feature = "redline")]
pub type vector_pair_Slot_Statement_ptr =
    __Cr_vector_a38e9<pair<Builder_Slot, *mut Statement>, allocator_pair_Slot_Statement_ptr>;

#[cfg(feature = "v8")]
pub type vector_3722 = __Cr_vector_a38e9<pair_9527, allocator<pair_9527>>;

#[cfg(feature = "v8")]
pub type vector_98fb =
    __Cr_vector_a38e9<pair_shared_ptr_NativeModule_bool, allocator<pair_shared_ptr_NativeModule_bool>>;

pub type vector_pair_span_const_u8_span_const_u8 =
    __Cr_vector_a38e9<pair_span_const_u8_span_const_u8, allocator<pair_span_const_u8_span_const_u8>>;

#[cfg(feature = "unittests")]
pub type vector_4495 = __Cr_vector_a38e9<pair_span_const_u8_9d38, allocator<pair_span_const_u8_9d38>>;

#[cfg(feature = "v8")]
pub type vector_3d19 = __Cr_vector_a38e9<pair_span_const_u8_f2cd, allocator<pair_span_const_u8_f2cd>>;

pub type vector_pair_span_const_u8_member =
    __Cr_vector_a38e9<pair_span_const_u8_member, allocator<pair_span_const_u8_member>>;

#[cfg(feature = "unittests")]
pub type vector_pair_string_Value = __Cr_vector_a38e9<pair_const_string_Value, allocator<pair_const_string_Value>>;

pub type vector_pair_string_f64 = __Cr_vector_a38e9<pair_const_string_f64, allocator<pair_const_string_f64>>;

#[cfg(feature = "unittests")]
pub type vector_pair_string_Regexp_ptr = __Cr_vector_a38e9<pair_string_Regexp_ptr, allocator<pair_string_Regexp_ptr>>;

#[cfg(feature = "redline")]
pub type __Cr_vector_pair_string_JsonValue_da383 =
    __Cr_vector_a38e9<pair_string_JsonValue, allocator<pair_string_JsonValue>>;

pub type vector_pair_string_string =
    __Cr_vector_a38e9<pair_const_string_const_string, allocator<pair_const_string_const_string>>;

impl rt::Destroy for vector_pair_string_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_string_string) { vector_pair_string_string::__Cr_dtor_d083d(this) }
}

pub type vector_pair_string_usize = __Cr_vector_a38e9<pair_const_string_usize, allocator<pair_const_string_usize>>;

#[cfg(feature = "shell")]
pub type vector_pair_string_Counter_ptr =
    __Cr_vector_a38e9<pair_const_string_Counter_ptr, allocator<pair_const_string_Counter_ptr>>;

#[cfg(feature = "unittests")]
pub type vector_pair_string_ByteSize = __Cr_vector_a38e9<pair_string_ByteSize, allocator<pair_string_ByteSize>>;

#[cfg(feature = "torque_base")]
pub type __Cr_vector_pair_string_JsonValue_37168 =
    __Cr_vector_a38e9<pair_const_string_JsonValue, allocator<pair_const_string_JsonValue>>;

pub type vector_pair_string_view_bool = __Cr_vector_a38e9<pair_string_view_bool, allocator<pair_string_view_bool>>;

pub type vector_pair_string_view_i32 =
    __Cr_vector_a38e9<pair_const_string_view_i32, allocator<pair_const_string_view_i32>>;

#[cfg(feature = "redline")]
pub type vector_pair_string_view_Expression_ptr =
    __Cr_vector_a38e9<pair_string_view_Expression_ptr, allocator<pair_string_view_Expression_ptr>>;

pub type vector_pair_string_view_string_view =
    __Cr_vector_a38e9<pair_string_view_string_view, allocator<pair_string_view_string_view>>;

pub type vector_pair_vector_i32_vector_i32 =
    __Cr_vector_a38e9<pair<vector_i32, vector_i32>, allocator_pair_vector_i32_vector_i32>;

#[cfg(feature = "unittests")]
pub type vector_542c = __Cr_vector_a38e9<pair_3bd7, allocator<pair_3bd7>>;

pub type vector_pair_u32_f64 = __Cr_vector_a38e9<pair<u32, f64>, allocator_pair_u32_f64>;

pub type vector_pair_u32_string = __Cr_vector_a38e9<pair_const_u32_string, allocator<pair_const_u32_string>>;

pub type vector_pair_u32_u8 = __Cr_vector_a38e9<pair<u32, u8>, allocator_pair_u32_u8>;

pub type vector_pair_u32_u32 = __Cr_vector_a38e9<pair<u32, u32>, allocator_pair_u32_u32>;

#[cfg(feature = "v8")]
pub type vector_pair_u32_CallTargetVector =
    __Cr_vector_a38e9<pair_u32_CallTargetVector, allocator<pair_u32_CallTargetVector>>;

#[cfg(feature = "v8")]
pub type __Cr_vector_pair_u32_UnresolvedForwardRef_2e3d5 =
    __Cr_vector_a38e9<__Cr_pair_u32_UnresolvedForwardRef_55b09, allocator<__Cr_pair_u32_UnresolvedForwardRef_55b09>>;

#[cfg(feature = "v8")]
pub type __Cr_vector_pair_u32_UnresolvedForwardRef_bf14a =
    __Cr_vector_a38e9<__Cr_pair_u32_UnresolvedForwardRef_a616e, allocator<__Cr_pair_u32_UnresolvedForwardRef_a616e>>;

pub type __Cr_vector_pair_fn_void_ptr_f3cfc =
    __Cr_vector_a38e9<__Cr_pair_fn_void_ptr_0232b, allocator<__Cr_pair_fn_void_ptr_0232b>>;

pub type vector_pair_usize_const_i8_ptr = __Cr_vector_a38e9<pair<usize, *const i8>, allocator_pair_usize_const_i8_ptr>;

pub type vector_pair_usize_i32 = __Cr_vector_a38e9<pair<usize, i32>, allocator_pair_const_usize_i32>;

pub type vector_pair_usize_u32 = __Cr_vector_a38e9<pair<usize, u32>, allocator_pair_usize_u32>;

pub type vector_pair_usize_usize = __Cr_vector_a38e9<pair<usize, usize>, allocator_pair_usize_usize>;

#[cfg(feature = "v8")]
pub type vector_pair_usize_NormalPage_ptr =
    __Cr_vector_a38e9<pair<usize, *mut crate::src::heap::normal_page::NormalPage>, allocator_pair_usize_NormalPage_ptr>;

#[cfg(feature = "v8")]
pub type vector_pair_Global_Context_const_i8_ptr =
    __Cr_vector_a38e9<pair_Global_Context_const_i8_ptr, allocator<pair_Global_Context_const_i8_ptr>>;

#[cfg(feature = "shell")]
pub type vector_85a0 =
    __Cr_vector_a38e9<pair_Global_String__Global_Module, allocator<pair_Global_String__Global_Module>>;

#[cfg(feature = "v8")]
pub type vector_pair_JSDispatchHandle_u16 =
    __Cr_vector_a38e9<pair_JSDispatchHandle_u16, allocator<pair_JSDispatchHandle_u16>>;

#[cfg(feature = "v8")]
pub type vector_4606 =
    __Cr_vector_a38e9<pair<*mut GlobalHandles_Node, GlobalHandles_PendingPhantomCallback>, allocator_a281>;

#[cfg(feature = "v8")]
pub type vector_7679 = __Cr_vector_a38e9<pair_41d9, allocator<pair_41d9>>;

#[cfg(feature = "v8")]
pub type vector_pair_Handle_Object_Handle_Object =
    __Cr_vector_a38e9<pair_Handle_Object_Handle_Object, allocator<pair_Handle_Object_Handle_Object>>;

#[cfg(feature = "v8")]
pub type vector_61ba = __Cr_vector_a38e9<pair_a11d, allocator<pair_a11d>>;

#[cfg(feature = "v8")]
pub type vector_1435 = __Cr_vector_a38e9<pair_1640, allocator<pair_1640>>;

#[cfg(feature = "v8")]
pub type vector_27de = __Cr_vector_a38e9<pair_Literal_ptr_f5fa, allocator<pair_Literal_ptr_f5fa>>;

#[cfg(feature = "v8")]
pub type vector_108e = __Cr_vector_a38e9<pair_Literal_ptr_7e99, allocator<pair_Literal_ptr_7e99>>;

#[cfg(feature = "v8")]
pub type vector_b750 = __Cr_vector_a38e9<pair<ParallelWorkItem, *mut MutablePage>, allocator_9892>;

#[cfg(feature = "v8")]
pub type vector_pair_Variable_ptr_Variable_ptr = __Cr_vector_a38e9<
    pair<*mut crate::src::ast::variables::Variable, *mut crate::src::ast::variables::Variable>,
    allocator_pair_Variable_ptr_Variable_ptr,
>;

#[cfg(feature = "v8")]
pub type vector_pair_VariableProxy_ptr_i32 =
    __Cr_vector_a38e9<pair<*mut VariableProxy, i32>, allocator_pair_VariableProxy_ptr_i32>;

#[cfg(feature = "unittests")]
pub type vector_4224 = __Cr_vector_a38e9<pair<LocationOperand, LocationOperand>, allocator_0420>;

#[cfg(feature = "v8")]
pub type vector_pair_OpIndex_Type =
    __Cr_vector_a38e9<pair<OpIndex, crate::src::compiler::turboshaft::types::Type>, allocator_pair_OpIndex_Type>;

#[cfg(feature = "torque_base")]
pub type vector_pair_GenericCallable_ptr_string =
    __Cr_vector_a38e9<pair_GenericCallable_ptr_string, allocator<pair_GenericCallable_ptr_string>>;

#[cfg(feature = "torque_base")]
pub type vector_c912 = __Cr_vector_a38e9<pair<SourcePosition, SourcePosition>, allocator_6962>;

#[cfg(feature = "torque_base")]
pub type vector_pair_TorqueMacro_ptr_SourceId =
    __Cr_vector_a38e9<pair<*mut TorqueMacro, SourceId>, allocator_pair_TorqueMacro_ptr_SourceId>;

#[cfg(feature = "testing")]
pub type vector_pair_WasmValue_WasmValue =
    __Cr_vector_a38e9<pair<WasmValue, WasmValue>, allocator_pair_WasmValue_WasmValue>;

#[cfg(feature = "v8")]
pub type vector_b469 = __Cr_vector_a38e9<pair<String16, unique_ptr_DictionaryValue>, allocator_772a>;

#[cfg(feature = "unittests")]
pub type vector_pair_fn_const_void_ptr = __Cr_vector_a38e9<pair_fn_const_void_ptr, allocator<pair_fn_const_void_ptr>>;

#[cfg(feature = "v8")]
pub type __Cr_vector_pair_fn_void_ptr_44f57 =
    __Cr_vector_a38e9<__Cr_pair_fn_void_ptr_b2c61, allocator<__Cr_pair_fn_void_ptr_b2c61>>;

#[cfg(feature = "v8")]
pub type __Cr_vector_pair_fn_void_ptr_13e9a =
    __Cr_vector_a38e9<__Cr_pair_fn_void_ptr_77475, allocator<__Cr_pair_fn_void_ptr_77475>>;

pub type vector_set_i32 = __Cr_vector_a38e9<set_i32, allocator<set_i32>>;

#[cfg(feature = "redline")]
pub type vector_ProgramPtr = __Cr_vector_a38e9<shared_ptr<Program, *const Program>, allocator_ProgramPtr>;

#[cfg(feature = "testing")]
pub type vector_shared_ptr_ExpectationBase =
    __Cr_vector_a38e9<shared_ptr<ExpectationBase>, allocator<shared_ptr<ExpectationBase>>>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo_eeb68 =
    __Cr_vector_a38e9<__Cr_shared_ptr_TestInfo_32115, allocator<__Cr_shared_ptr_TestInfo_32115>>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo_871e8 =
    __Cr_vector_a38e9<__Cr_shared_ptr_TestInfo_48e9b, allocator<__Cr_shared_ptr_TestInfo_48e9b>>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo_fdbed =
    __Cr_vector_a38e9<__Cr_shared_ptr_TestInfo_a4087, allocator<__Cr_shared_ptr_TestInfo_a4087>>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo_57624 =
    __Cr_vector_a38e9<__Cr_shared_ptr_TestInfo_ace03, allocator<__Cr_shared_ptr_TestInfo_ace03>>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo_2531f =
    __Cr_vector_a38e9<__Cr_shared_ptr_TestInfo_e1c50, allocator<__Cr_shared_ptr_TestInfo_e1c50>>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo_f577d =
    __Cr_vector_a38e9<__Cr_shared_ptr_TestInfo_e090a, allocator<__Cr_shared_ptr_TestInfo_e090a>>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo_1a3bf =
    __Cr_vector_a38e9<__Cr_shared_ptr_TestInfo_70141, allocator<__Cr_shared_ptr_TestInfo_70141>>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo_d5991 =
    __Cr_vector_a38e9<__Cr_shared_ptr_TestInfo_d1edd, allocator<__Cr_shared_ptr_TestInfo_d1edd>>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo_5d743 =
    __Cr_vector_a38e9<__Cr_shared_ptr_TestInfo_dd7a5, allocator<__Cr_shared_ptr_TestInfo_dd7a5>>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo_a7ce3 =
    __Cr_vector_a38e9<__Cr_shared_ptr_TestInfo_292c7, allocator<__Cr_shared_ptr_TestInfo_292c7>>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo_2534f =
    __Cr_vector_a38e9<__Cr_shared_ptr_TestInfo_b1149, allocator<__Cr_shared_ptr_TestInfo_b1149>>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo_f3df1 =
    __Cr_vector_a38e9<__Cr_shared_ptr_TestInfo_58c94, allocator<__Cr_shared_ptr_TestInfo_58c94>>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo_70ab3 =
    __Cr_vector_a38e9<__Cr_shared_ptr_TestInfo_47978, allocator<__Cr_shared_ptr_TestInfo_47978>>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo_cdd26 =
    __Cr_vector_a38e9<__Cr_shared_ptr_TestInfo_a4fb9, allocator<__Cr_shared_ptr_TestInfo_a4fb9>>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo_a3541 =
    __Cr_vector_a38e9<__Cr_shared_ptr_TestInfo_8fbc1, allocator<__Cr_shared_ptr_TestInfo_8fbc1>>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo_632c0 =
    __Cr_vector_a38e9<__Cr_shared_ptr_TestInfo_acf37, allocator<__Cr_shared_ptr_TestInfo_acf37>>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo_6d519 =
    __Cr_vector_a38e9<__Cr_shared_ptr_TestInfo_e733f, allocator<__Cr_shared_ptr_TestInfo_e733f>>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo_193a0 =
    __Cr_vector_a38e9<__Cr_shared_ptr_TestInfo_906d9, allocator<__Cr_shared_ptr_TestInfo_906d9>>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo_4a03c =
    __Cr_vector_a38e9<__Cr_shared_ptr_TestInfo_36875, allocator<__Cr_shared_ptr_TestInfo_36875>>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo_e28bd =
    __Cr_vector_a38e9<__Cr_shared_ptr_TestInfo_ac99e, allocator<__Cr_shared_ptr_TestInfo_ac99e>>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo_20c2f =
    __Cr_vector_a38e9<__Cr_shared_ptr_TestInfo_d00de, allocator<__Cr_shared_ptr_TestInfo_d00de>>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo_fa185 =
    __Cr_vector_a38e9<__Cr_shared_ptr_TestInfo_03b8b, allocator<__Cr_shared_ptr_TestInfo_03b8b>>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo_b8bd5 =
    __Cr_vector_a38e9<__Cr_shared_ptr_TestInfo_f29e3, allocator<__Cr_shared_ptr_TestInfo_f29e3>>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo_0092b =
    __Cr_vector_a38e9<__Cr_shared_ptr_TestInfo_01db1, allocator<__Cr_shared_ptr_TestInfo_01db1>>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo_9e897 =
    __Cr_vector_a38e9<__Cr_shared_ptr_TestInfo_26190, allocator<__Cr_shared_ptr_TestInfo_26190>>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo_270d1 =
    __Cr_vector_a38e9<__Cr_shared_ptr_TestInfo_99cfa, allocator<__Cr_shared_ptr_TestInfo_99cfa>>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo_1d077 =
    __Cr_vector_a38e9<__Cr_shared_ptr_TestInfo_9a36f, allocator<__Cr_shared_ptr_TestInfo_9a36f>>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo_e6c2f =
    __Cr_vector_a38e9<__Cr_shared_ptr_TestInfo_89a4d, allocator<__Cr_shared_ptr_TestInfo_89a4d>>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo_434f9 =
    __Cr_vector_a38e9<__Cr_shared_ptr_TestInfo_22a01, allocator<__Cr_shared_ptr_TestInfo_22a01>>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo_c208e =
    __Cr_vector_a38e9<__Cr_shared_ptr_TestInfo_b693c, allocator<__Cr_shared_ptr_TestInfo_b693c>>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo_88c5a =
    __Cr_vector_a38e9<__Cr_shared_ptr_TestInfo_42626, allocator<__Cr_shared_ptr_TestInfo_42626>>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo_4264b =
    __Cr_vector_a38e9<__Cr_shared_ptr_TestInfo_4a05c, allocator<__Cr_shared_ptr_TestInfo_4a05c>>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo_1d6b5 =
    __Cr_vector_a38e9<__Cr_shared_ptr_TestInfo_012c5, allocator<__Cr_shared_ptr_TestInfo_012c5>>;

#[cfg(feature = "shell")]
pub type vector_shared_ptr_AsyncHooksWrap =
    __Cr_vector_a38e9<shared_ptr<AsyncHooksWrap>, allocator<shared_ptr<AsyncHooksWrap>>>;

#[cfg(feature = "v8")]
pub type __Cr_vector_shared_ptr_BackingStore_3182a =
    __Cr_vector_a38e9<shared_ptr<BackingStore>, allocator<shared_ptr<BackingStore>>>;

#[cfg(feature = "v8")]
pub type vector_shared_ptr_Global_Value =
    __Cr_vector_a38e9<shared_ptr<Global<crate::include::v8_value::Value>>, allocator_shared_ptr_Global_Value>;

#[cfg(feature = "v8")]
pub type __Cr_vector_shared_ptr_BackingStore_ac584 = __Cr_vector_a38e9<
    shared_ptr<crate::src::objects::backing_store::BackingStore>,
    allocator<shared_ptr<crate::src::objects::backing_store::BackingStore>>,
>;

#[cfg(feature = "v8")]
pub type vector_shared_ptr_NativeModule =
    __Cr_vector_a38e9<shared_ptr<NativeModule>, allocator<shared_ptr<NativeModule>>>;

#[cfg(feature = "v8")]
pub type vector_shared_ptr_SectionBuffer = __Cr_vector_a38e9<
    shared_ptr<StreamingDecoder_SectionBuffer>,
    allocator<shared_ptr<StreamingDecoder_SectionBuffer>>,
>;

#[cfg(feature = "v8")]
pub type vector_shared_ptr_AsyncStackTrace =
    __Cr_vector_a38e9<shared_ptr<AsyncStackTrace>, allocator<shared_ptr<AsyncStackTrace>>>;

#[cfg(feature = "v8")]
pub type vector_shared_ptr_StackFrame = __Cr_vector_a38e9<shared_ptr<StackFrame>, allocator<shared_ptr<StackFrame>>>;

#[cfg(feature = "v8")]
pub type vector_shared_ptr_V8DebuggerScript =
    __Cr_vector_a38e9<shared_ptr<V8DebuggerScript>, allocator<shared_ptr<V8DebuggerScript>>>;

pub type vector_span_const_i8 = __Cr_vector_a38e9<__Cr_span_af3c9<i8, *const i8>, allocator_span_const_i8>;

#[cfg(feature = "v8")]
pub type vector_ssub_match = __Cr_vector_a38e9<sub_match<__wrap_iter<*const i8>>, allocator_ssub_match>;

pub type vector_string = __Cr_vector_a38e9<basic_string<i8>, allocator<basic_string<i8>>>;

impl rt::Destroy for vector_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_string) { vector_string::__Cr_dtor_81355(this) }
}

pub type vector_string_view = __Cr_vector_a38e9<basic_string_view<i8, char_traits_i8>, allocator_string_view>;

#[cfg(feature = "v8")]
pub type vector_thread = __Cr_vector_a38e9<thread, allocator<thread>>;

pub type vector_tuple_bool = __Cr_vector_a38e9<__Cr_tuple_39ed7<bool>, allocator<__Cr_tuple_39ed7<bool>>>;

pub type vector_tuple_i8 = __Cr_vector_a38e9<__Cr_tuple_39ed7<i8>, allocator<__Cr_tuple_39ed7<i8>>>;

#[cfg(feature = "unittests")]
pub type vector_tuple_const_i8_ptr_i32 = __Cr_vector_a38e9<tuple_const_i8_ptr_i32, allocator<tuple_const_i8_ptr_i32>>;

#[cfg(feature = "v8")]
pub type vector_c426 = __Cr_vector_a38e9<tuple_const_i8_ptr_601b, allocator<tuple_const_i8_ptr_601b>>;

#[cfg(feature = "v8")]
pub type vector_a11f = __Cr_vector_a38e9<tuple_const_i8_ptr_0dbc, allocator<tuple_const_i8_ptr_0dbc>>;

pub type vector_tuple_f64 = __Cr_vector_a38e9<__Cr_tuple_39ed7<f64>, allocator<__Cr_tuple_39ed7<f64>>>;

#[cfg(feature = "unittests")]
pub type vector_164e = __Cr_vector_a38e9<tuple_CopyableAny_7dda, allocator<tuple_CopyableAny_7dda>>;

#[cfg(feature = "unittests")]
pub type vector_9bb9 = __Cr_vector_a38e9<tuple_CopyableAny_aefe, allocator<tuple_CopyableAny_aefe>>;

#[cfg(feature = "unittests")]
pub type vector_tuple_CopyableAny_CopyableAny =
    __Cr_vector_a38e9<tuple_CopyableAny_CopyableAny, allocator<tuple_CopyableAny_CopyableAny>>;

#[cfg(feature = "unittests")]
pub type vector_tuple_CopyableAny =
    __Cr_vector_a38e9<__Cr_tuple_39ed7<CopyableAny>, allocator<__Cr_tuple_39ed7<CopyableAny>>>;

#[cfg(feature = "unittests")]
pub type vector_70a6 = __Cr_vector_a38e9<tuple_b38f, allocator<tuple_b38f>>;

#[cfg(feature = "unittests")]
pub type vector_8c51 = __Cr_vector_a38e9<tuple_1705, allocator<tuple_1705>>;

#[cfg(feature = "unittests")]
pub type vector_a206 = __Cr_vector_a38e9<tuple_c20e, allocator<tuple_c20e>>;

#[cfg(feature = "unittests")]
pub type vector_59b6 = __Cr_vector_a38e9<tuple_5abf, allocator<tuple_5abf>>;

#[cfg(feature = "unittests")]
pub type vector_7325 = __Cr_vector_a38e9<tuple_8723, allocator<tuple_8723>>;

#[cfg(feature = "unittests")]
pub type vector_ef39 = __Cr_vector_a38e9<tuple_59c5, allocator<tuple_59c5>>;

#[cfg(feature = "unittests")]
pub type vector_e5dc = __Cr_vector_a38e9<tuple_cefd, allocator<tuple_cefd>>;

#[cfg(feature = "unittests")]
pub type vector_3270 = __Cr_vector_a38e9<tuple_225c, allocator<tuple_225c>>;

#[cfg(feature = "unittests")]
pub type vector_ef34 = __Cr_vector_a38e9<tuple_292b, allocator<tuple_292b>>;

#[cfg(feature = "unittests")]
pub type vector_tuple_ElementOfImplCorpusType_u8 =
    __Cr_vector_a38e9<tuple_ElementOfImplCorpusType_u8, allocator<tuple_ElementOfImplCorpusType_u8>>;

pub type vector_tuple_ElementOfImplCorpusType =
    __Cr_vector_a38e9<__Cr_tuple_39ed7<usize>, allocator<__Cr_tuple_39ed7<usize>>>;

#[cfg(feature = "unittests")]
pub type vector_7d3a =
    __Cr_vector_a38e9<tuple_ASTNode_CopyableAny_CopyableAny, allocator<tuple_ASTNode_CopyableAny_CopyableAny>>;

#[cfg(feature = "unittests")]
pub type vector_tuple_i32_i32_tuple_i32 =
    __Cr_vector_a38e9<tuple_i32_i32_tuple_i32, allocator<tuple_i32_i32_tuple_i32>>;

#[cfg(feature = "unittests")]
pub type vector_tuple_i32_i32_vector_u8_bool =
    __Cr_vector_a38e9<tuple_i32_i32_vector_u8_bool, allocator<tuple_i32_i32_vector_u8_bool>>;

#[cfg(feature = "unittests")]
pub type vector_tuple_i32_i32_vector_u8 =
    __Cr_vector_a38e9<tuple_i32_i32_vector_u8, allocator<tuple_i32_i32_vector_u8>>;

pub type vector_tuple_i32 = __Cr_vector_a38e9<__Cr_tuple_39ed7<i32>, allocator<__Cr_tuple_39ed7<i32>>>;

pub type vector_tuple_array_i32_4 = __Cr_vector_a38e9<tuple_array_i32_4, allocator<tuple_array_i32_4>>;

#[cfg(feature = "unittests")]
pub type vector_3be4 = __Cr_vector_a38e9<tuple_array_Simd128_4_a123, allocator<tuple_array_Simd128_4_a123>>;

#[cfg(feature = "unittests")]
pub type vector_tuple_list_CopyableAny =
    __Cr_vector_a38e9<__Cr_tuple_39ed7<list_CopyableAny>, allocator<__Cr_tuple_39ed7<list_CopyableAny>>>;

#[cfg(feature = "unittests")]
pub type vector_tuple_list_i32_list_i32 =
    __Cr_vector_a38e9<tuple_list_i32_list_i32, allocator<tuple_list_i32_list_i32>>;

#[cfg(feature = "unittests")]
pub type vector_c082 = __Cr_vector_a38e9<tuple_fff1, allocator<tuple_fff1>>;

#[cfg(feature = "unittests")]
pub type vector_e2f6 = __Cr_vector_a38e9<
    __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    allocator<__Cr_tuple_39ed7<list_tuple_string_CopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type vector_fd53 = __Cr_vector_a38e9<tuple_4b37, allocator<tuple_4b37>>;

#[cfg(feature = "unittests")]
pub type vector_5554 = __Cr_vector_a38e9<tuple_7018, allocator<tuple_7018>>;

#[cfg(feature = "unittests")]
pub type vector_82ca = __Cr_vector_a38e9<__Cr_tuple_39ed7<list_c801>, allocator<__Cr_tuple_39ed7<list_c801>>>;

#[cfg(feature = "unittests")]
pub type vector_9887 = __Cr_vector_a38e9<tuple_5bd2, allocator<tuple_5bd2>>;

#[cfg(feature = "unittests")]
pub type vector_891e = __Cr_vector_a38e9<__Cr_tuple_39ed7<list_24c3>, allocator<__Cr_tuple_39ed7<list_24c3>>>;

#[cfg(feature = "unittests")]
pub type vector_tuple_set_i32_set_i32 = __Cr_vector_a38e9<tuple_set_i32_set_i32, allocator<tuple_set_i32_set_i32>>;

#[cfg(feature = "unittests")]
pub type vector_tuple_string_CopyableAny =
    __Cr_vector_a38e9<tuple_string_CopyableAny, allocator<tuple_string_CopyableAny>>;

#[cfg(feature = "unittests")]
pub type vector_tuple_string_string = __Cr_vector_a38e9<tuple_string_string, allocator<tuple_string_string>>;

#[cfg(feature = "unittests")]
pub type vector_tuple_string_Flags_vector_u8 =
    __Cr_vector_a38e9<tuple_string_Flags_vector_u8, allocator<tuple_string_Flags_vector_u8>>;

#[cfg(feature = "unittests")]
pub type vector_tuple_string_Flags_vector_u16 =
    __Cr_vector_a38e9<tuple_string_Flags_vector_u16, allocator<tuple_string_Flags_vector_u16>>;

pub type vector_tuple_string = __Cr_vector_a38e9<__Cr_tuple_39ed7<basic_string<i8>>, allocator_tuple_string>;

#[cfg(feature = "unittests")]
pub type vector_0e9d = __Cr_vector_a38e9<tuple_8356, allocator<tuple_8356>>;

#[cfg(feature = "unittests")]
pub type vector_tuple_tuple_CopyableAny =
    __Cr_vector_a38e9<__Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>, allocator_tuple_tuple_CopyableAny>;

pub type vector_304f = __Cr_vector_a38e9<__Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>, allocator_419f>;

#[cfg(feature = "unittests")]
pub type vector_0429 = __Cr_vector_a38e9<__Cr_tuple_39ed7<tuple_fff1>, allocator<__Cr_tuple_39ed7<tuple_fff1>>>;

#[cfg(feature = "unittests")]
pub type vector_e52f = __Cr_vector_a38e9<__Cr_tuple_39ed7<tuple_f893>, allocator<__Cr_tuple_39ed7<tuple_f893>>>;

#[cfg(feature = "unittests")]
pub type vector_7609 = __Cr_vector_a38e9<
    __Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>,
    allocator<__Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>>,
>;

#[cfg(feature = "unittests")]
pub type vector_934a = __Cr_vector_a38e9<tuple_7caf, allocator<tuple_7caf>>;

#[cfg(feature = "unittests")]
pub type vector_2619 = __Cr_vector_a38e9<__Cr_tuple_39ed7<variant_09ab>, allocator<__Cr_tuple_39ed7<variant_09ab>>>;

#[cfg(feature = "unittests")]
pub type vector_b57b = __Cr_vector_a38e9<tuple_d73d, allocator<tuple_d73d>>;

#[cfg(feature = "unittests")]
pub type vector_d124 = __Cr_vector_a38e9<tuple_f893, allocator<tuple_f893>>;

#[cfg(feature = "unittests")]
pub type vector_tuple_variant_Flag_Flag = __Cr_vector_a38e9<
    __Cr_tuple_39ed7<variant_ExitCodeT_SignalT>,
    allocator<__Cr_tuple_39ed7<variant_ExitCodeT_SignalT>>,
>;

#[cfg(feature = "unittests")]
pub type vector_tuple_vector_i32_i32 = __Cr_vector_a38e9<tuple_vector_i32_i32, allocator<tuple_vector_i32_i32>>;

#[cfg(feature = "unittests")]
pub type vector_tuple_vector_Module =
    __Cr_vector_a38e9<__Cr_tuple_39ed7<vector_Module>, allocator<__Cr_tuple_39ed7<vector_Module>>>;

#[cfg(feature = "unittests")]
pub type vector_tuple_u8_ElementOfImplCorpusType =
    __Cr_vector_a38e9<tuple_u8_ElementOfImplCorpusType, allocator<tuple_u8_ElementOfImplCorpusType>>;

#[cfg(feature = "v8")]
pub type vector_tuple_u32_u32_u32 = __Cr_vector_a38e9<tuple_u32_u32_u32, allocator<tuple_u32_u32_u32>>;

pub type vector_tuple_u32 = __Cr_vector_a38e9<__Cr_tuple_39ed7<u32>, allocator<__Cr_tuple_39ed7<u32>>>;

#[cfg(feature = "unittests")]
pub type vector_tuple_ModuleGraphSpec =
    __Cr_vector_a38e9<__Cr_tuple_39ed7<ModuleGraphSpec>, allocator<__Cr_tuple_39ed7<ModuleGraphSpec>>>;

#[cfg(feature = "shell")]
pub type vector_3df2 = __Cr_vector_a38e9<tuple_Global_Promise_67ea, allocator<tuple_Global_Promise_67ea>>;

#[cfg(feature = "v8")]
pub type vector_tuple_Flag_ptr_Flag_ptr =
    __Cr_vector_a38e9<tuple_Flag_ptr_Flag_ptr, allocator<tuple_Flag_ptr_Flag_ptr>>;

#[cfg(feature = "v8")]
pub type vector_4946 =
    __Cr_vector_a38e9<tuple_Tagged_HeapObject_SlotType_usize, allocator<tuple_Tagged_HeapObject_SlotType_usize>>;

#[cfg(feature = "unittests")]
pub type vector_d8ff = __Cr_vector_a38e9<tuple_WasmOpcode_7741, allocator<tuple_WasmOpcode_7741>>;

#[cfg(feature = "unittests")]
pub type vector_tuple_WasmOpcode_Float32_Float32 =
    __Cr_vector_a38e9<tuple_WasmOpcode_Float32_Float32, allocator<tuple_WasmOpcode_Float32_Float32>>;

#[cfg(feature = "unittests")]
pub type vector_tuple_WasmOpcode_Float32 =
    __Cr_vector_a38e9<tuple_WasmOpcode_Float32, allocator<tuple_WasmOpcode_Float32>>;

#[cfg(feature = "unittests")]
pub type vector_5a2f = __Cr_vector_a38e9<tuple_WasmOpcode_ca5a, allocator<tuple_WasmOpcode_ca5a>>;

#[cfg(feature = "unittests")]
pub type vector_71c5 = __Cr_vector_a38e9<tuple_WasmOpcode_913c, allocator<tuple_WasmOpcode_913c>>;

#[cfg(feature = "unittests")]
pub type vector_b755 = __Cr_vector_a38e9<tuple_WasmOpcode_25df, allocator<tuple_WasmOpcode_25df>>;

#[cfg(feature = "cctest")]
pub type vector_unique_ptr_MockTraceObject =
    __Cr_vector_a38e9<unique_ptr_MockTraceObject, allocator<unique_ptr_MockTraceObject>>;

#[cfg(feature = "cctest")]
pub type vector_unique_ptr_ApiTestFuzzer =
    __Cr_vector_a38e9<unique_ptr_ApiTestFuzzer, allocator<unique_ptr_ApiTestFuzzer>>;

#[cfg(feature = "unittests")]
pub type vector_unique_ptr_MutexTestThread =
    __Cr_vector_a38e9<unique_ptr_MutexTestThread, allocator<unique_ptr_MutexTestThread>>;

#[cfg(feature = "benchmarks")]
pub type vector_unique_ptr_Benchmark = __Cr_vector_a38e9<unique_ptr_Benchmark, allocator<unique_ptr_Benchmark>>;

pub type vector_unique_ptr_i8_array = __Cr_vector_a38e9<unique_ptr_i8_array, allocator<unique_ptr_i8_array>>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_CustomSpaceBase =
    __Cr_vector_a38e9<unique_ptr_CustomSpaceBase, allocator<unique_ptr_CustomSpaceBase>>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_BaseSpace = __Cr_vector_a38e9<unique_ptr_BaseSpace, allocator<unique_ptr_BaseSpace>>;

#[cfg(feature = "redline")]
pub type vector_unique_ptr_Generator = __Cr_vector_a38e9<unique_ptr_Generator, allocator<unique_ptr_Generator>>;

#[cfg(feature = "redline")]
pub type vector_unique_ptr_Mutator = __Cr_vector_a38e9<unique_ptr_Mutator, allocator<unique_ptr_Mutator>>;

#[cfg(feature = "redline")]
pub type vector_unique_ptr_Reducer = __Cr_vector_a38e9<unique_ptr_Reducer, allocator<unique_ptr_Reducer>>;

#[cfg(feature = "redline")]
pub type vector_unique_ptr_Worker = __Cr_vector_a38e9<unique_ptr_Worker, allocator<unique_ptr_Worker>>;

#[cfg(feature = "v8")]
pub type vector_c341 =
    __Cr_vector_a38e9<unique_ptr_array_PersistentNode_256, allocator<unique_ptr_array_PersistentNode_256>>;

pub type vector_unique_ptr_u8_array = __Cr_vector_a38e9<unique_ptr_u8_array, allocator<unique_ptr_u8_array>>;

pub type vector_unique_ptr_u32 = __Cr_vector_a38e9<unique_ptr_u32, allocator<unique_ptr_u32>>;

#[cfg(feature = "unittests")]
pub type vector_unique_ptr_DeserializeThread =
    __Cr_vector_a38e9<unique_ptr_DeserializeThread, allocator<unique_ptr_DeserializeThread>>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_Node = __Cr_vector_a38e9<unique_ptr_Node, allocator<unique_ptr_Node>>;

#[cfg(feature = "unittests")]
pub type vector_unique_ptr_MergeThread = __Cr_vector_a38e9<unique_ptr_MergeThread, allocator<unique_ptr_MergeThread>>;

#[cfg(feature = "unittests")]
pub type vector_unique_ptr_CachedData = __Cr_vector_a38e9<unique_ptr_CachedData, allocator<unique_ptr_CachedData>>;

#[cfg(feature = "unittests")]
pub type vector_unique_ptr_ConsumeCodeCacheTask =
    __Cr_vector_a38e9<unique_ptr_ConsumeCodeCacheTask, allocator<unique_ptr_ConsumeCodeCacheTask>>;

#[cfg(feature = "shell")]
pub type vector_unique_ptr_SerializationData =
    __Cr_vector_a38e9<unique_ptr_SerializationData, allocator<unique_ptr_SerializationData>>;

pub type vector_unique_ptr_Task = __Cr_vector_a38e9<__Cr_unique_ptr_Task_abff1, allocator<__Cr_unique_ptr_Task_abff1>>;

#[cfg(feature = "unittests")]
pub type vector_e4cb =
    __Cr_vector_a38e9<unique_ptr_ConcurrentAllocationThread, allocator<unique_ptr_ConcurrentAllocationThread>>;

#[cfg(feature = "unittests")]
pub type vector_1b15 =
    __Cr_vector_a38e9<unique_ptr_IdentityMapOnClientThread, allocator<unique_ptr_IdentityMapOnClientThread>>;

#[cfg(feature = "unittests")]
pub type vector_unique_ptr_InfiniteLooperThread =
    __Cr_vector_a38e9<unique_ptr_InfiniteLooperThread, allocator<unique_ptr_InfiniteLooperThread>>;

#[cfg(feature = "unittests")]
pub type vector_0051 = __Cr_vector_a38e9<unique_ptr_9903, allocator<unique_ptr_9903>>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_ParallelItem =
    __Cr_vector_a38e9<unique_ptr_ParallelItem, allocator<unique_ptr_ParallelItem>>;

#[cfg(feature = "unittests")]
pub type vector_8754 = __Cr_vector_a38e9<
    unique_ptr_SharedFixedArrayAllocationThread,
    allocator<unique_ptr_SharedFixedArrayAllocationThread>,
>;

#[cfg(feature = "unittests")]
pub type vector_f940 = __Cr_vector_a38e9<unique_ptr_c5fa, allocator<unique_ptr_c5fa>>;

#[cfg(feature = "unittests")]
pub type vector_e6d1 =
    __Cr_vector_a38e9<unique_ptr_SharedMapSpaceAllocationThread, allocator<unique_ptr_SharedMapSpaceAllocationThread>>;

#[cfg(feature = "unittests")]
pub type vector_c4de =
    __Cr_vector_a38e9<unique_ptr_SharedOldSpaceAllocationThread, allocator<unique_ptr_SharedOldSpaceAllocationThread>>;

#[cfg(feature = "unittests")]
pub type vector_1232 = __Cr_vector_a38e9<unique_ptr_6b6d, allocator<unique_ptr_6b6d>>;

#[cfg(feature = "unittests")]
pub type vector_f8b4 = __Cr_vector_a38e9<unique_ptr_c1d7, allocator<unique_ptr_c1d7>>;

#[cfg(feature = "unittests")]
pub type vector_1f53 = __Cr_vector_a38e9<unique_ptr_b3bc, allocator<unique_ptr_b3bc>>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_TaskState = __Cr_vector_a38e9<unique_ptr_TaskState, allocator<unique_ptr_TaskState>>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_CpuProfile = __Cr_vector_a38e9<unique_ptr_CpuProfile, allocator<unique_ptr_CpuProfile>>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_Evacuator = __Cr_vector_a38e9<unique_ptr_Evacuator, allocator<unique_ptr_Evacuator>>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_HeapSnapshot =
    __Cr_vector_a38e9<unique_ptr_HeapSnapshot, allocator<unique_ptr_HeapSnapshot>>;

#[cfg(feature = "testing")]
pub type vector_unique_ptr_SetupGlobalTask =
    __Cr_vector_a38e9<unique_ptr_SetupGlobalTask, allocator<unique_ptr_SetupGlobalTask>>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_Scavenger = __Cr_vector_a38e9<unique_ptr_Scavenger, allocator<unique_ptr_Scavenger>>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_BlockVector = __Cr_vector_a38e9<unique_ptr_BlockVector, allocator<unique_ptr_BlockVector>>;

#[cfg(feature = "unittests")]
pub type vector_8ec1 =
    __Cr_vector_a38e9<unique_ptr_TestingAssemblerBuffer, allocator<unique_ptr_TestingAssemblerBuffer>>;

#[cfg(feature = "v8")]
pub type vector_d191 =
    __Cr_vector_a38e9<unique_ptr_TurbofanCompilationJob, allocator<unique_ptr_TurbofanCompilationJob>>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_UpdatingItem =
    __Cr_vector_a38e9<unique_ptr_UpdatingItem, allocator<unique_ptr_UpdatingItem>>;

#[cfg(feature = "builtins")]
pub type vector_unique_ptr_CodeAssemblerLabel =
    __Cr_vector_a38e9<unique_ptr_CodeAssemblerLabel, allocator<unique_ptr_CodeAssemblerLabel>>;

#[cfg(feature = "debug_helper")]
pub type vector_unique_ptr_ObjectProperty =
    __Cr_vector_a38e9<unique_ptr_ObjectProperty, allocator<unique_ptr_ObjectProperty>>;

#[cfg(feature = "debug_helper")]
pub type vector_unique_ptr_StructProperty =
    __Cr_vector_a38e9<unique_ptr_StructProperty, allocator<unique_ptr_StructProperty>>;

#[cfg(feature = "unittests")]
pub type vector_2a20 =
    __Cr_vector_a38e9<unique_ptr_IsolateAllocatingThread, allocator<unique_ptr_IsolateAllocatingThread>>;

#[cfg(feature = "torque_base")]
pub type vector_unique_ptr_InstanceTypeTree =
    __Cr_vector_a38e9<unique_ptr_InstanceTypeTree, allocator<unique_ptr_InstanceTypeTree>>;

#[cfg(feature = "torque_base")]
pub type vector_unique_ptr_AggregateType =
    __Cr_vector_a38e9<unique_ptr_AggregateType, allocator<unique_ptr_AggregateType>>;

#[cfg(feature = "torque_base")]
pub type vector_unique_ptr_AstNode = __Cr_vector_a38e9<unique_ptr_AstNode, allocator<unique_ptr_AstNode>>;

#[cfg(feature = "torque_base")]
pub type vector_unique_ptr_Binding_LocalLabel =
    __Cr_vector_a38e9<unique_ptr_Binding_LocalLabel, allocator<unique_ptr_Binding_LocalLabel>>;

#[cfg(feature = "torque_base")]
pub type vector_unique_ptr_Binding_LocalValue =
    __Cr_vector_a38e9<unique_ptr_Binding_LocalValue, allocator<unique_ptr_Binding_LocalValue>>;

#[cfg(feature = "torque_base")]
pub type vector_unique_ptr_BitFieldStructType =
    __Cr_vector_a38e9<unique_ptr_BitFieldStructType, allocator<unique_ptr_BitFieldStructType>>;

#[cfg(feature = "torque_base")]
pub type vector_unique_ptr_Declarable = __Cr_vector_a38e9<unique_ptr_Declarable, allocator<unique_ptr_Declarable>>;

#[cfg(feature = "torque_base")]
pub type vector_unique_ptr_Namespace = __Cr_vector_a38e9<unique_ptr_Namespace, allocator<unique_ptr_Namespace>>;

#[cfg(feature = "torque_base")]
pub type vector_unique_ptr_Rule = __Cr_vector_a38e9<unique_ptr_Rule, allocator<unique_ptr_Rule>>;

#[cfg(feature = "torque_base")]
pub type vector_unique_ptr_Symbol = __Cr_vector_a38e9<unique_ptr_Symbol, allocator<unique_ptr_Symbol>>;

#[cfg(feature = "torque_base")]
pub type vector_unique_ptr_Type = __Cr_vector_a38e9<unique_ptr_Type, allocator<unique_ptr_Type>>;

#[cfg(feature = "builtins")]
pub type vector_unique_ptr_Block =
    __Cr_vector_a38e9<__Cr_unique_ptr_Block_484a5, allocator<__Cr_unique_ptr_Block_484a5>>;

#[cfg(feature = "builtins")]
pub type vector_unique_ptr_Handler = __Cr_vector_a38e9<unique_ptr_Handler, allocator<unique_ptr_Handler>>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_QueueImpl = __Cr_vector_a38e9<unique_ptr_QueueImpl, allocator<unique_ptr_QueueImpl>>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_AsyncCompileJob =
    __Cr_vector_a38e9<unique_ptr_AsyncCompileJob, allocator<unique_ptr_AsyncCompileJob>>;

#[cfg(feature = "v8")]
pub type vector_f59a =
    __Cr_vector_a38e9<unique_ptr_CompilationEventCallback, allocator<unique_ptr_CompilationEventCallback>>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_StackMemory = __Cr_vector_a38e9<unique_ptr_StackMemory, allocator<unique_ptr_StackMemory>>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_WasmCode = __Cr_vector_a38e9<unique_ptr_WasmCode, allocator<unique_ptr_WasmCode>>;

#[cfg(feature = "testing")]
pub type vector_unique_ptr_WasmFunctionCompiler =
    __Cr_vector_a38e9<unique_ptr_WasmFunctionCompiler, allocator<unique_ptr_WasmFunctionCompiler>>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_WorkerThread =
    __Cr_vector_a38e9<unique_ptr_WorkerThread, allocator<unique_ptr_WorkerThread>>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_TraceBufferChunk =
    __Cr_vector_a38e9<unique_ptr_TraceBufferChunk, allocator<unique_ptr_TraceBufferChunk>>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_V8DebuggerScript =
    __Cr_vector_a38e9<unique_ptr_V8DebuggerScript, allocator<unique_ptr_V8DebuggerScript>>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_Inspectable =
    __Cr_vector_a38e9<__Cr_unique_ptr_Inspectable_231ba, allocator<__Cr_unique_ptr_Inspectable_231ba>>;

#[cfg(feature = "v8")]
pub type __Cr_vector_unique_ptr_SearchMatch_93a89 =
    __Cr_vector_a38e9<__Cr_unique_ptr_SearchMatch_25ae3, allocator<__Cr_unique_ptr_SearchMatch_25ae3>>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_BreakLocation =
    __Cr_vector_a38e9<unique_ptr_BreakLocation, allocator<unique_ptr_BreakLocation>>;

#[cfg(feature = "v8")]
pub type __Cr_vector_unique_ptr_CallFrame_38dbf =
    __Cr_vector_a38e9<__Cr_unique_ptr_CallFrame_bd9ae, allocator<__Cr_unique_ptr_CallFrame_bd9ae>>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_DebugSymbols =
    __Cr_vector_a38e9<unique_ptr_DebugSymbols, allocator<unique_ptr_DebugSymbols>>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_Location = __Cr_vector_a38e9<unique_ptr_Location, allocator<unique_ptr_Location>>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_LocationRange =
    __Cr_vector_a38e9<unique_ptr_LocationRange, allocator<unique_ptr_LocationRange>>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_ResolvedBreakpoint =
    __Cr_vector_a38e9<unique_ptr_ResolvedBreakpoint, allocator<unique_ptr_ResolvedBreakpoint>>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_Scope = __Cr_vector_a38e9<unique_ptr_Scope, allocator<unique_ptr_Scope>>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_ScriptPosition =
    __Cr_vector_a38e9<unique_ptr_ScriptPosition, allocator<unique_ptr_ScriptPosition>>;

#[cfg(feature = "v8")]
pub type __Cr_vector_unique_ptr_SearchMatch_c7530 =
    __Cr_vector_a38e9<__Cr_unique_ptr_SearchMatch_f5056, allocator<__Cr_unique_ptr_SearchMatch_f5056>>;

#[cfg(feature = "v8")]
pub type vector_3a74 =
    __Cr_vector_a38e9<unique_ptr_CollectGarbageCallback, allocator<unique_ptr_CollectGarbageCallback>>;

#[cfg(feature = "v8")]
pub type vector_002f =
    __Cr_vector_a38e9<unique_ptr_SamplingHeapProfileNode, allocator<unique_ptr_SamplingHeapProfileNode>>;

#[cfg(feature = "v8")]
pub type vector_c41a =
    __Cr_vector_a38e9<unique_ptr_SamplingHeapProfileSample, allocator<unique_ptr_SamplingHeapProfileSample>>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_CoverageRange =
    __Cr_vector_a38e9<unique_ptr_CoverageRange, allocator<unique_ptr_CoverageRange>>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_FunctionCoverage =
    __Cr_vector_a38e9<unique_ptr_FunctionCoverage, allocator<unique_ptr_FunctionCoverage>>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_PositionTickInfo =
    __Cr_vector_a38e9<unique_ptr_PositionTickInfo, allocator<unique_ptr_PositionTickInfo>>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_ProfileNode = __Cr_vector_a38e9<unique_ptr_ProfileNode, allocator<unique_ptr_ProfileNode>>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_ScriptCoverage =
    __Cr_vector_a38e9<unique_ptr_ScriptCoverage, allocator<unique_ptr_ScriptCoverage>>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_CallArgument =
    __Cr_vector_a38e9<unique_ptr_CallArgument, allocator<unique_ptr_CallArgument>>;

#[cfg(feature = "v8")]
pub type __Cr_vector_unique_ptr_CallFrame_bff3d =
    __Cr_vector_a38e9<__Cr_unique_ptr_CallFrame_2b440, allocator<__Cr_unique_ptr_CallFrame_2b440>>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_EntryPreview =
    __Cr_vector_a38e9<unique_ptr_EntryPreview, allocator<unique_ptr_EntryPreview>>;

#[cfg(feature = "v8")]
pub type vector_db6f =
    __Cr_vector_a38e9<unique_ptr_InternalPropertyDescriptor, allocator<unique_ptr_InternalPropertyDescriptor>>;

#[cfg(feature = "v8")]
pub type vector_0004 =
    __Cr_vector_a38e9<unique_ptr_PrivatePropertyDescriptor, allocator<unique_ptr_PrivatePropertyDescriptor>>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_PropertyDescriptor =
    __Cr_vector_a38e9<__Cr_unique_ptr_PropertyDescriptor_dfb65, allocator<__Cr_unique_ptr_PropertyDescriptor_dfb65>>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_PropertyPreview =
    __Cr_vector_a38e9<unique_ptr_PropertyPreview, allocator<unique_ptr_PropertyPreview>>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_RemoteObject =
    __Cr_vector_a38e9<__Cr_unique_ptr_RemoteObject_46b3c, allocator<__Cr_unique_ptr_RemoteObject_46b3c>>;

#[cfg(feature = "v8")]
pub type __Cr_vector_unique_ptr_Domain_6497c =
    __Cr_vector_a38e9<__Cr_unique_ptr_Domain_c2cac, allocator<__Cr_unique_ptr_Domain_c2cac>>;

#[cfg(feature = "v8")]
pub type __Cr_vector_unique_ptr_Domain_d7375 =
    __Cr_vector_a38e9<__Cr_unique_ptr_Domain_886c1, allocator<__Cr_unique_ptr_Domain_886c1>>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_Value = __Cr_vector_a38e9<unique_ptr_Value, allocator<unique_ptr_Value>>;

#[cfg(feature = "v8")]
pub type vector_6a07 = __Cr_vector_a38e9<unordered_map_9342, allocator<unordered_map_9342>>;

#[cfg(feature = "unittests")]
pub type vector_8556 =
    __Cr_vector_a38e9<variant_i8_ElementOfImplCorpusType, allocator<variant_i8_ElementOfImplCorpusType>>;

#[cfg(feature = "unittests")]
pub type vector_a57f = __Cr_vector_a38e9<variant_CopyableAny_dc04, allocator<variant_CopyableAny_dc04>>;

#[cfg(feature = "unittests")]
pub type vector_27c8 = __Cr_vector_a38e9<variant_CopyableAny_f486, allocator<variant_CopyableAny_f486>>;

#[cfg(feature = "unittests")]
pub type vector_536b = __Cr_vector_a38e9<variant_ede0, allocator<variant_ede0>>;

#[cfg(feature = "unittests")]
pub type vector_7d2a =
    __Cr_vector_a38e9<variant_ElementOfImplCorpusType_i32, allocator<variant_ElementOfImplCorpusType_i32>>;

#[cfg(feature = "unittests")]
pub type vector_0d6f = __Cr_vector_a38e9<variant_d3fa, allocator<variant_d3fa>>;

#[cfg(feature = "unittests")]
pub type vector_1f82 = __Cr_vector_a38e9<variant_e1d0, allocator<variant_e1d0>>;

#[cfg(feature = "unittests")]
pub type vector_165a =
    __Cr_vector_a38e9<variant_ElementOfImplCorpusType_u32, allocator<variant_ElementOfImplCorpusType_u32>>;

#[cfg(feature = "fuzzers")]
pub type vector_variant_i32_string = __Cr_vector_a38e9<variant_i32_string, allocator<variant_i32_string>>;

#[cfg(feature = "unittests")]
pub type vector_a654 = __Cr_vector_a38e9<variant_09ab, allocator<variant_09ab>>;

#[cfg(feature = "unittests")]
pub type vector_743c = __Cr_vector_a38e9<variant_00fe, allocator<variant_00fe>>;

#[cfg(feature = "unittests")]
pub type vector_e284 = __Cr_vector_a38e9<variant_1f78, allocator<variant_1f78>>;

#[cfg(feature = "v8")]
pub type vector_aa30 = __Cr_vector_a38e9<variant_HistogramUpdate_4b84, allocator<variant_HistogramUpdate_4b84>>;

#[cfg(feature = "unittests")]
pub type vector_variant_Flag_Flag = __Cr_vector_a38e9<variant_ExitCodeT_SignalT, allocator<variant_ExitCodeT_SignalT>>;

#[cfg(feature = "unittests")]
pub type vector_variant_GenericKind_u32 =
    __Cr_vector_a38e9<variant_GenericKind_u32, allocator<variant_GenericKind_u32>>;

#[cfg(feature = "testing")]
pub type vector_variant_WasmValue_PrintSymbol =
    __Cr_vector_a38e9<variant_WasmValue_PrintSymbol, allocator<variant_WasmValue_PrintSymbol>>;

#[cfg(feature = "unittests")]
pub type vector_6557 = __Cr_vector_a38e9<variant_FunctionType_a37b, allocator<variant_FunctionType_a37b>>;

#[cfg(feature = "unittests")]
pub type vector_variant_NumType_RefType =
    __Cr_vector_a38e9<variant_NumType_RefType, allocator<variant_NumType_RefType>>;

#[cfg(feature = "unittests")]
pub type vector_vector_Value = __Cr_vector_a38e9<__Cr_vector_Value_e452e, allocator<__Cr_vector_Value_e452e>>;

#[cfg(feature = "unittests")]
pub type vector_vector_LastEdgeAndCounter =
    __Cr_vector_a38e9<vector_LastEdgeAndCounter, allocator<vector_LastEdgeAndCounter>>;

#[cfg(feature = "unittests")]
pub type vector_vector_bool = __Cr_vector_a38e9<vector_bool, allocator<vector_bool>>;

pub type vector_vector_f64 = __Cr_vector_a38e9<vector_f64, allocator<vector_f64>>;

#[cfg(feature = "unittests")]
pub type vector_vector_Edge = __Cr_vector_a38e9<__Cr_vector_Edge_d92ad, allocator<__Cr_vector_Edge_d92ad>>;

pub type vector_vector_i32 = __Cr_vector_a38e9<vector_i32, allocator<vector_i32>>;

pub type vector_vector_isize = __Cr_vector_a38e9<vector_isize, allocator<vector_isize>>;

#[cfg(feature = "redline")]
pub type vector_vector_Expression_ptr =
    __Cr_vector_a38e9<__Cr_vector_Expression_ptr_1a37f, allocator<__Cr_vector_Expression_ptr_1a37f>>;

#[cfg(feature = "redline")]
pub type vector_vector_Statement_ptr_ptr =
    __Cr_vector_a38e9<*mut __Cr_vector_Statement_ptr_35b77, allocator<*mut __Cr_vector_Statement_ptr_35b77>>;

#[cfg(feature = "redline")]
pub type vector_vector_Statement_ptr =
    __Cr_vector_a38e9<__Cr_vector_Statement_ptr_35b77, allocator<__Cr_vector_Statement_ptr_35b77>>;

pub type vector_vector_string = __Cr_vector_a38e9<vector_string, allocator<vector_string>>;

pub type vector_vector_EditType = __Cr_vector_a38e9<vector_BigO, allocator<vector_BigO>>;

pub type vector_vector_u8 = __Cr_vector_a38e9<vector_JsType, allocator<vector_JsType>>;

pub type vector_vector_usize =
    __Cr_vector_a38e9<vector_ElementOfImplCorpusType, allocator<vector_ElementOfImplCorpusType>>;

pub type vector_vector_u16 = __Cr_vector_a38e9<vector_u16, allocator<vector_u16>>;

#[cfg(feature = "unittests")]
pub type vector_vector_DriverActionSpec =
    __Cr_vector_a38e9<vector_DriverActionSpec, allocator<vector_DriverActionSpec>>;

#[cfg(feature = "unittests")]
pub type vector_vector_EdgeSpec = __Cr_vector_a38e9<vector_EdgeSpec, allocator<vector_EdgeSpec>>;

#[cfg(feature = "unittests")]
pub type vector_vector_SourceModuleSpec =
    __Cr_vector_a38e9<vector_SourceModuleSpec, allocator<vector_SourceModuleSpec>>;

#[cfg(feature = "unittests")]
pub type vector_vector_StmtSpec = __Cr_vector_a38e9<vector_StmtSpec, allocator<vector_StmtSpec>>;

#[cfg(feature = "v8")]
pub type vector_vector_Part = __Cr_vector_a38e9<vector_Part, allocator<vector_Part>>;

#[cfg(feature = "v8")]
pub type vector_vector_Node_ptr = __Cr_vector_a38e9<__Cr_vector_Node_ptr_6063a, allocator<__Cr_vector_Node_ptr_6063a>>;

#[cfg(feature = "torque_base")]
pub type vector_vector_Declaration_ptr = __Cr_vector_a38e9<vector_Declaration_ptr, allocator<vector_Declaration_ptr>>;

#[cfg(feature = "unittests")]
pub type vector_vector_FuzzBinopOp = __Cr_vector_a38e9<vector_FuzzBinopOp, allocator<vector_FuzzBinopOp>>;

#[cfg(feature = "v8")]
pub type vector_vector_ValueType = __Cr_vector_a38e9<vector_ValueType, allocator<vector_ValueType>>;

#[cfg(feature = "unittests")]
pub type vector_vector_FieldType = __Cr_vector_a38e9<vector_FieldType, allocator<vector_FieldType>>;

#[cfg(feature = "unittests")]
pub type vector_vector_Module = __Cr_vector_a38e9<vector_Module, allocator<vector_Module>>;

#[cfg(feature = "unittests")]
pub type vector_vector_RecursionGroup = __Cr_vector_a38e9<vector_RecursionGroup, allocator<vector_RecursionGroup>>;

#[cfg(feature = "unittests")]
pub type vector_vector_SubType = __Cr_vector_a38e9<vector_SubType, allocator<vector_SubType>>;

#[cfg(feature = "unittests")]
pub type vector_vector_ValType = __Cr_vector_a38e9<vector_ValType, allocator<vector_ValType>>;

#[cfg(feature = "v8")]
pub type vector_weak_ptr_NativeModule = __Cr_vector_a38e9<weak_ptr<NativeModule>, allocator<weak_ptr<NativeModule>>>;

#[cfg(feature = "testing")]
pub type vector_Environment_ptr = __Cr_vector_a38e9<*mut Environment, allocator<*mut Environment>>;

#[cfg(feature = "unittests")]
pub type vector_Matcher_i32_ref = __Cr_vector_a38e9<Matcher_i32_ref, allocator<Matcher_i32_ref>>;

#[cfg(feature = "unittests")]
pub type vector_b75c = __Cr_vector_a38e9<Matcher_f37d, allocator<Matcher_f37d>>;

#[cfg(feature = "unittests")]
pub type vector_Matcher_string_ref = __Cr_vector_a38e9<Matcher_string_ref, allocator<Matcher_string_ref>>;

#[cfg(feature = "unittests")]
pub type vector_Matcher_u8_ref = __Cr_vector_a38e9<Matcher<*const u8, u8>, allocator_Matcher_u8_ref>;

#[cfg(feature = "unittests")]
pub type vector_Matcher_u32_ref = __Cr_vector_a38e9<Matcher<*const u32, u32>, allocator_Matcher_u32_ref>;

#[cfg(feature = "unittests")]
pub type vector_Matcher_u16_ref = __Cr_vector_a38e9<Matcher<*const u16, u16>, allocator_Matcher_u16_ref>;

#[cfg(feature = "unittests")]
pub type vector_Matcher_TryAbortResult_ref =
    __Cr_vector_a38e9<Matcher_TryAbortResult_ref, allocator<Matcher_TryAbortResult_ref>>;

#[cfg(feature = "unittests")]
pub type vector_Matcher_BasicBlock_ptr_ref =
    __Cr_vector_a38e9<Matcher<*const *mut BasicBlock, *mut BasicBlock>, allocator_Matcher_BasicBlock_ptr_ref>;

#[cfg(feature = "unittests")]
pub type vector_Matcher_Node_ptr = __Cr_vector_a38e9<
    Matcher<*mut crate::src::compiler::node::Node>,
    allocator<Matcher<*mut crate::src::compiler::node::Node>>,
>;

#[cfg(feature = "unittests")]
pub type vector_Matcher_Node_ptr_ref = __Cr_vector_a38e9<
    Matcher<*const *mut crate::src::compiler::node::Node, *mut crate::src::compiler::node::Node>,
    allocator_Matcher_Node_ptr_ref,
>;

#[cfg(feature = "testing")]
pub type vector_TestEventListener_ptr = __Cr_vector_a38e9<*mut TestEventListener, allocator<*mut TestEventListener>>;

#[cfg(feature = "testing")]
pub type vector_TestInfo_ptr = __Cr_vector_a38e9<*mut TestInfo, allocator<*mut TestInfo>>;

#[cfg(feature = "testing")]
pub type vector_TestPartResult = __Cr_vector_a38e9<TestPartResult, allocator<TestPartResult>>;

#[cfg(feature = "testing")]
pub type vector_TestProperty = __Cr_vector_a38e9<TestProperty, allocator<TestProperty>>;

#[cfg(feature = "testing")]
pub type vector_TestSuite_ptr = __Cr_vector_a38e9<*mut TestSuite, allocator<*mut TestSuite>>;

#[cfg(feature = "testing")]
pub type vector_ExpectationBase_ptr = __Cr_vector_a38e9<*mut ExpectationBase, allocator<*mut ExpectationBase>>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo_06767 = __Cr_vector_a38e9<
    ParameterizedTestSuiteInfo_InstantiationInfo<RandomNumberGeneratorTest, i32>,
    __Cr_allocator_InstantiationInfo_1058b,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo_2b4a6 = __Cr_vector_a38e9<
    ParameterizedTestSuiteInfo_InstantiationInfo<BytecodeVerifierForbiddenRuntimeFunctionTest, Runtime_FunctionId>,
    __Cr_allocator_InstantiationInfo_f7089,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo_a41f9 = __Cr_vector_a38e9<
    ParameterizedTestSuiteInfo_InstantiationInfo<ExperimentalFlagImplicationTest, FlagAndName>,
    __Cr_allocator_InstantiationInfo_c6a93,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo_d67e4 = __Cr_vector_a38e9<
    ParameterizedTestSuiteInfo_InstantiationInfo<MicrotaskQueueTest, MicrotaskQueueTestConfig>,
    __Cr_allocator_InstantiationInfo_4c001,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo_b67d2 = __Cr_vector_a38e9<
    ParameterizedTestSuiteInfo_InstantiationInfo<SlotConstraintTest, tuple_ParameterType_i32>,
    __Cr_allocator_InstantiationInfo_d342d,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo_4b573 = __Cr_vector_a38e9<
    ParameterizedTestSuiteInfo_InstantiationInfo<CommonSharedOperatorTest, SharedOperator>,
    __Cr_allocator_InstantiationInfo_a0773,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo_1af52 = __Cr_vector_a38e9<
    ParameterizedTestSuiteInfo_InstantiationInfo<
        JSSharedOperatorTest,
        crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    >,
    __Cr_allocator_InstantiationInfo_4d724,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo_e5cb6 = __Cr_vector_a38e9<
    ParameterizedTestSuiteInfo_InstantiationInfo<MachineLoadOperatorTest, tuple_ce01>,
    __Cr_allocator_InstantiationInfo_77d43,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo_2b0ea = __Cr_vector_a38e9<
    ParameterizedTestSuiteInfo_InstantiationInfo<MachineStoreOperatorTest, tuple_d5eb>,
    __Cr_allocator_InstantiationInfo_4a470,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo_acc69 = __Cr_vector_a38e9<
    ParameterizedTestSuiteInfo_InstantiationInfo<SimplifiedElementAccessOperatorTest, ElementAccess>,
    __Cr_allocator_InstantiationInfo_d04da,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo_5f785 = __Cr_vector_a38e9<
    ParameterizedTestSuiteInfo_InstantiationInfo<SimplifiedPureOperatorTest, PureOperator>,
    __Cr_allocator_InstantiationInfo_4c1fc,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo_33fba = __Cr_vector_a38e9<
    ParameterizedTestSuiteInfo_InstantiationInfo<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>,
    __Cr_allocator_InstantiationInfo_c19dc,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo_3eaa0 = __Cr_vector_a38e9<
    ParameterizedTestSuiteInfo_InstantiationInfo<LoopUnrollingAnalyzerPartialUnrollTest, BoundedPartialLoop>,
    __Cr_allocator_InstantiationInfo_c462e,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo_d3dec = __Cr_vector_a38e9<
    ParameterizedTestSuiteInfo_InstantiationInfo<TurboshaftInstructionSelectorTestWithParam_MachineType, MachineType>,
    __Cr_allocator_InstantiationInfo_c37ff,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo_e5cd0 = __Cr_vector_a38e9<
    ParameterizedTestSuiteInfo_InstantiationInfo<
        TurboshaftInstructionSelectorChangeUint32ToUint64Test,
        BinaryOperation,
    >,
    __Cr_allocator_InstantiationInfo_b4e96,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo_ef03f = __Cr_vector_a38e9<
    ParameterizedTestSuiteInfo_InstantiationInfo<
        TurboshaftInstructionSelectorChangeInt32ToInt64Test,
        LoadWithToInt64Extension,
    >,
    __Cr_allocator_InstantiationInfo_1c79e,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo_b108a = __Cr_vector_a38e9<
    ParameterizedTestSuiteInfo_InstantiationInfo<
        TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test,
        MachInst2,
    >,
    __Cr_allocator_InstantiationInfo_57bc6,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo_ebbf8 = __Cr_vector_a38e9<
    ParameterizedTestSuiteInfo_InstantiationInfo<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess>,
    __Cr_allocator_InstantiationInfo_6feea,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo_2cd90 = __Cr_vector_a38e9<
    ParameterizedTestSuiteInfo_InstantiationInfo<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128>,
    __Cr_allocator_InstantiationInfo_8782a,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo_de23d = __Cr_vector_a38e9<
    ParameterizedTestSuiteInfo_InstantiationInfo<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle>,
    __Cr_allocator_InstantiationInfo_e7b66,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo_e0883 = __Cr_vector_a38e9<
    ParameterizedTestSuiteInfo_InstantiationInfo<TurboshaftInstructionSelectorBranchIfOverflowTest, OverflowBinopOp>,
    __Cr_allocator_InstantiationInfo_272bc,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo_7b186 = __Cr_vector_a38e9<
    ParameterizedTestSuiteInfo_InstantiationInfo<
        TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
        ShuffleWithZeroInput,
    >,
    __Cr_allocator_InstantiationInfo_c0681,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo_21249 = __Cr_vector_a38e9<
    ParameterizedTestSuiteInfo_InstantiationInfo<
        TurboshaftInstructionSelectorSIMDSwizzleConstantTest,
        SwizzleConstants,
    >,
    __Cr_allocator_InstantiationInfo_2ca35,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo_c3a47 = __Cr_vector_a38e9<
    ParameterizedTestSuiteInfo_InstantiationInfo<BytecodeGeneratorTest, path>,
    __Cr_allocator_InstantiationInfo_b09ba,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo_203c9 = __Cr_vector_a38e9<
    ParameterizedTestSuiteInfo_InstantiationInfo<SourcePositionTest, tuple_i32_TestCaseData>,
    __Cr_allocator_InstantiationInfo_2600a,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo_c1ac5 = __Cr_vector_a38e9<
    ParameterizedTestSuiteInfo_InstantiationInfo<FunctionBodyDecoderTestAtomicInvalid, tuple_ValueType_bool_SharedFlag>,
    __Cr_allocator_InstantiationInfo_ccda7,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo_37b30 = __Cr_vector_a38e9<
    ParameterizedTestSuiteInfo_InstantiationInfo<
        FunctionBodyDecoderTestAtomicInvalidPacked,
        tuple_ValueType_SharedFlag,
    >,
    __Cr_allocator_InstantiationInfo_9bea0,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo_b30df = __Cr_vector_a38e9<
    ParameterizedTestSuiteInfo_InstantiationInfo<
        FunctionBodyDecoderTestAtomicRMWInvalid,
        tuple_ValueType_bool_SharedFlag,
    >,
    __Cr_allocator_InstantiationInfo_4cebd,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo_a039b = __Cr_vector_a38e9<
    ParameterizedTestSuiteInfo_InstantiationInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>,
    __Cr_allocator_InstantiationInfo_6e622,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo_4b6df = __Cr_vector_a38e9<
    ParameterizedTestSuiteInfo_InstantiationInfo<FunctionBodyDecoderTestTable64, AddressType>,
    __Cr_allocator_InstantiationInfo_60d85,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo_ea705 = __Cr_vector_a38e9<
    ParameterizedTestSuiteInfo_InstantiationInfo<ParameterizedMemoryProtectionTestWithSignalHandling, tuple_bool_bool>,
    __Cr_allocator_InstantiationInfo_e6f6c,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo_c3b28 = __Cr_vector_a38e9<
    ParameterizedTestSuiteInfo_InstantiationInfo<TrapHandlerTest, TrapHandlerStyle>,
    __Cr_allocator_InstantiationInfo_4e9d8,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo_8e5fa = __Cr_vector_a38e9<
    ParameterizedTestSuiteInfo_InstantiationInfo<WasmUseCounterTest, CompileType>,
    __Cr_allocator_InstantiationInfo_43040,
>;

#[cfg(feature = "testing")]
pub type vector_4200 =
    __Cr_vector_a38e9<*mut ParameterizedTestSuiteInfoBase, allocator<*mut ParameterizedTestSuiteInfoBase>>;

#[cfg(feature = "testing")]
pub type vector_TraceInfo = __Cr_vector_a38e9<TraceInfo, allocator<TraceInfo>>;

pub type vector_usize_ptr = __Cr_vector_a38e9<*mut usize, allocator<*mut usize>>;

impl rt::Destroy for vector_ElementOfImplCorpusType {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ElementOfImplCorpusType) {
        vector_ElementOfImplCorpusType::__Cr_dtor_29b11(this)
    }
}

#[cfg(feature = "unittests")]
pub type vector_DriverActionSpec = __Cr_vector_a38e9<DriverActionSpec, allocator<DriverActionSpec>>;

#[cfg(feature = "unittests")]
pub type vector_EdgeSpec = __Cr_vector_a38e9<EdgeSpec, allocator<EdgeSpec>>;

#[cfg(feature = "unittests")]
pub type vector_ModuleGraphSpec = __Cr_vector_a38e9<ModuleGraphSpec, allocator<ModuleGraphSpec>>;

#[cfg(feature = "unittests")]
pub type vector_SourceModuleSpec = __Cr_vector_a38e9<SourceModuleSpec, allocator<SourceModuleSpec>>;

#[cfg(feature = "unittests")]
pub type vector_StmtSpec = __Cr_vector_a38e9<StmtSpec, allocator<StmtSpec>>;

#[cfg(feature = "unittests")]
pub type vector_ThenExportSpec = __Cr_vector_a38e9<ThenExportSpec, allocator<ThenExportSpec>>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Allocation_53012 =
    __Cr_vector_a38e9<AllocationProfile_Allocation, allocator<AllocationProfile_Allocation>>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Node_ptr_71f02 =
    __Cr_vector_a38e9<*mut AllocationProfile_Node, allocator<*mut AllocationProfile_Node>>;

#[cfg(feature = "v8")]
pub type vector_Sample = __Cr_vector_a38e9<AllocationProfile_Sample, allocator<AllocationProfile_Sample>>;

#[cfg(feature = "shell")]
pub type vector_BundlePart = __Cr_vector_a38e9<BundlePart, allocator<BundlePart>>;

#[cfg(feature = "v8")]
pub type vector_CompiledWasmModule = __Cr_vector_a38e9<CompiledWasmModule, allocator<CompiledWasmModule>>;

#[cfg(feature = "v8")]
pub type vector_CpuProfileDeoptFrame = __Cr_vector_a38e9<CpuProfileDeoptFrame, allocator<CpuProfileDeoptFrame>>;

#[cfg(feature = "v8")]
pub type vector_CpuProfileDeoptInfo = __Cr_vector_a38e9<CpuProfileDeoptInfo, allocator<CpuProfileDeoptInfo>>;

#[cfg(feature = "v8")]
pub type vector_LineTick = __Cr_vector_a38e9<CpuProfileNode_LineTick, allocator<CpuProfileNode_LineTick>>;

#[cfg(feature = "v8")]
pub type vector_Global_ArrayBuffer = __Cr_vector_a38e9<Global<ArrayBuffer>, allocator<Global<ArrayBuffer>>>;

#[cfg(feature = "testing")]
pub type vector_Global_Context = __Cr_vector_a38e9<Global<Context>, allocator<Global<Context>>>;

#[cfg(feature = "unittests")]
pub type vector_Global_Function = __Cr_vector_a38e9<Global<Function>, allocator<Global<Function>>>;

#[cfg(feature = "unittests")]
pub type vector_Global_Module = __Cr_vector_a38e9<Global<Module>, allocator<Global<Module>>>;

#[cfg(feature = "v8")]
pub type vector_Global_Object = __Cr_vector_a38e9<Global<Object>, allocator<Global<Object>>>;

#[cfg(feature = "shell")]
pub type vector_Global_SharedArrayBuffer =
    __Cr_vector_a38e9<Global<SharedArrayBuffer>, allocator<Global<SharedArrayBuffer>>>;

#[cfg(feature = "v8")]
pub type vector_Global_String_ = __Cr_vector_a38e9<Global<String_>, allocator<Global<String_>>>;

#[cfg(feature = "shell")]
pub type vector_Global_WasmModuleObject =
    __Cr_vector_a38e9<Global<WasmModuleObject>, allocator<Global<WasmModuleObject>>>;

#[cfg(feature = "v8")]
pub type vector_Global_Script = __Cr_vector_a38e9<Global<Script>, allocator<Global<Script>>>;

#[cfg(feature = "v8")]
pub type vector_HeapStatsUpdate = __Cr_vector_a38e9<HeapStatsUpdate, allocator<HeapStatsUpdate>>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_Isolate_ptr_94e11 =
    __Cr_vector_a38e9<*mut crate::include::v8_isolate::Isolate, allocator<*mut crate::include::v8_isolate::Isolate>>;

#[cfg(feature = "v8")]
pub type vector_line_info_t = __Cr_vector_a38e9<JitCodeEvent_line_info_t, allocator<JitCodeEvent_line_info_t>>;

#[cfg(feature = "unittests")]
pub type vector_Local_String_ = __Cr_vector_a38e9<Local<String_>, allocator<Local<String_>>>;

#[cfg(feature = "v8")]
pub type vector_Local_Value =
    __Cr_vector_a38e9<Local<crate::include::v8_value::Value>, allocator<Local<crate::include::v8_value::Value>>>;

#[cfg(feature = "v8")]
pub type vector_MemoryRange = __Cr_vector_a38e9<MemoryRange, allocator<MemoryRange>>;

#[cfg(feature = "shell")]
pub type vector_Realm = __Cr_vector_a38e9<Realm, allocator<Realm>>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Chunk_9d677 = __Cr_vector_a38e9<
    ScriptCompiler_FlexibleExternalSourceStream_Chunk,
    allocator<ScriptCompiler_FlexibleExternalSourceStream_Chunk>,
>;

#[cfg(feature = "cctest")]
pub type vector_ScriptData = __Cr_vector_a38e9<StackTrace_ScriptData, allocator<StackTrace_ScriptData>>;

#[cfg(feature = "cctest")]
pub type vector_ScriptIdAndContext =
    __Cr_vector_a38e9<StackTrace_ScriptIdAndContext, allocator<StackTrace_ScriptIdAndContext>>;

#[cfg(feature = "v8")]
pub type vector_StartupData = __Cr_vector_a38e9<StartupData, allocator<StartupData>>;

#[cfg(feature = "unittests")]
pub type vector_TracedReference_Object = __Cr_vector_a38e9<TracedReference<Object>, allocator<TracedReference<Object>>>;

pub type vector_AddressRegion = __Cr_vector_a38e9<AddressRegion, allocator<AddressRegion>>;

#[cfg(feature = "v8")]
pub type vector_1b58 = __Cr_vector_a38e9<DiscriminatedUnion_f0d8, allocator<DiscriminatedUnion_f0d8>>;

pub type vector_Flags = __Cr_vector_a38e9<Flags<i32>, allocator<Flags<i32>>>;

pub type vector_MemoryRegion = __Cr_vector_a38e9<MemoryRegion, allocator<MemoryRegion>>;

pub type vector_SharedLibraryAddress = __Cr_vector_a38e9<OS_SharedLibraryAddress, allocator<OS_SharedLibraryAddress>>;

impl rt::Destroy for vector_SharedLibraryAddress {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_SharedLibraryAddress) { vector_SharedLibraryAddress::__Cr_dtor_f86e7(this) }
}

#[cfg(feature = "v8")]
pub type vector_SmallVector_OpIndex_2 =
    __Cr_vector_a38e9<base_SmallVector_fb147<OpIndex, 2>, allocator_SmallVector_OpIndex_2>;

#[cfg(feature = "v8")]
pub type vector_JSDispatchHandle =
    __Cr_vector_a38e9<StrongAlias<JSDispatchHandleAliasTag, u32>, allocator_JSDispatchHandle>;

#[cfg(feature = "unittests")]
pub type vector_SharedFlag = __Cr_vector_a38e9<StrongAlias<SharedFlagTag, bool>, allocator_SharedFlag>;

pub type vector_ThreadId = __Cr_vector_a38e9<ThreadId, allocator<ThreadId>>;

#[cfg(feature = "v8")]
pub type vector_UniqueArray_i8 = __Cr_vector_a38e9<UniqueArray<i8>, allocator<UniqueArray<i8>>>;

#[cfg(feature = "v8")]
pub type vector_Vector_const_i8 = __Cr_vector_a38e9<base_Vector_d161b<i8>, allocator<base_Vector_d161b<i8>>>;

#[cfg(feature = "unittests")]
pub type vector_TestClass1 = __Cr_vector_a38e9<TestClass1, allocator<TestClass1>>;

#[cfg(feature = "v8")]
pub type __Cr_vector_BreakLocation_10815 = __Cr_vector_a38e9<BreakLocation, allocator<BreakLocation>>;

#[cfg(feature = "unittests")]
pub type vector_Location = __Cr_vector_a38e9<Location, allocator<Location>>;

#[cfg(feature = "v8")]
pub type vector_DebugSymbols = __Cr_vector_a38e9<WasmScript_DebugSymbols, allocator<WasmScript_DebugSymbols>>;

#[cfg(feature = "debug_helper")]
pub type vector_ObjectProperty_ptr = __Cr_vector_a38e9<*mut ObjectProperty, allocator<*mut ObjectProperty>>;

#[cfg(feature = "debug_helper")]
pub type vector_StructProperty_ptr = __Cr_vector_a38e9<*mut StructProperty, allocator<*mut StructProperty>>;

#[cfg(feature = "unittests")]
pub type vector_ObjectRequest =
    __Cr_vector_a38e9<InnerPointerResolutionTest_ObjectRequest, allocator<InnerPointerResolutionTest_ObjectRequest>>;

#[cfg(feature = "v8")]
pub type vector_ParallelItem_ptr = __Cr_vector_a38e9<*mut ParallelItem, allocator<*mut ParallelItem>>;

#[cfg(feature = "v8")]
pub type vector_Part = __Cr_vector_a38e9<Part, allocator<Part>>;

#[cfg(feature = "v8")]
pub type vector_PatternData = __Cr_vector_a38e9<PatternData, allocator<PatternData>>;

#[cfg(feature = "v8")]
pub type vector_PatternItem = __Cr_vector_a38e9<PatternItem, allocator<PatternItem>>;

#[cfg(feature = "v8")]
pub type vector_PatternMap = __Cr_vector_a38e9<PatternMap, allocator<PatternMap>>;

#[cfg(feature = "v8")]
pub type vector_SharedFunctionInfoAndCount =
    __Cr_vector_a38e9<SharedFunctionInfoAndCount, allocator<SharedFunctionInfoAndCount>>;

#[cfg(feature = "unittests")]
pub type vector_SnapshotScopeId = __Cr_vector_a38e9<SnapshotScopeId, allocator<SnapshotScopeId>>;

#[cfg(feature = "unittests")]
pub type vector_SnapshotSourceScopeData_ptr =
    __Cr_vector_a38e9<*mut SnapshotSourceScopeData, allocator<*mut SnapshotSourceScopeData>>;

#[cfg(feature = "unittests")]
pub type vector_SnapshotSourceScopeData =
    __Cr_vector_a38e9<SnapshotSourceScopeData, allocator<SnapshotSourceScopeData>>;

#[cfg(feature = "unittests")]
pub type vector_TracedReferenceWrapper_ptr =
    __Cr_vector_a38e9<*mut TracedReferenceWrapper, allocator<*mut TracedReferenceWrapper>>;

#[cfg(feature = "unittests")]
pub type vector_VariableDefinition = __Cr_vector_a38e9<VariableDefinition, allocator<VariableDefinition>>;

#[cfg(feature = "v8")]
pub type vector_AllocationObserverCounter = __Cr_vector_a38e9<
    AllocationCounter_AllocationObserverCounter,
    allocator<AllocationCounter_AllocationObserverCounter>,
>;

#[cfg(feature = "v8")]
pub type vector_AllocationTraceNode_ptr =
    __Cr_vector_a38e9<*mut AllocationTraceNode, allocator<*mut AllocationTraceNode>>;

#[cfg(feature = "v8")]
pub type vector_FunctionInfo_ptr =
    __Cr_vector_a38e9<*mut AllocationTracker_FunctionInfo, allocator<*mut AllocationTracker_FunctionInfo>>;

#[cfg(feature = "v8")]
pub type vector_NewCompiledDataForCachedSfi = __Cr_vector_a38e9<
    BackgroundMergeTask_NewCompiledDataForCachedSfi,
    allocator<BackgroundMergeTask_NewCompiledDataForCachedSfi>,
>;

#[cfg(feature = "v8")]
pub type __Cr_vector_BreakLocation_dc3ae =
    __Cr_vector_a38e9<crate::src::debug::debug::BreakLocation, allocator<crate::src::debug::debug::BreakLocation>>;

#[cfg(feature = "v8")]
pub type vector_BuiltinDensitySlot =
    __Cr_vector_a38e9<BuiltinsSorter_BuiltinDensitySlot, allocator<BuiltinsSorter_BuiltinDensitySlot>>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Chunk_a85c2 = __Cr_vector_a38e9<ChunkedStream_Chunk<u8>, allocator<ChunkedStream_Chunk<u8>>>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Chunk_72ce0 = __Cr_vector_a38e9<ChunkedStream_Chunk<u16>, allocator<ChunkedStream_Chunk<u16>>>;

#[cfg(feature = "v8")]
pub type vector_Cluster_ptr = __Cr_vector_a38e9<*mut Cluster, allocator<*mut Cluster>>;

#[cfg(feature = "v8")]
pub type vector_CodeCommentEntry = __Cr_vector_a38e9<CodeCommentEntry, allocator<CodeCommentEntry>>;

#[cfg(feature = "v8")]
pub type vector_CodeEntry_ptr = __Cr_vector_a38e9<*mut CodeEntry, allocator<*mut CodeEntry>>;

#[cfg(feature = "v8")]
pub type ProfileStackTrace = __Cr_vector_a38e9<CodeEntryAndPosition, allocator<CodeEntryAndPosition>>;

#[cfg(feature = "tests")]
pub type __Cr_vector_Chunk_8ef84 = __Cr_vector_a38e9<Collector_Chunk<i8>, allocator<Collector_Chunk<i8>>>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_Chunk_1a7d1 = __Cr_vector_a38e9<Collector_Chunk<i32>, allocator<Collector_Chunk<i32>>>;

#[cfg(feature = "v8")]
pub type vector_ContextWorklistPair = __Cr_vector_a38e9<ContextWorklistPair, allocator<ContextWorklistPair>>;

#[cfg(feature = "v8")]
pub type vector_CoverageBlock = __Cr_vector_a38e9<CoverageBlock, allocator<CoverageBlock>>;

#[cfg(feature = "v8")]
pub type vector_CoverageFunction = __Cr_vector_a38e9<CoverageFunction, allocator<CoverageFunction>>;

#[cfg(feature = "v8")]
pub type vector_CoverageScript = __Cr_vector_a38e9<CoverageScript, allocator<CoverageScript>>;

#[cfg(feature = "v8")]
pub type vector_ContextChainElement = __Cr_vector_a38e9<
    DebugEvaluate_ContextBuilder_ContextChainElement,
    allocator<DebugEvaluate_ContextBuilder_ContextChainElement>,
>;

#[cfg(feature = "v8")]
pub type DeferredFinalizationJobDataList =
    __Cr_vector_a38e9<DeferredFinalizationJobData, allocator<DeferredFinalizationJobData>>;

#[cfg(feature = "v8")]
pub type vector_DeoptimizationLiteral = __Cr_vector_a38e9<DeoptimizationLiteral, allocator<DeoptimizationLiteral>>;

#[cfg(feature = "v8")]
pub type vector_ValueToMaterialize =
    __Cr_vector_a38e9<Deoptimizer_ValueToMaterialize, allocator<Deoptimizer_ValueToMaterialize>>;

#[cfg(feature = "v8")]
pub type __Cr_vector_UnresolvedForwardRef_42873 = __Cr_vector_a38e9<
    Deserializer_UnresolvedForwardRef<Isolate>,
    allocator<Deserializer_UnresolvedForwardRef<Isolate>>,
>;

#[cfg(feature = "v8")]
pub type __Cr_vector_UnresolvedForwardRef_b43bc = __Cr_vector_a38e9<
    Deserializer_UnresolvedForwardRef<LocalIsolate>,
    allocator<Deserializer_UnresolvedForwardRef<LocalIsolate>>,
>;

#[cfg(feature = "v8")]
pub type vector_aad0 =
    __Cr_vector_a38e9<DirectHandleUnchecked<AccessorInfo>, allocator<DirectHandleUnchecked<AccessorInfo>>>;

#[cfg(feature = "v8")]
pub type vector_e381 =
    __Cr_vector_a38e9<DirectHandleUnchecked<AccessorPair>, allocator<DirectHandleUnchecked<AccessorPair>>>;

#[cfg(feature = "v8")]
pub type vector_DirectHandleUnchecked_BigInt =
    __Cr_vector_a38e9<DirectHandleUnchecked<BigInt>, allocator<DirectHandleUnchecked<BigInt>>>;

#[cfg(feature = "v8")]
pub type vector_9219 = __Cr_vector_a38e9<
    DirectHandleUnchecked<ExposedTrustedObject>,
    allocator<DirectHandleUnchecked<ExposedTrustedObject>>,
>;

#[cfg(feature = "v8")]
pub type vector_1635 =
    __Cr_vector_a38e9<DirectHandleUnchecked<FeedbackCell>, allocator<DirectHandleUnchecked<FeedbackCell>>>;

#[cfg(feature = "v8")]
pub type vector_f1e7 =
    __Cr_vector_a38e9<DirectHandleUnchecked<FeedbackVector>, allocator<DirectHandleUnchecked<FeedbackVector>>>;

#[cfg(feature = "cctest")]
pub type vector_DirectHandleUnchecked_FixedArray =
    __Cr_vector_a38e9<DirectHandleUnchecked<FixedArray>, allocator<DirectHandleUnchecked<FixedArray>>>;

#[cfg(feature = "v8")]
pub type vector_702f = __Cr_vector_a38e9<
    DirectHandleUnchecked<FunctionTemplateInfo>,
    allocator<DirectHandleUnchecked<FunctionTemplateInfo>>,
>;

#[cfg(feature = "unittests")]
pub type vector_DirectHandleUnchecked_HeapNumber =
    __Cr_vector_a38e9<DirectHandleUnchecked<HeapNumber>, allocator<DirectHandleUnchecked<HeapNumber>>>;

#[cfg(feature = "v8")]
pub type vector_DirectHandleUnchecked_HeapObject =
    __Cr_vector_a38e9<DirectHandleUnchecked<HeapObject>, allocator<DirectHandleUnchecked<HeapObject>>>;

#[cfg(feature = "v8")]
pub type vector_c4f8 =
    __Cr_vector_a38e9<DirectHandleUnchecked<InstructionStream>, allocator<DirectHandleUnchecked<InstructionStream>>>;

#[cfg(feature = "v8")]
pub type vector_550e =
    __Cr_vector_a38e9<DirectHandleUnchecked<InterceptorInfo>, allocator<DirectHandleUnchecked<InterceptorInfo>>>;

#[cfg(feature = "v8")]
pub type vector_6a31 =
    __Cr_vector_a38e9<DirectHandleUnchecked<InternalizedString>, allocator<DirectHandleUnchecked<InternalizedString>>>;

#[cfg(feature = "testing")]
pub type vector_DirectHandleUnchecked_JSFunction =
    __Cr_vector_a38e9<DirectHandleUnchecked<JSFunction>, allocator<DirectHandleUnchecked<JSFunction>>>;

#[cfg(feature = "v8")]
pub type vector_d3c3 =
    __Cr_vector_a38e9<DirectHandleUnchecked<JSMessageObject>, allocator<DirectHandleUnchecked<JSMessageObject>>>;

#[cfg(feature = "unittests")]
pub type vector_DirectHandleUnchecked_JSObject =
    __Cr_vector_a38e9<DirectHandleUnchecked<JSObject>, allocator<DirectHandleUnchecked<JSObject>>>;

#[cfg(feature = "v8")]
pub type vector_DirectHandleUnchecked_JSPromise =
    __Cr_vector_a38e9<DirectHandleUnchecked<JSPromise>, allocator<DirectHandleUnchecked<JSPromise>>>;

#[cfg(feature = "v8")]
pub type vector_DirectHandleUnchecked_JSReceiver =
    __Cr_vector_a38e9<DirectHandleUnchecked<JSReceiver>, allocator<DirectHandleUnchecked<JSReceiver>>>;

#[cfg(feature = "v8")]
pub type vector_DirectHandleUnchecked_Map =
    __Cr_vector_a38e9<DirectHandleUnchecked<Map>, allocator<DirectHandleUnchecked<Map>>>;

#[cfg(feature = "v8")]
pub type vector_DirectHandleUnchecked_Object = __Cr_vector_a38e9<
    DirectHandleUnchecked<crate::src::objects::objects::Object>,
    allocator<DirectHandleUnchecked<crate::src::objects::objects::Object>>,
>;

#[cfg(feature = "v8")]
pub type vector_DirectHandleUnchecked_Script = __Cr_vector_a38e9<
    DirectHandleUnchecked<crate::src::objects::script::Script>,
    allocator<DirectHandleUnchecked<crate::src::objects::script::Script>>,
>;

#[cfg(feature = "v8")]
pub type vector_bd4b =
    __Cr_vector_a38e9<DirectHandleUnchecked<SourceTextModule>, allocator<DirectHandleUnchecked<SourceTextModule>>>;

#[cfg(feature = "v8")]
pub type vector_DirectHandleUnchecked_String_ = __Cr_vector_a38e9<
    DirectHandleUnchecked<crate::src::objects::string::String_>,
    allocator<DirectHandleUnchecked<crate::src::objects::string::String_>>,
>;

#[cfg(feature = "v8")]
pub type vector_7536 = __Cr_vector_a38e9<
    DirectHandleUnchecked<crate::src::wasm::wasm_objects::WasmModuleObject>,
    allocator<DirectHandleUnchecked<crate::src::wasm::wasm_objects::WasmModuleObject>>,
>;

#[cfg(feature = "v8")]
pub type vector_0769 =
    __Cr_vector_a38e9<DirectHandleUnchecked<WasmTagObject>, allocator<DirectHandleUnchecked<WasmTagObject>>>;

#[cfg(feature = "v8")]
pub type vector_BuiltinLookupEntry =
    __Cr_vector_a38e9<EmbeddedData_BuiltinLookupEntry, allocator<EmbeddedData_BuiltinLookupEntry>>;

#[cfg(feature = "v8")]
pub type vector_LayoutDescription =
    __Cr_vector_a38e9<EmbeddedData_LayoutDescription, allocator<EmbeddedData_LayoutDescription>>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Edge_16433 = __Cr_vector_a38e9<EmbedderGraphImpl_Edge, allocator<EmbedderGraphImpl_Edge>>;

#[cfg(feature = "v8")]
pub type vector_EntrySourceLocation = __Cr_vector_a38e9<EntrySourceLocation, allocator<EntrySourceLocation>>;

#[cfg(feature = "v8")]
pub type vector_ExternalPointerSlot = __Cr_vector_a38e9<ExternalPointerSlot, allocator<ExternalPointerSlot>>;

#[cfg(feature = "unittests")]
pub type vector_FeedbackSlot = __Cr_vector_a38e9<FeedbackSlot, allocator<FeedbackSlot>>;

#[cfg(feature = "v8")]
pub type FinalizeUnoptimizedCompilationDataList =
    __Cr_vector_a38e9<FinalizeUnoptimizedCompilationData, allocator<FinalizeUnoptimizedCompilationData>>;

#[cfg(feature = "v8")]
pub type vector_Flag_ptr = __Cr_vector_a38e9<*mut Flag, allocator<*mut Flag>>;

#[cfg(feature = "v8")]
pub type vector_Flag = __Cr_vector_a38e9<Flag, allocator<Flag>>;

#[cfg(feature = "unittests")]
pub type vector_FlagAndName = __Cr_vector_a38e9<FlagAndName, allocator<FlagAndName>>;

#[cfg(feature = "unittests")]
pub type vector_Float32 = __Cr_vector_a38e9<Float32, allocator<Float32>>;

#[cfg(feature = "v8")]
pub type vector_FunctionLiteral_ptr = __Cr_vector_a38e9<*mut FunctionLiteral, allocator<*mut FunctionLiteral>>;

#[cfg(feature = "v8")]
pub type __Cr_vector_CallbackData_193c2 =
    __Cr_vector_a38e9<GCCallbacks_CallbackData, allocator<GCCallbacks_CallbackData>>;

#[cfg(feature = "v8")]
pub type __Cr_vector_CallbackData_bed9e =
    __Cr_vector_a38e9<GCCallbacksInSafepoint_CallbackData, allocator<GCCallbacksInSafepoint_CallbackData>>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Node_ptr_44cc6 = __Cr_vector_a38e9<*mut GlobalHandles_Node, allocator<*mut GlobalHandles_Node>>;

#[cfg(feature = "v8")]
pub type vector_PendingPhantomCallback =
    __Cr_vector_a38e9<GlobalHandles_PendingPhantomCallback, allocator<GlobalHandles_PendingPhantomCallback>>;

#[cfg(feature = "v8")]
pub type vector_Handle_BytecodeArray = __Cr_vector_a38e9<Handle<BytecodeArray>, allocator<Handle<BytecodeArray>>>;

#[cfg(feature = "v8")]
pub type vector_Handle_Code = __Cr_vector_a38e9<Handle<Code>, allocator<Handle<Code>>>;

#[cfg(feature = "unittests")]
pub type vector_Handle_FixedArray = __Cr_vector_a38e9<Handle<FixedArray>, allocator<Handle<FixedArray>>>;

#[cfg(feature = "unittests")]
pub type vector_Handle_HeapNumber = __Cr_vector_a38e9<Handle<HeapNumber>, allocator<Handle<HeapNumber>>>;

#[cfg(feature = "v8")]
pub type vector_Handle_HeapObject = __Cr_vector_a38e9<Handle<HeapObject>, allocator<Handle<HeapObject>>>;

#[cfg(feature = "unittests")]
pub type vector_Handle_JSArray = __Cr_vector_a38e9<Handle<JSArray>, allocator<Handle<JSArray>>>;

#[cfg(feature = "v8")]
pub type vector_Handle_JSFunction = __Cr_vector_a38e9<Handle<JSFunction>, allocator<Handle<JSFunction>>>;

#[cfg(feature = "v8")]
pub type vector_Handle_JSObject = __Cr_vector_a38e9<Handle<JSObject>, allocator<Handle<JSObject>>>;

#[cfg(feature = "v8")]
pub type vector_Handle_JSTypedArray = __Cr_vector_a38e9<Handle<JSTypedArray>, allocator<Handle<JSTypedArray>>>;

#[cfg(feature = "unittests")]
pub type vector_Handle_Map = __Cr_vector_a38e9<Handle<Map>, allocator<Handle<Map>>>;

#[cfg(feature = "tests")]
pub type vector_Handle_Name = __Cr_vector_a38e9<Handle<Name>, allocator<Handle<Name>>>;

#[cfg(feature = "v8")]
pub type vector_Handle_NativeContext = __Cr_vector_a38e9<Handle<NativeContext>, allocator<Handle<NativeContext>>>;

#[cfg(feature = "v8")]
pub type vector_Handle_Object = __Cr_vector_a38e9<
    Handle<crate::src::objects::objects::Object>,
    allocator<Handle<crate::src::objects::objects::Object>>,
>;

#[cfg(feature = "v8")]
pub type vector_Handle_PrototypeInfo = __Cr_vector_a38e9<Handle<PrototypeInfo>, allocator<Handle<PrototypeInfo>>>;

#[cfg(feature = "v8")]
pub type vector_Handle_ScopeInfo = __Cr_vector_a38e9<Handle<ScopeInfo>, allocator<Handle<ScopeInfo>>>;

#[cfg(feature = "v8")]
pub type vector_Handle_Script = __Cr_vector_a38e9<
    Handle<crate::src::objects::script::Script>,
    allocator<Handle<crate::src::objects::script::Script>>,
>;

#[cfg(feature = "v8")]
pub type vector_Handle_SharedFunctionInfo =
    __Cr_vector_a38e9<Handle<SharedFunctionInfo>, allocator<Handle<SharedFunctionInfo>>>;

#[cfg(feature = "unittests")]
pub type vector_Handle_String_ = __Cr_vector_a38e9<
    Handle<crate::src::objects::string::String_>,
    allocator<Handle<crate::src::objects::string::String_>>,
>;

#[cfg(feature = "v8")]
pub type vector_f706 = __Cr_vector_a38e9<Handle<Union_JSObject_bc8a>, allocator<Handle<Union_JSObject_bc8a>>>;

#[cfg(feature = "unittests")]
pub type vector_Handle_WasmExportedFunction =
    __Cr_vector_a38e9<Handle<WasmExportedFunction>, allocator<Handle<WasmExportedFunction>>>;

#[cfg(feature = "tests")]
pub type vector_HeapEntry_ptr = __Cr_vector_a38e9<*mut HeapEntry, allocator<*mut HeapEntry>>;

#[cfg(feature = "v8")]
pub type vector_HeapGraphEdge_ptr = __Cr_vector_a38e9<*mut HeapGraphEdge, allocator<*mut HeapGraphEdge>>;

#[cfg(feature = "v8")]
pub type vector_HeapObjectAllocationTracker_ptr =
    __Cr_vector_a38e9<*mut HeapObjectAllocationTracker, allocator<*mut HeapObjectAllocationTracker>>;

#[cfg(feature = "v8")]
pub type vector_EntryInfo = __Cr_vector_a38e9<HeapObjectsMap_EntryInfo, allocator<HeapObjectsMap_EntryInfo>>;

#[cfg(feature = "v8")]
pub type vector_TimeInterval = __Cr_vector_a38e9<HeapObjectsMap_TimeInterval, allocator<HeapObjectsMap_TimeInterval>>;

#[cfg(feature = "v8")]
pub type vector_ICInfo = __Cr_vector_a38e9<ICInfo, allocator<ICInfo>>;

#[cfg(feature = "v8")]
pub type vector_IsCompiledScope = __Cr_vector_a38e9<IsCompiledScope, allocator<IsCompiledScope>>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Isolate_ptr_e5309 = __Cr_vector_a38e9<*mut Isolate, allocator<*mut Isolate>>;

#[cfg(feature = "v8")]
pub type __Cr_vector_JsonContinuation_2b669 =
    __Cr_vector_a38e9<JsonParser_JsonContinuation<u8>, allocator<JsonParser_JsonContinuation<u8>>>;

#[cfg(feature = "v8")]
pub type __Cr_vector_JsonContinuation_f00d2 =
    __Cr_vector_a38e9<JsonParser_JsonContinuation<u16>, allocator<JsonParser_JsonContinuation<u16>>>;

#[cfg(feature = "v8")]
pub type vector_JumpInfo = __Cr_vector_a38e9<JumpOptimizationInfo_JumpInfo, allocator<JumpOptimizationInfo_JumpInfo>>;

#[cfg(feature = "v8")]
pub type vector_JumpTableInfoEntry = __Cr_vector_a38e9<JumpTableInfoEntry, allocator<JumpTableInfoEntry>>;

#[cfg(feature = "mksnapshot")]
pub type __Cr_vector_LabelInfo_a1a71 = __Cr_vector_a38e9<LabelInfo, allocator<LabelInfo>>;

#[cfg(feature = "v8")]
pub type vector_LargePage_ptr = __Cr_vector_a38e9<*mut LargePage, allocator<*mut LargePage>>;

#[cfg(feature = "v8")]
pub type vector_Job_ptr = __Cr_vector_a38e9<*mut LazyCompileDispatcher_Job, allocator<*mut LazyCompileDispatcher_Job>>;

#[cfg(feature = "v8")]
pub type vector_LocalUnchecked_Array = __Cr_vector_a38e9<LocalUnchecked<Array>, allocator<LocalUnchecked<Array>>>;

#[cfg(feature = "v8")]
pub type vector_LocalUnchecked_Context = __Cr_vector_a38e9<LocalUnchecked<Context>, allocator<LocalUnchecked<Context>>>;

#[cfg(feature = "unittests")]
pub type vector_LocalUnchecked_FixedArray = __Cr_vector_a38e9<
    LocalUnchecked<crate::include::v8_data::FixedArray>,
    allocator<LocalUnchecked<crate::include::v8_data::FixedArray>>,
>;

#[cfg(feature = "v8")]
pub type vector_LocalUnchecked_Message = __Cr_vector_a38e9<LocalUnchecked<Message>, allocator<LocalUnchecked<Message>>>;

#[cfg(feature = "v8")]
pub type vector_LocalUnchecked_Module = __Cr_vector_a38e9<LocalUnchecked<Module>, allocator<LocalUnchecked<Module>>>;

#[cfg(feature = "v8")]
pub type vector_LocalUnchecked_Name = __Cr_vector_a38e9<
    LocalUnchecked<crate::include::v8_primitive::Name>,
    allocator<LocalUnchecked<crate::include::v8_primitive::Name>>,
>;

#[cfg(feature = "v8")]
pub type vector_LocalUnchecked_Object = __Cr_vector_a38e9<LocalUnchecked<Object>, allocator<LocalUnchecked<Object>>>;

#[cfg(feature = "v8")]
pub type vector_LocalUnchecked_Value = __Cr_vector_a38e9<
    LocalUnchecked<crate::include::v8_value::Value>,
    allocator<LocalUnchecked<crate::include::v8_value::Value>>,
>;

#[cfg(feature = "v8")]
pub type vector_LogEventListener_ptr = __Cr_vector_a38e9<*mut LogEventListener, allocator<*mut LogEventListener>>;

#[cfg(feature = "v8")]
pub type vector_MachineType = __Cr_vector_a38e9<MachineType, allocator<MachineType>>;

#[cfg(feature = "v8")]
pub type vector_MaybeObjectHandle = __Cr_vector_a38e9<MaybeObjectHandle, allocator<MaybeObjectHandle>>;

#[cfg(feature = "v8")]
pub type vector_PooledVirtualMemory =
    __Cr_vector_a38e9<MemoryPool_PooledVirtualMemory, allocator<MemoryPool_PooledVirtualMemory>>;

#[cfg(feature = "unittests")]
pub type vector_MicrotaskQueueTestConfig =
    __Cr_vector_a38e9<MicrotaskQueueTestConfig, allocator<MicrotaskQueueTestConfig>>;

#[cfg(feature = "v8")]
pub type vector_MigrationObserver_ptr = __Cr_vector_a38e9<*mut MigrationObserver, allocator<*mut MigrationObserver>>;

#[cfg(feature = "v8")]
pub type vector_MutablePage_ptr = __Cr_vector_a38e9<*mut MutablePage, allocator<*mut MutablePage>>;

#[cfg(feature = "v8")]
pub type __Cr_vector_NormalPage_ptr_f8e8a = __Cr_vector_a38e9<
    *mut crate::src::heap::normal_page::NormalPage,
    allocator<*mut crate::src::heap::normal_page::NormalPage>,
>;

#[cfg(feature = "v8")]
pub type vector_NumberFormatSpan = __Cr_vector_a38e9<NumberFormatSpan, allocator<NumberFormatSpan>>;

#[cfg(feature = "v8")]
pub type vector_ObjectData = __Cr_vector_a38e9<ObjectStats_ObjectData, allocator<ObjectStats_ObjectData>>;

#[cfg(feature = "v8")]
pub type vector_InlinedFunctionHolder = __Cr_vector_a38e9<
    OptimizedCompilationInfo_InlinedFunctionHolder,
    allocator<OptimizedCompilationInfo_InlinedFunctionHolder>,
>;

#[cfg(feature = "unittests")]
pub type vector_ParkedThread_ptr = __Cr_vector_a38e9<*mut ParkedThread, allocator<*mut ParkedThread>>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Declaration_57aa8 = __Cr_vector_a38e9<
    ParserBase_DeclarationParsingResult_Declaration<Parser, *mut crate::src::ast::ast::Expression>,
    allocator_Declaration,
>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Declaration_18c0f = __Cr_vector_a38e9<
    ParserBase_DeclarationParsingResult_Declaration<PreParser>,
    allocator<ParserBase_DeclarationParsingResult_Declaration<PreParser>>,
>;

#[cfg(feature = "v8")]
pub type vector_PerClientSafepointData = __Cr_vector_a38e9<PerClientSafepointData, allocator<PerClientSafepointData>>;

#[cfg(feature = "v8")]
pub type PinnedObjects = __Cr_vector_a38e9<PinnedObjectEntry, allocator<PinnedObjectEntry>>;

#[cfg(feature = "v8")]
pub type vector_PooledPage = __Cr_vector_a38e9<PooledPage, allocator<PooledPage>>;

#[cfg(feature = "v8")]
pub type vector_Position = __Cr_vector_a38e9<Position, allocator<Position>>;

#[cfg(feature = "unittests")]
pub type vector_PositionTableEntry = __Cr_vector_a38e9<PositionTableEntry, allocator<PositionTableEntry>>;

#[cfg(feature = "v8")]
pub type vector_PrivateMember = __Cr_vector_a38e9<PrivateMember, allocator<PrivateMember>>;

#[cfg(feature = "v8")]
pub type vector_ProfileNode_ptr = __Cr_vector_a38e9<*mut ProfileNode, allocator<*mut ProfileNode>>;

#[cfg(feature = "v8")]
pub type vector_PropertyDescriptor = __Cr_vector_a38e9<PropertyDescriptor, allocator<PropertyDescriptor>>;

#[cfg(feature = "unittests")]
pub type vector_PropertyDetails = __Cr_vector_a38e9<PropertyDetails, allocator<PropertyDetails>>;

#[cfg(feature = "v8")]
pub type vector_ExternalPointerRegistryEntry = __Cr_vector_a38e9<
    ReadOnlyArtifacts_ExternalPointerRegistryEntry,
    allocator<ReadOnlyArtifacts_ExternalPointerRegistryEntry>,
>;

#[cfg(feature = "v8")]
pub type vector_TrustedPointerRegistryEntry = __Cr_vector_a38e9<
    ReadOnlyArtifacts_TrustedPointerRegistryEntry,
    allocator<ReadOnlyArtifacts_TrustedPointerRegistryEntry>,
>;

#[cfg(feature = "v8")]
pub type vector_ReadOnlyPage_ptr = __Cr_vector_a38e9<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>>;

#[cfg(feature = "cctest")]
pub type vector_SymbolVectorElem =
    __Cr_vector_a38e9<RegexParser_SymbolVectorElem, allocator<RegexParser_SymbolVectorElem>>;

#[cfg(feature = "unittests")]
pub type vector_Register = __Cr_vector_a38e9<Register, allocator<Register>>;

#[cfg(feature = "unittests")]
pub type vector_RunningThread_ptr = __Cr_vector_a38e9<*mut RunningThread, allocator<*mut RunningThread>>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Scope_ptr_7c8f0 =
    __Cr_vector_a38e9<*mut crate::src::ast::scopes::Scope, allocator<*mut crate::src::ast::scopes::Scope>>;

#[cfg(feature = "unittests")]
pub type vector_Segment_ptr = __Cr_vector_a38e9<*mut Segment, allocator<*mut Segment>>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Segment_b0ef8 =
    __Cr_vector_a38e9<SegmentedTable_Segment<CppHeapPointerTableEntry, 536870912>, __Cr_allocator_Segment_396e8>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Segment_1f246 =
    __Cr_vector_a38e9<SegmentedTable_Segment<ExternalPointerTableEntry, 536870912>, __Cr_allocator_Segment_030b8>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Segment_ad8aa =
    __Cr_vector_a38e9<SegmentedTable_Segment<JSDispatchEntry, 536870912>, __Cr_allocator_Segment_87a5c>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Segment_33801 =
    __Cr_vector_a38e9<SegmentedTable_Segment<TrustedPointerTableEntry, 67108864>, __Cr_allocator_Segment_15938>;

#[cfg(feature = "unittests")]
pub type vector_SegmentBase =
    __Cr_vector_a38e9<SegmentedTableBase_SegmentBase, allocator<SegmentedTableBase_SegmentBase>>;

#[cfg(feature = "v8")]
pub type vector_Stream = __Cr_vector_a38e9<
    SegmentsIterator_Segment_CompactionResult_Stream,
    allocator<SegmentsIterator_Segment_CompactionResult_Stream>,
>;

#[cfg(feature = "v8")]
pub type vector_SerializeEmbedderFieldsCallback =
    __Cr_vector_a38e9<SerializeEmbedderFieldsCallback, allocator<SerializeEmbedderFieldsCallback>>;

#[cfg(feature = "v8")]
pub type vector_BackrefLocation = __Cr_vector_a38e9<Serializer_BackrefLocation, allocator<Serializer_BackrefLocation>>;

#[cfg(feature = "unittests")]
pub type vector_Simd128 = __Cr_vector_a38e9<Simd128, allocator<Simd128>>;

#[cfg(feature = "v8")]
pub type vector_SerializableContext =
    __Cr_vector_a38e9<SnapshotCreatorImpl_SerializableContext, allocator<SnapshotCreatorImpl_SerializableContext>>;

#[cfg(feature = "v8")]
pub type vector_SnapshotData_ptr = __Cr_vector_a38e9<*mut SnapshotData, allocator<*mut SnapshotData>>;

#[cfg(feature = "v8")]
pub type vector_SourcePositionInfo = __Cr_vector_a38e9<SourcePositionInfo, allocator<SourcePositionInfo>>;

#[cfg(feature = "v8")]
pub type vector_SourcePositionTuple =
    __Cr_vector_a38e9<SourcePositionTable_SourcePositionTuple, allocator<SourcePositionTable_SourcePositionTuple>>;

#[cfg(feature = "v8")]
pub type vector_SourceScopeInfo = __Cr_vector_a38e9<SourceScopeInfo, allocator<SourceScopeInfo>>;

#[cfg(feature = "v8")]
pub type vector_SourceScopeUse = __Cr_vector_a38e9<SourceScopeUse, allocator<SourceScopeUse>>;

#[cfg(feature = "v8")]
pub type vector_ConcurrentMajorSweeper =
    __Cr_vector_a38e9<Sweeper_ConcurrentMajorSweeper, allocator<Sweeper_ConcurrentMajorSweeper>>;

#[cfg(feature = "v8")]
pub type vector_ConcurrentMinorSweeper =
    __Cr_vector_a38e9<Sweeper_ConcurrentMinorSweeper, allocator<Sweeper_ConcurrentMinorSweeper>>;

#[cfg(feature = "v8")]
pub type vector_Tagged_Context = __Cr_vector_a38e9<
    internal_Tagged_c3d49<crate::src::objects::contexts::Context>,
    allocator<internal_Tagged_c3d49<crate::src::objects::contexts::Context>>,
>;

#[cfg(feature = "unittests")]
pub type vector_Tagged_FixedArray =
    __Cr_vector_a38e9<internal_Tagged_c3d49<FixedArray>, allocator<internal_Tagged_c3d49<FixedArray>>>;

#[cfg(feature = "v8")]
pub type vector_Tagged_HeapObject = __Cr_vector_a38e9<Tagged_HeapObject, allocator<Tagged_HeapObject>>;

#[cfg(feature = "v8")]
pub type vector_Tagged_Object = __Cr_vector_a38e9<Tagged_Object, allocator<Tagged_Object>>;

#[cfg(feature = "v8")]
pub type vector_Tagged_SharedFunctionInfo =
    __Cr_vector_a38e9<internal_Tagged_c3d49<SharedFunctionInfo>, allocator<internal_Tagged_c3d49<SharedFunctionInfo>>>;

#[cfg(feature = "v8")]
pub type vector_Tagged_WeakArrayList =
    __Cr_vector_a38e9<internal_Tagged_c3d49<WeakArrayList>, allocator<internal_Tagged_c3d49<WeakArrayList>>>;

#[cfg(feature = "v8")]
pub type vector_TaggedImpl_1_usize = __Cr_vector_a38e9<TaggedImpl<1, usize>, allocator_TaggedImpl_1_usize>;

#[cfg(feature = "v8")]
pub type vector_TracedNodeBlock_ptr = __Cr_vector_a38e9<*mut TracedNodeBlock, allocator<*mut TracedNodeBlock>>;

#[cfg(feature = "v8")]
pub type vector_iterator = __Cr_vector_a38e9<TranslatedFrame_iterator, allocator<TranslatedFrame_iterator>>;

#[cfg(feature = "v8")]
pub type vector_ObjectPosition =
    __Cr_vector_a38e9<TranslatedState_ObjectPosition, allocator<TranslatedState_ObjectPosition>>;

#[cfg(feature = "v8")]
pub type vector_TrustedPointerTableEntry_ptr =
    __Cr_vector_a38e9<*mut TrustedPointerTableEntry, allocator<*mut TrustedPointerTableEntry>>;

#[cfg(feature = "v8")]
pub type vector_TypedSlot = __Cr_vector_a38e9<TypedSlots_TypedSlot, allocator<TypedSlots_TypedSlot>>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Chunk_c13ac =
    __Cr_vector_a38e9<Utf8ExternalStreamingStream_Chunk, allocator<Utf8ExternalStreamingStream_Chunk>>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Variable_ptr_71979 =
    __Cr_vector_a38e9<*mut crate::src::ast::variables::Variable, allocator<*mut crate::src::ast::variables::Variable>>;

#[cfg(feature = "v8")]
pub type vector_VirtualMemory = __Cr_vector_a38e9<VirtualMemory, allocator<VirtualMemory>>;

pub type vector_WasmCodePointer = __Cr_vector_a38e9<WasmCodePointer, allocator<WasmCodePointer>>;

#[cfg(feature = "unittests")]
pub type vector_XMMRegister = __Cr_vector_a38e9<XMMRegister, allocator<XMMRegister>>;

#[cfg(feature = "v8")]
pub type vector_MarkingItem = __Cr_vector_a38e9<
    YoungGenerationRememberedSetsMarkingWorklist_MarkingItem,
    allocator<YoungGenerationRememberedSetsMarkingWorklist_MarkingItem>,
>;

#[cfg(feature = "v8")]
pub type vector_Zone_ptr = __Cr_vector_a38e9<*mut Zone, allocator<*mut Zone>>;

#[cfg(feature = "v8")]
pub type vector_BaselineCompilerTask = __Cr_vector_a38e9<BaselineCompilerTask, allocator<BaselineCompilerTask>>;

#[cfg(feature = "unittests")]
pub type vector_AllocatedOperand = __Cr_vector_a38e9<AllocatedOperand, allocator<AllocatedOperand>>;

#[cfg(feature = "v8")]
pub type __Cr_vector_BasicBlock_ptr_8c753 = __Cr_vector_a38e9<*mut BasicBlock, allocator<*mut BasicBlock>>;

#[cfg(feature = "v8")]
pub type vector_CaseInfo = __Cr_vector_a38e9<CaseInfo, allocator<CaseInfo>>;

#[cfg(feature = "builtins")]
pub type vector_CodeAssemblerLabel_ptr = __Cr_vector_a38e9<*mut CodeAssemblerLabel, allocator<*mut CodeAssemblerLabel>>;

#[cfg(feature = "v8")]
pub type vector_a344 =
    __Cr_vector_a38e9<*mut CodeAssemblerExceptionHandlerLabel, allocator<*mut CodeAssemblerExceptionHandlerLabel>>;

#[cfg(feature = "unittests")]
pub type vector_ConstantOperand = __Cr_vector_a38e9<ConstantOperand, allocator<ConstantOperand>>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Edge_bf4dd = __Cr_vector_a38e9<Edge, allocator<Edge>>;

#[cfg(feature = "unittests")]
pub type vector_ElementAccess = __Cr_vector_a38e9<ElementAccess, allocator<ElementAccess>>;

#[cfg(feature = "unittests")]
pub type vector_FeedbackSource = __Cr_vector_a38e9<FeedbackSource, allocator<FeedbackSource>>;

#[cfg(feature = "unittests")]
pub type vector_InstructionOperand = __Cr_vector_a38e9<InstructionOperand, allocator<InstructionOperand>>;

#[cfg(feature = "unittests")]
pub type vector_BlockCompletion =
    __Cr_vector_a38e9<InstructionSequenceTest_BlockCompletion, allocator<InstructionSequenceTest_BlockCompletion>>;

#[cfg(feature = "unittests")]
pub type vector_LoopData =
    __Cr_vector_a38e9<InstructionSequenceTest_LoopData, allocator<InstructionSequenceTest_LoopData>>;

#[cfg(feature = "v8")]
pub type vector_MoveOperands_ptr = __Cr_vector_a38e9<*mut MoveOperands, allocator<*mut MoveOperands>>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Node_ptr_6063a =
    __Cr_vector_a38e9<*mut crate::src::compiler::node::Node, allocator<*mut crate::src::compiler::node::Node>>;

#[cfg(feature = "unittests")]
pub type vector_PersistentMap_i32_i32 =
    __Cr_vector_a38e9<compiler_PersistentMap_7814f<i32>, allocator<compiler_PersistentMap_7814f<i32>>>;

#[cfg(feature = "v8")]
pub type vector_Type = __Cr_vector_a38e9<
    crate::src::compiler::turbofan_types::Type,
    allocator<crate::src::compiler::turbofan_types::Type>,
>;

#[cfg(feature = "v8")]
pub type vector_StatsScope_ptr = __Cr_vector_a38e9<*mut ZoneStats_StatsScope, allocator<*mut ZoneStats_StatsScope>>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_SharedOperator_8ccd9 = __Cr_vector_a38e9<SharedOperator, allocator<SharedOperator>>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_SharedOperator_f8759 = __Cr_vector_a38e9<
    crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    allocator<crate::test_::unittests::compiler::js_operator_unittest::SharedOperator>,
>;

#[cfg(feature = "unittests")]
pub type vector_PureOperator = __Cr_vector_a38e9<PureOperator, allocator<PureOperator>>;

#[cfg(feature = "unittests")]
pub type vector_BinaryOperation = __Cr_vector_a38e9<BinaryOperation, allocator<BinaryOperation>>;

#[cfg(feature = "unittests")]
pub type vector_LoadWithToInt64Extension =
    __Cr_vector_a38e9<LoadWithToInt64Extension, allocator<LoadWithToInt64Extension>>;

#[cfg(feature = "unittests")]
pub type vector_MachInst2 = __Cr_vector_a38e9<MachInst2, allocator<MachInst2>>;

#[cfg(feature = "unittests")]
pub type vector_MemoryAccess = __Cr_vector_a38e9<MemoryAccess, allocator<MemoryAccess>>;

#[cfg(feature = "unittests")]
pub type vector_AddOrSub128 = __Cr_vector_a38e9<AddOrSub128, allocator<AddOrSub128>>;

#[cfg(feature = "unittests")]
pub type vector_ArchShuffle = __Cr_vector_a38e9<ArchShuffle, allocator<ArchShuffle>>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_Block_ptr_fe619 = __Cr_vector_a38e9<
    *mut crate::src::compiler::turboshaft::graph::Block,
    allocator<*mut crate::src::compiler::turboshaft::graph::Block>,
>;

#[cfg(feature = "unittests")]
pub type vector_BoundedLoop = __Cr_vector_a38e9<BoundedLoop, allocator<BoundedLoop>>;

#[cfg(feature = "unittests")]
pub type vector_BoundedPartialLoop = __Cr_vector_a38e9<BoundedPartialLoop, allocator<BoundedPartialLoop>>;

#[cfg(feature = "unittests")]
pub type vector_Float32Type = __Cr_vector_a38e9<FloatType<32>, allocator<FloatType<32>>>;

#[cfg(feature = "unittests")]
pub type vector_Float64Type = __Cr_vector_a38e9<FloatType<64>, allocator<FloatType<64>>>;

#[cfg(feature = "v8")]
pub type vector_GeneratorSplitEdge = __Cr_vector_a38e9<
    GraphBuildingNodeProcessor_GeneratorSplitEdge,
    allocator<GraphBuildingNodeProcessor_GeneratorSplitEdge>,
>;

#[cfg(feature = "unittests")]
pub type vector_OverflowBinopOp = __Cr_vector_a38e9<OverflowBinopOp, allocator<OverflowBinopOp>>;

#[cfg(feature = "unittests")]
pub type vector_ShuffleWithZeroInput = __Cr_vector_a38e9<ShuffleWithZeroInput, allocator<ShuffleWithZeroInput>>;

#[cfg(feature = "unittests")]
pub type vector_SwizzleConstants = __Cr_vector_a38e9<SwizzleConstants, allocator<SwizzleConstants>>;

#[cfg(feature = "unittests")]
pub type vector_Word32Type = __Cr_vector_a38e9<WordType<32>, allocator<WordType<32>>>;

#[cfg(feature = "unittests")]
pub type vector_Word64Type = __Cr_vector_a38e9<WordType<64>, allocator<WordType<64>>>;

#[cfg(feature = "debug_helper")]
pub type vector_TypedObject = __Cr_vector_a38e9<TypedObject, allocator<TypedObject>>;

#[cfg(feature = "unittests")]
pub type vector_RegisterTransfer = __Cr_vector_a38e9<
    BytecodeRegisterOptimizerTest_RegisterTransfer,
    allocator<BytecodeRegisterOptimizerTest_RegisterTransfer>,
>;

#[cfg(feature = "unittests")]
pub type vector_GoldenCase = __Cr_vector_a38e9<GoldenCase, allocator<GoldenCase>>;

#[cfg(feature = "unittests")]
pub type vector_TestCaseData = __Cr_vector_a38e9<TestCaseData, allocator<TestCaseData>>;

#[cfg(feature = "v8")]
pub type __Cr_vector_BasicBlock_ptr_65289 = __Cr_vector_a38e9<
    *mut crate::src::maglev::maglev_basic_block::BasicBlock,
    allocator<*mut crate::src::maglev::maglev_basic_block::BasicBlock>,
>;

#[cfg(feature = "v8")]
pub type vector_DeferredCodeInfo_ptr = __Cr_vector_a38e9<*mut DeferredCodeInfo, allocator<*mut DeferredCodeInfo>>;

#[cfg(feature = "v8")]
pub type vector_EagerDeoptInfo_ptr = __Cr_vector_a38e9<*mut EagerDeoptInfo, allocator<*mut EagerDeoptInfo>>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_StackEntry_43dde =
    __Cr_vector_a38e9<HAMT_Iterator__StackEntry<i32, i32>, __Cr_allocator_StackEntry_3462a>;

#[cfg(feature = "v8")]
pub type __Cr_vector_StackEntry_8a12b =
    __Cr_vector_a38e9<HAMT_Iterator__StackEntry<*mut ValueNode, Range>, __Cr_allocator_StackEntry_e0a67>;

#[cfg(feature = "v8")]
pub type vector_LazyDeoptInfo_ptr = __Cr_vector_a38e9<*mut LazyDeoptInfo, allocator<*mut LazyDeoptInfo>>;

#[cfg(feature = "v8")]
pub type vector_LoopUsedNodes = __Cr_vector_a38e9<
    LiveRangeAndNextUseProcessor_LoopUsedNodes,
    allocator<LiveRangeAndNextUseProcessor_LoopUsedNodes>,
>;

#[cfg(feature = "v8")]
pub type vector_MaglevVariableInfo = __Cr_vector_a38e9<MaglevVariableInfo, allocator<MaglevVariableInfo>>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Node_ptr_0d15a =
    __Cr_vector_a38e9<*mut crate::src::maglev::maglev_ir::Node, allocator<*mut crate::src::maglev::maglev_ir::Node>>;

#[cfg(feature = "v8")]
pub type vector_NodeBase_ptr = __Cr_vector_a38e9<*mut NodeBase, allocator<*mut NodeBase>>;

#[cfg(feature = "v8")]
pub type vector_SpillSlotInfo = __Cr_vector_a38e9<
    StraightForwardRegisterAllocator_SpillSlotInfo,
    allocator<StraightForwardRegisterAllocator_SpillSlotInfo>,
>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Variable_ptr_e07a9 = __Cr_vector_a38e9<
    *mut SubgraphBase_Variable<MaglevGraphBuilder_MaglevSubGraphBuilder, MaglevGraphBuilder>,
    allocator_Variable_ptr,
>;

#[cfg(feature = "v8")]
pub type vector_VirtualObject_ptr = __Cr_vector_a38e9<*mut VirtualObject, allocator<*mut VirtualObject>>;

#[cfg(feature = "v8")]
pub type vector_BytecodeArgument = __Cr_vector_a38e9<BytecodeArgument, allocator<BytecodeArgument>>;

#[cfg(feature = "v8")]
pub type vector_BytecodeArgumentCheck = __Cr_vector_a38e9<BytecodeArgumentCheck, allocator<BytecodeArgumentCheck>>;

#[cfg(feature = "v8")]
pub type vector_BytecodeArgumentMapping =
    __Cr_vector_a38e9<BytecodeArgumentMapping, allocator<BytecodeArgumentMapping>>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_Node_ptr_d3540 = __Cr_vector_a38e9<
    *mut crate::src::regexp::regexp_nodes::Node,
    allocator<*mut crate::src::regexp::regexp_nodes::Node>,
>;

#[cfg(feature = "unittests")]
pub type vector_InternalFieldData_ptr = __Cr_vector_a38e9<*mut InternalFieldData, allocator<*mut InternalFieldData>>;

#[cfg(feature = "unittests")]
pub type vector_OneByteResource_ptr = __Cr_vector_a38e9<*mut OneByteResource, allocator<*mut OneByteResource>>;

#[cfg(feature = "unittests")]
pub type vector_TwoByteResource_ptr = __Cr_vector_a38e9<*mut TwoByteResource, allocator<*mut TwoByteResource>>;

#[cfg(feature = "cctest")]
pub type vector_JoinableThread_ptr = __Cr_vector_a38e9<*mut JoinableThread, allocator<*mut JoinableThread>>;

#[cfg(feature = "torque_base")]
pub type vector_Annotation = __Cr_vector_a38e9<Annotation, allocator<Annotation>>;

#[cfg(feature = "torque_base")]
pub type vector_Binding_LocalLabel_ptr = __Cr_vector_a38e9<
    *mut crate::src::torque::implementation_visitor::Binding<LocalLabel>,
    allocator<*mut crate::src::torque::implementation_visitor::Binding<LocalLabel>>,
>;

#[cfg(feature = "torque_base")]
pub type vector_BitField = __Cr_vector_a38e9<BitField, allocator<BitField>>;

#[cfg(feature = "torque_base")]
pub type vector_BitFieldDeclaration = __Cr_vector_a38e9<BitFieldDeclaration, allocator<BitFieldDeclaration>>;

#[cfg(feature = "torque_base")]
pub type __Cr_vector_Block_ptr_27b0a =
    __Cr_vector_a38e9<*mut crate::src::torque::cfg::Block, allocator<*mut crate::src::torque::cfg::Block>>;

#[cfg(feature = "torque_base")]
pub type vector_Builtin_ptr = __Cr_vector_a38e9<*mut Builtin, allocator<*mut Builtin>>;

#[cfg(feature = "torque_base")]
pub type vector_ClassFieldExpression = __Cr_vector_a38e9<ClassFieldExpression, allocator<ClassFieldExpression>>;

#[cfg(feature = "torque_base")]
pub type vector_ConditionalAnnotation = __Cr_vector_a38e9<ConditionalAnnotation, allocator<ConditionalAnnotation>>;

#[cfg(feature = "torque_base")]
pub type vector_Declarable_ptr = __Cr_vector_a38e9<*mut Declarable, allocator<*mut Declarable>>;

#[cfg(feature = "torque_base")]
pub type vector_Declaration_ptr = __Cr_vector_a38e9<*mut Declaration, allocator<*mut Declaration>>;

#[cfg(feature = "torque_base")]
pub type vector_DefinitionLocation = __Cr_vector_a38e9<DefinitionLocation, allocator<DefinitionLocation>>;

#[cfg(feature = "torque_base")]
pub type vector_EnumDescription = __Cr_vector_a38e9<EnumDescription, allocator<EnumDescription>>;

#[cfg(feature = "torque_base")]
pub type __Cr_vector_Entry_27391 = __Cr_vector_a38e9<EnumDescription_Entry, allocator<EnumDescription_Entry>>;

#[cfg(feature = "torque_base")]
pub type vector_EnumEntry = __Cr_vector_a38e9<EnumEntry, allocator<EnumEntry>>;

#[cfg(feature = "torque_base")]
pub type __Cr_vector_Expression_ptr_8aae8 =
    __Cr_vector_a38e9<*mut crate::src::torque::ast::Expression, allocator<*mut crate::src::torque::ast::Expression>>;

#[cfg(feature = "torque_base")]
pub type vector_Field = __Cr_vector_a38e9<Field, allocator<Field>>;

#[cfg(feature = "torque_base")]
pub type vector_GenericCallable_ptr = __Cr_vector_a38e9<*mut GenericCallable, allocator<*mut GenericCallable>>;

#[cfg(feature = "torque_base")]
pub type GenericParameters = __Cr_vector_a38e9<GenericParameter, allocator<GenericParameter>>;

#[cfg(feature = "torque_base")]
pub type vector_GenericType_ptr = __Cr_vector_a38e9<*mut GenericType, allocator<*mut GenericType>>;

#[cfg(feature = "torque_base")]
pub type vector_KytheInlineMetadata =
    __Cr_vector_a38e9<GlobalContext_KytheInlineMetadata, allocator<GlobalContext_KytheInlineMetadata>>;

#[cfg(feature = "torque_base")]
pub type __Cr_vector_Identifier_ptr_91199 =
    __Cr_vector_a38e9<*mut crate::src::torque::ast::Identifier, allocator<*mut crate::src::torque::ast::Identifier>>;

#[cfg(feature = "torque_base")]
pub type vector_Instruction = __Cr_vector_a38e9<Instruction, allocator<Instruction>>;

#[cfg(feature = "torque_base")]
pub type vector_Item = __Cr_vector_a38e9<Item, allocator<Item>>;

#[cfg(feature = "torque_base")]
pub type LabelAndTypesVector = __Cr_vector_a38e9<LabelAndTypes, allocator<LabelAndTypes>>;

#[cfg(feature = "torque_base")]
pub type LabelDeclarationVector = __Cr_vector_a38e9<LabelDeclaration, allocator<LabelDeclaration>>;

#[cfg(feature = "torque_base")]
pub type vector_Macro_ptr = __Cr_vector_a38e9<*mut Macro, allocator<*mut Macro>>;

#[cfg(feature = "torque_base")]
pub type vector_MatchedInput = __Cr_vector_a38e9<MatchedInput, allocator<MatchedInput>>;

#[cfg(feature = "torque_base")]
pub type vector_Method_ptr = __Cr_vector_a38e9<*mut Method, allocator<*mut Method>>;

#[cfg(feature = "torque_base")]
pub type vector_NameAndExpression = __Cr_vector_a38e9<NameAndExpression, allocator<NameAndExpression>>;

#[cfg(feature = "torque_base")]
pub type vector_NameAndTypeExpression = __Cr_vector_a38e9<NameAndTypeExpression, allocator<NameAndTypeExpression>>;

#[cfg(feature = "torque_base")]
pub type vector_Namespace_ptr = __Cr_vector_a38e9<*mut Namespace, allocator<*mut Namespace>>;

#[cfg(feature = "torque_base")]
pub type vector_ParseResult = __Cr_vector_a38e9<ParseResult, allocator<ParseResult>>;

#[cfg(feature = "torque_base")]
pub type vector_RuntimeFunction_ptr = __Cr_vector_a38e9<*mut RuntimeFunction, allocator<*mut RuntimeFunction>>;

#[cfg(feature = "torque_base")]
pub type vector_Signature = __Cr_vector_a38e9<Signature, allocator<Signature>>;

#[cfg(feature = "torque_base")]
pub type vector_SourceId = __Cr_vector_a38e9<SourceId, allocator<SourceId>>;

#[cfg(feature = "torque_base")]
pub type vector_SourcePosition = __Cr_vector_a38e9<SourcePosition, allocator<SourcePosition>>;

#[cfg(feature = "torque_base")]
pub type __Cr_vector_Statement_ptr_8e4f4 =
    __Cr_vector_a38e9<*mut crate::src::torque::ast::Statement, allocator<*mut crate::src::torque::ast::Statement>>;

#[cfg(feature = "torque_base")]
pub type vector_StructFieldExpression = __Cr_vector_a38e9<StructFieldExpression, allocator<StructFieldExpression>>;

#[cfg(feature = "torque_base")]
pub type vector_Symbol_ptr = __Cr_vector_a38e9<*mut Symbol, allocator<*mut Symbol>>;

#[cfg(feature = "torque_base")]
pub type vector_TorqueCompilationUnit = __Cr_vector_a38e9<TorqueCompilationUnit, allocator<TorqueCompilationUnit>>;

#[cfg(feature = "torque_base")]
pub type vector_TorqueMessage = __Cr_vector_a38e9<TorqueMessage, allocator<TorqueMessage>>;

#[cfg(feature = "torque_base")]
pub type vector_TryHandler_ptr = __Cr_vector_a38e9<*mut TryHandler, allocator<*mut TryHandler>>;

#[cfg(feature = "torque_base")]
pub type vector_TypeAlias_ptr = __Cr_vector_a38e9<*mut TypeAlias, allocator<*mut TypeAlias>>;

#[cfg(feature = "torque_base")]
pub type vector_TypeChecker = __Cr_vector_a38e9<TypeChecker, allocator<TypeChecker>>;

#[cfg(feature = "torque_base")]
pub type vector_TypeConstraint = __Cr_vector_a38e9<TypeConstraint, allocator<TypeConstraint>>;

#[cfg(feature = "torque_base")]
pub type vector_TypeExpression_ptr = __Cr_vector_a38e9<*mut TypeExpression, allocator<*mut TypeExpression>>;

#[cfg(feature = "torque_base")]
pub type vector_TypeswitchCase = __Cr_vector_a38e9<TypeswitchCase, allocator<TypeswitchCase>>;

#[cfg(feature = "torque_base")]
pub type vector_Value_ptr = __Cr_vector_a38e9<
    *mut crate::src::torque::declarable::Value,
    allocator<*mut crate::src::torque::declarable::Value>,
>;

#[cfg(feature = "torque_base")]
pub type vector_VisitResult = __Cr_vector_a38e9<VisitResult, allocator<VisitResult>>;

#[cfg(feature = "torque_base")]
pub type vector_Parameter = __Cr_vector_a38e9<Function_Parameter, allocator<Function_Parameter>>;

#[cfg(feature = "torque_base")]
pub type vector_TemplateParameter = __Cr_vector_a38e9<TemplateParameter, allocator<TemplateParameter>>;

#[cfg(feature = "torque_base")]
pub type JsonArray =
    __Cr_vector_a38e9<crate::src::torque::ls::json::JsonValue, allocator<crate::src::torque::ls::json::JsonValue>>;

#[cfg(feature = "unittests")]
pub type vector_BreakPoint = __Cr_vector_a38e9<BreakHandler_BreakPoint, allocator<BreakHandler_BreakPoint>>;

#[cfg(feature = "unittests")]
pub type vector_BreakpointValues = __Cr_vector_a38e9<
    CollectValuesBreakHandler_BreakpointValues,
    allocator<CollectValuesBreakHandler_BreakpointValues>,
>;

#[cfg(feature = "v8")]
pub type vector_BigUnit = __Cr_vector_a38e9<CompilationUnitQueues_BigUnit, allocator<CompilationUnitQueues_BigUnit>>;

#[cfg(feature = "v8")]
pub type vector_NonblockingPriorityUnit = __Cr_vector_a38e9<
    CompilationUnitQueues_NonblockingPriorityUnit,
    allocator<CompilationUnitQueues_NonblockingPriorityUnit>,
>;

#[cfg(feature = "v8")]
pub type vector_EntryBuilder =
    __Cr_vector_a38e9<DebugSideTableBuilder_EntryBuilder, allocator<DebugSideTableBuilder_EntryBuilder>>;

#[cfg(feature = "unittests")]
pub type vector_DebugSideTableEntry = __Cr_vector_a38e9<DebugSideTableEntry, allocator<DebugSideTableEntry>>;

#[cfg(feature = "v8")]
pub type vector_WeakScriptHandle = __Cr_vector_a38e9<WeakScriptHandle, allocator<WeakScriptHandle>>;

#[cfg(feature = "v8")]
pub type vector_NameMap = __Cr_vector_a38e9<AdaptiveMap<WireBytesRef>, allocator<AdaptiveMap<WireBytesRef>>>;

#[cfg(feature = "v8")]
pub type vector_CanonicalTypeIndex = __Cr_vector_a38e9<CanonicalTypeIndex, allocator<CanonicalTypeIndex>>;

#[cfg(feature = "v8")]
pub type vector_CustomSectionOffset = __Cr_vector_a38e9<CustomSectionOffset, allocator<CustomSectionOffset>>;

#[cfg(feature = "v8")]
pub type vector_CachedDebuggingCode =
    __Cr_vector_a38e9<DebugInfoImpl_CachedDebuggingCode, allocator<DebugInfoImpl_CachedDebuggingCode>>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Entry_37bb5 = __Cr_vector_a38e9<DebugSideTable_Entry, allocator<DebugSideTable_Entry>>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Value_ee7f6 = __Cr_vector_a38e9<DebugSideTable_Entry_Value, allocator<DebugSideTable_Entry_Value>>;

#[cfg(feature = "v8")]
pub type vector_DeserializationUnit = __Cr_vector_a38e9<DeserializationUnit, allocator<DeserializationUnit>>;

#[cfg(feature = "unittests")]
pub type vector_FuzzBinopOp = __Cr_vector_a38e9<FuzzBinopOp, allocator<FuzzBinopOp>>;

#[cfg(feature = "unittests")]
pub type vector_FuzzExtMulPairwiseTree = __Cr_vector_a38e9<FuzzExtMulPairwiseTree, allocator<FuzzExtMulPairwiseTree>>;

#[cfg(feature = "v8")]
pub type GlobalTrace = __Cr_vector_a38e9<GlobalTraceEntry, allocator<GlobalTraceEntry>>;

#[cfg(feature = "v8")]
pub type vector_InliningTree_ptr = __Cr_vector_a38e9<*mut InliningTree, allocator<*mut InliningTree>>;

#[cfg(feature = "testing")]
pub type __Cr_vector_Entry_eddd7 =
    __Cr_vector_a38e9<InstructionStatistics_Entry, allocator<InstructionStatistics_Entry>>;

#[cfg(feature = "v8")]
pub type __Cr_vector_LabelInfo_450ce = __Cr_vector_a38e9<
    crate::src::wasm::string_builder_multiline::LabelInfo,
    allocator<crate::src::wasm::string_builder_multiline::LabelInfo>,
>;

#[cfg(feature = "v8")]
pub type vector_LiftoffVarState = __Cr_vector_a38e9<LiftoffVarState, allocator<LiftoffVarState>>;

#[cfg(feature = "v8")]
pub type MemoryTrace = __Cr_vector_a38e9<MemoryTraceEntry, allocator<MemoryTraceEntry>>;

#[cfg(feature = "v8")]
pub type vector_ModuleTypeIndex = __Cr_vector_a38e9<ModuleTypeIndex, allocator<ModuleTypeIndex>>;

#[cfg(feature = "v8")]
pub type vector_Line = __Cr_vector_a38e9<MultiLineStringBuilder_Line, allocator<MultiLineStringBuilder_Line>>;

#[cfg(feature = "v8")]
pub type vector_CodeSpaceData = __Cr_vector_a38e9<NativeModule_CodeSpaceData, allocator<NativeModule_CodeSpaceData>>;

#[cfg(feature = "unittests")]
pub type vector_Nullability = __Cr_vector_a38e9<Nullability, allocator<bool>>;

#[cfg(feature = "v8")]
pub type vector_RecGroup = __Cr_vector_a38e9<OffsetsProvider_RecGroup, allocator<OffsetsProvider_RecGroup>>;

#[cfg(feature = "v8")]
pub type vector_TypeDefinition = __Cr_vector_a38e9<TypeDefinition, allocator<TypeDefinition>>;

#[cfg(feature = "v8")]
pub type vector_UnpublishedWasmCode = __Cr_vector_a38e9<UnpublishedWasmCode, allocator<UnpublishedWasmCode>>;

#[cfg(feature = "v8")]
pub type vector_ValueType = __Cr_vector_a38e9<ValueType, allocator<ValueType>>;

#[cfg(feature = "v8")]
pub type vector_WasmCode_ptr = __Cr_vector_a38e9<*mut WasmCode, allocator<*mut WasmCode>>;

#[cfg(feature = "unittests")]
pub type vector_WasmCodeRange = __Cr_vector_a38e9<WasmCodeRange, allocator<WasmCodeRange>>;

#[cfg(feature = "v8")]
pub type vector_WasmCompilationResult = __Cr_vector_a38e9<WasmCompilationResult, allocator<WasmCompilationResult>>;

#[cfg(feature = "v8")]
pub type vector_WasmCompilationUnit = __Cr_vector_a38e9<WasmCompilationUnit, allocator<WasmCompilationUnit>>;

#[cfg(feature = "v8")]
pub type vector_WasmDataSegment = __Cr_vector_a38e9<WasmDataSegment, allocator<WasmDataSegment>>;

#[cfg(feature = "v8")]
pub type vector_WasmElemSegment = __Cr_vector_a38e9<WasmElemSegment, allocator<WasmElemSegment>>;

#[cfg(feature = "v8")]
pub type vector_WasmExport = __Cr_vector_a38e9<WasmExport, allocator<WasmExport>>;

#[cfg(feature = "v8")]
pub type vector_WasmFunction = __Cr_vector_a38e9<WasmFunction, allocator<WasmFunction>>;

#[cfg(feature = "v8")]
pub type vector_WasmFunctionBuilder_ptr =
    __Cr_vector_a38e9<*mut WasmFunctionBuilder, allocator<*mut WasmFunctionBuilder>>;

#[cfg(feature = "v8")]
pub type vector_WasmGlobal = __Cr_vector_a38e9<WasmGlobal, allocator<WasmGlobal>>;

#[cfg(feature = "v8")]
pub type vector_WasmImport = __Cr_vector_a38e9<WasmImport, allocator<WasmImport>>;

#[cfg(feature = "v8")]
pub type vector_WasmInitExpr = __Cr_vector_a38e9<WasmInitExpr, allocator<WasmInitExpr>>;

#[cfg(feature = "v8")]
pub type vector_WasmMemory = __Cr_vector_a38e9<WasmMemory, allocator<WasmMemory>>;

#[cfg(feature = "v8")]
pub type vector_WasmStringRefLiteral = __Cr_vector_a38e9<WasmStringRefLiteral, allocator<WasmStringRefLiteral>>;

#[cfg(feature = "v8")]
pub type vector_WasmTable = __Cr_vector_a38e9<WasmTable, allocator<WasmTable>>;

#[cfg(feature = "v8")]
pub type vector_WasmTag = __Cr_vector_a38e9<WasmTag, allocator<WasmTag>>;

#[cfg(feature = "unittests")]
pub type vector_WasmValue = __Cr_vector_a38e9<WasmValue, allocator<WasmValue>>;

#[cfg(feature = "v8")]
pub type vector_WireBytesRef = __Cr_vector_a38e9<WireBytesRef, allocator<WireBytesRef>>;

#[cfg(feature = "v8")]
pub type vector_ExportData = __Cr_vector_a38e9<ExportData, allocator<ExportData>>;

#[cfg(feature = "unittests")]
pub type vector_ArrayType = __Cr_vector_a38e9<ArrayType, allocator<ArrayType>>;

#[cfg(feature = "unittests")]
pub type vector_FieldType = __Cr_vector_a38e9<FieldType, allocator<FieldType>>;

#[cfg(feature = "unittests")]
pub type vector_FunctionType = __Cr_vector_a38e9<FunctionType, allocator<FunctionType>>;

#[cfg(feature = "unittests")]
pub type vector_Module = __Cr_vector_a38e9<
    crate::test_::unittests::wasm::type_canonicalization_fuzztest::Module,
    allocator<crate::test_::unittests::wasm::type_canonicalization_fuzztest::Module>,
>;

#[cfg(feature = "unittests")]
pub type vector_NumType = __Cr_vector_a38e9<NumType, allocator<NumType>>;

#[cfg(feature = "unittests")]
pub type vector_RecursionGroup = __Cr_vector_a38e9<RecursionGroup, allocator<RecursionGroup>>;

#[cfg(feature = "unittests")]
pub type vector_RefType = __Cr_vector_a38e9<RefType, allocator<RefType>>;

#[cfg(feature = "unittests")]
pub type vector_StructType = __Cr_vector_a38e9<StructType, allocator<StructType>>;

#[cfg(feature = "unittests")]
pub type vector_SubType = __Cr_vector_a38e9<SubType, allocator<SubType>>;

#[cfg(feature = "unittests")]
pub type vector_ValType = __Cr_vector_a38e9<ValType, allocator<ValType>>;

#[cfg(feature = "v8")]
pub type vector_06e0 = __Cr_vector_a38e9<
    GarbageCollectionFullMainThreadIncrementalMark,
    allocator<GarbageCollectionFullMainThreadIncrementalMark>,
>;

#[cfg(feature = "v8")]
pub type vector_2f5f = __Cr_vector_a38e9<
    GarbageCollectionFullMainThreadIncrementalSweep,
    allocator<GarbageCollectionFullMainThreadIncrementalSweep>,
>;

#[cfg(feature = "cctest")]
pub type vector_ContextId = __Cr_vector_a38e9<Recorder_ContextId, allocator<Recorder_ContextId>>;

#[cfg(feature = "unittests")]
pub type vector_WasmModuleCompiled = __Cr_vector_a38e9<WasmModuleCompiled, allocator<WasmModuleCompiled>>;

#[cfg(feature = "unittests")]
pub type vector_WasmModuleDecoded = __Cr_vector_a38e9<WasmModuleDecoded, allocator<WasmModuleDecoded>>;

#[cfg(feature = "unittests")]
pub type vector_WasmModuleInstantiated = __Cr_vector_a38e9<WasmModuleInstantiated, allocator<WasmModuleInstantiated>>;

#[cfg(feature = "v8")]
pub type vector_DelayedEntry =
    __Cr_vector_a38e9<DefaultForegroundTaskRunner_DelayedEntry, allocator<DefaultForegroundTaskRunner_DelayedEntry>>;

#[cfg(feature = "v8")]
pub type vector_WorkerThread_ptr = __Cr_vector_a38e9<
    *mut DefaultWorkerThreadsTaskRunner_WorkerThread,
    allocator<*mut DefaultWorkerThreadsTaskRunner_WorkerThread>,
>;

#[cfg(feature = "v8")]
pub type vector_Sampler_ptr = __Cr_vector_a38e9<*mut Sampler, allocator<*mut Sampler>>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Segment_cdbb0 = __Cr_vector_a38e9<ErrorSupport_Segment, allocator<ErrorSupport_Segment>>;

#[cfg(feature = "v8")]
pub type vector_EnvelopeEncoder = __Cr_vector_a38e9<EnvelopeEncoder, allocator<EnvelopeEncoder>>;

#[cfg(feature = "v8")]
pub type vector_EntryMirror = __Cr_vector_a38e9<EntryMirror, allocator<EntryMirror>>;

#[cfg(feature = "v8")]
pub type vector_DisassemblyChunk = __Cr_vector_a38e9<DisassemblyChunk, allocator<DisassemblyChunk>>;

#[cfg(feature = "v8")]
pub type vector_InternalPropertyMirror = __Cr_vector_a38e9<InternalPropertyMirror, allocator<InternalPropertyMirror>>;

#[cfg(feature = "v8")]
pub type vector_PrivatePropertyMirror = __Cr_vector_a38e9<PrivatePropertyMirror, allocator<PrivatePropertyMirror>>;

#[cfg(feature = "v8")]
pub type vector_PropertyMirror = __Cr_vector_a38e9<PropertyMirror, allocator<PropertyMirror>>;

#[cfg(feature = "v8")]
pub type vector_String16 = __Cr_vector_a38e9<String16, allocator<String16>>;

#[cfg(feature = "v8")]
pub type vector_HeapSnapshotTask_ptr = __Cr_vector_a38e9<
    *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
    allocator<*mut V8HeapProfilerAgentImpl_HeapSnapshotTask>,
>;

#[cfg(feature = "v8")]
pub type vector_ProfileDescriptor =
    __Cr_vector_a38e9<V8ProfilerAgentImpl_ProfileDescriptor, allocator<V8ProfilerAgentImpl_ProfileDescriptor>>;

#[cfg(feature = "v8")]
pub type vector_V8StackFrame = __Cr_vector_a38e9<V8StackFrame, allocator<V8StackFrame>>;

#[cfg(feature = "v8")]
pub type vector_V8StackTraceId = __Cr_vector_a38e9<V8StackTraceId, allocator<V8StackTraceId>>;

#[cfg(feature = "v8")]
pub type vector_V8URLBreakpoint = __Cr_vector_a38e9<V8URLBreakpoint, allocator<V8URLBreakpoint>>;

#[cfg(feature = "v8")]
pub type vector_ContainerState =
    __Cr_vector_a38e9<ValueParserHandler_ContainerState, allocator<ValueParserHandler_ContainerState>>;

#[cfg(feature = "v8")]
pub type vector_DictionaryValue_ptr = __Cr_vector_a38e9<*mut DictionaryValue, allocator<*mut DictionaryValue>>;

#[cfg(feature = "v8")]
pub type vector_fn = __Cr_vector_a38e9<
    Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>,
    allocator<Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>>,
>;

pub type vector_void_ptr = __Cr_vector_a38e9<*mut rt::c_void, allocator<*mut rt::c_void>>;

impl<_Tp: Copy> __Cr_vector_a38e9<_Tp, allocator<_Tp>> {
    ///
    /// [vector.cons], construct/copy/destroy
    ///
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __layout_: __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::new(), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_new_T_2920b(__a: allocator<_Tp>) -> Self {
        Self {
            __layout_: __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__Cr_new_T_762a9(__a),
            _of: std::marker::PhantomData,
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_ctor_usize_7e17f(this: *mut Self, __n: usize)
    where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        (*this).__layout_ = __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::new();
        let mut guard = rt::room::<
            __exception_guard_noexceptions<
                vector___destroy_vector<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>,
            >,
        >();
        __Cr___make_exception_guard_T_135_366b1::<
            vector___destroy_vector<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>,
        >(
            &raw mut guard,
            vector___destroy_vector::<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_usize_f9aeb(this, __n);
        }
        __exception_guard_noexceptions::<
            vector___destroy_vector<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>,
        >::__complete(&raw mut guard);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_ctor_usize_T_653eb(this: *mut Self, __n: usize, __x: *const _Tp)
    where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        (*this).__layout_ = __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::new();
        let mut guard = rt::room::<
            __exception_guard_noexceptions<
                vector___destroy_vector<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>,
            >,
        >();
        __Cr___make_exception_guard_T_135_366b1::<
            vector___destroy_vector<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>,
        >(
            &raw mut guard,
            vector___destroy_vector::<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_cbe09(this, __n);
            Self::__Cr___construct_at_end_usize_T_8a4e3(this, __n, __x);
        }
        __exception_guard_noexceptions::<
            vector___destroy_vector<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>,
        >::__complete(&raw mut guard);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_ctor_usize_T_ba0b3(this: *mut Self, __n: usize, __x: *const _Tp)
    where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        (*this).__layout_ = __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::new();
        let mut guard = rt::room::<
            __exception_guard_noexceptions<
                vector___destroy_vector<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>,
            >,
        >();
        __Cr___make_exception_guard_T_135_366b1::<
            vector___destroy_vector<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>,
        >(
            &raw mut guard,
            vector___destroy_vector::<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_usize_T_8a4e3(this, __n, __x);
        }
        __exception_guard_noexceptions::<
            vector___destroy_vector<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>,
        >::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_T_211_eed57(
        this: *mut Self,
        __first: __hash_const_iterator<*mut __hash_node<_Tp, _Tp>>,
        __last: __hash_const_iterator<*mut __hash_node<_Tp, _Tp>>,
    ) where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        (*this).__layout_ = __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::new();
        let n = __Cr_distance_T_T_73_ce009::<_Tp>(__first, __last) as usize;
        Self::__Cr___init_with_size_T_T_usize_630_67289(this, __first, __last, n);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_ctor_T_T_211_ffbdf(this: *mut Self, __first: *const _Tp, __last: *const _Tp)
    where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        (*this).__layout_ = __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::new();
        let n = __Cr_distance_T_T_73_8171f::<_Tp>(__first, __last) as usize;
        Self::__Cr___init_with_size_T_T_usize_630_d8241(this, __first, __last, n);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_ctor_T_T_211_53e97(
        this: *mut Self,
        __first: __wrap_iter<*mut _Tp>,
        __last: __wrap_iter<*mut _Tp>,
    ) where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        (*this).__layout_ = __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::new();
        let n = __Cr_distance_T_T_73_d2a2d::<_Tp>(__first, __last) as usize;
        Self::__Cr___init_with_size_T_T_usize_630_4a00d(this, __first, __last, n);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_ctor_T_T_211_49019(
        this: *mut Self,
        __first: __wrap_iter<*const _Tp>,
        __last: __wrap_iter<*const _Tp>,
    ) where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        (*this).__layout_ = __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::new();
        let n = __Cr_distance_T_T_73_c1179::<_Tp>(__first, __last) as usize;
        Self::__Cr___init_with_size_T_T_usize_630_f9199(this, __first, __last, n);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_ctor_T_T_211_1a8e7(
        this: *mut Self,
        __first: __wrap_iter<*const _Tp>,
        __last: __wrap_iter<*const _Tp>,
    ) where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        (*this).__layout_ = __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::new();
        let n = __Cr_distance_T_T_73_c1179::<_Tp>(__first, __last) as usize;
        Self::__Cr___init_with_size_T_T_usize_630_cf7fd(this, __first, __last, n);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_ctor_iterator_iterator_211_4067b(
        this: *mut Self,
        __first: container_internal_raw_hash_set_iterator_4711d<FlatHashSetPolicy<_Tp>, _Tp>,
        __last: container_internal_raw_hash_set_iterator_4711d<FlatHashSetPolicy<_Tp>, _Tp>,
    ) where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        (*this).__layout_ = __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::new();
        let n = distance_iterator::<_Tp>(__first, __last) as usize;
        Self::__Cr___init_with_size_iterator_iterator_usize_630_99a6f(this, __first, __last, n);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_ctor_T_T_211_5699f(this: *mut Self, __first: *mut _Tp, __last: *mut _Tp)
    where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        (*this).__layout_ = __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::new();
        let n = __Cr_distance_T_T_73_f178b::<_Tp>(__first, __last) as usize;
        Self::__Cr___init_with_size_T_T_usize_630_8c809(this, __first, __last, n);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_ctor_T_T_211_06c5d<const N: usize>(this: *mut Self, __first: *const _Tp, __last: *const _Tp)
    where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        (*this).__layout_ = __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::new();
        let n = __Cr_distance_T_T_73_8171f::<_Tp>(__first, __last) as usize;
        Self::__Cr___init_with_size_T_T_usize_630_1cd0f::<N>(this, __first, __last, n);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_6810b(this: *mut Self) {
        vector___destroy_vector::<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>::__Cr_call_26713(
            &mut vector___destroy_vector::<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_29b11(this: *mut Self) {
        vector___destroy_vector::<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>::__Cr_call_72f33(
            &mut vector___destroy_vector::<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>::new(this),
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_dtor_d7bd3<T: Copy>(this: *mut Self) {
        vector___destroy_vector::<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>::__Cr_call_8d2d9::<T>(
            &mut vector___destroy_vector::<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>::new(this),
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_ctor_T_b7b0f(this: *mut Self, __x: *const Self)
    where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        (*this).__layout_ =
            __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__Cr_new_T_3ed6f(
                allocator_traits::<allocator<_Tp>>::select_on_container_copy_construction(
                    *__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc_const(&raw const (*__x).__layout_),
                ),
            );
        Self::__Cr___init_with_size_T_T_usize_630_d8241(
            this,
            __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr_const(&raw const (*__x).__layout_),
            __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_ctor_T_02379(this: *mut Self, __x: *const Self)
    where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        (*this).__layout_ =
            __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__Cr_new_T_3ed6f(
                allocator_traits::<allocator<_Tp>>::select_on_container_copy_construction(
                    *__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc_const(&raw const (*__x).__layout_),
                ),
            );
        Self::__Cr___init_with_size_T_T_usize_630_b8b89(
            this,
            __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr_const(&raw const (*__x).__layout_),
            __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __Cr_ctor_T_7b1d7(this: *mut Self, __x: *const Self)
    where
        __exception_guard_exceptions<
            vector___destroy_vector<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>,
        >: rt::Destroy,
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        (*this).__layout_ =
            __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__Cr_new_T_3ed6f(
                allocator_traits::<allocator<_Tp>>::select_on_container_copy_construction(
                    *__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc_const(&raw const (*__x).__layout_),
                ),
            );
        Self::__Cr___init_with_size_T_T_usize_630_f7223(
            this,
            __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr_const(&raw const (*__x).__layout_),
            __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_ctor_T_44dc3<const N: usize>(this: *mut Self, __x: *const Self)
    where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        (*this).__layout_ =
            __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__Cr_new_T_3ed6f(
                allocator_traits::<allocator<_Tp>>::select_on_container_copy_construction(
                    *__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc_const(&raw const (*__x).__layout_),
                ),
            );
        Self::__Cr___init_with_size_T_T_usize_630_1cd0f::<N>(
            this,
            __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr_const(&raw const (*__x).__layout_),
            __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_ctor_T_8e4d7(this: *mut Self, __x: *const Self)
    where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        (*this).__layout_ =
            __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__Cr_new_T_3ed6f(
                allocator_traits::<allocator<_Tp>>::select_on_container_copy_construction(
                    *__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc_const(&raw const (*__x).__layout_),
                ),
            );
        Self::__Cr___init_with_size_T_T_usize_630_264e1(
            this,
            __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr_const(&raw const (*__x).__layout_),
            __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_ctor_T_0fdd7(this: *mut Self, __x: *const Self)
    where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        (*this).__layout_ =
            __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__Cr_new_T_3ed6f(
                allocator_traits::<allocator<_Tp>>::select_on_container_copy_construction(
                    *__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc_const(&raw const (*__x).__layout_),
                ),
            );
        Self::__Cr___init_with_size_T_T_usize_630_addb3(
            this,
            __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr_const(&raw const (*__x).__layout_),
            __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_ctor_T_494ed(this: *mut Self, __il: initializer_list<_Tp>)
    where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        (*this).__layout_ = __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::new();
        Self::__Cr___init_with_size_T_T_usize_630_d8241(this, __il.begin(), __il.end(), __il.size());
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_ctor_T_25fe7(this: *mut Self, __il: initializer_list<_Tp>)
    where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        (*this).__layout_ = __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::new();
        Self::__Cr___init_with_size_T_T_usize_630_b8b89(this, __il.begin(), __il.end(), __il.size());
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __Cr_ctor_T_65955(this: *mut Self, __il: initializer_list<_Tp>)
    where
        __exception_guard_exceptions<
            vector___destroy_vector<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>,
        >: rt::Destroy,
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        (*this).__layout_ = __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::new();
        Self::__Cr___init_with_size_T_T_usize_630_f7223(this, __il.begin(), __il.end(), __il.size());
    }

    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn __Cr_ctor_T_8ffb9<const N: usize>(this: *mut Self, __il: initializer_list<_Tp>)
    where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        (*this).__layout_ = __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::new();
        Self::__Cr___init_with_size_T_T_usize_630_1cd0f::<N>(this, __il.begin(), __il.end(), __il.size());
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_ctor_T_9a63f(this: *mut Self, __il: initializer_list<_Tp>)
    where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        (*this).__layout_ = __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::new();
        Self::__Cr___init_with_size_T_T_usize_630_addb3(this, __il.begin(), __il.end(), __il.size());
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_ctor_T_05a4d(this: *mut Self, __il: initializer_list<_Tp>)
    where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        (*this).__layout_ = __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::new();
        Self::__Cr___init_with_size_T_T_usize_630_264e1(this, __il.begin(), __il.end(), __il.size());
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __Cr_op_assign_T_f66d3(this: *mut Self, __il: initializer_list<_Tp>) -> *mut Self
    where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        Self::__Cr_assign_T_T_319_acd61(this, __il.begin(), __il.end());
        this
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_op_assign_T_fb119(this: *mut Self, __il: initializer_list<_Tp>) -> *mut Self
    where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        Self::__Cr_assign_T_T_319_c2439(this, __il.begin(), __il.end());
        this
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_T_3184f(this: *mut Self, __x: *mut Self) -> *mut Self {
        Self::__Cr___move_assign_T_true_type_a8407(this, __x, rt::zeroed!(integral_constant<bool>));
        this
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_T_b4737(this: *mut Self, __x: *mut Self) -> *mut Self {
        Self::__Cr___move_assign_T_true_type_1e409(this, __x, rt::zeroed!(integral_constant<bool>));
        this
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __Cr_assign_T_T_319_acd61(this: *mut Self, __first: *const _Tp, __last: *const _Tp)
    where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        Self::__Cr___assign_with_size_T_T_isize_994_a0e75(
            this,
            __first,
            __last,
            __Cr_distance_T_T_73_8171f::<_Tp>(__first, __last),
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_assign_T_T_319_c2439(this: *mut Self, __first: *const _Tp, __last: *const _Tp)
    where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        Self::__Cr___assign_with_size_T_T_isize_994_143b9(
            this,
            __first,
            __last,
            __Cr_distance_T_T_73_8171f::<_Tp>(__first, __last),
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_assign_T_T_319_1d1c1(this: *mut Self, __first: *mut _Tp, __last: *mut _Tp)
    where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        Self::__Cr___assign_with_size_T_T_isize_994_bf101(
            this,
            __first,
            __last,
            __Cr_distance_T_T_73_f178b::<_Tp>(__first, __last),
        );
    }

    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn __Cr_assign_T_T_319_6b069<const N: usize>(this: *mut Self, __first: *const _Tp, __last: *const _Tp)
    where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        Self::__Cr___assign_with_size_T_T_isize_994_ef21b::<N>(
            this,
            __first,
            __last,
            __Cr_distance_T_T_73_8171f::<_Tp>(__first, __last),
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_assign_T_T_319_90273(
        this: *mut Self,
        __first: __wrap_iter<*const _Tp>,
        __last: __wrap_iter<*const _Tp>,
    ) where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        Self::__Cr___assign_with_size_T_T_isize_994_04701(
            this,
            __first,
            __last,
            __Cr_distance_T_T_73_c1179::<_Tp>(__first, __last),
        );
    }

    ///
    /// Iterators
    ///
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter<*mut _Tp> {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption::<*mut _Tp>(
                __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr(&raw mut (*this).__layout_),
            ),
        )
    }

    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __wrap_iter<*const _Tp> {
        Self::__make_iter_const(
            this,
            Self::__add_alignment_assumption::<*const _Tp>(
                __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr_const(&raw const (*this).__layout_),
            ),
        )
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter<*mut _Tp> {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption::<*mut _Tp>(__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__end_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }

    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __wrap_iter<*const _Tp> {
        Self::__make_iter_const(
            this,
            Self::__add_alignment_assumption::<*const _Tp>(
                __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__end_ptr_const(&raw const (*this).__layout_),
            ),
        )
    }

    #[inline]
    pub unsafe fn rbegin(this: *mut Self) -> reverse_iterator<__wrap_iter<*mut _Tp>> {
        reverse_iterator::<__wrap_iter<*mut _Tp>>::new(Self::end(this))
    }

    #[inline]
    pub unsafe fn rbegin_const(this: *const Self) -> reverse_iterator<__wrap_iter<*const _Tp>> {
        reverse_iterator::<__wrap_iter<*const _Tp>>::new(Self::end_const(this))
    }

    #[inline]
    pub unsafe fn rend(this: *mut Self) -> reverse_iterator<__wrap_iter<*mut _Tp>> {
        reverse_iterator::<__wrap_iter<*mut _Tp>>::new(Self::begin(this))
    }

    #[inline]
    pub unsafe fn rend_const(this: *const Self) -> reverse_iterator<__wrap_iter<*const _Tp>> {
        reverse_iterator::<__wrap_iter<*const _Tp>>::new(Self::begin_const(this))
    }

    #[inline]
    pub unsafe fn cbegin(this: *const Self) -> __wrap_iter<*const _Tp> { Self::begin_const(this) }

    #[inline]
    pub unsafe fn cend(this: *const Self) -> __wrap_iter<*const _Tp> { Self::end_const(this) }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__empty(&raw const (*this).__layout_)
    }

    #[inline]
    pub unsafe fn op_index_const(this: *const Self, __n: usize) -> *const _Tp {
        rt::check!(
            __n < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:420: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr_const(&raw const (*this).__layout_).add(__n)
    }

    #[inline]
    pub unsafe fn __Cr_at_usize_ca7ed(this: *mut Self, __n: usize) -> *mut _Tp {
        if __n >= Self::size(this) {
            Self::__Cr___throw_out_of_range_e606f();
        }
        __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr(&raw mut (*this).__layout_).add(__n)
    }

    #[inline]
    pub unsafe fn __Cr_at_usize_82b2d(this: *mut Self, __n: usize) -> *mut _Tp {
        if __n >= Self::size(this) {
            Self::__Cr___throw_out_of_range_5203b();
        }
        __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr(&raw mut (*this).__layout_).add(__n)
    }

    #[inline]
    pub unsafe fn __Cr_at_usize_const_a20f9(this: *const Self, __n: usize) -> *const _Tp {
        if __n >= Self::size(this) {
            Self::__Cr___throw_out_of_range_5203b();
        }
        __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr_const(&raw const (*this).__layout_).add(__n)
    }

    #[inline]
    pub unsafe fn __Cr_at_usize_const_2bde3(this: *const Self, __n: usize) -> *const _Tp {
        if __n >= Self::size(this) {
            Self::__Cr___throw_out_of_range_e606f();
        }
        __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr_const(&raw const (*this).__layout_).add(__n)
    }

    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut _Tp {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:435: libc++ Hardening assertion !empty() failed: front() called on an empty vector\n"
                    .as_ptr()
            )
        );
        __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr(&raw mut (*this).__layout_)
    }

    #[inline]
    pub unsafe fn front_const(this: *const Self) -> *const _Tp {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:439: libc++ Hardening assertion !empty() failed: front() called on an empty vector\n"
                    .as_ptr()
            )
        );
        __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr_const(&raw const (*this).__layout_)
    }

    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut _Tp {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).__Cr_op_index_isize_const_5890f(-1)
    }

    #[inline]
    pub unsafe fn back_const(this: *const Self) -> *const _Tp {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:447: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end_const(this).__Cr_op_index_isize_const_bc3c7(-1)
    }

    ///
    /// [vector.data], data access
    ///
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut _Tp {
        __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__data(&raw mut (*this).__layout_)
    }

    #[inline]
    pub unsafe fn data_const(this: *const Self) -> *const _Tp {
        __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__data_const(&raw const (*this).__layout_)
    }

    ///
    /// [vector.modifiers], modifiers
    ///
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_push_back_T_7444b(this: *mut Self, __x: _Tp)
    where
        __Cr___split_buffer_03b59<_Tp>: rt::Destroy,
    {
        Self::__Cr_emplace_back_T_1091_2584d(this, __x);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_push_back_T_6a5d9(this: *mut Self, __x: _Tp)
    where
        __Cr___split_buffer_03b59<_Tp>: rt::Destroy,
    {
        Self::__Cr_emplace_back_T_1091_d0c91(this, __x);
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __Cr_push_back_T_dbd19(this: *mut Self, __x: _Tp)
    where
        __Cr___split_buffer_03b59<_Tp>: rt::Destroy,
    {
        Self::__Cr_emplace_back_T_1091_dd895(this, __x);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_push_back_T_e0fab(this: *mut Self, __x: *const _Tp)
    where
        __Cr___split_buffer_03b59<_Tp>: rt::Destroy,
    {
        Self::__Cr_emplace_back_T_1091_22289(this, __x);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_push_back_T_780bf(this: *mut Self, __x: _Tp)
    where
        __Cr___split_buffer_03b59<_Tp>: rt::Destroy,
    {
        Self::__Cr_emplace_back_T_1091_2584d(this, __x);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_push_back_T_6da8b(this: *mut Self, __x: *mut _Tp)
    where
        __Cr___split_buffer_03b59<_Tp>: rt::Destroy,
    {
        Self::__Cr_emplace_back_T_1091_6fb65(this, __x);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_push_back_T_65ae3(this: *mut Self, __x: _Tp)
    where
        __Cr___split_buffer_03b59<_Tp>: rt::Destroy,
    {
        Self::__Cr_emplace_back_T_1091_d0c91(this, __x);
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __Cr_push_back_T_208ff(this: *mut Self, __x: _Tp)
    where
        __Cr___split_buffer_03b59<_Tp>: rt::Destroy,
    {
        Self::__Cr_emplace_back_T_1091_dd895(this, __x);
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __Cr_push_back_T_55f55(this: *mut Self, __x: *mut _Tp)
    where
        __Cr___split_buffer_03b59<_Tp>: rt::Destroy,
    {
        Self::__Cr_emplace_back_T_1091_1833f(this, __x);
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __Cr___emplace_back_assume_capacity_T_473_0495b(this: *mut Self, __args: *mut _Tp)
    where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        let mut tx: vector__ConstructTransaction<_Tp, allocator<_Tp>, Self> = vector__ConstructTransaction::<
            _Tp,
            allocator<_Tp>,
            __Cr_vector_a38e9<_Tp, allocator<_Tp>>,
        >::__Cr_new_T_usize_f0ae5(this, 1);
        let _tx = rt::guard(&raw mut tx);
        allocator_traits::<allocator<_Tp>>::__Cr_construct_T_T_T_361_39e6f::<_Tp>(
            *__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
            tx.__pos_,
            *__args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___emplace_back_assume_capacity_T_473_4fa8d(this: *mut Self, __args: *const _Tp)
    where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        let mut tx = vector__ConstructTransaction::<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>::__Cr_new_T_usize_f0ae5(this, 1);
        let _tx = rt::guard(&raw mut tx);
        allocator_traits::<allocator<_Tp>>::__Cr_construct_T_T_T_361_17111::<allocator<_Tp>, _Tp>(
            *__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
            tx.__pos_,
            *__args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___emplace_back_assume_capacity_T_473_f8b19(this: *mut Self, __args: *mut _Tp)
    where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        let mut tx = vector__ConstructTransaction::<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>::__Cr_new_T_usize_f0ae5(this, 1);
        let _tx = rt::guard(&raw mut tx);
        allocator_traits::<allocator<_Tp>>::__Cr_construct_T_T_T_361_17111::<allocator<_Tp>, _Tp>(
            *__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
            tx.__pos_,
            *__args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___emplace_back_assume_capacity_T_473_cd45f(this: *mut Self, __args: *mut _Tp)
    where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        let mut tx = vector__ConstructTransaction::<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>::__Cr_new_T_usize_f0ae5(this, 1);
        let _tx = rt::guard(&raw mut tx);
        allocator_traits::<allocator<_Tp>>::__Cr_construct_T_T_T_361_5c3b5::<allocator<_Tp>, _Tp>(
            *__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
            tx.__pos_,
            __args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }

    #[inline]
    pub unsafe fn __Cr_pop_back_a6347(this: *mut Self) {
        rt::check!(!Self::empty(this), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:504: libc++ Hardening assertion !empty() failed: vector::pop_back called on an empty vector\n".as_ptr()));
        __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__change_size(&raw mut (*this).__layout_, -1);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_insert_T_T_d1c23(
        this: *mut Self,
        __position: __wrap_iter<*const _Tp>,
        __x: *const _Tp,
    ) -> __wrap_iter<*mut _Tp>
    where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
        __split_buffer__ConstructTransaction<_Tp, allocator<_Tp>, __Cr___split_buffer_03b59<_Tp>>: rt::Destroy,
        __Cr___split_buffer_03b59<_Tp>: rt::Destroy,
    {
        Self::__Cr_emplace_T_T_1147_10d0d(this, __position, __x)
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __Cr_insert_T_T_5fe75(
        this: *mut Self,
        __position: __wrap_iter<*const _Tp>,
        __x: *mut _Tp,
    ) -> __wrap_iter<*mut _Tp>
    where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
        __split_buffer__ConstructTransaction<_Tp, allocator<_Tp>, __Cr___split_buffer_03b59<_Tp>>: rt::Destroy,
        __Cr___split_buffer_03b59<_Tp>: rt::Destroy,
    {
        Self::__Cr_emplace_T_T_1147_072fd(this, __position, __x)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_insert_T_T_500a3(
        this: *mut Self,
        __position: __wrap_iter<*const _Tp>,
        __x: *mut _Tp,
    ) -> __wrap_iter<*mut _Tp>
    where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
        __split_buffer__ConstructTransaction<_Tp, allocator<_Tp>, __Cr___split_buffer_03b59<_Tp>>: rt::Destroy,
        __Cr___split_buffer_03b59<_Tp>: rt::Destroy,
    {
        Self::__Cr_emplace_T_T_1147_6154b(this, __position, __x)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_insert_T_T_T_542_8ec91(
        this: *mut Self,
        __position: __wrap_iter<*const _Tp>,
        __first: *const _Tp,
        __last: *const _Tp,
    ) -> __wrap_iter<*mut _Tp>
    where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
        __split_buffer__ConstructTransaction<_Tp, allocator<_Tp>, __Cr___split_buffer_03b59<_Tp>>: rt::Destroy,
        __Cr___split_buffer_03b59<_Tp>: rt::Destroy,
    {
        Self::__Cr___insert_with_size_T_T_T_isize_1240_bbc81(
            this,
            __position,
            __first,
            __last,
            __Cr_distance_T_T_73_8171f::<_Tp>(__first, __last),
        )
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_insert_T_T_T_542_c4e87(
        this: *mut Self,
        __position: __wrap_iter<*const _Tp>,
        __first: __wrap_iter<*mut _Tp>,
        __last: __wrap_iter<*mut _Tp>,
    ) -> __wrap_iter<*mut _Tp>
    where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
        __split_buffer__ConstructTransaction<_Tp, allocator<_Tp>, __Cr___split_buffer_03b59<_Tp>>: rt::Destroy,
        __Cr___split_buffer_03b59<_Tp>: rt::Destroy,
    {
        Self::__Cr___insert_with_size_T_T_T_isize_1240_50337(
            this,
            __position,
            __first,
            __last,
            __Cr_distance_T_T_73_d2a2d::<_Tp>(__first, __last),
        )
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_insert_T_T_T_542_3e311(
        this: *mut Self,
        __position: __wrap_iter<*const _Tp>,
        __first: __wrap_iter<*const _Tp>,
        __last: __wrap_iter<*const _Tp>,
    ) -> __wrap_iter<*mut _Tp>
    where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
        __split_buffer__ConstructTransaction<_Tp, allocator<_Tp>, __Cr___split_buffer_03b59<_Tp>>: rt::Destroy,
        __Cr___split_buffer_03b59<_Tp>: rt::Destroy,
    {
        Self::__Cr___insert_with_size_T_T_T_isize_1240_0192b(
            this,
            __position,
            __first,
            __last,
            __Cr_distance_T_T_73_c1179::<_Tp>(__first, __last),
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_clear_98a45<T: Copy>(this: *mut Self) {
        Self::__Cr___base_destruct_at_end_T_0c013::<T>(
            this,
            __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    ///  Allocate space for __n objects
    ///  throws length_error if __n > max_size()
    ///  throws (probably bad_alloc) if memory run out
    ///  Precondition:  begin() == nullptr
    ///  Precondition:  size() == 0
    ///  Precondition:  capacity() == 0
    ///  Precondition:  __n > 0
    ///  Postcondition:  capacity() >= __n
    ///  Postcondition:  size() == 0
    #[inline]
    pub unsafe fn __Cr___vallocate_usize_2350b(this: *mut Self, __n: usize) {
        if __n > Self::max_size(this) {
            Self::__Cr___throw_length_error_4a67f();
        }
        let allocation = __Cr___allocate_at_least_T_usize_45_d375d::<_Tp>(
            __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
            __n,
        );
        __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__set_layout(
            &raw mut (*this).__layout_,
            allocation.ptr,
            0,
            allocation.count,
        );
    }

    #[inline]
    pub unsafe fn __Cr___vallocate_usize_cbe09(this: *mut Self, __n: usize) {
        if __n > Self::max_size(this) {
            Self::__Cr___throw_length_error_4a67f();
        }
        let allocation = __Cr___allocate_at_least_T_usize_45_7b1e9::<_Tp>(
            __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
            __n,
        );
        __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__set_layout(
            &raw mut (*this).__layout_,
            allocation.ptr,
            0,
            allocation.count,
        );
    }

    #[inline]
    pub unsafe fn __Cr___vallocate_usize_eafc9(this: *mut Self, __n: usize) {
        if __n > Self::max_size(this) {
            Self::__Cr___throw_length_error_7a50d();
        }
        let allocation: __allocation_result<*mut _Tp> = __Cr___allocate_at_least_T_usize_45_a23df::<_Tp>(
            __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
            __n,
        );
        __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__set_layout(
            &raw mut (*this).__layout_,
            allocation.ptr,
            0,
            allocation.count,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___init_with_size_T_T_usize_630_d8241(
        this: *mut Self,
        __first: *const _Tp,
        __last: *const _Tp,
        __n: usize,
    ) where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        let mut guard = rt::room::<
            __exception_guard_noexceptions<
                vector___destroy_vector<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>,
            >,
        >();
        __Cr___make_exception_guard_T_135_366b1::<
            vector___destroy_vector<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>,
        >(
            &raw mut guard,
            vector___destroy_vector::<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_T_T_usize_919_71325(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<
            vector___destroy_vector<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>,
        >::__complete(&raw mut guard);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___init_with_size_T_T_usize_630_b8b89(
        this: *mut Self,
        __first: *const _Tp,
        __last: *const _Tp,
        __n: usize,
    ) where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        let mut guard = rt::room::<
            __exception_guard_noexceptions<
                vector___destroy_vector<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>,
            >,
        >();
        __Cr___make_exception_guard_T_135_366b1::<
            vector___destroy_vector<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>,
        >(
            &raw mut guard,
            vector___destroy_vector::<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_cbe09(this, __n);
            Self::__Cr___construct_at_end_T_T_usize_919_c9237(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<
            vector___destroy_vector<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>,
        >::__complete(&raw mut guard);
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __Cr___init_with_size_T_T_usize_630_f7223(
        this: *mut Self,
        __first: *const _Tp,
        __last: *const _Tp,
        __n: usize,
    ) where
        __exception_guard_exceptions<
            vector___destroy_vector<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>,
        >: rt::Destroy,
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        let mut guard = rt::room::<
            __exception_guard_exceptions<
                vector___destroy_vector<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>,
            >,
        >();
        __Cr___make_exception_guard_T_135_f6fbb::<
            vector___destroy_vector<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>,
        >(
            &raw mut guard,
            vector___destroy_vector::<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>::new(this),
        );
        let _guard = rt::guard(&raw mut guard);
        if __n > 0 {
            Self::__Cr___vallocate_usize_eafc9(this, __n);
            Self::__Cr___construct_at_end_T_T_usize_919_d5d21(this, __first, __last, __n);
        }
        __exception_guard_exceptions::<
            vector___destroy_vector<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>,
        >::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __Cr___init_with_size_T_T_usize_630_67289(
        this: *mut Self,
        __first: __hash_const_iterator<*mut __hash_node<_Tp, _Tp>>,
        __last: __hash_const_iterator<*mut __hash_node<_Tp, _Tp>>,
        __n: usize,
    ) where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        let mut guard = rt::room::<
            __exception_guard_noexceptions<
                vector___destroy_vector<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>,
            >,
        >();
        __Cr___make_exception_guard_T_135_366b1::<
            vector___destroy_vector<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>,
        >(
            &raw mut guard,
            vector___destroy_vector::<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_T_T_usize_919_61b69(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<
            vector___destroy_vector<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>,
        >::__complete(&raw mut guard);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___init_with_size_T_T_usize_630_4a00d(
        this: *mut Self,
        __first: __wrap_iter<*mut _Tp>,
        __last: __wrap_iter<*mut _Tp>,
        __n: usize,
    ) where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        let mut guard = rt::room::<
            __exception_guard_noexceptions<
                vector___destroy_vector<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>,
            >,
        >();
        __Cr___make_exception_guard_T_135_366b1::<
            vector___destroy_vector<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>,
        >(
            &raw mut guard,
            vector___destroy_vector::<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_T_T_usize_919_34147(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<
            vector___destroy_vector<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>,
        >::__complete(&raw mut guard);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr___init_with_size_T_T_usize_630_f9199(
        this: *mut Self,
        __first: __wrap_iter<*const _Tp>,
        __last: __wrap_iter<*const _Tp>,
        __n: usize,
    ) where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        let mut guard = rt::room::<
            __exception_guard_noexceptions<
                vector___destroy_vector<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>,
            >,
        >();
        __Cr___make_exception_guard_T_135_366b1::<
            vector___destroy_vector<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>,
        >(
            &raw mut guard,
            vector___destroy_vector::<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_T_T_usize_919_fdf25(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<
            vector___destroy_vector<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>,
        >::__complete(&raw mut guard);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___init_with_size_T_T_usize_630_1cd0f<const N: usize>(
        this: *mut Self,
        __first: *const _Tp,
        __last: *const _Tp,
        __n: usize,
    ) where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        let mut guard = rt::room::<
            __exception_guard_noexceptions<
                vector___destroy_vector<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>,
            >,
        >();
        __Cr___make_exception_guard_T_135_366b1::<
            vector___destroy_vector<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>,
        >(
            &raw mut guard,
            vector___destroy_vector::<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_T_T_usize_919_92e59::<N>(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<
            vector___destroy_vector<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>,
        >::__complete(&raw mut guard);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___init_with_size_T_T_usize_630_264e1(
        this: *mut Self,
        __first: *const _Tp,
        __last: *const _Tp,
        __n: usize,
    ) where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        let mut guard = rt::room::<
            __exception_guard_noexceptions<
                vector___destroy_vector<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>,
            >,
        >();
        __Cr___make_exception_guard_T_135_366b1::<
            vector___destroy_vector<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>,
        >(
            &raw mut guard,
            vector___destroy_vector::<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_T_T_usize_919_f81b1(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<
            vector___destroy_vector<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>,
        >::__complete(&raw mut guard);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___init_with_size_T_T_usize_630_addb3(
        this: *mut Self,
        __first: *const _Tp,
        __last: *const _Tp,
        __n: usize,
    ) where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        let mut guard = rt::room::<
            __exception_guard_noexceptions<
                vector___destroy_vector<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>,
            >,
        >();
        __Cr___make_exception_guard_T_135_366b1::<
            vector___destroy_vector<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>,
        >(
            &raw mut guard,
            vector___destroy_vector::<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_T_T_usize_919_c6e63(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<
            vector___destroy_vector<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>,
        >::__complete(&raw mut guard);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___init_with_size_T_T_usize_630_cf7fd(
        this: *mut Self,
        __first: __wrap_iter<*const _Tp>,
        __last: __wrap_iter<*const _Tp>,
        __n: usize,
    ) where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        let mut guard = rt::room::<
            __exception_guard_noexceptions<
                vector___destroy_vector<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>,
            >,
        >();
        __Cr___make_exception_guard_T_135_366b1::<
            vector___destroy_vector<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>,
        >(
            &raw mut guard,
            vector___destroy_vector::<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_cbe09(this, __n);
            Self::__Cr___construct_at_end_T_T_usize_919_bb8c9(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<
            vector___destroy_vector<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>,
        >::__complete(&raw mut guard);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr___init_with_size_iterator_iterator_usize_630_99a6f(
        this: *mut Self,
        __first: container_internal_raw_hash_set_iterator_4711d<FlatHashSetPolicy<_Tp>, _Tp>,
        __last: container_internal_raw_hash_set_iterator_4711d<FlatHashSetPolicy<_Tp>, _Tp>,
        __n: usize,
    ) where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        let mut guard = rt::room::<
            __exception_guard_noexceptions<
                vector___destroy_vector<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>,
            >,
        >();
        __Cr___make_exception_guard_T_135_366b1::<
            vector___destroy_vector<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>,
        >(
            &raw mut guard,
            vector___destroy_vector::<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_iterator_iterator_usize_919_ffdbd(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<
            vector___destroy_vector<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>,
        >::__complete(&raw mut guard);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___init_with_size_T_T_usize_630_8c809(
        this: *mut Self,
        __first: *mut _Tp,
        __last: *mut _Tp,
        __n: usize,
    ) where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        let mut guard = rt::room::<
            __exception_guard_noexceptions<
                vector___destroy_vector<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>,
            >,
        >();
        __Cr___make_exception_guard_T_135_366b1::<
            vector___destroy_vector<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>,
        >(
            &raw mut guard,
            vector___destroy_vector::<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_T_T_usize_919_4775b(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<
            vector___destroy_vector<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>,
        >::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __Cr___insert_assign_n_unchecked_T_isize_T_677_addc5(
        this: *mut Self,
        __first: *const _Tp,
        __n: isize,
        __position: *mut _Tp,
    ) {
        __Cr___copy_n_T_isize_T_35_a363f::<_Tp>(__first, __n, __position);
    }

    #[inline]
    pub unsafe fn __Cr___insert_assign_n_unchecked_T_isize_T_677_0b1c7(
        this: *mut Self,
        __first: __wrap_iter<*mut _Tp>,
        __n: isize,
        __position: *mut _Tp,
    ) {
        __Cr___copy_n_T_isize_T_35_135c9::<_Tp>(__first, __n, __position);
    }

    #[inline]
    pub unsafe fn __Cr___insert_assign_n_unchecked_T_isize_T_677_05a45(
        this: *mut Self,
        __first: __wrap_iter<*const _Tp>,
        __n: isize,
        __position: *mut _Tp,
    ) {
        __Cr___copy_n_T_isize_T_35_39715::<_Tp>(__first, __n, __position);
    }

    #[inline]
    pub unsafe fn __make_iter(this: *mut Self, __p: *mut _Tp) -> __wrap_iter<*mut _Tp> {
        __wrap_iter::<*mut _Tp>::new_T(__p)
    }

    #[inline]
    pub unsafe fn __make_iter_const(this: *const Self, __p: *const _Tp) -> __wrap_iter<*const _Tp> {
        __wrap_iter::<*const _Tp>::new_T(__p)
    }

    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut _Tp) {
        Self::__Cr___base_destruct_at_end_T_69039(this, __new_last);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr___base_destruct_at_end_T_0c013<T: Copy>(this: *mut Self, __new_last: *mut _Tp) {
        let mut soon_to_be_end =
            __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<_Tp>>::__Cr_destroy_T_T_372_58823::<T>(
                *__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__set_bound_using_pointer(
            &raw mut (*this).__layout_,
            __new_last,
        );
    }

    #[inline]
    pub unsafe fn __move_assign_alloc(this: *mut Self, __c: *mut Self) {
        Self::__move_assign_alloc_true_type(this, __c, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __Cr___throw_length_error_7a50d() -> ! {
        {
            __Cr___throw_length_error_i8_ptr_f58eb(c"vector".as_ptr());
            return rt::nothing();
        }
    }

    #[inline]
    pub unsafe fn __Cr___throw_out_of_range_e606f() -> ! { __Cr___throw_out_of_range_i8_ptr_e8486(c"vector".as_ptr()) }

    #[inline]
    pub unsafe fn __Cr___throw_out_of_range_5203b() -> ! {
        {
            __Cr___throw_out_of_range_i8_ptr_10fbe(c"vector".as_ptr());
            return rt::nothing();
        }
    }

    #[inline]
    pub unsafe fn __move_assign_alloc_true_type(this: *mut Self, __c: *mut Self, p2: integral_constant<bool>) {}

    #[inline]
    pub unsafe fn __add_alignment_assumption<_Ptr: Copy>(__p: _Ptr) -> _Ptr { __p }

    #[inline]
    pub unsafe fn __Cr___vdeallocate_7c13d(this: *mut Self) {
        if !__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr(&raw mut (*this).__layout_).is_null() {
            Self::__Cr_clear_b473f(this);
            allocator_traits::<allocator<_Tp>>::__Cr_deallocate_T_T_usize_3a201(
                __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
                __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr(&raw mut (*this).__layout_),
                Self::capacity(this),
            );
            __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__reset_without_allocator(&raw mut (*this).__layout_);
        }
    }

    #[inline]
    pub unsafe fn __Cr___vdeallocate_f44c3(this: *mut Self) {
        if !__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr(&raw mut (*this).__layout_).is_null() {
            Self::__Cr_clear_b473f(this);
            allocator_traits::<allocator<_Tp>>::__Cr_deallocate_T_T_usize_80f13(
                __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
                __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr(&raw mut (*this).__layout_),
                Self::capacity(this),
            );
            __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__reset_without_allocator(&raw mut (*this).__layout_);
        }
    }

    ///  Precondition:  __new_size > capacity()
    #[inline]
    pub unsafe fn __Cr___recommend_usize_const_c7cfd(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__Cr___throw_length_error_4a67f();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        (2 * cap).max(__new_size)
    }

    #[inline]
    pub unsafe fn __Cr___recommend_usize_const_5b00f(this: *const Self, __new_size: usize) -> usize {
        let ms: usize = Self::max_size(this);
        if __new_size > ms {
            Self::__Cr___throw_length_error_7a50d();
        }
        let cap: usize = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        (2 * cap).max(__new_size)
    }

    ///  Copy constructs __n objects starting at __layout_.__end_ptr() from __x
    ///  throws if construction throws
    ///  Precondition:  __n > 0
    ///  Precondition:  size() + __n <= capacity()
    ///  Postcondition:  size() == old size() + __n
    ///  Postcondition:  [i] == __x for all i in [size() - __n, __n)
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_T_68623(this: *mut Self, __n: usize, __x: *const _Tp)
    where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        let mut tx = vector__ConstructTransaction::<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const _Tp != new_end {
            allocator_traits::<allocator<_Tp>>::__Cr_construct_T_T_T_361_6f243::<allocator<_Tp>, _Tp>(
                *__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
                pos,
                __x,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_T_8a4e3(this: *mut Self, __n: usize, __x: *const _Tp)
    where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        let mut tx = vector__ConstructTransaction::<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const _Tp != new_end {
            allocator_traits::<allocator<_Tp>>::__Cr_construct_T_T_T_361_17111::<allocator<_Tp>, _Tp>(
                *__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
                pos,
                *__x,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___construct_at_end_T_T_usize_919_71325(
        this: *mut Self,
        __first: *const _Tp,
        __last: *const _Tp,
        __n: usize,
    ) where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        let mut tx = vector__ConstructTransaction::<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __Cr___uninitialized_allocator_copy_T_T_T_T_370_4c5fd::<_Tp>(
            *__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___construct_at_end_T_T_usize_919_c9237(
        this: *mut Self,
        __first: *const _Tp,
        __last: *const _Tp,
        __n: usize,
    ) where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        let mut tx = vector__ConstructTransaction::<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __Cr___uninitialized_allocator_copy_T_T_T_T_370_435e3::<_Tp>(
            *__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___construct_at_end_T_T_usize_919_c6e63(
        this: *mut Self,
        __first: *const _Tp,
        __last: *const _Tp,
        __n: usize,
    ) where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        let mut tx = vector__ConstructTransaction::<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __Cr___uninitialized_allocator_copy_T_T_T_T_370_39eed::<_Tp>(
            __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __Cr___construct_at_end_T_T_usize_919_d5d21(
        this: *mut Self,
        __first: *const _Tp,
        __last: *const _Tp,
        __n: usize,
    ) where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        let mut tx: vector__ConstructTransaction<_Tp, allocator<_Tp>, Self> = vector__ConstructTransaction::<
            _Tp,
            allocator<_Tp>,
            __Cr_vector_a38e9<_Tp, allocator<_Tp>>,
        >::__Cr_new_T_usize_f0ae5(
            this, __n
        );
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __Cr___uninitialized_allocator_copy_T_T_T_T_370_02f2f::<_Tp>(
            *__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_at_end_T_T_usize_919_61b69(
        this: *mut Self,
        __first: __hash_const_iterator<*mut __hash_node<_Tp, _Tp>>,
        __last: __hash_const_iterator<*mut __hash_node<_Tp, _Tp>>,
        __n: usize,
    ) where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        let mut tx = vector__ConstructTransaction::<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __Cr___uninitialized_allocator_copy_T_T_T_T_370_58785::<_Tp>(
            __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___construct_at_end_T_T_usize_919_34147(
        this: *mut Self,
        __first: __wrap_iter<*mut _Tp>,
        __last: __wrap_iter<*mut _Tp>,
        __n: usize,
    ) where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        let mut tx = vector__ConstructTransaction::<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __Cr___uninitialized_allocator_copy_T_T_T_T_370_ca7af::<_Tp>(
            *__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___construct_at_end_T_T_usize_919_4775b(
        this: *mut Self,
        __first: *mut _Tp,
        __last: *mut _Tp,
        __n: usize,
    ) where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        let mut tx = vector__ConstructTransaction::<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __Cr___uninitialized_allocator_copy_T_T_T_T_370_19faf::<_Tp>(
            *__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___construct_at_end_T_T_usize_919_fdf25(
        this: *mut Self,
        __first: __wrap_iter<*const _Tp>,
        __last: __wrap_iter<*const _Tp>,
        __n: usize,
    ) where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        let mut tx = vector__ConstructTransaction::<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __Cr___uninitialized_allocator_copy_T_T_T_T_370_ec447::<_Tp>(
            *__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___construct_at_end_T_T_usize_919_92e59<const N: usize>(
        this: *mut Self,
        __first: *const _Tp,
        __last: *const _Tp,
        __n: usize,
    ) where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        let mut tx = vector__ConstructTransaction::<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __Cr___uninitialized_allocator_copy_T_T_T_T_370_eca37::<_Tp, N>(
            *__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___construct_at_end_T_T_usize_919_f81b1(
        this: *mut Self,
        __first: *const _Tp,
        __last: *const _Tp,
        __n: usize,
    ) where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        let mut tx = vector__ConstructTransaction::<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __Cr___uninitialized_allocator_copy_T_T_T_T_370_652e5::<_Tp>(
            __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr___construct_at_end_iterator_iterator_usize_919_ffdbd(
        this: *mut Self,
        __first: container_internal_raw_hash_set_iterator_4711d<FlatHashSetPolicy<_Tp>, _Tp>,
        __last: container_internal_raw_hash_set_iterator_4711d<FlatHashSetPolicy<_Tp>, _Tp>,
        __n: usize,
    ) where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        let mut tx = vector__ConstructTransaction::<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __Cr___uninitialized_allocator_copy_T_iterator_iterator_T_370_4426f::<_Tp>(
            __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___construct_at_end_T_T_usize_919_bb8c9(
        this: *mut Self,
        __first: __wrap_iter<*const _Tp>,
        __last: __wrap_iter<*const _Tp>,
        __n: usize,
    ) where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        let mut tx = vector__ConstructTransaction::<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __Cr___uninitialized_allocator_copy_T_T_T_T_370_08dd9::<_Tp>(
            *__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_new_T_8c437(__x: *mut Self) -> Self {
        Self {
            __layout_: __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__Cr_new_T_8d9bd(&raw mut (*__x).__layout_),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr___move_assign_T_true_type_a8407(this: *mut Self, __c: *mut Self, p2: integral_constant<bool>) {
        Self::__Cr___vdeallocate_7c13d(this);
        Self::__move_assign_alloc(this, __c); // this can throw
        __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__move_assign_without_allocator(
            &raw mut (*this).__layout_,
            &raw mut (*__c).__layout_,
        );
    }

    #[inline]
    pub unsafe fn __Cr___move_assign_T_true_type_1e409(this: *mut Self, __c: *mut Self, p2: integral_constant<bool>) {
        Self::__Cr___vdeallocate_f44c3(this);
        Self::__move_assign_alloc(this, __c); // this can throw
        __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__move_assign_without_allocator(
            &raw mut (*this).__layout_,
            &raw mut (*__c).__layout_,
        );
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __Cr_op_assign_T_9e5ab(this: *mut Self, __x: *const Self) -> *mut Self
    where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        if this as *const Self != __x {
            Self::__Cr_assign_T_T_319_acd61(
                this,
                __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr_const(&raw const (*__x).__layout_),
                __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__end_ptr_const(&raw const (*__x).__layout_),
            );
        }
        this
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_op_assign_T_d372b(this: *mut Self, __x: *const Self) -> *mut Self
    where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        if this as *const Self != __x {
            Self::__Cr_assign_T_T_319_c2439(
                this,
                __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr_const(&raw const (*__x).__layout_),
                __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__end_ptr_const(&raw const (*__x).__layout_),
            );
        }
        this
    }

    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn __Cr_op_assign_T_863ff<const N: usize>(this: *mut Self, __x: *const Self) -> *mut Self
    where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        if this as *const Self != __x {
            Self::__Cr_assign_T_T_319_6b069::<N>(
                this,
                __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr_const(&raw const (*__x).__layout_),
                __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__end_ptr_const(&raw const (*__x).__layout_),
            );
        }
        this
    }

    // The `_Iterator` in `*_with_size` functions can be input-only only if called from `*_range` (since C++23).
    // Otherwise, `_Iterator` is a forward iterator.

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __Cr___assign_with_size_T_T_isize_994_a0e75(
        this: *mut Self,
        __first: *const _Tp,
        __last: *const _Tp,
        __n: isize,
    ) where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        let new_size = __n as usize;
        if new_size <= Self::capacity(this) {
            let size: usize = Self::size(this);
            if new_size > size {
                let mid = __Cr___copy_n_T_isize_T_35_d0743::<_Tp>(
                    __first,
                    size as isize,
                    __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr(&raw mut (*this).__layout_),
                )
                .__in_;
                Self::__Cr___construct_at_end_T_T_usize_919_d5d21(this, mid, __last, new_size.wrapping_sub(size));
            } else {
                let m = __Cr___copy_T_T_T_122_79495::<_Tp>(
                    __first,
                    __last,
                    __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr(&raw mut (*this).__layout_),
                )
                .__out_;
                Self::__destruct_at_end(this, m);
            }
        } else {
            Self::__Cr___vdeallocate_f44c3(this);
            Self::__Cr___vallocate_usize_eafc9(this, Self::__Cr___recommend_usize_const_5b00f(this, new_size));
            Self::__Cr___construct_at_end_T_T_usize_919_d5d21(this, __first, __last, new_size);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___assign_with_size_T_T_isize_994_143b9(
        this: *mut Self,
        __first: *const _Tp,
        __last: *const _Tp,
        __n: isize,
    ) where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        let new_size = __n as usize;
        if new_size <= Self::capacity(this) {
            let size = Self::size(this);
            if new_size > size {
                let mid = __Cr___copy_n_T_isize_T_35_a363f::<_Tp>(
                    __first,
                    size as isize,
                    __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr(&raw mut (*this).__layout_),
                )
                .__in_;
                Self::__Cr___construct_at_end_T_T_usize_919_71325(this, mid, __last, new_size.wrapping_sub(size));
            } else {
                let m = __Cr___copy_T_T_T_122_18303::<_Tp>(
                    __first,
                    __last,
                    __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr(&raw mut (*this).__layout_),
                )
                .__out_;
                Self::__destruct_at_end(this, m);
            }
        } else {
            Self::__Cr___vdeallocate_7c13d(this);
            Self::__Cr___vallocate_usize_2350b(this, Self::__Cr___recommend_usize_const_c7cfd(this, new_size));
            Self::__Cr___construct_at_end_T_T_usize_919_71325(this, __first, __last, new_size);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___assign_with_size_T_T_isize_994_bf101(
        this: *mut Self,
        __first: *mut _Tp,
        __last: *mut _Tp,
        __n: isize,
    ) where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        let new_size = __n as usize;
        if new_size <= Self::capacity(this) {
            let size = Self::size(this);
            if new_size > size {
                let mid = __Cr___copy_n_T_isize_T_35_9bd7d::<_Tp>(
                    __first,
                    size as isize,
                    __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr(&raw mut (*this).__layout_),
                )
                .__in_;
                Self::__Cr___construct_at_end_T_T_usize_919_4775b(this, mid, __last, new_size.wrapping_sub(size));
            } else {
                let m = __Cr___copy_T_T_T_122_a923d::<_Tp>(
                    __first,
                    __last,
                    __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr(&raw mut (*this).__layout_),
                )
                .__out_;
                Self::__destruct_at_end(this, m);
            }
        } else {
            Self::__Cr___vdeallocate_7c13d(this);
            Self::__Cr___vallocate_usize_2350b(this, Self::__Cr___recommend_usize_const_c7cfd(this, new_size));
            Self::__Cr___construct_at_end_T_T_usize_919_4775b(this, __first, __last, new_size);
        }
    }

    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn __Cr___assign_with_size_T_T_isize_994_ef21b<const N: usize>(
        this: *mut Self,
        __first: *const _Tp,
        __last: *const _Tp,
        __n: isize,
    ) where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        let new_size = __n as usize;
        if new_size <= Self::capacity(this) {
            let size = Self::size(this);
            if new_size > size {
                let mid = __Cr___copy_n_T_isize_T_35_add29::<_Tp, N>(
                    __first,
                    size as isize,
                    __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr(&raw mut (*this).__layout_),
                )
                .__in_;
                Self::__Cr___construct_at_end_T_T_usize_919_92e59::<N>(this, mid, __last, new_size.wrapping_sub(size));
            } else {
                let m = __Cr___copy_T_T_T_122_99031::<_Tp, N>(
                    __first,
                    __last,
                    __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr(&raw mut (*this).__layout_),
                )
                .__out_;
                Self::__destruct_at_end(this, m);
            }
        } else {
            Self::__Cr___vdeallocate_7c13d(this);
            Self::__Cr___vallocate_usize_2350b(this, Self::__Cr___recommend_usize_const_c7cfd(this, new_size));
            Self::__Cr___construct_at_end_T_T_usize_919_92e59::<N>(this, __first, __last, new_size);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___assign_with_size_T_T_isize_994_04701(
        this: *mut Self,
        __first: __wrap_iter<*const _Tp>,
        __last: __wrap_iter<*const _Tp>,
        __n: isize,
    ) where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        let new_size = __n as usize;
        if new_size <= Self::capacity(this) {
            let size = Self::size(this);
            if new_size > size {
                let mid = __Cr___copy_n_T_isize_T_35_39715::<_Tp>(
                    __first,
                    size as isize,
                    __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr(&raw mut (*this).__layout_),
                )
                .__in_;
                Self::__Cr___construct_at_end_T_T_usize_919_fdf25(this, mid, __last, new_size.wrapping_sub(size));
            } else {
                let m = __Cr___copy_T_T_T_122_f8cc5::<_Tp>(
                    __first,
                    __last,
                    __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr(&raw mut (*this).__layout_),
                )
                .__out_;
                Self::__destruct_at_end(this, m);
            }
        } else {
            Self::__Cr___vdeallocate_7c13d(this);
            Self::__Cr___vallocate_usize_2350b(this, Self::__Cr___recommend_usize_const_c7cfd(this, new_size));
            Self::__Cr___construct_at_end_T_T_usize_919_fdf25(this, __first, __last, new_size);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_assign_usize_T_28f95(this: *mut Self, __n: usize, __u: *const _Tp)
    where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        if __n <= Self::capacity(this) {
            let s = Self::size(this);
            fill_n_T_usize_T_67::<_Tp>(
                __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr(&raw mut (*this).__layout_),
                __n.min(s),
                __u,
            );
            if __n > s {
                Self::__Cr___construct_at_end_usize_T_8a4e3(this, __n.wrapping_sub(s), __u);
            } else {
                Self::__destruct_at_end(
                    this,
                    __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr(&raw mut (*this).__layout_).add(__n),
                );
            }
        } else {
            Self::__Cr___vdeallocate_7c13d(this);
            Self::__Cr___vallocate_usize_cbe09(this, Self::__Cr___recommend_usize_const_c7cfd(this, __n));
            Self::__Cr___construct_at_end_usize_T_8a4e3(this, __n, __u);
        }
    }

    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn __Cr_assign_usize_T_9111d(this: *mut Self, __n: usize, __u: *const _Tp)
    where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        if __n <= Self::capacity(this) {
            let s = Self::size(this);
            fill_n_T_usize_T_67::<_Tp>(
                __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr(&raw mut (*this).__layout_),
                __n.min(s),
                __u,
            );
            if __n > s {
                Self::__Cr___construct_at_end_usize_T_8a4e3(this, __n.wrapping_sub(s), __u);
            } else {
                Self::__destruct_at_end(
                    this,
                    __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr(&raw mut (*this).__layout_).add(__n),
                );
            }
        } else {
            Self::__Cr___vdeallocate_7c13d(this);
            Self::__Cr___vallocate_usize_2350b(this, Self::__Cr___recommend_usize_const_c7cfd(this, __n));
            Self::__Cr___construct_at_end_usize_T_8a4e3(this, __n, __u);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_reserve_usize_4df19(this: *mut Self, __n: usize)
    where
        __Cr___split_buffer_03b59<_Tp>: rt::Destroy,
    {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __Cr___split_buffer_03b59<_Tp>);
            __Cr___split_buffer_03b59::<_Tp>::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<_Tp>>(
                &raw mut (*this).__layout_,
                v,
            );
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_reserve_usize_eb3ed(this: *mut Self, __n: usize)
    where
        __Cr___split_buffer_03b59<_Tp>: rt::Destroy,
    {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __Cr___split_buffer_03b59<_Tp>);
            __Cr___split_buffer_03b59::<_Tp>::__Cr_ctor_usize_usize_T_7c5bb(
                v,
                __n,
                Self::size(this),
                *__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__Cr___relocate_T_9f4ef::<__Cr___split_buffer_03b59<_Tp>>(
                &raw mut (*this).__layout_,
                v,
            );
        }
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __Cr_reserve_usize_8c2bb(this: *mut Self, __n: usize)
    where
        __Cr___split_buffer_03b59<_Tp>: rt::Destroy,
    {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_7a50d();
            }
            rt::local!(v, __Cr___split_buffer_03b59<_Tp>);
            __Cr___split_buffer_03b59::<_Tp>::__Cr_ctor_usize_usize_T_95699(
                v,
                __n,
                Self::size(this),
                *__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<_Tp>>(
                &raw mut (*this).__layout_,
                v,
            );
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn shrink_to_fit(this: *mut Self)
    where
        __Cr___split_buffer_03b59<_Tp>: rt::Destroy,
    {
        if Self::capacity(this) > Self::size(this) {
            rt::local!(v, __Cr___split_buffer_03b59<_Tp>);
            __Cr___split_buffer_03b59::<_Tp>::__Cr_ctor_usize_usize_T_32af3(
                v,
                Self::size(this),
                Self::size(this),
                *__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            // The Standard mandates shrink_to_fit() does not increase the capacity.
            // With equal capacity keep the existing buffer. This avoids extra work
            // due to swapping the elements.
            if __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::capacity(
                v as *const __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<_Tp>, _Tp>,
            ) < Self::capacity(this)
            {
                __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__Cr___relocate_T_1d32f::<
                    __Cr___split_buffer_03b59<_Tp>,
                >(&raw mut (*this).__layout_, v);
            }
        }
    }

    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_T_1060_3f125(this: *mut Self, __args: _Tp) -> *mut _Tp
    where
        __Cr___split_buffer_03b59<_Tp>: rt::Destroy,
    {
        rt::local!(v, __Cr___split_buffer_03b59<_Tp>);
        __Cr___split_buffer_03b59::<_Tp>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::end(
            v as *mut __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<_Tp>, _Tp>,
        );
        allocator_traits::<allocator<_Tp>>::__Cr_construct_T_T_T_361_17111::<allocator<_Tp>, _Tp>(
            *__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__set_sentinel(
            v as *mut __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<_Tp>, _Tp>,
            end,
        );
        __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<_Tp>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_T_1060_daf45(this: *mut Self, __args: *mut _Tp) -> *mut _Tp
    where
        __Cr___split_buffer_03b59<_Tp>: rt::Destroy,
    {
        rt::local!(v, __Cr___split_buffer_03b59<_Tp>);
        __Cr___split_buffer_03b59::<_Tp>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::end(
            v as *mut __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<_Tp>, _Tp>,
        );
        allocator_traits::<allocator<_Tp>>::__Cr_construct_T_T_T_361_5c3b5::<allocator<_Tp>, _Tp>(
            *__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__set_sentinel(
            v as *mut __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<_Tp>, _Tp>,
            end,
        );
        __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<_Tp>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_T_1060_9fbb9(this: *mut Self, __args: _Tp) -> *mut _Tp
    where
        __Cr___split_buffer_03b59<_Tp>: rt::Destroy,
    {
        rt::local!(v, __Cr___split_buffer_03b59<_Tp>);
        __Cr___split_buffer_03b59::<_Tp>::__Cr_ctor_usize_usize_T_7c5bb(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::end(
            v as *mut __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<_Tp>, _Tp>,
        );
        allocator_traits::<allocator<_Tp>>::__Cr_construct_T_T_T_361_17111::<allocator<_Tp>, _Tp>(
            *__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__set_sentinel(
            v as *mut __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<_Tp>, _Tp>,
            end,
        );
        __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__Cr___relocate_T_9f4ef::<__Cr___split_buffer_03b59<_Tp>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[cfg(feature = "torque_base")]
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_T_1060_a932f(this: *mut Self, __args: _Tp) -> *mut _Tp
    where
        __Cr___split_buffer_03b59<_Tp>: rt::Destroy,
    {
        rt::local!(v, __Cr___split_buffer_03b59<_Tp>);
        __Cr___split_buffer_03b59::<_Tp>::__Cr_ctor_usize_usize_T_95699(
            v,
            Self::__Cr___recommend_usize_const_5b00f(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut _Tp = __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::end(
            v as *mut __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<_Tp>, _Tp>,
        );
        allocator_traits::<allocator<_Tp>>::__Cr_construct_T_T_T_361_39e6f::<_Tp>(
            *__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__set_sentinel(
            v as *mut __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<_Tp>, _Tp>,
            end,
        );
        __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<_Tp>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_T_1060_9e99d(this: *mut Self, __args: *const _Tp) -> *mut _Tp
    where
        __Cr___split_buffer_03b59<_Tp>: rt::Destroy,
    {
        rt::local!(v, __Cr___split_buffer_03b59<_Tp>);
        __Cr___split_buffer_03b59::<_Tp>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::end(
            v as *mut __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<_Tp>, _Tp>,
        );
        allocator_traits::<allocator<_Tp>>::__Cr_construct_T_T_T_361_6f243::<allocator<_Tp>, _Tp>(
            *__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__set_sentinel(
            v as *mut __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<_Tp>, _Tp>,
            end,
        );
        __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<_Tp>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[cfg(feature = "torque_base")]
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_T_1060_b5f8f(this: *mut Self, __args: *mut _Tp) -> *mut _Tp
    where
        __Cr___split_buffer_03b59<_Tp>: rt::Destroy,
    {
        rt::local!(v, __Cr___split_buffer_03b59<_Tp>);
        __Cr___split_buffer_03b59::<_Tp>::__Cr_ctor_usize_usize_T_95699(
            v,
            Self::__Cr___recommend_usize_const_5b00f(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut _Tp = __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::end(
            v as *mut __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<_Tp>, _Tp>,
        );
        allocator_traits::<allocator<_Tp>>::__Cr_construct_T_T_T_361_1df41::<allocator<_Tp>, _Tp>(
            *__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<_Tp>, _Tp>::__set_sentinel(
            v as *mut __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<_Tp>, _Tp>,
            end,
        );
        __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<_Tp>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_emplace_back_T_1091_2584d(this: *mut Self, __args: _Tp) -> *mut _Tp
    where
        __Cr___split_buffer_03b59<_Tp>: rt::Destroy,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<_Tp>>::__Cr_construct_T_T_T_361_17111::<allocator<_Tp>, _Tp>(
                *__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
                __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_T_1060_3f125(this, __args);
        }
        __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_emplace_back_T_1091_6fb65(this: *mut Self, __args: *mut _Tp) -> *mut _Tp
    where
        __Cr___split_buffer_03b59<_Tp>: rt::Destroy,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<_Tp>>::__Cr_construct_T_T_T_361_5c3b5::<allocator<_Tp>, _Tp>(
                *__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
                __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_T_1060_daf45(this, __args);
        }
        __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_emplace_back_T_1091_d0c91(this: *mut Self, __args: _Tp) -> *mut _Tp
    where
        __Cr___split_buffer_03b59<_Tp>: rt::Destroy,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<_Tp>>::__Cr_construct_T_T_T_361_17111::<allocator<_Tp>, _Tp>(
                *__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
                __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_T_1060_9fbb9(this, __args);
        }
        __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __Cr_emplace_back_T_1091_dd895(this: *mut Self, __args: _Tp) -> *mut _Tp
    where
        __Cr___split_buffer_03b59<_Tp>: rt::Destroy,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<_Tp>>::__Cr_construct_T_T_T_361_39e6f::<_Tp>(
                *__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
                __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_T_1060_a932f(this, __args);
        }
        __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_emplace_back_T_1091_22289(this: *mut Self, __args: *const _Tp) -> *mut _Tp
    where
        __Cr___split_buffer_03b59<_Tp>: rt::Destroy,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<_Tp>>::__Cr_construct_T_T_T_361_6f243::<allocator<_Tp>, _Tp>(
                *__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
                __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_T_1060_9e99d(this, __args);
        }
        __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __Cr_emplace_back_T_1091_1833f(this: *mut Self, __args: *mut _Tp) -> *mut _Tp
    where
        __Cr___split_buffer_03b59<_Tp>: rt::Destroy,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<_Tp>>::__Cr_construct_T_T_T_361_1df41::<allocator<_Tp>, _Tp>(
                *__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
                __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_T_1060_b5f8f(this, __args);
        }
        __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn __Cr_erase_T_95407(this: *mut Self, __position: __wrap_iter<*const _Tp>) -> __wrap_iter<*mut _Tp> {
        rt::check!(!op_eq_194::<_Tp>(__position, Self::end(this)), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:1104: libc++ Hardening assertion __position != end() failed: vector::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let ps = __Cr_op_sub_T_T_218_d2053::<_Tp>(__position, Self::cbegin(this));
        let p = __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr(&raw mut (*this).__layout_).offset(ps);
        Self::__destruct_at_end(
            this,
            __Cr_move__T_T_T_118_aa873::<_Tp>(
                p.add(1),
                __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__end_ptr(&raw mut (*this).__layout_),
                p,
            ),
        );
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn __Cr_erase_T_T_dadc1(
        this: *mut Self,
        __first: __wrap_iter<*const _Tp>,
        __last: __wrap_iter<*const _Tp>,
    ) -> __wrap_iter<*mut _Tp> {
        rt::check!(__Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143(__Cr_op_cmp_T_T_200_6820b::<_Tp>(__first, __last), _CmpUnspecifiedParam { _empty: 0 }), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:1114: libc++ Hardening assertion __first <= __last failed: vector::erase(first, last) called with invalid range\n".as_ptr()));
        let p = __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr(&raw mut (*this).__layout_)
            .offset(__Cr_op_sub_T_T_218_e6543::<_Tp>(__first, Self::begin(this)));
        if !__Cr_op_eq_T_T_1f82b::<_Tp>(__first, __last) {
            Self::__destruct_at_end(
                this,
                __Cr_move__T_T_T_118_aa873::<_Tp>(
                    p.offset(__Cr_op_sub_T_T_218_d2053::<_Tp>(__last, __first)),
                    __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__end_ptr(&raw mut (*this).__layout_),
                    p,
                ),
            );
        }
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn __Cr_erase_T_T_6f3bd<const N: usize>(
        this: *mut Self,
        __first: __wrap_iter<*const _Tp>,
        __last: __wrap_iter<*const _Tp>,
    ) -> __wrap_iter<*mut _Tp> {
        rt::check!(__Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143(__Cr_op_cmp_T_T_200_6820b::<_Tp>(__first, __last), _CmpUnspecifiedParam { _empty: 0 }), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:1114: libc++ Hardening assertion __first <= __last failed: vector::erase(first, last) called with invalid range\n".as_ptr()));
        let p = __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr(&raw mut (*this).__layout_)
            .offset(__Cr_op_sub_T_T_218_e6543::<_Tp>(__first, Self::begin(this)));
        if !__Cr_op_eq_T_T_1f82b::<_Tp>(__first, __last) {
            Self::__destruct_at_end(
                this,
                __Cr_move__T_T_T_118_e2d17::<_Tp, N>(
                    p.offset(__Cr_op_sub_T_T_218_d2053::<_Tp>(__last, __first)),
                    __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__end_ptr(&raw mut (*this).__layout_),
                    p,
                ),
            );
        }
        Self::__make_iter(this, p)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___move_range_T_T_T_0aa4f(this: *mut Self, __from_s: *mut _Tp, __from_e: *mut _Tp, __to: *mut _Tp)
    where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        let old_last = __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__end_ptr(&raw mut (*this).__layout_);
        let n: isize = rt::ptr_diff(old_last, __to);
        {
            let mut i = __from_s.offset(n);
            let mut tx = vector__ConstructTransaction::<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>::__Cr_new_T_usize_f0ae5(this, rt::ptr_diff(__from_e, i) as usize);
            let _tx = rt::guard(&raw mut tx);
            let mut pos = tx.__pos_;
            while i < __from_e {
                allocator_traits::<allocator<_Tp>>::__Cr_construct_T_T_T_361_17111::<allocator<_Tp>, _Tp>(
                    *__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
                    pos,
                    *i,
                );
                i = i.add(1);
                pos = pos.add(1);
                tx.__pos_ = pos;
            }
        }
        __Cr_move_backward_T_T_T_128_95c83::<_Tp>(__from_s, __from_s.offset(n), old_last);
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __Cr___move_range_T_T_T_f7857(this: *mut Self, __from_s: *mut _Tp, __from_e: *mut _Tp, __to: *mut _Tp)
    where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        let old_last: *mut _Tp =
            __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__end_ptr(&raw mut (*this).__layout_);
        let n: isize = rt::ptr_diff(old_last, __to);
        {
            let mut i = __from_s.offset(n);
            let mut tx: vector__ConstructTransaction<_Tp, allocator<_Tp>, Self> = vector__ConstructTransaction::<
                _Tp,
                allocator<_Tp>,
                __Cr_vector_a38e9<_Tp, allocator<_Tp>>,
            >::__Cr_new_T_usize_f0ae5(
                this,
                rt::ptr_diff(__from_e, i) as usize,
            );
            let _tx = rt::guard(&raw mut tx);
            let mut pos = tx.__pos_;
            while i < __from_e {
                allocator_traits::<allocator<_Tp>>::__Cr_construct_T_T_T_361_39e6f::<_Tp>(
                    *__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
                    pos,
                    *i,
                );
                i = i.add(1);
                pos = pos.add(1);
                tx.__pos_ = pos;
            }
        }
        __Cr_move_backward_T_T_T_128_c8c41::<_Tp>(__from_s, __from_s.offset(n), old_last);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___move_range_T_T_T_7e4a7<const N: usize>(
        this: *mut Self,
        __from_s: *mut _Tp,
        __from_e: *mut _Tp,
        __to: *mut _Tp,
    ) where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        let old_last = __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__end_ptr(&raw mut (*this).__layout_);
        let n: isize = rt::ptr_diff(old_last, __to);
        {
            let mut i = __from_s.offset(n);
            let mut tx = vector__ConstructTransaction::<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>::__Cr_new_T_usize_f0ae5(this, rt::ptr_diff(__from_e, i) as usize);
            let _tx = rt::guard(&raw mut tx);
            let mut pos = tx.__pos_;
            while i < __from_e {
                allocator_traits::<allocator<_Tp>>::__Cr_construct_T_T_T_361_5c3b5::<allocator<_Tp>, _Tp>(
                    *__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
                    pos,
                    i,
                );
                i = i.add(1);
                pos = pos.add(1);
                tx.__pos_ = pos;
            }
        }
        __Cr_move_backward_T_T_T_128_1c0af::<_Tp, N>(__from_s, __from_s.offset(n), old_last);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___move_range_T_T_T_8ed7b(this: *mut Self, __from_s: *mut _Tp, __from_e: *mut _Tp, __to: *mut _Tp)
    where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
    {
        let old_last = __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__end_ptr(&raw mut (*this).__layout_);
        let n: isize = rt::ptr_diff(old_last, __to);
        {
            let mut i = __from_s.offset(n);
            let mut tx = vector__ConstructTransaction::<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>::__Cr_new_T_usize_f0ae5(this, rt::ptr_diff(__from_e, i) as usize);
            let _tx = rt::guard(&raw mut tx);
            let mut pos = tx.__pos_;
            while i < __from_e {
                allocator_traits::<allocator<_Tp>>::__Cr_construct_T_T_T_361_5c3b5::<allocator<_Tp>, _Tp>(
                    *__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
                    pos,
                    i,
                );
                i = i.add(1);
                pos = pos.add(1);
                tx.__pos_ = pos;
            }
        }
        __Cr_move_backward_T_T_T_128_95c83::<_Tp>(__from_s, __from_s.offset(n), old_last);
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __Cr_emplace_T_T_1147_072fd(
        this: *mut Self,
        __position: __wrap_iter<*const _Tp>,
        __args: *mut _Tp,
    ) -> __wrap_iter<*mut _Tp>
    where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
        __split_buffer__ConstructTransaction<_Tp, allocator<_Tp>, __Cr___split_buffer_03b59<_Tp>>: rt::Destroy,
        __Cr___split_buffer_03b59<_Tp>: rt::Destroy,
    {
        let mut p: *mut _Tp =
            __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr(&raw mut (*this).__layout_)
                .offset(__Cr_op_sub_T_T_218_e6543::<_Tp>(__position, Self::begin(this)));
        if Self::size(this) != Self::capacity(this) {
            let end: *mut _Tp =
                __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__end_ptr(&raw mut (*this).__layout_);
            if p == end {
                Self::__Cr___emplace_back_assume_capacity_T_473_0495b(this, __args);
            } else {
                rt::local!(tmp, __temp_value<_Tp>);
                __temp_value::<_Tp>::__Cr_ctor_T_T_47_17cd1(
                    tmp,
                    __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
                    *__args,
                );
                Self::__Cr___move_range_T_T_T_f7857(this, p, end, p.add(1));
                *p = *__temp_value::<_Tp>::get(tmp);
            }
        } else {
            rt::local!(v, __Cr___split_buffer_03b59<_Tp>);
            __Cr___split_buffer_03b59::<_Tp>::__Cr_ctor_usize_usize_T_95699(
                v,
                Self::__Cr___recommend_usize_const_5b00f(this, Self::size(this).wrapping_add(1)),
                rt::ptr_diff(
                    p,
                    __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr(&raw mut (*this).__layout_),
                ) as usize,
                *__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __Cr___split_buffer_03b59::<_Tp>::__Cr_emplace_back_T_943_0e60b(v, __args);
            p = __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__Cr___relocate_with_pivot_T_T_81e75(
                &raw mut (*this).__layout_,
                v,
                p,
            );
        }
        Self::__make_iter(this, p)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_emplace_T_T_1147_10d0d(
        this: *mut Self,
        __position: __wrap_iter<*const _Tp>,
        __args: *const _Tp,
    ) -> __wrap_iter<*mut _Tp>
    where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
        __split_buffer__ConstructTransaction<_Tp, allocator<_Tp>, __Cr___split_buffer_03b59<_Tp>>: rt::Destroy,
        __Cr___split_buffer_03b59<_Tp>: rt::Destroy,
    {
        let mut p = __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr(&raw mut (*this).__layout_)
            .offset(__Cr_op_sub_T_T_218_e6543::<_Tp>(__position, Self::begin(this)));
        if Self::size(this) != Self::capacity(this) {
            let end = __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__end_ptr(&raw mut (*this).__layout_);
            if p == end {
                Self::__Cr___emplace_back_assume_capacity_T_473_4fa8d(this, __args);
            } else {
                rt::local!(tmp, __temp_value<_Tp>);
                __temp_value::<_Tp>::__Cr_ctor_T_T_47_f69df(
                    tmp,
                    __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
                    *__args,
                );
                Self::__Cr___move_range_T_T_T_0aa4f(this, p, end, p.add(1));
                *p = *__temp_value::<_Tp>::get(tmp);
            }
        } else {
            rt::local!(v, __Cr___split_buffer_03b59<_Tp>);
            __Cr___split_buffer_03b59::<_Tp>::__Cr_ctor_usize_usize_T_32af3(
                v,
                Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
                rt::ptr_diff(
                    p,
                    __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr(&raw mut (*this).__layout_),
                ) as usize,
                *__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __Cr___split_buffer_03b59::<_Tp>::__Cr_emplace_back_T_943_6e033(v, __args);
            p = __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__Cr___relocate_with_pivot_T_T_a74f3::<
                __Cr___split_buffer_03b59<_Tp>,
            >(&raw mut (*this).__layout_, v, p);
        }
        Self::__make_iter(this, p)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_emplace_T_T_1147_6154b(
        this: *mut Self,
        __position: __wrap_iter<*const _Tp>,
        __args: *mut _Tp,
    ) -> __wrap_iter<*mut _Tp>
    where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
        __split_buffer__ConstructTransaction<_Tp, allocator<_Tp>, __Cr___split_buffer_03b59<_Tp>>: rt::Destroy,
        __Cr___split_buffer_03b59<_Tp>: rt::Destroy,
    {
        let mut p = __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr(&raw mut (*this).__layout_)
            .offset(__Cr_op_sub_T_T_218_e6543::<_Tp>(__position, Self::begin(this)));
        if Self::size(this) != Self::capacity(this) {
            let end = __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__end_ptr(&raw mut (*this).__layout_);
            if p == end {
                Self::__Cr___emplace_back_assume_capacity_T_473_f8b19(this, __args);
            } else {
                rt::local!(tmp, __temp_value<_Tp>);
                __temp_value::<_Tp>::__Cr_ctor_T_T_47_f69df(
                    tmp,
                    __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
                    *__args,
                );
                Self::__Cr___move_range_T_T_T_0aa4f(this, p, end, p.add(1));
                *p = *__temp_value::<_Tp>::get(tmp);
            }
        } else {
            rt::local!(v, __Cr___split_buffer_03b59<_Tp>);
            __Cr___split_buffer_03b59::<_Tp>::__Cr_ctor_usize_usize_T_32af3(
                v,
                Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
                rt::ptr_diff(
                    p,
                    __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr(&raw mut (*this).__layout_),
                ) as usize,
                *__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __Cr___split_buffer_03b59::<_Tp>::__Cr_emplace_back_T_943_4a6d1(v, __args);
            p = __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__Cr___relocate_with_pivot_T_T_a74f3::<
                __Cr___split_buffer_03b59<_Tp>,
            >(&raw mut (*this).__layout_, v, p);
        }
        Self::__make_iter(this, p)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___insert_with_size_T_T_T_isize_1240_bbc81(
        this: *mut Self,
        __position: __wrap_iter<*const _Tp>,
        __first: *const _Tp,
        __last: *const _Tp,
        __n: isize,
    ) -> __wrap_iter<*mut _Tp>
    where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
        __split_buffer__ConstructTransaction<_Tp, allocator<_Tp>, __Cr___split_buffer_03b59<_Tp>>: rt::Destroy,
        __Cr___split_buffer_03b59<_Tp>: rt::Destroy,
    {
        let mut p = __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr(&raw mut (*this).__layout_)
            .offset(__Cr_op_sub_T_T_218_e6543::<_Tp>(__position, Self::begin(this)));
        if __n > 0 {
            if __n
                <= __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__remaining_capacity(&raw const (*this).__layout_)
                    as isize
            {
                let end = __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__end_ptr(&raw mut (*this).__layout_);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = __Cr_next_T_isize_28_92ef5::<_Tp>(__first, dx);
                    Self::__Cr___construct_at_end_T_T_usize_919_71325(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__Cr___move_range_T_T_T_0aa4f(this, p, old_last, p.offset(__n));
                        Self::__Cr___insert_assign_n_unchecked_T_isize_T_677_addc5(this, __first, dx, p);
                    }
                } else {
                    Self::__Cr___move_range_T_T_T_0aa4f(this, p, old_last, p.offset(__n));
                    Self::__Cr___insert_assign_n_unchecked_T_isize_T_677_addc5(this, __first, __n, p);
                }
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<_Tp>);
                __Cr___split_buffer_03b59::<_Tp>::__Cr_ctor_usize_usize_T_32af3(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(__n as usize)),
                    rt::ptr_diff(
                        p,
                        __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr(&raw mut (*this).__layout_),
                    ) as usize,
                    *__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<_Tp>::__Cr___construct_at_end_with_size_T_usize_796_e75c9(
                    v,
                    __first,
                    __n as usize,
                );
                p = __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__Cr___relocate_with_pivot_T_T_a74f3::<
                    __Cr___split_buffer_03b59<_Tp>,
                >(&raw mut (*this).__layout_, v, p);
            }
        }
        Self::__make_iter(this, p)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___insert_with_size_T_T_T_isize_1240_50337(
        this: *mut Self,
        __position: __wrap_iter<*const _Tp>,
        __first: __wrap_iter<*mut _Tp>,
        __last: __wrap_iter<*mut _Tp>,
        __n: isize,
    ) -> __wrap_iter<*mut _Tp>
    where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
        __split_buffer__ConstructTransaction<_Tp, allocator<_Tp>, __Cr___split_buffer_03b59<_Tp>>: rt::Destroy,
        __Cr___split_buffer_03b59<_Tp>: rt::Destroy,
    {
        let mut p = __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr(&raw mut (*this).__layout_)
            .offset(__Cr_op_sub_T_T_218_e6543::<_Tp>(__position, Self::begin(this)));
        if __n > 0 {
            if __n
                <= __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__remaining_capacity(&raw const (*this).__layout_)
                    as isize
            {
                let end = __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__end_ptr(&raw mut (*this).__layout_);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = __Cr_next_T_isize_28_989f9::<_Tp>(__first, dx);
                    Self::__Cr___construct_at_end_T_T_usize_919_34147(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__Cr___move_range_T_T_T_0aa4f(this, p, old_last, p.offset(__n));
                        Self::__Cr___insert_assign_n_unchecked_T_isize_T_677_0b1c7(this, __first, dx, p);
                    }
                } else {
                    Self::__Cr___move_range_T_T_T_0aa4f(this, p, old_last, p.offset(__n));
                    Self::__Cr___insert_assign_n_unchecked_T_isize_T_677_0b1c7(this, __first, __n, p);
                }
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<_Tp>);
                __Cr___split_buffer_03b59::<_Tp>::__Cr_ctor_usize_usize_T_32af3(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(__n as usize)),
                    rt::ptr_diff(
                        p,
                        __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr(&raw mut (*this).__layout_),
                    ) as usize,
                    *__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<_Tp>::__Cr___construct_at_end_with_size_T_usize_796_9a187(
                    v,
                    __first,
                    __n as usize,
                );
                p = __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__Cr___relocate_with_pivot_T_T_a74f3::<
                    __Cr___split_buffer_03b59<_Tp>,
                >(&raw mut (*this).__layout_, v, p);
            }
        }
        Self::__make_iter(this, p)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___insert_with_size_T_T_T_isize_1240_0192b(
        this: *mut Self,
        __position: __wrap_iter<*const _Tp>,
        __first: __wrap_iter<*const _Tp>,
        __last: __wrap_iter<*const _Tp>,
        __n: isize,
    ) -> __wrap_iter<*mut _Tp>
    where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
        __split_buffer__ConstructTransaction<_Tp, allocator<_Tp>, __Cr___split_buffer_03b59<_Tp>>: rt::Destroy,
        __Cr___split_buffer_03b59<_Tp>: rt::Destroy,
    {
        let mut p = __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr(&raw mut (*this).__layout_)
            .offset(__Cr_op_sub_T_T_218_e6543::<_Tp>(__position, Self::begin(this)));
        if __n > 0 {
            if __n
                <= __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__remaining_capacity(&raw const (*this).__layout_)
                    as isize
            {
                let end = __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__end_ptr(&raw mut (*this).__layout_);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = __Cr_next_T_isize_28_0b063::<_Tp>(__first, dx);
                    Self::__Cr___construct_at_end_T_T_usize_919_fdf25(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__Cr___move_range_T_T_T_0aa4f(this, p, old_last, p.offset(__n));
                        Self::__Cr___insert_assign_n_unchecked_T_isize_T_677_05a45(this, __first, dx, p);
                    }
                } else {
                    Self::__Cr___move_range_T_T_T_0aa4f(this, p, old_last, p.offset(__n));
                    Self::__Cr___insert_assign_n_unchecked_T_isize_T_677_05a45(this, __first, __n, p);
                }
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<_Tp>);
                __Cr___split_buffer_03b59::<_Tp>::__Cr_ctor_usize_usize_T_32af3(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(__n as usize)),
                    rt::ptr_diff(
                        p,
                        __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr(&raw mut (*this).__layout_),
                    ) as usize,
                    *__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<_Tp>::__Cr___construct_at_end_with_size_T_usize_796_f6c97(
                    v,
                    __first,
                    __n as usize,
                );
                p = __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__Cr___relocate_with_pivot_T_T_a74f3::<
                    __Cr___split_buffer_03b59<_Tp>,
                >(&raw mut (*this).__layout_, v, p);
            }
        }
        Self::__make_iter(this, p)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_resize_usize_c909f(this: *mut Self, __new_size: usize)
    where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
        __split_buffer__ConstructTransaction<_Tp, allocator<_Tp>, __Cr___split_buffer_03b59<_Tp>>: rt::Destroy,
        __Cr___split_buffer_03b59<_Tp>: rt::Destroy,
    {
        let current_size = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__Cr___construct_at_end_usize_f9aeb(this, __new_size.wrapping_sub(current_size));
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<_Tp>);
                __Cr___split_buffer_03b59::<_Tp>::__Cr_ctor_usize_usize_T_32af3(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, __new_size),
                    current_size,
                    *__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<_Tp>::__Cr___construct_at_end_usize_3c2b9(
                    v,
                    __new_size.wrapping_sub(current_size),
                );
                __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__Cr___relocate_T_1d32f::<
                    __Cr___split_buffer_03b59<_Tp>,
                >(&raw mut (*this).__layout_, v);
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end(
                this,
                __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr(&raw mut (*this).__layout_)
                    .add(__new_size),
            );
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn resize_T(this: *mut Self, __new_size: usize, __x: *const _Tp)
    where
        vector__ConstructTransaction<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>>: rt::Destroy,
        __split_buffer__ConstructTransaction<_Tp, allocator<_Tp>, __Cr___split_buffer_03b59<_Tp>>: rt::Destroy,
        __Cr___split_buffer_03b59<_Tp>: rt::Destroy,
    {
        let current_size = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__Cr___construct_at_end_usize_T_8a4e3(this, __new_size.wrapping_sub(current_size), __x);
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<_Tp>);
                __Cr___split_buffer_03b59::<_Tp>::__Cr_ctor_usize_usize_T_32af3(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, __new_size),
                    current_size,
                    *__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<_Tp>::__construct_at_end_usize_T(
                    v,
                    __new_size.wrapping_sub(current_size),
                    __x,
                );
                __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__Cr___relocate_T_1d32f::<
                    __Cr___split_buffer_03b59<_Tp>,
                >(&raw mut (*this).__layout_, v);
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end(
                this,
                __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr(&raw mut (*this).__layout_)
                    .add(__new_size),
            );
        }
    }

    #[inline]
    pub unsafe fn swap(this: *mut Self, __x: *mut Self) {
        rt::check!(op_eq::<_Tp>(*__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*this).__layout_), *__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*__x).__layout_)), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:1312: libc++ Hardening assertion __alloc_traits::propagate_on_container_swap::value || __layout_.__alloc() == __x.__layout_.__alloc() failed: vector::swap: Either propagate_on_container_swap must be true or the allocators must compare equal\n".as_ptr()));
        __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__swap(
            &raw mut (*this).__layout_,
            &raw mut (*__x).__layout_,
        );
    }
}

impl<T: Copy> __Cr_vector_a38e9<*mut T, allocator<*mut T>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_ctor_usize_62ffd(this: *mut Self, __n: usize)
    where
        vector__ConstructTransaction<*mut T, allocator<*mut T>, __Cr_vector_a38e9<*mut T, allocator<*mut T>>>:
            rt::Destroy,
    {
        (*this).__layout_ = __Cr___vector_layout_98835::<*mut T, allocator<*mut T>>::new();
        let mut guard = rt::room::<
            __exception_guard_noexceptions<
                vector___destroy_vector<*mut T, allocator<*mut T>, __Cr_vector_a38e9<*mut T, allocator<*mut T>>>,
            >,
        >();
        __Cr___make_exception_guard_T_135_366b1::<
            vector___destroy_vector<*mut T, allocator<*mut T>, __Cr_vector_a38e9<*mut T, allocator<*mut T>>>,
        >(
            &raw mut guard,
            vector___destroy_vector::<*mut T, allocator<*mut T>, __Cr_vector_a38e9<*mut T, allocator<*mut T>>>::new(
                this,
            ),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_usize_c0441(this, __n);
        }
        __exception_guard_noexceptions::<
            vector___destroy_vector<*mut T, allocator<*mut T>, __Cr_vector_a38e9<*mut T, allocator<*mut T>>>,
        >::__complete(&raw mut guard);
    }

    ///  Default constructs __n objects starting at __layout_.__end_ptr()
    ///  throws if construction throws
    ///  Precondition:  __n > 0
    ///  Precondition:  size() + __n <= capacity()
    ///  Postcondition:  size() == size() + __n
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_c0441(this: *mut Self, __n: usize)
    where
        vector__ConstructTransaction<*mut T, allocator<*mut T>, __Cr_vector_a38e9<*mut T, allocator<*mut T>>>:
            rt::Destroy,
    {
        let mut tx = vector__ConstructTransaction::<
            *mut T,
            allocator<*mut T>,
            __Cr_vector_a38e9<*mut T, allocator<*mut T>>,
        >::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const *mut T != new_end {
            allocator_traits::<allocator<*mut T>>::__Cr_construct_T_T_361_ed5b5(
                *__Cr___vector_layout_98835::<*mut T, allocator<*mut T>>::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_resize_usize_7584b(this: *mut Self, __new_size: usize)
    where
        vector__ConstructTransaction<*mut T, allocator<*mut T>, __Cr_vector_a38e9<*mut T, allocator<*mut T>>>:
            rt::Destroy,
        __split_buffer__ConstructTransaction<*mut T, allocator<*mut T>, __Cr___split_buffer_03b59<*mut T>>: rt::Destroy,
        __Cr___split_buffer_03b59<*mut T>: rt::Destroy,
    {
        let current_size = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__Cr___construct_at_end_usize_c0441(this, __new_size.wrapping_sub(current_size));
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<*mut T>);
                __Cr___split_buffer_03b59::<*mut T>::__Cr_ctor_usize_usize_T_32af3(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, __new_size),
                    current_size,
                    *__Cr___vector_layout_98835::<*mut T, allocator<*mut T>>::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<*mut T>::__Cr___construct_at_end_usize_b7de5(
                    v,
                    __new_size.wrapping_sub(current_size),
                );
                __Cr___vector_layout_98835::<*mut T, allocator<*mut T>>::__Cr___relocate_T_1d32f::<
                    __Cr___split_buffer_03b59<*mut T>,
                >(&raw mut (*this).__layout_, v);
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end(
                this,
                __Cr___vector_layout_98835::<*mut T, allocator<*mut T>>::__begin_ptr(&raw mut (*this).__layout_)
                    .add(__new_size),
            );
        }
    }
}

impl vector_u16 {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_ctor_usize_1bd8b(this: *mut Self, __n: usize) {
        (*this).__layout_ = __vector_layout_u16_allocator_u16::new();
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_u16___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_u16___destroy_vector>(
            &raw mut guard,
            vector_u16___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_usize_f33e3(this, __n);
        }
        __exception_guard_noexceptions::<vector_u16___destroy_vector>::__complete(&raw mut guard);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_f33e3(this: *mut Self, __n: usize) {
        let mut tx = vector_u16__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const u16 != new_end {
            allocator_traits::<allocator<u16>>::construct_allocator_u16_ref_u16_ptr_361(
                *__vector_layout_u16_allocator_u16::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }
}

impl<T: Copy>
    __Cr_vector_a38e9<
        __map_const_iterator<
            __tree_const_iterator<
                __value_type<basic_string<i8>, T>,
                *mut __Cr___tree_node_c55ed<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
            >,
        >,
        allocator<
            __map_const_iterator<
                __tree_const_iterator<
                    __value_type<basic_string<i8>, T>,
                    *mut __Cr___tree_node_c55ed<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
                >,
            >,
        >,
    >
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_ctor_usize_ddb1b(this: *mut Self, __n: usize)
    where
        vector__ConstructTransaction<
            __map_const_iterator<
                __tree_const_iterator<
                    __value_type<basic_string<i8>, T>,
                    *mut __Cr___tree_node_c55ed<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
                >,
            >,
            allocator<
                __map_const_iterator<
                    __tree_const_iterator<
                        __value_type<basic_string<i8>, T>,
                        *mut __Cr___tree_node_c55ed<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
                    >,
                >,
            >,
            __Cr_vector_a38e9<
                __map_const_iterator<
                    __tree_const_iterator<
                        __value_type<basic_string<i8>, T>,
                        *mut __Cr___tree_node_c55ed<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
                    >,
                >,
                allocator<
                    __map_const_iterator<
                        __tree_const_iterator<
                            __value_type<basic_string<i8>, T>,
                            *mut __Cr___tree_node_c55ed<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
                        >,
                    >,
                >,
            >,
        >: rt::Destroy,
    {
        (*this).__layout_ = __Cr___vector_layout_98835::<
            __map_const_iterator<
                __tree_const_iterator<
                    __value_type<basic_string<i8>, T>,
                    *mut __Cr___tree_node_c55ed<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
                >,
            >,
            allocator<
                __map_const_iterator<
                    __tree_const_iterator<
                        __value_type<basic_string<i8>, T>,
                        *mut __Cr___tree_node_c55ed<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
                    >,
                >,
            >,
        >::new();
        let mut guard = rt::room::<
            __exception_guard_noexceptions<
                vector___destroy_vector<
                    __map_const_iterator<
                        __tree_const_iterator<
                            __value_type<basic_string<i8>, T>,
                            *mut __Cr___tree_node_c55ed<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
                        >,
                    >,
                    allocator<
                        __map_const_iterator<
                            __tree_const_iterator<
                                __value_type<basic_string<i8>, T>,
                                *mut __Cr___tree_node_c55ed<
                                    __value_type<basic_string<i8>, T>,
                                    pair<basic_string<i8>, T>,
                                >,
                            >,
                        >,
                    >,
                    __Cr_vector_a38e9<
                        __map_const_iterator<
                            __tree_const_iterator<
                                __value_type<basic_string<i8>, T>,
                                *mut __Cr___tree_node_c55ed<
                                    __value_type<basic_string<i8>, T>,
                                    pair<basic_string<i8>, T>,
                                >,
                            >,
                        >,
                        allocator<
                            __map_const_iterator<
                                __tree_const_iterator<
                                    __value_type<basic_string<i8>, T>,
                                    *mut __Cr___tree_node_c55ed<
                                        __value_type<basic_string<i8>, T>,
                                        pair<basic_string<i8>, T>,
                                    >,
                                >,
                            >,
                        >,
                    >,
                >,
            >,
        >();
        __Cr___make_exception_guard_T_135_366b1::<
            vector___destroy_vector<
                __map_const_iterator<
                    __tree_const_iterator<
                        __value_type<basic_string<i8>, T>,
                        *mut __Cr___tree_node_c55ed<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
                    >,
                >,
                allocator<
                    __map_const_iterator<
                        __tree_const_iterator<
                            __value_type<basic_string<i8>, T>,
                            *mut __Cr___tree_node_c55ed<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
                        >,
                    >,
                >,
                __Cr_vector_a38e9<
                    __map_const_iterator<
                        __tree_const_iterator<
                            __value_type<basic_string<i8>, T>,
                            *mut __Cr___tree_node_c55ed<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
                        >,
                    >,
                    allocator<
                        __map_const_iterator<
                            __tree_const_iterator<
                                __value_type<basic_string<i8>, T>,
                                *mut __Cr___tree_node_c55ed<
                                    __value_type<basic_string<i8>, T>,
                                    pair<basic_string<i8>, T>,
                                >,
                            >,
                        >,
                    >,
                >,
            >,
        >(
            &raw mut guard,
            vector___destroy_vector::<
                __map_const_iterator<
                    __tree_const_iterator<
                        __value_type<basic_string<i8>, T>,
                        *mut __Cr___tree_node_c55ed<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
                    >,
                >,
                allocator<
                    __map_const_iterator<
                        __tree_const_iterator<
                            __value_type<basic_string<i8>, T>,
                            *mut __Cr___tree_node_c55ed<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
                        >,
                    >,
                >,
                __Cr_vector_a38e9<
                    __map_const_iterator<
                        __tree_const_iterator<
                            __value_type<basic_string<i8>, T>,
                            *mut __Cr___tree_node_c55ed<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
                        >,
                    >,
                    allocator<
                        __map_const_iterator<
                            __tree_const_iterator<
                                __value_type<basic_string<i8>, T>,
                                *mut __Cr___tree_node_c55ed<
                                    __value_type<basic_string<i8>, T>,
                                    pair<basic_string<i8>, T>,
                                >,
                            >,
                        >,
                    >,
                >,
            >::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_usize_f84db(this, __n);
        }
        __exception_guard_noexceptions::<
            vector___destroy_vector<
                __map_const_iterator<
                    __tree_const_iterator<
                        __value_type<basic_string<i8>, T>,
                        *mut __Cr___tree_node_c55ed<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
                    >,
                >,
                allocator<
                    __map_const_iterator<
                        __tree_const_iterator<
                            __value_type<basic_string<i8>, T>,
                            *mut __Cr___tree_node_c55ed<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
                        >,
                    >,
                >,
                __Cr_vector_a38e9<
                    __map_const_iterator<
                        __tree_const_iterator<
                            __value_type<basic_string<i8>, T>,
                            *mut __Cr___tree_node_c55ed<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
                        >,
                    >,
                    allocator<
                        __map_const_iterator<
                            __tree_const_iterator<
                                __value_type<basic_string<i8>, T>,
                                *mut __Cr___tree_node_c55ed<
                                    __value_type<basic_string<i8>, T>,
                                    pair<basic_string<i8>, T>,
                                >,
                            >,
                        >,
                    >,
                >,
            >,
        >::__complete(&raw mut guard);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_f84db(this: *mut Self, __n: usize)
    where
        vector__ConstructTransaction<
            __map_const_iterator<
                __tree_const_iterator<
                    __value_type<basic_string<i8>, T>,
                    *mut __Cr___tree_node_c55ed<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
                >,
            >,
            allocator<
                __map_const_iterator<
                    __tree_const_iterator<
                        __value_type<basic_string<i8>, T>,
                        *mut __Cr___tree_node_c55ed<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
                    >,
                >,
            >,
            __Cr_vector_a38e9<
                __map_const_iterator<
                    __tree_const_iterator<
                        __value_type<basic_string<i8>, T>,
                        *mut __Cr___tree_node_c55ed<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
                    >,
                >,
                allocator<
                    __map_const_iterator<
                        __tree_const_iterator<
                            __value_type<basic_string<i8>, T>,
                            *mut __Cr___tree_node_c55ed<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
                        >,
                    >,
                >,
            >,
        >: rt::Destroy,
    {
        let mut tx = vector__ConstructTransaction::<
            __map_const_iterator<
                __tree_const_iterator<
                    __value_type<basic_string<i8>, T>,
                    *mut __Cr___tree_node_c55ed<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
                >,
            >,
            allocator<
                __map_const_iterator<
                    __tree_const_iterator<
                        __value_type<basic_string<i8>, T>,
                        *mut __Cr___tree_node_c55ed<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
                    >,
                >,
            >,
            __Cr_vector_a38e9<
                __map_const_iterator<
                    __tree_const_iterator<
                        __value_type<basic_string<i8>, T>,
                        *mut __Cr___tree_node_c55ed<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
                    >,
                >,
                allocator<
                    __map_const_iterator<
                        __tree_const_iterator<
                            __value_type<basic_string<i8>, T>,
                            *mut __Cr___tree_node_c55ed<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
                        >,
                    >,
                >,
            >,
        >::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const __map_const_iterator<
            __tree_const_iterator<
                __value_type<basic_string<i8>, T>,
                *mut __Cr___tree_node_c55ed<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
            >,
        > != new_end
        {
            allocator_traits::<
                allocator<
                    __map_const_iterator<
                        __tree_const_iterator<
                            __value_type<basic_string<i8>, T>,
                            *mut __Cr___tree_node_c55ed<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
                        >,
                    >,
                >,
            >::__Cr_construct_T_T_361_40b8b(
                *__Cr___vector_layout_98835::<
                    __map_const_iterator<
                        __tree_const_iterator<
                            __value_type<basic_string<i8>, T>,
                            *mut __Cr___tree_node_c55ed<__value_type<basic_string<i8>, T>, pair<basic_string<i8>, T>>,
                        >,
                    >,
                    allocator<
                        __map_const_iterator<
                            __tree_const_iterator<
                                __value_type<basic_string<i8>, T>,
                                *mut __Cr___tree_node_c55ed<
                                    __value_type<basic_string<i8>, T>,
                                    pair<basic_string<i8>, T>,
                                >,
                            >,
                        >,
                    >,
                >::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }
}

impl<T: Copy> __Cr_vector_a38e9<__Cr_vector_a38e9<T, allocator<T>>, allocator<__Cr_vector_a38e9<T, allocator<T>>>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_ctor_usize_7f8b1(this: *mut Self, __n: usize)
    where
        vector__ConstructTransaction<
            __Cr_vector_a38e9<T, allocator<T>>,
            allocator<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_vector_a38e9<__Cr_vector_a38e9<T, allocator<T>>, allocator<__Cr_vector_a38e9<T, allocator<T>>>>,
        >: rt::Destroy,
    {
        (*this).__layout_ = __Cr___vector_layout_98835::<
            __Cr_vector_a38e9<T, allocator<T>>,
            allocator<__Cr_vector_a38e9<T, allocator<T>>>,
        >::new();
        let mut guard = rt::room::<
            __exception_guard_noexceptions<
                vector___destroy_vector<
                    __Cr_vector_a38e9<T, allocator<T>>,
                    allocator<__Cr_vector_a38e9<T, allocator<T>>>,
                    __Cr_vector_a38e9<
                        __Cr_vector_a38e9<T, allocator<T>>,
                        allocator<__Cr_vector_a38e9<T, allocator<T>>>,
                    >,
                >,
            >,
        >();
        __Cr___make_exception_guard_T_135_366b1::<
            vector___destroy_vector<
                __Cr_vector_a38e9<T, allocator<T>>,
                allocator<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_vector_a38e9<__Cr_vector_a38e9<T, allocator<T>>, allocator<__Cr_vector_a38e9<T, allocator<T>>>>,
            >,
        >(
            &raw mut guard,
            vector___destroy_vector::<
                __Cr_vector_a38e9<T, allocator<T>>,
                allocator<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_vector_a38e9<__Cr_vector_a38e9<T, allocator<T>>, allocator<__Cr_vector_a38e9<T, allocator<T>>>>,
            >::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_usize_599d5(this, __n);
        }
        __exception_guard_noexceptions::<
            vector___destroy_vector<
                __Cr_vector_a38e9<T, allocator<T>>,
                allocator<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_vector_a38e9<__Cr_vector_a38e9<T, allocator<T>>, allocator<__Cr_vector_a38e9<T, allocator<T>>>>,
            >,
        >::__complete(&raw mut guard);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_ctor_usize_T_13443(this: *mut Self, __n: usize, __x: *const __Cr_vector_a38e9<T, allocator<T>>)
    where
        vector__ConstructTransaction<
            __Cr_vector_a38e9<T, allocator<T>>,
            allocator<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_vector_a38e9<__Cr_vector_a38e9<T, allocator<T>>, allocator<__Cr_vector_a38e9<T, allocator<T>>>>,
        >: rt::Destroy,
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        (*this).__layout_ = __Cr___vector_layout_98835::<
            __Cr_vector_a38e9<T, allocator<T>>,
            allocator<__Cr_vector_a38e9<T, allocator<T>>>,
        >::new();
        let mut guard = rt::room::<
            __exception_guard_noexceptions<
                vector___destroy_vector<
                    __Cr_vector_a38e9<T, allocator<T>>,
                    allocator<__Cr_vector_a38e9<T, allocator<T>>>,
                    __Cr_vector_a38e9<
                        __Cr_vector_a38e9<T, allocator<T>>,
                        allocator<__Cr_vector_a38e9<T, allocator<T>>>,
                    >,
                >,
            >,
        >();
        __Cr___make_exception_guard_T_135_366b1::<
            vector___destroy_vector<
                __Cr_vector_a38e9<T, allocator<T>>,
                allocator<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_vector_a38e9<__Cr_vector_a38e9<T, allocator<T>>, allocator<__Cr_vector_a38e9<T, allocator<T>>>>,
            >,
        >(
            &raw mut guard,
            vector___destroy_vector::<
                __Cr_vector_a38e9<T, allocator<T>>,
                allocator<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_vector_a38e9<__Cr_vector_a38e9<T, allocator<T>>, allocator<__Cr_vector_a38e9<T, allocator<T>>>>,
            >::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_usize_T_b7541(this, __n, __x);
        }
        __exception_guard_noexceptions::<
            vector___destroy_vector<
                __Cr_vector_a38e9<T, allocator<T>>,
                allocator<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_vector_a38e9<__Cr_vector_a38e9<T, allocator<T>>, allocator<__Cr_vector_a38e9<T, allocator<T>>>>,
            >,
        >::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_ac359(this: *mut Self) {
        vector___destroy_vector::<
            __Cr_vector_a38e9<T, allocator<T>>,
            allocator<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_vector_a38e9<__Cr_vector_a38e9<T, allocator<T>>, allocator<__Cr_vector_a38e9<T, allocator<T>>>>,
        >::__Cr_call_ed605(&mut vector___destroy_vector::<
            __Cr_vector_a38e9<T, allocator<T>>,
            allocator<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_vector_a38e9<__Cr_vector_a38e9<T, allocator<T>>, allocator<__Cr_vector_a38e9<T, allocator<T>>>>,
        >::new(this));
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_ctor_T_1e377(this: *mut Self, __x: *const Self)
    where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
        vector__ConstructTransaction<
            __Cr_vector_a38e9<T, allocator<T>>,
            allocator<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_vector_a38e9<__Cr_vector_a38e9<T, allocator<T>>, allocator<__Cr_vector_a38e9<T, allocator<T>>>>,
        >: rt::Destroy,
    {
        (*this).__layout_ = __Cr___vector_layout_98835::<
            __Cr_vector_a38e9<T, allocator<T>>,
            allocator<__Cr_vector_a38e9<T, allocator<T>>>,
        >::__Cr_new_T_3ed6f(allocator_traits::<
            allocator<__Cr_vector_a38e9<T, allocator<T>>>,
        >::select_on_container_copy_construction(
            *__Cr___vector_layout_98835::<
                __Cr_vector_a38e9<T, allocator<T>>,
                allocator<__Cr_vector_a38e9<T, allocator<T>>>,
            >::__alloc_const(&raw const (*__x).__layout_),
        ));
        Self::__Cr___init_with_size_T_T_usize_630_e3a47(
            this,
            __Cr___vector_layout_98835::<
                __Cr_vector_a38e9<T, allocator<T>>,
                allocator<__Cr_vector_a38e9<T, allocator<T>>>,
            >::__begin_ptr_const(&raw const (*__x).__layout_),
            __Cr___vector_layout_98835::<
                __Cr_vector_a38e9<T, allocator<T>>,
                allocator<__Cr_vector_a38e9<T, allocator<T>>>,
            >::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_push_back_T_eda07(this: *mut Self, __x: *const __Cr_vector_a38e9<T, allocator<T>>)
    where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
        __Cr___split_buffer_03b59<__Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        Self::__Cr_emplace_back_T_1091_1836d(this, __x);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_push_back_T_5c91b(this: *mut Self, __x: *mut __Cr_vector_a38e9<T, allocator<T>>)
    where
        __Cr___split_buffer_03b59<__Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        Self::__Cr_emplace_back_T_1091_0cb4b(this, __x);
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __Cr_push_back_T_8c12b(this: *mut Self, __x: *mut __Cr_vector_a38e9<T, allocator<T>>)
    where
        __Cr___split_buffer_03b59<__Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        Self::__Cr_emplace_back_T_1091_95035(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_ebba5(this: *mut Self) {
        Self::__Cr___base_destruct_at_end_T_2cd6d(
            this,
            __Cr___vector_layout_98835::<
                __Cr_vector_a38e9<T, allocator<T>>,
                allocator<__Cr_vector_a38e9<T, allocator<T>>>,
            >::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___init_with_size_T_T_usize_630_e3a47(
        this: *mut Self,
        __first: *const __Cr_vector_a38e9<T, allocator<T>>,
        __last: *const __Cr_vector_a38e9<T, allocator<T>>,
        __n: usize,
    ) where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
        vector__ConstructTransaction<
            __Cr_vector_a38e9<T, allocator<T>>,
            allocator<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_vector_a38e9<__Cr_vector_a38e9<T, allocator<T>>, allocator<__Cr_vector_a38e9<T, allocator<T>>>>,
        >: rt::Destroy,
    {
        let mut guard = rt::room::<
            __exception_guard_noexceptions<
                vector___destroy_vector<
                    __Cr_vector_a38e9<T, allocator<T>>,
                    allocator<__Cr_vector_a38e9<T, allocator<T>>>,
                    __Cr_vector_a38e9<
                        __Cr_vector_a38e9<T, allocator<T>>,
                        allocator<__Cr_vector_a38e9<T, allocator<T>>>,
                    >,
                >,
            >,
        >();
        __Cr___make_exception_guard_T_135_366b1::<
            vector___destroy_vector<
                __Cr_vector_a38e9<T, allocator<T>>,
                allocator<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_vector_a38e9<__Cr_vector_a38e9<T, allocator<T>>, allocator<__Cr_vector_a38e9<T, allocator<T>>>>,
            >,
        >(
            &raw mut guard,
            vector___destroy_vector::<
                __Cr_vector_a38e9<T, allocator<T>>,
                allocator<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_vector_a38e9<__Cr_vector_a38e9<T, allocator<T>>, allocator<__Cr_vector_a38e9<T, allocator<T>>>>,
            >::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_T_T_usize_919_159b3(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<
            vector___destroy_vector<
                __Cr_vector_a38e9<T, allocator<T>>,
                allocator<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_vector_a38e9<__Cr_vector_a38e9<T, allocator<T>>, allocator<__Cr_vector_a38e9<T, allocator<T>>>>,
            >,
        >::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __Cr___base_destruct_at_end_T_2cd6d(
        this: *mut Self,
        __new_last: *mut __Cr_vector_a38e9<T, allocator<T>>,
    ) {
        let mut soon_to_be_end = __Cr___vector_layout_98835::<
            __Cr_vector_a38e9<T, allocator<T>>,
            allocator<__Cr_vector_a38e9<T, allocator<T>>>,
        >::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<__Cr_vector_a38e9<T, allocator<T>>>>::__Cr_destroy_T_T_372_1c663::<T>(
                *__Cr___vector_layout_98835::<
                    __Cr_vector_a38e9<T, allocator<T>>,
                    allocator<__Cr_vector_a38e9<T, allocator<T>>>,
                >::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __Cr___vector_layout_98835::<__Cr_vector_a38e9<T, allocator<T>>, allocator<__Cr_vector_a38e9<T, allocator<T>>>>::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_599d5(this: *mut Self, __n: usize)
    where
        vector__ConstructTransaction<
            __Cr_vector_a38e9<T, allocator<T>>,
            allocator<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_vector_a38e9<__Cr_vector_a38e9<T, allocator<T>>, allocator<__Cr_vector_a38e9<T, allocator<T>>>>,
        >: rt::Destroy,
    {
        let mut tx = vector__ConstructTransaction::<
            __Cr_vector_a38e9<T, allocator<T>>,
            allocator<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_vector_a38e9<__Cr_vector_a38e9<T, allocator<T>>, allocator<__Cr_vector_a38e9<T, allocator<T>>>>,
        >::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const __Cr_vector_a38e9<T, allocator<T>> != new_end {
            allocator_traits::<allocator<__Cr_vector_a38e9<T, allocator<T>>>>::__Cr_construct_T_T_361_d3d7f(
                *__Cr___vector_layout_98835::<
                    __Cr_vector_a38e9<T, allocator<T>>,
                    allocator<__Cr_vector_a38e9<T, allocator<T>>>,
                >::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_T_b7541(
        this: *mut Self,
        __n: usize,
        __x: *const __Cr_vector_a38e9<T, allocator<T>>,
    ) where
        vector__ConstructTransaction<
            __Cr_vector_a38e9<T, allocator<T>>,
            allocator<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_vector_a38e9<__Cr_vector_a38e9<T, allocator<T>>, allocator<__Cr_vector_a38e9<T, allocator<T>>>>,
        >: rt::Destroy,
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        let mut tx = vector__ConstructTransaction::<
            __Cr_vector_a38e9<T, allocator<T>>,
            allocator<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_vector_a38e9<__Cr_vector_a38e9<T, allocator<T>>, allocator<__Cr_vector_a38e9<T, allocator<T>>>>,
        >::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const __Cr_vector_a38e9<T, allocator<T>> != new_end {
            allocator_traits::<allocator<__Cr_vector_a38e9<T, allocator<T>>>>::__Cr_construct_T_T_T_361_bfeb7(
                *__Cr___vector_layout_98835::<
                    __Cr_vector_a38e9<T, allocator<T>>,
                    allocator<__Cr_vector_a38e9<T, allocator<T>>>,
                >::__alloc(&raw mut (*this).__layout_),
                pos,
                __x,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___construct_at_end_T_T_usize_919_159b3(
        this: *mut Self,
        __first: *const __Cr_vector_a38e9<T, allocator<T>>,
        __last: *const __Cr_vector_a38e9<T, allocator<T>>,
        __n: usize,
    ) where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
        vector__ConstructTransaction<
            __Cr_vector_a38e9<T, allocator<T>>,
            allocator<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_vector_a38e9<__Cr_vector_a38e9<T, allocator<T>>, allocator<__Cr_vector_a38e9<T, allocator<T>>>>,
        >: rt::Destroy,
    {
        let mut tx = vector__ConstructTransaction::<
            __Cr_vector_a38e9<T, allocator<T>>,
            allocator<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_vector_a38e9<__Cr_vector_a38e9<T, allocator<T>>, allocator<__Cr_vector_a38e9<T, allocator<T>>>>,
        >::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __Cr___uninitialized_allocator_copy_T_T_T_T_370_09ec1::<T>(
            __Cr___vector_layout_98835::<
                __Cr_vector_a38e9<T, allocator<T>>,
                allocator<__Cr_vector_a38e9<T, allocator<T>>>,
            >::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_T_1060_7d64b(
        this: *mut Self,
        __args: *mut __Cr_vector_a38e9<T, allocator<T>>,
    ) -> *mut __Cr_vector_a38e9<T, allocator<T>>
    where
        __Cr___split_buffer_03b59<__Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        rt::local!(v, __Cr___split_buffer_03b59<__Cr_vector_a38e9<T, allocator<T>>>);
        __Cr___split_buffer_03b59::<__Cr_vector_a38e9<T, allocator<T>>>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__Cr___vector_layout_98835::<
                __Cr_vector_a38e9<T, allocator<T>>,
                allocator<__Cr_vector_a38e9<T, allocator<T>>>,
            >::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_vector_a38e9<T, allocator<T>>,
        >::end(
            v as *mut __Cr___split_buffer_size_layout_1fc79<
                __Cr___split_buffer_03b59<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
        );
        allocator_traits::<allocator<__Cr_vector_a38e9<T, allocator<T>>>>::__Cr_construct_T_T_T_361_26b4f::<T>(
            *__Cr___vector_layout_98835::<
                __Cr_vector_a38e9<T, allocator<T>>,
                allocator<__Cr_vector_a38e9<T, allocator<T>>>,
            >::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_vector_a38e9<T, allocator<T>>,
        >::__set_sentinel(
            v as *mut __Cr___split_buffer_size_layout_1fc79<
                __Cr___split_buffer_03b59<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            end,
        );
        __Cr___vector_layout_98835::<__Cr_vector_a38e9<T, allocator<T>>, allocator<__Cr_vector_a38e9<T, allocator<T>>>>::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<__Cr_vector_a38e9<T, allocator<T>>>>(&raw mut (*this).__layout_, v);
        end
    }

    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_1060_5b38d(this: *mut Self) -> *mut __Cr_vector_a38e9<T, allocator<T>>
    where
        __Cr___split_buffer_03b59<__Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        rt::local!(v, __Cr___split_buffer_03b59<__Cr_vector_a38e9<T, allocator<T>>>);
        __Cr___split_buffer_03b59::<__Cr_vector_a38e9<T, allocator<T>>>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__Cr___vector_layout_98835::<
                __Cr_vector_a38e9<T, allocator<T>>,
                allocator<__Cr_vector_a38e9<T, allocator<T>>>,
            >::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_vector_a38e9<T, allocator<T>>,
        >::end(
            v as *mut __Cr___split_buffer_size_layout_1fc79<
                __Cr___split_buffer_03b59<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
        );
        allocator_traits::<allocator<__Cr_vector_a38e9<T, allocator<T>>>>::__Cr_construct_T_T_361_d3d7f(
            *__Cr___vector_layout_98835::<
                __Cr_vector_a38e9<T, allocator<T>>,
                allocator<__Cr_vector_a38e9<T, allocator<T>>>,
            >::__alloc(&raw mut (*this).__layout_),
            end,
        );
        end = end.add(1);
        __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_vector_a38e9<T, allocator<T>>,
        >::__set_sentinel(
            v as *mut __Cr___split_buffer_size_layout_1fc79<
                __Cr___split_buffer_03b59<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            end,
        );
        __Cr___vector_layout_98835::<__Cr_vector_a38e9<T, allocator<T>>, allocator<__Cr_vector_a38e9<T, allocator<T>>>>::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<__Cr_vector_a38e9<T, allocator<T>>>>(&raw mut (*this).__layout_, v);
        end
    }

    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_T_T_1060_36503(
        this: *mut Self,
        __args: *mut *const T,
        __args_2: *mut *const T,
    ) -> *mut __Cr_vector_a38e9<T, allocator<T>>
    where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
        __Cr___split_buffer_03b59<__Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        rt::local!(v, __Cr___split_buffer_03b59<__Cr_vector_a38e9<T, allocator<T>>>);
        __Cr___split_buffer_03b59::<__Cr_vector_a38e9<T, allocator<T>>>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__Cr___vector_layout_98835::<
                __Cr_vector_a38e9<T, allocator<T>>,
                allocator<__Cr_vector_a38e9<T, allocator<T>>>,
            >::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_vector_a38e9<T, allocator<T>>,
        >::end(
            v as *mut __Cr___split_buffer_size_layout_1fc79<
                __Cr___split_buffer_03b59<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
        );
        allocator_traits::<allocator<__Cr_vector_a38e9<T, allocator<T>>>>::__Cr_construct_T_T_T_T_361_b2a29(
            *__Cr___vector_layout_98835::<
                __Cr_vector_a38e9<T, allocator<T>>,
                allocator<__Cr_vector_a38e9<T, allocator<T>>>,
            >::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
            *__args_2,
        );
        end = end.add(1);
        __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_vector_a38e9<T, allocator<T>>,
        >::__set_sentinel(
            v as *mut __Cr___split_buffer_size_layout_1fc79<
                __Cr___split_buffer_03b59<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            end,
        );
        __Cr___vector_layout_98835::<__Cr_vector_a38e9<T, allocator<T>>, allocator<__Cr_vector_a38e9<T, allocator<T>>>>::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<__Cr_vector_a38e9<T, allocator<T>>>>(&raw mut (*this).__layout_, v);
        end
    }

    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_T_1060_3ae0b(
        this: *mut Self,
        __args: *const __Cr_vector_a38e9<T, allocator<T>>,
    ) -> *mut __Cr_vector_a38e9<T, allocator<T>>
    where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
        __Cr___split_buffer_03b59<__Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        rt::local!(v, __Cr___split_buffer_03b59<__Cr_vector_a38e9<T, allocator<T>>>);
        __Cr___split_buffer_03b59::<__Cr_vector_a38e9<T, allocator<T>>>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__Cr___vector_layout_98835::<
                __Cr_vector_a38e9<T, allocator<T>>,
                allocator<__Cr_vector_a38e9<T, allocator<T>>>,
            >::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_vector_a38e9<T, allocator<T>>,
        >::end(
            v as *mut __Cr___split_buffer_size_layout_1fc79<
                __Cr___split_buffer_03b59<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
        );
        allocator_traits::<allocator<__Cr_vector_a38e9<T, allocator<T>>>>::__Cr_construct_T_T_T_361_bfeb7(
            *__Cr___vector_layout_98835::<
                __Cr_vector_a38e9<T, allocator<T>>,
                allocator<__Cr_vector_a38e9<T, allocator<T>>>,
            >::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_vector_a38e9<T, allocator<T>>,
        >::__set_sentinel(
            v as *mut __Cr___split_buffer_size_layout_1fc79<
                __Cr___split_buffer_03b59<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            end,
        );
        __Cr___vector_layout_98835::<__Cr_vector_a38e9<T, allocator<T>>, allocator<__Cr_vector_a38e9<T, allocator<T>>>>::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<__Cr_vector_a38e9<T, allocator<T>>>>(&raw mut (*this).__layout_, v);
        end
    }

    #[cfg(feature = "torque_base")]
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_T_1060_0b92f(
        this: *mut Self,
        __args: *mut __Cr_vector_a38e9<T, allocator<T>>,
    ) -> *mut __Cr_vector_a38e9<T, allocator<T>>
    where
        __Cr___split_buffer_03b59<__Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        rt::local!(v, __Cr___split_buffer_03b59<__Cr_vector_a38e9<T, allocator<T>>>);
        __Cr___split_buffer_03b59::<__Cr_vector_a38e9<T, allocator<T>>>::__Cr_ctor_usize_usize_T_95699(
            v,
            Self::__Cr___recommend_usize_const_5b00f(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__Cr___vector_layout_98835::<
                __Cr_vector_a38e9<T, allocator<T>>,
                allocator<__Cr_vector_a38e9<T, allocator<T>>>,
            >::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut __Cr_vector_a38e9<T, allocator<T>> = __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_vector_a38e9<T, allocator<T>>,
        >::end(
            v as *mut __Cr___split_buffer_size_layout_1fc79<
                __Cr___split_buffer_03b59<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
        );
        allocator_traits::<allocator<__Cr_vector_a38e9<T, allocator<T>>>>::__Cr_construct_T_T_T_361_1bd07(
            *__Cr___vector_layout_98835::<
                __Cr_vector_a38e9<T, allocator<T>>,
                allocator<__Cr_vector_a38e9<T, allocator<T>>>,
            >::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<__Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_vector_a38e9<T, allocator<T>>,
        >::__set_sentinel(
            v as *mut __Cr___split_buffer_size_layout_1fc79<
                __Cr___split_buffer_03b59<__Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            end,
        );
        __Cr___vector_layout_98835::<__Cr_vector_a38e9<T, allocator<T>>, allocator<__Cr_vector_a38e9<T, allocator<T>>>>::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<__Cr_vector_a38e9<T, allocator<T>>>>(&raw mut (*this).__layout_, v);
        end
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_emplace_back_T_1091_0cb4b(
        this: *mut Self,
        __args: *mut __Cr_vector_a38e9<T, allocator<T>>,
    ) -> *mut __Cr_vector_a38e9<T, allocator<T>>
    where
        __Cr___split_buffer_03b59<__Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<__Cr_vector_a38e9<T, allocator<T>>>>::__Cr_construct_T_T_T_361_26b4f::<T>(
                *__Cr___vector_layout_98835::<
                    __Cr_vector_a38e9<T, allocator<T>>,
                    allocator<__Cr_vector_a38e9<T, allocator<T>>>,
                >::__alloc(&raw mut (*this).__layout_),
                __Cr___vector_layout_98835::<
                    __Cr_vector_a38e9<T, allocator<T>>,
                    allocator<__Cr_vector_a38e9<T, allocator<T>>>,
                >::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __Cr___vector_layout_98835::<
                __Cr_vector_a38e9<T, allocator<T>>,
                allocator<__Cr_vector_a38e9<T, allocator<T>>>,
            >::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_T_1060_7d64b(this, __args);
        }
        __Cr___vector_layout_98835::<__Cr_vector_a38e9<T, allocator<T>>, allocator<__Cr_vector_a38e9<T, allocator<T>>>>::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_emplace_back_1091_22537(this: *mut Self) -> *mut __Cr_vector_a38e9<T, allocator<T>>
    where
        __Cr___split_buffer_03b59<__Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<__Cr_vector_a38e9<T, allocator<T>>>>::__Cr_construct_T_T_361_d3d7f(
                *__Cr___vector_layout_98835::<
                    __Cr_vector_a38e9<T, allocator<T>>,
                    allocator<__Cr_vector_a38e9<T, allocator<T>>>,
                >::__alloc(&raw mut (*this).__layout_),
                __Cr___vector_layout_98835::<
                    __Cr_vector_a38e9<T, allocator<T>>,
                    allocator<__Cr_vector_a38e9<T, allocator<T>>>,
                >::__end_ptr(&raw mut (*this).__layout_),
            );
            __Cr___vector_layout_98835::<
                __Cr_vector_a38e9<T, allocator<T>>,
                allocator<__Cr_vector_a38e9<T, allocator<T>>>,
            >::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_1060_5b38d(this);
        }
        __Cr___vector_layout_98835::<__Cr_vector_a38e9<T, allocator<T>>, allocator<__Cr_vector_a38e9<T, allocator<T>>>>::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_emplace_back_T_T_1091_f2dd7(
        this: *mut Self,
        __args: *mut *const T,
        __args_2: *mut *const T,
    ) -> *mut __Cr_vector_a38e9<T, allocator<T>>
    where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
        __Cr___split_buffer_03b59<__Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<__Cr_vector_a38e9<T, allocator<T>>>>::__Cr_construct_T_T_T_T_361_b2a29(
                *__Cr___vector_layout_98835::<
                    __Cr_vector_a38e9<T, allocator<T>>,
                    allocator<__Cr_vector_a38e9<T, allocator<T>>>,
                >::__alloc(&raw mut (*this).__layout_),
                __Cr___vector_layout_98835::<
                    __Cr_vector_a38e9<T, allocator<T>>,
                    allocator<__Cr_vector_a38e9<T, allocator<T>>>,
                >::__end_ptr(&raw mut (*this).__layout_),
                *__args,
                *__args_2,
            );
            __Cr___vector_layout_98835::<
                __Cr_vector_a38e9<T, allocator<T>>,
                allocator<__Cr_vector_a38e9<T, allocator<T>>>,
            >::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_T_T_1060_36503(this, __args, __args_2);
        }
        __Cr___vector_layout_98835::<__Cr_vector_a38e9<T, allocator<T>>, allocator<__Cr_vector_a38e9<T, allocator<T>>>>::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_emplace_back_T_1091_1836d(
        this: *mut Self,
        __args: *const __Cr_vector_a38e9<T, allocator<T>>,
    ) -> *mut __Cr_vector_a38e9<T, allocator<T>>
    where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
        __Cr___split_buffer_03b59<__Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<__Cr_vector_a38e9<T, allocator<T>>>>::__Cr_construct_T_T_T_361_bfeb7(
                *__Cr___vector_layout_98835::<
                    __Cr_vector_a38e9<T, allocator<T>>,
                    allocator<__Cr_vector_a38e9<T, allocator<T>>>,
                >::__alloc(&raw mut (*this).__layout_),
                __Cr___vector_layout_98835::<
                    __Cr_vector_a38e9<T, allocator<T>>,
                    allocator<__Cr_vector_a38e9<T, allocator<T>>>,
                >::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __Cr___vector_layout_98835::<
                __Cr_vector_a38e9<T, allocator<T>>,
                allocator<__Cr_vector_a38e9<T, allocator<T>>>,
            >::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_T_1060_3ae0b(this, __args);
        }
        __Cr___vector_layout_98835::<__Cr_vector_a38e9<T, allocator<T>>, allocator<__Cr_vector_a38e9<T, allocator<T>>>>::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __Cr_emplace_back_T_1091_95035(
        this: *mut Self,
        __args: *mut __Cr_vector_a38e9<T, allocator<T>>,
    ) -> *mut __Cr_vector_a38e9<T, allocator<T>>
    where
        __Cr___split_buffer_03b59<__Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<__Cr_vector_a38e9<T, allocator<T>>>>::__Cr_construct_T_T_T_361_1bd07(
                *__Cr___vector_layout_98835::<
                    __Cr_vector_a38e9<T, allocator<T>>,
                    allocator<__Cr_vector_a38e9<T, allocator<T>>>,
                >::__alloc(&raw mut (*this).__layout_),
                __Cr___vector_layout_98835::<
                    __Cr_vector_a38e9<T, allocator<T>>,
                    allocator<__Cr_vector_a38e9<T, allocator<T>>>,
                >::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __Cr___vector_layout_98835::<
                __Cr_vector_a38e9<T, allocator<T>>,
                allocator<__Cr_vector_a38e9<T, allocator<T>>>,
            >::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_T_1060_0b92f(this, __args);
        }
        __Cr___vector_layout_98835::<__Cr_vector_a38e9<T, allocator<T>>, allocator<__Cr_vector_a38e9<T, allocator<T>>>>::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_BigO {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_ctor_usize_44d9b(this: *mut Self, __n: usize) {
        (*this).__layout_ = __vector_layout_BigO_allocator_BigO::new();
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_BigO___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_BigO___destroy_vector>(
            &raw mut guard,
            vector_BigO___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_usize_abf5d(this, __n);
        }
        __exception_guard_noexceptions::<vector_BigO___destroy_vector>::__complete(&raw mut guard);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_abf5d(this: *mut Self, __n: usize) {
        let mut tx = vector_BigO__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const u32 != new_end {
            allocator_traits::<allocator<u32>>::__Cr_construct_T_T_361_d5989(
                *__vector_layout_BigO_allocator_BigO::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }
}

impl vector_JsType {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_ctor_usize_4b223(this: *mut Self, __n: usize) {
        (*this).__layout_ = __vector_layout_JsType_allocator_JsType::new();
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_JsType___destroy_vector>);
        __Cr___make_exception_guard_T_135_366b1::<vector_JsType___destroy_vector>(
            &raw mut guard,
            vector_JsType___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_cbe09(this, __n);
            Self::__Cr___construct_at_end_usize_8e571(this, __n);
        }
        __exception_guard_noexceptions::<vector_JsType___destroy_vector>::__complete(&raw mut guard);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_ctor_T_T_211_f6147(this: *mut Self, __first: *const u8, __last: *const u8) {
        (*this).__layout_ = __vector_layout_JsType_allocator_JsType::new();
        let n = __Cr_distance_T_T_73_8171f::<u8>(__first, __last) as usize;
        Self::__Cr___init_with_size_T_T_usize_630_b8b89(this, __first, __last, n);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_op_assign_T_dbf41(this: *mut Self, __il: initializer_list<u8>) -> *mut Self {
        Self::__Cr_assign_T_T_319_87c73(this, __il.begin(), __il.end());
        this
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_assign_T_T_319_87c73(this: *mut Self, __first: *const u8, __last: *const u8) {
        Self::__Cr___assign_with_size_T_T_isize_994_081d7(
            this,
            __first,
            __last,
            __Cr_distance_T_T_73_8171f::<u8>(__first, __last),
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_insert_T_T_3760f(
        this: *mut Self,
        __position: __wrap_iter<*const u8>,
        __x: *mut u8,
    ) -> __wrap_iter<*mut u8> {
        Self::__Cr_emplace_T_T_1147_1bc8d(this, __position, __x)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_insert_T_T_T_542_d2ea9(
        this: *mut Self,
        __position: __wrap_iter<*const u8>,
        __first: __wrap_iter<*mut u8>,
        __last: __wrap_iter<*mut u8>,
    ) -> __wrap_iter<*mut u8> {
        Self::__Cr___insert_with_size_T_T_T_isize_1240_83af7(
            this,
            __position,
            __first,
            __last,
            __Cr_distance_T_T_73_d2a2d::<u8>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn __Cr___insert_assign_n_unchecked_T_isize_T_677_ff71b(
        this: *mut Self,
        __first: __wrap_iter<*mut u8>,
        __n: isize,
        __position: *mut u8,
    ) {
        __Cr___copy_n_T_isize_T_35_7baa3(__first, __n, __position);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_8e571(this: *mut Self, __n: usize) {
        let mut tx = vector_JsType__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const u8 != new_end {
            allocator_traits::<allocator<u8>>::__Cr_construct_T_T_361_f9853(
                *__vector_layout_JsType_allocator_JsType::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___construct_at_end_T_T_usize_919_610c3(
        this: *mut Self,
        __first: __wrap_iter<*mut u8>,
        __last: __wrap_iter<*mut u8>,
        __n: usize,
    ) {
        let mut tx = vector_JsType__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __Cr___uninitialized_allocator_copy_T_T_T_T_370_b5289(
            *__vector_layout_JsType_allocator_JsType::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_op_assign_T_13919(this: *mut Self, __x: *const Self) -> *mut Self {
        if this as *const Self != __x {
            Self::__Cr_assign_T_T_319_87c73(
                this,
                __vector_layout_JsType_allocator_JsType::__begin_ptr_const(&raw const (*__x).__layout_),
                __vector_layout_JsType_allocator_JsType::__end_ptr_const(&raw const (*__x).__layout_),
            );
        }
        this
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___assign_with_size_T_T_isize_994_081d7(
        this: *mut Self,
        __first: *const u8,
        __last: *const u8,
        __n: isize,
    ) {
        let new_size = __n as usize;
        if new_size <= Self::capacity(this) {
            let size = Self::size(this);
            if new_size > size {
                let mid = __Cr___copy_n_T_isize_T_35_a3d21::<u8>(
                    __first,
                    size as isize,
                    __vector_layout_JsType_allocator_JsType::__begin_ptr(&raw mut (*this).__layout_),
                )
                .__in_;
                Self::__Cr___construct_at_end_T_T_usize_919_c9237(this, mid, __last, new_size.wrapping_sub(size));
            } else {
                let m = __Cr___copy_T_T_T_122_ea8e7::<u8>(
                    __first,
                    __last,
                    __vector_layout_JsType_allocator_JsType::__begin_ptr(&raw mut (*this).__layout_),
                )
                .__out_;
                Self::__destruct_at_end(this, m);
            }
        } else {
            Self::__Cr___vdeallocate_7c13d(this);
            Self::__Cr___vallocate_usize_cbe09(this, Self::__Cr___recommend_usize_const_c7cfd(this, new_size));
            Self::__Cr___construct_at_end_T_T_usize_919_c9237(this, __first, __last, new_size);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___move_range_T_T_T_02869(this: *mut Self, __from_s: *mut u8, __from_e: *mut u8, __to: *mut u8) {
        let old_last = __vector_layout_JsType_allocator_JsType::__end_ptr(&raw mut (*this).__layout_);
        let n: isize = rt::ptr_diff(old_last, __to);
        {
            let mut i = __from_s.offset(n);
            let mut tx =
                vector_JsType__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, rt::ptr_diff(__from_e, i) as usize);
            let _tx = rt::guard(&raw mut tx);
            let mut pos = tx.__pos_;
            while i < __from_e {
                allocator_traits::<allocator<u8>>::__Cr_construct_T_T_T_361_17111::<allocator<u8>, u8>(
                    *__vector_layout_JsType_allocator_JsType::__alloc(&raw mut (*this).__layout_),
                    pos,
                    *i,
                );
                i = i.add(1);
                pos = pos.add(1);
                tx.__pos_ = pos;
            }
        }
        __Cr_move_backward_T_T_T_128_cd9cb(__from_s, __from_s.offset(n), old_last);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_emplace_T_T_1147_1bc8d(
        this: *mut Self,
        __position: __wrap_iter<*const u8>,
        __args: *mut u8,
    ) -> __wrap_iter<*mut u8> {
        let mut p = __vector_layout_JsType_allocator_JsType::__begin_ptr(&raw mut (*this).__layout_)
            .offset(__Cr_op_sub_T_T_218_e6543::<u8>(__position, Self::begin(this)));
        if Self::size(this) != Self::capacity(this) {
            let end = __vector_layout_JsType_allocator_JsType::__end_ptr(&raw mut (*this).__layout_);
            if p == end {
                Self::__Cr___emplace_back_assume_capacity_T_473_f8b19(this, __args);
            } else {
                rt::local!(tmp, __temp_value<u8>);
                __temp_value::<u8>::__Cr_ctor_T_T_47_f69df(
                    tmp,
                    __vector_layout_JsType_allocator_JsType::__alloc(&raw mut (*this).__layout_),
                    *__args,
                );
                Self::__Cr___move_range_T_T_T_02869(this, p, end, p.add(1));
                *p = *__temp_value::<u8>::get(tmp);
            }
        } else {
            rt::local!(v, __Cr___split_buffer_03b59<u8>);
            __Cr___split_buffer_03b59::<u8>::__Cr_ctor_usize_usize_T_7c5bb(
                v,
                Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
                rt::ptr_diff(p, __vector_layout_JsType_allocator_JsType::__begin_ptr(&raw mut (*this).__layout_))
                    as usize,
                *__vector_layout_JsType_allocator_JsType::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __Cr___split_buffer_03b59::<u8>::__Cr_emplace_back_T_943_77523(v, __args);
            p = __vector_layout_JsType_allocator_JsType::__Cr___relocate_with_pivot_T_T_0a007(
                &raw mut (*this).__layout_,
                v,
                p,
            );
        }
        Self::__make_iter(this, p)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___insert_with_size_T_T_T_isize_1240_83af7(
        this: *mut Self,
        __position: __wrap_iter<*const u8>,
        __first: __wrap_iter<*mut u8>,
        __last: __wrap_iter<*mut u8>,
        __n: isize,
    ) -> __wrap_iter<*mut u8> {
        let mut p = __vector_layout_JsType_allocator_JsType::__begin_ptr(&raw mut (*this).__layout_)
            .offset(__Cr_op_sub_T_T_218_e6543::<u8>(__position, Self::begin(this)));
        if __n > 0 {
            if __n
                <= __vector_layout_JsType_allocator_JsType::__remaining_capacity(&raw const (*this).__layout_) as isize
            {
                let end = __vector_layout_JsType_allocator_JsType::__end_ptr(&raw mut (*this).__layout_);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = __Cr_next_T_isize_28_989f9::<u8>(__first, dx);
                    Self::__Cr___construct_at_end_T_T_usize_919_610c3(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__Cr___move_range_T_T_T_02869(this, p, old_last, p.offset(__n));
                        Self::__Cr___insert_assign_n_unchecked_T_isize_T_677_ff71b(this, __first, dx, p);
                    }
                } else {
                    Self::__Cr___move_range_T_T_T_02869(this, p, old_last, p.offset(__n));
                    Self::__Cr___insert_assign_n_unchecked_T_isize_T_677_ff71b(this, __first, __n, p);
                }
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<u8>);
                __Cr___split_buffer_03b59::<u8>::__Cr_ctor_usize_usize_T_7c5bb(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(__n as usize)),
                    rt::ptr_diff(p, __vector_layout_JsType_allocator_JsType::__begin_ptr(&raw mut (*this).__layout_))
                        as usize,
                    *__vector_layout_JsType_allocator_JsType::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<u8>::__Cr___construct_at_end_with_size_T_usize_796_9a187(
                    v,
                    __first,
                    __n as usize,
                );
                p = __vector_layout_JsType_allocator_JsType::__Cr___relocate_with_pivot_T_T_0a007(
                    &raw mut (*this).__layout_,
                    v,
                    p,
                );
            }
        }
        Self::__make_iter(this, p)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_resize_usize_cfbe3(this: *mut Self, __new_size: usize) {
        let current_size = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__Cr___construct_at_end_usize_8e571(this, __new_size.wrapping_sub(current_size));
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<u8>);
                __Cr___split_buffer_03b59::<u8>::__Cr_ctor_usize_usize_T_7c5bb(
                    v,
                    Self::__Cr___recommend_usize_const_c7cfd(this, __new_size),
                    current_size,
                    *__vector_layout_JsType_allocator_JsType::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<u8>::__Cr___construct_at_end_usize_ae2cd(
                    v,
                    __new_size.wrapping_sub(current_size),
                );
                __vector_layout_JsType_allocator_JsType::__Cr___relocate_T_9f4ef::<__Cr___split_buffer_03b59<u8>>(
                    &raw mut (*this).__layout_,
                    v,
                );
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end(
                this,
                __vector_layout_JsType_allocator_JsType::__begin_ptr(&raw mut (*this).__layout_).add(__new_size),
            );
        }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __Cr_vector_a38e9<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>> {
    #[inline]
    pub unsafe fn __Cr_ctor_usize_29615(this: *mut Self, __n: usize)
    where
        vector__ConstructTransaction<
            DirectHandleUnchecked<T>,
            allocator<DirectHandleUnchecked<T>>,
            __Cr_vector_a38e9<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>,
        >: rt::Destroy,
    {
        (*this).__layout_ =
            __Cr___vector_layout_98835::<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>::new();
        let mut guard = rt::room::<
            __exception_guard_noexceptions<
                vector___destroy_vector<
                    DirectHandleUnchecked<T>,
                    allocator<DirectHandleUnchecked<T>>,
                    __Cr_vector_a38e9<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>,
                >,
            >,
        >();
        __Cr___make_exception_guard_T_135_366b1::<
            vector___destroy_vector<
                DirectHandleUnchecked<T>,
                allocator<DirectHandleUnchecked<T>>,
                __Cr_vector_a38e9<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>,
            >,
        >(
            &raw mut guard,
            vector___destroy_vector::<
                DirectHandleUnchecked<T>,
                allocator<DirectHandleUnchecked<T>>,
                __Cr_vector_a38e9<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>,
            >::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_usize_bc09d(this, __n);
        }
        __exception_guard_noexceptions::<
            vector___destroy_vector<
                DirectHandleUnchecked<T>,
                allocator<DirectHandleUnchecked<T>>,
                __Cr_vector_a38e9<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>,
            >,
        >::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_bc09d(this: *mut Self, __n: usize)
    where
        vector__ConstructTransaction<
            DirectHandleUnchecked<T>,
            allocator<DirectHandleUnchecked<T>>,
            __Cr_vector_a38e9<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>,
        >: rt::Destroy,
    {
        let mut tx = vector__ConstructTransaction::<
            DirectHandleUnchecked<T>,
            allocator<DirectHandleUnchecked<T>>,
            __Cr_vector_a38e9<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>,
        >::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const DirectHandleUnchecked<T> != new_end {
            allocator_traits::<allocator<DirectHandleUnchecked<T>>>::__Cr_construct_T_T_361_448c3(
                *__Cr___vector_layout_98835::<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>::__alloc(
                    &raw mut (*this).__layout_,
                ),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }

    #[inline]
    pub unsafe fn __Cr_resize_usize_89393(this: *mut Self, __new_size: usize)
    where
        vector__ConstructTransaction<
            DirectHandleUnchecked<T>,
            allocator<DirectHandleUnchecked<T>>,
            __Cr_vector_a38e9<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>,
        >: rt::Destroy,
        __split_buffer__ConstructTransaction<
            DirectHandleUnchecked<T>,
            allocator<DirectHandleUnchecked<T>>,
            __Cr___split_buffer_03b59<DirectHandleUnchecked<T>>,
        >: rt::Destroy,
        __Cr___split_buffer_03b59<DirectHandleUnchecked<T>>: rt::Destroy,
    {
        let current_size = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__Cr___construct_at_end_usize_bc09d(this, __new_size.wrapping_sub(current_size));
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<DirectHandleUnchecked<T>>);
                __Cr___split_buffer_03b59::<DirectHandleUnchecked<T>>::__Cr_ctor_usize_usize_T_32af3(v, Self::__Cr___recommend_usize_const_c7cfd(this, __new_size), current_size, *__Cr___vector_layout_98835::<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>::__alloc(&raw mut (*this).__layout_));
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<DirectHandleUnchecked<T>>::__Cr___construct_at_end_usize_adb45(
                    v,
                    __new_size.wrapping_sub(current_size),
                );
                __Cr___vector_layout_98835::<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<DirectHandleUnchecked<T>>>(&raw mut (*this).__layout_, v);
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end(this, __Cr___vector_layout_98835::<DirectHandleUnchecked<T>, allocator<DirectHandleUnchecked<T>>>::__begin_ptr(&raw mut (*this).__layout_).add(__new_size));
        }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __Cr_vector_a38e9<LocalUnchecked<T>, allocator<LocalUnchecked<T>>> {
    #[inline]
    pub unsafe fn __Cr_ctor_usize_T_7d1c3(this: *mut Self, __n: usize, __a: allocator<LocalUnchecked<T>>)
    where
        vector__ConstructTransaction<
            LocalUnchecked<T>,
            allocator<LocalUnchecked<T>>,
            __Cr_vector_a38e9<LocalUnchecked<T>, allocator<LocalUnchecked<T>>>,
        >: rt::Destroy,
    {
        (*this).__layout_ =
            __Cr___vector_layout_98835::<LocalUnchecked<T>, allocator<LocalUnchecked<T>>>::__Cr_new_T_762a9(__a);
        let mut guard = rt::room::<
            __exception_guard_noexceptions<
                vector___destroy_vector<
                    LocalUnchecked<T>,
                    allocator<LocalUnchecked<T>>,
                    __Cr_vector_a38e9<LocalUnchecked<T>, allocator<LocalUnchecked<T>>>,
                >,
            >,
        >();
        __Cr___make_exception_guard_T_135_366b1::<
            vector___destroy_vector<
                LocalUnchecked<T>,
                allocator<LocalUnchecked<T>>,
                __Cr_vector_a38e9<LocalUnchecked<T>, allocator<LocalUnchecked<T>>>,
            >,
        >(
            &raw mut guard,
            vector___destroy_vector::<
                LocalUnchecked<T>,
                allocator<LocalUnchecked<T>>,
                __Cr_vector_a38e9<LocalUnchecked<T>, allocator<LocalUnchecked<T>>>,
            >::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_usize_940d1(this, __n);
        }
        __exception_guard_noexceptions::<
            vector___destroy_vector<
                LocalUnchecked<T>,
                allocator<LocalUnchecked<T>>,
                __Cr_vector_a38e9<LocalUnchecked<T>, allocator<LocalUnchecked<T>>>,
            >,
        >::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_940d1(this: *mut Self, __n: usize)
    where
        vector__ConstructTransaction<
            LocalUnchecked<T>,
            allocator<LocalUnchecked<T>>,
            __Cr_vector_a38e9<LocalUnchecked<T>, allocator<LocalUnchecked<T>>>,
        >: rt::Destroy,
    {
        let mut tx = vector__ConstructTransaction::<
            LocalUnchecked<T>,
            allocator<LocalUnchecked<T>>,
            __Cr_vector_a38e9<LocalUnchecked<T>, allocator<LocalUnchecked<T>>>,
        >::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const LocalUnchecked<T> != new_end {
            allocator_traits::<allocator<LocalUnchecked<T>>>::__Cr_construct_T_T_361_a7c09(
                *__Cr___vector_layout_98835::<LocalUnchecked<T>, allocator<LocalUnchecked<T>>>::__alloc(
                    &raw mut (*this).__layout_,
                ),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __Cr_vector_a38e9<SwissNameDictionary_Rehash_Entry<T>, allocator<SwissNameDictionary_Rehash_Entry<T>>> {
    #[inline]
    pub unsafe fn ctor_usize_Entry_ref(this: *mut Self, __n: usize, __x: *const SwissNameDictionary_Rehash_Entry<T>)
    where
        vector__ConstructTransaction<
            SwissNameDictionary_Rehash_Entry<T>,
            allocator<SwissNameDictionary_Rehash_Entry<T>>,
            __Cr_vector_a38e9<SwissNameDictionary_Rehash_Entry<T>, allocator<SwissNameDictionary_Rehash_Entry<T>>>,
        >: rt::Destroy,
    {
        (*this).__layout_ = __Cr___vector_layout_98835::<
            SwissNameDictionary_Rehash_Entry<T>,
            allocator<SwissNameDictionary_Rehash_Entry<T>>,
        >::new();
        let mut guard = rt::room::<
            __exception_guard_noexceptions<
                vector___destroy_vector<
                    SwissNameDictionary_Rehash_Entry<T>,
                    allocator<SwissNameDictionary_Rehash_Entry<T>>,
                    __Cr_vector_a38e9<
                        SwissNameDictionary_Rehash_Entry<T>,
                        allocator<SwissNameDictionary_Rehash_Entry<T>>,
                    >,
                >,
            >,
        >();
        __Cr___make_exception_guard_T_135_366b1::<
            vector___destroy_vector<
                SwissNameDictionary_Rehash_Entry<T>,
                allocator<SwissNameDictionary_Rehash_Entry<T>>,
                __Cr_vector_a38e9<SwissNameDictionary_Rehash_Entry<T>, allocator<SwissNameDictionary_Rehash_Entry<T>>>,
            >,
        >(
            &raw mut guard,
            vector___destroy_vector::<
                SwissNameDictionary_Rehash_Entry<T>,
                allocator<SwissNameDictionary_Rehash_Entry<T>>,
                __Cr_vector_a38e9<SwissNameDictionary_Rehash_Entry<T>, allocator<SwissNameDictionary_Rehash_Entry<T>>>,
            >::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_usize_T_68623(this, __n, __x);
        }
        __exception_guard_noexceptions::<
            vector___destroy_vector<
                SwissNameDictionary_Rehash_Entry<T>,
                allocator<SwissNameDictionary_Rehash_Entry<T>>,
                __Cr_vector_a38e9<SwissNameDictionary_Rehash_Entry<T>, allocator<SwissNameDictionary_Rehash_Entry<T>>>,
            >,
        >::__complete(&raw mut guard);
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    __Cr_vector_a38e9<
        DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_ctor_iterator_iterator_211_8dd11(
        this: *mut Self,
        __first: container_internal_raw_hash_set_iterator_4711d<
            FlatHashSetPolicy<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        >,
        __last: container_internal_raw_hash_set_iterator_4711d<
            FlatHashSetPolicy<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        >,
    ) where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
        vector__ConstructTransaction<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            __Cr_vector_a38e9<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            >,
        >: rt::Destroy,
    {
        (*this).__layout_ = __Cr___vector_layout_98835::<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        >::new();
        let n = distance_iterator::<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>(__first, __last) as usize;
        Self::__Cr___init_with_size_iterator_iterator_usize_630_907ab(this, __first, __last, n);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_2ce33(this: *mut Self) {
        vector___destroy_vector::<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            __Cr_vector_a38e9<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            >,
        >::__Cr_call_a0b0d(&mut vector___destroy_vector::<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            __Cr_vector_a38e9<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            >,
        >::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_cd193(this: *mut Self, __x: *const Self)
    where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
        vector__ConstructTransaction<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            __Cr_vector_a38e9<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            >,
        >: rt::Destroy,
    {
        (*this).__layout_ = __Cr___vector_layout_98835::<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        >::__Cr_new_T_3ed6f(allocator_traits::<
            allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        >::select_on_container_copy_construction(
            *__Cr___vector_layout_98835::<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            >::__alloc_const(&raw const (*__x).__layout_),
        ));
        Self::__Cr___init_with_size_T_T_usize_630_2ea97(
            this,
            __Cr___vector_layout_98835::<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            >::__begin_ptr_const(&raw const (*__x).__layout_),
            __Cr___vector_layout_98835::<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            >::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_T_ae72b(this: *mut Self, __x: *mut Self) -> *mut Self {
        Self::__Cr___move_assign_T_true_type_e83c5(this, __x, rt::zeroed!(integral_constant<bool>));
        this
    }

    #[inline]
    pub unsafe fn __Cr_push_back_T_65ee3(this: *mut Self, __x: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>)
    where
        __Cr___split_buffer_03b59<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>: rt::Destroy,
    {
        Self::__Cr_emplace_back_T_1091_ac05d(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_insert_T_T_T_542_e05e3(
        this: *mut Self,
        __position: __wrap_iter<*const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        __first: __wrap_iter<*const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        __last: __wrap_iter<*const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
    ) -> __wrap_iter<*mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>
    where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
        vector__ConstructTransaction<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            __Cr_vector_a38e9<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            >,
        >: rt::Destroy,
        __split_buffer__ConstructTransaction<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            __Cr___split_buffer_03b59<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        >: rt::Destroy,
        __Cr___split_buffer_03b59<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>: rt::Destroy,
    {
        Self::__Cr___insert_with_size_T_T_T_isize_1240_3b0e9(
            this,
            __position,
            __first,
            __last,
            __Cr_distance_T_T_73_c1179::<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn __Cr_clear_74d3f(this: *mut Self) {
        Self::__Cr___base_destruct_at_end_T_eaa4b(
            this,
            __Cr___vector_layout_98835::<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            >::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __Cr___init_with_size_iterator_iterator_usize_630_907ab(
        this: *mut Self,
        __first: container_internal_raw_hash_set_iterator_4711d<
            FlatHashSetPolicy<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        >,
        __last: container_internal_raw_hash_set_iterator_4711d<
            FlatHashSetPolicy<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        >,
        __n: usize,
    ) where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
        vector__ConstructTransaction<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            __Cr_vector_a38e9<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            >,
        >: rt::Destroy,
    {
        let mut guard = rt::room::<
            __exception_guard_noexceptions<
                vector___destroy_vector<
                    DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                    allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
                    __Cr_vector_a38e9<
                        DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                        allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
                    >,
                >,
            >,
        >();
        __Cr___make_exception_guard_T_135_366b1::<
            vector___destroy_vector<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
                __Cr_vector_a38e9<
                    DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                    allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
                >,
            >,
        >(
            &raw mut guard,
            vector___destroy_vector::<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
                __Cr_vector_a38e9<
                    DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                    allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
                >,
            >::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_iterator_iterator_usize_919_a13bb(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<
            vector___destroy_vector<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
                __Cr_vector_a38e9<
                    DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                    allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
                >,
            >,
        >::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __Cr___init_with_size_T_T_usize_630_2ea97(
        this: *mut Self,
        __first: *const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        __last: *const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        __n: usize,
    ) where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
        vector__ConstructTransaction<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            __Cr_vector_a38e9<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            >,
        >: rt::Destroy,
    {
        let mut guard = rt::room::<
            __exception_guard_noexceptions<
                vector___destroy_vector<
                    DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                    allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
                    __Cr_vector_a38e9<
                        DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                        allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
                    >,
                >,
            >,
        >();
        __Cr___make_exception_guard_T_135_366b1::<
            vector___destroy_vector<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
                __Cr_vector_a38e9<
                    DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                    allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
                >,
            >,
        >(
            &raw mut guard,
            vector___destroy_vector::<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
                __Cr_vector_a38e9<
                    DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                    allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
                >,
            >::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_T_T_usize_919_bf43b(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<
            vector___destroy_vector<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
                __Cr_vector_a38e9<
                    DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                    allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
                >,
            >,
        >::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __Cr___insert_assign_n_unchecked_T_isize_T_677_371b3(
        this: *mut Self,
        __first: __wrap_iter<*const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        __n: isize,
        __position: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    ) where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        __Cr___copy_n_T_isize_T_35_ee383::<T>(__first, __n, __position);
    }

    #[inline]
    pub unsafe fn __Cr___base_destruct_at_end_T_eaa4b(
        this: *mut Self,
        __new_last: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    ) {
        let mut soon_to_be_end = __Cr___vector_layout_98835::<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        >::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>>::__Cr_destroy_T_T_372_6c20b(*__Cr___vector_layout_98835::<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>, allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>>::__alloc(&raw mut (*this).__layout_), soon_to_be_end);
        }
        __Cr___vector_layout_98835::<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        >::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __Cr___vdeallocate_e56f1(this: *mut Self) {
        if !__Cr___vector_layout_98835::<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        >::__begin_ptr(&raw mut (*this).__layout_)
        .is_null()
        {
            Self::__Cr_clear_74d3f(this);
            allocator_traits::<allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>>::__Cr_deallocate_T_T_usize_3a201(__Cr___vector_layout_98835::<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>, allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>>::__alloc(&raw mut (*this).__layout_), __Cr___vector_layout_98835::<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>, allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>>::__begin_ptr(&raw mut (*this).__layout_), Self::capacity(this));
            __Cr___vector_layout_98835::<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            >::__reset_without_allocator(&raw mut (*this).__layout_);
        }
    }

    #[inline]
    pub unsafe fn __Cr___construct_at_end_iterator_iterator_usize_919_a13bb(
        this: *mut Self,
        __first: container_internal_raw_hash_set_iterator_4711d<
            FlatHashSetPolicy<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        >,
        __last: container_internal_raw_hash_set_iterator_4711d<
            FlatHashSetPolicy<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        >,
        __n: usize,
    ) where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
        vector__ConstructTransaction<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            __Cr_vector_a38e9<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            >,
        >: rt::Destroy,
    {
        let mut tx = vector__ConstructTransaction::<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            __Cr_vector_a38e9<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            >,
        >::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __Cr___uninitialized_allocator_copy_T_iterator_iterator_T_370_8f58f::<T>(
            __Cr___vector_layout_98835::<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            >::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_at_end_T_T_usize_919_bf43b(
        this: *mut Self,
        __first: *const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        __last: *const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        __n: usize,
    ) where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
        vector__ConstructTransaction<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            __Cr_vector_a38e9<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            >,
        >: rt::Destroy,
    {
        let mut tx = vector__ConstructTransaction::<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            __Cr_vector_a38e9<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            >,
        >::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __Cr___uninitialized_allocator_copy_T_T_T_T_370_50ef7::<T>(
            __Cr___vector_layout_98835::<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            >::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_at_end_T_T_usize_919_c8e3f(
        this: *mut Self,
        __first: __wrap_iter<*const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        __last: __wrap_iter<*const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        __n: usize,
    ) where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
        vector__ConstructTransaction<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            __Cr_vector_a38e9<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            >,
        >: rt::Destroy,
    {
        let mut tx = vector__ConstructTransaction::<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            __Cr_vector_a38e9<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            >,
        >::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __Cr___uninitialized_allocator_copy_T_T_T_T_370_bab19::<T>(
            __Cr___vector_layout_98835::<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            >::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __Cr___move_assign_T_true_type_e83c5(this: *mut Self, __c: *mut Self, p2: integral_constant<bool>) {
        Self::__Cr___vdeallocate_e56f1(this);
        Self::__move_assign_alloc(this, __c); // this can throw
        __Cr___vector_layout_98835::<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        >::__move_assign_without_allocator(&raw mut (*this).__layout_, &raw mut (*__c).__layout_);
    }

    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_T_1060_9885d(
        this: *mut Self,
        __args: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    ) -> *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>
    where
        __Cr___split_buffer_03b59<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>: rt::Destroy,
    {
        rt::local!(v, __Cr___split_buffer_03b59<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>);
        __Cr___split_buffer_03b59::<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__Cr___vector_layout_98835::<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            >::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        >::end(
            v as *mut __Cr___split_buffer_size_layout_1fc79<
                __Cr___split_buffer_03b59<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            >,
        );
        allocator_traits::<allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>>::__Cr_construct_T_T_T_361_2ab55(*__Cr___vector_layout_98835::<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>, allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>>::__alloc(&raw mut (*this).__layout_), end, __args);
        end = end.add(1);
        __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        >::__set_sentinel(
            v as *mut __Cr___split_buffer_size_layout_1fc79<
                __Cr___split_buffer_03b59<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            >,
            end,
        );
        __Cr___vector_layout_98835::<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        >::__Cr___relocate_T_7a3e7(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_T_1091_ac05d(
        this: *mut Self,
        __args: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    ) -> *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>
    where
        __Cr___split_buffer_03b59<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>: rt::Destroy,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>>::__Cr_construct_T_T_T_361_2ab55(*__Cr___vector_layout_98835::<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>, allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>>::__alloc(&raw mut (*this).__layout_), __Cr___vector_layout_98835::<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>, allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>>::__end_ptr(&raw mut (*this).__layout_), __args);
            __Cr___vector_layout_98835::<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            >::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_T_1060_9885d(this, __args);
        }
        __Cr___vector_layout_98835::<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        >::__end_ptr(&raw mut (*this).__layout_)
        .sub(1)
    }

    #[inline]
    pub unsafe fn __Cr___move_range_T_T_T_a11bd(
        this: *mut Self,
        __from_s: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        __from_e: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        __to: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    ) where
        vector__ConstructTransaction<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            __Cr_vector_a38e9<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            >,
        >: rt::Destroy,
    {
        let old_last = __Cr___vector_layout_98835::<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        >::__end_ptr(&raw mut (*this).__layout_);
        let n: isize = rt::ptr_diff(old_last, __to);
        {
            let mut i = __from_s.offset(n);
            let mut tx = vector__ConstructTransaction::<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
                __Cr_vector_a38e9<
                    DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                    allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
                >,
            >::__Cr_new_T_usize_f0ae5(this, rt::ptr_diff(__from_e, i) as usize);
            let _tx = rt::guard(&raw mut tx);
            let mut pos = tx.__pos_;
            while i < __from_e {
                allocator_traits::<allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>>::__Cr_construct_T_T_T_361_2ab55(*__Cr___vector_layout_98835::<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>, allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>>::__alloc(&raw mut (*this).__layout_), pos, i);
                i = i.add(1);
                pos = pos.add(1);
                tx.__pos_ = pos;
            }
        }
        __Cr_move_backward_T_T_T_128_7798d::<T>(__from_s, __from_s.offset(n), old_last);
    }

    #[inline]
    pub unsafe fn __Cr___insert_with_size_T_T_T_isize_1240_3b0e9(
        this: *mut Self,
        __position: __wrap_iter<*const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        __first: __wrap_iter<*const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        __last: __wrap_iter<*const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        __n: isize,
    ) -> __wrap_iter<*mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>
    where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
        vector__ConstructTransaction<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            __Cr_vector_a38e9<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            >,
        >: rt::Destroy,
        __split_buffer__ConstructTransaction<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            __Cr___split_buffer_03b59<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        >: rt::Destroy,
        __Cr___split_buffer_03b59<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>: rt::Destroy,
    {
        let mut p = __Cr___vector_layout_98835::<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        >::__begin_ptr(&raw mut (*this).__layout_)
        .offset(__Cr_op_sub_T_T_218_e6543::<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>(
            __position,
            Self::begin(this),
        ));
        if __n > 0 {
            if __n
                <= __Cr___vector_layout_98835::<
                    DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                    allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
                >::__remaining_capacity(&raw const (*this).__layout_) as isize
            {
                let end = __Cr___vector_layout_98835::<
                    DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                    allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
                >::__end_ptr(&raw mut (*this).__layout_);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m =
                        __Cr_next_T_isize_28_0b063::<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>(__first, dx);
                    Self::__Cr___construct_at_end_T_T_usize_919_c8e3f(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__Cr___move_range_T_T_T_a11bd(this, p, old_last, p.offset(__n));
                        Self::__Cr___insert_assign_n_unchecked_T_isize_T_677_371b3(this, __first, dx, p);
                    }
                } else {
                    Self::__Cr___move_range_T_T_T_a11bd(this, p, old_last, p.offset(__n));
                    Self::__Cr___insert_assign_n_unchecked_T_isize_T_677_371b3(this, __first, __n, p);
                }
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>);
                __Cr___split_buffer_03b59::<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>::__Cr_ctor_usize_usize_T_32af3(v, Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(__n as usize)), rt::ptr_diff(p, __Cr___vector_layout_98835::<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>, allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>>::__begin_ptr(&raw mut (*this).__layout_)) as usize, *__Cr___vector_layout_98835::<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>, allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>>::__alloc(&raw mut (*this).__layout_));
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>::__Cr___construct_at_end_with_size_T_usize_796_ff545(v, __first, __n as usize);
                p = __Cr___vector_layout_98835::<
                    DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                    allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
                >::__Cr___relocate_with_pivot_T_T_a6d11(&raw mut (*this).__layout_, v, p);
            }
        }
        Self::__make_iter(this, p)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector___destroy_vector<_Tp, _Allocator, T> {
    pub __vec_: *mut T,
    pub _of: std::marker::PhantomData<(_Tp, _Allocator)>,
}

#[cfg(feature = "unittests")]
pub type __Cr_vector_Chunk___destroy_vector_08623 =
    vector___destroy_vector<ChunkSource_Chunk, allocator<ChunkSource_Chunk>, __Cr_vector_Chunk_1a623>;

#[cfg(feature = "cctest")]
pub type vector_4d61___destroy_vector = vector___destroy_vector<
    DefineNamedOwnICInterceptorConfig,
    allocator<DefineNamedOwnICInterceptorConfig>,
    vector_4d61,
>;

#[cfg(feature = "redline")]
pub type vector_Accessor___destroy_vector =
    vector___destroy_vector<GenReturnOverride_Accessor, allocator<GenReturnOverride_Accessor>, vector_Accessor>;

#[cfg(feature = "redline")]
pub type vector_Candidate___destroy_vector = vector___destroy_vector<
    CodeGen_BooleanMethodCall_Candidate,
    allocator<CodeGen_BooleanMethodCall_Candidate>,
    vector_Candidate,
>;

#[cfg(feature = "cctest")]
pub type vector_DynamicScriptCompiledEvent___destroy_vector = vector___destroy_vector<
    DynamicScriptCompiledEvent,
    allocator<DynamicScriptCompiledEvent>,
    vector_DynamicScriptCompiledEvent,
>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Entry___destroy_vector_67069 = vector___destroy_vector<
    SwissNameDictionary_Rehash_Entry<LocalIsolate>,
    allocator<SwissNameDictionary_Rehash_Entry<LocalIsolate>>,
    __Cr_vector_Entry_489b9,
>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Entry___destroy_vector_b839a =
    vector___destroy_vector<FastIterateArray_Entry, allocator<FastIterateArray_Entry>, __Cr_vector_Entry_7506d>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Entry___destroy_vector_bc125 = vector___destroy_vector<
    SwissNameDictionary_Rehash_Entry<Isolate>,
    allocator<SwissNameDictionary_Rehash_Entry<Isolate>>,
    __Cr_vector_Entry_ee66f,
>;

#[cfg(feature = "shell")]
pub type vector_ExecutionItem___destroy_vector = vector___destroy_vector<
    TryExecuteBundle_ExecutionItem,
    allocator<TryExecuteBundle_ExecutionItem>,
    vector_ExecutionItem,
>;

#[cfg(feature = "unittests")]
pub type vector_GenerationLimit___destroy_vector = vector___destroy_vector<
    Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
    allocator<Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit>,
    vector_GenerationLimit,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_Value___destroy_vector_8f960 =
    vector___destroy_vector<Value, allocator<Value>, __Cr_vector_Value_e452e>;

#[cfg(feature = "unittests")]
pub type vector_LastEdgeAndCounter___destroy_vector = vector___destroy_vector<
    RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
    allocator<RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter>,
    vector_LastEdgeAndCounter,
>;

#[cfg(feature = "v8")]
pub type vector_LoopHeader___destroy_vector = vector___destroy_vector<
    RawMachineAssembler_MakeReschedulable_LoopHeader,
    allocator<RawMachineAssembler_MakeReschedulable_LoopHeader>,
    vector_LoopHeader,
>;

#[cfg(feature = "unittests")]
pub type vector_OldLimit___destroy_vector = vector___destroy_vector<
    HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
    allocator<HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit>,
    vector_OldLimit,
>;

#[cfg(feature = "cctest")]
pub type vector_PersistentScriptData___destroy_vector =
    vector___destroy_vector<PersistentScriptData, allocator<PersistentScriptData>, vector_PersistentScriptData>;

#[cfg(feature = "redline")]
pub type vector_Receiver___destroy_vector =
    vector___destroy_vector<GenReturnOverride_Receiver, allocator<GenReturnOverride_Receiver>, vector_Receiver>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_TestCase___destroy_vector_29e7c = vector___destroy_vector<
    EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
    allocator<EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase>,
    __Cr_vector_TestCase_af2b2,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_TestCase___destroy_vector_e8d2e = vector___destroy_vector<
    EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
    allocator<EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase>,
    __Cr_vector_TestCase_dd348,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_TestCase___destroy_vector_a8df2 = vector___destroy_vector<
    EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
    allocator<EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase>,
    __Cr_vector_TestCase_a292e,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_TestCase___destroy_vector_4914d = vector___destroy_vector<
    EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
    allocator<EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase>,
    __Cr_vector_TestCase_9bb8e,
>;

#[cfg(feature = "unittests")]
pub type vector_Wrapped_574a___destroy_vector = vector___destroy_vector<
    StrongRootAllocatorTest_VectorOfStructNotRetained_Test_TestBody_Wrapped,
    StrongRootAllocator<StrongRootAllocatorTest_VectorOfStructNotRetained_Test_TestBody_Wrapped>,
    vector_Wrapped_574a,
>;

#[cfg(feature = "unittests")]
pub type vector_YoungLimit___destroy_vector = vector___destroy_vector<
    HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
    allocator<HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit>,
    vector_YoungLimit,
>;

#[cfg(feature = "v8")]
pub type vector_StackTraceDebugDetails___destroy_vector =
    vector___destroy_vector<StackTraceDebugDetails, allocator<StackTraceDebugDetails>, vector_StackTraceDebugDetails>;

#[cfg(feature = "unittests")]
pub type vector_UnrecognizedFlag___destroy_vector =
    vector___destroy_vector<UnrecognizedFlag, allocator<UnrecognizedFlag>, vector_UnrecognizedFlag>;

#[cfg(feature = "benchmarks")]
pub type vector_Run___destroy_vector =
    vector___destroy_vector<BenchmarkReporter_Run, allocator<BenchmarkReporter_Run>, vector_Run>;

pub type vector_BigO___destroy_vector = vector___destroy_vector<u32, allocator<u32>, vector_BigO>;

#[cfg(feature = "benchmarks")]
pub type vector_CacheInfo___destroy_vector =
    vector___destroy_vector<CPUInfo_CacheInfo, allocator<CPUInfo_CacheInfo>, vector_CacheInfo>;

#[cfg(feature = "benchmarks")]
pub type vector_BenchmarkInstance___destroy_vector =
    vector___destroy_vector<BenchmarkInstance, allocator<BenchmarkInstance>, vector_BenchmarkInstance>;

#[cfg(feature = "benchmarks")]
pub type vector_BenchmarkRunner___destroy_vector =
    vector___destroy_vector<BenchmarkRunner, allocator<BenchmarkRunner>, vector_BenchmarkRunner>;

#[cfg(feature = "benchmarks")]
pub type vector_Statistics___destroy_vector =
    vector___destroy_vector<Statistics, allocator<Statistics>, vector_Statistics>;

pub type vector_i8_ptr___destroy_vector = vector___destroy_vector<*mut i8, allocator<*mut i8>, vector_i8_ptr>;

pub type vector_i8___destroy_vector = vector___destroy_vector<i8, allocator<i8>, vector_i8>;

pub type vector_u16___destroy_vector = vector___destroy_vector<u16, allocator<u16>, vector_u16>;

#[cfg(feature = "cctest")]
pub type vector_const_RegisterThreadedTest_ptr___destroy_vector = vector___destroy_vector<
    *const RegisterThreadedTest,
    allocator<*const RegisterThreadedTest>,
    vector_const_RegisterThreadedTest_ptr,
>;

pub type vector_const_i8_ptr___destroy_vector =
    vector___destroy_vector<*const i8, allocator<*const i8>, vector_const_i8_ptr>;

#[cfg(feature = "v8")]
pub type vector_const_HeapObjectHeader_ptr___destroy_vector = vector___destroy_vector<
    *const HeapObjectHeader,
    allocator<*const HeapObjectHeader>,
    vector_const_HeapObjectHeader_ptr,
>;

#[cfg(feature = "redline")]
pub type vector_const_ViewInfo_ptr___destroy_vector =
    vector___destroy_vector<*const ViewInfo, allocator<*const ViewInfo>, vector_const_ViewInfo_ptr>;

#[cfg(feature = "redline")]
pub type vector_const_BuiltinGlobal_ptr___destroy_vector =
    vector___destroy_vector<*const BuiltinGlobal, allocator<*const BuiltinGlobal>, vector_const_BuiltinGlobal_ptr>;

#[cfg(feature = "redline")]
pub type vector_const_Component_ptr___destroy_vector =
    vector___destroy_vector<*const Component, allocator<*const Component>, vector_const_Component_ptr>;

#[cfg(feature = "redline")]
pub type vector_const_KnownKey_ptr___destroy_vector =
    vector___destroy_vector<*const KnownKey, allocator<*const KnownKey>, vector_const_KnownKey_ptr>;

#[cfg(feature = "redline")]
pub type vector_const_PrivateName_ptr___destroy_vector =
    vector___destroy_vector<*const PrivateName, allocator<*const PrivateName>, vector_const_PrivateName_ptr>;

#[cfg(feature = "redline")]
pub type vector_const_Program_ptr___destroy_vector =
    vector___destroy_vector<*const Program, allocator<*const Program>, vector_const_Program_ptr>;

#[cfg(feature = "redline")]
pub type vector_const_Tunable_ptr___destroy_vector =
    vector___destroy_vector<*const Tunable, allocator<*const Tunable>, vector_const_Tunable_ptr>;

#[cfg(feature = "redline")]
pub type vector_const_Variable_ptr___destroy_vector =
    vector___destroy_vector<*const Variable, allocator<*const Variable>, vector_const_Variable_ptr>;

#[cfg(feature = "torque_base")]
pub type vector_const_JsonObject_ptr___destroy_vector =
    vector___destroy_vector<*const JsonObject, allocator<*const JsonObject>, vector_const_JsonObject_ptr>;

pub type vector_const_string_ptr___destroy_vector =
    vector___destroy_vector<*const basic_string<i8>, allocator<*const basic_string<i8>>, vector_const_string_ptr>;

#[cfg(feature = "unittests")]
pub type vector_b99f___destroy_vector =
    vector___destroy_vector<*const MatcherDescriberInterface, allocator<*const MatcherDescriberInterface>, vector_b99f>;

#[cfg(feature = "unittests")]
pub type vector_const_TestInfo_ptr___destroy_vector =
    vector___destroy_vector<*const TestInfo, allocator<*const TestInfo>, vector_const_TestInfo_ptr>;

#[cfg(feature = "testing")]
pub type vector_const_ExpectationBase_ptr___destroy_vector = vector___destroy_vector<
    *const ExpectationBase,
    allocator<*const ExpectationBase>,
    vector_const_ExpectationBase_ptr,
>;

#[cfg(feature = "v8")]
pub type vector_const_CpuProfileNode_ptr___destroy_vector =
    vector___destroy_vector<*const CpuProfileNode, allocator<*const CpuProfileNode>, vector_const_CpuProfileNode_ptr>;

#[cfg(feature = "v8")]
pub type vector_1de1___destroy_vector =
    vector___destroy_vector<*const TemplateHashMapEntry_d008, allocator<*const TemplateHashMapEntry_d008>, vector_1de1>;

#[cfg(feature = "unittests")]
pub type vector_d269___destroy_vector =
    vector___destroy_vector<*const SnapshotSourceScopeData, allocator<*const SnapshotSourceScopeData>, vector_d269>;

#[cfg(feature = "unittests")]
pub type vector_const_HeapGraphEdge_ptr___destroy_vector =
    vector___destroy_vector<*const HeapGraphEdge, allocator<*const HeapGraphEdge>, vector_const_HeapGraphEdge_ptr>;

#[cfg(feature = "v8")]
pub type vector_const_ProfileNode_ptr___destroy_vector =
    vector___destroy_vector<*const ProfileNode, allocator<*const ProfileNode>, vector_const_ProfileNode_ptr>;

#[cfg(feature = "v8")]
pub type vector_const_CompilationDependency_ptr___destroy_vector = vector___destroy_vector<
    *const CompilationDependency,
    allocator<*const CompilationDependency>,
    vector_const_CompilationDependency_ptr,
>;

#[cfg(feature = "unittests")]
pub type vector_const_Operator_ptr___destroy_vector =
    vector___destroy_vector<*const Operator, allocator<*const Operator>, vector_const_Operator_ptr>;

#[cfg(feature = "v8")]
pub type vector_const_NodeBase_ptr___destroy_vector =
    vector___destroy_vector<*const NodeBase, allocator<*const NodeBase>, vector_const_NodeBase_ptr>;

#[cfg(feature = "v8")]
pub type vector_const_VirtualObject_ptr___destroy_vector =
    vector___destroy_vector<*const VirtualObject, allocator<*const VirtualObject>, vector_const_VirtualObject_ptr>;

#[cfg(feature = "torque_base")]
pub type vector_const_AggregateType_ptr___destroy_vector =
    vector___destroy_vector<*const AggregateType, allocator<*const AggregateType>, vector_const_AggregateType_ptr>;

#[cfg(feature = "torque_base")]
pub type vector_const_BuiltinPointerType_ptr___destroy_vector = vector___destroy_vector<
    *const BuiltinPointerType,
    allocator<*const BuiltinPointerType>,
    vector_const_BuiltinPointerType_ptr,
>;

#[cfg(feature = "torque_base")]
pub type vector_const_ClassType_ptr___destroy_vector =
    vector___destroy_vector<*const ClassType, allocator<*const ClassType>, vector_const_ClassType_ptr>;

#[cfg(feature = "torque_base")]
pub type vector_const_ExternMacro_ptr___destroy_vector =
    vector___destroy_vector<*const ExternMacro, allocator<*const ExternMacro>, vector_const_ExternMacro_ptr>;

#[cfg(feature = "torque_base")]
pub type vector_const_Item_ptr___destroy_vector =
    vector___destroy_vector<*const Item, allocator<*const Item>, vector_const_Item_ptr>;

#[cfg(feature = "torque_base")]
pub type vector_const_Type_ptr___destroy_vector =
    vector___destroy_vector<*const Type, allocator<*const Type>, vector_const_Type_ptr>;

#[cfg(feature = "unittests")]
pub type vector_const_SubType_ptr___destroy_vector =
    vector___destroy_vector<*const SubType, allocator<*const SubType>, vector_const_SubType_ptr>;

pub type vector_const_void_ptr___destroy_vector =
    vector___destroy_vector<*const rt::c_void, allocator<*const rt::c_void>, vector_const_void_ptr>;

#[cfg(feature = "v8")]
pub type vector_CustomSpaceIndex___destroy_vector =
    vector___destroy_vector<CustomSpaceIndex, allocator<CustomSpaceIndex>, vector_CustomSpaceIndex>;

#[cfg(feature = "v8")]
pub type vector_ObjectStatsEntry___destroy_vector = vector___destroy_vector<
    HeapStatistics_ObjectStatsEntry,
    allocator<HeapStatistics_ObjectStatsEntry>,
    vector_ObjectStatsEntry,
>;

#[cfg(feature = "v8")]
pub type vector_PageStatistics___destroy_vector = vector___destroy_vector<
    HeapStatistics_PageStatistics,
    allocator<HeapStatistics_PageStatistics>,
    vector_PageStatistics,
>;

#[cfg(feature = "v8")]
pub type vector_SpaceStatistics___destroy_vector = vector___destroy_vector<
    HeapStatistics_SpaceStatistics,
    allocator<HeapStatistics_SpaceStatistics>,
    vector_SpaceStatistics,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_Block___destroy_vector_2ace4 =
    vector___destroy_vector<Block, allocator<Block>, __Cr_vector_Block_04348>;

#[cfg(feature = "v8")]
pub type SpaceStates___destroy_vector = vector___destroy_vector<SweepingState, allocator<SweepingState>, SpaceStates>;

#[cfg(feature = "v8")]
pub type vector_SweptPageState___destroy_vector = vector___destroy_vector<
    SweepingState_SweptPageState,
    allocator<SweepingState_SweptPageState>,
    vector_SweptPageState,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_Allocation___destroy_vector_3b023 = vector___destroy_vector<
    TestAllocationSampler_Allocation,
    allocator<TestAllocationSampler_Allocation>,
    __Cr_vector_Allocation_f5873,
>;

#[cfg(feature = "v8")]
pub type vector_BasePage_ptr___destroy_vector =
    vector___destroy_vector<*mut BasePage, allocator<*mut BasePage>, vector_BasePage_ptr>;

#[cfg(feature = "unittests")]
pub type vector_2e1d___destroy_vector = vector___destroy_vector<
    BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>,
    allocator_375c,
    vector_2e1d,
>;

#[cfg(feature = "unittests")]
pub type vector_9c23___destroy_vector = vector___destroy_vector<
    BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>,
    allocator_3db1,
    vector_9c23,
>;

#[cfg(feature = "unittests")]
pub type vector_646c___destroy_vector =
    vector___destroy_vector<BasicMember_const_GCed_a77d, allocator<BasicMember_const_GCed_a77d>, vector_646c>;

#[cfg(feature = "unittests")]
pub type vector_f5f1___destroy_vector =
    vector___destroy_vector<BasicPersistent<GCed, StrongPersistentPolicy>, allocator_ce71, vector_f5f1>;

#[cfg(feature = "unittests")]
pub type vector_00e3___destroy_vector =
    vector___destroy_vector<BasicPersistent<GCed, WeakPersistentPolicy>, allocator_75ea, vector_00e3>;

#[cfg(feature = "unittests")]
pub type vector_f70f___destroy_vector =
    vector___destroy_vector<BasicPersistent_GCed_131072_161b, allocator<BasicPersistent_GCed_131072_161b>, vector_f70f>;

#[cfg(feature = "unittests")]
pub type vector_8f3c___destroy_vector = vector___destroy_vector<
    BasicPersistent_GCed_240_StrongPersistentPolicy,
    allocator<BasicPersistent_GCed_240_StrongPersistentPolicy>,
    vector_8f3c,
>;

#[cfg(feature = "unittests")]
pub type vector_f974___destroy_vector = vector___destroy_vector<
    BasicPersistent_GCed_8_StrongPersistentPolicy,
    allocator<BasicPersistent_GCed_8_StrongPersistentPolicy>,
    vector_f974,
>;

#[cfg(feature = "unittests")]
pub type vector_c9e5___destroy_vector =
    vector___destroy_vector<BasicPersistent<EphemeronKey, StrongPersistentPolicy>, allocator_77ff, vector_c9e5>;

#[cfg(feature = "v8")]
pub type vector_fc75___destroy_vector =
    vector___destroy_vector<BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>, allocator_1ee2, vector_fc75>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Block___destroy_vector_4ae87 =
    vector___destroy_vector<FreeList_Block, allocator<FreeList_Block>, __Cr_vector_Block_6f0df>;

#[cfg(feature = "unittests")]
pub type vector_HeapObjectHeader_ptr___destroy_vector =
    vector___destroy_vector<*mut HeapObjectHeader, allocator<*mut HeapObjectHeader>, vector_HeapObjectHeader_ptr>;

#[cfg(feature = "v8")]
pub type vector_MoveListener_ptr___destroy_vector =
    vector___destroy_vector<*mut MoveListener, allocator<*mut MoveListener>, vector_MoveListener_ptr>;

#[cfg(feature = "v8")]
pub type __Cr_vector_NormalPage_ptr___destroy_vector_43745 =
    vector___destroy_vector<*mut NormalPage, allocator<*mut NormalPage>, __Cr_vector_NormalPage_ptr_9e04b>;

#[cfg(feature = "v8")]
pub type vector_NormalPageSpace_ptr___destroy_vector =
    vector___destroy_vector<*mut NormalPageSpace, allocator<*mut NormalPageSpace>, vector_NormalPageSpace_ptr>;

#[cfg(feature = "v8")]
pub type vector_PageMemoryRegion_ptr___destroy_vector =
    vector___destroy_vector<*mut PageMemoryRegion, allocator<*mut PageMemoryRegion>, vector_PageMemoryRegion_ptr>;

#[cfg(feature = "v8")]
pub type vector_PreFinalizer___destroy_vector =
    vector___destroy_vector<PreFinalizer, allocator<PreFinalizer>, vector_PreFinalizer>;

#[cfg(feature = "v8")]
pub type vector_AllocationObserver_ptr___destroy_vector = vector___destroy_vector<
    *mut StatsCollector_AllocationObserver,
    allocator<*mut StatsCollector_AllocationObserver>,
    vector_AllocationObserver_ptr,
>;

#[cfg(feature = "v8")]
pub type vector_064c___destroy_vector = vector___destroy_vector<
    *mut Sweeper_SweepingOnMutatorThreadObserver,
    allocator<*mut Sweeper_SweepingOnMutatorThreadObserver>,
    vector_064c,
>;

pub type vector_f64___destroy_vector = vector___destroy_vector<f64, allocator<f64>, vector_f64>;

pub type vector_f32___destroy_vector = vector___destroy_vector<f32, allocator<f32>, vector_f32>;

#[cfg(feature = "unittests")]
pub type vector_CopyableAny___destroy_vector =
    vector___destroy_vector<CopyableAny, allocator<CopyableAny>, vector_CopyableAny>;

#[cfg(feature = "unittests")]
pub type vector_DictionaryEntry_string___destroy_vector = vector___destroy_vector<
    DictionaryEntry<basic_string<i8>>,
    allocator_DictionaryEntry_string,
    vector_DictionaryEntry_string,
>;

#[cfg(feature = "unittests")]
pub type vector_DictionaryEntry_vector_i32___destroy_vector = vector___destroy_vector<
    DictionaryEntry<vector_i32>,
    allocator<DictionaryEntry<vector_i32>>,
    vector_DictionaryEntry_vector_i32,
>;

#[cfg(feature = "unittests")]
pub type vector_DictionaryEntry_vector_u8___destroy_vector = vector___destroy_vector<
    DictionaryEntry<vector_JsType>,
    allocator<DictionaryEntry<vector_JsType>>,
    vector_DictionaryEntry_vector_u8,
>;

#[cfg(feature = "unittests")]
pub type vector_DictionaryEntry_vector_u16___destroy_vector = vector___destroy_vector<
    DictionaryEntry<vector_u16>,
    allocator<DictionaryEntry<vector_u16>>,
    vector_DictionaryEntry_vector_u16,
>;

pub type vector_ElementOfImplCorpusType___destroy_vector =
    vector___destroy_vector<usize, allocator<usize>, vector_ElementOfImplCorpusType>;

#[cfg(feature = "unittests")]
pub type vector_FilePathAndData___destroy_vector =
    vector___destroy_vector<FilePathAndData, allocator<FilePathAndData>, vector_FilePathAndData>;

#[cfg(feature = "unittests")]
pub type vector_Input___destroy_vector =
    vector___destroy_vector<FuzzTestFuzzerImpl_Input, allocator<FuzzTestFuzzerImpl_Input>, vector_Input>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_Edge___destroy_vector_f2bcc =
    vector___destroy_vector<RegexpDFA_Edge, allocator<RegexpDFA_Edge>, __Cr_vector_Edge_d92ad>;

#[cfg(feature = "unittests")]
pub type vector_State___destroy_vector =
    vector___destroy_vector<RegexpDFA_State, allocator<RegexpDFA_State>, vector_State>;

#[cfg(feature = "unittests")]
pub type vector_StateTransition___destroy_vector = vector___destroy_vector<
    RegexpDFA_State_StateTransition,
    allocator<RegexpDFA_State_StateTransition>,
    vector_StateTransition,
>;

#[cfg(feature = "unittests")]
pub type vector_ASTNode_ptr___destroy_vector =
    vector___destroy_vector<*mut ASTNode, allocator<*mut ASTNode>, vector_ASTNode_ptr>;

#[cfg(feature = "unittests")]
pub type vector_ASTNode___destroy_vector = vector___destroy_vector<ASTNode, allocator<ASTNode>, vector_ASTNode>;

#[cfg(feature = "unittests")]
pub type vector_IRObject___destroy_vector = vector___destroy_vector<IRObject, allocator<IRObject>, vector_IRObject>;

#[cfg(feature = "v8")]
pub type vector_Local___destroy_vector =
    vector___destroy_vector<Worklist_Local<Tagged_HeapObject, 64>, allocator_Local, vector_Local>;

pub type vector_Locale___destroy_vector = vector___destroy_vector<Locale, allocator<Locale>, vector_Locale>;

#[cfg(feature = "v8")]
pub type vector_MeasureUnit___destroy_vector =
    vector___destroy_vector<MeasureUnit, allocator<MeasureUnit>, vector_MeasureUnit>;

pub type vector_UnicodeString___destroy_vector =
    vector___destroy_vector<UnicodeString, allocator<UnicodeString>, vector_UnicodeString>;

pub type vector_i32___destroy_vector = vector___destroy_vector<i32, allocator<i32>, vector_i32>;

#[cfg(feature = "unittests")]
pub type vector_i32_RecyclingZoneAllocator_i32___destroy_vector =
    vector___destroy_vector<i32, RecyclingZoneAllocator<i32>, vector_i32_RecyclingZoneAllocator_i32>;

#[cfg(feature = "unittests")]
pub type vector_i32_ZoneIntAllocator___destroy_vector =
    vector___destroy_vector<i32, ZoneAllocator<i32>, vector_i32_ZoneIntAllocator>;

pub type vector_isize___destroy_vector = vector___destroy_vector<isize, allocator<isize>, vector_isize>;

#[cfg(feature = "unittests")]
pub type vector_Frame___destroy_vector = vector___destroy_vector<Frame, allocator<Frame>, vector_Frame>;

#[cfg(feature = "unittests")]
pub type vector_Prefilter_ptr___destroy_vector =
    vector___destroy_vector<*mut Prefilter, allocator<*mut Prefilter>, vector_Prefilter_ptr>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_Entry___destroy_vector_47bc2 =
    vector___destroy_vector<PrefilterTree_Entry, allocator<PrefilterTree_Entry>, __Cr_vector_Entry_53c04>;

#[cfg(feature = "unittests")]
pub type vector_Inst___destroy_vector = vector___destroy_vector<Prog_Inst, allocator<Prog_Inst>, vector_Inst>;

#[cfg(feature = "unittests")]
pub type vector_RE2_ptr___destroy_vector = vector___destroy_vector<*mut RE2, allocator<*mut RE2>, vector_RE2_ptr>;

#[cfg(feature = "unittests")]
pub type vector_Regexp_ptr___destroy_vector =
    vector___destroy_vector<*mut Regexp, allocator<*mut Regexp>, vector_Regexp_ptr>;

#[cfg(feature = "unittests")]
pub type vector_RuneRange___destroy_vector = vector___destroy_vector<RuneRange, allocator<RuneRange>, vector_RuneRange>;

#[cfg(feature = "unittests")]
pub type vector_Splice___destroy_vector = vector___destroy_vector<Splice, allocator<Splice>, vector_Splice>;

#[cfg(feature = "redline")]
pub type __Cr_vector_Slot___destroy_vector_12c09 =
    vector___destroy_vector<ExpressionSimplifier_Slot, allocator<ExpressionSimplifier_Slot>, __Cr_vector_Slot_9e558>;

#[cfg(feature = "redline")]
pub type vector_FakeComponent_ptr___destroy_vector =
    vector___destroy_vector<*mut FakeComponent, allocator<*mut FakeComponent>, vector_FakeComponent_ptr>;

#[cfg(feature = "redline")]
pub type vector_FileResult___destroy_vector =
    vector___destroy_vector<FileResult, allocator<FileResult>, vector_FileResult>;

#[cfg(feature = "redline")]
pub type vector_Hit___destroy_vector = vector___destroy_vector<Hit, allocator<Hit>, vector_Hit>;

#[cfg(feature = "redline")]
pub type vector_HostObject___destroy_vector =
    vector___destroy_vector<HostObject, allocator<HostObject>, vector_HostObject>;

#[cfg(feature = "redline")]
pub type vector_Param___destroy_vector = vector___destroy_vector<Param, allocator<Param>, vector_Param>;

#[cfg(feature = "redline")]
pub type __Cr_vector_Entry___destroy_vector_6209a =
    vector___destroy_vector<RarityState_Entry, allocator<RarityState_Entry>, __Cr_vector_Entry_ac739>;

#[cfg(feature = "redline")]
pub type vector_Rule___destroy_vector = vector___destroy_vector<Rule, allocator<Rule>, vector_Rule>;

#[cfg(feature = "redline")]
pub type vector_ViewInfo___destroy_vector = vector___destroy_vector<ViewInfo, allocator<ViewInfo>, vector_ViewInfo>;

#[cfg(feature = "redline")]
pub type vector_Global___destroy_vector =
    vector___destroy_vector<WasmBuilder_Global, allocator<WasmBuilder_Global>, vector_Global>;

#[cfg(feature = "redline")]
pub type vector_AmplifyStrategyInfo___destroy_vector =
    vector___destroy_vector<AmplifyStrategyInfo, allocator<AmplifyStrategyInfo>, vector_AmplifyStrategyInfo>;

#[cfg(feature = "redline")]
pub type vector_ApiGenerator___destroy_vector =
    vector___destroy_vector<ApiGenerator, allocator<ApiGenerator>, vector_ApiGenerator>;

#[cfg(feature = "redline")]
pub type vector_ArgSpec___destroy_vector = vector___destroy_vector<ArgSpec, allocator<ArgSpec>, vector_ArgSpec>;

#[cfg(feature = "redline")]
pub type vector_MemberSlot___destroy_vector =
    vector___destroy_vector<Builder_MemberSlot, allocator<Builder_MemberSlot>, vector_MemberSlot>;

#[cfg(feature = "redline")]
pub type __Cr_vector_Slot___destroy_vector_4f584 =
    vector___destroy_vector<Builder_Slot, allocator<Builder_Slot>, __Cr_vector_Slot_60d2d>;

#[cfg(feature = "redline")]
pub type vector_BuiltinFunction___destroy_vector =
    vector___destroy_vector<BuiltinFunction, allocator<BuiltinFunction>, vector_BuiltinFunction>;

#[cfg(feature = "redline")]
pub type vector_BuiltinGlobal___destroy_vector =
    vector___destroy_vector<BuiltinGlobal, allocator<BuiltinGlobal>, vector_BuiltinGlobal>;

#[cfg(feature = "redline")]
pub type vector_BuiltinType___destroy_vector =
    vector___destroy_vector<BuiltinType, allocator<BuiltinType>, vector_BuiltinType>;

#[cfg(feature = "redline")]
pub type vector_Member___destroy_vector =
    vector___destroy_vector<ClassMemberPlan_Member, allocator<ClassMemberPlan_Member>, vector_Member>;

#[cfg(feature = "redline")]
pub type vector_Region___destroy_vector =
    vector___destroy_vector<CoverageMap_Region, allocator<CoverageMap_Region>, vector_Region>;

#[cfg(feature = "redline")]
pub type vector_WatchRun___destroy_vector =
    vector___destroy_vector<CoverageMap_WatchRun, allocator<CoverageMap_WatchRun>, vector_WatchRun>;

#[cfg(feature = "redline")]
pub type vector_DiscoveredApi___destroy_vector =
    vector___destroy_vector<DiscoveredApi, allocator<DiscoveredApi>, vector_DiscoveredApi>;

#[cfg(feature = "redline")]
pub type vector_DiscoveredMember___destroy_vector =
    vector___destroy_vector<DiscoveredMember, allocator<DiscoveredMember>, vector_DiscoveredMember>;

#[cfg(feature = "redline")]
pub type vector_EnumList___destroy_vector = vector___destroy_vector<EnumList, allocator<EnumList>, vector_EnumList>;

#[cfg(feature = "redline")]
pub type vector_DiscoveredSignatureEntry___destroy_vector = vector___destroy_vector<
    Environment_DiscoveredSignatureEntry,
    allocator<Environment_DiscoveredSignatureEntry>,
    vector_DiscoveredSignatureEntry,
>;

#[cfg(feature = "redline")]
pub type vector_ExploreArg___destroy_vector =
    vector___destroy_vector<ExploreArg, allocator<ExploreArg>, vector_ExploreArg>;

#[cfg(feature = "redline")]
pub type vector_ExploreProbe___destroy_vector =
    vector___destroy_vector<ExploreProbe, allocator<ExploreProbe>, vector_ExploreProbe>;

#[cfg(feature = "redline")]
pub type vector_TargetFlagEntry___destroy_vector =
    vector___destroy_vector<Fuzzer_TargetFlagEntry, allocator<Fuzzer_TargetFlagEntry>, vector_TargetFlagEntry>;

#[cfg(feature = "redline")]
pub type vector_GenContext___destroy_vector =
    vector___destroy_vector<GenContext, allocator<GenContext>, vector_GenContext>;

#[cfg(feature = "redline")]
pub type vector_Generator_ptr___destroy_vector =
    vector___destroy_vector<*mut Generator, allocator<*mut Generator>, vector_Generator_ptr>;

pub type vector_JsType___destroy_vector = vector___destroy_vector<u8, allocator<u8>, vector_JsType>;

#[cfg(feature = "redline")]
pub type vector_JsonValue___destroy_vector = vector___destroy_vector<JsonValue, allocator<JsonValue>, vector_JsonValue>;

#[cfg(feature = "redline")]
pub type vector_KnownKey___destroy_vector = vector___destroy_vector<KnownKey, allocator<KnownKey>, vector_KnownKey>;

#[cfg(feature = "redline")]
pub type vector_Mutator_ptr___destroy_vector =
    vector___destroy_vector<*mut Mutator, allocator<*mut Mutator>, vector_Mutator_ptr>;

#[cfg(feature = "redline")]
pub type vector_NativeFunction___destroy_vector =
    vector___destroy_vector<NativeFunction, allocator<NativeFunction>, vector_NativeFunction>;

#[cfg(feature = "redline")]
pub type vector_OptionKey___destroy_vector = vector___destroy_vector<OptionKey, allocator<OptionKey>, vector_OptionKey>;

#[cfg(feature = "redline")]
pub type vector_OptionsBag___destroy_vector =
    vector___destroy_vector<OptionsBag, allocator<OptionsBag>, vector_OptionsBag>;

#[cfg(feature = "redline")]
pub type vector_ParamSpec___destroy_vector = vector___destroy_vector<ParamSpec, allocator<ParamSpec>, vector_ParamSpec>;

#[cfg(feature = "redline")]
pub type vector_PrivateName___destroy_vector =
    vector___destroy_vector<PrivateName, allocator<PrivateName>, vector_PrivateName>;

#[cfg(feature = "redline")]
pub type vector_Reducer_ptr___destroy_vector =
    vector___destroy_vector<*mut Reducer, allocator<*mut Reducer>, vector_Reducer_ptr>;

#[cfg(feature = "redline")]
pub type vector_ShapesGenerator___destroy_vector =
    vector___destroy_vector<ShapesGenerator, allocator<ShapesGenerator>, vector_ShapesGenerator>;

#[cfg(feature = "redline")]
pub type vector_Variable___destroy_vector = vector___destroy_vector<Variable, allocator<Variable>, vector_Variable>;

#[cfg(feature = "redline")]
pub type vector_WasmSignature___destroy_vector =
    vector___destroy_vector<WasmSignature, allocator<WasmSignature>, vector_WasmSignature>;

#[cfg(feature = "redline")]
pub type vector_Destructor___destroy_vector =
    vector___destroy_vector<Arena_Destructor, allocator<Arena_Destructor>, vector_Destructor>;

#[cfg(feature = "redline")]
pub type __Cr_vector_Segment___destroy_vector_2666e =
    vector___destroy_vector<Arena_Segment, allocator<Arena_Segment>, __Cr_vector_Segment_1b17d>;

#[cfg(feature = "redline")]
pub type vector_Binding_ptr___destroy_vector =
    vector___destroy_vector<*mut Binding, allocator<*mut Binding>, vector_Binding_ptr>;

#[cfg(feature = "redline")]
pub type __Cr_vector_Expression_ptr___destroy_vector_78ff3 =
    vector___destroy_vector<*mut Expression, allocator<*mut Expression>, __Cr_vector_Expression_ptr_1a37f>;

#[cfg(feature = "redline")]
pub type __Cr_vector_Identifier_ptr___destroy_vector_ab177 =
    vector___destroy_vector<*mut Identifier, allocator<*mut Identifier>, __Cr_vector_Identifier_ptr_0287e>;

#[cfg(feature = "redline")]
pub type __Cr_vector_Node_ptr___destroy_vector_d4b46 =
    vector___destroy_vector<*mut Node, allocator<*mut Node>, __Cr_vector_Node_ptr_bfb49>;

#[cfg(feature = "redline")]
pub type vector_FunctionState___destroy_vector =
    vector___destroy_vector<Parser_FunctionState, allocator<Parser_FunctionState>, vector_FunctionState>;

#[cfg(feature = "redline")]
pub type __Cr_vector_Scope_ptr___destroy_vector_31e0f =
    vector___destroy_vector<*mut Scope, allocator<*mut Scope>, __Cr_vector_Scope_ptr_89828>;

#[cfg(feature = "redline")]
pub type vector_AnnexBFunction___destroy_vector =
    vector___destroy_vector<ScopeBuilder_AnnexBFunction, allocator<ScopeBuilder_AnnexBFunction>, vector_AnnexBFunction>;

#[cfg(feature = "redline")]
pub type vector_PendingReference___destroy_vector = vector___destroy_vector<
    ScopeBuilder_PendingReference,
    allocator<ScopeBuilder_PendingReference>,
    vector_PendingReference,
>;

#[cfg(feature = "redline")]
pub type __Cr_vector_Statement_ptr___destroy_vector_05818 =
    vector___destroy_vector<*mut Statement, allocator<*mut Statement>, __Cr_vector_Statement_ptr_35b77>;

#[cfg(feature = "redline")]
pub type vector_SwitchCase_ptr___destroy_vector =
    vector___destroy_vector<*mut SwitchCase, allocator<*mut SwitchCase>, vector_SwitchCase_ptr>;

#[cfg(feature = "redline")]
pub type vector_TemplateElement_ptr___destroy_vector =
    vector___destroy_vector<*mut TemplateElement, allocator<*mut TemplateElement>, vector_TemplateElement_ptr>;

#[cfg(feature = "redline")]
pub type vector_VariableDeclarator_ptr___destroy_vector =
    vector___destroy_vector<*mut VariableDeclarator, allocator<*mut VariableDeclarator>, vector_VariableDeclarator_ptr>;

pub type vector_i16___destroy_vector = vector___destroy_vector<i16, allocator<i16>, vector_i16>;

#[cfg(feature = "v8")]
pub type vector_e9c6___destroy_vector = vector___destroy_vector<
    __map_const_iterator<__tree_const_iterator_19bc>,
    allocator<__map_const_iterator<__tree_const_iterator_19bc>>,
    vector_e9c6,
>;

#[cfg(feature = "v8")]
pub type vector_87f0___destroy_vector = vector___destroy_vector<
    __map_const_iterator<__tree_const_iterator_d5e7>,
    allocator<__map_const_iterator<__tree_const_iterator_d5e7>>,
    vector_87f0,
>;

#[cfg(feature = "shell")]
pub type vector_3d68___destroy_vector = vector___destroy_vector<
    __map_iterator<__tree_iterator_c53f>,
    allocator<__map_iterator<__tree_iterator_c53f>>,
    vector_3d68,
>;

#[cfg(feature = "v8")]
pub type vector___state_i8___destroy_vector =
    vector___destroy_vector<__state_i8, allocator<__state_i8>, vector___state_i8>;

pub type vector_array_f64_8___destroy_vector =
    vector___destroy_vector<__Cr_array_b7f31<f64, 8>, allocator_array_f64_8, vector_array_f64_8>;

pub type vector_array_f32_16___destroy_vector =
    vector___destroy_vector<__Cr_array_b7f31<f32, 16>, allocator_array_f32_16, vector_array_f32_16>;

pub type vector_array_f32_8___destroy_vector =
    vector___destroy_vector<__Cr_array_b7f31<f32, 8>, allocator_array_f32_8, vector_array_f32_8>;

pub type vector_array_i32_4___destroy_vector =
    vector___destroy_vector<__Cr_array_b7f31<i32, 4>, allocator_array_i32_4, vector_array_i32_4>;

pub type vector_array_i16_16___destroy_vector =
    vector___destroy_vector<__Cr_array_b7f31<i16, 16>, allocator_array_i16_16, vector_array_i16_16>;

pub type vector_array_i8_32___destroy_vector =
    vector___destroy_vector<__Cr_array_b7f31<i8, 32>, allocator_array_i8_32, vector_array_i8_32>;

pub type vector_array_u8_16___destroy_vector =
    vector___destroy_vector<__Cr_array_b7f31<u8, 16>, allocator_array_u8_16, vector_array_u8_16>;

pub type vector_array_u8_32___destroy_vector =
    vector___destroy_vector<__Cr_array_b7f31<u8, 32>, allocator_array_u8_32, vector_array_u8_32>;

pub type vector_array_usize_12___destroy_vector =
    vector___destroy_vector<__Cr_array_b7f31<usize, 12>, allocator_array_usize_12, vector_array_usize_12>;

pub type vector_array_usize_4___destroy_vector =
    vector___destroy_vector<__Cr_array_b7f31<usize, 4>, allocator_array_usize_4, vector_array_usize_4>;

pub type vector_array_usize_8___destroy_vector =
    vector___destroy_vector<__Cr_array_b7f31<usize, 8>, allocator_array_usize_8, vector_array_usize_8>;

pub type vector_array_u16_16___destroy_vector =
    vector___destroy_vector<__Cr_array_b7f31<u16, 16>, allocator_array_u16_16, vector_array_u16_16>;

#[cfg(feature = "unittests")]
pub type vector_array_Simd128_2___destroy_vector =
    vector___destroy_vector<__Cr_array_b7f31<Simd128, 2>, allocator_array_Simd128_2, vector_array_Simd128_2>;

#[cfg(feature = "unittests")]
pub type vector_array_Simd128_3___destroy_vector =
    vector___destroy_vector<__Cr_array_b7f31<Simd128, 3>, allocator_array_Simd128_3, vector_array_Simd128_3>;

#[cfg(feature = "unittests")]
pub type vector_array_Simd128_4___destroy_vector =
    vector___destroy_vector<__Cr_array_b7f31<Simd128, 4>, allocator_array_Simd128_4, vector_array_Simd128_4>;

#[cfg(feature = "v8")]
pub type vector_csub_match___destroy_vector =
    vector___destroy_vector<sub_match<*const i8>, allocator<sub_match<*const i8>>, vector_csub_match>;

#[cfg(feature = "testing")]
pub type vector_path___destroy_vector = vector___destroy_vector<path, allocator<path>, vector_path>;

#[cfg(feature = "unittests")]
pub type vector_list_CopyableAny___destroy_vector =
    vector___destroy_vector<list_CopyableAny, allocator<list_CopyableAny>, vector_list_CopyableAny>;

pub type vector_list_ElementOfImplCorpusType___destroy_vector = vector___destroy_vector<
    list_ElementOfImplCorpusType,
    allocator<list_ElementOfImplCorpusType>,
    vector_list_ElementOfImplCorpusType,
>;

pub type vector_list_i32___destroy_vector = vector___destroy_vector<list_i32, allocator<list_i32>, vector_list_i32>;

pub type vector_list_tuple_i8___destroy_vector =
    vector___destroy_vector<list_tuple_i8, allocator<list_tuple_i8>, vector_list_tuple_i8>;

#[cfg(feature = "unittests")]
pub type vector_a928___destroy_vector = vector___destroy_vector<list_db77, allocator<list_db77>, vector_a928>;

#[cfg(feature = "unittests")]
pub type vector_ff05___destroy_vector = vector___destroy_vector<
    list_tuple_ElementOfImplCorpusType_u8,
    allocator<list_tuple_ElementOfImplCorpusType_u8>,
    vector_ff05,
>;

#[cfg(feature = "unittests")]
pub type vector_e717___destroy_vector = vector___destroy_vector<list_6dd3, allocator<list_6dd3>, vector_e717>;

#[cfg(feature = "unittests")]
pub type vector_list_tuple_string_CopyableAny___destroy_vector = vector___destroy_vector<
    list_tuple_string_CopyableAny,
    allocator<list_tuple_string_CopyableAny>,
    vector_list_tuple_string_CopyableAny,
>;

#[cfg(feature = "unittests")]
pub type vector_479f___destroy_vector = vector___destroy_vector<list_ff33, allocator<list_ff33>, vector_479f>;

#[cfg(feature = "unittests")]
pub type vector_7d62___destroy_vector = vector___destroy_vector<list_98dd, allocator<list_98dd>, vector_7d62>;

#[cfg(feature = "unittests")]
pub type vector_957a___destroy_vector = vector___destroy_vector<list_c7b7, allocator<list_c7b7>, vector_957a>;

#[cfg(feature = "unittests")]
pub type vector_4e46___destroy_vector = vector___destroy_vector<list_c801, allocator<list_c801>, vector_4e46>;

#[cfg(feature = "unittests")]
pub type vector_e374___destroy_vector = vector___destroy_vector<
    list_tuple_u8_ElementOfImplCorpusType,
    allocator<list_tuple_u8_ElementOfImplCorpusType>,
    vector_e374,
>;

#[cfg(feature = "unittests")]
pub type vector_358e___destroy_vector = vector___destroy_vector<list_24c3, allocator<list_24c3>, vector_358e>;

pub type vector_map_i32_i32___destroy_vector =
    vector___destroy_vector<map_i32_i32, allocator<map_i32_i32>, vector_map_i32_i32>;

#[cfg(feature = "unittests")]
pub type vector_map_string_Value___destroy_vector =
    vector___destroy_vector<map_string_Value, allocator<map_string_Value>, vector_map_string_Value>;

#[cfg(feature = "torque_base")]
pub type vector_optional_const_Type_ptr___destroy_vector = vector___destroy_vector<
    __Cr_optional_15d95<*const Type>,
    allocator<__Cr_optional_15d95<*const Type>>,
    vector_optional_const_Type_ptr,
>;

#[cfg(feature = "unittests")]
pub type vector_optional_ASTNode___destroy_vector = vector___destroy_vector<
    __Cr_optional_695cf<ASTNode, __optional_move_base_ASTNode_0>,
    allocator_optional_ASTNode,
    vector_optional_ASTNode,
>;

pub type vector_optional_i32___destroy_vector =
    vector___destroy_vector<__Cr_optional_15d95<i32>, allocator<__Cr_optional_15d95<i32>>, vector_optional_i32>;

pub type vector_pair_i8_i8___destroy_vector =
    vector___destroy_vector<pair<i8, i8>, allocator_pair_i8_i8, vector_pair_i8_i8>;

pub type vector_pair_const_i8_ptr_const_i8_ptr___destroy_vector = vector___destroy_vector<
    pair<*const i8, *const i8>,
    allocator_pair_const_i8_ptr_const_i8_ptr,
    vector_pair_const_i8_ptr_const_i8_ptr,
>;

pub type vector_pair_const_i8_ptr_i32___destroy_vector =
    vector___destroy_vector<pair<*const i8, i32>, allocator_pair_const_i8_ptr_i32, vector_pair_const_i8_ptr_i32>;

#[cfg(feature = "redline")]
pub type vector_8dc0___destroy_vector =
    vector___destroy_vector<pair<*const BuiltinGlobal, *const BuiltinFunction>, allocator_ab0e, vector_8dc0>;

pub type vector_pair_const_UseCounterFeature_i32___destroy_vector = vector___destroy_vector<
    pair<u32, i32>,
    allocator_pair_const_UseCounterFeature_i32,
    vector_pair_const_UseCounterFeature_i32,
>;

pub type vector_035c___destroy_vector =
    vector___destroy_vector<pair<*const rt::c_void, *const rt::c_void>, allocator_1e21, vector_035c>;

#[cfg(feature = "unittests")]
pub type vector_pair_HeapObjectHeader_ptr_bool___destroy_vector = vector___destroy_vector<
    pair<*mut HeapObjectHeader, bool>,
    allocator_pair_HeapObjectHeader_ptr_bool,
    vector_pair_HeapObjectHeader_ptr_bool,
>;

pub type vector_pair_f64_usize___destroy_vector =
    vector___destroy_vector<pair<f64, usize>, allocator_pair_f64_usize, vector_pair_f64_usize>;

pub type vector_pair_i32_i32___destroy_vector =
    vector___destroy_vector<pair<i32, i32>, allocator_pair_const_i32_i32, vector_pair_i32_i32>;

pub type vector_pair_i32_usize___destroy_vector =
    vector___destroy_vector<pair<i32, usize>, allocator_pair_i32_usize, vector_pair_i32_usize>;

#[cfg(feature = "v8")]
pub type vector_pair_i32_Label_ptr___destroy_vector =
    vector___destroy_vector<pair<i32, *mut Label>, allocator_pair_i32_Label_ptr, vector_pair_i32_Label_ptr>;

#[cfg(feature = "v8")]
pub type vector_pair_i32_ValueNode_ptr___destroy_vector =
    vector___destroy_vector<pair<i32, *mut ValueNode>, allocator_pair_i32_ValueNode_ptr, vector_pair_i32_ValueNode_ptr>;

#[cfg(feature = "v8")]
pub type vector_pair_i32_String16___destroy_vector =
    vector___destroy_vector<pair<i32, String16>, allocator_pair_i32_String16, vector_pair_i32_String16>;

#[cfg(feature = "redline")]
pub type vector_pair_Slot_Statement_ptr___destroy_vector = vector___destroy_vector<
    pair<Builder_Slot, *mut Statement>,
    allocator_pair_Slot_Statement_ptr,
    vector_pair_Slot_Statement_ptr,
>;

#[cfg(feature = "v8")]
pub type vector_3722___destroy_vector = vector___destroy_vector<pair_9527, allocator<pair_9527>, vector_3722>;

#[cfg(feature = "v8")]
pub type vector_98fb___destroy_vector = vector___destroy_vector<
    pair_shared_ptr_NativeModule_bool,
    allocator<pair_shared_ptr_NativeModule_bool>,
    vector_98fb,
>;

pub type vector_pair_span_const_u8_span_const_u8___destroy_vector = vector___destroy_vector<
    pair_span_const_u8_span_const_u8,
    allocator<pair_span_const_u8_span_const_u8>,
    vector_pair_span_const_u8_span_const_u8,
>;

#[cfg(feature = "unittests")]
pub type vector_4495___destroy_vector =
    vector___destroy_vector<pair_span_const_u8_9d38, allocator<pair_span_const_u8_9d38>, vector_4495>;

#[cfg(feature = "v8")]
pub type vector_3d19___destroy_vector =
    vector___destroy_vector<pair_span_const_u8_f2cd, allocator<pair_span_const_u8_f2cd>, vector_3d19>;

pub type vector_pair_span_const_u8_member___destroy_vector = vector___destroy_vector<
    pair_span_const_u8_member,
    allocator<pair_span_const_u8_member>,
    vector_pair_span_const_u8_member,
>;

#[cfg(feature = "unittests")]
pub type vector_pair_string_Value___destroy_vector =
    vector___destroy_vector<pair_const_string_Value, allocator<pair_const_string_Value>, vector_pair_string_Value>;

pub type vector_pair_string_f64___destroy_vector =
    vector___destroy_vector<pair_const_string_f64, allocator<pair_const_string_f64>, vector_pair_string_f64>;

#[cfg(feature = "unittests")]
pub type vector_pair_string_Regexp_ptr___destroy_vector =
    vector___destroy_vector<pair_string_Regexp_ptr, allocator<pair_string_Regexp_ptr>, vector_pair_string_Regexp_ptr>;

#[cfg(feature = "redline")]
pub type __Cr_vector_pair_string_JsonValue___destroy_vector_7cb11 = vector___destroy_vector<
    pair_string_JsonValue,
    allocator<pair_string_JsonValue>,
    __Cr_vector_pair_string_JsonValue_da383,
>;

pub type vector_pair_string_string___destroy_vector = vector___destroy_vector<
    pair_const_string_const_string,
    allocator<pair_const_string_const_string>,
    vector_pair_string_string,
>;

pub type vector_pair_string_usize___destroy_vector =
    vector___destroy_vector<pair_const_string_usize, allocator<pair_const_string_usize>, vector_pair_string_usize>;

#[cfg(feature = "shell")]
pub type vector_pair_string_Counter_ptr___destroy_vector = vector___destroy_vector<
    pair_const_string_Counter_ptr,
    allocator<pair_const_string_Counter_ptr>,
    vector_pair_string_Counter_ptr,
>;

#[cfg(feature = "unittests")]
pub type vector_pair_string_ByteSize___destroy_vector =
    vector___destroy_vector<pair_string_ByteSize, allocator<pair_string_ByteSize>, vector_pair_string_ByteSize>;

#[cfg(feature = "torque_base")]
pub type __Cr_vector_pair_string_JsonValue___destroy_vector_8ace1 = vector___destroy_vector<
    pair_const_string_JsonValue,
    allocator<pair_const_string_JsonValue>,
    __Cr_vector_pair_string_JsonValue_37168,
>;

pub type vector_pair_string_view_bool___destroy_vector =
    vector___destroy_vector<pair_string_view_bool, allocator<pair_string_view_bool>, vector_pair_string_view_bool>;

pub type vector_pair_string_view_i32___destroy_vector = vector___destroy_vector<
    pair_const_string_view_i32,
    allocator<pair_const_string_view_i32>,
    vector_pair_string_view_i32,
>;

#[cfg(feature = "redline")]
pub type vector_pair_string_view_Expression_ptr___destroy_vector = vector___destroy_vector<
    pair_string_view_Expression_ptr,
    allocator<pair_string_view_Expression_ptr>,
    vector_pair_string_view_Expression_ptr,
>;

pub type vector_pair_string_view_string_view___destroy_vector = vector___destroy_vector<
    pair_string_view_string_view,
    allocator<pair_string_view_string_view>,
    vector_pair_string_view_string_view,
>;

pub type vector_pair_vector_i32_vector_i32___destroy_vector = vector___destroy_vector<
    pair<vector_i32, vector_i32>,
    allocator_pair_vector_i32_vector_i32,
    vector_pair_vector_i32_vector_i32,
>;

#[cfg(feature = "unittests")]
pub type vector_542c___destroy_vector = vector___destroy_vector<pair_3bd7, allocator<pair_3bd7>, vector_542c>;

pub type vector_pair_u32_f64___destroy_vector =
    vector___destroy_vector<pair<u32, f64>, allocator_pair_u32_f64, vector_pair_u32_f64>;

pub type vector_pair_u32_string___destroy_vector =
    vector___destroy_vector<pair_const_u32_string, allocator<pair_const_u32_string>, vector_pair_u32_string>;

pub type vector_pair_u32_u8___destroy_vector =
    vector___destroy_vector<pair<u32, u8>, allocator_pair_u32_u8, vector_pair_u32_u8>;

pub type vector_pair_u32_u32___destroy_vector =
    vector___destroy_vector<pair<u32, u32>, allocator_pair_u32_u32, vector_pair_u32_u32>;

#[cfg(feature = "v8")]
pub type vector_pair_u32_CallTargetVector___destroy_vector = vector___destroy_vector<
    pair_u32_CallTargetVector,
    allocator<pair_u32_CallTargetVector>,
    vector_pair_u32_CallTargetVector,
>;

#[cfg(feature = "v8")]
pub type __Cr_vector_pair_u32_UnresolvedForwardRef___destroy_vector_c99f7 = vector___destroy_vector<
    __Cr_pair_u32_UnresolvedForwardRef_55b09,
    allocator<__Cr_pair_u32_UnresolvedForwardRef_55b09>,
    __Cr_vector_pair_u32_UnresolvedForwardRef_2e3d5,
>;

#[cfg(feature = "v8")]
pub type __Cr_vector_pair_u32_UnresolvedForwardRef___destroy_vector_a1295 = vector___destroy_vector<
    __Cr_pair_u32_UnresolvedForwardRef_a616e,
    allocator<__Cr_pair_u32_UnresolvedForwardRef_a616e>,
    __Cr_vector_pair_u32_UnresolvedForwardRef_bf14a,
>;

pub type __Cr_vector_pair_fn_void_ptr___destroy_vector_b6711 = vector___destroy_vector<
    __Cr_pair_fn_void_ptr_0232b,
    allocator<__Cr_pair_fn_void_ptr_0232b>,
    __Cr_vector_pair_fn_void_ptr_f3cfc,
>;

pub type vector_pair_usize_const_i8_ptr___destroy_vector =
    vector___destroy_vector<pair<usize, *const i8>, allocator_pair_usize_const_i8_ptr, vector_pair_usize_const_i8_ptr>;

pub type vector_pair_usize_i32___destroy_vector =
    vector___destroy_vector<pair<usize, i32>, allocator_pair_const_usize_i32, vector_pair_usize_i32>;

pub type vector_pair_usize_u32___destroy_vector =
    vector___destroy_vector<pair<usize, u32>, allocator_pair_usize_u32, vector_pair_usize_u32>;

pub type vector_pair_usize_usize___destroy_vector =
    vector___destroy_vector<pair<usize, usize>, allocator_pair_usize_usize, vector_pair_usize_usize>;

#[cfg(feature = "v8")]
pub type vector_pair_usize_NormalPage_ptr___destroy_vector = vector___destroy_vector<
    pair<usize, *mut crate::src::heap::normal_page::NormalPage>,
    allocator_pair_usize_NormalPage_ptr,
    vector_pair_usize_NormalPage_ptr,
>;

#[cfg(feature = "v8")]
pub type vector_pair_Global_Context_const_i8_ptr___destroy_vector = vector___destroy_vector<
    pair_Global_Context_const_i8_ptr,
    allocator<pair_Global_Context_const_i8_ptr>,
    vector_pair_Global_Context_const_i8_ptr,
>;

#[cfg(feature = "shell")]
pub type vector_85a0___destroy_vector = vector___destroy_vector<
    pair_Global_String__Global_Module,
    allocator<pair_Global_String__Global_Module>,
    vector_85a0,
>;

#[cfg(feature = "v8")]
pub type vector_pair_JSDispatchHandle_u16___destroy_vector = vector___destroy_vector<
    pair_JSDispatchHandle_u16,
    allocator<pair_JSDispatchHandle_u16>,
    vector_pair_JSDispatchHandle_u16,
>;

#[cfg(feature = "v8")]
pub type vector_4606___destroy_vector = vector___destroy_vector<
    pair<*mut GlobalHandles_Node, GlobalHandles_PendingPhantomCallback>,
    allocator_a281,
    vector_4606,
>;

#[cfg(feature = "v8")]
pub type vector_7679___destroy_vector = vector___destroy_vector<pair_41d9, allocator<pair_41d9>, vector_7679>;

#[cfg(feature = "v8")]
pub type vector_pair_Handle_Object_Handle_Object___destroy_vector = vector___destroy_vector<
    pair_Handle_Object_Handle_Object,
    allocator<pair_Handle_Object_Handle_Object>,
    vector_pair_Handle_Object_Handle_Object,
>;

#[cfg(feature = "v8")]
pub type vector_61ba___destroy_vector = vector___destroy_vector<pair_a11d, allocator<pair_a11d>, vector_61ba>;

#[cfg(feature = "v8")]
pub type vector_1435___destroy_vector = vector___destroy_vector<pair_1640, allocator<pair_1640>, vector_1435>;

#[cfg(feature = "v8")]
pub type vector_27de___destroy_vector =
    vector___destroy_vector<pair_Literal_ptr_f5fa, allocator<pair_Literal_ptr_f5fa>, vector_27de>;

#[cfg(feature = "v8")]
pub type vector_108e___destroy_vector =
    vector___destroy_vector<pair_Literal_ptr_7e99, allocator<pair_Literal_ptr_7e99>, vector_108e>;

#[cfg(feature = "v8")]
pub type vector_b750___destroy_vector =
    vector___destroy_vector<pair<ParallelWorkItem, *mut MutablePage>, allocator_9892, vector_b750>;

#[cfg(feature = "v8")]
pub type vector_pair_Variable_ptr_Variable_ptr___destroy_vector = vector___destroy_vector<
    pair<*mut crate::src::ast::variables::Variable, *mut crate::src::ast::variables::Variable>,
    allocator_pair_Variable_ptr_Variable_ptr,
    vector_pair_Variable_ptr_Variable_ptr,
>;

#[cfg(feature = "v8")]
pub type vector_pair_VariableProxy_ptr_i32___destroy_vector = vector___destroy_vector<
    pair<*mut VariableProxy, i32>,
    allocator_pair_VariableProxy_ptr_i32,
    vector_pair_VariableProxy_ptr_i32,
>;

#[cfg(feature = "unittests")]
pub type vector_4224___destroy_vector =
    vector___destroy_vector<pair<LocationOperand, LocationOperand>, allocator_0420, vector_4224>;

#[cfg(feature = "torque_base")]
pub type vector_pair_GenericCallable_ptr_string___destroy_vector = vector___destroy_vector<
    pair_GenericCallable_ptr_string,
    allocator<pair_GenericCallable_ptr_string>,
    vector_pair_GenericCallable_ptr_string,
>;

#[cfg(feature = "torque_base")]
pub type vector_c912___destroy_vector =
    vector___destroy_vector<pair<SourcePosition, SourcePosition>, allocator_6962, vector_c912>;

#[cfg(feature = "torque_base")]
pub type vector_pair_TorqueMacro_ptr_SourceId___destroy_vector = vector___destroy_vector<
    pair<*mut TorqueMacro, SourceId>,
    allocator_pair_TorqueMacro_ptr_SourceId,
    vector_pair_TorqueMacro_ptr_SourceId,
>;

#[cfg(feature = "testing")]
pub type vector_pair_WasmValue_WasmValue___destroy_vector = vector___destroy_vector<
    pair<WasmValue, WasmValue>,
    allocator_pair_WasmValue_WasmValue,
    vector_pair_WasmValue_WasmValue,
>;

#[cfg(feature = "v8")]
pub type vector_b469___destroy_vector =
    vector___destroy_vector<pair<String16, unique_ptr_DictionaryValue>, allocator_772a, vector_b469>;

#[cfg(feature = "unittests")]
pub type vector_pair_fn_const_void_ptr___destroy_vector =
    vector___destroy_vector<pair_fn_const_void_ptr, allocator<pair_fn_const_void_ptr>, vector_pair_fn_const_void_ptr>;

#[cfg(feature = "v8")]
pub type __Cr_vector_pair_fn_void_ptr___destroy_vector_6e979 = vector___destroy_vector<
    __Cr_pair_fn_void_ptr_b2c61,
    allocator<__Cr_pair_fn_void_ptr_b2c61>,
    __Cr_vector_pair_fn_void_ptr_44f57,
>;

#[cfg(feature = "v8")]
pub type __Cr_vector_pair_fn_void_ptr___destroy_vector_d9dd5 = vector___destroy_vector<
    __Cr_pair_fn_void_ptr_77475,
    allocator<__Cr_pair_fn_void_ptr_77475>,
    __Cr_vector_pair_fn_void_ptr_13e9a,
>;

pub type vector_set_i32___destroy_vector = vector___destroy_vector<set_i32, allocator<set_i32>, vector_set_i32>;

#[cfg(feature = "redline")]
pub type vector_ProgramPtr___destroy_vector =
    vector___destroy_vector<shared_ptr<Program, *const Program>, allocator_ProgramPtr, vector_ProgramPtr>;

#[cfg(feature = "testing")]
pub type vector_shared_ptr_ExpectationBase___destroy_vector = vector___destroy_vector<
    shared_ptr<ExpectationBase>,
    allocator<shared_ptr<ExpectationBase>>,
    vector_shared_ptr_ExpectationBase,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo___destroy_vector_fd377 = vector___destroy_vector<
    __Cr_shared_ptr_TestInfo_32115,
    allocator<__Cr_shared_ptr_TestInfo_32115>,
    __Cr_vector_shared_ptr_TestInfo_eeb68,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo___destroy_vector_61e85 = vector___destroy_vector<
    __Cr_shared_ptr_TestInfo_48e9b,
    allocator<__Cr_shared_ptr_TestInfo_48e9b>,
    __Cr_vector_shared_ptr_TestInfo_871e8,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo___destroy_vector_e40f7 = vector___destroy_vector<
    __Cr_shared_ptr_TestInfo_a4087,
    allocator<__Cr_shared_ptr_TestInfo_a4087>,
    __Cr_vector_shared_ptr_TestInfo_fdbed,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo___destroy_vector_09670 = vector___destroy_vector<
    __Cr_shared_ptr_TestInfo_ace03,
    allocator<__Cr_shared_ptr_TestInfo_ace03>,
    __Cr_vector_shared_ptr_TestInfo_57624,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo___destroy_vector_26471 = vector___destroy_vector<
    __Cr_shared_ptr_TestInfo_e1c50,
    allocator<__Cr_shared_ptr_TestInfo_e1c50>,
    __Cr_vector_shared_ptr_TestInfo_2531f,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo___destroy_vector_3f921 = vector___destroy_vector<
    __Cr_shared_ptr_TestInfo_e090a,
    allocator<__Cr_shared_ptr_TestInfo_e090a>,
    __Cr_vector_shared_ptr_TestInfo_f577d,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo___destroy_vector_a0fc3 = vector___destroy_vector<
    __Cr_shared_ptr_TestInfo_70141,
    allocator<__Cr_shared_ptr_TestInfo_70141>,
    __Cr_vector_shared_ptr_TestInfo_1a3bf,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo___destroy_vector_bb6a4 = vector___destroy_vector<
    __Cr_shared_ptr_TestInfo_d1edd,
    allocator<__Cr_shared_ptr_TestInfo_d1edd>,
    __Cr_vector_shared_ptr_TestInfo_d5991,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo___destroy_vector_45109 = vector___destroy_vector<
    __Cr_shared_ptr_TestInfo_dd7a5,
    allocator<__Cr_shared_ptr_TestInfo_dd7a5>,
    __Cr_vector_shared_ptr_TestInfo_5d743,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo___destroy_vector_6d06d = vector___destroy_vector<
    __Cr_shared_ptr_TestInfo_292c7,
    allocator<__Cr_shared_ptr_TestInfo_292c7>,
    __Cr_vector_shared_ptr_TestInfo_a7ce3,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo___destroy_vector_ee606 = vector___destroy_vector<
    __Cr_shared_ptr_TestInfo_b1149,
    allocator<__Cr_shared_ptr_TestInfo_b1149>,
    __Cr_vector_shared_ptr_TestInfo_2534f,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo___destroy_vector_77aa9 = vector___destroy_vector<
    __Cr_shared_ptr_TestInfo_58c94,
    allocator<__Cr_shared_ptr_TestInfo_58c94>,
    __Cr_vector_shared_ptr_TestInfo_f3df1,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo___destroy_vector_c16bf = vector___destroy_vector<
    __Cr_shared_ptr_TestInfo_47978,
    allocator<__Cr_shared_ptr_TestInfo_47978>,
    __Cr_vector_shared_ptr_TestInfo_70ab3,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo___destroy_vector_186bc = vector___destroy_vector<
    __Cr_shared_ptr_TestInfo_a4fb9,
    allocator<__Cr_shared_ptr_TestInfo_a4fb9>,
    __Cr_vector_shared_ptr_TestInfo_cdd26,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo___destroy_vector_cca2c = vector___destroy_vector<
    __Cr_shared_ptr_TestInfo_8fbc1,
    allocator<__Cr_shared_ptr_TestInfo_8fbc1>,
    __Cr_vector_shared_ptr_TestInfo_a3541,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo___destroy_vector_45991 = vector___destroy_vector<
    __Cr_shared_ptr_TestInfo_acf37,
    allocator<__Cr_shared_ptr_TestInfo_acf37>,
    __Cr_vector_shared_ptr_TestInfo_632c0,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo___destroy_vector_d56a7 = vector___destroy_vector<
    __Cr_shared_ptr_TestInfo_e733f,
    allocator<__Cr_shared_ptr_TestInfo_e733f>,
    __Cr_vector_shared_ptr_TestInfo_6d519,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo___destroy_vector_7d677 = vector___destroy_vector<
    __Cr_shared_ptr_TestInfo_906d9,
    allocator<__Cr_shared_ptr_TestInfo_906d9>,
    __Cr_vector_shared_ptr_TestInfo_193a0,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo___destroy_vector_10cf4 = vector___destroy_vector<
    __Cr_shared_ptr_TestInfo_36875,
    allocator<__Cr_shared_ptr_TestInfo_36875>,
    __Cr_vector_shared_ptr_TestInfo_4a03c,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo___destroy_vector_63ac3 = vector___destroy_vector<
    __Cr_shared_ptr_TestInfo_ac99e,
    allocator<__Cr_shared_ptr_TestInfo_ac99e>,
    __Cr_vector_shared_ptr_TestInfo_e28bd,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo___destroy_vector_fa0d5 = vector___destroy_vector<
    __Cr_shared_ptr_TestInfo_d00de,
    allocator<__Cr_shared_ptr_TestInfo_d00de>,
    __Cr_vector_shared_ptr_TestInfo_20c2f,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo___destroy_vector_c1157 = vector___destroy_vector<
    __Cr_shared_ptr_TestInfo_03b8b,
    allocator<__Cr_shared_ptr_TestInfo_03b8b>,
    __Cr_vector_shared_ptr_TestInfo_fa185,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo___destroy_vector_102f3 = vector___destroy_vector<
    __Cr_shared_ptr_TestInfo_f29e3,
    allocator<__Cr_shared_ptr_TestInfo_f29e3>,
    __Cr_vector_shared_ptr_TestInfo_b8bd5,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo___destroy_vector_4fef1 = vector___destroy_vector<
    __Cr_shared_ptr_TestInfo_01db1,
    allocator<__Cr_shared_ptr_TestInfo_01db1>,
    __Cr_vector_shared_ptr_TestInfo_0092b,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo___destroy_vector_caf58 = vector___destroy_vector<
    __Cr_shared_ptr_TestInfo_26190,
    allocator<__Cr_shared_ptr_TestInfo_26190>,
    __Cr_vector_shared_ptr_TestInfo_9e897,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo___destroy_vector_d6b6a = vector___destroy_vector<
    __Cr_shared_ptr_TestInfo_99cfa,
    allocator<__Cr_shared_ptr_TestInfo_99cfa>,
    __Cr_vector_shared_ptr_TestInfo_270d1,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo___destroy_vector_22b20 = vector___destroy_vector<
    __Cr_shared_ptr_TestInfo_9a36f,
    allocator<__Cr_shared_ptr_TestInfo_9a36f>,
    __Cr_vector_shared_ptr_TestInfo_1d077,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo___destroy_vector_d9391 = vector___destroy_vector<
    __Cr_shared_ptr_TestInfo_89a4d,
    allocator<__Cr_shared_ptr_TestInfo_89a4d>,
    __Cr_vector_shared_ptr_TestInfo_e6c2f,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo___destroy_vector_29ac2 = vector___destroy_vector<
    __Cr_shared_ptr_TestInfo_22a01,
    allocator<__Cr_shared_ptr_TestInfo_22a01>,
    __Cr_vector_shared_ptr_TestInfo_434f9,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo___destroy_vector_28597 = vector___destroy_vector<
    __Cr_shared_ptr_TestInfo_b693c,
    allocator<__Cr_shared_ptr_TestInfo_b693c>,
    __Cr_vector_shared_ptr_TestInfo_c208e,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo___destroy_vector_9194c = vector___destroy_vector<
    __Cr_shared_ptr_TestInfo_42626,
    allocator<__Cr_shared_ptr_TestInfo_42626>,
    __Cr_vector_shared_ptr_TestInfo_88c5a,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo___destroy_vector_9c987 = vector___destroy_vector<
    __Cr_shared_ptr_TestInfo_4a05c,
    allocator<__Cr_shared_ptr_TestInfo_4a05c>,
    __Cr_vector_shared_ptr_TestInfo_4264b,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_shared_ptr_TestInfo___destroy_vector_8afc4 = vector___destroy_vector<
    __Cr_shared_ptr_TestInfo_012c5,
    allocator<__Cr_shared_ptr_TestInfo_012c5>,
    __Cr_vector_shared_ptr_TestInfo_1d6b5,
>;

#[cfg(feature = "shell")]
pub type vector_shared_ptr_AsyncHooksWrap___destroy_vector = vector___destroy_vector<
    shared_ptr<AsyncHooksWrap>,
    allocator<shared_ptr<AsyncHooksWrap>>,
    vector_shared_ptr_AsyncHooksWrap,
>;

#[cfg(feature = "v8")]
pub type __Cr_vector_shared_ptr_BackingStore___destroy_vector_b4447 = vector___destroy_vector<
    shared_ptr<BackingStore>,
    allocator<shared_ptr<BackingStore>>,
    __Cr_vector_shared_ptr_BackingStore_3182a,
>;

#[cfg(feature = "v8")]
pub type vector_shared_ptr_Global_Value___destroy_vector = vector___destroy_vector<
    shared_ptr<Global<crate::include::v8_value::Value>>,
    allocator_shared_ptr_Global_Value,
    vector_shared_ptr_Global_Value,
>;

#[cfg(feature = "v8")]
pub type __Cr_vector_shared_ptr_BackingStore___destroy_vector_4f63b = vector___destroy_vector<
    shared_ptr<crate::src::objects::backing_store::BackingStore>,
    allocator<shared_ptr<crate::src::objects::backing_store::BackingStore>>,
    __Cr_vector_shared_ptr_BackingStore_ac584,
>;

#[cfg(feature = "v8")]
pub type vector_shared_ptr_NativeModule___destroy_vector = vector___destroy_vector<
    shared_ptr<NativeModule>,
    allocator<shared_ptr<NativeModule>>,
    vector_shared_ptr_NativeModule,
>;

#[cfg(feature = "v8")]
pub type vector_shared_ptr_SectionBuffer___destroy_vector = vector___destroy_vector<
    shared_ptr<StreamingDecoder_SectionBuffer>,
    allocator<shared_ptr<StreamingDecoder_SectionBuffer>>,
    vector_shared_ptr_SectionBuffer,
>;

#[cfg(feature = "v8")]
pub type vector_shared_ptr_AsyncStackTrace___destroy_vector = vector___destroy_vector<
    shared_ptr<AsyncStackTrace>,
    allocator<shared_ptr<AsyncStackTrace>>,
    vector_shared_ptr_AsyncStackTrace,
>;

#[cfg(feature = "v8")]
pub type vector_shared_ptr_StackFrame___destroy_vector =
    vector___destroy_vector<shared_ptr<StackFrame>, allocator<shared_ptr<StackFrame>>, vector_shared_ptr_StackFrame>;

#[cfg(feature = "v8")]
pub type vector_shared_ptr_V8DebuggerScript___destroy_vector = vector___destroy_vector<
    shared_ptr<V8DebuggerScript>,
    allocator<shared_ptr<V8DebuggerScript>>,
    vector_shared_ptr_V8DebuggerScript,
>;

pub type vector_span_const_i8___destroy_vector =
    vector___destroy_vector<__Cr_span_af3c9<i8, *const i8>, allocator_span_const_i8, vector_span_const_i8>;

#[cfg(feature = "v8")]
pub type vector_ssub_match___destroy_vector =
    vector___destroy_vector<sub_match<__wrap_iter<*const i8>>, allocator_ssub_match, vector_ssub_match>;

pub type vector_string___destroy_vector =
    vector___destroy_vector<basic_string<i8>, allocator<basic_string<i8>>, vector_string>;

pub type vector_string_view___destroy_vector =
    vector___destroy_vector<basic_string_view<i8, char_traits_i8>, allocator_string_view, vector_string_view>;

#[cfg(feature = "v8")]
pub type vector_thread___destroy_vector = vector___destroy_vector<thread, allocator<thread>, vector_thread>;

pub type vector_tuple_bool___destroy_vector =
    vector___destroy_vector<__Cr_tuple_39ed7<bool>, allocator<__Cr_tuple_39ed7<bool>>, vector_tuple_bool>;

pub type vector_tuple_i8___destroy_vector =
    vector___destroy_vector<__Cr_tuple_39ed7<i8>, allocator<__Cr_tuple_39ed7<i8>>, vector_tuple_i8>;

#[cfg(feature = "unittests")]
pub type vector_tuple_const_i8_ptr_i32___destroy_vector =
    vector___destroy_vector<tuple_const_i8_ptr_i32, allocator<tuple_const_i8_ptr_i32>, vector_tuple_const_i8_ptr_i32>;

#[cfg(feature = "v8")]
pub type vector_c426___destroy_vector =
    vector___destroy_vector<tuple_const_i8_ptr_601b, allocator<tuple_const_i8_ptr_601b>, vector_c426>;

#[cfg(feature = "v8")]
pub type vector_a11f___destroy_vector =
    vector___destroy_vector<tuple_const_i8_ptr_0dbc, allocator<tuple_const_i8_ptr_0dbc>, vector_a11f>;

pub type vector_tuple_f64___destroy_vector =
    vector___destroy_vector<__Cr_tuple_39ed7<f64>, allocator<__Cr_tuple_39ed7<f64>>, vector_tuple_f64>;

#[cfg(feature = "unittests")]
pub type vector_164e___destroy_vector =
    vector___destroy_vector<tuple_CopyableAny_7dda, allocator<tuple_CopyableAny_7dda>, vector_164e>;

#[cfg(feature = "unittests")]
pub type vector_9bb9___destroy_vector =
    vector___destroy_vector<tuple_CopyableAny_aefe, allocator<tuple_CopyableAny_aefe>, vector_9bb9>;

#[cfg(feature = "unittests")]
pub type vector_tuple_CopyableAny_CopyableAny___destroy_vector = vector___destroy_vector<
    tuple_CopyableAny_CopyableAny,
    allocator<tuple_CopyableAny_CopyableAny>,
    vector_tuple_CopyableAny_CopyableAny,
>;

#[cfg(feature = "unittests")]
pub type vector_tuple_CopyableAny___destroy_vector = vector___destroy_vector<
    __Cr_tuple_39ed7<CopyableAny>,
    allocator<__Cr_tuple_39ed7<CopyableAny>>,
    vector_tuple_CopyableAny,
>;

#[cfg(feature = "unittests")]
pub type vector_70a6___destroy_vector = vector___destroy_vector<tuple_b38f, allocator<tuple_b38f>, vector_70a6>;

#[cfg(feature = "unittests")]
pub type vector_8c51___destroy_vector = vector___destroy_vector<tuple_1705, allocator<tuple_1705>, vector_8c51>;

#[cfg(feature = "unittests")]
pub type vector_a206___destroy_vector = vector___destroy_vector<tuple_c20e, allocator<tuple_c20e>, vector_a206>;

#[cfg(feature = "unittests")]
pub type vector_59b6___destroy_vector = vector___destroy_vector<tuple_5abf, allocator<tuple_5abf>, vector_59b6>;

#[cfg(feature = "unittests")]
pub type vector_7325___destroy_vector = vector___destroy_vector<tuple_8723, allocator<tuple_8723>, vector_7325>;

#[cfg(feature = "unittests")]
pub type vector_ef39___destroy_vector = vector___destroy_vector<tuple_59c5, allocator<tuple_59c5>, vector_ef39>;

#[cfg(feature = "unittests")]
pub type vector_e5dc___destroy_vector = vector___destroy_vector<tuple_cefd, allocator<tuple_cefd>, vector_e5dc>;

#[cfg(feature = "unittests")]
pub type vector_3270___destroy_vector = vector___destroy_vector<tuple_225c, allocator<tuple_225c>, vector_3270>;

#[cfg(feature = "unittests")]
pub type vector_ef34___destroy_vector = vector___destroy_vector<tuple_292b, allocator<tuple_292b>, vector_ef34>;

#[cfg(feature = "unittests")]
pub type vector_tuple_ElementOfImplCorpusType_u8___destroy_vector = vector___destroy_vector<
    tuple_ElementOfImplCorpusType_u8,
    allocator<tuple_ElementOfImplCorpusType_u8>,
    vector_tuple_ElementOfImplCorpusType_u8,
>;

pub type vector_tuple_ElementOfImplCorpusType___destroy_vector = vector___destroy_vector<
    __Cr_tuple_39ed7<usize>,
    allocator<__Cr_tuple_39ed7<usize>>,
    vector_tuple_ElementOfImplCorpusType,
>;

#[cfg(feature = "unittests")]
pub type vector_7d3a___destroy_vector = vector___destroy_vector<
    tuple_ASTNode_CopyableAny_CopyableAny,
    allocator<tuple_ASTNode_CopyableAny_CopyableAny>,
    vector_7d3a,
>;

#[cfg(feature = "unittests")]
pub type vector_tuple_i32_i32_tuple_i32___destroy_vector = vector___destroy_vector<
    tuple_i32_i32_tuple_i32,
    allocator<tuple_i32_i32_tuple_i32>,
    vector_tuple_i32_i32_tuple_i32,
>;

#[cfg(feature = "unittests")]
pub type vector_tuple_i32_i32_vector_u8_bool___destroy_vector = vector___destroy_vector<
    tuple_i32_i32_vector_u8_bool,
    allocator<tuple_i32_i32_vector_u8_bool>,
    vector_tuple_i32_i32_vector_u8_bool,
>;

#[cfg(feature = "unittests")]
pub type vector_tuple_i32_i32_vector_u8___destroy_vector = vector___destroy_vector<
    tuple_i32_i32_vector_u8,
    allocator<tuple_i32_i32_vector_u8>,
    vector_tuple_i32_i32_vector_u8,
>;

pub type vector_tuple_i32___destroy_vector =
    vector___destroy_vector<__Cr_tuple_39ed7<i32>, allocator<__Cr_tuple_39ed7<i32>>, vector_tuple_i32>;

pub type vector_tuple_array_i32_4___destroy_vector =
    vector___destroy_vector<tuple_array_i32_4, allocator<tuple_array_i32_4>, vector_tuple_array_i32_4>;

#[cfg(feature = "unittests")]
pub type vector_3be4___destroy_vector =
    vector___destroy_vector<tuple_array_Simd128_4_a123, allocator<tuple_array_Simd128_4_a123>, vector_3be4>;

#[cfg(feature = "unittests")]
pub type vector_tuple_list_CopyableAny___destroy_vector = vector___destroy_vector<
    __Cr_tuple_39ed7<list_CopyableAny>,
    allocator<__Cr_tuple_39ed7<list_CopyableAny>>,
    vector_tuple_list_CopyableAny,
>;

#[cfg(feature = "unittests")]
pub type vector_tuple_list_i32_list_i32___destroy_vector = vector___destroy_vector<
    tuple_list_i32_list_i32,
    allocator<tuple_list_i32_list_i32>,
    vector_tuple_list_i32_list_i32,
>;

#[cfg(feature = "unittests")]
pub type vector_c082___destroy_vector = vector___destroy_vector<tuple_fff1, allocator<tuple_fff1>, vector_c082>;

#[cfg(feature = "unittests")]
pub type vector_e2f6___destroy_vector = vector___destroy_vector<
    __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    allocator<__Cr_tuple_39ed7<list_tuple_string_CopyableAny>>,
    vector_e2f6,
>;

#[cfg(feature = "unittests")]
pub type vector_fd53___destroy_vector = vector___destroy_vector<tuple_4b37, allocator<tuple_4b37>, vector_fd53>;

#[cfg(feature = "unittests")]
pub type vector_5554___destroy_vector = vector___destroy_vector<tuple_7018, allocator<tuple_7018>, vector_5554>;

#[cfg(feature = "unittests")]
pub type vector_82ca___destroy_vector =
    vector___destroy_vector<__Cr_tuple_39ed7<list_c801>, allocator<__Cr_tuple_39ed7<list_c801>>, vector_82ca>;

#[cfg(feature = "unittests")]
pub type vector_9887___destroy_vector = vector___destroy_vector<tuple_5bd2, allocator<tuple_5bd2>, vector_9887>;

#[cfg(feature = "unittests")]
pub type vector_891e___destroy_vector =
    vector___destroy_vector<__Cr_tuple_39ed7<list_24c3>, allocator<__Cr_tuple_39ed7<list_24c3>>, vector_891e>;

#[cfg(feature = "unittests")]
pub type vector_tuple_set_i32_set_i32___destroy_vector =
    vector___destroy_vector<tuple_set_i32_set_i32, allocator<tuple_set_i32_set_i32>, vector_tuple_set_i32_set_i32>;

#[cfg(feature = "unittests")]
pub type vector_tuple_string_CopyableAny___destroy_vector = vector___destroy_vector<
    tuple_string_CopyableAny,
    allocator<tuple_string_CopyableAny>,
    vector_tuple_string_CopyableAny,
>;

#[cfg(feature = "unittests")]
pub type vector_tuple_string_string___destroy_vector =
    vector___destroy_vector<tuple_string_string, allocator<tuple_string_string>, vector_tuple_string_string>;

#[cfg(feature = "unittests")]
pub type vector_tuple_string_Flags_vector_u8___destroy_vector = vector___destroy_vector<
    tuple_string_Flags_vector_u8,
    allocator<tuple_string_Flags_vector_u8>,
    vector_tuple_string_Flags_vector_u8,
>;

#[cfg(feature = "unittests")]
pub type vector_tuple_string_Flags_vector_u16___destroy_vector = vector___destroy_vector<
    tuple_string_Flags_vector_u16,
    allocator<tuple_string_Flags_vector_u16>,
    vector_tuple_string_Flags_vector_u16,
>;

pub type vector_tuple_string___destroy_vector =
    vector___destroy_vector<__Cr_tuple_39ed7<basic_string<i8>>, allocator_tuple_string, vector_tuple_string>;

#[cfg(feature = "unittests")]
pub type vector_0e9d___destroy_vector = vector___destroy_vector<tuple_8356, allocator<tuple_8356>, vector_0e9d>;

#[cfg(feature = "unittests")]
pub type vector_tuple_tuple_CopyableAny___destroy_vector = vector___destroy_vector<
    __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
    allocator_tuple_tuple_CopyableAny,
    vector_tuple_tuple_CopyableAny,
>;

pub type vector_304f___destroy_vector =
    vector___destroy_vector<__Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>, allocator_419f, vector_304f>;

#[cfg(feature = "unittests")]
pub type vector_0429___destroy_vector =
    vector___destroy_vector<__Cr_tuple_39ed7<tuple_fff1>, allocator<__Cr_tuple_39ed7<tuple_fff1>>, vector_0429>;

#[cfg(feature = "unittests")]
pub type vector_e52f___destroy_vector =
    vector___destroy_vector<__Cr_tuple_39ed7<tuple_f893>, allocator<__Cr_tuple_39ed7<tuple_f893>>, vector_e52f>;

#[cfg(feature = "unittests")]
pub type vector_7609___destroy_vector = vector___destroy_vector<
    __Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>,
    allocator<__Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>>,
    vector_7609,
>;

#[cfg(feature = "unittests")]
pub type vector_934a___destroy_vector = vector___destroy_vector<tuple_7caf, allocator<tuple_7caf>, vector_934a>;

#[cfg(feature = "unittests")]
pub type vector_2619___destroy_vector =
    vector___destroy_vector<__Cr_tuple_39ed7<variant_09ab>, allocator<__Cr_tuple_39ed7<variant_09ab>>, vector_2619>;

#[cfg(feature = "unittests")]
pub type vector_b57b___destroy_vector = vector___destroy_vector<tuple_d73d, allocator<tuple_d73d>, vector_b57b>;

#[cfg(feature = "unittests")]
pub type vector_d124___destroy_vector = vector___destroy_vector<tuple_f893, allocator<tuple_f893>, vector_d124>;

#[cfg(feature = "unittests")]
pub type vector_tuple_variant_Flag_Flag___destroy_vector = vector___destroy_vector<
    __Cr_tuple_39ed7<variant_ExitCodeT_SignalT>,
    allocator<__Cr_tuple_39ed7<variant_ExitCodeT_SignalT>>,
    vector_tuple_variant_Flag_Flag,
>;

#[cfg(feature = "unittests")]
pub type vector_tuple_vector_i32_i32___destroy_vector =
    vector___destroy_vector<tuple_vector_i32_i32, allocator<tuple_vector_i32_i32>, vector_tuple_vector_i32_i32>;

#[cfg(feature = "unittests")]
pub type vector_tuple_vector_Module___destroy_vector = vector___destroy_vector<
    __Cr_tuple_39ed7<vector_Module>,
    allocator<__Cr_tuple_39ed7<vector_Module>>,
    vector_tuple_vector_Module,
>;

#[cfg(feature = "unittests")]
pub type vector_tuple_u8_ElementOfImplCorpusType___destroy_vector = vector___destroy_vector<
    tuple_u8_ElementOfImplCorpusType,
    allocator<tuple_u8_ElementOfImplCorpusType>,
    vector_tuple_u8_ElementOfImplCorpusType,
>;

#[cfg(feature = "v8")]
pub type vector_tuple_u32_u32_u32___destroy_vector =
    vector___destroy_vector<tuple_u32_u32_u32, allocator<tuple_u32_u32_u32>, vector_tuple_u32_u32_u32>;

pub type vector_tuple_u32___destroy_vector =
    vector___destroy_vector<__Cr_tuple_39ed7<u32>, allocator<__Cr_tuple_39ed7<u32>>, vector_tuple_u32>;

#[cfg(feature = "unittests")]
pub type vector_tuple_ModuleGraphSpec___destroy_vector = vector___destroy_vector<
    __Cr_tuple_39ed7<ModuleGraphSpec>,
    allocator<__Cr_tuple_39ed7<ModuleGraphSpec>>,
    vector_tuple_ModuleGraphSpec,
>;

#[cfg(feature = "shell")]
pub type vector_3df2___destroy_vector =
    vector___destroy_vector<tuple_Global_Promise_67ea, allocator<tuple_Global_Promise_67ea>, vector_3df2>;

#[cfg(feature = "v8")]
pub type vector_tuple_Flag_ptr_Flag_ptr___destroy_vector = vector___destroy_vector<
    tuple_Flag_ptr_Flag_ptr,
    allocator<tuple_Flag_ptr_Flag_ptr>,
    vector_tuple_Flag_ptr_Flag_ptr,
>;

#[cfg(feature = "v8")]
pub type vector_4946___destroy_vector = vector___destroy_vector<
    tuple_Tagged_HeapObject_SlotType_usize,
    allocator<tuple_Tagged_HeapObject_SlotType_usize>,
    vector_4946,
>;

#[cfg(feature = "unittests")]
pub type vector_d8ff___destroy_vector =
    vector___destroy_vector<tuple_WasmOpcode_7741, allocator<tuple_WasmOpcode_7741>, vector_d8ff>;

#[cfg(feature = "unittests")]
pub type vector_tuple_WasmOpcode_Float32_Float32___destroy_vector = vector___destroy_vector<
    tuple_WasmOpcode_Float32_Float32,
    allocator<tuple_WasmOpcode_Float32_Float32>,
    vector_tuple_WasmOpcode_Float32_Float32,
>;

#[cfg(feature = "unittests")]
pub type vector_tuple_WasmOpcode_Float32___destroy_vector = vector___destroy_vector<
    tuple_WasmOpcode_Float32,
    allocator<tuple_WasmOpcode_Float32>,
    vector_tuple_WasmOpcode_Float32,
>;

#[cfg(feature = "unittests")]
pub type vector_5a2f___destroy_vector =
    vector___destroy_vector<tuple_WasmOpcode_ca5a, allocator<tuple_WasmOpcode_ca5a>, vector_5a2f>;

#[cfg(feature = "unittests")]
pub type vector_71c5___destroy_vector =
    vector___destroy_vector<tuple_WasmOpcode_913c, allocator<tuple_WasmOpcode_913c>, vector_71c5>;

#[cfg(feature = "unittests")]
pub type vector_b755___destroy_vector =
    vector___destroy_vector<tuple_WasmOpcode_25df, allocator<tuple_WasmOpcode_25df>, vector_b755>;

#[cfg(feature = "cctest")]
pub type vector_unique_ptr_MockTraceObject___destroy_vector = vector___destroy_vector<
    unique_ptr_MockTraceObject,
    allocator<unique_ptr_MockTraceObject>,
    vector_unique_ptr_MockTraceObject,
>;

#[cfg(feature = "cctest")]
pub type vector_unique_ptr_ApiTestFuzzer___destroy_vector = vector___destroy_vector<
    unique_ptr_ApiTestFuzzer,
    allocator<unique_ptr_ApiTestFuzzer>,
    vector_unique_ptr_ApiTestFuzzer,
>;

#[cfg(feature = "unittests")]
pub type vector_unique_ptr_MutexTestThread___destroy_vector = vector___destroy_vector<
    unique_ptr_MutexTestThread,
    allocator<unique_ptr_MutexTestThread>,
    vector_unique_ptr_MutexTestThread,
>;

#[cfg(feature = "benchmarks")]
pub type vector_unique_ptr_Benchmark___destroy_vector =
    vector___destroy_vector<unique_ptr_Benchmark, allocator<unique_ptr_Benchmark>, vector_unique_ptr_Benchmark>;

pub type vector_unique_ptr_i8_array___destroy_vector =
    vector___destroy_vector<unique_ptr_i8_array, allocator<unique_ptr_i8_array>, vector_unique_ptr_i8_array>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_CustomSpaceBase___destroy_vector = vector___destroy_vector<
    unique_ptr_CustomSpaceBase,
    allocator<unique_ptr_CustomSpaceBase>,
    vector_unique_ptr_CustomSpaceBase,
>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_BaseSpace___destroy_vector =
    vector___destroy_vector<unique_ptr_BaseSpace, allocator<unique_ptr_BaseSpace>, vector_unique_ptr_BaseSpace>;

#[cfg(feature = "redline")]
pub type vector_unique_ptr_Generator___destroy_vector =
    vector___destroy_vector<unique_ptr_Generator, allocator<unique_ptr_Generator>, vector_unique_ptr_Generator>;

#[cfg(feature = "redline")]
pub type vector_unique_ptr_Mutator___destroy_vector =
    vector___destroy_vector<unique_ptr_Mutator, allocator<unique_ptr_Mutator>, vector_unique_ptr_Mutator>;

#[cfg(feature = "redline")]
pub type vector_unique_ptr_Reducer___destroy_vector =
    vector___destroy_vector<unique_ptr_Reducer, allocator<unique_ptr_Reducer>, vector_unique_ptr_Reducer>;

#[cfg(feature = "redline")]
pub type vector_unique_ptr_Worker___destroy_vector =
    vector___destroy_vector<unique_ptr_Worker, allocator<unique_ptr_Worker>, vector_unique_ptr_Worker>;

#[cfg(feature = "v8")]
pub type vector_c341___destroy_vector = vector___destroy_vector<
    unique_ptr_array_PersistentNode_256,
    allocator<unique_ptr_array_PersistentNode_256>,
    vector_c341,
>;

pub type vector_unique_ptr_u8_array___destroy_vector =
    vector___destroy_vector<unique_ptr_u8_array, allocator<unique_ptr_u8_array>, vector_unique_ptr_u8_array>;

pub type vector_unique_ptr_u32___destroy_vector =
    vector___destroy_vector<unique_ptr_u32, allocator<unique_ptr_u32>, vector_unique_ptr_u32>;

#[cfg(feature = "unittests")]
pub type vector_unique_ptr_DeserializeThread___destroy_vector = vector___destroy_vector<
    unique_ptr_DeserializeThread,
    allocator<unique_ptr_DeserializeThread>,
    vector_unique_ptr_DeserializeThread,
>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_Node___destroy_vector =
    vector___destroy_vector<unique_ptr_Node, allocator<unique_ptr_Node>, vector_unique_ptr_Node>;

#[cfg(feature = "unittests")]
pub type vector_unique_ptr_MergeThread___destroy_vector =
    vector___destroy_vector<unique_ptr_MergeThread, allocator<unique_ptr_MergeThread>, vector_unique_ptr_MergeThread>;

#[cfg(feature = "unittests")]
pub type vector_unique_ptr_CachedData___destroy_vector =
    vector___destroy_vector<unique_ptr_CachedData, allocator<unique_ptr_CachedData>, vector_unique_ptr_CachedData>;

#[cfg(feature = "unittests")]
pub type vector_unique_ptr_ConsumeCodeCacheTask___destroy_vector = vector___destroy_vector<
    unique_ptr_ConsumeCodeCacheTask,
    allocator<unique_ptr_ConsumeCodeCacheTask>,
    vector_unique_ptr_ConsumeCodeCacheTask,
>;

#[cfg(feature = "shell")]
pub type vector_unique_ptr_SerializationData___destroy_vector = vector___destroy_vector<
    unique_ptr_SerializationData,
    allocator<unique_ptr_SerializationData>,
    vector_unique_ptr_SerializationData,
>;

pub type vector_unique_ptr_Task___destroy_vector =
    vector___destroy_vector<__Cr_unique_ptr_Task_abff1, allocator<__Cr_unique_ptr_Task_abff1>, vector_unique_ptr_Task>;

#[cfg(feature = "unittests")]
pub type vector_e4cb___destroy_vector = vector___destroy_vector<
    unique_ptr_ConcurrentAllocationThread,
    allocator<unique_ptr_ConcurrentAllocationThread>,
    vector_e4cb,
>;

#[cfg(feature = "unittests")]
pub type vector_1b15___destroy_vector = vector___destroy_vector<
    unique_ptr_IdentityMapOnClientThread,
    allocator<unique_ptr_IdentityMapOnClientThread>,
    vector_1b15,
>;

#[cfg(feature = "unittests")]
pub type vector_unique_ptr_InfiniteLooperThread___destroy_vector = vector___destroy_vector<
    unique_ptr_InfiniteLooperThread,
    allocator<unique_ptr_InfiniteLooperThread>,
    vector_unique_ptr_InfiniteLooperThread,
>;

#[cfg(feature = "unittests")]
pub type vector_0051___destroy_vector =
    vector___destroy_vector<unique_ptr_9903, allocator<unique_ptr_9903>, vector_0051>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_ParallelItem___destroy_vector = vector___destroy_vector<
    unique_ptr_ParallelItem,
    allocator<unique_ptr_ParallelItem>,
    vector_unique_ptr_ParallelItem,
>;

#[cfg(feature = "unittests")]
pub type vector_8754___destroy_vector = vector___destroy_vector<
    unique_ptr_SharedFixedArrayAllocationThread,
    allocator<unique_ptr_SharedFixedArrayAllocationThread>,
    vector_8754,
>;

#[cfg(feature = "unittests")]
pub type vector_f940___destroy_vector =
    vector___destroy_vector<unique_ptr_c5fa, allocator<unique_ptr_c5fa>, vector_f940>;

#[cfg(feature = "unittests")]
pub type vector_e6d1___destroy_vector = vector___destroy_vector<
    unique_ptr_SharedMapSpaceAllocationThread,
    allocator<unique_ptr_SharedMapSpaceAllocationThread>,
    vector_e6d1,
>;

#[cfg(feature = "unittests")]
pub type vector_c4de___destroy_vector = vector___destroy_vector<
    unique_ptr_SharedOldSpaceAllocationThread,
    allocator<unique_ptr_SharedOldSpaceAllocationThread>,
    vector_c4de,
>;

#[cfg(feature = "unittests")]
pub type vector_1232___destroy_vector =
    vector___destroy_vector<unique_ptr_6b6d, allocator<unique_ptr_6b6d>, vector_1232>;

#[cfg(feature = "unittests")]
pub type vector_f8b4___destroy_vector =
    vector___destroy_vector<unique_ptr_c1d7, allocator<unique_ptr_c1d7>, vector_f8b4>;

#[cfg(feature = "unittests")]
pub type vector_1f53___destroy_vector =
    vector___destroy_vector<unique_ptr_b3bc, allocator<unique_ptr_b3bc>, vector_1f53>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_TaskState___destroy_vector =
    vector___destroy_vector<unique_ptr_TaskState, allocator<unique_ptr_TaskState>, vector_unique_ptr_TaskState>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_CpuProfile___destroy_vector =
    vector___destroy_vector<unique_ptr_CpuProfile, allocator<unique_ptr_CpuProfile>, vector_unique_ptr_CpuProfile>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_Evacuator___destroy_vector =
    vector___destroy_vector<unique_ptr_Evacuator, allocator<unique_ptr_Evacuator>, vector_unique_ptr_Evacuator>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_HeapSnapshot___destroy_vector = vector___destroy_vector<
    unique_ptr_HeapSnapshot,
    allocator<unique_ptr_HeapSnapshot>,
    vector_unique_ptr_HeapSnapshot,
>;

#[cfg(feature = "testing")]
pub type vector_unique_ptr_SetupGlobalTask___destroy_vector = vector___destroy_vector<
    unique_ptr_SetupGlobalTask,
    allocator<unique_ptr_SetupGlobalTask>,
    vector_unique_ptr_SetupGlobalTask,
>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_Scavenger___destroy_vector =
    vector___destroy_vector<unique_ptr_Scavenger, allocator<unique_ptr_Scavenger>, vector_unique_ptr_Scavenger>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_BlockVector___destroy_vector =
    vector___destroy_vector<unique_ptr_BlockVector, allocator<unique_ptr_BlockVector>, vector_unique_ptr_BlockVector>;

#[cfg(feature = "unittests")]
pub type vector_8ec1___destroy_vector = vector___destroy_vector<
    unique_ptr_TestingAssemblerBuffer,
    allocator<unique_ptr_TestingAssemblerBuffer>,
    vector_8ec1,
>;

#[cfg(feature = "v8")]
pub type vector_d191___destroy_vector = vector___destroy_vector<
    unique_ptr_TurbofanCompilationJob,
    allocator<unique_ptr_TurbofanCompilationJob>,
    vector_d191,
>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_UpdatingItem___destroy_vector = vector___destroy_vector<
    unique_ptr_UpdatingItem,
    allocator<unique_ptr_UpdatingItem>,
    vector_unique_ptr_UpdatingItem,
>;

#[cfg(feature = "builtins")]
pub type vector_unique_ptr_CodeAssemblerLabel___destroy_vector = vector___destroy_vector<
    unique_ptr_CodeAssemblerLabel,
    allocator<unique_ptr_CodeAssemblerLabel>,
    vector_unique_ptr_CodeAssemblerLabel,
>;

#[cfg(feature = "debug_helper")]
pub type vector_unique_ptr_ObjectProperty___destroy_vector = vector___destroy_vector<
    unique_ptr_ObjectProperty,
    allocator<unique_ptr_ObjectProperty>,
    vector_unique_ptr_ObjectProperty,
>;

#[cfg(feature = "debug_helper")]
pub type vector_unique_ptr_StructProperty___destroy_vector = vector___destroy_vector<
    unique_ptr_StructProperty,
    allocator<unique_ptr_StructProperty>,
    vector_unique_ptr_StructProperty,
>;

#[cfg(feature = "unittests")]
pub type vector_2a20___destroy_vector = vector___destroy_vector<
    unique_ptr_IsolateAllocatingThread,
    allocator<unique_ptr_IsolateAllocatingThread>,
    vector_2a20,
>;

#[cfg(feature = "torque_base")]
pub type vector_unique_ptr_InstanceTypeTree___destroy_vector = vector___destroy_vector<
    unique_ptr_InstanceTypeTree,
    allocator<unique_ptr_InstanceTypeTree>,
    vector_unique_ptr_InstanceTypeTree,
>;

#[cfg(feature = "torque_base")]
pub type vector_unique_ptr_AggregateType___destroy_vector = vector___destroy_vector<
    unique_ptr_AggregateType,
    allocator<unique_ptr_AggregateType>,
    vector_unique_ptr_AggregateType,
>;

#[cfg(feature = "torque_base")]
pub type vector_unique_ptr_AstNode___destroy_vector =
    vector___destroy_vector<unique_ptr_AstNode, allocator<unique_ptr_AstNode>, vector_unique_ptr_AstNode>;

#[cfg(feature = "torque_base")]
pub type vector_unique_ptr_Binding_LocalLabel___destroy_vector = vector___destroy_vector<
    unique_ptr_Binding_LocalLabel,
    allocator<unique_ptr_Binding_LocalLabel>,
    vector_unique_ptr_Binding_LocalLabel,
>;

#[cfg(feature = "torque_base")]
pub type vector_unique_ptr_Binding_LocalValue___destroy_vector = vector___destroy_vector<
    unique_ptr_Binding_LocalValue,
    allocator<unique_ptr_Binding_LocalValue>,
    vector_unique_ptr_Binding_LocalValue,
>;

#[cfg(feature = "torque_base")]
pub type vector_unique_ptr_BitFieldStructType___destroy_vector = vector___destroy_vector<
    unique_ptr_BitFieldStructType,
    allocator<unique_ptr_BitFieldStructType>,
    vector_unique_ptr_BitFieldStructType,
>;

#[cfg(feature = "torque_base")]
pub type vector_unique_ptr_Declarable___destroy_vector =
    vector___destroy_vector<unique_ptr_Declarable, allocator<unique_ptr_Declarable>, vector_unique_ptr_Declarable>;

#[cfg(feature = "torque_base")]
pub type vector_unique_ptr_Namespace___destroy_vector =
    vector___destroy_vector<unique_ptr_Namespace, allocator<unique_ptr_Namespace>, vector_unique_ptr_Namespace>;

#[cfg(feature = "torque_base")]
pub type vector_unique_ptr_Rule___destroy_vector =
    vector___destroy_vector<unique_ptr_Rule, allocator<unique_ptr_Rule>, vector_unique_ptr_Rule>;

#[cfg(feature = "torque_base")]
pub type vector_unique_ptr_Symbol___destroy_vector =
    vector___destroy_vector<unique_ptr_Symbol, allocator<unique_ptr_Symbol>, vector_unique_ptr_Symbol>;

#[cfg(feature = "torque_base")]
pub type vector_unique_ptr_Type___destroy_vector =
    vector___destroy_vector<unique_ptr_Type, allocator<unique_ptr_Type>, vector_unique_ptr_Type>;

#[cfg(feature = "builtins")]
pub type vector_unique_ptr_Block___destroy_vector = vector___destroy_vector<
    __Cr_unique_ptr_Block_484a5,
    allocator<__Cr_unique_ptr_Block_484a5>,
    vector_unique_ptr_Block,
>;

#[cfg(feature = "builtins")]
pub type vector_unique_ptr_Handler___destroy_vector =
    vector___destroy_vector<unique_ptr_Handler, allocator<unique_ptr_Handler>, vector_unique_ptr_Handler>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_QueueImpl___destroy_vector =
    vector___destroy_vector<unique_ptr_QueueImpl, allocator<unique_ptr_QueueImpl>, vector_unique_ptr_QueueImpl>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_AsyncCompileJob___destroy_vector = vector___destroy_vector<
    unique_ptr_AsyncCompileJob,
    allocator<unique_ptr_AsyncCompileJob>,
    vector_unique_ptr_AsyncCompileJob,
>;

#[cfg(feature = "v8")]
pub type vector_f59a___destroy_vector = vector___destroy_vector<
    unique_ptr_CompilationEventCallback,
    allocator<unique_ptr_CompilationEventCallback>,
    vector_f59a,
>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_StackMemory___destroy_vector =
    vector___destroy_vector<unique_ptr_StackMemory, allocator<unique_ptr_StackMemory>, vector_unique_ptr_StackMemory>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_WasmCode___destroy_vector =
    vector___destroy_vector<unique_ptr_WasmCode, allocator<unique_ptr_WasmCode>, vector_unique_ptr_WasmCode>;

#[cfg(feature = "tests")]
pub type vector_unique_ptr_WasmFunctionCompiler___destroy_vector = vector___destroy_vector<
    unique_ptr_WasmFunctionCompiler,
    allocator<unique_ptr_WasmFunctionCompiler>,
    vector_unique_ptr_WasmFunctionCompiler,
>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_WorkerThread___destroy_vector = vector___destroy_vector<
    unique_ptr_WorkerThread,
    allocator<unique_ptr_WorkerThread>,
    vector_unique_ptr_WorkerThread,
>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_TraceBufferChunk___destroy_vector = vector___destroy_vector<
    unique_ptr_TraceBufferChunk,
    allocator<unique_ptr_TraceBufferChunk>,
    vector_unique_ptr_TraceBufferChunk,
>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_V8DebuggerScript___destroy_vector = vector___destroy_vector<
    unique_ptr_V8DebuggerScript,
    allocator<unique_ptr_V8DebuggerScript>,
    vector_unique_ptr_V8DebuggerScript,
>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_Inspectable___destroy_vector = vector___destroy_vector<
    __Cr_unique_ptr_Inspectable_231ba,
    allocator<__Cr_unique_ptr_Inspectable_231ba>,
    vector_unique_ptr_Inspectable,
>;

#[cfg(feature = "v8")]
pub type __Cr_vector_unique_ptr_SearchMatch___destroy_vector_33a18 = vector___destroy_vector<
    __Cr_unique_ptr_SearchMatch_25ae3,
    allocator<__Cr_unique_ptr_SearchMatch_25ae3>,
    __Cr_vector_unique_ptr_SearchMatch_93a89,
>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_BreakLocation___destroy_vector = vector___destroy_vector<
    unique_ptr_BreakLocation,
    allocator<unique_ptr_BreakLocation>,
    vector_unique_ptr_BreakLocation,
>;

#[cfg(feature = "v8")]
pub type __Cr_vector_unique_ptr_CallFrame___destroy_vector_92983 = vector___destroy_vector<
    __Cr_unique_ptr_CallFrame_bd9ae,
    allocator<__Cr_unique_ptr_CallFrame_bd9ae>,
    __Cr_vector_unique_ptr_CallFrame_38dbf,
>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_DebugSymbols___destroy_vector = vector___destroy_vector<
    unique_ptr_DebugSymbols,
    allocator<unique_ptr_DebugSymbols>,
    vector_unique_ptr_DebugSymbols,
>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_Location___destroy_vector =
    vector___destroy_vector<unique_ptr_Location, allocator<unique_ptr_Location>, vector_unique_ptr_Location>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_LocationRange___destroy_vector = vector___destroy_vector<
    unique_ptr_LocationRange,
    allocator<unique_ptr_LocationRange>,
    vector_unique_ptr_LocationRange,
>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_ResolvedBreakpoint___destroy_vector = vector___destroy_vector<
    unique_ptr_ResolvedBreakpoint,
    allocator<unique_ptr_ResolvedBreakpoint>,
    vector_unique_ptr_ResolvedBreakpoint,
>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_Scope___destroy_vector =
    vector___destroy_vector<unique_ptr_Scope, allocator<unique_ptr_Scope>, vector_unique_ptr_Scope>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_ScriptPosition___destroy_vector = vector___destroy_vector<
    unique_ptr_ScriptPosition,
    allocator<unique_ptr_ScriptPosition>,
    vector_unique_ptr_ScriptPosition,
>;

#[cfg(feature = "v8")]
pub type __Cr_vector_unique_ptr_SearchMatch___destroy_vector_7f00f = vector___destroy_vector<
    __Cr_unique_ptr_SearchMatch_f5056,
    allocator<__Cr_unique_ptr_SearchMatch_f5056>,
    __Cr_vector_unique_ptr_SearchMatch_c7530,
>;

#[cfg(feature = "v8")]
pub type vector_3a74___destroy_vector = vector___destroy_vector<
    unique_ptr_CollectGarbageCallback,
    allocator<unique_ptr_CollectGarbageCallback>,
    vector_3a74,
>;

#[cfg(feature = "v8")]
pub type vector_002f___destroy_vector = vector___destroy_vector<
    unique_ptr_SamplingHeapProfileNode,
    allocator<unique_ptr_SamplingHeapProfileNode>,
    vector_002f,
>;

#[cfg(feature = "v8")]
pub type vector_c41a___destroy_vector = vector___destroy_vector<
    unique_ptr_SamplingHeapProfileSample,
    allocator<unique_ptr_SamplingHeapProfileSample>,
    vector_c41a,
>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_CoverageRange___destroy_vector = vector___destroy_vector<
    unique_ptr_CoverageRange,
    allocator<unique_ptr_CoverageRange>,
    vector_unique_ptr_CoverageRange,
>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_FunctionCoverage___destroy_vector = vector___destroy_vector<
    unique_ptr_FunctionCoverage,
    allocator<unique_ptr_FunctionCoverage>,
    vector_unique_ptr_FunctionCoverage,
>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_PositionTickInfo___destroy_vector = vector___destroy_vector<
    unique_ptr_PositionTickInfo,
    allocator<unique_ptr_PositionTickInfo>,
    vector_unique_ptr_PositionTickInfo,
>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_ProfileNode___destroy_vector =
    vector___destroy_vector<unique_ptr_ProfileNode, allocator<unique_ptr_ProfileNode>, vector_unique_ptr_ProfileNode>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_ScriptCoverage___destroy_vector = vector___destroy_vector<
    unique_ptr_ScriptCoverage,
    allocator<unique_ptr_ScriptCoverage>,
    vector_unique_ptr_ScriptCoverage,
>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_CallArgument___destroy_vector = vector___destroy_vector<
    unique_ptr_CallArgument,
    allocator<unique_ptr_CallArgument>,
    vector_unique_ptr_CallArgument,
>;

#[cfg(feature = "v8")]
pub type __Cr_vector_unique_ptr_CallFrame___destroy_vector_61fed = vector___destroy_vector<
    __Cr_unique_ptr_CallFrame_2b440,
    allocator<__Cr_unique_ptr_CallFrame_2b440>,
    __Cr_vector_unique_ptr_CallFrame_bff3d,
>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_EntryPreview___destroy_vector = vector___destroy_vector<
    unique_ptr_EntryPreview,
    allocator<unique_ptr_EntryPreview>,
    vector_unique_ptr_EntryPreview,
>;

#[cfg(feature = "v8")]
pub type vector_db6f___destroy_vector = vector___destroy_vector<
    unique_ptr_InternalPropertyDescriptor,
    allocator<unique_ptr_InternalPropertyDescriptor>,
    vector_db6f,
>;

#[cfg(feature = "v8")]
pub type vector_0004___destroy_vector = vector___destroy_vector<
    unique_ptr_PrivatePropertyDescriptor,
    allocator<unique_ptr_PrivatePropertyDescriptor>,
    vector_0004,
>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_PropertyDescriptor___destroy_vector = vector___destroy_vector<
    __Cr_unique_ptr_PropertyDescriptor_dfb65,
    allocator<__Cr_unique_ptr_PropertyDescriptor_dfb65>,
    vector_unique_ptr_PropertyDescriptor,
>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_PropertyPreview___destroy_vector = vector___destroy_vector<
    unique_ptr_PropertyPreview,
    allocator<unique_ptr_PropertyPreview>,
    vector_unique_ptr_PropertyPreview,
>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_RemoteObject___destroy_vector = vector___destroy_vector<
    __Cr_unique_ptr_RemoteObject_46b3c,
    allocator<__Cr_unique_ptr_RemoteObject_46b3c>,
    vector_unique_ptr_RemoteObject,
>;

#[cfg(feature = "v8")]
pub type __Cr_vector_unique_ptr_Domain___destroy_vector_66e7a = vector___destroy_vector<
    __Cr_unique_ptr_Domain_c2cac,
    allocator<__Cr_unique_ptr_Domain_c2cac>,
    __Cr_vector_unique_ptr_Domain_6497c,
>;

#[cfg(feature = "v8")]
pub type __Cr_vector_unique_ptr_Domain___destroy_vector_15dd2 = vector___destroy_vector<
    __Cr_unique_ptr_Domain_886c1,
    allocator<__Cr_unique_ptr_Domain_886c1>,
    __Cr_vector_unique_ptr_Domain_d7375,
>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_Value___destroy_vector =
    vector___destroy_vector<unique_ptr_Value, allocator<unique_ptr_Value>, vector_unique_ptr_Value>;

#[cfg(feature = "v8")]
pub type vector_6a07___destroy_vector =
    vector___destroy_vector<unordered_map_9342, allocator<unordered_map_9342>, vector_6a07>;

#[cfg(feature = "unittests")]
pub type vector_8556___destroy_vector = vector___destroy_vector<
    variant_i8_ElementOfImplCorpusType,
    allocator<variant_i8_ElementOfImplCorpusType>,
    vector_8556,
>;

#[cfg(feature = "unittests")]
pub type vector_a57f___destroy_vector =
    vector___destroy_vector<variant_CopyableAny_dc04, allocator<variant_CopyableAny_dc04>, vector_a57f>;

#[cfg(feature = "unittests")]
pub type vector_27c8___destroy_vector =
    vector___destroy_vector<variant_CopyableAny_f486, allocator<variant_CopyableAny_f486>, vector_27c8>;

#[cfg(feature = "unittests")]
pub type vector_536b___destroy_vector = vector___destroy_vector<variant_ede0, allocator<variant_ede0>, vector_536b>;

#[cfg(feature = "unittests")]
pub type vector_7d2a___destroy_vector = vector___destroy_vector<
    variant_ElementOfImplCorpusType_i32,
    allocator<variant_ElementOfImplCorpusType_i32>,
    vector_7d2a,
>;

#[cfg(feature = "unittests")]
pub type vector_165a___destroy_vector = vector___destroy_vector<
    variant_ElementOfImplCorpusType_u32,
    allocator<variant_ElementOfImplCorpusType_u32>,
    vector_165a,
>;

#[cfg(feature = "fuzzers")]
pub type vector_variant_i32_string___destroy_vector =
    vector___destroy_vector<variant_i32_string, allocator<variant_i32_string>, vector_variant_i32_string>;

#[cfg(feature = "unittests")]
pub type vector_a654___destroy_vector = vector___destroy_vector<variant_09ab, allocator<variant_09ab>, vector_a654>;

#[cfg(feature = "unittests")]
pub type vector_743c___destroy_vector = vector___destroy_vector<variant_00fe, allocator<variant_00fe>, vector_743c>;

#[cfg(feature = "unittests")]
pub type vector_e284___destroy_vector = vector___destroy_vector<variant_1f78, allocator<variant_1f78>, vector_e284>;

#[cfg(feature = "v8")]
pub type vector_aa30___destroy_vector =
    vector___destroy_vector<variant_HistogramUpdate_4b84, allocator<variant_HistogramUpdate_4b84>, vector_aa30>;

#[cfg(feature = "unittests")]
pub type vector_variant_Flag_Flag___destroy_vector =
    vector___destroy_vector<variant_ExitCodeT_SignalT, allocator<variant_ExitCodeT_SignalT>, vector_variant_Flag_Flag>;

#[cfg(feature = "unittests")]
pub type vector_variant_GenericKind_u32___destroy_vector = vector___destroy_vector<
    variant_GenericKind_u32,
    allocator<variant_GenericKind_u32>,
    vector_variant_GenericKind_u32,
>;

#[cfg(feature = "testing")]
pub type vector_variant_WasmValue_PrintSymbol___destroy_vector = vector___destroy_vector<
    variant_WasmValue_PrintSymbol,
    allocator<variant_WasmValue_PrintSymbol>,
    vector_variant_WasmValue_PrintSymbol,
>;

#[cfg(feature = "unittests")]
pub type vector_6557___destroy_vector =
    vector___destroy_vector<variant_FunctionType_a37b, allocator<variant_FunctionType_a37b>, vector_6557>;

#[cfg(feature = "unittests")]
pub type vector_variant_NumType_RefType___destroy_vector = vector___destroy_vector<
    variant_NumType_RefType,
    allocator<variant_NumType_RefType>,
    vector_variant_NumType_RefType,
>;

#[cfg(feature = "unittests")]
pub type vector_vector_Value___destroy_vector =
    vector___destroy_vector<__Cr_vector_Value_e452e, allocator<__Cr_vector_Value_e452e>, vector_vector_Value>;

#[cfg(feature = "unittests")]
pub type vector_vector_LastEdgeAndCounter___destroy_vector = vector___destroy_vector<
    vector_LastEdgeAndCounter,
    allocator<vector_LastEdgeAndCounter>,
    vector_vector_LastEdgeAndCounter,
>;

#[cfg(feature = "unittests")]
pub type vector_vector_bool___destroy_vector =
    vector___destroy_vector<vector_bool, allocator<vector_bool>, vector_vector_bool>;

pub type vector_vector_f64___destroy_vector =
    vector___destroy_vector<vector_f64, allocator<vector_f64>, vector_vector_f64>;

#[cfg(feature = "unittests")]
pub type vector_vector_Edge___destroy_vector =
    vector___destroy_vector<__Cr_vector_Edge_d92ad, allocator<__Cr_vector_Edge_d92ad>, vector_vector_Edge>;

pub type vector_vector_i32___destroy_vector =
    vector___destroy_vector<vector_i32, allocator<vector_i32>, vector_vector_i32>;

pub type vector_vector_isize___destroy_vector =
    vector___destroy_vector<vector_isize, allocator<vector_isize>, vector_vector_isize>;

#[cfg(feature = "redline")]
pub type vector_vector_Expression_ptr___destroy_vector = vector___destroy_vector<
    __Cr_vector_Expression_ptr_1a37f,
    allocator<__Cr_vector_Expression_ptr_1a37f>,
    vector_vector_Expression_ptr,
>;

#[cfg(feature = "redline")]
pub type vector_vector_Statement_ptr_ptr___destroy_vector = vector___destroy_vector<
    *mut __Cr_vector_Statement_ptr_35b77,
    allocator<*mut __Cr_vector_Statement_ptr_35b77>,
    vector_vector_Statement_ptr_ptr,
>;

#[cfg(feature = "redline")]
pub type vector_vector_Statement_ptr___destroy_vector = vector___destroy_vector<
    __Cr_vector_Statement_ptr_35b77,
    allocator<__Cr_vector_Statement_ptr_35b77>,
    vector_vector_Statement_ptr,
>;

pub type vector_vector_string___destroy_vector =
    vector___destroy_vector<vector_string, allocator<vector_string>, vector_vector_string>;

pub type vector_vector_EditType___destroy_vector =
    vector___destroy_vector<vector_BigO, allocator<vector_BigO>, vector_vector_EditType>;

pub type vector_vector_u8___destroy_vector =
    vector___destroy_vector<vector_JsType, allocator<vector_JsType>, vector_vector_u8>;

pub type vector_vector_usize___destroy_vector = vector___destroy_vector<
    vector_ElementOfImplCorpusType,
    allocator<vector_ElementOfImplCorpusType>,
    vector_vector_usize,
>;

pub type vector_vector_u16___destroy_vector =
    vector___destroy_vector<vector_u16, allocator<vector_u16>, vector_vector_u16>;

#[cfg(feature = "unittests")]
pub type vector_vector_DriverActionSpec___destroy_vector = vector___destroy_vector<
    vector_DriverActionSpec,
    allocator<vector_DriverActionSpec>,
    vector_vector_DriverActionSpec,
>;

#[cfg(feature = "unittests")]
pub type vector_vector_EdgeSpec___destroy_vector =
    vector___destroy_vector<vector_EdgeSpec, allocator<vector_EdgeSpec>, vector_vector_EdgeSpec>;

#[cfg(feature = "unittests")]
pub type vector_vector_SourceModuleSpec___destroy_vector = vector___destroy_vector<
    vector_SourceModuleSpec,
    allocator<vector_SourceModuleSpec>,
    vector_vector_SourceModuleSpec,
>;

#[cfg(feature = "unittests")]
pub type vector_vector_StmtSpec___destroy_vector =
    vector___destroy_vector<vector_StmtSpec, allocator<vector_StmtSpec>, vector_vector_StmtSpec>;

#[cfg(feature = "v8")]
pub type vector_vector_Part___destroy_vector =
    vector___destroy_vector<vector_Part, allocator<vector_Part>, vector_vector_Part>;

#[cfg(feature = "v8")]
pub type vector_vector_Node_ptr___destroy_vector =
    vector___destroy_vector<__Cr_vector_Node_ptr_6063a, allocator<__Cr_vector_Node_ptr_6063a>, vector_vector_Node_ptr>;

#[cfg(feature = "torque_base")]
pub type vector_vector_Declaration_ptr___destroy_vector =
    vector___destroy_vector<vector_Declaration_ptr, allocator<vector_Declaration_ptr>, vector_vector_Declaration_ptr>;

#[cfg(feature = "unittests")]
pub type vector_vector_FuzzBinopOp___destroy_vector =
    vector___destroy_vector<vector_FuzzBinopOp, allocator<vector_FuzzBinopOp>, vector_vector_FuzzBinopOp>;

#[cfg(feature = "v8")]
pub type vector_vector_ValueType___destroy_vector =
    vector___destroy_vector<vector_ValueType, allocator<vector_ValueType>, vector_vector_ValueType>;

#[cfg(feature = "unittests")]
pub type vector_vector_FieldType___destroy_vector =
    vector___destroy_vector<vector_FieldType, allocator<vector_FieldType>, vector_vector_FieldType>;

#[cfg(feature = "unittests")]
pub type vector_vector_Module___destroy_vector =
    vector___destroy_vector<vector_Module, allocator<vector_Module>, vector_vector_Module>;

#[cfg(feature = "unittests")]
pub type vector_vector_RecursionGroup___destroy_vector =
    vector___destroy_vector<vector_RecursionGroup, allocator<vector_RecursionGroup>, vector_vector_RecursionGroup>;

#[cfg(feature = "unittests")]
pub type vector_vector_SubType___destroy_vector =
    vector___destroy_vector<vector_SubType, allocator<vector_SubType>, vector_vector_SubType>;

#[cfg(feature = "unittests")]
pub type vector_vector_ValType___destroy_vector =
    vector___destroy_vector<vector_ValType, allocator<vector_ValType>, vector_vector_ValType>;

#[cfg(feature = "v8")]
pub type vector_weak_ptr_NativeModule___destroy_vector =
    vector___destroy_vector<weak_ptr<NativeModule>, allocator<weak_ptr<NativeModule>>, vector_weak_ptr_NativeModule>;

#[cfg(feature = "testing")]
pub type vector_Environment_ptr___destroy_vector =
    vector___destroy_vector<*mut Environment, allocator<*mut Environment>, vector_Environment_ptr>;

#[cfg(feature = "unittests")]
pub type vector_Matcher_i32_ref___destroy_vector =
    vector___destroy_vector<Matcher_i32_ref, allocator<Matcher_i32_ref>, vector_Matcher_i32_ref>;

#[cfg(feature = "unittests")]
pub type vector_b75c___destroy_vector = vector___destroy_vector<Matcher_f37d, allocator<Matcher_f37d>, vector_b75c>;

#[cfg(feature = "unittests")]
pub type vector_Matcher_string_ref___destroy_vector =
    vector___destroy_vector<Matcher_string_ref, allocator<Matcher_string_ref>, vector_Matcher_string_ref>;

#[cfg(feature = "unittests")]
pub type vector_Matcher_u8_ref___destroy_vector =
    vector___destroy_vector<Matcher<*const u8, u8>, allocator_Matcher_u8_ref, vector_Matcher_u8_ref>;

#[cfg(feature = "unittests")]
pub type vector_Matcher_u32_ref___destroy_vector =
    vector___destroy_vector<Matcher<*const u32, u32>, allocator_Matcher_u32_ref, vector_Matcher_u32_ref>;

#[cfg(feature = "unittests")]
pub type vector_Matcher_u16_ref___destroy_vector =
    vector___destroy_vector<Matcher<*const u16, u16>, allocator_Matcher_u16_ref, vector_Matcher_u16_ref>;

#[cfg(feature = "unittests")]
pub type vector_Matcher_TryAbortResult_ref___destroy_vector = vector___destroy_vector<
    Matcher_TryAbortResult_ref,
    allocator<Matcher_TryAbortResult_ref>,
    vector_Matcher_TryAbortResult_ref,
>;

#[cfg(feature = "unittests")]
pub type vector_Matcher_BasicBlock_ptr_ref___destroy_vector = vector___destroy_vector<
    Matcher<*const *mut BasicBlock, *mut BasicBlock>,
    allocator_Matcher_BasicBlock_ptr_ref,
    vector_Matcher_BasicBlock_ptr_ref,
>;

#[cfg(feature = "unittests")]
pub type vector_Matcher_Node_ptr___destroy_vector = vector___destroy_vector<
    Matcher<*mut crate::src::compiler::node::Node>,
    allocator<Matcher<*mut crate::src::compiler::node::Node>>,
    vector_Matcher_Node_ptr,
>;

#[cfg(feature = "unittests")]
pub type vector_Matcher_Node_ptr_ref___destroy_vector = vector___destroy_vector<
    Matcher<*const *mut crate::src::compiler::node::Node, *mut crate::src::compiler::node::Node>,
    allocator_Matcher_Node_ptr_ref,
    vector_Matcher_Node_ptr_ref,
>;

#[cfg(feature = "testing")]
pub type vector_TestEventListener_ptr___destroy_vector =
    vector___destroy_vector<*mut TestEventListener, allocator<*mut TestEventListener>, vector_TestEventListener_ptr>;

#[cfg(feature = "testing")]
pub type vector_TestInfo_ptr___destroy_vector =
    vector___destroy_vector<*mut TestInfo, allocator<*mut TestInfo>, vector_TestInfo_ptr>;

#[cfg(feature = "testing")]
pub type vector_TestPartResult___destroy_vector =
    vector___destroy_vector<TestPartResult, allocator<TestPartResult>, vector_TestPartResult>;

#[cfg(feature = "testing")]
pub type vector_TestProperty___destroy_vector =
    vector___destroy_vector<TestProperty, allocator<TestProperty>, vector_TestProperty>;

#[cfg(feature = "testing")]
pub type vector_TestSuite_ptr___destroy_vector =
    vector___destroy_vector<*mut TestSuite, allocator<*mut TestSuite>, vector_TestSuite_ptr>;

#[cfg(feature = "testing")]
pub type vector_ExpectationBase_ptr___destroy_vector =
    vector___destroy_vector<*mut ExpectationBase, allocator<*mut ExpectationBase>, vector_ExpectationBase_ptr>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo___destroy_vector_4cfcf = vector___destroy_vector<
    ParameterizedTestSuiteInfo_InstantiationInfo<RandomNumberGeneratorTest, i32>,
    __Cr_allocator_InstantiationInfo_1058b,
    __Cr_vector_InstantiationInfo_06767,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo___destroy_vector_65aa2 = vector___destroy_vector<
    ParameterizedTestSuiteInfo_InstantiationInfo<BytecodeVerifierForbiddenRuntimeFunctionTest, Runtime_FunctionId>,
    __Cr_allocator_InstantiationInfo_f7089,
    __Cr_vector_InstantiationInfo_2b4a6,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo___destroy_vector_47048 = vector___destroy_vector<
    ParameterizedTestSuiteInfo_InstantiationInfo<ExperimentalFlagImplicationTest, FlagAndName>,
    __Cr_allocator_InstantiationInfo_c6a93,
    __Cr_vector_InstantiationInfo_a41f9,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo___destroy_vector_6c7d0 = vector___destroy_vector<
    ParameterizedTestSuiteInfo_InstantiationInfo<MicrotaskQueueTest, MicrotaskQueueTestConfig>,
    __Cr_allocator_InstantiationInfo_4c001,
    __Cr_vector_InstantiationInfo_d67e4,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo___destroy_vector_e015c = vector___destroy_vector<
    ParameterizedTestSuiteInfo_InstantiationInfo<SlotConstraintTest, tuple_ParameterType_i32>,
    __Cr_allocator_InstantiationInfo_d342d,
    __Cr_vector_InstantiationInfo_b67d2,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo___destroy_vector_82de9 = vector___destroy_vector<
    ParameterizedTestSuiteInfo_InstantiationInfo<CommonSharedOperatorTest, SharedOperator>,
    __Cr_allocator_InstantiationInfo_a0773,
    __Cr_vector_InstantiationInfo_4b573,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo___destroy_vector_4f50d = vector___destroy_vector<
    ParameterizedTestSuiteInfo_InstantiationInfo<
        JSSharedOperatorTest,
        crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    >,
    __Cr_allocator_InstantiationInfo_4d724,
    __Cr_vector_InstantiationInfo_1af52,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo___destroy_vector_07ad2 = vector___destroy_vector<
    ParameterizedTestSuiteInfo_InstantiationInfo<MachineLoadOperatorTest, tuple_ce01>,
    __Cr_allocator_InstantiationInfo_77d43,
    __Cr_vector_InstantiationInfo_e5cb6,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo___destroy_vector_bc0bc = vector___destroy_vector<
    ParameterizedTestSuiteInfo_InstantiationInfo<MachineStoreOperatorTest, tuple_d5eb>,
    __Cr_allocator_InstantiationInfo_4a470,
    __Cr_vector_InstantiationInfo_2b0ea,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo___destroy_vector_628d4 = vector___destroy_vector<
    ParameterizedTestSuiteInfo_InstantiationInfo<SimplifiedElementAccessOperatorTest, ElementAccess>,
    __Cr_allocator_InstantiationInfo_d04da,
    __Cr_vector_InstantiationInfo_acc69,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo___destroy_vector_d368e = vector___destroy_vector<
    ParameterizedTestSuiteInfo_InstantiationInfo<SimplifiedPureOperatorTest, PureOperator>,
    __Cr_allocator_InstantiationInfo_4c1fc,
    __Cr_vector_InstantiationInfo_5f785,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo___destroy_vector_eaa6c = vector___destroy_vector<
    ParameterizedTestSuiteInfo_InstantiationInfo<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>,
    __Cr_allocator_InstantiationInfo_c19dc,
    __Cr_vector_InstantiationInfo_33fba,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo___destroy_vector_ac62a = vector___destroy_vector<
    ParameterizedTestSuiteInfo_InstantiationInfo<LoopUnrollingAnalyzerPartialUnrollTest, BoundedPartialLoop>,
    __Cr_allocator_InstantiationInfo_c462e,
    __Cr_vector_InstantiationInfo_3eaa0,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo___destroy_vector_3ee1e = vector___destroy_vector<
    ParameterizedTestSuiteInfo_InstantiationInfo<TurboshaftInstructionSelectorTestWithParam_MachineType, MachineType>,
    __Cr_allocator_InstantiationInfo_c37ff,
    __Cr_vector_InstantiationInfo_d3dec,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo___destroy_vector_15a1d = vector___destroy_vector<
    ParameterizedTestSuiteInfo_InstantiationInfo<
        TurboshaftInstructionSelectorChangeUint32ToUint64Test,
        BinaryOperation,
    >,
    __Cr_allocator_InstantiationInfo_b4e96,
    __Cr_vector_InstantiationInfo_e5cd0,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo___destroy_vector_ad2ed = vector___destroy_vector<
    ParameterizedTestSuiteInfo_InstantiationInfo<
        TurboshaftInstructionSelectorChangeInt32ToInt64Test,
        LoadWithToInt64Extension,
    >,
    __Cr_allocator_InstantiationInfo_1c79e,
    __Cr_vector_InstantiationInfo_ef03f,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo___destroy_vector_baac1 = vector___destroy_vector<
    ParameterizedTestSuiteInfo_InstantiationInfo<
        TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test,
        MachInst2,
    >,
    __Cr_allocator_InstantiationInfo_57bc6,
    __Cr_vector_InstantiationInfo_b108a,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo___destroy_vector_844ba = vector___destroy_vector<
    ParameterizedTestSuiteInfo_InstantiationInfo<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess>,
    __Cr_allocator_InstantiationInfo_6feea,
    __Cr_vector_InstantiationInfo_ebbf8,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo___destroy_vector_e3d09 = vector___destroy_vector<
    ParameterizedTestSuiteInfo_InstantiationInfo<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128>,
    __Cr_allocator_InstantiationInfo_8782a,
    __Cr_vector_InstantiationInfo_2cd90,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo___destroy_vector_125c0 = vector___destroy_vector<
    ParameterizedTestSuiteInfo_InstantiationInfo<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle>,
    __Cr_allocator_InstantiationInfo_e7b66,
    __Cr_vector_InstantiationInfo_de23d,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo___destroy_vector_6f9e8 = vector___destroy_vector<
    ParameterizedTestSuiteInfo_InstantiationInfo<TurboshaftInstructionSelectorBranchIfOverflowTest, OverflowBinopOp>,
    __Cr_allocator_InstantiationInfo_272bc,
    __Cr_vector_InstantiationInfo_e0883,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo___destroy_vector_39d31 = vector___destroy_vector<
    ParameterizedTestSuiteInfo_InstantiationInfo<
        TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
        ShuffleWithZeroInput,
    >,
    __Cr_allocator_InstantiationInfo_c0681,
    __Cr_vector_InstantiationInfo_7b186,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo___destroy_vector_5b0f4 = vector___destroy_vector<
    ParameterizedTestSuiteInfo_InstantiationInfo<
        TurboshaftInstructionSelectorSIMDSwizzleConstantTest,
        SwizzleConstants,
    >,
    __Cr_allocator_InstantiationInfo_2ca35,
    __Cr_vector_InstantiationInfo_21249,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo___destroy_vector_1b33a = vector___destroy_vector<
    ParameterizedTestSuiteInfo_InstantiationInfo<BytecodeGeneratorTest, path>,
    __Cr_allocator_InstantiationInfo_b09ba,
    __Cr_vector_InstantiationInfo_c3a47,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo___destroy_vector_b4ebe = vector___destroy_vector<
    ParameterizedTestSuiteInfo_InstantiationInfo<SourcePositionTest, tuple_i32_TestCaseData>,
    __Cr_allocator_InstantiationInfo_2600a,
    __Cr_vector_InstantiationInfo_203c9,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo___destroy_vector_8875e = vector___destroy_vector<
    ParameterizedTestSuiteInfo_InstantiationInfo<FunctionBodyDecoderTestAtomicInvalid, tuple_ValueType_bool_SharedFlag>,
    __Cr_allocator_InstantiationInfo_ccda7,
    __Cr_vector_InstantiationInfo_c1ac5,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo___destroy_vector_3a582 = vector___destroy_vector<
    ParameterizedTestSuiteInfo_InstantiationInfo<
        FunctionBodyDecoderTestAtomicInvalidPacked,
        tuple_ValueType_SharedFlag,
    >,
    __Cr_allocator_InstantiationInfo_9bea0,
    __Cr_vector_InstantiationInfo_37b30,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo___destroy_vector_1d418 = vector___destroy_vector<
    ParameterizedTestSuiteInfo_InstantiationInfo<
        FunctionBodyDecoderTestAtomicRMWInvalid,
        tuple_ValueType_bool_SharedFlag,
    >,
    __Cr_allocator_InstantiationInfo_4cebd,
    __Cr_vector_InstantiationInfo_b30df,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo___destroy_vector_3367c = vector___destroy_vector<
    ParameterizedTestSuiteInfo_InstantiationInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>,
    __Cr_allocator_InstantiationInfo_6e622,
    __Cr_vector_InstantiationInfo_a039b,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo___destroy_vector_e5322 = vector___destroy_vector<
    ParameterizedTestSuiteInfo_InstantiationInfo<FunctionBodyDecoderTestTable64, AddressType>,
    __Cr_allocator_InstantiationInfo_60d85,
    __Cr_vector_InstantiationInfo_4b6df,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo___destroy_vector_1afa7 = vector___destroy_vector<
    ParameterizedTestSuiteInfo_InstantiationInfo<ParameterizedMemoryProtectionTestWithSignalHandling, tuple_bool_bool>,
    __Cr_allocator_InstantiationInfo_e6f6c,
    __Cr_vector_InstantiationInfo_ea705,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo___destroy_vector_f421e = vector___destroy_vector<
    ParameterizedTestSuiteInfo_InstantiationInfo<TrapHandlerTest, TrapHandlerStyle>,
    __Cr_allocator_InstantiationInfo_4e9d8,
    __Cr_vector_InstantiationInfo_c3b28,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_InstantiationInfo___destroy_vector_a7f80 = vector___destroy_vector<
    ParameterizedTestSuiteInfo_InstantiationInfo<WasmUseCounterTest, CompileType>,
    __Cr_allocator_InstantiationInfo_43040,
    __Cr_vector_InstantiationInfo_8e5fa,
>;

#[cfg(feature = "testing")]
pub type vector_4200___destroy_vector = vector___destroy_vector<
    *mut ParameterizedTestSuiteInfoBase,
    allocator<*mut ParameterizedTestSuiteInfoBase>,
    vector_4200,
>;

#[cfg(feature = "testing")]
pub type vector_TraceInfo___destroy_vector = vector___destroy_vector<TraceInfo, allocator<TraceInfo>, vector_TraceInfo>;

pub type vector_usize_ptr___destroy_vector =
    vector___destroy_vector<*mut usize, allocator<*mut usize>, vector_usize_ptr>;

#[cfg(feature = "v8")]
pub type vector_usize_StrongRootAllocator_usize___destroy_vector =
    vector___destroy_vector<usize, StrongRootAllocator_usize, __Cr_vector_e8887<usize, StrongRootAllocator_usize>>;

#[cfg(feature = "unittests")]
pub type vector_DriverActionSpec___destroy_vector =
    vector___destroy_vector<DriverActionSpec, allocator<DriverActionSpec>, vector_DriverActionSpec>;

#[cfg(feature = "unittests")]
pub type vector_EdgeSpec___destroy_vector = vector___destroy_vector<EdgeSpec, allocator<EdgeSpec>, vector_EdgeSpec>;

#[cfg(feature = "unittests")]
pub type vector_ModuleGraphSpec___destroy_vector =
    vector___destroy_vector<ModuleGraphSpec, allocator<ModuleGraphSpec>, vector_ModuleGraphSpec>;

#[cfg(feature = "unittests")]
pub type vector_SourceModuleSpec___destroy_vector =
    vector___destroy_vector<SourceModuleSpec, allocator<SourceModuleSpec>, vector_SourceModuleSpec>;

#[cfg(feature = "unittests")]
pub type vector_StmtSpec___destroy_vector = vector___destroy_vector<StmtSpec, allocator<StmtSpec>, vector_StmtSpec>;

#[cfg(feature = "unittests")]
pub type vector_ThenExportSpec___destroy_vector =
    vector___destroy_vector<ThenExportSpec, allocator<ThenExportSpec>, vector_ThenExportSpec>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Allocation___destroy_vector_02b5c = vector___destroy_vector<
    AllocationProfile_Allocation,
    allocator<AllocationProfile_Allocation>,
    __Cr_vector_Allocation_53012,
>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Node_ptr___destroy_vector_42e7e = vector___destroy_vector<
    *mut AllocationProfile_Node,
    allocator<*mut AllocationProfile_Node>,
    __Cr_vector_Node_ptr_71f02,
>;

#[cfg(feature = "v8")]
pub type vector_Sample___destroy_vector =
    vector___destroy_vector<AllocationProfile_Sample, allocator<AllocationProfile_Sample>, vector_Sample>;

#[cfg(feature = "shell")]
pub type vector_BundlePart___destroy_vector =
    vector___destroy_vector<BundlePart, allocator<BundlePart>, vector_BundlePart>;

#[cfg(feature = "v8")]
pub type vector_CompiledWasmModule___destroy_vector =
    vector___destroy_vector<CompiledWasmModule, allocator<CompiledWasmModule>, vector_CompiledWasmModule>;

#[cfg(feature = "v8")]
pub type vector_CpuProfileDeoptFrame___destroy_vector =
    vector___destroy_vector<CpuProfileDeoptFrame, allocator<CpuProfileDeoptFrame>, vector_CpuProfileDeoptFrame>;

#[cfg(feature = "v8")]
pub type vector_CpuProfileDeoptInfo___destroy_vector =
    vector___destroy_vector<CpuProfileDeoptInfo, allocator<CpuProfileDeoptInfo>, vector_CpuProfileDeoptInfo>;

#[cfg(feature = "v8")]
pub type vector_LineTick___destroy_vector =
    vector___destroy_vector<CpuProfileNode_LineTick, allocator<CpuProfileNode_LineTick>, vector_LineTick>;

#[cfg(feature = "v8")]
pub type vector_Global_ArrayBuffer___destroy_vector =
    vector___destroy_vector<Global<ArrayBuffer>, allocator<Global<ArrayBuffer>>, vector_Global_ArrayBuffer>;

#[cfg(feature = "testing")]
pub type vector_Global_Context___destroy_vector =
    vector___destroy_vector<Global<Context>, allocator<Global<Context>>, vector_Global_Context>;

#[cfg(feature = "unittests")]
pub type vector_Global_Function___destroy_vector =
    vector___destroy_vector<Global<Function>, allocator<Global<Function>>, vector_Global_Function>;

#[cfg(feature = "unittests")]
pub type vector_Global_Module___destroy_vector =
    vector___destroy_vector<Global<Module>, allocator<Global<Module>>, vector_Global_Module>;

#[cfg(feature = "v8")]
pub type vector_Global_Object___destroy_vector =
    vector___destroy_vector<Global<Object>, allocator<Global<Object>>, vector_Global_Object>;

#[cfg(feature = "shell")]
pub type vector_Global_SharedArrayBuffer___destroy_vector = vector___destroy_vector<
    Global<SharedArrayBuffer>,
    allocator<Global<SharedArrayBuffer>>,
    vector_Global_SharedArrayBuffer,
>;

#[cfg(feature = "v8")]
pub type vector_Global_String____destroy_vector =
    vector___destroy_vector<Global<String_>, allocator<Global<String_>>, vector_Global_String_>;

#[cfg(feature = "shell")]
pub type vector_Global_WasmModuleObject___destroy_vector = vector___destroy_vector<
    Global<WasmModuleObject>,
    allocator<Global<WasmModuleObject>>,
    vector_Global_WasmModuleObject,
>;

#[cfg(feature = "v8")]
pub type vector_Global_Script___destroy_vector =
    vector___destroy_vector<Global<Script>, allocator<Global<Script>>, vector_Global_Script>;

#[cfg(feature = "v8")]
pub type vector_HeapStatsUpdate___destroy_vector =
    vector___destroy_vector<HeapStatsUpdate, allocator<HeapStatsUpdate>, vector_HeapStatsUpdate>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_Isolate_ptr___destroy_vector_1de19 = vector___destroy_vector<
    *mut crate::include::v8_isolate::Isolate,
    allocator<*mut crate::include::v8_isolate::Isolate>,
    __Cr_vector_Isolate_ptr_94e11,
>;

#[cfg(feature = "v8")]
pub type vector_line_info_t___destroy_vector =
    vector___destroy_vector<JitCodeEvent_line_info_t, allocator<JitCodeEvent_line_info_t>, vector_line_info_t>;

#[cfg(feature = "unittests")]
pub type vector_Local_String____destroy_vector =
    vector___destroy_vector<Local<String_>, allocator<Local<String_>>, vector_Local_String_>;

#[cfg(feature = "v8")]
pub type vector_Local_Value___destroy_vector = vector___destroy_vector<
    Local<crate::include::v8_value::Value>,
    allocator<Local<crate::include::v8_value::Value>>,
    vector_Local_Value,
>;

#[cfg(feature = "v8")]
pub type vector_MemoryRange___destroy_vector =
    vector___destroy_vector<MemoryRange, allocator<MemoryRange>, vector_MemoryRange>;

#[cfg(feature = "shell")]
pub type vector_Realm___destroy_vector = vector___destroy_vector<Realm, allocator<Realm>, vector_Realm>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Chunk___destroy_vector_b5a7d = vector___destroy_vector<
    ScriptCompiler_FlexibleExternalSourceStream_Chunk,
    allocator<ScriptCompiler_FlexibleExternalSourceStream_Chunk>,
    __Cr_vector_Chunk_9d677,
>;

#[cfg(feature = "cctest")]
pub type vector_ScriptData___destroy_vector =
    vector___destroy_vector<StackTrace_ScriptData, allocator<StackTrace_ScriptData>, vector_ScriptData>;

#[cfg(feature = "cctest")]
pub type vector_ScriptIdAndContext___destroy_vector = vector___destroy_vector<
    StackTrace_ScriptIdAndContext,
    allocator<StackTrace_ScriptIdAndContext>,
    vector_ScriptIdAndContext,
>;

#[cfg(feature = "v8")]
pub type vector_StartupData___destroy_vector =
    vector___destroy_vector<StartupData, allocator<StartupData>, vector_StartupData>;

#[cfg(feature = "unittests")]
pub type vector_TracedReference_Object___destroy_vector =
    vector___destroy_vector<TracedReference<Object>, allocator<TracedReference<Object>>, vector_TracedReference_Object>;

pub type vector_AddressRegion___destroy_vector =
    vector___destroy_vector<AddressRegion, allocator<AddressRegion>, vector_AddressRegion>;

#[cfg(feature = "v8")]
pub type vector_1b58___destroy_vector =
    vector___destroy_vector<DiscriminatedUnion_f0d8, allocator<DiscriminatedUnion_f0d8>, vector_1b58>;

pub type vector_Flags___destroy_vector = vector___destroy_vector<Flags<i32>, allocator<Flags<i32>>, vector_Flags>;

pub type vector_MemoryRegion___destroy_vector =
    vector___destroy_vector<MemoryRegion, allocator<MemoryRegion>, vector_MemoryRegion>;

pub type vector_SharedLibraryAddress___destroy_vector =
    vector___destroy_vector<OS_SharedLibraryAddress, allocator<OS_SharedLibraryAddress>, vector_SharedLibraryAddress>;

#[cfg(feature = "v8")]
pub type vector_SmallVector_OpIndex_2___destroy_vector = vector___destroy_vector<
    base_SmallVector_fb147<OpIndex, 2>,
    allocator_SmallVector_OpIndex_2,
    vector_SmallVector_OpIndex_2,
>;

#[cfg(feature = "v8")]
pub type vector_JSDispatchHandle___destroy_vector = vector___destroy_vector<
    StrongAlias<JSDispatchHandleAliasTag, u32>,
    allocator_JSDispatchHandle,
    vector_JSDispatchHandle,
>;

#[cfg(feature = "unittests")]
pub type vector_SharedFlag___destroy_vector =
    vector___destroy_vector<StrongAlias<SharedFlagTag, bool>, allocator_SharedFlag, vector_SharedFlag>;

pub type vector_ThreadId___destroy_vector = vector___destroy_vector<ThreadId, allocator<ThreadId>, vector_ThreadId>;

#[cfg(feature = "v8")]
pub type vector_UniqueArray_i8___destroy_vector =
    vector___destroy_vector<UniqueArray<i8>, allocator<UniqueArray<i8>>, vector_UniqueArray_i8>;

#[cfg(feature = "v8")]
pub type vector_Vector_const_i8___destroy_vector =
    vector___destroy_vector<base_Vector_d161b<i8>, allocator<base_Vector_d161b<i8>>, vector_Vector_const_i8>;

#[cfg(feature = "unittests")]
pub type vector_TestClass1___destroy_vector =
    vector___destroy_vector<TestClass1, allocator<TestClass1>, vector_TestClass1>;

#[cfg(feature = "v8")]
pub type __Cr_vector_BreakLocation___destroy_vector_57482 =
    vector___destroy_vector<BreakLocation, allocator<BreakLocation>, __Cr_vector_BreakLocation_10815>;

#[cfg(feature = "unittests")]
pub type vector_Location___destroy_vector = vector___destroy_vector<Location, allocator<Location>, vector_Location>;

#[cfg(feature = "v8")]
pub type vector_DebugSymbols___destroy_vector =
    vector___destroy_vector<WasmScript_DebugSymbols, allocator<WasmScript_DebugSymbols>, vector_DebugSymbols>;

#[cfg(feature = "debug_helper")]
pub type vector_ObjectProperty_ptr___destroy_vector =
    vector___destroy_vector<*mut ObjectProperty, allocator<*mut ObjectProperty>, vector_ObjectProperty_ptr>;

#[cfg(feature = "debug_helper")]
pub type vector_StructProperty_ptr___destroy_vector =
    vector___destroy_vector<*mut StructProperty, allocator<*mut StructProperty>, vector_StructProperty_ptr>;

#[cfg(feature = "unittests")]
pub type vector_ObjectRequest___destroy_vector = vector___destroy_vector<
    InnerPointerResolutionTest_ObjectRequest,
    allocator<InnerPointerResolutionTest_ObjectRequest>,
    vector_ObjectRequest,
>;

#[cfg(feature = "v8")]
pub type vector_ParallelItem_ptr___destroy_vector =
    vector___destroy_vector<*mut ParallelItem, allocator<*mut ParallelItem>, vector_ParallelItem_ptr>;

#[cfg(feature = "v8")]
pub type vector_Part___destroy_vector = vector___destroy_vector<Part, allocator<Part>, vector_Part>;

#[cfg(feature = "v8")]
pub type vector_PatternData___destroy_vector =
    vector___destroy_vector<PatternData, allocator<PatternData>, vector_PatternData>;

#[cfg(feature = "v8")]
pub type vector_PatternItem___destroy_vector =
    vector___destroy_vector<PatternItem, allocator<PatternItem>, vector_PatternItem>;

#[cfg(feature = "v8")]
pub type vector_PatternMap___destroy_vector =
    vector___destroy_vector<PatternMap, allocator<PatternMap>, vector_PatternMap>;

#[cfg(feature = "v8")]
pub type vector_SharedFunctionInfoAndCount___destroy_vector = vector___destroy_vector<
    SharedFunctionInfoAndCount,
    allocator<SharedFunctionInfoAndCount>,
    vector_SharedFunctionInfoAndCount,
>;

#[cfg(feature = "unittests")]
pub type vector_SnapshotScopeId___destroy_vector =
    vector___destroy_vector<SnapshotScopeId, allocator<SnapshotScopeId>, vector_SnapshotScopeId>;

#[cfg(feature = "unittests")]
pub type vector_SnapshotSourceScopeData_ptr___destroy_vector = vector___destroy_vector<
    *mut SnapshotSourceScopeData,
    allocator<*mut SnapshotSourceScopeData>,
    vector_SnapshotSourceScopeData_ptr,
>;

#[cfg(feature = "unittests")]
pub type vector_SnapshotSourceScopeData___destroy_vector = vector___destroy_vector<
    SnapshotSourceScopeData,
    allocator<SnapshotSourceScopeData>,
    vector_SnapshotSourceScopeData,
>;

#[cfg(feature = "unittests")]
pub type vector_TracedReferenceWrapper_ptr___destroy_vector = vector___destroy_vector<
    *mut TracedReferenceWrapper,
    allocator<*mut TracedReferenceWrapper>,
    vector_TracedReferenceWrapper_ptr,
>;

#[cfg(feature = "unittests")]
pub type vector_VariableDefinition___destroy_vector =
    vector___destroy_vector<VariableDefinition, allocator<VariableDefinition>, vector_VariableDefinition>;

#[cfg(feature = "v8")]
pub type vector_AllocationObserverCounter___destroy_vector = vector___destroy_vector<
    AllocationCounter_AllocationObserverCounter,
    allocator<AllocationCounter_AllocationObserverCounter>,
    vector_AllocationObserverCounter,
>;

#[cfg(feature = "v8")]
pub type vector_AllocationTraceNode_ptr___destroy_vector = vector___destroy_vector<
    *mut AllocationTraceNode,
    allocator<*mut AllocationTraceNode>,
    vector_AllocationTraceNode_ptr,
>;

#[cfg(feature = "v8")]
pub type vector_FunctionInfo_ptr___destroy_vector = vector___destroy_vector<
    *mut AllocationTracker_FunctionInfo,
    allocator<*mut AllocationTracker_FunctionInfo>,
    vector_FunctionInfo_ptr,
>;

#[cfg(feature = "v8")]
pub type vector_NewCompiledDataForCachedSfi___destroy_vector = vector___destroy_vector<
    BackgroundMergeTask_NewCompiledDataForCachedSfi,
    allocator<BackgroundMergeTask_NewCompiledDataForCachedSfi>,
    vector_NewCompiledDataForCachedSfi,
>;

#[cfg(feature = "v8")]
pub type __Cr_vector_BreakLocation___destroy_vector_53732 = vector___destroy_vector<
    crate::src::debug::debug::BreakLocation,
    allocator<crate::src::debug::debug::BreakLocation>,
    __Cr_vector_BreakLocation_dc3ae,
>;

#[cfg(feature = "v8")]
pub type vector_BuiltinDensitySlot___destroy_vector = vector___destroy_vector<
    BuiltinsSorter_BuiltinDensitySlot,
    allocator<BuiltinsSorter_BuiltinDensitySlot>,
    vector_BuiltinDensitySlot,
>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Chunk___destroy_vector_54500 =
    vector___destroy_vector<ChunkedStream_Chunk<u8>, allocator<ChunkedStream_Chunk<u8>>, __Cr_vector_Chunk_a85c2>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Chunk___destroy_vector_e5ea6 =
    vector___destroy_vector<ChunkedStream_Chunk<u16>, allocator<ChunkedStream_Chunk<u16>>, __Cr_vector_Chunk_72ce0>;

#[cfg(feature = "v8")]
pub type vector_Cluster_ptr___destroy_vector =
    vector___destroy_vector<*mut Cluster, allocator<*mut Cluster>, vector_Cluster_ptr>;

#[cfg(feature = "v8")]
pub type vector_CodeCommentEntry___destroy_vector =
    vector___destroy_vector<CodeCommentEntry, allocator<CodeCommentEntry>, vector_CodeCommentEntry>;

#[cfg(feature = "v8")]
pub type vector_CodeEntry_ptr___destroy_vector =
    vector___destroy_vector<*mut CodeEntry, allocator<*mut CodeEntry>, vector_CodeEntry_ptr>;

#[cfg(feature = "v8")]
pub type ProfileStackTrace___destroy_vector =
    vector___destroy_vector<CodeEntryAndPosition, allocator<CodeEntryAndPosition>, ProfileStackTrace>;

#[cfg(feature = "tests")]
pub type __Cr_vector_Chunk___destroy_vector_c9e0d =
    vector___destroy_vector<Collector_Chunk<i8>, allocator<Collector_Chunk<i8>>, __Cr_vector_Chunk_8ef84>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_Chunk___destroy_vector_baf83 =
    vector___destroy_vector<Collector_Chunk<i32>, allocator<Collector_Chunk<i32>>, __Cr_vector_Chunk_1a7d1>;

#[cfg(feature = "v8")]
pub type vector_ContextWorklistPair___destroy_vector =
    vector___destroy_vector<ContextWorklistPair, allocator<ContextWorklistPair>, vector_ContextWorklistPair>;

#[cfg(feature = "v8")]
pub type vector_CoverageBlock___destroy_vector =
    vector___destroy_vector<CoverageBlock, allocator<CoverageBlock>, vector_CoverageBlock>;

#[cfg(feature = "v8")]
pub type vector_CoverageFunction___destroy_vector =
    vector___destroy_vector<CoverageFunction, allocator<CoverageFunction>, vector_CoverageFunction>;

#[cfg(feature = "v8")]
pub type vector_CoverageScript___destroy_vector =
    vector___destroy_vector<CoverageScript, allocator<CoverageScript>, vector_CoverageScript>;

#[cfg(feature = "v8")]
pub type vector_ContextChainElement___destroy_vector = vector___destroy_vector<
    DebugEvaluate_ContextBuilder_ContextChainElement,
    allocator<DebugEvaluate_ContextBuilder_ContextChainElement>,
    vector_ContextChainElement,
>;

#[cfg(feature = "v8")]
pub type DeferredFinalizationJobDataList___destroy_vector = vector___destroy_vector<
    DeferredFinalizationJobData,
    allocator<DeferredFinalizationJobData>,
    DeferredFinalizationJobDataList,
>;

#[cfg(feature = "v8")]
pub type vector_DeoptimizationLiteral___destroy_vector =
    vector___destroy_vector<DeoptimizationLiteral, allocator<DeoptimizationLiteral>, vector_DeoptimizationLiteral>;

#[cfg(feature = "v8")]
pub type vector_ValueToMaterialize___destroy_vector = vector___destroy_vector<
    Deoptimizer_ValueToMaterialize,
    allocator<Deoptimizer_ValueToMaterialize>,
    vector_ValueToMaterialize,
>;

#[cfg(feature = "v8")]
pub type __Cr_vector_UnresolvedForwardRef___destroy_vector_533c1 = vector___destroy_vector<
    Deserializer_UnresolvedForwardRef<Isolate>,
    allocator<Deserializer_UnresolvedForwardRef<Isolate>>,
    __Cr_vector_UnresolvedForwardRef_42873,
>;

#[cfg(feature = "v8")]
pub type __Cr_vector_UnresolvedForwardRef___destroy_vector_7a1dc = vector___destroy_vector<
    Deserializer_UnresolvedForwardRef<LocalIsolate>,
    allocator<Deserializer_UnresolvedForwardRef<LocalIsolate>>,
    __Cr_vector_UnresolvedForwardRef_b43bc,
>;

#[cfg(feature = "v8")]
pub type vector_aad0___destroy_vector = vector___destroy_vector<
    DirectHandleUnchecked<AccessorInfo>,
    allocator<DirectHandleUnchecked<AccessorInfo>>,
    vector_aad0,
>;

#[cfg(feature = "v8")]
pub type vector_e381___destroy_vector = vector___destroy_vector<
    DirectHandleUnchecked<AccessorPair>,
    allocator<DirectHandleUnchecked<AccessorPair>>,
    vector_e381,
>;

#[cfg(feature = "v8")]
pub type vector_DirectHandleUnchecked_BigInt___destroy_vector = vector___destroy_vector<
    DirectHandleUnchecked<BigInt>,
    allocator<DirectHandleUnchecked<BigInt>>,
    vector_DirectHandleUnchecked_BigInt,
>;

#[cfg(feature = "v8")]
pub type vector_9219___destroy_vector = vector___destroy_vector<
    DirectHandleUnchecked<ExposedTrustedObject>,
    allocator<DirectHandleUnchecked<ExposedTrustedObject>>,
    vector_9219,
>;

#[cfg(feature = "v8")]
pub type vector_1635___destroy_vector = vector___destroy_vector<
    DirectHandleUnchecked<FeedbackCell>,
    allocator<DirectHandleUnchecked<FeedbackCell>>,
    vector_1635,
>;

#[cfg(feature = "v8")]
pub type vector_f1e7___destroy_vector = vector___destroy_vector<
    DirectHandleUnchecked<FeedbackVector>,
    allocator<DirectHandleUnchecked<FeedbackVector>>,
    vector_f1e7,
>;

#[cfg(feature = "v8")]
pub type vector_702f___destroy_vector = vector___destroy_vector<
    DirectHandleUnchecked<FunctionTemplateInfo>,
    allocator<DirectHandleUnchecked<FunctionTemplateInfo>>,
    vector_702f,
>;

#[cfg(feature = "unittests")]
pub type vector_DirectHandleUnchecked_HeapNumber___destroy_vector = vector___destroy_vector<
    DirectHandleUnchecked<HeapNumber>,
    allocator<DirectHandleUnchecked<HeapNumber>>,
    vector_DirectHandleUnchecked_HeapNumber,
>;

#[cfg(feature = "v8")]
pub type vector_DirectHandleUnchecked_HeapObject___destroy_vector = vector___destroy_vector<
    DirectHandleUnchecked<HeapObject>,
    allocator<DirectHandleUnchecked<HeapObject>>,
    vector_DirectHandleUnchecked_HeapObject,
>;

#[cfg(feature = "v8")]
pub type vector_c4f8___destroy_vector = vector___destroy_vector<
    DirectHandleUnchecked<InstructionStream>,
    allocator<DirectHandleUnchecked<InstructionStream>>,
    vector_c4f8,
>;

#[cfg(feature = "v8")]
pub type vector_550e___destroy_vector = vector___destroy_vector<
    DirectHandleUnchecked<InterceptorInfo>,
    allocator<DirectHandleUnchecked<InterceptorInfo>>,
    vector_550e,
>;

#[cfg(feature = "v8")]
pub type vector_6a31___destroy_vector = vector___destroy_vector<
    DirectHandleUnchecked<InternalizedString>,
    allocator<DirectHandleUnchecked<InternalizedString>>,
    vector_6a31,
>;

#[cfg(feature = "tests")]
pub type vector_DirectHandleUnchecked_JSFunction___destroy_vector = vector___destroy_vector<
    DirectHandleUnchecked<JSFunction>,
    allocator<DirectHandleUnchecked<JSFunction>>,
    vector_DirectHandleUnchecked_JSFunction,
>;

#[cfg(feature = "v8")]
pub type vector_d3c3___destroy_vector = vector___destroy_vector<
    DirectHandleUnchecked<JSMessageObject>,
    allocator<DirectHandleUnchecked<JSMessageObject>>,
    vector_d3c3,
>;

#[cfg(feature = "unittests")]
pub type vector_DirectHandleUnchecked_JSObject___destroy_vector = vector___destroy_vector<
    DirectHandleUnchecked<JSObject>,
    allocator<DirectHandleUnchecked<JSObject>>,
    vector_DirectHandleUnchecked_JSObject,
>;

#[cfg(feature = "v8")]
pub type vector_DirectHandleUnchecked_JSPromise___destroy_vector = vector___destroy_vector<
    DirectHandleUnchecked<JSPromise>,
    allocator<DirectHandleUnchecked<JSPromise>>,
    vector_DirectHandleUnchecked_JSPromise,
>;

#[cfg(feature = "v8")]
pub type vector_DirectHandleUnchecked_JSReceiver___destroy_vector = vector___destroy_vector<
    DirectHandleUnchecked<JSReceiver>,
    allocator<DirectHandleUnchecked<JSReceiver>>,
    vector_DirectHandleUnchecked_JSReceiver,
>;

#[cfg(feature = "v8")]
pub type vector_DirectHandleUnchecked_Map___destroy_vector = vector___destroy_vector<
    DirectHandleUnchecked<Map>,
    allocator<DirectHandleUnchecked<Map>>,
    vector_DirectHandleUnchecked_Map,
>;

#[cfg(feature = "v8")]
pub type vector_DirectHandleUnchecked_Object___destroy_vector = vector___destroy_vector<
    DirectHandleUnchecked<crate::src::objects::objects::Object>,
    allocator<DirectHandleUnchecked<crate::src::objects::objects::Object>>,
    vector_DirectHandleUnchecked_Object,
>;

#[cfg(feature = "v8")]
pub type vector_DirectHandleUnchecked_Script___destroy_vector = vector___destroy_vector<
    DirectHandleUnchecked<crate::src::objects::script::Script>,
    allocator<DirectHandleUnchecked<crate::src::objects::script::Script>>,
    vector_DirectHandleUnchecked_Script,
>;

#[cfg(feature = "v8")]
pub type vector_bd4b___destroy_vector = vector___destroy_vector<
    DirectHandleUnchecked<SourceTextModule>,
    allocator<DirectHandleUnchecked<SourceTextModule>>,
    vector_bd4b,
>;

#[cfg(feature = "v8")]
pub type vector_DirectHandleUnchecked_String____destroy_vector = vector___destroy_vector<
    DirectHandleUnchecked<crate::src::objects::string::String_>,
    allocator<DirectHandleUnchecked<crate::src::objects::string::String_>>,
    vector_DirectHandleUnchecked_String_,
>;

#[cfg(feature = "v8")]
pub type vector_7536___destroy_vector = vector___destroy_vector<
    DirectHandleUnchecked<crate::src::wasm::wasm_objects::WasmModuleObject>,
    allocator<DirectHandleUnchecked<crate::src::wasm::wasm_objects::WasmModuleObject>>,
    vector_7536,
>;

#[cfg(feature = "v8")]
pub type vector_0769___destroy_vector = vector___destroy_vector<
    DirectHandleUnchecked<WasmTagObject>,
    allocator<DirectHandleUnchecked<WasmTagObject>>,
    vector_0769,
>;

#[cfg(feature = "v8")]
pub type vector_BuiltinLookupEntry___destroy_vector = vector___destroy_vector<
    EmbeddedData_BuiltinLookupEntry,
    allocator<EmbeddedData_BuiltinLookupEntry>,
    vector_BuiltinLookupEntry,
>;

#[cfg(feature = "v8")]
pub type vector_LayoutDescription___destroy_vector = vector___destroy_vector<
    EmbeddedData_LayoutDescription,
    allocator<EmbeddedData_LayoutDescription>,
    vector_LayoutDescription,
>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Edge___destroy_vector_931a0 =
    vector___destroy_vector<EmbedderGraphImpl_Edge, allocator<EmbedderGraphImpl_Edge>, __Cr_vector_Edge_16433>;

#[cfg(feature = "v8")]
pub type vector_EntrySourceLocation___destroy_vector =
    vector___destroy_vector<EntrySourceLocation, allocator<EntrySourceLocation>, vector_EntrySourceLocation>;

#[cfg(feature = "v8")]
pub type vector_ExternalPointerSlot___destroy_vector =
    vector___destroy_vector<ExternalPointerSlot, allocator<ExternalPointerSlot>, vector_ExternalPointerSlot>;

#[cfg(feature = "unittests")]
pub type vector_FeedbackSlot___destroy_vector =
    vector___destroy_vector<FeedbackSlot, allocator<FeedbackSlot>, vector_FeedbackSlot>;

#[cfg(feature = "v8")]
pub type FinalizeUnoptimizedCompilationDataList___destroy_vector = vector___destroy_vector<
    FinalizeUnoptimizedCompilationData,
    allocator<FinalizeUnoptimizedCompilationData>,
    FinalizeUnoptimizedCompilationDataList,
>;

#[cfg(feature = "v8")]
pub type vector_Flag_ptr___destroy_vector = vector___destroy_vector<*mut Flag, allocator<*mut Flag>, vector_Flag_ptr>;

#[cfg(feature = "v8")]
pub type vector_Flag___destroy_vector = vector___destroy_vector<Flag, allocator<Flag>, vector_Flag>;

#[cfg(feature = "unittests")]
pub type vector_FlagAndName___destroy_vector =
    vector___destroy_vector<FlagAndName, allocator<FlagAndName>, vector_FlagAndName>;

#[cfg(feature = "unittests")]
pub type vector_Float32___destroy_vector = vector___destroy_vector<Float32, allocator<Float32>, vector_Float32>;

#[cfg(feature = "v8")]
pub type vector_FunctionLiteral_ptr___destroy_vector =
    vector___destroy_vector<*mut FunctionLiteral, allocator<*mut FunctionLiteral>, vector_FunctionLiteral_ptr>;

#[cfg(feature = "v8")]
pub type __Cr_vector_CallbackData___destroy_vector_100f1 = vector___destroy_vector<
    GCCallbacks_CallbackData,
    allocator<GCCallbacks_CallbackData>,
    __Cr_vector_CallbackData_193c2,
>;

#[cfg(feature = "v8")]
pub type __Cr_vector_CallbackData___destroy_vector_df553 = vector___destroy_vector<
    GCCallbacksInSafepoint_CallbackData,
    allocator<GCCallbacksInSafepoint_CallbackData>,
    __Cr_vector_CallbackData_bed9e,
>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Node_ptr___destroy_vector_794bc =
    vector___destroy_vector<*mut GlobalHandles_Node, allocator<*mut GlobalHandles_Node>, __Cr_vector_Node_ptr_44cc6>;

#[cfg(feature = "v8")]
pub type vector_PendingPhantomCallback___destroy_vector = vector___destroy_vector<
    GlobalHandles_PendingPhantomCallback,
    allocator<GlobalHandles_PendingPhantomCallback>,
    vector_PendingPhantomCallback,
>;

#[cfg(feature = "v8")]
pub type vector_Handle_BytecodeArray___destroy_vector =
    vector___destroy_vector<Handle<BytecodeArray>, allocator<Handle<BytecodeArray>>, vector_Handle_BytecodeArray>;

#[cfg(feature = "v8")]
pub type vector_Handle_Code___destroy_vector =
    vector___destroy_vector<Handle<Code>, allocator<Handle<Code>>, vector_Handle_Code>;

#[cfg(feature = "unittests")]
pub type vector_Handle_FixedArray___destroy_vector =
    vector___destroy_vector<Handle<FixedArray>, allocator<Handle<FixedArray>>, vector_Handle_FixedArray>;

#[cfg(feature = "unittests")]
pub type vector_Handle_HeapNumber___destroy_vector =
    vector___destroy_vector<Handle<HeapNumber>, allocator<Handle<HeapNumber>>, vector_Handle_HeapNumber>;

#[cfg(feature = "v8")]
pub type vector_Handle_HeapObject___destroy_vector =
    vector___destroy_vector<Handle<HeapObject>, allocator<Handle<HeapObject>>, vector_Handle_HeapObject>;

#[cfg(feature = "unittests")]
pub type vector_Handle_JSArray___destroy_vector =
    vector___destroy_vector<Handle<JSArray>, allocator<Handle<JSArray>>, vector_Handle_JSArray>;

#[cfg(feature = "v8")]
pub type vector_Handle_JSFunction___destroy_vector =
    vector___destroy_vector<Handle<JSFunction>, allocator<Handle<JSFunction>>, vector_Handle_JSFunction>;

#[cfg(feature = "v8")]
pub type vector_Handle_JSObject___destroy_vector =
    vector___destroy_vector<Handle<JSObject>, allocator<Handle<JSObject>>, vector_Handle_JSObject>;

#[cfg(feature = "v8")]
pub type vector_Handle_JSTypedArray___destroy_vector =
    vector___destroy_vector<Handle<JSTypedArray>, allocator<Handle<JSTypedArray>>, vector_Handle_JSTypedArray>;

#[cfg(feature = "unittests")]
pub type vector_Handle_Map___destroy_vector =
    vector___destroy_vector<Handle<Map>, allocator<Handle<Map>>, vector_Handle_Map>;

#[cfg(feature = "tests")]
pub type vector_Handle_Name___destroy_vector =
    vector___destroy_vector<Handle<Name>, allocator<Handle<Name>>, vector_Handle_Name>;

#[cfg(feature = "v8")]
pub type vector_Handle_NativeContext___destroy_vector =
    vector___destroy_vector<Handle<NativeContext>, allocator<Handle<NativeContext>>, vector_Handle_NativeContext>;

#[cfg(feature = "v8")]
pub type vector_Handle_Object___destroy_vector = vector___destroy_vector<
    Handle<crate::src::objects::objects::Object>,
    allocator<Handle<crate::src::objects::objects::Object>>,
    vector_Handle_Object,
>;

#[cfg(feature = "v8")]
pub type vector_Handle_PrototypeInfo___destroy_vector =
    vector___destroy_vector<Handle<PrototypeInfo>, allocator<Handle<PrototypeInfo>>, vector_Handle_PrototypeInfo>;

#[cfg(feature = "v8")]
pub type vector_Handle_ScopeInfo___destroy_vector =
    vector___destroy_vector<Handle<ScopeInfo>, allocator<Handle<ScopeInfo>>, vector_Handle_ScopeInfo>;

#[cfg(feature = "v8")]
pub type vector_Handle_Script___destroy_vector = vector___destroy_vector<
    Handle<crate::src::objects::script::Script>,
    allocator<Handle<crate::src::objects::script::Script>>,
    vector_Handle_Script,
>;

#[cfg(feature = "v8")]
pub type vector_Handle_SharedFunctionInfo___destroy_vector = vector___destroy_vector<
    Handle<SharedFunctionInfo>,
    allocator<Handle<SharedFunctionInfo>>,
    vector_Handle_SharedFunctionInfo,
>;

#[cfg(feature = "unittests")]
pub type vector_Handle_String____destroy_vector = vector___destroy_vector<
    Handle<crate::src::objects::string::String_>,
    allocator<Handle<crate::src::objects::string::String_>>,
    vector_Handle_String_,
>;

#[cfg(feature = "v8")]
pub type vector_f706___destroy_vector =
    vector___destroy_vector<Handle<Union_JSObject_bc8a>, allocator<Handle<Union_JSObject_bc8a>>, vector_f706>;

#[cfg(feature = "unittests")]
pub type vector_Handle_WasmExportedFunction___destroy_vector = vector___destroy_vector<
    Handle<WasmExportedFunction>,
    allocator<Handle<WasmExportedFunction>>,
    vector_Handle_WasmExportedFunction,
>;

#[cfg(feature = "tests")]
pub type vector_HeapEntry_ptr___destroy_vector =
    vector___destroy_vector<*mut HeapEntry, allocator<*mut HeapEntry>, vector_HeapEntry_ptr>;

#[cfg(feature = "v8")]
pub type vector_HeapGraphEdge_ptr___destroy_vector =
    vector___destroy_vector<*mut HeapGraphEdge, allocator<*mut HeapGraphEdge>, vector_HeapGraphEdge_ptr>;

#[cfg(feature = "v8")]
pub type vector_HeapObjectAllocationTracker_ptr___destroy_vector = vector___destroy_vector<
    *mut HeapObjectAllocationTracker,
    allocator<*mut HeapObjectAllocationTracker>,
    vector_HeapObjectAllocationTracker_ptr,
>;

#[cfg(feature = "v8")]
pub type vector_EntryInfo___destroy_vector =
    vector___destroy_vector<HeapObjectsMap_EntryInfo, allocator<HeapObjectsMap_EntryInfo>, vector_EntryInfo>;

#[cfg(feature = "v8")]
pub type vector_TimeInterval___destroy_vector =
    vector___destroy_vector<HeapObjectsMap_TimeInterval, allocator<HeapObjectsMap_TimeInterval>, vector_TimeInterval>;

#[cfg(feature = "v8")]
pub type vector_ICInfo___destroy_vector = vector___destroy_vector<ICInfo, allocator<ICInfo>, vector_ICInfo>;

#[cfg(feature = "v8")]
pub type vector_IsCompiledScope___destroy_vector =
    vector___destroy_vector<IsCompiledScope, allocator<IsCompiledScope>, vector_IsCompiledScope>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Isolate_ptr___destroy_vector_93171 =
    vector___destroy_vector<*mut Isolate, allocator<*mut Isolate>, __Cr_vector_Isolate_ptr_e5309>;

#[cfg(feature = "v8")]
pub type __Cr_vector_JsonContinuation___destroy_vector_53f35 = vector___destroy_vector<
    JsonParser_JsonContinuation<u8>,
    allocator<JsonParser_JsonContinuation<u8>>,
    __Cr_vector_JsonContinuation_2b669,
>;

#[cfg(feature = "v8")]
pub type __Cr_vector_JsonContinuation___destroy_vector_bcfcc = vector___destroy_vector<
    JsonParser_JsonContinuation<u16>,
    allocator<JsonParser_JsonContinuation<u16>>,
    __Cr_vector_JsonContinuation_f00d2,
>;

#[cfg(feature = "v8")]
pub type vector_JumpInfo___destroy_vector =
    vector___destroy_vector<JumpOptimizationInfo_JumpInfo, allocator<JumpOptimizationInfo_JumpInfo>, vector_JumpInfo>;

#[cfg(feature = "v8")]
pub type vector_JumpTableInfoEntry___destroy_vector =
    vector___destroy_vector<JumpTableInfoEntry, allocator<JumpTableInfoEntry>, vector_JumpTableInfoEntry>;

#[cfg(feature = "mksnapshot")]
pub type __Cr_vector_LabelInfo___destroy_vector_95b0b =
    vector___destroy_vector<LabelInfo, allocator<LabelInfo>, __Cr_vector_LabelInfo_a1a71>;

#[cfg(feature = "v8")]
pub type vector_LargePage_ptr___destroy_vector =
    vector___destroy_vector<*mut LargePage, allocator<*mut LargePage>, vector_LargePage_ptr>;

#[cfg(feature = "v8")]
pub type vector_Job_ptr___destroy_vector =
    vector___destroy_vector<*mut LazyCompileDispatcher_Job, allocator<*mut LazyCompileDispatcher_Job>, vector_Job_ptr>;

#[cfg(feature = "v8")]
pub type vector_LocalUnchecked_Array___destroy_vector =
    vector___destroy_vector<LocalUnchecked<Array>, allocator<LocalUnchecked<Array>>, vector_LocalUnchecked_Array>;

#[cfg(feature = "v8")]
pub type vector_LocalUnchecked_Context___destroy_vector =
    vector___destroy_vector<LocalUnchecked<Context>, allocator<LocalUnchecked<Context>>, vector_LocalUnchecked_Context>;

#[cfg(feature = "unittests")]
pub type vector_LocalUnchecked_FixedArray___destroy_vector = vector___destroy_vector<
    LocalUnchecked<crate::include::v8_data::FixedArray>,
    allocator<LocalUnchecked<crate::include::v8_data::FixedArray>>,
    vector_LocalUnchecked_FixedArray,
>;

#[cfg(feature = "v8")]
pub type vector_LocalUnchecked_Message___destroy_vector =
    vector___destroy_vector<LocalUnchecked<Message>, allocator<LocalUnchecked<Message>>, vector_LocalUnchecked_Message>;

#[cfg(feature = "v8")]
pub type vector_LocalUnchecked_Module___destroy_vector =
    vector___destroy_vector<LocalUnchecked<Module>, allocator<LocalUnchecked<Module>>, vector_LocalUnchecked_Module>;

#[cfg(feature = "v8")]
pub type vector_LocalUnchecked_Name___destroy_vector = vector___destroy_vector<
    LocalUnchecked<crate::include::v8_primitive::Name>,
    allocator<LocalUnchecked<crate::include::v8_primitive::Name>>,
    vector_LocalUnchecked_Name,
>;

#[cfg(feature = "v8")]
pub type vector_LocalUnchecked_Object___destroy_vector =
    vector___destroy_vector<LocalUnchecked<Object>, allocator<LocalUnchecked<Object>>, vector_LocalUnchecked_Object>;

#[cfg(feature = "v8")]
pub type vector_LocalUnchecked_Value___destroy_vector = vector___destroy_vector<
    LocalUnchecked<crate::include::v8_value::Value>,
    allocator<LocalUnchecked<crate::include::v8_value::Value>>,
    vector_LocalUnchecked_Value,
>;

#[cfg(feature = "v8")]
pub type vector_LogEventListener_ptr___destroy_vector =
    vector___destroy_vector<*mut LogEventListener, allocator<*mut LogEventListener>, vector_LogEventListener_ptr>;

#[cfg(feature = "v8")]
pub type vector_MachineType___destroy_vector =
    vector___destroy_vector<MachineType, allocator<MachineType>, vector_MachineType>;

#[cfg(feature = "v8")]
pub type vector_PooledVirtualMemory___destroy_vector = vector___destroy_vector<
    MemoryPool_PooledVirtualMemory,
    allocator<MemoryPool_PooledVirtualMemory>,
    vector_PooledVirtualMemory,
>;

#[cfg(feature = "unittests")]
pub type vector_MicrotaskQueueTestConfig___destroy_vector = vector___destroy_vector<
    MicrotaskQueueTestConfig,
    allocator<MicrotaskQueueTestConfig>,
    vector_MicrotaskQueueTestConfig,
>;

#[cfg(feature = "v8")]
pub type vector_MigrationObserver_ptr___destroy_vector =
    vector___destroy_vector<*mut MigrationObserver, allocator<*mut MigrationObserver>, vector_MigrationObserver_ptr>;

#[cfg(feature = "v8")]
pub type vector_MutablePage_ptr___destroy_vector =
    vector___destroy_vector<*mut MutablePage, allocator<*mut MutablePage>, vector_MutablePage_ptr>;

#[cfg(feature = "v8")]
pub type __Cr_vector_NormalPage_ptr___destroy_vector_0c833 = vector___destroy_vector<
    *mut crate::src::heap::normal_page::NormalPage,
    allocator<*mut crate::src::heap::normal_page::NormalPage>,
    __Cr_vector_NormalPage_ptr_f8e8a,
>;

#[cfg(feature = "v8")]
pub type vector_NumberFormatSpan___destroy_vector =
    vector___destroy_vector<NumberFormatSpan, allocator<NumberFormatSpan>, vector_NumberFormatSpan>;

#[cfg(feature = "v8")]
pub type vector_ObjectData___destroy_vector =
    vector___destroy_vector<ObjectStats_ObjectData, allocator<ObjectStats_ObjectData>, vector_ObjectData>;

#[cfg(feature = "v8")]
pub type vector_InlinedFunctionHolder___destroy_vector = vector___destroy_vector<
    OptimizedCompilationInfo_InlinedFunctionHolder,
    allocator<OptimizedCompilationInfo_InlinedFunctionHolder>,
    vector_InlinedFunctionHolder,
>;

#[cfg(feature = "unittests")]
pub type vector_ParkedThread_ptr___destroy_vector =
    vector___destroy_vector<*mut ParkedThread, allocator<*mut ParkedThread>, vector_ParkedThread_ptr>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Declaration___destroy_vector_95b80 = vector___destroy_vector<
    ParserBase_DeclarationParsingResult_Declaration<Parser, *mut crate::src::ast::ast::Expression>,
    allocator_Declaration,
    __Cr_vector_Declaration_57aa8,
>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Declaration___destroy_vector_af60a = vector___destroy_vector<
    ParserBase_DeclarationParsingResult_Declaration<PreParser>,
    allocator<ParserBase_DeclarationParsingResult_Declaration<PreParser>>,
    __Cr_vector_Declaration_18c0f,
>;

#[cfg(feature = "v8")]
pub type vector_PerClientSafepointData___destroy_vector =
    vector___destroy_vector<PerClientSafepointData, allocator<PerClientSafepointData>, vector_PerClientSafepointData>;

#[cfg(feature = "v8")]
pub type PinnedObjects___destroy_vector =
    vector___destroy_vector<PinnedObjectEntry, allocator<PinnedObjectEntry>, PinnedObjects>;

#[cfg(feature = "v8")]
pub type vector_PooledPage___destroy_vector =
    vector___destroy_vector<PooledPage, allocator<PooledPage>, vector_PooledPage>;

#[cfg(feature = "v8")]
pub type vector_Position___destroy_vector = vector___destroy_vector<Position, allocator<Position>, vector_Position>;

#[cfg(feature = "unittests")]
pub type vector_PositionTableEntry___destroy_vector =
    vector___destroy_vector<PositionTableEntry, allocator<PositionTableEntry>, vector_PositionTableEntry>;

#[cfg(feature = "v8")]
pub type vector_PrivateMember___destroy_vector =
    vector___destroy_vector<PrivateMember, allocator<PrivateMember>, vector_PrivateMember>;

#[cfg(feature = "v8")]
pub type vector_ProfileNode_ptr___destroy_vector =
    vector___destroy_vector<*mut ProfileNode, allocator<*mut ProfileNode>, vector_ProfileNode_ptr>;

#[cfg(feature = "v8")]
pub type vector_PropertyDescriptor___destroy_vector =
    vector___destroy_vector<PropertyDescriptor, allocator<PropertyDescriptor>, vector_PropertyDescriptor>;

#[cfg(feature = "unittests")]
pub type vector_PropertyDetails___destroy_vector =
    vector___destroy_vector<PropertyDetails, allocator<PropertyDetails>, vector_PropertyDetails>;

#[cfg(feature = "v8")]
pub type vector_ExternalPointerRegistryEntry___destroy_vector = vector___destroy_vector<
    ReadOnlyArtifacts_ExternalPointerRegistryEntry,
    allocator<ReadOnlyArtifacts_ExternalPointerRegistryEntry>,
    vector_ExternalPointerRegistryEntry,
>;

#[cfg(feature = "v8")]
pub type vector_TrustedPointerRegistryEntry___destroy_vector = vector___destroy_vector<
    ReadOnlyArtifacts_TrustedPointerRegistryEntry,
    allocator<ReadOnlyArtifacts_TrustedPointerRegistryEntry>,
    vector_TrustedPointerRegistryEntry,
>;

#[cfg(feature = "v8")]
pub type vector_ReadOnlyPage_ptr___destroy_vector =
    vector___destroy_vector<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>, vector_ReadOnlyPage_ptr>;

#[cfg(feature = "cctest")]
pub type vector_SymbolVectorElem___destroy_vector = vector___destroy_vector<
    RegexParser_SymbolVectorElem,
    allocator<RegexParser_SymbolVectorElem>,
    vector_SymbolVectorElem,
>;

#[cfg(feature = "unittests")]
pub type vector_Register___destroy_vector = vector___destroy_vector<Register, allocator<Register>, vector_Register>;

#[cfg(feature = "unittests")]
pub type vector_RunningThread_ptr___destroy_vector =
    vector___destroy_vector<*mut RunningThread, allocator<*mut RunningThread>, vector_RunningThread_ptr>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Scope_ptr___destroy_vector_08512 = vector___destroy_vector<
    *mut crate::src::ast::scopes::Scope,
    allocator<*mut crate::src::ast::scopes::Scope>,
    __Cr_vector_Scope_ptr_7c8f0,
>;

#[cfg(feature = "unittests")]
pub type vector_Segment_ptr___destroy_vector =
    vector___destroy_vector<*mut Segment, allocator<*mut Segment>, vector_Segment_ptr>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Segment___destroy_vector_b361c = vector___destroy_vector<
    SegmentedTable_Segment<CppHeapPointerTableEntry, 536870912>,
    __Cr_allocator_Segment_396e8,
    __Cr_vector_Segment_b0ef8,
>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Segment___destroy_vector_14551 = vector___destroy_vector<
    SegmentedTable_Segment<ExternalPointerTableEntry, 536870912>,
    __Cr_allocator_Segment_030b8,
    __Cr_vector_Segment_1f246,
>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Segment___destroy_vector_404e0 = vector___destroy_vector<
    SegmentedTable_Segment<JSDispatchEntry, 536870912>,
    __Cr_allocator_Segment_87a5c,
    __Cr_vector_Segment_ad8aa,
>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Segment___destroy_vector_99503 = vector___destroy_vector<
    SegmentedTable_Segment<TrustedPointerTableEntry, 67108864>,
    __Cr_allocator_Segment_15938,
    __Cr_vector_Segment_33801,
>;

#[cfg(feature = "unittests")]
pub type vector_SegmentBase___destroy_vector = vector___destroy_vector<
    SegmentedTableBase_SegmentBase,
    allocator<SegmentedTableBase_SegmentBase>,
    vector_SegmentBase,
>;

#[cfg(feature = "v8")]
pub type vector_Stream___destroy_vector = vector___destroy_vector<
    SegmentsIterator_Segment_CompactionResult_Stream,
    allocator<SegmentsIterator_Segment_CompactionResult_Stream>,
    vector_Stream,
>;

#[cfg(feature = "v8")]
pub type vector_SerializeEmbedderFieldsCallback___destroy_vector = vector___destroy_vector<
    SerializeEmbedderFieldsCallback,
    allocator<SerializeEmbedderFieldsCallback>,
    vector_SerializeEmbedderFieldsCallback,
>;

#[cfg(feature = "v8")]
pub type vector_BackrefLocation___destroy_vector =
    vector___destroy_vector<Serializer_BackrefLocation, allocator<Serializer_BackrefLocation>, vector_BackrefLocation>;

#[cfg(feature = "unittests")]
pub type vector_Simd128___destroy_vector = vector___destroy_vector<Simd128, allocator<Simd128>, vector_Simd128>;

#[cfg(feature = "v8")]
pub type vector_SerializableContext___destroy_vector = vector___destroy_vector<
    SnapshotCreatorImpl_SerializableContext,
    allocator<SnapshotCreatorImpl_SerializableContext>,
    vector_SerializableContext,
>;

#[cfg(feature = "v8")]
pub type vector_SnapshotData_ptr___destroy_vector =
    vector___destroy_vector<*mut SnapshotData, allocator<*mut SnapshotData>, vector_SnapshotData_ptr>;

#[cfg(feature = "v8")]
pub type vector_SourcePositionInfo___destroy_vector =
    vector___destroy_vector<SourcePositionInfo, allocator<SourcePositionInfo>, vector_SourcePositionInfo>;

#[cfg(feature = "v8")]
pub type vector_SourcePositionTuple___destroy_vector = vector___destroy_vector<
    SourcePositionTable_SourcePositionTuple,
    allocator<SourcePositionTable_SourcePositionTuple>,
    vector_SourcePositionTuple,
>;

#[cfg(feature = "v8")]
pub type vector_SourceScopeInfo___destroy_vector =
    vector___destroy_vector<SourceScopeInfo, allocator<SourceScopeInfo>, vector_SourceScopeInfo>;

#[cfg(feature = "v8")]
pub type vector_SourceScopeUse___destroy_vector =
    vector___destroy_vector<SourceScopeUse, allocator<SourceScopeUse>, vector_SourceScopeUse>;

#[cfg(feature = "v8")]
pub type vector_ConcurrentMajorSweeper___destroy_vector = vector___destroy_vector<
    Sweeper_ConcurrentMajorSweeper,
    allocator<Sweeper_ConcurrentMajorSweeper>,
    vector_ConcurrentMajorSweeper,
>;

#[cfg(feature = "v8")]
pub type vector_ConcurrentMinorSweeper___destroy_vector = vector___destroy_vector<
    Sweeper_ConcurrentMinorSweeper,
    allocator<Sweeper_ConcurrentMinorSweeper>,
    vector_ConcurrentMinorSweeper,
>;

#[cfg(feature = "v8")]
pub type vector_Tagged_Context___destroy_vector = vector___destroy_vector<
    internal_Tagged_c3d49<crate::src::objects::contexts::Context>,
    allocator<internal_Tagged_c3d49<crate::src::objects::contexts::Context>>,
    vector_Tagged_Context,
>;

#[cfg(feature = "unittests")]
pub type vector_Tagged_FixedArray___destroy_vector = vector___destroy_vector<
    internal_Tagged_c3d49<FixedArray>,
    allocator<internal_Tagged_c3d49<FixedArray>>,
    vector_Tagged_FixedArray,
>;

#[cfg(feature = "v8")]
pub type vector_Tagged_HeapObject___destroy_vector =
    vector___destroy_vector<Tagged_HeapObject, allocator<Tagged_HeapObject>, vector_Tagged_HeapObject>;

#[cfg(feature = "v8")]
pub type vector_Tagged_Object___destroy_vector =
    vector___destroy_vector<Tagged_Object, allocator<Tagged_Object>, vector_Tagged_Object>;

#[cfg(feature = "v8")]
pub type vector_Tagged_SharedFunctionInfo___destroy_vector = vector___destroy_vector<
    internal_Tagged_c3d49<SharedFunctionInfo>,
    allocator<internal_Tagged_c3d49<SharedFunctionInfo>>,
    vector_Tagged_SharedFunctionInfo,
>;

#[cfg(feature = "v8")]
pub type vector_Tagged_WeakArrayList___destroy_vector = vector___destroy_vector<
    internal_Tagged_c3d49<WeakArrayList>,
    allocator<internal_Tagged_c3d49<WeakArrayList>>,
    vector_Tagged_WeakArrayList,
>;

#[cfg(feature = "v8")]
pub type vector_TaggedImpl_1_usize___destroy_vector =
    vector___destroy_vector<TaggedImpl<1, usize>, allocator_TaggedImpl_1_usize, vector_TaggedImpl_1_usize>;

#[cfg(feature = "v8")]
pub type vector_TracedNodeBlock_ptr___destroy_vector =
    vector___destroy_vector<*mut TracedNodeBlock, allocator<*mut TracedNodeBlock>, vector_TracedNodeBlock_ptr>;

#[cfg(feature = "v8")]
pub type vector_iterator___destroy_vector =
    vector___destroy_vector<TranslatedFrame_iterator, allocator<TranslatedFrame_iterator>, vector_iterator>;

#[cfg(feature = "v8")]
pub type vector_ObjectPosition___destroy_vector = vector___destroy_vector<
    TranslatedState_ObjectPosition,
    allocator<TranslatedState_ObjectPosition>,
    vector_ObjectPosition,
>;

#[cfg(feature = "v8")]
pub type vector_TrustedPointerTableEntry_ptr___destroy_vector = vector___destroy_vector<
    *mut TrustedPointerTableEntry,
    allocator<*mut TrustedPointerTableEntry>,
    vector_TrustedPointerTableEntry_ptr,
>;

#[cfg(feature = "v8")]
pub type vector_TypedSlot___destroy_vector =
    vector___destroy_vector<TypedSlots_TypedSlot, allocator<TypedSlots_TypedSlot>, vector_TypedSlot>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Chunk___destroy_vector_0045f = vector___destroy_vector<
    Utf8ExternalStreamingStream_Chunk,
    allocator<Utf8ExternalStreamingStream_Chunk>,
    __Cr_vector_Chunk_c13ac,
>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Variable_ptr___destroy_vector_d5510 = vector___destroy_vector<
    *mut crate::src::ast::variables::Variable,
    allocator<*mut crate::src::ast::variables::Variable>,
    __Cr_vector_Variable_ptr_71979,
>;

#[cfg(feature = "v8")]
pub type vector_VirtualMemory___destroy_vector =
    vector___destroy_vector<VirtualMemory, allocator<VirtualMemory>, vector_VirtualMemory>;

pub type vector_WasmCodePointer___destroy_vector =
    vector___destroy_vector<WasmCodePointer, allocator<WasmCodePointer>, vector_WasmCodePointer>;

#[cfg(feature = "unittests")]
pub type vector_XMMRegister___destroy_vector =
    vector___destroy_vector<XMMRegister, allocator<XMMRegister>, vector_XMMRegister>;

#[cfg(feature = "v8")]
pub type vector_MarkingItem___destroy_vector = vector___destroy_vector<
    YoungGenerationRememberedSetsMarkingWorklist_MarkingItem,
    allocator<YoungGenerationRememberedSetsMarkingWorklist_MarkingItem>,
    vector_MarkingItem,
>;

#[cfg(feature = "v8")]
pub type vector_Zone_ptr___destroy_vector = vector___destroy_vector<*mut Zone, allocator<*mut Zone>, vector_Zone_ptr>;

#[cfg(feature = "v8")]
pub type vector_BaselineCompilerTask___destroy_vector =
    vector___destroy_vector<BaselineCompilerTask, allocator<BaselineCompilerTask>, vector_BaselineCompilerTask>;

#[cfg(feature = "unittests")]
pub type vector_AllocatedOperand___destroy_vector =
    vector___destroy_vector<AllocatedOperand, allocator<AllocatedOperand>, vector_AllocatedOperand>;

#[cfg(feature = "v8")]
pub type __Cr_vector_BasicBlock_ptr___destroy_vector_6aa1a =
    vector___destroy_vector<*mut BasicBlock, allocator<*mut BasicBlock>, __Cr_vector_BasicBlock_ptr_8c753>;

#[cfg(feature = "v8")]
pub type vector_CaseInfo___destroy_vector = vector___destroy_vector<CaseInfo, allocator<CaseInfo>, vector_CaseInfo>;

#[cfg(feature = "builtins")]
pub type vector_CodeAssemblerLabel_ptr___destroy_vector =
    vector___destroy_vector<*mut CodeAssemblerLabel, allocator<*mut CodeAssemblerLabel>, vector_CodeAssemblerLabel_ptr>;

#[cfg(feature = "v8")]
pub type vector_a344___destroy_vector = vector___destroy_vector<
    *mut CodeAssemblerExceptionHandlerLabel,
    allocator<*mut CodeAssemblerExceptionHandlerLabel>,
    vector_a344,
>;

#[cfg(feature = "unittests")]
pub type vector_ConstantOperand___destroy_vector =
    vector___destroy_vector<ConstantOperand, allocator<ConstantOperand>, vector_ConstantOperand>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Edge___destroy_vector_0a115 =
    vector___destroy_vector<Edge, allocator<Edge>, __Cr_vector_Edge_bf4dd>;

#[cfg(feature = "unittests")]
pub type vector_ElementAccess___destroy_vector =
    vector___destroy_vector<ElementAccess, allocator<ElementAccess>, vector_ElementAccess>;

#[cfg(feature = "unittests")]
pub type vector_FeedbackSource___destroy_vector =
    vector___destroy_vector<FeedbackSource, allocator<FeedbackSource>, vector_FeedbackSource>;

#[cfg(feature = "unittests")]
pub type vector_InstructionOperand___destroy_vector =
    vector___destroy_vector<InstructionOperand, allocator<InstructionOperand>, vector_InstructionOperand>;

#[cfg(feature = "unittests")]
pub type vector_BlockCompletion___destroy_vector = vector___destroy_vector<
    InstructionSequenceTest_BlockCompletion,
    allocator<InstructionSequenceTest_BlockCompletion>,
    vector_BlockCompletion,
>;

#[cfg(feature = "unittests")]
pub type vector_LoopData___destroy_vector = vector___destroy_vector<
    InstructionSequenceTest_LoopData,
    allocator<InstructionSequenceTest_LoopData>,
    vector_LoopData,
>;

#[cfg(feature = "v8")]
pub type vector_MoveOperands_ptr___destroy_vector =
    vector___destroy_vector<*mut MoveOperands, allocator<*mut MoveOperands>, vector_MoveOperands_ptr>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Node_ptr___destroy_vector_0366e = vector___destroy_vector<
    *mut crate::src::compiler::node::Node,
    allocator<*mut crate::src::compiler::node::Node>,
    __Cr_vector_Node_ptr_6063a,
>;

#[cfg(feature = "unittests")]
pub type vector_PersistentMap_i32_i32___destroy_vector = vector___destroy_vector<
    compiler_PersistentMap_7814f<i32>,
    allocator<compiler_PersistentMap_7814f<i32>>,
    vector_PersistentMap_i32_i32,
>;

#[cfg(feature = "v8")]
pub type vector_Type___destroy_vector = vector___destroy_vector<
    crate::src::compiler::turbofan_types::Type,
    allocator<crate::src::compiler::turbofan_types::Type>,
    vector_Type,
>;

#[cfg(feature = "v8")]
pub type vector_StatsScope_ptr___destroy_vector =
    vector___destroy_vector<*mut ZoneStats_StatsScope, allocator<*mut ZoneStats_StatsScope>, vector_StatsScope_ptr>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_SharedOperator___destroy_vector_78228 =
    vector___destroy_vector<SharedOperator, allocator<SharedOperator>, __Cr_vector_SharedOperator_8ccd9>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_SharedOperator___destroy_vector_4222f = vector___destroy_vector<
    crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    allocator<crate::test_::unittests::compiler::js_operator_unittest::SharedOperator>,
    __Cr_vector_SharedOperator_f8759,
>;

#[cfg(feature = "unittests")]
pub type vector_PureOperator___destroy_vector =
    vector___destroy_vector<PureOperator, allocator<PureOperator>, vector_PureOperator>;

#[cfg(feature = "unittests")]
pub type vector_BinaryOperation___destroy_vector =
    vector___destroy_vector<BinaryOperation, allocator<BinaryOperation>, vector_BinaryOperation>;

#[cfg(feature = "unittests")]
pub type vector_LoadWithToInt64Extension___destroy_vector = vector___destroy_vector<
    LoadWithToInt64Extension,
    allocator<LoadWithToInt64Extension>,
    vector_LoadWithToInt64Extension,
>;

#[cfg(feature = "unittests")]
pub type vector_MachInst2___destroy_vector = vector___destroy_vector<MachInst2, allocator<MachInst2>, vector_MachInst2>;

#[cfg(feature = "unittests")]
pub type vector_MemoryAccess___destroy_vector =
    vector___destroy_vector<MemoryAccess, allocator<MemoryAccess>, vector_MemoryAccess>;

#[cfg(feature = "unittests")]
pub type vector_AddOrSub128___destroy_vector =
    vector___destroy_vector<AddOrSub128, allocator<AddOrSub128>, vector_AddOrSub128>;

#[cfg(feature = "unittests")]
pub type vector_ArchShuffle___destroy_vector =
    vector___destroy_vector<ArchShuffle, allocator<ArchShuffle>, vector_ArchShuffle>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_Block_ptr___destroy_vector_cbe46 = vector___destroy_vector<
    *mut crate::src::compiler::turboshaft::graph::Block,
    allocator<*mut crate::src::compiler::turboshaft::graph::Block>,
    __Cr_vector_Block_ptr_fe619,
>;

#[cfg(feature = "unittests")]
pub type vector_BoundedLoop___destroy_vector =
    vector___destroy_vector<BoundedLoop, allocator<BoundedLoop>, vector_BoundedLoop>;

#[cfg(feature = "unittests")]
pub type vector_BoundedPartialLoop___destroy_vector =
    vector___destroy_vector<BoundedPartialLoop, allocator<BoundedPartialLoop>, vector_BoundedPartialLoop>;

#[cfg(feature = "unittests")]
pub type vector_Float32Type___destroy_vector =
    vector___destroy_vector<FloatType<32>, allocator<FloatType<32>>, vector_Float32Type>;

#[cfg(feature = "unittests")]
pub type vector_Float64Type___destroy_vector =
    vector___destroy_vector<FloatType<64>, allocator<FloatType<64>>, vector_Float64Type>;

#[cfg(feature = "v8")]
pub type vector_GeneratorSplitEdge___destroy_vector = vector___destroy_vector<
    GraphBuildingNodeProcessor_GeneratorSplitEdge,
    allocator<GraphBuildingNodeProcessor_GeneratorSplitEdge>,
    vector_GeneratorSplitEdge,
>;

#[cfg(feature = "unittests")]
pub type vector_OverflowBinopOp___destroy_vector =
    vector___destroy_vector<OverflowBinopOp, allocator<OverflowBinopOp>, vector_OverflowBinopOp>;

#[cfg(feature = "unittests")]
pub type vector_ShuffleWithZeroInput___destroy_vector =
    vector___destroy_vector<ShuffleWithZeroInput, allocator<ShuffleWithZeroInput>, vector_ShuffleWithZeroInput>;

#[cfg(feature = "unittests")]
pub type vector_SwizzleConstants___destroy_vector =
    vector___destroy_vector<SwizzleConstants, allocator<SwizzleConstants>, vector_SwizzleConstants>;

#[cfg(feature = "unittests")]
pub type vector_Word32Type___destroy_vector =
    vector___destroy_vector<WordType<32>, allocator<WordType<32>>, vector_Word32Type>;

#[cfg(feature = "unittests")]
pub type vector_Word64Type___destroy_vector =
    vector___destroy_vector<WordType<64>, allocator<WordType<64>>, vector_Word64Type>;

#[cfg(feature = "debug_helper")]
pub type vector_TypedObject___destroy_vector =
    vector___destroy_vector<TypedObject, allocator<TypedObject>, vector_TypedObject>;

#[cfg(feature = "unittests")]
pub type vector_RegisterTransfer___destroy_vector = vector___destroy_vector<
    BytecodeRegisterOptimizerTest_RegisterTransfer,
    allocator<BytecodeRegisterOptimizerTest_RegisterTransfer>,
    vector_RegisterTransfer,
>;

#[cfg(feature = "unittests")]
pub type vector_GoldenCase___destroy_vector =
    vector___destroy_vector<GoldenCase, allocator<GoldenCase>, vector_GoldenCase>;

#[cfg(feature = "unittests")]
pub type vector_TestCaseData___destroy_vector =
    vector___destroy_vector<TestCaseData, allocator<TestCaseData>, vector_TestCaseData>;

#[cfg(feature = "v8")]
pub type __Cr_vector_BasicBlock_ptr___destroy_vector_76232 = vector___destroy_vector<
    *mut crate::src::maglev::maglev_basic_block::BasicBlock,
    allocator<*mut crate::src::maglev::maglev_basic_block::BasicBlock>,
    __Cr_vector_BasicBlock_ptr_65289,
>;

#[cfg(feature = "v8")]
pub type vector_DeferredCodeInfo_ptr___destroy_vector =
    vector___destroy_vector<*mut DeferredCodeInfo, allocator<*mut DeferredCodeInfo>, vector_DeferredCodeInfo_ptr>;

#[cfg(feature = "v8")]
pub type vector_EagerDeoptInfo_ptr___destroy_vector =
    vector___destroy_vector<*mut EagerDeoptInfo, allocator<*mut EagerDeoptInfo>, vector_EagerDeoptInfo_ptr>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_StackEntry___destroy_vector_8a128 = vector___destroy_vector<
    HAMT_Iterator__StackEntry<i32, i32>,
    __Cr_allocator_StackEntry_3462a,
    __Cr_vector_StackEntry_43dde,
>;

#[cfg(feature = "v8")]
pub type __Cr_vector_StackEntry___destroy_vector_b1db4 = vector___destroy_vector<
    HAMT_Iterator__StackEntry<*mut ValueNode, Range>,
    __Cr_allocator_StackEntry_e0a67,
    __Cr_vector_StackEntry_8a12b,
>;

#[cfg(feature = "v8")]
pub type vector_LazyDeoptInfo_ptr___destroy_vector =
    vector___destroy_vector<*mut LazyDeoptInfo, allocator<*mut LazyDeoptInfo>, vector_LazyDeoptInfo_ptr>;

#[cfg(feature = "v8")]
pub type vector_LoopUsedNodes___destroy_vector = vector___destroy_vector<
    LiveRangeAndNextUseProcessor_LoopUsedNodes,
    allocator<LiveRangeAndNextUseProcessor_LoopUsedNodes>,
    vector_LoopUsedNodes,
>;

#[cfg(feature = "v8")]
pub type vector_MaglevVariableInfo___destroy_vector =
    vector___destroy_vector<MaglevVariableInfo, allocator<MaglevVariableInfo>, vector_MaglevVariableInfo>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Node_ptr___destroy_vector_388af = vector___destroy_vector<
    *mut crate::src::maglev::maglev_ir::Node,
    allocator<*mut crate::src::maglev::maglev_ir::Node>,
    __Cr_vector_Node_ptr_0d15a,
>;

#[cfg(feature = "v8")]
pub type vector_NodeBase_ptr___destroy_vector =
    vector___destroy_vector<*mut NodeBase, allocator<*mut NodeBase>, vector_NodeBase_ptr>;

#[cfg(feature = "v8")]
pub type vector_SpillSlotInfo___destroy_vector = vector___destroy_vector<
    StraightForwardRegisterAllocator_SpillSlotInfo,
    allocator<StraightForwardRegisterAllocator_SpillSlotInfo>,
    vector_SpillSlotInfo,
>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Variable_ptr___destroy_vector_da054 = vector___destroy_vector<
    *mut SubgraphBase_Variable<MaglevGraphBuilder_MaglevSubGraphBuilder, MaglevGraphBuilder>,
    allocator_Variable_ptr,
    __Cr_vector_Variable_ptr_e07a9,
>;

#[cfg(feature = "v8")]
pub type vector_VirtualObject_ptr___destroy_vector =
    vector___destroy_vector<*mut VirtualObject, allocator<*mut VirtualObject>, vector_VirtualObject_ptr>;

#[cfg(feature = "v8")]
pub type vector_BytecodeArgument___destroy_vector =
    vector___destroy_vector<BytecodeArgument, allocator<BytecodeArgument>, vector_BytecodeArgument>;

#[cfg(feature = "v8")]
pub type vector_BytecodeArgumentCheck___destroy_vector =
    vector___destroy_vector<BytecodeArgumentCheck, allocator<BytecodeArgumentCheck>, vector_BytecodeArgumentCheck>;

#[cfg(feature = "v8")]
pub type vector_BytecodeArgumentMapping___destroy_vector = vector___destroy_vector<
    BytecodeArgumentMapping,
    allocator<BytecodeArgumentMapping>,
    vector_BytecodeArgumentMapping,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_Node_ptr___destroy_vector_dba38 = vector___destroy_vector<
    *mut crate::src::regexp::regexp_nodes::Node,
    allocator<*mut crate::src::regexp::regexp_nodes::Node>,
    __Cr_vector_Node_ptr_d3540,
>;

#[cfg(feature = "unittests")]
pub type vector_InternalFieldData_ptr___destroy_vector =
    vector___destroy_vector<*mut InternalFieldData, allocator<*mut InternalFieldData>, vector_InternalFieldData_ptr>;

#[cfg(feature = "unittests")]
pub type vector_OneByteResource_ptr___destroy_vector =
    vector___destroy_vector<*mut OneByteResource, allocator<*mut OneByteResource>, vector_OneByteResource_ptr>;

#[cfg(feature = "unittests")]
pub type vector_TwoByteResource_ptr___destroy_vector =
    vector___destroy_vector<*mut TwoByteResource, allocator<*mut TwoByteResource>, vector_TwoByteResource_ptr>;

#[cfg(feature = "cctest")]
pub type vector_JoinableThread_ptr___destroy_vector =
    vector___destroy_vector<*mut JoinableThread, allocator<*mut JoinableThread>, vector_JoinableThread_ptr>;

#[cfg(feature = "torque_base")]
pub type vector_Annotation___destroy_vector =
    vector___destroy_vector<Annotation, allocator<Annotation>, vector_Annotation>;

#[cfg(feature = "torque_base")]
pub type vector_Binding_LocalLabel_ptr___destroy_vector = vector___destroy_vector<
    *mut crate::src::torque::implementation_visitor::Binding<LocalLabel>,
    allocator<*mut crate::src::torque::implementation_visitor::Binding<LocalLabel>>,
    vector_Binding_LocalLabel_ptr,
>;

#[cfg(feature = "torque_base")]
pub type vector_BitField___destroy_vector = vector___destroy_vector<BitField, allocator<BitField>, vector_BitField>;

#[cfg(feature = "torque_base")]
pub type vector_BitFieldDeclaration___destroy_vector =
    vector___destroy_vector<BitFieldDeclaration, allocator<BitFieldDeclaration>, vector_BitFieldDeclaration>;

#[cfg(feature = "torque_base")]
pub type __Cr_vector_Block_ptr___destroy_vector_5530a = vector___destroy_vector<
    *mut crate::src::torque::cfg::Block,
    allocator<*mut crate::src::torque::cfg::Block>,
    __Cr_vector_Block_ptr_27b0a,
>;

#[cfg(feature = "torque_base")]
pub type vector_Builtin_ptr___destroy_vector =
    vector___destroy_vector<*mut Builtin, allocator<*mut Builtin>, vector_Builtin_ptr>;

#[cfg(feature = "torque_base")]
pub type vector_ClassFieldExpression___destroy_vector =
    vector___destroy_vector<ClassFieldExpression, allocator<ClassFieldExpression>, vector_ClassFieldExpression>;

#[cfg(feature = "torque_base")]
pub type vector_ConditionalAnnotation___destroy_vector =
    vector___destroy_vector<ConditionalAnnotation, allocator<ConditionalAnnotation>, vector_ConditionalAnnotation>;

#[cfg(feature = "torque_base")]
pub type vector_Declarable_ptr___destroy_vector =
    vector___destroy_vector<*mut Declarable, allocator<*mut Declarable>, vector_Declarable_ptr>;

#[cfg(feature = "torque_base")]
pub type vector_Declaration_ptr___destroy_vector =
    vector___destroy_vector<*mut Declaration, allocator<*mut Declaration>, vector_Declaration_ptr>;

#[cfg(feature = "torque_base")]
pub type vector_DefinitionLocation___destroy_vector =
    vector___destroy_vector<DefinitionLocation, allocator<DefinitionLocation>, vector_DefinitionLocation>;

#[cfg(feature = "torque_base")]
pub type vector_EnumDescription___destroy_vector =
    vector___destroy_vector<EnumDescription, allocator<EnumDescription>, vector_EnumDescription>;

#[cfg(feature = "torque_base")]
pub type __Cr_vector_Entry___destroy_vector_25e97 =
    vector___destroy_vector<EnumDescription_Entry, allocator<EnumDescription_Entry>, __Cr_vector_Entry_27391>;

#[cfg(feature = "torque_base")]
pub type vector_EnumEntry___destroy_vector = vector___destroy_vector<EnumEntry, allocator<EnumEntry>, vector_EnumEntry>;

#[cfg(feature = "torque_base")]
pub type __Cr_vector_Expression_ptr___destroy_vector_324a8 = vector___destroy_vector<
    *mut crate::src::torque::ast::Expression,
    allocator<*mut crate::src::torque::ast::Expression>,
    __Cr_vector_Expression_ptr_8aae8,
>;

#[cfg(feature = "torque_base")]
pub type vector_Field___destroy_vector = vector___destroy_vector<Field, allocator<Field>, vector_Field>;

#[cfg(feature = "torque_base")]
pub type vector_GenericCallable_ptr___destroy_vector =
    vector___destroy_vector<*mut GenericCallable, allocator<*mut GenericCallable>, vector_GenericCallable_ptr>;

#[cfg(feature = "torque_base")]
pub type GenericParameters___destroy_vector =
    vector___destroy_vector<GenericParameter, allocator<GenericParameter>, GenericParameters>;

#[cfg(feature = "torque_base")]
pub type vector_GenericType_ptr___destroy_vector =
    vector___destroy_vector<*mut GenericType, allocator<*mut GenericType>, vector_GenericType_ptr>;

#[cfg(feature = "torque_base")]
pub type vector_KytheInlineMetadata___destroy_vector = vector___destroy_vector<
    GlobalContext_KytheInlineMetadata,
    allocator<GlobalContext_KytheInlineMetadata>,
    vector_KytheInlineMetadata,
>;

#[cfg(feature = "torque_base")]
pub type __Cr_vector_Identifier_ptr___destroy_vector_4d5e0 = vector___destroy_vector<
    *mut crate::src::torque::ast::Identifier,
    allocator<*mut crate::src::torque::ast::Identifier>,
    __Cr_vector_Identifier_ptr_91199,
>;

#[cfg(feature = "torque_base")]
pub type vector_Instruction___destroy_vector =
    vector___destroy_vector<Instruction, allocator<Instruction>, vector_Instruction>;

#[cfg(feature = "torque_base")]
pub type vector_Item___destroy_vector = vector___destroy_vector<Item, allocator<Item>, vector_Item>;

#[cfg(feature = "torque_base")]
pub type LabelAndTypesVector___destroy_vector =
    vector___destroy_vector<LabelAndTypes, allocator<LabelAndTypes>, LabelAndTypesVector>;

#[cfg(feature = "torque_base")]
pub type LabelDeclarationVector___destroy_vector =
    vector___destroy_vector<LabelDeclaration, allocator<LabelDeclaration>, LabelDeclarationVector>;

#[cfg(feature = "torque_base")]
pub type vector_Macro_ptr___destroy_vector =
    vector___destroy_vector<*mut Macro, allocator<*mut Macro>, vector_Macro_ptr>;

#[cfg(feature = "torque_base")]
pub type vector_MatchedInput___destroy_vector =
    vector___destroy_vector<MatchedInput, allocator<MatchedInput>, vector_MatchedInput>;

#[cfg(feature = "torque_base")]
pub type vector_Method_ptr___destroy_vector =
    vector___destroy_vector<*mut Method, allocator<*mut Method>, vector_Method_ptr>;

#[cfg(feature = "torque_base")]
pub type vector_NameAndExpression___destroy_vector =
    vector___destroy_vector<NameAndExpression, allocator<NameAndExpression>, vector_NameAndExpression>;

#[cfg(feature = "torque_base")]
pub type vector_NameAndTypeExpression___destroy_vector =
    vector___destroy_vector<NameAndTypeExpression, allocator<NameAndTypeExpression>, vector_NameAndTypeExpression>;

#[cfg(feature = "torque_base")]
pub type vector_Namespace_ptr___destroy_vector =
    vector___destroy_vector<*mut Namespace, allocator<*mut Namespace>, vector_Namespace_ptr>;

#[cfg(feature = "torque_base")]
pub type vector_ObjectSlotKind___destroy_vector =
    vector___destroy_vector<ObjectSlotKind, allocator<u8>, vector_ObjectSlotKind>;

#[cfg(feature = "torque_base")]
pub type vector_ParseResult___destroy_vector =
    vector___destroy_vector<ParseResult, allocator<ParseResult>, vector_ParseResult>;

#[cfg(feature = "torque_base")]
pub type vector_RuntimeFunction_ptr___destroy_vector =
    vector___destroy_vector<*mut RuntimeFunction, allocator<*mut RuntimeFunction>, vector_RuntimeFunction_ptr>;

#[cfg(feature = "torque_base")]
pub type vector_Signature___destroy_vector = vector___destroy_vector<Signature, allocator<Signature>, vector_Signature>;

#[cfg(feature = "torque_base")]
pub type vector_SourceId___destroy_vector = vector___destroy_vector<SourceId, allocator<SourceId>, vector_SourceId>;

#[cfg(feature = "torque_base")]
pub type vector_SourcePosition___destroy_vector =
    vector___destroy_vector<SourcePosition, allocator<SourcePosition>, vector_SourcePosition>;

#[cfg(feature = "torque_base")]
pub type __Cr_vector_Statement_ptr___destroy_vector_8c19c = vector___destroy_vector<
    *mut crate::src::torque::ast::Statement,
    allocator<*mut crate::src::torque::ast::Statement>,
    __Cr_vector_Statement_ptr_8e4f4,
>;

#[cfg(feature = "torque_base")]
pub type vector_StructFieldExpression___destroy_vector =
    vector___destroy_vector<StructFieldExpression, allocator<StructFieldExpression>, vector_StructFieldExpression>;

#[cfg(feature = "torque_base")]
pub type vector_Symbol_ptr___destroy_vector =
    vector___destroy_vector<*mut Symbol, allocator<*mut Symbol>, vector_Symbol_ptr>;

#[cfg(feature = "torque_base")]
pub type vector_TorqueMessage___destroy_vector =
    vector___destroy_vector<TorqueMessage, allocator<TorqueMessage>, vector_TorqueMessage>;

#[cfg(feature = "torque_base")]
pub type vector_TryHandler_ptr___destroy_vector =
    vector___destroy_vector<*mut TryHandler, allocator<*mut TryHandler>, vector_TryHandler_ptr>;

#[cfg(feature = "torque_base")]
pub type vector_TypeAlias_ptr___destroy_vector =
    vector___destroy_vector<*mut TypeAlias, allocator<*mut TypeAlias>, vector_TypeAlias_ptr>;

#[cfg(feature = "torque_base")]
pub type vector_TypeChecker___destroy_vector =
    vector___destroy_vector<TypeChecker, allocator<TypeChecker>, vector_TypeChecker>;

#[cfg(feature = "torque_base")]
pub type vector_TypeConstraint___destroy_vector =
    vector___destroy_vector<TypeConstraint, allocator<TypeConstraint>, vector_TypeConstraint>;

#[cfg(feature = "torque_base")]
pub type vector_TypeExpression_ptr___destroy_vector =
    vector___destroy_vector<*mut TypeExpression, allocator<*mut TypeExpression>, vector_TypeExpression_ptr>;

#[cfg(feature = "torque_base")]
pub type vector_TypeswitchCase___destroy_vector =
    vector___destroy_vector<TypeswitchCase, allocator<TypeswitchCase>, vector_TypeswitchCase>;

#[cfg(feature = "torque_base")]
pub type vector_Value_ptr___destroy_vector = vector___destroy_vector<
    *mut crate::src::torque::declarable::Value,
    allocator<*mut crate::src::torque::declarable::Value>,
    vector_Value_ptr,
>;

#[cfg(feature = "torque_base")]
pub type vector_VisitResult___destroy_vector =
    vector___destroy_vector<VisitResult, allocator<VisitResult>, vector_VisitResult>;

#[cfg(feature = "torque_base")]
pub type vector_Parameter___destroy_vector =
    vector___destroy_vector<Function_Parameter, allocator<Function_Parameter>, vector_Parameter>;

#[cfg(feature = "torque_base")]
pub type vector_TemplateParameter___destroy_vector =
    vector___destroy_vector<TemplateParameter, allocator<TemplateParameter>, vector_TemplateParameter>;

#[cfg(feature = "torque_base")]
pub type JsonArray___destroy_vector = vector___destroy_vector<
    crate::src::torque::ls::json::JsonValue,
    allocator<crate::src::torque::ls::json::JsonValue>,
    JsonArray,
>;

#[cfg(feature = "unittests")]
pub type vector_BreakPoint___destroy_vector =
    vector___destroy_vector<BreakHandler_BreakPoint, allocator<BreakHandler_BreakPoint>, vector_BreakPoint>;

#[cfg(feature = "unittests")]
pub type vector_BreakpointValues___destroy_vector = vector___destroy_vector<
    CollectValuesBreakHandler_BreakpointValues,
    allocator<CollectValuesBreakHandler_BreakpointValues>,
    vector_BreakpointValues,
>;

#[cfg(feature = "v8")]
pub type vector_BigUnit___destroy_vector =
    vector___destroy_vector<CompilationUnitQueues_BigUnit, allocator<CompilationUnitQueues_BigUnit>, vector_BigUnit>;

#[cfg(feature = "v8")]
pub type vector_NonblockingPriorityUnit___destroy_vector = vector___destroy_vector<
    CompilationUnitQueues_NonblockingPriorityUnit,
    allocator<CompilationUnitQueues_NonblockingPriorityUnit>,
    vector_NonblockingPriorityUnit,
>;

#[cfg(feature = "v8")]
pub type vector_EntryBuilder___destroy_vector = vector___destroy_vector<
    DebugSideTableBuilder_EntryBuilder,
    allocator<DebugSideTableBuilder_EntryBuilder>,
    vector_EntryBuilder,
>;

#[cfg(feature = "unittests")]
pub type vector_DebugSideTableEntry___destroy_vector =
    vector___destroy_vector<DebugSideTableEntry, allocator<DebugSideTableEntry>, vector_DebugSideTableEntry>;

#[cfg(feature = "v8")]
pub type vector_WeakScriptHandle___destroy_vector =
    vector___destroy_vector<WeakScriptHandle, allocator<WeakScriptHandle>, vector_WeakScriptHandle>;

#[cfg(feature = "v8")]
pub type vector_NameMap___destroy_vector =
    vector___destroy_vector<AdaptiveMap<WireBytesRef>, allocator<AdaptiveMap<WireBytesRef>>, vector_NameMap>;

#[cfg(feature = "v8")]
pub type vector_CanonicalTypeIndex___destroy_vector =
    vector___destroy_vector<CanonicalTypeIndex, allocator<CanonicalTypeIndex>, vector_CanonicalTypeIndex>;

#[cfg(feature = "v8")]
pub type vector_CustomSectionOffset___destroy_vector =
    vector___destroy_vector<CustomSectionOffset, allocator<CustomSectionOffset>, vector_CustomSectionOffset>;

#[cfg(feature = "v8")]
pub type vector_CachedDebuggingCode___destroy_vector = vector___destroy_vector<
    DebugInfoImpl_CachedDebuggingCode,
    allocator<DebugInfoImpl_CachedDebuggingCode>,
    vector_CachedDebuggingCode,
>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Entry___destroy_vector_05907 =
    vector___destroy_vector<DebugSideTable_Entry, allocator<DebugSideTable_Entry>, __Cr_vector_Entry_37bb5>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Value___destroy_vector_ec0e7 =
    vector___destroy_vector<DebugSideTable_Entry_Value, allocator<DebugSideTable_Entry_Value>, __Cr_vector_Value_ee7f6>;

#[cfg(feature = "v8")]
pub type vector_DeserializationUnit___destroy_vector =
    vector___destroy_vector<DeserializationUnit, allocator<DeserializationUnit>, vector_DeserializationUnit>;

#[cfg(feature = "unittests")]
pub type vector_FuzzBinopOp___destroy_vector =
    vector___destroy_vector<FuzzBinopOp, allocator<FuzzBinopOp>, vector_FuzzBinopOp>;

#[cfg(feature = "unittests")]
pub type vector_FuzzExtMulPairwiseTree___destroy_vector =
    vector___destroy_vector<FuzzExtMulPairwiseTree, allocator<FuzzExtMulPairwiseTree>, vector_FuzzExtMulPairwiseTree>;

#[cfg(feature = "testing")]
pub type GlobalTrace___destroy_vector =
    vector___destroy_vector<GlobalTraceEntry, allocator<GlobalTraceEntry>, GlobalTrace>;

#[cfg(feature = "v8")]
pub type vector_InliningTree_ptr___destroy_vector =
    vector___destroy_vector<*mut InliningTree, allocator<*mut InliningTree>, vector_InliningTree_ptr>;

#[cfg(feature = "testing")]
pub type __Cr_vector_Entry___destroy_vector_9f83e = vector___destroy_vector<
    InstructionStatistics_Entry,
    allocator<InstructionStatistics_Entry>,
    __Cr_vector_Entry_eddd7,
>;

#[cfg(feature = "v8")]
pub type __Cr_vector_LabelInfo___destroy_vector_916a1 = vector___destroy_vector<
    crate::src::wasm::string_builder_multiline::LabelInfo,
    allocator<crate::src::wasm::string_builder_multiline::LabelInfo>,
    __Cr_vector_LabelInfo_450ce,
>;

#[cfg(feature = "v8")]
pub type vector_LiftoffVarState___destroy_vector =
    vector___destroy_vector<LiftoffVarState, allocator<LiftoffVarState>, vector_LiftoffVarState>;

#[cfg(feature = "testing")]
pub type MemoryTrace___destroy_vector =
    vector___destroy_vector<MemoryTraceEntry, allocator<MemoryTraceEntry>, MemoryTrace>;

#[cfg(feature = "v8")]
pub type vector_ModuleTypeIndex___destroy_vector =
    vector___destroy_vector<ModuleTypeIndex, allocator<ModuleTypeIndex>, vector_ModuleTypeIndex>;

#[cfg(feature = "v8")]
pub type vector_Line___destroy_vector =
    vector___destroy_vector<MultiLineStringBuilder_Line, allocator<MultiLineStringBuilder_Line>, vector_Line>;

#[cfg(feature = "v8")]
pub type vector_CodeSpaceData___destroy_vector =
    vector___destroy_vector<NativeModule_CodeSpaceData, allocator<NativeModule_CodeSpaceData>, vector_CodeSpaceData>;

#[cfg(feature = "unittests")]
pub type vector_Nullability___destroy_vector =
    vector___destroy_vector<Nullability, allocator<bool>, vector_Nullability>;

#[cfg(feature = "v8")]
pub type vector_RecGroup___destroy_vector =
    vector___destroy_vector<OffsetsProvider_RecGroup, allocator<OffsetsProvider_RecGroup>, vector_RecGroup>;

#[cfg(feature = "v8")]
pub type vector_TypeDefinition___destroy_vector =
    vector___destroy_vector<TypeDefinition, allocator<TypeDefinition>, vector_TypeDefinition>;

#[cfg(feature = "v8")]
pub type vector_UnpublishedWasmCode___destroy_vector =
    vector___destroy_vector<UnpublishedWasmCode, allocator<UnpublishedWasmCode>, vector_UnpublishedWasmCode>;

#[cfg(feature = "v8")]
pub type vector_ValueType___destroy_vector = vector___destroy_vector<ValueType, allocator<ValueType>, vector_ValueType>;

#[cfg(feature = "v8")]
pub type vector_WasmCode_ptr___destroy_vector =
    vector___destroy_vector<*mut WasmCode, allocator<*mut WasmCode>, vector_WasmCode_ptr>;

#[cfg(feature = "unittests")]
pub type vector_WasmCodeRange___destroy_vector =
    vector___destroy_vector<WasmCodeRange, allocator<WasmCodeRange>, vector_WasmCodeRange>;

#[cfg(feature = "v8")]
pub type vector_WasmCompilationResult___destroy_vector =
    vector___destroy_vector<WasmCompilationResult, allocator<WasmCompilationResult>, vector_WasmCompilationResult>;

#[cfg(feature = "v8")]
pub type vector_WasmCompilationUnit___destroy_vector =
    vector___destroy_vector<WasmCompilationUnit, allocator<WasmCompilationUnit>, vector_WasmCompilationUnit>;

#[cfg(feature = "v8")]
pub type vector_WasmDataSegment___destroy_vector =
    vector___destroy_vector<WasmDataSegment, allocator<WasmDataSegment>, vector_WasmDataSegment>;

#[cfg(feature = "v8")]
pub type vector_WasmElemSegment___destroy_vector =
    vector___destroy_vector<WasmElemSegment, allocator<WasmElemSegment>, vector_WasmElemSegment>;

#[cfg(feature = "v8")]
pub type vector_WasmExport___destroy_vector =
    vector___destroy_vector<WasmExport, allocator<WasmExport>, vector_WasmExport>;

#[cfg(feature = "v8")]
pub type vector_WasmFunction___destroy_vector =
    vector___destroy_vector<WasmFunction, allocator<WasmFunction>, vector_WasmFunction>;

#[cfg(feature = "v8")]
pub type vector_WasmFunctionBuilder_ptr___destroy_vector = vector___destroy_vector<
    *mut WasmFunctionBuilder,
    allocator<*mut WasmFunctionBuilder>,
    vector_WasmFunctionBuilder_ptr,
>;

#[cfg(feature = "v8")]
pub type vector_WasmGlobal___destroy_vector =
    vector___destroy_vector<WasmGlobal, allocator<WasmGlobal>, vector_WasmGlobal>;

#[cfg(feature = "v8")]
pub type vector_WasmImport___destroy_vector =
    vector___destroy_vector<WasmImport, allocator<WasmImport>, vector_WasmImport>;

#[cfg(feature = "v8")]
pub type vector_WasmInitExpr___destroy_vector =
    vector___destroy_vector<WasmInitExpr, allocator<WasmInitExpr>, vector_WasmInitExpr>;

#[cfg(feature = "v8")]
pub type vector_WasmMemory___destroy_vector =
    vector___destroy_vector<WasmMemory, allocator<WasmMemory>, vector_WasmMemory>;

#[cfg(feature = "v8")]
pub type vector_WasmStringRefLiteral___destroy_vector =
    vector___destroy_vector<WasmStringRefLiteral, allocator<WasmStringRefLiteral>, vector_WasmStringRefLiteral>;

#[cfg(feature = "v8")]
pub type vector_WasmTable___destroy_vector = vector___destroy_vector<WasmTable, allocator<WasmTable>, vector_WasmTable>;

#[cfg(feature = "v8")]
pub type vector_WasmTag___destroy_vector = vector___destroy_vector<WasmTag, allocator<WasmTag>, vector_WasmTag>;

#[cfg(feature = "unittests")]
pub type vector_WasmValue___destroy_vector = vector___destroy_vector<WasmValue, allocator<WasmValue>, vector_WasmValue>;

#[cfg(feature = "v8")]
pub type vector_WireBytesRef___destroy_vector =
    vector___destroy_vector<WireBytesRef, allocator<WireBytesRef>, vector_WireBytesRef>;

#[cfg(feature = "unittests")]
pub type vector_ArrayType___destroy_vector = vector___destroy_vector<ArrayType, allocator<ArrayType>, vector_ArrayType>;

#[cfg(feature = "unittests")]
pub type vector_FieldType___destroy_vector = vector___destroy_vector<FieldType, allocator<FieldType>, vector_FieldType>;

#[cfg(feature = "unittests")]
pub type vector_FunctionType___destroy_vector =
    vector___destroy_vector<FunctionType, allocator<FunctionType>, vector_FunctionType>;

#[cfg(feature = "unittests")]
pub type vector_Module___destroy_vector = vector___destroy_vector<
    crate::test_::unittests::wasm::type_canonicalization_fuzztest::Module,
    allocator<crate::test_::unittests::wasm::type_canonicalization_fuzztest::Module>,
    vector_Module,
>;

#[cfg(feature = "unittests")]
pub type vector_NumType___destroy_vector = vector___destroy_vector<NumType, allocator<NumType>, vector_NumType>;

#[cfg(feature = "unittests")]
pub type vector_RecursionGroup___destroy_vector =
    vector___destroy_vector<RecursionGroup, allocator<RecursionGroup>, vector_RecursionGroup>;

#[cfg(feature = "unittests")]
pub type vector_RefType___destroy_vector = vector___destroy_vector<RefType, allocator<RefType>, vector_RefType>;

#[cfg(feature = "unittests")]
pub type vector_StructType___destroy_vector =
    vector___destroy_vector<StructType, allocator<StructType>, vector_StructType>;

#[cfg(feature = "unittests")]
pub type vector_SubType___destroy_vector = vector___destroy_vector<SubType, allocator<SubType>, vector_SubType>;

#[cfg(feature = "unittests")]
pub type vector_ValType___destroy_vector = vector___destroy_vector<ValType, allocator<ValType>, vector_ValType>;

#[cfg(feature = "v8")]
pub type vector_06e0___destroy_vector = vector___destroy_vector<
    GarbageCollectionFullMainThreadIncrementalMark,
    allocator<GarbageCollectionFullMainThreadIncrementalMark>,
    vector_06e0,
>;

#[cfg(feature = "v8")]
pub type vector_2f5f___destroy_vector = vector___destroy_vector<
    GarbageCollectionFullMainThreadIncrementalSweep,
    allocator<GarbageCollectionFullMainThreadIncrementalSweep>,
    vector_2f5f,
>;

#[cfg(feature = "cctest")]
pub type vector_ContextId___destroy_vector =
    vector___destroy_vector<Recorder_ContextId, allocator<Recorder_ContextId>, vector_ContextId>;

#[cfg(feature = "unittests")]
pub type vector_WasmModuleCompiled___destroy_vector =
    vector___destroy_vector<WasmModuleCompiled, allocator<WasmModuleCompiled>, vector_WasmModuleCompiled>;

#[cfg(feature = "unittests")]
pub type vector_WasmModuleDecoded___destroy_vector =
    vector___destroy_vector<WasmModuleDecoded, allocator<WasmModuleDecoded>, vector_WasmModuleDecoded>;

#[cfg(feature = "unittests")]
pub type vector_WasmModuleInstantiated___destroy_vector =
    vector___destroy_vector<WasmModuleInstantiated, allocator<WasmModuleInstantiated>, vector_WasmModuleInstantiated>;

#[cfg(feature = "v8")]
pub type vector_DelayedEntry___destroy_vector = vector___destroy_vector<
    DefaultForegroundTaskRunner_DelayedEntry,
    allocator<DefaultForegroundTaskRunner_DelayedEntry>,
    vector_DelayedEntry,
>;

#[cfg(feature = "v8")]
pub type vector_WorkerThread_ptr___destroy_vector = vector___destroy_vector<
    *mut DefaultWorkerThreadsTaskRunner_WorkerThread,
    allocator<*mut DefaultWorkerThreadsTaskRunner_WorkerThread>,
    vector_WorkerThread_ptr,
>;

#[cfg(feature = "v8")]
pub type vector_Sampler_ptr___destroy_vector =
    vector___destroy_vector<*mut Sampler, allocator<*mut Sampler>, vector_Sampler_ptr>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_Segment___destroy_vector_54341 =
    vector___destroy_vector<ErrorSupport_Segment, allocator<ErrorSupport_Segment>, __Cr_vector_Segment_cdbb0>;

#[cfg(feature = "v8")]
pub type vector_EnvelopeEncoder___destroy_vector =
    vector___destroy_vector<EnvelopeEncoder, allocator<EnvelopeEncoder>, vector_EnvelopeEncoder>;

#[cfg(feature = "v8")]
pub type vector_EntryMirror___destroy_vector =
    vector___destroy_vector<EntryMirror, allocator<EntryMirror>, vector_EntryMirror>;

#[cfg(feature = "v8")]
pub type vector_DisassemblyChunk___destroy_vector =
    vector___destroy_vector<DisassemblyChunk, allocator<DisassemblyChunk>, vector_DisassemblyChunk>;

#[cfg(feature = "v8")]
pub type vector_InternalPropertyMirror___destroy_vector =
    vector___destroy_vector<InternalPropertyMirror, allocator<InternalPropertyMirror>, vector_InternalPropertyMirror>;

#[cfg(feature = "v8")]
pub type vector_PrivatePropertyMirror___destroy_vector =
    vector___destroy_vector<PrivatePropertyMirror, allocator<PrivatePropertyMirror>, vector_PrivatePropertyMirror>;

#[cfg(feature = "v8")]
pub type vector_PropertyMirror___destroy_vector =
    vector___destroy_vector<PropertyMirror, allocator<PropertyMirror>, vector_PropertyMirror>;

#[cfg(feature = "v8")]
pub type vector_String16___destroy_vector = vector___destroy_vector<String16, allocator<String16>, vector_String16>;

#[cfg(feature = "v8")]
pub type vector_HeapSnapshotTask_ptr___destroy_vector = vector___destroy_vector<
    *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
    allocator<*mut V8HeapProfilerAgentImpl_HeapSnapshotTask>,
    vector_HeapSnapshotTask_ptr,
>;

#[cfg(feature = "v8")]
pub type vector_ProfileDescriptor___destroy_vector = vector___destroy_vector<
    V8ProfilerAgentImpl_ProfileDescriptor,
    allocator<V8ProfilerAgentImpl_ProfileDescriptor>,
    vector_ProfileDescriptor,
>;

#[cfg(feature = "v8")]
pub type vector_V8StackFrame___destroy_vector =
    vector___destroy_vector<V8StackFrame, allocator<V8StackFrame>, vector_V8StackFrame>;

#[cfg(feature = "v8")]
pub type vector_V8StackTraceId___destroy_vector =
    vector___destroy_vector<V8StackTraceId, allocator<V8StackTraceId>, vector_V8StackTraceId>;

#[cfg(feature = "v8")]
pub type vector_V8URLBreakpoint___destroy_vector =
    vector___destroy_vector<V8URLBreakpoint, allocator<V8URLBreakpoint>, vector_V8URLBreakpoint>;

#[cfg(feature = "v8")]
pub type vector_ContainerState___destroy_vector = vector___destroy_vector<
    ValueParserHandler_ContainerState,
    allocator<ValueParserHandler_ContainerState>,
    vector_ContainerState,
>;

#[cfg(feature = "v8")]
pub type vector_DictionaryValue_ptr___destroy_vector =
    vector___destroy_vector<*mut DictionaryValue, allocator<*mut DictionaryValue>, vector_DictionaryValue_ptr>;

#[cfg(feature = "v8")]
pub type vector_fn___destroy_vector = vector___destroy_vector<
    Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>,
    allocator<Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>>,
    vector_fn,
>;

pub type vector_void_ptr___destroy_vector =
    vector___destroy_vector<*mut rt::c_void, allocator<*mut rt::c_void>, vector_void_ptr>;

impl<_Tp: Copy, _Allocator: Copy, T: Copy> vector___destroy_vector<_Tp, _Allocator, T> {
    #[inline]
    pub unsafe fn new(__vec: *mut T) -> Self { Self { __vec_: __vec, _of: std::marker::PhantomData } }
}

impl<_Tp: Copy> vector___destroy_vector<_Tp, allocator<_Tp>, __Cr_vector_a38e9<_Tp, allocator<_Tp>>> {
    #[inline]
    pub unsafe fn __Cr_call_26713(this: *mut Self) {
        if !__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr(&raw mut (*(*this).__vec_).__layout_)
            .is_null()
        {
            __Cr_vector_a38e9::<_Tp, allocator<_Tp>>::__Cr_clear_b473f((*this).__vec_);
            allocator_traits::<allocator<_Tp>>::__Cr_deallocate_T_T_usize_3a201(
                __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                __Cr_vector_a38e9::<_Tp, allocator<_Tp>>::capacity((*this).__vec_),
            );
        }
    }

    #[inline]
    pub unsafe fn __Cr_call_72f33(this: *mut Self) {
        if !__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr(&raw mut (*(*this).__vec_).__layout_)
            .is_null()
        {
            __Cr_vector_a38e9::<_Tp, allocator<_Tp>>::__Cr_clear_b473f((*this).__vec_);
            allocator_traits::<allocator<_Tp>>::__Cr_deallocate_T_T_usize_80f13(
                __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                __Cr_vector_a38e9::<_Tp, allocator<_Tp>>::capacity((*this).__vec_),
            );
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_call_8d2d9<T: Copy>(this: *mut Self) {
        if !__Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr(&raw mut (*(*this).__vec_).__layout_)
            .is_null()
        {
            __Cr_vector_a38e9::<_Tp, allocator<_Tp>>::__Cr_clear_98a45::<T>((*this).__vec_);
            allocator_traits::<allocator<_Tp>>::__Cr_deallocate_T_T_usize_3a201(
                __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __Cr___vector_layout_98835::<_Tp, allocator<_Tp>>::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                __Cr_vector_a38e9::<_Tp, allocator<_Tp>>::capacity((*this).__vec_),
            );
        }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    vector___destroy_vector<
        BasicPersistent<T, StrongPersistentPolicy>,
        allocator<BasicPersistent<T, StrongPersistentPolicy>>,
        __Cr_vector_a38e9<
            BasicPersistent<T, StrongPersistentPolicy>,
            allocator<BasicPersistent<T, StrongPersistentPolicy>>,
        >,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_call_8388b(this: *mut Self) {
        if !__Cr___vector_layout_98835::<
            BasicPersistent<T, StrongPersistentPolicy>,
            allocator<BasicPersistent<T, StrongPersistentPolicy>>,
        >::__begin_ptr(&raw mut (*(*this).__vec_).__layout_)
        .is_null()
        {
            __Cr_vector_a38e9::<
                BasicPersistent<T, StrongPersistentPolicy>,
                allocator<BasicPersistent<T, StrongPersistentPolicy>>,
            >::__Cr_clear_ab82d((*this).__vec_);
            allocator_traits::<allocator<BasicPersistent<T, StrongPersistentPolicy>>>::__Cr_deallocate_T_T_usize_3a201(
                __Cr___vector_layout_98835::<
                    BasicPersistent<T, StrongPersistentPolicy>,
                    allocator<BasicPersistent<T, StrongPersistentPolicy>>,
                >::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __Cr___vector_layout_98835::<
                    BasicPersistent<T, StrongPersistentPolicy>,
                    allocator<BasicPersistent<T, StrongPersistentPolicy>>,
                >::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                __Cr_vector_a38e9::<
                    BasicPersistent<T, StrongPersistentPolicy>,
                    allocator<BasicPersistent<T, StrongPersistentPolicy>>,
                >::capacity((*this).__vec_),
            );
        }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    vector___destroy_vector<
        BasicPersistent<T, WeakPersistentPolicy>,
        allocator<BasicPersistent<T, WeakPersistentPolicy>>,
        __Cr_vector_a38e9<
            BasicPersistent<T, WeakPersistentPolicy>,
            allocator<BasicPersistent<T, WeakPersistentPolicy>>,
        >,
    >
{
    #[inline]
    pub unsafe fn __Cr_call_e7767(this: *mut Self) {
        if !__Cr___vector_layout_98835::<
            BasicPersistent<T, WeakPersistentPolicy>,
            allocator<BasicPersistent<T, WeakPersistentPolicy>>,
        >::__begin_ptr(&raw mut (*(*this).__vec_).__layout_)
        .is_null()
        {
            __Cr_vector_a38e9::<
                BasicPersistent<T, WeakPersistentPolicy>,
                allocator<BasicPersistent<T, WeakPersistentPolicy>>,
            >::__Cr_clear_83965((*this).__vec_);
            allocator_traits::<allocator<BasicPersistent<T, WeakPersistentPolicy>>>::__Cr_deallocate_T_T_usize_3a201(
                __Cr___vector_layout_98835::<
                    BasicPersistent<T, WeakPersistentPolicy>,
                    allocator<BasicPersistent<T, WeakPersistentPolicy>>,
                >::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __Cr___vector_layout_98835::<
                    BasicPersistent<T, WeakPersistentPolicy>,
                    allocator<BasicPersistent<T, WeakPersistentPolicy>>,
                >::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                __Cr_vector_a38e9::<
                    BasicPersistent<T, WeakPersistentPolicy>,
                    allocator<BasicPersistent<T, WeakPersistentPolicy>>,
                >::capacity((*this).__vec_),
            );
        }
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    vector___destroy_vector<
        DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        __Cr_vector_a38e9<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn __Cr_call_a0b0d(this: *mut Self) {
        if !__Cr___vector_layout_98835::<
            DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
            allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        >::__begin_ptr(&raw mut (*(*this).__vec_).__layout_)
        .is_null()
        {
            __Cr_vector_a38e9::<
                DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
                allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
            >::__Cr_clear_74d3f((*this).__vec_);
            allocator_traits::<allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>>::__Cr_deallocate_T_T_usize_3a201(__Cr___vector_layout_98835::<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>, allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>>::__alloc(&raw mut (*(*this).__vec_).__layout_), __Cr___vector_layout_98835::<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>, allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>>::__begin_ptr(&raw mut (*(*this).__vec_).__layout_), __Cr_vector_a38e9::<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>, allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>>::capacity((*this).__vec_));
        }
    }
}

impl<T: Copy>
    vector___destroy_vector<
        __Cr_list_f801f<T, allocator<T>>,
        allocator<__Cr_list_f801f<T, allocator<T>>>,
        __Cr_vector_a38e9<__Cr_list_f801f<T, allocator<T>>, allocator<__Cr_list_f801f<T, allocator<T>>>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_call_d3beb(this: *mut Self) {
        if !__Cr___vector_layout_98835::<__Cr_list_f801f<T, allocator<T>>, allocator<__Cr_list_f801f<T, allocator<T>>>>::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            __Cr_vector_a38e9::<__Cr_list_f801f<T, allocator<T>>, allocator<__Cr_list_f801f<T, allocator<T>>>>::__Cr_clear_b649b((*this).__vec_);
            allocator_traits::<allocator<__Cr_list_f801f<T, allocator<T>>>>::__Cr_deallocate_T_T_usize_3a201(__Cr___vector_layout_98835::<__Cr_list_f801f<T, allocator<T>>, allocator<__Cr_list_f801f<T, allocator<T>>>>::__alloc(&raw mut (*(*this).__vec_).__layout_), __Cr___vector_layout_98835::<__Cr_list_f801f<T, allocator<T>>, allocator<__Cr_list_f801f<T, allocator<T>>>>::__begin_ptr(&raw mut (*(*this).__vec_).__layout_), __Cr_vector_a38e9::<__Cr_list_f801f<T, allocator<T>>, allocator<__Cr_list_f801f<T, allocator<T>>>>::capacity((*this).__vec_));
        }
    }
}

impl<T: Copy>
    vector___destroy_vector<
        pair<basic_string<i8>, T>,
        allocator<pair<basic_string<i8>, T>>,
        __Cr_vector_a38e9<pair<basic_string<i8>, T>, allocator<pair<basic_string<i8>, T>>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_call_52cf7(this: *mut Self) {
        if !__Cr___vector_layout_98835::<pair<basic_string<i8>, T>, allocator<pair<basic_string<i8>, T>>>::__begin_ptr(
            &raw mut (*(*this).__vec_).__layout_,
        )
        .is_null()
        {
            __Cr_vector_a38e9::<pair<basic_string<i8>, T>, allocator<pair<basic_string<i8>, T>>>::__Cr_clear_198a7(
                (*this).__vec_,
            );
            allocator_traits::<allocator<pair<basic_string<i8>, T>>>::__Cr_deallocate_T_T_usize_3a201(__Cr___vector_layout_98835::<pair<basic_string<i8>, T>, allocator<pair<basic_string<i8>, T>>>::__alloc(&raw mut (*(*this).__vec_).__layout_), __Cr___vector_layout_98835::<pair<basic_string<i8>, T>, allocator<pair<basic_string<i8>, T>>>::__begin_ptr(&raw mut (*(*this).__vec_).__layout_), __Cr_vector_a38e9::<pair<basic_string<i8>, T>, allocator<pair<basic_string<i8>, T>>>::capacity((*this).__vec_));
        }
    }
}

impl vector_pair_string_string___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_51fb6(this: *mut Self) {
        if !__vector_layout_3c0c::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_pair_string_string::__Cr_clear_cca5c((*this).__vec_);
            allocator_traits::<allocator<pair_const_string_const_string>>::__Cr_deallocate_T_T_usize_80f13(
                __vector_layout_3c0c::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_3c0c::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_pair_string_string::capacity((*this).__vec_),
            );
        }
    }
}

impl<T: Copy, U: Copy>
    vector___destroy_vector<
        shared_ptr<T, U>,
        allocator<shared_ptr<T, U>>,
        __Cr_vector_a38e9<shared_ptr<T, U>, allocator<shared_ptr<T, U>>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_call_0bd6b(this: *mut Self) {
        if !__Cr___vector_layout_98835::<shared_ptr<T, U>, allocator<shared_ptr<T, U>>>::__begin_ptr(
            &raw mut (*(*this).__vec_).__layout_,
        )
        .is_null()
        {
            __Cr_vector_a38e9::<shared_ptr<T, U>, allocator<shared_ptr<T, U>>>::__Cr_clear_ba729((*this).__vec_);
            allocator_traits::<allocator<shared_ptr<T, U>>>::__Cr_deallocate_T_T_usize_3a201(
                __Cr___vector_layout_98835::<shared_ptr<T, U>, allocator<shared_ptr<T, U>>>::__alloc(
                    &raw mut (*(*this).__vec_).__layout_,
                ),
                __Cr___vector_layout_98835::<shared_ptr<T, U>, allocator<shared_ptr<T, U>>>::__begin_ptr(
                    &raw mut (*(*this).__vec_).__layout_,
                ),
                __Cr_vector_a38e9::<shared_ptr<T, U>, allocator<shared_ptr<T, U>>>::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_string___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_5d0fe(this: *mut Self) {
        if !__vector_layout_string_allocator_string::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_string::__Cr_clear_34037((*this).__vec_);
            allocator_traits_allocator_string::__Cr_deallocate_T_T_usize_80f13(
                __vector_layout_string_allocator_string::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_string_allocator_string::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_string::capacity((*this).__vec_),
            );
        }
    }
}

impl<T: Copy>
    vector___destroy_vector<
        __Cr_unique_ptr_80a71<[T; 0], *mut T>,
        allocator<__Cr_unique_ptr_80a71<[T; 0], *mut T>>,
        __Cr_vector_a38e9<__Cr_unique_ptr_80a71<[T; 0], *mut T>, allocator<__Cr_unique_ptr_80a71<[T; 0], *mut T>>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_call_377ed(this: *mut Self) {
        if !__Cr___vector_layout_98835::<
            __Cr_unique_ptr_80a71<[T; 0], *mut T>,
            allocator<__Cr_unique_ptr_80a71<[T; 0], *mut T>>,
        >::__begin_ptr(&raw mut (*(*this).__vec_).__layout_)
        .is_null()
        {
            __Cr_vector_a38e9::<__Cr_unique_ptr_80a71<[T; 0], *mut T>, allocator<__Cr_unique_ptr_80a71<[T; 0], *mut T>>>::__Cr_clear_57daf((*this).__vec_);
            allocator_traits::<allocator<__Cr_unique_ptr_80a71<[T; 0], *mut T>>>::__Cr_deallocate_T_T_usize_3a201(
                __Cr___vector_layout_98835::<
                    __Cr_unique_ptr_80a71<[T; 0], *mut T>,
                    allocator<__Cr_unique_ptr_80a71<[T; 0], *mut T>>,
                >::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __Cr___vector_layout_98835::<
                    __Cr_unique_ptr_80a71<[T; 0], *mut T>,
                    allocator<__Cr_unique_ptr_80a71<[T; 0], *mut T>>,
                >::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                __Cr_vector_a38e9::<
                    __Cr_unique_ptr_80a71<[T; 0], *mut T>,
                    allocator<__Cr_unique_ptr_80a71<[T; 0], *mut T>>,
                >::capacity((*this).__vec_),
            );
        }
    }
}

impl<T: Copy>
    vector___destroy_vector<
        __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
        allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        __Cr_vector_a38e9<
            __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
            allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn __Cr_call_b35a7(this: *mut Self) {
        if !__Cr___vector_layout_98835::<
            __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
            allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >::__begin_ptr(&raw mut (*(*this).__vec_).__layout_)
        .is_null()
        {
            __Cr_vector_a38e9::<
                __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
                allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            >::__Cr_clear_daa23((*this).__vec_);
            allocator_traits::<allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>::__Cr_deallocate_T_T_usize_3a201(__Cr___vector_layout_98835::<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>, allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>::__alloc(&raw mut (*(*this).__vec_).__layout_), __Cr___vector_layout_98835::<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>, allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>::__begin_ptr(&raw mut (*(*this).__vec_).__layout_), __Cr_vector_a38e9::<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>, allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>::capacity((*this).__vec_));
        }
    }
}

impl<T: Copy>
    vector___destroy_vector<
        __Cr_vector_a38e9<T, allocator<T>>,
        allocator<__Cr_vector_a38e9<T, allocator<T>>>,
        __Cr_vector_a38e9<__Cr_vector_a38e9<T, allocator<T>>, allocator<__Cr_vector_a38e9<T, allocator<T>>>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_call_ed605(this: *mut Self) {
        if !__Cr___vector_layout_98835::<
            __Cr_vector_a38e9<T, allocator<T>>,
            allocator<__Cr_vector_a38e9<T, allocator<T>>>,
        >::__begin_ptr(&raw mut (*(*this).__vec_).__layout_)
        .is_null()
        {
            __Cr_vector_a38e9::<__Cr_vector_a38e9<T, allocator<T>>, allocator<__Cr_vector_a38e9<T, allocator<T>>>>::__Cr_clear_ebba5((*this).__vec_);
            allocator_traits::<allocator<__Cr_vector_a38e9<T, allocator<T>>>>::__Cr_deallocate_T_T_usize_3a201(__Cr___vector_layout_98835::<__Cr_vector_a38e9<T, allocator<T>>, allocator<__Cr_vector_a38e9<T, allocator<T>>>>::__alloc(&raw mut (*(*this).__vec_).__layout_), __Cr___vector_layout_98835::<__Cr_vector_a38e9<T, allocator<T>>, allocator<__Cr_vector_a38e9<T, allocator<T>>>>::__begin_ptr(&raw mut (*(*this).__vec_).__layout_), __Cr_vector_a38e9::<__Cr_vector_a38e9<T, allocator<T>>, allocator<__Cr_vector_a38e9<T, allocator<T>>>>::capacity((*this).__vec_));
        }
    }
}

#[cfg(feature = "testing")]
impl<T: Copy, U: Copy>
    vector___destroy_vector<
        ParameterizedTestSuiteInfo_InstantiationInfo<T, U>,
        allocator<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>,
        __Cr_vector_a38e9<
            ParameterizedTestSuiteInfo_InstantiationInfo<T, U>,
            allocator<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>,
        >,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_call_07531(this: *mut Self) {
        if !__Cr___vector_layout_98835::<
            ParameterizedTestSuiteInfo_InstantiationInfo<T, U>,
            allocator<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>,
        >::__begin_ptr(&raw mut (*(*this).__vec_).__layout_)
        .is_null()
        {
            __Cr_vector_a38e9::<
                ParameterizedTestSuiteInfo_InstantiationInfo<T, U>,
                allocator<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>,
            >::__Cr_clear_190c7((*this).__vec_);
            allocator_traits::<allocator<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>>::__Cr_deallocate_T_T_usize_3a201(__Cr___vector_layout_98835::<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>, allocator<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>>::__alloc(&raw mut (*(*this).__vec_).__layout_), __Cr___vector_layout_98835::<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>, allocator<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>>::__begin_ptr(&raw mut (*(*this).__vec_).__layout_), __Cr_vector_a38e9::<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>, allocator<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>>::capacity((*this).__vec_));
        }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    vector___destroy_vector<Global<T>, allocator<Global<T>>, __Cr_vector_a38e9<Global<T>, allocator<Global<T>>>>
{
    #[inline]
    pub unsafe fn __Cr_call_95fdd(this: *mut Self) {
        if !__Cr___vector_layout_98835::<Global<T>, allocator<Global<T>>>::__begin_ptr(
            &raw mut (*(*this).__vec_).__layout_,
        )
        .is_null()
        {
            __Cr_vector_a38e9::<Global<T>, allocator<Global<T>>>::__Cr_clear_327e9((*this).__vec_);
            allocator_traits::<allocator<Global<T>>>::__Cr_deallocate_T_T_usize_3a201(
                __Cr___vector_layout_98835::<Global<T>, allocator<Global<T>>>::__alloc(
                    &raw mut (*(*this).__vec_).__layout_,
                ),
                __Cr___vector_layout_98835::<Global<T>, allocator<Global<T>>>::__begin_ptr(
                    &raw mut (*(*this).__vec_).__layout_,
                ),
                __Cr_vector_a38e9::<Global<T>, allocator<Global<T>>>::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_SharedLibraryAddress___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_a9de2(this: *mut Self) {
        if !__Cr___vector_layout_b587_cb587::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_SharedLibraryAddress::__Cr_clear_ca496((*this).__vec_);
            allocator_traits::<allocator<OS_SharedLibraryAddress>>::__Cr_deallocate_T_T_usize_3a201(
                __Cr___vector_layout_b587_cb587::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __Cr___vector_layout_b587_cb587::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_SharedLibraryAddress::capacity((*this).__vec_),
            );
        }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    vector___destroy_vector<
        ChunkedStream_Chunk<T>,
        allocator<ChunkedStream_Chunk<T>>,
        __Cr_vector_a38e9<ChunkedStream_Chunk<T>, allocator<ChunkedStream_Chunk<T>>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_call_aa747(this: *mut Self) {
        if !__Cr___vector_layout_98835::<ChunkedStream_Chunk<T>, allocator<ChunkedStream_Chunk<T>>>::__begin_ptr(
            &raw mut (*(*this).__vec_).__layout_,
        )
        .is_null()
        {
            __Cr_vector_a38e9::<ChunkedStream_Chunk<T>, allocator<ChunkedStream_Chunk<T>>>::__Cr_clear_fe80f(
                (*this).__vec_,
            );
            allocator_traits::<allocator<ChunkedStream_Chunk<T>>>::__Cr_deallocate_T_T_usize_3a201(
                __Cr___vector_layout_98835::<ChunkedStream_Chunk<T>, allocator<ChunkedStream_Chunk<T>>>::__alloc(
                    &raw mut (*(*this).__vec_).__layout_,
                ),
                __Cr___vector_layout_98835::<ChunkedStream_Chunk<T>, allocator<ChunkedStream_Chunk<T>>>::__begin_ptr(
                    &raw mut (*(*this).__vec_).__layout_,
                ),
                __Cr_vector_a38e9::<ChunkedStream_Chunk<T>, allocator<ChunkedStream_Chunk<T>>>::capacity(
                    (*this).__vec_,
                ),
            );
        }
    }
}

#[cfg(feature = "tests")]
impl<T: Copy>
    vector___destroy_vector<
        Collector_Chunk<T>,
        allocator<Collector_Chunk<T>>,
        __Cr_vector_a38e9<Collector_Chunk<T>, allocator<Collector_Chunk<T>>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_call_5dfb5(this: *mut Self) {
        if !__Cr___vector_layout_98835::<Collector_Chunk<T>, allocator<Collector_Chunk<T>>>::__begin_ptr(
            &raw mut (*(*this).__vec_).__layout_,
        )
        .is_null()
        {
            __Cr_vector_a38e9::<Collector_Chunk<T>, allocator<Collector_Chunk<T>>>::__Cr_clear_fb903((*this).__vec_);
            allocator_traits::<allocator<Collector_Chunk<T>>>::__Cr_deallocate_T_T_usize_3a201(
                __Cr___vector_layout_98835::<Collector_Chunk<T>, allocator<Collector_Chunk<T>>>::__alloc(
                    &raw mut (*(*this).__vec_).__layout_,
                ),
                __Cr___vector_layout_98835::<Collector_Chunk<T>, allocator<Collector_Chunk<T>>>::__begin_ptr(
                    &raw mut (*(*this).__vec_).__layout_,
                ),
                __Cr_vector_a38e9::<Collector_Chunk<T>, allocator<Collector_Chunk<T>>>::capacity((*this).__vec_),
            );
        }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    vector___destroy_vector<
        JsonParser_JsonContinuation<T>,
        allocator<JsonParser_JsonContinuation<T>>,
        __Cr_vector_a38e9<JsonParser_JsonContinuation<T>, allocator<JsonParser_JsonContinuation<T>>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_call_a98c3(this: *mut Self) {
        if !__Cr___vector_layout_98835::<JsonParser_JsonContinuation<T>, allocator<JsonParser_JsonContinuation<T>>>::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            __Cr_vector_a38e9::<JsonParser_JsonContinuation<T>, allocator<JsonParser_JsonContinuation<T>>>::__Cr_clear_2c8a9((*this).__vec_);
            allocator_traits::<allocator<JsonParser_JsonContinuation<T>>>::__Cr_deallocate_T_T_usize_3a201(__Cr___vector_layout_98835::<JsonParser_JsonContinuation<T>, allocator<JsonParser_JsonContinuation<T>>>::__alloc(&raw mut (*(*this).__vec_).__layout_), __Cr___vector_layout_98835::<JsonParser_JsonContinuation<T>, allocator<JsonParser_JsonContinuation<T>>>::__begin_ptr(&raw mut (*(*this).__vec_).__layout_), __Cr_vector_a38e9::<JsonParser_JsonContinuation<T>, allocator<JsonParser_JsonContinuation<T>>>::capacity((*this).__vec_));
        }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    __Cr_vector_a38e9<BasicPersistent<T, StrongPersistentPolicy>, allocator<BasicPersistent<T, StrongPersistentPolicy>>>
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_dtor_8de0b(this: *mut Self) {
        vector___destroy_vector::<
            BasicPersistent<T, StrongPersistentPolicy>,
            allocator<BasicPersistent<T, StrongPersistentPolicy>>,
            __Cr_vector_a38e9<
                BasicPersistent<T, StrongPersistentPolicy>,
                allocator<BasicPersistent<T, StrongPersistentPolicy>>,
            >,
        >::__Cr_call_8388b(&mut vector___destroy_vector::<
            BasicPersistent<T, StrongPersistentPolicy>,
            allocator<BasicPersistent<T, StrongPersistentPolicy>>,
            __Cr_vector_a38e9<
                BasicPersistent<T, StrongPersistentPolicy>,
                allocator<BasicPersistent<T, StrongPersistentPolicy>>,
            >,
        >::new(this));
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_clear_ab82d(this: *mut Self) {
        Self::__Cr___base_destruct_at_end_T_3b0ff(
            this,
            __Cr___vector_layout_98835::<
                BasicPersistent<T, StrongPersistentPolicy>,
                allocator<BasicPersistent<T, StrongPersistentPolicy>>,
            >::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr___base_destruct_at_end_T_3b0ff(
        this: *mut Self,
        __new_last: *mut BasicPersistent<T, StrongPersistentPolicy>,
    ) {
        let mut soon_to_be_end = __Cr___vector_layout_98835::<
            BasicPersistent<T, StrongPersistentPolicy>,
            allocator<BasicPersistent<T, StrongPersistentPolicy>>,
        >::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<BasicPersistent<T, StrongPersistentPolicy>>>::__Cr_destroy_T_T_372_d053b(
                *__Cr___vector_layout_98835::<
                    BasicPersistent<T, StrongPersistentPolicy>,
                    allocator<BasicPersistent<T, StrongPersistentPolicy>>,
                >::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __Cr___vector_layout_98835::<
            BasicPersistent<T, StrongPersistentPolicy>,
            allocator<BasicPersistent<T, StrongPersistentPolicy>>,
        >::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    __Cr_vector_a38e9<BasicPersistent<T, WeakPersistentPolicy>, allocator<BasicPersistent<T, WeakPersistentPolicy>>>
{
    #[inline]
    pub unsafe fn __Cr_dtor_73e59(this: *mut Self) {
        vector___destroy_vector::<
            BasicPersistent<T, WeakPersistentPolicy>,
            allocator<BasicPersistent<T, WeakPersistentPolicy>>,
            __Cr_vector_a38e9<
                BasicPersistent<T, WeakPersistentPolicy>,
                allocator<BasicPersistent<T, WeakPersistentPolicy>>,
            >,
        >::__Cr_call_e7767(&mut vector___destroy_vector::<
            BasicPersistent<T, WeakPersistentPolicy>,
            allocator<BasicPersistent<T, WeakPersistentPolicy>>,
            __Cr_vector_a38e9<
                BasicPersistent<T, WeakPersistentPolicy>,
                allocator<BasicPersistent<T, WeakPersistentPolicy>>,
            >,
        >::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_clear_83965(this: *mut Self) {
        Self::__Cr___base_destruct_at_end_T_08867(
            this,
            __Cr___vector_layout_98835::<
                BasicPersistent<T, WeakPersistentPolicy>,
                allocator<BasicPersistent<T, WeakPersistentPolicy>>,
            >::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __Cr___base_destruct_at_end_T_08867(
        this: *mut Self,
        __new_last: *mut BasicPersistent<T, WeakPersistentPolicy>,
    ) {
        let mut soon_to_be_end = __Cr___vector_layout_98835::<
            BasicPersistent<T, WeakPersistentPolicy>,
            allocator<BasicPersistent<T, WeakPersistentPolicy>>,
        >::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<BasicPersistent<T, WeakPersistentPolicy>>>::__Cr_destroy_T_T_372_fc82f(
                *__Cr___vector_layout_98835::<
                    BasicPersistent<T, WeakPersistentPolicy>,
                    allocator<BasicPersistent<T, WeakPersistentPolicy>>,
                >::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __Cr___vector_layout_98835::<
            BasicPersistent<T, WeakPersistentPolicy>,
            allocator<BasicPersistent<T, WeakPersistentPolicy>>,
        >::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl<T: Copy> __Cr_vector_a38e9<__Cr_list_f801f<T, allocator<T>>, allocator<__Cr_list_f801f<T, allocator<T>>>> {
    #[inline]
    pub unsafe fn __Cr_dtor_06127(this: *mut Self) {
        vector___destroy_vector::<
            __Cr_list_f801f<T, allocator<T>>,
            allocator<__Cr_list_f801f<T, allocator<T>>>,
            __Cr_vector_a38e9<__Cr_list_f801f<T, allocator<T>>, allocator<__Cr_list_f801f<T, allocator<T>>>>,
        >::__Cr_call_d3beb(&mut vector___destroy_vector::<
            __Cr_list_f801f<T, allocator<T>>,
            allocator<__Cr_list_f801f<T, allocator<T>>>,
            __Cr_vector_a38e9<__Cr_list_f801f<T, allocator<T>>, allocator<__Cr_list_f801f<T, allocator<T>>>>,
        >::new(this));
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_ctor_T_28e45(this: *mut Self, __x: *const Self)
    where
        vector__ConstructTransaction<
            __Cr_list_f801f<T, allocator<T>>,
            allocator<__Cr_list_f801f<T, allocator<T>>>,
            __Cr_vector_a38e9<__Cr_list_f801f<T, allocator<T>>, allocator<__Cr_list_f801f<T, allocator<T>>>>,
        >: rt::Destroy,
        __allocation_guard<allocator<__list_node<T>>, __list_node<T>>: rt::Destroy,
    {
        (*this).__layout_ = __Cr___vector_layout_98835::<
            __Cr_list_f801f<T, allocator<T>>,
            allocator<__Cr_list_f801f<T, allocator<T>>>,
        >::__Cr_new_T_3ed6f(
            allocator_traits::<allocator<__Cr_list_f801f<T, allocator<T>>>>::select_on_container_copy_construction(
                *__Cr___vector_layout_98835::<
                    __Cr_list_f801f<T, allocator<T>>,
                    allocator<__Cr_list_f801f<T, allocator<T>>>,
                >::__alloc_const(&raw const (*__x).__layout_),
            ),
        );
        Self::__Cr___init_with_size_T_T_usize_630_48429(this, __Cr___vector_layout_98835::<__Cr_list_f801f<T, allocator<T>>, allocator<__Cr_list_f801f<T, allocator<T>>>>::__begin_ptr_const(&raw const (*__x).__layout_), __Cr___vector_layout_98835::<__Cr_list_f801f<T, allocator<T>>, allocator<__Cr_list_f801f<T, allocator<T>>>>::__end_ptr_const(&raw const (*__x).__layout_), Self::size(__x));
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_ctor_T_c44e1(this: *mut Self, __x: *const Self)
    where
        vector__ConstructTransaction<
            __Cr_list_f801f<T, allocator<T>>,
            allocator<__Cr_list_f801f<T, allocator<T>>>,
            __Cr_vector_a38e9<__Cr_list_f801f<T, allocator<T>>, allocator<__Cr_list_f801f<T, allocator<T>>>>,
        >: rt::Destroy,
        __allocation_guard<allocator<__list_node<T>>, __list_node<T>>: rt::Destroy,
    {
        (*this).__layout_ = __Cr___vector_layout_98835::<
            __Cr_list_f801f<T, allocator<T>>,
            allocator<__Cr_list_f801f<T, allocator<T>>>,
        >::__Cr_new_T_3ed6f(
            allocator_traits::<allocator<__Cr_list_f801f<T, allocator<T>>>>::select_on_container_copy_construction(
                *__Cr___vector_layout_98835::<
                    __Cr_list_f801f<T, allocator<T>>,
                    allocator<__Cr_list_f801f<T, allocator<T>>>,
                >::__alloc_const(&raw const (*__x).__layout_),
            ),
        );
        Self::__Cr___init_with_size_T_T_usize_630_27c19(this, __Cr___vector_layout_98835::<__Cr_list_f801f<T, allocator<T>>, allocator<__Cr_list_f801f<T, allocator<T>>>>::__begin_ptr_const(&raw const (*__x).__layout_), __Cr___vector_layout_98835::<__Cr_list_f801f<T, allocator<T>>, allocator<__Cr_list_f801f<T, allocator<T>>>>::__end_ptr_const(&raw const (*__x).__layout_), Self::size(__x));
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_push_back_T_48747(this: *mut Self, __x: *mut __Cr_list_f801f<T, allocator<T>>)
    where
        __Cr___split_buffer_03b59<__Cr_list_f801f<T, allocator<T>>>: rt::Destroy,
    {
        Self::__Cr_emplace_back_T_1091_c23a7(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_b649b(this: *mut Self) {
        Self::__Cr___base_destruct_at_end_T_f7d4f(this, __Cr___vector_layout_98835::<__Cr_list_f801f<T, allocator<T>>, allocator<__Cr_list_f801f<T, allocator<T>>>>::__begin_ptr(&raw mut (*this).__layout_));
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr___init_with_size_T_T_usize_630_48429(
        this: *mut Self,
        __first: *const __Cr_list_f801f<T, allocator<T>>,
        __last: *const __Cr_list_f801f<T, allocator<T>>,
        __n: usize,
    ) where
        vector__ConstructTransaction<
            __Cr_list_f801f<T, allocator<T>>,
            allocator<__Cr_list_f801f<T, allocator<T>>>,
            __Cr_vector_a38e9<__Cr_list_f801f<T, allocator<T>>, allocator<__Cr_list_f801f<T, allocator<T>>>>,
        >: rt::Destroy,
        __allocation_guard<allocator<__list_node<T>>, __list_node<T>>: rt::Destroy,
    {
        let mut guard = rt::room::<
            __exception_guard_noexceptions<
                vector___destroy_vector<
                    __Cr_list_f801f<T, allocator<T>>,
                    allocator<__Cr_list_f801f<T, allocator<T>>>,
                    __Cr_vector_a38e9<__Cr_list_f801f<T, allocator<T>>, allocator<__Cr_list_f801f<T, allocator<T>>>>,
                >,
            >,
        >();
        __Cr___make_exception_guard_T_135_366b1::<
            vector___destroy_vector<
                __Cr_list_f801f<T, allocator<T>>,
                allocator<__Cr_list_f801f<T, allocator<T>>>,
                __Cr_vector_a38e9<__Cr_list_f801f<T, allocator<T>>, allocator<__Cr_list_f801f<T, allocator<T>>>>,
            >,
        >(
            &raw mut guard,
            vector___destroy_vector::<
                __Cr_list_f801f<T, allocator<T>>,
                allocator<__Cr_list_f801f<T, allocator<T>>>,
                __Cr_vector_a38e9<__Cr_list_f801f<T, allocator<T>>, allocator<__Cr_list_f801f<T, allocator<T>>>>,
            >::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_T_T_usize_919_0a3e3(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<
            vector___destroy_vector<
                __Cr_list_f801f<T, allocator<T>>,
                allocator<__Cr_list_f801f<T, allocator<T>>>,
                __Cr_vector_a38e9<__Cr_list_f801f<T, allocator<T>>, allocator<__Cr_list_f801f<T, allocator<T>>>>,
            >,
        >::__complete(&raw mut guard);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr___init_with_size_T_T_usize_630_27c19(
        this: *mut Self,
        __first: *const __Cr_list_f801f<T, allocator<T>>,
        __last: *const __Cr_list_f801f<T, allocator<T>>,
        __n: usize,
    ) where
        vector__ConstructTransaction<
            __Cr_list_f801f<T, allocator<T>>,
            allocator<__Cr_list_f801f<T, allocator<T>>>,
            __Cr_vector_a38e9<__Cr_list_f801f<T, allocator<T>>, allocator<__Cr_list_f801f<T, allocator<T>>>>,
        >: rt::Destroy,
        __allocation_guard<allocator<__list_node<T>>, __list_node<T>>: rt::Destroy,
    {
        let mut guard = rt::room::<
            __exception_guard_noexceptions<
                vector___destroy_vector<
                    __Cr_list_f801f<T, allocator<T>>,
                    allocator<__Cr_list_f801f<T, allocator<T>>>,
                    __Cr_vector_a38e9<__Cr_list_f801f<T, allocator<T>>, allocator<__Cr_list_f801f<T, allocator<T>>>>,
                >,
            >,
        >();
        __Cr___make_exception_guard_T_135_366b1::<
            vector___destroy_vector<
                __Cr_list_f801f<T, allocator<T>>,
                allocator<__Cr_list_f801f<T, allocator<T>>>,
                __Cr_vector_a38e9<__Cr_list_f801f<T, allocator<T>>, allocator<__Cr_list_f801f<T, allocator<T>>>>,
            >,
        >(
            &raw mut guard,
            vector___destroy_vector::<
                __Cr_list_f801f<T, allocator<T>>,
                allocator<__Cr_list_f801f<T, allocator<T>>>,
                __Cr_vector_a38e9<__Cr_list_f801f<T, allocator<T>>, allocator<__Cr_list_f801f<T, allocator<T>>>>,
            >::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_T_T_usize_919_fa095(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<
            vector___destroy_vector<
                __Cr_list_f801f<T, allocator<T>>,
                allocator<__Cr_list_f801f<T, allocator<T>>>,
                __Cr_vector_a38e9<__Cr_list_f801f<T, allocator<T>>, allocator<__Cr_list_f801f<T, allocator<T>>>>,
            >,
        >::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __Cr___base_destruct_at_end_T_f7d4f(
        this: *mut Self,
        __new_last: *mut __Cr_list_f801f<T, allocator<T>>,
    ) {
        let mut soon_to_be_end = __Cr___vector_layout_98835::<
            __Cr_list_f801f<T, allocator<T>>,
            allocator<__Cr_list_f801f<T, allocator<T>>>,
        >::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<__Cr_list_f801f<T, allocator<T>>>>::__Cr_destroy_T_T_372_ffbc1(
                *__Cr___vector_layout_98835::<
                    __Cr_list_f801f<T, allocator<T>>,
                    allocator<__Cr_list_f801f<T, allocator<T>>>,
                >::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __Cr___vector_layout_98835::<__Cr_list_f801f<T, allocator<T>>, allocator<__Cr_list_f801f<T, allocator<T>>>>::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr___construct_at_end_T_T_usize_919_0a3e3(
        this: *mut Self,
        __first: *const __Cr_list_f801f<T, allocator<T>>,
        __last: *const __Cr_list_f801f<T, allocator<T>>,
        __n: usize,
    ) where
        vector__ConstructTransaction<
            __Cr_list_f801f<T, allocator<T>>,
            allocator<__Cr_list_f801f<T, allocator<T>>>,
            __Cr_vector_a38e9<__Cr_list_f801f<T, allocator<T>>, allocator<__Cr_list_f801f<T, allocator<T>>>>,
        >: rt::Destroy,
        __allocation_guard<allocator<__list_node<T>>, __list_node<T>>: rt::Destroy,
    {
        let mut tx = vector__ConstructTransaction::<
            __Cr_list_f801f<T, allocator<T>>,
            allocator<__Cr_list_f801f<T, allocator<T>>>,
            __Cr_vector_a38e9<__Cr_list_f801f<T, allocator<T>>, allocator<__Cr_list_f801f<T, allocator<T>>>>,
        >::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ =
            __Cr___uninitialized_allocator_copy_T_T_T_T_370_7b045::<T>(
                __Cr___vector_layout_98835::<
                    __Cr_list_f801f<T, allocator<T>>,
                    allocator<__Cr_list_f801f<T, allocator<T>>>,
                >::__alloc(&raw mut (*this).__layout_),
                __first,
                __last,
                tx.__pos_,
            );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr___construct_at_end_T_T_usize_919_fa095(
        this: *mut Self,
        __first: *const __Cr_list_f801f<T, allocator<T>>,
        __last: *const __Cr_list_f801f<T, allocator<T>>,
        __n: usize,
    ) where
        vector__ConstructTransaction<
            __Cr_list_f801f<T, allocator<T>>,
            allocator<__Cr_list_f801f<T, allocator<T>>>,
            __Cr_vector_a38e9<__Cr_list_f801f<T, allocator<T>>, allocator<__Cr_list_f801f<T, allocator<T>>>>,
        >: rt::Destroy,
        __allocation_guard<allocator<__list_node<T>>, __list_node<T>>: rt::Destroy,
    {
        let mut tx = vector__ConstructTransaction::<
            __Cr_list_f801f<T, allocator<T>>,
            allocator<__Cr_list_f801f<T, allocator<T>>>,
            __Cr_vector_a38e9<__Cr_list_f801f<T, allocator<T>>, allocator<__Cr_list_f801f<T, allocator<T>>>>,
        >::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ =
            __Cr___uninitialized_allocator_copy_T_T_T_T_370_7b49b::<T>(
                __Cr___vector_layout_98835::<
                    __Cr_list_f801f<T, allocator<T>>,
                    allocator<__Cr_list_f801f<T, allocator<T>>>,
                >::__alloc(&raw mut (*this).__layout_),
                __first,
                __last,
                tx.__pos_,
            );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_reserve_usize_fa2fb(this: *mut Self, __n: usize)
    where
        __Cr___split_buffer_03b59<__Cr_list_f801f<T, allocator<T>>>: rt::Destroy,
    {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __Cr___split_buffer_03b59<__Cr_list_f801f<T, allocator<T>>>);
            __Cr___split_buffer_03b59::<__Cr_list_f801f<T, allocator<T>>>::__Cr_ctor_usize_usize_T_32af3(
                v,
                __n,
                Self::size(this),
                *__Cr___vector_layout_98835::<
                    __Cr_list_f801f<T, allocator<T>>,
                    allocator<__Cr_list_f801f<T, allocator<T>>>,
                >::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __Cr___vector_layout_98835::<__Cr_list_f801f<T, allocator<T>>, allocator<__Cr_list_f801f<T, allocator<T>>>>::__Cr___relocate_T_33c2d(&raw mut (*this).__layout_, v);
        }
    }

    #[cfg(feature = "unittests")]
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_T_1060_403d9(
        this: *mut Self,
        __args: *mut __Cr_list_f801f<T, allocator<T>>,
    ) -> *mut __Cr_list_f801f<T, allocator<T>>
    where
        __Cr___split_buffer_03b59<__Cr_list_f801f<T, allocator<T>>>: rt::Destroy,
    {
        rt::local!(v, __Cr___split_buffer_03b59<__Cr_list_f801f<T, allocator<T>>>);
        __Cr___split_buffer_03b59::<__Cr_list_f801f<T, allocator<T>>>::__Cr_ctor_usize_usize_T_32af3(v, Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)), Self::size(this), *__Cr___vector_layout_98835::<__Cr_list_f801f<T, allocator<T>>, allocator<__Cr_list_f801f<T, allocator<T>>>>::__alloc(&raw mut (*this).__layout_));
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<__Cr_list_f801f<T, allocator<T>>>,
            __Cr_list_f801f<T, allocator<T>>,
        >::end(
            v as *mut __Cr___split_buffer_size_layout_1fc79<
                __Cr___split_buffer_03b59<__Cr_list_f801f<T, allocator<T>>>,
                __Cr_list_f801f<T, allocator<T>>,
            >,
        );
        allocator_traits::<allocator<__Cr_list_f801f<T, allocator<T>>>>::__Cr_construct_T_T_T_361_71571(*__Cr___vector_layout_98835::<__Cr_list_f801f<T, allocator<T>>, allocator<__Cr_list_f801f<T, allocator<T>>>>::__alloc(&raw mut (*this).__layout_), end, __args);
        end = end.add(1);
        __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<__Cr_list_f801f<T, allocator<T>>>,
            __Cr_list_f801f<T, allocator<T>>,
        >::__set_sentinel(
            v as *mut __Cr___split_buffer_size_layout_1fc79<
                __Cr___split_buffer_03b59<__Cr_list_f801f<T, allocator<T>>>,
                __Cr_list_f801f<T, allocator<T>>,
            >,
            end,
        );
        __Cr___vector_layout_98835::<__Cr_list_f801f<T, allocator<T>>, allocator<__Cr_list_f801f<T, allocator<T>>>>::__Cr___relocate_T_33c2d(&raw mut (*this).__layout_, v);
        end
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_emplace_back_T_1091_c23a7(
        this: *mut Self,
        __args: *mut __Cr_list_f801f<T, allocator<T>>,
    ) -> *mut __Cr_list_f801f<T, allocator<T>>
    where
        __Cr___split_buffer_03b59<__Cr_list_f801f<T, allocator<T>>>: rt::Destroy,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<__Cr_list_f801f<T, allocator<T>>>>::__Cr_construct_T_T_T_361_71571(
                *__Cr___vector_layout_98835::<
                    __Cr_list_f801f<T, allocator<T>>,
                    allocator<__Cr_list_f801f<T, allocator<T>>>,
                >::__alloc(&raw mut (*this).__layout_),
                __Cr___vector_layout_98835::<
                    __Cr_list_f801f<T, allocator<T>>,
                    allocator<__Cr_list_f801f<T, allocator<T>>>,
                >::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __Cr___vector_layout_98835::<__Cr_list_f801f<T, allocator<T>>, allocator<__Cr_list_f801f<T, allocator<T>>>>::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_T_1060_403d9(this, __args);
        }
        __Cr___vector_layout_98835::<__Cr_list_f801f<T, allocator<T>>, allocator<__Cr_list_f801f<T, allocator<T>>>>::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl<T: Copy> __Cr_vector_a38e9<pair<basic_string<i8>, T>, allocator<pair<basic_string<i8>, T>>> {
    #[inline]
    pub unsafe fn __Cr_dtor_b8547(this: *mut Self) {
        vector___destroy_vector::<
            pair<basic_string<i8>, T>,
            allocator<pair<basic_string<i8>, T>>,
            __Cr_vector_a38e9<pair<basic_string<i8>, T>, allocator<pair<basic_string<i8>, T>>>,
        >::__Cr_call_52cf7(&mut vector___destroy_vector::<
            pair<basic_string<i8>, T>,
            allocator<pair<basic_string<i8>, T>>,
            __Cr_vector_a38e9<pair<basic_string<i8>, T>, allocator<pair<basic_string<i8>, T>>>,
        >::new(this));
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_ctor_T_8f2a5(this: *mut Self, __il: initializer_list<pair<basic_string<i8>, T>>)
    where
        vector__ConstructTransaction<
            pair<basic_string<i8>, T>,
            allocator<pair<basic_string<i8>, T>>,
            __Cr_vector_a38e9<pair<basic_string<i8>, T>, allocator<pair<basic_string<i8>, T>>>,
        >: rt::Destroy,
    {
        (*this).__layout_ =
            __Cr___vector_layout_98835::<pair<basic_string<i8>, T>, allocator<pair<basic_string<i8>, T>>>::new();
        Self::__Cr___init_with_size_T_T_usize_630_8c085(this, __il.begin(), __il.end(), __il.size());
    }

    #[inline]
    pub unsafe fn __Cr_clear_198a7(this: *mut Self) {
        Self::__Cr___base_destruct_at_end_T_70e1f(
            this,
            __Cr___vector_layout_98835::<pair<basic_string<i8>, T>, allocator<pair<basic_string<i8>, T>>>::__begin_ptr(
                &raw mut (*this).__layout_,
            ),
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr___init_with_size_T_T_usize_630_8c085(
        this: *mut Self,
        __first: *const pair<basic_string<i8>, T>,
        __last: *const pair<basic_string<i8>, T>,
        __n: usize,
    ) where
        vector__ConstructTransaction<
            pair<basic_string<i8>, T>,
            allocator<pair<basic_string<i8>, T>>,
            __Cr_vector_a38e9<pair<basic_string<i8>, T>, allocator<pair<basic_string<i8>, T>>>,
        >: rt::Destroy,
    {
        let mut guard = rt::room::<
            __exception_guard_noexceptions<
                vector___destroy_vector<
                    pair<basic_string<i8>, T>,
                    allocator<pair<basic_string<i8>, T>>,
                    __Cr_vector_a38e9<pair<basic_string<i8>, T>, allocator<pair<basic_string<i8>, T>>>,
                >,
            >,
        >();
        __Cr___make_exception_guard_T_135_366b1::<
            vector___destroy_vector<
                pair<basic_string<i8>, T>,
                allocator<pair<basic_string<i8>, T>>,
                __Cr_vector_a38e9<pair<basic_string<i8>, T>, allocator<pair<basic_string<i8>, T>>>,
            >,
        >(
            &raw mut guard,
            vector___destroy_vector::<
                pair<basic_string<i8>, T>,
                allocator<pair<basic_string<i8>, T>>,
                __Cr_vector_a38e9<pair<basic_string<i8>, T>, allocator<pair<basic_string<i8>, T>>>,
            >::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_T_T_usize_919_729db(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<
            vector___destroy_vector<
                pair<basic_string<i8>, T>,
                allocator<pair<basic_string<i8>, T>>,
                __Cr_vector_a38e9<pair<basic_string<i8>, T>, allocator<pair<basic_string<i8>, T>>>,
            >,
        >::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __Cr___base_destruct_at_end_T_70e1f(this: *mut Self, __new_last: *mut pair<basic_string<i8>, T>) {
        let mut soon_to_be_end = __Cr___vector_layout_98835::<
            pair<basic_string<i8>, T>,
            allocator<pair<basic_string<i8>, T>>,
        >::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<pair<basic_string<i8>, T>>>::__Cr_destroy_T_T_372_52f8b::<T>(
                *__Cr___vector_layout_98835::<pair<basic_string<i8>, T>, allocator<pair<basic_string<i8>, T>>>::__alloc(
                    &raw mut (*this).__layout_,
                ),
                soon_to_be_end,
            );
        }
        __Cr___vector_layout_98835::<pair<basic_string<i8>, T>, allocator<pair<basic_string<i8>, T>>>::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr___construct_at_end_T_T_usize_919_729db(
        this: *mut Self,
        __first: *const pair<basic_string<i8>, T>,
        __last: *const pair<basic_string<i8>, T>,
        __n: usize,
    ) where
        vector__ConstructTransaction<
            pair<basic_string<i8>, T>,
            allocator<pair<basic_string<i8>, T>>,
            __Cr_vector_a38e9<pair<basic_string<i8>, T>, allocator<pair<basic_string<i8>, T>>>,
        >: rt::Destroy,
    {
        let mut tx = vector__ConstructTransaction::<
            pair<basic_string<i8>, T>,
            allocator<pair<basic_string<i8>, T>>,
            __Cr_vector_a38e9<pair<basic_string<i8>, T>, allocator<pair<basic_string<i8>, T>>>,
        >::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __Cr___uninitialized_allocator_copy_T_T_T_T_370_6eba7::<T>(
            __Cr___vector_layout_98835::<pair<basic_string<i8>, T>, allocator<pair<basic_string<i8>, T>>>::__alloc(
                &raw mut (*this).__layout_,
            ),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_string_ref_T_1060(
        this: *mut Self,
        __args: *mut basic_string<i8>,
        __args_2: *mut T,
    ) -> *mut pair<basic_string<i8>, T>
    where
        __Cr___split_buffer_03b59<pair<basic_string<i8>, T>>: rt::Destroy,
    {
        rt::local!(v, __Cr___split_buffer_03b59<pair<basic_string<i8>, T>>);
        __Cr___split_buffer_03b59::<pair<basic_string<i8>, T>>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__Cr___vector_layout_98835::<pair<basic_string<i8>, T>, allocator<pair<basic_string<i8>, T>>>::__alloc(
                &raw mut (*this).__layout_,
            ),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<pair<basic_string<i8>, T>>,
            pair<basic_string<i8>, T>,
        >::end(
            v as *mut __Cr___split_buffer_size_layout_1fc79<
                __Cr___split_buffer_03b59<pair<basic_string<i8>, T>>,
                pair<basic_string<i8>, T>,
            >,
        );
        allocator_traits::<allocator<pair<basic_string<i8>, T>>>::__Cr_construct_T_T_string_ref_T_361_59c63::<T>(
            *__Cr___vector_layout_98835::<pair<basic_string<i8>, T>, allocator<pair<basic_string<i8>, T>>>::__alloc(
                &raw mut (*this).__layout_,
            ),
            end,
            __args,
            __args_2,
        );
        end = end.add(1);
        __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<pair<basic_string<i8>, T>>,
            pair<basic_string<i8>, T>,
        >::__set_sentinel(
            v as *mut __Cr___split_buffer_size_layout_1fc79<
                __Cr___split_buffer_03b59<pair<basic_string<i8>, T>>,
                pair<basic_string<i8>, T>,
            >,
            end,
        );
        __Cr___vector_layout_98835::<pair<basic_string<i8>, T>, allocator<pair<basic_string<i8>, T>>>::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<pair<basic_string<i8>, T>>>(&raw mut (*this).__layout_, v);
        end
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_back_string_ref_T_1091(
        this: *mut Self,
        __args: *mut basic_string<i8>,
        __args_2: *mut T,
    ) -> *mut pair<basic_string<i8>, T>
    where
        __Cr___split_buffer_03b59<pair<basic_string<i8>, T>>: rt::Destroy,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<pair<basic_string<i8>, T>>>::__Cr_construct_T_T_string_ref_T_361_59c63::<T>(*__Cr___vector_layout_98835::<pair<basic_string<i8>, T>, allocator<pair<basic_string<i8>, T>>>::__alloc(&raw mut (*this).__layout_), __Cr___vector_layout_98835::<pair<basic_string<i8>, T>, allocator<pair<basic_string<i8>, T>>>::__end_ptr(&raw mut (*this).__layout_), __args, __args_2);
            __Cr___vector_layout_98835::<pair<basic_string<i8>, T>, allocator<pair<basic_string<i8>, T>>>::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_string_ref_T_1060(this, __args, __args_2);
        }
        __Cr___vector_layout_98835::<pair<basic_string<i8>, T>, allocator<pair<basic_string<i8>, T>>>::__end_ptr(
            &raw mut (*this).__layout_,
        )
        .sub(1)
    }
}

impl vector_pair_string_string {
    #[inline]
    pub unsafe fn __Cr_dtor_d083d(this: *mut Self) {
        vector_pair_string_string___destroy_vector::__Cr_call_51fb6(
            &mut vector_pair_string_string___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_cca5c(this: *mut Self) {
        Self::__Cr___base_destruct_at_end_pair_string_string_ptr_bcaae(
            this,
            __vector_layout_3c0c::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __Cr___base_destruct_at_end_pair_string_string_ptr_bcaae(
        this: *mut Self,
        __new_last: *mut pair_const_string_const_string,
    ) {
        let mut soon_to_be_end: *mut pair_const_string_const_string =
            __vector_layout_3c0c::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<pair_const_string_const_string>>::__Cr_destroy_T_T_372_41fd7(
                *__vector_layout_3c0c::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_3c0c::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl<T: Copy, U: Copy> __Cr_vector_a38e9<shared_ptr<T, U>, allocator<shared_ptr<T, U>>> {
    #[inline]
    pub unsafe fn __Cr_dtor_9a447(this: *mut Self) {
        vector___destroy_vector::<
            shared_ptr<T, U>,
            allocator<shared_ptr<T, U>>,
            __Cr_vector_a38e9<shared_ptr<T, U>, allocator<shared_ptr<T, U>>>,
        >::__Cr_call_0bd6b(&mut vector___destroy_vector::<
            shared_ptr<T, U>,
            allocator<shared_ptr<T, U>>,
            __Cr_vector_a38e9<shared_ptr<T, U>, allocator<shared_ptr<T, U>>>,
        >::new(this));
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_ctor_T_0fc73(this: *mut Self, __x: *const Self)
    where
        vector__ConstructTransaction<
            shared_ptr<T, U>,
            allocator<shared_ptr<T, U>>,
            __Cr_vector_a38e9<shared_ptr<T, U>, allocator<shared_ptr<T, U>>>,
        >: rt::Destroy,
    {
        (*this).__layout_ =
            __Cr___vector_layout_98835::<shared_ptr<T, U>, allocator<shared_ptr<T, U>>>::__Cr_new_T_3ed6f(
                allocator_traits::<allocator<shared_ptr<T, U>>>::select_on_container_copy_construction(
                    *__Cr___vector_layout_98835::<shared_ptr<T, U>, allocator<shared_ptr<T, U>>>::__alloc_const(
                        &raw const (*__x).__layout_,
                    ),
                ),
            );
        Self::__Cr___init_with_size_T_T_usize_630_006d3(
            this,
            __Cr___vector_layout_98835::<shared_ptr<T, U>, allocator<shared_ptr<T, U>>>::__begin_ptr_const(
                &raw const (*__x).__layout_,
            ),
            __Cr___vector_layout_98835::<shared_ptr<T, U>, allocator<shared_ptr<T, U>>>::__end_ptr_const(
                &raw const (*__x).__layout_,
            ),
            Self::size(__x),
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_push_back_T_83bbd(this: *mut Self, __x: *const shared_ptr<T, U>)
    where
        __Cr___split_buffer_03b59<shared_ptr<T, U>>: rt::Destroy,
    {
        Self::__Cr_emplace_back_T_1091_a63f3(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_pop_back_24bd9(this: *mut Self) {
        rt::check!(!Self::empty(this), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:504: libc++ Hardening assertion !empty() failed: vector::pop_back called on an empty vector\n".as_ptr()));
        allocator_traits::<allocator<shared_ptr<T, U>>>::__Cr_destroy_T_T_372_d99d5::<T, U>(
            *__Cr___vector_layout_98835::<shared_ptr<T, U>, allocator<shared_ptr<T, U>>>::__alloc(
                &raw mut (*this).__layout_,
            ),
            __Cr___vector_layout_98835::<shared_ptr<T, U>, allocator<shared_ptr<T, U>>>::__end_ptr(
                &raw mut (*this).__layout_,
            )
            .sub(1),
        );
        __Cr___vector_layout_98835::<shared_ptr<T, U>, allocator<shared_ptr<T, U>>>::__change_size(
            &raw mut (*this).__layout_,
            -1,
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_ba729(this: *mut Self) {
        Self::__Cr___base_destruct_at_end_T_e3019(
            this,
            __Cr___vector_layout_98835::<shared_ptr<T, U>, allocator<shared_ptr<T, U>>>::__begin_ptr(
                &raw mut (*this).__layout_,
            ),
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___init_with_size_T_T_usize_630_006d3(
        this: *mut Self,
        __first: *const shared_ptr<T, U>,
        __last: *const shared_ptr<T, U>,
        __n: usize,
    ) where
        vector__ConstructTransaction<
            shared_ptr<T, U>,
            allocator<shared_ptr<T, U>>,
            __Cr_vector_a38e9<shared_ptr<T, U>, allocator<shared_ptr<T, U>>>,
        >: rt::Destroy,
    {
        let mut guard = rt::room::<
            __exception_guard_noexceptions<
                vector___destroy_vector<
                    shared_ptr<T, U>,
                    allocator<shared_ptr<T, U>>,
                    __Cr_vector_a38e9<shared_ptr<T, U>, allocator<shared_ptr<T, U>>>,
                >,
            >,
        >();
        __Cr___make_exception_guard_T_135_366b1::<
            vector___destroy_vector<
                shared_ptr<T, U>,
                allocator<shared_ptr<T, U>>,
                __Cr_vector_a38e9<shared_ptr<T, U>, allocator<shared_ptr<T, U>>>,
            >,
        >(
            &raw mut guard,
            vector___destroy_vector::<
                shared_ptr<T, U>,
                allocator<shared_ptr<T, U>>,
                __Cr_vector_a38e9<shared_ptr<T, U>, allocator<shared_ptr<T, U>>>,
            >::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_2350b(this, __n);
            Self::__Cr___construct_at_end_T_T_usize_919_e4b61(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<
            vector___destroy_vector<
                shared_ptr<T, U>,
                allocator<shared_ptr<T, U>>,
                __Cr_vector_a38e9<shared_ptr<T, U>, allocator<shared_ptr<T, U>>>,
            >,
        >::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __Cr___base_destruct_at_end_T_e3019(this: *mut Self, __new_last: *mut shared_ptr<T, U>) {
        let mut soon_to_be_end = __Cr___vector_layout_98835::<shared_ptr<T, U>, allocator<shared_ptr<T, U>>>::__end_ptr(
            &raw mut (*this).__layout_,
        );
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<shared_ptr<T, U>>>::__Cr_destroy_T_T_372_d99d5::<T, U>(
                *__Cr___vector_layout_98835::<shared_ptr<T, U>, allocator<shared_ptr<T, U>>>::__alloc(
                    &raw mut (*this).__layout_,
                ),
                soon_to_be_end,
            );
        }
        __Cr___vector_layout_98835::<shared_ptr<T, U>, allocator<shared_ptr<T, U>>>::__set_bound_using_pointer(
            &raw mut (*this).__layout_,
            __new_last,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___construct_at_end_T_T_usize_919_e4b61(
        this: *mut Self,
        __first: *const shared_ptr<T, U>,
        __last: *const shared_ptr<T, U>,
        __n: usize,
    ) where
        vector__ConstructTransaction<
            shared_ptr<T, U>,
            allocator<shared_ptr<T, U>>,
            __Cr_vector_a38e9<shared_ptr<T, U>, allocator<shared_ptr<T, U>>>,
        >: rt::Destroy,
    {
        let mut tx = vector__ConstructTransaction::<
            shared_ptr<T, U>,
            allocator<shared_ptr<T, U>>,
            __Cr_vector_a38e9<shared_ptr<T, U>, allocator<shared_ptr<T, U>>>,
        >::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __Cr___uninitialized_allocator_copy_T_T_T_T_370_3dee3::<T, U>(
            __Cr___vector_layout_98835::<shared_ptr<T, U>, allocator<shared_ptr<T, U>>>::__alloc(
                &raw mut (*this).__layout_,
            ),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_T_1060_890ab(
        this: *mut Self,
        __args: *const shared_ptr<T, U>,
    ) -> *mut shared_ptr<T, U>
    where
        __Cr___split_buffer_03b59<shared_ptr<T, U>>: rt::Destroy,
    {
        rt::local!(v, __Cr___split_buffer_03b59<shared_ptr<T, U>>);
        __Cr___split_buffer_03b59::<shared_ptr<T, U>>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__Cr___vector_layout_98835::<shared_ptr<T, U>, allocator<shared_ptr<T, U>>>::__alloc(
                &raw mut (*this).__layout_,
            ),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<shared_ptr<T, U>>,
            shared_ptr<T, U>,
        >::end(
            v as *mut __Cr___split_buffer_size_layout_1fc79<
                __Cr___split_buffer_03b59<shared_ptr<T, U>>,
                shared_ptr<T, U>,
            >,
        );
        allocator_traits::<allocator<shared_ptr<T, U>>>::__Cr_construct_T_T_T_361_7131f::<T, U>(
            *__Cr___vector_layout_98835::<shared_ptr<T, U>, allocator<shared_ptr<T, U>>>::__alloc(
                &raw mut (*this).__layout_,
            ),
            end,
            *__args,
        );
        end = end.add(1);
        __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<shared_ptr<T, U>>, shared_ptr<T, U>>::__set_sentinel(v as *mut __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<shared_ptr<T, U>>, shared_ptr<T, U>>, end);
        __Cr___vector_layout_98835::<shared_ptr<T, U>, allocator<shared_ptr<T, U>>>::__Cr___relocate_T_1d32f::<
            __Cr___split_buffer_03b59<shared_ptr<T, U>>,
        >(&raw mut (*this).__layout_, v);
        end
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_emplace_back_T_1091_a63f3(
        this: *mut Self,
        __args: *const shared_ptr<T, U>,
    ) -> *mut shared_ptr<T, U>
    where
        __Cr___split_buffer_03b59<shared_ptr<T, U>>: rt::Destroy,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<shared_ptr<T, U>>>::__Cr_construct_T_T_T_361_7131f::<T, U>(
                *__Cr___vector_layout_98835::<shared_ptr<T, U>, allocator<shared_ptr<T, U>>>::__alloc(
                    &raw mut (*this).__layout_,
                ),
                __Cr___vector_layout_98835::<shared_ptr<T, U>, allocator<shared_ptr<T, U>>>::__end_ptr(
                    &raw mut (*this).__layout_,
                ),
                *__args,
            );
            __Cr___vector_layout_98835::<shared_ptr<T, U>, allocator<shared_ptr<T, U>>>::__change_size(
                &raw mut (*this).__layout_,
                1,
            );
        } else {
            Self::__Cr___emplace_back_slow_path_T_1060_890ab(this, __args);
        }
        __Cr___vector_layout_98835::<shared_ptr<T, U>, allocator<shared_ptr<T, U>>>::__end_ptr(
            &raw mut (*this).__layout_,
        )
        .sub(1)
    }
}

impl vector_string {
    #[inline]
    pub unsafe fn __Cr_dtor_81355(this: *mut Self) {
        vector_string___destroy_vector::__Cr_call_5d0fe(&mut vector_string___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_clear_34037(this: *mut Self) {
        Self::__Cr___base_destruct_at_end_string_ptr_f3cce(
            this,
            __vector_layout_string_allocator_string::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __Cr___base_destruct_at_end_string_ptr_f3cce(this: *mut Self, __new_last: *mut basic_string<i8>) {
        let mut soon_to_be_end: *mut basic_string<i8> =
            __vector_layout_string_allocator_string::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_allocator_string::destroy_string_ptr(
                *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_string_allocator_string::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl<T: Copy>
    __Cr_vector_a38e9<__Cr_unique_ptr_80a71<[T; 0], *mut T>, allocator<__Cr_unique_ptr_80a71<[T; 0], *mut T>>>
{
    #[inline]
    pub unsafe fn __Cr_dtor_34f7f(this: *mut Self) {
        vector___destroy_vector::<
            __Cr_unique_ptr_80a71<[T; 0], *mut T>,
            allocator<__Cr_unique_ptr_80a71<[T; 0], *mut T>>,
            __Cr_vector_a38e9<__Cr_unique_ptr_80a71<[T; 0], *mut T>, allocator<__Cr_unique_ptr_80a71<[T; 0], *mut T>>>,
        >::__Cr_call_377ed(&mut vector___destroy_vector::<
            __Cr_unique_ptr_80a71<[T; 0], *mut T>,
            allocator<__Cr_unique_ptr_80a71<[T; 0], *mut T>>,
            __Cr_vector_a38e9<__Cr_unique_ptr_80a71<[T; 0], *mut T>, allocator<__Cr_unique_ptr_80a71<[T; 0], *mut T>>>,
        >::new(this));
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_push_back_T_e921d(this: *mut Self, __x: *mut __Cr_unique_ptr_80a71<[T; 0], *mut T>)
    where
        __Cr___split_buffer_03b59<__Cr_unique_ptr_80a71<[T; 0], *mut T>>: rt::Destroy,
    {
        Self::__Cr_emplace_back_T_1091_a5fdf(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_57daf(this: *mut Self) {
        Self::__Cr___base_destruct_at_end_T_dad8d(
            this,
            __Cr___vector_layout_98835::<
                __Cr_unique_ptr_80a71<[T; 0], *mut T>,
                allocator<__Cr_unique_ptr_80a71<[T; 0], *mut T>>,
            >::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __Cr___base_destruct_at_end_T_dad8d(
        this: *mut Self,
        __new_last: *mut __Cr_unique_ptr_80a71<[T; 0], *mut T>,
    ) {
        let mut soon_to_be_end = __Cr___vector_layout_98835::<
            __Cr_unique_ptr_80a71<[T; 0], *mut T>,
            allocator<__Cr_unique_ptr_80a71<[T; 0], *mut T>>,
        >::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<__Cr_unique_ptr_80a71<[T; 0], *mut T>>>::__Cr_destroy_T_T_372_252f3(
                *__Cr___vector_layout_98835::<
                    __Cr_unique_ptr_80a71<[T; 0], *mut T>,
                    allocator<__Cr_unique_ptr_80a71<[T; 0], *mut T>>,
                >::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __Cr___vector_layout_98835::<
            __Cr_unique_ptr_80a71<[T; 0], *mut T>,
            allocator<__Cr_unique_ptr_80a71<[T; 0], *mut T>>,
        >::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_T_1060_68c2f(
        this: *mut Self,
        __args: *mut __Cr_unique_ptr_80a71<[T; 0], *mut T>,
    ) -> *mut __Cr_unique_ptr_80a71<[T; 0], *mut T>
    where
        __Cr___split_buffer_03b59<__Cr_unique_ptr_80a71<[T; 0], *mut T>>: rt::Destroy,
    {
        rt::local!(v, __Cr___split_buffer_03b59<__Cr_unique_ptr_80a71<[T; 0], *mut T>>);
        __Cr___split_buffer_03b59::<__Cr_unique_ptr_80a71<[T; 0], *mut T>>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__Cr___vector_layout_98835::<
                __Cr_unique_ptr_80a71<[T; 0], *mut T>,
                allocator<__Cr_unique_ptr_80a71<[T; 0], *mut T>>,
            >::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<__Cr_unique_ptr_80a71<[T; 0], *mut T>>,
            __Cr_unique_ptr_80a71<[T; 0], *mut T>,
        >::end(
            v as *mut __Cr___split_buffer_size_layout_1fc79<
                __Cr___split_buffer_03b59<__Cr_unique_ptr_80a71<[T; 0], *mut T>>,
                __Cr_unique_ptr_80a71<[T; 0], *mut T>,
            >,
        );
        allocator_traits::<allocator<__Cr_unique_ptr_80a71<[T; 0], *mut T>>>::__Cr_construct_T_T_T_361_883c7(
            *__Cr___vector_layout_98835::<
                __Cr_unique_ptr_80a71<[T; 0], *mut T>,
                allocator<__Cr_unique_ptr_80a71<[T; 0], *mut T>>,
            >::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<__Cr_unique_ptr_80a71<[T; 0], *mut T>>,
            __Cr_unique_ptr_80a71<[T; 0], *mut T>,
        >::__set_sentinel(
            v as *mut __Cr___split_buffer_size_layout_1fc79<
                __Cr___split_buffer_03b59<__Cr_unique_ptr_80a71<[T; 0], *mut T>>,
                __Cr_unique_ptr_80a71<[T; 0], *mut T>,
            >,
            end,
        );
        __Cr___vector_layout_98835::<
            __Cr_unique_ptr_80a71<[T; 0], *mut T>,
            allocator<__Cr_unique_ptr_80a71<[T; 0], *mut T>>,
        >::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<__Cr_unique_ptr_80a71<[T; 0], *mut T>>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_emplace_back_T_1091_a5fdf(
        this: *mut Self,
        __args: *mut __Cr_unique_ptr_80a71<[T; 0], *mut T>,
    ) -> *mut __Cr_unique_ptr_80a71<[T; 0], *mut T>
    where
        __Cr___split_buffer_03b59<__Cr_unique_ptr_80a71<[T; 0], *mut T>>: rt::Destroy,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<__Cr_unique_ptr_80a71<[T; 0], *mut T>>>::__Cr_construct_T_T_T_361_883c7(
                *__Cr___vector_layout_98835::<
                    __Cr_unique_ptr_80a71<[T; 0], *mut T>,
                    allocator<__Cr_unique_ptr_80a71<[T; 0], *mut T>>,
                >::__alloc(&raw mut (*this).__layout_),
                __Cr___vector_layout_98835::<
                    __Cr_unique_ptr_80a71<[T; 0], *mut T>,
                    allocator<__Cr_unique_ptr_80a71<[T; 0], *mut T>>,
                >::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __Cr___vector_layout_98835::<
                __Cr_unique_ptr_80a71<[T; 0], *mut T>,
                allocator<__Cr_unique_ptr_80a71<[T; 0], *mut T>>,
            >::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_T_1060_68c2f(this, __args);
        }
        __Cr___vector_layout_98835::<
            __Cr_unique_ptr_80a71<[T; 0], *mut T>,
            allocator<__Cr_unique_ptr_80a71<[T; 0], *mut T>>,
        >::__end_ptr(&raw mut (*this).__layout_)
        .sub(1)
    }
}

impl<T: Copy>
    __Cr_vector_a38e9<
        __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
        allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_dtor_35863(this: *mut Self) {
        vector___destroy_vector::<
            __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
            allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __Cr_vector_a38e9<
                __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
                allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            >,
        >::__Cr_call_b35a7(&mut vector___destroy_vector::<
            __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
            allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __Cr_vector_a38e9<
                __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
                allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            >,
        >::new(this));
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_push_back_T_73067(
        this: *mut Self,
        __x: *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
    ) where
        __Cr___split_buffer_03b59<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>: rt::Destroy,
    {
        Self::__Cr_emplace_back_T_1091_e9251(this, __x);
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __Cr_push_back_T_356e9(
        this: *mut Self,
        __x: *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
    ) where
        __Cr___split_buffer_03b59<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>: rt::Destroy,
    {
        Self::__Cr_emplace_back_T_1091_046e7(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_daa23(this: *mut Self) {
        Self::__Cr___base_destruct_at_end_T_37dc1(
            this,
            __Cr___vector_layout_98835::<
                __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
                allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            >::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __Cr___base_destruct_at_end_T_37dc1(
        this: *mut Self,
        __new_last: *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
    ) {
        let mut soon_to_be_end = __Cr___vector_layout_98835::<
            __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
            allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>::__Cr_destroy_T_T_372_62c25(*__Cr___vector_layout_98835::<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>, allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>::__alloc(&raw mut (*this).__layout_), soon_to_be_end);
        }
        __Cr___vector_layout_98835::<
            __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
            allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_4d281(this: *mut Self, __n: usize)
    where
        vector__ConstructTransaction<
            __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
            allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __Cr_vector_a38e9<
                __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
                allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            >,
        >: rt::Destroy,
    {
        let mut tx = vector__ConstructTransaction::<
            __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
            allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __Cr_vector_a38e9<
                __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
                allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            >,
        >::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>> != new_end {
            allocator_traits::<allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>::__Cr_construct_T_T_361_6709d(*__Cr___vector_layout_98835::<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>, allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>::__alloc(&raw mut (*this).__layout_), pos);
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }

    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_T_1060_f602b(
        this: *mut Self,
        __args: *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
    ) -> *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>
    where
        __Cr___split_buffer_03b59<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>: rt::Destroy,
    {
        rt::local!(v, __Cr___split_buffer_03b59<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>);
        __Cr___split_buffer_03b59::<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>::__Cr_ctor_usize_usize_T_32af3(v, Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)), Self::size(this), *__Cr___vector_layout_98835::<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>, allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>::__alloc(&raw mut (*this).__layout_));
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
        >::end(
            v as *mut __Cr___split_buffer_size_layout_1fc79<
                __Cr___split_buffer_03b59<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
            >,
        );
        allocator_traits::<allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>::__Cr_construct_T_T_T_361_827cb::<T>(*__Cr___vector_layout_98835::<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>, allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>::__alloc(&raw mut (*this).__layout_), end, __args);
        end = end.add(1);
        __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
        >::__set_sentinel(
            v as *mut __Cr___split_buffer_size_layout_1fc79<
                __Cr___split_buffer_03b59<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
            >,
            end,
        );
        __Cr___vector_layout_98835::<
            __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
            allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_T_1060_4ea51(
        this: *mut Self,
        __args: *mut *mut T,
    ) -> *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>
    where
        __Cr___split_buffer_03b59<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>: rt::Destroy,
    {
        rt::local!(v, __Cr___split_buffer_03b59<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>);
        __Cr___split_buffer_03b59::<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>::__Cr_ctor_usize_usize_T_32af3(v, Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)), Self::size(this), *__Cr___vector_layout_98835::<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>, allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>::__alloc(&raw mut (*this).__layout_));
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
        >::end(
            v as *mut __Cr___split_buffer_size_layout_1fc79<
                __Cr___split_buffer_03b59<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
            >,
        );
        allocator_traits::<allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>::__Cr_construct_T_T_T_361_98ded(*__Cr___vector_layout_98835::<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>, allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>::__alloc(&raw mut (*this).__layout_), end, *__args);
        end = end.add(1);
        __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
        >::__set_sentinel(
            v as *mut __Cr___split_buffer_size_layout_1fc79<
                __Cr___split_buffer_03b59<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
            >,
            end,
        );
        __Cr___vector_layout_98835::<
            __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
            allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[cfg(feature = "torque_base")]
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_T_1060_a8787(
        this: *mut Self,
        __args: *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
    ) -> *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>
    where
        __Cr___split_buffer_03b59<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>: rt::Destroy,
    {
        rt::local!(v, __Cr___split_buffer_03b59<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>);
        __Cr___split_buffer_03b59::<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>::__Cr_ctor_usize_usize_T_95699(v, Self::__Cr___recommend_usize_const_5b00f(this, Self::size(this).wrapping_add(1)), Self::size(this), *__Cr___vector_layout_98835::<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>, allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>::__alloc(&raw mut (*this).__layout_));
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>> =
            __Cr___split_buffer_size_layout_1fc79::<
                __Cr___split_buffer_03b59<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
            >::end(
                v as *mut __Cr___split_buffer_size_layout_1fc79<
                    __Cr___split_buffer_03b59<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                    __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
                >,
            );
        allocator_traits::<allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>::__Cr_construct_T_T_T_361_5044d(*__Cr___vector_layout_98835::<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>, allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>::__alloc(&raw mut (*this).__layout_), end, __args);
        end = end.add(1);
        __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
        >::__set_sentinel(
            v as *mut __Cr___split_buffer_size_layout_1fc79<
                __Cr___split_buffer_03b59<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
            >,
            end,
        );
        __Cr___vector_layout_98835::<
            __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
            allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_1060_2178f(
        this: *mut Self,
    ) -> *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>
    where
        __Cr___split_buffer_03b59<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>: rt::Destroy,
    {
        rt::local!(v, __Cr___split_buffer_03b59<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>);
        __Cr___split_buffer_03b59::<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>::__Cr_ctor_usize_usize_T_32af3(v, Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)), Self::size(this), *__Cr___vector_layout_98835::<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>, allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>::__alloc(&raw mut (*this).__layout_));
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
        >::end(
            v as *mut __Cr___split_buffer_size_layout_1fc79<
                __Cr___split_buffer_03b59<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
            >,
        );
        allocator_traits::<allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>::__Cr_construct_T_T_361_6709d(*__Cr___vector_layout_98835::<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>, allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>::__alloc(&raw mut (*this).__layout_), end);
        end = end.add(1);
        __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
        >::__set_sentinel(
            v as *mut __Cr___split_buffer_size_layout_1fc79<
                __Cr___split_buffer_03b59<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
            >,
            end,
        );
        __Cr___vector_layout_98835::<
            __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
            allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_emplace_back_T_1091_e9251(
        this: *mut Self,
        __args: *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
    ) -> *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>
    where
        __Cr___split_buffer_03b59<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>: rt::Destroy,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>::__Cr_construct_T_T_T_361_827cb::<T>(*__Cr___vector_layout_98835::<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>, allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>::__alloc(&raw mut (*this).__layout_), __Cr___vector_layout_98835::<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>, allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>::__end_ptr(&raw mut (*this).__layout_), __args);
            __Cr___vector_layout_98835::<
                __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
                allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            >::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_T_1060_f602b(this, __args);
        }
        __Cr___vector_layout_98835::<
            __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
            allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >::__end_ptr(&raw mut (*this).__layout_)
        .sub(1)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_emplace_back_T_1091_d12f9(
        this: *mut Self,
        __args: *mut *mut T,
    ) -> *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>
    where
        __Cr___split_buffer_03b59<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>: rt::Destroy,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>::__Cr_construct_T_T_T_361_98ded(*__Cr___vector_layout_98835::<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>, allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>::__alloc(&raw mut (*this).__layout_), __Cr___vector_layout_98835::<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>, allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>::__end_ptr(&raw mut (*this).__layout_), *__args);
            __Cr___vector_layout_98835::<
                __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
                allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            >::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_T_1060_4ea51(this, __args);
        }
        __Cr___vector_layout_98835::<
            __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
            allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >::__end_ptr(&raw mut (*this).__layout_)
        .sub(1)
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __Cr_emplace_back_T_1091_046e7(
        this: *mut Self,
        __args: *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
    ) -> *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>
    where
        __Cr___split_buffer_03b59<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>: rt::Destroy,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>::__Cr_construct_T_T_T_361_5044d(*__Cr___vector_layout_98835::<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>, allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>::__alloc(&raw mut (*this).__layout_), __Cr___vector_layout_98835::<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>, allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>::__end_ptr(&raw mut (*this).__layout_), __args);
            __Cr___vector_layout_98835::<
                __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
                allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            >::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_T_1060_a8787(this, __args);
        }
        __Cr___vector_layout_98835::<
            __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
            allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >::__end_ptr(&raw mut (*this).__layout_)
        .sub(1)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_emplace_back_1091_3f12b(
        this: *mut Self,
    ) -> *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>
    where
        __Cr___split_buffer_03b59<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>: rt::Destroy,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>::__Cr_construct_T_T_361_6709d(*__Cr___vector_layout_98835::<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>, allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>::__alloc(&raw mut (*this).__layout_), __Cr___vector_layout_98835::<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>, allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>::__end_ptr(&raw mut (*this).__layout_));
            __Cr___vector_layout_98835::<
                __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
                allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            >::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_1060_2178f(this);
        }
        __Cr___vector_layout_98835::<
            __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
            allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >::__end_ptr(&raw mut (*this).__layout_)
        .sub(1)
    }
}

#[cfg(feature = "testing")]
impl<T: Copy, U: Copy>
    __Cr_vector_a38e9<
        ParameterizedTestSuiteInfo_InstantiationInfo<T, U>,
        allocator<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_dtor_61c4f(this: *mut Self) {
        vector___destroy_vector::<
            ParameterizedTestSuiteInfo_InstantiationInfo<T, U>,
            allocator<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>,
            __Cr_vector_a38e9<
                ParameterizedTestSuiteInfo_InstantiationInfo<T, U>,
                allocator<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>,
            >,
        >::__Cr_call_07531(&mut vector___destroy_vector::<
            ParameterizedTestSuiteInfo_InstantiationInfo<T, U>,
            allocator<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>,
            __Cr_vector_a38e9<
                ParameterizedTestSuiteInfo_InstantiationInfo<T, U>,
                allocator<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>,
            >,
        >::new(this));
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_clear_190c7(this: *mut Self) {
        Self::__base_destruct_at_end_InstantiationInfo_ptr(
            this,
            __Cr___vector_layout_98835::<
                ParameterizedTestSuiteInfo_InstantiationInfo<T, U>,
                allocator<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>,
            >::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __base_destruct_at_end_InstantiationInfo_ptr(
        this: *mut Self,
        __new_last: *mut ParameterizedTestSuiteInfo_InstantiationInfo<T, U>,
    ) {
        let mut soon_to_be_end = __Cr___vector_layout_98835::<
            ParameterizedTestSuiteInfo_InstantiationInfo<T, U>,
            allocator<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>,
        >::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>>::destroy_allocator_InstantiationInfo_ref(*__Cr___vector_layout_98835::<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>, allocator<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>>::__alloc(&raw mut (*this).__layout_), soon_to_be_end);
        }
        __Cr___vector_layout_98835::<
            ParameterizedTestSuiteInfo_InstantiationInfo<T, U>,
            allocator<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>,
        >::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[cfg(feature = "unittests")]
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_string_ref_fn_ref_fn_ref_i8_ptr_ref_i32_ref_106(
        this: *mut Self,
        __args: *mut basic_string<i8>,
        __args_2: *mut Option<unsafe fn(*mut ParamGenerator<U>)>,
        __args_3: *mut Option<unsafe fn(*mut basic_string<i8>, *const TestParamInfo<U>)>,
        __args_4: *mut *const i8,
        __args_5: *mut i32,
    ) -> *mut ParameterizedTestSuiteInfo_InstantiationInfo<T, U>
    where
        __Cr___split_buffer_03b59<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>: rt::Destroy,
    {
        rt::local!(v, __Cr___split_buffer_03b59<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>);
        __Cr___split_buffer_03b59::<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__Cr___vector_layout_98835::<
                ParameterizedTestSuiteInfo_InstantiationInfo<T, U>,
                allocator<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>,
            >::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>,
            ParameterizedTestSuiteInfo_InstantiationInfo<T, U>,
        >::end(
            v as *mut __Cr___split_buffer_size_layout_1fc79<
                __Cr___split_buffer_03b59<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>,
                ParameterizedTestSuiteInfo_InstantiationInfo<T, U>,
            >,
        );
        allocator_traits::<allocator<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>>::__Cr_construct_allocator_InstantiationInfo_ref_InstantiationIn_cb3e5(*__Cr___vector_layout_98835::<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>, allocator<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>>::__alloc(&raw mut (*this).__layout_), end, __args, __args_2, __args_3, __args_4, __args_5);
        end = end.add(1);
        __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>,
            ParameterizedTestSuiteInfo_InstantiationInfo<T, U>,
        >::__set_sentinel(
            v as *mut __Cr___split_buffer_size_layout_1fc79<
                __Cr___split_buffer_03b59<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>,
                ParameterizedTestSuiteInfo_InstantiationInfo<T, U>,
            >,
            end,
        );
        __Cr___vector_layout_98835::<
            ParameterizedTestSuiteInfo_InstantiationInfo<T, U>,
            allocator<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>,
        >::__Cr___relocate_T_37545(&raw mut (*this).__layout_, v);
        end
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn emplace_back_string_ref_fn_ref_fn_ref_i8_ptr_ref_i32_ref_109(
        this: *mut Self,
        __args: *mut basic_string<i8>,
        __args_2: *mut Option<unsafe fn(*mut ParamGenerator<U>)>,
        __args_3: *mut Option<unsafe fn(*mut basic_string<i8>, *const TestParamInfo<U>)>,
        __args_4: *mut *const i8,
        __args_5: *mut i32,
    ) -> *mut ParameterizedTestSuiteInfo_InstantiationInfo<T, U>
    where
        __Cr___split_buffer_03b59<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>: rt::Destroy,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>>::__Cr_construct_allocator_InstantiationInfo_ref_InstantiationIn_cb3e5(*__Cr___vector_layout_98835::<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>, allocator<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>>::__alloc(&raw mut (*this).__layout_), __Cr___vector_layout_98835::<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>, allocator<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>>::__end_ptr(&raw mut (*this).__layout_), __args, __args_2, __args_3, __args_4, __args_5);
            __Cr___vector_layout_98835::<
                ParameterizedTestSuiteInfo_InstantiationInfo<T, U>,
                allocator<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>,
            >::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_string_ref_fn_ref_fn_ref_i8_ptr_ref_i32_ref_106(
                this, __args, __args_2, __args_3, __args_4, __args_5,
            );
        }
        __Cr___vector_layout_98835::<
            ParameterizedTestSuiteInfo_InstantiationInfo<T, U>,
            allocator<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>,
        >::__end_ptr(&raw mut (*this).__layout_)
        .sub(1)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __Cr_vector_a38e9<Global<T>, allocator<Global<T>>> {
    #[inline]
    pub unsafe fn __Cr_dtor_797b5(this: *mut Self) {
        vector___destroy_vector::<Global<T>, allocator<Global<T>>, __Cr_vector_a38e9<Global<T>, allocator<Global<T>>>>::__Cr_call_95fdd(&mut vector___destroy_vector::<Global<T>, allocator<Global<T>>, __Cr_vector_a38e9<Global<T>, allocator<Global<T>>>>::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_clear_327e9(this: *mut Self) {
        Self::__Cr___base_destruct_at_end_T_d3543(
            this,
            __Cr___vector_layout_98835::<Global<T>, allocator<Global<T>>>::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __Cr___base_destruct_at_end_T_d3543(this: *mut Self, __new_last: *mut Global<T>) {
        let mut soon_to_be_end =
            __Cr___vector_layout_98835::<Global<T>, allocator<Global<T>>>::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<Global<T>>>::__Cr_destroy_T_T_372_58101(
                *__Cr___vector_layout_98835::<Global<T>, allocator<Global<T>>>::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __Cr___vector_layout_98835::<Global<T>, allocator<Global<T>>>::__set_bound_using_pointer(
            &raw mut (*this).__layout_,
            __new_last,
        );
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_Isolate_ptr_ref_T_1060(
        this: *mut Self,
        __args: *mut *mut crate::include::v8_isolate::Isolate,
        __args_2: *mut Local<T>,
    ) -> *mut Global<T>
    where
        __Cr___split_buffer_03b59<Global<T>>: rt::Destroy,
    {
        rt::local!(v, __Cr___split_buffer_03b59<Global<T>>);
        __Cr___split_buffer_03b59::<Global<T>>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__Cr___vector_layout_98835::<Global<T>, allocator<Global<T>>>::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<Global<T>>, Global<T>>::end(
            v as *mut __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Global<T>>, Global<T>>,
        );
        allocator_traits::<allocator<Global<T>>>::construct_Isolate_ptr_ref(
            *__Cr___vector_layout_98835::<Global<T>, allocator<Global<T>>>::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
            *__args_2,
        );
        end = end.add(1);
        __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<Global<T>>, Global<T>>::__set_sentinel(
            v as *mut __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Global<T>>, Global<T>>,
            end,
        );
        __Cr___vector_layout_98835::<Global<T>, allocator<Global<T>>>::__Cr___relocate_T_bdc1f(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_Isolate_ptr_ref_T_1091(
        this: *mut Self,
        __args: *mut *mut crate::include::v8_isolate::Isolate,
        __args_2: *mut Local<T>,
    ) -> *mut Global<T>
    where
        __Cr___split_buffer_03b59<Global<T>>: rt::Destroy,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<Global<T>>>::construct_Isolate_ptr_ref(
                *__Cr___vector_layout_98835::<Global<T>, allocator<Global<T>>>::__alloc(&raw mut (*this).__layout_),
                __Cr___vector_layout_98835::<Global<T>, allocator<Global<T>>>::__end_ptr(&raw mut (*this).__layout_),
                *__args,
                *__args_2,
            );
            __Cr___vector_layout_98835::<Global<T>, allocator<Global<T>>>::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_Isolate_ptr_ref_T_1060(this, __args, __args_2);
        }
        __Cr___vector_layout_98835::<Global<T>, allocator<Global<T>>>::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_SharedLibraryAddress {
    #[inline]
    pub unsafe fn __Cr_dtor_f86e7(this: *mut Self) {
        vector_SharedLibraryAddress___destroy_vector::__Cr_call_a9de2(
            &mut vector_SharedLibraryAddress___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_ca496(this: *mut Self) {
        Self::__base_destruct_at_end_SharedLibraryAddress_ptr(
            this,
            __Cr___vector_layout_b587_cb587::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_SharedLibraryAddress_ptr(
        this: *mut Self,
        __new_last: *mut OS_SharedLibraryAddress,
    ) {
        let mut soon_to_be_end = __Cr___vector_layout_b587_cb587::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<OS_SharedLibraryAddress>>::destroy_SharedLibraryAddress_0(
                *__Cr___vector_layout_b587_cb587::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __Cr___vector_layout_b587_cb587::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_i8_array_ref_usize_ref_usize_ref(
        this: *mut Self,
        __args: *const [i8; 128],
        __args_2: *mut usize,
        __args_3: *const usize,
    ) -> *mut OS_SharedLibraryAddress {
        rt::local!(v, __Cr___split_buffer_03b59<OS_SharedLibraryAddress>);
        __Cr___split_buffer_03b59::<OS_SharedLibraryAddress>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__Cr___vector_layout_b587_cb587::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_4cbd::end(v as *mut __split_buffer_size_layout_4cbd);
        allocator_traits::<allocator<OS_SharedLibraryAddress>>::construct_fe17(
            *__Cr___vector_layout_b587_cb587::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
            __args_3,
        );
        end = end.add(1);
        __split_buffer_size_layout_4cbd::__set_sentinel(v as *mut __split_buffer_size_layout_4cbd, end);
        __Cr___vector_layout_b587_cb587::__relocate___split_buffer_42a4_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_i8_array_ref_usize_ref_usize_ref(
        this: *mut Self,
        __args: *const [i8; 128],
        __args_2: *mut usize,
        __args_3: *const usize,
    ) -> *mut OS_SharedLibraryAddress {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<OS_SharedLibraryAddress>>::construct_fe17(
                *__Cr___vector_layout_b587_cb587::__alloc(&raw mut (*this).__layout_),
                __Cr___vector_layout_b587_cb587::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
                __args_3,
            );
            __Cr___vector_layout_b587_cb587::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_i8_array_ref_usize_ref_usize_ref(this, __args, __args_2, __args_3);
        }
        __Cr___vector_layout_b587_cb587::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __Cr_vector_a38e9<ChunkedStream_Chunk<T>, allocator<ChunkedStream_Chunk<T>>> {
    #[inline]
    pub unsafe fn __Cr_dtor_89c23(this: *mut Self) {
        vector___destroy_vector::<
            ChunkedStream_Chunk<T>,
            allocator<ChunkedStream_Chunk<T>>,
            __Cr_vector_a38e9<ChunkedStream_Chunk<T>, allocator<ChunkedStream_Chunk<T>>>,
        >::__Cr_call_aa747(&mut vector___destroy_vector::<
            ChunkedStream_Chunk<T>,
            allocator<ChunkedStream_Chunk<T>>,
            __Cr_vector_a38e9<ChunkedStream_Chunk<T>, allocator<ChunkedStream_Chunk<T>>>,
        >::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_clear_fe80f(this: *mut Self) {
        Self::__Cr___base_destruct_at_end_Chunk_ptr_46291(
            this,
            __Cr___vector_layout_98835::<ChunkedStream_Chunk<T>, allocator<ChunkedStream_Chunk<T>>>::__begin_ptr(
                &raw mut (*this).__layout_,
            ),
        );
    }

    #[inline]
    pub unsafe fn __Cr___base_destruct_at_end_Chunk_ptr_46291(
        this: *mut Self,
        __new_last: *mut ChunkedStream_Chunk<T>,
    ) {
        let mut soon_to_be_end =
            __Cr___vector_layout_98835::<ChunkedStream_Chunk<T>, allocator<ChunkedStream_Chunk<T>>>::__end_ptr(
                &raw mut (*this).__layout_,
            );
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<ChunkedStream_Chunk<T>>>::__Cr_destroy_allocator_Chunk_ref_Chunk_ptr_372_ed6bd(
                *__Cr___vector_layout_98835::<ChunkedStream_Chunk<T>, allocator<ChunkedStream_Chunk<T>>>::__alloc(
                    &raw mut (*this).__layout_,
                ),
                soon_to_be_end,
            );
        }
        __Cr___vector_layout_98835::<ChunkedStream_Chunk<T>, allocator<ChunkedStream_Chunk<T>>>::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_T_usize_ref_usize_ref_1060(
        this: *mut Self,
        __args: *mut *const T,
        __args_2: *mut usize,
        __args_3: *mut usize,
    ) -> *mut ChunkedStream_Chunk<T>
    where
        __Cr___split_buffer_03b59<ChunkedStream_Chunk<T>>: rt::Destroy,
    {
        rt::local!(v, __Cr___split_buffer_03b59<ChunkedStream_Chunk<T>>);
        __Cr___split_buffer_03b59::<ChunkedStream_Chunk<T>>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__Cr___vector_layout_98835::<ChunkedStream_Chunk<T>, allocator<ChunkedStream_Chunk<T>>>::__alloc(
                &raw mut (*this).__layout_,
            ),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<ChunkedStream_Chunk<T>>,
            ChunkedStream_Chunk<T>,
        >::end(
            v as *mut __Cr___split_buffer_size_layout_1fc79<
                __Cr___split_buffer_03b59<ChunkedStream_Chunk<T>>,
                ChunkedStream_Chunk<T>,
            >,
        );
        allocator_traits::<allocator<ChunkedStream_Chunk<T>>>::construct_allocator_Chunk_ref_Chunk_ptr_T_usize_ref_usize(*__Cr___vector_layout_98835::<ChunkedStream_Chunk<T>, allocator<ChunkedStream_Chunk<T>>>::__alloc(&raw mut (*this).__layout_), end, *__args, *__args_2, *__args_3);
        end = end.add(1);
        __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<ChunkedStream_Chunk<T>>,
            ChunkedStream_Chunk<T>,
        >::__set_sentinel(
            v as *mut __Cr___split_buffer_size_layout_1fc79<
                __Cr___split_buffer_03b59<ChunkedStream_Chunk<T>>,
                ChunkedStream_Chunk<T>,
            >,
            end,
        );
        __Cr___vector_layout_98835::<ChunkedStream_Chunk<T>, allocator<ChunkedStream_Chunk<T>>>::__Cr___relocate_T_465dd(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_T_usize_ref_usize_ref_1091(
        this: *mut Self,
        __args: *mut *const T,
        __args_2: *mut usize,
        __args_3: *mut usize,
    ) -> *mut ChunkedStream_Chunk<T>
    where
        __Cr___split_buffer_03b59<ChunkedStream_Chunk<T>>: rt::Destroy,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<ChunkedStream_Chunk<T>>>::construct_allocator_Chunk_ref_Chunk_ptr_T_usize_ref_usize(*__Cr___vector_layout_98835::<ChunkedStream_Chunk<T>, allocator<ChunkedStream_Chunk<T>>>::__alloc(&raw mut (*this).__layout_), __Cr___vector_layout_98835::<ChunkedStream_Chunk<T>, allocator<ChunkedStream_Chunk<T>>>::__end_ptr(&raw mut (*this).__layout_), *__args, *__args_2, *__args_3);
            __Cr___vector_layout_98835::<ChunkedStream_Chunk<T>, allocator<ChunkedStream_Chunk<T>>>::__change_size(
                &raw mut (*this).__layout_,
                1,
            );
        } else {
            Self::__emplace_back_slow_path_T_usize_ref_usize_ref_1060(this, __args, __args_2, __args_3);
        }
        __Cr___vector_layout_98835::<ChunkedStream_Chunk<T>, allocator<ChunkedStream_Chunk<T>>>::__end_ptr(
            &raw mut (*this).__layout_,
        )
        .sub(1)
    }
}

#[cfg(feature = "tests")]
impl<T: Copy> __Cr_vector_a38e9<Collector_Chunk<T>, allocator<Collector_Chunk<T>>> {
    #[inline]
    pub unsafe fn __Cr_dtor_de261(this: *mut Self) {
        vector___destroy_vector::<
            Collector_Chunk<T>,
            allocator<Collector_Chunk<T>>,
            __Cr_vector_a38e9<Collector_Chunk<T>, allocator<Collector_Chunk<T>>>,
        >::__Cr_call_5dfb5(&mut vector___destroy_vector::<
            Collector_Chunk<T>,
            allocator<Collector_Chunk<T>>,
            __Cr_vector_a38e9<Collector_Chunk<T>, allocator<Collector_Chunk<T>>>,
        >::new(this));
    }

    #[inline]
    pub unsafe fn push_back_Chunk_ref(this: *mut Self, __x: *mut Collector_Chunk<T>)
    where
        __Cr___split_buffer_03b59<Collector_Chunk<T>>: rt::Destroy,
    {
        Self::emplace_back_Chunk_ref(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_fb903(this: *mut Self) {
        Self::__Cr___base_destruct_at_end_Chunk_ptr_546a1(
            this,
            __Cr___vector_layout_98835::<Collector_Chunk<T>, allocator<Collector_Chunk<T>>>::__begin_ptr(
                &raw mut (*this).__layout_,
            ),
        );
    }

    #[inline]
    pub unsafe fn __Cr___base_destruct_at_end_Chunk_ptr_546a1(this: *mut Self, __new_last: *mut Collector_Chunk<T>) {
        let mut soon_to_be_end =
            __Cr___vector_layout_98835::<Collector_Chunk<T>, allocator<Collector_Chunk<T>>>::__end_ptr(
                &raw mut (*this).__layout_,
            );
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<Collector_Chunk<T>>>::__Cr_destroy_allocator_Chunk_ref_Chunk_ptr_372_0e275(
                *__Cr___vector_layout_98835::<Collector_Chunk<T>, allocator<Collector_Chunk<T>>>::__alloc(
                    &raw mut (*this).__layout_,
                ),
                soon_to_be_end,
            );
        }
        __Cr___vector_layout_98835::<Collector_Chunk<T>, allocator<Collector_Chunk<T>>>::__set_bound_using_pointer(
            &raw mut (*this).__layout_,
            __new_last,
        );
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_Chunk_ref(
        this: *mut Self,
        __args: *mut Collector_Chunk<T>,
    ) -> *mut Collector_Chunk<T>
    where
        __Cr___split_buffer_03b59<Collector_Chunk<T>>: rt::Destroy,
    {
        rt::local!(v, __Cr___split_buffer_03b59<Collector_Chunk<T>>);
        __Cr___split_buffer_03b59::<Collector_Chunk<T>>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__Cr___vector_layout_98835::<Collector_Chunk<T>, allocator<Collector_Chunk<T>>>::__alloc(
                &raw mut (*this).__layout_,
            ),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<Collector_Chunk<T>>,
            Collector_Chunk<T>,
        >::end(
            v as *mut __Cr___split_buffer_size_layout_1fc79<
                __Cr___split_buffer_03b59<Collector_Chunk<T>>,
                Collector_Chunk<T>,
            >,
        );
        allocator_traits::<allocator<Collector_Chunk<T>>>::__Cr_construct_allocator_Chunk_ref_Chunk_ptr_Chunk_ref_361_90981(*__Cr___vector_layout_98835::<Collector_Chunk<T>, allocator<Collector_Chunk<T>>>::__alloc(&raw mut (*this).__layout_), end, __args);
        end = end.add(1);
        __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<Collector_Chunk<T>>, Collector_Chunk<T>>::__set_sentinel(v as *mut __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Collector_Chunk<T>>, Collector_Chunk<T>>, end);
        __Cr___vector_layout_98835::<Collector_Chunk<T>, allocator<Collector_Chunk<T>>>::__Cr___relocate_T_98609(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_Chunk_ref(this: *mut Self, __args: *mut Collector_Chunk<T>) -> *mut Collector_Chunk<T>
    where
        __Cr___split_buffer_03b59<Collector_Chunk<T>>: rt::Destroy,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<Collector_Chunk<T>>>::__Cr_construct_allocator_Chunk_ref_Chunk_ptr_Chunk_ref_361_90981(*__Cr___vector_layout_98835::<Collector_Chunk<T>, allocator<Collector_Chunk<T>>>::__alloc(&raw mut (*this).__layout_), __Cr___vector_layout_98835::<Collector_Chunk<T>, allocator<Collector_Chunk<T>>>::__end_ptr(&raw mut (*this).__layout_), __args);
            __Cr___vector_layout_98835::<Collector_Chunk<T>, allocator<Collector_Chunk<T>>>::__change_size(
                &raw mut (*this).__layout_,
                1,
            );
        } else {
            Self::__emplace_back_slow_path_Chunk_ref(this, __args);
        }
        __Cr___vector_layout_98835::<Collector_Chunk<T>, allocator<Collector_Chunk<T>>>::__end_ptr(
            &raw mut (*this).__layout_,
        )
        .sub(1)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __Cr_vector_a38e9<JsonParser_JsonContinuation<T>, allocator<JsonParser_JsonContinuation<T>>> {
    #[inline]
    pub unsafe fn __Cr_dtor_0bc61(this: *mut Self) {
        vector___destroy_vector::<
            JsonParser_JsonContinuation<T>,
            allocator<JsonParser_JsonContinuation<T>>,
            __Cr_vector_a38e9<JsonParser_JsonContinuation<T>, allocator<JsonParser_JsonContinuation<T>>>,
        >::__Cr_call_a98c3(&mut vector___destroy_vector::<
            JsonParser_JsonContinuation<T>,
            allocator<JsonParser_JsonContinuation<T>>,
            __Cr_vector_a38e9<JsonParser_JsonContinuation<T>, allocator<JsonParser_JsonContinuation<T>>>,
        >::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_pop_back_f9421(this: *mut Self) {
        rt::check!(!Self::empty(this), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:504: libc++ Hardening assertion !empty() failed: vector::pop_back called on an empty vector\n".as_ptr()));
        allocator_traits::<allocator<JsonParser_JsonContinuation<T>>>::destroy_allocator_JsonContinuation_ref(*__Cr___vector_layout_98835::<JsonParser_JsonContinuation<T>, allocator<JsonParser_JsonContinuation<T>>>::__alloc(&raw mut (*this).__layout_), __Cr___vector_layout_98835::<JsonParser_JsonContinuation<T>, allocator<JsonParser_JsonContinuation<T>>>::__end_ptr(&raw mut (*this).__layout_).sub(1));
        __Cr___vector_layout_98835::<JsonParser_JsonContinuation<T>, allocator<JsonParser_JsonContinuation<T>>>::__change_size(&raw mut (*this).__layout_, -1);
    }

    #[inline]
    pub unsafe fn __Cr_clear_2c8a9(this: *mut Self) {
        Self::__base_destruct_at_end_JsonContinuation_ptr(this, __Cr___vector_layout_98835::<JsonParser_JsonContinuation<T>, allocator<JsonParser_JsonContinuation<T>>>::__begin_ptr(&raw mut (*this).__layout_));
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_JsonContinuation_ptr(
        this: *mut Self,
        __new_last: *mut JsonParser_JsonContinuation<T>,
    ) {
        let mut soon_to_be_end = __Cr___vector_layout_98835::<
            JsonParser_JsonContinuation<T>,
            allocator<JsonParser_JsonContinuation<T>>,
        >::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<JsonParser_JsonContinuation<T>>>::destroy_allocator_JsonContinuation_ref(*__Cr___vector_layout_98835::<JsonParser_JsonContinuation<T>, allocator<JsonParser_JsonContinuation<T>>>::__alloc(&raw mut (*this).__layout_), soon_to_be_end);
        }
        __Cr___vector_layout_98835::<JsonParser_JsonContinuation<T>, allocator<JsonParser_JsonContinuation<T>>>::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_3284f(this: *mut Self, __n: usize)
    where
        __Cr___split_buffer_03b59<JsonParser_JsonContinuation<T>>: rt::Destroy,
    {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __Cr___split_buffer_03b59<JsonParser_JsonContinuation<T>>);
            __Cr___split_buffer_03b59::<JsonParser_JsonContinuation<T>>::__Cr_ctor_usize_usize_T_32af3(v, __n, Self::size(this), *__Cr___vector_layout_98835::<JsonParser_JsonContinuation<T>, allocator<JsonParser_JsonContinuation<T>>>::__alloc(&raw mut (*this).__layout_));
            let _v = rt::guard(v);
            __Cr___vector_layout_98835::<JsonParser_JsonContinuation<T>, allocator<JsonParser_JsonContinuation<T>>>::__Cr___relocate_T_ebe2b(&raw mut (*this).__layout_, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_JsonContinuation_ref(
        this: *mut Self,
        __args: *mut JsonParser_JsonContinuation<T>,
    ) -> *mut JsonParser_JsonContinuation<T>
    where
        __Cr___split_buffer_03b59<JsonParser_JsonContinuation<T>>: rt::Destroy,
    {
        rt::local!(v, __Cr___split_buffer_03b59<JsonParser_JsonContinuation<T>>);
        __Cr___split_buffer_03b59::<JsonParser_JsonContinuation<T>>::__Cr_ctor_usize_usize_T_32af3(v, Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)), Self::size(this), *__Cr___vector_layout_98835::<JsonParser_JsonContinuation<T>, allocator<JsonParser_JsonContinuation<T>>>::__alloc(&raw mut (*this).__layout_));
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<JsonParser_JsonContinuation<T>>,
            JsonParser_JsonContinuation<T>,
        >::end(
            v as *mut __Cr___split_buffer_size_layout_1fc79<
                __Cr___split_buffer_03b59<JsonParser_JsonContinuation<T>>,
                JsonParser_JsonContinuation<T>,
            >,
        );
        allocator_traits::<allocator<JsonParser_JsonContinuation<T>>>::construct_allocator_JsonContinuation_ref(*__Cr___vector_layout_98835::<JsonParser_JsonContinuation<T>, allocator<JsonParser_JsonContinuation<T>>>::__alloc(&raw mut (*this).__layout_), end, __args);
        end = end.add(1);
        __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<JsonParser_JsonContinuation<T>>,
            JsonParser_JsonContinuation<T>,
        >::__set_sentinel(
            v as *mut __Cr___split_buffer_size_layout_1fc79<
                __Cr___split_buffer_03b59<JsonParser_JsonContinuation<T>>,
                JsonParser_JsonContinuation<T>,
            >,
            end,
        );
        __Cr___vector_layout_98835::<JsonParser_JsonContinuation<T>, allocator<JsonParser_JsonContinuation<T>>>::__Cr___relocate_T_ebe2b(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_JsonContinuation_ref(
        this: *mut Self,
        __args: *mut JsonParser_JsonContinuation<T>,
    ) -> *mut JsonParser_JsonContinuation<T>
    where
        __Cr___split_buffer_03b59<JsonParser_JsonContinuation<T>>: rt::Destroy,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<JsonParser_JsonContinuation<T>>>::construct_allocator_JsonContinuation_ref(*__Cr___vector_layout_98835::<JsonParser_JsonContinuation<T>, allocator<JsonParser_JsonContinuation<T>>>::__alloc(&raw mut (*this).__layout_), __Cr___vector_layout_98835::<JsonParser_JsonContinuation<T>, allocator<JsonParser_JsonContinuation<T>>>::__end_ptr(&raw mut (*this).__layout_), __args);
            __Cr___vector_layout_98835::<JsonParser_JsonContinuation<T>, allocator<JsonParser_JsonContinuation<T>>>::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_JsonContinuation_ref(this, __args);
        }
        __Cr___vector_layout_98835::<JsonParser_JsonContinuation<T>, allocator<JsonParser_JsonContinuation<T>>>::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl<T: Copy> __Cr_vector_a38e9<__Cr_tuple_39ed7<T>, allocator<__Cr_tuple_39ed7<T>>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_ctor_T_60ff5(this: *mut Self, __x: *const Self)
    where
        vector__ConstructTransaction<
            __Cr_tuple_39ed7<T>,
            allocator<__Cr_tuple_39ed7<T>>,
            __Cr_vector_a38e9<__Cr_tuple_39ed7<T>, allocator<__Cr_tuple_39ed7<T>>>,
        >: rt::Destroy,
    {
        (*this).__layout_ =
            __Cr___vector_layout_98835::<__Cr_tuple_39ed7<T>, allocator<__Cr_tuple_39ed7<T>>>::__Cr_new_T_3ed6f(
                allocator_traits::<allocator<__Cr_tuple_39ed7<T>>>::select_on_container_copy_construction(
                    *__Cr___vector_layout_98835::<__Cr_tuple_39ed7<T>, allocator<__Cr_tuple_39ed7<T>>>::__alloc_const(
                        &raw const (*__x).__layout_,
                    ),
                ),
            );
        Self::__Cr___init_with_size_T_T_usize_630_e5fef(
            this,
            __Cr___vector_layout_98835::<__Cr_tuple_39ed7<T>, allocator<__Cr_tuple_39ed7<T>>>::__begin_ptr_const(
                &raw const (*__x).__layout_,
            ),
            __Cr___vector_layout_98835::<__Cr_tuple_39ed7<T>, allocator<__Cr_tuple_39ed7<T>>>::__end_ptr_const(
                &raw const (*__x).__layout_,
            ),
            Self::size(__x),
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr___init_with_size_T_T_usize_630_e5fef(
        this: *mut Self,
        __first: *const __Cr_tuple_39ed7<T>,
        __last: *const __Cr_tuple_39ed7<T>,
        __n: usize,
    ) where
        vector__ConstructTransaction<
            __Cr_tuple_39ed7<T>,
            allocator<__Cr_tuple_39ed7<T>>,
            __Cr_vector_a38e9<__Cr_tuple_39ed7<T>, allocator<__Cr_tuple_39ed7<T>>>,
        >: rt::Destroy,
    {
        let mut guard = rt::room::<
            __exception_guard_noexceptions<
                vector___destroy_vector<
                    __Cr_tuple_39ed7<T>,
                    allocator<__Cr_tuple_39ed7<T>>,
                    __Cr_vector_a38e9<__Cr_tuple_39ed7<T>, allocator<__Cr_tuple_39ed7<T>>>,
                >,
            >,
        >();
        __Cr___make_exception_guard_T_135_366b1::<
            vector___destroy_vector<
                __Cr_tuple_39ed7<T>,
                allocator<__Cr_tuple_39ed7<T>>,
                __Cr_vector_a38e9<__Cr_tuple_39ed7<T>, allocator<__Cr_tuple_39ed7<T>>>,
            >,
        >(
            &raw mut guard,
            vector___destroy_vector::<
                __Cr_tuple_39ed7<T>,
                allocator<__Cr_tuple_39ed7<T>>,
                __Cr_vector_a38e9<__Cr_tuple_39ed7<T>, allocator<__Cr_tuple_39ed7<T>>>,
            >::new(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_cbe09(this, __n);
            Self::__Cr___construct_at_end_T_T_usize_919_c6e63(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<
            vector___destroy_vector<
                __Cr_tuple_39ed7<T>,
                allocator<__Cr_tuple_39ed7<T>>,
                __Cr_vector_a38e9<__Cr_tuple_39ed7<T>, allocator<__Cr_tuple_39ed7<T>>>,
            >,
        >::__complete(&raw mut guard);
    }
}

impl<T: Copy>
    __Cr_vector_a38e9<
        pair<basic_string_view<i8, char_traits_i8>, T>,
        allocator<pair<basic_string_view<i8, char_traits_i8>, T>>,
    >
{
    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn __Cr_op_assign_T_a3ac5(
        this: *mut Self,
        __il: initializer_list<pair<basic_string_view<i8, char_traits_i8>, T>>,
    ) -> *mut Self
    where
        vector__ConstructTransaction<
            pair<basic_string_view<i8, char_traits_i8>, T>,
            allocator<pair<basic_string_view<i8, char_traits_i8>, T>>,
            __Cr_vector_a38e9<
                pair<basic_string_view<i8, char_traits_i8>, T>,
                allocator<pair<basic_string_view<i8, char_traits_i8>, T>>,
            >,
        >: rt::Destroy,
    {
        Self::__Cr_assign_T_T_319_96615(this, __il.begin(), __il.end());
        this
    }

    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn __Cr_assign_T_T_319_96615(
        this: *mut Self,
        __first: *const pair<basic_string_view<i8, char_traits_i8>, T>,
        __last: *const pair<basic_string_view<i8, char_traits_i8>, T>,
    ) where
        vector__ConstructTransaction<
            pair<basic_string_view<i8, char_traits_i8>, T>,
            allocator<pair<basic_string_view<i8, char_traits_i8>, T>>,
            __Cr_vector_a38e9<
                pair<basic_string_view<i8, char_traits_i8>, T>,
                allocator<pair<basic_string_view<i8, char_traits_i8>, T>>,
            >,
        >: rt::Destroy,
    {
        Self::__Cr___assign_with_size_T_T_isize_994_3c9a1(
            this,
            __first,
            __last,
            __Cr_distance_T_T_73_8171f::<pair<basic_string_view<i8, char_traits_i8>, T>>(__first, __last),
        );
    }

    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn __Cr___assign_with_size_T_T_isize_994_3c9a1(
        this: *mut Self,
        __first: *const pair<basic_string_view<i8, char_traits_i8>, T>,
        __last: *const pair<basic_string_view<i8, char_traits_i8>, T>,
        __n: isize,
    ) where
        vector__ConstructTransaction<
            pair<basic_string_view<i8, char_traits_i8>, T>,
            allocator<pair<basic_string_view<i8, char_traits_i8>, T>>,
            __Cr_vector_a38e9<
                pair<basic_string_view<i8, char_traits_i8>, T>,
                allocator<pair<basic_string_view<i8, char_traits_i8>, T>>,
            >,
        >: rt::Destroy,
    {
        let new_size = __n as usize;
        if new_size <= Self::capacity(this) {
            let size = Self::size(this);
            if new_size > size {
                let mid = __Cr___copy_n_T_isize_T_35_40b45::<basic_string_view<i8, char_traits_i8>, T>(
                    __first,
                    size as isize,
                    __Cr___vector_layout_98835::<
                        pair<basic_string_view<i8, char_traits_i8>, T>,
                        allocator<pair<basic_string_view<i8, char_traits_i8>, T>>,
                    >::__begin_ptr(&raw mut (*this).__layout_),
                )
                .__in_;
                Self::__Cr___construct_at_end_T_T_usize_919_f81b1(this, mid, __last, new_size.wrapping_sub(size));
            } else {
                let m = __Cr___copy_T_T_T_122_54d8b::<basic_string_view<i8, char_traits_i8>, T>(
                    __first,
                    __last,
                    __Cr___vector_layout_98835::<
                        pair<basic_string_view<i8, char_traits_i8>, T>,
                        allocator<pair<basic_string_view<i8, char_traits_i8>, T>>,
                    >::__begin_ptr(&raw mut (*this).__layout_),
                )
                .__out_;
                Self::__destruct_at_end(this, m);
            }
        } else {
            Self::__Cr___vdeallocate_7c13d(this);
            Self::__Cr___vallocate_usize_2350b(this, Self::__Cr___recommend_usize_const_c7cfd(this, new_size));
            Self::__Cr___construct_at_end_T_T_usize_919_f81b1(this, __first, __last, new_size);
        }
    }
}

impl<T: Copy> __Cr_vector_a38e9<shared_ptr<T>, allocator<shared_ptr<T>>> {
    #[inline]
    pub unsafe fn __Cr_op_assign_T_e0f4b(this: *mut Self, __x: *mut Self) -> *mut Self {
        Self::__Cr___move_assign_T_true_type_cf8bd(this, __x, rt::zeroed!(integral_constant<bool>));
        this
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_push_back_T_8df2d(this: *mut Self, __x: *mut shared_ptr<T>)
    where
        __Cr___split_buffer_03b59<shared_ptr<T>>: rt::Destroy,
    {
        Self::__Cr_emplace_back_T_1091_0c095(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr___vdeallocate_14361(this: *mut Self) {
        if !__Cr___vector_layout_98835::<shared_ptr<T>, allocator<shared_ptr<T>>>::__begin_ptr(
            &raw mut (*this).__layout_,
        )
        .is_null()
        {
            Self::__Cr_clear_ba729(this);
            allocator_traits::<allocator<shared_ptr<T>>>::__Cr_deallocate_T_T_usize_3a201(
                __Cr___vector_layout_98835::<shared_ptr<T>, allocator<shared_ptr<T>>>::__alloc(
                    &raw mut (*this).__layout_,
                ),
                __Cr___vector_layout_98835::<shared_ptr<T>, allocator<shared_ptr<T>>>::__begin_ptr(
                    &raw mut (*this).__layout_,
                ),
                Self::capacity(this),
            );
            __Cr___vector_layout_98835::<shared_ptr<T>, allocator<shared_ptr<T>>>::__reset_without_allocator(
                &raw mut (*this).__layout_,
            );
        }
    }

    #[inline]
    pub unsafe fn __Cr___move_assign_T_true_type_cf8bd(this: *mut Self, __c: *mut Self, p2: integral_constant<bool>) {
        Self::__Cr___vdeallocate_14361(this);
        Self::__move_assign_alloc(this, __c); // this can throw
        __Cr___vector_layout_98835::<shared_ptr<T>, allocator<shared_ptr<T>>>::__move_assign_without_allocator(
            &raw mut (*this).__layout_,
            &raw mut (*__c).__layout_,
        );
    }

    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_T_1060_2bd01(
        this: *mut Self,
        __args: *mut shared_ptr<T>,
    ) -> *mut shared_ptr<T>
    where
        __Cr___split_buffer_03b59<shared_ptr<T>>: rt::Destroy,
    {
        rt::local!(v, __Cr___split_buffer_03b59<shared_ptr<T>>);
        __Cr___split_buffer_03b59::<shared_ptr<T>>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__Cr___vector_layout_98835::<shared_ptr<T>, allocator<shared_ptr<T>>>::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end =
            __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<shared_ptr<T>>, shared_ptr<T>>::end(
                v as *mut __Cr___split_buffer_size_layout_1fc79<
                    __Cr___split_buffer_03b59<shared_ptr<T>>,
                    shared_ptr<T>,
                >,
            );
        allocator_traits::<allocator<shared_ptr<T>>>::__Cr_construct_T_T_T_361_fe785::<T>(
            *__Cr___vector_layout_98835::<shared_ptr<T>, allocator<shared_ptr<T>>>::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<shared_ptr<T>>, shared_ptr<T>>::__set_sentinel(v as *mut __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<shared_ptr<T>>, shared_ptr<T>>, end);
        __Cr___vector_layout_98835::<shared_ptr<T>, allocator<shared_ptr<T>>>::__Cr___relocate_T_1d32f::<
            __Cr___split_buffer_03b59<shared_ptr<T>>,
        >(&raw mut (*this).__layout_, v);
        end
    }

    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_T_1060_8350f(
        this: *mut Self,
        __args: *mut shared_ptr<T>,
    ) -> *mut shared_ptr<T>
    where
        __Cr___split_buffer_03b59<shared_ptr<T>>: rt::Destroy,
    {
        rt::local!(v, __Cr___split_buffer_03b59<shared_ptr<T>>);
        __Cr___split_buffer_03b59::<shared_ptr<T>>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__Cr___vector_layout_98835::<shared_ptr<T>, allocator<shared_ptr<T>>>::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end =
            __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<shared_ptr<T>>, shared_ptr<T>>::end(
                v as *mut __Cr___split_buffer_size_layout_1fc79<
                    __Cr___split_buffer_03b59<shared_ptr<T>>,
                    shared_ptr<T>,
                >,
            );
        allocator_traits::<allocator<shared_ptr<T>>>::__Cr_construct_T_T_T_361_7131f::<T, *mut T>(
            *__Cr___vector_layout_98835::<shared_ptr<T>, allocator<shared_ptr<T>>>::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
        );
        end = end.add(1);
        __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<shared_ptr<T>>, shared_ptr<T>>::__set_sentinel(v as *mut __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<shared_ptr<T>>, shared_ptr<T>>, end);
        __Cr___vector_layout_98835::<shared_ptr<T>, allocator<shared_ptr<T>>>::__Cr___relocate_T_1d32f::<
            __Cr___split_buffer_03b59<shared_ptr<T>>,
        >(&raw mut (*this).__layout_, v);
        end
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_emplace_back_T_1091_0c095(this: *mut Self, __args: *mut shared_ptr<T>) -> *mut shared_ptr<T>
    where
        __Cr___split_buffer_03b59<shared_ptr<T>>: rt::Destroy,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<shared_ptr<T>>>::__Cr_construct_T_T_T_361_fe785::<T>(
                *__Cr___vector_layout_98835::<shared_ptr<T>, allocator<shared_ptr<T>>>::__alloc(
                    &raw mut (*this).__layout_,
                ),
                __Cr___vector_layout_98835::<shared_ptr<T>, allocator<shared_ptr<T>>>::__end_ptr(
                    &raw mut (*this).__layout_,
                ),
                __args,
            );
            __Cr___vector_layout_98835::<shared_ptr<T>, allocator<shared_ptr<T>>>::__change_size(
                &raw mut (*this).__layout_,
                1,
            );
        } else {
            Self::__Cr___emplace_back_slow_path_T_1060_2bd01(this, __args);
        }
        __Cr___vector_layout_98835::<shared_ptr<T>, allocator<shared_ptr<T>>>::__end_ptr(&raw mut (*this).__layout_)
            .sub(1)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_emplace_back_T_1091_abcdb(this: *mut Self, __args: *mut shared_ptr<T>) -> *mut shared_ptr<T>
    where
        __Cr___split_buffer_03b59<shared_ptr<T>>: rt::Destroy,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<shared_ptr<T>>>::__Cr_construct_T_T_T_361_7131f::<T, *mut T>(
                *__Cr___vector_layout_98835::<shared_ptr<T>, allocator<shared_ptr<T>>>::__alloc(
                    &raw mut (*this).__layout_,
                ),
                __Cr___vector_layout_98835::<shared_ptr<T>, allocator<shared_ptr<T>>>::__end_ptr(
                    &raw mut (*this).__layout_,
                ),
                *__args,
            );
            __Cr___vector_layout_98835::<shared_ptr<T>, allocator<shared_ptr<T>>>::__change_size(
                &raw mut (*this).__layout_,
                1,
            );
        } else {
            Self::__Cr___emplace_back_slow_path_T_1060_8350f(this, __args);
        }
        __Cr___vector_layout_98835::<shared_ptr<T>, allocator<shared_ptr<T>>>::__end_ptr(&raw mut (*this).__layout_)
            .sub(1)
    }
}

impl<T: Copy, U: Copy> __Cr_vector_a38e9<pair<T, U>, allocator<pair<T, U>>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_assign_T_T_319_308ab(this: *mut Self, __first: *const pair<T, U>, __last: *const pair<T, U>)
    where
        vector__ConstructTransaction<
            pair<T, U>,
            allocator<pair<T, U>>,
            __Cr_vector_a38e9<pair<T, U>, allocator<pair<T, U>>>,
        >: rt::Destroy,
    {
        Self::__Cr___assign_with_size_T_T_isize_994_84d19(
            this,
            __first,
            __last,
            __Cr_distance_T_T_73_8171f::<pair<T, U>>(__first, __last),
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_op_assign_T_07a5f(this: *mut Self, __x: *const Self) -> *mut Self
    where
        vector__ConstructTransaction<
            pair<T, U>,
            allocator<pair<T, U>>,
            __Cr_vector_a38e9<pair<T, U>, allocator<pair<T, U>>>,
        >: rt::Destroy,
    {
        if this as *const Self != __x {
            Self::__Cr_assign_T_T_319_308ab(
                this,
                __Cr___vector_layout_98835::<pair<T, U>, allocator<pair<T, U>>>::__begin_ptr_const(
                    &raw const (*__x).__layout_,
                ),
                __Cr___vector_layout_98835::<pair<T, U>, allocator<pair<T, U>>>::__end_ptr_const(
                    &raw const (*__x).__layout_,
                ),
            );
        }
        this
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___assign_with_size_T_T_isize_994_84d19(
        this: *mut Self,
        __first: *const pair<T, U>,
        __last: *const pair<T, U>,
        __n: isize,
    ) where
        vector__ConstructTransaction<
            pair<T, U>,
            allocator<pair<T, U>>,
            __Cr_vector_a38e9<pair<T, U>, allocator<pair<T, U>>>,
        >: rt::Destroy,
    {
        let new_size = __n as usize;
        if new_size <= Self::capacity(this) {
            let size = Self::size(this);
            if new_size > size {
                let mid = __Cr___copy_n_T_isize_T_35_40b45::<T, U>(
                    __first,
                    size as isize,
                    __Cr___vector_layout_98835::<pair<T, U>, allocator<pair<T, U>>>::__begin_ptr(
                        &raw mut (*this).__layout_,
                    ),
                )
                .__in_;
                Self::__Cr___construct_at_end_T_T_usize_919_c6e63(this, mid, __last, new_size.wrapping_sub(size));
            } else {
                let m = __Cr___copy_T_T_T_122_54d8b::<T, U>(
                    __first,
                    __last,
                    __Cr___vector_layout_98835::<pair<T, U>, allocator<pair<T, U>>>::__begin_ptr(
                        &raw mut (*this).__layout_,
                    ),
                )
                .__out_;
                Self::__destruct_at_end(this, m);
            }
        } else {
            Self::__Cr___vdeallocate_7c13d(this);
            Self::__Cr___vallocate_usize_2350b(this, Self::__Cr___recommend_usize_const_c7cfd(this, new_size));
            Self::__Cr___construct_at_end_T_T_usize_919_c6e63(this, __first, __last, new_size);
        }
    }

    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_T_T_1060_dde93(
        this: *mut Self,
        __args: T,
        __args_2: U,
    ) -> *mut pair<T, U>
    where
        __Cr___split_buffer_03b59<pair<T, U>>: rt::Destroy,
    {
        rt::local!(v, __Cr___split_buffer_03b59<pair<T, U>>);
        __Cr___split_buffer_03b59::<pair<T, U>>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__Cr___vector_layout_98835::<pair<T, U>, allocator<pair<T, U>>>::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<pair<T, U>>, pair<T, U>>::end(
            v as *mut __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<pair<T, U>>, pair<T, U>>,
        );
        allocator_traits::<allocator<pair<T, U>>>::__Cr_construct_T_T_T_T_361_ee42d::<allocator<pair<T, U>>, T, U>(
            *__Cr___vector_layout_98835::<pair<T, U>, allocator<pair<T, U>>>::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
        );
        end = end.add(1);
        __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<pair<T, U>>, pair<T, U>>::__set_sentinel(
            v as *mut __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<pair<T, U>>, pair<T, U>>,
            end,
        );
        __Cr___vector_layout_98835::<pair<T, U>, allocator<pair<T, U>>>::__Cr___relocate_T_1d32f::<
            __Cr___split_buffer_03b59<pair<T, U>>,
        >(&raw mut (*this).__layout_, v);
        end
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_emplace_back_T_T_1091_e37cb(this: *mut Self, __args: T, __args_2: U) -> *mut pair<T, U>
    where
        __Cr___split_buffer_03b59<pair<T, U>>: rt::Destroy,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<pair<T, U>>>::__Cr_construct_T_T_T_T_361_ee42d::<allocator<pair<T, U>>, T, U>(
                *__Cr___vector_layout_98835::<pair<T, U>, allocator<pair<T, U>>>::__alloc(&raw mut (*this).__layout_),
                __Cr___vector_layout_98835::<pair<T, U>, allocator<pair<T, U>>>::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
            );
            __Cr___vector_layout_98835::<pair<T, U>, allocator<pair<T, U>>>::__change_size(
                &raw mut (*this).__layout_,
                1,
            );
        } else {
            Self::__Cr___emplace_back_slow_path_T_T_1060_dde93(this, __args, __args_2);
        }
        __Cr___vector_layout_98835::<pair<T, U>, allocator<pair<T, U>>>::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn __Cr_erase_T_56839(
        this: *mut Self,
        __position: __wrap_iter<*const pair<T, U>>,
    ) -> __wrap_iter<*mut pair<T, U>> {
        rt::check!(!op_eq_194::<pair<T, U>>(__position, Self::end(this)), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:1104: libc++ Hardening assertion __position != end() failed: vector::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let ps = __Cr_op_sub_T_T_218_d2053::<pair<T, U>>(__position, Self::cbegin(this));
        let p =
            __Cr___vector_layout_98835::<pair<T, U>, allocator<pair<T, U>>>::__begin_ptr(&raw mut (*this).__layout_)
                .offset(ps);
        Self::__destruct_at_end(
            this,
            __Cr_move__T_T_T_118_c728d::<T, U>(
                p.add(1),
                __Cr___vector_layout_98835::<pair<T, U>, allocator<pair<T, U>>>::__end_ptr(&raw mut (*this).__layout_),
                p,
            ),
        );
        Self::__make_iter(this, p)
    }
}

impl<_Tp: Copy, _Allocator: Copy> __Cr_vector_e8887<_Tp, _Allocator> {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter<*mut _Tp> {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption(__Cr___vector_layout_a0653::<_Tp, _Allocator>::__begin_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter<*mut _Tp> {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption(__Cr___vector_layout_a0653::<_Tp, _Allocator>::__end_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }

    ///
    /// [vector.capacity], capacity
    ///
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __Cr___vector_layout_a0653::<_Tp, _Allocator>::__size(&raw const (*this).__layout_)
    }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __Cr___vector_layout_a0653::<_Tp, _Allocator>::__capacity(&raw const (*this).__layout_)
    }

    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits::<_Allocator>::max_size::<*const _Allocator, _Tp>(
            __Cr___vector_layout_a0653::<_Tp, _Allocator>::__alloc_const(&raw const (*this).__layout_),
        )
        .min(isize::MAX as usize)
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__base_destruct_at_end(
            this,
            __Cr___vector_layout_a0653::<_Tp, _Allocator>::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __make_iter(this: *mut Self, __p: *mut _Tp) -> __wrap_iter<*mut _Tp> {
        __wrap_iter::<*mut _Tp>::new_T(__p)
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut _Tp) {
        let soon_to_be_end = __new_last;
        __Cr___vector_layout_a0653::<_Tp, _Allocator>::__set_bound_using_pointer(
            &raw mut (*this).__layout_,
            __new_last,
        );
    }

    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }

    #[inline]
    pub unsafe fn __add_alignment_assumption(__p: *mut _Tp) -> *mut _Tp { __p }

    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        (2 * cap).max(__new_size)
    }
}

impl<_Tp: Copy, _Allocator: Copy> __Cr_vector_a38e9<_Tp, _Allocator> {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __Cr___vector_layout_98835::<_Tp, _Allocator>::__size(&raw const (*this).__layout_)
    }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __Cr___vector_layout_98835::<_Tp, _Allocator>::__capacity(&raw const (*this).__layout_)
    }

    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits::<_Allocator>::max_size::<_Allocator, _Tp>(
            *__Cr___vector_layout_98835::<_Tp, _Allocator>::__alloc_const(&raw const (*this).__layout_),
        )
        .min(isize::MAX as usize)
    }

    ///
    /// element access
    ///
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut _Tp {
        rt::check!(
            __n < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:415: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __Cr___vector_layout_98835::<_Tp, _Allocator>::__begin_ptr(&raw mut (*this).__layout_).add(__n)
    }

    #[inline]
    pub unsafe fn __Cr_clear_b473f(this: *mut Self) {
        Self::__Cr___base_destruct_at_end_T_69039(
            this,
            __Cr___vector_layout_98835::<_Tp, _Allocator>::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __Cr___base_destruct_at_end_T_69039(this: *mut Self, __new_last: *mut _Tp) {
        let soon_to_be_end = __new_last;
        __Cr___vector_layout_98835::<_Tp, _Allocator>::__set_bound_using_pointer(
            &raw mut (*this).__layout_,
            __new_last,
        );
    }

    #[inline]
    pub unsafe fn __Cr___throw_length_error_4a67f() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_f9aeb(this: *mut Self, __n: usize)
    where
        vector__ConstructTransaction<_Tp, _Allocator, __Cr_vector_a38e9<_Tp, _Allocator>>: rt::Destroy,
    {
        let mut tx =
            vector__ConstructTransaction::<_Tp, _Allocator, __Cr_vector_a38e9<_Tp, _Allocator>>::__Cr_new_T_usize_f0ae5(
                this, __n,
            );
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const _Tp != new_end {
            allocator_traits::<_Allocator>::__Cr_construct_T_T_361_564e9::<_Tp>(
                *__Cr___vector_layout_98835::<_Tp, _Allocator>::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }
}

impl vector_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn __Cr_push_back_usize_ref_dd770(this: *mut Self, __x: usize) {
        Self::emplace_back_usize_ref_1091(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_1bad0(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_4a67f();
            }
            rt::local!(v, __split_buffer_usize_3b9e);
            __split_buffer_usize_3b9e::__Cr_ctor_usize_usize_allocator_usize_ref_0f961(
                v,
                __n,
                Self::size(this),
                *__vector_layout_0051::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_0051::__Cr___relocate_T_1d32f::<__split_buffer_usize_3b9e>(&raw mut (*this).__layout_, v);
        }
    }
}

impl vector_MemoryRegion {
    #[inline]
    pub unsafe fn push_back_MemoryRegion_ref(this: *mut Self, __x: *mut MemoryRegion) {
        Self::emplace_back_MemoryRegion(this, __x);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_MemoryRegion(
        this: *mut Self,
        __args: *mut MemoryRegion,
    ) -> *mut MemoryRegion {
        rt::local!(v, __Cr___split_buffer_03b59<MemoryRegion>);
        __Cr___split_buffer_03b59::<MemoryRegion>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_MemoryRegion_e210::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end =
            __Cr___split_buffer_size_layout_1e79_b1e79::end(v as *mut __Cr___split_buffer_size_layout_1e79_b1e79);
        allocator_traits::<allocator<MemoryRegion>>::__Cr_construct_T_T_T_361_1df41::<
            allocator<MemoryRegion>,
            MemoryRegion,
        >(*__vector_layout_MemoryRegion_e210::__alloc(&raw mut (*this).__layout_), end, __args);
        end = end.add(1);
        __Cr___split_buffer_size_layout_1e79_b1e79::__set_sentinel(
            v as *mut __Cr___split_buffer_size_layout_1e79_b1e79,
            end,
        );
        __vector_layout_MemoryRegion_e210::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<MemoryRegion>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_MemoryRegion(this: *mut Self, __args: *mut MemoryRegion) -> *mut MemoryRegion {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<MemoryRegion>>::__Cr_construct_T_T_T_361_1df41::<
                allocator<MemoryRegion>,
                MemoryRegion,
            >(
                *__vector_layout_MemoryRegion_e210::__alloc(&raw mut (*this).__layout_),
                __vector_layout_MemoryRegion_e210::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_MemoryRegion_e210::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_MemoryRegion(this, __args);
        }
        __vector_layout_MemoryRegion_e210::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_string {
    #[inline]
    pub unsafe fn __Cr_pop_back_d0901(this: *mut Self) {
        rt::check!(!Self::empty(this), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:504: libc++ Hardening assertion !empty() failed: vector::pop_back called on an empty vector\n".as_ptr()));
        allocator_traits_allocator_string::destroy_string_ptr(
            *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
            __vector_layout_string_allocator_string::__end_ptr(&raw mut (*this).__layout_).sub(1),
        );
        __vector_layout_string_allocator_string::__change_size(&raw mut (*this).__layout_, -1);
    }

    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_i8_ptr_ref_1060(
        this: *mut Self,
        __args: *mut *mut i8,
    ) -> *mut basic_string<i8> {
        rt::local!(v, __Cr___split_buffer_03b59<basic_string<i8>>);
        __Cr___split_buffer_03b59::<basic_string<i8>>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_fe78::end(v as *mut __split_buffer_size_layout_fe78);
        allocator_traits_allocator_string::__Cr_construct_allocator_string_ref_string_ptr_i8_ptr_ref_361_dae2b(
            *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_fe78::__set_sentinel(v as *mut __split_buffer_size_layout_fe78, end);
        __vector_layout_string_allocator_string::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<basic_string<i8>>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[cfg(feature = "redline")]
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_i8_array_ref_1060_38f79<const N: usize>(
        this: *mut Self,
        __args: *const [i8; N],
    ) -> *mut basic_string<i8> {
        rt::local!(v, __Cr___split_buffer_03b59<basic_string<i8>>);
        __Cr___split_buffer_03b59::<basic_string<i8>>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_fe78::end(v as *mut __split_buffer_size_layout_fe78);
        allocator_traits_allocator_string::construct_allocator_string_ref_string_ptr_i8_array_ref_36::<N>(
            *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_fe78::__set_sentinel(v as *mut __split_buffer_size_layout_fe78, end);
        __vector_layout_string_allocator_string::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<basic_string<i8>>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[cfg(feature = "redline")]
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_string_view_ref_1060(
        this: *mut Self,
        __args: *mut basic_string_view<i8, char_traits_i8>,
    ) -> *mut basic_string<i8> {
        rt::local!(v, __Cr___split_buffer_03b59<basic_string<i8>>);
        __Cr___split_buffer_03b59::<basic_string<i8>>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_fe78::end(v as *mut __split_buffer_size_layout_fe78);
        allocator_traits_allocator_string::construct_T_string_ptr_string_view_ref_361(
            *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_fe78::__set_sentinel(v as *mut __split_buffer_size_layout_fe78, end);
        __vector_layout_string_allocator_string::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<basic_string<i8>>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_back_i8_ptr_ref_1091(this: *mut Self, __args: *mut *mut i8) -> *mut basic_string<i8> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits_allocator_string::__Cr_construct_allocator_string_ref_string_ptr_i8_ptr_ref_361_dae2b(
                *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
                __vector_layout_string_allocator_string::__end_ptr(&raw mut (*this).__layout_),
                *__args,
            );
            __vector_layout_string_allocator_string::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_i8_ptr_ref_1060(this, __args);
        }
        __vector_layout_string_allocator_string::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn __Cr_emplace_back_i8_array_ref_1091_ea7bf<const N: usize>(
        this: *mut Self,
        __args: *const [i8; N],
    ) -> *mut basic_string<i8> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits_allocator_string::construct_allocator_string_ref_string_ptr_i8_array_ref_36::<N>(
                *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
                __vector_layout_string_allocator_string::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_string_allocator_string::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_i8_array_ref_1060_38f79::<N>(this, __args);
        }
        __vector_layout_string_allocator_string::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn emplace_back_string_view_ref_1091(
        this: *mut Self,
        __args: *mut basic_string_view<i8, char_traits_i8>,
    ) -> *mut basic_string<i8> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits_allocator_string::construct_T_string_ptr_string_view_ref_361(
                *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
                __vector_layout_string_allocator_string::__end_ptr(&raw mut (*this).__layout_),
                *__args,
            );
            __vector_layout_string_allocator_string::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_string_view_ref_1060(this, __args);
        }
        __vector_layout_string_allocator_string::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector__ConstructTransaction<_Tp, _Allocator, T> {
    pub __v_: *mut T,
    pub __pos_: *mut _Tp,
    pub __new_end_: *const _Tp,
    pub _of: std::marker::PhantomData<_Allocator>,
}

#[cfg(feature = "cctest")]
pub type vector_4d61__ConstructTransaction = vector__ConstructTransaction<
    DefineNamedOwnICInterceptorConfig,
    allocator<DefineNamedOwnICInterceptorConfig>,
    vector_4d61,
>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Entry__ConstructTransaction_7ecad = vector__ConstructTransaction<
    SwissNameDictionary_Rehash_Entry<LocalIsolate>,
    allocator<SwissNameDictionary_Rehash_Entry<LocalIsolate>>,
    __Cr_vector_Entry_489b9,
>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Entry__ConstructTransaction_4e8a8 = vector__ConstructTransaction<
    SwissNameDictionary_Rehash_Entry<Isolate>,
    allocator<SwissNameDictionary_Rehash_Entry<Isolate>>,
    __Cr_vector_Entry_ee66f,
>;

#[cfg(feature = "unittests")]
pub type vector_GenerationLimit__ConstructTransaction = vector__ConstructTransaction<
    Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
    allocator<Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit>,
    vector_GenerationLimit,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_Value__ConstructTransaction_84279 =
    vector__ConstructTransaction<Value, allocator<Value>, __Cr_vector_Value_e452e>;

#[cfg(feature = "unittests")]
pub type vector_LastEdgeAndCounter__ConstructTransaction = vector__ConstructTransaction<
    RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
    allocator<RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter>,
    vector_LastEdgeAndCounter,
>;

#[cfg(feature = "unittests")]
pub type vector_OldLimit__ConstructTransaction = vector__ConstructTransaction<
    HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
    allocator<HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit>,
    vector_OldLimit,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_TestCase__ConstructTransaction_eef75 = vector__ConstructTransaction<
    EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
    allocator<EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase>,
    __Cr_vector_TestCase_af2b2,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_TestCase__ConstructTransaction_bc7a2 = vector__ConstructTransaction<
    EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
    allocator<EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase>,
    __Cr_vector_TestCase_dd348,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_TestCase__ConstructTransaction_9ce65 = vector__ConstructTransaction<
    EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
    allocator<EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase>,
    __Cr_vector_TestCase_a292e,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_TestCase__ConstructTransaction_14ec2 = vector__ConstructTransaction<
    EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
    allocator<EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase>,
    __Cr_vector_TestCase_9bb8e,
>;

#[cfg(feature = "unittests")]
pub type vector_Wrapped_574a__ConstructTransaction = vector__ConstructTransaction<
    StrongRootAllocatorTest_VectorOfStructNotRetained_Test_TestBody_Wrapped,
    StrongRootAllocator<StrongRootAllocatorTest_VectorOfStructNotRetained_Test_TestBody_Wrapped>,
    vector_Wrapped_574a,
>;

#[cfg(feature = "unittests")]
pub type vector_YoungLimit__ConstructTransaction = vector__ConstructTransaction<
    HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
    allocator<HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit>,
    vector_YoungLimit,
>;

#[cfg(feature = "benchmarks")]
pub type vector_Run__ConstructTransaction =
    vector__ConstructTransaction<BenchmarkReporter_Run, allocator<BenchmarkReporter_Run>, vector_Run>;

pub type vector_BigO__ConstructTransaction = vector__ConstructTransaction<u32, allocator<u32>, vector_BigO>;

pub type vector_i8_ptr__ConstructTransaction = vector__ConstructTransaction<*mut i8, allocator<*mut i8>, vector_i8_ptr>;

pub type vector_i8__ConstructTransaction = vector__ConstructTransaction<i8, allocator<i8>, vector_i8>;

pub type vector_u16__ConstructTransaction = vector__ConstructTransaction<u16, allocator<u16>, vector_u16>;

pub type vector_const_i8_ptr__ConstructTransaction =
    vector__ConstructTransaction<*const i8, allocator<*const i8>, vector_const_i8_ptr>;

#[cfg(feature = "redline")]
pub type vector_const_Component_ptr__ConstructTransaction =
    vector__ConstructTransaction<*const Component, allocator<*const Component>, vector_const_Component_ptr>;

#[cfg(feature = "redline")]
pub type vector_const_Tunable_ptr__ConstructTransaction =
    vector__ConstructTransaction<*const Tunable, allocator<*const Tunable>, vector_const_Tunable_ptr>;

#[cfg(feature = "torque_base")]
pub type vector_const_JsonObject_ptr__ConstructTransaction =
    vector__ConstructTransaction<*const JsonObject, allocator<*const JsonObject>, vector_const_JsonObject_ptr>;

#[cfg(feature = "testing")]
pub type vector_const_ExpectationBase_ptr__ConstructTransaction = vector__ConstructTransaction<
    *const ExpectationBase,
    allocator<*const ExpectationBase>,
    vector_const_ExpectationBase_ptr,
>;

#[cfg(feature = "v8")]
pub type vector_const_CompilationDependency_ptr__ConstructTransaction = vector__ConstructTransaction<
    *const CompilationDependency,
    allocator<*const CompilationDependency>,
    vector_const_CompilationDependency_ptr,
>;

#[cfg(feature = "torque_base")]
pub type vector_const_Type_ptr__ConstructTransaction =
    vector__ConstructTransaction<*const Type, allocator<*const Type>, vector_const_Type_ptr>;

#[cfg(feature = "unittests")]
pub type vector_CustomSpaceIndex__ConstructTransaction =
    vector__ConstructTransaction<CustomSpaceIndex, allocator<CustomSpaceIndex>, vector_CustomSpaceIndex>;

#[cfg(feature = "v8")]
pub type vector_ObjectStatsEntry__ConstructTransaction = vector__ConstructTransaction<
    HeapStatistics_ObjectStatsEntry,
    allocator<HeapStatistics_ObjectStatsEntry>,
    vector_ObjectStatsEntry,
>;

#[cfg(feature = "v8")]
pub type SpaceStates__ConstructTransaction =
    vector__ConstructTransaction<SweepingState, allocator<SweepingState>, SpaceStates>;

#[cfg(feature = "v8")]
pub type vector_BasePage_ptr__ConstructTransaction =
    vector__ConstructTransaction<*mut BasePage, allocator<*mut BasePage>, vector_BasePage_ptr>;

#[cfg(feature = "unittests")]
pub type vector_2e1d__ConstructTransaction = vector__ConstructTransaction<
    BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>,
    allocator_375c,
    vector_2e1d,
>;

#[cfg(feature = "unittests")]
pub type vector_9c23__ConstructTransaction = vector__ConstructTransaction<
    BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>,
    allocator_3db1,
    vector_9c23,
>;

#[cfg(feature = "unittests")]
pub type vector_f5f1__ConstructTransaction =
    vector__ConstructTransaction<BasicPersistent<GCed, StrongPersistentPolicy>, allocator_ce71, vector_f5f1>;

#[cfg(feature = "unittests")]
pub type vector_00e3__ConstructTransaction =
    vector__ConstructTransaction<BasicPersistent<GCed, WeakPersistentPolicy>, allocator_75ea, vector_00e3>;

#[cfg(feature = "unittests")]
pub type vector_f70f__ConstructTransaction = vector__ConstructTransaction<
    BasicPersistent_GCed_131072_161b,
    allocator<BasicPersistent_GCed_131072_161b>,
    vector_f70f,
>;

#[cfg(feature = "unittests")]
pub type vector_f974__ConstructTransaction = vector__ConstructTransaction<
    BasicPersistent_GCed_8_StrongPersistentPolicy,
    allocator<BasicPersistent_GCed_8_StrongPersistentPolicy>,
    vector_f974,
>;

pub type vector_f64__ConstructTransaction = vector__ConstructTransaction<f64, allocator<f64>, vector_f64>;

pub type vector_f32__ConstructTransaction = vector__ConstructTransaction<f32, allocator<f32>, vector_f32>;

#[cfg(feature = "unittests")]
pub type vector_CopyableAny__ConstructTransaction =
    vector__ConstructTransaction<CopyableAny, allocator<CopyableAny>, vector_CopyableAny>;

#[cfg(feature = "unittests")]
pub type vector_DictionaryEntry_string__ConstructTransaction = vector__ConstructTransaction<
    DictionaryEntry<basic_string<i8>>,
    allocator_DictionaryEntry_string,
    vector_DictionaryEntry_string,
>;

#[cfg(feature = "unittests")]
pub type vector_DictionaryEntry_vector_i32__ConstructTransaction = vector__ConstructTransaction<
    DictionaryEntry<vector_i32>,
    allocator<DictionaryEntry<vector_i32>>,
    vector_DictionaryEntry_vector_i32,
>;

#[cfg(feature = "unittests")]
pub type vector_DictionaryEntry_vector_u8__ConstructTransaction = vector__ConstructTransaction<
    DictionaryEntry<vector_JsType>,
    allocator<DictionaryEntry<vector_JsType>>,
    vector_DictionaryEntry_vector_u8,
>;

#[cfg(feature = "unittests")]
pub type vector_DictionaryEntry_vector_u16__ConstructTransaction = vector__ConstructTransaction<
    DictionaryEntry<vector_u16>,
    allocator<DictionaryEntry<vector_u16>>,
    vector_DictionaryEntry_vector_u16,
>;

pub type vector_ElementOfImplCorpusType__ConstructTransaction =
    vector__ConstructTransaction<usize, allocator<usize>, vector_ElementOfImplCorpusType>;

impl rt::Destroy for vector_ElementOfImplCorpusType__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ElementOfImplCorpusType__ConstructTransaction) {
        vector_ElementOfImplCorpusType__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

#[cfg(feature = "unittests")]
pub type vector_Edge__ConstructTransaction =
    vector__ConstructTransaction<RegexpDFA_Edge, allocator<RegexpDFA_Edge>, __Cr_vector_Edge_d92ad>;

#[cfg(feature = "unittests")]
pub type vector_State__ConstructTransaction =
    vector__ConstructTransaction<RegexpDFA_State, allocator<RegexpDFA_State>, vector_State>;

#[cfg(feature = "unittests")]
pub type vector_StateTransition__ConstructTransaction = vector__ConstructTransaction<
    RegexpDFA_State_StateTransition,
    allocator<RegexpDFA_State_StateTransition>,
    vector_StateTransition,
>;

#[cfg(feature = "unittests")]
pub type vector_ASTNode__ConstructTransaction =
    vector__ConstructTransaction<ASTNode, allocator<ASTNode>, vector_ASTNode>;

#[cfg(feature = "unittests")]
pub type vector_IRObject__ConstructTransaction =
    vector__ConstructTransaction<IRObject, allocator<IRObject>, vector_IRObject>;

#[cfg(feature = "v8")]
pub type vector_MeasureUnit__ConstructTransaction =
    vector__ConstructTransaction<MeasureUnit, allocator<MeasureUnit>, vector_MeasureUnit>;

pub type vector_UnicodeString__ConstructTransaction =
    vector__ConstructTransaction<UnicodeString, allocator<UnicodeString>, vector_UnicodeString>;

pub type vector_i32__ConstructTransaction = vector__ConstructTransaction<i32, allocator<i32>, vector_i32>;

#[cfg(feature = "unittests")]
pub type vector_i32_RecyclingZoneAllocator_i32__ConstructTransaction =
    vector__ConstructTransaction<i32, RecyclingZoneAllocator<i32>, vector_i32_RecyclingZoneAllocator_i32>;

#[cfg(feature = "unittests")]
pub type vector_i32_ZoneIntAllocator__ConstructTransaction =
    vector__ConstructTransaction<i32, ZoneAllocator<i32>, vector_i32_ZoneIntAllocator>;

pub type vector_isize__ConstructTransaction = vector__ConstructTransaction<isize, allocator<isize>, vector_isize>;

#[cfg(feature = "unittests")]
pub type vector_Prefilter_ptr__ConstructTransaction =
    vector__ConstructTransaction<*mut Prefilter, allocator<*mut Prefilter>, vector_Prefilter_ptr>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_Entry__ConstructTransaction_116a2 =
    vector__ConstructTransaction<PrefilterTree_Entry, allocator<PrefilterTree_Entry>, __Cr_vector_Entry_53c04>;

#[cfg(feature = "unittests")]
pub type vector_Regexp_ptr__ConstructTransaction =
    vector__ConstructTransaction<*mut Regexp, allocator<*mut Regexp>, vector_Regexp_ptr>;

#[cfg(feature = "redline")]
pub type vector_FakeComponent_ptr__ConstructTransaction =
    vector__ConstructTransaction<*mut FakeComponent, allocator<*mut FakeComponent>, vector_FakeComponent_ptr>;

#[cfg(feature = "redline")]
pub type vector_FileResult__ConstructTransaction =
    vector__ConstructTransaction<FileResult, allocator<FileResult>, vector_FileResult>;

#[cfg(feature = "redline")]
pub type vector_Param__ConstructTransaction = vector__ConstructTransaction<Param, allocator<Param>, vector_Param>;

#[cfg(feature = "redline")]
pub type vector_Rule__ConstructTransaction = vector__ConstructTransaction<Rule, allocator<Rule>, vector_Rule>;

#[cfg(feature = "redline")]
pub type vector_AmplifyStrategyInfo__ConstructTransaction =
    vector__ConstructTransaction<AmplifyStrategyInfo, allocator<AmplifyStrategyInfo>, vector_AmplifyStrategyInfo>;

#[cfg(feature = "redline")]
pub type vector_ApiGenerator__ConstructTransaction =
    vector__ConstructTransaction<ApiGenerator, allocator<ApiGenerator>, vector_ApiGenerator>;

#[cfg(feature = "redline")]
pub type vector_ArgSpec__ConstructTransaction =
    vector__ConstructTransaction<ArgSpec, allocator<ArgSpec>, vector_ArgSpec>;

#[cfg(feature = "redline")]
pub type vector_BuiltinFunction__ConstructTransaction =
    vector__ConstructTransaction<BuiltinFunction, allocator<BuiltinFunction>, vector_BuiltinFunction>;

#[cfg(feature = "redline")]
pub type vector_BuiltinGlobal__ConstructTransaction =
    vector__ConstructTransaction<BuiltinGlobal, allocator<BuiltinGlobal>, vector_BuiltinGlobal>;

#[cfg(feature = "redline")]
pub type vector_BuiltinType__ConstructTransaction =
    vector__ConstructTransaction<BuiltinType, allocator<BuiltinType>, vector_BuiltinType>;

#[cfg(feature = "redline")]
pub type vector_Generator_ptr__ConstructTransaction =
    vector__ConstructTransaction<*mut Generator, allocator<*mut Generator>, vector_Generator_ptr>;

pub type vector_JsType__ConstructTransaction = vector__ConstructTransaction<u8, allocator<u8>, vector_JsType>;

#[cfg(feature = "redline")]
pub type vector_JsonValue__ConstructTransaction =
    vector__ConstructTransaction<JsonValue, allocator<JsonValue>, vector_JsonValue>;

#[cfg(feature = "redline")]
pub type vector_KnownKey__ConstructTransaction =
    vector__ConstructTransaction<KnownKey, allocator<KnownKey>, vector_KnownKey>;

#[cfg(feature = "redline")]
pub type vector_Mutator_ptr__ConstructTransaction =
    vector__ConstructTransaction<*mut Mutator, allocator<*mut Mutator>, vector_Mutator_ptr>;

#[cfg(feature = "redline")]
pub type vector_NativeFunction__ConstructTransaction =
    vector__ConstructTransaction<NativeFunction, allocator<NativeFunction>, vector_NativeFunction>;

#[cfg(feature = "redline")]
pub type vector_OptionKey__ConstructTransaction =
    vector__ConstructTransaction<OptionKey, allocator<OptionKey>, vector_OptionKey>;

#[cfg(feature = "redline")]
pub type vector_ParamSpec__ConstructTransaction =
    vector__ConstructTransaction<ParamSpec, allocator<ParamSpec>, vector_ParamSpec>;

#[cfg(feature = "redline")]
pub type vector_PrivateName__ConstructTransaction =
    vector__ConstructTransaction<PrivateName, allocator<PrivateName>, vector_PrivateName>;

#[cfg(feature = "redline")]
pub type vector_ShapesGenerator__ConstructTransaction =
    vector__ConstructTransaction<ShapesGenerator, allocator<ShapesGenerator>, vector_ShapesGenerator>;

#[cfg(feature = "redline")]
pub type vector_Variable__ConstructTransaction =
    vector__ConstructTransaction<Variable, allocator<Variable>, vector_Variable>;

#[cfg(feature = "redline")]
pub type vector_Binding_ptr__ConstructTransaction =
    vector__ConstructTransaction<*mut Binding, allocator<*mut Binding>, vector_Binding_ptr>;

#[cfg(feature = "redline")]
pub type __Cr_vector_Expression_ptr__ConstructTransaction_07be1 =
    vector__ConstructTransaction<*mut Expression, allocator<*mut Expression>, __Cr_vector_Expression_ptr_1a37f>;

#[cfg(feature = "redline")]
pub type __Cr_vector_Node_ptr__ConstructTransaction_a1ced =
    vector__ConstructTransaction<*mut Node, allocator<*mut Node>, __Cr_vector_Node_ptr_bfb49>;

#[cfg(feature = "redline")]
pub type vector_Scope_ptr__ConstructTransaction =
    vector__ConstructTransaction<*mut Scope, allocator<*mut Scope>, __Cr_vector_Scope_ptr_89828>;

#[cfg(feature = "redline")]
pub type __Cr_vector_Statement_ptr__ConstructTransaction_43784 =
    vector__ConstructTransaction<*mut Statement, allocator<*mut Statement>, __Cr_vector_Statement_ptr_35b77>;

#[cfg(feature = "redline")]
pub type vector_SwitchCase_ptr__ConstructTransaction =
    vector__ConstructTransaction<*mut SwitchCase, allocator<*mut SwitchCase>, vector_SwitchCase_ptr>;

#[cfg(feature = "redline")]
pub type vector_TemplateElement_ptr__ConstructTransaction =
    vector__ConstructTransaction<*mut TemplateElement, allocator<*mut TemplateElement>, vector_TemplateElement_ptr>;

#[cfg(feature = "redline")]
pub type vector_VariableDeclarator_ptr__ConstructTransaction = vector__ConstructTransaction<
    *mut VariableDeclarator,
    allocator<*mut VariableDeclarator>,
    vector_VariableDeclarator_ptr,
>;

pub type vector_i16__ConstructTransaction = vector__ConstructTransaction<i16, allocator<i16>, vector_i16>;

#[cfg(feature = "v8")]
pub type vector_e9c6__ConstructTransaction = vector__ConstructTransaction<
    __map_const_iterator<__tree_const_iterator_19bc>,
    allocator<__map_const_iterator<__tree_const_iterator_19bc>>,
    vector_e9c6,
>;

#[cfg(feature = "v8")]
pub type vector_87f0__ConstructTransaction = vector__ConstructTransaction<
    __map_const_iterator<__tree_const_iterator_d5e7>,
    allocator<__map_const_iterator<__tree_const_iterator_d5e7>>,
    vector_87f0,
>;

pub type vector_array_f64_8__ConstructTransaction =
    vector__ConstructTransaction<__Cr_array_b7f31<f64, 8>, allocator_array_f64_8, vector_array_f64_8>;

pub type vector_array_f32_16__ConstructTransaction =
    vector__ConstructTransaction<__Cr_array_b7f31<f32, 16>, allocator_array_f32_16, vector_array_f32_16>;

pub type vector_array_f32_8__ConstructTransaction =
    vector__ConstructTransaction<__Cr_array_b7f31<f32, 8>, allocator_array_f32_8, vector_array_f32_8>;

pub type vector_array_i32_4__ConstructTransaction =
    vector__ConstructTransaction<__Cr_array_b7f31<i32, 4>, allocator_array_i32_4, vector_array_i32_4>;

pub type vector_array_i16_16__ConstructTransaction =
    vector__ConstructTransaction<__Cr_array_b7f31<i16, 16>, allocator_array_i16_16, vector_array_i16_16>;

pub type vector_array_i8_32__ConstructTransaction =
    vector__ConstructTransaction<__Cr_array_b7f31<i8, 32>, allocator_array_i8_32, vector_array_i8_32>;

pub type vector_array_u8_16__ConstructTransaction =
    vector__ConstructTransaction<__Cr_array_b7f31<u8, 16>, allocator_array_u8_16, vector_array_u8_16>;

pub type vector_array_u8_32__ConstructTransaction =
    vector__ConstructTransaction<__Cr_array_b7f31<u8, 32>, allocator_array_u8_32, vector_array_u8_32>;

pub type vector_array_usize_12__ConstructTransaction =
    vector__ConstructTransaction<__Cr_array_b7f31<usize, 12>, allocator_array_usize_12, vector_array_usize_12>;

pub type vector_array_usize_4__ConstructTransaction =
    vector__ConstructTransaction<__Cr_array_b7f31<usize, 4>, allocator_array_usize_4, vector_array_usize_4>;

pub type vector_array_usize_8__ConstructTransaction =
    vector__ConstructTransaction<__Cr_array_b7f31<usize, 8>, allocator_array_usize_8, vector_array_usize_8>;

pub type vector_array_u16_16__ConstructTransaction =
    vector__ConstructTransaction<__Cr_array_b7f31<u16, 16>, allocator_array_u16_16, vector_array_u16_16>;

#[cfg(feature = "v8")]
pub type vector_csub_match__ConstructTransaction =
    vector__ConstructTransaction<sub_match<*const i8>, allocator<sub_match<*const i8>>, vector_csub_match>;

#[cfg(feature = "testing")]
pub type vector_path__ConstructTransaction = vector__ConstructTransaction<path, allocator<path>, vector_path>;

#[cfg(feature = "unittests")]
pub type vector_list_CopyableAny__ConstructTransaction =
    vector__ConstructTransaction<list_CopyableAny, allocator<list_CopyableAny>, vector_list_CopyableAny>;

pub type vector_list_ElementOfImplCorpusType__ConstructTransaction = vector__ConstructTransaction<
    list_ElementOfImplCorpusType,
    allocator<list_ElementOfImplCorpusType>,
    vector_list_ElementOfImplCorpusType,
>;

pub type vector_list_i32__ConstructTransaction =
    vector__ConstructTransaction<list_i32, allocator<list_i32>, vector_list_i32>;

pub type vector_list_tuple_i8__ConstructTransaction =
    vector__ConstructTransaction<list_tuple_i8, allocator<list_tuple_i8>, vector_list_tuple_i8>;

#[cfg(feature = "unittests")]
pub type vector_a928__ConstructTransaction = vector__ConstructTransaction<list_db77, allocator<list_db77>, vector_a928>;

#[cfg(feature = "unittests")]
pub type vector_ff05__ConstructTransaction = vector__ConstructTransaction<
    list_tuple_ElementOfImplCorpusType_u8,
    allocator<list_tuple_ElementOfImplCorpusType_u8>,
    vector_ff05,
>;

#[cfg(feature = "unittests")]
pub type vector_e717__ConstructTransaction = vector__ConstructTransaction<list_6dd3, allocator<list_6dd3>, vector_e717>;

#[cfg(feature = "unittests")]
pub type vector_list_tuple_string_CopyableAny__ConstructTransaction = vector__ConstructTransaction<
    list_tuple_string_CopyableAny,
    allocator<list_tuple_string_CopyableAny>,
    vector_list_tuple_string_CopyableAny,
>;

#[cfg(feature = "unittests")]
pub type vector_479f__ConstructTransaction = vector__ConstructTransaction<list_ff33, allocator<list_ff33>, vector_479f>;

#[cfg(feature = "unittests")]
pub type vector_7d62__ConstructTransaction = vector__ConstructTransaction<list_98dd, allocator<list_98dd>, vector_7d62>;

#[cfg(feature = "unittests")]
pub type vector_957a__ConstructTransaction = vector__ConstructTransaction<list_c7b7, allocator<list_c7b7>, vector_957a>;

#[cfg(feature = "unittests")]
pub type vector_4e46__ConstructTransaction = vector__ConstructTransaction<list_c801, allocator<list_c801>, vector_4e46>;

#[cfg(feature = "unittests")]
pub type vector_e374__ConstructTransaction = vector__ConstructTransaction<
    list_tuple_u8_ElementOfImplCorpusType,
    allocator<list_tuple_u8_ElementOfImplCorpusType>,
    vector_e374,
>;

#[cfg(feature = "unittests")]
pub type vector_358e__ConstructTransaction = vector__ConstructTransaction<list_24c3, allocator<list_24c3>, vector_358e>;

pub type vector_map_i32_i32__ConstructTransaction =
    vector__ConstructTransaction<map_i32_i32, allocator<map_i32_i32>, vector_map_i32_i32>;

#[cfg(feature = "torque_base")]
pub type vector_optional_const_Type_ptr__ConstructTransaction = vector__ConstructTransaction<
    __Cr_optional_15d95<*const Type>,
    allocator<__Cr_optional_15d95<*const Type>>,
    vector_optional_const_Type_ptr,
>;

pub type vector_optional_i32__ConstructTransaction =
    vector__ConstructTransaction<__Cr_optional_15d95<i32>, allocator<__Cr_optional_15d95<i32>>, vector_optional_i32>;

pub type vector_pair_const_i8_ptr_const_i8_ptr__ConstructTransaction = vector__ConstructTransaction<
    pair<*const i8, *const i8>,
    allocator_pair_const_i8_ptr_const_i8_ptr,
    vector_pair_const_i8_ptr_const_i8_ptr,
>;

pub type vector_pair_const_i8_ptr_i32__ConstructTransaction =
    vector__ConstructTransaction<pair<*const i8, i32>, allocator_pair_const_i8_ptr_i32, vector_pair_const_i8_ptr_i32>;

pub type vector_pair_const_UseCounterFeature_i32__ConstructTransaction = vector__ConstructTransaction<
    pair<u32, i32>,
    allocator_pair_const_UseCounterFeature_i32,
    vector_pair_const_UseCounterFeature_i32,
>;

pub type vector_pair_f64_usize__ConstructTransaction =
    vector__ConstructTransaction<pair<f64, usize>, allocator_pair_f64_usize, vector_pair_f64_usize>;

pub type vector_pair_i32_i32__ConstructTransaction =
    vector__ConstructTransaction<pair<i32, i32>, allocator_pair_const_i32_i32, vector_pair_i32_i32>;

pub type vector_pair_span_const_u8_span_const_u8__ConstructTransaction = vector__ConstructTransaction<
    pair_span_const_u8_span_const_u8,
    allocator<pair_span_const_u8_span_const_u8>,
    vector_pair_span_const_u8_span_const_u8,
>;

#[cfg(feature = "v8")]
pub type vector_3d19__ConstructTransaction =
    vector__ConstructTransaction<pair_span_const_u8_f2cd, allocator<pair_span_const_u8_f2cd>, vector_3d19>;

pub type vector_pair_span_const_u8_member__ConstructTransaction = vector__ConstructTransaction<
    pair_span_const_u8_member,
    allocator<pair_span_const_u8_member>,
    vector_pair_span_const_u8_member,
>;

#[cfg(feature = "redline")]
pub type vector_pair_string_JsonValue__ConstructTransaction = vector__ConstructTransaction<
    pair_string_JsonValue,
    allocator<pair_string_JsonValue>,
    __Cr_vector_pair_string_JsonValue_da383,
>;

pub type vector_pair_string_string__ConstructTransaction = vector__ConstructTransaction<
    pair_const_string_const_string,
    allocator<pair_const_string_const_string>,
    vector_pair_string_string,
>;

impl rt::Destroy for vector_pair_string_string__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_string_string__ConstructTransaction) {
        vector_pair_string_string__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

pub type vector_pair_string_usize__ConstructTransaction =
    vector__ConstructTransaction<pair_const_string_usize, allocator<pair_const_string_usize>, vector_pair_string_usize>;

#[cfg(feature = "shell")]
pub type vector_pair_string_Counter_ptr__ConstructTransaction = vector__ConstructTransaction<
    pair_const_string_Counter_ptr,
    allocator<pair_const_string_Counter_ptr>,
    vector_pair_string_Counter_ptr,
>;

#[cfg(feature = "unittests")]
pub type vector_pair_string_ByteSize__ConstructTransaction =
    vector__ConstructTransaction<pair_string_ByteSize, allocator<pair_string_ByteSize>, vector_pair_string_ByteSize>;

pub type vector_pair_string_view_i32__ConstructTransaction = vector__ConstructTransaction<
    pair_const_string_view_i32,
    allocator<pair_const_string_view_i32>,
    vector_pair_string_view_i32,
>;

pub type vector_pair_string_view_string_view__ConstructTransaction = vector__ConstructTransaction<
    pair_string_view_string_view,
    allocator<pair_string_view_string_view>,
    vector_pair_string_view_string_view,
>;

pub type vector_pair_vector_i32_vector_i32__ConstructTransaction = vector__ConstructTransaction<
    pair<vector_i32, vector_i32>,
    allocator_pair_vector_i32_vector_i32,
    vector_pair_vector_i32_vector_i32,
>;

#[cfg(feature = "unittests")]
pub type vector_542c__ConstructTransaction = vector__ConstructTransaction<pair_3bd7, allocator<pair_3bd7>, vector_542c>;

pub type vector_pair_u32_f64__ConstructTransaction =
    vector__ConstructTransaction<pair<u32, f64>, allocator_pair_u32_f64, vector_pair_u32_f64>;

pub type vector_pair_u32_u32__ConstructTransaction =
    vector__ConstructTransaction<pair<u32, u32>, allocator_pair_u32_u32, vector_pair_u32_u32>;

pub type vector_pair_usize_const_i8_ptr__ConstructTransaction = vector__ConstructTransaction<
    pair<usize, *const i8>,
    allocator_pair_usize_const_i8_ptr,
    vector_pair_usize_const_i8_ptr,
>;

#[cfg(feature = "v8")]
pub type vector_1435__ConstructTransaction = vector__ConstructTransaction<pair_1640, allocator<pair_1640>, vector_1435>;

#[cfg(feature = "v8")]
pub type vector_pair_VariableProxy_ptr_i32__ConstructTransaction = vector__ConstructTransaction<
    pair<*mut VariableProxy, i32>,
    allocator_pair_VariableProxy_ptr_i32,
    vector_pair_VariableProxy_ptr_i32,
>;

#[cfg(feature = "torque_base")]
pub type vector_pair_GenericCallable_ptr_string__ConstructTransaction = vector__ConstructTransaction<
    pair_GenericCallable_ptr_string,
    allocator<pair_GenericCallable_ptr_string>,
    vector_pair_GenericCallable_ptr_string,
>;

#[cfg(feature = "testing")]
pub type vector_pair_WasmValue_WasmValue__ConstructTransaction = vector__ConstructTransaction<
    pair<WasmValue, WasmValue>,
    allocator_pair_WasmValue_WasmValue,
    vector_pair_WasmValue_WasmValue,
>;

#[cfg(feature = "v8")]
pub type vector_pair_fn_void_ptr__ConstructTransaction = vector__ConstructTransaction<
    __Cr_pair_fn_void_ptr_77475,
    allocator<__Cr_pair_fn_void_ptr_77475>,
    __Cr_vector_pair_fn_void_ptr_13e9a,
>;

#[cfg(feature = "redline")]
pub type vector_ProgramPtr__ConstructTransaction =
    vector__ConstructTransaction<shared_ptr<Program, *const Program>, allocator_ProgramPtr, vector_ProgramPtr>;

#[cfg(feature = "shell")]
pub type vector_shared_ptr_BackingStore__ConstructTransaction = vector__ConstructTransaction<
    shared_ptr<BackingStore>,
    allocator<shared_ptr<BackingStore>>,
    __Cr_vector_shared_ptr_BackingStore_3182a,
>;

#[cfg(feature = "v8")]
pub type vector_shared_ptr_Global_Value__ConstructTransaction = vector__ConstructTransaction<
    shared_ptr<Global<crate::include::v8_value::Value>>,
    allocator_shared_ptr_Global_Value,
    vector_shared_ptr_Global_Value,
>;

#[cfg(feature = "v8")]
pub type vector_shared_ptr_StackFrame__ConstructTransaction = vector__ConstructTransaction<
    shared_ptr<StackFrame>,
    allocator<shared_ptr<StackFrame>>,
    vector_shared_ptr_StackFrame,
>;

#[cfg(feature = "v8")]
pub type vector_ssub_match__ConstructTransaction =
    vector__ConstructTransaction<sub_match<__wrap_iter<*const i8>>, allocator_ssub_match, vector_ssub_match>;

pub type vector_string__ConstructTransaction =
    vector__ConstructTransaction<basic_string<i8>, allocator<basic_string<i8>>, vector_string>;

impl rt::Destroy for vector_string__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_string__ConstructTransaction) {
        vector_string__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

pub type vector_string_view__ConstructTransaction =
    vector__ConstructTransaction<basic_string_view<i8, char_traits_i8>, allocator_string_view, vector_string_view>;

#[cfg(feature = "benchmarks")]
pub type vector_thread__ConstructTransaction = vector__ConstructTransaction<thread, allocator<thread>, vector_thread>;

pub type vector_tuple_bool__ConstructTransaction =
    vector__ConstructTransaction<__Cr_tuple_39ed7<bool>, allocator<__Cr_tuple_39ed7<bool>>, vector_tuple_bool>;

pub type vector_tuple_i8__ConstructTransaction =
    vector__ConstructTransaction<__Cr_tuple_39ed7<i8>, allocator<__Cr_tuple_39ed7<i8>>, vector_tuple_i8>;

#[cfg(feature = "unittests")]
pub type vector_tuple_const_i8_ptr_i32__ConstructTransaction = vector__ConstructTransaction<
    tuple_const_i8_ptr_i32,
    allocator<tuple_const_i8_ptr_i32>,
    vector_tuple_const_i8_ptr_i32,
>;

#[cfg(feature = "v8")]
pub type vector_c426__ConstructTransaction =
    vector__ConstructTransaction<tuple_const_i8_ptr_601b, allocator<tuple_const_i8_ptr_601b>, vector_c426>;

#[cfg(feature = "v8")]
pub type vector_a11f__ConstructTransaction =
    vector__ConstructTransaction<tuple_const_i8_ptr_0dbc, allocator<tuple_const_i8_ptr_0dbc>, vector_a11f>;

pub type vector_tuple_f64__ConstructTransaction =
    vector__ConstructTransaction<__Cr_tuple_39ed7<f64>, allocator<__Cr_tuple_39ed7<f64>>, vector_tuple_f64>;

#[cfg(feature = "unittests")]
pub type vector_164e__ConstructTransaction =
    vector__ConstructTransaction<tuple_CopyableAny_7dda, allocator<tuple_CopyableAny_7dda>, vector_164e>;

#[cfg(feature = "unittests")]
pub type vector_9bb9__ConstructTransaction =
    vector__ConstructTransaction<tuple_CopyableAny_aefe, allocator<tuple_CopyableAny_aefe>, vector_9bb9>;

#[cfg(feature = "unittests")]
pub type vector_tuple_CopyableAny_CopyableAny__ConstructTransaction = vector__ConstructTransaction<
    tuple_CopyableAny_CopyableAny,
    allocator<tuple_CopyableAny_CopyableAny>,
    vector_tuple_CopyableAny_CopyableAny,
>;

#[cfg(feature = "unittests")]
pub type vector_tuple_CopyableAny__ConstructTransaction = vector__ConstructTransaction<
    __Cr_tuple_39ed7<CopyableAny>,
    allocator<__Cr_tuple_39ed7<CopyableAny>>,
    vector_tuple_CopyableAny,
>;

#[cfg(feature = "unittests")]
pub type vector_70a6__ConstructTransaction =
    vector__ConstructTransaction<tuple_b38f, allocator<tuple_b38f>, vector_70a6>;

#[cfg(feature = "unittests")]
pub type vector_8c51__ConstructTransaction =
    vector__ConstructTransaction<tuple_1705, allocator<tuple_1705>, vector_8c51>;

#[cfg(feature = "unittests")]
pub type vector_a206__ConstructTransaction =
    vector__ConstructTransaction<tuple_c20e, allocator<tuple_c20e>, vector_a206>;

#[cfg(feature = "unittests")]
pub type vector_59b6__ConstructTransaction =
    vector__ConstructTransaction<tuple_5abf, allocator<tuple_5abf>, vector_59b6>;

#[cfg(feature = "unittests")]
pub type vector_7325__ConstructTransaction =
    vector__ConstructTransaction<tuple_8723, allocator<tuple_8723>, vector_7325>;

#[cfg(feature = "unittests")]
pub type vector_ef39__ConstructTransaction =
    vector__ConstructTransaction<tuple_59c5, allocator<tuple_59c5>, vector_ef39>;

#[cfg(feature = "unittests")]
pub type vector_e5dc__ConstructTransaction =
    vector__ConstructTransaction<tuple_cefd, allocator<tuple_cefd>, vector_e5dc>;

#[cfg(feature = "unittests")]
pub type vector_3270__ConstructTransaction =
    vector__ConstructTransaction<tuple_225c, allocator<tuple_225c>, vector_3270>;

#[cfg(feature = "unittests")]
pub type vector_ef34__ConstructTransaction =
    vector__ConstructTransaction<tuple_292b, allocator<tuple_292b>, vector_ef34>;

#[cfg(feature = "unittests")]
pub type vector_tuple_ElementOfImplCorpusType_u8__ConstructTransaction = vector__ConstructTransaction<
    tuple_ElementOfImplCorpusType_u8,
    allocator<tuple_ElementOfImplCorpusType_u8>,
    vector_tuple_ElementOfImplCorpusType_u8,
>;

pub type vector_tuple_ElementOfImplCorpusType__ConstructTransaction = vector__ConstructTransaction<
    __Cr_tuple_39ed7<usize>,
    allocator<__Cr_tuple_39ed7<usize>>,
    vector_tuple_ElementOfImplCorpusType,
>;

#[cfg(feature = "unittests")]
pub type vector_7d3a__ConstructTransaction = vector__ConstructTransaction<
    tuple_ASTNode_CopyableAny_CopyableAny,
    allocator<tuple_ASTNode_CopyableAny_CopyableAny>,
    vector_7d3a,
>;

#[cfg(feature = "unittests")]
pub type vector_tuple_i32_i32_tuple_i32__ConstructTransaction = vector__ConstructTransaction<
    tuple_i32_i32_tuple_i32,
    allocator<tuple_i32_i32_tuple_i32>,
    vector_tuple_i32_i32_tuple_i32,
>;

#[cfg(feature = "unittests")]
pub type vector_tuple_i32_i32_vector_u8_bool__ConstructTransaction = vector__ConstructTransaction<
    tuple_i32_i32_vector_u8_bool,
    allocator<tuple_i32_i32_vector_u8_bool>,
    vector_tuple_i32_i32_vector_u8_bool,
>;

#[cfg(feature = "unittests")]
pub type vector_tuple_i32_i32_vector_u8__ConstructTransaction = vector__ConstructTransaction<
    tuple_i32_i32_vector_u8,
    allocator<tuple_i32_i32_vector_u8>,
    vector_tuple_i32_i32_vector_u8,
>;

pub type vector_tuple_i32__ConstructTransaction =
    vector__ConstructTransaction<__Cr_tuple_39ed7<i32>, allocator<__Cr_tuple_39ed7<i32>>, vector_tuple_i32>;

pub type vector_tuple_array_i32_4__ConstructTransaction =
    vector__ConstructTransaction<tuple_array_i32_4, allocator<tuple_array_i32_4>, vector_tuple_array_i32_4>;

#[cfg(feature = "unittests")]
pub type vector_tuple_list_CopyableAny__ConstructTransaction = vector__ConstructTransaction<
    __Cr_tuple_39ed7<list_CopyableAny>,
    allocator<__Cr_tuple_39ed7<list_CopyableAny>>,
    vector_tuple_list_CopyableAny,
>;

#[cfg(feature = "unittests")]
pub type vector_tuple_list_i32_list_i32__ConstructTransaction = vector__ConstructTransaction<
    tuple_list_i32_list_i32,
    allocator<tuple_list_i32_list_i32>,
    vector_tuple_list_i32_list_i32,
>;

#[cfg(feature = "unittests")]
pub type vector_c082__ConstructTransaction =
    vector__ConstructTransaction<tuple_fff1, allocator<tuple_fff1>, vector_c082>;

#[cfg(feature = "unittests")]
pub type vector_e2f6__ConstructTransaction = vector__ConstructTransaction<
    __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    allocator<__Cr_tuple_39ed7<list_tuple_string_CopyableAny>>,
    vector_e2f6,
>;

#[cfg(feature = "unittests")]
pub type vector_fd53__ConstructTransaction =
    vector__ConstructTransaction<tuple_4b37, allocator<tuple_4b37>, vector_fd53>;

#[cfg(feature = "unittests")]
pub type vector_5554__ConstructTransaction =
    vector__ConstructTransaction<tuple_7018, allocator<tuple_7018>, vector_5554>;

#[cfg(feature = "unittests")]
pub type vector_82ca__ConstructTransaction =
    vector__ConstructTransaction<__Cr_tuple_39ed7<list_c801>, allocator<__Cr_tuple_39ed7<list_c801>>, vector_82ca>;

#[cfg(feature = "unittests")]
pub type vector_9887__ConstructTransaction =
    vector__ConstructTransaction<tuple_5bd2, allocator<tuple_5bd2>, vector_9887>;

#[cfg(feature = "unittests")]
pub type vector_891e__ConstructTransaction =
    vector__ConstructTransaction<__Cr_tuple_39ed7<list_24c3>, allocator<__Cr_tuple_39ed7<list_24c3>>, vector_891e>;

#[cfg(feature = "unittests")]
pub type vector_tuple_string_CopyableAny__ConstructTransaction = vector__ConstructTransaction<
    tuple_string_CopyableAny,
    allocator<tuple_string_CopyableAny>,
    vector_tuple_string_CopyableAny,
>;

#[cfg(feature = "unittests")]
pub type vector_tuple_string_string__ConstructTransaction =
    vector__ConstructTransaction<tuple_string_string, allocator<tuple_string_string>, vector_tuple_string_string>;

pub type vector_tuple_string__ConstructTransaction =
    vector__ConstructTransaction<__Cr_tuple_39ed7<basic_string<i8>>, allocator_tuple_string, vector_tuple_string>;

#[cfg(feature = "unittests")]
pub type vector_0e9d__ConstructTransaction =
    vector__ConstructTransaction<tuple_8356, allocator<tuple_8356>, vector_0e9d>;

#[cfg(feature = "unittests")]
pub type vector_tuple_tuple_CopyableAny__ConstructTransaction = vector__ConstructTransaction<
    __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
    allocator_tuple_tuple_CopyableAny,
    vector_tuple_tuple_CopyableAny,
>;

pub type vector_304f__ConstructTransaction =
    vector__ConstructTransaction<__Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>, allocator_419f, vector_304f>;

#[cfg(feature = "unittests")]
pub type vector_0429__ConstructTransaction =
    vector__ConstructTransaction<__Cr_tuple_39ed7<tuple_fff1>, allocator<__Cr_tuple_39ed7<tuple_fff1>>, vector_0429>;

#[cfg(feature = "unittests")]
pub type vector_e52f__ConstructTransaction =
    vector__ConstructTransaction<__Cr_tuple_39ed7<tuple_f893>, allocator<__Cr_tuple_39ed7<tuple_f893>>, vector_e52f>;

#[cfg(feature = "unittests")]
pub type vector_7609__ConstructTransaction = vector__ConstructTransaction<
    __Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>,
    allocator<__Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>>,
    vector_7609,
>;

#[cfg(feature = "unittests")]
pub type vector_934a__ConstructTransaction =
    vector__ConstructTransaction<tuple_7caf, allocator<tuple_7caf>, vector_934a>;

#[cfg(feature = "unittests")]
pub type vector_2619__ConstructTransaction = vector__ConstructTransaction<
    __Cr_tuple_39ed7<variant_09ab>,
    allocator<__Cr_tuple_39ed7<variant_09ab>>,
    vector_2619,
>;

#[cfg(feature = "unittests")]
pub type vector_b57b__ConstructTransaction =
    vector__ConstructTransaction<tuple_d73d, allocator<tuple_d73d>, vector_b57b>;

#[cfg(feature = "unittests")]
pub type vector_d124__ConstructTransaction =
    vector__ConstructTransaction<tuple_f893, allocator<tuple_f893>, vector_d124>;

#[cfg(feature = "unittests")]
pub type vector_tuple_variant_Flag_Flag__ConstructTransaction = vector__ConstructTransaction<
    __Cr_tuple_39ed7<variant_ExitCodeT_SignalT>,
    allocator<__Cr_tuple_39ed7<variant_ExitCodeT_SignalT>>,
    vector_tuple_variant_Flag_Flag,
>;

#[cfg(feature = "unittests")]
pub type vector_tuple_vector_i32_i32__ConstructTransaction =
    vector__ConstructTransaction<tuple_vector_i32_i32, allocator<tuple_vector_i32_i32>, vector_tuple_vector_i32_i32>;

#[cfg(feature = "unittests")]
pub type vector_tuple_u8_ElementOfImplCorpusType__ConstructTransaction = vector__ConstructTransaction<
    tuple_u8_ElementOfImplCorpusType,
    allocator<tuple_u8_ElementOfImplCorpusType>,
    vector_tuple_u8_ElementOfImplCorpusType,
>;

pub type vector_tuple_u32__ConstructTransaction =
    vector__ConstructTransaction<__Cr_tuple_39ed7<u32>, allocator<__Cr_tuple_39ed7<u32>>, vector_tuple_u32>;

#[cfg(feature = "unittests")]
pub type vector_unique_ptr_MutexTestThread__ConstructTransaction = vector__ConstructTransaction<
    unique_ptr_MutexTestThread,
    allocator<unique_ptr_MutexTestThread>,
    vector_unique_ptr_MutexTestThread,
>;

pub type vector_unique_ptr_Task__ConstructTransaction = vector__ConstructTransaction<
    __Cr_unique_ptr_Task_abff1,
    allocator<__Cr_unique_ptr_Task_abff1>,
    vector_unique_ptr_Task,
>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_TraceBufferChunk__ConstructTransaction = vector__ConstructTransaction<
    unique_ptr_TraceBufferChunk,
    allocator<unique_ptr_TraceBufferChunk>,
    vector_unique_ptr_TraceBufferChunk,
>;

#[cfg(feature = "v8")]
pub type vector_unique_ptr_Inspectable__ConstructTransaction = vector__ConstructTransaction<
    __Cr_unique_ptr_Inspectable_231ba,
    allocator<__Cr_unique_ptr_Inspectable_231ba>,
    vector_unique_ptr_Inspectable,
>;

#[cfg(feature = "unittests")]
pub type vector_8556__ConstructTransaction = vector__ConstructTransaction<
    variant_i8_ElementOfImplCorpusType,
    allocator<variant_i8_ElementOfImplCorpusType>,
    vector_8556,
>;

#[cfg(feature = "unittests")]
pub type vector_a57f__ConstructTransaction =
    vector__ConstructTransaction<variant_CopyableAny_dc04, allocator<variant_CopyableAny_dc04>, vector_a57f>;

#[cfg(feature = "unittests")]
pub type vector_27c8__ConstructTransaction =
    vector__ConstructTransaction<variant_CopyableAny_f486, allocator<variant_CopyableAny_f486>, vector_27c8>;

#[cfg(feature = "unittests")]
pub type vector_536b__ConstructTransaction =
    vector__ConstructTransaction<variant_ede0, allocator<variant_ede0>, vector_536b>;

#[cfg(feature = "unittests")]
pub type vector_7d2a__ConstructTransaction = vector__ConstructTransaction<
    variant_ElementOfImplCorpusType_i32,
    allocator<variant_ElementOfImplCorpusType_i32>,
    vector_7d2a,
>;

#[cfg(feature = "unittests")]
pub type vector_165a__ConstructTransaction = vector__ConstructTransaction<
    variant_ElementOfImplCorpusType_u32,
    allocator<variant_ElementOfImplCorpusType_u32>,
    vector_165a,
>;

#[cfg(feature = "unittests")]
pub type vector_a654__ConstructTransaction =
    vector__ConstructTransaction<variant_09ab, allocator<variant_09ab>, vector_a654>;

#[cfg(feature = "unittests")]
pub type vector_743c__ConstructTransaction =
    vector__ConstructTransaction<variant_00fe, allocator<variant_00fe>, vector_743c>;

#[cfg(feature = "unittests")]
pub type vector_e284__ConstructTransaction =
    vector__ConstructTransaction<variant_1f78, allocator<variant_1f78>, vector_e284>;

#[cfg(feature = "v8")]
pub type vector_aa30__ConstructTransaction =
    vector__ConstructTransaction<variant_HistogramUpdate_4b84, allocator<variant_HistogramUpdate_4b84>, vector_aa30>;

#[cfg(feature = "unittests")]
pub type vector_variant_Flag_Flag__ConstructTransaction = vector__ConstructTransaction<
    variant_ExitCodeT_SignalT,
    allocator<variant_ExitCodeT_SignalT>,
    vector_variant_Flag_Flag,
>;

#[cfg(feature = "testing")]
pub type vector_variant_WasmValue_PrintSymbol__ConstructTransaction = vector__ConstructTransaction<
    variant_WasmValue_PrintSymbol,
    allocator<variant_WasmValue_PrintSymbol>,
    vector_variant_WasmValue_PrintSymbol,
>;

#[cfg(feature = "unittests")]
pub type vector_vector_LastEdgeAndCounter__ConstructTransaction = vector__ConstructTransaction<
    vector_LastEdgeAndCounter,
    allocator<vector_LastEdgeAndCounter>,
    vector_vector_LastEdgeAndCounter,
>;

#[cfg(feature = "unittests")]
pub type vector_vector_bool__ConstructTransaction =
    vector__ConstructTransaction<vector_bool, allocator<vector_bool>, vector_vector_bool>;

pub type vector_vector_f64__ConstructTransaction =
    vector__ConstructTransaction<vector_f64, allocator<vector_f64>, vector_vector_f64>;

#[cfg(feature = "unittests")]
pub type vector_vector_Edge__ConstructTransaction =
    vector__ConstructTransaction<__Cr_vector_Edge_d92ad, allocator<__Cr_vector_Edge_d92ad>, vector_vector_Edge>;

pub type vector_vector_i32__ConstructTransaction =
    vector__ConstructTransaction<vector_i32, allocator<vector_i32>, vector_vector_i32>;

pub type vector_vector_isize__ConstructTransaction =
    vector__ConstructTransaction<vector_isize, allocator<vector_isize>, vector_vector_isize>;

pub type vector_vector_string__ConstructTransaction =
    vector__ConstructTransaction<vector_string, allocator<vector_string>, vector_vector_string>;

pub type vector_vector_EditType__ConstructTransaction =
    vector__ConstructTransaction<vector_BigO, allocator<vector_BigO>, vector_vector_EditType>;

pub type vector_vector_u8__ConstructTransaction =
    vector__ConstructTransaction<vector_JsType, allocator<vector_JsType>, vector_vector_u8>;

pub type vector_vector_u16__ConstructTransaction =
    vector__ConstructTransaction<vector_u16, allocator<vector_u16>, vector_vector_u16>;

#[cfg(feature = "v8")]
pub type vector_vector_Node_ptr__ConstructTransaction = vector__ConstructTransaction<
    __Cr_vector_Node_ptr_6063a,
    allocator<__Cr_vector_Node_ptr_6063a>,
    vector_vector_Node_ptr,
>;

#[cfg(feature = "v8")]
pub type vector_vector_ValueType__ConstructTransaction =
    vector__ConstructTransaction<vector_ValueType, allocator<vector_ValueType>, vector_vector_ValueType>;

#[cfg(feature = "unittests")]
pub type vector_Matcher_Node_ptr__ConstructTransaction = vector__ConstructTransaction<
    Matcher<*mut crate::src::compiler::node::Node>,
    allocator<Matcher<*mut crate::src::compiler::node::Node>>,
    vector_Matcher_Node_ptr,
>;

#[cfg(feature = "testing")]
pub type vector_TestSuite_ptr__ConstructTransaction =
    vector__ConstructTransaction<*mut TestSuite, allocator<*mut TestSuite>, vector_TestSuite_ptr>;

#[cfg(feature = "testing")]
pub type vector_ExpectationBase_ptr__ConstructTransaction =
    vector__ConstructTransaction<*mut ExpectationBase, allocator<*mut ExpectationBase>, vector_ExpectationBase_ptr>;

#[cfg(feature = "unittests")]
pub type vector_usize_StrongRootAllocator_usize__ConstructTransaction =
    vector__ConstructTransaction<usize, StrongRootAllocator_usize, __Cr_vector_e8887<usize, StrongRootAllocator_usize>>;

#[cfg(feature = "unittests")]
pub type vector_DriverActionSpec__ConstructTransaction =
    vector__ConstructTransaction<DriverActionSpec, allocator<DriverActionSpec>, vector_DriverActionSpec>;

#[cfg(feature = "unittests")]
pub type vector_EdgeSpec__ConstructTransaction =
    vector__ConstructTransaction<EdgeSpec, allocator<EdgeSpec>, vector_EdgeSpec>;

#[cfg(feature = "unittests")]
pub type vector_SourceModuleSpec__ConstructTransaction =
    vector__ConstructTransaction<SourceModuleSpec, allocator<SourceModuleSpec>, vector_SourceModuleSpec>;

#[cfg(feature = "unittests")]
pub type vector_StmtSpec__ConstructTransaction =
    vector__ConstructTransaction<StmtSpec, allocator<StmtSpec>, vector_StmtSpec>;

#[cfg(feature = "v8")]
pub type vector_Allocation__ConstructTransaction = vector__ConstructTransaction<
    AllocationProfile_Allocation,
    allocator<AllocationProfile_Allocation>,
    __Cr_vector_Allocation_53012,
>;

#[cfg(feature = "cctest")]
pub type __Cr_vector_Node_ptr__ConstructTransaction_5d2b7 = vector__ConstructTransaction<
    *mut AllocationProfile_Node,
    allocator<*mut AllocationProfile_Node>,
    __Cr_vector_Node_ptr_71f02,
>;

#[cfg(feature = "v8")]
pub type vector_Sample__ConstructTransaction =
    vector__ConstructTransaction<AllocationProfile_Sample, allocator<AllocationProfile_Sample>, vector_Sample>;

#[cfg(feature = "v8")]
pub type vector_CpuProfileDeoptFrame__ConstructTransaction =
    vector__ConstructTransaction<CpuProfileDeoptFrame, allocator<CpuProfileDeoptFrame>, vector_CpuProfileDeoptFrame>;

#[cfg(feature = "v8")]
pub type vector_LineTick__ConstructTransaction =
    vector__ConstructTransaction<CpuProfileNode_LineTick, allocator<CpuProfileNode_LineTick>, vector_LineTick>;

#[cfg(feature = "unittests")]
pub type vector_Global_Function__ConstructTransaction =
    vector__ConstructTransaction<Global<Function>, allocator<Global<Function>>, vector_Global_Function>;

#[cfg(feature = "unittests")]
pub type vector_Local_String___ConstructTransaction =
    vector__ConstructTransaction<Local<String_>, allocator<Local<String_>>, vector_Local_String_>;

#[cfg(feature = "unittests")]
pub type vector_MemoryRange__ConstructTransaction =
    vector__ConstructTransaction<MemoryRange, allocator<MemoryRange>, vector_MemoryRange>;

#[cfg(feature = "unittests")]
pub type vector_Chunk__ConstructTransaction = vector__ConstructTransaction<
    ScriptCompiler_FlexibleExternalSourceStream_Chunk,
    allocator<ScriptCompiler_FlexibleExternalSourceStream_Chunk>,
    __Cr_vector_Chunk_9d677,
>;

#[cfg(feature = "cctest")]
pub type vector_ScriptData__ConstructTransaction =
    vector__ConstructTransaction<StackTrace_ScriptData, allocator<StackTrace_ScriptData>, vector_ScriptData>;

#[cfg(feature = "cctest")]
pub type vector_ScriptIdAndContext__ConstructTransaction = vector__ConstructTransaction<
    StackTrace_ScriptIdAndContext,
    allocator<StackTrace_ScriptIdAndContext>,
    vector_ScriptIdAndContext,
>;

#[cfg(feature = "unittests")]
pub type vector_TracedReference_Object__ConstructTransaction = vector__ConstructTransaction<
    TracedReference<Object>,
    allocator<TracedReference<Object>>,
    vector_TracedReference_Object,
>;

pub type vector_AddressRegion__ConstructTransaction =
    vector__ConstructTransaction<AddressRegion, allocator<AddressRegion>, vector_AddressRegion>;

#[cfg(feature = "v8")]
pub type vector_1b58__ConstructTransaction =
    vector__ConstructTransaction<DiscriminatedUnion_f0d8, allocator<DiscriminatedUnion_f0d8>, vector_1b58>;

#[cfg(feature = "v8")]
pub type vector_SmallVector_OpIndex_2__ConstructTransaction = vector__ConstructTransaction<
    base_SmallVector_fb147<OpIndex, 2>,
    allocator_SmallVector_OpIndex_2,
    vector_SmallVector_OpIndex_2,
>;

#[cfg(feature = "v8")]
pub type vector_JSDispatchHandle__ConstructTransaction = vector__ConstructTransaction<
    StrongAlias<JSDispatchHandleAliasTag, u32>,
    allocator_JSDispatchHandle,
    vector_JSDispatchHandle,
>;

#[cfg(feature = "unittests")]
pub type vector_SharedFlag__ConstructTransaction =
    vector__ConstructTransaction<StrongAlias<SharedFlagTag, bool>, allocator_SharedFlag, vector_SharedFlag>;

pub type vector_ThreadId__ConstructTransaction =
    vector__ConstructTransaction<ThreadId, allocator<ThreadId>, vector_ThreadId>;

#[cfg(feature = "v8")]
pub type vector_UniqueArray_i8__ConstructTransaction =
    vector__ConstructTransaction<UniqueArray<i8>, allocator<UniqueArray<i8>>, vector_UniqueArray_i8>;

#[cfg(feature = "unittests")]
pub type vector_TestClass1__ConstructTransaction =
    vector__ConstructTransaction<TestClass1, allocator<TestClass1>, vector_TestClass1>;

#[cfg(feature = "unittests")]
pub type vector_ObjectRequest__ConstructTransaction = vector__ConstructTransaction<
    InnerPointerResolutionTest_ObjectRequest,
    allocator<InnerPointerResolutionTest_ObjectRequest>,
    vector_ObjectRequest,
>;

#[cfg(feature = "v8")]
pub type vector_PatternItem__ConstructTransaction =
    vector__ConstructTransaction<PatternItem, allocator<PatternItem>, vector_PatternItem>;

#[cfg(feature = "v8")]
pub type vector_PatternMap__ConstructTransaction =
    vector__ConstructTransaction<PatternMap, allocator<PatternMap>, vector_PatternMap>;

#[cfg(feature = "unittests")]
pub type vector_SnapshotScopeId__ConstructTransaction =
    vector__ConstructTransaction<SnapshotScopeId, allocator<SnapshotScopeId>, vector_SnapshotScopeId>;

#[cfg(feature = "cctest")]
pub type vector_CodeEntry_ptr__ConstructTransaction =
    vector__ConstructTransaction<*mut CodeEntry, allocator<*mut CodeEntry>, vector_CodeEntry_ptr>;

#[cfg(feature = "v8")]
pub type ProfileStackTrace__ConstructTransaction =
    vector__ConstructTransaction<CodeEntryAndPosition, allocator<CodeEntryAndPosition>, ProfileStackTrace>;

#[cfg(feature = "v8")]
pub type vector_CoverageBlock__ConstructTransaction =
    vector__ConstructTransaction<CoverageBlock, allocator<CoverageBlock>, vector_CoverageBlock>;

#[cfg(feature = "v8")]
pub type vector_DeoptimizationLiteral__ConstructTransaction =
    vector__ConstructTransaction<DeoptimizationLiteral, allocator<DeoptimizationLiteral>, vector_DeoptimizationLiteral>;

#[cfg(feature = "tests")]
pub type vector_DirectHandleUnchecked_JSFunction__ConstructTransaction = vector__ConstructTransaction<
    DirectHandleUnchecked<JSFunction>,
    allocator<DirectHandleUnchecked<JSFunction>>,
    vector_DirectHandleUnchecked_JSFunction,
>;

#[cfg(feature = "v8")]
pub type vector_d3c3__ConstructTransaction = vector__ConstructTransaction<
    DirectHandleUnchecked<JSMessageObject>,
    allocator<DirectHandleUnchecked<JSMessageObject>>,
    vector_d3c3,
>;

#[cfg(feature = "v8")]
pub type vector_DirectHandleUnchecked_Object__ConstructTransaction = vector__ConstructTransaction<
    DirectHandleUnchecked<crate::src::objects::objects::Object>,
    allocator<DirectHandleUnchecked<crate::src::objects::objects::Object>>,
    vector_DirectHandleUnchecked_Object,
>;

#[cfg(feature = "v8")]
pub type vector_bd4b__ConstructTransaction = vector__ConstructTransaction<
    DirectHandleUnchecked<SourceTextModule>,
    allocator<DirectHandleUnchecked<SourceTextModule>>,
    vector_bd4b,
>;

#[cfg(feature = "unittests")]
pub type vector_DirectHandleUnchecked_String___ConstructTransaction = vector__ConstructTransaction<
    DirectHandleUnchecked<crate::src::objects::string::String_>,
    allocator<DirectHandleUnchecked<crate::src::objects::string::String_>>,
    vector_DirectHandleUnchecked_String_,
>;

#[cfg(feature = "v8")]
pub type vector_0769__ConstructTransaction = vector__ConstructTransaction<
    DirectHandleUnchecked<WasmTagObject>,
    allocator<DirectHandleUnchecked<WasmTagObject>>,
    vector_0769,
>;

#[cfg(feature = "v8")]
pub type vector_BuiltinLookupEntry__ConstructTransaction = vector__ConstructTransaction<
    EmbeddedData_BuiltinLookupEntry,
    allocator<EmbeddedData_BuiltinLookupEntry>,
    vector_BuiltinLookupEntry,
>;

#[cfg(feature = "v8")]
pub type vector_LayoutDescription__ConstructTransaction = vector__ConstructTransaction<
    EmbeddedData_LayoutDescription,
    allocator<EmbeddedData_LayoutDescription>,
    vector_LayoutDescription,
>;

#[cfg(feature = "v8")]
pub type vector_Flag__ConstructTransaction = vector__ConstructTransaction<Flag, allocator<Flag>, vector_Flag>;

#[cfg(feature = "unittests")]
pub type vector_FlagAndName__ConstructTransaction =
    vector__ConstructTransaction<FlagAndName, allocator<FlagAndName>, vector_FlagAndName>;

#[cfg(feature = "v8")]
pub type vector_FunctionLiteral_ptr__ConstructTransaction =
    vector__ConstructTransaction<*mut FunctionLiteral, allocator<*mut FunctionLiteral>, vector_FunctionLiteral_ptr>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Node_ptr__ConstructTransaction_d402d = vector__ConstructTransaction<
    *mut GlobalHandles_Node,
    allocator<*mut GlobalHandles_Node>,
    __Cr_vector_Node_ptr_44cc6,
>;

#[cfg(feature = "unittests")]
pub type vector_Handle_FixedArray__ConstructTransaction =
    vector__ConstructTransaction<Handle<FixedArray>, allocator<Handle<FixedArray>>, vector_Handle_FixedArray>;

#[cfg(feature = "unittests")]
pub type vector_Handle_JSArray__ConstructTransaction =
    vector__ConstructTransaction<Handle<JSArray>, allocator<Handle<JSArray>>, vector_Handle_JSArray>;

#[cfg(feature = "v8")]
pub type vector_Handle_Object__ConstructTransaction = vector__ConstructTransaction<
    Handle<crate::src::objects::objects::Object>,
    allocator<Handle<crate::src::objects::objects::Object>>,
    vector_Handle_Object,
>;

#[cfg(feature = "unittests")]
pub type vector_HeapEntry_ptr__ConstructTransaction =
    vector__ConstructTransaction<*mut HeapEntry, allocator<*mut HeapEntry>, vector_HeapEntry_ptr>;

#[cfg(feature = "v8")]
pub type vector_HeapGraphEdge_ptr__ConstructTransaction =
    vector__ConstructTransaction<*mut HeapGraphEdge, allocator<*mut HeapGraphEdge>, vector_HeapGraphEdge_ptr>;

#[cfg(feature = "v8")]
pub type vector_ICInfo__ConstructTransaction = vector__ConstructTransaction<ICInfo, allocator<ICInfo>, vector_ICInfo>;

#[cfg(feature = "unittests")]
pub type vector_LocalUnchecked_FixedArray__ConstructTransaction = vector__ConstructTransaction<
    LocalUnchecked<crate::include::v8_data::FixedArray>,
    allocator<LocalUnchecked<crate::include::v8_data::FixedArray>>,
    vector_LocalUnchecked_FixedArray,
>;

#[cfg(feature = "v8")]
pub type vector_LocalUnchecked_Message__ConstructTransaction = vector__ConstructTransaction<
    LocalUnchecked<Message>,
    allocator<LocalUnchecked<Message>>,
    vector_LocalUnchecked_Message,
>;

#[cfg(feature = "v8")]
pub type vector_LocalUnchecked_Module__ConstructTransaction = vector__ConstructTransaction<
    LocalUnchecked<Module>,
    allocator<LocalUnchecked<Module>>,
    vector_LocalUnchecked_Module,
>;

#[cfg(feature = "v8")]
pub type vector_LocalUnchecked_Value__ConstructTransaction = vector__ConstructTransaction<
    LocalUnchecked<crate::include::v8_value::Value>,
    allocator<LocalUnchecked<crate::include::v8_value::Value>>,
    vector_LocalUnchecked_Value,
>;

#[cfg(feature = "unittests")]
pub type vector_MachineType__ConstructTransaction =
    vector__ConstructTransaction<MachineType, allocator<MachineType>, vector_MachineType>;

#[cfg(feature = "v8")]
pub type vector_PooledVirtualMemory__ConstructTransaction = vector__ConstructTransaction<
    MemoryPool_PooledVirtualMemory,
    allocator<MemoryPool_PooledVirtualMemory>,
    vector_PooledVirtualMemory,
>;

#[cfg(feature = "unittests")]
pub type vector_MicrotaskQueueTestConfig__ConstructTransaction = vector__ConstructTransaction<
    MicrotaskQueueTestConfig,
    allocator<MicrotaskQueueTestConfig>,
    vector_MicrotaskQueueTestConfig,
>;

#[cfg(feature = "v8")]
pub type vector_MutablePage_ptr__ConstructTransaction =
    vector__ConstructTransaction<*mut MutablePage, allocator<*mut MutablePage>, vector_MutablePage_ptr>;

#[cfg(feature = "unittests")]
pub type vector_NumberFormatSpan__ConstructTransaction =
    vector__ConstructTransaction<NumberFormatSpan, allocator<NumberFormatSpan>, vector_NumberFormatSpan>;

#[cfg(feature = "v8")]
pub type PinnedObjects__ConstructTransaction =
    vector__ConstructTransaction<PinnedObjectEntry, allocator<PinnedObjectEntry>, PinnedObjects>;

#[cfg(feature = "v8")]
pub type vector_PooledPage__ConstructTransaction =
    vector__ConstructTransaction<PooledPage, allocator<PooledPage>, vector_PooledPage>;

#[cfg(feature = "unittests")]
pub type vector_PositionTableEntry__ConstructTransaction =
    vector__ConstructTransaction<PositionTableEntry, allocator<PositionTableEntry>, vector_PositionTableEntry>;

#[cfg(feature = "v8")]
pub type vector_PropertyDescriptor__ConstructTransaction =
    vector__ConstructTransaction<PropertyDescriptor, allocator<PropertyDescriptor>, vector_PropertyDescriptor>;

#[cfg(feature = "unittests")]
pub type vector_PropertyDetails__ConstructTransaction =
    vector__ConstructTransaction<PropertyDetails, allocator<PropertyDetails>, vector_PropertyDetails>;

#[cfg(feature = "v8")]
pub type vector_ReadOnlyPage_ptr__ConstructTransaction =
    vector__ConstructTransaction<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>, vector_ReadOnlyPage_ptr>;

#[cfg(feature = "v8")]
pub type vector_SerializeEmbedderFieldsCallback__ConstructTransaction = vector__ConstructTransaction<
    SerializeEmbedderFieldsCallback,
    allocator<SerializeEmbedderFieldsCallback>,
    vector_SerializeEmbedderFieldsCallback,
>;

#[cfg(feature = "v8")]
pub type vector_Tagged_Context__ConstructTransaction = vector__ConstructTransaction<
    internal_Tagged_c3d49<crate::src::objects::contexts::Context>,
    allocator<internal_Tagged_c3d49<crate::src::objects::contexts::Context>>,
    vector_Tagged_Context,
>;

#[cfg(feature = "v8")]
pub type vector_Tagged_HeapObject__ConstructTransaction =
    vector__ConstructTransaction<Tagged_HeapObject, allocator<Tagged_HeapObject>, vector_Tagged_HeapObject>;

#[cfg(feature = "unittests")]
pub type vector_Tagged_Object__ConstructTransaction =
    vector__ConstructTransaction<Tagged_Object, allocator<Tagged_Object>, vector_Tagged_Object>;

#[cfg(feature = "v8")]
pub type vector_TaggedImpl_1_usize__ConstructTransaction =
    vector__ConstructTransaction<TaggedImpl<1, usize>, allocator_TaggedImpl_1_usize, vector_TaggedImpl_1_usize>;

#[cfg(feature = "v8")]
pub type vector_TracedNodeBlock_ptr__ConstructTransaction =
    vector__ConstructTransaction<*mut TracedNodeBlock, allocator<*mut TracedNodeBlock>, vector_TracedNodeBlock_ptr>;

#[cfg(feature = "v8")]
pub type vector_iterator__ConstructTransaction =
    vector__ConstructTransaction<TranslatedFrame_iterator, allocator<TranslatedFrame_iterator>, vector_iterator>;

#[cfg(feature = "unittests")]
pub type vector_AllocatedOperand__ConstructTransaction =
    vector__ConstructTransaction<AllocatedOperand, allocator<AllocatedOperand>, vector_AllocatedOperand>;

#[cfg(feature = "v8")]
pub type vector_CaseInfo__ConstructTransaction =
    vector__ConstructTransaction<CaseInfo, allocator<CaseInfo>, vector_CaseInfo>;

#[cfg(feature = "unittests")]
pub type vector_ConstantOperand__ConstructTransaction =
    vector__ConstructTransaction<ConstantOperand, allocator<ConstantOperand>, vector_ConstantOperand>;

#[cfg(feature = "unittests")]
pub type vector_ElementAccess__ConstructTransaction =
    vector__ConstructTransaction<ElementAccess, allocator<ElementAccess>, vector_ElementAccess>;

#[cfg(feature = "unittests")]
pub type vector_InstructionOperand__ConstructTransaction =
    vector__ConstructTransaction<InstructionOperand, allocator<InstructionOperand>, vector_InstructionOperand>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Node_ptr__ConstructTransaction_2f7b8 = vector__ConstructTransaction<
    *mut crate::src::compiler::node::Node,
    allocator<*mut crate::src::compiler::node::Node>,
    __Cr_vector_Node_ptr_6063a,
>;

#[cfg(feature = "v8")]
pub type vector_Type__ConstructTransaction = vector__ConstructTransaction<
    crate::src::compiler::turbofan_types::Type,
    allocator<crate::src::compiler::turbofan_types::Type>,
    vector_Type,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_SharedOperator__ConstructTransaction_add11 =
    vector__ConstructTransaction<SharedOperator, allocator<SharedOperator>, __Cr_vector_SharedOperator_8ccd9>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_SharedOperator__ConstructTransaction_5dced = vector__ConstructTransaction<
    crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    allocator<crate::test_::unittests::compiler::js_operator_unittest::SharedOperator>,
    __Cr_vector_SharedOperator_f8759,
>;

#[cfg(feature = "unittests")]
pub type vector_PureOperator__ConstructTransaction =
    vector__ConstructTransaction<PureOperator, allocator<PureOperator>, vector_PureOperator>;

#[cfg(feature = "unittests")]
pub type vector_BinaryOperation__ConstructTransaction =
    vector__ConstructTransaction<BinaryOperation, allocator<BinaryOperation>, vector_BinaryOperation>;

#[cfg(feature = "unittests")]
pub type vector_LoadWithToInt64Extension__ConstructTransaction = vector__ConstructTransaction<
    LoadWithToInt64Extension,
    allocator<LoadWithToInt64Extension>,
    vector_LoadWithToInt64Extension,
>;

#[cfg(feature = "unittests")]
pub type vector_MachInst2__ConstructTransaction =
    vector__ConstructTransaction<MachInst2, allocator<MachInst2>, vector_MachInst2>;

#[cfg(feature = "unittests")]
pub type vector_MemoryAccess__ConstructTransaction =
    vector__ConstructTransaction<MemoryAccess, allocator<MemoryAccess>, vector_MemoryAccess>;

#[cfg(feature = "unittests")]
pub type vector_AddOrSub128__ConstructTransaction =
    vector__ConstructTransaction<AddOrSub128, allocator<AddOrSub128>, vector_AddOrSub128>;

#[cfg(feature = "unittests")]
pub type vector_ArchShuffle__ConstructTransaction =
    vector__ConstructTransaction<ArchShuffle, allocator<ArchShuffle>, vector_ArchShuffle>;

#[cfg(feature = "unittests")]
pub type vector_BoundedLoop__ConstructTransaction =
    vector__ConstructTransaction<BoundedLoop, allocator<BoundedLoop>, vector_BoundedLoop>;

#[cfg(feature = "unittests")]
pub type vector_BoundedPartialLoop__ConstructTransaction =
    vector__ConstructTransaction<BoundedPartialLoop, allocator<BoundedPartialLoop>, vector_BoundedPartialLoop>;

#[cfg(feature = "unittests")]
pub type vector_Float32Type__ConstructTransaction =
    vector__ConstructTransaction<FloatType<32>, allocator<FloatType<32>>, vector_Float32Type>;

#[cfg(feature = "unittests")]
pub type vector_Float64Type__ConstructTransaction =
    vector__ConstructTransaction<FloatType<64>, allocator<FloatType<64>>, vector_Float64Type>;

#[cfg(feature = "unittests")]
pub type vector_OverflowBinopOp__ConstructTransaction =
    vector__ConstructTransaction<OverflowBinopOp, allocator<OverflowBinopOp>, vector_OverflowBinopOp>;

#[cfg(feature = "unittests")]
pub type vector_ShuffleWithZeroInput__ConstructTransaction =
    vector__ConstructTransaction<ShuffleWithZeroInput, allocator<ShuffleWithZeroInput>, vector_ShuffleWithZeroInput>;

#[cfg(feature = "unittests")]
pub type vector_SwizzleConstants__ConstructTransaction =
    vector__ConstructTransaction<SwizzleConstants, allocator<SwizzleConstants>, vector_SwizzleConstants>;

#[cfg(feature = "unittests")]
pub type vector_Word32Type__ConstructTransaction =
    vector__ConstructTransaction<WordType<32>, allocator<WordType<32>>, vector_Word32Type>;

#[cfg(feature = "unittests")]
pub type vector_Word64Type__ConstructTransaction =
    vector__ConstructTransaction<WordType<64>, allocator<WordType<64>>, vector_Word64Type>;

#[cfg(feature = "unittests")]
pub type vector_TestCaseData__ConstructTransaction =
    vector__ConstructTransaction<TestCaseData, allocator<TestCaseData>, vector_TestCaseData>;

#[cfg(feature = "v8")]
pub type vector_BasicBlock_ptr__ConstructTransaction = vector__ConstructTransaction<
    *mut crate::src::maglev::maglev_basic_block::BasicBlock,
    allocator<*mut crate::src::maglev::maglev_basic_block::BasicBlock>,
    __Cr_vector_BasicBlock_ptr_65289,
>;

#[cfg(feature = "v8")]
pub type vector_Variable_ptr__ConstructTransaction = vector__ConstructTransaction<
    *mut SubgraphBase_Variable<MaglevGraphBuilder_MaglevSubGraphBuilder, MaglevGraphBuilder>,
    allocator_Variable_ptr,
    __Cr_vector_Variable_ptr_e07a9,
>;

#[cfg(feature = "unittests")]
pub type __Cr_vector_Node_ptr__ConstructTransaction_ad1d1 = vector__ConstructTransaction<
    *mut crate::src::regexp::regexp_nodes::Node,
    allocator<*mut crate::src::regexp::regexp_nodes::Node>,
    __Cr_vector_Node_ptr_d3540,
>;

#[cfg(feature = "torque_base")]
pub type vector_Binding_LocalLabel_ptr__ConstructTransaction = vector__ConstructTransaction<
    *mut crate::src::torque::implementation_visitor::Binding<LocalLabel>,
    allocator<*mut crate::src::torque::implementation_visitor::Binding<LocalLabel>>,
    vector_Binding_LocalLabel_ptr,
>;

#[cfg(feature = "torque_base")]
pub type vector_Block_ptr__ConstructTransaction = vector__ConstructTransaction<
    *mut crate::src::torque::cfg::Block,
    allocator<*mut crate::src::torque::cfg::Block>,
    __Cr_vector_Block_ptr_27b0a,
>;

#[cfg(feature = "torque_base")]
pub type vector_ClassFieldExpression__ConstructTransaction =
    vector__ConstructTransaction<ClassFieldExpression, allocator<ClassFieldExpression>, vector_ClassFieldExpression>;

#[cfg(feature = "torque_base")]
pub type vector_ConditionalAnnotation__ConstructTransaction =
    vector__ConstructTransaction<ConditionalAnnotation, allocator<ConditionalAnnotation>, vector_ConditionalAnnotation>;

#[cfg(feature = "torque_base")]
pub type vector_Declarable_ptr__ConstructTransaction =
    vector__ConstructTransaction<*mut Declarable, allocator<*mut Declarable>, vector_Declarable_ptr>;

#[cfg(feature = "torque_base")]
pub type vector_Declaration_ptr__ConstructTransaction =
    vector__ConstructTransaction<*mut Declaration, allocator<*mut Declaration>, vector_Declaration_ptr>;

#[cfg(feature = "torque_base")]
pub type vector_DefinitionLocation__ConstructTransaction =
    vector__ConstructTransaction<DefinitionLocation, allocator<DefinitionLocation>, vector_DefinitionLocation>;

#[cfg(feature = "torque_base")]
pub type __Cr_vector_Expression_ptr__ConstructTransaction_d8fee = vector__ConstructTransaction<
    *mut crate::src::torque::ast::Expression,
    allocator<*mut crate::src::torque::ast::Expression>,
    __Cr_vector_Expression_ptr_8aae8,
>;

#[cfg(feature = "torque_base")]
pub type vector_Field__ConstructTransaction = vector__ConstructTransaction<Field, allocator<Field>, vector_Field>;

#[cfg(feature = "torque_base")]
pub type GenericParameters__ConstructTransaction =
    vector__ConstructTransaction<GenericParameter, allocator<GenericParameter>, GenericParameters>;

#[cfg(feature = "torque_base")]
pub type vector_Identifier_ptr__ConstructTransaction = vector__ConstructTransaction<
    *mut crate::src::torque::ast::Identifier,
    allocator<*mut crate::src::torque::ast::Identifier>,
    __Cr_vector_Identifier_ptr_91199,
>;

#[cfg(feature = "torque_base")]
pub type vector_Instruction__ConstructTransaction =
    vector__ConstructTransaction<Instruction, allocator<Instruction>, vector_Instruction>;

#[cfg(feature = "torque_base")]
pub type LabelDeclarationVector__ConstructTransaction =
    vector__ConstructTransaction<LabelDeclaration, allocator<LabelDeclaration>, LabelDeclarationVector>;

#[cfg(feature = "torque_base")]
pub type vector_SourceId__ConstructTransaction =
    vector__ConstructTransaction<SourceId, allocator<SourceId>, vector_SourceId>;

#[cfg(feature = "torque_base")]
pub type vector_SourcePosition__ConstructTransaction =
    vector__ConstructTransaction<SourcePosition, allocator<SourcePosition>, vector_SourcePosition>;

#[cfg(feature = "torque_base")]
pub type __Cr_vector_Statement_ptr__ConstructTransaction_5645e = vector__ConstructTransaction<
    *mut crate::src::torque::ast::Statement,
    allocator<*mut crate::src::torque::ast::Statement>,
    __Cr_vector_Statement_ptr_8e4f4,
>;

#[cfg(feature = "torque_base")]
pub type vector_Symbol_ptr__ConstructTransaction =
    vector__ConstructTransaction<*mut Symbol, allocator<*mut Symbol>, vector_Symbol_ptr>;

#[cfg(feature = "torque_base")]
pub type vector_TypeChecker__ConstructTransaction =
    vector__ConstructTransaction<TypeChecker, allocator<TypeChecker>, vector_TypeChecker>;

#[cfg(feature = "torque_base")]
pub type vector_TypeExpression_ptr__ConstructTransaction =
    vector__ConstructTransaction<*mut TypeExpression, allocator<*mut TypeExpression>, vector_TypeExpression_ptr>;

#[cfg(feature = "torque_base")]
pub type vector_VisitResult__ConstructTransaction =
    vector__ConstructTransaction<VisitResult, allocator<VisitResult>, vector_VisitResult>;

#[cfg(feature = "torque_base")]
pub type vector_TemplateParameter__ConstructTransaction =
    vector__ConstructTransaction<TemplateParameter, allocator<TemplateParameter>, vector_TemplateParameter>;

#[cfg(feature = "unittests")]
pub type vector_BreakPoint__ConstructTransaction =
    vector__ConstructTransaction<BreakHandler_BreakPoint, allocator<BreakHandler_BreakPoint>, vector_BreakPoint>;

#[cfg(feature = "unittests")]
pub type vector_BreakpointValues__ConstructTransaction = vector__ConstructTransaction<
    CollectValuesBreakHandler_BreakpointValues,
    allocator<CollectValuesBreakHandler_BreakpointValues>,
    vector_BreakpointValues,
>;

#[cfg(feature = "unittests")]
pub type vector_DebugSideTableEntry__ConstructTransaction =
    vector__ConstructTransaction<DebugSideTableEntry, allocator<DebugSideTableEntry>, vector_DebugSideTableEntry>;

#[cfg(feature = "v8")]
pub type vector_NameMap__ConstructTransaction =
    vector__ConstructTransaction<AdaptiveMap<WireBytesRef>, allocator<AdaptiveMap<WireBytesRef>>, vector_NameMap>;

#[cfg(feature = "v8")]
pub type vector_CanonicalTypeIndex__ConstructTransaction =
    vector__ConstructTransaction<CanonicalTypeIndex, allocator<CanonicalTypeIndex>, vector_CanonicalTypeIndex>;

#[cfg(feature = "v8")]
pub type vector_CachedDebuggingCode__ConstructTransaction = vector__ConstructTransaction<
    DebugInfoImpl_CachedDebuggingCode,
    allocator<DebugInfoImpl_CachedDebuggingCode>,
    vector_CachedDebuggingCode,
>;

#[cfg(feature = "v8")]
pub type __Cr_vector_Value__ConstructTransaction_2e38d = vector__ConstructTransaction<
    DebugSideTable_Entry_Value,
    allocator<DebugSideTable_Entry_Value>,
    __Cr_vector_Value_ee7f6,
>;

#[cfg(feature = "v8")]
pub type vector_DeserializationUnit__ConstructTransaction =
    vector__ConstructTransaction<DeserializationUnit, allocator<DeserializationUnit>, vector_DeserializationUnit>;

#[cfg(feature = "unittests")]
pub type vector_FuzzBinopOp__ConstructTransaction =
    vector__ConstructTransaction<FuzzBinopOp, allocator<FuzzBinopOp>, vector_FuzzBinopOp>;

#[cfg(feature = "unittests")]
pub type vector_FuzzExtMulPairwiseTree__ConstructTransaction = vector__ConstructTransaction<
    FuzzExtMulPairwiseTree,
    allocator<FuzzExtMulPairwiseTree>,
    vector_FuzzExtMulPairwiseTree,
>;

#[cfg(feature = "v8")]
pub type vector_LiftoffVarState__ConstructTransaction =
    vector__ConstructTransaction<LiftoffVarState, allocator<LiftoffVarState>, vector_LiftoffVarState>;

#[cfg(feature = "v8")]
pub type vector_ModuleTypeIndex__ConstructTransaction =
    vector__ConstructTransaction<ModuleTypeIndex, allocator<ModuleTypeIndex>, vector_ModuleTypeIndex>;

#[cfg(feature = "unittests")]
pub type vector_Nullability__ConstructTransaction =
    vector__ConstructTransaction<Nullability, allocator<bool>, vector_Nullability>;

#[cfg(feature = "v8")]
pub type vector_TypeDefinition__ConstructTransaction =
    vector__ConstructTransaction<TypeDefinition, allocator<TypeDefinition>, vector_TypeDefinition>;

#[cfg(feature = "v8")]
pub type vector_UnpublishedWasmCode__ConstructTransaction =
    vector__ConstructTransaction<UnpublishedWasmCode, allocator<UnpublishedWasmCode>, vector_UnpublishedWasmCode>;

#[cfg(feature = "v8")]
pub type vector_ValueType__ConstructTransaction =
    vector__ConstructTransaction<ValueType, allocator<ValueType>, vector_ValueType>;

#[cfg(feature = "v8")]
pub type vector_WasmCode_ptr__ConstructTransaction =
    vector__ConstructTransaction<*mut WasmCode, allocator<*mut WasmCode>, vector_WasmCode_ptr>;

#[cfg(feature = "unittests")]
pub type vector_WasmCodeRange__ConstructTransaction =
    vector__ConstructTransaction<WasmCodeRange, allocator<WasmCodeRange>, vector_WasmCodeRange>;

#[cfg(feature = "v8")]
pub type vector_WasmCompilationUnit__ConstructTransaction =
    vector__ConstructTransaction<WasmCompilationUnit, allocator<WasmCompilationUnit>, vector_WasmCompilationUnit>;

#[cfg(feature = "v8")]
pub type vector_WasmExport__ConstructTransaction =
    vector__ConstructTransaction<WasmExport, allocator<WasmExport>, vector_WasmExport>;

#[cfg(feature = "v8")]
pub type vector_WasmFunction__ConstructTransaction =
    vector__ConstructTransaction<WasmFunction, allocator<WasmFunction>, vector_WasmFunction>;

#[cfg(feature = "v8")]
pub type vector_WasmMemory__ConstructTransaction =
    vector__ConstructTransaction<WasmMemory, allocator<WasmMemory>, vector_WasmMemory>;

#[cfg(feature = "unittests")]
pub type vector_WasmValue__ConstructTransaction =
    vector__ConstructTransaction<WasmValue, allocator<WasmValue>, vector_WasmValue>;

#[cfg(feature = "v8")]
pub type vector_WireBytesRef__ConstructTransaction =
    vector__ConstructTransaction<WireBytesRef, allocator<WireBytesRef>, vector_WireBytesRef>;

#[cfg(feature = "unittests")]
pub type vector_FieldType__ConstructTransaction =
    vector__ConstructTransaction<FieldType, allocator<FieldType>, vector_FieldType>;

#[cfg(feature = "unittests")]
pub type vector_Module__ConstructTransaction = vector__ConstructTransaction<
    crate::test_::unittests::wasm::type_canonicalization_fuzztest::Module,
    allocator<crate::test_::unittests::wasm::type_canonicalization_fuzztest::Module>,
    vector_Module,
>;

#[cfg(feature = "unittests")]
pub type vector_RecursionGroup__ConstructTransaction =
    vector__ConstructTransaction<RecursionGroup, allocator<RecursionGroup>, vector_RecursionGroup>;

#[cfg(feature = "unittests")]
pub type vector_SubType__ConstructTransaction =
    vector__ConstructTransaction<SubType, allocator<SubType>, vector_SubType>;

#[cfg(feature = "unittests")]
pub type vector_ValType__ConstructTransaction =
    vector__ConstructTransaction<ValType, allocator<ValType>, vector_ValType>;

#[cfg(feature = "v8")]
pub type vector_DisassemblyChunk__ConstructTransaction =
    vector__ConstructTransaction<DisassemblyChunk, allocator<DisassemblyChunk>, vector_DisassemblyChunk>;

#[cfg(feature = "v8")]
pub type vector_String16__ConstructTransaction =
    vector__ConstructTransaction<String16, allocator<String16>, vector_String16>;

#[cfg(feature = "testing")]
pub type vector_V8URLBreakpoint__ConstructTransaction =
    vector__ConstructTransaction<V8URLBreakpoint, allocator<V8URLBreakpoint>, vector_V8URLBreakpoint>;

#[cfg(feature = "v8")]
pub type vector_fn__ConstructTransaction = vector__ConstructTransaction<
    Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>,
    allocator<Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>>,
    vector_fn,
>;

pub type vector_void_ptr__ConstructTransaction =
    vector__ConstructTransaction<*mut rt::c_void, allocator<*mut rt::c_void>, vector_void_ptr>;

impl<_Tp: Copy, _Allocator: Copy> vector__ConstructTransaction<_Tp, _Allocator, __Cr_vector_a38e9<_Tp, _Allocator>> {
    #[inline]
    pub unsafe fn __Cr_new_T_usize_f0ae5(__v: *mut __Cr_vector_a38e9<_Tp, _Allocator>, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __Cr___vector_layout_98835::<_Tp, _Allocator>::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<_Tp>(),
            _of: std::marker::PhantomData,
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a12d3(this: *mut Self) {
        __Cr___vector_layout_98835::<_Tp, _Allocator>::__set_bound_using_pointer(
            &raw mut (*(*this).__v_).__layout_,
            (*this).__pos_,
        );
    }
}

impl<_Tp: Copy, _Allocator: Copy> vector__ConstructTransaction<_Tp, _Allocator, __Cr_vector_e8887<_Tp, _Allocator>> {
    #[inline]
    pub unsafe fn __Cr_new_T_usize_9782d(__v: *mut __Cr_vector_e8887<_Tp, _Allocator>, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __Cr___vector_layout_a0653::<_Tp, _Allocator>::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<_Tp>(),
            _of: std::marker::PhantomData,
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_839f7(this: *mut Self) {
        __Cr___vector_layout_a0653::<_Tp, _Allocator>::__set_bound_using_pointer(
            &raw mut (*(*this).__v_).__layout_,
            (*this).__pos_,
        );
    }
}

impl<_Allocator: Copy> __Cr_vector_e8887<i32, _Allocator> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_f86e7(this: *mut Self, __n: usize)
    where
        vector__ConstructTransaction<i32, _Allocator, __Cr_vector_e8887<i32, _Allocator>>: rt::Destroy,
    {
        let mut tx =
            vector__ConstructTransaction::<i32, _Allocator, __Cr_vector_e8887<i32, _Allocator>>::__Cr_new_T_usize_9782d(
                this, __n,
            );
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const i32 != new_end {
            allocator_traits::<_Allocator>::construct_i32_ptr::<*mut _Allocator>(
                __Cr___vector_layout_a0653::<i32, _Allocator>::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }
}

impl vector_i32 {
    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_u32_ref_1060(this: *mut Self, __args: u32) -> *mut i32 {
        rt::local!(v, __Cr___split_buffer_03b59<i32>);
        __Cr___split_buffer_03b59::<i32>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_i32_allocator_i32::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_409a::end(v as *mut __split_buffer_size_layout_409a);
        allocator_traits::<allocator<i32>>::construct_allocator_i32_ref(
            *__vector_layout_i32_allocator_i32::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_409a::__set_sentinel(v as *mut __split_buffer_size_layout_409a, end);
        __vector_layout_i32_allocator_i32::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<i32>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_back_u32_ref_1091(this: *mut Self, __args: u32) -> *mut i32 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<i32>>::construct_allocator_i32_ref(
                *__vector_layout_i32_allocator_i32::__alloc(&raw mut (*this).__layout_),
                __vector_layout_i32_allocator_i32::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_i32_allocator_i32::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_u32_ref_1060(this, __args);
        }
        __vector_layout_i32_allocator_i32::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

#[cfg(feature = "redline")]
impl vector_pair_Slot_Statement_ptr {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_Slot_ref(
        this: *mut Self,
        __args: *const Builder_Slot,
        __args_2: *mut Statement,
    ) -> *mut pair<Builder_Slot, *mut Statement> {
        rt::local!(v, __split_buffer_51ae);
        __split_buffer_51ae::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_27ac::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_7087::end(v as *mut __split_buffer_size_layout_7087);
        allocator_traits::<allocator_pair_Slot_Statement_ptr>::__Cr_construct_T_T_T_T_361_81a7d::<
            allocator_pair_Slot_Statement_ptr,
            Builder_Slot,
            *mut Statement,
        >(*__vector_layout_27ac::__alloc(&raw mut (*this).__layout_), end, __args, __args_2);
        end = end.add(1);
        __split_buffer_size_layout_7087::__set_sentinel(v as *mut __split_buffer_size_layout_7087, end);
        __vector_layout_27ac::__Cr___relocate_T_1d32f::<__split_buffer_51ae>(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_Slot_ref(
        this: *mut Self,
        __args: *const Builder_Slot,
        __args_2: *mut Statement,
    ) -> *mut pair<Builder_Slot, *mut Statement> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator_pair_Slot_Statement_ptr>::__Cr_construct_T_T_T_T_361_81a7d::<
                allocator_pair_Slot_Statement_ptr,
                Builder_Slot,
                *mut Statement,
            >(
                *__vector_layout_27ac::__alloc(&raw mut (*this).__layout_),
                __vector_layout_27ac::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
            );
            __vector_layout_27ac::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_Slot_ref(this, __args, __args_2);
        }
        __vector_layout_27ac::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_pair_string_string {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_i8_array_ref_i8_array_ref_1060<const N: usize, const M: usize>(
        this: *mut Self,
        __args: *const [i8; N],
        __args_2: *const [i8; M],
    ) -> *mut pair_const_string_const_string {
        rt::local!(v, __Cr___split_buffer_03b59<pair_const_string_const_string>);
        __Cr___split_buffer_03b59::<pair_const_string_const_string>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_3c0c::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_a64d::end(v as *mut __split_buffer_size_layout_a64d);
        allocator_traits::<allocator<pair_const_string_const_string>>::construct_allocator_pair_string_string_ref::<N, M>(
            *__vector_layout_3c0c::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout_a64d::__set_sentinel(v as *mut __split_buffer_size_layout_a64d, end);
        __vector_layout_3c0c::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<pair_const_string_const_string>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_i8_array_ref_i8_array_ref_1091<const N: usize, const M: usize>(
        this: *mut Self,
        __args: *const [i8; N],
        __args_2: *const [i8; M],
    ) -> *mut pair_const_string_const_string {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<pair_const_string_const_string>>::construct_allocator_pair_string_string_ref::<
                N,
                M,
            >(
                *__vector_layout_3c0c::__alloc(&raw mut (*this).__layout_),
                __vector_layout_3c0c::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
            );
            __vector_layout_3c0c::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_i8_array_ref_i8_array_ref_1060::<N, M>(this, __args, __args_2);
        }
        __vector_layout_3c0c::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    __Cr_vector_a38e9<
        pair<u32, Deserializer_UnresolvedForwardRef<T>>,
        allocator<pair<u32, Deserializer_UnresolvedForwardRef<T>>>,
    >
{
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_u32_ref_UnresolvedForwardRef_ref_1060(
        this: *mut Self,
        __args: u32,
        __args_2: *mut Deserializer_UnresolvedForwardRef<T>,
    ) -> *mut pair<u32, Deserializer_UnresolvedForwardRef<T>>
    where
        __Cr___split_buffer_03b59<pair<u32, Deserializer_UnresolvedForwardRef<T>>>: rt::Destroy,
    {
        rt::local!(v, __Cr___split_buffer_03b59<pair<u32, Deserializer_UnresolvedForwardRef<T>>>);
        __Cr___split_buffer_03b59::<pair<u32, Deserializer_UnresolvedForwardRef<T>>>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__Cr___vector_layout_98835::<
                pair<u32, Deserializer_UnresolvedForwardRef<T>>,
                allocator<pair<u32, Deserializer_UnresolvedForwardRef<T>>>,
            >::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<pair<u32, Deserializer_UnresolvedForwardRef<T>>>,
            pair<u32, Deserializer_UnresolvedForwardRef<T>>,
        >::end(
            v as *mut __Cr___split_buffer_size_layout_1fc79<
                __Cr___split_buffer_03b59<pair<u32, Deserializer_UnresolvedForwardRef<T>>>,
                pair<u32, Deserializer_UnresolvedForwardRef<T>>,
            >,
        );
        allocator_traits::<allocator<pair<u32, Deserializer_UnresolvedForwardRef<T>>>>::__Cr_construct_T_T_T_T_361_1211b::<allocator<pair<u32, Deserializer_UnresolvedForwardRef<T>>>, u32, Deserializer_UnresolvedForwardRef<T>>(*__Cr___vector_layout_98835::<pair<u32, Deserializer_UnresolvedForwardRef<T>>, allocator<pair<u32, Deserializer_UnresolvedForwardRef<T>>>>::__alloc(&raw mut (*this).__layout_), end, __args, __args_2);
        end = end.add(1);
        __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<pair<u32, Deserializer_UnresolvedForwardRef<T>>>,
            pair<u32, Deserializer_UnresolvedForwardRef<T>>,
        >::__set_sentinel(
            v as *mut __Cr___split_buffer_size_layout_1fc79<
                __Cr___split_buffer_03b59<pair<u32, Deserializer_UnresolvedForwardRef<T>>>,
                pair<u32, Deserializer_UnresolvedForwardRef<T>>,
            >,
            end,
        );
        __Cr___vector_layout_98835::<
            pair<u32, Deserializer_UnresolvedForwardRef<T>>,
            allocator<pair<u32, Deserializer_UnresolvedForwardRef<T>>>,
        >::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<pair<u32, Deserializer_UnresolvedForwardRef<T>>>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_u32_ref_UnresolvedForwardRef_ref_1091(
        this: *mut Self,
        __args: u32,
        __args_2: *mut Deserializer_UnresolvedForwardRef<T>,
    ) -> *mut pair<u32, Deserializer_UnresolvedForwardRef<T>>
    where
        __Cr___split_buffer_03b59<pair<u32, Deserializer_UnresolvedForwardRef<T>>>: rt::Destroy,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<pair<u32, Deserializer_UnresolvedForwardRef<T>>>>::__Cr_construct_T_T_T_T_361_1211b::<allocator<pair<u32, Deserializer_UnresolvedForwardRef<T>>>, u32, Deserializer_UnresolvedForwardRef<T>>(*__Cr___vector_layout_98835::<pair<u32, Deserializer_UnresolvedForwardRef<T>>, allocator<pair<u32, Deserializer_UnresolvedForwardRef<T>>>>::__alloc(&raw mut (*this).__layout_), __Cr___vector_layout_98835::<pair<u32, Deserializer_UnresolvedForwardRef<T>>, allocator<pair<u32, Deserializer_UnresolvedForwardRef<T>>>>::__end_ptr(&raw mut (*this).__layout_), __args, __args_2);
            __Cr___vector_layout_98835::<
                pair<u32, Deserializer_UnresolvedForwardRef<T>>,
                allocator<pair<u32, Deserializer_UnresolvedForwardRef<T>>>,
            >::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_u32_ref_UnresolvedForwardRef_ref_1060(this, __args, __args_2);
        }
        __Cr___vector_layout_98835::<
            pair<u32, Deserializer_UnresolvedForwardRef<T>>,
            allocator<pair<u32, Deserializer_UnresolvedForwardRef<T>>>,
        >::__end_ptr(&raw mut (*this).__layout_)
        .sub(1)
    }
}

#[cfg(feature = "v8")]
impl vector_b750 {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_ParallelWorkItem_ref<T: Copy>(
        this: *mut Self,
        __args: ParallelWorkItem,
        __args_2: *mut T,
    ) -> *mut pair<ParallelWorkItem, *mut MutablePage> {
        rt::local!(v, __split_buffer_5486);
        __split_buffer_5486::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_759e::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_031f::end(v as *mut __split_buffer_size_layout_031f);
        allocator_traits::<allocator_9892>::construct_allocator_9892_ref::<T>(
            *__vector_layout_759e::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout_031f::__set_sentinel(v as *mut __split_buffer_size_layout_031f, end);
        __vector_layout_759e::__Cr___relocate_T_1d32f::<__split_buffer_5486>(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_ParallelWorkItem_ref<T: Copy>(
        this: *mut Self,
        __args: ParallelWorkItem,
        __args_2: *mut T,
    ) -> *mut pair<ParallelWorkItem, *mut MutablePage> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator_9892>::construct_allocator_9892_ref::<T>(
                *__vector_layout_759e::__alloc(&raw mut (*this).__layout_),
                __vector_layout_759e::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
            );
            __vector_layout_759e::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_ParallelWorkItem_ref::<T>(this, __args, __args_2);
        }
        __vector_layout_759e::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

#[cfg(feature = "testing")]
impl vector_unique_ptr_SetupGlobalTask {
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_T_1060_8223f<T: Copy>(
        this: *mut Self,
        __args: *mut *mut T,
    ) -> *mut unique_ptr_SetupGlobalTask {
        rt::local!(v, __Cr___split_buffer_03b59<unique_ptr_SetupGlobalTask>);
        __Cr___split_buffer_03b59::<unique_ptr_SetupGlobalTask>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_0ef9::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_1cef::end(v as *mut __split_buffer_size_layout_1cef);
        allocator_traits::<allocator<unique_ptr_SetupGlobalTask>>::construct_allocator_unique_ptr_SetupGlobalTask_ref::<
            T,
        >(*__vector_layout_0ef9::__alloc(&raw mut (*this).__layout_), end, *__args);
        end = end.add(1);
        __split_buffer_size_layout_1cef::__set_sentinel(v as *mut __split_buffer_size_layout_1cef, end);
        __vector_layout_0ef9::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<unique_ptr_SetupGlobalTask>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_T_1091_50577<T: Copy>(
        this: *mut Self,
        __args: *mut *mut T,
    ) -> *mut unique_ptr_SetupGlobalTask {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<unique_ptr_SetupGlobalTask>>::construct_allocator_unique_ptr_SetupGlobalTask_ref::<T>(*__vector_layout_0ef9::__alloc(&raw mut (*this).__layout_), __vector_layout_0ef9::__end_ptr(&raw mut (*this).__layout_), *__args);
            __vector_layout_0ef9::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_T_1060_8223f::<T>(this, __args);
        }
        __vector_layout_0ef9::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_ElementOfImplCorpusType {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_usize_ref_1060(this: *mut Self, __args: usize) -> *mut usize {
        rt::local!(v, __split_buffer_usize_3b9e);
        __split_buffer_usize_3b9e::__Cr_ctor_usize_usize_allocator_usize_ref_0f961(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_0051::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __Cr___split_buffer_size_layout_1fc79::<__split_buffer_usize_3b9e, usize>::end(
            v as *mut __Cr___split_buffer_size_layout_1fc79<__split_buffer_usize_3b9e, usize>,
        );
        allocator_traits::<allocator<usize>>::__Cr_construct_T_T_T_361_17111::<allocator<usize>, usize>(
            *__vector_layout_0051::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __Cr___split_buffer_size_layout_1fc79::<__split_buffer_usize_3b9e, usize>::__set_sentinel(
            v as *mut __Cr___split_buffer_size_layout_1fc79<__split_buffer_usize_3b9e, usize>,
            end,
        );
        __vector_layout_0051::__Cr___relocate_T_1d32f::<__split_buffer_usize_3b9e>(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_usize_ref_1091(this: *mut Self, __args: usize) -> *mut usize {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<usize>>::__Cr_construct_T_T_T_361_17111::<allocator<usize>, usize>(
                *__vector_layout_0051::__alloc(&raw mut (*this).__layout_),
                __vector_layout_0051::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_0051::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_usize_ref_1060(this, __args);
        }
        __vector_layout_0051::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

#[cfg(feature = "v8")]
impl vector_1b58 {
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_T_1060_5527f<_Args0: Copy, const N: usize>(
        this: *mut Self,
        __args: _Args0,
    ) -> *mut DiscriminatedUnion_f0d8 {
        rt::local!(v, __Cr___split_buffer_03b59<DiscriminatedUnion_f0d8>);
        __Cr___split_buffer_03b59::<DiscriminatedUnion_f0d8>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_8292::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_5f93::end(v as *mut __split_buffer_size_layout_5f93);
        allocator_traits::<allocator<DiscriminatedUnion_f0d8>>::construct_allocator_f53f_ref::<_Args0, N>(
            *__vector_layout_8292::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_5f93::__set_sentinel(v as *mut __split_buffer_size_layout_5f93, end);
        __vector_layout_8292::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<DiscriminatedUnion_f0d8>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_T_1091_6089d<_Args0: Copy, const N: usize>(
        this: *mut Self,
        __args: _Args0,
    ) -> *mut DiscriminatedUnion_f0d8 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<DiscriminatedUnion_f0d8>>::construct_allocator_f53f_ref::<_Args0, N>(
                *__vector_layout_8292::__alloc(&raw mut (*this).__layout_),
                __vector_layout_8292::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_8292::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_T_1060_5527f::<_Args0, N>(this, __args);
        }
        __vector_layout_8292::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

#[cfg(feature = "v8")]
impl vector_CoverageBlock {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_i32_ref_i32_ref_u32_ref_1060(
        this: *mut Self,
        __args: i32,
        __args_2: i32,
        __args_3: u32,
    ) -> *mut CoverageBlock {
        rt::local!(v, __Cr___split_buffer_03b59<CoverageBlock>);
        __Cr___split_buffer_03b59::<CoverageBlock>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_CoverageBlock_ddf2::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_794f::end(v as *mut __split_buffer_size_layout_794f);
        allocator_traits::<allocator<CoverageBlock>>::construct_allocator_CoverageBlock_ref(
            *__vector_layout_CoverageBlock_ddf2::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
            __args_3,
        );
        end = end.add(1);
        __split_buffer_size_layout_794f::__set_sentinel(v as *mut __split_buffer_size_layout_794f, end);
        __vector_layout_CoverageBlock_ddf2::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<CoverageBlock>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_i32_ref_i32_ref_u32_ref_1091(
        this: *mut Self,
        __args: i32,
        __args_2: i32,
        __args_3: u32,
    ) -> *mut CoverageBlock {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<CoverageBlock>>::construct_allocator_CoverageBlock_ref(
                *__vector_layout_CoverageBlock_ddf2::__alloc(&raw mut (*this).__layout_),
                __vector_layout_CoverageBlock_ddf2::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
                __args_3,
            );
            __vector_layout_CoverageBlock_ddf2::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_i32_ref_i32_ref_u32_ref_1060(this, __args, __args_2, __args_3);
        }
        __vector_layout_CoverageBlock_ddf2::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

#[cfg(feature = "v8")]
impl vector_CoverageScript {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_Handle_Script_ref(
        this: *mut Self,
        __args: *mut Handle<crate::src::objects::script::Script>,
    ) -> *mut CoverageScript {
        rt::local!(v, __Cr___split_buffer_03b59<CoverageScript>);
        __Cr___split_buffer_03b59::<CoverageScript>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_CoverageScript_bc35::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_9810::end(v as *mut __split_buffer_size_layout_9810);
        allocator_traits::<allocator<CoverageScript>>::construct_allocator_CoverageScript_ref(
            *__vector_layout_CoverageScript_bc35::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_9810::__set_sentinel(v as *mut __split_buffer_size_layout_9810, end);
        __vector_layout_CoverageScript_bc35::__relocate___split_buffer_CoverageScript_e43c_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_Handle_Script_ref(
        this: *mut Self,
        __args: *mut Handle<crate::src::objects::script::Script>,
    ) -> *mut CoverageScript {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<CoverageScript>>::construct_allocator_CoverageScript_ref(
                *__vector_layout_CoverageScript_bc35::__alloc(&raw mut (*this).__layout_),
                __vector_layout_CoverageScript_bc35::__end_ptr(&raw mut (*this).__layout_),
                *__args,
            );
            __vector_layout_CoverageScript_bc35::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_Handle_Script_ref(this, __args);
        }
        __vector_layout_CoverageScript_bc35::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __Cr_vector_a38e9<Deserializer_UnresolvedForwardRef<T>, allocator<Deserializer_UnresolvedForwardRef<T>>> {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_Handle_HeapObject_ref(
        this: *mut Self,
        __args: Handle<HeapObject>,
        __args_2: i32,
        __args_3: Deserializer_ReferenceDescriptor<T>,
    ) -> *mut Deserializer_UnresolvedForwardRef<T>
    where
        __Cr___split_buffer_03b59<Deserializer_UnresolvedForwardRef<T>>: rt::Destroy,
    {
        rt::local!(v, __Cr___split_buffer_03b59<Deserializer_UnresolvedForwardRef<T>>);
        __Cr___split_buffer_03b59::<Deserializer_UnresolvedForwardRef<T>>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__Cr___vector_layout_98835::<
                Deserializer_UnresolvedForwardRef<T>,
                allocator<Deserializer_UnresolvedForwardRef<T>>,
            >::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<Deserializer_UnresolvedForwardRef<T>>,
            Deserializer_UnresolvedForwardRef<T>,
        >::end(
            v as *mut __Cr___split_buffer_size_layout_1fc79<
                __Cr___split_buffer_03b59<Deserializer_UnresolvedForwardRef<T>>,
                Deserializer_UnresolvedForwardRef<T>,
            >,
        );
        allocator_traits::<allocator<Deserializer_UnresolvedForwardRef<T>>>::construct_allocator_UnresolvedForwardRef_ref(*__Cr___vector_layout_98835::<Deserializer_UnresolvedForwardRef<T>, allocator<Deserializer_UnresolvedForwardRef<T>>>::__alloc(&raw mut (*this).__layout_), end, __args, __args_2, __args_3);
        end = end.add(1);
        __Cr___split_buffer_size_layout_1fc79::<
            __Cr___split_buffer_03b59<Deserializer_UnresolvedForwardRef<T>>,
            Deserializer_UnresolvedForwardRef<T>,
        >::__set_sentinel(
            v as *mut __Cr___split_buffer_size_layout_1fc79<
                __Cr___split_buffer_03b59<Deserializer_UnresolvedForwardRef<T>>,
                Deserializer_UnresolvedForwardRef<T>,
            >,
            end,
        );
        __Cr___vector_layout_98835::<
            Deserializer_UnresolvedForwardRef<T>,
            allocator<Deserializer_UnresolvedForwardRef<T>>,
        >::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<Deserializer_UnresolvedForwardRef<T>>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_Handle_HeapObject_ref(
        this: *mut Self,
        __args: Handle<HeapObject>,
        __args_2: i32,
        __args_3: Deserializer_ReferenceDescriptor<T>,
    ) -> *mut Deserializer_UnresolvedForwardRef<T>
    where
        __Cr___split_buffer_03b59<Deserializer_UnresolvedForwardRef<T>>: rt::Destroy,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<Deserializer_UnresolvedForwardRef<T>>>::construct_allocator_UnresolvedForwardRef_ref(*__Cr___vector_layout_98835::<Deserializer_UnresolvedForwardRef<T>, allocator<Deserializer_UnresolvedForwardRef<T>>>::__alloc(&raw mut (*this).__layout_), __Cr___vector_layout_98835::<Deserializer_UnresolvedForwardRef<T>, allocator<Deserializer_UnresolvedForwardRef<T>>>::__end_ptr(&raw mut (*this).__layout_), __args, __args_2, __args_3);
            __Cr___vector_layout_98835::<
                Deserializer_UnresolvedForwardRef<T>,
                allocator<Deserializer_UnresolvedForwardRef<T>>,
            >::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_Handle_HeapObject_ref(this, __args, __args_2, __args_3);
        }
        __Cr___vector_layout_98835::<
            Deserializer_UnresolvedForwardRef<T>,
            allocator<Deserializer_UnresolvedForwardRef<T>>,
        >::__end_ptr(&raw mut (*this).__layout_)
        .sub(1)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __Cr_vector_a38e9<Handle<T>, allocator<Handle<T>>> {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_T_Isolate_ptr_ref_1060(
        this: *mut Self,
        __args: internal_Tagged_c3d49<T>,
        __args_2: *mut Isolate,
    ) -> *mut Handle<T>
    where
        __Cr___split_buffer_03b59<Handle<T>>: rt::Destroy,
    {
        rt::local!(v, __Cr___split_buffer_03b59<Handle<T>>);
        __Cr___split_buffer_03b59::<Handle<T>>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__Cr___vector_layout_98835::<Handle<T>, allocator<Handle<T>>>::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<Handle<T>>, Handle<T>>::end(
            v as *mut __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Handle<T>>, Handle<T>>,
        );
        allocator_traits::<allocator<Handle<T>>>::construct_T_T_T_Isolate_ptr_ref_361(
            *__Cr___vector_layout_98835::<Handle<T>, allocator<Handle<T>>>::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
        );
        end = end.add(1);
        __Cr___split_buffer_size_layout_1fc79::<__Cr___split_buffer_03b59<Handle<T>>, Handle<T>>::__set_sentinel(
            v as *mut __Cr___split_buffer_size_layout_1fc79<__Cr___split_buffer_03b59<Handle<T>>, Handle<T>>,
            end,
        );
        __Cr___vector_layout_98835::<Handle<T>, allocator<Handle<T>>>::__Cr___relocate_T_1d32f::<
            __Cr___split_buffer_03b59<Handle<T>>,
        >(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_T_Isolate_ptr_ref_1091(
        this: *mut Self,
        __args: internal_Tagged_c3d49<T>,
        __args_2: *mut Isolate,
    ) -> *mut Handle<T>
    where
        __Cr___split_buffer_03b59<Handle<T>>: rt::Destroy,
    {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<Handle<T>>>::construct_T_T_T_Isolate_ptr_ref_361(
                *__Cr___vector_layout_98835::<Handle<T>, allocator<Handle<T>>>::__alloc(&raw mut (*this).__layout_),
                __Cr___vector_layout_98835::<Handle<T>, allocator<Handle<T>>>::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
            );
            __Cr___vector_layout_98835::<Handle<T>, allocator<Handle<T>>>::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_T_Isolate_ptr_ref_1060(this, __args, __args_2);
        }
        __Cr___vector_layout_98835::<Handle<T>, allocator<Handle<T>>>::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

#[cfg(feature = "v8")]
impl vector_Position {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_ProfileNode_ptr_ref(
        this: *mut Self,
        __args: *mut ProfileNode,
    ) -> *mut Position {
        rt::local!(v, __Cr___split_buffer_03b59<Position>);
        __Cr___split_buffer_03b59::<Position>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_Position_allocator_Position::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_2531::end(v as *mut __split_buffer_size_layout_2531);
        allocator_traits::<allocator<Position>>::construct_allocator_Position_ref(
            *__vector_layout_Position_allocator_Position::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_2531::__set_sentinel(v as *mut __split_buffer_size_layout_2531, end);
        __vector_layout_Position_allocator_Position::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<Position>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_ProfileNode_ptr_ref(this: *mut Self, __args: *mut ProfileNode) -> *mut Position {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<Position>>::construct_allocator_Position_ref(
                *__vector_layout_Position_allocator_Position::__alloc(&raw mut (*this).__layout_),
                __vector_layout_Position_allocator_Position::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_Position_allocator_Position::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_ProfileNode_ptr_ref(this, __args);
        }
        __vector_layout_Position_allocator_Position::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

#[cfg(feature = "v8")]
impl vector_SpillSlotInfo {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_i32_ref_u32_ref_bool_ref_1060(
        this: *mut Self,
        __args: i32,
        __args_2: u32,
        __args_3: bool,
    ) -> *mut StraightForwardRegisterAllocator_SpillSlotInfo {
        rt::local!(v, __Cr___split_buffer_03b59<StraightForwardRegisterAllocator_SpillSlotInfo>);
        __Cr___split_buffer_03b59::<StraightForwardRegisterAllocator_SpillSlotInfo>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_SpillSlotInfo_b428::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_97c0::end(v as *mut __split_buffer_size_layout_97c0);
        allocator_traits::<allocator<StraightForwardRegisterAllocator_SpillSlotInfo>>::construct_allocator_SpillSlotInfo_ref(*__vector_layout_SpillSlotInfo_b428::__alloc(&raw mut (*this).__layout_), end, __args, __args_2, __args_3);
        end = end.add(1);
        __split_buffer_size_layout_97c0::__set_sentinel(v as *mut __split_buffer_size_layout_97c0, end);
        __vector_layout_SpillSlotInfo_b428::__Cr___relocate_T_1d32f::<
            __Cr___split_buffer_03b59<StraightForwardRegisterAllocator_SpillSlotInfo>,
        >(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_i32_ref_u32_ref_bool_ref_1091(
        this: *mut Self,
        __args: i32,
        __args_2: u32,
        __args_3: bool,
    ) -> *mut StraightForwardRegisterAllocator_SpillSlotInfo {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<StraightForwardRegisterAllocator_SpillSlotInfo>>::construct_allocator_SpillSlotInfo_ref(*__vector_layout_SpillSlotInfo_b428::__alloc(&raw mut (*this).__layout_), __vector_layout_SpillSlotInfo_b428::__end_ptr(&raw mut (*this).__layout_), __args, __args_2, __args_3);
            __vector_layout_SpillSlotInfo_b428::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_i32_ref_u32_ref_bool_ref_1060(this, __args, __args_2, __args_3);
        }
        __vector_layout_SpillSlotInfo_b428::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

#[cfg(feature = "v8")]
impl vector_WasmTag {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_FunctionSig_ptr_ref(
        this: *mut Self,
        __args: *const crate::src::codegen::signature::Signature<ValueType>,
        __args_2: ModuleTypeIndex,
    ) -> *mut WasmTag {
        rt::local!(v, __Cr___split_buffer_03b59<WasmTag>);
        __Cr___split_buffer_03b59::<WasmTag>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_WasmTag_allocator_WasmTag::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_c7cd::end(v as *mut __split_buffer_size_layout_c7cd);
        allocator_traits::<allocator<WasmTag>>::construct_allocator_WasmTag_ref(
            *__vector_layout_WasmTag_allocator_WasmTag::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout_c7cd::__set_sentinel(v as *mut __split_buffer_size_layout_c7cd, end);
        __vector_layout_WasmTag_allocator_WasmTag::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<WasmTag>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_FunctionSig_ptr_ref(
        this: *mut Self,
        __args: *const crate::src::codegen::signature::Signature<ValueType>,
        __args_2: ModuleTypeIndex,
    ) -> *mut WasmTag {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<WasmTag>>::construct_allocator_WasmTag_ref(
                *__vector_layout_WasmTag_allocator_WasmTag::__alloc(&raw mut (*this).__layout_),
                __vector_layout_WasmTag_allocator_WasmTag::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
            );
            __vector_layout_WasmTag_allocator_WasmTag::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_FunctionSig_ptr_ref(this, __args, __args_2);
        }
        __vector_layout_WasmTag_allocator_WasmTag::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

#[cfg(feature = "v8")]
impl vector_String16 {
    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_i8_array_ref_1060_e7f37<const N: usize>(
        this: *mut Self,
        __args: *const [i8; N],
    ) -> *mut String16 {
        rt::local!(v, __Cr___split_buffer_03b59<String16>);
        __Cr___split_buffer_03b59::<String16>::__Cr_ctor_usize_usize_T_32af3(
            v,
            Self::__Cr___recommend_usize_const_c7cfd(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_String16_allocator_String16::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_4428::end(v as *mut __split_buffer_size_layout_4428);
        allocator_traits::<allocator<String16>>::construct_allocator_String16_ref::<N>(
            *__vector_layout_String16_allocator_String16::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_4428::__set_sentinel(v as *mut __split_buffer_size_layout_4428, end);
        __vector_layout_String16_allocator_String16::__relocate___split_buffer_String16_0e32_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_i8_array_ref_1091_405fd<const N: usize>(
        this: *mut Self,
        __args: *const [i8; N],
    ) -> *mut String16 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<String16>>::construct_allocator_String16_ref::<N>(
                *__vector_layout_String16_allocator_String16::__alloc(&raw mut (*this).__layout_),
                __vector_layout_String16_allocator_String16::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_String16_allocator_String16::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_i8_array_ref_1060_e7f37::<N>(this, __args);
        }
        __vector_layout_String16_allocator_String16::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}
