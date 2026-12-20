//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/move_backward.h

use crate::include::v8_isolate::Isolate_UseCounterFeature;
use crate::include::v8_profiler::AllocationProfile_Node;
use crate::lib::__algorithm::for_each_segment::{__for_each_segment_backward_1b66, __for_each_segment_backward_f52c};
use crate::lib::__algorithm::in_out_result::__in_out_result_string_ptr_string_ptr;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__algorithm::move_backward::__move_backward_impl__ClassicAlgPolicy;
use crate::lib::__utility::pair::pair_usize_usize;
use crate::lib::regex::__state_i8;
use crate::lib::string::string;
use crate::lib::variant::variant_HistogramUpdate_4b84;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::vector::Vector_const_u8;
use crate::src::builtins::builtins_console::Formatter_State;
use crate::src::codegen::compiler::TurbofanCompilationJob;
use crate::src::codegen::safepoint_table::SafepointTableBuilder_CompressedEntry;
use crate::src::compiler::backend::code_generator_impl::DeoptimizationExit;
use crate::src::compiler::backend::instruction::{Instruction, RpoNumber};
use crate::src::compiler::backend::instruction_scheduler::InstructionScheduler_ScheduleGraphNode;
use crate::src::compiler::backend::instruction_selector_impl::CaseInfo;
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
use crate::src::compiler::turboshaft::operations::SwitchOp_Case;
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
use crate::src::copies::lib::__algorithm::copy_move_common::{
    __Cr___copy_backward_trivial_impl_NodeState_ptr_NodeState_ptr_NodeState_ptr_ptr_NodeState_ptr_ptr_NodeState_p_1bf77,
    __Cr___copy_backward_trivial_impl_NodeState_ptr_NodeState_ptr_NodeState_ptr_ptr_NodeState_ptr_ptr_NodeState_p_8c072,
    __Cr___copy_backward_trivial_impl_NodeState_ptr_NodeState_ptr_NodeState_ptr_ptr_NodeState_ptr_ptr_NodeState_p_a5be6,
    __Cr___copy_backward_trivial_impl_Node_ptr_Node_ptr_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_68_01626,
    __Cr___copy_backward_trivial_impl_State_ptr_State_ptr_State_ptr_ptr_State_ptr_ptr_State_ptr_ptr_68_404c9,
    __Cr___copy_backward_trivial_impl_State_ptr_State_ptr_State_ptr_ptr_State_ptr_ptr_State_ptr_ptr_68_6cb80,
    __copy_backward_trivial_impl_0c24, __copy_backward_trivial_impl_0de2, __copy_backward_trivial_impl_0ff9,
    __copy_backward_trivial_impl_111d, __copy_backward_trivial_impl_1d80, __copy_backward_trivial_impl_2376,
    __copy_backward_trivial_impl_2dc8, __copy_backward_trivial_impl_33a5, __copy_backward_trivial_impl_3509,
    __copy_backward_trivial_impl_3546, __copy_backward_trivial_impl_3808, __copy_backward_trivial_impl_39b7,
    __copy_backward_trivial_impl_3ca9, __copy_backward_trivial_impl_3dea, __copy_backward_trivial_impl_3e55,
    __copy_backward_trivial_impl_4055, __copy_backward_trivial_impl_47be, __copy_backward_trivial_impl_4af7,
    __copy_backward_trivial_impl_4b38, __copy_backward_trivial_impl_5f3c, __copy_backward_trivial_impl_5f48,
    __copy_backward_trivial_impl_6775, __copy_backward_trivial_impl_7c62, __copy_backward_trivial_impl_7e4f,
    __copy_backward_trivial_impl_7f45, __copy_backward_trivial_impl_82ac, __copy_backward_trivial_impl_87db,
    __copy_backward_trivial_impl_8d5a, __copy_backward_trivial_impl_99a0, __copy_backward_trivial_impl_9c6b,
    __copy_backward_trivial_impl_9f50, __copy_backward_trivial_impl_AddressRegion_AddressRegion,
    __copy_backward_trivial_impl_BasePage_ptr_BasePage_ptr, __copy_backward_trivial_impl_CachedScript_ptr_d1f8,
    __copy_backward_trivial_impl_CaseInfo_CaseInfo, __copy_backward_trivial_impl_Case_Case,
    __copy_backward_trivial_impl_HeapEntry_ptr_HeapEntry_ptr,
    __copy_backward_trivial_impl_Instruction_ptr_Instruction_ptr, __copy_backward_trivial_impl_Interval_Interval,
    __copy_backward_trivial_impl_Node_ptr_ptr_Node_ptr_ptr, __copy_backward_trivial_impl_OpIndex_OpIndex,
    __copy_backward_trivial_impl_OpIndex_ptr_OpIndex_ptr, __copy_backward_trivial_impl_RpoNumber_ptr_RpoNumber_ptr,
    __copy_backward_trivial_impl_SampleInfo_ptr_SampleInfo_ptr, __copy_backward_trivial_impl_SnapshotData_ptr_096e,
    __copy_backward_trivial_impl_SnapshotData_ptr_1404, __copy_backward_trivial_impl_SnapshotData_ptr_14ef,
    __copy_backward_trivial_impl_SnapshotData_ptr_2f9f, __copy_backward_trivial_impl_SnapshotData_ptr_57e4,
    __copy_backward_trivial_impl_SnapshotData_ptr_90f6, __copy_backward_trivial_impl_SnapshotData_ptr_9954,
    __copy_backward_trivial_impl_SnapshotData_ptr_c3f4, __copy_backward_trivial_impl_SnapshotData_ptr_d292,
    __copy_backward_trivial_impl_SnapshotData_ptr_d315, __copy_backward_trivial_impl_SnapshotData_ptr_e4b7,
    __copy_backward_trivial_impl_Tree_ptr_Tree_ptr, __copy_backward_trivial_impl_ValueNode_ptr_ValueNode_ptr,
    __copy_backward_trivial_impl_ValueType_ValueType, __copy_backward_trivial_impl_Vector_const_u8_Vector_const_u8,
    __copy_backward_trivial_impl_WasmCode_ptr_WasmCode_ptr, __copy_backward_trivial_impl_WasmExport_WasmExport,
    __copy_backward_trivial_impl___state_i8_ptr___state_i8_ptr, __copy_backward_trivial_impl_a3e9,
    __copy_backward_trivial_impl_b190, __copy_backward_trivial_impl_b346, __copy_backward_trivial_impl_bc12,
    __copy_backward_trivial_impl_bc1e, __copy_backward_trivial_impl_d4bc, __copy_backward_trivial_impl_e63d,
    __copy_backward_trivial_impl_e810, __copy_backward_trivial_impl_ed4f, __copy_backward_trivial_impl_eebd,
    __copy_backward_trivial_impl_f19e, __copy_backward_trivial_impl_f32_f32, __copy_backward_trivial_impl_f5cc,
    __copy_backward_trivial_impl_f64_f64, __copy_backward_trivial_impl_f96d, __copy_backward_trivial_impl_i32_i32,
    __copy_backward_trivial_impl_i32_ptr_i32_ptr, __copy_backward_trivial_impl_u16_u16,
    __copy_backward_trivial_impl_u32_u32, __copy_backward_trivial_impl_u8_u8,
    __copy_backward_trivial_impl_usize_ptr_usize_ptr, __copy_backward_trivial_impl_usize_usize,
    __copy_move_unwrap_iters_016e, __copy_move_unwrap_iters_035c, __copy_move_unwrap_iters_04be,
    __copy_move_unwrap_iters_091e, __copy_move_unwrap_iters_0d6b, __copy_move_unwrap_iters_0df3,
    __copy_move_unwrap_iters_0fa3, __copy_move_unwrap_iters_0fe4, __copy_move_unwrap_iters_11ec,
    __copy_move_unwrap_iters_1381, __copy_move_unwrap_iters_13ef, __copy_move_unwrap_iters_15e7,
    __copy_move_unwrap_iters_15f1, __copy_move_unwrap_iters_1820, __copy_move_unwrap_iters_19e9,
    __copy_move_unwrap_iters_1d21, __copy_move_unwrap_iters_1e9b, __copy_move_unwrap_iters_20a3,
    __copy_move_unwrap_iters_22e9, __copy_move_unwrap_iters_2766, __copy_move_unwrap_iters_293e,
    __copy_move_unwrap_iters_2b17, __copy_move_unwrap_iters_2ca2, __copy_move_unwrap_iters_2d22,
    __copy_move_unwrap_iters_2ef0, __copy_move_unwrap_iters_35d1, __copy_move_unwrap_iters_37a2,
    __copy_move_unwrap_iters_3969, __copy_move_unwrap_iters_3f51, __copy_move_unwrap_iters_3f78,
    __copy_move_unwrap_iters_41f4, __copy_move_unwrap_iters_4216, __copy_move_unwrap_iters_4249,
    __copy_move_unwrap_iters_430e, __copy_move_unwrap_iters_49d5, __copy_move_unwrap_iters_4c68,
    __copy_move_unwrap_iters_4dd8, __copy_move_unwrap_iters_56ba, __copy_move_unwrap_iters_56fb,
    __copy_move_unwrap_iters_59e0, __copy_move_unwrap_iters_5a02, __copy_move_unwrap_iters_6131,
    __copy_move_unwrap_iters_64bb, __copy_move_unwrap_iters_65f7, __copy_move_unwrap_iters_69a7,
    __copy_move_unwrap_iters_6af2, __copy_move_unwrap_iters_6ce6, __copy_move_unwrap_iters_70ab,
    __copy_move_unwrap_iters_7103, __copy_move_unwrap_iters_742c, __copy_move_unwrap_iters_7500,
    __copy_move_unwrap_iters_75dd, __copy_move_unwrap_iters_7629, __copy_move_unwrap_iters_7791,
    __copy_move_unwrap_iters_788c, __copy_move_unwrap_iters_79bf, __copy_move_unwrap_iters_7b2b,
    __copy_move_unwrap_iters_7c22, __copy_move_unwrap_iters_7e4a, __copy_move_unwrap_iters_8206,
    __copy_move_unwrap_iters_85ae, __copy_move_unwrap_iters_8619, __copy_move_unwrap_iters_86fc,
    __copy_move_unwrap_iters_8757, __copy_move_unwrap_iters_8cab, __copy_move_unwrap_iters_8d50,
    __copy_move_unwrap_iters_9438, __copy_move_unwrap_iters_968b, __copy_move_unwrap_iters_9692,
    __copy_move_unwrap_iters_997f, __copy_move_unwrap_iters_9d02, __copy_move_unwrap_iters_9e29,
    __copy_move_unwrap_iters_a0fc, __copy_move_unwrap_iters_a62a, __copy_move_unwrap_iters_a814,
    __copy_move_unwrap_iters_b38f, __copy_move_unwrap_iters_b4da, __copy_move_unwrap_iters_b4f4,
    __copy_move_unwrap_iters_b6f9, __copy_move_unwrap_iters_bd26, __copy_move_unwrap_iters_beb7,
    __copy_move_unwrap_iters_c180, __copy_move_unwrap_iters_c3cf, __copy_move_unwrap_iters_c4c6,
    __copy_move_unwrap_iters_c7c4, __copy_move_unwrap_iters_cd70, __copy_move_unwrap_iters_cde4,
    __copy_move_unwrap_iters_d0f2, __copy_move_unwrap_iters_d335, __copy_move_unwrap_iters_d34a,
    __copy_move_unwrap_iters_d4ec, __copy_move_unwrap_iters_d770, __copy_move_unwrap_iters_d85e,
    __copy_move_unwrap_iters_d9cf, __copy_move_unwrap_iters_dde2, __copy_move_unwrap_iters_dfb4,
    __copy_move_unwrap_iters_e576, __copy_move_unwrap_iters_e9b3, __copy_move_unwrap_iters_ec99,
    __copy_move_unwrap_iters_eca1, __copy_move_unwrap_iters_f39f, __copy_move_unwrap_iters_f444,
    __copy_move_unwrap_iters_f9db, __copy_move_unwrap_iters_fdc9, __copy_move_unwrap_iters_ff65,
};
use crate::src::copies::lib::__algorithm::in_out_result::{
    __Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_feb68, __Cr___in_out_result_State_ptr_ptr_State_ptr_ptr_afd8b,
    __Cr___in_out_result_State_ptr_ptr_State_ptr_ptr_c8acd, __in_out_result_001b, __in_out_result_026b,
    __in_out_result_0344, __in_out_result_0387, __in_out_result_06da, __in_out_result_0c40, __in_out_result_0ea0,
    __in_out_result_16f0, __in_out_result_1bf5, __in_out_result_215e, __in_out_result_217f, __in_out_result_2319,
    __in_out_result_23f2, __in_out_result_25de, __in_out_result_2a09, __in_out_result_2e7b, __in_out_result_2e9b,
    __in_out_result_2efa, __in_out_result_3625, __in_out_result_391a, __in_out_result_3a21, __in_out_result_3ef7,
    __in_out_result_3ffb, __in_out_result_40ad, __in_out_result_4353, __in_out_result_4c46, __in_out_result_4ed0,
    __in_out_result_4fb4, __in_out_result_535d, __in_out_result_5596, __in_out_result_59cd, __in_out_result_6091,
    __in_out_result_644b, __in_out_result_67e9, __in_out_result_68b3, __in_out_result_6aa4, __in_out_result_6eed,
    __in_out_result_7040, __in_out_result_7934, __in_out_result_7d22, __in_out_result_7f9c, __in_out_result_80c2,
    __in_out_result_82af, __in_out_result_87c7, __in_out_result_8c2d, __in_out_result_8d5c, __in_out_result_8d70,
    __in_out_result_947e, __in_out_result_94b5, __in_out_result_9723, __in_out_result_982e, __in_out_result_99ce,
    __in_out_result_9b12, __in_out_result_BasePage_ptr_ptr_b9d9, __in_out_result_CaseInfo_ptr_CaseInfo_ptr,
    __in_out_result_Case_ptr_Case_ptr, __in_out_result_Interval_ptr_Interval_ptr,
    __in_out_result_Node_ptr_ptr_ptr_9dcd, __in_out_result_OpIndex_ptr_OpIndex_ptr,
    __in_out_result_OpIndex_ptr_ptr_OpIndex_ptr_ptr, __in_out_result_PooledPage_ptr_PooledPage_ptr,
    __in_out_result_Tree_ptr_ptr_Tree_ptr_ptr, __in_out_result_ValueType_ptr_ValueType_ptr,
    __in_out_result_WasmCode_ptr_ptr_36d3, __in_out_result_WasmExport_ptr_WasmExport_ptr, __in_out_result_a148,
    __in_out_result_a235, __in_out_result_a4b9, __in_out_result_a75f, __in_out_result_aa10, __in_out_result_ab66,
    __in_out_result_b64d, __in_out_result_b88b, __in_out_result_c155, __in_out_result_c35e, __in_out_result_c4be,
    __in_out_result_cb83, __in_out_result_d0bc, __in_out_result_d65c, __in_out_result_d72d, __in_out_result_d763,
    __in_out_result_d8d4, __in_out_result_deec, __in_out_result_e4d9, __in_out_result_e60d, __in_out_result_e962,
    __in_out_result_e9af, __in_out_result_eae9, __in_out_result_ef91, __in_out_result_f32_ptr_f32_ptr,
    __in_out_result_f59a, __in_out_result_f5a7, __in_out_result_f64_ptr_f64_ptr, __in_out_result_f82d,
    __in_out_result_f9b0, __in_out_result_fc06, __in_out_result_i32_ptr_i32_ptr,
    __in_out_result_i32_ptr_ptr_i32_ptr_ptr, __in_out_result_u16_ptr_u16_ptr, __in_out_result_u32_ptr_u32_ptr,
    __in_out_result_u8_ptr_u8_ptr, __in_out_result_usize_ptr_ptr_usize_ptr_ptr, __in_out_result_usize_ptr_usize_ptr,
};
use crate::src::copies::lib::__iterator::wrap_iter::{__wrap_iter_CaseInfo_ptr, __wrap_iter_WasmExport_ptr};
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_Task_abff1, unique_ptr_DelayedEventBase, unique_ptr_IdleTask, unique_ptr_Inspectable,
    unique_ptr_TurbofanCompilationJob, unique_ptr_V8ConsoleMessage,
};
use crate::src::copies::lib::__utility::pair::{
    __Cr_pair_fn_void_ptr_77475, pair_Nestability_unique_ptr_Task, pair_Tagged_String__i32,
    pair_const_PendingAssessment_ptr_i32, pair_i32_V8StackTraceId, pair_span_const_u8_f2cd,
    pair_span_const_u8_span_const_u8,
};
use crate::src::copies::lib::__vector::vector::vector_DeserializationUnit;
use crate::src::copies::lib::deque::{
    __deque_iterator_31f5, __deque_iterator_fe89, __segmented_iterator_traits_2ba1, __segmented_iterator_traits_8568,
};
use crate::src::handles::handles::{Handle_InState_SourceTextModule_5_6, Handle_TrustedObject};
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::memory_pool::{MemoryPool_PooledVirtualMemory, PooledPage};
use crate::src::inspector::v8_debugger_agent_impl::V8DebuggerAgentImpl_CachedScript;
use crate::src::interpreter::bytecode_register_optimizer::BytecodeRegisterOptimizer_RegisterInfo;
use crate::src::maglev::maglev_graph_builder::MaglevGraphBuilder_HandlerTableEntry;
use crate::src::maglev::maglev_interpreter_frame_state::LoopEffects;
use crate::src::maglev::maglev_ir::ValueNode;
use crate::src::objects::deoptimization_data::DeoptimizationLiteral;
use crate::src::objects::tagged::Tagged_HeapObject;
use crate::src::profiler::heap_snapshot_generator::{HeapEntry, HeapGraphEdge};
use crate::src::profiler::profile_generator::CpuProfile_SampleInfo;
use crate::src::regexp::regexp_ast::{Interval, Tree};
use crate::src::wasm::function_compiler::WasmCompilationUnit;
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_code_manager::{UnpublishedWasmCode, WasmCode};
use crate::src::wasm::wasm_debug::DebugInfoImpl_CachedDebuggingCode;
use crate::src::wasm::wasm_module::WasmExport;
use crate::src::wasm::wasm_serialization::DeserializationUnit;
use crate::third_party::inspector_protocol::crdtp::json::State;

impl __move_backward_impl__ClassicAlgPolicy {
    #[inline]
    pub unsafe fn call_d43f(
        self,
        __first: *mut pair_span_const_u8_span_const_u8,
        __last: *mut pair_span_const_u8_span_const_u8,
        mut __result: *mut pair_span_const_u8_span_const_u8,
    ) -> __in_out_result_87c7 {
        let mut last_iter = _IterOps__ClassicAlgPolicy::next_4e0a(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a_1 = _IterOps__ClassicAlgPolicy::__iter_move_c0ff(last_iter);
            __result = __result.sub(1);
            pair_span_const_u8_span_const_u8::__Cr_op_assign_pair_span_const_u8_span_const_u8_ref_2d97d(__result, a_1);
        }
        __in_out_result_87c7 { __in_: original_last_iter, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_48ba(
        self,
        __first: *mut pair_span_const_u8_f2cd,
        __last: *mut pair_span_const_u8_f2cd,
        mut __result: *mut pair_span_const_u8_f2cd,
    ) -> __in_out_result_0387 {
        let mut last_iter = _IterOps__ClassicAlgPolicy::next_07ab(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a_1 = _IterOps__ClassicAlgPolicy::__iter_move_1627(last_iter);
            __result = __result.sub(1);
            pair_span_const_u8_f2cd::op_assign(__result, a_1);
        }
        __in_out_result_0387 { __in_: original_last_iter, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_8660(
        self,
        __first: *mut pair_Nestability_unique_ptr_Task,
        __last: *mut pair_Nestability_unique_ptr_Task,
        mut __result: *mut pair_Nestability_unique_ptr_Task,
    ) -> __in_out_result_6aa4 {
        let mut last_iter = _IterOps__ClassicAlgPolicy::next_4f7e(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a_1 = _IterOps__ClassicAlgPolicy::__iter_move_116c(last_iter);
            __result = __result.sub(1);
            pair_Nestability_unique_ptr_Task::op_assign(__result, a_1);
        }
        __in_out_result_6aa4 { __in_: original_last_iter, __out_: __result }
    }

    #[inline]
    pub unsafe fn __Cr_call_string_ptr_string_ptr_string_ptr_string_ptr_string_ptr_string_ptr_const_45_e8550(
        self,
        __first: *mut string,
        __last: *mut string,
        mut __result: *mut string,
    ) -> __in_out_result_string_ptr_string_ptr {
        let mut last_iter =
            _IterOps__ClassicAlgPolicy::__Cr_next_string_ptr_string_ptr_string_ptr_143_ee44e(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a_1 = _IterOps__ClassicAlgPolicy::__Cr___iter_move_string_ptr_ref_0_string_ptr_ref_117_57e0b(last_iter);
            __result = __result.sub(1);
            string::__Cr_op_assign_string_ref_7549b(__result, a_1);
        }
        __in_out_result_string_ptr_string_ptr { __in_: original_last_iter, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_1e63(
        self,
        __first: *mut __Cr_unique_ptr_Task_abff1,
        __last: *mut __Cr_unique_ptr_Task_abff1,
        mut __result: *mut __Cr_unique_ptr_Task_abff1,
    ) -> __in_out_result_d72d {
        let mut last_iter = _IterOps__ClassicAlgPolicy::next_unique_ptr_Task_ptr(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a_1 = _IterOps__ClassicAlgPolicy::__iter_move_unique_ptr_Task_ptr_ref_0(last_iter);
            __result = __result.sub(1);
            __Cr_unique_ptr_Task_abff1::op_assign(__result, a_1);
        }
        __in_out_result_d72d { __in_: original_last_iter, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_219b(
        self,
        __first: *mut unique_ptr_Inspectable,
        __last: *mut unique_ptr_Inspectable,
        mut __result: *mut unique_ptr_Inspectable,
    ) -> __in_out_result_25de {
        let mut last_iter = _IterOps__ClassicAlgPolicy::next_unique_ptr_Inspectable_ptr(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a_1 = _IterOps__ClassicAlgPolicy::__iter_move_unique_ptr_Inspectable_ptr_ref_0(last_iter);
            __result = __result.sub(1);
            unique_ptr_Inspectable::op_assign(__result, a_1);
        }
        __in_out_result_25de { __in_: original_last_iter, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_1e8f(
        self,
        __first: *mut MemoryPool_PooledVirtualMemory,
        __last: *mut MemoryPool_PooledVirtualMemory,
        mut __result: *mut MemoryPool_PooledVirtualMemory,
    ) -> __in_out_result_7040 {
        let mut last_iter = _IterOps__ClassicAlgPolicy::next_PooledVirtualMemory_ptr(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a_1 = _IterOps__ClassicAlgPolicy::__iter_move_PooledVirtualMemory_ptr_ref_0(last_iter);
            __result = __result.sub(1);
            MemoryPool_PooledVirtualMemory::op_assign(__result, a_1);
        }
        __in_out_result_7040 { __in_: original_last_iter, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_PooledPage_ptr_e9cf(
        self,
        __first: *mut PooledPage,
        __last: *mut PooledPage,
        mut __result: *mut PooledPage,
    ) -> __in_out_result_PooledPage_ptr_PooledPage_ptr {
        let mut last_iter = _IterOps__ClassicAlgPolicy::next_PooledPage_ptr(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a_1 = _IterOps__ClassicAlgPolicy::__iter_move_PooledPage_ptr_ref_0(last_iter);
            __result = __result.sub(1);
            PooledPage::op_assign(__result, a_1);
        }
        __in_out_result_PooledPage_ptr_PooledPage_ptr { __in_: original_last_iter, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_5db4(
        self,
        __first: *mut DebugInfoImpl_CachedDebuggingCode,
        __last: *mut DebugInfoImpl_CachedDebuggingCode,
        mut __result: *mut DebugInfoImpl_CachedDebuggingCode,
    ) -> __in_out_result_d763 {
        let mut last_iter = _IterOps__ClassicAlgPolicy::next_CachedDebuggingCode_ptr(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a_1 = _IterOps__ClassicAlgPolicy::__iter_move_CachedDebuggingCode_ptr_ref_0(last_iter);
            __result = __result.sub(1);
            DebugInfoImpl_CachedDebuggingCode::op_assign(__result, a_1);
        }
        __in_out_result_d763 { __in_: original_last_iter, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_5835(
        self,
        __first: *mut DeserializationUnit,
        __last: *mut DeserializationUnit,
        mut __result: *mut DeserializationUnit,
    ) -> __in_out_result_aa10 {
        let mut last_iter = _IterOps__ClassicAlgPolicy::next_DeserializationUnit_ptr(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a_1 = _IterOps__ClassicAlgPolicy::__iter_move_DeserializationUnit_ptr_ref_0(last_iter);
            __result = __result.sub(1);
            DeserializationUnit::op_assign(__result, a_1);
        }
        __in_out_result_aa10 { __in_: original_last_iter, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_1191(
        self,
        __first: *mut UnpublishedWasmCode,
        __last: *mut UnpublishedWasmCode,
        mut __result: *mut UnpublishedWasmCode,
    ) -> __in_out_result_59cd {
        let mut last_iter = _IterOps__ClassicAlgPolicy::next_UnpublishedWasmCode_ptr(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a_1 = _IterOps__ClassicAlgPolicy::__iter_move_UnpublishedWasmCode_ptr_ref_0(last_iter);
            __result = __result.sub(1);
            UnpublishedWasmCode::op_assign(__result, a_1);
        }
        __in_out_result_59cd { __in_: original_last_iter, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_0616(
        self,
        __first: __deque_iterator_fe89,
        __last: __deque_iterator_fe89,
        mut __result: __deque_iterator_fe89,
    ) -> __in_out_result_cb83 {
        __for_each_segment_backward_1b66(
            __first,
            __last,
            __move_backward_impl__ClassicAlgPolicy_call_0616_Lambda { __result: &raw mut __result },
        );
        __in_out_result_cb83 { __in_: __last, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_680b(
        self,
        __first: __deque_iterator_31f5,
        __last: __deque_iterator_31f5,
        mut __result: __deque_iterator_31f5,
    ) -> __in_out_result_7f9c {
        __for_each_segment_backward_f52c(
            __first,
            __last,
            __move_backward_impl__ClassicAlgPolicy_call_680b_Lambda { __result: &raw mut __result },
        );
        __in_out_result_7f9c { __in_: __last, __out_: __result }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_backward_impl__ClassicAlgPolicy_call_680b_Lambda {
    pub __result: *mut __deque_iterator_31f5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_backward_impl__ClassicAlgPolicy_call_0616_Lambda {
    pub __result: *mut __deque_iterator_fe89,
}

impl __move_backward_impl__ClassicAlgPolicy_call_0616_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lfirst: *mut pair_Nestability_unique_ptr_Task,
        __llast: *mut pair_Nestability_unique_ptr_Task,
    ) {
        *(*this).__result = __move_backward_8831(__lfirst, __llast, *(*this).__result).__out_;
    }
}

impl __move_backward_impl__ClassicAlgPolicy_call_680b_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lfirst: *mut *mut TurbofanCompilationJob,
        __llast: *mut *mut TurbofanCompilationJob,
    ) {
        *(*this).__result = __move_backward_6d34(__lfirst, __llast, *(*this).__result).__out_;
    }
}

impl __move_backward_impl__ClassicAlgPolicy {
    #[inline]
    pub unsafe fn call_93d6(
        self,
        __first: *mut pair_Nestability_unique_ptr_Task,
        mut __last: *mut pair_Nestability_unique_ptr_Task,
        __result: __deque_iterator_fe89,
    ) -> __in_out_result_8d70 {
        // When the range contains no elements, __result might not be a valid iterator
        if __first == __last {
            return __in_out_result_8d70 { __in_: __first, __out_: __result };
        }
        let orig_last = __last;
        let mut local_last = __segmented_iterator_traits_8568::__local(__result);
        let mut segment_iterator = __segmented_iterator_traits_8568::__segment(__result);
        loop {
            let local_first = __segmented_iterator_traits_8568::__begin(segment_iterator);
            let size: isize = rt::ptr_diff(local_last, local_first).min(rt::ptr_diff(__last, __first));
            let iter = __move_backward_73bb(__last.offset(size.wrapping_neg()), __last, local_last).__out_;
            __last = __last.offset(size.wrapping_neg());
            if __first == __last {
                return __in_out_result_8d70 {
                    __in_: orig_last,
                    __out_: __segmented_iterator_traits_8568::__compose(segment_iterator, iter),
                };
            }
            segment_iterator = segment_iterator.sub(1);
            local_last = __segmented_iterator_traits_8568::__end(segment_iterator);
        }
    }

    #[inline]
    pub unsafe fn call_4107(
        self,
        __first: *mut *mut TurbofanCompilationJob,
        mut __last: *mut *mut TurbofanCompilationJob,
        __result: __deque_iterator_31f5,
    ) -> __in_out_result_8c2d {
        // When the range contains no elements, __result might not be a valid iterator
        if __first == __last {
            return __in_out_result_8c2d { __in_: __first, __out_: __result };
        }
        let orig_last = __last;
        let mut local_last = __segmented_iterator_traits_2ba1::__local(__result);
        let mut segment_iterator = __segmented_iterator_traits_2ba1::__segment(__result);
        loop {
            let local_first = __segmented_iterator_traits_2ba1::__begin(segment_iterator);
            let size: isize = rt::ptr_diff(local_last, local_first).min(rt::ptr_diff(__last, __first));
            let iter = __move_backward_02f5(__last.offset(size.wrapping_neg()), __last, local_last).__out_;
            __last = __last.offset(size.wrapping_neg());
            if __first == __last {
                return __in_out_result_8c2d {
                    __in_: orig_last,
                    __out_: __segmented_iterator_traits_2ba1::__compose(segment_iterator, iter),
                };
            }
            segment_iterator = segment_iterator.sub(1);
            local_last = __segmented_iterator_traits_2ba1::__end(segment_iterator);
        }
    }

    // At this point, the iterators have been unwrapped so any `contiguous_iterator` has been unwrapped to a pointer.
    #[inline]
    pub unsafe fn __Cr_call_State_ptr_State_ptr_0_State_ptr_ptr_State_ptr_ptr_State_ptr_ptr_const_4c0c4(
        self,
        __first: *mut *mut Formatter_State,
        __last: *mut *mut Formatter_State,
        __result: *mut *mut Formatter_State,
    ) -> __Cr___in_out_result_State_ptr_ptr_State_ptr_ptr_c8acd {
        __Cr___copy_backward_trivial_impl_State_ptr_State_ptr_State_ptr_ptr_State_ptr_ptr_State_ptr_ptr_68_404c9(
            __first, __last, __result,
        )
    }

    #[inline]
    pub unsafe fn __Cr_call_u16_u16_0_u16_ptr_u16_ptr_u16_ptr_const_110_78222(
        self,
        __first: *mut u16,
        __last: *mut u16,
        __result: *mut u16,
    ) -> __in_out_result_u16_ptr_u16_ptr {
        __copy_backward_trivial_impl_u16_u16(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_BasePage_ptr_BasePage_ptr_0(
        self,
        __first: *mut *mut BasePage,
        __last: *mut *mut BasePage,
        __result: *mut *mut BasePage,
    ) -> __in_out_result_BasePage_ptr_ptr_b9d9 {
        __copy_backward_trivial_impl_BasePage_ptr_BasePage_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_f64_f64_0(
        self,
        __first: *mut f64,
        __last: *mut f64,
        __result: *mut f64,
    ) -> __in_out_result_f64_ptr_f64_ptr {
        __copy_backward_trivial_impl_f64_f64(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_f32_f32_0(
        self,
        __first: *mut f32,
        __last: *mut f32,
        __result: *mut f32,
    ) -> __in_out_result_f32_ptr_f32_ptr {
        __copy_backward_trivial_impl_f32_f32(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_i32_ptr_i32_ptr_0(
        self,
        __first: *mut *mut i32,
        __last: *mut *mut i32,
        __result: *mut *mut i32,
    ) -> __in_out_result_i32_ptr_ptr_i32_ptr_ptr {
        __copy_backward_trivial_impl_i32_ptr_i32_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_i32_i32_0(
        self,
        __first: *mut i32,
        __last: *mut i32,
        __result: *mut i32,
    ) -> __in_out_result_i32_ptr_i32_ptr {
        __copy_backward_trivial_impl_i32_i32(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call___state_i8_ptr___state_i8_ptr_0(
        self,
        __first: *mut *mut __state_i8,
        __last: *mut *mut __state_i8,
        __result: *mut *mut __state_i8,
    ) -> __in_out_result_c4be {
        __copy_backward_trivial_impl___state_i8_ptr___state_i8_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_e3f7(
        self,
        __first: *mut *mut pair_const_PendingAssessment_ptr_i32,
        __last: *mut *mut pair_const_PendingAssessment_ptr_i32,
        __result: *mut *mut pair_const_PendingAssessment_ptr_i32,
    ) -> __in_out_result_16f0 {
        __copy_backward_trivial_impl_7e4f(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_9d5a(
        self,
        __first: *mut *mut pair_i32_V8StackTraceId,
        __last: *mut *mut pair_i32_V8StackTraceId,
        __result: *mut *mut pair_i32_V8StackTraceId,
    ) -> __in_out_result_d8d4 {
        __copy_backward_trivial_impl_4af7(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_31f5(
        self,
        __first: *mut *mut pair_usize_usize,
        __last: *mut *mut pair_usize_usize,
        __result: *mut *mut pair_usize_usize,
    ) -> __in_out_result_947e {
        __copy_backward_trivial_impl_0de2(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_459f(
        self,
        __first: *mut *mut pair_Tagged_String__i32,
        __last: *mut *mut pair_Tagged_String__i32,
        __result: *mut *mut pair_Tagged_String__i32,
    ) -> __in_out_result_e60d {
        __copy_backward_trivial_impl_b346(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_2717(
        self,
        __first: *mut *mut pair_Nestability_unique_ptr_Task,
        __last: *mut *mut pair_Nestability_unique_ptr_Task,
        __result: *mut *mut pair_Nestability_unique_ptr_Task,
    ) -> __in_out_result_80c2 {
        __copy_backward_trivial_impl_6775(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_ea3d(
        self,
        __first: *mut *mut __Cr_pair_fn_void_ptr_77475,
        __last: *mut *mut __Cr_pair_fn_void_ptr_77475,
        __result: *mut *mut __Cr_pair_fn_void_ptr_77475,
    ) -> __in_out_result_82af {
        __copy_backward_trivial_impl_a3e9(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_df4d(
        self,
        __first: *mut *mut unique_ptr_IdleTask,
        __last: *mut *mut unique_ptr_IdleTask,
        __result: *mut *mut unique_ptr_IdleTask,
    ) -> __in_out_result_99ce {
        __copy_backward_trivial_impl_111d(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_353d(
        self,
        __first: *mut *mut __Cr_unique_ptr_Task_abff1,
        __last: *mut *mut __Cr_unique_ptr_Task_abff1,
        __result: *mut *mut __Cr_unique_ptr_Task_abff1,
    ) -> __in_out_result_001b {
        __copy_backward_trivial_impl_4055(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_f8dd(
        self,
        __first: *mut *mut unique_ptr_TurbofanCompilationJob,
        __last: *mut *mut unique_ptr_TurbofanCompilationJob,
        __result: *mut *mut unique_ptr_TurbofanCompilationJob,
    ) -> __in_out_result_67e9 {
        __copy_backward_trivial_impl_33a5(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_f080(
        self,
        __first: *mut *mut unique_ptr_DelayedEventBase,
        __last: *mut *mut unique_ptr_DelayedEventBase,
        __result: *mut *mut unique_ptr_DelayedEventBase,
    ) -> __in_out_result_ef91 {
        __copy_backward_trivial_impl_3509(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_e256(
        self,
        __first: *mut *mut unique_ptr_V8ConsoleMessage,
        __last: *mut *mut unique_ptr_V8ConsoleMessage,
        __result: *mut *mut unique_ptr_V8ConsoleMessage,
    ) -> __in_out_result_06da {
        __copy_backward_trivial_impl_3e55(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_72bd(
        self,
        __first: *mut variant_HistogramUpdate_4b84,
        __last: *mut variant_HistogramUpdate_4b84,
        __result: *mut variant_HistogramUpdate_4b84,
    ) -> __in_out_result_644b {
        __copy_backward_trivial_impl_f19e(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_c7b5(
        self,
        __first: *mut *mut vector_DeserializationUnit,
        __last: *mut *mut vector_DeserializationUnit,
        __result: *mut *mut vector_DeserializationUnit,
    ) -> __in_out_result_f9b0 {
        __copy_backward_trivial_impl_9f50(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_u8_u8_0(
        self,
        __first: *mut u8,
        __last: *mut u8,
        __result: *mut u8,
    ) -> __in_out_result_u8_ptr_u8_ptr {
        __copy_backward_trivial_impl_u8_u8(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_u32_u32_0(
        self,
        __first: *mut u32,
        __last: *mut u32,
        __result: *mut u32,
    ) -> __in_out_result_u32_ptr_u32_ptr {
        __copy_backward_trivial_impl_u32_u32(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_usize_ptr_usize_ptr_0(
        self,
        __first: *mut *mut usize,
        __last: *mut *mut usize,
        __result: *mut *mut usize,
    ) -> __in_out_result_usize_ptr_ptr_usize_ptr_ptr {
        __copy_backward_trivial_impl_usize_ptr_usize_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_usize_usize_0(
        self,
        __first: *mut usize,
        __last: *mut usize,
        __result: *mut usize,
    ) -> __in_out_result_usize_ptr_usize_ptr {
        __copy_backward_trivial_impl_usize_usize(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn __Cr_call_Node_ptr_Node_ptr_0_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_const_11_7124d(
        self,
        __first: *mut *mut AllocationProfile_Node,
        __last: *mut *mut AllocationProfile_Node,
        __result: *mut *mut AllocationProfile_Node,
    ) -> __Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_feb68 {
        __Cr___copy_backward_trivial_impl_Node_ptr_Node_ptr_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_68_01626(
            __first, __last, __result,
        )
    }

    #[inline]
    pub unsafe fn call_4789(
        self,
        __first: *mut Isolate_UseCounterFeature,
        __last: *mut Isolate_UseCounterFeature,
        __result: *mut Isolate_UseCounterFeature,
    ) -> __in_out_result_0344 {
        __copy_backward_trivial_impl_1d80(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_AddressRegion_AddressRegion_0(
        self,
        __first: *mut AddressRegion,
        __last: *mut AddressRegion,
        __result: *mut AddressRegion,
    ) -> __in_out_result_0c40 {
        __copy_backward_trivial_impl_AddressRegion_AddressRegion(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_Vector_const_u8_b53c(
        self,
        __first: *mut Vector_const_u8,
        __last: *mut Vector_const_u8,
        __result: *mut Vector_const_u8,
    ) -> __in_out_result_2e7b {
        __copy_backward_trivial_impl_Vector_const_u8_Vector_const_u8(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_SampleInfo_ptr_SampleInfo_ptr_0(
        self,
        __first: *mut *mut CpuProfile_SampleInfo,
        __last: *mut *mut CpuProfile_SampleInfo,
        __result: *mut *mut CpuProfile_SampleInfo,
    ) -> __in_out_result_d0bc {
        __copy_backward_trivial_impl_SampleInfo_ptr_SampleInfo_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_f34f(
        self,
        __first: *mut *mut DeoptimizationLiteral,
        __last: *mut *mut DeoptimizationLiteral,
        __result: *mut *mut DeoptimizationLiteral,
    ) -> __in_out_result_40ad {
        __copy_backward_trivial_impl_3808(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_63ce(
        self,
        __first: *mut *mut Handle_InState_SourceTextModule_5_6,
        __last: *mut *mut Handle_InState_SourceTextModule_5_6,
        __result: *mut *mut Handle_InState_SourceTextModule_5_6,
    ) -> __in_out_result_fc06 {
        __copy_backward_trivial_impl_7f45(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_acfa(
        self,
        __first: *mut *mut Handle_TrustedObject,
        __last: *mut *mut Handle_TrustedObject,
        __result: *mut *mut Handle_TrustedObject,
    ) -> __in_out_result_b88b {
        __copy_backward_trivial_impl_f96d(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_HeapEntry_ptr_HeapEntry_ptr_0(
        self,
        __first: *mut *mut HeapEntry,
        __last: *mut *mut HeapEntry,
        __result: *mut *mut HeapEntry,
    ) -> __in_out_result_9b12 {
        __copy_backward_trivial_impl_HeapEntry_ptr_HeapEntry_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_62fd(
        self,
        __first: *mut *mut HeapGraphEdge,
        __last: *mut *mut HeapGraphEdge,
        __result: *mut *mut HeapGraphEdge,
    ) -> __in_out_result_e4d9 {
        __copy_backward_trivial_impl_ed4f(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_4716(
        self,
        __first: *mut *mut SafepointTableBuilder_CompressedEntry,
        __last: *mut *mut SafepointTableBuilder_CompressedEntry,
        __result: *mut *mut SafepointTableBuilder_CompressedEntry,
    ) -> __in_out_result_3a21 {
        __copy_backward_trivial_impl_2376(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_1e40(
        self,
        __first: *mut Tagged_HeapObject,
        __last: *mut Tagged_HeapObject,
        __result: *mut Tagged_HeapObject,
    ) -> __in_out_result_1bf5 {
        __copy_backward_trivial_impl_3dea(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_dfde(
        self,
        __first: *mut *mut *mut TurbofanCompilationJob,
        __last: *mut *mut *mut TurbofanCompilationJob,
        __result: *mut *mut *mut TurbofanCompilationJob,
    ) -> __in_out_result_982e {
        __copy_backward_trivial_impl_e63d(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_ba10(
        self,
        __first: *mut *mut TurbofanCompilationJob,
        __last: *mut *mut TurbofanCompilationJob,
        __result: *mut *mut TurbofanCompilationJob,
    ) -> __in_out_result_deec {
        __copy_backward_trivial_impl_b190(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_f427(
        self,
        __first: *mut *mut *mut BasicBlock,
        __last: *mut *mut *mut BasicBlock,
        __result: *mut *mut *mut BasicBlock,
    ) -> __in_out_result_217f {
        __copy_backward_trivial_impl_82ac(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_65f9(
        self,
        __first: *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
        __last: *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
        __result: *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
    ) -> __in_out_result_3ef7 {
        __copy_backward_trivial_impl_0ff9(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_a852(
        self,
        __first: *mut *mut BytecodeGraphBuilder_ExceptionHandler,
        __last: *mut *mut BytecodeGraphBuilder_ExceptionHandler,
        __result: *mut *mut BytecodeGraphBuilder_ExceptionHandler,
    ) -> __in_out_result_f82d {
        __copy_backward_trivial_impl_87db(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_7af6(
        self,
        __first: *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
        __last: *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
        __result: *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
    ) -> __in_out_result_a75f {
        __copy_backward_trivial_impl_39b7(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_CaseInfo_CaseInfo_0(
        self,
        __first: *mut CaseInfo,
        __last: *mut CaseInfo,
        __result: *mut CaseInfo,
    ) -> __in_out_result_CaseInfo_ptr_CaseInfo_ptr {
        __copy_backward_trivial_impl_CaseInfo_CaseInfo(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_3ec7(
        self,
        __first: *mut *mut ControlEquivalence_DFSStackEntry,
        __last: *mut *mut ControlEquivalence_DFSStackEntry,
        __result: *mut *mut ControlEquivalence_DFSStackEntry,
    ) -> __in_out_result_4ed0 {
        __copy_backward_trivial_impl_0c24(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_35da(
        self,
        __first: *mut *mut *mut DeoptimizationExit,
        __last: *mut *mut *mut DeoptimizationExit,
        __result: *mut *mut *mut DeoptimizationExit,
    ) -> __in_out_result_7934 {
        __copy_backward_trivial_impl_5f3c(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn __Cr_call_NodeState_ptr_NodeState_ptr_0_NodeState_ptr_ptr_NodeState_ptr_ptr_NodeState_p_3b1f5(
        self,
        __first: *mut *mut EffectGraphReducer_NodeState,
        __last: *mut *mut EffectGraphReducer_NodeState,
        __result: *mut *mut EffectGraphReducer_NodeState,
    ) -> __in_out_result_4c46 {
        __Cr___copy_backward_trivial_impl_NodeState_ptr_NodeState_ptr_NodeState_ptr_ptr_NodeState_ptr_ptr_NodeState_p_1bf77(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn __Cr_call_NodeState_ptr_NodeState_ptr_0_NodeState_ptr_ptr_NodeState_ptr_ptr_NodeState_p_118bd(
        self,
        __first: *mut *mut GraphReducer_NodeState,
        __last: *mut *mut GraphReducer_NodeState,
        __result: *mut *mut GraphReducer_NodeState,
    ) -> __in_out_result_ab66 {
        __Cr___copy_backward_trivial_impl_NodeState_ptr_NodeState_ptr_NodeState_ptr_ptr_NodeState_ptr_ptr_NodeState_p_8c072(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_Instruction_ptr_76ab(
        self,
        __first: *mut *mut Instruction,
        __last: *mut *mut Instruction,
        __result: *mut *mut Instruction,
    ) -> __in_out_result_eae9 {
        __copy_backward_trivial_impl_Instruction_ptr_Instruction_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_c66b(
        self,
        __first: *mut *mut InstructionScheduler_ScheduleGraphNode,
        __last: *mut *mut InstructionScheduler_ScheduleGraphNode,
        __result: *mut *mut InstructionScheduler_ScheduleGraphNode,
    ) -> __in_out_result_6091 {
        __copy_backward_trivial_impl_4b38(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_Node_ptr_ptr_Node_ptr_ptr_0(
        self,
        __first: *mut *mut *mut Node,
        __last: *mut *mut *mut Node,
        __result: *mut *mut *mut Node,
    ) -> __in_out_result_Node_ptr_ptr_ptr_9dcd {
        __copy_backward_trivial_impl_Node_ptr_ptr_Node_ptr_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn __Cr_call_NodeState_ptr_NodeState_ptr_0_NodeState_ptr_ptr_NodeState_ptr_ptr_NodeState_p_cc54d(
        self,
        __first: *mut *mut RepresentationSelector_NodeState,
        __last: *mut *mut RepresentationSelector_NodeState,
        __result: *mut *mut RepresentationSelector_NodeState,
    ) -> __in_out_result_4353 {
        __Cr___copy_backward_trivial_impl_NodeState_ptr_NodeState_ptr_NodeState_ptr_ptr_NodeState_ptr_ptr_NodeState_p_a5be6(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_RpoNumber_ptr_RpoNumber_ptr_0(
        self,
        __first: *mut *mut RpoNumber,
        __last: *mut *mut RpoNumber,
        __result: *mut *mut RpoNumber,
    ) -> __in_out_result_3625 {
        __copy_backward_trivial_impl_RpoNumber_ptr_RpoNumber_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_OpIndex_ptr_OpIndex_ptr_0(
        self,
        __first: *mut *mut OpIndex,
        __last: *mut *mut OpIndex,
        __result: *mut *mut OpIndex,
    ) -> __in_out_result_OpIndex_ptr_ptr_OpIndex_ptr_ptr {
        __copy_backward_trivial_impl_OpIndex_ptr_OpIndex_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_0(
        self,
        __first: *mut OpIndex,
        __last: *mut OpIndex,
        __result: *mut OpIndex,
    ) -> __in_out_result_OpIndex_ptr_OpIndex_ptr {
        __copy_backward_trivial_impl_OpIndex_OpIndex(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_SnapshotData_ptr_c36a(
        self,
        __first: *mut *mut SnapshotTable_bool_SnapshotData,
        __last: *mut *mut SnapshotTable_bool_SnapshotData,
        __result: *mut *mut SnapshotTable_bool_SnapshotData,
    ) -> __in_out_result_2e9b {
        __copy_backward_trivial_impl_SnapshotData_ptr_57e4(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_SnapshotData_ptr_398e(
        self,
        __first: *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
        __last: *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
        __result: *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
    ) -> __in_out_result_94b5 {
        __copy_backward_trivial_impl_SnapshotData_ptr_14ef(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_SnapshotData_ptr_6f60(
        self,
        __first: *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData,
        __last: *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData,
        __result: *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData,
    ) -> __in_out_result_c155 {
        __copy_backward_trivial_impl_SnapshotData_ptr_1404(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_SnapshotData_ptr_fc15(
        self,
        __first: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
        __last: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
        __result: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
    ) -> __in_out_result_e962 {
        __copy_backward_trivial_impl_SnapshotData_ptr_90f6(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_SnapshotData_ptr_04f4(
        self,
        __first: *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
        __last: *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
        __result: *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
    ) -> __in_out_result_68b3 {
        __copy_backward_trivial_impl_SnapshotData_ptr_9954(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_SnapshotData_ptr_28ff(
        self,
        __first: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
        __last: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
        __result: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
    ) -> __in_out_result_f59a {
        __copy_backward_trivial_impl_SnapshotData_ptr_096e(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_SnapshotData_ptr_5d6d(
        self,
        __first: *mut *mut SnapshotTable_8e6a_SnapshotData,
        __last: *mut *mut SnapshotTable_8e6a_SnapshotData,
        __result: *mut *mut SnapshotTable_8e6a_SnapshotData,
    ) -> __in_out_result_0ea0 {
        __copy_backward_trivial_impl_SnapshotData_ptr_d315(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_SnapshotData_ptr_cb4a(
        self,
        __first: *mut *mut SnapshotTable_Type_SnapshotData,
        __last: *mut *mut SnapshotTable_Type_SnapshotData,
        __result: *mut *mut SnapshotTable_Type_SnapshotData,
    ) -> __in_out_result_a235 {
        __copy_backward_trivial_impl_SnapshotData_ptr_c3f4(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_SnapshotData_ptr_fa0b(
        self,
        __first: *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData,
        __last: *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData,
        __result: *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData,
    ) -> __in_out_result_8d5c {
        __copy_backward_trivial_impl_SnapshotData_ptr_2f9f(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_SnapshotData_ptr_84f2(
        self,
        __first: *mut *mut FieldValuesTable_SnapshotData,
        __last: *mut *mut FieldValuesTable_SnapshotData,
        __result: *mut *mut FieldValuesTable_SnapshotData,
    ) -> __in_out_result_f5a7 {
        __copy_backward_trivial_impl_SnapshotData_ptr_d292(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_SnapshotData_ptr_5382(
        self,
        __first: *mut *mut SnapshotTable_ValueType_SnapshotData,
        __last: *mut *mut SnapshotTable_ValueType_SnapshotData,
        __result: *mut *mut SnapshotTable_ValueType_SnapshotData,
    ) -> __in_out_result_535d {
        __copy_backward_trivial_impl_SnapshotData_ptr_e4b7(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_8d5a(
        self,
        __first: *mut *mut SnapshotTableEntry_bool_NoKeyData,
        __last: *mut *mut SnapshotTableEntry_bool_NoKeyData,
        __result: *mut *mut SnapshotTableEntry_bool_NoKeyData,
    ) -> __in_out_result_b64d {
        __copy_backward_trivial_impl_9c6b(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_fb8b(
        self,
        __first: *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData,
        __last: *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData,
        __result: *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData,
    ) -> __in_out_result_2efa {
        __copy_backward_trivial_impl_3546(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_66c5(
        self,
        __first: *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData,
        __last: *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData,
        __result: *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData,
    ) -> __in_out_result_a4b9 {
        __copy_backward_trivial_impl_bc12(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_40ee(
        self,
        __first: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
        __last: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
        __result: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
    ) -> __in_out_result_026b {
        __copy_backward_trivial_impl_e810(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_4a57(
        self,
        __first: *mut *mut SnapshotTableEntry_OpIndex_VariableData,
        __last: *mut *mut SnapshotTableEntry_OpIndex_VariableData,
        __result: *mut *mut SnapshotTableEntry_OpIndex_VariableData,
    ) -> __in_out_result_3ffb {
        __copy_backward_trivial_impl_5f48(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_dd30(
        self,
        __first: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
        __last: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
        __result: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
    ) -> __in_out_result_2a09 {
        __copy_backward_trivial_impl_f5cc(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_7803(
        self,
        __first: *mut *mut SnapshotTableEntry_9c35,
        __last: *mut *mut SnapshotTableEntry_9c35,
        __result: *mut *mut SnapshotTableEntry_9c35,
    ) -> __in_out_result_a148 {
        __copy_backward_trivial_impl_7c62(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_12ab(
        self,
        __first: *mut *mut SnapshotTableEntry_Type_NoKeyData,
        __last: *mut *mut SnapshotTableEntry_Type_NoKeyData,
        __result: *mut *mut SnapshotTableEntry_Type_NoKeyData,
    ) -> __in_out_result_e9af {
        __copy_backward_trivial_impl_eebd(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_4a2a(
        self,
        __first: *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
        __last: *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
        __result: *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
    ) -> __in_out_result_6eed {
        __copy_backward_trivial_impl_99a0(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_76ea(
        self,
        __first: *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
        __last: *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
        __result: *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
    ) -> __in_out_result_7d22 {
        __copy_backward_trivial_impl_8d5a(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_877e(
        self,
        __first: *mut *mut SnapshotTableEntry_ValueType_NoKeyData,
        __last: *mut *mut SnapshotTableEntry_ValueType_NoKeyData,
        __result: *mut *mut SnapshotTableEntry_ValueType_NoKeyData,
    ) -> __in_out_result_9723 {
        __copy_backward_trivial_impl_bc1e(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_Case_Case_0(
        self,
        __first: *mut SwitchOp_Case,
        __last: *mut SwitchOp_Case,
        __result: *mut SwitchOp_Case,
    ) -> __in_out_result_Case_ptr_Case_ptr {
        __copy_backward_trivial_impl_Case_Case(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_8283(
        self,
        __first: *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo,
        __last: *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo,
        __result: *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo,
    ) -> __in_out_result_215e {
        __copy_backward_trivial_impl_3ca9(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_dd7e(
        self,
        __first: *mut *mut *mut LoopEffects,
        __last: *mut *mut *mut LoopEffects,
        __result: *mut *mut *mut LoopEffects,
    ) -> __in_out_result_2319 {
        __copy_backward_trivial_impl_47be(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_f631(
        self,
        __first: *mut *mut MaglevGraphBuilder_HandlerTableEntry,
        __last: *mut *mut MaglevGraphBuilder_HandlerTableEntry,
        __result: *mut *mut MaglevGraphBuilder_HandlerTableEntry,
    ) -> __in_out_result_d65c {
        __copy_backward_trivial_impl_d4bc(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_ValueNode_ptr_ValueNode_ptr_0(
        self,
        __first: *mut *mut ValueNode,
        __last: *mut *mut ValueNode,
        __result: *mut *mut ValueNode,
    ) -> __in_out_result_23f2 {
        __copy_backward_trivial_impl_ValueNode_ptr_ValueNode_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_Interval_Interval_0(
        self,
        __first: *mut Interval,
        __last: *mut Interval,
        __result: *mut Interval,
    ) -> __in_out_result_Interval_ptr_Interval_ptr {
        __copy_backward_trivial_impl_Interval_Interval(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_Tree_ptr_Tree_ptr_0(
        self,
        __first: *mut *mut Tree,
        __last: *mut *mut Tree,
        __result: *mut *mut Tree,
    ) -> __in_out_result_Tree_ptr_ptr_Tree_ptr_ptr {
        __copy_backward_trivial_impl_Tree_ptr_Tree_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_ValueType_ValueType_0(
        self,
        __first: *mut ValueType,
        __last: *mut ValueType,
        __result: *mut ValueType,
    ) -> __in_out_result_ValueType_ptr_ValueType_ptr {
        __copy_backward_trivial_impl_ValueType_ValueType(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_WasmCode_ptr_WasmCode_ptr_0(
        self,
        __first: *mut *mut WasmCode,
        __last: *mut *mut WasmCode,
        __result: *mut *mut WasmCode,
    ) -> __in_out_result_WasmCode_ptr_ptr_36d3 {
        __copy_backward_trivial_impl_WasmCode_ptr_WasmCode_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_7484(
        self,
        __first: *mut WasmCompilationUnit,
        __last: *mut WasmCompilationUnit,
        __result: *mut WasmCompilationUnit,
    ) -> __in_out_result_4fb4 {
        __copy_backward_trivial_impl_2dc8(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_WasmExport_WasmExport_0(
        self,
        __first: *mut WasmExport,
        __last: *mut WasmExport,
        __result: *mut WasmExport,
    ) -> __in_out_result_WasmExport_ptr_WasmExport_ptr {
        __copy_backward_trivial_impl_WasmExport_WasmExport(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn __Cr_call_State_ptr_State_ptr_0_State_ptr_ptr_State_ptr_ptr_State_ptr_ptr_const_e8caa(
        self,
        __first: *mut *mut State,
        __last: *mut *mut State,
        __result: *mut *mut State,
    ) -> __Cr___in_out_result_State_ptr_ptr_State_ptr_ptr_afd8b {
        __Cr___copy_backward_trivial_impl_State_ptr_State_ptr_State_ptr_ptr_State_ptr_ptr_State_ptr_ptr_68_6cb80(
            __first, __last, __result,
        )
    }

    #[inline]
    pub unsafe fn call_CachedScript_ptr_71df(
        self,
        __first: *mut *mut V8DebuggerAgentImpl_CachedScript,
        __last: *mut *mut V8DebuggerAgentImpl_CachedScript,
        __result: *mut *mut V8DebuggerAgentImpl_CachedScript,
    ) -> __in_out_result_391a {
        __copy_backward_trivial_impl_CachedScript_ptr_d1f8(__first, __last, __result)
    }
}

#[inline]
pub unsafe fn __move_backward_7867(
    __first: *mut *mut Formatter_State,
    __last: *mut *mut Formatter_State,
    __result: *mut *mut Formatter_State,
) -> __Cr___in_out_result_State_ptr_ptr_State_ptr_ptr_c8acd {
    __copy_move_unwrap_iters_3f51(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_cf44(
    __first: *mut u16,
    __last: *mut u16,
    __result: *mut u16,
) -> __in_out_result_u16_ptr_u16_ptr {
    __copy_move_unwrap_iters_15f1(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_84ff(
    __first: *mut *mut BasePage,
    __last: *mut *mut BasePage,
    __result: *mut *mut BasePage,
) -> __in_out_result_BasePage_ptr_ptr_b9d9 {
    __copy_move_unwrap_iters_4249(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_7e8d(
    __first: *mut f64,
    __last: *mut f64,
    __result: *mut f64,
) -> __in_out_result_f64_ptr_f64_ptr {
    __copy_move_unwrap_iters_56fb(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_377c(
    __first: *mut f32,
    __last: *mut f32,
    __result: *mut f32,
) -> __in_out_result_f32_ptr_f32_ptr {
    __copy_move_unwrap_iters_49d5(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_e606(
    __first: *mut *mut i32,
    __last: *mut *mut i32,
    __result: *mut *mut i32,
) -> __in_out_result_i32_ptr_ptr_i32_ptr_ptr {
    __copy_move_unwrap_iters_0fa3(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_1383(
    __first: *mut i32,
    __last: *mut i32,
    __result: *mut i32,
) -> __in_out_result_i32_ptr_i32_ptr {
    __copy_move_unwrap_iters_6af2(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_63a6(
    __first: __deque_iterator_fe89,
    __last: __deque_iterator_fe89,
    __result: __deque_iterator_fe89,
) -> __in_out_result_cb83 {
    __copy_move_unwrap_iters_0fe4(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_8a11(
    __first: __deque_iterator_31f5,
    __last: __deque_iterator_31f5,
    __result: __deque_iterator_31f5,
) -> __in_out_result_7f9c {
    __copy_move_unwrap_iters_69a7(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_77d5(
    __first: *mut *mut __state_i8,
    __last: *mut *mut __state_i8,
    __result: *mut *mut __state_i8,
) -> __in_out_result_c4be {
    __copy_move_unwrap_iters_19e9(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_9799(
    __first: __wrap_iter_CaseInfo_ptr,
    __last: __wrap_iter_CaseInfo_ptr,
    __result: __wrap_iter_CaseInfo_ptr,
) -> __in_out_result_c35e {
    __copy_move_unwrap_iters_e9b3(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_9016(
    __first: __wrap_iter_WasmExport_ptr,
    __last: __wrap_iter_WasmExport_ptr,
    __result: __wrap_iter_WasmExport_ptr,
) -> __in_out_result_5596 {
    __copy_move_unwrap_iters_70ab(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_fae5(
    __first: *mut *mut pair_const_PendingAssessment_ptr_i32,
    __last: *mut *mut pair_const_PendingAssessment_ptr_i32,
    __result: *mut *mut pair_const_PendingAssessment_ptr_i32,
) -> __in_out_result_16f0 {
    __copy_move_unwrap_iters_35d1(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_6b94_pair_i32_V8StackTraceId_ptr_ptr(
    __first: *mut *mut pair_i32_V8StackTraceId,
    __last: *mut *mut pair_i32_V8StackTraceId,
    __result: *mut *mut pair_i32_V8StackTraceId,
) -> __in_out_result_d8d4 {
    __copy_move_unwrap_iters_15e7(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_8830(
    __first: *mut pair_span_const_u8_span_const_u8,
    __last: *mut pair_span_const_u8_span_const_u8,
    __result: *mut pair_span_const_u8_span_const_u8,
) -> __in_out_result_87c7 {
    __copy_move_unwrap_iters_04be(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_b91e(
    __first: *mut pair_span_const_u8_f2cd,
    __last: *mut pair_span_const_u8_f2cd,
    __result: *mut pair_span_const_u8_f2cd,
) -> __in_out_result_0387 {
    __copy_move_unwrap_iters_788c(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_d49a(
    __first: *mut *mut pair_usize_usize,
    __last: *mut *mut pair_usize_usize,
    __result: *mut *mut pair_usize_usize,
) -> __in_out_result_947e {
    __copy_move_unwrap_iters_f444(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_b70e(
    __first: *mut *mut pair_Tagged_String__i32,
    __last: *mut *mut pair_Tagged_String__i32,
    __result: *mut *mut pair_Tagged_String__i32,
) -> __in_out_result_e60d {
    __copy_move_unwrap_iters_742c(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_a28d(
    __first: *mut *mut pair_Nestability_unique_ptr_Task,
    __last: *mut *mut pair_Nestability_unique_ptr_Task,
    __result: *mut *mut pair_Nestability_unique_ptr_Task,
) -> __in_out_result_80c2 {
    __copy_move_unwrap_iters_9e29(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_8831(
    __first: *mut pair_Nestability_unique_ptr_Task,
    __last: *mut pair_Nestability_unique_ptr_Task,
    __result: __deque_iterator_fe89,
) -> __in_out_result_8d70 {
    __copy_move_unwrap_iters_2766(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_73bb(
    __first: *mut pair_Nestability_unique_ptr_Task,
    __last: *mut pair_Nestability_unique_ptr_Task,
    __result: *mut pair_Nestability_unique_ptr_Task,
) -> __in_out_result_6aa4 {
    __copy_move_unwrap_iters_ec99(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_c1be(
    __first: *mut *mut __Cr_pair_fn_void_ptr_77475,
    __last: *mut *mut __Cr_pair_fn_void_ptr_77475,
    __result: *mut *mut __Cr_pair_fn_void_ptr_77475,
) -> __in_out_result_82af {
    __copy_move_unwrap_iters_d9cf(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_1469(
    __first: *mut string,
    __last: *mut string,
    __result: *mut string,
) -> __in_out_result_string_ptr_string_ptr {
    __copy_move_unwrap_iters_3969(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_acce(
    __first: *mut *mut unique_ptr_IdleTask,
    __last: *mut *mut unique_ptr_IdleTask,
    __result: *mut *mut unique_ptr_IdleTask,
) -> __in_out_result_99ce {
    __copy_move_unwrap_iters_430e(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_7097(
    __first: *mut *mut __Cr_unique_ptr_Task_abff1,
    __last: *mut *mut __Cr_unique_ptr_Task_abff1,
    __result: *mut *mut __Cr_unique_ptr_Task_abff1,
) -> __in_out_result_001b {
    __copy_move_unwrap_iters_2ef0(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_1f4d(
    __first: *mut __Cr_unique_ptr_Task_abff1,
    __last: *mut __Cr_unique_ptr_Task_abff1,
    __result: *mut __Cr_unique_ptr_Task_abff1,
) -> __in_out_result_d72d {
    __copy_move_unwrap_iters_d85e(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_ad1f(
    __first: *mut *mut unique_ptr_TurbofanCompilationJob,
    __last: *mut *mut unique_ptr_TurbofanCompilationJob,
    __result: *mut *mut unique_ptr_TurbofanCompilationJob,
) -> __in_out_result_67e9 {
    __copy_move_unwrap_iters_c7c4(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_e780(
    __first: *mut *mut unique_ptr_DelayedEventBase,
    __last: *mut *mut unique_ptr_DelayedEventBase,
    __result: *mut *mut unique_ptr_DelayedEventBase,
) -> __in_out_result_ef91 {
    __copy_move_unwrap_iters_13ef(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_cc7a(
    __first: *mut *mut unique_ptr_V8ConsoleMessage,
    __last: *mut *mut unique_ptr_V8ConsoleMessage,
    __result: *mut *mut unique_ptr_V8ConsoleMessage,
) -> __in_out_result_06da {
    __copy_move_unwrap_iters_997f(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_b6d4(
    __first: *mut unique_ptr_Inspectable,
    __last: *mut unique_ptr_Inspectable,
    __result: *mut unique_ptr_Inspectable,
) -> __in_out_result_25de {
    __copy_move_unwrap_iters_7c22(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_521d(
    __first: *mut variant_HistogramUpdate_4b84,
    __last: *mut variant_HistogramUpdate_4b84,
    __result: *mut variant_HistogramUpdate_4b84,
) -> __in_out_result_644b {
    __copy_move_unwrap_iters_8d50(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_9969(
    __first: *mut *mut vector_DeserializationUnit,
    __last: *mut *mut vector_DeserializationUnit,
    __result: *mut *mut vector_DeserializationUnit,
) -> __in_out_result_f9b0 {
    __copy_move_unwrap_iters_86fc(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_7d38(
    __first: *mut u8,
    __last: *mut u8,
    __result: *mut u8,
) -> __in_out_result_u8_ptr_u8_ptr {
    __copy_move_unwrap_iters_8cab(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_014a(
    __first: *mut u32,
    __last: *mut u32,
    __result: *mut u32,
) -> __in_out_result_u32_ptr_u32_ptr {
    __copy_move_unwrap_iters_e576(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_79de(
    __first: *mut *mut usize,
    __last: *mut *mut usize,
    __result: *mut *mut usize,
) -> __in_out_result_usize_ptr_ptr_usize_ptr_ptr {
    __copy_move_unwrap_iters_4dd8(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_a163(
    __first: *mut usize,
    __last: *mut usize,
    __result: *mut usize,
) -> __in_out_result_usize_ptr_usize_ptr {
    __copy_move_unwrap_iters_091e(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_c65b(
    __first: *mut *mut AllocationProfile_Node,
    __last: *mut *mut AllocationProfile_Node,
    __result: *mut *mut AllocationProfile_Node,
) -> __Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_feb68 {
    __copy_move_unwrap_iters_75dd(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_98c5(
    __first: *mut Isolate_UseCounterFeature,
    __last: *mut Isolate_UseCounterFeature,
    __result: *mut Isolate_UseCounterFeature,
) -> __in_out_result_0344 {
    __copy_move_unwrap_iters_dde2(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_f3d5(
    __first: *mut AddressRegion,
    __last: *mut AddressRegion,
    __result: *mut AddressRegion,
) -> __in_out_result_0c40 {
    __copy_move_unwrap_iters_d0f2(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_b970(
    __first: *mut Vector_const_u8,
    __last: *mut Vector_const_u8,
    __result: *mut Vector_const_u8,
) -> __in_out_result_2e7b {
    __copy_move_unwrap_iters_8757(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_6727(
    __first: *mut *mut CpuProfile_SampleInfo,
    __last: *mut *mut CpuProfile_SampleInfo,
    __result: *mut *mut CpuProfile_SampleInfo,
) -> __in_out_result_d0bc {
    __copy_move_unwrap_iters_6131(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_e68f(
    __first: *mut *mut DeoptimizationLiteral,
    __last: *mut *mut DeoptimizationLiteral,
    __result: *mut *mut DeoptimizationLiteral,
) -> __in_out_result_40ad {
    __copy_move_unwrap_iters_bd26(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_8e02(
    __first: *mut *mut Handle_InState_SourceTextModule_5_6,
    __last: *mut *mut Handle_InState_SourceTextModule_5_6,
    __result: *mut *mut Handle_InState_SourceTextModule_5_6,
) -> __in_out_result_fc06 {
    __copy_move_unwrap_iters_cde4(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_1090(
    __first: *mut *mut Handle_TrustedObject,
    __last: *mut *mut Handle_TrustedObject,
    __result: *mut *mut Handle_TrustedObject,
) -> __in_out_result_b88b {
    __copy_move_unwrap_iters_85ae(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_262f(
    __first: *mut *mut HeapEntry,
    __last: *mut *mut HeapEntry,
    __result: *mut *mut HeapEntry,
) -> __in_out_result_9b12 {
    __copy_move_unwrap_iters_fdc9(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_b654(
    __first: *mut *mut HeapGraphEdge,
    __last: *mut *mut HeapGraphEdge,
    __result: *mut *mut HeapGraphEdge,
) -> __in_out_result_e4d9 {
    __copy_move_unwrap_iters_4c68(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_05b5(
    __first: *mut MemoryPool_PooledVirtualMemory,
    __last: *mut MemoryPool_PooledVirtualMemory,
    __result: *mut MemoryPool_PooledVirtualMemory,
) -> __in_out_result_7040 {
    __copy_move_unwrap_iters_6ce6(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_a5a6(
    __first: *mut PooledPage,
    __last: *mut PooledPage,
    __result: *mut PooledPage,
) -> __in_out_result_PooledPage_ptr_PooledPage_ptr {
    __copy_move_unwrap_iters_016e(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_0fdb(
    __first: *mut *mut SafepointTableBuilder_CompressedEntry,
    __last: *mut *mut SafepointTableBuilder_CompressedEntry,
    __result: *mut *mut SafepointTableBuilder_CompressedEntry,
) -> __in_out_result_3a21 {
    __copy_move_unwrap_iters_eca1(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_3511(
    __first: *mut Tagged_HeapObject,
    __last: *mut Tagged_HeapObject,
    __result: *mut Tagged_HeapObject,
) -> __in_out_result_1bf5 {
    __copy_move_unwrap_iters_a62a(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_3d02(
    __first: *mut *mut *mut TurbofanCompilationJob,
    __last: *mut *mut *mut TurbofanCompilationJob,
    __result: *mut *mut *mut TurbofanCompilationJob,
) -> __in_out_result_982e {
    __copy_move_unwrap_iters_d34a(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_6d34(
    __first: *mut *mut TurbofanCompilationJob,
    __last: *mut *mut TurbofanCompilationJob,
    __result: __deque_iterator_31f5,
) -> __in_out_result_8c2d {
    __copy_move_unwrap_iters_a0fc(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_02f5(
    __first: *mut *mut TurbofanCompilationJob,
    __last: *mut *mut TurbofanCompilationJob,
    __result: *mut *mut TurbofanCompilationJob,
) -> __in_out_result_deec {
    __copy_move_unwrap_iters_65f7(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_0434(
    __first: *mut *mut *mut BasicBlock,
    __last: *mut *mut *mut BasicBlock,
    __result: *mut *mut *mut BasicBlock,
) -> __in_out_result_217f {
    __copy_move_unwrap_iters_5a02(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_9cab(
    __first: *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
    __last: *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
    __result: *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
) -> __in_out_result_3ef7 {
    __copy_move_unwrap_iters_2d22(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_970b(
    __first: *mut *mut BytecodeGraphBuilder_ExceptionHandler,
    __last: *mut *mut BytecodeGraphBuilder_ExceptionHandler,
    __result: *mut *mut BytecodeGraphBuilder_ExceptionHandler,
) -> __in_out_result_f82d {
    __copy_move_unwrap_iters_1820(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_0420(
    __first: *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
    __last: *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
    __result: *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
) -> __in_out_result_a75f {
    __copy_move_unwrap_iters_dfb4(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_0c2f(
    __first: *mut *mut ControlEquivalence_DFSStackEntry,
    __last: *mut *mut ControlEquivalence_DFSStackEntry,
    __result: *mut *mut ControlEquivalence_DFSStackEntry,
) -> __in_out_result_4ed0 {
    __copy_move_unwrap_iters_1e9b(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_786e(
    __first: *mut *mut *mut DeoptimizationExit,
    __last: *mut *mut *mut DeoptimizationExit,
    __result: *mut *mut *mut DeoptimizationExit,
) -> __in_out_result_7934 {
    __copy_move_unwrap_iters_968b(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_e206(
    __first: *mut *mut EffectGraphReducer_NodeState,
    __last: *mut *mut EffectGraphReducer_NodeState,
    __result: *mut *mut EffectGraphReducer_NodeState,
) -> __in_out_result_4c46 {
    __copy_move_unwrap_iters_7103(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_7a7d(
    __first: *mut *mut GraphReducer_NodeState,
    __last: *mut *mut GraphReducer_NodeState,
    __result: *mut *mut GraphReducer_NodeState,
) -> __in_out_result_ab66 {
    __copy_move_unwrap_iters_0df3(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_bbb4(
    __first: *mut *mut Instruction,
    __last: *mut *mut Instruction,
    __result: *mut *mut Instruction,
) -> __in_out_result_eae9 {
    __copy_move_unwrap_iters_22e9(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_e05c(
    __first: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __last: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __result: *mut *mut InstructionScheduler_ScheduleGraphNode,
) -> __in_out_result_6091 {
    __copy_move_unwrap_iters_7629(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_ff85(
    __first: *mut *mut *mut Node,
    __last: *mut *mut *mut Node,
    __result: *mut *mut *mut Node,
) -> __in_out_result_Node_ptr_ptr_ptr_9dcd {
    __copy_move_unwrap_iters_9692(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_9e33(
    __first: *mut *mut RepresentationSelector_NodeState,
    __last: *mut *mut RepresentationSelector_NodeState,
    __result: *mut *mut RepresentationSelector_NodeState,
) -> __in_out_result_4353 {
    __copy_move_unwrap_iters_f39f(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_676a(
    __first: *mut *mut RpoNumber,
    __last: *mut *mut RpoNumber,
    __result: *mut *mut RpoNumber,
) -> __in_out_result_3625 {
    __copy_move_unwrap_iters_035c(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_2294(
    __first: *mut *mut OpIndex,
    __last: *mut *mut OpIndex,
    __result: *mut *mut OpIndex,
) -> __in_out_result_OpIndex_ptr_ptr_OpIndex_ptr_ptr {
    __copy_move_unwrap_iters_7500(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_44de(
    __first: *mut OpIndex,
    __last: *mut OpIndex,
    __result: *mut OpIndex,
) -> __in_out_result_OpIndex_ptr_OpIndex_ptr {
    __copy_move_unwrap_iters_79bf(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_8d5d(
    __first: *mut *mut SnapshotTable_bool_SnapshotData,
    __last: *mut *mut SnapshotTable_bool_SnapshotData,
    __result: *mut *mut SnapshotTable_bool_SnapshotData,
) -> __in_out_result_2e9b {
    __copy_move_unwrap_iters_b6f9(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_615b(
    __first: *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
    __last: *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
    __result: *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
) -> __in_out_result_94b5 {
    __copy_move_unwrap_iters_11ec(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_3a66(
    __first: *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData,
    __last: *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData,
    __result: *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData,
) -> __in_out_result_c155 {
    __copy_move_unwrap_iters_1d21(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_2a28(
    __first: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
    __last: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
    __result: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
) -> __in_out_result_e962 {
    __copy_move_unwrap_iters_7b2b(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_54f4(
    __first: *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
    __last: *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
    __result: *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
) -> __in_out_result_68b3 {
    __copy_move_unwrap_iters_b4da(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_98b9(
    __first: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
    __last: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
    __result: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
) -> __in_out_result_f59a {
    __copy_move_unwrap_iters_64bb(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_85eb(
    __first: *mut *mut SnapshotTable_8e6a_SnapshotData,
    __last: *mut *mut SnapshotTable_8e6a_SnapshotData,
    __result: *mut *mut SnapshotTable_8e6a_SnapshotData,
) -> __in_out_result_0ea0 {
    __copy_move_unwrap_iters_7e4a(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_cebe(
    __first: *mut *mut SnapshotTable_Type_SnapshotData,
    __last: *mut *mut SnapshotTable_Type_SnapshotData,
    __result: *mut *mut SnapshotTable_Type_SnapshotData,
) -> __in_out_result_a235 {
    __copy_move_unwrap_iters_2b17(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_6b94(
    __first: *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData,
    __last: *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData,
    __result: *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData,
) -> __in_out_result_8d5c {
    __copy_move_unwrap_iters_56ba(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_642d(
    __first: *mut *mut FieldValuesTable_SnapshotData,
    __last: *mut *mut FieldValuesTable_SnapshotData,
    __result: *mut *mut FieldValuesTable_SnapshotData,
) -> __in_out_result_f5a7 {
    __copy_move_unwrap_iters_0d6b(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_8c33(
    __first: *mut *mut SnapshotTable_ValueType_SnapshotData,
    __last: *mut *mut SnapshotTable_ValueType_SnapshotData,
    __result: *mut *mut SnapshotTable_ValueType_SnapshotData,
) -> __in_out_result_535d {
    __copy_move_unwrap_iters_37a2(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_bf77(
    __first: *mut *mut SnapshotTableEntry_bool_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_bool_NoKeyData,
    __result: *mut *mut SnapshotTableEntry_bool_NoKeyData,
) -> __in_out_result_b64d {
    __copy_move_unwrap_iters_59e0(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_a282(
    __first: *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData,
    __result: *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData,
) -> __in_out_result_2efa {
    __copy_move_unwrap_iters_9d02(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_24c3(
    __first: *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData,
    __result: *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData,
) -> __in_out_result_a4b9 {
    __copy_move_unwrap_iters_c3cf(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_4950(
    __first: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
    __last: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
    __result: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
) -> __in_out_result_026b {
    __copy_move_unwrap_iters_f9db(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_dd42(
    __first: *mut *mut SnapshotTableEntry_OpIndex_VariableData,
    __last: *mut *mut SnapshotTableEntry_OpIndex_VariableData,
    __result: *mut *mut SnapshotTableEntry_OpIndex_VariableData,
) -> __in_out_result_3ffb {
    __copy_move_unwrap_iters_9438(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_1bb7(
    __first: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
    __last: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
    __result: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
) -> __in_out_result_2a09 {
    __copy_move_unwrap_iters_20a3(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_eb8c(
    __first: *mut *mut SnapshotTableEntry_9c35,
    __last: *mut *mut SnapshotTableEntry_9c35,
    __result: *mut *mut SnapshotTableEntry_9c35,
) -> __in_out_result_a148 {
    __copy_move_unwrap_iters_c4c6(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_669f(
    __first: *mut *mut SnapshotTableEntry_Type_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_Type_NoKeyData,
    __result: *mut *mut SnapshotTableEntry_Type_NoKeyData,
) -> __in_out_result_e9af {
    __copy_move_unwrap_iters_beb7(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_a578(
    __first: *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
    __result: *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
) -> __in_out_result_6eed {
    __copy_move_unwrap_iters_cd70(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_3d54(
    __first: *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
    __last: *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
    __result: *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
) -> __in_out_result_7d22 {
    __copy_move_unwrap_iters_2ca2(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_6b9d(
    __first: *mut *mut SnapshotTableEntry_ValueType_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_ValueType_NoKeyData,
    __result: *mut *mut SnapshotTableEntry_ValueType_NoKeyData,
) -> __in_out_result_9723 {
    __copy_move_unwrap_iters_1381(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_2b57(
    __first: *mut SwitchOp_Case,
    __last: *mut SwitchOp_Case,
    __result: *mut SwitchOp_Case,
) -> __in_out_result_Case_ptr_Case_ptr {
    __copy_move_unwrap_iters_d335(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_bc7c(
    __first: *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo,
    __last: *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo,
    __result: *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo,
) -> __in_out_result_215e {
    __copy_move_unwrap_iters_293e(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_a2d3(
    __first: *mut *mut *mut LoopEffects,
    __last: *mut *mut *mut LoopEffects,
    __result: *mut *mut *mut LoopEffects,
) -> __in_out_result_2319 {
    __copy_move_unwrap_iters_7791(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_3c89(
    __first: *mut *mut MaglevGraphBuilder_HandlerTableEntry,
    __last: *mut *mut MaglevGraphBuilder_HandlerTableEntry,
    __result: *mut *mut MaglevGraphBuilder_HandlerTableEntry,
) -> __in_out_result_d65c {
    __copy_move_unwrap_iters_ff65(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_50c3(
    __first: *mut *mut ValueNode,
    __last: *mut *mut ValueNode,
    __result: *mut *mut ValueNode,
) -> __in_out_result_23f2 {
    __copy_move_unwrap_iters_8619(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_9438(
    __first: *mut Interval,
    __last: *mut Interval,
    __result: *mut Interval,
) -> __in_out_result_Interval_ptr_Interval_ptr {
    __copy_move_unwrap_iters_41f4(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_9c6b(
    __first: *mut *mut Tree,
    __last: *mut *mut Tree,
    __result: *mut *mut Tree,
) -> __in_out_result_Tree_ptr_ptr_Tree_ptr_ptr {
    __copy_move_unwrap_iters_a814(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_5eaa(
    __first: *mut DebugInfoImpl_CachedDebuggingCode,
    __last: *mut DebugInfoImpl_CachedDebuggingCode,
    __result: *mut DebugInfoImpl_CachedDebuggingCode,
) -> __in_out_result_d763 {
    __copy_move_unwrap_iters_d770(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_2de0(
    __first: *mut DeserializationUnit,
    __last: *mut DeserializationUnit,
    __result: *mut DeserializationUnit,
) -> __in_out_result_aa10 {
    __copy_move_unwrap_iters_4216(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_95c4(
    __first: *mut UnpublishedWasmCode,
    __last: *mut UnpublishedWasmCode,
    __result: *mut UnpublishedWasmCode,
) -> __in_out_result_59cd {
    __copy_move_unwrap_iters_d4ec(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_e80c(
    __first: *mut ValueType,
    __last: *mut ValueType,
    __result: *mut ValueType,
) -> __in_out_result_ValueType_ptr_ValueType_ptr {
    __copy_move_unwrap_iters_b4f4(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_defc(
    __first: *mut *mut WasmCode,
    __last: *mut *mut WasmCode,
    __result: *mut *mut WasmCode,
) -> __in_out_result_WasmCode_ptr_ptr_36d3 {
    __copy_move_unwrap_iters_b38f(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_7c7b(
    __first: *mut WasmCompilationUnit,
    __last: *mut WasmCompilationUnit,
    __result: *mut WasmCompilationUnit,
) -> __in_out_result_4fb4 {
    __copy_move_unwrap_iters_3f78(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_f35b(
    __first: *mut *mut State,
    __last: *mut *mut State,
    __result: *mut *mut State,
) -> __Cr___in_out_result_State_ptr_ptr_State_ptr_ptr_afd8b {
    __copy_move_unwrap_iters_c180(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_361b(
    __first: *mut *mut V8DebuggerAgentImpl_CachedScript,
    __last: *mut *mut V8DebuggerAgentImpl_CachedScript,
    __result: *mut *mut V8DebuggerAgentImpl_CachedScript,
) -> __in_out_result_391a {
    __copy_move_unwrap_iters_8206(__first, __last, __result)
}

#[inline]
pub unsafe fn __Cr_move_backward_State_ptr_ptr_State_ptr_ptr_State_ptr_ptr_State_ptr_ptr_State_ptr_ptr_128_e9a3a(
    __first: *mut *mut Formatter_State,
    __last: *mut *mut Formatter_State,
    __result: *mut *mut Formatter_State,
) -> *mut *mut Formatter_State {
    __move_backward_7867(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_u16_ptr_u16_ptr(__first: *mut u16, __last: *mut u16, __result: *mut u16) -> *mut u16 {
    __move_backward_cf44(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_BasePage_ptr_ptr_60b4(
    __first: *mut *mut BasePage,
    __last: *mut *mut BasePage,
    __result: *mut *mut BasePage,
) -> *mut *mut BasePage {
    __move_backward_84ff(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_f64_ptr_f64_ptr(__first: *mut f64, __last: *mut f64, __result: *mut f64) -> *mut f64 {
    __move_backward_7e8d(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_f32_ptr_f32_ptr(__first: *mut f32, __last: *mut f32, __result: *mut f32) -> *mut f32 {
    __move_backward_377c(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_i32_ptr_ptr_i32_ptr_ptr(
    __first: *mut *mut i32,
    __last: *mut *mut i32,
    __result: *mut *mut i32,
) -> *mut *mut i32 {
    __move_backward_e606(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_i32_ptr_i32_ptr(__first: *mut i32, __last: *mut i32, __result: *mut i32) -> *mut i32 {
    __move_backward_1383(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_db85(
    __first: __deque_iterator_fe89,
    __last: __deque_iterator_fe89,
    __result: __deque_iterator_fe89,
) -> __deque_iterator_fe89 {
    __move_backward_63a6(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_0746(
    __first: __deque_iterator_31f5,
    __last: __deque_iterator_31f5,
    __result: __deque_iterator_31f5,
) -> __deque_iterator_31f5 {
    __move_backward_8a11(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_3b54(
    __first: *mut *mut __state_i8,
    __last: *mut *mut __state_i8,
    __result: *mut *mut __state_i8,
) -> *mut *mut __state_i8 {
    __move_backward_77d5(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_5284(
    __first: *mut *mut pair_const_PendingAssessment_ptr_i32,
    __last: *mut *mut pair_const_PendingAssessment_ptr_i32,
    __result: *mut *mut pair_const_PendingAssessment_ptr_i32,
) -> *mut *mut pair_const_PendingAssessment_ptr_i32 {
    __move_backward_fae5(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_fe8a(
    __first: *mut *mut pair_i32_V8StackTraceId,
    __last: *mut *mut pair_i32_V8StackTraceId,
    __result: *mut *mut pair_i32_V8StackTraceId,
) -> *mut *mut pair_i32_V8StackTraceId {
    __move_backward_6b94_pair_i32_V8StackTraceId_ptr_ptr(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_ed48(
    __first: *mut pair_span_const_u8_span_const_u8,
    __last: *mut pair_span_const_u8_span_const_u8,
    __result: *mut pair_span_const_u8_span_const_u8,
) -> *mut pair_span_const_u8_span_const_u8 {
    __move_backward_8830(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_5b5a(
    __first: *mut pair_span_const_u8_f2cd,
    __last: *mut pair_span_const_u8_f2cd,
    __result: *mut pair_span_const_u8_f2cd,
) -> *mut pair_span_const_u8_f2cd {
    __move_backward_b91e(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_1961(
    __first: *mut *mut pair_usize_usize,
    __last: *mut *mut pair_usize_usize,
    __result: *mut *mut pair_usize_usize,
) -> *mut *mut pair_usize_usize {
    __move_backward_d49a(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_1418(
    __first: *mut *mut pair_Tagged_String__i32,
    __last: *mut *mut pair_Tagged_String__i32,
    __result: *mut *mut pair_Tagged_String__i32,
) -> *mut *mut pair_Tagged_String__i32 {
    __move_backward_b70e(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_ed50(
    __first: *mut *mut pair_Nestability_unique_ptr_Task,
    __last: *mut *mut pair_Nestability_unique_ptr_Task,
    __result: *mut *mut pair_Nestability_unique_ptr_Task,
) -> *mut *mut pair_Nestability_unique_ptr_Task {
    __move_backward_a28d(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_8f1f(
    __first: *mut *mut __Cr_pair_fn_void_ptr_77475,
    __last: *mut *mut __Cr_pair_fn_void_ptr_77475,
    __result: *mut *mut __Cr_pair_fn_void_ptr_77475,
) -> *mut *mut __Cr_pair_fn_void_ptr_77475 {
    __move_backward_c1be(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_string_ptr_string_ptr(
    __first: *mut string,
    __last: *mut string,
    __result: *mut string,
) -> *mut string {
    __move_backward_1469(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_c6dd(
    __first: *mut *mut unique_ptr_IdleTask,
    __last: *mut *mut unique_ptr_IdleTask,
    __result: *mut *mut unique_ptr_IdleTask,
) -> *mut *mut unique_ptr_IdleTask {
    __move_backward_acce(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_edd7(
    __first: *mut *mut __Cr_unique_ptr_Task_abff1,
    __last: *mut *mut __Cr_unique_ptr_Task_abff1,
    __result: *mut *mut __Cr_unique_ptr_Task_abff1,
) -> *mut *mut __Cr_unique_ptr_Task_abff1 {
    __move_backward_7097(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_95f7(
    __first: *mut __Cr_unique_ptr_Task_abff1,
    __last: *mut __Cr_unique_ptr_Task_abff1,
    __result: *mut __Cr_unique_ptr_Task_abff1,
) -> *mut __Cr_unique_ptr_Task_abff1 {
    __move_backward_1f4d(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_7772(
    __first: *mut *mut unique_ptr_TurbofanCompilationJob,
    __last: *mut *mut unique_ptr_TurbofanCompilationJob,
    __result: *mut *mut unique_ptr_TurbofanCompilationJob,
) -> *mut *mut unique_ptr_TurbofanCompilationJob {
    __move_backward_ad1f(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_4657(
    __first: *mut *mut unique_ptr_DelayedEventBase,
    __last: *mut *mut unique_ptr_DelayedEventBase,
    __result: *mut *mut unique_ptr_DelayedEventBase,
) -> *mut *mut unique_ptr_DelayedEventBase {
    __move_backward_e780(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_04e3(
    __first: *mut *mut unique_ptr_V8ConsoleMessage,
    __last: *mut *mut unique_ptr_V8ConsoleMessage,
    __result: *mut *mut unique_ptr_V8ConsoleMessage,
) -> *mut *mut unique_ptr_V8ConsoleMessage {
    __move_backward_cc7a(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_511e(
    __first: *mut unique_ptr_Inspectable,
    __last: *mut unique_ptr_Inspectable,
    __result: *mut unique_ptr_Inspectable,
) -> *mut unique_ptr_Inspectable {
    __move_backward_b6d4(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_e0b3(
    __first: *mut variant_HistogramUpdate_4b84,
    __last: *mut variant_HistogramUpdate_4b84,
    __result: *mut variant_HistogramUpdate_4b84,
) -> *mut variant_HistogramUpdate_4b84 {
    __move_backward_521d(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_14cb(
    __first: *mut *mut vector_DeserializationUnit,
    __last: *mut *mut vector_DeserializationUnit,
    __result: *mut *mut vector_DeserializationUnit,
) -> *mut *mut vector_DeserializationUnit {
    __move_backward_9969(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_u8_ptr_u8_ptr(__first: *mut u8, __last: *mut u8, __result: *mut u8) -> *mut u8 {
    __move_backward_7d38(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_u32_ptr_u32_ptr(__first: *mut u32, __last: *mut u32, __result: *mut u32) -> *mut u32 {
    __move_backward_014a(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_usize_ptr_ptr_usize_ptr_ptr(
    __first: *mut *mut usize,
    __last: *mut *mut usize,
    __result: *mut *mut usize,
) -> *mut *mut usize {
    __move_backward_79de(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_usize_ptr_usize_ptr(
    __first: *mut usize,
    __last: *mut usize,
    __result: *mut usize,
) -> *mut usize {
    __move_backward_a163(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_Node_ptr_ptr_Node_ptr_ptr(
    __first: *mut *mut AllocationProfile_Node,
    __last: *mut *mut AllocationProfile_Node,
    __result: *mut *mut AllocationProfile_Node,
) -> *mut *mut AllocationProfile_Node {
    __move_backward_c65b(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_c019(
    __first: *mut Isolate_UseCounterFeature,
    __last: *mut Isolate_UseCounterFeature,
    __result: *mut Isolate_UseCounterFeature,
) -> *mut Isolate_UseCounterFeature {
    __move_backward_98c5(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_4037(
    __first: *mut AddressRegion,
    __last: *mut AddressRegion,
    __result: *mut AddressRegion,
) -> *mut AddressRegion {
    __move_backward_f3d5(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_b0f6(
    __first: *mut Vector_const_u8,
    __last: *mut Vector_const_u8,
    __result: *mut Vector_const_u8,
) -> *mut Vector_const_u8 {
    __move_backward_b970(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_066f(
    __first: *mut *mut CpuProfile_SampleInfo,
    __last: *mut *mut CpuProfile_SampleInfo,
    __result: *mut *mut CpuProfile_SampleInfo,
) -> *mut *mut CpuProfile_SampleInfo {
    __move_backward_6727(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_506d(
    __first: *mut *mut DeoptimizationLiteral,
    __last: *mut *mut DeoptimizationLiteral,
    __result: *mut *mut DeoptimizationLiteral,
) -> *mut *mut DeoptimizationLiteral {
    __move_backward_e68f(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_0934(
    __first: *mut *mut Handle_InState_SourceTextModule_5_6,
    __last: *mut *mut Handle_InState_SourceTextModule_5_6,
    __result: *mut *mut Handle_InState_SourceTextModule_5_6,
) -> *mut *mut Handle_InState_SourceTextModule_5_6 {
    __move_backward_8e02(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_7b82(
    __first: *mut *mut Handle_TrustedObject,
    __last: *mut *mut Handle_TrustedObject,
    __result: *mut *mut Handle_TrustedObject,
) -> *mut *mut Handle_TrustedObject {
    __move_backward_1090(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_2381(
    __first: *mut *mut HeapEntry,
    __last: *mut *mut HeapEntry,
    __result: *mut *mut HeapEntry,
) -> *mut *mut HeapEntry {
    __move_backward_262f(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_1687(
    __first: *mut *mut HeapGraphEdge,
    __last: *mut *mut HeapGraphEdge,
    __result: *mut *mut HeapGraphEdge,
) -> *mut *mut HeapGraphEdge {
    __move_backward_b654(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_5b2c(
    __first: *mut MemoryPool_PooledVirtualMemory,
    __last: *mut MemoryPool_PooledVirtualMemory,
    __result: *mut MemoryPool_PooledVirtualMemory,
) -> *mut MemoryPool_PooledVirtualMemory {
    __move_backward_05b5(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_PooledPage_ptr_PooledPage_ptr(
    __first: *mut PooledPage,
    __last: *mut PooledPage,
    __result: *mut PooledPage,
) -> *mut PooledPage {
    __move_backward_a5a6(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_985a(
    __first: *mut *mut SafepointTableBuilder_CompressedEntry,
    __last: *mut *mut SafepointTableBuilder_CompressedEntry,
    __result: *mut *mut SafepointTableBuilder_CompressedEntry,
) -> *mut *mut SafepointTableBuilder_CompressedEntry {
    __move_backward_0fdb(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_e03f(
    __first: *mut Tagged_HeapObject,
    __last: *mut Tagged_HeapObject,
    __result: *mut Tagged_HeapObject,
) -> *mut Tagged_HeapObject {
    __move_backward_3511(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_2864(
    __first: *mut *mut *mut TurbofanCompilationJob,
    __last: *mut *mut *mut TurbofanCompilationJob,
    __result: *mut *mut *mut TurbofanCompilationJob,
) -> *mut *mut *mut TurbofanCompilationJob {
    __move_backward_3d02(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_f3d7(
    __first: *mut *mut *mut BasicBlock,
    __last: *mut *mut *mut BasicBlock,
    __result: *mut *mut *mut BasicBlock,
) -> *mut *mut *mut BasicBlock {
    __move_backward_0434(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_de7b(
    __first: *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
    __last: *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
    __result: *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
) -> *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry {
    __move_backward_9cab(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_6ba7(
    __first: *mut *mut BytecodeGraphBuilder_ExceptionHandler,
    __last: *mut *mut BytecodeGraphBuilder_ExceptionHandler,
    __result: *mut *mut BytecodeGraphBuilder_ExceptionHandler,
) -> *mut *mut BytecodeGraphBuilder_ExceptionHandler {
    __move_backward_970b(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_19e2(
    __first: *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
    __last: *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
    __result: *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
) -> *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates {
    __move_backward_0420(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_1d4c(
    __first: *mut *mut ControlEquivalence_DFSStackEntry,
    __last: *mut *mut ControlEquivalence_DFSStackEntry,
    __result: *mut *mut ControlEquivalence_DFSStackEntry,
) -> *mut *mut ControlEquivalence_DFSStackEntry {
    __move_backward_0c2f(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_0777(
    __first: *mut *mut *mut DeoptimizationExit,
    __last: *mut *mut *mut DeoptimizationExit,
    __result: *mut *mut *mut DeoptimizationExit,
) -> *mut *mut *mut DeoptimizationExit {
    __move_backward_786e(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_34d2(
    __first: *mut *mut EffectGraphReducer_NodeState,
    __last: *mut *mut EffectGraphReducer_NodeState,
    __result: *mut *mut EffectGraphReducer_NodeState,
) -> *mut *mut EffectGraphReducer_NodeState {
    __move_backward_e206(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_277a(
    __first: *mut *mut GraphReducer_NodeState,
    __last: *mut *mut GraphReducer_NodeState,
    __result: *mut *mut GraphReducer_NodeState,
) -> *mut *mut GraphReducer_NodeState {
    __move_backward_7a7d(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_c2d4(
    __first: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __last: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __result: *mut *mut InstructionScheduler_ScheduleGraphNode,
) -> *mut *mut InstructionScheduler_ScheduleGraphNode {
    __move_backward_e05c(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_Node_ptr_ptr_ptr_bb55(
    __first: *mut *mut *mut Node,
    __last: *mut *mut *mut Node,
    __result: *mut *mut *mut Node,
) -> *mut *mut *mut Node {
    __move_backward_ff85(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_29da(
    __first: *mut *mut RepresentationSelector_NodeState,
    __last: *mut *mut RepresentationSelector_NodeState,
    __result: *mut *mut RepresentationSelector_NodeState,
) -> *mut *mut RepresentationSelector_NodeState {
    __move_backward_9e33(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_605f(
    __first: *mut *mut RpoNumber,
    __last: *mut *mut RpoNumber,
    __result: *mut *mut RpoNumber,
) -> *mut *mut RpoNumber {
    __move_backward_676a(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_OpIndex_ptr_ptr_OpIndex_ptr_ptr(
    __first: *mut *mut OpIndex,
    __last: *mut *mut OpIndex,
    __result: *mut *mut OpIndex,
) -> *mut *mut OpIndex {
    __move_backward_2294(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_OpIndex_ptr_OpIndex_ptr(
    __first: *mut OpIndex,
    __last: *mut OpIndex,
    __result: *mut OpIndex,
) -> *mut OpIndex {
    __move_backward_44de(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_31e2(
    __first: *mut *mut SnapshotTable_bool_SnapshotData,
    __last: *mut *mut SnapshotTable_bool_SnapshotData,
    __result: *mut *mut SnapshotTable_bool_SnapshotData,
) -> *mut *mut SnapshotTable_bool_SnapshotData {
    __move_backward_8d5d(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_5f76(
    __first: *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
    __last: *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
    __result: *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
) -> *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData {
    __move_backward_615b(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_4bd4(
    __first: *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData,
    __last: *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData,
    __result: *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData,
) -> *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData {
    __move_backward_3a66(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_8ccd(
    __first: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
    __last: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
    __result: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
) -> *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496 {
    __move_backward_2a28(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_4533(
    __first: *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
    __last: *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
    __result: *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
) -> *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
    __move_backward_54f4(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_2093(
    __first: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
    __last: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
    __result: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
) -> *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db {
    __move_backward_98b9(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_0271(
    __first: *mut *mut SnapshotTable_8e6a_SnapshotData,
    __last: *mut *mut SnapshotTable_8e6a_SnapshotData,
    __result: *mut *mut SnapshotTable_8e6a_SnapshotData,
) -> *mut *mut SnapshotTable_8e6a_SnapshotData {
    __move_backward_85eb(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_974b(
    __first: *mut *mut SnapshotTable_Type_SnapshotData,
    __last: *mut *mut SnapshotTable_Type_SnapshotData,
    __result: *mut *mut SnapshotTable_Type_SnapshotData,
) -> *mut *mut SnapshotTable_Type_SnapshotData {
    __move_backward_cebe(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_be88(
    __first: *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData,
    __last: *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData,
    __result: *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData,
) -> *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData {
    __move_backward_6b94(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_cae2(
    __first: *mut *mut FieldValuesTable_SnapshotData,
    __last: *mut *mut FieldValuesTable_SnapshotData,
    __result: *mut *mut FieldValuesTable_SnapshotData,
) -> *mut *mut FieldValuesTable_SnapshotData {
    __move_backward_642d(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_8604(
    __first: *mut *mut SnapshotTable_ValueType_SnapshotData,
    __last: *mut *mut SnapshotTable_ValueType_SnapshotData,
    __result: *mut *mut SnapshotTable_ValueType_SnapshotData,
) -> *mut *mut SnapshotTable_ValueType_SnapshotData {
    __move_backward_8c33(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_a2bc(
    __first: *mut *mut SnapshotTableEntry_bool_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_bool_NoKeyData,
    __result: *mut *mut SnapshotTableEntry_bool_NoKeyData,
) -> *mut *mut SnapshotTableEntry_bool_NoKeyData {
    __move_backward_bf77(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_26df(
    __first: *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData,
    __result: *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData,
) -> *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData {
    __move_backward_a282(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_a767(
    __first: *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData,
    __result: *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData,
) -> *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData {
    __move_backward_24c3(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_20bd(
    __first: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
    __last: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
    __result: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
) -> *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1 {
    __move_backward_4950(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_a436(
    __first: *mut *mut SnapshotTableEntry_OpIndex_VariableData,
    __last: *mut *mut SnapshotTableEntry_OpIndex_VariableData,
    __result: *mut *mut SnapshotTableEntry_OpIndex_VariableData,
) -> *mut *mut SnapshotTableEntry_OpIndex_VariableData {
    __move_backward_dd42(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_5875(
    __first: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
    __last: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
    __result: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
) -> *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b {
    __move_backward_1bb7(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_fce9(
    __first: *mut *mut SnapshotTableEntry_9c35,
    __last: *mut *mut SnapshotTableEntry_9c35,
    __result: *mut *mut SnapshotTableEntry_9c35,
) -> *mut *mut SnapshotTableEntry_9c35 {
    __move_backward_eb8c(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_183a(
    __first: *mut *mut SnapshotTableEntry_Type_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_Type_NoKeyData,
    __result: *mut *mut SnapshotTableEntry_Type_NoKeyData,
) -> *mut *mut SnapshotTableEntry_Type_NoKeyData {
    __move_backward_669f(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_8313(
    __first: *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
    __result: *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
) -> *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData {
    __move_backward_a578(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_6b87(
    __first: *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
    __last: *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
    __result: *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
) -> *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField {
    __move_backward_3d54(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_70f2(
    __first: *mut *mut SnapshotTableEntry_ValueType_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_ValueType_NoKeyData,
    __result: *mut *mut SnapshotTableEntry_ValueType_NoKeyData,
) -> *mut *mut SnapshotTableEntry_ValueType_NoKeyData {
    __move_backward_6b9d(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_2902(
    __first: *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo,
    __last: *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo,
    __result: *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo,
) -> *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo {
    __move_backward_bc7c(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_1242(
    __first: *mut *mut *mut LoopEffects,
    __last: *mut *mut *mut LoopEffects,
    __result: *mut *mut *mut LoopEffects,
) -> *mut *mut *mut LoopEffects {
    __move_backward_a2d3(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_621b(
    __first: *mut *mut MaglevGraphBuilder_HandlerTableEntry,
    __last: *mut *mut MaglevGraphBuilder_HandlerTableEntry,
    __result: *mut *mut MaglevGraphBuilder_HandlerTableEntry,
) -> *mut *mut MaglevGraphBuilder_HandlerTableEntry {
    __move_backward_3c89(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_42a7(
    __first: *mut *mut ValueNode,
    __last: *mut *mut ValueNode,
    __result: *mut *mut ValueNode,
) -> *mut *mut ValueNode {
    __move_backward_50c3(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_Interval_ptr_Interval_ptr(
    __first: *mut Interval,
    __last: *mut Interval,
    __result: *mut Interval,
) -> *mut Interval {
    __move_backward_9438(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_215c(
    __first: *mut DebugInfoImpl_CachedDebuggingCode,
    __last: *mut DebugInfoImpl_CachedDebuggingCode,
    __result: *mut DebugInfoImpl_CachedDebuggingCode,
) -> *mut DebugInfoImpl_CachedDebuggingCode {
    __move_backward_5eaa(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_2515(
    __first: *mut DeserializationUnit,
    __last: *mut DeserializationUnit,
    __result: *mut DeserializationUnit,
) -> *mut DeserializationUnit {
    __move_backward_2de0(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_f0c5(
    __first: *mut UnpublishedWasmCode,
    __last: *mut UnpublishedWasmCode,
    __result: *mut UnpublishedWasmCode,
) -> *mut UnpublishedWasmCode {
    __move_backward_95c4(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_ValueType_ptr_ValueType_ptr(
    __first: *mut ValueType,
    __last: *mut ValueType,
    __result: *mut ValueType,
) -> *mut ValueType {
    __move_backward_e80c(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_WasmCode_ptr_ptr_d57d(
    __first: *mut *mut WasmCode,
    __last: *mut *mut WasmCode,
    __result: *mut *mut WasmCode,
) -> *mut *mut WasmCode {
    __move_backward_defc(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_8e60(
    __first: *mut WasmCompilationUnit,
    __last: *mut WasmCompilationUnit,
    __result: *mut WasmCompilationUnit,
) -> *mut WasmCompilationUnit {
    __move_backward_7c7b(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn __Cr_move_backward_State_ptr_ptr_State_ptr_ptr_State_ptr_ptr_State_ptr_ptr_State_ptr_ptr_128_2d35d(
    __first: *mut *mut State,
    __last: *mut *mut State,
    __result: *mut *mut State,
) -> *mut *mut State {
    __move_backward_f35b(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_f035(
    __first: *mut *mut V8DebuggerAgentImpl_CachedScript,
    __last: *mut *mut V8DebuggerAgentImpl_CachedScript,
    __result: *mut *mut V8DebuggerAgentImpl_CachedScript,
) -> *mut *mut V8DebuggerAgentImpl_CachedScript {
    __move_backward_361b(__first, __last, __result).__out_
}
