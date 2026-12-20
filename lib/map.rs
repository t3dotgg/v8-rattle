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

use crate::lib::__functional::operations::{
    __Cr_less_755af, __Cr_less_8c751, less_pair_isize_isize, less_pair_usize_usize, less_string_view,
};
use crate::lib::__iterator::reverse_iterator::reverse_iterator;
use crate::lib::__memory::allocator::{
    allocator, allocator_5b04, allocator_c24d, allocator_pair_const_UseCounterFeature_i32,
    allocator_pair_const_f64_unique_ptr_Task, allocator_pair_const_i32_i32, allocator_pair_const_i32_u32,
    allocator_pair_const_i32_unordered_set_i32, allocator_pair_const_u8_u8, allocator_pair_const_usize_WasmCodePointer,
    allocator_pair_const_usize_bool, allocator_pair_const_usize_i32, allocator_pair_const_usize_vector_usize,
    allocator_pair_const_void_ptr_ptr_u8_ptr, allocator_pair_i32_usize, allocator_pair_u32_u32,
    allocator_pair_usize_u32, allocator_pair_usize_usize,
};
use crate::lib::__memory::pointer_traits::{__Cr___static_fancy_pointer_cast_T_245_164bf, pointer_traits};
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, __Cr_unique_ptr_3dab3, __Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_b539b,
    unique_ptr_SyncPointState, unique_ptr_vector_i32,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{
    __Cr___tree_07227, __Cr___tree_16ad7, __Cr___tree_node_51565, __Cr___tree_node_c55ed, __Cr_op_eq_T_T_750d1,
    __Cr_op_eq_T_T_e4bd9, __Cr_op_ne_T_T_76893, __Cr_op_ne_T_T_a0ca9, __tree_2d39, __tree_4209, __tree_9077,
    __tree_9db1, __tree___tree_deleter, __tree_ae29, __tree_b927, __tree_const_iterator, __tree_const_iterator_717c,
    __tree_end_node___tree_node_base_void_ptr_ptr, __tree_iterator, __tree_iterator_f3e2,
    __tree_node___value_type_f64_u32_void_ptr, __tree_node___value_type_i32_i32_void_ptr,
    __tree_node___value_type_i32_u32_void_ptr, __tree_node___value_type_u32_bool_void_ptr, __tree_node_base_void_ptr,
    __tree_node_destructor,
};
use crate::lib::__utility::lazy_synth_three_way_comparator::{
    __Cr___lazy_synth_three_way_comparator_5b513, __Cr___lazy_synth_three_way_comparator_e8545,
    __Cr___lazy_synth_three_way_comparator_less_i8_array_string_0ba60,
    __Cr___lazy_synth_three_way_comparator_less_i8_array_string_0cc35,
    __Cr___lazy_synth_three_way_comparator_less_i8_array_string_19ba8,
    __Cr___lazy_synth_three_way_comparator_less_i8_array_string_27497,
    __Cr___lazy_synth_three_way_comparator_less_i8_array_string_2e46a,
    __Cr___lazy_synth_three_way_comparator_less_i8_array_string_3a472,
    __Cr___lazy_synth_three_way_comparator_less_i8_array_string_84591,
    __Cr___lazy_synth_three_way_comparator_less_i8_array_string_b1d17,
    __Cr___lazy_synth_three_way_comparator_less_i8_array_string_d6911,
    __Cr___lazy_synth_three_way_comparator_less_i8_array_string_e247c,
    __Cr___lazy_synth_three_way_comparator_less_i8_array_string_e2b33, __eager_compare_result, __lazy_compare_result,
    __lazy_synth_three_way_comparator_875e, __lazy_synth_three_way_comparator_afde,
    __lazy_synth_three_way_comparator_c1d4, __lazy_synth_three_way_comparator_ce5a,
    __lazy_synth_three_way_comparator_less_3ab3, __lazy_synth_three_way_comparator_less_bf62,
    __lazy_synth_three_way_comparator_less_const_i8_ptr_string,
    __lazy_synth_three_way_comparator_less_const_string_const_string, __lazy_synth_three_way_comparator_less_e3ed,
    __lazy_synth_three_way_comparator_less_f64_f64, __lazy_synth_three_way_comparator_less_fn_fn,
    __lazy_synth_three_way_comparator_less_i32_i32, __lazy_synth_three_way_comparator_less_i32_i32_i32,
    __lazy_synth_three_way_comparator_less_isize_isize, __lazy_synth_three_way_comparator_less_string_string_string,
    __lazy_synth_three_way_comparator_less_string_view_const_string,
    __lazy_synth_three_way_comparator_less_string_view_string_view, __lazy_synth_three_way_comparator_less_u32_u32,
    __lazy_synth_three_way_comparator_less_u32_u32_u32, __lazy_synth_three_way_comparator_less_u8_u8,
    __lazy_synth_three_way_comparator_less_usize_usize, __lazy_synth_three_way_comparator_less_usize_usize_usize,
    __lazy_synth_three_way_comparator_less_vector_u16_vector_u16,
};
use crate::lib::__utility::pair::{
    __Cr_get_T_610_df36d, pair, pair_const_i32_string, pair_const_pair_isize_isize_i32,
    pair_const_pair_usize_usize_bool, pair_const_pair_usize_usize_u32, pair_const_string_4bbf, pair_const_string_9b1d,
    pair_const_string_TimeTicks, pair_const_string_const_string, pair_const_string_i32,
    pair_const_string_map_string_usize, pair_const_string_pair_usize_usize, pair_const_string_usize,
    pair_const_string_view_i32, pair_const_u32_string,
};
use crate::lib::__utility::piecewise_construct::{piecewise_construct, piecewise_construct_};
use crate::lib::__utility::swap::__Cr_swap_T_T_41_33367;
use crate::lib::__vector::vector::{
    __Cr_vector_a38e9, vector_ElementOfImplCorpusType, vector_i32, vector_pair_u32_u8, vector_u16,
};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::stdexcept::{__Cr___throw_out_of_range_i8_ptr_10fbe, __Cr___throw_out_of_range_i8_ptr_e8486};
use crate::lib::string::{basic_string, string___short};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{__Cr_forward_as_tuple_T_1154_3845f, __Cr_forward_as_tuple_T_1154_70407, forward_as_tuple};
use crate::lib::unordered_set::unordered_set_i32;
use crate::opaque::{__value_type, __value_type_const_string_const_string};
use crate::src::base::platform::time::TimeTicks;
use crate::src::common::globals::WasmCodePointer;
#[cfg(feature = "benchmarks")]
use crate::lib::__memory::allocator::allocator_c381;
#[cfg(feature = "benchmarks")]
use crate::lib::__utility::pair::{pair_6126, pair_const_string_Counter, pair_const_string_CounterStat};
#[cfg(feature = "benchmarks")]
use crate::test_::benchmarks::cpp::bindings::WrapperTypeInfo;
#[cfg(feature = "benchmarks")]
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::Counter;
#[cfg(feature = "benchmarks")]
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::BenchmarkReporter_PerFamilyRunReports;
#[cfg(feature = "benchmarks")]
use crate::third_party::google_benchmark_chrome::src::src::statistics::ComputeStats_CounterStat;
#[cfg(feature = "cctest")]
use crate::lib::__memory::allocator::allocator_98af;
#[cfg(feature = "cctest")]
use crate::lib::__utility::pair::{pair_const_string_CcTest_ptr, pair_const_string_SymbolInfo};
#[cfg(feature = "cctest")]
use crate::test_::cctest::cctest::CcTest;
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_disasm_regex_helper::RegexParser_SymbolInfo;
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_sampler_api::SamplingTestHelper_CodeEventEntry;
#[cfg(feature = "mksnapshot")]
use crate::lib::__memory::allocator::allocator_pair_const_u32_list_RootIndex;
#[cfg(feature = "mksnapshot")]
use crate::lib::list::list_RootIndex;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::program::Program;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::selection::SelectorRegistry_Entry;
#[cfg(feature = "redline")]
use crate::experimental::redline::engine::fuzzer::Fuzzer_SignatureInfo;
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::generator::Generator;
#[cfg(feature = "redline")]
use crate::experimental::redline::mutators::mutator::Mutator;
#[cfg(feature = "redline")]
use crate::lib::__memory::allocator::allocator_pair_const_usize_SignatureInfo;
#[cfg(feature = "redline")]
use crate::lib::__utility::pair::{
    __Cr_pair_const_string_Entry_2a43b, __Cr_pair_const_string_Entry_90ce0, __Cr_pair_const_string_Entry_cdd78,
    pair_const_string_vector_Hit,
};
#[cfg(feature = "redline")]
use crate::lib::__vector::vector::vector_Hit;
#[cfg(feature = "shell")]
use crate::lib::__memory::allocator::{allocator_8409, allocator_df80};
#[cfg(feature = "shell")]
use crate::lib::__utility::lazy_synth_three_way_comparator::__lazy_synth_three_way_comparator_less_9a70;
#[cfg(feature = "shell")]
use crate::lib::__utility::pair::{
    pair_4c43, pair_9589, pair_Global_Context_Global_Function, pair_Global_Function_Global_Context, pair_ef31,
};
#[cfg(feature = "shell")]
use crate::src::d8::d8::Worker;
#[cfg(feature = "testing")]
use crate::lib::__memory::allocator::{allocator_2eb9, allocator_4919, allocator_c7ce};
#[cfg(feature = "testing")]
use crate::lib::__utility::pair::{pair_const_i32_deb7, pair_const_string_fc4f, pair_const_vector_u16_Global_Module};
#[cfg(feature = "testing")]
use crate::lib::__vector::vector::vector_Global_Context;
#[cfg(feature = "testing")]
use crate::test_::inspector::devtools_session::DevToolsSession;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googlemock::src::gmock_spec_builders::MockObjectState;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo;
#[cfg(feature = "torque_base")]
use crate::lib::__memory::allocator::{
    allocator_1ce7, allocator_22d6, allocator_6246, allocator_a583, allocator_f5fd,
    allocator_pair_const_SourceId_set_SourceId,
};
#[cfg(feature = "torque_base")]
use crate::lib::__memory::unique_ptr::unique_ptr_InstanceTypeTree;
#[cfg(feature = "torque_base")]
use crate::lib::__tree::{__tree_5310, __tree_ef20};
#[cfg(feature = "torque_base")]
use crate::lib::__utility::pair::{
    pair_const_DefinitionLocation_string, pair_const_ExternMacro_ptr_string, pair_const_SourceId_4ea1,
    pair_const_fn_Symbol, pair_const_string_2a2a, pair_const_string_3e97, pair_const_string_61c3,
    pair_const_string_7ce9, pair_const_string_8989, pair_const_string_JsonValue, pair_const_string_LocalValue,
    pair_const_string_SourceId, pair_const_string_SourcePosition, pair_const_string_Symbol,
    pair_const_string_VisitResult, pair_const_string_ab2a, pair_const_string_const_ClassType_ptr,
};
#[cfg(feature = "torque_base")]
use crate::lib::__vector::vector::{vector_Declarable_ptr, vector_c912, vector_const_ExternMacro_ptr};
#[cfg(feature = "torque_base")]
use crate::lib::set::set_SourceId;
#[cfg(feature = "torque_base")]
use crate::opaque::__value_type_string_JsonValue;
#[cfg(feature = "torque_base")]
use crate::src::torque::ast::{AnnotationParameter, BitFieldStructDeclaration};
#[cfg(feature = "torque_base")]
use crate::src::torque::declarable::ExternMacro;
#[cfg(feature = "torque_base")]
use crate::src::torque::earley_parser::Symbol;
#[cfg(feature = "torque_base")]
use crate::src::torque::global_context::GlobalContext_PerFileStreams;
#[cfg(feature = "torque_base")]
use crate::src::torque::implementation_visitor::LocalValue;
#[cfg(feature = "torque_base")]
use crate::src::torque::instance_type_generator::{CompareUnconstrainedTypes, InstanceTypeTree};
#[cfg(feature = "torque_base")]
use crate::src::torque::instructions::DefinitionLocation;
#[cfg(feature = "torque_base")]
use crate::src::torque::ls::json::JsonValue;
#[cfg(feature = "torque_base")]
use crate::src::torque::ls::message::{PublishDiagnosticsParams, Request};
#[cfg(feature = "torque_base")]
use crate::src::torque::source_positions::{SourceId, SourcePosition};
#[cfg(feature = "torque_base")]
use crate::src::torque::types::{AggregateType, ClassType, VisitResult};
#[cfg(feature = "unittests")]
use crate::experimental::fuzztests::modules_fuzztest::ModuleGraphTest_ExportSnapshot;
#[cfg(feature = "unittests")]
use crate::lib::__iterator::erase_if_container::__libcpp_erase_if_container;
#[cfg(feature = "unittests")]
use crate::lib::__memory::allocator::{
    allocator_1d6e, allocator_4f5d, allocator_8265, allocator_9f65, allocator_pair_const_Key_Key,
    allocator_pair_const_i32_Block_ptr, allocator_pair_const_i32_Constant, allocator_pair_const_i32_MutablePage_ptr,
};
#[cfg(feature = "unittests")]
use crate::lib::__memory::unique_ptr::unique_ptr_GcHistogram;
#[cfg(feature = "unittests")]
use crate::lib::__utility::pair::{
    pair_const_ShuffleKey_6bb4, pair_const_i32_MoveOnlyType_i32, pair_const_string_5cdf,
    pair_const_string_CanonicalTypeIndex, pair_const_string_CapturedOperation, pair_const_string_ExportSnapshot,
    pair_const_string_Global_Module, pair_const_string_Value, pair_const_usize_MoveOnlyType_usize,
};
#[cfg(feature = "unittests")]
use crate::lib::__vector::vector::{vector_AllocatedOperand, vector_ConstantOperand};
#[cfg(feature = "unittests")]
use crate::lib::json::value::{Value, Value_CZString};
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::smallmap_unittest::MoveOnlyType;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::gap_resolver_unittest::InterpreterState_Key;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::reducer_test::TestInstance_CapturedOperation;
#[cfg(feature = "unittests")]
use crate::test_::unittests::maglev::maglev_kna_map_unittest::KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_212;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::run_wasm_simd_unittest::ShuffleKey;
#[cfg(feature = "v8")]
use crate::include::cppgc::internal::pointer_policies::StrongPersistentPolicy;
#[cfg(feature = "v8")]
use crate::include::cppgc::persistent::BasicPersistent;
#[cfg(feature = "v8")]
use crate::include::v8_callbacks::CrashKeyId;
#[cfg(feature = "v8")]
use crate::include::v8_isolate::{Isolate, Isolate_UseCounterFeature};
#[cfg(feature = "v8")]
use crate::include::v8_object::Object;
#[cfg(feature = "v8")]
use crate::include::v8_persistent_handle::Global;
#[cfg(feature = "v8")]
use crate::include::v8_script::Module;
#[cfg(feature = "v8")]
use crate::include::v8_template::ObjectTemplate;
#[cfg(feature = "v8")]
use crate::lib::__functional::operations::{less_pair_Node_ptr_usize, less_pair_i32_String16};
#[cfg(feature = "v8")]
use crate::lib::__memory::allocator::{
    allocator_0447, allocator_141b, allocator_1505, allocator_2a22, allocator_2a41, allocator_34ab, allocator_34ca,
    allocator_43e5, allocator_455b, allocator_462d, allocator_4b68, allocator_7eba, allocator_83dc, allocator_b09b,
    allocator_b69c, allocator_bbba, allocator_d8a7, allocator_pair_const_Impl_ptr_Node_ptr,
    allocator_pair_const_Label_ptr_vector_i32, allocator_pair_const_OpIndex_OpIndex,
    allocator_pair_const_ValueNode_ptr_NodeUse, allocator_pair_const_Zone_ptr_usize,
    allocator_pair_const_i32_CaseClause_ptr, allocator_pair_const_i32_JumpInfo,
    allocator_pair_const_i32_PerContextData, allocator_pair_const_i32_Segment, allocator_pair_const_u32_WireBytesRef,
    allocator_pair_const_usize_RangeStack, allocator_pair_const_usize_WasmCode_ptr,
    allocator_pair_const_void_ptr_HeadAndTail,
};
#[cfg(feature = "v8")]
use crate::lib::__memory::unique_ptr::{
    unique_ptr_AllocationNode, unique_ptr_CachedData, unique_ptr_Calendar, unique_ptr_DateTimePatternGenerator,
    unique_ptr_DisassemblyCollectorImpl, unique_ptr_Location, unique_ptr_ProtocolPromiseHandler,
    unique_ptr_SimpleDateFormat, unique_ptr_WasmCode,
};
#[cfg(feature = "v8")]
use crate::lib::__optional::optional::optional_weak_ptr_NativeModule;
#[cfg(feature = "v8")]
use crate::lib::__tree::{
    __tree_203a, __tree_22e9, __tree_3773, __tree_48ae, __tree_9fc5, __tree_b5e7, __tree_iterator_42b5,
    __tree_iterator_8a06, __tree_node_00c2, __tree_node_084e, __tree_node_117c, __tree_node_1af7, __tree_node_24fd,
    __tree_node_2807, __tree_node_2cbb, __tree_node_3004, __tree_node_36ca, __tree_node_3baf, __tree_node_3bdf,
    __tree_node_44d3, __tree_node_47d6, __tree_node_47e4, __tree_node_48d6, __tree_node_4a0d, __tree_node_4ae9,
    __tree_node_53ab, __tree_node_5666, __tree_node_5e68, __tree_node_6270, __tree_node_732c, __tree_node_73e4,
    __tree_node_817c, __tree_node_8291, __tree_node_8293, __tree_node_8be6, __tree_node_954c, __tree_node_97ae,
    __tree_node_a021, __tree_node_a2d9, __tree_node_a337, __tree_node_b09d, __tree_node_b798, __tree_node_ba8e,
    __tree_node_bafa, __tree_node_bb96, __tree_node_c9a1, __tree_node_d1cc, __tree_node_d317, __tree_node_d506,
    __tree_node_daaa, __tree_node_ebeb, __tree_node_f711,
};
#[cfg(feature = "v8")]
use crate::lib::__utility::lazy_synth_three_way_comparator::{
    __lazy_synth_three_way_comparator_CaptureNameLess_21b2, __lazy_synth_three_way_comparator_CaptureNameLess_23a6,
    __lazy_synth_three_way_comparator_CaptureNameLess_3c6d, __lazy_synth_three_way_comparator_CaptureNameLess_a668,
    __lazy_synth_three_way_comparator_cf86, __lazy_synth_three_way_comparator_e8ae,
    __lazy_synth_three_way_comparator_less_7024, __lazy_synth_three_way_comparator_less_72ce,
    __lazy_synth_three_way_comparator_less_Key_Key_Key, __lazy_synth_three_way_comparator_less_OpIndex_OpIndex_OpIndex,
    __lazy_synth_three_way_comparator_less_ef18,
};
#[cfg(feature = "v8")]
use crate::lib::__utility::pair::{
    pair_1f5e, pair_265f, pair_5e38, pair_6a94, pair_84d4, pair_Isolate_ptr_3e0a, pair_Node_ptr_ZoneCompactSet_MapRef,
    pair_Node_ptr_b17a, pair_Node_ptr_d203, pair_a2f2, pair_const_MapRef_ZoneVector_MapRef, pair_const_Node_ptr_e8ba,
    pair_const_Vector_const_u32_Tree_ptr, pair_const_i32_5ad5, pair_const_i32_Handle_Script, pair_const_i32_cecd,
    pair_const_pair_i32_String16_f64, pair_const_pair_i32_String16_i32, pair_const_string_MeasureUnit,
    pair_const_string_OrderedStats, pair_const_string_PhaseStats, pair_const_string_d470, pair_const_string_efc8,
    pair_const_string_unique_ptr_Calendar, pair_const_u32_4915, pair_const_u32_NameMap, pair_const_u32_e47d,
    pair_const_usize_0dee, pair_dea0, pair_e2bc, pair_fa6c, pair_ffea,
};
#[cfg(feature = "v8")]
use crate::lib::__vector::vector::{__Cr_vector_Node_ptr_6063a, vector_UniqueArray_i8, vector_pair_u32_CallTargetVector};
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::measunit::MeasureUnit;
#[cfg(feature = "v8")]
use crate::lib::tuple::tuple_SlotKind_i32_const_void_ptr;
#[cfg(feature = "v8")]
use crate::opaque::{
    __value_type_5775, __value_type_9c3c, __value_type_Capture_ptr_ZoneList_i32_ptr,
    __value_type_MapRef_ZoneVector_MapRef, __value_type_Node_ptr_1ca8, __value_type_Node_ptr_ZoneCompactSet_MapRef,
    __value_type_Node_ptr_ZoneVector_Node_ptr, __value_type_Node_ptr_ebf7, __value_type_Vector_const_u32_Tree_ptr,
    __value_type_a3a9, __value_type_i32_216e, __value_type_i32_47e8, __value_type_pair_Node_ptr_usize_NodeWithType,
    __value_type_u32_Vector_InliningTree_ptr, __value_type_u32_f1ab,
};
#[cfg(feature = "v8")]
use crate::src::ast::ast::CaseClause;
#[cfg(feature = "v8")]
use crate::src::ast::ast_source_ranges::AstNodeSourceRanges;
#[cfg(feature = "v8")]
use crate::src::ast::ast_value_factory::AstRawString;
#[cfg(feature = "v8")]
use crate::src::ast::modules::{SourceTextModuleDescriptor_AstRawStringComparer, SourceTextModuleDescriptor_Entry};
#[cfg(feature = "v8")]
use crate::src::base::small_map::SmallMap_map_OpIndex_OpIndex_4_equal_key;
#[cfg(feature = "v8")]
use crate::src::base::vector::{base_Vector_02473, base_Vector_d161b};
#[cfg(feature = "v8")]
use crate::src::codegen::assembler::JumpOptimizationInfo_JumpInfo;
#[cfg(feature = "v8")]
use crate::src::codegen::label::Label;
#[cfg(feature = "v8")]
use crate::src::codegen::machine_type::MachineRepresentation;
#[cfg(feature = "v8")]
use crate::src::common::code_memory_access::{
    ThreadIsolation_JitAllocation, ThreadIsolation_JitPage, ThreadIsolation_StlAllocator,
    ThreadIsolation_StlAllocator_pair_const_usize_JitAllocation,
    ThreadIsolation_StlAllocator_pair_const_usize_JitPage_ptr,
};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, CompareOperandModuloType, Constant, Instruction, InstructionOperand, ParallelMove, RpoNumber,
};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::move_optimizer::{MoveKey, MoveOptimizer_MigrateMoves_Dummy};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::register_allocator::{
    DelayedInsertionMapCompare, LinearScanAllocator_ChooseOneOfTwoPredecessorStates_Dummy,
    LinearScanAllocator_ComputeStateFromManyPredecessors_TopLevelLiveRangeComparator,
    LinearScanAllocator_ComputeStateFromManyPredecessors_Vote, RegisterAllocationData_PhiMapValue, TopLevelLiveRange,
    UsePosition,
};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::register_allocator_verifier::{
    Assessment, BlockAssessments, OperandAsKeyLess, RegisterAllocatorVerifier_DelayedAssessments,
};
#[cfg(feature = "v8")]
use crate::src::compiler::branch_elimination::BranchCondition;
#[cfg(feature = "v8")]
use crate::src::compiler::bytecode_graph_builder::BytecodeGraphBuilder_Environment;
#[cfg(feature = "v8")]
use crate::src::compiler::code_assembler::{CodeAssemblerVariable_Impl, CodeAssemblerVariable_ImplComparator};
#[cfg(feature = "v8")]
use crate::src::compiler::csa_load_elimination::CsaLoadElimination_FieldInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::escape_analysis::Variable;
#[cfg(feature = "v8")]
use crate::src::compiler::heap_refs::{HeapObjectRef, MapRef};
#[cfg(feature = "v8")]
use crate::src::compiler::load_elimination::LoadElimination_FieldInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::loop_variable_optimizer::InductionVariable;
#[cfg(feature = "v8")]
use crate::src::compiler::node::Node;
#[cfg(feature = "v8")]
use crate::src::compiler::node_observer::NodeObservation;
#[cfg(feature = "v8")]
use crate::src::compiler::persistent_map::compiler_PersistentMap_7e2e3;
#[cfg(feature = "v8")]
use crate::src::compiler::schedule::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::graph::Block;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::OpIndex;
#[cfg(feature = "v8")]
use crate::src::compiler::wasm_gc_operator_reducer::NodeWithType;
#[cfg(feature = "v8")]
use crate::src::compiler::wasm_load_elimination::WasmLoadElimination_FieldOrElementValue;
#[cfg(feature = "v8")]
use crate::src::diagnostics::compilation_statistics::{
    CompilationStatistics_OrderedStats, CompilationStatistics_PhaseStats,
};
#[cfg(feature = "v8")]
use crate::src::execution::futex_emulation::FutexWaitList_HeadAndTail;
#[cfg(feature = "v8")]
use crate::src::handles::handles::Handle;
#[cfg(feature = "v8")]
use crate::src::heap::base::stack::Stack_Segment;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::page_memory::PageMemoryRegion;
#[cfg(feature = "v8")]
use crate::src::heap::mutable_page::MutablePage;
#[cfg(feature = "v8")]
use crate::src::inspector::string_16::String16;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_console_message::V8ConsoleMessageStorage_PerContextData;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger_agent_impl::V8DebuggerAgentImpl_BreakpointInfo;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_inspector_session_impl::V8InspectorSessionImpl;
#[cfg(feature = "v8")]
use crate::src::libplatform::default_foreground_task_runner::DefaultForegroundTaskRunner;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_compilation_unit::ContextScopeInfo;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_builder::MaglevGraphBuilder_OsrPrewalk_OsrScopeState;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{
    Float64Constant, HeapConstant, HoleyFloat64Constant, InlinedAllocation, Int32Constant, IntPtrConstant,
    RootConstant, SmiConstant, TaggedIndexConstant, TrustedConstant, Uint32Constant, ValueNode,
};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_post_hoc_optimizations_processors::BoundsCheckEliminationProcessor_BoundsCheckInfo;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_pre_regalloc_codegen_processors::LiveRangeAndNextUseProcessor_NodeUse;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_range::Range;
#[cfg(feature = "v8")]
use crate::src::objects::script::Script;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::Tagged_Smi;
#[cfg(feature = "v8")]
use crate::src::parsing::import_attributes::ImportAttributesKeyComparer;
#[cfg(feature = "v8")]
use crate::src::parsing::scanner::Scanner_Location;
#[cfg(feature = "v8")]
use crate::src::profiler::allocation_tracker::AddressToTraceMap_RangeStack;
#[cfg(feature = "v8")]
use crate::src::profiler::profile_generator::InstructionStreamMap_CodeEntryMapInfo;
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_ast::{Capture, CharacterClassStringLess, Tree};
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_parser::ParserImpl_CaptureNameLess;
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
use crate::src::wasm::wasm_engine::NativeModuleCache_Key;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_module::{AdaptiveMap, CompilationPriority, WireBytesRef};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_opcodes::WasmOpcode;
#[cfg(feature = "v8")]
use crate::src::zone::zone::{Zone, ZoneObject};
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::{ZoneAllocator, ZoneAllocator_2b9a, ZoneAllocator_523c};
#[cfg(feature = "v8")]
use crate::src::zone::zone_compact_set::ZoneCompactSet;
#[cfg(feature = "v8")]
use crate::src::zone::zone_containers::{SmallZoneVector_InlinedAllocation_ptr_2, ZoneVector, internal_ZoneMap_b5bd3};
#[cfg(feature = "v8")]
use crate::src::zone::zone_list::ZoneList;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare<_Key, _CP, _Compare> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(_Key, _CP, _Compare)>,
}

#[cfg(feature = "benchmarks")]
pub type __map_value_compare_c509 =
    __map_value_compare<*mut WrapperTypeInfo, pair_6126, __Cr_less_755af<*mut WrapperTypeInfo>>;

#[cfg(feature = "benchmarks")]
pub type __map_value_compare_2a9f = __map_value_compare<*mut WrapperTypeInfo, pair_6126, __Cr_less_8c751>;

#[cfg(feature = "unittests")]
pub type __map_value_compare_CZString_280e =
    __map_value_compare<Value_CZString, pair<Value_CZString, Value>, __Cr_less_755af<Value_CZString>>;

#[cfg(feature = "torque_base")]
pub type __map_value_compare_fn_pair_const_fn_Symbol_less_fn = __map_value_compare<
    Option<unsafe fn(*mut *const i8) -> bool>,
    pair_const_fn_Symbol,
    __Cr_less_755af<Option<unsafe fn(*mut *const i8) -> bool>>,
>;

#[cfg(feature = "torque_base")]
pub type __map_value_compare_fn_pair_const_fn_Symbol_less =
    __map_value_compare<Option<unsafe fn(*mut *const i8) -> bool>, pair_const_fn_Symbol, __Cr_less_8c751>;

pub type __map_value_compare_const_string_3438 =
    __map_value_compare<basic_string<i8>, pair_const_string_const_string, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_const_string_f21e =
    __map_value_compare<basic_string<i8>, pair_const_string_MeasureUnit, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_const_u8_ptr_d6f8 =
    __map_value_compare<*const u8, pair<*const u8, *mut PageMemoryRegion>, __Cr_less_755af<*const u8>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_const_u8_ptr_f21f =
    __map_value_compare<*const u8, pair<*const u8, *mut PageMemoryRegion>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_180b = __map_value_compare<
    *const AstRawString,
    pair<*const AstRawString, *const SourceTextModuleDescriptor_Entry>,
    __Cr_less_755af<*const AstRawString>,
>;

#[cfg(feature = "v8")]
pub type __map_value_compare_dde4 = __map_value_compare<
    *const AstRawString,
    pair<*const AstRawString, *const SourceTextModuleDescriptor_Entry>,
    __Cr_less_8c751,
>;

#[cfg(feature = "v8")]
pub type __map_value_compare_fe28 = __map_value_compare<
    *const AstRawString,
    pair<*const AstRawString, *const SourceTextModuleDescriptor_Entry>,
    SourceTextModuleDescriptor_AstRawStringComparer,
>;

#[cfg(feature = "v8")]
pub type __map_value_compare_5302 = __map_value_compare<*const AstRawString, pair_e2bc, ImportAttributesKeyComparer>;

#[cfg(feature = "v8")]
pub type __map_value_compare_c6e9 = __map_value_compare<
    *const AstRawString,
    pair<*const AstRawString, *mut SourceTextModuleDescriptor_Entry>,
    SourceTextModuleDescriptor_AstRawStringComparer,
>;

#[cfg(feature = "torque_base")]
pub type __map_value_compare_060f =
    __map_value_compare<*const ExternMacro, pair_const_ExternMacro_ptr_string, __Cr_less_755af<*const ExternMacro>>;

#[cfg(feature = "torque_base")]
pub type __map_value_compare_9c07 =
    __map_value_compare<*const ExternMacro, pair_const_ExternMacro_ptr_string, __Cr_less_8c751>;

pub type __map_value_compare_void_ptr_ptr_2ec4 = __map_value_compare<
    *mut *const rt::c_void,
    pair<*mut *const rt::c_void, *mut u8>,
    __Cr_less_755af<*mut *const rt::c_void>,
>;

pub type __map_value_compare_void_ptr_ptr_7f4f =
    __map_value_compare<*mut *const rt::c_void, pair<*mut *const rt::c_void, *mut u8>, __Cr_less_8c751>;

#[cfg(feature = "cctest")]
pub type __map_value_compare_const_void_ptr_ecd6 = __map_value_compare<
    *const rt::c_void,
    pair<*const rt::c_void, SamplingTestHelper_CodeEventEntry>,
    __Cr_less_755af<*const rt::c_void>,
>;

#[cfg(feature = "cctest")]
pub type __map_value_compare_const_void_ptr_ea4b =
    __map_value_compare<*const rt::c_void, pair<*const rt::c_void, SamplingTestHelper_CodeEventEntry>, __Cr_less_8c751>;

#[cfg(feature = "testing")]
pub type __map_value_compare_const_void_ptr_553e = __map_value_compare<
    *const rt::c_void,
    pair<*const rt::c_void, MockObjectState>,
    __Cr_less_755af<*const rt::c_void>,
>;

#[cfg(feature = "testing")]
pub type __map_value_compare_const_void_ptr_8750 =
    __map_value_compare<*const rt::c_void, pair<*const rt::c_void, MockObjectState>, __Cr_less_8c751>;

pub type __map_value_compare_f64_6a9c =
    __map_value_compare<f64, pair<f64, __Cr_unique_ptr_Task_abff1>, __Cr_less_755af<f64>>;

pub type __map_value_compare_f64_pair_const_f64_u32_less_f64 =
    __map_value_compare<f64, pair<f64, u32>, __Cr_less_755af<f64>>;

pub type __map_value_compare_f64_pair_const_f64_u32_less = __map_value_compare<f64, pair<f64, u32>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_i32_edf9 =
    __map_value_compare<i32, pair<i32, MaglevGraphBuilder_OsrPrewalk_OsrScopeState>, __Cr_less_755af<i32>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_i32_2fa5 =
    __map_value_compare<i32, pair<i32, MaglevGraphBuilder_OsrPrewalk_OsrScopeState>, __Cr_less_8c751>;

#[cfg(feature = "benchmarks")]
pub type __map_value_compare_i32_a547 =
    __map_value_compare<i32, pair<i32, BenchmarkReporter_PerFamilyRunReports>, __Cr_less_755af<i32>>;

#[cfg(feature = "benchmarks")]
pub type __map_value_compare_i32_845e =
    __map_value_compare<i32, pair<i32, BenchmarkReporter_PerFamilyRunReports>, __Cr_less_8c751>;

#[cfg(feature = "unittests")]
pub type __map_value_compare_i32_c712 = __map_value_compare<i32, pair<i32, *const Instruction>, __Cr_less_755af<i32>>;

#[cfg(feature = "testing")]
pub type __map_value_compare_i32_1221 = __map_value_compare<i32, pair_const_i32_deb7, __Cr_less_755af<i32>>;

#[cfg(feature = "testing")]
pub type __map_value_compare_i32_16a8 = __map_value_compare<i32, pair_const_i32_deb7, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_i32_c615 = __map_value_compare<i32, pair<i32, Stack_Segment>, __Cr_less_755af<i32>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_i32_pair_const_i32_Segment_less =
    __map_value_compare<i32, pair<i32, Stack_Segment>, __Cr_less_8c751>;

pub type __map_value_compare_i32_pair_const_i32_i32_less_i32 =
    __map_value_compare<i32, pair<i32, i32>, __Cr_less_755af<i32>>;

impl<_Key: Copy, T: Copy> __map_value_compare<_Key, pair<_Key, T>, __Cr_less_755af<_Key>> {
    #[inline]
    pub unsafe fn __Cr_op_assign_T_04567(this: *mut Self, p1: *const Self) -> *mut Self {
        __Cr_less_755af::<_Key>::__Cr_op_assign_T_b9525(
            this as *mut __Cr_less_755af<_Key>,
            __Cr_less_755af::<_Key> { _empty: 0, _of: std::marker::PhantomData },
        );
        this
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_T_696b5(this: *mut Self, p1: *mut Self) -> *mut Self {
        __Cr_less_755af::<_Key>::__Cr_op_assign_T_73195(
            this as *mut __Cr_less_755af<_Key>,
            __Cr_less_755af::<_Key> { _empty: 0, _of: std::marker::PhantomData },
        );
        this
    }

    #[inline]
    pub unsafe fn swap(this: *mut Self, __y: *mut Self) {
        __Cr_swap_T_T_41_33367::<_Key>(this as *mut __Cr_less_755af<_Key>, __y as *mut __Cr_less_755af<_Key>);
    }
}

pub type __map_value_compare_i32_pair_const_i32_i32_less = __map_value_compare<i32, pair<i32, i32>, __Cr_less_8c751>;

pub type __map_value_compare_i32_ae81 = __map_value_compare<i32, pair_const_i32_string, __Cr_less_755af<i32>>;

pub type __map_value_compare_i32_pair_const_i32_string_less =
    __map_value_compare<i32, pair_const_i32_string, __Cr_less_8c751>;

#[cfg(feature = "torque_base")]
pub type __map_value_compare_i32_a760 =
    __map_value_compare<i32, pair<i32, unique_ptr_InstanceTypeTree>, __Cr_less_755af<i32>>;

pub type __map_value_compare_i32_55cb = __map_value_compare<i32, pair<i32, unordered_set_i32>, __Cr_less_755af<i32>>;

pub type __map_value_compare_i32_8e4f = __map_value_compare<i32, pair<i32, unordered_set_i32>, __Cr_less_8c751>;

#[cfg(feature = "testing")]
pub type __map_value_compare_i32_aee4 =
    __map_value_compare<i32, pair<i32, vector_Global_Context>, __Cr_less_755af<i32>>;

#[cfg(feature = "testing")]
pub type __map_value_compare_i32_5f8b = __map_value_compare<i32, pair<i32, vector_Global_Context>, __Cr_less_8c751>;

pub type __map_value_compare_i32_pair_const_i32_u32_less_i32 =
    __map_value_compare<i32, pair<i32, u32>, __Cr_less_755af<i32>>;

pub type __map_value_compare_i32_pair_const_i32_u32_less = __map_value_compare<i32, pair<i32, u32>, __Cr_less_8c751>;

pub type __map_value_compare_i32_4b36 = __map_value_compare<i32, pair<i32, usize>, __Cr_less_755af<i32>>;

pub type __map_value_compare_i32_pair_const_i32_usize_less =
    __map_value_compare<i32, pair<i32, usize>, __Cr_less_8c751>;

#[cfg(feature = "unittests")]
pub type __map_value_compare_i32_b421 = __map_value_compare<i32, pair_const_i32_MoveOnlyType_i32, __Cr_less_755af<i32>>;

#[cfg(feature = "unittests")]
pub type __map_value_compare_i32_dc6a = __map_value_compare<i32, pair_const_i32_MoveOnlyType_i32, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_i32_5747 = __map_value_compare<i32, pair<i32, *mut CaseClause>, __Cr_less_755af<i32>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_i32_b6d2 = __map_value_compare<i32, pair<i32, *mut CaseClause>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_i32_b0e4 = __map_value_compare<i32, pair_const_i32_Handle_Script, __Cr_less_755af<i32>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_i32_749e = __map_value_compare<i32, pair_const_i32_Handle_Script, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_i32_b5cc =
    __map_value_compare<i32, pair<i32, JumpOptimizationInfo_JumpInfo>, __Cr_less_755af<i32>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_i32_pair_const_i32_JumpInfo_less =
    __map_value_compare<i32, pair<i32, JumpOptimizationInfo_JumpInfo>, __Cr_less_8c751>;

#[cfg(feature = "unittests")]
pub type __map_value_compare_i32_6246 = __map_value_compare<i32, pair<i32, *mut MutablePage>, __Cr_less_755af<i32>>;

#[cfg(feature = "unittests")]
pub type __map_value_compare_i32_34e6 = __map_value_compare<i32, pair<i32, *mut MutablePage>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_i32_658e = __map_value_compare<i32, pair_const_i32_5ad5, __Cr_less_755af<i32>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_i32_2bbf = __map_value_compare<i32, pair_const_i32_5ad5, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_i32_de4e = __map_value_compare<i32, pair<i32, *mut BasicBlock>, __Cr_less_755af<i32>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_i32_9473 = __map_value_compare<i32, pair<i32, *mut BasicBlock>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_i32_d0bc =
    __map_value_compare<i32, pair<i32, *mut BytecodeGraphBuilder_Environment>, __Cr_less_755af<i32>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_i32_74e2 =
    __map_value_compare<i32, pair<i32, *mut BytecodeGraphBuilder_Environment>, __Cr_less_8c751>;

#[cfg(feature = "unittests")]
pub type __map_value_compare_i32_a580 = __map_value_compare<i32, pair<i32, Constant>, __Cr_less_755af<i32>>;

#[cfg(feature = "unittests")]
pub type __map_value_compare_i32_pair_const_i32_Constant_less =
    __map_value_compare<i32, pair<i32, Constant>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_i32_5495 =
    __map_value_compare<i32, pair<i32, *mut InductionVariable>, __Cr_less_755af<i32>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_i32_b76b = __map_value_compare<i32, pair<i32, *mut InductionVariable>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_i32_0ead = __map_value_compare<i32, pair_const_i32_cecd, __Cr_less_755af<i32>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_i32_984d = __map_value_compare<i32, pair_const_i32_cecd, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_i32_44ca =
    __map_value_compare<i32, pair<i32, *mut RegisterAllocationData_PhiMapValue>, __Cr_less_755af<i32>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_i32_580c =
    __map_value_compare<i32, pair<i32, *mut RegisterAllocationData_PhiMapValue>, __Cr_less_8c751>;

#[cfg(feature = "unittests")]
pub type __map_value_compare_i32_f508 = __map_value_compare<i32, pair<i32, *mut Block>, __Cr_less_755af<i32>>;

#[cfg(feature = "unittests")]
pub type __map_value_compare_i32_c31f = __map_value_compare<i32, pair<i32, *mut Block>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_i32_5f2c = __map_value_compare<i32, pair<i32, ContextScopeInfo>, __Cr_less_755af<i32>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_i32_72c5 = __map_value_compare<i32, pair<i32, ContextScopeInfo>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_i32_7ed2 = __map_value_compare<i32, pair<i32, *mut Int32Constant>, __Cr_less_755af<i32>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_i32_a15e = __map_value_compare<i32, pair<i32, *mut Int32Constant>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_i32_7e34 = __map_value_compare<i32, pair<i32, *mut SmiConstant>, __Cr_less_755af<i32>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_i32_b74a = __map_value_compare<i32, pair<i32, *mut SmiConstant>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_i32_241a =
    __map_value_compare<i32, pair<i32, *mut TaggedIndexConstant>, __Cr_less_755af<i32>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_i32_226a = __map_value_compare<i32, pair<i32, *mut TaggedIndexConstant>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_i32_9227 =
    __map_value_compare<i32, pair<i32, V8ConsoleMessageStorage_PerContextData>, __Cr_less_755af<i32>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_i32_d844 =
    __map_value_compare<i32, pair<i32, V8ConsoleMessageStorage_PerContextData>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_i32_d5c7 =
    __map_value_compare<i32, pair<i32, *mut V8InspectorSessionImpl>, __Cr_less_755af<i32>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_i32_ff67 =
    __map_value_compare<i32, pair<i32, *mut V8InspectorSessionImpl>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_isize_5038 =
    __map_value_compare<isize, pair<isize, unique_ptr_ProtocolPromiseHandler>, __Cr_less_755af<isize>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_isize_84b0 =
    __map_value_compare<isize, pair<isize, unique_ptr_ProtocolPromiseHandler>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_isize_f214 =
    __map_value_compare<isize, pair<isize, *mut IntPtrConstant>, __Cr_less_755af<isize>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_isize_3fd1 = __map_value_compare<isize, pair<isize, *mut IntPtrConstant>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_ddad =
    __map_value_compare<pair<i32, String16>, pair_const_pair_i32_String16_f64, less_pair_i32_String16>;

#[cfg(feature = "v8")]
pub type __map_value_compare_2142 =
    __map_value_compare<pair<i32, String16>, pair_const_pair_i32_String16_f64, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_f779 =
    __map_value_compare<pair<i32, String16>, pair_const_pair_i32_String16_i32, less_pair_i32_String16>;

#[cfg(feature = "v8")]
pub type __map_value_compare_3043 =
    __map_value_compare<pair<i32, String16>, pair_const_pair_i32_String16_i32, __Cr_less_8c751>;

pub type __map_value_compare_pair_isize_isize_a178 =
    __map_value_compare<pair<isize, isize>, pair_const_pair_isize_isize_i32, less_pair_isize_isize>;

pub type __map_value_compare_pair_isize_isize_db8e =
    __map_value_compare<pair<isize, isize>, pair_const_pair_isize_isize_i32, __Cr_less_8c751>;

#[cfg(feature = "shell")]
pub type __map_value_compare_9f9d =
    __map_value_compare<pair_const_string_i32, pair_9589, __Cr_less_755af<pair_const_string_i32>>;

#[cfg(feature = "shell")]
pub type __map_value_compare_af3b = __map_value_compare<pair_const_string_i32, pair_9589, __Cr_less_8c751>;

#[cfg(feature = "shell")]
pub type __map_value_compare_b414 =
    __map_value_compare<pair_const_string_i32, pair_4c43, __Cr_less_755af<pair_const_string_i32>>;

#[cfg(feature = "shell")]
pub type __map_value_compare_ed91 = __map_value_compare<pair_const_string_i32, pair_4c43, __Cr_less_8c751>;

#[cfg(feature = "shell")]
pub type __map_value_compare_f7b6 = __map_value_compare<
    pair_const_string_i32,
    pair<pair_const_string_i32, unique_ptr_CachedData>,
    __Cr_less_755af<pair_const_string_i32>,
>;

#[cfg(feature = "shell")]
pub type __map_value_compare_7fdd =
    __map_value_compare<pair_const_string_i32, pair<pair_const_string_i32, unique_ptr_CachedData>, __Cr_less_8c751>;

pub type __map_value_compare_pair_usize_usize_4e11 =
    __map_value_compare<pair<usize, usize>, pair_const_pair_usize_usize_bool, less_pair_usize_usize>;

pub type __map_value_compare_pair_usize_usize_9346 =
    __map_value_compare<pair<usize, usize>, pair_const_pair_usize_usize_bool, __Cr_less_8c751>;

pub type __map_value_compare_pair_usize_usize_002d =
    __map_value_compare<pair<usize, usize>, pair_const_pair_usize_usize_u32, less_pair_usize_usize>;

pub type __map_value_compare_pair_usize_usize_0008 =
    __map_value_compare<pair<usize, usize>, pair_const_pair_usize_usize_u32, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_aca3 = __map_value_compare<pair<*mut Node, usize>, pair_265f, less_pair_Node_ptr_usize>;

#[cfg(feature = "v8")]
pub type __map_value_compare_eac0 = __map_value_compare<pair<*mut Node, usize>, pair_265f, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_4dad = __map_value_compare<pair<*mut Node, usize>, pair_a2f2, less_pair_Node_ptr_usize>;

#[cfg(feature = "v8")]
pub type __map_value_compare_e873 = __map_value_compare<pair<*mut Node, usize>, pair_a2f2, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_7bdf =
    __map_value_compare<pair<*mut ParallelMove, InstructionOperand>, pair_fa6c, DelayedInsertionMapCompare>;

#[cfg(feature = "shell")]
pub type __map_value_compare_dab2 =
    __map_value_compare<shared_ptr<Worker>, pair_ef31, __Cr_less_755af<shared_ptr<Worker>>>;

#[cfg(feature = "shell")]
pub type __map_value_compare_ce66 = __map_value_compare<shared_ptr<Worker>, pair_ef31, __Cr_less_8c751>;

#[cfg(feature = "cctest")]
pub type __map_value_compare_string_ed35 =
    __map_value_compare<basic_string<i8>, pair_const_string_CcTest_ptr, __Cr_less_755af<basic_string<i8>>>;

#[cfg(feature = "cctest")]
pub type __map_value_compare_string_733e =
    __map_value_compare<basic_string<i8>, pair_const_string_CcTest_ptr, __Cr_less_8c751>;

#[cfg(feature = "benchmarks")]
pub type __map_value_compare_string_cf6a =
    __map_value_compare<basic_string<i8>, pair_const_string_CounterStat, __Cr_less_755af<basic_string<i8>>>;

#[cfg(feature = "benchmarks")]
pub type __map_value_compare_string_8b5f =
    __map_value_compare<basic_string<i8>, pair_const_string_CounterStat, __Cr_less_8c751>;

#[cfg(feature = "unittests")]
pub type __map_value_compare_string_f113 =
    __map_value_compare<basic_string<i8>, pair_const_string_Value, __Cr_less_755af<basic_string<i8>>>;

#[cfg(feature = "unittests")]
pub type __map_value_compare_string_9c54 =
    __map_value_compare<basic_string<i8>, pair_const_string_Value, __Cr_less_8c751>;

#[cfg(feature = "benchmarks")]
pub type __map_value_compare_string_7a42 =
    __map_value_compare<basic_string<i8>, pair_const_string_Counter, __Cr_less_755af<basic_string<i8>>>;

#[cfg(feature = "benchmarks")]
pub type __map_value_compare_string_f50e =
    __map_value_compare<basic_string<i8>, pair_const_string_Counter, __Cr_less_8c751>;

#[cfg(feature = "torque_base")]
pub type __map_value_compare_string_b5f7 =
    __map_value_compare<basic_string<i8>, pair_const_string_8989, __Cr_less_755af<basic_string<i8>>>;

#[cfg(feature = "torque_base")]
pub type __map_value_compare_string_cc81 =
    __map_value_compare<basic_string<i8>, pair_const_string_8989, __Cr_less_8c751>;

#[cfg(feature = "torque_base")]
pub type __map_value_compare_string_538b =
    __map_value_compare<basic_string<i8>, pair_const_string_61c3, __Cr_less_755af<basic_string<i8>>>;

#[cfg(feature = "torque_base")]
pub type __map_value_compare_string_6aaa =
    __map_value_compare<basic_string<i8>, pair_const_string_61c3, __Cr_less_8c751>;

#[cfg(feature = "torque_base")]
pub type __map_value_compare_string_29c7 =
    __map_value_compare<basic_string<i8>, pair_const_string_const_ClassType_ptr, __Cr_less_755af<basic_string<i8>>>;

#[cfg(feature = "torque_base")]
pub type __map_value_compare_string_761a =
    __map_value_compare<basic_string<i8>, pair_const_string_const_ClassType_ptr, __Cr_less_8c751>;

pub type __map_value_compare_string_9b2f =
    __map_value_compare<basic_string<i8>, pair_const_string_i32, __Cr_less_755af<basic_string<i8>>>;

pub type __map_value_compare_string_e15c =
    __map_value_compare<basic_string<i8>, pair_const_string_i32, __Cr_less_8c751>;

#[cfg(feature = "redline")]
pub type __map_value_compare_string_3c3c =
    __map_value_compare<basic_string<i8>, __Cr_pair_const_string_Entry_2a43b, __Cr_less_755af<basic_string<i8>>>;

#[cfg(feature = "redline")]
pub type __map_value_compare_string_514d =
    __map_value_compare<basic_string<i8>, __Cr_pair_const_string_Entry_2a43b, __Cr_less_8c751>;

#[cfg(feature = "redline")]
pub type __map_value_compare_string_3eb0 =
    __map_value_compare<basic_string<i8>, __Cr_pair_const_string_Entry_cdd78, __Cr_less_755af<basic_string<i8>>>;

#[cfg(feature = "redline")]
pub type __map_value_compare_string_acd6 =
    __map_value_compare<basic_string<i8>, __Cr_pair_const_string_Entry_cdd78, __Cr_less_8c751>;

#[cfg(feature = "redline")]
pub type __map_value_compare_string_f310 =
    __map_value_compare<basic_string<i8>, __Cr_pair_const_string_Entry_90ce0, __Cr_less_755af<basic_string<i8>>>;

#[cfg(feature = "redline")]
pub type __map_value_compare_string_43ab =
    __map_value_compare<basic_string<i8>, __Cr_pair_const_string_Entry_90ce0, __Cr_less_8c751>;

pub type __map_value_compare_string_eea0 =
    __map_value_compare<basic_string<i8>, pair_const_string_map_string_usize, __Cr_less_755af<basic_string<i8>>>;

pub type __map_value_compare_string_5ac0 =
    __map_value_compare<basic_string<i8>, pair_const_string_map_string_usize, __Cr_less_8c751>;

#[cfg(feature = "torque_base")]
pub type __map_value_compare_string_8eef =
    __map_value_compare<basic_string<i8>, pair_const_string_2a2a, __Cr_less_755af<basic_string<i8>>>;

#[cfg(feature = "torque_base")]
pub type __map_value_compare_string_23c1 =
    __map_value_compare<basic_string<i8>, pair_const_string_2a2a, __Cr_less_8c751>;

pub type __map_value_compare_string_986c =
    __map_value_compare<basic_string<i8>, pair_const_string_pair_usize_usize, __Cr_less_755af<basic_string<i8>>>;

pub type __map_value_compare_string_b18e =
    __map_value_compare<basic_string<i8>, pair_const_string_pair_usize_usize, __Cr_less_8c751>;

#[cfg(feature = "torque_base")]
pub type __map_value_compare_string_fdd5 =
    __map_value_compare<basic_string<i8>, pair_const_string_ab2a, __Cr_less_755af<basic_string<i8>>>;

#[cfg(feature = "torque_base")]
pub type __map_value_compare_string_2995 =
    __map_value_compare<basic_string<i8>, pair_const_string_ab2a, __Cr_less_8c751>;

pub type __map_value_compare_string_a718 =
    __map_value_compare<basic_string<i8>, pair_const_string_const_string, __Cr_less_755af<basic_string<i8>>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_string_c961 =
    __map_value_compare<basic_string<i8>, pair_const_string_unique_ptr_Calendar, __Cr_less_755af<basic_string<i8>>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_string_1227 =
    __map_value_compare<basic_string<i8>, pair_const_string_unique_ptr_Calendar, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_string_d562 =
    __map_value_compare<basic_string<i8>, pair_const_string_d470, __Cr_less_755af<basic_string<i8>>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_string_627b =
    __map_value_compare<basic_string<i8>, pair_const_string_d470, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_string_7a73 =
    __map_value_compare<basic_string<i8>, pair_const_string_efc8, __Cr_less_755af<basic_string<i8>>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_string_19b6 =
    __map_value_compare<basic_string<i8>, pair_const_string_efc8, __Cr_less_8c751>;

pub type __map_value_compare_string_fd27 =
    __map_value_compare<basic_string<i8>, pair_const_string_9b1d, __Cr_less_755af<basic_string<i8>>>;

pub type __map_value_compare_string_f072 =
    __map_value_compare<basic_string<i8>, pair_const_string_9b1d, __Cr_less_8c751>;

pub type __map_value_compare_string_e632 =
    __map_value_compare<basic_string<i8>, pair_const_string_4bbf, __Cr_less_8c751>;

#[cfg(feature = "unittests")]
pub type __map_value_compare_string_f17d =
    __map_value_compare<basic_string<i8>, pair_const_string_5cdf, __Cr_less_755af<basic_string<i8>>>;

#[cfg(feature = "unittests")]
pub type __map_value_compare_string_0b4d =
    __map_value_compare<basic_string<i8>, pair_const_string_5cdf, __Cr_less_8c751>;

#[cfg(feature = "torque_base")]
pub type __map_value_compare_string_00d1 =
    __map_value_compare<basic_string<i8>, pair_const_string_7ce9, __Cr_less_755af<basic_string<i8>>>;

#[cfg(feature = "torque_base")]
pub type __map_value_compare_string_5588 =
    __map_value_compare<basic_string<i8>, pair_const_string_7ce9, __Cr_less_8c751>;

#[cfg(feature = "redline")]
pub type __map_value_compare_string_fbc7 =
    __map_value_compare<basic_string<i8>, pair_const_string_vector_Hit, __Cr_less_755af<basic_string<i8>>>;

#[cfg(feature = "redline")]
pub type __map_value_compare_string_c344 =
    __map_value_compare<basic_string<i8>, pair_const_string_vector_Hit, __Cr_less_8c751>;

#[cfg(feature = "testing")]
pub type __map_value_compare_string_f468 =
    __map_value_compare<basic_string<i8>, pair_const_string_fc4f, __Cr_less_755af<basic_string<i8>>>;

#[cfg(feature = "testing")]
pub type __map_value_compare_string_acc3 =
    __map_value_compare<basic_string<i8>, pair_const_string_fc4f, __Cr_less_8c751>;

pub type __map_value_compare_string_5332 =
    __map_value_compare<basic_string<i8>, pair_const_string_usize, __Cr_less_755af<basic_string<i8>>>;

pub type __map_value_compare_string_2888 =
    __map_value_compare<basic_string<i8>, pair_const_string_usize, __Cr_less_8c751>;

#[cfg(feature = "unittests")]
pub type __map_value_compare_string_6397 =
    __map_value_compare<basic_string<i8>, pair_const_string_ExportSnapshot, __Cr_less_755af<basic_string<i8>>>;

#[cfg(feature = "unittests")]
pub type __map_value_compare_string_0e1e =
    __map_value_compare<basic_string<i8>, pair_const_string_ExportSnapshot, __Cr_less_8c751>;

#[cfg(feature = "unittests")]
pub type __map_value_compare_string_3fd5 =
    __map_value_compare<basic_string<i8>, pair_const_string_Global_Module, __Cr_less_755af<basic_string<i8>>>;

#[cfg(feature = "unittests")]
pub type __map_value_compare_string_a5b3 =
    __map_value_compare<basic_string<i8>, pair_const_string_Global_Module, __Cr_less_8c751>;

pub type __map_value_compare_string_b7af =
    __map_value_compare<basic_string<i8>, pair_const_string_TimeTicks, __Cr_less_755af<basic_string<i8>>>;

pub type __map_value_compare_string_f743 =
    __map_value_compare<basic_string<i8>, pair_const_string_TimeTicks, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_string_8e92 =
    __map_value_compare<basic_string<i8>, pair_const_string_OrderedStats, __Cr_less_755af<basic_string<i8>>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_string_9385 =
    __map_value_compare<basic_string<i8>, pair_const_string_OrderedStats, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_string_58b3 =
    __map_value_compare<basic_string<i8>, pair_const_string_PhaseStats, __Cr_less_755af<basic_string<i8>>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_string_dfac =
    __map_value_compare<basic_string<i8>, pair_const_string_PhaseStats, __Cr_less_8c751>;

#[cfg(feature = "cctest")]
pub type __map_value_compare_string_407b =
    __map_value_compare<basic_string<i8>, pair_const_string_SymbolInfo, __Cr_less_755af<basic_string<i8>>>;

#[cfg(feature = "cctest")]
pub type __map_value_compare_string_7444 =
    __map_value_compare<basic_string<i8>, pair_const_string_SymbolInfo, __Cr_less_8c751>;

#[cfg(feature = "unittests")]
pub type __map_value_compare_string_515c =
    __map_value_compare<basic_string<i8>, pair_const_string_CapturedOperation, __Cr_less_755af<basic_string<i8>>>;

#[cfg(feature = "unittests")]
pub type __map_value_compare_string_91a7 =
    __map_value_compare<basic_string<i8>, pair_const_string_CapturedOperation, __Cr_less_8c751>;

#[cfg(feature = "torque_base")]
pub type __map_value_compare_string_344c =
    __map_value_compare<basic_string<i8>, pair_const_string_3e97, __Cr_less_755af<basic_string<i8>>>;

#[cfg(feature = "torque_base")]
pub type __map_value_compare_string_498f =
    __map_value_compare<basic_string<i8>, pair_const_string_3e97, __Cr_less_8c751>;

#[cfg(feature = "torque_base")]
pub type __map_value_compare_string_8ea6 =
    __map_value_compare<basic_string<i8>, pair_const_string_LocalValue, __Cr_less_755af<basic_string<i8>>>;

#[cfg(feature = "torque_base")]
pub type __map_value_compare_string_9c77 =
    __map_value_compare<basic_string<i8>, pair_const_string_LocalValue, __Cr_less_8c751>;

#[cfg(feature = "torque_base")]
pub type __map_value_compare_string_8353 =
    __map_value_compare<basic_string<i8>, pair_const_string_SourceId, __Cr_less_755af<basic_string<i8>>>;

#[cfg(feature = "torque_base")]
pub type __map_value_compare_string_b321 =
    __map_value_compare<basic_string<i8>, pair_const_string_SourceId, __Cr_less_8c751>;

#[cfg(feature = "torque_base")]
pub type __map_value_compare_string_e320 =
    __map_value_compare<basic_string<i8>, pair_const_string_SourcePosition, __Cr_less_755af<basic_string<i8>>>;

#[cfg(feature = "torque_base")]
pub type __map_value_compare_string_05f4 =
    __map_value_compare<basic_string<i8>, pair_const_string_SourcePosition, __Cr_less_8c751>;

#[cfg(feature = "torque_base")]
pub type __map_value_compare_string_8db9 =
    __map_value_compare<basic_string<i8>, pair_const_string_Symbol, __Cr_less_755af<basic_string<i8>>>;

#[cfg(feature = "torque_base")]
pub type __map_value_compare_string_1cdc =
    __map_value_compare<basic_string<i8>, pair_const_string_Symbol, __Cr_less_8c751>;

#[cfg(feature = "torque_base")]
pub type __map_value_compare_string_2702 =
    __map_value_compare<basic_string<i8>, pair_const_string_VisitResult, __Cr_less_755af<basic_string<i8>>>;

#[cfg(feature = "torque_base")]
pub type __map_value_compare_string_b011 =
    __map_value_compare<basic_string<i8>, pair_const_string_VisitResult, __Cr_less_8c751>;

#[cfg(feature = "torque_base")]
pub type __map_value_compare_string_ece2 =
    __map_value_compare<basic_string<i8>, pair_const_string_JsonValue, __Cr_less_755af<basic_string<i8>>>;

#[cfg(feature = "torque_base")]
pub type __map_value_compare_string_5280 =
    __map_value_compare<basic_string<i8>, pair_const_string_JsonValue, __Cr_less_8c751>;

#[cfg(feature = "unittests")]
pub type __map_value_compare_string_54a2 =
    __map_value_compare<basic_string<i8>, pair_const_string_CanonicalTypeIndex, __Cr_less_755af<basic_string<i8>>>;

#[cfg(feature = "unittests")]
pub type __map_value_compare_string_e9a3 =
    __map_value_compare<basic_string<i8>, pair_const_string_CanonicalTypeIndex, __Cr_less_8c751>;

pub type __map_value_compare_string_view_a81d =
    __map_value_compare<basic_string_view<i8, char_traits_i8>, pair_const_string_view_i32, less_string_view>;

pub type __map_value_compare_string_view_de5c =
    __map_value_compare<basic_string_view<i8, char_traits_i8>, pair_const_string_view_i32, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_dbf7 = __map_value_compare<
    tuple_SlotKind_i32_const_void_ptr,
    pair<tuple_SlotKind_i32_const_void_ptr, i32>,
    __Cr_less_755af<tuple_SlotKind_i32_const_void_ptr>,
>;

#[cfg(feature = "v8")]
pub type __map_value_compare_a8c2 = __map_value_compare<
    tuple_SlotKind_i32_const_void_ptr,
    pair<tuple_SlotKind_i32_const_void_ptr, i32>,
    __Cr_less_8c751,
>;

#[cfg(feature = "testing")]
pub type __map_value_compare_vector_u16_9a0b =
    __map_value_compare<vector_u16, pair_const_vector_u16_Global_Module, __Cr_less_755af<vector_u16>>;

#[cfg(feature = "testing")]
pub type __map_value_compare_vector_u16_d080 =
    __map_value_compare<vector_u16, pair_const_vector_u16_Global_Module, __Cr_less_8c751>;

pub type __map_value_compare_u8_pair_const_u8_u8_less_u8 = __map_value_compare<u8, pair<u8, u8>, __Cr_less_755af<u8>>;

pub type __map_value_compare_u8_pair_const_u8_u8_less = __map_value_compare<u8, pair<u8, u8>, __Cr_less_8c751>;

pub type __map_value_compare_u32_pair_const_u32_bool_less_u32 =
    __map_value_compare<u32, pair<u32, bool>, __Cr_less_755af<u32>>;

pub type __map_value_compare_u32_pair_const_u32_bool_less = __map_value_compare<u32, pair<u32, bool>, __Cr_less_8c751>;

pub type __map_value_compare_u32_pair_const_u32_i32_less_u32 =
    __map_value_compare<u32, pair<u32, i32>, __Cr_less_755af<u32>>;

pub type __map_value_compare_u32_pair_const_u32_i32_less = __map_value_compare<u32, pair<u32, i32>, __Cr_less_8c751>;

#[cfg(feature = "mksnapshot")]
pub type __map_value_compare_u32_477f = __map_value_compare<u32, pair<u32, list_RootIndex>, __Cr_less_755af<u32>>;

#[cfg(feature = "mksnapshot")]
pub type __map_value_compare_u32_99f2 = __map_value_compare<u32, pair<u32, list_RootIndex>, __Cr_less_8c751>;

pub type __map_value_compare_u32_2521 = __map_value_compare<u32, pair_const_u32_string, __Cr_less_755af<u32>>;

pub type __map_value_compare_u32_pair_const_u32_string_less =
    __map_value_compare<u32, pair_const_u32_string, __Cr_less_8c751>;

pub type __map_value_compare_u32_731c = __map_value_compare<u32, pair<u32, vector_pair_u32_u8>, __Cr_less_755af<u32>>;

pub type __map_value_compare_u32_8433 = __map_value_compare<u32, pair<u32, vector_pair_u32_u8>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_u32_88bb =
    __map_value_compare<u32, pair<u32, vector_pair_u32_CallTargetVector>, __Cr_less_755af<u32>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_u32_b776 =
    __map_value_compare<u32, pair<u32, vector_pair_u32_CallTargetVector>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_u32_88e2 =
    __map_value_compare<u32, pair<u32, vector_UniqueArray_i8>, __Cr_less_755af<u32>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_u32_c43e = __map_value_compare<u32, pair<u32, vector_UniqueArray_i8>, __Cr_less_8c751>;

pub type __map_value_compare_u32_pair_const_u32_u32_less_u32 =
    __map_value_compare<u32, pair<u32, u32>, __Cr_less_755af<u32>>;

pub type __map_value_compare_u32_pair_const_u32_u32_less = __map_value_compare<u32, pair<u32, u32>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_u32_026d = __map_value_compare<u32, pair_const_u32_e47d, __Cr_less_755af<u32>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_u32_59e3 = __map_value_compare<u32, pair_const_u32_e47d, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_u32_450c = __map_value_compare<u32, pair<u32, *mut NodeObservation>, __Cr_less_755af<u32>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_u32_e5ba = __map_value_compare<u32, pair<u32, *mut NodeObservation>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_u32_3056 = __map_value_compare<u32, pair_const_u32_4915, __Cr_less_755af<u32>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_u32_47bc = __map_value_compare<u32, pair_const_u32_4915, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_u32_aa33 = __map_value_compare<u32, pair<u32, *mut Uint32Constant>, __Cr_less_755af<u32>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_u32_bf5c = __map_value_compare<u32, pair<u32, *mut Uint32Constant>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_u32_767e = __map_value_compare<u32, pair<u32, MovableLabel>, __Cr_less_755af<u32>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_u32_1de1 = __map_value_compare<u32, pair<u32, MovableLabel>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_u32_b15f = __map_value_compare<u32, pair_const_u32_NameMap, __Cr_less_755af<u32>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_u32_pair_const_u32_NameMap_less =
    __map_value_compare<u32, pair_const_u32_NameMap, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_u32_8540 = __map_value_compare<u32, pair<u32, CompilationPriority>, __Cr_less_755af<u32>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_u32_a98f = __map_value_compare<u32, pair<u32, CompilationPriority>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_u32_0f89 = __map_value_compare<u32, pair<u32, WireBytesRef>, __Cr_less_755af<u32>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_u32_40a2 = __map_value_compare<u32, pair<u32, WireBytesRef>, __Cr_less_8c751>;

pub type __map_value_compare_usize_60a3 = __map_value_compare<usize, pair<usize, bool>, __Cr_less_755af<usize>>;

pub type __map_value_compare_usize_pair_const_usize_bool_less =
    __map_value_compare<usize, pair<usize, bool>, __Cr_less_8c751>;

pub type __map_value_compare_usize_76fd = __map_value_compare<usize, pair<usize, i32>, __Cr_less_755af<usize>>;

pub type __map_value_compare_usize_pair_const_usize_i32_less =
    __map_value_compare<usize, pair<usize, i32>, __Cr_less_8c751>;

#[cfg(feature = "redline")]
pub type __map_value_compare_usize_f128 =
    __map_value_compare<usize, pair<usize, Fuzzer_SignatureInfo>, __Cr_less_755af<usize>>;

#[cfg(feature = "redline")]
pub type __map_value_compare_usize_ea94 =
    __map_value_compare<usize, pair<usize, Fuzzer_SignatureInfo>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_usize_a3ba = __map_value_compare<usize, pair_const_usize_0dee, __Cr_less_755af<usize>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_usize_8b61 = __map_value_compare<usize, pair_const_usize_0dee, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_usize_1003 =
    __map_value_compare<usize, pair<usize, unique_ptr_AllocationNode>, __Cr_less_755af<usize>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_usize_842e =
    __map_value_compare<usize, pair<usize, unique_ptr_AllocationNode>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_usize_cbf3 =
    __map_value_compare<usize, pair<usize, unique_ptr_WasmCode>, __Cr_less_755af<usize>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_usize_d1f2 = __map_value_compare<usize, pair<usize, unique_ptr_WasmCode>, __Cr_less_8c751>;

pub type __map_value_compare_usize_e81b =
    __map_value_compare<usize, pair<usize, vector_ElementOfImplCorpusType>, __Cr_less_755af<usize>>;

pub type __map_value_compare_usize_521d =
    __map_value_compare<usize, pair<usize, vector_ElementOfImplCorpusType>, __Cr_less_8c751>;

pub type __map_value_compare_usize_e4e9 = __map_value_compare<usize, pair<usize, u32>, __Cr_less_755af<usize>>;

pub type __map_value_compare_usize_pair_const_usize_u32_less =
    __map_value_compare<usize, pair<usize, u32>, __Cr_less_8c751>;

pub type __map_value_compare_usize_c96a = __map_value_compare<usize, pair<usize, usize>, __Cr_less_755af<usize>>;

pub type __map_value_compare_usize_2412 = __map_value_compare<usize, pair<usize, usize>, __Cr_less_8c751>;

#[cfg(feature = "unittests")]
pub type __map_value_compare_usize_9fd6 =
    __map_value_compare<usize, pair_const_usize_MoveOnlyType_usize, __Cr_less_755af<usize>>;

#[cfg(feature = "unittests")]
pub type __map_value_compare_usize_4429 =
    __map_value_compare<usize, pair_const_usize_MoveOnlyType_usize, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_usize_1453 =
    __map_value_compare<usize, pair<usize, AddressToTraceMap_RangeStack>, __Cr_less_755af<usize>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_usize_35e0 =
    __map_value_compare<usize, pair<usize, AddressToTraceMap_RangeStack>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_usize_564f =
    __map_value_compare<usize, pair<usize, InstructionStreamMap_CodeEntryMapInfo>, __Cr_less_755af<usize>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_usize_e9ea =
    __map_value_compare<usize, pair<usize, ThreadIsolation_JitAllocation>, __Cr_less_755af<usize>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_usize_0939 =
    __map_value_compare<usize, pair<usize, ThreadIsolation_JitAllocation>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_usize_a947 =
    __map_value_compare<usize, pair<usize, *mut ThreadIsolation_JitPage>, __Cr_less_755af<usize>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_usize_116c =
    __map_value_compare<usize, pair<usize, *mut ThreadIsolation_JitPage>, __Cr_less_8c751>;

pub type __map_value_compare_usize_9af6 =
    __map_value_compare<usize, pair<usize, WasmCodePointer>, __Cr_less_755af<usize>>;

pub type __map_value_compare_usize_bf4e = __map_value_compare<usize, pair<usize, WasmCodePointer>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_usize_d3a9 =
    __map_value_compare<usize, pair<usize, *mut Float64Constant>, __Cr_less_755af<usize>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_usize_72b6 =
    __map_value_compare<usize, pair<usize, *mut Float64Constant>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_usize_d03d =
    __map_value_compare<usize, pair<usize, *mut HeapConstant>, __Cr_less_755af<usize>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_usize_66a1 = __map_value_compare<usize, pair<usize, *mut HeapConstant>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_usize_57cc =
    __map_value_compare<usize, pair<usize, *mut HoleyFloat64Constant>, __Cr_less_755af<usize>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_usize_e4af =
    __map_value_compare<usize, pair<usize, *mut HoleyFloat64Constant>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_usize_dd84 =
    __map_value_compare<usize, pair<usize, *mut WasmCode>, __Cr_less_755af<usize>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_usize_eca2 = __map_value_compare<usize, pair<usize, *mut WasmCode>, __Cr_less_8c751>;

#[cfg(feature = "shell")]
pub type __map_value_compare_Isolate_ptr_55e8 = __map_value_compare<
    *mut Isolate,
    pair<*mut Isolate, pair_Global_Function_Global_Context>,
    __Cr_less_755af<*mut Isolate>,
>;

#[cfg(feature = "shell")]
pub type __map_value_compare_Isolate_ptr_771d =
    __map_value_compare<*mut Isolate, pair<*mut Isolate, pair_Global_Function_Global_Context>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_Isolate_ptr_2429 =
    __map_value_compare<*mut Isolate, pair_Isolate_ptr_3e0a, __Cr_less_755af<*mut Isolate>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_Isolate_ptr_9118 =
    __map_value_compare<*mut Isolate, pair_Isolate_ptr_3e0a, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_Isolate_ptr_3ead =
    __map_value_compare<*mut Isolate, pair<*mut Isolate, WasmCompileControls>, __Cr_less_755af<*mut Isolate>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_Isolate_ptr_6182 =
    __map_value_compare<*mut Isolate, pair<*mut Isolate, WasmCompileControls>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_Vector_const_u32_3f02 =
    __map_value_compare<base_Vector_d161b<u32>, pair_const_Vector_const_u32_Tree_ptr, CharacterClassStringLess>;

#[cfg(feature = "v8")]
pub type __map_value_compare_Isolate_ptr_6a27 = __map_value_compare<
    *mut crate::src::execution::isolate::Isolate,
    pair<*mut crate::src::execution::isolate::Isolate, FutexWaitList_HeadAndTail>,
    __Cr_less_755af<*mut crate::src::execution::isolate::Isolate>,
>;

#[cfg(feature = "v8")]
pub type __map_value_compare_Isolate_ptr_ebe2 = __map_value_compare<
    *mut crate::src::execution::isolate::Isolate,
    pair<*mut crate::src::execution::isolate::Isolate, FutexWaitList_HeadAndTail>,
    __Cr_less_8c751,
>;

#[cfg(feature = "v8")]
pub type __map_value_compare_Label_ptr_2af6 =
    __map_value_compare<*mut Label, pair<*mut Label, vector_i32>, __Cr_less_755af<*mut Label>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_Label_ptr_f92a =
    __map_value_compare<*mut Label, pair<*mut Label, vector_i32>, __Cr_less_8c751>;

#[cfg(feature = "unittests")]
pub type __map_value_compare_031b = __map_value_compare<MachineRepresentation, pair<u8, i32>, __Cr_less_755af<u8>>;

#[cfg(feature = "unittests")]
pub type __map_value_compare_b2bd = __map_value_compare<MachineRepresentation, pair<u8, i32>, __Cr_less_8c751>;

#[cfg(feature = "unittests")]
pub type __map_value_compare_64dd = __map_value_compare<
    MachineRepresentation,
    pair<MachineRepresentation, vector_AllocatedOperand>,
    __Cr_less_755af<u8>,
>;

#[cfg(feature = "unittests")]
pub type __map_value_compare_62c0 =
    __map_value_compare<MachineRepresentation, pair<MachineRepresentation, vector_AllocatedOperand>, __Cr_less_8c751>;

#[cfg(feature = "unittests")]
pub type __map_value_compare_1076 = __map_value_compare<
    MachineRepresentation,
    pair<MachineRepresentation, vector_ConstantOperand>,
    __Cr_less_755af<u8>,
>;

#[cfg(feature = "unittests")]
pub type __map_value_compare_5c49 =
    __map_value_compare<MachineRepresentation, pair<MachineRepresentation, vector_ConstantOperand>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_RootIndex_b159 =
    __map_value_compare<RootIndex, pair<RootIndex, *mut RootConstant>, __Cr_less_755af<u16>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_RootIndex_32e9 =
    __map_value_compare<RootIndex, pair<RootIndex, *mut RootConstant>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_Tagged_Smi_21f5 =
    __map_value_compare<Tagged_Smi, pair<Tagged_Smi, u32>, __Cr_less_755af<Tagged_Smi>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_Tagged_Smi_b8ab = __map_value_compare<Tagged_Smi, pair<Tagged_Smi, u32>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_Zone_ptr_a736 =
    __map_value_compare<*mut Zone, pair<*mut Zone, usize>, __Cr_less_755af<*mut Zone>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_Zone_ptr_238a = __map_value_compare<*mut Zone, pair<*mut Zone, usize>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_ZoneObject_ptr_b853 = __map_value_compare<
    *mut ZoneObject,
    pair<*mut ZoneObject, *mut AstNodeSourceRanges>,
    __Cr_less_755af<*mut ZoneObject>,
>;

#[cfg(feature = "v8")]
pub type __map_value_compare_ZoneObject_ptr_80f5 =
    __map_value_compare<*mut ZoneObject, pair<*mut ZoneObject, *mut AstNodeSourceRanges>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_MoveKey_ac94 =
    __map_value_compare<MoveKey, pair<MoveKey, MoveOptimizer_MigrateMoves_Dummy>, __Cr_less_755af<MoveKey>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_MoveKey_a93b =
    __map_value_compare<MoveKey, pair<MoveKey, MoveOptimizer_MigrateMoves_Dummy>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_MoveKey_4318 =
    __map_value_compare<MoveKey, pair<MoveKey, usize>, __Cr_less_755af<MoveKey>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_MoveKey_1410 = __map_value_compare<MoveKey, pair<MoveKey, usize>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_BasicBlock_ptr_b605 =
    __map_value_compare<*mut BasicBlock, pair<*mut BasicBlock, *mut Node>, __Cr_less_755af<*mut BasicBlock>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_BasicBlock_ptr_5259 =
    __map_value_compare<*mut BasicBlock, pair<*mut BasicBlock, *mut Node>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_Impl_ptr_dfb2 = __map_value_compare<
    *mut CodeAssemblerVariable_Impl,
    pair<*mut CodeAssemblerVariable_Impl, __Cr_vector_Node_ptr_6063a>,
    CodeAssemblerVariable_ImplComparator,
>;

#[cfg(feature = "v8")]
pub type __map_value_compare_Impl_ptr_3c7b = __map_value_compare<
    *mut CodeAssemblerVariable_Impl,
    pair<*mut CodeAssemblerVariable_Impl, *mut Node>,
    CodeAssemblerVariable_ImplComparator,
>;

#[cfg(feature = "v8")]
pub type __map_value_compare_HeapObjectRef_6d76 =
    __map_value_compare<HeapObjectRef, pair<HeapObjectRef, *mut HeapConstant>, __Cr_less_755af<HeapObjectRef>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_HeapObjectRef_d714 =
    __map_value_compare<HeapObjectRef, pair<HeapObjectRef, *mut HeapConstant>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_HeapObjectRef_5529 =
    __map_value_compare<HeapObjectRef, pair<HeapObjectRef, *mut TrustedConstant>, __Cr_less_755af<HeapObjectRef>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_HeapObjectRef_29c2 =
    __map_value_compare<HeapObjectRef, pair<HeapObjectRef, *mut TrustedConstant>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_99d8 = __map_value_compare<
    *mut InstructionOperand,
    pair<*mut InstructionOperand, *mut UsePosition>,
    __Cr_less_755af<*mut InstructionOperand>,
>;

#[cfg(feature = "v8")]
pub type __map_value_compare_8202 =
    __map_value_compare<*mut InstructionOperand, pair<*mut InstructionOperand, *mut UsePosition>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_ae32 =
    __map_value_compare<InstructionOperand, pair<InstructionOperand, i32>, OperandAsKeyLess>;

#[cfg(feature = "unittests")]
pub type __map_value_compare_7acf =
    __map_value_compare<InstructionOperand, pair<InstructionOperand, u8>, CompareOperandModuloType>;

#[cfg(feature = "v8")]
pub type __map_value_compare_594b =
    __map_value_compare<InstructionOperand, pair<InstructionOperand, *mut Assessment>, OperandAsKeyLess>;

#[cfg(feature = "v8")]
pub type __map_value_compare_MapRef_69f3 =
    __map_value_compare<MapRef, pair_const_MapRef_ZoneVector_MapRef, __Cr_less_755af<MapRef>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_MapRef_5314 =
    __map_value_compare<MapRef, pair_const_MapRef_ZoneVector_MapRef, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_Node_ptr_6984 =
    __map_value_compare<*mut Node, pair_Node_ptr_ZoneCompactSet_MapRef, __Cr_less_755af<*mut Node>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_Node_ptr_79f7 =
    __map_value_compare<*mut Node, pair_Node_ptr_ZoneCompactSet_MapRef, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_Node_ptr_aeb9 =
    __map_value_compare<*mut Node, pair_const_Node_ptr_e8ba, __Cr_less_755af<*mut Node>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_Node_ptr_4544 = __map_value_compare<*mut Node, pair_const_Node_ptr_e8ba, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_Node_ptr_5407 =
    __map_value_compare<*mut Node, pair<*mut Node, CsaLoadElimination_FieldInfo>, __Cr_less_755af<*mut Node>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_Node_ptr_c2bd =
    __map_value_compare<*mut Node, pair<*mut Node, CsaLoadElimination_FieldInfo>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_Node_ptr_300a =
    __map_value_compare<*mut Node, pair<*mut Node, LoadElimination_FieldInfo>, __Cr_less_755af<*mut Node>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_Node_ptr_8d02 =
    __map_value_compare<*mut Node, pair<*mut Node, LoadElimination_FieldInfo>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_Node_ptr_fd35 =
    __map_value_compare<*mut Node, pair_Node_ptr_b17a, __Cr_less_755af<*mut Node>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_Node_ptr_1fb5 = __map_value_compare<*mut Node, pair_Node_ptr_b17a, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_Node_ptr_f724 =
    __map_value_compare<*mut Node, pair_Node_ptr_d203, __Cr_less_755af<*mut Node>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_Node_ptr_68d1 = __map_value_compare<
    *mut Node,
    pair<*mut Node, WasmLoadElimination_FieldOrElementValue>,
    __Cr_less_755af<*mut Node>,
>;

#[cfg(feature = "v8")]
pub type __map_value_compare_Node_ptr_c868 =
    __map_value_compare<*mut Node, pair<*mut Node, WasmLoadElimination_FieldOrElementValue>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_RpoNumber_24e5 =
    __map_value_compare<RpoNumber, pair<RpoNumber, *mut BlockAssessments>, __Cr_less_755af<RpoNumber>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_RpoNumber_f203 =
    __map_value_compare<RpoNumber, pair<RpoNumber, *mut BlockAssessments>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_RpoNumber_ca10 = __map_value_compare<
    RpoNumber,
    pair<RpoNumber, *mut RegisterAllocatorVerifier_DelayedAssessments>,
    __Cr_less_755af<RpoNumber>,
>;

#[cfg(feature = "v8")]
pub type __map_value_compare_RpoNumber_9b9c =
    __map_value_compare<RpoNumber, pair<RpoNumber, *mut RegisterAllocatorVerifier_DelayedAssessments>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_5165 = __map_value_compare<
    *mut TopLevelLiveRange,
    pair<*mut TopLevelLiveRange, LinearScanAllocator_ChooseOneOfTwoPredecessorStates_Dummy>,
    __Cr_less_755af<*mut TopLevelLiveRange>,
>;

#[cfg(feature = "v8")]
pub type __map_value_compare_4410 = __map_value_compare<
    *mut TopLevelLiveRange,
    pair<*mut TopLevelLiveRange, LinearScanAllocator_ChooseOneOfTwoPredecessorStates_Dummy>,
    __Cr_less_8c751,
>;

#[cfg(feature = "v8")]
pub type __map_value_compare_b63c = __map_value_compare<
    *mut TopLevelLiveRange,
    pair<*mut TopLevelLiveRange, LinearScanAllocator_ComputeStateFromManyPredecessors_Vote>,
    LinearScanAllocator_ComputeStateFromManyPredecessors_TopLevelLiveRangeComparator,
>;

#[cfg(feature = "v8")]
pub type __map_value_compare_10ec = __map_value_compare<
    *mut TopLevelLiveRange,
    pair<*mut TopLevelLiveRange, i32>,
    __Cr_less_755af<*mut TopLevelLiveRange>,
>;

#[cfg(feature = "v8")]
pub type __map_value_compare_c40b =
    __map_value_compare<*mut TopLevelLiveRange, pair<*mut TopLevelLiveRange, i32>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_efad = __map_value_compare<
    *mut TopLevelLiveRange,
    pair<*mut TopLevelLiveRange, *mut AllocatedOperand>,
    __Cr_less_755af<*mut TopLevelLiveRange>,
>;

#[cfg(feature = "v8")]
pub type __map_value_compare_f607 =
    __map_value_compare<*mut TopLevelLiveRange, pair<*mut TopLevelLiveRange, *mut AllocatedOperand>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_Variable_b6d2 =
    __map_value_compare<Variable, pair<Variable, *mut Node>, __Cr_less_755af<Variable>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_Variable_76ac = __map_value_compare<Variable, pair<Variable, *mut Node>, __Cr_less_8c751>;

#[cfg(feature = "unittests")]
pub type __map_value_compare_Key_pair_const_Key_Key_less_Key = __map_value_compare<
    InterpreterState_Key,
    pair<InterpreterState_Key, InterpreterState_Key>,
    __Cr_less_755af<InterpreterState_Key>,
>;

#[cfg(feature = "unittests")]
pub type __map_value_compare_Key_pair_const_Key_Key_less =
    __map_value_compare<InterpreterState_Key, pair<InterpreterState_Key, InterpreterState_Key>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_OpIndex_cade =
    __map_value_compare<OpIndex, pair<OpIndex, usize>, __Cr_less_755af<OpIndex>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_OpIndex_756b = __map_value_compare<OpIndex, pair<OpIndex, usize>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_OpIndex_569c =
    __map_value_compare<OpIndex, pair<OpIndex, SmallMap_map_OpIndex_OpIndex_4_equal_key>, __Cr_less_755af<OpIndex>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_OpIndex_3734 =
    __map_value_compare<OpIndex, pair<OpIndex, SmallMap_map_OpIndex_OpIndex_4_equal_key>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_OpIndex_c9b7 =
    __map_value_compare<OpIndex, pair<OpIndex, OpIndex>, __Cr_less_755af<OpIndex>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_OpIndex_166f = __map_value_compare<OpIndex, pair<OpIndex, OpIndex>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_1a96 = __map_value_compare<
    *mut InlinedAllocation,
    pair<*mut InlinedAllocation, SmallZoneVector_InlinedAllocation_ptr_2>,
    __Cr_less_755af<*mut InlinedAllocation>,
>;

#[cfg(feature = "v8")]
pub type __map_value_compare_c8df = __map_value_compare<
    *mut InlinedAllocation,
    pair<*mut InlinedAllocation, SmallZoneVector_InlinedAllocation_ptr_2>,
    __Cr_less_8c751,
>;

#[cfg(feature = "v8")]
pub type __map_value_compare_ValueNode_ptr_88fe = __map_value_compare<
    *mut ValueNode,
    pair<*mut ValueNode, BoundsCheckEliminationProcessor_BoundsCheckInfo>,
    __Cr_less_755af<*mut ValueNode>,
>;

#[cfg(feature = "v8")]
pub type __map_value_compare_ValueNode_ptr_cfce = __map_value_compare<
    *mut ValueNode,
    pair<*mut ValueNode, BoundsCheckEliminationProcessor_BoundsCheckInfo>,
    __Cr_less_8c751,
>;

#[cfg(feature = "v8")]
pub type __map_value_compare_ValueNode_ptr_e8f6 = __map_value_compare<
    *mut ValueNode,
    pair<*mut ValueNode, LiveRangeAndNextUseProcessor_NodeUse>,
    __Cr_less_755af<*mut ValueNode>,
>;

#[cfg(feature = "v8")]
pub type __map_value_compare_ValueNode_ptr_6497 =
    __map_value_compare<*mut ValueNode, pair<*mut ValueNode, LiveRangeAndNextUseProcessor_NodeUse>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_ValueNode_ptr_265f =
    __map_value_compare<*mut ValueNode, pair<*mut ValueNode, Range>, __Cr_less_755af<*mut ValueNode>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_ValueNode_ptr_83e5 =
    __map_value_compare<*mut ValueNode, pair<*mut ValueNode, Range>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_Capture_ptr_ab2b =
    __map_value_compare<*mut Capture, pair_6a94, ParserImpl_CaptureNameLess<u8>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_Capture_ptr_c936 =
    __map_value_compare<*mut Capture, pair_6a94, ParserImpl_CaptureNameLess<u8, 1>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_Capture_ptr_b678 =
    __map_value_compare<*mut Capture, pair_6a94, ParserImpl_CaptureNameLess<u16>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_Capture_ptr_1b9d =
    __map_value_compare<*mut Capture, pair_6a94, ParserImpl_CaptureNameLess<u16, 1>>;

#[cfg(feature = "torque_base")]
pub type __map_value_compare_4726 = __map_value_compare<
    *mut InstanceTypeTree,
    pair<*mut InstanceTypeTree, unique_ptr_InstanceTypeTree>,
    CompareUnconstrainedTypes,
>;

#[cfg(feature = "torque_base")]
pub type __map_value_compare_73dc =
    __map_value_compare<DefinitionLocation, pair_const_DefinitionLocation_string, __Cr_less_755af<DefinitionLocation>>;

#[cfg(feature = "torque_base")]
pub type __map_value_compare_9683 =
    __map_value_compare<DefinitionLocation, pair_const_DefinitionLocation_string, __Cr_less_8c751>;

#[cfg(feature = "torque_base")]
pub type __map_value_compare_SourceId_c94c =
    __map_value_compare<SourceId, pair<SourceId, set_SourceId>, __Cr_less_755af<SourceId>>;

#[cfg(feature = "torque_base")]
pub type __map_value_compare_SourceId_621f =
    __map_value_compare<SourceId, pair<SourceId, set_SourceId>, __Cr_less_8c751>;

#[cfg(feature = "torque_base")]
pub type __map_value_compare_SourceId_a540 =
    __map_value_compare<SourceId, pair<SourceId, vector_c912>, __Cr_less_755af<SourceId>>;

#[cfg(feature = "torque_base")]
pub type __map_value_compare_SourceId_11ea =
    __map_value_compare<SourceId, pair<SourceId, vector_c912>, __Cr_less_8c751>;

#[cfg(feature = "torque_base")]
pub type __map_value_compare_SourceId_7336 =
    __map_value_compare<SourceId, pair<SourceId, vector_Declarable_ptr>, __Cr_less_755af<SourceId>>;

#[cfg(feature = "torque_base")]
pub type __map_value_compare_SourceId_e507 =
    __map_value_compare<SourceId, pair<SourceId, vector_Declarable_ptr>, __Cr_less_8c751>;

#[cfg(feature = "torque_base")]
pub type __map_value_compare_SourceId_ec9d =
    __map_value_compare<SourceId, pair<SourceId, GlobalContext_PerFileStreams>, __Cr_less_755af<SourceId>>;

#[cfg(feature = "torque_base")]
pub type __map_value_compare_SourceId_2240 =
    __map_value_compare<SourceId, pair<SourceId, GlobalContext_PerFileStreams>, __Cr_less_8c751>;

#[cfg(feature = "torque_base")]
pub type __map_value_compare_SourceId_9b0e =
    __map_value_compare<SourceId, pair_const_SourceId_4ea1, __Cr_less_755af<SourceId>>;

#[cfg(feature = "torque_base")]
pub type __map_value_compare_SourceId_89a7 = __map_value_compare<SourceId, pair_const_SourceId_4ea1, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_Key_1ffc = __map_value_compare<
    NativeModuleCache_Key,
    pair<NativeModuleCache_Key, optional_weak_ptr_NativeModule>,
    __Cr_less_755af<NativeModuleCache_Key>,
>;

#[cfg(feature = "v8")]
pub type __map_value_compare_Key_c004 = __map_value_compare<
    NativeModuleCache_Key,
    pair<NativeModuleCache_Key, optional_weak_ptr_NativeModule>,
    __Cr_less_8c751,
>;

#[cfg(feature = "testing")]
pub type __map_value_compare_WasmOpcode_aa1d =
    __map_value_compare<WasmOpcode, pair<WasmOpcode, map_i32_u32>, __Cr_less_755af<u32>>;

#[cfg(feature = "testing")]
pub type __map_value_compare_WasmOpcode_a474 =
    __map_value_compare<WasmOpcode, pair<WasmOpcode, map_i32_u32>, __Cr_less_8c751>;

#[cfg(feature = "unittests")]
pub type __map_value_compare_ShuffleKey_4be5 =
    __map_value_compare<ShuffleKey, pair_const_ShuffleKey_6bb4, __Cr_less_755af<u32>>;

#[cfg(feature = "unittests")]
pub type __map_value_compare_ShuffleKey_cbe1 =
    __map_value_compare<ShuffleKey, pair_const_ShuffleKey_6bb4, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_String16_d590 =
    __map_value_compare<String16, pair<String16, unique_ptr_DisassemblyCollectorImpl>, __Cr_less_755af<String16>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_String16_25e0 =
    __map_value_compare<String16, pair<String16, unique_ptr_DisassemblyCollectorImpl>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_String16_b11b =
    __map_value_compare<String16, pair<String16, unique_ptr_Location>, __Cr_less_755af<String16>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_String16_bcbc =
    __map_value_compare<String16, pair<String16, unique_ptr_Location>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_String16_d1f7 =
    __map_value_compare<String16, pair<String16, V8DebuggerAgentImpl_BreakpointInfo>, __Cr_less_755af<String16>>;

#[cfg(feature = "v8")]
pub type __map_value_compare_String16_1171 =
    __map_value_compare<String16, pair<String16, V8DebuggerAgentImpl_BreakpointInfo>, __Cr_less_8c751>;

#[cfg(feature = "v8")]
pub type __map_value_compare_void_ptr_7be6 = __map_value_compare<
    *mut rt::c_void,
    pair<*mut rt::c_void, FutexWaitList_HeadAndTail>,
    __Cr_less_755af<*mut rt::c_void>,
>;

#[cfg(feature = "v8")]
pub type __map_value_compare_void_ptr_5220 =
    __map_value_compare<*mut rt::c_void, pair<*mut rt::c_void, FutexWaitList_HeadAndTail>, __Cr_less_8c751>;

impl<_Key: Copy, T: Copy> __map_value_compare<_Key, pair<_Key, T>, __Cr_less_8c751> {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0, _of: std::marker::PhantomData } }
}

impl<_Key: Copy, T: Copy, _Compare: Copy> __map_value_compare<_Key, pair<_Key, T>, _Compare> {
    #[inline]
    pub unsafe fn new_T(__c: _Compare) -> Self { Self { _empty: 0, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const _Compare { this as *const _Compare }
}

impl<T: Copy> __map_value_compare<usize, pair<usize, T>, __Cr_less_755af<usize>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_call_T_usize_ref_const_9f937(self, __x: pair<usize, T>, __y: usize) -> bool {
        __Cr_less_755af::<usize> { _empty: 0, _of: std::marker::PhantomData }.call_usize_ref(__x.first, __y)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_call_T_usize_ref_const_0b88f(self, __x: *const pair<usize, T>, __y: usize) -> bool {
        __Cr_less_755af::<usize> { _empty: 0, _of: std::marker::PhantomData }.call_usize_ref((*__x).first, __y)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_call_usize_ref_T_const_615d1(self, __x: usize, __y: pair<usize, T>) -> bool {
        __Cr_less_755af::<usize> { _empty: 0, _of: std::marker::PhantomData }.call_usize_ref(__x, __y.first)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_call_usize_ref_T_const_b0523(self, __x: usize, __y: *const pair<usize, T>) -> bool {
        __Cr_less_755af::<usize> { _empty: 0, _of: std::marker::PhantomData }.call_usize_ref(__x, (*__y).first)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___lazy_synth_three_way_comparator_32153<
    _Comparator,
    _LHS,
    T = __Cr___lazy_synth_three_way_comparator_5b513<
        __Cr_less_8c751,
        basic_string<i8, char_traits_i8, string___short>,
        basic_string<i8, char_traits_i8, string___short>,
    >,
> {
    pub __comp_: T,
    pub _of: std::marker::PhantomData<(_Comparator, _LHS)>,
}

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_972b = __Cr___lazy_synth_three_way_comparator_32153<
    __map_value_compare_const_u8_ptr_f21f,
    pair<*const u8, *mut PageMemoryRegion>,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, *const u8>,
>;

pub type __lazy_synth_three_way_comparator_4840 = __Cr___lazy_synth_three_way_comparator_32153<
    __map_value_compare_i32_pair_const_i32_i32_less,
    pair<i32, i32>,
    __lazy_synth_three_way_comparator_less_i32_i32,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_419a = __Cr___lazy_synth_three_way_comparator_32153<
    __map_value_compare_usize_0939,
    pair<usize, ThreadIsolation_JitAllocation>,
    __lazy_synth_three_way_comparator_less_usize_usize,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_40e8 = __Cr___lazy_synth_three_way_comparator_32153<
    __map_value_compare_Vector_const_u32_3f02,
    pair_const_Vector_const_u32_Tree_ptr,
    __lazy_synth_three_way_comparator_e8ae,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_5f6a = __Cr___lazy_synth_three_way_comparator_32153<
    __map_value_compare_ZoneObject_ptr_80f5,
    pair<*mut ZoneObject, *mut AstNodeSourceRanges>,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, *mut ZoneObject>,
>;

impl<T: Copy, U: Copy>
    __Cr___lazy_synth_three_way_comparator_32153<
        __map_value_compare<T, pair<T, U>, __Cr_less_8c751>,
        pair<T, U>,
        __Cr___lazy_synth_three_way_comparator_5b513<__Cr_less_8c751, T, T>,
    >
{
    #[inline]
    pub unsafe fn __Cr_new_T_3e86d(__comp: *const __map_value_compare<T, pair<T, U>, __Cr_less_8c751>) -> Self {
        Self {
            __comp_: __Cr___lazy_synth_three_way_comparator_5b513::<__Cr_less_8c751, T, T>::new(
                *__map_value_compare::<T, pair<T, U>, __Cr_less_8c751>::key_comp(__comp),
            ),
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy, U: Copy, V: Copy>
    __Cr___lazy_synth_three_way_comparator_32153<
        __map_value_compare<T, pair<T, *mut U>, V>,
        pair<T, *mut U>,
        __Cr___lazy_synth_three_way_comparator_e8545<V, T>,
    >
{
    #[inline]
    pub unsafe fn __Cr_new_T_ce5c9(__comp: *const __map_value_compare<T, pair<T, *mut U>, V>) -> Self {
        Self {
            __comp_: __Cr___lazy_synth_three_way_comparator_e8545::<V, T>::new(__map_value_compare::<
                T,
                pair<T, *mut U>,
                V,
            >::key_comp(__comp)),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_call_T_T_const_e64d1(
        this: *const Self,
        __lhs: *const pair<T, *mut U>,
        __rhs: *const pair<T, *mut U>,
    ) -> __lazy_compare_result<V, T> {
        __Cr___lazy_synth_three_way_comparator_e8545::<V, T>::call(
            &raw const (*this).__comp_,
            &raw const (*__lhs).first,
            &raw const (*__rhs).first,
        )
    }
}

impl<T: Copy>
    __Cr___lazy_synth_three_way_comparator_32153<
        __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, __Cr_less_8c751>,
        pair<basic_string<i8>, T>,
    >
{
    #[inline]
    pub unsafe fn __Cr_call_T_T_const_b6819(
        this: *const Self,
        __lhs: *const pair<basic_string<i8>, T>,
        __rhs: *const pair<basic_string<i8>, T>,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_const_string_const_string::__Cr_call_string_ref_string_ref_6ab6d(
            &raw const (*__lhs).first,
            &raw const (*__rhs).first,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___lazy_synth_three_way_comparator_c37e7<_Comparator, _LHS, _RHS, T> {
    pub __comp_: T,
    pub _of: std::marker::PhantomData<(_Comparator, _LHS, _RHS)>,
}

#[cfg(feature = "benchmarks")]
pub type __lazy_synth_three_way_comparator_6e63 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_2a9f,
    *mut WrapperTypeInfo,
    pair_6126,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, *mut WrapperTypeInfo>,
>;

#[cfg(feature = "torque_base")]
pub type __lazy_synth_three_way_comparator_2660 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_fn_pair_const_fn_Symbol_less,
    Option<unsafe fn(*mut *const i8) -> bool>,
    pair_const_fn_Symbol,
    __lazy_synth_three_way_comparator_less_fn_fn,
>;

pub type __lazy_synth_three_way_comparator_e799 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_const_string_3438,
    basic_string_view<i8, char_traits_i8>,
    pair_const_string_const_string,
    __lazy_synth_three_way_comparator_less_string_view_const_string,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_3617 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_const_string_f21e,
    basic_string_view<i8, char_traits_i8>,
    pair_const_string_MeasureUnit,
    __lazy_synth_three_way_comparator_less_string_view_const_string,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_af81 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_const_u8_ptr_d6f8,
    *const u8,
    pair<*const u8, *mut PageMemoryRegion>,
    __lazy_synth_three_way_comparator_afde,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_4d44 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_const_u8_ptr_f21f,
    *const u8,
    pair<*const u8, *mut PageMemoryRegion>,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, *const u8>,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_e446 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_dde4,
    *const AstRawString,
    pair<*const AstRawString, *const SourceTextModuleDescriptor_Entry>,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, *const AstRawString>,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_aa40 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_fe28,
    *const AstRawString,
    pair<*const AstRawString, *const SourceTextModuleDescriptor_Entry>,
    __Cr___lazy_synth_three_way_comparator_e8545<SourceTextModuleDescriptor_AstRawStringComparer, *const AstRawString>,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_a615 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_5302,
    *const AstRawString,
    pair_e2bc,
    __Cr___lazy_synth_three_way_comparator_e8545<ImportAttributesKeyComparer, *const AstRawString>,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_79e4 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_c6e9,
    *const AstRawString,
    pair<*const AstRawString, *mut SourceTextModuleDescriptor_Entry>,
    __Cr___lazy_synth_three_way_comparator_e8545<SourceTextModuleDescriptor_AstRawStringComparer, *const AstRawString>,
>;

#[cfg(feature = "torque_base")]
pub type __lazy_synth_three_way_comparator_7831 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_9c07,
    *const ExternMacro,
    pair_const_ExternMacro_ptr_string,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, *const ExternMacro>,
>;

pub type __lazy_synth_three_way_comparator_eeff = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_void_ptr_ptr_2ec4,
    *mut *const rt::c_void,
    pair<*mut *const rt::c_void, *mut u8>,
    __lazy_synth_three_way_comparator_875e,
>;

pub type __lazy_synth_three_way_comparator_9f52 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_void_ptr_ptr_7f4f,
    *mut *const rt::c_void,
    pair<*mut *const rt::c_void, *mut u8>,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, *mut *const rt::c_void>,
>;

#[cfg(feature = "cctest")]
pub type __lazy_synth_three_way_comparator_5bfa = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_const_void_ptr_ecd6,
    *const rt::c_void,
    pair<*const rt::c_void, SamplingTestHelper_CodeEventEntry>,
    __lazy_synth_three_way_comparator_ce5a,
>;

#[cfg(feature = "cctest")]
pub type __lazy_synth_three_way_comparator_eea0 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_const_void_ptr_ea4b,
    *const rt::c_void,
    pair<*const rt::c_void, SamplingTestHelper_CodeEventEntry>,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, *const rt::c_void>,
>;

#[cfg(feature = "testing")]
pub type __lazy_synth_three_way_comparator_6226 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_const_void_ptr_553e,
    *const rt::c_void,
    pair<*const rt::c_void, MockObjectState>,
    __lazy_synth_three_way_comparator_ce5a,
>;

#[cfg(feature = "testing")]
pub type __lazy_synth_three_way_comparator_7303 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_const_void_ptr_8750,
    *const rt::c_void,
    pair<*const rt::c_void, MockObjectState>,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, *const rt::c_void>,
>;

pub type __lazy_synth_three_way_comparator_c61e = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_f64_pair_const_f64_u32_less,
    f64,
    pair<f64, u32>,
    __lazy_synth_three_way_comparator_less_f64_f64,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_d17c = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_i32_2fa5,
    i32,
    pair<i32, MaglevGraphBuilder_OsrPrewalk_OsrScopeState>,
    __lazy_synth_three_way_comparator_less_i32_i32,
>;

#[cfg(feature = "benchmarks")]
pub type __lazy_synth_three_way_comparator_dd4c = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_i32_845e,
    i32,
    pair<i32, BenchmarkReporter_PerFamilyRunReports>,
    __lazy_synth_three_way_comparator_less_i32_i32,
>;

#[cfg(feature = "testing")]
pub type __lazy_synth_three_way_comparator_b5c0 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_i32_16a8,
    i32,
    pair_const_i32_deb7,
    __lazy_synth_three_way_comparator_less_i32_i32,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_2cda = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_i32_pair_const_i32_Segment_less,
    i32,
    pair<i32, Stack_Segment>,
    __lazy_synth_three_way_comparator_less_i32_i32,
>;

pub type __lazy_synth_three_way_comparator_8186 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_i32_pair_const_i32_i32_less_i32,
    i32,
    pair<i32, i32>,
    __lazy_synth_three_way_comparator_less_i32_i32_i32,
>;

pub type __lazy_synth_three_way_comparator_24a5 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_i32_pair_const_i32_i32_less,
    i32,
    pair<i32, i32>,
    __lazy_synth_three_way_comparator_less_i32_i32,
>;

pub type __lazy_synth_three_way_comparator_17ed = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_i32_pair_const_i32_string_less,
    i32,
    pair_const_i32_string,
    __lazy_synth_three_way_comparator_less_i32_i32,
>;

pub type __lazy_synth_three_way_comparator_2b71 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_i32_8e4f,
    i32,
    pair<i32, unordered_set_i32>,
    __lazy_synth_three_way_comparator_less_i32_i32,
>;

#[cfg(feature = "testing")]
pub type __lazy_synth_three_way_comparator_bf2b = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_i32_5f8b,
    i32,
    pair<i32, vector_Global_Context>,
    __lazy_synth_three_way_comparator_less_i32_i32,
>;

pub type __lazy_synth_three_way_comparator_cedc = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_i32_pair_const_i32_u32_less,
    i32,
    pair<i32, u32>,
    __lazy_synth_three_way_comparator_less_i32_i32,
>;

pub type __lazy_synth_three_way_comparator_8b7d = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_i32_pair_const_i32_usize_less,
    i32,
    pair<i32, usize>,
    __lazy_synth_three_way_comparator_less_i32_i32,
>;

#[cfg(feature = "unittests")]
pub type __lazy_synth_three_way_comparator_5a9e = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_i32_dc6a,
    i32,
    pair_const_i32_MoveOnlyType_i32,
    __lazy_synth_three_way_comparator_less_i32_i32,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_693b = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_i32_b6d2,
    i32,
    pair<i32, *mut CaseClause>,
    __lazy_synth_three_way_comparator_less_i32_i32,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_1da0 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_i32_749e,
    i32,
    pair_const_i32_Handle_Script,
    __lazy_synth_three_way_comparator_less_i32_i32,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_4bfa = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_i32_pair_const_i32_JumpInfo_less,
    i32,
    pair<i32, JumpOptimizationInfo_JumpInfo>,
    __lazy_synth_three_way_comparator_less_i32_i32,
>;

#[cfg(feature = "unittests")]
pub type __lazy_synth_three_way_comparator_a161 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_i32_34e6,
    i32,
    pair<i32, *mut MutablePage>,
    __lazy_synth_three_way_comparator_less_i32_i32,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_6961 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_i32_2bbf,
    i32,
    pair_const_i32_5ad5,
    __lazy_synth_three_way_comparator_less_i32_i32,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_6072 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_i32_9473,
    i32,
    pair<i32, *mut BasicBlock>,
    __lazy_synth_three_way_comparator_less_i32_i32,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_d17f = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_i32_74e2,
    i32,
    pair<i32, *mut BytecodeGraphBuilder_Environment>,
    __lazy_synth_three_way_comparator_less_i32_i32,
>;

#[cfg(feature = "unittests")]
pub type __lazy_synth_three_way_comparator_99e1 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_i32_pair_const_i32_Constant_less,
    i32,
    pair<i32, Constant>,
    __lazy_synth_three_way_comparator_less_i32_i32,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_3306 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_i32_b76b,
    i32,
    pair<i32, *mut InductionVariable>,
    __lazy_synth_three_way_comparator_less_i32_i32,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_b3ad = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_i32_984d,
    i32,
    pair_const_i32_cecd,
    __lazy_synth_three_way_comparator_less_i32_i32,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_fdf0 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_i32_580c,
    i32,
    pair<i32, *mut RegisterAllocationData_PhiMapValue>,
    __lazy_synth_three_way_comparator_less_i32_i32,
>;

#[cfg(feature = "unittests")]
pub type __lazy_synth_three_way_comparator_8060 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_i32_c31f,
    i32,
    pair<i32, *mut Block>,
    __lazy_synth_three_way_comparator_less_i32_i32,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_b61d = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_i32_72c5,
    i32,
    pair<i32, ContextScopeInfo>,
    __lazy_synth_three_way_comparator_less_i32_i32,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_fb84 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_i32_a15e,
    i32,
    pair<i32, *mut Int32Constant>,
    __lazy_synth_three_way_comparator_less_i32_i32,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_ffab = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_i32_b74a,
    i32,
    pair<i32, *mut SmiConstant>,
    __lazy_synth_three_way_comparator_less_i32_i32,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_8a35 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_i32_226a,
    i32,
    pair<i32, *mut TaggedIndexConstant>,
    __lazy_synth_three_way_comparator_less_i32_i32,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_831e = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_i32_d844,
    i32,
    pair<i32, V8ConsoleMessageStorage_PerContextData>,
    __lazy_synth_three_way_comparator_less_i32_i32,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_c583 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_i32_ff67,
    i32,
    pair<i32, *mut V8InspectorSessionImpl>,
    __lazy_synth_three_way_comparator_less_i32_i32,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_1b5d = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_isize_84b0,
    isize,
    pair<isize, unique_ptr_ProtocolPromiseHandler>,
    __lazy_synth_three_way_comparator_less_isize_isize,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_3676 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_isize_3fd1,
    isize,
    pair<isize, *mut IntPtrConstant>,
    __lazy_synth_three_way_comparator_less_isize_isize,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_b840 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_2142,
    pair<i32, String16>,
    pair_const_pair_i32_String16_f64,
    __lazy_synth_three_way_comparator_less_72ce,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_8a4b = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_3043,
    pair<i32, String16>,
    pair_const_pair_i32_String16_i32,
    __lazy_synth_three_way_comparator_less_72ce,
>;

pub type __lazy_synth_three_way_comparator_44c5 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_pair_isize_isize_db8e,
    pair<isize, isize>,
    pair_const_pair_isize_isize_i32,
    __lazy_synth_three_way_comparator_less_3ab3,
>;

#[cfg(feature = "shell")]
pub type __lazy_synth_three_way_comparator_f2ac = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_9f9d,
    pair_const_string_i32,
    pair_9589,
    __lazy_synth_three_way_comparator_c1d4,
>;

#[cfg(feature = "shell")]
pub type __lazy_synth_three_way_comparator_9534 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_af3b,
    pair_const_string_i32,
    pair_9589,
    __lazy_synth_three_way_comparator_less_bf62,
>;

#[cfg(feature = "shell")]
pub type __lazy_synth_three_way_comparator_1a85 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_b414,
    pair_const_string_i32,
    pair_4c43,
    __lazy_synth_three_way_comparator_c1d4,
>;

#[cfg(feature = "shell")]
pub type __lazy_synth_three_way_comparator_ac30 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_ed91,
    pair_const_string_i32,
    pair_4c43,
    __lazy_synth_three_way_comparator_less_bf62,
>;

#[cfg(feature = "shell")]
pub type __lazy_synth_three_way_comparator_3f1d = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_7fdd,
    pair_const_string_i32,
    pair<pair_const_string_i32, unique_ptr_CachedData>,
    __lazy_synth_three_way_comparator_less_bf62,
>;

pub type __lazy_synth_three_way_comparator_0989 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_pair_usize_usize_9346,
    pair<usize, usize>,
    pair_const_pair_usize_usize_bool,
    __lazy_synth_three_way_comparator_less_e3ed,
>;

pub type __lazy_synth_three_way_comparator_4026 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_pair_usize_usize_0008,
    pair<usize, usize>,
    pair_const_pair_usize_usize_u32,
    __lazy_synth_three_way_comparator_less_e3ed,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_a524 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_eac0,
    pair<*mut Node, usize>,
    pair_265f,
    __lazy_synth_three_way_comparator_less_ef18,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_9b15 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_e873,
    pair<*mut Node, usize>,
    pair_a2f2,
    __lazy_synth_three_way_comparator_less_ef18,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_7e64 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_7bdf,
    pair<*mut ParallelMove, InstructionOperand>,
    pair_fa6c,
    __lazy_synth_three_way_comparator_cf86,
>;

#[cfg(feature = "shell")]
pub type __lazy_synth_three_way_comparator_a463 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_ce66,
    shared_ptr<Worker>,
    pair_ef31,
    __lazy_synth_three_way_comparator_less_9a70,
>;

#[cfg(feature = "cctest")]
pub type __lazy_synth_three_way_comparator_82aa = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_733e,
    *const i8,
    pair_const_string_CcTest_ptr,
    __lazy_synth_three_way_comparator_less_const_i8_ptr_string,
>;

#[cfg(feature = "cctest")]
pub type __lazy_synth_three_way_comparator_aea8 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_733e,
    basic_string<i8>,
    pair_const_string_CcTest_ptr,
    __lazy_synth_three_way_comparator_less_const_string_const_string,
>;

#[cfg(feature = "benchmarks")]
pub type __lazy_synth_three_way_comparator_70d7 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_8b5f,
    basic_string<i8>,
    pair_const_string_CounterStat,
    __lazy_synth_three_way_comparator_less_const_string_const_string,
>;

#[cfg(feature = "unittests")]
pub type __lazy_synth_three_way_comparator_d5cd = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_9c54,
    basic_string<i8>,
    pair_const_string_Value,
    __lazy_synth_three_way_comparator_less_const_string_const_string,
>;

#[cfg(feature = "benchmarks")]
pub type __lazy_synth_three_way_comparator_cbef = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_f50e,
    [i8; 17],
    pair_const_string_Counter,
    __Cr___lazy_synth_three_way_comparator_less_i8_array_string_e2b33,
>;

#[cfg(feature = "benchmarks")]
pub type __lazy_synth_three_way_comparator_9861 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_f50e,
    basic_string<i8>,
    pair_const_string_Counter,
    __lazy_synth_three_way_comparator_less_const_string_const_string,
>;

#[cfg(feature = "torque_base")]
pub type __lazy_synth_three_way_comparator_7947 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_cc81,
    basic_string<i8>,
    pair_const_string_8989,
    __lazy_synth_three_way_comparator_less_const_string_const_string,
>;

#[cfg(feature = "torque_base")]
pub type __lazy_synth_three_way_comparator_4d90 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_6aaa,
    basic_string<i8>,
    pair_const_string_61c3,
    __lazy_synth_three_way_comparator_less_const_string_const_string,
>;

#[cfg(feature = "torque_base")]
pub type __lazy_synth_three_way_comparator_37fe = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_29c7,
    basic_string<i8>,
    pair_const_string_const_ClassType_ptr,
    __lazy_synth_three_way_comparator_less_string_string_string,
>;

#[cfg(feature = "torque_base")]
pub type __lazy_synth_three_way_comparator_9ddc = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_761a,
    basic_string<i8>,
    pair_const_string_const_ClassType_ptr,
    __lazy_synth_three_way_comparator_less_const_string_const_string,
>;

pub type __lazy_synth_three_way_comparator_b798 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_e15c,
    *const i8,
    pair_const_string_i32,
    __lazy_synth_three_way_comparator_less_const_i8_ptr_string,
>;

pub type __lazy_synth_three_way_comparator_dd60 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_e15c,
    basic_string<i8>,
    pair_const_string_i32,
    __lazy_synth_three_way_comparator_less_const_string_const_string,
>;

#[cfg(feature = "redline")]
pub type __lazy_synth_three_way_comparator_e9bd = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_514d,
    basic_string<i8>,
    __Cr_pair_const_string_Entry_2a43b,
    __lazy_synth_three_way_comparator_less_const_string_const_string,
>;

#[cfg(feature = "redline")]
pub type __lazy_synth_three_way_comparator_38a0 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_acd6,
    basic_string<i8>,
    __Cr_pair_const_string_Entry_cdd78,
    __lazy_synth_three_way_comparator_less_const_string_const_string,
>;

#[cfg(feature = "redline")]
pub type __lazy_synth_three_way_comparator_a0d3 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_43ab,
    basic_string<i8>,
    __Cr_pair_const_string_Entry_90ce0,
    __lazy_synth_three_way_comparator_less_const_string_const_string,
>;

pub type __lazy_synth_three_way_comparator_29f2 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_5ac0,
    basic_string<i8>,
    pair_const_string_map_string_usize,
    __lazy_synth_three_way_comparator_less_const_string_const_string,
>;

#[cfg(feature = "torque_base")]
pub type __lazy_synth_three_way_comparator_8ffb = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_23c1,
    basic_string<i8>,
    pair_const_string_2a2a,
    __lazy_synth_three_way_comparator_less_const_string_const_string,
>;

pub type __lazy_synth_three_way_comparator_e137 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_b18e,
    basic_string<i8>,
    pair_const_string_pair_usize_usize,
    __lazy_synth_three_way_comparator_less_const_string_const_string,
>;

#[cfg(feature = "torque_base")]
pub type __lazy_synth_three_way_comparator_239b = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_2995,
    basic_string<i8>,
    pair_const_string_ab2a,
    __lazy_synth_three_way_comparator_less_const_string_const_string,
>;

pub type __lazy_synth_three_way_comparator_4436 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_const_string_3438,
    [i8; 3],
    pair_const_string_const_string,
    __Cr___lazy_synth_three_way_comparator_less_i8_array_string_e247c,
>;

pub type __lazy_synth_three_way_comparator_91ce = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_const_string_3438,
    basic_string<i8>,
    pair_const_string_const_string,
    __lazy_synth_three_way_comparator_less_const_string_const_string,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_34f3 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_1227,
    basic_string<i8>,
    pair_const_string_unique_ptr_Calendar,
    __lazy_synth_three_way_comparator_less_const_string_const_string,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_2012 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_627b,
    basic_string<i8>,
    pair_const_string_d470,
    __lazy_synth_three_way_comparator_less_const_string_const_string,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_3b48 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_19b6,
    basic_string<i8>,
    pair_const_string_efc8,
    __lazy_synth_three_way_comparator_less_const_string_const_string,
>;

pub type __lazy_synth_three_way_comparator_09de = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_f072,
    *const i8,
    pair_const_string_9b1d,
    __lazy_synth_three_way_comparator_less_const_i8_ptr_string,
>;

pub type __lazy_synth_three_way_comparator_30fb = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_f072,
    basic_string<i8>,
    pair_const_string_9b1d,
    __lazy_synth_three_way_comparator_less_const_string_const_string,
>;

pub type __lazy_synth_three_way_comparator_eba7 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_e632,
    basic_string<i8>,
    pair_const_string_4bbf,
    __lazy_synth_three_way_comparator_less_const_string_const_string,
>;

pub type __lazy_synth_three_way_comparator_5aa3 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_e632,
    basic_string_view<i8, char_traits_i8>,
    pair_const_string_4bbf,
    __lazy_synth_three_way_comparator_less_string_view_const_string,
>;

#[cfg(feature = "unittests")]
pub type __lazy_synth_three_way_comparator_7f9b = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_0b4d,
    basic_string<i8>,
    pair_const_string_5cdf,
    __lazy_synth_three_way_comparator_less_const_string_const_string,
>;

#[cfg(feature = "torque_base")]
pub type __lazy_synth_three_way_comparator_9ca1 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_5588,
    basic_string<i8>,
    pair_const_string_7ce9,
    __lazy_synth_three_way_comparator_less_const_string_const_string,
>;

#[cfg(feature = "redline")]
pub type __lazy_synth_three_way_comparator_8996 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_c344,
    basic_string<i8>,
    pair_const_string_vector_Hit,
    __lazy_synth_three_way_comparator_less_const_string_const_string,
>;

#[cfg(feature = "testing")]
pub type __lazy_synth_three_way_comparator_f1a0 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_acc3,
    basic_string<i8>,
    pair_const_string_fc4f,
    __lazy_synth_three_way_comparator_less_const_string_const_string,
>;

pub type __lazy_synth_three_way_comparator_8279 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_2888,
    basic_string<i8>,
    pair_const_string_usize,
    __lazy_synth_three_way_comparator_less_const_string_const_string,
>;

#[cfg(feature = "unittests")]
pub type __lazy_synth_three_way_comparator_520e = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_0e1e,
    basic_string<i8>,
    pair_const_string_ExportSnapshot,
    __lazy_synth_three_way_comparator_less_const_string_const_string,
>;

#[cfg(feature = "unittests")]
pub type __lazy_synth_three_way_comparator_5531 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_a5b3,
    [i8; 9],
    pair_const_string_Global_Module,
    __Cr___lazy_synth_three_way_comparator_less_i8_array_string_27497,
>;

#[cfg(feature = "unittests")]
pub type __lazy_synth_three_way_comparator_d5f9 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_a5b3,
    basic_string<i8>,
    pair_const_string_Global_Module,
    __lazy_synth_three_way_comparator_less_const_string_const_string,
>;

pub type __lazy_synth_three_way_comparator_71c2 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_f743,
    basic_string<i8>,
    pair_const_string_TimeTicks,
    __lazy_synth_three_way_comparator_less_const_string_const_string,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_f9e6 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_9385,
    basic_string<i8>,
    pair_const_string_OrderedStats,
    __lazy_synth_three_way_comparator_less_const_string_const_string,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_c4f4 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_dfac,
    basic_string<i8>,
    pair_const_string_PhaseStats,
    __lazy_synth_three_way_comparator_less_const_string_const_string,
>;

#[cfg(feature = "cctest")]
pub type __lazy_synth_three_way_comparator_7573 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_7444,
    basic_string<i8>,
    pair_const_string_SymbolInfo,
    __lazy_synth_three_way_comparator_less_const_string_const_string,
>;

#[cfg(feature = "unittests")]
pub type __lazy_synth_three_way_comparator_1639 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_91a7,
    basic_string<i8>,
    pair_const_string_CapturedOperation,
    __lazy_synth_three_way_comparator_less_const_string_const_string,
>;

#[cfg(feature = "torque_base")]
pub type __lazy_synth_three_way_comparator_849f = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_498f,
    basic_string<i8>,
    pair_const_string_3e97,
    __lazy_synth_three_way_comparator_less_const_string_const_string,
>;

#[cfg(feature = "torque_base")]
pub type __lazy_synth_three_way_comparator_3f1e = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_9c77,
    basic_string<i8>,
    pair_const_string_LocalValue,
    __lazy_synth_three_way_comparator_less_const_string_const_string,
>;

#[cfg(feature = "torque_base")]
pub type __lazy_synth_three_way_comparator_f320 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_b321,
    basic_string<i8>,
    pair_const_string_SourceId,
    __lazy_synth_three_way_comparator_less_const_string_const_string,
>;

#[cfg(feature = "torque_base")]
pub type __lazy_synth_three_way_comparator_c1ee = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_05f4,
    basic_string<i8>,
    pair_const_string_SourcePosition,
    __lazy_synth_three_way_comparator_less_const_string_const_string,
>;

#[cfg(feature = "torque_base")]
pub type __lazy_synth_three_way_comparator_641a = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_1cdc,
    basic_string<i8>,
    pair_const_string_Symbol,
    __lazy_synth_three_way_comparator_less_const_string_const_string,
>;

#[cfg(feature = "torque_base")]
pub type __lazy_synth_three_way_comparator_5bc1 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_b011,
    basic_string<i8>,
    pair_const_string_VisitResult,
    __lazy_synth_three_way_comparator_less_const_string_const_string,
>;

#[cfg(feature = "unittests")]
pub type __lazy_synth_three_way_comparator_6095 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_ece2,
    basic_string<i8>,
    pair_const_string_JsonValue,
    __lazy_synth_three_way_comparator_less_string_string_string,
>;

#[cfg(feature = "torque_base")]
pub type __lazy_synth_three_way_comparator_3fa1 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_5280,
    [i8; 10],
    pair_const_string_JsonValue,
    __Cr___lazy_synth_three_way_comparator_less_i8_array_string_84591,
>;

#[cfg(feature = "unittests")]
pub type __lazy_synth_three_way_comparator_6f09 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_5280,
    [i8; 19],
    pair_const_string_JsonValue,
    __Cr___lazy_synth_three_way_comparator_less_i8_array_string_0cc35,
>;

#[cfg(feature = "unittests")]
pub type __lazy_synth_three_way_comparator_f4ef = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_5280,
    [i8; 23],
    pair_const_string_JsonValue,
    __Cr___lazy_synth_three_way_comparator_less_i8_array_string_3a472,
>;

#[cfg(feature = "torque_base")]
pub type __lazy_synth_three_way_comparator_6551 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_5280,
    [i8; 3],
    pair_const_string_JsonValue,
    __Cr___lazy_synth_three_way_comparator_less_i8_array_string_e247c,
>;

#[cfg(feature = "torque_base")]
pub type __lazy_synth_three_way_comparator_a800 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_5280,
    [i8; 4],
    pair_const_string_JsonValue,
    __Cr___lazy_synth_three_way_comparator_less_i8_array_string_2e46a,
>;

#[cfg(feature = "torque_base")]
pub type __lazy_synth_three_way_comparator_225d = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_5280,
    [i8; 5],
    pair_const_string_JsonValue,
    __Cr___lazy_synth_three_way_comparator_less_i8_array_string_19ba8,
>;

#[cfg(feature = "unittests")]
pub type __lazy_synth_three_way_comparator_4701 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_5280,
    [i8; 6],
    pair_const_string_JsonValue,
    __Cr___lazy_synth_three_way_comparator_less_i8_array_string_b1d17,
>;

#[cfg(feature = "torque_base")]
pub type __lazy_synth_three_way_comparator_17bf = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_5280,
    [i8; 7],
    pair_const_string_JsonValue,
    __Cr___lazy_synth_three_way_comparator_less_i8_array_string_0ba60,
>;

#[cfg(feature = "unittests")]
pub type __lazy_synth_three_way_comparator_78b1 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_5280,
    [i8; 8],
    pair_const_string_JsonValue,
    __Cr___lazy_synth_three_way_comparator_less_i8_array_string_d6911,
>;

#[cfg(feature = "unittests")]
pub type __lazy_synth_three_way_comparator_ee97 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_5280,
    [i8; 9],
    pair_const_string_JsonValue,
    __Cr___lazy_synth_three_way_comparator_less_i8_array_string_27497,
>;

#[cfg(feature = "torque_base")]
pub type __lazy_synth_three_way_comparator_6ea1 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_5280,
    basic_string<i8>,
    pair_const_string_JsonValue,
    __lazy_synth_three_way_comparator_less_const_string_const_string,
>;

#[cfg(feature = "unittests")]
pub type __lazy_synth_three_way_comparator_01d1 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_e9a3,
    basic_string<i8>,
    pair_const_string_CanonicalTypeIndex,
    __lazy_synth_three_way_comparator_less_const_string_const_string,
>;

pub type __lazy_synth_three_way_comparator_3d94 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_string_view_de5c,
    basic_string_view<i8, char_traits_i8>,
    pair_const_string_view_i32,
    __lazy_synth_three_way_comparator_less_string_view_string_view,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_78ea = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_a8c2,
    tuple_SlotKind_i32_const_void_ptr,
    pair<tuple_SlotKind_i32_const_void_ptr, i32>,
    __lazy_synth_three_way_comparator_less_7024,
>;

#[cfg(feature = "testing")]
pub type __lazy_synth_three_way_comparator_b287 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_vector_u16_d080,
    vector_u16,
    pair_const_vector_u16_Global_Module,
    __lazy_synth_three_way_comparator_less_vector_u16_vector_u16,
>;

pub type __lazy_synth_three_way_comparator_2433 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_u8_pair_const_u8_u8_less,
    u8,
    pair<u8, u8>,
    __lazy_synth_three_way_comparator_less_u8_u8,
>;

pub type __lazy_synth_three_way_comparator_c294 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_u32_pair_const_u32_bool_less,
    u32,
    pair<u32, bool>,
    __lazy_synth_three_way_comparator_less_u32_u32,
>;

pub type __lazy_synth_three_way_comparator_a1fe = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_u32_pair_const_u32_i32_less,
    u32,
    pair<u32, i32>,
    __lazy_synth_three_way_comparator_less_u32_u32,
>;

#[cfg(feature = "mksnapshot")]
pub type __lazy_synth_three_way_comparator_7deb = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_u32_99f2,
    u32,
    pair<u32, list_RootIndex>,
    __lazy_synth_three_way_comparator_less_u32_u32,
>;

pub type __lazy_synth_three_way_comparator_8144 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_u32_pair_const_u32_string_less,
    u32,
    pair_const_u32_string,
    __lazy_synth_three_way_comparator_less_u32_u32,
>;

pub type __lazy_synth_three_way_comparator_db7e = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_u32_8433,
    u32,
    pair<u32, vector_pair_u32_u8>,
    __lazy_synth_three_way_comparator_less_u32_u32,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_bbc6 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_u32_b776,
    u32,
    pair<u32, vector_pair_u32_CallTargetVector>,
    __lazy_synth_three_way_comparator_less_u32_u32,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_5c7d = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_u32_c43e,
    u32,
    pair<u32, vector_UniqueArray_i8>,
    __lazy_synth_three_way_comparator_less_u32_u32,
>;

pub type __lazy_synth_three_way_comparator_fdb8 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_u32_pair_const_u32_u32_less_u32,
    u32,
    pair<u32, u32>,
    __lazy_synth_three_way_comparator_less_u32_u32_u32,
>;

pub type __lazy_synth_three_way_comparator_4a94 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_u32_pair_const_u32_u32_less,
    u32,
    pair<u32, u32>,
    __lazy_synth_three_way_comparator_less_u32_u32,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_cf4c = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_u32_59e3,
    u32,
    pair_const_u32_e47d,
    __lazy_synth_three_way_comparator_less_u32_u32,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_f512 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_u32_e5ba,
    u32,
    pair<u32, *mut NodeObservation>,
    __lazy_synth_three_way_comparator_less_u32_u32,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_ee09 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_u32_47bc,
    u32,
    pair_const_u32_4915,
    __lazy_synth_three_way_comparator_less_u32_u32,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_9ef3 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_u32_bf5c,
    u32,
    pair<u32, *mut Uint32Constant>,
    __lazy_synth_three_way_comparator_less_u32_u32,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_cd1d = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_u32_1de1,
    u32,
    pair<u32, MovableLabel>,
    __lazy_synth_three_way_comparator_less_u32_u32,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_bcf4 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_u32_pair_const_u32_NameMap_less,
    u32,
    pair_const_u32_NameMap,
    __lazy_synth_three_way_comparator_less_u32_u32,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_b54d = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_u32_a98f,
    u32,
    pair<u32, CompilationPriority>,
    __lazy_synth_three_way_comparator_less_u32_u32,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_dc6c = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_u32_40a2,
    u32,
    pair<u32, WireBytesRef>,
    __lazy_synth_three_way_comparator_less_u32_u32,
>;

pub type __lazy_synth_three_way_comparator_4ab9 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_usize_pair_const_usize_bool_less,
    usize,
    pair<usize, bool>,
    __lazy_synth_three_way_comparator_less_usize_usize,
>;

pub type __lazy_synth_three_way_comparator_6459 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_usize_pair_const_usize_i32_less,
    usize,
    pair<usize, i32>,
    __lazy_synth_three_way_comparator_less_usize_usize,
>;

#[cfg(feature = "redline")]
pub type __lazy_synth_three_way_comparator_0148 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_usize_ea94,
    usize,
    pair<usize, Fuzzer_SignatureInfo>,
    __lazy_synth_three_way_comparator_less_usize_usize,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_9bc3 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_usize_a3ba,
    usize,
    pair_const_usize_0dee,
    __lazy_synth_three_way_comparator_less_usize_usize_usize,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_d3a4 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_usize_8b61,
    usize,
    pair_const_usize_0dee,
    __lazy_synth_three_way_comparator_less_usize_usize,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_eca9 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_usize_842e,
    usize,
    pair<usize, unique_ptr_AllocationNode>,
    __lazy_synth_three_way_comparator_less_usize_usize,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_eec5 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_usize_cbf3,
    usize,
    pair<usize, unique_ptr_WasmCode>,
    __lazy_synth_three_way_comparator_less_usize_usize_usize,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_1e9f = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_usize_d1f2,
    usize,
    pair<usize, unique_ptr_WasmCode>,
    __lazy_synth_three_way_comparator_less_usize_usize,
>;

pub type __lazy_synth_three_way_comparator_4590 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_usize_521d,
    usize,
    pair<usize, vector_ElementOfImplCorpusType>,
    __lazy_synth_three_way_comparator_less_usize_usize,
>;

pub type __lazy_synth_three_way_comparator_46ae = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_usize_pair_const_usize_u32_less,
    usize,
    pair<usize, u32>,
    __lazy_synth_three_way_comparator_less_usize_usize,
>;

pub type __lazy_synth_three_way_comparator_47cc = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_usize_c96a,
    usize,
    pair<usize, usize>,
    __lazy_synth_three_way_comparator_less_usize_usize_usize,
>;

pub type __lazy_synth_three_way_comparator_0f28 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_usize_2412,
    usize,
    pair<usize, usize>,
    __lazy_synth_three_way_comparator_less_usize_usize,
>;

#[cfg(feature = "unittests")]
pub type __lazy_synth_three_way_comparator_9fa7 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_usize_4429,
    usize,
    pair_const_usize_MoveOnlyType_usize,
    __lazy_synth_three_way_comparator_less_usize_usize,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_6c8d = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_usize_1453,
    usize,
    pair<usize, AddressToTraceMap_RangeStack>,
    __lazy_synth_three_way_comparator_less_usize_usize_usize,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_936b = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_usize_35e0,
    usize,
    pair<usize, AddressToTraceMap_RangeStack>,
    __lazy_synth_three_way_comparator_less_usize_usize,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_785c = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_usize_564f,
    usize,
    pair<usize, InstructionStreamMap_CodeEntryMapInfo>,
    __lazy_synth_three_way_comparator_less_usize_usize_usize,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_7b82 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_usize_e9ea,
    usize,
    pair<usize, ThreadIsolation_JitAllocation>,
    __lazy_synth_three_way_comparator_less_usize_usize_usize,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_f55b = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_usize_0939,
    usize,
    pair<usize, ThreadIsolation_JitAllocation>,
    __lazy_synth_three_way_comparator_less_usize_usize,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_e09f = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_usize_a947,
    usize,
    pair<usize, *mut ThreadIsolation_JitPage>,
    __lazy_synth_three_way_comparator_less_usize_usize_usize,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_17d9 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_usize_116c,
    usize,
    pair<usize, *mut ThreadIsolation_JitPage>,
    __lazy_synth_three_way_comparator_less_usize_usize,
>;

pub type __lazy_synth_three_way_comparator_b3c3 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_usize_bf4e,
    usize,
    pair<usize, WasmCodePointer>,
    __lazy_synth_three_way_comparator_less_usize_usize,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_c017 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_usize_72b6,
    usize,
    pair<usize, *mut Float64Constant>,
    __lazy_synth_three_way_comparator_less_usize_usize,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_ae2d = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_usize_66a1,
    usize,
    pair<usize, *mut HeapConstant>,
    __lazy_synth_three_way_comparator_less_usize_usize,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_d37e = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_usize_e4af,
    usize,
    pair<usize, *mut HoleyFloat64Constant>,
    __lazy_synth_three_way_comparator_less_usize_usize,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_e69f = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_usize_dd84,
    usize,
    pair<usize, *mut WasmCode>,
    __lazy_synth_three_way_comparator_less_usize_usize_usize,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_ed44 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_usize_eca2,
    usize,
    pair<usize, *mut WasmCode>,
    __lazy_synth_three_way_comparator_less_usize_usize,
>;

#[cfg(feature = "shell")]
pub type __lazy_synth_three_way_comparator_2e26 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_Isolate_ptr_771d,
    *mut Isolate,
    pair<*mut Isolate, pair_Global_Function_Global_Context>,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, *mut Isolate>,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_62cc = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_Isolate_ptr_9118,
    *mut Isolate,
    pair_Isolate_ptr_3e0a,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, *mut Isolate>,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_1ce3 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_Isolate_ptr_6182,
    *mut Isolate,
    pair<*mut Isolate, WasmCompileControls>,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, *mut Isolate>,
>;

#[cfg(feature = "unittests")]
pub type __lazy_synth_three_way_comparator_a6eb = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_u32_pair_const_u32_i32_less,
    Isolate_UseCounterFeature,
    pair<u32, i32>,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, u32>,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_aca2 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_Vector_const_u32_3f02,
    base_Vector_d161b<u32>,
    pair_const_Vector_const_u32_Tree_ptr,
    __lazy_synth_three_way_comparator_e8ae,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_e93c = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_Isolate_ptr_ebe2,
    *mut crate::src::execution::isolate::Isolate,
    pair<*mut crate::src::execution::isolate::Isolate, FutexWaitList_HeadAndTail>,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, *mut crate::src::execution::isolate::Isolate>,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_fc72 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_Label_ptr_f92a,
    *mut Label,
    pair<*mut Label, vector_i32>,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, *mut Label>,
>;

#[cfg(feature = "unittests")]
pub type __lazy_synth_three_way_comparator_b5b6 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_b2bd,
    MachineRepresentation,
    pair<u8, i32>,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, u8>,
>;

#[cfg(feature = "unittests")]
pub type __lazy_synth_three_way_comparator_2194 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_62c0,
    MachineRepresentation,
    pair<MachineRepresentation, vector_AllocatedOperand>,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, u8>,
>;

#[cfg(feature = "unittests")]
pub type __lazy_synth_three_way_comparator_75f2 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_5c49,
    MachineRepresentation,
    pair<MachineRepresentation, vector_ConstantOperand>,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, u8>,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_38a7 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_RootIndex_32e9,
    RootIndex,
    pair<RootIndex, *mut RootConstant>,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, RootIndex>,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_d2a2 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_Tagged_Smi_b8ab,
    Tagged_Smi,
    pair<Tagged_Smi, u32>,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, Tagged_Smi>,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_42b0 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_Zone_ptr_238a,
    *mut Zone,
    pair<*mut Zone, usize>,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, *mut Zone>,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_f411 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_ZoneObject_ptr_80f5,
    *mut ZoneObject,
    pair<*mut ZoneObject, *mut AstNodeSourceRanges>,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, *mut ZoneObject>,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_cb49 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_MoveKey_a93b,
    MoveKey,
    pair<MoveKey, MoveOptimizer_MigrateMoves_Dummy>,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, MoveKey>,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_d1c0 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_MoveKey_1410,
    MoveKey,
    pair<MoveKey, usize>,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, MoveKey>,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_c016 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_BasicBlock_ptr_5259,
    *mut BasicBlock,
    pair<*mut BasicBlock, *mut Node>,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, *mut BasicBlock>,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_7f6a = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_Impl_ptr_dfb2,
    *mut CodeAssemblerVariable_Impl,
    pair<*mut CodeAssemblerVariable_Impl, __Cr_vector_Node_ptr_6063a>,
    __Cr___lazy_synth_three_way_comparator_e8545<CodeAssemblerVariable_ImplComparator, *mut CodeAssemblerVariable_Impl>,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_cd92 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_Impl_ptr_3c7b,
    *mut CodeAssemblerVariable_Impl,
    pair<*mut CodeAssemblerVariable_Impl, *mut Node>,
    __Cr___lazy_synth_three_way_comparator_e8545<CodeAssemblerVariable_ImplComparator, *mut CodeAssemblerVariable_Impl>,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_11d0 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_HeapObjectRef_d714,
    HeapObjectRef,
    pair<HeapObjectRef, *mut HeapConstant>,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, HeapObjectRef>,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_d4d4 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_HeapObjectRef_29c2,
    HeapObjectRef,
    pair<HeapObjectRef, *mut TrustedConstant>,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, HeapObjectRef>,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_1fb5 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_8202,
    *mut InstructionOperand,
    pair<*mut InstructionOperand, *mut UsePosition>,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, *mut InstructionOperand>,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_0e69 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_ae32,
    InstructionOperand,
    pair<InstructionOperand, i32>,
    __Cr___lazy_synth_three_way_comparator_e8545<OperandAsKeyLess, InstructionOperand>,
>;

#[cfg(feature = "unittests")]
pub type __lazy_synth_three_way_comparator_dc40 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_7acf,
    InstructionOperand,
    pair<InstructionOperand, u8>,
    __Cr___lazy_synth_three_way_comparator_e8545<CompareOperandModuloType, InstructionOperand>,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_293d = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_594b,
    InstructionOperand,
    pair<InstructionOperand, *mut Assessment>,
    __Cr___lazy_synth_three_way_comparator_e8545<OperandAsKeyLess, InstructionOperand>,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_9ef6 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_MapRef_5314,
    MapRef,
    pair_const_MapRef_ZoneVector_MapRef,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, MapRef>,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_c8b7 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_Node_ptr_79f7,
    *mut Node,
    pair_Node_ptr_ZoneCompactSet_MapRef,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, *mut Node>,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_b75c = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_Node_ptr_4544,
    *mut Node,
    pair_const_Node_ptr_e8ba,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, *mut Node>,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_f9f1 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_Node_ptr_c2bd,
    *mut Node,
    pair<*mut Node, CsaLoadElimination_FieldInfo>,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, *mut Node>,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_ab40 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_Node_ptr_8d02,
    *mut Node,
    pair<*mut Node, LoadElimination_FieldInfo>,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, *mut Node>,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_50f7 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_Node_ptr_1fb5,
    *mut Node,
    pair_Node_ptr_b17a,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, *mut Node>,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_66bb = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_Node_ptr_c868,
    *mut Node,
    pair<*mut Node, WasmLoadElimination_FieldOrElementValue>,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, *mut Node>,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_e23b = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_RpoNumber_f203,
    RpoNumber,
    pair<RpoNumber, *mut BlockAssessments>,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, RpoNumber>,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_8e55 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_RpoNumber_9b9c,
    RpoNumber,
    pair<RpoNumber, *mut RegisterAllocatorVerifier_DelayedAssessments>,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, RpoNumber>,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_9403 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_4410,
    *mut TopLevelLiveRange,
    pair<*mut TopLevelLiveRange, LinearScanAllocator_ChooseOneOfTwoPredecessorStates_Dummy>,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, *mut TopLevelLiveRange>,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_2148 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_b63c,
    *mut TopLevelLiveRange,
    pair<*mut TopLevelLiveRange, LinearScanAllocator_ComputeStateFromManyPredecessors_Vote>,
    __Cr___lazy_synth_three_way_comparator_e8545<
        LinearScanAllocator_ComputeStateFromManyPredecessors_TopLevelLiveRangeComparator,
        *mut TopLevelLiveRange,
    >,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_56dd = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_c40b,
    *mut TopLevelLiveRange,
    pair<*mut TopLevelLiveRange, i32>,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, *mut TopLevelLiveRange>,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_f5af = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_f607,
    *mut TopLevelLiveRange,
    pair<*mut TopLevelLiveRange, *mut AllocatedOperand>,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, *mut TopLevelLiveRange>,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_ca20 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_Variable_76ac,
    Variable,
    pair<Variable, *mut Node>,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, Variable>,
>;

#[cfg(feature = "unittests")]
pub type __lazy_synth_three_way_comparator_9876 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_Key_pair_const_Key_Key_less,
    InterpreterState_Key,
    pair<InterpreterState_Key, InterpreterState_Key>,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, InterpreterState_Key>,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_7e2b = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_OpIndex_cade,
    OpIndex,
    pair<OpIndex, usize>,
    __lazy_synth_three_way_comparator_less_OpIndex_OpIndex_OpIndex,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_1817 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_OpIndex_756b,
    OpIndex,
    pair<OpIndex, usize>,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, OpIndex>,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_5d92 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_OpIndex_3734,
    OpIndex,
    pair<OpIndex, SmallMap_map_OpIndex_OpIndex_4_equal_key>,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, OpIndex>,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_70f1 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_OpIndex_166f,
    OpIndex,
    pair<OpIndex, OpIndex>,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, OpIndex>,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_d155 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_c8df,
    *mut InlinedAllocation,
    pair<*mut InlinedAllocation, SmallZoneVector_InlinedAllocation_ptr_2>,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, *mut InlinedAllocation>,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_87a0 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_ValueNode_ptr_cfce,
    *mut ValueNode,
    pair<*mut ValueNode, BoundsCheckEliminationProcessor_BoundsCheckInfo>,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, *mut ValueNode>,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_46fc = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_ValueNode_ptr_6497,
    *mut ValueNode,
    pair<*mut ValueNode, LiveRangeAndNextUseProcessor_NodeUse>,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, *mut ValueNode>,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_de74 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_ValueNode_ptr_83e5,
    *mut ValueNode,
    pair<*mut ValueNode, Range>,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, *mut ValueNode>,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_9017 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_Capture_ptr_ab2b,
    *mut Capture,
    pair_6a94,
    __lazy_synth_three_way_comparator_CaptureNameLess_21b2,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_1746 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_Capture_ptr_c936,
    *mut Capture,
    pair_6a94,
    __lazy_synth_three_way_comparator_CaptureNameLess_3c6d,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_cd47 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_Capture_ptr_b678,
    *mut Capture,
    pair_6a94,
    __lazy_synth_three_way_comparator_CaptureNameLess_23a6,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_21d6 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_Capture_ptr_1b9d,
    *mut Capture,
    pair_6a94,
    __lazy_synth_three_way_comparator_CaptureNameLess_a668,
>;

#[cfg(feature = "torque_base")]
pub type __lazy_synth_three_way_comparator_d486 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_4726,
    *mut InstanceTypeTree,
    pair<*mut InstanceTypeTree, unique_ptr_InstanceTypeTree>,
    __Cr___lazy_synth_three_way_comparator_e8545<CompareUnconstrainedTypes, *mut InstanceTypeTree>,
>;

#[cfg(feature = "torque_base")]
pub type __lazy_synth_three_way_comparator_1f98 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_9683,
    DefinitionLocation,
    pair_const_DefinitionLocation_string,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, DefinitionLocation>,
>;

#[cfg(feature = "torque_base")]
pub type __lazy_synth_three_way_comparator_4c00 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_SourceId_621f,
    SourceId,
    pair<SourceId, set_SourceId>,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, SourceId>,
>;

#[cfg(feature = "torque_base")]
pub type __lazy_synth_three_way_comparator_5386 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_SourceId_11ea,
    SourceId,
    pair<SourceId, vector_c912>,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, SourceId>,
>;

#[cfg(feature = "torque_base")]
pub type __lazy_synth_three_way_comparator_f5d4 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_SourceId_e507,
    SourceId,
    pair<SourceId, vector_Declarable_ptr>,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, SourceId>,
>;

#[cfg(feature = "torque_base")]
pub type __lazy_synth_three_way_comparator_d0ed = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_SourceId_2240,
    SourceId,
    pair<SourceId, GlobalContext_PerFileStreams>,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, SourceId>,
>;

#[cfg(feature = "torque_base")]
pub type __lazy_synth_three_way_comparator_e59c = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_SourceId_89a7,
    SourceId,
    pair_const_SourceId_4ea1,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, SourceId>,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_284b = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_Key_1ffc,
    NativeModuleCache_Key,
    pair<NativeModuleCache_Key, optional_weak_ptr_NativeModule>,
    __lazy_synth_three_way_comparator_less_Key_Key_Key,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_95cb = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_Key_c004,
    NativeModuleCache_Key,
    pair<NativeModuleCache_Key, optional_weak_ptr_NativeModule>,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, NativeModuleCache_Key>,
>;

#[cfg(feature = "testing")]
pub type __lazy_synth_three_way_comparator_6e73 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_WasmOpcode_a474,
    WasmOpcode,
    pair<WasmOpcode, map_i32_u32>,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, u32>,
>;

#[cfg(feature = "unittests")]
pub type __lazy_synth_three_way_comparator_3cb9 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_ShuffleKey_cbe1,
    ShuffleKey,
    pair_const_ShuffleKey_6bb4,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, u32>,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_6a02 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_String16_25e0,
    String16,
    pair<String16, unique_ptr_DisassemblyCollectorImpl>,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, String16>,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_7bd7 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_String16_bcbc,
    String16,
    pair<String16, unique_ptr_Location>,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, String16>,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_6217 = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_String16_1171,
    String16,
    pair<String16, V8DebuggerAgentImpl_BreakpointInfo>,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, String16>,
>;

#[cfg(feature = "v8")]
pub type __lazy_synth_three_way_comparator_d8dd = __Cr___lazy_synth_three_way_comparator_c37e7<
    __map_value_compare_void_ptr_5220,
    *mut rt::c_void,
    pair<*mut rt::c_void, FutexWaitList_HeadAndTail>,
    __Cr___lazy_synth_three_way_comparator_e8545<__Cr_less_8c751, *mut rt::c_void>,
>;

impl<_LHS: Copy, T: Copy, U: Copy>
    __Cr___lazy_synth_three_way_comparator_c37e7<
        __map_value_compare<_LHS, pair<_LHS, T>, U>,
        _LHS,
        pair<_LHS, T>,
        __Cr___lazy_synth_three_way_comparator_e8545<U, _LHS>,
    >
{
    #[inline]
    pub unsafe fn __Cr_new_T_c446b(__comp: *const __map_value_compare<_LHS, pair<_LHS, T>, U>) -> Self {
        Self {
            __comp_: __Cr___lazy_synth_three_way_comparator_e8545::<U, _LHS>::new(__map_value_compare::<
                _LHS,
                pair<_LHS, T>,
                U,
            >::key_comp(__comp)),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_call_T_T_const_8a143(
        this: *const Self,
        __lhs: *const _LHS,
        __rhs: *const pair<_LHS, T>,
    ) -> __lazy_compare_result<U, _LHS> {
        __Cr___lazy_synth_three_way_comparator_e8545::<U, _LHS>::call(
            &raw const (*this).__comp_,
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy, _LHS: Copy>
    __Cr___lazy_synth_three_way_comparator_c37e7<
        __map_value_compare<T, pair<T, U>, V>,
        _LHS,
        pair<T, U>,
        __Cr___lazy_synth_three_way_comparator_5b513<V, _LHS, T>,
    >
{
    #[inline]
    pub unsafe fn __Cr_new_T_3d827(__comp: *const __map_value_compare<T, pair<T, U>, V>) -> Self {
        Self {
            __comp_: __Cr___lazy_synth_three_way_comparator_5b513::<V, _LHS, T>::new(*__map_value_compare::<
                T,
                pair<T, U>,
                V,
            >::key_comp(__comp)),
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy>
    __Cr___lazy_synth_three_way_comparator_c37e7<
        __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, __Cr_less_8c751>,
        basic_string_view<i8, char_traits_i8>,
        pair<basic_string<i8>, T>,
        __lazy_synth_three_way_comparator_less_string_view_const_string,
    >
{
    #[inline]
    pub unsafe fn call_string_view_ref_T_const(
        this: *const Self,
        __lhs: basic_string_view<i8, char_traits_i8>,
        __rhs: *const pair<basic_string<i8>, T>,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_string_view_const_string::call_string_view_ref_string_ref(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl<T: Copy>
    __Cr___lazy_synth_three_way_comparator_c37e7<
        __map_value_compare<i32, pair<i32, T>, __Cr_less_8c751>,
        i32,
        pair<i32, T>,
        __lazy_synth_three_way_comparator_less_i32_i32,
    >
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_call_i32_ref_T_const_d1411(
        this: *const Self,
        __lhs: i32,
        __rhs: *const pair<i32, T>,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_i32_i32::call_i32_ref(__lhs, (*__rhs).first)
    }
}

impl<T: Copy, U: Copy>
    __Cr___lazy_synth_three_way_comparator_c37e7<
        __map_value_compare<i32, pair<i32, T>, U>,
        i32,
        pair<i32, T>,
        __Cr___lazy_synth_three_way_comparator_5b513<U, i32, i32>,
    >
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_call_i32_ref_T_const_efca1(
        this: *const Self,
        __lhs: i32,
        __rhs: pair<i32, T>,
    ) -> __eager_compare_result {
        __Cr___lazy_synth_three_way_comparator_5b513::<U, i32, i32>::call_i32_ref(__lhs, __rhs.first)
    }
}

impl<T: Copy>
    __Cr___lazy_synth_three_way_comparator_c37e7<
        __map_value_compare<isize, pair<isize, T>, __Cr_less_8c751>,
        isize,
        pair<isize, T>,
        __lazy_synth_three_way_comparator_less_isize_isize,
    >
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_isize_ref(this: *const Self, __lhs: isize, __rhs: pair<isize, T>) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_isize_isize::call_isize_ref(__lhs, __rhs.first)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    __Cr___lazy_synth_three_way_comparator_c37e7<
        __map_value_compare<pair<i32, String16>, pair<pair<i32, String16>, T>, __Cr_less_8c751>,
        pair<i32, String16>,
        pair<pair<i32, String16>, T>,
        __lazy_synth_three_way_comparator_less_72ce,
    >
{
    #[inline]
    pub unsafe fn call_pair_i32_String16_ref(
        this: *const Self,
        __lhs: *const pair<i32, String16>,
        __rhs: *const pair<pair<i32, String16>, T>,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_72ce::call_pair_i32_String16_ref(__lhs, &raw const (*__rhs).first)
    }
}

impl<T: Copy, U: Copy>
    __Cr___lazy_synth_three_way_comparator_c37e7<
        __map_value_compare<pair_const_string_i32, pair<pair_const_string_i32, T>, U>,
        pair_const_string_i32,
        pair<pair_const_string_i32, T>,
        __Cr___lazy_synth_three_way_comparator_5b513<U, pair_const_string_i32, pair_const_string_i32>,
    >
{
    #[cfg(feature = "shell")]
    #[inline]
    pub unsafe fn __Cr_call_T_T_const_d4621(
        this: *const Self,
        __lhs: *const pair_const_string_i32,
        __rhs: *const pair<pair_const_string_i32, T>,
    ) -> __eager_compare_result {
        __Cr___lazy_synth_three_way_comparator_5b513::<U, pair_const_string_i32, pair_const_string_i32>::__Cr_call_T_T_2dbbf(__lhs, &raw const (*__rhs).first)
    }
}

impl<T: Copy>
    __Cr___lazy_synth_three_way_comparator_c37e7<
        __map_value_compare<pair<usize, usize>, pair<pair<usize, usize>, T>, __Cr_less_8c751>,
        pair<usize, usize>,
        pair<pair<usize, usize>, T>,
        __lazy_synth_three_way_comparator_less_e3ed,
    >
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_pair_usize_usize_ref(
        this: *const Self,
        __lhs: pair<usize, usize>,
        __rhs: *const pair<pair<usize, usize>, T>,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_e3ed::call_pair_usize_usize_ref(__lhs, (*__rhs).first)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    __Cr___lazy_synth_three_way_comparator_c37e7<
        __map_value_compare<pair<*mut Node, usize>, pair<pair<*mut Node, usize>, T>, __Cr_less_8c751>,
        pair<*mut Node, usize>,
        pair<pair<*mut Node, usize>, T>,
        __lazy_synth_three_way_comparator_less_ef18,
    >
{
    #[inline]
    pub unsafe fn call_pair_Node_ptr_usize_ref(
        this: *const Self,
        __lhs: pair<*mut Node, usize>,
        __rhs: *const pair<pair<*mut Node, usize>, T>,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_ef18::call_pair_Node_ptr_usize_ref(__lhs, (*__rhs).first)
    }
}

impl<T: Copy>
    __Cr___lazy_synth_three_way_comparator_c37e7<
        __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, __Cr_less_8c751>,
        *const i8,
        pair<basic_string<i8>, T>,
        __lazy_synth_three_way_comparator_less_const_i8_ptr_string,
    >
{
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn call_i8_ptr_ref(
        this: *const Self,
        __lhs: *const i8,
        __rhs: *const pair<basic_string<i8>, T>,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_const_i8_ptr_string::call_i8_ptr_ref(__lhs, &raw const (*__rhs).first)
    }
}

impl<T: Copy, U: Copy>
    __Cr___lazy_synth_three_way_comparator_c37e7<
        __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, U>,
        basic_string<i8>,
        pair<basic_string<i8>, T>,
        __Cr___lazy_synth_three_way_comparator_5b513<U, basic_string<i8>, basic_string<i8>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_call_string_ref_T_const_45755(
        this: *const Self,
        __lhs: *const basic_string<i8>,
        __rhs: *const pair<basic_string<i8>, T>,
    ) -> __eager_compare_result {
        __Cr___lazy_synth_three_way_comparator_5b513::<U, basic_string<i8>, basic_string<i8>>::__Cr_call_string_ref_string_ref_6ab6d(__lhs, &raw const (*__rhs).first)
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __Cr_call_string_ref_T_const_1b853(
        this: *const Self,
        __lhs: *const basic_string<i8>,
        __rhs: *const pair<basic_string<i8>, T>,
    ) -> __eager_compare_result {
        __Cr___lazy_synth_three_way_comparator_5b513::<U, basic_string<i8>, basic_string<i8>>::__Cr_call_string_ref_string_ref_2c73d(__lhs, &raw const (*__rhs).first)
    }
}

impl<T: Copy, const N: usize>
    __Cr___lazy_synth_three_way_comparator_c37e7<
        __map_value_compare<basic_string<i8>, pair<basic_string<i8>, T>, __Cr_less_8c751>,
        [i8; N],
        pair<basic_string<i8>, T>,
        __Cr___lazy_synth_three_way_comparator_5b513<__Cr_less_8c751, [i8; N], basic_string<i8>>,
    >
{
    #[inline]
    pub unsafe fn call_i8_array_ref_T_const(
        this: *const Self,
        __lhs: *const [i8; N],
        __rhs: *const pair<basic_string<i8>, T>,
    ) -> __eager_compare_result {
        __Cr___lazy_synth_three_way_comparator_5b513::<__Cr_less_8c751, [i8; N], basic_string<i8>>::__Cr_call_i8_array_ref_string_ref_e79f9(__lhs, &raw const (*__rhs).first)
    }
}

#[cfg(feature = "torque_base")]
impl<const N: usize>
    __Cr___lazy_synth_three_way_comparator_c37e7<
        __map_value_compare_string_5280,
        [i8; N],
        pair_const_string_JsonValue,
        __Cr___lazy_synth_three_way_comparator_5b513<__Cr_less_8c751, [i8; N], basic_string<i8>>,
    >
{
    #[inline]
    pub unsafe fn call_i8_array_ref_pair_const_string_JsonValue_ref_co(
        this: *const Self,
        __lhs: *const [i8; N],
        __rhs: *const pair_const_string_JsonValue,
    ) -> __eager_compare_result {
        __Cr___lazy_synth_three_way_comparator_5b513::<__Cr_less_8c751, [i8; N], basic_string<i8>>::__Cr_call_i8_array_ref_string_ref_bcfbb(__lhs, &raw const (*__rhs).first)
    }
}

impl<T: Copy, U: Copy>
    __Cr___lazy_synth_three_way_comparator_c37e7<
        __map_value_compare<u32, pair<u32, T>, U>,
        u32,
        pair<u32, T>,
        __Cr___lazy_synth_three_way_comparator_5b513<U, u32, u32>,
    >
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_call_u32_ref_T_const_d543d(
        this: *const Self,
        __lhs: u32,
        __rhs: pair<u32, T>,
    ) -> __eager_compare_result {
        __Cr___lazy_synth_three_way_comparator_5b513::<U, u32, u32>::call_u32_ref(__lhs, __rhs.first)
    }
}

impl<T: Copy>
    __Cr___lazy_synth_three_way_comparator_c37e7<
        __map_value_compare<u32, pair<u32, T>, __Cr_less_8c751>,
        u32,
        pair<u32, T>,
        __lazy_synth_three_way_comparator_less_u32_u32,
    >
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_call_u32_ref_T_const_5d0e3(
        this: *const Self,
        __lhs: u32,
        __rhs: *const pair<u32, T>,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_u32_u32::call_u32_ref(__lhs, (*__rhs).first)
    }
}

impl<T: Copy, U: Copy>
    __Cr___lazy_synth_three_way_comparator_c37e7<
        __map_value_compare<usize, pair<usize, T>, U>,
        usize,
        pair<usize, T>,
        __Cr___lazy_synth_three_way_comparator_5b513<U, usize, usize>,
    >
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_call_usize_ref_T_const_30bf5(
        this: *const Self,
        __lhs: usize,
        __rhs: pair<usize, T>,
    ) -> __eager_compare_result {
        __Cr___lazy_synth_three_way_comparator_5b513::<U, usize, usize>::call_usize_ref(__lhs, __rhs.first)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_call_usize_ref_T_const_37b37(
        this: *const Self,
        __lhs: usize,
        __rhs: *const pair<usize, T>,
    ) -> __eager_compare_result {
        __Cr___lazy_synth_three_way_comparator_5b513::<U, usize, usize>::call_usize_ref(__lhs, (*__rhs).first)
    }
}

#[inline]
pub unsafe fn swap<_Key: Copy, T: Copy>(
    __x: *mut __map_value_compare<_Key, pair<_Key, T>, __Cr_less_755af<_Key>>,
    __y: *mut __map_value_compare<_Key, pair<_Key, T>, __Cr_less_755af<_Key>>,
) {
    __map_value_compare::<_Key, pair<_Key, T>, __Cr_less_755af<_Key>>::swap(__x, __y);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator<_TreeIterator> {
    pub __i_: _TreeIterator,
}

impl<T: Copy, U: Copy, V: Copy> __map_iterator<__tree_iterator<__value_type<T, U>, *mut V>> {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i_: __tree_iterator::<__value_type<T, U>, *mut V>::new() } }

    #[inline]
    pub unsafe fn new_T(__i: __tree_iterator<__value_type<T, U>, *mut V>) -> Self { Self { __i_: __i } }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator::<__value_type<T, U>, *mut V>::op_inc(&raw mut (*this).__i_);
        this
    }

    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let t = *this;
        Self::op_inc(this);
        t
    }

    #[inline]
    pub unsafe fn __Cr_op_dec_14cbf(this: *mut Self) -> *mut Self {
        __tree_iterator::<__value_type<T, U>, *mut V>::__Cr_op_dec_3f197(&raw mut (*this).__i_);
        this
    }
}

impl<T: Copy, U: Copy>
    __map_iterator<__tree_iterator<__value_type<T, U>, *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>>>
{
    #[inline]
    pub unsafe fn __Cr_op_deref_const_c8ca7(this: *const Self) -> *mut pair<T, U> {
        __tree_iterator::<__value_type<T, U>, *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>>::__Cr_op_deref_const_4cf61(&raw const (*this).__i_)
    }

    #[inline]
    pub unsafe fn __Cr_op_arrow_const_f7497(this: *const Self) -> *mut pair<T, U> {
        pointer_traits::<*mut pair<T, U>>::pointer_to(__tree_iterator::<
            __value_type<T, U>,
            *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>,
        >::__Cr_op_deref_const_4cf61(&raw const (*this).__i_))
    }
}

impl<T: Copy, U: Copy>
    __map_iterator<__tree_iterator<__value_type<T, U>, *mut __Cr___tree_node_51565<__value_type<T, U>, pair<T, U>>>>
{
    #[inline]
    pub unsafe fn __Cr_op_deref_const_a5d6b(this: *const Self) -> *mut pair<T, U> {
        __tree_iterator::<__value_type<T, U>, *mut __Cr___tree_node_51565<__value_type<T, U>, pair<T, U>>>::__Cr_op_deref_const_dce95(&raw const (*this).__i_)
    }

    #[inline]
    pub unsafe fn __Cr_op_arrow_const_d543d(this: *const Self) -> *mut pair<T, U> {
        pointer_traits::<*mut pair<T, U>>::pointer_to(__tree_iterator::<
            __value_type<T, U>,
            *mut __Cr___tree_node_51565<__value_type<T, U>, pair<T, U>>,
        >::__Cr_op_deref_const_dce95(&raw const (*this).__i_))
    }
}

impl<T: Copy>
    __map_iterator<
        __tree_iterator<__value_type<usize, T>, *mut __Cr___tree_node_c55ed<__value_type<usize, T>, pair<usize, T>>>,
    >
{
    #[inline]
    pub unsafe fn op_post_dec(this: *mut Self, p1: i32) -> Self {
        let t = *this;
        Self::__Cr_op_dec_14cbf(this);
        t
    }
}

#[inline]
pub unsafe fn __Cr_op_eq_T_T_414b9<T: Copy, U: Copy, V: Copy>(
    __x: __map_iterator<__tree_iterator<__value_type<T, U>, *mut V>>,
    __y: __map_iterator<__tree_iterator<__value_type<T, U>, *mut V>>,
) -> bool {
    __Cr_op_eq_T_T_e4bd9::<__value_type<T, U>, V>(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn __Cr_op_ne_T_T_c0603<T: Copy, U: Copy, V: Copy>(
    __x: __map_iterator<__tree_iterator<__value_type<T, U>, *mut V>>,
    __y: __map_iterator<__tree_iterator<__value_type<T, U>, *mut V>>,
) -> bool {
    __Cr_op_ne_T_T_a0ca9::<__value_type<T, U>, V>(__x.__i_, __y.__i_)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator<_TreeIterator> {
    pub __i_: _TreeIterator,
}

impl<T: Copy, U: Copy, V: Copy> __map_const_iterator<__tree_const_iterator<__value_type<T, U>, *mut V>> {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i_: __tree_const_iterator::<__value_type<T, U>, *mut V>::new() } }

    #[inline]
    pub unsafe fn __Cr_new_T_dfe2f(__i: __tree_const_iterator<__value_type<T, U>, *mut V>) -> Self {
        Self { __i_: __i }
    }

    #[inline]
    pub unsafe fn __Cr_new_T_d1179(__i: __map_iterator<__tree_iterator<__value_type<T, U>, *mut V>>) -> Self {
        Self { __i_: __tree_const_iterator::<__value_type<T, U>, *mut V>::__Cr_new_T_f762f(__i.__i_) }
    }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_const_iterator::<__value_type<T, U>, *mut V>::op_inc(&raw mut (*this).__i_);
        this
    }

    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let t = *this;
        Self::op_inc(this);
        t
    }

    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        __tree_const_iterator::<__value_type<T, U>, *mut V>::op_dec(&raw mut (*this).__i_);
        this
    }

    #[inline]
    pub unsafe fn op_post_dec(this: *mut Self, p1: i32) -> Self {
        let t = *this;
        Self::op_dec(this);
        t
    }
}

impl<T: Copy, U: Copy>
    __map_const_iterator<
        __tree_const_iterator<__value_type<T, U>, *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_op_deref_const_ff0ab(this: *const Self) -> *const pair<T, U> {
        __tree_const_iterator::<__value_type<T, U>, *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>>::__Cr_op_deref_const_5e1ef(&raw const (*this).__i_)
    }

    #[inline]
    pub unsafe fn __Cr_op_arrow_const_d574b(this: *const Self) -> *const pair<T, U> {
        pointer_traits::<*const pair<T, U>>::pointer_to(__tree_const_iterator::<
            __value_type<T, U>,
            *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>,
        >::__Cr_op_deref_const_5e1ef(&raw const (*this).__i_))
    }
}

impl<T: Copy, U: Copy>
    __map_const_iterator<
        __tree_const_iterator<__value_type<T, U>, *mut __Cr___tree_node_51565<__value_type<T, U>, pair<T, U>>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_op_deref_const_cfabb(this: *const Self) -> *const pair<T, U> {
        __tree_const_iterator::<__value_type<T, U>, *mut __Cr___tree_node_51565<__value_type<T, U>, pair<T, U>>>::__Cr_op_deref_const_d92db(&raw const (*this).__i_)
    }

    #[inline]
    pub unsafe fn __Cr_op_arrow_const_58c93(this: *const Self) -> *const pair<T, U> {
        pointer_traits::<*const pair<T, U>>::pointer_to(__tree_const_iterator::<
            __value_type<T, U>,
            *mut __Cr___tree_node_51565<__value_type<T, U>, pair<T, U>>,
        >::__Cr_op_deref_const_d92db(&raw const (*this).__i_))
    }
}

#[inline]
pub unsafe fn __Cr_op_eq_T_T_70eaf<T: Copy, U: Copy, V: Copy>(
    __x: __map_const_iterator<__tree_const_iterator<__value_type<T, U>, *mut V>>,
    __y: __map_const_iterator<__tree_const_iterator<__value_type<T, U>, *mut V>>,
) -> bool {
    __Cr_op_eq_T_T_750d1::<__value_type<T, U>, V>(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn __Cr_op_ne_T_T_02a41<T: Copy, U: Copy, V: Copy>(
    __x: __map_const_iterator<__tree_const_iterator<__value_type<T, U>, *mut V>>,
    __y: __map_const_iterator<__tree_const_iterator<__value_type<T, U>, *mut V>>,
) -> bool {
    __Cr_op_ne_T_T_76893::<__value_type<T, U>, V>(__x.__i_, __y.__i_)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_map_a2b55<_Key, _Tp, _Compare, _Allocator> {
    pub __tree_:
        __Cr___tree_16ad7<__value_type<_Key, _Tp>, __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>, _Allocator>,
    pub _of: std::marker::PhantomData<(_Key, _Tp, _Compare, _Allocator)>,
}

#[cfg(feature = "benchmarks")]
pub type map_c042 = __Cr_map_a2b55<
    *mut WrapperTypeInfo,
    Global<ObjectTemplate>,
    __Cr_less_755af<*mut WrapperTypeInfo>,
    allocator<pair_6126>,
>;

#[cfg(feature = "torque_base")]
pub type map_fn_Symbol = __Cr_map_a2b55<
    Option<unsafe fn(*mut *const i8) -> bool>,
    Symbol,
    __Cr_less_755af<Option<unsafe fn(*mut *const i8) -> bool>>,
    allocator<pair_const_fn_Symbol>,
>;

pub type map_const_string_const_string_less =
    __Cr_map_a2b55<basic_string<i8>, basic_string<i8>, __Cr_less_8c751, allocator<pair_const_string_const_string>>;

#[cfg(feature = "v8")]
pub type map_const_string_MeasureUnit_less =
    __Cr_map_a2b55<basic_string<i8>, MeasureUnit, __Cr_less_8c751, allocator<pair_const_string_MeasureUnit>>;

#[cfg(feature = "v8")]
pub type map_const_u8_ptr_15b2 =
    __Cr_map_a2b55<*const u8, *mut PageMemoryRegion, __Cr_less_755af<*const u8>, allocator_455b>;

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_map_70abd<_Key, _Tp, _Compare, T> {
    pub __tree_: __Cr___tree_07227<
        __value_type<_Key, _Tp>,
        __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
        ZoneAllocator<pair<_Key, _Tp>>,
        ZoneAllocator<T>,
    >,
    pub _of: std::marker::PhantomData<(_Key, _Tp, _Compare, T)>,
}

#[cfg(feature = "v8")]
pub type map_ea5a = __Cr_map_70abd<
    *const AstRawString,
    *const SourceTextModuleDescriptor_Entry,
    __Cr_less_755af<*const AstRawString>,
    __tree_node_c9a1,
>;

#[cfg(feature = "v8")]
pub type map_40e3 = __Cr_map_70abd<
    *const AstRawString,
    *const SourceTextModuleDescriptor_Entry,
    SourceTextModuleDescriptor_AstRawStringComparer,
    __tree_node_c9a1,
>;

#[cfg(feature = "v8")]
pub type map_ff67 = __Cr_map_70abd<
    *const AstRawString,
    pair<*const AstRawString, Scanner_Location>,
    ImportAttributesKeyComparer,
    __Cr___tree_node_c55ed<__value_type_9c3c, pair_e2bc>,
>;

#[cfg(feature = "v8")]
pub type map_7e33 = __Cr_map_70abd<
    *const AstRawString,
    *mut SourceTextModuleDescriptor_Entry,
    SourceTextModuleDescriptor_AstRawStringComparer,
    __tree_node_a337,
>;

#[cfg(feature = "torque_base")]
pub type map_const_ExternMacro_ptr_string = __Cr_map_a2b55<
    *const ExternMacro,
    basic_string<i8>,
    __Cr_less_755af<*const ExternMacro>,
    allocator<pair_const_ExternMacro_ptr_string>,
>;

pub type map_void_ptr_ptr_u8_ptr = __Cr_map_a2b55<
    *mut *const rt::c_void,
    *mut u8,
    __Cr_less_755af<*mut *const rt::c_void>,
    allocator_pair_const_void_ptr_ptr_u8_ptr,
>;

#[cfg(feature = "cctest")]
pub type map_const_void_ptr_CodeEventEntry = __Cr_map_a2b55<
    *const rt::c_void,
    SamplingTestHelper_CodeEventEntry,
    __Cr_less_755af<*const rt::c_void>,
    allocator_98af,
>;

#[cfg(feature = "testing")]
pub type map_const_void_ptr_MockObjectState =
    __Cr_map_a2b55<*const rt::c_void, MockObjectState, __Cr_less_755af<*const rt::c_void>, allocator_c7ce>;

#[cfg(feature = "v8")]
pub type map_f64_u32_less_f64_d453 =
    __Cr_map_70abd<f64, u32, __Cr_less_755af<f64>, __tree_node___value_type_f64_u32_void_ptr>;

#[cfg(feature = "v8")]
pub type map_i32_6c5d =
    __Cr_map_70abd<i32, MaglevGraphBuilder_OsrPrewalk_OsrScopeState, __Cr_less_755af<i32>, __tree_node_53ab>;

#[cfg(feature = "benchmarks")]
pub type map_i32_PerFamilyRunReports =
    __Cr_map_a2b55<i32, BenchmarkReporter_PerFamilyRunReports, __Cr_less_755af<i32>, allocator_c381>;

#[cfg(feature = "unittests")]
pub type map_i32_const_Instruction_ptr = __Cr_map_a2b55<i32, *const Instruction, __Cr_less_755af<i32>, allocator_1d6e>;

#[cfg(feature = "testing")]
pub type map_i32_51f1 = __Cr_map_a2b55<
    i32,
    BasicPersistent<DevToolsSession, StrongPersistentPolicy>,
    __Cr_less_755af<i32>,
    allocator<pair_const_i32_deb7>,
>;

#[cfg(feature = "v8")]
pub type map_i32_Segment = __Cr_map_a2b55<i32, Stack_Segment, __Cr_less_755af<i32>, allocator_pair_const_i32_Segment>;

pub type map_i32_i32 = __Cr_map_a2b55<i32, i32, __Cr_less_755af<i32>, allocator_pair_const_i32_i32>;

#[cfg(feature = "v8")]
pub type map_i32_i32_less_i32_9142 =
    __Cr_map_70abd<i32, i32, __Cr_less_755af<i32>, __tree_node___value_type_i32_i32_void_ptr>;

pub type map_i32_string = __Cr_map_a2b55<i32, basic_string<i8>, __Cr_less_755af<i32>, allocator<pair_const_i32_string>>;

pub type map_i32_unordered_set_i32 =
    __Cr_map_a2b55<i32, unordered_set_i32, __Cr_less_755af<i32>, allocator_pair_const_i32_unordered_set_i32>;

#[cfg(feature = "testing")]
pub type map_i32_vector_Global_Context =
    __Cr_map_a2b55<i32, vector_Global_Context, __Cr_less_755af<i32>, allocator_4919>;

pub type map_i32_u32 = __Cr_map_a2b55<i32, u32, __Cr_less_755af<i32>, allocator_pair_const_i32_u32>;

#[cfg(feature = "unittests")]
pub type map_i32_u32_less_i32_e5b8 =
    __Cr_map_70abd<i32, u32, __Cr_less_755af<i32>, __tree_node___value_type_i32_u32_void_ptr>;

pub type map_i32_usize = __Cr_map_a2b55<i32, usize, __Cr_less_755af<i32>, allocator_pair_i32_usize>;

#[cfg(feature = "unittests")]
pub type map_i32_MoveOnlyType_i32 =
    __Cr_map_a2b55<i32, MoveOnlyType<i32>, __Cr_less_755af<i32>, allocator<pair_const_i32_MoveOnlyType_i32>>;

#[cfg(feature = "v8")]
pub type map_i32_CaseClause_ptr =
    __Cr_map_a2b55<i32, *mut CaseClause, __Cr_less_755af<i32>, allocator_pair_const_i32_CaseClause_ptr>;

#[cfg(feature = "v8")]
pub type map_i32_Handle_Script =
    __Cr_map_a2b55<i32, Handle<Script>, __Cr_less_755af<i32>, allocator<pair_const_i32_Handle_Script>>;

#[cfg(feature = "v8")]
pub type map_i32_JumpInfo =
    __Cr_map_a2b55<i32, JumpOptimizationInfo_JumpInfo, __Cr_less_755af<i32>, allocator_pair_const_i32_JumpInfo>;

#[cfg(feature = "unittests")]
pub type map_i32_MutablePage_ptr =
    __Cr_map_a2b55<i32, *mut MutablePage, __Cr_less_755af<i32>, allocator_pair_const_i32_MutablePage_ptr>;

#[cfg(feature = "v8")]
pub type map_i32_324c = __Cr_map_70abd<
    i32,
    *mut internal_ZoneMap_b5bd3<i32, *mut BasicBlock>,
    __Cr_less_755af<i32>,
    __Cr___tree_node_c55ed<__value_type_i32_47e8, pair_const_i32_5ad5>,
>;

#[cfg(feature = "v8")]
pub type map_i32_7ec7 = __Cr_map_70abd<i32, *mut BasicBlock, __Cr_less_755af<i32>, __tree_node_ebeb>;

#[cfg(feature = "v8")]
pub type map_i32_916d =
    __Cr_map_70abd<i32, *mut BytecodeGraphBuilder_Environment, __Cr_less_755af<i32>, __tree_node_b798>;

#[cfg(feature = "unittests")]
pub type map_i32_Constant = __Cr_map_a2b55<i32, Constant, __Cr_less_755af<i32>, allocator_pair_const_i32_Constant>;

#[cfg(feature = "v8")]
pub type map_i32_3f10 = __Cr_map_70abd<i32, *mut InductionVariable, __Cr_less_755af<i32>, __tree_node_3004>;

#[cfg(feature = "v8")]
pub type map_i32_2cce = __Cr_map_70abd<
    i32,
    compiler_PersistentMap_7e2e3<*mut Node, WasmLoadElimination_FieldOrElementValue>,
    __Cr_less_755af<i32>,
    __Cr___tree_node_c55ed<__value_type_i32_216e, pair_const_i32_cecd>,
>;

#[cfg(feature = "v8")]
pub type map_i32_1478 =
    __Cr_map_70abd<i32, *mut RegisterAllocationData_PhiMapValue, __Cr_less_755af<i32>, __tree_node_48d6>;

#[cfg(feature = "unittests")]
pub type map_i32_Block_ptr = __Cr_map_a2b55<i32, *mut Block, __Cr_less_755af<i32>, allocator_pair_const_i32_Block_ptr>;

#[cfg(feature = "v8")]
pub type map_i32_2fe8 = __Cr_map_70abd<i32, ContextScopeInfo, __Cr_less_755af<i32>, __tree_node_732c>;

#[cfg(feature = "v8")]
pub type map_i32_ae10 = __Cr_map_70abd<i32, *mut Int32Constant, __Cr_less_755af<i32>, __tree_node_5666>;

#[cfg(feature = "v8")]
pub type map_i32_62c8 = __Cr_map_70abd<i32, *mut SmiConstant, __Cr_less_755af<i32>, __tree_node_24fd>;

#[cfg(feature = "v8")]
pub type map_i32_5a35 = __Cr_map_70abd<i32, *mut TaggedIndexConstant, __Cr_less_755af<i32>, __tree_node_8be6>;

#[cfg(feature = "v8")]
pub type map_i32_PerContextData = __Cr_map_a2b55<
    i32,
    V8ConsoleMessageStorage_PerContextData,
    __Cr_less_755af<i32>,
    allocator_pair_const_i32_PerContextData,
>;

#[cfg(feature = "v8")]
pub type map_i32_V8InspectorSessionImpl_ptr =
    __Cr_map_a2b55<i32, *mut V8InspectorSessionImpl, __Cr_less_755af<i32>, allocator_d8a7>;

#[cfg(feature = "v8")]
pub type map_isize_6e5c =
    __Cr_map_a2b55<isize, unique_ptr_ProtocolPromiseHandler, __Cr_less_755af<isize>, allocator_2a22>;

#[cfg(feature = "v8")]
pub type map_isize_9533 = __Cr_map_70abd<isize, *mut IntPtrConstant, __Cr_less_755af<isize>, __tree_node_4ae9>;

#[cfg(feature = "v8")]
pub type map_pair_i32_String16_f64 =
    __Cr_map_a2b55<pair<i32, String16>, f64, less_pair_i32_String16, allocator<pair_const_pair_i32_String16_f64>>;

#[cfg(feature = "v8")]
pub type map_pair_i32_String16_i32 =
    __Cr_map_a2b55<pair<i32, String16>, i32, less_pair_i32_String16, allocator<pair_const_pair_i32_String16_i32>>;

pub type map_pair_isize_isize_i32 =
    __Cr_map_a2b55<pair<isize, isize>, i32, less_pair_isize_isize, allocator<pair_const_pair_isize_isize_i32>>;

#[cfg(feature = "shell")]
pub type map_16a7 =
    __Cr_map_a2b55<pair_const_string_i32, Global<Module>, __Cr_less_755af<pair_const_string_i32>, allocator<pair_9589>>;

#[cfg(feature = "shell")]
pub type map_c187 =
    __Cr_map_a2b55<pair_const_string_i32, Global<Object>, __Cr_less_755af<pair_const_string_i32>, allocator<pair_4c43>>;

#[cfg(feature = "shell")]
pub type map_6c33 = __Cr_map_a2b55<
    pair_const_string_i32,
    unique_ptr_CachedData,
    __Cr_less_755af<pair_const_string_i32>,
    allocator_8409,
>;

pub type map_pair_usize_usize_bool =
    __Cr_map_a2b55<pair<usize, usize>, bool, less_pair_usize_usize, allocator<pair_const_pair_usize_usize_bool>>;

pub type map_pair_usize_usize_u32 =
    __Cr_map_a2b55<pair<usize, usize>, u32, less_pair_usize_usize, allocator<pair_const_pair_usize_usize_u32>>;

#[cfg(feature = "v8")]
pub type map_b2f2 = __Cr_map_70abd<
    pair<*mut Node, usize>,
    BranchCondition,
    less_pair_Node_ptr_usize,
    __Cr___tree_node_c55ed<__value_type_a3a9, pair_265f>,
>;

#[cfg(feature = "v8")]
pub type map_f200 = __Cr_map_70abd<
    pair<*mut Node, usize>,
    NodeWithType,
    less_pair_Node_ptr_usize,
    __Cr___tree_node_c55ed<__value_type_pair_Node_ptr_usize_NodeWithType, pair_a2f2>,
>;

#[cfg(feature = "v8")]
pub type map_310c = __Cr_map_70abd<
    pair<*mut ParallelMove, InstructionOperand>,
    InstructionOperand,
    DelayedInsertionMapCompare,
    __Cr___tree_node_c55ed<__value_type_5775, pair_fa6c>,
>;

#[cfg(feature = "shell")]
pub type map_fd8b = __Cr_map_a2b55<
    shared_ptr<Worker>,
    pair_Global_Context_Global_Function,
    __Cr_less_755af<shared_ptr<Worker>>,
    allocator<pair_ef31>,
>;

#[cfg(feature = "cctest")]
pub type map_string_CcTest_ptr = __Cr_map_a2b55<
    basic_string<i8>,
    *mut CcTest,
    __Cr_less_755af<basic_string<i8>>,
    allocator<pair_const_string_CcTest_ptr>,
>;

#[cfg(feature = "benchmarks")]
pub type map_string_CounterStat = __Cr_map_a2b55<
    basic_string<i8>,
    ComputeStats_CounterStat,
    __Cr_less_755af<basic_string<i8>>,
    allocator<pair_const_string_CounterStat>,
>;

#[cfg(feature = "unittests")]
pub type map_string_Value =
    __Cr_map_a2b55<basic_string<i8>, Value, __Cr_less_755af<basic_string<i8>>, allocator<pair_const_string_Value>>;

#[cfg(feature = "benchmarks")]
pub type UserCounters =
    __Cr_map_a2b55<basic_string<i8>, Counter, __Cr_less_755af<basic_string<i8>>, allocator<pair_const_string_Counter>>;

#[cfg(feature = "torque_base")]
pub type map_string_const_JsonObject_ptr = __Cr_map_a2b55<
    basic_string<i8>,
    *const JsonObject,
    __Cr_less_755af<basic_string<i8>>,
    allocator<pair_const_string_8989>,
>;

#[cfg(feature = "torque_base")]
pub type map_string_const_AggregateType_ptr = __Cr_map_a2b55<
    basic_string<i8>,
    *const AggregateType,
    __Cr_less_755af<basic_string<i8>>,
    allocator<pair_const_string_61c3>,
>;

#[cfg(feature = "torque_base")]
pub type map_string_const_ClassType_ptr = __Cr_map_a2b55<
    basic_string<i8>,
    *const ClassType,
    __Cr_less_755af<basic_string<i8>>,
    allocator<pair_const_string_const_ClassType_ptr>,
>;

pub type map_string_i32 =
    __Cr_map_a2b55<basic_string<i8>, i32, __Cr_less_755af<basic_string<i8>>, allocator<pair_const_string_i32>>;

#[cfg(feature = "redline")]
pub type __Cr_map_string_Entry_a6503 = __Cr_map_a2b55<
    basic_string<i8>,
    SelectorRegistry_Entry<Program>,
    __Cr_less_755af<basic_string<i8>>,
    allocator<__Cr_pair_const_string_Entry_2a43b>,
>;

#[cfg(feature = "redline")]
pub type __Cr_map_string_Entry_97a73 = __Cr_map_a2b55<
    basic_string<i8>,
    SelectorRegistry_Entry<Generator>,
    __Cr_less_755af<basic_string<i8>>,
    allocator<__Cr_pair_const_string_Entry_cdd78>,
>;

#[cfg(feature = "redline")]
pub type __Cr_map_string_Entry_6911d = __Cr_map_a2b55<
    basic_string<i8>,
    SelectorRegistry_Entry<Mutator>,
    __Cr_less_755af<basic_string<i8>>,
    allocator<__Cr_pair_const_string_Entry_90ce0>,
>;

pub type map_string_map_string_usize = __Cr_map_a2b55<
    basic_string<i8>,
    map_string_usize,
    __Cr_less_755af<basic_string<i8>>,
    allocator<pair_const_string_map_string_usize>,
>;

#[cfg(feature = "torque_base")]
pub type map_string_map_string_SourcePosition = __Cr_map_a2b55<
    basic_string<i8>,
    map_string_SourcePosition,
    __Cr_less_755af<basic_string<i8>>,
    allocator<pair_const_string_2a2a>,
>;

pub type map_string_pair_usize_usize = __Cr_map_a2b55<
    basic_string<i8>,
    pair<usize, usize>,
    __Cr_less_755af<basic_string<i8>>,
    allocator<pair_const_string_pair_usize_usize>,
>;

#[cfg(feature = "torque_base")]
pub type map_string_adf1 = __Cr_map_a2b55<
    basic_string<i8>,
    pair<AnnotationParameter, SourcePosition>,
    __Cr_less_755af<basic_string<i8>>,
    allocator<pair_const_string_ab2a>,
>;

pub type map_string_string = __Cr_map_a2b55<
    basic_string<i8>,
    basic_string<i8>,
    __Cr_less_755af<basic_string<i8>>,
    allocator<pair_const_string_const_string>,
>;

impl rt::Destroy for map_string_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_string_string) { map_string_string::__Cr_dtor_b6faa(this) }
}

#[cfg(feature = "v8")]
pub type map_string_unique_ptr_Calendar = __Cr_map_a2b55<
    basic_string<i8>,
    unique_ptr_Calendar,
    __Cr_less_755af<basic_string<i8>>,
    allocator<pair_const_string_unique_ptr_Calendar>,
>;

#[cfg(feature = "v8")]
pub type map_string_41f4 = __Cr_map_a2b55<
    basic_string<i8>,
    unique_ptr_DateTimePatternGenerator,
    __Cr_less_755af<basic_string<i8>>,
    allocator<pair_const_string_d470>,
>;

#[cfg(feature = "v8")]
pub type map_string_7210 = __Cr_map_a2b55<
    basic_string<i8>,
    unique_ptr_SimpleDateFormat,
    __Cr_less_755af<basic_string<i8>>,
    allocator<pair_const_string_efc8>,
>;

pub type map_string_unique_ptr_vector_i32 = __Cr_map_a2b55<
    basic_string<i8>,
    unique_ptr_vector_i32,
    __Cr_less_755af<basic_string<i8>>,
    allocator<pair_const_string_9b1d>,
>;

pub type map_string_222b =
    __Cr_map_a2b55<basic_string<i8>, unique_ptr_SyncPointState, __Cr_less_8c751, allocator<pair_const_string_4bbf>>;

#[cfg(feature = "unittests")]
pub type map_string_unique_ptr_GcHistogram = __Cr_map_a2b55<
    basic_string<i8>,
    unique_ptr_GcHistogram,
    __Cr_less_755af<basic_string<i8>>,
    allocator<pair_const_string_5cdf>,
>;

#[cfg(feature = "torque_base")]
pub type map_string_a747 = __Cr_map_a2b55<
    basic_string<i8>,
    vector_const_ExternMacro_ptr,
    __Cr_less_755af<basic_string<i8>>,
    allocator<pair_const_string_7ce9>,
>;

#[cfg(feature = "redline")]
pub type map_string_vector_Hit = __Cr_map_a2b55<
    basic_string<i8>,
    vector_Hit,
    __Cr_less_755af<basic_string<i8>>,
    allocator<pair_const_string_vector_Hit>,
>;

#[cfg(feature = "testing")]
pub type map_string_1d64 = __Cr_map_a2b55<
    basic_string<i8>,
    TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo,
    __Cr_less_755af<basic_string<i8>>,
    allocator<pair_const_string_fc4f>,
>;

pub type map_string_usize =
    __Cr_map_a2b55<basic_string<i8>, usize, __Cr_less_755af<basic_string<i8>>, allocator<pair_const_string_usize>>;

impl rt::Destroy for map_string_usize {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_string_usize) { map_string_usize::__Cr_dtor_80209(this) }
}

#[cfg(feature = "unittests")]
pub type map_string_ExportSnapshot = __Cr_map_a2b55<
    basic_string<i8>,
    ModuleGraphTest_ExportSnapshot,
    __Cr_less_755af<basic_string<i8>>,
    allocator<pair_const_string_ExportSnapshot>,
>;

#[cfg(feature = "unittests")]
pub type map_string_Global_Module = __Cr_map_a2b55<
    basic_string<i8>,
    Global<Module>,
    __Cr_less_755af<basic_string<i8>>,
    allocator<pair_const_string_Global_Module>,
>;

pub type map_string_TimeTicks = __Cr_map_a2b55<
    basic_string<i8>,
    TimeTicks,
    __Cr_less_755af<basic_string<i8>>,
    allocator<pair_const_string_TimeTicks>,
>;

#[cfg(feature = "v8")]
pub type map_string_OrderedStats = __Cr_map_a2b55<
    basic_string<i8>,
    CompilationStatistics_OrderedStats,
    __Cr_less_755af<basic_string<i8>>,
    allocator<pair_const_string_OrderedStats>,
>;

#[cfg(feature = "v8")]
pub type map_string_PhaseStats = __Cr_map_a2b55<
    basic_string<i8>,
    CompilationStatistics_PhaseStats,
    __Cr_less_755af<basic_string<i8>>,
    allocator<pair_const_string_PhaseStats>,
>;

#[cfg(feature = "cctest")]
pub type map_string_SymbolInfo = __Cr_map_a2b55<
    basic_string<i8>,
    RegexParser_SymbolInfo,
    __Cr_less_755af<basic_string<i8>>,
    allocator<pair_const_string_SymbolInfo>,
>;

#[cfg(feature = "unittests")]
pub type map_string_CapturedOperation = __Cr_map_a2b55<
    basic_string<i8>,
    TestInstance_CapturedOperation,
    __Cr_less_755af<basic_string<i8>>,
    allocator<pair_const_string_CapturedOperation>,
>;

#[cfg(feature = "torque_base")]
pub type map_string_4467 = __Cr_map_a2b55<
    basic_string<i8>,
    *mut BitFieldStructDeclaration,
    __Cr_less_755af<basic_string<i8>>,
    allocator<pair_const_string_3e97>,
>;

#[cfg(feature = "torque_base")]
pub type map_string_LocalValue = __Cr_map_a2b55<
    basic_string<i8>,
    LocalValue,
    __Cr_less_755af<basic_string<i8>>,
    allocator<pair_const_string_LocalValue>,
>;

#[cfg(feature = "torque_base")]
pub type map_string_SourceId = __Cr_map_a2b55<
    basic_string<i8>,
    SourceId,
    __Cr_less_755af<basic_string<i8>>,
    allocator<pair_const_string_SourceId>,
>;

#[cfg(feature = "torque_base")]
pub type map_string_SourcePosition = __Cr_map_a2b55<
    basic_string<i8>,
    SourcePosition,
    __Cr_less_755af<basic_string<i8>>,
    allocator<pair_const_string_SourcePosition>,
>;

#[cfg(feature = "torque_base")]
pub type map_string_Symbol =
    __Cr_map_a2b55<basic_string<i8>, Symbol, __Cr_less_755af<basic_string<i8>>, allocator<pair_const_string_Symbol>>;

#[cfg(feature = "torque_base")]
pub type map_string_VisitResult = __Cr_map_a2b55<
    basic_string<i8>,
    VisitResult,
    __Cr_less_755af<basic_string<i8>>,
    allocator<pair_const_string_VisitResult>,
>;

#[cfg(feature = "torque_base")]
pub type JsonObject = __Cr_map_a2b55<
    basic_string<i8>,
    JsonValue,
    __Cr_less_755af<basic_string<i8>>,
    allocator<pair_const_string_JsonValue>,
>;

#[cfg(feature = "unittests")]
pub type map_string_CanonicalTypeIndex = __Cr_map_a2b55<
    basic_string<i8>,
    CanonicalTypeIndex,
    __Cr_less_755af<basic_string<i8>>,
    allocator<pair_const_string_CanonicalTypeIndex>,
>;

pub type map_string_view_i32 =
    __Cr_map_a2b55<basic_string_view<i8, char_traits_i8>, i32, less_string_view, allocator<pair_const_string_view_i32>>;

#[cfg(feature = "v8")]
pub type map_acea = __Cr_map_70abd<
    tuple_SlotKind_i32_const_void_ptr,
    i32,
    __Cr_less_755af<tuple_SlotKind_i32_const_void_ptr>,
    __tree_node_73e4,
>;

#[cfg(feature = "testing")]
pub type map_vector_u16_Global_Module = __Cr_map_a2b55<
    vector_u16,
    Global<Module>,
    __Cr_less_755af<vector_u16>,
    allocator<pair_const_vector_u16_Global_Module>,
>;

pub type map_u8_u8 = __Cr_map_a2b55<u8, u8, __Cr_less_755af<u8>, allocator_pair_const_u8_u8>;

#[cfg(feature = "v8")]
pub type map_u32_bool_962b =
    __Cr_map_70abd<u32, bool, __Cr_less_755af<u32>, __tree_node___value_type_u32_bool_void_ptr>;

pub type map_u32_i32 = __Cr_map_a2b55<u32, i32, __Cr_less_755af<u32>, allocator_pair_const_UseCounterFeature_i32>;

#[cfg(feature = "mksnapshot")]
pub type map_u32_list_RootIndex =
    __Cr_map_a2b55<u32, list_RootIndex, __Cr_less_755af<u32>, allocator_pair_const_u32_list_RootIndex>;

pub type map_u32_string = __Cr_map_a2b55<u32, basic_string<i8>, __Cr_less_755af<u32>, allocator<pair_const_u32_string>>;

pub type map_u32_vector_pair_u32_u8 = __Cr_map_a2b55<u32, vector_pair_u32_u8, __Cr_less_755af<u32>, allocator_c24d>;

#[cfg(feature = "v8")]
pub type map_u32_8547 = __Cr_map_a2b55<u32, vector_pair_u32_CallTargetVector, __Cr_less_755af<u32>, allocator_0447>;

#[cfg(feature = "v8")]
pub type map_u32_vector_UniqueArray_i8 =
    __Cr_map_a2b55<u32, vector_UniqueArray_i8, __Cr_less_755af<u32>, allocator_83dc>;

pub type map_u32_u32 = __Cr_map_a2b55<u32, u32, __Cr_less_755af<u32>, allocator_pair_u32_u32>;

#[cfg(feature = "v8")]
pub type map_u32_4b6c = __Cr_map_70abd<
    u32,
    base_Vector_02473<*mut InliningTree>,
    __Cr_less_755af<u32>,
    __Cr___tree_node_c55ed<__value_type_u32_Vector_InliningTree_ptr, pair_const_u32_e47d>,
>;

#[cfg(feature = "v8")]
pub type map_u32_7b37 = __Cr_map_70abd<u32, *mut NodeObservation, __Cr_less_755af<u32>, __tree_node_3baf>;

#[cfg(feature = "v8")]
pub type map_u32_2fd9 = __Cr_map_70abd<
    u32,
    compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
    __Cr_less_755af<u32>,
    __Cr___tree_node_c55ed<__value_type_u32_f1ab, pair_const_u32_4915>,
>;

#[cfg(feature = "v8")]
pub type map_u32_07c7 = __Cr_map_70abd<u32, *mut Uint32Constant, __Cr_less_755af<u32>, __tree_node_36ca>;

#[cfg(feature = "v8")]
pub type map_u32_MovableLabel_763d = __Cr_map_70abd<u32, MovableLabel, __Cr_less_755af<u32>, __tree_node_97ae>;

#[cfg(feature = "v8")]
pub type map_u32_NameMap =
    __Cr_map_a2b55<u32, AdaptiveMap<WireBytesRef>, __Cr_less_755af<u32>, allocator<pair_const_u32_NameMap>>;

#[cfg(feature = "v8")]
pub type CompilationPriorities = __Cr_map_a2b55<u32, CompilationPriority, __Cr_less_755af<u32>, allocator_1505>;

#[cfg(feature = "v8")]
pub type map_u32_WireBytesRef =
    __Cr_map_a2b55<u32, WireBytesRef, __Cr_less_755af<u32>, allocator_pair_const_u32_WireBytesRef>;

pub type map_usize_bool = __Cr_map_a2b55<usize, bool, __Cr_less_755af<usize>, allocator_pair_const_usize_bool>;

#[cfg(feature = "redline")]
pub type map_usize_SignatureInfo =
    __Cr_map_a2b55<usize, Fuzzer_SignatureInfo, __Cr_less_755af<usize>, allocator_pair_const_usize_SignatureInfo>;

#[cfg(feature = "v8")]
pub type map_usize_6abe =
    __Cr_map_a2b55<usize, pair<usize, *mut NativeModule>, __Cr_less_755af<usize>, allocator<pair_const_usize_0dee>>;

#[cfg(feature = "v8")]
pub type map_usize_unique_ptr_AllocationNode =
    __Cr_map_a2b55<usize, unique_ptr_AllocationNode, __Cr_less_755af<usize>, allocator_141b>;

#[cfg(feature = "v8")]
pub type map_usize_unique_ptr_WasmCode =
    __Cr_map_a2b55<usize, unique_ptr_WasmCode, __Cr_less_755af<usize>, allocator_462d>;

pub type map_usize_vector_usize = __Cr_map_a2b55<
    usize,
    vector_ElementOfImplCorpusType,
    __Cr_less_755af<usize>,
    allocator_pair_const_usize_vector_usize,
>;

pub type map_usize_u32 = __Cr_map_a2b55<usize, u32, __Cr_less_755af<usize>, allocator_pair_usize_u32>;

pub type map_usize_usize = __Cr_map_a2b55<usize, usize, __Cr_less_755af<usize>, allocator_pair_usize_usize>;

#[cfg(feature = "unittests")]
pub type map_usize_MoveOnlyType_usize =
    __Cr_map_a2b55<usize, MoveOnlyType<usize>, __Cr_less_755af<usize>, allocator<pair_const_usize_MoveOnlyType_usize>>;

#[cfg(feature = "v8")]
pub type map_usize_RangeStack =
    __Cr_map_a2b55<usize, AddressToTraceMap_RangeStack, __Cr_less_755af<usize>, allocator_pair_const_usize_RangeStack>;

#[cfg(feature = "v8")]
pub type map_usize_eb65 = __Cr_map_a2b55<
    usize,
    ThreadIsolation_JitAllocation,
    __Cr_less_755af<usize>,
    ThreadIsolation_StlAllocator_pair_const_usize_JitAllocation,
>;

#[cfg(feature = "v8")]
pub type map_usize_83d6 = __Cr_map_a2b55<
    usize,
    *mut ThreadIsolation_JitPage,
    __Cr_less_755af<usize>,
    ThreadIsolation_StlAllocator_pair_const_usize_JitPage_ptr,
>;

pub type map_usize_WasmCodePointer =
    __Cr_map_a2b55<usize, WasmCodePointer, __Cr_less_755af<usize>, allocator_pair_const_usize_WasmCodePointer>;

#[cfg(feature = "v8")]
pub type map_usize_29e5 = __Cr_map_70abd<usize, *mut Float64Constant, __Cr_less_755af<usize>, __tree_node_bafa>;

#[cfg(feature = "v8")]
pub type map_usize_1d63 = __Cr_map_70abd<usize, *mut HeapConstant, __Cr_less_755af<usize>, __tree_node_117c>;

#[cfg(feature = "v8")]
pub type map_usize_4ac8 = __Cr_map_70abd<usize, *mut HoleyFloat64Constant, __Cr_less_755af<usize>, __tree_node_6270>;

#[cfg(feature = "v8")]
pub type map_usize_WasmCode_ptr =
    __Cr_map_a2b55<usize, *mut WasmCode, __Cr_less_755af<usize>, allocator_pair_const_usize_WasmCode_ptr>;

#[cfg(feature = "shell")]
pub type map_Isolate_ptr_32c4 =
    __Cr_map_a2b55<*mut Isolate, pair_Global_Function_Global_Context, __Cr_less_755af<*mut Isolate>, allocator_df80>;

#[cfg(feature = "v8")]
pub type map_Isolate_ptr_b792 = __Cr_map_a2b55<
    *mut Isolate,
    shared_ptr<DefaultForegroundTaskRunner>,
    __Cr_less_755af<*mut Isolate>,
    allocator<pair_Isolate_ptr_3e0a>,
>;

#[cfg(feature = "v8")]
pub type WasmCompileControlsMap =
    __Cr_map_a2b55<*mut Isolate, WasmCompileControls, __Cr_less_755af<*mut Isolate>, allocator_34ca>;

#[cfg(feature = "v8")]
pub type map_Vector_const_u32_40d0 = __Cr_map_70abd<
    base_Vector_d161b<u32>,
    *mut Tree,
    CharacterClassStringLess,
    __Cr___tree_node_c55ed<__value_type_Vector_const_u32_Tree_ptr, pair_const_Vector_const_u32_Tree_ptr>,
>;

#[cfg(feature = "v8")]
pub type map_Isolate_ptr_HeadAndTail = __Cr_map_a2b55<
    *mut crate::src::execution::isolate::Isolate,
    FutexWaitList_HeadAndTail,
    __Cr_less_755af<*mut crate::src::execution::isolate::Isolate>,
    allocator_43e5,
>;

#[cfg(feature = "v8")]
pub type map_Label_ptr_vector_i32 =
    __Cr_map_a2b55<*mut Label, vector_i32, __Cr_less_755af<*mut Label>, allocator_pair_const_Label_ptr_vector_i32>;

#[cfg(feature = "unittests")]
pub type map_MachineRepresentation_i32 =
    __Cr_map_a2b55<MachineRepresentation, i32, __Cr_less_755af<u8>, allocator_5b04>;

#[cfg(feature = "unittests")]
pub type map_5536 = __Cr_map_a2b55<MachineRepresentation, vector_AllocatedOperand, __Cr_less_755af<u8>, allocator_8265>;

#[cfg(feature = "unittests")]
pub type map_f970 = __Cr_map_a2b55<MachineRepresentation, vector_ConstantOperand, __Cr_less_755af<u8>, allocator_9f65>;

#[cfg(feature = "v8")]
pub type map_RootIndex_a9c6 = __Cr_map_70abd<RootIndex, *mut RootConstant, __Cr_less_755af<u16>, __tree_node_44d3>;

#[cfg(feature = "v8")]
pub type map_Tagged_Smi_u32_a618 = __Cr_map_70abd<Tagged_Smi, u32, __Cr_less_755af<Tagged_Smi>, __tree_node_954c>;

#[cfg(feature = "v8")]
pub type map_Zone_ptr_usize =
    __Cr_map_a2b55<*mut Zone, usize, __Cr_less_755af<*mut Zone>, allocator_pair_const_Zone_ptr_usize>;

#[cfg(feature = "v8")]
pub type map_ZoneObject_ptr_ba08 =
    __Cr_map_70abd<*mut ZoneObject, *mut AstNodeSourceRanges, __Cr_less_755af<*mut ZoneObject>, __tree_node_3bdf>;

#[cfg(feature = "v8")]
pub type map_MoveKey_Dummy_d057 =
    __Cr_map_70abd<MoveKey, MoveOptimizer_MigrateMoves_Dummy, __Cr_less_755af<MoveKey>, __tree_node_ba8e>;

#[cfg(feature = "v8")]
pub type map_MoveKey_usize_5ca7 = __Cr_map_70abd<MoveKey, usize, __Cr_less_755af<MoveKey>, __tree_node_5e68>;

#[cfg(feature = "v8")]
pub type map_BasicBlock_ptr_1fcb =
    __Cr_map_70abd<*mut BasicBlock, *mut Node, __Cr_less_755af<*mut BasicBlock>, __tree_node_a021>;

#[cfg(feature = "v8")]
pub type map_Impl_ptr_e5d5 = __Cr_map_a2b55<
    *mut CodeAssemblerVariable_Impl,
    __Cr_vector_Node_ptr_6063a,
    CodeAssemblerVariable_ImplComparator,
    allocator_b69c,
>;

#[cfg(feature = "v8")]
pub type map_Impl_ptr_Node_ptr_ImplComparator = __Cr_map_a2b55<
    *mut CodeAssemblerVariable_Impl,
    *mut Node,
    CodeAssemblerVariable_ImplComparator,
    allocator_pair_const_Impl_ptr_Node_ptr,
>;

#[cfg(feature = "v8")]
pub type map_HeapObjectRef_8da3 =
    __Cr_map_70abd<HeapObjectRef, *mut HeapConstant, __Cr_less_755af<HeapObjectRef>, __tree_node_47e4>;

#[cfg(feature = "v8")]
pub type map_HeapObjectRef_9a85 =
    __Cr_map_70abd<HeapObjectRef, *mut TrustedConstant, __Cr_less_755af<HeapObjectRef>, __tree_node_2807>;

#[cfg(feature = "v8")]
pub type map_df5e = __Cr_map_70abd<
    *mut InstructionOperand,
    *mut UsePosition,
    __Cr_less_755af<*mut InstructionOperand>,
    __tree_node_d1cc,
>;

#[cfg(feature = "v8")]
pub type map_8042 = __Cr_map_70abd<InstructionOperand, i32, OperandAsKeyLess, __tree_node_2cbb>;

#[cfg(feature = "unittests")]
pub type map_3020 = __Cr_map_a2b55<InstructionOperand, MachineRepresentation, CompareOperandModuloType, allocator_4f5d>;

#[cfg(feature = "v8")]
pub type map_b801 = __Cr_map_70abd<InstructionOperand, *mut Assessment, OperandAsKeyLess, __tree_node_084e>;

#[cfg(feature = "v8")]
pub type map_MapRef_3bac = __Cr_map_70abd<
    MapRef,
    ZoneVector<MapRef>,
    __Cr_less_755af<MapRef>,
    __Cr___tree_node_c55ed<__value_type_MapRef_ZoneVector_MapRef, pair_const_MapRef_ZoneVector_MapRef>,
>;

#[cfg(feature = "v8")]
pub type map_Node_ptr_30b0 = __Cr_map_70abd<
    *mut Node,
    ZoneCompactSet<MapRef>,
    __Cr_less_755af<*mut Node>,
    __Cr___tree_node_c55ed<__value_type_Node_ptr_ZoneCompactSet_MapRef, pair_Node_ptr_ZoneCompactSet_MapRef>,
>;

#[cfg(feature = "v8")]
pub type map_Node_ptr_653b = __Cr_map_70abd<
    *mut Node,
    ZoneVector<*mut Node>,
    __Cr_less_755af<*mut Node>,
    __Cr___tree_node_c55ed<__value_type_Node_ptr_ZoneVector_Node_ptr, pair_const_Node_ptr_e8ba>,
>;

#[cfg(feature = "v8")]
pub type map_Node_ptr_529c =
    __Cr_map_70abd<*mut Node, CsaLoadElimination_FieldInfo, __Cr_less_755af<*mut Node>, __tree_node_00c2>;

#[cfg(feature = "v8")]
pub type map_Node_ptr_06b6 =
    __Cr_map_70abd<*mut Node, LoadElimination_FieldInfo, __Cr_less_755af<*mut Node>, __tree_node_f711>;

#[cfg(feature = "v8")]
pub type map_Node_ptr_63ab = __Cr_map_70abd<
    *mut Node,
    compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
    __Cr_less_755af<*mut Node>,
    __Cr___tree_node_c55ed<__value_type_Node_ptr_1ca8, pair_Node_ptr_b17a>,
>;

#[cfg(feature = "v8")]
pub type map_Node_ptr_33f9 = __Cr_map_70abd<
    *mut Node,
    compiler_PersistentMap_7e2e3<*mut Node, WasmLoadElimination_FieldOrElementValue>,
    __Cr_less_755af<*mut Node>,
    __Cr___tree_node_c55ed<__value_type_Node_ptr_ebf7, pair_Node_ptr_d203>,
>;

#[cfg(feature = "v8")]
pub type map_Node_ptr_f90f =
    __Cr_map_70abd<*mut Node, WasmLoadElimination_FieldOrElementValue, __Cr_less_755af<*mut Node>, __tree_node_47d6>;

#[cfg(feature = "v8")]
pub type map_RpoNumber_b94b =
    __Cr_map_70abd<RpoNumber, *mut BlockAssessments, __Cr_less_755af<RpoNumber>, __tree_node_d317>;

#[cfg(feature = "v8")]
pub type map_RpoNumber_a069 = __Cr_map_70abd<
    RpoNumber,
    *mut RegisterAllocatorVerifier_DelayedAssessments,
    __Cr_less_755af<RpoNumber>,
    __tree_node_d506,
>;

#[cfg(feature = "v8")]
pub type map_0822 = __Cr_map_70abd<
    *mut TopLevelLiveRange,
    LinearScanAllocator_ChooseOneOfTwoPredecessorStates_Dummy,
    __Cr_less_755af<*mut TopLevelLiveRange>,
    __tree_node_8291,
>;

#[cfg(feature = "v8")]
pub type map_2ef9 = __Cr_map_70abd<
    *mut TopLevelLiveRange,
    LinearScanAllocator_ComputeStateFromManyPredecessors_Vote,
    LinearScanAllocator_ComputeStateFromManyPredecessors_TopLevelLiveRangeComparator,
    __tree_node_b09d,
>;

#[cfg(feature = "v8")]
pub type map_44a7 =
    __Cr_map_70abd<*mut TopLevelLiveRange, i32, __Cr_less_755af<*mut TopLevelLiveRange>, __tree_node_bb96>;

#[cfg(feature = "v8")]
pub type map_d304 = __Cr_map_70abd<
    *mut TopLevelLiveRange,
    *mut AllocatedOperand,
    __Cr_less_755af<*mut TopLevelLiveRange>,
    __tree_node_8293,
>;

#[cfg(feature = "v8")]
pub type map_Variable_1886 = __Cr_map_70abd<Variable, *mut Node, __Cr_less_755af<Variable>, __tree_node_1af7>;

#[cfg(feature = "unittests")]
pub type map_Key_Key = __Cr_map_a2b55<
    InterpreterState_Key,
    InterpreterState_Key,
    __Cr_less_755af<InterpreterState_Key>,
    allocator_pair_const_Key_Key,
>;

#[cfg(feature = "v8")]
pub type map_OpIndex_usize_9cb4 = __Cr_map_70abd<OpIndex, usize, __Cr_less_755af<OpIndex>, __tree_node_817c>;

#[cfg(feature = "v8")]
pub type map_OpIndex_5337 =
    __Cr_map_a2b55<OpIndex, SmallMap_map_OpIndex_OpIndex_4_equal_key, __Cr_less_755af<OpIndex>, allocator_4b68>;

#[cfg(feature = "v8")]
pub type map_OpIndex_OpIndex =
    __Cr_map_a2b55<OpIndex, OpIndex, __Cr_less_755af<OpIndex>, allocator_pair_const_OpIndex_OpIndex>;

#[cfg(feature = "v8")]
pub type map_f593 = __Cr_map_70abd<
    *mut InlinedAllocation,
    SmallZoneVector_InlinedAllocation_ptr_2,
    __Cr_less_755af<*mut InlinedAllocation>,
    __tree_node_4a0d,
>;

#[cfg(feature = "v8")]
pub type map_ValueNode_ptr_6f3b = __Cr_map_70abd<
    *mut ValueNode,
    BoundsCheckEliminationProcessor_BoundsCheckInfo,
    __Cr_less_755af<*mut ValueNode>,
    __tree_node_daaa,
>;

#[cfg(feature = "v8")]
pub type map_ValueNode_ptr_NodeUse = __Cr_map_a2b55<
    *mut ValueNode,
    LiveRangeAndNextUseProcessor_NodeUse,
    __Cr_less_755af<*mut ValueNode>,
    allocator_pair_const_ValueNode_ptr_NodeUse,
>;

#[cfg(feature = "v8")]
pub type map_ValueNode_ptr_2be6 =
    __Cr_map_70abd<*mut ValueNode, Range, __Cr_less_755af<*mut ValueNode>, __tree_node_a2d9>;

#[cfg(feature = "v8")]
pub type map_Capture_ptr_77e5 = __Cr_map_70abd<
    *mut Capture,
    *mut ZoneList<i32>,
    ParserImpl_CaptureNameLess<u8>,
    __Cr___tree_node_c55ed<__value_type_Capture_ptr_ZoneList_i32_ptr, pair_6a94>,
>;

#[cfg(feature = "v8")]
pub type map_Capture_ptr_3de9 = __Cr_map_70abd<
    *mut Capture,
    *mut ZoneList<i32>,
    ParserImpl_CaptureNameLess<u8, 1>,
    __Cr___tree_node_c55ed<__value_type_Capture_ptr_ZoneList_i32_ptr, pair_6a94>,
>;

#[cfg(feature = "v8")]
pub type map_Capture_ptr_8f80 = __Cr_map_70abd<
    *mut Capture,
    *mut ZoneList<i32>,
    ParserImpl_CaptureNameLess<u16>,
    __Cr___tree_node_c55ed<__value_type_Capture_ptr_ZoneList_i32_ptr, pair_6a94>,
>;

#[cfg(feature = "v8")]
pub type map_Capture_ptr_2ae9 = __Cr_map_70abd<
    *mut Capture,
    *mut ZoneList<i32>,
    ParserImpl_CaptureNameLess<u16, 1>,
    __Cr___tree_node_c55ed<__value_type_Capture_ptr_ZoneList_i32_ptr, pair_6a94>,
>;

#[cfg(feature = "torque_base")]
pub type map_3afa =
    __Cr_map_a2b55<*mut InstanceTypeTree, unique_ptr_InstanceTypeTree, CompareUnconstrainedTypes, allocator_22d6>;

#[cfg(feature = "torque_base")]
pub type map_DefinitionLocation_string = __Cr_map_a2b55<
    DefinitionLocation,
    basic_string<i8>,
    __Cr_less_755af<DefinitionLocation>,
    allocator<pair_const_DefinitionLocation_string>,
>;

#[cfg(feature = "torque_base")]
pub type map_SourceId_set_SourceId =
    __Cr_map_a2b55<SourceId, set_SourceId, __Cr_less_755af<SourceId>, allocator_pair_const_SourceId_set_SourceId>;

#[cfg(feature = "torque_base")]
pub type map_SourceId_918b = __Cr_map_a2b55<SourceId, vector_c912, __Cr_less_755af<SourceId>, allocator_6246>;

#[cfg(feature = "torque_base")]
pub type map_SourceId_vector_Declarable_ptr =
    __Cr_map_a2b55<SourceId, vector_Declarable_ptr, __Cr_less_755af<SourceId>, allocator_1ce7>;

#[cfg(feature = "torque_base")]
pub type map_SourceId_PerFileStreams =
    __Cr_map_a2b55<SourceId, GlobalContext_PerFileStreams, __Cr_less_755af<SourceId>, allocator_f5fd>;

#[cfg(feature = "torque_base")]
pub type map_SourceId_5811 = __Cr_map_a2b55<
    SourceId,
    Request<PublishDiagnosticsParams>,
    __Cr_less_755af<SourceId>,
    allocator<pair_const_SourceId_4ea1>,
>;

#[cfg(feature = "v8")]
pub type map_Key_20a9 = __Cr_map_a2b55<
    NativeModuleCache_Key,
    optional_weak_ptr_NativeModule,
    __Cr_less_755af<NativeModuleCache_Key>,
    allocator_34ab,
>;

#[cfg(feature = "testing")]
pub type map_WasmOpcode_map_i32_u32 = __Cr_map_a2b55<WasmOpcode, map_i32_u32, __Cr_less_755af<u32>, allocator_2eb9>;

#[cfg(feature = "unittests")]
pub type ShuffleMap =
    __Cr_map_a2b55<ShuffleKey, __Cr_array_b7f31<i8, 16>, __Cr_less_755af<u32>, allocator<pair_const_ShuffleKey_6bb4>>;

#[cfg(feature = "v8")]
pub type map_String16_0b86 =
    __Cr_map_a2b55<String16, unique_ptr_DisassemblyCollectorImpl, __Cr_less_755af<String16>, allocator_b09b>;

#[cfg(feature = "v8")]
pub type map_String16_unique_ptr_Location =
    __Cr_map_a2b55<String16, unique_ptr_Location, __Cr_less_755af<String16>, allocator_2a41>;

#[cfg(feature = "v8")]
pub type map_String16_BreakpointInfo =
    __Cr_map_a2b55<String16, V8DebuggerAgentImpl_BreakpointInfo, __Cr_less_755af<String16>, allocator_7eba>;

#[cfg(feature = "v8")]
pub type map_void_ptr_HeadAndTail = __Cr_map_a2b55<
    *mut rt::c_void,
    FutexWaitList_HeadAndTail,
    __Cr_less_755af<*mut rt::c_void>,
    allocator_pair_const_void_ptr_HeadAndTail,
>;

impl<_Key: Copy, _Tp: Copy, _Compare: Copy, _Allocator: Copy> __Cr_map_a2b55<_Key, _Tp, _Compare, _Allocator> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __Cr___tree_16ad7::<__value_type<_Key, _Tp>, __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>, _Allocator>::__Cr_ctor_T_fc3e7(&raw mut (*this).__tree_, __map_value_compare::<_Key, pair<_Key, _Tp>, _Compare>::new_T(rt::zeroed::<_Compare>()));
    }

    #[inline]
    pub unsafe fn begin<T: Copy>(this: *mut Self) -> __map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut T>> {
        __map_iterator::<__tree_iterator<__value_type<_Key, _Tp>, *mut T>>::new_T(__Cr___tree_16ad7::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            _Allocator,
        >::begin::<T>(
            &raw mut (*this).__tree_
        ))
    }

    #[inline]
    pub unsafe fn begin_const<T: Copy>(
        this: *const Self,
    ) -> __map_const_iterator<__tree_const_iterator<__value_type<_Key, _Tp>, *mut T>> {
        __map_const_iterator::<__tree_const_iterator<__value_type<_Key, _Tp>, *mut T>>::__Cr_new_T_dfe2f(
            __Cr___tree_16ad7::<
                __value_type<_Key, _Tp>,
                __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
                _Allocator,
            >::begin_const::<T>(&raw const (*this).__tree_),
        )
    }

    #[inline]
    pub unsafe fn end<T: Copy>(this: *mut Self) -> __map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut T>> {
        __map_iterator::<__tree_iterator<__value_type<_Key, _Tp>, *mut T>>::new_T(__Cr___tree_16ad7::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            _Allocator,
        >::end::<T>(
            &raw mut (*this).__tree_
        ))
    }

    #[inline]
    pub unsafe fn end_const<T: Copy>(
        this: *const Self,
    ) -> __map_const_iterator<__tree_const_iterator<__value_type<_Key, _Tp>, *mut T>> {
        __map_const_iterator::<__tree_const_iterator<__value_type<_Key, _Tp>, *mut T>>::__Cr_new_T_dfe2f(
            __Cr___tree_16ad7::<
                __value_type<_Key, _Tp>,
                __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
                _Allocator,
            >::end_const::<T>(&raw const (*this).__tree_),
        )
    }
}

#[cfg(feature = "v8")]
impl<_Key: Copy, _Tp: Copy, _Compare: Copy, T: Copy> __Cr_map_70abd<_Key, _Tp, _Compare, T> {
    #[inline]
    pub unsafe fn ctor_T(this: *mut Self, __comp: _Compare, __a: ZoneAllocator<pair<_Key, _Tp>>) {
        __Cr___tree_07227::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >::ctor_T_T(
            &raw mut (*this).__tree_,
            __map_value_compare::<_Key, pair<_Key, _Tp>, _Compare>::new_T(__comp),
            __a,
        );
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut T>> {
        __map_iterator::<__tree_iterator<__value_type<_Key, _Tp>, *mut T>>::new_T(__Cr___tree_07227::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >::begin::<T>(
            &raw mut (*this).__tree_
        ))
    }

    #[inline]
    pub unsafe fn begin_const(
        this: *const Self,
    ) -> __map_const_iterator<__tree_const_iterator<__value_type<_Key, _Tp>, *mut T>> {
        __map_const_iterator::<__tree_const_iterator<__value_type<_Key, _Tp>, *mut T>>::__Cr_new_T_dfe2f(
            __Cr___tree_07227::<
                __value_type<_Key, _Tp>,
                __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
                ZoneAllocator<pair<_Key, _Tp>>,
                ZoneAllocator<T>,
            >::begin_const(&raw const (*this).__tree_),
        )
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut T>> {
        __map_iterator::<__tree_iterator<__value_type<_Key, _Tp>, *mut T>>::new_T(__Cr___tree_07227::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >::end::<T>(
            &raw mut (*this).__tree_
        ))
    }

    #[inline]
    pub unsafe fn end_const(
        this: *const Self,
    ) -> __map_const_iterator<__tree_const_iterator<__value_type<_Key, _Tp>, *mut T>> {
        __map_const_iterator::<__tree_const_iterator<__value_type<_Key, _Tp>, *mut T>>::__Cr_new_T_dfe2f(
            __Cr___tree_07227::<
                __value_type<_Key, _Tp>,
                __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
                ZoneAllocator<pair<_Key, _Tp>>,
                ZoneAllocator<T>,
            >::end_const(&raw const (*this).__tree_),
        )
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __Cr___tree_07227::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >::size(&raw const (*this).__tree_)
    }
}

impl<_Key: Copy> __Cr_map_a2b55<_Key, i32, __Cr_less_755af<_Key>, allocator<pair<_Key, i32>>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_op_assign_T_704eb(this: *mut Self, __m: *const Self) -> *mut Self
    where
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_51565<__value_type<_Key, i32>, pair<_Key, i32>>,
            __tree_node_destructor<allocator<__Cr___tree_node_51565<__value_type<_Key, i32>, pair<_Key, i32>>>>,
        >: rt::Destroy,
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_51565<__value_type<_Key, i32>, pair<_Key, i32>>,
            __tree___tree_deleter<
                __value_type<_Key, i32>,
                __map_value_compare<_Key, pair<_Key, i32>, __Cr_less_755af<_Key>>,
                allocator<pair<_Key, i32>>,
                allocator<__Cr___tree_node_51565<__value_type<_Key, i32>, pair<_Key, i32>>>,
            >,
        >: rt::Destroy,
    {
        __Cr___tree_16ad7::<
            __value_type<_Key, i32>,
            __map_value_compare<_Key, pair<_Key, i32>, __Cr_less_755af<_Key>>,
            allocator<pair<_Key, i32>>,
        >::__Cr_op_assign_T_c4cab(&raw mut (*this).__tree_, &raw const (*__m).__tree_);
        this
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy>
    __Cr_map_70abd<i32, _Tp, __Cr_less_755af<i32>, __Cr___tree_node_51565<__value_type<i32, _Tp>, pair<i32, _Tp>>>
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_op_assign_T_66527(this: *mut Self, __m: *const Self) -> *mut Self
    where
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_51565<__value_type<i32, _Tp>, pair<i32, _Tp>>,
            __tree_node_destructor<ZoneAllocator<__Cr___tree_node_51565<__value_type<i32, _Tp>, pair<i32, _Tp>>>>,
        >: rt::Destroy,
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_51565<__value_type<i32, _Tp>, pair<i32, _Tp>>,
            __tree___tree_deleter<
                __value_type<i32, _Tp>,
                __map_value_compare<i32, pair<i32, _Tp>, __Cr_less_755af<i32>>,
                ZoneAllocator<pair<i32, _Tp>>,
                ZoneAllocator<__Cr___tree_node_51565<__value_type<i32, _Tp>, pair<i32, _Tp>>>,
            >,
        >: rt::Destroy,
    {
        __Cr___tree_07227::<
            __value_type<i32, _Tp>,
            __map_value_compare<i32, pair<i32, _Tp>, __Cr_less_755af<i32>>,
            ZoneAllocator<pair<i32, _Tp>>,
            ZoneAllocator<__Cr___tree_node_51565<__value_type<i32, _Tp>, pair<i32, _Tp>>>,
        >::__Cr_op_assign_T_15103(&raw mut (*this).__tree_, &raw const (*__m).__tree_);
        this
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_emplace_i32_ref_T_1185_cde59(
        this: *mut Self,
        __args: *const i32,
        __args_2: *const _Tp,
    ) -> pair<
        __map_iterator<
            __tree_iterator<
                __value_type<i32, _Tp>,
                *mut __Cr___tree_node_51565<__value_type<i32, _Tp>, pair<i32, _Tp>>,
            >,
        >,
        bool,
    >
    where
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_51565<__value_type<i32, _Tp>, pair<i32, _Tp>>,
            __tree_node_destructor<ZoneAllocator<__Cr___tree_node_51565<__value_type<i32, _Tp>, pair<i32, _Tp>>>>,
        >: rt::Destroy,
    {
        pair::<
            __map_iterator<
                __tree_iterator<
                    __value_type<i32, _Tp>,
                    *mut __Cr___tree_node_51565<__value_type<i32, _Tp>, pair<i32, _Tp>>,
                >,
            >,
            bool,
        >::__Cr_new_T_185_7f1c3(__Cr___tree_07227::<
            __value_type<i32, _Tp>,
            __map_value_compare<i32, pair<i32, _Tp>, __Cr_less_755af<i32>>,
            ZoneAllocator<pair<i32, _Tp>>,
            ZoneAllocator<__Cr___tree_node_51565<__value_type<i32, _Tp>, pair<i32, _Tp>>>,
        >::__Cr___emplace_unique_i32_ref_T_1076_74c45(
            &raw mut (*this).__tree_, __args, __args_2
        ))
    }

    #[inline]
    pub unsafe fn __Cr_emplace_i32_ref_T_1185_fd7fd<_Args0: Copy, _Args1: Copy>(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *mut _Tp,
    ) -> pair<
        __map_iterator<
            __tree_iterator<
                __value_type<i32, _Tp>,
                *mut __Cr___tree_node_51565<__value_type<i32, _Tp>, pair<i32, _Tp>>,
            >,
        >,
        bool,
    >
    where
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_51565<__value_type<i32, _Tp>, pair<i32, _Tp>>,
            __tree_node_destructor<ZoneAllocator<__Cr___tree_node_51565<__value_type<i32, _Tp>, pair<i32, _Tp>>>>,
        >: rt::Destroy,
    {
        pair::<
            __map_iterator<
                __tree_iterator<
                    __value_type<i32, _Tp>,
                    *mut __Cr___tree_node_51565<__value_type<i32, _Tp>, pair<i32, _Tp>>,
                >,
            >,
            bool,
        >::__Cr_new_T_185_7f1c3(__Cr___tree_07227::<
            __value_type<i32, _Tp>,
            __map_value_compare<i32, pair<i32, _Tp>, __Cr_less_755af<i32>>,
            ZoneAllocator<pair<i32, _Tp>>,
            ZoneAllocator<__Cr___tree_node_51565<__value_type<i32, _Tp>, pair<i32, _Tp>>>,
        >::__Cr___emplace_unique_i32_ref_T_1076_d126f::<_Args0, _Args1>(
            &raw mut (*this).__tree_, __args, __args_2
        ))
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_erase_i32_ref_8e599(this: *mut Self, __k: *const i32) -> usize {
        __Cr___tree_07227::<
            __value_type<i32, _Tp>,
            __map_value_compare<i32, pair<i32, _Tp>, __Cr_less_755af<i32>>,
            ZoneAllocator<pair<i32, _Tp>>,
            ZoneAllocator<__Cr___tree_node_51565<__value_type<i32, _Tp>, pair<i32, _Tp>>>,
        >::__erase_unique(&raw mut (*this).__tree_, __k)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_find_i32_ref_const_a66b3(
        this: *const Self,
        __k: *const i32,
    ) -> __map_const_iterator<
        __tree_const_iterator<
            __value_type<i32, _Tp>,
            *mut __Cr___tree_node_51565<__value_type<i32, _Tp>, pair<i32, _Tp>>,
        >,
    > {
        __map_const_iterator::<
            __tree_const_iterator<
                __value_type<i32, _Tp>,
                *mut __Cr___tree_node_51565<__value_type<i32, _Tp>, pair<i32, _Tp>>,
            >,
        >::__Cr_new_T_dfe2f(__Cr___tree_07227::<
            __value_type<i32, _Tp>,
            __map_value_compare<i32, pair<i32, _Tp>, __Cr_less_755af<i32>>,
            ZoneAllocator<pair<i32, _Tp>>,
            ZoneAllocator<__Cr___tree_node_51565<__value_type<i32, _Tp>, pair<i32, _Tp>>>,
        >::find_i32_ref_const_1267(&raw const (*this).__tree_, __k))
    }
}

#[cfg(feature = "v8")]
impl<_Key: Copy, _Tp: Copy>
    __Cr_map_70abd<_Key, _Tp, __Cr_less_755af<_Key>, __Cr___tree_node_c55ed<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>
{
    #[inline]
    pub unsafe fn __Cr_op_assign_T_e9ce7(this: *mut Self, __m: *const Self) -> *mut Self
    where
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_c55ed<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __tree_node_destructor<ZoneAllocator<__Cr___tree_node_c55ed<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_c55ed<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __tree___tree_deleter<
                __value_type<_Key, _Tp>,
                __map_value_compare<_Key, pair<_Key, _Tp>, __Cr_less_755af<_Key>>,
                ZoneAllocator<pair<_Key, _Tp>>,
                ZoneAllocator<__Cr___tree_node_c55ed<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
            >,
        >: rt::Destroy,
    {
        __Cr___tree_07227::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, __Cr_less_755af<_Key>>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >::__Cr_op_assign_T_12335(&raw mut (*this).__tree_, &raw const (*__m).__tree_);
        this
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_T_f13d7(this: *mut Self, __m: *const Self) -> *mut Self
    where
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_c55ed<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __tree_node_destructor<ZoneAllocator<__Cr___tree_node_c55ed<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>>,
        >: rt::Destroy,
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_c55ed<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            __tree___tree_deleter<
                __value_type<_Key, _Tp>,
                __map_value_compare<_Key, pair<_Key, _Tp>, __Cr_less_755af<_Key>>,
                ZoneAllocator<pair<_Key, _Tp>>,
                ZoneAllocator<__Cr___tree_node_c55ed<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
            >,
        >: rt::Destroy,
    {
        __Cr___tree_07227::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, __Cr_less_755af<_Key>>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >::__Cr_op_assign_T_8df51(&raw mut (*this).__tree_, &raw const (*__m).__tree_);
        this
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy>
    __Cr_map_70abd<
        pair<*mut Node, usize>,
        _Tp,
        less_pair_Node_ptr_usize,
        __Cr___tree_node_c55ed<__value_type<pair<*mut Node, usize>, _Tp>, pair<pair<*mut Node, usize>, _Tp>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_op_assign_T_f2467(this: *mut Self, __m: *const Self) -> *mut Self
    where
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_c55ed<__value_type<pair<*mut Node, usize>, _Tp>, pair<pair<*mut Node, usize>, _Tp>>,
            __tree_node_destructor<
                ZoneAllocator<
                    __Cr___tree_node_c55ed<
                        __value_type<pair<*mut Node, usize>, _Tp>,
                        pair<pair<*mut Node, usize>, _Tp>,
                    >,
                >,
            >,
        >: rt::Destroy,
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_c55ed<__value_type<pair<*mut Node, usize>, _Tp>, pair<pair<*mut Node, usize>, _Tp>>,
            __tree___tree_deleter<
                __value_type<pair<*mut Node, usize>, _Tp>,
                __map_value_compare<
                    pair<*mut Node, usize>,
                    pair<pair<*mut Node, usize>, _Tp>,
                    less_pair_Node_ptr_usize,
                >,
                ZoneAllocator<pair<pair<*mut Node, usize>, _Tp>>,
                ZoneAllocator<
                    __Cr___tree_node_c55ed<
                        __value_type<pair<*mut Node, usize>, _Tp>,
                        pair<pair<*mut Node, usize>, _Tp>,
                    >,
                >,
            >,
        >: rt::Destroy,
    {
        __Cr___tree_07227::<
            __value_type<pair<*mut Node, usize>, _Tp>,
            __map_value_compare<pair<*mut Node, usize>, pair<pair<*mut Node, usize>, _Tp>, less_pair_Node_ptr_usize>,
            ZoneAllocator<pair<pair<*mut Node, usize>, _Tp>>,
            ZoneAllocator<
                __Cr___tree_node_c55ed<__value_type<pair<*mut Node, usize>, _Tp>, pair<pair<*mut Node, usize>, _Tp>>,
            >,
        >::__Cr_op_assign_T_cf30b(&raw mut (*this).__tree_, &raw const (*__m).__tree_);
        this
    }

    #[inline]
    pub unsafe fn __Cr_emplace_pair_Node_ptr_usize_ref_T_1185_7658d(
        this: *mut Self,
        __args: *const pair<*mut Node, usize>,
        __args_2: *const _Tp,
    ) -> pair<
        __map_iterator<
            __tree_iterator<
                __value_type<pair<*mut Node, usize>, _Tp>,
                *mut __Cr___tree_node_c55ed<
                    __value_type<pair<*mut Node, usize>, _Tp>,
                    pair<pair<*mut Node, usize>, _Tp>,
                >,
            >,
        >,
        bool,
    >
    where
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_c55ed<__value_type<pair<*mut Node, usize>, _Tp>, pair<pair<*mut Node, usize>, _Tp>>,
            __tree_node_destructor<
                ZoneAllocator<
                    __Cr___tree_node_c55ed<
                        __value_type<pair<*mut Node, usize>, _Tp>,
                        pair<pair<*mut Node, usize>, _Tp>,
                    >,
                >,
            >,
        >: rt::Destroy,
    {
        pair::<
            __map_iterator<
                __tree_iterator<
                    __value_type<pair<*mut Node, usize>, _Tp>,
                    *mut __Cr___tree_node_c55ed<
                        __value_type<pair<*mut Node, usize>, _Tp>,
                        pair<pair<*mut Node, usize>, _Tp>,
                    >,
                >,
            >,
            bool,
        >::__Cr_new_T_185_7f1c3(__Cr___tree_07227::<
            __value_type<pair<*mut Node, usize>, _Tp>,
            __map_value_compare<pair<*mut Node, usize>, pair<pair<*mut Node, usize>, _Tp>, less_pair_Node_ptr_usize>,
            ZoneAllocator<pair<pair<*mut Node, usize>, _Tp>>,
            ZoneAllocator<
                __Cr___tree_node_c55ed<__value_type<pair<*mut Node, usize>, _Tp>, pair<pair<*mut Node, usize>, _Tp>>,
            >,
        >::__Cr___emplace_unique_pair_Node_ptr_usize_ref_T_1076_a6b85(
            &raw mut (*this).__tree_, __args, __args_2
        ))
    }

    #[inline]
    pub unsafe fn __Cr_emplace_pair_Node_ptr_usize_ref_T_1185_9ad71(
        this: *mut Self,
        __args: *mut pair<*mut Node, usize>,
        __args_2: *mut _Tp,
    ) -> pair<
        __map_iterator<
            __tree_iterator<
                __value_type<pair<*mut Node, usize>, _Tp>,
                *mut __Cr___tree_node_c55ed<
                    __value_type<pair<*mut Node, usize>, _Tp>,
                    pair<pair<*mut Node, usize>, _Tp>,
                >,
            >,
        >,
        bool,
    >
    where
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_c55ed<__value_type<pair<*mut Node, usize>, _Tp>, pair<pair<*mut Node, usize>, _Tp>>,
            __tree_node_destructor<
                ZoneAllocator<
                    __Cr___tree_node_c55ed<
                        __value_type<pair<*mut Node, usize>, _Tp>,
                        pair<pair<*mut Node, usize>, _Tp>,
                    >,
                >,
            >,
        >: rt::Destroy,
    {
        pair::<
            __map_iterator<
                __tree_iterator<
                    __value_type<pair<*mut Node, usize>, _Tp>,
                    *mut __Cr___tree_node_c55ed<
                        __value_type<pair<*mut Node, usize>, _Tp>,
                        pair<pair<*mut Node, usize>, _Tp>,
                    >,
                >,
            >,
            bool,
        >::__Cr_new_T_185_7f1c3(__Cr___tree_07227::<
            __value_type<pair<*mut Node, usize>, _Tp>,
            __map_value_compare<pair<*mut Node, usize>, pair<pair<*mut Node, usize>, _Tp>, less_pair_Node_ptr_usize>,
            ZoneAllocator<pair<pair<*mut Node, usize>, _Tp>>,
            ZoneAllocator<
                __Cr___tree_node_c55ed<__value_type<pair<*mut Node, usize>, _Tp>, pair<pair<*mut Node, usize>, _Tp>>,
            >,
        >::__Cr___emplace_unique_pair_Node_ptr_usize_ref_T_1076_bd82d(
            &raw mut (*this).__tree_, __args, __args_2
        ))
    }

    #[inline]
    pub unsafe fn erase_pair_Node_ptr_usize_ref(this: *mut Self, __k: *const pair<*mut Node, usize>) -> usize {
        __Cr___tree_07227::<
            __value_type<pair<*mut Node, usize>, _Tp>,
            __map_value_compare<pair<*mut Node, usize>, pair<pair<*mut Node, usize>, _Tp>, less_pair_Node_ptr_usize>,
            ZoneAllocator<pair<pair<*mut Node, usize>, _Tp>>,
            ZoneAllocator<
                __Cr___tree_node_c55ed<__value_type<pair<*mut Node, usize>, _Tp>, pair<pair<*mut Node, usize>, _Tp>>,
            >,
        >::__erase_unique_pair_Node_ptr_usize_ref(&raw mut (*this).__tree_, __k)
    }

    #[inline]
    pub unsafe fn find_pair_Node_ptr_usize_ref(
        this: *const Self,
        __k: *const pair<*mut Node, usize>,
    ) -> __map_const_iterator<
        __tree_const_iterator<
            __value_type<pair<*mut Node, usize>, _Tp>,
            *mut __Cr___tree_node_c55ed<__value_type<pair<*mut Node, usize>, _Tp>, pair<pair<*mut Node, usize>, _Tp>>,
        >,
    > {
        __map_const_iterator::<
            __tree_const_iterator<
                __value_type<pair<*mut Node, usize>, _Tp>,
                *mut __Cr___tree_node_c55ed<
                    __value_type<pair<*mut Node, usize>, _Tp>,
                    pair<pair<*mut Node, usize>, _Tp>,
                >,
            >,
        >::__Cr_new_T_dfe2f(__Cr___tree_07227::<
            __value_type<pair<*mut Node, usize>, _Tp>,
            __map_value_compare<pair<*mut Node, usize>, pair<pair<*mut Node, usize>, _Tp>, less_pair_Node_ptr_usize>,
            ZoneAllocator<pair<pair<*mut Node, usize>, _Tp>>,
            ZoneAllocator<
                __Cr___tree_node_c55ed<__value_type<pair<*mut Node, usize>, _Tp>, pair<pair<*mut Node, usize>, _Tp>>,
            >,
        >::find_pair_Node_ptr_usize_ref_const_1267(&raw const (*this).__tree_, __k))
    }
}

impl<_Key: Copy, _Tp: Copy> __Cr_map_a2b55<_Key, _Tp, __Cr_less_755af<_Key>, allocator<pair<_Key, _Tp>>> {
    #[inline]
    pub unsafe fn ctor_T(this: *mut Self, __m: *mut Self) {
        __Cr___tree_16ad7::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, __Cr_less_755af<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >::__Cr_ctor_T_6d7f5(&raw mut (*this).__tree_, &raw mut (*__m).__tree_);
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_T_7276d(this: *mut Self, __m: *mut Self) -> *mut Self {
        __Cr___tree_16ad7::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, __Cr_less_755af<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >::__Cr_op_assign_T_cad43(&raw mut (*this).__tree_, &raw mut (*__m).__tree_);
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_d26fd(this: *mut Self) {
        __Cr___tree_16ad7::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, __Cr_less_755af<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >::__Cr_dtor_d0fa1(&raw mut (*this).__tree_);
    }

    #[inline]
    pub unsafe fn cbegin<T: Copy>(
        this: *const Self,
    ) -> __map_const_iterator<__tree_const_iterator<__value_type<_Key, _Tp>, *mut T>> {
        Self::begin_const::<T>(this)
    }

    #[inline]
    pub unsafe fn cend<T: Copy>(
        this: *const Self,
    ) -> __map_const_iterator<__tree_const_iterator<__value_type<_Key, _Tp>, *mut T>> {
        Self::end_const::<T>(this)
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __Cr___tree_16ad7::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, __Cr_less_755af<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >::size(&raw const (*this).__tree_)
    }

    #[inline]
    pub unsafe fn __Cr_erase_T_e90f1<T: Copy>(
        this: *mut Self,
        __p: __map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut T>>,
    ) -> __map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut T>> {
        __map_iterator::<__tree_iterator<__value_type<_Key, _Tp>, *mut T>>::new_T(__Cr___tree_16ad7::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, __Cr_less_755af<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >::__Cr_erase_T_fe707::<T>(
            &raw mut (*this).__tree_,
            __tree_const_iterator::<__value_type<_Key, _Tp>, *mut T>::__Cr_new_T_f762f(__p.__i_),
        ))
    }

    #[inline]
    pub unsafe fn __Cr_clear_c66c5(this: *mut Self) {
        __Cr___tree_16ad7::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, __Cr_less_755af<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >::__Cr_clear_48415(&raw mut (*this).__tree_);
    }
}

#[cfg(feature = "v8")]
impl<_Key: Copy, _Tp: Copy, T: Copy> __Cr_map_70abd<_Key, _Tp, __Cr_less_755af<_Key>, T> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __m: *mut Self) {
        __Cr___tree_07227::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, __Cr_less_755af<_Key>>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >::__Cr_ctor_T_da2a3(&raw mut (*this).__tree_, &raw mut (*__m).__tree_);
    }
}

#[cfg(feature = "torque_base")]
impl<T: Copy>
    __Cr_map_a2b55<
        SourceId,
        __Cr_vector_a38e9<T, allocator<T>>,
        __Cr_less_755af<SourceId>,
        allocator<pair<SourceId, __Cr_vector_a38e9<T, allocator<T>>>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_op_assign_T_a1aad(this: *mut Self, __m: *mut Self) -> *mut Self {
        __Cr___tree_16ad7::<
            __value_type<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
            __map_value_compare<
                SourceId,
                pair<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_less_755af<SourceId>,
            >,
            allocator<pair<SourceId, __Cr_vector_a38e9<T, allocator<T>>>>,
        >::__Cr_op_assign_T_2e725(&raw mut (*this).__tree_, &raw mut (*__m).__tree_);
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_577a1(this: *mut Self) {
        __Cr___tree_16ad7::<
            __value_type<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
            __map_value_compare<
                SourceId,
                pair<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_less_755af<SourceId>,
            >,
            allocator<pair<SourceId, __Cr_vector_a38e9<T, allocator<T>>>>,
        >::__Cr_dtor_ee6bf(&raw mut (*this).__tree_);
    }

    pub unsafe fn __Cr_op_index_SourceId_ref_b7193(
        this: *mut Self,
        __k: *const SourceId,
    ) -> *mut __Cr_vector_a38e9<T, allocator<T>>
    where
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_c55ed<
                __value_type<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
                pair<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
            >,
            __tree_node_destructor<
                allocator<
                    __Cr___tree_node_c55ed<
                        __value_type<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
                        pair<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
                    >,
                >,
            >,
        >: rt::Destroy,
    {
        &raw mut (*__tree_iterator::<
            __value_type<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
            *mut __Cr___tree_node_c55ed<
                __value_type<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
                pair<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
            >,
        >::__Cr_op_arrow_const_e5f95(
            &__Cr___tree_16ad7::<
                __value_type<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
                __map_value_compare<
                    SourceId,
                    pair<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
                    __Cr_less_755af<SourceId>,
                >,
                allocator<pair<SourceId, __Cr_vector_a38e9<T, allocator<T>>>>,
            >::__emplace_unique_piecewise_construct_t_ref_tuple_SourceId_ref_re(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const SourceId>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl<_Compare: Copy>
    __Cr_map_a2b55<basic_string<i8>, basic_string<i8>, _Compare, allocator<pair_const_string_const_string>>
{
    #[inline]
    pub unsafe fn __Cr_dtor_66949(this: *mut Self) {
        __Cr___tree_16ad7::<
            __value_type_const_string_const_string,
            __map_value_compare<basic_string<i8>, pair_const_string_const_string, _Compare>,
            allocator<pair_const_string_const_string>,
        >::__Cr_dtor_3c72f(&raw mut (*this).__tree_);
    }
}

impl<_Key: Copy, _Tp: Copy, _Compare: Copy> __Cr_map_a2b55<_Key, _Tp, _Compare, allocator<pair<_Key, _Tp>>> {
    #[inline]
    pub unsafe fn __Cr_dtor_d75ed(this: *mut Self) {
        __Cr___tree_16ad7::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            allocator<pair<_Key, _Tp>>,
        >::__Cr_dtor_13655(&raw mut (*this).__tree_);
    }
}

#[cfg(feature = "v8")]
impl<_Key: Copy, _Tp: Copy, _Compare: Copy>
    __Cr_map_70abd<_Key, _Tp, _Compare, __Cr___tree_node_c55ed<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>
{
    #[inline]
    pub unsafe fn __Cr_dtor_8ad13(this: *mut Self) {
        __Cr___tree_07227::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >::__Cr_dtor_e0539(&raw mut (*this).__tree_);
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __Cr___tree_07227::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >::size(&raw const (*this).__tree_)
            == 0
    }

    #[inline]
    pub unsafe fn erase(
        this: *mut Self,
        __p: __map_iterator<
            __tree_iterator<
                __value_type<_Key, _Tp>,
                *mut __Cr___tree_node_c55ed<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            >,
        >,
    ) -> __map_iterator<
        __tree_iterator<__value_type<_Key, _Tp>, *mut __Cr___tree_node_c55ed<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
    > {
        __map_iterator::<
            __tree_iterator<
                __value_type<_Key, _Tp>,
                *mut __Cr___tree_node_c55ed<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            >,
        >::new_T(__Cr___tree_07227::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >::erase(
            &raw mut (*this).__tree_,
            __tree_const_iterator::<
                __value_type<_Key, _Tp>,
                *mut __Cr___tree_node_c55ed<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            >::__Cr_new_T_f762f(__p.__i_),
        ))
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        __Cr___tree_07227::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >::clear(&raw mut (*this).__tree_);
    }
}

impl<_Key: Copy>
    __Cr_map_a2b55<_Key, basic_string<i8>, __Cr_less_755af<_Key>, allocator<pair<_Key, basic_string<i8>>>>
{
    #[inline]
    pub unsafe fn __Cr_dtor_069d7(this: *mut Self) {
        __Cr___tree_16ad7::<
            __value_type<_Key, basic_string<i8>>,
            __map_value_compare<_Key, pair<_Key, basic_string<i8>>, __Cr_less_755af<_Key>>,
            allocator<pair<_Key, basic_string<i8>>>,
        >::__Cr_dtor_df2a7(&raw mut (*this).__tree_);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_36a41(this: *mut Self) {
        __Cr___tree_16ad7::<
            __value_type<_Key, basic_string<i8>>,
            __map_value_compare<_Key, pair<_Key, basic_string<i8>>, __Cr_less_755af<_Key>>,
            allocator<pair<_Key, basic_string<i8>>>,
        >::__Cr_dtor_f1c91(&raw mut (*this).__tree_);
    }
}

#[cfg(feature = "v8")]
impl<_Key: Copy, _Tp: Copy>
    __Cr_map_70abd<_Key, _Tp, __Cr_less_755af<_Key>, __Cr___tree_node_51565<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>
{
    #[inline]
    pub unsafe fn __Cr_dtor_f60cb(this: *mut Self) {
        __Cr___tree_07227::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, __Cr_less_755af<_Key>>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<__Cr___tree_node_51565<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >::__Cr_dtor_db405(&raw mut (*this).__tree_);
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy>
    __Cr_map_a2b55<pair<i32, String16>, _Tp, less_pair_i32_String16, allocator<pair<pair<i32, String16>, _Tp>>>
{
    #[inline]
    pub unsafe fn __Cr_dtor_dbde7(this: *mut Self) {
        __Cr___tree_16ad7::<
            __value_type<pair<i32, String16>, _Tp>,
            __map_value_compare<pair<i32, String16>, pair<pair<i32, String16>, _Tp>, less_pair_i32_String16>,
            allocator<pair<pair<i32, String16>, _Tp>>,
        >::__Cr_dtor_b44fd(&raw mut (*this).__tree_);
    }

    #[inline]
    pub unsafe fn __Cr_erase_T_47633(
        this: *mut Self,
        __p: __map_iterator<
            __tree_iterator<
                __value_type<pair<i32, String16>, _Tp>,
                *mut __Cr___tree_node_c55ed<__value_type<pair<i32, String16>, _Tp>, pair<pair<i32, String16>, _Tp>>,
            >,
        >,
    ) -> __map_iterator<
        __tree_iterator<
            __value_type<pair<i32, String16>, _Tp>,
            *mut __Cr___tree_node_c55ed<__value_type<pair<i32, String16>, _Tp>, pair<pair<i32, String16>, _Tp>>,
        >,
    > {
        __map_iterator::<
            __tree_iterator<
                __value_type<pair<i32, String16>, _Tp>,
                *mut __Cr___tree_node_c55ed<__value_type<pair<i32, String16>, _Tp>, pair<pair<i32, String16>, _Tp>>,
            >,
        >::new_T(__Cr___tree_16ad7::<
            __value_type<pair<i32, String16>, _Tp>,
            __map_value_compare<pair<i32, String16>, pair<pair<i32, String16>, _Tp>, less_pair_i32_String16>,
            allocator<pair<pair<i32, String16>, _Tp>>,
        >::__Cr_erase_T_f0b15(
            &raw mut (*this).__tree_,
            __tree_const_iterator::<
                __value_type<pair<i32, String16>, _Tp>,
                *mut __Cr___tree_node_c55ed<__value_type<pair<i32, String16>, _Tp>, pair<pair<i32, String16>, _Tp>>,
            >::__Cr_new_T_f762f(__p.__i_),
        ))
    }

    #[inline]
    pub unsafe fn find_pair_i32_String16_ref(
        this: *mut Self,
        __k: *const pair<i32, String16>,
    ) -> __map_iterator<
        __tree_iterator<
            __value_type<pair<i32, String16>, _Tp>,
            *mut __Cr___tree_node_c55ed<__value_type<pair<i32, String16>, _Tp>, pair<pair<i32, String16>, _Tp>>,
        >,
    > {
        __map_iterator::<
            __tree_iterator<
                __value_type<pair<i32, String16>, _Tp>,
                *mut __Cr___tree_node_c55ed<__value_type<pair<i32, String16>, _Tp>, pair<pair<i32, String16>, _Tp>>,
            >,
        >::new_T(__Cr___tree_16ad7::<
            __value_type<pair<i32, String16>, _Tp>,
            __map_value_compare<pair<i32, String16>, pair<pair<i32, String16>, _Tp>, less_pair_i32_String16>,
            allocator<pair<pair<i32, String16>, _Tp>>,
        >::find_pair_i32_String16_ref(&raw mut (*this).__tree_, __k))
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    __Cr_map_a2b55<
        pair_const_string_i32,
        Global<T>,
        __Cr_less_755af<pair_const_string_i32>,
        allocator<pair<pair_const_string_i32, Global<T>>>,
    >
{
    #[cfg(feature = "shell")]
    #[inline]
    pub unsafe fn __Cr_dtor_67fe9(this: *mut Self) {
        __Cr___tree_16ad7::<
            __value_type<pair_const_string_i32, Global<T>>,
            __map_value_compare<
                pair_const_string_i32,
                pair<pair_const_string_i32, Global<T>>,
                __Cr_less_755af<pair_const_string_i32>,
            >,
            allocator<pair<pair_const_string_i32, Global<T>>>,
        >::__Cr_dtor_99f29(&raw mut (*this).__tree_);
    }

    #[cfg(feature = "shell")]
    #[inline]
    pub unsafe fn __Cr_insert_T_1195_41597(
        this: *mut Self,
        __p: *mut pair<pair_const_string_i32, Global<T>>,
    ) -> pair<
        __map_iterator<
            __tree_iterator<
                __value_type<pair_const_string_i32, Global<T>>,
                *mut __Cr___tree_node_c55ed<
                    __value_type<pair_const_string_i32, Global<T>>,
                    pair<pair_const_string_i32, Global<T>>,
                >,
            >,
        >,
        bool,
    >
    where
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_c55ed<
                __value_type<pair_const_string_i32, Global<T>>,
                pair<pair_const_string_i32, Global<T>>,
            >,
            __tree_node_destructor<
                allocator<
                    __Cr___tree_node_c55ed<
                        __value_type<pair_const_string_i32, Global<T>>,
                        pair<pair_const_string_i32, Global<T>>,
                    >,
                >,
            >,
        >: rt::Destroy,
    {
        pair::<
            __map_iterator<
                __tree_iterator<
                    __value_type<pair_const_string_i32, Global<T>>,
                    *mut __Cr___tree_node_c55ed<
                        __value_type<pair_const_string_i32, Global<T>>,
                        pair<pair_const_string_i32, Global<T>>,
                    >,
                >,
            >,
            bool,
        >::__Cr_new_T_185_7f1c3(__Cr___tree_16ad7::<
            __value_type<pair_const_string_i32, Global<T>>,
            __map_value_compare<
                pair_const_string_i32,
                pair<pair_const_string_i32, Global<T>>,
                __Cr_less_755af<pair_const_string_i32>,
            >,
            allocator<pair<pair_const_string_i32, Global<T>>>,
        >::__Cr___emplace_unique_T_1076_735bf(&raw mut (*this).__tree_, __p))
    }

    #[cfg(feature = "shell")]
    #[inline]
    pub unsafe fn count_pair_string_ModuleType_ref(this: *const Self, __k: *const pair_const_string_i32) -> usize {
        __Cr___tree_16ad7::<
            __value_type<pair_const_string_i32, Global<T>>,
            __map_value_compare<
                pair_const_string_i32,
                pair<pair_const_string_i32, Global<T>>,
                __Cr_less_755af<pair_const_string_i32>,
            >,
            allocator<pair<pair_const_string_i32, Global<T>>>,
        >::__count_unique_pair_string_ModuleType_ref(&raw const (*this).__tree_, __k)
    }
}

impl<_Tp: Copy>
    __Cr_map_a2b55<basic_string<i8>, _Tp, __Cr_less_755af<basic_string<i8>>, allocator<pair<basic_string<i8>, _Tp>>>
{
    #[inline]
    pub unsafe fn __Cr_dtor_10063(this: *mut Self) {
        __Cr___tree_16ad7::<
            __value_type<basic_string<i8>, _Tp>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, _Tp>, __Cr_less_755af<basic_string<i8>>>,
            allocator<pair<basic_string<i8>, _Tp>>,
        >::__Cr_dtor_4774d(&raw mut (*this).__tree_);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_80209(this: *mut Self) {
        __Cr___tree_16ad7::<
            __value_type<basic_string<i8>, _Tp>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, _Tp>, __Cr_less_755af<basic_string<i8>>>,
            allocator<pair<basic_string<i8>, _Tp>>,
        >::__Cr_dtor_0b579(&raw mut (*this).__tree_);
    }

    #[inline]
    pub unsafe fn __Cr_at_i8_array_ref_const_1162_4b537<const N: usize>(
        this: *const Self,
        __arg: *const [i8; N],
    ) -> *const _Tp {
        let mut parts =
            __Cr___tree_16ad7::<
                __value_type<basic_string<i8>, _Tp>,
                __map_value_compare<basic_string<i8>, pair<basic_string<i8>, _Tp>, __Cr_less_755af<basic_string<i8>>>,
                allocator<pair<basic_string<i8>, _Tp>>,
            >::__Cr___find_equal_i8_array_ref_const_1437_29711::<N>(&raw const (*this).__tree_, __arg);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        if (*child).is_null() {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"map::at:  key not found".as_ptr());
        }
        &raw const (*__Cr___tree_node_c55ed::<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>::__get_value(__Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __Cr___tree_node_c55ed<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>>(*child))).second
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __Cr_emplace_string_ref_T_1185_72907<_Args1: Copy>(
        this: *mut Self,
        __args: *const basic_string<i8>,
        __args_2: *mut _Tp,
    ) -> pair<
        __map_iterator<
            __tree_iterator<
                __value_type<basic_string<i8>, _Tp>,
                *mut __Cr___tree_node_c55ed<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
            >,
        >,
        bool,
    >
    where
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_c55ed<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
            __tree_node_destructor<
                allocator<__Cr___tree_node_c55ed<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>>,
            >,
        >: rt::Destroy,
    {
        pair::<
            __map_iterator<
                __tree_iterator<
                    __value_type<basic_string<i8>, _Tp>,
                    *mut __Cr___tree_node_c55ed<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
                >,
            >,
            bool,
        >::__Cr_new_T_185_7f1c3(__Cr___tree_16ad7::<
            __value_type<basic_string<i8>, _Tp>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, _Tp>, __Cr_less_755af<basic_string<i8>>>,
            allocator<pair<basic_string<i8>, _Tp>>,
        >::__Cr___emplace_unique_string_ref_T_1076_e9401::<_Args1>(
            &raw mut (*this).__tree_, __args, __args_2
        ))
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __Cr_emplace_string_ref_T_1185_3e6b1<_Args1: Copy>(
        this: *mut Self,
        __args: *mut basic_string<i8>,
        __args_2: *mut _Tp,
    ) -> pair<
        __map_iterator<
            __tree_iterator<
                __value_type<basic_string<i8>, _Tp>,
                *mut __Cr___tree_node_c55ed<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
            >,
        >,
        bool,
    >
    where
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_c55ed<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
            __tree_node_destructor<
                allocator<__Cr___tree_node_c55ed<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>>,
            >,
        >: rt::Destroy,
    {
        pair::<
            __map_iterator<
                __tree_iterator<
                    __value_type<basic_string<i8>, _Tp>,
                    *mut __Cr___tree_node_c55ed<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
                >,
            >,
            bool,
        >::__Cr_new_T_185_7f1c3(__Cr___tree_16ad7::<
            __value_type<basic_string<i8>, _Tp>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, _Tp>, __Cr_less_755af<basic_string<i8>>>,
            allocator<pair<basic_string<i8>, _Tp>>,
        >::__Cr___emplace_unique_string_ref_T_1076_94543::<_Args1>(
            &raw mut (*this).__tree_, __args, __args_2
        ))
    }

    #[inline]
    pub unsafe fn __Cr_insert_T_1195_a394b(
        this: *mut Self,
        __p: *mut pair<basic_string<i8>, _Tp>,
    ) -> pair<
        __map_iterator<
            __tree_iterator<
                __value_type<basic_string<i8>, _Tp>,
                *mut __Cr___tree_node_c55ed<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
            >,
        >,
        bool,
    >
    where
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_c55ed<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
            __tree_node_destructor<
                allocator<__Cr___tree_node_c55ed<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>>,
            >,
        >: rt::Destroy,
    {
        pair::<
            __map_iterator<
                __tree_iterator<
                    __value_type<basic_string<i8>, _Tp>,
                    *mut __Cr___tree_node_c55ed<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
                >,
            >,
            bool,
        >::__Cr_new_T_185_7f1c3(__Cr___tree_16ad7::<
            __value_type<basic_string<i8>, _Tp>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, _Tp>, __Cr_less_755af<basic_string<i8>>>,
            allocator<pair<basic_string<i8>, _Tp>>,
        >::__Cr___emplace_unique_T_1076_c0d63(&raw mut (*this).__tree_, __p))
    }

    #[inline]
    pub unsafe fn __Cr_erase_T_91645(
        this: *mut Self,
        __p: __map_iterator<
            __tree_iterator<
                __value_type<basic_string<i8>, _Tp>,
                *mut __Cr___tree_node_c55ed<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
            >,
        >,
    ) -> __map_iterator<
        __tree_iterator<
            __value_type<basic_string<i8>, _Tp>,
            *mut __Cr___tree_node_c55ed<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
        >,
    > {
        __map_iterator::<
            __tree_iterator<
                __value_type<basic_string<i8>, _Tp>,
                *mut __Cr___tree_node_c55ed<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
            >,
        >::new_T(__Cr___tree_16ad7::<
            __value_type<basic_string<i8>, _Tp>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, _Tp>, __Cr_less_755af<basic_string<i8>>>,
            allocator<pair<basic_string<i8>, _Tp>>,
        >::__Cr_erase_T_1e73b(
            &raw mut (*this).__tree_,
            __tree_const_iterator::<
                __value_type<basic_string<i8>, _Tp>,
                *mut __Cr___tree_node_c55ed<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
            >::__Cr_new_T_f762f(__p.__i_),
        ))
    }

    #[inline]
    pub unsafe fn __Cr_clear_91e8d(this: *mut Self) {
        __Cr___tree_16ad7::<
            __value_type<basic_string<i8>, _Tp>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, _Tp>, __Cr_less_755af<basic_string<i8>>>,
            allocator<pair<basic_string<i8>, _Tp>>,
        >::__Cr_clear_575df(&raw mut (*this).__tree_);
    }

    #[inline]
    pub unsafe fn __Cr_find_string_ref_ad113(
        this: *mut Self,
        __k: *const basic_string<i8>,
    ) -> __map_iterator<
        __tree_iterator<
            __value_type<basic_string<i8>, _Tp>,
            *mut __Cr___tree_node_c55ed<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
        >,
    > {
        __map_iterator::<
            __tree_iterator<
                __value_type<basic_string<i8>, _Tp>,
                *mut __Cr___tree_node_c55ed<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
            >,
        >::new_T(__Cr___tree_16ad7::<
            __value_type<basic_string<i8>, _Tp>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, _Tp>, __Cr_less_755af<basic_string<i8>>>,
            allocator<pair<basic_string<i8>, _Tp>>,
        >::__Cr_find_string_ref_1259_de605(&raw mut (*this).__tree_, __k))
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __Cr_find_string_ref_4eedd(
        this: *mut Self,
        __k: *const basic_string<i8>,
    ) -> __map_iterator<
        __tree_iterator<
            __value_type<basic_string<i8>, _Tp>,
            *mut __Cr___tree_node_c55ed<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
        >,
    > {
        __map_iterator::<
            __tree_iterator<
                __value_type<basic_string<i8>, _Tp>,
                *mut __Cr___tree_node_c55ed<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
            >,
        >::new_T(__Cr___tree_16ad7::<
            __value_type<basic_string<i8>, _Tp>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, _Tp>, __Cr_less_755af<basic_string<i8>>>,
            allocator<pair<basic_string<i8>, _Tp>>,
        >::__Cr_find_string_ref_1259_797b9(&raw mut (*this).__tree_, __k))
    }

    #[inline]
    pub unsafe fn __Cr_find_string_ref_const_053df(
        this: *const Self,
        __k: *const basic_string<i8>,
    ) -> __map_const_iterator<
        __tree_const_iterator<
            __value_type<basic_string<i8>, _Tp>,
            *mut __Cr___tree_node_c55ed<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
        >,
    > {
        __map_const_iterator::<
            __tree_const_iterator<
                __value_type<basic_string<i8>, _Tp>,
                *mut __Cr___tree_node_c55ed<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
            >,
        >::__Cr_new_T_dfe2f(__Cr___tree_16ad7::<
            __value_type<basic_string<i8>, _Tp>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, _Tp>, __Cr_less_755af<basic_string<i8>>>,
            allocator<pair<basic_string<i8>, _Tp>>,
        >::__Cr_find_string_ref_const_1267_9534d(&raw const (*this).__tree_, __k))
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __Cr_find_string_ref_const_e7039(
        this: *const Self,
        __k: *const basic_string<i8>,
    ) -> __map_const_iterator<
        __tree_const_iterator<
            __value_type<basic_string<i8>, _Tp>,
            *mut __Cr___tree_node_c55ed<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
        >,
    > {
        __map_const_iterator::<
            __tree_const_iterator<
                __value_type<basic_string<i8>, _Tp>,
                *mut __Cr___tree_node_c55ed<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
            >,
        >::__Cr_new_T_dfe2f(__Cr___tree_16ad7::<
            __value_type<basic_string<i8>, _Tp>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, _Tp>, __Cr_less_755af<basic_string<i8>>>,
            allocator<pair<basic_string<i8>, _Tp>>,
        >::__Cr_find_string_ref_const_1267_dca1d(&raw const (*this).__tree_, __k))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn find_i8_ptr_ref(
        this: *mut Self,
        __k: *const *const i8,
    ) -> __map_iterator<
        __tree_iterator<
            __value_type<basic_string<i8>, _Tp>,
            *mut __Cr___tree_node_c55ed<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
        >,
    > {
        __map_iterator::<
            __tree_iterator<
                __value_type<basic_string<i8>, _Tp>,
                *mut __Cr___tree_node_c55ed<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
            >,
        >::new_T(__Cr___tree_16ad7::<
            __value_type<basic_string<i8>, _Tp>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, _Tp>, __Cr_less_755af<basic_string<i8>>>,
            allocator<pair<basic_string<i8>, _Tp>>,
        >::find_i8_ptr_ref(&raw mut (*this).__tree_, __k))
    }

    #[inline]
    pub unsafe fn find_i8_array_ref<const N: usize>(
        this: *mut Self,
        __k: *const [i8; N],
    ) -> __map_iterator<
        __tree_iterator<
            __value_type<basic_string<i8>, _Tp>,
            *mut __Cr___tree_node_c55ed<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
        >,
    > {
        __map_iterator::<
            __tree_iterator<
                __value_type<basic_string<i8>, _Tp>,
                *mut __Cr___tree_node_c55ed<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
            >,
        >::new_T(__Cr___tree_16ad7::<
            __value_type<basic_string<i8>, _Tp>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, _Tp>, __Cr_less_755af<basic_string<i8>>>,
            allocator<pair<basic_string<i8>, _Tp>>,
        >::find_i8_array_ref::<N>(&raw mut (*this).__tree_, __k))
    }

    pub unsafe fn __Cr_at_string_ref_const_b64b7(this: *const Self, __k: *const basic_string<i8>) -> *const _Tp {
        let mut parts = __Cr___tree_16ad7::<
            __value_type<basic_string<i8>, _Tp>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, _Tp>, __Cr_less_755af<basic_string<i8>>>,
            allocator<pair<basic_string<i8>, _Tp>>,
        >::__Cr___find_equal_string_ref_const_1437_7ce4f(&raw const (*this).__tree_, __k);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        if (*child).is_null() {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"map::at:  key not found".as_ptr());
        }
        &raw const (*__Cr___tree_node_c55ed::<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>::__get_value(__Cr___static_fancy_pointer_cast_T_245_164bf::<__tree_node_base_void_ptr, __Cr___tree_node_c55ed<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>>(*child))).second
    }
}

impl map_string_string {
    #[inline]
    pub unsafe fn __Cr_dtor_b6faa(this: *mut Self) { __tree_2d39::__Cr_dtor_569d5(&raw mut (*this).__tree_); }
}

impl<_Key: Copy, T: Copy, _Compare: Copy>
    __Cr_map_a2b55<
        _Key,
        __Cr_vector_a38e9<T, allocator<T>>,
        _Compare,
        allocator<pair<_Key, __Cr_vector_a38e9<T, allocator<T>>>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_dtor_9490b(this: *mut Self) {
        __Cr___tree_16ad7::<
            __value_type<_Key, __Cr_vector_a38e9<T, allocator<T>>>,
            __map_value_compare<_Key, pair<_Key, __Cr_vector_a38e9<T, allocator<T>>>, _Compare>,
            allocator<pair<_Key, __Cr_vector_a38e9<T, allocator<T>>>>,
        >::__Cr_dtor_309cd(&raw mut (*this).__tree_);
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy> __Cr_map_a2b55<usize, _Tp, __Cr_less_755af<usize>, ThreadIsolation_StlAllocator<pair<usize, _Tp>>> {
    #[inline]
    pub unsafe fn __Cr_dtor_2dc5f(this: *mut Self) {
        __Cr___tree_16ad7::<
            __value_type<usize, _Tp>,
            __map_value_compare<usize, pair<usize, _Tp>, __Cr_less_755af<usize>>,
            ThreadIsolation_StlAllocator<pair<usize, _Tp>>,
        >::__Cr_dtor_af71f(&raw mut (*this).__tree_);
    }

    #[inline]
    pub unsafe fn erase_T_T(
        this: *mut Self,
        __f: __map_const_iterator<
            __tree_const_iterator<
                __value_type<usize, _Tp>,
                *mut __Cr___tree_node_c55ed<__value_type<usize, _Tp>, pair<usize, _Tp>>,
            >,
        >,
        __l: __map_const_iterator<
            __tree_const_iterator<
                __value_type<usize, _Tp>,
                *mut __Cr___tree_node_c55ed<__value_type<usize, _Tp>, pair<usize, _Tp>>,
            >,
        >,
    ) -> __map_iterator<
        __tree_iterator<
            __value_type<usize, _Tp>,
            *mut __Cr___tree_node_c55ed<__value_type<usize, _Tp>, pair<usize, _Tp>>,
        >,
    > {
        __map_iterator::<
            __tree_iterator<
                __value_type<usize, _Tp>,
                *mut __Cr___tree_node_c55ed<__value_type<usize, _Tp>, pair<usize, _Tp>>,
            >,
        >::new_T(__Cr___tree_16ad7::<
            __value_type<usize, _Tp>,
            __map_value_compare<usize, pair<usize, _Tp>, __Cr_less_755af<usize>>,
            ThreadIsolation_StlAllocator<pair<usize, _Tp>>,
        >::__Cr_erase_T_T_26c4f(&raw mut (*this).__tree_, __f.__i_, __l.__i_))
    }
}

impl<_Key: Copy, _Tp: Copy, _Allocator: Copy> __Cr_map_a2b55<_Key, _Tp, __Cr_less_755af<_Key>, _Allocator> {
    #[inline]
    pub unsafe fn rbegin(
        this: *mut Self,
    ) -> reverse_iterator<
        __map_iterator<
            __tree_iterator<
                __value_type<_Key, _Tp>,
                *mut __Cr___tree_node_c55ed<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            >,
        >,
    > {
        reverse_iterator::<
            __map_iterator<
                __tree_iterator<
                    __value_type<_Key, _Tp>,
                    *mut __Cr___tree_node_c55ed<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
                >,
            >,
        >::new(Self::end::<__Cr___tree_node_c55ed<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>(this))
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __Cr___tree_16ad7::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, __Cr_less_755af<_Key>>,
            _Allocator,
        >::size(&raw const (*this).__tree_)
            == 0
    }

    #[inline]
    pub unsafe fn swap(this: *mut Self, __m: *mut Self) {
        __Cr___tree_16ad7::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, __Cr_less_755af<_Key>>,
            _Allocator,
        >::swap(&raw mut (*this).__tree_, &raw mut (*__m).__tree_);
    }
}

#[cfg(feature = "torque_base")]
impl JsonObject {
    #[inline]
    pub unsafe fn __Cr_at_i8_array_ref_const_1162_9aa85<const N: usize>(
        this: *const Self,
        __arg: *const [i8; N],
    ) -> *const JsonValue {
        let mut parts: pair<*mut __tree_end_node___tree_node_base_void_ptr_ptr, *mut *mut __tree_node_base_void_ptr> =
            __tree_5310::__Cr___find_equal_i8_array_ref_const_1437_08869::<N>(&raw const (*this).__tree_, __arg);
        let child: *mut *mut __tree_node_base_void_ptr = __Cr_get_T_610_df36d::<
            __tree_end_node___tree_node_base_void_ptr_ptr,
            *mut __tree_node_base_void_ptr,
        >(&raw mut parts);
        if (*child).is_null() {
            {
                __Cr___throw_out_of_range_i8_ptr_10fbe(c"map::at:  key not found".as_ptr());
                return rt::nothing();
            };
        }
        &raw const (*__Cr___tree_node_c55ed::<__value_type_string_JsonValue, pair_const_string_JsonValue>::__get_value(
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_string_JsonValue, pair_const_string_JsonValue>,
            >(*child),
        ))
        .second
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    __Cr_map_70abd<
        i32,
        *mut T,
        __Cr_less_755af<i32>,
        __Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_emplace_i32_ref_T_1185_53485(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *mut *mut T,
    ) -> pair<
        __map_iterator<
            __tree_iterator<
                __value_type<i32, *mut T>,
                *mut __Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>,
            >,
        >,
        bool,
    >
    where
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>,
            __tree_node_destructor<ZoneAllocator<__Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>>>,
        >: rt::Destroy,
    {
        pair::<
            __map_iterator<
                __tree_iterator<
                    __value_type<i32, *mut T>,
                    *mut __Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>,
                >,
            >,
            bool,
        >::__Cr_new_T_185_7f1c3(__Cr___tree_07227::<
            __value_type<i32, *mut T>,
            __map_value_compare<i32, pair<i32, *mut T>, __Cr_less_755af<i32>>,
            ZoneAllocator<pair<i32, *mut T>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>>,
        >::__Cr___emplace_unique_i32_ref_T_1076_71e2b(
            &raw mut (*this).__tree_, __args, __args_2
        ))
    }

    #[inline]
    pub unsafe fn __Cr_find_i32_ref_c8631(
        this: *mut Self,
        __k: *const i32,
    ) -> __map_iterator<
        __tree_iterator<
            __value_type<i32, *mut T>,
            *mut __Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>,
        >,
    > {
        __map_iterator::<
            __tree_iterator<
                __value_type<i32, *mut T>,
                *mut __Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>,
            >,
        >::new_T(__Cr___tree_07227::<
            __value_type<i32, *mut T>,
            __map_value_compare<i32, pair<i32, *mut T>, __Cr_less_755af<i32>>,
            ZoneAllocator<pair<i32, *mut T>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>>,
        >::__Cr_find_i32_ref_1259_bbb3d(&raw mut (*this).__tree_, __k))
    }

    pub unsafe fn __Cr_op_index_i32_ref_25859(this: *mut Self, __k: *const i32) -> *mut *mut T
    where
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>,
            __tree_node_destructor<ZoneAllocator<__Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>>>,
        >: rt::Destroy,
    {
        &raw mut (*__tree_iterator::<
            __value_type<i32, *mut T>,
            *mut __Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>,
        >::__Cr_op_arrow_const_e5f95(
            &__Cr___tree_07227::<
                __value_type<i32, *mut T>,
                __map_value_compare<i32, pair<i32, *mut T>, __Cr_less_755af<i32>>,
                ZoneAllocator<pair<i32, *mut T>>,
                ZoneAllocator<__Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>>,
            >::__emplace_unique_piecewise_construct_t_ref_tuple_i32_ref_ref_tup(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const i32>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

#[cfg(feature = "redline")]
impl<T: Copy>
    __Cr_map_a2b55<
        basic_string<i8>,
        SelectorRegistry_Entry<T>,
        __Cr_less_755af<basic_string<i8>>,
        allocator<pair<basic_string<i8>, SelectorRegistry_Entry<T>>>,
    >
{
    #[inline]
    pub unsafe fn emplace_string_ref_Entry_ref_1185(
        this: *mut Self,
        __args: *mut basic_string<i8>,
        __args_2: *mut SelectorRegistry_Entry<T>,
    ) -> pair<
        __map_iterator<
            __tree_iterator<
                __value_type<basic_string<i8>, SelectorRegistry_Entry<T>>,
                *mut __Cr___tree_node_c55ed<
                    __value_type<basic_string<i8>, SelectorRegistry_Entry<T>>,
                    pair<basic_string<i8>, SelectorRegistry_Entry<T>>,
                >,
            >,
        >,
        bool,
    >
    where
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_c55ed<
                __value_type<basic_string<i8>, SelectorRegistry_Entry<T>>,
                pair<basic_string<i8>, SelectorRegistry_Entry<T>>,
            >,
            __tree_node_destructor<
                allocator<
                    __Cr___tree_node_c55ed<
                        __value_type<basic_string<i8>, SelectorRegistry_Entry<T>>,
                        pair<basic_string<i8>, SelectorRegistry_Entry<T>>,
                    >,
                >,
            >,
        >: rt::Destroy,
    {
        pair::<
            __map_iterator<
                __tree_iterator<
                    __value_type<basic_string<i8>, SelectorRegistry_Entry<T>>,
                    *mut __Cr___tree_node_c55ed<
                        __value_type<basic_string<i8>, SelectorRegistry_Entry<T>>,
                        pair<basic_string<i8>, SelectorRegistry_Entry<T>>,
                    >,
                >,
            >,
            bool,
        >::__Cr_new_T_185_7f1c3(__Cr___tree_16ad7::<
            __value_type<basic_string<i8>, SelectorRegistry_Entry<T>>,
            __map_value_compare<
                basic_string<i8>,
                pair<basic_string<i8>, SelectorRegistry_Entry<T>>,
                __Cr_less_755af<basic_string<i8>>,
            >,
            allocator<pair<basic_string<i8>, SelectorRegistry_Entry<T>>>,
        >::__emplace_unique_string_ref_Entry_ref_1076(
            &raw mut (*this).__tree_, __args, __args_2
        ))
    }
}

impl<_Tp: Copy> __Cr_map_a2b55<u32, _Tp, __Cr_less_755af<u32>, allocator<pair<u32, _Tp>>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace(
        this: *mut Self,
        __args: *mut u32,
        __args_2: *mut _Tp,
    ) -> pair<
        __map_iterator<
            __tree_iterator<
                __value_type<u32, _Tp>,
                *mut __Cr___tree_node_51565<__value_type<u32, _Tp>, pair<u32, _Tp>>,
            >,
        >,
        bool,
    >
    where
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_51565<__value_type<u32, _Tp>, pair<u32, _Tp>>,
            __tree_node_destructor<allocator<__Cr___tree_node_51565<__value_type<u32, _Tp>, pair<u32, _Tp>>>>,
        >: rt::Destroy,
    {
        pair::<
            __map_iterator<
                __tree_iterator<
                    __value_type<u32, _Tp>,
                    *mut __Cr___tree_node_51565<__value_type<u32, _Tp>, pair<u32, _Tp>>,
                >,
            >,
            bool,
        >::__Cr_new_T_185_7f1c3(__Cr___tree_16ad7::<
            __value_type<u32, _Tp>,
            __map_value_compare<u32, pair<u32, _Tp>, __Cr_less_755af<u32>>,
            allocator<pair<u32, _Tp>>,
        >::__emplace_unique_u32_ref_T_1076(
            &raw mut (*this).__tree_, __args, __args_2
        ))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_insert_T_1195_73e39(
        this: *mut Self,
        __p: *mut pair<u32, _Tp>,
    ) -> pair<
        __map_iterator<
            __tree_iterator<
                __value_type<u32, _Tp>,
                *mut __Cr___tree_node_51565<__value_type<u32, _Tp>, pair<u32, _Tp>>,
            >,
        >,
        bool,
    >
    where
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_51565<__value_type<u32, _Tp>, pair<u32, _Tp>>,
            __tree_node_destructor<allocator<__Cr___tree_node_51565<__value_type<u32, _Tp>, pair<u32, _Tp>>>>,
        >: rt::Destroy,
    {
        pair::<
            __map_iterator<
                __tree_iterator<
                    __value_type<u32, _Tp>,
                    *mut __Cr___tree_node_51565<__value_type<u32, _Tp>, pair<u32, _Tp>>,
                >,
            >,
            bool,
        >::__Cr_new_T_185_7f1c3(__Cr___tree_16ad7::<
            __value_type<u32, _Tp>,
            __map_value_compare<u32, pair<u32, _Tp>, __Cr_less_755af<u32>>,
            allocator<pair<u32, _Tp>>,
        >::__Cr___emplace_unique_T_1076_c610b(&raw mut (*this).__tree_, __p))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_find_u32_ref_e78ad(
        this: *mut Self,
        __k: *const u32,
    ) -> __map_iterator<
        __tree_iterator<__value_type<u32, _Tp>, *mut __Cr___tree_node_c55ed<__value_type<u32, _Tp>, pair<u32, _Tp>>>,
    > {
        __map_iterator::<
            __tree_iterator<
                __value_type<u32, _Tp>,
                *mut __Cr___tree_node_c55ed<__value_type<u32, _Tp>, pair<u32, _Tp>>,
            >,
        >::new_T(__Cr___tree_16ad7::<
            __value_type<u32, _Tp>,
            __map_value_compare<u32, pair<u32, _Tp>, __Cr_less_755af<u32>>,
            allocator<pair<u32, _Tp>>,
        >::find_u32_ref_1259(&raw mut (*this).__tree_, __k))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_find_u32_ref_const_50df9(
        this: *const Self,
        __k: *const u32,
    ) -> __map_const_iterator<
        __tree_const_iterator<
            __value_type<u32, _Tp>,
            *mut __Cr___tree_node_51565<__value_type<u32, _Tp>, pair<u32, _Tp>>,
        >,
    > {
        __map_const_iterator::<
            __tree_const_iterator<
                __value_type<u32, _Tp>,
                *mut __Cr___tree_node_51565<__value_type<u32, _Tp>, pair<u32, _Tp>>,
            >,
        >::__Cr_new_T_dfe2f(__Cr___tree_16ad7::<
            __value_type<u32, _Tp>,
            __map_value_compare<u32, pair<u32, _Tp>, __Cr_less_755af<u32>>,
            allocator<pair<u32, _Tp>>,
        >::__Cr_find_u32_ref_const_1267_344c9(&raw const (*this).__tree_, __k))
    }
}

#[cfg(feature = "v8")]
impl map_usize_83d6 {
    #[inline]
    pub unsafe fn emplace_usize_ref<_Args0: Copy>(
        this: *mut Self,
        __args: *mut usize,
        __args_2: *mut *mut ThreadIsolation_JitPage,
    ) -> pair_84d4 {
        pair_84d4::__Cr_new_T_185_7f1c3(__tree_9fc5::__emplace_unique_usize_ref_JitPage_ptr_ref_1076::<_Args0>(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    __Cr_map_70abd<
        usize,
        *mut T,
        __Cr_less_755af<usize>,
        __Cr___tree_node_c55ed<__value_type<usize, *mut T>, pair<usize, *mut T>>,
    >
{
    #[inline]
    pub unsafe fn emplace_usize_ref(
        this: *mut Self,
        __args: *mut usize,
        __args_2: *mut *mut T,
    ) -> pair<
        __map_iterator<
            __tree_iterator<
                __value_type<usize, *mut T>,
                *mut __Cr___tree_node_c55ed<__value_type<usize, *mut T>, pair<usize, *mut T>>,
            >,
        >,
        bool,
    >
    where
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_c55ed<__value_type<usize, *mut T>, pair<usize, *mut T>>,
            __tree_node_destructor<
                ZoneAllocator<__Cr___tree_node_c55ed<__value_type<usize, *mut T>, pair<usize, *mut T>>>,
            >,
        >: rt::Destroy,
    {
        pair::<
            __map_iterator<
                __tree_iterator<
                    __value_type<usize, *mut T>,
                    *mut __Cr___tree_node_c55ed<__value_type<usize, *mut T>, pair<usize, *mut T>>,
                >,
            >,
            bool,
        >::__Cr_new_T_185_7f1c3(__Cr___tree_07227::<
            __value_type<usize, *mut T>,
            __map_value_compare<usize, pair<usize, *mut T>, __Cr_less_755af<usize>>,
            ZoneAllocator<pair<usize, *mut T>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<usize, *mut T>, pair<usize, *mut T>>>,
        >::__emplace_unique_usize_ref(
            &raw mut (*this).__tree_, __args, __args_2
        ))
    }

    #[inline]
    pub unsafe fn find_usize_ref(
        this: *mut Self,
        __k: *const usize,
    ) -> __map_iterator<
        __tree_iterator<
            __value_type<usize, *mut T>,
            *mut __Cr___tree_node_c55ed<__value_type<usize, *mut T>, pair<usize, *mut T>>,
        >,
    > {
        __map_iterator::<
            __tree_iterator<
                __value_type<usize, *mut T>,
                *mut __Cr___tree_node_c55ed<__value_type<usize, *mut T>, pair<usize, *mut T>>,
            >,
        >::new_T(__Cr___tree_07227::<
            __value_type<usize, *mut T>,
            __map_value_compare<usize, pair<usize, *mut T>, __Cr_less_755af<usize>>,
            ZoneAllocator<pair<usize, *mut T>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<usize, *mut T>, pair<usize, *mut T>>>,
        >::find_usize_ref(&raw mut (*this).__tree_, __k))
    }
}

#[cfg(feature = "v8")]
impl map_Vector_const_u32_40d0 {
    #[inline]
    pub unsafe fn emplace_Vector_u32_ref<T: Copy>(
        this: *mut Self,
        __args: *mut base_Vector_02473<u32>,
        __args_2: *mut *mut Tree,
    ) -> pair_dea0 {
        pair_dea0::__Cr_new_T_185_7f1c3(__tree_48ae::__emplace_unique_Vector_u32_ref::<T>(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    __Cr_map_a2b55<
        MachineRepresentation,
        __Cr_vector_a38e9<T, allocator<T>>,
        __Cr_less_755af<u8>,
        allocator<pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>>,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn emplace_MachineRepresentation_ref(
        this: *mut Self,
        __args: *mut MachineRepresentation,
        __args_2: *mut __Cr_vector_a38e9<T, allocator<T>>,
    ) -> pair<
        __map_iterator<
            __tree_iterator<
                __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
                *mut __Cr___tree_node_c55ed<
                    __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
                    pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
                >,
            >,
        >,
        bool,
    >
    where
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_c55ed<
                __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
                pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
            >,
            __tree_node_destructor<
                allocator<
                    __Cr___tree_node_c55ed<
                        __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
                        pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
                    >,
                >,
            >,
        >: rt::Destroy,
    {
        pair::<
            __map_iterator<
                __tree_iterator<
                    __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
                    *mut __Cr___tree_node_c55ed<
                        __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
                        pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
                    >,
                >,
            >,
            bool,
        >::__Cr_new_T_185_7f1c3(__Cr___tree_16ad7::<
            __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
            __map_value_compare<
                MachineRepresentation,
                pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_less_755af<u8>,
            >,
            allocator<pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>>,
        >::__emplace_unique_MachineRepresentation_ref(
            &raw mut (*this).__tree_, __args, __args_2
        ))
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_find_MachineRepresentation_ref_14cd7(
        this: *mut Self,
        __k: *const MachineRepresentation,
    ) -> __map_iterator<
        __tree_iterator<
            __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
            *mut __Cr___tree_node_c55ed<
                __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
                pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
            >,
        >,
    > {
        __map_iterator::<
            __tree_iterator<
                __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
                *mut __Cr___tree_node_c55ed<
                    __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
                    pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
                >,
            >,
        >::new_T(__Cr___tree_16ad7::<
            __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
            __map_value_compare<
                MachineRepresentation,
                pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_less_755af<u8>,
            >,
            allocator<pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>>,
        >::find_MachineRepresentation_ref(&raw mut (*this).__tree_, __k))
    }

    #[cfg(feature = "unittests")]
    pub unsafe fn op_index_MachineRepresentation_ref(
        this: *mut Self,
        __k: *const MachineRepresentation,
    ) -> *mut __Cr_vector_a38e9<T, allocator<T>>
    where
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_c55ed<
                __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
                pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
            >,
            __tree_node_destructor<
                allocator<
                    __Cr___tree_node_c55ed<
                        __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
                        pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
                    >,
                >,
            >,
        >: rt::Destroy,
    {
        &raw mut (*__tree_iterator::<
            __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
            *mut __Cr___tree_node_c55ed<
                __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
                pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
            >,
        >::__Cr_op_arrow_const_e5f95(
            &__Cr___tree_16ad7::<
                __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
                __map_value_compare<
                    MachineRepresentation,
                    pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
                    __Cr_less_755af<u8>,
                >,
                allocator<pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>>,
            >::__emplace_unique_piecewise_construct_t_ref_tuple_MachineRepresen(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const MachineRepresentation>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

#[cfg(feature = "v8")]
impl map_ZoneObject_ptr_ba08 {
    #[inline]
    pub unsafe fn __Cr_emplace_T_T_1185_818ff<T: Copy, U: Copy>(
        this: *mut Self,
        __args: *mut *mut T,
        __args_2: *mut *mut U,
    ) -> pair_5e38 {
        pair_5e38::__Cr_new_T_185_7f1c3(__tree_3773::__Cr___emplace_unique_T_T_1076_b5b25::<T, U>(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy>
    __Cr_map_70abd<
        MoveKey,
        _Tp,
        __Cr_less_755af<MoveKey>,
        __Cr___tree_node_c55ed<__value_type<MoveKey, _Tp>, pair<MoveKey, _Tp>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_emplace_T_1185_f36c1(
        this: *mut Self,
        __args: *mut pair<MoveKey, _Tp>,
    ) -> pair<
        __map_iterator<
            __tree_iterator<
                __value_type<MoveKey, _Tp>,
                *mut __Cr___tree_node_c55ed<__value_type<MoveKey, _Tp>, pair<MoveKey, _Tp>>,
            >,
        >,
        bool,
    >
    where
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_c55ed<__value_type<MoveKey, _Tp>, pair<MoveKey, _Tp>>,
            __tree_node_destructor<
                ZoneAllocator<__Cr___tree_node_c55ed<__value_type<MoveKey, _Tp>, pair<MoveKey, _Tp>>>,
            >,
        >: rt::Destroy,
    {
        pair::<
            __map_iterator<
                __tree_iterator<
                    __value_type<MoveKey, _Tp>,
                    *mut __Cr___tree_node_c55ed<__value_type<MoveKey, _Tp>, pair<MoveKey, _Tp>>,
                >,
            >,
            bool,
        >::__Cr_new_T_185_7f1c3(__Cr___tree_07227::<
            __value_type<MoveKey, _Tp>,
            __map_value_compare<MoveKey, pair<MoveKey, _Tp>, __Cr_less_755af<MoveKey>>,
            ZoneAllocator<pair<MoveKey, _Tp>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<MoveKey, _Tp>, pair<MoveKey, _Tp>>>,
        >::__Cr___emplace_unique_T_1076_614c1(&raw mut (*this).__tree_, __args))
    }

    #[inline]
    pub unsafe fn __Cr_insert_T_786c9(
        this: *mut Self,
        __v: *mut pair<MoveKey, _Tp>,
    ) -> pair<
        __map_iterator<
            __tree_iterator<
                __value_type<MoveKey, _Tp>,
                *mut __Cr___tree_node_c55ed<__value_type<MoveKey, _Tp>, pair<MoveKey, _Tp>>,
            >,
        >,
        bool,
    >
    where
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_c55ed<__value_type<MoveKey, _Tp>, pair<MoveKey, _Tp>>,
            __tree_node_destructor<
                ZoneAllocator<__Cr___tree_node_c55ed<__value_type<MoveKey, _Tp>, pair<MoveKey, _Tp>>>,
            >,
        >: rt::Destroy,
    {
        pair::<
            __map_iterator<
                __tree_iterator<
                    __value_type<MoveKey, _Tp>,
                    *mut __Cr___tree_node_c55ed<__value_type<MoveKey, _Tp>, pair<MoveKey, _Tp>>,
                >,
            >,
            bool,
        >::__Cr_new_T_185_7f1c3(__Cr___tree_07227::<
            __value_type<MoveKey, _Tp>,
            __map_value_compare<MoveKey, pair<MoveKey, _Tp>, __Cr_less_755af<MoveKey>>,
            ZoneAllocator<pair<MoveKey, _Tp>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<MoveKey, _Tp>, pair<MoveKey, _Tp>>>,
        >::__Cr___emplace_unique_T_1076_614c1(&raw mut (*this).__tree_, __v))
    }

    #[inline]
    pub unsafe fn find_MoveKey_ref(
        this: *mut Self,
        __k: *const MoveKey,
    ) -> __map_iterator<
        __tree_iterator<
            __value_type<MoveKey, _Tp>,
            *mut __Cr___tree_node_c55ed<__value_type<MoveKey, _Tp>, pair<MoveKey, _Tp>>,
        >,
    > {
        __map_iterator::<
            __tree_iterator<
                __value_type<MoveKey, _Tp>,
                *mut __Cr___tree_node_c55ed<__value_type<MoveKey, _Tp>, pair<MoveKey, _Tp>>,
            >,
        >::new_T(__Cr___tree_07227::<
            __value_type<MoveKey, _Tp>,
            __map_value_compare<MoveKey, pair<MoveKey, _Tp>, __Cr_less_755af<MoveKey>>,
            ZoneAllocator<pair<MoveKey, _Tp>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<MoveKey, _Tp>, pair<MoveKey, _Tp>>>,
        >::find_MoveKey_ref(&raw mut (*this).__tree_, __k))
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    __Cr_map_70abd<
        HeapObjectRef,
        *mut T,
        __Cr_less_755af<HeapObjectRef>,
        __Cr___tree_node_c55ed<__value_type<HeapObjectRef, *mut T>, pair<HeapObjectRef, *mut T>>,
    >
{
    #[inline]
    pub unsafe fn emplace_HeapObjectRef_ref(
        this: *mut Self,
        __args: *mut HeapObjectRef,
        __args_2: *mut *mut T,
    ) -> pair<
        __map_iterator<
            __tree_iterator<
                __value_type<HeapObjectRef, *mut T>,
                *mut __Cr___tree_node_c55ed<__value_type<HeapObjectRef, *mut T>, pair<HeapObjectRef, *mut T>>,
            >,
        >,
        bool,
    >
    where
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_c55ed<__value_type<HeapObjectRef, *mut T>, pair<HeapObjectRef, *mut T>>,
            __tree_node_destructor<
                ZoneAllocator<__Cr___tree_node_c55ed<__value_type<HeapObjectRef, *mut T>, pair<HeapObjectRef, *mut T>>>,
            >,
        >: rt::Destroy,
    {
        pair::<
            __map_iterator<
                __tree_iterator<
                    __value_type<HeapObjectRef, *mut T>,
                    *mut __Cr___tree_node_c55ed<__value_type<HeapObjectRef, *mut T>, pair<HeapObjectRef, *mut T>>,
                >,
            >,
            bool,
        >::__Cr_new_T_185_7f1c3(__Cr___tree_07227::<
            __value_type<HeapObjectRef, *mut T>,
            __map_value_compare<HeapObjectRef, pair<HeapObjectRef, *mut T>, __Cr_less_755af<HeapObjectRef>>,
            ZoneAllocator<pair<HeapObjectRef, *mut T>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<HeapObjectRef, *mut T>, pair<HeapObjectRef, *mut T>>>,
        >::__emplace_unique_HeapObjectRef_ref(
            &raw mut (*this).__tree_, __args, __args_2
        ))
    }

    #[inline]
    pub unsafe fn find_HeapObjectRef_ref(
        this: *mut Self,
        __k: *const HeapObjectRef,
    ) -> __map_iterator<
        __tree_iterator<
            __value_type<HeapObjectRef, *mut T>,
            *mut __Cr___tree_node_c55ed<__value_type<HeapObjectRef, *mut T>, pair<HeapObjectRef, *mut T>>,
        >,
    > {
        __map_iterator::<
            __tree_iterator<
                __value_type<HeapObjectRef, *mut T>,
                *mut __Cr___tree_node_c55ed<__value_type<HeapObjectRef, *mut T>, pair<HeapObjectRef, *mut T>>,
            >,
        >::new_T(__Cr___tree_07227::<
            __value_type<HeapObjectRef, *mut T>,
            __map_value_compare<HeapObjectRef, pair<HeapObjectRef, *mut T>, __Cr_less_755af<HeapObjectRef>>,
            ZoneAllocator<pair<HeapObjectRef, *mut T>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<HeapObjectRef, *mut T>, pair<HeapObjectRef, *mut T>>>,
        >::find_HeapObjectRef_ref(&raw mut (*this).__tree_, __k))
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, _Tp: Copy>
    __Cr_map_70abd<
        *mut T,
        _Tp,
        __Cr_less_755af<*mut T>,
        __Cr___tree_node_c55ed<__value_type<*mut T, _Tp>, pair<*mut T, _Tp>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_emplace_T_T_1185_2289f<U: Copy, _Args1: Copy>(
        this: *mut Self,
        __args: *mut *mut T,
        __args_2: *mut _Tp,
    ) -> pair<
        __map_iterator<
            __tree_iterator<
                __value_type<*mut T, _Tp>,
                *mut __Cr___tree_node_c55ed<__value_type<*mut T, _Tp>, pair<*mut T, _Tp>>,
            >,
        >,
        bool,
    >
    where
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_c55ed<__value_type<*mut T, _Tp>, pair<*mut T, _Tp>>,
            __tree_node_destructor<ZoneAllocator<__Cr___tree_node_c55ed<__value_type<*mut T, _Tp>, pair<*mut T, _Tp>>>>,
        >: rt::Destroy,
    {
        pair::<
            __map_iterator<
                __tree_iterator<
                    __value_type<*mut T, _Tp>,
                    *mut __Cr___tree_node_c55ed<__value_type<*mut T, _Tp>, pair<*mut T, _Tp>>,
                >,
            >,
            bool,
        >::__Cr_new_T_185_7f1c3(__Cr___tree_07227::<
            __value_type<*mut T, _Tp>,
            __map_value_compare<*mut T, pair<*mut T, _Tp>, __Cr_less_755af<*mut T>>,
            ZoneAllocator<pair<*mut T, _Tp>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<*mut T, _Tp>, pair<*mut T, _Tp>>>,
        >::__Cr___emplace_unique_T_T_1076_c0ab1::<U, _Args1>(
            &raw mut (*this).__tree_, __args, __args_2
        ))
    }

    #[inline]
    pub unsafe fn __Cr_insert_T_1195_bf813(
        this: *mut Self,
        __p: *mut pair<*mut T, _Tp>,
    ) -> pair<
        __map_iterator<
            __tree_iterator<
                __value_type<*mut T, _Tp>,
                *mut __Cr___tree_node_c55ed<__value_type<*mut T, _Tp>, pair<*mut T, _Tp>>,
            >,
        >,
        bool,
    >
    where
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_c55ed<__value_type<*mut T, _Tp>, pair<*mut T, _Tp>>,
            __tree_node_destructor<ZoneAllocator<__Cr___tree_node_c55ed<__value_type<*mut T, _Tp>, pair<*mut T, _Tp>>>>,
        >: rt::Destroy,
    {
        pair::<
            __map_iterator<
                __tree_iterator<
                    __value_type<*mut T, _Tp>,
                    *mut __Cr___tree_node_c55ed<__value_type<*mut T, _Tp>, pair<*mut T, _Tp>>,
                >,
            >,
            bool,
        >::__Cr_new_T_185_7f1c3(__Cr___tree_07227::<
            __value_type<*mut T, _Tp>,
            __map_value_compare<*mut T, pair<*mut T, _Tp>, __Cr_less_755af<*mut T>>,
            ZoneAllocator<pair<*mut T, _Tp>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<*mut T, _Tp>, pair<*mut T, _Tp>>>,
        >::__Cr___emplace_unique_T_1076_daa8d(&raw mut (*this).__tree_, __p))
    }

    #[inline]
    pub unsafe fn __Cr_insert_T_4f065(
        this: *mut Self,
        __v: *mut pair<*mut T, _Tp>,
    ) -> pair<
        __map_iterator<
            __tree_iterator<
                __value_type<*mut T, _Tp>,
                *mut __Cr___tree_node_c55ed<__value_type<*mut T, _Tp>, pair<*mut T, _Tp>>,
            >,
        >,
        bool,
    >
    where
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_c55ed<__value_type<*mut T, _Tp>, pair<*mut T, _Tp>>,
            __tree_node_destructor<ZoneAllocator<__Cr___tree_node_c55ed<__value_type<*mut T, _Tp>, pair<*mut T, _Tp>>>>,
        >: rt::Destroy,
    {
        pair::<
            __map_iterator<
                __tree_iterator<
                    __value_type<*mut T, _Tp>,
                    *mut __Cr___tree_node_c55ed<__value_type<*mut T, _Tp>, pair<*mut T, _Tp>>,
                >,
            >,
            bool,
        >::__Cr_new_T_185_7f1c3(__Cr___tree_07227::<
            __value_type<*mut T, _Tp>,
            __map_value_compare<*mut T, pair<*mut T, _Tp>, __Cr_less_755af<*mut T>>,
            ZoneAllocator<pair<*mut T, _Tp>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<*mut T, _Tp>, pair<*mut T, _Tp>>>,
        >::__Cr___emplace_unique_T_1076_09751::<pair<*mut T, _Tp>>(
            &raw mut (*this).__tree_, __v
        ))
    }

    #[inline]
    pub unsafe fn find(
        this: *mut Self,
        __k: *const *mut T,
    ) -> __map_iterator<
        __tree_iterator<
            __value_type<*mut T, _Tp>,
            *mut __Cr___tree_node_c55ed<__value_type<*mut T, _Tp>, pair<*mut T, _Tp>>,
        >,
    > {
        __map_iterator::<
            __tree_iterator<
                __value_type<*mut T, _Tp>,
                *mut __Cr___tree_node_c55ed<__value_type<*mut T, _Tp>, pair<*mut T, _Tp>>,
            >,
        >::new_T(__Cr___tree_07227::<
            __value_type<*mut T, _Tp>,
            __map_value_compare<*mut T, pair<*mut T, _Tp>, __Cr_less_755af<*mut T>>,
            ZoneAllocator<pair<*mut T, _Tp>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<*mut T, _Tp>, pair<*mut T, _Tp>>>,
        >::find(&raw mut (*this).__tree_, __k))
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy>
    __Cr_map_70abd<
        *mut Node,
        _Tp,
        __Cr_less_755af<*mut Node>,
        __Cr___tree_node_c55ed<__value_type<*mut Node, _Tp>, pair<*mut Node, _Tp>>,
    >
{
    #[inline]
    pub unsafe fn emplace_Node_ptr_ref(
        this: *mut Self,
        __args: *const *mut Node,
        __args_2: *const _Tp,
    ) -> pair<
        __map_iterator<
            __tree_iterator<
                __value_type<*mut Node, _Tp>,
                *mut __Cr___tree_node_c55ed<__value_type<*mut Node, _Tp>, pair<*mut Node, _Tp>>,
            >,
        >,
        bool,
    >
    where
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_c55ed<__value_type<*mut Node, _Tp>, pair<*mut Node, _Tp>>,
            __tree_node_destructor<
                ZoneAllocator<__Cr___tree_node_c55ed<__value_type<*mut Node, _Tp>, pair<*mut Node, _Tp>>>,
            >,
        >: rt::Destroy,
    {
        pair::<
            __map_iterator<
                __tree_iterator<
                    __value_type<*mut Node, _Tp>,
                    *mut __Cr___tree_node_c55ed<__value_type<*mut Node, _Tp>, pair<*mut Node, _Tp>>,
                >,
            >,
            bool,
        >::__Cr_new_T_185_7f1c3(__Cr___tree_07227::<
            __value_type<*mut Node, _Tp>,
            __map_value_compare<*mut Node, pair<*mut Node, _Tp>, __Cr_less_755af<*mut Node>>,
            ZoneAllocator<pair<*mut Node, _Tp>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<*mut Node, _Tp>, pair<*mut Node, _Tp>>>,
        >::__emplace_unique_Node_ptr_ref(
            &raw mut (*this).__tree_, __args, __args_2
        ))
    }

    #[inline]
    pub unsafe fn erase_Node_ptr_ref(this: *mut Self, __k: *const *mut Node) -> usize {
        __Cr___tree_07227::<
            __value_type<*mut Node, _Tp>,
            __map_value_compare<*mut Node, pair<*mut Node, _Tp>, __Cr_less_755af<*mut Node>>,
            ZoneAllocator<pair<*mut Node, _Tp>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<*mut Node, _Tp>, pair<*mut Node, _Tp>>>,
        >::__erase_unique_Node_ptr_ref(&raw mut (*this).__tree_, __k)
    }

    #[inline]
    pub unsafe fn find_Node_ptr_ref(
        this: *const Self,
        __k: *const *mut Node,
    ) -> __map_const_iterator<
        __tree_const_iterator<
            __value_type<*mut Node, _Tp>,
            *mut __Cr___tree_node_c55ed<__value_type<*mut Node, _Tp>, pair<*mut Node, _Tp>>,
        >,
    > {
        __map_const_iterator::<
            __tree_const_iterator<
                __value_type<*mut Node, _Tp>,
                *mut __Cr___tree_node_c55ed<__value_type<*mut Node, _Tp>, pair<*mut Node, _Tp>>,
            >,
        >::__Cr_new_T_dfe2f(__Cr___tree_07227::<
            __value_type<*mut Node, _Tp>,
            __map_value_compare<*mut Node, pair<*mut Node, _Tp>, __Cr_less_755af<*mut Node>>,
            ZoneAllocator<pair<*mut Node, _Tp>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<*mut Node, _Tp>, pair<*mut Node, _Tp>>>,
        >::find_Node_ptr_ref(&raw const (*this).__tree_, __k))
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy>
    __Cr_map_70abd<
        *mut TopLevelLiveRange,
        _Tp,
        __Cr_less_755af<*mut TopLevelLiveRange>,
        __Cr___tree_node_c55ed<__value_type<*mut TopLevelLiveRange, _Tp>, pair<*mut TopLevelLiveRange, _Tp>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_emplace_T_1185_2e45b(
        this: *mut Self,
        __args: *mut pair<*mut TopLevelLiveRange, _Tp>,
    ) -> pair<
        __map_iterator<
            __tree_iterator<
                __value_type<*mut TopLevelLiveRange, _Tp>,
                *mut __Cr___tree_node_c55ed<
                    __value_type<*mut TopLevelLiveRange, _Tp>,
                    pair<*mut TopLevelLiveRange, _Tp>,
                >,
            >,
        >,
        bool,
    >
    where
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_c55ed<__value_type<*mut TopLevelLiveRange, _Tp>, pair<*mut TopLevelLiveRange, _Tp>>,
            __tree_node_destructor<
                ZoneAllocator<
                    __Cr___tree_node_c55ed<
                        __value_type<*mut TopLevelLiveRange, _Tp>,
                        pair<*mut TopLevelLiveRange, _Tp>,
                    >,
                >,
            >,
        >: rt::Destroy,
    {
        pair::<
            __map_iterator<
                __tree_iterator<
                    __value_type<*mut TopLevelLiveRange, _Tp>,
                    *mut __Cr___tree_node_c55ed<
                        __value_type<*mut TopLevelLiveRange, _Tp>,
                        pair<*mut TopLevelLiveRange, _Tp>,
                    >,
                >,
            >,
            bool,
        >::__Cr_new_T_185_7f1c3(__Cr___tree_07227::<
            __value_type<*mut TopLevelLiveRange, _Tp>,
            __map_value_compare<
                *mut TopLevelLiveRange,
                pair<*mut TopLevelLiveRange, _Tp>,
                __Cr_less_755af<*mut TopLevelLiveRange>,
            >,
            ZoneAllocator<pair<*mut TopLevelLiveRange, _Tp>>,
            ZoneAllocator<
                __Cr___tree_node_c55ed<__value_type<*mut TopLevelLiveRange, _Tp>, pair<*mut TopLevelLiveRange, _Tp>>,
            >,
        >::__Cr___emplace_unique_T_1076_09751::<pair<*mut TopLevelLiveRange, _Tp>>(
            &raw mut (*this).__tree_, __args
        ))
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy>
    __Cr_map_70abd<
        InstructionOperand,
        _Tp,
        OperandAsKeyLess,
        __Cr___tree_node_c55ed<__value_type<InstructionOperand, _Tp>, pair<InstructionOperand, _Tp>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_insert_T_1195_81057(
        this: *mut Self,
        __p: *mut pair<InstructionOperand, _Tp>,
    ) -> pair<
        __map_iterator<
            __tree_iterator<
                __value_type<InstructionOperand, _Tp>,
                *mut __Cr___tree_node_c55ed<__value_type<InstructionOperand, _Tp>, pair<InstructionOperand, _Tp>>,
            >,
        >,
        bool,
    >
    where
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_c55ed<__value_type<InstructionOperand, _Tp>, pair<InstructionOperand, _Tp>>,
            __tree_node_destructor<
                ZoneAllocator<
                    __Cr___tree_node_c55ed<__value_type<InstructionOperand, _Tp>, pair<InstructionOperand, _Tp>>,
                >,
            >,
        >: rt::Destroy,
    {
        pair::<
            __map_iterator<
                __tree_iterator<
                    __value_type<InstructionOperand, _Tp>,
                    *mut __Cr___tree_node_c55ed<__value_type<InstructionOperand, _Tp>, pair<InstructionOperand, _Tp>>,
                >,
            >,
            bool,
        >::__Cr_new_T_185_7f1c3(__Cr___tree_07227::<
            __value_type<InstructionOperand, _Tp>,
            __map_value_compare<InstructionOperand, pair<InstructionOperand, _Tp>, OperandAsKeyLess>,
            ZoneAllocator<pair<InstructionOperand, _Tp>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<InstructionOperand, _Tp>, pair<InstructionOperand, _Tp>>>,
        >::__Cr___emplace_unique_T_1076_67129(&raw mut (*this).__tree_, __p))
    }

    #[inline]
    pub unsafe fn find_InstructionOperand_ref(
        this: *mut Self,
        __k: *const InstructionOperand,
    ) -> __map_iterator<
        __tree_iterator<
            __value_type<InstructionOperand, _Tp>,
            *mut __Cr___tree_node_c55ed<__value_type<InstructionOperand, _Tp>, pair<InstructionOperand, _Tp>>,
        >,
    > {
        __map_iterator::<
            __tree_iterator<
                __value_type<InstructionOperand, _Tp>,
                *mut __Cr___tree_node_c55ed<__value_type<InstructionOperand, _Tp>, pair<InstructionOperand, _Tp>>,
            >,
        >::new_T(__Cr___tree_07227::<
            __value_type<InstructionOperand, _Tp>,
            __map_value_compare<InstructionOperand, pair<InstructionOperand, _Tp>, OperandAsKeyLess>,
            ZoneAllocator<pair<InstructionOperand, _Tp>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<InstructionOperand, _Tp>, pair<InstructionOperand, _Tp>>>,
        >::find_InstructionOperand_ref(&raw mut (*this).__tree_, __k))
    }
}

#[cfg(feature = "v8")]
impl map_b801 {
    #[inline]
    pub unsafe fn __Cr_insert_T_1195_76947<T: Copy>(
        this: *mut Self,
        __p: *mut pair<InstructionOperand, *mut T>,
    ) -> pair_ffea {
        pair_ffea::__Cr_new_T_185_7f1c3(__tree_22e9::__Cr___emplace_unique_T_1076_72f2b::<T>(
            &raw mut (*this).__tree_,
            __p,
        ))
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    __Cr_map_a2b55<
        *mut T,
        FutexWaitList_HeadAndTail,
        __Cr_less_755af<*mut T>,
        allocator<pair<*mut T, FutexWaitList_HeadAndTail>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_insert_T_128cf(
        this: *mut Self,
        __v: *const pair<*mut T, FutexWaitList_HeadAndTail>,
    ) -> pair<
        __map_iterator<
            __tree_iterator<
                __value_type<*mut T, FutexWaitList_HeadAndTail>,
                *mut __Cr___tree_node_c55ed<
                    __value_type<*mut T, FutexWaitList_HeadAndTail>,
                    pair<*mut T, FutexWaitList_HeadAndTail>,
                >,
            >,
        >,
        bool,
    >
    where
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_c55ed<
                __value_type<*mut T, FutexWaitList_HeadAndTail>,
                pair<*mut T, FutexWaitList_HeadAndTail>,
            >,
            __tree_node_destructor<
                allocator<
                    __Cr___tree_node_c55ed<
                        __value_type<*mut T, FutexWaitList_HeadAndTail>,
                        pair<*mut T, FutexWaitList_HeadAndTail>,
                    >,
                >,
            >,
        >: rt::Destroy,
    {
        pair::<
            __map_iterator<
                __tree_iterator<
                    __value_type<*mut T, FutexWaitList_HeadAndTail>,
                    *mut __Cr___tree_node_c55ed<
                        __value_type<*mut T, FutexWaitList_HeadAndTail>,
                        pair<*mut T, FutexWaitList_HeadAndTail>,
                    >,
                >,
            >,
            bool,
        >::__Cr_new_T_185_7f1c3(__Cr___tree_16ad7::<
            __value_type<*mut T, FutexWaitList_HeadAndTail>,
            __map_value_compare<*mut T, pair<*mut T, FutexWaitList_HeadAndTail>, __Cr_less_755af<*mut T>>,
            allocator<pair<*mut T, FutexWaitList_HeadAndTail>>,
        >::__Cr___emplace_unique_T_1076_76829(&raw mut (*this).__tree_, __v))
    }

    #[inline]
    pub unsafe fn __Cr_insert_T_c66e3(
        this: *mut Self,
        __v: *mut pair<*mut T, FutexWaitList_HeadAndTail>,
    ) -> pair<
        __map_iterator<
            __tree_iterator<
                __value_type<*mut T, FutexWaitList_HeadAndTail>,
                *mut __Cr___tree_node_c55ed<
                    __value_type<*mut T, FutexWaitList_HeadAndTail>,
                    pair<*mut T, FutexWaitList_HeadAndTail>,
                >,
            >,
        >,
        bool,
    >
    where
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_c55ed<
                __value_type<*mut T, FutexWaitList_HeadAndTail>,
                pair<*mut T, FutexWaitList_HeadAndTail>,
            >,
            __tree_node_destructor<
                allocator<
                    __Cr___tree_node_c55ed<
                        __value_type<*mut T, FutexWaitList_HeadAndTail>,
                        pair<*mut T, FutexWaitList_HeadAndTail>,
                    >,
                >,
            >,
        >: rt::Destroy,
    {
        pair::<
            __map_iterator<
                __tree_iterator<
                    __value_type<*mut T, FutexWaitList_HeadAndTail>,
                    *mut __Cr___tree_node_c55ed<
                        __value_type<*mut T, FutexWaitList_HeadAndTail>,
                        pair<*mut T, FutexWaitList_HeadAndTail>,
                    >,
                >,
            >,
            bool,
        >::__Cr_new_T_185_7f1c3(__Cr___tree_16ad7::<
            __value_type<*mut T, FutexWaitList_HeadAndTail>,
            __map_value_compare<*mut T, pair<*mut T, FutexWaitList_HeadAndTail>, __Cr_less_755af<*mut T>>,
            allocator<pair<*mut T, FutexWaitList_HeadAndTail>>,
        >::__Cr___emplace_unique_T_1076_0d955(&raw mut (*this).__tree_, __v))
    }
}

impl<T: Copy> __Cr_map_a2b55<i32, *mut T, __Cr_less_755af<i32>, allocator<pair<i32, *mut T>>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_insert_T_c123b(
        this: *mut Self,
        __v: *mut pair<i32, *mut T>,
    ) -> pair<
        __map_iterator<
            __tree_iterator<
                __value_type<i32, *mut T>,
                *mut __Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>,
            >,
        >,
        bool,
    >
    where
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>,
            __tree_node_destructor<allocator<__Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>>>,
        >: rt::Destroy,
    {
        pair::<
            __map_iterator<
                __tree_iterator<
                    __value_type<i32, *mut T>,
                    *mut __Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>,
                >,
            >,
            bool,
        >::__Cr_new_T_185_7f1c3(__Cr___tree_16ad7::<
            __value_type<i32, *mut T>,
            __map_value_compare<i32, pair<i32, *mut T>, __Cr_less_755af<i32>>,
            allocator<pair<i32, *mut T>>,
        >::__Cr___emplace_unique_T_1076_4f54b(&raw mut (*this).__tree_, __v))
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __Cr_op_index_i32_ref_77987(this: *mut Self, __k: *const i32) -> *mut *mut T
    where
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>,
            __tree_node_destructor<allocator<__Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>>>,
        >: rt::Destroy,
    {
        &raw mut (*__tree_iterator::<
            __value_type<i32, *mut T>,
            *mut __Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>,
        >::__Cr_op_arrow_const_e5f95(
            &__Cr___tree_16ad7::<
                __value_type<i32, *mut T>,
                __map_value_compare<i32, pair<i32, *mut T>, __Cr_less_755af<i32>>,
                allocator<pair<i32, *mut T>>,
            >::__emplace_unique_piecewise_construct_t_ref_tuple_i32_ref_ref_tup(
                &raw mut (*this).__tree_,
                piecewise_construct,
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const i32>(__k),
                forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl<T: Copy>
    __Cr_map_a2b55<
        basic_string<i8>,
        __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
        __Cr_less_755af<basic_string<i8>>,
        allocator<pair<basic_string<i8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
    >
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_insert_T_bd097(
        this: *mut Self,
        __v: *mut pair<basic_string<i8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
    ) -> pair<
        __map_iterator<
            __tree_iterator<
                __value_type<basic_string<i8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                *mut __Cr___tree_node_c55ed<
                    __value_type<basic_string<i8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                    pair<basic_string<i8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                >,
            >,
        >,
        bool,
    >
    where
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_c55ed<
                __value_type<basic_string<i8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                pair<basic_string<i8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            >,
            __tree_node_destructor<
                allocator<
                    __Cr___tree_node_c55ed<
                        __value_type<basic_string<i8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                        pair<basic_string<i8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                    >,
                >,
            >,
        >: rt::Destroy,
    {
        pair::<
            __map_iterator<
                __tree_iterator<
                    __value_type<basic_string<i8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                    *mut __Cr___tree_node_c55ed<
                        __value_type<basic_string<i8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                        pair<basic_string<i8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                    >,
                >,
            >,
            bool,
        >::__Cr_new_T_185_7f1c3(__Cr___tree_16ad7::<
            __value_type<basic_string<i8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __map_value_compare<
                basic_string<i8>,
                pair<basic_string<i8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                __Cr_less_755af<basic_string<i8>>,
            >,
            allocator<pair<basic_string<i8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
        >::__Cr___emplace_unique_T_1076_b2605(&raw mut (*this).__tree_, __v))
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __Cr_op_index_string_ref_26663(
        this: *mut Self,
        __k: *const basic_string<i8>,
    ) -> *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>
    where
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_c55ed<
                __value_type<basic_string<i8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                pair<basic_string<i8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            >,
            __tree_node_destructor<
                allocator<
                    __Cr___tree_node_c55ed<
                        __value_type<basic_string<i8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                        pair<basic_string<i8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                    >,
                >,
            >,
        >: rt::Destroy,
    {
        &raw mut (*__tree_iterator::<
            __value_type<basic_string<i8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            *mut __Cr___tree_node_c55ed<
                __value_type<basic_string<i8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                pair<basic_string<i8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            >,
        >::__Cr_op_arrow_const_e5f95(
            &__Cr___tree_16ad7::<
                __value_type<basic_string<i8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                __map_value_compare<
                    basic_string<i8>,
                    pair<basic_string<i8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                    __Cr_less_755af<basic_string<i8>>,
                >,
                allocator<pair<basic_string<i8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
            >::__Cr___emplace_unique_piecewise_construct_t_ref_tuple_string_ref_ref__0eb49(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const basic_string<i8>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }

    #[cfg(feature = "unittests")]
    pub unsafe fn __Cr_op_index_string_ref_ac09b(
        this: *mut Self,
        __k: *mut basic_string<i8>,
    ) -> *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>
    where
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_c55ed<
                __value_type<basic_string<i8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                pair<basic_string<i8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            >,
            __tree_node_destructor<
                allocator<
                    __Cr___tree_node_c55ed<
                        __value_type<basic_string<i8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                        pair<basic_string<i8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                    >,
                >,
            >,
        >: rt::Destroy,
    {
        &raw mut (*__tree_iterator::<
            __value_type<basic_string<i8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            *mut __Cr___tree_node_c55ed<
                __value_type<basic_string<i8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                pair<basic_string<i8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            >,
        >::__Cr_op_arrow_const_e5f95(
            &__Cr___tree_16ad7::<
                __value_type<basic_string<i8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                __map_value_compare<
                    basic_string<i8>,
                    pair<basic_string<i8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                    __Cr_less_755af<basic_string<i8>>,
                >,
                allocator<pair<basic_string<i8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
            >::__Cr___emplace_unique_piecewise_construct_t_ref_tuple_string_ref_ref__dafdf(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_70407::<*mut basic_string<i8>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, const N: i32>
    __Cr_map_70abd<
        *mut Capture,
        *mut ZoneList<i32>,
        ParserImpl_CaptureNameLess<T, N>,
        __Cr___tree_node_c55ed<__value_type_Capture_ptr_ZoneList_i32_ptr, pair_6a94>,
    >
{
    #[inline]
    pub unsafe fn try_emplace_Capture_ptr_ref(
        this: *mut Self,
        __k: *const *mut Capture,
        __args: *mut *mut ZoneList<i32>,
    ) -> pair_1f5e {
        pair_1f5e::__Cr_new_T_185_7f1c3(__Cr___tree_07227::<
            __value_type_Capture_ptr_ZoneList_i32_ptr,
            __map_value_compare<*mut Capture, pair_6a94, ParserImpl_CaptureNameLess<T, N>>,
            ZoneAllocator<pair_6a94>,
            ZoneAllocator_2b9a,
        >::__emplace_unique_piecewise_construct_t_ref_tuple_Capture_ptr_ref(
            &raw mut (*this).__tree_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const *mut Capture>(__k),
            &mut __Cr_forward_as_tuple_T_1154_70407::<*mut *mut ZoneList<i32>>(__args),
        ))
    }

    #[inline]
    pub unsafe fn find_Capture_ptr_ref(
        this: *mut Self,
        __k: *const *mut Capture,
    ) -> __map_iterator<__tree_iterator_42b5> {
        __map_iterator::<__tree_iterator_42b5>::new_T(__Cr___tree_07227::<
            __value_type_Capture_ptr_ZoneList_i32_ptr,
            __map_value_compare<*mut Capture, pair_6a94, ParserImpl_CaptureNameLess<T, N>>,
            ZoneAllocator<pair_6a94>,
            ZoneAllocator_2b9a,
        >::find_Capture_ptr_ref(&raw mut (*this).__tree_, __k))
    }
}

impl<T: Copy, _Tp: Copy> __Cr_map_a2b55<*mut T, _Tp, __Cr_less_755af<*mut T>, allocator<pair<*mut T, _Tp>>> {
    #[inline]
    pub unsafe fn __Cr_find_T_395df(
        this: *mut Self,
        __k: *const *mut T,
    ) -> __map_iterator<
        __tree_iterator<
            __value_type<*mut T, _Tp>,
            *mut __Cr___tree_node_c55ed<__value_type<*mut T, _Tp>, pair<*mut T, _Tp>>,
        >,
    > {
        __map_iterator::<
            __tree_iterator<
                __value_type<*mut T, _Tp>,
                *mut __Cr___tree_node_c55ed<__value_type<*mut T, _Tp>, pair<*mut T, _Tp>>,
            >,
        >::new_T(__Cr___tree_16ad7::<
            __value_type<*mut T, _Tp>,
            __map_value_compare<*mut T, pair<*mut T, _Tp>, __Cr_less_755af<*mut T>>,
            allocator<pair<*mut T, _Tp>>,
        >::__Cr_find_T_1259_0b759(&raw mut (*this).__tree_, __k))
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy>
    __Cr_map_70abd<
        *const AstRawString,
        _Tp,
        SourceTextModuleDescriptor_AstRawStringComparer,
        __Cr___tree_node_c55ed<__value_type<*const AstRawString, _Tp>, pair<*const AstRawString, _Tp>>,
    >
{
    #[inline]
    pub unsafe fn find_AstRawString_ptr_ref(
        this: *mut Self,
        __k: *const *const AstRawString,
    ) -> __map_iterator<
        __tree_iterator<
            __value_type<*const AstRawString, _Tp>,
            *mut __Cr___tree_node_c55ed<__value_type<*const AstRawString, _Tp>, pair<*const AstRawString, _Tp>>,
        >,
    > {
        __map_iterator::<
            __tree_iterator<
                __value_type<*const AstRawString, _Tp>,
                *mut __Cr___tree_node_c55ed<__value_type<*const AstRawString, _Tp>, pair<*const AstRawString, _Tp>>,
            >,
        >::new_T(__Cr___tree_07227::<
            __value_type<*const AstRawString, _Tp>,
            __map_value_compare<
                *const AstRawString,
                pair<*const AstRawString, _Tp>,
                SourceTextModuleDescriptor_AstRawStringComparer,
            >,
            ZoneAllocator<pair<*const AstRawString, _Tp>>,
            ZoneAllocator<
                __Cr___tree_node_c55ed<__value_type<*const AstRawString, _Tp>, pair<*const AstRawString, _Tp>>,
            >,
        >::find_AstRawString_ptr_ref(&raw mut (*this).__tree_, __k))
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy>
    __Cr_map_70abd<i32, _Tp, __Cr_less_755af<i32>, __Cr___tree_node_c55ed<__value_type<i32, _Tp>, pair<i32, _Tp>>>
{
    #[inline]
    pub unsafe fn __Cr_find_i32_ref_a1073(
        this: *mut Self,
        __k: *const i32,
    ) -> __map_iterator<
        __tree_iterator<__value_type<i32, _Tp>, *mut __Cr___tree_node_c55ed<__value_type<i32, _Tp>, pair<i32, _Tp>>>,
    > {
        __map_iterator::<
            __tree_iterator<
                __value_type<i32, _Tp>,
                *mut __Cr___tree_node_c55ed<__value_type<i32, _Tp>, pair<i32, _Tp>>,
            >,
        >::new_T(__Cr___tree_07227::<
            __value_type<i32, _Tp>,
            __map_value_compare<i32, pair<i32, _Tp>, __Cr_less_755af<i32>>,
            ZoneAllocator<pair<i32, _Tp>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<i32, _Tp>, pair<i32, _Tp>>>,
        >::__Cr_find_i32_ref_1259_e4031(&raw mut (*this).__tree_, __k))
    }
}

impl<_Tp: Copy> __Cr_map_a2b55<i32, _Tp, __Cr_less_755af<i32>, allocator<pair<i32, _Tp>>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_find_i32_ref_11059(
        this: *mut Self,
        __k: *const i32,
    ) -> __map_iterator<
        __tree_iterator<__value_type<i32, _Tp>, *mut __Cr___tree_node_c55ed<__value_type<i32, _Tp>, pair<i32, _Tp>>>,
    > {
        __map_iterator::<
            __tree_iterator<
                __value_type<i32, _Tp>,
                *mut __Cr___tree_node_c55ed<__value_type<i32, _Tp>, pair<i32, _Tp>>,
            >,
        >::new_T(__Cr___tree_16ad7::<
            __value_type<i32, _Tp>,
            __map_value_compare<i32, pair<i32, _Tp>, __Cr_less_755af<i32>>,
            allocator<pair<i32, _Tp>>,
        >::__Cr_find_i32_ref_1259_81681(&raw mut (*this).__tree_, __k))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_find_i32_ref_a7113(
        this: *mut Self,
        __k: *const i32,
    ) -> __map_iterator<
        __tree_iterator<__value_type<i32, _Tp>, *mut __Cr___tree_node_51565<__value_type<i32, _Tp>, pair<i32, _Tp>>>,
    > {
        __map_iterator::<
            __tree_iterator<
                __value_type<i32, _Tp>,
                *mut __Cr___tree_node_51565<__value_type<i32, _Tp>, pair<i32, _Tp>>,
            >,
        >::new_T(__Cr___tree_16ad7::<
            __value_type<i32, _Tp>,
            __map_value_compare<i32, pair<i32, _Tp>, __Cr_less_755af<i32>>,
            allocator<pair<i32, _Tp>>,
        >::__Cr_find_i32_ref_1259_f8919(&raw mut (*this).__tree_, __k))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_find_i32_ref_4a357(
        this: *mut Self,
        __k: *const i32,
    ) -> __map_iterator<
        __tree_iterator<__value_type<i32, _Tp>, *mut __Cr___tree_node_c55ed<__value_type<i32, _Tp>, pair<i32, _Tp>>>,
    > {
        __map_iterator::<
            __tree_iterator<
                __value_type<i32, _Tp>,
                *mut __Cr___tree_node_c55ed<__value_type<i32, _Tp>, pair<i32, _Tp>>,
            >,
        >::new_T(__Cr___tree_16ad7::<
            __value_type<i32, _Tp>,
            __map_value_compare<i32, pair<i32, _Tp>, __Cr_less_755af<i32>>,
            allocator<pair<i32, _Tp>>,
        >::__Cr_find_i32_ref_1259_5b3f5(&raw mut (*this).__tree_, __k))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_find_i32_ref_const_dff29(
        this: *const Self,
        __k: *const i32,
    ) -> __map_const_iterator<
        __tree_const_iterator<
            __value_type<i32, _Tp>,
            *mut __Cr___tree_node_c55ed<__value_type<i32, _Tp>, pair<i32, _Tp>>,
        >,
    > {
        __map_const_iterator::<
            __tree_const_iterator<
                __value_type<i32, _Tp>,
                *mut __Cr___tree_node_c55ed<__value_type<i32, _Tp>, pair<i32, _Tp>>,
            >,
        >::__Cr_new_T_dfe2f(__Cr___tree_16ad7::<
            __value_type<i32, _Tp>,
            __map_value_compare<i32, pair<i32, _Tp>, __Cr_less_755af<i32>>,
            allocator<pair<i32, _Tp>>,
        >::find_i32_ref_const_1267(&raw const (*this).__tree_, __k))
    }
}

impl<_Tp: Copy>
    __Cr_map_a2b55<
        pair_const_string_i32,
        _Tp,
        __Cr_less_755af<pair_const_string_i32>,
        allocator<pair<pair_const_string_i32, _Tp>>,
    >
{
    #[cfg(feature = "shell")]
    #[inline]
    pub unsafe fn __Cr_find_T_6801d(
        this: *mut Self,
        __k: *const pair_const_string_i32,
    ) -> __map_iterator<
        __tree_iterator<
            __value_type<pair_const_string_i32, _Tp>,
            *mut __Cr___tree_node_c55ed<__value_type<pair_const_string_i32, _Tp>, pair<pair_const_string_i32, _Tp>>,
        >,
    > {
        __map_iterator::<
            __tree_iterator<
                __value_type<pair_const_string_i32, _Tp>,
                *mut __Cr___tree_node_c55ed<__value_type<pair_const_string_i32, _Tp>, pair<pair_const_string_i32, _Tp>>,
            >,
        >::new_T(__Cr___tree_16ad7::<
            __value_type<pair_const_string_i32, _Tp>,
            __map_value_compare<
                pair_const_string_i32,
                pair<pair_const_string_i32, _Tp>,
                __Cr_less_755af<pair_const_string_i32>,
            >,
            allocator<pair<pair_const_string_i32, _Tp>>,
        >::__Cr_find_T_1259_9b985(&raw mut (*this).__tree_, __k))
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    __Cr_map_70abd<
        u32,
        *mut T,
        __Cr_less_755af<u32>,
        __Cr___tree_node_c55ed<__value_type<u32, *mut T>, pair<u32, *mut T>>,
    >
{
    #[inline]
    pub unsafe fn __Cr_find_u32_ref_f8be5(
        this: *mut Self,
        __k: *const u32,
    ) -> __map_iterator<
        __tree_iterator<
            __value_type<u32, *mut T>,
            *mut __Cr___tree_node_c55ed<__value_type<u32, *mut T>, pair<u32, *mut T>>,
        >,
    > {
        __map_iterator::<
            __tree_iterator<
                __value_type<u32, *mut T>,
                *mut __Cr___tree_node_c55ed<__value_type<u32, *mut T>, pair<u32, *mut T>>,
            >,
        >::new_T(__Cr___tree_07227::<
            __value_type<u32, *mut T>,
            __map_value_compare<u32, pair<u32, *mut T>, __Cr_less_755af<u32>>,
            ZoneAllocator<pair<u32, *mut T>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<u32, *mut T>, pair<u32, *mut T>>>,
        >::__Cr_find_u32_ref_1259_636b9(&raw mut (*this).__tree_, __k))
    }
}

impl<_Tp: Copy> __Cr_map_a2b55<usize, _Tp, __Cr_less_755af<usize>, allocator<pair<usize, _Tp>>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_find_usize_ref_61bb7(
        this: *mut Self,
        __k: *const usize,
    ) -> __map_iterator<
        __tree_iterator<
            __value_type<usize, _Tp>,
            *mut __Cr___tree_node_c55ed<__value_type<usize, _Tp>, pair<usize, _Tp>>,
        >,
    > {
        __map_iterator::<
            __tree_iterator<
                __value_type<usize, _Tp>,
                *mut __Cr___tree_node_c55ed<__value_type<usize, _Tp>, pair<usize, _Tp>>,
            >,
        >::new_T(__Cr___tree_16ad7::<
            __value_type<usize, _Tp>,
            __map_value_compare<usize, pair<usize, _Tp>, __Cr_less_755af<usize>>,
            allocator<pair<usize, _Tp>>,
        >::__Cr_find_usize_ref_1259_091df(&raw mut (*this).__tree_, __k))
    }
}

impl<_Tp: Copy, _Allocator: Copy> __Cr_map_a2b55<usize, _Tp, __Cr_less_755af<usize>, _Allocator> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_find_usize_ref_f3cc7(
        this: *mut Self,
        __k: *const usize,
    ) -> __map_iterator<
        __tree_iterator<
            __value_type<usize, _Tp>,
            *mut __Cr___tree_node_c55ed<__value_type<usize, _Tp>, pair<usize, _Tp>>,
        >,
    > {
        __map_iterator::<
            __tree_iterator<
                __value_type<usize, _Tp>,
                *mut __Cr___tree_node_c55ed<__value_type<usize, _Tp>, pair<usize, _Tp>>,
            >,
        >::new_T(__Cr___tree_16ad7::<
            __value_type<usize, _Tp>,
            __map_value_compare<usize, pair<usize, _Tp>, __Cr_less_755af<usize>>,
            _Allocator,
        >::__Cr_find_usize_ref_1259_810ef(&raw mut (*this).__tree_, __k))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_upper_bound_usize_ref_f7695(
        this: *mut Self,
        __k: *const usize,
    ) -> __map_iterator<
        __tree_iterator<
            __value_type<usize, _Tp>,
            *mut __Cr___tree_node_c55ed<__value_type<usize, _Tp>, pair<usize, _Tp>>,
        >,
    > {
        __map_iterator::<
            __tree_iterator<
                __value_type<usize, _Tp>,
                *mut __Cr___tree_node_c55ed<__value_type<usize, _Tp>, pair<usize, _Tp>>,
            >,
        >::new_T(__Cr___tree_16ad7::<
            __value_type<usize, _Tp>,
            __map_value_compare<usize, pair<usize, _Tp>, __Cr_less_755af<usize>>,
            _Allocator,
        >::__Cr___upper_bound_unique_usize_ref_1356_be8b7(&raw mut (*this).__tree_, __k))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_upper_bound_usize_ref_b5175(
        this: *mut Self,
        __k: *const usize,
    ) -> __map_iterator<
        __tree_iterator<
            __value_type<usize, _Tp>,
            *mut __Cr___tree_node_c55ed<__value_type<usize, _Tp>, pair<usize, _Tp>>,
        >,
    > {
        __map_iterator::<
            __tree_iterator<
                __value_type<usize, _Tp>,
                *mut __Cr___tree_node_c55ed<__value_type<usize, _Tp>, pair<usize, _Tp>>,
            >,
        >::new_T(__Cr___tree_16ad7::<
            __value_type<usize, _Tp>,
            __map_value_compare<usize, pair<usize, _Tp>, __Cr_less_755af<usize>>,
            _Allocator,
        >::__Cr___upper_bound_unique_usize_ref_1356_e7efd(&raw mut (*this).__tree_, __k))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_upper_bound_usize_ref_const_3674f(
        this: *const Self,
        __k: *const usize,
    ) -> __map_const_iterator<
        __tree_const_iterator<
            __value_type<usize, _Tp>,
            *mut __Cr___tree_node_c55ed<__value_type<usize, _Tp>, pair<usize, _Tp>>,
        >,
    > {
        __map_const_iterator::<
            __tree_const_iterator<
                __value_type<usize, _Tp>,
                *mut __Cr___tree_node_c55ed<__value_type<usize, _Tp>, pair<usize, _Tp>>,
            >,
        >::__Cr_new_T_dfe2f(__Cr___tree_16ad7::<
            __value_type<usize, _Tp>,
            __map_value_compare<usize, pair<usize, _Tp>, __Cr_less_755af<usize>>,
            _Allocator,
        >::__Cr___upper_bound_unique_usize_ref_const_1365_a0d77(
            &raw const (*this).__tree_, __k
        ))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_upper_bound_usize_ref_const_e38b1(
        this: *const Self,
        __k: *const usize,
    ) -> __map_const_iterator<
        __tree_const_iterator<
            __value_type<usize, _Tp>,
            *mut __Cr___tree_node_c55ed<__value_type<usize, _Tp>, pair<usize, _Tp>>,
        >,
    > {
        __map_const_iterator::<
            __tree_const_iterator<
                __value_type<usize, _Tp>,
                *mut __Cr___tree_node_c55ed<__value_type<usize, _Tp>, pair<usize, _Tp>>,
            >,
        >::__Cr_new_T_dfe2f(__Cr___tree_16ad7::<
            __value_type<usize, _Tp>,
            __map_value_compare<usize, pair<usize, _Tp>, __Cr_less_755af<usize>>,
            _Allocator,
        >::__Cr___upper_bound_unique_usize_ref_const_1365_8e509(
            &raw const (*this).__tree_, __k
        ))
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy>
    __Cr_map_a2b55<
        *mut CodeAssemblerVariable_Impl,
        _Tp,
        CodeAssemblerVariable_ImplComparator,
        allocator<pair<*mut CodeAssemblerVariable_Impl, _Tp>>,
    >
{
    #[inline]
    pub unsafe fn find_Impl_ptr_ref(
        this: *mut Self,
        __k: *const *mut CodeAssemblerVariable_Impl,
    ) -> __map_iterator<
        __tree_iterator<
            __value_type<*mut CodeAssemblerVariable_Impl, _Tp>,
            *mut __Cr___tree_node_c55ed<
                __value_type<*mut CodeAssemblerVariable_Impl, _Tp>,
                pair<*mut CodeAssemblerVariable_Impl, _Tp>,
            >,
        >,
    > {
        __map_iterator::<
            __tree_iterator<
                __value_type<*mut CodeAssemblerVariable_Impl, _Tp>,
                *mut __Cr___tree_node_c55ed<
                    __value_type<*mut CodeAssemblerVariable_Impl, _Tp>,
                    pair<*mut CodeAssemblerVariable_Impl, _Tp>,
                >,
            >,
        >::new_T(__Cr___tree_16ad7::<
            __value_type<*mut CodeAssemblerVariable_Impl, _Tp>,
            __map_value_compare<
                *mut CodeAssemblerVariable_Impl,
                pair<*mut CodeAssemblerVariable_Impl, _Tp>,
                CodeAssemblerVariable_ImplComparator,
            >,
            allocator<pair<*mut CodeAssemblerVariable_Impl, _Tp>>,
        >::find_Impl_ptr_ref(&raw mut (*this).__tree_, __k))
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    __Cr_map_70abd<
        RpoNumber,
        *mut T,
        __Cr_less_755af<RpoNumber>,
        __Cr___tree_node_c55ed<__value_type<RpoNumber, *mut T>, pair<RpoNumber, *mut T>>,
    >
{
    #[inline]
    pub unsafe fn find_RpoNumber_ref(
        this: *mut Self,
        __k: *const RpoNumber,
    ) -> __map_iterator<
        __tree_iterator<
            __value_type<RpoNumber, *mut T>,
            *mut __Cr___tree_node_c55ed<__value_type<RpoNumber, *mut T>, pair<RpoNumber, *mut T>>,
        >,
    > {
        __map_iterator::<
            __tree_iterator<
                __value_type<RpoNumber, *mut T>,
                *mut __Cr___tree_node_c55ed<__value_type<RpoNumber, *mut T>, pair<RpoNumber, *mut T>>,
            >,
        >::new_T(__Cr___tree_07227::<
            __value_type<RpoNumber, *mut T>,
            __map_value_compare<RpoNumber, pair<RpoNumber, *mut T>, __Cr_less_755af<RpoNumber>>,
            ZoneAllocator<pair<RpoNumber, *mut T>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<RpoNumber, *mut T>, pair<RpoNumber, *mut T>>>,
        >::find_RpoNumber_ref(&raw mut (*this).__tree_, __k))
    }
}

#[cfg(feature = "torque_base")]
impl<_Tp: Copy> __Cr_map_a2b55<SourceId, _Tp, __Cr_less_755af<SourceId>, allocator<pair<SourceId, _Tp>>> {
    #[inline]
    pub unsafe fn find_SourceId_ref(
        this: *mut Self,
        __k: *const SourceId,
    ) -> __map_iterator<
        __tree_iterator<
            __value_type<SourceId, _Tp>,
            *mut __Cr___tree_node_c55ed<__value_type<SourceId, _Tp>, pair<SourceId, _Tp>>,
        >,
    > {
        __map_iterator::<
            __tree_iterator<
                __value_type<SourceId, _Tp>,
                *mut __Cr___tree_node_c55ed<__value_type<SourceId, _Tp>, pair<SourceId, _Tp>>,
            >,
        >::new_T(__Cr___tree_16ad7::<
            __value_type<SourceId, _Tp>,
            __map_value_compare<SourceId, pair<SourceId, _Tp>, __Cr_less_755af<SourceId>>,
            allocator<pair<SourceId, _Tp>>,
        >::find_SourceId_ref(&raw mut (*this).__tree_, __k))
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy> __Cr_map_a2b55<String16, _Tp, __Cr_less_755af<String16>, allocator<pair<String16, _Tp>>> {
    #[inline]
    pub unsafe fn find_String16_ref(
        this: *mut Self,
        __k: *const String16,
    ) -> __map_iterator<
        __tree_iterator<
            __value_type<String16, _Tp>,
            *mut __Cr___tree_node_c55ed<__value_type<String16, _Tp>, pair<String16, _Tp>>,
        >,
    > {
        __map_iterator::<
            __tree_iterator<
                __value_type<String16, _Tp>,
                *mut __Cr___tree_node_c55ed<__value_type<String16, _Tp>, pair<String16, _Tp>>,
            >,
        >::new_T(__Cr___tree_16ad7::<
            __value_type<String16, _Tp>,
            __map_value_compare<String16, pair<String16, _Tp>, __Cr_less_755af<String16>>,
            allocator<pair<String16, _Tp>>,
        >::find_String16_ref(&raw mut (*this).__tree_, __k))
    }
}

impl<T: Copy>
    __Cr_map_a2b55<
        u32,
        __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>,
        __Cr_less_755af<u32>,
        allocator<pair<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>>,
    >
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_find_u32_ref_const_9e35f(
        this: *const Self,
        __k: *const u32,
    ) -> __map_const_iterator<
        __tree_const_iterator<
            __value_type<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
            *mut __Cr___tree_node_c55ed<
                __value_type<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
                pair<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
            >,
        >,
    > {
        __map_const_iterator::<
            __tree_const_iterator<
                __value_type<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
                *mut __Cr___tree_node_c55ed<
                    __value_type<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
                    pair<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
                >,
            >,
        >::__Cr_new_T_dfe2f(__Cr___tree_16ad7::<
            __value_type<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
            __map_value_compare<
                u32,
                pair<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
                __Cr_less_755af<u32>,
            >,
            allocator<pair<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>>,
        >::__Cr_find_u32_ref_const_1267_dccdb(&raw const (*this).__tree_, __k))
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __Cr_op_index_u32_ref_5a7e3(
        this: *mut Self,
        __k: *const u32,
    ) -> *mut __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>
    where
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_c55ed<
                __value_type<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
                pair<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
            >,
            __tree_node_destructor<
                allocator<
                    __Cr___tree_node_c55ed<
                        __value_type<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
                        pair<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
                    >,
                >,
            >,
        >: rt::Destroy,
    {
        &raw mut (*__tree_iterator::<
            __value_type<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
            *mut __Cr___tree_node_c55ed<
                __value_type<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
                pair<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
            >,
        >::__Cr_op_arrow_const_e5f95(
            &__Cr___tree_16ad7::<
                __value_type<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
                __map_value_compare<
                    u32,
                    pair<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
                    __Cr_less_755af<u32>,
                >,
                allocator<pair<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>>,
            >::__emplace_unique_piecewise_construct_t_ref_tuple_u32_ref_ref_tup(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const u32>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }

    #[cfg(feature = "unittests")]
    pub unsafe fn at(
        this: *mut Self,
        __k: *const u32,
    ) -> *mut __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>> {
        let mut parts = __Cr___tree_16ad7::<
            __value_type<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
            __map_value_compare<
                u32,
                pair<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
                __Cr_less_755af<u32>,
            >,
            allocator<pair<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>>,
        >::__Cr___find_equal_u32_ref_1944_c6163(&raw mut (*this).__tree_, __k);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        if (*child).is_null() {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"map::at:  key not found".as_ptr());
        }
        &raw mut (*__Cr___tree_node_c55ed::<
            __value_type<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
            pair<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
        >::__get_value(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __Cr___tree_node_c55ed<
                __value_type<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
                pair<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
            >,
        >(*child)))
        .second
    }
}

impl<_Tp: Copy> __Cr_map_a2b55<basic_string<i8>, _Tp, __Cr_less_8c751, allocator<pair<basic_string<i8>, _Tp>>> {
    #[inline]
    pub unsafe fn find_string_view_ref_1398(
        this: *mut Self,
        __k: *const basic_string_view<i8, char_traits_i8>,
    ) -> __map_iterator<
        __tree_iterator<
            __value_type<basic_string<i8>, _Tp>,
            *mut __Cr___tree_node_c55ed<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
        >,
    > {
        __map_iterator::<
            __tree_iterator<
                __value_type<basic_string<i8>, _Tp>,
                *mut __Cr___tree_node_c55ed<__value_type<basic_string<i8>, _Tp>, pair<basic_string<i8>, _Tp>>,
            >,
        >::new_T(__Cr___tree_16ad7::<
            __value_type<basic_string<i8>, _Tp>,
            __map_value_compare<basic_string<i8>, pair<basic_string<i8>, _Tp>, __Cr_less_8c751>,
            allocator<pair<basic_string<i8>, _Tp>>,
        >::find_string_view_ref_1259(&raw mut (*this).__tree_, __k))
    }
}

impl map_const_string_const_string_less {
    #[inline]
    pub unsafe fn find_string_view_ref_const_1404(
        this: *const Self,
        __k: *const basic_string_view<i8, char_traits_i8>,
    ) -> __map_const_iterator<__tree_const_iterator_717c> {
        __map_const_iterator::<__tree_const_iterator_717c>::__Cr_new_T_dfe2f(
            __tree_9077::find_string_view_ref_const_1267(&raw const (*this).__tree_, __k),
        )
    }
}

impl<T: Copy>
    __Cr_map_a2b55<
        basic_string<i8>,
        *const T,
        __Cr_less_755af<basic_string<i8>>,
        allocator<pair<basic_string<i8>, *const T>>,
    >
{
    #[cfg(feature = "torque_base")]
    pub unsafe fn __Cr_op_index_string_ref_3ed8d(this: *mut Self, __k: *const basic_string<i8>) -> *mut *const T
    where
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_c55ed<__value_type<basic_string<i8>, *const T>, pair<basic_string<i8>, *const T>>,
            __tree_node_destructor<
                allocator<
                    __Cr___tree_node_c55ed<__value_type<basic_string<i8>, *const T>, pair<basic_string<i8>, *const T>>,
                >,
            >,
        >: rt::Destroy,
    {
        &raw mut (*__tree_iterator::<
            __value_type<basic_string<i8>, *const T>,
            *mut __Cr___tree_node_c55ed<__value_type<basic_string<i8>, *const T>, pair<basic_string<i8>, *const T>>,
        >::__Cr_op_arrow_const_e5f95(
            &__Cr___tree_16ad7::<
                __value_type<basic_string<i8>, *const T>,
                __map_value_compare<
                    basic_string<i8>,
                    pair<basic_string<i8>, *const T>,
                    __Cr_less_755af<basic_string<i8>>,
                >,
                allocator<pair<basic_string<i8>, *const T>>,
            >::__Cr___emplace_unique_piecewise_construct_t_ref_tuple_string_ref_ref__57f67(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const basic_string<i8>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_string_222b {
    pub unsafe fn __Cr_op_index_string_ref_b0bf4(
        this: *mut Self,
        __k: *mut basic_string<i8>,
    ) -> *mut unique_ptr_SyncPointState {
        &raw mut (*__tree_iterator_f3e2::__Cr_op_arrow_const_e5f95(
            &__tree_ae29::__emplace_unique_c497(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_70407::<*mut basic_string<i8>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

#[inline]
pub unsafe fn swap_1695<_Key: Copy>(
    __x: *mut __Cr_map_a2b55<_Key, usize, __Cr_less_755af<_Key>, allocator<pair<_Key, usize>>>,
    __y: *mut __Cr_map_a2b55<_Key, usize, __Cr_less_755af<_Key>, allocator<pair<_Key, usize>>>,
) {
    __Cr_map_a2b55::<_Key, usize, __Cr_less_755af<_Key>, allocator<pair<_Key, usize>>>::swap(__x, __y);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn erase_if<T: Copy>(
    __c: *mut map_i32_i32,
    mut __pred: KnaMapTest_RunRandomizedDifferentialAgainstStdMap_Lambda_212<T>,
) -> usize {
    __libcpp_erase_if_container::<T>(__c, &raw mut __pred)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct multimap<_Key, _Tp, _Compare, _Allocator, T> {
    pub __tree_: T,
    pub _of: std::marker::PhantomData<(_Key, _Tp, _Compare, _Allocator)>,
}

#[cfg(feature = "v8")]
pub type multimap_c7b2 = multimap<
    *const AstRawString,
    *mut SourceTextModuleDescriptor_Entry,
    SourceTextModuleDescriptor_AstRawStringComparer,
    ZoneAllocator_523c,
    __tree_b5e7,
>;

pub type multimap_f64_unique_ptr_Task = multimap<
    f64,
    __Cr_unique_ptr_Task_abff1,
    __Cr_less_755af<f64>,
    allocator_pair_const_f64_unique_ptr_Task,
    __tree_4209,
>;

#[cfg(feature = "torque_base")]
pub type multimap_i32_unique_ptr_InstanceTypeTree =
    multimap<i32, unique_ptr_InstanceTypeTree, __Cr_less_755af<i32>, allocator_a583, __tree_ef20>;

pub type multimap_usize_i32 = multimap<usize, i32, __Cr_less_755af<usize>, allocator_pair_const_usize_i32, __tree_9db1>;

#[cfg(feature = "v8")]
pub type multimap_usize_CodeEntryMapInfo =
    multimap<usize, InstructionStreamMap_CodeEntryMapInfo, __Cr_less_755af<usize>, allocator_bbba, __tree_203a>;

#[cfg(feature = "unittests")]
pub type multimap_CrashKeyId_string =
    multimap<CrashKeyId, basic_string<i8>, __Cr_less_755af<i32>, allocator<pair_const_i32_string>, __tree_b927>;

impl<_Key: Copy, _Tp: Copy>
    multimap<
        _Key,
        _Tp,
        __Cr_less_755af<_Key>,
        allocator<pair<_Key, _Tp>>,
        __Cr___tree_16ad7<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, __Cr_less_755af<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >,
    >
{
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __Cr___tree_16ad7::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, __Cr_less_755af<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >::__Cr_ctor_T_fc3e7(
            &raw mut (*this).__tree_,
            __map_value_compare::<_Key, pair<_Key, _Tp>, __Cr_less_755af<_Key>>::new_T(rt::zeroed::<
                __Cr_less_755af<_Key>,
            >()),
        );
    }

    #[inline]
    pub unsafe fn __Cr_begin_3da83(
        this: *mut Self,
    ) -> __map_iterator<
        __tree_iterator<__value_type<_Key, _Tp>, *mut __Cr___tree_node_c55ed<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
    > {
        __map_iterator::<
            __tree_iterator<
                __value_type<_Key, _Tp>,
                *mut __Cr___tree_node_c55ed<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            >,
        >::new_T(__Cr___tree_16ad7::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, __Cr_less_755af<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >::begin::<__Cr___tree_node_c55ed<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>(
            &raw mut (*this).__tree_
        ))
    }

    #[inline]
    pub unsafe fn __Cr_end_bfaf7(
        this: *mut Self,
    ) -> __map_iterator<
        __tree_iterator<__value_type<_Key, _Tp>, *mut __Cr___tree_node_c55ed<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
    > {
        __map_iterator::<
            __tree_iterator<
                __value_type<_Key, _Tp>,
                *mut __Cr___tree_node_c55ed<__value_type<_Key, _Tp>, pair<_Key, _Tp>>,
            >,
        >::new_T(__Cr___tree_16ad7::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, __Cr_less_755af<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >::end::<__Cr___tree_node_c55ed<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>(
            &raw mut (*this).__tree_
        ))
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __Cr___tree_16ad7::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, __Cr_less_755af<_Key>>,
            allocator<pair<_Key, _Tp>>,
        >::size(&raw const (*this).__tree_)
            == 0
    }
}

impl<_Tp: Copy>
    multimap<
        usize,
        _Tp,
        __Cr_less_755af<usize>,
        allocator<pair<usize, _Tp>>,
        __Cr___tree_16ad7<
            __value_type<usize, _Tp>,
            __map_value_compare<usize, pair<usize, _Tp>, __Cr_less_755af<usize>>,
            allocator<pair<usize, _Tp>>,
        >,
    >
{
    #[inline]
    pub unsafe fn __Cr_dtor_3e8bb(this: *mut Self) {
        __Cr___tree_16ad7::<
            __value_type<usize, _Tp>,
            __map_value_compare<usize, pair<usize, _Tp>, __Cr_less_755af<usize>>,
            allocator<pair<usize, _Tp>>,
        >::__Cr_dtor_13655(&raw mut (*this).__tree_);
    }

    #[inline]
    pub unsafe fn __Cr_clear_ae8ed(this: *mut Self) {
        __Cr___tree_16ad7::<
            __value_type<usize, _Tp>,
            __map_value_compare<usize, pair<usize, _Tp>, __Cr_less_755af<usize>>,
            allocator<pair<usize, _Tp>>,
        >::__Cr_clear_48415(&raw mut (*this).__tree_);
    }
}

#[cfg(feature = "v8")]
impl multimap_usize_CodeEntryMapInfo {
    #[inline]
    pub unsafe fn emplace(
        this: *mut Self,
        __args: usize,
        __args_2: InstructionStreamMap_CodeEntryMapInfo,
    ) -> __map_iterator<__tree_iterator_8a06> {
        __map_iterator::<__tree_iterator_8a06>::new_T(__tree_203a::__emplace_multi_usize_ref(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }
}
