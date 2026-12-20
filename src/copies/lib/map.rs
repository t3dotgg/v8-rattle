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

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::include::v8_isolate::Isolate;
use crate::lib::__functional::operations::{less, less_i32, less_string};
use crate::lib::__memory::pointer_traits::pointer_traits_pair_const_string_string_ptr;
use crate::lib::__memory::shared_ptr::shared_ptr_DefaultForegroundTaskRunner;
use crate::lib::__optional::nullopt_t::nullopt_t;
use crate::lib::__tree::{
    __tree_2d39, __tree_6eee, __tree_end_node___tree_node_base_void_ptr_ptr, __tree_iterator_846b,
    __tree_iterator_98de, __tree_node_base_void_ptr,
};
use crate::lib::__utility::lazy_synth_three_way_comparator::{
    __eager_compare_result, __lazy_synth_three_way_comparator_less_i8_array_string,
    __lazy_synth_three_way_comparator_less_string_string,
};
use crate::lib::__utility::pair::{
    get_0_8344, get_1_a892, pair_36a0, pair_const_i8_ptr_const_i8_ptr, pair_const_string_string,
    pair_const_string_usize, pair_const_usize_usize, pair_string_string, pair_usize_usize,
};
use crate::lib::__utility::piecewise_construct::piecewise_construct_;
use crate::lib::map::{
    __lazy_synth_three_way_comparator_8279, __lazy_synth_three_way_comparator_91ce, __map_iterator_5ad6,
    __map_value_compare_string_2888, __map_value_compare_string_5332, __map_value_compare_string_a718,
    __map_value_compare_string_d2b3, map_string_string, map_string_usize,
};
use crate::lib::stdexcept::__Cr___throw_out_of_range_i8_ptr_e8486;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::icu::source::i18n::unicode::measunit::MeasureUnit;
use crate::lib::tuple::forward_as_tuple;
use crate::src::ast::ast::{
    BinaryOperation, Block, CaseClause, Conditional, ConditionalChain, Expression, FunctionLiteral, IfStatement,
    IterationStatement, JumpStatement, NaryOperation, Suspend, SwitchStatement, Throw, TryCatchStatement,
    TryFinallyStatement,
};
use crate::src::ast::ast_source_ranges::{
    BinaryOperationSourceRanges, BlockSourceRanges, CaseClauseSourceRanges, ConditionalChainSourceRanges,
    ConditionalSourceRanges, ExpressionSourceRanges, FunctionLiteralSourceRanges, IfStatementSourceRanges,
    IterationStatementSourceRanges, JumpStatementSourceRanges, NaryOperationSourceRanges, SuspendSourceRanges,
    SwitchStatementSourceRanges, ThrowSourceRanges, TryCatchStatementSourceRanges, TryFinallyStatementSourceRanges,
};
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::ast::modules::{SourceTextModuleDescriptor_AstRawStringComparer, SourceTextModuleDescriptor_Entry};
use crate::src::base::small_map::SmallMap_map_OpIndex_OpIndex_4_equal_key;
use crate::src::base::vector::{Vector_InliningTree_ptr, Vector_const_u32, Vector_u32};
use crate::src::codegen::assembler::JumpOptimizationInfo_JumpInfo;
use crate::src::codegen::label::Label;
use crate::src::common::code_memory_access::{
    ThreadIsolation_JitAllocation, ThreadIsolation_JitPage,
    ThreadIsolation_StlAllocator_pair_const_usize_JitAllocation, op_eq_pair_const_usize_JitAllocation,
};
use crate::src::compiler::backend::instruction::{AllocatedOperand, InstructionOperand, RpoNumber};
use crate::src::compiler::backend::move_optimizer::{MoveKey, MoveOptimizer_MigrateMoves_Dummy};
use crate::src::compiler::backend::register_allocator::{
    DelayedInsertionMapCompare, LinearScanAllocator_ChooseOneOfTwoPredecessorStates_Dummy,
    LinearScanAllocator_ComputeStateFromManyPredecessors_TopLevelLiveRangeComparator, TopLevelLiveRange,
};
use crate::src::compiler::backend::register_allocator_verifier::{Assessment, BlockAssessments, OperandAsKeyLess};
use crate::src::compiler::branch_elimination::BranchCondition;
use crate::src::compiler::bytecode_graph_builder::BytecodeGraphBuilder_Environment;
use crate::src::compiler::code_assembler::{CodeAssemblerVariable_Impl, CodeAssemblerVariable_ImplComparator};
use crate::src::compiler::csa_load_elimination::CsaLoadElimination_FieldInfo;
use crate::src::compiler::escape_analysis::Variable;
use crate::src::compiler::heap_refs::{HeapObjectRef, MapRef};
use crate::src::compiler::load_elimination::LoadElimination_FieldInfo;
use crate::src::compiler::loop_variable_optimizer::InductionVariable;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_observer::NodeObservation;
use crate::src::compiler::persistent_map::{PersistentMap_Node_ptr_FieldInfo, PersistentMap_Node_ptr_FieldOrElementValue};
use crate::src::compiler::schedule::BasicBlock;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::wasm_gc_operator_reducer::NodeWithType;
use crate::src::compiler::wasm_load_elimination::WasmLoadElimination_FieldOrElementValue;
use crate::src::copies::lib::__algorithm::equal::{equal_647f, equal_89ea};
use crate::src::copies::lib::__functional::operations::{
    __Cr_less_BasicBlock_ptr_c71eb, __Cr_less_Isolate_ptr_394ff, __Cr_less_Isolate_ptr_e452a, less_4dbe,
    less_HeapObjectRef, less_InlinedAllocation_ptr, less_InstructionOperand_ptr, less_Key, less_Label_ptr, less_MapRef,
    less_MoveKey, less_Node_ptr, less_OpIndex, less_RootIndex, less_RpoNumber, less_String16, less_Tagged_Smi,
    less_TopLevelLiveRange_ptr, less_ValueNode_ptr, less_Variable, less_ZoneObject_ptr, less_Zone_ptr,
    less_const_AstRawString_ptr, less_const_u8_ptr, less_f64, less_isize, less_pair_Node_ptr_usize,
    less_pair_i32_String16, less_pair_isize_isize, less_pair_usize_usize, less_u32, less_u8, less_usize, less_void_ptr,
    less_void_ptr_ptr,
};
use crate::src::copies::lib::__iterator::reverse_iterator::{reverse_iterator_2772, reverse_iterator_bbe3};
use crate::src::copies::lib::__memory::pointer_traits::{
    __Cr_pointer_traits_2739_c2739, __static_fancy_pointer_cast_26c9, __static_fancy_pointer_cast_ffab,
    pointer_traits_0029, pointer_traits_00f9, pointer_traits_0143, pointer_traits_0160, pointer_traits_0390,
    pointer_traits_05c5, pointer_traits_0667, pointer_traits_06f5, pointer_traits_081e, pointer_traits_0c45,
    pointer_traits_1481, pointer_traits_1e1b, pointer_traits_208d, pointer_traits_20eb, pointer_traits_2110,
    pointer_traits_213d, pointer_traits_219c, pointer_traits_2416, pointer_traits_2422, pointer_traits_2527,
    pointer_traits_2710, pointer_traits_276b, pointer_traits_2ef7, pointer_traits_33bd, pointer_traits_3424,
    pointer_traits_36c6, pointer_traits_3986, pointer_traits_3cc4, pointer_traits_4185, pointer_traits_420f,
    pointer_traits_447c, pointer_traits_4951, pointer_traits_4ba1, pointer_traits_4ce1, pointer_traits_547c,
    pointer_traits_5d69, pointer_traits_6044, pointer_traits_65d7, pointer_traits_67e2, pointer_traits_6860,
    pointer_traits_6981, pointer_traits_6bb0, pointer_traits_6d9a, pointer_traits_6e43, pointer_traits_73a2,
    pointer_traits_73ac, pointer_traits_7401, pointer_traits_7765, pointer_traits_77be, pointer_traits_7b72,
    pointer_traits_7dc9, pointer_traits_7fdc, pointer_traits_801a, pointer_traits_831a, pointer_traits_8390,
    pointer_traits_8555, pointer_traits_9042, pointer_traits_90ac, pointer_traits_97d3, pointer_traits_988c,
    pointer_traits_98b6, pointer_traits_9ae2, pointer_traits_9bdd, pointer_traits_a4c2, pointer_traits_a52d,
    pointer_traits_a913, pointer_traits_aa3e, pointer_traits_ae64, pointer_traits_af6a, pointer_traits_b36a,
    pointer_traits_b642, pointer_traits_b801, pointer_traits_b8a2, pointer_traits_c04d, pointer_traits_c583,
    pointer_traits_c651, pointer_traits_c978, pointer_traits_cd20, pointer_traits_cdf7,
    pointer_traits_const_pair_const_i32_i32_ptr, pointer_traits_const_pair_const_u32_u32_ptr,
    pointer_traits_const_pair_const_u8_u8_ptr, pointer_traits_const_pair_const_usize_usize_ptr, pointer_traits_d245,
    pointer_traits_d5ab, pointer_traits_d5cf, pointer_traits_d6c0, pointer_traits_d71d, pointer_traits_d94a,
    pointer_traits_da9d, pointer_traits_db77, pointer_traits_de2c, pointer_traits_e26d, pointer_traits_e307,
    pointer_traits_e5ab, pointer_traits_f1fb, pointer_traits_f4aa, pointer_traits_fc00, pointer_traits_fca2,
    pointer_traits_pair_const_Impl_ptr_Node_ptr_ptr, pointer_traits_pair_const_MoveKey_usize_ptr,
    pointer_traits_pair_const_Tagged_Smi_u32_ptr, pointer_traits_pair_const_Zone_ptr_usize_ptr,
    pointer_traits_pair_const_f64_u32_ptr, pointer_traits_pair_const_i32_JumpInfo_ptr,
    pointer_traits_pair_const_i32_OsrScopeState_ptr, pointer_traits_pair_const_i32_Segment_ptr,
    pointer_traits_pair_const_i32_i32_ptr, pointer_traits_pair_const_string_PhaseStats_ptr,
    pointer_traits_pair_const_u32_MovableLabel_ptr, pointer_traits_pair_const_u32_NameMap_ptr,
    pointer_traits_pair_const_u32_WireBytesRef_ptr, pointer_traits_pair_const_u32_string_ptr,
    pointer_traits_pair_const_u32_u32_ptr, pointer_traits_pair_const_usize_JitPage_ptr_ptr,
    pointer_traits_pair_const_usize_RangeStack_ptr, pointer_traits_pair_const_usize_i32_ptr,
};
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_Task_abff1, unique_ptr_AllocationNode, unique_ptr_Calendar, unique_ptr_DateTimePatternGenerator,
    unique_ptr_DisassemblyCollectorImpl, unique_ptr_Location, unique_ptr_SimpleDateFormat, unique_ptr_WasmCode,
};
use crate::src::copies::lib::__optional::optional::optional_weak_ptr_NativeModule;
use crate::src::copies::lib::__tree::{
    __tree_02d0, __tree_082f, __tree_0a02, __tree_0adf, __tree_0e2a, __tree_108d, __tree_10dd, __tree_1115,
    __tree_1243, __tree_141c, __tree_1444, __tree_1744, __tree_203a, __tree_22e9, __tree_23e5, __tree_25a5,
    __tree_2817, __tree_315e, __tree_316b, __tree_32b9, __tree_3773, __tree_394d, __tree_3988, __tree_3bfc,
    __tree_3d9c, __tree_41f9, __tree_4209, __tree_42da, __tree_44a0, __tree_44c8, __tree_4858, __tree_48ae,
    __tree_495b, __tree_4a9c, __tree_4b89, __tree_4d58, __tree_4dd3, __tree_4e81, __tree_5132, __tree_51c6,
    __tree_52ea, __tree_533d, __tree_5517, __tree_5bbe, __tree_60ba, __tree_60fd, __tree_6128, __tree_6390,
    __tree_697a, __tree_6a1b, __tree_6abb, __tree_6b46, __tree_6ecd, __tree_6fc1, __tree_72db, __tree_733e,
    __tree_7559, __tree_766f, __tree_7884, __tree_7a55, __tree_7bd4, __tree_7e15, __tree_8929, __tree_8a3e,
    __tree_8b25, __tree_9077, __tree_9a19, __tree_9bbe, __tree_9db1, __tree_9fc5, __tree_a276, __tree_a684,
    __tree_a883, __tree_a94c, __tree_a958, __tree_a9e4, __tree_a9f2, __tree_abb5, __tree_ad24, __tree_adf9,
    __tree_af6c, __tree_b11a, __tree_b4ae, __tree_b5e7, __tree_b651, __tree_b65c, __tree_b74c, __tree_bbbf,
    __tree_bccf, __tree_bd99, __tree_c0e8, __tree_c114, __tree_c15b, __tree_c4d6, __tree_c811, __tree_c97f,
    __tree_c9f0, __tree_ca2a, __tree_cc9d, __tree_cf6a, __tree_const_iterator_02c3, __tree_const_iterator_055c,
    __tree_const_iterator_0dae, __tree_const_iterator_127a, __tree_const_iterator_14ea, __tree_const_iterator_1824,
    __tree_const_iterator_19bc, __tree_const_iterator_1ef3, __tree_const_iterator_1f29, __tree_const_iterator_238d,
    __tree_const_iterator_2ceb, __tree_const_iterator_3144, __tree_const_iterator_3291, __tree_const_iterator_32cd,
    __tree_const_iterator_33a2, __tree_const_iterator_357b, __tree_const_iterator_39c5, __tree_const_iterator_3af8,
    __tree_const_iterator_4a2a, __tree_const_iterator_4e56, __tree_const_iterator_4ef2, __tree_const_iterator_5075,
    __tree_const_iterator_5087, __tree_const_iterator_54ee, __tree_const_iterator_56ee, __tree_const_iterator_58f6,
    __tree_const_iterator_5906, __tree_const_iterator_593e, __tree_const_iterator_5a0c, __tree_const_iterator_5da7,
    __tree_const_iterator_61d0, __tree_const_iterator_63c7, __tree_const_iterator_6421, __tree_const_iterator_690a,
    __tree_const_iterator_6ae9, __tree_const_iterator_6d97, __tree_const_iterator_6db2, __tree_const_iterator_717c,
    __tree_const_iterator_7a85, __tree_const_iterator_7fff, __tree_const_iterator_81d0, __tree_const_iterator_85c9,
    __tree_const_iterator_8717, __tree_const_iterator_8d83, __tree_const_iterator_9022, __tree_const_iterator_90fb,
    __tree_const_iterator_93dc, __tree_const_iterator_9d58, __tree_const_iterator_9e79, __tree_const_iterator_9ebc,
    __tree_const_iterator_a4dc, __tree_const_iterator_a8a7, __tree_const_iterator_ad51, __tree_const_iterator_b3e7,
    __tree_const_iterator_b46a, __tree_const_iterator_b5b5, __tree_const_iterator_b8db, __tree_const_iterator_bc52,
    __tree_const_iterator_c797, __tree_const_iterator_c97b, __tree_const_iterator_cfa0, __tree_const_iterator_d5e7,
    __tree_const_iterator_d674, __tree_const_iterator_dbcb, __tree_const_iterator_e1c7, __tree_const_iterator_e3e2,
    __tree_const_iterator_e556, __tree_const_iterator_e8ab, __tree_const_iterator_e979, __tree_const_iterator_ec29,
    __tree_const_iterator_eebf, __tree_const_iterator_f790, __tree_const_iterator_fb22, __tree_const_iterator_feec,
    __tree_const_iterator_ff28, __tree_d122, __tree_d276, __tree_d3a3, __tree_d40f, __tree_d41f, __tree_d519,
    __tree_d801, __tree_d895, __tree_dc5d, __tree_dc92, __tree_dd07, __tree_dd27, __tree_dd37, __tree_e066,
    __tree_e08b, __tree_e23b, __tree_e27c, __tree_e423, __tree_e43e, __tree_e626, __tree_e684, __tree_f258,
    __tree_f2f9, __tree_f4a3, __tree_f63c, __tree_f9f2, __tree_fa61, __tree_ffef, __tree_iterator_00b2,
    __tree_iterator_02cb, __tree_iterator_0811, __tree_iterator_0941, __tree_iterator_0c80, __tree_iterator_0d40,
    __tree_iterator_0e90, __tree_iterator_145d, __tree_iterator_178d, __tree_iterator_1ac4, __tree_iterator_1b75,
    __tree_iterator_1fab, __tree_iterator_2192, __tree_iterator_21be, __tree_iterator_2329, __tree_iterator_26cf,
    __tree_iterator_273c, __tree_iterator_2812, __tree_iterator_2d6a, __tree_iterator_2e03, __tree_iterator_2f82,
    __tree_iterator_2f8d, __tree_iterator_3062, __tree_iterator_317c, __tree_iterator_3734, __tree_iterator_398c,
    __tree_iterator_3d01, __tree_iterator_3dda, __tree_iterator_401f, __tree_iterator_41b7, __tree_iterator_423b,
    __tree_iterator_42b5, __tree_iterator_432a, __tree_iterator_4424, __tree_iterator_470e, __tree_iterator_48e7,
    __tree_iterator_4a4b, __tree_iterator_4a96, __tree_iterator_4bc5, __tree_iterator_50e4, __tree_iterator_547e,
    __tree_iterator_5588, __tree_iterator_58a7, __tree_iterator_5a2f, __tree_iterator_5bfd, __tree_iterator_5d2e,
    __tree_iterator_5d4c, __tree_iterator_5dd4, __tree_iterator_6757, __tree_iterator_678a, __tree_iterator_6932,
    __tree_iterator_6baa, __tree_iterator_6c58, __tree_iterator_6f39, __tree_iterator_730f, __tree_iterator_7c45,
    __tree_iterator_7e95, __tree_iterator_7fcd, __tree_iterator_8018, __tree_iterator_8364, __tree_iterator_85ef,
    __tree_iterator_8a06, __tree_iterator_8c32, __tree_iterator_8dfa, __tree_iterator_8fad, __tree_iterator_8fbc,
    __tree_iterator_914e, __tree_iterator_9571, __tree_iterator_96fd, __tree_iterator_9e58, __tree_iterator_a274,
    __tree_iterator_a2d3, __tree_iterator_a2d6, __tree_iterator_a3f4, __tree_iterator_a60a, __tree_iterator_a6cd,
    __tree_iterator_a7fc, __tree_iterator_a99e, __tree_iterator_acd4, __tree_iterator_aebf, __tree_iterator_af2b,
    __tree_iterator_af71, __tree_iterator_b17b, __tree_iterator_b9ff, __tree_iterator_ba7b, __tree_iterator_bb2d,
    __tree_iterator_bdb7, __tree_iterator_be99, __tree_iterator_c475, __tree_iterator_c9f6, __tree_iterator_ce59,
    __tree_iterator_cf5f, __tree_iterator_d05c, __tree_iterator_d060, __tree_iterator_d127, __tree_iterator_d174,
    __tree_iterator_d237, __tree_iterator_d404, __tree_iterator_d4f2, __tree_iterator_d7c6, __tree_iterator_d8a4,
    __tree_iterator_d90d, __tree_iterator_db61, __tree_iterator_e025, __tree_iterator_e0cb, __tree_iterator_e782,
    __tree_iterator_e799, __tree_iterator_e836, __tree_iterator_e863, __tree_iterator_e942, __tree_iterator_e97e,
    __tree_iterator_e9f8, __tree_iterator_f0f7, __tree_iterator_f3ff, __tree_iterator_f541, __tree_iterator_f7aa,
    __tree_iterator_f943, __tree_iterator_faa4, __tree_iterator_fc90, __tree_iterator_fd13, __tree_iterator_ff84,
    __tree_node___value_type_i32_i32_void_ptr, __tree_node_adf4, op_eq___tree_const_iterator_055c_ref,
    op_eq___tree_const_iterator_0dae_ref, op_eq___tree_const_iterator_127a_ref, op_eq___tree_const_iterator_1824_ref,
    op_eq___tree_const_iterator_3291_ref, op_eq___tree_const_iterator_4e56_ref, op_eq___tree_const_iterator_5075_ref,
    op_eq___tree_const_iterator_58f6_ref, op_eq___tree_const_iterator_5da7_ref, op_eq___tree_const_iterator_6421_ref,
    op_eq___tree_const_iterator_6d97_ref, op_eq___tree_const_iterator_7fff_ref, op_eq___tree_const_iterator_85c9_ref,
    op_eq___tree_const_iterator_90fb_ref, op_eq___tree_const_iterator_9e79_ref, op_eq___tree_const_iterator_9ebc_ref,
    op_eq___tree_const_iterator_ad51_ref, op_eq___tree_const_iterator_bc52_ref, op_eq___tree_const_iterator_c97b_ref,
    op_eq___tree_const_iterator_dbcb_ref, op_eq___tree_const_iterator_e1c7_ref, op_eq___tree_const_iterator_e556_ref,
    op_eq___tree_const_iterator_e8ab_ref, op_eq___tree_const_iterator_ec29_ref, op_eq___tree_const_iterator_eebf_ref,
    op_eq___tree_const_iterator_fb22_ref, op_eq___tree_iterator_02cb_ref, op_eq___tree_iterator_0811_ref,
    op_eq___tree_iterator_0e90_ref, op_eq___tree_iterator_145d_ref, op_eq___tree_iterator_1ac4_ref,
    op_eq___tree_iterator_1b75_ref, op_eq___tree_iterator_1fab_ref, op_eq___tree_iterator_2192_ref,
    op_eq___tree_iterator_26cf_ref, op_eq___tree_iterator_2812_ref, op_eq___tree_iterator_2e03_ref,
    op_eq___tree_iterator_3062_ref, op_eq___tree_iterator_317c_ref, op_eq___tree_iterator_3734_ref,
    op_eq___tree_iterator_3dda_ref, op_eq___tree_iterator_401f_ref, op_eq___tree_iterator_423b_ref,
    op_eq___tree_iterator_42b5_ref, op_eq___tree_iterator_4424_ref, op_eq___tree_iterator_4a4b_ref,
    op_eq___tree_iterator_4a96_ref, op_eq___tree_iterator_547e_ref, op_eq___tree_iterator_5588_ref,
    op_eq___tree_iterator_58a7_ref, op_eq___tree_iterator_5bfd_ref, op_eq___tree_iterator_5d2e_ref,
    op_eq___tree_iterator_5dd4_ref, op_eq___tree_iterator_678a_ref, op_eq___tree_iterator_6c58_ref,
    op_eq___tree_iterator_7c45_ref, op_eq___tree_iterator_7fcd_ref, op_eq___tree_iterator_8018_ref,
    op_eq___tree_iterator_8364_ref, op_eq___tree_iterator_8a06_ref, op_eq___tree_iterator_8fad_ref,
    op_eq___tree_iterator_8fbc_ref, op_eq___tree_iterator_914e_ref, op_eq___tree_iterator_96fd_ref,
    op_eq___tree_iterator_98de_ref, op_eq___tree_iterator_9e58_ref, op_eq___tree_iterator_a274_ref,
    op_eq___tree_iterator_a2d3_ref, op_eq___tree_iterator_a3f4_ref, op_eq___tree_iterator_a60a_ref,
    op_eq___tree_iterator_a6cd_ref, op_eq___tree_iterator_a99e_ref, op_eq___tree_iterator_aebf_ref,
    op_eq___tree_iterator_af71_ref, op_eq___tree_iterator_b17b_ref, op_eq___tree_iterator_bdb7_ref,
    op_eq___tree_iterator_d05c_ref, op_eq___tree_iterator_d060_ref, op_eq___tree_iterator_d404_ref,
    op_eq___tree_iterator_d8a4_ref, op_eq___tree_iterator_e025_ref, op_eq___tree_iterator_e782_ref,
    op_eq___tree_iterator_e836_ref, op_eq___tree_iterator_f0f7_ref, op_eq___tree_iterator_f541_ref,
    op_eq___tree_iterator_f943_ref, op_eq___tree_iterator_fc90_ref, op_eq___tree_iterator_ff84_ref,
    op_ne___tree_const_iterator_127a_ref, op_ne___tree_const_iterator_14ea_ref, op_ne___tree_const_iterator_3291_ref,
    op_ne___tree_const_iterator_32cd_ref, op_ne___tree_const_iterator_357b_ref, op_ne___tree_const_iterator_54ee_ref,
    op_ne___tree_const_iterator_58f6_ref, op_ne___tree_const_iterator_5906_ref, op_ne___tree_const_iterator_593e_ref,
    op_ne___tree_const_iterator_5da7_ref, op_ne___tree_const_iterator_61d0_ref, op_ne___tree_const_iterator_6db2_ref,
    op_ne___tree_const_iterator_85c9_ref, op_ne___tree_const_iterator_90fb_ref, op_ne___tree_const_iterator_93dc_ref,
    op_ne___tree_const_iterator_9d58_ref, op_ne___tree_const_iterator_ad51_ref, op_ne___tree_const_iterator_b3e7_ref,
    op_ne___tree_const_iterator_c797_ref, op_ne___tree_const_iterator_e3e2_ref, op_ne___tree_const_iterator_e556_ref,
    op_ne___tree_const_iterator_e8ab_ref, op_ne___tree_const_iterator_e979_ref, op_ne___tree_const_iterator_ec29_ref,
    op_ne___tree_const_iterator_eebf_ref, op_ne___tree_const_iterator_f790_ref, op_ne___tree_const_iterator_fb22_ref,
    op_ne___tree_const_iterator_feec_ref, op_ne___tree_const_iterator_ff28_ref, op_ne___tree_iterator_02cb_ref,
    op_ne___tree_iterator_0811_ref, op_ne___tree_iterator_178d_ref, op_ne___tree_iterator_1fab_ref,
    op_ne___tree_iterator_21be_ref, op_ne___tree_iterator_2329_ref, op_ne___tree_iterator_2812_ref,
    op_ne___tree_iterator_3d01_ref, op_ne___tree_iterator_3dda_ref, op_ne___tree_iterator_401f_ref,
    op_ne___tree_iterator_41b7_ref, op_ne___tree_iterator_42b5_ref, op_ne___tree_iterator_4424_ref,
    op_ne___tree_iterator_48e7_ref, op_ne___tree_iterator_4a4b_ref, op_ne___tree_iterator_4a96_ref,
    op_ne___tree_iterator_50e4_ref, op_ne___tree_iterator_547e_ref, op_ne___tree_iterator_5588_ref,
    op_ne___tree_iterator_58a7_ref, op_ne___tree_iterator_5a2f_ref, op_ne___tree_iterator_5bfd_ref,
    op_ne___tree_iterator_5d2e_ref, op_ne___tree_iterator_5dd4_ref, op_ne___tree_iterator_6baa_ref,
    op_ne___tree_iterator_6f39_ref, op_ne___tree_iterator_730f_ref, op_ne___tree_iterator_7fcd_ref,
    op_ne___tree_iterator_8364_ref, op_ne___tree_iterator_846b_ref, op_ne___tree_iterator_8a06_ref,
    op_ne___tree_iterator_8dfa_ref, op_ne___tree_iterator_8fad_ref, op_ne___tree_iterator_96fd_ref,
    op_ne___tree_iterator_98de_ref, op_ne___tree_iterator_a2d6_ref, op_ne___tree_iterator_a3f4_ref,
    op_ne___tree_iterator_a60a_ref, op_ne___tree_iterator_a6cd_ref, op_ne___tree_iterator_a7fc_ref,
    op_ne___tree_iterator_a99e_ref, op_ne___tree_iterator_aebf_ref, op_ne___tree_iterator_af71_ref,
    op_ne___tree_iterator_b9ff_ref, op_ne___tree_iterator_bb2d_ref, op_ne___tree_iterator_bdb7_ref,
    op_ne___tree_iterator_be99_ref, op_ne___tree_iterator_cf5f_ref, op_ne___tree_iterator_d05c_ref,
    op_ne___tree_iterator_d127_ref, op_ne___tree_iterator_d174_ref, op_ne___tree_iterator_d237_ref,
    op_ne___tree_iterator_d404_ref, op_ne___tree_iterator_d8a4_ref, op_ne___tree_iterator_db61_ref,
    op_ne___tree_iterator_e025_ref, op_ne___tree_iterator_e782_ref, op_ne___tree_iterator_e942_ref,
    op_ne___tree_iterator_e9f8_ref, op_ne___tree_iterator_f0f7_ref, op_ne___tree_iterator_f3ff_ref,
    op_ne___tree_iterator_f7aa_ref, op_ne___tree_iterator_fc90_ref,
};
use crate::src::copies::lib::__utility::lazy_synth_three_way_comparator::{
    __Cr___lazy_compare_result_less_Isolate_ptr_Isolate_ptr_8a243,
    __Cr___lazy_compare_result_less_Isolate_ptr_Isolate_ptr_b2884,
    __Cr___lazy_synth_three_way_comparator_less_Isolate_ptr_Isolate_ptr_4fe99,
    __Cr___lazy_synth_three_way_comparator_less_Isolate_ptr_Isolate_ptr_9dab8, __lazy_compare_result_0b56,
    __lazy_compare_result_0f8b, __lazy_compare_result_676a, __lazy_compare_result_7659, __lazy_compare_result_8fee,
    __lazy_compare_result_CaptureNameLess_2381, __lazy_compare_result_CaptureNameLess_b279,
    __lazy_compare_result_CaptureNameLess_b747, __lazy_compare_result_CaptureNameLess_f774,
    __lazy_compare_result_ImplComparator_Impl_ptr_Impl_ptr, __lazy_compare_result_OperandAsKeyLess_b843,
    __lazy_compare_result_d5bd, __lazy_compare_result_e0fe, __lazy_compare_result_less_1c47,
    __lazy_compare_result_less_4674, __lazy_compare_result_less_HeapObjectRef_HeapObjectRef,
    __lazy_compare_result_less_Key_Key, __lazy_compare_result_less_Key_Key_Key,
    __lazy_compare_result_less_Label_ptr_Label_ptr, __lazy_compare_result_less_MapRef_MapRef,
    __lazy_compare_result_less_MoveKey_MoveKey, __lazy_compare_result_less_Node_ptr_Node_ptr,
    __lazy_compare_result_less_OpIndex_OpIndex, __lazy_compare_result_less_OpIndex_OpIndex_OpIndex,
    __lazy_compare_result_less_RootIndex_RootIndex, __lazy_compare_result_less_RpoNumber_RpoNumber,
    __lazy_compare_result_less_String16_String16, __lazy_compare_result_less_Tagged_Smi_Tagged_Smi,
    __lazy_compare_result_less_ValueNode_ptr_ValueNode_ptr, __lazy_compare_result_less_Variable_Variable,
    __lazy_compare_result_less_Zone_ptr_Zone_ptr, __lazy_compare_result_less_adac, __lazy_compare_result_less_ae01,
    __lazy_compare_result_less_const_u8_ptr_const_u8_ptr, __lazy_compare_result_less_ebbc,
    __lazy_compare_result_less_f95a, __lazy_compare_result_less_void_ptr_ptr_void_ptr_ptr,
    __lazy_compare_result_less_void_ptr_void_ptr, __lazy_synth_three_way_comparator_6810,
    __lazy_synth_three_way_comparator_7c0f, __lazy_synth_three_way_comparator_7c33,
    __lazy_synth_three_way_comparator_875e, __lazy_synth_three_way_comparator_CaptureNameLess_21b2,
    __lazy_synth_three_way_comparator_CaptureNameLess_23a6, __lazy_synth_three_way_comparator_CaptureNameLess_3c6d,
    __lazy_synth_three_way_comparator_CaptureNameLess_a668,
    __lazy_synth_three_way_comparator_ImplComparator_Impl_ptr_Impl_ptr,
    __lazy_synth_three_way_comparator_OperandAsKeyLess_72e9, __lazy_synth_three_way_comparator_afde,
    __lazy_synth_three_way_comparator_cf86, __lazy_synth_three_way_comparator_e8ae,
    __lazy_synth_three_way_comparator_less_3ab3, __lazy_synth_three_way_comparator_less_7024,
    __lazy_synth_three_way_comparator_less_72ce, __lazy_synth_three_way_comparator_less_7421,
    __lazy_synth_three_way_comparator_less_9755, __lazy_synth_three_way_comparator_less_9b63,
    __lazy_synth_three_way_comparator_less_HeapObjectRef_HeapObjectRef, __lazy_synth_three_way_comparator_less_Key_Key,
    __lazy_synth_three_way_comparator_less_Key_Key_Key, __lazy_synth_three_way_comparator_less_Label_ptr_Label_ptr,
    __lazy_synth_three_way_comparator_less_MapRef_MapRef, __lazy_synth_three_way_comparator_less_MoveKey_MoveKey,
    __lazy_synth_three_way_comparator_less_Node_ptr_Node_ptr, __lazy_synth_three_way_comparator_less_OpIndex_OpIndex,
    __lazy_synth_three_way_comparator_less_OpIndex_OpIndex_OpIndex,
    __lazy_synth_three_way_comparator_less_RootIndex_RootIndex,
    __lazy_synth_three_way_comparator_less_RpoNumber_RpoNumber,
    __lazy_synth_three_way_comparator_less_String16_String16,
    __lazy_synth_three_way_comparator_less_Tagged_Smi_Tagged_Smi,
    __lazy_synth_three_way_comparator_less_ValueNode_ptr_ValueNode_ptr,
    __lazy_synth_three_way_comparator_less_Variable_Variable, __lazy_synth_three_way_comparator_less_Zone_ptr_Zone_ptr,
    __lazy_synth_three_way_comparator_less_c4b8, __lazy_synth_three_way_comparator_less_const_string_const_string,
    __lazy_synth_three_way_comparator_less_const_u8_ptr_const_u8_ptr, __lazy_synth_three_way_comparator_less_d65b,
    __lazy_synth_three_way_comparator_less_e3ed, __lazy_synth_three_way_comparator_less_ef18,
    __lazy_synth_three_way_comparator_less_f64_f64, __lazy_synth_three_way_comparator_less_ff97,
    __lazy_synth_three_way_comparator_less_i32_i32, __lazy_synth_three_way_comparator_less_i32_i32_i32,
    __lazy_synth_three_way_comparator_less_isize_isize,
    __lazy_synth_three_way_comparator_less_string_view_const_string, __lazy_synth_three_way_comparator_less_u32_u32,
    __lazy_synth_three_way_comparator_less_u32_u32_u32, __lazy_synth_three_way_comparator_less_u8_u8,
    __lazy_synth_three_way_comparator_less_usize_usize, __lazy_synth_three_way_comparator_less_usize_usize_usize,
    __lazy_synth_three_way_comparator_less_void_ptr_ptr_void_ptr_ptr,
    __lazy_synth_three_way_comparator_less_void_ptr_void_ptr,
};
use crate::src::copies::lib::__utility::pair::{
    __Cr_pair_0767_10767, __Cr_pair_0a1b_80a1b, __Cr_pair_5efe_85efe, __Cr_pair_Node_ptr_FieldInfo_6e49c,
    __Cr_pair_const_Node_ptr_FieldInfo_6db4b, __Cr_pair_const_Node_ptr_FieldInfo_d297f, get_0_918c, get_1_0691,
    pair_012b, pair_0161, pair_06ce, pair_0809, pair_08b5, pair_0cc9, pair_0e50, pair_12de, pair_1372, pair_1b37,
    pair_1e97, pair_1f5e, pair_1f71, pair_1ffd, pair_242c, pair_252d, pair_25c0, pair_265f, pair_28a1, pair_298f,
    pair_2a61, pair_2ce0, pair_303e, pair_3357, pair_3580, pair_36ac, pair_3821, pair_3839, pair_4378, pair_49af,
    pair_4c09, pair_4d17, pair_4d7e, pair_537f, pair_542e, pair_55a2, pair_569a, pair_593b, pair_5e38, pair_5f05,
    pair_6494, pair_64d8, pair_6a94, pair_6e40, pair_7043, pair_707b, pair_71cf, pair_7720, pair_7a94, pair_7cc8,
    pair_7e41, pair_7e60, pair_7ec6, pair_82a9, pair_82aa, pair_8305, pair_84d4, pair_8664, pair_8881, pair_897a,
    pair_8d4e, pair_8d97, pair_8f96, pair_902a, pair_917a, pair_9d2f, pair_9ec6, pair_InstructionOperand_i32,
    pair_Isolate_ptr_3e0a, pair_Node_ptr_ZoneCompactSet_MapRef, pair_Node_ptr_usize, pair_ParallelMove_ptr_ab7a,
    pair_Zone_ptr_usize, pair_a1bc, pair_a2f2, pair_a41a, pair_ad95, pair_af7f, pair_b27f, pair_b314, pair_b376,
    pair_b505, pair_b5d2, pair_b7a0, pair_bb7b, pair_bc55, pair_c26d, pair_c35d, pair_ca6b, pair_cc80, pair_cce8,
    pair_const_AstRawString_ptr_Entry_ptr, pair_const_BasicBlock_ptr_Node_ptr, pair_const_Impl_ptr_Node_ptr,
    pair_const_Impl_ptr_vector_Node_ptr, pair_const_InstructionOperand_i32, pair_const_Isolate_ptr_HeadAndTail,
    pair_const_Key_5a77, pair_const_Label_ptr_vector_i32, pair_const_MapRef_ZoneVector_MapRef,
    pair_const_MoveKey_Dummy, pair_const_MoveKey_usize, pair_const_Node_ptr_89b7, pair_const_Node_ptr_ba2b,
    pair_const_Node_ptr_c34f, pair_const_Node_ptr_e8ba, pair_const_Node_ptr_f333, pair_const_OpIndex_OpIndex,
    pair_const_OpIndex_de11, pair_const_OpIndex_usize, pair_const_RootIndex_RootConstant_ptr,
    pair_const_RpoNumber_2a84, pair_const_RpoNumber_a982, pair_const_String16_094e, pair_const_String16_BreakpointInfo,
    pair_const_String16_e0de, pair_const_Tagged_Smi_u32, pair_const_TopLevelLiveRange_ptr_Vote,
    pair_const_TopLevelLiveRange_ptr_i32, pair_const_ValueNode_ptr_NodeUse, pair_const_ValueNode_ptr_Range,
    pair_const_Variable_Node_ptr, pair_const_Vector_const_u32_Tree_ptr, pair_const_Zone_ptr_usize, pair_const_f64_u32,
    pair_const_f64_unique_ptr_Task, pair_const_i32_5ad5, pair_const_i32_7628, pair_const_i32_BasicBlock_ptr,
    pair_const_i32_CaseClause_ptr, pair_const_i32_ContextScopeInfo, pair_const_i32_Environment_ptr,
    pair_const_i32_Handle_Script, pair_const_i32_InductionVariable_ptr, pair_const_i32_Int32Constant_ptr,
    pair_const_i32_JumpInfo, pair_const_i32_OsrScopeState, pair_const_i32_PerContextData,
    pair_const_i32_PhiMapValue_ptr, pair_const_i32_Segment, pair_const_i32_SmiConstant_ptr, pair_const_i32_cd36,
    pair_const_i32_cecd, pair_const_i32_i32, pair_const_i32_unordered_set_i32, pair_const_isize_649c,
    pair_const_isize_IntPtrConstant_ptr, pair_const_pair_i32_String16_f64, pair_const_pair_i32_String16_i32,
    pair_const_pair_isize_isize_i32, pair_const_pair_usize_usize_bool, pair_const_pair_usize_usize_u32,
    pair_const_string_MeasureUnit, pair_const_string_OrderedStats, pair_const_string_PhaseStats,
    pair_const_string_const_string, pair_const_string_d470, pair_const_string_efc8, pair_const_string_pair_usize_usize,
    pair_const_string_unique_ptr_Calendar, pair_const_u32_4915, pair_const_u32_6641,
    pair_const_u32_CompilationPriority, pair_const_u32_MovableLabel, pair_const_u32_NameMap,
    pair_const_u32_NodeObservation_ptr, pair_const_u32_Uint32Constant_ptr, pair_const_u32_WireBytesRef,
    pair_const_u32_bool, pair_const_u32_e47d, pair_const_u32_i32, pair_const_u32_string, pair_const_u32_u32,
    pair_const_u32_vector_UniqueArray_i8, pair_const_u32_vector_pair_u32_u8, pair_const_u8_ptr_5332, pair_const_u8_u8,
    pair_const_usize_013f, pair_const_usize_0dee, pair_const_usize_70c8, pair_const_usize_CodeEntryMapInfo,
    pair_const_usize_Float64Constant_ptr, pair_const_usize_HeapConstant_ptr, pair_const_usize_JitAllocation,
    pair_const_usize_JitPage_ptr, pair_const_usize_RangeStack, pair_const_usize_WasmCodePointer,
    pair_const_usize_WasmCode_ptr, pair_const_usize_i32, pair_const_usize_u32, pair_const_usize_unique_ptr_WasmCode,
    pair_const_void_ptr_HeadAndTail, pair_const_void_ptr_ptr_u8_ptr, pair_d1c9, pair_d27b, pair_d44d, pair_d545,
    pair_d632, pair_d660, pair_d741, pair_d755, pair_da25, pair_dea0, pair_e054, pair_e157, pair_e197, pair_e2bc,
    pair_ea04, pair_ee4d, pair_f221, pair_f45c, pair_f4f5, pair_f571, pair_f590, pair_f73c, pair_f75d, pair_fa6c,
    pair_fdb2, pair_ff57, pair_ffa6, pair_ffea, pair_i32_PhiMapValue_ptr, pair_i32_String16, pair_isize_isize,
    pair_pair_isize_isize_i32, pair_string_OrderedStats, pair_string_PhaseStats, pair_u32_NameMap,
    pair_u32_WireBytesRef, pair_u32_i32, pair_u32_u32, pair_usize_6e67, pair_usize_i32,
};
use crate::src::copies::lib::__utility::swap::swap_less_usize;
use crate::src::copies::lib::__vector::vector::{
    __Cr_vector_Node_ptr_6063a, vector_i32, vector_pair_u32_CallTargetVector, vector_pair_u32_u8,
};
use crate::src::copies::lib::tuple::{
    __Cr_forward_as_tuple_BasicBlock_ptr_ref_BasicBlock_ptr_ref_1154_9effe,
    __Cr_forward_as_tuple_InlinedAllocation_ptr_ref_InlinedAllocation_ptr_ref_1154_3b1a4,
    __Cr_forward_as_tuple_Isolate_ptr_ref_Isolate_ptr_ref_1154_59bd3, __Cr_forward_as_tuple_i32_ref_i32_ref_1154_3ff6e,
    __Cr_forward_as_tuple_usize_ref_usize_ref_1154_19b4e, forward_as_tuple_Capture_ptr_ref,
    forward_as_tuple_Impl_ptr_ref, forward_as_tuple_InstructionOperand_ref, forward_as_tuple_Label_ptr_ref,
    forward_as_tuple_Node_ptr_ref, forward_as_tuple_OpIndex_ref, forward_as_tuple_RpoNumber,
    forward_as_tuple_RpoNumber_ref, forward_as_tuple_String16_ref, forward_as_tuple_Tagged_Smi_ref,
    forward_as_tuple_TopLevelLiveRange_ptr_ref, forward_as_tuple_ZoneList_i32_ptr, forward_as_tuple_Zone_ptr,
    forward_as_tuple_const_string, forward_as_tuple_f64, forward_as_tuple_f64_ref, forward_as_tuple_i32,
    forward_as_tuple_pair_i32_String16, forward_as_tuple_pair_usize_usize, forward_as_tuple_pair_usize_usize_ref,
    forward_as_tuple_string_ref, forward_as_tuple_u32, forward_as_tuple_u32_ref, forward_as_tuple_usize,
    tuple_SlotKind_i32_const_void_ptr,
};
use crate::src::copies::lib::unordered_set::unordered_set_i32;
use crate::src::handles::handles::Handle_Script;
use crate::src::heap::base::stack::Stack_Segment;
use crate::src::heap::cppgc_internal::page_memory::PageMemoryRegion;
use crate::src::inspector::injected_script::InjectedScript_ProtocolPromiseHandler;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::v8_console_message::V8ConsoleMessageStorage_PerContextData;
use crate::src::inspector::v8_debugger_agent_impl::V8DebuggerAgentImpl_BreakpointInfo;
use crate::src::inspector::v8_inspector_session_impl::V8InspectorSessionImpl;
use crate::src::maglev::maglev_graph_builder::MaglevGraphBuilder_OsrPrewalk_OsrScopeState;
use crate::src::maglev::maglev_ir::{
    Float64Constant, HeapConstant, HoleyFloat64Constant, InlinedAllocation, Int32Constant, IntPtrConstant,
    RootConstant, SmiConstant, TaggedIndexConstant, TrustedConstant, Uint32Constant, ValueNode,
};
use crate::src::maglev::maglev_pre_regalloc_codegen_processors::LiveRangeAndNextUseProcessor_NodeUse;
use crate::src::maglev::maglev_range::Range;
use crate::src::objects::tagged::Tagged_Smi;
use crate::src::parsing::import_attributes::ImportAttributesKeyComparer;
use crate::src::profiler::profile_generator::InstructionStreamMap_CodeEntryMapInfo;
use crate::src::regexp::regexp_ast::{Capture, CharacterClassStringLess, Tree};
use crate::src::regexp::regexp_parser::{
    ParserImpl_u16_0_CaptureNameLess, ParserImpl_u16_1_CaptureNameLess, ParserImpl_u8_0_CaptureNameLess,
    ParserImpl_u8_1_CaptureNameLess,
};
use crate::src::roots::roots::RootIndex;
use crate::src::runtime::runtime_test_wasm::WasmCompileControls;
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::src::wasm::wasm_engine::NativeModuleCache_Key;
use crate::src::wasm::wasm_module::CompilationPriority;
use crate::src::zone::zone::{Zone, ZoneObject};
use crate::src::zone::zone_allocator::{
    ZoneAllocator_039b, ZoneAllocator_04bd, ZoneAllocator_399b, ZoneAllocator_3cb0, ZoneAllocator_415e,
    ZoneAllocator_4765, ZoneAllocator_47cc, ZoneAllocator_5099, ZoneAllocator_523c, ZoneAllocator_5776,
    ZoneAllocator_5c3c, ZoneAllocator_62fd, ZoneAllocator_6874, ZoneAllocator_6a40, ZoneAllocator_6b34,
    ZoneAllocator_6d3c, ZoneAllocator_70a8, ZoneAllocator_70c4, ZoneAllocator_808d, ZoneAllocator_8b99,
    ZoneAllocator_8e04, ZoneAllocator_8e0b, ZoneAllocator_8e37, ZoneAllocator_94c0, ZoneAllocator_9c54,
    ZoneAllocator_9f78, ZoneAllocator_a1d1, ZoneAllocator_a91e, ZoneAllocator_b844, ZoneAllocator_c355,
    ZoneAllocator_cd4e, ZoneAllocator_d02e, ZoneAllocator_d349, ZoneAllocator_dcaa, ZoneAllocator_e4eb,
    ZoneAllocator_e599, ZoneAllocator_e7ae, ZoneAllocator_eaf6, ZoneAllocator_f01c, ZoneAllocator_fa75,
    ZoneAllocator_ff56, ZoneAllocator_pair_const_MoveKey_Dummy, ZoneAllocator_pair_const_MoveKey_usize,
    ZoneAllocator_pair_const_OpIndex_usize, ZoneAllocator_pair_const_Tagged_Smi_u32,
    ZoneAllocator_pair_const_ValueNode_ptr_Range, ZoneAllocator_pair_const_Variable_Node_ptr,
    ZoneAllocator_pair_const_f64_u32, ZoneAllocator_pair_const_i32_BasicBlock_ptr,
    ZoneAllocator_pair_const_i32_ContextScopeInfo, ZoneAllocator_pair_const_i32_Environment_ptr,
    ZoneAllocator_pair_const_i32_Int32Constant_ptr, ZoneAllocator_pair_const_i32_OsrScopeState,
    ZoneAllocator_pair_const_i32_PhiMapValue_ptr, ZoneAllocator_pair_const_i32_SmiConstant_ptr,
    ZoneAllocator_pair_const_i32_i32, ZoneAllocator_pair_const_u32_MovableLabel, ZoneAllocator_pair_const_u32_bool,
    internal_ZoneAllocator_92e6_e92e6, internal_ZoneAllocator_pair_const_Node_ptr_FieldInfo_3214d,
    internal_ZoneAllocator_pair_const_Node_ptr_FieldInfo_d0dfd,
};
use crate::src::zone::zone_compact_set::ZoneCompactSet_MapRef;
use crate::src::zone::zone_containers::ZoneMap_i32_BasicBlock_ptr;
use crate::src::zone::zone_list::ZoneList_i32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_const_string_3438 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_const_string_f21e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_const_u8_ptr_d6f8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_const_u8_ptr_f21f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_180b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_dde4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_fe28 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_5302 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_c6e9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_void_ptr_ptr_2ec4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_void_ptr_ptr_7f4f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_f64_6a9c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_f64_pair_const_f64_u32_less_f64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_f64_pair_const_f64_u32_less {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_edf9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_2fa5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_c615 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_pair_const_i32_Segment_less {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_pair_const_i32_i32_less_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_pair_const_i32_i32_less {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_55cb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_8e4f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_5747 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_b6d2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_b0e4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_749e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_b5cc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_pair_const_i32_JumpInfo_less {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_658e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_2bbf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_de4e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_9473 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_d0bc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_74e2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_5495 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_b76b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_0ead {
    pub _empty: u8,
}

impl __map_value_compare_i32_0ead {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, mut p1: Self) -> *mut Self {
        less_i32::__Cr_op_assign_less_i32_ref_843cc(this as *mut less_i32, *(&raw mut p1 as *mut less_i32));
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_984d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_44ca {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_580c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_5f2c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_72c5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_7ed2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_a15e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_7e34 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_b74a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_241a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_226a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_9227 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_d844 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_d5c7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_ff67 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_isize_5038 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_isize_84b0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_isize_f214 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_isize_3fd1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_ddad {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_2142 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_f779 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_3043 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_pair_isize_isize_a178 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_pair_isize_isize_db8e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_pair_usize_usize_4e11 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_pair_usize_usize_9346 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_pair_usize_usize_002d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_pair_usize_usize_0008 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_aca3 {
    pub _empty: u8,
}

impl __map_value_compare_aca3 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, mut p1: Self) -> *mut Self {
        less_pair_Node_ptr_usize::op_assign(
            this as *mut less_pair_Node_ptr_usize,
            *(&raw mut p1 as *mut less_pair_Node_ptr_usize),
        );
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_eac0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_4dad {
    pub _empty: u8,
}

impl __map_value_compare_4dad {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, mut p1: Self) -> *mut Self {
        less_pair_Node_ptr_usize::op_assign(
            this as *mut less_pair_Node_ptr_usize,
            *(&raw mut p1 as *mut less_pair_Node_ptr_usize),
        );
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_e873 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_7bdf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_986c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_b18e {
    pub _empty: u8,
}

impl __map_value_compare_string_a718 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, mut p1: Self) -> *mut Self {
        less_string::__Cr_op_assign_less_string_ref_42fd2(this as *mut less_string, *(&raw mut p1 as *mut less_string));
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_c961 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_1227 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_d562 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_627b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_7a73 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_19b6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_8e92 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_9385 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_58b3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_dfac {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_dbf7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_a8c2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_u8_pair_const_u8_u8_less_u8 {
    pub _empty: u8,
}

impl __map_value_compare_u8_pair_const_u8_u8_less_u8 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, mut p1: Self) -> *mut Self {
        less_u8::op_assign(this as *mut less_u8, *(&raw mut p1 as *mut less_u8));
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_u8_pair_const_u8_u8_less {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_u32_pair_const_u32_bool_less_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_u32_pair_const_u32_bool_less {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_u32_pair_const_u32_i32_less_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_u32_pair_const_u32_i32_less {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_u32_2521 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_u32_pair_const_u32_string_less {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_u32_731c {
    pub _empty: u8,
}

impl __map_value_compare_u32_731c {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, mut p1: Self) -> *mut Self {
        less_u32::__Cr_op_assign_less_u32_ref_b3975(this as *mut less_u32, *(&raw mut p1 as *mut less_u32));
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_u32_8433 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_u32_88bb {
    pub _empty: u8,
}

impl __map_value_compare_u32_88bb {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, mut p1: Self) -> *mut Self {
        less_u32::__Cr_op_assign_less_u32_ref_b3975(this as *mut less_u32, *(&raw mut p1 as *mut less_u32));
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_u32_b776 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_u32_88e2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_u32_c43e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_u32_pair_const_u32_u32_less_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_u32_pair_const_u32_u32_less {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_u32_026d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_u32_59e3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_u32_450c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_u32_e5ba {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_u32_3056 {
    pub _empty: u8,
}

impl __map_value_compare_u32_3056 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, mut p1: Self) -> *mut Self {
        less_u32::__Cr_op_assign_less_u32_ref_a6405(this as *mut less_u32, *(&raw mut p1 as *mut less_u32));
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_u32_47bc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_u32_aa33 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_u32_bf5c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_u32_767e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_u32_1de1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_u32_b15f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_u32_pair_const_u32_NameMap_less {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_u32_8540 {
    pub _empty: u8,
}

impl __map_value_compare_u32_8540 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, mut p1: Self) -> *mut Self {
        less_u32::__Cr_op_assign_less_u32_ref_b3975(this as *mut less_u32, *(&raw mut p1 as *mut less_u32));
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_u32_a98f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_u32_0f89 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_u32_40a2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_usize_76fd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_usize_pair_const_usize_i32_less {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_usize_a3ba {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_usize_8b61 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_usize_1003 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_usize_842e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_usize_cbf3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_usize_d1f2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_usize_e4e9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_usize_pair_const_usize_u32_less {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_usize_c96a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_usize_2412 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_usize_1453 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_usize_35e0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_usize_564f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_usize_e9ea {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_usize_0939 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_usize_a947 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_usize_116c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_usize_9af6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_usize_bf4e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_usize_d3a9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_usize_72b6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_usize_d03d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_usize_66a1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_usize_57cc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_usize_e4af {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_usize_dd84 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_usize_eca2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_Isolate_ptr_2429 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_Isolate_ptr_9118 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_Isolate_ptr_3ead {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_Isolate_ptr_6182 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_Vector_const_u32_3f02 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_Isolate_ptr_6a27 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_Isolate_ptr_ebe2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_Label_ptr_2af6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_Label_ptr_f92a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_RootIndex_b159 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_RootIndex_32e9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_Tagged_Smi_21f5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_Tagged_Smi_b8ab {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_Zone_ptr_a736 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_Zone_ptr_238a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_ZoneObject_ptr_b853 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_ZoneObject_ptr_80f5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_MoveKey_ac94 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_MoveKey_a93b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_MoveKey_4318 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_MoveKey_1410 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_BasicBlock_ptr_b605 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_BasicBlock_ptr_5259 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_Impl_ptr_dfb2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_Impl_ptr_3c7b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_HeapObjectRef_6d76 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_HeapObjectRef_d714 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_HeapObjectRef_5529 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_HeapObjectRef_29c2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_99d8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_8202 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_ae32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_594b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_MapRef_69f3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_MapRef_5314 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_Node_ptr_6984 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_Node_ptr_79f7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_Node_ptr_aeb9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_Node_ptr_4544 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_Node_ptr_5407 {
    pub _empty: u8,
}

impl __map_value_compare_Node_ptr_5407 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, mut p1: Self) -> *mut Self {
        less_Node_ptr::op_assign(this as *mut less_Node_ptr, *(&raw mut p1 as *mut less_Node_ptr));
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_Node_ptr_c2bd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_Node_ptr_300a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_Node_ptr_8d02 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_Node_ptr_fd35 {
    pub _empty: u8,
}

impl __map_value_compare_Node_ptr_fd35 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, mut p1: Self) -> *mut Self {
        less_Node_ptr::op_assign(this as *mut less_Node_ptr, *(&raw mut p1 as *mut less_Node_ptr));
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_Node_ptr_1fb5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_Node_ptr_68d1 {
    pub _empty: u8,
}

impl __map_value_compare_Node_ptr_68d1 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, mut p1: Self) -> *mut Self {
        less_Node_ptr::op_assign(this as *mut less_Node_ptr, *(&raw mut p1 as *mut less_Node_ptr));
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_Node_ptr_c868 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_RpoNumber_24e5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_RpoNumber_f203 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_RpoNumber_ca10 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_RpoNumber_9b9c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_5165 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_4410 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_b63c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_10ec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_c40b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_efad {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_f607 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_Variable_b6d2 {
    pub _empty: u8,
}

impl __map_value_compare_Variable_b6d2 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, mut p1: Self) -> *mut Self {
        less_Variable::op_assign(this as *mut less_Variable, *(&raw mut p1 as *mut less_Variable));
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_Variable_76ac {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_OpIndex_cade {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_OpIndex_756b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_OpIndex_569c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_OpIndex_3734 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_OpIndex_c9b7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_OpIndex_166f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_1a96 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_c8df {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_ValueNode_ptr_88fe {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_ValueNode_ptr_cfce {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_ValueNode_ptr_e8f6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_ValueNode_ptr_6497 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_ValueNode_ptr_265f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_ValueNode_ptr_83e5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_Capture_ptr_ab2b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_Capture_ptr_c936 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_Capture_ptr_b678 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_Capture_ptr_1b9d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_Key_1ffc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_Key_c004 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_String16_d590 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_String16_25e0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_String16_b11b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_String16_bcbc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_String16_d1f7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_String16_1171 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_void_ptr_7be6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_void_ptr_5220 {
    pub _empty: u8,
}

impl __map_value_compare_const_u8_ptr_f21f {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_dde4 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_void_ptr_ptr_7f4f {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_f64_pair_const_f64_u32_less {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_2fa5 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_pair_const_i32_Segment_less {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_pair_const_i32_i32_less {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_8e4f {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_b6d2 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_749e {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_pair_const_i32_JumpInfo_less {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_2bbf {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_9473 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_74e2 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_b76b {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_984d {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_580c {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_72c5 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_a15e {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_b74a {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_226a {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_d844 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_ff67 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_isize_84b0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_isize_3fd1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_2142 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_3043 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_pair_isize_isize_db8e {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_pair_usize_usize_9346 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_pair_usize_usize_0008 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_eac0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_e873 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_b18e {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_d2b3 {
    #[inline]
    pub unsafe fn __Cr_new_05219() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_1227 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_627b {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_19b6 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_2888 {
    #[inline]
    pub unsafe fn __Cr_new_f139f() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_9385 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_dfac {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_a8c2 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_u8_pair_const_u8_u8_less {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_u32_pair_const_u32_bool_less {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_u32_pair_const_u32_i32_less {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_u32_pair_const_u32_string_less {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_u32_8433 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_u32_b776 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_u32_c43e {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_u32_pair_const_u32_u32_less {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_u32_59e3 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_u32_e5ba {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_u32_47bc {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_u32_bf5c {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_u32_1de1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_u32_pair_const_u32_NameMap_less {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_u32_a98f {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_u32_40a2 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_usize_pair_const_usize_i32_less {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_usize_8b61 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_usize_842e {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_usize_d1f2 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_usize_pair_const_usize_u32_less {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_usize_2412 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_usize_35e0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_usize_0939 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_usize_116c {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_usize_bf4e {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_usize_72b6 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_usize_66a1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_usize_e4af {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_usize_eca2 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_Isolate_ptr_9118 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_Isolate_ptr_6182 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_Isolate_ptr_ebe2 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_Label_ptr_f92a {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_RootIndex_32e9 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_Tagged_Smi_b8ab {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_Zone_ptr_238a {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_ZoneObject_ptr_80f5 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_MoveKey_a93b {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_MoveKey_1410 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_BasicBlock_ptr_5259 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_HeapObjectRef_d714 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_HeapObjectRef_29c2 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_8202 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_MapRef_5314 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_Node_ptr_79f7 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_Node_ptr_4544 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_Node_ptr_c2bd {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_Node_ptr_8d02 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_Node_ptr_1fb5 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_Node_ptr_c868 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_RpoNumber_f203 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_RpoNumber_9b9c {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_4410 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_c40b {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_f607 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_Variable_76ac {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_OpIndex_756b {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_OpIndex_3734 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_OpIndex_166f {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_c8df {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_ValueNode_ptr_cfce {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_ValueNode_ptr_6497 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_ValueNode_ptr_83e5 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_Key_c004 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_String16_25e0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_String16_bcbc {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_String16_1171 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_void_ptr_5220 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_const_string_3438 {
    #[inline]
    pub unsafe fn new(__c: less) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_const_string_f21e {
    #[inline]
    pub unsafe fn new(__c: less) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_const_u8_ptr_d6f8 {
    #[inline]
    pub unsafe fn new(__c: less_const_u8_ptr) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_180b {
    #[inline]
    pub unsafe fn new(__c: less_const_AstRawString_ptr) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_fe28 {
    #[inline]
    pub unsafe fn new(__c: SourceTextModuleDescriptor_AstRawStringComparer) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_5302 {
    #[inline]
    pub unsafe fn new(__c: ImportAttributesKeyComparer) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_c6e9 {
    #[inline]
    pub unsafe fn new(__c: SourceTextModuleDescriptor_AstRawStringComparer) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_void_ptr_ptr_2ec4 {
    #[inline]
    pub unsafe fn new(__c: less_void_ptr_ptr) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_f64_6a9c {
    #[inline]
    pub unsafe fn new(__c: less_f64) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_f64_pair_const_f64_u32_less_f64 {
    #[inline]
    pub unsafe fn new(__c: less_f64) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_edf9 {
    #[inline]
    pub unsafe fn new(__c: less_i32) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_c615 {
    #[inline]
    pub unsafe fn new(__c: less_i32) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_pair_const_i32_i32_less_i32 {
    #[inline]
    pub unsafe fn new(__c: less_i32) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_55cb {
    #[inline]
    pub unsafe fn new(__c: less_i32) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_5747 {
    #[inline]
    pub unsafe fn new(__c: less_i32) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_b0e4 {
    #[inline]
    pub unsafe fn new(__c: less_i32) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_b5cc {
    #[inline]
    pub unsafe fn new(__c: less_i32) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_658e {
    #[inline]
    pub unsafe fn new(__c: less_i32) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_de4e {
    #[inline]
    pub unsafe fn new(__c: less_i32) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_d0bc {
    #[inline]
    pub unsafe fn new(__c: less_i32) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_5495 {
    #[inline]
    pub unsafe fn new(__c: less_i32) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_0ead {
    #[inline]
    pub unsafe fn new(__c: less_i32) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_44ca {
    #[inline]
    pub unsafe fn new(__c: less_i32) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_5f2c {
    #[inline]
    pub unsafe fn new(__c: less_i32) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_7ed2 {
    #[inline]
    pub unsafe fn new(__c: less_i32) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_7e34 {
    #[inline]
    pub unsafe fn new(__c: less_i32) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_241a {
    #[inline]
    pub unsafe fn new(__c: less_i32) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_9227 {
    #[inline]
    pub unsafe fn new(__c: less_i32) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_d5c7 {
    #[inline]
    pub unsafe fn new(__c: less_i32) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_isize_5038 {
    #[inline]
    pub unsafe fn new(__c: less_isize) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_isize_f214 {
    #[inline]
    pub unsafe fn new(__c: less_isize) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_ddad {
    #[inline]
    pub unsafe fn new(__c: less_pair_i32_String16) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_f779 {
    #[inline]
    pub unsafe fn new(__c: less_pair_i32_String16) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_pair_isize_isize_a178 {
    #[inline]
    pub unsafe fn new(__c: less_pair_isize_isize) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_pair_usize_usize_002d {
    #[inline]
    pub unsafe fn new(__c: less_pair_usize_usize) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_aca3 {
    #[inline]
    pub unsafe fn new(__c: less_pair_Node_ptr_usize) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_4dad {
    #[inline]
    pub unsafe fn new(__c: less_pair_Node_ptr_usize) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_7bdf {
    #[inline]
    pub unsafe fn new(__c: DelayedInsertionMapCompare) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_986c {
    #[inline]
    pub unsafe fn new(__c: less_string) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_a718 {
    #[inline]
    pub unsafe fn __Cr_new_less_string_943ba(__c: less_string) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_c961 {
    #[inline]
    pub unsafe fn new(__c: less_string) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_d562 {
    #[inline]
    pub unsafe fn new(__c: less_string) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_7a73 {
    #[inline]
    pub unsafe fn new(__c: less_string) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_5332 {
    #[inline]
    pub unsafe fn __Cr_new_less_string_826ff(__c: less_string) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_8e92 {
    #[inline]
    pub unsafe fn new(__c: less_string) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_58b3 {
    #[inline]
    pub unsafe fn new(__c: less_string) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_dbf7 {
    #[inline]
    pub unsafe fn new(__c: less_4dbe) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_u8_pair_const_u8_u8_less_u8 {
    #[inline]
    pub unsafe fn new(__c: less_u8) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_u32_pair_const_u32_bool_less_u32 {
    #[inline]
    pub unsafe fn new(__c: less_u32) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_u32_pair_const_u32_i32_less_u32 {
    #[inline]
    pub unsafe fn new(__c: less_u32) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_u32_2521 {
    #[inline]
    pub unsafe fn new(__c: less_u32) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_u32_731c {
    #[inline]
    pub unsafe fn new(__c: less_u32) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_u32_88bb {
    #[inline]
    pub unsafe fn new(__c: less_u32) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_u32_88e2 {
    #[inline]
    pub unsafe fn new(__c: less_u32) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_u32_pair_const_u32_u32_less_u32 {
    #[inline]
    pub unsafe fn new(__c: less_u32) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_u32_026d {
    #[inline]
    pub unsafe fn new(__c: less_u32) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_u32_450c {
    #[inline]
    pub unsafe fn new(__c: less_u32) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_u32_3056 {
    #[inline]
    pub unsafe fn new(__c: less_u32) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_u32_aa33 {
    #[inline]
    pub unsafe fn new(__c: less_u32) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_u32_767e {
    #[inline]
    pub unsafe fn new(__c: less_u32) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_u32_b15f {
    #[inline]
    pub unsafe fn new(__c: less_u32) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_u32_8540 {
    #[inline]
    pub unsafe fn new(__c: less_u32) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_u32_0f89 {
    #[inline]
    pub unsafe fn new(__c: less_u32) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_usize_76fd {
    #[inline]
    pub unsafe fn new(__c: less_usize) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_usize_a3ba {
    #[inline]
    pub unsafe fn new(__c: less_usize) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_usize_1003 {
    #[inline]
    pub unsafe fn new(__c: less_usize) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_usize_cbf3 {
    #[inline]
    pub unsafe fn new(__c: less_usize) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_usize_e4e9 {
    #[inline]
    pub unsafe fn new(__c: less_usize) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_usize_c96a {
    #[inline]
    pub unsafe fn new(__c: less_usize) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_usize_1453 {
    #[inline]
    pub unsafe fn new(__c: less_usize) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_usize_564f {
    #[inline]
    pub unsafe fn new(__c: less_usize) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_usize_e9ea {
    #[inline]
    pub unsafe fn new(__c: less_usize) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_usize_a947 {
    #[inline]
    pub unsafe fn new(__c: less_usize) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_usize_9af6 {
    #[inline]
    pub unsafe fn new(__c: less_usize) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_usize_d3a9 {
    #[inline]
    pub unsafe fn new(__c: less_usize) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_usize_d03d {
    #[inline]
    pub unsafe fn new(__c: less_usize) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_usize_57cc {
    #[inline]
    pub unsafe fn new(__c: less_usize) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_usize_dd84 {
    #[inline]
    pub unsafe fn new(__c: less_usize) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_Isolate_ptr_2429 {
    #[inline]
    pub unsafe fn new(__c: __Cr_less_Isolate_ptr_e452a) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_Isolate_ptr_3ead {
    #[inline]
    pub unsafe fn new(__c: __Cr_less_Isolate_ptr_e452a) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_Vector_const_u32_3f02 {
    #[inline]
    pub unsafe fn new(__c: CharacterClassStringLess) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_Isolate_ptr_6a27 {
    #[inline]
    pub unsafe fn new(__c: __Cr_less_Isolate_ptr_394ff) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_Label_ptr_2af6 {
    #[inline]
    pub unsafe fn new(__c: less_Label_ptr) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_RootIndex_b159 {
    #[inline]
    pub unsafe fn new(__c: less_RootIndex) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_Tagged_Smi_21f5 {
    #[inline]
    pub unsafe fn new(__c: less_Tagged_Smi) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_Zone_ptr_a736 {
    #[inline]
    pub unsafe fn new(__c: less_Zone_ptr) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_ZoneObject_ptr_b853 {
    #[inline]
    pub unsafe fn new(__c: less_ZoneObject_ptr) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_MoveKey_ac94 {
    #[inline]
    pub unsafe fn new(__c: less_MoveKey) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_MoveKey_4318 {
    #[inline]
    pub unsafe fn new(__c: less_MoveKey) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_BasicBlock_ptr_b605 {
    #[inline]
    pub unsafe fn new(__c: __Cr_less_BasicBlock_ptr_c71eb) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_Impl_ptr_dfb2 {
    #[inline]
    pub unsafe fn new(__c: CodeAssemblerVariable_ImplComparator) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_Impl_ptr_3c7b {
    #[inline]
    pub unsafe fn new(__c: CodeAssemblerVariable_ImplComparator) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_HeapObjectRef_6d76 {
    #[inline]
    pub unsafe fn new(__c: less_HeapObjectRef) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_HeapObjectRef_5529 {
    #[inline]
    pub unsafe fn new(__c: less_HeapObjectRef) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_99d8 {
    #[inline]
    pub unsafe fn new(__c: less_InstructionOperand_ptr) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_ae32 {
    #[inline]
    pub unsafe fn new(__c: OperandAsKeyLess) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_594b {
    #[inline]
    pub unsafe fn new(__c: OperandAsKeyLess) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_MapRef_69f3 {
    #[inline]
    pub unsafe fn new(__c: less_MapRef) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_Node_ptr_6984 {
    #[inline]
    pub unsafe fn new(__c: less_Node_ptr) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_Node_ptr_aeb9 {
    #[inline]
    pub unsafe fn new(__c: less_Node_ptr) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_Node_ptr_5407 {
    #[inline]
    pub unsafe fn new(__c: less_Node_ptr) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_Node_ptr_300a {
    #[inline]
    pub unsafe fn new(__c: less_Node_ptr) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_Node_ptr_fd35 {
    #[inline]
    pub unsafe fn new(__c: less_Node_ptr) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_Node_ptr_68d1 {
    #[inline]
    pub unsafe fn new(__c: less_Node_ptr) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_RpoNumber_24e5 {
    #[inline]
    pub unsafe fn new(__c: less_RpoNumber) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_RpoNumber_ca10 {
    #[inline]
    pub unsafe fn new(__c: less_RpoNumber) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_5165 {
    #[inline]
    pub unsafe fn new(__c: less_TopLevelLiveRange_ptr) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_b63c {
    #[inline]
    pub unsafe fn new(__c: LinearScanAllocator_ComputeStateFromManyPredecessors_TopLevelLiveRangeComparator) -> Self {
        Self { _empty: 0 }
    }
}

impl __map_value_compare_10ec {
    #[inline]
    pub unsafe fn new(__c: less_TopLevelLiveRange_ptr) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_efad {
    #[inline]
    pub unsafe fn new(__c: less_TopLevelLiveRange_ptr) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_Variable_b6d2 {
    #[inline]
    pub unsafe fn new(__c: less_Variable) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_OpIndex_cade {
    #[inline]
    pub unsafe fn new(__c: less_OpIndex) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_OpIndex_569c {
    #[inline]
    pub unsafe fn new(__c: less_OpIndex) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_OpIndex_c9b7 {
    #[inline]
    pub unsafe fn new(__c: less_OpIndex) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_1a96 {
    #[inline]
    pub unsafe fn new(__c: less_InlinedAllocation_ptr) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_ValueNode_ptr_88fe {
    #[inline]
    pub unsafe fn new(__c: less_ValueNode_ptr) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_ValueNode_ptr_e8f6 {
    #[inline]
    pub unsafe fn new(__c: less_ValueNode_ptr) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_ValueNode_ptr_265f {
    #[inline]
    pub unsafe fn new(__c: less_ValueNode_ptr) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_Capture_ptr_ab2b {
    #[inline]
    pub unsafe fn new(__c: ParserImpl_u8_0_CaptureNameLess) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_Capture_ptr_c936 {
    #[inline]
    pub unsafe fn new(__c: ParserImpl_u8_1_CaptureNameLess) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_Capture_ptr_b678 {
    #[inline]
    pub unsafe fn new(__c: ParserImpl_u16_0_CaptureNameLess) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_Capture_ptr_1b9d {
    #[inline]
    pub unsafe fn new(__c: ParserImpl_u16_1_CaptureNameLess) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_Key_1ffc {
    #[inline]
    pub unsafe fn new(__c: less_Key) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_String16_d590 {
    #[inline]
    pub unsafe fn new(__c: less_String16) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_String16_b11b {
    #[inline]
    pub unsafe fn new(__c: less_String16) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_String16_d1f7 {
    #[inline]
    pub unsafe fn new(__c: less_String16) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_void_ptr_7be6 {
    #[inline]
    pub unsafe fn new(__c: less_void_ptr) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_const_string_3438 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_const_string_f21e {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_const_u8_ptr_d6f8 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less_const_u8_ptr { this as *const less_const_u8_ptr }
}

impl __map_value_compare_const_u8_ptr_f21f {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_dde4 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_fe28 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const SourceTextModuleDescriptor_AstRawStringComparer {
        this as *const SourceTextModuleDescriptor_AstRawStringComparer
    }
}

impl __map_value_compare_5302 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const ImportAttributesKeyComparer {
        this as *const ImportAttributesKeyComparer
    }
}

impl __map_value_compare_c6e9 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const SourceTextModuleDescriptor_AstRawStringComparer {
        this as *const SourceTextModuleDescriptor_AstRawStringComparer
    }
}

impl __map_value_compare_void_ptr_ptr_2ec4 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less_void_ptr_ptr { this as *const less_void_ptr_ptr }
}

impl __map_value_compare_void_ptr_ptr_7f4f {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_f64_pair_const_f64_u32_less {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_i32_2fa5 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_i32_pair_const_i32_Segment_less {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_i32_pair_const_i32_i32_less_i32 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less_i32 { this as *const less_i32 }
}

impl __map_value_compare_i32_pair_const_i32_i32_less {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_i32_8e4f {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_i32_b6d2 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_i32_749e {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_i32_pair_const_i32_JumpInfo_less {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_i32_2bbf {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_i32_9473 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_i32_74e2 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_i32_b76b {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_i32_984d {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_i32_580c {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_i32_72c5 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_i32_a15e {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_i32_b74a {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_i32_226a {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_i32_d844 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_i32_ff67 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_isize_84b0 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_isize_3fd1 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_2142 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_3043 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_pair_isize_isize_db8e {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_pair_usize_usize_9346 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_pair_usize_usize_0008 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_eac0 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_e873 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_7bdf {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const DelayedInsertionMapCompare {
        this as *const DelayedInsertionMapCompare
    }
}

impl __map_value_compare_string_b18e {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_string_d2b3 {
    #[inline]
    pub unsafe fn __Cr_key_comp_const_aab4c(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_string_1227 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_string_627b {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_string_19b6 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_string_2888 {
    #[inline]
    pub unsafe fn __Cr_key_comp_const_30719(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_string_9385 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_string_dfac {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_a8c2 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_u8_pair_const_u8_u8_less {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_u32_pair_const_u32_bool_less {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_u32_pair_const_u32_i32_less {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_u32_pair_const_u32_string_less {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_u32_8433 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_u32_b776 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_u32_c43e {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_u32_pair_const_u32_u32_less_u32 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less_u32 { this as *const less_u32 }
}

impl __map_value_compare_u32_pair_const_u32_u32_less {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_u32_59e3 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_u32_e5ba {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_u32_47bc {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_u32_bf5c {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_u32_1de1 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_u32_pair_const_u32_NameMap_less {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_u32_a98f {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_u32_40a2 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_usize_pair_const_usize_i32_less {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_usize_a3ba {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less_usize { this as *const less_usize }
}

impl __map_value_compare_usize_8b61 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_usize_842e {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_usize_cbf3 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less_usize { this as *const less_usize }
}

impl __map_value_compare_usize_d1f2 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_usize_pair_const_usize_u32_less {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_usize_c96a {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less_usize { this as *const less_usize }
}

impl __map_value_compare_usize_2412 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_usize_1453 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less_usize { this as *const less_usize }
}

impl __map_value_compare_usize_35e0 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_usize_564f {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less_usize { this as *const less_usize }
}

impl __map_value_compare_usize_e9ea {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less_usize { this as *const less_usize }
}

impl __map_value_compare_usize_0939 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_usize_a947 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less_usize { this as *const less_usize }
}

impl __map_value_compare_usize_116c {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_usize_bf4e {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_usize_72b6 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_usize_66a1 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_usize_e4af {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_usize_dd84 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less_usize { this as *const less_usize }
}

impl __map_value_compare_usize_eca2 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_Isolate_ptr_9118 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_Isolate_ptr_6182 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_Vector_const_u32_3f02 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const CharacterClassStringLess {
        this as *const CharacterClassStringLess
    }
}

impl __map_value_compare_Isolate_ptr_ebe2 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_Label_ptr_f92a {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_RootIndex_32e9 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_Tagged_Smi_b8ab {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_Zone_ptr_238a {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_ZoneObject_ptr_80f5 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_MoveKey_a93b {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_MoveKey_1410 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_BasicBlock_ptr_5259 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_Impl_ptr_dfb2 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const CodeAssemblerVariable_ImplComparator {
        this as *const CodeAssemblerVariable_ImplComparator
    }
}

impl __map_value_compare_Impl_ptr_3c7b {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const CodeAssemblerVariable_ImplComparator {
        this as *const CodeAssemblerVariable_ImplComparator
    }
}

impl __map_value_compare_HeapObjectRef_d714 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_HeapObjectRef_29c2 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_8202 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_ae32 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const OperandAsKeyLess { this as *const OperandAsKeyLess }
}

impl __map_value_compare_594b {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const OperandAsKeyLess { this as *const OperandAsKeyLess }
}

impl __map_value_compare_MapRef_5314 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_Node_ptr_79f7 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_Node_ptr_4544 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_Node_ptr_c2bd {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_Node_ptr_8d02 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_Node_ptr_1fb5 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_Node_ptr_c868 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_RpoNumber_f203 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_RpoNumber_9b9c {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_4410 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_b63c {
    #[inline]
    pub unsafe fn key_comp(
        this: *const Self,
    ) -> *const LinearScanAllocator_ComputeStateFromManyPredecessors_TopLevelLiveRangeComparator {
        this as *const LinearScanAllocator_ComputeStateFromManyPredecessors_TopLevelLiveRangeComparator
    }
}

impl __map_value_compare_c40b {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_f607 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_Variable_76ac {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_OpIndex_cade {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less_OpIndex { this as *const less_OpIndex }
}

impl __map_value_compare_OpIndex_756b {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_OpIndex_3734 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_OpIndex_166f {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_c8df {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_ValueNode_ptr_cfce {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_ValueNode_ptr_6497 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_ValueNode_ptr_83e5 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_Capture_ptr_ab2b {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const ParserImpl_u8_0_CaptureNameLess {
        this as *const ParserImpl_u8_0_CaptureNameLess
    }
}

impl __map_value_compare_Capture_ptr_c936 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const ParserImpl_u8_1_CaptureNameLess {
        this as *const ParserImpl_u8_1_CaptureNameLess
    }
}

impl __map_value_compare_Capture_ptr_b678 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const ParserImpl_u16_0_CaptureNameLess {
        this as *const ParserImpl_u16_0_CaptureNameLess
    }
}

impl __map_value_compare_Capture_ptr_1b9d {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const ParserImpl_u16_1_CaptureNameLess {
        this as *const ParserImpl_u16_1_CaptureNameLess
    }
}

impl __map_value_compare_Key_1ffc {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less_Key { this as *const less_Key }
}

impl __map_value_compare_Key_c004 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_String16_25e0 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_String16_bcbc {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_String16_1171 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_void_ptr_5220 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_c6e9 {
    #[inline]
    pub unsafe fn call_pair_const_AstRawString_ptr_Entry_ptr_ref_pair_(
        this: *const Self,
        __x: pair_const_AstRawString_ptr_Entry_ptr,
        __y: pair_const_AstRawString_ptr_Entry_ptr,
    ) -> bool {
        SourceTextModuleDescriptor_AstRawStringComparer::call(
            this as *const SourceTextModuleDescriptor_AstRawStringComparer,
            __x.first,
            __y.first,
        )
    }
}

impl __map_value_compare_f64_6a9c {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_f64_unique_ptr_Task, __y: pair_const_f64_unique_ptr_Task) -> bool {
        (*(&raw mut self as *const less_f64)).call(__x.first, __y.first)
    }
}

impl __map_value_compare_usize_76fd {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_usize_i32, __y: pair_const_usize_i32) -> bool {
        (*(&raw mut self as *const less_usize)).call(__x.first, __y.first)
    }
}

impl __map_value_compare_usize_564f {
    #[inline]
    pub unsafe fn call_pair_const_usize_CodeEntryMapInfo_ref(
        mut self,
        __x: *const pair_const_usize_CodeEntryMapInfo,
        __y: *const pair_const_usize_CodeEntryMapInfo,
    ) -> bool {
        (*(&raw mut self as *const less_usize)).call((*__x).first, (*__y).first)
    }
}

impl __map_value_compare_usize_cbf3 {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_usize_unique_ptr_WasmCode, __y: usize) -> bool {
        (*(&raw mut self as *const less_usize)).call(__x.first, __y)
    }
}

impl __map_value_compare_usize_564f {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_usize_CodeEntryMapInfo, __y: usize) -> bool {
        (*(&raw mut self as *const less_usize)).call((*__x).first, __y)
    }
}

impl __map_value_compare_usize_e9ea {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_usize_JitAllocation, __y: usize) -> bool {
        (*(&raw mut self as *const less_usize)).call((*__x).first, __y)
    }
}

impl __map_value_compare_usize_dd84 {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_usize_WasmCode_ptr, __y: usize) -> bool {
        (*(&raw mut self as *const less_usize)).call(__x.first, __y)
    }
}

impl __map_value_compare_Vector_const_u32_3f02 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_Vector_const_u32_Tree_ptr, __y: Vector_const_u32) -> bool {
        (*(&raw mut self as *const CharacterClassStringLess)).call((*__x).first, __y)
    }
}

impl __map_value_compare_594b {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_1e97, __y: *const InstructionOperand) -> bool {
        (*(&raw mut self as *const OperandAsKeyLess)).call(&raw const (*__x).first, __y)
    }
}

impl __map_value_compare_usize_cbf3 {
    #[inline]
    pub unsafe fn call_usize_ref(mut self, __x: usize, __y: pair_const_usize_unique_ptr_WasmCode) -> bool {
        (*(&raw mut self as *const less_usize)).call(__x, __y.first)
    }
}

impl __map_value_compare_usize_564f {
    #[inline]
    pub unsafe fn call_usize_ref(mut self, __x: usize, __y: *const pair_const_usize_CodeEntryMapInfo) -> bool {
        (*(&raw mut self as *const less_usize)).call(__x, (*__y).first)
    }
}

impl __map_value_compare_usize_e9ea {
    #[inline]
    pub unsafe fn call_usize_ref(mut self, __x: usize, __y: *const pair_const_usize_JitAllocation) -> bool {
        (*(&raw mut self as *const less_usize)).call(__x, (*__y).first)
    }
}

impl __map_value_compare_usize_dd84 {
    #[inline]
    pub unsafe fn call_usize_ref(mut self, __x: usize, __y: pair_const_usize_WasmCode_ptr) -> bool {
        (*(&raw mut self as *const less_usize)).call(__x, __y.first)
    }
}

impl __map_value_compare_usize_e9ea {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __y: *mut Self) {
        swap_less_usize(this as *mut less_usize, __y as *mut less_usize);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_c340 {
    pub __comp_: __lazy_synth_three_way_comparator_less_const_string_const_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_3d75 {
    pub __comp_: __lazy_synth_three_way_comparator_less_const_string_const_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_972b {
    pub __comp_: __lazy_synth_three_way_comparator_less_const_u8_ptr_const_u8_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_4840 {
    pub __comp_: __lazy_synth_three_way_comparator_less_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_419a {
    pub __comp_: __lazy_synth_three_way_comparator_less_usize_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_40e8 {
    pub __comp_: __lazy_synth_three_way_comparator_e8ae,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_5f6a {
    pub __comp_: __lazy_synth_three_way_comparator_less_7421,
}

impl __lazy_synth_three_way_comparator_c340 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_const_string_3438) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_const_string_const_string::new(
                *__map_value_compare_const_string_3438::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_3d75 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_const_string_f21e) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_const_string_const_string::new(
                *__map_value_compare_const_string_f21e::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_972b {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_const_u8_ptr_f21f) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_const_u8_ptr_const_u8_ptr::new(
                __map_value_compare_const_u8_ptr_f21f::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_4840 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_i32_pair_const_i32_i32_less) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_i32_i32::new(
                *__map_value_compare_i32_pair_const_i32_i32_less::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_419a {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_usize_0939) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_usize_usize::new(
                *__map_value_compare_usize_0939::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_40e8 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_Vector_const_u32_3f02) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_e8ae::new(__map_value_compare_Vector_const_u32_3f02::key_comp(
                __comp,
            )),
        }
    }
}

impl __lazy_synth_three_way_comparator_5f6a {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_ZoneObject_ptr_80f5) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_7421::new(
                __map_value_compare_ZoneObject_ptr_80f5::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_c340 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const pair_const_string_const_string,
        __rhs: *const pair_const_string_const_string,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_const_string_const_string::call(
            &raw const (*__lhs).first,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_3d75 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const pair_const_string_MeasureUnit,
        __rhs: *const pair_const_string_MeasureUnit,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_const_string_const_string::call(
            &raw const (*__lhs).first,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_972b {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const pair_const_u8_ptr_5332,
        __rhs: *const pair_const_u8_ptr_5332,
    ) -> __lazy_compare_result_less_const_u8_ptr_const_u8_ptr {
        __lazy_synth_three_way_comparator_less_const_u8_ptr_const_u8_ptr::call(
            &raw const (*this).__comp_,
            &raw const (*__lhs).first,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_4840 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: pair_const_i32_i32,
        __rhs: pair_const_i32_i32,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_i32_i32::call(__lhs.first, __rhs.first)
    }
}

impl __lazy_synth_three_way_comparator_419a {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const pair_const_usize_JitAllocation,
        __rhs: *const pair_const_usize_JitAllocation,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_usize_usize::call((*__lhs).first, (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_40e8 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const pair_const_Vector_const_u32_Tree_ptr,
        __rhs: *const pair_const_Vector_const_u32_Tree_ptr,
    ) -> __lazy_compare_result_0b56 {
        __lazy_synth_three_way_comparator_e8ae::call(
            &raw const (*this).__comp_,
            &raw const (*__lhs).first,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_5f6a {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const pair_6e40,
        __rhs: *const pair_6e40,
    ) -> __lazy_compare_result_less_4674 {
        __lazy_synth_three_way_comparator_less_7421::call(
            &raw const (*this).__comp_,
            &raw const (*__lhs).first,
            &raw const (*__rhs).first,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_e799 {
    pub __comp_: __lazy_synth_three_way_comparator_less_string_view_const_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_3617 {
    pub __comp_: __lazy_synth_three_way_comparator_less_string_view_const_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_af81 {
    pub __comp_: __lazy_synth_three_way_comparator_afde,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_4d44 {
    pub __comp_: __lazy_synth_three_way_comparator_less_const_u8_ptr_const_u8_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_e446 {
    pub __comp_: __lazy_synth_three_way_comparator_less_9755,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_aa40 {
    pub __comp_: __lazy_synth_three_way_comparator_7c33,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_a615 {
    pub __comp_: __lazy_synth_three_way_comparator_6810,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_79e4 {
    pub __comp_: __lazy_synth_three_way_comparator_7c33,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_eeff {
    pub __comp_: __lazy_synth_three_way_comparator_875e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_9f52 {
    pub __comp_: __lazy_synth_three_way_comparator_less_void_ptr_ptr_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_c61e {
    pub __comp_: __lazy_synth_three_way_comparator_less_f64_f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_d17c {
    pub __comp_: __lazy_synth_three_way_comparator_less_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_2cda {
    pub __comp_: __lazy_synth_three_way_comparator_less_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_8186 {
    pub __comp_: __lazy_synth_three_way_comparator_less_i32_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_24a5 {
    pub __comp_: __lazy_synth_three_way_comparator_less_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_2b71 {
    pub __comp_: __lazy_synth_three_way_comparator_less_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_693b {
    pub __comp_: __lazy_synth_three_way_comparator_less_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_1da0 {
    pub __comp_: __lazy_synth_three_way_comparator_less_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_4bfa {
    pub __comp_: __lazy_synth_three_way_comparator_less_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_6961 {
    pub __comp_: __lazy_synth_three_way_comparator_less_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_6072 {
    pub __comp_: __lazy_synth_three_way_comparator_less_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_d17f {
    pub __comp_: __lazy_synth_three_way_comparator_less_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_3306 {
    pub __comp_: __lazy_synth_three_way_comparator_less_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_b3ad {
    pub __comp_: __lazy_synth_three_way_comparator_less_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_fdf0 {
    pub __comp_: __lazy_synth_three_way_comparator_less_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_b61d {
    pub __comp_: __lazy_synth_three_way_comparator_less_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_fb84 {
    pub __comp_: __lazy_synth_three_way_comparator_less_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_ffab {
    pub __comp_: __lazy_synth_three_way_comparator_less_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_8a35 {
    pub __comp_: __lazy_synth_three_way_comparator_less_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_831e {
    pub __comp_: __lazy_synth_three_way_comparator_less_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_c583 {
    pub __comp_: __lazy_synth_three_way_comparator_less_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_1b5d {
    pub __comp_: __lazy_synth_three_way_comparator_less_isize_isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_3676 {
    pub __comp_: __lazy_synth_three_way_comparator_less_isize_isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_b840 {
    pub __comp_: __lazy_synth_three_way_comparator_less_72ce,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_8a4b {
    pub __comp_: __lazy_synth_three_way_comparator_less_72ce,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_44c5 {
    pub __comp_: __lazy_synth_three_way_comparator_less_3ab3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_0989 {
    pub __comp_: __lazy_synth_three_way_comparator_less_e3ed,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_4026 {
    pub __comp_: __lazy_synth_three_way_comparator_less_e3ed,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_a524 {
    pub __comp_: __lazy_synth_three_way_comparator_less_ef18,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_9b15 {
    pub __comp_: __lazy_synth_three_way_comparator_less_ef18,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_7e64 {
    pub __comp_: __lazy_synth_three_way_comparator_cf86,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_e137 {
    pub __comp_: __lazy_synth_three_way_comparator_less_string_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_4436 {
    pub __comp_: __lazy_synth_three_way_comparator_less_i8_array_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_34f3 {
    pub __comp_: __lazy_synth_three_way_comparator_less_string_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_2012 {
    pub __comp_: __lazy_synth_three_way_comparator_less_string_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_3b48 {
    pub __comp_: __lazy_synth_three_way_comparator_less_string_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_f9e6 {
    pub __comp_: __lazy_synth_three_way_comparator_less_string_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_c4f4 {
    pub __comp_: __lazy_synth_three_way_comparator_less_string_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_78ea {
    pub __comp_: __lazy_synth_three_way_comparator_less_7024,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_2433 {
    pub __comp_: __lazy_synth_three_way_comparator_less_u8_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_c294 {
    pub __comp_: __lazy_synth_three_way_comparator_less_u32_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_a1fe {
    pub __comp_: __lazy_synth_three_way_comparator_less_u32_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_8144 {
    pub __comp_: __lazy_synth_three_way_comparator_less_u32_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_db7e {
    pub __comp_: __lazy_synth_three_way_comparator_less_u32_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_bbc6 {
    pub __comp_: __lazy_synth_three_way_comparator_less_u32_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_5c7d {
    pub __comp_: __lazy_synth_three_way_comparator_less_u32_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_fdb8 {
    pub __comp_: __lazy_synth_three_way_comparator_less_u32_u32_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_4a94 {
    pub __comp_: __lazy_synth_three_way_comparator_less_u32_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_cf4c {
    pub __comp_: __lazy_synth_three_way_comparator_less_u32_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_f512 {
    pub __comp_: __lazy_synth_three_way_comparator_less_u32_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_ee09 {
    pub __comp_: __lazy_synth_three_way_comparator_less_u32_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_9ef3 {
    pub __comp_: __lazy_synth_three_way_comparator_less_u32_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_cd1d {
    pub __comp_: __lazy_synth_three_way_comparator_less_u32_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_bcf4 {
    pub __comp_: __lazy_synth_three_way_comparator_less_u32_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_b54d {
    pub __comp_: __lazy_synth_three_way_comparator_less_u32_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_dc6c {
    pub __comp_: __lazy_synth_three_way_comparator_less_u32_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_6459 {
    pub __comp_: __lazy_synth_three_way_comparator_less_usize_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_9bc3 {
    pub __comp_: __lazy_synth_three_way_comparator_less_usize_usize_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_d3a4 {
    pub __comp_: __lazy_synth_three_way_comparator_less_usize_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_eca9 {
    pub __comp_: __lazy_synth_three_way_comparator_less_usize_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_eec5 {
    pub __comp_: __lazy_synth_three_way_comparator_less_usize_usize_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_1e9f {
    pub __comp_: __lazy_synth_three_way_comparator_less_usize_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_46ae {
    pub __comp_: __lazy_synth_three_way_comparator_less_usize_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_47cc {
    pub __comp_: __lazy_synth_three_way_comparator_less_usize_usize_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_0f28 {
    pub __comp_: __lazy_synth_three_way_comparator_less_usize_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_6c8d {
    pub __comp_: __lazy_synth_three_way_comparator_less_usize_usize_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_936b {
    pub __comp_: __lazy_synth_three_way_comparator_less_usize_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_785c {
    pub __comp_: __lazy_synth_three_way_comparator_less_usize_usize_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_7b82 {
    pub __comp_: __lazy_synth_three_way_comparator_less_usize_usize_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_f55b {
    pub __comp_: __lazy_synth_three_way_comparator_less_usize_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_e09f {
    pub __comp_: __lazy_synth_three_way_comparator_less_usize_usize_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_17d9 {
    pub __comp_: __lazy_synth_three_way_comparator_less_usize_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_b3c3 {
    pub __comp_: __lazy_synth_three_way_comparator_less_usize_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_c017 {
    pub __comp_: __lazy_synth_three_way_comparator_less_usize_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_ae2d {
    pub __comp_: __lazy_synth_three_way_comparator_less_usize_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_d37e {
    pub __comp_: __lazy_synth_three_way_comparator_less_usize_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_e69f {
    pub __comp_: __lazy_synth_three_way_comparator_less_usize_usize_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_ed44 {
    pub __comp_: __lazy_synth_three_way_comparator_less_usize_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_62cc {
    pub __comp_: __Cr___lazy_synth_three_way_comparator_less_Isolate_ptr_Isolate_ptr_9dab8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_1ce3 {
    pub __comp_: __Cr___lazy_synth_three_way_comparator_less_Isolate_ptr_Isolate_ptr_9dab8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_aca2 {
    pub __comp_: __lazy_synth_three_way_comparator_e8ae,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_e93c {
    pub __comp_: __Cr___lazy_synth_three_way_comparator_less_Isolate_ptr_Isolate_ptr_4fe99,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_fc72 {
    pub __comp_: __lazy_synth_three_way_comparator_less_Label_ptr_Label_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_38a7 {
    pub __comp_: __lazy_synth_three_way_comparator_less_RootIndex_RootIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_d2a2 {
    pub __comp_: __lazy_synth_three_way_comparator_less_Tagged_Smi_Tagged_Smi,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_42b0 {
    pub __comp_: __lazy_synth_three_way_comparator_less_Zone_ptr_Zone_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_f411 {
    pub __comp_: __lazy_synth_three_way_comparator_less_7421,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_cb49 {
    pub __comp_: __lazy_synth_three_way_comparator_less_MoveKey_MoveKey,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_d1c0 {
    pub __comp_: __lazy_synth_three_way_comparator_less_MoveKey_MoveKey,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_c016 {
    pub __comp_: __lazy_synth_three_way_comparator_less_c4b8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_7f6a {
    pub __comp_: __lazy_synth_three_way_comparator_ImplComparator_Impl_ptr_Impl_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_cd92 {
    pub __comp_: __lazy_synth_three_way_comparator_ImplComparator_Impl_ptr_Impl_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_11d0 {
    pub __comp_: __lazy_synth_three_way_comparator_less_HeapObjectRef_HeapObjectRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_d4d4 {
    pub __comp_: __lazy_synth_three_way_comparator_less_HeapObjectRef_HeapObjectRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_1fb5 {
    pub __comp_: __lazy_synth_three_way_comparator_less_9b63,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_0e69 {
    pub __comp_: __lazy_synth_three_way_comparator_OperandAsKeyLess_72e9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_293d {
    pub __comp_: __lazy_synth_three_way_comparator_OperandAsKeyLess_72e9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_9ef6 {
    pub __comp_: __lazy_synth_three_way_comparator_less_MapRef_MapRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_c8b7 {
    pub __comp_: __lazy_synth_three_way_comparator_less_Node_ptr_Node_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_b75c {
    pub __comp_: __lazy_synth_three_way_comparator_less_Node_ptr_Node_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_f9f1 {
    pub __comp_: __lazy_synth_three_way_comparator_less_Node_ptr_Node_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_ab40 {
    pub __comp_: __lazy_synth_three_way_comparator_less_Node_ptr_Node_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_50f7 {
    pub __comp_: __lazy_synth_three_way_comparator_less_Node_ptr_Node_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_66bb {
    pub __comp_: __lazy_synth_three_way_comparator_less_Node_ptr_Node_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_e23b {
    pub __comp_: __lazy_synth_three_way_comparator_less_RpoNumber_RpoNumber,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_8e55 {
    pub __comp_: __lazy_synth_three_way_comparator_less_RpoNumber_RpoNumber,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_9403 {
    pub __comp_: __lazy_synth_three_way_comparator_less_d65b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_2148 {
    pub __comp_: __lazy_synth_three_way_comparator_7c0f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_56dd {
    pub __comp_: __lazy_synth_three_way_comparator_less_d65b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_f5af {
    pub __comp_: __lazy_synth_three_way_comparator_less_d65b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_ca20 {
    pub __comp_: __lazy_synth_three_way_comparator_less_Variable_Variable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_7e2b {
    pub __comp_: __lazy_synth_three_way_comparator_less_OpIndex_OpIndex_OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_1817 {
    pub __comp_: __lazy_synth_three_way_comparator_less_OpIndex_OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_5d92 {
    pub __comp_: __lazy_synth_three_way_comparator_less_OpIndex_OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_70f1 {
    pub __comp_: __lazy_synth_three_way_comparator_less_OpIndex_OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_d155 {
    pub __comp_: __lazy_synth_three_way_comparator_less_ff97,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_87a0 {
    pub __comp_: __lazy_synth_three_way_comparator_less_ValueNode_ptr_ValueNode_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_46fc {
    pub __comp_: __lazy_synth_three_way_comparator_less_ValueNode_ptr_ValueNode_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_de74 {
    pub __comp_: __lazy_synth_three_way_comparator_less_ValueNode_ptr_ValueNode_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_9017 {
    pub __comp_: __lazy_synth_three_way_comparator_CaptureNameLess_21b2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_1746 {
    pub __comp_: __lazy_synth_three_way_comparator_CaptureNameLess_3c6d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_cd47 {
    pub __comp_: __lazy_synth_three_way_comparator_CaptureNameLess_23a6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_21d6 {
    pub __comp_: __lazy_synth_three_way_comparator_CaptureNameLess_a668,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_284b {
    pub __comp_: __lazy_synth_three_way_comparator_less_Key_Key_Key,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_95cb {
    pub __comp_: __lazy_synth_three_way_comparator_less_Key_Key,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_6a02 {
    pub __comp_: __lazy_synth_three_way_comparator_less_String16_String16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_7bd7 {
    pub __comp_: __lazy_synth_three_way_comparator_less_String16_String16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_6217 {
    pub __comp_: __lazy_synth_three_way_comparator_less_String16_String16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_d8dd {
    pub __comp_: __lazy_synth_three_way_comparator_less_void_ptr_void_ptr,
}

impl __lazy_synth_three_way_comparator_e799 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_const_string_3438) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_string_view_const_string::new(
                *__map_value_compare_const_string_3438::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_3617 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_const_string_f21e) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_string_view_const_string::new(
                *__map_value_compare_const_string_f21e::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_af81 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_const_u8_ptr_d6f8) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_afde::new(__map_value_compare_const_u8_ptr_d6f8::key_comp(
                __comp,
            )),
        }
    }
}

impl __lazy_synth_three_way_comparator_4d44 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_const_u8_ptr_f21f) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_const_u8_ptr_const_u8_ptr::new(
                __map_value_compare_const_u8_ptr_f21f::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_e446 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_dde4) -> Self {
        Self { __comp_: __lazy_synth_three_way_comparator_less_9755::new(__map_value_compare_dde4::key_comp(__comp)) }
    }
}

impl __lazy_synth_three_way_comparator_aa40 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_fe28) -> Self {
        Self { __comp_: __lazy_synth_three_way_comparator_7c33::new(__map_value_compare_fe28::key_comp(__comp)) }
    }
}

impl __lazy_synth_three_way_comparator_a615 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_5302) -> Self {
        Self { __comp_: __lazy_synth_three_way_comparator_6810::new(__map_value_compare_5302::key_comp(__comp)) }
    }
}

impl __lazy_synth_three_way_comparator_79e4 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_c6e9) -> Self {
        Self { __comp_: __lazy_synth_three_way_comparator_7c33::new(__map_value_compare_c6e9::key_comp(__comp)) }
    }
}

impl __lazy_synth_three_way_comparator_eeff {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_void_ptr_ptr_2ec4) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_875e::new(__map_value_compare_void_ptr_ptr_2ec4::key_comp(
                __comp,
            )),
        }
    }
}

impl __lazy_synth_three_way_comparator_9f52 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_void_ptr_ptr_7f4f) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_void_ptr_ptr_void_ptr_ptr::new(
                __map_value_compare_void_ptr_ptr_7f4f::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_c61e {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_f64_pair_const_f64_u32_less) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_f64_f64::new(
                *__map_value_compare_f64_pair_const_f64_u32_less::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_d17c {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_i32_2fa5) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_i32_i32::new(*__map_value_compare_i32_2fa5::key_comp(
                __comp,
            )),
        }
    }
}

impl __lazy_synth_three_way_comparator_2cda {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_i32_pair_const_i32_Segment_less) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_i32_i32::new(
                *__map_value_compare_i32_pair_const_i32_Segment_less::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_8186 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_i32_pair_const_i32_i32_less_i32) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_i32_i32_i32::new(
                *__map_value_compare_i32_pair_const_i32_i32_less_i32::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_24a5 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_i32_pair_const_i32_i32_less) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_i32_i32::new(
                *__map_value_compare_i32_pair_const_i32_i32_less::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_2b71 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_i32_8e4f) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_i32_i32::new(*__map_value_compare_i32_8e4f::key_comp(
                __comp,
            )),
        }
    }
}

impl __lazy_synth_three_way_comparator_693b {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_i32_b6d2) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_i32_i32::new(*__map_value_compare_i32_b6d2::key_comp(
                __comp,
            )),
        }
    }
}

impl __lazy_synth_three_way_comparator_1da0 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_i32_749e) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_i32_i32::new(*__map_value_compare_i32_749e::key_comp(
                __comp,
            )),
        }
    }
}

impl __lazy_synth_three_way_comparator_4bfa {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_i32_pair_const_i32_JumpInfo_less) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_i32_i32::new(
                *__map_value_compare_i32_pair_const_i32_JumpInfo_less::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_6961 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_i32_2bbf) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_i32_i32::new(*__map_value_compare_i32_2bbf::key_comp(
                __comp,
            )),
        }
    }
}

impl __lazy_synth_three_way_comparator_6072 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_i32_9473) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_i32_i32::new(*__map_value_compare_i32_9473::key_comp(
                __comp,
            )),
        }
    }
}

impl __lazy_synth_three_way_comparator_d17f {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_i32_74e2) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_i32_i32::new(*__map_value_compare_i32_74e2::key_comp(
                __comp,
            )),
        }
    }
}

impl __lazy_synth_three_way_comparator_3306 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_i32_b76b) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_i32_i32::new(*__map_value_compare_i32_b76b::key_comp(
                __comp,
            )),
        }
    }
}

impl __lazy_synth_three_way_comparator_b3ad {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_i32_984d) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_i32_i32::new(*__map_value_compare_i32_984d::key_comp(
                __comp,
            )),
        }
    }
}

impl __lazy_synth_three_way_comparator_fdf0 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_i32_580c) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_i32_i32::new(*__map_value_compare_i32_580c::key_comp(
                __comp,
            )),
        }
    }
}

impl __lazy_synth_three_way_comparator_b61d {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_i32_72c5) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_i32_i32::new(*__map_value_compare_i32_72c5::key_comp(
                __comp,
            )),
        }
    }
}

impl __lazy_synth_three_way_comparator_fb84 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_i32_a15e) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_i32_i32::new(*__map_value_compare_i32_a15e::key_comp(
                __comp,
            )),
        }
    }
}

impl __lazy_synth_three_way_comparator_ffab {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_i32_b74a) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_i32_i32::new(*__map_value_compare_i32_b74a::key_comp(
                __comp,
            )),
        }
    }
}

impl __lazy_synth_three_way_comparator_8a35 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_i32_226a) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_i32_i32::new(*__map_value_compare_i32_226a::key_comp(
                __comp,
            )),
        }
    }
}

impl __lazy_synth_three_way_comparator_831e {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_i32_d844) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_i32_i32::new(*__map_value_compare_i32_d844::key_comp(
                __comp,
            )),
        }
    }
}

impl __lazy_synth_three_way_comparator_c583 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_i32_ff67) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_i32_i32::new(*__map_value_compare_i32_ff67::key_comp(
                __comp,
            )),
        }
    }
}

impl __lazy_synth_three_way_comparator_1b5d {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_isize_84b0) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_isize_isize::new(
                *__map_value_compare_isize_84b0::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_3676 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_isize_3fd1) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_isize_isize::new(
                *__map_value_compare_isize_3fd1::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_b840 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_2142) -> Self {
        Self { __comp_: __lazy_synth_three_way_comparator_less_72ce::new(*__map_value_compare_2142::key_comp(__comp)) }
    }
}

impl __lazy_synth_three_way_comparator_8a4b {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_3043) -> Self {
        Self { __comp_: __lazy_synth_three_way_comparator_less_72ce::new(*__map_value_compare_3043::key_comp(__comp)) }
    }
}

impl __lazy_synth_three_way_comparator_44c5 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_pair_isize_isize_db8e) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_3ab3::new(
                *__map_value_compare_pair_isize_isize_db8e::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_0989 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_pair_usize_usize_9346) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_e3ed::new(
                *__map_value_compare_pair_usize_usize_9346::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_4026 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_pair_usize_usize_0008) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_e3ed::new(
                *__map_value_compare_pair_usize_usize_0008::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_a524 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_eac0) -> Self {
        Self { __comp_: __lazy_synth_three_way_comparator_less_ef18::new(*__map_value_compare_eac0::key_comp(__comp)) }
    }
}

impl __lazy_synth_three_way_comparator_9b15 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_e873) -> Self {
        Self { __comp_: __lazy_synth_three_way_comparator_less_ef18::new(*__map_value_compare_e873::key_comp(__comp)) }
    }
}

impl __lazy_synth_three_way_comparator_7e64 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_7bdf) -> Self {
        Self { __comp_: __lazy_synth_three_way_comparator_cf86::new(__map_value_compare_7bdf::key_comp(__comp)) }
    }
}

impl __lazy_synth_three_way_comparator_e137 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_string_b18e) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_string_string::__Cr_new_less_ref_a7066(
                *__map_value_compare_string_b18e::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_4436 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_string_d2b3) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_i8_array_string::__Cr_new_less_ref_82a73(
                *__map_value_compare_string_d2b3::__Cr_key_comp_const_aab4c(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_91ce {
    #[inline]
    pub unsafe fn __Cr_new___map_value_compare_string_d2b3_ref_0b8fa(
        __comp: *const __map_value_compare_string_d2b3,
    ) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_string_string::__Cr_new_less_ref_a7066(
                *__map_value_compare_string_d2b3::__Cr_key_comp_const_aab4c(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_34f3 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_string_1227) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_string_string::__Cr_new_less_ref_a7066(
                *__map_value_compare_string_1227::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_2012 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_string_627b) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_string_string::__Cr_new_less_ref_a7066(
                *__map_value_compare_string_627b::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_3b48 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_string_19b6) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_string_string::__Cr_new_less_ref_a7066(
                *__map_value_compare_string_19b6::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_8279 {
    #[inline]
    pub unsafe fn __Cr_new___map_value_compare_string_2888_ref_3a397(
        __comp: *const __map_value_compare_string_2888,
    ) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_string_string::__Cr_new_less_ref_a7066(
                *__map_value_compare_string_2888::__Cr_key_comp_const_30719(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_f9e6 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_string_9385) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_string_string::__Cr_new_less_ref_a7066(
                *__map_value_compare_string_9385::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_c4f4 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_string_dfac) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_string_string::__Cr_new_less_ref_a7066(
                *__map_value_compare_string_dfac::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_78ea {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_a8c2) -> Self {
        Self { __comp_: __lazy_synth_three_way_comparator_less_7024::new(*__map_value_compare_a8c2::key_comp(__comp)) }
    }
}

impl __lazy_synth_three_way_comparator_2433 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_u8_pair_const_u8_u8_less) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_u8_u8::new(
                *__map_value_compare_u8_pair_const_u8_u8_less::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_c294 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_u32_pair_const_u32_bool_less) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_u32_u32::new(
                *__map_value_compare_u32_pair_const_u32_bool_less::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_a1fe {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_u32_pair_const_u32_i32_less) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_u32_u32::new(
                *__map_value_compare_u32_pair_const_u32_i32_less::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_8144 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_u32_pair_const_u32_string_less) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_u32_u32::new(
                *__map_value_compare_u32_pair_const_u32_string_less::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_db7e {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_u32_8433) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_u32_u32::new(*__map_value_compare_u32_8433::key_comp(
                __comp,
            )),
        }
    }
}

impl __lazy_synth_three_way_comparator_bbc6 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_u32_b776) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_u32_u32::new(*__map_value_compare_u32_b776::key_comp(
                __comp,
            )),
        }
    }
}

impl __lazy_synth_three_way_comparator_5c7d {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_u32_c43e) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_u32_u32::new(*__map_value_compare_u32_c43e::key_comp(
                __comp,
            )),
        }
    }
}

impl __lazy_synth_three_way_comparator_fdb8 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_u32_pair_const_u32_u32_less_u32) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_u32_u32_u32::new(
                *__map_value_compare_u32_pair_const_u32_u32_less_u32::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_4a94 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_u32_pair_const_u32_u32_less) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_u32_u32::new(
                *__map_value_compare_u32_pair_const_u32_u32_less::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_cf4c {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_u32_59e3) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_u32_u32::new(*__map_value_compare_u32_59e3::key_comp(
                __comp,
            )),
        }
    }
}

impl __lazy_synth_three_way_comparator_f512 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_u32_e5ba) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_u32_u32::new(*__map_value_compare_u32_e5ba::key_comp(
                __comp,
            )),
        }
    }
}

impl __lazy_synth_three_way_comparator_ee09 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_u32_47bc) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_u32_u32::new(*__map_value_compare_u32_47bc::key_comp(
                __comp,
            )),
        }
    }
}

impl __lazy_synth_three_way_comparator_9ef3 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_u32_bf5c) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_u32_u32::new(*__map_value_compare_u32_bf5c::key_comp(
                __comp,
            )),
        }
    }
}

impl __lazy_synth_three_way_comparator_cd1d {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_u32_1de1) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_u32_u32::new(*__map_value_compare_u32_1de1::key_comp(
                __comp,
            )),
        }
    }
}

impl __lazy_synth_three_way_comparator_bcf4 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_u32_pair_const_u32_NameMap_less) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_u32_u32::new(
                *__map_value_compare_u32_pair_const_u32_NameMap_less::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_b54d {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_u32_a98f) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_u32_u32::new(*__map_value_compare_u32_a98f::key_comp(
                __comp,
            )),
        }
    }
}

impl __lazy_synth_three_way_comparator_dc6c {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_u32_40a2) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_u32_u32::new(*__map_value_compare_u32_40a2::key_comp(
                __comp,
            )),
        }
    }
}

impl __lazy_synth_three_way_comparator_6459 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_usize_pair_const_usize_i32_less) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_usize_usize::new(
                *__map_value_compare_usize_pair_const_usize_i32_less::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_9bc3 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_usize_a3ba) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_usize_usize_usize::new(
                *__map_value_compare_usize_a3ba::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_d3a4 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_usize_8b61) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_usize_usize::new(
                *__map_value_compare_usize_8b61::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_eca9 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_usize_842e) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_usize_usize::new(
                *__map_value_compare_usize_842e::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_eec5 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_usize_cbf3) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_usize_usize_usize::new(
                *__map_value_compare_usize_cbf3::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_1e9f {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_usize_d1f2) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_usize_usize::new(
                *__map_value_compare_usize_d1f2::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_46ae {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_usize_pair_const_usize_u32_less) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_usize_usize::new(
                *__map_value_compare_usize_pair_const_usize_u32_less::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_47cc {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_usize_c96a) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_usize_usize_usize::new(
                *__map_value_compare_usize_c96a::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_0f28 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_usize_2412) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_usize_usize::new(
                *__map_value_compare_usize_2412::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_6c8d {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_usize_1453) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_usize_usize_usize::new(
                *__map_value_compare_usize_1453::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_936b {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_usize_35e0) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_usize_usize::new(
                *__map_value_compare_usize_35e0::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_785c {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_usize_564f) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_usize_usize_usize::new(
                *__map_value_compare_usize_564f::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_7b82 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_usize_e9ea) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_usize_usize_usize::new(
                *__map_value_compare_usize_e9ea::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_f55b {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_usize_0939) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_usize_usize::new(
                *__map_value_compare_usize_0939::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_e09f {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_usize_a947) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_usize_usize_usize::new(
                *__map_value_compare_usize_a947::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_17d9 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_usize_116c) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_usize_usize::new(
                *__map_value_compare_usize_116c::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_b3c3 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_usize_bf4e) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_usize_usize::new(
                *__map_value_compare_usize_bf4e::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_c017 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_usize_72b6) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_usize_usize::new(
                *__map_value_compare_usize_72b6::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_ae2d {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_usize_66a1) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_usize_usize::new(
                *__map_value_compare_usize_66a1::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_d37e {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_usize_e4af) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_usize_usize::new(
                *__map_value_compare_usize_e4af::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_e69f {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_usize_dd84) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_usize_usize_usize::new(
                *__map_value_compare_usize_dd84::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_ed44 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_usize_eca2) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_usize_usize::new(
                *__map_value_compare_usize_eca2::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_62cc {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_Isolate_ptr_9118) -> Self {
        Self {
            __comp_: __Cr___lazy_synth_three_way_comparator_less_Isolate_ptr_Isolate_ptr_9dab8::new(
                __map_value_compare_Isolate_ptr_9118::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_1ce3 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_Isolate_ptr_6182) -> Self {
        Self {
            __comp_: __Cr___lazy_synth_three_way_comparator_less_Isolate_ptr_Isolate_ptr_9dab8::new(
                __map_value_compare_Isolate_ptr_6182::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_aca2 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_Vector_const_u32_3f02) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_e8ae::new(__map_value_compare_Vector_const_u32_3f02::key_comp(
                __comp,
            )),
        }
    }
}

impl __lazy_synth_three_way_comparator_e93c {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_Isolate_ptr_ebe2) -> Self {
        Self {
            __comp_: __Cr___lazy_synth_three_way_comparator_less_Isolate_ptr_Isolate_ptr_4fe99::new(
                __map_value_compare_Isolate_ptr_ebe2::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_fc72 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_Label_ptr_f92a) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_Label_ptr_Label_ptr::new(
                __map_value_compare_Label_ptr_f92a::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_38a7 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_RootIndex_32e9) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_RootIndex_RootIndex::new(
                __map_value_compare_RootIndex_32e9::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_d2a2 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_Tagged_Smi_b8ab) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_Tagged_Smi_Tagged_Smi::new(
                __map_value_compare_Tagged_Smi_b8ab::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_42b0 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_Zone_ptr_238a) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_Zone_ptr_Zone_ptr::new(
                __map_value_compare_Zone_ptr_238a::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_f411 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_ZoneObject_ptr_80f5) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_7421::new(
                __map_value_compare_ZoneObject_ptr_80f5::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_cb49 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_MoveKey_a93b) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_MoveKey_MoveKey::new(
                __map_value_compare_MoveKey_a93b::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_d1c0 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_MoveKey_1410) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_MoveKey_MoveKey::new(
                __map_value_compare_MoveKey_1410::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_c016 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_BasicBlock_ptr_5259) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_c4b8::new(
                __map_value_compare_BasicBlock_ptr_5259::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_7f6a {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_Impl_ptr_dfb2) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_ImplComparator_Impl_ptr_Impl_ptr::new(
                __map_value_compare_Impl_ptr_dfb2::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_cd92 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_Impl_ptr_3c7b) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_ImplComparator_Impl_ptr_Impl_ptr::new(
                __map_value_compare_Impl_ptr_3c7b::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_11d0 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_HeapObjectRef_d714) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_HeapObjectRef_HeapObjectRef::new(
                __map_value_compare_HeapObjectRef_d714::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_d4d4 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_HeapObjectRef_29c2) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_HeapObjectRef_HeapObjectRef::new(
                __map_value_compare_HeapObjectRef_29c2::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_1fb5 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_8202) -> Self {
        Self { __comp_: __lazy_synth_three_way_comparator_less_9b63::new(__map_value_compare_8202::key_comp(__comp)) }
    }
}

impl __lazy_synth_three_way_comparator_0e69 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_ae32) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_OperandAsKeyLess_72e9::new(__map_value_compare_ae32::key_comp(
                __comp,
            )),
        }
    }
}

impl __lazy_synth_three_way_comparator_293d {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_594b) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_OperandAsKeyLess_72e9::new(__map_value_compare_594b::key_comp(
                __comp,
            )),
        }
    }
}

impl __lazy_synth_three_way_comparator_9ef6 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_MapRef_5314) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_MapRef_MapRef::new(
                __map_value_compare_MapRef_5314::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_c8b7 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_Node_ptr_79f7) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_Node_ptr_Node_ptr::new(
                __map_value_compare_Node_ptr_79f7::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_b75c {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_Node_ptr_4544) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_Node_ptr_Node_ptr::new(
                __map_value_compare_Node_ptr_4544::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_f9f1 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_Node_ptr_c2bd) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_Node_ptr_Node_ptr::new(
                __map_value_compare_Node_ptr_c2bd::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_ab40 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_Node_ptr_8d02) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_Node_ptr_Node_ptr::new(
                __map_value_compare_Node_ptr_8d02::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_50f7 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_Node_ptr_1fb5) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_Node_ptr_Node_ptr::new(
                __map_value_compare_Node_ptr_1fb5::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_66bb {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_Node_ptr_c868) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_Node_ptr_Node_ptr::new(
                __map_value_compare_Node_ptr_c868::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_e23b {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_RpoNumber_f203) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_RpoNumber_RpoNumber::new(
                __map_value_compare_RpoNumber_f203::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_8e55 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_RpoNumber_9b9c) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_RpoNumber_RpoNumber::new(
                __map_value_compare_RpoNumber_9b9c::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_9403 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_4410) -> Self {
        Self { __comp_: __lazy_synth_three_way_comparator_less_d65b::new(__map_value_compare_4410::key_comp(__comp)) }
    }
}

impl __lazy_synth_three_way_comparator_2148 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_b63c) -> Self {
        Self { __comp_: __lazy_synth_three_way_comparator_7c0f::new(__map_value_compare_b63c::key_comp(__comp)) }
    }
}

impl __lazy_synth_three_way_comparator_56dd {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_c40b) -> Self {
        Self { __comp_: __lazy_synth_three_way_comparator_less_d65b::new(__map_value_compare_c40b::key_comp(__comp)) }
    }
}

impl __lazy_synth_three_way_comparator_f5af {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_f607) -> Self {
        Self { __comp_: __lazy_synth_three_way_comparator_less_d65b::new(__map_value_compare_f607::key_comp(__comp)) }
    }
}

impl __lazy_synth_three_way_comparator_ca20 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_Variable_76ac) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_Variable_Variable::new(
                __map_value_compare_Variable_76ac::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_7e2b {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_OpIndex_cade) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_OpIndex_OpIndex_OpIndex::new(
                __map_value_compare_OpIndex_cade::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_1817 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_OpIndex_756b) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_OpIndex_OpIndex::new(
                __map_value_compare_OpIndex_756b::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_5d92 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_OpIndex_3734) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_OpIndex_OpIndex::new(
                __map_value_compare_OpIndex_3734::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_70f1 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_OpIndex_166f) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_OpIndex_OpIndex::new(
                __map_value_compare_OpIndex_166f::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_d155 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_c8df) -> Self {
        Self { __comp_: __lazy_synth_three_way_comparator_less_ff97::new(__map_value_compare_c8df::key_comp(__comp)) }
    }
}

impl __lazy_synth_three_way_comparator_87a0 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_ValueNode_ptr_cfce) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_ValueNode_ptr_ValueNode_ptr::new(
                __map_value_compare_ValueNode_ptr_cfce::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_46fc {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_ValueNode_ptr_6497) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_ValueNode_ptr_ValueNode_ptr::new(
                __map_value_compare_ValueNode_ptr_6497::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_de74 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_ValueNode_ptr_83e5) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_ValueNode_ptr_ValueNode_ptr::new(
                __map_value_compare_ValueNode_ptr_83e5::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_9017 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_Capture_ptr_ab2b) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_CaptureNameLess_21b2::new(
                __map_value_compare_Capture_ptr_ab2b::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_1746 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_Capture_ptr_c936) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_CaptureNameLess_3c6d::new(
                __map_value_compare_Capture_ptr_c936::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_cd47 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_Capture_ptr_b678) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_CaptureNameLess_23a6::new(
                __map_value_compare_Capture_ptr_b678::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_21d6 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_Capture_ptr_1b9d) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_CaptureNameLess_a668::new(
                __map_value_compare_Capture_ptr_1b9d::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_284b {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_Key_1ffc) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_Key_Key_Key::new(__map_value_compare_Key_1ffc::key_comp(
                __comp,
            )),
        }
    }
}

impl __lazy_synth_three_way_comparator_95cb {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_Key_c004) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_Key_Key::new(__map_value_compare_Key_c004::key_comp(
                __comp,
            )),
        }
    }
}

impl __lazy_synth_three_way_comparator_6a02 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_String16_25e0) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_String16_String16::new(
                __map_value_compare_String16_25e0::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_7bd7 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_String16_bcbc) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_String16_String16::new(
                __map_value_compare_String16_bcbc::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_6217 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_String16_1171) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_String16_String16::new(
                __map_value_compare_String16_1171::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_d8dd {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_void_ptr_5220) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_void_ptr_void_ptr::new(
                __map_value_compare_void_ptr_5220::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_e799 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: string_view,
        __rhs: *const pair_const_string_const_string,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_string_view_const_string::call(__lhs, &raw const (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_3617 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: string_view,
        __rhs: *const pair_const_string_MeasureUnit,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_string_view_const_string::call(__lhs, &raw const (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_af81 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *const u8,
        __rhs: *const pair_const_u8_ptr_5332,
    ) -> __lazy_compare_result_d5bd {
        __lazy_synth_three_way_comparator_afde::call(&raw const (*this).__comp_, __lhs, &raw const (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_4d44 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *const u8,
        __rhs: *const pair_const_u8_ptr_5332,
    ) -> __lazy_compare_result_less_const_u8_ptr_const_u8_ptr {
        __lazy_synth_three_way_comparator_less_const_u8_ptr_const_u8_ptr::call(
            &raw const (*this).__comp_,
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_e446 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *const AstRawString,
        __rhs: *const pair_252d,
    ) -> __lazy_compare_result_less_adac {
        __lazy_synth_three_way_comparator_less_9755::call(&raw const (*this).__comp_, __lhs, &raw const (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_aa40 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *const AstRawString,
        __rhs: *const pair_252d,
    ) -> __lazy_compare_result_0f8b {
        __lazy_synth_three_way_comparator_7c33::call(&raw const (*this).__comp_, __lhs, &raw const (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_a615 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *const AstRawString,
        __rhs: *const pair_08b5,
    ) -> __lazy_compare_result_e0fe {
        __lazy_synth_three_way_comparator_6810::call(&raw const (*this).__comp_, __lhs, &raw const (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_79e4 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *const AstRawString,
        __rhs: *const pair_const_AstRawString_ptr_Entry_ptr,
    ) -> __lazy_compare_result_0f8b {
        __lazy_synth_three_way_comparator_7c33::call(&raw const (*this).__comp_, __lhs, &raw const (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_eeff {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut *const rt::c_void,
        __rhs: *const pair_const_void_ptr_ptr_u8_ptr,
    ) -> __lazy_compare_result_7659 {
        __lazy_synth_three_way_comparator_875e::call(&raw const (*this).__comp_, __lhs, &raw const (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_9f52 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut *const rt::c_void,
        __rhs: *const pair_const_void_ptr_ptr_u8_ptr,
    ) -> __lazy_compare_result_less_void_ptr_ptr_void_ptr_ptr {
        __lazy_synth_three_way_comparator_less_void_ptr_ptr_void_ptr_ptr::call(
            &raw const (*this).__comp_,
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_c61e {
    #[inline]
    pub unsafe fn call(this: *const Self, __lhs: f64, __rhs: pair_const_f64_u32) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_f64_f64::call(__lhs, __rhs.first)
    }
}

impl __lazy_synth_three_way_comparator_d17c {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: i32,
        __rhs: *const pair_const_i32_OsrScopeState,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_i32_i32::call(__lhs, (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_2cda {
    #[inline]
    pub unsafe fn call(this: *const Self, __lhs: i32, __rhs: *const pair_const_i32_Segment) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_i32_i32::call(__lhs, (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_8186 {
    #[inline]
    pub unsafe fn call(this: *const Self, __lhs: i32, __rhs: pair_const_i32_i32) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_i32_i32_i32::call(__lhs, __rhs.first)
    }
}

impl __lazy_synth_three_way_comparator_24a5 {
    #[inline]
    pub unsafe fn call(this: *const Self, __lhs: i32, __rhs: pair_const_i32_i32) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_i32_i32::call(__lhs, __rhs.first)
    }
}

impl __lazy_synth_three_way_comparator_2b71 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: i32,
        __rhs: *const pair_const_i32_unordered_set_i32,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_i32_i32::call(__lhs, (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_693b {
    #[inline]
    pub unsafe fn call(this: *const Self, __lhs: i32, __rhs: pair_const_i32_CaseClause_ptr) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_i32_i32::call(__lhs, __rhs.first)
    }
}

impl __lazy_synth_three_way_comparator_1da0 {
    #[inline]
    pub unsafe fn call(this: *const Self, __lhs: i32, __rhs: pair_const_i32_Handle_Script) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_i32_i32::call(__lhs, __rhs.first)
    }
}

impl __lazy_synth_three_way_comparator_4bfa {
    #[inline]
    pub unsafe fn call(this: *const Self, __lhs: i32, __rhs: pair_const_i32_JumpInfo) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_i32_i32::call(__lhs, __rhs.first)
    }
}

impl __lazy_synth_three_way_comparator_6961 {
    #[inline]
    pub unsafe fn call(this: *const Self, __lhs: i32, __rhs: pair_const_i32_5ad5) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_i32_i32::call(__lhs, __rhs.first)
    }
}

impl __lazy_synth_three_way_comparator_6072 {
    #[inline]
    pub unsafe fn call(this: *const Self, __lhs: i32, __rhs: pair_const_i32_BasicBlock_ptr) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_i32_i32::call(__lhs, __rhs.first)
    }
}

impl __lazy_synth_three_way_comparator_d17f {
    #[inline]
    pub unsafe fn call(this: *const Self, __lhs: i32, __rhs: pair_const_i32_Environment_ptr) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_i32_i32::call(__lhs, __rhs.first)
    }
}

impl __lazy_synth_three_way_comparator_3306 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: i32,
        __rhs: pair_const_i32_InductionVariable_ptr,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_i32_i32::call(__lhs, __rhs.first)
    }
}

impl __lazy_synth_three_way_comparator_b3ad {
    #[inline]
    pub unsafe fn call(this: *const Self, __lhs: i32, __rhs: *const pair_const_i32_cecd) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_i32_i32::call(__lhs, (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_fdf0 {
    #[inline]
    pub unsafe fn call(this: *const Self, __lhs: i32, __rhs: pair_const_i32_PhiMapValue_ptr) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_i32_i32::call(__lhs, __rhs.first)
    }
}

impl __lazy_synth_three_way_comparator_b61d {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: i32,
        __rhs: *const pair_const_i32_ContextScopeInfo,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_i32_i32::call(__lhs, (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_fb84 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: i32,
        __rhs: pair_const_i32_Int32Constant_ptr,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_i32_i32::call(__lhs, __rhs.first)
    }
}

impl __lazy_synth_three_way_comparator_ffab {
    #[inline]
    pub unsafe fn call(this: *const Self, __lhs: i32, __rhs: pair_const_i32_SmiConstant_ptr) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_i32_i32::call(__lhs, __rhs.first)
    }
}

impl __lazy_synth_three_way_comparator_8a35 {
    #[inline]
    pub unsafe fn call(this: *const Self, __lhs: i32, __rhs: pair_const_i32_7628) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_i32_i32::call(__lhs, __rhs.first)
    }
}

impl __lazy_synth_three_way_comparator_831e {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: i32,
        __rhs: *const pair_const_i32_PerContextData,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_i32_i32::call(__lhs, (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_c583 {
    #[inline]
    pub unsafe fn call(this: *const Self, __lhs: i32, __rhs: pair_const_i32_cd36) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_i32_i32::call(__lhs, __rhs.first)
    }
}

impl __lazy_synth_three_way_comparator_1b5d {
    #[inline]
    pub unsafe fn call(this: *const Self, __lhs: isize, __rhs: pair_const_isize_649c) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_isize_isize::call(__lhs, __rhs.first)
    }
}

impl __lazy_synth_three_way_comparator_3676 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: isize,
        __rhs: pair_const_isize_IntPtrConstant_ptr,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_isize_isize::call(__lhs, __rhs.first)
    }
}

impl __lazy_synth_three_way_comparator_b840 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const pair_i32_String16,
        __rhs: *const pair_const_pair_i32_String16_f64,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_72ce::call(__lhs, &raw const (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_8a4b {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const pair_i32_String16,
        __rhs: *const pair_const_pair_i32_String16_i32,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_72ce::call(__lhs, &raw const (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_44c5 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: pair_isize_isize,
        __rhs: *const pair_const_pair_isize_isize_i32,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_3ab3::call(__lhs, (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_0989 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: pair_usize_usize,
        __rhs: *const pair_const_pair_usize_usize_bool,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_e3ed::call(__lhs, (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_4026 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: pair_usize_usize,
        __rhs: *const pair_const_pair_usize_usize_u32,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_e3ed::call(__lhs, (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_a524 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: pair_Node_ptr_usize,
        __rhs: *const pair_265f,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_ef18::call(__lhs, (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_9b15 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: pair_Node_ptr_usize,
        __rhs: *const pair_a2f2,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_ef18::call(__lhs, (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_7e64 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const pair_ParallelMove_ptr_ab7a,
        __rhs: *const pair_fa6c,
    ) -> __lazy_compare_result_8fee {
        __lazy_synth_three_way_comparator_cf86::call(&raw const (*this).__comp_, __lhs, &raw const (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_e137 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const string,
        __rhs: *const pair_const_string_pair_usize_usize,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_string_string::__Cr_call_string_ref_string_ref_ee82f(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_4436 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const [i8; 3],
        __rhs: *const pair_const_string_string,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_i8_array_string::__Cr_call_i8_array_ref_string_ref_f4840(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_91ce {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_pair_const_string_string_ref_const_6bfaf(
        this: *const Self,
        __lhs: *const string,
        __rhs: *const pair_const_string_string,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_string_string::__Cr_call_string_ref_string_ref_ee82f(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_34f3 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const string,
        __rhs: *const pair_const_string_unique_ptr_Calendar,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_string_string::__Cr_call_string_ref_string_ref_ee82f(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_2012 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const string,
        __rhs: *const pair_const_string_d470,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_string_string::__Cr_call_string_ref_string_ref_ee82f(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_3b48 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const string,
        __rhs: *const pair_const_string_efc8,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_string_string::__Cr_call_string_ref_string_ref_ee82f(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_8279 {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_pair_const_string_usize_ref_const_c1779(
        this: *const Self,
        __lhs: *const string,
        __rhs: *const pair_const_string_usize,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_string_string::__Cr_call_string_ref_string_ref_ee82f(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_f9e6 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const string,
        __rhs: *const pair_const_string_OrderedStats,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_string_string::__Cr_call_string_ref_string_ref_ee82f(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_c4f4 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const string,
        __rhs: *const pair_const_string_PhaseStats,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_string_string::__Cr_call_string_ref_string_ref_ee82f(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_78ea {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const tuple_SlotKind_i32_const_void_ptr,
        __rhs: *const pair_9d2f,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_7024::call(__lhs, &raw const (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_2433 {
    #[inline]
    pub unsafe fn call(this: *const Self, __lhs: u8, __rhs: pair_const_u8_u8) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_u8_u8::call(__lhs, __rhs.first)
    }
}

impl __lazy_synth_three_way_comparator_c294 {
    #[inline]
    pub unsafe fn call(this: *const Self, __lhs: u32, __rhs: pair_const_u32_bool) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_u32_u32::call(__lhs, __rhs.first)
    }
}

impl __lazy_synth_three_way_comparator_a1fe {
    #[inline]
    pub unsafe fn call(this: *const Self, __lhs: u32, __rhs: pair_const_u32_i32) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_u32_u32::call(__lhs, __rhs.first)
    }
}

impl __lazy_synth_three_way_comparator_8144 {
    #[inline]
    pub unsafe fn call(this: *const Self, __lhs: u32, __rhs: *const pair_const_u32_string) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_u32_u32::call(__lhs, (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_db7e {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: u32,
        __rhs: *const pair_const_u32_vector_pair_u32_u8,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_u32_u32::call(__lhs, (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_bbc6 {
    #[inline]
    pub unsafe fn call(this: *const Self, __lhs: u32, __rhs: *const pair_const_u32_6641) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_u32_u32::call(__lhs, (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_5c7d {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: u32,
        __rhs: *const pair_const_u32_vector_UniqueArray_i8,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_u32_u32::call(__lhs, (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_fdb8 {
    #[inline]
    pub unsafe fn call(this: *const Self, __lhs: u32, __rhs: pair_const_u32_u32) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_u32_u32_u32::call(__lhs, __rhs.first)
    }
}

impl __lazy_synth_three_way_comparator_4a94 {
    #[inline]
    pub unsafe fn call(this: *const Self, __lhs: u32, __rhs: pair_const_u32_u32) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_u32_u32::call(__lhs, __rhs.first)
    }
}

impl __lazy_synth_three_way_comparator_cf4c {
    #[inline]
    pub unsafe fn call(this: *const Self, __lhs: u32, __rhs: *const pair_const_u32_e47d) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_u32_u32::call(__lhs, (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_f512 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: u32,
        __rhs: pair_const_u32_NodeObservation_ptr,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_u32_u32::call(__lhs, __rhs.first)
    }
}

impl __lazy_synth_three_way_comparator_ee09 {
    #[inline]
    pub unsafe fn call(this: *const Self, __lhs: u32, __rhs: *const pair_const_u32_4915) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_u32_u32::call(__lhs, (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_9ef3 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: u32,
        __rhs: pair_const_u32_Uint32Constant_ptr,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_u32_u32::call(__lhs, __rhs.first)
    }
}

impl __lazy_synth_three_way_comparator_cd1d {
    #[inline]
    pub unsafe fn call(this: *const Self, __lhs: u32, __rhs: pair_const_u32_MovableLabel) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_u32_u32::call(__lhs, __rhs.first)
    }
}

impl __lazy_synth_three_way_comparator_bcf4 {
    #[inline]
    pub unsafe fn call(this: *const Self, __lhs: u32, __rhs: *const pair_const_u32_NameMap) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_u32_u32::call(__lhs, (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_b54d {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: u32,
        __rhs: pair_const_u32_CompilationPriority,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_u32_u32::call(__lhs, __rhs.first)
    }
}

impl __lazy_synth_three_way_comparator_dc6c {
    #[inline]
    pub unsafe fn call(this: *const Self, __lhs: u32, __rhs: pair_const_u32_WireBytesRef) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_u32_u32::call(__lhs, __rhs.first)
    }
}

impl __lazy_synth_three_way_comparator_6459 {
    #[inline]
    pub unsafe fn call(this: *const Self, __lhs: usize, __rhs: pair_const_usize_i32) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_usize_usize::call(__lhs, __rhs.first)
    }
}

impl __lazy_synth_three_way_comparator_9bc3 {
    #[inline]
    pub unsafe fn call(this: *const Self, __lhs: usize, __rhs: *const pair_const_usize_0dee) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_usize_usize_usize::call(__lhs, (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_d3a4 {
    #[inline]
    pub unsafe fn call(this: *const Self, __lhs: usize, __rhs: *const pair_const_usize_0dee) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_usize_usize::call(__lhs, (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_eca9 {
    #[inline]
    pub unsafe fn call(this: *const Self, __lhs: usize, __rhs: pair_const_usize_013f) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_usize_usize::call(__lhs, __rhs.first)
    }
}

impl __lazy_synth_three_way_comparator_eec5 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: usize,
        __rhs: pair_const_usize_unique_ptr_WasmCode,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_usize_usize_usize::call(__lhs, __rhs.first)
    }
}

impl __lazy_synth_three_way_comparator_1e9f {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: usize,
        __rhs: pair_const_usize_unique_ptr_WasmCode,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_usize_usize::call(__lhs, __rhs.first)
    }
}

impl __lazy_synth_three_way_comparator_46ae {
    #[inline]
    pub unsafe fn call(this: *const Self, __lhs: usize, __rhs: pair_const_usize_u32) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_usize_usize::call(__lhs, __rhs.first)
    }
}

impl __lazy_synth_three_way_comparator_47cc {
    #[inline]
    pub unsafe fn call(this: *const Self, __lhs: usize, __rhs: pair_const_usize_usize) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_usize_usize_usize::call(__lhs, __rhs.first)
    }
}

impl __lazy_synth_three_way_comparator_0f28 {
    #[inline]
    pub unsafe fn call(this: *const Self, __lhs: usize, __rhs: pair_const_usize_usize) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_usize_usize::call(__lhs, __rhs.first)
    }
}

impl __lazy_synth_three_way_comparator_6c8d {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: usize,
        __rhs: *const pair_const_usize_RangeStack,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_usize_usize_usize::call(__lhs, (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_936b {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: usize,
        __rhs: *const pair_const_usize_RangeStack,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_usize_usize::call(__lhs, (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_785c {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: usize,
        __rhs: *const pair_const_usize_CodeEntryMapInfo,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_usize_usize_usize::call(__lhs, (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_7b82 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: usize,
        __rhs: *const pair_const_usize_JitAllocation,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_usize_usize_usize::call(__lhs, (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_f55b {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: usize,
        __rhs: *const pair_const_usize_JitAllocation,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_usize_usize::call(__lhs, (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_e09f {
    #[inline]
    pub unsafe fn call(this: *const Self, __lhs: usize, __rhs: pair_const_usize_JitPage_ptr) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_usize_usize_usize::call(__lhs, __rhs.first)
    }
}

impl __lazy_synth_three_way_comparator_17d9 {
    #[inline]
    pub unsafe fn call(this: *const Self, __lhs: usize, __rhs: pair_const_usize_JitPage_ptr) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_usize_usize::call(__lhs, __rhs.first)
    }
}

impl __lazy_synth_three_way_comparator_b3c3 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: usize,
        __rhs: pair_const_usize_WasmCodePointer,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_usize_usize::call(__lhs, __rhs.first)
    }
}

impl __lazy_synth_three_way_comparator_c017 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: usize,
        __rhs: pair_const_usize_Float64Constant_ptr,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_usize_usize::call(__lhs, __rhs.first)
    }
}

impl __lazy_synth_three_way_comparator_ae2d {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: usize,
        __rhs: pair_const_usize_HeapConstant_ptr,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_usize_usize::call(__lhs, __rhs.first)
    }
}

impl __lazy_synth_three_way_comparator_d37e {
    #[inline]
    pub unsafe fn call(this: *const Self, __lhs: usize, __rhs: pair_const_usize_70c8) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_usize_usize::call(__lhs, __rhs.first)
    }
}

impl __lazy_synth_three_way_comparator_e69f {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: usize,
        __rhs: pair_const_usize_WasmCode_ptr,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_usize_usize_usize::call(__lhs, __rhs.first)
    }
}

impl __lazy_synth_three_way_comparator_ed44 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: usize,
        __rhs: pair_const_usize_WasmCode_ptr,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_usize_usize::call(__lhs, __rhs.first)
    }
}

impl __lazy_synth_three_way_comparator_62cc {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut Isolate,
        __rhs: *const pair_0809,
    ) -> __Cr___lazy_compare_result_less_Isolate_ptr_Isolate_ptr_8a243 {
        __Cr___lazy_synth_three_way_comparator_less_Isolate_ptr_Isolate_ptr_9dab8::call(
            &raw const (*this).__comp_,
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_1ce3 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut Isolate,
        __rhs: *const pair_cce8,
    ) -> __Cr___lazy_compare_result_less_Isolate_ptr_Isolate_ptr_8a243 {
        __Cr___lazy_synth_three_way_comparator_less_Isolate_ptr_Isolate_ptr_9dab8::call(
            &raw const (*this).__comp_,
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_aca2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const Vector_const_u32,
        __rhs: *const pair_const_Vector_const_u32_Tree_ptr,
    ) -> __lazy_compare_result_0b56 {
        __lazy_synth_three_way_comparator_e8ae::call(&raw const (*this).__comp_, __lhs, &raw const (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_e93c {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut crate::src::execution::isolate::Isolate,
        __rhs: *const pair_const_Isolate_ptr_HeadAndTail,
    ) -> __Cr___lazy_compare_result_less_Isolate_ptr_Isolate_ptr_b2884 {
        __Cr___lazy_synth_three_way_comparator_less_Isolate_ptr_Isolate_ptr_4fe99::call(
            &raw const (*this).__comp_,
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_fc72 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut Label,
        __rhs: *const pair_const_Label_ptr_vector_i32,
    ) -> __lazy_compare_result_less_Label_ptr_Label_ptr {
        __lazy_synth_three_way_comparator_less_Label_ptr_Label_ptr::call(
            &raw const (*this).__comp_,
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_38a7 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const RootIndex,
        __rhs: *const pair_const_RootIndex_RootConstant_ptr,
    ) -> __lazy_compare_result_less_RootIndex_RootIndex {
        __lazy_synth_three_way_comparator_less_RootIndex_RootIndex::call(
            &raw const (*this).__comp_,
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_d2a2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const Tagged_Smi,
        __rhs: *const pair_const_Tagged_Smi_u32,
    ) -> __lazy_compare_result_less_Tagged_Smi_Tagged_Smi {
        __lazy_synth_three_way_comparator_less_Tagged_Smi_Tagged_Smi::call(
            &raw const (*this).__comp_,
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_42b0 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut Zone,
        __rhs: *const pair_const_Zone_ptr_usize,
    ) -> __lazy_compare_result_less_Zone_ptr_Zone_ptr {
        __lazy_synth_three_way_comparator_less_Zone_ptr_Zone_ptr::call(
            &raw const (*this).__comp_,
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_f411 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut ZoneObject,
        __rhs: *const pair_6e40,
    ) -> __lazy_compare_result_less_4674 {
        __lazy_synth_three_way_comparator_less_7421::call(&raw const (*this).__comp_, __lhs, &raw const (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_cb49 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const MoveKey,
        __rhs: *const pair_const_MoveKey_Dummy,
    ) -> __lazy_compare_result_less_MoveKey_MoveKey {
        __lazy_synth_three_way_comparator_less_MoveKey_MoveKey::call(
            &raw const (*this).__comp_,
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_d1c0 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const MoveKey,
        __rhs: *const pair_const_MoveKey_usize,
    ) -> __lazy_compare_result_less_MoveKey_MoveKey {
        __lazy_synth_three_way_comparator_less_MoveKey_MoveKey::call(
            &raw const (*this).__comp_,
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_c016 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut BasicBlock,
        __rhs: *const pair_const_BasicBlock_ptr_Node_ptr,
    ) -> __lazy_compare_result_less_f95a {
        __lazy_synth_three_way_comparator_less_c4b8::call(&raw const (*this).__comp_, __lhs, &raw const (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_7f6a {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut CodeAssemblerVariable_Impl,
        __rhs: *const pair_const_Impl_ptr_vector_Node_ptr,
    ) -> __lazy_compare_result_ImplComparator_Impl_ptr_Impl_ptr {
        __lazy_synth_three_way_comparator_ImplComparator_Impl_ptr_Impl_ptr::call(
            &raw const (*this).__comp_,
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_cd92 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut CodeAssemblerVariable_Impl,
        __rhs: *const pair_const_Impl_ptr_Node_ptr,
    ) -> __lazy_compare_result_ImplComparator_Impl_ptr_Impl_ptr {
        __lazy_synth_three_way_comparator_ImplComparator_Impl_ptr_Impl_ptr::call(
            &raw const (*this).__comp_,
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_11d0 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const HeapObjectRef,
        __rhs: *const pair_3580,
    ) -> __lazy_compare_result_less_HeapObjectRef_HeapObjectRef {
        __lazy_synth_three_way_comparator_less_HeapObjectRef_HeapObjectRef::call(
            &raw const (*this).__comp_,
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_d4d4 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const HeapObjectRef,
        __rhs: *const pair_2ce0,
    ) -> __lazy_compare_result_less_HeapObjectRef_HeapObjectRef {
        __lazy_synth_three_way_comparator_less_HeapObjectRef_HeapObjectRef::call(
            &raw const (*this).__comp_,
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_1fb5 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut InstructionOperand,
        __rhs: *const pair_4d17,
    ) -> __lazy_compare_result_less_1c47 {
        __lazy_synth_three_way_comparator_less_9b63::call(&raw const (*this).__comp_, __lhs, &raw const (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_0e69 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const InstructionOperand,
        __rhs: *const pair_const_InstructionOperand_i32,
    ) -> __lazy_compare_result_OperandAsKeyLess_b843 {
        __lazy_synth_three_way_comparator_OperandAsKeyLess_72e9::call(
            &raw const (*this).__comp_,
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_293d {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const InstructionOperand,
        __rhs: *const pair_1e97,
    ) -> __lazy_compare_result_OperandAsKeyLess_b843 {
        __lazy_synth_three_way_comparator_OperandAsKeyLess_72e9::call(
            &raw const (*this).__comp_,
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_9ef6 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const MapRef,
        __rhs: *const pair_const_MapRef_ZoneVector_MapRef,
    ) -> __lazy_compare_result_less_MapRef_MapRef {
        __lazy_synth_three_way_comparator_less_MapRef_MapRef::call(
            &raw const (*this).__comp_,
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_c8b7 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut Node,
        __rhs: *const pair_const_Node_ptr_89b7,
    ) -> __lazy_compare_result_less_Node_ptr_Node_ptr {
        __lazy_synth_three_way_comparator_less_Node_ptr_Node_ptr::call(
            &raw const (*this).__comp_,
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_b75c {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut Node,
        __rhs: *const pair_const_Node_ptr_e8ba,
    ) -> __lazy_compare_result_less_Node_ptr_Node_ptr {
        __lazy_synth_three_way_comparator_less_Node_ptr_Node_ptr::call(
            &raw const (*this).__comp_,
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_f9f1 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut Node,
        __rhs: *const __Cr_pair_const_Node_ptr_FieldInfo_d297f,
    ) -> __lazy_compare_result_less_Node_ptr_Node_ptr {
        __lazy_synth_three_way_comparator_less_Node_ptr_Node_ptr::call(
            &raw const (*this).__comp_,
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_ab40 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut Node,
        __rhs: *const __Cr_pair_const_Node_ptr_FieldInfo_6db4b,
    ) -> __lazy_compare_result_less_Node_ptr_Node_ptr {
        __lazy_synth_three_way_comparator_less_Node_ptr_Node_ptr::call(
            &raw const (*this).__comp_,
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_50f7 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut Node,
        __rhs: *const pair_const_Node_ptr_c34f,
    ) -> __lazy_compare_result_less_Node_ptr_Node_ptr {
        __lazy_synth_three_way_comparator_less_Node_ptr_Node_ptr::call(
            &raw const (*this).__comp_,
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_66bb {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut Node,
        __rhs: *const pair_const_Node_ptr_ba2b,
    ) -> __lazy_compare_result_less_Node_ptr_Node_ptr {
        __lazy_synth_three_way_comparator_less_Node_ptr_Node_ptr::call(
            &raw const (*this).__comp_,
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_e23b {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const RpoNumber,
        __rhs: *const pair_const_RpoNumber_2a84,
    ) -> __lazy_compare_result_less_RpoNumber_RpoNumber {
        __lazy_synth_three_way_comparator_less_RpoNumber_RpoNumber::call(
            &raw const (*this).__comp_,
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_8e55 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const RpoNumber,
        __rhs: *const pair_const_RpoNumber_a982,
    ) -> __lazy_compare_result_less_RpoNumber_RpoNumber {
        __lazy_synth_three_way_comparator_less_RpoNumber_RpoNumber::call(
            &raw const (*this).__comp_,
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_9403 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut TopLevelLiveRange,
        __rhs: *const pair_d755,
    ) -> __lazy_compare_result_less_ebbc {
        __lazy_synth_three_way_comparator_less_d65b::call(&raw const (*this).__comp_, __lhs, &raw const (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_2148 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut TopLevelLiveRange,
        __rhs: *const pair_const_TopLevelLiveRange_ptr_Vote,
    ) -> __lazy_compare_result_676a {
        __lazy_synth_three_way_comparator_7c0f::call(&raw const (*this).__comp_, __lhs, &raw const (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_56dd {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut TopLevelLiveRange,
        __rhs: *const pair_const_TopLevelLiveRange_ptr_i32,
    ) -> __lazy_compare_result_less_ebbc {
        __lazy_synth_three_way_comparator_less_d65b::call(&raw const (*this).__comp_, __lhs, &raw const (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_f5af {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut TopLevelLiveRange,
        __rhs: *const pair_7cc8,
    ) -> __lazy_compare_result_less_ebbc {
        __lazy_synth_three_way_comparator_less_d65b::call(&raw const (*this).__comp_, __lhs, &raw const (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_ca20 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const Variable,
        __rhs: *const pair_const_Variable_Node_ptr,
    ) -> __lazy_compare_result_less_Variable_Variable {
        __lazy_synth_three_way_comparator_less_Variable_Variable::call(
            &raw const (*this).__comp_,
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_7e2b {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const OpIndex,
        __rhs: *const pair_const_OpIndex_usize,
    ) -> __lazy_compare_result_less_OpIndex_OpIndex_OpIndex {
        __lazy_synth_three_way_comparator_less_OpIndex_OpIndex_OpIndex::call(
            &raw const (*this).__comp_,
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_1817 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const OpIndex,
        __rhs: *const pair_const_OpIndex_usize,
    ) -> __lazy_compare_result_less_OpIndex_OpIndex {
        __lazy_synth_three_way_comparator_less_OpIndex_OpIndex::call(
            &raw const (*this).__comp_,
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_5d92 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const OpIndex,
        __rhs: *const pair_const_OpIndex_de11,
    ) -> __lazy_compare_result_less_OpIndex_OpIndex {
        __lazy_synth_three_way_comparator_less_OpIndex_OpIndex::call(
            &raw const (*this).__comp_,
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_70f1 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const OpIndex,
        __rhs: *const pair_const_OpIndex_OpIndex,
    ) -> __lazy_compare_result_less_OpIndex_OpIndex {
        __lazy_synth_three_way_comparator_less_OpIndex_OpIndex::call(
            &raw const (*this).__comp_,
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_d155 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut InlinedAllocation,
        __rhs: *const pair_71cf,
    ) -> __lazy_compare_result_less_ae01 {
        __lazy_synth_three_way_comparator_less_ff97::call(&raw const (*this).__comp_, __lhs, &raw const (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_87a0 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut ValueNode,
        __rhs: *const pair_303e,
    ) -> __lazy_compare_result_less_ValueNode_ptr_ValueNode_ptr {
        __lazy_synth_three_way_comparator_less_ValueNode_ptr_ValueNode_ptr::call(
            &raw const (*this).__comp_,
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_46fc {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut ValueNode,
        __rhs: *const pair_const_ValueNode_ptr_NodeUse,
    ) -> __lazy_compare_result_less_ValueNode_ptr_ValueNode_ptr {
        __lazy_synth_three_way_comparator_less_ValueNode_ptr_ValueNode_ptr::call(
            &raw const (*this).__comp_,
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_de74 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut ValueNode,
        __rhs: *const pair_const_ValueNode_ptr_Range,
    ) -> __lazy_compare_result_less_ValueNode_ptr_ValueNode_ptr {
        __lazy_synth_three_way_comparator_less_ValueNode_ptr_ValueNode_ptr::call(
            &raw const (*this).__comp_,
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_9017 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut Capture,
        __rhs: *const pair_6a94,
    ) -> __lazy_compare_result_CaptureNameLess_b747 {
        __lazy_synth_three_way_comparator_CaptureNameLess_21b2::call(
            &raw const (*this).__comp_,
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_1746 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut Capture,
        __rhs: *const pair_6a94,
    ) -> __lazy_compare_result_CaptureNameLess_2381 {
        __lazy_synth_three_way_comparator_CaptureNameLess_3c6d::call(
            &raw const (*this).__comp_,
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_cd47 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut Capture,
        __rhs: *const pair_6a94,
    ) -> __lazy_compare_result_CaptureNameLess_f774 {
        __lazy_synth_three_way_comparator_CaptureNameLess_23a6::call(
            &raw const (*this).__comp_,
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_21d6 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut Capture,
        __rhs: *const pair_6a94,
    ) -> __lazy_compare_result_CaptureNameLess_b279 {
        __lazy_synth_three_way_comparator_CaptureNameLess_a668::call(
            &raw const (*this).__comp_,
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_284b {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const NativeModuleCache_Key,
        __rhs: *const pair_const_Key_5a77,
    ) -> __lazy_compare_result_less_Key_Key_Key {
        __lazy_synth_three_way_comparator_less_Key_Key_Key::call(
            &raw const (*this).__comp_,
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_95cb {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const NativeModuleCache_Key,
        __rhs: *const pair_const_Key_5a77,
    ) -> __lazy_compare_result_less_Key_Key {
        __lazy_synth_three_way_comparator_less_Key_Key::call(
            &raw const (*this).__comp_,
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_6a02 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const String16,
        __rhs: *const pair_const_String16_094e,
    ) -> __lazy_compare_result_less_String16_String16 {
        __lazy_synth_three_way_comparator_less_String16_String16::call(
            &raw const (*this).__comp_,
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_7bd7 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const String16,
        __rhs: *const pair_const_String16_e0de,
    ) -> __lazy_compare_result_less_String16_String16 {
        __lazy_synth_three_way_comparator_less_String16_String16::call(
            &raw const (*this).__comp_,
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_6217 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const String16,
        __rhs: *const pair_const_String16_BreakpointInfo,
    ) -> __lazy_compare_result_less_String16_String16 {
        __lazy_synth_three_way_comparator_less_String16_String16::call(
            &raw const (*this).__comp_,
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_d8dd {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut rt::c_void,
        __rhs: *const pair_const_void_ptr_HeadAndTail,
    ) -> __lazy_compare_result_less_void_ptr_void_ptr {
        __lazy_synth_three_way_comparator_less_void_ptr_void_ptr::call(
            &raw const (*this).__comp_,
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

#[inline]
pub unsafe fn swap_usize_a689(__x: *mut __map_value_compare_usize_e9ea, __y: *mut __map_value_compare_usize_e9ea) {
    __map_value_compare_usize_e9ea::swap(__x, __y);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_c9da {
    pub __i_: __tree_iterator_af2b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_9f29 {
    pub __i_: __tree_iterator_3d01,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_9efd {
    pub __i_: __tree_iterator_6932,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_1271 {
    pub __i_: __tree_iterator_f7aa,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_f577 {
    pub __i_: __tree_iterator_e799,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_4512 {
    pub __i_: __tree_iterator_d174,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_f981 {
    pub __i_: __tree_iterator_5588,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_6fe5 {
    pub __i_: __tree_iterator_0941,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_5295 {
    pub __i_: __tree_iterator_3062,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_e269 {
    pub __i_: __tree_iterator_f0f7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_cf98 {
    pub __i_: __tree_iterator_50e4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_8192 {
    pub __i_: __tree_iterator_730f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_dd60 {
    pub __i_: __tree_iterator_be99,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_ef10 {
    pub __i_: __tree_iterator_2f8d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_4b52 {
    pub __i_: __tree_iterator_f3ff,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_5e1c {
    pub __i_: __tree_iterator_8018,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_57e9 {
    pub __i_: __tree_iterator_423b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_4b45 {
    pub __i_: __tree_iterator_b9ff,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_aa83 {
    pub __i_: __tree_iterator_d127,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_7ce0 {
    pub __i_: __tree_iterator_acd4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_489b {
    pub __i_: __tree_iterator_4bc5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_f038 {
    pub __i_: __tree_iterator_a6cd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_0f06 {
    pub __i_: __tree_iterator_a60a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_9c8f {
    pub __i_: __tree_iterator_5d2e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_6a1d {
    pub __i_: __tree_iterator_547e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_0e7c {
    pub __i_: __tree_iterator_e942,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_f789 {
    pub __i_: __tree_iterator_fc90,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_9963 {
    pub __i_: __tree_iterator_a7fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_8b3f {
    pub __i_: __tree_iterator_4a4b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_ecdc {
    pub __i_: __tree_iterator_2192,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_c6bf {
    pub __i_: __tree_iterator_9e58,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_5b9f {
    pub __i_: __tree_iterator_470e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_fc60 {
    pub __i_: __tree_iterator_a2d6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_6a3c {
    pub __i_: __tree_iterator_2d6a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_9d2d {
    pub __i_: __tree_iterator_e0cb,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_a97e {
    pub __i_: __tree_iterator_a2d3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_5e4a {
    pub __i_: __tree_iterator_678a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_13b8 {
    pub __i_: __tree_iterator_f541,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_ec0b {
    pub __i_: __tree_iterator_7c45,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_4b37 {
    pub __i_: __tree_iterator_846b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_ef54 {
    pub __i_: __tree_iterator_d8a4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_c606 {
    pub __i_: __tree_iterator_e782,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_c222 {
    pub __i_: __tree_iterator_432a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___map_iterator_1e81_c1e81 {
    pub __i_: __tree_iterator_c9f6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_8c73 {
    pub __i_: __tree_iterator_398c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_b74a {
    pub __i_: __tree_iterator_0c80,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_ddf6 {
    pub __i_: __tree_iterator_2329,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_0cae {
    pub __i_: __tree_iterator_8dfa,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_51cf {
    pub __i_: __tree_iterator_ce59,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_c685 {
    pub __i_: __tree_iterator_5dd4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___map_iterator_1e81_41e81 {
    pub __i_: __tree_iterator_f943,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_5f0e {
    pub __i_: __tree_iterator_d4f2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_6750 {
    pub __i_: __tree_iterator_8364,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_e02d {
    pub __i_: __tree_iterator_0d40,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_680d {
    pub __i_: __tree_iterator_2812,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_5883 {
    pub __i_: __tree_iterator_e863,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_122f {
    pub __i_: __tree_iterator_0811,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_0168 {
    pub __i_: __tree_iterator_e025,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_efaa {
    pub __i_: __tree_iterator_2f82,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_f005 {
    pub __i_: __tree_iterator_5a2f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_cdfd {
    pub __i_: __tree_iterator_af71,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_d489 {
    pub __i_: __tree_iterator_e9f8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_5279 {
    pub __i_: __tree_iterator_8c32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_10aa {
    pub __i_: __tree_iterator_401f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_3409 {
    pub __i_: __tree_iterator_8a06,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_ea85 {
    pub __i_: __tree_iterator_a99e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_99a7 {
    pub __i_: __tree_iterator_1fab,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_61ad {
    pub __i_: __tree_iterator_21be,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_311d {
    pub __i_: __tree_iterator_d05c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_8796 {
    pub __i_: __tree_iterator_a3f4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_24ac {
    pub __i_: __tree_iterator_4424,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_af26 {
    pub __i_: __tree_iterator_d237,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_d297 {
    pub __i_: __tree_iterator_5bfd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_3db5 {
    pub __i_: __tree_iterator_8fad,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_10de {
    pub __i_: __tree_iterator_317c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_9930 {
    pub __i_: __tree_iterator_db61,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_d85a {
    pub __i_: __tree_iterator_7fcd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_d8a7 {
    pub __i_: __tree_iterator_26cf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_89b5 {
    pub __i_: __tree_iterator_cf5f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_2743 {
    pub __i_: __tree_iterator_914e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_3d6b {
    pub __i_: __tree_iterator_e836,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_0680 {
    pub __i_: __tree_iterator_2e03,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_9546 {
    pub __i_: __tree_iterator_6f39,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_f568 {
    pub __i_: __tree_iterator_bb2d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_6d94 {
    pub __i_: __tree_iterator_aebf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_7cb0 {
    pub __i_: __tree_iterator_58a7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_0164 {
    pub __i_: __tree_iterator_1b75,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_6b02 {
    pub __i_: __tree_iterator_8fbc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_4a0f {
    pub __i_: __tree_iterator_02cb,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_57c2 {
    pub __i_: __tree_iterator_41b7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_8e77 {
    pub __i_: __tree_iterator_85ef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_e050 {
    pub __i_: __tree_iterator_145d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_a827 {
    pub __i_: __tree_iterator_d7c6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_37b9 {
    pub __i_: __tree_iterator_e97e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_79a5 {
    pub __i_: __tree_iterator_7e95,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_cef0 {
    pub __i_: __tree_iterator_c475,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_8809 {
    pub __i_: __tree_iterator_0e90,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_13f5 {
    pub __i_: __tree_iterator_a274,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_148e {
    pub __i_: __tree_iterator_d060,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_cb06 {
    pub __i_: __tree_iterator_1ac4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_d293 {
    pub __i_: __tree_iterator_6c58,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_4b0a {
    pub __i_: __tree_iterator_bdb7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_9596 {
    pub __i_: __tree_iterator_5d4c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_aeb3 {
    pub __i_: __tree_iterator_6757,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_1c6c {
    pub __i_: __tree_iterator_96fd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_ccad {
    pub __i_: __tree_iterator_3734,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_79a2 {
    pub __i_: __tree_iterator_3dda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_ca39 {
    pub __i_: __tree_iterator_00b2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_4502 {
    pub __i_: __tree_iterator_6baa,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_d93b {
    pub __i_: __tree_iterator_d404,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_f1e4 {
    pub __i_: __tree_iterator_42b5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_c526 {
    pub __i_: __tree_iterator_4a96,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_183c {
    pub __i_: __tree_iterator_ff84,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_f1ee {
    pub __i_: __tree_iterator_178d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_1bb1 {
    pub __i_: __tree_iterator_48e7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_2b9f {
    pub __i_: __tree_iterator_b17b,
}

impl __map_iterator_5e4a {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i_: __tree_iterator_678a::new() } }
}

impl __map_iterator_13b8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i_: __tree_iterator_f541::new() } }
}

impl __map_iterator_ec0b {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i_: __tree_iterator_7c45::new() } }
}

impl __map_iterator_10de {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i_: __tree_iterator_317c::new() } }
}

impl __map_iterator_3d6b {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i_: __tree_iterator_e836::new() } }
}

impl __map_iterator_0680 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i_: __tree_iterator_2e03::new() } }
}

impl __map_iterator_148e {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i_: __tree_iterator_d060::new() } }
}

impl __map_iterator_cb06 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i_: __tree_iterator_1ac4::new() } }
}

impl __map_iterator_d293 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i_: __tree_iterator_6c58::new() } }
}

impl __map_iterator_ccad {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i_: __tree_iterator_3734::new() } }
}

impl __map_iterator_2b9f {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i_: __tree_iterator_b17b::new() } }
}

impl __map_iterator_c9da {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_af2b) -> Self { Self { __i_: __i } }
}

impl __map_iterator_9f29 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_3d01) -> Self { Self { __i_: __i } }
}

impl __map_iterator_9efd {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_6932) -> Self { Self { __i_: __i } }
}

impl __map_iterator_1271 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_f7aa) -> Self { Self { __i_: __i } }
}

impl __map_iterator_f577 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_e799) -> Self { Self { __i_: __i } }
}

impl __map_iterator_4512 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_d174) -> Self { Self { __i_: __i } }
}

impl __map_iterator_f981 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_5588) -> Self { Self { __i_: __i } }
}

impl __map_iterator_6fe5 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_0941) -> Self { Self { __i_: __i } }
}

impl __map_iterator_5295 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_3062) -> Self { Self { __i_: __i } }
}

impl __map_iterator_e269 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_f0f7) -> Self { Self { __i_: __i } }
}

impl __map_iterator_cf98 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_50e4) -> Self { Self { __i_: __i } }
}

impl __map_iterator_8192 {
    #[inline]
    pub unsafe fn new___tree_iterator_730f(__i: __tree_iterator_730f) -> Self { Self { __i_: __i } }
}

impl __map_iterator_dd60 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_be99) -> Self { Self { __i_: __i } }
}

impl __map_iterator_ef10 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_2f8d) -> Self { Self { __i_: __i } }
}

impl __map_iterator_4b52 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_f3ff) -> Self { Self { __i_: __i } }
}

impl __map_iterator_5e1c {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_8018) -> Self { Self { __i_: __i } }
}

impl __map_iterator_57e9 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_423b) -> Self { Self { __i_: __i } }
}

impl __map_iterator_4b45 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_b9ff) -> Self { Self { __i_: __i } }
}

impl __map_iterator_aa83 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_d127) -> Self { Self { __i_: __i } }
}

impl __map_iterator_7ce0 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_acd4) -> Self { Self { __i_: __i } }
}

impl __map_iterator_489b {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_4bc5) -> Self { Self { __i_: __i } }
}

impl __map_iterator_f038 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_a6cd) -> Self { Self { __i_: __i } }
}

impl __map_iterator_0f06 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_a60a) -> Self { Self { __i_: __i } }
}

impl __map_iterator_9c8f {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_5d2e) -> Self { Self { __i_: __i } }
}

impl __map_iterator_6a1d {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_547e) -> Self { Self { __i_: __i } }
}

impl __map_iterator_0e7c {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_e942) -> Self { Self { __i_: __i } }
}

impl __map_iterator_f789 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_fc90) -> Self { Self { __i_: __i } }
}

impl __map_iterator_9963 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_a7fc) -> Self { Self { __i_: __i } }
}

impl __map_iterator_8b3f {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_4a4b) -> Self { Self { __i_: __i } }
}

impl __map_iterator_ecdc {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_2192) -> Self { Self { __i_: __i } }
}

impl __map_iterator_c6bf {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_9e58) -> Self { Self { __i_: __i } }
}

impl __map_iterator_5b9f {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_470e) -> Self { Self { __i_: __i } }
}

impl __map_iterator_fc60 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_a2d6) -> Self { Self { __i_: __i } }
}

impl __map_iterator_6a3c {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_2d6a) -> Self { Self { __i_: __i } }
}

impl __map_iterator_9d2d {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_e0cb) -> Self { Self { __i_: __i } }
}

impl __map_iterator_a97e {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_a2d3) -> Self { Self { __i_: __i } }
}

impl __map_iterator_5ad6 {
    #[inline]
    pub unsafe fn __Cr_new___tree_iterator_98de_32ba5(__i: __tree_iterator_98de) -> Self { Self { __i_: __i } }
}

impl __map_iterator_5e4a {
    #[inline]
    pub unsafe fn new___tree_iterator_678a(__i: __tree_iterator_678a) -> Self { Self { __i_: __i } }
}

impl __map_iterator_13b8 {
    #[inline]
    pub unsafe fn new___tree_iterator_f541(__i: __tree_iterator_f541) -> Self { Self { __i_: __i } }
}

impl __map_iterator_ec0b {
    #[inline]
    pub unsafe fn new___tree_iterator_7c45(__i: __tree_iterator_7c45) -> Self { Self { __i_: __i } }
}

impl __map_iterator_4b37 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_846b) -> Self { Self { __i_: __i } }
}

impl __map_iterator_ef54 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_d8a4) -> Self { Self { __i_: __i } }
}

impl __map_iterator_c606 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_e782) -> Self { Self { __i_: __i } }
}

impl __map_iterator_c222 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_432a) -> Self { Self { __i_: __i } }
}

impl __Cr___map_iterator_1e81_c1e81 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_c9f6) -> Self { Self { __i_: __i } }
}

impl __map_iterator_8c73 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_398c) -> Self { Self { __i_: __i } }
}

impl __map_iterator_b74a {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_0c80) -> Self { Self { __i_: __i } }
}

impl __map_iterator_ddf6 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_2329) -> Self { Self { __i_: __i } }
}

impl __map_iterator_0cae {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_8dfa) -> Self { Self { __i_: __i } }
}

impl __map_iterator_51cf {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_ce59) -> Self { Self { __i_: __i } }
}

impl __map_iterator_c685 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_5dd4) -> Self { Self { __i_: __i } }
}

impl __Cr___map_iterator_1e81_41e81 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_f943) -> Self { Self { __i_: __i } }
}

impl __map_iterator_5f0e {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_d4f2) -> Self { Self { __i_: __i } }
}

impl __map_iterator_6750 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_8364) -> Self { Self { __i_: __i } }
}

impl __map_iterator_e02d {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_0d40) -> Self { Self { __i_: __i } }
}

impl __map_iterator_680d {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_2812) -> Self { Self { __i_: __i } }
}

impl __map_iterator_5883 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_e863) -> Self { Self { __i_: __i } }
}

impl __map_iterator_122f {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_0811) -> Self { Self { __i_: __i } }
}

impl __map_iterator_0168 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_e025) -> Self { Self { __i_: __i } }
}

impl __map_iterator_efaa {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_2f82) -> Self { Self { __i_: __i } }
}

impl __map_iterator_f005 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_5a2f) -> Self { Self { __i_: __i } }
}

impl __map_iterator_cdfd {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_af71) -> Self { Self { __i_: __i } }
}

impl __map_iterator_d489 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_e9f8) -> Self { Self { __i_: __i } }
}

impl __map_iterator_5279 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_8c32) -> Self { Self { __i_: __i } }
}

impl __map_iterator_10aa {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_401f) -> Self { Self { __i_: __i } }
}

impl __map_iterator_3409 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_8a06) -> Self { Self { __i_: __i } }
}

impl __map_iterator_ea85 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_a99e) -> Self { Self { __i_: __i } }
}

impl __map_iterator_99a7 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_1fab) -> Self { Self { __i_: __i } }
}

impl __map_iterator_61ad {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_21be) -> Self { Self { __i_: __i } }
}

impl __map_iterator_311d {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_d05c) -> Self { Self { __i_: __i } }
}

impl __map_iterator_8796 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_a3f4) -> Self { Self { __i_: __i } }
}

impl __map_iterator_24ac {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_4424) -> Self { Self { __i_: __i } }
}

impl __map_iterator_af26 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_d237) -> Self { Self { __i_: __i } }
}

impl __map_iterator_d297 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_5bfd) -> Self { Self { __i_: __i } }
}

impl __map_iterator_3db5 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_8fad) -> Self { Self { __i_: __i } }
}

impl __map_iterator_10de {
    #[inline]
    pub unsafe fn new___tree_iterator_317c(__i: __tree_iterator_317c) -> Self { Self { __i_: __i } }
}

impl __map_iterator_9930 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_db61) -> Self { Self { __i_: __i } }
}

impl __map_iterator_d85a {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_7fcd) -> Self { Self { __i_: __i } }
}

impl __map_iterator_d8a7 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_26cf) -> Self { Self { __i_: __i } }
}

impl __map_iterator_89b5 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_cf5f) -> Self { Self { __i_: __i } }
}

impl __map_iterator_2743 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_914e) -> Self { Self { __i_: __i } }
}

impl __map_iterator_3d6b {
    #[inline]
    pub unsafe fn new___tree_iterator_e836(__i: __tree_iterator_e836) -> Self { Self { __i_: __i } }
}

impl __map_iterator_0680 {
    #[inline]
    pub unsafe fn new___tree_iterator_2e03(__i: __tree_iterator_2e03) -> Self { Self { __i_: __i } }
}

impl __map_iterator_9546 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_6f39) -> Self { Self { __i_: __i } }
}

impl __map_iterator_f568 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_bb2d) -> Self { Self { __i_: __i } }
}

impl __map_iterator_6d94 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_aebf) -> Self { Self { __i_: __i } }
}

impl __map_iterator_7cb0 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_58a7) -> Self { Self { __i_: __i } }
}

impl __map_iterator_0164 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_1b75) -> Self { Self { __i_: __i } }
}

impl __map_iterator_6b02 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_8fbc) -> Self { Self { __i_: __i } }
}

impl __map_iterator_4a0f {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_02cb) -> Self { Self { __i_: __i } }
}

impl __map_iterator_57c2 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_41b7) -> Self { Self { __i_: __i } }
}

impl __map_iterator_8e77 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_85ef) -> Self { Self { __i_: __i } }
}

impl __map_iterator_e050 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_145d) -> Self { Self { __i_: __i } }
}

impl __map_iterator_a827 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_d7c6) -> Self { Self { __i_: __i } }
}

impl __map_iterator_37b9 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_e97e) -> Self { Self { __i_: __i } }
}

impl __map_iterator_79a5 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_7e95) -> Self { Self { __i_: __i } }
}

impl __map_iterator_cef0 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_c475) -> Self { Self { __i_: __i } }
}

impl __map_iterator_8809 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_0e90) -> Self { Self { __i_: __i } }
}

impl __map_iterator_13f5 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_a274) -> Self { Self { __i_: __i } }
}

impl __map_iterator_148e {
    #[inline]
    pub unsafe fn new___tree_iterator_d060(__i: __tree_iterator_d060) -> Self { Self { __i_: __i } }
}

impl __map_iterator_cb06 {
    #[inline]
    pub unsafe fn new___tree_iterator_1ac4(__i: __tree_iterator_1ac4) -> Self { Self { __i_: __i } }
}

impl __map_iterator_d293 {
    #[inline]
    pub unsafe fn new___tree_iterator_6c58(__i: __tree_iterator_6c58) -> Self { Self { __i_: __i } }
}

impl __map_iterator_4b0a {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_bdb7) -> Self { Self { __i_: __i } }
}

impl __map_iterator_9596 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_5d4c) -> Self { Self { __i_: __i } }
}

impl __map_iterator_aeb3 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_6757) -> Self { Self { __i_: __i } }
}

impl __map_iterator_1c6c {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_96fd) -> Self { Self { __i_: __i } }
}

impl __map_iterator_ccad {
    #[inline]
    pub unsafe fn new___tree_iterator_3734(__i: __tree_iterator_3734) -> Self { Self { __i_: __i } }
}

impl __map_iterator_79a2 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_3dda) -> Self { Self { __i_: __i } }
}

impl __map_iterator_ca39 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_00b2) -> Self { Self { __i_: __i } }
}

impl __map_iterator_4502 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_6baa) -> Self { Self { __i_: __i } }
}

impl __map_iterator_d93b {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_d404) -> Self { Self { __i_: __i } }
}

impl __map_iterator_f1e4 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_42b5) -> Self { Self { __i_: __i } }
}

impl __map_iterator_c526 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_4a96) -> Self { Self { __i_: __i } }
}

impl __map_iterator_183c {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_ff84) -> Self { Self { __i_: __i } }
}

impl __map_iterator_f1ee {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_178d) -> Self { Self { __i_: __i } }
}

impl __map_iterator_1bb1 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_48e7) -> Self { Self { __i_: __i } }
}

impl __map_iterator_2b9f {
    #[inline]
    pub unsafe fn new___tree_iterator_b17b(__i: __tree_iterator_b17b) -> Self { Self { __i_: __i } }
}

impl __map_iterator_4512 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_AstRawString_ptr_Entry_ptr {
        __tree_iterator_d174::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_e269 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_i32_OsrScopeState {
        __tree_iterator_f0f7::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_8192 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_i32_i32 {
        __tree_iterator_730f::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_dd60 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_i32_unordered_set_i32 {
        __tree_iterator_be99::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_aa83 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_i32_InductionVariable_ptr {
        __tree_iterator_d127::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_0f06 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_i32_Int32Constant_ptr {
        __tree_iterator_a60a::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_9c8f {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_i32_SmiConstant_ptr {
        __tree_iterator_5d2e::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_6a1d {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_i32_7628 {
        __tree_iterator_547e::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_0e7c {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_i32_PerContextData {
        __tree_iterator_e942::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_f789 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_i32_cd36 {
        __tree_iterator_fc90::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_9963 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_isize_649c {
        __tree_iterator_a7fc::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_8b3f {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_isize_IntPtrConstant_ptr {
        __tree_iterator_4a4b::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_fc60 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_pair_usize_usize_u32 {
        __tree_iterator_a2d6::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_5ad6 {
    #[inline]
    pub unsafe fn __Cr_op_deref_const_81bc3(this: *const Self) -> *mut pair_const_string_string {
        __tree_iterator_98de::__Cr_op_deref_const_db2c0(&raw const (*this).__i_)
    }
}

impl __map_iterator_c685 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_u32_e47d {
        __tree_iterator_5dd4::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_6750 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_u32_Uint32Constant_ptr {
        __tree_iterator_8364::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_680d {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_u32_NameMap {
        __tree_iterator_2812::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_122f {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_u32_WireBytesRef {
        __tree_iterator_0811::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_0168 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_usize_i32 {
        __tree_iterator_e025::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_f005 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_usize_013f {
        __tree_iterator_5a2f::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_cdfd {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_usize_unique_ptr_WasmCode {
        __tree_iterator_af71::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_d489 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_usize_u32 {
        __tree_iterator_e9f8::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_3409 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_usize_CodeEntryMapInfo {
        __tree_iterator_8a06::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_ea85 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_usize_JitAllocation {
        __tree_iterator_a99e::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_61ad {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_usize_WasmCodePointer {
        __tree_iterator_21be::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_311d {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_usize_Float64Constant_ptr {
        __tree_iterator_d05c::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_8796 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_usize_HeapConstant_ptr {
        __tree_iterator_a3f4::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_24ac {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_usize_70c8 {
        __tree_iterator_4424::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_af26 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_usize_WasmCode_ptr {
        __tree_iterator_d237::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_d297 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_0809 {
        __tree_iterator_5bfd::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_3db5 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_Vector_const_u32_Tree_ptr {
        __tree_iterator_8fad::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_10de {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_Isolate_ptr_HeadAndTail {
        __tree_iterator_317c::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_d85a {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_RootIndex_RootConstant_ptr {
        __tree_iterator_7fcd::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_3d6b {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_MoveKey_Dummy {
        __tree_iterator_e836::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_0680 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_MoveKey_usize {
        __tree_iterator_2e03::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_f568 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_Impl_ptr_Node_ptr {
        __tree_iterator_bb2d::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_6d94 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_3580 {
        __tree_iterator_aebf::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_7cb0 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_2ce0 {
        __tree_iterator_58a7::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_4a0f {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_1e97 {
        __tree_iterator_02cb::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_57c2 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_MapRef_ZoneVector_MapRef {
        __tree_iterator_41b7::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_148e {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_d755 {
        __tree_iterator_d060::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_cb06 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_TopLevelLiveRange_ptr_Vote {
        __tree_iterator_1ac4::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_1c6c {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_OpIndex_de11 {
        __tree_iterator_96fd::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_ccad {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_OpIndex_OpIndex {
        __tree_iterator_3734::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_79a2 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_71cf {
        __tree_iterator_3dda::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_4502 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_ValueNode_ptr_NodeUse {
        __tree_iterator_6baa::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_f1e4 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_6a94 {
        __tree_iterator_42b5::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_f1ee {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_String16_e0de {
        __tree_iterator_178d::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_1bb1 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_String16_BreakpointInfo {
        __tree_iterator_48e7::op_deref(&raw const (*this).__i_)
    }
}

impl __map_iterator_9f29 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_string_MeasureUnit {
        pointer_traits_36c6::pointer_to(__tree_iterator_3d01::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_1271 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_252d {
        pointer_traits_7dc9::pointer_to(__tree_iterator_f7aa::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_4512 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_AstRawString_ptr_Entry_ptr {
        pointer_traits_d94a::pointer_to(__tree_iterator_d174::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_f981 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_void_ptr_ptr_u8_ptr {
        pointer_traits_0160::pointer_to(__tree_iterator_5588::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_6fe5 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_f64_unique_ptr_Task {
        pointer_traits_d245::pointer_to(__tree_iterator_0941::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_5295 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_f64_u32 {
        pointer_traits_pair_const_f64_u32_ptr::pointer_to(__tree_iterator_3062::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_e269 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_i32_OsrScopeState {
        pointer_traits_pair_const_i32_OsrScopeState_ptr::pointer_to(__tree_iterator_f0f7::op_deref(
            &raw const (*this).__i_,
        ))
    }
}

impl __map_iterator_cf98 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_i32_Segment {
        pointer_traits_pair_const_i32_Segment_ptr::pointer_to(__tree_iterator_50e4::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_8192 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_i32_i32 {
        pointer_traits_pair_const_i32_i32_ptr::pointer_to(__tree_iterator_730f::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_4b52 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_i32_JumpInfo {
        pointer_traits_pair_const_i32_JumpInfo_ptr::pointer_to(__tree_iterator_f3ff::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_5e1c {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_i32_5ad5 {
        pointer_traits_5d69::pointer_to(__tree_iterator_8018::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_57e9 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_i32_BasicBlock_ptr {
        pointer_traits_6bb0::pointer_to(__tree_iterator_423b::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_4b45 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_i32_Environment_ptr {
        pointer_traits_0c45::pointer_to(__tree_iterator_b9ff::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_aa83 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_i32_InductionVariable_ptr {
        pointer_traits_c978::pointer_to(__tree_iterator_d127::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_489b {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_i32_PhiMapValue_ptr {
        pointer_traits_276b::pointer_to(__tree_iterator_4bc5::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_f038 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_i32_ContextScopeInfo {
        pointer_traits_801a::pointer_to(__tree_iterator_a6cd::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_0f06 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_i32_Int32Constant_ptr {
        pointer_traits_b801::pointer_to(__tree_iterator_a60a::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_9c8f {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_i32_SmiConstant_ptr {
        pointer_traits_06f5::pointer_to(__tree_iterator_5d2e::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_6a1d {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_i32_7628 {
        pointer_traits_1e1b::pointer_to(__tree_iterator_547e::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_f789 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_i32_cd36 {
        pointer_traits_c583::pointer_to(__tree_iterator_fc90::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_9963 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_isize_649c {
        pointer_traits_219c::pointer_to(__tree_iterator_a7fc::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_8b3f {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_isize_IntPtrConstant_ptr {
        pointer_traits_3424::pointer_to(__tree_iterator_4a4b::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_ecdc {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_pair_i32_String16_f64 {
        pointer_traits_1481::pointer_to(__tree_iterator_2192::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_a97e {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_fa6c {
        pointer_traits_f4aa::pointer_to(__tree_iterator_a2d3::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_5ad6 {
    #[inline]
    pub unsafe fn __Cr_op_arrow_const_aad06(this: *const Self) -> *mut pair_const_string_string {
        pointer_traits_pair_const_string_string_ptr::__Cr_pointer_to_pair_const_string_string_ref_dfeec(
            __tree_iterator_98de::__Cr_op_deref_const_db2c0(&raw const (*this).__i_),
        )
    }
}

impl __map_iterator_5e4a {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_string_unique_ptr_Calendar {
        pointer_traits_420f::pointer_to(__tree_iterator_678a::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_13b8 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_string_d470 {
        pointer_traits_6d9a::pointer_to(__tree_iterator_f541::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_ec0b {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_string_efc8 {
        pointer_traits_cdf7::pointer_to(__tree_iterator_7c45::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_ef54 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_string_OrderedStats {
        pointer_traits_6044::pointer_to(__tree_iterator_d8a4::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_c606 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_string_PhaseStats {
        pointer_traits_pair_const_string_PhaseStats_ptr::pointer_to(__tree_iterator_e782::op_deref(
            &raw const (*this).__i_,
        ))
    }
}

impl __map_iterator_ddf6 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_u32_string {
        pointer_traits_pair_const_u32_string_ptr::pointer_to(__tree_iterator_2329::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_0cae {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_u32_vector_UniqueArray_i8 {
        pointer_traits_0667::pointer_to(__tree_iterator_8dfa::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_51cf {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_u32_u32 {
        pointer_traits_pair_const_u32_u32_ptr::pointer_to(__tree_iterator_ce59::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_c685 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_u32_e47d {
        pointer_traits_2416::pointer_to(__tree_iterator_5dd4::op_deref(&raw const (*this).__i_))
    }
}

impl __Cr___map_iterator_1e81_41e81 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_u32_NodeObservation_ptr {
        pointer_traits_4951::pointer_to(__tree_iterator_f943::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_6750 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_u32_Uint32Constant_ptr {
        pointer_traits_8555::pointer_to(__tree_iterator_8364::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_e02d {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_u32_MovableLabel {
        pointer_traits_pair_const_u32_MovableLabel_ptr::pointer_to(__tree_iterator_0d40::op_deref(
            &raw const (*this).__i_,
        ))
    }
}

impl __map_iterator_680d {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_u32_NameMap {
        pointer_traits_pair_const_u32_NameMap_ptr::pointer_to(__tree_iterator_2812::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_122f {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_u32_WireBytesRef {
        pointer_traits_pair_const_u32_WireBytesRef_ptr::pointer_to(__tree_iterator_0811::op_deref(
            &raw const (*this).__i_,
        ))
    }
}

impl __map_iterator_0168 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_usize_i32 {
        pointer_traits_pair_const_usize_i32_ptr::pointer_to(__tree_iterator_e025::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_f005 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_usize_013f {
        pointer_traits_6e43::pointer_to(__tree_iterator_5a2f::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_cdfd {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_usize_unique_ptr_WasmCode {
        pointer_traits_9bdd::pointer_to(__tree_iterator_af71::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_10aa {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_usize_RangeStack {
        pointer_traits_pair_const_usize_RangeStack_ptr::pointer_to(__tree_iterator_401f::op_deref(
            &raw const (*this).__i_,
        ))
    }
}

impl __map_iterator_3409 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_usize_CodeEntryMapInfo {
        pointer_traits_d6c0::pointer_to(__tree_iterator_8a06::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_ea85 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_usize_JitAllocation {
        pointer_traits_547c::pointer_to(__tree_iterator_a99e::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_99a7 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_usize_JitPage_ptr {
        pointer_traits_pair_const_usize_JitPage_ptr_ptr::pointer_to(__tree_iterator_1fab::op_deref(
            &raw const (*this).__i_,
        ))
    }
}

impl __map_iterator_61ad {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_usize_WasmCodePointer {
        pointer_traits_7765::pointer_to(__tree_iterator_21be::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_311d {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_usize_Float64Constant_ptr {
        pointer_traits_c651::pointer_to(__tree_iterator_d05c::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_8796 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_usize_HeapConstant_ptr {
        pointer_traits_ae64::pointer_to(__tree_iterator_a3f4::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_24ac {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_usize_70c8 {
        pointer_traits_aa3e::pointer_to(__tree_iterator_4424::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_d297 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_0809 {
        pointer_traits_a4c2::pointer_to(__tree_iterator_5bfd::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_3db5 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_Vector_const_u32_Tree_ptr {
        pointer_traits_3986::pointer_to(__tree_iterator_8fad::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_10de {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_Isolate_ptr_HeadAndTail {
        pointer_traits_9042::pointer_to(__tree_iterator_317c::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_9930 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_Label_ptr_vector_i32 {
        pointer_traits_7fdc::pointer_to(__tree_iterator_db61::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_d85a {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_RootIndex_RootConstant_ptr {
        pointer_traits_0143::pointer_to(__tree_iterator_7fcd::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_d8a7 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_Tagged_Smi_u32 {
        pointer_traits_pair_const_Tagged_Smi_u32_ptr::pointer_to(__tree_iterator_26cf::op_deref(
            &raw const (*this).__i_,
        ))
    }
}

impl __map_iterator_89b5 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_Zone_ptr_usize {
        pointer_traits_pair_const_Zone_ptr_usize_ptr::pointer_to(__tree_iterator_cf5f::op_deref(
            &raw const (*this).__i_,
        ))
    }
}

impl __map_iterator_2743 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_6e40 {
        pointer_traits_cd20::pointer_to(__tree_iterator_914e::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_0680 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_MoveKey_usize {
        pointer_traits_pair_const_MoveKey_usize_ptr::pointer_to(__tree_iterator_2e03::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_9546 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_Impl_ptr_vector_Node_ptr {
        pointer_traits_6981::pointer_to(__tree_iterator_6f39::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_f568 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_Impl_ptr_Node_ptr {
        pointer_traits_pair_const_Impl_ptr_Node_ptr_ptr::pointer_to(__tree_iterator_bb2d::op_deref(
            &raw const (*this).__i_,
        ))
    }
}

impl __map_iterator_6d94 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_3580 {
        pointer_traits_b36a::pointer_to(__tree_iterator_aebf::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_7cb0 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_2ce0 {
        pointer_traits_de2c::pointer_to(__tree_iterator_58a7::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_0164 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_4d17 {
        pointer_traits_a52d::pointer_to(__tree_iterator_1b75::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_6b02 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_InstructionOperand_i32 {
        pointer_traits_33bd::pointer_to(__tree_iterator_8fbc::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_4a0f {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_1e97 {
        pointer_traits_d5ab::pointer_to(__tree_iterator_02cb::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_57c2 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_MapRef_ZoneVector_MapRef {
        pointer_traits_081e::pointer_to(__tree_iterator_41b7::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_e050 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_Node_ptr_e8ba {
        pointer_traits_da9d::pointer_to(__tree_iterator_145d::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_8809 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_RpoNumber_2a84 {
        pointer_traits_2527::pointer_to(__tree_iterator_0e90::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_13f5 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_RpoNumber_a982 {
        pointer_traits_2110::pointer_to(__tree_iterator_a274::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_cb06 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_TopLevelLiveRange_ptr_Vote {
        pointer_traits_77be::pointer_to(__tree_iterator_1ac4::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_d293 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_TopLevelLiveRange_ptr_i32 {
        pointer_traits_831a::pointer_to(__tree_iterator_6c58::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_4b0a {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_7cc8 {
        pointer_traits_2422::pointer_to(__tree_iterator_bdb7::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_1c6c {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_OpIndex_de11 {
        pointer_traits_fca2::pointer_to(__tree_iterator_96fd::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_79a2 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_71cf {
        pointer_traits_213d::pointer_to(__tree_iterator_3dda::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_ca39 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_303e {
        pointer_traits_a913::pointer_to(__tree_iterator_00b2::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_4502 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_ValueNode_ptr_NodeUse {
        pointer_traits_fc00::pointer_to(__tree_iterator_6baa::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_d93b {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_ValueNode_ptr_Range {
        pointer_traits_e307::pointer_to(__tree_iterator_d404::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_f1e4 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_6a94 {
        pointer_traits_4185::pointer_to(__tree_iterator_42b5::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_c526 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_Key_5a77 {
        pointer_traits_e26d::pointer_to(__tree_iterator_4a96::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_183c {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_String16_094e {
        pointer_traits_3cc4::pointer_to(__tree_iterator_ff84::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_1bb1 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_String16_BreakpointInfo {
        pointer_traits_2ef7::pointer_to(__tree_iterator_48e7::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_2b9f {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_void_ptr_HeadAndTail {
        pointer_traits_0029::pointer_to(__tree_iterator_b17b::op_deref(&raw const (*this).__i_))
    }
}

impl __map_iterator_4512 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_d174::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_f981 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_5588::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_e269 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_f0f7::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_8192 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_730f::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_dd60 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_be99::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_aa83 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_d127::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_0f06 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_a60a::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_9c8f {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_5d2e::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_6a1d {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_547e::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_0e7c {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_e942::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_f789 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_fc90::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_9963 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_a7fc::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_8b3f {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_4a4b::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_fc60 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_a2d6::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_a97e {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_a2d3::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_5ad6 {
    #[inline]
    pub unsafe fn __Cr_op_inc_cbe74(this: *mut Self) -> *mut Self {
        __tree_iterator_98de::__Cr_op_inc_fa61e(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_4b37 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_846b::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_ef54 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_d8a4::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_c606 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_e782::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_c685 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_5dd4::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_6750 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_8364::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_680d {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_2812::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_122f {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_0811::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_0168 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_e025::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_f005 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_5a2f::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_cdfd {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_af71::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_d489 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_e9f8::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_10aa {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_401f::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_3409 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_8a06::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_ea85 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_a99e::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_99a7 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_1fab::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_61ad {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_21be::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_311d {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_d05c::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_8796 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_a3f4::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_24ac {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_4424::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_af26 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_d237::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_d297 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_5bfd::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_3db5 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_8fad::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_10de {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_317c::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_d85a {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_7fcd::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_3d6b {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_e836::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_0680 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_2e03::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_f568 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_bb2d::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_6d94 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_aebf::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_7cb0 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_58a7::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_4a0f {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_02cb::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_57c2 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_41b7::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_148e {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_d060::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_cb06 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_1ac4::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_1c6c {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_96fd::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_ccad {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_3734::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_79a2 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_3dda::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_4502 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_6baa::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_f1e4 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_42b5::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_f1ee {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_178d::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_1bb1 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_48e7::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_2b9f {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_b17b::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_4512 {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let t = *this;
        Self::op_inc(this);
        t
    }
}

impl __map_iterator_f981 {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let t = *this;
        Self::op_inc(this);
        t
    }
}

impl __map_iterator_8192 {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let t = *this;
        Self::op_inc(this);
        t
    }
}

impl __map_iterator_3409 {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let t = *this;
        Self::op_inc(this);
        t
    }
}

impl __map_iterator_ea85 {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let t = *this;
        Self::op_inc(this);
        t
    }
}

impl __map_iterator_99a7 {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let t = *this;
        Self::op_inc(this);
        t
    }
}

impl __map_iterator_3db5 {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let t = *this;
        Self::op_inc(this);
        t
    }
}

impl __map_iterator_1c6c {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let t = *this;
        Self::op_inc(this);
        t
    }
}

impl __map_iterator_8192 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        __tree_iterator_730f::op_dec(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_cdfd {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        __tree_iterator_af71::op_dec(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_3409 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        __tree_iterator_8a06::op_dec(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_ea85 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        __tree_iterator_a99e::op_dec(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_99a7 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        __tree_iterator_1fab::op_dec(&raw mut (*this).__i_);
        this
    }
}

impl __map_iterator_ea85 {
    #[inline]
    pub unsafe fn op_post_dec(this: *mut Self, p1: i32) -> Self {
        let t = *this;
        Self::op_dec(this);
        t
    }
}

impl __map_iterator_99a7 {
    #[inline]
    pub unsafe fn op_post_dec(this: *mut Self, p1: i32) -> Self {
        let t = *this;
        Self::op_dec(this);
        t
    }
}

#[inline]
pub unsafe fn op_eq___map_iterator_ea85_ref(__x: __map_iterator_ea85, __y: __map_iterator_ea85) -> bool {
    op_eq___tree_iterator_a99e_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_4a0f_ref(__x: __map_iterator_4a0f, __y: __map_iterator_4a0f) -> bool {
    op_eq___tree_iterator_02cb_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_99a7_ref(__x: __map_iterator_99a7, __y: __map_iterator_99a7) -> bool {
    op_eq___tree_iterator_1fab_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_c526_ref(__x: __map_iterator_c526, __y: __map_iterator_c526) -> bool {
    op_eq___tree_iterator_4a96_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_2743_ref(__x: __map_iterator_2743, __y: __map_iterator_2743) -> bool {
    op_eq___tree_iterator_914e_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_10aa_ref(__x: __map_iterator_10aa, __y: __map_iterator_10aa) -> bool {
    op_eq___tree_iterator_401f_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_ef54_ref(__x: __map_iterator_ef54, __y: __map_iterator_ef54) -> bool {
    op_eq___tree_iterator_d8a4_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_7cb0_ref(__x: __map_iterator_7cb0, __y: __map_iterator_7cb0) -> bool {
    op_eq___tree_iterator_58a7_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_57e9_ref(__x: __map_iterator_57e9, __y: __map_iterator_57e9) -> bool {
    op_eq___tree_iterator_423b_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_183c_ref(__x: __map_iterator_183c, __y: __map_iterator_183c) -> bool {
    op_eq___tree_iterator_ff84_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_1c6c_ref(__x: __map_iterator_1c6c, __y: __map_iterator_1c6c) -> bool {
    op_eq___tree_iterator_96fd_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_1e81_ref(
    __x: __Cr___map_iterator_1e81_41e81,
    __y: __Cr___map_iterator_1e81_41e81,
) -> bool {
    op_eq___tree_iterator_f943_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_d93b_ref(__x: __map_iterator_d93b, __y: __map_iterator_d93b) -> bool {
    op_eq___tree_iterator_d404_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_5295_ref(__x: __map_iterator_5295, __y: __map_iterator_5295) -> bool {
    op_eq___tree_iterator_3062_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_f981_ref(__x: __map_iterator_f981, __y: __map_iterator_f981) -> bool {
    op_eq___tree_iterator_5588_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_5ad6_ref(__x: __map_iterator_5ad6, __y: __map_iterator_5ad6) -> bool {
    op_eq___tree_iterator_98de_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_c685_ref(__x: __map_iterator_c685, __y: __map_iterator_c685) -> bool {
    op_eq___tree_iterator_5dd4_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_8809_ref(__x: __map_iterator_8809, __y: __map_iterator_8809) -> bool {
    op_eq___tree_iterator_0e90_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_0f06_ref(__x: __map_iterator_0f06, __y: __map_iterator_0f06) -> bool {
    op_eq___tree_iterator_a60a_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_cb06_ref(__x: __map_iterator_cb06, __y: __map_iterator_cb06) -> bool {
    op_eq___tree_iterator_1ac4_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_3409_ref(__x: __map_iterator_3409, __y: __map_iterator_3409) -> bool {
    op_eq___tree_iterator_8a06_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_8796_ref(__x: __map_iterator_8796, __y: __map_iterator_8796) -> bool {
    op_eq___tree_iterator_a3f4_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_d85a_ref(__x: __map_iterator_d85a, __y: __map_iterator_d85a) -> bool {
    op_eq___tree_iterator_7fcd_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_148e_ref(__x: __map_iterator_148e, __y: __map_iterator_148e) -> bool {
    op_eq___tree_iterator_d060_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_ccad_ref(__x: __map_iterator_ccad, __y: __map_iterator_ccad) -> bool {
    op_eq___tree_iterator_3734_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_9c8f_ref(__x: __map_iterator_9c8f, __y: __map_iterator_9c8f) -> bool {
    op_eq___tree_iterator_5d2e_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_311d_ref(__x: __map_iterator_311d, __y: __map_iterator_311d) -> bool {
    op_eq___tree_iterator_d05c_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_10de_ref(__x: __map_iterator_10de, __y: __map_iterator_10de) -> bool {
    op_eq___tree_iterator_317c_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_e050_ref(__x: __map_iterator_e050, __y: __map_iterator_e050) -> bool {
    op_eq___tree_iterator_145d_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_f1e4_ref(__x: __map_iterator_f1e4, __y: __map_iterator_f1e4) -> bool {
    op_eq___tree_iterator_42b5_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_cdfd_ref(__x: __map_iterator_cdfd, __y: __map_iterator_cdfd) -> bool {
    op_eq___tree_iterator_af71_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_c606_ref(__x: __map_iterator_c606, __y: __map_iterator_c606) -> bool {
    op_eq___tree_iterator_e782_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_0168_ref(__x: __map_iterator_0168, __y: __map_iterator_0168) -> bool {
    op_eq___tree_iterator_e025_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_f038_ref(__x: __map_iterator_f038, __y: __map_iterator_f038) -> bool {
    op_eq___tree_iterator_a6cd_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_122f_ref(__x: __map_iterator_122f, __y: __map_iterator_122f) -> bool {
    op_eq___tree_iterator_0811_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_ec0b_ref(__x: __map_iterator_ec0b, __y: __map_iterator_ec0b) -> bool {
    op_eq___tree_iterator_7c45_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_6b02_ref(__x: __map_iterator_6b02, __y: __map_iterator_6b02) -> bool {
    op_eq___tree_iterator_8fbc_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_79a2_ref(__x: __map_iterator_79a2, __y: __map_iterator_79a2) -> bool {
    op_eq___tree_iterator_3dda_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_c6bf_ref(__x: __map_iterator_c6bf, __y: __map_iterator_c6bf) -> bool {
    op_eq___tree_iterator_9e58_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_ca39_ref(__x: __map_iterator_ca39, __y: __map_iterator_ca39) -> bool {
    crate::src::copies::lib::__tree::op_eq(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_d8a7_ref(__x: __map_iterator_d8a7, __y: __map_iterator_d8a7) -> bool {
    op_eq___tree_iterator_26cf_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_5e1c_ref(__x: __map_iterator_5e1c, __y: __map_iterator_5e1c) -> bool {
    op_eq___tree_iterator_8018_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_4b0a_ref(__x: __map_iterator_4b0a, __y: __map_iterator_4b0a) -> bool {
    op_eq___tree_iterator_bdb7_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_a97e_ref(__x: __map_iterator_a97e, __y: __map_iterator_a97e) -> bool {
    op_eq___tree_iterator_a2d3_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_8b3f_ref(__x: __map_iterator_8b3f, __y: __map_iterator_8b3f) -> bool {
    op_eq___tree_iterator_4a4b_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_6d94_ref(__x: __map_iterator_6d94, __y: __map_iterator_6d94) -> bool {
    op_eq___tree_iterator_aebf_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_ecdc_ref(__x: __map_iterator_ecdc, __y: __map_iterator_ecdc) -> bool {
    op_eq___tree_iterator_2192_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_5e4a_ref(__x: __map_iterator_5e4a, __y: __map_iterator_5e4a) -> bool {
    op_eq___tree_iterator_678a_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_6750_ref(__x: __map_iterator_6750, __y: __map_iterator_6750) -> bool {
    op_eq___tree_iterator_8364_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_2b9f_ref(__x: __map_iterator_2b9f, __y: __map_iterator_2b9f) -> bool {
    op_eq___tree_iterator_b17b_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_680d_ref(__x: __map_iterator_680d, __y: __map_iterator_680d) -> bool {
    op_eq___tree_iterator_2812_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_e269_ref(__x: __map_iterator_e269, __y: __map_iterator_e269) -> bool {
    op_eq___tree_iterator_f0f7_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_6a1d_ref(__x: __map_iterator_6a1d, __y: __map_iterator_6a1d) -> bool {
    op_eq___tree_iterator_547e_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_3db5_ref(__x: __map_iterator_3db5, __y: __map_iterator_3db5) -> bool {
    op_eq___tree_iterator_8fad_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_24ac_ref(__x: __map_iterator_24ac, __y: __map_iterator_24ac) -> bool {
    op_eq___tree_iterator_4424_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_f789_ref(__x: __map_iterator_f789, __y: __map_iterator_f789) -> bool {
    op_eq___tree_iterator_fc90_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq(__x: __map_iterator_0164, __y: __map_iterator_0164) -> bool {
    op_eq___tree_iterator_1b75_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_13b8_ref(__x: __map_iterator_13b8, __y: __map_iterator_13b8) -> bool {
    op_eq___tree_iterator_f541_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_13f5_ref(__x: __map_iterator_13f5, __y: __map_iterator_13f5) -> bool {
    op_eq___tree_iterator_a274_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_0680_ref(__x: __map_iterator_0680, __y: __map_iterator_0680) -> bool {
    op_eq___tree_iterator_2e03_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_3d6b_ref(__x: __map_iterator_3d6b, __y: __map_iterator_3d6b) -> bool {
    op_eq___tree_iterator_e836_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_d293_ref(__x: __map_iterator_d293, __y: __map_iterator_d293) -> bool {
    op_eq___tree_iterator_6c58_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_d297_ref(__x: __map_iterator_d297, __y: __map_iterator_d297) -> bool {
    op_eq___tree_iterator_5bfd_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_ea85_ref(__x: __map_iterator_ea85, __y: __map_iterator_ea85) -> bool {
    op_ne___tree_iterator_a99e_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_4a0f_ref(__x: __map_iterator_4a0f, __y: __map_iterator_4a0f) -> bool {
    op_ne___tree_iterator_02cb_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_99a7_ref(__x: __map_iterator_99a7, __y: __map_iterator_99a7) -> bool {
    op_ne___tree_iterator_1fab_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_c526_ref(__x: __map_iterator_c526, __y: __map_iterator_c526) -> bool {
    op_ne___tree_iterator_4a96_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_aa83_ref(__x: __map_iterator_aa83, __y: __map_iterator_aa83) -> bool {
    op_ne___tree_iterator_d127_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_10aa_ref(__x: __map_iterator_10aa, __y: __map_iterator_10aa) -> bool {
    op_ne___tree_iterator_401f_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_1271_ref(__x: __map_iterator_1271, __y: __map_iterator_1271) -> bool {
    op_ne___tree_iterator_f7aa_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_ef54_ref(__x: __map_iterator_ef54, __y: __map_iterator_ef54) -> bool {
    op_ne___tree_iterator_d8a4_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_89b5_ref(__x: __map_iterator_89b5, __y: __map_iterator_89b5) -> bool {
    op_ne___tree_iterator_cf5f_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_7cb0_ref(__x: __map_iterator_7cb0, __y: __map_iterator_7cb0) -> bool {
    op_ne___tree_iterator_58a7_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_4b52_ref(__x: __map_iterator_4b52, __y: __map_iterator_4b52) -> bool {
    op_ne___tree_iterator_f3ff_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_0cae_ref(__x: __map_iterator_0cae, __y: __map_iterator_0cae) -> bool {
    op_ne___tree_iterator_8dfa_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_dd60_ref(__x: __map_iterator_dd60, __y: __map_iterator_dd60) -> bool {
    op_ne___tree_iterator_be99_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_1c6c_ref(__x: __map_iterator_1c6c, __y: __map_iterator_1c6c) -> bool {
    op_ne___tree_iterator_96fd_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_d93b_ref(__x: __map_iterator_d93b, __y: __map_iterator_d93b) -> bool {
    op_ne___tree_iterator_d404_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_9963_ref(__x: __map_iterator_9963, __y: __map_iterator_9963) -> bool {
    op_ne___tree_iterator_a7fc_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_9546_ref(__x: __map_iterator_9546, __y: __map_iterator_9546) -> bool {
    op_ne___tree_iterator_6f39_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_0e7c_ref(__x: __map_iterator_0e7c, __y: __map_iterator_0e7c) -> bool {
    op_ne___tree_iterator_e942_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_f981_ref(__x: __map_iterator_f981, __y: __map_iterator_f981) -> bool {
    op_ne___tree_iterator_5588_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_5ad6_ref(__x: __map_iterator_5ad6, __y: __map_iterator_5ad6) -> bool {
    op_ne___tree_iterator_98de_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_4b37_ref(__x: __map_iterator_4b37, __y: __map_iterator_4b37) -> bool {
    op_ne___tree_iterator_846b_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_c685_ref(__x: __map_iterator_c685, __y: __map_iterator_c685) -> bool {
    op_ne___tree_iterator_5dd4_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_cf98_ref(__x: __map_iterator_cf98, __y: __map_iterator_cf98) -> bool {
    op_ne___tree_iterator_50e4_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_61ad_ref(__x: __map_iterator_61ad, __y: __map_iterator_61ad) -> bool {
    op_ne___tree_iterator_21be_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_0f06_ref(__x: __map_iterator_0f06, __y: __map_iterator_0f06) -> bool {
    op_ne___tree_iterator_a60a_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_3409_ref(__x: __map_iterator_3409, __y: __map_iterator_3409) -> bool {
    op_ne___tree_iterator_8a06_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_8796_ref(__x: __map_iterator_8796, __y: __map_iterator_8796) -> bool {
    op_ne___tree_iterator_a3f4_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_d85a_ref(__x: __map_iterator_d85a, __y: __map_iterator_d85a) -> bool {
    op_ne___tree_iterator_7fcd_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_ddf6_ref(__x: __map_iterator_ddf6, __y: __map_iterator_ddf6) -> bool {
    op_ne___tree_iterator_2329_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_1bb1_ref(__x: __map_iterator_1bb1, __y: __map_iterator_1bb1) -> bool {
    op_ne___tree_iterator_48e7_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_4b45_ref(__x: __map_iterator_4b45, __y: __map_iterator_4b45) -> bool {
    op_ne___tree_iterator_b9ff_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_9c8f_ref(__x: __map_iterator_9c8f, __y: __map_iterator_9c8f) -> bool {
    op_ne___tree_iterator_5d2e_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_f005_ref(__x: __map_iterator_f005, __y: __map_iterator_f005) -> bool {
    op_ne___tree_iterator_5a2f_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_311d_ref(__x: __map_iterator_311d, __y: __map_iterator_311d) -> bool {
    op_ne___tree_iterator_d05c_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_f1e4_ref(__x: __map_iterator_f1e4, __y: __map_iterator_f1e4) -> bool {
    op_ne___tree_iterator_42b5_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_cdfd_ref(__x: __map_iterator_cdfd, __y: __map_iterator_cdfd) -> bool {
    op_ne___tree_iterator_af71_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_c606_ref(__x: __map_iterator_c606, __y: __map_iterator_c606) -> bool {
    op_ne___tree_iterator_e782_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_d489_ref(__x: __map_iterator_d489, __y: __map_iterator_d489) -> bool {
    op_ne___tree_iterator_e9f8_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne(__x: __map_iterator_0168, __y: __map_iterator_0168) -> bool {
    op_ne___tree_iterator_e025_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_af26_ref(__x: __map_iterator_af26, __y: __map_iterator_af26) -> bool {
    op_ne___tree_iterator_d237_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_f038_ref(__x: __map_iterator_f038, __y: __map_iterator_f038) -> bool {
    op_ne___tree_iterator_a6cd_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_122f_ref(__x: __map_iterator_122f, __y: __map_iterator_122f) -> bool {
    op_ne___tree_iterator_0811_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_79a2_ref(__x: __map_iterator_79a2, __y: __map_iterator_79a2) -> bool {
    op_ne___tree_iterator_3dda_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_4502_ref(__x: __map_iterator_4502, __y: __map_iterator_4502) -> bool {
    op_ne___tree_iterator_6baa_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_8192_ref(__x: __map_iterator_8192, __y: __map_iterator_8192) -> bool {
    op_ne___tree_iterator_730f_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_ca39_ref(__x: __map_iterator_ca39, __y: __map_iterator_ca39) -> bool {
    crate::src::copies::lib::__tree::op_ne(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_4b0a_ref(__x: __map_iterator_4b0a, __y: __map_iterator_4b0a) -> bool {
    op_ne___tree_iterator_bdb7_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_8b3f_ref(__x: __map_iterator_8b3f, __y: __map_iterator_8b3f) -> bool {
    op_ne___tree_iterator_4a4b_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_6d94_ref(__x: __map_iterator_6d94, __y: __map_iterator_6d94) -> bool {
    op_ne___tree_iterator_aebf_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_9930_ref(__x: __map_iterator_9930, __y: __map_iterator_9930) -> bool {
    op_ne___tree_iterator_db61_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_6750_ref(__x: __map_iterator_6750, __y: __map_iterator_6750) -> bool {
    op_ne___tree_iterator_8364_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_57c2_ref(__x: __map_iterator_57c2, __y: __map_iterator_57c2) -> bool {
    op_ne___tree_iterator_41b7_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_680d_ref(__x: __map_iterator_680d, __y: __map_iterator_680d) -> bool {
    op_ne___tree_iterator_2812_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_f1ee_ref(__x: __map_iterator_f1ee, __y: __map_iterator_f1ee) -> bool {
    op_ne___tree_iterator_178d_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_e269_ref(__x: __map_iterator_e269, __y: __map_iterator_e269) -> bool {
    op_ne___tree_iterator_f0f7_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_fc60_ref(__x: __map_iterator_fc60, __y: __map_iterator_fc60) -> bool {
    op_ne___tree_iterator_a2d6_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_6a1d_ref(__x: __map_iterator_6a1d, __y: __map_iterator_6a1d) -> bool {
    op_ne___tree_iterator_547e_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_3db5_ref(__x: __map_iterator_3db5, __y: __map_iterator_3db5) -> bool {
    op_ne___tree_iterator_8fad_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_24ac_ref(__x: __map_iterator_24ac, __y: __map_iterator_24ac) -> bool {
    op_ne___tree_iterator_4424_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_f789_ref(__x: __map_iterator_f789, __y: __map_iterator_f789) -> bool {
    op_ne___tree_iterator_fc90_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_4512_ref(__x: __map_iterator_4512, __y: __map_iterator_4512) -> bool {
    op_ne___tree_iterator_d174_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_9f29_ref(__x: __map_iterator_9f29, __y: __map_iterator_9f29) -> bool {
    op_ne___tree_iterator_3d01_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_f568_ref(__x: __map_iterator_f568, __y: __map_iterator_f568) -> bool {
    op_ne___tree_iterator_bb2d_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_d297_ref(__x: __map_iterator_d297, __y: __map_iterator_d297) -> bool {
    op_ne___tree_iterator_5bfd_ref(__x.__i_, __y.__i_)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_2ba0 {
    pub __i_: __tree_const_iterator_717c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_ad15 {
    pub __i_: __tree_const_iterator_bc52,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_7f20 {
    pub __i_: __tree_const_iterator_e3e2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_b41e {
    pub __i_: __tree_const_iterator_32cd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_e014 {
    pub __i_: __tree_const_iterator_ff28,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_e44f {
    pub __i_: __tree_const_iterator_593e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_7d36 {
    pub __i_: __tree_const_iterator_5da7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_ac2a {
    pub __i_: __tree_const_iterator_e8ab,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_fd8a {
    pub __i_: __tree_const_iterator_c797,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_937a {
    pub __i_: __tree_const_iterator_f790,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_09a6 {
    pub __i_: __tree_const_iterator_58f6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_407a {
    pub __i_: __tree_const_iterator_055c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_8184 {
    pub __i_: __tree_const_iterator_4e56,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_2991 {
    pub __i_: __tree_const_iterator_b3e7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_ed8c {
    pub __i_: __tree_const_iterator_c97b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_4167 {
    pub __i_: __tree_const_iterator_9ebc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_5659 {
    pub __i_: __tree_const_iterator_9d58,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_c9b9 {
    pub __i_: __tree_const_iterator_19bc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_2e1c {
    pub __i_: __tree_const_iterator_d5e7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_6682 {
    pub __i_: __tree_const_iterator_feec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_3a5f {
    pub __i_: __tree_const_iterator_357b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_9dff {
    pub __i_: __tree_const_iterator_14ea,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_36ab {
    pub __i_: __tree_const_iterator_5075,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_a406 {
    pub __i_: __tree_const_iterator_54ee,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_3efa {
    pub __i_: __tree_const_iterator_61d0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_60b9 {
    pub __i_: __tree_const_iterator_6421,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_8281 {
    pub __i_: __tree_const_iterator_3291,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_66d9 {
    pub __i_: __tree_const_iterator_e556,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_a240 {
    pub __i_: __tree_const_iterator_6d97,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_51c6 {
    pub __i_: __tree_const_iterator_238d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_5da6 {
    pub __i_: __tree_const_iterator_85c9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_4407 {
    pub __i_: __tree_const_iterator_1824,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_e3c1 {
    pub __i_: __tree_const_iterator_e979,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_078e {
    pub __i_: __tree_const_iterator_7fff,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_e184 {
    pub __i_: __tree_const_iterator_0dae,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_9acb {
    pub __i_: __tree_const_iterator_dbcb,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_cb7d {
    pub __i_: __tree_const_iterator_93dc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_7a7e {
    pub __i_: __tree_const_iterator_ad51,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_ce21 {
    pub __i_: __tree_const_iterator_fb22,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_75f7 {
    pub __i_: __tree_const_iterator_90fb,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_2c4c {
    pub __i_: __tree_const_iterator_5906,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_34de {
    pub __i_: __tree_const_iterator_ec29,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_f273 {
    pub __i_: __tree_const_iterator_6db2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_94d5 {
    pub __i_: __tree_const_iterator_eebf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_6ef8 {
    pub __i_: __tree_const_iterator_e1c7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_bd98 {
    pub __i_: __tree_const_iterator_127a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_c5cf {
    pub __i_: __tree_const_iterator_9e79,
}

impl __map_const_iterator_09a6 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i_: __tree_const_iterator_58f6::new() } }
}

impl __map_const_iterator_c9b9 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i_: __tree_const_iterator_19bc::new() } }
}

impl __map_const_iterator_2e1c {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i_: __tree_const_iterator_d5e7::new() } }
}

impl __map_const_iterator_8281 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i_: __tree_const_iterator_3291::new() } }
}

impl __map_const_iterator_75f7 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i_: __tree_const_iterator_90fb::new() } }
}

impl __map_const_iterator_34de {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i_: __tree_const_iterator_ec29::new() } }
}

impl __map_const_iterator_f273 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i_: __tree_const_iterator_6db2::new() } }
}

impl __map_const_iterator_94d5 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i_: __tree_const_iterator_eebf::new() } }
}

impl __map_const_iterator_6ef8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i_: __tree_const_iterator_e1c7::new() } }
}

impl __map_const_iterator_bd98 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i_: __tree_const_iterator_127a::new() } }
}

impl __map_const_iterator_c5cf {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i_: __tree_const_iterator_9e79::new() } }
}

impl __map_const_iterator_2ba0 {
    #[inline]
    pub unsafe fn new(__i: __tree_const_iterator_717c) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_ad15 {
    #[inline]
    pub unsafe fn new(__i: __tree_const_iterator_bc52) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_7f20 {
    #[inline]
    pub unsafe fn new(__i: __tree_const_iterator_e3e2) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_b41e {
    #[inline]
    pub unsafe fn new(__i: __tree_const_iterator_32cd) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_e014 {
    #[inline]
    pub unsafe fn new(__i: __tree_const_iterator_ff28) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_e44f {
    #[inline]
    pub unsafe fn new(__i: __tree_const_iterator_593e) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_7d36 {
    #[inline]
    pub unsafe fn new___tree_const_iterator_5da7(__i: __tree_const_iterator_5da7) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_ac2a {
    #[inline]
    pub unsafe fn new(__i: __tree_const_iterator_e8ab) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_fd8a {
    #[inline]
    pub unsafe fn new(__i: __tree_const_iterator_c797) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_937a {
    #[inline]
    pub unsafe fn new(__i: __tree_const_iterator_f790) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_09a6 {
    #[inline]
    pub unsafe fn new___tree_const_iterator_58f6(__i: __tree_const_iterator_58f6) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_407a {
    #[inline]
    pub unsafe fn new(__i: __tree_const_iterator_055c) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_8184 {
    #[inline]
    pub unsafe fn new(__i: __tree_const_iterator_4e56) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_2991 {
    #[inline]
    pub unsafe fn new(__i: __tree_const_iterator_b3e7) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_ed8c {
    #[inline]
    pub unsafe fn new(__i: __tree_const_iterator_c97b) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_4167 {
    #[inline]
    pub unsafe fn new(__i: __tree_const_iterator_9ebc) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_5659 {
    #[inline]
    pub unsafe fn new(__i: __tree_const_iterator_9d58) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_6682 {
    #[inline]
    pub unsafe fn new(__i: __tree_const_iterator_feec) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_3a5f {
    #[inline]
    pub unsafe fn new(__i: __tree_const_iterator_357b) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_9dff {
    #[inline]
    pub unsafe fn new(__i: __tree_const_iterator_14ea) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_36ab {
    #[inline]
    pub unsafe fn new(__i: __tree_const_iterator_5075) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_a406 {
    #[inline]
    pub unsafe fn new(__i: __tree_const_iterator_54ee) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_3efa {
    #[inline]
    pub unsafe fn new(__i: __tree_const_iterator_61d0) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_60b9 {
    #[inline]
    pub unsafe fn new(__i: __tree_const_iterator_6421) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_8281 {
    #[inline]
    pub unsafe fn new___tree_const_iterator_3291(__i: __tree_const_iterator_3291) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_66d9 {
    #[inline]
    pub unsafe fn new(__i: __tree_const_iterator_e556) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_a240 {
    #[inline]
    pub unsafe fn new(__i: __tree_const_iterator_6d97) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_5da6 {
    #[inline]
    pub unsafe fn new___tree_const_iterator_85c9(__i: __tree_const_iterator_85c9) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_e3c1 {
    #[inline]
    pub unsafe fn new___tree_const_iterator_e979(__i: __tree_const_iterator_e979) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_078e {
    #[inline]
    pub unsafe fn new___tree_const_iterator_7fff(__i: __tree_const_iterator_7fff) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_e184 {
    #[inline]
    pub unsafe fn new___tree_const_iterator_0dae(__i: __tree_const_iterator_0dae) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_9acb {
    #[inline]
    pub unsafe fn new___tree_const_iterator_dbcb(__i: __tree_const_iterator_dbcb) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_cb7d {
    #[inline]
    pub unsafe fn new(__i: __tree_const_iterator_93dc) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_7a7e {
    #[inline]
    pub unsafe fn new(__i: __tree_const_iterator_ad51) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_ce21 {
    #[inline]
    pub unsafe fn new(__i: __tree_const_iterator_fb22) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_75f7 {
    #[inline]
    pub unsafe fn new___tree_const_iterator_90fb(__i: __tree_const_iterator_90fb) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_2c4c {
    #[inline]
    pub unsafe fn new(__i: __tree_const_iterator_5906) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_34de {
    #[inline]
    pub unsafe fn new___tree_const_iterator_ec29(__i: __tree_const_iterator_ec29) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_f273 {
    #[inline]
    pub unsafe fn new___tree_const_iterator_6db2(__i: __tree_const_iterator_6db2) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_94d5 {
    #[inline]
    pub unsafe fn new___tree_const_iterator_eebf(__i: __tree_const_iterator_eebf) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_6ef8 {
    #[inline]
    pub unsafe fn new___tree_const_iterator_e1c7(__i: __tree_const_iterator_e1c7) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_bd98 {
    #[inline]
    pub unsafe fn new___tree_const_iterator_127a(__i: __tree_const_iterator_127a) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_c5cf {
    #[inline]
    pub unsafe fn new___tree_const_iterator_9e79(__i: __tree_const_iterator_9e79) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_c9b9 {
    #[inline]
    pub unsafe fn new___map_iterator_ef54(__i: __map_iterator_ef54) -> Self {
        Self { __i_: __tree_const_iterator_19bc::new___tree_iterator_d8a4(__i.__i_) }
    }
}

impl __map_const_iterator_2e1c {
    #[inline]
    pub unsafe fn new___map_iterator_c606(__i: __map_iterator_c606) -> Self {
        Self { __i_: __tree_const_iterator_d5e7::new___tree_iterator_e782(__i.__i_) }
    }
}

impl __map_const_iterator_51c6 {
    #[inline]
    pub unsafe fn new(__i: __map_iterator_cdfd) -> Self { Self { __i_: __tree_const_iterator_238d::new(__i.__i_) } }
}

impl __map_const_iterator_5da6 {
    #[inline]
    pub unsafe fn new(__i: __map_iterator_5279) -> Self { Self { __i_: __tree_const_iterator_85c9::new(__i.__i_) } }
}

impl __map_const_iterator_4407 {
    #[inline]
    pub unsafe fn new(__i: __map_iterator_10aa) -> Self { Self { __i_: __tree_const_iterator_1824::new(__i.__i_) } }
}

impl __map_const_iterator_e3c1 {
    #[inline]
    pub unsafe fn new(__i: __map_iterator_3409) -> Self { Self { __i_: __tree_const_iterator_e979::new(__i.__i_) } }
}

impl __map_const_iterator_078e {
    #[inline]
    pub unsafe fn new(__i: __map_iterator_ea85) -> Self { Self { __i_: __tree_const_iterator_7fff::new(__i.__i_) } }
}

impl __map_const_iterator_e184 {
    #[inline]
    pub unsafe fn new(__i: __map_iterator_99a7) -> Self { Self { __i_: __tree_const_iterator_0dae::new(__i.__i_) } }
}

impl __map_const_iterator_9acb {
    #[inline]
    pub unsafe fn new(__i: __map_iterator_af26) -> Self { Self { __i_: __tree_const_iterator_dbcb::new(__i.__i_) } }
}

impl __map_const_iterator_7f20 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_252d {
        __tree_const_iterator_e3e2::op_deref(&raw const (*this).__i_)
    }
}

impl __map_const_iterator_e014 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_AstRawString_ptr_Entry_ptr {
        __tree_const_iterator_ff28::op_deref(&raw const (*this).__i_)
    }
}

impl __map_const_iterator_e44f {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_i32_Segment {
        __tree_const_iterator_593e::op_deref(&raw const (*this).__i_)
    }
}

impl __map_const_iterator_7d36 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_i32_i32 {
        __tree_const_iterator_5da7::op_deref(&raw const (*this).__i_)
    }
}

impl __map_const_iterator_937a {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_i32_InductionVariable_ptr {
        __tree_const_iterator_f790::op_deref(&raw const (*this).__i_)
    }
}

impl __map_const_iterator_09a6 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_i32_cecd {
        __tree_const_iterator_58f6::op_deref(&raw const (*this).__i_)
    }
}

impl __map_const_iterator_5659 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_string_pair_usize_usize {
        __tree_const_iterator_9d58::op_deref(&raw const (*this).__i_)
    }
}

impl __map_const_iterator_9dff {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_u32_string {
        __tree_const_iterator_14ea::op_deref(&raw const (*this).__i_)
    }
}

impl __map_const_iterator_3efa {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_u32_vector_UniqueArray_i8 {
        __tree_const_iterator_61d0::op_deref(&raw const (*this).__i_)
    }
}

impl __map_const_iterator_8281 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_u32_4915 {
        __tree_const_iterator_3291::op_deref(&raw const (*this).__i_)
    }
}

impl __map_const_iterator_66d9 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_u32_CompilationPriority {
        __tree_const_iterator_e556::op_deref(&raw const (*this).__i_)
    }
}

impl __map_const_iterator_e3c1 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_usize_CodeEntryMapInfo {
        __tree_const_iterator_e979::op_deref(&raw const (*this).__i_)
    }
}

impl __map_const_iterator_cb7d {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_InstructionOperand_i32 {
        __tree_const_iterator_93dc::op_deref(&raw const (*this).__i_)
    }
}

impl __map_const_iterator_7a7e {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_1e97 {
        __tree_const_iterator_ad51::op_deref(&raw const (*this).__i_)
    }
}

impl __map_const_iterator_ce21 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_Node_ptr_89b7 {
        __tree_const_iterator_fb22::op_deref(&raw const (*this).__i_)
    }
}

impl __map_const_iterator_75f7 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const __Cr_pair_const_Node_ptr_FieldInfo_d297f {
        __tree_const_iterator_90fb::op_deref(&raw const (*this).__i_)
    }
}

impl __map_const_iterator_2c4c {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const __Cr_pair_const_Node_ptr_FieldInfo_6db4b {
        __tree_const_iterator_5906::op_deref(&raw const (*this).__i_)
    }
}

impl __map_const_iterator_34de {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_Node_ptr_c34f {
        __tree_const_iterator_ec29::op_deref(&raw const (*this).__i_)
    }
}

impl __map_const_iterator_f273 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_Node_ptr_f333 {
        __tree_const_iterator_6db2::op_deref(&raw const (*this).__i_)
    }
}

impl __map_const_iterator_94d5 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_Node_ptr_ba2b {
        __tree_const_iterator_eebf::op_deref(&raw const (*this).__i_)
    }
}

impl __map_const_iterator_6ef8 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_TopLevelLiveRange_ptr_i32 {
        __tree_const_iterator_e1c7::op_deref(&raw const (*this).__i_)
    }
}

impl __map_const_iterator_bd98 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_Variable_Node_ptr {
        __tree_const_iterator_127a::op_deref(&raw const (*this).__i_)
    }
}

impl __map_const_iterator_c5cf {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_OpIndex_OpIndex {
        __tree_const_iterator_9e79::op_deref(&raw const (*this).__i_)
    }
}

impl __map_const_iterator_2ba0 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_const_string_const_string {
        __Cr_pointer_traits_2739_c2739::pointer_to(__tree_const_iterator_717c::op_deref(&raw const (*this).__i_))
    }
}

impl __map_const_iterator_ad15 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_const_u8_ptr_5332 {
        pointer_traits_7b72::pointer_to(__tree_const_iterator_bc52::op_deref(&raw const (*this).__i_))
    }
}

impl __map_const_iterator_b41e {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_08b5 {
        pointer_traits_c04d::pointer_to(__tree_const_iterator_32cd::op_deref(&raw const (*this).__i_))
    }
}

impl __map_const_iterator_e014 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_const_AstRawString_ptr_Entry_ptr {
        pointer_traits_447c::pointer_to(__tree_const_iterator_ff28::op_deref(&raw const (*this).__i_))
    }
}

impl __map_const_iterator_7d36 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_const_i32_i32 {
        pointer_traits_const_pair_const_i32_i32_ptr::pointer_to(__tree_const_iterator_5da7::op_deref(
            &raw const (*this).__i_,
        ))
    }
}

impl __map_const_iterator_ac2a {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_const_i32_CaseClause_ptr {
        pointer_traits_97d3::pointer_to(__tree_const_iterator_e8ab::op_deref(&raw const (*this).__i_))
    }
}

impl __map_const_iterator_fd8a {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_const_i32_Handle_Script {
        pointer_traits_f1fb::pointer_to(__tree_const_iterator_c797::op_deref(&raw const (*this).__i_))
    }
}

impl __map_const_iterator_937a {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_const_i32_InductionVariable_ptr {
        pointer_traits_73ac::pointer_to(__tree_const_iterator_f790::op_deref(&raw const (*this).__i_))
    }
}

impl __map_const_iterator_09a6 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_const_i32_cecd {
        pointer_traits_2710::pointer_to(__tree_const_iterator_58f6::op_deref(&raw const (*this).__i_))
    }
}

impl __map_const_iterator_407a {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_const_isize_649c {
        pointer_traits_98b6::pointer_to(__tree_const_iterator_055c::op_deref(&raw const (*this).__i_))
    }
}

impl __map_const_iterator_8184 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_const_pair_isize_isize_i32 {
        pointer_traits_9ae2::pointer_to(__tree_const_iterator_4e56::op_deref(&raw const (*this).__i_))
    }
}

impl __map_const_iterator_2991 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_const_pair_usize_usize_bool {
        pointer_traits_b642::pointer_to(__tree_const_iterator_b3e7::op_deref(&raw const (*this).__i_))
    }
}

impl __map_const_iterator_ed8c {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_265f {
        pointer_traits_00f9::pointer_to(__tree_const_iterator_c97b::op_deref(&raw const (*this).__i_))
    }
}

impl __map_const_iterator_4167 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_a2f2 {
        pointer_traits_af6a::pointer_to(__tree_const_iterator_9ebc::op_deref(&raw const (*this).__i_))
    }
}

impl __map_const_iterator_c9b9 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_const_string_OrderedStats {
        pointer_traits_d5cf::pointer_to(__tree_const_iterator_19bc::op_deref(&raw const (*this).__i_))
    }
}

impl __map_const_iterator_2e1c {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_const_string_PhaseStats {
        pointer_traits_988c::pointer_to(__tree_const_iterator_d5e7::op_deref(&raw const (*this).__i_))
    }
}

impl __map_const_iterator_6682 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_9d2f {
        pointer_traits_90ac::pointer_to(__tree_const_iterator_feec::op_deref(&raw const (*this).__i_))
    }
}

impl __map_const_iterator_3a5f {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_const_u8_u8 {
        pointer_traits_const_pair_const_u8_u8_ptr::pointer_to(__tree_const_iterator_357b::op_deref(
            &raw const (*this).__i_,
        ))
    }
}

impl __map_const_iterator_36ab {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_const_u32_vector_pair_u32_u8 {
        pointer_traits_7401::pointer_to(__tree_const_iterator_5075::op_deref(&raw const (*this).__i_))
    }
}

impl __map_const_iterator_a406 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_const_u32_6641 {
        pointer_traits_208d::pointer_to(__tree_const_iterator_54ee::op_deref(&raw const (*this).__i_))
    }
}

impl __map_const_iterator_60b9 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_const_u32_u32 {
        pointer_traits_const_pair_const_u32_u32_ptr::pointer_to(__tree_const_iterator_6421::op_deref(
            &raw const (*this).__i_,
        ))
    }
}

impl __map_const_iterator_8281 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_const_u32_4915 {
        pointer_traits_65d7::pointer_to(__tree_const_iterator_3291::op_deref(&raw const (*this).__i_))
    }
}

impl __map_const_iterator_66d9 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_const_u32_CompilationPriority {
        pointer_traits_db77::pointer_to(__tree_const_iterator_e556::op_deref(&raw const (*this).__i_))
    }
}

impl __map_const_iterator_a240 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_const_usize_0dee {
        pointer_traits_4ba1::pointer_to(__tree_const_iterator_6d97::op_deref(&raw const (*this).__i_))
    }
}

impl __map_const_iterator_5da6 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_const_usize_usize {
        pointer_traits_const_pair_const_usize_usize_ptr::pointer_to(__tree_const_iterator_85c9::op_deref(
            &raw const (*this).__i_,
        ))
    }
}

impl __map_const_iterator_4407 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_const_usize_RangeStack {
        pointer_traits_e5ab::pointer_to(__tree_const_iterator_1824::op_deref(&raw const (*this).__i_))
    }
}

impl __map_const_iterator_078e {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_const_usize_JitAllocation {
        pointer_traits_8390::pointer_to(__tree_const_iterator_7fff::op_deref(&raw const (*this).__i_))
    }
}

impl __map_const_iterator_e184 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_const_usize_JitPage_ptr {
        pointer_traits_0390::pointer_to(__tree_const_iterator_0dae::op_deref(&raw const (*this).__i_))
    }
}

impl __map_const_iterator_9acb {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_const_usize_WasmCode_ptr {
        pointer_traits_73a2::pointer_to(__tree_const_iterator_dbcb::op_deref(&raw const (*this).__i_))
    }
}

impl __map_const_iterator_7a7e {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_1e97 {
        pointer_traits_4ce1::pointer_to(__tree_const_iterator_ad51::op_deref(&raw const (*this).__i_))
    }
}

impl __map_const_iterator_ce21 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_const_Node_ptr_89b7 {
        pointer_traits_b8a2::pointer_to(__tree_const_iterator_fb22::op_deref(&raw const (*this).__i_))
    }
}

impl __map_const_iterator_75f7 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const __Cr_pair_const_Node_ptr_FieldInfo_d297f {
        pointer_traits_05c5::pointer_to(__tree_const_iterator_90fb::op_deref(&raw const (*this).__i_))
    }
}

impl __map_const_iterator_2c4c {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const __Cr_pair_const_Node_ptr_FieldInfo_6db4b {
        pointer_traits_20eb::pointer_to(__tree_const_iterator_5906::op_deref(&raw const (*this).__i_))
    }
}

impl __map_const_iterator_34de {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_const_Node_ptr_c34f {
        pointer_traits_67e2::pointer_to(__tree_const_iterator_ec29::op_deref(&raw const (*this).__i_))
    }
}

impl __map_const_iterator_94d5 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_const_Node_ptr_ba2b {
        pointer_traits_d71d::pointer_to(__tree_const_iterator_eebf::op_deref(&raw const (*this).__i_))
    }
}

impl __map_const_iterator_bd98 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_const_Variable_Node_ptr {
        pointer_traits_6860::pointer_to(__tree_const_iterator_127a::op_deref(&raw const (*this).__i_))
    }
}

impl __map_const_iterator_ad15 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_const_iterator_bc52::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_const_iterator_7f20 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_const_iterator_e3e2::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_const_iterator_b41e {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_const_iterator_32cd::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_const_iterator_e014 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_const_iterator_ff28::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_const_iterator_e44f {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_const_iterator_593e::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_const_iterator_7d36 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_const_iterator_5da7::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_const_iterator_937a {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_const_iterator_f790::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_const_iterator_09a6 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_const_iterator_58f6::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_const_iterator_5659 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_const_iterator_9d58::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_const_iterator_9dff {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_const_iterator_14ea::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_const_iterator_3efa {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_const_iterator_61d0::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_const_iterator_8281 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_const_iterator_3291::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_const_iterator_66d9 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_const_iterator_e556::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_const_iterator_e3c1 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_const_iterator_e979::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_const_iterator_cb7d {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_const_iterator_93dc::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_const_iterator_7a7e {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_const_iterator_ad51::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_const_iterator_ce21 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_const_iterator_fb22::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_const_iterator_75f7 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_const_iterator_90fb::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_const_iterator_2c4c {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_const_iterator_5906::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_const_iterator_34de {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_const_iterator_ec29::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_const_iterator_f273 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_const_iterator_6db2::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_const_iterator_94d5 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_const_iterator_eebf::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_const_iterator_6ef8 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_const_iterator_e1c7::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_const_iterator_bd98 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_const_iterator_127a::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_const_iterator_c5cf {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_const_iterator_9e79::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_const_iterator_7d36 {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let t = *this;
        Self::op_inc(this);
        t
    }
}

impl __map_const_iterator_5659 {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let t = *this;
        Self::op_inc(this);
        t
    }
}

impl __map_const_iterator_ad15 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        __tree_const_iterator_bc52::op_dec(&raw mut (*this).__i_);
        this
    }
}

impl __map_const_iterator_ac2a {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        __tree_const_iterator_e8ab::op_dec(&raw mut (*this).__i_);
        this
    }
}

impl __map_const_iterator_60b9 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        __tree_const_iterator_6421::op_dec(&raw mut (*this).__i_);
        this
    }
}

impl __map_const_iterator_a240 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        __tree_const_iterator_6d97::op_dec(&raw mut (*this).__i_);
        this
    }
}

impl __map_const_iterator_078e {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        __tree_const_iterator_7fff::op_dec(&raw mut (*this).__i_);
        this
    }
}

impl __map_const_iterator_e184 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        __tree_const_iterator_0dae::op_dec(&raw mut (*this).__i_);
        this
    }
}

impl __map_const_iterator_9acb {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        __tree_const_iterator_dbcb::op_dec(&raw mut (*this).__i_);
        this
    }
}

impl __map_const_iterator_60b9 {
    #[inline]
    pub unsafe fn op_post_dec(this: *mut Self, p1: i32) -> Self {
        let t = *this;
        Self::op_dec(this);
        t
    }
}

impl __map_const_iterator_078e {
    #[inline]
    pub unsafe fn op_post_dec(this: *mut Self, p1: i32) -> Self {
        let t = *this;
        Self::op_dec(this);
        t
    }
}

impl __map_const_iterator_e184 {
    #[inline]
    pub unsafe fn op_post_dec(this: *mut Self, p1: i32) -> Self {
        let t = *this;
        Self::op_dec(this);
        t
    }
}

#[inline]
pub unsafe fn op_eq___map_const_iterator_8281_ref(
    __x: __map_const_iterator_8281,
    __y: __map_const_iterator_8281,
) -> bool {
    op_eq___tree_const_iterator_3291_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_const_iterator_7d36_ref(
    __x: __map_const_iterator_7d36,
    __y: __map_const_iterator_7d36,
) -> bool {
    op_eq___tree_const_iterator_5da7_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_const_iterator_407a_ref(
    __x: __map_const_iterator_407a,
    __y: __map_const_iterator_407a,
) -> bool {
    op_eq___tree_const_iterator_055c_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_const_iterator_66d9_ref(
    __x: __map_const_iterator_66d9,
    __y: __map_const_iterator_66d9,
) -> bool {
    op_eq___tree_const_iterator_e556_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_const_iterator_e184_ref(
    __x: __map_const_iterator_e184,
    __y: __map_const_iterator_e184,
) -> bool {
    op_eq___tree_const_iterator_0dae_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_const_iterator_4167_ref(
    __x: __map_const_iterator_4167,
    __y: __map_const_iterator_4167,
) -> bool {
    op_eq___tree_const_iterator_9ebc_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_const_iterator_ac2a_ref(
    __x: __map_const_iterator_ac2a,
    __y: __map_const_iterator_ac2a,
) -> bool {
    op_eq___tree_const_iterator_e8ab_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_const_iterator_34de_ref(
    __x: __map_const_iterator_34de,
    __y: __map_const_iterator_34de,
) -> bool {
    op_eq___tree_const_iterator_ec29_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_const_iterator_ce21_ref(
    __x: __map_const_iterator_ce21,
    __y: __map_const_iterator_ce21,
) -> bool {
    op_eq___tree_const_iterator_fb22_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_const_iterator_5da6_ref(
    __x: __map_const_iterator_5da6,
    __y: __map_const_iterator_5da6,
) -> bool {
    op_eq___tree_const_iterator_85c9_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_const_iterator_ad15_ref(
    __x: __map_const_iterator_ad15,
    __y: __map_const_iterator_ad15,
) -> bool {
    op_eq___tree_const_iterator_bc52_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_const_iterator_bd98_ref(
    __x: __map_const_iterator_bd98,
    __y: __map_const_iterator_bd98,
) -> bool {
    op_eq___tree_const_iterator_127a_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_const_iterator_7a7e_ref(
    __x: __map_const_iterator_7a7e,
    __y: __map_const_iterator_7a7e,
) -> bool {
    op_eq___tree_const_iterator_ad51_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_const_iterator_6ef8_ref(
    __x: __map_const_iterator_6ef8,
    __y: __map_const_iterator_6ef8,
) -> bool {
    op_eq___tree_const_iterator_e1c7_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_const_iterator_a240_ref(
    __x: __map_const_iterator_a240,
    __y: __map_const_iterator_a240,
) -> bool {
    op_eq___tree_const_iterator_6d97_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_const_iterator_94d5_ref(
    __x: __map_const_iterator_94d5,
    __y: __map_const_iterator_94d5,
) -> bool {
    op_eq___tree_const_iterator_eebf_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_const_iterator_4407_ref(
    __x: __map_const_iterator_4407,
    __y: __map_const_iterator_4407,
) -> bool {
    op_eq___tree_const_iterator_1824_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_const_iterator_36ab_ref(
    __x: __map_const_iterator_36ab,
    __y: __map_const_iterator_36ab,
) -> bool {
    op_eq___tree_const_iterator_5075_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_const_iterator_09a6_ref(
    __x: __map_const_iterator_09a6,
    __y: __map_const_iterator_09a6,
) -> bool {
    op_eq___tree_const_iterator_58f6_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_const_iterator_ed8c_ref(
    __x: __map_const_iterator_ed8c,
    __y: __map_const_iterator_ed8c,
) -> bool {
    op_eq___tree_const_iterator_c97b_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_const_iterator_8184_ref(
    __x: __map_const_iterator_8184,
    __y: __map_const_iterator_8184,
) -> bool {
    op_eq___tree_const_iterator_4e56_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_const_iterator_078e_ref(
    __x: __map_const_iterator_078e,
    __y: __map_const_iterator_078e,
) -> bool {
    op_eq___tree_const_iterator_7fff_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_const_iterator_75f7_ref(
    __x: __map_const_iterator_75f7,
    __y: __map_const_iterator_75f7,
) -> bool {
    op_eq___tree_const_iterator_90fb_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_const_iterator_9acb_ref(
    __x: __map_const_iterator_9acb,
    __y: __map_const_iterator_9acb,
) -> bool {
    op_eq___tree_const_iterator_dbcb_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_const_iterator_c5cf_ref(
    __x: __map_const_iterator_c5cf,
    __y: __map_const_iterator_c5cf,
) -> bool {
    op_eq___tree_const_iterator_9e79_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_const_iterator_60b9_ref(
    __x: __map_const_iterator_60b9,
    __y: __map_const_iterator_60b9,
) -> bool {
    op_eq___tree_const_iterator_6421_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_const_iterator_3a5f_ref(
    __x: __map_const_iterator_3a5f,
    __y: __map_const_iterator_3a5f,
) -> bool {
    op_ne___tree_const_iterator_357b_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_const_iterator_8281_ref(
    __x: __map_const_iterator_8281,
    __y: __map_const_iterator_8281,
) -> bool {
    op_ne___tree_const_iterator_3291_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_const_iterator_7d36_ref(
    __x: __map_const_iterator_7d36,
    __y: __map_const_iterator_7d36,
) -> bool {
    op_ne___tree_const_iterator_5da7_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_const_iterator_66d9_ref(
    __x: __map_const_iterator_66d9,
    __y: __map_const_iterator_66d9,
) -> bool {
    op_ne___tree_const_iterator_e556_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_const_iterator_ac2a_ref(
    __x: __map_const_iterator_ac2a,
    __y: __map_const_iterator_ac2a,
) -> bool {
    op_ne___tree_const_iterator_e8ab_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_const_iterator_34de_ref(
    __x: __map_const_iterator_34de,
    __y: __map_const_iterator_34de,
) -> bool {
    op_ne___tree_const_iterator_ec29_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_const_iterator_ce21_ref(
    __x: __map_const_iterator_ce21,
    __y: __map_const_iterator_ce21,
) -> bool {
    op_ne___tree_const_iterator_fb22_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_const_iterator_2991_ref(
    __x: __map_const_iterator_2991,
    __y: __map_const_iterator_2991,
) -> bool {
    op_ne___tree_const_iterator_b3e7_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_const_iterator_7f20_ref(
    __x: __map_const_iterator_7f20,
    __y: __map_const_iterator_7f20,
) -> bool {
    op_ne___tree_const_iterator_e3e2_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_const_iterator_5da6_ref(
    __x: __map_const_iterator_5da6,
    __y: __map_const_iterator_5da6,
) -> bool {
    op_ne___tree_const_iterator_85c9_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_const_iterator_e44f_ref(
    __x: __map_const_iterator_e44f,
    __y: __map_const_iterator_e44f,
) -> bool {
    op_ne___tree_const_iterator_593e_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_const_iterator_bd98_ref(
    __x: __map_const_iterator_bd98,
    __y: __map_const_iterator_bd98,
) -> bool {
    op_ne___tree_const_iterator_127a_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_const_iterator_7a7e_ref(
    __x: __map_const_iterator_7a7e,
    __y: __map_const_iterator_7a7e,
) -> bool {
    op_ne___tree_const_iterator_ad51_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_const_iterator_9dff_ref(
    __x: __map_const_iterator_9dff,
    __y: __map_const_iterator_9dff,
) -> bool {
    op_ne___tree_const_iterator_14ea_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_const_iterator_94d5_ref(
    __x: __map_const_iterator_94d5,
    __y: __map_const_iterator_94d5,
) -> bool {
    op_ne___tree_const_iterator_eebf_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_const_iterator_09a6_ref(
    __x: __map_const_iterator_09a6,
    __y: __map_const_iterator_09a6,
) -> bool {
    op_ne___tree_const_iterator_58f6_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_const_iterator_e014_ref(
    __x: __map_const_iterator_e014,
    __y: __map_const_iterator_e014,
) -> bool {
    op_ne___tree_const_iterator_ff28_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_const_iterator_b41e_ref(
    __x: __map_const_iterator_b41e,
    __y: __map_const_iterator_b41e,
) -> bool {
    op_ne___tree_const_iterator_32cd_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_const_iterator_e3c1_ref(
    __x: __map_const_iterator_e3c1,
    __y: __map_const_iterator_e3c1,
) -> bool {
    op_ne___tree_const_iterator_e979_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_const_iterator_3efa_ref(
    __x: __map_const_iterator_3efa,
    __y: __map_const_iterator_3efa,
) -> bool {
    op_ne___tree_const_iterator_61d0_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_const_iterator_2c4c_ref(
    __x: __map_const_iterator_2c4c,
    __y: __map_const_iterator_2c4c,
) -> bool {
    op_ne___tree_const_iterator_5906_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_const_iterator_f273_ref(
    __x: __map_const_iterator_f273,
    __y: __map_const_iterator_f273,
) -> bool {
    op_ne___tree_const_iterator_6db2_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_const_iterator_cb7d_ref(
    __x: __map_const_iterator_cb7d,
    __y: __map_const_iterator_cb7d,
) -> bool {
    op_ne___tree_const_iterator_93dc_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_const_iterator_937a_ref(
    __x: __map_const_iterator_937a,
    __y: __map_const_iterator_937a,
) -> bool {
    op_ne___tree_const_iterator_f790_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_const_iterator_5659_ref(
    __x: __map_const_iterator_5659,
    __y: __map_const_iterator_5659,
) -> bool {
    op_ne___tree_const_iterator_9d58_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_const_iterator_75f7_ref(
    __x: __map_const_iterator_75f7,
    __y: __map_const_iterator_75f7,
) -> bool {
    op_ne___tree_const_iterator_90fb_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_const_iterator_fd8a_ref(
    __x: __map_const_iterator_fd8a,
    __y: __map_const_iterator_fd8a,
) -> bool {
    op_ne___tree_const_iterator_c797_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_const_iterator_6682_ref(
    __x: __map_const_iterator_6682,
    __y: __map_const_iterator_6682,
) -> bool {
    op_ne___tree_const_iterator_feec_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_const_iterator_a406_ref(
    __x: __map_const_iterator_a406,
    __y: __map_const_iterator_a406,
) -> bool {
    op_ne___tree_const_iterator_54ee_ref(__x.__i_, __y.__i_)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_const_string_const_string_less {
    pub __tree_: __tree_9077,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_const_string_MeasureUnit_less {
    pub __tree_: __tree_315e,
}

impl rt::Destroy for map_const_string_MeasureUnit_less {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_const_string_MeasureUnit_less) { map_const_string_MeasureUnit_less::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_const_u8_ptr_15b2 {
    pub __tree_: __tree_f258,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_ea5a {
    pub __tree_: __tree_c15b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_40e3 {
    pub __tree_: __tree_a9f2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_ff67 {
    pub __tree_: __tree_6a1b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_7e33 {
    pub __tree_: __tree_b5e7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_void_ptr_ptr_u8_ptr {
    pub __tree_: __tree_dd37,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_f64_u32_less_f64_d453 {
    pub __tree_: __tree_8929,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_i32_6c5d {
    pub __tree_: __tree_1444,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_i32_Segment {
    pub __tree_: __tree_44c8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_i32_i32 {
    pub __tree_: __tree_b4ae,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_i32_i32_less_i32_9142 {
    pub __tree_: __tree_6390,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_i32_unordered_set_i32 {
    pub __tree_: __tree_d3a3,
}

impl rt::Destroy for map_i32_unordered_set_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_i32_unordered_set_i32) { map_i32_unordered_set_i32::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_i32_CaseClause_ptr {
    pub __tree_: __tree_c114,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_i32_Handle_Script {
    pub __tree_: __tree_42da,
}

impl rt::Destroy for map_i32_Handle_Script {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_i32_Handle_Script) { map_i32_Handle_Script::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_i32_JumpInfo {
    pub __tree_: __tree_108d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_i32_324c {
    pub __tree_: __tree_e23b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_i32_7ec7 {
    pub __tree_: __tree_bd99,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_i32_916d {
    pub __tree_: __tree_e43e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_i32_3f10 {
    pub __tree_: __tree_e626,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_i32_2cce {
    pub __tree_: __tree_e423,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_i32_1478 {
    pub __tree_: __tree_fa61,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_i32_2fe8 {
    pub __tree_: __tree_25a5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_i32_ae10 {
    pub __tree_: __tree_9a19,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_i32_62c8 {
    pub __tree_: __tree_1243,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_i32_5a35 {
    pub __tree_: __tree_6ecd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_i32_PerContextData {
    pub __tree_: __tree_a958,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_i32_V8InspectorSessionImpl_ptr {
    pub __tree_: __tree_8a3e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_isize_6e5c {
    pub __tree_: __tree_495b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_isize_9533 {
    pub __tree_: __tree_d519,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_pair_i32_String16_f64 {
    pub __tree_: __tree_51c6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_pair_i32_String16_i32 {
    pub __tree_: __tree_7a55,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_pair_isize_isize_i32 {
    pub __tree_: __tree_3d9c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_pair_usize_usize_bool {
    pub __tree_: __tree_4a9c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_pair_usize_usize_u32 {
    pub __tree_: __tree_c9f0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_b2f2 {
    pub __tree_: __tree_bccf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_f200 {
    pub __tree_: __tree_23e5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_310c {
    pub __tree_: __tree_41f9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_string_pair_usize_usize {
    pub __tree_: __tree_d895,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_string_unique_ptr_Calendar {
    pub __tree_: __tree_abb5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_string_41f4 {
    pub __tree_: __tree_394d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_string_7210 {
    pub __tree_: __tree_b65c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_string_OrderedStats {
    pub __tree_: __tree_6fc1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_string_PhaseStats {
    pub __tree_: __tree_d41f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_acea {
    pub __tree_: __tree_2817,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_u8_u8 {
    pub __tree_: __tree_cc9d,
}

impl rt::Destroy for map_u8_u8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_u8_u8) { map_u8_u8::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_u32_bool_962b {
    pub __tree_: __tree_a684,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_u32_i32 {
    pub __tree_: __tree_f4a3,
}

impl rt::Destroy for map_u32_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_u32_i32) { map_u32_i32::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_u32_string {
    pub __tree_: __tree_cf6a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_u32_vector_pair_u32_u8 {
    pub __tree_: __tree_6128,
}

impl rt::Destroy for map_u32_vector_pair_u32_u8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_u32_vector_pair_u32_u8) { map_u32_vector_pair_u32_u8::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_u32_8547 {
    pub __tree_: __tree_d40f,
}

impl rt::Destroy for map_u32_8547 {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_u32_8547) { map_u32_8547::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_u32_vector_UniqueArray_i8 {
    pub __tree_: __tree_1744,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_u32_u32 {
    pub __tree_: __tree_32b9,
}

impl rt::Destroy for map_u32_u32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_u32_u32) { map_u32_u32::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_u32_4b6c {
    pub __tree_: __tree_4d58,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_u32_7b37 {
    pub __tree_: __tree_f63c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_u32_2fd9 {
    pub __tree_: __tree_3bfc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_u32_07c7 {
    pub __tree_: __tree_f9f2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_u32_MovableLabel_763d {
    pub __tree_: __tree_4e81,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_u32_NameMap {
    pub __tree_: __tree_c4d6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationPriorities {
    pub __tree_: __tree_dc5d,
}

impl rt::Destroy for CompilationPriorities {
    #[inline(always)]
    unsafe fn destroy(this: *mut CompilationPriorities) { CompilationPriorities::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_u32_WireBytesRef {
    pub __tree_: __tree_ffef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_usize_6abe {
    pub __tree_: __tree_a9e4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_usize_unique_ptr_AllocationNode {
    pub __tree_: __tree_3988,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_usize_unique_ptr_WasmCode {
    pub __tree_: __tree_4dd3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_usize_u32 {
    pub __tree_: __tree_0adf,
}

impl rt::Destroy for map_usize_u32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_usize_u32) { map_usize_u32::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_usize_usize {
    pub __tree_: __tree_e684,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_usize_RangeStack {
    pub __tree_: __tree_0e2a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_usize_eb65 {
    pub __tree_: __tree_ca2a,
}

impl rt::Destroy for map_usize_eb65 {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_usize_eb65) { map_usize_eb65::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_usize_83d6 {
    pub __tree_: __tree_9fc5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_usize_WasmCodePointer {
    pub __tree_: __tree_a883,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_usize_29e5 {
    pub __tree_: __tree_733e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_usize_1d63 {
    pub __tree_: __tree_7559,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_usize_4ac8 {
    pub __tree_: __tree_dc92,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_usize_WasmCode_ptr {
    pub __tree_: __tree_f2f9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_Isolate_ptr_b792 {
    pub __tree_: __tree_c0e8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCompileControlsMap {
    pub __tree_: __tree_a276,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_Vector_const_u32_40d0 {
    pub __tree_: __tree_48ae,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_Isolate_ptr_HeadAndTail {
    pub __tree_: __tree_c97f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_Label_ptr_vector_i32 {
    pub __tree_: __tree_72db,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_RootIndex_a9c6 {
    pub __tree_: __tree_10dd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_Tagged_Smi_u32_a618 {
    pub __tree_: __tree_4b89,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_Zone_ptr_usize {
    pub __tree_: __tree_7884,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_ZoneObject_ptr_ba08 {
    pub __tree_: __tree_3773,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_MoveKey_Dummy_d057 {
    pub __tree_: __tree_44a0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_MoveKey_usize_5ca7 {
    pub __tree_: __tree_6abb,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_BasicBlock_ptr_1fcb {
    pub __tree_: __tree_a94c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_Impl_ptr_e5d5 {
    pub __tree_: __tree_5517,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_Impl_ptr_Node_ptr_ImplComparator {
    pub __tree_: __tree_4858,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_HeapObjectRef_8da3 {
    pub __tree_: __tree_c811,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_HeapObjectRef_9a85 {
    pub __tree_: __tree_533d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_df5e {
    pub __tree_: __tree_7bd4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_8042 {
    pub __tree_: __tree_766f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_b801 {
    pub __tree_: __tree_22e9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_MapRef_3bac {
    pub __tree_: __tree_60ba,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_Node_ptr_30b0 {
    pub __tree_: __tree_d801,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_Node_ptr_653b {
    pub __tree_: __tree_60fd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_Node_ptr_529c {
    pub __tree_: __tree_b651,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_Node_ptr_06b6 {
    pub __tree_: __tree_52ea,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_Node_ptr_63ab {
    pub __tree_: __tree_6b46,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_Node_ptr_33f9 {
    pub __tree_: __tree_316b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_Node_ptr_f90f {
    pub __tree_: __tree_1115,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_RpoNumber_b94b {
    pub __tree_: __tree_e066,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_RpoNumber_a069 {
    pub __tree_: __tree_dd27,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_0822 {
    pub __tree_: __tree_b74c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_2ef9 {
    pub __tree_: __tree_dd07,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_44a7 {
    pub __tree_: __tree_d122,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_d304 {
    pub __tree_: __tree_ad24,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_Variable_1886 {
    pub __tree_: __tree_af6c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_OpIndex_usize_9cb4 {
    pub __tree_: __tree_141c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_OpIndex_5337 {
    pub __tree_: __tree_e08b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_OpIndex_OpIndex {
    pub __tree_: __tree_7e15,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_f593 {
    pub __tree_: __tree_b11a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_ValueNode_ptr_6f3b {
    pub __tree_: __tree_adf9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_ValueNode_ptr_NodeUse {
    pub __tree_: __tree_02d0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_ValueNode_ptr_2be6 {
    pub __tree_: __tree_e27c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_Capture_ptr_77e5 {
    pub __tree_: __tree_8b25,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_Capture_ptr_3de9 {
    pub __tree_: __tree_5bbe,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_Capture_ptr_8f80 {
    pub __tree_: __tree_d276,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_Capture_ptr_2ae9 {
    pub __tree_: __tree_bbbf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_Key_20a9 {
    pub __tree_: __tree_697a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_String16_0b86 {
    pub __tree_: __tree_9bbe,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_String16_unique_ptr_Location {
    pub __tree_: __tree_0a02,
}

impl rt::Destroy for map_String16_unique_ptr_Location {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_String16_unique_ptr_Location) { map_String16_unique_ptr_Location::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_String16_BreakpointInfo {
    pub __tree_: __tree_5132,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_void_ptr_HeadAndTail {
    pub __tree_: __tree_082f,
}

impl map_const_string_const_string_less {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_9077::ctor___map_value_compare_const_string_3438_ref(
            &raw mut (*this).__tree_,
            __map_value_compare_const_string_3438::new(rt::zeroed!(less)),
        );
    }
}

impl map_const_string_MeasureUnit_less {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_315e::ctor(&raw mut (*this).__tree_, __map_value_compare_const_string_f21e::new(rt::zeroed!(less)));
    }
}

impl map_const_u8_ptr_15b2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_f258::ctor(
            &raw mut (*this).__tree_,
            __map_value_compare_const_u8_ptr_d6f8::new(rt::zeroed!(less_const_u8_ptr)),
        );
    }
}

impl map_void_ptr_ptr_u8_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_dd37::ctor(
            &raw mut (*this).__tree_,
            __map_value_compare_void_ptr_ptr_2ec4::new(rt::zeroed!(less_void_ptr_ptr)),
        );
    }
}

impl map_i32_Segment {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_44c8::ctor(&raw mut (*this).__tree_, __map_value_compare_i32_c615::new(rt::zeroed!(less_i32)));
    }
}

impl map_i32_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_b4ae::ctor___map_value_compare_i32_pair_const_i32_i32_less_i32_ref(
            &raw mut (*this).__tree_,
            __map_value_compare_i32_pair_const_i32_i32_less_i32::new(rt::zeroed!(less_i32)),
        );
    }
}

impl map_i32_unordered_set_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_d3a3::ctor(&raw mut (*this).__tree_, __map_value_compare_i32_55cb::new(rt::zeroed!(less_i32)));
    }
}

impl map_i32_CaseClause_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_c114::ctor(&raw mut (*this).__tree_, __map_value_compare_i32_5747::new(rt::zeroed!(less_i32)));
    }
}

impl map_i32_Handle_Script {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_42da::ctor(&raw mut (*this).__tree_, __map_value_compare_i32_b0e4::new(rt::zeroed!(less_i32)));
    }
}

impl map_i32_JumpInfo {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_108d::ctor(&raw mut (*this).__tree_, __map_value_compare_i32_b5cc::new(rt::zeroed!(less_i32)));
    }
}

impl map_i32_PerContextData {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_a958::ctor(&raw mut (*this).__tree_, __map_value_compare_i32_9227::new(rt::zeroed!(less_i32)));
    }
}

impl map_i32_V8InspectorSessionImpl_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_8a3e::ctor(&raw mut (*this).__tree_, __map_value_compare_i32_d5c7::new(rt::zeroed!(less_i32)));
    }
}

impl map_isize_6e5c {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_495b::ctor(&raw mut (*this).__tree_, __map_value_compare_isize_5038::new(rt::zeroed!(less_isize)));
    }
}

impl map_pair_i32_String16_f64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_51c6::ctor(&raw mut (*this).__tree_, __map_value_compare_ddad::new(rt::zeroed!(less_pair_i32_String16)));
    }
}

impl map_pair_i32_String16_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_7a55::ctor(&raw mut (*this).__tree_, __map_value_compare_f779::new(rt::zeroed!(less_pair_i32_String16)));
    }
}

impl map_pair_isize_isize_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_3d9c::ctor(
            &raw mut (*this).__tree_,
            __map_value_compare_pair_isize_isize_a178::new(rt::zeroed!(less_pair_isize_isize)),
        );
    }
}

impl map_pair_usize_usize_u32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_c9f0::ctor(
            &raw mut (*this).__tree_,
            __map_value_compare_pair_usize_usize_002d::new(rt::zeroed!(less_pair_usize_usize)),
        );
    }
}

impl map_string_pair_usize_usize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_d895::ctor(&raw mut (*this).__tree_, __map_value_compare_string_986c::new(rt::zeroed!(less_string)));
    }
}

impl map_string_string {
    #[inline]
    pub unsafe fn __Cr_ctor_fa1d5(this: *mut Self) {
        __tree_2d39::__Cr_ctor___map_value_compare_string_a718_ref_67e62(
            &raw mut (*this).__tree_,
            __map_value_compare_string_a718::__Cr_new_less_string_943ba(rt::zeroed!(less_string)),
        );
    }
}

impl map_string_unique_ptr_Calendar {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_abb5::ctor(&raw mut (*this).__tree_, __map_value_compare_string_c961::new(rt::zeroed!(less_string)));
    }
}

impl map_string_41f4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_394d::ctor(&raw mut (*this).__tree_, __map_value_compare_string_d562::new(rt::zeroed!(less_string)));
    }
}

impl map_string_7210 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_b65c::ctor(&raw mut (*this).__tree_, __map_value_compare_string_7a73::new(rt::zeroed!(less_string)));
    }
}

impl map_string_usize {
    #[inline]
    pub unsafe fn __Cr_ctor_b1dd9(this: *mut Self) {
        __tree_6eee::__Cr_ctor___map_value_compare_string_5332_ref_26475(
            &raw mut (*this).__tree_,
            __map_value_compare_string_5332::__Cr_new_less_string_826ff(rt::zeroed!(less_string)),
        );
    }
}

impl map_string_OrderedStats {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_6fc1::ctor(&raw mut (*this).__tree_, __map_value_compare_string_8e92::new(rt::zeroed!(less_string)));
    }
}

impl map_string_PhaseStats {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_d41f::ctor(&raw mut (*this).__tree_, __map_value_compare_string_58b3::new(rt::zeroed!(less_string)));
    }
}

impl map_u8_u8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_cc9d::ctor(
            &raw mut (*this).__tree_,
            __map_value_compare_u8_pair_const_u8_u8_less_u8::new(rt::zeroed!(less_u8)),
        );
    }
}

impl map_u32_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_f4a3::ctor(
            &raw mut (*this).__tree_,
            __map_value_compare_u32_pair_const_u32_i32_less_u32::new(rt::zeroed!(less_u32)),
        );
    }
}

impl map_u32_string {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_cf6a::ctor(&raw mut (*this).__tree_, __map_value_compare_u32_2521::new(rt::zeroed!(less_u32)));
    }
}

impl map_u32_vector_pair_u32_u8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_6128::ctor(&raw mut (*this).__tree_, __map_value_compare_u32_731c::new(rt::zeroed!(less_u32)));
    }
}

impl map_u32_8547 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_d40f::ctor(&raw mut (*this).__tree_, __map_value_compare_u32_88bb::new(rt::zeroed!(less_u32)));
    }
}

impl map_u32_vector_UniqueArray_i8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_1744::ctor(&raw mut (*this).__tree_, __map_value_compare_u32_88e2::new(rt::zeroed!(less_u32)));
    }
}

impl map_u32_u32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_32b9::ctor___map_value_compare_u32_pair_const_u32_u32_less_u32_ref(
            &raw mut (*this).__tree_,
            __map_value_compare_u32_pair_const_u32_u32_less_u32::new(rt::zeroed!(less_u32)),
        );
    }
}

impl map_u32_NameMap {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_c4d6::ctor(&raw mut (*this).__tree_, __map_value_compare_u32_b15f::new(rt::zeroed!(less_u32)));
    }
}

impl CompilationPriorities {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_dc5d::ctor(&raw mut (*this).__tree_, __map_value_compare_u32_8540::new(rt::zeroed!(less_u32)));
    }
}

impl map_u32_WireBytesRef {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_ffef::ctor(&raw mut (*this).__tree_, __map_value_compare_u32_0f89::new(rt::zeroed!(less_u32)));
    }
}

impl map_usize_6abe {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_a9e4::ctor(&raw mut (*this).__tree_, __map_value_compare_usize_a3ba::new(rt::zeroed!(less_usize)));
    }
}

impl map_usize_unique_ptr_AllocationNode {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_3988::ctor(&raw mut (*this).__tree_, __map_value_compare_usize_1003::new(rt::zeroed!(less_usize)));
    }
}

impl map_usize_unique_ptr_WasmCode {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_4dd3::ctor(&raw mut (*this).__tree_, __map_value_compare_usize_cbf3::new(rt::zeroed!(less_usize)));
    }
}

impl map_usize_u32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_0adf::ctor(&raw mut (*this).__tree_, __map_value_compare_usize_e4e9::new(rt::zeroed!(less_usize)));
    }
}

impl map_usize_usize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_e684::ctor(&raw mut (*this).__tree_, __map_value_compare_usize_c96a::new(rt::zeroed!(less_usize)));
    }
}

impl map_usize_RangeStack {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_0e2a::ctor(&raw mut (*this).__tree_, __map_value_compare_usize_1453::new(rt::zeroed!(less_usize)));
    }
}

impl map_usize_eb65 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_ca2a::ctor(&raw mut (*this).__tree_, __map_value_compare_usize_e9ea::new(rt::zeroed!(less_usize)));
    }
}

impl map_usize_83d6 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_9fc5::ctor(&raw mut (*this).__tree_, __map_value_compare_usize_a947::new(rt::zeroed!(less_usize)));
    }
}

impl map_usize_WasmCodePointer {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_a883::ctor(&raw mut (*this).__tree_, __map_value_compare_usize_9af6::new(rt::zeroed!(less_usize)));
    }
}

impl map_usize_WasmCode_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_f2f9::ctor(&raw mut (*this).__tree_, __map_value_compare_usize_dd84::new(rt::zeroed!(less_usize)));
    }
}

impl map_Isolate_ptr_b792 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_c0e8::ctor(
            &raw mut (*this).__tree_,
            __map_value_compare_Isolate_ptr_2429::new(rt::zeroed!(__Cr_less_Isolate_ptr_e452a)),
        );
    }
}

impl WasmCompileControlsMap {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_a276::ctor(
            &raw mut (*this).__tree_,
            __map_value_compare_Isolate_ptr_3ead::new(rt::zeroed!(__Cr_less_Isolate_ptr_e452a)),
        );
    }
}

impl map_Isolate_ptr_HeadAndTail {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_c97f::ctor(
            &raw mut (*this).__tree_,
            __map_value_compare_Isolate_ptr_6a27::new(rt::zeroed!(__Cr_less_Isolate_ptr_394ff)),
        );
    }
}

impl map_Label_ptr_vector_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_72db::ctor(
            &raw mut (*this).__tree_,
            __map_value_compare_Label_ptr_2af6::new(rt::zeroed!(less_Label_ptr)),
        );
    }
}

impl map_Zone_ptr_usize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_7884::ctor(&raw mut (*this).__tree_, __map_value_compare_Zone_ptr_a736::new(rt::zeroed!(less_Zone_ptr)));
    }
}

impl map_Impl_ptr_e5d5 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_5517::ctor(
            &raw mut (*this).__tree_,
            __map_value_compare_Impl_ptr_dfb2::new(rt::zeroed!(CodeAssemblerVariable_ImplComparator)),
        );
    }
}

impl map_Impl_ptr_Node_ptr_ImplComparator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_4858::ctor(
            &raw mut (*this).__tree_,
            __map_value_compare_Impl_ptr_3c7b::new(rt::zeroed!(CodeAssemblerVariable_ImplComparator)),
        );
    }
}

impl map_OpIndex_5337 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_e08b::ctor(&raw mut (*this).__tree_, __map_value_compare_OpIndex_569c::new(rt::zeroed!(less_OpIndex)));
    }
}

impl map_OpIndex_OpIndex {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_7e15::ctor(&raw mut (*this).__tree_, __map_value_compare_OpIndex_c9b7::new(rt::zeroed!(less_OpIndex)));
    }
}

impl map_ValueNode_ptr_NodeUse {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_02d0::ctor___map_value_compare_ValueNode_ptr_e8f6_ref(
            &raw mut (*this).__tree_,
            __map_value_compare_ValueNode_ptr_e8f6::new(rt::zeroed!(less_ValueNode_ptr)),
        );
    }
}

impl map_Key_20a9 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_697a::ctor(&raw mut (*this).__tree_, __map_value_compare_Key_1ffc::new(rt::zeroed!(less_Key)));
    }
}

impl map_String16_0b86 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_9bbe::ctor(&raw mut (*this).__tree_, __map_value_compare_String16_d590::new(rt::zeroed!(less_String16)));
    }
}

impl map_String16_unique_ptr_Location {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_0a02::ctor(&raw mut (*this).__tree_, __map_value_compare_String16_b11b::new(rt::zeroed!(less_String16)));
    }
}

impl map_String16_BreakpointInfo {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_5132::ctor(&raw mut (*this).__tree_, __map_value_compare_String16_d1f7::new(rt::zeroed!(less_String16)));
    }
}

impl map_void_ptr_HeadAndTail {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_082f::ctor(&raw mut (*this).__tree_, __map_value_compare_void_ptr_7be6::new(rt::zeroed!(less_void_ptr)));
    }
}

impl map_ea5a {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_const_AstRawString_ptr, __a: ZoneAllocator_5c3c) {
        __tree_c15b::ctor(&raw mut (*this).__tree_, __map_value_compare_180b::new(__comp), __a);
    }
}

impl map_40e3 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        __comp: SourceTextModuleDescriptor_AstRawStringComparer,
        __a: ZoneAllocator_5c3c,
    ) {
        __tree_a9f2::ctor(&raw mut (*this).__tree_, __map_value_compare_fe28::new(__comp), __a);
    }
}

impl map_ff67 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: ImportAttributesKeyComparer, __a: ZoneAllocator_dcaa) {
        __tree_6a1b::ctor(&raw mut (*this).__tree_, __map_value_compare_5302::new(__comp), __a);
    }
}

impl map_7e33 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        __comp: SourceTextModuleDescriptor_AstRawStringComparer,
        __a: ZoneAllocator_523c,
    ) {
        __tree_b5e7::ctor(&raw mut (*this).__tree_, __map_value_compare_c6e9::new(__comp), __a);
    }
}

impl map_f64_u32_less_f64_d453 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_f64, __a: ZoneAllocator_pair_const_f64_u32) {
        __tree_8929::ctor(
            &raw mut (*this).__tree_,
            __map_value_compare_f64_pair_const_f64_u32_less_f64::new(__comp),
            __a,
        );
    }
}

impl map_i32_6c5d {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_i32, __a: ZoneAllocator_pair_const_i32_OsrScopeState) {
        __tree_1444::ctor(&raw mut (*this).__tree_, __map_value_compare_i32_edf9::new(__comp), __a);
    }
}

impl map_i32_i32_less_i32_9142 {
    #[inline]
    pub unsafe fn ctor_less_i32_ref(this: *mut Self, __comp: less_i32, __a: ZoneAllocator_pair_const_i32_i32) {
        __tree_6390::ctor___map_value_compare_i32_pair_const_i32_i32_less_i32_ref(
            &raw mut (*this).__tree_,
            __map_value_compare_i32_pair_const_i32_i32_less_i32::new(__comp),
            __a,
        );
    }
}

impl map_i32_324c {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_i32, __a: ZoneAllocator_6874) {
        __tree_e23b::ctor(&raw mut (*this).__tree_, __map_value_compare_i32_658e::new(__comp), __a);
    }
}

impl map_i32_7ec7 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_i32, __a: ZoneAllocator_pair_const_i32_BasicBlock_ptr) {
        __tree_bd99::ctor(&raw mut (*this).__tree_, __map_value_compare_i32_de4e::new(__comp), __a);
    }
}

impl map_i32_916d {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_i32, __a: ZoneAllocator_pair_const_i32_Environment_ptr) {
        __tree_e43e::ctor(&raw mut (*this).__tree_, __map_value_compare_i32_d0bc::new(__comp), __a);
    }
}

impl map_i32_3f10 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_i32, __a: ZoneAllocator_04bd) {
        __tree_e626::ctor(&raw mut (*this).__tree_, __map_value_compare_i32_5495::new(__comp), __a);
    }
}

impl map_i32_2cce {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_i32, __a: ZoneAllocator_d02e) {
        __tree_e423::ctor(&raw mut (*this).__tree_, __map_value_compare_i32_0ead::new(__comp), __a);
    }
}

impl map_i32_1478 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_i32, __a: ZoneAllocator_pair_const_i32_PhiMapValue_ptr) {
        __tree_fa61::ctor(&raw mut (*this).__tree_, __map_value_compare_i32_44ca::new(__comp), __a);
    }
}

impl map_i32_2fe8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_i32, __a: ZoneAllocator_pair_const_i32_ContextScopeInfo) {
        __tree_25a5::ctor(&raw mut (*this).__tree_, __map_value_compare_i32_5f2c::new(__comp), __a);
    }
}

impl map_i32_ae10 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_i32, __a: ZoneAllocator_pair_const_i32_Int32Constant_ptr) {
        __tree_9a19::ctor(&raw mut (*this).__tree_, __map_value_compare_i32_7ed2::new(__comp), __a);
    }
}

impl map_i32_62c8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_i32, __a: ZoneAllocator_pair_const_i32_SmiConstant_ptr) {
        __tree_1243::ctor(&raw mut (*this).__tree_, __map_value_compare_i32_7e34::new(__comp), __a);
    }
}

impl map_i32_5a35 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_i32, __a: ZoneAllocator_a1d1) {
        __tree_6ecd::ctor(&raw mut (*this).__tree_, __map_value_compare_i32_241a::new(__comp), __a);
    }
}

impl map_isize_9533 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_isize, __a: ZoneAllocator_808d) {
        __tree_d519::ctor(&raw mut (*this).__tree_, __map_value_compare_isize_f214::new(__comp), __a);
    }
}

impl map_b2f2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_pair_Node_ptr_usize, __a: ZoneAllocator_5776) {
        __tree_bccf::ctor(&raw mut (*this).__tree_, __map_value_compare_aca3::new(__comp), __a);
    }
}

impl map_f200 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_pair_Node_ptr_usize, __a: ZoneAllocator_f01c) {
        __tree_23e5::ctor(&raw mut (*this).__tree_, __map_value_compare_4dad::new(__comp), __a);
    }
}

impl map_310c {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: DelayedInsertionMapCompare, __a: ZoneAllocator_cd4e) {
        __tree_41f9::ctor(&raw mut (*this).__tree_, __map_value_compare_7bdf::new(__comp), __a);
    }
}

impl map_acea {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_4dbe, __a: ZoneAllocator_e599) {
        __tree_2817::ctor(&raw mut (*this).__tree_, __map_value_compare_dbf7::new(__comp), __a);
    }
}

impl map_u32_bool_962b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_u32, __a: ZoneAllocator_pair_const_u32_bool) {
        __tree_a684::ctor(
            &raw mut (*this).__tree_,
            __map_value_compare_u32_pair_const_u32_bool_less_u32::new(__comp),
            __a,
        );
    }
}

impl map_u32_4b6c {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_u32, __a: ZoneAllocator_a91e) {
        __tree_4d58::ctor(&raw mut (*this).__tree_, __map_value_compare_u32_026d::new(__comp), __a);
    }
}

impl map_u32_7b37 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_u32, __a: ZoneAllocator_8b99) {
        __tree_f63c::ctor(&raw mut (*this).__tree_, __map_value_compare_u32_450c::new(__comp), __a);
    }
}

impl map_u32_2fd9 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_u32, __a: ZoneAllocator_47cc) {
        __tree_3bfc::ctor(&raw mut (*this).__tree_, __map_value_compare_u32_3056::new(__comp), __a);
    }
}

impl map_u32_07c7 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_u32, __a: ZoneAllocator_70a8) {
        __tree_f9f2::ctor(&raw mut (*this).__tree_, __map_value_compare_u32_aa33::new(__comp), __a);
    }
}

impl map_u32_MovableLabel_763d {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_u32, __a: ZoneAllocator_pair_const_u32_MovableLabel) {
        __tree_4e81::ctor(&raw mut (*this).__tree_, __map_value_compare_u32_767e::new(__comp), __a);
    }
}

impl map_usize_29e5 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_usize, __a: ZoneAllocator_94c0) {
        __tree_733e::ctor(&raw mut (*this).__tree_, __map_value_compare_usize_d3a9::new(__comp), __a);
    }
}

impl map_usize_1d63 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_usize, __a: ZoneAllocator_5099) {
        __tree_7559::ctor(&raw mut (*this).__tree_, __map_value_compare_usize_d03d::new(__comp), __a);
    }
}

impl map_usize_4ac8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_usize, __a: ZoneAllocator_9c54) {
        __tree_dc92::ctor(&raw mut (*this).__tree_, __map_value_compare_usize_57cc::new(__comp), __a);
    }
}

impl map_Vector_const_u32_40d0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: CharacterClassStringLess, __a: ZoneAllocator_9f78) {
        __tree_48ae::ctor(&raw mut (*this).__tree_, __map_value_compare_Vector_const_u32_3f02::new(__comp), __a);
    }
}

impl map_RootIndex_a9c6 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_RootIndex, __a: ZoneAllocator_8e0b) {
        __tree_10dd::ctor(&raw mut (*this).__tree_, __map_value_compare_RootIndex_b159::new(__comp), __a);
    }
}

impl map_Tagged_Smi_u32_a618 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_Tagged_Smi, __a: ZoneAllocator_pair_const_Tagged_Smi_u32) {
        __tree_4b89::ctor(&raw mut (*this).__tree_, __map_value_compare_Tagged_Smi_21f5::new(__comp), __a);
    }
}

impl map_ZoneObject_ptr_ba08 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_ZoneObject_ptr, __a: ZoneAllocator_70c4) {
        __tree_3773::ctor(&raw mut (*this).__tree_, __map_value_compare_ZoneObject_ptr_b853::new(__comp), __a);
    }
}

impl map_MoveKey_Dummy_d057 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_MoveKey, __a: ZoneAllocator_pair_const_MoveKey_Dummy) {
        __tree_44a0::ctor(&raw mut (*this).__tree_, __map_value_compare_MoveKey_ac94::new(__comp), __a);
    }
}

impl map_MoveKey_usize_5ca7 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_MoveKey, __a: ZoneAllocator_pair_const_MoveKey_usize) {
        __tree_6abb::ctor(&raw mut (*this).__tree_, __map_value_compare_MoveKey_4318::new(__comp), __a);
    }
}

impl map_BasicBlock_ptr_1fcb {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __Cr_less_BasicBlock_ptr_c71eb, __a: ZoneAllocator_6b34) {
        __tree_a94c::ctor(&raw mut (*this).__tree_, __map_value_compare_BasicBlock_ptr_b605::new(__comp), __a);
    }
}

impl map_HeapObjectRef_8da3 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_HeapObjectRef, __a: ZoneAllocator_415e) {
        __tree_c811::ctor(&raw mut (*this).__tree_, __map_value_compare_HeapObjectRef_6d76::new(__comp), __a);
    }
}

impl map_HeapObjectRef_9a85 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_HeapObjectRef, __a: ZoneAllocator_4765) {
        __tree_533d::ctor(&raw mut (*this).__tree_, __map_value_compare_HeapObjectRef_5529::new(__comp), __a);
    }
}

impl map_df5e {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_InstructionOperand_ptr, __a: ZoneAllocator_fa75) {
        __tree_7bd4::ctor(&raw mut (*this).__tree_, __map_value_compare_99d8::new(__comp), __a);
    }
}

impl map_8042 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: OperandAsKeyLess, __a: ZoneAllocator_c355) {
        __tree_766f::ctor(&raw mut (*this).__tree_, __map_value_compare_ae32::new(__comp), __a);
    }
}

impl map_b801 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: OperandAsKeyLess, __a: ZoneAllocator_62fd) {
        __tree_22e9::ctor(&raw mut (*this).__tree_, __map_value_compare_594b::new(__comp), __a);
    }
}

impl map_MapRef_3bac {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_MapRef, __a: internal_ZoneAllocator_92e6_e92e6) {
        __tree_60ba::ctor(&raw mut (*this).__tree_, __map_value_compare_MapRef_69f3::new(__comp), __a);
    }
}

impl map_Node_ptr_30b0 {
    #[inline]
    pub unsafe fn ctor_less_Node_ptr_ref(this: *mut Self, __comp: less_Node_ptr, __a: ZoneAllocator_d349) {
        __tree_d801::ctor___map_value_compare_Node_ptr_6984_ref(
            &raw mut (*this).__tree_,
            __map_value_compare_Node_ptr_6984::new(__comp),
            __a,
        );
    }
}

impl map_Node_ptr_653b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_Node_ptr, __a: ZoneAllocator_e4eb) {
        __tree_60fd::ctor(&raw mut (*this).__tree_, __map_value_compare_Node_ptr_aeb9::new(__comp), __a);
    }
}

impl map_Node_ptr_529c {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        __comp: less_Node_ptr,
        __a: internal_ZoneAllocator_pair_const_Node_ptr_FieldInfo_3214d,
    ) {
        __tree_b651::ctor(&raw mut (*this).__tree_, __map_value_compare_Node_ptr_5407::new(__comp), __a);
    }
}

impl map_Node_ptr_06b6 {
    #[inline]
    pub unsafe fn ctor_less_Node_ptr_ref(
        this: *mut Self,
        __comp: less_Node_ptr,
        __a: internal_ZoneAllocator_pair_const_Node_ptr_FieldInfo_d0dfd,
    ) {
        __tree_52ea::ctor___map_value_compare_Node_ptr_300a_ref(
            &raw mut (*this).__tree_,
            __map_value_compare_Node_ptr_300a::new(__comp),
            __a,
        );
    }
}

impl map_Node_ptr_63ab {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_Node_ptr, __a: ZoneAllocator_8e04) {
        __tree_6b46::ctor(&raw mut (*this).__tree_, __map_value_compare_Node_ptr_fd35::new(__comp), __a);
    }
}

impl map_Node_ptr_f90f {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_Node_ptr, __a: ZoneAllocator_eaf6) {
        __tree_1115::ctor(&raw mut (*this).__tree_, __map_value_compare_Node_ptr_68d1::new(__comp), __a);
    }
}

impl map_RpoNumber_b94b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_RpoNumber, __a: ZoneAllocator_3cb0) {
        __tree_e066::ctor(&raw mut (*this).__tree_, __map_value_compare_RpoNumber_24e5::new(__comp), __a);
    }
}

impl map_RpoNumber_a069 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_RpoNumber, __a: ZoneAllocator_8e37) {
        __tree_dd27::ctor(&raw mut (*this).__tree_, __map_value_compare_RpoNumber_ca10::new(__comp), __a);
    }
}

impl map_0822 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_TopLevelLiveRange_ptr, __a: ZoneAllocator_6d3c) {
        __tree_b74c::ctor(&raw mut (*this).__tree_, __map_value_compare_5165::new(__comp), __a);
    }
}

impl map_2ef9 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        __comp: LinearScanAllocator_ComputeStateFromManyPredecessors_TopLevelLiveRangeComparator,
        __a: ZoneAllocator_ff56,
    ) {
        __tree_dd07::ctor(&raw mut (*this).__tree_, __map_value_compare_b63c::new(__comp), __a);
    }
}

impl map_44a7 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_TopLevelLiveRange_ptr, __a: ZoneAllocator_e7ae) {
        __tree_d122::ctor(&raw mut (*this).__tree_, __map_value_compare_10ec::new(__comp), __a);
    }
}

impl map_d304 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_TopLevelLiveRange_ptr, __a: ZoneAllocator_b844) {
        __tree_ad24::ctor(&raw mut (*this).__tree_, __map_value_compare_efad::new(__comp), __a);
    }
}

impl map_Variable_1886 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_Variable, __a: ZoneAllocator_pair_const_Variable_Node_ptr) {
        __tree_af6c::ctor(&raw mut (*this).__tree_, __map_value_compare_Variable_b6d2::new(__comp), __a);
    }
}

impl map_OpIndex_usize_9cb4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_OpIndex, __a: ZoneAllocator_pair_const_OpIndex_usize) {
        __tree_141c::ctor(&raw mut (*this).__tree_, __map_value_compare_OpIndex_cade::new(__comp), __a);
    }
}

impl map_f593 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_InlinedAllocation_ptr, __a: ZoneAllocator_399b) {
        __tree_b11a::ctor(&raw mut (*this).__tree_, __map_value_compare_1a96::new(__comp), __a);
    }
}

impl map_ValueNode_ptr_6f3b {
    #[inline]
    pub unsafe fn ctor_less_ValueNode_ptr_ref(this: *mut Self, __comp: less_ValueNode_ptr, __a: ZoneAllocator_039b) {
        __tree_adf9::ctor___map_value_compare_ValueNode_ptr_88fe_ref(
            &raw mut (*this).__tree_,
            __map_value_compare_ValueNode_ptr_88fe::new(__comp),
            __a,
        );
    }
}

impl map_ValueNode_ptr_2be6 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_ValueNode_ptr, __a: ZoneAllocator_pair_const_ValueNode_ptr_Range) {
        __tree_e27c::ctor(&raw mut (*this).__tree_, __map_value_compare_ValueNode_ptr_265f::new(__comp), __a);
    }
}

impl map_Capture_ptr_77e5 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: ParserImpl_u8_0_CaptureNameLess, __a: ZoneAllocator_6a40) {
        __tree_8b25::ctor(&raw mut (*this).__tree_, __map_value_compare_Capture_ptr_ab2b::new(__comp), __a);
    }
}

impl map_Capture_ptr_3de9 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: ParserImpl_u8_1_CaptureNameLess, __a: ZoneAllocator_6a40) {
        __tree_5bbe::ctor(&raw mut (*this).__tree_, __map_value_compare_Capture_ptr_c936::new(__comp), __a);
    }
}

impl map_Capture_ptr_8f80 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: ParserImpl_u16_0_CaptureNameLess, __a: ZoneAllocator_6a40) {
        __tree_d276::ctor(&raw mut (*this).__tree_, __map_value_compare_Capture_ptr_b678::new(__comp), __a);
    }
}

impl map_Capture_ptr_2ae9 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: ParserImpl_u16_1_CaptureNameLess, __a: ZoneAllocator_6a40) {
        __tree_bbbf::ctor(&raw mut (*this).__tree_, __map_value_compare_Capture_ptr_1b9d::new(__comp), __a);
    }
}

impl map_const_string_const_string_less {
    #[inline]
    pub unsafe fn ctor_map_const_string_const_string_less_ref(this: *mut Self, __m: *const Self) {
        __tree_9077::ctor(&raw mut (*this).__tree_, &raw const (*__m).__tree_);
    }
}

impl map_string_string {
    #[inline]
    pub unsafe fn __Cr_ctor_map_string_string_ref_33e9a(this: *mut Self, __m: *const Self) {
        __tree_2d39::__Cr_ctor___tree_2d39_ref_46500(&raw mut (*this).__tree_, &raw const (*__m).__tree_);
    }
}

impl map_Node_ptr_30b0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __m: *const Self) {
        __tree_d801::ctor(&raw mut (*this).__tree_, &raw const (*__m).__tree_);
    }
}

impl map_Node_ptr_06b6 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __m: *const Self) {
        __tree_52ea::ctor(&raw mut (*this).__tree_, &raw const (*__m).__tree_);
    }
}

impl map_i32_2cce {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __m: *const Self) -> *mut Self {
        __tree_e423::op_assign(&raw mut (*this).__tree_, &raw const (*__m).__tree_);
        this
    }
}

impl map_b2f2 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __m: *const Self) -> *mut Self {
        __tree_bccf::op_assign(&raw mut (*this).__tree_, &raw const (*__m).__tree_);
        this
    }
}

impl map_f200 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __m: *const Self) -> *mut Self {
        __tree_23e5::op_assign(&raw mut (*this).__tree_, &raw const (*__m).__tree_);
        this
    }
}

impl map_string_string {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __m: *const Self) -> *mut Self {
        __tree_2d39::op_assign(&raw mut (*this).__tree_, &raw const (*__m).__tree_);
        this
    }
}

impl map_u32_2fd9 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __m: *const Self) -> *mut Self {
        __tree_3bfc::op_assign(&raw mut (*this).__tree_, &raw const (*__m).__tree_);
        this
    }
}

impl map_Node_ptr_529c {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __m: *const Self) -> *mut Self {
        __tree_b651::op_assign(&raw mut (*this).__tree_, &raw const (*__m).__tree_);
        this
    }
}

impl map_Node_ptr_63ab {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __m: *const Self) -> *mut Self {
        __tree_6b46::op_assign(&raw mut (*this).__tree_, &raw const (*__m).__tree_);
        this
    }
}

impl map_Node_ptr_f90f {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __m: *const Self) -> *mut Self {
        __tree_1115::op_assign(&raw mut (*this).__tree_, &raw const (*__m).__tree_);
        this
    }
}

impl map_Variable_1886 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __m: *const Self) -> *mut Self {
        __tree_af6c::op_assign(&raw mut (*this).__tree_, &raw const (*__m).__tree_);
        this
    }
}

impl map_i32_i32_less_i32_9142 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __m: *mut Self) {
        __tree_6390::ctor(&raw mut (*this).__tree_, &raw mut (*__m).__tree_);
    }
}

impl map_string_string {
    #[inline]
    pub unsafe fn __Cr_ctor_map_string_string_ref_685cc(this: *mut Self, __m: *mut Self) {
        __tree_2d39::__Cr_ctor___tree_2d39_ref_d7e0e(&raw mut (*this).__tree_, &raw mut (*__m).__tree_);
    }
}

impl map_ValueNode_ptr_6f3b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __m: *mut Self) {
        __tree_adf9::ctor(&raw mut (*this).__tree_, &raw mut (*__m).__tree_);
    }
}

impl map_ValueNode_ptr_NodeUse {
    #[inline]
    pub unsafe fn ctor_map_ValueNode_ptr_NodeUse_ref(this: *mut Self, __m: *mut Self) {
        __tree_02d0::ctor(&raw mut (*this).__tree_, &raw mut (*__m).__tree_);
    }
}

impl map_u8_u8 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __m: *mut Self) -> *mut Self {
        __tree_cc9d::op_assign(&raw mut (*this).__tree_, &raw mut (*__m).__tree_);
        this
    }
}

impl map_u32_vector_pair_u32_u8 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __m: *mut Self) -> *mut Self {
        __tree_6128::op_assign(&raw mut (*this).__tree_, &raw mut (*__m).__tree_);
        this
    }
}

impl map_u32_8547 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __m: *mut Self) -> *mut Self {
        __tree_d40f::op_assign(&raw mut (*this).__tree_, &raw mut (*__m).__tree_);
        this
    }
}

impl CompilationPriorities {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __m: *mut Self) -> *mut Self {
        __tree_dc5d::op_assign(&raw mut (*this).__tree_, &raw mut (*__m).__tree_);
        this
    }
}

impl map_const_string_const_string_less {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_9077::dtor(&raw mut (*this).__tree_); }
}

impl map_const_string_MeasureUnit_less {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_315e::dtor(&raw mut (*this).__tree_); }
}

impl map_const_u8_ptr_15b2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_f258::dtor(&raw mut (*this).__tree_); }
}

impl map_ea5a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_c15b::dtor(&raw mut (*this).__tree_); }
}

impl map_void_ptr_ptr_u8_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_dd37::dtor(&raw mut (*this).__tree_); }
}

impl map_f64_u32_less_f64_d453 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_8929::dtor(&raw mut (*this).__tree_); }
}

impl map_i32_6c5d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_1444::dtor(&raw mut (*this).__tree_); }
}

impl map_i32_Segment {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_44c8::dtor(&raw mut (*this).__tree_); }
}

impl map_i32_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_b4ae::dtor(&raw mut (*this).__tree_); }
}

impl map_i32_i32_less_i32_9142 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_6390::dtor(&raw mut (*this).__tree_); }
}

impl map_i32_unordered_set_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_d3a3::dtor(&raw mut (*this).__tree_); }
}

impl map_i32_CaseClause_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_c114::dtor(&raw mut (*this).__tree_); }
}

impl map_i32_Handle_Script {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_42da::dtor(&raw mut (*this).__tree_); }
}

impl map_i32_JumpInfo {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_108d::dtor(&raw mut (*this).__tree_); }
}

impl map_i32_324c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_e23b::dtor(&raw mut (*this).__tree_); }
}

impl map_i32_916d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_e43e::dtor(&raw mut (*this).__tree_); }
}

impl map_i32_3f10 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_e626::dtor(&raw mut (*this).__tree_); }
}

impl map_i32_2fe8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_25a5::dtor(&raw mut (*this).__tree_); }
}

impl map_i32_PerContextData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_a958::dtor(&raw mut (*this).__tree_); }
}

impl map_i32_V8InspectorSessionImpl_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_8a3e::dtor(&raw mut (*this).__tree_); }
}

impl map_isize_6e5c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_495b::dtor(&raw mut (*this).__tree_); }
}

impl map_pair_i32_String16_f64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_51c6::dtor(&raw mut (*this).__tree_); }
}

impl map_pair_i32_String16_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_7a55::dtor(&raw mut (*this).__tree_); }
}

impl map_pair_isize_isize_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_3d9c::dtor(&raw mut (*this).__tree_); }
}

impl map_pair_usize_usize_u32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_c9f0::dtor(&raw mut (*this).__tree_); }
}

impl map_310c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_41f9::dtor(&raw mut (*this).__tree_); }
}

impl map_string_string {
    #[inline]
    pub unsafe fn __Cr_dtor_5d044(this: *mut Self) { __tree_2d39::__Cr_dtor_206fe(&raw mut (*this).__tree_); }
}

impl map_string_unique_ptr_Calendar {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_abb5::dtor(&raw mut (*this).__tree_); }
}

impl map_string_41f4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_394d::dtor(&raw mut (*this).__tree_); }
}

impl map_string_7210 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_b65c::dtor(&raw mut (*this).__tree_); }
}

impl map_string_usize {
    #[inline]
    pub unsafe fn __Cr_dtor_d3438(this: *mut Self) { __tree_6eee::__Cr_dtor_f61ab(&raw mut (*this).__tree_); }
}

impl map_string_OrderedStats {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_6fc1::dtor(&raw mut (*this).__tree_); }
}

impl map_string_PhaseStats {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_d41f::dtor(&raw mut (*this).__tree_); }
}

impl map_u8_u8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_cc9d::dtor(&raw mut (*this).__tree_); }
}

impl map_u32_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_f4a3::dtor(&raw mut (*this).__tree_); }
}

impl map_u32_string {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_cf6a::dtor(&raw mut (*this).__tree_); }
}

impl map_u32_vector_pair_u32_u8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_6128::dtor(&raw mut (*this).__tree_); }
}

impl map_u32_8547 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_d40f::dtor(&raw mut (*this).__tree_); }
}

impl map_u32_vector_UniqueArray_i8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_1744::dtor(&raw mut (*this).__tree_); }
}

impl map_u32_u32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_32b9::dtor(&raw mut (*this).__tree_); }
}

impl map_u32_MovableLabel_763d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_4e81::dtor(&raw mut (*this).__tree_); }
}

impl map_u32_NameMap {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_c4d6::dtor(&raw mut (*this).__tree_); }
}

impl CompilationPriorities {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_dc5d::dtor(&raw mut (*this).__tree_); }
}

impl map_u32_WireBytesRef {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_ffef::dtor(&raw mut (*this).__tree_); }
}

impl map_usize_6abe {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_a9e4::dtor(&raw mut (*this).__tree_); }
}

impl map_usize_unique_ptr_AllocationNode {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_3988::dtor(&raw mut (*this).__tree_); }
}

impl map_usize_unique_ptr_WasmCode {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_4dd3::dtor(&raw mut (*this).__tree_); }
}

impl map_usize_u32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_0adf::dtor(&raw mut (*this).__tree_); }
}

impl map_usize_usize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_e684::dtor(&raw mut (*this).__tree_); }
}

impl map_usize_RangeStack {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_0e2a::dtor(&raw mut (*this).__tree_); }
}

impl map_usize_eb65 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_ca2a::dtor(&raw mut (*this).__tree_); }
}

impl map_usize_83d6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_9fc5::dtor(&raw mut (*this).__tree_); }
}

impl map_usize_WasmCode_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_f2f9::dtor(&raw mut (*this).__tree_); }
}

impl map_Isolate_ptr_b792 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_c0e8::dtor(&raw mut (*this).__tree_); }
}

impl map_Label_ptr_vector_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_72db::dtor(&raw mut (*this).__tree_); }
}

impl map_Tagged_Smi_u32_a618 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_4b89::dtor(&raw mut (*this).__tree_); }
}

impl map_Zone_ptr_usize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_7884::dtor(&raw mut (*this).__tree_); }
}

impl map_MoveKey_Dummy_d057 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_44a0::dtor(&raw mut (*this).__tree_); }
}

impl map_MoveKey_usize_5ca7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_6abb::dtor(&raw mut (*this).__tree_); }
}

impl map_BasicBlock_ptr_1fcb {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_a94c::dtor(&raw mut (*this).__tree_); }
}

impl map_Impl_ptr_e5d5 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_5517::dtor(&raw mut (*this).__tree_); }
}

impl map_Impl_ptr_Node_ptr_ImplComparator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_4858::dtor(&raw mut (*this).__tree_); }
}

impl map_df5e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_7bd4::dtor(&raw mut (*this).__tree_); }
}

impl map_MapRef_3bac {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_60ba::dtor(&raw mut (*this).__tree_); }
}

impl map_Node_ptr_653b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_60fd::dtor(&raw mut (*this).__tree_); }
}

impl map_0822 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_b74c::dtor(&raw mut (*this).__tree_); }
}

impl map_2ef9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_dd07::dtor(&raw mut (*this).__tree_); }
}

impl map_44a7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_d122::dtor(&raw mut (*this).__tree_); }
}

impl map_OpIndex_usize_9cb4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_141c::dtor(&raw mut (*this).__tree_); }
}

impl map_OpIndex_5337 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_e08b::dtor(&raw mut (*this).__tree_); }
}

impl map_OpIndex_OpIndex {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_7e15::dtor(&raw mut (*this).__tree_); }
}

impl map_ValueNode_ptr_6f3b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_adf9::dtor(&raw mut (*this).__tree_); }
}

impl map_ValueNode_ptr_NodeUse {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_02d0::dtor(&raw mut (*this).__tree_); }
}

impl map_ValueNode_ptr_2be6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_e27c::dtor(&raw mut (*this).__tree_); }
}

impl map_Key_20a9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_697a::dtor(&raw mut (*this).__tree_); }
}

impl map_String16_0b86 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_9bbe::dtor(&raw mut (*this).__tree_); }
}

impl map_String16_unique_ptr_Location {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_0a02::dtor(&raw mut (*this).__tree_); }
}

impl map_String16_BreakpointInfo {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_5132::dtor(&raw mut (*this).__tree_); }
}

impl map_7e33 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_4512 {
        __map_iterator_4512::new(__tree_b5e7::begin(&raw mut (*this).__tree_))
    }
}

impl map_i32_6c5d {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_e269 {
        __map_iterator_e269::new(__tree_1444::begin(&raw mut (*this).__tree_))
    }
}

impl map_i32_i32_less_i32_9142 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_8192 {
        __map_iterator_8192::new___tree_iterator_730f(__tree_6390::begin(&raw mut (*this).__tree_))
    }
}

impl map_i32_unordered_set_i32 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_dd60 {
        __map_iterator_dd60::new(__tree_d3a3::begin(&raw mut (*this).__tree_))
    }
}

impl map_i32_916d {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_4b45 {
        __map_iterator_4b45::new(__tree_e43e::begin(&raw mut (*this).__tree_))
    }
}

impl map_i32_3f10 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_aa83 {
        __map_iterator_aa83::new(__tree_e626::begin(&raw mut (*this).__tree_))
    }
}

impl map_i32_ae10 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_0f06 {
        __map_iterator_0f06::new(__tree_9a19::begin(&raw mut (*this).__tree_))
    }
}

impl map_i32_62c8 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_9c8f {
        __map_iterator_9c8f::new(__tree_1243::begin(&raw mut (*this).__tree_))
    }
}

impl map_i32_5a35 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_6a1d {
        __map_iterator_6a1d::new(__tree_6ecd::begin(&raw mut (*this).__tree_))
    }
}

impl map_i32_PerContextData {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_0e7c {
        __map_iterator_0e7c::new(__tree_a958::begin(&raw mut (*this).__tree_))
    }
}

impl map_i32_V8InspectorSessionImpl_ptr {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_f789 {
        __map_iterator_f789::new(__tree_8a3e::begin(&raw mut (*this).__tree_))
    }
}

impl map_isize_6e5c {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_9963 {
        __map_iterator_9963::new(__tree_495b::begin(&raw mut (*this).__tree_))
    }
}

impl map_isize_9533 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_8b3f {
        __map_iterator_8b3f::new(__tree_d519::begin(&raw mut (*this).__tree_))
    }
}

impl map_pair_usize_usize_u32 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_fc60 {
        __map_iterator_fc60::new(__tree_c9f0::begin(&raw mut (*this).__tree_))
    }
}

impl map_310c {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_a97e {
        __map_iterator_a97e::new(__tree_41f9::begin(&raw mut (*this).__tree_))
    }
}

impl map_string_string {
    #[inline]
    pub unsafe fn __Cr_begin_8cb0b(this: *mut Self) -> __map_iterator_5ad6 {
        __map_iterator_5ad6::__Cr_new___tree_iterator_98de_32ba5(__tree_2d39::__Cr_begin_a5f0d(
            &raw mut (*this).__tree_,
        ))
    }
}

impl map_string_usize {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_4b37 {
        __map_iterator_4b37::new(__tree_6eee::begin(&raw mut (*this).__tree_))
    }
}

impl map_string_OrderedStats {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_ef54 {
        __map_iterator_ef54::new(__tree_6fc1::begin(&raw mut (*this).__tree_))
    }
}

impl map_string_PhaseStats {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_c606 {
        __map_iterator_c606::new(__tree_d41f::begin(&raw mut (*this).__tree_))
    }
}

impl map_u32_4b6c {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_c685 {
        __map_iterator_c685::new(__tree_4d58::begin(&raw mut (*this).__tree_))
    }
}

impl map_u32_07c7 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_6750 {
        __map_iterator_6750::new(__tree_f9f2::begin(&raw mut (*this).__tree_))
    }
}

impl map_u32_NameMap {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_680d {
        __map_iterator_680d::new(__tree_c4d6::begin(&raw mut (*this).__tree_))
    }
}

impl map_u32_WireBytesRef {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_122f {
        __map_iterator_122f::new(__tree_ffef::begin(&raw mut (*this).__tree_))
    }
}

impl map_usize_unique_ptr_AllocationNode {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_f005 {
        __map_iterator_f005::new(__tree_3988::begin(&raw mut (*this).__tree_))
    }
}

impl map_usize_unique_ptr_WasmCode {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_cdfd {
        __map_iterator_cdfd::new(__tree_4dd3::begin(&raw mut (*this).__tree_))
    }
}

impl map_usize_u32 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_d489 {
        __map_iterator_d489::new(__tree_0adf::begin(&raw mut (*this).__tree_))
    }
}

impl map_usize_RangeStack {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_10aa {
        __map_iterator_10aa::new(__tree_0e2a::begin(&raw mut (*this).__tree_))
    }
}

impl map_usize_eb65 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_ea85 {
        __map_iterator_ea85::new(__tree_ca2a::begin(&raw mut (*this).__tree_))
    }
}

impl map_usize_83d6 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_99a7 {
        __map_iterator_99a7::new(__tree_9fc5::begin(&raw mut (*this).__tree_))
    }
}

impl map_usize_WasmCodePointer {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_61ad {
        __map_iterator_61ad::new(__tree_a883::begin(&raw mut (*this).__tree_))
    }
}

impl map_usize_29e5 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_311d {
        __map_iterator_311d::new(__tree_733e::begin(&raw mut (*this).__tree_))
    }
}

impl map_usize_1d63 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_8796 {
        __map_iterator_8796::new(__tree_7559::begin(&raw mut (*this).__tree_))
    }
}

impl map_usize_4ac8 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_24ac {
        __map_iterator_24ac::new(__tree_dc92::begin(&raw mut (*this).__tree_))
    }
}

impl map_usize_WasmCode_ptr {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_af26 {
        __map_iterator_af26::new(__tree_f2f9::begin(&raw mut (*this).__tree_))
    }
}

impl map_Isolate_ptr_b792 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_d297 {
        __map_iterator_d297::new(__tree_c0e8::begin(&raw mut (*this).__tree_))
    }
}

impl map_Vector_const_u32_40d0 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_3db5 {
        __map_iterator_3db5::new(__tree_48ae::begin(&raw mut (*this).__tree_))
    }
}

impl map_Isolate_ptr_HeadAndTail {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_10de {
        __map_iterator_10de::new___tree_iterator_317c(__tree_c97f::begin(&raw mut (*this).__tree_))
    }
}

impl map_RootIndex_a9c6 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_d85a {
        __map_iterator_d85a::new(__tree_10dd::begin(&raw mut (*this).__tree_))
    }
}

impl map_MoveKey_Dummy_d057 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_3d6b {
        __map_iterator_3d6b::new___tree_iterator_e836(__tree_44a0::begin(&raw mut (*this).__tree_))
    }
}

impl map_MoveKey_usize_5ca7 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_0680 {
        __map_iterator_0680::new___tree_iterator_2e03(__tree_6abb::begin(&raw mut (*this).__tree_))
    }
}

impl map_Impl_ptr_Node_ptr_ImplComparator {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_f568 {
        __map_iterator_f568::new(__tree_4858::begin(&raw mut (*this).__tree_))
    }
}

impl map_HeapObjectRef_8da3 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_6d94 {
        __map_iterator_6d94::new(__tree_c811::begin(&raw mut (*this).__tree_))
    }
}

impl map_HeapObjectRef_9a85 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_7cb0 {
        __map_iterator_7cb0::new(__tree_533d::begin(&raw mut (*this).__tree_))
    }
}

impl map_b801 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_4a0f {
        __map_iterator_4a0f::new(__tree_22e9::begin(&raw mut (*this).__tree_))
    }
}

impl map_MapRef_3bac {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_57c2 {
        __map_iterator_57c2::new(__tree_60ba::begin(&raw mut (*this).__tree_))
    }
}

impl map_Node_ptr_30b0 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_8e77 {
        __map_iterator_8e77::new(__tree_d801::begin(&raw mut (*this).__tree_))
    }
}

impl map_Node_ptr_06b6 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_37b9 {
        __map_iterator_37b9::new(__tree_52ea::begin(&raw mut (*this).__tree_))
    }
}

impl map_0822 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_148e {
        __map_iterator_148e::new___tree_iterator_d060(__tree_b74c::begin(&raw mut (*this).__tree_))
    }
}

impl map_2ef9 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_cb06 {
        __map_iterator_cb06::new___tree_iterator_1ac4(__tree_dd07::begin(&raw mut (*this).__tree_))
    }
}

impl map_OpIndex_5337 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_1c6c {
        __map_iterator_1c6c::new(__tree_e08b::begin(&raw mut (*this).__tree_))
    }
}

impl map_OpIndex_OpIndex {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_ccad {
        __map_iterator_ccad::new___tree_iterator_3734(__tree_7e15::begin(&raw mut (*this).__tree_))
    }
}

impl map_f593 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_79a2 {
        __map_iterator_79a2::new(__tree_b11a::begin(&raw mut (*this).__tree_))
    }
}

impl map_ValueNode_ptr_NodeUse {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_4502 {
        __map_iterator_4502::new(__tree_02d0::begin(&raw mut (*this).__tree_))
    }
}

impl map_Capture_ptr_77e5 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_f1e4 {
        __map_iterator_f1e4::new(__tree_8b25::begin(&raw mut (*this).__tree_))
    }
}

impl map_Capture_ptr_8f80 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_f1e4 {
        __map_iterator_f1e4::new(__tree_d276::begin(&raw mut (*this).__tree_))
    }
}

impl map_String16_unique_ptr_Location {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_f1ee {
        __map_iterator_f1ee::new(__tree_0a02::begin(&raw mut (*this).__tree_))
    }
}

impl map_String16_BreakpointInfo {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_1bb1 {
        __map_iterator_1bb1::new(__tree_5132::begin(&raw mut (*this).__tree_))
    }
}

impl map_void_ptr_HeadAndTail {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_2b9f {
        __map_iterator_2b9f::new___tree_iterator_b17b(__tree_082f::begin(&raw mut (*this).__tree_))
    }
}

impl map_const_u8_ptr_15b2 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __map_const_iterator_ad15 {
        __map_const_iterator_ad15::new(__tree_f258::begin(&raw const (*this).__tree_))
    }
}

impl map_40e3 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __map_const_iterator_7f20 {
        __map_const_iterator_7f20::new(__tree_a9f2::begin(&raw const (*this).__tree_))
    }
}

impl map_ff67 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __map_const_iterator_b41e {
        __map_const_iterator_b41e::new(__tree_6a1b::begin(&raw const (*this).__tree_))
    }
}

impl map_7e33 {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __map_const_iterator_e014 {
        __map_const_iterator_e014::new(__tree_b5e7::begin_const(&raw const (*this).__tree_))
    }
}

impl map_i32_Segment {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __map_const_iterator_e44f {
        __map_const_iterator_e44f::new(__tree_44c8::begin(&raw const (*this).__tree_))
    }
}

impl map_i32_i32_less_i32_9142 {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __map_const_iterator_7d36 {
        __map_const_iterator_7d36::new___tree_const_iterator_5da7(__tree_6390::begin_const(&raw const (*this).__tree_))
    }
}

impl map_i32_CaseClause_ptr {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __map_const_iterator_ac2a {
        __map_const_iterator_ac2a::new(__tree_c114::begin(&raw const (*this).__tree_))
    }
}

impl map_i32_3f10 {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __map_const_iterator_937a {
        __map_const_iterator_937a::new(__tree_e626::begin_const(&raw const (*this).__tree_))
    }
}

impl map_i32_2cce {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __map_const_iterator_09a6 {
        __map_const_iterator_09a6::new___tree_const_iterator_58f6(__tree_e423::begin(&raw const (*this).__tree_))
    }
}

impl map_string_pair_usize_usize {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __map_const_iterator_5659 {
        __map_const_iterator_5659::new(__tree_d895::begin(&raw const (*this).__tree_))
    }
}

impl map_u32_string {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __map_const_iterator_9dff {
        __map_const_iterator_9dff::new(__tree_cf6a::begin(&raw const (*this).__tree_))
    }
}

impl map_u32_vector_UniqueArray_i8 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __map_const_iterator_3efa {
        __map_const_iterator_3efa::new(__tree_1744::begin(&raw const (*this).__tree_))
    }
}

impl map_u32_u32 {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __map_const_iterator_60b9 {
        __map_const_iterator_60b9::new(__tree_32b9::begin_const(&raw const (*this).__tree_))
    }
}

impl map_u32_2fd9 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __map_const_iterator_8281 {
        __map_const_iterator_8281::new___tree_const_iterator_3291(__tree_3bfc::begin(&raw const (*this).__tree_))
    }
}

impl CompilationPriorities {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __map_const_iterator_66d9 {
        __map_const_iterator_66d9::new(__tree_dc5d::begin(&raw const (*this).__tree_))
    }
}

impl map_usize_6abe {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __map_const_iterator_a240 {
        __map_const_iterator_a240::new(__tree_a9e4::begin(&raw const (*this).__tree_))
    }
}

impl map_usize_eb65 {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __map_const_iterator_078e {
        __map_const_iterator_078e::new___tree_const_iterator_7fff(__tree_ca2a::begin_const(&raw const (*this).__tree_))
    }
}

impl map_usize_83d6 {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __map_const_iterator_e184 {
        __map_const_iterator_e184::new___tree_const_iterator_0dae(__tree_9fc5::begin_const(&raw const (*this).__tree_))
    }
}

impl map_usize_WasmCode_ptr {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __map_const_iterator_9acb {
        __map_const_iterator_9acb::new___tree_const_iterator_dbcb(__tree_f2f9::begin_const(&raw const (*this).__tree_))
    }
}

impl map_8042 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __map_const_iterator_cb7d {
        __map_const_iterator_cb7d::new(__tree_766f::begin(&raw const (*this).__tree_))
    }
}

impl map_b801 {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __map_const_iterator_7a7e {
        __map_const_iterator_7a7e::new(__tree_22e9::begin_const(&raw const (*this).__tree_))
    }
}

impl map_Node_ptr_30b0 {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __map_const_iterator_ce21 {
        __map_const_iterator_ce21::new(__tree_d801::begin_const(&raw const (*this).__tree_))
    }
}

impl map_Node_ptr_529c {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __map_const_iterator_75f7 {
        __map_const_iterator_75f7::new___tree_const_iterator_90fb(__tree_b651::begin(&raw const (*this).__tree_))
    }
}

impl map_Node_ptr_06b6 {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __map_const_iterator_2c4c {
        __map_const_iterator_2c4c::new(__tree_52ea::begin_const(&raw const (*this).__tree_))
    }
}

impl map_Node_ptr_63ab {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __map_const_iterator_34de {
        __map_const_iterator_34de::new___tree_const_iterator_ec29(__tree_6b46::begin(&raw const (*this).__tree_))
    }
}

impl map_Node_ptr_33f9 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __map_const_iterator_f273 {
        __map_const_iterator_f273::new___tree_const_iterator_6db2(__tree_316b::begin(&raw const (*this).__tree_))
    }
}

impl map_Node_ptr_f90f {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __map_const_iterator_94d5 {
        __map_const_iterator_94d5::new___tree_const_iterator_eebf(__tree_1115::begin(&raw const (*this).__tree_))
    }
}

impl map_44a7 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __map_const_iterator_6ef8 {
        __map_const_iterator_6ef8::new___tree_const_iterator_e1c7(__tree_d122::begin(&raw const (*this).__tree_))
    }
}

impl map_Variable_1886 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __map_const_iterator_bd98 {
        __map_const_iterator_bd98::new___tree_const_iterator_127a(__tree_af6c::begin(&raw const (*this).__tree_))
    }
}

impl map_OpIndex_OpIndex {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __map_const_iterator_c5cf {
        __map_const_iterator_c5cf::new___tree_const_iterator_9e79(__tree_7e15::begin_const(&raw const (*this).__tree_))
    }
}

impl map_const_string_MeasureUnit_less {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_9f29 {
        __map_iterator_9f29::new(__tree_315e::end(&raw mut (*this).__tree_))
    }
}

impl map_40e3 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_1271 {
        __map_iterator_1271::new(__tree_a9f2::end(&raw mut (*this).__tree_))
    }
}

impl map_7e33 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_4512 {
        __map_iterator_4512::new(__tree_b5e7::end(&raw mut (*this).__tree_))
    }
}

impl map_void_ptr_ptr_u8_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_f981 {
        __map_iterator_f981::new(__tree_dd37::end(&raw mut (*this).__tree_))
    }
}

impl map_f64_u32_less_f64_d453 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_5295 {
        __map_iterator_5295::new(__tree_8929::end(&raw mut (*this).__tree_))
    }
}

impl map_i32_6c5d {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_e269 {
        __map_iterator_e269::new(__tree_1444::end(&raw mut (*this).__tree_))
    }
}

impl map_i32_Segment {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_cf98 {
        __map_iterator_cf98::new(__tree_44c8::end(&raw mut (*this).__tree_))
    }
}

impl map_i32_i32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_8192 {
        __map_iterator_8192::new___tree_iterator_730f(__tree_b4ae::end(&raw mut (*this).__tree_))
    }
}

impl map_i32_i32_less_i32_9142 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_8192 {
        __map_iterator_8192::new___tree_iterator_730f(__tree_6390::end(&raw mut (*this).__tree_))
    }
}

impl map_i32_unordered_set_i32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_dd60 {
        __map_iterator_dd60::new(__tree_d3a3::end(&raw mut (*this).__tree_))
    }
}

impl map_i32_JumpInfo {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_4b52 {
        __map_iterator_4b52::new(__tree_108d::end(&raw mut (*this).__tree_))
    }
}

impl map_i32_324c {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_5e1c {
        __map_iterator_5e1c::new(__tree_e23b::end(&raw mut (*this).__tree_))
    }
}

impl map_i32_7ec7 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_57e9 {
        __map_iterator_57e9::new(__tree_bd99::end(&raw mut (*this).__tree_))
    }
}

impl map_i32_916d {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_4b45 {
        __map_iterator_4b45::new(__tree_e43e::end(&raw mut (*this).__tree_))
    }
}

impl map_i32_3f10 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_aa83 {
        __map_iterator_aa83::new(__tree_e626::end(&raw mut (*this).__tree_))
    }
}

impl map_i32_2fe8 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_f038 {
        __map_iterator_f038::new(__tree_25a5::end(&raw mut (*this).__tree_))
    }
}

impl map_i32_ae10 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_0f06 {
        __map_iterator_0f06::new(__tree_9a19::end(&raw mut (*this).__tree_))
    }
}

impl map_i32_62c8 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_9c8f {
        __map_iterator_9c8f::new(__tree_1243::end(&raw mut (*this).__tree_))
    }
}

impl map_i32_5a35 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_6a1d {
        __map_iterator_6a1d::new(__tree_6ecd::end(&raw mut (*this).__tree_))
    }
}

impl map_i32_PerContextData {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_0e7c {
        __map_iterator_0e7c::new(__tree_a958::end(&raw mut (*this).__tree_))
    }
}

impl map_i32_V8InspectorSessionImpl_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_f789 {
        __map_iterator_f789::new(__tree_8a3e::end(&raw mut (*this).__tree_))
    }
}

impl map_isize_6e5c {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_9963 {
        __map_iterator_9963::new(__tree_495b::end(&raw mut (*this).__tree_))
    }
}

impl map_isize_9533 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_8b3f {
        __map_iterator_8b3f::new(__tree_d519::end(&raw mut (*this).__tree_))
    }
}

impl map_pair_i32_String16_f64 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_ecdc {
        __map_iterator_ecdc::new(__tree_51c6::end(&raw mut (*this).__tree_))
    }
}

impl map_pair_i32_String16_i32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_c6bf {
        __map_iterator_c6bf::new(__tree_7a55::end(&raw mut (*this).__tree_))
    }
}

impl map_pair_usize_usize_u32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_fc60 {
        __map_iterator_fc60::new(__tree_c9f0::end(&raw mut (*this).__tree_))
    }
}

impl map_310c {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_a97e {
        __map_iterator_a97e::new(__tree_41f9::end(&raw mut (*this).__tree_))
    }
}

impl map_string_string {
    #[inline]
    pub unsafe fn __Cr_end_b1892(this: *mut Self) -> __map_iterator_5ad6 {
        __map_iterator_5ad6::__Cr_new___tree_iterator_98de_32ba5(__tree_2d39::__Cr_end_a0edc(&raw mut (*this).__tree_))
    }
}

impl map_string_unique_ptr_Calendar {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_5e4a {
        __map_iterator_5e4a::new___tree_iterator_678a(__tree_abb5::end(&raw mut (*this).__tree_))
    }
}

impl map_string_41f4 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_13b8 {
        __map_iterator_13b8::new___tree_iterator_f541(__tree_394d::end(&raw mut (*this).__tree_))
    }
}

impl map_string_7210 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_ec0b {
        __map_iterator_ec0b::new___tree_iterator_7c45(__tree_b65c::end(&raw mut (*this).__tree_))
    }
}

impl map_string_usize {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_4b37 {
        __map_iterator_4b37::new(__tree_6eee::end(&raw mut (*this).__tree_))
    }
}

impl map_string_OrderedStats {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_ef54 {
        __map_iterator_ef54::new(__tree_6fc1::end(&raw mut (*this).__tree_))
    }
}

impl map_string_PhaseStats {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_c606 {
        __map_iterator_c606::new(__tree_d41f::end(&raw mut (*this).__tree_))
    }
}

impl map_u32_string {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_ddf6 {
        __map_iterator_ddf6::new(__tree_cf6a::end(&raw mut (*this).__tree_))
    }
}

impl map_u32_vector_UniqueArray_i8 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_0cae {
        __map_iterator_0cae::new(__tree_1744::end(&raw mut (*this).__tree_))
    }
}

impl map_u32_4b6c {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_c685 {
        __map_iterator_c685::new(__tree_4d58::end(&raw mut (*this).__tree_))
    }
}

impl map_u32_7b37 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __Cr___map_iterator_1e81_41e81 {
        __Cr___map_iterator_1e81_41e81::new(__tree_f63c::end(&raw mut (*this).__tree_))
    }
}

impl map_u32_07c7 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_6750 {
        __map_iterator_6750::new(__tree_f9f2::end(&raw mut (*this).__tree_))
    }
}

impl map_u32_NameMap {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_680d {
        __map_iterator_680d::new(__tree_c4d6::end(&raw mut (*this).__tree_))
    }
}

impl map_u32_WireBytesRef {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_122f {
        __map_iterator_122f::new(__tree_ffef::end(&raw mut (*this).__tree_))
    }
}

impl map_usize_unique_ptr_AllocationNode {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_f005 {
        __map_iterator_f005::new(__tree_3988::end(&raw mut (*this).__tree_))
    }
}

impl map_usize_unique_ptr_WasmCode {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_cdfd {
        __map_iterator_cdfd::new(__tree_4dd3::end(&raw mut (*this).__tree_))
    }
}

impl map_usize_u32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_d489 {
        __map_iterator_d489::new(__tree_0adf::end(&raw mut (*this).__tree_))
    }
}

impl map_usize_usize {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_5279 {
        __map_iterator_5279::new(__tree_e684::end(&raw mut (*this).__tree_))
    }
}

impl map_usize_RangeStack {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_10aa {
        __map_iterator_10aa::new(__tree_0e2a::end(&raw mut (*this).__tree_))
    }
}

impl map_usize_eb65 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_ea85 {
        __map_iterator_ea85::new(__tree_ca2a::end(&raw mut (*this).__tree_))
    }
}

impl map_usize_83d6 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_99a7 {
        __map_iterator_99a7::new(__tree_9fc5::end(&raw mut (*this).__tree_))
    }
}

impl map_usize_WasmCodePointer {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_61ad {
        __map_iterator_61ad::new(__tree_a883::end(&raw mut (*this).__tree_))
    }
}

impl map_usize_29e5 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_311d {
        __map_iterator_311d::new(__tree_733e::end(&raw mut (*this).__tree_))
    }
}

impl map_usize_1d63 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_8796 {
        __map_iterator_8796::new(__tree_7559::end(&raw mut (*this).__tree_))
    }
}

impl map_usize_4ac8 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_24ac {
        __map_iterator_24ac::new(__tree_dc92::end(&raw mut (*this).__tree_))
    }
}

impl map_usize_WasmCode_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_af26 {
        __map_iterator_af26::new(__tree_f2f9::end(&raw mut (*this).__tree_))
    }
}

impl map_Isolate_ptr_b792 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_d297 {
        __map_iterator_d297::new(__tree_c0e8::end(&raw mut (*this).__tree_))
    }
}

impl map_Vector_const_u32_40d0 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_3db5 {
        __map_iterator_3db5::new(__tree_48ae::end(&raw mut (*this).__tree_))
    }
}

impl map_Isolate_ptr_HeadAndTail {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_10de {
        __map_iterator_10de::new___tree_iterator_317c(__tree_c97f::end(&raw mut (*this).__tree_))
    }
}

impl map_Label_ptr_vector_i32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_9930 {
        __map_iterator_9930::new(__tree_72db::end(&raw mut (*this).__tree_))
    }
}

impl map_RootIndex_a9c6 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_d85a {
        __map_iterator_d85a::new(__tree_10dd::end(&raw mut (*this).__tree_))
    }
}

impl map_Tagged_Smi_u32_a618 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_d8a7 {
        __map_iterator_d8a7::new(__tree_4b89::end(&raw mut (*this).__tree_))
    }
}

impl map_Zone_ptr_usize {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_89b5 {
        __map_iterator_89b5::new(__tree_7884::end(&raw mut (*this).__tree_))
    }
}

impl map_ZoneObject_ptr_ba08 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_2743 {
        __map_iterator_2743::new(__tree_3773::end(&raw mut (*this).__tree_))
    }
}

impl map_MoveKey_Dummy_d057 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_3d6b {
        __map_iterator_3d6b::new___tree_iterator_e836(__tree_44a0::end(&raw mut (*this).__tree_))
    }
}

impl map_MoveKey_usize_5ca7 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_0680 {
        __map_iterator_0680::new___tree_iterator_2e03(__tree_6abb::end(&raw mut (*this).__tree_))
    }
}

impl map_Impl_ptr_e5d5 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_9546 {
        __map_iterator_9546::new(__tree_5517::end(&raw mut (*this).__tree_))
    }
}

impl map_Impl_ptr_Node_ptr_ImplComparator {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_f568 {
        __map_iterator_f568::new(__tree_4858::end(&raw mut (*this).__tree_))
    }
}

impl map_HeapObjectRef_8da3 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_6d94 {
        __map_iterator_6d94::new(__tree_c811::end(&raw mut (*this).__tree_))
    }
}

impl map_HeapObjectRef_9a85 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_7cb0 {
        __map_iterator_7cb0::new(__tree_533d::end(&raw mut (*this).__tree_))
    }
}

impl map_df5e {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_0164 {
        __map_iterator_0164::new(__tree_7bd4::end(&raw mut (*this).__tree_))
    }
}

impl map_8042 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_6b02 {
        __map_iterator_6b02::new(__tree_766f::end(&raw mut (*this).__tree_))
    }
}

impl map_b801 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_4a0f {
        __map_iterator_4a0f::new(__tree_22e9::end(&raw mut (*this).__tree_))
    }
}

impl map_MapRef_3bac {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_57c2 {
        __map_iterator_57c2::new(__tree_60ba::end(&raw mut (*this).__tree_))
    }
}

impl map_Node_ptr_653b {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_e050 {
        __map_iterator_e050::new(__tree_60fd::end(&raw mut (*this).__tree_))
    }
}

impl map_RpoNumber_b94b {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_8809 {
        __map_iterator_8809::new(__tree_e066::end(&raw mut (*this).__tree_))
    }
}

impl map_RpoNumber_a069 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_13f5 {
        __map_iterator_13f5::new(__tree_dd27::end(&raw mut (*this).__tree_))
    }
}

impl map_0822 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_148e {
        __map_iterator_148e::new___tree_iterator_d060(__tree_b74c::end(&raw mut (*this).__tree_))
    }
}

impl map_2ef9 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_cb06 {
        __map_iterator_cb06::new___tree_iterator_1ac4(__tree_dd07::end(&raw mut (*this).__tree_))
    }
}

impl map_44a7 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_d293 {
        __map_iterator_d293::new___tree_iterator_6c58(__tree_d122::end(&raw mut (*this).__tree_))
    }
}

impl map_d304 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_4b0a {
        __map_iterator_4b0a::new(__tree_ad24::end(&raw mut (*this).__tree_))
    }
}

impl map_OpIndex_5337 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_1c6c {
        __map_iterator_1c6c::new(__tree_e08b::end(&raw mut (*this).__tree_))
    }
}

impl map_OpIndex_OpIndex {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_ccad {
        __map_iterator_ccad::new___tree_iterator_3734(__tree_7e15::end(&raw mut (*this).__tree_))
    }
}

impl map_f593 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_79a2 {
        __map_iterator_79a2::new(__tree_b11a::end(&raw mut (*this).__tree_))
    }
}

impl map_ValueNode_ptr_6f3b {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_ca39 {
        __map_iterator_ca39::new(__tree_adf9::end(&raw mut (*this).__tree_))
    }
}

impl map_ValueNode_ptr_NodeUse {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_4502 {
        __map_iterator_4502::new(__tree_02d0::end(&raw mut (*this).__tree_))
    }
}

impl map_ValueNode_ptr_2be6 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_d93b {
        __map_iterator_d93b::new(__tree_e27c::end(&raw mut (*this).__tree_))
    }
}

impl map_Capture_ptr_77e5 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_f1e4 {
        __map_iterator_f1e4::new(__tree_8b25::end(&raw mut (*this).__tree_))
    }
}

impl map_Capture_ptr_3de9 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_f1e4 {
        __map_iterator_f1e4::new(__tree_5bbe::end(&raw mut (*this).__tree_))
    }
}

impl map_Capture_ptr_8f80 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_f1e4 {
        __map_iterator_f1e4::new(__tree_d276::end(&raw mut (*this).__tree_))
    }
}

impl map_Capture_ptr_2ae9 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_f1e4 {
        __map_iterator_f1e4::new(__tree_bbbf::end(&raw mut (*this).__tree_))
    }
}

impl map_Key_20a9 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_c526 {
        __map_iterator_c526::new(__tree_697a::end(&raw mut (*this).__tree_))
    }
}

impl map_String16_0b86 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_183c {
        __map_iterator_183c::new(__tree_9bbe::end(&raw mut (*this).__tree_))
    }
}

impl map_String16_unique_ptr_Location {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_f1ee {
        __map_iterator_f1ee::new(__tree_0a02::end(&raw mut (*this).__tree_))
    }
}

impl map_String16_BreakpointInfo {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_1bb1 {
        __map_iterator_1bb1::new(__tree_5132::end(&raw mut (*this).__tree_))
    }
}

impl map_void_ptr_HeadAndTail {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_2b9f {
        __map_iterator_2b9f::new___tree_iterator_b17b(__tree_082f::end(&raw mut (*this).__tree_))
    }
}

impl map_40e3 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __map_const_iterator_7f20 {
        __map_const_iterator_7f20::new(__tree_a9f2::end_const(&raw const (*this).__tree_))
    }
}

impl map_ff67 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __map_const_iterator_b41e {
        __map_const_iterator_b41e::new(__tree_6a1b::end(&raw const (*this).__tree_))
    }
}

impl map_7e33 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __map_const_iterator_e014 {
        __map_const_iterator_e014::new(__tree_b5e7::end_const(&raw const (*this).__tree_))
    }
}

impl map_i32_Segment {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __map_const_iterator_e44f {
        __map_const_iterator_e44f::new(__tree_44c8::end_const(&raw const (*this).__tree_))
    }
}

impl map_i32_i32_less_i32_9142 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __map_const_iterator_7d36 {
        __map_const_iterator_7d36::new___tree_const_iterator_5da7(__tree_6390::end_const(&raw const (*this).__tree_))
    }
}

impl map_i32_CaseClause_ptr {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __map_const_iterator_ac2a {
        __map_const_iterator_ac2a::new(__tree_c114::end(&raw const (*this).__tree_))
    }
}

impl map_i32_Handle_Script {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __map_const_iterator_fd8a {
        __map_const_iterator_fd8a::new(__tree_42da::end(&raw const (*this).__tree_))
    }
}

impl map_i32_3f10 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __map_const_iterator_937a {
        __map_const_iterator_937a::new(__tree_e626::end_const(&raw const (*this).__tree_))
    }
}

impl map_i32_2cce {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __map_const_iterator_09a6 {
        __map_const_iterator_09a6::new___tree_const_iterator_58f6(__tree_e423::end_const(&raw const (*this).__tree_))
    }
}

impl map_isize_6e5c {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __map_const_iterator_407a {
        __map_const_iterator_407a::new(__tree_495b::end_const(&raw const (*this).__tree_))
    }
}

impl map_pair_isize_isize_i32 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __map_const_iterator_8184 {
        __map_const_iterator_8184::new(__tree_3d9c::end_const(&raw const (*this).__tree_))
    }
}

impl map_pair_usize_usize_bool {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __map_const_iterator_2991 {
        __map_const_iterator_2991::new(__tree_4a9c::end(&raw const (*this).__tree_))
    }
}

impl map_b2f2 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __map_const_iterator_ed8c {
        __map_const_iterator_ed8c::new(__tree_bccf::end_const(&raw const (*this).__tree_))
    }
}

impl map_f200 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __map_const_iterator_4167 {
        __map_const_iterator_4167::new(__tree_23e5::end_const(&raw const (*this).__tree_))
    }
}

impl map_string_pair_usize_usize {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __map_const_iterator_5659 {
        __map_const_iterator_5659::new(__tree_d895::end(&raw const (*this).__tree_))
    }
}

impl map_acea {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __map_const_iterator_6682 {
        __map_const_iterator_6682::new(__tree_2817::end(&raw const (*this).__tree_))
    }
}

impl map_u8_u8 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __map_const_iterator_3a5f {
        __map_const_iterator_3a5f::new(__tree_cc9d::end(&raw const (*this).__tree_))
    }
}

impl map_u32_string {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __map_const_iterator_9dff {
        __map_const_iterator_9dff::new(__tree_cf6a::end_const(&raw const (*this).__tree_))
    }
}

impl map_u32_vector_pair_u32_u8 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __map_const_iterator_36ab {
        __map_const_iterator_36ab::new(__tree_6128::end(&raw const (*this).__tree_))
    }
}

impl map_u32_8547 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __map_const_iterator_a406 {
        __map_const_iterator_a406::new(__tree_d40f::end(&raw const (*this).__tree_))
    }
}

impl map_u32_vector_UniqueArray_i8 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __map_const_iterator_3efa {
        __map_const_iterator_3efa::new(__tree_1744::end_const(&raw const (*this).__tree_))
    }
}

impl map_u32_2fd9 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __map_const_iterator_8281 {
        __map_const_iterator_8281::new___tree_const_iterator_3291(__tree_3bfc::end_const(&raw const (*this).__tree_))
    }
}

impl CompilationPriorities {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __map_const_iterator_66d9 {
        __map_const_iterator_66d9::new(__tree_dc5d::end(&raw const (*this).__tree_))
    }
}

impl map_usize_usize {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __map_const_iterator_5da6 {
        __map_const_iterator_5da6::new___tree_const_iterator_85c9(__tree_e684::end_const(&raw const (*this).__tree_))
    }
}

impl map_usize_eb65 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __map_const_iterator_078e {
        __map_const_iterator_078e::new___tree_const_iterator_7fff(__tree_ca2a::end_const(&raw const (*this).__tree_))
    }
}

impl map_usize_83d6 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __map_const_iterator_e184 {
        __map_const_iterator_e184::new___tree_const_iterator_0dae(__tree_9fc5::end_const(&raw const (*this).__tree_))
    }
}

impl map_8042 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __map_const_iterator_cb7d {
        __map_const_iterator_cb7d::new(__tree_766f::end_const(&raw const (*this).__tree_))
    }
}

impl map_b801 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __map_const_iterator_7a7e {
        __map_const_iterator_7a7e::new(__tree_22e9::end_const(&raw const (*this).__tree_))
    }
}

impl map_Node_ptr_30b0 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __map_const_iterator_ce21 {
        __map_const_iterator_ce21::new(__tree_d801::end(&raw const (*this).__tree_))
    }
}

impl map_Node_ptr_529c {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __map_const_iterator_75f7 {
        __map_const_iterator_75f7::new___tree_const_iterator_90fb(__tree_b651::end_const(&raw const (*this).__tree_))
    }
}

impl map_Node_ptr_06b6 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __map_const_iterator_2c4c {
        __map_const_iterator_2c4c::new(__tree_52ea::end(&raw const (*this).__tree_))
    }
}

impl map_Node_ptr_63ab {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __map_const_iterator_34de {
        __map_const_iterator_34de::new___tree_const_iterator_ec29(__tree_6b46::end_const(&raw const (*this).__tree_))
    }
}

impl map_Node_ptr_33f9 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __map_const_iterator_f273 {
        __map_const_iterator_f273::new___tree_const_iterator_6db2(__tree_316b::end(&raw const (*this).__tree_))
    }
}

impl map_Node_ptr_f90f {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __map_const_iterator_94d5 {
        __map_const_iterator_94d5::new___tree_const_iterator_eebf(__tree_1115::end_const(&raw const (*this).__tree_))
    }
}

impl map_44a7 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __map_const_iterator_6ef8 {
        __map_const_iterator_6ef8::new___tree_const_iterator_e1c7(__tree_d122::end_const(&raw const (*this).__tree_))
    }
}

impl map_Variable_1886 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __map_const_iterator_bd98 {
        __map_const_iterator_bd98::new___tree_const_iterator_127a(__tree_af6c::end_const(&raw const (*this).__tree_))
    }
}

impl map_OpIndex_OpIndex {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __map_const_iterator_c5cf {
        __map_const_iterator_c5cf::new___tree_const_iterator_9e79(__tree_7e15::end_const(&raw const (*this).__tree_))
    }
}

impl map_usize_eb65 {
    #[inline]
    pub unsafe fn rbegin(this: *mut Self) -> reverse_iterator_2772 { reverse_iterator_2772::new(Self::end(this)) }
}

impl map_i32_CaseClause_ptr {
    #[inline]
    pub unsafe fn rbegin(this: *const Self) -> reverse_iterator_bbe3 { reverse_iterator_bbe3::new(Self::end(this)) }
}

impl map_ff67 {
    #[inline]
    pub unsafe fn cbegin(this: *const Self) -> __map_const_iterator_b41e { Self::begin(this) }
}

impl map_string_pair_usize_usize {
    #[inline]
    pub unsafe fn cbegin(this: *const Self) -> __map_const_iterator_5659 { Self::begin(this) }
}

impl map_ff67 {
    #[inline]
    pub unsafe fn cend(this: *const Self) -> __map_const_iterator_b41e { Self::end(this) }
}

impl map_string_pair_usize_usize {
    #[inline]
    pub unsafe fn cend(this: *const Self) -> __map_const_iterator_5659 { Self::end(this) }
}

impl map_void_ptr_ptr_u8_ptr {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __tree_dd37::size(&raw const (*this).__tree_) == 0 }
}

impl map_i32_Segment {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __tree_44c8::size(&raw const (*this).__tree_) == 0 }
}

impl map_i32_JumpInfo {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __tree_108d::size(&raw const (*this).__tree_) == 0 }
}

impl map_i32_916d {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __tree_e43e::size(&raw const (*this).__tree_) == 0 }
}

impl map_i32_V8InspectorSessionImpl_ptr {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __tree_8a3e::size(&raw const (*this).__tree_) == 0 }
}

impl map_isize_6e5c {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __tree_495b::size(&raw const (*this).__tree_) == 0 }
}

impl map_pair_usize_usize_u32 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __tree_c9f0::size(&raw const (*this).__tree_) == 0 }
}

impl map_310c {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __tree_41f9::size(&raw const (*this).__tree_) == 0 }
}

impl map_u32_vector_pair_u32_u8 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __tree_6128::size(&raw const (*this).__tree_) == 0 }
}

impl map_u32_u32 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __tree_32b9::size(&raw const (*this).__tree_) == 0 }
}

impl map_usize_6abe {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __tree_a9e4::size(&raw const (*this).__tree_) == 0 }
}

impl map_usize_unique_ptr_AllocationNode {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __tree_3988::size(&raw const (*this).__tree_) == 0 }
}

impl map_usize_eb65 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __tree_ca2a::size(&raw const (*this).__tree_) == 0 }
}

impl map_usize_83d6 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __tree_9fc5::size(&raw const (*this).__tree_) == 0 }
}

impl map_usize_WasmCode_ptr {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __tree_f2f9::size(&raw const (*this).__tree_) == 0 }
}

impl map_Vector_const_u32_40d0 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __tree_48ae::size(&raw const (*this).__tree_) == 0 }
}

impl map_MoveKey_Dummy_d057 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __tree_44a0::size(&raw const (*this).__tree_) == 0 }
}

impl map_MoveKey_usize_5ca7 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __tree_6abb::size(&raw const (*this).__tree_) == 0 }
}

impl map_b801 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __tree_22e9::size(&raw const (*this).__tree_) == 0 }
}

impl map_RpoNumber_b94b {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __tree_e066::size(&raw const (*this).__tree_) == 0 }
}

impl map_RpoNumber_a069 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __tree_dd27::size(&raw const (*this).__tree_) == 0 }
}

impl map_OpIndex_OpIndex {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __tree_7e15::size(&raw const (*this).__tree_) == 0 }
}

impl map_ValueNode_ptr_NodeUse {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __tree_02d0::size(&raw const (*this).__tree_) == 0 }
}

impl map_String16_unique_ptr_Location {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __tree_0a02::size(&raw const (*this).__tree_) == 0 }
}

impl map_40e3 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_a9f2::size(&raw const (*this).__tree_) }
}

impl map_ff67 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_6a1b::size(&raw const (*this).__tree_) }
}

impl map_7e33 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_b5e7::size(&raw const (*this).__tree_) }
}

impl map_i32_i32_less_i32_9142 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_6390::size(&raw const (*this).__tree_) }
}

impl map_i32_CaseClause_ptr {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_c114::size(&raw const (*this).__tree_) }
}

impl map_i32_V8InspectorSessionImpl_ptr {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_8a3e::size(&raw const (*this).__tree_) }
}

impl map_pair_usize_usize_u32 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_c9f0::size(&raw const (*this).__tree_) }
}

impl map_string_pair_usize_usize {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_d895::size(&raw const (*this).__tree_) }
}

impl map_string_unique_ptr_Calendar {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_abb5::size(&raw const (*this).__tree_) }
}

impl map_string_41f4 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_394d::size(&raw const (*this).__tree_) }
}

impl map_string_7210 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_b65c::size(&raw const (*this).__tree_) }
}

impl map_string_usize {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_6eee::size(&raw const (*this).__tree_) }
}

impl map_string_OrderedStats {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_6fc1::size(&raw const (*this).__tree_) }
}

impl map_string_PhaseStats {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_d41f::size(&raw const (*this).__tree_) }
}

impl map_u32_string {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_cf6a::size(&raw const (*this).__tree_) }
}

impl map_u32_vector_pair_u32_u8 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_6128::size(&raw const (*this).__tree_) }
}

impl map_u32_8547 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_d40f::size(&raw const (*this).__tree_) }
}

impl map_u32_vector_UniqueArray_i8 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_1744::size(&raw const (*this).__tree_) }
}

impl map_u32_4b6c {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_4d58::size(&raw const (*this).__tree_) }
}

impl map_u32_NameMap {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_c4d6::size(&raw const (*this).__tree_) }
}

impl CompilationPriorities {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_dc5d::size(&raw const (*this).__tree_) }
}

impl map_u32_WireBytesRef {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_ffef::size(&raw const (*this).__tree_) }
}

impl map_usize_unique_ptr_WasmCode {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_4dd3::size(&raw const (*this).__tree_) }
}

impl map_usize_RangeStack {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_0e2a::size(&raw const (*this).__tree_) }
}

impl map_usize_WasmCode_ptr {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_f2f9::size(&raw const (*this).__tree_) }
}

impl map_Vector_const_u32_40d0 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_48ae::size(&raw const (*this).__tree_) }
}

impl map_MoveKey_usize_5ca7 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_6abb::size(&raw const (*this).__tree_) }
}

impl map_BasicBlock_ptr_1fcb {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_a94c::size(&raw const (*this).__tree_) }
}

impl map_Node_ptr_30b0 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_d801::size(&raw const (*this).__tree_) }
}

impl map_Node_ptr_06b6 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_52ea::size(&raw const (*this).__tree_) }
}

impl map_OpIndex_OpIndex {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_7e15::size(&raw const (*this).__tree_) }
}

impl map_ValueNode_ptr_NodeUse {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_02d0::size(&raw const (*this).__tree_) }
}

impl map_usize_eb65 {
    #[inline]
    pub unsafe fn get_allocator(this: *const Self) -> ThreadIsolation_StlAllocator_pair_const_usize_JitAllocation {
        __tree_ca2a::__alloc(&raw const (*this).__tree_)
    }
}

impl map_const_u8_ptr_15b2 {
    #[inline]
    pub unsafe fn emplace_u8_ptr_PageMemoryRegion_ptr_ref(
        this: *mut Self,
        __args: *mut *mut u8,
        __args_2: *mut *mut PageMemoryRegion,
    ) -> pair_ee4d {
        pair_ee4d::new_f58f(__tree_f258::__emplace_unique_u8_ptr_PageMemoryRegion_ptr_ref(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }
}

impl map_40e3 {
    #[inline]
    pub unsafe fn emplace_7e26(
        this: *mut Self,
        __args: *const *const AstRawString,
        __args_2: *mut *const SourceTextModuleDescriptor_Entry,
    ) -> pair_af7f {
        pair_af7f::new_3803(__tree_a9f2::__emplace_unique_989c(&raw mut (*this).__tree_, __args, __args_2))
    }
}

impl map_7e33 {
    #[inline]
    pub unsafe fn emplace_3dd1(
        this: *mut Self,
        __args: *mut *const AstRawString,
        __args_2: *mut *mut SourceTextModuleDescriptor_Entry,
    ) -> pair_8664 {
        pair_8664::new_cd5a(__tree_b5e7::__emplace_unique_248c(&raw mut (*this).__tree_, __args, __args_2))
    }
}

impl map_void_ptr_ptr_u8_ptr {
    #[inline]
    pub unsafe fn emplace_void_ptr_ptr_ref_mutrtcvoid(
        this: *mut Self,
        __args: *mut *mut *const rt::c_void,
        __args_2: *mut *mut rt::c_void,
    ) -> pair_36ac {
        pair_36ac::new_95c5(__tree_dd37::__emplace_unique_void_ptr_ptr_ref_mutrtcvoid(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }
}

impl map_i32_6c5d {
    #[inline]
    pub unsafe fn emplace_i32_ref_OsrScopeState_ref(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *const MaglevGraphBuilder_OsrPrewalk_OsrScopeState,
    ) -> pair_7043 {
        pair_7043::new_83c2(__tree_1444::__emplace_unique_i32_ref_OsrScopeState_ref(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }
}

impl map_i32_i32_less_i32_9142 {
    #[inline]
    pub unsafe fn __Cr_emplace_i32_ref_i32_ref_i32_ref_i32_ref_1185_94913(
        this: *mut Self,
        __args: *const i32,
        __args_2: *mut i32,
    ) -> pair_b5d2 {
        pair_b5d2::new_d301(__tree_6390::__Cr___emplace_unique_i32_ref_i32_ref_i32_ref_i32_ref_1076_ad648(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn __Cr_emplace_i32_ref_i32_ref_i32_ref_i32_ref_1185_05874(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *mut i32,
    ) -> pair_b5d2 {
        pair_b5d2::new_d301(__tree_6390::__Cr___emplace_unique_i32_ref_i32_ref_i32_ref_i32_ref_1076_e8b49(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn emplace_i32_i32_ref(this: *mut Self, __args: *mut i32, __args_2: *mut i32) -> pair_b5d2 {
        pair_b5d2::new_d301(__tree_6390::__emplace_unique_i32_i32_ref(&raw mut (*this).__tree_, __args, __args_2))
    }

    #[inline]
    pub unsafe fn emplace_i32_i32(this: *mut Self, __args: *mut i32, __args_2: *mut i32) -> pair_b5d2 {
        pair_b5d2::new_d301(__tree_6390::__emplace_unique_i32_i32(&raw mut (*this).__tree_, __args, __args_2))
    }

    #[inline]
    pub unsafe fn emplace_u32_ref_i32(this: *mut Self, __args: *mut u32, __args_2: *mut i32) -> pair_b5d2 {
        pair_b5d2::new_d301(__tree_6390::__emplace_unique_u32_ref_i32(&raw mut (*this).__tree_, __args, __args_2))
    }
}

impl map_i32_2cce {
    #[inline]
    pub unsafe fn emplace_i32_ref_51c8(
        this: *mut Self,
        __args: *const i32,
        __args_2: *const PersistentMap_Node_ptr_FieldOrElementValue,
    ) -> pair_82a9 {
        pair_82a9::new_f2ab(__tree_e423::__emplace_unique_i32_ref_395c(&raw mut (*this).__tree_, __args, __args_2))
    }

    #[inline]
    pub unsafe fn emplace_i32_ref_7dbf(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *mut PersistentMap_Node_ptr_FieldOrElementValue,
    ) -> pair_82a9 {
        pair_82a9::new_f2ab(__tree_e423::__emplace_unique_i32_ref_28a3(&raw mut (*this).__tree_, __args, __args_2))
    }
}

impl map_i32_ae10 {
    #[inline]
    pub unsafe fn emplace_i32_ref_Int32Constant_ptr_ref(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *mut *mut Int32Constant,
    ) -> pair_569a {
        pair_569a::new_5d73(__tree_9a19::__emplace_unique_i32_ref_Int32Constant_ptr_ref(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }
}

impl map_i32_62c8 {
    #[inline]
    pub unsafe fn emplace_i32_ref_SmiConstant_ptr_ref(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *mut *mut SmiConstant,
    ) -> pair_ffa6 {
        pair_ffa6::new_8f71(__tree_1243::__emplace_unique_i32_ref_SmiConstant_ptr_ref(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }
}

impl map_i32_5a35 {
    #[inline]
    pub unsafe fn emplace_i32_ref_24b2(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *mut *mut TaggedIndexConstant,
    ) -> pair_b27f {
        pair_b27f::new_dbf4(__tree_6ecd::__emplace_unique_i32_ref_0e90(&raw mut (*this).__tree_, __args, __args_2))
    }
}

impl map_isize_6e5c {
    #[inline]
    pub unsafe fn emplace_isize_ref_73b4(
        this: *mut Self,
        __args: *mut isize,
        __args_2: *mut *mut InjectedScript_ProtocolPromiseHandler,
    ) -> pair_d1c9 {
        pair_d1c9::new_3f1e(__tree_495b::__emplace_unique_isize_ref_cacc(&raw mut (*this).__tree_, __args, __args_2))
    }
}

impl map_isize_9533 {
    #[inline]
    pub unsafe fn emplace_isize_ref_IntPtrConstant_ptr_ref(
        this: *mut Self,
        __args: *mut isize,
        __args_2: *mut *mut IntPtrConstant,
    ) -> pair_e197 {
        pair_e197::new_79d0(__tree_d519::__emplace_unique_isize_ref_IntPtrConstant_ptr_ref(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }
}

impl map_b2f2 {
    #[inline]
    pub unsafe fn emplace_fe7e(
        this: *mut Self,
        __args: *const pair_Node_ptr_usize,
        __args_2: *const BranchCondition,
    ) -> pair_06ce {
        pair_06ce::new_4c79(__tree_bccf::__emplace_unique_ca87(&raw mut (*this).__tree_, __args, __args_2))
    }

    #[inline]
    pub unsafe fn emplace_970b(
        this: *mut Self,
        __args: *mut pair_Node_ptr_usize,
        __args_2: *mut BranchCondition,
    ) -> pair_06ce {
        pair_06ce::new_4c79(__tree_bccf::__emplace_unique_9183(&raw mut (*this).__tree_, __args, __args_2))
    }
}

impl map_f200 {
    #[inline]
    pub unsafe fn emplace_2a10(
        this: *mut Self,
        __args: *const pair_Node_ptr_usize,
        __args_2: *const NodeWithType,
    ) -> pair_12de {
        pair_12de::new_595c(__tree_23e5::__emplace_unique_3e91(&raw mut (*this).__tree_, __args, __args_2))
    }

    #[inline]
    pub unsafe fn emplace_65c2(
        this: *mut Self,
        __args: *mut pair_Node_ptr_usize,
        __args_2: *mut NodeWithType,
    ) -> pair_12de {
        pair_12de::new_595c(__tree_23e5::__emplace_unique_4697(&raw mut (*this).__tree_, __args, __args_2))
    }
}

impl map_u8_u8 {
    #[inline]
    pub unsafe fn emplace_u8_ref_i32(this: *mut Self, __args: *mut u8, __args_2: *mut i32) -> pair_f75d {
        pair_f75d::new_0dfc(__tree_cc9d::__emplace_unique_u8_ref_i32(&raw mut (*this).__tree_, __args, __args_2))
    }
}

impl map_u32_bool_962b {
    #[inline]
    pub unsafe fn emplace_u32_ref_bool_ref(this: *mut Self, __args: *mut u32, __args_2: *mut bool) -> pair_b314 {
        pair_b314::new_0d25(__tree_a684::__emplace_unique_u32_ref_bool_ref(&raw mut (*this).__tree_, __args, __args_2))
    }
}

impl map_u32_u32 {
    #[inline]
    pub unsafe fn emplace_u32_ref_u32(this: *mut Self, __args: *mut u32, __args_2: *mut u32) -> pair_d27b {
        pair_d27b::new_82c4(__tree_32b9::__emplace_unique_u32_ref_u32(&raw mut (*this).__tree_, __args, __args_2))
    }
}

impl map_u32_4b6c {
    #[inline]
    pub unsafe fn emplace_u32_ref_cdf0(
        this: *mut Self,
        __args: *mut u32,
        __args_2: *mut Vector_InliningTree_ptr,
    ) -> pair_d44d {
        pair_d44d::new_2ca2(__tree_4d58::__emplace_unique_u32_ref_8a1a(&raw mut (*this).__tree_, __args, __args_2))
    }
}

impl map_u32_2fd9 {
    #[inline]
    pub unsafe fn emplace_u32_ref_d064(
        this: *mut Self,
        __args: *const u32,
        __args_2: *const PersistentMap_Node_ptr_FieldInfo,
    ) -> pair_f221 {
        pair_f221::new_b077(__tree_3bfc::__emplace_unique_u32_ref_845d(&raw mut (*this).__tree_, __args, __args_2))
    }

    #[inline]
    pub unsafe fn emplace_u32_ref_4518(
        this: *mut Self,
        __args: *mut u32,
        __args_2: *mut PersistentMap_Node_ptr_FieldInfo,
    ) -> pair_f221 {
        pair_f221::new_b077(__tree_3bfc::__emplace_unique_u32_ref_2b5d(&raw mut (*this).__tree_, __args, __args_2))
    }
}

impl map_u32_07c7 {
    #[inline]
    pub unsafe fn emplace_u32_ref_Uint32Constant_ptr_ref(
        this: *mut Self,
        __args: *mut u32,
        __args_2: *mut *mut Uint32Constant,
    ) -> pair_bc55 {
        pair_bc55::new_16f5(__tree_f9f2::__emplace_unique_u32_ref_Uint32Constant_ptr_ref(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }
}

impl map_u32_MovableLabel_763d {
    #[inline]
    pub unsafe fn emplace_u32_ref_Zone_ptr_ref(
        this: *mut Self,
        __args: *mut u32,
        __args_2: *mut *mut Zone,
    ) -> pair_f590 {
        pair_f590::new_8743(__tree_4e81::__emplace_unique_u32_ref_Zone_ptr_ref(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }
}

impl CompilationPriorities {
    #[inline]
    pub unsafe fn emplace_u32_ref_CompilationPriority(
        this: *mut Self,
        __args: *mut u32,
        __args_2: *mut CompilationPriority,
    ) -> pair_7e60 {
        pair_7e60::new_025d(__tree_dc5d::__emplace_unique_u32_ref_CompilationPriority(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }
}

impl map_usize_unique_ptr_AllocationNode {
    #[inline]
    pub unsafe fn emplace_usize_ref_e9fa(
        this: *mut Self,
        __args: *mut usize,
        __args_2: *mut unique_ptr_AllocationNode,
    ) -> pair_8881 {
        pair_8881::new_d474(__tree_3988::__emplace_unique_usize_ref_72c2(&raw mut (*this).__tree_, __args, __args_2))
    }
}

impl map_usize_usize {
    #[inline]
    pub unsafe fn emplace_usize_ref_usize_ref(
        this: *mut Self,
        __args: *mut usize,
        __args_2: *mut usize,
    ) -> __Cr_pair_5efe_85efe {
        __Cr_pair_5efe_85efe::new_38f1(__tree_e684::__emplace_unique_usize_ref_usize_ref(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }
}

impl map_usize_eb65 {
    #[inline]
    pub unsafe fn emplace_usize_ref_JitAllocation(
        this: *mut Self,
        __args: *mut usize,
        __args_2: *mut ThreadIsolation_JitAllocation,
    ) -> pair_a1bc {
        pair_a1bc::new_dae9(__tree_ca2a::__emplace_unique_usize_ref_JitAllocation(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }
}

impl map_usize_83d6 {
    #[inline]
    pub unsafe fn emplace_usize_ref_JitPage_ptr_ref(
        this: *mut Self,
        __args: *mut usize,
        __args_2: *mut *mut ThreadIsolation_JitPage,
    ) -> pair_84d4 {
        pair_84d4::new_4172(__tree_9fc5::__emplace_unique_usize_ref_JitPage_ptr_ref(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn emplace_usize_JitPage_ptr_ref(
        this: *mut Self,
        __args: *mut usize,
        __args_2: *mut *mut ThreadIsolation_JitPage,
    ) -> pair_84d4 {
        pair_84d4::new_4172(__tree_9fc5::__emplace_unique_usize_JitPage_ptr_ref(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }
}

impl map_usize_29e5 {
    #[inline]
    pub unsafe fn emplace_usize_ref_2912(
        this: *mut Self,
        __args: *mut usize,
        __args_2: *mut *mut Float64Constant,
    ) -> pair_1372 {
        pair_1372::new_26fb(__tree_733e::__emplace_unique_usize_ref_7a63(&raw mut (*this).__tree_, __args, __args_2))
    }
}

impl map_usize_1d63 {
    #[inline]
    pub unsafe fn emplace_usize_ref_HeapConstant_ptr_ref(
        this: *mut Self,
        __args: *mut usize,
        __args_2: *mut *mut HeapConstant,
    ) -> pair_8f96 {
        pair_8f96::new_49a6(__tree_7559::__emplace_unique_usize_ref_HeapConstant_ptr_ref(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }
}

impl map_usize_4ac8 {
    #[inline]
    pub unsafe fn emplace_usize_ref_dd72(
        this: *mut Self,
        __args: *mut usize,
        __args_2: *mut *mut HoleyFloat64Constant,
    ) -> pair_e157 {
        pair_e157::new_e1f7(__tree_dc92::__emplace_unique_usize_ref_08e5(&raw mut (*this).__tree_, __args, __args_2))
    }
}

impl map_Vector_const_u32_40d0 {
    #[inline]
    pub unsafe fn emplace_Vector_u32_Tree_ptr_ref(
        this: *mut Self,
        __args: *mut Vector_u32,
        __args_2: *mut *mut Tree,
    ) -> pair_dea0 {
        pair_dea0::new_ecd0(__tree_48ae::__emplace_unique_Vector_u32_Tree_ptr_ref(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn emplace_Vector_u32_Tree_ptr(
        this: *mut Self,
        __args: *mut Vector_u32,
        __args_2: *mut *mut Tree,
    ) -> pair_dea0 {
        pair_dea0::new_ecd0(__tree_48ae::__emplace_unique_Vector_u32_Tree_ptr(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }
}

impl map_RootIndex_a9c6 {
    #[inline]
    pub unsafe fn emplace_RootIndex_ref_73d7(
        this: *mut Self,
        __args: *mut RootIndex,
        __args_2: *mut *mut RootConstant,
    ) -> pair_0e50 {
        pair_0e50::new_0612(__tree_10dd::__emplace_unique_RootIndex_ref_39aa(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }
}

impl map_Tagged_Smi_u32_a618 {
    #[inline]
    pub unsafe fn emplace_Tagged_Smi_ref_u32(
        this: *mut Self,
        __args: *mut Tagged_Smi,
        __args_2: *mut u32,
    ) -> pair_d632 {
        pair_d632::new_553d(__tree_4b89::__emplace_unique_Tagged_Smi_ref_u32(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }
}

impl map_ZoneObject_ptr_ba08 {
    #[inline]
    pub unsafe fn emplace_051f(
        this: *mut Self,
        __args: *mut *mut BinaryOperation,
        __args_2: *mut *mut BinaryOperationSourceRanges,
    ) -> pair_5e38 {
        pair_5e38::new_da07(__tree_3773::__emplace_unique_5bf6(&raw mut (*this).__tree_, __args, __args_2))
    }

    #[inline]
    pub unsafe fn emplace_Block_ptr_ref_6f61(
        this: *mut Self,
        __args: *mut *mut Block,
        __args_2: *mut *mut BlockSourceRanges,
    ) -> pair_5e38 {
        pair_5e38::new_da07(__tree_3773::__emplace_unique_Block_ptr_ref_0d04(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn emplace_0bbe(
        this: *mut Self,
        __args: *mut *mut CaseClause,
        __args_2: *mut *mut CaseClauseSourceRanges,
    ) -> pair_5e38 {
        pair_5e38::new_da07(__tree_3773::__emplace_unique_8782(&raw mut (*this).__tree_, __args, __args_2))
    }

    #[inline]
    pub unsafe fn emplace_2558(
        this: *mut Self,
        __args: *mut *mut Conditional,
        __args_2: *mut *mut ConditionalSourceRanges,
    ) -> pair_5e38 {
        pair_5e38::new_da07(__tree_3773::__emplace_unique_ae31(&raw mut (*this).__tree_, __args, __args_2))
    }

    #[inline]
    pub unsafe fn emplace_3fa1(
        this: *mut Self,
        __args: *mut *mut ConditionalChain,
        __args_2: *mut *mut ConditionalChainSourceRanges,
    ) -> pair_5e38 {
        pair_5e38::new_da07(__tree_3773::__emplace_unique_77b6(&raw mut (*this).__tree_, __args, __args_2))
    }

    #[inline]
    pub unsafe fn emplace_6daf(
        this: *mut Self,
        __args: *mut *mut Expression,
        __args_2: *mut *mut ExpressionSourceRanges,
    ) -> pair_5e38 {
        pair_5e38::new_da07(__tree_3773::__emplace_unique_4203(&raw mut (*this).__tree_, __args, __args_2))
    }

    #[inline]
    pub unsafe fn emplace_7ce8(
        this: *mut Self,
        __args: *mut *mut FunctionLiteral,
        __args_2: *mut *mut FunctionLiteralSourceRanges,
    ) -> pair_5e38 {
        pair_5e38::new_da07(__tree_3773::__emplace_unique_883f(&raw mut (*this).__tree_, __args, __args_2))
    }

    #[inline]
    pub unsafe fn emplace_6e5c(
        this: *mut Self,
        __args: *mut *mut IfStatement,
        __args_2: *mut *mut IfStatementSourceRanges,
    ) -> pair_5e38 {
        pair_5e38::new_da07(__tree_3773::__emplace_unique_b287(&raw mut (*this).__tree_, __args, __args_2))
    }

    #[inline]
    pub unsafe fn emplace_9364(
        this: *mut Self,
        __args: *mut *mut IterationStatement,
        __args_2: *mut *mut IterationStatementSourceRanges,
    ) -> pair_5e38 {
        pair_5e38::new_da07(__tree_3773::__emplace_unique_62d2(&raw mut (*this).__tree_, __args, __args_2))
    }

    #[inline]
    pub unsafe fn emplace_c4aa(
        this: *mut Self,
        __args: *mut *mut JumpStatement,
        __args_2: *mut *mut JumpStatementSourceRanges,
    ) -> pair_5e38 {
        pair_5e38::new_da07(__tree_3773::__emplace_unique_3aff(&raw mut (*this).__tree_, __args, __args_2))
    }

    #[inline]
    pub unsafe fn emplace_5f59(
        this: *mut Self,
        __args: *mut *mut NaryOperation,
        __args_2: *mut *mut NaryOperationSourceRanges,
    ) -> pair_5e38 {
        pair_5e38::new_da07(__tree_3773::__emplace_unique_a336(&raw mut (*this).__tree_, __args, __args_2))
    }

    #[inline]
    pub unsafe fn emplace_Suspend_ptr_ref_726b(
        this: *mut Self,
        __args: *mut *mut Suspend,
        __args_2: *mut *mut SuspendSourceRanges,
    ) -> pair_5e38 {
        pair_5e38::new_da07(__tree_3773::__emplace_unique_Suspend_ptr_ref_30ca(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn emplace_eff8(
        this: *mut Self,
        __args: *mut *mut SwitchStatement,
        __args_2: *mut *mut SwitchStatementSourceRanges,
    ) -> pair_5e38 {
        pair_5e38::new_da07(__tree_3773::__emplace_unique_8a05(&raw mut (*this).__tree_, __args, __args_2))
    }

    #[inline]
    pub unsafe fn emplace_Throw_ptr_ref_b099(
        this: *mut Self,
        __args: *mut *mut Throw,
        __args_2: *mut *mut ThrowSourceRanges,
    ) -> pair_5e38 {
        pair_5e38::new_da07(__tree_3773::__emplace_unique_Throw_ptr_ref_02a7(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn emplace_4766(
        this: *mut Self,
        __args: *mut *mut TryCatchStatement,
        __args_2: *mut *mut TryCatchStatementSourceRanges,
    ) -> pair_5e38 {
        pair_5e38::new_da07(__tree_3773::__emplace_unique_e425(&raw mut (*this).__tree_, __args, __args_2))
    }

    #[inline]
    pub unsafe fn emplace_2cca(
        this: *mut Self,
        __args: *mut *mut TryFinallyStatement,
        __args_2: *mut *mut TryFinallyStatementSourceRanges,
    ) -> pair_5e38 {
        pair_5e38::new_da07(__tree_3773::__emplace_unique_c396(&raw mut (*this).__tree_, __args, __args_2))
    }
}

impl map_MoveKey_Dummy_d057 {
    #[inline]
    pub unsafe fn emplace_pair_const_MoveKey_Dummy(
        this: *mut Self,
        __args: *mut pair_const_MoveKey_Dummy,
    ) -> pair_298f {
        pair_298f::new_d8de(__tree_44a0::__emplace_unique_pair_const_MoveKey_Dummy(&raw mut (*this).__tree_, __args))
    }

    #[inline]
    pub unsafe fn emplace_MoveKey_ref_Dummy(
        this: *mut Self,
        __args: *mut MoveKey,
        __args_2: *mut MoveOptimizer_MigrateMoves_Dummy,
    ) -> pair_298f {
        pair_298f::new_d8de(__tree_44a0::__emplace_unique_MoveKey_ref_Dummy(&raw mut (*this).__tree_, __args, __args_2))
    }
}

impl map_MoveKey_usize_5ca7 {
    #[inline]
    pub unsafe fn emplace_pair_const_MoveKey_usize(
        this: *mut Self,
        __args: *mut pair_const_MoveKey_usize,
    ) -> pair_4c09 {
        pair_4c09::new_ea39(__tree_6abb::__emplace_unique_pair_const_MoveKey_usize(&raw mut (*this).__tree_, __args))
    }

    #[inline]
    pub unsafe fn emplace_MoveKey_ref_i32(this: *mut Self, __args: *mut MoveKey, __args_2: *mut i32) -> pair_4c09 {
        pair_4c09::new_ea39(__tree_6abb::__emplace_unique_MoveKey_ref_i32(&raw mut (*this).__tree_, __args, __args_2))
    }
}

impl map_HeapObjectRef_8da3 {
    #[inline]
    pub unsafe fn emplace_d77b(
        this: *mut Self,
        __args: *mut HeapObjectRef,
        __args_2: *mut *mut HeapConstant,
    ) -> pair_0161 {
        pair_0161::new_03b4(__tree_c811::__emplace_unique_9907(&raw mut (*this).__tree_, __args, __args_2))
    }
}

impl map_HeapObjectRef_9a85 {
    #[inline]
    pub unsafe fn emplace_998f(
        this: *mut Self,
        __args: *mut HeapObjectRef,
        __args_2: *mut *mut TrustedConstant,
    ) -> pair_f73c {
        pair_f73c::new_89c2(__tree_533d::__emplace_unique_8082(&raw mut (*this).__tree_, __args, __args_2))
    }
}

impl map_Node_ptr_529c {
    #[inline]
    pub unsafe fn __Cr_emplace_Node_ptr_ref_FieldInfo_ref_Node_ptr_ref_FieldInfo_ref_1185_c5ce8(
        this: *mut Self,
        __args: *mut *mut Node,
        __args_2: *mut CsaLoadElimination_FieldInfo,
    ) -> pair_9ec6 {
        pair_9ec6::new_de44(
            __tree_b651::__Cr___emplace_unique_Node_ptr_ref_FieldInfo_ref_Node_ptr_ref_FieldInfo_ref_1076_8a82b(
                &raw mut (*this).__tree_,
                __args,
                __args_2,
            ),
        )
    }

    #[inline]
    pub unsafe fn __Cr_emplace_Node_ptr_ref_FieldInfo_ref_Node_ptr_ref_FieldInfo_ref_1185_1b823(
        this: *mut Self,
        __args: *const *mut Node,
        __args_2: *const CsaLoadElimination_FieldInfo,
    ) -> pair_9ec6 {
        pair_9ec6::new_de44(
            __tree_b651::__Cr___emplace_unique_Node_ptr_ref_FieldInfo_ref_Node_ptr_ref_FieldInfo_ref_1076_31894(
                &raw mut (*this).__tree_,
                __args,
                __args_2,
            ),
        )
    }
}

impl map_Node_ptr_63ab {
    #[inline]
    pub unsafe fn emplace_Node_ptr_ref_4f0b(
        this: *mut Self,
        __args: *mut *mut Node,
        __args_2: *mut PersistentMap_Node_ptr_FieldInfo,
    ) -> pair_542e {
        pair_542e::new_148a(__tree_6b46::__emplace_unique_Node_ptr_ref_2044(&raw mut (*this).__tree_, __args, __args_2))
    }

    #[inline]
    pub unsafe fn emplace_Node_ptr_ref_4376(
        this: *mut Self,
        __args: *const *mut Node,
        __args_2: *const PersistentMap_Node_ptr_FieldInfo,
    ) -> pair_542e {
        pair_542e::new_148a(__tree_6b46::__emplace_unique_Node_ptr_ref_3f03(&raw mut (*this).__tree_, __args, __args_2))
    }
}

impl map_Node_ptr_f90f {
    #[inline]
    pub unsafe fn emplace_Node_ptr_ref_4eaf(
        this: *mut Self,
        __args: *mut *mut Node,
        __args_2: *mut WasmLoadElimination_FieldOrElementValue,
    ) -> pair_917a {
        pair_917a::new_8fb9(__tree_1115::__emplace_unique_Node_ptr_ref_8d20(&raw mut (*this).__tree_, __args, __args_2))
    }

    #[inline]
    pub unsafe fn emplace_Node_ptr_ref_df20(
        this: *mut Self,
        __args: *const *mut Node,
        __args_2: *const WasmLoadElimination_FieldOrElementValue,
    ) -> pair_917a {
        pair_917a::new_8fb9(__tree_1115::__emplace_unique_Node_ptr_ref_76c3(&raw mut (*this).__tree_, __args, __args_2))
    }
}

impl map_0822 {
    #[inline]
    pub unsafe fn emplace_8e49(this: *mut Self, __args: *mut pair_d755) -> pair_0cc9 {
        pair_0cc9::new_0276(__tree_b74c::__emplace_unique_218d(&raw mut (*this).__tree_, __args))
    }

    #[inline]
    pub unsafe fn emplace_TopLevelLiveRange_ptr_ref_Dummy(
        this: *mut Self,
        __args: *mut *mut TopLevelLiveRange,
        __args_2: *mut LinearScanAllocator_ChooseOneOfTwoPredecessorStates_Dummy,
    ) -> pair_0cc9 {
        pair_0cc9::new_0276(__tree_b74c::__emplace_unique_TopLevelLiveRange_ptr_ref_Dummy(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }
}

impl map_44a7 {
    #[inline]
    pub unsafe fn emplace_68d2(this: *mut Self, __args: *mut pair_const_TopLevelLiveRange_ptr_i32) -> pair_012b {
        pair_012b::new_c2ba(__tree_d122::__emplace_unique_1260(&raw mut (*this).__tree_, __args))
    }

    #[inline]
    pub unsafe fn emplace_TopLevelLiveRange_ptr_i32(
        this: *mut Self,
        __args: *mut *mut TopLevelLiveRange,
        __args_2: *mut i32,
    ) -> pair_012b {
        pair_012b::new_c2ba(__tree_d122::__emplace_unique_TopLevelLiveRange_ptr_i32(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn emplace_9c50(
        this: *mut Self,
        __args: *const *mut TopLevelLiveRange,
        __args_2: *mut i32,
    ) -> pair_012b {
        pair_012b::new_c2ba(__tree_d122::__emplace_unique_adc8(&raw mut (*this).__tree_, __args, __args_2))
    }
}

impl map_d304 {
    #[inline]
    pub unsafe fn emplace_4d49(
        this: *mut Self,
        __args: *mut *mut TopLevelLiveRange,
        __args_2: *mut *mut AllocatedOperand,
    ) -> pair_ad95 {
        pair_ad95::new_c8da(__tree_ad24::__emplace_unique_4fc4(&raw mut (*this).__tree_, __args, __args_2))
    }
}

impl map_Variable_1886 {
    #[inline]
    pub unsafe fn __Cr_emplace_Variable_ref_Node_ptr_ref_Variable_ref_Node_ptr_ref_1185_b12f2(
        this: *mut Self,
        __args: *const Variable,
        __args_2: *const *mut Node,
    ) -> pair_ea04 {
        pair_ea04::new_41f1(
            __tree_af6c::__Cr___emplace_unique_Variable_ref_Node_ptr_ref_Variable_ref_Node_ptr_ref_1076_aba7d(
                &raw mut (*this).__tree_,
                __args,
                __args_2,
            ),
        )
    }

    #[inline]
    pub unsafe fn __Cr_emplace_Variable_ref_Node_ptr_ref_Variable_ref_Node_ptr_ref_1185_d7adb(
        this: *mut Self,
        __args: *mut Variable,
        __args_2: *mut *mut Node,
    ) -> pair_ea04 {
        pair_ea04::new_41f1(
            __tree_af6c::__Cr___emplace_unique_Variable_ref_Node_ptr_ref_Variable_ref_Node_ptr_ref_1076_2ac14(
                &raw mut (*this).__tree_,
                __args,
                __args_2,
            ),
        )
    }
}

impl map_f593 {
    #[inline]
    pub unsafe fn emplace_f0e0(
        this: *mut Self,
        __args: *mut *mut InlinedAllocation,
        __args_2: *mut *mut Zone,
    ) -> pair_6494 {
        pair_6494::new_5b71(__tree_b11a::__emplace_unique_1803(&raw mut (*this).__tree_, __args, __args_2))
    }
}

impl map_ValueNode_ptr_NodeUse {
    #[inline]
    pub unsafe fn emplace_ValueNode_ptr_ref_NodeUse(
        this: *mut Self,
        __args: *mut *mut ValueNode,
        __args_2: *mut LiveRangeAndNextUseProcessor_NodeUse,
    ) -> pair_fdb2 {
        pair_fdb2::new_c030(__tree_02d0::__emplace_unique_ValueNode_ptr_ref_NodeUse(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }
}

impl map_Key_20a9 {
    #[inline]
    pub unsafe fn emplace_Key_ref_63d3(
        this: *mut Self,
        __args: *const NativeModuleCache_Key,
        __args_2: *mut optional_weak_ptr_NativeModule,
    ) -> pair_1f71 {
        pair_1f71::new_05d7(__tree_697a::__emplace_unique_Key_ref_bc02(&raw mut (*this).__tree_, __args, __args_2))
    }

    #[inline]
    pub unsafe fn emplace_Key_ref_nullopt_t_ref(
        this: *mut Self,
        __args: *mut NativeModuleCache_Key,
        __args_2: *const nullopt_t,
    ) -> pair_1f71 {
        pair_1f71::new_05d7(__tree_697a::__emplace_unique_Key_ref_nullopt_t_ref(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }
}

impl map_String16_unique_ptr_Location {
    #[inline]
    pub unsafe fn emplace_String16_ref_unique_ptr_Location(
        this: *mut Self,
        __args: *const String16,
        __args_2: *mut unique_ptr_Location,
    ) -> pair_3839 {
        pair_3839::new_9d72(__tree_0a02::__emplace_unique_String16_ref_unique_ptr_Location(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }
}

impl map_usize_unique_ptr_WasmCode {
    #[inline]
    pub unsafe fn emplace_hint_usize_unique_ptr_WasmCode(
        this: *mut Self,
        __p: __map_const_iterator_51c6,
        __args: *mut usize,
        __args_3: *mut unique_ptr_WasmCode,
    ) -> __map_iterator_cdfd {
        __map_iterator_cdfd::new(
            __tree_4dd3::__emplace_hint_unique_usize_unique_ptr_WasmCode(
                &raw mut (*this).__tree_,
                __p.__i_,
                __args,
                __args_3,
            )
            .first,
        )
    }
}

impl map_usize_eb65 {
    #[inline]
    pub unsafe fn emplace_hint_usize_ref_JitAllocation_ref(
        this: *mut Self,
        __p: __map_const_iterator_078e,
        __args: *const usize,
        __args_3: *mut ThreadIsolation_JitAllocation,
    ) -> __map_iterator_ea85 {
        __map_iterator_ea85::new(
            __tree_ca2a::__emplace_hint_unique_usize_ref_JitAllocation_ref(
                &raw mut (*this).__tree_,
                __p.__i_,
                __args,
                __args_3,
            )
            .first,
        )
    }
}

impl map_usize_WasmCode_ptr {
    #[inline]
    pub unsafe fn emplace_hint_usize_WasmCode_ptr_ref(
        this: *mut Self,
        __p: __map_const_iterator_9acb,
        __args: *mut usize,
        __args_3: *mut *mut WasmCode,
    ) -> __map_iterator_af26 {
        __map_iterator_af26::new(
            __tree_f2f9::__emplace_hint_unique_usize_WasmCode_ptr_ref(
                &raw mut (*this).__tree_,
                __p.__i_,
                __args,
                __args_3,
            )
            .first,
        )
    }
}

impl map_const_string_const_string_less {
    #[inline]
    pub unsafe fn insert_pair_const_i8_ptr_const_i8_ptr_0(
        this: *mut Self,
        __p: *mut pair_const_i8_ptr_const_i8_ptr,
    ) -> pair_b505 {
        pair_b505::new_f313(__tree_9077::__emplace_unique_pair_const_i8_ptr_const_i8_ptr(&raw mut (*this).__tree_, __p))
    }
}

impl map_ea5a {
    #[inline]
    pub unsafe fn insert_28d2(this: *mut Self, __p: *mut pair_e054) -> pair_af7f {
        pair_af7f::new_3803(__tree_c15b::__emplace_unique_1945(&raw mut (*this).__tree_, __p))
    }
}

impl map_ff67 {
    #[inline]
    pub unsafe fn insert_9560(this: *mut Self, __p: *mut pair_e2bc) -> pair_242c {
        pair_242c::new_f6f7(__tree_6a1b::__emplace_unique_a182(&raw mut (*this).__tree_, __p))
    }
}

impl map_i32_1478 {
    #[inline]
    pub unsafe fn insert_pair_i32_PhiMapValue_ptr_0(this: *mut Self, __p: *mut pair_i32_PhiMapValue_ptr) -> pair_f45c {
        pair_f45c::new_6960(__tree_fa61::__emplace_unique_pair_i32_PhiMapValue_ptr(&raw mut (*this).__tree_, __p))
    }
}

impl map_pair_isize_isize_i32 {
    #[inline]
    pub unsafe fn insert_pair_pair_isize_isize_i32_0(
        this: *mut Self,
        __p: *mut pair_pair_isize_isize_i32,
    ) -> pair_537f {
        pair_537f::new_c378(__tree_3d9c::__emplace_unique_pair_pair_isize_isize_i32(&raw mut (*this).__tree_, __p))
    }
}

impl map_310c {
    #[inline]
    pub unsafe fn insert_3d9f(this: *mut Self, __p: *mut pair_28a1) -> pair_64d8 {
        pair_64d8::new_219d(__tree_41f9::__emplace_unique_a1c7(&raw mut (*this).__tree_, __p))
    }
}

impl map_string_string {
    #[inline]
    pub unsafe fn insert_pair_string_string_0(this: *mut Self, __p: *mut pair_string_string) -> pair_36a0 {
        pair_36a0::new_a34e(__tree_2d39::__emplace_unique_pair_string_string(&raw mut (*this).__tree_, __p))
    }
}

impl map_string_OrderedStats {
    #[inline]
    pub unsafe fn insert_pair_string_OrderedStats_0(this: *mut Self, __p: *mut pair_string_OrderedStats) -> pair_3821 {
        pair_3821::new_69fa(__tree_6fc1::__emplace_unique_pair_string_OrderedStats(&raw mut (*this).__tree_, __p))
    }
}

impl map_string_PhaseStats {
    #[inline]
    pub unsafe fn insert_pair_string_PhaseStats_0(this: *mut Self, __p: *mut pair_string_PhaseStats) -> pair_d660 {
        pair_d660::new_9fe0(__tree_d41f::__emplace_unique_pair_string_PhaseStats(&raw mut (*this).__tree_, __p))
    }
}

impl map_acea {
    #[inline]
    pub unsafe fn insert_5004(this: *mut Self, __p: *mut pair_707b) -> pair_d741 {
        pair_d741::new_c27b(__tree_2817::__emplace_unique_0aa3(&raw mut (*this).__tree_, __p))
    }
}

impl map_u32_i32 {
    #[inline]
    pub unsafe fn insert_pair_u32_i32_0(this: *mut Self, __p: *mut pair_u32_i32) -> pair_4d7e {
        pair_4d7e::new_113b(__tree_f4a3::__emplace_unique_pair_u32_i32(&raw mut (*this).__tree_, __p))
    }
}

impl map_u32_u32 {
    #[inline]
    pub unsafe fn insert_pair_u32_u32_0(this: *mut Self, __p: *mut pair_u32_u32) -> pair_d27b {
        pair_d27b::new_82c4(__tree_32b9::__emplace_unique_pair_u32_u32(&raw mut (*this).__tree_, __p))
    }
}

impl map_u32_NameMap {
    #[inline]
    pub unsafe fn insert_pair_u32_NameMap_0(this: *mut Self, __p: *mut pair_u32_NameMap) -> pair_1b37 {
        pair_1b37::new_0be3(__tree_c4d6::__emplace_unique_pair_u32_NameMap(&raw mut (*this).__tree_, __p))
    }
}

impl map_u32_WireBytesRef {
    #[inline]
    pub unsafe fn insert_pair_u32_WireBytesRef_0(this: *mut Self, __p: *mut pair_u32_WireBytesRef) -> pair_b7a0 {
        pair_b7a0::new_8b2f(__tree_ffef::__emplace_unique_pair_u32_WireBytesRef(&raw mut (*this).__tree_, __p))
    }
}

impl map_usize_6abe {
    #[inline]
    pub unsafe fn insert_338d(this: *mut Self, __p: *mut pair_usize_6e67) -> pair_7720 {
        pair_7720::new_e198(__tree_a9e4::__emplace_unique_b5b3(&raw mut (*this).__tree_, __p))
    }
}

impl map_Isolate_ptr_b792 {
    #[inline]
    pub unsafe fn insert_3221(this: *mut Self, __p: *mut pair_Isolate_ptr_3e0a) -> __Cr_pair_0a1b_80a1b {
        __Cr_pair_0a1b_80a1b::new_191a(__tree_c0e8::__emplace_unique_859f(&raw mut (*this).__tree_, __p))
    }
}

impl map_Zone_ptr_usize {
    #[inline]
    pub unsafe fn insert_pair_Zone_ptr_usize_0(this: *mut Self, __p: *mut pair_Zone_ptr_usize) -> pair_c26d {
        pair_c26d::new_32c6(__tree_7884::__emplace_unique_pair_Zone_ptr_usize(&raw mut (*this).__tree_, __p))
    }
}

impl map_df5e {
    #[inline]
    pub unsafe fn insert_7210(this: *mut Self, __p: *mut pair_25c0) -> pair_b376 {
        pair_b376::new_4b99(__tree_7bd4::__emplace_unique_90a4(&raw mut (*this).__tree_, __p))
    }
}

impl map_8042 {
    #[inline]
    pub unsafe fn insert_pair_InstructionOperand_i32_0(
        this: *mut Self,
        __p: *mut pair_InstructionOperand_i32,
    ) -> pair_49af {
        pair_49af::new_49d8(__tree_766f::__emplace_unique_pair_InstructionOperand_i32(&raw mut (*this).__tree_, __p))
    }
}

impl map_b801 {
    #[inline]
    pub unsafe fn insert_e72f(this: *mut Self, __p: *mut pair_4378) -> pair_ffea {
        pair_ffea::new_cf39(__tree_22e9::__emplace_unique_028f(&raw mut (*this).__tree_, __p))
    }

    #[inline]
    pub unsafe fn insert_6f00(this: *mut Self, __p: *mut pair_ca6b) -> pair_ffea {
        pair_ffea::new_cf39(__tree_22e9::__emplace_unique_b9f9(&raw mut (*this).__tree_, __p))
    }

    #[inline]
    pub unsafe fn insert_c6d9(this: *mut Self, __p: *mut pair_7e41) -> pair_ffea {
        pair_ffea::new_cf39(__tree_22e9::__emplace_unique_0f31(&raw mut (*this).__tree_, __p))
    }
}

impl map_Node_ptr_30b0 {
    #[inline]
    pub unsafe fn insert_2a90(this: *mut Self, __p: *mut pair_Node_ptr_ZoneCompactSet_MapRef) -> pair_3357 {
        pair_3357::new_2456(__tree_d801::__emplace_unique_c50d(&raw mut (*this).__tree_, __p))
    }

    #[inline]
    pub unsafe fn insert_70e8(this: *mut Self, __p: *mut pair_const_Node_ptr_89b7) -> pair_3357 {
        pair_3357::new_2456(__tree_d801::__emplace_unique_a2c8(&raw mut (*this).__tree_, __p))
    }
}

impl map_Node_ptr_06b6 {
    #[inline]
    pub unsafe fn insert_pair_Node_ptr_FieldInfo_0(
        this: *mut Self,
        __p: *mut __Cr_pair_Node_ptr_FieldInfo_6e49c,
    ) -> pair_8d97 {
        pair_8d97::new_1d67(__tree_52ea::__emplace_unique_pair_Node_ptr_FieldInfo(&raw mut (*this).__tree_, __p))
    }

    #[inline]
    pub unsafe fn insert_c0f0(this: *mut Self, __p: *mut __Cr_pair_const_Node_ptr_FieldInfo_6db4b) -> pair_8d97 {
        pair_8d97::new_1d67(__tree_52ea::__emplace_unique_f63e(&raw mut (*this).__tree_, __p))
    }
}

impl map_Isolate_ptr_HeadAndTail {
    #[inline]
    pub unsafe fn __Cr_insert_pair_const_Isolate_ptr_HeadAndTail_ref_b7616(
        this: *mut Self,
        __v: *const pair_const_Isolate_ptr_HeadAndTail,
    ) -> pair_ff57 {
        pair_ff57::new_126d(__tree_c97f::__emplace_unique_6d43(&raw mut (*this).__tree_, __v))
    }
}

impl map_b801 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *const pair_1e97) -> pair_ffea {
        pair_ffea::new_cf39(__tree_22e9::__emplace_unique_9976(&raw mut (*this).__tree_, __v))
    }
}

impl map_OpIndex_OpIndex {
    #[inline]
    pub unsafe fn __Cr_insert_pair_const_OpIndex_OpIndex_ref_7512b(
        this: *mut Self,
        __v: *const pair_const_OpIndex_OpIndex,
    ) -> pair_a41a {
        pair_a41a::new_3443(__tree_7e15::__emplace_unique_pair_const_OpIndex_OpIndex_ref(&raw mut (*this).__tree_, __v))
    }
}

impl map_void_ptr_HeadAndTail {
    #[inline]
    pub unsafe fn __Cr_insert_pair_const_void_ptr_HeadAndTail_ref_650a3(
        this: *mut Self,
        __v: *const pair_const_void_ptr_HeadAndTail,
    ) -> pair_593b {
        pair_593b::new_d7a2(__tree_082f::__emplace_unique_3c2b(&raw mut (*this).__tree_, __v))
    }
}

impl map_i32_i32_less_i32_9142 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *mut pair_const_i32_i32) -> pair_b5d2 {
        pair_b5d2::new_d301(__tree_6390::__emplace_unique_pair_const_i32_i32(&raw mut (*this).__tree_, __v))
    }
}

impl map_i32_CaseClause_ptr {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *mut pair_const_i32_CaseClause_ptr) -> pair_5f05 {
        pair_5f05::new_e302(__tree_c114::__emplace_unique_pair_const_i32_CaseClause_ptr(&raw mut (*this).__tree_, __v))
    }
}

impl map_i32_7ec7 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *mut pair_const_i32_BasicBlock_ptr) -> pair_2a61 {
        pair_2a61::new_6bcc(__tree_bd99::__emplace_unique_pair_const_i32_BasicBlock_ptr(&raw mut (*this).__tree_, __v))
    }
}

impl map_i32_2fe8 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *mut pair_const_i32_ContextScopeInfo) -> pair_cc80 {
        pair_cc80::new_7976(__tree_25a5::__emplace_unique_pair_const_i32_ContextScopeInfo(
            &raw mut (*this).__tree_,
            __v,
        ))
    }
}

impl map_string_string {
    #[inline]
    pub unsafe fn __Cr_insert_pair_const_string_string_ref_87da0(
        this: *mut Self,
        __v: *mut pair_const_string_string,
    ) -> pair_36a0 {
        pair_36a0::new_a34e(
            __tree_2d39::__Cr___emplace_unique_pair_const_string_string_pair_const_string_string_ref_1076_82d09(
                &raw mut (*this).__tree_,
                __v,
            ),
        )
    }
}

impl map_string_unique_ptr_Calendar {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *mut pair_const_string_unique_ptr_Calendar) -> pair_d545 {
        pair_d545::new_a957(__tree_abb5::__emplace_unique_8c6f(&raw mut (*this).__tree_, __v))
    }
}

impl map_string_41f4 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *mut pair_const_string_d470) -> pair_bb7b {
        pair_bb7b::new_6fea(__tree_394d::__emplace_unique_81eb(&raw mut (*this).__tree_, __v))
    }
}

impl map_string_7210 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *mut pair_const_string_efc8) -> pair_7a94 {
        pair_7a94::new_f2f5(__tree_b65c::__emplace_unique_0a5a(&raw mut (*this).__tree_, __v))
    }
}

impl map_usize_RangeStack {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *mut pair_const_usize_RangeStack) -> pair_c35d {
        pair_c35d::new_466e(__tree_0e2a::__emplace_unique_pair_const_usize_RangeStack(&raw mut (*this).__tree_, __v))
    }
}

impl map_usize_WasmCodePointer {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *mut pair_const_usize_WasmCodePointer) -> pair_7ec6 {
        pair_7ec6::new_0c5a(__tree_a883::__emplace_unique_pair_const_usize_WasmCodePointer(
            &raw mut (*this).__tree_,
            __v,
        ))
    }
}

impl map_Isolate_ptr_HeadAndTail {
    #[inline]
    pub unsafe fn __Cr_insert_pair_const_Isolate_ptr_HeadAndTail_ref_2e49f(
        this: *mut Self,
        __v: *mut pair_const_Isolate_ptr_HeadAndTail,
    ) -> pair_ff57 {
        pair_ff57::new_126d(__tree_c97f::__emplace_unique_0668(&raw mut (*this).__tree_, __v))
    }
}

impl map_MoveKey_Dummy_d057 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *mut pair_const_MoveKey_Dummy) -> pair_298f {
        pair_298f::new_d8de(__tree_44a0::__emplace_unique_pair_const_MoveKey_Dummy(&raw mut (*this).__tree_, __v))
    }
}

impl map_MoveKey_usize_5ca7 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *mut pair_const_MoveKey_usize) -> pair_4c09 {
        pair_4c09::new_ea39(__tree_6abb::__emplace_unique_pair_const_MoveKey_usize(&raw mut (*this).__tree_, __v))
    }
}

impl map_MapRef_3bac {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *mut pair_const_MapRef_ZoneVector_MapRef) -> pair_f571 {
        pair_f571::new_8d49(__tree_60ba::__emplace_unique_f79f(&raw mut (*this).__tree_, __v))
    }
}

impl map_Node_ptr_653b {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *mut pair_const_Node_ptr_e8ba) -> pair_1ffd {
        pair_1ffd::new_0e41(__tree_60fd::__emplace_unique_4ba7(&raw mut (*this).__tree_, __v))
    }
}

impl map_0822 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *mut pair_d755) -> pair_0cc9 {
        pair_0cc9::new_0276(__tree_b74c::__emplace_unique_218d(&raw mut (*this).__tree_, __v))
    }
}

impl map_2ef9 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *mut pair_const_TopLevelLiveRange_ptr_Vote) -> pair_8305 {
        pair_8305::new_1161(__tree_dd07::__emplace_unique_4c3b(&raw mut (*this).__tree_, __v))
    }
}

impl map_44a7 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *mut pair_const_TopLevelLiveRange_ptr_i32) -> pair_012b {
        pair_012b::new_c2ba(__tree_d122::__emplace_unique_1260(&raw mut (*this).__tree_, __v))
    }
}

impl map_OpIndex_usize_9cb4 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *mut pair_const_OpIndex_usize) -> __Cr_pair_0767_10767 {
        __Cr_pair_0767_10767::new_b049(__tree_141c::__emplace_unique_pair_const_OpIndex_usize(
            &raw mut (*this).__tree_,
            __v,
        ))
    }
}

impl map_OpIndex_OpIndex {
    #[inline]
    pub unsafe fn __Cr_insert_pair_const_OpIndex_OpIndex_ref_44393(
        this: *mut Self,
        __v: *mut pair_const_OpIndex_OpIndex,
    ) -> pair_a41a {
        pair_a41a::new_3443(__tree_7e15::__emplace_unique_pair_const_OpIndex_OpIndex(&raw mut (*this).__tree_, __v))
    }
}

impl map_ValueNode_ptr_6f3b {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *mut pair_303e) -> pair_902a {
        pair_902a::new_77c1(__tree_adf9::__emplace_unique_00ff(&raw mut (*this).__tree_, __v))
    }
}

impl map_void_ptr_HeadAndTail {
    #[inline]
    pub unsafe fn __Cr_insert_pair_const_void_ptr_HeadAndTail_ref_8f6e9(
        this: *mut Self,
        __v: *mut pair_const_void_ptr_HeadAndTail,
    ) -> pair_593b {
        pair_593b::new_d7a2(__tree_082f::__emplace_unique_pair_const_void_ptr_HeadAndTail(
            &raw mut (*this).__tree_,
            __v,
        ))
    }
}

impl map_usize_eb65 {
    #[inline]
    pub unsafe fn insert_5b84(this: *mut Self, __first: __map_iterator_ea85, __last: __map_iterator_ea85) {
        __tree_ca2a::__insert_range_unique_192b(&raw mut (*this).__tree_, __first, __last);
    }
}

impl map_Vector_const_u32_40d0 {
    #[inline]
    pub unsafe fn insert_f076(this: *mut Self, __first: __map_iterator_3db5, __last: __map_iterator_3db5) {
        __tree_48ae::__insert_range_unique_ff2c(&raw mut (*this).__tree_, __first, __last);
    }
}

impl map_b801 {
    #[inline]
    pub unsafe fn insert_c046(this: *mut Self, __first: __map_const_iterator_7a7e, __last: __map_const_iterator_7a7e) {
        __tree_22e9::__insert_range_unique_cc9b(&raw mut (*this).__tree_, __first, __last);
    }
}

impl map_i32_i32_less_i32_9142 {
    #[inline]
    pub unsafe fn try_emplace_i32(this: *mut Self, __k: *const i32, __args: *mut i32) -> pair_b5d2 {
        pair_b5d2::new_d301(__tree_6390::__emplace_unique_04bb(
            &raw mut (*this).__tree_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_i32_ref_i32_ref_1154_3ff6e(__k),
            &mut forward_as_tuple_i32(__args),
        ))
    }
}

impl map_u32_vector_UniqueArray_i8 {
    #[inline]
    pub unsafe fn try_emplace_usize(this: *mut Self, __k: *const u32, __args: *mut usize) -> pair_f4f5 {
        pair_f4f5::new_8e43(__tree_1744::__emplace_unique_10e3(
            &raw mut (*this).__tree_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_u32_ref(__k),
            &mut forward_as_tuple_usize(__args),
        ))
    }
}

impl map_RpoNumber_a069 {
    #[inline]
    pub unsafe fn try_emplace(this: *mut Self, __k: *const RpoNumber) -> pair_82aa {
        pair_82aa::new_eb85(__tree_dd27::__emplace_unique_2f2c(
            &raw mut (*this).__tree_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_RpoNumber_ref(__k),
            &mut forward_as_tuple(),
        ))
    }
}

impl map_2ef9 {
    #[inline]
    pub unsafe fn try_emplace_i32(this: *mut Self, __k: *const *mut TopLevelLiveRange, __args: *mut i32) -> pair_8305 {
        pair_8305::new_1161(__tree_dd07::__emplace_unique_97df(
            &raw mut (*this).__tree_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_TopLevelLiveRange_ptr_ref(__k),
            &mut forward_as_tuple_i32(__args),
        ))
    }
}

impl map_f593 {
    #[inline]
    pub unsafe fn try_emplace_Zone_ptr(
        this: *mut Self,
        __k: *const *mut InlinedAllocation,
        __args: *mut *mut Zone,
    ) -> pair_6494 {
        pair_6494::new_5b71(__tree_b11a::__emplace_unique_9e2a(
            &raw mut (*this).__tree_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_InlinedAllocation_ptr_ref_InlinedAllocation_ptr_ref_1154_3b1a4(__k),
            &mut forward_as_tuple_Zone_ptr(__args),
        ))
    }
}

impl map_Capture_ptr_77e5 {
    #[inline]
    pub unsafe fn try_emplace_ZoneList_i32_ptr(
        this: *mut Self,
        __k: *const *mut Capture,
        __args: *mut *mut ZoneList_i32,
    ) -> pair_1f5e {
        pair_1f5e::new_cf15(__tree_8b25::__emplace_unique_6bcc(
            &raw mut (*this).__tree_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_Capture_ptr_ref(__k),
            &mut forward_as_tuple_ZoneList_i32_ptr(__args),
        ))
    }
}

impl map_Capture_ptr_3de9 {
    #[inline]
    pub unsafe fn try_emplace_ZoneList_i32_ptr(
        this: *mut Self,
        __k: *const *mut Capture,
        __args: *mut *mut ZoneList_i32,
    ) -> pair_1f5e {
        pair_1f5e::new_cf15(__tree_5bbe::__emplace_unique_2405(
            &raw mut (*this).__tree_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_Capture_ptr_ref(__k),
            &mut forward_as_tuple_ZoneList_i32_ptr(__args),
        ))
    }
}

impl map_Capture_ptr_8f80 {
    #[inline]
    pub unsafe fn try_emplace_ZoneList_i32_ptr(
        this: *mut Self,
        __k: *const *mut Capture,
        __args: *mut *mut ZoneList_i32,
    ) -> pair_1f5e {
        pair_1f5e::new_cf15(__tree_d276::__emplace_unique_b51f(
            &raw mut (*this).__tree_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_Capture_ptr_ref(__k),
            &mut forward_as_tuple_ZoneList_i32_ptr(__args),
        ))
    }
}

impl map_Capture_ptr_2ae9 {
    #[inline]
    pub unsafe fn try_emplace_ZoneList_i32_ptr(
        this: *mut Self,
        __k: *const *mut Capture,
        __args: *mut *mut ZoneList_i32,
    ) -> pair_1f5e {
        pair_1f5e::new_cf15(__tree_bbbf::__emplace_unique_2997(
            &raw mut (*this).__tree_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_Capture_ptr_ref(__k),
            &mut forward_as_tuple_ZoneList_i32_ptr(__args),
        ))
    }
}

impl map_pair_i32_String16_f64 {
    #[inline]
    pub unsafe fn try_emplace_f64(this: *mut Self, __k: *mut pair_i32_String16, __args: *mut f64) -> pair_8d4e {
        pair_8d4e::new_d625(__tree_51c6::__emplace_unique_172d(
            &raw mut (*this).__tree_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_pair_i32_String16(__k),
            &mut forward_as_tuple_f64(__args),
        ))
    }
}

impl map_ValueNode_ptr_2be6 {
    #[inline]
    pub unsafe fn insert_or_assign_Range_ref(
        this: *mut Self,
        __k: *const *mut ValueNode,
        __v: *mut Range,
    ) -> pair_da25 {
        let mut result = __tree_e27c::__emplace_unique_ValueNode_ptr_ref_Range_ref(&raw mut (*this).__tree_, __k, __v);
        let parts: *mut pair_55a2 = &raw mut result;
        let iter: *mut __tree_iterator_d404 = get_0_918c(parts);
        let inserted: *mut bool = get_1_0691(parts);
        if !*inserted {
            (*__tree_iterator_d404::op_arrow(iter)).second = *__v;
        }
        pair_da25::new_ff48(result)
    }
}

impl map_usize_usize {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __map_const_iterator_5da6) -> __map_iterator_5279 {
        __map_iterator_5279::new(__tree_e684::erase(&raw mut (*this).__tree_, __p.__i_))
    }
}

impl map_i32_916d {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __map_iterator_4b45) -> __map_iterator_4b45 {
        __map_iterator_4b45::new(__tree_e43e::erase(
            &raw mut (*this).__tree_,
            __tree_const_iterator_56ee::new(__p.__i_),
        ))
    }
}

impl map_i32_ae10 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __map_iterator_0f06) -> __map_iterator_0f06 {
        __map_iterator_0f06::new(__tree_9a19::erase(
            &raw mut (*this).__tree_,
            __tree_const_iterator_6ae9::new(__p.__i_),
        ))
    }
}

impl map_i32_62c8 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __map_iterator_9c8f) -> __map_iterator_9c8f {
        __map_iterator_9c8f::new(__tree_1243::erase(
            &raw mut (*this).__tree_,
            __tree_const_iterator_7a85::new(__p.__i_),
        ))
    }
}

impl map_i32_5a35 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __map_iterator_6a1d) -> __map_iterator_6a1d {
        __map_iterator_6a1d::new(__tree_6ecd::erase(
            &raw mut (*this).__tree_,
            __tree_const_iterator_8d83::new(__p.__i_),
        ))
    }
}

impl map_isize_9533 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __map_iterator_8b3f) -> __map_iterator_8b3f {
        __map_iterator_8b3f::new(__tree_d519::erase(
            &raw mut (*this).__tree_,
            __tree_const_iterator_4a2a::new(__p.__i_),
        ))
    }
}

impl map_pair_i32_String16_f64 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __map_iterator_ecdc) -> __map_iterator_ecdc {
        __map_iterator_ecdc::new(__tree_51c6::erase(
            &raw mut (*this).__tree_,
            __tree_const_iterator_5087::new(__p.__i_),
        ))
    }
}

impl map_pair_i32_String16_i32 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __map_iterator_c6bf) -> __map_iterator_c6bf {
        __map_iterator_c6bf::new(__tree_7a55::erase(
            &raw mut (*this).__tree_,
            __tree_const_iterator_9022::new(__p.__i_),
        ))
    }
}

impl map_u32_07c7 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __map_iterator_6750) -> __map_iterator_6750 {
        __map_iterator_6750::new(__tree_f9f2::erase(
            &raw mut (*this).__tree_,
            __tree_const_iterator_3af8::new(__p.__i_),
        ))
    }
}

impl map_usize_29e5 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __map_iterator_311d) -> __map_iterator_311d {
        __map_iterator_311d::new(__tree_733e::erase(
            &raw mut (*this).__tree_,
            __tree_const_iterator_3144::new(__p.__i_),
        ))
    }
}

impl map_usize_1d63 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __map_iterator_8796) -> __map_iterator_8796 {
        __map_iterator_8796::new(__tree_7559::erase(
            &raw mut (*this).__tree_,
            __tree_const_iterator_33a2::new(__p.__i_),
        ))
    }
}

impl map_usize_4ac8 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __map_iterator_24ac) -> __map_iterator_24ac {
        __map_iterator_24ac::new(__tree_dc92::erase(
            &raw mut (*this).__tree_,
            __tree_const_iterator_a4dc::new(__p.__i_),
        ))
    }
}

impl map_Isolate_ptr_b792 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __map_iterator_d297) -> __map_iterator_d297 {
        __map_iterator_d297::new(__tree_c0e8::erase(
            &raw mut (*this).__tree_,
            __tree_const_iterator_b46a::new(__p.__i_),
        ))
    }
}

impl map_Vector_const_u32_40d0 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __map_iterator_3db5) -> __map_iterator_3db5 {
        __map_iterator_3db5::new(__tree_48ae::erase(
            &raw mut (*this).__tree_,
            __tree_const_iterator_b5b5::new(__p.__i_),
        ))
    }
}

impl map_Isolate_ptr_HeadAndTail {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __map_iterator_10de) -> __map_iterator_10de {
        __map_iterator_10de::new___tree_iterator_317c(__tree_c97f::erase(
            &raw mut (*this).__tree_,
            __tree_const_iterator_1ef3::new(__p.__i_),
        ))
    }
}

impl map_Label_ptr_vector_i32 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __map_iterator_9930) -> __map_iterator_9930 {
        __map_iterator_9930::new(__tree_72db::erase(
            &raw mut (*this).__tree_,
            __tree_const_iterator_39c5::new(__p.__i_),
        ))
    }
}

impl map_RootIndex_a9c6 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __map_iterator_d85a) -> __map_iterator_d85a {
        __map_iterator_d85a::new(__tree_10dd::erase(
            &raw mut (*this).__tree_,
            __tree_const_iterator_a8a7::new(__p.__i_),
        ))
    }
}

impl map_Zone_ptr_usize {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __map_iterator_89b5) -> __map_iterator_89b5 {
        __map_iterator_89b5::new(__tree_7884::erase(
            &raw mut (*this).__tree_,
            __tree_const_iterator_2ceb::new(__p.__i_),
        ))
    }
}

impl map_MoveKey_Dummy_d057 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __map_iterator_3d6b) -> __map_iterator_3d6b {
        __map_iterator_3d6b::new___tree_iterator_e836(__tree_44a0::erase(
            &raw mut (*this).__tree_,
            __tree_const_iterator_02c3::new(__p.__i_),
        ))
    }
}

impl map_MoveKey_usize_5ca7 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __map_iterator_0680) -> __map_iterator_0680 {
        __map_iterator_0680::new___tree_iterator_2e03(__tree_6abb::erase(
            &raw mut (*this).__tree_,
            __tree_const_iterator_63c7::new(__p.__i_),
        ))
    }
}

impl map_HeapObjectRef_8da3 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __map_iterator_6d94) -> __map_iterator_6d94 {
        __map_iterator_6d94::new(__tree_c811::erase(
            &raw mut (*this).__tree_,
            __tree_const_iterator_d674::new(__p.__i_),
        ))
    }
}

impl map_HeapObjectRef_9a85 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __map_iterator_7cb0) -> __map_iterator_7cb0 {
        __map_iterator_7cb0::new(__tree_533d::erase(
            &raw mut (*this).__tree_,
            __tree_const_iterator_cfa0::new(__p.__i_),
        ))
    }
}

impl map_b801 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __map_iterator_4a0f) -> __map_iterator_4a0f {
        __map_iterator_4a0f::new(__tree_22e9::erase(
            &raw mut (*this).__tree_,
            __tree_const_iterator_ad51::new(__p.__i_),
        ))
    }
}

impl map_Node_ptr_30b0 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __map_iterator_8e77) -> __map_iterator_8e77 {
        __map_iterator_8e77::new(__tree_d801::erase(
            &raw mut (*this).__tree_,
            __tree_const_iterator_fb22::new(__p.__i_),
        ))
    }
}

impl map_Node_ptr_06b6 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __map_iterator_37b9) -> __map_iterator_37b9 {
        __map_iterator_37b9::new(__tree_52ea::erase(
            &raw mut (*this).__tree_,
            __tree_const_iterator_5906::new(__p.__i_),
        ))
    }
}

impl map_0822 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __map_iterator_148e) -> __map_iterator_148e {
        __map_iterator_148e::new___tree_iterator_d060(__tree_b74c::erase(
            &raw mut (*this).__tree_,
            __tree_const_iterator_690a::new(__p.__i_),
        ))
    }
}

impl map_44a7 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __map_iterator_d293) -> __map_iterator_d293 {
        __map_iterator_d293::new___tree_iterator_6c58(__tree_d122::erase(
            &raw mut (*this).__tree_,
            __tree_const_iterator_e1c7::new___tree_iterator_6c58(__p.__i_),
        ))
    }
}

impl map_OpIndex_5337 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __map_iterator_1c6c) -> __map_iterator_1c6c {
        __map_iterator_1c6c::new(__tree_e08b::erase(
            &raw mut (*this).__tree_,
            __tree_const_iterator_8717::new(__p.__i_),
        ))
    }
}

impl map_Key_20a9 {
    #[inline]
    pub unsafe fn erase___map_iterator_c526(this: *mut Self, __p: __map_iterator_c526) -> __map_iterator_c526 {
        __map_iterator_c526::new(__tree_697a::erase(
            &raw mut (*this).__tree_,
            __tree_const_iterator_81d0::new(__p.__i_),
        ))
    }
}

impl map_String16_0b86 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __map_iterator_183c) -> __map_iterator_183c {
        __map_iterator_183c::new(__tree_9bbe::erase(
            &raw mut (*this).__tree_,
            __tree_const_iterator_5a0c::new(__p.__i_),
        ))
    }
}

impl map_String16_BreakpointInfo {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __map_iterator_1bb1) -> __map_iterator_1bb1 {
        __map_iterator_1bb1::new(__tree_5132::erase(
            &raw mut (*this).__tree_,
            __tree_const_iterator_b8db::new(__p.__i_),
        ))
    }
}

impl map_void_ptr_HeadAndTail {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __map_iterator_2b9f) -> __map_iterator_2b9f {
        __map_iterator_2b9f::new___tree_iterator_b17b(__tree_082f::erase(
            &raw mut (*this).__tree_,
            __tree_const_iterator_4ef2::new(__p.__i_),
        ))
    }
}

impl map_const_u8_ptr_15b2 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const *const u8) -> usize {
        __tree_f258::__erase_unique_const_u8_ptr(&raw mut (*this).__tree_, __k)
    }
}

impl map_i32_Segment {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const i32) -> usize {
        __tree_44c8::__erase_unique_i32(&raw mut (*this).__tree_, __k)
    }
}

impl map_i32_2cce {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const i32) -> usize {
        __tree_e423::__erase_unique_i32(&raw mut (*this).__tree_, __k)
    }
}

impl map_i32_PerContextData {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const i32) -> usize {
        __tree_a958::__erase_unique_i32(&raw mut (*this).__tree_, __k)
    }
}

impl map_i32_V8InspectorSessionImpl_ptr {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const i32) -> usize {
        __tree_8a3e::__erase_unique_i32(&raw mut (*this).__tree_, __k)
    }
}

impl map_isize_6e5c {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const isize) -> usize {
        __tree_495b::__erase_unique_isize(&raw mut (*this).__tree_, __k)
    }
}

impl map_pair_isize_isize_i32 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const pair_isize_isize) -> usize {
        __tree_3d9c::__erase_unique_pair_isize_isize(&raw mut (*this).__tree_, __k)
    }
}

impl map_pair_usize_usize_u32 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const pair_usize_usize) -> usize {
        __tree_c9f0::__erase_unique_pair_usize_usize(&raw mut (*this).__tree_, __k)
    }
}

impl map_b2f2 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const pair_Node_ptr_usize) -> usize {
        __tree_bccf::__erase_unique_pair_Node_ptr_usize(&raw mut (*this).__tree_, __k)
    }
}

impl map_f200 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const pair_Node_ptr_usize) -> usize {
        __tree_23e5::__erase_unique_pair_Node_ptr_usize(&raw mut (*this).__tree_, __k)
    }
}

impl map_u32_7b37 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const u32) -> usize {
        __tree_f63c::__erase_unique_u32(&raw mut (*this).__tree_, __k)
    }
}

impl map_u32_2fd9 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const u32) -> usize {
        __tree_3bfc::__erase_unique_u32(&raw mut (*this).__tree_, __k)
    }
}

impl map_usize_6abe {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const usize) -> usize {
        __tree_a9e4::__erase_unique_usize(&raw mut (*this).__tree_, __k)
    }
}

impl map_usize_unique_ptr_AllocationNode {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const usize) -> usize {
        __tree_3988::__erase_unique_usize(&raw mut (*this).__tree_, __k)
    }
}

impl map_usize_unique_ptr_WasmCode {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const usize) -> usize {
        __tree_4dd3::__erase_unique_usize(&raw mut (*this).__tree_, __k)
    }
}

impl map_usize_eb65 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const usize) -> usize {
        __tree_ca2a::__erase_unique_usize(&raw mut (*this).__tree_, __k)
    }
}

impl map_usize_83d6 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const usize) -> usize {
        __tree_9fc5::__erase_unique_usize(&raw mut (*this).__tree_, __k)
    }
}

impl map_usize_WasmCode_ptr {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const usize) -> usize {
        __tree_f2f9::__erase_unique_usize(&raw mut (*this).__tree_, __k)
    }
}

impl map_b801 {
    #[inline]
    pub unsafe fn erase_InstructionOperand_ref(this: *mut Self, __k: *const InstructionOperand) -> usize {
        __tree_22e9::__erase_unique_InstructionOperand(&raw mut (*this).__tree_, __k)
    }
}

impl map_Node_ptr_529c {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const *mut Node) -> usize {
        __tree_b651::__erase_unique_Node_ptr(&raw mut (*this).__tree_, __k)
    }
}

impl map_Node_ptr_63ab {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const *mut Node) -> usize {
        __tree_6b46::__erase_unique_Node_ptr(&raw mut (*this).__tree_, __k)
    }
}

impl map_Node_ptr_f90f {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const *mut Node) -> usize {
        __tree_1115::__erase_unique_Node_ptr(&raw mut (*this).__tree_, __k)
    }
}

impl map_Variable_1886 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const Variable) -> usize {
        __tree_af6c::__erase_unique_Variable(&raw mut (*this).__tree_, __k)
    }
}

impl map_OpIndex_usize_9cb4 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const OpIndex) -> usize {
        __tree_141c::__erase_unique_OpIndex(&raw mut (*this).__tree_, __k)
    }
}

impl map_Key_20a9 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const NativeModuleCache_Key) -> usize {
        __tree_697a::__erase_unique_Key(&raw mut (*this).__tree_, __k)
    }
}

impl map_usize_RangeStack {
    #[inline]
    pub unsafe fn erase(
        this: *mut Self,
        __f: __map_const_iterator_4407,
        __l: __map_const_iterator_4407,
    ) -> __map_iterator_10aa {
        __map_iterator_10aa::new(__tree_0e2a::erase___tree_const_iterator_1824(
            &raw mut (*this).__tree_,
            __f.__i_,
            __l.__i_,
        ))
    }
}

impl map_usize_eb65 {
    #[inline]
    pub unsafe fn erase___map_const_iterator_078e(
        this: *mut Self,
        __f: __map_const_iterator_078e,
        __l: __map_const_iterator_078e,
    ) -> __map_iterator_ea85 {
        __map_iterator_ea85::new(__tree_ca2a::erase___tree_const_iterator_7fff(
            &raw mut (*this).__tree_,
            __f.__i_,
            __l.__i_,
        ))
    }
}

impl map_usize_83d6 {
    #[inline]
    pub unsafe fn erase___map_const_iterator_e184(
        this: *mut Self,
        __f: __map_const_iterator_e184,
        __l: __map_const_iterator_e184,
    ) -> __map_iterator_99a7 {
        __map_iterator_99a7::new(__tree_9fc5::erase___tree_const_iterator_0dae(
            &raw mut (*this).__tree_,
            __f.__i_,
            __l.__i_,
        ))
    }
}

impl map_i32_CaseClause_ptr {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __tree_c114::clear(&raw mut (*this).__tree_); }
}

impl map_pair_i32_String16_i32 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __tree_7a55::clear(&raw mut (*this).__tree_); }
}

impl map_usize_RangeStack {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __tree_0e2a::clear(&raw mut (*this).__tree_); }
}

impl map_usize_WasmCodePointer {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __tree_a883::clear(&raw mut (*this).__tree_); }
}

impl map_Vector_const_u32_40d0 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __tree_48ae::clear(&raw mut (*this).__tree_); }
}

impl map_b801 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __tree_22e9::clear(&raw mut (*this).__tree_); }
}

impl map_ValueNode_ptr_6f3b {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __tree_adf9::clear(&raw mut (*this).__tree_); }
}

impl map_ValueNode_ptr_2be6 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __tree_e27c::clear(&raw mut (*this).__tree_); }
}

impl map_String16_0b86 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __tree_9bbe::clear(&raw mut (*this).__tree_); }
}

impl map_String16_BreakpointInfo {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __tree_5132::clear(&raw mut (*this).__tree_); }
}

impl map_usize_eb65 {
    #[inline]
    pub unsafe fn merge_less_usize(this: *mut Self, __source: *mut Self) {
        rt::check!(op_eq_pair_const_usize_JitAllocation(Self::get_allocator(__source), Self::get_allocator(this)), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"map:1358: libc++ Hardening assertion __source.get_allocator() == get_allocator() failed: merging container with incompatible allocator\n".as_ptr()));
        __tree_ca2a::__node_handle_merge_unique_8a38(&raw mut (*this).__tree_, &raw mut (*__source).__tree_);
    }

    #[inline]
    pub unsafe fn swap(this: *mut Self, __m: *mut Self) {
        __tree_ca2a::swap(&raw mut (*this).__tree_, &raw mut (*__m).__tree_);
    }
}

impl map_40e3 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *const AstRawString) -> __map_iterator_1271 {
        __map_iterator_1271::new(__tree_a9f2::find_const_AstRawString_ptr(&raw mut (*this).__tree_, __k))
    }
}

impl map_7e33 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *const AstRawString) -> __map_iterator_4512 {
        __map_iterator_4512::new(__tree_b5e7::find_const_AstRawString_ptr(&raw mut (*this).__tree_, __k))
    }
}

impl map_void_ptr_ptr_u8_ptr {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *mut *const rt::c_void) -> __map_iterator_f981 {
        __map_iterator_f981::new(__tree_dd37::find_void_ptr_ptr(&raw mut (*this).__tree_, __k))
    }
}

impl map_f64_u32_less_f64_d453 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const f64) -> __map_iterator_5295 {
        __map_iterator_5295::new(__tree_8929::find_f64(&raw mut (*this).__tree_, __k))
    }
}

impl map_i32_6c5d {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const i32) -> __map_iterator_e269 {
        __map_iterator_e269::new(__tree_1444::find_i32(&raw mut (*this).__tree_, __k))
    }
}

impl map_i32_Segment {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const i32) -> __map_iterator_cf98 {
        __map_iterator_cf98::new(__tree_44c8::find_i32(&raw mut (*this).__tree_, __k))
    }
}

impl map_i32_i32_less_i32_9142 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const i32) -> __map_iterator_8192 {
        __map_iterator_8192::new___tree_iterator_730f(__tree_6390::find_i32(&raw mut (*this).__tree_, __k))
    }
}

impl map_i32_JumpInfo {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const i32) -> __map_iterator_4b52 {
        __map_iterator_4b52::new(__tree_108d::find_i32(&raw mut (*this).__tree_, __k))
    }
}

impl map_i32_324c {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const i32) -> __map_iterator_5e1c {
        __map_iterator_5e1c::new(__tree_e23b::find_i32(&raw mut (*this).__tree_, __k))
    }
}

impl map_i32_7ec7 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const i32) -> __map_iterator_57e9 {
        __map_iterator_57e9::new(__tree_bd99::find_i32(&raw mut (*this).__tree_, __k))
    }
}

impl map_i32_916d {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const i32) -> __map_iterator_4b45 {
        __map_iterator_4b45::new(__tree_e43e::find_i32(&raw mut (*this).__tree_, __k))
    }
}

impl map_i32_3f10 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const i32) -> __map_iterator_aa83 {
        __map_iterator_aa83::new(__tree_e626::find_i32(&raw mut (*this).__tree_, __k))
    }
}

impl map_i32_1478 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const i32) -> __map_iterator_489b {
        __map_iterator_489b::new(__tree_fa61::find_i32(&raw mut (*this).__tree_, __k))
    }
}

impl map_i32_2fe8 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const i32) -> __map_iterator_f038 {
        __map_iterator_f038::new(__tree_25a5::find_i32(&raw mut (*this).__tree_, __k))
    }
}

impl map_i32_ae10 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const i32) -> __map_iterator_0f06 {
        __map_iterator_0f06::new(__tree_9a19::find_i32(&raw mut (*this).__tree_, __k))
    }
}

impl map_i32_62c8 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const i32) -> __map_iterator_9c8f {
        __map_iterator_9c8f::new(__tree_1243::find_i32(&raw mut (*this).__tree_, __k))
    }
}

impl map_i32_5a35 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const i32) -> __map_iterator_6a1d {
        __map_iterator_6a1d::new(__tree_6ecd::find_i32(&raw mut (*this).__tree_, __k))
    }
}

impl map_i32_PerContextData {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const i32) -> __map_iterator_0e7c {
        __map_iterator_0e7c::new(__tree_a958::find_i32(&raw mut (*this).__tree_, __k))
    }
}

impl map_i32_V8InspectorSessionImpl_ptr {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const i32) -> __map_iterator_f789 {
        __map_iterator_f789::new(__tree_8a3e::find_i32(&raw mut (*this).__tree_, __k))
    }
}

impl map_isize_6e5c {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const isize) -> __map_iterator_9963 {
        __map_iterator_9963::new(__tree_495b::find_isize(&raw mut (*this).__tree_, __k))
    }
}

impl map_isize_9533 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const isize) -> __map_iterator_8b3f {
        __map_iterator_8b3f::new(__tree_d519::find_isize(&raw mut (*this).__tree_, __k))
    }
}

impl map_pair_i32_String16_f64 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const pair_i32_String16) -> __map_iterator_ecdc {
        __map_iterator_ecdc::new(__tree_51c6::find_pair_i32_String16(&raw mut (*this).__tree_, __k))
    }
}

impl map_pair_i32_String16_i32 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const pair_i32_String16) -> __map_iterator_c6bf {
        __map_iterator_c6bf::new(__tree_7a55::find_pair_i32_String16(&raw mut (*this).__tree_, __k))
    }
}

impl map_string_string {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const string) -> __map_iterator_5ad6 {
        __map_iterator_5ad6::__Cr_new___tree_iterator_98de_32ba5(__tree_2d39::find_string(
            &raw mut (*this).__tree_,
            __k,
        ))
    }
}

impl map_string_unique_ptr_Calendar {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const string) -> __map_iterator_5e4a {
        __map_iterator_5e4a::new___tree_iterator_678a(__tree_abb5::find_string(&raw mut (*this).__tree_, __k))
    }
}

impl map_string_41f4 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const string) -> __map_iterator_13b8 {
        __map_iterator_13b8::new___tree_iterator_f541(__tree_394d::find_string(&raw mut (*this).__tree_, __k))
    }
}

impl map_string_7210 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const string) -> __map_iterator_ec0b {
        __map_iterator_ec0b::new___tree_iterator_7c45(__tree_b65c::find_string(&raw mut (*this).__tree_, __k))
    }
}

impl map_string_OrderedStats {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const string) -> __map_iterator_ef54 {
        __map_iterator_ef54::new(__tree_6fc1::find_string(&raw mut (*this).__tree_, __k))
    }
}

impl map_string_PhaseStats {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const string) -> __map_iterator_c606 {
        __map_iterator_c606::new(__tree_d41f::find_string(&raw mut (*this).__tree_, __k))
    }
}

impl map_u32_string {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const u32) -> __map_iterator_ddf6 {
        __map_iterator_ddf6::new(__tree_cf6a::find_u32(&raw mut (*this).__tree_, __k))
    }
}

impl map_u32_vector_UniqueArray_i8 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const u32) -> __map_iterator_0cae {
        __map_iterator_0cae::new(__tree_1744::find_u32(&raw mut (*this).__tree_, __k))
    }
}

impl map_u32_4b6c {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const u32) -> __map_iterator_c685 {
        __map_iterator_c685::new(__tree_4d58::find_u32(&raw mut (*this).__tree_, __k))
    }
}

impl map_u32_7b37 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const u32) -> __Cr___map_iterator_1e81_41e81 {
        __Cr___map_iterator_1e81_41e81::new(__tree_f63c::find_u32(&raw mut (*this).__tree_, __k))
    }
}

impl map_u32_07c7 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const u32) -> __map_iterator_6750 {
        __map_iterator_6750::new(__tree_f9f2::find_u32(&raw mut (*this).__tree_, __k))
    }
}

impl map_u32_NameMap {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const u32) -> __map_iterator_680d {
        __map_iterator_680d::new(__tree_c4d6::find_u32(&raw mut (*this).__tree_, __k))
    }
}

impl map_u32_WireBytesRef {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const u32) -> __map_iterator_122f {
        __map_iterator_122f::new(__tree_ffef::find_u32(&raw mut (*this).__tree_, __k))
    }
}

impl map_usize_unique_ptr_AllocationNode {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const usize) -> __map_iterator_f005 {
        __map_iterator_f005::new(__tree_3988::find_usize(&raw mut (*this).__tree_, __k))
    }
}

impl map_usize_eb65 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const usize) -> __map_iterator_ea85 {
        __map_iterator_ea85::new(__tree_ca2a::find_usize(&raw mut (*this).__tree_, __k))
    }
}

impl map_usize_WasmCodePointer {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const usize) -> __map_iterator_61ad {
        __map_iterator_61ad::new(__tree_a883::find_usize(&raw mut (*this).__tree_, __k))
    }
}

impl map_usize_29e5 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const usize) -> __map_iterator_311d {
        __map_iterator_311d::new(__tree_733e::find_usize(&raw mut (*this).__tree_, __k))
    }
}

impl map_usize_1d63 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const usize) -> __map_iterator_8796 {
        __map_iterator_8796::new(__tree_7559::find_usize(&raw mut (*this).__tree_, __k))
    }
}

impl map_usize_4ac8 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const usize) -> __map_iterator_24ac {
        __map_iterator_24ac::new(__tree_dc92::find_usize(&raw mut (*this).__tree_, __k))
    }
}

impl map_Isolate_ptr_b792 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *mut Isolate) -> __map_iterator_d297 {
        __map_iterator_d297::new(__tree_c0e8::find_Isolate_ptr(&raw mut (*this).__tree_, __k))
    }
}

impl map_Vector_const_u32_40d0 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const Vector_const_u32) -> __map_iterator_3db5 {
        __map_iterator_3db5::new(__tree_48ae::find_Vector_const_u32(&raw mut (*this).__tree_, __k))
    }
}

impl map_Isolate_ptr_HeadAndTail {
    #[inline]
    pub unsafe fn find(
        this: *mut Self,
        __k: *const *mut crate::src::execution::isolate::Isolate,
    ) -> __map_iterator_10de {
        __map_iterator_10de::new___tree_iterator_317c(__tree_c97f::find_Isolate_ptr(&raw mut (*this).__tree_, __k))
    }
}

impl map_Label_ptr_vector_i32 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *mut Label) -> __map_iterator_9930 {
        __map_iterator_9930::new(__tree_72db::find_Label_ptr(&raw mut (*this).__tree_, __k))
    }
}

impl map_RootIndex_a9c6 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const RootIndex) -> __map_iterator_d85a {
        __map_iterator_d85a::new(__tree_10dd::find_RootIndex(&raw mut (*this).__tree_, __k))
    }
}

impl map_Tagged_Smi_u32_a618 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const Tagged_Smi) -> __map_iterator_d8a7 {
        __map_iterator_d8a7::new(__tree_4b89::find_Tagged_Smi(&raw mut (*this).__tree_, __k))
    }
}

impl map_Zone_ptr_usize {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *mut Zone) -> __map_iterator_89b5 {
        __map_iterator_89b5::new(__tree_7884::find_Zone_ptr(&raw mut (*this).__tree_, __k))
    }
}

impl map_ZoneObject_ptr_ba08 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *mut ZoneObject) -> __map_iterator_2743 {
        __map_iterator_2743::new(__tree_3773::find_ZoneObject_ptr(&raw mut (*this).__tree_, __k))
    }
}

impl map_MoveKey_Dummy_d057 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const MoveKey) -> __map_iterator_3d6b {
        __map_iterator_3d6b::new___tree_iterator_e836(__tree_44a0::find_MoveKey(&raw mut (*this).__tree_, __k))
    }
}

impl map_MoveKey_usize_5ca7 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const MoveKey) -> __map_iterator_0680 {
        __map_iterator_0680::new___tree_iterator_2e03(__tree_6abb::find_MoveKey(&raw mut (*this).__tree_, __k))
    }
}

impl map_Impl_ptr_e5d5 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *mut CodeAssemblerVariable_Impl) -> __map_iterator_9546 {
        __map_iterator_9546::new(__tree_5517::find_Impl_ptr(&raw mut (*this).__tree_, __k))
    }
}

impl map_Impl_ptr_Node_ptr_ImplComparator {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *mut CodeAssemblerVariable_Impl) -> __map_iterator_f568 {
        __map_iterator_f568::new(__tree_4858::find_Impl_ptr(&raw mut (*this).__tree_, __k))
    }
}

impl map_HeapObjectRef_8da3 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const HeapObjectRef) -> __map_iterator_6d94 {
        __map_iterator_6d94::new(__tree_c811::find_HeapObjectRef(&raw mut (*this).__tree_, __k))
    }
}

impl map_HeapObjectRef_9a85 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const HeapObjectRef) -> __map_iterator_7cb0 {
        __map_iterator_7cb0::new(__tree_533d::find_HeapObjectRef(&raw mut (*this).__tree_, __k))
    }
}

impl map_df5e {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *mut InstructionOperand) -> __map_iterator_0164 {
        __map_iterator_0164::new(__tree_7bd4::find_InstructionOperand_ptr(&raw mut (*this).__tree_, __k))
    }
}

impl map_8042 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const InstructionOperand) -> __map_iterator_6b02 {
        __map_iterator_6b02::new(__tree_766f::find_InstructionOperand(&raw mut (*this).__tree_, __k))
    }
}

impl map_b801 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const InstructionOperand) -> __map_iterator_4a0f {
        __map_iterator_4a0f::new(__tree_22e9::find_InstructionOperand(&raw mut (*this).__tree_, __k))
    }
}

impl map_Node_ptr_653b {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *mut Node) -> __map_iterator_e050 {
        __map_iterator_e050::new(__tree_60fd::find_Node_ptr(&raw mut (*this).__tree_, __k))
    }
}

impl map_RpoNumber_b94b {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const RpoNumber) -> __map_iterator_8809 {
        __map_iterator_8809::new(__tree_e066::find_RpoNumber(&raw mut (*this).__tree_, __k))
    }
}

impl map_RpoNumber_a069 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const RpoNumber) -> __map_iterator_13f5 {
        __map_iterator_13f5::new(__tree_dd27::find_RpoNumber(&raw mut (*this).__tree_, __k))
    }
}

impl map_0822 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *mut TopLevelLiveRange) -> __map_iterator_148e {
        __map_iterator_148e::new___tree_iterator_d060(__tree_b74c::find_TopLevelLiveRange_ptr(
            &raw mut (*this).__tree_,
            __k,
        ))
    }
}

impl map_44a7 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *mut TopLevelLiveRange) -> __map_iterator_d293 {
        __map_iterator_d293::new___tree_iterator_6c58(__tree_d122::find_TopLevelLiveRange_ptr(
            &raw mut (*this).__tree_,
            __k,
        ))
    }
}

impl map_d304 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *mut TopLevelLiveRange) -> __map_iterator_4b0a {
        __map_iterator_4b0a::new(__tree_ad24::find_TopLevelLiveRange_ptr(&raw mut (*this).__tree_, __k))
    }
}

impl map_OpIndex_5337 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const OpIndex) -> __map_iterator_1c6c {
        __map_iterator_1c6c::new(__tree_e08b::find_OpIndex(&raw mut (*this).__tree_, __k))
    }
}

impl map_f593 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *mut InlinedAllocation) -> __map_iterator_79a2 {
        __map_iterator_79a2::new(__tree_b11a::find_InlinedAllocation_ptr(&raw mut (*this).__tree_, __k))
    }
}

impl map_ValueNode_ptr_6f3b {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *mut ValueNode) -> __map_iterator_ca39 {
        __map_iterator_ca39::new(__tree_adf9::find_ValueNode_ptr(&raw mut (*this).__tree_, __k))
    }
}

impl map_ValueNode_ptr_2be6 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *mut ValueNode) -> __map_iterator_d93b {
        __map_iterator_d93b::new(__tree_e27c::find_ValueNode_ptr(&raw mut (*this).__tree_, __k))
    }
}

impl map_Capture_ptr_77e5 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *mut Capture) -> __map_iterator_f1e4 {
        __map_iterator_f1e4::new(__tree_8b25::find_Capture_ptr(&raw mut (*this).__tree_, __k))
    }
}

impl map_Capture_ptr_3de9 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *mut Capture) -> __map_iterator_f1e4 {
        __map_iterator_f1e4::new(__tree_5bbe::find_Capture_ptr(&raw mut (*this).__tree_, __k))
    }
}

impl map_Capture_ptr_8f80 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *mut Capture) -> __map_iterator_f1e4 {
        __map_iterator_f1e4::new(__tree_d276::find_Capture_ptr(&raw mut (*this).__tree_, __k))
    }
}

impl map_Capture_ptr_2ae9 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *mut Capture) -> __map_iterator_f1e4 {
        __map_iterator_f1e4::new(__tree_bbbf::find_Capture_ptr(&raw mut (*this).__tree_, __k))
    }
}

impl map_Key_20a9 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const NativeModuleCache_Key) -> __map_iterator_c526 {
        __map_iterator_c526::new(__tree_697a::find_Key(&raw mut (*this).__tree_, __k))
    }
}

impl map_String16_0b86 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const String16) -> __map_iterator_183c {
        __map_iterator_183c::new(__tree_9bbe::find_String16(&raw mut (*this).__tree_, __k))
    }
}

impl map_String16_BreakpointInfo {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const String16) -> __map_iterator_1bb1 {
        __map_iterator_1bb1::new(__tree_5132::find_String16(&raw mut (*this).__tree_, __k))
    }
}

impl map_void_ptr_HeadAndTail {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *mut rt::c_void) -> __map_iterator_2b9f {
        __map_iterator_2b9f::new___tree_iterator_b17b(__tree_082f::find_void_ptr(&raw mut (*this).__tree_, __k))
    }
}

impl map_i32_CaseClause_ptr {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const i32) -> __map_const_iterator_ac2a {
        __map_const_iterator_ac2a::new(__tree_c114::find_i32(&raw const (*this).__tree_, __k))
    }
}

impl map_i32_Handle_Script {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const i32) -> __map_const_iterator_fd8a {
        __map_const_iterator_fd8a::new(__tree_42da::find_i32(&raw const (*this).__tree_, __k))
    }
}

impl map_i32_3f10 {
    #[inline]
    pub unsafe fn find_const(this: *const Self, __k: *const i32) -> __map_const_iterator_937a {
        __map_const_iterator_937a::new(__tree_e626::find_i32_const(&raw const (*this).__tree_, __k))
    }
}

impl map_i32_2cce {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const i32) -> __map_const_iterator_09a6 {
        __map_const_iterator_09a6::new___tree_const_iterator_58f6(__tree_e423::find_i32_const(
            &raw const (*this).__tree_,
            __k,
        ))
    }
}

impl map_isize_6e5c {
    #[inline]
    pub unsafe fn find_const(this: *const Self, __k: *const isize) -> __map_const_iterator_407a {
        __map_const_iterator_407a::new(__tree_495b::find_isize_const(&raw const (*this).__tree_, __k))
    }
}

impl map_pair_isize_isize_i32 {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const pair_isize_isize) -> __map_const_iterator_8184 {
        __map_const_iterator_8184::new(__tree_3d9c::find_pair_isize_isize_const(&raw const (*this).__tree_, __k))
    }
}

impl map_pair_usize_usize_bool {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const pair_usize_usize) -> __map_const_iterator_2991 {
        __map_const_iterator_2991::new(__tree_4a9c::find_pair_usize_usize(&raw const (*this).__tree_, __k))
    }
}

impl map_b2f2 {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const pair_Node_ptr_usize) -> __map_const_iterator_ed8c {
        __map_const_iterator_ed8c::new(__tree_bccf::find_pair_Node_ptr_usize_const(&raw const (*this).__tree_, __k))
    }
}

impl map_f200 {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const pair_Node_ptr_usize) -> __map_const_iterator_4167 {
        __map_const_iterator_4167::new(__tree_23e5::find_pair_Node_ptr_usize_const(&raw const (*this).__tree_, __k))
    }
}

impl map_acea {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const tuple_SlotKind_i32_const_void_ptr) -> __map_const_iterator_6682 {
        __map_const_iterator_6682::new(__tree_2817::find_955d(&raw const (*this).__tree_, __k))
    }
}

impl map_u8_u8 {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const u8) -> __map_const_iterator_3a5f {
        __map_const_iterator_3a5f::new(__tree_cc9d::find_u8(&raw const (*this).__tree_, __k))
    }
}

impl map_u32_vector_pair_u32_u8 {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const u32) -> __map_const_iterator_36ab {
        __map_const_iterator_36ab::new(__tree_6128::find_u32(&raw const (*this).__tree_, __k))
    }
}

impl map_u32_8547 {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const u32) -> __map_const_iterator_a406 {
        __map_const_iterator_a406::new(__tree_d40f::find_u32(&raw const (*this).__tree_, __k))
    }
}

impl map_u32_2fd9 {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const u32) -> __map_const_iterator_8281 {
        __map_const_iterator_8281::new___tree_const_iterator_3291(__tree_3bfc::find_u32_const(
            &raw const (*this).__tree_,
            __k,
        ))
    }
}

impl CompilationPriorities {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const u32) -> __map_const_iterator_66d9 {
        __map_const_iterator_66d9::new(__tree_dc5d::find_u32(&raw const (*this).__tree_, __k))
    }
}

impl map_b801 {
    #[inline]
    pub unsafe fn find_const(this: *const Self, __k: *const InstructionOperand) -> __map_const_iterator_7a7e {
        __map_const_iterator_7a7e::new(__tree_22e9::find_InstructionOperand_const(&raw const (*this).__tree_, __k))
    }
}

impl map_Node_ptr_30b0 {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const *mut Node) -> __map_const_iterator_ce21 {
        __map_const_iterator_ce21::new(__tree_d801::find_Node_ptr(&raw const (*this).__tree_, __k))
    }
}

impl map_Node_ptr_529c {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const *mut Node) -> __map_const_iterator_75f7 {
        __map_const_iterator_75f7::new___tree_const_iterator_90fb(__tree_b651::find_Node_ptr_const(
            &raw const (*this).__tree_,
            __k,
        ))
    }
}

impl map_Node_ptr_06b6 {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const *mut Node) -> __map_const_iterator_2c4c {
        __map_const_iterator_2c4c::new(__tree_52ea::find_Node_ptr(&raw const (*this).__tree_, __k))
    }
}

impl map_Node_ptr_63ab {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const *mut Node) -> __map_const_iterator_34de {
        __map_const_iterator_34de::new___tree_const_iterator_ec29(__tree_6b46::find_Node_ptr_const(
            &raw const (*this).__tree_,
            __k,
        ))
    }
}

impl map_Node_ptr_f90f {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const *mut Node) -> __map_const_iterator_94d5 {
        __map_const_iterator_94d5::new___tree_const_iterator_eebf(__tree_1115::find_Node_ptr_const(
            &raw const (*this).__tree_,
            __k,
        ))
    }
}

impl map_Variable_1886 {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const Variable) -> __map_const_iterator_bd98 {
        __map_const_iterator_bd98::new___tree_const_iterator_127a(__tree_af6c::find_Variable_const(
            &raw const (*this).__tree_,
            __k,
        ))
    }
}

impl map_const_string_MeasureUnit_less {
    #[inline]
    pub unsafe fn find_string_view_less_0(this: *mut Self, __k: *const string_view) -> __map_iterator_9f29 {
        __map_iterator_9f29::new(__tree_315e::find_string_view(&raw mut (*this).__tree_, __k))
    }
}

impl map_string_string {
    #[inline]
    pub unsafe fn find_i8_array_less_string_0(this: *mut Self, __k: *const [i8; 3]) -> __map_iterator_5ad6 {
        __map_iterator_5ad6::__Cr_new___tree_iterator_98de_32ba5(__tree_2d39::find_i8_array(
            &raw mut (*this).__tree_,
            __k,
        ))
    }
}

impl map_const_string_const_string_less {
    #[inline]
    pub unsafe fn find_string_view_less_0(this: *const Self, __k: *const string_view) -> __map_const_iterator_2ba0 {
        __map_const_iterator_2ba0::new(__tree_9077::find_string_view(&raw const (*this).__tree_, __k))
    }
}

impl map_OpIndex_usize_9cb4 {
    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const OpIndex) -> usize {
        __tree_141c::__count_unique_OpIndex(&raw const (*this).__tree_, __k)
    }
}

impl map_i32_CaseClause_ptr {
    #[inline]
    pub unsafe fn contains(this: *const Self, __k: *const i32) -> bool {
        op_ne___map_const_iterator_ac2a_ref(Self::find(this, __k), Self::end(this))
    }
}

impl map_void_ptr_ptr_u8_ptr {
    #[inline]
    pub unsafe fn lower_bound(this: *mut Self, __k: *const *mut *const rt::c_void) -> __map_iterator_f981 {
        __map_iterator_f981::new(__tree_dd37::__lower_bound_unique_void_ptr_ptr(&raw mut (*this).__tree_, __k))
    }
}

impl map_i32_i32_less_i32_9142 {
    #[inline]
    pub unsafe fn lower_bound(this: *mut Self, __k: *const i32) -> __map_iterator_8192 {
        __map_iterator_8192::new___tree_iterator_730f(__tree_6390::__lower_bound_unique_i32(
            &raw mut (*this).__tree_,
            __k,
        ))
    }
}

impl map_usize_eb65 {
    #[inline]
    pub unsafe fn lower_bound(this: *mut Self, __k: *const usize) -> __map_iterator_ea85 {
        __map_iterator_ea85::new(__tree_ca2a::__lower_bound_unique_usize(&raw mut (*this).__tree_, __k))
    }
}

impl map_Key_20a9 {
    #[inline]
    pub unsafe fn lower_bound(this: *mut Self, __k: *const NativeModuleCache_Key) -> __map_iterator_c526 {
        __map_iterator_c526::new(__tree_697a::__lower_bound_unique_Key(&raw mut (*this).__tree_, __k))
    }
}

impl map_i32_i32_less_i32_9142 {
    #[inline]
    pub unsafe fn lower_bound_const(this: *const Self, __k: *const i32) -> __map_const_iterator_7d36 {
        __map_const_iterator_7d36::new___tree_const_iterator_5da7(__tree_6390::__lower_bound_unique_i32_const(
            &raw const (*this).__tree_,
            __k,
        ))
    }
}

impl map_usize_usize {
    #[inline]
    pub unsafe fn lower_bound(this: *const Self, __k: *const usize) -> __map_const_iterator_5da6 {
        __map_const_iterator_5da6::new___tree_const_iterator_85c9(__tree_e684::__lower_bound_unique_usize(
            &raw const (*this).__tree_,
            __k,
        ))
    }
}

impl map_i32_i32 {
    #[inline]
    pub unsafe fn upper_bound(this: *mut Self, __k: *const i32) -> __map_iterator_8192 {
        __map_iterator_8192::new___tree_iterator_730f(__tree_b4ae::__upper_bound_unique_i32(
            &raw mut (*this).__tree_,
            __k,
        ))
    }
}

impl map_i32_i32_less_i32_9142 {
    #[inline]
    pub unsafe fn upper_bound(this: *mut Self, __k: *const i32) -> __map_iterator_8192 {
        __map_iterator_8192::new___tree_iterator_730f(__tree_6390::__upper_bound_unique_i32(
            &raw mut (*this).__tree_,
            __k,
        ))
    }
}

impl map_usize_unique_ptr_WasmCode {
    #[inline]
    pub unsafe fn upper_bound(this: *mut Self, __k: *const usize) -> __map_iterator_cdfd {
        __map_iterator_cdfd::new(__tree_4dd3::__upper_bound_unique_usize(&raw mut (*this).__tree_, __k))
    }
}

impl map_usize_RangeStack {
    #[inline]
    pub unsafe fn upper_bound(this: *mut Self, __k: *const usize) -> __map_iterator_10aa {
        __map_iterator_10aa::new(__tree_0e2a::__upper_bound_unique_usize(&raw mut (*this).__tree_, __k))
    }
}

impl map_usize_eb65 {
    #[inline]
    pub unsafe fn upper_bound(this: *mut Self, __k: *const usize) -> __map_iterator_ea85 {
        __map_iterator_ea85::new(__tree_ca2a::__upper_bound_unique_usize(&raw mut (*this).__tree_, __k))
    }
}

impl map_usize_83d6 {
    #[inline]
    pub unsafe fn upper_bound(this: *mut Self, __k: *const usize) -> __map_iterator_99a7 {
        __map_iterator_99a7::new(__tree_9fc5::__upper_bound_unique_usize(&raw mut (*this).__tree_, __k))
    }
}

impl map_const_u8_ptr_15b2 {
    #[inline]
    pub unsafe fn upper_bound(this: *const Self, __k: *const *const u8) -> __map_const_iterator_ad15 {
        __map_const_iterator_ad15::new(__tree_f258::__upper_bound_unique_const_u8_ptr(&raw const (*this).__tree_, __k))
    }
}

impl map_i32_i32_less_i32_9142 {
    #[inline]
    pub unsafe fn upper_bound_const(this: *const Self, __k: *const i32) -> __map_const_iterator_7d36 {
        __map_const_iterator_7d36::new___tree_const_iterator_5da7(__tree_6390::__upper_bound_unique_i32_const(
            &raw const (*this).__tree_,
            __k,
        ))
    }
}

impl map_u32_u32 {
    #[inline]
    pub unsafe fn upper_bound_const(this: *const Self, __k: *const u32) -> __map_const_iterator_60b9 {
        __map_const_iterator_60b9::new(__tree_32b9::__upper_bound_unique_u32_const(&raw const (*this).__tree_, __k))
    }
}

impl map_usize_6abe {
    #[inline]
    pub unsafe fn upper_bound(this: *const Self, __k: *const usize) -> __map_const_iterator_a240 {
        __map_const_iterator_a240::new(__tree_a9e4::__upper_bound_unique_usize(&raw const (*this).__tree_, __k))
    }
}

impl map_usize_usize {
    #[inline]
    pub unsafe fn upper_bound(this: *const Self, __k: *const usize) -> __map_const_iterator_5da6 {
        __map_const_iterator_5da6::new___tree_const_iterator_85c9(__tree_e684::__upper_bound_unique_usize(
            &raw const (*this).__tree_,
            __k,
        ))
    }
}

impl map_usize_eb65 {
    #[inline]
    pub unsafe fn upper_bound_const(this: *const Self, __k: *const usize) -> __map_const_iterator_078e {
        __map_const_iterator_078e::new___tree_const_iterator_7fff(__tree_ca2a::__upper_bound_unique_usize_const(
            &raw const (*this).__tree_,
            __k,
        ))
    }
}

impl map_usize_83d6 {
    #[inline]
    pub unsafe fn upper_bound_const(this: *const Self, __k: *const usize) -> __map_const_iterator_e184 {
        __map_const_iterator_e184::new___tree_const_iterator_0dae(__tree_9fc5::__upper_bound_unique_usize_const(
            &raw const (*this).__tree_,
            __k,
        ))
    }
}

impl map_usize_WasmCode_ptr {
    #[inline]
    pub unsafe fn upper_bound(this: *const Self, __k: *const usize) -> __map_const_iterator_9acb {
        __map_const_iterator_9acb::new___tree_const_iterator_dbcb(__tree_f2f9::__upper_bound_unique_usize(
            &raw const (*this).__tree_,
            __k,
        ))
    }
}

impl map_f64_u32_less_f64_d453 {
    pub unsafe fn op_index(this: *mut Self, __k: *const f64) -> *mut u32 {
        &raw mut (*__tree_iterator_3062::op_arrow(
            &__tree_8929::__emplace_unique_358e(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_f64_ref(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_i32_Segment {
    pub unsafe fn op_index(this: *mut Self, __k: *const i32) -> *mut Stack_Segment {
        &raw mut (*__tree_iterator_50e4::op_arrow(
            &__tree_44c8::__emplace_unique_f8c4(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_i32_ref_i32_ref_1154_3ff6e(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_i32_i32_less_i32_9142 {
    pub unsafe fn op_index(this: *mut Self, __k: *const i32) -> *mut i32 {
        &raw mut (*__tree_iterator_730f::op_arrow(
            &__tree_6390::__emplace_unique_7d92(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_i32_ref_i32_ref_1154_3ff6e(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_i32_unordered_set_i32 {
    pub unsafe fn op_index(this: *mut Self, __k: *const i32) -> *mut unordered_set_i32 {
        &raw mut (*__tree_iterator_be99::op_arrow(
            &__tree_d3a3::__emplace_unique_676c(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_i32_ref_i32_ref_1154_3ff6e(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_i32_JumpInfo {
    pub unsafe fn op_index(this: *mut Self, __k: *const i32) -> *mut JumpOptimizationInfo_JumpInfo {
        &raw mut (*__tree_iterator_f3ff::op_arrow(
            &__tree_108d::__emplace_unique_7a85(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_i32_ref_i32_ref_1154_3ff6e(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_i32_324c {
    pub unsafe fn op_index(this: *mut Self, __k: *const i32) -> *mut *mut ZoneMap_i32_BasicBlock_ptr {
        &raw mut (*__tree_iterator_8018::op_arrow(
            &__tree_e23b::__emplace_unique_ccdd(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_i32_ref_i32_ref_1154_3ff6e(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_i32_916d {
    pub unsafe fn op_index(this: *mut Self, __k: *const i32) -> *mut *mut BytecodeGraphBuilder_Environment {
        &raw mut (*__tree_iterator_b9ff::op_arrow(
            &__tree_e43e::__emplace_unique_8fc5(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_i32_ref_i32_ref_1154_3ff6e(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_i32_PerContextData {
    pub unsafe fn op_index(this: *mut Self, __k: *const i32) -> *mut V8ConsoleMessageStorage_PerContextData {
        &raw mut (*__tree_iterator_e942::op_arrow(
            &__tree_a958::__emplace_unique_a4cb(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_i32_ref_i32_ref_1154_3ff6e(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_i32_V8InspectorSessionImpl_ptr {
    pub unsafe fn op_index(this: *mut Self, __k: *const i32) -> *mut *mut V8InspectorSessionImpl {
        &raw mut (*__tree_iterator_fc90::op_arrow(
            &__tree_8a3e::__emplace_unique_69d8(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_i32_ref_i32_ref_1154_3ff6e(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_pair_usize_usize_u32 {
    pub unsafe fn __Cr_op_index_pair_usize_usize_ref_98668(this: *mut Self, __k: *const pair_usize_usize) -> *mut u32 {
        &raw mut (*__tree_iterator_a2d6::op_arrow(
            &__tree_c9f0::__emplace_unique_6016(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_pair_usize_usize_ref(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_string_pair_usize_usize {
    pub unsafe fn op_index(this: *mut Self, __k: *const string) -> *mut pair_usize_usize {
        &raw mut (*__tree_iterator_fd13::op_arrow(
            &__tree_d895::__emplace_unique_5db1(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_string_ref(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_string_unique_ptr_Calendar {
    pub unsafe fn op_index(this: *mut Self, __k: *const string) -> *mut unique_ptr_Calendar {
        &raw mut (*__tree_iterator_678a::op_arrow(
            &__tree_abb5::__emplace_unique_fa73(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_string_ref(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_string_41f4 {
    pub unsafe fn op_index(this: *mut Self, __k: *const string) -> *mut unique_ptr_DateTimePatternGenerator {
        &raw mut (*__tree_iterator_f541::op_arrow(
            &__tree_394d::__emplace_unique_7e5a(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_string_ref(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_string_7210 {
    pub unsafe fn op_index(this: *mut Self, __k: *const string) -> *mut unique_ptr_SimpleDateFormat {
        &raw mut (*__tree_iterator_7c45::op_arrow(
            &__tree_b65c::__emplace_unique_aacc(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_string_ref(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_string_usize {
    pub unsafe fn __Cr_op_index_string_ref_8ef5c(this: *mut Self, __k: *const string) -> *mut usize {
        &raw mut (*__tree_iterator_846b::__Cr_op_arrow_const_beb53(
            &__tree_6eee::__emplace_unique_fe02(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_string_ref(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_u32_string {
    pub unsafe fn op_index(this: *mut Self, __k: *const u32) -> *mut string {
        &raw mut (*__tree_iterator_2329::op_arrow(
            &__tree_cf6a::__emplace_unique_8064(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_u32_ref(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_u32_vector_pair_u32_u8 {
    pub unsafe fn op_index(this: *mut Self, __k: *const u32) -> *mut vector_pair_u32_u8 {
        &raw mut (*__tree_iterator_273c::op_arrow(
            &__tree_6128::__emplace_unique_f616(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_u32_ref(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_u32_8547 {
    pub unsafe fn op_index(this: *mut Self, __k: *const u32) -> *mut vector_pair_u32_CallTargetVector {
        &raw mut (*__tree_iterator_faa4::op_arrow(
            &__tree_d40f::__emplace_unique_5881(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_u32_ref(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_u32_u32 {
    pub unsafe fn __Cr_op_index_u32_ref_69cb0(this: *mut Self, __k: *const u32) -> *mut u32 {
        &raw mut (*__tree_iterator_ce59::op_arrow(
            &__tree_32b9::__emplace_unique_5dc0(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_u32_ref(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_usize_u32 {
    pub unsafe fn op_index(this: *mut Self, __k: *const usize) -> *mut u32 {
        &raw mut (*__tree_iterator_e9f8::op_arrow(
            &__tree_0adf::__emplace_unique_9f58(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_usize_ref_usize_ref_1154_19b4e(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_Isolate_ptr_b792 {
    pub unsafe fn op_index(this: *mut Self, __k: *const *mut Isolate) -> *mut shared_ptr_DefaultForegroundTaskRunner {
        &raw mut (*__tree_iterator_5bfd::op_arrow(
            &__tree_c0e8::__emplace_unique_2b65(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_Isolate_ptr_ref_Isolate_ptr_ref_1154_59bd3(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl WasmCompileControlsMap {
    pub unsafe fn op_index(this: *mut Self, __k: *const *mut Isolate) -> *mut WasmCompileControls {
        &raw mut (*__tree_iterator_ba7b::op_arrow(
            &__tree_a276::__emplace_unique_76fe(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_Isolate_ptr_ref_Isolate_ptr_ref_1154_59bd3(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_Label_ptr_vector_i32 {
    pub unsafe fn op_index(this: *mut Self, __k: *const *mut Label) -> *mut vector_i32 {
        &raw mut (*__tree_iterator_db61::op_arrow(
            &__tree_72db::__emplace_unique_77b6(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_Label_ptr_ref(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_Tagged_Smi_u32_a618 {
    pub unsafe fn op_index(this: *mut Self, __k: *const Tagged_Smi) -> *mut u32 {
        &raw mut (*__tree_iterator_26cf::op_arrow(
            &__tree_4b89::__emplace_unique_7402(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_Tagged_Smi_ref(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_BasicBlock_ptr_1fcb {
    pub unsafe fn op_index(this: *mut Self, __k: *const *mut BasicBlock) -> *mut *mut Node {
        &raw mut (*__tree_iterator_9571::op_arrow(
            &__tree_a94c::__emplace_unique_73f9(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_BasicBlock_ptr_ref_BasicBlock_ptr_ref_1154_9effe(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_Impl_ptr_e5d5 {
    pub unsafe fn op_index(
        this: *mut Self,
        __k: *const *mut CodeAssemblerVariable_Impl,
    ) -> *mut __Cr_vector_Node_ptr_6063a {
        &raw mut (*__tree_iterator_6f39::op_arrow(
            &__tree_5517::__emplace_unique_a45e(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_Impl_ptr_ref(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_Impl_ptr_Node_ptr_ImplComparator {
    pub unsafe fn op_index(this: *mut Self, __k: *const *mut CodeAssemblerVariable_Impl) -> *mut *mut Node {
        &raw mut (*__tree_iterator_bb2d::op_arrow(
            &__tree_4858::__emplace_unique_39ec(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_Impl_ptr_ref(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_b801 {
    pub unsafe fn op_index(this: *mut Self, __k: *const InstructionOperand) -> *mut *mut Assessment {
        &raw mut (*__tree_iterator_02cb::op_arrow(
            &__tree_22e9::__emplace_unique_1746(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_InstructionOperand_ref(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_Node_ptr_30b0 {
    pub unsafe fn op_index(this: *mut Self, __k: *const *mut Node) -> *mut ZoneCompactSet_MapRef {
        &raw mut (*__tree_iterator_85ef::op_arrow(
            &__tree_d801::__emplace_unique_10c2(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_Node_ptr_ref(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_Node_ptr_06b6 {
    pub unsafe fn op_index(this: *mut Self, __k: *const *mut Node) -> *mut LoadElimination_FieldInfo {
        &raw mut (*__tree_iterator_e97e::op_arrow(
            &__tree_52ea::__emplace_unique_e2f4(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_Node_ptr_ref(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_RpoNumber_b94b {
    pub unsafe fn __Cr_op_index_RpoNumber_ref_d9301(
        this: *mut Self,
        __k: *const RpoNumber,
    ) -> *mut *mut BlockAssessments {
        &raw mut (*__tree_iterator_0e90::op_arrow(
            &__tree_e066::__emplace_unique_9b00(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_RpoNumber_ref(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_OpIndex_usize_9cb4 {
    pub unsafe fn op_index(this: *mut Self, __k: *const OpIndex) -> *mut usize {
        &raw mut (*__tree_iterator_6757::op_arrow(
            &__tree_141c::__emplace_unique_82d9(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_OpIndex_ref(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_OpIndex_5337 {
    pub unsafe fn op_index(this: *mut Self, __k: *const OpIndex) -> *mut SmallMap_map_OpIndex_OpIndex_4_equal_key {
        &raw mut (*__tree_iterator_96fd::op_arrow(
            &__tree_e08b::__emplace_unique_f21e(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_OpIndex_ref(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_OpIndex_OpIndex {
    pub unsafe fn op_index(this: *mut Self, __k: *const OpIndex) -> *mut OpIndex {
        &raw mut (*__tree_iterator_3734::op_arrow(
            &__tree_7e15::__emplace_unique_c4b2(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_OpIndex_ref(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_String16_0b86 {
    pub unsafe fn op_index(this: *mut Self, __k: *const String16) -> *mut unique_ptr_DisassemblyCollectorImpl {
        &raw mut (*__tree_iterator_ff84::op_arrow(
            &__tree_9bbe::__emplace_unique_5e26(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_String16_ref(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_String16_BreakpointInfo {
    pub unsafe fn op_index(this: *mut Self, __k: *const String16) -> *mut V8DebuggerAgentImpl_BreakpointInfo {
        &raw mut (*__tree_iterator_48e7::op_arrow(
            &__tree_5132::__emplace_unique_d98d(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_String16_ref(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_const_string_MeasureUnit_less {
    pub unsafe fn op_index(this: *mut Self, __k: *const string) -> *mut MeasureUnit {
        &raw mut (*__tree_iterator_3d01::op_arrow(
            &__tree_315e::__emplace_unique_e50d(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_const_string(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_i32_i32 {
    pub unsafe fn __Cr_op_index_i32_ref_9c362(this: *mut Self, __k: *mut i32) -> *mut i32 {
        &raw mut (*__tree_iterator_730f::op_arrow(
            &__tree_b4ae::__emplace_unique_9a3a(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_i32(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_i32_Handle_Script {
    pub unsafe fn op_index(this: *mut Self, __k: *mut i32) -> *mut Handle_Script {
        &raw mut (*__tree_iterator_d90d::op_arrow(
            &__tree_42da::__emplace_unique_8661(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_i32(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_i32_3f10 {
    pub unsafe fn op_index(this: *mut Self, __k: *mut i32) -> *mut *mut InductionVariable {
        &raw mut (*__tree_iterator_d127::op_arrow(
            &__tree_e626::__emplace_unique_7764(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_i32(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_pair_i32_String16_i32 {
    pub unsafe fn op_index(this: *mut Self, __k: *mut pair_i32_String16) -> *mut i32 {
        &raw mut (*__tree_iterator_9e58::op_arrow(
            &__tree_7a55::__emplace_unique_e7e0(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_pair_i32_String16(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_pair_usize_usize_u32 {
    pub unsafe fn __Cr_op_index_pair_usize_usize_ref_39a35(this: *mut Self, __k: *mut pair_usize_usize) -> *mut u32 {
        &raw mut (*__tree_iterator_a2d6::op_arrow(
            &__tree_c9f0::__emplace_unique_6b7a(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_pair_usize_usize(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_u32_bool_962b {
    pub unsafe fn op_index(this: *mut Self, __k: *mut u32) -> *mut bool {
        &raw mut (*__tree_iterator_398c::op_arrow(
            &__tree_a684::__emplace_unique_e5ae(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_u32(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_u32_4b6c {
    pub unsafe fn op_index(this: *mut Self, __k: *mut u32) -> *mut Vector_InliningTree_ptr {
        &raw mut (*__tree_iterator_5dd4::op_arrow(
            &__tree_4d58::__emplace_unique_7c99(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_u32(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_u32_7b37 {
    pub unsafe fn op_index(this: *mut Self, __k: *mut u32) -> *mut *mut NodeObservation {
        &raw mut (*__tree_iterator_f943::op_arrow(
            &__tree_f63c::__emplace_unique_9fd9(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_u32(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_RpoNumber_b94b {
    pub unsafe fn __Cr_op_index_RpoNumber_ref_69cb5(
        this: *mut Self,
        __k: *mut RpoNumber,
    ) -> *mut *mut BlockAssessments {
        &raw mut (*__tree_iterator_0e90::op_arrow(
            &__tree_e066::__emplace_unique_7308(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut forward_as_tuple_RpoNumber(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl WasmCompileControlsMap {
    pub unsafe fn at(this: *mut Self, __k: *const *mut Isolate) -> *mut WasmCompileControls {
        let mut parts = __tree_a276::__find_equal_Isolate_ptr(&raw mut (*this).__tree_, __k);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*child).is_null() {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"map::at:  key not found".as_ptr());
        }
        &raw mut (*__tree_node_adf4::__get_value(__static_fancy_pointer_cast_ffab(*child))).second
    }
}

impl map_i32_i32_less_i32_9142 {
    pub unsafe fn at(this: *const Self, __k: *const i32) -> *const i32 {
        let mut parts = __tree_6390::__find_equal_i32_const(&raw const (*this).__tree_, __k);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*child).is_null() {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"map::at:  key not found".as_ptr());
        }
        &raw const (*__tree_node___value_type_i32_i32_void_ptr::__get_value(__static_fancy_pointer_cast_26c9(*child)))
            .second
    }
}

#[inline]
pub unsafe fn op_eq_Node_ptr_630d(__x: *const map_Node_ptr_30b0, __y: *const map_Node_ptr_30b0) -> bool {
    map_Node_ptr_30b0::size(__x) == map_Node_ptr_30b0::size(__y)
        && equal_89ea(
            map_Node_ptr_30b0::begin_const(__x),
            map_Node_ptr_30b0::end(__x),
            map_Node_ptr_30b0::begin_const(__y),
        )
}

#[inline]
pub unsafe fn op_eq_Node_ptr_f5e4(__x: *const map_Node_ptr_06b6, __y: *const map_Node_ptr_06b6) -> bool {
    map_Node_ptr_06b6::size(__x) == map_Node_ptr_06b6::size(__y)
        && equal_647f(
            map_Node_ptr_06b6::begin_const(__x),
            map_Node_ptr_06b6::end(__x),
            map_Node_ptr_06b6::begin_const(__y),
        )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct multimap_c7b2 {
    pub __tree_: __tree_b5e7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct multimap_f64_unique_ptr_Task {
    pub __tree_: __tree_4209,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct multimap_usize_i32 {
    pub __tree_: __tree_9db1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct multimap_usize_CodeEntryMapInfo {
    pub __tree_: __tree_203a,
}

impl multimap_f64_unique_ptr_Task {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_4209::ctor(&raw mut (*this).__tree_, __map_value_compare_f64_6a9c::new(rt::zeroed!(less_f64)));
    }
}

impl multimap_usize_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_9db1::ctor(&raw mut (*this).__tree_, __map_value_compare_usize_76fd::new(rt::zeroed!(less_usize)));
    }
}

impl multimap_usize_CodeEntryMapInfo {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_203a::ctor(&raw mut (*this).__tree_, __map_value_compare_usize_564f::new(rt::zeroed!(less_usize)));
    }
}

impl multimap_c7b2 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        __comp: SourceTextModuleDescriptor_AstRawStringComparer,
        __a: ZoneAllocator_523c,
    ) {
        __tree_b5e7::ctor(&raw mut (*this).__tree_, __map_value_compare_c6e9::new(__comp), __a);
    }
}

impl multimap_f64_unique_ptr_Task {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_4209::dtor(&raw mut (*this).__tree_); }
}

impl multimap_usize_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_9db1::dtor(&raw mut (*this).__tree_); }
}

impl multimap_usize_CodeEntryMapInfo {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_203a::dtor(&raw mut (*this).__tree_); }
}

impl multimap_c7b2 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_4512 {
        __map_iterator_4512::new(__tree_b5e7::begin(&raw mut (*this).__tree_))
    }
}

impl multimap_f64_unique_ptr_Task {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_6fe5 {
        __map_iterator_6fe5::new(__tree_4209::begin(&raw mut (*this).__tree_))
    }
}

impl multimap_usize_i32 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_0168 {
        __map_iterator_0168::new(__tree_9db1::begin(&raw mut (*this).__tree_))
    }
}

impl multimap_usize_CodeEntryMapInfo {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_3409 {
        __map_iterator_3409::new(__tree_203a::begin(&raw mut (*this).__tree_))
    }
}

impl multimap_c7b2 {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __map_const_iterator_e014 {
        __map_const_iterator_e014::new(__tree_b5e7::begin_const(&raw const (*this).__tree_))
    }
}

impl multimap_usize_CodeEntryMapInfo {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __map_const_iterator_e3c1 {
        __map_const_iterator_e3c1::new___tree_const_iterator_e979(__tree_203a::begin_const(&raw const (*this).__tree_))
    }
}

impl multimap_c7b2 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_4512 {
        __map_iterator_4512::new(__tree_b5e7::end(&raw mut (*this).__tree_))
    }
}

impl multimap_usize_i32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_0168 {
        __map_iterator_0168::new(__tree_9db1::end(&raw mut (*this).__tree_))
    }
}

impl multimap_usize_CodeEntryMapInfo {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_3409 {
        __map_iterator_3409::new(__tree_203a::end(&raw mut (*this).__tree_))
    }
}

impl multimap_c7b2 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __map_const_iterator_e014 {
        __map_const_iterator_e014::new(__tree_b5e7::end_const(&raw const (*this).__tree_))
    }
}

impl multimap_usize_CodeEntryMapInfo {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __map_const_iterator_e3c1 {
        __map_const_iterator_e3c1::new___tree_const_iterator_e979(__tree_203a::end_const(&raw const (*this).__tree_))
    }
}

impl multimap_f64_unique_ptr_Task {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __tree_4209::size(&raw const (*this).__tree_) == 0 }
}

impl multimap_usize_i32 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __tree_9db1::size(&raw const (*this).__tree_) == 0 }
}

impl multimap_c7b2 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_b5e7::size(&raw const (*this).__tree_) }

    #[inline]
    pub unsafe fn emplace_7ab2(
        this: *mut Self,
        __args: *mut *const AstRawString,
        __args_2: *mut *mut SourceTextModuleDescriptor_Entry,
    ) -> __map_iterator_4512 {
        __map_iterator_4512::new(__tree_b5e7::__emplace_multi_7c04(&raw mut (*this).__tree_, __args, __args_2))
    }
}

impl multimap_f64_unique_ptr_Task {
    #[inline]
    pub unsafe fn emplace_f64_ref_unique_ptr_Task(
        this: *mut Self,
        __args: *mut f64,
        __args_2: *mut __Cr_unique_ptr_Task_abff1,
    ) -> __map_iterator_6fe5 {
        __map_iterator_6fe5::new(__tree_4209::__emplace_multi_f64_ref_unique_ptr_Task(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }
}

impl multimap_usize_CodeEntryMapInfo {
    #[inline]
    pub unsafe fn emplace_usize_ref_CodeEntryMapInfo_ref(
        this: *mut Self,
        __args: *mut usize,
        __args_2: *mut InstructionStreamMap_CodeEntryMapInfo,
    ) -> __map_iterator_3409 {
        __map_iterator_3409::new(__tree_203a::__emplace_multi_usize_ref_CodeEntryMapInfo_ref(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn emplace_usize_ref_CodeEntryMapInfo(
        this: *mut Self,
        __args: *mut usize,
        __args_2: *mut InstructionStreamMap_CodeEntryMapInfo,
    ) -> __map_iterator_3409 {
        __map_iterator_3409::new(__tree_203a::__emplace_multi_usize_ref_CodeEntryMapInfo(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }
}

impl multimap_usize_i32 {
    #[inline]
    pub unsafe fn insert_pair_usize_i32_0(this: *mut Self, __p: *mut pair_usize_i32) -> __map_iterator_0168 {
        __map_iterator_0168::new(__tree_9db1::__emplace_multi_pair_usize_i32(&raw mut (*this).__tree_, __p))
    }
}

impl multimap_c7b2 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __map_iterator_4512) -> __map_iterator_4512 {
        __map_iterator_4512::new(__tree_b5e7::erase(
            &raw mut (*this).__tree_,
            __tree_const_iterator_ff28::new(__p.__i_),
        ))
    }
}

impl multimap_f64_unique_ptr_Task {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __map_iterator_6fe5) -> __map_iterator_6fe5 {
        __map_iterator_6fe5::new(__tree_4209::erase(
            &raw mut (*this).__tree_,
            __tree_const_iterator_1f29::new(__p.__i_),
        ))
    }
}

impl multimap_usize_CodeEntryMapInfo {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __map_iterator_3409) -> __map_iterator_3409 {
        __map_iterator_3409::new(__tree_203a::erase(
            &raw mut (*this).__tree_,
            __tree_const_iterator_e979::new(__p.__i_),
        ))
    }

    #[inline]
    pub unsafe fn erase___map_const_iterator_e3c1(
        this: *mut Self,
        __f: __map_const_iterator_e3c1,
        __l: __map_const_iterator_e3c1,
    ) -> __map_iterator_3409 {
        __map_iterator_3409::new(__tree_203a::erase___tree_const_iterator_e979(
            &raw mut (*this).__tree_,
            __f.__i_,
            __l.__i_,
        ))
    }
}

impl multimap_usize_i32 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __tree_9db1::clear(&raw mut (*this).__tree_); }
}

impl multimap_usize_CodeEntryMapInfo {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { __tree_203a::clear(&raw mut (*this).__tree_); }
}

impl multimap_usize_i32 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const usize) -> __map_iterator_0168 {
        __map_iterator_0168::new(__tree_9db1::find_usize(&raw mut (*this).__tree_, __k))
    }
}

impl multimap_usize_CodeEntryMapInfo {
    #[inline]
    pub unsafe fn upper_bound(this: *mut Self, __k: *const usize) -> __map_iterator_3409 {
        __map_iterator_3409::new(__tree_203a::__upper_bound_multi_usize(&raw mut (*this).__tree_, __k))
    }

    #[inline]
    pub unsafe fn equal_range(this: *mut Self, __k: *const usize) -> pair_897a {
        pair_897a::new_ad91(__tree_203a::__equal_range_multi_usize(&raw mut (*this).__tree_, __k))
    }
}
