// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/deque

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::include::v8_profiler::AllocationProfile_Node;
use crate::lib::__compare::ordering::{
    _CmpUnspecifiedParam, __Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143, strong_ordering,
};
use crate::lib::__iterator::distance::distance_75ef;
use crate::lib::__iterator::next::next_0973;
use crate::lib::__utility::pair::pair_usize_usize;
use crate::lib::__utility::swap::swap_usize;
use crate::lib::regex::__state_i8;
use crate::lib::stdexcept::__Cr___throw_out_of_range_i8_ptr_e8486;
use crate::src::builtins::builtins_console::Formatter_State;
use crate::src::codegen::compiler::TurbofanCompilationJob;
use crate::src::codegen::safepoint_table::SafepointTableBuilder_CompressedEntry;
use crate::src::compiler::backend::code_generator_impl::DeoptimizationExit;
use crate::src::compiler::backend::instruction::RpoNumber;
use crate::src::compiler::bytecode_analysis::BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry;
use crate::src::compiler::bytecode_graph_builder::{
    BytecodeGraphBuilder_ExceptionHandler, BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
};
use crate::src::compiler::control_equivalence::ControlEquivalence_DFSStackEntry;
use crate::src::compiler::escape_analysis::EffectGraphReducer_NodeState;
use crate::src::compiler::graph_reducer::GraphReducer_NodeState;
use crate::src::compiler::node::Node;
use crate::src::compiler::schedule::BasicBlock;
use crate::src::compiler::simplified_lowering::RepresentationSelector_NodeState;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::snapshot_table::{
    FieldValuesTable_SnapshotData, SnapshotTableEntry_9c35, SnapshotTableEntry_MapMaskAndOr_NoKeyData,
    SnapshotTableEntry_OpIndex_VariableData, SnapshotTableEntry_Type_NoKeyData,
    SnapshotTableEntry_ValueNode_ptr_NoKeyData, SnapshotTableEntry_ValueNode_ptr_ObjectField,
    SnapshotTableEntry_ValueType_NoKeyData, SnapshotTableEntry_bool_NoKeyData,
    SnapshotTableEntry_const_ValueNode_ptr_NoKeyData, SnapshotTable_8e6a_SnapshotData,
    SnapshotTable_MapMaskAndOr_SnapshotData, SnapshotTable_OpIndex_VariableData_SnapshotData,
    SnapshotTable_Type_SnapshotData, SnapshotTable_ValueNode_ptr_SnapshotData, SnapshotTable_ValueType_SnapshotData,
    SnapshotTable_bool_SnapshotData, SnapshotTable_const_ValueNode_ptr_SnapshotData,
    turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b, turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
    turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
    turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
};
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::OptimizingCompileInputQueue_FlushJobsForIsolate_Lambda;
use crate::src::copies::lib::__algorithm::move_::{move__16c9, move__8742};
use crate::src::copies::lib::__algorithm::move_backward::{move_backward_0746, move_backward_db85};
use crate::src::copies::lib::__algorithm::remove_if::remove_if_c66d;
use crate::src::copies::lib::__memory::allocator::{
    __Cr_allocator_Node_ptr_7b282, __Cr_allocator_State_e6ba3, __Cr_allocator_State_f7dd1,
    __Cr_allocator_pair_fn_void_ptr_54781, allocator_8103, allocator_CachedScript, allocator_HeapEntry,
    allocator_HeapGraphEdge, allocator_Node, allocator_SampleInfo, allocator_TurbofanCompilationJob_ptr,
    allocator___state_i8, allocator_i32, allocator_isize, allocator_pair_Nestability_unique_ptr_Task,
    allocator_pair_Tagged_String__i32, allocator_pair_i32_V8StackTraceId, allocator_pair_usize_usize,
    allocator_unique_ptr_DelayedEventBase, allocator_unique_ptr_IdleTask, allocator_unique_ptr_Task,
    allocator_unique_ptr_V8ConsoleMessage, allocator_vector_DeserializationUnit,
};
use crate::src::copies::lib::__memory::allocator_destructor::{
    __Cr___allocator_destructor_RecyclingZoneAllocator_NodeState_50658,
    __Cr___allocator_destructor_RecyclingZoneAllocator_NodeState_a5ec1,
    __Cr___allocator_destructor_RecyclingZoneAllocator_NodeState_b3d89,
    __Cr___allocator_destructor_allocator_State_19437, __Cr___allocator_destructor_allocator_State_b028e,
    __allocator_destructor_00f3, __allocator_destructor_015f, __allocator_destructor_0468, __allocator_destructor_0c37,
    __allocator_destructor_187c, __allocator_destructor_2012, __allocator_destructor_23b0, __allocator_destructor_27ca,
    __allocator_destructor_2c8c, __allocator_destructor_2ce2, __allocator_destructor_3059, __allocator_destructor_309f,
    __allocator_destructor_3196, __allocator_destructor_3197, __allocator_destructor_3577, __allocator_destructor_3698,
    __allocator_destructor_501d, __allocator_destructor_58ca, __allocator_destructor_6193, __allocator_destructor_6776,
    __allocator_destructor_67d9, __allocator_destructor_6b16, __allocator_destructor_76dc, __allocator_destructor_7b21,
    __allocator_destructor_80b7, __allocator_destructor_8e95, __allocator_destructor_8fc2, __allocator_destructor_953a,
    __allocator_destructor_95ee, __allocator_destructor_99a7, __allocator_destructor_9a30, __allocator_destructor_9cdc,
    __allocator_destructor_9ea0, __allocator_destructor_RecyclingZoneAllocator_Node_ptr,
    __allocator_destructor_RecyclingZoneAllocator_OpIndex, __allocator_destructor_RecyclingZoneAllocator_RpoNumber,
    __allocator_destructor_RecyclingZoneAllocator_i32, __allocator_destructor_RecyclingZoneAllocator_usize,
    __allocator_destructor_a292, __allocator_destructor_a98b, __allocator_destructor_allocator_CachedScript,
    __allocator_destructor_allocator_HeapEntry, __allocator_destructor_allocator_HeapGraphEdge,
    __allocator_destructor_allocator_Node, __allocator_destructor_allocator_Node_ptr,
    __allocator_destructor_allocator_SampleInfo, __allocator_destructor_allocator___state_i8,
    __allocator_destructor_allocator_i32, __allocator_destructor_allocator_pair_fn_void_ptr,
    __allocator_destructor_allocator_pair_usize_usize, __allocator_destructor_allocator_unique_ptr_IdleTask,
    __allocator_destructor_allocator_unique_ptr_Task, __allocator_destructor_b2ab, __allocator_destructor_b66d,
    __allocator_destructor_b746, __allocator_destructor_bcb0, __allocator_destructor_cbd5, __allocator_destructor_e718,
    __allocator_destructor_ead1, __allocator_destructor_f2ce, __allocator_destructor_fdc4,
};
use crate::src::copies::lib::__memory::allocator_traits::{
    __Cr_allocator_traits_RecyclingZoneAllocator_NodeState_2385f,
    __Cr_allocator_traits_RecyclingZoneAllocator_NodeState_2764a,
    __Cr_allocator_traits_RecyclingZoneAllocator_NodeState_4c83d, __Cr_allocator_traits_allocator_Node_ptr_8c314,
    __Cr_allocator_traits_allocator_State_19e6e, __Cr_allocator_traits_allocator_State_59a1e,
    __Cr_allocator_traits_allocator_pair_fn_void_ptr_59f4f, allocator_traits_02da, allocator_traits_077e,
    allocator_traits_0d5d, allocator_traits_1574, allocator_traits_1ac4, allocator_traits_26cc, allocator_traits_2b48,
    allocator_traits_319e, allocator_traits_3414, allocator_traits_3d40, allocator_traits_414e, allocator_traits_4206,
    allocator_traits_4546, allocator_traits_4621, allocator_traits_47f2, allocator_traits_5091, allocator_traits_55c9,
    allocator_traits_6095, allocator_traits_61fb, allocator_traits_6213, allocator_traits_68e2, allocator_traits_6da9,
    allocator_traits_70e7, allocator_traits_757a, allocator_traits_7f3a, allocator_traits_8ab7, allocator_traits_8bd2,
    allocator_traits_8d80, allocator_traits_8e71, allocator_traits_8f02, allocator_traits_927a, allocator_traits_9367,
    allocator_traits_9439, allocator_traits_9b75, allocator_traits_RecyclingZoneAllocator_Node_ptr,
    allocator_traits_RecyclingZoneAllocator_OpIndex, allocator_traits_RecyclingZoneAllocator_RpoNumber,
    allocator_traits_RecyclingZoneAllocator_i32, allocator_traits_RecyclingZoneAllocator_usize, allocator_traits_a53d,
    allocator_traits_allocator_CachedScript, allocator_traits_allocator_HeapEntry,
    allocator_traits_allocator_HeapGraphEdge, allocator_traits_allocator_Node, allocator_traits_allocator_SampleInfo,
    allocator_traits_allocator___state_i8, allocator_traits_allocator_i32, allocator_traits_allocator_isize,
    allocator_traits_allocator_pair_usize_usize, allocator_traits_allocator_unique_ptr_IdleTask,
    allocator_traits_allocator_unique_ptr_Task, allocator_traits_b058, allocator_traits_be11, allocator_traits_c11d,
    allocator_traits_c927, allocator_traits_ca48, allocator_traits_cd8a, allocator_traits_dbb2, allocator_traits_dd0b,
    allocator_traits_faa3,
};
use crate::src::copies::lib::__memory::pointer_traits::{
    __to_address_5c79, __to_address_CachedScript, __to_address___state_i8,
    __to_address_pair_Nestability_unique_ptr_Task, __to_address_pair_Tagged_String__i32,
    __to_address_unique_ptr_DelayedEventBase, __to_address_unique_ptr_IdleTask, __to_address_unique_ptr_Task,
    __to_address_unique_ptr_V8ConsoleMessage, __to_address_vector_DeserializationUnit,
};
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_017f_4017f, __Cr_unique_ptr_9154_b9154, __Cr_unique_ptr_Task_abff1, unique_ptr_0048,
    unique_ptr_0868, unique_ptr_08d0, unique_ptr_0944, unique_ptr_0fe6, unique_ptr_289b, unique_ptr_31d7,
    unique_ptr_362e, unique_ptr_39d8, unique_ptr_5037, unique_ptr_5217, unique_ptr_58c3, unique_ptr_5ddf,
    unique_ptr_6335, unique_ptr_65b5, unique_ptr_6c9e, unique_ptr_724b, unique_ptr_74b1, unique_ptr_7699,
    unique_ptr_7e5c, unique_ptr_86e5, unique_ptr_9718, unique_ptr_CachedScript_ptr_7284, unique_ptr_DelayedEventBase,
    unique_ptr_HeapEntry_ptr_b086, unique_ptr_IdleTask, unique_ptr_NodeState_ptr_2f5a, unique_ptr_NodeState_ptr_3335,
    unique_ptr_NodeState_ptr_675d, unique_ptr_Node_ptr_6461, unique_ptr_Node_ptr_ptr_0c3c,
    unique_ptr_Node_ptr_ptr_a440, unique_ptr_OpIndex_ptr_dd4a, unique_ptr_RpoNumber_ptr_ed1d,
    unique_ptr_SampleInfo_ptr_1e6a, unique_ptr_SnapshotData_ptr_01fa, unique_ptr_SnapshotData_ptr_058a,
    unique_ptr_SnapshotData_ptr_0df6, unique_ptr_SnapshotData_ptr_2831, unique_ptr_SnapshotData_ptr_30e8,
    unique_ptr_SnapshotData_ptr_383d, unique_ptr_SnapshotData_ptr_6ae2, unique_ptr_SnapshotData_ptr_7608,
    unique_ptr_SnapshotData_ptr_8d53, unique_ptr_SnapshotData_ptr_95d4, unique_ptr_SnapshotData_ptr_b481,
    unique_ptr_State_ptr_382b, unique_ptr_State_ptr_6f9a, unique_ptr_TurbofanCompilationJob,
    unique_ptr_V8ConsoleMessage, unique_ptr___state_i8_ptr_3d8a, unique_ptr_a120, unique_ptr_a184, unique_ptr_a302,
    unique_ptr_b137, unique_ptr_cd53, unique_ptr_cda0, unique_ptr_dc4a, unique_ptr_dea7, unique_ptr_df85,
    unique_ptr_e2b3, unique_ptr_e522, unique_ptr_ea35, unique_ptr_f83a, unique_ptr_fc6e, unique_ptr_i32_ptr_37ba,
    unique_ptr_i32_ptr_9071, unique_ptr_usize_ptr_3965,
};
use crate::src::copies::lib::__split_buffer::{
    __split_buffer_0893, __split_buffer_100a, __split_buffer_1a8e, __split_buffer_203a, __split_buffer_219a,
    __split_buffer_26db, __split_buffer_3d08, __split_buffer_46fe, __split_buffer_47f9, __split_buffer_49cb,
    __split_buffer_4b14, __split_buffer_4b9f, __split_buffer_52f6, __split_buffer_5e05, __split_buffer_60c3,
    __split_buffer_6139, __split_buffer_6380, __split_buffer_64ef, __split_buffer_7559, __split_buffer_7f05,
    __split_buffer_8363, __split_buffer_96f6, __split_buffer_977a, __split_buffer_9c99, __split_buffer_9d88,
    __split_buffer_CachedScript_ptr_eda2, __split_buffer_HeapEntry_ptr_dcd5, __split_buffer_NodeState_ptr_145e,
    __split_buffer_NodeState_ptr_5ec3, __split_buffer_NodeState_ptr_ddc8, __split_buffer_Node_ptr_b42b,
    __split_buffer_Node_ptr_ptr_0258, __split_buffer_Node_ptr_ptr_ac34, __split_buffer_OpIndex_ptr_6958,
    __split_buffer_RpoNumber_ptr_736d, __split_buffer_SampleInfo_ptr_bb7d, __split_buffer_SnapshotData_ptr_0346,
    __split_buffer_SnapshotData_ptr_0cc3, __split_buffer_SnapshotData_ptr_2f62, __split_buffer_SnapshotData_ptr_4044,
    __split_buffer_SnapshotData_ptr_5413, __split_buffer_SnapshotData_ptr_601f, __split_buffer_SnapshotData_ptr_63be,
    __split_buffer_SnapshotData_ptr_a8cb, __split_buffer_SnapshotData_ptr_b219, __split_buffer_SnapshotData_ptr_b84f,
    __split_buffer_SnapshotData_ptr_f82f, __split_buffer_State_ptr_3c27, __split_buffer_State_ptr_be46,
    __split_buffer___state_i8_ptr_c319, __split_buffer_bb1b, __split_buffer_cb75, __split_buffer_d258,
    __split_buffer_d53f, __split_buffer_db35, __split_buffer_e572, __split_buffer_e577, __split_buffer_e6cb,
    __split_buffer_e74c, __split_buffer_e853, __split_buffer_f7d2, __split_buffer_fc4a, __split_buffer_fdea,
    __split_buffer_i32_ptr_1938, __split_buffer_i32_ptr_8d4e, __split_buffer_isize_ptr_c709,
    __split_buffer_pointer_layout_04ae, __split_buffer_pointer_layout_0e2c, __split_buffer_pointer_layout_1787,
    __split_buffer_pointer_layout_1c3d, __split_buffer_pointer_layout_1e5d, __split_buffer_pointer_layout_1eb4,
    __split_buffer_pointer_layout_1f4d, __split_buffer_pointer_layout_2171, __split_buffer_pointer_layout_22b6,
    __split_buffer_pointer_layout_24ef, __split_buffer_pointer_layout_2eb2, __split_buffer_pointer_layout_30a0,
    __split_buffer_pointer_layout_35c8, __split_buffer_pointer_layout_37d5, __split_buffer_pointer_layout_3f8c,
    __split_buffer_pointer_layout_4230, __split_buffer_pointer_layout_4467, __split_buffer_pointer_layout_456d,
    __split_buffer_pointer_layout_5110, __split_buffer_pointer_layout_51dd, __split_buffer_pointer_layout_5280,
    __split_buffer_pointer_layout_52cc, __split_buffer_pointer_layout_53a3, __split_buffer_pointer_layout_555e,
    __split_buffer_pointer_layout_583a, __split_buffer_pointer_layout_650e, __split_buffer_pointer_layout_6df9,
    __split_buffer_pointer_layout_6f84, __split_buffer_pointer_layout_7054, __split_buffer_pointer_layout_71f5,
    __split_buffer_pointer_layout_777b, __split_buffer_pointer_layout_79f4, __split_buffer_pointer_layout_7c18,
    __split_buffer_pointer_layout_7f18, __split_buffer_pointer_layout_8038, __split_buffer_pointer_layout_8327,
    __split_buffer_pointer_layout_84dc, __split_buffer_pointer_layout_87d5, __split_buffer_pointer_layout_92ad,
    __split_buffer_pointer_layout_9a46, __split_buffer_pointer_layout_9dce, __split_buffer_pointer_layout_a1e6,
    __split_buffer_pointer_layout_a3f4, __split_buffer_pointer_layout_a571, __split_buffer_pointer_layout_aa93,
    __split_buffer_pointer_layout_b04e, __split_buffer_pointer_layout_b1ab, __split_buffer_pointer_layout_b7a4,
    __split_buffer_pointer_layout_b97a, __split_buffer_pointer_layout_b9f3, __split_buffer_pointer_layout_bc2d,
    __split_buffer_pointer_layout_bc73, __split_buffer_pointer_layout_be9e, __split_buffer_pointer_layout_c799,
    __split_buffer_pointer_layout_c9cb, __split_buffer_pointer_layout_d864, __split_buffer_pointer_layout_e2ba,
    __split_buffer_pointer_layout_e51c, __split_buffer_pointer_layout_e707, __split_buffer_pointer_layout_e726,
    __split_buffer_pointer_layout_ec4b, __split_buffer_pointer_layout_eed4, __split_buffer_pointer_layout_f0b3,
    __split_buffer_pointer_layout_f220, __split_buffer_pointer_layout_f4aa, __split_buffer_pointer_layout_f99e,
    __split_buffer_pointer_layout_fddd, __split_buffer_usize_ptr_67df,
};
use crate::src::copies::lib::__utility::exception_guard::{
    __Cr___exception_guard_noexceptions_Lambda_8df7c, __Cr___make_exception_guard_Lambda_Lambda_135_d330b,
};
use crate::src::copies::lib::__utility::pair::{
    __Cr_pair_fn_void_ptr_77475, pair_Nestability_unique_ptr_Task, pair_Tagged_String__i32,
    pair_const_PendingAssessment_ptr_i32, pair_i32_V8StackTraceId,
};
use crate::src::copies::lib::__vector::vector::vector_DeserializationUnit;
use crate::src::copies::lib::initializer_list::initializer_list_pair_Tagged_String__i32;
use crate::src::handles::handles::{Handle_InState_SourceTextModule_5_6, Handle_TrustedObject};
use crate::src::inspector::v8_debugger_agent_impl::V8DebuggerAgentImpl_CachedScript;
use crate::src::interpreter::bytecode_register_optimizer::BytecodeRegisterOptimizer_RegisterInfo;
use crate::src::maglev::maglev_graph_builder::MaglevGraphBuilder_HandlerTableEntry;
use crate::src::maglev::maglev_interpreter_frame_state::LoopEffects;
use crate::src::objects::deoptimization_data::DeoptimizationLiteral;
use crate::src::profiler::heap_snapshot_generator::{
    HeapEntry, HeapEntry_Type, HeapGraphEdge, HeapGraphEdge_Type, HeapSnapshot,
};
use crate::src::profiler::profile_generator::CpuProfile_SampleInfo;
use crate::src::utils::bit_vector::BitVector;
use crate::src::zone::zone_allocator::{
    RecyclingZoneAllocator_016b, RecyclingZoneAllocator_0574, RecyclingZoneAllocator_120f, RecyclingZoneAllocator_2561,
    RecyclingZoneAllocator_27d4, RecyclingZoneAllocator_50d9, RecyclingZoneAllocator_53d5, RecyclingZoneAllocator_5840,
    RecyclingZoneAllocator_60cc, RecyclingZoneAllocator_61d1, RecyclingZoneAllocator_64b1, RecyclingZoneAllocator_6d78,
    RecyclingZoneAllocator_7aae, RecyclingZoneAllocator_9251, RecyclingZoneAllocator_9cb8,
    RecyclingZoneAllocator_BasicBlock_ptr, RecyclingZoneAllocator_BasicBlock_ptr_ptr,
    RecyclingZoneAllocator_CompressedEntry, RecyclingZoneAllocator_CompressedEntry_ptr,
    RecyclingZoneAllocator_DFSStackEntry, RecyclingZoneAllocator_DFSStackEntry_ptr,
    RecyclingZoneAllocator_DeoptimizationExit_ptr, RecyclingZoneAllocator_DeoptimizationExit_ptr_ptr,
    RecyclingZoneAllocator_DeoptimizationLiteral, RecyclingZoneAllocator_DeoptimizationLiteral_ptr,
    RecyclingZoneAllocator_ExceptionHandler, RecyclingZoneAllocator_ExceptionHandler_ptr,
    RecyclingZoneAllocator_Handle_TrustedObject, RecyclingZoneAllocator_Handle_TrustedObject_ptr,
    RecyclingZoneAllocator_HandlerTableEntry, RecyclingZoneAllocator_HandlerTableEntry_ptr,
    RecyclingZoneAllocator_IteratorsStates, RecyclingZoneAllocator_IteratorsStates_ptr,
    RecyclingZoneAllocator_LoopEffects_ptr, RecyclingZoneAllocator_LoopEffects_ptr_ptr,
    RecyclingZoneAllocator_LoopStackEntry, RecyclingZoneAllocator_LoopStackEntry_ptr, RecyclingZoneAllocator_Node_ptr,
    RecyclingZoneAllocator_Node_ptr_ptr, RecyclingZoneAllocator_OpIndex, RecyclingZoneAllocator_OpIndex_ptr,
    RecyclingZoneAllocator_RegisterInfo_ptr, RecyclingZoneAllocator_RegisterInfo_ptr_ptr,
    RecyclingZoneAllocator_RpoNumber, RecyclingZoneAllocator_RpoNumber_ptr, RecyclingZoneAllocator_b397,
    RecyclingZoneAllocator_b59e, RecyclingZoneAllocator_b8d8, RecyclingZoneAllocator_ba6a, RecyclingZoneAllocator_be82,
    RecyclingZoneAllocator_c265, RecyclingZoneAllocator_da3e, RecyclingZoneAllocator_e18e, RecyclingZoneAllocator_f1a1,
    RecyclingZoneAllocator_f760, RecyclingZoneAllocator_fb77, RecyclingZoneAllocator_i32,
    RecyclingZoneAllocator_i32_ptr, RecyclingZoneAllocator_usize, RecyclingZoneAllocator_usize_ptr,
    internal_RecyclingZoneAllocator_NodeState_4261c, internal_RecyclingZoneAllocator_NodeState_9628a,
    internal_RecyclingZoneAllocator_NodeState_bd13e, internal_RecyclingZoneAllocator_NodeState_ptr_55bd5,
    internal_RecyclingZoneAllocator_NodeState_ptr_8d5ac, internal_RecyclingZoneAllocator_NodeState_ptr_91ae7,
    internal_RecyclingZoneAllocator_SnapshotData_2b7b6, internal_RecyclingZoneAllocator_SnapshotData_2f703,
    internal_RecyclingZoneAllocator_SnapshotData_4ef00, internal_RecyclingZoneAllocator_SnapshotData_79755,
    internal_RecyclingZoneAllocator_SnapshotData_8f521, internal_RecyclingZoneAllocator_SnapshotData_b67b5,
    internal_RecyclingZoneAllocator_SnapshotData_c9ef4, internal_RecyclingZoneAllocator_SnapshotData_d42ce,
    internal_RecyclingZoneAllocator_SnapshotData_dcdaa, internal_RecyclingZoneAllocator_SnapshotData_de640,
    internal_RecyclingZoneAllocator_SnapshotData_faffd, internal_RecyclingZoneAllocator_SnapshotData_ptr_0ad03,
    internal_RecyclingZoneAllocator_SnapshotData_ptr_1a5d7, internal_RecyclingZoneAllocator_SnapshotData_ptr_24568,
    internal_RecyclingZoneAllocator_SnapshotData_ptr_26d2d, internal_RecyclingZoneAllocator_SnapshotData_ptr_2f5c0,
    internal_RecyclingZoneAllocator_SnapshotData_ptr_35bbb, internal_RecyclingZoneAllocator_SnapshotData_ptr_6a9c1,
    internal_RecyclingZoneAllocator_SnapshotData_ptr_83678, internal_RecyclingZoneAllocator_SnapshotData_ptr_9183e,
    internal_RecyclingZoneAllocator_SnapshotData_ptr_94731, internal_RecyclingZoneAllocator_SnapshotData_ptr_d7830,
};
use crate::third_party::inspector_protocol::crdtp::json::{Container, State};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_State_State_ptr_e94e {
    pub __m_iter_: *const *mut Formatter_State,
    pub __ptr_: *mut Formatter_State,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_i32_i32_ptr_4e4a {
    pub __m_iter_: *const *mut i32,
    pub __ptr_: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator___state_i8_f415 {
    pub __m_iter_: *const *mut __state_i8,
    pub __ptr_: *mut __state_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_ed4f {
    pub __m_iter_: *const *mut pair_const_PendingAssessment_ptr_i32,
    pub __ptr_: *mut pair_const_PendingAssessment_ptr_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_437e {
    pub __m_iter_: *const *mut pair_i32_V8StackTraceId,
    pub __ptr_: *const pair_i32_V8StackTraceId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_7987 {
    pub __m_iter_: *const *mut pair_i32_V8StackTraceId,
    pub __ptr_: *mut pair_i32_V8StackTraceId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_pair_usize_usize_b982 {
    pub __m_iter_: *const *mut pair_usize_usize,
    pub __ptr_: *mut pair_usize_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_d6ff {
    pub __m_iter_: *const *mut pair_Tagged_String__i32,
    pub __ptr_: *mut pair_Tagged_String__i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_eb47 {
    pub __m_iter_: *const *mut pair_Nestability_unique_ptr_Task,
    pub __ptr_: *const pair_Nestability_unique_ptr_Task,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_fe89 {
    pub __m_iter_: *const *mut pair_Nestability_unique_ptr_Task,
    pub __ptr_: *mut pair_Nestability_unique_ptr_Task,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_pair_fn_void_ptr_705c {
    pub __m_iter_: *const *mut __Cr_pair_fn_void_ptr_77475,
    pub __ptr_: *mut __Cr_pair_fn_void_ptr_77475,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_172a {
    pub __m_iter_: *const *mut unique_ptr_IdleTask,
    pub __ptr_: *mut unique_ptr_IdleTask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_unique_ptr_Task_9da9 {
    pub __m_iter_: *const *mut __Cr_unique_ptr_Task_abff1,
    pub __ptr_: *mut __Cr_unique_ptr_Task_abff1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_09fb {
    pub __m_iter_: *const *mut unique_ptr_TurbofanCompilationJob,
    pub __ptr_: *mut unique_ptr_TurbofanCompilationJob,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_2c75 {
    pub __m_iter_: *const *mut unique_ptr_DelayedEventBase,
    pub __ptr_: *mut unique_ptr_DelayedEventBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_3129 {
    pub __m_iter_: *const *mut unique_ptr_V8ConsoleMessage,
    pub __ptr_: *mut unique_ptr_V8ConsoleMessage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_167a {
    pub __m_iter_: *const *mut vector_DeserializationUnit,
    pub __ptr_: *mut vector_DeserializationUnit,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_usize_usize_ptr_d898 {
    pub __m_iter_: *const *mut usize,
    pub __ptr_: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_Node_Node_ptr_95e4 {
    pub __m_iter_: *const *mut AllocationProfile_Node,
    pub __ptr_: *mut AllocationProfile_Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_SampleInfo_a0b5 {
    pub __m_iter_: *const *mut CpuProfile_SampleInfo,
    pub __ptr_: *mut CpuProfile_SampleInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_f71c {
    pub __m_iter_: *const *mut DeoptimizationLiteral,
    pub __ptr_: *const DeoptimizationLiteral,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_d353 {
    pub __m_iter_: *const *mut DeoptimizationLiteral,
    pub __ptr_: *mut DeoptimizationLiteral,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_793f {
    pub __m_iter_: *const *mut Handle_InState_SourceTextModule_5_6,
    pub __ptr_: *mut Handle_InState_SourceTextModule_5_6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_5e80 {
    pub __m_iter_: *const *mut Handle_TrustedObject,
    pub __ptr_: *mut Handle_TrustedObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_HeapEntry_feb1 {
    pub __m_iter_: *const *mut HeapEntry,
    pub __ptr_: *const HeapEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_HeapEntry_f72d {
    pub __m_iter_: *const *mut HeapEntry,
    pub __ptr_: *mut HeapEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_HeapGraphEdge_2df6 {
    pub __m_iter_: *const *mut HeapGraphEdge,
    pub __ptr_: *mut HeapGraphEdge,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_CompressedEntry_701e {
    pub __m_iter_: *const *mut SafepointTableBuilder_CompressedEntry,
    pub __ptr_: *mut SafepointTableBuilder_CompressedEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_31f5 {
    pub __m_iter_: *const *mut *mut TurbofanCompilationJob,
    pub __ptr_: *mut *mut TurbofanCompilationJob,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_3904 {
    pub __m_iter_: *const *mut *mut TurbofanCompilationJob,
    pub __ptr_: *const *mut TurbofanCompilationJob,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_BasicBlock_ptr_027f {
    pub __m_iter_: *const *mut *mut BasicBlock,
    pub __ptr_: *mut *mut BasicBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_LoopStackEntry_be88 {
    pub __m_iter_: *const *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
    pub __ptr_: *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_ExceptionHandler_d6bb {
    pub __m_iter_: *const *mut BytecodeGraphBuilder_ExceptionHandler,
    pub __ptr_: *mut BytecodeGraphBuilder_ExceptionHandler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_IteratorsStates_7924 {
    pub __m_iter_: *const *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
    pub __ptr_: *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_DFSStackEntry_f5a4 {
    pub __m_iter_: *const *mut ControlEquivalence_DFSStackEntry,
    pub __ptr_: *mut ControlEquivalence_DFSStackEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_933d {
    pub __m_iter_: *const *mut *mut DeoptimizationExit,
    pub __ptr_: *mut *mut DeoptimizationExit,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_NodeState_ee58 {
    pub __m_iter_: *const *mut EffectGraphReducer_NodeState,
    pub __ptr_: *mut EffectGraphReducer_NodeState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_NodeState_361e {
    pub __m_iter_: *const *mut GraphReducer_NodeState,
    pub __ptr_: *mut GraphReducer_NodeState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_Node_ptr_a0e4 {
    pub __m_iter_: *const *mut *mut Node,
    pub __ptr_: *mut *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_NodeState_3f3b {
    pub __m_iter_: *const *mut RepresentationSelector_NodeState,
    pub __ptr_: *mut RepresentationSelector_NodeState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_RpoNumber_1b21 {
    pub __m_iter_: *const *mut RpoNumber,
    pub __ptr_: *mut RpoNumber,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_OpIndex_db94 {
    pub __m_iter_: *const *mut OpIndex,
    pub __ptr_: *mut OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_SnapshotData_e307 {
    pub __m_iter_: *const *mut SnapshotTable_bool_SnapshotData,
    pub __ptr_: *mut SnapshotTable_bool_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_SnapshotData_fded {
    pub __m_iter_: *const *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
    pub __ptr_: *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_SnapshotData_da26 {
    pub __m_iter_: *const *mut SnapshotTable_MapMaskAndOr_SnapshotData,
    pub __ptr_: *mut SnapshotTable_MapMaskAndOr_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_SnapshotData_98d7 {
    pub __m_iter_: *const *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
    pub __ptr_: *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_SnapshotData_0d3c {
    pub __m_iter_: *const *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
    pub __ptr_: *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_SnapshotData_50f2 {
    pub __m_iter_: *const *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
    pub __ptr_: *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_SnapshotData_129a {
    pub __m_iter_: *const *mut SnapshotTable_8e6a_SnapshotData,
    pub __ptr_: *mut SnapshotTable_8e6a_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_SnapshotData_e80b {
    pub __m_iter_: *const *mut SnapshotTable_Type_SnapshotData,
    pub __ptr_: *mut SnapshotTable_Type_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_SnapshotData_c561 {
    pub __m_iter_: *const *mut SnapshotTable_ValueNode_ptr_SnapshotData,
    pub __ptr_: *mut SnapshotTable_ValueNode_ptr_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_SnapshotData_8deb {
    pub __m_iter_: *const *mut FieldValuesTable_SnapshotData,
    pub __ptr_: *mut FieldValuesTable_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_SnapshotData_bd7e {
    pub __m_iter_: *const *mut SnapshotTable_ValueType_SnapshotData,
    pub __ptr_: *mut SnapshotTable_ValueType_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_af81 {
    pub __m_iter_: *const *mut SnapshotTableEntry_bool_NoKeyData,
    pub __ptr_: *mut SnapshotTableEntry_bool_NoKeyData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_4931 {
    pub __m_iter_: *const *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData,
    pub __ptr_: *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_a664 {
    pub __m_iter_: *const *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData,
    pub __ptr_: *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_6d1a {
    pub __m_iter_: *const *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
    pub __ptr_: *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_9951 {
    pub __m_iter_: *const *mut SnapshotTableEntry_OpIndex_VariableData,
    pub __ptr_: *mut SnapshotTableEntry_OpIndex_VariableData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_fcbb {
    pub __m_iter_: *const *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
    pub __ptr_: *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_9e94 {
    pub __m_iter_: *const *mut SnapshotTableEntry_9c35,
    pub __ptr_: *mut SnapshotTableEntry_9c35,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_d9b0 {
    pub __m_iter_: *const *mut SnapshotTableEntry_Type_NoKeyData,
    pub __ptr_: *mut SnapshotTableEntry_Type_NoKeyData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_6457 {
    pub __m_iter_: *const *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
    pub __ptr_: *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_8b19 {
    pub __m_iter_: *const *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
    pub __ptr_: *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_03c9 {
    pub __m_iter_: *const *mut SnapshotTableEntry_ValueType_NoKeyData,
    pub __ptr_: *mut SnapshotTableEntry_ValueType_NoKeyData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_RegisterInfo_ptr_a931 {
    pub __m_iter_: *const *mut *mut BytecodeRegisterOptimizer_RegisterInfo,
    pub __ptr_: *mut *mut BytecodeRegisterOptimizer_RegisterInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_LoopEffects_ptr_20a1 {
    pub __m_iter_: *const *mut *mut LoopEffects,
    pub __ptr_: *mut *mut LoopEffects,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_4b3e {
    pub __m_iter_: *const *mut MaglevGraphBuilder_HandlerTableEntry,
    pub __ptr_: *mut MaglevGraphBuilder_HandlerTableEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_State_State_ptr_4d3b {
    pub __m_iter_: *const *mut State,
    pub __ptr_: *mut State,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_CachedScript_11ce {
    pub __m_iter_: *const *mut V8DebuggerAgentImpl_CachedScript,
    pub __ptr_: *mut V8DebuggerAgentImpl_CachedScript,
}

impl __deque_iterator_eb47 {
    #[inline]
    pub unsafe fn new_1166(__it: __deque_iterator_fe89) -> Self {
        Self { __m_iter_: __it.__m_iter_, __ptr_: __it.__ptr_ }
    }
}

impl __deque_iterator_3904 {
    #[inline]
    pub unsafe fn new_6dc3(__it: __deque_iterator_31f5) -> Self {
        Self { __m_iter_: __it.__m_iter_, __ptr_: __it.__ptr_ }
    }
}

impl __deque_iterator_State_State_ptr_e94e {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut Formatter_State { self.__ptr_ }
}

impl __deque_iterator_i32_i32_ptr_4e4a {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut i32 { self.__ptr_ }
}

impl __deque_iterator___state_i8_f415 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut __state_i8 { self.__ptr_ }
}

impl __deque_iterator_ed4f {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_const_PendingAssessment_ptr_i32 { self.__ptr_ }
}

impl __deque_iterator_437e {
    #[inline]
    pub unsafe fn op_deref(self) -> *const pair_i32_V8StackTraceId { self.__ptr_ }
}

impl __deque_iterator_7987 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_i32_V8StackTraceId { self.__ptr_ }
}

impl __deque_iterator_pair_usize_usize_b982 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_usize_usize { self.__ptr_ }
}

impl __deque_iterator_d6ff {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_Tagged_String__i32 { self.__ptr_ }
}

impl __deque_iterator_fe89 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_Nestability_unique_ptr_Task { self.__ptr_ }
}

impl __deque_iterator_pair_fn_void_ptr_705c {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut __Cr_pair_fn_void_ptr_77475 { self.__ptr_ }
}

impl __deque_iterator_172a {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut unique_ptr_IdleTask { self.__ptr_ }
}

impl __deque_iterator_unique_ptr_Task_9da9 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut __Cr_unique_ptr_Task_abff1 { self.__ptr_ }
}

impl __deque_iterator_09fb {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut unique_ptr_TurbofanCompilationJob { self.__ptr_ }
}

impl __deque_iterator_2c75 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut unique_ptr_DelayedEventBase { self.__ptr_ }
}

impl __deque_iterator_3129 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut unique_ptr_V8ConsoleMessage { self.__ptr_ }
}

impl __deque_iterator_167a {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut vector_DeserializationUnit { self.__ptr_ }
}

impl __deque_iterator_usize_usize_ptr_d898 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut usize { self.__ptr_ }
}

impl __deque_iterator_Node_Node_ptr_95e4 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut AllocationProfile_Node { self.__ptr_ }
}

impl __deque_iterator_SampleInfo_a0b5 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut CpuProfile_SampleInfo { self.__ptr_ }
}

impl __deque_iterator_f71c {
    #[inline]
    pub unsafe fn op_deref(self) -> *const DeoptimizationLiteral { self.__ptr_ }
}

impl __deque_iterator_d353 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut DeoptimizationLiteral { self.__ptr_ }
}

impl __deque_iterator_793f {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut Handle_InState_SourceTextModule_5_6 { self.__ptr_ }
}

impl __deque_iterator_5e80 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut Handle_TrustedObject { self.__ptr_ }
}

impl __deque_iterator_HeapEntry_feb1 {
    #[inline]
    pub unsafe fn op_deref(self) -> *const HeapEntry { self.__ptr_ }
}

impl __deque_iterator_HeapEntry_f72d {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut HeapEntry { self.__ptr_ }
}

impl __deque_iterator_HeapGraphEdge_2df6 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut HeapGraphEdge { self.__ptr_ }
}

impl __deque_iterator_CompressedEntry_701e {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut SafepointTableBuilder_CompressedEntry { self.__ptr_ }
}

impl __deque_iterator_31f5 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut TurbofanCompilationJob { self.__ptr_ }
}

impl __deque_iterator_BasicBlock_ptr_027f {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut BasicBlock { self.__ptr_ }
}

impl __deque_iterator_LoopStackEntry_be88 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry { self.__ptr_ }
}

impl __deque_iterator_ExceptionHandler_d6bb {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut BytecodeGraphBuilder_ExceptionHandler { self.__ptr_ }
}

impl __deque_iterator_IteratorsStates_7924 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates { self.__ptr_ }
}

impl __deque_iterator_DFSStackEntry_f5a4 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut ControlEquivalence_DFSStackEntry { self.__ptr_ }
}

impl __deque_iterator_933d {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut DeoptimizationExit { self.__ptr_ }
}

impl __deque_iterator_NodeState_ee58 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut EffectGraphReducer_NodeState { self.__ptr_ }
}

impl __deque_iterator_NodeState_361e {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut GraphReducer_NodeState { self.__ptr_ }
}

impl __deque_iterator_Node_ptr_a0e4 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut Node { self.__ptr_ }
}

impl __deque_iterator_NodeState_3f3b {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut RepresentationSelector_NodeState { self.__ptr_ }
}

impl __deque_iterator_RpoNumber_1b21 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut RpoNumber { self.__ptr_ }
}

impl __deque_iterator_OpIndex_db94 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut OpIndex { self.__ptr_ }
}

impl __deque_iterator_SnapshotData_e307 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut SnapshotTable_bool_SnapshotData { self.__ptr_ }
}

impl __deque_iterator_SnapshotData_fded {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut SnapshotTable_const_ValueNode_ptr_SnapshotData { self.__ptr_ }
}

impl __deque_iterator_SnapshotData_da26 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut SnapshotTable_MapMaskAndOr_SnapshotData { self.__ptr_ }
}

impl __deque_iterator_SnapshotData_98d7 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496 { self.__ptr_ }
}

impl __deque_iterator_SnapshotData_0d3c {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut SnapshotTable_OpIndex_VariableData_SnapshotData { self.__ptr_ }
}

impl __deque_iterator_SnapshotData_50f2 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db { self.__ptr_ }
}

impl __deque_iterator_SnapshotData_129a {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut SnapshotTable_8e6a_SnapshotData { self.__ptr_ }
}

impl __deque_iterator_SnapshotData_e80b {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut SnapshotTable_Type_SnapshotData { self.__ptr_ }
}

impl __deque_iterator_SnapshotData_c561 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut SnapshotTable_ValueNode_ptr_SnapshotData { self.__ptr_ }
}

impl __deque_iterator_SnapshotData_8deb {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut FieldValuesTable_SnapshotData { self.__ptr_ }
}

impl __deque_iterator_SnapshotData_bd7e {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut SnapshotTable_ValueType_SnapshotData { self.__ptr_ }
}

impl __deque_iterator_af81 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut SnapshotTableEntry_bool_NoKeyData { self.__ptr_ }
}

impl __deque_iterator_4931 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData { self.__ptr_ }
}

impl __deque_iterator_a664 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData { self.__ptr_ }
}

impl __deque_iterator_6d1a {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1 { self.__ptr_ }
}

impl __deque_iterator_9951 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut SnapshotTableEntry_OpIndex_VariableData { self.__ptr_ }
}

impl __deque_iterator_fcbb {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b { self.__ptr_ }
}

impl __deque_iterator_9e94 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut SnapshotTableEntry_9c35 { self.__ptr_ }
}

impl __deque_iterator_d9b0 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut SnapshotTableEntry_Type_NoKeyData { self.__ptr_ }
}

impl __deque_iterator_6457 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData { self.__ptr_ }
}

impl __deque_iterator_8b19 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut SnapshotTableEntry_ValueNode_ptr_ObjectField { self.__ptr_ }
}

impl __deque_iterator_03c9 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut SnapshotTableEntry_ValueType_NoKeyData { self.__ptr_ }
}

impl __deque_iterator_RegisterInfo_ptr_a931 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut BytecodeRegisterOptimizer_RegisterInfo { self.__ptr_ }
}

impl __deque_iterator_LoopEffects_ptr_20a1 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut LoopEffects { self.__ptr_ }
}

impl __deque_iterator_4b3e {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut MaglevGraphBuilder_HandlerTableEntry { self.__ptr_ }
}

impl __deque_iterator_State_State_ptr_4d3b {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut State { self.__ptr_ }
}

impl __deque_iterator_CachedScript_11ce {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut V8DebuggerAgentImpl_CachedScript { self.__ptr_ }
}

impl __deque_iterator_437e {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const pair_i32_V8StackTraceId { self.__ptr_ }
}

impl __deque_iterator_eb47 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const pair_Nestability_unique_ptr_Task { self.__ptr_ }
}

impl __deque_iterator_fe89 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_Nestability_unique_ptr_Task { self.__ptr_ }
}

impl __deque_iterator_CompressedEntry_701e {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut SafepointTableBuilder_CompressedEntry { self.__ptr_ }
}

impl __deque_iterator_CachedScript_11ce {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut V8DebuggerAgentImpl_CachedScript { self.__ptr_ }
}

impl __deque_iterator_i32_i32_ptr_4e4a {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*this).__ptr_.add(1);
        if rt::ptr_diff((*this).__ptr_, *(*this).__m_iter_) == 128 {
            (*this).__m_iter_ = (*this).__m_iter_.add(1);
            (*this).__ptr_ = *(*this).__m_iter_;
        }
        this
    }
}

impl __deque_iterator___state_i8_f415 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*this).__ptr_.add(1);
        if rt::ptr_diff((*this).__ptr_, *(*this).__m_iter_) == 5 {
            (*this).__m_iter_ = (*this).__m_iter_.add(1);
            (*this).__ptr_ = *(*this).__m_iter_;
        }
        this
    }
}

impl __deque_iterator_437e {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*this).__ptr_.add(1);
        if rt::ptr_diff((*this).__ptr_, *(*this).__m_iter_) == 12 {
            (*this).__m_iter_ = (*this).__m_iter_.add(1);
            (*this).__ptr_ = *(*this).__m_iter_;
        }
        this
    }
}

impl __deque_iterator_eb47 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*this).__ptr_.add(1);
        if rt::ptr_diff((*this).__ptr_, *(*this).__m_iter_) == 32 {
            (*this).__m_iter_ = (*this).__m_iter_.add(1);
            (*this).__ptr_ = *(*this).__m_iter_;
        }
        this
    }
}

impl __deque_iterator_fe89 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*this).__ptr_.add(1);
        if rt::ptr_diff((*this).__ptr_, *(*this).__m_iter_) == 32 {
            (*this).__m_iter_ = (*this).__m_iter_.add(1);
            (*this).__ptr_ = *(*this).__m_iter_;
        }
        this
    }
}

impl __deque_iterator_172a {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*this).__ptr_.add(1);
        if rt::ptr_diff((*this).__ptr_, *(*this).__m_iter_) == 64 {
            (*this).__m_iter_ = (*this).__m_iter_.add(1);
            (*this).__ptr_ = *(*this).__m_iter_;
        }
        this
    }
}

impl __deque_iterator_unique_ptr_Task_9da9 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*this).__ptr_.add(1);
        if rt::ptr_diff((*this).__ptr_, *(*this).__m_iter_) == 64 {
            (*this).__m_iter_ = (*this).__m_iter_.add(1);
            (*this).__ptr_ = *(*this).__m_iter_;
        }
        this
    }
}

impl __deque_iterator_09fb {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*this).__ptr_.add(1);
        if rt::ptr_diff((*this).__ptr_, *(*this).__m_iter_) == 64 {
            (*this).__m_iter_ = (*this).__m_iter_.add(1);
            (*this).__ptr_ = *(*this).__m_iter_;
        }
        this
    }
}

impl __deque_iterator_2c75 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*this).__ptr_.add(1);
        if rt::ptr_diff((*this).__ptr_, *(*this).__m_iter_) == 64 {
            (*this).__m_iter_ = (*this).__m_iter_.add(1);
            (*this).__ptr_ = *(*this).__m_iter_;
        }
        this
    }
}

impl __deque_iterator_3129 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*this).__ptr_.add(1);
        if rt::ptr_diff((*this).__ptr_, *(*this).__m_iter_) == 64 {
            (*this).__m_iter_ = (*this).__m_iter_.add(1);
            (*this).__ptr_ = *(*this).__m_iter_;
        }
        this
    }
}

impl __deque_iterator_167a {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*this).__ptr_.add(1);
        if rt::ptr_diff((*this).__ptr_, *(*this).__m_iter_) == 21 {
            (*this).__m_iter_ = (*this).__m_iter_.add(1);
            (*this).__ptr_ = *(*this).__m_iter_;
        }
        this
    }
}

impl __deque_iterator_Node_Node_ptr_95e4 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*this).__ptr_.add(1);
        if rt::ptr_diff((*this).__ptr_, *(*this).__m_iter_) == 5 {
            (*this).__m_iter_ = (*this).__m_iter_.add(1);
            (*this).__ptr_ = *(*this).__m_iter_;
        }
        this
    }
}

impl __deque_iterator_SampleInfo_a0b5 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*this).__ptr_.add(1);
        if rt::ptr_diff((*this).__ptr_, *(*this).__m_iter_) == 9 {
            (*this).__m_iter_ = (*this).__m_iter_.add(1);
            (*this).__ptr_ = *(*this).__m_iter_;
        }
        this
    }
}

impl __deque_iterator_f71c {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*this).__ptr_.add(1);
        if rt::ptr_diff((*this).__ptr_, *(*this).__m_iter_) == 32 {
            (*this).__m_iter_ = (*this).__m_iter_.add(1);
            (*this).__ptr_ = *(*this).__m_iter_;
        }
        this
    }
}

impl __deque_iterator_HeapEntry_feb1 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*this).__ptr_.add(1);
        if rt::ptr_diff((*this).__ptr_, *(*this).__m_iter_) == 12 {
            (*this).__m_iter_ = (*this).__m_iter_.add(1);
            (*this).__ptr_ = *(*this).__m_iter_;
        }
        this
    }
}

impl __deque_iterator_HeapEntry_f72d {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*this).__ptr_.add(1);
        if rt::ptr_diff((*this).__ptr_, *(*this).__m_iter_) == 12 {
            (*this).__m_iter_ = (*this).__m_iter_.add(1);
            (*this).__ptr_ = *(*this).__m_iter_;
        }
        this
    }
}

impl __deque_iterator_HeapGraphEdge_2df6 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*this).__ptr_.add(1);
        if rt::ptr_diff((*this).__ptr_, *(*this).__m_iter_) == 21 {
            (*this).__m_iter_ = (*this).__m_iter_.add(1);
            (*this).__ptr_ = *(*this).__m_iter_;
        }
        this
    }
}

impl __deque_iterator_CompressedEntry_701e {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*this).__ptr_.add(1);
        if rt::ptr_diff((*this).__ptr_, *(*this).__m_iter_) == 16 {
            (*this).__m_iter_ = (*this).__m_iter_.add(1);
            (*this).__ptr_ = *(*this).__m_iter_;
        }
        this
    }
}

impl __deque_iterator_31f5 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*this).__ptr_.add(1);
        if rt::ptr_diff((*this).__ptr_, *(*this).__m_iter_) == 64 {
            (*this).__m_iter_ = (*this).__m_iter_.add(1);
            (*this).__ptr_ = *(*this).__m_iter_;
        }
        this
    }
}

impl __deque_iterator_933d {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*this).__ptr_.add(1);
        if rt::ptr_diff((*this).__ptr_, *(*this).__m_iter_) == 64 {
            (*this).__m_iter_ = (*this).__m_iter_.add(1);
            (*this).__ptr_ = *(*this).__m_iter_;
        }
        this
    }
}

impl __deque_iterator_RegisterInfo_ptr_a931 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*this).__ptr_.add(1);
        if rt::ptr_diff((*this).__ptr_, *(*this).__m_iter_) == 64 {
            (*this).__m_iter_ = (*this).__m_iter_.add(1);
            (*this).__ptr_ = *(*this).__m_iter_;
        }
        this
    }
}

impl __deque_iterator_CachedScript_11ce {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*this).__ptr_.add(1);
        if rt::ptr_diff((*this).__ptr_, *(*this).__m_iter_) == 5 {
            (*this).__m_iter_ = (*this).__m_iter_.add(1);
            (*this).__ptr_ = *(*this).__m_iter_;
        }
        this
    }
}

impl __deque_iterator_eb47 {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let tmp = *this;
        Self::op_inc(this);
        tmp
    }
}

impl __deque_iterator_fe89 {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let tmp = *this;
        Self::op_inc(this);
        tmp
    }
}

impl __deque_iterator___state_i8_f415 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        if (*this).__ptr_ == *(*this).__m_iter_ {
            (*this).__m_iter_ = (*this).__m_iter_.sub(1);
            (*this).__ptr_ = (*(*this).__m_iter_).add(5);
        }
        (*this).__ptr_ = (*this).__ptr_.sub(1);
        this
    }
}

impl __deque_iterator_pair_usize_usize_b982 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        if (*this).__ptr_ == *(*this).__m_iter_ {
            (*this).__m_iter_ = (*this).__m_iter_.sub(1);
            (*this).__ptr_ = (*(*this).__m_iter_).add(32);
        }
        (*this).__ptr_ = (*this).__ptr_.sub(1);
        this
    }
}

impl __deque_iterator_167a {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        if (*this).__ptr_ == *(*this).__m_iter_ {
            (*this).__m_iter_ = (*this).__m_iter_.sub(1);
            (*this).__ptr_ = (*(*this).__m_iter_).add(21);
        }
        (*this).__ptr_ = (*this).__ptr_.sub(1);
        this
    }
}

impl __deque_iterator_HeapEntry_f72d {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        if (*this).__ptr_ == *(*this).__m_iter_ {
            (*this).__m_iter_ = (*this).__m_iter_.sub(1);
            (*this).__ptr_ = (*(*this).__m_iter_).add(12);
        }
        (*this).__ptr_ = (*this).__ptr_.sub(1);
        this
    }
}

impl __deque_iterator_HeapGraphEdge_2df6 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        if (*this).__ptr_ == *(*this).__m_iter_ {
            (*this).__m_iter_ = (*this).__m_iter_.sub(1);
            (*this).__ptr_ = (*(*this).__m_iter_).add(21);
        }
        (*this).__ptr_ = (*this).__ptr_.sub(1);
        this
    }
}

impl __deque_iterator_CompressedEntry_701e {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        if (*this).__ptr_ == *(*this).__m_iter_ {
            (*this).__m_iter_ = (*this).__m_iter_.sub(1);
            (*this).__ptr_ = (*(*this).__m_iter_).add(16);
        }
        (*this).__ptr_ = (*this).__ptr_.sub(1);
        this
    }
}

impl __deque_iterator_31f5 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        if (*this).__ptr_ == *(*this).__m_iter_ {
            (*this).__m_iter_ = (*this).__m_iter_.sub(1);
            (*this).__ptr_ = (*(*this).__m_iter_).add(64);
        }
        (*this).__ptr_ = (*this).__ptr_.sub(1);
        this
    }
}

impl __deque_iterator_933d {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        if (*this).__ptr_ == *(*this).__m_iter_ {
            (*this).__m_iter_ = (*this).__m_iter_.sub(1);
            (*this).__ptr_ = (*(*this).__m_iter_).add(64);
        }
        (*this).__ptr_ = (*this).__ptr_.sub(1);
        this
    }
}

impl __deque_iterator_SnapshotData_e307 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        if (*this).__ptr_ == *(*this).__m_iter_ {
            (*this).__m_iter_ = (*this).__m_iter_.sub(1);
            (*this).__ptr_ = (*(*this).__m_iter_).add(16);
        }
        (*this).__ptr_ = (*this).__ptr_.sub(1);
        this
    }
}

impl __deque_iterator_SnapshotData_fded {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        if (*this).__ptr_ == *(*this).__m_iter_ {
            (*this).__m_iter_ = (*this).__m_iter_.sub(1);
            (*this).__ptr_ = (*(*this).__m_iter_).add(16);
        }
        (*this).__ptr_ = (*this).__ptr_.sub(1);
        this
    }
}

impl __deque_iterator_SnapshotData_da26 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        if (*this).__ptr_ == *(*this).__m_iter_ {
            (*this).__m_iter_ = (*this).__m_iter_.sub(1);
            (*this).__ptr_ = (*(*this).__m_iter_).add(16);
        }
        (*this).__ptr_ = (*this).__ptr_.sub(1);
        this
    }
}

impl __deque_iterator_SnapshotData_98d7 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        if (*this).__ptr_ == *(*this).__m_iter_ {
            (*this).__m_iter_ = (*this).__m_iter_.sub(1);
            (*this).__ptr_ = (*(*this).__m_iter_).add(16);
        }
        (*this).__ptr_ = (*this).__ptr_.sub(1);
        this
    }
}

impl __deque_iterator_SnapshotData_0d3c {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        if (*this).__ptr_ == *(*this).__m_iter_ {
            (*this).__m_iter_ = (*this).__m_iter_.sub(1);
            (*this).__ptr_ = (*(*this).__m_iter_).add(16);
        }
        (*this).__ptr_ = (*this).__ptr_.sub(1);
        this
    }
}

impl __deque_iterator_SnapshotData_50f2 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        if (*this).__ptr_ == *(*this).__m_iter_ {
            (*this).__m_iter_ = (*this).__m_iter_.sub(1);
            (*this).__ptr_ = (*(*this).__m_iter_).add(16);
        }
        (*this).__ptr_ = (*this).__ptr_.sub(1);
        this
    }
}

impl __deque_iterator_SnapshotData_129a {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        if (*this).__ptr_ == *(*this).__m_iter_ {
            (*this).__m_iter_ = (*this).__m_iter_.sub(1);
            (*this).__ptr_ = (*(*this).__m_iter_).add(16);
        }
        (*this).__ptr_ = (*this).__ptr_.sub(1);
        this
    }
}

impl __deque_iterator_SnapshotData_e80b {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        if (*this).__ptr_ == *(*this).__m_iter_ {
            (*this).__m_iter_ = (*this).__m_iter_.sub(1);
            (*this).__ptr_ = (*(*this).__m_iter_).add(16);
        }
        (*this).__ptr_ = (*this).__ptr_.sub(1);
        this
    }
}

impl __deque_iterator_SnapshotData_c561 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        if (*this).__ptr_ == *(*this).__m_iter_ {
            (*this).__m_iter_ = (*this).__m_iter_.sub(1);
            (*this).__ptr_ = (*(*this).__m_iter_).add(16);
        }
        (*this).__ptr_ = (*this).__ptr_.sub(1);
        this
    }
}

impl __deque_iterator_SnapshotData_8deb {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        if (*this).__ptr_ == *(*this).__m_iter_ {
            (*this).__m_iter_ = (*this).__m_iter_.sub(1);
            (*this).__ptr_ = (*(*this).__m_iter_).add(16);
        }
        (*this).__ptr_ = (*this).__ptr_.sub(1);
        this
    }
}

impl __deque_iterator_SnapshotData_bd7e {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        if (*this).__ptr_ == *(*this).__m_iter_ {
            (*this).__m_iter_ = (*this).__m_iter_.sub(1);
            (*this).__ptr_ = (*(*this).__m_iter_).add(16);
        }
        (*this).__ptr_ = (*this).__ptr_.sub(1);
        this
    }
}

impl __deque_iterator_af81 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        if (*this).__ptr_ == *(*this).__m_iter_ {
            (*this).__m_iter_ = (*this).__m_iter_.sub(1);
            (*this).__ptr_ = (*(*this).__m_iter_).add(42);
        }
        (*this).__ptr_ = (*this).__ptr_.sub(1);
        this
    }
}

impl __deque_iterator_4931 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        if (*this).__ptr_ == *(*this).__m_iter_ {
            (*this).__m_iter_ = (*this).__m_iter_.sub(1);
            (*this).__ptr_ = (*(*this).__m_iter_).add(32);
        }
        (*this).__ptr_ = (*this).__ptr_.sub(1);
        this
    }
}

impl __deque_iterator_a664 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        if (*this).__ptr_ == *(*this).__m_iter_ {
            (*this).__m_iter_ = (*this).__m_iter_.sub(1);
            (*this).__ptr_ = (*(*this).__m_iter_).add(21);
        }
        (*this).__ptr_ = (*this).__ptr_.sub(1);
        this
    }
}

impl __deque_iterator_6d1a {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        if (*this).__ptr_ == *(*this).__m_iter_ {
            (*this).__m_iter_ = (*this).__m_iter_.sub(1);
            (*this).__ptr_ = (*(*this).__m_iter_).add(8);
        }
        (*this).__ptr_ = (*this).__ptr_.sub(1);
        this
    }
}

impl __deque_iterator_9951 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        if (*this).__ptr_ == *(*this).__m_iter_ {
            (*this).__m_iter_ = (*this).__m_iter_.sub(1);
            (*this).__ptr_ = (*(*this).__m_iter_).add(16);
        }
        (*this).__ptr_ = (*this).__ptr_.sub(1);
        this
    }
}

impl __deque_iterator_fcbb {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        if (*this).__ptr_ == *(*this).__m_iter_ {
            (*this).__m_iter_ = (*this).__m_iter_.sub(1);
            (*this).__ptr_ = (*(*this).__m_iter_).add(8);
        }
        (*this).__ptr_ = (*this).__ptr_.sub(1);
        this
    }
}

impl __deque_iterator_9e94 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        if (*this).__ptr_ == *(*this).__m_iter_ {
            (*this).__m_iter_ = (*this).__m_iter_.sub(1);
            (*this).__ptr_ = (*(*this).__m_iter_).add(12);
        }
        (*this).__ptr_ = (*this).__ptr_.sub(1);
        this
    }
}

impl __deque_iterator_d9b0 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        if (*this).__ptr_ == *(*this).__m_iter_ {
            (*this).__m_iter_ = (*this).__m_iter_.sub(1);
            (*this).__ptr_ = (*(*this).__m_iter_).add(16);
        }
        (*this).__ptr_ = (*this).__ptr_.sub(1);
        this
    }
}

impl __deque_iterator_6457 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        if (*this).__ptr_ == *(*this).__m_iter_ {
            (*this).__m_iter_ = (*this).__m_iter_.sub(1);
            (*this).__ptr_ = (*(*this).__m_iter_).add(32);
        }
        (*this).__ptr_ = (*this).__ptr_.sub(1);
        this
    }
}

impl __deque_iterator_8b19 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        if (*this).__ptr_ == *(*this).__m_iter_ {
            (*this).__m_iter_ = (*this).__m_iter_.sub(1);
            (*this).__ptr_ = (*(*this).__m_iter_).add(16);
        }
        (*this).__ptr_ = (*this).__ptr_.sub(1);
        this
    }
}

impl __deque_iterator_03c9 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        if (*this).__ptr_ == *(*this).__m_iter_ {
            (*this).__m_iter_ = (*this).__m_iter_.sub(1);
            (*this).__ptr_ = (*(*this).__m_iter_).add(42);
        }
        (*this).__ptr_ = (*this).__ptr_.sub(1);
        this
    }
}

impl __deque_iterator_State_State_ptr_4d3b {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        if (*this).__ptr_ == *(*this).__m_iter_ {
            (*this).__m_iter_ = (*this).__m_iter_.sub(1);
            (*this).__ptr_ = (*(*this).__m_iter_).add(64);
        }
        (*this).__ptr_ = (*this).__ptr_.sub(1);
        this
    }
}

impl __deque_iterator_d6ff {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, mut __n: isize) -> *mut Self {
        if __n != 0 {
            __n = __n.wrapping_add(rt::ptr_diff((*this).__ptr_, *(*this).__m_iter_));
            if __n > 0 {
                (*this).__m_iter_ = (*this).__m_iter_.offset(__n / 32);
                (*this).__ptr_ = (*(*this).__m_iter_).offset(__n % 32);
            } else {
                let z: isize = (32isize - 1).wrapping_sub(__n);
                (*this).__m_iter_ = (*this).__m_iter_.offset((z / 32).wrapping_neg());
                (*this).__ptr_ = (*(*this).__m_iter_).offset((32isize - 1).wrapping_sub(z % 32));
            }
        }
        this
    }
}

impl __deque_iterator_fe89 {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, mut __n: isize) -> *mut Self {
        if __n != 0 {
            __n = __n.wrapping_add(rt::ptr_diff((*this).__ptr_, *(*this).__m_iter_));
            if __n > 0 {
                (*this).__m_iter_ = (*this).__m_iter_.offset(__n / 32);
                (*this).__ptr_ = (*(*this).__m_iter_).offset(__n % 32);
            } else {
                let z: isize = (32isize - 1).wrapping_sub(__n);
                (*this).__m_iter_ = (*this).__m_iter_.offset((z / 32).wrapping_neg());
                (*this).__ptr_ = (*(*this).__m_iter_).offset((32isize - 1).wrapping_sub(z % 32));
            }
        }
        this
    }
}

impl __deque_iterator_SampleInfo_a0b5 {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, mut __n: isize) -> *mut Self {
        if __n != 0 {
            __n = __n.wrapping_add(rt::ptr_diff((*this).__ptr_, *(*this).__m_iter_));
            if __n > 0 {
                (*this).__m_iter_ = (*this).__m_iter_.offset(__n / 9);
                (*this).__ptr_ = (*(*this).__m_iter_).offset(__n % 9);
            } else {
                let z: isize = (9isize - 1).wrapping_sub(__n);
                (*this).__m_iter_ = (*this).__m_iter_.offset((z / 9).wrapping_neg());
                (*this).__ptr_ = (*(*this).__m_iter_).offset((9isize - 1).wrapping_sub(z % 9));
            }
        }
        this
    }
}

impl __deque_iterator_CompressedEntry_701e {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, mut __n: isize) -> *mut Self {
        if __n != 0 {
            __n = __n.wrapping_add(rt::ptr_diff((*this).__ptr_, *(*this).__m_iter_));
            if __n > 0 {
                (*this).__m_iter_ = (*this).__m_iter_.offset(__n / 16);
                (*this).__ptr_ = (*(*this).__m_iter_).offset(__n % 16);
            } else {
                let z: isize = (16isize - 1).wrapping_sub(__n);
                (*this).__m_iter_ = (*this).__m_iter_.offset((z / 16).wrapping_neg());
                (*this).__ptr_ = (*(*this).__m_iter_).offset((16isize - 1).wrapping_sub(z % 16));
            }
        }
        this
    }
}

impl __deque_iterator_31f5 {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, mut __n: isize) -> *mut Self {
        if __n != 0 {
            __n = __n.wrapping_add(rt::ptr_diff((*this).__ptr_, *(*this).__m_iter_));
            if __n > 0 {
                (*this).__m_iter_ = (*this).__m_iter_.offset(__n / 64);
                (*this).__ptr_ = (*(*this).__m_iter_).offset(__n % 64);
            } else {
                let z: isize = (64isize - 1).wrapping_sub(__n);
                (*this).__m_iter_ = (*this).__m_iter_.offset((z / 64).wrapping_neg());
                (*this).__ptr_ = (*(*this).__m_iter_).offset((64isize - 1).wrapping_sub(z % 64));
            }
        }
        this
    }
}

impl __deque_iterator_933d {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, mut __n: isize) -> *mut Self {
        if __n != 0 {
            __n = __n.wrapping_add(rt::ptr_diff((*this).__ptr_, *(*this).__m_iter_));
            if __n > 0 {
                (*this).__m_iter_ = (*this).__m_iter_.offset(__n / 64);
                (*this).__ptr_ = (*(*this).__m_iter_).offset(__n % 64);
            } else {
                let z: isize = (64isize - 1).wrapping_sub(__n);
                (*this).__m_iter_ = (*this).__m_iter_.offset((z / 64).wrapping_neg());
                (*this).__ptr_ = (*(*this).__m_iter_).offset((64isize - 1).wrapping_sub(z % 64));
            }
        }
        this
    }
}

impl __deque_iterator_LoopEffects_ptr_20a1 {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, mut __n: isize) -> *mut Self {
        if __n != 0 {
            __n = __n.wrapping_add(rt::ptr_diff((*this).__ptr_, *(*this).__m_iter_));
            if __n > 0 {
                (*this).__m_iter_ = (*this).__m_iter_.offset(__n / 64);
                (*this).__ptr_ = (*(*this).__m_iter_).offset(__n % 64);
            } else {
                let z: isize = (64isize - 1).wrapping_sub(__n);
                (*this).__m_iter_ = (*this).__m_iter_.offset((z / 64).wrapping_neg());
                (*this).__ptr_ = (*(*this).__m_iter_).offset((64isize - 1).wrapping_sub(z % 64));
            }
        }
        this
    }
}

impl __deque_iterator_31f5 {
    #[inline]
    pub unsafe fn op_sub_assign(this: *mut Self, __n: isize) -> *mut Self {
        Self::op_add_assign(this, __n.wrapping_neg())
    }
}

impl __deque_iterator_933d {
    #[inline]
    pub unsafe fn op_sub_assign(this: *mut Self, __n: isize) -> *mut Self {
        Self::op_add_assign(this, __n.wrapping_neg())
    }
}

impl __deque_iterator_LoopEffects_ptr_20a1 {
    #[inline]
    pub unsafe fn op_sub_assign(this: *mut Self, __n: isize) -> *mut Self {
        Self::op_add_assign(this, __n.wrapping_neg())
    }
}

impl __deque_iterator_d6ff {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut t = self;
        Self::op_add_assign(&raw mut t, __n);
        t
    }
}

impl __deque_iterator_fe89 {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut t = self;
        Self::op_add_assign(&raw mut t, __n);
        t
    }
}

impl __deque_iterator_SampleInfo_a0b5 {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut t = self;
        Self::op_add_assign(&raw mut t, __n);
        t
    }
}

impl __deque_iterator_CompressedEntry_701e {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut t = self;
        Self::op_add_assign(&raw mut t, __n);
        t
    }
}

impl __deque_iterator_31f5 {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut t = self;
        Self::op_add_assign(&raw mut t, __n);
        t
    }
}

impl __deque_iterator_933d {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut t = self;
        Self::op_add_assign(&raw mut t, __n);
        t
    }
}

impl __deque_iterator_31f5 {
    #[inline]
    pub unsafe fn op_sub(self, __n: isize) -> Self {
        let mut t = self;
        Self::op_sub_assign(&raw mut t, __n);
        t
    }
}

impl __deque_iterator_933d {
    #[inline]
    pub unsafe fn op_sub(self, __n: isize) -> Self {
        let mut t = self;
        Self::op_sub_assign(&raw mut t, __n);
        t
    }
}

impl __deque_iterator_LoopEffects_ptr_20a1 {
    #[inline]
    pub unsafe fn op_sub(self, __n: isize) -> Self {
        let mut t = self;
        Self::op_sub_assign(&raw mut t, __n);
        t
    }
}

#[inline]
pub unsafe fn op_sub___deque_iterator_933d_ref(__x: __deque_iterator_933d, __y: __deque_iterator_933d) -> isize {
    if !op_eq___deque_iterator_933d_ref(__x, __y) {
        return rt::ptr_diff(__x.__m_iter_, __y.__m_iter_)
            .wrapping_mul(64)
            .wrapping_add(rt::ptr_diff(__x.__ptr_, *__x.__m_iter_))
            .wrapping_sub(rt::ptr_diff(__y.__ptr_, *__y.__m_iter_));
    }
    0
}

#[inline]
pub unsafe fn op_sub(__x: __deque_iterator_31f5, __y: __deque_iterator_31f5) -> isize {
    if !op_eq___deque_iterator_31f5_ref(__x, __y) {
        return rt::ptr_diff(__x.__m_iter_, __y.__m_iter_)
            .wrapping_mul(64)
            .wrapping_add(rt::ptr_diff(__x.__ptr_, *__x.__m_iter_))
            .wrapping_sub(rt::ptr_diff(__y.__ptr_, *__y.__m_iter_));
    }
    0
}

#[inline]
pub unsafe fn op_sub___deque_iterator_eb47_ref(__x: __deque_iterator_eb47, __y: __deque_iterator_eb47) -> isize {
    if !op_eq___deque_iterator_eb47_ref(__x, __y) {
        return rt::ptr_diff(__x.__m_iter_, __y.__m_iter_)
            .wrapping_mul(32)
            .wrapping_add(rt::ptr_diff(__x.__ptr_, *__x.__m_iter_))
            .wrapping_sub(rt::ptr_diff(__y.__ptr_, *__y.__m_iter_));
    }
    0
}

#[inline]
pub unsafe fn op_sub___deque_iterator_3904_ref(__x: __deque_iterator_3904, __y: __deque_iterator_3904) -> isize {
    if !op_eq___deque_iterator_3904_ref(__x, __y) {
        return rt::ptr_diff(__x.__m_iter_, __y.__m_iter_)
            .wrapping_mul(64)
            .wrapping_add(rt::ptr_diff(__x.__ptr_, *__x.__m_iter_))
            .wrapping_sub(rt::ptr_diff(__y.__ptr_, *__y.__m_iter_));
    }
    0
}

impl __deque_iterator_31f5 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut TurbofanCompilationJob { self.op_add(__n).op_deref() }
}

impl __deque_iterator_933d {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut DeoptimizationExit { self.op_add(__n).op_deref() }
}

#[inline]
pub unsafe fn op_eq___deque_iterator_CachedScript_11ce_ref(
    __x: __deque_iterator_CachedScript_11ce,
    __y: __deque_iterator_CachedScript_11ce,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___deque_iterator_172a_ref(__x: __deque_iterator_172a, __y: __deque_iterator_172a) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___deque_iterator_HeapEntry_f72d_ref(
    __x: __deque_iterator_HeapEntry_f72d,
    __y: __deque_iterator_HeapEntry_f72d,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___deque_iterator_167a_ref(__x: __deque_iterator_167a, __y: __deque_iterator_167a) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___deque_iterator_RegisterInfo_ptr_a931_ref(
    __x: __deque_iterator_RegisterInfo_ptr_a931,
    __y: __deque_iterator_RegisterInfo_ptr_a931,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___deque_iterator_437e_ref(__x: __deque_iterator_437e, __y: __deque_iterator_437e) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___deque_iterator_CompressedEntry_701e_ref(
    __x: __deque_iterator_CompressedEntry_701e,
    __y: __deque_iterator_CompressedEntry_701e,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___deque_iterator_933d_ref(__x: __deque_iterator_933d, __y: __deque_iterator_933d) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___deque_iterator_d6ff_ref(__x: __deque_iterator_d6ff, __y: __deque_iterator_d6ff) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___deque_iterator_3129_ref(__x: __deque_iterator_3129, __y: __deque_iterator_3129) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___deque_iterator_SampleInfo_a0b5_ref(
    __x: __deque_iterator_SampleInfo_a0b5,
    __y: __deque_iterator_SampleInfo_a0b5,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___deque_iterator_i32_i32_ptr_4e4a_ref(
    __x: __deque_iterator_i32_i32_ptr_4e4a,
    __y: __deque_iterator_i32_i32_ptr_4e4a,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___deque_iterator_f71c_ref(__x: __deque_iterator_f71c, __y: __deque_iterator_f71c) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___deque_iterator_Node_Node_ptr_95e4_ref(
    __x: __deque_iterator_Node_Node_ptr_95e4,
    __y: __deque_iterator_Node_Node_ptr_95e4,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___deque_iterator_2c75_ref(__x: __deque_iterator_2c75, __y: __deque_iterator_2c75) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___deque_iterator_unique_ptr_Task_9da9_ref(
    __x: __deque_iterator_unique_ptr_Task_9da9,
    __y: __deque_iterator_unique_ptr_Task_9da9,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___deque_iterator_HeapEntry_feb1_ref(
    __x: __deque_iterator_HeapEntry_feb1,
    __y: __deque_iterator_HeapEntry_feb1,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___deque_iterator_31f5_ref(__x: __deque_iterator_31f5, __y: __deque_iterator_31f5) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___deque_iterator_fe89_ref(__x: __deque_iterator_fe89, __y: __deque_iterator_fe89) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___deque_iterator_eb47_ref(__x: __deque_iterator_eb47, __y: __deque_iterator_eb47) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___deque_iterator_HeapGraphEdge_2df6_ref(
    __x: __deque_iterator_HeapGraphEdge_2df6,
    __y: __deque_iterator_HeapGraphEdge_2df6,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___deque_iterator_3904_ref(__x: __deque_iterator_3904, __y: __deque_iterator_3904) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___deque_iterator___state_i8_f415_ref(
    __x: __deque_iterator___state_i8_f415,
    __y: __deque_iterator___state_i8_f415,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___deque_iterator_09fb_ref(__x: __deque_iterator_09fb, __y: __deque_iterator_09fb) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_cmp___deque_iterator_933d_ref(
    __x: __deque_iterator_933d,
    __y: __deque_iterator_933d,
) -> strong_ordering {
    if __x.__m_iter_ < __y.__m_iter_ {
        return strong_ordering::less;
    }
    if __x.__m_iter_ == __y.__m_iter_ {
        return if __x.__ptr_ < __y.__ptr_ {
            strong_ordering::less
        } else if __x.__ptr_ > __y.__ptr_ {
            strong_ordering::greater
        } else {
            strong_ordering::equal
        };
    }
    strong_ordering::greater
}

#[inline]
pub unsafe fn op_cmp(__x: __deque_iterator_31f5, __y: __deque_iterator_31f5) -> strong_ordering {
    if __x.__m_iter_ < __y.__m_iter_ {
        return strong_ordering::less;
    }
    if __x.__m_iter_ == __y.__m_iter_ {
        return if __x.__ptr_ < __y.__ptr_ {
            strong_ordering::less
        } else if __x.__ptr_ > __y.__ptr_ {
            strong_ordering::greater
        } else {
            strong_ordering::equal
        };
    }
    strong_ordering::greater
}

#[inline]
pub unsafe fn op_cmp___deque_iterator_3904_ref(
    __x: __deque_iterator_3904,
    __y: __deque_iterator_3904,
) -> strong_ordering {
    if __x.__m_iter_ < __y.__m_iter_ {
        return strong_ordering::less;
    }
    if __x.__m_iter_ == __y.__m_iter_ {
        return if __x.__ptr_ < __y.__ptr_ {
            strong_ordering::less
        } else if __x.__ptr_ > __y.__ptr_ {
            strong_ordering::greater
        } else {
            strong_ordering::equal
        };
    }
    strong_ordering::greater
}

impl __deque_iterator_State_State_ptr_e94e {
    #[inline]
    pub unsafe fn new(__m: *const *mut Formatter_State, __p: *mut Formatter_State) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_i32_i32_ptr_4e4a {
    #[inline]
    pub unsafe fn new(__m: *const *mut i32, __p: *mut i32) -> Self { Self { __m_iter_: __m, __ptr_: __p } }
}

impl __deque_iterator___state_i8_f415 {
    #[inline]
    pub unsafe fn new(__m: *const *mut __state_i8, __p: *mut __state_i8) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_ed4f {
    #[inline]
    pub unsafe fn new(
        __m: *const *mut pair_const_PendingAssessment_ptr_i32,
        __p: *mut pair_const_PendingAssessment_ptr_i32,
    ) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_437e {
    #[inline]
    pub unsafe fn new(__m: *const *mut pair_i32_V8StackTraceId, __p: *const pair_i32_V8StackTraceId) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_7987 {
    #[inline]
    pub unsafe fn new(__m: *const *mut pair_i32_V8StackTraceId, __p: *mut pair_i32_V8StackTraceId) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_pair_usize_usize_b982 {
    #[inline]
    pub unsafe fn new(__m: *const *mut pair_usize_usize, __p: *mut pair_usize_usize) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_d6ff {
    #[inline]
    pub unsafe fn new(__m: *const *mut pair_Tagged_String__i32, __p: *mut pair_Tagged_String__i32) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_eb47 {
    #[inline]
    pub unsafe fn new(
        __m: *const *mut pair_Nestability_unique_ptr_Task,
        __p: *const pair_Nestability_unique_ptr_Task,
    ) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_fe89 {
    #[inline]
    pub unsafe fn new(
        __m: *const *mut pair_Nestability_unique_ptr_Task,
        __p: *mut pair_Nestability_unique_ptr_Task,
    ) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_pair_fn_void_ptr_705c {
    #[inline]
    pub unsafe fn new(__m: *const *mut __Cr_pair_fn_void_ptr_77475, __p: *mut __Cr_pair_fn_void_ptr_77475) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_172a {
    #[inline]
    pub unsafe fn new(__m: *const *mut unique_ptr_IdleTask, __p: *mut unique_ptr_IdleTask) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_unique_ptr_Task_9da9 {
    #[inline]
    pub unsafe fn new(__m: *const *mut __Cr_unique_ptr_Task_abff1, __p: *mut __Cr_unique_ptr_Task_abff1) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_09fb {
    #[inline]
    pub unsafe fn new(
        __m: *const *mut unique_ptr_TurbofanCompilationJob,
        __p: *mut unique_ptr_TurbofanCompilationJob,
    ) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_2c75 {
    #[inline]
    pub unsafe fn new(__m: *const *mut unique_ptr_DelayedEventBase, __p: *mut unique_ptr_DelayedEventBase) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_3129 {
    #[inline]
    pub unsafe fn new(__m: *const *mut unique_ptr_V8ConsoleMessage, __p: *mut unique_ptr_V8ConsoleMessage) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_167a {
    #[inline]
    pub unsafe fn new(__m: *const *mut vector_DeserializationUnit, __p: *mut vector_DeserializationUnit) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_usize_usize_ptr_d898 {
    #[inline]
    pub unsafe fn new(__m: *const *mut usize, __p: *mut usize) -> Self { Self { __m_iter_: __m, __ptr_: __p } }
}

impl __deque_iterator_Node_Node_ptr_95e4 {
    #[inline]
    pub unsafe fn new(__m: *const *mut AllocationProfile_Node, __p: *mut AllocationProfile_Node) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_SampleInfo_a0b5 {
    #[inline]
    pub unsafe fn new(__m: *const *mut CpuProfile_SampleInfo, __p: *mut CpuProfile_SampleInfo) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_f71c {
    #[inline]
    pub unsafe fn new(__m: *const *mut DeoptimizationLiteral, __p: *const DeoptimizationLiteral) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_d353 {
    #[inline]
    pub unsafe fn new(__m: *const *mut DeoptimizationLiteral, __p: *mut DeoptimizationLiteral) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_793f {
    #[inline]
    pub unsafe fn new(
        __m: *const *mut Handle_InState_SourceTextModule_5_6,
        __p: *mut Handle_InState_SourceTextModule_5_6,
    ) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_5e80 {
    #[inline]
    pub unsafe fn new(__m: *const *mut Handle_TrustedObject, __p: *mut Handle_TrustedObject) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_HeapEntry_feb1 {
    #[inline]
    pub unsafe fn new(__m: *const *mut HeapEntry, __p: *const HeapEntry) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_HeapEntry_f72d {
    #[inline]
    pub unsafe fn new(__m: *const *mut HeapEntry, __p: *mut HeapEntry) -> Self { Self { __m_iter_: __m, __ptr_: __p } }
}

impl __deque_iterator_HeapGraphEdge_2df6 {
    #[inline]
    pub unsafe fn new(__m: *const *mut HeapGraphEdge, __p: *mut HeapGraphEdge) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_CompressedEntry_701e {
    #[inline]
    pub unsafe fn new(
        __m: *const *mut SafepointTableBuilder_CompressedEntry,
        __p: *mut SafepointTableBuilder_CompressedEntry,
    ) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_31f5 {
    #[inline]
    pub unsafe fn new(__m: *const *mut *mut TurbofanCompilationJob, __p: *mut *mut TurbofanCompilationJob) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_BasicBlock_ptr_027f {
    #[inline]
    pub unsafe fn new(__m: *const *mut *mut BasicBlock, __p: *mut *mut BasicBlock) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_LoopStackEntry_be88 {
    #[inline]
    pub unsafe fn new(
        __m: *const *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
        __p: *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
    ) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_ExceptionHandler_d6bb {
    #[inline]
    pub unsafe fn new(
        __m: *const *mut BytecodeGraphBuilder_ExceptionHandler,
        __p: *mut BytecodeGraphBuilder_ExceptionHandler,
    ) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_IteratorsStates_7924 {
    #[inline]
    pub unsafe fn new(
        __m: *const *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
        __p: *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
    ) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_DFSStackEntry_f5a4 {
    #[inline]
    pub unsafe fn new(
        __m: *const *mut ControlEquivalence_DFSStackEntry,
        __p: *mut ControlEquivalence_DFSStackEntry,
    ) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_933d {
    #[inline]
    pub unsafe fn new(__m: *const *mut *mut DeoptimizationExit, __p: *mut *mut DeoptimizationExit) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_NodeState_ee58 {
    #[inline]
    pub unsafe fn new(__m: *const *mut EffectGraphReducer_NodeState, __p: *mut EffectGraphReducer_NodeState) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_NodeState_361e {
    #[inline]
    pub unsafe fn new(__m: *const *mut GraphReducer_NodeState, __p: *mut GraphReducer_NodeState) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_Node_ptr_a0e4 {
    #[inline]
    pub unsafe fn new(__m: *const *mut *mut Node, __p: *mut *mut Node) -> Self { Self { __m_iter_: __m, __ptr_: __p } }
}

impl __deque_iterator_NodeState_3f3b {
    #[inline]
    pub unsafe fn new(
        __m: *const *mut RepresentationSelector_NodeState,
        __p: *mut RepresentationSelector_NodeState,
    ) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_RpoNumber_1b21 {
    #[inline]
    pub unsafe fn new(__m: *const *mut RpoNumber, __p: *mut RpoNumber) -> Self { Self { __m_iter_: __m, __ptr_: __p } }
}

impl __deque_iterator_OpIndex_db94 {
    #[inline]
    pub unsafe fn new(__m: *const *mut OpIndex, __p: *mut OpIndex) -> Self { Self { __m_iter_: __m, __ptr_: __p } }
}

impl __deque_iterator_SnapshotData_e307 {
    #[inline]
    pub unsafe fn new(
        __m: *const *mut SnapshotTable_bool_SnapshotData,
        __p: *mut SnapshotTable_bool_SnapshotData,
    ) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_SnapshotData_fded {
    #[inline]
    pub unsafe fn new(
        __m: *const *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
        __p: *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
    ) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_SnapshotData_da26 {
    #[inline]
    pub unsafe fn new(
        __m: *const *mut SnapshotTable_MapMaskAndOr_SnapshotData,
        __p: *mut SnapshotTable_MapMaskAndOr_SnapshotData,
    ) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_SnapshotData_98d7 {
    #[inline]
    pub unsafe fn new(
        __m: *const *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
        __p: *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
    ) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_SnapshotData_0d3c {
    #[inline]
    pub unsafe fn new(
        __m: *const *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
        __p: *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
    ) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_SnapshotData_50f2 {
    #[inline]
    pub unsafe fn new(
        __m: *const *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
        __p: *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
    ) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_SnapshotData_129a {
    #[inline]
    pub unsafe fn new(
        __m: *const *mut SnapshotTable_8e6a_SnapshotData,
        __p: *mut SnapshotTable_8e6a_SnapshotData,
    ) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_SnapshotData_e80b {
    #[inline]
    pub unsafe fn new(
        __m: *const *mut SnapshotTable_Type_SnapshotData,
        __p: *mut SnapshotTable_Type_SnapshotData,
    ) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_SnapshotData_c561 {
    #[inline]
    pub unsafe fn new(
        __m: *const *mut SnapshotTable_ValueNode_ptr_SnapshotData,
        __p: *mut SnapshotTable_ValueNode_ptr_SnapshotData,
    ) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_SnapshotData_8deb {
    #[inline]
    pub unsafe fn new(__m: *const *mut FieldValuesTable_SnapshotData, __p: *mut FieldValuesTable_SnapshotData) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_SnapshotData_bd7e {
    #[inline]
    pub unsafe fn new(
        __m: *const *mut SnapshotTable_ValueType_SnapshotData,
        __p: *mut SnapshotTable_ValueType_SnapshotData,
    ) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_af81 {
    #[inline]
    pub unsafe fn new(
        __m: *const *mut SnapshotTableEntry_bool_NoKeyData,
        __p: *mut SnapshotTableEntry_bool_NoKeyData,
    ) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_4931 {
    #[inline]
    pub unsafe fn new(
        __m: *const *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData,
        __p: *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData,
    ) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_a664 {
    #[inline]
    pub unsafe fn new(
        __m: *const *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData,
        __p: *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData,
    ) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_6d1a {
    #[inline]
    pub unsafe fn new(
        __m: *const *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
        __p: *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
    ) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_9951 {
    #[inline]
    pub unsafe fn new(
        __m: *const *mut SnapshotTableEntry_OpIndex_VariableData,
        __p: *mut SnapshotTableEntry_OpIndex_VariableData,
    ) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_fcbb {
    #[inline]
    pub unsafe fn new(
        __m: *const *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
        __p: *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
    ) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_9e94 {
    #[inline]
    pub unsafe fn new(__m: *const *mut SnapshotTableEntry_9c35, __p: *mut SnapshotTableEntry_9c35) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_d9b0 {
    #[inline]
    pub unsafe fn new(
        __m: *const *mut SnapshotTableEntry_Type_NoKeyData,
        __p: *mut SnapshotTableEntry_Type_NoKeyData,
    ) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_6457 {
    #[inline]
    pub unsafe fn new(
        __m: *const *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
        __p: *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
    ) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_8b19 {
    #[inline]
    pub unsafe fn new(
        __m: *const *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
        __p: *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
    ) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_03c9 {
    #[inline]
    pub unsafe fn new(
        __m: *const *mut SnapshotTableEntry_ValueType_NoKeyData,
        __p: *mut SnapshotTableEntry_ValueType_NoKeyData,
    ) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_RegisterInfo_ptr_a931 {
    #[inline]
    pub unsafe fn new(
        __m: *const *mut *mut BytecodeRegisterOptimizer_RegisterInfo,
        __p: *mut *mut BytecodeRegisterOptimizer_RegisterInfo,
    ) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_LoopEffects_ptr_20a1 {
    #[inline]
    pub unsafe fn new(__m: *const *mut *mut LoopEffects, __p: *mut *mut LoopEffects) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_4b3e {
    #[inline]
    pub unsafe fn new(
        __m: *const *mut MaglevGraphBuilder_HandlerTableEntry,
        __p: *mut MaglevGraphBuilder_HandlerTableEntry,
    ) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_State_State_ptr_4d3b {
    #[inline]
    pub unsafe fn new(__m: *const *mut State, __p: *mut State) -> Self { Self { __m_iter_: __m, __ptr_: __p } }
}

impl __deque_iterator_CachedScript_11ce {
    #[inline]
    pub unsafe fn new(
        __m: *const *mut V8DebuggerAgentImpl_CachedScript,
        __p: *mut V8DebuggerAgentImpl_CachedScript,
    ) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __segmented_iterator_traits_8568 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __segmented_iterator_traits_2ba1 {
    pub _empty: u8,
}

impl __segmented_iterator_traits_8568 {
    #[inline]
    pub unsafe fn __segment(__iter: __deque_iterator_fe89) -> *const *mut pair_Nestability_unique_ptr_Task {
        __iter.__m_iter_
    }
}

impl __segmented_iterator_traits_2ba1 {
    #[inline]
    pub unsafe fn __segment(__iter: __deque_iterator_31f5) -> *const *mut *mut TurbofanCompilationJob {
        __iter.__m_iter_
    }
}

impl __segmented_iterator_traits_8568 {
    #[inline]
    pub unsafe fn __local(__iter: __deque_iterator_fe89) -> *mut pair_Nestability_unique_ptr_Task { __iter.__ptr_ }
}

impl __segmented_iterator_traits_2ba1 {
    #[inline]
    pub unsafe fn __local(__iter: __deque_iterator_31f5) -> *mut *mut TurbofanCompilationJob { __iter.__ptr_ }
}

impl __segmented_iterator_traits_8568 {
    #[inline]
    pub unsafe fn __begin(
        __iter: *const *mut pair_Nestability_unique_ptr_Task,
    ) -> *mut pair_Nestability_unique_ptr_Task {
        *__iter
    }
}

impl __segmented_iterator_traits_2ba1 {
    #[inline]
    pub unsafe fn __begin(__iter: *const *mut *mut TurbofanCompilationJob) -> *mut *mut TurbofanCompilationJob {
        *__iter
    }
}

impl __segmented_iterator_traits_8568 {
    #[inline]
    pub unsafe fn __end(__iter: *const *mut pair_Nestability_unique_ptr_Task) -> *mut pair_Nestability_unique_ptr_Task {
        (*__iter).add(32)
    }
}

impl __segmented_iterator_traits_2ba1 {
    #[inline]
    pub unsafe fn __end(__iter: *const *mut *mut TurbofanCompilationJob) -> *mut *mut TurbofanCompilationJob {
        (*__iter).add(64)
    }
}

impl __segmented_iterator_traits_8568 {
    #[inline]
    pub unsafe fn __compose(
        mut __segment: *const *mut pair_Nestability_unique_ptr_Task,
        __local: *mut pair_Nestability_unique_ptr_Task,
    ) -> __deque_iterator_fe89 {
        if !__segment.is_null() && __local == Self::__end(__segment) {
            __segment = __segment.add(1);
            return __deque_iterator_fe89::new(__segment, *__segment);
        }
        __deque_iterator_fe89::new(__segment, __local)
    }
}

impl __segmented_iterator_traits_2ba1 {
    #[inline]
    pub unsafe fn __compose(
        mut __segment: *const *mut *mut TurbofanCompilationJob,
        __local: *mut *mut TurbofanCompilationJob,
    ) -> __deque_iterator_31f5 {
        if !__segment.is_null() && __local == Self::__end(__segment) {
            __segment = __segment.add(1);
            return __deque_iterator_31f5::new(__segment, *__segment);
        }
        __deque_iterator_31f5::new(__segment, __local)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_deque_State_d032c {
    pub __map_: __split_buffer_State_ptr_3c27,
    pub __start_: usize,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_i32 {
    pub __map_: __split_buffer_i32_ptr_8d4e,
    pub __start_: usize,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_i32_RecyclingZoneAllocator_i32 {
    pub __map_: __split_buffer_i32_ptr_1938,
    pub __start_: usize,
    pub __size_: usize,
    pub __alloc_: RecyclingZoneAllocator_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_isize {
    pub __map_: __split_buffer_isize_ptr_c709,
    pub __start_: usize,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque___state_i8 {
    pub __map_: __split_buffer___state_i8_ptr_c319,
    pub __start_: usize,
    pub __size_: usize,
}

impl rt::Destroy for deque___state_i8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut deque___state_i8) { deque___state_i8::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_56e4 {
    pub __map_: __split_buffer_fc4a,
    pub __start_: usize,
    pub __size_: usize,
    pub __alloc_: RecyclingZoneAllocator_120f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_pair_i32_V8StackTraceId {
    pub __map_: __split_buffer_46fe,
    pub __start_: usize,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_pair_usize_usize {
    pub __map_: __split_buffer_4b9f,
    pub __start_: usize,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_pair_Tagged_String__i32 {
    pub __map_: __split_buffer_4b14,
    pub __start_: usize,
    pub __size_: usize,
}

impl rt::Destroy for deque_pair_Tagged_String__i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut deque_pair_Tagged_String__i32) { deque_pair_Tagged_String__i32::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_pair_Nestability_unique_ptr_Task {
    pub __map_: __split_buffer_9d88,
    pub __start_: usize,
    pub __size_: usize,
}

impl rt::Destroy for deque_pair_Nestability_unique_ptr_Task {
    #[inline(always)]
    unsafe fn destroy(this: *mut deque_pair_Nestability_unique_ptr_Task) {
        deque_pair_Nestability_unique_ptr_Task::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_pair_fn_void_ptr {
    pub __map_: __split_buffer_e6cb,
    pub __start_: usize,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_unique_ptr_IdleTask {
    pub __map_: __split_buffer_100a,
    pub __start_: usize,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_unique_ptr_Task {
    pub __map_: __split_buffer_6380,
    pub __start_: usize,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_0f0e {
    pub __map_: __split_buffer_1a8e,
    pub __start_: usize,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_unique_ptr_DelayedEventBase {
    pub __map_: __split_buffer_d258,
    pub __start_: usize,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_unique_ptr_V8ConsoleMessage {
    pub __map_: __split_buffer_e572,
    pub __start_: usize,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_vector_DeserializationUnit {
    pub __map_: __split_buffer_d53f,
    pub __start_: usize,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_usize_2cf9 {
    pub __map_: __split_buffer_usize_ptr_67df,
    pub __start_: usize,
    pub __size_: usize,
    pub __alloc_: RecyclingZoneAllocator_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_Node {
    pub __map_: __split_buffer_Node_ptr_b42b,
    pub __start_: usize,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_SampleInfo {
    pub __map_: __split_buffer_SampleInfo_ptr_bb7d,
    pub __start_: usize,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_d2bf {
    pub __map_: __split_buffer_8363,
    pub __start_: usize,
    pub __size_: usize,
    pub __alloc_: RecyclingZoneAllocator_DeoptimizationLiteral,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_bdaa {
    pub __map_: __split_buffer_9c99,
    pub __start_: usize,
    pub __size_: usize,
    pub __alloc_: RecyclingZoneAllocator_0574,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_49b7 {
    pub __map_: __split_buffer_7559,
    pub __start_: usize,
    pub __size_: usize,
    pub __alloc_: RecyclingZoneAllocator_Handle_TrustedObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_HeapEntry {
    pub __map_: __split_buffer_HeapEntry_ptr_dcd5,
    pub __start_: usize,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_HeapGraphEdge {
    pub __map_: __split_buffer_49cb,
    pub __start_: usize,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_CompressedEntry_0ded {
    pub __map_: __split_buffer_219a,
    pub __start_: usize,
    pub __size_: usize,
    pub __alloc_: RecyclingZoneAllocator_CompressedEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_TurbofanCompilationJob_ptr {
    pub __map_: __split_buffer_0893,
    pub __start_: usize,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_BasicBlock_ptr_10e1 {
    pub __map_: __split_buffer_47f9,
    pub __start_: usize,
    pub __size_: usize,
    pub __alloc_: RecyclingZoneAllocator_BasicBlock_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_LoopStackEntry_c079 {
    pub __map_: __split_buffer_3d08,
    pub __start_: usize,
    pub __size_: usize,
    pub __alloc_: RecyclingZoneAllocator_LoopStackEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_ExceptionHandler_bb29 {
    pub __map_: __split_buffer_e853,
    pub __start_: usize,
    pub __size_: usize,
    pub __alloc_: RecyclingZoneAllocator_ExceptionHandler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_IteratorsStates_9124 {
    pub __map_: __split_buffer_e74c,
    pub __start_: usize,
    pub __size_: usize,
    pub __alloc_: RecyclingZoneAllocator_IteratorsStates,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_DFSStackEntry_fc16 {
    pub __map_: __split_buffer_64ef,
    pub __start_: usize,
    pub __size_: usize,
    pub __alloc_: RecyclingZoneAllocator_DFSStackEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_aad3 {
    pub __map_: __split_buffer_60c3,
    pub __start_: usize,
    pub __size_: usize,
    pub __alloc_: RecyclingZoneAllocator_DeoptimizationExit_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_NodeState_1aea {
    pub __map_: __split_buffer_NodeState_ptr_5ec3,
    pub __start_: usize,
    pub __size_: usize,
    pub __alloc_: internal_RecyclingZoneAllocator_NodeState_4261c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_NodeState_4cfa {
    pub __map_: __split_buffer_NodeState_ptr_145e,
    pub __start_: usize,
    pub __size_: usize,
    pub __alloc_: internal_RecyclingZoneAllocator_NodeState_bd13e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_Node_ptr {
    pub __map_: __split_buffer_Node_ptr_ptr_ac34,
    pub __start_: usize,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_Node_ptr_4d47 {
    pub __map_: __split_buffer_Node_ptr_ptr_0258,
    pub __start_: usize,
    pub __size_: usize,
    pub __alloc_: RecyclingZoneAllocator_Node_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_NodeState_f858 {
    pub __map_: __split_buffer_NodeState_ptr_ddc8,
    pub __start_: usize,
    pub __size_: usize,
    pub __alloc_: internal_RecyclingZoneAllocator_NodeState_9628a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_RpoNumber_4d12 {
    pub __map_: __split_buffer_RpoNumber_ptr_736d,
    pub __start_: usize,
    pub __size_: usize,
    pub __alloc_: RecyclingZoneAllocator_RpoNumber,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_OpIndex_0940 {
    pub __map_: __split_buffer_OpIndex_ptr_6958,
    pub __start_: usize,
    pub __size_: usize,
    pub __alloc_: RecyclingZoneAllocator_OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_SnapshotData_afd0 {
    pub __map_: __split_buffer_SnapshotData_ptr_b84f,
    pub __start_: usize,
    pub __size_: usize,
    pub __alloc_: internal_RecyclingZoneAllocator_SnapshotData_d42ce,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_SnapshotData_7069 {
    pub __map_: __split_buffer_SnapshotData_ptr_a8cb,
    pub __start_: usize,
    pub __size_: usize,
    pub __alloc_: internal_RecyclingZoneAllocator_SnapshotData_4ef00,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_SnapshotData_a200 {
    pub __map_: __split_buffer_SnapshotData_ptr_0346,
    pub __start_: usize,
    pub __size_: usize,
    pub __alloc_: internal_RecyclingZoneAllocator_SnapshotData_dcdaa,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_SnapshotData_c65f {
    pub __map_: __split_buffer_SnapshotData_ptr_2f62,
    pub __start_: usize,
    pub __size_: usize,
    pub __alloc_: internal_RecyclingZoneAllocator_SnapshotData_faffd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_SnapshotData_bcc7 {
    pub __map_: __split_buffer_SnapshotData_ptr_f82f,
    pub __start_: usize,
    pub __size_: usize,
    pub __alloc_: internal_RecyclingZoneAllocator_SnapshotData_8f521,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_SnapshotData_50f3 {
    pub __map_: __split_buffer_SnapshotData_ptr_63be,
    pub __start_: usize,
    pub __size_: usize,
    pub __alloc_: internal_RecyclingZoneAllocator_SnapshotData_b67b5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_SnapshotData_881b {
    pub __map_: __split_buffer_SnapshotData_ptr_5413,
    pub __start_: usize,
    pub __size_: usize,
    pub __alloc_: internal_RecyclingZoneAllocator_SnapshotData_de640,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_SnapshotData_46ac {
    pub __map_: __split_buffer_SnapshotData_ptr_b219,
    pub __start_: usize,
    pub __size_: usize,
    pub __alloc_: internal_RecyclingZoneAllocator_SnapshotData_2b7b6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_SnapshotData_e104 {
    pub __map_: __split_buffer_SnapshotData_ptr_0cc3,
    pub __start_: usize,
    pub __size_: usize,
    pub __alloc_: internal_RecyclingZoneAllocator_SnapshotData_2f703,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_SnapshotData_5019 {
    pub __map_: __split_buffer_SnapshotData_ptr_601f,
    pub __start_: usize,
    pub __size_: usize,
    pub __alloc_: internal_RecyclingZoneAllocator_SnapshotData_79755,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_SnapshotData_be82 {
    pub __map_: __split_buffer_SnapshotData_ptr_4044,
    pub __start_: usize,
    pub __size_: usize,
    pub __alloc_: internal_RecyclingZoneAllocator_SnapshotData_c9ef4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_6134 {
    pub __map_: __split_buffer_203a,
    pub __start_: usize,
    pub __size_: usize,
    pub __alloc_: RecyclingZoneAllocator_9251,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_e3a6 {
    pub __map_: __split_buffer_96f6,
    pub __start_: usize,
    pub __size_: usize,
    pub __alloc_: RecyclingZoneAllocator_b8d8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_d88b {
    pub __map_: __split_buffer_fdea,
    pub __start_: usize,
    pub __size_: usize,
    pub __alloc_: RecyclingZoneAllocator_53d5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_180c {
    pub __map_: __split_buffer_e577,
    pub __start_: usize,
    pub __size_: usize,
    pub __alloc_: RecyclingZoneAllocator_ba6a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_b10c {
    pub __map_: __split_buffer_977a,
    pub __start_: usize,
    pub __size_: usize,
    pub __alloc_: RecyclingZoneAllocator_f1a1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_d7d8 {
    pub __map_: __split_buffer_cb75,
    pub __start_: usize,
    pub __size_: usize,
    pub __alloc_: RecyclingZoneAllocator_6d78,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_93ed {
    pub __map_: __split_buffer_bb1b,
    pub __start_: usize,
    pub __size_: usize,
    pub __alloc_: RecyclingZoneAllocator_60cc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_d498 {
    pub __map_: __split_buffer_db35,
    pub __start_: usize,
    pub __size_: usize,
    pub __alloc_: RecyclingZoneAllocator_da3e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_5871 {
    pub __map_: __split_buffer_7f05,
    pub __start_: usize,
    pub __size_: usize,
    pub __alloc_: RecyclingZoneAllocator_b59e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_3aec {
    pub __map_: __split_buffer_5e05,
    pub __start_: usize,
    pub __size_: usize,
    pub __alloc_: RecyclingZoneAllocator_f760,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_536b {
    pub __map_: __split_buffer_6139,
    pub __start_: usize,
    pub __size_: usize,
    pub __alloc_: RecyclingZoneAllocator_61d1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_RegisterInfo_ptr_b783 {
    pub __map_: __split_buffer_26db,
    pub __start_: usize,
    pub __size_: usize,
    pub __alloc_: RecyclingZoneAllocator_RegisterInfo_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_LoopEffects_ptr_a090 {
    pub __map_: __split_buffer_f7d2,
    pub __start_: usize,
    pub __size_: usize,
    pub __alloc_: RecyclingZoneAllocator_LoopEffects_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_bcc4 {
    pub __map_: __split_buffer_52f6,
    pub __start_: usize,
    pub __size_: usize,
    pub __alloc_: RecyclingZoneAllocator_HandlerTableEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_deque_State_8b705 {
    pub __map_: __split_buffer_State_ptr_be46,
    pub __start_: usize,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_CachedScript {
    pub __map_: __split_buffer_CachedScript_ptr_eda2,
    pub __start_: usize,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_pair_Tagged_String__i32___deque_block_range {
    pub __begin_: *mut pair_Tagged_String__i32,
    pub __end_: *mut pair_Tagged_String__i32,
}

impl deque_pair_Tagged_String__i32___deque_block_range {
    #[inline]
    pub unsafe fn new(__b: *mut pair_Tagged_String__i32, __e: *mut pair_Tagged_String__i32) -> Self {
        Self { __begin_: __b, __end_: __e }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_pair_Tagged_String__i32___deque_range {
    pub __pos_: __deque_iterator_d6ff,
    pub __end_: __deque_iterator_d6ff,
}

impl deque_pair_Tagged_String__i32___deque_range {
    #[inline]
    pub unsafe fn new(__pos: __deque_iterator_d6ff, __e: __deque_iterator_d6ff) -> Self {
        Self { __pos_: __pos, __end_: __e }
    }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> Self { *this }

    #[inline]
    pub unsafe fn end(this: *const Self) -> Self { Self::new((*this).__end_, (*this).__end_) }

    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> deque_pair_Tagged_String__i32___deque_block_range {
        if (*this).__pos_.__m_iter_ == (*this).__end_.__m_iter_ {
            return deque_pair_Tagged_String__i32___deque_block_range::new(
                (*this).__pos_.__ptr_,
                (*this).__end_.__ptr_,
            );
        }
        deque_pair_Tagged_String__i32___deque_block_range::new(
            (*this).__pos_.__ptr_,
            (*(*this).__pos_.__m_iter_).add(32),
        )
    }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).__pos_.__m_iter_ == (*this).__end_.__m_iter_ {
            (*this).__pos_ = (*this).__end_;
        } else {
            (*this).__pos_.__m_iter_ = (*this).__pos_.__m_iter_.add(1);
            (*this).__pos_.__ptr_ = *(*this).__pos_.__m_iter_;
        }
        this
    }
}

#[inline]
pub unsafe fn op_eq(
    __lhs: *const deque_pair_Tagged_String__i32___deque_range,
    __rhs: *const deque_pair_Tagged_String__i32___deque_range,
) -> bool {
    op_eq___deque_iterator_d6ff_ref((*__lhs).__pos_, (*__rhs).__pos_)
}

#[inline]
pub unsafe fn op_ne(
    __lhs: *const deque_pair_Tagged_String__i32___deque_range,
    __rhs: *const deque_pair_Tagged_String__i32___deque_range,
) -> bool {
    !op_eq(__lhs, __rhs)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_pair_Tagged_String__i32__ConstructTransaction {
    pub __pos_: *mut pair_Tagged_String__i32,
    pub __end_: *mut pair_Tagged_String__i32,
    pub __begin_: *mut pair_Tagged_String__i32,
    pub __base_: *mut deque_pair_Tagged_String__i32,
}

impl rt::Destroy for deque_pair_Tagged_String__i32__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut deque_pair_Tagged_String__i32__ConstructTransaction) {
        deque_pair_Tagged_String__i32__ConstructTransaction::dtor(this)
    }
}

impl deque_pair_Tagged_String__i32__ConstructTransaction {
    #[inline]
    pub unsafe fn new(
        __db: *mut deque_pair_Tagged_String__i32,
        __r: deque_pair_Tagged_String__i32___deque_block_range,
    ) -> Self {
        Self { __pos_: __r.__begin_, __end_: __r.__end_, __begin_: __r.__begin_, __base_: __db }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        let p_1 = deque_pair_Tagged_String__i32::__size((*this).__base_);
        *p_1 = (*p_1).wrapping_add(rt::ptr_diff((*this).__pos_, (*this).__begin_) as usize);
    }
}

impl __Cr_deque_State_d032c {
    #[inline]
    pub unsafe fn new() -> Self { Self { __map_: __split_buffer_State_ptr_3c27::new(), __start_: 0, __size_: 0 } }
}

impl deque_i32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __map_: __split_buffer_i32_ptr_8d4e::new(), __start_: 0, __size_: 0 } }
}

impl deque_isize {
    #[inline]
    pub unsafe fn new() -> Self { Self { __map_: __split_buffer_isize_ptr_c709::new(), __start_: 0, __size_: 0 } }
}

impl deque___state_i8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __map_: __split_buffer___state_i8_ptr_c319::new(), __start_: 0, __size_: 0 } }
}

impl deque_pair_i32_V8StackTraceId {
    #[inline]
    pub unsafe fn new() -> Self { Self { __map_: __split_buffer_46fe::new(), __start_: 0, __size_: 0 } }
}

impl deque_pair_usize_usize {
    #[inline]
    pub unsafe fn new() -> Self { Self { __map_: __split_buffer_4b9f::new(), __start_: 0, __size_: 0 } }
}

impl deque_pair_Nestability_unique_ptr_Task {
    #[inline]
    pub unsafe fn new() -> Self { Self { __map_: __split_buffer_9d88::new(), __start_: 0, __size_: 0 } }
}

impl deque_pair_fn_void_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __map_: __split_buffer_e6cb::new(), __start_: 0, __size_: 0 } }
}

impl deque_unique_ptr_IdleTask {
    #[inline]
    pub unsafe fn new() -> Self { Self { __map_: __split_buffer_100a::new(), __start_: 0, __size_: 0 } }
}

impl deque_unique_ptr_Task {
    #[inline]
    pub unsafe fn new() -> Self { Self { __map_: __split_buffer_6380::new(), __start_: 0, __size_: 0 } }
}

impl deque_unique_ptr_DelayedEventBase {
    #[inline]
    pub unsafe fn new() -> Self { Self { __map_: __split_buffer_d258::new(), __start_: 0, __size_: 0 } }
}

impl deque_unique_ptr_V8ConsoleMessage {
    #[inline]
    pub unsafe fn new() -> Self { Self { __map_: __split_buffer_e572::new(), __start_: 0, __size_: 0 } }
}

impl deque_vector_DeserializationUnit {
    #[inline]
    pub unsafe fn new() -> Self { Self { __map_: __split_buffer_d53f::new(), __start_: 0, __size_: 0 } }
}

impl deque_Node {
    #[inline]
    pub unsafe fn new() -> Self { Self { __map_: __split_buffer_Node_ptr_b42b::new(), __start_: 0, __size_: 0 } }
}

impl deque_SampleInfo {
    #[inline]
    pub unsafe fn new() -> Self { Self { __map_: __split_buffer_SampleInfo_ptr_bb7d::new(), __start_: 0, __size_: 0 } }
}

impl deque_HeapEntry {
    #[inline]
    pub unsafe fn new() -> Self { Self { __map_: __split_buffer_HeapEntry_ptr_dcd5::new(), __start_: 0, __size_: 0 } }
}

impl deque_HeapGraphEdge {
    #[inline]
    pub unsafe fn new() -> Self { Self { __map_: __split_buffer_49cb::new(), __start_: 0, __size_: 0 } }
}

impl deque_TurbofanCompilationJob_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __map_: __split_buffer_0893::new(), __start_: 0, __size_: 0 } }
}

impl deque_Node_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __map_: __split_buffer_Node_ptr_ptr_ac34::new(), __start_: 0, __size_: 0 } }
}

impl __Cr_deque_State_8b705 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __map_: __split_buffer_State_ptr_be46::new(), __start_: 0, __size_: 0 } }
}

impl deque_CachedScript {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __map_: __split_buffer_CachedScript_ptr_eda2::new(), __start_: 0, __size_: 0 }
    }
}

impl __Cr_deque_State_d032c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_52cc::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_52cc::end(&raw mut (*this).__map_.base);
        while i != e {
            __Cr_allocator_traits_allocator_State_19e6e::deallocate(Self::__alloc(this), *i, 32);
            i = i.add(1);
        }
        __split_buffer_State_ptr_3c27::dtor(&raw mut (*this).__map_);
    }
}

impl deque_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_b97a::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_b97a::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_allocator_i32::deallocate(Self::__alloc(this), *i, 128);
            i = i.add(1);
        }
        __split_buffer_i32_ptr_8d4e::dtor(&raw mut (*this).__map_);
    }
}

impl deque_i32_RecyclingZoneAllocator_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_aa93::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_aa93::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_RecyclingZoneAllocator_i32::deallocate(Self::__alloc(this), *i, 128);
            i = i.add(1);
        }
        __split_buffer_i32_ptr_1938::dtor(&raw mut (*this).__map_);
    }
}

impl deque_isize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_e707::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_e707::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_allocator_isize::deallocate(Self::__alloc(this), *i, 64);
            i = i.add(1);
        }
        __split_buffer_isize_ptr_c709::dtor(&raw mut (*this).__map_);
    }
}

impl deque___state_i8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_87d5::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_87d5::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_allocator___state_i8::deallocate(Self::__alloc(this), *i, 5);
            i = i.add(1);
        }
        __split_buffer___state_i8_ptr_c319::dtor(&raw mut (*this).__map_);
    }
}

impl deque_56e4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_777b::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_777b::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_6213::deallocate(Self::__alloc(this), *i, 32);
            i = i.add(1);
        }
        __split_buffer_fc4a::dtor(&raw mut (*this).__map_);
    }
}

impl deque_pair_i32_V8StackTraceId {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_d864::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_d864::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_4206::deallocate(Self::__alloc(this), *i, 12);
            i = i.add(1);
        }
        __split_buffer_46fe::dtor(&raw mut (*this).__map_);
    }
}

impl deque_pair_usize_usize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_92ad::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_92ad::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_allocator_pair_usize_usize::deallocate(Self::__alloc(this), *i, 32);
            i = i.add(1);
        }
        __split_buffer_4b9f::dtor(&raw mut (*this).__map_);
    }
}

impl deque_pair_Tagged_String__i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_35c8::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_35c8::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_3d40::deallocate(Self::__alloc(this), *i, 32);
            i = i.add(1);
        }
        __split_buffer_4b14::dtor(&raw mut (*this).__map_);
    }
}

impl deque_pair_Nestability_unique_ptr_Task {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_7054::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_7054::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_ca48::deallocate(Self::__alloc(this), *i, 32);
            i = i.add(1);
        }
        __split_buffer_9d88::dtor(&raw mut (*this).__map_);
    }
}

impl deque_pair_fn_void_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_ec4b::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_ec4b::end(&raw mut (*this).__map_.base);
        while i != e {
            __Cr_allocator_traits_allocator_pair_fn_void_ptr_59f4f::deallocate(Self::__alloc(this), *i, 32);
            i = i.add(1);
        }
        __split_buffer_e6cb::dtor(&raw mut (*this).__map_);
    }
}

impl deque_unique_ptr_IdleTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_9a46::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_9a46::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_allocator_unique_ptr_IdleTask::deallocate(Self::__alloc(this), *i, 64);
            i = i.add(1);
        }
        __split_buffer_100a::dtor(&raw mut (*this).__map_);
    }
}

impl deque_unique_ptr_Task {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_650e::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_650e::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_allocator_unique_ptr_Task::deallocate(Self::__alloc(this), *i, 64);
            i = i.add(1);
        }
        __split_buffer_6380::dtor(&raw mut (*this).__map_);
    }
}

impl deque_0f0e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_2eb2::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_2eb2::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_c11d::deallocate(Self::__alloc(this), *i, 64);
            i = i.add(1);
        }
        __split_buffer_1a8e::dtor(&raw mut (*this).__map_);
    }
}

impl deque_unique_ptr_DelayedEventBase {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_c799::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_c799::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_2b48::deallocate(Self::__alloc(this), *i, 64);
            i = i.add(1);
        }
        __split_buffer_d258::dtor(&raw mut (*this).__map_);
    }
}

impl deque_unique_ptr_V8ConsoleMessage {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_30a0::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_30a0::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_319e::deallocate(Self::__alloc(this), *i, 64);
            i = i.add(1);
        }
        __split_buffer_e572::dtor(&raw mut (*this).__map_);
    }
}

impl deque_vector_DeserializationUnit {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_7c18::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_7c18::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_a53d::deallocate(Self::__alloc(this), *i, 21);
            i = i.add(1);
        }
        __split_buffer_d53f::dtor(&raw mut (*this).__map_);
    }
}

impl deque_usize_2cf9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_6df9::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_6df9::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_RecyclingZoneAllocator_usize::deallocate(Self::__alloc(this), *i, 64);
            i = i.add(1);
        }
        __split_buffer_usize_ptr_67df::dtor(&raw mut (*this).__map_);
    }
}

impl deque_Node {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_f0b3::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_f0b3::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_allocator_Node::deallocate(Self::__alloc(this), *i, 5);
            i = i.add(1);
        }
        __split_buffer_Node_ptr_b42b::dtor(&raw mut (*this).__map_);
    }
}

impl deque_SampleInfo {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_22b6::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_22b6::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_allocator_SampleInfo::deallocate(Self::__alloc(this), *i, 9);
            i = i.add(1);
        }
        __split_buffer_SampleInfo_ptr_bb7d::dtor(&raw mut (*this).__map_);
    }
}

impl deque_d2bf {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_555e::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_555e::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_414e::deallocate(Self::__alloc(this), *i, 32);
            i = i.add(1);
        }
        __split_buffer_8363::dtor(&raw mut (*this).__map_);
    }
}

impl deque_bdaa {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_1eb4::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_1eb4::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_b058::deallocate(Self::__alloc(this), *i, 64);
            i = i.add(1);
        }
        __split_buffer_9c99::dtor(&raw mut (*this).__map_);
    }
}

impl deque_49b7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_bc2d::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_bc2d::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_5091::deallocate(Self::__alloc(this), *i, 64);
            i = i.add(1);
        }
        __split_buffer_7559::dtor(&raw mut (*this).__map_);
    }
}

impl deque_HeapEntry {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_8038::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_8038::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_allocator_HeapEntry::deallocate(Self::__alloc(this), *i, 12);
            i = i.add(1);
        }
        __split_buffer_HeapEntry_ptr_dcd5::dtor(&raw mut (*this).__map_);
    }
}

impl deque_HeapGraphEdge {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_24ef::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_24ef::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_allocator_HeapGraphEdge::deallocate(Self::__alloc(this), *i, 21);
            i = i.add(1);
        }
        __split_buffer_49cb::dtor(&raw mut (*this).__map_);
    }
}

impl deque_CompressedEntry_0ded {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_8327::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_8327::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_6095::deallocate(Self::__alloc(this), *i, 16);
            i = i.add(1);
        }
        __split_buffer_219a::dtor(&raw mut (*this).__map_);
    }
}

impl deque_TurbofanCompilationJob_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_b1ab::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_b1ab::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_cd8a::deallocate(Self::__alloc(this), *i, 64);
            i = i.add(1);
        }
        __split_buffer_0893::dtor(&raw mut (*this).__map_);
    }
}

impl deque_BasicBlock_ptr_10e1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_1c3d::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_1c3d::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_4621::deallocate(Self::__alloc(this), *i, 64);
            i = i.add(1);
        }
        __split_buffer_47f9::dtor(&raw mut (*this).__map_);
    }
}

impl deque_LoopStackEntry_c079 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_4467::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_4467::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_55c9::deallocate(Self::__alloc(this), *i, 64);
            i = i.add(1);
        }
        __split_buffer_3d08::dtor(&raw mut (*this).__map_);
    }
}

impl deque_ExceptionHandler_bb29 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_9dce::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_9dce::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_8ab7::deallocate(Self::__alloc(this), *i, 32);
            i = i.add(1);
        }
        __split_buffer_e853::dtor(&raw mut (*this).__map_);
    }
}

impl deque_IteratorsStates_9124 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_b9f3::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_b9f3::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_3414::deallocate(Self::__alloc(this), *i, 12);
            i = i.add(1);
        }
        __split_buffer_e74c::dtor(&raw mut (*this).__map_);
    }
}

impl deque_DFSStackEntry_fc16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_f99e::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_f99e::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_9b75::deallocate(Self::__alloc(this), *i, 9);
            i = i.add(1);
        }
        __split_buffer_64ef::dtor(&raw mut (*this).__map_);
    }
}

impl deque_aad3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_b7a4::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_b7a4::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_be11::deallocate(Self::__alloc(this), *i, 64);
            i = i.add(1);
        }
        __split_buffer_60c3::dtor(&raw mut (*this).__map_);
    }
}

impl deque_NodeState_1aea {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_be9e::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_be9e::end(&raw mut (*this).__map_.base);
        while i != e {
            __Cr_allocator_traits_RecyclingZoneAllocator_NodeState_2385f::deallocate(Self::__alloc(this), *i, 32);
            i = i.add(1);
        }
        __split_buffer_NodeState_ptr_5ec3::dtor(&raw mut (*this).__map_);
    }
}

impl deque_NodeState_4cfa {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_a571::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_a571::end(&raw mut (*this).__map_.base);
        while i != e {
            __Cr_allocator_traits_RecyclingZoneAllocator_NodeState_4c83d::deallocate(Self::__alloc(this), *i, 32);
            i = i.add(1);
        }
        __split_buffer_NodeState_ptr_145e::dtor(&raw mut (*this).__map_);
    }
}

impl deque_Node_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_a3f4::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_a3f4::end(&raw mut (*this).__map_.base);
        while i != e {
            __Cr_allocator_traits_allocator_Node_ptr_8c314::deallocate(Self::__alloc(this), *i, 64);
            i = i.add(1);
        }
        __split_buffer_Node_ptr_ptr_ac34::dtor(&raw mut (*this).__map_);
    }
}

impl deque_Node_ptr_4d47 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_1e5d::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_1e5d::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_RecyclingZoneAllocator_Node_ptr::deallocate(Self::__alloc(this), *i, 64);
            i = i.add(1);
        }
        __split_buffer_Node_ptr_ptr_0258::dtor(&raw mut (*this).__map_);
    }
}

impl deque_NodeState_f858 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_f220::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_f220::end(&raw mut (*this).__map_.base);
        while i != e {
            __Cr_allocator_traits_RecyclingZoneAllocator_NodeState_2764a::deallocate(Self::__alloc(this), *i, 32);
            i = i.add(1);
        }
        __split_buffer_NodeState_ptr_ddc8::dtor(&raw mut (*this).__map_);
    }
}

impl deque_RpoNumber_4d12 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_e51c::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_e51c::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_RecyclingZoneAllocator_RpoNumber::deallocate(Self::__alloc(this), *i, 128);
            i = i.add(1);
        }
        __split_buffer_RpoNumber_ptr_736d::dtor(&raw mut (*this).__map_);
    }
}

impl deque_OpIndex_0940 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_3f8c::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_3f8c::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_RecyclingZoneAllocator_OpIndex::deallocate(Self::__alloc(this), *i, 128);
            i = i.add(1);
        }
        __split_buffer_OpIndex_ptr_6958::dtor(&raw mut (*this).__map_);
    }
}

impl deque_SnapshotData_afd0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_eed4::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_eed4::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_9439::deallocate(Self::__alloc(this), *i, 16);
            i = i.add(1);
        }
        __split_buffer_SnapshotData_ptr_b84f::dtor(&raw mut (*this).__map_);
    }
}

impl deque_SnapshotData_7069 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_0e2c::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_0e2c::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_1ac4::deallocate(Self::__alloc(this), *i, 16);
            i = i.add(1);
        }
        __split_buffer_SnapshotData_ptr_a8cb::dtor(&raw mut (*this).__map_);
    }
}

impl deque_SnapshotData_a200 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_04ae::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_04ae::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_077e::deallocate(Self::__alloc(this), *i, 16);
            i = i.add(1);
        }
        __split_buffer_SnapshotData_ptr_0346::dtor(&raw mut (*this).__map_);
    }
}

impl deque_SnapshotData_c65f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_456d::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_456d::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_0d5d::deallocate(Self::__alloc(this), *i, 16);
            i = i.add(1);
        }
        __split_buffer_SnapshotData_ptr_2f62::dtor(&raw mut (*this).__map_);
    }
}

impl deque_SnapshotData_bcc7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_bc73::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_bc73::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_7f3a::deallocate(Self::__alloc(this), *i, 16);
            i = i.add(1);
        }
        __split_buffer_SnapshotData_ptr_f82f::dtor(&raw mut (*this).__map_);
    }
}

impl deque_SnapshotData_50f3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_e2ba::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_e2ba::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_02da::deallocate(Self::__alloc(this), *i, 16);
            i = i.add(1);
        }
        __split_buffer_SnapshotData_ptr_63be::dtor(&raw mut (*this).__map_);
    }
}

impl deque_SnapshotData_881b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_51dd::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_51dd::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_47f2::deallocate(Self::__alloc(this), *i, 16);
            i = i.add(1);
        }
        __split_buffer_SnapshotData_ptr_5413::dtor(&raw mut (*this).__map_);
    }
}

impl deque_SnapshotData_46ac {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_f4aa::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_f4aa::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_9367::deallocate(Self::__alloc(this), *i, 16);
            i = i.add(1);
        }
        __split_buffer_SnapshotData_ptr_b219::dtor(&raw mut (*this).__map_);
    }
}

impl deque_SnapshotData_e104 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_7f18::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_7f18::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_1574::deallocate(Self::__alloc(this), *i, 16);
            i = i.add(1);
        }
        __split_buffer_SnapshotData_ptr_0cc3::dtor(&raw mut (*this).__map_);
    }
}

impl deque_SnapshotData_5019 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_84dc::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_84dc::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_8bd2::deallocate(Self::__alloc(this), *i, 16);
            i = i.add(1);
        }
        __split_buffer_SnapshotData_ptr_601f::dtor(&raw mut (*this).__map_);
    }
}

impl deque_SnapshotData_be82 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_71f5::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_71f5::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_dbb2::deallocate(Self::__alloc(this), *i, 16);
            i = i.add(1);
        }
        __split_buffer_SnapshotData_ptr_4044::dtor(&raw mut (*this).__map_);
    }
}

impl deque_6134 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_79f4::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_79f4::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_c927::deallocate(Self::__alloc(this), *i, 42);
            i = i.add(1);
        }
        __split_buffer_203a::dtor(&raw mut (*this).__map_);
    }
}

impl deque_e3a6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_53a3::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_53a3::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_927a::deallocate(Self::__alloc(this), *i, 32);
            i = i.add(1);
        }
        __split_buffer_96f6::dtor(&raw mut (*this).__map_);
    }
}

impl deque_d88b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_2171::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_2171::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_8d80::deallocate(Self::__alloc(this), *i, 21);
            i = i.add(1);
        }
        __split_buffer_fdea::dtor(&raw mut (*this).__map_);
    }
}

impl deque_180c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_5280::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_5280::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_68e2::deallocate(Self::__alloc(this), *i, 8);
            i = i.add(1);
        }
        __split_buffer_e577::dtor(&raw mut (*this).__map_);
    }
}

impl deque_b10c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_e726::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_e726::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_6da9::deallocate(Self::__alloc(this), *i, 16);
            i = i.add(1);
        }
        __split_buffer_977a::dtor(&raw mut (*this).__map_);
    }
}

impl deque_d7d8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_4230::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_4230::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_4546::deallocate(Self::__alloc(this), *i, 8);
            i = i.add(1);
        }
        __split_buffer_cb75::dtor(&raw mut (*this).__map_);
    }
}

impl deque_93ed {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_1787::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_1787::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_faa3::deallocate(Self::__alloc(this), *i, 12);
            i = i.add(1);
        }
        __split_buffer_bb1b::dtor(&raw mut (*this).__map_);
    }
}

impl deque_d498 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_c9cb::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_c9cb::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_8e71::deallocate(Self::__alloc(this), *i, 16);
            i = i.add(1);
        }
        __split_buffer_db35::dtor(&raw mut (*this).__map_);
    }
}

impl deque_5871 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_1f4d::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_1f4d::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_757a::deallocate(Self::__alloc(this), *i, 32);
            i = i.add(1);
        }
        __split_buffer_7f05::dtor(&raw mut (*this).__map_);
    }
}

impl deque_3aec {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_583a::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_583a::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_70e7::deallocate(Self::__alloc(this), *i, 16);
            i = i.add(1);
        }
        __split_buffer_5e05::dtor(&raw mut (*this).__map_);
    }
}

impl deque_536b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_fddd::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_fddd::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_26cc::deallocate(Self::__alloc(this), *i, 42);
            i = i.add(1);
        }
        __split_buffer_6139::dtor(&raw mut (*this).__map_);
    }
}

impl deque_RegisterInfo_ptr_b783 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_6f84::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_6f84::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_8f02::deallocate(Self::__alloc(this), *i, 64);
            i = i.add(1);
        }
        __split_buffer_26db::dtor(&raw mut (*this).__map_);
    }
}

impl deque_LoopEffects_ptr_a090 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_37d5::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_37d5::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_61fb::deallocate(Self::__alloc(this), *i, 64);
            i = i.add(1);
        }
        __split_buffer_f7d2::dtor(&raw mut (*this).__map_);
    }
}

impl deque_bcc4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_5110::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_5110::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_dd0b::deallocate(Self::__alloc(this), *i, 64);
            i = i.add(1);
        }
        __split_buffer_52f6::dtor(&raw mut (*this).__map_);
    }
}

impl __Cr_deque_State_8b705 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_b04e::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_b04e::end(&raw mut (*this).__map_.base);
        while i != e {
            __Cr_allocator_traits_allocator_State_59a1e::deallocate(Self::__alloc(this), *i, 64);
            i = i.add(1);
        }
        __split_buffer_State_ptr_be46::dtor(&raw mut (*this).__map_);
    }
}

impl deque_CachedScript {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_a1e6::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_a1e6::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_allocator_CachedScript::deallocate(Self::__alloc(this), *i, 5);
            i = i.add(1);
        }
        __split_buffer_CachedScript_ptr_eda2::dtor(&raw mut (*this).__map_);
    }
}

impl deque_i32_RecyclingZoneAllocator_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: RecyclingZoneAllocator_i32) {
        (*this).__map_ = __split_buffer_i32_ptr_1938::new_RecyclingZoneAllocator_i32_ptr_ref(
            RecyclingZoneAllocator_i32_ptr::new_i32(__a),
        );
        (*this).__start_ = 0;
        (*this).__size_ = 0;
        (*this).__alloc_ = __a;
    }
}

impl deque_56e4 {
    #[inline]
    pub unsafe fn ctor_RecyclingZoneAllocator_120f_ref(this: *mut Self, __a: RecyclingZoneAllocator_120f) {
        (*this).__map_ =
            __split_buffer_fc4a::new_RecyclingZoneAllocator_9cb8_ref(RecyclingZoneAllocator_9cb8::new_4433(__a));
        (*this).__start_ = 0;
        (*this).__size_ = 0;
        (*this).__alloc_ = __a;
    }
}

impl deque_usize_2cf9 {
    #[inline]
    pub unsafe fn ctor_RecyclingZoneAllocator_usize_ref(this: *mut Self, __a: RecyclingZoneAllocator_usize) {
        (*this).__map_ = __split_buffer_usize_ptr_67df::new_RecyclingZoneAllocator_usize_ptr_ref(
            RecyclingZoneAllocator_usize_ptr::new_usize(__a),
        );
        (*this).__start_ = 0;
        (*this).__size_ = 0;
        (*this).__alloc_ = __a;
    }
}

impl deque_d2bf {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: RecyclingZoneAllocator_DeoptimizationLiteral) {
        (*this).__map_ =
            __split_buffer_8363::new(RecyclingZoneAllocator_DeoptimizationLiteral_ptr::new_DeoptimizationLiteral(__a));
        (*this).__start_ = 0;
        (*this).__size_ = 0;
        (*this).__alloc_ = __a;
    }
}

impl deque_bdaa {
    #[inline]
    pub unsafe fn ctor_RecyclingZoneAllocator_0574_ref(this: *mut Self, __a: RecyclingZoneAllocator_0574) {
        (*this).__map_ =
            __split_buffer_9c99::new_RecyclingZoneAllocator_fb77_ref(RecyclingZoneAllocator_fb77::new_b336(__a));
        (*this).__start_ = 0;
        (*this).__size_ = 0;
        (*this).__alloc_ = __a;
    }
}

impl deque_49b7 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: RecyclingZoneAllocator_Handle_TrustedObject) {
        (*this).__map_ =
            __split_buffer_7559::new(RecyclingZoneAllocator_Handle_TrustedObject_ptr::new_Handle_TrustedObject(__a));
        (*this).__start_ = 0;
        (*this).__size_ = 0;
        (*this).__alloc_ = __a;
    }
}

impl deque_CompressedEntry_0ded {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: RecyclingZoneAllocator_CompressedEntry) {
        (*this).__map_ = __split_buffer_219a::new(RecyclingZoneAllocator_CompressedEntry_ptr::new_CompressedEntry(__a));
        (*this).__start_ = 0;
        (*this).__size_ = 0;
        (*this).__alloc_ = __a;
    }
}

impl deque_BasicBlock_ptr_10e1 {
    #[inline]
    pub unsafe fn ctor_RecyclingZoneAllocator_BasicBlock_ptr_ref(
        this: *mut Self,
        __a: RecyclingZoneAllocator_BasicBlock_ptr,
    ) {
        (*this).__map_ = __split_buffer_47f9::new_RecyclingZoneAllocator_BasicBlock_ptr_ptr_ref(
            RecyclingZoneAllocator_BasicBlock_ptr_ptr::new_BasicBlock_ptr(__a),
        );
        (*this).__start_ = 0;
        (*this).__size_ = 0;
        (*this).__alloc_ = __a;
    }
}

impl deque_LoopStackEntry_c079 {
    #[inline]
    pub unsafe fn ctor_RecyclingZoneAllocator_LoopStackEntry_ref(
        this: *mut Self,
        __a: RecyclingZoneAllocator_LoopStackEntry,
    ) {
        (*this).__map_ = __split_buffer_3d08::new_RecyclingZoneAllocator_LoopStackEntry_ptr_ref(
            RecyclingZoneAllocator_LoopStackEntry_ptr::new_LoopStackEntry(__a),
        );
        (*this).__start_ = 0;
        (*this).__size_ = 0;
        (*this).__alloc_ = __a;
    }
}

impl deque_ExceptionHandler_bb29 {
    #[inline]
    pub unsafe fn ctor_RecyclingZoneAllocator_ExceptionHandler_ref(
        this: *mut Self,
        __a: RecyclingZoneAllocator_ExceptionHandler,
    ) {
        (*this).__map_ = __split_buffer_e853::new_RecyclingZoneAllocator_ExceptionHandler_ptr_ref(
            RecyclingZoneAllocator_ExceptionHandler_ptr::new_ExceptionHandler(__a),
        );
        (*this).__start_ = 0;
        (*this).__size_ = 0;
        (*this).__alloc_ = __a;
    }
}

impl deque_IteratorsStates_9124 {
    #[inline]
    pub unsafe fn ctor_RecyclingZoneAllocator_IteratorsStates_ref(
        this: *mut Self,
        __a: RecyclingZoneAllocator_IteratorsStates,
    ) {
        (*this).__map_ = __split_buffer_e74c::new_RecyclingZoneAllocator_IteratorsStates_ptr_ref(
            RecyclingZoneAllocator_IteratorsStates_ptr::new_IteratorsStates(__a),
        );
        (*this).__start_ = 0;
        (*this).__size_ = 0;
        (*this).__alloc_ = __a;
    }
}

impl deque_DFSStackEntry_fc16 {
    #[inline]
    pub unsafe fn ctor_RecyclingZoneAllocator_DFSStackEntry_ref(
        this: *mut Self,
        __a: RecyclingZoneAllocator_DFSStackEntry,
    ) {
        (*this).__map_ = __split_buffer_64ef::new_RecyclingZoneAllocator_DFSStackEntry_ptr_ref(
            RecyclingZoneAllocator_DFSStackEntry_ptr::new_DFSStackEntry(__a),
        );
        (*this).__start_ = 0;
        (*this).__size_ = 0;
        (*this).__alloc_ = __a;
    }
}

impl deque_aad3 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: RecyclingZoneAllocator_DeoptimizationExit_ptr) {
        (*this).__map_ = __split_buffer_60c3::new(
            RecyclingZoneAllocator_DeoptimizationExit_ptr_ptr::new_DeoptimizationExit_ptr(__a),
        );
        (*this).__start_ = 0;
        (*this).__size_ = 0;
        (*this).__alloc_ = __a;
    }
}

impl deque_NodeState_1aea {
    #[inline]
    pub unsafe fn ctor_RecyclingZoneAllocator_NodeState_ref(
        this: *mut Self,
        __a: internal_RecyclingZoneAllocator_NodeState_4261c,
    ) {
        (*this).__map_ = __split_buffer_NodeState_ptr_5ec3::new_RecyclingZoneAllocator_NodeState_ptr_ref(
            internal_RecyclingZoneAllocator_NodeState_ptr_91ae7::new_NodeState(__a),
        );
        (*this).__start_ = 0;
        (*this).__size_ = 0;
        (*this).__alloc_ = __a;
    }
}

impl deque_NodeState_4cfa {
    #[inline]
    pub unsafe fn ctor_RecyclingZoneAllocator_NodeState_ref(
        this: *mut Self,
        __a: internal_RecyclingZoneAllocator_NodeState_bd13e,
    ) {
        (*this).__map_ = __split_buffer_NodeState_ptr_145e::new_RecyclingZoneAllocator_NodeState_ptr_ref(
            internal_RecyclingZoneAllocator_NodeState_ptr_8d5ac::new_NodeState(__a),
        );
        (*this).__start_ = 0;
        (*this).__size_ = 0;
        (*this).__alloc_ = __a;
    }
}

impl deque_Node_ptr_4d47 {
    #[inline]
    pub unsafe fn ctor_RecyclingZoneAllocator_Node_ptr_ref(this: *mut Self, __a: RecyclingZoneAllocator_Node_ptr) {
        (*this).__map_ = __split_buffer_Node_ptr_ptr_0258::new_RecyclingZoneAllocator_Node_ptr_ptr_ref(
            RecyclingZoneAllocator_Node_ptr_ptr::new_Node_ptr(__a),
        );
        (*this).__start_ = 0;
        (*this).__size_ = 0;
        (*this).__alloc_ = __a;
    }
}

impl deque_NodeState_f858 {
    #[inline]
    pub unsafe fn ctor_RecyclingZoneAllocator_NodeState_ref(
        this: *mut Self,
        __a: internal_RecyclingZoneAllocator_NodeState_9628a,
    ) {
        (*this).__map_ = __split_buffer_NodeState_ptr_ddc8::new_RecyclingZoneAllocator_NodeState_ptr_ref(
            internal_RecyclingZoneAllocator_NodeState_ptr_55bd5::new_NodeState(__a),
        );
        (*this).__start_ = 0;
        (*this).__size_ = 0;
        (*this).__alloc_ = __a;
    }
}

impl deque_RpoNumber_4d12 {
    #[inline]
    pub unsafe fn ctor_RecyclingZoneAllocator_RpoNumber_ref(this: *mut Self, __a: RecyclingZoneAllocator_RpoNumber) {
        (*this).__map_ = __split_buffer_RpoNumber_ptr_736d::new_RecyclingZoneAllocator_RpoNumber_ptr_ref(
            RecyclingZoneAllocator_RpoNumber_ptr::new_RpoNumber(__a),
        );
        (*this).__start_ = 0;
        (*this).__size_ = 0;
        (*this).__alloc_ = __a;
    }
}

impl deque_OpIndex_0940 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: RecyclingZoneAllocator_OpIndex) {
        (*this).__map_ = __split_buffer_OpIndex_ptr_6958::new(RecyclingZoneAllocator_OpIndex_ptr::new_OpIndex(__a));
        (*this).__start_ = 0;
        (*this).__size_ = 0;
        (*this).__alloc_ = __a;
    }
}

impl deque_SnapshotData_afd0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: internal_RecyclingZoneAllocator_SnapshotData_d42ce) {
        (*this).__map_ = __split_buffer_SnapshotData_ptr_b84f::new(
            internal_RecyclingZoneAllocator_SnapshotData_ptr_0ad03::new_SnapshotData(__a),
        );
        (*this).__start_ = 0;
        (*this).__size_ = 0;
        (*this).__alloc_ = __a;
    }
}

impl deque_SnapshotData_7069 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: internal_RecyclingZoneAllocator_SnapshotData_4ef00) {
        (*this).__map_ = __split_buffer_SnapshotData_ptr_a8cb::new(
            internal_RecyclingZoneAllocator_SnapshotData_ptr_94731::new_SnapshotData(__a),
        );
        (*this).__start_ = 0;
        (*this).__size_ = 0;
        (*this).__alloc_ = __a;
    }
}

impl deque_SnapshotData_a200 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: internal_RecyclingZoneAllocator_SnapshotData_dcdaa) {
        (*this).__map_ = __split_buffer_SnapshotData_ptr_0346::new(
            internal_RecyclingZoneAllocator_SnapshotData_ptr_35bbb::new_SnapshotData(__a),
        );
        (*this).__start_ = 0;
        (*this).__size_ = 0;
        (*this).__alloc_ = __a;
    }
}

impl deque_SnapshotData_c65f {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: internal_RecyclingZoneAllocator_SnapshotData_faffd) {
        (*this).__map_ = __split_buffer_SnapshotData_ptr_2f62::new(
            internal_RecyclingZoneAllocator_SnapshotData_ptr_24568::new_SnapshotData(__a),
        );
        (*this).__start_ = 0;
        (*this).__size_ = 0;
        (*this).__alloc_ = __a;
    }
}

impl deque_SnapshotData_bcc7 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: internal_RecyclingZoneAllocator_SnapshotData_8f521) {
        (*this).__map_ = __split_buffer_SnapshotData_ptr_f82f::new(
            internal_RecyclingZoneAllocator_SnapshotData_ptr_2f5c0::new_SnapshotData(__a),
        );
        (*this).__start_ = 0;
        (*this).__size_ = 0;
        (*this).__alloc_ = __a;
    }
}

impl deque_SnapshotData_50f3 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: internal_RecyclingZoneAllocator_SnapshotData_b67b5) {
        (*this).__map_ = __split_buffer_SnapshotData_ptr_63be::new(
            internal_RecyclingZoneAllocator_SnapshotData_ptr_6a9c1::new_SnapshotData(__a),
        );
        (*this).__start_ = 0;
        (*this).__size_ = 0;
        (*this).__alloc_ = __a;
    }
}

impl deque_SnapshotData_881b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: internal_RecyclingZoneAllocator_SnapshotData_de640) {
        (*this).__map_ = __split_buffer_SnapshotData_ptr_5413::new(
            internal_RecyclingZoneAllocator_SnapshotData_ptr_9183e::new_SnapshotData(__a),
        );
        (*this).__start_ = 0;
        (*this).__size_ = 0;
        (*this).__alloc_ = __a;
    }
}

impl deque_SnapshotData_46ac {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: internal_RecyclingZoneAllocator_SnapshotData_2b7b6) {
        (*this).__map_ = __split_buffer_SnapshotData_ptr_b219::new(
            internal_RecyclingZoneAllocator_SnapshotData_ptr_d7830::new_SnapshotData(__a),
        );
        (*this).__start_ = 0;
        (*this).__size_ = 0;
        (*this).__alloc_ = __a;
    }
}

impl deque_SnapshotData_e104 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: internal_RecyclingZoneAllocator_SnapshotData_2f703) {
        (*this).__map_ = __split_buffer_SnapshotData_ptr_0cc3::new(
            internal_RecyclingZoneAllocator_SnapshotData_ptr_83678::new_SnapshotData(__a),
        );
        (*this).__start_ = 0;
        (*this).__size_ = 0;
        (*this).__alloc_ = __a;
    }
}

impl deque_SnapshotData_5019 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: internal_RecyclingZoneAllocator_SnapshotData_79755) {
        (*this).__map_ = __split_buffer_SnapshotData_ptr_601f::new(
            internal_RecyclingZoneAllocator_SnapshotData_ptr_26d2d::new_SnapshotData(__a),
        );
        (*this).__start_ = 0;
        (*this).__size_ = 0;
        (*this).__alloc_ = __a;
    }
}

impl deque_SnapshotData_be82 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: internal_RecyclingZoneAllocator_SnapshotData_c9ef4) {
        (*this).__map_ = __split_buffer_SnapshotData_ptr_4044::new(
            internal_RecyclingZoneAllocator_SnapshotData_ptr_1a5d7::new_SnapshotData(__a),
        );
        (*this).__start_ = 0;
        (*this).__size_ = 0;
        (*this).__alloc_ = __a;
    }
}

impl deque_6134 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: RecyclingZoneAllocator_9251) {
        (*this).__map_ = __split_buffer_203a::new(RecyclingZoneAllocator_27d4::new_5b03(__a));
        (*this).__start_ = 0;
        (*this).__size_ = 0;
        (*this).__alloc_ = __a;
    }
}

impl deque_e3a6 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: RecyclingZoneAllocator_b8d8) {
        (*this).__map_ = __split_buffer_96f6::new(RecyclingZoneAllocator_b397::new_9b0e(__a));
        (*this).__start_ = 0;
        (*this).__size_ = 0;
        (*this).__alloc_ = __a;
    }
}

impl deque_d88b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: RecyclingZoneAllocator_53d5) {
        (*this).__map_ = __split_buffer_fdea::new(RecyclingZoneAllocator_50d9::new_e295(__a));
        (*this).__start_ = 0;
        (*this).__size_ = 0;
        (*this).__alloc_ = __a;
    }
}

impl deque_180c {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: RecyclingZoneAllocator_ba6a) {
        (*this).__map_ = __split_buffer_e577::new(RecyclingZoneAllocator_7aae::new_82a5(__a));
        (*this).__start_ = 0;
        (*this).__size_ = 0;
        (*this).__alloc_ = __a;
    }
}

impl deque_b10c {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: RecyclingZoneAllocator_f1a1) {
        (*this).__map_ = __split_buffer_977a::new(RecyclingZoneAllocator_e18e::new_a44a(__a));
        (*this).__start_ = 0;
        (*this).__size_ = 0;
        (*this).__alloc_ = __a;
    }
}

impl deque_d7d8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: RecyclingZoneAllocator_6d78) {
        (*this).__map_ = __split_buffer_cb75::new(RecyclingZoneAllocator_c265::new_42a2(__a));
        (*this).__start_ = 0;
        (*this).__size_ = 0;
        (*this).__alloc_ = __a;
    }
}

impl deque_93ed {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: RecyclingZoneAllocator_60cc) {
        (*this).__map_ = __split_buffer_bb1b::new(RecyclingZoneAllocator_5840::new_a4e7(__a));
        (*this).__start_ = 0;
        (*this).__size_ = 0;
        (*this).__alloc_ = __a;
    }
}

impl deque_d498 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: RecyclingZoneAllocator_da3e) {
        (*this).__map_ = __split_buffer_db35::new(RecyclingZoneAllocator_2561::new_47bd(__a));
        (*this).__start_ = 0;
        (*this).__size_ = 0;
        (*this).__alloc_ = __a;
    }
}

impl deque_5871 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: RecyclingZoneAllocator_b59e) {
        (*this).__map_ = __split_buffer_7f05::new(RecyclingZoneAllocator_be82::new_60c0(__a));
        (*this).__start_ = 0;
        (*this).__size_ = 0;
        (*this).__alloc_ = __a;
    }
}

impl deque_3aec {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: RecyclingZoneAllocator_f760) {
        (*this).__map_ = __split_buffer_5e05::new(RecyclingZoneAllocator_016b::new_a814(__a));
        (*this).__start_ = 0;
        (*this).__size_ = 0;
        (*this).__alloc_ = __a;
    }
}

impl deque_536b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: RecyclingZoneAllocator_61d1) {
        (*this).__map_ = __split_buffer_6139::new(RecyclingZoneAllocator_64b1::new_b785(__a));
        (*this).__start_ = 0;
        (*this).__size_ = 0;
        (*this).__alloc_ = __a;
    }
}

impl deque_RegisterInfo_ptr_b783 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: RecyclingZoneAllocator_RegisterInfo_ptr) {
        (*this).__map_ =
            __split_buffer_26db::new(RecyclingZoneAllocator_RegisterInfo_ptr_ptr::new_RegisterInfo_ptr(__a));
        (*this).__start_ = 0;
        (*this).__size_ = 0;
        (*this).__alloc_ = __a;
    }
}

impl deque_LoopEffects_ptr_a090 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: RecyclingZoneAllocator_LoopEffects_ptr) {
        (*this).__map_ = __split_buffer_f7d2::new(RecyclingZoneAllocator_LoopEffects_ptr_ptr::new_LoopEffects_ptr(__a));
        (*this).__start_ = 0;
        (*this).__size_ = 0;
        (*this).__alloc_ = __a;
    }
}

impl deque_bcc4 {
    #[inline]
    pub unsafe fn ctor_RecyclingZoneAllocator_HandlerTableEntry_ref(
        this: *mut Self,
        __a: RecyclingZoneAllocator_HandlerTableEntry,
    ) {
        (*this).__map_ = __split_buffer_52f6::new_RecyclingZoneAllocator_HandlerTableEntry_ptr_ref(
            RecyclingZoneAllocator_HandlerTableEntry_ptr::new_HandlerTableEntry(__a),
        );
        (*this).__start_ = 0;
        (*this).__size_ = 0;
        (*this).__alloc_ = __a;
    }
}

impl __Cr_deque_State_d032c {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut __Cr_allocator_State_f7dd1 {
        this as *mut __Cr_allocator_State_f7dd1
    }
}

impl deque_i32 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_i32 { this as *mut allocator_i32 }
}

impl deque_i32_RecyclingZoneAllocator_i32 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut RecyclingZoneAllocator_i32 { &raw mut (*this).__alloc_ }
}

impl deque_isize {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_isize { this as *mut allocator_isize }
}

impl deque___state_i8 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator___state_i8 { this as *mut allocator___state_i8 }
}

impl deque_56e4 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut RecyclingZoneAllocator_120f { &raw mut (*this).__alloc_ }
}

impl deque_pair_i32_V8StackTraceId {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_pair_i32_V8StackTraceId {
        this as *mut allocator_pair_i32_V8StackTraceId
    }
}

impl deque_pair_usize_usize {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_pair_usize_usize {
        this as *mut allocator_pair_usize_usize
    }
}

impl deque_pair_Tagged_String__i32 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_pair_Tagged_String__i32 {
        this as *mut allocator_pair_Tagged_String__i32
    }
}

impl deque_pair_Nestability_unique_ptr_Task {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_pair_Nestability_unique_ptr_Task {
        this as *mut allocator_pair_Nestability_unique_ptr_Task
    }
}

impl deque_pair_fn_void_ptr {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut __Cr_allocator_pair_fn_void_ptr_54781 {
        this as *mut __Cr_allocator_pair_fn_void_ptr_54781
    }
}

impl deque_unique_ptr_IdleTask {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_unique_ptr_IdleTask {
        this as *mut allocator_unique_ptr_IdleTask
    }
}

impl deque_unique_ptr_Task {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_unique_ptr_Task { this as *mut allocator_unique_ptr_Task }
}

impl deque_0f0e {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_8103 { this as *mut allocator_8103 }
}

impl deque_unique_ptr_DelayedEventBase {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_unique_ptr_DelayedEventBase {
        this as *mut allocator_unique_ptr_DelayedEventBase
    }
}

impl deque_unique_ptr_V8ConsoleMessage {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_unique_ptr_V8ConsoleMessage {
        this as *mut allocator_unique_ptr_V8ConsoleMessage
    }
}

impl deque_vector_DeserializationUnit {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_vector_DeserializationUnit {
        this as *mut allocator_vector_DeserializationUnit
    }
}

impl deque_usize_2cf9 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut RecyclingZoneAllocator_usize { &raw mut (*this).__alloc_ }
}

impl deque_Node {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Node { this as *mut allocator_Node }
}

impl deque_SampleInfo {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_SampleInfo { this as *mut allocator_SampleInfo }
}

impl deque_d2bf {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut RecyclingZoneAllocator_DeoptimizationLiteral {
        &raw mut (*this).__alloc_
    }
}

impl deque_bdaa {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut RecyclingZoneAllocator_0574 { &raw mut (*this).__alloc_ }
}

impl deque_49b7 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut RecyclingZoneAllocator_Handle_TrustedObject {
        &raw mut (*this).__alloc_
    }
}

impl deque_HeapEntry {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_HeapEntry { this as *mut allocator_HeapEntry }
}

impl deque_HeapGraphEdge {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_HeapGraphEdge { this as *mut allocator_HeapGraphEdge }
}

impl deque_CompressedEntry_0ded {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut RecyclingZoneAllocator_CompressedEntry { &raw mut (*this).__alloc_ }
}

impl deque_TurbofanCompilationJob_ptr {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_TurbofanCompilationJob_ptr {
        this as *mut allocator_TurbofanCompilationJob_ptr
    }
}

impl deque_BasicBlock_ptr_10e1 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut RecyclingZoneAllocator_BasicBlock_ptr { &raw mut (*this).__alloc_ }
}

impl deque_LoopStackEntry_c079 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut RecyclingZoneAllocator_LoopStackEntry { &raw mut (*this).__alloc_ }
}

impl deque_ExceptionHandler_bb29 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut RecyclingZoneAllocator_ExceptionHandler { &raw mut (*this).__alloc_ }
}

impl deque_IteratorsStates_9124 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut RecyclingZoneAllocator_IteratorsStates { &raw mut (*this).__alloc_ }
}

impl deque_DFSStackEntry_fc16 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut RecyclingZoneAllocator_DFSStackEntry { &raw mut (*this).__alloc_ }
}

impl deque_aad3 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut RecyclingZoneAllocator_DeoptimizationExit_ptr {
        &raw mut (*this).__alloc_
    }
}

impl deque_NodeState_1aea {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut internal_RecyclingZoneAllocator_NodeState_4261c {
        &raw mut (*this).__alloc_
    }
}

impl deque_NodeState_4cfa {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut internal_RecyclingZoneAllocator_NodeState_bd13e {
        &raw mut (*this).__alloc_
    }
}

impl deque_Node_ptr {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut __Cr_allocator_Node_ptr_7b282 {
        this as *mut __Cr_allocator_Node_ptr_7b282
    }
}

impl deque_Node_ptr_4d47 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut RecyclingZoneAllocator_Node_ptr { &raw mut (*this).__alloc_ }
}

impl deque_NodeState_f858 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut internal_RecyclingZoneAllocator_NodeState_9628a {
        &raw mut (*this).__alloc_
    }
}

impl deque_RpoNumber_4d12 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut RecyclingZoneAllocator_RpoNumber { &raw mut (*this).__alloc_ }
}

impl deque_OpIndex_0940 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut RecyclingZoneAllocator_OpIndex { &raw mut (*this).__alloc_ }
}

impl deque_SnapshotData_afd0 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut internal_RecyclingZoneAllocator_SnapshotData_d42ce {
        &raw mut (*this).__alloc_
    }
}

impl deque_SnapshotData_7069 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut internal_RecyclingZoneAllocator_SnapshotData_4ef00 {
        &raw mut (*this).__alloc_
    }
}

impl deque_SnapshotData_a200 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut internal_RecyclingZoneAllocator_SnapshotData_dcdaa {
        &raw mut (*this).__alloc_
    }
}

impl deque_SnapshotData_c65f {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut internal_RecyclingZoneAllocator_SnapshotData_faffd {
        &raw mut (*this).__alloc_
    }
}

impl deque_SnapshotData_bcc7 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut internal_RecyclingZoneAllocator_SnapshotData_8f521 {
        &raw mut (*this).__alloc_
    }
}

impl deque_SnapshotData_50f3 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut internal_RecyclingZoneAllocator_SnapshotData_b67b5 {
        &raw mut (*this).__alloc_
    }
}

impl deque_SnapshotData_881b {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut internal_RecyclingZoneAllocator_SnapshotData_de640 {
        &raw mut (*this).__alloc_
    }
}

impl deque_SnapshotData_46ac {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut internal_RecyclingZoneAllocator_SnapshotData_2b7b6 {
        &raw mut (*this).__alloc_
    }
}

impl deque_SnapshotData_e104 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut internal_RecyclingZoneAllocator_SnapshotData_2f703 {
        &raw mut (*this).__alloc_
    }
}

impl deque_SnapshotData_5019 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut internal_RecyclingZoneAllocator_SnapshotData_79755 {
        &raw mut (*this).__alloc_
    }
}

impl deque_SnapshotData_be82 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut internal_RecyclingZoneAllocator_SnapshotData_c9ef4 {
        &raw mut (*this).__alloc_
    }
}

impl deque_6134 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut RecyclingZoneAllocator_9251 { &raw mut (*this).__alloc_ }
}

impl deque_e3a6 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut RecyclingZoneAllocator_b8d8 { &raw mut (*this).__alloc_ }
}

impl deque_d88b {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut RecyclingZoneAllocator_53d5 { &raw mut (*this).__alloc_ }
}

impl deque_180c {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut RecyclingZoneAllocator_ba6a { &raw mut (*this).__alloc_ }
}

impl deque_b10c {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut RecyclingZoneAllocator_f1a1 { &raw mut (*this).__alloc_ }
}

impl deque_d7d8 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut RecyclingZoneAllocator_6d78 { &raw mut (*this).__alloc_ }
}

impl deque_93ed {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut RecyclingZoneAllocator_60cc { &raw mut (*this).__alloc_ }
}

impl deque_d498 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut RecyclingZoneAllocator_da3e { &raw mut (*this).__alloc_ }
}

impl deque_5871 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut RecyclingZoneAllocator_b59e { &raw mut (*this).__alloc_ }
}

impl deque_3aec {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut RecyclingZoneAllocator_f760 { &raw mut (*this).__alloc_ }
}

impl deque_536b {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut RecyclingZoneAllocator_61d1 { &raw mut (*this).__alloc_ }
}

impl deque_RegisterInfo_ptr_b783 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut RecyclingZoneAllocator_RegisterInfo_ptr { &raw mut (*this).__alloc_ }
}

impl deque_LoopEffects_ptr_a090 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut RecyclingZoneAllocator_LoopEffects_ptr { &raw mut (*this).__alloc_ }
}

impl deque_bcc4 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut RecyclingZoneAllocator_HandlerTableEntry {
        &raw mut (*this).__alloc_
    }
}

impl __Cr_deque_State_8b705 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut __Cr_allocator_State_e6ba3 {
        this as *mut __Cr_allocator_State_e6ba3
    }
}

impl deque_CachedScript {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_CachedScript { this as *mut allocator_CachedScript }
}

impl deque_i32 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __deque_iterator_i32_i32_ptr_4e4a {
        let mp: *mut *mut i32 =
            __split_buffer_pointer_layout_b97a::begin(&raw mut (*this).__map_.base).add((*this).__start_ / 128);
        __deque_iterator_i32_i32_ptr_4e4a::new(
            mp,
            if __split_buffer_pointer_layout_b97a::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<i32>()
            } else {
                (*mp).add((*this).__start_ % 128)
            },
        )
    }
}

impl deque___state_i8 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __deque_iterator___state_i8_f415 {
        let mp: *mut *mut __state_i8 =
            __split_buffer_pointer_layout_87d5::begin(&raw mut (*this).__map_.base).add((*this).__start_ / 5);
        __deque_iterator___state_i8_f415::new(
            mp,
            if __split_buffer_pointer_layout_87d5::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<__state_i8>()
            } else {
                (*mp).add((*this).__start_ % 5)
            },
        )
    }
}

impl deque_pair_Nestability_unique_ptr_Task {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __deque_iterator_fe89 {
        let mp: *mut *mut pair_Nestability_unique_ptr_Task =
            __split_buffer_pointer_layout_7054::begin(&raw mut (*this).__map_.base).add((*this).__start_ / 32);
        __deque_iterator_fe89::new(
            mp,
            if __split_buffer_pointer_layout_7054::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<pair_Nestability_unique_ptr_Task>()
            } else {
                (*mp).add((*this).__start_ % 32)
            },
        )
    }
}

impl deque_unique_ptr_IdleTask {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __deque_iterator_172a {
        let mp: *mut *mut unique_ptr_IdleTask =
            __split_buffer_pointer_layout_9a46::begin(&raw mut (*this).__map_.base).add((*this).__start_ / 64);
        __deque_iterator_172a::new(
            mp,
            if __split_buffer_pointer_layout_9a46::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<unique_ptr_IdleTask>()
            } else {
                (*mp).add((*this).__start_ % 64)
            },
        )
    }
}

impl deque_unique_ptr_Task {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __deque_iterator_unique_ptr_Task_9da9 {
        let mp: *mut *mut __Cr_unique_ptr_Task_abff1 =
            __split_buffer_pointer_layout_650e::begin(&raw mut (*this).__map_.base).add((*this).__start_ / 64);
        __deque_iterator_unique_ptr_Task_9da9::new(
            mp,
            if __split_buffer_pointer_layout_650e::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<__Cr_unique_ptr_Task_abff1>()
            } else {
                (*mp).add((*this).__start_ % 64)
            },
        )
    }
}

impl deque_0f0e {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __deque_iterator_09fb {
        let mp: *mut *mut unique_ptr_TurbofanCompilationJob =
            __split_buffer_pointer_layout_2eb2::begin(&raw mut (*this).__map_.base).add((*this).__start_ / 64);
        __deque_iterator_09fb::new(
            mp,
            if __split_buffer_pointer_layout_2eb2::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<unique_ptr_TurbofanCompilationJob>()
            } else {
                (*mp).add((*this).__start_ % 64)
            },
        )
    }
}

impl deque_unique_ptr_DelayedEventBase {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __deque_iterator_2c75 {
        let mp: *mut *mut unique_ptr_DelayedEventBase =
            __split_buffer_pointer_layout_c799::begin(&raw mut (*this).__map_.base).add((*this).__start_ / 64);
        __deque_iterator_2c75::new(
            mp,
            if __split_buffer_pointer_layout_c799::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<unique_ptr_DelayedEventBase>()
            } else {
                (*mp).add((*this).__start_ % 64)
            },
        )
    }
}

impl deque_unique_ptr_V8ConsoleMessage {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __deque_iterator_3129 {
        let mp: *mut *mut unique_ptr_V8ConsoleMessage =
            __split_buffer_pointer_layout_30a0::begin(&raw mut (*this).__map_.base).add((*this).__start_ / 64);
        __deque_iterator_3129::new(
            mp,
            if __split_buffer_pointer_layout_30a0::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<unique_ptr_V8ConsoleMessage>()
            } else {
                (*mp).add((*this).__start_ % 64)
            },
        )
    }
}

impl deque_vector_DeserializationUnit {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __deque_iterator_167a {
        let mp: *mut *mut vector_DeserializationUnit =
            __split_buffer_pointer_layout_7c18::begin(&raw mut (*this).__map_.base).add((*this).__start_ / 21);
        __deque_iterator_167a::new(
            mp,
            if __split_buffer_pointer_layout_7c18::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<vector_DeserializationUnit>()
            } else {
                (*mp).add((*this).__start_ % 21)
            },
        )
    }
}

impl deque_Node {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __deque_iterator_Node_Node_ptr_95e4 {
        let mp: *mut *mut AllocationProfile_Node =
            __split_buffer_pointer_layout_f0b3::begin(&raw mut (*this).__map_.base).add((*this).__start_ / 5);
        __deque_iterator_Node_Node_ptr_95e4::new(
            mp,
            if __split_buffer_pointer_layout_f0b3::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<AllocationProfile_Node>()
            } else {
                (*mp).add((*this).__start_ % 5)
            },
        )
    }
}

impl deque_SampleInfo {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __deque_iterator_SampleInfo_a0b5 {
        let mp: *mut *mut CpuProfile_SampleInfo =
            __split_buffer_pointer_layout_22b6::begin(&raw mut (*this).__map_.base).add((*this).__start_ / 9);
        __deque_iterator_SampleInfo_a0b5::new(
            mp,
            if __split_buffer_pointer_layout_22b6::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<CpuProfile_SampleInfo>()
            } else {
                (*mp).add((*this).__start_ % 9)
            },
        )
    }
}

impl deque_HeapEntry {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __deque_iterator_HeapEntry_f72d {
        let mp: *mut *mut HeapEntry =
            __split_buffer_pointer_layout_8038::begin(&raw mut (*this).__map_.base).add((*this).__start_ / 12);
        __deque_iterator_HeapEntry_f72d::new(
            mp,
            if __split_buffer_pointer_layout_8038::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<HeapEntry>()
            } else {
                (*mp).add((*this).__start_ % 12)
            },
        )
    }
}

impl deque_HeapGraphEdge {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __deque_iterator_HeapGraphEdge_2df6 {
        let mp: *mut *mut HeapGraphEdge =
            __split_buffer_pointer_layout_24ef::begin(&raw mut (*this).__map_.base).add((*this).__start_ / 21);
        __deque_iterator_HeapGraphEdge_2df6::new(
            mp,
            if __split_buffer_pointer_layout_24ef::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<HeapGraphEdge>()
            } else {
                (*mp).add((*this).__start_ % 21)
            },
        )
    }
}

impl deque_CompressedEntry_0ded {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __deque_iterator_CompressedEntry_701e {
        let mp: *mut *mut SafepointTableBuilder_CompressedEntry =
            __split_buffer_pointer_layout_8327::begin(&raw mut (*this).__map_.base).add((*this).__start_ / 16);
        __deque_iterator_CompressedEntry_701e::new(
            mp,
            if __split_buffer_pointer_layout_8327::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<SafepointTableBuilder_CompressedEntry>()
            } else {
                (*mp).add((*this).__start_ % 16)
            },
        )
    }
}

impl deque_TurbofanCompilationJob_ptr {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __deque_iterator_31f5 {
        let mp: *mut *mut *mut TurbofanCompilationJob =
            __split_buffer_pointer_layout_b1ab::begin(&raw mut (*this).__map_.base).add((*this).__start_ / 64);
        __deque_iterator_31f5::new(
            mp,
            if __split_buffer_pointer_layout_b1ab::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<*mut TurbofanCompilationJob>()
            } else {
                (*mp).add((*this).__start_ % 64)
            },
        )
    }
}

impl deque_aad3 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __deque_iterator_933d {
        let mp: *mut *mut *mut DeoptimizationExit =
            __split_buffer_pointer_layout_b7a4::begin(&raw mut (*this).__map_.base).add((*this).__start_ / 64);
        __deque_iterator_933d::new(
            mp,
            if __split_buffer_pointer_layout_b7a4::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<*mut DeoptimizationExit>()
            } else {
                (*mp).add((*this).__start_ % 64)
            },
        )
    }
}

impl deque_RegisterInfo_ptr_b783 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __deque_iterator_RegisterInfo_ptr_a931 {
        let mp: *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo =
            __split_buffer_pointer_layout_6f84::begin(&raw mut (*this).__map_.base).add((*this).__start_ / 64);
        __deque_iterator_RegisterInfo_ptr_a931::new(
            mp,
            if __split_buffer_pointer_layout_6f84::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<*mut BytecodeRegisterOptimizer_RegisterInfo>()
            } else {
                (*mp).add((*this).__start_ % 64)
            },
        )
    }
}

impl deque_CachedScript {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __deque_iterator_CachedScript_11ce {
        let mp: *mut *mut V8DebuggerAgentImpl_CachedScript =
            __split_buffer_pointer_layout_a1e6::begin(&raw mut (*this).__map_.base).add((*this).__start_ / 5);
        __deque_iterator_CachedScript_11ce::new(
            mp,
            if __split_buffer_pointer_layout_a1e6::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<V8DebuggerAgentImpl_CachedScript>()
            } else {
                (*mp).add((*this).__start_ % 5)
            },
        )
    }
}

impl deque_pair_i32_V8StackTraceId {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __deque_iterator_437e {
        let mp: *const *mut pair_i32_V8StackTraceId =
            __split_buffer_pointer_layout_d864::begin_const(&raw const (*this).__map_.base).add((*this).__start_ / 12);
        __deque_iterator_437e::new(
            mp,
            if __split_buffer_pointer_layout_d864::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<pair_i32_V8StackTraceId>()
            } else {
                (*mp).add((*this).__start_ % 12)
            },
        )
    }
}

impl deque_pair_Nestability_unique_ptr_Task {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __deque_iterator_eb47 {
        let mp: *const *mut pair_Nestability_unique_ptr_Task =
            __split_buffer_pointer_layout_7054::begin_const(&raw const (*this).__map_.base).add((*this).__start_ / 32);
        __deque_iterator_eb47::new(
            mp,
            if __split_buffer_pointer_layout_7054::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<pair_Nestability_unique_ptr_Task>()
            } else {
                (*mp).add((*this).__start_ % 32)
            },
        )
    }
}

impl deque_d2bf {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __deque_iterator_f71c {
        let mp: *const *mut DeoptimizationLiteral =
            __split_buffer_pointer_layout_555e::begin_const(&raw const (*this).__map_.base).add((*this).__start_ / 32);
        __deque_iterator_f71c::new(
            mp,
            if __split_buffer_pointer_layout_555e::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<DeoptimizationLiteral>()
            } else {
                (*mp).add((*this).__start_ % 32)
            },
        )
    }
}

impl deque_HeapEntry {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __deque_iterator_HeapEntry_feb1 {
        let mp: *const *mut HeapEntry =
            __split_buffer_pointer_layout_8038::begin_const(&raw const (*this).__map_.base).add((*this).__start_ / 12);
        __deque_iterator_HeapEntry_feb1::new(
            mp,
            if __split_buffer_pointer_layout_8038::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<HeapEntry>()
            } else {
                (*mp).add((*this).__start_ % 12)
            },
        )
    }
}

impl __Cr_deque_State_d032c {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_State_State_ptr_e94e {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut Formatter_State =
            __split_buffer_pointer_layout_52cc::begin(&raw mut (*this).__map_.base).add(p / 32);
        __deque_iterator_State_State_ptr_e94e::new(
            mp,
            if __split_buffer_pointer_layout_52cc::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<Formatter_State>()
            } else {
                (*mp).add(p % 32)
            },
        )
    }
}

impl deque_i32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_i32_i32_ptr_4e4a {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut i32 = __split_buffer_pointer_layout_b97a::begin(&raw mut (*this).__map_.base).add(p / 128);
        __deque_iterator_i32_i32_ptr_4e4a::new(
            mp,
            if __split_buffer_pointer_layout_b97a::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<i32>()
            } else {
                (*mp).add(p % 128)
            },
        )
    }
}

impl deque_i32_RecyclingZoneAllocator_i32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_i32_i32_ptr_4e4a {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut i32 = __split_buffer_pointer_layout_aa93::begin(&raw mut (*this).__map_.base).add(p / 128);
        __deque_iterator_i32_i32_ptr_4e4a::new(
            mp,
            if __split_buffer_pointer_layout_aa93::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<i32>()
            } else {
                (*mp).add(p % 128)
            },
        )
    }
}

impl deque___state_i8 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator___state_i8_f415 {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut __state_i8 =
            __split_buffer_pointer_layout_87d5::begin(&raw mut (*this).__map_.base).add(p / 5);
        __deque_iterator___state_i8_f415::new(
            mp,
            if __split_buffer_pointer_layout_87d5::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<__state_i8>()
            } else {
                (*mp).add(p % 5)
            },
        )
    }
}

impl deque_56e4 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_ed4f {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut pair_const_PendingAssessment_ptr_i32 =
            __split_buffer_pointer_layout_777b::begin(&raw mut (*this).__map_.base).add(p / 32);
        __deque_iterator_ed4f::new(
            mp,
            if __split_buffer_pointer_layout_777b::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<pair_const_PendingAssessment_ptr_i32>()
            } else {
                (*mp).add(p % 32)
            },
        )
    }
}

impl deque_pair_i32_V8StackTraceId {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_7987 {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut pair_i32_V8StackTraceId =
            __split_buffer_pointer_layout_d864::begin(&raw mut (*this).__map_.base).add(p / 12);
        __deque_iterator_7987::new(
            mp,
            if __split_buffer_pointer_layout_d864::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<pair_i32_V8StackTraceId>()
            } else {
                (*mp).add(p % 12)
            },
        )
    }
}

impl deque_pair_usize_usize {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_pair_usize_usize_b982 {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut pair_usize_usize =
            __split_buffer_pointer_layout_92ad::begin(&raw mut (*this).__map_.base).add(p / 32);
        __deque_iterator_pair_usize_usize_b982::new(
            mp,
            if __split_buffer_pointer_layout_92ad::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<pair_usize_usize>()
            } else {
                (*mp).add(p % 32)
            },
        )
    }
}

impl deque_pair_Tagged_String__i32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_d6ff {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut pair_Tagged_String__i32 =
            __split_buffer_pointer_layout_35c8::begin(&raw mut (*this).__map_.base).add(p / 32);
        __deque_iterator_d6ff::new(
            mp,
            if __split_buffer_pointer_layout_35c8::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<pair_Tagged_String__i32>()
            } else {
                (*mp).add(p % 32)
            },
        )
    }
}

impl deque_pair_Nestability_unique_ptr_Task {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_fe89 {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut pair_Nestability_unique_ptr_Task =
            __split_buffer_pointer_layout_7054::begin(&raw mut (*this).__map_.base).add(p / 32);
        __deque_iterator_fe89::new(
            mp,
            if __split_buffer_pointer_layout_7054::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<pair_Nestability_unique_ptr_Task>()
            } else {
                (*mp).add(p % 32)
            },
        )
    }
}

impl deque_pair_fn_void_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_pair_fn_void_ptr_705c {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut __Cr_pair_fn_void_ptr_77475 =
            __split_buffer_pointer_layout_ec4b::begin(&raw mut (*this).__map_.base).add(p / 32);
        __deque_iterator_pair_fn_void_ptr_705c::new(
            mp,
            if __split_buffer_pointer_layout_ec4b::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<__Cr_pair_fn_void_ptr_77475>()
            } else {
                (*mp).add(p % 32)
            },
        )
    }
}

impl deque_unique_ptr_IdleTask {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_172a {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut unique_ptr_IdleTask =
            __split_buffer_pointer_layout_9a46::begin(&raw mut (*this).__map_.base).add(p / 64);
        __deque_iterator_172a::new(
            mp,
            if __split_buffer_pointer_layout_9a46::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<unique_ptr_IdleTask>()
            } else {
                (*mp).add(p % 64)
            },
        )
    }
}

impl deque_unique_ptr_Task {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_unique_ptr_Task_9da9 {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut __Cr_unique_ptr_Task_abff1 =
            __split_buffer_pointer_layout_650e::begin(&raw mut (*this).__map_.base).add(p / 64);
        __deque_iterator_unique_ptr_Task_9da9::new(
            mp,
            if __split_buffer_pointer_layout_650e::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<__Cr_unique_ptr_Task_abff1>()
            } else {
                (*mp).add(p % 64)
            },
        )
    }
}

impl deque_0f0e {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_09fb {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut unique_ptr_TurbofanCompilationJob =
            __split_buffer_pointer_layout_2eb2::begin(&raw mut (*this).__map_.base).add(p / 64);
        __deque_iterator_09fb::new(
            mp,
            if __split_buffer_pointer_layout_2eb2::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<unique_ptr_TurbofanCompilationJob>()
            } else {
                (*mp).add(p % 64)
            },
        )
    }
}

impl deque_unique_ptr_DelayedEventBase {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_2c75 {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut unique_ptr_DelayedEventBase =
            __split_buffer_pointer_layout_c799::begin(&raw mut (*this).__map_.base).add(p / 64);
        __deque_iterator_2c75::new(
            mp,
            if __split_buffer_pointer_layout_c799::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<unique_ptr_DelayedEventBase>()
            } else {
                (*mp).add(p % 64)
            },
        )
    }
}

impl deque_unique_ptr_V8ConsoleMessage {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_3129 {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut unique_ptr_V8ConsoleMessage =
            __split_buffer_pointer_layout_30a0::begin(&raw mut (*this).__map_.base).add(p / 64);
        __deque_iterator_3129::new(
            mp,
            if __split_buffer_pointer_layout_30a0::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<unique_ptr_V8ConsoleMessage>()
            } else {
                (*mp).add(p % 64)
            },
        )
    }
}

impl deque_vector_DeserializationUnit {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_167a {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut vector_DeserializationUnit =
            __split_buffer_pointer_layout_7c18::begin(&raw mut (*this).__map_.base).add(p / 21);
        __deque_iterator_167a::new(
            mp,
            if __split_buffer_pointer_layout_7c18::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<vector_DeserializationUnit>()
            } else {
                (*mp).add(p % 21)
            },
        )
    }
}

impl deque_usize_2cf9 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_usize_usize_ptr_d898 {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut usize = __split_buffer_pointer_layout_6df9::begin(&raw mut (*this).__map_.base).add(p / 64);
        __deque_iterator_usize_usize_ptr_d898::new(
            mp,
            if __split_buffer_pointer_layout_6df9::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<usize>()
            } else {
                (*mp).add(p % 64)
            },
        )
    }
}

impl deque_Node {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_Node_Node_ptr_95e4 {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut AllocationProfile_Node =
            __split_buffer_pointer_layout_f0b3::begin(&raw mut (*this).__map_.base).add(p / 5);
        __deque_iterator_Node_Node_ptr_95e4::new(
            mp,
            if __split_buffer_pointer_layout_f0b3::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<AllocationProfile_Node>()
            } else {
                (*mp).add(p % 5)
            },
        )
    }
}

impl deque_SampleInfo {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_SampleInfo_a0b5 {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut CpuProfile_SampleInfo =
            __split_buffer_pointer_layout_22b6::begin(&raw mut (*this).__map_.base).add(p / 9);
        __deque_iterator_SampleInfo_a0b5::new(
            mp,
            if __split_buffer_pointer_layout_22b6::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<CpuProfile_SampleInfo>()
            } else {
                (*mp).add(p % 9)
            },
        )
    }
}

impl deque_d2bf {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_d353 {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut DeoptimizationLiteral =
            __split_buffer_pointer_layout_555e::begin(&raw mut (*this).__map_.base).add(p / 32);
        __deque_iterator_d353::new(
            mp,
            if __split_buffer_pointer_layout_555e::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<DeoptimizationLiteral>()
            } else {
                (*mp).add(p % 32)
            },
        )
    }
}

impl deque_bdaa {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_793f {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut Handle_InState_SourceTextModule_5_6 =
            __split_buffer_pointer_layout_1eb4::begin(&raw mut (*this).__map_.base).add(p / 64);
        __deque_iterator_793f::new(
            mp,
            if __split_buffer_pointer_layout_1eb4::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<Handle_InState_SourceTextModule_5_6>()
            } else {
                (*mp).add(p % 64)
            },
        )
    }
}

impl deque_49b7 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_5e80 {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut Handle_TrustedObject =
            __split_buffer_pointer_layout_bc2d::begin(&raw mut (*this).__map_.base).add(p / 64);
        __deque_iterator_5e80::new(
            mp,
            if __split_buffer_pointer_layout_bc2d::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<Handle_TrustedObject>()
            } else {
                (*mp).add(p % 64)
            },
        )
    }
}

impl deque_HeapEntry {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_HeapEntry_f72d {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut HeapEntry =
            __split_buffer_pointer_layout_8038::begin(&raw mut (*this).__map_.base).add(p / 12);
        __deque_iterator_HeapEntry_f72d::new(
            mp,
            if __split_buffer_pointer_layout_8038::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<HeapEntry>()
            } else {
                (*mp).add(p % 12)
            },
        )
    }
}

impl deque_HeapGraphEdge {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_HeapGraphEdge_2df6 {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut HeapGraphEdge =
            __split_buffer_pointer_layout_24ef::begin(&raw mut (*this).__map_.base).add(p / 21);
        __deque_iterator_HeapGraphEdge_2df6::new(
            mp,
            if __split_buffer_pointer_layout_24ef::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<HeapGraphEdge>()
            } else {
                (*mp).add(p % 21)
            },
        )
    }
}

impl deque_CompressedEntry_0ded {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_CompressedEntry_701e {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut SafepointTableBuilder_CompressedEntry =
            __split_buffer_pointer_layout_8327::begin(&raw mut (*this).__map_.base).add(p / 16);
        __deque_iterator_CompressedEntry_701e::new(
            mp,
            if __split_buffer_pointer_layout_8327::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<SafepointTableBuilder_CompressedEntry>()
            } else {
                (*mp).add(p % 16)
            },
        )
    }
}

impl deque_TurbofanCompilationJob_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_31f5 {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut *mut TurbofanCompilationJob =
            __split_buffer_pointer_layout_b1ab::begin(&raw mut (*this).__map_.base).add(p / 64);
        __deque_iterator_31f5::new(
            mp,
            if __split_buffer_pointer_layout_b1ab::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<*mut TurbofanCompilationJob>()
            } else {
                (*mp).add(p % 64)
            },
        )
    }
}

impl deque_BasicBlock_ptr_10e1 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_BasicBlock_ptr_027f {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut *mut BasicBlock =
            __split_buffer_pointer_layout_1c3d::begin(&raw mut (*this).__map_.base).add(p / 64);
        __deque_iterator_BasicBlock_ptr_027f::new(
            mp,
            if __split_buffer_pointer_layout_1c3d::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<*mut BasicBlock>()
            } else {
                (*mp).add(p % 64)
            },
        )
    }
}

impl deque_LoopStackEntry_c079 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_LoopStackEntry_be88 {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry =
            __split_buffer_pointer_layout_4467::begin(&raw mut (*this).__map_.base).add(p / 64);
        __deque_iterator_LoopStackEntry_be88::new(
            mp,
            if __split_buffer_pointer_layout_4467::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry>()
            } else {
                (*mp).add(p % 64)
            },
        )
    }
}

impl deque_ExceptionHandler_bb29 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_ExceptionHandler_d6bb {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut BytecodeGraphBuilder_ExceptionHandler =
            __split_buffer_pointer_layout_9dce::begin(&raw mut (*this).__map_.base).add(p / 32);
        __deque_iterator_ExceptionHandler_d6bb::new(
            mp,
            if __split_buffer_pointer_layout_9dce::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<BytecodeGraphBuilder_ExceptionHandler>()
            } else {
                (*mp).add(p % 32)
            },
        )
    }
}

impl deque_IteratorsStates_9124 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_IteratorsStates_7924 {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates =
            __split_buffer_pointer_layout_b9f3::begin(&raw mut (*this).__map_.base).add(p / 12);
        __deque_iterator_IteratorsStates_7924::new(
            mp,
            if __split_buffer_pointer_layout_b9f3::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<BytecodeGraphBuilder_OsrIteratorState_IteratorsStates>()
            } else {
                (*mp).add(p % 12)
            },
        )
    }
}

impl deque_DFSStackEntry_fc16 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_DFSStackEntry_f5a4 {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut ControlEquivalence_DFSStackEntry =
            __split_buffer_pointer_layout_f99e::begin(&raw mut (*this).__map_.base).add(p / 9);
        __deque_iterator_DFSStackEntry_f5a4::new(
            mp,
            if __split_buffer_pointer_layout_f99e::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<ControlEquivalence_DFSStackEntry>()
            } else {
                (*mp).add(p % 9)
            },
        )
    }
}

impl deque_aad3 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_933d {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut *mut DeoptimizationExit =
            __split_buffer_pointer_layout_b7a4::begin(&raw mut (*this).__map_.base).add(p / 64);
        __deque_iterator_933d::new(
            mp,
            if __split_buffer_pointer_layout_b7a4::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<*mut DeoptimizationExit>()
            } else {
                (*mp).add(p % 64)
            },
        )
    }
}

impl deque_NodeState_1aea {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_NodeState_ee58 {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut EffectGraphReducer_NodeState =
            __split_buffer_pointer_layout_be9e::begin(&raw mut (*this).__map_.base).add(p / 32);
        __deque_iterator_NodeState_ee58::new(
            mp,
            if __split_buffer_pointer_layout_be9e::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<EffectGraphReducer_NodeState>()
            } else {
                (*mp).add(p % 32)
            },
        )
    }
}

impl deque_NodeState_4cfa {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_NodeState_361e {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut GraphReducer_NodeState =
            __split_buffer_pointer_layout_a571::begin(&raw mut (*this).__map_.base).add(p / 32);
        __deque_iterator_NodeState_361e::new(
            mp,
            if __split_buffer_pointer_layout_a571::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<GraphReducer_NodeState>()
            } else {
                (*mp).add(p % 32)
            },
        )
    }
}

impl deque_Node_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_Node_ptr_a0e4 {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut *mut Node =
            __split_buffer_pointer_layout_a3f4::begin(&raw mut (*this).__map_.base).add(p / 64);
        __deque_iterator_Node_ptr_a0e4::new(
            mp,
            if __split_buffer_pointer_layout_a3f4::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<*mut Node>()
            } else {
                (*mp).add(p % 64)
            },
        )
    }
}

impl deque_Node_ptr_4d47 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_Node_ptr_a0e4 {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut *mut Node =
            __split_buffer_pointer_layout_1e5d::begin(&raw mut (*this).__map_.base).add(p / 64);
        __deque_iterator_Node_ptr_a0e4::new(
            mp,
            if __split_buffer_pointer_layout_1e5d::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<*mut Node>()
            } else {
                (*mp).add(p % 64)
            },
        )
    }
}

impl deque_NodeState_f858 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_NodeState_3f3b {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut RepresentationSelector_NodeState =
            __split_buffer_pointer_layout_f220::begin(&raw mut (*this).__map_.base).add(p / 32);
        __deque_iterator_NodeState_3f3b::new(
            mp,
            if __split_buffer_pointer_layout_f220::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<RepresentationSelector_NodeState>()
            } else {
                (*mp).add(p % 32)
            },
        )
    }
}

impl deque_RpoNumber_4d12 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_RpoNumber_1b21 {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut RpoNumber =
            __split_buffer_pointer_layout_e51c::begin(&raw mut (*this).__map_.base).add(p / 128);
        __deque_iterator_RpoNumber_1b21::new(
            mp,
            if __split_buffer_pointer_layout_e51c::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<RpoNumber>()
            } else {
                (*mp).add(p % 128)
            },
        )
    }
}

impl deque_OpIndex_0940 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_OpIndex_db94 {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut OpIndex =
            __split_buffer_pointer_layout_3f8c::begin(&raw mut (*this).__map_.base).add(p / 128);
        __deque_iterator_OpIndex_db94::new(
            mp,
            if __split_buffer_pointer_layout_3f8c::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<OpIndex>()
            } else {
                (*mp).add(p % 128)
            },
        )
    }
}

impl deque_SnapshotData_afd0 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_SnapshotData_e307 {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut SnapshotTable_bool_SnapshotData =
            __split_buffer_pointer_layout_eed4::begin(&raw mut (*this).__map_.base).add(p / 16);
        __deque_iterator_SnapshotData_e307::new(
            mp,
            if __split_buffer_pointer_layout_eed4::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<SnapshotTable_bool_SnapshotData>()
            } else {
                (*mp).add(p % 16)
            },
        )
    }
}

impl deque_SnapshotData_7069 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_SnapshotData_fded {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData =
            __split_buffer_pointer_layout_0e2c::begin(&raw mut (*this).__map_.base).add(p / 16);
        __deque_iterator_SnapshotData_fded::new(
            mp,
            if __split_buffer_pointer_layout_0e2c::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<SnapshotTable_const_ValueNode_ptr_SnapshotData>()
            } else {
                (*mp).add(p % 16)
            },
        )
    }
}

impl deque_SnapshotData_a200 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_SnapshotData_da26 {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData =
            __split_buffer_pointer_layout_04ae::begin(&raw mut (*this).__map_.base).add(p / 16);
        __deque_iterator_SnapshotData_da26::new(
            mp,
            if __split_buffer_pointer_layout_04ae::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<SnapshotTable_MapMaskAndOr_SnapshotData>()
            } else {
                (*mp).add(p % 16)
            },
        )
    }
}

impl deque_SnapshotData_c65f {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_SnapshotData_98d7 {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496 =
            __split_buffer_pointer_layout_456d::begin(&raw mut (*this).__map_.base).add(p / 16);
        __deque_iterator_SnapshotData_98d7::new(
            mp,
            if __split_buffer_pointer_layout_456d::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496>()
            } else {
                (*mp).add(p % 16)
            },
        )
    }
}

impl deque_SnapshotData_bcc7 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_SnapshotData_0d3c {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData =
            __split_buffer_pointer_layout_bc73::begin(&raw mut (*this).__map_.base).add(p / 16);
        __deque_iterator_SnapshotData_0d3c::new(
            mp,
            if __split_buffer_pointer_layout_bc73::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<SnapshotTable_OpIndex_VariableData_SnapshotData>()
            } else {
                (*mp).add(p % 16)
            },
        )
    }
}

impl deque_SnapshotData_50f3 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_SnapshotData_50f2 {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db =
            __split_buffer_pointer_layout_e2ba::begin(&raw mut (*this).__map_.base).add(p / 16);
        __deque_iterator_SnapshotData_50f2::new(
            mp,
            if __split_buffer_pointer_layout_e2ba::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db>()
            } else {
                (*mp).add(p % 16)
            },
        )
    }
}

impl deque_SnapshotData_881b {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_SnapshotData_129a {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut SnapshotTable_8e6a_SnapshotData =
            __split_buffer_pointer_layout_51dd::begin(&raw mut (*this).__map_.base).add(p / 16);
        __deque_iterator_SnapshotData_129a::new(
            mp,
            if __split_buffer_pointer_layout_51dd::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<SnapshotTable_8e6a_SnapshotData>()
            } else {
                (*mp).add(p % 16)
            },
        )
    }
}

impl deque_SnapshotData_46ac {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_SnapshotData_e80b {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut SnapshotTable_Type_SnapshotData =
            __split_buffer_pointer_layout_f4aa::begin(&raw mut (*this).__map_.base).add(p / 16);
        __deque_iterator_SnapshotData_e80b::new(
            mp,
            if __split_buffer_pointer_layout_f4aa::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<SnapshotTable_Type_SnapshotData>()
            } else {
                (*mp).add(p % 16)
            },
        )
    }
}

impl deque_SnapshotData_e104 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_SnapshotData_c561 {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData =
            __split_buffer_pointer_layout_7f18::begin(&raw mut (*this).__map_.base).add(p / 16);
        __deque_iterator_SnapshotData_c561::new(
            mp,
            if __split_buffer_pointer_layout_7f18::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<SnapshotTable_ValueNode_ptr_SnapshotData>()
            } else {
                (*mp).add(p % 16)
            },
        )
    }
}

impl deque_SnapshotData_5019 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_SnapshotData_8deb {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut FieldValuesTable_SnapshotData =
            __split_buffer_pointer_layout_84dc::begin(&raw mut (*this).__map_.base).add(p / 16);
        __deque_iterator_SnapshotData_8deb::new(
            mp,
            if __split_buffer_pointer_layout_84dc::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<FieldValuesTable_SnapshotData>()
            } else {
                (*mp).add(p % 16)
            },
        )
    }
}

impl deque_SnapshotData_be82 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_SnapshotData_bd7e {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut SnapshotTable_ValueType_SnapshotData =
            __split_buffer_pointer_layout_71f5::begin(&raw mut (*this).__map_.base).add(p / 16);
        __deque_iterator_SnapshotData_bd7e::new(
            mp,
            if __split_buffer_pointer_layout_71f5::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<SnapshotTable_ValueType_SnapshotData>()
            } else {
                (*mp).add(p % 16)
            },
        )
    }
}

impl deque_6134 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_af81 {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut SnapshotTableEntry_bool_NoKeyData =
            __split_buffer_pointer_layout_79f4::begin(&raw mut (*this).__map_.base).add(p / 42);
        __deque_iterator_af81::new(
            mp,
            if __split_buffer_pointer_layout_79f4::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<SnapshotTableEntry_bool_NoKeyData>()
            } else {
                (*mp).add(p % 42)
            },
        )
    }
}

impl deque_e3a6 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_4931 {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData =
            __split_buffer_pointer_layout_53a3::begin(&raw mut (*this).__map_.base).add(p / 32);
        __deque_iterator_4931::new(
            mp,
            if __split_buffer_pointer_layout_53a3::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<SnapshotTableEntry_const_ValueNode_ptr_NoKeyData>()
            } else {
                (*mp).add(p % 32)
            },
        )
    }
}

impl deque_d88b {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_a664 {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData =
            __split_buffer_pointer_layout_2171::begin(&raw mut (*this).__map_.base).add(p / 21);
        __deque_iterator_a664::new(
            mp,
            if __split_buffer_pointer_layout_2171::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<SnapshotTableEntry_MapMaskAndOr_NoKeyData>()
            } else {
                (*mp).add(p % 21)
            },
        )
    }
}

impl deque_180c {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_6d1a {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1 =
            __split_buffer_pointer_layout_5280::begin(&raw mut (*this).__map_.base).add(p / 8);
        __deque_iterator_6d1a::new(
            mp,
            if __split_buffer_pointer_layout_5280::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1>()
            } else {
                (*mp).add(p % 8)
            },
        )
    }
}

impl deque_b10c {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_9951 {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut SnapshotTableEntry_OpIndex_VariableData =
            __split_buffer_pointer_layout_e726::begin(&raw mut (*this).__map_.base).add(p / 16);
        __deque_iterator_9951::new(
            mp,
            if __split_buffer_pointer_layout_e726::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<SnapshotTableEntry_OpIndex_VariableData>()
            } else {
                (*mp).add(p % 16)
            },
        )
    }
}

impl deque_d7d8 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_fcbb {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b =
            __split_buffer_pointer_layout_4230::begin(&raw mut (*this).__map_.base).add(p / 8);
        __deque_iterator_fcbb::new(
            mp,
            if __split_buffer_pointer_layout_4230::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b>()
            } else {
                (*mp).add(p % 8)
            },
        )
    }
}

impl deque_93ed {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_9e94 {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut SnapshotTableEntry_9c35 =
            __split_buffer_pointer_layout_1787::begin(&raw mut (*this).__map_.base).add(p / 12);
        __deque_iterator_9e94::new(
            mp,
            if __split_buffer_pointer_layout_1787::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<SnapshotTableEntry_9c35>()
            } else {
                (*mp).add(p % 12)
            },
        )
    }
}

impl deque_d498 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_d9b0 {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut SnapshotTableEntry_Type_NoKeyData =
            __split_buffer_pointer_layout_c9cb::begin(&raw mut (*this).__map_.base).add(p / 16);
        __deque_iterator_d9b0::new(
            mp,
            if __split_buffer_pointer_layout_c9cb::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<SnapshotTableEntry_Type_NoKeyData>()
            } else {
                (*mp).add(p % 16)
            },
        )
    }
}

impl deque_5871 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_6457 {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData =
            __split_buffer_pointer_layout_1f4d::begin(&raw mut (*this).__map_.base).add(p / 32);
        __deque_iterator_6457::new(
            mp,
            if __split_buffer_pointer_layout_1f4d::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<SnapshotTableEntry_ValueNode_ptr_NoKeyData>()
            } else {
                (*mp).add(p % 32)
            },
        )
    }
}

impl deque_3aec {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_8b19 {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField =
            __split_buffer_pointer_layout_583a::begin(&raw mut (*this).__map_.base).add(p / 16);
        __deque_iterator_8b19::new(
            mp,
            if __split_buffer_pointer_layout_583a::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<SnapshotTableEntry_ValueNode_ptr_ObjectField>()
            } else {
                (*mp).add(p % 16)
            },
        )
    }
}

impl deque_536b {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_03c9 {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut SnapshotTableEntry_ValueType_NoKeyData =
            __split_buffer_pointer_layout_fddd::begin(&raw mut (*this).__map_.base).add(p / 42);
        __deque_iterator_03c9::new(
            mp,
            if __split_buffer_pointer_layout_fddd::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<SnapshotTableEntry_ValueType_NoKeyData>()
            } else {
                (*mp).add(p % 42)
            },
        )
    }
}

impl deque_RegisterInfo_ptr_b783 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_RegisterInfo_ptr_a931 {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo =
            __split_buffer_pointer_layout_6f84::begin(&raw mut (*this).__map_.base).add(p / 64);
        __deque_iterator_RegisterInfo_ptr_a931::new(
            mp,
            if __split_buffer_pointer_layout_6f84::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<*mut BytecodeRegisterOptimizer_RegisterInfo>()
            } else {
                (*mp).add(p % 64)
            },
        )
    }
}

impl deque_LoopEffects_ptr_a090 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_LoopEffects_ptr_20a1 {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut *mut LoopEffects =
            __split_buffer_pointer_layout_37d5::begin(&raw mut (*this).__map_.base).add(p / 64);
        __deque_iterator_LoopEffects_ptr_20a1::new(
            mp,
            if __split_buffer_pointer_layout_37d5::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<*mut LoopEffects>()
            } else {
                (*mp).add(p % 64)
            },
        )
    }
}

impl deque_bcc4 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_4b3e {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut MaglevGraphBuilder_HandlerTableEntry =
            __split_buffer_pointer_layout_5110::begin(&raw mut (*this).__map_.base).add(p / 64);
        __deque_iterator_4b3e::new(
            mp,
            if __split_buffer_pointer_layout_5110::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<MaglevGraphBuilder_HandlerTableEntry>()
            } else {
                (*mp).add(p % 64)
            },
        )
    }
}

impl __Cr_deque_State_8b705 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_State_State_ptr_4d3b {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut State = __split_buffer_pointer_layout_b04e::begin(&raw mut (*this).__map_.base).add(p / 64);
        __deque_iterator_State_State_ptr_4d3b::new(
            mp,
            if __split_buffer_pointer_layout_b04e::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<State>()
            } else {
                (*mp).add(p % 64)
            },
        )
    }
}

impl deque_CachedScript {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_CachedScript_11ce {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut V8DebuggerAgentImpl_CachedScript =
            __split_buffer_pointer_layout_a1e6::begin(&raw mut (*this).__map_.base).add(p / 5);
        __deque_iterator_CachedScript_11ce::new(
            mp,
            if __split_buffer_pointer_layout_a1e6::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<V8DebuggerAgentImpl_CachedScript>()
            } else {
                (*mp).add(p % 5)
            },
        )
    }
}

impl deque_pair_i32_V8StackTraceId {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __deque_iterator_437e {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *const *mut pair_i32_V8StackTraceId =
            __split_buffer_pointer_layout_d864::begin_const(&raw const (*this).__map_.base).add(p / 12);
        __deque_iterator_437e::new(
            mp,
            if __split_buffer_pointer_layout_d864::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<pair_i32_V8StackTraceId>()
            } else {
                (*mp).add(p % 12)
            },
        )
    }
}

impl deque_pair_Nestability_unique_ptr_Task {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __deque_iterator_eb47 {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *const *mut pair_Nestability_unique_ptr_Task =
            __split_buffer_pointer_layout_7054::begin_const(&raw const (*this).__map_.base).add(p / 32);
        __deque_iterator_eb47::new(
            mp,
            if __split_buffer_pointer_layout_7054::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<pair_Nestability_unique_ptr_Task>()
            } else {
                (*mp).add(p % 32)
            },
        )
    }
}

impl deque_d2bf {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __deque_iterator_f71c {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *const *mut DeoptimizationLiteral =
            __split_buffer_pointer_layout_555e::begin_const(&raw const (*this).__map_.base).add(p / 32);
        __deque_iterator_f71c::new(
            mp,
            if __split_buffer_pointer_layout_555e::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<DeoptimizationLiteral>()
            } else {
                (*mp).add(p % 32)
            },
        )
    }
}

impl deque_HeapEntry {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __deque_iterator_HeapEntry_feb1 {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *const *mut HeapEntry =
            __split_buffer_pointer_layout_8038::begin_const(&raw const (*this).__map_.base).add(p / 12);
        __deque_iterator_HeapEntry_feb1::new(
            mp,
            if __split_buffer_pointer_layout_8038::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<HeapEntry>()
            } else {
                (*mp).add(p % 12)
            },
        )
    }
}

impl deque_pair_Nestability_unique_ptr_Task {
    #[inline]
    pub unsafe fn cbegin(this: *const Self) -> __deque_iterator_eb47 { Self::begin_const(this) }

    #[inline]
    pub unsafe fn cend(this: *const Self) -> __deque_iterator_eb47 { Self::end_const(this) }
}

impl __Cr_deque_State_d032c {
    // capacity:
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_i32 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_i32_RecyclingZoneAllocator_i32 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque___state_i8 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_56e4 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_pair_i32_V8StackTraceId {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_pair_usize_usize {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_pair_Tagged_String__i32 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_pair_Nestability_unique_ptr_Task {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_pair_fn_void_ptr {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_unique_ptr_IdleTask {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_unique_ptr_Task {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_0f0e {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_unique_ptr_DelayedEventBase {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_unique_ptr_V8ConsoleMessage {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_vector_DeserializationUnit {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_usize_2cf9 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_Node {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_SampleInfo {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_d2bf {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_bdaa {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_49b7 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_HeapEntry {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_HeapGraphEdge {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_CompressedEntry_0ded {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_TurbofanCompilationJob_ptr {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_BasicBlock_ptr_10e1 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_LoopStackEntry_c079 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_ExceptionHandler_bb29 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_IteratorsStates_9124 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_DFSStackEntry_fc16 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_aad3 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_NodeState_1aea {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_NodeState_4cfa {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_Node_ptr {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_Node_ptr_4d47 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_NodeState_f858 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_RpoNumber_4d12 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_OpIndex_0940 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_SnapshotData_afd0 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_SnapshotData_7069 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_SnapshotData_a200 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_SnapshotData_c65f {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_SnapshotData_bcc7 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_SnapshotData_50f3 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_SnapshotData_881b {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_SnapshotData_46ac {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_SnapshotData_e104 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_SnapshotData_5019 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_SnapshotData_be82 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_6134 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_e3a6 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_d88b {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_180c {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_b10c {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_d7d8 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_93ed {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_d498 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_5871 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_3aec {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_536b {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_RegisterInfo_ptr_b783 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_LoopEffects_ptr_a090 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_bcc4 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl __Cr_deque_State_8b705 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_CachedScript {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl __Cr_deque_State_d032c {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_i32 {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_i32_RecyclingZoneAllocator_i32 {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_isize {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque___state_i8 {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_56e4 {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_pair_i32_V8StackTraceId {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_pair_usize_usize {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_pair_Tagged_String__i32 {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_pair_Nestability_unique_ptr_Task {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_pair_fn_void_ptr {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_unique_ptr_IdleTask {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_unique_ptr_Task {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_0f0e {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_unique_ptr_DelayedEventBase {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_unique_ptr_V8ConsoleMessage {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_vector_DeserializationUnit {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_usize_2cf9 {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_Node {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_SampleInfo {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_d2bf {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_bdaa {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_49b7 {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_HeapEntry {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_HeapGraphEdge {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_CompressedEntry_0ded {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_TurbofanCompilationJob_ptr {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_BasicBlock_ptr_10e1 {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_LoopStackEntry_c079 {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_ExceptionHandler_bb29 {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_IteratorsStates_9124 {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_DFSStackEntry_fc16 {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_aad3 {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_NodeState_1aea {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_NodeState_4cfa {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_Node_ptr {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_Node_ptr_4d47 {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_NodeState_f858 {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_RpoNumber_4d12 {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_OpIndex_0940 {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_SnapshotData_afd0 {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_SnapshotData_7069 {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_SnapshotData_a200 {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_SnapshotData_c65f {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_SnapshotData_bcc7 {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_SnapshotData_50f3 {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_SnapshotData_881b {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_SnapshotData_46ac {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_SnapshotData_e104 {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_SnapshotData_5019 {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_SnapshotData_be82 {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_6134 {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_e3a6 {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_d88b {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_180c {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_b10c {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_d7d8 {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_93ed {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_d498 {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_5871 {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_3aec {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_536b {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_RegisterInfo_ptr_b783 {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_LoopEffects_ptr_a090 {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_bcc4 {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __Cr_deque_State_8b705 {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_CachedScript {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __Cr_deque_State_d032c {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_i32 {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_i32_RecyclingZoneAllocator_i32 {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque___state_i8 {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_56e4 {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_pair_i32_V8StackTraceId {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_pair_usize_usize {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_pair_Tagged_String__i32 {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_pair_Nestability_unique_ptr_Task {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_pair_fn_void_ptr {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_unique_ptr_IdleTask {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_unique_ptr_Task {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_0f0e {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_unique_ptr_DelayedEventBase {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_unique_ptr_V8ConsoleMessage {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_vector_DeserializationUnit {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_usize_2cf9 {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_Node {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_SampleInfo {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_d2bf {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_bdaa {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_49b7 {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_HeapEntry {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_HeapGraphEdge {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_CompressedEntry_0ded {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_TurbofanCompilationJob_ptr {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_BasicBlock_ptr_10e1 {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_LoopStackEntry_c079 {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_ExceptionHandler_bb29 {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_IteratorsStates_9124 {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_DFSStackEntry_fc16 {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_aad3 {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_NodeState_1aea {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_NodeState_4cfa {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_Node_ptr {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_Node_ptr_4d47 {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_NodeState_f858 {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_RpoNumber_4d12 {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_OpIndex_0940 {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_SnapshotData_afd0 {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_SnapshotData_7069 {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_SnapshotData_a200 {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_SnapshotData_c65f {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_SnapshotData_bcc7 {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_SnapshotData_50f3 {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_SnapshotData_881b {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_SnapshotData_46ac {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_SnapshotData_e104 {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_SnapshotData_5019 {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_SnapshotData_be82 {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_6134 {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_e3a6 {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_d88b {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_180c {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_b10c {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_d7d8 {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_93ed {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_d498 {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_5871 {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_3aec {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_536b {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_RegisterInfo_ptr_b783 {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_LoopEffects_ptr_a090 {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_bcc4 {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl __Cr_deque_State_8b705 {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_CachedScript {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl __Cr_deque_State_d032c {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_i32 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_i32_RecyclingZoneAllocator_i32 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque___state_i8 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_56e4 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_pair_i32_V8StackTraceId {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_pair_usize_usize {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_pair_Tagged_String__i32 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_pair_Nestability_unique_ptr_Task {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_pair_fn_void_ptr {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_unique_ptr_IdleTask {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_unique_ptr_Task {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_0f0e {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_unique_ptr_DelayedEventBase {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_unique_ptr_V8ConsoleMessage {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_vector_DeserializationUnit {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_usize_2cf9 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_Node {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_SampleInfo {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_bdaa {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_HeapEntry {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_TurbofanCompilationJob_ptr {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_BasicBlock_ptr_10e1 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_LoopStackEntry_c079 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_ExceptionHandler_bb29 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_IteratorsStates_9124 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_DFSStackEntry_fc16 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_NodeState_1aea {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_NodeState_4cfa {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_Node_ptr {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_Node_ptr_4d47 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_NodeState_f858 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_RpoNumber_4d12 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_OpIndex_0940 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_SnapshotData_afd0 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_SnapshotData_7069 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_SnapshotData_a200 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_SnapshotData_c65f {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_SnapshotData_bcc7 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_SnapshotData_50f3 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_SnapshotData_881b {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_SnapshotData_46ac {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_SnapshotData_e104 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_SnapshotData_5019 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_SnapshotData_be82 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_LoopEffects_ptr_a090 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_bcc4 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl __Cr_deque_State_8b705 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_CachedScript {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_pair_Tagged_String__i32 {
    #[inline]
    pub unsafe fn __recommend_blocks(__n: usize) -> usize { (__n / 32).wrapping_add((__n % 32 != 0) as usize) }
}

impl __Cr_deque_State_d032c {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_52cc::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_52cc::size(&raw const (*this).__map_.base).wrapping_mul(32).wrapping_sub(1)
        }
    }
}

impl deque_i32 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_b97a::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_b97a::size(&raw const (*this).__map_.base).wrapping_mul(128).wrapping_sub(1)
        }
    }
}

impl deque_i32_RecyclingZoneAllocator_i32 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_aa93::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_aa93::size(&raw const (*this).__map_.base).wrapping_mul(128).wrapping_sub(1)
        }
    }
}

impl deque___state_i8 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_87d5::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_87d5::size(&raw const (*this).__map_.base).wrapping_mul(5).wrapping_sub(1)
        }
    }
}

impl deque_56e4 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_777b::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_777b::size(&raw const (*this).__map_.base).wrapping_mul(32).wrapping_sub(1)
        }
    }
}

impl deque_pair_i32_V8StackTraceId {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_d864::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_d864::size(&raw const (*this).__map_.base).wrapping_mul(12).wrapping_sub(1)
        }
    }
}

impl deque_pair_usize_usize {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_92ad::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_92ad::size(&raw const (*this).__map_.base).wrapping_mul(32).wrapping_sub(1)
        }
    }
}

impl deque_pair_Tagged_String__i32 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_35c8::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_35c8::size(&raw const (*this).__map_.base).wrapping_mul(32).wrapping_sub(1)
        }
    }
}

impl deque_pair_Nestability_unique_ptr_Task {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_7054::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_7054::size(&raw const (*this).__map_.base).wrapping_mul(32).wrapping_sub(1)
        }
    }
}

impl deque_pair_fn_void_ptr {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_ec4b::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_ec4b::size(&raw const (*this).__map_.base).wrapping_mul(32).wrapping_sub(1)
        }
    }
}

impl deque_unique_ptr_IdleTask {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_9a46::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_9a46::size(&raw const (*this).__map_.base).wrapping_mul(64).wrapping_sub(1)
        }
    }
}

impl deque_unique_ptr_Task {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_650e::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_650e::size(&raw const (*this).__map_.base).wrapping_mul(64).wrapping_sub(1)
        }
    }
}

impl deque_0f0e {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_2eb2::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_2eb2::size(&raw const (*this).__map_.base).wrapping_mul(64).wrapping_sub(1)
        }
    }
}

impl deque_unique_ptr_DelayedEventBase {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_c799::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_c799::size(&raw const (*this).__map_.base).wrapping_mul(64).wrapping_sub(1)
        }
    }
}

impl deque_unique_ptr_V8ConsoleMessage {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_30a0::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_30a0::size(&raw const (*this).__map_.base).wrapping_mul(64).wrapping_sub(1)
        }
    }
}

impl deque_vector_DeserializationUnit {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_7c18::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_7c18::size(&raw const (*this).__map_.base).wrapping_mul(21).wrapping_sub(1)
        }
    }
}

impl deque_usize_2cf9 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_6df9::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_6df9::size(&raw const (*this).__map_.base).wrapping_mul(64).wrapping_sub(1)
        }
    }
}

impl deque_Node {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_f0b3::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_f0b3::size(&raw const (*this).__map_.base).wrapping_mul(5).wrapping_sub(1)
        }
    }
}

impl deque_SampleInfo {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_22b6::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_22b6::size(&raw const (*this).__map_.base).wrapping_mul(9).wrapping_sub(1)
        }
    }
}

impl deque_d2bf {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_555e::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_555e::size(&raw const (*this).__map_.base).wrapping_mul(32).wrapping_sub(1)
        }
    }
}

impl deque_bdaa {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_1eb4::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_1eb4::size(&raw const (*this).__map_.base).wrapping_mul(64).wrapping_sub(1)
        }
    }
}

impl deque_49b7 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_bc2d::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_bc2d::size(&raw const (*this).__map_.base).wrapping_mul(64).wrapping_sub(1)
        }
    }
}

impl deque_HeapEntry {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_8038::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_8038::size(&raw const (*this).__map_.base).wrapping_mul(12).wrapping_sub(1)
        }
    }
}

impl deque_HeapGraphEdge {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_24ef::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_24ef::size(&raw const (*this).__map_.base).wrapping_mul(21).wrapping_sub(1)
        }
    }
}

impl deque_CompressedEntry_0ded {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_8327::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_8327::size(&raw const (*this).__map_.base).wrapping_mul(16).wrapping_sub(1)
        }
    }
}

impl deque_TurbofanCompilationJob_ptr {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_b1ab::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_b1ab::size(&raw const (*this).__map_.base).wrapping_mul(64).wrapping_sub(1)
        }
    }
}

impl deque_BasicBlock_ptr_10e1 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_1c3d::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_1c3d::size(&raw const (*this).__map_.base).wrapping_mul(64).wrapping_sub(1)
        }
    }
}

impl deque_LoopStackEntry_c079 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_4467::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_4467::size(&raw const (*this).__map_.base).wrapping_mul(64).wrapping_sub(1)
        }
    }
}

impl deque_ExceptionHandler_bb29 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_9dce::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_9dce::size(&raw const (*this).__map_.base).wrapping_mul(32).wrapping_sub(1)
        }
    }
}

impl deque_IteratorsStates_9124 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_b9f3::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_b9f3::size(&raw const (*this).__map_.base).wrapping_mul(12).wrapping_sub(1)
        }
    }
}

impl deque_DFSStackEntry_fc16 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_f99e::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_f99e::size(&raw const (*this).__map_.base).wrapping_mul(9).wrapping_sub(1)
        }
    }
}

impl deque_aad3 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_b7a4::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_b7a4::size(&raw const (*this).__map_.base).wrapping_mul(64).wrapping_sub(1)
        }
    }
}

impl deque_NodeState_1aea {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_be9e::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_be9e::size(&raw const (*this).__map_.base).wrapping_mul(32).wrapping_sub(1)
        }
    }
}

impl deque_NodeState_4cfa {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_a571::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_a571::size(&raw const (*this).__map_.base).wrapping_mul(32).wrapping_sub(1)
        }
    }
}

impl deque_Node_ptr {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_a3f4::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_a3f4::size(&raw const (*this).__map_.base).wrapping_mul(64).wrapping_sub(1)
        }
    }
}

impl deque_Node_ptr_4d47 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_1e5d::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_1e5d::size(&raw const (*this).__map_.base).wrapping_mul(64).wrapping_sub(1)
        }
    }
}

impl deque_NodeState_f858 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_f220::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_f220::size(&raw const (*this).__map_.base).wrapping_mul(32).wrapping_sub(1)
        }
    }
}

impl deque_RpoNumber_4d12 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_e51c::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_e51c::size(&raw const (*this).__map_.base).wrapping_mul(128).wrapping_sub(1)
        }
    }
}

impl deque_OpIndex_0940 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_3f8c::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_3f8c::size(&raw const (*this).__map_.base).wrapping_mul(128).wrapping_sub(1)
        }
    }
}

impl deque_SnapshotData_afd0 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_eed4::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_eed4::size(&raw const (*this).__map_.base).wrapping_mul(16).wrapping_sub(1)
        }
    }
}

impl deque_SnapshotData_7069 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_0e2c::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_0e2c::size(&raw const (*this).__map_.base).wrapping_mul(16).wrapping_sub(1)
        }
    }
}

impl deque_SnapshotData_a200 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_04ae::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_04ae::size(&raw const (*this).__map_.base).wrapping_mul(16).wrapping_sub(1)
        }
    }
}

impl deque_SnapshotData_c65f {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_456d::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_456d::size(&raw const (*this).__map_.base).wrapping_mul(16).wrapping_sub(1)
        }
    }
}

impl deque_SnapshotData_bcc7 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_bc73::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_bc73::size(&raw const (*this).__map_.base).wrapping_mul(16).wrapping_sub(1)
        }
    }
}

impl deque_SnapshotData_50f3 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_e2ba::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_e2ba::size(&raw const (*this).__map_.base).wrapping_mul(16).wrapping_sub(1)
        }
    }
}

impl deque_SnapshotData_881b {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_51dd::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_51dd::size(&raw const (*this).__map_.base).wrapping_mul(16).wrapping_sub(1)
        }
    }
}

impl deque_SnapshotData_46ac {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_f4aa::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_f4aa::size(&raw const (*this).__map_.base).wrapping_mul(16).wrapping_sub(1)
        }
    }
}

impl deque_SnapshotData_e104 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_7f18::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_7f18::size(&raw const (*this).__map_.base).wrapping_mul(16).wrapping_sub(1)
        }
    }
}

impl deque_SnapshotData_5019 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_84dc::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_84dc::size(&raw const (*this).__map_.base).wrapping_mul(16).wrapping_sub(1)
        }
    }
}

impl deque_SnapshotData_be82 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_71f5::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_71f5::size(&raw const (*this).__map_.base).wrapping_mul(16).wrapping_sub(1)
        }
    }
}

impl deque_6134 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_79f4::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_79f4::size(&raw const (*this).__map_.base).wrapping_mul(42).wrapping_sub(1)
        }
    }
}

impl deque_e3a6 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_53a3::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_53a3::size(&raw const (*this).__map_.base).wrapping_mul(32).wrapping_sub(1)
        }
    }
}

impl deque_d88b {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_2171::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_2171::size(&raw const (*this).__map_.base).wrapping_mul(21).wrapping_sub(1)
        }
    }
}

impl deque_180c {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_5280::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_5280::size(&raw const (*this).__map_.base).wrapping_mul(8).wrapping_sub(1)
        }
    }
}

impl deque_b10c {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_e726::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_e726::size(&raw const (*this).__map_.base).wrapping_mul(16).wrapping_sub(1)
        }
    }
}

impl deque_d7d8 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_4230::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_4230::size(&raw const (*this).__map_.base).wrapping_mul(8).wrapping_sub(1)
        }
    }
}

impl deque_93ed {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_1787::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_1787::size(&raw const (*this).__map_.base).wrapping_mul(12).wrapping_sub(1)
        }
    }
}

impl deque_d498 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_c9cb::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_c9cb::size(&raw const (*this).__map_.base).wrapping_mul(16).wrapping_sub(1)
        }
    }
}

impl deque_5871 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_1f4d::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_1f4d::size(&raw const (*this).__map_.base).wrapping_mul(32).wrapping_sub(1)
        }
    }
}

impl deque_3aec {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_583a::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_583a::size(&raw const (*this).__map_.base).wrapping_mul(16).wrapping_sub(1)
        }
    }
}

impl deque_536b {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_fddd::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_fddd::size(&raw const (*this).__map_.base).wrapping_mul(42).wrapping_sub(1)
        }
    }
}

impl deque_RegisterInfo_ptr_b783 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_6f84::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_6f84::size(&raw const (*this).__map_.base).wrapping_mul(64).wrapping_sub(1)
        }
    }
}

impl deque_LoopEffects_ptr_a090 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_37d5::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_37d5::size(&raw const (*this).__map_.base).wrapping_mul(64).wrapping_sub(1)
        }
    }
}

impl deque_bcc4 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_5110::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_5110::size(&raw const (*this).__map_.base).wrapping_mul(64).wrapping_sub(1)
        }
    }
}

impl __Cr_deque_State_8b705 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_b04e::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_b04e::size(&raw const (*this).__map_.base).wrapping_mul(64).wrapping_sub(1)
        }
    }
}

impl deque_CachedScript {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_a1e6::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_a1e6::size(&raw const (*this).__map_.base).wrapping_mul(5).wrapping_sub(1)
        }
    }
}

impl __Cr_deque_State_d032c {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_i32 {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_i32_RecyclingZoneAllocator_i32 {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque___state_i8 {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_56e4 {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_pair_i32_V8StackTraceId {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_pair_usize_usize {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_pair_Tagged_String__i32 {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_pair_Nestability_unique_ptr_Task {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_pair_fn_void_ptr {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_unique_ptr_IdleTask {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_unique_ptr_Task {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_0f0e {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_unique_ptr_DelayedEventBase {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_unique_ptr_V8ConsoleMessage {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_vector_DeserializationUnit {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_usize_2cf9 {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_Node {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_SampleInfo {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_d2bf {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_bdaa {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_49b7 {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_HeapEntry {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_HeapGraphEdge {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_CompressedEntry_0ded {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_TurbofanCompilationJob_ptr {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_BasicBlock_ptr_10e1 {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_LoopStackEntry_c079 {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_ExceptionHandler_bb29 {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_IteratorsStates_9124 {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_DFSStackEntry_fc16 {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_aad3 {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_NodeState_1aea {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_NodeState_4cfa {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_Node_ptr {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_Node_ptr_4d47 {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_NodeState_f858 {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_RpoNumber_4d12 {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_OpIndex_0940 {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_SnapshotData_afd0 {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_SnapshotData_7069 {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_SnapshotData_a200 {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_SnapshotData_c65f {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_SnapshotData_bcc7 {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_SnapshotData_50f3 {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_SnapshotData_881b {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_SnapshotData_46ac {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_SnapshotData_e104 {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_SnapshotData_5019 {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_SnapshotData_be82 {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_6134 {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_e3a6 {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_d88b {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_180c {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_b10c {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_d7d8 {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_93ed {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_d498 {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_5871 {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_3aec {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_536b {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_RegisterInfo_ptr_b783 {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_LoopEffects_ptr_a090 {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_bcc4 {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl __Cr_deque_State_8b705 {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_CachedScript {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_56e4 {
    #[inline]
    pub unsafe fn __front_spare_blocks(this: *const Self) -> usize { Self::__front_spare(this) / 32 }
}

impl deque_pair_i32_V8StackTraceId {
    #[inline]
    pub unsafe fn __front_spare_blocks(this: *const Self) -> usize { Self::__front_spare(this) / 12 }
}

impl deque_pair_usize_usize {
    #[inline]
    pub unsafe fn __front_spare_blocks(this: *const Self) -> usize { Self::__front_spare(this) / 32 }
}

impl deque_pair_Nestability_unique_ptr_Task {
    #[inline]
    pub unsafe fn __front_spare_blocks(this: *const Self) -> usize { Self::__front_spare(this) / 32 }
}

impl deque_pair_fn_void_ptr {
    #[inline]
    pub unsafe fn __front_spare_blocks(this: *const Self) -> usize { Self::__front_spare(this) / 32 }
}

impl deque_unique_ptr_IdleTask {
    #[inline]
    pub unsafe fn __front_spare_blocks(this: *const Self) -> usize { Self::__front_spare(this) / 64 }
}

impl deque_unique_ptr_Task {
    #[inline]
    pub unsafe fn __front_spare_blocks(this: *const Self) -> usize { Self::__front_spare(this) / 64 }
}

impl deque_0f0e {
    #[inline]
    pub unsafe fn __front_spare_blocks(this: *const Self) -> usize { Self::__front_spare(this) / 64 }
}

impl deque_unique_ptr_DelayedEventBase {
    #[inline]
    pub unsafe fn __front_spare_blocks(this: *const Self) -> usize { Self::__front_spare(this) / 64 }
}

impl deque_unique_ptr_V8ConsoleMessage {
    #[inline]
    pub unsafe fn __front_spare_blocks(this: *const Self) -> usize { Self::__front_spare(this) / 64 }
}

impl deque_vector_DeserializationUnit {
    #[inline]
    pub unsafe fn __front_spare_blocks(this: *const Self) -> usize { Self::__front_spare(this) / 21 }
}

impl deque_TurbofanCompilationJob_ptr {
    #[inline]
    pub unsafe fn __front_spare_blocks(this: *const Self) -> usize { Self::__front_spare(this) / 64 }
}

impl deque_BasicBlock_ptr_10e1 {
    #[inline]
    pub unsafe fn __front_spare_blocks(this: *const Self) -> usize { Self::__front_spare(this) / 64 }
}

impl deque_Node_ptr {
    #[inline]
    pub unsafe fn __front_spare_blocks(this: *const Self) -> usize { Self::__front_spare(this) / 64 }
}

impl deque_Node_ptr_4d47 {
    #[inline]
    pub unsafe fn __front_spare_blocks(this: *const Self) -> usize { Self::__front_spare(this) / 64 }
}

impl deque_OpIndex_0940 {
    #[inline]
    pub unsafe fn __front_spare_blocks(this: *const Self) -> usize { Self::__front_spare(this) / 128 }
}

impl deque_CachedScript {
    #[inline]
    pub unsafe fn __front_spare_blocks(this: *const Self) -> usize { Self::__front_spare(this) / 5 }
}

impl __Cr_deque_State_d032c {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_i32 {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_i32_RecyclingZoneAllocator_i32 {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque___state_i8 {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_56e4 {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_pair_i32_V8StackTraceId {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_pair_usize_usize {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_pair_Tagged_String__i32 {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_pair_Nestability_unique_ptr_Task {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_pair_fn_void_ptr {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_unique_ptr_IdleTask {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_unique_ptr_Task {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_0f0e {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_unique_ptr_DelayedEventBase {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_unique_ptr_V8ConsoleMessage {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_vector_DeserializationUnit {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_usize_2cf9 {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_Node {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_SampleInfo {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_d2bf {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_bdaa {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_49b7 {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_HeapEntry {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_HeapGraphEdge {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_CompressedEntry_0ded {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_TurbofanCompilationJob_ptr {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_BasicBlock_ptr_10e1 {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_LoopStackEntry_c079 {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_ExceptionHandler_bb29 {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_IteratorsStates_9124 {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_DFSStackEntry_fc16 {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_aad3 {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_NodeState_1aea {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_NodeState_4cfa {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_Node_ptr {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_Node_ptr_4d47 {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_NodeState_f858 {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_RpoNumber_4d12 {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_OpIndex_0940 {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_SnapshotData_afd0 {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_SnapshotData_7069 {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_SnapshotData_a200 {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_SnapshotData_c65f {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_SnapshotData_bcc7 {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_SnapshotData_50f3 {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_SnapshotData_881b {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_SnapshotData_46ac {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_SnapshotData_e104 {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_SnapshotData_5019 {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_SnapshotData_be82 {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_6134 {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_e3a6 {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_d88b {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_180c {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_b10c {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_d7d8 {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_93ed {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_d498 {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_5871 {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_3aec {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_536b {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_RegisterInfo_ptr_b783 {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_LoopEffects_ptr_a090 {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_bcc4 {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl __Cr_deque_State_8b705 {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_CachedScript {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl __Cr_deque_State_d032c {
    #[inline]
    pub unsafe fn __back_spare_blocks(this: *const Self) -> usize { Self::__back_spare(this) / 32 }
}

impl deque_i32 {
    #[inline]
    pub unsafe fn __back_spare_blocks(this: *const Self) -> usize { Self::__back_spare(this) / 128 }
}

impl deque_i32_RecyclingZoneAllocator_i32 {
    #[inline]
    pub unsafe fn __back_spare_blocks(this: *const Self) -> usize { Self::__back_spare(this) / 128 }
}

impl deque___state_i8 {
    #[inline]
    pub unsafe fn __back_spare_blocks(this: *const Self) -> usize { Self::__back_spare(this) / 5 }
}

impl deque_pair_Tagged_String__i32 {
    #[inline]
    pub unsafe fn __back_spare_blocks(this: *const Self) -> usize { Self::__back_spare(this) / 32 }
}

impl deque_pair_Nestability_unique_ptr_Task {
    #[inline]
    pub unsafe fn __back_spare_blocks(this: *const Self) -> usize { Self::__back_spare(this) / 32 }
}

impl deque_usize_2cf9 {
    #[inline]
    pub unsafe fn __back_spare_blocks(this: *const Self) -> usize { Self::__back_spare(this) / 64 }
}

impl deque_bdaa {
    #[inline]
    pub unsafe fn __back_spare_blocks(this: *const Self) -> usize { Self::__back_spare(this) / 64 }
}

impl deque_TurbofanCompilationJob_ptr {
    #[inline]
    pub unsafe fn __back_spare_blocks(this: *const Self) -> usize { Self::__back_spare(this) / 64 }
}

impl deque_LoopStackEntry_c079 {
    #[inline]
    pub unsafe fn __back_spare_blocks(this: *const Self) -> usize { Self::__back_spare(this) / 64 }
}

impl deque_ExceptionHandler_bb29 {
    #[inline]
    pub unsafe fn __back_spare_blocks(this: *const Self) -> usize { Self::__back_spare(this) / 32 }
}

impl deque_IteratorsStates_9124 {
    #[inline]
    pub unsafe fn __back_spare_blocks(this: *const Self) -> usize { Self::__back_spare(this) / 12 }
}

impl deque_DFSStackEntry_fc16 {
    #[inline]
    pub unsafe fn __back_spare_blocks(this: *const Self) -> usize { Self::__back_spare(this) / 9 }
}

impl deque_NodeState_1aea {
    #[inline]
    pub unsafe fn __back_spare_blocks(this: *const Self) -> usize { Self::__back_spare(this) / 32 }
}

impl deque_NodeState_4cfa {
    #[inline]
    pub unsafe fn __back_spare_blocks(this: *const Self) -> usize { Self::__back_spare(this) / 32 }
}

impl deque_Node_ptr_4d47 {
    #[inline]
    pub unsafe fn __back_spare_blocks(this: *const Self) -> usize { Self::__back_spare(this) / 64 }
}

impl deque_NodeState_f858 {
    #[inline]
    pub unsafe fn __back_spare_blocks(this: *const Self) -> usize { Self::__back_spare(this) / 32 }
}

impl deque_RpoNumber_4d12 {
    #[inline]
    pub unsafe fn __back_spare_blocks(this: *const Self) -> usize { Self::__back_spare(this) / 128 }
}

impl deque_SnapshotData_afd0 {
    #[inline]
    pub unsafe fn __back_spare_blocks(this: *const Self) -> usize { Self::__back_spare(this) / 16 }
}

impl deque_SnapshotData_7069 {
    #[inline]
    pub unsafe fn __back_spare_blocks(this: *const Self) -> usize { Self::__back_spare(this) / 16 }
}

impl deque_SnapshotData_a200 {
    #[inline]
    pub unsafe fn __back_spare_blocks(this: *const Self) -> usize { Self::__back_spare(this) / 16 }
}

impl deque_SnapshotData_c65f {
    #[inline]
    pub unsafe fn __back_spare_blocks(this: *const Self) -> usize { Self::__back_spare(this) / 16 }
}

impl deque_SnapshotData_bcc7 {
    #[inline]
    pub unsafe fn __back_spare_blocks(this: *const Self) -> usize { Self::__back_spare(this) / 16 }
}

impl deque_SnapshotData_50f3 {
    #[inline]
    pub unsafe fn __back_spare_blocks(this: *const Self) -> usize { Self::__back_spare(this) / 16 }
}

impl deque_SnapshotData_881b {
    #[inline]
    pub unsafe fn __back_spare_blocks(this: *const Self) -> usize { Self::__back_spare(this) / 16 }
}

impl deque_SnapshotData_46ac {
    #[inline]
    pub unsafe fn __back_spare_blocks(this: *const Self) -> usize { Self::__back_spare(this) / 16 }
}

impl deque_SnapshotData_e104 {
    #[inline]
    pub unsafe fn __back_spare_blocks(this: *const Self) -> usize { Self::__back_spare(this) / 16 }
}

impl deque_SnapshotData_5019 {
    #[inline]
    pub unsafe fn __back_spare_blocks(this: *const Self) -> usize { Self::__back_spare(this) / 16 }
}

impl deque_SnapshotData_be82 {
    #[inline]
    pub unsafe fn __back_spare_blocks(this: *const Self) -> usize { Self::__back_spare(this) / 16 }
}

impl deque_LoopEffects_ptr_a090 {
    #[inline]
    pub unsafe fn __back_spare_blocks(this: *const Self) -> usize { Self::__back_spare(this) / 64 }
}

impl deque_bcc4 {
    #[inline]
    pub unsafe fn __back_spare_blocks(this: *const Self) -> usize { Self::__back_spare(this) / 64 }
}

impl __Cr_deque_State_8b705 {
    #[inline]
    pub unsafe fn __back_spare_blocks(this: *const Self) -> usize { Self::__back_spare(this) / 64 }
}

impl deque_56e4 {
    #[inline]
    pub unsafe fn __maybe_remove_front_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__front_spare_blocks(this) >= 2 || (!__keep_one && Self::__front_spare_blocks(this) != 0) {
            allocator_traits_6213::deallocate(
                Self::__alloc(this),
                *__split_buffer_fc4a::front(&raw mut (*this).__map_),
                32,
            );
            __split_buffer_fc4a::pop_front(&raw mut (*this).__map_);
            (*this).__start_ = (*this).__start_.wrapping_sub(32);
            return true;
        }
        false
    }
}

impl deque_pair_i32_V8StackTraceId {
    #[inline]
    pub unsafe fn __maybe_remove_front_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__front_spare_blocks(this) >= 2 || (!__keep_one && Self::__front_spare_blocks(this) != 0) {
            allocator_traits_4206::deallocate(
                Self::__alloc(this),
                *__split_buffer_46fe::front(&raw mut (*this).__map_),
                12,
            );
            __split_buffer_46fe::pop_front(&raw mut (*this).__map_);
            (*this).__start_ = (*this).__start_.wrapping_sub(12);
            return true;
        }
        false
    }
}

impl deque_pair_usize_usize {
    #[inline]
    pub unsafe fn __maybe_remove_front_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__front_spare_blocks(this) >= 2 || (!__keep_one && Self::__front_spare_blocks(this) != 0) {
            allocator_traits_allocator_pair_usize_usize::deallocate(
                Self::__alloc(this),
                *__split_buffer_4b9f::front(&raw mut (*this).__map_),
                32,
            );
            __split_buffer_4b9f::pop_front(&raw mut (*this).__map_);
            (*this).__start_ = (*this).__start_.wrapping_sub(32);
            return true;
        }
        false
    }
}

impl deque_pair_Nestability_unique_ptr_Task {
    #[inline]
    pub unsafe fn __maybe_remove_front_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__front_spare_blocks(this) >= 2 || (!__keep_one && Self::__front_spare_blocks(this) != 0) {
            allocator_traits_ca48::deallocate(
                Self::__alloc(this),
                *__split_buffer_9d88::front(&raw mut (*this).__map_),
                32,
            );
            __split_buffer_9d88::pop_front(&raw mut (*this).__map_);
            (*this).__start_ = (*this).__start_.wrapping_sub(32);
            return true;
        }
        false
    }
}

impl deque_pair_fn_void_ptr {
    #[inline]
    pub unsafe fn __maybe_remove_front_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__front_spare_blocks(this) >= 2 || (!__keep_one && Self::__front_spare_blocks(this) != 0) {
            __Cr_allocator_traits_allocator_pair_fn_void_ptr_59f4f::deallocate(
                Self::__alloc(this),
                *__split_buffer_e6cb::front(&raw mut (*this).__map_),
                32,
            );
            __split_buffer_e6cb::pop_front(&raw mut (*this).__map_);
            (*this).__start_ = (*this).__start_.wrapping_sub(32);
            return true;
        }
        false
    }
}

impl deque_unique_ptr_IdleTask {
    #[inline]
    pub unsafe fn __maybe_remove_front_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__front_spare_blocks(this) >= 2 || (!__keep_one && Self::__front_spare_blocks(this) != 0) {
            allocator_traits_allocator_unique_ptr_IdleTask::deallocate(
                Self::__alloc(this),
                *__split_buffer_100a::front(&raw mut (*this).__map_),
                64,
            );
            __split_buffer_100a::pop_front(&raw mut (*this).__map_);
            (*this).__start_ = (*this).__start_.wrapping_sub(64);
            return true;
        }
        false
    }
}

impl deque_unique_ptr_Task {
    #[inline]
    pub unsafe fn __maybe_remove_front_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__front_spare_blocks(this) >= 2 || (!__keep_one && Self::__front_spare_blocks(this) != 0) {
            allocator_traits_allocator_unique_ptr_Task::deallocate(
                Self::__alloc(this),
                *__split_buffer_6380::front(&raw mut (*this).__map_),
                64,
            );
            __split_buffer_6380::pop_front(&raw mut (*this).__map_);
            (*this).__start_ = (*this).__start_.wrapping_sub(64);
            return true;
        }
        false
    }
}

impl deque_0f0e {
    #[inline]
    pub unsafe fn __maybe_remove_front_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__front_spare_blocks(this) >= 2 || (!__keep_one && Self::__front_spare_blocks(this) != 0) {
            allocator_traits_c11d::deallocate(
                Self::__alloc(this),
                *__split_buffer_1a8e::front(&raw mut (*this).__map_),
                64,
            );
            __split_buffer_1a8e::pop_front(&raw mut (*this).__map_);
            (*this).__start_ = (*this).__start_.wrapping_sub(64);
            return true;
        }
        false
    }
}

impl deque_unique_ptr_DelayedEventBase {
    #[inline]
    pub unsafe fn __maybe_remove_front_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__front_spare_blocks(this) >= 2 || (!__keep_one && Self::__front_spare_blocks(this) != 0) {
            allocator_traits_2b48::deallocate(
                Self::__alloc(this),
                *__split_buffer_d258::front(&raw mut (*this).__map_),
                64,
            );
            __split_buffer_d258::pop_front(&raw mut (*this).__map_);
            (*this).__start_ = (*this).__start_.wrapping_sub(64);
            return true;
        }
        false
    }
}

impl deque_unique_ptr_V8ConsoleMessage {
    #[inline]
    pub unsafe fn __maybe_remove_front_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__front_spare_blocks(this) >= 2 || (!__keep_one && Self::__front_spare_blocks(this) != 0) {
            allocator_traits_319e::deallocate(
                Self::__alloc(this),
                *__split_buffer_e572::front(&raw mut (*this).__map_),
                64,
            );
            __split_buffer_e572::pop_front(&raw mut (*this).__map_);
            (*this).__start_ = (*this).__start_.wrapping_sub(64);
            return true;
        }
        false
    }
}

impl deque_vector_DeserializationUnit {
    #[inline]
    pub unsafe fn __maybe_remove_front_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__front_spare_blocks(this) >= 2 || (!__keep_one && Self::__front_spare_blocks(this) != 0) {
            allocator_traits_a53d::deallocate(
                Self::__alloc(this),
                *__split_buffer_d53f::front(&raw mut (*this).__map_),
                21,
            );
            __split_buffer_d53f::pop_front(&raw mut (*this).__map_);
            (*this).__start_ = (*this).__start_.wrapping_sub(21);
            return true;
        }
        false
    }
}

impl deque_TurbofanCompilationJob_ptr {
    #[inline]
    pub unsafe fn __maybe_remove_front_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__front_spare_blocks(this) >= 2 || (!__keep_one && Self::__front_spare_blocks(this) != 0) {
            allocator_traits_cd8a::deallocate(
                Self::__alloc(this),
                *__split_buffer_0893::front(&raw mut (*this).__map_),
                64,
            );
            __split_buffer_0893::pop_front(&raw mut (*this).__map_);
            (*this).__start_ = (*this).__start_.wrapping_sub(64);
            return true;
        }
        false
    }
}

impl deque_BasicBlock_ptr_10e1 {
    #[inline]
    pub unsafe fn __maybe_remove_front_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__front_spare_blocks(this) >= 2 || (!__keep_one && Self::__front_spare_blocks(this) != 0) {
            allocator_traits_4621::deallocate(
                Self::__alloc(this),
                *__split_buffer_47f9::front(&raw mut (*this).__map_),
                64,
            );
            __split_buffer_47f9::pop_front(&raw mut (*this).__map_);
            (*this).__start_ = (*this).__start_.wrapping_sub(64);
            return true;
        }
        false
    }
}

impl deque_Node_ptr {
    #[inline]
    pub unsafe fn __maybe_remove_front_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__front_spare_blocks(this) >= 2 || (!__keep_one && Self::__front_spare_blocks(this) != 0) {
            __Cr_allocator_traits_allocator_Node_ptr_8c314::deallocate(
                Self::__alloc(this),
                *__split_buffer_Node_ptr_ptr_ac34::front(&raw mut (*this).__map_),
                64,
            );
            __split_buffer_Node_ptr_ptr_ac34::pop_front(&raw mut (*this).__map_);
            (*this).__start_ = (*this).__start_.wrapping_sub(64);
            return true;
        }
        false
    }
}

impl deque_Node_ptr_4d47 {
    #[inline]
    pub unsafe fn __maybe_remove_front_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__front_spare_blocks(this) >= 2 || (!__keep_one && Self::__front_spare_blocks(this) != 0) {
            allocator_traits_RecyclingZoneAllocator_Node_ptr::deallocate(
                Self::__alloc(this),
                *__split_buffer_Node_ptr_ptr_0258::front(&raw mut (*this).__map_),
                64,
            );
            __split_buffer_Node_ptr_ptr_0258::pop_front(&raw mut (*this).__map_);
            (*this).__start_ = (*this).__start_.wrapping_sub(64);
            return true;
        }
        false
    }
}

impl deque_OpIndex_0940 {
    #[inline]
    pub unsafe fn __maybe_remove_front_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__front_spare_blocks(this) >= 2 || (!__keep_one && Self::__front_spare_blocks(this) != 0) {
            allocator_traits_RecyclingZoneAllocator_OpIndex::deallocate(
                Self::__alloc(this),
                *__split_buffer_OpIndex_ptr_6958::front(&raw mut (*this).__map_),
                128,
            );
            __split_buffer_OpIndex_ptr_6958::pop_front(&raw mut (*this).__map_);
            (*this).__start_ = (*this).__start_.wrapping_sub(128);
            return true;
        }
        false
    }
}

impl deque_CachedScript {
    #[inline]
    pub unsafe fn __maybe_remove_front_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__front_spare_blocks(this) >= 2 || (!__keep_one && Self::__front_spare_blocks(this) != 0) {
            allocator_traits_allocator_CachedScript::deallocate(
                Self::__alloc(this),
                *__split_buffer_CachedScript_ptr_eda2::front(&raw mut (*this).__map_),
                5,
            );
            __split_buffer_CachedScript_ptr_eda2::pop_front(&raw mut (*this).__map_);
            (*this).__start_ = (*this).__start_.wrapping_sub(5);
            return true;
        }
        false
    }
}

impl __Cr_deque_State_d032c {
    #[inline]
    pub unsafe fn __maybe_remove_back_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__back_spare_blocks(this) >= 2 || (!__keep_one && Self::__back_spare_blocks(this) != 0) {
            __Cr_allocator_traits_allocator_State_19e6e::deallocate(
                Self::__alloc(this),
                *__split_buffer_pointer_layout_52cc::back(&raw mut (*this).__map_.base),
                32,
            );
            __split_buffer_State_ptr_3c27::pop_back(&raw mut (*this).__map_);
            return true;
        }
        false
    }
}

impl deque_i32 {
    #[inline]
    pub unsafe fn __maybe_remove_back_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__back_spare_blocks(this) >= 2 || (!__keep_one && Self::__back_spare_blocks(this) != 0) {
            allocator_traits_allocator_i32::deallocate(
                Self::__alloc(this),
                *__split_buffer_pointer_layout_b97a::back(&raw mut (*this).__map_.base),
                128,
            );
            __split_buffer_i32_ptr_8d4e::pop_back(&raw mut (*this).__map_);
            return true;
        }
        false
    }
}

impl deque_i32_RecyclingZoneAllocator_i32 {
    #[inline]
    pub unsafe fn __maybe_remove_back_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__back_spare_blocks(this) >= 2 || (!__keep_one && Self::__back_spare_blocks(this) != 0) {
            allocator_traits_RecyclingZoneAllocator_i32::deallocate(
                Self::__alloc(this),
                *__split_buffer_pointer_layout_aa93::back(&raw mut (*this).__map_.base),
                128,
            );
            __split_buffer_i32_ptr_1938::pop_back(&raw mut (*this).__map_);
            return true;
        }
        false
    }
}

impl deque___state_i8 {
    #[inline]
    pub unsafe fn __maybe_remove_back_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__back_spare_blocks(this) >= 2 || (!__keep_one && Self::__back_spare_blocks(this) != 0) {
            allocator_traits_allocator___state_i8::deallocate(
                Self::__alloc(this),
                *__split_buffer_pointer_layout_87d5::back(&raw mut (*this).__map_.base),
                5,
            );
            __split_buffer___state_i8_ptr_c319::pop_back(&raw mut (*this).__map_);
            return true;
        }
        false
    }
}

impl deque_pair_Tagged_String__i32 {
    #[inline]
    pub unsafe fn __maybe_remove_back_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__back_spare_blocks(this) >= 2 || (!__keep_one && Self::__back_spare_blocks(this) != 0) {
            allocator_traits_3d40::deallocate(
                Self::__alloc(this),
                *__split_buffer_pointer_layout_35c8::back(&raw mut (*this).__map_.base),
                32,
            );
            __split_buffer_4b14::pop_back(&raw mut (*this).__map_);
            return true;
        }
        false
    }
}

impl deque_pair_Nestability_unique_ptr_Task {
    #[inline]
    pub unsafe fn __maybe_remove_back_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__back_spare_blocks(this) >= 2 || (!__keep_one && Self::__back_spare_blocks(this) != 0) {
            allocator_traits_ca48::deallocate(
                Self::__alloc(this),
                *__split_buffer_pointer_layout_7054::back(&raw mut (*this).__map_.base),
                32,
            );
            __split_buffer_9d88::pop_back(&raw mut (*this).__map_);
            return true;
        }
        false
    }
}

impl deque_usize_2cf9 {
    #[inline]
    pub unsafe fn __maybe_remove_back_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__back_spare_blocks(this) >= 2 || (!__keep_one && Self::__back_spare_blocks(this) != 0) {
            allocator_traits_RecyclingZoneAllocator_usize::deallocate(
                Self::__alloc(this),
                *__split_buffer_pointer_layout_6df9::back(&raw mut (*this).__map_.base),
                64,
            );
            __split_buffer_usize_ptr_67df::pop_back(&raw mut (*this).__map_);
            return true;
        }
        false
    }
}

impl deque_bdaa {
    #[inline]
    pub unsafe fn __maybe_remove_back_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__back_spare_blocks(this) >= 2 || (!__keep_one && Self::__back_spare_blocks(this) != 0) {
            allocator_traits_b058::deallocate(
                Self::__alloc(this),
                *__split_buffer_pointer_layout_1eb4::back(&raw mut (*this).__map_.base),
                64,
            );
            __split_buffer_9c99::pop_back(&raw mut (*this).__map_);
            return true;
        }
        false
    }
}

impl deque_TurbofanCompilationJob_ptr {
    #[inline]
    pub unsafe fn __maybe_remove_back_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__back_spare_blocks(this) >= 2 || (!__keep_one && Self::__back_spare_blocks(this) != 0) {
            allocator_traits_cd8a::deallocate(
                Self::__alloc(this),
                *__split_buffer_pointer_layout_b1ab::back(&raw mut (*this).__map_.base),
                64,
            );
            __split_buffer_0893::pop_back(&raw mut (*this).__map_);
            return true;
        }
        false
    }
}

impl deque_LoopStackEntry_c079 {
    #[inline]
    pub unsafe fn __maybe_remove_back_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__back_spare_blocks(this) >= 2 || (!__keep_one && Self::__back_spare_blocks(this) != 0) {
            allocator_traits_55c9::deallocate(
                Self::__alloc(this),
                *__split_buffer_pointer_layout_4467::back(&raw mut (*this).__map_.base),
                64,
            );
            __split_buffer_3d08::pop_back(&raw mut (*this).__map_);
            return true;
        }
        false
    }
}

impl deque_ExceptionHandler_bb29 {
    #[inline]
    pub unsafe fn __maybe_remove_back_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__back_spare_blocks(this) >= 2 || (!__keep_one && Self::__back_spare_blocks(this) != 0) {
            allocator_traits_8ab7::deallocate(
                Self::__alloc(this),
                *__split_buffer_pointer_layout_9dce::back(&raw mut (*this).__map_.base),
                32,
            );
            __split_buffer_e853::pop_back(&raw mut (*this).__map_);
            return true;
        }
        false
    }
}

impl deque_IteratorsStates_9124 {
    #[inline]
    pub unsafe fn __maybe_remove_back_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__back_spare_blocks(this) >= 2 || (!__keep_one && Self::__back_spare_blocks(this) != 0) {
            allocator_traits_3414::deallocate(
                Self::__alloc(this),
                *__split_buffer_pointer_layout_b9f3::back(&raw mut (*this).__map_.base),
                12,
            );
            __split_buffer_e74c::pop_back(&raw mut (*this).__map_);
            return true;
        }
        false
    }
}

impl deque_DFSStackEntry_fc16 {
    #[inline]
    pub unsafe fn __maybe_remove_back_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__back_spare_blocks(this) >= 2 || (!__keep_one && Self::__back_spare_blocks(this) != 0) {
            allocator_traits_9b75::deallocate(
                Self::__alloc(this),
                *__split_buffer_pointer_layout_f99e::back(&raw mut (*this).__map_.base),
                9,
            );
            __split_buffer_64ef::pop_back(&raw mut (*this).__map_);
            return true;
        }
        false
    }
}

impl deque_NodeState_1aea {
    #[inline]
    pub unsafe fn __maybe_remove_back_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__back_spare_blocks(this) >= 2 || (!__keep_one && Self::__back_spare_blocks(this) != 0) {
            __Cr_allocator_traits_RecyclingZoneAllocator_NodeState_2385f::deallocate(
                Self::__alloc(this),
                *__split_buffer_pointer_layout_be9e::back(&raw mut (*this).__map_.base),
                32,
            );
            __split_buffer_NodeState_ptr_5ec3::pop_back(&raw mut (*this).__map_);
            return true;
        }
        false
    }
}

impl deque_NodeState_4cfa {
    #[inline]
    pub unsafe fn __maybe_remove_back_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__back_spare_blocks(this) >= 2 || (!__keep_one && Self::__back_spare_blocks(this) != 0) {
            __Cr_allocator_traits_RecyclingZoneAllocator_NodeState_4c83d::deallocate(
                Self::__alloc(this),
                *__split_buffer_pointer_layout_a571::back(&raw mut (*this).__map_.base),
                32,
            );
            __split_buffer_NodeState_ptr_145e::pop_back(&raw mut (*this).__map_);
            return true;
        }
        false
    }
}

impl deque_Node_ptr_4d47 {
    #[inline]
    pub unsafe fn __maybe_remove_back_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__back_spare_blocks(this) >= 2 || (!__keep_one && Self::__back_spare_blocks(this) != 0) {
            allocator_traits_RecyclingZoneAllocator_Node_ptr::deallocate(
                Self::__alloc(this),
                *__split_buffer_pointer_layout_1e5d::back(&raw mut (*this).__map_.base),
                64,
            );
            __split_buffer_Node_ptr_ptr_0258::pop_back(&raw mut (*this).__map_);
            return true;
        }
        false
    }
}

impl deque_NodeState_f858 {
    #[inline]
    pub unsafe fn __maybe_remove_back_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__back_spare_blocks(this) >= 2 || (!__keep_one && Self::__back_spare_blocks(this) != 0) {
            __Cr_allocator_traits_RecyclingZoneAllocator_NodeState_2764a::deallocate(
                Self::__alloc(this),
                *__split_buffer_pointer_layout_f220::back(&raw mut (*this).__map_.base),
                32,
            );
            __split_buffer_NodeState_ptr_ddc8::pop_back(&raw mut (*this).__map_);
            return true;
        }
        false
    }
}

impl deque_RpoNumber_4d12 {
    #[inline]
    pub unsafe fn __maybe_remove_back_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__back_spare_blocks(this) >= 2 || (!__keep_one && Self::__back_spare_blocks(this) != 0) {
            allocator_traits_RecyclingZoneAllocator_RpoNumber::deallocate(
                Self::__alloc(this),
                *__split_buffer_pointer_layout_e51c::back(&raw mut (*this).__map_.base),
                128,
            );
            __split_buffer_RpoNumber_ptr_736d::pop_back(&raw mut (*this).__map_);
            return true;
        }
        false
    }
}

impl deque_SnapshotData_afd0 {
    #[inline]
    pub unsafe fn __maybe_remove_back_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__back_spare_blocks(this) >= 2 || (!__keep_one && Self::__back_spare_blocks(this) != 0) {
            allocator_traits_9439::deallocate(
                Self::__alloc(this),
                *__split_buffer_pointer_layout_eed4::back(&raw mut (*this).__map_.base),
                16,
            );
            __split_buffer_SnapshotData_ptr_b84f::pop_back(&raw mut (*this).__map_);
            return true;
        }
        false
    }
}

impl deque_SnapshotData_7069 {
    #[inline]
    pub unsafe fn __maybe_remove_back_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__back_spare_blocks(this) >= 2 || (!__keep_one && Self::__back_spare_blocks(this) != 0) {
            allocator_traits_1ac4::deallocate(
                Self::__alloc(this),
                *__split_buffer_pointer_layout_0e2c::back(&raw mut (*this).__map_.base),
                16,
            );
            __split_buffer_SnapshotData_ptr_a8cb::pop_back(&raw mut (*this).__map_);
            return true;
        }
        false
    }
}

impl deque_SnapshotData_a200 {
    #[inline]
    pub unsafe fn __maybe_remove_back_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__back_spare_blocks(this) >= 2 || (!__keep_one && Self::__back_spare_blocks(this) != 0) {
            allocator_traits_077e::deallocate(
                Self::__alloc(this),
                *__split_buffer_pointer_layout_04ae::back(&raw mut (*this).__map_.base),
                16,
            );
            __split_buffer_SnapshotData_ptr_0346::pop_back(&raw mut (*this).__map_);
            return true;
        }
        false
    }
}

impl deque_SnapshotData_c65f {
    #[inline]
    pub unsafe fn __maybe_remove_back_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__back_spare_blocks(this) >= 2 || (!__keep_one && Self::__back_spare_blocks(this) != 0) {
            allocator_traits_0d5d::deallocate(
                Self::__alloc(this),
                *__split_buffer_pointer_layout_456d::back(&raw mut (*this).__map_.base),
                16,
            );
            __split_buffer_SnapshotData_ptr_2f62::pop_back(&raw mut (*this).__map_);
            return true;
        }
        false
    }
}

impl deque_SnapshotData_bcc7 {
    #[inline]
    pub unsafe fn __maybe_remove_back_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__back_spare_blocks(this) >= 2 || (!__keep_one && Self::__back_spare_blocks(this) != 0) {
            allocator_traits_7f3a::deallocate(
                Self::__alloc(this),
                *__split_buffer_pointer_layout_bc73::back(&raw mut (*this).__map_.base),
                16,
            );
            __split_buffer_SnapshotData_ptr_f82f::pop_back(&raw mut (*this).__map_);
            return true;
        }
        false
    }
}

impl deque_SnapshotData_50f3 {
    #[inline]
    pub unsafe fn __maybe_remove_back_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__back_spare_blocks(this) >= 2 || (!__keep_one && Self::__back_spare_blocks(this) != 0) {
            allocator_traits_02da::deallocate(
                Self::__alloc(this),
                *__split_buffer_pointer_layout_e2ba::back(&raw mut (*this).__map_.base),
                16,
            );
            __split_buffer_SnapshotData_ptr_63be::pop_back(&raw mut (*this).__map_);
            return true;
        }
        false
    }
}

impl deque_SnapshotData_881b {
    #[inline]
    pub unsafe fn __maybe_remove_back_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__back_spare_blocks(this) >= 2 || (!__keep_one && Self::__back_spare_blocks(this) != 0) {
            allocator_traits_47f2::deallocate(
                Self::__alloc(this),
                *__split_buffer_pointer_layout_51dd::back(&raw mut (*this).__map_.base),
                16,
            );
            __split_buffer_SnapshotData_ptr_5413::pop_back(&raw mut (*this).__map_);
            return true;
        }
        false
    }
}

impl deque_SnapshotData_46ac {
    #[inline]
    pub unsafe fn __maybe_remove_back_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__back_spare_blocks(this) >= 2 || (!__keep_one && Self::__back_spare_blocks(this) != 0) {
            allocator_traits_9367::deallocate(
                Self::__alloc(this),
                *__split_buffer_pointer_layout_f4aa::back(&raw mut (*this).__map_.base),
                16,
            );
            __split_buffer_SnapshotData_ptr_b219::pop_back(&raw mut (*this).__map_);
            return true;
        }
        false
    }
}

impl deque_SnapshotData_e104 {
    #[inline]
    pub unsafe fn __maybe_remove_back_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__back_spare_blocks(this) >= 2 || (!__keep_one && Self::__back_spare_blocks(this) != 0) {
            allocator_traits_1574::deallocate(
                Self::__alloc(this),
                *__split_buffer_pointer_layout_7f18::back(&raw mut (*this).__map_.base),
                16,
            );
            __split_buffer_SnapshotData_ptr_0cc3::pop_back(&raw mut (*this).__map_);
            return true;
        }
        false
    }
}

impl deque_SnapshotData_5019 {
    #[inline]
    pub unsafe fn __maybe_remove_back_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__back_spare_blocks(this) >= 2 || (!__keep_one && Self::__back_spare_blocks(this) != 0) {
            allocator_traits_8bd2::deallocate(
                Self::__alloc(this),
                *__split_buffer_pointer_layout_84dc::back(&raw mut (*this).__map_.base),
                16,
            );
            __split_buffer_SnapshotData_ptr_601f::pop_back(&raw mut (*this).__map_);
            return true;
        }
        false
    }
}

impl deque_SnapshotData_be82 {
    #[inline]
    pub unsafe fn __maybe_remove_back_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__back_spare_blocks(this) >= 2 || (!__keep_one && Self::__back_spare_blocks(this) != 0) {
            allocator_traits_dbb2::deallocate(
                Self::__alloc(this),
                *__split_buffer_pointer_layout_71f5::back(&raw mut (*this).__map_.base),
                16,
            );
            __split_buffer_SnapshotData_ptr_4044::pop_back(&raw mut (*this).__map_);
            return true;
        }
        false
    }
}

impl deque_LoopEffects_ptr_a090 {
    #[inline]
    pub unsafe fn __maybe_remove_back_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__back_spare_blocks(this) >= 2 || (!__keep_one && Self::__back_spare_blocks(this) != 0) {
            allocator_traits_61fb::deallocate(
                Self::__alloc(this),
                *__split_buffer_pointer_layout_37d5::back(&raw mut (*this).__map_.base),
                64,
            );
            __split_buffer_f7d2::pop_back(&raw mut (*this).__map_);
            return true;
        }
        false
    }
}

impl deque_bcc4 {
    #[inline]
    pub unsafe fn __maybe_remove_back_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__back_spare_blocks(this) >= 2 || (!__keep_one && Self::__back_spare_blocks(this) != 0) {
            allocator_traits_dd0b::deallocate(
                Self::__alloc(this),
                *__split_buffer_pointer_layout_5110::back(&raw mut (*this).__map_.base),
                64,
            );
            __split_buffer_52f6::pop_back(&raw mut (*this).__map_);
            return true;
        }
        false
    }
}

impl __Cr_deque_State_8b705 {
    #[inline]
    pub unsafe fn __maybe_remove_back_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__back_spare_blocks(this) >= 2 || (!__keep_one && Self::__back_spare_blocks(this) != 0) {
            __Cr_allocator_traits_allocator_State_59a1e::deallocate(
                Self::__alloc(this),
                *__split_buffer_pointer_layout_b04e::back(&raw mut (*this).__map_.base),
                64,
            );
            __split_buffer_State_ptr_be46::pop_back(&raw mut (*this).__map_);
            return true;
        }
        false
    }
}

impl deque_pair_Tagged_String__i32 {
    pub unsafe fn ctor(this: *mut Self, __il: initializer_list_pair_Tagged_String__i32) {
        (*this).__map_ = __split_buffer_4b14::new();
        (*this).__start_ = 0;
        (*this).__size_ = 0;
        Self::__append_a3e2(this, __il.begin(), __il.end());
    }
}

impl deque_i32_RecyclingZoneAllocator_i32 {
    #[inline]
    pub unsafe fn ctor_deque_i32_RecyclingZoneAllocator_i32_ref(this: *mut Self, __c: *mut Self) {
        (*this).__map_ = __split_buffer_i32_ptr_1938::new(&raw mut (*__c).__map_);
        (*this).__start_ = (*__c).__start_;
        (*this).__size_ = (*__c).__size_;
        (*this).__alloc_ = (*__c).__alloc_;
        (*__c).__start_ = 0;
        *Self::__size(__c) = 0;
    }
}

impl deque_56e4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __c: *mut Self) {
        (*this).__map_ = __split_buffer_fc4a::new(&raw mut (*__c).__map_);
        (*this).__start_ = (*__c).__start_;
        (*this).__size_ = (*__c).__size_;
        (*this).__alloc_ = (*__c).__alloc_;
        (*__c).__start_ = 0;
        *Self::__size(__c) = 0;
    }
}

impl deque_pair_Tagged_String__i32 {
    #[inline]
    pub unsafe fn new(__c: *mut Self) -> Self {
        let this = Self {
            __map_: __split_buffer_4b14::new___split_buffer_4b14_ref(&raw mut (*__c).__map_),
            __start_: (*__c).__start_,
            __size_: (*__c).__size_,
        };
        (*__c).__start_ = 0;
        *Self::__size(__c) = 0;
        this
    }
}

impl deque_usize_2cf9 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __c: *mut Self) {
        (*this).__map_ = __split_buffer_usize_ptr_67df::new(&raw mut (*__c).__map_);
        (*this).__start_ = (*__c).__start_;
        (*this).__size_ = (*__c).__size_;
        (*this).__alloc_ = (*__c).__alloc_;
        (*__c).__start_ = 0;
        *Self::__size(__c) = 0;
    }
}

impl deque_bdaa {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __c: *mut Self) {
        (*this).__map_ = __split_buffer_9c99::new(&raw mut (*__c).__map_);
        (*this).__start_ = (*__c).__start_;
        (*this).__size_ = (*__c).__size_;
        (*this).__alloc_ = (*__c).__alloc_;
        (*__c).__start_ = 0;
        *Self::__size(__c) = 0;
    }
}

impl deque_BasicBlock_ptr_10e1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __c: *mut Self) {
        (*this).__map_ = __split_buffer_47f9::new(&raw mut (*__c).__map_);
        (*this).__start_ = (*__c).__start_;
        (*this).__size_ = (*__c).__size_;
        (*this).__alloc_ = (*__c).__alloc_;
        (*__c).__start_ = 0;
        *Self::__size(__c) = 0;
    }
}

impl deque_LoopStackEntry_c079 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __c: *mut Self) {
        (*this).__map_ = __split_buffer_3d08::new(&raw mut (*__c).__map_);
        (*this).__start_ = (*__c).__start_;
        (*this).__size_ = (*__c).__size_;
        (*this).__alloc_ = (*__c).__alloc_;
        (*__c).__start_ = 0;
        *Self::__size(__c) = 0;
    }
}

impl deque_ExceptionHandler_bb29 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __c: *mut Self) {
        (*this).__map_ = __split_buffer_e853::new(&raw mut (*__c).__map_);
        (*this).__start_ = (*__c).__start_;
        (*this).__size_ = (*__c).__size_;
        (*this).__alloc_ = (*__c).__alloc_;
        (*__c).__start_ = 0;
        *Self::__size(__c) = 0;
    }
}

impl deque_IteratorsStates_9124 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __c: *mut Self) {
        (*this).__map_ = __split_buffer_e74c::new(&raw mut (*__c).__map_);
        (*this).__start_ = (*__c).__start_;
        (*this).__size_ = (*__c).__size_;
        (*this).__alloc_ = (*__c).__alloc_;
        (*__c).__start_ = 0;
        *Self::__size(__c) = 0;
    }
}

impl deque_DFSStackEntry_fc16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __c: *mut Self) {
        (*this).__map_ = __split_buffer_64ef::new(&raw mut (*__c).__map_);
        (*this).__start_ = (*__c).__start_;
        (*this).__size_ = (*__c).__size_;
        (*this).__alloc_ = (*__c).__alloc_;
        (*__c).__start_ = 0;
        *Self::__size(__c) = 0;
    }
}

impl deque_NodeState_1aea {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __c: *mut Self) {
        (*this).__map_ = __split_buffer_NodeState_ptr_5ec3::new(&raw mut (*__c).__map_);
        (*this).__start_ = (*__c).__start_;
        (*this).__size_ = (*__c).__size_;
        (*this).__alloc_ = (*__c).__alloc_;
        (*__c).__start_ = 0;
        *Self::__size(__c) = 0;
    }
}

impl deque_NodeState_4cfa {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __c: *mut Self) {
        (*this).__map_ = __split_buffer_NodeState_ptr_145e::new(&raw mut (*__c).__map_);
        (*this).__start_ = (*__c).__start_;
        (*this).__size_ = (*__c).__size_;
        (*this).__alloc_ = (*__c).__alloc_;
        (*__c).__start_ = 0;
        *Self::__size(__c) = 0;
    }
}

impl deque_Node_ptr_4d47 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __c: *mut Self) {
        (*this).__map_ = __split_buffer_Node_ptr_ptr_0258::new(&raw mut (*__c).__map_);
        (*this).__start_ = (*__c).__start_;
        (*this).__size_ = (*__c).__size_;
        (*this).__alloc_ = (*__c).__alloc_;
        (*__c).__start_ = 0;
        *Self::__size(__c) = 0;
    }
}

impl deque_NodeState_f858 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __c: *mut Self) {
        (*this).__map_ = __split_buffer_NodeState_ptr_ddc8::new(&raw mut (*__c).__map_);
        (*this).__start_ = (*__c).__start_;
        (*this).__size_ = (*__c).__size_;
        (*this).__alloc_ = (*__c).__alloc_;
        (*__c).__start_ = 0;
        *Self::__size(__c) = 0;
    }
}

impl deque_RpoNumber_4d12 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __c: *mut Self) {
        (*this).__map_ = __split_buffer_RpoNumber_ptr_736d::new(&raw mut (*__c).__map_);
        (*this).__start_ = (*__c).__start_;
        (*this).__size_ = (*__c).__size_;
        (*this).__alloc_ = (*__c).__alloc_;
        (*__c).__start_ = 0;
        *Self::__size(__c) = 0;
    }
}

impl deque_bcc4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __c: *mut Self) {
        (*this).__map_ = __split_buffer_52f6::new(&raw mut (*__c).__map_);
        (*this).__start_ = (*__c).__start_;
        (*this).__size_ = (*__c).__size_;
        (*this).__alloc_ = (*__c).__alloc_;
        (*__c).__start_ = 0;
        *Self::__size(__c) = 0;
    }
}

impl deque_unique_ptr_V8ConsoleMessage {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __i: usize) -> *mut unique_ptr_V8ConsoleMessage {
        rt::check!(
            __i < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1539: libc++ Hardening assertion __i < size() failed: deque::operator[] index out of bounds\n"
                    .as_ptr()
            )
        );
        let p: usize = (*this).__start_.wrapping_add(__i);
        (*__split_buffer_pointer_layout_30a0::begin(&raw mut (*this).__map_.base).add(p / 64)).add(p % 64)
    }
}

impl deque_SampleInfo {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __i: usize) -> *mut CpuProfile_SampleInfo {
        rt::check!(
            __i < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1539: libc++ Hardening assertion __i < size() failed: deque::operator[] index out of bounds\n"
                    .as_ptr()
            )
        );
        let p: usize = (*this).__start_.wrapping_add(__i);
        (*__split_buffer_pointer_layout_22b6::begin(&raw mut (*this).__map_.base).add(p / 9)).add(p % 9)
    }
}

impl deque_d2bf {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __i: usize) -> *mut DeoptimizationLiteral {
        rt::check!(
            __i < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1539: libc++ Hardening assertion __i < size() failed: deque::operator[] index out of bounds\n"
                    .as_ptr()
            )
        );
        let p: usize = (*this).__start_.wrapping_add(__i);
        (*__split_buffer_pointer_layout_555e::begin(&raw mut (*this).__map_.base).add(p / 32)).add(p % 32)
    }
}

impl deque_49b7 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __i: usize) -> *mut Handle_TrustedObject {
        rt::check!(
            __i < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1539: libc++ Hardening assertion __i < size() failed: deque::operator[] index out of bounds\n"
                    .as_ptr()
            )
        );
        let p: usize = (*this).__start_.wrapping_add(__i);
        (*__split_buffer_pointer_layout_bc2d::begin(&raw mut (*this).__map_.base).add(p / 64)).add(p % 64)
    }
}

impl deque_HeapEntry {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __i: usize) -> *mut HeapEntry {
        rt::check!(
            __i < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1539: libc++ Hardening assertion __i < size() failed: deque::operator[] index out of bounds\n"
                    .as_ptr()
            )
        );
        let p: usize = (*this).__start_.wrapping_add(__i);
        (*__split_buffer_pointer_layout_8038::begin(&raw mut (*this).__map_.base).add(p / 12)).add(p % 12)
    }
}

impl deque_aad3 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __i: usize) -> *mut *mut DeoptimizationExit {
        rt::check!(
            __i < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1539: libc++ Hardening assertion __i < size() failed: deque::operator[] index out of bounds\n"
                    .as_ptr()
            )
        );
        let p: usize = (*this).__start_.wrapping_add(__i);
        (*__split_buffer_pointer_layout_b7a4::begin(&raw mut (*this).__map_.base).add(p / 64)).add(p % 64)
    }
}

impl deque_unique_ptr_V8ConsoleMessage {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, __i: usize) -> *const unique_ptr_V8ConsoleMessage {
        rt::check!(
            __i < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1547: libc++ Hardening assertion __i < size() failed: deque::operator[] index out of bounds\n"
                    .as_ptr()
            )
        );
        let p: usize = (*this).__start_.wrapping_add(__i);
        (*__split_buffer_pointer_layout_30a0::begin_const(&raw const (*this).__map_.base).add(p / 64)).add(p % 64)
    }
}

impl deque_SampleInfo {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, __i: usize) -> *const CpuProfile_SampleInfo {
        rt::check!(
            __i < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1547: libc++ Hardening assertion __i < size() failed: deque::operator[] index out of bounds\n"
                    .as_ptr()
            )
        );
        let p: usize = (*this).__start_.wrapping_add(__i);
        (*__split_buffer_pointer_layout_22b6::begin_const(&raw const (*this).__map_.base).add(p / 9)).add(p % 9)
    }
}

impl deque_49b7 {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, __i: usize) -> *const Handle_TrustedObject {
        rt::check!(
            __i < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1547: libc++ Hardening assertion __i < size() failed: deque::operator[] index out of bounds\n"
                    .as_ptr()
            )
        );
        let p: usize = (*this).__start_.wrapping_add(__i);
        (*__split_buffer_pointer_layout_bc2d::begin_const(&raw const (*this).__map_.base).add(p / 64)).add(p % 64)
    }
}

impl deque_HeapEntry {
    #[inline]
    pub unsafe fn at(this: *mut Self, __i: usize) -> *mut HeapEntry {
        if __i >= Self::size(this) {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"deque".as_ptr());
        }
        let p: usize = (*this).__start_.wrapping_add(__i);
        (*__split_buffer_pointer_layout_8038::begin(&raw mut (*this).__map_.base).add(p / 12)).add(p % 12)
    }
}

impl deque_56e4 {
    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut pair_const_PendingAssessment_ptr_i32 {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1570: libc++ Hardening assertion !empty() failed: deque::front called on an empty deque\n"
                    .as_ptr()
            )
        );
        (*__split_buffer_pointer_layout_777b::begin(&raw mut (*this).__map_.base).add((*this).__start_ / 32))
            .add((*this).__start_ % 32)
    }
}

impl deque_pair_usize_usize {
    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut pair_usize_usize {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1570: libc++ Hardening assertion !empty() failed: deque::front called on an empty deque\n"
                    .as_ptr()
            )
        );
        (*__split_buffer_pointer_layout_92ad::begin(&raw mut (*this).__map_.base).add((*this).__start_ / 32))
            .add((*this).__start_ % 32)
    }
}

impl deque_pair_fn_void_ptr {
    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut __Cr_pair_fn_void_ptr_77475 {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1570: libc++ Hardening assertion !empty() failed: deque::front called on an empty deque\n"
                    .as_ptr()
            )
        );
        (*__split_buffer_pointer_layout_ec4b::begin(&raw mut (*this).__map_.base).add((*this).__start_ / 32))
            .add((*this).__start_ % 32)
    }
}

impl deque_unique_ptr_IdleTask {
    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut unique_ptr_IdleTask {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1570: libc++ Hardening assertion !empty() failed: deque::front called on an empty deque\n"
                    .as_ptr()
            )
        );
        (*__split_buffer_pointer_layout_9a46::begin(&raw mut (*this).__map_.base).add((*this).__start_ / 64))
            .add((*this).__start_ % 64)
    }
}

impl deque_unique_ptr_Task {
    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut __Cr_unique_ptr_Task_abff1 {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1570: libc++ Hardening assertion !empty() failed: deque::front called on an empty deque\n"
                    .as_ptr()
            )
        );
        (*__split_buffer_pointer_layout_650e::begin(&raw mut (*this).__map_.base).add((*this).__start_ / 64))
            .add((*this).__start_ % 64)
    }
}

impl deque_0f0e {
    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut unique_ptr_TurbofanCompilationJob {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1570: libc++ Hardening assertion !empty() failed: deque::front called on an empty deque\n"
                    .as_ptr()
            )
        );
        (*__split_buffer_pointer_layout_2eb2::begin(&raw mut (*this).__map_.base).add((*this).__start_ / 64))
            .add((*this).__start_ % 64)
    }
}

impl deque_unique_ptr_DelayedEventBase {
    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut unique_ptr_DelayedEventBase {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1570: libc++ Hardening assertion !empty() failed: deque::front called on an empty deque\n"
                    .as_ptr()
            )
        );
        (*__split_buffer_pointer_layout_c799::begin(&raw mut (*this).__map_.base).add((*this).__start_ / 64))
            .add((*this).__start_ % 64)
    }
}

impl deque_unique_ptr_V8ConsoleMessage {
    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut unique_ptr_V8ConsoleMessage {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1570: libc++ Hardening assertion !empty() failed: deque::front called on an empty deque\n"
                    .as_ptr()
            )
        );
        (*__split_buffer_pointer_layout_30a0::begin(&raw mut (*this).__map_.base).add((*this).__start_ / 64))
            .add((*this).__start_ % 64)
    }
}

impl deque_vector_DeserializationUnit {
    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut vector_DeserializationUnit {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1570: libc++ Hardening assertion !empty() failed: deque::front called on an empty deque\n"
                    .as_ptr()
            )
        );
        (*__split_buffer_pointer_layout_7c18::begin(&raw mut (*this).__map_.base).add((*this).__start_ / 21))
            .add((*this).__start_ % 21)
    }
}

impl deque_Node {
    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut AllocationProfile_Node {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1570: libc++ Hardening assertion !empty() failed: deque::front called on an empty deque\n"
                    .as_ptr()
            )
        );
        (*__split_buffer_pointer_layout_f0b3::begin(&raw mut (*this).__map_.base).add((*this).__start_ / 5))
            .add((*this).__start_ % 5)
    }
}

impl deque_TurbofanCompilationJob_ptr {
    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut *mut TurbofanCompilationJob {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1570: libc++ Hardening assertion !empty() failed: deque::front called on an empty deque\n"
                    .as_ptr()
            )
        );
        (*__split_buffer_pointer_layout_b1ab::begin(&raw mut (*this).__map_.base).add((*this).__start_ / 64))
            .add((*this).__start_ % 64)
    }
}

impl deque_BasicBlock_ptr_10e1 {
    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut *mut BasicBlock {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1570: libc++ Hardening assertion !empty() failed: deque::front called on an empty deque\n"
                    .as_ptr()
            )
        );
        (*__split_buffer_pointer_layout_1c3d::begin(&raw mut (*this).__map_.base).add((*this).__start_ / 64))
            .add((*this).__start_ % 64)
    }
}

impl deque_Node_ptr {
    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut *mut Node {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1570: libc++ Hardening assertion !empty() failed: deque::front called on an empty deque\n"
                    .as_ptr()
            )
        );
        (*__split_buffer_pointer_layout_a3f4::begin(&raw mut (*this).__map_.base).add((*this).__start_ / 64))
            .add((*this).__start_ % 64)
    }
}

impl deque_Node_ptr_4d47 {
    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut *mut Node {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1570: libc++ Hardening assertion !empty() failed: deque::front called on an empty deque\n"
                    .as_ptr()
            )
        );
        (*__split_buffer_pointer_layout_1e5d::begin(&raw mut (*this).__map_.base).add((*this).__start_ / 64))
            .add((*this).__start_ % 64)
    }
}

impl deque_OpIndex_0940 {
    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut OpIndex {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1570: libc++ Hardening assertion !empty() failed: deque::front called on an empty deque\n"
                    .as_ptr()
            )
        );
        (*__split_buffer_pointer_layout_3f8c::begin(&raw mut (*this).__map_.base).add((*this).__start_ / 128))
            .add((*this).__start_ % 128)
    }
}

impl deque_CachedScript {
    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut V8DebuggerAgentImpl_CachedScript {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1570: libc++ Hardening assertion !empty() failed: deque::front called on an empty deque\n"
                    .as_ptr()
            )
        );
        (*__split_buffer_pointer_layout_a1e6::begin(&raw mut (*this).__map_.base).add((*this).__start_ / 5))
            .add((*this).__start_ % 5)
    }
}

impl __Cr_deque_State_d032c {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut Formatter_State {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1582: libc++ Hardening assertion !empty() failed: deque::back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        (*__split_buffer_pointer_layout_52cc::begin(&raw mut (*this).__map_.base).add(p / 32)).add(p % 32)
    }
}

impl deque_i32 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut i32 {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1582: libc++ Hardening assertion !empty() failed: deque::back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        (*__split_buffer_pointer_layout_b97a::begin(&raw mut (*this).__map_.base).add(p / 128)).add(p % 128)
    }
}

impl deque_i32_RecyclingZoneAllocator_i32 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut i32 {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1582: libc++ Hardening assertion !empty() failed: deque::back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        (*__split_buffer_pointer_layout_aa93::begin(&raw mut (*this).__map_.base).add(p / 128)).add(p % 128)
    }
}

impl deque___state_i8 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut __state_i8 {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1582: libc++ Hardening assertion !empty() failed: deque::back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        (*__split_buffer_pointer_layout_87d5::begin(&raw mut (*this).__map_.base).add(p / 5)).add(p % 5)
    }
}

impl deque_pair_Tagged_String__i32 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut pair_Tagged_String__i32 {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1582: libc++ Hardening assertion !empty() failed: deque::back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        (*__split_buffer_pointer_layout_35c8::begin(&raw mut (*this).__map_.base).add(p / 32)).add(p % 32)
    }
}

impl deque_unique_ptr_V8ConsoleMessage {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut unique_ptr_V8ConsoleMessage {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1582: libc++ Hardening assertion !empty() failed: deque::back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        (*__split_buffer_pointer_layout_30a0::begin(&raw mut (*this).__map_.base).add(p / 64)).add(p % 64)
    }
}

impl deque_usize_2cf9 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut usize {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1582: libc++ Hardening assertion !empty() failed: deque::back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        (*__split_buffer_pointer_layout_6df9::begin(&raw mut (*this).__map_.base).add(p / 64)).add(p % 64)
    }
}

impl deque_Node {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut AllocationProfile_Node {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1582: libc++ Hardening assertion !empty() failed: deque::back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        (*__split_buffer_pointer_layout_f0b3::begin(&raw mut (*this).__map_.base).add(p / 5)).add(p % 5)
    }
}

impl deque_bdaa {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut Handle_InState_SourceTextModule_5_6 {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1582: libc++ Hardening assertion !empty() failed: deque::back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        (*__split_buffer_pointer_layout_1eb4::begin(&raw mut (*this).__map_.base).add(p / 64)).add(p % 64)
    }
}

impl deque_HeapEntry {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut HeapEntry {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1582: libc++ Hardening assertion !empty() failed: deque::back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        (*__split_buffer_pointer_layout_8038::begin(&raw mut (*this).__map_.base).add(p / 12)).add(p % 12)
    }
}

impl deque_LoopStackEntry_c079 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1582: libc++ Hardening assertion !empty() failed: deque::back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        (*__split_buffer_pointer_layout_4467::begin(&raw mut (*this).__map_.base).add(p / 64)).add(p % 64)
    }
}

impl deque_ExceptionHandler_bb29 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut BytecodeGraphBuilder_ExceptionHandler {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1582: libc++ Hardening assertion !empty() failed: deque::back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        (*__split_buffer_pointer_layout_9dce::begin(&raw mut (*this).__map_.base).add(p / 32)).add(p % 32)
    }
}

impl deque_IteratorsStates_9124 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1582: libc++ Hardening assertion !empty() failed: deque::back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        (*__split_buffer_pointer_layout_b9f3::begin(&raw mut (*this).__map_.base).add(p / 12)).add(p % 12)
    }
}

impl deque_DFSStackEntry_fc16 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut ControlEquivalence_DFSStackEntry {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1582: libc++ Hardening assertion !empty() failed: deque::back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        (*__split_buffer_pointer_layout_f99e::begin(&raw mut (*this).__map_.base).add(p / 9)).add(p % 9)
    }
}

impl deque_NodeState_1aea {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut EffectGraphReducer_NodeState {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1582: libc++ Hardening assertion !empty() failed: deque::back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        (*__split_buffer_pointer_layout_be9e::begin(&raw mut (*this).__map_.base).add(p / 32)).add(p % 32)
    }
}

impl deque_NodeState_4cfa {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut GraphReducer_NodeState {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1582: libc++ Hardening assertion !empty() failed: deque::back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        (*__split_buffer_pointer_layout_a571::begin(&raw mut (*this).__map_.base).add(p / 32)).add(p % 32)
    }
}

impl deque_Node_ptr_4d47 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut *mut Node {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1582: libc++ Hardening assertion !empty() failed: deque::back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        (*__split_buffer_pointer_layout_1e5d::begin(&raw mut (*this).__map_.base).add(p / 64)).add(p % 64)
    }
}

impl deque_NodeState_f858 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut RepresentationSelector_NodeState {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1582: libc++ Hardening assertion !empty() failed: deque::back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        (*__split_buffer_pointer_layout_f220::begin(&raw mut (*this).__map_.base).add(p / 32)).add(p % 32)
    }
}

impl deque_RpoNumber_4d12 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut RpoNumber {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1582: libc++ Hardening assertion !empty() failed: deque::back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        (*__split_buffer_pointer_layout_e51c::begin(&raw mut (*this).__map_.base).add(p / 128)).add(p % 128)
    }
}

impl deque_LoopEffects_ptr_a090 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut *mut LoopEffects {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1582: libc++ Hardening assertion !empty() failed: deque::back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        (*__split_buffer_pointer_layout_37d5::begin(&raw mut (*this).__map_.base).add(p / 64)).add(p % 64)
    }
}

impl deque_bcc4 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut MaglevGraphBuilder_HandlerTableEntry {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1582: libc++ Hardening assertion !empty() failed: deque::back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        (*__split_buffer_pointer_layout_5110::begin(&raw mut (*this).__map_.base).add(p / 64)).add(p % 64)
    }
}

impl __Cr_deque_State_8b705 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut State {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1582: libc++ Hardening assertion !empty() failed: deque::back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        (*__split_buffer_pointer_layout_b04e::begin(&raw mut (*this).__map_.base).add(p / 64)).add(p % 64)
    }
}

impl deque_i32 {
    pub unsafe fn __Cr_push_back_i32_ref_8f96b(this: *mut Self, __v: *const i32) {
        let a: *mut allocator_i32 = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_allocator_i32::__Cr_construct_i32_i32_ref_0_allocator_i32_ref_i32_ptr_i32_ref_361_8e4a2(
            *a,
            Self::end(this).op_deref(),
            *__v,
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl deque_i32_RecyclingZoneAllocator_i32 {
    pub unsafe fn __Cr_push_back_i32_ref_32699(this: *mut Self, __v: *const i32) {
        let a: *mut RecyclingZoneAllocator_i32 = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_RecyclingZoneAllocator_i32::construct_i32_i32_ref_0(a, Self::end(this).op_deref(), *__v);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl deque_usize_2cf9 {
    pub unsafe fn push_back(this: *mut Self, __v: *const usize) {
        let a: *mut RecyclingZoneAllocator_usize = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_RecyclingZoneAllocator_usize::construct_usize_usize_ref_0(a, Self::end(this).op_deref(), *__v);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl deque_d2bf {
    pub unsafe fn push_back(this: *mut Self, __v: *const DeoptimizationLiteral) {
        let a: *mut RecyclingZoneAllocator_DeoptimizationLiteral = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_414e::construct_2bf2(a, Self::end(this).op_deref(), *__v);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl deque_49b7 {
    pub unsafe fn push_back(this: *mut Self, __v: *const Handle_TrustedObject) {
        let a: *mut RecyclingZoneAllocator_Handle_TrustedObject = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_5091::construct_a29c(a, Self::end(this).op_deref(), *__v);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl deque_TurbofanCompilationJob_ptr {
    pub unsafe fn __Cr_push_back_TurbofanCompilationJob_ptr_ref_6e53b(
        this: *mut Self,
        __v: *const *mut TurbofanCompilationJob,
    ) {
        let a: *mut allocator_TurbofanCompilationJob_ptr = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_cd8a::construct_fb16(*a, Self::end(this).op_deref(), *__v);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl deque_BasicBlock_ptr_10e1 {
    pub unsafe fn push_back(this: *mut Self, __v: *const *mut BasicBlock) {
        let a: *mut RecyclingZoneAllocator_BasicBlock_ptr = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_4621::construct_BasicBlock_ptr_a10c(a, Self::end(this).op_deref(), *__v);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl deque_aad3 {
    pub unsafe fn push_back(this: *mut Self, __v: *const *mut DeoptimizationExit) {
        let a: *mut RecyclingZoneAllocator_DeoptimizationExit_ptr = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_be11::construct_5d69(a, Self::end(this).op_deref(), *__v);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl deque_Node_ptr_4d47 {
    pub unsafe fn __Cr_push_back_Node_ptr_ref_709d0(this: *mut Self, __v: *const *mut Node) {
        let a: *mut RecyclingZoneAllocator_Node_ptr = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_RecyclingZoneAllocator_Node_ptr::construct_Node_ptr_Node_ptr_ref_0(
            a,
            Self::end(this).op_deref(),
            *__v,
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl deque_RpoNumber_4d12 {
    pub unsafe fn push_back(this: *mut Self, __v: *const RpoNumber) {
        let a: *mut RecyclingZoneAllocator_RpoNumber = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_RecyclingZoneAllocator_RpoNumber::construct_RpoNumber_RpoNumber_ref_0(
            a,
            Self::end(this).op_deref(),
            *__v,
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl deque_OpIndex_0940 {
    pub unsafe fn push_back(this: *mut Self, __v: *const OpIndex) {
        let a: *mut RecyclingZoneAllocator_OpIndex = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_RecyclingZoneAllocator_OpIndex::construct_OpIndex_OpIndex_ref_0(
            a,
            Self::end(this).op_deref(),
            *__v,
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl deque_RegisterInfo_ptr_b783 {
    pub unsafe fn push_back(this: *mut Self, __v: *const *mut BytecodeRegisterOptimizer_RegisterInfo) {
        let a: *mut RecyclingZoneAllocator_RegisterInfo_ptr = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_8f02::construct_RegisterInfo_ptr_d2d9(a, Self::end(this).op_deref(), *__v);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl deque_LoopEffects_ptr_a090 {
    pub unsafe fn __Cr_push_back_LoopEffects_ptr_ref_4dac1(this: *mut Self, __v: *const *mut LoopEffects) {
        let a: *mut RecyclingZoneAllocator_LoopEffects_ptr = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_61fb::construct_LoopEffects_ptr_a0b8(a, Self::end(this).op_deref(), *__v);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl __Cr_deque_State_d032c {
    pub unsafe fn push_back(this: *mut Self, __v: *mut Formatter_State) {
        let a: *mut __Cr_allocator_State_f7dd1 = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        __Cr_allocator_traits_allocator_State_19e6e::construct_State_State_0(*a, Self::end(this).op_deref(), *__v);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl deque_i32 {
    pub unsafe fn __Cr_push_back_i32_ref_5695d(this: *mut Self, __v: *mut i32) {
        let a: *mut allocator_i32 = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_allocator_i32::construct_i32_i32_0(*a, Self::end(this).op_deref(), *__v);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl deque_i32_RecyclingZoneAllocator_i32 {
    pub unsafe fn __Cr_push_back_i32_ref_2df06(this: *mut Self, __v: *mut i32) {
        let a: *mut RecyclingZoneAllocator_i32 = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_RecyclingZoneAllocator_i32::construct_i32_i32_0(a, Self::end(this).op_deref(), *__v);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl deque___state_i8 {
    pub unsafe fn push_back(this: *mut Self, __v: *mut __state_i8) {
        let a: *mut allocator___state_i8 = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_allocator___state_i8::construct___state_i8___state_i8_0(*a, Self::end(this).op_deref(), __v);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl deque_56e4 {
    pub unsafe fn push_back(this: *mut Self, __v: *mut pair_const_PendingAssessment_ptr_i32) {
        let a: *mut RecyclingZoneAllocator_120f = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_6213::construct_5f60(a, Self::end(this).op_deref(), *__v);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl deque_pair_i32_V8StackTraceId {
    pub unsafe fn push_back(this: *mut Self, __v: *mut pair_i32_V8StackTraceId) {
        let a: *mut allocator_pair_i32_V8StackTraceId = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_4206::construct_42a5(*a, Self::end(this).op_deref(), __v);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl deque_pair_Tagged_String__i32 {
    pub unsafe fn push_back(this: *mut Self, __v: *mut pair_Tagged_String__i32) {
        let a: *mut allocator_pair_Tagged_String__i32 = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_3d40::construct_ce53(*a, Self::end(this).op_deref(), *__v);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl deque_pair_Nestability_unique_ptr_Task {
    pub unsafe fn push_back(this: *mut Self, __v: *mut pair_Nestability_unique_ptr_Task) {
        let a: *mut allocator_pair_Nestability_unique_ptr_Task = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_ca48::construct_2d5f(*a, Self::end(this).op_deref(), __v);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl deque_pair_fn_void_ptr {
    pub unsafe fn push_back(this: *mut Self, __v: *mut __Cr_pair_fn_void_ptr_77475) {
        let a: *mut __Cr_allocator_pair_fn_void_ptr_54781 = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        __Cr_allocator_traits_allocator_pair_fn_void_ptr_59f4f::construct_pair_fn_void_ptr_89ae(
            *a,
            Self::end(this).op_deref(),
            *__v,
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl deque_unique_ptr_IdleTask {
    pub unsafe fn push_back(this: *mut Self, __v: *mut unique_ptr_IdleTask) {
        let a: *mut allocator_unique_ptr_IdleTask = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_allocator_unique_ptr_IdleTask::construct_f1a5(*a, Self::end(this).op_deref(), __v);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl deque_unique_ptr_Task {
    pub unsafe fn push_back(this: *mut Self, __v: *mut __Cr_unique_ptr_Task_abff1) {
        let a: *mut allocator_unique_ptr_Task = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_allocator_unique_ptr_Task::construct_unique_ptr_Task_5c9e(*a, Self::end(this).op_deref(), __v);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl deque_0f0e {
    pub unsafe fn push_back(this: *mut Self, __v: *mut unique_ptr_TurbofanCompilationJob) {
        let a: *mut allocator_8103 = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_c11d::construct_17ec(*a, Self::end(this).op_deref(), __v);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl deque_unique_ptr_DelayedEventBase {
    pub unsafe fn push_back(this: *mut Self, __v: *mut unique_ptr_DelayedEventBase) {
        let a: *mut allocator_unique_ptr_DelayedEventBase = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_2b48::construct_765e(*a, Self::end(this).op_deref(), __v);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl deque_unique_ptr_V8ConsoleMessage {
    pub unsafe fn push_back(this: *mut Self, __v: *mut unique_ptr_V8ConsoleMessage) {
        let a: *mut allocator_unique_ptr_V8ConsoleMessage = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_319e::construct_a48e(*a, Self::end(this).op_deref(), __v);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl deque_Node {
    pub unsafe fn push_back(this: *mut Self, __v: *mut AllocationProfile_Node) {
        let a: *mut allocator_Node = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_allocator_Node::construct_Node_Node_0(*a, Self::end(this).op_deref(), __v);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl deque_SampleInfo {
    pub unsafe fn push_back(this: *mut Self, __v: *mut CpuProfile_SampleInfo) {
        let a: *mut allocator_SampleInfo = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_allocator_SampleInfo::construct_SampleInfo_SampleInfo_0(*a, Self::end(this).op_deref(), __v);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl deque_bdaa {
    pub unsafe fn push_back(this: *mut Self, __v: *mut Handle_InState_SourceTextModule_5_6) {
        let a: *mut RecyclingZoneAllocator_0574 = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_b058::construct_dcd1(a, Self::end(this).op_deref(), *__v);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl deque_TurbofanCompilationJob_ptr {
    pub unsafe fn __Cr_push_back_TurbofanCompilationJob_ptr_ref_ab058(
        this: *mut Self,
        __v: *mut *mut TurbofanCompilationJob,
    ) {
        let a: *mut allocator_TurbofanCompilationJob_ptr = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_cd8a::construct_2dc5(*a, Self::end(this).op_deref(), *__v);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl deque_LoopStackEntry_c079 {
    pub unsafe fn push_back(this: *mut Self, __v: *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry) {
        let a: *mut RecyclingZoneAllocator_LoopStackEntry = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_55c9::construct_LoopStackEntry_LoopStackEntry_0(a, Self::end(this).op_deref(), *__v);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl deque_ExceptionHandler_bb29 {
    pub unsafe fn push_back(this: *mut Self, __v: *mut BytecodeGraphBuilder_ExceptionHandler) {
        let a: *mut RecyclingZoneAllocator_ExceptionHandler = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_8ab7::construct_ExceptionHandler_4c32(a, Self::end(this).op_deref(), *__v);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl deque_IteratorsStates_9124 {
    pub unsafe fn push_back(this: *mut Self, __v: *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates) {
        let a: *mut RecyclingZoneAllocator_IteratorsStates = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_3414::construct_IteratorsStates_5f41(a, Self::end(this).op_deref(), __v);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl deque_DFSStackEntry_fc16 {
    pub unsafe fn push_back(this: *mut Self, __v: *mut ControlEquivalence_DFSStackEntry) {
        let a: *mut RecyclingZoneAllocator_DFSStackEntry = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_9b75::construct_DFSStackEntry_DFSStackEntry_0(a, Self::end(this).op_deref(), __v);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl deque_NodeState_1aea {
    pub unsafe fn push_back(this: *mut Self, __v: *mut EffectGraphReducer_NodeState) {
        let a: *mut internal_RecyclingZoneAllocator_NodeState_4261c = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        __Cr_allocator_traits_RecyclingZoneAllocator_NodeState_2385f::construct_NodeState_NodeState_0(
            a,
            Self::end(this).op_deref(),
            *__v,
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl deque_NodeState_4cfa {
    pub unsafe fn push_back(this: *mut Self, __v: *mut GraphReducer_NodeState) {
        let a: *mut internal_RecyclingZoneAllocator_NodeState_bd13e = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        __Cr_allocator_traits_RecyclingZoneAllocator_NodeState_4c83d::construct_NodeState_NodeState_0(
            a,
            Self::end(this).op_deref(),
            *__v,
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl deque_Node_ptr {
    pub unsafe fn push_back(this: *mut Self, __v: *mut *mut Node) {
        let a: *mut __Cr_allocator_Node_ptr_7b282 = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        __Cr_allocator_traits_allocator_Node_ptr_8c314::construct_Node_ptr_Node_ptr_0(
            *a,
            Self::end(this).op_deref(),
            *__v,
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl deque_Node_ptr_4d47 {
    pub unsafe fn __Cr_push_back_Node_ptr_ref_54686(this: *mut Self, __v: *mut *mut Node) {
        let a: *mut RecyclingZoneAllocator_Node_ptr = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_RecyclingZoneAllocator_Node_ptr::construct_Node_ptr_Node_ptr_0(
            a,
            Self::end(this).op_deref(),
            *__v,
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl deque_NodeState_f858 {
    pub unsafe fn push_back(this: *mut Self, __v: *mut RepresentationSelector_NodeState) {
        let a: *mut internal_RecyclingZoneAllocator_NodeState_9628a = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        __Cr_allocator_traits_RecyclingZoneAllocator_NodeState_2764a::construct_NodeState_NodeState_0(
            a,
            Self::end(this).op_deref(),
            *__v,
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl deque_LoopEffects_ptr_a090 {
    pub unsafe fn __Cr_push_back_LoopEffects_ptr_ref_66ee0(this: *mut Self, __v: *mut *mut LoopEffects) {
        let a: *mut RecyclingZoneAllocator_LoopEffects_ptr = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_61fb::construct_LoopEffects_ptr_ec2d(a, Self::end(this).op_deref(), *__v);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl deque_bcc4 {
    pub unsafe fn push_back(this: *mut Self, __v: *mut MaglevGraphBuilder_HandlerTableEntry) {
        let a: *mut RecyclingZoneAllocator_HandlerTableEntry = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_dd0b::construct_2c20(a, Self::end(this).op_deref(), *__v);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl deque_CachedScript {
    pub unsafe fn push_back(this: *mut Self, __v: *mut V8DebuggerAgentImpl_CachedScript) {
        let a: *mut allocator_CachedScript = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_allocator_CachedScript::construct_CachedScript_CachedScript_0(
            *a,
            Self::end(this).op_deref(),
            __v,
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl deque_pair_usize_usize {
    pub unsafe fn emplace_back_i32_usize_ref(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *mut usize,
    ) -> *mut pair_usize_usize {
        let a: *mut allocator_pair_usize_usize = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_allocator_pair_usize_usize::construct_pair_usize_usize_i32_usize_ref_0(
            *a,
            Self::end(this).op_deref(),
            *__args,
            *__args_2,
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
        (*__deque_iterator_pair_usize_usize_b982::op_dec(&mut Self::end(this))).op_deref()
    }

    pub unsafe fn emplace_back_usize_ref_usize_ref(
        this: *mut Self,
        __args: *mut usize,
        __args_2: *mut usize,
    ) -> *mut pair_usize_usize {
        let a: *mut allocator_pair_usize_usize = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_allocator_pair_usize_usize::construct_pair_usize_usize_660a(
            *a,
            Self::end(this).op_deref(),
            *__args,
            *__args_2,
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
        (*__deque_iterator_pair_usize_usize_b982::op_dec(&mut Self::end(this))).op_deref()
    }
}

impl deque_vector_DeserializationUnit {
    pub unsafe fn emplace_back_vector_DeserializationUnit(
        this: *mut Self,
        __args: *mut vector_DeserializationUnit,
    ) -> *mut vector_DeserializationUnit {
        let a: *mut allocator_vector_DeserializationUnit = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_a53d::construct_f620(*a, Self::end(this).op_deref(), __args);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
        (*__deque_iterator_167a::op_dec(&mut Self::end(this))).op_deref()
    }
}

impl deque_HeapEntry {
    pub unsafe fn emplace_back_HeapSnapshot_ptr_00c9(
        this: *mut Self,
        __args: *mut *mut HeapSnapshot,
        __args_2: *mut i32,
        __args_3: *mut HeapEntry_Type,
        __args_4: *mut *const i8,
        __args_5: *mut u32,
        __args_6: *mut usize,
        __args_7: *mut u32,
    ) -> *mut HeapEntry {
        let a: *mut allocator_HeapEntry = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_allocator_HeapEntry::construct_HeapEntry_bc0d(
            *a,
            Self::end(this).op_deref(),
            *__args,
            *__args_2,
            *__args_3,
            *__args_4,
            *__args_5,
            *__args_6,
            *__args_7,
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
        (*__deque_iterator_HeapEntry_f72d::op_dec(&mut Self::end(this))).op_deref()
    }
}

impl deque_HeapGraphEdge {
    pub unsafe fn emplace_back_Type_ref_cefc(
        this: *mut Self,
        __args: *mut HeapGraphEdge_Type,
        __args_2: *mut *const i8,
        __args_3: *mut *mut HeapEntry,
        __args_4: *mut *mut HeapEntry,
    ) -> *mut HeapGraphEdge {
        let a: *mut allocator_HeapGraphEdge = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_allocator_HeapGraphEdge::construct_HeapGraphEdge_6e71(
            *a,
            Self::end(this).op_deref(),
            *__args,
            *__args_2,
            *__args_3,
            *__args_4,
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
        (*__deque_iterator_HeapGraphEdge_2df6::op_dec(&mut Self::end(this))).op_deref()
    }

    pub unsafe fn emplace_back_Type_ref_i32_ref_85ef(
        this: *mut Self,
        __args: *mut HeapGraphEdge_Type,
        __args_2: *mut i32,
        __args_3: *mut *mut HeapEntry,
        __args_4: *mut *mut HeapEntry,
    ) -> *mut HeapGraphEdge {
        let a: *mut allocator_HeapGraphEdge = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_allocator_HeapGraphEdge::construct_HeapGraphEdge_b0d3(
            *a,
            Self::end(this).op_deref(),
            *__args,
            *__args_2,
            *__args_3,
            *__args_4,
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
        (*__deque_iterator_HeapGraphEdge_2df6::op_dec(&mut Self::end(this))).op_deref()
    }
}

impl deque_CompressedEntry_0ded {
    pub unsafe fn emplace_back_i32_ref_u32_ref_2b67(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *mut u32,
        __args_3: *mut u32,
        __args_4: *mut *mut BitVector,
    ) -> *mut SafepointTableBuilder_CompressedEntry {
        let a: *mut RecyclingZoneAllocator_CompressedEntry = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_6095::construct_CompressedEntry_d44e(
            a,
            Self::end(this).op_deref(),
            *__args,
            *__args_2,
            *__args_3,
            *__args_4,
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
        (*__deque_iterator_CompressedEntry_701e::op_dec(&mut Self::end(this))).op_deref()
    }
}

impl deque_SnapshotData_afd0 {
    pub unsafe fn emplace_back_SnapshotData_ptr_ref_usize(
        this: *mut Self,
        __args: *mut *mut SnapshotTable_bool_SnapshotData,
        __args_2: *mut usize,
    ) -> *mut SnapshotTable_bool_SnapshotData {
        let a: *mut internal_RecyclingZoneAllocator_SnapshotData_d42ce = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_9439::construct_SnapshotData_5f2e(a, Self::end(this).op_deref(), *__args, *__args_2);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
        (*__deque_iterator_SnapshotData_e307::op_dec(&mut Self::end(this))).op_deref()
    }
}

impl deque_SnapshotData_7069 {
    pub unsafe fn emplace_back_SnapshotData_ptr_ref_usize(
        this: *mut Self,
        __args: *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
        __args_2: *mut usize,
    ) -> *mut SnapshotTable_const_ValueNode_ptr_SnapshotData {
        let a: *mut internal_RecyclingZoneAllocator_SnapshotData_4ef00 = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_1ac4::construct_SnapshotData_1dab(a, Self::end(this).op_deref(), *__args, *__args_2);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
        (*__deque_iterator_SnapshotData_fded::op_dec(&mut Self::end(this))).op_deref()
    }
}

impl deque_SnapshotData_a200 {
    pub unsafe fn emplace_back_SnapshotData_ptr_ref_usize(
        this: *mut Self,
        __args: *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData,
        __args_2: *mut usize,
    ) -> *mut SnapshotTable_MapMaskAndOr_SnapshotData {
        let a: *mut internal_RecyclingZoneAllocator_SnapshotData_dcdaa = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_077e::construct_SnapshotData_66f3(a, Self::end(this).op_deref(), *__args, *__args_2);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
        (*__deque_iterator_SnapshotData_da26::op_dec(&mut Self::end(this))).op_deref()
    }
}

impl deque_SnapshotData_c65f {
    pub unsafe fn emplace_back_SnapshotData_ptr_ref_usize(
        this: *mut Self,
        __args: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
        __args_2: *mut usize,
    ) -> *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496 {
        let a: *mut internal_RecyclingZoneAllocator_SnapshotData_faffd = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_0d5d::construct_SnapshotData_96b2(a, Self::end(this).op_deref(), *__args, *__args_2);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
        (*__deque_iterator_SnapshotData_98d7::op_dec(&mut Self::end(this))).op_deref()
    }
}

impl deque_SnapshotData_bcc7 {
    pub unsafe fn emplace_back_SnapshotData_ptr_ref_usize(
        this: *mut Self,
        __args: *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
        __args_2: *mut usize,
    ) -> *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
        let a: *mut internal_RecyclingZoneAllocator_SnapshotData_8f521 = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_7f3a::construct_SnapshotData_ad06(a, Self::end(this).op_deref(), *__args, *__args_2);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
        (*__deque_iterator_SnapshotData_0d3c::op_dec(&mut Self::end(this))).op_deref()
    }
}

impl deque_SnapshotData_50f3 {
    pub unsafe fn emplace_back_SnapshotData_ptr_ref_usize(
        this: *mut Self,
        __args: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
        __args_2: *mut usize,
    ) -> *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db {
        let a: *mut internal_RecyclingZoneAllocator_SnapshotData_b67b5 = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_02da::construct_SnapshotData_1f7c(a, Self::end(this).op_deref(), *__args, *__args_2);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
        (*__deque_iterator_SnapshotData_50f2::op_dec(&mut Self::end(this))).op_deref()
    }
}

impl deque_SnapshotData_881b {
    pub unsafe fn emplace_back_SnapshotData_ptr_ref_usize(
        this: *mut Self,
        __args: *mut *mut SnapshotTable_8e6a_SnapshotData,
        __args_2: *mut usize,
    ) -> *mut SnapshotTable_8e6a_SnapshotData {
        let a: *mut internal_RecyclingZoneAllocator_SnapshotData_de640 = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_47f2::construct_SnapshotData_1d76(a, Self::end(this).op_deref(), *__args, *__args_2);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
        (*__deque_iterator_SnapshotData_129a::op_dec(&mut Self::end(this))).op_deref()
    }
}

impl deque_SnapshotData_46ac {
    pub unsafe fn emplace_back_SnapshotData_ptr_ref_usize(
        this: *mut Self,
        __args: *mut *mut SnapshotTable_Type_SnapshotData,
        __args_2: *mut usize,
    ) -> *mut SnapshotTable_Type_SnapshotData {
        let a: *mut internal_RecyclingZoneAllocator_SnapshotData_2b7b6 = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_9367::construct_SnapshotData_12a9(a, Self::end(this).op_deref(), *__args, *__args_2);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
        (*__deque_iterator_SnapshotData_e80b::op_dec(&mut Self::end(this))).op_deref()
    }
}

impl deque_SnapshotData_e104 {
    pub unsafe fn emplace_back_SnapshotData_ptr_ref_usize(
        this: *mut Self,
        __args: *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData,
        __args_2: *mut usize,
    ) -> *mut SnapshotTable_ValueNode_ptr_SnapshotData {
        let a: *mut internal_RecyclingZoneAllocator_SnapshotData_2f703 = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_1574::construct_SnapshotData_ff0e(a, Self::end(this).op_deref(), *__args, *__args_2);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
        (*__deque_iterator_SnapshotData_c561::op_dec(&mut Self::end(this))).op_deref()
    }
}

impl deque_SnapshotData_5019 {
    pub unsafe fn emplace_back_SnapshotData_ptr_ref_usize(
        this: *mut Self,
        __args: *mut *mut FieldValuesTable_SnapshotData,
        __args_2: *mut usize,
    ) -> *mut FieldValuesTable_SnapshotData {
        let a: *mut internal_RecyclingZoneAllocator_SnapshotData_79755 = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_8bd2::construct_SnapshotData_ba07(a, Self::end(this).op_deref(), *__args, *__args_2);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
        (*__deque_iterator_SnapshotData_8deb::op_dec(&mut Self::end(this))).op_deref()
    }
}

impl deque_SnapshotData_be82 {
    pub unsafe fn emplace_back_SnapshotData_ptr_ref_usize(
        this: *mut Self,
        __args: *mut *mut SnapshotTable_ValueType_SnapshotData,
        __args_2: *mut usize,
    ) -> *mut SnapshotTable_ValueType_SnapshotData {
        let a: *mut internal_RecyclingZoneAllocator_SnapshotData_c9ef4 = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_dbb2::construct_SnapshotData_7edb(a, Self::end(this).op_deref(), *__args, *__args_2);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
        (*__deque_iterator_SnapshotData_bd7e::op_dec(&mut Self::end(this))).op_deref()
    }
}

impl deque_6134 {
    pub unsafe fn emplace_back_4c76(
        this: *mut Self,
        __args: *mut SnapshotTableEntry_bool_NoKeyData,
    ) -> *mut SnapshotTableEntry_bool_NoKeyData {
        let a: *mut RecyclingZoneAllocator_9251 = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_c927::construct_69e5(a, Self::end(this).op_deref(), *__args);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
        (*__deque_iterator_af81::op_dec(&mut Self::end(this))).op_deref()
    }
}

impl deque_e3a6 {
    pub unsafe fn emplace_back_7fee(
        this: *mut Self,
        __args: *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData,
    ) -> *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData {
        let a: *mut RecyclingZoneAllocator_b8d8 = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_927a::construct_7848(a, Self::end(this).op_deref(), *__args);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
        (*__deque_iterator_4931::op_dec(&mut Self::end(this))).op_deref()
    }
}

impl deque_d88b {
    pub unsafe fn emplace_back_60c9(
        this: *mut Self,
        __args: *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData,
    ) -> *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData {
        let a: *mut RecyclingZoneAllocator_53d5 = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_8d80::construct_1a68(a, Self::end(this).op_deref(), __args);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
        (*__deque_iterator_a664::op_dec(&mut Self::end(this))).op_deref()
    }
}

impl deque_180c {
    pub unsafe fn emplace_back_ee42(
        this: *mut Self,
        __args: *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
    ) -> *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1 {
        let a: *mut RecyclingZoneAllocator_ba6a = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_68e2::construct_d907(a, Self::end(this).op_deref(), __args);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
        (*__deque_iterator_6d1a::op_dec(&mut Self::end(this))).op_deref()
    }
}

impl deque_b10c {
    pub unsafe fn emplace_back_65eb(
        this: *mut Self,
        __args: *mut SnapshotTableEntry_OpIndex_VariableData,
    ) -> *mut SnapshotTableEntry_OpIndex_VariableData {
        let a: *mut RecyclingZoneAllocator_f1a1 = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_6da9::construct_3daf(a, Self::end(this).op_deref(), __args);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
        (*__deque_iterator_9951::op_dec(&mut Self::end(this))).op_deref()
    }
}

impl deque_d7d8 {
    pub unsafe fn emplace_back_4ab4(
        this: *mut Self,
        __args: *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
    ) -> *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b {
        let a: *mut RecyclingZoneAllocator_6d78 = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_4546::construct_f848(a, Self::end(this).op_deref(), __args);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
        (*__deque_iterator_fcbb::op_dec(&mut Self::end(this))).op_deref()
    }
}

impl deque_93ed {
    pub unsafe fn emplace_back_0eb3(
        this: *mut Self,
        __args: *mut SnapshotTableEntry_9c35,
    ) -> *mut SnapshotTableEntry_9c35 {
        let a: *mut RecyclingZoneAllocator_60cc = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_faa3::construct_36cc(a, Self::end(this).op_deref(), __args);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
        (*__deque_iterator_9e94::op_dec(&mut Self::end(this))).op_deref()
    }
}

impl deque_d498 {
    pub unsafe fn emplace_back_00a9(
        this: *mut Self,
        __args: *mut SnapshotTableEntry_Type_NoKeyData,
    ) -> *mut SnapshotTableEntry_Type_NoKeyData {
        let a: *mut RecyclingZoneAllocator_da3e = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_8e71::construct_286a(a, Self::end(this).op_deref(), __args);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
        (*__deque_iterator_d9b0::op_dec(&mut Self::end(this))).op_deref()
    }
}

impl deque_5871 {
    pub unsafe fn emplace_back_3499(
        this: *mut Self,
        __args: *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
    ) -> *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData {
        let a: *mut RecyclingZoneAllocator_b59e = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_757a::construct_2f81(a, Self::end(this).op_deref(), *__args);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
        (*__deque_iterator_6457::op_dec(&mut Self::end(this))).op_deref()
    }
}

impl deque_3aec {
    pub unsafe fn emplace_back_e213(
        this: *mut Self,
        __args: *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
    ) -> *mut SnapshotTableEntry_ValueNode_ptr_ObjectField {
        let a: *mut RecyclingZoneAllocator_f760 = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_70e7::construct_ec1c(a, Self::end(this).op_deref(), __args);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
        (*__deque_iterator_8b19::op_dec(&mut Self::end(this))).op_deref()
    }
}

impl deque_536b {
    pub unsafe fn emplace_back_e1a7(
        this: *mut Self,
        __args: *mut SnapshotTableEntry_ValueType_NoKeyData,
    ) -> *mut SnapshotTableEntry_ValueType_NoKeyData {
        let a: *mut RecyclingZoneAllocator_61d1 = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_26cc::construct_9f8e(a, Self::end(this).op_deref(), *__args);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
        (*__deque_iterator_03c9::op_dec(&mut Self::end(this))).op_deref()
    }
}

impl __Cr_deque_State_8b705 {
    pub unsafe fn emplace_back_Container(this: *mut Self, __args: *mut Container) -> *mut State {
        let a: *mut __Cr_allocator_State_e6ba3 = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        __Cr_allocator_traits_allocator_State_59a1e::construct_State_Container_0(
            *a,
            Self::end(this).op_deref(),
            *__args,
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
        (*__deque_iterator_State_State_ptr_4d3b::op_dec(&mut Self::end(this))).op_deref()
    }
}

impl deque___state_i8 {
    pub unsafe fn push_front(this: *mut Self, __v: *mut __state_i8) {
        let a: *mut allocator___state_i8 = Self::__alloc(this);
        if Self::__front_spare(this) == 0 {
            Self::__add_front_capacity(this);
        }
        // __front_spare() >= 1
        let mut t_4: __deque_iterator___state_i8_f415 = Self::begin(this);
        let a_2 = (*__deque_iterator___state_i8_f415::op_dec(&raw mut t_4)).op_deref();
        allocator_traits_allocator___state_i8::construct___state_i8___state_i8_0(*a, a_2, __v);
        (*this).__start_ = (*this).__start_.wrapping_sub(1);
        let p_5 = Self::__size(this);
        *p_5 = (*p_5).wrapping_add(1);
    }
}

impl deque_pair_Tagged_String__i32 {
    pub unsafe fn __append_a3e2(
        this: *mut Self,
        __f: *const pair_Tagged_String__i32,
        __l: *const pair_Tagged_String__i32,
    ) {
        Self::__append_with_size_5bc8(this, __f, distance_75ef(__f, __l) as usize);
    }

    pub unsafe fn __append_with_size_5bc8(this: *mut Self, mut __f: *const pair_Tagged_String__i32, __n: usize) {
        let a: *mut allocator_pair_Tagged_String__i32 = Self::__alloc(this);
        let back_capacity = Self::__back_spare(this);
        if __n > back_capacity {
            Self::__add_back_capacity_usize(this, __n.wrapping_sub(back_capacity));
        }
        // __n <= __back_capacity
        let range_1 =
            deque_pair_Tagged_String__i32___deque_range::new(Self::end(this), Self::end(this).op_add(__n as isize));
        let mut begin_1 = deque_pair_Tagged_String__i32___deque_range::begin(&raw const range_1);
        let end_1 = deque_pair_Tagged_String__i32___deque_range::end(&raw const range_1);
        while op_ne(&raw const begin_1, &raw const end_1) {
            {
                let br = deque_pair_Tagged_String__i32___deque_range::op_deref(&raw const begin_1);
                let mut tx = deque_pair_Tagged_String__i32__ConstructTransaction::new(this, br);
                let ___tx = rt::guard(&raw mut tx);
                while tx.__pos_ != tx.__end_ {
                    allocator_traits_3d40::construct_54a8(*a, __to_address_pair_Tagged_String__i32(tx.__pos_), *__f);
                    tx.__pos_ = tx.__pos_.add(1);
                    __f = __f.add(1);
                }
            }
            deque_pair_Tagged_String__i32___deque_range::op_inc(&raw mut begin_1);
        }
    }
}

impl deque___state_i8 {
    // Create front capacity for one block of elements.
    // Strong guarantee.  Either do it or don't touch anything.
    pub unsafe fn __add_front_capacity(this: *mut Self) {
        let a: *mut allocator___state_i8 = Self::__alloc(this);
        if Self::__back_spare(this) >= 5 {
            (*this).__start_ = (*this).__start_.wrapping_add(5);
            let mut pt = *__split_buffer_pointer_layout_87d5::back(&raw mut (*this).__map_.base);
            __split_buffer___state_i8_ptr_c319::pop_back(&raw mut (*this).__map_);
            __split_buffer___state_i8_ptr_c319::emplace_front___state_i8_ptr_ref(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_87d5::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_87d5::capacity(&raw const (*this).__map_.base)
        {
            // until all buffers are allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_87d5::__front_spare(&raw const (*this).__map_.base) > 0 {
                __split_buffer___state_i8_ptr_c319::emplace_front___state_i8_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_allocator___state_i8::allocate(a, 5),
                );
            } else {
                __split_buffer___state_i8_ptr_c319::emplace_back___state_i8_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_allocator___state_i8::allocate(a, 5),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_pointer_layout_87d5::back(&raw mut (*this).__map_.base);
                __split_buffer___state_i8_ptr_c319::pop_back(&raw mut (*this).__map_);
                __split_buffer___state_i8_ptr_c319::emplace_front___state_i8_ptr_ref(
                    &raw mut (*this).__map_,
                    &raw mut pt_2,
                );
            }
            (*this).__start_ = if __split_buffer_pointer_layout_87d5::size(&raw const (*this).__map_.base) == 1 {
                (5isize / 2) as usize
            } else {
                (*this).__start_.wrapping_add(5)
            };
        } else {
            let mut buf = rt::room!(__split_buffer___state_i8_ptr_c319);
            __split_buffer___state_i8_ptr_c319::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_87d5::capacity(&raw const (*this).__map_.base))
                    .max(1),
                0,
                *__split_buffer_pointer_layout_87d5::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr___state_i8_ptr_3d8a::new_b033(
                allocator_traits_allocator___state_i8::allocate(a, 5),
                __allocator_destructor_allocator___state_i8::new(a, 5),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer___state_i8_ptr_c319::emplace_back___state_i8_ptr(
                &raw mut buf,
                &mut unique_ptr___state_i8_ptr_3d8a::get(&raw const hold),
            );
            unique_ptr___state_i8_ptr_3d8a::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_87d5::begin(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_87d5::end(&raw mut (*this).__map_.base) {
                __split_buffer___state_i8_ptr_c319::emplace_back___state_i8_ptr_ref(&raw mut buf, i);
                i = i.add(1);
            }
            __split_buffer___state_i8_ptr_c319::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
            (*this).__start_ = if __split_buffer_pointer_layout_87d5::size(&raw const (*this).__map_.base) == 1 {
                (5isize / 2) as usize
            } else {
                (*this).__start_.wrapping_add(5)
            };
        }
    }
}

impl __Cr_deque_State_d032c {
    // Create back capacity for one block of elements.
    // Strong guarantee.  Either do it or don't touch anything.
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut __Cr_allocator_State_f7dd1 = Self::__alloc(this);
        if Self::__front_spare(this) >= 32 {
            (*this).__start_ = (*this).__start_.wrapping_sub(32);
            let mut pt = *__split_buffer_State_ptr_3c27::front(&raw mut (*this).__map_);
            __split_buffer_State_ptr_3c27::pop_front(&raw mut (*this).__map_);
            __split_buffer_State_ptr_3c27::emplace_back_State_ptr_ref(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_52cc::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_52cc::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_52cc::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_State_ptr_3c27::emplace_back_State_ptr(
                    &raw mut (*this).__map_,
                    &mut __Cr_allocator_traits_allocator_State_19e6e::allocate(a, 32),
                );
            } else {
                __split_buffer_State_ptr_3c27::emplace_front_State_ptr(
                    &raw mut (*this).__map_,
                    &mut __Cr_allocator_traits_allocator_State_19e6e::allocate(a, 32),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_State_ptr_3c27::front(&raw mut (*this).__map_);
                __split_buffer_State_ptr_3c27::pop_front(&raw mut (*this).__map_);
                __split_buffer_State_ptr_3c27::emplace_back_State_ptr_ref(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_State_ptr_3c27);
            __split_buffer_State_ptr_3c27::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_52cc::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_52cc::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_52cc::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_State_ptr_382b::new_a5a9(
                __Cr_allocator_traits_allocator_State_19e6e::allocate(a, 32),
                __Cr___allocator_destructor_allocator_State_b028e::new(a, 32),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_State_ptr_3c27::emplace_back_State_ptr(
                &raw mut buf,
                &mut unique_ptr_State_ptr_382b::get(&raw const hold),
            );
            unique_ptr_State_ptr_382b::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_52cc::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_52cc::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_State_ptr_3c27::emplace_front_State_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_State_ptr_3c27::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_i32 {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut allocator_i32 = Self::__alloc(this);
        if Self::__front_spare(this) >= 128 {
            (*this).__start_ = (*this).__start_.wrapping_sub(128);
            let mut pt = *__split_buffer_i32_ptr_8d4e::front(&raw mut (*this).__map_);
            __split_buffer_i32_ptr_8d4e::pop_front(&raw mut (*this).__map_);
            __split_buffer_i32_ptr_8d4e::emplace_back_i32_ptr_ref(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_b97a::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_b97a::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_b97a::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_i32_ptr_8d4e::emplace_back_i32_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_allocator_i32::allocate(a, 128),
                );
            } else {
                __split_buffer_i32_ptr_8d4e::emplace_front_i32_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_allocator_i32::allocate(a, 128),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_i32_ptr_8d4e::front(&raw mut (*this).__map_);
                __split_buffer_i32_ptr_8d4e::pop_front(&raw mut (*this).__map_);
                __split_buffer_i32_ptr_8d4e::emplace_back_i32_ptr_ref(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_i32_ptr_8d4e);
            __split_buffer_i32_ptr_8d4e::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_b97a::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_b97a::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_b97a::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_i32_ptr_37ba::new_c2fb(
                allocator_traits_allocator_i32::allocate(a, 128),
                __allocator_destructor_allocator_i32::new(a, 128),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_i32_ptr_8d4e::emplace_back_i32_ptr(
                &raw mut buf,
                &mut unique_ptr_i32_ptr_37ba::get(&raw const hold),
            );
            unique_ptr_i32_ptr_37ba::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_b97a::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_b97a::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_i32_ptr_8d4e::emplace_front_i32_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_i32_ptr_8d4e::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_i32_RecyclingZoneAllocator_i32 {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_i32 = Self::__alloc(this);
        if Self::__front_spare(this) >= 128 {
            (*this).__start_ = (*this).__start_.wrapping_sub(128);
            let mut pt = *__split_buffer_i32_ptr_1938::front(&raw mut (*this).__map_);
            __split_buffer_i32_ptr_1938::pop_front(&raw mut (*this).__map_);
            __split_buffer_i32_ptr_1938::emplace_back_i32_ptr_ref(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_aa93::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_aa93::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_aa93::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_i32_ptr_1938::emplace_back_i32_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_RecyclingZoneAllocator_i32::allocate(a, 128),
                );
            } else {
                __split_buffer_i32_ptr_1938::emplace_front_i32_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_RecyclingZoneAllocator_i32::allocate(a, 128),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_i32_ptr_1938::front(&raw mut (*this).__map_);
                __split_buffer_i32_ptr_1938::pop_front(&raw mut (*this).__map_);
                __split_buffer_i32_ptr_1938::emplace_back_i32_ptr_ref(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_i32_ptr_1938);
            __split_buffer_i32_ptr_1938::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_aa93::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_aa93::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_aa93::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_i32_ptr_9071::new_05fd(
                allocator_traits_RecyclingZoneAllocator_i32::allocate(a, 128),
                __allocator_destructor_RecyclingZoneAllocator_i32::new(a, 128),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_i32_ptr_1938::emplace_back_i32_ptr(
                &raw mut buf,
                &mut unique_ptr_i32_ptr_9071::get(&raw const hold),
            );
            unique_ptr_i32_ptr_9071::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_aa93::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_aa93::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_i32_ptr_1938::emplace_front_i32_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_i32_ptr_1938::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque___state_i8 {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut allocator___state_i8 = Self::__alloc(this);
        if Self::__front_spare(this) >= 5 {
            (*this).__start_ = (*this).__start_.wrapping_sub(5);
            let mut pt = *__split_buffer___state_i8_ptr_c319::front(&raw mut (*this).__map_);
            __split_buffer___state_i8_ptr_c319::pop_front(&raw mut (*this).__map_);
            __split_buffer___state_i8_ptr_c319::emplace_back___state_i8_ptr_ref(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_87d5::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_87d5::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_87d5::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer___state_i8_ptr_c319::emplace_back___state_i8_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_allocator___state_i8::allocate(a, 5),
                );
            } else {
                __split_buffer___state_i8_ptr_c319::emplace_front___state_i8_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_allocator___state_i8::allocate(a, 5),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer___state_i8_ptr_c319::front(&raw mut (*this).__map_);
                __split_buffer___state_i8_ptr_c319::pop_front(&raw mut (*this).__map_);
                __split_buffer___state_i8_ptr_c319::emplace_back___state_i8_ptr_ref(
                    &raw mut (*this).__map_,
                    &raw mut pt_2,
                );
            }
        } else {
            let mut buf = rt::room!(__split_buffer___state_i8_ptr_c319);
            __split_buffer___state_i8_ptr_c319::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_87d5::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_87d5::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_87d5::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr___state_i8_ptr_3d8a::new_b033(
                allocator_traits_allocator___state_i8::allocate(a, 5),
                __allocator_destructor_allocator___state_i8::new(a, 5),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer___state_i8_ptr_c319::emplace_back___state_i8_ptr(
                &raw mut buf,
                &mut unique_ptr___state_i8_ptr_3d8a::get(&raw const hold),
            );
            unique_ptr___state_i8_ptr_3d8a::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_87d5::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_87d5::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer___state_i8_ptr_c319::emplace_front___state_i8_ptr_ref(&raw mut buf, i);
            }
            __split_buffer___state_i8_ptr_c319::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_56e4 {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_120f = Self::__alloc(this);
        if Self::__front_spare(this) >= 32 {
            (*this).__start_ = (*this).__start_.wrapping_sub(32);
            let mut pt = *__split_buffer_fc4a::front(&raw mut (*this).__map_);
            __split_buffer_fc4a::pop_front(&raw mut (*this).__map_);
            __split_buffer_fc4a::emplace_back_f00a(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_777b::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_777b::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_777b::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_fc4a::emplace_back_4f10(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_6213::allocate(a, 32),
                );
            } else {
                __split_buffer_fc4a::emplace_front_3422(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_6213::allocate(a, 32),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_fc4a::front(&raw mut (*this).__map_);
                __split_buffer_fc4a::pop_front(&raw mut (*this).__map_);
                __split_buffer_fc4a::emplace_back_f00a(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_fc4a);
            __split_buffer_fc4a::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_777b::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_777b::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_777b::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_74b1::new_9d28(
                allocator_traits_6213::allocate(a, 32),
                __allocator_destructor_7b21::new(a, 32),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_fc4a::emplace_back_4f10(&raw mut buf, &mut unique_ptr_74b1::get(&raw const hold));
            unique_ptr_74b1::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_777b::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_777b::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_fc4a::emplace_front_6e10(&raw mut buf, i);
            }
            __split_buffer_fc4a::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_pair_i32_V8StackTraceId {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut allocator_pair_i32_V8StackTraceId = Self::__alloc(this);
        if Self::__front_spare(this) >= 12 {
            (*this).__start_ = (*this).__start_.wrapping_sub(12);
            let mut pt = *__split_buffer_46fe::front(&raw mut (*this).__map_);
            __split_buffer_46fe::pop_front(&raw mut (*this).__map_);
            __split_buffer_46fe::emplace_back_pair_i32_V8StackTraceId_ptr_ref(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_d864::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_d864::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_d864::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_46fe::emplace_back_pair_i32_V8StackTraceId_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_4206::allocate(a, 12),
                );
            } else {
                __split_buffer_46fe::emplace_front_pair_i32_V8StackTraceId_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_4206::allocate(a, 12),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_46fe::front(&raw mut (*this).__map_);
                __split_buffer_46fe::pop_front(&raw mut (*this).__map_);
                __split_buffer_46fe::emplace_back_pair_i32_V8StackTraceId_ptr_ref(
                    &raw mut (*this).__map_,
                    &raw mut pt_2,
                );
            }
        } else {
            let mut buf = rt::room!(__split_buffer_46fe);
            __split_buffer_46fe::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_d864::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_d864::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_d864::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_6c9e::new_9031(
                allocator_traits_4206::allocate(a, 12),
                __allocator_destructor_2012::new(a, 12),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_46fe::emplace_back_pair_i32_V8StackTraceId_ptr(
                &raw mut buf,
                &mut unique_ptr_6c9e::get(&raw const hold),
            );
            unique_ptr_6c9e::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_d864::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_d864::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_46fe::emplace_front_pair_i32_V8StackTraceId_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_46fe::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_pair_usize_usize {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut allocator_pair_usize_usize = Self::__alloc(this);
        if Self::__front_spare(this) >= 32 {
            (*this).__start_ = (*this).__start_.wrapping_sub(32);
            let mut pt = *__split_buffer_4b9f::front(&raw mut (*this).__map_);
            __split_buffer_4b9f::pop_front(&raw mut (*this).__map_);
            __split_buffer_4b9f::emplace_back_pair_usize_usize_ptr_ref(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_92ad::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_92ad::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_92ad::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_4b9f::emplace_back_pair_usize_usize_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_allocator_pair_usize_usize::allocate(a, 32),
                );
            } else {
                __split_buffer_4b9f::emplace_front_pair_usize_usize_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_allocator_pair_usize_usize::allocate(a, 32),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_4b9f::front(&raw mut (*this).__map_);
                __split_buffer_4b9f::pop_front(&raw mut (*this).__map_);
                __split_buffer_4b9f::emplace_back_pair_usize_usize_ptr_ref(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_4b9f);
            __split_buffer_4b9f::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_92ad::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_92ad::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_92ad::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_0868::new_c82b(
                allocator_traits_allocator_pair_usize_usize::allocate(a, 32),
                __allocator_destructor_allocator_pair_usize_usize::new(a, 32),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_4b9f::emplace_back_pair_usize_usize_ptr(
                &raw mut buf,
                &mut unique_ptr_0868::get(&raw const hold),
            );
            unique_ptr_0868::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_92ad::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_92ad::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_4b9f::emplace_front_pair_usize_usize_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_4b9f::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_pair_Tagged_String__i32 {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut allocator_pair_Tagged_String__i32 = Self::__alloc(this);
        if Self::__front_spare(this) >= 32 {
            (*this).__start_ = (*this).__start_.wrapping_sub(32);
            let mut pt = *__split_buffer_4b14::front(&raw mut (*this).__map_);
            __split_buffer_4b14::pop_front(&raw mut (*this).__map_);
            __split_buffer_4b14::emplace_back_pair_Tagged_String__i32_ptr_ref(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_35c8::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_35c8::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_35c8::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_4b14::emplace_back_pair_Tagged_String__i32_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_3d40::allocate(a, 32),
                );
            } else {
                __split_buffer_4b14::emplace_front_pair_Tagged_String__i32_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_3d40::allocate(a, 32),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_4b14::front(&raw mut (*this).__map_);
                __split_buffer_4b14::pop_front(&raw mut (*this).__map_);
                __split_buffer_4b14::emplace_back_pair_Tagged_String__i32_ptr_ref(
                    &raw mut (*this).__map_,
                    &raw mut pt_2,
                );
            }
        } else {
            let mut buf = rt::room!(__split_buffer_4b14);
            __split_buffer_4b14::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_35c8::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_35c8::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_35c8::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_b137::new_9a76(
                allocator_traits_3d40::allocate(a, 32),
                __allocator_destructor_3059::new(a, 32),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_4b14::emplace_back_pair_Tagged_String__i32_ptr(
                &raw mut buf,
                &mut unique_ptr_b137::get(&raw const hold),
            );
            unique_ptr_b137::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_35c8::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_35c8::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_4b14::emplace_front_pair_Tagged_String__i32_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_4b14::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_pair_Nestability_unique_ptr_Task {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut allocator_pair_Nestability_unique_ptr_Task = Self::__alloc(this);
        if Self::__front_spare(this) >= 32 {
            (*this).__start_ = (*this).__start_.wrapping_sub(32);
            let mut pt = *__split_buffer_9d88::front(&raw mut (*this).__map_);
            __split_buffer_9d88::pop_front(&raw mut (*this).__map_);
            __split_buffer_9d88::emplace_back_8bc3(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_7054::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_7054::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_7054::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_9d88::emplace_back_5aeb(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_ca48::allocate(a, 32),
                );
            } else {
                __split_buffer_9d88::emplace_front_fd26(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_ca48::allocate(a, 32),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_9d88::front(&raw mut (*this).__map_);
                __split_buffer_9d88::pop_front(&raw mut (*this).__map_);
                __split_buffer_9d88::emplace_back_8bc3(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_9d88);
            __split_buffer_9d88::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_7054::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_7054::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_7054::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_ea35::new_667d(
                allocator_traits_ca48::allocate(a, 32),
                __allocator_destructor_309f::new(a, 32),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_9d88::emplace_back_5aeb(&raw mut buf, &mut unique_ptr_ea35::get(&raw const hold));
            unique_ptr_ea35::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_7054::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_7054::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_9d88::emplace_front_d602(&raw mut buf, i);
            }
            __split_buffer_9d88::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_pair_fn_void_ptr {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut __Cr_allocator_pair_fn_void_ptr_54781 = Self::__alloc(this);
        if Self::__front_spare(this) >= 32 {
            (*this).__start_ = (*this).__start_.wrapping_sub(32);
            let mut pt = *__split_buffer_e6cb::front(&raw mut (*this).__map_);
            __split_buffer_e6cb::pop_front(&raw mut (*this).__map_);
            __split_buffer_e6cb::emplace_back_pair_fn_void_ptr_ptr_ref(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_ec4b::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_ec4b::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_ec4b::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_e6cb::emplace_back_pair_fn_void_ptr_ptr(
                    &raw mut (*this).__map_,
                    &mut __Cr_allocator_traits_allocator_pair_fn_void_ptr_59f4f::allocate(a, 32),
                );
            } else {
                __split_buffer_e6cb::emplace_front_pair_fn_void_ptr_ptr(
                    &raw mut (*this).__map_,
                    &mut __Cr_allocator_traits_allocator_pair_fn_void_ptr_59f4f::allocate(a, 32),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_e6cb::front(&raw mut (*this).__map_);
                __split_buffer_e6cb::pop_front(&raw mut (*this).__map_);
                __split_buffer_e6cb::emplace_back_pair_fn_void_ptr_ptr_ref(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_e6cb);
            __split_buffer_e6cb::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_ec4b::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_ec4b::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_ec4b::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_5217::new_a3d6(
                __Cr_allocator_traits_allocator_pair_fn_void_ptr_59f4f::allocate(a, 32),
                __allocator_destructor_allocator_pair_fn_void_ptr::new(a, 32),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_e6cb::emplace_back_pair_fn_void_ptr_ptr(
                &raw mut buf,
                &mut unique_ptr_5217::get(&raw const hold),
            );
            unique_ptr_5217::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_ec4b::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_ec4b::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_e6cb::emplace_front_pair_fn_void_ptr_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_e6cb::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_unique_ptr_IdleTask {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut allocator_unique_ptr_IdleTask = Self::__alloc(this);
        if Self::__front_spare(this) >= 64 {
            (*this).__start_ = (*this).__start_.wrapping_sub(64);
            let mut pt = *__split_buffer_100a::front(&raw mut (*this).__map_);
            __split_buffer_100a::pop_front(&raw mut (*this).__map_);
            __split_buffer_100a::emplace_back_unique_ptr_IdleTask_ptr_ref(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_9a46::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_9a46::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_9a46::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_100a::emplace_back_unique_ptr_IdleTask_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_allocator_unique_ptr_IdleTask::allocate(a, 64),
                );
            } else {
                __split_buffer_100a::emplace_front_unique_ptr_IdleTask_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_allocator_unique_ptr_IdleTask::allocate(a, 64),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_100a::front(&raw mut (*this).__map_);
                __split_buffer_100a::pop_front(&raw mut (*this).__map_);
                __split_buffer_100a::emplace_back_unique_ptr_IdleTask_ptr_ref(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_100a);
            __split_buffer_100a::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_9a46::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_9a46::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_9a46::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_39d8::new_bc50(
                allocator_traits_allocator_unique_ptr_IdleTask::allocate(a, 64),
                __allocator_destructor_allocator_unique_ptr_IdleTask::new(a, 64),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_100a::emplace_back_unique_ptr_IdleTask_ptr(
                &raw mut buf,
                &mut unique_ptr_39d8::get(&raw const hold),
            );
            unique_ptr_39d8::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_9a46::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_9a46::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_100a::emplace_front_unique_ptr_IdleTask_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_100a::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_unique_ptr_Task {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut allocator_unique_ptr_Task = Self::__alloc(this);
        if Self::__front_spare(this) >= 64 {
            (*this).__start_ = (*this).__start_.wrapping_sub(64);
            let mut pt = *__split_buffer_6380::front(&raw mut (*this).__map_);
            __split_buffer_6380::pop_front(&raw mut (*this).__map_);
            __split_buffer_6380::emplace_back_unique_ptr_Task_ptr_ref(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_650e::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_650e::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_650e::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_6380::emplace_back_unique_ptr_Task_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_allocator_unique_ptr_Task::allocate(a, 64),
                );
            } else {
                __split_buffer_6380::emplace_front_unique_ptr_Task_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_allocator_unique_ptr_Task::allocate(a, 64),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_6380::front(&raw mut (*this).__map_);
                __split_buffer_6380::pop_front(&raw mut (*this).__map_);
                __split_buffer_6380::emplace_back_unique_ptr_Task_ptr_ref(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_6380);
            __split_buffer_6380::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_650e::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_650e::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_650e::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_a120::new_9044(
                allocator_traits_allocator_unique_ptr_Task::allocate(a, 64),
                __allocator_destructor_allocator_unique_ptr_Task::new(a, 64),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_6380::emplace_back_unique_ptr_Task_ptr(
                &raw mut buf,
                &mut unique_ptr_a120::get(&raw const hold),
            );
            unique_ptr_a120::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_650e::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_650e::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_6380::emplace_front_unique_ptr_Task_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_6380::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_0f0e {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut allocator_8103 = Self::__alloc(this);
        if Self::__front_spare(this) >= 64 {
            (*this).__start_ = (*this).__start_.wrapping_sub(64);
            let mut pt = *__split_buffer_1a8e::front(&raw mut (*this).__map_);
            __split_buffer_1a8e::pop_front(&raw mut (*this).__map_);
            __split_buffer_1a8e::emplace_back_2637(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_2eb2::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_2eb2::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_2eb2::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_1a8e::emplace_back_4c88(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_c11d::allocate(a, 64),
                );
            } else {
                __split_buffer_1a8e::emplace_front_7ae0(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_c11d::allocate(a, 64),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_1a8e::front(&raw mut (*this).__map_);
                __split_buffer_1a8e::pop_front(&raw mut (*this).__map_);
                __split_buffer_1a8e::emplace_back_2637(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_1a8e);
            __split_buffer_1a8e::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_2eb2::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_2eb2::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_2eb2::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_65b5::new_b15c(
                allocator_traits_c11d::allocate(a, 64),
                __allocator_destructor_6193::new(a, 64),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_1a8e::emplace_back_4c88(&raw mut buf, &mut unique_ptr_65b5::get(&raw const hold));
            unique_ptr_65b5::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_2eb2::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_2eb2::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_1a8e::emplace_front_00e6(&raw mut buf, i);
            }
            __split_buffer_1a8e::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_unique_ptr_DelayedEventBase {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut allocator_unique_ptr_DelayedEventBase = Self::__alloc(this);
        if Self::__front_spare(this) >= 64 {
            (*this).__start_ = (*this).__start_.wrapping_sub(64);
            let mut pt = *__split_buffer_d258::front(&raw mut (*this).__map_);
            __split_buffer_d258::pop_front(&raw mut (*this).__map_);
            __split_buffer_d258::emplace_back_db39(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_c799::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_c799::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_c799::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_d258::emplace_back_unique_ptr_DelayedEventBase_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_2b48::allocate(a, 64),
                );
            } else {
                __split_buffer_d258::emplace_front_unique_ptr_DelayedEventBase_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_2b48::allocate(a, 64),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_d258::front(&raw mut (*this).__map_);
                __split_buffer_d258::pop_front(&raw mut (*this).__map_);
                __split_buffer_d258::emplace_back_db39(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_d258);
            __split_buffer_d258::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_c799::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_c799::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_c799::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_58c3::new_e712(
                allocator_traits_2b48::allocate(a, 64),
                __allocator_destructor_0c37::new(a, 64),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_d258::emplace_back_unique_ptr_DelayedEventBase_ptr(
                &raw mut buf,
                &mut unique_ptr_58c3::get(&raw const hold),
            );
            unique_ptr_58c3::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_c799::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_c799::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_d258::emplace_front_6212(&raw mut buf, i);
            }
            __split_buffer_d258::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_unique_ptr_V8ConsoleMessage {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut allocator_unique_ptr_V8ConsoleMessage = Self::__alloc(this);
        if Self::__front_spare(this) >= 64 {
            (*this).__start_ = (*this).__start_.wrapping_sub(64);
            let mut pt = *__split_buffer_e572::front(&raw mut (*this).__map_);
            __split_buffer_e572::pop_front(&raw mut (*this).__map_);
            __split_buffer_e572::emplace_back_a392(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_30a0::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_30a0::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_30a0::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_e572::emplace_back_unique_ptr_V8ConsoleMessage_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_319e::allocate(a, 64),
                );
            } else {
                __split_buffer_e572::emplace_front_unique_ptr_V8ConsoleMessage_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_319e::allocate(a, 64),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_e572::front(&raw mut (*this).__map_);
                __split_buffer_e572::pop_front(&raw mut (*this).__map_);
                __split_buffer_e572::emplace_back_a392(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_e572);
            __split_buffer_e572::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_30a0::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_30a0::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_30a0::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_86e5::new_519b(
                allocator_traits_319e::allocate(a, 64),
                __allocator_destructor_b2ab::new(a, 64),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_e572::emplace_back_unique_ptr_V8ConsoleMessage_ptr(
                &raw mut buf,
                &mut unique_ptr_86e5::get(&raw const hold),
            );
            unique_ptr_86e5::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_30a0::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_30a0::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_e572::emplace_front_0b29(&raw mut buf, i);
            }
            __split_buffer_e572::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_vector_DeserializationUnit {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut allocator_vector_DeserializationUnit = Self::__alloc(this);
        if Self::__front_spare(this) >= 21 {
            (*this).__start_ = (*this).__start_.wrapping_sub(21);
            let mut pt = *__split_buffer_d53f::front(&raw mut (*this).__map_);
            __split_buffer_d53f::pop_front(&raw mut (*this).__map_);
            __split_buffer_d53f::emplace_back_fb50(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_7c18::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_7c18::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_7c18::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_d53f::emplace_back_vector_DeserializationUnit_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_a53d::allocate(a, 21),
                );
            } else {
                __split_buffer_d53f::emplace_front_vector_DeserializationUnit_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_a53d::allocate(a, 21),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_d53f::front(&raw mut (*this).__map_);
                __split_buffer_d53f::pop_front(&raw mut (*this).__map_);
                __split_buffer_d53f::emplace_back_fb50(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_d53f);
            __split_buffer_d53f::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_7c18::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_7c18::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_7c18::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_e522::new_48c7(
                allocator_traits_a53d::allocate(a, 21),
                __allocator_destructor_23b0::new(a, 21),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_d53f::emplace_back_vector_DeserializationUnit_ptr(
                &raw mut buf,
                &mut unique_ptr_e522::get(&raw const hold),
            );
            unique_ptr_e522::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_7c18::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_7c18::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_d53f::emplace_front_a858(&raw mut buf, i);
            }
            __split_buffer_d53f::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_usize_2cf9 {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_usize = Self::__alloc(this);
        if Self::__front_spare(this) >= 64 {
            (*this).__start_ = (*this).__start_.wrapping_sub(64);
            let mut pt = *__split_buffer_usize_ptr_67df::front(&raw mut (*this).__map_);
            __split_buffer_usize_ptr_67df::pop_front(&raw mut (*this).__map_);
            __split_buffer_usize_ptr_67df::emplace_back_usize_ptr_ref(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_6df9::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_6df9::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_6df9::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_usize_ptr_67df::emplace_back_usize_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_RecyclingZoneAllocator_usize::allocate(a, 64),
                );
            } else {
                __split_buffer_usize_ptr_67df::emplace_front_usize_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_RecyclingZoneAllocator_usize::allocate(a, 64),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_usize_ptr_67df::front(&raw mut (*this).__map_);
                __split_buffer_usize_ptr_67df::pop_front(&raw mut (*this).__map_);
                __split_buffer_usize_ptr_67df::emplace_back_usize_ptr_ref(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_usize_ptr_67df);
            __split_buffer_usize_ptr_67df::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_6df9::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_6df9::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_6df9::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_usize_ptr_3965::new_e14d(
                allocator_traits_RecyclingZoneAllocator_usize::allocate(a, 64),
                __allocator_destructor_RecyclingZoneAllocator_usize::new(a, 64),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_usize_ptr_67df::emplace_back_usize_ptr(
                &raw mut buf,
                &mut unique_ptr_usize_ptr_3965::get(&raw const hold),
            );
            unique_ptr_usize_ptr_3965::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_6df9::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_6df9::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_usize_ptr_67df::emplace_front_usize_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_usize_ptr_67df::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_Node {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut allocator_Node = Self::__alloc(this);
        if Self::__front_spare(this) >= 5 {
            (*this).__start_ = (*this).__start_.wrapping_sub(5);
            let mut pt = *__split_buffer_Node_ptr_b42b::front(&raw mut (*this).__map_);
            __split_buffer_Node_ptr_b42b::pop_front(&raw mut (*this).__map_);
            __split_buffer_Node_ptr_b42b::emplace_back_Node_ptr_ref(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_f0b3::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_f0b3::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_f0b3::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_Node_ptr_b42b::emplace_back_Node_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_allocator_Node::allocate(a, 5),
                );
            } else {
                __split_buffer_Node_ptr_b42b::emplace_front_Node_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_allocator_Node::allocate(a, 5),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_Node_ptr_b42b::front(&raw mut (*this).__map_);
                __split_buffer_Node_ptr_b42b::pop_front(&raw mut (*this).__map_);
                __split_buffer_Node_ptr_b42b::emplace_back_Node_ptr_ref(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_Node_ptr_b42b);
            __split_buffer_Node_ptr_b42b::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_f0b3::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_f0b3::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_f0b3::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_Node_ptr_6461::new_e928(
                allocator_traits_allocator_Node::allocate(a, 5),
                __allocator_destructor_allocator_Node::new(a, 5),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_Node_ptr_b42b::emplace_back_Node_ptr(
                &raw mut buf,
                &mut unique_ptr_Node_ptr_6461::get(&raw const hold),
            );
            unique_ptr_Node_ptr_6461::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_f0b3::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_f0b3::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_Node_ptr_b42b::emplace_front_Node_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_Node_ptr_b42b::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_SampleInfo {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut allocator_SampleInfo = Self::__alloc(this);
        if Self::__front_spare(this) >= 9 {
            (*this).__start_ = (*this).__start_.wrapping_sub(9);
            let mut pt = *__split_buffer_SampleInfo_ptr_bb7d::front(&raw mut (*this).__map_);
            __split_buffer_SampleInfo_ptr_bb7d::pop_front(&raw mut (*this).__map_);
            __split_buffer_SampleInfo_ptr_bb7d::emplace_back_SampleInfo_ptr_ref(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_22b6::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_22b6::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_22b6::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_SampleInfo_ptr_bb7d::emplace_back_SampleInfo_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_allocator_SampleInfo::allocate(a, 9),
                );
            } else {
                __split_buffer_SampleInfo_ptr_bb7d::emplace_front_SampleInfo_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_allocator_SampleInfo::allocate(a, 9),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_SampleInfo_ptr_bb7d::front(&raw mut (*this).__map_);
                __split_buffer_SampleInfo_ptr_bb7d::pop_front(&raw mut (*this).__map_);
                __split_buffer_SampleInfo_ptr_bb7d::emplace_back_SampleInfo_ptr_ref(
                    &raw mut (*this).__map_,
                    &raw mut pt_2,
                );
            }
        } else {
            let mut buf = rt::room!(__split_buffer_SampleInfo_ptr_bb7d);
            __split_buffer_SampleInfo_ptr_bb7d::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_22b6::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_22b6::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_22b6::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_SampleInfo_ptr_1e6a::new_37b7(
                allocator_traits_allocator_SampleInfo::allocate(a, 9),
                __allocator_destructor_allocator_SampleInfo::new(a, 9),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_SampleInfo_ptr_bb7d::emplace_back_SampleInfo_ptr(
                &raw mut buf,
                &mut unique_ptr_SampleInfo_ptr_1e6a::get(&raw const hold),
            );
            unique_ptr_SampleInfo_ptr_1e6a::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_22b6::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_22b6::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_SampleInfo_ptr_bb7d::emplace_front_SampleInfo_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_SampleInfo_ptr_bb7d::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_d2bf {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_DeoptimizationLiteral = Self::__alloc(this);
        if Self::__front_spare(this) >= 32 {
            (*this).__start_ = (*this).__start_.wrapping_sub(32);
            let mut pt = *__split_buffer_8363::front(&raw mut (*this).__map_);
            __split_buffer_8363::pop_front(&raw mut (*this).__map_);
            __split_buffer_8363::emplace_back_DeoptimizationLiteral_ptr_ref(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_555e::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_555e::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_555e::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_8363::emplace_back_DeoptimizationLiteral_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_414e::allocate(a, 32),
                );
            } else {
                __split_buffer_8363::emplace_front_DeoptimizationLiteral_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_414e::allocate(a, 32),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_8363::front(&raw mut (*this).__map_);
                __split_buffer_8363::pop_front(&raw mut (*this).__map_);
                __split_buffer_8363::emplace_back_DeoptimizationLiteral_ptr_ref(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_8363);
            __split_buffer_8363::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_555e::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_555e::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_555e::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_cd53::new_12ff(
                allocator_traits_414e::allocate(a, 32),
                __allocator_destructor_3197::new(a, 32),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_8363::emplace_back_DeoptimizationLiteral_ptr(
                &raw mut buf,
                &mut unique_ptr_cd53::get(&raw const hold),
            );
            unique_ptr_cd53::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_555e::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_555e::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_8363::emplace_front_DeoptimizationLiteral_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_8363::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_bdaa {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_0574 = Self::__alloc(this);
        if Self::__front_spare(this) >= 64 {
            (*this).__start_ = (*this).__start_.wrapping_sub(64);
            let mut pt = *__split_buffer_9c99::front(&raw mut (*this).__map_);
            __split_buffer_9c99::pop_front(&raw mut (*this).__map_);
            __split_buffer_9c99::emplace_back_c441(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_1eb4::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_1eb4::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_1eb4::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_9c99::emplace_back_2432(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_b058::allocate(a, 64),
                );
            } else {
                __split_buffer_9c99::emplace_front_4aa6(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_b058::allocate(a, 64),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_9c99::front(&raw mut (*this).__map_);
                __split_buffer_9c99::pop_front(&raw mut (*this).__map_);
                __split_buffer_9c99::emplace_back_c441(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_9c99);
            __split_buffer_9c99::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_1eb4::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_1eb4::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_1eb4::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_a184::new_dd91(
                allocator_traits_b058::allocate(a, 64),
                __allocator_destructor_99a7::new(a, 64),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_9c99::emplace_back_2432(&raw mut buf, &mut unique_ptr_a184::get(&raw const hold));
            unique_ptr_a184::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_1eb4::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_1eb4::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_9c99::emplace_front_faaf(&raw mut buf, i);
            }
            __split_buffer_9c99::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_49b7 {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_Handle_TrustedObject = Self::__alloc(this);
        if Self::__front_spare(this) >= 64 {
            (*this).__start_ = (*this).__start_.wrapping_sub(64);
            let mut pt = *__split_buffer_7559::front(&raw mut (*this).__map_);
            __split_buffer_7559::pop_front(&raw mut (*this).__map_);
            __split_buffer_7559::emplace_back_Handle_TrustedObject_ptr_ref(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_bc2d::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_bc2d::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_bc2d::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_7559::emplace_back_Handle_TrustedObject_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_5091::allocate(a, 64),
                );
            } else {
                __split_buffer_7559::emplace_front_Handle_TrustedObject_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_5091::allocate(a, 64),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_7559::front(&raw mut (*this).__map_);
                __split_buffer_7559::pop_front(&raw mut (*this).__map_);
                __split_buffer_7559::emplace_back_Handle_TrustedObject_ptr_ref(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_7559);
            __split_buffer_7559::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_bc2d::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_bc2d::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_bc2d::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_dc4a::new_c543(
                allocator_traits_5091::allocate(a, 64),
                __allocator_destructor_3196::new(a, 64),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_7559::emplace_back_Handle_TrustedObject_ptr(
                &raw mut buf,
                &mut unique_ptr_dc4a::get(&raw const hold),
            );
            unique_ptr_dc4a::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_bc2d::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_bc2d::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_7559::emplace_front_Handle_TrustedObject_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_7559::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_HeapEntry {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut allocator_HeapEntry = Self::__alloc(this);
        if Self::__front_spare(this) >= 12 {
            (*this).__start_ = (*this).__start_.wrapping_sub(12);
            let mut pt = *__split_buffer_HeapEntry_ptr_dcd5::front(&raw mut (*this).__map_);
            __split_buffer_HeapEntry_ptr_dcd5::pop_front(&raw mut (*this).__map_);
            __split_buffer_HeapEntry_ptr_dcd5::emplace_back_HeapEntry_ptr_ref(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_8038::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_8038::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_8038::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_HeapEntry_ptr_dcd5::emplace_back_HeapEntry_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_allocator_HeapEntry::allocate(a, 12),
                );
            } else {
                __split_buffer_HeapEntry_ptr_dcd5::emplace_front_HeapEntry_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_allocator_HeapEntry::allocate(a, 12),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_HeapEntry_ptr_dcd5::front(&raw mut (*this).__map_);
                __split_buffer_HeapEntry_ptr_dcd5::pop_front(&raw mut (*this).__map_);
                __split_buffer_HeapEntry_ptr_dcd5::emplace_back_HeapEntry_ptr_ref(
                    &raw mut (*this).__map_,
                    &raw mut pt_2,
                );
            }
        } else {
            let mut buf = rt::room!(__split_buffer_HeapEntry_ptr_dcd5);
            __split_buffer_HeapEntry_ptr_dcd5::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_8038::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_8038::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_8038::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_HeapEntry_ptr_b086::new_61ee(
                allocator_traits_allocator_HeapEntry::allocate(a, 12),
                __allocator_destructor_allocator_HeapEntry::new(a, 12),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_HeapEntry_ptr_dcd5::emplace_back_HeapEntry_ptr(
                &raw mut buf,
                &mut unique_ptr_HeapEntry_ptr_b086::get(&raw const hold),
            );
            unique_ptr_HeapEntry_ptr_b086::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_8038::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_8038::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_HeapEntry_ptr_dcd5::emplace_front_HeapEntry_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_HeapEntry_ptr_dcd5::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_HeapGraphEdge {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut allocator_HeapGraphEdge = Self::__alloc(this);
        if Self::__front_spare(this) >= 21 {
            (*this).__start_ = (*this).__start_.wrapping_sub(21);
            let mut pt = *__split_buffer_49cb::front(&raw mut (*this).__map_);
            __split_buffer_49cb::pop_front(&raw mut (*this).__map_);
            __split_buffer_49cb::emplace_back_HeapGraphEdge_ptr_ref(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_24ef::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_24ef::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_24ef::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_49cb::emplace_back_HeapGraphEdge_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_allocator_HeapGraphEdge::allocate(a, 21),
                );
            } else {
                __split_buffer_49cb::emplace_front_HeapGraphEdge_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_allocator_HeapGraphEdge::allocate(a, 21),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_49cb::front(&raw mut (*this).__map_);
                __split_buffer_49cb::pop_front(&raw mut (*this).__map_);
                __split_buffer_49cb::emplace_back_HeapGraphEdge_ptr_ref(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_49cb);
            __split_buffer_49cb::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_24ef::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_24ef::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_24ef::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = __Cr_unique_ptr_017f_4017f::new_db11(
                allocator_traits_allocator_HeapGraphEdge::allocate(a, 21),
                __allocator_destructor_allocator_HeapGraphEdge::new(a, 21),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_49cb::emplace_back_HeapGraphEdge_ptr(
                &raw mut buf,
                &mut __Cr_unique_ptr_017f_4017f::get(&raw const hold),
            );
            __Cr_unique_ptr_017f_4017f::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_24ef::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_24ef::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_49cb::emplace_front_HeapGraphEdge_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_49cb::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_CompressedEntry_0ded {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_CompressedEntry = Self::__alloc(this);
        if Self::__front_spare(this) >= 16 {
            (*this).__start_ = (*this).__start_.wrapping_sub(16);
            let mut pt = *__split_buffer_219a::front(&raw mut (*this).__map_);
            __split_buffer_219a::pop_front(&raw mut (*this).__map_);
            __split_buffer_219a::emplace_back_CompressedEntry_ptr_ref(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_8327::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_8327::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_8327::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_219a::emplace_back_CompressedEntry_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_6095::allocate(a, 16),
                );
            } else {
                __split_buffer_219a::emplace_front_CompressedEntry_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_6095::allocate(a, 16),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_219a::front(&raw mut (*this).__map_);
                __split_buffer_219a::pop_front(&raw mut (*this).__map_);
                __split_buffer_219a::emplace_back_CompressedEntry_ptr_ref(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_219a);
            __split_buffer_219a::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_8327::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_8327::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_8327::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_6335::new_57f8(
                allocator_traits_6095::allocate(a, 16),
                __allocator_destructor_fdc4::new(a, 16),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_219a::emplace_back_CompressedEntry_ptr(
                &raw mut buf,
                &mut unique_ptr_6335::get(&raw const hold),
            );
            unique_ptr_6335::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_8327::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_8327::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_219a::emplace_front_CompressedEntry_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_219a::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_TurbofanCompilationJob_ptr {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut allocator_TurbofanCompilationJob_ptr = Self::__alloc(this);
        if Self::__front_spare(this) >= 64 {
            (*this).__start_ = (*this).__start_.wrapping_sub(64);
            let mut pt = *__split_buffer_0893::front(&raw mut (*this).__map_);
            __split_buffer_0893::pop_front(&raw mut (*this).__map_);
            __split_buffer_0893::emplace_back_9d64(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_b1ab::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_b1ab::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_b1ab::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_0893::emplace_back_TurbofanCompilationJob_ptr_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_cd8a::allocate(a, 64),
                );
            } else {
                __split_buffer_0893::emplace_front_TurbofanCompilationJob_ptr_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_cd8a::allocate(a, 64),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_0893::front(&raw mut (*this).__map_);
                __split_buffer_0893::pop_front(&raw mut (*this).__map_);
                __split_buffer_0893::emplace_back_9d64(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_0893);
            __split_buffer_0893::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_b1ab::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_b1ab::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_b1ab::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_a302::new_1107(
                allocator_traits_cd8a::allocate(a, 64),
                __allocator_destructor_9cdc::new(a, 64),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_0893::emplace_back_TurbofanCompilationJob_ptr_ptr(
                &raw mut buf,
                &mut unique_ptr_a302::get(&raw const hold),
            );
            unique_ptr_a302::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_b1ab::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_b1ab::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_0893::emplace_front_7226(&raw mut buf, i);
            }
            __split_buffer_0893::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_BasicBlock_ptr_10e1 {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_BasicBlock_ptr = Self::__alloc(this);
        if Self::__front_spare(this) >= 64 {
            (*this).__start_ = (*this).__start_.wrapping_sub(64);
            let mut pt = *__split_buffer_47f9::front(&raw mut (*this).__map_);
            __split_buffer_47f9::pop_front(&raw mut (*this).__map_);
            __split_buffer_47f9::emplace_back_BasicBlock_ptr_ptr_ref(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_1c3d::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_1c3d::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_1c3d::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_47f9::emplace_back_BasicBlock_ptr_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_4621::allocate(a, 64),
                );
            } else {
                __split_buffer_47f9::emplace_front_BasicBlock_ptr_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_4621::allocate(a, 64),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_47f9::front(&raw mut (*this).__map_);
                __split_buffer_47f9::pop_front(&raw mut (*this).__map_);
                __split_buffer_47f9::emplace_back_BasicBlock_ptr_ptr_ref(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_47f9);
            __split_buffer_47f9::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_1c3d::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_1c3d::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_1c3d::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_0048::new_29a1(
                allocator_traits_4621::allocate(a, 64),
                __allocator_destructor_b746::new(a, 64),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_47f9::emplace_back_BasicBlock_ptr_ptr(
                &raw mut buf,
                &mut unique_ptr_0048::get(&raw const hold),
            );
            unique_ptr_0048::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_1c3d::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_1c3d::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_47f9::emplace_front_BasicBlock_ptr_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_47f9::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_LoopStackEntry_c079 {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_LoopStackEntry = Self::__alloc(this);
        if Self::__front_spare(this) >= 64 {
            (*this).__start_ = (*this).__start_.wrapping_sub(64);
            let mut pt = *__split_buffer_3d08::front(&raw mut (*this).__map_);
            __split_buffer_3d08::pop_front(&raw mut (*this).__map_);
            __split_buffer_3d08::emplace_back_LoopStackEntry_ptr_ref(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_4467::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_4467::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_4467::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_3d08::emplace_back_LoopStackEntry_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_55c9::allocate(a, 64),
                );
            } else {
                __split_buffer_3d08::emplace_front_LoopStackEntry_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_55c9::allocate(a, 64),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_3d08::front(&raw mut (*this).__map_);
                __split_buffer_3d08::pop_front(&raw mut (*this).__map_);
                __split_buffer_3d08::emplace_back_LoopStackEntry_ptr_ref(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_3d08);
            __split_buffer_3d08::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_4467::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_4467::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_4467::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_0fe6::new_e5b7(
                allocator_traits_55c9::allocate(a, 64),
                __allocator_destructor_a98b::new(a, 64),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_3d08::emplace_back_LoopStackEntry_ptr(
                &raw mut buf,
                &mut unique_ptr_0fe6::get(&raw const hold),
            );
            unique_ptr_0fe6::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_4467::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_4467::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_3d08::emplace_front_LoopStackEntry_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_3d08::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_ExceptionHandler_bb29 {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_ExceptionHandler = Self::__alloc(this);
        if Self::__front_spare(this) >= 32 {
            (*this).__start_ = (*this).__start_.wrapping_sub(32);
            let mut pt = *__split_buffer_e853::front(&raw mut (*this).__map_);
            __split_buffer_e853::pop_front(&raw mut (*this).__map_);
            __split_buffer_e853::emplace_back_ExceptionHandler_ptr_ref(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_9dce::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_9dce::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_9dce::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_e853::emplace_back_ExceptionHandler_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_8ab7::allocate(a, 32),
                );
            } else {
                __split_buffer_e853::emplace_front_ExceptionHandler_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_8ab7::allocate(a, 32),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_e853::front(&raw mut (*this).__map_);
                __split_buffer_e853::pop_front(&raw mut (*this).__map_);
                __split_buffer_e853::emplace_back_ExceptionHandler_ptr_ref(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_e853);
            __split_buffer_e853::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_9dce::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_9dce::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_9dce::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_7699::new_85b6(
                allocator_traits_8ab7::allocate(a, 32),
                __allocator_destructor_bcb0::new(a, 32),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_e853::emplace_back_ExceptionHandler_ptr(
                &raw mut buf,
                &mut unique_ptr_7699::get(&raw const hold),
            );
            unique_ptr_7699::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_9dce::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_9dce::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_e853::emplace_front_ExceptionHandler_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_e853::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_IteratorsStates_9124 {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_IteratorsStates = Self::__alloc(this);
        if Self::__front_spare(this) >= 12 {
            (*this).__start_ = (*this).__start_.wrapping_sub(12);
            let mut pt = *__split_buffer_e74c::front(&raw mut (*this).__map_);
            __split_buffer_e74c::pop_front(&raw mut (*this).__map_);
            __split_buffer_e74c::emplace_back_IteratorsStates_ptr_ref(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_b9f3::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_b9f3::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_b9f3::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_e74c::emplace_back_IteratorsStates_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_3414::allocate(a, 12),
                );
            } else {
                __split_buffer_e74c::emplace_front_IteratorsStates_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_3414::allocate(a, 12),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_e74c::front(&raw mut (*this).__map_);
                __split_buffer_e74c::pop_front(&raw mut (*this).__map_);
                __split_buffer_e74c::emplace_back_IteratorsStates_ptr_ref(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_e74c);
            __split_buffer_e74c::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_b9f3::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_b9f3::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_b9f3::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_5ddf::new_e442(
                allocator_traits_3414::allocate(a, 12),
                __allocator_destructor_0468::new(a, 12),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_e74c::emplace_back_IteratorsStates_ptr(
                &raw mut buf,
                &mut unique_ptr_5ddf::get(&raw const hold),
            );
            unique_ptr_5ddf::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_b9f3::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_b9f3::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_e74c::emplace_front_IteratorsStates_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_e74c::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_DFSStackEntry_fc16 {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_DFSStackEntry = Self::__alloc(this);
        if Self::__front_spare(this) >= 9 {
            (*this).__start_ = (*this).__start_.wrapping_sub(9);
            let mut pt = *__split_buffer_64ef::front(&raw mut (*this).__map_);
            __split_buffer_64ef::pop_front(&raw mut (*this).__map_);
            __split_buffer_64ef::emplace_back_DFSStackEntry_ptr_ref(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_f99e::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_f99e::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_f99e::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_64ef::emplace_back_DFSStackEntry_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_9b75::allocate(a, 9),
                );
            } else {
                __split_buffer_64ef::emplace_front_DFSStackEntry_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_9b75::allocate(a, 9),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_64ef::front(&raw mut (*this).__map_);
                __split_buffer_64ef::pop_front(&raw mut (*this).__map_);
                __split_buffer_64ef::emplace_back_DFSStackEntry_ptr_ref(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_64ef);
            __split_buffer_64ef::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_f99e::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_f99e::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_f99e::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_9718::new_ba9c(
                allocator_traits_9b75::allocate(a, 9),
                __allocator_destructor_b66d::new(a, 9),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_64ef::emplace_back_DFSStackEntry_ptr(
                &raw mut buf,
                &mut unique_ptr_9718::get(&raw const hold),
            );
            unique_ptr_9718::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_f99e::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_f99e::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_64ef::emplace_front_DFSStackEntry_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_64ef::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_aad3 {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_DeoptimizationExit_ptr = Self::__alloc(this);
        if Self::__front_spare(this) >= 64 {
            (*this).__start_ = (*this).__start_.wrapping_sub(64);
            let mut pt = *__split_buffer_60c3::front(&raw mut (*this).__map_);
            __split_buffer_60c3::pop_front(&raw mut (*this).__map_);
            __split_buffer_60c3::emplace_back_DeoptimizationExit_ptr_ptr_ref(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_b7a4::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_b7a4::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_b7a4::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_60c3::emplace_back_DeoptimizationExit_ptr_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_be11::allocate(a, 64),
                );
            } else {
                __split_buffer_60c3::emplace_front_DeoptimizationExit_ptr_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_be11::allocate(a, 64),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_60c3::front(&raw mut (*this).__map_);
                __split_buffer_60c3::pop_front(&raw mut (*this).__map_);
                __split_buffer_60c3::emplace_back_DeoptimizationExit_ptr_ptr_ref(
                    &raw mut (*this).__map_,
                    &raw mut pt_2,
                );
            }
        } else {
            let mut buf = rt::room!(__split_buffer_60c3);
            __split_buffer_60c3::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_b7a4::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_b7a4::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_b7a4::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_e2b3::new_276c(
                allocator_traits_be11::allocate(a, 64),
                __allocator_destructor_00f3::new(a, 64),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_60c3::emplace_back_DeoptimizationExit_ptr_ptr(
                &raw mut buf,
                &mut unique_ptr_e2b3::get(&raw const hold),
            );
            unique_ptr_e2b3::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_b7a4::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_b7a4::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_60c3::emplace_front_DeoptimizationExit_ptr_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_60c3::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_NodeState_1aea {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut internal_RecyclingZoneAllocator_NodeState_4261c = Self::__alloc(this);
        if Self::__front_spare(this) >= 32 {
            (*this).__start_ = (*this).__start_.wrapping_sub(32);
            let mut pt = *__split_buffer_NodeState_ptr_5ec3::front(&raw mut (*this).__map_);
            __split_buffer_NodeState_ptr_5ec3::pop_front(&raw mut (*this).__map_);
            __split_buffer_NodeState_ptr_5ec3::emplace_back_NodeState_ptr_ref(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_be9e::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_be9e::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_be9e::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_NodeState_ptr_5ec3::emplace_back_NodeState_ptr(
                    &raw mut (*this).__map_,
                    &mut __Cr_allocator_traits_RecyclingZoneAllocator_NodeState_2385f::allocate(a, 32),
                );
            } else {
                __split_buffer_NodeState_ptr_5ec3::emplace_front_NodeState_ptr(
                    &raw mut (*this).__map_,
                    &mut __Cr_allocator_traits_RecyclingZoneAllocator_NodeState_2385f::allocate(a, 32),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_NodeState_ptr_5ec3::front(&raw mut (*this).__map_);
                __split_buffer_NodeState_ptr_5ec3::pop_front(&raw mut (*this).__map_);
                __split_buffer_NodeState_ptr_5ec3::emplace_back_NodeState_ptr_ref(
                    &raw mut (*this).__map_,
                    &raw mut pt_2,
                );
            }
        } else {
            let mut buf = rt::room!(__split_buffer_NodeState_ptr_5ec3);
            __split_buffer_NodeState_ptr_5ec3::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_be9e::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_be9e::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_be9e::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_NodeState_ptr_3335::new_437e(
                __Cr_allocator_traits_RecyclingZoneAllocator_NodeState_2385f::allocate(a, 32),
                __Cr___allocator_destructor_RecyclingZoneAllocator_NodeState_a5ec1::new(a, 32),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_NodeState_ptr_5ec3::emplace_back_NodeState_ptr(
                &raw mut buf,
                &mut unique_ptr_NodeState_ptr_3335::get(&raw const hold),
            );
            unique_ptr_NodeState_ptr_3335::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_be9e::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_be9e::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_NodeState_ptr_5ec3::emplace_front_NodeState_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_NodeState_ptr_5ec3::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_NodeState_4cfa {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut internal_RecyclingZoneAllocator_NodeState_bd13e = Self::__alloc(this);
        if Self::__front_spare(this) >= 32 {
            (*this).__start_ = (*this).__start_.wrapping_sub(32);
            let mut pt = *__split_buffer_NodeState_ptr_145e::front(&raw mut (*this).__map_);
            __split_buffer_NodeState_ptr_145e::pop_front(&raw mut (*this).__map_);
            __split_buffer_NodeState_ptr_145e::emplace_back_NodeState_ptr_ref(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_a571::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_a571::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_a571::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_NodeState_ptr_145e::emplace_back_NodeState_ptr(
                    &raw mut (*this).__map_,
                    &mut __Cr_allocator_traits_RecyclingZoneAllocator_NodeState_4c83d::allocate(a, 32),
                );
            } else {
                __split_buffer_NodeState_ptr_145e::emplace_front_NodeState_ptr(
                    &raw mut (*this).__map_,
                    &mut __Cr_allocator_traits_RecyclingZoneAllocator_NodeState_4c83d::allocate(a, 32),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_NodeState_ptr_145e::front(&raw mut (*this).__map_);
                __split_buffer_NodeState_ptr_145e::pop_front(&raw mut (*this).__map_);
                __split_buffer_NodeState_ptr_145e::emplace_back_NodeState_ptr_ref(
                    &raw mut (*this).__map_,
                    &raw mut pt_2,
                );
            }
        } else {
            let mut buf = rt::room!(__split_buffer_NodeState_ptr_145e);
            __split_buffer_NodeState_ptr_145e::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_a571::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_a571::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_a571::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_NodeState_ptr_2f5a::new_9b8f(
                __Cr_allocator_traits_RecyclingZoneAllocator_NodeState_4c83d::allocate(a, 32),
                __Cr___allocator_destructor_RecyclingZoneAllocator_NodeState_50658::new(a, 32),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_NodeState_ptr_145e::emplace_back_NodeState_ptr(
                &raw mut buf,
                &mut unique_ptr_NodeState_ptr_2f5a::get(&raw const hold),
            );
            unique_ptr_NodeState_ptr_2f5a::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_a571::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_a571::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_NodeState_ptr_145e::emplace_front_NodeState_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_NodeState_ptr_145e::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_Node_ptr {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut __Cr_allocator_Node_ptr_7b282 = Self::__alloc(this);
        if Self::__front_spare(this) >= 64 {
            (*this).__start_ = (*this).__start_.wrapping_sub(64);
            let mut pt = *__split_buffer_Node_ptr_ptr_ac34::front(&raw mut (*this).__map_);
            __split_buffer_Node_ptr_ptr_ac34::pop_front(&raw mut (*this).__map_);
            __split_buffer_Node_ptr_ptr_ac34::emplace_back_Node_ptr_ptr_ref(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_a3f4::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_a3f4::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_a3f4::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_Node_ptr_ptr_ac34::emplace_back_Node_ptr_ptr(
                    &raw mut (*this).__map_,
                    &mut __Cr_allocator_traits_allocator_Node_ptr_8c314::allocate(a, 64),
                );
            } else {
                __split_buffer_Node_ptr_ptr_ac34::emplace_front_Node_ptr_ptr(
                    &raw mut (*this).__map_,
                    &mut __Cr_allocator_traits_allocator_Node_ptr_8c314::allocate(a, 64),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_Node_ptr_ptr_ac34::front(&raw mut (*this).__map_);
                __split_buffer_Node_ptr_ptr_ac34::pop_front(&raw mut (*this).__map_);
                __split_buffer_Node_ptr_ptr_ac34::emplace_back_Node_ptr_ptr_ref(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_Node_ptr_ptr_ac34);
            __split_buffer_Node_ptr_ptr_ac34::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_a3f4::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_a3f4::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_a3f4::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_Node_ptr_ptr_a440::new_9fa2(
                __Cr_allocator_traits_allocator_Node_ptr_8c314::allocate(a, 64),
                __allocator_destructor_allocator_Node_ptr::new(a, 64),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_Node_ptr_ptr_ac34::emplace_back_Node_ptr_ptr(
                &raw mut buf,
                &mut unique_ptr_Node_ptr_ptr_a440::get(&raw const hold),
            );
            unique_ptr_Node_ptr_ptr_a440::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_a3f4::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_a3f4::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_Node_ptr_ptr_ac34::emplace_front_Node_ptr_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_Node_ptr_ptr_ac34::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_Node_ptr_4d47 {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_Node_ptr = Self::__alloc(this);
        if Self::__front_spare(this) >= 64 {
            (*this).__start_ = (*this).__start_.wrapping_sub(64);
            let mut pt = *__split_buffer_Node_ptr_ptr_0258::front(&raw mut (*this).__map_);
            __split_buffer_Node_ptr_ptr_0258::pop_front(&raw mut (*this).__map_);
            __split_buffer_Node_ptr_ptr_0258::emplace_back_Node_ptr_ptr_ref(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_1e5d::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_1e5d::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_1e5d::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_Node_ptr_ptr_0258::emplace_back_Node_ptr_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_RecyclingZoneAllocator_Node_ptr::allocate(a, 64),
                );
            } else {
                __split_buffer_Node_ptr_ptr_0258::emplace_front_Node_ptr_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_RecyclingZoneAllocator_Node_ptr::allocate(a, 64),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_Node_ptr_ptr_0258::front(&raw mut (*this).__map_);
                __split_buffer_Node_ptr_ptr_0258::pop_front(&raw mut (*this).__map_);
                __split_buffer_Node_ptr_ptr_0258::emplace_back_Node_ptr_ptr_ref(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_Node_ptr_ptr_0258);
            __split_buffer_Node_ptr_ptr_0258::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_1e5d::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_1e5d::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_1e5d::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_Node_ptr_ptr_0c3c::new_adb5(
                allocator_traits_RecyclingZoneAllocator_Node_ptr::allocate(a, 64),
                __allocator_destructor_RecyclingZoneAllocator_Node_ptr::new(a, 64),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_Node_ptr_ptr_0258::emplace_back_Node_ptr_ptr(
                &raw mut buf,
                &mut unique_ptr_Node_ptr_ptr_0c3c::get(&raw const hold),
            );
            unique_ptr_Node_ptr_ptr_0c3c::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_1e5d::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_1e5d::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_Node_ptr_ptr_0258::emplace_front_Node_ptr_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_Node_ptr_ptr_0258::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_NodeState_f858 {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut internal_RecyclingZoneAllocator_NodeState_9628a = Self::__alloc(this);
        if Self::__front_spare(this) >= 32 {
            (*this).__start_ = (*this).__start_.wrapping_sub(32);
            let mut pt = *__split_buffer_NodeState_ptr_ddc8::front(&raw mut (*this).__map_);
            __split_buffer_NodeState_ptr_ddc8::pop_front(&raw mut (*this).__map_);
            __split_buffer_NodeState_ptr_ddc8::emplace_back_NodeState_ptr_ref(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_f220::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_f220::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_f220::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_NodeState_ptr_ddc8::emplace_back_NodeState_ptr(
                    &raw mut (*this).__map_,
                    &mut __Cr_allocator_traits_RecyclingZoneAllocator_NodeState_2764a::allocate(a, 32),
                );
            } else {
                __split_buffer_NodeState_ptr_ddc8::emplace_front_NodeState_ptr(
                    &raw mut (*this).__map_,
                    &mut __Cr_allocator_traits_RecyclingZoneAllocator_NodeState_2764a::allocate(a, 32),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_NodeState_ptr_ddc8::front(&raw mut (*this).__map_);
                __split_buffer_NodeState_ptr_ddc8::pop_front(&raw mut (*this).__map_);
                __split_buffer_NodeState_ptr_ddc8::emplace_back_NodeState_ptr_ref(
                    &raw mut (*this).__map_,
                    &raw mut pt_2,
                );
            }
        } else {
            let mut buf = rt::room!(__split_buffer_NodeState_ptr_ddc8);
            __split_buffer_NodeState_ptr_ddc8::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_f220::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_f220::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_f220::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_NodeState_ptr_675d::new_1bba(
                __Cr_allocator_traits_RecyclingZoneAllocator_NodeState_2764a::allocate(a, 32),
                __Cr___allocator_destructor_RecyclingZoneAllocator_NodeState_b3d89::new(a, 32),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_NodeState_ptr_ddc8::emplace_back_NodeState_ptr(
                &raw mut buf,
                &mut unique_ptr_NodeState_ptr_675d::get(&raw const hold),
            );
            unique_ptr_NodeState_ptr_675d::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_f220::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_f220::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_NodeState_ptr_ddc8::emplace_front_NodeState_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_NodeState_ptr_ddc8::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_RpoNumber_4d12 {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_RpoNumber = Self::__alloc(this);
        if Self::__front_spare(this) >= 128 {
            (*this).__start_ = (*this).__start_.wrapping_sub(128);
            let mut pt = *__split_buffer_RpoNumber_ptr_736d::front(&raw mut (*this).__map_);
            __split_buffer_RpoNumber_ptr_736d::pop_front(&raw mut (*this).__map_);
            __split_buffer_RpoNumber_ptr_736d::emplace_back_RpoNumber_ptr_ref(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_e51c::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_e51c::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_e51c::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_RpoNumber_ptr_736d::emplace_back_RpoNumber_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_RecyclingZoneAllocator_RpoNumber::allocate(a, 128),
                );
            } else {
                __split_buffer_RpoNumber_ptr_736d::emplace_front_RpoNumber_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_RecyclingZoneAllocator_RpoNumber::allocate(a, 128),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_RpoNumber_ptr_736d::front(&raw mut (*this).__map_);
                __split_buffer_RpoNumber_ptr_736d::pop_front(&raw mut (*this).__map_);
                __split_buffer_RpoNumber_ptr_736d::emplace_back_RpoNumber_ptr_ref(
                    &raw mut (*this).__map_,
                    &raw mut pt_2,
                );
            }
        } else {
            let mut buf = rt::room!(__split_buffer_RpoNumber_ptr_736d);
            __split_buffer_RpoNumber_ptr_736d::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_e51c::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_e51c::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_e51c::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_RpoNumber_ptr_ed1d::new_a3cb(
                allocator_traits_RecyclingZoneAllocator_RpoNumber::allocate(a, 128),
                __allocator_destructor_RecyclingZoneAllocator_RpoNumber::new(a, 128),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_RpoNumber_ptr_736d::emplace_back_RpoNumber_ptr(
                &raw mut buf,
                &mut unique_ptr_RpoNumber_ptr_ed1d::get(&raw const hold),
            );
            unique_ptr_RpoNumber_ptr_ed1d::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_e51c::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_e51c::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_RpoNumber_ptr_736d::emplace_front_RpoNumber_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_RpoNumber_ptr_736d::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_OpIndex_0940 {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_OpIndex = Self::__alloc(this);
        if Self::__front_spare(this) >= 128 {
            (*this).__start_ = (*this).__start_.wrapping_sub(128);
            let mut pt = *__split_buffer_OpIndex_ptr_6958::front(&raw mut (*this).__map_);
            __split_buffer_OpIndex_ptr_6958::pop_front(&raw mut (*this).__map_);
            __split_buffer_OpIndex_ptr_6958::emplace_back_OpIndex_ptr_ref(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_3f8c::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_3f8c::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_3f8c::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_OpIndex_ptr_6958::emplace_back_OpIndex_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_RecyclingZoneAllocator_OpIndex::allocate(a, 128),
                );
            } else {
                __split_buffer_OpIndex_ptr_6958::emplace_front_OpIndex_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_RecyclingZoneAllocator_OpIndex::allocate(a, 128),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_OpIndex_ptr_6958::front(&raw mut (*this).__map_);
                __split_buffer_OpIndex_ptr_6958::pop_front(&raw mut (*this).__map_);
                __split_buffer_OpIndex_ptr_6958::emplace_back_OpIndex_ptr_ref(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_OpIndex_ptr_6958);
            __split_buffer_OpIndex_ptr_6958::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_3f8c::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_3f8c::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_3f8c::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_OpIndex_ptr_dd4a::new_5284(
                allocator_traits_RecyclingZoneAllocator_OpIndex::allocate(a, 128),
                __allocator_destructor_RecyclingZoneAllocator_OpIndex::new(a, 128),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_OpIndex_ptr_6958::emplace_back_OpIndex_ptr(
                &raw mut buf,
                &mut unique_ptr_OpIndex_ptr_dd4a::get(&raw const hold),
            );
            unique_ptr_OpIndex_ptr_dd4a::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_3f8c::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_3f8c::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_OpIndex_ptr_6958::emplace_front_OpIndex_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_OpIndex_ptr_6958::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_SnapshotData_afd0 {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut internal_RecyclingZoneAllocator_SnapshotData_d42ce = Self::__alloc(this);
        if Self::__front_spare(this) >= 16 {
            (*this).__start_ = (*this).__start_.wrapping_sub(16);
            let mut pt = *__split_buffer_SnapshotData_ptr_b84f::front(&raw mut (*this).__map_);
            __split_buffer_SnapshotData_ptr_b84f::pop_front(&raw mut (*this).__map_);
            __split_buffer_SnapshotData_ptr_b84f::emplace_back_SnapshotData_ptr_ref(
                &raw mut (*this).__map_,
                &raw mut pt,
            );
        } else if __split_buffer_pointer_layout_eed4::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_eed4::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_eed4::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_SnapshotData_ptr_b84f::emplace_back_SnapshotData_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_9439::allocate(a, 16),
                );
            } else {
                __split_buffer_SnapshotData_ptr_b84f::emplace_front_SnapshotData_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_9439::allocate(a, 16),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_SnapshotData_ptr_b84f::front(&raw mut (*this).__map_);
                __split_buffer_SnapshotData_ptr_b84f::pop_front(&raw mut (*this).__map_);
                __split_buffer_SnapshotData_ptr_b84f::emplace_back_SnapshotData_ptr_ref(
                    &raw mut (*this).__map_,
                    &raw mut pt_2,
                );
            }
        } else {
            let mut buf = rt::room!(__split_buffer_SnapshotData_ptr_b84f);
            __split_buffer_SnapshotData_ptr_b84f::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_eed4::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_eed4::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_eed4::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_SnapshotData_ptr_7608::new_ba68(
                allocator_traits_9439::allocate(a, 16),
                __allocator_destructor_9ea0::new(a, 16),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_SnapshotData_ptr_b84f::emplace_back_SnapshotData_ptr(
                &raw mut buf,
                &mut unique_ptr_SnapshotData_ptr_7608::get(&raw const hold),
            );
            unique_ptr_SnapshotData_ptr_7608::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_eed4::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_eed4::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_SnapshotData_ptr_b84f::emplace_front_SnapshotData_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_SnapshotData_ptr_b84f::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_SnapshotData_7069 {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut internal_RecyclingZoneAllocator_SnapshotData_4ef00 = Self::__alloc(this);
        if Self::__front_spare(this) >= 16 {
            (*this).__start_ = (*this).__start_.wrapping_sub(16);
            let mut pt = *__split_buffer_SnapshotData_ptr_a8cb::front(&raw mut (*this).__map_);
            __split_buffer_SnapshotData_ptr_a8cb::pop_front(&raw mut (*this).__map_);
            __split_buffer_SnapshotData_ptr_a8cb::emplace_back_SnapshotData_ptr_ref(
                &raw mut (*this).__map_,
                &raw mut pt,
            );
        } else if __split_buffer_pointer_layout_0e2c::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_0e2c::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_0e2c::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_SnapshotData_ptr_a8cb::emplace_back_SnapshotData_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_1ac4::allocate(a, 16),
                );
            } else {
                __split_buffer_SnapshotData_ptr_a8cb::emplace_front_SnapshotData_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_1ac4::allocate(a, 16),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_SnapshotData_ptr_a8cb::front(&raw mut (*this).__map_);
                __split_buffer_SnapshotData_ptr_a8cb::pop_front(&raw mut (*this).__map_);
                __split_buffer_SnapshotData_ptr_a8cb::emplace_back_SnapshotData_ptr_ref(
                    &raw mut (*this).__map_,
                    &raw mut pt_2,
                );
            }
        } else {
            let mut buf = rt::room!(__split_buffer_SnapshotData_ptr_a8cb);
            __split_buffer_SnapshotData_ptr_a8cb::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_0e2c::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_0e2c::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_0e2c::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_SnapshotData_ptr_01fa::new_653b(
                allocator_traits_1ac4::allocate(a, 16),
                __allocator_destructor_953a::new(a, 16),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_SnapshotData_ptr_a8cb::emplace_back_SnapshotData_ptr(
                &raw mut buf,
                &mut unique_ptr_SnapshotData_ptr_01fa::get(&raw const hold),
            );
            unique_ptr_SnapshotData_ptr_01fa::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_0e2c::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_0e2c::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_SnapshotData_ptr_a8cb::emplace_front_SnapshotData_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_SnapshotData_ptr_a8cb::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_SnapshotData_a200 {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut internal_RecyclingZoneAllocator_SnapshotData_dcdaa = Self::__alloc(this);
        if Self::__front_spare(this) >= 16 {
            (*this).__start_ = (*this).__start_.wrapping_sub(16);
            let mut pt = *__split_buffer_SnapshotData_ptr_0346::front(&raw mut (*this).__map_);
            __split_buffer_SnapshotData_ptr_0346::pop_front(&raw mut (*this).__map_);
            __split_buffer_SnapshotData_ptr_0346::emplace_back_SnapshotData_ptr_ref(
                &raw mut (*this).__map_,
                &raw mut pt,
            );
        } else if __split_buffer_pointer_layout_04ae::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_04ae::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_04ae::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_SnapshotData_ptr_0346::emplace_back_SnapshotData_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_077e::allocate(a, 16),
                );
            } else {
                __split_buffer_SnapshotData_ptr_0346::emplace_front_SnapshotData_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_077e::allocate(a, 16),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_SnapshotData_ptr_0346::front(&raw mut (*this).__map_);
                __split_buffer_SnapshotData_ptr_0346::pop_front(&raw mut (*this).__map_);
                __split_buffer_SnapshotData_ptr_0346::emplace_back_SnapshotData_ptr_ref(
                    &raw mut (*this).__map_,
                    &raw mut pt_2,
                );
            }
        } else {
            let mut buf = rt::room!(__split_buffer_SnapshotData_ptr_0346);
            __split_buffer_SnapshotData_ptr_0346::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_04ae::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_04ae::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_04ae::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_SnapshotData_ptr_30e8::new_a777(
                allocator_traits_077e::allocate(a, 16),
                __allocator_destructor_6776::new(a, 16),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_SnapshotData_ptr_0346::emplace_back_SnapshotData_ptr(
                &raw mut buf,
                &mut unique_ptr_SnapshotData_ptr_30e8::get(&raw const hold),
            );
            unique_ptr_SnapshotData_ptr_30e8::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_04ae::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_04ae::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_SnapshotData_ptr_0346::emplace_front_SnapshotData_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_SnapshotData_ptr_0346::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_SnapshotData_c65f {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut internal_RecyclingZoneAllocator_SnapshotData_faffd = Self::__alloc(this);
        if Self::__front_spare(this) >= 16 {
            (*this).__start_ = (*this).__start_.wrapping_sub(16);
            let mut pt = *__split_buffer_SnapshotData_ptr_2f62::front(&raw mut (*this).__map_);
            __split_buffer_SnapshotData_ptr_2f62::pop_front(&raw mut (*this).__map_);
            __split_buffer_SnapshotData_ptr_2f62::emplace_back_SnapshotData_ptr_ref(
                &raw mut (*this).__map_,
                &raw mut pt,
            );
        } else if __split_buffer_pointer_layout_456d::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_456d::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_456d::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_SnapshotData_ptr_2f62::emplace_back_SnapshotData_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_0d5d::allocate(a, 16),
                );
            } else {
                __split_buffer_SnapshotData_ptr_2f62::emplace_front_SnapshotData_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_0d5d::allocate(a, 16),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_SnapshotData_ptr_2f62::front(&raw mut (*this).__map_);
                __split_buffer_SnapshotData_ptr_2f62::pop_front(&raw mut (*this).__map_);
                __split_buffer_SnapshotData_ptr_2f62::emplace_back_SnapshotData_ptr_ref(
                    &raw mut (*this).__map_,
                    &raw mut pt_2,
                );
            }
        } else {
            let mut buf = rt::room!(__split_buffer_SnapshotData_ptr_2f62);
            __split_buffer_SnapshotData_ptr_2f62::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_456d::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_456d::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_456d::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_SnapshotData_ptr_0df6::new_52c6(
                allocator_traits_0d5d::allocate(a, 16),
                __allocator_destructor_cbd5::new(a, 16),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_SnapshotData_ptr_2f62::emplace_back_SnapshotData_ptr(
                &raw mut buf,
                &mut unique_ptr_SnapshotData_ptr_0df6::get(&raw const hold),
            );
            unique_ptr_SnapshotData_ptr_0df6::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_456d::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_456d::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_SnapshotData_ptr_2f62::emplace_front_SnapshotData_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_SnapshotData_ptr_2f62::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_SnapshotData_bcc7 {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut internal_RecyclingZoneAllocator_SnapshotData_8f521 = Self::__alloc(this);
        if Self::__front_spare(this) >= 16 {
            (*this).__start_ = (*this).__start_.wrapping_sub(16);
            let mut pt = *__split_buffer_SnapshotData_ptr_f82f::front(&raw mut (*this).__map_);
            __split_buffer_SnapshotData_ptr_f82f::pop_front(&raw mut (*this).__map_);
            __split_buffer_SnapshotData_ptr_f82f::emplace_back_SnapshotData_ptr_ref(
                &raw mut (*this).__map_,
                &raw mut pt,
            );
        } else if __split_buffer_pointer_layout_bc73::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_bc73::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_bc73::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_SnapshotData_ptr_f82f::emplace_back_SnapshotData_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_7f3a::allocate(a, 16),
                );
            } else {
                __split_buffer_SnapshotData_ptr_f82f::emplace_front_SnapshotData_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_7f3a::allocate(a, 16),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_SnapshotData_ptr_f82f::front(&raw mut (*this).__map_);
                __split_buffer_SnapshotData_ptr_f82f::pop_front(&raw mut (*this).__map_);
                __split_buffer_SnapshotData_ptr_f82f::emplace_back_SnapshotData_ptr_ref(
                    &raw mut (*this).__map_,
                    &raw mut pt_2,
                );
            }
        } else {
            let mut buf = rt::room!(__split_buffer_SnapshotData_ptr_f82f);
            __split_buffer_SnapshotData_ptr_f82f::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_bc73::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_bc73::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_bc73::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_SnapshotData_ptr_95d4::new_c423(
                allocator_traits_7f3a::allocate(a, 16),
                __allocator_destructor_27ca::new(a, 16),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_SnapshotData_ptr_f82f::emplace_back_SnapshotData_ptr(
                &raw mut buf,
                &mut unique_ptr_SnapshotData_ptr_95d4::get(&raw const hold),
            );
            unique_ptr_SnapshotData_ptr_95d4::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_bc73::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_bc73::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_SnapshotData_ptr_f82f::emplace_front_SnapshotData_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_SnapshotData_ptr_f82f::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_SnapshotData_50f3 {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut internal_RecyclingZoneAllocator_SnapshotData_b67b5 = Self::__alloc(this);
        if Self::__front_spare(this) >= 16 {
            (*this).__start_ = (*this).__start_.wrapping_sub(16);
            let mut pt = *__split_buffer_SnapshotData_ptr_63be::front(&raw mut (*this).__map_);
            __split_buffer_SnapshotData_ptr_63be::pop_front(&raw mut (*this).__map_);
            __split_buffer_SnapshotData_ptr_63be::emplace_back_SnapshotData_ptr_ref(
                &raw mut (*this).__map_,
                &raw mut pt,
            );
        } else if __split_buffer_pointer_layout_e2ba::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_e2ba::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_e2ba::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_SnapshotData_ptr_63be::emplace_back_SnapshotData_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_02da::allocate(a, 16),
                );
            } else {
                __split_buffer_SnapshotData_ptr_63be::emplace_front_SnapshotData_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_02da::allocate(a, 16),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_SnapshotData_ptr_63be::front(&raw mut (*this).__map_);
                __split_buffer_SnapshotData_ptr_63be::pop_front(&raw mut (*this).__map_);
                __split_buffer_SnapshotData_ptr_63be::emplace_back_SnapshotData_ptr_ref(
                    &raw mut (*this).__map_,
                    &raw mut pt_2,
                );
            }
        } else {
            let mut buf = rt::room!(__split_buffer_SnapshotData_ptr_63be);
            __split_buffer_SnapshotData_ptr_63be::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_e2ba::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_e2ba::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_e2ba::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_SnapshotData_ptr_b481::new_76f5(
                allocator_traits_02da::allocate(a, 16),
                __allocator_destructor_ead1::new(a, 16),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_SnapshotData_ptr_63be::emplace_back_SnapshotData_ptr(
                &raw mut buf,
                &mut unique_ptr_SnapshotData_ptr_b481::get(&raw const hold),
            );
            unique_ptr_SnapshotData_ptr_b481::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_e2ba::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_e2ba::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_SnapshotData_ptr_63be::emplace_front_SnapshotData_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_SnapshotData_ptr_63be::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_SnapshotData_881b {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut internal_RecyclingZoneAllocator_SnapshotData_de640 = Self::__alloc(this);
        if Self::__front_spare(this) >= 16 {
            (*this).__start_ = (*this).__start_.wrapping_sub(16);
            let mut pt = *__split_buffer_SnapshotData_ptr_5413::front(&raw mut (*this).__map_);
            __split_buffer_SnapshotData_ptr_5413::pop_front(&raw mut (*this).__map_);
            __split_buffer_SnapshotData_ptr_5413::emplace_back_SnapshotData_ptr_ref(
                &raw mut (*this).__map_,
                &raw mut pt,
            );
        } else if __split_buffer_pointer_layout_51dd::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_51dd::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_51dd::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_SnapshotData_ptr_5413::emplace_back_SnapshotData_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_47f2::allocate(a, 16),
                );
            } else {
                __split_buffer_SnapshotData_ptr_5413::emplace_front_SnapshotData_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_47f2::allocate(a, 16),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_SnapshotData_ptr_5413::front(&raw mut (*this).__map_);
                __split_buffer_SnapshotData_ptr_5413::pop_front(&raw mut (*this).__map_);
                __split_buffer_SnapshotData_ptr_5413::emplace_back_SnapshotData_ptr_ref(
                    &raw mut (*this).__map_,
                    &raw mut pt_2,
                );
            }
        } else {
            let mut buf = rt::room!(__split_buffer_SnapshotData_ptr_5413);
            __split_buffer_SnapshotData_ptr_5413::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_51dd::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_51dd::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_51dd::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_SnapshotData_ptr_2831::new_c97d(
                allocator_traits_47f2::allocate(a, 16),
                __allocator_destructor_9a30::new(a, 16),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_SnapshotData_ptr_5413::emplace_back_SnapshotData_ptr(
                &raw mut buf,
                &mut unique_ptr_SnapshotData_ptr_2831::get(&raw const hold),
            );
            unique_ptr_SnapshotData_ptr_2831::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_51dd::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_51dd::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_SnapshotData_ptr_5413::emplace_front_SnapshotData_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_SnapshotData_ptr_5413::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_SnapshotData_46ac {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut internal_RecyclingZoneAllocator_SnapshotData_2b7b6 = Self::__alloc(this);
        if Self::__front_spare(this) >= 16 {
            (*this).__start_ = (*this).__start_.wrapping_sub(16);
            let mut pt = *__split_buffer_SnapshotData_ptr_b219::front(&raw mut (*this).__map_);
            __split_buffer_SnapshotData_ptr_b219::pop_front(&raw mut (*this).__map_);
            __split_buffer_SnapshotData_ptr_b219::emplace_back_SnapshotData_ptr_ref(
                &raw mut (*this).__map_,
                &raw mut pt,
            );
        } else if __split_buffer_pointer_layout_f4aa::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_f4aa::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_f4aa::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_SnapshotData_ptr_b219::emplace_back_SnapshotData_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_9367::allocate(a, 16),
                );
            } else {
                __split_buffer_SnapshotData_ptr_b219::emplace_front_SnapshotData_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_9367::allocate(a, 16),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_SnapshotData_ptr_b219::front(&raw mut (*this).__map_);
                __split_buffer_SnapshotData_ptr_b219::pop_front(&raw mut (*this).__map_);
                __split_buffer_SnapshotData_ptr_b219::emplace_back_SnapshotData_ptr_ref(
                    &raw mut (*this).__map_,
                    &raw mut pt_2,
                );
            }
        } else {
            let mut buf = rt::room!(__split_buffer_SnapshotData_ptr_b219);
            __split_buffer_SnapshotData_ptr_b219::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_f4aa::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_f4aa::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_f4aa::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_SnapshotData_ptr_058a::new_0b71(
                allocator_traits_9367::allocate(a, 16),
                __allocator_destructor_f2ce::new(a, 16),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_SnapshotData_ptr_b219::emplace_back_SnapshotData_ptr(
                &raw mut buf,
                &mut unique_ptr_SnapshotData_ptr_058a::get(&raw const hold),
            );
            unique_ptr_SnapshotData_ptr_058a::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_f4aa::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_f4aa::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_SnapshotData_ptr_b219::emplace_front_SnapshotData_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_SnapshotData_ptr_b219::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_SnapshotData_e104 {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut internal_RecyclingZoneAllocator_SnapshotData_2f703 = Self::__alloc(this);
        if Self::__front_spare(this) >= 16 {
            (*this).__start_ = (*this).__start_.wrapping_sub(16);
            let mut pt = *__split_buffer_SnapshotData_ptr_0cc3::front(&raw mut (*this).__map_);
            __split_buffer_SnapshotData_ptr_0cc3::pop_front(&raw mut (*this).__map_);
            __split_buffer_SnapshotData_ptr_0cc3::emplace_back_SnapshotData_ptr_ref(
                &raw mut (*this).__map_,
                &raw mut pt,
            );
        } else if __split_buffer_pointer_layout_7f18::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_7f18::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_7f18::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_SnapshotData_ptr_0cc3::emplace_back_SnapshotData_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_1574::allocate(a, 16),
                );
            } else {
                __split_buffer_SnapshotData_ptr_0cc3::emplace_front_SnapshotData_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_1574::allocate(a, 16),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_SnapshotData_ptr_0cc3::front(&raw mut (*this).__map_);
                __split_buffer_SnapshotData_ptr_0cc3::pop_front(&raw mut (*this).__map_);
                __split_buffer_SnapshotData_ptr_0cc3::emplace_back_SnapshotData_ptr_ref(
                    &raw mut (*this).__map_,
                    &raw mut pt_2,
                );
            }
        } else {
            let mut buf = rt::room!(__split_buffer_SnapshotData_ptr_0cc3);
            __split_buffer_SnapshotData_ptr_0cc3::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_7f18::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_7f18::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_7f18::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_SnapshotData_ptr_383d::new_2774(
                allocator_traits_1574::allocate(a, 16),
                __allocator_destructor_8fc2::new(a, 16),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_SnapshotData_ptr_0cc3::emplace_back_SnapshotData_ptr(
                &raw mut buf,
                &mut unique_ptr_SnapshotData_ptr_383d::get(&raw const hold),
            );
            unique_ptr_SnapshotData_ptr_383d::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_7f18::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_7f18::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_SnapshotData_ptr_0cc3::emplace_front_SnapshotData_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_SnapshotData_ptr_0cc3::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_SnapshotData_5019 {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut internal_RecyclingZoneAllocator_SnapshotData_79755 = Self::__alloc(this);
        if Self::__front_spare(this) >= 16 {
            (*this).__start_ = (*this).__start_.wrapping_sub(16);
            let mut pt = *__split_buffer_SnapshotData_ptr_601f::front(&raw mut (*this).__map_);
            __split_buffer_SnapshotData_ptr_601f::pop_front(&raw mut (*this).__map_);
            __split_buffer_SnapshotData_ptr_601f::emplace_back_SnapshotData_ptr_ref(
                &raw mut (*this).__map_,
                &raw mut pt,
            );
        } else if __split_buffer_pointer_layout_84dc::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_84dc::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_84dc::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_SnapshotData_ptr_601f::emplace_back_SnapshotData_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_8bd2::allocate(a, 16),
                );
            } else {
                __split_buffer_SnapshotData_ptr_601f::emplace_front_SnapshotData_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_8bd2::allocate(a, 16),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_SnapshotData_ptr_601f::front(&raw mut (*this).__map_);
                __split_buffer_SnapshotData_ptr_601f::pop_front(&raw mut (*this).__map_);
                __split_buffer_SnapshotData_ptr_601f::emplace_back_SnapshotData_ptr_ref(
                    &raw mut (*this).__map_,
                    &raw mut pt_2,
                );
            }
        } else {
            let mut buf = rt::room!(__split_buffer_SnapshotData_ptr_601f);
            __split_buffer_SnapshotData_ptr_601f::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_84dc::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_84dc::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_84dc::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_SnapshotData_ptr_8d53::new_f557(
                allocator_traits_8bd2::allocate(a, 16),
                __allocator_destructor_2ce2::new(a, 16),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_SnapshotData_ptr_601f::emplace_back_SnapshotData_ptr(
                &raw mut buf,
                &mut unique_ptr_SnapshotData_ptr_8d53::get(&raw const hold),
            );
            unique_ptr_SnapshotData_ptr_8d53::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_84dc::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_84dc::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_SnapshotData_ptr_601f::emplace_front_SnapshotData_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_SnapshotData_ptr_601f::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_SnapshotData_be82 {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut internal_RecyclingZoneAllocator_SnapshotData_c9ef4 = Self::__alloc(this);
        if Self::__front_spare(this) >= 16 {
            (*this).__start_ = (*this).__start_.wrapping_sub(16);
            let mut pt = *__split_buffer_SnapshotData_ptr_4044::front(&raw mut (*this).__map_);
            __split_buffer_SnapshotData_ptr_4044::pop_front(&raw mut (*this).__map_);
            __split_buffer_SnapshotData_ptr_4044::emplace_back_SnapshotData_ptr_ref(
                &raw mut (*this).__map_,
                &raw mut pt,
            );
        } else if __split_buffer_pointer_layout_71f5::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_71f5::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_71f5::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_SnapshotData_ptr_4044::emplace_back_SnapshotData_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_dbb2::allocate(a, 16),
                );
            } else {
                __split_buffer_SnapshotData_ptr_4044::emplace_front_SnapshotData_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_dbb2::allocate(a, 16),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_SnapshotData_ptr_4044::front(&raw mut (*this).__map_);
                __split_buffer_SnapshotData_ptr_4044::pop_front(&raw mut (*this).__map_);
                __split_buffer_SnapshotData_ptr_4044::emplace_back_SnapshotData_ptr_ref(
                    &raw mut (*this).__map_,
                    &raw mut pt_2,
                );
            }
        } else {
            let mut buf = rt::room!(__split_buffer_SnapshotData_ptr_4044);
            __split_buffer_SnapshotData_ptr_4044::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_71f5::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_71f5::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_71f5::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_SnapshotData_ptr_6ae2::new_6610(
                allocator_traits_dbb2::allocate(a, 16),
                __allocator_destructor_187c::new(a, 16),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_SnapshotData_ptr_4044::emplace_back_SnapshotData_ptr(
                &raw mut buf,
                &mut unique_ptr_SnapshotData_ptr_6ae2::get(&raw const hold),
            );
            unique_ptr_SnapshotData_ptr_6ae2::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_71f5::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_71f5::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_SnapshotData_ptr_4044::emplace_front_SnapshotData_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_SnapshotData_ptr_4044::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_6134 {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_9251 = Self::__alloc(this);
        if Self::__front_spare(this) >= 42 {
            (*this).__start_ = (*this).__start_.wrapping_sub(42);
            let mut pt = *__split_buffer_203a::front(&raw mut (*this).__map_);
            __split_buffer_203a::pop_front(&raw mut (*this).__map_);
            __split_buffer_203a::emplace_back_136a(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_79f4::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_79f4::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_79f4::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_203a::emplace_back_6583(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_c927::allocate(a, 42),
                );
            } else {
                __split_buffer_203a::emplace_front_c22d(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_c927::allocate(a, 42),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_203a::front(&raw mut (*this).__map_);
                __split_buffer_203a::pop_front(&raw mut (*this).__map_);
                __split_buffer_203a::emplace_back_136a(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_203a);
            __split_buffer_203a::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_79f4::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_79f4::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_79f4::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_f83a::new_97df(
                allocator_traits_c927::allocate(a, 42),
                __allocator_destructor_80b7::new(a, 42),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_203a::emplace_back_6583(&raw mut buf, &mut unique_ptr_f83a::get(&raw const hold));
            unique_ptr_f83a::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_79f4::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_79f4::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_203a::emplace_front_2f34(&raw mut buf, i);
            }
            __split_buffer_203a::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_e3a6 {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_b8d8 = Self::__alloc(this);
        if Self::__front_spare(this) >= 32 {
            (*this).__start_ = (*this).__start_.wrapping_sub(32);
            let mut pt = *__split_buffer_96f6::front(&raw mut (*this).__map_);
            __split_buffer_96f6::pop_front(&raw mut (*this).__map_);
            __split_buffer_96f6::emplace_back_3943(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_53a3::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_53a3::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_53a3::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_96f6::emplace_back_d256(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_927a::allocate(a, 32),
                );
            } else {
                __split_buffer_96f6::emplace_front_e82f(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_927a::allocate(a, 32),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_96f6::front(&raw mut (*this).__map_);
                __split_buffer_96f6::pop_front(&raw mut (*this).__map_);
                __split_buffer_96f6::emplace_back_3943(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_96f6);
            __split_buffer_96f6::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_53a3::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_53a3::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_53a3::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_cda0::new_dcf3(
                allocator_traits_927a::allocate(a, 32),
                __allocator_destructor_76dc::new(a, 32),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_96f6::emplace_back_d256(&raw mut buf, &mut unique_ptr_cda0::get(&raw const hold));
            unique_ptr_cda0::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_53a3::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_53a3::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_96f6::emplace_front_c8ea(&raw mut buf, i);
            }
            __split_buffer_96f6::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_d88b {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_53d5 = Self::__alloc(this);
        if Self::__front_spare(this) >= 21 {
            (*this).__start_ = (*this).__start_.wrapping_sub(21);
            let mut pt = *__split_buffer_fdea::front(&raw mut (*this).__map_);
            __split_buffer_fdea::pop_front(&raw mut (*this).__map_);
            __split_buffer_fdea::emplace_back_6d03(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_2171::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_2171::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_2171::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_fdea::emplace_back_a823(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_8d80::allocate(a, 21),
                );
            } else {
                __split_buffer_fdea::emplace_front_8ce9(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_8d80::allocate(a, 21),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_fdea::front(&raw mut (*this).__map_);
                __split_buffer_fdea::pop_front(&raw mut (*this).__map_);
                __split_buffer_fdea::emplace_back_6d03(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_fdea);
            __split_buffer_fdea::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_2171::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_2171::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_2171::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_362e::new_9dec(
                allocator_traits_8d80::allocate(a, 21),
                __allocator_destructor_8e95::new(a, 21),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_fdea::emplace_back_a823(&raw mut buf, &mut unique_ptr_362e::get(&raw const hold));
            unique_ptr_362e::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_2171::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_2171::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_fdea::emplace_front_d631(&raw mut buf, i);
            }
            __split_buffer_fdea::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_180c {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_ba6a = Self::__alloc(this);
        if Self::__front_spare(this) >= 8 {
            (*this).__start_ = (*this).__start_.wrapping_sub(8);
            let mut pt = *__split_buffer_e577::front(&raw mut (*this).__map_);
            __split_buffer_e577::pop_front(&raw mut (*this).__map_);
            __split_buffer_e577::emplace_back_e374(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_5280::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_5280::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_5280::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_e577::emplace_back_d298(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_68e2::allocate(a, 8),
                );
            } else {
                __split_buffer_e577::emplace_front_bca0(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_68e2::allocate(a, 8),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_e577::front(&raw mut (*this).__map_);
                __split_buffer_e577::pop_front(&raw mut (*this).__map_);
                __split_buffer_e577::emplace_back_e374(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_e577);
            __split_buffer_e577::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_5280::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_5280::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_5280::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = __Cr_unique_ptr_9154_b9154::new_6a43(
                allocator_traits_68e2::allocate(a, 8),
                __allocator_destructor_a292::new(a, 8),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_e577::emplace_back_d298(&raw mut buf, &mut __Cr_unique_ptr_9154_b9154::get(&raw const hold));
            __Cr_unique_ptr_9154_b9154::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_5280::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_5280::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_e577::emplace_front_59d5(&raw mut buf, i);
            }
            __split_buffer_e577::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_b10c {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_f1a1 = Self::__alloc(this);
        if Self::__front_spare(this) >= 16 {
            (*this).__start_ = (*this).__start_.wrapping_sub(16);
            let mut pt = *__split_buffer_977a::front(&raw mut (*this).__map_);
            __split_buffer_977a::pop_front(&raw mut (*this).__map_);
            __split_buffer_977a::emplace_back_0350(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_e726::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_e726::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_e726::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_977a::emplace_back_3190(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_6da9::allocate(a, 16),
                );
            } else {
                __split_buffer_977a::emplace_front_1277(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_6da9::allocate(a, 16),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_977a::front(&raw mut (*this).__map_);
                __split_buffer_977a::pop_front(&raw mut (*this).__map_);
                __split_buffer_977a::emplace_back_0350(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_977a);
            __split_buffer_977a::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_e726::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_e726::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_e726::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_fc6e::new_36c4(
                allocator_traits_6da9::allocate(a, 16),
                __allocator_destructor_58ca::new(a, 16),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_977a::emplace_back_3190(&raw mut buf, &mut unique_ptr_fc6e::get(&raw const hold));
            unique_ptr_fc6e::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_e726::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_e726::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_977a::emplace_front_002c(&raw mut buf, i);
            }
            __split_buffer_977a::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_d7d8 {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_6d78 = Self::__alloc(this);
        if Self::__front_spare(this) >= 8 {
            (*this).__start_ = (*this).__start_.wrapping_sub(8);
            let mut pt = *__split_buffer_cb75::front(&raw mut (*this).__map_);
            __split_buffer_cb75::pop_front(&raw mut (*this).__map_);
            __split_buffer_cb75::emplace_back_2dae(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_4230::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_4230::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_4230::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_cb75::emplace_back_8c0e(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_4546::allocate(a, 8),
                );
            } else {
                __split_buffer_cb75::emplace_front_7aad(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_4546::allocate(a, 8),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_cb75::front(&raw mut (*this).__map_);
                __split_buffer_cb75::pop_front(&raw mut (*this).__map_);
                __split_buffer_cb75::emplace_back_2dae(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_cb75);
            __split_buffer_cb75::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_4230::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_4230::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_4230::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_df85::new_ccff(
                allocator_traits_4546::allocate(a, 8),
                __allocator_destructor_67d9::new(a, 8),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_cb75::emplace_back_8c0e(&raw mut buf, &mut unique_ptr_df85::get(&raw const hold));
            unique_ptr_df85::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_4230::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_4230::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_cb75::emplace_front_6be1(&raw mut buf, i);
            }
            __split_buffer_cb75::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_93ed {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_60cc = Self::__alloc(this);
        if Self::__front_spare(this) >= 12 {
            (*this).__start_ = (*this).__start_.wrapping_sub(12);
            let mut pt = *__split_buffer_bb1b::front(&raw mut (*this).__map_);
            __split_buffer_bb1b::pop_front(&raw mut (*this).__map_);
            __split_buffer_bb1b::emplace_back_27ea(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_1787::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_1787::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_1787::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_bb1b::emplace_back_c0e0(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_faa3::allocate(a, 12),
                );
            } else {
                __split_buffer_bb1b::emplace_front_84aa(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_faa3::allocate(a, 12),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_bb1b::front(&raw mut (*this).__map_);
                __split_buffer_bb1b::pop_front(&raw mut (*this).__map_);
                __split_buffer_bb1b::emplace_back_27ea(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_bb1b);
            __split_buffer_bb1b::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_1787::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_1787::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_1787::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_5037::new_11f5(
                allocator_traits_faa3::allocate(a, 12),
                __allocator_destructor_6b16::new(a, 12),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_bb1b::emplace_back_c0e0(&raw mut buf, &mut unique_ptr_5037::get(&raw const hold));
            unique_ptr_5037::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_1787::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_1787::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_bb1b::emplace_front_3d1d(&raw mut buf, i);
            }
            __split_buffer_bb1b::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_d498 {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_da3e = Self::__alloc(this);
        if Self::__front_spare(this) >= 16 {
            (*this).__start_ = (*this).__start_.wrapping_sub(16);
            let mut pt = *__split_buffer_db35::front(&raw mut (*this).__map_);
            __split_buffer_db35::pop_front(&raw mut (*this).__map_);
            __split_buffer_db35::emplace_back_e6b2(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_c9cb::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_c9cb::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_c9cb::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_db35::emplace_back_58c7(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_8e71::allocate(a, 16),
                );
            } else {
                __split_buffer_db35::emplace_front_81b6(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_8e71::allocate(a, 16),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_db35::front(&raw mut (*this).__map_);
                __split_buffer_db35::pop_front(&raw mut (*this).__map_);
                __split_buffer_db35::emplace_back_e6b2(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_db35);
            __split_buffer_db35::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_c9cb::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_c9cb::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_c9cb::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_dea7::new_1337(
                allocator_traits_8e71::allocate(a, 16),
                __allocator_destructor_015f::new(a, 16),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_db35::emplace_back_58c7(&raw mut buf, &mut unique_ptr_dea7::get(&raw const hold));
            unique_ptr_dea7::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_c9cb::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_c9cb::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_db35::emplace_front_0b51(&raw mut buf, i);
            }
            __split_buffer_db35::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_5871 {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_b59e = Self::__alloc(this);
        if Self::__front_spare(this) >= 32 {
            (*this).__start_ = (*this).__start_.wrapping_sub(32);
            let mut pt = *__split_buffer_7f05::front(&raw mut (*this).__map_);
            __split_buffer_7f05::pop_front(&raw mut (*this).__map_);
            __split_buffer_7f05::emplace_back_21cf(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_1f4d::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_1f4d::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_1f4d::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_7f05::emplace_back_de7f(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_757a::allocate(a, 32),
                );
            } else {
                __split_buffer_7f05::emplace_front_21f1(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_757a::allocate(a, 32),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_7f05::front(&raw mut (*this).__map_);
                __split_buffer_7f05::pop_front(&raw mut (*this).__map_);
                __split_buffer_7f05::emplace_back_21cf(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_7f05);
            __split_buffer_7f05::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_1f4d::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_1f4d::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_1f4d::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_724b::new_bdd0(
                allocator_traits_757a::allocate(a, 32),
                __allocator_destructor_2c8c::new(a, 32),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_7f05::emplace_back_de7f(&raw mut buf, &mut unique_ptr_724b::get(&raw const hold));
            unique_ptr_724b::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_1f4d::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_1f4d::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_7f05::emplace_front_31f9(&raw mut buf, i);
            }
            __split_buffer_7f05::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_3aec {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_f760 = Self::__alloc(this);
        if Self::__front_spare(this) >= 16 {
            (*this).__start_ = (*this).__start_.wrapping_sub(16);
            let mut pt = *__split_buffer_5e05::front(&raw mut (*this).__map_);
            __split_buffer_5e05::pop_front(&raw mut (*this).__map_);
            __split_buffer_5e05::emplace_back_9c31(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_583a::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_583a::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_583a::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_5e05::emplace_back_3b63(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_70e7::allocate(a, 16),
                );
            } else {
                __split_buffer_5e05::emplace_front_b47c(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_70e7::allocate(a, 16),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_5e05::front(&raw mut (*this).__map_);
                __split_buffer_5e05::pop_front(&raw mut (*this).__map_);
                __split_buffer_5e05::emplace_back_9c31(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_5e05);
            __split_buffer_5e05::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_583a::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_583a::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_583a::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_289b::new_cceb(
                allocator_traits_70e7::allocate(a, 16),
                __allocator_destructor_95ee::new(a, 16),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_5e05::emplace_back_3b63(&raw mut buf, &mut unique_ptr_289b::get(&raw const hold));
            unique_ptr_289b::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_583a::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_583a::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_5e05::emplace_front_8855(&raw mut buf, i);
            }
            __split_buffer_5e05::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_536b {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_61d1 = Self::__alloc(this);
        if Self::__front_spare(this) >= 42 {
            (*this).__start_ = (*this).__start_.wrapping_sub(42);
            let mut pt = *__split_buffer_6139::front(&raw mut (*this).__map_);
            __split_buffer_6139::pop_front(&raw mut (*this).__map_);
            __split_buffer_6139::emplace_back_6b18(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_fddd::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_fddd::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_fddd::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_6139::emplace_back_ff36(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_26cc::allocate(a, 42),
                );
            } else {
                __split_buffer_6139::emplace_front_a64c(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_26cc::allocate(a, 42),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_6139::front(&raw mut (*this).__map_);
                __split_buffer_6139::pop_front(&raw mut (*this).__map_);
                __split_buffer_6139::emplace_back_6b18(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_6139);
            __split_buffer_6139::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_fddd::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_fddd::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_fddd::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_08d0::new_9bb3(
                allocator_traits_26cc::allocate(a, 42),
                __allocator_destructor_3577::new(a, 42),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_6139::emplace_back_ff36(&raw mut buf, &mut unique_ptr_08d0::get(&raw const hold));
            unique_ptr_08d0::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_fddd::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_fddd::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_6139::emplace_front_49f0(&raw mut buf, i);
            }
            __split_buffer_6139::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_RegisterInfo_ptr_b783 {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_RegisterInfo_ptr = Self::__alloc(this);
        if Self::__front_spare(this) >= 64 {
            (*this).__start_ = (*this).__start_.wrapping_sub(64);
            let mut pt = *__split_buffer_26db::front(&raw mut (*this).__map_);
            __split_buffer_26db::pop_front(&raw mut (*this).__map_);
            __split_buffer_26db::emplace_back_RegisterInfo_ptr_ptr_ref(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_6f84::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_6f84::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_6f84::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_26db::emplace_back_RegisterInfo_ptr_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_8f02::allocate(a, 64),
                );
            } else {
                __split_buffer_26db::emplace_front_RegisterInfo_ptr_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_8f02::allocate(a, 64),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_26db::front(&raw mut (*this).__map_);
                __split_buffer_26db::pop_front(&raw mut (*this).__map_);
                __split_buffer_26db::emplace_back_RegisterInfo_ptr_ptr_ref(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_26db);
            __split_buffer_26db::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_6f84::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_6f84::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_6f84::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_7e5c::new_51b5(
                allocator_traits_8f02::allocate(a, 64),
                __allocator_destructor_e718::new(a, 64),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_26db::emplace_back_RegisterInfo_ptr_ptr(
                &raw mut buf,
                &mut unique_ptr_7e5c::get(&raw const hold),
            );
            unique_ptr_7e5c::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_6f84::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_6f84::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_26db::emplace_front_RegisterInfo_ptr_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_26db::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_LoopEffects_ptr_a090 {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_LoopEffects_ptr = Self::__alloc(this);
        if Self::__front_spare(this) >= 64 {
            (*this).__start_ = (*this).__start_.wrapping_sub(64);
            let mut pt = *__split_buffer_f7d2::front(&raw mut (*this).__map_);
            __split_buffer_f7d2::pop_front(&raw mut (*this).__map_);
            __split_buffer_f7d2::emplace_back_LoopEffects_ptr_ptr_ref(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_37d5::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_37d5::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_37d5::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_f7d2::emplace_back_LoopEffects_ptr_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_61fb::allocate(a, 64),
                );
            } else {
                __split_buffer_f7d2::emplace_front_LoopEffects_ptr_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_61fb::allocate(a, 64),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_f7d2::front(&raw mut (*this).__map_);
                __split_buffer_f7d2::pop_front(&raw mut (*this).__map_);
                __split_buffer_f7d2::emplace_back_LoopEffects_ptr_ptr_ref(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_f7d2);
            __split_buffer_f7d2::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_37d5::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_37d5::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_37d5::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_31d7::new_b21d(
                allocator_traits_61fb::allocate(a, 64),
                __allocator_destructor_501d::new(a, 64),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_f7d2::emplace_back_LoopEffects_ptr_ptr(
                &raw mut buf,
                &mut unique_ptr_31d7::get(&raw const hold),
            );
            unique_ptr_31d7::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_37d5::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_37d5::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_f7d2::emplace_front_LoopEffects_ptr_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_f7d2::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_bcc4 {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_HandlerTableEntry = Self::__alloc(this);
        if Self::__front_spare(this) >= 64 {
            (*this).__start_ = (*this).__start_.wrapping_sub(64);
            let mut pt = *__split_buffer_52f6::front(&raw mut (*this).__map_);
            __split_buffer_52f6::pop_front(&raw mut (*this).__map_);
            __split_buffer_52f6::emplace_back_HandlerTableEntry_ptr_ref(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_5110::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_5110::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_5110::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_52f6::emplace_back_HandlerTableEntry_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_dd0b::allocate(a, 64),
                );
            } else {
                __split_buffer_52f6::emplace_front_HandlerTableEntry_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_dd0b::allocate(a, 64),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_52f6::front(&raw mut (*this).__map_);
                __split_buffer_52f6::pop_front(&raw mut (*this).__map_);
                __split_buffer_52f6::emplace_back_HandlerTableEntry_ptr_ref(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_52f6);
            __split_buffer_52f6::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_5110::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_5110::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_5110::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_0944::new_d122(
                allocator_traits_dd0b::allocate(a, 64),
                __allocator_destructor_3698::new(a, 64),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_52f6::emplace_back_HandlerTableEntry_ptr(
                &raw mut buf,
                &mut unique_ptr_0944::get(&raw const hold),
            );
            unique_ptr_0944::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_5110::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_5110::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_52f6::emplace_front_HandlerTableEntry_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_52f6::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl __Cr_deque_State_8b705 {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut __Cr_allocator_State_e6ba3 = Self::__alloc(this);
        if Self::__front_spare(this) >= 64 {
            (*this).__start_ = (*this).__start_.wrapping_sub(64);
            let mut pt = *__split_buffer_State_ptr_be46::front(&raw mut (*this).__map_);
            __split_buffer_State_ptr_be46::pop_front(&raw mut (*this).__map_);
            __split_buffer_State_ptr_be46::emplace_back_State_ptr_ref(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_b04e::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_b04e::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_b04e::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_State_ptr_be46::emplace_back_State_ptr(
                    &raw mut (*this).__map_,
                    &mut __Cr_allocator_traits_allocator_State_59a1e::allocate(a, 64),
                );
            } else {
                __split_buffer_State_ptr_be46::emplace_front_State_ptr(
                    &raw mut (*this).__map_,
                    &mut __Cr_allocator_traits_allocator_State_59a1e::allocate(a, 64),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_State_ptr_be46::front(&raw mut (*this).__map_);
                __split_buffer_State_ptr_be46::pop_front(&raw mut (*this).__map_);
                __split_buffer_State_ptr_be46::emplace_back_State_ptr_ref(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_State_ptr_be46);
            __split_buffer_State_ptr_be46::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_b04e::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_b04e::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_b04e::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_State_ptr_6f9a::new_0ec2(
                __Cr_allocator_traits_allocator_State_59a1e::allocate(a, 64),
                __Cr___allocator_destructor_allocator_State_19437::new(a, 64),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_State_ptr_be46::emplace_back_State_ptr(
                &raw mut buf,
                &mut unique_ptr_State_ptr_6f9a::get(&raw const hold),
            );
            unique_ptr_State_ptr_6f9a::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_b04e::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_b04e::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_State_ptr_be46::emplace_front_State_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_State_ptr_be46::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_CachedScript {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut allocator_CachedScript = Self::__alloc(this);
        if Self::__front_spare(this) >= 5 {
            (*this).__start_ = (*this).__start_.wrapping_sub(5);
            let mut pt = *__split_buffer_CachedScript_ptr_eda2::front(&raw mut (*this).__map_);
            __split_buffer_CachedScript_ptr_eda2::pop_front(&raw mut (*this).__map_);
            __split_buffer_CachedScript_ptr_eda2::emplace_back_CachedScript_ptr_ref(
                &raw mut (*this).__map_,
                &raw mut pt,
            );
        } else if __split_buffer_pointer_layout_a1e6::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_a1e6::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_a1e6::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_CachedScript_ptr_eda2::emplace_back_CachedScript_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_allocator_CachedScript::allocate(a, 5),
                );
            } else {
                __split_buffer_CachedScript_ptr_eda2::emplace_front_CachedScript_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_allocator_CachedScript::allocate(a, 5),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_CachedScript_ptr_eda2::front(&raw mut (*this).__map_);
                __split_buffer_CachedScript_ptr_eda2::pop_front(&raw mut (*this).__map_);
                __split_buffer_CachedScript_ptr_eda2::emplace_back_CachedScript_ptr_ref(
                    &raw mut (*this).__map_,
                    &raw mut pt_2,
                );
            }
        } else {
            let mut buf = rt::room!(__split_buffer_CachedScript_ptr_eda2);
            __split_buffer_CachedScript_ptr_eda2::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_a1e6::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_a1e6::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_a1e6::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_CachedScript_ptr_7284::new_f401(
                allocator_traits_allocator_CachedScript::allocate(a, 5),
                __allocator_destructor_allocator_CachedScript::new(a, 5),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_CachedScript_ptr_eda2::emplace_back_CachedScript_ptr(
                &raw mut buf,
                &mut unique_ptr_CachedScript_ptr_7284::get(&raw const hold),
            );
            unique_ptr_CachedScript_ptr_7284::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_a1e6::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_a1e6::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_CachedScript_ptr_eda2::emplace_front_CachedScript_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_CachedScript_ptr_eda2::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_pair_Tagged_String__i32 {
    // Create back capacity for __n elements.
    // Strong guarantee.  Either do it or don't touch anything.
    pub unsafe fn __add_back_capacity_usize(this: *mut Self, __n: usize) {
        let a: *mut allocator_pair_Tagged_String__i32 = Self::__alloc(this);
        let mut nb = Self::__recommend_blocks(
            __n.wrapping_add(__split_buffer_pointer_layout_35c8::empty(&raw const (*this).__map_.base) as usize),
        );
        // Number of unused blocks at front:
        let mut front_capacity: usize = Self::__front_spare(this) / 32;
        front_capacity = front_capacity.min(nb);
        nb = nb.wrapping_sub(front_capacity);
        // If __nb == 0, then we have sufficient capacity.
        if nb == 0 {
            (*this).__start_ = (*this).__start_.wrapping_sub(32usize.wrapping_mul(front_capacity));
            while front_capacity > 0 {
                let mut pt = *__split_buffer_4b14::front(&raw mut (*this).__map_);
                __split_buffer_4b14::pop_front(&raw mut (*this).__map_);
                __split_buffer_4b14::emplace_back_pair_Tagged_String__i32_ptr_ref(&raw mut (*this).__map_, &raw mut pt);
                front_capacity = front_capacity.wrapping_sub(1);
            }
        } else if nb
            <= __split_buffer_pointer_layout_35c8::capacity(&raw const (*this).__map_.base)
                .wrapping_sub(__split_buffer_pointer_layout_35c8::size(&raw const (*this).__map_.base))
        {
            // until all buffers are allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            while nb > 0 {
                if __split_buffer_pointer_layout_35c8::__back_spare(&raw const (*this).__map_.base) == 0 {
                    break;
                }
                __split_buffer_4b14::emplace_back_pair_Tagged_String__i32_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_3d40::allocate(a, 32),
                );
                nb = nb.wrapping_sub(1);
            }
            while nb > 0 {
                __split_buffer_4b14::emplace_front_pair_Tagged_String__i32_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_3d40::allocate(a, 32),
                );
                nb = nb.wrapping_sub(1);
                front_capacity = front_capacity.wrapping_add(1);
                (*this).__start_ = (*this).__start_.wrapping_add(32isize.wrapping_sub(
                    (__split_buffer_pointer_layout_35c8::size(&raw const (*this).__map_.base) == 1) as isize,
                ) as usize);
            }
            // Done allocating, reorder capacity
            (*this).__start_ = (*this).__start_.wrapping_sub(32usize.wrapping_mul(front_capacity));
            while front_capacity > 0 {
                let mut pt_2 = *__split_buffer_4b14::front(&raw mut (*this).__map_);
                __split_buffer_4b14::pop_front(&raw mut (*this).__map_);
                __split_buffer_4b14::emplace_back_pair_Tagged_String__i32_ptr_ref(
                    &raw mut (*this).__map_,
                    &raw mut pt_2,
                );
                front_capacity = front_capacity.wrapping_sub(1);
            }
        } else {
            let ds: usize = front_capacity.wrapping_mul(32);
            let mut buf = rt::room!(__split_buffer_4b14);
            __split_buffer_4b14::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_35c8::capacity(&raw const (*this).__map_.base))
                    .max(nb.wrapping_add(__split_buffer_pointer_layout_35c8::size(&raw const (*this).__map_.base))),
                __split_buffer_pointer_layout_35c8::size(&raw const (*this).__map_.base).wrapping_sub(front_capacity),
                *__split_buffer_pointer_layout_35c8::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_8df7c);
            __Cr___make_exception_guard_Lambda_Lambda_135_d330b(
                &raw mut guard,
                deque_pair_Tagged_String__i32___add_back_capacity_Lambda { this_: this, __buf: &raw mut buf, __a: a },
            );
            while nb > 0 {
                __split_buffer_4b14::emplace_back_pair_Tagged_String__i32_ptr(
                    &raw mut buf,
                    &mut allocator_traits_3d40::allocate(a, 32),
                );
                // ASan: this is an empty container, we have to poison the whole block
                nb = nb.wrapping_sub(1);
            }
            __Cr___exception_guard_noexceptions_Lambda_8df7c::__complete(&raw mut guard);
            while front_capacity > 0 {
                __split_buffer_4b14::emplace_back_pair_Tagged_String__i32_ptr_ref(
                    &raw mut buf,
                    __split_buffer_4b14::front(&raw mut (*this).__map_),
                );
                __split_buffer_4b14::pop_front(&raw mut (*this).__map_);
                front_capacity = front_capacity.wrapping_sub(1);
            }
            let mut i = __split_buffer_pointer_layout_35c8::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_35c8::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_4b14::emplace_front_pair_Tagged_String__i32_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_4b14::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
            (*this).__start_ = (*this).__start_.wrapping_sub(ds);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_pair_Tagged_String__i32___add_back_capacity_Lambda {
    pub this_: *mut deque_pair_Tagged_String__i32,
    pub __buf: *mut __split_buffer_4b14,
    pub __a: *mut allocator_pair_Tagged_String__i32,
}

impl deque_56e4 {
    pub unsafe fn pop_front(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2192: libc++ Hardening assertion !empty() failed: deque::pop_front called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::size(this);
        let a: *mut RecyclingZoneAllocator_120f = Self::__alloc(this);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        (*this).__start_ = (*this).__start_.wrapping_add(1);
        Self::__maybe_remove_front_spare(this, true);
    }
}

impl deque_pair_i32_V8StackTraceId {
    pub unsafe fn pop_front(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2192: libc++ Hardening assertion !empty() failed: deque::pop_front called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::size(this);
        let a: *mut allocator_pair_i32_V8StackTraceId = Self::__alloc(this);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        (*this).__start_ = (*this).__start_.wrapping_add(1);
        Self::__maybe_remove_front_spare(this, true);
    }
}

impl deque_pair_usize_usize {
    pub unsafe fn pop_front(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2192: libc++ Hardening assertion !empty() failed: deque::pop_front called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::size(this);
        let a: *mut allocator_pair_usize_usize = Self::__alloc(this);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        (*this).__start_ = (*this).__start_.wrapping_add(1);
        Self::__maybe_remove_front_spare(this, true);
    }
}

impl deque_pair_Nestability_unique_ptr_Task {
    pub unsafe fn pop_front(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2192: libc++ Hardening assertion !empty() failed: deque::pop_front called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::size(this);
        let a: *mut allocator_pair_Nestability_unique_ptr_Task = Self::__alloc(this);
        allocator_traits_ca48::destroy_3a2d(
            *a,
            __to_address_pair_Nestability_unique_ptr_Task(
                (*__split_buffer_pointer_layout_7054::begin(&raw mut (*this).__map_.base).add((*this).__start_ / 32))
                    .add((*this).__start_ % 32),
            ),
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        (*this).__start_ = (*this).__start_.wrapping_add(1);
        Self::__maybe_remove_front_spare(this, true);
    }
}

impl deque_pair_fn_void_ptr {
    pub unsafe fn pop_front(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2192: libc++ Hardening assertion !empty() failed: deque::pop_front called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::size(this);
        let a: *mut __Cr_allocator_pair_fn_void_ptr_54781 = Self::__alloc(this);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        (*this).__start_ = (*this).__start_.wrapping_add(1);
        Self::__maybe_remove_front_spare(this, true);
    }
}

impl deque_unique_ptr_IdleTask {
    pub unsafe fn pop_front(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2192: libc++ Hardening assertion !empty() failed: deque::pop_front called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::size(this);
        let a: *mut allocator_unique_ptr_IdleTask = Self::__alloc(this);
        allocator_traits_allocator_unique_ptr_IdleTask::destroy_unique_ptr_IdleTask_0(
            *a,
            __to_address_unique_ptr_IdleTask(
                (*__split_buffer_pointer_layout_9a46::begin(&raw mut (*this).__map_.base).add((*this).__start_ / 64))
                    .add((*this).__start_ % 64),
            ),
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        (*this).__start_ = (*this).__start_.wrapping_add(1);
        Self::__maybe_remove_front_spare(this, true);
    }
}

impl deque_unique_ptr_Task {
    pub unsafe fn pop_front(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2192: libc++ Hardening assertion !empty() failed: deque::pop_front called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::size(this);
        let a: *mut allocator_unique_ptr_Task = Self::__alloc(this);
        allocator_traits_allocator_unique_ptr_Task::destroy_unique_ptr_Task_0(
            *a,
            __to_address_unique_ptr_Task(
                (*__split_buffer_pointer_layout_650e::begin(&raw mut (*this).__map_.base).add((*this).__start_ / 64))
                    .add((*this).__start_ % 64),
            ),
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        (*this).__start_ = (*this).__start_.wrapping_add(1);
        Self::__maybe_remove_front_spare(this, true);
    }
}

impl deque_0f0e {
    pub unsafe fn pop_front(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2192: libc++ Hardening assertion !empty() failed: deque::pop_front called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::size(this);
        let a: *mut allocator_8103 = Self::__alloc(this);
        allocator_traits_c11d::destroy_366a(
            *a,
            __to_address_5c79(
                (*__split_buffer_pointer_layout_2eb2::begin(&raw mut (*this).__map_.base).add((*this).__start_ / 64))
                    .add((*this).__start_ % 64),
            ),
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        (*this).__start_ = (*this).__start_.wrapping_add(1);
        Self::__maybe_remove_front_spare(this, true);
    }
}

impl deque_unique_ptr_DelayedEventBase {
    pub unsafe fn pop_front(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2192: libc++ Hardening assertion !empty() failed: deque::pop_front called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::size(this);
        let a: *mut allocator_unique_ptr_DelayedEventBase = Self::__alloc(this);
        allocator_traits_2b48::destroy_unique_ptr_DelayedEventBase_0(
            *a,
            __to_address_unique_ptr_DelayedEventBase(
                (*__split_buffer_pointer_layout_c799::begin(&raw mut (*this).__map_.base).add((*this).__start_ / 64))
                    .add((*this).__start_ % 64),
            ),
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        (*this).__start_ = (*this).__start_.wrapping_add(1);
        Self::__maybe_remove_front_spare(this, true);
    }
}

impl deque_unique_ptr_V8ConsoleMessage {
    pub unsafe fn pop_front(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2192: libc++ Hardening assertion !empty() failed: deque::pop_front called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::size(this);
        let a: *mut allocator_unique_ptr_V8ConsoleMessage = Self::__alloc(this);
        allocator_traits_319e::destroy_unique_ptr_V8ConsoleMessage_0(
            *a,
            __to_address_unique_ptr_V8ConsoleMessage(
                (*__split_buffer_pointer_layout_30a0::begin(&raw mut (*this).__map_.base).add((*this).__start_ / 64))
                    .add((*this).__start_ % 64),
            ),
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        (*this).__start_ = (*this).__start_.wrapping_add(1);
        Self::__maybe_remove_front_spare(this, true);
    }
}

impl deque_vector_DeserializationUnit {
    pub unsafe fn pop_front(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2192: libc++ Hardening assertion !empty() failed: deque::pop_front called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::size(this);
        let a: *mut allocator_vector_DeserializationUnit = Self::__alloc(this);
        allocator_traits_a53d::destroy_vector_DeserializationUnit_0(
            *a,
            __to_address_vector_DeserializationUnit(
                (*__split_buffer_pointer_layout_7c18::begin(&raw mut (*this).__map_.base).add((*this).__start_ / 21))
                    .add((*this).__start_ % 21),
            ),
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        (*this).__start_ = (*this).__start_.wrapping_add(1);
        Self::__maybe_remove_front_spare(this, true);
    }
}

impl deque_TurbofanCompilationJob_ptr {
    pub unsafe fn pop_front(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2192: libc++ Hardening assertion !empty() failed: deque::pop_front called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::size(this);
        let a: *mut allocator_TurbofanCompilationJob_ptr = Self::__alloc(this);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        (*this).__start_ = (*this).__start_.wrapping_add(1);
        Self::__maybe_remove_front_spare(this, true);
    }
}

impl deque_BasicBlock_ptr_10e1 {
    pub unsafe fn pop_front(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2192: libc++ Hardening assertion !empty() failed: deque::pop_front called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::size(this);
        let a: *mut RecyclingZoneAllocator_BasicBlock_ptr = Self::__alloc(this);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        (*this).__start_ = (*this).__start_.wrapping_add(1);
        Self::__maybe_remove_front_spare(this, true);
    }
}

impl deque_Node_ptr {
    pub unsafe fn pop_front(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2192: libc++ Hardening assertion !empty() failed: deque::pop_front called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::size(this);
        let a: *mut __Cr_allocator_Node_ptr_7b282 = Self::__alloc(this);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        (*this).__start_ = (*this).__start_.wrapping_add(1);
        Self::__maybe_remove_front_spare(this, true);
    }
}

impl deque_Node_ptr_4d47 {
    pub unsafe fn pop_front(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2192: libc++ Hardening assertion !empty() failed: deque::pop_front called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::size(this);
        let a: *mut RecyclingZoneAllocator_Node_ptr = Self::__alloc(this);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        (*this).__start_ = (*this).__start_.wrapping_add(1);
        Self::__maybe_remove_front_spare(this, true);
    }
}

impl deque_OpIndex_0940 {
    pub unsafe fn pop_front(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2192: libc++ Hardening assertion !empty() failed: deque::pop_front called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::size(this);
        let a: *mut RecyclingZoneAllocator_OpIndex = Self::__alloc(this);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        (*this).__start_ = (*this).__start_.wrapping_add(1);
        Self::__maybe_remove_front_spare(this, true);
    }
}

impl deque_CachedScript {
    pub unsafe fn pop_front(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2192: libc++ Hardening assertion !empty() failed: deque::pop_front called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::size(this);
        let a: *mut allocator_CachedScript = Self::__alloc(this);
        allocator_traits_allocator_CachedScript::destroy_CachedScript_0(
            *a,
            __to_address_CachedScript(
                (*__split_buffer_pointer_layout_a1e6::begin(&raw mut (*this).__map_.base).add((*this).__start_ / 5))
                    .add((*this).__start_ % 5),
            ),
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        (*this).__start_ = (*this).__start_.wrapping_add(1);
        Self::__maybe_remove_front_spare(this, true);
    }
}

impl __Cr_deque_State_d032c {
    pub unsafe fn pop_back(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2206: libc++ Hardening assertion !empty() failed: deque::pop_back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::size(this);
        let a: *mut __Cr_allocator_State_f7dd1 = Self::__alloc(this);
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        Self::__maybe_remove_back_spare(this, true);
    }
}

impl deque_i32 {
    pub unsafe fn pop_back(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2206: libc++ Hardening assertion !empty() failed: deque::pop_back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::size(this);
        let a: *mut allocator_i32 = Self::__alloc(this);
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        Self::__maybe_remove_back_spare(this, true);
    }
}

impl deque_i32_RecyclingZoneAllocator_i32 {
    pub unsafe fn pop_back(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2206: libc++ Hardening assertion !empty() failed: deque::pop_back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::size(this);
        let a: *mut RecyclingZoneAllocator_i32 = Self::__alloc(this);
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        Self::__maybe_remove_back_spare(this, true);
    }
}

impl deque___state_i8 {
    pub unsafe fn pop_back(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2206: libc++ Hardening assertion !empty() failed: deque::pop_back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::size(this);
        let a: *mut allocator___state_i8 = Self::__alloc(this);
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        allocator_traits_allocator___state_i8::destroy___state_i8_0(
            *a,
            __to_address___state_i8(
                (*__split_buffer_pointer_layout_87d5::begin(&raw mut (*this).__map_.base).add(p / 5)).add(p % 5),
            ),
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        Self::__maybe_remove_back_spare(this, true);
    }
}

impl deque_pair_Tagged_String__i32 {
    pub unsafe fn pop_back(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2206: libc++ Hardening assertion !empty() failed: deque::pop_back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::size(this);
        let a: *mut allocator_pair_Tagged_String__i32 = Self::__alloc(this);
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        Self::__maybe_remove_back_spare(this, true);
    }
}

impl deque_usize_2cf9 {
    pub unsafe fn pop_back(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2206: libc++ Hardening assertion !empty() failed: deque::pop_back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::size(this);
        let a: *mut RecyclingZoneAllocator_usize = Self::__alloc(this);
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        Self::__maybe_remove_back_spare(this, true);
    }
}

impl deque_bdaa {
    pub unsafe fn pop_back(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2206: libc++ Hardening assertion !empty() failed: deque::pop_back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::size(this);
        let a: *mut RecyclingZoneAllocator_0574 = Self::__alloc(this);
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        Self::__maybe_remove_back_spare(this, true);
    }
}

impl deque_LoopStackEntry_c079 {
    pub unsafe fn pop_back(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2206: libc++ Hardening assertion !empty() failed: deque::pop_back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::size(this);
        let a: *mut RecyclingZoneAllocator_LoopStackEntry = Self::__alloc(this);
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        Self::__maybe_remove_back_spare(this, true);
    }
}

impl deque_ExceptionHandler_bb29 {
    pub unsafe fn pop_back(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2206: libc++ Hardening assertion !empty() failed: deque::pop_back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::size(this);
        let a: *mut RecyclingZoneAllocator_ExceptionHandler = Self::__alloc(this);
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        Self::__maybe_remove_back_spare(this, true);
    }
}

impl deque_IteratorsStates_9124 {
    pub unsafe fn pop_back(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2206: libc++ Hardening assertion !empty() failed: deque::pop_back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::size(this);
        let a: *mut RecyclingZoneAllocator_IteratorsStates = Self::__alloc(this);
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        Self::__maybe_remove_back_spare(this, true);
    }
}

impl deque_DFSStackEntry_fc16 {
    pub unsafe fn pop_back(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2206: libc++ Hardening assertion !empty() failed: deque::pop_back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::size(this);
        let a: *mut RecyclingZoneAllocator_DFSStackEntry = Self::__alloc(this);
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        Self::__maybe_remove_back_spare(this, true);
    }
}

impl deque_NodeState_1aea {
    pub unsafe fn pop_back(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2206: libc++ Hardening assertion !empty() failed: deque::pop_back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::size(this);
        let a: *mut internal_RecyclingZoneAllocator_NodeState_4261c = Self::__alloc(this);
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        Self::__maybe_remove_back_spare(this, true);
    }
}

impl deque_NodeState_4cfa {
    pub unsafe fn pop_back(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2206: libc++ Hardening assertion !empty() failed: deque::pop_back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::size(this);
        let a: *mut internal_RecyclingZoneAllocator_NodeState_bd13e = Self::__alloc(this);
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        Self::__maybe_remove_back_spare(this, true);
    }
}

impl deque_Node_ptr_4d47 {
    pub unsafe fn pop_back(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2206: libc++ Hardening assertion !empty() failed: deque::pop_back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::size(this);
        let a: *mut RecyclingZoneAllocator_Node_ptr = Self::__alloc(this);
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        Self::__maybe_remove_back_spare(this, true);
    }
}

impl deque_NodeState_f858 {
    pub unsafe fn pop_back(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2206: libc++ Hardening assertion !empty() failed: deque::pop_back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::size(this);
        let a: *mut internal_RecyclingZoneAllocator_NodeState_9628a = Self::__alloc(this);
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        Self::__maybe_remove_back_spare(this, true);
    }
}

impl deque_RpoNumber_4d12 {
    pub unsafe fn pop_back(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2206: libc++ Hardening assertion !empty() failed: deque::pop_back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::size(this);
        let a: *mut RecyclingZoneAllocator_RpoNumber = Self::__alloc(this);
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        Self::__maybe_remove_back_spare(this, true);
    }
}

impl deque_SnapshotData_afd0 {
    pub unsafe fn pop_back(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2206: libc++ Hardening assertion !empty() failed: deque::pop_back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::size(this);
        let a: *mut internal_RecyclingZoneAllocator_SnapshotData_d42ce = Self::__alloc(this);
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        Self::__maybe_remove_back_spare(this, true);
    }
}

impl deque_SnapshotData_7069 {
    pub unsafe fn pop_back(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2206: libc++ Hardening assertion !empty() failed: deque::pop_back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::size(this);
        let a: *mut internal_RecyclingZoneAllocator_SnapshotData_4ef00 = Self::__alloc(this);
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        Self::__maybe_remove_back_spare(this, true);
    }
}

impl deque_SnapshotData_a200 {
    pub unsafe fn pop_back(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2206: libc++ Hardening assertion !empty() failed: deque::pop_back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::size(this);
        let a: *mut internal_RecyclingZoneAllocator_SnapshotData_dcdaa = Self::__alloc(this);
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        Self::__maybe_remove_back_spare(this, true);
    }
}

impl deque_SnapshotData_c65f {
    pub unsafe fn pop_back(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2206: libc++ Hardening assertion !empty() failed: deque::pop_back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::size(this);
        let a: *mut internal_RecyclingZoneAllocator_SnapshotData_faffd = Self::__alloc(this);
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        Self::__maybe_remove_back_spare(this, true);
    }
}

impl deque_SnapshotData_bcc7 {
    pub unsafe fn pop_back(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2206: libc++ Hardening assertion !empty() failed: deque::pop_back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::size(this);
        let a: *mut internal_RecyclingZoneAllocator_SnapshotData_8f521 = Self::__alloc(this);
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        Self::__maybe_remove_back_spare(this, true);
    }
}

impl deque_SnapshotData_50f3 {
    pub unsafe fn pop_back(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2206: libc++ Hardening assertion !empty() failed: deque::pop_back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::size(this);
        let a: *mut internal_RecyclingZoneAllocator_SnapshotData_b67b5 = Self::__alloc(this);
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        Self::__maybe_remove_back_spare(this, true);
    }
}

impl deque_SnapshotData_881b {
    pub unsafe fn pop_back(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2206: libc++ Hardening assertion !empty() failed: deque::pop_back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::size(this);
        let a: *mut internal_RecyclingZoneAllocator_SnapshotData_de640 = Self::__alloc(this);
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        Self::__maybe_remove_back_spare(this, true);
    }
}

impl deque_SnapshotData_46ac {
    pub unsafe fn pop_back(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2206: libc++ Hardening assertion !empty() failed: deque::pop_back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::size(this);
        let a: *mut internal_RecyclingZoneAllocator_SnapshotData_2b7b6 = Self::__alloc(this);
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        Self::__maybe_remove_back_spare(this, true);
    }
}

impl deque_SnapshotData_e104 {
    pub unsafe fn pop_back(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2206: libc++ Hardening assertion !empty() failed: deque::pop_back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::size(this);
        let a: *mut internal_RecyclingZoneAllocator_SnapshotData_2f703 = Self::__alloc(this);
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        Self::__maybe_remove_back_spare(this, true);
    }
}

impl deque_SnapshotData_5019 {
    pub unsafe fn pop_back(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2206: libc++ Hardening assertion !empty() failed: deque::pop_back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::size(this);
        let a: *mut internal_RecyclingZoneAllocator_SnapshotData_79755 = Self::__alloc(this);
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        Self::__maybe_remove_back_spare(this, true);
    }
}

impl deque_SnapshotData_be82 {
    pub unsafe fn pop_back(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2206: libc++ Hardening assertion !empty() failed: deque::pop_back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::size(this);
        let a: *mut internal_RecyclingZoneAllocator_SnapshotData_c9ef4 = Self::__alloc(this);
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        Self::__maybe_remove_back_spare(this, true);
    }
}

impl deque_LoopEffects_ptr_a090 {
    pub unsafe fn pop_back(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2206: libc++ Hardening assertion !empty() failed: deque::pop_back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::size(this);
        let a: *mut RecyclingZoneAllocator_LoopEffects_ptr = Self::__alloc(this);
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        Self::__maybe_remove_back_spare(this, true);
    }
}

impl deque_bcc4 {
    pub unsafe fn pop_back(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2206: libc++ Hardening assertion !empty() failed: deque::pop_back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::size(this);
        let a: *mut RecyclingZoneAllocator_HandlerTableEntry = Self::__alloc(this);
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        Self::__maybe_remove_back_spare(this, true);
    }
}

impl __Cr_deque_State_8b705 {
    pub unsafe fn pop_back(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2206: libc++ Hardening assertion !empty() failed: deque::pop_back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::size(this);
        let a: *mut __Cr_allocator_State_e6ba3 = Self::__alloc(this);
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        Self::__maybe_remove_back_spare(this, true);
    }
}

impl deque_pair_Nestability_unique_ptr_Task {
    pub unsafe fn erase(this: *mut Self, __f: __deque_iterator_eb47) -> __deque_iterator_fe89 {
        rt::check!(!op_eq___deque_iterator_eb47_ref(__f, __deque_iterator_eb47::new_1166(Self::end(this))), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"deque:2334: libc++ Hardening assertion __f != end() failed: deque::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let old_sz = Self::size(this);
        let b = Self::begin(this);
        let pos = op_sub___deque_iterator_eb47_ref(__f, __deque_iterator_eb47::new_1166(b));
        let p: __deque_iterator_fe89 = b.op_add(pos);
        let a: *mut allocator_pair_Nestability_unique_ptr_Task = Self::__alloc(this);
        if pos as usize <= Self::size(this).wrapping_sub(1) / 2 {
            move_backward_db85(b, p, next_0973(p, 1));
            allocator_traits_ca48::destroy_3a2d(*a, b.op_deref());
            let p_1 = Self::__size(this);
            *p_1 = (*p_1).wrapping_sub(1);
            (*this).__start_ = (*this).__start_.wrapping_add(1);
            Self::__maybe_remove_front_spare(this, true);
        } else {
            let i = move__8742(next_0973(p, 1), Self::end(this), p);
            allocator_traits_ca48::destroy_3a2d(*a, i.op_deref());
            let p_2 = Self::__size(this);
            *p_2 = (*p_2).wrapping_sub(1);
            Self::__maybe_remove_back_spare(this, true);
        }
        Self::begin(this).op_add(pos)
    }
}

impl deque_TurbofanCompilationJob_ptr {
    pub unsafe fn erase(
        this: *mut Self,
        __f: __deque_iterator_3904,
        __l: __deque_iterator_3904,
    ) -> __deque_iterator_31f5 {
        rt::check!(__Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143(op_cmp___deque_iterator_3904_ref(__f, __l), _CmpUnspecifiedParam { _empty: 0 }), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"deque:2360: libc++ Hardening assertion __f <= __l failed: deque::erase(first, last) called with an invalid range\n".as_ptr()));
        let old_sz = Self::size(this);
        let n = op_sub___deque_iterator_3904_ref(__l, __f);
        let mut b = Self::begin(this);
        let pos = op_sub___deque_iterator_3904_ref(__f, __deque_iterator_3904::new_6dc3(b));
        let p: __deque_iterator_31f5 = b.op_add(pos);
        if n > 0 {
            let a: *mut allocator_TurbofanCompilationJob_ptr = Self::__alloc(this);
            if pos as usize <= Self::size(this).wrapping_sub(n as usize) / 2 {
                let i = move_backward_0746(b, p, p.op_add(n));
                while !op_eq___deque_iterator_31f5_ref(b, i) {
                    __deque_iterator_31f5::op_inc(&raw mut b);
                }
                let p_1 = Self::__size(this);
                *p_1 = (*p_1).wrapping_sub(n as usize);
                (*this).__start_ = (*this).__start_.wrapping_add(n as usize);
                while Self::__maybe_remove_front_spare(this, true) {}
            } else {
                let mut i_2 = move__16c9(p.op_add(n), Self::end(this), p);
                let e = Self::end(this);
                while !op_eq___deque_iterator_31f5_ref(i_2, e) {
                    __deque_iterator_31f5::op_inc(&raw mut i_2);
                }
                let p_2 = Self::__size(this);
                *p_2 = (*p_2).wrapping_sub(n as usize);
                while Self::__maybe_remove_back_spare(this, true) {}
            }
        }
        Self::begin(this).op_add(pos)
    }
}

impl deque_pair_Nestability_unique_ptr_Task {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __c: *mut Self) {
        __split_buffer_9d88::swap(&raw mut (*this).__map_, &raw mut (*__c).__map_);
        swap_usize(&raw mut (*this).__start_, &raw mut (*__c).__start_);
        swap_usize(Self::__size(this), Self::__size(__c));
    }
}

impl deque_unique_ptr_IdleTask {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __c: *mut Self) {
        __split_buffer_100a::swap(&raw mut (*this).__map_, &raw mut (*__c).__map_);
        swap_usize(&raw mut (*this).__start_, &raw mut (*__c).__start_);
        swap_usize(Self::__size(this), Self::__size(__c));
    }
}

impl deque_unique_ptr_DelayedEventBase {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __c: *mut Self) {
        __split_buffer_d258::swap(&raw mut (*this).__map_, &raw mut (*__c).__map_);
        swap_usize(&raw mut (*this).__start_, &raw mut (*__c).__start_);
        swap_usize(Self::__size(this), Self::__size(__c));
    }
}

impl __Cr_deque_State_d032c {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut __Cr_allocator_State_f7dd1 = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_52cc::size(&raw const (*this).__map_.base) > 2 {
            __Cr_allocator_traits_allocator_State_19e6e::deallocate(
                a,
                *__split_buffer_State_ptr_3c27::front(&raw mut (*this).__map_),
                32,
            );
            __split_buffer_State_ptr_3c27::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_52cc::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (32isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 32;
            }
            _ => {}
        }
    }
}

impl deque_i32 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut allocator_i32 = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_b97a::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_allocator_i32::deallocate(
                a,
                *__split_buffer_i32_ptr_8d4e::front(&raw mut (*this).__map_),
                128,
            );
            __split_buffer_i32_ptr_8d4e::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_b97a::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (128isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 128;
            }
            _ => {}
        }
    }
}

impl deque_i32_RecyclingZoneAllocator_i32 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_i32 = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_aa93::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_RecyclingZoneAllocator_i32::deallocate(
                a,
                *__split_buffer_i32_ptr_1938::front(&raw mut (*this).__map_),
                128,
            );
            __split_buffer_i32_ptr_1938::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_aa93::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (128isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 128;
            }
            _ => {}
        }
    }
}

impl deque_isize {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut allocator_isize = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_e707::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_allocator_isize::deallocate(
                a,
                *__split_buffer_isize_ptr_c709::front(&raw mut (*this).__map_),
                64,
            );
            __split_buffer_isize_ptr_c709::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_e707::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (64isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 64;
            }
            _ => {}
        }
    }
}

impl deque___state_i8 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut allocator___state_i8 = Self::__alloc(this);
        let mut i = Self::begin(this);
        let e = Self::end(this);
        while !op_eq___deque_iterator___state_i8_f415_ref(i, e) {
            allocator_traits_allocator___state_i8::destroy___state_i8_0(*a, i.op_deref());
            __deque_iterator___state_i8_f415::op_inc(&raw mut i);
        }
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_87d5::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_allocator___state_i8::deallocate(
                a,
                *__split_buffer___state_i8_ptr_c319::front(&raw mut (*this).__map_),
                5,
            );
            __split_buffer___state_i8_ptr_c319::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_87d5::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (5isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 5;
            }
            _ => {}
        }
    }
}

impl deque_56e4 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_120f = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_777b::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_6213::deallocate(a, *__split_buffer_fc4a::front(&raw mut (*this).__map_), 32);
            __split_buffer_fc4a::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_777b::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (32isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 32;
            }
            _ => {}
        }
    }
}

impl deque_pair_i32_V8StackTraceId {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut allocator_pair_i32_V8StackTraceId = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_d864::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_4206::deallocate(a, *__split_buffer_46fe::front(&raw mut (*this).__map_), 12);
            __split_buffer_46fe::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_d864::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (12isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 12;
            }
            _ => {}
        }
    }
}

impl deque_pair_usize_usize {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut allocator_pair_usize_usize = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_92ad::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_allocator_pair_usize_usize::deallocate(
                a,
                *__split_buffer_4b9f::front(&raw mut (*this).__map_),
                32,
            );
            __split_buffer_4b9f::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_92ad::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (32isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 32;
            }
            _ => {}
        }
    }
}

impl deque_pair_Tagged_String__i32 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut allocator_pair_Tagged_String__i32 = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_35c8::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_3d40::deallocate(a, *__split_buffer_4b14::front(&raw mut (*this).__map_), 32);
            __split_buffer_4b14::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_35c8::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (32isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 32;
            }
            _ => {}
        }
    }
}

impl deque_pair_Nestability_unique_ptr_Task {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut allocator_pair_Nestability_unique_ptr_Task = Self::__alloc(this);
        let mut i = Self::begin(this);
        let e = Self::end(this);
        while !op_eq___deque_iterator_fe89_ref(i, e) {
            allocator_traits_ca48::destroy_3a2d(*a, i.op_deref());
            __deque_iterator_fe89::op_inc(&raw mut i);
        }
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_7054::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_ca48::deallocate(a, *__split_buffer_9d88::front(&raw mut (*this).__map_), 32);
            __split_buffer_9d88::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_7054::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (32isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 32;
            }
            _ => {}
        }
    }
}

impl deque_pair_fn_void_ptr {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut __Cr_allocator_pair_fn_void_ptr_54781 = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_ec4b::size(&raw const (*this).__map_.base) > 2 {
            __Cr_allocator_traits_allocator_pair_fn_void_ptr_59f4f::deallocate(
                a,
                *__split_buffer_e6cb::front(&raw mut (*this).__map_),
                32,
            );
            __split_buffer_e6cb::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_ec4b::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (32isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 32;
            }
            _ => {}
        }
    }
}

impl deque_unique_ptr_IdleTask {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut allocator_unique_ptr_IdleTask = Self::__alloc(this);
        let mut i = Self::begin(this);
        let e = Self::end(this);
        while !op_eq___deque_iterator_172a_ref(i, e) {
            allocator_traits_allocator_unique_ptr_IdleTask::destroy_unique_ptr_IdleTask_0(*a, i.op_deref());
            __deque_iterator_172a::op_inc(&raw mut i);
        }
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_9a46::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_allocator_unique_ptr_IdleTask::deallocate(
                a,
                *__split_buffer_100a::front(&raw mut (*this).__map_),
                64,
            );
            __split_buffer_100a::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_9a46::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (64isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 64;
            }
            _ => {}
        }
    }
}

impl deque_unique_ptr_Task {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut allocator_unique_ptr_Task = Self::__alloc(this);
        let mut i = Self::begin(this);
        let e = Self::end(this);
        while !op_eq___deque_iterator_unique_ptr_Task_9da9_ref(i, e) {
            allocator_traits_allocator_unique_ptr_Task::destroy_unique_ptr_Task_0(*a, i.op_deref());
            __deque_iterator_unique_ptr_Task_9da9::op_inc(&raw mut i);
        }
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_650e::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_allocator_unique_ptr_Task::deallocate(
                a,
                *__split_buffer_6380::front(&raw mut (*this).__map_),
                64,
            );
            __split_buffer_6380::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_650e::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (64isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 64;
            }
            _ => {}
        }
    }
}

impl deque_0f0e {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut allocator_8103 = Self::__alloc(this);
        let mut i = Self::begin(this);
        let e = Self::end(this);
        while !op_eq___deque_iterator_09fb_ref(i, e) {
            allocator_traits_c11d::destroy_366a(*a, i.op_deref());
            __deque_iterator_09fb::op_inc(&raw mut i);
        }
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_2eb2::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_c11d::deallocate(a, *__split_buffer_1a8e::front(&raw mut (*this).__map_), 64);
            __split_buffer_1a8e::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_2eb2::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (64isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 64;
            }
            _ => {}
        }
    }
}

impl deque_unique_ptr_DelayedEventBase {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut allocator_unique_ptr_DelayedEventBase = Self::__alloc(this);
        let mut i = Self::begin(this);
        let e = Self::end(this);
        while !op_eq___deque_iterator_2c75_ref(i, e) {
            allocator_traits_2b48::destroy_unique_ptr_DelayedEventBase_0(*a, i.op_deref());
            __deque_iterator_2c75::op_inc(&raw mut i);
        }
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_c799::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_2b48::deallocate(a, *__split_buffer_d258::front(&raw mut (*this).__map_), 64);
            __split_buffer_d258::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_c799::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (64isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 64;
            }
            _ => {}
        }
    }
}

impl deque_unique_ptr_V8ConsoleMessage {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut allocator_unique_ptr_V8ConsoleMessage = Self::__alloc(this);
        let mut i = Self::begin(this);
        let e = Self::end(this);
        while !op_eq___deque_iterator_3129_ref(i, e) {
            allocator_traits_319e::destroy_unique_ptr_V8ConsoleMessage_0(*a, i.op_deref());
            __deque_iterator_3129::op_inc(&raw mut i);
        }
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_30a0::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_319e::deallocate(a, *__split_buffer_e572::front(&raw mut (*this).__map_), 64);
            __split_buffer_e572::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_30a0::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (64isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 64;
            }
            _ => {}
        }
    }
}

impl deque_vector_DeserializationUnit {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut allocator_vector_DeserializationUnit = Self::__alloc(this);
        let mut i = Self::begin(this);
        let e = Self::end(this);
        while !op_eq___deque_iterator_167a_ref(i, e) {
            allocator_traits_a53d::destroy_vector_DeserializationUnit_0(*a, i.op_deref());
            __deque_iterator_167a::op_inc(&raw mut i);
        }
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_7c18::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_a53d::deallocate(a, *__split_buffer_d53f::front(&raw mut (*this).__map_), 21);
            __split_buffer_d53f::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_7c18::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (21isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 21;
            }
            _ => {}
        }
    }
}

impl deque_usize_2cf9 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_usize = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_6df9::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_RecyclingZoneAllocator_usize::deallocate(
                a,
                *__split_buffer_usize_ptr_67df::front(&raw mut (*this).__map_),
                64,
            );
            __split_buffer_usize_ptr_67df::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_6df9::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (64isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 64;
            }
            _ => {}
        }
    }
}

impl deque_Node {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut allocator_Node = Self::__alloc(this);
        let mut i = Self::begin(this);
        let e = Self::end(this);
        while !op_eq___deque_iterator_Node_Node_ptr_95e4_ref(i, e) {
            allocator_traits_allocator_Node::destroy_Node_0(*a, i.op_deref());
            __deque_iterator_Node_Node_ptr_95e4::op_inc(&raw mut i);
        }
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_f0b3::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_allocator_Node::deallocate(
                a,
                *__split_buffer_Node_ptr_b42b::front(&raw mut (*this).__map_),
                5,
            );
            __split_buffer_Node_ptr_b42b::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_f0b3::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (5isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 5;
            }
            _ => {}
        }
    }
}

impl deque_SampleInfo {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut allocator_SampleInfo = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_22b6::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_allocator_SampleInfo::deallocate(
                a,
                *__split_buffer_SampleInfo_ptr_bb7d::front(&raw mut (*this).__map_),
                9,
            );
            __split_buffer_SampleInfo_ptr_bb7d::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_22b6::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (9isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 9;
            }
            _ => {}
        }
    }
}

impl deque_d2bf {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_DeoptimizationLiteral = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_555e::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_414e::deallocate(a, *__split_buffer_8363::front(&raw mut (*this).__map_), 32);
            __split_buffer_8363::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_555e::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (32isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 32;
            }
            _ => {}
        }
    }
}

impl deque_bdaa {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_0574 = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_1eb4::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_b058::deallocate(a, *__split_buffer_9c99::front(&raw mut (*this).__map_), 64);
            __split_buffer_9c99::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_1eb4::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (64isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 64;
            }
            _ => {}
        }
    }
}

impl deque_49b7 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_Handle_TrustedObject = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_bc2d::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_5091::deallocate(a, *__split_buffer_7559::front(&raw mut (*this).__map_), 64);
            __split_buffer_7559::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_bc2d::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (64isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 64;
            }
            _ => {}
        }
    }
}

impl deque_HeapEntry {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut allocator_HeapEntry = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_8038::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_allocator_HeapEntry::deallocate(
                a,
                *__split_buffer_HeapEntry_ptr_dcd5::front(&raw mut (*this).__map_),
                12,
            );
            __split_buffer_HeapEntry_ptr_dcd5::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_8038::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (12isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 12;
            }
            _ => {}
        }
    }
}

impl deque_HeapGraphEdge {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut allocator_HeapGraphEdge = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_24ef::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_allocator_HeapGraphEdge::deallocate(
                a,
                *__split_buffer_49cb::front(&raw mut (*this).__map_),
                21,
            );
            __split_buffer_49cb::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_24ef::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (21isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 21;
            }
            _ => {}
        }
    }
}

impl deque_CompressedEntry_0ded {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_CompressedEntry = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_8327::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_6095::deallocate(a, *__split_buffer_219a::front(&raw mut (*this).__map_), 16);
            __split_buffer_219a::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_8327::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (16isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 16;
            }
            _ => {}
        }
    }
}

impl deque_TurbofanCompilationJob_ptr {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut allocator_TurbofanCompilationJob_ptr = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_b1ab::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_cd8a::deallocate(a, *__split_buffer_0893::front(&raw mut (*this).__map_), 64);
            __split_buffer_0893::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_b1ab::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (64isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 64;
            }
            _ => {}
        }
    }
}

impl deque_BasicBlock_ptr_10e1 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_BasicBlock_ptr = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_1c3d::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_4621::deallocate(a, *__split_buffer_47f9::front(&raw mut (*this).__map_), 64);
            __split_buffer_47f9::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_1c3d::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (64isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 64;
            }
            _ => {}
        }
    }
}

impl deque_LoopStackEntry_c079 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_LoopStackEntry = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_4467::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_55c9::deallocate(a, *__split_buffer_3d08::front(&raw mut (*this).__map_), 64);
            __split_buffer_3d08::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_4467::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (64isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 64;
            }
            _ => {}
        }
    }
}

impl deque_ExceptionHandler_bb29 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_ExceptionHandler = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_9dce::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_8ab7::deallocate(a, *__split_buffer_e853::front(&raw mut (*this).__map_), 32);
            __split_buffer_e853::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_9dce::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (32isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 32;
            }
            _ => {}
        }
    }
}

impl deque_IteratorsStates_9124 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_IteratorsStates = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_b9f3::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_3414::deallocate(a, *__split_buffer_e74c::front(&raw mut (*this).__map_), 12);
            __split_buffer_e74c::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_b9f3::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (12isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 12;
            }
            _ => {}
        }
    }
}

impl deque_DFSStackEntry_fc16 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_DFSStackEntry = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_f99e::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_9b75::deallocate(a, *__split_buffer_64ef::front(&raw mut (*this).__map_), 9);
            __split_buffer_64ef::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_f99e::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (9isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 9;
            }
            _ => {}
        }
    }
}

impl deque_aad3 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_DeoptimizationExit_ptr = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_b7a4::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_be11::deallocate(a, *__split_buffer_60c3::front(&raw mut (*this).__map_), 64);
            __split_buffer_60c3::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_b7a4::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (64isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 64;
            }
            _ => {}
        }
    }
}

impl deque_NodeState_1aea {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut internal_RecyclingZoneAllocator_NodeState_4261c = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_be9e::size(&raw const (*this).__map_.base) > 2 {
            __Cr_allocator_traits_RecyclingZoneAllocator_NodeState_2385f::deallocate(
                a,
                *__split_buffer_NodeState_ptr_5ec3::front(&raw mut (*this).__map_),
                32,
            );
            __split_buffer_NodeState_ptr_5ec3::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_be9e::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (32isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 32;
            }
            _ => {}
        }
    }
}

impl deque_NodeState_4cfa {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut internal_RecyclingZoneAllocator_NodeState_bd13e = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_a571::size(&raw const (*this).__map_.base) > 2 {
            __Cr_allocator_traits_RecyclingZoneAllocator_NodeState_4c83d::deallocate(
                a,
                *__split_buffer_NodeState_ptr_145e::front(&raw mut (*this).__map_),
                32,
            );
            __split_buffer_NodeState_ptr_145e::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_a571::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (32isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 32;
            }
            _ => {}
        }
    }
}

impl deque_Node_ptr {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut __Cr_allocator_Node_ptr_7b282 = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_a3f4::size(&raw const (*this).__map_.base) > 2 {
            __Cr_allocator_traits_allocator_Node_ptr_8c314::deallocate(
                a,
                *__split_buffer_Node_ptr_ptr_ac34::front(&raw mut (*this).__map_),
                64,
            );
            __split_buffer_Node_ptr_ptr_ac34::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_a3f4::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (64isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 64;
            }
            _ => {}
        }
    }
}

impl deque_Node_ptr_4d47 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_Node_ptr = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_1e5d::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_RecyclingZoneAllocator_Node_ptr::deallocate(
                a,
                *__split_buffer_Node_ptr_ptr_0258::front(&raw mut (*this).__map_),
                64,
            );
            __split_buffer_Node_ptr_ptr_0258::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_1e5d::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (64isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 64;
            }
            _ => {}
        }
    }
}

impl deque_NodeState_f858 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut internal_RecyclingZoneAllocator_NodeState_9628a = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_f220::size(&raw const (*this).__map_.base) > 2 {
            __Cr_allocator_traits_RecyclingZoneAllocator_NodeState_2764a::deallocate(
                a,
                *__split_buffer_NodeState_ptr_ddc8::front(&raw mut (*this).__map_),
                32,
            );
            __split_buffer_NodeState_ptr_ddc8::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_f220::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (32isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 32;
            }
            _ => {}
        }
    }
}

impl deque_RpoNumber_4d12 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_RpoNumber = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_e51c::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_RecyclingZoneAllocator_RpoNumber::deallocate(
                a,
                *__split_buffer_RpoNumber_ptr_736d::front(&raw mut (*this).__map_),
                128,
            );
            __split_buffer_RpoNumber_ptr_736d::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_e51c::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (128isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 128;
            }
            _ => {}
        }
    }
}

impl deque_OpIndex_0940 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_OpIndex = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_3f8c::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_RecyclingZoneAllocator_OpIndex::deallocate(
                a,
                *__split_buffer_OpIndex_ptr_6958::front(&raw mut (*this).__map_),
                128,
            );
            __split_buffer_OpIndex_ptr_6958::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_3f8c::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (128isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 128;
            }
            _ => {}
        }
    }
}

impl deque_SnapshotData_afd0 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut internal_RecyclingZoneAllocator_SnapshotData_d42ce = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_eed4::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_9439::deallocate(
                a,
                *__split_buffer_SnapshotData_ptr_b84f::front(&raw mut (*this).__map_),
                16,
            );
            __split_buffer_SnapshotData_ptr_b84f::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_eed4::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (16isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 16;
            }
            _ => {}
        }
    }
}

impl deque_SnapshotData_7069 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut internal_RecyclingZoneAllocator_SnapshotData_4ef00 = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_0e2c::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_1ac4::deallocate(
                a,
                *__split_buffer_SnapshotData_ptr_a8cb::front(&raw mut (*this).__map_),
                16,
            );
            __split_buffer_SnapshotData_ptr_a8cb::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_0e2c::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (16isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 16;
            }
            _ => {}
        }
    }
}

impl deque_SnapshotData_a200 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut internal_RecyclingZoneAllocator_SnapshotData_dcdaa = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_04ae::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_077e::deallocate(
                a,
                *__split_buffer_SnapshotData_ptr_0346::front(&raw mut (*this).__map_),
                16,
            );
            __split_buffer_SnapshotData_ptr_0346::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_04ae::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (16isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 16;
            }
            _ => {}
        }
    }
}

impl deque_SnapshotData_c65f {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut internal_RecyclingZoneAllocator_SnapshotData_faffd = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_456d::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_0d5d::deallocate(
                a,
                *__split_buffer_SnapshotData_ptr_2f62::front(&raw mut (*this).__map_),
                16,
            );
            __split_buffer_SnapshotData_ptr_2f62::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_456d::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (16isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 16;
            }
            _ => {}
        }
    }
}

impl deque_SnapshotData_bcc7 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut internal_RecyclingZoneAllocator_SnapshotData_8f521 = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_bc73::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_7f3a::deallocate(
                a,
                *__split_buffer_SnapshotData_ptr_f82f::front(&raw mut (*this).__map_),
                16,
            );
            __split_buffer_SnapshotData_ptr_f82f::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_bc73::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (16isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 16;
            }
            _ => {}
        }
    }
}

impl deque_SnapshotData_50f3 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut internal_RecyclingZoneAllocator_SnapshotData_b67b5 = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_e2ba::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_02da::deallocate(
                a,
                *__split_buffer_SnapshotData_ptr_63be::front(&raw mut (*this).__map_),
                16,
            );
            __split_buffer_SnapshotData_ptr_63be::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_e2ba::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (16isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 16;
            }
            _ => {}
        }
    }
}

impl deque_SnapshotData_881b {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut internal_RecyclingZoneAllocator_SnapshotData_de640 = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_51dd::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_47f2::deallocate(
                a,
                *__split_buffer_SnapshotData_ptr_5413::front(&raw mut (*this).__map_),
                16,
            );
            __split_buffer_SnapshotData_ptr_5413::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_51dd::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (16isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 16;
            }
            _ => {}
        }
    }
}

impl deque_SnapshotData_46ac {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut internal_RecyclingZoneAllocator_SnapshotData_2b7b6 = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_f4aa::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_9367::deallocate(
                a,
                *__split_buffer_SnapshotData_ptr_b219::front(&raw mut (*this).__map_),
                16,
            );
            __split_buffer_SnapshotData_ptr_b219::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_f4aa::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (16isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 16;
            }
            _ => {}
        }
    }
}

impl deque_SnapshotData_e104 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut internal_RecyclingZoneAllocator_SnapshotData_2f703 = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_7f18::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_1574::deallocate(
                a,
                *__split_buffer_SnapshotData_ptr_0cc3::front(&raw mut (*this).__map_),
                16,
            );
            __split_buffer_SnapshotData_ptr_0cc3::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_7f18::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (16isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 16;
            }
            _ => {}
        }
    }
}

impl deque_SnapshotData_5019 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut internal_RecyclingZoneAllocator_SnapshotData_79755 = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_84dc::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_8bd2::deallocate(
                a,
                *__split_buffer_SnapshotData_ptr_601f::front(&raw mut (*this).__map_),
                16,
            );
            __split_buffer_SnapshotData_ptr_601f::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_84dc::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (16isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 16;
            }
            _ => {}
        }
    }
}

impl deque_SnapshotData_be82 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut internal_RecyclingZoneAllocator_SnapshotData_c9ef4 = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_71f5::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_dbb2::deallocate(
                a,
                *__split_buffer_SnapshotData_ptr_4044::front(&raw mut (*this).__map_),
                16,
            );
            __split_buffer_SnapshotData_ptr_4044::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_71f5::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (16isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 16;
            }
            _ => {}
        }
    }
}

impl deque_6134 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_9251 = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_79f4::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_c927::deallocate(a, *__split_buffer_203a::front(&raw mut (*this).__map_), 42);
            __split_buffer_203a::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_79f4::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (42isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 42;
            }
            _ => {}
        }
    }
}

impl deque_e3a6 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_b8d8 = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_53a3::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_927a::deallocate(a, *__split_buffer_96f6::front(&raw mut (*this).__map_), 32);
            __split_buffer_96f6::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_53a3::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (32isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 32;
            }
            _ => {}
        }
    }
}

impl deque_d88b {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_53d5 = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_2171::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_8d80::deallocate(a, *__split_buffer_fdea::front(&raw mut (*this).__map_), 21);
            __split_buffer_fdea::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_2171::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (21isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 21;
            }
            _ => {}
        }
    }
}

impl deque_180c {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_ba6a = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_5280::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_68e2::deallocate(a, *__split_buffer_e577::front(&raw mut (*this).__map_), 8);
            __split_buffer_e577::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_5280::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (8isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 8;
            }
            _ => {}
        }
    }
}

impl deque_b10c {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_f1a1 = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_e726::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_6da9::deallocate(a, *__split_buffer_977a::front(&raw mut (*this).__map_), 16);
            __split_buffer_977a::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_e726::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (16isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 16;
            }
            _ => {}
        }
    }
}

impl deque_d7d8 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_6d78 = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_4230::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_4546::deallocate(a, *__split_buffer_cb75::front(&raw mut (*this).__map_), 8);
            __split_buffer_cb75::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_4230::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (8isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 8;
            }
            _ => {}
        }
    }
}

impl deque_93ed {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_60cc = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_1787::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_faa3::deallocate(a, *__split_buffer_bb1b::front(&raw mut (*this).__map_), 12);
            __split_buffer_bb1b::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_1787::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (12isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 12;
            }
            _ => {}
        }
    }
}

impl deque_d498 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_da3e = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_c9cb::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_8e71::deallocate(a, *__split_buffer_db35::front(&raw mut (*this).__map_), 16);
            __split_buffer_db35::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_c9cb::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (16isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 16;
            }
            _ => {}
        }
    }
}

impl deque_5871 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_b59e = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_1f4d::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_757a::deallocate(a, *__split_buffer_7f05::front(&raw mut (*this).__map_), 32);
            __split_buffer_7f05::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_1f4d::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (32isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 32;
            }
            _ => {}
        }
    }
}

impl deque_3aec {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_f760 = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_583a::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_70e7::deallocate(a, *__split_buffer_5e05::front(&raw mut (*this).__map_), 16);
            __split_buffer_5e05::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_583a::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (16isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 16;
            }
            _ => {}
        }
    }
}

impl deque_536b {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_61d1 = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_fddd::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_26cc::deallocate(a, *__split_buffer_6139::front(&raw mut (*this).__map_), 42);
            __split_buffer_6139::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_fddd::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (42isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 42;
            }
            _ => {}
        }
    }
}

impl deque_RegisterInfo_ptr_b783 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_RegisterInfo_ptr = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_6f84::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_8f02::deallocate(a, *__split_buffer_26db::front(&raw mut (*this).__map_), 64);
            __split_buffer_26db::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_6f84::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (64isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 64;
            }
            _ => {}
        }
    }
}

impl deque_LoopEffects_ptr_a090 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_LoopEffects_ptr = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_37d5::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_61fb::deallocate(a, *__split_buffer_f7d2::front(&raw mut (*this).__map_), 64);
            __split_buffer_f7d2::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_37d5::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (64isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 64;
            }
            _ => {}
        }
    }
}

impl deque_bcc4 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_HandlerTableEntry = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_5110::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_dd0b::deallocate(a, *__split_buffer_52f6::front(&raw mut (*this).__map_), 64);
            __split_buffer_52f6::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_5110::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (64isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 64;
            }
            _ => {}
        }
    }
}

impl __Cr_deque_State_8b705 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut __Cr_allocator_State_e6ba3 = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_b04e::size(&raw const (*this).__map_.base) > 2 {
            __Cr_allocator_traits_allocator_State_59a1e::deallocate(
                a,
                *__split_buffer_State_ptr_be46::front(&raw mut (*this).__map_),
                64,
            );
            __split_buffer_State_ptr_be46::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_b04e::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (64isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 64;
            }
            _ => {}
        }
    }
}

impl deque_CachedScript {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut allocator_CachedScript = Self::__alloc(this);
        let mut i = Self::begin(this);
        let e = Self::end(this);
        while !op_eq___deque_iterator_CachedScript_11ce_ref(i, e) {
            allocator_traits_allocator_CachedScript::destroy_CachedScript_0(*a, i.op_deref());
            __deque_iterator_CachedScript_11ce::op_inc(&raw mut i);
        }
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_a1e6::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_allocator_CachedScript::deallocate(
                a,
                *__split_buffer_CachedScript_ptr_eda2::front(&raw mut (*this).__map_),
                5,
            );
            __split_buffer_CachedScript_ptr_eda2::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_a1e6::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (5isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 5;
            }
            _ => {}
        }
    }
}

#[inline]
pub unsafe fn swap_b460(__x: *mut deque_unique_ptr_IdleTask, __y: *mut deque_unique_ptr_IdleTask) {
    deque_unique_ptr_IdleTask::swap(__x, __y);
}

#[inline]
pub unsafe fn swap_cda5(__x: *mut deque_unique_ptr_DelayedEventBase, __y: *mut deque_unique_ptr_DelayedEventBase) {
    deque_unique_ptr_DelayedEventBase::swap(__x, __y);
}

#[inline]
pub unsafe fn erase_if_4146(
    __c: *mut deque_TurbofanCompilationJob_ptr,
    __pred: OptimizingCompileInputQueue_FlushJobsForIsolate_Lambda,
) -> usize {
    let old_size = deque_TurbofanCompilationJob_ptr::size(__c);
    deque_TurbofanCompilationJob_ptr::erase(
        __c,
        __deque_iterator_3904::new_6dc3(remove_if_c66d(
            deque_TurbofanCompilationJob_ptr::begin(__c),
            deque_TurbofanCompilationJob_ptr::end(__c),
            __pred,
        )),
        __deque_iterator_3904::new_6dc3(deque_TurbofanCompilationJob_ptr::end(__c)),
    );
    old_size.wrapping_sub(deque_TurbofanCompilationJob_ptr::size(__c))
}
