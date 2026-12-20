// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/find_if.h

use crate::include::v8_internal::ExternalPointerTag;
use crate::lib::__functional::identity::{__identity, identity};
use crate::lib::__iterator::wrap_iter::__wrap_iter_i8_ptr;
use crate::lib::__memory::shared_ptr::__Cr_shared_ptr_BackingStore_908c5;
use crate::lib::string::string;
use crate::src::compiler::backend::instruction::{
    InstructionOperand, InstructionSequence_ComputeAssemblyOrder_Lambda, RpoNumber,
};
use crate::src::compiler::backend::instruction_scheduler::InstructionScheduler_ScheduleGraphNode;
use crate::src::compiler::backend::register_allocator::{
    LiveRange_NextEndAfter_Lambda, LiveRange_NextRegisterPosition_Lambda, LiveRange_NextStartAfter_Lambda,
    LiveRange_NextUsePositionRegisterIsBeneficial_Lambda, LiveRange_NextUsePositionSpillDetrimental_Lambda,
    OperandAssigner_AssignSpillSlots_Lambda, SpillRange, TopLevelLiveRange, TopLevelLiveRange_AddUsePosition_Lambda,
    UseInterval, UsePosition,
};
use crate::src::compiler::heap_refs::{AnyMapIsHeapNumber_Lambda, MapRef};
use crate::src::compiler::js_native_context_specialization::JSNativeContextSpecialization_RemoveImpossibleMaps_Lambda;
use crate::src::compiler::map_inference::MapInference_AnyOfInstanceTypesUnsafe_Lambda;
use crate::src::compiler::node::Node_Uses_const_iterator;
use crate::src::compiler::property_access_builder::PropertyAccessBuilder_TryFoldLoadConstantDataField_Lambda;
use crate::src::compiler::turbofan_graph::GraphDecorator;
use crate::src::compiler::turboshaft::assembler::{
    Assembler_3cdf_SplitEdge_Lambda, Assembler_728f_SplitEdge_Lambda, Assembler_9a5c_SplitEdge_Lambda,
    Assembler_GraphVisitor_0103_SplitEdge_Lambda, Assembler_GraphVisitor_0a00_SplitEdge_Lambda,
    Assembler_GraphVisitor_1865_SplitEdge_Lambda, Assembler_GraphVisitor_18f2_SplitEdge_Lambda,
    Assembler_GraphVisitor_23d7_SplitEdge_Lambda, Assembler_GraphVisitor_242c_SplitEdge_Lambda,
    Assembler_GraphVisitor_46d9_SplitEdge_Lambda, Assembler_GraphVisitor_5b86_SplitEdge_Lambda,
    Assembler_GraphVisitor_7bc5_SplitEdge_Lambda, Assembler_GraphVisitor_8128_SplitEdge_Lambda,
    Assembler_GraphVisitor_81c9_SplitEdge_Lambda, Assembler_GraphVisitor_83cf_SplitEdge_Lambda,
    Assembler_GraphVisitor_9720_SplitEdge_Lambda, Assembler_GraphVisitor_9ab6_SplitEdge_Lambda,
    Assembler_GraphVisitor_SplitEdge_Lambda, Assembler_GraphVisitor_WasmRevecReducer_SplitEdge_Lambda,
    Assembler_GraphVisitor_WasmShuffleReducer_SplitEdge_Lambda, Assembler_GraphVisitor_a13d_SplitEdge_Lambda,
    Assembler_GraphVisitor_a18e_SplitEdge_Lambda, Assembler_GraphVisitor_ba3d_SplitEdge_Lambda,
    Assembler_GraphVisitor_bef9_SplitEdge_Lambda, Assembler_GraphVisitor_c1bf_SplitEdge_Lambda,
    Assembler_GraphVisitor_c47c_SplitEdge_Lambda, Assembler_GraphVisitor_e513_SplitEdge_Lambda,
    Assembler_ReschedulingReducer_GraphVisitor_SplitEdge_Lambda, Assembler_ee4f_SplitEdge_Lambda,
};
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::memory_optimization_reducer::ValueNeedsWriteBarrier_Lambda;
use crate::src::compiler::turboshaft::operations::{EffectHandler, IsUnlikelySuccessor_Lambda, SwitchOp_Case};
use crate::src::compiler::turboshaft::turbolev_frontend_pipeline::NormalizePhaseName_Lambda_61;
use crate::src::compiler::turboshaft::typer::{
    FloatOperationTyper_32_ProductSet_Lambda_496, FloatOperationTyper_32_ProductSet_Lambda_499,
    FloatOperationTyper_32_Set_Lambda_427, FloatOperationTyper_32_Set_Lambda_430,
    FloatOperationTyper_64_ProductSet_Lambda_496, FloatOperationTyper_64_ProductSet_Lambda_499,
    FloatOperationTyper_64_Set_Lambda_427, FloatOperationTyper_64_Set_Lambda_430,
};
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::GetWindows_Lambda;
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::LazyCompileDispatcher_Job;
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::{
    OptimizingCompileInputQueue_FlushJobsForIsolate_Lambda, OptimizingCompileInputQueue_HasJobForIsolate_Lambda,
    OptimizingCompileInputQueue_Prioritize_Lambda_397, OptimizingCompileInputQueue_Prioritize_Lambda_407,
};
use crate::src::copies::lib::__algorithm::all_of::{
    __all_of_0405_Lambda, __all_of_0409_Lambda, __all_of_0b78_Lambda, __all_of_118d_Lambda, __all_of_2680_Lambda,
    __all_of_348a_Lambda, __all_of_3ba2_Lambda, __all_of_3e0a_Lambda, __all_of_4947_Lambda, __all_of_4a0b_Lambda,
    __all_of_58c5_Lambda, __all_of_590e_Lambda, __all_of_6cd4_Lambda, __all_of_6e47_Lambda, __all_of_6fb8_Lambda,
    __all_of_7852_Lambda, __all_of_7bf2_Lambda, __all_of_7e2e_Lambda, __all_of_818a_Lambda, __all_of_8dff_Lambda,
    __all_of_98ab_Lambda, __all_of_b3ae_Lambda, __all_of_c18d_Lambda, __all_of_const_bool_ptr_cca4_Lambda,
    __all_of_const_iterator_0c21_Lambda, __all_of_const_iterator_2549_Lambda, __all_of_const_iterator_45c4_Lambda,
    __all_of_const_iterator_467f_Lambda, __all_of_const_iterator_4895_Lambda, __all_of_const_iterator_5170_Lambda,
    __all_of_const_iterator_5bc8_Lambda, __all_of_const_iterator_afa3_Lambda, __all_of_const_iterator_b186_Lambda,
    __all_of_const_u8_ptr_35f3_Lambda, __all_of_const_u8_ptr_54e0_Lambda, __all_of_const_usize_ptr_c07f_Lambda,
    __all_of_d50d_Lambda, __all_of_e240_Lambda, __all_of_e494_Lambda, __all_of_f0c7_Lambda,
    __all_of_u32_ptr_u32_ptr_1c1a_Lambda, __all_of_u32_ptr_u32_ptr_81b5_Lambda, __all_of_u32_ptr_u32_ptr_8956_Lambda,
    __all_of_usize_ptr_a582_Lambda,
};
use crate::src::copies::lib::__algorithm::find::{
    __find_generic_0c27_Lambda, __find_generic_0f90_Lambda, __find_generic_1052_Lambda, __find_generic_18d6_Lambda,
    __find_generic_1ee7_Lambda, __find_generic_271c_Lambda, __find_generic_288f_Lambda, __find_generic_4597_Lambda,
    __find_generic_4c90_Lambda, __find_generic_50fb_Lambda, __find_generic_51b7_Lambda, __find_generic_63bb_Lambda,
    __find_generic_715b_Lambda, __find_generic_7cd6_Lambda, __find_generic_8c16_Lambda, __find_generic_8d26_Lambda,
    __find_generic_8d5b_Lambda, __find_generic_HeapBase_ptr_ptr_c2a6_Lambda,
    __find_generic_Isolate_ptr_ptr_9993_Lambda, __find_generic_Job_ptr_ptr_aa6a_Lambda,
    __find_generic_Node_ptr_ptr_3df7_Lambda, __find_generic_Sampler_ptr_ptr_fa7e_Lambda,
    __find_generic_String16_ptr_3d0d_Lambda, __find_generic_Zone_ptr_ptr_d928_Lambda, __find_generic_a597_Lambda,
    __find_generic_b779_Lambda, __find_generic_c35c_Lambda, __find_generic_const_MapRef_ptr_874b_Lambda,
    __find_generic_const_iterator_3e61_Lambda, __find_generic_const_u16_ptr_0182_Lambda,
    __find_generic_const_u16_ptr_f076_Lambda, __find_generic_const_u8_ptr_2342_Lambda,
    __find_generic_const_usize_ptr_6fe7_Lambda, __find_generic_dc94_Lambda, __find_generic_e422_Lambda,
    __find_generic_e70b_Lambda, __find_generic_fd94_Lambda, __find_generic_fn_ptr_fn_ptr_fn___identity_Lambda,
    __find_generic_string_ptr_acbf_Lambda, __find_generic_usize_ptr_9c99_Lambda,
};
use crate::src::copies::lib::__hash_table::{__hash_const_iterator_b415, op_ne___hash_const_iterator_b415_ref};
use crate::src::copies::lib::__iterator::reverse_iterator::{
    op_ne_8ef3, op_ne_a78c, reverse_iterator_29da, reverse_iterator___wrap_iter_PreFinalizer_ptr,
};
use crate::src::copies::lib::__iterator::wrap_iter::{
    __Cr___wrap_iter_CallbackData_ptr_855c7, __Cr___wrap_iter_CallbackData_ptr_f6f0e,
    __Cr_op_eq___wrap_iter_CallbackData_ptr_ref___wrap_iter_Ca_2d91e,
    __Cr_op_eq___wrap_iter_CallbackData_ptr_ref___wrap_iter_Ca_e4d7c, __wrap_iter_2ed5,
    __wrap_iter_AllocationObserverCounter_ptr, __wrap_iter_BasePage_ptr_ptr, __wrap_iter_Cluster_ptr_ptr,
    __wrap_iter_LargePage_ptr_ptr, __wrap_iter_PooledPage_ptr, __wrap_iter_PooledVirtualMemory_ptr,
    __wrap_iter_SweepingState_ptr, __wrap_iter_WeakScriptHandle_ptr, __wrap_iter_a013,
    __wrap_iter_const_ContextWorklistPair_ptr, __wrap_iter_const_Entry_ptr_ptr, __wrap_iter_const_WasmMemory_ptr,
    __wrap_iter_const_u32_ptr, __wrap_iter_const_u8_ptr, __wrap_iter_eba5, __wrap_iter_f32_ptr, __wrap_iter_f64_ptr,
    __wrap_iter_u8_ptr, __wrap_iter_unique_ptr_CpuProfile_ptr, __wrap_iter_unique_ptr_HeapSnapshot_ptr,
    op_eq___wrap_iter_2ed5_ref, op_eq___wrap_iter_AllocationObserverCounter_ptr_ref,
    op_eq___wrap_iter_BasePage_ptr_ptr_ref, op_eq___wrap_iter_Cluster_ptr_ptr_ref,
    op_eq___wrap_iter_LargePage_ptr_ptr_ref, op_eq___wrap_iter_PooledPage_ptr_ref,
    op_eq___wrap_iter_PooledVirtualMemory_ptr_ref, op_eq___wrap_iter_SweepingState_ptr_ref,
    op_eq___wrap_iter_WeakScriptHandle_ptr_ref, op_eq___wrap_iter_a013_ref,
    op_eq___wrap_iter_const_ContextWorklistPair_ptr_ref, op_eq___wrap_iter_const_Entry_ptr_ptr_ref,
    op_eq___wrap_iter_const_WasmMemory_ptr_ref, op_eq___wrap_iter_const_u32_ptr_ref,
    op_eq___wrap_iter_const_u8_ptr_ref, op_eq___wrap_iter_eba5_ref, op_eq___wrap_iter_f32_ptr_ref,
    op_eq___wrap_iter_f64_ptr_ref, op_eq___wrap_iter_i8_ptr_ref, op_eq___wrap_iter_u8_ptr_ref,
    op_eq___wrap_iter_unique_ptr_CpuProfile_ptr_ref, op_eq___wrap_iter_unique_ptr_HeapSnapshot_ptr_ref,
};
use crate::src::copies::lib::__memory::valid_range::{
    __Cr___assume_valid_range_MapRef_ptr_ref_MapRef_ptr_ref_MapRef_ptr_ref_MapRef_ptr_ref_56_d2c41,
    __Cr___assume_valid_range_MapRef_ptr_ref_MapRef_ptr_ref_MapRef_ptr_ref_MapRef_ptr_ref_56_d2df1,
    __Cr___assume_valid_range_string_ptr_ref_string_ptr_ref_string_ptr_ref_string_ptr_ref_56_146e3,
    __Cr___assume_valid_range_u16_ptr_ref_u16_ptr_ref_u16_ptr_ref_u16_ptr_ref_56_97d05,
    __Cr___assume_valid_range_u16_ptr_ref_u16_ptr_ref_u16_ptr_ref_u16_ptr_ref_56_c11cd,
    __Cr___assume_valid_range_usize_ptr_ref_usize_ptr_ref_usize_ptr_ref_usize_ptr_ref_56_031ef,
    __Cr___assume_valid_range_usize_ptr_ref_usize_ptr_ref_usize_ptr_ref_usize_ptr_ref_56_d505b,
    __assume_valid_range_0bbd, __assume_valid_range_0ce5, __assume_valid_range_0ef4, __assume_valid_range_10d2,
    __assume_valid_range_1531, __assume_valid_range_26b8, __assume_valid_range_2860, __assume_valid_range_3108,
    __assume_valid_range_3885, __assume_valid_range_38bf, __assume_valid_range_3dce, __assume_valid_range_3def,
    __assume_valid_range_4234, __assume_valid_range_577b, __assume_valid_range_616d, __assume_valid_range_633f,
    __assume_valid_range_63ea, __assume_valid_range_6548, __assume_valid_range_6bdf, __assume_valid_range_6e69,
    __assume_valid_range_6eb4, __assume_valid_range_7020, __assume_valid_range_70ce, __assume_valid_range_7300,
    __assume_valid_range_7686, __assume_valid_range_883c, __assume_valid_range_89cd, __assume_valid_range_95c5,
    __assume_valid_range_9847, __assume_valid_range_9957, __assume_valid_range_9c70,
    __assume_valid_range_Case_ptr_ref_Case_ptr_ref, __assume_valid_range_Job_ptr_ptr_ref_Job_ptr_ptr_ref,
    __assume_valid_range_Node_ptr_ptr_ref_f883, __assume_valid_range_OpIndex_ptr_ref_OpIndex_ptr_ref,
    __assume_valid_range_String16_ptr_ref_af7f, __assume_valid_range_Zone_ptr_ptr_ref_5257, __assume_valid_range_a7c6,
    __assume_valid_range_a88e, __assume_valid_range_a8dc, __assume_valid_range_ac3e, __assume_valid_range_af1e,
    __assume_valid_range_b28b, __assume_valid_range_bool_ptr_ref_bool_ptr_ref, __assume_valid_range_c119,
    __assume_valid_range_c46c, __assume_valid_range_c75e, __assume_valid_range_ca39, __assume_valid_range_ca85,
    __assume_valid_range_cb29, __assume_valid_range_cb6e, __assume_valid_range_d296, __assume_valid_range_d403,
    __assume_valid_range_d5f2, __assume_valid_range_d676, __assume_valid_range_d7bb, __assume_valid_range_dc48,
    __assume_valid_range_e091, __assume_valid_range_e190, __assume_valid_range_e58a, __assume_valid_range_ea9e,
    __assume_valid_range_ecc8, __assume_valid_range_edeb, __assume_valid_range_eeca, __assume_valid_range_f09e,
    __assume_valid_range_f498, __assume_valid_range_f829, __assume_valid_range_ff69,
    __assume_valid_range_fn_ptr_ref_fn_ptr_ref, __assume_valid_range_u32_ptr_ref_u32_ptr_ref,
    __assume_valid_range_u8_ptr_ref_u8_ptr_ref,
};
use crate::src::copies::lib::__tree::{
    __tree_const_iterator_9905, __tree_const_iterator_ElementsKind_60fc, op_ne___tree_const_iterator_9905_ref,
    op_ne___tree_const_iterator_ElementsKind_60fc_ref,
};
use crate::src::copies::lib::__type_traits::invoke::{
    __Cr___invoke_Lambda_ref_BasePage_ptr_ref_Lambda_ref_BasePage_ptr_ref_88_1bb7d,
    __Cr___invoke_Lambda_ref_BasePage_ptr_ref_Lambda_ref_BasePage_ptr_ref_88_d4c5d,
    __Cr___invoke_Lambda_ref_BasicBlock_ptr_ref_Lambda_ref_BasicBlock_ptr_ref_88_a7619,
    __Cr___invoke_Lambda_ref_BasicBlock_ptr_ref_Lambda_ref_BasicBlock_ptr_ref_88_db28a,
    __Cr___invoke_Lambda_ref_CachedScript_ref_Lambda_ref_CachedScript_ref_88_7828e,
    __Cr___invoke_Lambda_ref_CachedScript_ref_Lambda_ref_CachedScript_ref_88_edee3,
    __Cr___invoke_Lambda_ref_CallbackData_ref_Lambda_ref_CallbackData_ref_88_1d328,
    __Cr___invoke_Lambda_ref_CallbackData_ref_Lambda_ref_CallbackData_ref_88_24bd8,
    __Cr___invoke_Lambda_ref_CatchCase_ref_Lambda_ref_CatchCase_ref_88_2a9a2,
    __Cr___invoke_Lambda_ref_CatchCase_ref_Lambda_ref_CatchCase_ref_88_7a48b,
    __Cr___invoke_Lambda_ref_CatchCase_ref_Lambda_ref_CatchCase_ref_88_b855f,
    __Cr___invoke_Lambda_ref_CatchCase_ref_Lambda_ref_CatchCase_ref_88_f7383,
    __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_025e4,
    __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_0e7dd,
    __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_13aac,
    __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_13c88,
    __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_183be,
    __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_36f80,
    __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_41a28,
    __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_441fc,
    __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_4ecba,
    __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_512f7,
    __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_51f7b,
    __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_5b6c7,
    __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_62901,
    __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_7982c,
    __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_7f59b,
    __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_82d68,
    __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_944af,
    __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_99f07,
    __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_9af31,
    __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_a3cfa,
    __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_ac5b9,
    __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_b13a8,
    __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_b84c9,
    __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_b915d,
    __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_bda19,
    __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_c8935,
    __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_d3751,
    __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_e3351,
    __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_e6ed0,
    __Cr___invoke_Lambda_ref_ElementsKind_ref_Lambda_ref_ElementsKind_ref_88_46e71,
    __Cr___invoke_Lambda_ref_ElementsKind_ref_Lambda_ref_ElementsKind_ref_88_cec28,
    __Cr___invoke_Lambda_ref_ElementsKind_ref_Lambda_ref_ElementsKind_ref_88_eb299,
    __Cr___invoke_Lambda_ref_Entry_ptr_ref_Lambda_ref_Entry_ptr_ref_88_f61b3,
    __Cr___invoke_Lambda_ref_Isolate_ptr_ref_Lambda_ref_Isolate_ptr_ref_88_1d212,
    __Cr___invoke_Lambda_ref_Isolate_ptr_ref_Lambda_ref_Isolate_ptr_ref_88_a2e1e,
    __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_078d9,
    __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_131bd,
    __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_1e32e,
    __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_3b804,
    __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_463ac,
    __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_5bbf3,
    __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_5e03e,
    __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_691ea,
    __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_8b678,
    __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_9fedd,
    __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_aa3c5,
    __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_b37ce,
    __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_b77ce,
    __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_cfccd,
    __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_d55ac,
    __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_fec6b,
    __Cr___invoke_Lambda_ref_MapRef_ref_Lambda_ref_MapRef_ref_88_1fbb8,
    __Cr___invoke_Lambda_ref_MapRef_ref_Lambda_ref_MapRef_ref_88_78cc3,
    __Cr___invoke_Lambda_ref_MapRef_ref_Lambda_ref_MapRef_ref_88_923f9,
    __Cr___invoke_Lambda_ref_MapRef_ref_Lambda_ref_MapRef_ref_88_b8acd,
    __Cr___invoke_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_88_dae6f,
    __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_307d3,
    __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_3459f,
    __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_3d1c1,
    __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_4dbec,
    __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_54016,
    __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_55779,
    __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_58f40,
    __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_5d015,
    __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_77230,
    __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_9ff7b,
    __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_a045f,
    __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_a309d,
    __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_d2c68,
    __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_dab12,
    __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_db407,
    __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_feb16,
    __Cr___invoke_Lambda_ref_PooledPage_ref_Lambda_ref_PooledPage_ref_88_8c60c,
    __Cr___invoke_Lambda_ref_PooledPage_ref_Lambda_ref_PooledPage_ref_88_adf45,
    __Cr___invoke_Lambda_ref_UseInterval_ref_Lambda_ref_UseInterval_ref_88_b4d12,
    __Cr___invoke_Lambda_ref_UseInterval_ref_Lambda_ref_UseInterval_ref_88_c06a2,
    __Cr___invoke_Lambda_ref_UsePosition_ptr_ref_Lambda_ref_UsePosition_ptr_ref_88_45d60,
    __Cr___invoke_Lambda_ref_UsePosition_ptr_ref_Lambda_ref_UsePosition_ptr_ref_88_795a5,
    __Cr___invoke_Lambda_ref_UsePosition_ptr_ref_Lambda_ref_UsePosition_ptr_ref_88_bce2f,
    __Cr___invoke_Lambda_ref_UsePosition_ptr_ref_Lambda_ref_UsePosition_ptr_ref_88_cbb94,
    __Cr___invoke_Lambda_ref_ValueType_ref_Lambda_ref_ValueType_ref_88_0d37a,
    __Cr___invoke_Lambda_ref_ValueType_ref_Lambda_ref_ValueType_ref_88_33cd5,
    __Cr___invoke_Lambda_ref_ValueType_ref_Lambda_ref_ValueType_ref_88_b1334,
    __Cr___invoke_Lambda_ref_ValueType_ref_Lambda_ref_ValueType_ref_88_c7016,
    __Cr___invoke_Lambda_ref_bool_ref_Lambda_ref_bool_ref_88_2a292,
    __Cr___invoke_Lambda_ref_f32_ref_Lambda_ref_f32_ref_88_02b50,
    __Cr___invoke_Lambda_ref_f32_ref_Lambda_ref_f32_ref_88_1bc37,
    __Cr___invoke_Lambda_ref_f32_ref_Lambda_ref_f32_ref_88_f30ab,
    __Cr___invoke_Lambda_ref_f32_ref_Lambda_ref_f32_ref_88_fdfd6,
    __Cr___invoke_Lambda_ref_f64_ref_Lambda_ref_f64_ref_88_5ca21,
    __Cr___invoke_Lambda_ref_f64_ref_Lambda_ref_f64_ref_88_6503a,
    __Cr___invoke_Lambda_ref_f64_ref_Lambda_ref_f64_ref_88_76e94,
    __Cr___invoke_Lambda_ref_f64_ref_Lambda_ref_f64_ref_88_a64c8,
    __Cr___invoke_Lambda_ref_pair_fn_void_ptr_ref_Lambda_ref_pair_fn_void_ptr_ref_88_b2175,
    __Cr___invoke_Lambda_ref_pair_fn_void_ptr_ref_Lambda_ref_pair_fn_void_ptr_ref_88_d6b6d,
    __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_1fc89,
    __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_34aea,
    __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_66d04,
    __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_6ca0d,
    __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_791b2,
    __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_a71a7,
    __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_ab839,
    __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_b1320,
    __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_c3f85,
    __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_fda9e,
    __Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_3c6e4,
    __Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_9cd50,
    __Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_aa11c,
    __Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_e7abe,
    __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_1778b,
    __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_39f37,
    __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_5213c,
    __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_5f606,
    __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_64bfa,
    __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_8122a,
    __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_8bbb5,
    __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_a49aa,
    __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_d1277,
    __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_f5fd4,
    __Cr___invoke_Lambda_ref_usize_ref_Lambda_ref_usize_ref_88_2a0e0,
    __Cr___invoke_Lambda_ref_usize_ref_Lambda_ref_usize_ref_88_899cb,
    __Cr___invoke_Lambda_ref_usize_ref_Lambda_ref_usize_ref_88_eea70,
    __Cr___invoke_Lambda_ref_usize_ref_Lambda_ref_usize_ref_88_ffa9c,
    __Cr___invoke___identity_ref_BasePage_ptr_ref___identity_ref_BasePage_ptr_ref_88_ae617,
    __Cr___invoke___identity_ref_BasePage_ptr_ref___identity_ref_BasePage_ptr_ref_88_e44a3,
    __Cr___invoke___identity_ref_CallbackData_ref___identity_ref_CallbackData_ref_88_2c9fa,
    __Cr___invoke___identity_ref_CallbackData_ref___identity_ref_CallbackData_ref_88_f05bd,
    __Cr___invoke___identity_ref_Isolate_ptr_ref___identity_ref_Isolate_ptr_ref_88_4d063,
    __Cr___invoke___identity_ref_Isolate_ptr_ref___identity_ref_Isolate_ptr_ref_88_e20ff,
    __Cr___invoke___identity_ref_MapRef_ref___identity_ref_MapRef_ref_88_cad70,
    __Cr___invoke___identity_ref_MapRef_ref___identity_ref_MapRef_ref_88_e6321,
    __Cr___invoke___identity_ref_UseInterval_ref___identity_ref_UseInterval_ref_88_d0839,
    __Cr___invoke___identity_ref_string_ref___identity_ref_string_ref_88_27335,
    __Cr___invoke___identity_ref_u16_ref___identity_ref_u16_ref_88_696ae,
    __Cr___invoke___identity_ref_u16_ref___identity_ref_u16_ref_88_c5b6f,
    __Cr___invoke___identity_ref_u32_ref___identity_ref_u32_ref_88_5c1ac,
    __Cr___invoke___identity_ref_u32_ref___identity_ref_u32_ref_88_7eecb,
    __Cr___invoke___identity_ref_u8_ref___identity_ref_u8_ref_88_a63ef,
    __Cr___invoke___identity_ref_u8_ref___identity_ref_u8_ref_88_f37ee,
    __Cr___invoke___identity_ref_usize_ref___identity_ref_usize_ref_88_5a6cc,
    __Cr___invoke___identity_ref_usize_ref___identity_ref_usize_ref_88_6c0b9, __invoke_Lambda_ref_0967,
    __invoke_Lambda_ref_0f81, __invoke_Lambda_ref_156e, __invoke_Lambda_ref_196c, __invoke_Lambda_ref_19b7,
    __invoke_Lambda_ref_1e95, __invoke_Lambda_ref_28ec, __invoke_Lambda_ref_372d, __invoke_Lambda_ref_44af,
    __invoke_Lambda_ref_4674, __invoke_Lambda_ref_5ac0, __invoke_Lambda_ref_5d9e, __invoke_Lambda_ref_637d,
    __invoke_Lambda_ref_668d, __invoke_Lambda_ref_6ac6, __invoke_Lambda_ref_6e9b, __invoke_Lambda_ref_7b1b,
    __invoke_Lambda_ref_8795, __invoke_Lambda_ref_9604, __invoke_Lambda_ref_9be4, __invoke_Lambda_ref_Case_ref,
    __invoke_Lambda_ref_Cluster_ptr_ref, __invoke_Lambda_ref_HeapBase_ptr_ref, __invoke_Lambda_ref_Job_ptr_ref,
    __invoke_Lambda_ref_LargePage_ptr_ref, __invoke_Lambda_ref_MoveListener_ptr_ref,
    __invoke_Lambda_ref_MutablePage_ptr_ref, __invoke_Lambda_ref_Node_ptr_ref, __invoke_Lambda_ref_NormalPage_ptr_ref,
    __invoke_Lambda_ref_PreFinalizer_ref, __invoke_Lambda_ref_RpoNumber_ref, __invoke_Lambda_ref_SampleInfo_ref,
    __invoke_Lambda_ref_Sampler_ptr_ref, __invoke_Lambda_ref_SpillRange_ptr_ref, __invoke_Lambda_ref_String16_ref,
    __invoke_Lambda_ref_SweepingState_ref, __invoke_Lambda_ref_ValueNode_ptr_ref,
    __invoke_Lambda_ref_WasmDataSegment_ref, __invoke_Lambda_ref_WasmMemory_ref,
    __invoke_Lambda_ref_WeakScriptHandle_ref, __invoke_Lambda_ref_Zone_ptr_ref, __invoke_Lambda_ref_a27c,
    __invoke_Lambda_ref_a593, __invoke_Lambda_ref_b12e, __invoke_Lambda_ref_c38c, __invoke_Lambda_ref_c3ba,
    __invoke_Lambda_ref_ca18, __invoke_Lambda_ref_cda5, __invoke_Lambda_ref_cee3, __invoke_Lambda_ref_d7d2,
    __invoke_Lambda_ref_d9c3, __invoke_Lambda_ref_d9f3, __invoke_Lambda_ref_ef50, __invoke_Lambda_ref_f180,
    __invoke_Lambda_ref_f1ec, __invoke_Lambda_ref_f8fd, __invoke_Lambda_ref_ff33, __invoke_Lambda_ref_fn_ref,
    __invoke_Lambda_ref_i8_ref, __invoke_Lambda_ref_string_ref, __invoke___identity_ref_05c9,
    __invoke___identity_ref_085f, __invoke___identity_ref_0862, __invoke___identity_ref_1045,
    __invoke___identity_ref_1492, __invoke___identity_ref_31de, __invoke___identity_ref_36d8,
    __invoke___identity_ref_4609, __invoke___identity_ref_47ba, __invoke___identity_ref_5065,
    __invoke___identity_ref_514a, __invoke___identity_ref_516e, __invoke___identity_ref_5643,
    __invoke___identity_ref_5801, __invoke___identity_ref_599a, __invoke___identity_ref_5a70,
    __invoke___identity_ref_6ae7, __invoke___identity_ref_6b83, __invoke___identity_ref_6b99,
    __invoke___identity_ref_7291, __invoke___identity_ref_72fb, __invoke___identity_ref_7745,
    __invoke___identity_ref_7b8b, __invoke___identity_ref_8441, __invoke___identity_ref_9179,
    __invoke___identity_ref_CachedScript_ref, __invoke___identity_ref_Case_ref, __invoke___identity_ref_CatchCase_ref,
    __invoke___identity_ref_Cluster_ptr_ref, __invoke___identity_ref_EffectHandler_ref,
    __invoke___identity_ref_ElementsKind_ref, __invoke___identity_ref_Entry_ptr_ref,
    __invoke___identity_ref_HeapBase_ptr_ref, __invoke___identity_ref_Job_ptr_ref,
    __invoke___identity_ref_LargePage_ptr_ref, __invoke___identity_ref_MapRef, __invoke___identity_ref_Node_ptr,
    __invoke___identity_ref_Node_ptr_ref, __invoke___identity_ref_OpIndex_ref, __invoke___identity_ref_PooledPage_ref,
    __invoke___identity_ref_PreFinalizer_ref, __invoke___identity_ref_RpoNumber_ref,
    __invoke___identity_ref_SampleInfo_ref, __invoke___identity_ref_Sampler_ptr_ref,
    __invoke___identity_ref_String16_ref, __invoke___identity_ref_SweepingState_ref,
    __invoke___identity_ref_ValueType_ref, __invoke___identity_ref_WasmMemory_ref,
    __invoke___identity_ref_Zone_ptr_ref, __invoke___identity_ref_a63b, __invoke___identity_ref_ab30,
    __invoke___identity_ref_be5e, __invoke___identity_ref_bool_ref, __invoke___identity_ref_d3b7,
    __invoke___identity_ref_d7af, __invoke___identity_ref_d986, __invoke___identity_ref_dbfc,
    __invoke___identity_ref_de8c, __invoke___identity_ref_df39, __invoke___identity_ref_dfc3,
    __invoke___identity_ref_e27e, __invoke___identity_ref_e382, __invoke___identity_ref_e88b,
    __invoke___identity_ref_edfc, __invoke___identity_ref_eef7, __invoke___identity_ref_f32_ref,
    __invoke___identity_ref_f64_ref, __invoke___identity_ref_fn_ref, __invoke___identity_ref_i8_ref,
    __invoke_identity_ref_ValueNode_ptr_ref,
};
use crate::src::copies::lib::__utility::pair::{
    __Cr_pair_fn_void_ptr_77475, __Cr_pair_fn_void_ptr_b2c61, pair_InstanceType_MapRef, pair_String16_5977,
};
use crate::src::copies::lib::deque::{
    __deque_iterator_31f5, __deque_iterator_437e, __deque_iterator_CachedScript_11ce, __deque_iterator_SampleInfo_a0b5,
    op_eq___deque_iterator_31f5_ref, op_eq___deque_iterator_437e_ref, op_eq___deque_iterator_CachedScript_11ce_ref,
    op_eq___deque_iterator_SampleInfo_a0b5_ref,
};
use crate::src::copies::lib::unordered_map::{__hash_map_const_iterator_7373, op_eq___hash_map_const_iterator_7373_ref};
use crate::src::execution::isolate::{Isolate, Isolate_CompactMicrotaskQueues_Lambda};
use crate::src::heap::allocation_observer::{
    AllocationCounter_InvokeAllocationObservers_Lambda, AllocationCounter_RemoveAllocationObserver_Lambda,
};
use crate::src::heap::cppgc_internal::heap_base::{HeapBase, MoveListener};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_internal::persistent_node::PersistentRegionBase_Iterate_Lambda;
use crate::src::heap::cppgc_internal::prefinalizer_handler::PreFinalizerHandler_InvokePreFinalizers_Lambda;
use crate::src::heap::cppgc_internal::stats_collector::StatsCollector_AllocationObserver;
use crate::src::heap::cppgc_internal::sweeper::{
    PrepareForSweepVisitor_VisitNormalPageSpace_Lambda_932, Sweeper_SweeperImpl_FinishIfOutOfWork_Lambda,
    Sweeper_SweepingOnMutatorThreadObserver,
};
use crate::src::heap::gc_callbacks::{
    GCCallbacksInSafepoint_FindCallback_Lambda, GCCallbacks_FindCallback_Lambda, GCRootsProvider,
};
use crate::src::heap::heap::HeapObjectAllocationTracker;
use crate::src::heap::marking_worklist::{
    MarkingWorklists_Local_PopContext_Lambda_228, MarkingWorklists_Local_PopContext_Lambda_246,
};
use crate::src::heap::memory_pool::{
    MemoryPool_LargePagePoolImpl_Add_Lambda, MemoryPool_LargePagePoolImpl_ReleaseUpTo_Lambda,
    MemoryPool_PoolImpl_PooledPage_ReleaseUpTo_Lambda, MemoryPool_PoolImpl_PooledVirtualMemory_ReleaseUpTo_Lambda,
};
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::normal_page::NormalPage;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::v8_debugger::V8Debugger_asyncParentFor_Lambda;
use crate::src::inspector::v8_debugger_agent_impl::{
    V8DebuggerAgentImpl_disassembleWasmModule_Lambda, V8DebuggerAgentImpl_getScriptSource_Lambda,
};
use crate::src::inspector::v8_heap_profiler_agent_impl::V8HeapProfilerAgentImpl_HeapSnapshotTask;
use crate::src::json::json_parser::{
    JsonParser_u16_GetNextNonWhitespaceToken_Lambda, JsonParser_u16_ScanJsonPropertyKey_Lambda,
    JsonParser_u8_GetNextNonWhitespaceToken_Lambda, JsonParser_u8_ScanJsonPropertyKey_Lambda,
};
use crate::src::libsampler::sampler::Sampler;
use crate::src::logging::code_events::LogEventListener;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_graph::MaglevLoopPeelInfo;
use crate::src::maglev::maglev_graph_builder::{
    MaglevGraphBuilder_BuildCollectionIteratorStep_Lambda_call_Lambda,
    MaglevGraphBuilder_TryReduceArrayIteratingBuiltin_Lambda_call_Lambda_call_Lambda,
    MaglevGraphBuilder_TryReduceArrayPrototypeSort_Lambda_9693,
    maglev_MaglevGraphBuilder_TryReduceArrayPrototypeSort_Lambda_call_Lambda_9772_a28de,
};
use crate::src::maglev::maglev_interpreter_frame_state::LoopEffects_WritesContextSlotOffset_Lambda;
use crate::src::maglev::maglev_ir::{Node, ValueNode};
use crate::src::maglev::maglev_known_node_aspects::{
    KnownMapsMerger_Vector_const_MapRef_RequestedMapsAdmitSmis_Lambda,
    KnownMapsMerger_ZoneCompactSet_MapRef_RequestedMapsAdmitSmis_Lambda,
    KnownNodeAspects_ClearUnstableNodeAspectsForElementsTransition_Lambda_680,
};
use crate::src::maglev::maglev_loop_peeler::MaglevLoopPeeler_ResolveLoopHeader_Lambda;
use crate::src::maglev::maglev_reducer::IsSmallFunction_Lambda;
use crate::src::parsing::scanner::{
    internal_Utf16CharacterStream_AdvanceUntilRange_Lambda_Lambda_Lambda_110_430e9,
    internal_Utf16CharacterStream_AdvanceUntilRange_Lambda_Lambda_Lambda_110_c399d,
    internal_Utf16CharacterStream_AdvanceUntil_Lambda_Lambda_80_24c39,
    internal_Utf16CharacterStream_AdvanceUntil_Lambda_Lambda_80_51155,
    internal_Utf16CharacterStream_AdvanceUntil_Lambda_Lambda_80_5134a,
    internal_Utf16CharacterStream_AdvanceUntil_Lambda_Lambda_80_ac2ff,
};
use crate::src::profiler::heap_profiler::HeapProfiler_RemoveSnapshot_Lambda;
use crate::src::profiler::profile_generator::{
    CpuProfile_StreamPendingTraceEvents_Lambda, CpuProfilesCollection_Lookup_Lambda,
    CpuProfilesCollection_RemoveProfile_Lambda, CpuProfilesCollection_StopProfiling_Lambda,
};
use crate::src::snapshot::sort_builtins::BuiltinsSorter_SortClusters_Lambda_150;
use crate::src::wasm::baseline::liftoff_compiler::LiftoffCompiler_ReturnImpl_Lambda;
use crate::src::wasm::function_body_decoder_impl::{
    CatchCase, WasmFullDecoder_FullValidationTag_EmptyInterface_HasCatchAll_Lambda,
    WasmFullDecoder_NoValidationTag_6328_HasCatchAll_Lambda,
    WasmFullDecoder_NoValidationTag_LiftoffCompiler_HasCatchAll_Lambda,
    WasmFullDecoder_NoValidationTag_cbac_HasCatchAll_Lambda,
};
use crate::src::wasm::module_compiler::CompilationStateImpl_TriggerCallbacks_Lambda;
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_engine::{WasmEngine_GetOrCreateScript_Lambda, WasmEngine_RemoveIsolate_Lambda_call_Lambda};
use crate::src::wasm::wasm_module_builder::{WasmModuleBuilder_WasmDataSegment, WasmModuleBuilder_WriteTo_Lambda_989};
use crate::src::wasm::wasm_objects::WasmTrustedInstanceData_New_Lambda;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_compact_set::ZoneCompactSet_MapRef_const_iterator;

#[inline]
pub unsafe fn __find_if_const_bool_ptr_e9c9(
    mut __first: *const bool,
    mut __last: *const bool,
    __pred: *mut __all_of_const_bool_ptr_cca4_Lambda,
    __proj: *mut __identity,
) -> *const bool {
    __assume_valid_range_bool_ptr_ref_bool_ptr_ref(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_bool_ref_Lambda_ref_bool_ref_88_2a292(
            __pred,
            *__invoke___identity_ref_bool_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_const_u16_ptr_b2b6(
    mut __first: *const u16,
    mut __last: *const u16,
    __pred: *mut __find_generic_const_u16_ptr_f076_Lambda,
    __proj: *mut __identity,
) -> *const u16 {
    __Cr___assume_valid_range_u16_ptr_ref_u16_ptr_ref_u16_ptr_ref_u16_ptr_ref_56_c11cd(
        &raw mut __first,
        &raw mut __last,
    );
    while __first != __last {
        if __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_fda9e(
            __pred,
            *__Cr___invoke___identity_ref_u16_ref___identity_ref_u16_ref_88_c5b6f(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_8c69(
    mut __first: *const *const HeapObjectHeader,
    mut __last: *const *const HeapObjectHeader,
    __pred: *mut __find_generic_8d26_Lambda,
    __proj: *mut __identity,
) -> *const *const HeapObjectHeader {
    __assume_valid_range_a88e(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_156e(__pred, *__invoke___identity_ref_d986(*__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_const_u8_ptr_2a0e(
    mut __first: *const u8,
    mut __last: *const u8,
    __pred: *mut JsonParser_u8_GetNextNonWhitespaceToken_Lambda,
    __proj: *mut __identity,
) -> *const u8 {
    __assume_valid_range_u8_ptr_ref_u8_ptr_ref(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_d1277(
            __pred,
            *__Cr___invoke___identity_ref_u8_ref___identity_ref_u8_ref_88_a63ef(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_const_u8_ptr_8079(
    mut __first: *const u8,
    mut __last: *const u8,
    __pred: *mut JsonParser_u8_ScanJsonPropertyKey_Lambda,
    __proj: *mut __identity,
) -> *const u8 {
    __assume_valid_range_u8_ptr_ref_u8_ptr_ref(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_64bfa(
            __pred,
            *__Cr___invoke___identity_ref_u8_ref___identity_ref_u8_ref_88_a63ef(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_const_u8_ptr_d3e0(
    mut __first: *const u8,
    mut __last: *const u8,
    __pred: *mut __all_of_const_u8_ptr_35f3_Lambda,
    __proj: *mut __identity,
) -> *const u8 {
    __assume_valid_range_u8_ptr_ref_u8_ptr_ref(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_8122a(
            __pred,
            *__Cr___invoke___identity_ref_u8_ref___identity_ref_u8_ref_88_a63ef(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_const_u8_ptr_fdf6(
    mut __first: *const u8,
    mut __last: *const u8,
    __pred: *mut __all_of_const_u8_ptr_54e0_Lambda,
    __proj: *mut __identity,
) -> *const u8 {
    __assume_valid_range_u8_ptr_ref_u8_ptr_ref(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_5f606(
            __pred,
            *__Cr___invoke___identity_ref_u8_ref___identity_ref_u8_ref_88_a63ef(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_const_u8_ptr_236c(
    mut __first: *const u8,
    mut __last: *const u8,
    __pred: *mut __find_generic_const_u8_ptr_2342_Lambda,
    __proj: *mut __identity,
) -> *const u8 {
    __assume_valid_range_u8_ptr_ref_u8_ptr_ref(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_8bbb5(
            __pred,
            *__Cr___invoke___identity_ref_u8_ref___identity_ref_u8_ref_88_a63ef(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_const_usize_ptr_4877(
    mut __first: *const usize,
    mut __last: *const usize,
    __pred: *mut __all_of_const_usize_ptr_c07f_Lambda,
    __proj: *mut __identity,
) -> *const usize {
    __Cr___assume_valid_range_usize_ptr_ref_usize_ptr_ref_usize_ptr_ref_usize_ptr_ref_56_031ef(
        &raw mut __first,
        &raw mut __last,
    );
    while __first != __last {
        if __Cr___invoke_Lambda_ref_usize_ref_Lambda_ref_usize_ref_88_899cb(
            __pred,
            *__Cr___invoke___identity_ref_usize_ref___identity_ref_usize_ref_88_5a6cc(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_const_usize_ptr_ebe9(
    mut __first: *const usize,
    mut __last: *const usize,
    __pred: *mut __find_generic_const_usize_ptr_6fe7_Lambda,
    __proj: *mut __identity,
) -> *const usize {
    __Cr___assume_valid_range_usize_ptr_ref_usize_ptr_ref_usize_ptr_ref_usize_ptr_ref_56_031ef(
        &raw mut __first,
        &raw mut __last,
    );
    while __first != __last {
        if __Cr___invoke_Lambda_ref_usize_ref_Lambda_ref_usize_ref_88_eea70(
            __pred,
            *__Cr___invoke___identity_ref_usize_ref___identity_ref_usize_ref_88_5a6cc(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_const_u16_ptr_0578(
    mut __first: *const u16,
    mut __last: *const u16,
    __pred: *mut JsonParser_u16_GetNextNonWhitespaceToken_Lambda,
    __proj: *mut __identity,
) -> *const u16 {
    __Cr___assume_valid_range_u16_ptr_ref_u16_ptr_ref_u16_ptr_ref_u16_ptr_ref_56_97d05(
        &raw mut __first,
        &raw mut __last,
    );
    while __first != __last {
        if __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_791b2(
            __pred,
            *__Cr___invoke___identity_ref_u16_ref___identity_ref_u16_ref_88_696ae(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_const_u16_ptr_97be(
    mut __first: *const u16,
    mut __last: *const u16,
    __pred: *mut JsonParser_u16_ScanJsonPropertyKey_Lambda,
    __proj: *mut __identity,
) -> *const u16 {
    __Cr___assume_valid_range_u16_ptr_ref_u16_ptr_ref_u16_ptr_ref_u16_ptr_ref_56_97d05(
        &raw mut __first,
        &raw mut __last,
    );
    while __first != __last {
        if __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_b1320(
            __pred,
            *__Cr___invoke___identity_ref_u16_ref___identity_ref_u16_ref_88_696ae(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_const_u16_ptr_4f3a(
    mut __first: *const u16,
    mut __last: *const u16,
    __pred: *mut internal_Utf16CharacterStream_AdvanceUntilRange_Lambda_Lambda_Lambda_110_c399d,
    __proj: *mut __identity,
) -> *const u16 {
    __Cr___assume_valid_range_u16_ptr_ref_u16_ptr_ref_u16_ptr_ref_u16_ptr_ref_56_97d05(
        &raw mut __first,
        &raw mut __last,
    );
    while __first != __last {
        if __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_1fc89(
            __pred,
            *__Cr___invoke___identity_ref_u16_ref___identity_ref_u16_ref_88_696ae(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_const_u16_ptr_a29e(
    mut __first: *const u16,
    mut __last: *const u16,
    __pred: *mut internal_Utf16CharacterStream_AdvanceUntilRange_Lambda_Lambda_Lambda_110_430e9,
    __proj: *mut __identity,
) -> *const u16 {
    __Cr___assume_valid_range_u16_ptr_ref_u16_ptr_ref_u16_ptr_ref_u16_ptr_ref_56_97d05(
        &raw mut __first,
        &raw mut __last,
    );
    while __first != __last {
        if __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_a71a7(
            __pred,
            *__Cr___invoke___identity_ref_u16_ref___identity_ref_u16_ref_88_696ae(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_const_u16_ptr_3e91(
    mut __first: *const u16,
    mut __last: *const u16,
    __pred: *mut internal_Utf16CharacterStream_AdvanceUntil_Lambda_Lambda_80_5134a,
    __proj: *mut __identity,
) -> *const u16 {
    __Cr___assume_valid_range_u16_ptr_ref_u16_ptr_ref_u16_ptr_ref_u16_ptr_ref_56_97d05(
        &raw mut __first,
        &raw mut __last,
    );
    while __first != __last {
        if __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_6ca0d(
            __pred,
            *__Cr___invoke___identity_ref_u16_ref___identity_ref_u16_ref_88_696ae(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_const_u16_ptr_fb32(
    mut __first: *const u16,
    mut __last: *const u16,
    __pred: *mut internal_Utf16CharacterStream_AdvanceUntil_Lambda_Lambda_80_ac2ff,
    __proj: *mut __identity,
) -> *const u16 {
    __Cr___assume_valid_range_u16_ptr_ref_u16_ptr_ref_u16_ptr_ref_u16_ptr_ref_56_97d05(
        &raw mut __first,
        &raw mut __last,
    );
    while __first != __last {
        if __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_ab839(
            __pred,
            *__Cr___invoke___identity_ref_u16_ref___identity_ref_u16_ref_88_696ae(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_const_u16_ptr_0e47(
    mut __first: *const u16,
    mut __last: *const u16,
    __pred: *mut internal_Utf16CharacterStream_AdvanceUntil_Lambda_Lambda_80_51155,
    __proj: *mut __identity,
) -> *const u16 {
    __Cr___assume_valid_range_u16_ptr_ref_u16_ptr_ref_u16_ptr_ref_u16_ptr_ref_56_97d05(
        &raw mut __first,
        &raw mut __last,
    );
    while __first != __last {
        if __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_34aea(
            __pred,
            *__Cr___invoke___identity_ref_u16_ref___identity_ref_u16_ref_88_696ae(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_const_u16_ptr_4239(
    mut __first: *const u16,
    mut __last: *const u16,
    __pred: *mut internal_Utf16CharacterStream_AdvanceUntil_Lambda_Lambda_80_24c39,
    __proj: *mut __identity,
) -> *const u16 {
    __Cr___assume_valid_range_u16_ptr_ref_u16_ptr_ref_u16_ptr_ref_u16_ptr_ref_56_97d05(
        &raw mut __first,
        &raw mut __last,
    );
    while __first != __last {
        if __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_66d04(
            __pred,
            *__Cr___invoke___identity_ref_u16_ref___identity_ref_u16_ref_88_696ae(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_const_u16_ptr_6df3(
    mut __first: *const u16,
    mut __last: *const u16,
    __pred: *mut __find_generic_const_u16_ptr_0182_Lambda,
    __proj: *mut __identity,
) -> *const u16 {
    __Cr___assume_valid_range_u16_ptr_ref_u16_ptr_ref_u16_ptr_ref_u16_ptr_ref_56_97d05(
        &raw mut __first,
        &raw mut __last,
    );
    while __first != __last {
        if __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_c3f85(
            __pred,
            *__Cr___invoke___identity_ref_u16_ref___identity_ref_u16_ref_88_696ae(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_27dc(
    mut __first: *const ExternalPointerTag,
    mut __last: *const ExternalPointerTag,
    __pred: *mut __find_generic_8d5b_Lambda,
    __proj: *mut __identity,
) -> *const ExternalPointerTag {
    __assume_valid_range_c46c(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_0f81(__pred, *__invoke___identity_ref_e88b(*__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_const_MapRef_ptr_95ce(
    mut __first: *const MapRef,
    mut __last: *const MapRef,
    __pred: *mut PropertyAccessBuilder_TryFoldLoadConstantDataField_Lambda,
    __proj: *mut __identity,
) -> *const MapRef {
    __Cr___assume_valid_range_MapRef_ptr_ref_MapRef_ptr_ref_MapRef_ptr_ref_MapRef_ptr_ref_56_d2df1(
        &raw mut __first,
        &raw mut __last,
    );
    while __first != __last {
        if __Cr___invoke_Lambda_ref_MapRef_ref_Lambda_ref_MapRef_ref_88_b8acd(
            __pred,
            *__Cr___invoke___identity_ref_MapRef_ref___identity_ref_MapRef_ref_88_cad70(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_const_MapRef_ptr_26cc(
    mut __first: *const MapRef,
    mut __last: *const MapRef,
    __pred: *mut KnownMapsMerger_Vector_const_MapRef_RequestedMapsAdmitSmis_Lambda,
    __proj: *mut __identity,
) -> *const MapRef {
    __Cr___assume_valid_range_MapRef_ptr_ref_MapRef_ptr_ref_MapRef_ptr_ref_MapRef_ptr_ref_56_d2df1(
        &raw mut __first,
        &raw mut __last,
    );
    while __first != __last {
        if __Cr___invoke_Lambda_ref_MapRef_ref_Lambda_ref_MapRef_ref_88_1fbb8(
            __pred,
            *__Cr___invoke___identity_ref_MapRef_ref___identity_ref_MapRef_ref_88_cad70(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_const_MapRef_ptr_e57f(
    mut __first: *const MapRef,
    mut __last: *const MapRef,
    __pred: *mut __find_generic_const_MapRef_ptr_874b_Lambda,
    __proj: *mut __identity,
) -> *const MapRef {
    __Cr___assume_valid_range_MapRef_ptr_ref_MapRef_ptr_ref_MapRef_ptr_ref_MapRef_ptr_ref_56_d2df1(
        &raw mut __first,
        &raw mut __last,
    );
    while __first != __last {
        if __Cr___invoke_Lambda_ref_MapRef_ref_Lambda_ref_MapRef_ref_88_923f9(
            __pred,
            *__Cr___invoke___identity_ref_MapRef_ref___identity_ref_MapRef_ref_88_cad70(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_0f8b(
    mut __first: *const OpIndex,
    mut __last: *const OpIndex,
    __pred: *mut ValueNeedsWriteBarrier_Lambda,
    __proj: *mut __identity,
) -> *const OpIndex {
    __assume_valid_range_OpIndex_ptr_ref_OpIndex_ptr_ref(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_db407(
            __pred,
            *__invoke___identity_ref_OpIndex_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_dfed(
    mut __first: *const OpIndex,
    mut __last: *const OpIndex,
    __pred: *mut __all_of_818a_Lambda,
    __proj: *mut __identity,
) -> *const OpIndex {
    __assume_valid_range_OpIndex_ptr_ref_OpIndex_ptr_ref(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_54016(
            __pred,
            *__invoke___identity_ref_OpIndex_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_9cdf(
    mut __first: *const OpIndex,
    mut __last: *const OpIndex,
    __pred: *mut __all_of_f0c7_Lambda,
    __proj: *mut __identity,
) -> *const OpIndex {
    __assume_valid_range_OpIndex_ptr_ref_OpIndex_ptr_ref(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_77230(
            __pred,
            *__invoke___identity_ref_OpIndex_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_e057(
    mut __first: *const OpIndex,
    mut __last: *const OpIndex,
    __pred: *mut __all_of_98ab_Lambda,
    __proj: *mut __identity,
) -> *const OpIndex {
    __assume_valid_range_OpIndex_ptr_ref_OpIndex_ptr_ref(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_dab12(
            __pred,
            *__invoke___identity_ref_OpIndex_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_6de6(
    mut __first: *const OpIndex,
    mut __last: *const OpIndex,
    __pred: *mut __all_of_6cd4_Lambda,
    __proj: *mut __identity,
) -> *const OpIndex {
    __assume_valid_range_OpIndex_ptr_ref_OpIndex_ptr_ref(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_55779(
            __pred,
            *__invoke___identity_ref_OpIndex_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_a9fb(
    mut __first: *const OpIndex,
    mut __last: *const OpIndex,
    __pred: *mut __all_of_4a0b_Lambda,
    __proj: *mut __identity,
) -> *const OpIndex {
    __assume_valid_range_OpIndex_ptr_ref_OpIndex_ptr_ref(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_58f40(
            __pred,
            *__invoke___identity_ref_OpIndex_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_0ae6(
    mut __first: *const OpIndex,
    mut __last: *const OpIndex,
    __pred: *mut __all_of_118d_Lambda,
    __proj: *mut __identity,
) -> *const OpIndex {
    __assume_valid_range_OpIndex_ptr_ref_OpIndex_ptr_ref(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_5d015(
            __pred,
            *__invoke___identity_ref_OpIndex_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_611c(
    mut __first: *const OpIndex,
    mut __last: *const OpIndex,
    __pred: *mut __all_of_0b78_Lambda,
    __proj: *mut __identity,
) -> *const OpIndex {
    __assume_valid_range_OpIndex_ptr_ref_OpIndex_ptr_ref(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_3d1c1(
            __pred,
            *__invoke___identity_ref_OpIndex_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_a2cf(
    mut __first: *const OpIndex,
    mut __last: *const OpIndex,
    __pred: *mut __all_of_c18d_Lambda,
    __proj: *mut __identity,
) -> *const OpIndex {
    __assume_valid_range_OpIndex_ptr_ref_OpIndex_ptr_ref(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_a045f(
            __pred,
            *__invoke___identity_ref_OpIndex_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_daab(
    mut __first: *const OpIndex,
    mut __last: *const OpIndex,
    __pred: *mut __all_of_6e47_Lambda,
    __proj: *mut __identity,
) -> *const OpIndex {
    __assume_valid_range_OpIndex_ptr_ref_OpIndex_ptr_ref(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_307d3(
            __pred,
            *__invoke___identity_ref_OpIndex_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_f015(
    mut __first: *const OpIndex,
    mut __last: *const OpIndex,
    __pred: *mut __all_of_2680_Lambda,
    __proj: *mut __identity,
) -> *const OpIndex {
    __assume_valid_range_OpIndex_ptr_ref_OpIndex_ptr_ref(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_4dbec(
            __pred,
            *__invoke___identity_ref_OpIndex_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_8bbe(
    mut __first: *const OpIndex,
    mut __last: *const OpIndex,
    __pred: *mut __all_of_b3ae_Lambda,
    __proj: *mut __identity,
) -> *const OpIndex {
    __assume_valid_range_OpIndex_ptr_ref_OpIndex_ptr_ref(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_3459f(
            __pred,
            *__invoke___identity_ref_OpIndex_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_9a39(
    mut __first: *const OpIndex,
    mut __last: *const OpIndex,
    __pred: *mut __all_of_58c5_Lambda,
    __proj: *mut __identity,
) -> *const OpIndex {
    __assume_valid_range_OpIndex_ptr_ref_OpIndex_ptr_ref(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_feb16(
            __pred,
            *__invoke___identity_ref_OpIndex_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_3442(
    mut __first: *const OpIndex,
    mut __last: *const OpIndex,
    __pred: *mut __all_of_348a_Lambda,
    __proj: *mut __identity,
) -> *const OpIndex {
    __assume_valid_range_OpIndex_ptr_ref_OpIndex_ptr_ref(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_a309d(
            __pred,
            *__invoke___identity_ref_OpIndex_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_7044(
    mut __first: *const OpIndex,
    mut __last: *const OpIndex,
    __pred: *mut __all_of_3ba2_Lambda,
    __proj: *mut __identity,
) -> *const OpIndex {
    __assume_valid_range_OpIndex_ptr_ref_OpIndex_ptr_ref(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_d2c68(
            __pred,
            *__invoke___identity_ref_OpIndex_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_8eee(
    mut __first: *const OpIndex,
    mut __last: *const OpIndex,
    __pred: *mut __find_generic_0c27_Lambda,
    __proj: *mut __identity,
) -> *const OpIndex {
    __assume_valid_range_OpIndex_ptr_ref_OpIndex_ptr_ref(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_9ff7b(
            __pred,
            *__invoke___identity_ref_OpIndex_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_462c(
    mut __first: *const *const BasicBlock,
    mut __last: *const *const BasicBlock,
    __pred: *mut __find_generic_51b7_Lambda,
    __proj: *mut __identity,
) -> *const *const BasicBlock {
    __assume_valid_range_89cd(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_BasicBlock_ptr_ref_Lambda_ref_BasicBlock_ptr_ref_88_a7619(
            __pred,
            *__invoke___identity_ref_05c9(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_d26f(
    mut __first: *const ValueType,
    mut __last: *const ValueType,
    __pred: *mut LiftoffCompiler_ReturnImpl_Lambda,
    __proj: *mut __identity,
) -> *const ValueType {
    __assume_valid_range_ca39(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_ValueType_ref_Lambda_ref_ValueType_ref_88_c7016(
            __pred,
            *__invoke___identity_ref_ValueType_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_b4bb(
    mut __first: *const ValueType,
    mut __last: *const ValueType,
    __pred: *mut __all_of_8dff_Lambda,
    __proj: *mut __identity,
) -> *const ValueType {
    __assume_valid_range_ca39(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_ValueType_ref_Lambda_ref_ValueType_ref_88_b1334(
            __pred,
            *__invoke___identity_ref_ValueType_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_b43d(
    mut __first: *const ValueType,
    mut __last: *const ValueType,
    __pred: *mut __all_of_7bf2_Lambda,
    __proj: *mut __identity,
) -> *const ValueType {
    __assume_valid_range_ca39(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_ValueType_ref_Lambda_ref_ValueType_ref_88_33cd5(
            __pred,
            *__invoke___identity_ref_ValueType_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_f7e3(
    mut __first: *const ValueType,
    mut __last: *const ValueType,
    __pred: *mut __all_of_0405_Lambda,
    __proj: *mut __identity,
) -> *const ValueType {
    __assume_valid_range_ca39(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_ValueType_ref_Lambda_ref_ValueType_ref_88_0d37a(
            __pred,
            *__invoke___identity_ref_ValueType_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_283a(
    mut __first: *const WasmModuleBuilder_WasmDataSegment,
    mut __last: *const WasmModuleBuilder_WasmDataSegment,
    __pred: *mut WasmModuleBuilder_WriteTo_Lambda_989,
    __proj: *mut __identity,
) -> *const WasmModuleBuilder_WasmDataSegment {
    __assume_valid_range_ff69(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_WasmDataSegment_ref(__pred, __invoke___identity_ref_e382(*__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_6063(
    mut __first: *const *mut BasePage,
    mut __last: *const *mut BasePage,
    __pred: *mut __find_generic_1052_Lambda,
    __proj: *mut __identity,
) -> *const *mut BasePage {
    __assume_valid_range_6e69(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_BasePage_ptr_ref_Lambda_ref_BasePage_ptr_ref_88_d4c5d(
            __pred,
            *__Cr___invoke___identity_ref_BasePage_ptr_ref___identity_ref_BasePage_ptr_ref_88_ae617(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_HeapBase_ptr_ptr_79ae(
    mut __first: *mut *mut HeapBase,
    mut __last: *mut *mut HeapBase,
    __pred: *mut __find_generic_HeapBase_ptr_ptr_c2a6_Lambda,
    __proj: *mut __identity,
) -> *mut *mut HeapBase {
    __assume_valid_range_0bbd(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_HeapBase_ptr_ref(__pred, *__invoke___identity_ref_HeapBase_ptr_ref(*__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_d9e1(
    mut __first: *mut *mut MoveListener,
    mut __last: *mut *mut MoveListener,
    __pred: *mut __find_generic_fd94_Lambda,
    __proj: *mut __identity,
) -> *mut *mut MoveListener {
    __assume_valid_range_6eb4(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_MoveListener_ptr_ref(__pred, *__invoke___identity_ref_514a(*__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_f319(
    mut __first: *mut *mut StatsCollector_AllocationObserver,
    mut __last: *mut *mut StatsCollector_AllocationObserver,
    __pred: *mut __find_generic_c35c_Lambda,
    __proj: *mut __identity,
) -> *mut *mut StatsCollector_AllocationObserver {
    __assume_valid_range_f498(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_f180(__pred, *__invoke___identity_ref_5801(*__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_d179(
    mut __first: *mut *mut StatsCollector_AllocationObserver,
    mut __last: *mut *mut StatsCollector_AllocationObserver,
    __pred: *mut __find_generic_b779_Lambda,
    __proj: *mut __identity,
) -> *mut *mut StatsCollector_AllocationObserver {
    __assume_valid_range_f498(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_f1ec(__pred, *__invoke___identity_ref_5801(*__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_bca5(
    mut __first: *mut *mut Sweeper_SweepingOnMutatorThreadObserver,
    mut __last: *mut *mut Sweeper_SweepingOnMutatorThreadObserver,
    __pred: *mut __find_generic_4c90_Lambda,
    __proj: *mut __identity,
) -> *mut *mut Sweeper_SweepingOnMutatorThreadObserver {
    __assume_valid_range_633f(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_9604(__pred, *__invoke___identity_ref_df39(*__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_3c7b(
    mut __first: __deque_iterator_437e,
    __last: __deque_iterator_437e,
    __pred: *mut V8Debugger_asyncParentFor_Lambda,
    __proj: __identity,
) -> __deque_iterator_437e {
    while !op_eq___deque_iterator_437e_ref(__first, __last) {
        if __invoke_Lambda_ref_c3ba(__pred, __invoke___identity_ref_ab30(__proj, __first.op_deref())) {
            break;
        }
        __deque_iterator_437e::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_00fb(
    mut __first: __deque_iterator_SampleInfo_a0b5,
    __last: __deque_iterator_SampleInfo_a0b5,
    __pred: *mut CpuProfile_StreamPendingTraceEvents_Lambda,
    __proj: __identity,
) -> __deque_iterator_SampleInfo_a0b5 {
    while !op_eq___deque_iterator_SampleInfo_a0b5_ref(__first, __last) {
        if __invoke_Lambda_ref_SampleInfo_ref(
            __pred,
            __invoke___identity_ref_SampleInfo_ref(__proj, __first.op_deref()),
        ) {
            break;
        }
        __deque_iterator_SampleInfo_a0b5::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_cf60(
    mut __first: __deque_iterator_31f5,
    __last: __deque_iterator_31f5,
    __pred: *mut OptimizingCompileInputQueue_Prioritize_Lambda_397,
    __proj: __identity,
) -> __deque_iterator_31f5 {
    while !op_eq___deque_iterator_31f5_ref(__first, __last) {
        if __invoke_Lambda_ref_4674(__pred, *__invoke___identity_ref_7b8b(__proj, __first.op_deref())) {
            break;
        }
        __deque_iterator_31f5::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_959e(
    mut __first: __deque_iterator_31f5,
    __last: __deque_iterator_31f5,
    __pred: *mut OptimizingCompileInputQueue_Prioritize_Lambda_407,
    __proj: __identity,
) -> __deque_iterator_31f5 {
    while !op_eq___deque_iterator_31f5_ref(__first, __last) {
        if __invoke_Lambda_ref_5d9e(__pred, *__invoke___identity_ref_7b8b(__proj, __first.op_deref())) {
            break;
        }
        __deque_iterator_31f5::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_132d(
    mut __first: __deque_iterator_31f5,
    __last: __deque_iterator_31f5,
    __pred: *mut OptimizingCompileInputQueue_FlushJobsForIsolate_Lambda,
    __proj: *mut __identity,
) -> __deque_iterator_31f5 {
    while !op_eq___deque_iterator_31f5_ref(__first, __last) {
        if __invoke_Lambda_ref_44af(__pred, *__invoke___identity_ref_7b8b(*__proj, __first.op_deref())) {
            break;
        }
        __deque_iterator_31f5::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_d05b(
    mut __first: __deque_iterator_31f5,
    __last: __deque_iterator_31f5,
    __pred: *mut OptimizingCompileInputQueue_HasJobForIsolate_Lambda,
    __proj: __identity,
) -> __deque_iterator_31f5 {
    while !op_eq___deque_iterator_31f5_ref(__first, __last) {
        if __invoke_Lambda_ref_19b7(__pred, *__invoke___identity_ref_7b8b(__proj, __first.op_deref())) {
            break;
        }
        __deque_iterator_31f5::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_3935(
    mut __first: __deque_iterator_CachedScript_11ce,
    __last: __deque_iterator_CachedScript_11ce,
    __pred: *mut V8DebuggerAgentImpl_getScriptSource_Lambda,
    __proj: *mut __identity,
) -> __deque_iterator_CachedScript_11ce {
    while !op_eq___deque_iterator_CachedScript_11ce_ref(__first, __last) {
        if __Cr___invoke_Lambda_ref_CachedScript_ref_Lambda_ref_CachedScript_ref_88_edee3(
            __pred,
            __invoke___identity_ref_CachedScript_ref(*__proj, __first.op_deref()),
        ) {
            break;
        }
        __deque_iterator_CachedScript_11ce::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_bb14(
    mut __first: __deque_iterator_CachedScript_11ce,
    __last: __deque_iterator_CachedScript_11ce,
    __pred: *mut V8DebuggerAgentImpl_disassembleWasmModule_Lambda,
    __proj: *mut __identity,
) -> __deque_iterator_CachedScript_11ce {
    while !op_eq___deque_iterator_CachedScript_11ce_ref(__first, __last) {
        if __Cr___invoke_Lambda_ref_CachedScript_ref_Lambda_ref_CachedScript_ref_88_7828e(
            __pred,
            __invoke___identity_ref_CachedScript_ref(*__proj, __first.op_deref()),
        ) {
            break;
        }
        __deque_iterator_CachedScript_11ce::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_57d6(
    mut __first: __hash_const_iterator_b415,
    __last: __hash_const_iterator_b415,
    __pred: *mut WasmEngine_RemoveIsolate_Lambda_call_Lambda,
    __proj: __identity,
) -> __hash_const_iterator_b415 {
    while op_ne___hash_const_iterator_b415_ref(__first, __last) {
        if __Cr___invoke_Lambda_ref_Isolate_ptr_ref_Lambda_ref_Isolate_ptr_ref_88_a2e1e(
            __pred,
            *__Cr___invoke___identity_ref_Isolate_ptr_ref___identity_ref_Isolate_ptr_ref_88_4d063(
                __proj,
                __first.op_deref(),
            ),
        ) {
            break;
        }
        __hash_const_iterator_b415::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_7c3d(
    mut __first: __hash_map_const_iterator_7373,
    __last: __hash_map_const_iterator_7373,
    __pred: *mut MarkingWorklists_Local_PopContext_Lambda_228,
    __proj: *mut __identity,
) -> __hash_map_const_iterator_7373 {
    while !op_eq___hash_map_const_iterator_7373_ref(__first, __last) {
        if __invoke_Lambda_ref_cda5(__pred, *__invoke___identity_ref_0862(*__proj, __first.op_deref())) {
            break;
        }
        __hash_map_const_iterator_7373::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_6bfb(
    mut __first: __hash_map_const_iterator_7373,
    __last: __hash_map_const_iterator_7373,
    __pred: *mut MarkingWorklists_Local_PopContext_Lambda_246,
    __proj: *mut __identity,
) -> __hash_map_const_iterator_7373 {
    while !op_eq___hash_map_const_iterator_7373_ref(__first, __last) {
        if __invoke_Lambda_ref_ff33(__pred, *__invoke___identity_ref_0862(*__proj, __first.op_deref())) {
            break;
        }
        __hash_map_const_iterator_7373::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_392e(
    mut __first: __tree_const_iterator_9905,
    __last: __tree_const_iterator_9905,
    __pred: *mut LoopEffects_WritesContextSlotOffset_Lambda,
    __proj: __identity,
) -> __tree_const_iterator_9905 {
    while op_ne___tree_const_iterator_9905_ref(__first, __last) {
        if __invoke_Lambda_ref_ca18(
            __pred,
            __invoke___identity_ref_47ba(__proj, __tree_const_iterator_9905::op_deref(&raw const __first)),
        ) {
            break;
        }
        __tree_const_iterator_9905::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_4f9e(
    mut __first: __tree_const_iterator_ElementsKind_60fc,
    __last: __tree_const_iterator_ElementsKind_60fc,
    __pred: *mut __all_of_4947_Lambda,
    __proj: __identity,
) -> __tree_const_iterator_ElementsKind_60fc {
    while op_ne___tree_const_iterator_ElementsKind_60fc_ref(__first, __last) {
        if __Cr___invoke_Lambda_ref_ElementsKind_ref_Lambda_ref_ElementsKind_ref_88_eb299(
            __pred,
            *__invoke___identity_ref_ElementsKind_ref(
                __proj,
                __tree_const_iterator_ElementsKind_60fc::op_deref(&raw const __first),
            ),
        ) {
            break;
        }
        __tree_const_iterator_ElementsKind_60fc::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_3de4(
    mut __first: __tree_const_iterator_ElementsKind_60fc,
    __last: __tree_const_iterator_ElementsKind_60fc,
    __pred: *mut __all_of_e240_Lambda,
    __proj: __identity,
) -> __tree_const_iterator_ElementsKind_60fc {
    while op_ne___tree_const_iterator_ElementsKind_60fc_ref(__first, __last) {
        if __Cr___invoke_Lambda_ref_ElementsKind_ref_Lambda_ref_ElementsKind_ref_88_cec28(
            __pred,
            *__invoke___identity_ref_ElementsKind_ref(
                __proj,
                __tree_const_iterator_ElementsKind_60fc::op_deref(&raw const __first),
            ),
        ) {
            break;
        }
        __tree_const_iterator_ElementsKind_60fc::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_792d(
    mut __first: __tree_const_iterator_ElementsKind_60fc,
    __last: __tree_const_iterator_ElementsKind_60fc,
    __pred: *mut __all_of_0409_Lambda,
    __proj: __identity,
) -> __tree_const_iterator_ElementsKind_60fc {
    while op_ne___tree_const_iterator_ElementsKind_60fc_ref(__first, __last) {
        if __Cr___invoke_Lambda_ref_ElementsKind_ref_Lambda_ref_ElementsKind_ref_88_46e71(
            __pred,
            *__invoke___identity_ref_ElementsKind_ref(
                __proj,
                __tree_const_iterator_ElementsKind_60fc::op_deref(&raw const __first),
            ),
        ) {
            break;
        }
        __tree_const_iterator_ElementsKind_60fc::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_96dc(
    mut __first: __wrap_iter_i8_ptr,
    mut __last: __wrap_iter_i8_ptr,
    __pred: *mut NormalizePhaseName_Lambda_61,
    __proj: *mut __identity,
) -> __wrap_iter_i8_ptr {
    __assume_valid_range_ea9e(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_i8_ptr_ref(__first, __last) {
        if __invoke_Lambda_ref_i8_ref(
            __pred,
            *__invoke___identity_ref_i8_ref(*__proj, __first.__Cr_op_deref_const_31ed8()),
        ) {
            break;
        }
        __wrap_iter_i8_ptr::__Cr_op_inc_da4c3(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_67d2(
    mut __first: __wrap_iter_const_u8_ptr,
    mut __last: __wrap_iter_const_u8_ptr,
    __pred: *mut GetWindows_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_const_u8_ptr {
    __assume_valid_range_63ea(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_const_u8_ptr_ref(__first, __last) {
        if __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_5213c(
            __pred,
            *__Cr___invoke___identity_ref_u8_ref___identity_ref_u8_ref_88_a63ef(*__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter_const_u8_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_de9e(
    mut __first: __wrap_iter_const_u8_ptr,
    mut __last: __wrap_iter_const_u8_ptr,
    __pred: *mut __all_of_590e_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_const_u8_ptr {
    __assume_valid_range_63ea(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_const_u8_ptr_ref(__first, __last) {
        if __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_1778b(
            __pred,
            *__Cr___invoke___identity_ref_u8_ref___identity_ref_u8_ref_88_a63ef(*__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter_const_u8_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_46dc(
    mut __first: __wrap_iter_const_u8_ptr,
    mut __last: __wrap_iter_const_u8_ptr,
    __pred: *mut __all_of_7852_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_const_u8_ptr {
    __assume_valid_range_63ea(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_const_u8_ptr_ref(__first, __last) {
        if __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_39f37(
            __pred,
            *__Cr___invoke___identity_ref_u8_ref___identity_ref_u8_ref_88_a63ef(*__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter_const_u8_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_2e1f(
    mut __first: __wrap_iter_const_u8_ptr,
    mut __last: __wrap_iter_const_u8_ptr,
    __pred: *mut __all_of_d50d_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_const_u8_ptr {
    __assume_valid_range_63ea(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_const_u8_ptr_ref(__first, __last) {
        if __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_f5fd4(
            __pred,
            *__Cr___invoke___identity_ref_u8_ref___identity_ref_u8_ref_88_a63ef(*__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter_const_u8_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_42d3(
    mut __first: __wrap_iter_const_u32_ptr,
    mut __last: __wrap_iter_const_u32_ptr,
    __pred: *mut __all_of_6fb8_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_const_u32_ptr {
    __assume_valid_range_70ce(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_const_u32_ptr_ref(__first, __last) {
        if __Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_e7abe(
            __pred,
            *__Cr___invoke___identity_ref_u32_ref___identity_ref_u32_ref_88_7eecb(*__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter_const_u32_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_506a(
    mut __first: __wrap_iter_const_ContextWorklistPair_ptr,
    mut __last: __wrap_iter_const_ContextWorklistPair_ptr,
    __pred: *mut __all_of_3e0a_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_const_ContextWorklistPair_ptr {
    __assume_valid_range_38bf(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_const_ContextWorklistPair_ptr_ref(__first, __last) {
        if __invoke_Lambda_ref_a593(__pred, *__invoke___identity_ref_72fb(*__proj, __first.op_deref())) {
            break;
        }
        __wrap_iter_const_ContextWorklistPair_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_6d13(
    mut __first: __wrap_iter_const_WasmMemory_ptr,
    mut __last: __wrap_iter_const_WasmMemory_ptr,
    __pred: *mut WasmTrustedInstanceData_New_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_const_WasmMemory_ptr {
    __assume_valid_range_a8dc(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_const_WasmMemory_ptr_ref(__first, __last) {
        if __invoke_Lambda_ref_WasmMemory_ref(
            __pred,
            __invoke___identity_ref_WasmMemory_ref(*__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter_const_WasmMemory_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_7ce1(
    mut __first: __wrap_iter_SweepingState_ptr,
    mut __last: __wrap_iter_SweepingState_ptr,
    __pred: *mut Sweeper_SweeperImpl_FinishIfOutOfWork_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_SweepingState_ptr {
    __assume_valid_range_cb29(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_SweepingState_ptr_ref(__first, __last) {
        if __invoke_Lambda_ref_SweepingState_ref(
            __pred,
            __invoke___identity_ref_SweepingState_ref(*__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter_SweepingState_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_3f5c(
    mut __first: __wrap_iter_BasePage_ptr_ptr,
    mut __last: __wrap_iter_BasePage_ptr_ptr,
    __pred: *mut PrepareForSweepVisitor_VisitNormalPageSpace_Lambda_932,
    __proj: *mut __identity,
) -> __wrap_iter_BasePage_ptr_ptr {
    __assume_valid_range_f09e(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_BasePage_ptr_ptr_ref(__first, __last) {
        if __Cr___invoke_Lambda_ref_BasePage_ptr_ref_Lambda_ref_BasePage_ptr_ref_88_1bb7d(
            __pred,
            *__Cr___invoke___identity_ref_BasePage_ptr_ref___identity_ref_BasePage_ptr_ref_88_e44a3(
                *__proj,
                __first.op_deref(),
            ),
        ) {
            break;
        }
        __wrap_iter_BasePage_ptr_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_d286(
    mut __first: __wrap_iter_eba5,
    mut __last: __wrap_iter_eba5,
    __pred: *mut Isolate_CompactMicrotaskQueues_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_eba5 {
    __assume_valid_range_ecc8(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_eba5_ref(__first, __last) {
        if __invoke_Lambda_ref_d9f3(__pred, __invoke___identity_ref_085f(*__proj, __first.op_deref())) {
            break;
        }
        __wrap_iter_eba5::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_0496(
    mut __first: __wrap_iter_const_Entry_ptr_ptr,
    mut __last: __wrap_iter_const_Entry_ptr_ptr,
    __pred: *mut __all_of_e494_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_const_Entry_ptr_ptr {
    __assume_valid_range_edeb(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_const_Entry_ptr_ptr_ref(__first, __last) {
        if __Cr___invoke_Lambda_ref_Entry_ptr_ref_Lambda_ref_Entry_ptr_ref_88_f61b3(
            __pred,
            *__invoke___identity_ref_Entry_ptr_ref(*__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter_const_Entry_ptr_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_af63(
    mut __first: __wrap_iter_f64_ptr,
    mut __last: __wrap_iter_f64_ptr,
    __pred: *mut FloatOperationTyper_64_Set_Lambda_427,
    __proj: *mut __identity,
) -> __wrap_iter_f64_ptr {
    __assume_valid_range_7020(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_f64_ptr_ref(__first, __last) {
        if __Cr___invoke_Lambda_ref_f64_ref_Lambda_ref_f64_ref_88_6503a(
            __pred,
            *__invoke___identity_ref_f64_ref(*__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter_f64_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_b03b(
    mut __first: __wrap_iter_f64_ptr,
    mut __last: __wrap_iter_f64_ptr,
    __pred: *mut FloatOperationTyper_64_Set_Lambda_430,
    __proj: *mut __identity,
) -> __wrap_iter_f64_ptr {
    __assume_valid_range_7020(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_f64_ptr_ref(__first, __last) {
        if __Cr___invoke_Lambda_ref_f64_ref_Lambda_ref_f64_ref_88_76e94(
            __pred,
            *__invoke___identity_ref_f64_ref(*__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter_f64_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_947a(
    mut __first: __wrap_iter_f64_ptr,
    mut __last: __wrap_iter_f64_ptr,
    __pred: *mut FloatOperationTyper_64_ProductSet_Lambda_496,
    __proj: *mut __identity,
) -> __wrap_iter_f64_ptr {
    __assume_valid_range_7020(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_f64_ptr_ref(__first, __last) {
        if __Cr___invoke_Lambda_ref_f64_ref_Lambda_ref_f64_ref_88_5ca21(
            __pred,
            *__invoke___identity_ref_f64_ref(*__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter_f64_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_37e8(
    mut __first: __wrap_iter_f64_ptr,
    mut __last: __wrap_iter_f64_ptr,
    __pred: *mut FloatOperationTyper_64_ProductSet_Lambda_499,
    __proj: *mut __identity,
) -> __wrap_iter_f64_ptr {
    __assume_valid_range_7020(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_f64_ptr_ref(__first, __last) {
        if __Cr___invoke_Lambda_ref_f64_ref_Lambda_ref_f64_ref_88_a64c8(
            __pred,
            *__invoke___identity_ref_f64_ref(*__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter_f64_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_2178(
    mut __first: __wrap_iter_f32_ptr,
    mut __last: __wrap_iter_f32_ptr,
    __pred: *mut FloatOperationTyper_32_Set_Lambda_427,
    __proj: *mut __identity,
) -> __wrap_iter_f32_ptr {
    __assume_valid_range_d403(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_f32_ptr_ref(__first, __last) {
        if __Cr___invoke_Lambda_ref_f32_ref_Lambda_ref_f32_ref_88_1bc37(
            __pred,
            *__invoke___identity_ref_f32_ref(*__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter_f32_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_af47(
    mut __first: __wrap_iter_f32_ptr,
    mut __last: __wrap_iter_f32_ptr,
    __pred: *mut FloatOperationTyper_32_Set_Lambda_430,
    __proj: *mut __identity,
) -> __wrap_iter_f32_ptr {
    __assume_valid_range_d403(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_f32_ptr_ref(__first, __last) {
        if __Cr___invoke_Lambda_ref_f32_ref_Lambda_ref_f32_ref_88_02b50(
            __pred,
            *__invoke___identity_ref_f32_ref(*__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter_f32_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_9095(
    mut __first: __wrap_iter_f32_ptr,
    mut __last: __wrap_iter_f32_ptr,
    __pred: *mut FloatOperationTyper_32_ProductSet_Lambda_496,
    __proj: *mut __identity,
) -> __wrap_iter_f32_ptr {
    __assume_valid_range_d403(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_f32_ptr_ref(__first, __last) {
        if __Cr___invoke_Lambda_ref_f32_ref_Lambda_ref_f32_ref_88_fdfd6(
            __pred,
            *__invoke___identity_ref_f32_ref(*__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter_f32_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_f790(
    mut __first: __wrap_iter_f32_ptr,
    mut __last: __wrap_iter_f32_ptr,
    __pred: *mut FloatOperationTyper_32_ProductSet_Lambda_499,
    __proj: *mut __identity,
) -> __wrap_iter_f32_ptr {
    __assume_valid_range_d403(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_f32_ptr_ref(__first, __last) {
        if __Cr___invoke_Lambda_ref_f32_ref_Lambda_ref_f32_ref_88_f30ab(
            __pred,
            *__invoke___identity_ref_f32_ref(*__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter_f32_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_2f06(
    mut __first: __wrap_iter_2ed5,
    mut __last: __wrap_iter_2ed5,
    __pred: *mut PersistentRegionBase_Iterate_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_2ed5 {
    __assume_valid_range_9c70(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_2ed5_ref(__first, __last) {
        if __invoke_Lambda_ref_637d(__pred, *__invoke___identity_ref_7291(*__proj, __first.op_deref())) {
            break;
        }
        __wrap_iter_2ed5::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_9b0d(
    mut __first: __wrap_iter_unique_ptr_CpuProfile_ptr,
    mut __last: __wrap_iter_unique_ptr_CpuProfile_ptr,
    __pred: *mut CpuProfilesCollection_RemoveProfile_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_unique_ptr_CpuProfile_ptr {
    __assume_valid_range_26b8(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_unique_ptr_CpuProfile_ptr_ref(__first, __last) {
        if __invoke_Lambda_ref_d9c3(__pred, *__invoke___identity_ref_dbfc(*__proj, __first.op_deref())) {
            break;
        }
        __wrap_iter_unique_ptr_CpuProfile_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_b29e(
    mut __first: __wrap_iter_unique_ptr_HeapSnapshot_ptr,
    mut __last: __wrap_iter_unique_ptr_HeapSnapshot_ptr,
    __pred: *mut HeapProfiler_RemoveSnapshot_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_unique_ptr_HeapSnapshot_ptr {
    __assume_valid_range_3885(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_unique_ptr_HeapSnapshot_ptr_ref(__first, __last) {
        if __invoke_Lambda_ref_7b1b(__pred, *__invoke___identity_ref_9179(*__proj, __first.op_deref())) {
            break;
        }
        __wrap_iter_unique_ptr_HeapSnapshot_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_efbe(
    mut __first: __wrap_iter_a013,
    mut __last: __wrap_iter_a013,
    __pred: *mut CompilationStateImpl_TriggerCallbacks_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_a013 {
    __assume_valid_range_c75e(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_a013_ref(__first, __last) {
        if __invoke_Lambda_ref_28ec(__pred, *__invoke___identity_ref_7745(*__proj, __first.op_deref())) {
            break;
        }
        __wrap_iter_a013::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_b24b(
    mut __first: __wrap_iter_u8_ptr,
    mut __last: __wrap_iter_u8_ptr,
    __pred: *mut __all_of_7e2e_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_u8_ptr {
    __assume_valid_range_a7c6(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_u8_ptr_ref(__first, __last) {
        if __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_a49aa(
            __pred,
            *__Cr___invoke___identity_ref_u8_ref___identity_ref_u8_ref_88_f37ee(*__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter_u8_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_727b(
    mut __first: __wrap_iter_AllocationObserverCounter_ptr,
    mut __last: __wrap_iter_AllocationObserverCounter_ptr,
    __pred: *mut AllocationCounter_InvokeAllocationObservers_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_AllocationObserverCounter_ptr {
    __assume_valid_range_10d2(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_AllocationObserverCounter_ptr_ref(__first, __last) {
        if __invoke_Lambda_ref_668d(__pred, __invoke___identity_ref_be5e(*__proj, __first.op_deref())) {
            break;
        }
        __wrap_iter_AllocationObserverCounter_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_efad(
    mut __first: __wrap_iter_AllocationObserverCounter_ptr,
    mut __last: __wrap_iter_AllocationObserverCounter_ptr,
    __pred: *mut AllocationCounter_RemoveAllocationObserver_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_AllocationObserverCounter_ptr {
    __assume_valid_range_10d2(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_AllocationObserverCounter_ptr_ref(__first, __last) {
        if __invoke_Lambda_ref_ef50(__pred, __invoke___identity_ref_be5e(*__proj, __first.op_deref())) {
            break;
        }
        __wrap_iter_AllocationObserverCounter_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_095b(
    mut __first: __wrap_iter_Cluster_ptr_ptr,
    mut __last: __wrap_iter_Cluster_ptr_ptr,
    __pred: *mut BuiltinsSorter_SortClusters_Lambda_150,
    __proj: *mut __identity,
) -> __wrap_iter_Cluster_ptr_ptr {
    __assume_valid_range_4234(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_Cluster_ptr_ptr_ref(__first, __last) {
        if __invoke_Lambda_ref_Cluster_ptr_ref(
            __pred,
            *__invoke___identity_ref_Cluster_ptr_ref(*__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter_Cluster_ptr_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_03b9(
    mut __first: __Cr___wrap_iter_CallbackData_ptr_855c7,
    mut __last: __Cr___wrap_iter_CallbackData_ptr_855c7,
    __pred: *mut GCCallbacks_FindCallback_Lambda,
    __proj: *mut __identity,
) -> __Cr___wrap_iter_CallbackData_ptr_855c7 {
    __assume_valid_range_cb6e(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq___wrap_iter_CallbackData_ptr_ref___wrap_iter_Ca_e4d7c(__first, __last) {
        if __Cr___invoke_Lambda_ref_CallbackData_ref_Lambda_ref_CallbackData_ref_88_24bd8(
            __pred,
            __Cr___invoke___identity_ref_CallbackData_ref___identity_ref_CallbackData_ref_88_2c9fa(
                *__proj,
                __first.op_deref(),
            ),
        ) {
            break;
        }
        __Cr___wrap_iter_CallbackData_ptr_855c7::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_dc89(
    mut __first: __Cr___wrap_iter_CallbackData_ptr_f6f0e,
    mut __last: __Cr___wrap_iter_CallbackData_ptr_f6f0e,
    __pred: *mut GCCallbacksInSafepoint_FindCallback_Lambda,
    __proj: *mut __identity,
) -> __Cr___wrap_iter_CallbackData_ptr_f6f0e {
    __assume_valid_range_e091(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq___wrap_iter_CallbackData_ptr_ref___wrap_iter_Ca_2d91e(__first, __last) {
        if __Cr___invoke_Lambda_ref_CallbackData_ref_Lambda_ref_CallbackData_ref_88_1d328(
            __pred,
            __Cr___invoke___identity_ref_CallbackData_ref___identity_ref_CallbackData_ref_88_f05bd(
                *__proj,
                __first.op_deref(),
            ),
        ) {
            break;
        }
        __Cr___wrap_iter_CallbackData_ptr_f6f0e::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_753e(
    mut __first: __wrap_iter_LargePage_ptr_ptr,
    mut __last: __wrap_iter_LargePage_ptr_ptr,
    __pred: *mut MemoryPool_LargePagePoolImpl_Add_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_LargePage_ptr_ptr {
    __assume_valid_range_c119(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_LargePage_ptr_ptr_ref(__first, __last) {
        if __invoke_Lambda_ref_LargePage_ptr_ref(
            __pred,
            *__invoke___identity_ref_LargePage_ptr_ref(*__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter_LargePage_ptr_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_888a(
    mut __first: __wrap_iter_PooledVirtualMemory_ptr,
    mut __last: __wrap_iter_PooledVirtualMemory_ptr,
    __pred: *mut MemoryPool_PoolImpl_PooledVirtualMemory_ReleaseUpTo_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_PooledVirtualMemory_ptr {
    __assume_valid_range_3def(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_PooledVirtualMemory_ptr_ref(__first, __last) {
        if __invoke_Lambda_ref_196c(__pred, __invoke___identity_ref_6b83(*__proj, __first.op_deref())) {
            break;
        }
        __wrap_iter_PooledVirtualMemory_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_4456(
    mut __first: __wrap_iter_PooledPage_ptr,
    mut __last: __wrap_iter_PooledPage_ptr,
    __pred: *mut MemoryPool_PoolImpl_PooledPage_ReleaseUpTo_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_PooledPage_ptr {
    __assume_valid_range_6548(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_PooledPage_ptr_ref(__first, __last) {
        if __Cr___invoke_Lambda_ref_PooledPage_ref_Lambda_ref_PooledPage_ref_88_8c60c(
            __pred,
            __invoke___identity_ref_PooledPage_ref(*__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter_PooledPage_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_8382(
    mut __first: __wrap_iter_PooledPage_ptr,
    mut __last: __wrap_iter_PooledPage_ptr,
    __pred: *mut MemoryPool_LargePagePoolImpl_ReleaseUpTo_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_PooledPage_ptr {
    __assume_valid_range_6548(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_PooledPage_ptr_ref(__first, __last) {
        if __Cr___invoke_Lambda_ref_PooledPage_ref_Lambda_ref_PooledPage_ref_88_adf45(
            __pred,
            __invoke___identity_ref_PooledPage_ref(*__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter_PooledPage_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_ea62(
    mut __first: __wrap_iter_WeakScriptHandle_ptr,
    mut __last: __wrap_iter_WeakScriptHandle_ptr,
    __pred: *mut WasmEngine_GetOrCreateScript_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_WeakScriptHandle_ptr {
    __assume_valid_range_ac3e(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_WeakScriptHandle_ptr_ref(__first, __last) {
        if __invoke_Lambda_ref_WeakScriptHandle_ref(__pred, __invoke___identity_ref_36d8(*__proj, __first.op_deref())) {
            break;
        }
        __wrap_iter_WeakScriptHandle_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_a14a(
    mut __first: *mut pair_InstanceType_MapRef,
    mut __last: *mut pair_InstanceType_MapRef,
    __pred: *mut MaglevGraphBuilder_BuildCollectionIteratorStep_Lambda_call_Lambda,
    __proj: *mut __identity,
) -> *mut pair_InstanceType_MapRef {
    __assume_valid_range_7686(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_0967(__pred, *__invoke___identity_ref_5065(*__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_927a(
    mut __first: *mut pair_String16_5977,
    mut __last: *mut pair_String16_5977,
    __pred: *mut __find_generic_288f_Lambda,
    __proj: *mut __identity,
) -> *mut pair_String16_5977 {
    __assume_valid_range_d5f2(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_5ac0(__pred, __invoke___identity_ref_6ae7(*__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_4e73(
    mut __first: *mut __Cr_pair_fn_void_ptr_b2c61,
    mut __last: *mut __Cr_pair_fn_void_ptr_b2c61,
    __pred: *mut __find_generic_0f90_Lambda,
    __proj: *mut __identity,
) -> *mut __Cr_pair_fn_void_ptr_b2c61 {
    __assume_valid_range_eeca(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_pair_fn_void_ptr_ref_Lambda_ref_pair_fn_void_ptr_ref_88_b2175(
            __pred,
            *__invoke___identity_ref_de8c(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_14b2(
    mut __first: *mut __Cr_pair_fn_void_ptr_77475,
    mut __last: *mut __Cr_pair_fn_void_ptr_77475,
    __pred: *mut __find_generic_dc94_Lambda,
    __proj: *mut __identity,
) -> *mut __Cr_pair_fn_void_ptr_77475 {
    __assume_valid_range_d676(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_pair_fn_void_ptr_ref_Lambda_ref_pair_fn_void_ptr_ref_88_d6b6d(
            __pred,
            *__invoke___identity_ref_5a70(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_c495(
    mut __first: reverse_iterator___wrap_iter_PreFinalizer_ptr,
    __last: reverse_iterator___wrap_iter_PreFinalizer_ptr,
    __pred: *mut PreFinalizerHandler_InvokePreFinalizers_Lambda,
    __proj: *mut __identity,
) -> reverse_iterator___wrap_iter_PreFinalizer_ptr {
    while op_ne_a78c(__first, __last) {
        if __invoke_Lambda_ref_PreFinalizer_ref(
            __pred,
            *__invoke___identity_ref_PreFinalizer_ref(*__proj, __first.op_deref()),
        ) {
            break;
        }
        reverse_iterator___wrap_iter_PreFinalizer_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_2711(
    mut __first: reverse_iterator_29da,
    __last: reverse_iterator_29da,
    __pred: *mut CpuProfilesCollection_StopProfiling_Lambda,
    __proj: __identity,
) -> reverse_iterator_29da {
    while op_ne_8ef3(__first, __last) {
        if __invoke_Lambda_ref_b12e(__pred, *__invoke___identity_ref_dbfc(__proj, __first.op_deref())) {
            break;
        }
        reverse_iterator_29da::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_3d20(
    mut __first: reverse_iterator_29da,
    __last: reverse_iterator_29da,
    __pred: *mut CpuProfilesCollection_Lookup_Lambda,
    __proj: __identity,
) -> reverse_iterator_29da {
    while op_ne_8ef3(__first, __last) {
        if __invoke_Lambda_ref_9be4(__pred, __invoke___identity_ref_dbfc(__proj, __first.op_deref())) {
            break;
        }
        reverse_iterator_29da::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_143c(
    mut __first: *mut __Cr_shared_ptr_BackingStore_908c5,
    mut __last: *mut __Cr_shared_ptr_BackingStore_908c5,
    __pred: *mut __find_generic_715b_Lambda,
    __proj: *mut __identity,
) -> *mut __Cr_shared_ptr_BackingStore_908c5 {
    __assume_valid_range_d296(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_cee3(__pred, *__invoke___identity_ref_599a(*__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_string_ptr_6307(
    mut __first: *mut string,
    mut __last: *mut string,
    __pred: *mut __find_generic_string_ptr_acbf_Lambda,
    __proj: *mut __identity,
) -> *mut string {
    __Cr___assume_valid_range_string_ptr_ref_string_ptr_ref_string_ptr_ref_string_ptr_ref_56_146e3(
        &raw mut __first,
        &raw mut __last,
    );
    while __first != __last {
        if __invoke_Lambda_ref_string_ref(
            __pred,
            __Cr___invoke___identity_ref_string_ref___identity_ref_string_ref_88_27335(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_u32_ptr_u32_ptr_8771(
    mut __first: *mut u32,
    mut __last: *mut u32,
    __pred: *mut __all_of_u32_ptr_u32_ptr_81b5_Lambda,
    __proj: *mut __identity,
) -> *mut u32 {
    __assume_valid_range_u32_ptr_ref_u32_ptr_ref(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_3c6e4(
            __pred,
            *__Cr___invoke___identity_ref_u32_ref___identity_ref_u32_ref_88_5c1ac(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_u32_ptr_u32_ptr_fddb(
    mut __first: *mut u32,
    mut __last: *mut u32,
    __pred: *mut __all_of_u32_ptr_u32_ptr_1c1a_Lambda,
    __proj: *mut __identity,
) -> *mut u32 {
    __assume_valid_range_u32_ptr_ref_u32_ptr_ref(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_aa11c(
            __pred,
            *__Cr___invoke___identity_ref_u32_ref___identity_ref_u32_ref_88_5c1ac(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_u32_ptr_u32_ptr_17f0(
    mut __first: *mut u32,
    mut __last: *mut u32,
    __pred: *mut __all_of_u32_ptr_u32_ptr_8956_Lambda,
    __proj: *mut __identity,
) -> *mut u32 {
    __assume_valid_range_u32_ptr_ref_u32_ptr_ref(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_9cd50(
            __pred,
            *__Cr___invoke___identity_ref_u32_ref___identity_ref_u32_ref_88_5c1ac(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_usize_ptr_8324(
    mut __first: *mut usize,
    mut __last: *mut usize,
    __pred: *mut __all_of_usize_ptr_a582_Lambda,
    __proj: *mut __identity,
) -> *mut usize {
    __Cr___assume_valid_range_usize_ptr_ref_usize_ptr_ref_usize_ptr_ref_usize_ptr_ref_56_d505b(
        &raw mut __first,
        &raw mut __last,
    );
    while __first != __last {
        if __Cr___invoke_Lambda_ref_usize_ref_Lambda_ref_usize_ref_88_2a0e0(
            __pred,
            *__Cr___invoke___identity_ref_usize_ref___identity_ref_usize_ref_88_6c0b9(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_usize_ptr_d384(
    mut __first: *mut usize,
    mut __last: *mut usize,
    __pred: *mut __find_generic_usize_ptr_9c99_Lambda,
    __proj: *mut __identity,
) -> *mut usize {
    __Cr___assume_valid_range_usize_ptr_ref_usize_ptr_ref_usize_ptr_ref_usize_ptr_ref_56_d505b(
        &raw mut __first,
        &raw mut __last,
    );
    while __first != __last {
        if __Cr___invoke_Lambda_ref_usize_ref_Lambda_ref_usize_ref_88_ffa9c(
            __pred,
            *__Cr___invoke___identity_ref_usize_ref___identity_ref_usize_ref_88_6c0b9(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_6c6d(
    mut __first: *mut *mut GCRootsProvider,
    mut __last: *mut *mut GCRootsProvider,
    __pred: *mut __find_generic_18d6_Lambda,
    __proj: *mut __identity,
) -> *mut *mut GCRootsProvider {
    __assume_valid_range_616d(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_a27c(__pred, *__invoke___identity_ref_4609(*__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_9c7b(
    mut __first: *mut *mut HeapObjectAllocationTracker,
    mut __last: *mut *mut HeapObjectAllocationTracker,
    __pred: *mut __find_generic_a597_Lambda,
    __proj: *mut __identity,
) -> *mut *mut HeapObjectAllocationTracker {
    __assume_valid_range_3dce(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_f8fd(__pred, *__invoke___identity_ref_d3b7(*__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_Isolate_ptr_ptr_0d9c(
    mut __first: *mut *mut Isolate,
    mut __last: *mut *mut Isolate,
    __pred: *mut __find_generic_Isolate_ptr_ptr_9993_Lambda,
    __proj: *mut __identity,
) -> *mut *mut Isolate {
    __assume_valid_range_1531(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_Isolate_ptr_ref_Lambda_ref_Isolate_ptr_ref_88_1d212(
            __pred,
            *__Cr___invoke___identity_ref_Isolate_ptr_ref___identity_ref_Isolate_ptr_ref_88_e20ff(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_Job_ptr_ptr_6501(
    mut __first: *mut *mut LazyCompileDispatcher_Job,
    mut __last: *mut *mut LazyCompileDispatcher_Job,
    __pred: *mut __find_generic_Job_ptr_ptr_aa6a_Lambda,
    __proj: *mut __identity,
) -> *mut *mut LazyCompileDispatcher_Job {
    __assume_valid_range_Job_ptr_ptr_ref_Job_ptr_ptr_ref(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_Job_ptr_ref(__pred, *__invoke___identity_ref_Job_ptr_ref(*__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_0107(
    mut __first: *mut *mut LogEventListener,
    mut __last: *mut *mut LogEventListener,
    __pred: *mut __find_generic_8c16_Lambda,
    __proj: *mut __identity,
) -> *mut *mut LogEventListener {
    __assume_valid_range_e190(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_6e9b(__pred, *__invoke___identity_ref_8441(*__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_af2a(
    mut __first: *mut *mut MutablePage,
    mut __last: *mut *mut MutablePage,
    __pred: *mut __find_generic_7cd6_Lambda,
    __proj: *mut __identity,
) -> *mut *mut MutablePage {
    __assume_valid_range_af1e(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_MutablePage_ptr_ref(__pred, *__invoke___identity_ref_dfc3(*__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_5f6a(
    mut __first: *mut *mut NormalPage,
    mut __last: *mut *mut NormalPage,
    __pred: *mut __find_generic_4597_Lambda,
    __proj: *mut __identity,
) -> *mut *mut NormalPage {
    __assume_valid_range_883c(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_NormalPage_ptr_ref(__pred, *__invoke___identity_ref_eef7(*__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_Zone_ptr_ptr_5b61(
    mut __first: *mut *mut Zone,
    mut __last: *mut *mut Zone,
    __pred: *mut __find_generic_Zone_ptr_ptr_d928_Lambda,
    __proj: *mut __identity,
) -> *mut *mut Zone {
    __assume_valid_range_Zone_ptr_ptr_ref_5257(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_Zone_ptr_ref(__pred, *__invoke___identity_ref_Zone_ptr_ref(*__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_const_iterator_0896(
    mut __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __pred: *mut AnyMapIsHeapNumber_Lambda,
    __proj: *mut __identity,
) -> ZoneCompactSet_MapRef_const_iterator {
    while __first.op_ne(__last) {
        let mut t_3: MapRef = __first.op_deref();
        if __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_131bd(
            __pred,
            *__invoke___identity_ref_MapRef(*__proj, &raw mut t_3),
        ) {
            break;
        }
        ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_const_iterator_d2a0(
    mut __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __pred: *mut MapInference_AnyOfInstanceTypesUnsafe_Lambda,
    __proj: *mut __identity,
) -> ZoneCompactSet_MapRef_const_iterator {
    while __first.op_ne(__last) {
        let mut t_3: MapRef = __first.op_deref();
        if __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_691ea(
            __pred,
            *__invoke___identity_ref_MapRef(*__proj, &raw mut t_3),
        ) {
            break;
        }
        ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_const_iterator_b82a(
    mut __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __pred: *mut MaglevGraphBuilder_TryReduceArrayIteratingBuiltin_Lambda_call_Lambda_call_Lambda,
    __proj: *mut __identity,
) -> ZoneCompactSet_MapRef_const_iterator {
    while __first.op_ne(__last) {
        let mut t_3: MapRef = __first.op_deref();
        if __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_aa3c5(
            __pred,
            *__invoke___identity_ref_MapRef(*__proj, &raw mut t_3),
        ) {
            break;
        }
        ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_const_iterator_185c(
    mut __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __pred: *mut MaglevGraphBuilder_TryReduceArrayPrototypeSort_Lambda_9693,
    __proj: *mut __identity,
) -> ZoneCompactSet_MapRef_const_iterator {
    while __first.op_ne(__last) {
        let mut t_3: MapRef = __first.op_deref();
        if __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_078d9(
            __pred,
            *__invoke___identity_ref_MapRef(*__proj, &raw mut t_3),
        ) {
            break;
        }
        ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_const_iterator_872c(
    mut __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __pred: *mut maglev_MaglevGraphBuilder_TryReduceArrayPrototypeSort_Lambda_call_Lambda_9772_a28de,
    __proj: *mut __identity,
) -> ZoneCompactSet_MapRef_const_iterator {
    while __first.op_ne(__last) {
        let mut t_3: MapRef = __first.op_deref();
        if __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_1e32e(
            __pred,
            *__invoke___identity_ref_MapRef(*__proj, &raw mut t_3),
        ) {
            break;
        }
        ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_const_iterator_db01(
    mut __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __pred: *mut KnownNodeAspects_ClearUnstableNodeAspectsForElementsTransition_Lambda_680,
    __proj: *mut __identity,
) -> ZoneCompactSet_MapRef_const_iterator {
    while __first.op_ne(__last) {
        let mut t_3: MapRef = __first.op_deref();
        if __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_463ac(
            __pred,
            *__invoke___identity_ref_MapRef(*__proj, &raw mut t_3),
        ) {
            break;
        }
        ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_const_iterator_6e28(
    mut __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __pred: *mut KnownMapsMerger_ZoneCompactSet_MapRef_RequestedMapsAdmitSmis_Lambda,
    __proj: *mut __identity,
) -> ZoneCompactSet_MapRef_const_iterator {
    while __first.op_ne(__last) {
        let mut t_3: MapRef = __first.op_deref();
        if __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_8b678(
            __pred,
            *__invoke___identity_ref_MapRef(*__proj, &raw mut t_3),
        ) {
            break;
        }
        ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_const_iterator_c1ae(
    mut __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __pred: *mut __all_of_const_iterator_45c4_Lambda,
    __proj: *mut __identity,
) -> ZoneCompactSet_MapRef_const_iterator {
    while __first.op_ne(__last) {
        let mut t_3: MapRef = __first.op_deref();
        if __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_5e03e(
            __pred,
            *__invoke___identity_ref_MapRef(*__proj, &raw mut t_3),
        ) {
            break;
        }
        ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_const_iterator_57cc(
    mut __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __pred: *mut __all_of_const_iterator_4895_Lambda,
    __proj: *mut __identity,
) -> ZoneCompactSet_MapRef_const_iterator {
    while __first.op_ne(__last) {
        let mut t_3: MapRef = __first.op_deref();
        if __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_3b804(
            __pred,
            *__invoke___identity_ref_MapRef(*__proj, &raw mut t_3),
        ) {
            break;
        }
        ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_const_iterator_740b(
    mut __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __pred: *mut __all_of_const_iterator_5170_Lambda,
    __proj: *mut __identity,
) -> ZoneCompactSet_MapRef_const_iterator {
    while __first.op_ne(__last) {
        let mut t_3: MapRef = __first.op_deref();
        if __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_cfccd(
            __pred,
            *__invoke___identity_ref_MapRef(*__proj, &raw mut t_3),
        ) {
            break;
        }
        ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_const_iterator_09be(
    mut __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __pred: *mut __all_of_const_iterator_5bc8_Lambda,
    __proj: *mut __identity,
) -> ZoneCompactSet_MapRef_const_iterator {
    while __first.op_ne(__last) {
        let mut t_3: MapRef = __first.op_deref();
        if __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_9fedd(
            __pred,
            *__invoke___identity_ref_MapRef(*__proj, &raw mut t_3),
        ) {
            break;
        }
        ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_const_iterator_0e10(
    mut __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __pred: *mut __all_of_const_iterator_afa3_Lambda,
    __proj: *mut __identity,
) -> ZoneCompactSet_MapRef_const_iterator {
    while __first.op_ne(__last) {
        let mut t_3: MapRef = __first.op_deref();
        if __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_5bbf3(
            __pred,
            *__invoke___identity_ref_MapRef(*__proj, &raw mut t_3),
        ) {
            break;
        }
        ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_const_iterator_4710(
    mut __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __pred: *mut __all_of_const_iterator_467f_Lambda,
    __proj: *mut __identity,
) -> ZoneCompactSet_MapRef_const_iterator {
    while __first.op_ne(__last) {
        let mut t_3: MapRef = __first.op_deref();
        if __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_b77ce(
            __pred,
            *__invoke___identity_ref_MapRef(*__proj, &raw mut t_3),
        ) {
            break;
        }
        ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_const_iterator_0e02(
    mut __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __pred: *mut __all_of_const_iterator_2549_Lambda,
    __proj: *mut __identity,
) -> ZoneCompactSet_MapRef_const_iterator {
    while __first.op_ne(__last) {
        let mut t_3: MapRef = __first.op_deref();
        if __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_d55ac(
            __pred,
            *__invoke___identity_ref_MapRef(*__proj, &raw mut t_3),
        ) {
            break;
        }
        ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_const_iterator_e38e(
    mut __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __pred: *mut __all_of_const_iterator_b186_Lambda,
    __proj: *mut __identity,
) -> ZoneCompactSet_MapRef_const_iterator {
    while __first.op_ne(__last) {
        let mut t_3: MapRef = __first.op_deref();
        if __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_fec6b(
            __pred,
            *__invoke___identity_ref_MapRef(*__proj, &raw mut t_3),
        ) {
            break;
        }
        ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_const_iterator_11b6(
    mut __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __pred: *mut __find_generic_const_iterator_3e61_Lambda,
    __proj: *mut __identity,
) -> ZoneCompactSet_MapRef_const_iterator {
    while __first.op_ne(__last) {
        let mut t_3: MapRef = __first.op_deref();
        if __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_b37ce(
            __pred,
            *__invoke___identity_ref_MapRef(*__proj, &raw mut t_3),
        ) {
            break;
        }
        ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_c8fd(
    mut __first: *mut *mut GraphDecorator,
    mut __last: *mut *mut GraphDecorator,
    __pred: *mut __find_generic_e422_Lambda,
    __proj: *mut __identity,
) -> *mut *mut GraphDecorator {
    __assume_valid_range_9847(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_c38c(__pred, *__invoke___identity_ref_a63b(*__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_d89f(
    mut __first: *mut InstructionOperand,
    mut __last: *mut InstructionOperand,
    __pred: *mut __find_generic_e70b_Lambda,
    __proj: *mut __identity,
) -> *mut InstructionOperand {
    __assume_valid_range_0ce5(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_8795(__pred, __invoke___identity_ref_31de(*__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_3ac5(
    mut __first: *mut *mut InstructionScheduler_ScheduleGraphNode,
    mut __last: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __pred: *mut __find_generic_63bb_Lambda,
    __proj: *mut __identity,
) -> *mut *mut InstructionScheduler_ScheduleGraphNode {
    __assume_valid_range_0ef4(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_372d(__pred, *__invoke___identity_ref_e27e(*__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_MapRef_ptr_26f6(
    mut __first: *mut MapRef,
    mut __last: *mut MapRef,
    __pred: *mut JSNativeContextSpecialization_RemoveImpossibleMaps_Lambda,
    __proj: *mut __identity,
) -> *mut MapRef {
    __Cr___assume_valid_range_MapRef_ptr_ref_MapRef_ptr_ref_MapRef_ptr_ref_MapRef_ptr_ref_56_d2c41(
        &raw mut __first,
        &raw mut __last,
    );
    while __first != __last {
        if __Cr___invoke_Lambda_ref_MapRef_ref_Lambda_ref_MapRef_ref_88_78cc3(
            __pred,
            *__Cr___invoke___identity_ref_MapRef_ref___identity_ref_MapRef_ref_88_e6321(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_const_iterator_061a(
    mut __first: Node_Uses_const_iterator,
    __last: Node_Uses_const_iterator,
    __pred: *mut __all_of_const_iterator_0c21_Lambda,
    __proj: __identity,
) -> Node_Uses_const_iterator {
    while __first.op_ne(__last) {
        if __Cr___invoke_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_88_dae6f(
            __pred,
            *__invoke___identity_ref_Node_ptr(__proj, &mut __first.op_deref()),
        ) {
            break;
        }
        Node_Uses_const_iterator::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_RpoNumber_ptr_1ecc(
    mut __first: *mut RpoNumber,
    mut __last: *mut RpoNumber,
    __pred: *mut InstructionSequence_ComputeAssemblyOrder_Lambda,
    __proj: *mut __identity,
) -> *mut RpoNumber {
    __assume_valid_range_b28b(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_RpoNumber_ref(__pred, *__invoke___identity_ref_RpoNumber_ref(*__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_7e30(
    mut __first: *mut *mut SpillRange,
    mut __last: *mut *mut SpillRange,
    __pred: *mut OperandAssigner_AssignSpillSlots_Lambda,
    __proj: *mut __identity,
) -> *mut *mut SpillRange {
    __assume_valid_range_dc48(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_SpillRange_ptr_ref(__pred, *__invoke___identity_ref_d7af(*__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_301a(
    mut __first: *mut *mut TopLevelLiveRange,
    mut __last: *mut *mut TopLevelLiveRange,
    __pred: *mut __find_generic_1ee7_Lambda,
    __proj: *mut __identity,
) -> *mut *mut TopLevelLiveRange {
    __assume_valid_range_e58a(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_d7d2(__pred, *__invoke___identity_ref_516e(*__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_UseInterval_ptr_f0e0(
    mut __first: *mut UseInterval,
    mut __last: *mut UseInterval,
    __pred: *mut LiveRange_NextEndAfter_Lambda,
    __proj: *mut __identity,
) -> *mut UseInterval {
    __assume_valid_range_95c5(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_UseInterval_ref_Lambda_ref_UseInterval_ref_88_c06a2(
            __pred,
            *__Cr___invoke___identity_ref_UseInterval_ref___identity_ref_UseInterval_ref_88_d0839(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_UseInterval_ptr_761c(
    mut __first: *mut UseInterval,
    mut __last: *mut UseInterval,
    __pred: *mut LiveRange_NextStartAfter_Lambda,
    __proj: *mut __identity,
) -> *mut UseInterval {
    __assume_valid_range_95c5(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_UseInterval_ref_Lambda_ref_UseInterval_ref_88_b4d12(
            __pred,
            *__Cr___invoke___identity_ref_UseInterval_ref___identity_ref_UseInterval_ref_88_d0839(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_c171(
    mut __first: *mut *mut UsePosition,
    mut __last: *mut *mut UsePosition,
    __pred: *mut TopLevelLiveRange_AddUsePosition_Lambda,
    __proj: *mut __identity,
) -> *mut *mut UsePosition {
    __assume_valid_range_9957(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_UsePosition_ptr_ref_Lambda_ref_UsePosition_ptr_ref_88_bce2f(
            __pred,
            *__invoke___identity_ref_1045(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_34b5(
    mut __first: *const *mut UsePosition,
    mut __last: *const *mut UsePosition,
    __pred: *mut LiveRange_NextUsePositionRegisterIsBeneficial_Lambda,
    __proj: *mut __identity,
) -> *const *mut UsePosition {
    __assume_valid_range_2860(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_UsePosition_ptr_ref_Lambda_ref_UsePosition_ptr_ref_88_795a5(
            __pred,
            *__invoke___identity_ref_6b99(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_538c(
    mut __first: *const *mut UsePosition,
    mut __last: *const *mut UsePosition,
    __pred: *mut LiveRange_NextUsePositionSpillDetrimental_Lambda,
    __proj: *mut __identity,
) -> *const *mut UsePosition {
    __assume_valid_range_2860(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_UsePosition_ptr_ref_Lambda_ref_UsePosition_ptr_ref_88_cbb94(
            __pred,
            *__invoke___identity_ref_6b99(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_1e11(
    mut __first: *const *mut UsePosition,
    mut __last: *const *mut UsePosition,
    __pred: *mut LiveRange_NextRegisterPosition_Lambda,
    __proj: *mut __identity,
) -> *const *mut UsePosition {
    __assume_valid_range_2860(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_UsePosition_ptr_ref_Lambda_ref_UsePosition_ptr_ref_88_45d60(
            __pred,
            *__invoke___identity_ref_6b99(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_8f45(
    mut __first: *mut EffectHandler,
    mut __last: *mut EffectHandler,
    __pred: *mut Assembler_GraphVisitor_18f2_SplitEdge_Lambda,
    __proj: *mut __identity,
) -> *mut EffectHandler {
    __assume_valid_range_6bdf(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_51f7b(
            __pred,
            __invoke___identity_ref_EffectHandler_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_d1a9(
    mut __first: *mut EffectHandler,
    mut __last: *mut EffectHandler,
    __pred: *mut Assembler_ee4f_SplitEdge_Lambda,
    __proj: *mut __identity,
) -> *mut EffectHandler {
    __assume_valid_range_6bdf(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_025e4(
            __pred,
            __invoke___identity_ref_EffectHandler_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_042c(
    mut __first: *mut EffectHandler,
    mut __last: *mut EffectHandler,
    __pred: *mut Assembler_3cdf_SplitEdge_Lambda,
    __proj: *mut __identity,
) -> *mut EffectHandler {
    __assume_valid_range_6bdf(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_7f59b(
            __pred,
            __invoke___identity_ref_EffectHandler_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_f197(
    mut __first: *mut EffectHandler,
    mut __last: *mut EffectHandler,
    __pred: *mut Assembler_GraphVisitor_a18e_SplitEdge_Lambda,
    __proj: *mut __identity,
) -> *mut EffectHandler {
    __assume_valid_range_6bdf(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_0e7dd(
            __pred,
            __invoke___identity_ref_EffectHandler_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_dd29(
    mut __first: *mut EffectHandler,
    mut __last: *mut EffectHandler,
    __pred: *mut Assembler_GraphVisitor_83cf_SplitEdge_Lambda,
    __proj: *mut __identity,
) -> *mut EffectHandler {
    __assume_valid_range_6bdf(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_36f80(
            __pred,
            __invoke___identity_ref_EffectHandler_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_9766(
    mut __first: *mut EffectHandler,
    mut __last: *mut EffectHandler,
    __pred: *mut Assembler_GraphVisitor_5b86_SplitEdge_Lambda,
    __proj: *mut __identity,
) -> *mut EffectHandler {
    __assume_valid_range_6bdf(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_b84c9(
            __pred,
            __invoke___identity_ref_EffectHandler_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_20d0(
    mut __first: *mut EffectHandler,
    mut __last: *mut EffectHandler,
    __pred: *mut Assembler_GraphVisitor_8128_SplitEdge_Lambda,
    __proj: *mut __identity,
) -> *mut EffectHandler {
    __assume_valid_range_6bdf(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_441fc(
            __pred,
            __invoke___identity_ref_EffectHandler_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_30d0(
    mut __first: *mut EffectHandler,
    mut __last: *mut EffectHandler,
    __pred: *mut Assembler_GraphVisitor_c1bf_SplitEdge_Lambda,
    __proj: *mut __identity,
) -> *mut EffectHandler {
    __assume_valid_range_6bdf(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_13c88(
            __pred,
            __invoke___identity_ref_EffectHandler_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_cdb9(
    mut __first: *mut EffectHandler,
    mut __last: *mut EffectHandler,
    __pred: *mut Assembler_GraphVisitor_9720_SplitEdge_Lambda,
    __proj: *mut __identity,
) -> *mut EffectHandler {
    __assume_valid_range_6bdf(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_82d68(
            __pred,
            __invoke___identity_ref_EffectHandler_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_88e9(
    mut __first: *mut EffectHandler,
    mut __last: *mut EffectHandler,
    __pred: *mut Assembler_GraphVisitor_bef9_SplitEdge_Lambda,
    __proj: *mut __identity,
) -> *mut EffectHandler {
    __assume_valid_range_6bdf(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_a3cfa(
            __pred,
            __invoke___identity_ref_EffectHandler_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_1fc7(
    mut __first: *mut EffectHandler,
    mut __last: *mut EffectHandler,
    __pred: *mut Assembler_GraphVisitor_81c9_SplitEdge_Lambda,
    __proj: *mut __identity,
) -> *mut EffectHandler {
    __assume_valid_range_6bdf(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_5b6c7(
            __pred,
            __invoke___identity_ref_EffectHandler_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_88e4(
    mut __first: *mut EffectHandler,
    mut __last: *mut EffectHandler,
    __pred: *mut Assembler_GraphVisitor_23d7_SplitEdge_Lambda,
    __proj: *mut __identity,
) -> *mut EffectHandler {
    __assume_valid_range_6bdf(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_ac5b9(
            __pred,
            __invoke___identity_ref_EffectHandler_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_06a7(
    mut __first: *mut EffectHandler,
    mut __last: *mut EffectHandler,
    __pred: *mut Assembler_9a5c_SplitEdge_Lambda,
    __proj: *mut __identity,
) -> *mut EffectHandler {
    __assume_valid_range_6bdf(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_41a28(
            __pred,
            __invoke___identity_ref_EffectHandler_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_5253(
    mut __first: *mut EffectHandler,
    mut __last: *mut EffectHandler,
    __pred: *mut Assembler_GraphVisitor_SplitEdge_Lambda,
    __proj: *mut __identity,
) -> *mut EffectHandler {
    __assume_valid_range_6bdf(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_e3351(
            __pred,
            __invoke___identity_ref_EffectHandler_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_1e4c(
    mut __first: *mut EffectHandler,
    mut __last: *mut EffectHandler,
    __pred: *mut Assembler_GraphVisitor_WasmShuffleReducer_SplitEdge_Lambda,
    __proj: *mut __identity,
) -> *mut EffectHandler {
    __assume_valid_range_6bdf(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_b915d(
            __pred,
            __invoke___identity_ref_EffectHandler_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_eb91(
    mut __first: *mut EffectHandler,
    mut __last: *mut EffectHandler,
    __pred: *mut Assembler_GraphVisitor_e513_SplitEdge_Lambda,
    __proj: *mut __identity,
) -> *mut EffectHandler {
    __assume_valid_range_6bdf(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_7982c(
            __pred,
            __invoke___identity_ref_EffectHandler_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_9d7b(
    mut __first: *mut EffectHandler,
    mut __last: *mut EffectHandler,
    __pred: *mut Assembler_GraphVisitor_1865_SplitEdge_Lambda,
    __proj: *mut __identity,
) -> *mut EffectHandler {
    __assume_valid_range_6bdf(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_62901(
            __pred,
            __invoke___identity_ref_EffectHandler_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_acfb(
    mut __first: *mut EffectHandler,
    mut __last: *mut EffectHandler,
    __pred: *mut Assembler_GraphVisitor_0103_SplitEdge_Lambda,
    __proj: *mut __identity,
) -> *mut EffectHandler {
    __assume_valid_range_6bdf(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_c8935(
            __pred,
            __invoke___identity_ref_EffectHandler_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_a5ff(
    mut __first: *mut EffectHandler,
    mut __last: *mut EffectHandler,
    __pred: *mut Assembler_728f_SplitEdge_Lambda,
    __proj: *mut __identity,
) -> *mut EffectHandler {
    __assume_valid_range_6bdf(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_e6ed0(
            __pred,
            __invoke___identity_ref_EffectHandler_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_1770(
    mut __first: *mut EffectHandler,
    mut __last: *mut EffectHandler,
    __pred: *mut Assembler_GraphVisitor_0a00_SplitEdge_Lambda,
    __proj: *mut __identity,
) -> *mut EffectHandler {
    __assume_valid_range_6bdf(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_99f07(
            __pred,
            __invoke___identity_ref_EffectHandler_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_66ca(
    mut __first: *mut EffectHandler,
    mut __last: *mut EffectHandler,
    __pred: *mut Assembler_GraphVisitor_9ab6_SplitEdge_Lambda,
    __proj: *mut __identity,
) -> *mut EffectHandler {
    __assume_valid_range_6bdf(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_944af(
            __pred,
            __invoke___identity_ref_EffectHandler_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_5695(
    mut __first: *mut EffectHandler,
    mut __last: *mut EffectHandler,
    __pred: *mut Assembler_GraphVisitor_ba3d_SplitEdge_Lambda,
    __proj: *mut __identity,
) -> *mut EffectHandler {
    __assume_valid_range_6bdf(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_13aac(
            __pred,
            __invoke___identity_ref_EffectHandler_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_733b(
    mut __first: *mut EffectHandler,
    mut __last: *mut EffectHandler,
    __pred: *mut Assembler_GraphVisitor_c47c_SplitEdge_Lambda,
    __proj: *mut __identity,
) -> *mut EffectHandler {
    __assume_valid_range_6bdf(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_9af31(
            __pred,
            __invoke___identity_ref_EffectHandler_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_a5d9(
    mut __first: *mut EffectHandler,
    mut __last: *mut EffectHandler,
    __pred: *mut Assembler_GraphVisitor_7bc5_SplitEdge_Lambda,
    __proj: *mut __identity,
) -> *mut EffectHandler {
    __assume_valid_range_6bdf(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_b13a8(
            __pred,
            __invoke___identity_ref_EffectHandler_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_8491(
    mut __first: *mut EffectHandler,
    mut __last: *mut EffectHandler,
    __pred: *mut Assembler_GraphVisitor_242c_SplitEdge_Lambda,
    __proj: *mut __identity,
) -> *mut EffectHandler {
    __assume_valid_range_6bdf(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_183be(
            __pred,
            __invoke___identity_ref_EffectHandler_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_5c15(
    mut __first: *mut EffectHandler,
    mut __last: *mut EffectHandler,
    __pred: *mut Assembler_GraphVisitor_WasmRevecReducer_SplitEdge_Lambda,
    __proj: *mut __identity,
) -> *mut EffectHandler {
    __assume_valid_range_6bdf(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_512f7(
            __pred,
            __invoke___identity_ref_EffectHandler_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_a4ce(
    mut __first: *mut EffectHandler,
    mut __last: *mut EffectHandler,
    __pred: *mut Assembler_ReschedulingReducer_GraphVisitor_SplitEdge_Lambda,
    __proj: *mut __identity,
) -> *mut EffectHandler {
    __assume_valid_range_6bdf(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_d3751(
            __pred,
            __invoke___identity_ref_EffectHandler_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_c4f8(
    mut __first: *mut EffectHandler,
    mut __last: *mut EffectHandler,
    __pred: *mut Assembler_GraphVisitor_46d9_SplitEdge_Lambda,
    __proj: *mut __identity,
) -> *mut EffectHandler {
    __assume_valid_range_6bdf(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_bda19(
            __pred,
            __invoke___identity_ref_EffectHandler_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_73eb(
    mut __first: *mut EffectHandler,
    mut __last: *mut EffectHandler,
    __pred: *mut Assembler_GraphVisitor_a13d_SplitEdge_Lambda,
    __proj: *mut __identity,
) -> *mut EffectHandler {
    __assume_valid_range_6bdf(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_4ecba(
            __pred,
            __invoke___identity_ref_EffectHandler_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_Case_ptr_c481(
    mut __first: *mut SwitchOp_Case,
    mut __last: *mut SwitchOp_Case,
    __pred: *mut IsUnlikelySuccessor_Lambda,
    __proj: *mut __identity,
) -> *mut SwitchOp_Case {
    __assume_valid_range_Case_ptr_ref_Case_ptr_ref(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_Case_ref(__pred, *__invoke___identity_ref_Case_ref(*__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_e206(
    mut __first: *mut *mut BasicBlock,
    mut __last: *mut *mut BasicBlock,
    __pred: *mut __find_generic_50fb_Lambda,
    __proj: *mut __identity,
) -> *mut *mut BasicBlock {
    __assume_valid_range_3108(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_BasicBlock_ptr_ref_Lambda_ref_BasicBlock_ptr_ref_88_db28a(
            __pred,
            *__invoke___identity_ref_edfc(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_f33e(
    mut __first: *mut MaglevLoopPeelInfo,
    mut __last: *mut MaglevLoopPeelInfo,
    __pred: *mut MaglevLoopPeeler_ResolveLoopHeader_Lambda,
    __proj: *mut __identity,
) -> *mut MaglevLoopPeelInfo {
    __assume_valid_range_ca85(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_1e95(__pred, __invoke___identity_ref_1492(*__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_Node_ptr_ptr_dc04(
    mut __first: *mut *mut Node,
    mut __last: *mut *mut Node,
    __pred: *mut __find_generic_Node_ptr_ptr_3df7_Lambda,
    __proj: *mut __identity,
) -> *mut *mut Node {
    __assume_valid_range_Node_ptr_ptr_ref_f883(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_Node_ptr_ref(__pred, *__invoke___identity_ref_Node_ptr_ref(*__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_ffbf(
    mut __first: *mut *mut ValueNode,
    mut __last: *mut *mut ValueNode,
    __pred: *mut IsSmallFunction_Lambda,
    __proj: *mut identity,
) -> *mut *mut ValueNode {
    __assume_valid_range_d7bb(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_ValueNode_ptr_ref(__pred, *__invoke_identity_ref_ValueNode_ptr_ref(*__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_CatchCase_ptr_e664(
    mut __first: *mut CatchCase,
    mut __last: *mut CatchCase,
    __pred: *mut WasmFullDecoder_NoValidationTag_LiftoffCompiler_HasCatchAll_Lambda,
    __proj: *mut __identity,
) -> *mut CatchCase {
    __assume_valid_range_577b(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_CatchCase_ref_Lambda_ref_CatchCase_ref_88_b855f(
            __pred,
            __invoke___identity_ref_CatchCase_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_CatchCase_ptr_679c(
    mut __first: *mut CatchCase,
    mut __last: *mut CatchCase,
    __pred: *mut WasmFullDecoder_NoValidationTag_cbac_HasCatchAll_Lambda,
    __proj: *mut __identity,
) -> *mut CatchCase {
    __assume_valid_range_577b(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_CatchCase_ref_Lambda_ref_CatchCase_ref_88_7a48b(
            __pred,
            __invoke___identity_ref_CatchCase_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_CatchCase_ptr_3d0f(
    mut __first: *mut CatchCase,
    mut __last: *mut CatchCase,
    __pred: *mut WasmFullDecoder_FullValidationTag_EmptyInterface_HasCatchAll_Lambda,
    __proj: *mut __identity,
) -> *mut CatchCase {
    __assume_valid_range_577b(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_CatchCase_ref_Lambda_ref_CatchCase_ref_88_f7383(
            __pred,
            __invoke___identity_ref_CatchCase_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_CatchCase_ptr_9a72(
    mut __first: *mut CatchCase,
    mut __last: *mut CatchCase,
    __pred: *mut WasmFullDecoder_NoValidationTag_6328_HasCatchAll_Lambda,
    __proj: *mut __identity,
) -> *mut CatchCase {
    __assume_valid_range_577b(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_CatchCase_ref_Lambda_ref_CatchCase_ref_88_2a9a2(
            __pred,
            __invoke___identity_ref_CatchCase_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_Sampler_ptr_ptr_a713(
    mut __first: *mut *mut Sampler,
    mut __last: *mut *mut Sampler,
    __pred: *mut __find_generic_Sampler_ptr_ptr_fa7e_Lambda,
    __proj: *mut __identity,
) -> *mut *mut Sampler {
    __assume_valid_range_f829(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_Sampler_ptr_ref(__pred, *__invoke___identity_ref_Sampler_ptr_ref(*__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_String16_ptr_1340(
    mut __first: *mut String16,
    mut __last: *mut String16,
    __pred: *mut __find_generic_String16_ptr_3d0d_Lambda,
    __proj: *mut __identity,
) -> *mut String16 {
    __assume_valid_range_String16_ptr_ref_af7f(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_String16_ref(__pred, __invoke___identity_ref_String16_ref(*__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_ffb8(
    mut __first: *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
    mut __last: *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
    __pred: *mut __find_generic_271c_Lambda,
    __proj: *mut __identity,
) -> *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask {
    __assume_valid_range_7300(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_6ac6(__pred, *__invoke___identity_ref_5643(*__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_fn_ptr_fn_ptr_5321(
    mut __first: *mut Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>,
    mut __last: *mut Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>,
    __pred: *mut __find_generic_fn_ptr_fn_ptr_fn___identity_Lambda,
    __proj: *mut __identity,
) -> *mut Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)> {
    __assume_valid_range_fn_ptr_ref_fn_ptr_ref(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_fn_ref(__pred, *__invoke___identity_ref_fn_ref(*__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __Cr_find_if_const_u8_ptr_Lambda_u8_ptr_u8_ptr_Lambda_37_4b518(
    __first: *const u8,
    __last: *const u8,
    mut __pred: JsonParser_u8_GetNextNonWhitespaceToken_Lambda,
) -> *const u8 {
    __find_if_const_u8_ptr_2a0e(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_const_u8_ptr_Lambda_u8_ptr_u8_ptr_Lambda_37_9561e(
    __first: *const u8,
    __last: *const u8,
    mut __pred: JsonParser_u8_ScanJsonPropertyKey_Lambda,
) -> *const u8 {
    __find_if_const_u8_ptr_8079(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_const_u16_ptr_Lambda_u16_ptr_u16_ptr_Lambda_37_c02b5(
    __first: *const u16,
    __last: *const u16,
    mut __pred: JsonParser_u16_GetNextNonWhitespaceToken_Lambda,
) -> *const u16 {
    __find_if_const_u16_ptr_0578(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_const_u16_ptr_Lambda_u16_ptr_u16_ptr_Lambda_37_a4ca1(
    __first: *const u16,
    __last: *const u16,
    mut __pred: JsonParser_u16_ScanJsonPropertyKey_Lambda,
) -> *const u16 {
    __find_if_const_u16_ptr_97be(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_const_u16_ptr_Lambda_u16_ptr_u16_ptr_Lambda_37_ba638(
    __first: *const u16,
    __last: *const u16,
    mut __pred: internal_Utf16CharacterStream_AdvanceUntilRange_Lambda_Lambda_Lambda_110_c399d,
) -> *const u16 {
    __find_if_const_u16_ptr_4f3a(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_const_u16_ptr_Lambda_u16_ptr_u16_ptr_Lambda_37_b91a4(
    __first: *const u16,
    __last: *const u16,
    mut __pred: internal_Utf16CharacterStream_AdvanceUntilRange_Lambda_Lambda_Lambda_110_430e9,
) -> *const u16 {
    __find_if_const_u16_ptr_a29e(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_const_u16_ptr_Lambda_u16_ptr_u16_ptr_Lambda_37_0ffc3(
    __first: *const u16,
    __last: *const u16,
    mut __pred: internal_Utf16CharacterStream_AdvanceUntil_Lambda_Lambda_80_5134a,
) -> *const u16 {
    __find_if_const_u16_ptr_3e91(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_const_u16_ptr_Lambda_u16_ptr_u16_ptr_Lambda_37_9e6d5(
    __first: *const u16,
    __last: *const u16,
    mut __pred: internal_Utf16CharacterStream_AdvanceUntil_Lambda_Lambda_80_ac2ff,
) -> *const u16 {
    __find_if_const_u16_ptr_fb32(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_const_u16_ptr_Lambda_u16_ptr_u16_ptr_Lambda_37_d24c3(
    __first: *const u16,
    __last: *const u16,
    mut __pred: internal_Utf16CharacterStream_AdvanceUntil_Lambda_Lambda_80_51155,
) -> *const u16 {
    __find_if_const_u16_ptr_0e47(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_const_u16_ptr_Lambda_u16_ptr_u16_ptr_Lambda_37_9beeb(
    __first: *const u16,
    __last: *const u16,
    mut __pred: internal_Utf16CharacterStream_AdvanceUntil_Lambda_Lambda_80_24c39,
) -> *const u16 {
    __find_if_const_u16_ptr_4239(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_const_MapRef_ptr_Lambda(
    __first: *const MapRef,
    __last: *const MapRef,
    mut __pred: PropertyAccessBuilder_TryFoldLoadConstantDataField_Lambda,
) -> *const MapRef {
    __find_if_const_MapRef_ptr_95ce(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_b064(
    __first: __deque_iterator_437e,
    __last: __deque_iterator_437e,
    mut __pred: V8Debugger_asyncParentFor_Lambda,
) -> __deque_iterator_437e {
    __find_if_3c7b(__first, __last, &raw mut __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_0d73(
    __first: __deque_iterator_31f5,
    __last: __deque_iterator_31f5,
    mut __pred: OptimizingCompileInputQueue_Prioritize_Lambda_397,
) -> __deque_iterator_31f5 {
    __find_if_cf60(__first, __last, &raw mut __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_c9a1(
    __first: __deque_iterator_31f5,
    __last: __deque_iterator_31f5,
    mut __pred: OptimizingCompileInputQueue_Prioritize_Lambda_407,
) -> __deque_iterator_31f5 {
    __find_if_959e(__first, __last, &raw mut __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_ba12(
    __first: __deque_iterator_31f5,
    __last: __deque_iterator_31f5,
    __pred: *mut OptimizingCompileInputQueue_FlushJobsForIsolate_Lambda,
) -> __deque_iterator_31f5 {
    __find_if_132d(__first, __last, __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_7878(
    __first: __deque_iterator_31f5,
    __last: __deque_iterator_31f5,
    mut __pred: OptimizingCompileInputQueue_HasJobForIsolate_Lambda,
) -> __deque_iterator_31f5 {
    __find_if_d05b(__first, __last, &raw mut __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_51a9(
    __first: __deque_iterator_CachedScript_11ce,
    __last: __deque_iterator_CachedScript_11ce,
    mut __pred: V8DebuggerAgentImpl_getScriptSource_Lambda,
) -> __deque_iterator_CachedScript_11ce {
    __find_if_3935(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_f4b9(
    __first: __deque_iterator_CachedScript_11ce,
    __last: __deque_iterator_CachedScript_11ce,
    mut __pred: V8DebuggerAgentImpl_disassembleWasmModule_Lambda,
) -> __deque_iterator_CachedScript_11ce {
    __find_if_bb14(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if___wrap_iter_i8_ptr_Lambda_ref(
    __first: __wrap_iter_i8_ptr,
    __last: __wrap_iter_i8_ptr,
    __pred: *mut NormalizePhaseName_Lambda_61,
) -> __wrap_iter_i8_ptr {
    __find_if_96dc(__first, __last, __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_17ef(
    __first: __wrap_iter_BasePage_ptr_ptr,
    __last: __wrap_iter_BasePage_ptr_ptr,
    mut __pred: PrepareForSweepVisitor_VisitNormalPageSpace_Lambda_932,
) -> __wrap_iter_BasePage_ptr_ptr {
    __find_if_3f5c(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_f6fc(
    __first: __wrap_iter_eba5,
    __last: __wrap_iter_eba5,
    __pred: *mut Isolate_CompactMicrotaskQueues_Lambda,
) -> __wrap_iter_eba5 {
    __find_if_d286(__first, __last, __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if___wrap_iter_f64_ptr_Lambda_ref___wrap_iter_f64_ptr___wrap_iter_f64_ptr_Lambda__cbd28(
    __first: __wrap_iter_f64_ptr,
    __last: __wrap_iter_f64_ptr,
    __pred: *mut FloatOperationTyper_64_Set_Lambda_427,
) -> __wrap_iter_f64_ptr {
    __find_if_af63(__first, __last, __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if___wrap_iter_f64_ptr_Lambda_ref___wrap_iter_f64_ptr___wrap_iter_f64_ptr_Lambda__bdb67(
    __first: __wrap_iter_f64_ptr,
    __last: __wrap_iter_f64_ptr,
    __pred: *mut FloatOperationTyper_64_Set_Lambda_430,
) -> __wrap_iter_f64_ptr {
    __find_if_b03b(__first, __last, __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if___wrap_iter_f64_ptr_Lambda_ref___wrap_iter_f64_ptr___wrap_iter_f64_ptr_Lambda__c240f(
    __first: __wrap_iter_f64_ptr,
    __last: __wrap_iter_f64_ptr,
    __pred: *mut FloatOperationTyper_64_ProductSet_Lambda_496,
) -> __wrap_iter_f64_ptr {
    __find_if_947a(__first, __last, __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if___wrap_iter_f64_ptr_Lambda_ref___wrap_iter_f64_ptr___wrap_iter_f64_ptr_Lambda__6517f(
    __first: __wrap_iter_f64_ptr,
    __last: __wrap_iter_f64_ptr,
    __pred: *mut FloatOperationTyper_64_ProductSet_Lambda_499,
) -> __wrap_iter_f64_ptr {
    __find_if_37e8(__first, __last, __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if___wrap_iter_f32_ptr_Lambda_ref___wrap_iter_f32_ptr___wrap_iter_f32_ptr_Lambda__98dff(
    __first: __wrap_iter_f32_ptr,
    __last: __wrap_iter_f32_ptr,
    __pred: *mut FloatOperationTyper_32_Set_Lambda_427,
) -> __wrap_iter_f32_ptr {
    __find_if_2178(__first, __last, __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if___wrap_iter_f32_ptr_Lambda_ref___wrap_iter_f32_ptr___wrap_iter_f32_ptr_Lambda__9de20(
    __first: __wrap_iter_f32_ptr,
    __last: __wrap_iter_f32_ptr,
    __pred: *mut FloatOperationTyper_32_Set_Lambda_430,
) -> __wrap_iter_f32_ptr {
    __find_if_af47(__first, __last, __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if___wrap_iter_f32_ptr_Lambda_ref___wrap_iter_f32_ptr___wrap_iter_f32_ptr_Lambda__cc7a6(
    __first: __wrap_iter_f32_ptr,
    __last: __wrap_iter_f32_ptr,
    __pred: *mut FloatOperationTyper_32_ProductSet_Lambda_496,
) -> __wrap_iter_f32_ptr {
    __find_if_9095(__first, __last, __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if___wrap_iter_f32_ptr_Lambda_ref___wrap_iter_f32_ptr___wrap_iter_f32_ptr_Lambda__8925c(
    __first: __wrap_iter_f32_ptr,
    __last: __wrap_iter_f32_ptr,
    __pred: *mut FloatOperationTyper_32_ProductSet_Lambda_499,
) -> __wrap_iter_f32_ptr {
    __find_if_f790(__first, __last, __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_360a(
    __first: __wrap_iter_2ed5,
    __last: __wrap_iter_2ed5,
    __pred: *mut PersistentRegionBase_Iterate_Lambda,
) -> __wrap_iter_2ed5 {
    __find_if_2f06(__first, __last, __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_123e(
    __first: __wrap_iter_unique_ptr_CpuProfile_ptr,
    __last: __wrap_iter_unique_ptr_CpuProfile_ptr,
    mut __pred: CpuProfilesCollection_RemoveProfile_Lambda,
) -> __wrap_iter_unique_ptr_CpuProfile_ptr {
    __find_if_9b0d(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_35e1(
    __first: __wrap_iter_unique_ptr_HeapSnapshot_ptr,
    __last: __wrap_iter_unique_ptr_HeapSnapshot_ptr,
    mut __pred: HeapProfiler_RemoveSnapshot_Lambda,
) -> __wrap_iter_unique_ptr_HeapSnapshot_ptr {
    __find_if_b29e(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_5ee7(
    __first: __wrap_iter_a013,
    __last: __wrap_iter_a013,
    __pred: *mut CompilationStateImpl_TriggerCallbacks_Lambda,
) -> __wrap_iter_a013 {
    __find_if_efbe(__first, __last, __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_d043(
    __first: __wrap_iter_AllocationObserverCounter_ptr,
    __last: __wrap_iter_AllocationObserverCounter_ptr,
    __pred: *mut AllocationCounter_InvokeAllocationObservers_Lambda,
) -> __wrap_iter_AllocationObserverCounter_ptr {
    __find_if_727b(__first, __last, __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_40c0(
    __first: __wrap_iter_AllocationObserverCounter_ptr,
    __last: __wrap_iter_AllocationObserverCounter_ptr,
    mut __pred: AllocationCounter_RemoveAllocationObserver_Lambda,
) -> __wrap_iter_AllocationObserverCounter_ptr {
    __find_if_efad(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_1878(
    __first: __wrap_iter_Cluster_ptr_ptr,
    __last: __wrap_iter_Cluster_ptr_ptr,
    __pred: *mut BuiltinsSorter_SortClusters_Lambda_150,
) -> __wrap_iter_Cluster_ptr_ptr {
    __find_if_095b(__first, __last, __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_84a5(
    __first: __Cr___wrap_iter_CallbackData_ptr_855c7,
    __last: __Cr___wrap_iter_CallbackData_ptr_855c7,
    mut __pred: GCCallbacks_FindCallback_Lambda,
) -> __Cr___wrap_iter_CallbackData_ptr_855c7 {
    __find_if_03b9(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_4326(
    __first: __Cr___wrap_iter_CallbackData_ptr_f6f0e,
    __last: __Cr___wrap_iter_CallbackData_ptr_f6f0e,
    mut __pred: GCCallbacksInSafepoint_FindCallback_Lambda,
) -> __Cr___wrap_iter_CallbackData_ptr_f6f0e {
    __find_if_dc89(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_6b5f(
    __first: __wrap_iter_LargePage_ptr_ptr,
    __last: __wrap_iter_LargePage_ptr_ptr,
    __pred: *mut MemoryPool_LargePagePoolImpl_Add_Lambda,
) -> __wrap_iter_LargePage_ptr_ptr {
    __find_if_753e(__first, __last, __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_7bac(
    __first: __wrap_iter_PooledVirtualMemory_ptr,
    __last: __wrap_iter_PooledVirtualMemory_ptr,
    __pred: *mut MemoryPool_PoolImpl_PooledVirtualMemory_ReleaseUpTo_Lambda,
) -> __wrap_iter_PooledVirtualMemory_ptr {
    __find_if_888a(__first, __last, __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_2c6a(
    __first: __wrap_iter_PooledPage_ptr,
    __last: __wrap_iter_PooledPage_ptr,
    __pred: *mut MemoryPool_PoolImpl_PooledPage_ReleaseUpTo_Lambda,
) -> __wrap_iter_PooledPage_ptr {
    __find_if_4456(__first, __last, __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_22d1(
    __first: __wrap_iter_PooledPage_ptr,
    __last: __wrap_iter_PooledPage_ptr,
    __pred: *mut MemoryPool_LargePagePoolImpl_ReleaseUpTo_Lambda,
) -> __wrap_iter_PooledPage_ptr {
    __find_if_8382(__first, __last, __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_af9a(
    __first: __wrap_iter_WeakScriptHandle_ptr,
    __last: __wrap_iter_WeakScriptHandle_ptr,
    __pred: *mut WasmEngine_GetOrCreateScript_Lambda,
) -> __wrap_iter_WeakScriptHandle_ptr {
    __find_if_ea62(__first, __last, __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_c7c4(
    __first: *mut pair_InstanceType_MapRef,
    __last: *mut pair_InstanceType_MapRef,
    mut __pred: MaglevGraphBuilder_BuildCollectionIteratorStep_Lambda_call_Lambda,
) -> *mut pair_InstanceType_MapRef {
    __find_if_a14a(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_1a40(
    __first: reverse_iterator___wrap_iter_PreFinalizer_ptr,
    __last: reverse_iterator___wrap_iter_PreFinalizer_ptr,
    __pred: *mut PreFinalizerHandler_InvokePreFinalizers_Lambda,
) -> reverse_iterator___wrap_iter_PreFinalizer_ptr {
    __find_if_c495(__first, __last, __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_043f(
    __first: reverse_iterator_29da,
    __last: reverse_iterator_29da,
    mut __pred: CpuProfilesCollection_StopProfiling_Lambda,
) -> reverse_iterator_29da {
    __find_if_2711(__first, __last, &raw mut __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_4f8f(
    __first: reverse_iterator_29da,
    __last: reverse_iterator_29da,
    mut __pred: CpuProfilesCollection_Lookup_Lambda,
) -> reverse_iterator_29da {
    __find_if_3d20(__first, __last, &raw mut __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_MapRef_ptr_Lambda_ref(
    __first: *mut MapRef,
    __last: *mut MapRef,
    __pred: *mut JSNativeContextSpecialization_RemoveImpossibleMaps_Lambda,
) -> *mut MapRef {
    __find_if_MapRef_ptr_26f6(__first, __last, __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_SpillRange_ptr_ptr_Lambda_ref(
    __first: *mut *mut SpillRange,
    __last: *mut *mut SpillRange,
    __pred: *mut OperandAssigner_AssignSpillSlots_Lambda,
) -> *mut *mut SpillRange {
    __find_if_7e30(__first, __last, __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_UseInterval_ptr_Lambda_UseInterval_ptr_UseInterval_ptr_Lambda_37_9dc42(
    __first: *mut UseInterval,
    __last: *mut UseInterval,
    mut __pred: LiveRange_NextEndAfter_Lambda,
) -> *mut UseInterval {
    __find_if_UseInterval_ptr_f0e0(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_UseInterval_ptr_Lambda_UseInterval_ptr_UseInterval_ptr_Lambda_37_81a60(
    __first: *mut UseInterval,
    __last: *mut UseInterval,
    mut __pred: LiveRange_NextStartAfter_Lambda,
) -> *mut UseInterval {
    __find_if_UseInterval_ptr_761c(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_UsePosition_ptr_ptr_Lambda(
    __first: *mut *mut UsePosition,
    __last: *mut *mut UsePosition,
    mut __pred: TopLevelLiveRange_AddUsePosition_Lambda,
) -> *mut *mut UsePosition {
    __find_if_c171(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_const_UsePosition_ptr_ptr_Lambda_UsePosition_ptr_ptr_UsePosition_ptr_ptr_Lambda__ca2dd(
    __first: *const *mut UsePosition,
    __last: *const *mut UsePosition,
    mut __pred: LiveRange_NextUsePositionRegisterIsBeneficial_Lambda,
) -> *const *mut UsePosition {
    __find_if_34b5(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_const_UsePosition_ptr_ptr_Lambda_UsePosition_ptr_ptr_UsePosition_ptr_ptr_Lambda__85ca4(
    __first: *const *mut UsePosition,
    __last: *const *mut UsePosition,
    mut __pred: LiveRange_NextUsePositionSpillDetrimental_Lambda,
) -> *const *mut UsePosition {
    __find_if_538c(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_const_UsePosition_ptr_ptr_Lambda_UsePosition_ptr_ptr_UsePosition_ptr_ptr_Lambda__32a74(
    __first: *const *mut UsePosition,
    __last: *const *mut UsePosition,
    mut __pred: LiveRange_NextRegisterPosition_Lambda,
) -> *const *mut UsePosition {
    __find_if_1e11(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_EffectHandler_ptr_Lambda_EffectHandler_ptr_EffectHandler_ptr_Lambda_37_7b365(
    __first: *mut EffectHandler,
    __last: *mut EffectHandler,
    mut __pred: Assembler_GraphVisitor_18f2_SplitEdge_Lambda,
) -> *mut EffectHandler {
    __find_if_8f45(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_EffectHandler_ptr_Lambda_EffectHandler_ptr_EffectHandler_ptr_Lambda_37_21c40(
    __first: *mut EffectHandler,
    __last: *mut EffectHandler,
    mut __pred: Assembler_ee4f_SplitEdge_Lambda,
) -> *mut EffectHandler {
    __find_if_d1a9(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_EffectHandler_ptr_Lambda_EffectHandler_ptr_EffectHandler_ptr_Lambda_37_7246e(
    __first: *mut EffectHandler,
    __last: *mut EffectHandler,
    mut __pred: Assembler_3cdf_SplitEdge_Lambda,
) -> *mut EffectHandler {
    __find_if_042c(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_EffectHandler_ptr_Lambda_EffectHandler_ptr_EffectHandler_ptr_Lambda_37_8583f(
    __first: *mut EffectHandler,
    __last: *mut EffectHandler,
    mut __pred: Assembler_GraphVisitor_a18e_SplitEdge_Lambda,
) -> *mut EffectHandler {
    __find_if_f197(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_EffectHandler_ptr_Lambda_EffectHandler_ptr_EffectHandler_ptr_Lambda_37_39f90(
    __first: *mut EffectHandler,
    __last: *mut EffectHandler,
    mut __pred: Assembler_GraphVisitor_83cf_SplitEdge_Lambda,
) -> *mut EffectHandler {
    __find_if_dd29(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_EffectHandler_ptr_Lambda_EffectHandler_ptr_EffectHandler_ptr_Lambda_37_0bb07(
    __first: *mut EffectHandler,
    __last: *mut EffectHandler,
    mut __pred: Assembler_GraphVisitor_5b86_SplitEdge_Lambda,
) -> *mut EffectHandler {
    __find_if_9766(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_EffectHandler_ptr_Lambda_EffectHandler_ptr_EffectHandler_ptr_Lambda_37_add8c(
    __first: *mut EffectHandler,
    __last: *mut EffectHandler,
    mut __pred: Assembler_GraphVisitor_8128_SplitEdge_Lambda,
) -> *mut EffectHandler {
    __find_if_20d0(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_EffectHandler_ptr_Lambda_EffectHandler_ptr_EffectHandler_ptr_Lambda_37_562ff(
    __first: *mut EffectHandler,
    __last: *mut EffectHandler,
    mut __pred: Assembler_GraphVisitor_c1bf_SplitEdge_Lambda,
) -> *mut EffectHandler {
    __find_if_30d0(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_EffectHandler_ptr_Lambda_EffectHandler_ptr_EffectHandler_ptr_Lambda_37_8424d(
    __first: *mut EffectHandler,
    __last: *mut EffectHandler,
    mut __pred: Assembler_GraphVisitor_9720_SplitEdge_Lambda,
) -> *mut EffectHandler {
    __find_if_cdb9(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_EffectHandler_ptr_Lambda_EffectHandler_ptr_EffectHandler_ptr_Lambda_37_be91b(
    __first: *mut EffectHandler,
    __last: *mut EffectHandler,
    mut __pred: Assembler_GraphVisitor_bef9_SplitEdge_Lambda,
) -> *mut EffectHandler {
    __find_if_88e9(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_EffectHandler_ptr_Lambda_EffectHandler_ptr_EffectHandler_ptr_Lambda_37_5765f(
    __first: *mut EffectHandler,
    __last: *mut EffectHandler,
    mut __pred: Assembler_GraphVisitor_81c9_SplitEdge_Lambda,
) -> *mut EffectHandler {
    __find_if_1fc7(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_EffectHandler_ptr_Lambda_EffectHandler_ptr_EffectHandler_ptr_Lambda_37_de7f9(
    __first: *mut EffectHandler,
    __last: *mut EffectHandler,
    mut __pred: Assembler_GraphVisitor_23d7_SplitEdge_Lambda,
) -> *mut EffectHandler {
    __find_if_88e4(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_EffectHandler_ptr_Lambda_EffectHandler_ptr_EffectHandler_ptr_Lambda_37_ff3de(
    __first: *mut EffectHandler,
    __last: *mut EffectHandler,
    mut __pred: Assembler_9a5c_SplitEdge_Lambda,
) -> *mut EffectHandler {
    __find_if_06a7(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_EffectHandler_ptr_Lambda_EffectHandler_ptr_EffectHandler_ptr_Lambda_37_44e02(
    __first: *mut EffectHandler,
    __last: *mut EffectHandler,
    mut __pred: Assembler_GraphVisitor_SplitEdge_Lambda,
) -> *mut EffectHandler {
    __find_if_5253(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_EffectHandler_ptr_Lambda_EffectHandler_ptr_EffectHandler_ptr_Lambda_37_efdd3(
    __first: *mut EffectHandler,
    __last: *mut EffectHandler,
    mut __pred: Assembler_GraphVisitor_WasmShuffleReducer_SplitEdge_Lambda,
) -> *mut EffectHandler {
    __find_if_1e4c(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_EffectHandler_ptr_Lambda_EffectHandler_ptr_EffectHandler_ptr_Lambda_37_6efaf(
    __first: *mut EffectHandler,
    __last: *mut EffectHandler,
    mut __pred: Assembler_GraphVisitor_e513_SplitEdge_Lambda,
) -> *mut EffectHandler {
    __find_if_eb91(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_EffectHandler_ptr_Lambda_EffectHandler_ptr_EffectHandler_ptr_Lambda_37_9db96(
    __first: *mut EffectHandler,
    __last: *mut EffectHandler,
    mut __pred: Assembler_GraphVisitor_1865_SplitEdge_Lambda,
) -> *mut EffectHandler {
    __find_if_9d7b(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_EffectHandler_ptr_Lambda_EffectHandler_ptr_EffectHandler_ptr_Lambda_37_312b8(
    __first: *mut EffectHandler,
    __last: *mut EffectHandler,
    mut __pred: Assembler_GraphVisitor_0103_SplitEdge_Lambda,
) -> *mut EffectHandler {
    __find_if_acfb(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_EffectHandler_ptr_Lambda_EffectHandler_ptr_EffectHandler_ptr_Lambda_37_c52dc(
    __first: *mut EffectHandler,
    __last: *mut EffectHandler,
    mut __pred: Assembler_728f_SplitEdge_Lambda,
) -> *mut EffectHandler {
    __find_if_a5ff(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_EffectHandler_ptr_Lambda_EffectHandler_ptr_EffectHandler_ptr_Lambda_37_de5f3(
    __first: *mut EffectHandler,
    __last: *mut EffectHandler,
    mut __pred: Assembler_GraphVisitor_0a00_SplitEdge_Lambda,
) -> *mut EffectHandler {
    __find_if_1770(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_EffectHandler_ptr_Lambda_EffectHandler_ptr_EffectHandler_ptr_Lambda_37_6c7c4(
    __first: *mut EffectHandler,
    __last: *mut EffectHandler,
    mut __pred: Assembler_GraphVisitor_9ab6_SplitEdge_Lambda,
) -> *mut EffectHandler {
    __find_if_66ca(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_EffectHandler_ptr_Lambda_EffectHandler_ptr_EffectHandler_ptr_Lambda_37_3cf8e(
    __first: *mut EffectHandler,
    __last: *mut EffectHandler,
    mut __pred: Assembler_GraphVisitor_ba3d_SplitEdge_Lambda,
) -> *mut EffectHandler {
    __find_if_5695(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_EffectHandler_ptr_Lambda_EffectHandler_ptr_EffectHandler_ptr_Lambda_37_67565(
    __first: *mut EffectHandler,
    __last: *mut EffectHandler,
    mut __pred: Assembler_GraphVisitor_c47c_SplitEdge_Lambda,
) -> *mut EffectHandler {
    __find_if_733b(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_EffectHandler_ptr_Lambda_EffectHandler_ptr_EffectHandler_ptr_Lambda_37_cb3ce(
    __first: *mut EffectHandler,
    __last: *mut EffectHandler,
    mut __pred: Assembler_GraphVisitor_7bc5_SplitEdge_Lambda,
) -> *mut EffectHandler {
    __find_if_a5d9(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_EffectHandler_ptr_Lambda_EffectHandler_ptr_EffectHandler_ptr_Lambda_37_2964d(
    __first: *mut EffectHandler,
    __last: *mut EffectHandler,
    mut __pred: Assembler_GraphVisitor_242c_SplitEdge_Lambda,
) -> *mut EffectHandler {
    __find_if_8491(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_EffectHandler_ptr_Lambda_EffectHandler_ptr_EffectHandler_ptr_Lambda_37_561ca(
    __first: *mut EffectHandler,
    __last: *mut EffectHandler,
    mut __pred: Assembler_GraphVisitor_WasmRevecReducer_SplitEdge_Lambda,
) -> *mut EffectHandler {
    __find_if_5c15(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_EffectHandler_ptr_Lambda_EffectHandler_ptr_EffectHandler_ptr_Lambda_37_899cb(
    __first: *mut EffectHandler,
    __last: *mut EffectHandler,
    mut __pred: Assembler_ReschedulingReducer_GraphVisitor_SplitEdge_Lambda,
) -> *mut EffectHandler {
    __find_if_a4ce(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_EffectHandler_ptr_Lambda_EffectHandler_ptr_EffectHandler_ptr_Lambda_37_f8f7e(
    __first: *mut EffectHandler,
    __last: *mut EffectHandler,
    mut __pred: Assembler_GraphVisitor_46d9_SplitEdge_Lambda,
) -> *mut EffectHandler {
    __find_if_c4f8(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_EffectHandler_ptr_Lambda_EffectHandler_ptr_EffectHandler_ptr_Lambda_37_e6d5a(
    __first: *mut EffectHandler,
    __last: *mut EffectHandler,
    mut __pred: Assembler_GraphVisitor_a13d_SplitEdge_Lambda,
) -> *mut EffectHandler {
    __find_if_73eb(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_Case_ptr_Lambda(
    __first: *mut SwitchOp_Case,
    __last: *mut SwitchOp_Case,
    mut __pred: IsUnlikelySuccessor_Lambda,
) -> *mut SwitchOp_Case {
    __find_if_Case_ptr_c481(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_MaglevLoopPeelInfo_ptr_Lambda(
    __first: *mut MaglevLoopPeelInfo,
    __last: *mut MaglevLoopPeelInfo,
    mut __pred: MaglevLoopPeeler_ResolveLoopHeader_Lambda,
) -> *mut MaglevLoopPeelInfo {
    __find_if_f33e(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}
