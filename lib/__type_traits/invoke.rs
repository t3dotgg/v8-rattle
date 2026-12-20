// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__type_traits/invoke.h

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::lib::__algorithm::all_of::{__all_of_Lambda, __all_of_b2a9_Lambda};
use crate::lib::__algorithm::comp::{__Cr___less_9257e, __equal_to};
use crate::lib::__algorithm::find::__find_generic_Lambda;
use crate::lib::__functional::function::{__Cr_function_3d7ed, __Cr_function_703b7, __Cr_function_8eaa9, __policy_storage};
use crate::lib::__functional::identity::{__identity, identity};
use crate::lib::__functional::operations::__Cr_equal_to_ba65a;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{__Cr_default_delete_b7b17, __Cr_unique_ptr_3dab3};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::{__Cr_vector_a38e9, vector__ConstructTransaction};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::list::{__Cr_list_f801f, list_tuple_i8};
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::strings::cord::Cord;
use crate::lib::tuple::{__Cr_tuple_39ed7, __Cr_tuple_5e5fd, __Cr_tuple_78ba7, __Cr_tuple_ae173};
use crate::src::base::flags::Flags;
use crate::src::base::once::CallOnce_Lambda;
use crate::src::base::platform::platform_linux::{
    FindEnclosingMapping_Lambda, GetSharedLibraryAddresses_Lambda, MemoryRegion,
};
use crate::src::base::virtual_address_space::IsValidMappingName_Lambda;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::HashKey;
use crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::ctrl_t;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::AssertHashEqConsistentImpl_Lambda;
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;
use crate::third_party::abseil_cpp::absl::status::internal::status_internal::StatusRep_ToString_Lambda;
use crate::third_party::abseil_cpp::absl::status::status_builder::StatusBuilder_SetCode_Lambda;
use crate::third_party::abseil_cpp::absl::status::statusor::BadStatusOrAccess_InitWhat_Lambda;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
#[cfg(feature = "builtins")]
use crate::src::builtins::builtins_call_gen::CallOrConstructBuiltinsAssembler_CallReceiver_Lambda;
#[cfg(feature = "builtins")]
use crate::src::builtins::builtins_collections_gen::{
    CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForBigIntKey_Lambda,
    CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForHeapNumberKey_Lambda,
    CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForSmiKey_Lambda,
};
#[cfg(feature = "builtins")]
use crate::src::builtins::builtins_string_gen::{
    StringBuiltinsAssembler_AllocAndCopyStringCharacters_Lambda_2087,
    StringBuiltinsAssembler_CopyStringCharacters_Lambda,
};
#[cfg(feature = "builtins")]
use crate::src::builtins::copies::src::compiler::turboshaft::assembler::Assembler_e670;
#[cfg(feature = "builtins")]
use crate::src::codegen::code_stub_assembler::{
    CodeStubAssembler_BuildFastArrayForEach_Lambda, CodeStubAssembler_ExtractToFixedArray_Lambda,
    CodeStubAssembler_FastCloneJSObject_Lambda_call_Lambda, CodeStubAssembler_FillFixedArrayWithValue_Lambda_6412,
    CodeStubAssembler_FillFixedArrayWithValue_Lambda_6421, CodeStubAssembler_FillFixedArrayWithValue_Lambda_6433,
    internal_CodeStubAssembler_SelectConstant_Lambda_854_0842b,
    internal_CodeStubAssembler_SelectConstant_Lambda_854_daafd,
};
#[cfg(feature = "builtins")]
use crate::src::ic::unary_op_assembler::{
    UnaryOpAssemblerImpl_IncrementOrDecrement_Lambda_234, UnaryOpAssemblerImpl_IncrementOrDecrement_Lambda_251,
    UnaryOpAssemblerImpl_IncrementOrDecrement_Lambda_254,
};
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::selection::Selector_PickRelated_Lambda;
#[cfg(feature = "redline")]
use crate::experimental::redline::corpus::corpus::RarityState_OnAdded_Lambda;
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::members::FreePrivateName_Lambda;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestInfo;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::src::gtest::TestSuite_Run_Lambda;
#[cfg(feature = "tests")]
use crate::lib::__format::parser_std_format_spec::__substitute_arg_id_format_context_Lambda;
#[cfg(feature = "torque_base")]
use crate::src::torque::declarable::ExternMacro;
#[cfg(feature = "torque_base")]
use crate::src::torque::rust_generator::NameOverloads_Lambda_1474;
#[cfg(feature = "unittests")]
use crate::lib::list::list_ff33;
#[cfg(feature = "unittests")]
use crate::lib::third_party::abseil_cpp::absl::random::internal::uniform_helper::{
    IntervalClosedClosedTag, IntervalClosedOpenTag, IntervalOpenClosedTag, IntervalOpenOpenTag,
};
#[cfg(feature = "unittests")]
use crate::lib::tuple::{tuple_7018, tuple_ASTNode_CopyableAny_CopyableAny};
#[cfg(feature = "unittests")]
use crate::lib::variant::{__base_1_monostate_dce1, __dtor_7f1e___destroy_Lambda, __traits_monostate_25bd};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::variant::{__base_1_monostate_a896, __traits_monostate_usize_26d2};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::Assembler_GraphVisitor_04bb;
#[cfg(feature = "unittests")]
use crate::test_::unittests::regexp::regexp_fuzzer::ArbitraryBytes_Lambda;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::SimdCrossCompilerDeterminismTest;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    internal_AggregateOfImpl_090a7, internal_AggregateOfImpl_3fc51, internal_AggregateOfImpl_59aa1,
    internal_AggregateOfImpl_5d043, internal_AggregateOfImpl_Init_Lambda_67_36627,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::{Domain, Domain_Flags};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::{
    ASTNode_NodeCount_Lambda, InGrammarImpl_PatternNode,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::internal_MapImpl_Init_Lambda_57_9959f;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::fixture_driver::FixtureDriver_Test_Lambda_267;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::register_absl_fuzzing_mocks::{
    ImplLogUniform, ImplPoisson, ImplUniform, ImplZipf,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    internal_AggregatePrinter_PrintCorpusValue_Lambda_324_4b23f,
    internal_AggregatePrinter_PrintCorpusValue_Lambda_324_8de3b,
    internal_AggregatePrinter_PrintCorpusValue_Lambda_324_98d15,
    internal_AggregatePrinter_PrintCorpusValue_Lambda_324_c13d1,
};
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions::{Action_IgnoreArgs, ReturnAction_Impl};
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::TypedExpectation_ActionAdaptor;
#[cfg(feature = "v8")]
use crate::experimental::redline::core_::builder::PrivateName;
#[cfg(feature = "v8")]
use crate::include::v8_isolate::Isolate;
#[cfg(feature = "v8")]
use crate::include::v8_local_handle::Local;
#[cfg(feature = "v8")]
use crate::include::v8_maybe::Maybe;
#[cfg(feature = "v8")]
use crate::include::v8_persistent_handle::Global;
#[cfg(feature = "v8")]
use crate::lib::__functional::ranges_operations::less;
#[cfg(feature = "v8")]
use crate::lib::__variant::monostate::monostate;
#[cfg(feature = "v8")]
use crate::lib::array::__Cr_array_92459;
#[cfg(feature = "v8")]
use crate::lib::third_party::abseil_cpp::absl::strings::str_format::FormatRawSink;
#[cfg(feature = "v8")]
use crate::lib::tuple::{
    tuple_StandardCharacterSet_u32, tuple_i16_Label_ptr, tuple_i16_i16_3642, tuple_i16_i16_const_u8_ptr_i32_u32_u32,
    tuple_i16_i16_u16_3bcd, tuple_i16_i16_u16_i32_u32_u32, tuple_i16_i16_u16_u16_i32_u32_u32,
    tuple_i16_i16_u16_u32_i32_u32_u32, tuple_i16_i16_u32_u32_5949, tuple_i16_i32_Label_ptr, tuple_i16_i32_u32,
    tuple_i16_u32, tuple_u16_Label_ptr, tuple_u16_StackCheckFlag, tuple_u16_i16, tuple_u16_i32,
    tuple_u16_i32_Label_ptr, tuple_u16_i32_u32, tuple_u16_u16, tuple_u16_u16_Label_ptr, tuple_u16_u16_u16_u32,
    tuple_u16_u16_u32, tuple_u16_u32, tuple_u16_u32_Label_ptr, tuple_u16_u32_u32, tuple_u32_Label_ptr,
    tuple_u32_const_u8_ptr, tuple_u32_u32, tuple_u32_u32_Label_ptr, tuple_u32_u32_u32,
};
#[cfg(feature = "v8")]
use crate::lib::variant::{
    __alt, __convert_to_bool, __ctor___generic_construct_Lambda, __dtor___destroy_Lambda, __variant___value_visitor,
    __variant_detail___base_0c6d9, __variant_detail___copy_constructor_f4995,
    __variant_detail___move_constructor_0d429, __variant_detail___traits_3951b, __variant_detail___union_79a2d,
    __variant_detail___union_8360d, __variant_detail___union_c1de9, __variant_detail___union_d70fb,
    variant_i8_ElementOfImplCorpusType,
};
#[cfg(feature = "v8")]
use crate::src::base::small_vector::SmallVector_OpIndex_1;
#[cfg(feature = "v8")]
use crate::src::base::string_format::{impl__FormattedStringPart_53111, impl__FormattedStringPart_e418b};
#[cfg(feature = "v8")]
use crate::src::baseline::baseline_compiler::{
    baseline_BaselineCompiler_TryEmitInlineSmiCompare_Lambda_2095_9d7d3,
    baseline_BaselineCompiler_TryEmitInlineSmiCompare_Lambda_2095_d2ef3,
};
#[cfg(feature = "v8")]
use crate::src::codegen::label::{Label, Label_Distance};
#[cfg(feature = "v8")]
use crate::src::codegen::tnode::{Float64T, IntPtrT, TNode, TNode_Number};
#[cfg(feature = "v8")]
use crate::src::codegen::x64::register_x64::Register;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction_scheduler::{
    InstructionScheduler_ScheduleGraphNode, InstructionScheduler_SchedulingQueue_PopBestCandidate_Lambda_108,
};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction_selector_impl::{CaseInfo, SwitchInfo_CasesSortedByValue_Lambda};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::register_allocator::{LiveRange, LiveRangeOrdering};
#[cfg(feature = "v8")]
use crate::src::compiler::code_assembler::{
    CodeAssemblerLabel, CodeAssembler_CheckedNode_Object_1, TypedCodeAssemblerVariable,
};
#[cfg(feature = "v8")]
use crate::src::compiler::heap_refs::MapRef;
#[cfg(feature = "v8")]
use crate::src::compiler::js_operator::hash_value_Lambda;
#[cfg(feature = "v8")]
use crate::src::compiler::js_type_hint_lowering::JSTypeHintLowering_BuildDeoptIfFeedbackIsInsufficient_Lambda;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface_WasmCallBuiltinThroughJumptable_Lambda, Assembler_3cdf, Assembler_728f, Assembler_9a5c,
    Assembler_GraphVisitor_242c, Assembler_GraphVisitor_bef9, Assembler_GraphVisitor_c47c, GraphEmitter, ReducerBase,
    ResolveAll_Lambda, StackBottom, turboshaft_Assembler_SplitEdge_Lambda_6311_01ff9,
    turboshaft_Assembler_SplitEdge_Lambda_6311_23121, turboshaft_Assembler_SplitEdge_Lambda_6311_2f01b,
    turboshaft_Assembler_SplitEdge_Lambda_6311_3092d, turboshaft_Assembler_SplitEdge_Lambda_6311_90421,
    turboshaft_Assembler_SplitEdge_Lambda_6311_a99f7,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::graph::Graph;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::if_else_cascade_to_switch_reducer::IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_253;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::{Any, OpIndex, V, WordWithBits};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer_TryMatchHeapObject_Lambda;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::{EffectHandler, SwitchOp_Case};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::type_inference_reducer::{
    TypeInferenceReducer_Analyze_Lambda, TypeInferenceReducer_RefineTypesAfterBranch_Lambda_246,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::types::Type;
#[cfg(feature = "v8")]
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
#[cfg(feature = "v8")]
use crate::src::handles::handles::Handle;
#[cfg(feature = "v8")]
use crate::src::heap::factory_base::FactoryBase_NewJSDispatchHandle_Lambda;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_assembler::{MaglevAssembler, PushArgumentsForBuiltin_Lambda, ZoneLabelRef};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_cse::HashNode_Lambda;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_builder::{
    MaglevGraphBuilder, MaglevGraphBuilder_BuildVirtualArgumentsObject_Lambda_14129,
    MaglevGraphBuilder_BuildVirtualArgumentsObject_Lambda_14134,
    MaglevGraphBuilder_BuildVirtualArgumentsObject_Lambda_14135, MaglevGraphBuilder_TryBuildNamedAccess_Lambda,
    MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_6385,
    MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_6389,
    MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_6390, Subgraph_MaglevGraphBuilder,
};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_optimizer::{MaglevGraphOptimizer, Subgraph_MaglevGraphOptimizer};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{
    AssertCondition, Input, Node, RegisterSnapshot, RootConstant, SmiConstant, ValueNode,
    VarargsNodeTMixin_args_from_to_Lambda,
};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_known_node_aspects::KnownMapsMerger_RequestedMapsAdmitSmis_Lambda;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_post_hoc_optimizations_processors::CommonSubexpressionEliminationProcessor_TryCSE_Lambda;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_reducer::{
    BranchResult, MaglevReducer_BuildFloat64Sign_Lambda_4546, MaglevReducer_BuildFloat64Sign_Lambda_call_Lambda_4553,
    MaglevReducer_BuildFloat64Sign_Lambda_call_Lambda_4556, MaglevReducer_BuildInt32Sign_Lambda_4527,
    MaglevReducer_BuildInt32Sign_Lambda_call_Lambda_4534, MaglevReducer_BuildInt32Sign_Lambda_call_Lambda_4535,
    MaglevReducer_FlushNodesToBlock_Lambda, MaglevReducer_MaglevGraphBuilder_BranchBuilder,
    MaglevReducer_TryFoldTestUndetectable_Lambda, MaglevReducer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1383,
    MaglevReducer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_call_Lambda_1379,
    MaglevReducer_TryReduceMapIteratorCreation_Lambda, MaglevReducer_TryReduceStringPrototypeCharAt_Lambda_6768,
    MaglevReducer_TryReduceStringPrototypeCharCodeAt_Lambda_6825,
    MaglevReducer_TryReduceStringPrototypeCodePointAt_Lambda_6874,
    MaglevReducer_TryReduceStringPrototypeSlice_Lambda_6907, ReduceResult,
    maglev_MaglevReducer_BuildInt32Max_Lambda_4503_18665, maglev_MaglevReducer_BuildInt32Max_Lambda_4503_390b3,
    maglev_MaglevReducer_BuildInt32Min_Lambda_4517_0371d, maglev_MaglevReducer_BuildInt32Min_Lambda_4517_ce95b,
    maglev_MaglevReducer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1310_f7d59,
    maglev_MaglevReducer_TryWithArrayIterationArgs_Lambda_call_Lambda_1122_1e931,
    maglev_MaglevReducer_TryWithArrayIterationArgs_Lambda_call_Lambda_1122_81c59,
};
#[cfg(feature = "v8")]
use crate::src::objects::contexts::Context;
#[cfg(feature = "v8")]
use crate::src::objects::feedback_vector::FeedbackVector;
#[cfg(feature = "v8")]
use crate::src::objects::heap_object::HeapObject;
#[cfg(feature = "v8")]
use crate::src::objects::js_locale::GetKeywordValuesFromLocale_Lambda;
#[cfg(feature = "v8")]
use crate::src::objects::objects::{Object, Object_Hasher};
#[cfg(feature = "v8")]
use crate::src::objects::smi::Smi;
#[cfg(feature = "v8")]
use crate::src::objects::string::String_;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
#[cfg(feature = "v8")]
use crate::src::objects::union::JSAny;
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_bytecodes::{
    detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_070e3,
    detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_10b8d,
    detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_3344b,
    detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_8bd59,
    detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_db9c1,
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_38abd,
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_54685,
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_6f8f3,
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_83e3b,
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_b08ad,
};
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_code_generator::CodeGenerator_GetArgumentValuesAsTuple_Lambda;
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_interpreter::{
    RawMatch_Lambda_1000, RawMatch_Lambda_1010, RawMatch_Lambda_1023, RawMatch_Lambda_1036, RawMatch_Lambda_1049,
    RawMatch_Lambda_1066, RawMatch_Lambda_1086, RawMatch_Lambda_1111, RawMatch_Lambda_585, RawMatch_Lambda_592,
    RawMatch_Lambda_600, RawMatch_Lambda_605, RawMatch_Lambda_613, RawMatch_Lambda_618, RawMatch_Lambda_623,
    RawMatch_Lambda_628, RawMatch_Lambda_633, RawMatch_Lambda_643, RawMatch_Lambda_657, RawMatch_Lambda_673,
    RawMatch_Lambda_678, RawMatch_Lambda_682, RawMatch_Lambda_687, RawMatch_Lambda_696, RawMatch_Lambda_705,
    RawMatch_Lambda_711, RawMatch_Lambda_720, RawMatch_Lambda_726, RawMatch_Lambda_736, RawMatch_Lambda_743,
    RawMatch_Lambda_751, RawMatch_Lambda_759, RawMatch_Lambda_767, RawMatch_Lambda_775, RawMatch_Lambda_783,
    RawMatch_Lambda_791, RawMatch_Lambda_799, RawMatch_Lambda_807, RawMatch_Lambda_816, RawMatch_Lambda_824,
    RawMatch_Lambda_832, RawMatch_Lambda_840, RawMatch_Lambda_848, RawMatch_Lambda_856, RawMatch_Lambda_864,
    RawMatch_Lambda_872, RawMatch_Lambda_880, RawMatch_Lambda_894, RawMatch_Lambda_908, RawMatch_Lambda_922,
    RawMatch_Lambda_937, RawMatch_Lambda_952, RawMatch_Lambda_967, RawMatch_Lambda_975, RawMatch_Lambda_983,
    RawMatch_Lambda_991,
};
#[cfg(feature = "v8")]
use crate::src::wasm::function_body_decoder_impl::{CatchCase, WasmDecoder_ctor_Lambda, WasmFullDecoder_HasCatchAll_Lambda};
#[cfg(feature = "v8")]
use crate::src::wasm::module_decoder_impl::ModuleDecoderImpl_DecodeExportSection_Lambda;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_module::WasmExport;
#[cfg(feature = "v8")]
use crate::src::zone::zone_compact_set::ZoneCompactSet_MapRef_const_iterator;
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::HashEq_Hash;
#[cfg(feature = "v8")]
use crate::third_party::inspector_protocol::crdtp::dispatch::FirstLessThan;
#[cfg(feature = "v8")]
use crate::third_party::inspector_protocol::crdtp::find_by_first::{FindByFirst_Lambda_34, FindByFirst_Lambda_50};
#[cfg(feature = "v8")]
use crate::third_party::inspector_protocol::crdtp::json::JSONEncoder_HandleString8_Lambda;

#[cfg(feature = "redline")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_T_88_853d9<T: Copy>(
    __args: *mut Selector_PickRelated_Lambda<T, *mut T>,
    __args_2: *const T,
) -> bool {
    Selector_PickRelated_Lambda::<T, *mut T>::call(__args, __args_2)
}

#[cfg(feature = "redline")]
#[inline]
pub unsafe fn __invoke_Lambda_ref_u32_ref_u32_ref_88(
    __args: *mut RarityState_OnAdded_Lambda,
    __args_2: u32,
    __args_3: u32,
) -> bool {
    RarityState_OnAdded_Lambda::call(__args, __args_2, __args_3)
}

#[cfg(feature = "redline")]
#[inline]
pub unsafe fn __invoke_Lambda_ref_PrivateName_ref_88<const N: usize>(
    __args: *mut FreePrivateName_Lambda<N>,
    __args_2: *const PrivateName,
) -> bool {
    FreePrivateName_Lambda::<N>::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_88_43bb5<T: Copy>(__args: *mut CallOnce_Lambda<*mut T>) {
    CallOnce_Lambda::<*mut T>::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_MemoryRegion_ref_Lambda_ref_MemoryRegion_ref_88_17a9a(
    __args: *mut FindEnclosingMapping_Lambda,
    __args_2: *const MemoryRegion,
) -> bool {
    FindEnclosingMapping_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_MemoryRegion_ref_Lambda_ref_MemoryRegion_ref_88_aace8(
    __args: *mut GetSharedLibraryAddresses_Lambda,
    __args_2: *const MemoryRegion,
) -> bool {
    GetSharedLibraryAddresses_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_i8_ref_Lambda_ref_i8_ref_88_bd2cc(
    __args: *mut IsValidMappingName_Lambda,
    __args_2: i8,
) -> bool {
    IsValidMappingName_Lambda::call(__args, __args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Label_ptr_ref_Distance_ref_88_6d9cb<const N: u8, const M: i32, const K: i32>(
    __args: *mut baseline_BaselineCompiler_TryEmitInlineSmiCompare_Lambda_2095_d2ef3<N, M, K>,
    __args_2: *mut Label,
    __args_3: Label_Distance,
) {
    baseline_BaselineCompiler_TryEmitInlineSmiCompare_Lambda_2095_d2ef3::<N, M, K>::call(__args, __args_2, __args_3);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Label_ptr_ref_Distance_ref_88_2de83<
    const N: u8,
    const M: i32,
    const K: i32,
    const L: i32,
>(
    __args: *mut baseline_BaselineCompiler_TryEmitInlineSmiCompare_Lambda_2095_9d7d3<N, M, K>,
    __args_2: *mut Label,
    __args_3: Label_Distance,
) {
    baseline_BaselineCompiler_TryEmitInlineSmiCompare_Lambda_2095_9d7d3::<N, M, K>::baseline_call_Label_ptr_Distance_const_cf455::<L>(__args, __args_2, __args_3);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Label_ptr_ref_Distance_ref_88_e63e9<
    const N: u8,
    const M: i32,
    const K: i32,
    const L: i32,
>(
    __args: *mut baseline_BaselineCompiler_TryEmitInlineSmiCompare_Lambda_2095_9d7d3<N, M, K>,
    __args_2: *mut Label,
    __args_3: Label_Distance,
) {
    baseline_BaselineCompiler_TryEmitInlineSmiCompare_Lambda_2095_9d7d3::<N, M, K>::baseline_call_Label_ptr_Distance_const_58df3::<L>(__args, __args_2, __args_3);
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_88_b02fb<T: Copy>(
    __args: *mut CallOrConstructBuiltinsAssembler_CallReceiver_Lambda<T>,
) -> TNode<JSAny> {
    CallOrConstructBuiltinsAssembler_CallReceiver_Lambda::<T>::call(__args)
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_Object_ref_CodeAssemblerLabel__ed053<T: Copy>(
    __args: *mut CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForSmiKey_Lambda<T>,
    __args_2: TNode<Object>,
    __args_3: *mut CodeAssemblerLabel,
    __args_4: *mut CodeAssemblerLabel,
) {
    CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForSmiKey_Lambda::<T>::call(
        __args, __args_2, __args_3, __args_4,
    );
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_Object_ref_CodeAssemblerLabel__964cf<T: Copy>(
    __args: *mut CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForHeapNumberKey_Lambda<T>,
    __args_2: TNode<Object>,
    __args_3: *mut CodeAssemblerLabel,
    __args_4: *mut CodeAssemblerLabel,
) {
    CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForHeapNumberKey_Lambda::<T>::call(
        __args, __args_2, __args_3, __args_4,
    );
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_Object_ref_CodeAssemblerLabel__058e3<T: Copy>(
    __args: *mut CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForBigIntKey_Lambda<T>,
    __args_2: TNode<Object>,
    __args_3: *mut CodeAssemblerLabel,
    __args_4: *mut CodeAssemblerLabel,
) {
    CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForBigIntKey_Lambda::<T>::call(
        __args, __args_2, __args_3, __args_4,
    );
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_IntPtrT_ref_88_51e29<T: Copy>(
    __args: *mut StringBuiltinsAssembler_CopyStringCharacters_Lambda<T>,
    __args_2: TNode<IntPtrT>,
) {
    StringBuiltinsAssembler_CopyStringCharacters_Lambda::<T>::call(__args, __args_2);
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_IntPtrT_ref_88_20c4b<T: Copy>(
    __args: *mut StringBuiltinsAssembler_AllocAndCopyStringCharacters_Lambda_2087<T>,
    __args_2: TNode<IntPtrT>,
) {
    StringBuiltinsAssembler_AllocAndCopyStringCharacters_Lambda_2087::<T>::call(__args, __args_2);
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_IntPtrT_ref_88_ceddd<T: Copy>(
    __args: *mut CodeStubAssembler_FastCloneJSObject_Lambda_call_Lambda<T>,
    __args_2: TNode<IntPtrT>,
) {
    CodeStubAssembler_FastCloneJSObject_Lambda_call_Lambda::<T>::call(__args, __args_2);
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_IntPtrT_ref_88_7fb9d<T: Copy>(
    __args: *mut CodeStubAssembler_BuildFastArrayForEach_Lambda<T>,
    __args_2: TNode<IntPtrT>,
) {
    CodeStubAssembler_BuildFastArrayForEach_Lambda::<T>::call(__args, __args_2);
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_88_14989<T: Copy>(__args: *mut CodeStubAssembler_ExtractToFixedArray_Lambda<T>) {
    CodeStubAssembler_ExtractToFixedArray_Lambda::<T>::call(__args);
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_HeapObject_ref_TNode_IntPtrT_r_fb939<T: Copy>(
    __args: *mut CodeStubAssembler_FillFixedArrayWithValue_Lambda_6412<T>,
    __args_2: TNode<HeapObject>,
    __args_3: TNode<IntPtrT>,
) {
    CodeStubAssembler_FillFixedArrayWithValue_Lambda_6412::<T>::call(__args, __args_2, __args_3);
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_HeapObject_ref_TNode_IntPtrT_r_0eb89<T: Copy>(
    __args: *mut CodeStubAssembler_FillFixedArrayWithValue_Lambda_6421<T>,
    __args_2: TNode<HeapObject>,
    __args_3: TNode<IntPtrT>,
) {
    CodeStubAssembler_FillFixedArrayWithValue_Lambda_6421::<T>::call(__args, __args_2, __args_3);
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_HeapObject_ref_TNode_IntPtrT_r_6de81<T: Copy>(
    __args: *mut CodeStubAssembler_FillFixedArrayWithValue_Lambda_6433<T>,
    __args_2: TNode<HeapObject>,
    __args_3: TNode<IntPtrT>,
) {
    CodeStubAssembler_FillFixedArrayWithValue_Lambda_6433::<T>::call(__args, __args_2, __args_3);
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_88_05455<T: Copy>(
    __args: *mut internal_CodeStubAssembler_SelectConstant_Lambda_854_0842b<T>,
) -> TNode<T> {
    internal_CodeStubAssembler_SelectConstant_Lambda_854_0842b::<T>::call(__args)
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_88_2dc11<T: Copy>(
    __args: *mut internal_CodeStubAssembler_SelectConstant_Lambda_854_daafd<T>,
) -> TNode<T> {
    internal_CodeStubAssembler_SelectConstant_Lambda_854_daafd::<T>::call(__args)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_Lambda_ref_ScheduleGraphNode_ptr_ref_88<const N: u8, const M: u8>(
    __args: *mut InstructionScheduler_SchedulingQueue_PopBestCandidate_Lambda_108<N, M>,
    __args_2: *mut InstructionScheduler_ScheduleGraphNode,
) -> bool {
    InstructionScheduler_SchedulingQueue_PopBestCandidate_Lambda_108::<N, M>::call(__args, __args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_Lambda_ref_CaseInfo_ref_CaseInfo_ref_88(
    __args: *mut SwitchInfo_CasesSortedByValue_Lambda,
    __args_2: CaseInfo,
    __args_3: CaseInfo,
) -> bool {
    SwitchInfo_CasesSortedByValue_Lambda::call(__args, __args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_T_88_4e449(__args: *mut hash_value_Lambda, __args_2: u8) -> usize {
    hash_value_Lambda::call(__args, __args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_T_88_c0d25<const N: u8>(
    __args: *mut JSTypeHintLowering_BuildDeoptIfFeedbackIsInsufficient_Lambda,
    __args_2: u8,
) -> bool {
    JSTypeHintLowering_BuildDeoptIfFeedbackIsInsufficient_Lambda::call::<N>(__args, __args_2)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_T_88_5436f<T: Copy>(
    __args: *mut ResolveAll_Lambda<Assembler_GraphVisitor_04bb, __Cr_tuple_39ed7<V<T>>>,
    __args_2: V<T>,
) -> __Cr_tuple_39ed7<V<T>> {
    ResolveAll_Lambda::<Assembler_GraphVisitor_04bb, __Cr_tuple_39ed7<V<T>>>::detail_call_T_const_368_32663(
        __args, __args_2,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_T_88_4c519<T: Copy>(
    __args: *mut ResolveAll_Lambda<Assembler_GraphVisitor_bef9, __Cr_tuple_39ed7<V<T>>>,
    __args_2: V<T>,
) -> __Cr_tuple_39ed7<V<T>> {
    ResolveAll_Lambda::<Assembler_GraphVisitor_bef9, __Cr_tuple_39ed7<V<T>>>::detail_call_T_const_368_331c5(
        __args, __args_2,
    )
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_T_88_15d37<T: Copy>(
    __args: *mut ResolveAll_Lambda<Assembler_e670, __Cr_tuple_39ed7<V<T>>>,
    __args_2: V<T>,
) -> __Cr_tuple_39ed7<V<T>> {
    ResolveAll_Lambda::<Assembler_e670, __Cr_tuple_39ed7<V<T>>>::detail_call_T_const_368_1702b(__args, __args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_T_88_f7de7<T: Copy>(
    __args: *mut ResolveAll_Lambda<Assembler_728f, __Cr_tuple_39ed7<V<T>>>,
    __args_2: V<T>,
) -> __Cr_tuple_39ed7<V<T>> {
    ResolveAll_Lambda::<Assembler_728f, __Cr_tuple_39ed7<V<T>>>::detail_call_T_const_368_958cd(__args, __args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_T_88_1d469<T: Copy>(
    __args: *mut ResolveAll_Lambda<Assembler_GraphVisitor_242c, __Cr_tuple_39ed7<V<T>>>,
    __args_2: V<T>,
) -> __Cr_tuple_39ed7<V<T>> {
    ResolveAll_Lambda::<Assembler_GraphVisitor_242c, __Cr_tuple_39ed7<V<T>>>::detail_call_T_const_368_a18e9(
        __args, __args_2,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_T_88_b11e7<T: Copy>(
    __args: *mut ResolveAll_Lambda<Assembler_3cdf, __Cr_tuple_39ed7<V<T>>>,
    __args_2: V<T>,
) -> __Cr_tuple_39ed7<V<T>> {
    ResolveAll_Lambda::<Assembler_3cdf, __Cr_tuple_39ed7<V<T>>>::detail_call_T_const_368_ef0ef(__args, __args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_T_88_37557<T: Copy>(
    __args: *mut ResolveAll_Lambda<Assembler_GraphVisitor_c47c, __Cr_tuple_39ed7<V<T>>>,
    __args_2: V<T>,
) -> __Cr_tuple_39ed7<V<T>> {
    ResolveAll_Lambda::<Assembler_GraphVisitor_c47c, __Cr_tuple_39ed7<V<T>>>::detail_call_T_const_368_d0377(
        __args, __args_2,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_T_88_eb8c3<T: Copy>(
    __args: *mut ResolveAll_Lambda<Assembler_9a5c, __Cr_tuple_39ed7<V<T>>>,
    __args_2: V<T>,
) -> __Cr_tuple_39ed7<V<T>> {
    ResolveAll_Lambda::<Assembler_9a5c, __Cr_tuple_39ed7<V<T>>>::detail_call_T_const_368_266e1(__args, __args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_88_9e227<T: Copy>(
    __args: *mut ResolveAll_Lambda<T, __Cr_tuple_ae173>,
) -> __Cr_tuple_ae173 {
    ResolveAll_Lambda::<T, __Cr_tuple_ae173>::call(__args)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_Lambda_ref_V_String__ref_88<T: Copy, U: Copy>(
    ret: *mut SmallVector_OpIndex_1,
    __args: *mut AssemblerOpInterface_WasmCallBuiltinThroughJumptable_Lambda<
        ReducerBase<GraphEmitter<StackBottom<T, U>>>,
    >,
    __args_2: V<String_>,
) {
    AssemblerOpInterface_WasmCallBuiltinThroughJumptable_Lambda::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::call(
        ret, __args, __args_2,
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_EffectHandler_ref_88_954bb(
    __args: *mut turboshaft_Assembler_SplitEdge_Lambda_6311_23121,
    __args_2: *mut EffectHandler,
) -> bool {
    turboshaft_Assembler_SplitEdge_Lambda_6311_23121::call(__args, __args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_EffectHandler_ref_88_0fcfb(
    __args: *mut turboshaft_Assembler_SplitEdge_Lambda_6311_3092d,
    __args_2: *mut EffectHandler,
) -> bool {
    turboshaft_Assembler_SplitEdge_Lambda_6311_3092d::call(__args, __args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_EffectHandler_ref_88_173ab(
    __args: *mut turboshaft_Assembler_SplitEdge_Lambda_6311_2f01b,
    __args_2: *mut EffectHandler,
) -> bool {
    turboshaft_Assembler_SplitEdge_Lambda_6311_2f01b::call(__args, __args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_EffectHandler_ref_88_ceeab(
    __args: *mut turboshaft_Assembler_SplitEdge_Lambda_6311_90421,
    __args_2: *mut EffectHandler,
) -> bool {
    turboshaft_Assembler_SplitEdge_Lambda_6311_90421::call(__args, __args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_EffectHandler_ref_88_e35dd(
    __args: *mut turboshaft_Assembler_SplitEdge_Lambda_6311_a99f7,
    __args_2: *mut EffectHandler,
) -> bool {
    turboshaft_Assembler_SplitEdge_Lambda_6311_a99f7::call(__args, __args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_EffectHandler_ref_88_28347(
    __args: *mut turboshaft_Assembler_SplitEdge_Lambda_6311_01ff9,
    __args_2: *mut EffectHandler,
) -> bool {
    turboshaft_Assembler_SplitEdge_Lambda_6311_01ff9::call(__args, __args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_Lambda_ref_Case_ref_Case_ref_88(
    __args: *mut IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_253,
    __args_2: SwitchOp_Case,
    __args_3: SwitchOp_Case,
) -> bool {
    IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_253::call(__args, __args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_OpIndex_ref_88_7f421<T: Copy>(
    __args: *mut MachineOptimizationReducer_TryMatchHeapObject_Lambda<T>,
    __args_2: OpIndex,
) -> bool {
    MachineOptimizationReducer_TryMatchHeapObject_Lambda::<T>::call(__args, V::<Any>::new_OpIndex(__args_2))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_Lambda_ref_ostream_ref_Graph_ref_OpIndex_ref_88<T: Copy>(
    __args: *mut TypeInferenceReducer_Analyze_Lambda<T>,
    __args_2: *mut ostream,
    __args_3: *const Graph,
    __args_4: OpIndex,
) -> bool {
    TypeInferenceReducer_Analyze_Lambda::<T>::call(__args, __args_2, __args_3, __args_4)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_Lambda_ref_OpIndex_ref_Type_ref_88<T: Copy>(
    __args: *mut TypeInferenceReducer_RefineTypesAfterBranch_Lambda_246<T>,
    __args_2: OpIndex,
    __args_3: *const Type,
) {
    TypeInferenceReducer_RefineTypesAfterBranch_Lambda_246::<T>::call(__args, __args_2, __args_3);
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_Lambda_ref_TNode_Smi_ref_TypedCodeAssemblerVari<const N: u8, const M: i32>(
    __args: *mut UnaryOpAssemblerImpl_IncrementOrDecrement_Lambda_234<N>,
    __args_2: TNode<Smi>,
    __args_3: *mut TypedCodeAssemblerVariable<Smi>,
    __args_4: *mut CodeAssemblerLabel,
    __args_5: *mut TypedCodeAssemblerVariable<Float64T>,
) -> TNode<Smi> {
    UnaryOpAssemblerImpl_IncrementOrDecrement_Lambda_234::<N>::call::<M>(__args, __args_2, __args_3, __args_4, __args_5)
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_Lambda_ref_TNode_Float64T_ref_88<const N: u8, const M: i32>(
    __args: *mut UnaryOpAssemblerImpl_IncrementOrDecrement_Lambda_251<N>,
    __args_2: TNode<Float64T>,
) -> TNode<Float64T> {
    UnaryOpAssemblerImpl_IncrementOrDecrement_Lambda_251::<N>::call::<M>(__args, __args_2)
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_Lambda_ref_TNode_Context_ref_TNode_HeapObject_r<const N: u8>(
    __args: *mut UnaryOpAssemblerImpl_IncrementOrDecrement_Lambda_254<N>,
    __args_2: TNode<Context>,
    __args_3: TNode<HeapObject>,
) -> CodeAssembler_CheckedNode_Object_1 {
    UnaryOpAssemblerImpl_IncrementOrDecrement_Lambda_254::<N>::call(__args, __args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_Lambda_ref_Handle_FeedbackVector_ref_88<T: Copy, const N: i32>(
    __args: *mut PushArgumentsForBuiltin_Lambda<T, Handle<FeedbackVector>>,
    __args_2: Handle<FeedbackVector>,
) {
    PushArgumentsForBuiltin_Lambda::<T, Handle<FeedbackVector>>::call::<N>(__args, __args_2);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_T_88_0596d<T: Copy, const N: u16>(
    __args: *mut HashNode_Lambda<T>,
    __args_2: *mut u8,
) -> usize {
    HashNode_Lambda::<T>::cse_call_T_const_113_2a163::<N>(__args, __args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_Lambda_ref_bool_ref_88<T: Copy, const N: u16>(
    __args: *mut HashNode_Lambda<T>,
    __args_2: *mut bool,
) -> usize {
    HashNode_Lambda::<T>::call_bool_ref::<N>(__args, __args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_T_88_c089d<T: Copy, const N: u16>(
    __args: *mut HashNode_Lambda<T>,
    __args_2: *mut u32,
) -> usize {
    HashNode_Lambda::<T>::cse_call_T_const_113_9dc53::<N>(__args, __args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_T_88_52627<T: Copy, const N: u16>(
    __args: *mut HashNode_Lambda<T>,
    __args_2: *mut i32,
) -> usize {
    HashNode_Lambda::<T>::cse_call_T_const_113_40f7d::<N>(__args, __args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_Lambda_ref_T_DeoptimizeReason_ref_88<T: Copy, _Args1: Copy, const N: u16>(
    __args: *mut HashNode_Lambda<T>,
    __args_2: *mut _Args1,
    __args_3: *mut DeoptimizeReason,
) -> usize {
    HashNode_Lambda::<T>::call_T_DeoptimizeReason_ref_const_113::<_Args1, N>(__args, __args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_Lambda_ref_AssertCondition_ref_T_88<T: Copy, const N: u16>(
    __args: *mut HashNode_Lambda<T>,
    __args_2: *mut AssertCondition,
    __args_3: *mut u8,
) -> usize {
    HashNode_Lambda::<T>::call_AssertCondition_ref::<N>(__args, __args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_88_c978b<T: Copy, const N: u16>(__args: *mut HashNode_Lambda<T>) -> usize {
    HashNode_Lambda::<T>::call::<N>(__args)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_Lambda_ref_i32_ref_88<const N: usize, T: Copy, const M: usize>(
    __args: *mut VarargsNodeTMixin_args_from_to_Lambda<N, T>,
    __args_2: i32,
) -> Input {
    VarargsNodeTMixin_args_from_to_Lambda::<N, T>::call::<M>(__args, __args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_MapRef_ref_88_09679<T: Copy>(
    __args: *mut KnownMapsMerger_RequestedMapsAdmitSmis_Lambda<T>,
    __args_2: MapRef,
) -> bool {
    KnownMapsMerger_RequestedMapsAdmitSmis_Lambda::<T>::call(__args, __args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_88_9fefd<T: Copy, const N: usize, const M: u16>(
    __args: *mut CommonSubexpressionEliminationProcessor_TryCSE_Lambda<T, __Cr_array_b7f31<*mut ValueNode, N>>,
) -> *mut T {
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda::<T, __Cr_array_b7f31<*mut ValueNode, N>>::maglev_call_const_587_48c01::<M>(__args)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_88_e60bd<T: Copy, const N: u16>(
    __args: *mut CommonSubexpressionEliminationProcessor_TryCSE_Lambda<T, __Cr_array_92459<*mut ValueNode>>,
) -> *mut T {
    CommonSubexpressionEliminationProcessor_TryCSE_Lambda::<T, __Cr_array_92459<*mut ValueNode>>::maglev_call_const_587_9a807::<N>(__args)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_Lambda_ref_pair_i32_Node_ptr_ref_pair_i32_Node_<T: Copy>(
    __args: *mut MaglevReducer_FlushNodesToBlock_Lambda<T>,
    __args_2: pair<i32, *mut Node>,
    __args_3: pair<i32, *mut Node>,
) -> bool {
    MaglevReducer_FlushNodesToBlock_Lambda::<T>::call(__args, __args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_MapRef_ref_88_d3133<T: Copy>(
    __args: *mut MaglevReducer_TryFoldTestUndetectable_Lambda<T>,
    __args_2: MapRef,
) -> bool {
    MaglevReducer_TryFoldTestUndetectable_Lambda::<T>::call(__args, __args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_MapRef_ref_88_360c7<T: Copy>(
    __args: *mut MaglevReducer_TryReduceMapIteratorCreation_Lambda<T>,
    __args_2: MapRef,
) -> bool {
    MaglevReducer_TryReduceMapIteratorCreation_Lambda::<T>::call(__args, __args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_Lambda_ref_i8_ptr_ref_88<T: Copy>(
    ret: *mut string,
    __args: *mut GetKeywordValuesFromLocale_Lambda<T>,
    __args_2: *const i8,
) {
    GetKeywordValuesFromLocale_Lambda::<T>::call(ret, __args, __args_2);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_7af07<
    const N: u8,
    const M: u8,
    const K: u8,
    const L: i32,
>(
    __args: *mut detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_6f8f3<
        N,
        M,
        K,
        detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_10b8d<N, M, K>,
    >,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
) {
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_6f8f3::<
        N,
        M,
        K,
        detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_10b8d<N, M, K>,
    >::call::<L>(__args, __args_2, __args_3);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_810a5<
    const N: u8,
    const M: u8,
    const K: u8,
    const L: i32,
>(
    __args: *mut detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_54685<
        N,
        M,
        K,
        detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_db9c1<N, M, K>,
    >,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
    __args_4: integral_constant<i32>,
) {
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_54685::<
        N,
        M,
        K,
        detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_db9c1<N, M, K>,
    >::call::<L>(__args, __args_2, __args_3, __args_4);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_88_fc159<const N: u8>(
    __args: *mut detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_38abd<
        N,
        4,
        detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_3344b<N>,
    >,
    __args_2: integral_constant<i32>,
) {
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_38abd::<
        N,
        4,
        detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_3344b<N>,
    >::call(__args, __args_2);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_c1f1d<
    const N: u8,
    const M: u8,
    const K: i32,
    const L: i32,
>(
    __args: *mut detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_b08ad<
        N,
        M,
        detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_8bd59<N, M>,
    >,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
    __args_4: integral_constant<i32>,
    __args_5: integral_constant<i32>,
    __args_6: integral_constant<i32>,
    __args_7: integral_constant<i32>,
) {
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_b08ad::<
        N,
        M,
        detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_8bd59<N, M>,
    >::call::<K, L>(__args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_bf2eb<
    const N: u8,
    const M: u8,
    const K: i32,
    const L: i32,
>(
    __args: *mut detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_83e3b<
        N,
        M,
        detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_070e3<N, M>,
    >,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
    __args_4: integral_constant<i32>,
    __args_5: integral_constant<i32>,
    __args_6: integral_constant<i32>,
    __args_7: integral_constant<i32>,
    __args_8: integral_constant<i32>,
) {
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_83e3b::<
        N,
        M,
        detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_070e3<N, M>,
    >::call::<K, L>(__args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_07b7b<T: Copy, const N: u8>(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_Lambda<T>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
) -> tuple_i16_Label_ptr {
    CodeGenerator_GetArgumentValuesAsTuple_Lambda::<T>::regexp_call_integral_constant_Operand_0_integral_constant_O_d32f1::<N>(__args, __args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_88_d28f7<
    T: Copy,
    U: Copy,
    const N: u8,
    const M: u8,
>(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_Lambda<T>,
    __args_2: integral_constant<i32>,
) -> __Cr_tuple_39ed7<U> {
    CodeGenerator_GetArgumentValuesAsTuple_Lambda::<T>::regexp_call_integral_constant_Operand_0_const_72_e411b::<U, N, M>(
        __args, __args_2,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_861f9<T: Copy, const N: u8>(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_Lambda<T>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
) -> tuple_u16_i16 {
    CodeGenerator_GetArgumentValuesAsTuple_Lambda::<T>::regexp_call_integral_constant_Operand_0_integral_constant_O_3662d::<N>(__args, __args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_d5445<T: Copy, const N: u8>(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_Lambda<T>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
    __args_4: integral_constant<i32>,
) -> tuple_u32_u32_Label_ptr {
    CodeGenerator_GetArgumentValuesAsTuple_Lambda::<T>::regexp_call_integral_constant_Operand_0_integral_constant_O_06e29::<N>(__args, __args_2, __args_3, __args_4)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_f75cb<T: Copy, const N: u8>(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_Lambda<T>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
) -> tuple_u32_Label_ptr {
    CodeGenerator_GetArgumentValuesAsTuple_Lambda::<T>::regexp_call_integral_constant_Operand_0_integral_constant_O_5d7c7::<N>(__args, __args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_61c0d<T: Copy, const N: u8, const M: u8>(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_Lambda<T>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
) -> tuple_u16_Label_ptr {
    CodeGenerator_GetArgumentValuesAsTuple_Lambda::<T>::regexp_call_integral_constant_Operand_0_integral_constant_O_911af::<N, M>(__args, __args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_cfd61<T: Copy, const N: u8>(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_Lambda<T>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
    __args_4: integral_constant<i32>,
) -> tuple_u16_u32_Label_ptr {
    CodeGenerator_GetArgumentValuesAsTuple_Lambda::<T>::regexp_call_integral_constant_Operand_0_integral_constant_O_11ae5::<N>(__args, __args_2, __args_3, __args_4)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_715c3<T: Copy, const N: u8>(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_Lambda<T>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
    __args_4: integral_constant<i32>,
) -> tuple_u16_u16_Label_ptr {
    CodeGenerator_GetArgumentValuesAsTuple_Lambda::<T>::regexp_call_integral_constant_Operand_0_integral_constant_O_b62bb::<N>(__args, __args_2, __args_3, __args_4)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_88_3c927<T: Copy, const N: u8>(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_Lambda<T>,
    __args_2: integral_constant<i32>,
) -> __Cr_tuple_39ed7<*mut Label> {
    CodeGenerator_GetArgumentValuesAsTuple_Lambda::<T>::regexp_call_integral_constant_Operand_0_const_72_264d7::<N>(
        __args, __args_2,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_a53e9<T: Copy, const N: u8>(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_Lambda<T>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
    __args_4: integral_constant<i32>,
) -> tuple_u16_i32_Label_ptr {
    CodeGenerator_GetArgumentValuesAsTuple_Lambda::<T>::regexp_call_integral_constant_Operand_0_integral_constant_O_c838d::<N>(__args, __args_2, __args_3, __args_4)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_62e7d<T: Copy, const N: u8>(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_Lambda<T>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
    __args_4: integral_constant<i32>,
) -> tuple_i16_i32_Label_ptr {
    CodeGenerator_GetArgumentValuesAsTuple_Lambda::<T>::regexp_call_integral_constant_Operand_0_integral_constant_O_04ed9::<N>(__args, __args_2, __args_3, __args_4)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_53a19<T: Copy>(
    __args: *mut RawMatch_Lambda_1000<T>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
) -> tuple_StandardCharacterSet_u32 {
    RawMatch_Lambda_1000::<T>::call(__args, __args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_9e181<T: Copy>(
    __args: *mut RawMatch_Lambda_1010<T>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
    __args_4: integral_constant<i32>,
    __args_5: integral_constant<i32>,
    __args_6: integral_constant<i32>,
    __args_7: integral_constant<i32>,
) -> tuple_i16_i16_u16_i32_u32_u32 {
    RawMatch_Lambda_1010::<T>::call(__args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_8ee43<T: Copy>(
    __args: *mut RawMatch_Lambda_1023<T>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
    __args_4: integral_constant<i32>,
    __args_5: integral_constant<i32>,
    __args_6: integral_constant<i32>,
    __args_7: integral_constant<i32>,
    __args_8: integral_constant<i32>,
) -> tuple_i16_i16_u16_u32_i32_u32_u32 {
    RawMatch_Lambda_1023::<T>::call(__args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_9c9ed<T: Copy>(
    __args: *mut RawMatch_Lambda_1036<T>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
    __args_4: integral_constant<i32>,
    __args_5: integral_constant<i32>,
    __args_6: integral_constant<i32>,
    __args_7: integral_constant<i32>,
) -> tuple_i16_i16_const_u8_ptr_i32_u32_u32 {
    RawMatch_Lambda_1036::<T>::call(__args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_4c4e5<T: Copy>(
    __args: *mut RawMatch_Lambda_1049<T>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
    __args_4: integral_constant<i32>,
    __args_5: integral_constant<i32>,
    __args_6: integral_constant<i32>,
    __args_7: integral_constant<i32>,
    __args_8: integral_constant<i32>,
) -> tuple_i16_i16_u16_3bcd {
    RawMatch_Lambda_1049::<T>::call(__args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_4afd9<T: Copy>(
    __args: *mut RawMatch_Lambda_1066<T>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
    __args_4: integral_constant<i32>,
    __args_5: integral_constant<i32>,
    __args_6: integral_constant<i32>,
    __args_7: integral_constant<i32>,
    __args_8: integral_constant<i32>,
) -> tuple_i16_i16_u16_u16_i32_u32_u32 {
    RawMatch_Lambda_1066::<T>::call(__args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_76951<T: Copy>(
    __args: *mut RawMatch_Lambda_1086<T>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
    __args_4: integral_constant<i32>,
    __args_5: integral_constant<i32>,
    __args_6: integral_constant<i32>,
    __args_7: integral_constant<i32>,
    __args_8: integral_constant<i32>,
    __args_9: integral_constant<i32>,
    __args_10: integral_constant<i32>,
    __args_11: integral_constant<i32>,
    __args_12: integral_constant<i32>,
    __args_13: integral_constant<i32>,
) -> tuple_i16_i16_u32_u32_5949 {
    RawMatch_Lambda_1086::<T>::call(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10, __args_11,
        __args_12, __args_13,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_79f5f<T: Copy>(
    __args: *mut RawMatch_Lambda_1111<T>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
    __args_4: integral_constant<i32>,
    __args_5: integral_constant<i32>,
    __args_6: integral_constant<i32>,
    __args_7: integral_constant<i32>,
    __args_8: integral_constant<i32>,
    __args_9: integral_constant<i32>,
    __args_10: integral_constant<i32>,
    __args_11: integral_constant<i32>,
    __args_12: integral_constant<i32>,
    __args_13: integral_constant<i32>,
    __args_14: integral_constant<i32>,
    __args_15: integral_constant<i32>,
    __args_16: integral_constant<i32>,
    __args_17: integral_constant<i32>,
    __args_18: integral_constant<i32>,
    __args_19: integral_constant<i32>,
    __args_20: integral_constant<i32>,
    __args_21: integral_constant<i32>,
) -> tuple_i16_i16_3642 {
    RawMatch_Lambda_1111::<T>::call(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10, __args_11,
        __args_12, __args_13, __args_14, __args_15, __args_16, __args_17, __args_18, __args_19, __args_20, __args_21,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_88_e0177<T: Copy>(
    __args: *mut RawMatch_Lambda_585<T>,
    __args_2: integral_constant<i32>,
) -> __Cr_tuple_39ed7<u32> {
    RawMatch_Lambda_585::<T>::call(__args, __args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_1d2b9<T: Copy>(
    __args: *mut RawMatch_Lambda_592<T>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
) -> tuple_u16_StackCheckFlag {
    RawMatch_Lambda_592::<T>::call(__args, __args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_07c07<T: Copy>(
    __args: *mut RawMatch_Lambda_600<T>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
) -> tuple_u16_i32 {
    RawMatch_Lambda_600::<T>::call(__args, __args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_5935f<T: Copy>(
    __args: *mut RawMatch_Lambda_605<T>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
) -> tuple_u16_u16 {
    RawMatch_Lambda_605::<T>::call(__args, __args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_6c62b<T: Copy>(
    __args: *mut RawMatch_Lambda_613<T>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
) -> tuple_u16_i16 {
    RawMatch_Lambda_613::<T>::call(__args, __args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_bc739<T: Copy>(
    __args: *mut RawMatch_Lambda_618<T>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
) -> tuple_u16_i16 {
    RawMatch_Lambda_618::<T>::call(__args, __args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_88_04327<T: Copy>(
    __args: *mut RawMatch_Lambda_623<T>,
    __args_2: integral_constant<i32>,
) -> __Cr_tuple_39ed7<u16> {
    RawMatch_Lambda_623::<T>::call(__args, __args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_88_970b1<T: Copy>(
    __args: *mut RawMatch_Lambda_628<T>,
    __args_2: integral_constant<i32>,
) -> __Cr_tuple_39ed7<u16> {
    RawMatch_Lambda_628::<T>::call(__args, __args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_88_8ec3b<T: Copy>(
    __args: *mut RawMatch_Lambda_633<T>,
    __args_2: integral_constant<i32>,
) -> __Cr_tuple_39ed7<u16> {
    RawMatch_Lambda_633::<T>::call(__args, __args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_88_c360b<T: Copy>(
    __args: *mut RawMatch_Lambda_643<T>,
    __args_2: integral_constant<i32>,
) -> __Cr_tuple_39ed7<i16> {
    RawMatch_Lambda_643::<T>::call(__args, __args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_88_8b54f<T: Copy>(
    __args: *mut RawMatch_Lambda_657<T>,
    __args_2: integral_constant<i32>,
) -> __Cr_tuple_39ed7<u16> {
    RawMatch_Lambda_657::<T>::call(__args, __args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_88_b56b1<T: Copy>(
    __args: *mut RawMatch_Lambda_673<T>,
    __args_2: integral_constant<i32>,
) -> __Cr_tuple_39ed7<i16> {
    RawMatch_Lambda_673::<T>::call(__args, __args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_88_b2dc3<T: Copy>(
    __args: *mut RawMatch_Lambda_678<T>,
    __args_2: integral_constant<i32>,
) -> __Cr_tuple_39ed7<u32> {
    RawMatch_Lambda_678::<T>::call(__args, __args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_3ae39<T: Copy>(
    __args: *mut RawMatch_Lambda_682<T>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
) -> tuple_i16_u32 {
    RawMatch_Lambda_682::<T>::call(__args, __args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_88_855f9<T: Copy>(
    __args: *mut RawMatch_Lambda_687<T>,
    __args_2: integral_constant<i32>,
) -> __Cr_tuple_39ed7<u32> {
    RawMatch_Lambda_687::<T>::call(__args, __args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_b6771<T: Copy>(
    __args: *mut RawMatch_Lambda_696<T>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
    __args_4: integral_constant<i32>,
) -> tuple_i16_i32_u32 {
    RawMatch_Lambda_696::<T>::call(__args, __args_2, __args_3, __args_4)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_88_f0fe9<T: Copy>(
    __args: *mut RawMatch_Lambda_705<T>,
    __args_2: integral_constant<i32>,
) -> __Cr_tuple_39ed7<i16> {
    RawMatch_Lambda_705::<T>::call(__args, __args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_8e40f<T: Copy>(
    __args: *mut RawMatch_Lambda_711<T>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
    __args_4: integral_constant<i32>,
) -> tuple_i16_i32_u32 {
    RawMatch_Lambda_711::<T>::call(__args, __args_2, __args_3, __args_4)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_88_91fc3<T: Copy>(
    __args: *mut RawMatch_Lambda_720<T>,
    __args_2: integral_constant<i32>,
) -> __Cr_tuple_39ed7<i16> {
    RawMatch_Lambda_720::<T>::call(__args, __args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_12063<T: Copy>(
    __args: *mut RawMatch_Lambda_726<T>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
    __args_4: integral_constant<i32>,
) -> tuple_i16_i32_u32 {
    RawMatch_Lambda_726::<T>::call(__args, __args_2, __args_3, __args_4)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_88_aaae5<T: Copy>(
    __args: *mut RawMatch_Lambda_736<T>,
    __args_2: integral_constant<i32>,
) -> __Cr_tuple_39ed7<i16> {
    RawMatch_Lambda_736::<T>::call(__args, __args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_a30eb<T: Copy>(
    __args: *mut RawMatch_Lambda_743<T>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
) -> tuple_u32_u32 {
    RawMatch_Lambda_743::<T>::call(__args, __args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_588f7<T: Copy>(
    __args: *mut RawMatch_Lambda_751<T>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
) -> tuple_u16_u32 {
    RawMatch_Lambda_751::<T>::call(__args, __args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_b4513<T: Copy>(
    __args: *mut RawMatch_Lambda_759<T>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
) -> tuple_u32_u32 {
    RawMatch_Lambda_759::<T>::call(__args, __args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_89f21<T: Copy>(
    __args: *mut RawMatch_Lambda_767<T>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
) -> tuple_u16_u32 {
    RawMatch_Lambda_767::<T>::call(__args, __args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_61073<T: Copy>(
    __args: *mut RawMatch_Lambda_775<T>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
    __args_4: integral_constant<i32>,
) -> tuple_u32_u32_u32 {
    RawMatch_Lambda_775::<T>::call(__args, __args_2, __args_3, __args_4)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_4294f<T: Copy>(
    __args: *mut RawMatch_Lambda_783<T>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
    __args_4: integral_constant<i32>,
) -> tuple_u16_u32_u32 {
    RawMatch_Lambda_783::<T>::call(__args, __args_2, __args_3, __args_4)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_59b7d<T: Copy>(
    __args: *mut RawMatch_Lambda_791<T>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
    __args_4: integral_constant<i32>,
) -> tuple_u32_u32_u32 {
    RawMatch_Lambda_791::<T>::call(__args, __args_2, __args_3, __args_4)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_2eff3<T: Copy>(
    __args: *mut RawMatch_Lambda_799<T>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
    __args_4: integral_constant<i32>,
) -> tuple_u16_u32_u32 {
    RawMatch_Lambda_799::<T>::call(__args, __args_2, __args_3, __args_4)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_8f9d9<T: Copy>(
    __args: *mut RawMatch_Lambda_807<T>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
    __args_4: integral_constant<i32>,
    __args_5: integral_constant<i32>,
) -> tuple_u16_u16_u16_u32 {
    RawMatch_Lambda_807::<T>::call(__args, __args_2, __args_3, __args_4, __args_5)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_d111f<T: Copy>(
    __args: *mut RawMatch_Lambda_816<T>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
    __args_4: integral_constant<i32>,
) -> tuple_u16_u16_u32 {
    RawMatch_Lambda_816::<T>::call(__args, __args_2, __args_3, __args_4)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_62fb9<T: Copy>(
    __args: *mut RawMatch_Lambda_824<T>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
    __args_4: integral_constant<i32>,
) -> tuple_u16_u16_u32 {
    RawMatch_Lambda_824::<T>::call(__args, __args_2, __args_3, __args_4)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_47c19<T: Copy>(
    __args: *mut RawMatch_Lambda_832<T>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
) -> tuple_u32_const_u8_ptr {
    RawMatch_Lambda_832::<T>::call(__args, __args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_6d5b5<T: Copy>(
    __args: *mut RawMatch_Lambda_840<T>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
) -> tuple_u16_u32 {
    RawMatch_Lambda_840::<T>::call(__args, __args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_6076b<T: Copy>(
    __args: *mut RawMatch_Lambda_848<T>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
) -> tuple_u16_u32 {
    RawMatch_Lambda_848::<T>::call(__args, __args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_ddb9f<T: Copy>(
    __args: *mut RawMatch_Lambda_856<T>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
    __args_4: integral_constant<i32>,
) -> tuple_u16_i32_u32 {
    RawMatch_Lambda_856::<T>::call(__args, __args_2, __args_3, __args_4)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_99065<T: Copy>(
    __args: *mut RawMatch_Lambda_864<T>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
    __args_4: integral_constant<i32>,
) -> tuple_u16_i32_u32 {
    RawMatch_Lambda_864::<T>::call(__args, __args_2, __args_3, __args_4)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_a5ecb<T: Copy>(
    __args: *mut RawMatch_Lambda_872<T>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
) -> tuple_u16_u32 {
    RawMatch_Lambda_872::<T>::call(__args, __args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_f77a9<T: Copy>(
    __args: *mut RawMatch_Lambda_880<T>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
) -> tuple_u16_u32 {
    RawMatch_Lambda_880::<T>::call(__args, __args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_f9ff9<T: Copy>(
    __args: *mut RawMatch_Lambda_894<T>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
) -> tuple_u16_u32 {
    RawMatch_Lambda_894::<T>::call(__args, __args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_40937<T: Copy>(
    __args: *mut RawMatch_Lambda_908<T>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
) -> tuple_u16_u32 {
    RawMatch_Lambda_908::<T>::call(__args, __args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_087eb<T: Copy>(
    __args: *mut RawMatch_Lambda_922<T>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
) -> tuple_u16_u32 {
    RawMatch_Lambda_922::<T>::call(__args, __args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_b46d5<T: Copy>(
    __args: *mut RawMatch_Lambda_937<T>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
) -> tuple_u16_u32 {
    RawMatch_Lambda_937::<T>::call(__args, __args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_3f819<T: Copy>(
    __args: *mut RawMatch_Lambda_952<T>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
) -> tuple_u16_u32 {
    RawMatch_Lambda_952::<T>::call(__args, __args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_81707<T: Copy>(
    __args: *mut RawMatch_Lambda_967<T>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
) -> tuple_i16_u32 {
    RawMatch_Lambda_967::<T>::call(__args, __args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_794dd<T: Copy>(
    __args: *mut RawMatch_Lambda_975<T>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
) -> tuple_i16_u32 {
    RawMatch_Lambda_975::<T>::call(__args, __args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_88_0bab5<T: Copy>(
    __args: *mut RawMatch_Lambda_983<T>,
    __args_2: integral_constant<i32>,
) -> __Cr_tuple_39ed7<i16> {
    RawMatch_Lambda_983::<T>::call(__args, __args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_integral_constant_Operand_0_ref_inte_88169<T: Copy>(
    __args: *mut RawMatch_Lambda_991<T>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
) -> tuple_i16_u32 {
    RawMatch_Lambda_991::<T>::call(__args, __args_2, __args_3)
}

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn __invoke_Lambda_ref_ExternMacro_ptr_ref_ExternMacro_ptr_(
    __args: *mut NameOverloads_Lambda_1474,
    __args_2: *const ExternMacro,
    __args_3: *const ExternMacro,
) -> bool {
    NameOverloads_Lambda_1474::call(__args, __args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_Lambda_ref_pair_u32_u32_ref_pair_u32_i32_ref_88<T: Copy, const N: u32>(
    __args: *mut WasmDecoder_ctor_Lambda<T, N>,
    __args_2: pair<u32, u32>,
    __args_3: pair<u32, i32>,
) -> bool {
    WasmDecoder_ctor_Lambda::<T, N>::call(__args, __args_2, pair::<u32, u32>::__Cr_new_T_177_cd3c3(__args_3))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_Lambda_ref_CatchCase_ref_88<T: Copy, U: Copy>(
    __args: *mut WasmFullDecoder_HasCatchAll_Lambda<T, U>,
    __args_2: *mut CatchCase,
) -> bool {
    WasmFullDecoder_HasCatchAll_Lambda::<T, U>::call(__args, __args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_Lambda_ref_WasmExport_ref_WasmExport_ref_88(
    __args: *mut ModuleDecoderImpl_DecodeExportSection_Lambda,
    __args_2: WasmExport,
    __args_3: WasmExport,
) -> bool {
    ModuleDecoderImpl_DecodeExportSection_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_string_view_Cord_ref_Lambda_ref_string_view_ref_Cord_ref_88_bebc2(
    __args: *mut StatusRep_ToString_Lambda,
    __args_2: basic_string_view<i8, char_traits_i8>,
    __args_3: *const Cord,
) {
    StatusRep_ToString_Lambda::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_string_view_Cord_ref_Lambda_ref_string_view_ref_Cord_ref_88_6fb06(
    __args: *mut StatusBuilder_SetCode_Lambda,
    __args_2: basic_string_view<i8, char_traits_i8>,
    __args_3: *const Cord,
) {
    StatusBuilder_SetCode_Lambda::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda(__args: *mut BadStatusOrAccess_InitWhat_Lambda) {
    BadStatusOrAccess_InitWhat_Lambda::call(__args);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_Lambda_ref_InGrammarImpl_PatternNode_ref_Domain<T: Copy, U: Copy>(
    ret: *mut tuple_ASTNode_CopyableAny_CopyableAny,
    __args: *mut internal_AggregateOfImpl_Init_Lambda_67_36627<
        __Cr_tuple_5e5fd<string, Flags<i32, i32>, __Cr_vector_a38e9<T, allocator<T>>, U>,
        0,
        InGrammarImpl_PatternNode,
        Domain_Flags,
        Domain<__Cr_vector_a38e9<T, allocator<T>>>,
    >,
    __args_2: *mut InGrammarImpl_PatternNode,
    __args_3: *mut Domain_Flags,
    __args_4: *mut Domain<__Cr_vector_a38e9<T, allocator<T>>>,
) {
    internal_AggregateOfImpl_Init_Lambda_67_36627::<
        __Cr_tuple_5e5fd<string, Flags<i32, i32>, __Cr_vector_a38e9<T, allocator<T>>, U>,
        0,
        InGrammarImpl_PatternNode,
        Domain_Flags,
        Domain<__Cr_vector_a38e9<T, allocator<T>>>,
    >::call(ret, __args, __args_2, __args_3, __args_4);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_T_88_19dff<T: Copy>(
    __args: *mut ASTNode_NodeCount_Lambda,
    __args_2: T,
) -> usize {
    ASTNode_NodeCount_Lambda::call::<T>(__args, __args_2)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_Lambda_ref_InRangeImpl_i8_ref_88<T: Copy>(
    __args: *mut internal_MapImpl_Init_Lambda_57_9959f<ArbitraryBytes_Lambda<T>, InRangeImpl<i8>>,
    __args_2: *mut InRangeImpl<i8>,
) -> __Cr_tuple_39ed7<i8> {
    internal_MapImpl_Init_Lambda_57_9959f::<ArbitraryBytes_Lambda<T>, InRangeImpl<i8>>::call(__args, __args_2)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_Lambda_ref_OneOfImpl_InRangeImpl_i8_ElementOfIm<T: Copy>(
    __args: *mut internal_MapImpl_Init_Lambda_57_9959f<
        ArbitraryBytes_Lambda<T>,
        OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
    >,
    __args_2: *mut OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
) -> __Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType> {
    internal_MapImpl_Init_Lambda_57_9959f::<ArbitraryBytes_Lambda<T>, OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8>::call_OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8_ref(__args, __args_2)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_Lambda_ref_T_T_i32_ref_bool_ref_88<T: Copy, U: Copy, V: Copy>(
    __args: *mut FixtureDriver_Test_Lambda_267<SimdCrossCompilerDeterminismTest, __Cr_tuple_78ba7<T, U, i32, bool, V>>,
    __args_2: *mut T,
    __args_3: *mut U,
    __args_4: *mut i32,
    __args_5: *mut bool,
) {
    FixtureDriver_Test_Lambda_267::<SimdCrossCompilerDeterminismTest, __Cr_tuple_78ba7<T, U, i32, bool, V>>::call_T(
        __args, __args_2, __args_3, __args_4, __args_5,
    );
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_Lambda_ref_string_ref_Flags_ref_T_88<T: Copy, U: Copy, V: Copy>(
    __args: *mut FixtureDriver_Test_Lambda_267<
        T,
        __Cr_tuple_5e5fd<string, Flags<i32, i32>, __Cr_vector_a38e9<U, allocator<U>>, V>,
    >,
    __args_2: *mut string,
    __args_3: *mut Flags<i32, i32>,
    __args_4: *mut __Cr_vector_a38e9<U, allocator<U>>,
) {
    FixtureDriver_Test_Lambda_267::<T, __Cr_tuple_5e5fd<string, Flags<i32, i32>, __Cr_vector_a38e9<U, allocator<U>>, V>>::call_string_ref(__args, __args_2, __args_3, __args_4);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_T_88_30591<T: Copy, U: Copy>(
    __args: *mut FixtureDriver_Test_Lambda_267<T, __Cr_tuple_39ed7<U>>,
    __args_2: *mut U,
) {
    FixtureDriver_Test_Lambda_267::<T, __Cr_tuple_39ed7<U>>::call(__args, __args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_FormatRawSink_ref_usize_ref_string_v_2ae1d<
    T: Copy,
    const N: i32,
    U: Copy,
    V: Copy,
>(
    __args: *mut internal_AggregatePrinter_PrintCorpusValue_Lambda_324_c13d1<
        internal_AggregateOfImpl_5d043<T, N, U, V>,
        U,
    >,
    __args_2: FormatRawSink,
    __args_3: usize,
    __args_4: basic_string_view<i8, char_traits_i8>,
) {
    internal_AggregatePrinter_PrintCorpusValue_Lambda_324_c13d1::<internal_AggregateOfImpl_5d043<T, N, U, V>, U>::call(
        __args, __args_2, __args_3, __args_4,
    );
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_FormatRawSink_ref_usize_ref_string_v_47f35<
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
>(
    __args: *mut internal_AggregatePrinter_PrintCorpusValue_Lambda_324_4b23f<
        internal_AggregateOfImpl_59aa1<T, 0, U, V, W, X, Y, Z>,
        U,
        V,
        W,
        X,
    >,
    __args_2: FormatRawSink,
    __args_3: usize,
    __args_4: basic_string_view<i8, char_traits_i8>,
) {
    internal_AggregatePrinter_PrintCorpusValue_Lambda_324_4b23f::<
        internal_AggregateOfImpl_59aa1<T, 0, U, V, W, X, Y, Z>,
        U,
        V,
        W,
        X,
    >::call(__args, __args_2, __args_3, __args_4);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_FormatRawSink_ref_usize_ref_string_v_7fa6f<
    T: Copy,
    const N: i32,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
>(
    __args: *mut internal_AggregatePrinter_PrintCorpusValue_Lambda_324_98d15<
        internal_AggregateOfImpl_090a7<T, N, U, V, W, X, Y, Z>,
        U,
        V,
    >,
    __args_2: FormatRawSink,
    __args_3: usize,
    __args_4: basic_string_view<i8, char_traits_i8>,
) {
    internal_AggregatePrinter_PrintCorpusValue_Lambda_324_98d15::<
        internal_AggregateOfImpl_090a7<T, N, U, V, W, X, Y, Z>,
        U,
        V,
    >::call(__args, __args_2, __args_3, __args_4);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_FormatRawSink_ref_usize_ref_string_v_e7bc7<
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    T2_2: Copy,
>(
    __args: *mut internal_AggregatePrinter_PrintCorpusValue_Lambda_324_8de3b<
        internal_AggregateOfImpl_3fc51<T, 0, U, V, W, X, Y, Z, T2, T2_2>,
        U,
        V,
        W,
    >,
    __args_2: FormatRawSink,
    __args_3: usize,
    __args_4: basic_string_view<i8, char_traits_i8>,
) {
    internal_AggregatePrinter_PrintCorpusValue_Lambda_324_8de3b::<
        internal_AggregateOfImpl_3fc51<T, 0, U, V, W, X, Y, Z, T2, T2_2>,
        U,
        V,
        W,
    >::call(__args, __args_2, __args_3, __args_4);
}

#[cfg(feature = "testing")]
#[inline]
pub unsafe fn __invoke_Lambda_ref_TestInfo_ptr_ref_TestInfo_ptr_ref_88(
    __args: *mut TestSuite_Run_Lambda,
    __args_2: *mut TestInfo,
    __args_3: *mut TestInfo,
) -> bool {
    TestSuite_Run_Lambda::call(__args, __args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_T_span_const_u8_ref_88_2b78b<T: Copy>(
    __args: *mut FindByFirst_Lambda_34<T>,
    __args_2: *const pair<__Cr_span_af3c9<u8, *const u8>, T>,
    __args_3: __Cr_span_af3c9<u8, *const u8>,
) -> bool {
    FindByFirst_Lambda_34::<T>::call(__args, __args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_T_span_const_u8_ref_88_d7d37<T: Copy>(
    __args: *mut FindByFirst_Lambda_50<T>,
    __args_2: *const pair<__Cr_span_af3c9<u8, *const u8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
    __args_3: __Cr_span_af3c9<u8, *const u8>,
) -> bool {
    FindByFirst_Lambda_50::<T>::call(__args, __args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u8_ref_88_c59c3<T: Copy>(
    __args: *mut JSONEncoder_HandleString8_Lambda<T>,
    __args_2: u8,
) -> bool {
    JSONEncoder_HandleString8_Lambda::<T>::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_i8_ref_Lambda_ref_i8_ref_88_35787(
    __args: *mut __all_of_b2a9_Lambda,
    __args_2: i8,
) -> bool {
    __all_of_b2a9_Lambda::__Cr_call_i8_ref_const_8425f(__args, __args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u8_ref_88_11991<T: Copy>(
    __args: *mut __all_of_Lambda<__wrap_iter<*const u8>, JSONEncoder_HandleString8_Lambda<T>>,
    __args_2: u8,
) -> bool {
    __all_of_Lambda::<__wrap_iter<*const u8>, JSONEncoder_HandleString8_Lambda<T>>::__Cr_call_u8_ref_const_0dfd1(
        __args, __args_2,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_OpIndex_ref_88_f2583<T: Copy>(
    __args: *mut __all_of_Lambda<*const OpIndex, MachineOptimizationReducer_TryMatchHeapObject_Lambda<T>>,
    __args_2: OpIndex,
) -> bool {
    __all_of_Lambda::<*const OpIndex, MachineOptimizationReducer_TryMatchHeapObject_Lambda<T>>::__Cr_call_OpIndex_ref_const_85dc3(__args, __args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_MapRef_ref_88_f2563<T: Copy>(
    __args: *mut __all_of_Lambda<
        ZoneCompactSet_MapRef_const_iterator,
        MaglevReducer_TryReduceMapIteratorCreation_Lambda<T>,
    >,
    __args_2: MapRef,
) -> bool {
    __all_of_Lambda::<ZoneCompactSet_MapRef_const_iterator, MaglevReducer_TryReduceMapIteratorCreation_Lambda<T>>::__Cr_call_MapRef_ref_const_f6a85(__args, __args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_MapRef_ref_88_bc237<T: Copy>(
    __args: *mut __all_of_Lambda<ZoneCompactSet_MapRef_const_iterator, MaglevReducer_TryFoldTestUndetectable_Lambda<T>>,
    __args_2: MapRef,
) -> bool {
    __all_of_Lambda::<ZoneCompactSet_MapRef_const_iterator, MaglevReducer_TryFoldTestUndetectable_Lambda<T>>::__Cr_call_MapRef_ref_const_71ad7(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_T_88_b35d5(
    __args: *mut __find_generic_Lambda<*const u16, u16>,
    __args_2: u16,
) -> bool {
    __find_generic_Lambda::<*const u16, u16>::__Cr_call_T_const_55_4f299(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_T_88_e35e3<_Args1: Copy, T: Copy>(
    __args: *mut __find_generic_Lambda<_Args1, *const T>,
    __args_2: *const T,
) -> bool {
    __find_generic_Lambda::<_Args1, *const T>::__Cr_call_T_const_55_d7eff(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_string_view_ref_88<_Args1: Copy>(
    __args: *mut __find_generic_Lambda<_Args1, basic_string_view<i8, char_traits_i8>>,
    __args_2: basic_string_view<i8, char_traits_i8>,
) -> bool {
    __find_generic_Lambda::<_Args1, basic_string_view<i8, char_traits_i8>>::call_string_view_ref_const_55(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_usize_ref_88<_Args1: Copy>(
    __args: *mut __find_generic_Lambda<_Args1, usize>,
    __args_2: usize,
) -> bool {
    __find_generic_Lambda::<_Args1, usize>::call_usize_ref(__args, __args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_MapRef_ref_88_96cff<T: Copy>(
    __args: *mut __find_generic_Lambda<T, MapRef>,
    __args_2: MapRef,
) -> bool {
    __find_generic_Lambda::<T, MapRef>::call_MapRef_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_T_88_e2c8b<_Args1: Copy, T: Copy>(
    __args: *mut __find_generic_Lambda<_Args1, *mut T>,
    __args_2: *mut T,
) -> bool {
    __find_generic_Lambda::<_Args1, *mut T>::__Cr_call_T_const_55_e8459(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_T_88_b5213<T: Copy, U: Copy>(
    __args: *mut __find_generic_Lambda<*mut *mut T, *mut U>,
    __args_2: *mut T,
) -> bool {
    __find_generic_Lambda::<*mut *mut T, *mut U>::__Cr_call_T_const_55_39be7(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_T_88_fbbbf<_Args1: Copy, T: Copy>(
    __args: *mut __find_generic_Lambda<_Args1, *const T>,
    __args_2: *mut T,
) -> bool {
    __find_generic_Lambda::<_Args1, *const T>::__Cr_call_T_const_55_895ef(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_pair_fn_void_ptr_ref_88<T: Copy>(
    __args: *mut __find_generic_Lambda<*mut pair<Option<T>, *mut rt::c_void>, pair<Option<T>, *mut rt::c_void>>,
    __args_2: pair<Option<T>, *mut rt::c_void>,
) -> bool {
    __find_generic_Lambda::<*mut pair<Option<T>, *mut rt::c_void>, pair<Option<T>, *mut rt::c_void>>::call_pair_fn_void_ptr_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_string_ref_88<const N: usize>(
    __args: *mut __find_generic_Lambda<*mut string, [i8; N]>,
    __args_2: *mut string,
) -> bool {
    __find_generic_Lambda::<*mut string, [i8; N]>::call_string_ref_const_55(__args, __args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_T_88_6bd59<T: Copy>(
    __args: *mut __find_generic_Lambda<*mut Global<T>, Local<T>>,
    __args_2: *mut Global<T>,
) -> bool {
    __find_generic_Lambda::<*mut Global<T>, Local<T>>::__Cr_call_T_const_55_2cb4b(__args, __args_2)
}

#[cfg(feature = "tests")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_T_88_8c655<T: Copy>(
    __args: *mut __substitute_arg_id_format_context_Lambda,
    __args_2: T,
) -> u32 {
    __substitute_arg_id_format_context_Lambda::call::<T>(__args, __args_2)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_T_88_b0a05<T: Copy, const N: usize>(
    __args: *mut __dtor___destroy_Lambda<T>,
    __args_2: *mut __alt<N, CopyableAny>,
) {
    __dtor___destroy_Lambda::<T>::__variant_detail_call_T_const_797_cd2d3::<N>(__args, __args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_T_88_b054f<const N: usize>(
    __args: *mut __dtor_7f1e___destroy_Lambda,
    __args_2: *mut __alt<N, tuple_7018>,
) {
    __dtor_7f1e___destroy_Lambda::__variant_detail_call_T_const_797_6b2cb::<N>(__args, __args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_T_88_ebe9f<T: Copy, const N: usize, U: Copy>(
    __args: *mut __dtor___destroy_Lambda<
        __variant_detail___traits_3951b<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
        >,
    >,
    __args_2: *mut __alt<N, __Cr_list_f801f<__Cr_tuple_39ed7<U>, allocator<__Cr_tuple_39ed7<U>>>>,
) {
    __dtor___destroy_Lambda::<
        __variant_detail___traits_3951b<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
        >,
    >::__variant_detail_call_T_const_797_5ba95::<N, U>(__args, __args_2);
}

#[cfg(feature = "testing")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_T_88_500c7<T: Copy, const N: usize>(
    __args: *mut __dtor___destroy_Lambda<T>,
    __args_2: *mut __alt<N, string>,
) {
    __dtor___destroy_Lambda::<T>::__variant_detail_call_T_const_797_b96f9::<N>(__args, __args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_T_88_fd9f5<T: Copy, const N: usize, U: Copy>(
    __args: *mut __dtor___destroy_Lambda<T>,
    __args_2: *mut __alt<N, __Cr_vector_a38e9<U, allocator<U>>>,
) {
    __dtor___destroy_Lambda::<T>::__variant_detail_call_T_const_797_b0fe5::<N, U>(__args, __args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_Lambda_ref___alt_0_ElementOfImplCorpusType_ref_<T: Copy, U: Copy>(
    __args: *mut __ctor___generic_construct_Lambda<
        __variant_detail___traits_3951b<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
        >,
        U,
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
    __args_2: __alt<0, ElementOfImplCorpusType>,
) {
    __ctor___generic_construct_Lambda::<
        __variant_detail___traits_3951b<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
        >,
        U,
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
    >::call___alt_0_ElementOfImplCorpusType_ref(__args, __args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref___alt_0_monostate_ref_88_c21c5<T: Copy>(
    __args: *mut __ctor___generic_construct_Lambda<__traits_monostate_25bd, T, __base_1_monostate_dce1>,
    __args_2: __alt<0, monostate>,
) {
    __ctor___generic_construct_Lambda::<__traits_monostate_25bd, T, __base_1_monostate_dce1>::__variant_detail_call___alt_0_monostate_ref_const_834_c0c5f(__args, __args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref___alt_0_monostate_ref_88_c8fb7<T: Copy>(
    __args: *mut __ctor___generic_construct_Lambda<__traits_monostate_usize_26d2, T, __base_1_monostate_a896>,
    __args_2: __alt<0, monostate>,
) {
    __ctor___generic_construct_Lambda::<__traits_monostate_usize_26d2, T, __base_1_monostate_a896>::__variant_detail_call___alt_0_monostate_ref_const_834_c8161(__args, __args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref___alt_1_82e1_ref_88_6d07b<T: Copy>(
    __args: *mut __ctor___generic_construct_Lambda<
        __variant_detail___traits_3951b<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
        >,
        *const __variant_detail___copy_constructor_f4995<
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
    __args_2: *const __alt<1, list_ff33>,
) {
    __ctor___generic_construct_Lambda::<
        __variant_detail___traits_3951b<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
        >,
        *const __variant_detail___copy_constructor_f4995<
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
    >::__variant_detail_call___alt_1_82e1_ref_const_834_11817(__args, __args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_Lambda_ref___alt_1_usize_ref_88<T: Copy>(
    __args: *mut __ctor___generic_construct_Lambda<__traits_monostate_usize_26d2, T, __base_1_monostate_a896>,
    __args_2: __alt<1, usize>,
) {
    __ctor___generic_construct_Lambda::<__traits_monostate_usize_26d2, T, __base_1_monostate_a896>::call___alt_1_usize_ref(__args, __args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_Lambda_ref___alt_2_f64_ref_88<T: Copy>(
    __args: *mut __ctor___generic_construct_Lambda<__traits_monostate_usize_26d2, T, __base_1_monostate_a896>,
    __args_2: __alt<2, f64>,
) {
    __ctor___generic_construct_Lambda::<__traits_monostate_usize_26d2, T, __base_1_monostate_a896>::call___alt_2_f64_ref(__args, __args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref___alt_2_list_tuple_i8_ref_88_b85b9<T: Copy>(
    __args: *mut __ctor___generic_construct_Lambda<
        __variant_detail___traits_3951b<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
        >,
        *const __variant_detail___copy_constructor_f4995<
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
    __args_2: *const __alt<2, list_tuple_i8>,
) {
    __ctor___generic_construct_Lambda::<
        __variant_detail___traits_3951b<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
        >,
        *const __variant_detail___copy_constructor_f4995<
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
    >::__variant_detail_call___alt_2_list_tuple_i8_ref_const_834_3089f(__args, __args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_T_88_88903<T: Copy>(
    __args: *mut __ctor___generic_construct_Lambda<
        __variant_detail___traits_3951b<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
        >,
        *const __variant_detail___copy_constructor_f4995<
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
    __args_2: *const __alt<3, __Cr_vector_a38e9<T, allocator<T>>>,
) where
    vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
{
    __ctor___generic_construct_Lambda::<
        __variant_detail___traits_3951b<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
        >,
        *const __variant_detail___copy_constructor_f4995<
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
    >::__variant_detail_call_T_const_834_88033(__args, __args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref___alt_1_82e1_ref_88_11227<T: Copy>(
    __args: *mut __ctor___generic_construct_Lambda<
        __variant_detail___traits_3951b<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
        >,
        __variant_detail___move_constructor_0d429<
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
    __args_2: *mut __alt<1, list_ff33>,
) {
    __ctor___generic_construct_Lambda::<
        __variant_detail___traits_3951b<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
        >,
        __variant_detail___move_constructor_0d429<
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
    >::__variant_detail_call___alt_1_82e1_ref_const_834_d3b5f(__args, __args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref___alt_2_list_tuple_i8_ref_88_9992b<T: Copy>(
    __args: *mut __ctor___generic_construct_Lambda<
        __variant_detail___traits_3951b<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
        >,
        __variant_detail___move_constructor_0d429<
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
    __args_2: *mut __alt<2, list_tuple_i8>,
) {
    __ctor___generic_construct_Lambda::<
        __variant_detail___traits_3951b<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
        >,
        __variant_detail___move_constructor_0d429<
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
    >::__variant_detail_call___alt_2_list_tuple_i8_ref_const_834_c9b4d(__args, __args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_T_88_f43e9<T: Copy>(
    __args: *mut __ctor___generic_construct_Lambda<
        __variant_detail___traits_3951b<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
        >,
        __variant_detail___move_constructor_0d429<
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
    __args_2: *mut __alt<3, __Cr_vector_a38e9<T, allocator<T>>>,
) {
    __ctor___generic_construct_Lambda::<
        __variant_detail___traits_3951b<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
        >,
        __variant_detail___move_constructor_0d429<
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
    >::__variant_detail_call_T_const_834_7633b(__args, __args_2);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_T_usize_ref_88_0e48f<T: Copy>(
    __args: *mut HashKey<HashEq_Hash<*const T>, *const T, true, 0, *const T>,
    __args_2: usize,
) -> usize {
    HashKey::<HashEq_Hash<*const T>, *const T, true, 0, *const T>::container_internal_call_usize_const_0187f(
        __args, __args_2,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_T_usize_ref_88_1a151<T: Copy, U: Copy>(
    __args: *mut HashKey<HashEq_Hash<T>, *mut U, true, 0, *mut U>,
    __args_2: usize,
) -> usize {
    HashKey::<HashEq_Hash<T>, *mut U, true, 0, *mut U>::container_internal_call_usize_const_0d767(__args, __args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_T_usize_ref_88_520a1<T: Copy, U: Copy>(
    __args: *mut HashKey<HashEq_Hash<*mut T>, *mut U, true, 0, *mut U>,
    __args_2: usize,
) -> usize {
    HashKey::<HashEq_Hash<*mut T>, *mut U, true, 0, *mut U>::container_internal_call_usize_const_e73c3(__args, __args_2)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___invoke_T_usize_ref_88_99105<T: Copy>(
    __args: *mut HashKey<
        Hash<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        true,
        0,
        *const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    >,
    __args_2: usize,
) -> usize {
    HashKey::<
        Hash<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
        DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
        true,
        0,
        *const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    >::container_internal_call_usize_const_67cb5(__args, __args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_T_usize_ref_88_4b34d<T: Copy>(
    __args: *mut HashKey<Hash<V<T>>, V<T>, true, 0, V<T>>,
    __args_2: usize,
) -> usize {
    HashKey::<Hash<V<T>>, V<T>, true, 0, V<T>>::container_internal_call_usize_const_8c05b(__args, __args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_T_usize_ref_88_605ed<T: Copy>(
    __args: *mut HashKey<
        Object_Hasher,
        internal_Tagged_c3d49<T, Tagged_HeapObject>,
        false,
        8,
        internal_Tagged_c3d49<T, Tagged_HeapObject>,
    >,
    __args_2: usize,
) -> usize {
    HashKey::<
        Object_Hasher,
        internal_Tagged_c3d49<T, Tagged_HeapObject>,
        false,
        8,
        internal_Tagged_c3d49<T, Tagged_HeapObject>,
    >::container_internal_call_usize_const_51e7b(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_fn_ref_T_T_88_e6805<T: Copy, U: Copy, V: Copy>(
    __args: Option<unsafe fn(T, U) -> V>,
    __args_2: T,
    __args_3: U,
) -> V {
    rt::known(__args)(__args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_fn_ref_T_88_92789<T: Copy>(__args: Option<unsafe fn(T) -> bool>, __args_2: T) -> bool {
    rt::known(__args)(__args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_88_0a249<T: Copy>(
    __args: *const FactoryBase_NewJSDispatchHandle_Lambda<T>,
) -> bool {
    FactoryBase_NewJSDispatchHandle_Lambda::<T>::call(__args)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_BranchBuilder_ref_88_ad021<const N: u8>(
    __args: *const MaglevGraphBuilder_BuildVirtualArgumentsObject_Lambda_14129<N>,
    __args_2: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    MaglevGraphBuilder_BuildVirtualArgumentsObject_Lambda_14129::<N>::call(__args, __args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_88_f397f<const N: u8>(
    __args: *const MaglevGraphBuilder_BuildVirtualArgumentsObject_Lambda_14134<N>,
) -> *mut SmiConstant {
    MaglevGraphBuilder_BuildVirtualArgumentsObject_Lambda_14134::<N>::call(__args)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_88_bf6bf<const N: u8>(
    __args: *const MaglevGraphBuilder_BuildVirtualArgumentsObject_Lambda_14135<N>,
) -> *mut ValueNode {
    MaglevGraphBuilder_BuildVirtualArgumentsObject_Lambda_14135::<N>::call(__args)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_88_10663<T: Copy>(
    __args: *const MaglevGraphBuilder_TryBuildNamedAccess_Lambda<*mut T>,
) -> ReduceResult {
    MaglevGraphBuilder_TryBuildNamedAccess_Lambda::<*mut T>::call(__args)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_BranchBuilder_ref_88_4f4d3<T: Copy>(
    __args: *const MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_6385<*mut T>,
    __args_2: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_6385::<*mut T>::call(__args, __args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_88_ca701<T: Copy>(
    __args: *const MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_6389<*mut T>,
) -> ReduceResult {
    MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_6389::<*mut T>::call(__args)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_88_a9de5<T: Copy>(
    __args: *const MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_6390<*mut T>,
) -> ReduceResult {
    MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_6390::<*mut T>::call(__args)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_88_0827f<T: Copy>(
    __args: *const maglev_MaglevReducer_TryWithArrayIterationArgs_Lambda_call_Lambda_1122_81c59<
        MaglevGraphBuilder,
        T,
        Subgraph_MaglevGraphBuilder,
    >,
) -> ReduceResult {
    maglev_MaglevReducer_TryWithArrayIterationArgs_Lambda_call_Lambda_1122_81c59::<
        MaglevGraphBuilder,
        T,
        Subgraph_MaglevGraphBuilder,
    >::maglev_call_const_d2919(__args)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_88_f2fcf<T: Copy, U: Copy>(
    __args: *const maglev_MaglevReducer_TryWithArrayIterationArgs_Lambda_call_Lambda_1122_1e931<T, U>,
) -> ReduceResult {
    maglev_MaglevReducer_TryWithArrayIterationArgs_Lambda_call_Lambda_1122_1e931::<T, U>::call(__args)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_88_f9ebd<T: Copy>(
    __args: *const maglev_MaglevReducer_TryWithArrayIterationArgs_Lambda_call_Lambda_1122_81c59<
        MaglevGraphOptimizer,
        T,
        Subgraph_MaglevGraphOptimizer,
    >,
) -> ReduceResult {
    maglev_MaglevReducer_TryWithArrayIterationArgs_Lambda_call_Lambda_1122_81c59::<
        MaglevGraphOptimizer,
        T,
        Subgraph_MaglevGraphOptimizer,
    >::maglev_call_const_0e03f(__args)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_88_25ec7<T: Copy>(
    __args: *const maglev_MaglevReducer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1310_f7d59<T>,
) -> ReduceResult {
    maglev_MaglevReducer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1310_f7d59::<T>::call(__args)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_88_35347<T: Copy, U: Copy>(
    __args: *const MaglevReducer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_call_Lambda_1379<T, U>,
) -> ReduceResult {
    MaglevReducer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_call_Lambda_1379::<T, U>::call(__args)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_88_0e3fb<T: Copy, U: Copy>(
    __args: *const MaglevReducer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1383<T, U>,
) -> ReduceResult {
    MaglevReducer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1383::<T, U>::call(__args)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_88_025c9<T: Copy>(
    __args: *const maglev_MaglevReducer_BuildInt32Max_Lambda_4503_390b3<T>,
) -> ReduceResult {
    maglev_MaglevReducer_BuildInt32Max_Lambda_4503_390b3::<T>::call(__args)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_88_03437<T: Copy>(
    __args: *const maglev_MaglevReducer_BuildInt32Max_Lambda_4503_18665<T>,
) -> ReduceResult {
    maglev_MaglevReducer_BuildInt32Max_Lambda_4503_18665::<T>::call(__args)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_88_93bcb<T: Copy>(
    __args: *const maglev_MaglevReducer_BuildInt32Min_Lambda_4517_0371d<T>,
) -> ReduceResult {
    maglev_MaglevReducer_BuildInt32Min_Lambda_4517_0371d::<T>::call(__args)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_88_4e38b<T: Copy>(
    __args: *const maglev_MaglevReducer_BuildInt32Min_Lambda_4517_ce95b<T>,
) -> ReduceResult {
    maglev_MaglevReducer_BuildInt32Min_Lambda_4517_ce95b::<T>::call(__args)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_88_d5805<T: Copy, U: Copy>(
    __args: *const MaglevReducer_BuildInt32Sign_Lambda_4527<T, U>,
) -> ReduceResult {
    MaglevReducer_BuildInt32Sign_Lambda_4527::<T, U>::call(__args)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_88_6577d<T: Copy, U: Copy>(
    __args: *const MaglevReducer_BuildInt32Sign_Lambda_call_Lambda_4534<T, U>,
) -> ReduceResult {
    MaglevReducer_BuildInt32Sign_Lambda_call_Lambda_4534::<T, U>::call(__args)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_88_8bba9<T: Copy, U: Copy>(
    __args: *const MaglevReducer_BuildInt32Sign_Lambda_call_Lambda_4535<T, U>,
) -> ReduceResult {
    MaglevReducer_BuildInt32Sign_Lambda_call_Lambda_4535::<T, U>::call(__args)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_88_374a7<T: Copy, U: Copy>(
    __args: *const MaglevReducer_BuildFloat64Sign_Lambda_4546<T, U>,
) -> ReduceResult {
    MaglevReducer_BuildFloat64Sign_Lambda_4546::<T, U>::call(__args)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_88_26257<T: Copy, U: Copy>(
    __args: *const MaglevReducer_BuildFloat64Sign_Lambda_call_Lambda_4553<T, U>,
) -> ReduceResult {
    MaglevReducer_BuildFloat64Sign_Lambda_call_Lambda_4553::<T, U>::call(__args)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_88_cd22f<T: Copy>(
    __args: *const MaglevReducer_BuildFloat64Sign_Lambda_call_Lambda_4556<T>,
) -> ReduceResult {
    MaglevReducer_BuildFloat64Sign_Lambda_call_Lambda_4556::<T>::call(__args)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_88_14299<T: Copy, U: Copy>(
    __args: *const MaglevReducer_TryReduceStringPrototypeCharAt_Lambda_6768<T, U>,
) -> ReduceResult {
    MaglevReducer_TryReduceStringPrototypeCharAt_Lambda_6768::<T, U>::call(__args)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_88_bebd5<T: Copy, U: Copy>(
    __args: *const MaglevReducer_TryReduceStringPrototypeCharCodeAt_Lambda_6825<T, U>,
) -> ReduceResult {
    MaglevReducer_TryReduceStringPrototypeCharCodeAt_Lambda_6825::<T, U>::call(__args)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_88_cd305<T: Copy, U: Copy>(
    __args: *const MaglevReducer_TryReduceStringPrototypeCodePointAt_Lambda_6874<T, U>,
) -> ReduceResult {
    MaglevReducer_TryReduceStringPrototypeCodePointAt_Lambda_6874::<T, U>::call(__args)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_88_429d3<T: Copy, U: Copy>(
    __args: *const MaglevReducer_TryReduceStringPrototypeSlice_Lambda_6907<T, U>,
) -> *mut RootConstant {
    MaglevReducer_TryReduceStringPrototypeSlice_Lambda_6907::<T, U>::call(__args)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_44ed(
    __args: *const AssertHashEqConsistentImpl_Lambda,
    __args_2: *const ctrl_t,
    __args_3: *mut rt::c_void,
) {
    AssertHashEqConsistentImpl_Lambda::call(__args, __args_2, __args_3);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_ImplLogUniform_i8_ref(
    __args: *mut ImplLogUniform<i8>,
    __args_2: i8,
    __args_3: i8,
    __args_4: i8,
) -> i8 {
    ImplLogUniform::<i8>::call(__args, __args_2, __args_3, __args_4)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_ImplPoisson_i8_ref(__args: *mut ImplPoisson<i8>, __args_2: f64) -> i8 {
    ImplPoisson::<i8>::local_call_f64_06a31(__args, __args_2)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_ImplUniform_i8_ref_IntervalClosedClosedTag_ref_(
    __args: *mut ImplUniform<i8>,
    __args_2: IntervalClosedClosedTag,
    __args_3: i8,
    __args_4: i8,
) -> i8 {
    ImplUniform::<i8>::call_IntervalClosedClosedTag_i8_i8(__args, __args_2, __args_3, __args_4)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_ImplUniform_i8_ref_IntervalClosedOpenTag_ref_i8(
    __args: *mut ImplUniform<i8>,
    __args_2: IntervalClosedOpenTag,
    __args_3: i8,
    __args_4: i8,
) -> i8 {
    ImplUniform::<i8>::call_IntervalClosedOpenTag_i8_i8(__args, __args_2, __args_3, __args_4)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_ImplUniform_i8_ref_IntervalOpenClosedTag_ref_i8(
    __args: *mut ImplUniform<i8>,
    __args_2: IntervalOpenClosedTag,
    __args_3: i8,
    __args_4: i8,
) -> i8 {
    ImplUniform::<i8>::call_IntervalOpenClosedTag_i8_i8(__args, __args_2, __args_3, __args_4)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_ImplUniform_i8_ref_IntervalOpenOpenTag_ref_i8_r(
    __args: *mut ImplUniform<i8>,
    __args_2: IntervalOpenOpenTag,
    __args_3: i8,
    __args_4: i8,
) -> i8 {
    ImplUniform::<i8>::call_IntervalOpenOpenTag_i8_i8(__args, __args_2, __args_3, __args_4)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_ImplUniform_i8_ref_i8_ref_i8_ref_88(
    __args: *mut ImplUniform<i8>,
    __args_2: i8,
    __args_3: i8,
) -> i8 {
    ImplUniform::<i8>::call_i8(__args, __args_2, __args_3)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_ImplZipf_i8_ref(__args: *mut ImplZipf<i8>, __args_2: i8, __args_3: f64, __args_4: f64) -> i8 {
    ImplZipf::<i8>::call(__args, __args_2, __args_3, __args_4)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke___convert_to_bool_equal_to_ref(
    __args: __convert_to_bool<__Cr_equal_to_ba65a>,
    __args_2: u8,
    __args_3: u8,
) -> bool {
    __args.call(__args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke___equal_to_ref_i8_ref_i8_ref_88(__args: __equal_to, __args_2: i8, __args_3: i8) -> bool {
    __args.call_i8_i8(__args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke___equal_to_ref_i32_ref_i32_ref_88(__args: __equal_to, __args_2: i32, __args_3: i32) -> bool {
    __args.call_i32_i32(__args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke___equal_to_ref_T_T_88_fe419(
    __args: __equal_to,
    __args_2: pair<i32, i32>,
    __args_3: pair<i32, i32>,
) -> bool {
    __args.__Cr_call_T_T_const_26_4612f(__args_2, __args_3)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke___equal_to_ref_u8_ref_u8_ref_88(__args: __equal_to, __args_2: u8, __args_3: u8) -> bool {
    __args.call_u8_u8(__args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke___equal_to_ref_usize_ref_usize_ref_88(
    __args: __equal_to,
    __args_2: usize,
    __args_3: usize,
) -> bool {
    __args.call_usize_usize(__args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke___equal_to_ref_T_T_88_a172d<T: Copy>(
    __args: __equal_to,
    __args_2: *mut T,
    __args_3: *mut T,
) -> bool {
    __args.__Cr_call_T_T_const_26_0c271::<T>(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke___identity_ref<T: Copy>(__args: __identity, __args_2: T) -> T { __args.call::<T>(__args_2) }

#[inline]
pub unsafe fn __invoke___less_ref_i32_ref_i32_ref_88(__args: __Cr___less_9257e, __args_2: i32, __args_3: i32) -> bool {
    __args.__Cr_call_T_T_const_42_33d6d(__args_2, __args_3)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke___less_ref_pair_usize_i32_ref_pair_usize_i32_re(
    __args: __Cr___less_9257e,
    __args_2: pair<usize, i32>,
    __args_3: pair<usize, i32>,
) -> bool {
    __args.call_pair_usize_i32_pair_usize_i32(__args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke___less_ref_u32_ref_u32_ref_88(__args: __Cr___less_9257e, __args_2: u32, __args_3: u32) -> bool {
    __args.call_u32_u32(__args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke___less_ref_T_T_88_cdedf<T: Copy>(
    __args: __Cr___less_9257e,
    __args_2: *mut T,
    __args_3: *const T,
) -> bool {
    __args.__Cr_call_T_T_const_42_04827::<T>(__args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke___less_ref_T_T_88_18c77<T: Copy>(
    __args: __Cr___less_9257e,
    __args_2: *mut T,
    __args_3: *mut T,
) -> bool {
    __args.__Cr_call_T_T_const_42_b2825::<T>(__args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke___value_visitor___convert_to_bool_equal_to_ref<const N: usize>(
    __args: *mut __variant___value_visitor<__convert_to_bool<__Cr_equal_to_ba65a>>,
    __args_2: __alt<N, u8>,
    __args_3: __alt<N, u8>,
) -> bool {
    __variant___value_visitor::<__convert_to_bool<__Cr_equal_to_ba65a>>::call::<N>(__args, __args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_fn_ref_FormattedStringPart_i8_array_ref_T_Forma<
    T: Copy,
    const N: usize,
    const M: usize,
    U: Copy,
    const K: usize,
>(
    __args: Option<unsafe fn(usize, T, usize, usize, usize) -> __Cr_array_b7f31<i8, N>>,
    __args_2: impl__FormattedStringPart_53111<[i8; M]>,
    __args_3: impl__FormattedStringPart_e418b<U>,
    __args_4: impl__FormattedStringPart_53111<[i8; K]>,
    __args_5: impl__FormattedStringPart_e418b<usize>,
    __args_6: impl__FormattedStringPart_53111<[i8; 2]>,
) -> __Cr_array_b7f31<i8, N> {
    rt::known(__args)(
        rt::same_bytes(__args_2),
        rt::same_bytes(__args_3),
        rt::same_bytes(__args_4),
        rt::same_bytes(__args_5),
        rt::same_bytes(__args_6),
    )
}

#[inline]
pub unsafe fn __Cr___invoke_fn_ref_T_88_6ceed<T: Copy, const N: usize, U: Copy>(
    __args: Option<unsafe fn(T) -> __Cr_array_b7f31<i8, N>>,
    __args_2: U,
) -> __Cr_array_b7f31<i8, N> {
    rt::known(__args)(rt::same_bytes(__args_2))
}

#[inline]
pub unsafe fn __invoke<T: Copy>(__args: Option<unsafe fn() -> T>) -> T { rt::known(__args)() }

#[inline]
pub unsafe fn __Cr___invoke_fn_ref_T_T_88_d2513<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    __args: Option<unsafe fn(T, U) -> V>,
    __args_2: W,
    __args_3: X,
) -> V {
    rt::known(__args)(rt::same_bytes(__args_2), rt::same_bytes(__args_3))
}

#[inline]
pub unsafe fn __invoke_fn_ref_T_T_T_88<T: Copy, const N: usize, U: Copy, V: Copy, W: Copy>(
    __args: Option<unsafe fn(T, usize, usize) -> __Cr_array_b7f31<i8, N>>,
    __args_2: U,
    __args_3: V,
    __args_4: W,
) -> __Cr_array_b7f31<i8, N> {
    rt::known(__args)(rt::same_bytes(__args_2), rt::same_bytes(__args_3), rt::same_bytes(__args_4))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_fn_ref_FormattedStringPart_i8_array_ref_Formatt<
    T: Copy,
    const N: usize,
    const M: usize,
    const K: usize,
>(
    __args: Option<unsafe fn(usize, usize, usize, T) -> __Cr_array_b7f31<i8, N>>,
    __args_2: impl__FormattedStringPart_53111<[i8; M]>,
    __args_3: impl__FormattedStringPart_e418b<usize>,
    __args_4: impl__FormattedStringPart_53111<[i8; K]>,
    __args_5: impl__FormattedStringPart_e418b<T>,
) -> __Cr_array_b7f31<i8, N> {
    rt::known(__args)(
        rt::same_bytes(__args_2),
        rt::same_bytes(__args_3),
        rt::same_bytes(__args_4),
        rt::same_bytes(__args_5),
    )
}

#[inline]
pub unsafe fn __invoke_function_fn_ref<T: Copy>(
    ret: *mut T,
    __args: *mut __Cr_function_703b7<*mut T, *const __policy_storage>,
) {
    __Cr_function_703b7::<*mut T, *const __policy_storage>::__Cr_call_const_05d61(ret, __args);
}

#[inline]
pub unsafe fn __invoke_identity_ref<_Args1: Copy>(__args: identity, __args_2: _Args1) -> _Args1 {
    __args.call::<_Args1>(__args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_less_ref(__args: less, __args_2: i32, __args_3: i32) -> bool { __args.call(__args_2, __args_3) }

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_T_Isolate_ptr_ref_T_88<T: Copy, U: Copy, _Args2: Copy>(
    __args: *mut Action_IgnoreArgs<ReturnAction_Impl<T, U>>,
    __args_2: *mut *mut Isolate,
    __args_3: *mut _Args2,
) -> U {
    Action_IgnoreArgs::<ReturnAction_Impl<T, U>>::call::<_Args2>(__args, __args_2, __args_3)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_ActionAdaptor_ref_T_88<T: Copy, U: Copy>(
    __args: TypedExpectation_ActionAdaptor<__Cr_function_8eaa9<*mut T, U>>,
    __args_2: *mut T,
) -> U {
    __args.call_T(__args_2)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_ActionAdaptor_ref_Isolate_ptr_ref_T_88<T: Copy, U: Copy>(
    __args: TypedExpectation_ActionAdaptor<__Cr_function_3d7ed<*mut Isolate, *mut Local<T>, Maybe<U>>>,
    __args_2: *mut Isolate,
    __args_3: Local<T>,
) -> Maybe<U> {
    __args.call_Isolate_ptr_ref_T_const(__args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_LiveRangeOrdering_ref(
    __args: LiveRangeOrdering,
    __args_2: *mut LiveRange,
    __args_3: *mut LiveRange,
) -> bool {
    __args.call(__args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_T_T_T_88_1b239<T: Copy>(
    __args: *mut FirstLessThan<T>,
    __args_2: *const pair<__Cr_span_af3c9<u8, *const u8>, T>,
    __args_3: *mut pair<__Cr_span_af3c9<u8, *const u8>, T>,
) -> bool {
    FirstLessThan::<T>::call(__args, __args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_T_T_T_88_f8a93<T: Copy>(
    __args: *mut FirstLessThan<T>,
    __args_2: *mut pair<__Cr_span_af3c9<u8, *const u8>, T>,
    __args_3: *const pair<__Cr_span_af3c9<u8, *const u8>, T>,
) -> bool {
    FirstLessThan::<T>::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_fn_ref_T_88_8ddcf<T: Copy>(__args: Option<unsafe fn(*mut T)>, __args_2: *mut T) {
    rt::known(__args)(__args_2);
}

#[inline]
pub unsafe fn __invoke_fn_ref_T_T_T_T_88<T: Copy, _Args2: Copy, _Args3: Copy, _Args4: Copy>(
    __args: Option<unsafe fn(*mut T, _Args2, _Args3, _Args4)>,
    __args_2: *mut T,
    __args_3: _Args2,
    __args_4: _Args3,
    __args_5: _Args4,
) {
    rt::known(__args)(__args_2, __args_3, __args_4, __args_5);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_fn_ref_MaglevAssembler_ptr_ref_T_Register_ref_R<
    T: Copy,
    U: Copy,
    V: Copy,
    _Args2: Copy,
    _Args5: Copy,
>(
    __args: Option<unsafe fn(*mut MaglevAssembler, T, u8, u8, U, *mut V)>,
    __args_2: *mut MaglevAssembler,
    __args_3: _Args2,
    __args_4: Register,
    __args_5: Register,
    __args_6: _Args5,
    __args_7: *mut V,
) {
    rt::known(__args)(
        __args_2,
        rt::same_bytes(__args_3),
        rt::same_bytes(__args_4),
        rt::same_bytes(__args_5),
        rt::same_bytes(__args_6),
        __args_7,
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_fn_ref_MaglevAssembler_ptr_ref_T_Register_ref_T<
    T: Copy,
    U: Copy,
    _Args5: Copy,
    _Args2: Copy,
    _Args4: Copy,
>(
    __args: Option<unsafe fn(*mut MaglevAssembler, T, u8, U, _Args5)>,
    __args_2: *mut MaglevAssembler,
    __args_3: _Args2,
    __args_4: Register,
    __args_5: _Args4,
    __args_6: _Args5,
) {
    rt::known(__args)(__args_2, rt::same_bytes(__args_3), rt::same_bytes(__args_4), rt::same_bytes(__args_5), __args_6);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_fn_ref_MaglevAssembler_ptr_ref_T_Register_ref_Z<_Args2: Copy>(
    __args: Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, usize)>,
    __args_2: *mut MaglevAssembler,
    __args_3: _Args2,
    __args_4: Register,
    __args_5: ZoneLabelRef,
    __args_6: ZoneLabelRef,
) {
    rt::known(__args)(
        __args_2,
        rt::same_bytes(__args_3),
        rt::same_bytes(__args_4),
        rt::same_bytes(__args_5),
        rt::same_bytes(__args_6),
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_fn_ref_MaglevAssembler_ptr_ref_T_T_T_88<
    T: Copy,
    U: Copy,
    V: Copy,
    _Args2: Copy,
    _Args3: Copy,
    _Args4: Copy,
>(
    __args: Option<unsafe fn(*mut MaglevAssembler, T, U, V)>,
    __args_2: *mut MaglevAssembler,
    __args_3: _Args2,
    __args_4: _Args3,
    __args_5: _Args4,
) {
    rt::known(__args)(__args_2, rt::same_bytes(__args_3), rt::same_bytes(__args_4), rt::same_bytes(__args_5));
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_fn_ref_MaglevAssembler_ptr_ref_T_88<T: Copy>(
    __args: Option<unsafe fn(*mut MaglevAssembler, *mut T)>,
    __args_2: *mut MaglevAssembler,
    __args_3: *mut T,
) {
    rt::known(__args)(__args_2, __args_3);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_fn_ref_MaglevAssembler_ptr_ref_ZoneLabelRef_ref_68c97<_Args7: Copy>(
    __args: Option<unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, _Args7)>,
    __args_2: *mut MaglevAssembler,
    __args_3: ZoneLabelRef,
    __args_4: Register,
    __args_5: i32,
    __args_6: Register,
    __args_7: RegisterSnapshot,
    __args_8: _Args7,
) {
    rt::known(__args)(
        __args_2,
        rt::same_bytes(__args_3),
        rt::same_bytes(__args_4),
        __args_5,
        rt::same_bytes(__args_6),
        __args_7,
        __args_8,
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_fn_ref_MaglevAssembler_ptr_ref_ZoneLabelRef_ref_e3cf7<T: Copy>(
    __args: Option<unsafe fn(*mut MaglevAssembler, usize, u8, *mut T)>,
    __args_2: *mut MaglevAssembler,
    __args_3: ZoneLabelRef,
    __args_4: Register,
    __args_5: *mut T,
) {
    rt::known(__args)(__args_2, rt::same_bytes(__args_3), rt::same_bytes(__args_4), __args_5);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_fn_ref_MaglevAssembler_ptr_ref_ZoneLabelRef_ref_f78cd<T: Copy, U: Copy, _Args6: Copy>(
    __args: Option<unsafe fn(*mut MaglevAssembler, usize, *mut T, u8, u8, U)>,
    __args_2: *mut MaglevAssembler,
    __args_3: ZoneLabelRef,
    __args_4: *mut T,
    __args_5: Register,
    __args_6: Register,
    __args_7: _Args6,
) {
    rt::known(__args)(
        __args_2,
        rt::same_bytes(__args_3),
        __args_4,
        rt::same_bytes(__args_5),
        rt::same_bytes(__args_6),
        rt::same_bytes(__args_7),
    );
}

#[inline]
pub unsafe fn __invoke_member_ref<T: Copy>(__args: *mut rt::MemberFn, __args_2: *mut T) {
    (*__args).get::<unsafe fn(*mut T), _>(__args_2)((*__args).adjust(__args_2));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __invoke_void_return_wrapper<_Ret> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<_Ret>,
}

#[cfg(feature = "v8")]
pub type __invoke_void_return_wrapper_V_Word32_0 = __invoke_void_return_wrapper<V<WordWithBits<32>>>;

impl __invoke_void_return_wrapper<bool> {
    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn __call_Lambda_ref_T_341<T: Copy>(
        __args: *mut Selector_PickRelated_Lambda<T, *mut T>,
        __args_2: *const T,
    ) -> bool {
        __Cr___invoke_Lambda_ref_T_88_853d9::<T>(__args, __args_2)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __call_ostream_ref<T: Copy>(
        __args: *mut TypeInferenceReducer_Analyze_Lambda<T>,
        __args_2: *mut ostream,
        __args_3: *const Graph,
        __args_4: OpIndex,
    ) -> bool {
        __invoke_Lambda_ref_ostream_ref_Graph_ref_OpIndex_ref_88::<T>(__args, __args_2, __args_3, __args_4)
    }

    #[inline]
    pub unsafe fn __call_fn_ref_T_341<_Args1: Copy>(
        __args: Option<unsafe fn(_Args1) -> bool>,
        __args_2: _Args1,
    ) -> bool {
        __Cr___invoke_fn_ref_T_88_92789::<_Args1>(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_MemoryRegion_ref_Lambda_ref_MemoryRegion_ref_341_49151(
        __args: *mut FindEnclosingMapping_Lambda,
        __args_2: *const MemoryRegion,
    ) -> bool {
        __Cr___invoke_Lambda_ref_MemoryRegion_ref_Lambda_ref_MemoryRegion_ref_88_17a9a(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_MemoryRegion_ref_Lambda_ref_MemoryRegion_ref_341_62ba3(
        __args: *mut GetSharedLibraryAddresses_Lambda,
        __args_2: *const MemoryRegion,
    ) -> bool {
        __Cr___invoke_Lambda_ref_MemoryRegion_ref_Lambda_ref_MemoryRegion_ref_88_aace8(__args, __args_2)
    }
}

impl<_Ret: Copy> __invoke_void_return_wrapper<_Ret> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __call_ActionAdaptor_ref_T_341<T: Copy>(
        __args: TypedExpectation_ActionAdaptor<__Cr_function_8eaa9<*mut T, _Ret>>,
        __args_2: *mut T,
    ) -> _Ret {
        __invoke_ActionAdaptor_ref_T_88::<T, _Ret>(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __call_fn_ref_T_T_341<_Args1: Copy, _Args2: Copy>(
        __args: Option<unsafe fn(_Args1, _Args2) -> _Ret>,
        __args_2: _Args1,
        __args_3: _Args2,
    ) -> _Ret {
        __Cr___invoke_fn_ref_T_T_88_e6805::<_Args1, _Args2, _Ret>(__args, __args_2, __args_3)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __call_T_Isolate_ptr_ref_T_341<T: Copy, _Args2: Copy>(
        __args: *mut Action_IgnoreArgs<ReturnAction_Impl<T, _Ret>>,
        __args_2: *mut *mut Isolate,
        __args_3: *mut _Args2,
    ) -> _Ret {
        __invoke_T_Isolate_ptr_ref_T_88::<T, _Ret, _Args2>(__args, __args_2, __args_3)
    }
}

impl __invoke_void_return_wrapper<string> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __call_i8_ptr_ref<T: Copy>(
        ret: *mut string,
        __args: *mut GetKeywordValuesFromLocale_Lambda<T>,
        __args_2: *const i8,
    ) {
        __invoke_Lambda_ref_i8_ptr_ref_88::<T>(ret, __args, __args_2);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __invoke_void_return_wrapper<Maybe<T>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __call_ActionAdaptor_ref_Isolate_ptr_ref_T_341<U: Copy>(
        __args: TypedExpectation_ActionAdaptor<__Cr_function_3d7ed<*mut Isolate, *mut Local<U>, Maybe<T>>>,
        __args_2: *mut Isolate,
        __args_3: Local<U>,
    ) -> Maybe<T> {
        __invoke_ActionAdaptor_ref_Isolate_ptr_ref_T_88::<U, T>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __invoke_void_return_wrapper<TNode<T>> {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_341_72a6b(
        __args: *mut internal_CodeStubAssembler_SelectConstant_Lambda_854_0842b<T>,
    ) -> TNode<T> {
        __Cr___invoke_Lambda_ref_88_05455::<T>(__args)
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_341_4ce43(
        __args: *mut internal_CodeStubAssembler_SelectConstant_Lambda_854_daafd<T>,
    ) -> TNode<T> {
        __Cr___invoke_Lambda_ref_88_2dc11::<T>(__args)
    }
}

#[cfg(feature = "v8")]
impl __invoke_void_return_wrapper<TNode<Float64T>> {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __call_TNode_Float64T_ref<const N: u8, const M: i32>(
        __args: *mut UnaryOpAssemblerImpl_IncrementOrDecrement_Lambda_251<N>,
        __args_2: TNode<Float64T>,
    ) -> TNode<Float64T> {
        __invoke_Lambda_ref_TNode_Float64T_ref_88::<N, M>(__args, __args_2)
    }
}

#[cfg(feature = "v8")]
impl __invoke_void_return_wrapper<TNode<HeapObject>> {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __call_TNode_Context_ref<const N: u8>(
        __args: *mut UnaryOpAssemblerImpl_IncrementOrDecrement_Lambda_254<N>,
        __args_2: TNode<Context>,
        __args_3: TNode<HeapObject>,
    ) -> TNode<HeapObject> {
        CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject(
            &mut __invoke_Lambda_ref_TNode_Context_ref_TNode_HeapObject_r::<N>(__args, __args_2, __args_3),
        )
    }
}

#[cfg(feature = "v8")]
impl __invoke_void_return_wrapper<TNode<JSAny>> {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_341_40a6f<T: Copy>(
        __args: *mut CallOrConstructBuiltinsAssembler_CallReceiver_Lambda<T>,
    ) -> TNode<JSAny> {
        __Cr___invoke_Lambda_ref_88_b02fb::<T>(__args)
    }
}

#[cfg(feature = "v8")]
impl __invoke_void_return_wrapper<TNode_Number> {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __call_TNode_Smi_ref<const N: u8, const M: i32>(
        __args: *mut UnaryOpAssemblerImpl_IncrementOrDecrement_Lambda_234<N>,
        __args_2: TNode<Smi>,
        __args_3: *mut TypedCodeAssemblerVariable<Smi>,
        __args_4: *mut CodeAssemblerLabel,
        __args_5: *mut TypedCodeAssemblerVariable<Float64T>,
    ) -> TNode_Number {
        TNode_Number::new_T::<Smi>(__invoke_Lambda_ref_TNode_Smi_ref_TypedCodeAssemblerVari::<N, M>(
            __args, __args_2, __args_3, __args_4, __args_5,
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __invoke_void_return_wrapper_void_1 {
    pub _empty: u8,
}

impl __invoke_void_return_wrapper_void_1 {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_349_a2a81<T: Copy>(__args: *mut CallOnce_Lambda<*mut T>) {
        __Cr___invoke_Lambda_ref_88_43bb5::<T>(__args);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Label_ptr_ref_Distance_ref_349_93aed<
        const N: u8,
        const M: i32,
        const K: i32,
    >(
        __args: *mut baseline_BaselineCompiler_TryEmitInlineSmiCompare_Lambda_2095_d2ef3<N, M, K>,
        __args_2: *mut Label,
        __args_3: Label_Distance,
    ) {
        __Cr___invoke_Lambda_ref_Label_ptr_ref_Distance_ref_88_6d9cb::<N, M, K>(__args, __args_2, __args_3);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Label_ptr_ref_Distance_ref_349_4d0cd<
        const N: u8,
        const M: i32,
        const K: i32,
        const L: i32,
    >(
        __args: *mut baseline_BaselineCompiler_TryEmitInlineSmiCompare_Lambda_2095_9d7d3<N, M, K>,
        __args_2: *mut Label,
        __args_3: Label_Distance,
    ) {
        __Cr___invoke_Lambda_ref_Label_ptr_ref_Distance_ref_88_2de83::<N, M, K, L>(__args, __args_2, __args_3);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Label_ptr_ref_Distance_ref_349_50243<
        const N: u8,
        const M: i32,
        const K: i32,
        const L: i32,
    >(
        __args: *mut baseline_BaselineCompiler_TryEmitInlineSmiCompare_Lambda_2095_9d7d3<N, M, K>,
        __args_2: *mut Label,
        __args_3: Label_Distance,
    ) {
        __Cr___invoke_Lambda_ref_Label_ptr_ref_Distance_ref_88_e63e9::<N, M, K, L>(__args, __args_2, __args_3);
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_Object_ref_CodeAssemblerLabel__18681<T: Copy>(
        __args: *mut CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForSmiKey_Lambda<T>,
        __args_2: TNode<Object>,
        __args_3: *mut CodeAssemblerLabel,
        __args_4: *mut CodeAssemblerLabel,
    ) {
        __Cr___invoke_Lambda_ref_TNode_Object_ref_CodeAssemblerLabel__ed053::<T>(__args, __args_2, __args_3, __args_4);
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_Object_ref_CodeAssemblerLabel__cef29<T: Copy>(
        __args: *mut CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForHeapNumberKey_Lambda<T>,
        __args_2: TNode<Object>,
        __args_3: *mut CodeAssemblerLabel,
        __args_4: *mut CodeAssemblerLabel,
    ) {
        __Cr___invoke_Lambda_ref_TNode_Object_ref_CodeAssemblerLabel__964cf::<T>(__args, __args_2, __args_3, __args_4);
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_Object_ref_CodeAssemblerLabel__ee831<T: Copy>(
        __args: *mut CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForBigIntKey_Lambda<T>,
        __args_2: TNode<Object>,
        __args_3: *mut CodeAssemblerLabel,
        __args_4: *mut CodeAssemblerLabel,
    ) {
        __Cr___invoke_Lambda_ref_TNode_Object_ref_CodeAssemblerLabel__058e3::<T>(__args, __args_2, __args_3, __args_4);
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_IntPtrT_ref_349_fd533<T: Copy>(
        __args: *mut StringBuiltinsAssembler_CopyStringCharacters_Lambda<T>,
        __args_2: TNode<IntPtrT>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_IntPtrT_ref_88_51e29::<T>(__args, __args_2);
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_IntPtrT_ref_349_20afb<T: Copy>(
        __args: *mut StringBuiltinsAssembler_AllocAndCopyStringCharacters_Lambda_2087<T>,
        __args_2: TNode<IntPtrT>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_IntPtrT_ref_88_20c4b::<T>(__args, __args_2);
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_IntPtrT_ref_349_14ee7<T: Copy>(
        __args: *mut CodeStubAssembler_FastCloneJSObject_Lambda_call_Lambda<T>,
        __args_2: TNode<IntPtrT>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_IntPtrT_ref_88_ceddd::<T>(__args, __args_2);
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_IntPtrT_ref_349_a63c1<T: Copy>(
        __args: *mut CodeStubAssembler_BuildFastArrayForEach_Lambda<T>,
        __args_2: TNode<IntPtrT>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_IntPtrT_ref_88_7fb9d::<T>(__args, __args_2);
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_349_59327<T: Copy>(
        __args: *mut CodeStubAssembler_ExtractToFixedArray_Lambda<T>,
    ) {
        __Cr___invoke_Lambda_ref_88_14989::<T>(__args);
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_HeapObject_ref_TNode_IntPtrT_r_53fc1<T: Copy>(
        __args: *mut CodeStubAssembler_FillFixedArrayWithValue_Lambda_6412<T>,
        __args_2: TNode<HeapObject>,
        __args_3: TNode<IntPtrT>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_HeapObject_ref_TNode_IntPtrT_r_fb939::<T>(__args, __args_2, __args_3);
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_HeapObject_ref_TNode_IntPtrT_r_9ffd9<T: Copy>(
        __args: *mut CodeStubAssembler_FillFixedArrayWithValue_Lambda_6421<T>,
        __args_2: TNode<HeapObject>,
        __args_3: TNode<IntPtrT>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_HeapObject_ref_TNode_IntPtrT_r_0eb89::<T>(__args, __args_2, __args_3);
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_HeapObject_ref_TNode_IntPtrT_r_cfa75<T: Copy>(
        __args: *mut CodeStubAssembler_FillFixedArrayWithValue_Lambda_6433<T>,
        __args_2: TNode<HeapObject>,
        __args_3: TNode<IntPtrT>,
    ) {
        __Cr___invoke_Lambda_ref_TNode_HeapObject_ref_TNode_IntPtrT_r_6de81::<T>(__args, __args_2, __args_3);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __call_OpIndex_ref<T: Copy>(
        __args: *mut TypeInferenceReducer_RefineTypesAfterBranch_Lambda_246<T>,
        __args_2: OpIndex,
        __args_3: *const Type,
    ) {
        __invoke_Lambda_ref_OpIndex_ref_Type_ref_88::<T>(__args, __args_2, __args_3);
    }
}

#[cfg(feature = "redline")]
#[inline]
pub unsafe fn __invoke_r_Lambda_ref_T_355<T: Copy>(
    __args: *mut Selector_PickRelated_Lambda<T, *mut T>,
    __args_2: *const T,
) -> bool {
    __invoke_void_return_wrapper::<bool>::__call_Lambda_ref_T_341::<T>(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_r_bool_Lambda_ref_MemoryRegion_ref_Lambda_ref_MemoryRegion_ref_355_f5b50(
    __args: *mut FindEnclosingMapping_Lambda,
    __args_2: *const MemoryRegion,
) -> bool {
    __invoke_void_return_wrapper::<bool>::__Cr___call_Lambda_ref_MemoryRegion_ref_Lambda_ref_MemoryRegion_ref_341_49151(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_bool_Lambda_ref_MemoryRegion_ref_Lambda_ref_MemoryRegion_ref_355_61473(
    __args: *mut GetSharedLibraryAddresses_Lambda,
    __args_2: *const MemoryRegion,
) -> bool {
    __invoke_void_return_wrapper::<bool>::__Cr___call_Lambda_ref_MemoryRegion_ref_Lambda_ref_MemoryRegion_ref_341_62ba3(
        __args, __args_2,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_r_ostream_ref<T: Copy>(
    __args: *mut TypeInferenceReducer_Analyze_Lambda<T>,
    __args_2: *mut ostream,
    __args_3: *const Graph,
    __args_4: OpIndex,
) -> bool {
    __invoke_void_return_wrapper::<bool>::__call_ostream_ref::<T>(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_r_fn_ref_T_355<_Args1: Copy>(
    __args: Option<unsafe fn(_Args1) -> bool>,
    __args_2: _Args1,
) -> bool {
    __invoke_void_return_wrapper::<bool>::__call_fn_ref_T_341::<_Args1>(__args, __args_2)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_r_ActionAdaptor_ref_T_355<T: Copy, _Ret: Copy>(
    __args: TypedExpectation_ActionAdaptor<__Cr_function_8eaa9<*mut T, _Ret>>,
    __args_2: *mut T,
) -> _Ret {
    __invoke_void_return_wrapper::<_Ret>::__call_ActionAdaptor_ref_T_341::<T>(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_r_fn_ref_T_T_355<_Args1: Copy, _Args2: Copy, _Ret: Copy>(
    __args: Option<unsafe fn(_Args1, _Args2) -> _Ret>,
    __args_2: _Args1,
    __args_3: _Args2,
) -> _Ret {
    __invoke_void_return_wrapper::<_Ret>::__call_fn_ref_T_T_341::<_Args1, _Args2>(__args, __args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_r_i8_ptr_ref<T: Copy>(
    ret: *mut string,
    __args: *mut GetKeywordValuesFromLocale_Lambda<T>,
    __args_2: *const i8,
) {
    __invoke_void_return_wrapper::<string>::__call_i8_ptr_ref::<T>(ret, __args, __args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_r_ActionAdaptor_ref_Isolate_ptr_ref_T_355<T: Copy, U: Copy>(
    __args: TypedExpectation_ActionAdaptor<__Cr_function_3d7ed<*mut Isolate, *mut Local<T>, Maybe<U>>>,
    __args_2: *mut Isolate,
    __args_3: Local<T>,
) -> Maybe<U> {
    __invoke_void_return_wrapper::<Maybe<U>>::__call_ActionAdaptor_ref_Isolate_ptr_ref_T_341::<T>(
        __args, __args_2, __args_3,
    )
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_r_T_Isolate_ptr_ref_T_355<T: Copy, _Ret: Copy, _Args2: Copy>(
    __args: *mut Action_IgnoreArgs<ReturnAction_Impl<T, _Ret>>,
    __args_2: *mut *mut Isolate,
    __args_3: *mut _Args2,
) -> _Ret {
    __invoke_void_return_wrapper::<_Ret>::__call_T_Isolate_ptr_ref_T_341::<T, _Args2>(__args, __args_2, __args_3)
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __Cr___invoke_r_Lambda_ref_355_f797f<T: Copy>(
    __args: *mut internal_CodeStubAssembler_SelectConstant_Lambda_854_0842b<T>,
) -> TNode<T> {
    __invoke_void_return_wrapper::<TNode<T>>::__Cr___call_Lambda_ref_341_72a6b(__args)
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __Cr___invoke_r_Lambda_ref_355_b71f7<T: Copy>(
    __args: *mut internal_CodeStubAssembler_SelectConstant_Lambda_854_daafd<T>,
) -> TNode<T> {
    __invoke_void_return_wrapper::<TNode<T>>::__Cr___call_Lambda_ref_341_4ce43(__args)
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_r_TNode_Float64T_ref<const N: u8, const M: i32>(
    __args: *mut UnaryOpAssemblerImpl_IncrementOrDecrement_Lambda_251<N>,
    __args_2: TNode<Float64T>,
) -> TNode<Float64T> {
    __invoke_void_return_wrapper::<TNode<Float64T>>::__call_TNode_Float64T_ref::<N, M>(__args, __args_2)
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_r_TNode_Context_ref<const N: u8>(
    __args: *mut UnaryOpAssemblerImpl_IncrementOrDecrement_Lambda_254<N>,
    __args_2: TNode<Context>,
    __args_3: TNode<HeapObject>,
) -> TNode<HeapObject> {
    __invoke_void_return_wrapper::<TNode<HeapObject>>::__call_TNode_Context_ref::<N>(__args, __args_2, __args_3)
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __Cr___invoke_r_Lambda_ref_355_2bf43<T: Copy>(
    __args: *mut CallOrConstructBuiltinsAssembler_CallReceiver_Lambda<T>,
) -> TNode<JSAny> {
    __invoke_void_return_wrapper::<TNode<JSAny>>::__Cr___call_Lambda_ref_341_40a6f::<T>(__args)
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_r_TNode_Smi_ref<const N: u8, const M: i32>(
    __args: *mut UnaryOpAssemblerImpl_IncrementOrDecrement_Lambda_234<N>,
    __args_2: TNode<Smi>,
    __args_3: *mut TypedCodeAssemblerVariable<Smi>,
    __args_4: *mut CodeAssemblerLabel,
    __args_5: *mut TypedCodeAssemblerVariable<Float64T>,
) -> TNode_Number {
    __invoke_void_return_wrapper::<TNode_Number>::__call_TNode_Smi_ref::<N, M>(
        __args, __args_2, __args_3, __args_4, __args_5,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_Lambda_ref_355_e4007<T: Copy>(__args: *mut CallOnce_Lambda<*mut T>) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_349_a2a81::<T>(__args);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_r_Lambda_ref_Label_ptr_ref_Distance_ref_355_83dbd<
    const N: u8,
    const M: i32,
    const K: i32,
>(
    __args: *mut baseline_BaselineCompiler_TryEmitInlineSmiCompare_Lambda_2095_d2ef3<N, M, K>,
    __args_2: *mut Label,
    __args_3: Label_Distance,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Label_ptr_ref_Distance_ref_349_93aed::<N, M, K>(
        __args, __args_2, __args_3,
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_r_Lambda_ref_Label_ptr_ref_Distance_ref_355_8d729<
    const N: u8,
    const M: i32,
    const K: i32,
    const L: i32,
>(
    __args: *mut baseline_BaselineCompiler_TryEmitInlineSmiCompare_Lambda_2095_9d7d3<N, M, K>,
    __args_2: *mut Label,
    __args_3: Label_Distance,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Label_ptr_ref_Distance_ref_349_4d0cd::<N, M, K, L>(
        __args, __args_2, __args_3,
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___invoke_r_Lambda_ref_Label_ptr_ref_Distance_ref_355_57bcb<
    const N: u8,
    const M: i32,
    const K: i32,
    const L: i32,
>(
    __args: *mut baseline_BaselineCompiler_TryEmitInlineSmiCompare_Lambda_2095_9d7d3<N, M, K>,
    __args_2: *mut Label,
    __args_3: Label_Distance,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Label_ptr_ref_Distance_ref_349_50243::<N, M, K, L>(
        __args, __args_2, __args_3,
    );
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __Cr___invoke_r_Lambda_ref_TNode_Object_ref_CodeAssemblerLabel__c75a1<T: Copy>(
    __args: *mut CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForSmiKey_Lambda<T>,
    __args_2: TNode<Object>,
    __args_3: *mut CodeAssemblerLabel,
    __args_4: *mut CodeAssemblerLabel,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_Object_ref_CodeAssemblerLabel__18681::<T>(
        __args, __args_2, __args_3, __args_4,
    );
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __Cr___invoke_r_Lambda_ref_TNode_Object_ref_CodeAssemblerLabel__be593<T: Copy>(
    __args: *mut CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForHeapNumberKey_Lambda<T>,
    __args_2: TNode<Object>,
    __args_3: *mut CodeAssemblerLabel,
    __args_4: *mut CodeAssemblerLabel,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_Object_ref_CodeAssemblerLabel__cef29::<T>(
        __args, __args_2, __args_3, __args_4,
    );
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __Cr___invoke_r_Lambda_ref_TNode_Object_ref_CodeAssemblerLabel__e94f3<T: Copy>(
    __args: *mut CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForBigIntKey_Lambda<T>,
    __args_2: TNode<Object>,
    __args_3: *mut CodeAssemblerLabel,
    __args_4: *mut CodeAssemblerLabel,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_Object_ref_CodeAssemblerLabel__ee831::<T>(
        __args, __args_2, __args_3, __args_4,
    );
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __Cr___invoke_r_Lambda_ref_TNode_IntPtrT_ref_355_90301<T: Copy>(
    __args: *mut StringBuiltinsAssembler_CopyStringCharacters_Lambda<T>,
    __args_2: TNode<IntPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_IntPtrT_ref_349_fd533::<T>(__args, __args_2);
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __Cr___invoke_r_Lambda_ref_TNode_IntPtrT_ref_355_d3b35<T: Copy>(
    __args: *mut StringBuiltinsAssembler_AllocAndCopyStringCharacters_Lambda_2087<T>,
    __args_2: TNode<IntPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_IntPtrT_ref_349_20afb::<T>(__args, __args_2);
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __Cr___invoke_r_Lambda_ref_TNode_IntPtrT_ref_355_dbf41<T: Copy>(
    __args: *mut CodeStubAssembler_FastCloneJSObject_Lambda_call_Lambda<T>,
    __args_2: TNode<IntPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_IntPtrT_ref_349_14ee7::<T>(__args, __args_2);
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __Cr___invoke_r_Lambda_ref_TNode_IntPtrT_ref_355_4c5cd<T: Copy>(
    __args: *mut CodeStubAssembler_BuildFastArrayForEach_Lambda<T>,
    __args_2: TNode<IntPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_IntPtrT_ref_349_a63c1::<T>(__args, __args_2);
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __Cr___invoke_r_Lambda_ref_355_c9775<T: Copy>(
    __args: *mut CodeStubAssembler_ExtractToFixedArray_Lambda<T>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_349_59327::<T>(__args);
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __Cr___invoke_r_Lambda_ref_TNode_HeapObject_ref_TNode_IntPtrT_r_78ac9<T: Copy>(
    __args: *mut CodeStubAssembler_FillFixedArrayWithValue_Lambda_6412<T>,
    __args_2: TNode<HeapObject>,
    __args_3: TNode<IntPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_HeapObject_ref_TNode_IntPtrT_r_53fc1::<T>(
        __args, __args_2, __args_3,
    );
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __Cr___invoke_r_Lambda_ref_TNode_HeapObject_ref_TNode_IntPtrT_r_7792f<T: Copy>(
    __args: *mut CodeStubAssembler_FillFixedArrayWithValue_Lambda_6421<T>,
    __args_2: TNode<HeapObject>,
    __args_3: TNode<IntPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_HeapObject_ref_TNode_IntPtrT_r_9ffd9::<T>(
        __args, __args_2, __args_3,
    );
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __Cr___invoke_r_Lambda_ref_TNode_HeapObject_ref_TNode_IntPtrT_r_471a3<T: Copy>(
    __args: *mut CodeStubAssembler_FillFixedArrayWithValue_Lambda_6433<T>,
    __args_2: TNode<HeapObject>,
    __args_3: TNode<IntPtrT>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_HeapObject_ref_TNode_IntPtrT_r_cfa75::<T>(
        __args, __args_2, __args_3,
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_r_OpIndex_ref<T: Copy>(
    __args: *mut TypeInferenceReducer_RefineTypesAfterBranch_Lambda_246<T>,
    __args_2: OpIndex,
    __args_3: *const Type,
) {
    __invoke_void_return_wrapper_void_1::__call_OpIndex_ref::<T>(__args, __args_2, __args_3);
}
